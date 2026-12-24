//! Spokojny ekran: po chwili bezczynności ekran główny przygasa, a zza wzgórz wschodzi dzisiejszy Księżyc.
use crate::prelude::*;
use luna_ui::{draw_disc_px, moon_angle, warm_disc};
use std::time::SystemTime;

unsafe extern "C" { fn l_app_idle() -> i32; fn l_focus() -> P; fn l_modal() -> P; }
/// Sekundy od ostatniego ruchu myszą albo klawisza w oknach Luny.
pub fn app_idle() -> i64 { unsafe { l_app_idle() as i64 } }
const DAYS: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const MONTHS: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
class! { pub struct Calm(QWidget) { b: W<Browser>, k: Cell<f64>, born: Instant, at: Cell<(i64, i64)>, leaving: Cell<bool>, back: QWidget, stars: Vec<(f64, f64, f64, f64)>, angle: f64 } }
impl Calm {
    fn new(b: &Browser) -> Calm {
        let w = luna_ui::sub_widget("Calm", b.w); w.setMouseTracking(true); w.setFocusPolicy(11); w.setCursor(&luna_ui::cursor(10)); let c = QCursor::pos(); let mut s = 21u64; let mut r = || { s = s * 16807 % 2147483647; s as f64 / 2147483647.0 };
        let me = Calm::make(w, b.weak(), Cell::new(0.0), Instant::now(), Cell::new((c.x(), c.y())), Cell::new(false), QWidget(unsafe { l_focus() }), (0..190).map(|_| (r(), r() * 0.86, r() * 1.2 + 0.4, r())).collect(), moon_angle(SystemTime::now()));
        w.set_paintEvent(bind!(me, |_e| me.paint())); w.set_mouseMoveEvent(bind!(me, |e| { let p = e.globalPosition().toPoint(); let a = me.at.get(); if (p.x() - a.0).abs() + (p.y() - a.1).abs() > 6 && me.born.elapsed() > Duration::from_millis(400) { me.leave(); } })); w.set_mousePressEvent(bind!(me, |_e| me.leave())); w.set_keyPressEvent(bind!(me, |_e| me.leave())); w.set_wheelEvent(bind!(me, |_e| me.leave()));
        let m = me.clone(); w.set_eventFilter(bind!(m => false, |_o, e| { if e.type_() == QEventE::Type::Resize && let Some(b) = m.b.up() { m.w.setGeometry(&b.w.rect()); } false })); b.w.installEventFilter(w);
        let t = QTimer::new_Object(w); t.on_timeout(bind!(me, | | if screen_locked() { me.w.hide(); me.w.deleteLater(); } else { me.w.update(); })); t.start_i(5000); warm_disc(me.disc() * dpr(&b.w), me.angle);
        w.setGeometry(&b.w.rect()); w.show(); w.raise_(); w.setFocus(); me.run(1.0, 4000, None); me
    }
    fn disc(&self) -> f64 { let g = self.b.up().map_or((1280, 800), |b| (b.w.width(), b.w.height())); (g.1 as f64 * 0.58).min(g.0 as f64 * 0.5) }
    fn run(&self, to: f64, ms: i64, done: Option<Rc<dyn Fn()>>) { if let Some(t) = get_attr::<Tween>(&self.w, "_ruch") { t.stop(false); } let from = self.k.get(); let me = self.weak(); let t = Tween::new(&self.w, move |k| if let Some(m) = me.up() { m.k.set(from + (to - from) * k); m.w.update(); }, ms, done); set_attr(&self.w, "_ruch", t.clone()); t.start(); }
    pub fn leave(&self) { if self.leaving.replace(true) { return; } self.w.unsetCursor(); let me = self.weak(); self.run(0.0, 450, Some(Rc::new(move || if let Some(m) = me.up() { m.w.hide(); m.w.deleteLater(); if alive(m.back.0) { m.back.setFocus(); } }))); }
    fn paint(&self) {
        let p = Pt::aa(&self.w); let (w, h) = (self.w.width() as f64, self.w.height() as f64); let k = self.k.get(); let e = k * k * (3.0 - 2.0 * k); p.setOpacity(if self.leaving.get() { e } else { (k * 2.4).min(1.0) });
        p.no_pen(); p.setBrush(&brush("#060607")); p.drawRect(&rf(0.0, 0.0, w, h)); for s in &self.stars { p.setBrush(&QBrush::new_Color(&rgba(255, 255, 255, ((0.12 + 0.5 * s.3) * (0.45 + 0.55 * e) * 255.0) as i64))); p.drawEllipse_PointF_f_f(&pf(s.0 * w, s.1 * h), s.2, s.2); }
        let d = self.disc(); let my = h * (1.3 - 0.58 * e); let g = QRadialGradient::new_PointF_f(&pf(w / 2.0, my), d * 1.5); g.setColorAt(0.0, &rgba(239, 233, 216, (46.0 * e) as i64)); g.setColorAt(0.3, &rgba(239, 233, 216, (38.0 * e) as i64)); g.setColorAt(1.0, &rgba(239, 233, 216, 0)); p.setBrush(&grad(&g)); p.drawRect(&rf(0.0, 0.0, w, h));
        draw_disc_px(&p, (w / 2.0, my), d, self.angle, d * dpr(&self.w), false);
        let g = QLinearGradient::new_f_f_f_f(0.0, h * 0.86, 0.0, h); g.setColorAt(0.0, &col("#0b0b0d")); g.setColorAt(1.0, &col("#030304")); let a = QPainterPath::new(); a.moveTo(&pf(0.0, h)); let u = w / 1600.0; let mut x = 0.0; while x <= 1600.0 { a.lineTo(&pf(x * u, h * (0.889 + 0.0244 * (x / 210.0).sin() + 0.0122 * (x / 71.0 + 1.0).sin() + 0.0044 * (x / 23.0).sin()))); x += 8.0; } a.lineTo(&pf(w, h)); p.setBrush(&grad(&g)); p.drawPath(&a);
        let t = local_parts(SystemTime::now()); let s = (h / 900.0).clamp(0.6, 1.6); let font = |px: f64, wt: i64| { let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize((px * s) as i64); f.setWeight(wt); p.setFont(&f); }; let y = h * (0.17 - 0.06 * e);
        font(112.0, 300); p.pen("#f1f0ec"); p.drawText_RectF_i_s(&rf(0.0, y, w, 130.0 * s), 0x84, &format!("{}:{:02}", t[3], t[4])); font(19.0, 400); p.pen("#c4c2bb"); p.drawText_RectF_i_s(&rf(0.0, y + 134.0 * s, w, 30.0 * s), 0x84, &format!("{}, {} {}", DAYS[(days_from_civil(t[0], t[1], t[2]) + 3).rem_euclid(7) as usize], t[2], MONTHS[(t[1] - 1).clamp(0, 11) as usize]));
        let todo = self.b.up().and_then(|b| b.store.settings.get("todo").l().iter().find(|x| !x.get("d").truthy()).map(|x| split_ws(&x.get("t").s()).join(" "))).filter(|t| !t.is_empty()); if let Some(t) = todo { font(16.0, 500); p.pen("#a3a19a"); p.drawText_RectF_i_s(&rf(w * 0.15, h - 58.0 * s, w * 0.7, 34.0 * s), 0x84, &p.fontMetrics().elidedText(&format!("Do zrobienia: {t}"), Qt::TextElideMode::ElideRight, (w * 0.7) as i64)); }
    }
}
thread_local! { static CALM: RefCell<W<Calm>> = RefCell::new(W::none()); }
pub fn calm() -> Option<Calm> { CALM.with(|c| c.borrow().up()).filter(|c| alive(c.w.0) && !c.leaving.get()) }
impl Browser {
    /// Pokazuje od razu (z menu); samo włącza się tylko na ekranie głównym.
    pub fn show_calm(&self) { if calm().is_none() && !screen_locked() { let c = Calm::new(self); CALM.with(|x| *x.borrow_mut() = c.weak()); } }
    fn calm_ready(&self) -> bool {
        self.w.isActiveWindow() && self.w.isVisible() && !self.s.closing.get() && self.cur().is_some_and(|t| t.on_home()) && !screen_locked() && unsafe { l_modal() }.is_null() && QApplication::activePopupWidget().is_null() && !self.notice().asking() && !windows().iter().any(|b| b.tabs().iter().any(|t| t.views().iter().any(|v| v.w.page().recentlyAudible())))
    }
    pub fn calm_tick(&self) { if !self.feature("calm") || calm().is_some() { return; } let m = self.store.settings.get("calm_min").i(); if app_idle() >= if m > 0 { m } else { 5 } * 60 && let Some(b) = windows().into_iter().find(|b| b.calm_ready()) { b.show_calm(); } }
}
