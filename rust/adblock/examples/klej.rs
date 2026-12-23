//! Test połączenia z Qt w prawdziwym WebEngine – odpowiednik tests/adblock/test_glue.py (te same sprawdzenia, w tej samej kolejności).
//! Tymczasowy katalog domowy, serwer HTTP na *.localhost, bez sieci. Dodatkowo `--zrodla <dom> <wejście.json> <wyjście.json>`: skrypty hostów i decyzje do porównania z Pythonem.
use luna_adblock::{ab::{self, Action, AdBlock, LRU_HOSTS, Req}, catalog, netfilter as nf, scriptlets};
use luna_core::{*, qt::*};
use serde_json::{Value as J, json};
use std::{cell::{Cell, RefCell}, io::{BufRead, BufReader, Write}, path::{Path, PathBuf}, rc::Rc, sync::{Arc, Mutex, atomic::{AtomicU16, Ordering}}, time::{Duration, Instant}};

static SEEN: Mutex<Vec<(String, String)>> = Mutex::new(vec![]); static PORT: AtomicU16 = AtomicU16::new(0);
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89\0\0\0\rIDATx\x9cc`\0\0\0\x02\0\x01T\xa2O]\0\0\0\0IEND\xaeB`\x82";
const PAGE: &str = r##"<!doctype html><html><head><meta charset=utf-8><title>site</title></head><body>
<div class="ad-x" id="spec">spec</div>
<div class="glue-generic-bait" id="gen">gen</div>
<script>
window.R = {};
function ld(id, url){ var s=document.createElement('script'); s.onload=function(){R[id]='load'}; s.onerror=function(){R[id]='error'};
  s.src=url; document.head.appendChild(s); }
ld('surr', 'http://ads.localhost:%P%/tag/surrogate.js');
ld('plain', 'http://ads.localhost:%P%/x/other.js');
var i=new Image(); i.onload=function(){R.img='load:'+i.naturalWidth}; i.onerror=function(){R.img='error'};
i.src='http://ads.localhost:%P%/pix.png';
var f=document.createElement('iframe'); f.onload=function(){R.frame='load'}; f.src='http://ads.localhost:%P%/frame.html';
document.body.appendChild(f);
fetch('http://ads.localhost:%P%/probe.txt',{mode:'no-cors'}).then(function(r){R.fetch='ok:'+r.type},function(e){R.fetch='err'});
fetch('http://ads.localhost:%P%/pagead/show_ads.js',{method:'HEAD',mode:'no-cors'}).then(function(r){R.fetchjs='ok:'+r.type},function(e){R.fetchjs='err'});
</script></body></html>"##;
const USER: &str = r##"! test filters (user list)
||ads.localhost^
||ads.localhost^*/tag/surrogate.js$script,redirect=googletagservices_gpt.js
site-a.localhost##.ad-x
##.glue-generic-bait
##a[href^="http://blocked.localhost"]
site-a.localhost##+js(set-constant, lunaGlueConst, true)
||blocked.localhost^$document
||pop.localhost^$popup
$removeparam=utm_source
"##;
fn handle(mut s: std::net::TcpStream) {
    let mut r = BufReader::new(match s.try_clone() { Ok(x) => x, Err(_) => return });
    loop {
        let (mut line, mut host) = (String::new(), String::new()); let mut inm = String::new(); if r.read_line(&mut line).unwrap_or(0) == 0 { return; }
        loop { let mut h = String::new(); if r.read_line(&mut h).unwrap_or(0) == 0 { return; } if h.trim().is_empty() { break; } if let Some((k, x)) = h.split_once(": ") && ["if-none-match", "if-modified-since", "user-agent"].contains(&&k.to_lowercase()[..]) { inm.push_str(&format!("{}={};", k.to_lowercase(), x.trim())) } if let Some(v) = h.to_lowercase().strip_prefix("host:") { host = v.trim().split(':').next().unwrap_or("").into() } }
        let line = if inm.is_empty() { line } else { SEEN.lock().unwrap().push(("nagłówki".into(), inm.clone())); line }; let mut w = line.split(' '); let (m, path) = (w.next().unwrap_or(""), w.next().unwrap_or("/").to_owned()); let p = path.split('?').next().unwrap_or("").to_owned(); SEEN.lock().unwrap().push((host.clone(), path));
        if p == "/lista" || p == "/duza" {
            let hit = inm.contains("if-none-match=\"v1\""); let n = if p == "/duza" { 3 << 20 } else { 40 }; let b = if hit { vec![] } else { b"||a.example^\n".iter().cycle().take(n).copied().collect::<Vec<u8>>() };
            let h = format!("HTTP/1.1 {}\r\nETag: \"v1\"\r\nLast-Modified: Mon, 21 Dec 2026 10:00:00 GMT\r\nContent-Length: {}\r\n\r\n", if hit { "304 Not Modified" } else { "200 OK" }, b.len()); if s.write_all(h.as_bytes()).is_err() { return; } for c in b.chunks(256 << 10) { if s.write_all(c).is_err() { return; } if p == "/duza" { std::thread::sleep(Duration::from_millis(60)) } } continue;   // Qt zgłasza postęp co 100 ms
        }
        let (b, t): (Vec<u8>, _) = if host.starts_with("ads.") || host.starts_with("pop.") { if p.ends_with(".png") { (PNG.into(), "image/png") } else { (b"window.__realAd = 1;".to_vec(), "application/javascript") } }
            else if p == "/" || p.ends_with(".html") { (PAGE.replace("%P%", &PORT.load(Ordering::Relaxed).to_string()).into(), "text/html; charset=utf-8") } else { (b"ok".to_vec(), "text/plain") };
        let mut o = format!("HTTP/1.1 200 OK\r\nContent-Type: {t}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *\r\n\r\n", b.len()).into_bytes(); if m != "HEAD" { o.extend(b) } if s.write_all(&o).is_err() { return; }
    }
}
fn serve() -> u16 { let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let p = l.local_addr().unwrap().port(); std::thread::spawn(move || for s in l.incoming().flatten() { std::thread::spawn(move || handle(s)); }); p }
fn seen(h: &str) -> bool { SEEN.lock().unwrap().iter().any(|x| x.0 == h) }
fn clear() { SEEN.lock().unwrap().clear() }

struct St { d: Dict, saves: Cell<u32> }
impl ab::Store for St { fn settings(&self) -> Dict { self.d.clone() } fn feature(&self, n: &str) -> bool { let f = self.d.get("features").d(); !f.has(n) || f.get(n).truthy() } fn save_soon(&self) { self.saves.set(self.saves.get() + 1) } }
fn v(j: J) -> V { V::from(j) }
fn tick() { QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(3)) }
fn wait(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { tick() } }
fn until(ms: u64, f: impl Fn() -> bool) -> bool { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { if f() { return true; } wait(20) } f() }
#[derive(Default)] struct T { n: u32, bad: Vec<String> }
impl T {
    fn c(&mut self, name: &str, ok: bool, d: impl std::fmt::Debug) { self.n += 1; if ok { println!("ok   {name}") } else { println!("BŁĄD {name} {d:?}"); self.bad.push(name.into()) } }
    fn end(&self) -> ! { println!("\n{} sprawdzeń, {} błędów {:?}", self.n, self.bad.len(), self.bad); std::io::stdout().flush().ok(); std::process::exit(!self.bad.is_empty() as i32) }
}
fn js(p: &QWebEnginePage, code: &str) -> J { let o = Rc::new(RefCell::new(None)); let q = o.clone(); p.runJavaScript_s_i_cb(code, 0, move |x| *q.borrow_mut() = Some(x)); until(5000, || o.borrow().is_some()); o.take().unwrap_or(J::Null) }
fn load(p: &QWebEnginePage, done: &Rc<Cell<Option<bool>>>, url: &str) -> bool { done.set(None); p.load(&QUrl::new_s(url)); until(15000, || done.get().is_some()); done.get() == Some(true) }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).is_some_and(|x| x == "--luna-adblock-compile") { std::process::exit(luna_adblock::compiler::main(&a[2..])) }
    if a.get(1).is_some_and(|x| x == "--zrodla") { return sources(&a) }
    let tmp = PathBuf::from(a.get(1).expect("podaj katalog tymczasowy")).join(format!("klej-{}", std::process::id())); std::fs::create_dir_all(&tmp).unwrap();
    unsafe { std::env::set_var("USERPROFILE", &tmp); std::env::set_var("HOME", &tmp) }
    std::thread::spawn(|| { std::thread::sleep(Duration::from_secs(170)); println!("przekroczono 170 s"); std::process::exit(3) });
    let port = serve(); PORT.store(port, Ordering::Relaxed); let mut t = T::default(); let url = |h: &str, p: &str| format!("http://{h}.localhost:{port}{p}");
    t.c("schemat zarejestrowany przed QApplication", ab::register_schemes() && ab::scheme_ok(), ()); 
    let app = app_new(&[a[0].clone(), "--webEngineArgs".into(), "--disable-gpu".into(), "--no-proxy-server".into()]);
    let lists: serde_json::Map<String, J> = catalog::LISTS.iter().filter(|l| l.id != "psl").map(|l| (l.id.to_owned(), false.into())).collect(); let d = Dict::new(); d.set("adblock_lists", v(lists.into())); d.set("adblock_user", USER);
    let store = Rc::new(St { d: d.clone(), saves: Cell::new(0) }); let t0 = Instant::now();
    let b = AdBlock::new(store.clone(), Some(&tmp), ["legacy-tracker.localhost".to_owned()], None, app); let el = t0.elapsed();
    t.c("konstruktor bez kompilacji jest tani", el.as_millis() < 200, el); t.c("brak kompilacji → tryb awaryjny", b.net.borrow().is_none(), ());
    let prof = QWebEngineProfile::new_Object(app); b.install(&prof); let page = QWebEnginePage::new_WebEngineProfile_Object(prof, app);
    { let b = b.clone(); page.set_acceptNavigationRequest(move |u, k, m| { b.prepare_page(&page, &u, m); page.base_acceptNavigationRequest(&u, k, m) }); }
    let done = Rc::new(Cell::new(None)); { let d = done.clone(); page.on_loadFinished(move |ok| d.set(Some(ok))); }
    let world7 = || prof.scripts().find("").iter().filter(|s| luna_adblock::qt_most::script_world(s) == 7).count(); let site = url("site-a", "/");
    // tryb awaryjny
    clear(); load(&page, &done, &site); until(3000, || seen("ads.localhost")); t.c("tryb awaryjny przepuszcza domeny spoza listy", seen("ads.localhost"), ());
    d.set("features", v(json!({}))); b.domains.borrow_mut().insert("ads.localhost".into()); clear(); load(&page, &done, &site); wait(500); t.c("(dodatkowe) tryb awaryjny blokuje domenę z listy na cudzej stronie", !seen("ads.localhost") && b.count(&site) > 0, ()); b.domains.borrow_mut().remove("ads.localhost"); b.reset(&site);
    // kompilacja w podprocesie
    b.meta.borrow_mut().insert("psl".into(), json!({"ok": false, "tried": catalog::now()}));
    let res = Rc::new(Cell::new(None)); let hook = || { res.set(None); let r = res.clone(); b.when_done(Rc::new(move |ok| r.set(Some(ok)))) }; hook(); b.reconfigure(); until(60000, || res.get().is_some());
    t.c("kompilacja w podprocesie", res.get() == Some(true) && b.net.borrow().is_some(), (res.get(), b.error.borrow().clone(), b.compile_log.borrow().clone())); if b.net.borrow().is_none() { t.end() }
    println!("     podproces {} ms, reguł {}", b.compile_ms.get(), b.rules_total());
    t.c("reguły policzone", b.rules_total() >= 7, b.info.borrow()); let dir = b.build_dir.borrow().clone(); t.c("katalog kompilacji istnieje", dir.as_ref().is_some_and(|d| d.is_dir()), &dir);
    t.c("podpis kompilacji zapisany", b.meta.borrow()["_build_rust"]["sig"] == b.sig(), ()); t.c("skrypt kosmetyki profilu wstawiony", world7() == 1, world7());
    // strona z reklamami
    clear(); let ok = load(&page, &done, &site); t.c("strona się wczytuje", ok, ()); let r = || js(&page, "JSON.stringify(window.R)").as_str().unwrap_or("").to_owned(); until(6000, || r().matches(':').count() >= 6);
    let m: J = serde_json::from_str(&r()).unwrap_or_default(); let yes = |c: &str| js(&page, c) == json!(true);
    t.c("żadne zapytanie nie dotarło do serwera reklam", !seen("ads.localhost"), SEEN.lock().unwrap()); t.c("$redirect → zastępczy gpt działa", m["surr"] == "load" && yes("typeof googletag==='object'&&!!googletag.cmd"), &m);
    t.c("zablokowany skrypt → noop.js", m["plain"] == "load", &m); t.c("zablokowany obraz → 2x2", m["img"] == "load:2", &m); t.c("zablokowana ramka → noop.html", m["frame"] == "load", &m);
    t.c("sonda po skrypt reklamowy udaje sukces", m["fetchjs"].as_str().is_some_and(|x| x.starts_with("ok")), &m); t.c("fetch do trackera kończy się błędem", m["fetch"] == "err", &m); t.c("prawdziwa reklama się nie uruchomiła", yes("window.__realAd===undefined"), ());
    // panel tarczy
    let bd = |h: &str| b.breakdown(&site).iter().find(|x| x.0 == h).map_or(0, |x| x.1); t.c("lista zablokowanych domen z liczbami", bd("ads.localhost") >= 4, b.breakdown(&site));
    b.set_site_exception(&site, "ads.localhost", true); t.c("wyjątek zapisany dla strony", b.site_exceptions(&site) == ["ads.localhost"] && store.saves.get() > 0, ());
    clear(); load(&page, &done, &site); wait(1200); t.c("wyjątek: zapytania do domeny przechodzą", seen("ads.localhost"), ()); t.c("wyjątek: domena nie jest liczona", bd("ads.localhost") == 0, b.breakdown(&site)); t.c("wyjątek nie działa na innych stronach", b.site_exceptions(&url("other", "/")).is_empty(), ());
    b.set_site_exception(&site, "ads.localhost", false); clear(); load(&page, &done, &site); wait(1200); t.c("wyjątek usunięty: znów blokada", !seen("ads.localhost") && d.get("shield_exc").d().is_empty(), ());
    t.c("scriptlet set-constant działa", yes("window.lunaGlueConst"), ()); t.c("brak „userscript” w stosie", !js(&page, "new Error().stack").as_str().unwrap_or("").contains("userscript"), ());
    let spec = "getComputedStyle(document.getElementById('spec')).display"; until(3000, || js(&page, spec) == "none"); t.c("## dla strony ukrywa (display:none)", js(&page, spec) == "none", ());
    until(4000, || js(&page, "getComputedStyle(document.getElementById('gen')).position") == "absolute"); t.c("ogólne ## przesuwa poza ekran", yes("(function(e){var c=getComputedStyle(e);return c.position==='absolute'&&c.display!=='none'&&e.offsetHeight>0})(document.getElementById('gen'))"), ());
    t.c("licznik strony", b.count(&site) >= 4, b.blocked.borrow()); t.c("brak śladów w DOM", yes("document.querySelectorAll('style').length===0&&!document.documentElement.attributes.length"), ());
    let st = b.profile_state(&prof).unwrap(); t.c("skrypty hosta w LRU profilu", st.lru.borrow().get("site-a.localhost").is_some_and(|x| x.len() >= 2), ()); t.c("świat strony w porządku", js(&page, "(function(){return location.hostname})()") == "site-a.localhost", ());
    // ochrona schematu
    js(&page, &format!("(function(){{var o={{}};window.__o=o;fetch('{}://l/wrongtoken/r/noop.js').then(function(r){{o.v=r.status+':';return r.text().then(function(t){{o.v=r.status+':'+t.length}})}},function(e){{o.v='fail'}});return 1}})()", *ab::SCHEME)); until(3000, || !js(&page, "window.__o&&window.__o.v").is_null());
    let o = js(&page, "window.__o.v"); t.c("schemat ze złym żetonem nic nie podaje", ["fail", "404:", "404:0"].contains(&o.as_str().unwrap_or("")), &o);
    load(&page, &done, &url("site-a", "/page.html?utm_source=x&keep=1")); until(3000, || page.url().toString().ends_with("?keep=1")); t.c("$removeparam usuwa utm_source", page.url().toString().ends_with("/page.html?keep=1"), page.url().toString());
    // strona zablokowana
    clear(); let bl = url("blocked", "/"); load(&page, &done, &bl); until(3000, || page.title() == "Strona zablokowana"); t.c("$document → strona blokady", page.url().scheme() == *ab::SCHEME && page.title() == "Strona zablokowana", (page.url().toString(), page.title())); t.c("$document: serwer nie dostał zapytania", !seen("blocked.localhost"), ());
    let h = js(&page, "document.querySelector('a.b.p').getAttribute('href')"); t.c("„Przejdź mimo to” prowadzi pod adres", h == bl[..], &h); wait(400);
    let pos = js(&page, "(function(){var a=document.querySelector('a.b.p'),c=getComputedStyle(a);return [c.display,c.position].join(',')})()"); let ps = pos.as_str().unwrap_or("none,absolute"); t.c("bez kosmetyki na naszych stronach", !ps.starts_with("none") && !ps.ends_with("absolute"), &pos);
    js(&page, "document.querySelector('a.b.p').click()"); until(8000, || page.url().host() == "blocked.localhost" && seen("blocked.localhost")); t.c("„Przejdź mimo to” działa", page.url().host() == "blocked.localhost" && seen("blocked.localhost"), ());
    load(&page, &done, &url("blocked", "/again.html")); t.c("dopuszczony host zostaje do końca sesji", page.url().host() == "blocked.localhost", ());
    // wyskakujące okna i lista wyjątków
    let pop = |h: &str| b.popup_blocked(&QUrl::new_s(&url(h, "/x")), &QUrl::new_s(&site)); t.c("$popup zablokowany", pop("pop"), ()); t.c("inne okno dozwolone", !pop("site-b"), ());
    d.set("shield_allow", v(json!(["site-a.localhost"]))); b.reload(false); t.c("zmiana wyjątków czyści skrypty hostów", st.lru.borrow().is_empty(), ()); clear(); load(&page, &done, &site); until(6000, || r().matches(':').count() >= 5);
    t.c("strona dozwolona: zapytania przechodzą", seen("ads.localhost"), ()); t.c("strona dozwolona: bez scriptletów", js(&page, "window.lunaGlueConst").is_null(), ()); wait(300); t.c("strona dozwolona: bez kosmetyki", js(&page, spec) == "block" && js(&page, "document.adoptedStyleSheets.length") == 0, ()); t.c("strona dozwolona: okna nieblokowane", !pop("pop"), ());
    d.set("shield_allow", v(json!([]))); b.reload(false);
    // wyłączenie funkcji
    d.set("features", v(json!({"adblock": false}))); b.reload(false); t.c("wyłączona: skrypt profilu usunięty", world7() == 0, ()); clear(); load(&page, &done, &site); wait(500); t.c("wyłączona: nic nie jest blokowane", seen("ads.localhost"), ()); d.set("features", v(json!({}))); b.reload(false); t.c("włączona ponownie: skrypt wraca", world7() == 1, ());
    // błąd silnika przepuszcza zapytania
    let real = b.net.borrow().clone(); let mut boom = nf::NetEngine::from_bytes(&nf::compile_network([("||ads.localhost^$3p", "x"), ("@@||site-c.localhost^$ghide,3p", "x")], None).bytes()).unwrap(); boom.set_registrable(Some(Box::new(|_| panic!("celowy błąd testu")))); std::panic::set_hook(Box::new(|_| {})); *b.net.borrow_mut() = Some(Arc::new(boom));
    let thrown = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| b.net.borrow().as_ref().unwrap().matches("http://ads.localhost/x.js", "ads.localhost", "site-c.localhost", nf::RT::SCRIPT, "GET", "").is_some())).is_err();
    clear(); let ok = load(&page, &done, &url("site-c", "/")); until(3000, || seen("ads.localhost")); t.c("błąd silnika przepuszcza zapytania", thrown && ok && seen("ads.localhost"), (thrown, ok)); let _ = std::panic::take_hook(); *b.net.borrow_mut() = real;
    // granica LRU i koszt przygotowania
    let n = LRU_HOSTS + 40; let t0 = Instant::now(); for i in 0..n { b.prepare(&prof, &QUrl::new_s(&format!("https://h{i}.example{}.com/", i % 7)), true) } let el = t0.elapsed() / n as u32;
    t.c("LRU ograniczone", st.lru.borrow().len() <= LRU_HOSTS, ()); t.c("prepare ≤ 1 ms na host", el.as_micros() < 1000, el); let k = prof.scripts().find("").len(); t.c("liczba skryptów profilu ograniczona", k <= 1 + 3 * LRU_HOSTS, k); println!("     prepare {el:?}");
    let prof2 = QWebEngineProfile::new_Object(app); b.install(&prof2); t.c("osobne przechwytywanie na profil", b.profile_state(&prof2).unwrap().interceptor != st.interceptor, ());
    // przebudowa po zmianie własnych filtrów
    hook(); let old = b.build_dir.borrow().clone().unwrap(); b.set_user_filters(&format!("{USER}site-a.localhost##+js(set-constant, lunaGlueConst2, true)\n")); until(60000, || res.get().is_some()); t.c("przebudowa po zmianie filtrów", res.get() == Some(true) && *b.build_dir.borrow() != Some(old.clone()), b.error.borrow()); t.c("stary katalog usunięty", !old.is_dir(), ());
    load(&page, &done, &site); t.c("nowe dane działają po zamianie", yes("window.lunaGlueConst2"), ());
    // dodatkowe: pobieranie list (nagłówki, 304, limit wielkości) i ocena odpowiedzi
    let nam = QNetworkAccessManager::new_Object(app); let get = |path: &str, etag: &str, lm: &str, cap: i64| { let o = Rc::new(RefCell::new(None)); let q = o.clone(); luna_adblock::qt_most::fetch(&nam, &format!("http://127.0.0.1:{port}{path}"), etag, lm, cap, move |r| *q.borrow_mut() = Some((r.status, r.https, r.ok, r.data.len(), r.etag, r.modified))); until(5000, || o.borrow().is_some()); o.take().unwrap_or_default() };
    clear(); let r1 = get("/lista", "", "", 1 << 20); t.c("(dodatkowe) pobranie listy: stan, treść, ETag, data", r1 == (200, false, true, 40, "\"v1\"".into(), "Mon, 21 Dec 2026 10:00:00 GMT".into()), &r1);
    let r2 = get("/lista", "\"v1\"", "Mon, 21 Dec 2026 10:00:00 GMT", 1 << 20); let hd = SEEN.lock().unwrap().iter().filter(|x| x.0 == "nagłówki").map(|x| x.1.clone()).collect::<Vec<_>>(); t.c("(dodatkowe) zapytanie warunkowe → 304", r2.0 == 304 && hd.last().is_some_and(|x| x.contains("if-none-match=\"v1\";") && x.contains("if-modified-since=Mon, 21 Dec 2026") && x.contains("user-agent=Mozilla/5.0;")) && !hd[0].contains("if-none"), (&r2, &hd));
    let r3 = get("/duza", "", "", 100_000); t.c("(dodatkowe) za duża lista przerwana", !r3.2, &r3);
    let l = catalog::LISTS.iter().find(|l| l.includes.is_empty() && l.id != "psl").unwrap(); let dest = catalog::list_path(l.id, &tmp); let rep = |status, https, data: &'static [u8]| luna_adblock::qt_most::Reply { status, https, ok: status == 200, data, etag: "\"e\"".into(), modified: String::new() };
    let mut say = |name: &str, r, want: bool, file: Option<&[u8]>| { b.meta.borrow_mut().shift_remove(l.id); b.fetch_done(l.id, r, None, &dest, l, false); let m = b.meta.borrow()[l.id].clone(); t.c(name, m["ok"] == want && m["tried"].is_number() && std::fs::read(&dest).ok().as_deref() == file && (!want || m["fetched"].is_number()), &m) };
    say("(dodatkowe) strona HTML zamiast listy odrzucona", Some(rep(200, true, b" <!DOCTYPE html><p>a.b")), false, None); say("(dodatkowe) przekierowanie na http odrzucone", Some(rep(200, false, b"||a.example^")), false, None); say("(dodatkowe) plik binarny odrzucony", Some(rep(200, true, b"||a.example^\0")), false, None); say("(dodatkowe) błąd serwera", Some(rep(500, true, b"||a.example^")), false, None);
    say("(dodatkowe) dobra lista zapisana", Some(rep(200, true, b"||a.example^\n")), true, Some(b"||a.example^\n")); say("(dodatkowe) 304 zostawia plik", Some(rep(304, true, b"")), true, Some(b"||a.example^\n")); say("(dodatkowe) bez https nie pobieramy", None, false, Some(b"||a.example^\n")); let _ = std::fs::remove_file(&dest); wait(50);
    // dodatkowe: błędna kompilacja nie psuje działającej blokady; pliki wersji w Pythonie zostają
    let root = catalog::root(&tmp); std::fs::create_dir_all(root.join("build-9")).unwrap(); let b2 = AdBlock::new(store.clone(), Some(&tmp), [], None, app); t.c("(dodatkowe) drugi start wczytuje gotowe dane", b2.net.borrow().is_some() && b2.rules_total() == b.rules_total(), ()); t.c("(dodatkowe) build-N wersji w Pythonie nietknięty", root.join("build-9").is_dir(), ());
    prof2.deleteLater(); wait(100); QCoreApplication::processEvents(); let _ = std::fs::remove_dir_all(&tmp); t.end()
}
/// Skrypty hostów i decyzje dla porównania z Pythonem: wejście {"allow":[…], "exc":{…}, "hosts":[[host,url]…], "req":[[url,scheme,host,fp,initiator,method,rt,worker,download]…]}.
fn sources(a: &[String]) {
    ab::register_schemes(); let app = app_new(&[a[0].clone(), "--webEngineArgs".into(), "--disable-gpu".into()]); let inp: J = serde_json::from_reader(BufReader::new(std::fs::File::open(&a[3]).unwrap())).unwrap();
    let d = Dict::new(); d.set("shield_allow", v(inp["allow"].clone())); d.set("shield_exc", v(inp["exc"].clone())); let b = AdBlock::new(Rc::new(St { d, saves: Cell::new(0) }), Some(Path::new(&a[2])), [], None, app); assert!(b.net.borrow().is_some(), "brak skompilowanych list"); let prof = QWebEngineProfile::new_Object(app);
    let norm = |s: &str| s.replace(&ab::SR[..], "SR/").replace(&ab::SCHEME[..], "SCHEMAT").replace(&scriptlets::SECRET[..], "SEKRET"); let s = |x: &J| x.as_str().unwrap_or("").to_owned();
    let h: Vec<J> = inp["hosts"].as_array().unwrap().iter().map(|x| b.sources_for(&s(&x[0]), &s(&x[1])).iter().map(|(w, t)| json!([w, norm(t)])).collect::<Vec<_>>().into()).collect(); let mut times = vec![];
    let r: Vec<J> = inp["req"].as_array().unwrap().iter().map(|x| {
        let f: Vec<String> = (0..6).map(|i| s(&x[i])).collect(); let ini = if f[4] == "SCHEMAT" { ab::SCHEME.clone() } else { f[4].clone() }; let dl = x[8] == true; let q = Req { url: &f[0], scheme: &f[1], host: &f[2], fp_host: &f[3], initiator: &ini, method: &f[5], rt: x[6].as_u64().unwrap() as u8, worker: x[7] == true, download: &|| dl };
        let t = Instant::now(); let a = b.decide(&q, &prof); times.push(t.elapsed().as_nanos() as u64); match a { Action::Pass => "".into(), Action::Block => "blok".into(), Action::Redirect(u) => norm(&u).into() } }).collect(); times.sort_unstable();
    let blocked: serde_json::Map<String, J> = b.blocked.borrow().iter().map(|(k, n)| (k.clone(), (*n).into())).collect(); let by: serde_json::Map<String, J> = b.by_domain.borrow().iter().map(|(k, m)| (k.clone(), json!(m))).collect();
    std::fs::write(&a[4], json!({"hosts": h, "req": r, "blocked": blocked, "by": by, "total": b.total.get(), "ns": [times[times.len() / 2], times.iter().sum::<u64>() / times.len() as u64, times[times.len() * 99 / 100]]}).to_string()).unwrap(); std::process::exit(0)
}
