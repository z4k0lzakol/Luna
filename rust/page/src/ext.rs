//! Drobne dodatki do Qt (cpp/dodatki.cpp) i pomocnicze do skryptów stron.
use luna_base::json_dumps_ascii;
use luna_core::{qt::*, *};

unsafe extern "C" {
    fn p_page(_: P, _: P) -> P; fn p_dialog(_: P, _: P, _: Cr, _: Dr); fn p_url_eq(_: P, _: P) -> i32; fn p_render_gone(_: P, _: P, _: Cb, _: Dr); fn p_menu_request(_: P) -> P;
    fn p_media_rows(_: P, _: i32) -> P; fn p_media_select(_: P, _: i32, _: i32); fn p_downloads_dir() -> P; fn p_wait(_: i32); fn p_send(_: P, _: P) -> i32; fn p_download(_: P, _: P); fn p_texts(_: P, _: i32) -> P; fn p_press(_: P, _: *const u8, _: usize) -> i32; fn p_delete(_: P); fn p_accept(_: P, _: *const u8, _: usize); fn p_track(_: P); fn p_frames(_: P) -> P; fn p_dead(_: P) -> i32;
}
/// Śledzi życie obiektu (widoki, strony, profile) – patrz `living`.
pub(crate) fn track(o: &QObject) { if !o.0.is_null() { unsafe { p_track(o.0) } } }
/// `alive`, które nie myli się po usunięciu obiektu z podpiętym `on_destroyed` (błąd rejestru w rust/qt).
pub fn living(p: P) -> bool { alive(p) && unsafe { p_dead(p) == 0 } }
/// `a == b` dla adresów.
pub fn url_eq(a: &QUrl, b: &QUrl) -> bool { unsafe { p_url_eq(a.0, b.0) != 0 } }
/// Strona, której okienka (alert, confirm, prompt) przechodzą przez `on_dialog`.
pub(crate) fn new_page(prof: &QWebEngineProfile, parent: impl Ptr<QObject>) -> QWebEnginePage { QWebEnginePage(unsafe { p_page(prof.0, parent.p()) }) }
/// `f(false)` – strona chce pokazać okienko (false = nie pokazuj), `f(true)` – okienko zamknięto. Tylko dla strony z `new_page`.
pub(crate) fn on_dialog(p: &QWebEnginePage, f: impl Fn(bool) -> bool + 'static) { let (d, c, r) = pack_cr(move |a| f(a[0] != 0) as u64); unsafe { p_dialog(p.0, d, c, r) } }
pub(crate) fn set_accept_language(p: &QWebEngineProfile, l: &str) { if living(p.0) { unsafe { p_accept(p.0, l.as_ptr(), l.len()) } } }
/// `page.renderProcessTerminated`: (stan, kod wyjścia).
pub(crate) fn on_render_gone(p: &QWebEnginePage, f: impl Fn(i64, i64) + 'static) { if living(p.0) { let (d, c, r) = pack_cb(move |a| f(a[0] as i64, a[1] as i64)); unsafe { p_render_gone(p.0, d, c, r) } } }
/// `view.lastContextMenuRequest()` jako słownik; None – brak.
pub(crate) fn menu_request(v: &QWebEngineView) -> Option<V> { if !living(v.0) { return None; } let p = unsafe { p_menu_request(v.0) }; if p.is_null() { None } else { V::parse(&take_str(p)) } }
/// Nazwy ekranów albo okien do udostępnienia.
pub(crate) fn media_rows(r: &QWebEngineDesktopMediaRequest, window: bool) -> Vec<String> { if r.is_null() { return vec![]; } V::parse(&take_str(unsafe { p_media_rows(r.0, window as i32) })).unwrap_or_default().l().strs() }
pub(crate) fn media_select(r: &QWebEngineDesktopMediaRequest, window: bool, row: i64) { if !r.is_null() { unsafe { p_media_select(r.0, window as i32, row as i32) } } }
pub(crate) fn downloads_dir() -> String { take_str(unsafe { p_downloads_dir() }) }
/// Osobna pętla zdarzeń na `ms` milisekund (testy).
#[doc(hidden)] pub fn wait(ms: i64) { unsafe { p_wait(ms as i32) } }
/// `QApplication.sendEvent` i `event.isAccepted()` (testy).
#[doc(hidden)] pub fn send_event(o: &QObject, e: P) -> bool { alive(o.0) && unsafe { p_send(o.0, e) != 0 } }
#[doc(hidden)] pub fn window_texts(w: &QWidget, buttons: bool) -> Vec<String> { if !alive(w.0) { return vec![]; } V::parse(&take_str(unsafe { p_texts(w.0, buttons as i32) })).unwrap_or_default().l().strs() }
#[doc(hidden)] pub fn press_button(w: &QWidget, text: &str) -> bool { alive(w.0) && unsafe { p_press(w.0, text.as_ptr(), text.len()) != 0 } }
/// Wszystkie ramki strony (`mainFrame()` i kolejne `children()`), główna pierwsza.
pub fn frames(p: &QWebEnginePage) -> Vec<QWebEngineFrame> { if living(p.0) { take_list(unsafe { p_frames(p.0) }).into_iter().map(QWebEngineFrame).collect() } else { vec![] } }
/// `page.download(url)`
pub fn download_url(p: &QWebEnginePage, u: &QUrl) { if living(p.0) && !u.0.is_null() { unsafe { p_download(p.0, u.0) } } }
/// `del obiekt` w C++: usuwa od razu (na koniec programu – strony przed profilami).
pub(crate) fn delete_object(o: &QObject) { if living(o.0) { unsafe { p_delete(o.0) } } }
/// `parent` będący programem (QApplication).
pub(crate) fn app() -> QObject { QObject(QCoreApplication::instance().0) }

/// `src % (a, b)`: kolejne `%s` i `%d` zastępowane tekstami, `%%` → `%`. Wstawiany tekst nie jest już przeglądany.
pub fn js_fmt(src: &str, args: &[&str]) -> String {
    let (mut o, mut r, mut a) = (String::with_capacity(src.len() + 64), src, args.iter());
    while let Some(i) = r.find('%') {
        o.push_str(&r[..i]); let t = &r[i + 1..];
        match t.as_bytes().first() { Some(b's' | b'd') => { o.push_str(a.next().copied().unwrap_or("")); r = &t[1..]; } Some(b'%') => { o.push('%'); r = &t[1..]; } _ => { o.push('%'); r = t; } }
    }
    o.push_str(r); o
}
/// `json.dumps(x)` (znaki spoza ASCII jako \uXXXX).
pub fn js_str(s: impl Into<V>) -> String { json_dumps_ascii(&s.into()) }

pub const APP_WORLD: i64 = QWebEngineScriptE::ScriptWorldId::ApplicationWorld;
pub const MAIN_WORLD: i64 = QWebEngineScriptE::ScriptWorldId::MainWorld;
/// `_safe_js(view, src)`: skrypt w świecie aplikacji (strona go nie widzi); zamknięta karta – nic się nie dzieje.
pub fn safe_js(view: &QWebEngineView, src: &str) { if living(view.0) { view.page().runJavaScript_s_i(src, APP_WORLD); } }
/// `_safe_js(view, src, cb)`
pub fn safe_js_cb(view: &QWebEngineView, src: &str, cb: impl Fn(V) + 'static) { if living(view.0) { view.page().runJavaScript_s_i_cb(src, APP_WORLD, move |r| cb(r.into())); } }
