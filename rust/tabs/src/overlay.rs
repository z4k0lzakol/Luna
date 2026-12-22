//! Podgląd podziału ekranu podczas przeciągania karty z paska.
use crate::{ext::*, *};
use luna_base::{feature_on, host_of, txt::{HOME_TAB, TAB_MIME}};
use luna_core::{qt::*, *};
use luna_home::tab_icon;
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};
use {Qt::{AlignmentFlag as Al, Orientation, TextElideMode::ElideRight}, QFontE::Weight};

/// Rodzaj strefy: połowa ekranu bez podziału, zastąpienie strony podziału, dodanie kolejnej strony (z numerem).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone { Half(i64), Side(i64), Add(i64) }
impl Zone { fn n(self) -> i64 { match self { Zone::Half(i) | Zone::Side(i) | Zone::Add(i) => i } } }
class! {
    /// Podgląd podziału ekranu podczas przeciągania karty z paska: nad stroną widać dwie połowy – ta pod kursorem
    /// podświetla się z nazwą przeciąganej karty („upuść tutaj”), druga pokazuje obecną stronę. Puszczenie poza
    /// stroną nic nie zmienia. Przy istniejącym podziale – podświetla stronę podziału, którą karta zastąpi.
    pub struct SplitDropOverlay(QWidget) {
        br: Br, target: RefCell<W<Tab>>, dragged: RefCell<W<Tab>>, zone: Cell<i64>, msg: Cell<&'static str>, vertical: Cell<bool>,
        /// Pojawianie się całej nakładki (0–1) i podświetlenie każdej strefy (0–1).
        fade: Cell<f64>, glow: RefCell<Vec<(i64, f64)>>, clock: QElapsedTimer, last: Cell<i64>, tick_t: QTimer,
    }
}
fn weight(w: &QWidget, px: i64) -> QFont { let f = w.font(); f.setPixelSize(px); f }
impl SplitDropOverlay {
    pub fn new(browser: Rc<dyn TabBrowser>) -> SplitDropOverlay {
        let w = sub_widget("SplitDropOverlay", browser.stack().parentWidget()); w.setAcceptDrops(true); w.hide(); let t = QTimer::new_Object(w); t.setTimerType(Qt::TimerType::PreciseTimer);
        let me = SplitDropOverlay::make(w, Br::new(browser, &w), RefCell::new(W::none()), RefCell::new(W::none()), Cell::new(-1), Cell::new(""), Cell::new(false), Cell::new(0.0), RefCell::default(), QElapsedTimer::new(), Cell::new(0), t);
        t.on_timeout(bind!(me, | | me.tick()));
        // wejście trzeba przyjąć zawsze – odrzucone wejście = Qt nie przyśle już ruchów ani upuszczenia
        w.set_dragEnterEvent(bind!(me, |e| { let d = QDropEvent(e.0); if d.mimeData().hasFormat(TAB_MIME) { d.acceptProposedAction(); me.moved(d, true); } }));
        w.set_dragMoveEvent(bind!(me, |e| { let d = QDropEvent(e.0); if d.mimeData().hasFormat(TAB_MIME) { me.moved(d, false); } }));
        w.set_dragLeaveEvent(bind!(me, |_e| { me.zone.set(-1); me.w.update(); me.animate(); }));
        w.set_dropEvent(bind!(me, |e| me.dropped(e))); w.set_paintEvent(bind!(me, |_e| me.paint())); me
    }
    fn target(&self) -> Option<Tab> { self.target.borrow().up().filter(Tab::exists) }
    fn dragged(&self) -> Option<Tab> { self.dragged.borrow().up().filter(Tab::exists) }
    /// Numer podświetlonej strefy (-1 – żadna) i powód, dla którego nie można podzielić ekranu ("" – można).
    pub fn zone(&self) -> i64 { self.zone.get() }
    pub fn message(&self) -> &'static str { self.msg.get() }
    /// Animacja w rytmie ekranu: nakładka wyłania się w ~160 ms, strefa pod kursorem rozjaśnia się w ~120 ms.
    fn tick(&self) {
        let now = self.clock.elapsed(); let dt = (now - self.last.replace(now)).max(1) as f64 / 1000.0; let mut busy = false; let z = self.zone.get();
        if self.fade.get() < 1.0 { self.fade.set((self.fade.get() + dt / 0.16).min(1.0)); busy = true; }
        let mut g = self.glow.borrow_mut(); if !g.iter().any(|x| x.0 == z) { g.push((z, 0.0)); }
        for x in g.iter_mut() { let to = if x.0 == z { 1.0 } else { 0.0 }; if (x.1 - to).abs() > 0.001 { x.1 = if to > x.1 { (x.1 + dt / 0.12).min(to) } else { (x.1 - dt / 0.16).max(to) }; busy = true; } }
        drop(g); self.w.update(); if !busy { self.tick_t.stop(); }
    }
    fn animate(&self) {
        if !feature_on("animations") { self.fade.set(1.0); let z = self.zone.get(); *self.glow.borrow_mut() = if z >= 0 { vec![(z, 1.0)] } else { vec![] }; self.w.update(); return; }   // bez animacji: od razu pełna nakładka i podświetlenie
        if !self.tick_t.isActive() { if !self.clock.isValid() { self.clock.start(); } self.last.set(self.clock.elapsed()); self.tick_t.start_i(frame_ms()); }
    }
    /// `target` – karta na ekranie (zostanie podzielona), `dragged` – przeciągana karta.
    pub fn start(&self, target: Option<&Tab>, dragged: &Tab) {
        let weak = |t: Option<&Tab>| t.map_or(W::none(), |t| t.weak()); *self.target.borrow_mut() = weak(target); *self.dragged.borrow_mut() = dragged.weak(); self.zone.set(-1);
        self.msg.set(match target {
            None => "Przejdź najpierw na kartę, z którą chcesz podzielić ekran", Some(t) if t == dragged => "Przejdź najpierw na kartę, z którą chcesz podzielić ekran",
            Some(t) if t.main().is_none() || (t.on_home() && t.sides().is_empty()) => "Na tej karcie nie ma strony – otwórz stronę, aby podzielić ekran",
            _ if dragged.split().is_some() => "Tej karty nie da się dołożyć do podziału",
            _ if dragged.page_url().is_empty() || dragged.pending_split.borrow().is_some() => "Przeciągana karta nie ma strony", _ => "",
        });
        self.vertical.set(target.is_some_and(|t| t.sides().is_empty() && (t.w.width() as f64) < t.w.height() as f64 * 0.9)); self.fade.set(0.0); self.glow.borrow_mut().clear();
        if let Some(b) = self.br.get() { self.w.setGeometry(&b.stack().geometry()); } self.w.raise_(); self.w.show(); self.w.update(); self.animate();
    }
    pub fn stop(&self) { self.w.hide(); *self.target.borrow_mut() = W::none(); *self.dragged.borrow_mut() = W::none(); self.zone.set(-1); self.tick_t.stop(); }
    fn vert(&self) -> bool { self.target().filter(|t| !t.sides().is_empty()).and_then(|t| t.split()).map_or(self.vertical.get(), |s| s.orientation() == Orientation::Vertical) }
    /// Strefy: `Half` bez podziału, `Side` – zastąp stronę, `Add` – dodaj stronę.
    pub fn zones(&self) -> Vec<(QRectF, Zone)> {
        let r = QRectF::new_Rect(&self.w.rect()).adjusted(12.0, 12.0, -12.0, -12.0); let (x, y, w, h) = (r.left(), r.top(), r.width(), r.height()); let vert = self.vert();
        if let Some(sides) = self.target().filter(|t| t.split().is_some()).map(|t| t.sides()).filter(|s| !s.is_empty()) {
            let mut out: Vec<_> = sides.iter().enumerate().map(|(i, s)| { let o = self.w.mapFromGlobal(&s.w.mapToGlobal(&QPoint::new_i_i(0, 0))); (rf(o.x() as f64, o.y() as f64, s.w.width() as f64, s.w.height() as f64).adjusted(6.0, 6.0, -6.0, -6.0), Zone::Side(i as i64)) }).collect();
            if sides.len() < Tab::MAX_SIDES && let Some((last, k)) = out.pop() {   // pasek na końcu: „dodaj jako trzecią stronę”
                let (l, add) = if vert { let hh = (h * 0.24).max(90.0); let a = rf(x, r.bottom() - hh, w, hh); (rf(last.left(), last.top(), last.width(), (a.top() - 12.0 - last.top()).max(0.0)), a) }
                    else { let ww = (w * 0.24).max(150.0); let a = rf(r.right() - ww, y, ww, h); (rf(last.left(), last.top(), (a.left() - 12.0 - last.left()).max(0.0), last.height()), a) };
                out.push((l, k)); out.push((add, Zone::Add(sides.len() as i64)));
            }
            return out;
        }
        if vert { let h2 = (h - 12.0) / 2.0; return vec![(rf(x, y, w, h2), Zone::Half(0)), (rf(x, y + h2 + 12.0, w, h2), Zone::Half(1))]; }
        let w2 = (w - 12.0) / 2.0; vec![(rf(x, y, w2, h), Zone::Half(0)), (rf(x + w2 + 12.0, y, w2, h), Zone::Half(1))]
    }
    /// Indeks strefy pod kursorem – strefy obejmują całą szerokość/wysokość (bez martwych marginesów: kursor
    /// wjeżdża od góry, z paska kart); granica między strefami w połowie odstępu.
    fn zone_at(&self, pos: &QPoint) -> i64 {
        if !self.msg.get().is_empty() || !self.w.rect().contains(pos) { return -1; }
        let vert = self.vert(); let c = if vert { pos.y() } else { pos.x() } as f64; let lo = |r: &QRectF| if vert { r.top() } else { r.left() }; let hi = |r: &QRectF| if vert { r.bottom() } else { r.right() };
        let zs: Vec<_> = self.zones().into_iter().enumerate().filter(|z| !z.1.0.isEmpty()).collect(); let mut best = -1;
        for (k, (i, z)) in zs.iter().enumerate() { if zs.get(k + 1).is_none_or(|n| c < (hi(&z.0) + lo(&n.1.0)) / 2.0) { return *i as i64; } best = *i as i64; } best
    }
    fn moved(&self, e: QDropEvent, enter: bool) {
        let z = self.zone_at(&e.position().toPoint()); if z >= 0 { e.acceptProposedAction(); } else if !enter { e.ignore(); }
        if z != self.zone.get() { self.zone.set(z); self.w.update(); self.animate(); if z >= 0 { ui_sound("hover", 0.7, 0); } }
    }
    fn dropped(&self, e: QDropEvent) {
        let i = self.zone_at(&e.position().toPoint()); let (true, Some(target), Some(t)) = (i >= 0, self.target(), self.dragged()) else { e.ignore(); return }; let z = self.zones()[i as usize].1.n();
        e.acceptProposedAction(); let vert = self.vertical.get(); self.stop(); ui_sound("drop", 1.0, 0);
        let (br, a, b) = (self.br.clone(), target.weak(), t.weak()); single_shot(0, move || if let (Some(w), Some(a), Some(b)) = (br.get(), a.up(), b.up()) { w.split_drop(&a, &b, z, vert); });
    }
    /// `_title(karta)`: nazwa na przeciąganym kafelku (`tab_ghost`) i w strefach.
    pub fn title(t: Option<&Tab>) -> String {
        let Some(t) = t else { return String::new() }; let (s, p) = (t.title_text(), t.pending.borrow().clone()); if !s.is_empty() { s } else if !p.is_empty() { host_of(&p) } else { HOME_TAB.into() }
    }
    fn paint(&self) {
        let w = &self.w; let p = Pt::aa(w); p.setOpacity(1.0 - (1.0 - self.fade.get()).powi(3));   // nakładka wyłania się z wyhamowaniem (OutCubic)
        p.fillRect_Rect_Color(&w.rect(), &rgba(0, 0, 0, 150)); let f = weight(w, 15); f.setWeight(Weight::DemiBold); let small = weight(w, 13); let msg = self.msg.get();
        if !msg.is_empty() {
            let c = QRectF::new_Rect(&w.rect()).center(); let b = rf(c.x() - 240.0, c.y() - 46.0, 480.0, 92.0); p.setPen_Pen(&pen(&col("#333333"), 1.0)); p.brush("#161616"); p.drawRoundedRect(&b, 14.0, 14.0);
            p.pen("#ececec"); p.setFont(&f); p.drawText_RectF_i_s(&b.adjusted(20.0, 14.0, -20.0, -40.0), Al::AlignCenter, "Nie można tu podzielić ekranu");
            p.pen("#9a9a9a"); p.setFont(&small); p.drawText_RectF_i_s(&b.adjusted(20.0, 44.0, -20.0, -12.0), Al::AlignCenter | Qt::TextFlag::TextWordWrap, msg); return;
        }
        let (target, t) = (self.target(), self.dragged()); let sides = target.as_ref().map(|t| t.sides()).unwrap_or_default(); let split = !sides.is_empty();
        let names = if self.vert() { ["Góra", "Dół"] } else { ["Lewa strona", "Prawa strona"] }; let icon_of = |t: &Option<Tab>| tab_icon(t.as_ref().and_then(|t| t.icon()).as_ref(), None, false);
        for (i, (z, kind)) in self.zones().iter().enumerate() {
            if z.isEmpty() { continue; } let i = i as i64; let hot = i == self.zone.get(); let g = self.glow.borrow().iter().find(|x| x.0 == i).map_or(0.0, |x| x.1);
            // strefa pod kursorem: przerywana ramka w kolorze księżyca rozjaśnia się, a strefa lekko rośnie (jak w filmie)
            let n = pen(&rgba(243, 238, 230, (60.0 + 90.0 * g) as i64), 1.4 + 0.8 * g); n.setStyle(Qt::PenStyle::DashLine); p.setPen_Pen(&n);
            p.setBrush(&QBrush::new_Color(&rgba((20.0 + 24.0 * g) as i64, (20.0 + 23.0 * g) as i64, (20.0 + 21.0 * g) as i64, (150.0 - 40.0 * g) as i64))); p.drawRoundedRect(&z.adjusted(-3.0 * g, -3.0 * g, 3.0 * g, 3.0 * g), 16.0, 16.0);
            // treść strefy: ikona, tytuł, podpis
            let (head, sub, icon) = if hot { (Self::title(t.as_ref()), if matches!(kind, Zone::Add(_)) { "Upuść, aby dodać jako trzecią stronę" } else if split { "Upuść, aby zastąpić tę stronę" } else { "Upuść, aby otworzyć tutaj" }, icon_of(&t)) }
                else if matches!(kind, Zone::Add(_)) { ("Trzecia strona".into(), "Upuść tutaj, aby dodać", glyph_c("plus", "#ececec")) }
                else if split { let v = sides.get(kind.n() as usize).and_then(|s| s.view()); (v.as_ref().map_or("Pusta strona".into(), |v| v.w.title()), "Przeciągnij tutaj, aby zastąpić", tab_icon(v.map(|v| v.w.icon()).as_ref(), None, false)) }
                else if self.zone.get() >= 0 { (Self::title(target.as_ref()), "Obecna strona", icon_of(&target)) }
                else { (names[(kind.n() & 1) as usize].into(), "Przeciągnij kartę na połowę ekranu", glyph_c("split", "#ececec")) };
            let c = z.center(); let (x, y) = (c.x(), c.y()); let tile = rf(x - 26.0, y - 58.0, 52.0, 52.0); p.no_pen(); p.brush(if hot { "#2a2a2a" } else { "#1c1c1c" }); p.drawRoundedRect(&tile, 14.0, 14.0);
            icon.paint(&p, &tile.adjusted(14.0, 14.0, -14.0, -14.0).toRect()); let tw = (z.width() - 24.0).min(420.0).max(60.0) as i64; let half = tw as f64 / 2.0;
            p.setFont(&f); p.pen(if hot { "#ffffff" } else { "#c9c9c9" }); p.drawText_RectF_i_s(&rf(x - half, y + 6.0, tw as f64, 24.0), Al::AlignCenter, &QFontMetrics::new(&f).elidedText(&head, ElideRight, tw));
            p.setFont(&small); p.pen(if hot { "#b0b0b0" } else { "#7d7d7d" }); p.drawText_RectF_i_s(&rf(x - half, y + 32.0, tw as f64, 20.0), Al::AlignCenter, sub);
        }
    }
}
