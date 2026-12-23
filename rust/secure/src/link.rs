//! Luna Link – połączenie urządzeń Luny w sieci lokalnej (komputer ↔ telefon ↔ komputer), bez serwerów Luny.
//! Odpowiednik luna_link.py; protokół: POLACZENIE_URZADZEN.md. Moduł nie zależy od Qt – interfejs podaje obiekt
//! `Handler`, którego metody są wywoływane z wątków serwera.
use crate::{http::{self, Request, Response}, util::{b64u, file_text, os_text, parse_json, py_int, py_text, random, random_below, unb64u}};
use luna_base::now;
use luna_core::V;
use rustls::{ClientConnection, ServerConnection, StreamOwned, pki_types::{CertificateDer, PrivateKeyDer, ServerName, pem::PemObject}};
use serde_json::{Map, Value as Json, json};
use std::{collections::{BTreeSet, HashMap}, fmt, fs, io::{self, BufReader, Read, Write}, net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    path::{Path, PathBuf}, sync::{Arc, Condvar, Mutex, MutexGuard, atomic::{AtomicBool, Ordering}}, thread, time::Duration};
use subtle::ConstantTimeEq;

pub const GROUP: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 167);
pub const DISCOVERY_PORT: u16 = 53318;
pub const HTTP_PORT: u16 = 53317;
pub const ANNOUNCE_EVERY: u64 = 30;
pub const NEARBY_TTL: f64 = 90.0;
pub const CODE_TTL: f64 = 300.0;
/// Ładunek synchronizacji (z kopią offline „Do przeczytania”).
pub const MAX_JSON: u64 = 64 * 1024 * 1024;
/// Prośba o parowanie przychodzi od obcych – mały limit, jak w telefonie.
pub const MAX_PAIR: u64 = 65536;
pub const CHUNK: usize = 1 << 20;
/// Najwyżej tyle niesparowanych urządzeń na liście (zalew fałszywych ogłoszeń nie zapełni pamięci).
const MAX_NEARBY: usize = 1000;

/// Certyfikaty są częścią programu – połączenie urządzeń jest zawsze dostępne.
pub fn available() -> bool { true }
pub fn unavailable_reason() -> String { String::new() }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkError {
    /// Odmowa albo błąd z opisem po polsku (`LinkError`).
    Msg(String),
    /// Pod adresem odpowiada urządzenie z innym certyfikatem (`PinError`).
    Pin,
    /// Błąd sieci albo pliku (`OSError`).
    Os(String),
}
impl fmt::Display for LinkError { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { match self { LinkError::Msg(s) | LinkError::Os(s) => f.write_str(s), LinkError::Pin => f.write_str("certyfikat urządzenia się nie zgadza – połączenie przerwane") } } }
impl std::error::Error for LinkError {}
impl From<io::Error> for LinkError { fn from(e: io::Error) -> Self { if http::is_pin(&e) { LinkError::Pin } else { LinkError::Os(os_text(&e)) } } }
fn msg<T>(s: impl Into<String>) -> Result<T, LinkError> { Err(LinkError::Msg(s.into())) }
/// Błąd ostatniego adresu → błąd całego żądania.
fn wrap(e: LinkError) -> LinkError { if let LinkError::Os(s) = e { LinkError::Msg(format!("brak połączenia ({s})")) } else { e } }

/// Urządzenie: sparowane (z tokenem) albo nadawca plików widoczny tylko w sieci (`token: None`).
#[derive(Clone, Debug, PartialEq)]
pub struct Peer { pub id: String, pub name: String, pub kind: String, pub fp: String, pub token: Option<String>, pub addr: Option<String>, pub port: u16, pub since: i64 }
impl Peer {
    fn from_json(id: &str, v: &Json) -> Peer {
        let t = |k: &str| v.get(k).and_then(Json::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
        Peer { id: id.into(), name: t("name").unwrap_or_else(|| "?".into()), kind: t("type").unwrap_or_default(), fp: t("fp").unwrap_or_default(), token: t("token"), addr: t("addr"), port: port_of(v.get("port")).unwrap_or(HTTP_PORT), since: v.get("since").and_then(Json::as_i64).unwrap_or(0) }
    }
    fn json(&self) -> Json { json!({"name": self.name, "type": self.kind, "fp": self.fp, "token": self.token, "addr": self.addr, "port": self.port, "since": self.since}) }
    pub fn paired(&self) -> bool { self.token.is_some() }
}
/// Urządzenie z ogłoszenia w sieci.
#[derive(Clone, Debug, PartialEq)]
pub struct Nearby { pub id: String, pub name: String, pub kind: String, pub fp: String, pub addr: String, pub port: u16, pub seen: f64, pub paired: bool, pub clash: bool, clash_t: f64 }
#[derive(Clone, Debug, PartialEq)]
pub struct FileMeta { pub name: String, pub size: i64, pub sha256: String, pub kind: String }
/// Dokąd wysłać pliki: sparowane urządzenie (id) albo widoczne w sieci.
#[derive(Clone, Debug)]
pub enum Target { Paired(String), Near { addr: String, port: u16, fp: String } }
impl From<&str> for Target { fn from(s: &str) -> Self { Target::Paired(s.into()) } }
impl From<&Nearby> for Target { fn from(n: &Nearby) -> Self { Target::Near { addr: n.addr.clone(), port: n.port, fp: n.fp.clone() } } }

/// Wywołania z wątków serwera. Luna nadpisuje to, co obsługuje; reszta odmawia.
#[allow(unused_variables)]
pub trait Handler: Send + Sync {
    fn features(&self) -> Vec<String> { vec![] }
    /// Przełączniki w ustawieniach; `peer` jest puste dla niesparowanego nadawcy plików.
    fn allowed(&self, feature: &str, peer: Option<&Peer>) -> bool { false }
    fn on_paired(&self, peer: &Peer) {}
    fn on_unpaired(&self, peer: &Peer) {}
    fn on_open(&self, peer: &Peer, url: &str, title: &str) {}
    /// `[{"url", "title"}]`
    fn get_tabs(&self, peer: &Peer) -> Json { json!([]) }
    fn on_clip(&self, peer: &Peer, text: &str) {}
    /// Zwraca własny ładunek; `Err(nazwa błędu)` → odpowiedź 500.
    fn on_sync(&self, peer: &Peer, payload: Json) -> Result<Json, String> { Ok(json!({})) }
    /// Numery przyjętych plików (pyta użytkownika, blokuje).
    fn offer_files(&self, sender: &Peer, files: &[FileMeta]) -> Vec<usize> { vec![] }
    fn files_dir(&self) -> PathBuf { luna_base::paths().base_home.join("Downloads").join("Luna") }
    fn on_file(&self, sender: &Peer, path: &Path, meta: &FileMeta) {}
    fn on_files_done(&self, sender: &Peer, paths: &[PathBuf]) {}
    fn on_remote(&self, peer: &Peer, cmd: &str, value: &Json) {}
    fn on_notify(&self, peer: &Peer, title: &str, body: &str, kind: &str) {}
    /// Pyta użytkownika, blokuje.
    fn on_approve(&self, peer: &Peer, what: &str, detail: &str) -> bool { false }
    fn nearby_changed(&self) {}
}
/// Odbiorca, który na wszystko odmawia.
pub struct NoHandler;
impl Handler for NoHandler {}

pub fn fingerprint(der: &[u8]) -> String { http::hex(ring::digest::digest(&ring::digest::SHA256, der).as_ref()) }

/// (certyfikat PEM, klucz PEM) – samopodpisany certyfikat urządzenia, EC P-256, 20 lat.
pub fn make_cert(dev_id: &str) -> Result<(String, String), LinkError> {
    let bad = |e: rcgen::Error| LinkError::Msg(format!("nie udało się utworzyć certyfikatu: {e}"));
    let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).map_err(bad)?;
    let mut p = rcgen::CertificateParams::default(); p.distinguished_name = rcgen::DistinguishedName::new();
    p.distinguished_name.push(rcgen::DnType::CommonName, format!("Luna {dev_id}"));
    let mut serial = random::<20>(); serial[0] = serial[0] & 0x7f | 0x40; p.serial_number = Some(rcgen::SerialNumber::from_slice(&serial));
    let t = time::OffsetDateTime::now_utc(); p.not_before = t - time::Duration::days(1); p.not_after = t + time::Duration::days(365 * 20);
    let cert = p.self_signed(&key).map_err(bad)?;
    Ok((pem("CERTIFICATE", cert.der()), pem("PRIVATE KEY", &key.serialize_der())))
}
fn pem(kind: &str, der: &[u8]) -> String {
    let b = crate::util::b64(der); let mut o = format!("-----BEGIN {kind}-----\n");
    for l in b.as_bytes().chunks(64) { o.push_str(std::str::from_utf8(l).unwrap_or_default()); o.push('\n'); }
    o + &format!("-----END {kind}-----\n")
}

/// `ipaddress.is_private` z Pythona bez adresów pętli zwrotnej.
fn is_private(a: Ipv4Addr) -> bool {
    let o = a.octets();
    if o[0] == 192 && o[1] == 0 && o[2] == 0 { return o[3] < 8 || (170..=171).contains(&o[3]); }
    a.is_private() || a.is_link_local() || o[0] == 0 || a.is_documentation() || (o[0] == 198 && o[1] & 0xfe == 18) || o[0] >= 240
}
/// Adresy IPv4 tego komputera w sieciach lokalnych (pierwszy – używany do wyjścia na świat).
pub fn local_ips() -> Vec<String> {
    let mut ips = vec![];
    // nic nie jest wysyłane – system tylko wybiera interfejs
    if let Ok(SocketAddr::V4(a)) = UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect("10.255.255.255:1")?; s.local_addr() }) { ips.push(*a.ip()); }
    if let Ok(it) = (crate::util::hostname().as_str(), 0u16).to_socket_addrs() { for a in it { if let SocketAddr::V4(a) = a { ips.push(*a.ip()); } } }
    let mut out: Vec<String> = vec![];
    for ip in ips { let s = ip.to_string(); if is_private(ip) && !out.contains(&s) { out.push(s); } }
    out
}

/// `os.path.basename` dla tego systemu.
fn basename(p: &str) -> &str {
    if !cfg!(windows) { return p.rsplit('/').next().unwrap_or(""); }
    let sep = |c: char| c == '/' || c == '\\'; let c: Vec<(usize, char)> = p.char_indices().take(2).collect();
    let p = match c[..] {
        [(_, a), (_, b)] if sep(a) && sep(b) => { let mut it = p[2..].splitn(3, sep); it.next(); it.next(); it.next().unwrap_or("") }   // \\serwer\udział\…
        [(_, a), (i, ':')] if !sep(a) && a <= '\u{ffff}' => &p[i + 1..],
        _ => p,
    };
    p.rsplit(sep).next().unwrap_or("")
}
/// Bezpieczna nazwa pliku: bez ścieżek i znaków zakazanych w Windows.
pub fn safe_name(name: &str) -> String {
    let n = basename(if name.is_empty() { "plik" } else { name });
    let n: String = n.chars().map(|c| if c < ' ' || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let n = n.trim_matches([' ', '.']); if n.is_empty() { "plik".into() } else { n.chars().take(180).collect() }
}
/// Wolna ścieżka w folderze: „nazwa.txt”, „nazwa (2).txt”…
pub fn unique_path(folder: &Path, name: &str) -> PathBuf {
    let name = safe_name(name); let p = folder.join(&name);
    if fs::symlink_metadata(&p).is_err() { return p; }
    let (stem, suf) = match name.rfind('.') { Some(i) if i > 0 => name.split_at(i), _ => (name.as_str(), "") };
    for i in 2..10000 { let q = folder.join(format!("{stem} ({i}){suf}")); if fs::symlink_metadata(&q).is_err() { return q; } }
    folder.join(format!("{stem} ({}){suf}", http::hex(&random::<3>())))
}
pub fn mime(name: &str) -> &'static str {
    let ext = name.rfind('.').filter(|i| *i > 0).map(|i| name[i..].to_lowercase()).unwrap_or_default();
    match ext.as_str() { ".jpg" | ".jpeg" => "image/jpeg", ".png" => "image/png", ".gif" => "image/gif", ".webp" => "image/webp", ".heic" => "image/heic", ".mp4" => "video/mp4", ".mov" => "video/quicktime", ".mp3" => "audio/mpeg", ".pdf" => "application/pdf", ".zip" => "application/zip", ".txt" => "text/plain", _ => "application/octet-stream" }
}

fn is_hex(s: &str, n: usize) -> bool { s.len() == n && s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) }
fn cut(s: &str, n: usize) -> String { s.chars().take(n).collect() }
/// `str(d.get(k, dom))`
fn txt(d: &Json, k: &str, dom: &str) -> String { d.get(k).map_or_else(|| dom.to_owned(), py_text) }
fn port_of(v: Option<&Json>) -> Option<u16> { v.and_then(py_int).and_then(|n| u16::try_from(n).ok()).filter(|n| *n > 0) }
/// Token idzie w nagłówku HTTP – tylko widoczne znaki ASCII.
fn good_token(t: &str) -> bool { !t.is_empty() && t.len() <= 4096 && t.bytes().all(|c| c.is_ascii_graphic()) }
fn same(a: &str, b: &str) -> bool { a.as_bytes().ct_eq(b.as_bytes()).into() }
fn is_http(url: &str) -> bool { let l = url.as_bytes(); [&b"http://"[..], b"https://"].iter().any(|p| l.len() >= p.len() && l[..p.len()].eq_ignore_ascii_case(p)) }

struct Session { files: Vec<FileMeta>, accept: BTreeSet<usize>, active: usize, sender: Peer, peer: Option<String>, addr: String, until: f64, paths: Vec<PathBuf> }
#[derive(Default)]
struct Data { state: Map<String, Json>, nearby: Vec<Nearby>, code: Option<(String, f64)>, code_fails: u32, sessions: HashMap<String, Session> }
impl Data {
    fn s(&self, k: &str) -> String { self.state.get(k).and_then(Json::as_str).unwrap_or("").to_owned() }
    fn peers(&self) -> Option<&Map<String, Json>> { self.state.get("peers").and_then(Json::as_object) }
    fn peers_mut(&mut self) -> &mut Map<String, Json> {
        let p = self.state.entry("peers").or_insert_with(|| json!({})); if !p.is_object() { *p = json!({}); }
        match p { Json::Object(m) => m, _ => unreachable!() }
    }
    fn peer(&self, id: &str) -> Option<Peer> { self.peers()?.get(id).filter(|v| v.is_object()).map(|v| Peer::from_json(id, v)) }
    fn near(&self, id: &str) -> Option<&Nearby> { self.nearby.iter().find(|n| n.id == id) }
    fn mark(&mut self, id: &str, paired: bool) { if let Some(n) = self.nearby.iter_mut().find(|n| n.id == id) { n.paired = paired; } }
    fn code(&self) -> Option<&str> { self.code.as_ref().filter(|c| c.1 > now()).map(|c| c.0.as_str()) }
}
/// Jedno uruchomienie serwera: znacznik końca (budzi wątek ogłoszeń) i gniazda.
struct Run { stop: Arc<Stop>, udp: Option<Arc<UdpSocket>>, http: Option<thread::JoinHandle<()>>, port: u16 }
#[derive(Default)]
struct Stop { m: Mutex<bool>, c: Condvar }
impl Stop {
    fn on(&self) -> bool { *lock(&self.m) }
    fn set(&self) { *lock(&self.m) = true; self.c.notify_all(); }
    fn wait(&self, d: Duration) { let g = lock(&self.m); drop(self.c.wait_timeout_while(g, d, |s| !*s)); }
}
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

/// `listen`: adres nasłuchu – wszystkie karty sieciowe; testy używają 127.0.0.1, żeby nie pytać zapory systemu.
pub struct Options { pub name: String, pub kind: String, pub port: u16, pub discovery: bool, pub discovery_port: u16, pub listen: Ipv4Addr }
impl Default for Options { fn default() -> Self { Options { name: "Komputer".into(), kind: "desktop".into(), port: HTTP_PORT, discovery: true, discovery_port: DISCOVERY_PORT, listen: Ipv4Addr::UNSPECIFIED } } }

struct Inner { path: PathBuf, /** nieodczytany plik (zablokowany, uszkodzony) – przed pierwszym zapisem idzie na bok */ unread: AtomicBool, h: Arc<dyn Handler>, o: Options, data: Mutex<Data>, run: Mutex<Option<Run>>, port: Mutex<Option<u16>>, place: Mutex<()> }
/// Uchwyt połączenia – klon wskazuje na to samo; można używać z każdego wątku.
#[derive(Clone)]
pub struct Link(Arc<Inner>);

/// Wynik obsługi żądania: kod i treść albo błąd bez odpowiedzi/z odpowiedzią.
enum Fail { Value(String), Device(String), Gone }
type Reply = Result<(u16, Json), Fail>;
fn err(code: u16, s: &str) -> Reply { Ok((code, json!({"error": s}))) }

impl Link {
    pub fn new(state_path: impl Into<PathBuf>, handler: Arc<dyn Handler>, o: Options) -> Link {
        let path = state_path.into();
        let (mut state, mut unread) = (Map::new(), true);
        for n in 0..5 {
            match fs::read(&path) {
                Ok(b) => { if let Some(Json::Object(m)) = parse_json(&b) { (state, unread) = (m, false); } break; }
                Err(e) if e.kind() == io::ErrorKind::NotFound => { unread = false; break; }
                Err(_) => if n < 4 { std::thread::sleep(Duration::from_millis(100)); }   // chwilowa blokada (antywirus, kopia zapasowa) nie może skasować tożsamości i sparowań
            }
        }
        let text = |m: &Map<String, Json>, k: &str| m.get(k).is_some_and(|v| v.as_str().is_some_and(|s| !s.is_empty()));
        // identyfikator trafia do nagłówków i nazwy certyfikatu – uszkodzony zapis nie może popsuć połączeń
        if !state.get("id").and_then(Json::as_str).is_some_and(good_token) { state.insert("id".into(), http::hex(&random::<8>()).into()); }
        if !text(&state, "name") { state.insert("name".into(), o.name.clone().into()); }
        if !text(&state, "type") { state.insert("type".into(), o.kind.clone().into()); }
        let mut d = Data { state, ..Default::default() }; d.peers_mut();
        Link(Arc::new(Inner { path, unread: unread.into(), h: handler, o, data: Mutex::new(d), run: Mutex::new(None), port: Mutex::new(None), place: Mutex::new(()) }))
    }
    fn data(&self) -> MutexGuard<'_, Data> { lock(&self.0.data) }
    fn h(&self) -> &dyn Handler { &*self.0.h }

    // --- stan ---
    fn write(&self, d: &Data) -> io::Result<()> {
        let tmp = self.0.path.with_extension("tmp"); let text = V::from(Json::Object(d.state.clone())).dumps(Some(1));
        let mut o = fs::OpenOptions::new(); o.write(true).create(true).truncate(true);
        #[cfg(unix)] { use std::os::unix::fs::{OpenOptionsExt, PermissionsExt}; o.mode(0o600); if tmp.exists() { let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600)); } }
        let mut f = o.open(&tmp)?; f.write_all(file_text(&text).as_bytes())?; drop(f);
        for n in 0.. {
            let aside = || { if self.0.unread.load(Ordering::Relaxed) { if self.0.path.exists() { let mut o = self.0.path.clone().into_os_string(); o.push(".uszkodzony"); fs::rename(&self.0.path, o)?; } self.0.unread.store(false, Ordering::Relaxed); } io::Result::Ok(()) };
            match aside().and_then(|_| fs::rename(&tmp, &self.0.path)) { Err(e) if n < 5 && matches!(e.kind(), io::ErrorKind::PermissionDenied | io::ErrorKind::ResourceBusy) => std::thread::sleep(Duration::from_millis(50)), r => return r }
        }
        Ok(())
    }
    pub fn save(&self) -> Result<(), LinkError> { let d = self.data(); Ok(self.write(&d)?) }
    pub fn id(&self) -> String { self.data().s("id") }
    pub fn name(&self) -> String { self.data().s("name") }
    pub fn kind(&self) -> String { self.data().s("type") }
    pub fn fp(&self) -> String { self.data().s("fp") }
    /// Port działającego serwera.
    pub fn port(&self) -> Option<u16> { *lock(&self.0.port) }
    pub fn set_name(&self, name: &str) {
        let n = cut(name.trim(), 60);
        { let mut d = self.data(); if !n.is_empty() { d.state.insert("name".into(), n.into()); } let _ = self.write(&d); }
        self.announce(false);
    }
    pub fn peers(&self) -> Vec<Peer> { let d = self.data(); d.peers().into_iter().flatten().filter(|x| x.1.is_object()).map(|(k, v)| Peer::from_json(k, v)).collect() }
    pub fn peer(&self, id: &str) -> Option<Peer> { self.data().peer(id) }
    pub fn nearby(&self) -> Vec<Nearby> { self.data().nearby.clone() }
    pub fn info(&self) -> Json {
        let f = self.h().features(); let port = self.port().unwrap_or(self.0.o.port); let d = self.data();
        json!({"luna": 1, "id": d.s("id"), "name": d.s("name"), "type": d.s("type"), "fp": d.s("fp"), "port": port, "features": f})
    }

    // --- start / stop ---
    pub fn ensure_cert(&self) -> Result<(), LinkError> {
        let mut d = self.data();
        if d.s("cert").is_empty() || d.s("key").is_empty() {
            let (c, k) = make_cert(&d.s("id"))?; d.state.insert("cert".into(), c.into()); d.state.insert("key".into(), k.into()); self.write(&d)?;
        }
        let der = CertificateDer::from_pem_slice(d.s("cert").as_bytes()).or_else(|_| msg("uszkodzony certyfikat urządzenia"))?;
        let fp = fingerprint(&der); if d.s("fp") != fp { d.state.insert("fp".into(), fp.into()); self.write(&d)?; }
        Ok(())
    }
    fn server_config(&self) -> Result<Arc<rustls::ServerConfig>, LinkError> {
        let d = self.data(); let bad = "uszkodzony certyfikat urządzenia";
        let cert = CertificateDer::from_pem_slice(d.s("cert").as_bytes()).or_else(|_| msg(bad))?;
        let key = PrivateKeyDer::from_pem_slice(d.s("key").as_bytes()).or_else(|_| msg(bad))?;
        let mut c = rustls::ServerConfig::builder_with_provider(http::provider()).with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12]).and_then(|b| b.with_no_client_auth().with_single_cert(vec![cert], key)).or_else(|e| msg(format!("{bad}: {e}")))?;
        c.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
        Ok(Arc::new(c))
    }
    pub fn running(&self) -> bool { lock(&self.0.run).is_some() }
    /// Czy działa wykrywanie urządzeń w sieci.
    pub fn discovering(&self) -> bool { lock(&self.0.run).as_ref().is_some_and(|r| r.udp.is_some()) }
    pub fn start(&self) -> Result<(), LinkError> {
        let mut run = lock(&self.0.run); if run.is_some() { return Ok(()); }
        self.ensure_cert()?; let cfg = self.server_config()?; let w = self.0.o.port;
        let mut ports = vec![]; if w != 0 { ports.extend((0..20).filter_map(|i| w.checked_add(i))); } ports.push(0);
        let Some(srv) = ports.into_iter().find_map(|p| TcpListener::bind((self.0.o.listen, p)).ok()) else { return msg("nie udało się otworzyć portu") };
        let port = srv.local_addr()?.port(); let stop = Arc::new(Stop::default());
        let (me, st) = (self.clone(), stop.clone());
        let http = thread::Builder::new().name("luna-link-http".into()).spawn(move || me.accept_loop(srv, cfg, &st))?;
        *lock(&self.0.port) = Some(port);
        let udp = if self.0.o.discovery { self.start_discovery(&stop).ok() } else { None };
        *run = Some(Run { stop, udp, http: Some(http), port });
        Ok(())
    }
    pub fn stop(&self) {
        let r = lock(&self.0.run).take();
        if let Some(mut r) = r {
            r.stop.set();
            // połączenie z samym sobą budzi pętlę przyjmowania – kończy się i zwalnia port
            if TcpStream::connect_timeout(&SocketAddrV4::new(if self.0.o.listen.is_unspecified() { Ipv4Addr::LOCALHOST } else { self.0.o.listen }, r.port).into(), Duration::from_secs(2)).is_ok() && let Some(t) = r.http.take() { let _ = t.join(); }
        }
        self.data().nearby.clear();
    }
    fn accept_loop(&self, srv: TcpListener, cfg: Arc<rustls::ServerConfig>, stop: &Stop) {
        loop {
            let c = srv.accept(); if stop.on() { return; }
            let Ok((s, SocketAddr::V4(a))) = c else { thread::sleep(Duration::from_millis(20)); continue };
            // uzgadnianie TLS w wątku żądania (z jego limitem czasu), nie w pętli – jedno zawieszone połączenie nie
            // może zablokować całego serwera; brak wątków = zerwane połączenie, a nie koniec Luny
            let (me, cfg) = (self.clone(), cfg.clone());
            let _ = thread::Builder::new().name("luna-link-req".into()).spawn(move || { let _ = me.serve(s, a.ip().to_string(), cfg); });
        }
    }
    /// Jedno żądanie na połączenie. Zerwane albo obce połączenie (np. skaner sieci) – zwykła rzecz, bez śladu.
    fn serve(&self, s: TcpStream, addr: String, cfg: Arc<rustls::ServerConfig>) -> io::Result<()> {
        let t = Some(Duration::from_secs(120)); s.set_read_timeout(t)?; s.set_write_timeout(t)?; let _ = s.set_nodelay(true);
        let conn = ServerConnection::new(cfg).map_err(io::Error::other)?;
        let mut req = Request::read(BufReader::with_capacity(16384, StreamOwned::new(conn, s)), addr)?;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.handle(&mut req)));
        let (code, body) = match r {   // błąd w Lunie nie może zabić serwera
            Ok(Ok(x)) => x, Ok(Err(Fail::Gone)) => return Ok(()),
            Ok(Err(Fail::Value(e))) => (400, json!({"error": e})), Ok(Err(Fail::Device(e))) => (500, json!({"error": format!("błąd urządzenia: {e}")})),
            Err(_) => (500, json!({"error": "błąd urządzenia: Exception"})),
        };
        req.respond(code, &V::from(body).dumps(None))
    }

    // --- wykrywanie ---
    fn start_discovery(&self, stop: &Arc<Stop>) -> io::Result<Arc<UdpSocket>> {
        use socket2::{Domain, Protocol, Socket, Type};
        let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?; s.set_reuse_address(true)?;
        #[cfg(unix)] { let _ = s.set_reuse_port(true); }
        let on = self.0.o.listen; if !on.is_unspecified() { s.set_multicast_if_v4(&on)?; }
        s.bind(&SocketAddrV4::new(on, self.0.o.discovery_port).into())?;
        let s: UdpSocket = s.into(); s.join_multicast_v4(&GROUP, &on)?; s.set_multicast_ttl_v4(1)?; s.set_read_timeout(Some(Duration::from_secs(1)))?;
        let s = Arc::new(s);
        let (me, u, st) = (self.clone(), s.clone(), stop.clone()); thread::Builder::new().name("luna-link-udp".into()).spawn(move || me.listen(&u, &st))?;
        let (me, u, st) = (self.clone(), s.clone(), stop.clone()); thread::Builder::new().name("luna-link-udp".into()).spawn(move || me.announce_loop(&u, &st))?;
        Ok(s)
    }
    fn send_packet(&self, u: &UdpSocket, reply: bool) {
        let port = self.port(); let v = { let d = self.data(); json!({"luna": 1, "id": d.s("id"), "name": d.s("name"), "type": d.s("type"), "port": port, "fp": d.s("fp"), "reply": reply}) };
        let _ = u.send_to(crate::util::ascii_json(&V::from(v).dumps(None)).as_bytes(), (GROUP, self.0.o.discovery_port));
    }
    pub fn announce(&self, reply: bool) { let u = lock(&self.0.run).as_ref().and_then(|r| r.udp.clone()); if let Some(u) = u { self.send_packet(&u, reply); } }
    fn announce_loop(&self, u: &UdpSocket, stop: &Stop) {
        while !stop.on() {
            self.send_packet(u, false);
            let gone = { let mut d = self.data(); let n = d.nearby.len(); d.nearby.retain(|x| now() - x.seen <= NEARBY_TTL); d.nearby.len() != n };
            if gone { self.h().nearby_changed(); }
            stop.wait(Duration::from_secs(ANNOUNCE_EVERY));
        }
    }
    fn listen(&self, u: &UdpSocket, stop: &Stop) {
        let mut buf = vec![0; 65535];
        while !stop.on() {
            let (n, addr) = match u.recv_from(&mut buf) {
                Ok(x) => x, Err(e) if matches!(e.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) => continue,
                Err(_) => { stop.wait(Duration::from_millis(200)); continue }   // chwilowy błąd sieci (np. zmiana Wi-Fi) nie kończy wykrywania
            };
            let Ok(d) = parse_json(&buf[..n]).ok_or(()) else { continue };
            let Some(id) = d.get("id").and_then(Json::as_str) else { continue };
            if d.get("luna").and_then(Json::as_f64) != Some(1.0) || id == self.id() || stop.on() { continue; }
            let port = match d.get("port") { None | Some(Json::Null) => HTTP_PORT, p => match port_of(p) { Some(p) => p, None => continue } };
            self.saw(id, &txt(&d, "name", "?"), &txt(&d, "type", "desktop"), &txt(&d, "fp", ""), &addr.ip().to_string(), port);
            if !V::from(d.get("reply").cloned().unwrap_or(Json::Null)).truthy() { self.send_packet(u, true); }
        }
    }
    /// Zapisuje urządzenie widziane w sieci.
    pub fn saw(&self, id: &str, name: &str, kind: &str, fp: &str, addr: &str, port: u16) {
        let new = {
            let mut d = self.data(); let t = now(); let paired = d.peers().is_some_and(|p| p.contains_key(id)); let i = d.nearby.iter().position(|n| n.id == id);
            if i.is_none() && !paired && d.nearby.len() >= MAX_NEARBY { return; }
            let old = i.map(|i| d.nearby[i].clone());
            // to samo urządzenie z dwoma różnymi certyfikatami naraz = ktoś w sieci się podszywa (parowanie kodem odmówi)
            let clash = old.as_ref().is_some_and(|o| (o.fp != fp && t - o.seen < NEARBY_TTL) || (o.clash && t - o.clash_t < 600.0));
            let clash_t = if clash && old.as_ref().is_none_or(|o| o.fp != fp) { t } else { old.as_ref().map_or(0.0, |o| o.clash_t) };
            let n = Nearby { id: id.into(), name: cut(name, 60), kind: kind.into(), fp: fp.into(), addr: addr.into(), port, seen: t, paired, clash, clash_t };
            // adres sparowanego urządzenia zapisuje dopiero udane połączenie z jego certyfikatem (request) – ogłoszenie
            // w sieci może wysłać każdy
            match i { Some(i) => { d.nearby[i] = n; false } None => { d.nearby.push(n); true } }
        };
        if new { self.h().nearby_changed(); }
    }

    // --- parowanie ---
    pub fn new_code(&self) -> String { let mut d = self.data(); Self::fresh_code(&mut d) }
    fn fresh_code(d: &mut Data) -> String { let c = format!("{:06}", random_below(1_000_000)); d.code = Some((c.clone(), now() + CODE_TTL)); d.code_fails = 0; c }
    /// Kod parowania, jeśli jeszcze działa.
    pub fn code(&self) -> Option<String> { self.data().code().map(str::to_owned) }
    pub fn pair_uri(&self) -> String {
        let (ips, port) = (local_ips(), self.port()); let mut d = self.data();
        let code = match d.code() { Some(c) => c.to_owned(), None => Self::fresh_code(&mut d) };
        let v = json!({"v": 1, "id": d.s("id"), "name": d.s("name"), "type": d.s("type"), "ips": ips, "port": port, "fp": d.s("fp"), "code": code});
        format!("luna://pair?d={}", b64u(crate::util::ascii_json(&V::from(v).compact()).as_bytes()))
    }
    pub fn parse_pair_uri(uri: &str) -> Result<Json, LinkError> {
        uri.trim().strip_prefix("luna://pair?d=").filter(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'))
            .and_then(unb64u).and_then(|b| parse_json(&b)).filter(Json::is_object).map_or_else(|| msg("to nie jest kod parowania Luny"), Ok)
    }
    fn accept_pair(&self, d: &Json, addr: &str) -> Result<Json, LinkError> {
        let port = match d.get("port") { None | Some(Json::Null) => Some(HTTP_PORT), p => port_of(p) };
        let (peer, out) = {
            let mut s = self.data();
            if !s.code().is_some_and(|c| same(&txt(d, "code", ""), c)) {
                s.code_fails += 1; if s.code_fails >= 5 { s.code = None; }   // zgadywanie kodu: po 5 próbach kod przestaje działać
                return msg("zły albo nieważny kod parowania");
            }
            let (id, fp) = (txt(d, "id", ""), txt(d, "fp", ""));
            let (true, true, Some(port)) = (is_hex(&id, 16), is_hex(&fp, 64), port) else { return msg("niepoprawne dane urządzenia") };
            s.code = None;   // jednorazowy
            let peer = Peer { name: cut(&txt(d, "name", "?"), 60), kind: txt(d, "type", "phone"), fp, token: Some(b64u(&random::<32>())), addr: Some(addr.into()), port, since: now() as i64, id };
            s.peers_mut().insert(peer.id.clone(), peer.json()); s.mark(&peer.id, true); self.write(&s)?;
            let out = json!({"token": peer.token, "id": s.s("id"), "name": s.s("name"), "type": s.s("type"), "fp": s.s("fp")}); (peer, out)
        };
        self.h().on_paired(&peer); Ok(out)
    }
    /// Sparuj się z urządzeniem pokazującym kod (adres z QR albo z listy wykrytych).
    pub fn pair_with(&self, addr: &str, port: u16, fp: &str, code: &str) -> Result<Peer, LinkError> {
        let my_port = self.port();
        let body = {
            let d = self.data();
            if d.nearby.iter().find(|n| n.fp == fp).is_some_and(|n| n.clash) {   // kod wpisany ręcznie mógłby trafić do podszywającego się urządzenia
                return msg("w tej sieci dwa urządzenia podają się za to samo – sparuj je kodem QR");
            }
            json!({"id": d.s("id"), "name": d.s("name"), "type": d.s("type"), "fp": d.s("fp"), "port": my_port, "code": code})
        };
        let r = self.call(addr, port, fp, "POST", "/v1/pair", Some(&body), None, Duration::from_secs(10))?;
        let (id, token) = (txt(&r, "id", ""), r.get("token").and_then(Json::as_str).unwrap_or("").to_owned());
        if r.get("fp").and_then(Json::as_str) != Some(fp) || !good_token(&token) || !is_hex(&id, 16) { return msg("urządzenie odpowiedziało niepoprawnie"); }
        let p = Peer { name: cut(&txt(&r, "name", "?"), 60), kind: txt(&r, "type", "desktop"), fp: fp.into(), token: Some(token), addr: Some(addr.into()), port, since: now() as i64, id };
        { let mut d = self.data(); d.peers_mut().insert(p.id.clone(), p.json()); d.mark(&p.id, true); self.write(&d)?; }
        self.h().on_paired(&p); Ok(p)
    }
    pub fn pair_from_uri(&self, uri: &str) -> Result<Peer, LinkError> {
        let d = Self::parse_pair_uri(uri)?; let mut last = "None".to_owned();
        let Some(port) = port_of(d.get("port")) else { return msg("to nie jest kod parowania Luny") };
        for ip in d.get("ips").and_then(Json::as_array).into_iter().flatten().filter_map(Json::as_str) {
            match self.pair_with(ip, port, &txt(&d, "fp", ""), &txt(&d, "code", "")) { Ok(p) => return Ok(p), Err(e) => last = e.to_string() }
        }
        msg(format!("nie udało się połączyć z „{}” ({last})", txt(&d, "name", "?")))
    }
    /// Usuwa sparowanie; `tell` – powiadom też drugie urządzenie.
    pub fn forget(&self, id: &str, tell: bool) {
        let Some(p) = self.peer(id) else { return };
        if tell { let _ = self.request(id, "POST", "/v1/unpair", Some(&json!({})), Duration::from_secs(4)); }
        self.drop_peer(id); self.h().on_unpaired(&p);
    }
    fn drop_peer(&self, id: &str) { let mut d = self.data(); d.peers_mut().shift_remove(id); d.mark(id, false); let _ = self.write(&d); }
    pub fn rename_peer(&self, id: &str, name: &str) { self.edit_peer(id, |p| { p.insert("name".into(), cut(name, 60).into()); }); }
    /// Ostatni znany adres urządzenia.
    pub fn set_peer_addr(&self, id: &str, addr: &str, port: u16) { self.edit_peer(id, |p| { p.insert("addr".into(), addr.into()); p.insert("port".into(), port.into()); }); }
    fn edit_peer(&self, id: &str, f: impl FnOnce(&mut Map<String, Json>)) { let mut d = self.data(); if let Some(Json::Object(p)) = d.peers_mut().get_mut(id) { f(p); let _ = self.write(&d); } }

    // --- klient ---
    fn conn(&self, addr: &str, port: u16, fp: &str, timeout: Duration) -> Result<StreamOwned<ClientConnection, TcpStream>, LinkError> {
        let mut last = io::Error::from(io::ErrorKind::AddrNotAvailable); let mut sock = None;
        for a in (addr, port).to_socket_addrs()? { match TcpStream::connect_timeout(&a, timeout) { Ok(s) => { sock = Some(s); break; } Err(e) => last = e } }
        let Some(mut s) = sock else { return Err(last.into()) };
        s.set_read_timeout(Some(timeout))?; s.set_write_timeout(Some(timeout))?; let _ = s.set_nodelay(true);
        let name = ServerName::try_from("luna.invalid").map_err(io::Error::other)?;   // nazwa nie jest wysyłana ani sprawdzana – liczy się odcisk
        let mut c = ClientConnection::new(http::client_config(fp), name).map_err(io::Error::other)?;
        while c.is_handshaking() { if c.complete_io(&mut s)? == (0, 0) { return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into()); } }
        Ok(StreamOwned::new(c, s))
    }
    #[allow(clippy::too_many_arguments)]
    fn head(&self, addr: &str, port: u16, method: &str, path: &str, token: Option<&str>, len: Option<u64>, kind: &str) -> Result<String, LinkError> {
        let id = self.id(); if !good_token(&id) || token.is_some_and(|t| !good_token(t)) { return msg("niepoprawny token urządzenia"); }
        let mut o = format!("{method} {path} HTTP/1.1\r\nHost: {addr}:{port}\r\nAccept-Encoding: identity\r\n");
        if let Some(n) = len { o += &format!("Content-Length: {n}\r\n"); }
        o += &format!("X-Luna-Id: {id}\r\nUser-Agent: Luna-Link/1\r\n"); if let Some(t) = token { o += &format!("X-Luna-Token: {t}\r\n"); }
        Ok(o + &format!("Content-Type: {kind}\r\n\r\n"))
    }
    /// Pojedyncze żądanie do urządzenia o znanym odcisku certyfikatu.
    #[allow(clippy::too_many_arguments)]
    pub fn call(&self, addr: &str, port: u16, fp: &str, method: &str, path: &str, body: Option<&Json>, token: Option<&str>, timeout: Duration) -> Result<Json, LinkError> {
        let data = body.map(|b| V::from(b.clone()).dumps(None).into_bytes()); let len = data.as_ref().map(|d| d.len() as u64).or((method != "GET").then_some(0));
        let head = self.head(addr, port, method, path, token, len, "application/json")?;
        let mut c = self.conn(addr, port, fp, timeout)?;
        let sent = c.write_all(head.as_bytes()).and_then(|_| c.write_all(data.as_deref().unwrap_or_default())).and_then(|_| c.flush());
        let r = match (Response::read(&mut BufReader::new(&mut c)), sent) { (Ok(r), _) => r, (Err(_), Err(e)) | (Err(e), Ok(())) => return Err(e.into()) };
        c.conn.send_close_notify(); let _ = c.flush();
        r.json()
    }
    /// Adresy do wypróbowania: z ostatniego ogłoszenia, potem zapamiętany.
    pub fn addresses(&self, id: &str) -> Vec<(String, u16)> {
        let d = self.data(); let p = d.peer(id); let mut out = vec![];
        if let (Some(n), Some(p)) = (d.near(id), &p) && n.fp == p.fp { out.push((n.addr.clone(), n.port)); }
        if let Some(p) = p && let Some(a) = p.addr { let x = (a, p.port); if !out.contains(&x) { out.push(x); } }
        out
    }
    pub fn reachable(&self, id: &str) -> bool { self.data().near(id).is_some() }
    pub fn request(&self, id: &str, method: &str, path: &str, body: Option<&Json>, timeout: Duration) -> Result<Json, LinkError> {
        let Some(p) = self.peer(id) else { return msg("urządzenie nie jest sparowane") };
        let mut last = LinkError::Msg("urządzenie nie jest w tej sieci".into());
        for (addr, port) in self.addresses(id) {
            match self.call(&addr, port, &p.fp, method, path, body, Some(p.token.as_deref().unwrap_or_default()), timeout) {
                Ok(r) => { if p.addr.as_deref() != Some(&addr) || p.port != port { self.set_peer_addr(id, &addr, port); } return Ok(r); }
                Err(e @ LinkError::Msg(_)) => return Err(e),
                Err(e) => last = e,   // pod tym adresem jest kto inny – następny znany adres
            }
        }
        Err(wrap(last))
    }

    // skróty
    pub fn open_on(&self, id: &str, url: &str, title: &str) -> Result<Json, LinkError> { self.request(id, "POST", "/v1/open", Some(&json!({"url": url, "title": title})), Duration::from_secs(10)) }
    pub fn tabs_of(&self, id: &str) -> Result<Json, LinkError> { Ok(self.request(id, "GET", "/v1/tabs", None, Duration::from_secs(6))?.get("tabs").cloned().unwrap_or_else(|| json!([]))) }
    pub fn clip_to(&self, id: &str, text: &str) -> Result<Json, LinkError> { self.request(id, "POST", "/v1/clip", Some(&json!({"text": text})), Duration::from_secs(10)) }
    pub fn sync_with(&self, id: &str, payload: &Json) -> Result<Json, LinkError> { self.request(id, "POST", "/v1/sync", Some(payload), Duration::from_secs(60)) }
    pub fn remote(&self, id: &str, cmd: &str, value: Json) -> Result<Json, LinkError> { self.request(id, "POST", "/v1/remote", Some(&json!({"cmd": cmd, "value": value})), Duration::from_secs(5)) }
    pub fn notify(&self, id: &str, title: &str, body: &str, kind: &str) -> Result<Json, LinkError> { self.request(id, "POST", "/v1/notify", Some(&json!({"title": title, "body": body, "kind": kind})), Duration::from_secs(5)) }
    pub fn approve(&self, id: &str, what: &str, detail: &str) -> Result<bool, LinkError> { let r = self.request(id, "POST", "/v1/approve", Some(&json!({"what": what, "detail": detail})), Duration::from_secs(70))?; Ok(V::from(r).get("ok").truthy()) }

    /// Wysyła pliki; zwraca liczbę wysłanych. `progress(wysłane bajty, wszystkie bajty, nazwa pliku)`, `cancel()` → przerwij.
    pub fn send_files(&self, target: &Target, paths: &[PathBuf], progress: &dyn Fn(u64, u64, &str), cancel: &dyn Fn() -> bool) -> Result<usize, LinkError> {
        let (addrs, fp, token) = match target {
            Target::Paired(id) => { let Some(p) = self.peer(id) else { return msg("urządzenie nie jest sparowane") }; (self.addresses(id), p.fp, Some(p.token.unwrap_or_default())) }
            Target::Near { addr, port, fp } => (vec![(addr.clone(), *port)], fp.clone(), None),
        };
        let token = token.as_deref(); let mut buf = vec![0; CHUNK]; let mut files = vec![]; let mut sizes = vec![];
        for p in paths {
            let mut f = fs::File::open(p)?; let mut h = ring::digest::Context::new(&ring::digest::SHA256); let mut size = 0u64;
            loop { let n = f.read(&mut buf)?; if n == 0 { break; } h.update(&buf[..n]); size += n as u64; if cancel() { return msg("przerwano"); } }
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            files.push(json!({"name": name, "size": size, "sha256": http::hex(h.finish().as_ref()), "type": mime(&name)})); sizes.push((size, name));
        }
        let total = sizes.iter().map(|s| s.0).sum(); let offer = json!({"files": files}); let mut last = LinkError::Msg("urządzenie nie jest w tej sieci".into()); let mut got = None;
        for (a, p) in addrs {
            match self.call(&a, p, &fp, "POST", "/v1/files", Some(&offer), token, Duration::from_secs(75)) { Ok(r) => { got = Some((r, a, p)); break; } Err(e @ LinkError::Msg(_)) => return Err(e), Err(e) => last = e }
        }
        let Some((r, addr, port)) = got else { return Err(wrap(last)) };
        let sess = txt(&r, "session", ""); let (mut done, mut sent) = (0u64, 0);
        if sess.is_empty() || sess.len() > 64 || !sess.bytes().all(|c| c.is_ascii_alphanumeric()) { return msg("urządzenie odpowiedziało niepoprawnie"); }
        for i in r.get("accept").and_then(Json::as_array).into_iter().flatten() {
            if cancel() { return msg("przerwano"); }
            let Some(i) = py_int(i).and_then(|i| usize::try_from(i).ok()).filter(|i| *i < paths.len()) else { return msg("urządzenie odpowiedziało niepoprawnie") };
            let (size, name) = &sizes[i]; let mut f = fs::File::open(&paths[i])?.take(*size); let mut left = *size;
            let head = self.head(&addr, port, "PUT", &format!("/v1/files/{sess}/{i}"), token, Some(*size), "application/octet-stream")?;
            let mut c = self.conn(&addr, port, &fp, Duration::from_secs(30))?; let mut out = c.write_all(head.as_bytes());
            while out.is_ok() && left > 0 {
                let n = f.read(&mut buf)?; if n == 0 { return msg("plik zmienił się w czasie wysyłania"); }
                if cancel() { return msg("przerwano"); }
                out = c.write_all(&buf[..n]); if out.is_ok() { left -= n as u64; done += n as u64; progress(done, total, name); }
            }
            let out = out.and_then(|_| c.flush());
            // odbiorca mógł odmówić w trakcie wysyłania – jego opis błędu jest ważniejszy niż zerwane połączenie
            let r = match (Response::read(&mut BufReader::new(&mut c)), out) { (Ok(r), Ok(())) => r, (Ok(r), Err(_)) if r.status >= 400 => r, (_, Err(e)) | (Err(e), _) => return Err(e.into()) };
            r.json()?; sent += 1; c.conn.send_close_notify(); let _ = c.flush();
        }
        Ok(sent)
    }

    // --- serwer: obsługa żądań ---
    fn auth(&self, req: &Request) -> Option<Peer> {
        let mut p = self.peer(req.header("x-luna-id")?)?; let (tok, want) = (req.header("x-luna-token")?, p.token.as_deref()?);
        if tok.is_empty() || !same(tok, want) { return None; }
        p.addr = Some(req.addr.clone()); Some(p)
    }
    fn read_json(req: &mut Request, max: u64) -> Result<Json, Fail> {
        let n = req.length(0)?; if n < 0 || n as u64 > max { return Err(Fail::Value("za duże żądanie".into())); }
        let mut b = vec![]; req.body(n as u64).read_to_end(&mut b).map_err(|_| Fail::Gone)?; if b.len() as i64 != n { return Err(Fail::Gone); }
        Ok(parse_json(&b).filter(Json::is_object).unwrap_or_else(|| json!({})))
    }
    fn handle(&self, req: &mut Request) -> Reply {
        let peer = self.auth(req); let (m, path) = (req.method.clone(), req.path.clone());
        match (m.as_str(), path.as_str()) {
            ("GET", "/v1/info") => return Ok((200, self.info())),
            ("POST", "/v1/pair") => { let d = Self::read_json(req, MAX_PAIR)?; return match self.accept_pair(&d, &req.addr) { Ok(r) => Ok((200, r)), Err(LinkError::Os(_)) => Err(Fail::Device("OSError".into())), Err(e) => err(403, &e.to_string()) }; }
            ("PUT", p) if p.starts_with("/v1/files/") => return self.receive_file(req, p, peer.as_ref()),
            ("POST", "/v1/files") => return self.offer(req, peer.as_ref()),
            _ => {}
        }
        let Some(peer) = peer else { return err(401, "urządzenie nie jest sparowane") };
        { let mut d = self.data(); if let Some(Json::Object(p)) = d.peers_mut().get_mut(&peer.id) && p.get("addr").and_then(Json::as_str) != Some(&req.addr) { p.insert("addr".into(), req.addr.clone().into()); let _ = self.write(&d); } }
        let feat = match (m.as_str(), path.as_str()) {
            ("POST", "/v1/unpair") => { self.drop_peer(&peer.id); self.h().on_unpaired(&peer); return Ok((200, json!({}))); }
            ("GET", "/v1/tabs") => "tabs",
            ("POST", "/v1/open" | "/v1/clip" | "/v1/sync" | "/v1/remote" | "/v1/notify" | "/v1/approve") => &path[4..],
            _ => return err(404, "nieznane żądanie"),
        };
        if !self.h().allowed(feat, Some(&peer)) { return err(403, "ta funkcja jest wyłączona na tym urządzeniu"); }
        let d = if m == "POST" { Self::read_json(req, MAX_JSON)? } else { json!({}) }; let t = |k: &str| txt(&d, k, "");
        let h = self.h(); let mut out = json!({});
        match feat {
            "open" => { let url = t("url"); if !is_http(&url) { return err(400, "można otwierać tylko adresy http(s)"); } h.on_open(&peer, &url, &t("title")); }
            "tabs" => out = json!({"tabs": h.get_tabs(&peer)}),
            "clip" => h.on_clip(&peer, &cut(&t("text"), 1_000_000)),
            "sync" => { let r = h.on_sync(&peer, d).map_err(Fail::Device)?; if r.is_object() { out = r; } }
            "remote" => h.on_remote(&peer, &t("cmd"), d.get("value").unwrap_or(&Json::Null)),
            "notify" => h.on_notify(&peer, &cut(&t("title"), 200), &cut(&t("body"), 1000), &t("kind")),
            _ => out = json!({"ok": h.on_approve(&peer, &t("what"), &t("detail"))}),
        }
        Ok((200, out))
    }
    fn offer(&self, req: &mut Request, peer: Option<&Peer>) -> Reply {
        if !self.h().allowed(if peer.is_none() { "files_unpaired" } else { "files" }, peer) { return err(403, "to urządzenie nie przyjmuje plików"); }
        let d = Self::read_json(req, MAX_JSON)?;
        let Some(files) = d.get("files").and_then(Json::as_array).filter(|f| !f.is_empty() && f.len() <= 1000) else { return err(400, "brak plików") };
        let mut clean = vec![];
        for f in files {
            let size = if let Some(s) = f.get("size") { py_int(s) } else { Some(0) }; let name = f.get("name").filter(|n| V::from((*n).clone()).truthy()).map(py_text).unwrap_or_default();
            let (true, Some(size)) = (f.is_object(), size.filter(|s| *s >= 0)) else { return err(400, "niepoprawny opis pliku") };
            clean.push(FileMeta { name: safe_name(&name), size, sha256: txt(f, "sha256", "").to_lowercase(), kind: cut(&txt(f, "type", ""), 100) });
        }
        let sender = peer.cloned().unwrap_or_else(|| {
            let id = req.header("x-luna-id").unwrap_or(""); let d = self.data(); let n = d.near(id);
            Peer { id: cut(id, 32), name: n.map_or_else(|| req.addr.clone(), |n| n.name.clone()), kind: n.map(|n| n.kind.clone()).unwrap_or_default(), fp: String::new(), token: None, addr: Some(req.addr.clone()), port: HTTP_PORT, since: 0 }
        });
        let mut acc = self.h().offer_files(&sender, &clean); acc.retain(|i| *i < clean.len());
        if acc.is_empty() { return err(403, "odbiorca odrzucił pliki"); }
        let sid = http::hex(&random::<12>()); let mut d = self.data(); let t = now();
        d.sessions.retain(|_, s| s.until >= t || s.active > 0);   // porzucone przesyłania
        d.sessions.insert(sid.clone(), Session { files: clean, accept: acc.iter().copied().collect(), active: 0, sender, peer: peer.map(|p| p.id.clone()), addr: req.addr.clone(), until: t + 3600.0, paths: vec![] });
        Ok((200, json!({"session": sid, "accept": acc})))
    }
    fn receive_file(&self, req: &mut Request, path: &str, peer: Option<&Peer>) -> Reply {
        let part = path["/v1/files/".len()..].split_once('/').filter(|(s, i)| is_hex(s, 24) && !i.is_empty() && i.bytes().all(|c| c.is_ascii_digit()));
        let Some((sid, i)) = part else { return err(403, "nieznana albo wygasła sesja") }; let i = i.parse().unwrap_or(usize::MAX);
        let size = req.length(-1)?;
        let (f, sender) = {
            let mut d = self.data();
            let Some(s) = d.sessions.get_mut(sid).filter(|s| s.until >= now() && s.addr == req.addr && s.peer.as_ref().is_none_or(|p| peer.is_some_and(|x| x.id == *p))) else { return err(403, "nieznana albo wygasła sesja") };
            if !s.accept.remove(&i) { return err(403, "ten plik nie został przyjęty"); }
            let f = s.files[i].clone(); if size != f.size { return err(400, "zły rozmiar pliku"); }
            s.active += 1; (f, s.sender.clone())
        };
        let r = self.store_file(req, &f);
        let dest = match r {
            Ok(p) => p,
            Err(e) => {   // nadawca po błędzie nie wysyła reszty – koniec sesji i komunikat o tym, co już dotarło
                let s = self.data().sessions.remove(sid); if let Some(s) = s && !s.paths.is_empty() { self.h().on_files_done(&s.sender, &s.paths); }
                return err(400, &format!("plik odrzucony: {e}"));
            }
        };
        self.h().on_file(&sender, &dest, &f);
        let done = {
            let mut d = self.data();
            let end = d.sessions.get_mut(sid).is_some_and(|s| { s.paths.push(dest.clone()); s.active -= 1; s.accept.is_empty() && s.active == 0 });
            if end { d.sessions.remove(sid) } else { None }
        };
        if let Some(s) = done { self.h().on_files_done(&s.sender, &s.paths); }
        Ok((200, json!({"saved": dest.file_name().map(|n| n.to_string_lossy().into_owned())})))
    }
    /// Treść pliku → plik „.czesc”, sprawdzenie sumy, dopiero potem właściwa nazwa.
    fn store_file(&self, req: &mut Request, f: &FileMeta) -> Result<PathBuf, String> {
        let io = |e: io::Error| os_text(&e); let folder = self.h().files_dir(); fs::create_dir_all(&folder).map_err(io)?;
        let first = unique_path(&folder, &f.name).with_file_name_added(".czesc"); let open = |p: &Path| fs::OpenOptions::new().write(true).create_new(true).open(p);
        let (part, mut out) = match open(&first) {   // ta sama nazwa z dwóch przesyłań naraz – osobne pliki tymczasowe
            Ok(o) => (first, o), Err(e) if e.kind() == io::ErrorKind::AlreadyExists => { let p = folder.join(format!("{}.czesc", http::hex(&random::<6>()))); let o = open(&p).map_err(io)?; (p, o) }
            Err(e) => return Err(io(e)),
        };
        let r = (|| {
            let mut h = ring::digest::Context::new(&ring::digest::SHA256); let mut left = f.size as u64; let mut buf = vec![0; CHUNK.min(left as usize).max(1)]; let mut body = req.body(left);
            while left > 0 { let n = body.read(&mut buf).map_err(io)?; if n == 0 { return Err("połączenie przerwane".into()); } out.write_all(&buf[..n]).map_err(io)?; h.update(&buf[..n]); left -= n as u64; }
            if !f.sha256.is_empty() && http::hex(h.finish().as_ref()) != f.sha256 { return Err("suma kontrolna się nie zgadza".into()); }
            drop(out);
            let _g = lock(&self.0.place);   // wybór wolnej nazwy i podmiana razem – nic nie zostanie nadpisane
            let dest = unique_path(&folder, &f.name); fs::rename(&part, &dest).map_err(io)?; Ok(dest)
        })();
        if r.is_err() { let _ = fs::remove_file(&part); }
        r
    }
}
trait AddName { fn with_file_name_added(&self, s: &str) -> PathBuf; }
impl AddName for PathBuf { fn with_file_name_added(&self, s: &str) -> PathBuf { let mut n = self.file_name().unwrap_or_default().to_owned(); n.push(s); self.with_file_name(n) } }
impl From<Fail> for LinkError { fn from(f: Fail) -> Self { LinkError::Msg(match f { Fail::Value(s) | Fail::Device(s) => s, Fail::Gone => "połączenie przerwane".into() }) } }
impl Request { fn length(&self, none: i64) -> Result<i64, Fail> { match self.header("content-length") { None | Some("") => Ok(none), Some(s) => s.trim().parse().map_err(|_| Fail::Value(format!("invalid literal for int() with base 10: '{}'", cut(s, 40)))) } } }

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn nazwy() {
        for (a, b) in [("../../etc/passwd", "passwd"), ("", "plik"), ("...", "plik"), (".ukryty", "ukryty"), ("zdjęcie 1.jpg", "zdjęcie 1.jpg"), ("a\u{1}b", "a_b")] { assert_eq!(safe_name(a), b, "{a}"); }
        if cfg!(windows) { for (a, b) in [("ab:c?.txt", "ab_c_.txt"), (r"..\..\x.exe", "x.exe"), (r"C:\x\y.txt", "y.txt"), ("C:foo", "foo"), (r"\\srv\udzial\a.txt", "a.txt"), (r"\\srv\udzial", "plik")] { assert_eq!(safe_name(a), b, "{a}"); } }
        assert_eq!(safe_name(&"ż".repeat(300)).chars().count(), 180);
    }
    #[test] fn podszywanie_sie() {
        let d = tempfile::tempdir().unwrap(); let l = Link::new(d.path().join("s.json"), Arc::new(NoHandler), Options { port: 0, discovery: false, ..Default::default() });
        let (a, b) = ("a".repeat(64), "b".repeat(64)); l.saw("0123456789abcdef", "X", "phone", &a, "10.0.0.2", 1); assert!(!l.nearby()[0].clash);
        l.saw("0123456789abcdef", "X", "phone", &b, "10.0.0.3", 1); assert!(l.nearby()[0].clash);
        l.saw("0123456789abcdef", "X", "phone", &b, "10.0.0.3", 1); assert!(l.nearby()[0].clash);
        assert!(l.pair_with("127.0.0.1", 9, &b, "1").unwrap_err().to_string().contains("dwa urządzenia"));
        for i in 0..MAX_NEARBY + 50 { l.saw(&format!("{i:016x}"), "X", "phone", &a, "10.0.0.2", 1); } assert_eq!(l.nearby().len(), MAX_NEARBY);
    }
    /// Plik stanu zablokowany na chwilę, dłużej i ucięty: tożsamość i sparowania nie giną.
    #[test] fn stan_na_dysku() {
        let d = tempfile::tempdir().unwrap(); let f = d.path().join("s.json"); let mk = || Link::new(&f, Arc::new(NoHandler), Options { port: 0, discovery: false, ..Default::default() }); let old = d.path().join("s.json.uszkodzony");
        let id = { let l = mk(); l.set_name("A"); l.id() }; assert_eq!(mk().id(), id); assert!(!old.exists());
        #[cfg(windows)] {
            use std::os::windows::fs::OpenOptionsExt; let lock = || fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
            let h = lock(); let t = thread::spawn(move || { thread::sleep(Duration::from_millis(250)); drop(h); }); assert_eq!(mk().id(), id); t.join().unwrap();
            let h = lock(); let l = mk(); drop(h); assert_ne!(l.id(), id); l.set_name("B"); assert!(fs::read_to_string(&old).unwrap().contains(&id)); assert_eq!(mk().name(), "B");
            let id = l.id(); let h = lock(); let t = thread::spawn(move || { thread::sleep(Duration::from_millis(120)); drop(h); }); l.set_name("C"); t.join().unwrap(); assert_eq!((mk().name(), mk().id()), ("C".into(), id));
        }
        fs::write(&f, "{\"id\": \"abc").unwrap(); let l = mk(); assert_eq!(l.id().len(), 16); l.set_name("D"); assert_eq!(mk().name(), "D"); assert_eq!(fs::read_to_string(&old).unwrap(), "{\"id\": \"abc");
    }
    #[test] fn kod_qr() {
        let d = tempfile::tempdir().unwrap(); let l = Link::new(d.path().join("s.json"), Arc::new(NoHandler), Options { name: "Zażółć 😀".into(), port: 0, discovery: false, ..Default::default() });
        let u = l.pair_uri(); let v = Link::parse_pair_uri(&format!(" {u}\n")).unwrap(); assert_eq!(v["name"], "Zażółć 😀"); assert_eq!(v["code"].as_str(), l.code().as_deref());
        for z in ["", "luna://pair?d=", "luna://pair?d=!!", "luna://pair?d=W10", "http://x"] { assert!(Link::parse_pair_uri(z).is_err(), "{z}"); }
    }
    struct Odbior(PathBuf, Mutex<usize>);
    impl Handler for Odbior {
        fn allowed(&self, _: &str, _: Option<&Peer>) -> bool { true } fn offer_files(&self, _: &Peer, f: &[FileMeta]) -> Vec<usize> { (0..f.len()).collect() } fn files_dir(&self) -> PathBuf { self.0.clone() } fn on_files_done(&self, _: &Peer, p: &[PathBuf]) { *lock(&self.1) += p.len(); }
        fn on_clip(&self, _: &Peer, _: &str) { panic!("błąd w oknie") }
    }
    /// Zajęty port → następny; ponowny start; ta sama nazwa z kilku przesyłań naraz; błąd w Lunie nie zabija serwera.
    #[test] fn serwer() {
        let d = tempfile::tempdir().unwrap(); let zajety = TcpListener::bind("127.0.0.1:0").unwrap(); let port = zajety.local_addr().unwrap().port(); let h = Arc::new(Odbior(d.path().join("in"), Mutex::new(0)));
        let o = |port| Options { port, discovery: false, listen: Ipv4Addr::LOCALHOST, ..Default::default() }; let a = Link::new(d.path().join("a.json"), h.clone(), o(port)); a.start().unwrap(); assert_ne!(a.port(), Some(port));
        let p = a.port().unwrap(); a.stop(); assert!(!a.running()); drop(TcpListener::bind(("127.0.0.1", p)).unwrap()); a.start().unwrap(); let p = a.port().unwrap();
        let b = Link::new(d.path().join("b.json"), Arc::new(NoHandler), o(0)); b.ensure_cert().unwrap(); b.pair_with("127.0.0.1", p, &a.fp(), &a.new_code()).unwrap(); assert!(b.clip_to(&a.id(), "x").unwrap_err().to_string().starts_with("błąd urządzenia"));
        let t: Vec<_> = (0..8u8).map(|i| { let (b, id, f) = (b.clone(), a.id(), d.path().join(format!("{i}")).join("to samo.bin")); fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(&f, vec![i; 300_000]).unwrap(); thread::spawn(move || b.send_files(&Target::from(id.as_str()), &[f], &|_, _, _| {}, &|| false).unwrap()) }).collect();
        assert_eq!(t.into_iter().map(|t| t.join().unwrap()).sum::<usize>(), 8); assert_eq!(*lock(&h.1), 8);
        let mut got: Vec<Vec<u8>> = fs::read_dir(&h.0).unwrap().map(|e| fs::read(e.unwrap().path()).unwrap()).collect(); got.sort(); assert_eq!(got, (0..8u8).map(|i| vec![i; 300_000]).collect::<Vec<_>>()); a.stop();
    }
}
