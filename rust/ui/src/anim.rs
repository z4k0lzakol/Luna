//! Animacje w rytmie ekranu: właściwość (`FluidAnimation`), dowolna funkcja (`Tween`), podział ekranu, wyłanianie.
use crate::{ext::*, sound::ui_sound};
use luna_base::feature_on;
use luna_core::{qt::*, *};
use std::{cell::{Cell, RefCell}, rc::Rc, time::Instant};

#[cfg(windows)] #[link(name = "winmm")] unsafe extern "system" { fn timeBeginPeriod(_: u32) -> u32; fn timeEndPeriod(_: u32) -> u32; }
#[cfg(windows)] fn period(on: bool) { unsafe { if on { timeBeginPeriod(1); } else { timeEndPeriod(1); } } }
#[cfg(not(windows))] fn period(_: bool) {}
thread_local! { static HIRES: Cell<i64> = const { Cell::new(0) }; }   // ile animacji trwa – Windows: na ten czas dokładniejszy zegar systemowy
fn timer_res(on: bool) {
    HIRES.with(|h| { let n = h.get(); if on { h.set(n + 1); if n == 0 { period(true); } } else if n > 0 { h.set(n - 1); if n == 1 { period(false); } } });
}
/// Ile animacji trzyma teraz dokładny zegar Windows (0 = żadna; do testów).
pub fn hires_count() -> i64 { HIRES.with(|h| h.get()) }

/// Dokładny zegar na czas animacji. Zapasowe zwolnienie po czasie – gdy okno zniknie w trakcie, animacja nie dojdzie do końca.
#[derive(Default)]
pub struct Fine { on: Cell<bool>, until: Cell<Option<Instant>> }
impl Fine {
    fn hold(self: &Rc<Self>, ms: i64) {
        if !self.on.get() { self.on.set(true); timer_res(true); }
        self.until.set(Some(Instant::now() + std::time::Duration::from_millis(ms as u64 + 1000)));
        let f = self.clone(); single_shot(ms + 1500, move || if f.on.get() && f.until.get().is_none_or(|t| Instant::now() >= t) { f.release(); });
    }
    fn release(&self) { if self.on.get() { self.on.set(false); timer_res(false); } }
}
/// Odstęp klatek w ms dla odświeżania ekranu (4…16).
pub fn frame_ms() -> i64 { let s = QGuiApplication::primaryScreen(); let hz = if s.is_null() { 60.0 } else { s.refreshRate() }; ((1000.0 / hz.max(30.0)) as i64).clamp(4, 16) }

/// Wartość początkowa/końcowa: liczba całkowita (wynik zaokrąglany) albo ułamek.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Num { I(i64), F(f64) }
impl From<i64> for Num { fn from(v: i64) -> Num { Num::I(v) } }
impl From<f64> for Num { fn from(v: f64) -> Num { Num::F(v) } }
impl Num { pub fn f(self) -> f64 { match self { Num::I(v) => v as f64, Num::F(v) => v } } }

class! {
    /// Animacja właściwości z częstotliwością ekranu. QPropertyAnimation w Qt odświeża się co 16 ms (~60 kl./s), więc
    /// na monitorach 120/144 Hz panele i przewijanie wyglądały na „poszarpane”. Tu zegar (PreciseTimer) chodzi w rytmie
    /// odświeżania ekranu, a postęp liczony jest z upływu czasu – spóźniona klatka nie spowalnia ruchu, tylko go dogania.
    pub struct FluidAnimation(QObject) {
        target: QObject, prop: String, dur: Cell<i64>, curve: RefCell<QEasingCurve>, a: Cell<Num>, b: Cell<Num>, clock: QElapsedTimer, timer: QTimer, fine: Rc<Fine>,
        pub finished: Signal<()>, pub value_changed: Signal<f64>,
    }
}
impl FluidAnimation {
    /// `parent` musi istnieć (zwykle widget, który animuje).
    pub fn new(target: &QObject, prop: &str, parent: &QObject) -> FluidAnimation {
        let o = QObject::new_Object(parent); let timer = QTimer::new_Object(&o); timer.setTimerType(Qt::TimerType::PreciseTimer);
        let me = FluidAnimation::make(o, *target, prop.to_owned(), Cell::new(250), RefCell::new(QEasingCurve::new_Type(QEasingCurveE::Type::Linear)), Cell::new(Num::I(0)), Cell::new(Num::I(0)), QElapsedTimer::new(), timer, Rc::default(), Signal::new(), Signal::new());
        timer.on_timeout(bind!(me, | | me.tick())); me
    }
    pub fn set_duration(&self, ms: i64) { self.dur.set(ms.max(1)); }
    pub fn duration(&self) -> i64 { self.dur.get() }
    /// Krzywa z `QEasingCurveE::Type`.
    pub fn set_easing(&self, kind: i64) { *self.curve.borrow_mut() = QEasingCurve::new_Type(kind); }
    pub fn easing(&self) -> i64 { self.curve.borrow().type_() }
    pub fn set_start(&self, v: impl Into<Num>) { self.a.set(v.into()); }
    pub fn set_end(&self, v: impl Into<Num>) { self.b.set(v.into()); }
    pub fn start_value(&self) -> Num { self.a.get() }
    pub fn end_value(&self) -> Num { self.b.get() }
    pub fn running(&self) -> bool { self.timer.isActive() }
    pub fn start(&self) {
        if !feature_on("animations") { self.apply(1.0); self.finished.emit(()); return; }   // animacje wyłączone – od razu wartość końcowa
        self.fine.hold(self.dur.get()); self.clock.start(); self.timer.start_i(frame_ms()); self.apply(0.0);
    }
    pub fn stop(&self) { if self.timer.isActive() { self.timer.stop(); self.fine.release(); } }
    fn apply(&self, t: f64) {
        if !alive(self.target.0) { self.stop(); return; }   // obiekt docelowy już usunięty
        let k = self.curve.borrow().valueForProgress(t); let (a, b) = (self.a.get(), self.b.get());
        let mut v = a.f() + (b.f() - a.f()) * k;
        let j = if let (Num::I(_), Num::I(_)) = (a, b) { v = v.round_ties_even(); Json::from(v as i64) } else { Json::from(v) };
        self.target.setProperty(&self.prop, &j); self.value_changed.emit(v);
    }
    fn tick(&self) {
        let t = (self.clock.elapsed() as f64 / self.dur.get() as f64).min(1.0); self.apply(t);
        if t >= 1.0 && self.timer.isActive() { self.stop(); self.finished.emit(()); }
    }
}

class! {
    /// Animacja dowolnej funkcji f(k), k = 0…1, w rytmie ekranu (jak FluidAnimation) – np. rozmiary stron podziału
    /// albo szerokość panelu. Postęp z upływu czasu, krzywa OutCubic: szybki start, miękkie wyhamowanie.
    pub struct Tween(QObject) { f: Rc<dyn Fn(f64)>, ms: i64, done: Option<Rc<dyn Fn()>>, clock: QElapsedTimer, t: QTimer, curve: QEasingCurve, fine: Rc<Fine> }
}
impl Tween {
    /// `parent` musi istnieć; `f` i `done` nie są wołane po jego usunięciu.
    pub fn new(parent: &QObject, f: impl Fn(f64) + 'static, ms: i64, done: Option<Rc<dyn Fn()>>) -> Tween {
        let o = QObject::new_Object(parent); let t = QTimer::new_Object(&o); t.setTimerType(Qt::TimerType::PreciseTimer);
        let me = Tween::make(o, Rc::new(f), ms.max(1), done, QElapsedTimer::new(), t, QEasingCurve::new_Type(QEasingCurveE::Type::OutCubic), Rc::default());
        t.on_timeout(bind!(me, | | me.tick())); me
    }
    pub fn start(&self) {
        if !feature_on("animations") { self.step(1.0); self.w.deleteLater(); self.finish(); return; }   // animacje wyłączone – od razu stan końcowy
        self.fine.hold(self.ms); self.clock.start(); self.t.start_i(frame_ms()); self.step(0.0);
    }
    /// `finish` – od razu stan końcowy (i `done`), jeśli animacja jeszcze trwała.
    pub fn stop(&self, finish: bool) { if self.t.isActive() { self.end(); if finish { self.step(1.0); self.finish(); } } }
    pub fn running(&self) -> bool { self.t.isActive() }
    fn end(&self) { self.t.stop(); self.fine.release(); self.w.deleteLater(); }   // jednorazowa: po animacji znika, inaczej każda zostawałaby przy swoim widgecie
    fn finish(&self) { if let Some(d) = &self.done { d(); } }
    fn step(&self, t: f64) { (self.f)(self.curve.valueForProgress(t)); }
    fn tick(&self) {
        let t = (self.clock.elapsed() as f64 / self.ms as f64).min(1.0); self.step(t);
        if t >= 1.0 && self.t.isActive() { self.end(); self.finish(); }
    }
}

/// Rozmiary na początku i końcu rozsuwania stron podziału; None – nie ma czego animować.
pub fn split_plan(sizes: &[i64]) -> Option<(Vec<i64>, Vec<i64>)> {
    let n = sizes.len() as i64; let total: i64 = sizes.iter().sum(); if n < 2 || total <= 0 { return None; }
    let mut end = vec![total / n; n as usize]; *end.last_mut()? += total - total / n * n;
    let mut start = vec![(total - 1) / (n - 1); n as usize - 1];   // setSizes i tak nie zejdzie poniżej minimum strony
    if n > 2 { let old = &sizes[..n as usize - 1]; let keep = old.iter().sum::<i64>().max(1); start = old.iter().map(|v| (v * (total - 1)) / keep).collect(); }   // trzecia strona: dwie istniejące zaczynają od swoich obecnych proporcji
    start.push(1); Some((start, end))
}
/// Strony podziału rozsuwają się płynnie do równych części: ostatnia (nowa) strona wjeżdża od krawędzi (zwykle 300 ms).
pub fn animate_split(split: &QSplitter, ms: i64) {
    if let Some(old) = get_attr::<Tween>(split, "_tween") { old.stop(false); }
    let Some((start, end)) = split_plan(&split.sizes()) else { return }; let s = *split;
    let t = Tween::new(split, move |k| s.set_sizes(&start.iter().zip(&end).map(|(a, b)| (*a as f64 + (b - a) as f64 * k) as i64).collect::<Vec<_>>()), ms, None);
    set_attr(split, "_tween", t.clone()); t.start();
}
/// Podział ekranu bez szarpania: strony od razu mają docelowe rozmiary (jedno przeliczenie), a nad nimi obraz
/// poprzedniego widoku „zjeżdża” do krawędzi nowej strony i na końcu miękko znika (zwykle 380 ms).
/// `last` = `tab.sides[-1]` (pusty – brak podziału).
pub fn wipe_split(tab: &QWidget, split: &QSplitter, last: &QWidget, pm: &QPixmap, ms: i64) {
    if !alive(tab.0) || !alive(split.0) || !alive(last.0) || pm.is_null() || pm.isNull() || !tab.isVisible() || !feature_on("animations") { return; }
    let tab = *tab; let vert = split.orientation() == Qt::Orientation::Vertical; let o = last.mapTo(tab, &QPoint::new_i_i(0, 0));
    let full = if vert { tab.height() } else { tab.width() }; let end = 1.max((if vert { o.y() } else { o.x() }) - split.handleWidth() / 2);
    let lab = QLabel::new_Widget(tab); lab.setPixmap(pm); lab.setAlignment(Qt::AlignmentFlag::AlignLeft | Qt::AlignmentFlag::AlignTop);
    lab.setAttribute(Qt::WidgetAttribute::WA_TransparentForMouseEvents); lab.setGeometry_i_i_i_i(0, 0, tab.width(), tab.height()); lab.show(); lab.raise_();
    let step = move |k: f64| { let size = (full as f64 + (end - full) as f64 * k) as i64; if vert { lab.resize_i_i(tab.width(), size) } else { lab.resize_i_i(size, tab.height()) } };
    let fade = move || {
        if !alive(lab.0) { return; }
        let eff = QGraphicsOpacityEffect::new_Object(&lab); lab.setGraphicsEffect(eff);
        let t = Tween::new(&lab, move |k| eff.setOpacity(1.0 - k), 160, Some(Rc::new(move || lab.deleteLater()))); set_attr(&tab, "_wipe_fade", t.clone()); t.start();
    };
    if let Some(old) = get_attr::<Tween>(&tab, "_wipe") { old.stop(false); }
    let t = Tween::new(&tab, step, ms, Some(Rc::new(fade))); set_attr(&tab, "_wipe", t.clone()); t.start(); ui_sound("split", 1.0, 0);
}
/// Widgety pojawiają się po kolei (miękkie wyłanianie). Pomija widgety ze stroną WWW w środku – efekt
/// przezroczystości psułby ich rysowanie. W Pythonie domyślnie delay=40, gap=55, ms=260, pops=0.
pub fn soft_reveal(widgets: &[QWidget], delay: i64, gap: i64, ms: i64, pops: f64) {
    if !feature_on("animations") { return; }
    let mut k = 0;
    for &w in widgets {
        if !alive(w.0) || !w.isVisible() || w.has_child("QWebEngineView") || !w.graphicsEffect().is_null() { continue; }
        let eff = QGraphicsOpacityEffect::new_Object(&w); eff.setOpacity(0.0); w.setGraphicsEffect(eff); let nr = (serial(w.0), serial(eff.0));
        single_shot(delay + k * gap, move || {
            if !alive(w.0) || (serial(w.0), serial(eff.0)) != nr { return; }   // okno zamknięte, zanim zaczęła się animacja (pod tym adresem może już być inny obiekt)
            let t = Tween::new(&w, move |v| eff.setOpacity(v), ms, Some(Rc::new(move || w.setGraphicsEffect(Nil)))); set_attr(&w, "_reveal", t.clone()); t.start();
        });
        if pops != 0.0 { ui_sound(&format!("pop{}", k % 5), pops, delay + k * gap); }
        k += 1;
    }
}
#[cfg(test)]
mod t { use super::*;
    #[test] fn podzial() { assert_eq!(split_plan(&[1000]), None); assert_eq!(split_plan(&[500, 501]), Some((vec![1000, 1], vec![500, 501]))); assert_eq!(split_plan(&[300, 500, 201]), Some((vec![375, 625, 1], vec![333, 333, 335]))); }
}

class! {
    /// Obraz widoku leżący na wierzchu, który po `go()` miękko znika (przejście między widokami bez przeskoku).
    pub struct FadeCover(QWidget) { pm: QPixmap, a: Cell<f64>, started: Cell<bool>, nr: u64 }
}
impl FadeCover {
    pub fn new(parent: &QWidget, pm: &QPixmap) -> FadeCover {
        let w = sub_widget("FadeCover", *parent); w.setAttribute(Qt::WidgetAttribute::WA_TransparentForMouseEvents); w.setGeometry(&parent.rect());
        let me = FadeCover::make(w, pm.clone(), Cell::new(1.0), Cell::new(false), serial(w.0));
        w.set_paintEvent(bind!(me, |_e| { let p = crate::Pt::on(&me.w); p.setOpacity(me.a.get()); p.drawPixmap_i_i_Pixmap(0, 0, &me.pm); })); w.show(); w.raise_(); me
    }
    /// Obraz jeszcze nie zaczął znikać (zmiana widoku trwa).
    pub fn waiting(&self) -> bool { self.here() && !self.started.get() }
    /// Ten sam widget, a nie nowy pod jego dawnym adresem (np. widok strony) – inaczej `drop_now` usunąłby cudzy.
    pub fn here(&self) -> bool { serial(self.w.0) == self.nr }
    pub fn drop_now(&self) { if self.here() { self.w.hide(); self.w.deleteLater(); } }
    pub fn go(&self) {
        if !self.waiting() { return; } self.w.raise_(); let me = self.weak();
        single_shot(50, move || { let Some(me) = me.up() else { return }; if !me.waiting() { return; } me.started.set(true); let m = me.weak(); let m2 = m.clone();   // chwila na pierwszą klatkę strony
            let t = Tween::new(&me.w, move |k| if let Some(c) = m.up() { c.a.set(1.0 - k); c.w.update(); }, 170, Some(Rc::new(move || if let Some(c) = m2.up() { c.drop_now(); }))); set_attr(&me.w, "_fade", t.clone()); t.start(); });
    }
}
