//! Kawałki Qt, których nie ma w rust/qt (cpp/dodatki.cpp).
use luna_base::json_loads;
use luna_core::qt::*;

/// Okno od początku rysowane przez Direct3D (tylko Windows).
pub(crate) fn direct3d(w: &QWidget) { unsafe { l_direct3d(w.0) } }
unsafe extern "C" {
    fn l_delete(_: P); fn l_direct3d(_: P);
    fn l_get_item(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> i32; fn l_get_text(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize, _: i32) -> P;
    fn l_file(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize, _: i32) -> P; fn l_pictures() -> P; fn l_dpr(_: P) -> f64; fn l_close_button(_: P, _: i32) -> P; fn l_round_submenus(_: P); fn l_drop_submenus(_: P); fn l_enter(_: P);
    fn l_get_item_text(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P; fn l_extensions(_: P) -> P; fn l_extension(_: P, _: *const u8, _: usize, _: i32); fn l_extension_add(_: P, _: *const u8, _: usize, _: i32);
}
fn opt(p: P) -> Option<String> { if p.is_null() { None } else { Some(take_str(p)) } }
/// `QInputDialog.getItem` (bez wpisywania): numer wybranej pozycji.
pub fn get_item(parent: &QWidget, title: &str, label: &str, items: &[String]) -> Option<usize> {
    let v = items.iter().map(|x| x.replace('\0', "")).collect::<Vec<_>>().join("\0"); usize::try_from(unsafe { l_get_item(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), v.as_ptr(), v.len()) }).ok()
}
/// `QInputDialog.getItem` z możliwością wpisania własnego tekstu.
pub fn get_item_text(parent: &QWidget, title: &str, label: &str, items: &[String]) -> Option<String> { let v = items.join("\0"); opt(unsafe { l_get_item_text(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), v.as_ptr(), v.len()) }) }
/// `QInputDialog.getText` / `getMultiLineText`; None – anulowano.
pub fn get_text(parent: &QWidget, title: &str, label: &str, text: &str, multi: bool) -> Option<String> { opt(unsafe { l_get_text(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), text.as_ptr(), text.len(), multi as i32) }) }
/// `QFileDialog.getSaveFileName` / `getOpenFileName`; pusty – anulowano.
pub fn file_name(parent: &QWidget, title: &str, start: &str, filter: &str, save: bool) -> String { take_str(unsafe { l_file(parent.0, title.as_ptr(), title.len(), start.as_ptr(), start.len(), filter.as_ptr(), filter.len(), save as i32) }) }
/// Systemowy folder „Obrazy”.
pub fn pictures_dir() -> String { take_str(unsafe { l_pictures() }) }
pub fn dpr(w: &QWidget) -> f64 { if alive(w.0) { unsafe { l_dpr(w.0) } } else { 1.0 } }
/// Krzyżyk karty na pasku (w opakowaniu z marginesem).
pub fn close_button(bar: &QTabBar, i: i64) -> QToolButton { QToolButton(unsafe { l_close_button(bar.0, i as i32) }) }
pub fn round_submenus(m: &QMenu) { unsafe { l_round_submenus(m.0) } }
/// `QMenu.clear()` nie usuwa podmenu, więc przy budowie od nowa usuwamy je sami (w Pythonie zostawały do zamknięcia okna).
pub fn drop_submenus(m: &QMenu) { unsafe { l_drop_submenus(m.0) } }
pub fn press_enter(v: &QWidget) { if alive(v.0) { unsafe { l_enter(v.0) } } }
/// Rozszerzenia profilu: (id, nazwa, włączone, wbudowane w silnik); None – silnik nie ma menedżera rozszerzeń.
pub fn extensions(p: &QWebEngineProfile) -> Option<Vec<(String, String, bool, bool)>> {
    let l = json_loads(&opt(unsafe { l_extensions(p.0) })?).unwrap_or_default().l(); Some(l.iter().map(|e| (e.get("id").s(), e.get("name").s(), e.get("on").truthy(), e.get("builtin").truthy())).collect())
}
pub fn extension_enable(p: &QWebEngineProfile, id: &str, on: bool) { unsafe { l_extension(p.0, id.as_ptr(), id.len(), on as i32) } }
pub fn extension_remove(p: &QWebEngineProfile, id: &str) { unsafe { l_extension(p.0, id.as_ptr(), id.len(), 2) } }
pub fn extension_add(p: &QWebEngineProfile, path: &str, folder: bool) { unsafe { l_extension_add(p.0, path.as_ptr(), path.len(), folder as i32) } }

/// Pomoc dla testów (examples/).
#[doc(hidden)] pub mod testy {
    use super::*;
    unsafe extern "C" { fn l_setup(_: i32); fn l_menu(_: P) -> P; fn l_popup() -> P; fn l_modal() -> P; fn l_children(_: P) -> i32; fn l_widgets() -> i32; fn l_flush(); fn l_steady(_: P); fn l_tree(_: P) -> P; fn l_title(_: P) -> P; fn l_loading(_: P) -> i32; fn l_emit(_: P, _: *const std::ffi::c_char, _: i32, _: i32); fn l_shortcuts(_: P) -> P; fn l_shortcut(_: P, _: *const u8, _: usize) -> i32; fn l_press(_: P, _: *const u8, _: usize) -> i32; fn l_choose(_: P, _: *const u8, _: usize) -> i32; fn l_select(_: P, _: *const u8, _: usize) -> i32; fn l_type(_: P, _: *const u8, _: usize) -> i32; fn l_context(_: P, _: i32, _: i32); fn l_mouse(_: P, _: i32, _: f64, _: f64, _: i32, _: i32); fn l_key(_: P, _: i32, _: i32, _: *const u8, _: usize); }
    pub fn setup(port: i32) { unsafe { l_setup(port) } }
    pub fn menu(m: &QMenu) -> String { take_str(unsafe { l_menu(m.0) }) }
    pub fn no_hand(w: &QWidget) -> String { unsafe extern "C" { fn l_no_hand(_: P) -> P; } take_str(unsafe { l_no_hand(w.0) }) }
    pub fn popup() -> QWidget { QWidget(unsafe { l_popup() }) }
    pub fn modal() -> QWidget { QWidget(unsafe { l_modal() }) }
    pub fn children(o: &QObject) -> i32 { unsafe { l_children(o.0) } }
    pub fn widgets() -> i32 { unsafe { l_widgets() } }
    pub fn flush() { unsafe { l_flush() } }
    pub fn steady(w: &QWidget) { unsafe { l_steady(w.0) } }
    pub fn title(w: &QWidget) -> String { take_str(unsafe { l_title(w.0) }) }
    pub fn loading(p: &QWebEnginePage) -> bool { unsafe { l_loading(p.0) != 0 } }
    pub fn emit(o: &QObject, name: &std::ffi::CStr, at: Option<(i64, i64)>) { let (x, y) = at.unwrap_or((i32::MIN as i64, 0)); unsafe { l_emit(o.0, name.as_ptr(), x as i32, y as i32) } }
    pub fn tree(w: &QWidget) -> String { take_str(unsafe { l_tree(w.0) }) }
    pub fn shortcuts(w: &QWidget) -> String { take_str(unsafe { l_shortcuts(w.0) }) }
    pub fn shortcut(w: &QWidget, k: &str) -> bool { unsafe { l_shortcut(w.0, k.as_ptr(), k.len()) != 0 } }
    pub fn press(w: &QWidget, k: &str) -> bool { unsafe { l_press(w.0, k.as_ptr(), k.len()) != 0 } }
    pub fn select(w: &QWidget, k: &str) -> bool { unsafe { l_select(w.0, k.as_ptr(), k.len()) != 0 } }
    pub fn choose(m: &QWidget, k: &str) -> bool { unsafe { l_choose(m.0, k.as_ptr(), k.len()) != 0 } }
    pub fn type_text(w: &QWidget, k: &str) -> bool { unsafe { l_type(w.0, k.as_ptr(), k.len()) != 0 } }
    pub fn context(w: &QWidget, x: i64, y: i64) { unsafe { l_context(w.0, x as i32, y as i32) } }
    pub fn mouse(w: &QWidget, t: i64, x: f64, y: f64, b: i64, m: i64) { unsafe { l_mouse(w.0, t as i32, x, y, b as i32, m as i32) } }
    pub fn key(w: &QWidget, key: i64, mods: i64, t: &str) { if alive(w.0) { unsafe { l_key(w.0, key as i32, mods as i32, t.as_ptr(), t.len()) } } }
}

/// `sip.delete(obiekt)`
pub fn delete_object(o: &QObject) { if alive(o.0) { unsafe { l_delete(o.0) } } }
