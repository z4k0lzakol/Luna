//! Qt 6 (z Qt WebEngine) dla Luny w Rust: cienka warstwa nad prawdziwymi klasami Qt.
//! Większość (gen.rs, cpp/gen_*.cpp) tworzy gen.py; tutaj są typy wspólne i rzeczy napisane ręcznie.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, unused_imports, unused_variables, dead_code, clippy::all)]
use std::ffi::c_void;
use std::panic::{catch_unwind, AssertUnwindSafe};
pub use serde_json::{json, Value as Json};
pub type P = *mut c_void;
pub type Cb = Option<unsafe extern "C" fn(P, *const u64, usize)>;
pub type Cr = Option<unsafe extern "C" fn(P, *const u64, usize) -> u64>;
pub type Dr = Option<unsafe extern "C" fn(P)>;
mod gen_ { include!("gen.rs"); }
pub use gen_::*;

/// Coś, co można podać tam, gdzie Qt oczekuje wskaźnika na `T` (obiekt albo `None`).
pub trait Ptr<T> { fn p(&self) -> P; }
pub struct Nil;
impl<T> Ptr<T> for Nil { fn p(&self) -> P { std::ptr::null_mut() } }
/// Coś, po czym można malować (QPixmap, QImage, okno, drukarka).
pub trait PaintDevice { fn device(&self) -> P; }
impl PaintDevice for QPixmap { fn device(&self) -> P { self.0 } }
impl PaintDevice for QImage { fn device(&self) -> P { self.0 } }
impl PaintDevice for QPrinter { fn device(&self) -> P { self.0 } }
impl PaintDevice for QWidget { fn device(&self) -> P { unsafe { q_widget_device(self.0) } } }

unsafe extern "C" {
    fn q_alive(_: P) -> i32; fn q_serial(_: P) -> u64; fn q_str_utf8(_: P) -> P; fn q_str_free(_: P);
    fn q_bytes(_: P, _: *mut usize) -> *const u8; fn q_bytes_free(_: P);
    fn q_list(_: P, _: *mut usize) -> *const P; fn q_list_free(_: P);
    fn q_widget_device(_: P) -> P; fn q_inherits(_: P, _: *const i8) -> i32; fn q_app(_: i32, _: *mut *mut i8) -> P; fn q_attr_early(_: i32);
    fn q_post(_: P, _: Cb, _: Dr); fn q_shortcut(_: *const u8, _: usize, _: P) -> P; fn q_poly(_: P, _: *const f64, _: usize, _: i32);
    fn q_image_data(_: *const u8, _: i32, _: i32, _: i32, _: i32) -> P; fn q_find(_: P, _: *const u8, _: usize, _: i64, _: P, _: Cb, _: Dr);
    fn q_presenter(_: P, _: P, _: Cb, _: Dr); fn q_pixmap_png(_: P) -> P; fn q_datetime_zone(_: P, _: *const u8, _: usize) -> P; fn q_datetime_to_zone(_: P, _: *const u8, _: usize) -> P;
    fn q_set_data_ptr(_: P, _: i32, _: P, _: i32); fn q_index_icon(_: P, _: i32) -> P; fn q_event_accept(_: P, _: i32);
    fn q_msg_handler(_: extern "C" fn(i32, *const i8));
}
/// Czy obiekt Qt jeszcze istnieje. Wywołania na usuniętym obiekcie nic nie robią (jak „wrapped object deleted” w Pythonie, ale bez błędu).
/// Numer żywego obiektu (0 – nie żyje); odróżnia nowy obiekt, który dostał adres usuniętego.
pub fn serial(p: P) -> u64 { if p.is_null() { 0 } else { unsafe { q_serial(p) } } }
pub fn alive(p: P) -> bool { !p.is_null() && unsafe { q_alive(p) != 0 } }
pub fn peek_bytes(p: P) -> Vec<u8> { if p.is_null() { return vec![]; } let mut n = 0; unsafe { let d = q_bytes(p, &mut n); if n == 0 { vec![] } else { std::slice::from_raw_parts(d, n).to_vec() } } }
pub fn take_bytes(p: P) -> Vec<u8> { let v = peek_bytes(p); if !p.is_null() { unsafe { q_bytes_free(p) } } v }
pub fn peek_str(p: P) -> String { if p.is_null() { return String::new(); } String::from_utf8_lossy(&take_bytes(unsafe { q_str_utf8(p) })).into_owned() }
pub fn take_str(p: P) -> String { let s = peek_str(p); if !p.is_null() { unsafe { q_str_free(p) } } s }
pub fn split0(s: String) -> Vec<String> { if s.is_empty() { vec![] } else { s.split('\0').map(str::to_owned).collect() } }
pub fn take_list(p: P) -> Vec<P> { if p.is_null() { return vec![]; } let mut n = 0; unsafe { let d = q_list(p, &mut n); let v = if n == 0 { vec![] } else { std::slice::from_raw_parts(d, n).to_vec() }; q_list_free(p); v } }
pub fn parse_json(s: &str) -> Json { serde_json::from_str(s).unwrap_or(Json::Null) }

type F0 = Box<dyn Fn(&[u64])>;
type F1 = Box<dyn Fn(&[u64]) -> u64>;
unsafe extern "C" fn cb(d: P, a: *const u64, n: usize) { let f = unsafe { &*(d as *const F0) }; let s = if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(a, n) } }; let _ = catch_unwind(AssertUnwindSafe(|| f(s))); }
unsafe extern "C" fn cr(d: P, a: *const u64, n: usize) -> u64 { let f = unsafe { &*(d as *const F1) }; let s = if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(a, n) } }; catch_unwind(AssertUnwindSafe(|| f(s))).unwrap_or(0) }
unsafe extern "C" fn dr0(d: P) { drop(unsafe { Box::from_raw(d as *mut F0) }); }
unsafe extern "C" fn dr1(d: P) { drop(unsafe { Box::from_raw(d as *mut F1) }); }
pub fn pack_cb(f: impl Fn(&[u64]) + 'static) -> (P, Cb, Dr) { (Box::into_raw(Box::new(Box::new(f) as F0)) as P, Some(cb), Some(dr0)) }
pub fn pack_cr(f: impl Fn(&[u64]) -> u64 + 'static) -> (P, Cr, Dr) { (Box::into_raw(Box::new(Box::new(f) as F1)) as P, Some(cr), Some(dr1)) }

/// Tworzy program Qt. Argumenty żyją do końca procesu.
pub fn app_new(args: &[String]) -> QApplication {
    let mut v: Vec<*mut i8> = args.iter().map(|a| std::ffi::CString::new(a.replace('\0', "")).unwrap().into_raw() as *mut i8).collect();
    v.push(std::ptr::null_mut()); let n = v.len() as i32 - 1;
    QApplication(unsafe { q_app(n, Box::leak(v.into_boxed_slice()).as_mut_ptr()) })
}
pub fn attribute_early(a: i64) { unsafe { q_attr_early(a as i32) } }
/// Wykonaj w wątku okna – można wołać z każdego wątku.
pub fn post(f: impl FnOnce() + Send + 'static) { let c = std::cell::Cell::new(Some(f)); let (d, f, r) = pack_cb(move |_| if let Some(f) = c.take() { f() }); unsafe { q_post(d, f, r) } }
pub fn single_shot(ms: i64, f: impl Fn() + 'static) { QTimer::singleShot(ms, f) }
pub fn shortcut(keys: &str, parent: impl Ptr<QWidget>, f: impl Fn() + 'static) -> QShortcut { let s = QShortcut(unsafe { q_shortcut(keys.as_ptr(), keys.len(), parent.p()) }); s.on_activated(f); s }
pub fn message_handler(f: extern "C" fn(i32, *const i8)) { unsafe { q_msg_handler(f) } }
impl QObject { pub fn inherits(&self, c: &str) -> bool { let c = std::ffi::CString::new(c).unwrap(); alive(self.0) && unsafe { q_inherits(self.0, c.as_ptr() as *const i8) != 0 } } }
impl QEvent { pub fn set_accepted(&self, a: bool) { unsafe { q_event_accept(self.0, a as i32) } } }
impl QPainter {
    pub fn polyline(&self, p: &[(f64, f64)]) { let v: Vec<f64> = p.iter().flat_map(|a| [a.0, a.1]).collect(); unsafe { q_poly(self.0, v.as_ptr(), p.len(), 0) } }
    pub fn polygon(&self, p: &[(f64, f64)]) { let v: Vec<f64> = p.iter().flat_map(|a| [a.0, a.1]).collect(); unsafe { q_poly(self.0, v.as_ptr(), p.len(), 1) } }
}
impl QImage { pub fn from_data(d: &[u8], w: i32, h: i32, stride: i32, fmt: i64) -> QImage { assert!(d.len() >= (stride * h) as usize); QImage(unsafe { q_image_data(d.as_ptr(), w, h, stride, fmt as i32) }) } }
impl QPixmap { pub fn png(&self) -> Vec<u8> { take_bytes(unsafe { q_pixmap_png(self.0) }) } }
impl QWebEnginePage {
    pub fn find(&self, t: &str, flags: i64, f: impl Fn(i64, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a| f(a[0] as i64, a[1] as i64)); unsafe { q_find(self.0, t.as_ptr(), t.len(), flags, d, c, r) } }
    pub fn find_clear(&self) { if alive(self.0) { unsafe { q_find(self.0, "".as_ptr(), 0, 0, std::ptr::null_mut(), None, None) } } }
}
impl QWebEngineProfile { pub fn set_presenter(&self, f: impl Fn(QWebEngineNotification) + 'static) { let (d, c, r) = pack_cb(move |a| f(QWebEngineNotification(a[0] as P))); unsafe { q_presenter(self.0, d, c, r) } } }
impl QDateTime {
    pub fn with_zone(&self, z: &str) -> QDateTime { QDateTime(unsafe { q_datetime_zone(self.0, z.as_ptr(), z.len()) }) }
    pub fn to_zone(&self, z: &str) -> QDateTime { QDateTime(unsafe { q_datetime_to_zone(self.0, z.as_ptr(), z.len()) }) }
}
impl QListWidgetItem { pub fn set_icon_role(&self, role: i64, i: &QIcon) { unsafe { q_set_data_ptr(self.0, role as i32, i.0, 0) } } }
impl QModelIndex { pub fn icon(&self, role: i64) -> QIcon { QIcon(unsafe { q_index_icon(self.0, role as i32) }) } }
impl PaintDevice for QObject { fn device(&self) -> P { if self.inherits("QWidget") { unsafe { q_widget_device(self.0) } } else { std::ptr::null_mut() } } }
