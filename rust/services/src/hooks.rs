//! Połączenia „w górę”: okna przeglądarki, okno ustawień i dane z innych pakietów.
use luna_base::{LunaWindow, Store};
use luna_core::{qt::*, *};
use luna_ui::NoticeBar;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

/// Okno przeglądarki; część metod (`widget`, `is_private`, `open_url_new_tab`…) jest w `luna_base::LunaWindow`.
pub trait ServiceBrowser: LunaWindow {
    /// `notice`: pasek powiadomień okna.
    fn notice(&self) -> NoticeBar;
    /// `session_data()["tabs"]`: karty okna, słowniki z polami `url` i `title`.
    fn session_tabs(&self) -> List;
    /// Przestrzenie wszystkich kart okna (`t.ws for t in all_tabs()`).
    fn used_workspaces(&self) -> Vec<String>;
    /// `cycle_tab(krok)`: 1 – następna karta, -1 – poprzednia.
    fn cycle_tab(&self, step: i64);
    /// `_safe_js(cur().web, skrypt)`: skrypt w `ApplicationWorld` (świat nr 1) strony bieżącej karty; bez strony – nic.
    fn run_js(&self, js: &str);
    /// `on_new_release(wersja, adres, {nazwa pliku: adres pobrania})`
    fn on_new_release(&self, ver: &str, url: &str, assets: &Dict);
    /// `apply_update()`: `updater().pull()` i ponowne uruchomienie.
    fn apply_update(&self);
}
/// Okno ustawień (`dlg` w funkcjach stron). Trzymaj w nim słaby uchwyt, żeby strona nie podtrzymywała okna.
pub trait SettingsHost {
    fn widget(&self) -> QWidget;
    fn store(&self) -> Store;
    /// `dlg.browser`; None – okno już zamknięte.
    fn browser(&self) -> Option<Rc<dyn ServiceBrowser>>;
    /// `dlg.accept()`
    fn accept(&self);
}
/// Okno ustawień podawane stronom.
pub type Dlg = Rc<dyn SettingsHost>;

type Hook<F> = RefCell<Option<Rc<F>>>;
/// Puste pole = ta część nic nie robi (dane: puste, niesynchronizowane zmiany są pomijane).
#[derive(Default)]
pub struct Hooks {
    /// `browser_windows()`: wszystkie okna Luny, główne pierwsze.
    #[allow(clippy::type_complexity)]
    pub windows: Hook<dyn Fn() -> Vec<Rc<dyn ServiceBrowser>>>,
    /// `Highlights.data()` i podmiana z zapisem (`Highlights._data = d; Highlights.save()`).
    pub highlights: Hook<dyn Fn() -> Dict>,
    pub set_highlights: Hook<dyn Fn(Dict)>,
    /// `ReadLater.get().items` i podmiana z zapisem (`rl.items = l; rl.save()`).
    pub readlater: Hook<dyn Fn() -> List>,
    pub set_readlater: Hook<dyn Fn(List)>,
    /// `qr_pixmap(tekst, px)` z pakietu widgets; None – tekst za długi.
    pub qr_pixmap: Hook<dyn Fn(&str, i64) -> Option<QPixmap>>,
    /// Tylko testy: podmiana ustawień połączenia (port, 127.0.0.1) i folderu odebranych plików.
    #[doc(hidden)] pub test_link: Hook<dyn Fn(&mut luna_secure::link::Options)>,
    #[doc(hidden)] pub test_files_dir: Hook<dyn Fn() -> PathBuf>,
}
thread_local! { static HOOKS: Hooks = Hooks::default(); }
pub fn services_hooks<R>(f: impl FnOnce(&Hooks) -> R) -> R { HOOKS.with(f) }
pub(crate) fn windows() -> Vec<Rc<dyn ServiceBrowser>> { services_hooks(|h| h.windows.borrow().clone()).map(|f| f()).unwrap_or_default().into_iter().filter(|w| alive(w.widget().0)).collect() }
/// Okno, w którym pokazać komunikat: aktywne, a gdy Luna jest w tle albo aktywne jest okno dialogowe – główne, nie prywatne.
pub(crate) fn front_window() -> Option<Rc<dyn ServiceBrowser>> {
    let a = QApplication::activeWindow(); let ws = windows();
    ws.iter().find(|w| !a.is_null() && w.widget() == a).or_else(|| ws.iter().find(|w| !w.is_private())).or(ws.first()).cloned()
}

unsafe extern "C" {
    fn s_get_text(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i32) -> P; fn s_get_item(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn s_open_files(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> P; fn s_downloads() -> P;
}
/// `QInputDialog.getText`; None – anulowano.
pub(crate) fn get_text(parent: &QWidget, title: &str, label: &str, password: bool) -> Option<String> {
    let p = unsafe { s_get_text(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), password as i32) }; if p.is_null() { None } else { Some(take_str(p)) }
}
/// `QInputDialog.getItem` (bez wpisywania): numer wybranej pozycji.
pub(crate) fn get_item(parent: &QWidget, title: &str, label: &str, items: &[String]) -> Option<usize> {
    let v = items.iter().map(|x| x.replace('\0', "")).collect::<Vec<_>>().join("\0"); usize::try_from(unsafe { s_get_item(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), v.as_ptr(), v.len()) }).ok()
}
/// `QFileDialog.getOpenFileNames(parent, tytuł, folder)[0]`
pub(crate) fn open_files(parent: &QWidget, title: &str, dir: &str) -> Vec<String> { split0(take_str(unsafe { s_open_files(parent.0, title.as_ptr(), title.len(), dir.as_ptr(), dir.len()) })) }
/// Folder „Pobrane” systemu (także z wątku sieci); pusty, gdy system go nie podaje.
pub(crate) fn downloads_dir() -> String { take_str(unsafe { s_downloads() }) }
/// `datetime.fromtimestamp(ts).strftime("%d.%m %H:%M")`; `none` dla zera i braku.
pub(crate) fn stamp(ts: &V, none: &str) -> String {
    let t = ts.f(); if t == 0.0 { return none.into(); }
    let p = luna_base::local_parts(std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(t.clamp(0.0, 1e11))); format!("{:02}.{:02} {:02}:{:02}", p[2], p[1], p[3], p[4])
}
/// Uwolnienie układu z widgetów (`takeAt` + `deleteLater`).
pub(crate) fn clear_layout(l: &QVBoxLayout) { while l.count() > 0 { let it = l.takeAt(0); let w = it.widget(); if !w.is_null() { w.deleteLater(); } it.delete(); } }

/// Pomoc dla testów (examples/): okienka i przyciski jak po kliknięciu użytkownika.
#[doc(hidden)] pub mod testy {
    use luna_core::qt::*;
    unsafe extern "C" {
        fn s_okno() -> P; fn s_odpowiedz(_: *const u8, _: usize, _: i32); fn s_kliknij(_: P, _: *const u8, _: usize, _: i32) -> i32; fn s_teksty(_: P) -> P; fn s_przelacznik(_: P, _: i32) -> P; fn s_pole(_: P, _: i32) -> P;
        fn s_akcja_opis(_: P, _: unsafe extern "C" fn(P, *const std::ffi::c_char, i32, i32), _: P); fn s_podmenu(_: P, _: i32) -> P; fn s_uruchom(_: P, _: i32); fn s_kursor(); fn s_siec(); fn s_wpisz(_: P, _: *const u8, _: usize);
    }
    pub fn dialog() -> Option<String> { let p = unsafe { s_okno() }; if p.is_null() { None } else { Some(take_str(p)) } }
    pub fn answer(t: &str, ok: bool) { unsafe { s_odpowiedz(t.as_ptr(), t.len(), ok as i32) } }
    pub fn click(w: &QWidget, text: &str, nth: i32) -> bool { alive(w.0) && unsafe { s_kliknij(w.0, text.as_ptr(), text.len(), nth) != 0 } }
    pub fn labels(w: &QWidget) -> Vec<String> { if alive(w.0) { split0(take_str(unsafe { s_teksty(w.0) })) } else { vec![] } }
    pub fn check_box(w: &QWidget, nth: i32) -> QCheckBox { QCheckBox(unsafe { s_przelacznik(w.0, nth) }) }
    pub fn line_edit(w: &QWidget, nth: i32) -> QLineEdit { QLineEdit(unsafe { s_pole(w.0, nth) }) }
    /// Pozycje menu: (tekst, włączona, ma podmenu).
    pub fn menu(m: &QMenu) -> Vec<(String, bool, bool)> {
        unsafe extern "C" fn f(d: P, t: *const std::ffi::c_char, e: i32, s: i32) { unsafe { (*(d as *mut Vec<(String, bool, bool)>)).push((std::ffi::CStr::from_ptr(t).to_string_lossy().into_owned(), e != 0, s != 0)); } }
        let mut v = vec![]; unsafe { s_akcja_opis(m.0, f, &mut v as *mut _ as P) } v
    }
    pub fn submenu(m: &QMenu, nth: i32) -> QMenu { QMenu(unsafe { s_podmenu(m.0, nth) }) }
    /// Wpisany tekst i koniec edycji pola.
    pub fn type_in(e: &QLineEdit, t: &str) { if alive(e.0) { unsafe { s_wpisz(e.0, t.as_ptr(), t.len()) } } }
    pub fn trigger(m: &QMenu, nth: i32) { unsafe { s_uruchom(m.0, nth) } }
    /// Kursor bez migania i sieć tylko do 127.0.0.1.
    pub fn setup() { unsafe { s_kursor(); s_siec(); } }
}
