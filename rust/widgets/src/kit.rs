//! Drobne wspólne klocki widgetów: etykiety, układy, zegar, okienka systemowe (cpp/dodatki.cpp).
use luna_core::{qt::*, *};
use luna_ui::*;
use std::cell::Cell;

/// Wywołanie zwrotne ze słabym uchwytem `Rc` (jak `bind!`, ale dla zwykłych struktur widgetów).
macro_rules! wk { ($me:ident, |$($a:pat_param),* $(,)?| $e:expr) => {{ let w_ = std::rc::Rc::downgrade(&$me); move |$($a),*| { if let Some($me) = w_.upgrade() { let _ = &$me; { $e }; } } }}; }
pub(crate) use wk;

unsafe extern "C" {
    fn w_get_text(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn w_open_files(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn w_save_file(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn w_pl_date(_: P, _: *const u8, _: usize) -> P; fn w_pl_datetime(_: P, _: *const u8, _: usize) -> P; fn w_from_msecs(_: i64) -> P;
    fn w_meta_image(_: P, _: i64) -> P; fn w_hsl(_: P, _: *mut f32); fn w_offline(); fn w_trigger(_: P); fn w_send(_: P, _: P); fn w_find(_: P, _: *const std::ffi::c_char, _: *mut P, _: i32) -> i32;
}
/// `QInputDialog.getText(parent, tytuł, etykieta, text=…)`; None – anulowano.
pub(crate) fn get_text(parent: &QWidget, title: &str, label: &str, text: &str) -> Option<String> {
    let p = unsafe { w_get_text(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), text.as_ptr(), text.len()) }; if p.is_null() { None } else { Some(take_str(p)) }
}
pub(crate) fn open_files(parent: &QWidget, title: &str, dir: &str, filter: &str) -> Vec<String> { split0(take_str(unsafe { w_open_files(parent.0, title.as_ptr(), title.len(), dir.as_ptr(), dir.len(), filter.as_ptr(), filter.len()) })) }
pub(crate) fn save_file(parent: &QWidget, title: &str, path: &str, filter: &str) -> String { take_str(unsafe { w_save_file(parent.0, title.as_ptr(), title.len(), path.as_ptr(), path.len(), filter.as_ptr(), filter.len()) }) }
/// `QLocale(Polish).toString(dt.date(), fmt)`
pub(crate) fn pl_date(d: &QDateTime, f: &str) -> String { take_str(unsafe { w_pl_date(d.0, f.as_ptr(), f.len()) }) }
/// `QLocale(Polish).toString(dt, fmt)`
pub(crate) fn pl_datetime(d: &QDateTime, f: &str) -> String { take_str(unsafe { w_pl_datetime(d.0, f.as_ptr(), f.len()) }) }
/// Obraz z opisu utworu (okładka); None – brak.
pub(crate) fn meta_image(m: &QMediaMetaData, key: i64) -> Option<QImage> { let p = unsafe { w_meta_image(m.0, key) }; if p.is_null() { None } else { Some(QImage(p)) } }
/// `QColor.getHslF()` (bez przezroczystości)
pub(crate) fn hsl(c: &QColor) -> [f64; 3] { let mut o = [0f32; 4]; unsafe { w_hsl(c.0, o.as_mut_ptr()) }; [o[0] as f64, o[1] as f64, o[2] as f64] }
/// Odcina program od internetu (do testów na sztucznych danych).
#[doc(hidden)] pub fn test_offline() { unsafe { w_offline() } }
/// Wysyła zdarzenie i zwalnia je (testy).
#[doc(hidden)] pub fn test_send(o: &QObject, e: QEvent) { if alive(o.0) { unsafe { w_send(o.0, e.0) } } }
/// Wybiera pozycję menu (testy).
#[doc(hidden)] pub fn test_trigger(a: &QAction) { unsafe { w_trigger(a.0) } }
/// Wszystkie obiekty potomne danej klasy Qt (testy).
#[doc(hidden)] pub fn test_find(p: &QObject, class: &std::ffi::CStr) -> Vec<QObject> { let mut v = vec![std::ptr::null_mut(); 4096]; let n = unsafe { w_find(p.0, class.as_ptr(), v.as_mut_ptr(), 4096) }; v.truncate(n.max(0) as usize); v.into_iter().map(QObject).collect() }

thread_local! { static FAKE: Cell<Option<f64>> = const { Cell::new(None) }; }
/// Zamraża zegar widgetów (testy obrazów); None – prawdziwy czas.
#[doc(hidden)] pub fn test_freeze(t: Option<f64>) { FAKE.with(|f| f.set(t)) }
/// `time.time()`
pub(crate) fn now() -> f64 { FAKE.with(|f| f.get()).unwrap_or_else(luna_base::now) }
/// `QDateTime.currentDateTime()`
pub(crate) fn current() -> QDateTime { match FAKE.with(|f| f.get()) { Some(t) => QDateTime(unsafe { w_from_msecs((t * 1000.0) as i64) }), None => QDateTime::currentDateTime() } }

/// `w.setAlignment(a)` i zwraca etykietę (`lbl(…, align=a)`).
pub(crate) fn al(w: QLabel, a: i64) -> QLabel { w.setAlignment(a); w }
pub(crate) fn hbox(spacing: i64) -> QHBoxLayout { let h = QHBoxLayout::new(); h.setSpacing(spacing); h }
pub(crate) fn vbox(spacing: i64) -> QVBoxLayout { let v = QVBoxLayout::new(); v.setSpacing(spacing); v }
/// Przezroczyste `QWidget()`.
pub(crate) fn clear_widget() -> QWidget { let w = QWidget::new(); w.setObjectName(b"clear"); w }
pub(crate) fn sep() -> QFrame { let s = QFrame::new(); s.setObjectName(b"sep"); s }
pub(crate) fn glass_in(placeholder: &str) -> QLineEdit { let e = QLineEdit::new(); e.setObjectName(b"glassin"); e.setPlaceholderText(placeholder); e }
/// Kwadratowy przycisk z ikoną.
pub(crate) fn tool(kind: &str, icon: i64, size: i64, tip: &str) -> QToolButton { let b = QToolButton::new(); gicon(&b, kind, icon); b.setFixedSize_i_i(size, size); if !tip.is_empty() { b.setToolTip(tip); } b }
pub(crate) fn push(text: &str) -> QPushButton { QPushButton::new_s(text) }
pub(crate) fn timer(parent: &QObject, single: bool) -> QTimer { let t = QTimer::new_Object(parent); if single { t.setSingleShot(true); } t }
/// Usuwa wszystkie widżety z układu.
pub(crate) fn empty(l: &QBoxLayout) { while l.count() > 0 { let it = l.takeAt(0); let w = it.widget(); if !w.is_null() { w.deleteLater(); } it.delete(); } }
/// Obraz przeskalowany do kwadratu: `cover` – wypełnia cały, inaczej mieści się w środku.
pub(crate) fn fit(pm: &QPixmap, s: i64, cover: bool) -> QPixmap { pm.scaled_i_i_AspectRatioMode_TransformationMode(s, s, if cover { Qt::AspectRatioMode::KeepAspectRatioByExpanding } else { Qt::AspectRatioMode::KeepAspectRatio }, Qt::TransformationMode::SmoothTransformation) }
pub(crate) fn selectable(l: &QLabel) { l.setTextInteractionFlags(Qt::TextInteractionFlag::TextSelectableByMouse); }
/// Hasło skopiowane przez Lunę – widget Schowek go nie zapamiętuje.
pub fn copy_secret(text: &str) { luna_base::txt::SECRET_CLIP().l().set(0, text); QGuiApplication::clipboard().setText(text); }
/// Zmiana schowka: jeden nasłuch na program, z którego widgety mogą się wypisać.
pub(crate) fn clipboard_changed() -> std::rc::Rc<Signal> {
    thread_local! { static S: std::cell::OnceCell<std::rc::Rc<Signal>> = const { std::cell::OnceCell::new() }; }
    S.with(|s| s.get_or_init(|| { let s = std::rc::Rc::new(Signal::new()); let t = s.clone(); QGuiApplication::clipboard().on_dataChanged(move || t.emit(())); s }).clone())
}
/// Treść widgetu, która zna swój typ (`Widget::as_any`).
macro_rules! any { () => { fn as_any(&self) -> &dyn std::any::Any { self } }; }
pub(crate) use any;
/// `x.get(k, default)` – tylko gdy klucza nie ma.
pub(crate) fn get_or(d: &Dict, k: &str, x: impl Into<V>) -> V { if d.has(k) { d.get(k) } else { x.into() } }
/// Działający widget typu `T` w ramce (w Pythonie po prostu `self` w wywołaniu zwrotnym).
pub(crate) fn with<T: 'static>(f: &W<WidgetFrame>, g: impl FnOnce(&T)) { if let Some(i) = f.up().and_then(|f| f.widget()) && let Some(m) = i.as_any().downcast_ref::<T>() { g(m) } }
