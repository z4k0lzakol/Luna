//! Mały serwer i klient HTTP/1.1 nad TLS dla Luna Link: jedno żądanie na połączenie, ścisłe limity nagłówków.
use crate::link::{LinkError, MAX_JSON};
use rustls::{ClientConfig, DigitallySignedStruct, ServerConnection, SignatureScheme, StreamOwned, client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier}, crypto::CryptoProvider, pki_types::{CertificateDer, ServerName, UnixTime}};
use serde_json::{Value as Json, json};
use std::{io::{self, BufRead, BufReader, Read, Write}, net::{Shutdown, TcpStream}, sync::{Arc, OnceLock}, time::{Duration, Instant}};
use subtle::ConstantTimeEq;

const MAX_LINE: u64 = 65536;
const MAX_HEADERS: usize = 100;

pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
/// ring: bez dodatkowych narzędzi do budowania (rustls poleca aws-lc-rs ze względu na wymianę kluczy odporną na komputery kwantowe).
#[allow(deprecated)]
pub fn provider() -> Arc<CryptoProvider> { static P: OnceLock<Arc<CryptoProvider>> = OnceLock::new(); P.get_or_init(|| Arc::new(rustls::crypto::ring::default_provider())).clone() }

/// Zamiast urzędu certyfikacji: odcisk SHA-256 certyfikatu musi być dokładnie ten zapamiętany. Podpis w uzgadnianiu TLS
/// jest sprawdzany zawsze – sam certyfikat jest jawny, dopiero podpis dowodzi posiadania klucza.
#[derive(Debug)]
struct Pinned(String);
impl ServerCertVerifier for Pinned {
    fn verify_server_cert(&self, cert: &CertificateDer, _: &[CertificateDer], _: &ServerName, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        if self.0.len() == 64 && bool::from(crate::link::fingerprint(cert).as_bytes().ct_eq(self.0.as_bytes())) { Ok(ServerCertVerified::assertion()) }
        else { Err(rustls::CertificateError::ApplicationVerificationFailure.into()) }
    }
    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> { rustls::crypto::verify_tls12_signature(m, c, d, &provider().signature_verification_algorithms) }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> { rustls::crypto::verify_tls13_signature(m, c, d, &provider().signature_verification_algorithms) }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> { provider().signature_verification_algorithms.supported_schemes() }
}
pub fn client_config(fp: &str) -> Arc<ClientConfig> {
    #[allow(clippy::unwrap_used)]   // stałe wersje TLS obsługiwane przez ring
    let b = ClientConfig::builder_with_provider(provider()).with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12]).unwrap();
    let mut c = b.dangerous().with_custom_certificate_verifier(Arc::new(Pinned(fp.into()))).with_no_client_auth();
    c.enable_sni = false; c.resumption = rustls::client::Resumption::disabled();   // odcisk sprawdzany przy każdym połączeniu
    Arc::new(c)
}
/// Czy błąd oznacza niezgodny odcisk certyfikatu.
pub fn is_pin(e: &io::Error) -> bool { matches!(e.get_ref().and_then(|e| e.downcast_ref::<rustls::Error>()), Some(rustls::Error::InvalidCertificate(_))) }

fn bad(s: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, s) }
fn line(r: &mut impl BufRead) -> io::Result<String> {
    let mut b = vec![]; r.take(MAX_LINE).read_until(b'\n', &mut b)?;
    if b.pop() != Some(b'\n') { return Err(if b.is_empty() { io::ErrorKind::UnexpectedEof.into() } else { bad("za długi nagłówek") }); }
    if b.last() == Some(&b'\r') { b.pop(); }
    Ok(b.iter().map(|c| *c as char).collect())   // latin-1, jak w Pythonie
}
fn headers(r: &mut impl BufRead) -> io::Result<Vec<(String, String)>> {
    let mut h = vec![];
    loop { let l = line(r)?; if l.is_empty() { return Ok(h); }
        if h.len() >= MAX_HEADERS { return Err(bad("za dużo nagłówków")); } let (k, v) = l.split_once(':').ok_or_else(|| bad("zły nagłówek"))?; h.push((k.to_ascii_lowercase(), v.trim().to_owned())); }
}
fn get<'a>(h: &'a [(String, String)], k: &str) -> Option<&'a str> { h.iter().find(|x| x.0 == k).map(|x| x.1.as_str()) }

type Tls = BufReader<StreamOwned<ServerConnection, TcpStream>>;
/// Żądanie po stronie serwera (nagłówki przeczytane, treść jeszcze w połączeniu).
pub struct Request { r: Tls, pub addr: String, pub method: String, pub path: String, h: Vec<(String, String)>, asked: bool }
impl Request {
    pub fn read(mut r: Tls, addr: String) -> io::Result<Request> {
        let l = line(&mut r)?; let p: Vec<&str> = l.split_whitespace().collect(); let [m, path, ver] = p[..] else { return Err(bad("złe żądanie")) };
        if !ver.starts_with("HTTP/1.") { return Err(bad("zła wersja HTTP")); }
        let (method, path) = (m.to_owned(), path.split('?').next().unwrap_or("").to_owned()); let h = headers(&mut r)?;
        Ok(Request { r, addr, method, path, h, asked: false })
    }
    pub fn header(&self, k: &str) -> Option<&str> { get(&self.h, k) }
    /// Treść żądania, najwyżej `n` bajtów.
    pub fn body(&mut self, n: u64) -> impl Read + '_ {
        if !self.asked && self.header("expect").is_some_and(|e| e.eq_ignore_ascii_case("100-continue")) { let _ = self.r.get_mut().write_all(b"HTTP/1.1 100 Continue\r\n\r\n"); }
        self.asked = true; (&mut self.r).take(n)
    }
    pub fn respond(mut self, code: u16, body: &str) -> io::Result<()> {
        let why = match code { 200 => "OK", 400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden", 404 => "Not Found", _ => "Internal Server Error" };
        let t = time::OffsetDateTime::now_utc(); let (wd, mo) = (t.weekday().to_string(), t.month().to_string());
        let head = format!("HTTP/1.1 {code} {why}\r\nServer: Luna \r\nDate: {}, {:02} {} {} {:02}:{:02}:{:02} GMT\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", &wd[..3], t.day(), &mo[..3], t.year(), t.hour(), t.minute(), t.second(), body.len());
        let s = self.r.get_mut(); s.write_all(head.as_bytes())?; s.write_all(body.as_bytes())?; s.conn.send_close_notify(); s.flush()?;
        // nieprzeczytana reszta (np. odrzucony plik): zamknięcie od razu skasowałoby nadawcy naszą odpowiedź
        let s = &mut s.sock; let _ = s.shutdown(Shutdown::Write); s.set_read_timeout(Some(Duration::from_millis(500)))?;
        let (t, mut b, mut left) = (Instant::now(), [0; 16384], 8usize << 20);
        while left > 0 && t.elapsed() < Duration::from_secs(3) { match s.read(&mut b) { Ok(n) if n > 0 => left = left.saturating_sub(n), _ => break } }
        Ok(())
    }
}

pub struct Response { pub status: u16, pub body: Vec<u8> }
impl Response {
    pub fn read(r: &mut impl BufRead) -> io::Result<Response> {
        let (status, h) = loop {
            let l = line(r)?; let mut p = l.splitn(3, ' ');
            let (true, Some(code)) = (p.next().is_some_and(|v| v.starts_with("HTTP/1.")), p.next().and_then(|c| c.parse::<u16>().ok())) else { return Err(bad("zła odpowiedź urządzenia")) };
            let h = headers(r)?; if !(100..200).contains(&code) { break (code, h); }
        };
        let mut body = vec![];
        if get(&h, "transfer-encoding").is_some_and(|t| t.eq_ignore_ascii_case("chunked")) {
            loop {
                let l = line(r)?; let n = u64::from_str_radix(l.split(';').next().unwrap_or("").trim(), 16).map_err(|_| bad("zła odpowiedź urządzenia"))?; if n == 0 { break; }
                if n > MAX_JSON || body.len() as u64 + n > MAX_JSON { return Err(bad("za duża odpowiedź urządzenia")); }
                let k = r.take(n).read_to_end(&mut body)?; if k as u64 != n { return Err(io::ErrorKind::UnexpectedEof.into()); } line(r)?;
            }
        } else if let Some(n) = get(&h, "content-length") {
            let n = n.parse::<u64>().ok().filter(|n| *n <= MAX_JSON).ok_or_else(|| bad("za duża odpowiedź urządzenia"))?;
            if r.take(n).read_to_end(&mut body)? as u64 != n { return Err(io::ErrorKind::UnexpectedEof.into()); }
        } else if let Err(e) = r.take(MAX_JSON).read_to_end(&mut body) && e.kind() != io::ErrorKind::UnexpectedEof { return Err(e); }
        Ok(Response { status, body })
    }
    /// Słownik z odpowiedzi; kod ≥ 400 → błąd z opisem od urządzenia.
    pub fn json(self) -> Result<Json, LinkError> {
        let d = crate::util::parse_json(&self.body).filter(Json::is_object).unwrap_or_else(|| json!({}));
        if self.status >= 400 { return Err(LinkError::Msg(d.get("error").filter(|e| !e.is_null() && e.as_str() != Some("")).map_or_else(|| format!("błąd {}", self.status), crate::util::py_text))); }
        Ok(d)
    }
}
