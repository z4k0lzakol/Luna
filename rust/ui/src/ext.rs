//! Drobne dodatki do Qt (cpp/dodatki.cpp) i wspólne pomocnicze: `Pt` (malarz sam się zamyka), `attr` (pole przy obiekcie Qt).
use luna_core::{qt::*, *};
use std::{any::Any, cell::RefCell, collections::HashMap, rc::Rc};

unsafe extern "C" {
    fn u_vbar(_: P) -> P; fn u_hbar(_: P) -> P; fn u_dpr(_: P) -> f64; fn u_system_move(_: P) -> i32;
    fn u_split_set(_: P, _: *const i32, _: usize); fn u_split_get(_: P, _: *mut i32, _: usize) -> usize;
    fn u_icon_paint(_: P, _: P, _: i32, _: i32, _: i32, _: i32); fn u_grad_brush(_: P) -> P; fn u_chromium() -> P; fn u_rich(_: *const u8, _: usize) -> i32;
    fn u_opt_rect(_: P) -> P; fn u_opt_font(_: P) -> P; fn u_opt_state(_: P) -> i64; fn u_index_bold(_: P) -> i32; fn u_index_fg(_: P) -> P;
    fn u_subclass(_: P, _: *const std::ffi::c_char); fn u_cursor(_: i32) -> P; fn u_has_child(_: P, _: *const std::ffi::c_char) -> i32;
}
/// Paski przewijania (`verticalScrollBar()`, `horizontalScrollBar()`).
pub trait ScrollExt { fn vbar(&self) -> QAbstractSlider; fn hbar(&self) -> QAbstractSlider; }
impl ScrollExt for QAbstractScrollArea {
    fn vbar(&self) -> QAbstractSlider { if alive(self.0) { QAbstractSlider(unsafe { u_vbar(self.0) }) } else { QAbstractSlider::null() } }
    fn hbar(&self) -> QAbstractSlider { if alive(self.0) { QAbstractSlider(unsafe { u_hbar(self.0) }) } else { QAbstractSlider::null() } }
}
/// Rozmiary stron podziału (`QSplitter.sizes()` / `setSizes()`).
pub trait SplitExt { fn sizes(&self) -> Vec<i64>; fn set_sizes(&self, v: &[i64]); }
impl SplitExt for QSplitter {
    fn sizes(&self) -> Vec<i64> { if !alive(self.0) { return vec![]; } let mut v = vec![0i32; self.count().max(0) as usize]; let n = unsafe { u_split_get(self.0, v.as_mut_ptr(), v.len()) }; v.truncate(n); v.into_iter().map(i64::from).collect() }
    fn set_sizes(&self, v: &[i64]) { if alive(self.0) { let v: Vec<i32> = v.iter().map(|x| *x as i32).collect(); unsafe { u_split_set(self.0, v.as_ptr(), v.len()) } } }
}
pub trait WidgetExt {
    /// `devicePixelRatioF()`
    fn dpr(&self) -> f64;
    /// `windowHandle().startSystemMove()` – przeciąganie okna przez system.
    fn system_move(&self) -> bool;
    /// `findChild(klasa) is not None`
    fn has_child(&self, class: &str) -> bool;
}
impl WidgetExt for QWidget {
    fn dpr(&self) -> f64 { if alive(self.0) { unsafe { u_dpr(self.0) } } else { 1.0 } }
    fn system_move(&self) -> bool { alive(self.0) && unsafe { u_system_move(self.0) != 0 } }
    fn has_child(&self, class: &str) -> bool { let Ok(c) = std::ffi::CString::new(class) else { return false }; alive(self.0) && unsafe { u_has_child(self.0, c.as_ptr()) != 0 } }
}
/// Nowy QWidget zachowujący się jak klasa Pythona `class Nazwa(QWidget)`: styl (QSS) nie maluje mu tła.
/// Używać WSZĘDZIE, gdzie w luna.py jest własna klasa dziedzicząca wprost po QWidget; zwykłe `QWidget()` → `QWidget::new()`.
pub fn sub_widget(class: &str, parent: impl Ptr<QWidget>) -> QWidget { let w = QWidget::new_Widget(parent); subclass(&w, class); w }
/// Nadaje obiektowi własną nazwę klasy (jak podklasa w Pythonie). Wołać zaraz po utworzeniu.
pub fn subclass(o: &QObject, class: &str) { if let (true, Ok(c)) = (alive(o.0), std::ffi::CString::new(class)) { unsafe { u_subclass(o.0, c.as_ptr()) } } }
/// Kursor o kształcie `Qt::CursorShape`.
pub fn cursor(shape: i64) -> QCursor { QCursor(unsafe { u_cursor(shape as i32) }) }
unsafe extern "C" { fn u_no_vsync(); fn u_hands(); }
/// Malowanie okna nie czeka na odświeżenie ekranu (płynniejsze panele). Wołać przed `app_new`.
pub fn no_vsync() { unsafe { u_no_vsync() } }
/// Rączka nad wszystkimi przyciskami, listami i wpisami w programie. Wołać raz, po `app_new`.
pub fn hand_everywhere() { unsafe { u_hands() } }
/// Kursor „rączka” nad widgetem.
pub fn hand(w: &QWidget) { w.setCursor(&cursor(Qt::CursorShape::PointingHandCursor)); }
/// `QIcon.paint(p, rect)`
pub trait IconExt { fn paint(&self, p: &QPainter, r: &QRect); }
impl IconExt for QIcon { fn paint(&self, p: &QPainter, r: &QRect) { if !self.is_null() { unsafe { u_icon_paint(self.0, p.0, r.x() as i32, r.y() as i32, r.width() as i32, r.height() as i32) } } } }
/// `QBrush(gradient)`
pub fn grad(g: &QGradient) -> QBrush { QBrush(unsafe { u_grad_brush(g.0) }) }
/// `qWebEngineChromiumVersion()`
pub fn chromium_version() -> String { take_str(unsafe { u_chromium() }) }
/// `Qt.mightBeRichText(t)`
pub fn might_be_rich(t: &str) -> bool { unsafe { u_rich(t.as_ptr(), t.len()) != 0 } }
/// Pola `rect`, `font`, `state` opcji rysowania wiersza.
pub trait OptExt { fn rect(&self) -> QRect; fn font(&self) -> QFont; fn state(&self) -> i64; }
impl OptExt for QStyleOptionViewItem {
    fn rect(&self) -> QRect { QRect(unsafe { u_opt_rect(self.0) }) }
    fn font(&self) -> QFont { QFont(unsafe { u_opt_font(self.0) }) }
    fn state(&self) -> i64 { unsafe { u_opt_state(self.0) } }
}
pub trait IndexExt { /// Pogrubienie z roli FontRole (None – brak czcionki).
    fn font_bold(&self) -> Option<bool>; /// Kolor z roli ForegroundRole.
    fn foreground(&self) -> Option<QColor>; }
impl IndexExt for QModelIndex {
    fn font_bold(&self) -> Option<bool> { match unsafe { u_index_bold(self.0) } { -1 => None, b => Some(b != 0) } }
    fn foreground(&self) -> Option<QColor> { let p = unsafe { u_index_fg(self.0) }; if p.is_null() { None } else { Some(QColor(p)) } }
}

/// Malarz, który sam kończy pracę (jak QPainter w Pythonie po wyjściu z funkcji).
pub struct Pt(pub QPainter);
impl Pt {
    pub fn on(d: &dyn PaintDevice) -> Pt { Pt(QPainter::new_PaintDevice(d)) }
    /// Z wygładzaniem krawędzi (Antialiasing).
    pub fn aa(d: &dyn PaintDevice) -> Pt { let p = Pt::on(d); p.setRenderHint(QPainterE::RenderHint::Antialiasing); p }
    /// Malarz na widgecie (w paintEvent).
    pub fn widget(w: &QWidget) -> Pt { Pt::on(w) }
    pub fn brush(&self, c: &str) { self.setBrush(&brush(c)); }
    pub fn pen(&self, c: &str) { self.setPen(&col(c)); }
    pub fn no_pen(&self) { self.setPen_PenStyle(Qt::PenStyle::NoPen); }
}
impl std::ops::Deref for Pt { type Target = QPainter; fn deref(&self) -> &QPainter { &self.0 } }
impl Drop for Pt { fn drop(&mut self) { self.0.end(); self.0.delete(); } }

pub fn col(c: &str) -> QColor { QColor::new_s(c) }
pub fn rgba(r: i64, g: i64, b: i64, a: i64) -> QColor { QColor::new_i_i_i_i(r, g, b, a) }
pub fn brush(c: &str) -> QBrush { QBrush::new_Color(&col(c)) }
pub fn pen(c: &QColor, w: f64) -> QPen { QPen::new_Brush_f(&QBrush::new_Color(c), w) }
/// Pióro z zaokrąglonymi końcami i narożnikami.
pub fn round_pen(c: &QColor, w: f64) -> QPen { QPen::new_Brush_f_PenStyle_PenCapStyle_PenJoinStyle(&QBrush::new_Color(c), w, Qt::PenStyle::SolidLine, Qt::PenCapStyle::RoundCap, Qt::PenJoinStyle::RoundJoin) }
pub fn cap_pen(c: &QColor, w: f64, style: i64) -> QPen { QPen::new_Brush_f_PenStyle_PenCapStyle(&QBrush::new_Color(c), w, style, Qt::PenCapStyle::RoundCap) }
pub fn pf(x: f64, y: f64) -> QPointF { QPointF::new_f_f(x, y) }
pub fn rf(x: f64, y: f64, w: f64, h: f64) -> QRectF { QRectF::new_f_f_f_f(x, y, w, h) }
/// Pusta, przezroczysta bitmapa.
pub fn clear_pixmap(w: i64, h: i64) -> QPixmap { let pm = QPixmap::new_i_i(w, h); pm.fill_Color(&QColor::new_GlobalColor(Qt::GlobalColor::transparent)); pm }

type Attrs = HashMap<(usize, &'static str), Rc<dyn Any>>;
thread_local! { static ATTRS: RefCell<Attrs> = RefCell::default(); }
/// `obj.nazwa = wartość` dla dowolnego obiektu Qt (np. trwająca animacja); znika razem z obiektem.
pub fn set_attr<T: 'static>(o: &QObject, name: &'static str, v: T) {
    if !alive(o.0) { return; }
    let k = (o.0 as usize, name); let old = ATTRS.with(|a| a.borrow_mut().insert(k, Rc::new(v)));
    if old.is_none() { o.on_destroyed(move |_| { let x = ATTRS.try_with(|a| a.borrow_mut().remove(&k)); drop(x); }); }
    drop(old);
}
/// `getattr(obj, nazwa, None)`
pub fn get_attr<T: 'static>(o: &QObject, name: &'static str) -> Option<Rc<T>> { ATTRS.with(|a| a.borrow().get(&(o.0 as usize, name)).cloned()).and_then(|x| x.downcast().ok()) }

/// Okno lub widget jako klasa Luny (`isinstance`).
pub fn is<T: Class>(w: &QObject) -> Option<T> { T::from_qt(w.0) }
