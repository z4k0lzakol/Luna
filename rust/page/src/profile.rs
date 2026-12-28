//! Profile silnika stron: główny, kontenery, prywatny; skrypty Luny, pamięć, słowniki pisowni.
use crate::*;
use luna_base::{Store, accept_language, dict_dir, focus_active, paths, txt};
use luna_core::{qt::*, *};
use luna_secure::{base_domain, util::random};
use regex::Regex;
use std::{cell::RefCell, path::Path, rc::Rc, sync::LazyLock, time::Instant};

thread_local! {
    static PROFILE: RefCell<Option<QWebEngineProfile>> = const { RefCell::new(None) };
    static CONTAINERS: RefCell<Vec<(String, QWebEngineProfile)>> = const { RefCell::new(vec![]) };
    static PAGES: RefCell<Vec<W<LunaPage>>> = const { RefCell::new(vec![]) };
}
/// Klucz sesji (losowy przy każdym starcie): komunikaty konsoli bez niego nie pochodzą ze skryptów Luny.
pub static PW_KEY: LazyLock<String> = LazyLock::new(|| format!("__luna_{}:", random::<8>().iter().map(|b| format!("{b:02x}")).collect::<String>()));
/// Skrypt z kluczem sesji w miejscu `%K%`.
pub fn with_key(src: &str) -> String { src.replace("%K%", &PW_KEY) }

/// Jeden trwały profil dla całej Luny: logowania na stronach (też w panelu AI) zostają po restarcie.
/// container != "" → osobny profil kontenera (własne ciasteczka i logowania, np. drugie konto w tym samym serwisie);
/// `txt::PRIVATE` → okno prywatne: profil bez zapisu na dysk (ciasteczka i historia znikają po zamknięciu).
pub fn get_profile(container: &str) -> QWebEngineProfile {
    let base = paths().home.join(".luna_profile");
    if container.is_empty() {
        if let Some(p) = PROFILE.with(|p| *p.borrow()).filter(|p| living(p.0)) { return p; }
        let p = QWebEngineProfile::new_s_Object("Luna", app()); setup_profile(&p, Some(&base)); PROFILE.with(|x| *x.borrow_mut() = Some(p)); return p;
    }
    if let Some(p) = container_profile(container) { return p; }
    let p = if container == txt::PRIVATE { let p = QWebEngineProfile::new_Object(app()); setup_profile(&p, None); p }
        else { let p = QWebEngineProfile::new_s_Object(&format!("Luna-{container}"), app()); setup_profile(&p, Some(&base.join("kontenery").join(container))); p };
    CONTAINERS.with(|c| c.borrow_mut().push((container.into(), p))); p
}
/// `_CONTAINER_PROFILES.get(container)`: profil kontenera, jeśli już powstał.
pub fn container_profile(container: &str) -> Option<QWebEngineProfile> { CONTAINERS.with(|c| c.borrow().iter().find(|x| x.0 == container && living(x.1.0)).map(|x| x.1)) }
/// `_CONTAINER_PROFILES.items()`
pub fn container_profiles() -> Vec<(String, QWebEngineProfile)> { CONTAINERS.with(|c| c.borrow().iter().filter(|x| living(x.1.0)).cloned().collect()) }
/// `_CONTAINER_PROFILES.pop(container, None)`: następna karta tego kontenera dostanie nowy profil. Stary działa, dopóki ma strony.
pub fn pop_container(container: &str) -> Option<QWebEngineProfile> { CONTAINERS.with(|c| { let mut c = c.borrow_mut(); let i = c.iter().position(|x| x.0 == container)?; Some(c.remove(i).1) }).filter(|p| living(p.0)) }
/// Zamknięto ostatnie okno prywatne: ciasteczka i logowania znikają razem z nim. Profil jest usuwany dopiero po swoich stronach.
pub fn drop_private_profile() { if let Some(p) = pop_container(txt::PRIVATE) { delete_when_unused(p) } }
fn delete_when_unused(p: QWebEngineProfile) {
    if !living(p.0) { return; }
    // profil z pobranymi plikami zostaje (należą do niego wpisy na liście, a trwające pobieranie by się przerwało)
    if !luna_pages().iter().any(|x| x.w.profile() == p) { if !downloads().is_some_and(|d| d.items().iter().any(|r| r.parent().0 == p.0)) { p.deleteLater(); } return; }
    single_shot(500, move || delete_when_unused(p));
}
/// Łączy się z witryną, zanim użytkownik ją otworzy (nazwa serwera, połączenie i szyfrowanie: ok. 80 ms). Serwer nie dostaje żadnego zapytania.
/// Robi to pusta, niewidoczna strona należąca do okna; ta sama witryna najwyżej raz na 30 s.
pub fn connect_early(window: &QWidget, url: &str) {
    thread_local! { static LAST: RefCell<Option<(String, Instant)>> = const { RefCell::new(None) }; }
    let o = origin_of(&QUrl::new_s(url).toString()); if !o.starts_with("https://") { return; }
    if LAST.with(|l| { let mut l = l.borrow_mut(); let again = l.as_ref().is_some_and(|l| l.0 == o && l.1.elapsed().as_secs() < 30); if !again { *l = Some((o.clone(), Instant::now())); } again }) { return; }
    let p = QWebEnginePage::new_WebEngineProfile_Object(&get_profile(""), *window); p.setHtml(&format!("<link rel=preconnect href='{o}'>"));
    single_shot(3000, move || if living(p.0) { p.deleteLater(); });
}
/// Wszystkie istniejące profile: główny i kontenery.
pub fn all_profiles() -> Vec<QWebEngineProfile> { PROFILE.with(|p| *p.borrow()).into_iter().chain(container_profiles().into_iter().map(|x| x.1)).filter(|p| living(p.0)).collect() }

pub(crate) fn register_page(p: &LunaPage) { PAGES.with(|l| { let mut l = l.borrow_mut(); l.retain(|x| x.up().is_some_and(|x| living(x.w.0))); l.push(p.weak()); }) }
/// Wszystkie żywe strony (`LUNA_PAGES`).
pub fn luna_pages() -> Vec<LunaPage> { PAGES.with(|l| l.borrow().iter().filter_map(|x| x.up()).filter(|x| living(x.w.0)).collect()) }
/// Koniec programu: usuwa pełne ekrany, wyskakujące okna i strony, a dopiero potem profile (odwrotna kolejność zawiesza silnik).
/// Wołać po zamknięciu okien, przed `exit_process`.
pub fn close_pages() {
    close_fullscreens(); for v in popups() { v.delete_now(); }
    for p in luna_pages() { let v = QWebEngineView::forPage(p.w); if let Some(v) = WebView::from_qt(v.0) { v.delete_now(); } }
    for p in luna_pages() { delete_object(&p.w); }
    for p in all_profiles() { delete_object(&p); }
    PROFILE.with(|p| *p.borrow_mut() = None); CONTAINERS.with(|c| c.borrow_mut().clear());
}

/// Logowanie Google: accounts.google.com odrzuca przeglądarki, które uzna za „wbudowane w inną aplikację” (Qt WebEngine,
/// Electron, CEF) – „Sign in with a supported browser”. Tylko dla stron logowania Google Luna przedstawia się jak Firefox
/// (to samo robi qutebrowser, też oparty na Qt WebEngine); wszystkie inne strony widzą zwykłe Chromium.
pub fn google_signin_headers(info: &QWebEngineUrlRequestInfo) {
    if txt::GOOGLE_SIGNIN_HOSTS().l().has_str(&info.requestUrl().host()) { info.setHttpHeader(b"User-Agent", firefox_ua().as_bytes()); }
}
/// `FIREFOX_UA` dla tego systemu.
pub fn firefox_ua() -> String {
    let os = if cfg!(windows) { "Windows NT 10.0; Win64; x64" } else if cfg!(target_os = "macos") { "Macintosh; Intel Mac OS X 10.15" } else { "X11; Linux x86_64" };
    format!("Mozilla/5.0 ({os}; rv:158.0) {}", txt::_FF)
}

// QWebEngineSettings::WebAttribute, których nie ma w rust/qt
const SCROLL_ANIMATOR: i64 = 11; const DNS_PREFETCH: i64 = 29; const CANVAS_2D: i64 = 17; const FULLSCREEN: i64 = 14; const SCREEN_CAPTURE: i64 = 15; const PLUGINS: i64 = 13; const PDF_VIEWER: i64 = 30;
use QWebEngineSettingsE::WebAttribute as A;

fn setup_profile(p: &QWebEngineProfile, base: Option<&Path>) {
    track(p);
    if let Some(b) = base {
        let _ = std::fs::create_dir_all(b);
        p.setPersistentStoragePath(&b.join("data").to_string_lossy()); p.setCachePath(&b.join("cache").to_string_lossy());
        p.setPersistentCookiesPolicy(QWebEngineProfileE::PersistentCookiesPolicy::ForcePersistentCookies);
    }
    if let Some(d) = downloads() { p.on_downloadRequested(bind!(d, |r| d.on_request(&r))); }
    // płynność i szybkość: płynne przewijanie (jak w Chrome), wcześniejsze DNS, akcelerowany canvas, pełny ekran na prośbę strony
    // (przycisk w odtwarzaczach filmów), przechwytywanie ekranu (rozmowy), wbudowana przeglądarka PDF (inaczej PDF tylko się pobierają)
    for a in [SCROLL_ANIMATOR, DNS_PREFETCH, CANVAS_2D, FULLSCREEN, SCREEN_CAPTURE, PLUGINS, PDF_VIEWER] { p.settings().setAttribute(a, true); }
    apply_bfcache(p);   // błyskawiczne „Wstecz” – przełącznik w Funkcjach (pamięć vs. szybkość cofania)
    if base.is_some() { p.setHttpCacheMaximumSize(300 * 1024 * 1024); }
    apply_spellcheck(p); apply_language(p);
    // decyzje o uprawnieniach zapamiętane na dysku (okno prywatne: tylko w pamięci); powiadomienia stron
    use QWebEngineProfileE::PersistentPermissionsPolicy as Pol;
    p.setPersistentPermissionsPolicy(if base.is_some() { Pol::StoreOnDisk } else { Pol::StoreInMemory });
    p.set_presenter(SiteNotifications::present);
    // zwykły Chromium zamiast „QtWebEngine” w User-Agent – logowanie (np. Google) rzadziej jest blokowane
    static UA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*QtWebEngine/\S+").unwrap());
    p.setHttpUserAgent(&UA.replace_all(&p.httpUserAgent(), ""));
    if let Some(s) = shield() { s.install(p); }   // osobny interceptor profilu, schemat zasobów zastępczych, kosmetyka
    use QWebEngineScriptE::InjectionPoint::{DocumentCreation, DocumentReady};
    for (name, src, world, point) in [("luna-hasla", txt::PW_JS, APP_WORLD, DocumentReady), ("luna-peek", txt::PEEK_JS, APP_WORLD, DocumentCreation),
        ("luna-formularze", txt::FORM_JS, APP_WORLD, DocumentReady)] {
        let s = QWebEngineScript::new(); s.setName(name); s.setSourceCode(&with_key(src)); s.setWorldId(world); s.setInjectionPoint(point); s.setRunsOnSubFrames(name == "luna-formularze"); p.scripts().insert(&s);   // pola karty często są w ramce operatora płatności
    }
    draft_script(p); extra_scripts(p);
}

// --- pamięć: błyskawiczne „Wstecz” (back-forward cache) jako przełącznik; usypianie kart przy braku RAM ---
pub fn apply_bfcache(p: &QWebEngineProfile) { p.settings().setAttribute(A::BackForwardCacheEnabled, txt::BFCACHE().get("on").truthy()); }
/// `BFCACHE["on"] = on` i wszystkie profile.
pub fn set_bfcache(on: bool) { txt::BFCACHE().d().set("on", on); for p in all_profiles() { apply_bfcache(&p); } }
/// true, gdy w systemie brakuje wolnej pamięci RAM (zajęte ≥ 85% albo wolne < 1,5 GB) – Windows.
pub fn low_memory() -> bool {
    #[cfg(windows)] {
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() && (m.dwMemoryLoad >= 85 || (m.ullAvailPhys as f64) < 1.5 * 1073741824.0)
    }
    #[cfg(not(windows))] { false }
}

// --- język stron (Accept-Language i navigator.languages) ---
pub fn apply_language(p: &QWebEngineProfile) { set_accept_language(p, &accept_language()); }
/// Po zmianie języka, regionu albo położenia: wszystkie profile; otwarte strony biorą nowy język po odświeżeniu.
pub fn refresh_language() {
    thread_local! { static LAST: RefCell<String> = RefCell::default(); }
    let l = accept_language(); if LAST.with(|x| *x.borrow() == l) { return; } for p in all_profiles() { apply_language(&p); } LAST.with(|x| *x.borrow_mut() = l);
}

// --- sprawdzanie pisowni (polski + angielski): czerwone podkreślenia i podpowiedzi pod prawym przyciskiem myszy ---
fn missing(lang: &str) -> bool { !dict_dir().join(format!("{lang}.bdic")).is_file() }
pub fn spell_langs() -> Vec<String> { txt::DICTS().d().keys().into_iter().filter(|l| !missing(l)).collect() }
pub fn apply_spellcheck(p: &QWebEngineProfile) {
    let l = if txt::SPELL().get("on").truthy() { spell_langs() } else { vec![] };
    p.setSpellCheckLanguages(&l.iter().map(String::as_str).collect::<Vec<_>>()); p.setSpellCheckEnabled(!l.is_empty());
}
/// `SPELL["on"] = on` i wszystkie profile.
pub fn set_spellcheck(on: bool) { txt::SPELL().d().set("on", on); for p in all_profiles() { apply_spellcheck(&p); } }
/// Pobiera brakujące słowniki (raz; ok. 3,7 MB) i włącza je we wszystkich profilach.
pub fn ensure_dictionaries(store: &Store, done: Option<Rc<dyn Fn()>>) {
    let miss: Vec<(Rc<str>, V)> = txt::DICTS().d().items().into_iter().filter(|(l, _)| missing(l)).collect(); let sp = txt::SPELL().d();
    if miss.is_empty() || sp.get("busy").truthy() || !sp.get("on").truthy() { return; }
    sp.set("busy", true); let left = Rc::new(std::cell::Cell::new(miss.len()));
    for (lang, file) in miss {
        let (left, sp, done) = (left.clone(), sp.clone(), done.clone());
        store.http_ex(&service_url(format!("{}{}", txt::DICT_URL, file.s())), &[], 60000, true, move |r| {
            if r.status == Some(200) && r.data.starts_with(b"BDic") && r.data.len() < 30 * 1024 * 1024 {
                let d = dict_dir(); let tmp = d.join(format!("{lang}.tmp"));
                let _ = std::fs::create_dir_all(&d).and_then(|_| std::fs::write(&tmp, &r.data)).and_then(|_| std::fs::rename(&tmp, d.join(format!("{lang}.bdic"))));
            }
            left.set(left.get() - 1);
            if left.get() == 0 { sp.set("busy", false); for p in all_profiles() { apply_spellcheck(&p); } if let Some(f) = &done { f(); } }
        });
    }
}

// --- ciemny tryb stron (Funkcje / burger) i strony-wyjątki (domeny główne) ---
pub fn dark_for(url: &str) -> bool { let d = txt::DARK(); d.get("on").truthy() && !d.get("except").l().has_str(&base_domain(&QUrl::new_s(url).host())) }
/// Ciemny tryb z ustawień → wszystkie otwarte strony od razu, bez przeładowania.
pub fn set_dark(on: bool, except: &[String]) { let d = txt::DARK().d(); d.set("on", on); d.set("except", except.to_vec()); for p in luna_pages() { p.apply_dark(None); } }

/// Tryb skupienia: true – powiadomienie ma czekać (i zostało doliczone).
pub(crate) fn held_by_focus() -> bool { let on = focus_active() || luna_base::curtain_down(); if on { let f = txt::FOCUS().d(); f.set("held", f.get("held").i() + 1); } on }
