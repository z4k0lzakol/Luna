//! Połączenie blokady z Qt (wątek okna): przechwytywanie zapytań, skrypty dla hostów (LRU), wyskakujące okna,
//! pobieranie list (zapytania warunkowe) i kompilacja w podprocesie. Błąd w naszym kodzie przepuszcza zapytanie.
use crate::{catalog::{self, Meta}, compiler::SiteDb, cosmetic::{self, Generic, WORLD_ID}, netfilter::{self as nf, Decision, NetEngine, RT}, pliki, psl::Psl, py, pyre::PyRe, qt_most as q, resources, scriptlets};
use indexmap::IndexMap;
use luna_core::{*, qt::*};
use serde_json::{Value as J, json};
use std::{cell::{Cell, RefCell}, collections::{BTreeSet, HashMap, HashSet}, panic::{AssertUnwindSafe, catch_unwind}, path::{Path, PathBuf}, rc::Rc, sync::{Arc, LazyLock, atomic::{AtomicBool, Ordering}}, time::Instant};

// ------------------------------------------------------------------ schemat
/// Losowy schemat i żeton na jedno uruchomienie; `SR` = "<schemat>://l/<żeton>/".
pub static SCHEME: LazyLock<String> = LazyLock::new(|| format!("x{}", py::token_hex(5)));
pub static TOKEN: LazyLock<String> = LazyLock::new(|| py::random(16).iter().map(|b| b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"[*b as usize & 63] as char).collect());
pub static SR: LazyLock<String> = LazyLock::new(|| format!("{}://l/{}/", *SCHEME, *TOKEN));
static OK: AtomicBool = AtomicBool::new(false);
/// Czy schemat jest zarejestrowany.
pub fn scheme_ok() -> bool { OK.load(Ordering::Relaxed) }
/// Rejestruje schemat zasobów zastępczych. Działa tylko przed utworzeniem QApplication.
pub fn register_schemes() -> bool { if !scheme_ok() && q::scheme_register(&SCHEME) { scriptlets::configure(&SR); OK.store(true, Ordering::Relaxed); } scheme_ok() }

pub type RequestHook = Rc<dyn Fn(&QWebEngineUrlRequestInfo)>;
thread_local! { static HOOKS: RefCell<Vec<RequestHook>> = const { RefCell::new(vec![]) }; }
/// Funkcja wołana dla każdego zapytania przed blokadą (np. nagłówki dla logowania Google); odpowiednik REQUEST_HOOKS.
pub fn add_request_hook(f: impl Fn(&QWebEngineUrlRequestInfo) + 'static) { HOOKS.with(|h| h.borrow_mut().push(Rc::new(f))) }

/// To, czego blokada potrzebuje od ustawień Luny (klucze: shield_total, shield_allow, shield_exc, adblock_lists, adblock_user).
pub trait Store { fn settings(&self) -> Dict; fn feature(&self, name: &str) -> bool; fn save_soon(&self); }

pub const LRU_HOSTS: usize = 256; const DL_CAP: usize = 25 << 20; const COMPILE_TIMEOUT_MS: i32 = 180_000;
/// QUrl::EncodeUnicode (host w punycode).
const ENC: i64 = 0x20_0000; const JS_OFF: u8 = nf::JS_OFF | nf::DOC | nf::EHIDE;
fn base(h: &str) -> &str {
    let h = h.trim_matches('.'); let mut it = h.rmatch_indices('.').map(|x| x.0); let Some(a) = it.next() else { return h }; let Some(b) = it.next() else { return h };
    if ["co", "com", "org", "net", "gov", "edu", "ac", "gob"].contains(&&h[b + 1..a]) { it.next().map_or(h, |c| &h[c + 1..]) } else { &h[b + 1..] }
}
/// Jak base_domain() Luny (klucze listy wyjątków „shield_allow”).
pub fn base_domain(host: &str) -> String { base(&py::lower(host)).to_owned() }
/// Zapytanie fetch/XHR wygląda na sondę wykrywającą bloker (skrypt albo znana biblioteka reklamowa) – takim udajemy sukces.
fn probe_like(url: &str) -> bool { resources::known_library(url, None).is_some() || { let p = url.split(['#', '?']).next().unwrap_or("").as_bytes(); p.len() >= 3 && p[p.len() - 3..].eq_ignore_ascii_case(b".js") } }
fn js(s: &str) -> String { let mut o = String::new(); py::js_str(&mut o, s); o }
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;") }
fn cut(s: &str, n: usize) -> &str { s.char_indices().nth(n).map_or(s, |x| &s[..x.0]) }
/// www.a.example.co.uk → [www.a.example.co.uk, a.example.co.uk, example.co.uk, co.uk] (bez samej końcówki).
fn host_keys(h: &str) -> Vec<String> { let p: Vec<usize> = std::iter::once(0).chain(h.match_indices('.').map(|x| x.0 + 1)).collect(); if p.len() == 1 { vec![h.to_owned()] } else { p[..p.len() - 1].iter().map(|i| h[*i..].to_owned()).collect() } }
fn block_page(url: &str, flt: &str) -> String {
    let (u, f) = (esc(url), esc(flt)); let f = if f.is_empty() { f } else { format!("<p>Filtr:</p><code>{f}</code>") };
    format!(r##"<!doctype html><html lang="pl"><head><meta charset="utf-8"><title>Strona zablokowana</title>
<meta name="viewport" content="width=device-width,initial-scale=1"><style>
html,body{{height:100%;margin:0}}body{{display:flex;align-items:center;justify-content:center;background:#111;color:#ececec;
font:15px/1.5 system-ui,'Segoe UI',sans-serif}}main{{max-width:620px;padding:32px}}h1{{font-size:22px;margin:0 0 8px}}
p{{color:#bdbdbd}}code{{display:block;background:#1d1d1d;border-radius:8px;padding:10px 12px;word-break:break-all;
color:#9a9a9a;font-size:12px}}a.b{{display:inline-block;margin:18px 10px 0 0;padding:9px 16px;border-radius:9px;
background:#2a2a2a;color:#ececec;text-decoration:none}}a.b.p{{background:#ececec;color:#111}}</style></head><body><main>
<h1>Luna zablokowała tę stronę</h1>
<p>Adres pasuje do filtra blokującego reklamy, śledzenie albo złośliwe strony. Jeśli ufasz tej stronie, możesz
przejść mimo to – do końca tej sesji Luna nie będzie już jej blokować.</p>
<code>{u}</code>{f}
<a class="b" href="javascript:history.back()">Wróć</a><a class="b p" href="{u}">Przejdź mimo to</a>
</main></body></html>"##)
}
/// Odpowiedź schematu; None = nie ma takiego zasobu.
fn serve(g: &Generic, host: &str, path: &str, query: &str, method: &str) -> Option<(String, Vec<u8>)> {
    let rest = path.strip_prefix('/')?.strip_prefix(&TOKEN[..])?.strip_prefix('/').filter(|_| host == "l")?; let method = if method.is_empty() { "GET" } else { method };
    if let Some(n) = rest.strip_prefix("r/") { return resources::get(&py::unquote(n)).map(|r| (r.0.into(), if method.eq_ignore_ascii_case("HEAD") { vec![] } else { r.1.to_vec() })); }
    if rest == "c" { return Some(("application/json".into(), g.lookup_json(query, &HashSet::new()))); }
    if let Some(s) = rest.strip_prefix("x/") { return scriptlets::fake_body(s, method); }
    if rest != "blocked" { return None; }
    let v = |k: &str| query.split('&').map(|p| p.split_once('=').unwrap_or((p, ""))).filter(|x| x.0 == k).last().map_or(String::new(), |x| py::unquote(x.1)); let u = v("u"); let l = u.to_ascii_lowercase();
    Some(("text/html; charset=utf-8".into(), block_page(if l.starts_with("http://") || l.starts_with("https://") { &u } else { "" }, &v("f")).into_bytes()))
}

/// Zapytanie strony; hosty w punycode, `rt` = `netfilter::RT`.
pub struct Req<'a> { pub url: &'a str, pub scheme: &'a str, pub host: &'a str, pub fp_host: &'a str, pub initiator: &'a str, pub method: &'a str, pub rt: u8, pub worker: bool, pub download: &'a dyn Fn() -> bool }
#[derive(Debug, Clone, PartialEq, Eq)] pub enum Action { Pass, Block, Redirect(String) }
/// Profil z zainstalowaną blokadą.
pub struct PState { pub profile: QWebEngineProfile, pub interceptor: usize, stat: RefCell<Option<QWebEngineScript>>, pub lru: RefCell<IndexMap<String, Vec<QWebEngineScript>>>, hflags: RefCell<HashMap<String, u8>> }
type Sources = Rc<Vec<(i64, String)>>;
struct Build { dir: PathBuf, net: NetEngine, cos: Generic, info: J, db: Option<SiteDb>, psl: Psl, re: Vec<(PyRe, String)> }
/// Wywołanie po zakończeniu aktualizacji list (powodzenie).
pub type Done = Rc<dyn Fn(bool)>;

class! {
    /// Blokada reklam i śledzenia.
    pub struct AdBlock(QObject) {
        pub status_changed: Signal<()>, pub store: Rc<dyn Store>, pub home: PathBuf, pub root: PathBuf, legacy: HashSet<String>, legacy_file: Option<PathBuf>,
        /// Domeny trybu awaryjnego (TRACKERS + stara lista).
        pub domains: RefCell<HashSet<String>>, pub blocked: RefCell<HashMap<String, i64>>,
        /// host strony → {domena zapytania: liczba}
        pub by_domain: RefCell<HashMap<String, IndexMap<String, i64>>>,
        /// Wyjątki: domena strony → domeny przepuszczane.
        pub exc: RefCell<IndexMap<String, BTreeSet<String>>>, pub total: Cell<i64>, pub on: Cell<bool>, pub allow: RefCell<BTreeSet<String>>,
        /// None = tryb awaryjny.
        pub net: RefCell<Option<Arc<NetEngine>>>, pub psl: RefCell<Rc<Psl>>, db: RefCell<Option<Rc<SiteDb>>>, generic: RefCell<Rc<Generic>>, re_hosts: RefCell<Rc<Vec<(PyRe, String)>>>,
        pub info: RefCell<J>, pub build_dir: RefCell<Option<PathBuf>>, pub meta: RefCell<Meta>,
        /// "" | "pobieranie" | "kompilacja"
        pub state: Cell<&'static str>, pub error: RefCell<String>, pub compile_log: RefCell<String>, pub compile_ms: Cell<i64>,
        pub profiles: RefCell<Vec<Rc<PState>>>, hcache: RefCell<IndexMap<(String, u8), Sources>>, static_src: RefCell<Option<Rc<str>>>, doc_ok: RefCell<HashSet<String>>, handler: Cell<Option<q::Handler>>, loaded: Cell<bool>,
        dl_pending: Cell<i64>, dl_changed: Cell<bool>, dl_failed: RefCell<Vec<String>>, dl_running: Cell<bool>, dl_done: RefCell<Vec<Done>>, force_again: Cell<bool>, need_build: Cell<bool>,
        proc_no: Cell<u64>, out_name: RefCell<Option<String>>, compile_again: Cell<bool>, nam: Cell<Option<QNetworkAccessManager>>, timer: QTimer, recfg: QTimer,
    }
}
/// `f` z zabezpieczeniem: błąd = wartość domyślna.
fn guard<T: Default>(f: impl FnOnce() -> T) -> T { catch_unwind(AssertUnwindSafe(f)).unwrap_or_default() }
fn enc_host(url: &str) -> String { QUrl::new_s(url).host_ComponentFormattingOption(ENC).to_lowercase() }
fn fp_host(url: &str) -> String { enc_host(url).trim_end_matches('.').to_owned() }
fn mk_script(src: &str, world: i64) -> QWebEngineScript { let s = QWebEngineScript::new(); s.setName(""); s.setSourceCode(src); s.setWorldId(world); s.setInjectionPoint(QWebEngineScriptE::InjectionPoint::DocumentCreation); s.setRunsOnSubFrames(true); s }

impl AdBlock {
    /// `home` = katalog domowy (pusty = z systemu), `legacy_domains`/`legacy_file` = dawna lista domen (tryb awaryjny).
    pub fn new(store: Rc<dyn Store>, home: Option<&Path>, legacy_domains: impl IntoIterator<Item = String>, legacy_file: Option<&Path>, parent: impl Ptr<QObject>) -> AdBlock {
        let p = if parent.p().is_null() { QCoreApplication::instance().0 } else { parent.p() }; let w = QObject::new_Object(QObject(p));
        let home = home.map(Path::to_owned).or_else(|| std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(Into::into)).unwrap_or_default();
        let (timer, recfg) = (QTimer::new_Object(w), QTimer::new_Object(w)); timer.setSingleShot(true); recfg.setSingleShot(true); let total = store.settings().get("shield_total").i();
        let me = AdBlock::make(w, Signal::new(), store, home.clone(), catalog::root(&home), legacy_domains.into_iter().collect(), legacy_file.map(Path::to_owned), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), Cell::new(total), Cell::new(true), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(),
            RefCell::new(json!({})), RefCell::default(), RefCell::new(catalog::load_meta(&home)), Cell::new(""), RefCell::default(), RefCell::default(), Cell::new(0), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), Cell::new(None), Cell::new(false),
            Cell::new(0), Cell::new(false), RefCell::default(), Cell::new(false), RefCell::default(), Cell::new(false), Cell::new(false), Cell::new(0), RefCell::default(), Cell::new(false), Cell::new(None), timer, recfg);
        if scheme_ok() { me.handler.set(Some(q::handler(&w, bind!(me, |j| me.scheme_request(j))))) }
        timer.on_timeout(bind!(me, | | me.maybe_update())); recfg.on_timeout(bind!(me, | | me.start_updates(false, true)));
        me.load_legacy(); me.reload(true);
        if me.on.get() { me.ensure_loaded() }   // wyłączona blokada: filtry wczyta reload() po włączeniu
        me
    }
    fn scheme_request(&self, j: &q::Job) {
        let g = self.generic.borrow().clone();
        match catch_unwind(AssertUnwindSafe(|| serve(&g, j.host.s(), j.path.s(), j.query.s(), &j.method.latin1()))) { Ok(Some((m, b))) => j.reply(&m, &b), Ok(None) => j.fail(true), Err(_) => j.fail(false) }
    }
    fn ensure_loaded(&self) { if !self.loaded.replace(true) { self.load_latest(); } }

    // ---------------------------------------------------------------- ustawienia
    fn load_legacy(&self) {
        let mut d = self.legacy.clone();
        if let Some(t) = self.legacy_file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()) { d.extend(t.split(py::is_space).filter(|x| x.contains('.') && !x.starts_with('#')).map(|x| x.to_lowercase())) }
        *self.domains.borrow_mut() = d;
    }
    /// Ponownie czyta ustawienia (włączenie funkcji, wyjątki). Skrypty odświeżane tylko przy zmianie.
    pub fn reload(&self, initial: bool) {
        let on = self.store.feature("adblock"); let allow: BTreeSet<String> = self.store.settings().get("shield_allow").l().iter().filter_map(|x| x.str().map(str::to_owned)).collect();
        let changed = on != self.on.get() || allow != *self.allow.borrow(); self.on.set(on); *self.allow.borrow_mut() = allow; self.load_exc(); if initial { return; }
        self.load_legacy(); if on { self.ensure_loaded() }   // włączono po starcie z wyłączoną blokadą
        let me = self.clone(); if on && changed && self.net.borrow().is_none() && !self.dl_running.get() { single_shot(2000, bind!(me, | | me.maybe_update())) }   // brak list: pobierz po włączeniu
        if changed { self.refresh_scripts(); self.status_changed.emit(()) }
    }
    fn load_exc(&self) {
        let mut o = IndexMap::new();
        for (k, v) in self.store.settings().get("shield_exc").d().items() { let s: BTreeSet<String> = v.l().iter().filter_map(|x| x.str().filter(|s| !s.is_empty()).map(str::to_owned)).collect(); if !s.is_empty() { o.insert(k.to_string(), s); } }
        *self.exc.borrow_mut() = o;
    }
    /// Domeny odblokowane na stronie `url` (posortowane).
    pub fn site_exceptions(&self, url: &str) -> Vec<String> { self.exc.borrow().get(base(&enc_host(url))).map(|s| s.iter().cloned().collect()).unwrap_or_default() }
    /// Przepuszcza albo znów blokuje zapytania do `domain` na stronie `url`. Działa od razu, bez przebudowy filtrów; zapis w „shield_exc”.
    pub fn set_site_exception(&self, url: &str, domain: &str, allowed: bool) {
        let (site, domain) = (base_domain(&enc_host(url)), base_domain(domain)); if site.is_empty() || domain.is_empty() { return; }
        let mut raw = self.exc.borrow().clone(); let cur = raw.entry(site.clone()).or_default(); if allowed { cur.insert(domain.clone()); } else { cur.remove(&domain); } if cur.is_empty() { raw.shift_remove(&site); }
        let d = Dict::new(); for (k, v) in &raw { let l = List::new(); for x in v { l.push(&x[..]) } d.set(k, l) }
        self.store.settings().set("shield_exc", d); self.store.save_soon(); self.load_exc();
        if allowed && let Some(d) = self.by_domain.borrow_mut().get_mut(&fp_host(url)) { d.shift_remove(&domain); }
        self.status_changed.emit(());
    }
    /// (domena, liczba) zablokowane na stronie `url` od ostatniego wczytania, najczęstsze najpierw.
    pub fn breakdown(&self, url: &str) -> Vec<(String, i64)> { let mut v: Vec<_> = self.by_domain.borrow().get(&fp_host(url)).map(|d| d.iter().map(|(k, v)| (k.clone(), *v)).collect()).unwrap_or_default(); v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0))); v }
    pub fn enabled_ids(&self) -> Vec<&'static str> { let m = self.store.settings().get("adblock_lists").d(); catalog::enabled_ids(|i| m.has(i).then(|| m.get(i).truthy())) }
    pub fn user_filters(&self) -> String { self.store.settings().get("adblock_user").str().unwrap_or("").to_owned() }
    pub fn set_list_enabled(&self, id: &str, on: bool) { let s = self.store.settings(); let m = s.get("adblock_lists").d().copy(); m.set(id, on); s.set("adblock_lists", m); self.store.save_soon(); self.reconfigure() }
    pub fn set_user_filters(&self, text: &str) { self.store.settings().set("adblock_user", text); self.store.save_soon(); self.reconfigure() }
    /// Zmiana list / własnych filtrów: dociągnij brakujące listy i przebuduj (po 1,5 s).
    pub fn reconfigure(&self) { self.recfg.start_i(1500) }
    pub fn rules_total(&self) -> i64 { let i = self.info.borrow(); i["total"].as_i64().unwrap_or(0) }
    pub fn list_count(&self, id: &str) -> i64 { let i = self.info.borrow(); i["counts"][id].as_i64().unwrap_or(0) }
    /// Czas ostatniego pobrania włączonej listy (0 = nigdy).
    pub fn last_update(&self) -> f64 { let m = self.meta.borrow(); self.enabled_ids().iter().map(|i| catalog::num(&m, i, "fetched")).fold(0.0, f64::max) }
    pub fn status_text(&self) -> String { match self.state.get() { "pobieranie" => "Pobieranie list filtrów…".into(), "kompilacja" => "Przygotowywanie filtrów…".into(), _ => self.error.borrow().clone() } }

    // ---------------------------------------------------------------- profile i skrypty
    pub fn install(&self, p: &QWebEngineProfile) {
        if self.profile_state(p).is_some() { return; } let (me, pp) = (self.clone(), *p);
        let i = q::intercept(p, bind!(me, |r| { for h in HOOKS.with(|h| h.borrow().clone()) { guard(|| h(&r.info())) } guard(|| me.on_request(r, &pp)) }));
        if let Some(h) = self.handler.get() { q::install(p, &SCHEME, h) }
        let st = Rc::new(PState { profile: *p, interceptor: i, stat: RefCell::default(), lru: RefCell::default(), hflags: RefCell::default() }); self.profiles.borrow_mut().push(st.clone());
        p.on_destroyed(bind!(me, |_| { let v: Vec<_> = { let mut v = me.profiles.borrow_mut(); let i = v.iter().position(|s| s.profile.0 == pp.0); i.map(|i| v.remove(i)).into_iter().collect() }; drop(v) }));
        self.install_static(&st);
    }
    /// Stan profilu (None = blokada niezainstalowana).
    pub fn profile_state(&self, p: &QWebEngineProfile) -> Option<Rc<PState>> { self.profiles.borrow().iter().find(|s| s.profile.0 == p.0).cloned() }
    fn active(&self) -> bool { self.on.get() && self.net.borrow().is_some() }
    fn install_static(&self, st: &PState) {
        if let Some(s) = st.stat.take() { st.profile.scripts().remove(&s); } if !self.active() { return; }
        let src = { let mut c = self.static_src.borrow_mut(); c.get_or_insert_with(|| self.generic.borrow().script(if scheme_ok() { &SR } else { "" }, self.allow.borrow().iter().map(|s| &**s)).into()).clone() };
        let s = mk_script(&src, WORLD_ID); st.profile.scripts().insert(&s); *st.stat.borrow_mut() = Some(s);
    }
    fn clear_host_scripts(&self, st: &PState) { let sc = st.profile.scripts(); for (_, v) in st.lru.take() { for s in v { sc.remove(&s); } } }
    /// Dane, wyjątki albo włączenie się zmieniły: usuń skrypty hostów, wstaw nowy skrypt profilu.
    fn refresh_scripts(&self) { self.hcache.borrow_mut().clear(); *self.static_src.borrow_mut() = None; let v = self.profiles.borrow().clone(); for st in v { self.clear_host_scripts(&st); self.install_static(&st) } }
    /// Z acceptNavigationRequest strony: wstawia małe skrypty dla hosta do profilu.
    pub fn prepare_page(&self, page: &QWebEnginePage, url: &QUrl, is_main: bool) { self.prepare(&page.profile(), url, is_main) }
    pub fn prepare(&self, p: &QWebEngineProfile, url: &QUrl, is_main: bool) { if self.active() && ["http", "https"].contains(&&url.scheme()[..]) { let h = url.host_ComponentFormattingOption(ENC).to_lowercase(); self.prepare_host(p, h.trim_end_matches('.'), &q::encoded(url), is_main) } }
    fn prepare_host(&self, p: &QWebEngineProfile, host: &str, url: &str, is_main: bool) {
        guard(|| {
            let Some(net) = self.net.borrow().clone().filter(|_| self.on.get()) else { return }; let Some(st) = self.profile_state(p).filter(|_| !host.is_empty()) else { return };
            let flags = guard(|| net.page_flags(url, host)); let sc = p.scripts();
            let old = { let mut l = st.lru.borrow_mut(); match l.shift_remove(host) { Some(v) if !is_main || st.hflags.borrow().get(host).copied().unwrap_or(0) == flags => { l.insert(host.to_owned(), v); return; } x => x } };
            for s in old.into_iter().flatten() { sc.remove(&s); }   // wyjątek dotyczy tylko części adresów ($ghide na /sklep/) – inne skrypty
            st.hflags.borrow_mut().insert(host.to_owned(), flags); let key = (host.to_owned(), flags); let hit = self.hcache.borrow_mut().shift_remove(&key);
            let srcs = hit.unwrap_or_else(|| Rc::new(self.host_sources(&net, host, url)));
            { let mut c = self.hcache.borrow_mut(); c.insert(key, srcs.clone()); while c.len() > 2 * LRU_HOSTS { c.shift_remove_index(0); } }
            let v = srcs.iter().map(|(w, s)| { let s = mk_script(s, *w); sc.insert(&s); s }).collect(); st.lru.borrow_mut().insert(host.to_owned(), v);
            loop { let gone = { let mut l = st.lru.borrow_mut(); if l.len() <= LRU_HOSTS { break; } l.shift_remove_index(0) }; if let Some((h, v)) = gone { st.hflags.borrow_mut().remove(&h); for s in v { sc.remove(&s); } } }
        })
    }
    /// (świat, źródło) dla hosta – to, co `prepare` wstawia do profilu.
    pub fn sources_for(&self, host: &str, url: &str) -> Vec<(i64, String)> { self.net.borrow().clone().map(|n| self.host_sources(&n, host, url)).unwrap_or_default() }
    /// Scriptlety (świat strony), kosmetyka (świat 7) i scriptlety ramek osadzonych w tym hoście (`>>host`).
    fn host_sources(&self, net: &NetEngine, host: &str, url: &str) -> Vec<(i64, String)> {
        let mut out = vec![]; let flags = guard(|| net.page_flags(url, host)); let mut keys = host_keys(host); keys.extend(self.psl.borrow().entity_keys(host)); let anc: Vec<String> = keys.iter().map(|k| format!(">>{k}")).collect();
        keys.extend(self.re_hosts.borrow().iter().filter(|r| r.0.search(host)).map(|r| r.1.clone()));
        let db = self.db.borrow().clone(); let rows = |k: &[String]| -> Vec<J> { db.iter().flat_map(|d| k.iter().filter_map(|k| d.get(k))).collect() }; let own = rows(&keys);
        let allow: Vec<J> = self.allow.borrow().iter().map(|s| s[..].into()).collect(); let main = QWebEngineScriptE::ScriptWorldId::MainWorld;
        if flags & JS_OFF == 0 {
            let head = format!("(function(){{if(location.hostname!=={})return;{}", js(host), allow_guard(&allow)); let end = "})();\n//# sourceURL=<anonymous>";
            if let Some(s) = bundle(&own) { out.push((main, format!("{head}{s}{end}"))) }
            if let Some(s) = bundle(&rows(&anc)) {
                out.push((main, format!("(function(){{var a=location.ancestorOrigins,H={},k=false;if(!a||!a.length)return;for(var i=0;i<a.length;i++){{var h;try{{h=new URL(a[i]).hostname;}}catch(e){{continue;}}if(h===H||(h.length>H.length&&h.slice(-H.length-1)===\".\"+H)){{k=true;break;}}}}if(!k)return;{}{s}{end}", js(host), allow_guard(&allow))));
            }
            if (host == "www.youtube.com" || host == "m.youtube.com") && !pliki::YT_START.is_empty() { out.push((main, format!("{head}{}{end}", pliki::YT_START.replace("\r\n", "\n")))) }   // przeładowanie filmu wstrzymanego po usunięciu reklamy
        }
        if !own.is_empty() || flags != 0 { let d = cosmetic::host_data(&own, flags); if d.as_object().is_some_and(|m| m.len() > 1) || flags != 0 { out.push((WORLD_ID, cosmetic::host_script(host, &d))) } }
        out
    }

    // ---------------------------------------------------------------- zapytania
    fn count_up(&self, fp: &str, host: &str) {
        { let mut b = self.blocked.borrow_mut(); if let Some(n) = b.get_mut(fp) { *n += 1 } else { b.insert(fp.to_owned(), 1); } }
        if !host.is_empty() { let mut m = self.by_domain.borrow_mut(); let d = match m.get_mut(fp) { Some(d) => d, None => m.entry(fp.to_owned()).or_default() }; let b = base(host); if let Some(n) = d.get_mut(b) { *n += 1 } else if d.len() < 500 { d.insert(b.to_owned(), 1); } }
        self.total.set(self.total.get() + 1); self.store.settings().set("shield_total", self.total.get());
    }
    fn on_request(&self, r: &q::Request, p: &QWebEngineProfile) {
        match self.decide(&Req { url: r.url.s(), scheme: r.scheme.s(), host: r.host.s(), fp_host: r.fp_host.s(), initiator: r.initiator.s(), method: r.method.s(), rt: r.rt as u8, worker: r.is_worker(), download: &|| r.info().isDownload() }, p) {
            Action::Pass => {} Action::Block => r.block(), Action::Redirect(u) => r.redirect(&u),
        }
    }
    /// Decyzja o zapytaniu (razem z liczeniem i wstawieniem skryptów hosta przy nawigacji).
    pub fn decide(&self, r: &Req, p: &QWebEngineProfile) -> Action {
        if !self.on.get() || !["http", "https", "ws", "wss"].contains(&r.scheme) { return Action::Pass; }
        let rt = r.rt; let host = py::lower(r.host); let host = host.trim_end_matches('.'); let fp = py::lower(r.fp_host); let fp = fp.trim_end_matches('.'); let fp = if rt == RT::DOCUMENT || fp.is_empty() { host } else { fp };
        let fb = base(fp); if self.allow.borrow().contains(fb) || self.exc.borrow().get(fb).is_some_and(|e| e.contains(base(host))) { return Action::Pass; }   // strona albo domena odblokowana (panel tarczy)
        let Some(net) = self.net.borrow().clone() else {   // brak skompilowanych list: dawna blokada domen z cudzych stron
            if !host.is_empty() && !fp.is_empty() && base(host) != fb && host.contains('.') && host_keys(host).iter().any(|k| self.domains.borrow().contains(k)) { self.count_up(fp, host); return Action::Block; } return Action::Pass;
        };
        let url = r.url;
        if rt == RT::DOCUMENT || rt == RT::SUBDOCUMENT {
            if r.scheme.starts_with("http") { self.prepare_host(p, host, url, rt == RT::DOCUMENT) }
            if r.initiator == *SCHEME { if rt == RT::DOCUMENT { self.doc_ok.borrow_mut().insert(host.to_owned()); } return Action::Pass; }   // „Przejdź mimo to” / click2load z naszych stron
        }
        let m = if r.method.is_empty() { "GET" } else { r.method }; let (redirect, text) = match net.matches(url, host, fp, rt, m, "") { None => return Action::Pass, Some(Decision::RemoveParam(u, _)) => return Action::Redirect(u), Some(Decision::Block(t)) => (None, t.to_string()), Some(Decision::Redirect(n, t)) => (Some(n), t.to_owned()) };
        if rt == RT::DOCUMENT {
            if self.doc_ok.borrow().contains(host) || (r.download)() { return Action::Pass; } self.count_up(fp, host);
            return if scheme_ok() { Action::Redirect(format!("{}blocked?u={}&f={}", *SR, py::quote(url), py::quote(cut(&text, 500)))) } else { Action::Block };
        }
        // sonda HEAD do znanej biblioteki: XHR w trybie CORS nie da się w Qt podmienić, a błąd zdradza bloker – HEAD nie zwraca treści, więc przepuszczamy
        if rt == RT::XHR && m.eq_ignore_ascii_case("HEAD") && scheme_ok() && resources::known_library(url, None).is_some() { return Action::Pass; }
        self.count_up(fp, host);
        if scheme_ok() && matches!(rt, RT::SCRIPT | RT::SUBDOCUMENT | RT::IMAGE | RT::STYLESHEET | RT::MEDIA | RT::XHR) && !r.worker {
            // ogólna reguła „*$xhr,3p,method=head,redirect-rule=nooptext” udaje sukces każdego HEAD – zostaje tylko dla sond
            let mut name = redirect.and_then(resources::canonical).filter(|n| *n != resources::NONE && !(rt == RT::XHR && text.starts_with('*') && !probe_like(url)));
            // fetch/XHR do trackerów i telemetrii: zwykły błąd sieci jak w uBO/Brave; udawana odpowiedź tylko dla sond anty-adblock
            if name.is_none() { if rt == RT::XHR && !probe_like(url) { return Action::Block; } name = resources::known_library(url, Some(rt)).or_else(|| resources::default_for(rt, url)) }
            if let Some(n) = name.filter(|n| resources::get(n).is_some()) { let mut t = format!("{}r/{}", *SR, py::quote(n)); if n == "click2load.html" { t.push_str("?url="); t.push_str(&py::quote(url)) } return Action::Redirect(t); }
        }
        Action::Block
    }
    /// Filtr $popup blokuje otwarcie `url` ze strony `opener` (pusty QUrl = nieznana).
    pub fn popup_blocked(&self, url: &QUrl, opener: &QUrl) -> bool {
        guard(|| {
            let Some(net) = self.net.borrow().clone().filter(|_| self.on.get()) else { return false }; if !["http", "https"].contains(&&url.scheme()[..]) { return false; }
            let oh = opener.host_ComponentFormattingOption(ENC).to_lowercase(); if !oh.is_empty() && self.allow.borrow().contains(base(&oh)) { return false; }
            let host = url.host_ComponentFormattingOption(ENC).to_lowercase(); let o = if oh.is_empty() { &host } else { &oh }; let hit = net.popup(&q::encoded(url), &host, o).is_some(); if hit { self.count_up(o, &host) } hit
        })
    }
    /// Ile zapytań zablokowano na stronie `url`.
    pub fn count(&self, url: &str) -> i64 { self.blocked.borrow().get(&enc_host(url)).copied().unwrap_or(0) }
    pub fn reset(&self, url: &str) { let h = enc_host(url); self.blocked.borrow_mut().remove(&h); self.by_domain.borrow_mut().remove(&h); }

    // ---------------------------------------------------------------- skompilowane dane (rust-build-N; wersja w Pythonie ma własne build-N)
    fn builds(&self) -> Vec<(u64, PathBuf)> { let mut v: Vec<_> = std::fs::read_dir(&self.root).into_iter().flatten().flatten().filter_map(|e| Some((e.file_name().to_str()?.strip_prefix("rust-build-")?.parse().ok()?, e.path()))).filter(|x: &(u64, PathBuf)| x.1.is_dir()).collect(); v.sort(); v }
    fn load_latest(&self) -> bool { self.builds().into_iter().rev().any(|(_, d)| d.join("info.json").is_file() && match Self::read_build(&d) { Ok(b) => { self.swap(b); true } Err(_) => false }) }
    fn read_build(d: &Path) -> Result<Build, Box<dyn std::error::Error>> {
        let net = NetEngine::from_bytes(&std::fs::read(d.join("net.luna"))?)?; let cos = match std::fs::read(d.join("cos.luna")) { Ok(b) => Generic::from_bytes(&b)?, Err(_) => Generic::default() };
        let info = serde_json::from_slice(&std::fs::read(d.join("info.json"))?)?; let p = d.join("site.luna"); let db = if p.is_file() { Some(SiteDb::open(&p)?) } else { None };
        let re = db.as_ref().and_then(|d| d.get("/")).and_then(|r| Some(r["re"].as_array()?.iter().filter_map(|k| { let k = k.as_str()?; Some((PyRe::new(k.get(1..k.len().checked_sub(1)?)?, false)?, k.to_owned())) }).collect())).unwrap_or_default();
        let p = d.join("psl.luna"); Ok(Build { dir: d.to_owned(), net, cos, info, db, psl: if p.is_file() { Psl::load(&p) } else { Psl::new(None) }, re })
    }
    fn swap(&self, mut b: Build) {
        if b.psl.has_data() { let p = b.psl.clone(); b.net.set_registrable(Some(Box::new(move |h| p.registrable(h)))) }
        *self.generic.borrow_mut() = Rc::new(b.cos); *self.db.borrow_mut() = b.db.map(Rc::new); *self.psl.borrow_mut() = Rc::new(b.psl); *self.info.borrow_mut() = b.info; *self.re_hosts.borrow_mut() = Rc::new(b.re); *self.build_dir.borrow_mut() = Some(b.dir); *self.net.borrow_mut() = Some(Arc::new(b.net));
        self.refresh_scripts(); single_shot(1500, || { scriptlets::runtime_source(); scriptlets::available(); });   // w wolnej chwili: scriptlety gotowe przed pierwszym hostem
        self.cleanup_builds(); self.status_changed.emit(())
    }
    /// Usuwa stare wyniki (i resztki .tmp/.err/.json) poza bieżącym i właśnie kompilowanym.
    fn cleanup_builds(&self) {
        let keep = [self.build_dir.borrow().as_ref().and_then(|d| d.file_name()).map(|n| n.to_string_lossy().into_owned()), self.out_name.borrow().clone()];
        for e in std::fs::read_dir(&self.root).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned(); let (stem, ext) = n.split_once('.').unwrap_or((&n, "")); if keep.iter().flatten().any(|k| k == stem) { continue; }
            if stem.strip_prefix("rust-build-").is_some_and(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit())) && ["", "tmp", "err", "json"].contains(&ext) { let p = e.path(); let _ = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }; }
        }
    }

    // ---------------------------------------------------------------- aktualizacje list
    /// Sprawdzenie po starcie, potem pojedynczy timer do najbliższego końca ważności (bez odpytywania).
    pub fn maybe_update(&self) { if self.on.get() { self.start_updates(false, false) } }
    /// „Zaktualizuj teraz”: pobierz wszystkie włączone listy i przebuduj przy zmianach.
    pub fn update_list(&self, done: Option<Done>) { self.dl_done.borrow_mut().extend(done); self.start_updates(true, false) }
    /// Jednorazowe powiadomienie o końcu najbliższej aktualizacji lub przebudowy.
    pub fn when_done(&self, f: Done) { self.dl_done.borrow_mut().push(f) }
    fn ids_with_psl(&self) -> Vec<&'static str> { let mut v = self.enabled_ids(); v.push("psl"); v }
    fn due(&self, id: &str, now: f64) -> bool {
        let Some(l) = catalog::get(id) else { return false }; let m = self.meta.borrow(); let tried = catalog::num(&m, id, "tried");
        if !catalog::list_path(id, &self.home).is_file() { return tried == 0.0 || now >= tried + 600.0; }
        if m.get(id).is_some_and(|x| x["ok"] == false) && tried + 3600.0 > now { return false; }
        now >= catalog::num(&m, id, "fetched") + l.expires_h as f64 * 3600.0
    }
    /// Podpis danych wejściowych kompilacji; zmiana = listy skompilują się od nowa.
    pub fn sig(&self) -> String {
        let h = |b: &[u8]| format!("{:016x}", py::h64(b)); let mut files = serde_json::Map::new();
        for l in self.ids_with_psl().into_iter().filter_map(catalog::get) {
            for p in std::iter::once(catalog::list_path(l.id, &self.home)).chain(l.includes.iter().map(|n| catalog::include_path(l.id, n, &self.home))) {
                if let Ok(s) = std::fs::metadata(&p) { files.insert(p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), json!([s.len(), s.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64)])); }
            }
        }
        h(json!({"ids": self.enabled_ids(), "user": h(self.user_filters().as_bytes()), "files": files, "compiler": 2, "luna": h(catalog::LUNA_FILTERS.as_bytes())}).to_string().as_bytes())   // „compiler”: zwiększ po zmianie wyniku kompilacji
    }
    fn start_updates(&self, force: bool, need_build: bool) {
        if need_build { self.need_build.set(true) } if self.dl_running.get() { if force { self.force_again.set(true) } return; }
        let now = catalog::now(); let ids: Vec<_> = self.ids_with_psl().into_iter().filter(|i| force || self.due(i, now)).collect();
        self.dl_running.set(true); self.dl_changed.set(false); self.dl_failed.borrow_mut().clear(); self.dl_pending.set(ids.len() as i64);
        if ids.is_empty() { let me = self.clone(); return single_shot(0, bind!(me, | | me.downloads_finished())); }
        self.state.set("pobieranie"); self.error.borrow_mut().clear(); self.status_changed.emit(());
        for l in ids.into_iter().filter_map(catalog::get) { self.fetch(l.id.to_owned(), l.url, l.fallback, catalog::list_path(l.id, &self.home), l, false) }
    }
    fn fetch(&self, key: String, url: &str, fallback: Option<&'static str>, dest: PathBuf, l: &'static catalog::List, inc: bool) {
        if !url.to_lowercase().starts_with("https://") { return self.fetch_done(&key, None, fallback, &dest, l, inc); }
        let nam = self.nam.get().unwrap_or_else(|| { let n = QNetworkAccessManager::new_Object(self.w); self.nam.set(Some(n)); n });
        let (e, m) = { let m = self.meta.borrow(); let g = |k: &str| m.get(&key).filter(|_| dest.is_file()).and_then(|x| x[k].as_str()).unwrap_or("").to_owned(); (g("etag"), g("last_modified")) };
        let me = self.clone(); q::fetch(&nam, url, &e, &m, DL_CAP as i64, bind!(me, |r| me.fetch_done(&key, Some(r), fallback, &dest, l, inc)))
    }
    #[doc(hidden)] pub fn fetch_done(&self, key: &str, r: Option<q::Reply>, fallback: Option<&'static str>, dest: &Path, l: &'static catalog::List, inc: bool) {
        let mut m = self.meta.borrow().get(key).and_then(|x| x.as_object().cloned()).unwrap_or_default(); let go = || -> std::io::Result<(bool, bool)> {
            let Some(r) = r.filter(|r| r.https) else { return Ok((false, false)) }; if r.status == 304 && dest.is_file() { return Ok((true, false)); } if !r.ok || r.status != 200 || !valid_list(r.data) { return Ok((false, false)); }
            if let Some(d) = dest.parent() { std::fs::create_dir_all(d)? } let changed = std::fs::read(dest).ok().as_deref() != Some(r.data);
            if changed { let mut t = dest.as_os_str().to_owned(); t.push(".tmp"); std::fs::write(&t, r.data)?; std::fs::rename(&t, dest)? }
            let s = |x: String| if x.is_empty() { J::Null } else { x.into() }; m.insert("etag".into(), s(r.etag)); m.insert("last_modified".into(), s(r.modified)); Ok((true, changed))
        };
        let now = catalog::now();
        match go() {
            Err(_) => self.dl_failed.borrow_mut().push(key.to_owned()),
            Ok((true, changed)) => {
                m.insert("fetched".into(), now.into()); m.insert("ok".into(), true.into()); m.insert("tried".into(), now.into()); self.meta.borrow_mut().insert(key.to_owned(), m.into()); if changed { self.dl_changed.set(true) }
                // pliki !#include (tylko z tego samego katalogu)
                if !inc { for n in l.includes { if let Some(u) = catalog::include_url(l, n) { self.dl_pending.set(self.dl_pending.get() + 1); self.fetch(format!("{}__{n}", l.id), &u, None, catalog::include_path(l.id, n, &self.home), l, true) } } }
            }
            Ok(_) => { if let Some(f) = fallback { return self.fetch(key.to_owned(), f, None, dest.to_owned(), l, inc); } m.insert("ok".into(), false.into()); m.insert("tried".into(), now.into()); self.meta.borrow_mut().insert(key.to_owned(), m.into()); self.dl_failed.borrow_mut().push(key.to_owned()) }
        }
        self.dl_pending.set(self.dl_pending.get() - 1); if self.dl_pending.get() <= 0 { let me = self.clone(); single_shot(0, bind!(me, | | me.downloads_finished())) }
    }
    fn downloads_finished(&self) {
        if !self.dl_running.replace(false) { return; } let _ = catalog::save_meta(&self.meta.borrow(), &self.home);
        if self.force_again.replace(false) { return self.start_updates(true, false); }
        let have = self.enabled_ids().iter().any(|i| catalog::list_path(i, &self.home).is_file()) || !py::strip(&self.user_filters()).is_empty();
        let stale = self.meta.borrow().get("_build_rust").and_then(|b| b["sig"].as_str()) != Some(&self.sig()[..]); let net = self.net.borrow().is_some();
        let need = have && (self.dl_changed.get() || !net || stale) || net && stale; self.need_build.set(false); let mut f = self.dl_failed.borrow().clone(); f.sort(); f.dedup();
        if !f.is_empty() && !need { *self.error.borrow_mut() = format!("Nie udało się pobrać: {}", f.join(", ")) }
        if need { self.compile() } else { self.state.set(""); self.finish(f.is_empty() || net) }
        self.schedule()
    }
    fn finish(&self, ok: bool) { let v = self.dl_done.take(); self.status_changed.emit(()); for f in v { guard(|| f(ok)) } }
    fn schedule(&self) {
        let now = catalog::now(); let m = self.meta.borrow();
        let best = self.ids_with_psl().into_iter().filter_map(catalog::get).map(|l| { let f = catalog::num(&m, l.id, "fetched"); if f == 0.0 || m.get(l.id).is_some_and(|x| x["ok"] == false) { let t = catalog::num(&m, l.id, "tried"); (if t == 0.0 { now } else { t }) + 3600.0 } else { f + l.expires_h as f64 * 3600.0 } }).fold(f64::INFINITY, f64::min);
        drop(m); if best.is_finite() { self.timer.start_i(((best - now).clamp(60.0, 20.0 * 86400.0) * 1000.0) as i64) }
    }

    // ---------------------------------------------------------------- kompilacja (podproces)
    fn compile(&self) {
        if self.out_name.borrow().is_some() { return self.compile_again.set(true); }
        let mut n = self.builds().last().map_or(1, |b| b.0 + 1); while self.root.join(format!("rust-build-{n}")).exists() { n += 1 } let name = format!("rust-build-{n}"); let out = self.root.join(&name); let cfgp = self.root.join(format!("{name}.json"));
        let sig = self.sig(); let cfg = catalog::build_config(&self.enabled_ids(), &self.user_filters(), &self.home);
        if let Err(e) = std::fs::create_dir_all(&self.root).and_then(|_| std::fs::write(&cfgp, cfg.to_string())) { self.state.set(""); *self.error.borrow_mut() = format!("Błąd zapisu konfiguracji filtrów: {e}"); return self.finish(false); }
        let (prog, args) = compiler_command(cfg["lists_dir"].as_str().unwrap_or(""), &out.to_string_lossy(), &cfgp.to_string_lossy());
        *self.out_name.borrow_mut() = Some(name); let no = self.proc_no.get() + 1; self.proc_no.set(no); self.state.set("kompilacja"); self.status_changed.emit(()); let (me, t0) = (self.clone(), Instant::now());
        q::process(&self.w, &prog, &args, COMPILE_TIMEOUT_MS, bind!(me, |code, log| if me.proc_no.get() == no && me.out_name.borrow().is_some() { me.compiled(code, &log, &out, &cfgp, &sig, t0) }))
    }
    fn compiled(&self, code: i64, log: &str, out: &Path, cfgp: &Path, sig: &str, t0: Instant) {
        *self.out_name.borrow_mut() = None; let n = log.chars().count(); *self.compile_log.borrow_mut() = log.chars().skip(n.saturating_sub(4000)).collect(); self.compile_ms.set(t0.elapsed().as_millis() as i64); let _ = std::fs::remove_file(cfgp); self.state.set("");
        let mut ok = code == 0 && out.join("info.json").is_file();
        if ok {
            match Self::read_build(out) {
                Ok(b) => { self.error.borrow_mut().clear(); self.swap(b); self.meta.borrow_mut().insert("_build_rust".into(), json!({"dir": out.file_name().map(|n| n.to_string_lossy()), "sig": sig, "at": catalog::now()})); let _ = catalog::save_meta(&self.meta.borrow(), &self.home); }
                Err(e) => { ok = false; *self.error.borrow_mut() = format!("Nie udało się wczytać filtrów: {e}") }
            }
        } else {
            let mut p = out.as_os_str().to_owned(); p.push(".err"); let e = std::fs::read_to_string(p).ok().and_then(|e| py::lines(py::strip(&e)).last().map(|l| format!(": {}", cut(l, 200)))).unwrap_or_default();
            *self.error.borrow_mut() = format!("Kompilacja filtrów nie powiodła się{e}"); let _ = std::fs::remove_dir_all(out);
        }
        if self.compile_again.replace(false) { let me = self.clone(); return single_shot(0, bind!(me, | | me.compile())); }
        self.finish(ok)
    }
}
fn valid_list(d: &[u8]) -> bool {
    if d.is_empty() || d.len() > DL_CAP { return false; } let h = String::from_utf8_lossy(&d[..d.len().min(512)]).trim_start().to_ascii_lowercase();
    !(h.starts_with("<!doctype html") || h.starts_with("<html") || d[..d.len().min(4096)].contains(&0)) && d.contains(&b'.')   // portal logowania Wi-Fi, strona błędu, plik binarny
}
fn allow_guard(a: &[J]) -> String {
    if a.is_empty() { return String::new(); }
    format!("var t=location.hostname;try{{if(window.top!==window){{var o=location.ancestorOrigins;if(o&&o.length)t=new URL(o[o.length-1]).hostname;}}}}catch(e){{}}var A={};for(var j=0;j<A.length;j++){{var d=A[j];if(t===d||(t.length>d.length&&t.slice(-d.length-1)===\".\"+d))return;}}", py::js(&J::Array(a.to_vec())))
}
fn bundle(rows: &[J]) -> Option<String> {
    let args = |e: &J| -> Option<(String, Vec<String>)> { let a = e.as_array()?; Some((a.first()?.as_str()?.to_owned(), a.get(1)?.as_array()?.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_owned)).collect())) }; let mut un = HashSet::new();
    for e in rows.iter().flat_map(|r| r["unjs"].as_array()).flatten() { if e[0] == "*" { return None; } un.extend(args(e)) }
    let v: Vec<_> = rows.iter().flat_map(|r| r["js"].as_array()).flatten().filter_map(|e| args(e).filter(|x| !un.contains(x)).map(|(name, args)| scriptlets::Rule { name, args, trusted: e[2].as_bool().unwrap_or(false) })).collect(); scriptlets::build(&v, None)
}
/// Program i argumenty podprocesu kompilatora: ten sam plik wykonywalny z przełącznikiem `--luna-adblock-compile` (obsłuż go na początku main przez `compiler::main`).
pub fn compiler_command(lists: &str, out: &str, cfg: &str) -> (String, Vec<String>) { (std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(), ["--luna-adblock-compile", lists, out, cfg].map(str::to_owned).to_vec()) }
