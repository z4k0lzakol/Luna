//! Pasek kart i obraz karty przeciąganej poza pasek.
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};
use {QEventE::Type as Et, Qt::MouseButton as Mb, Qt::AlignmentFlag as Al};

unsafe extern "C" { fn t_bar_new(_: P, _: Cr, _: Dr) -> P; fn t_bar_base(_: P, _: i32, _: P); }
const MOVE: u64 = 0; const LEAVE: u64 = 1; const PRESS: u64 = 2; const RELEASE: u64 = 3; const PINNED: u64 = 5;   // jak w cpp/dodatki.cpp

class! {
    /// Pasek kart: środkowy przycisk myszy zamyka kartę (na pustym miejscu paska – nowa karta).
    /// Uwaga: obiekt powstaje w C++ tego pakietu, więc na `w` nie wolno wołać metod `set_…Event`, `base_…` ani `set_…Hint`
    /// (reszta QTabBar działa normalnie; zdarzenia można śledzić przez `installEventFilter`).
    pub struct TabBar(QTabBar) {
        pub middle_close: Signal<i64>, pub middle_new: Signal,
        /// Najechanie na kartę (po krótkiej chwili) → podgląd; -1 = koniec.
        pub hover_tab: Signal<i64>,
        /// Karta wyciągnięta w dół/górę z paska → przeciąganie na stronę lub przestrzeń.
        pub drag_out: Signal<i64>,
        pinned_fn: RefCell<Option<Rc<dyn Fn(i64) -> bool>>>, hov: Cell<i64>, press_i: Cell<i64>, ht: QTimer, grab: Cell<Option<(f64, f64)>>,
    }
}
impl TabBar {
    /// Krzyżyk 18 px + 8 px odstępu od prawej krawędzi karty.
    pub const CLOSE_W: i64 = 26;
    /// Jak max-width w arkuszu stylów (206) + marginesy – karta jak w filmie.
    pub const MAX_W: i64 = 210;
    pub fn new() -> TabBar {
        let slot: Rc<RefCell<W<TabBar>>> = Rc::new(RefCell::new(W::none())); let s = slot.clone();
        let (d, f, r) = pack_cr(move |a| { let me = s.borrow().up(); me.is_some_and(|me| me.handle(a[0], a[1])) as u64 });
        let w = QTabBar(unsafe { t_bar_new(d, f, r) }); subclass(&w, "TabBar"); w.setMouseTracking(true);
        let ht = QTimer::new_Object(w); ht.setSingleShot(true);
        let me = TabBar::make(w, Signal::new(), Signal::new(), Signal::new(), Signal::new(), RefCell::new(None), Cell::new(-1), Cell::new(-1), ht, Cell::new(None)); *slot.borrow_mut() = me.weak();
        ht.on_timeout(bind!(me, | | me.hover_tab.emit(me.hov.get()))); me
    }
    /// `pinned_fn`: numer karty → czy karta przypięta (wąska, sama ikona).
    pub fn set_pinned_fn(&self, f: impl Fn(i64) -> bool + 'static) { let old = self.pinned_fn.replace(Some(Rc::new(f))); drop(old); }
    fn base(&self, k: u64, e: P) { unsafe { t_bar_base(self.w.0, k as i32, e) } }
    fn handle(&self, k: u64, x: u64) -> bool {
        let e = x as P;
        match k {
            PINNED => { let f = self.pinned_fn.borrow().clone(); f.is_some_and(|f| f(x as i64)) }
            MOVE => self.moved(QMouseEvent(e)),
            LEAVE => { self.hov.set(-1); self.ht.stop(); self.hover_tab.emit(-1); false }
            PRESS => self.press(QMouseEvent(e)),
            RELEASE => {
                self.press_i.set(-1); let ev = QMouseEvent(e); if ev.button() != Mb::MiddleButton { return false; }
                let i = self.w.tabAt(&ev.position().toPoint()); if i >= 0 { self.middle_close.emit(i) } else { self.middle_new.emit(()) } ev.accept(); true
            }
            _ => false,
        }
    }
    fn press(&self, ev: QMouseEvent) -> bool {
        if ev.button() == Mb::MiddleButton { ev.accept(); return true; }   // QTabBar ignoruje środkowy przycisk – wciśnięcie trafiało do paska tytułu (= nowa karta), więc kółko zamykało kartę I otwierało nową
        let i = if ev.button() == Mb::LeftButton { self.w.tabAt(&ev.position().toPoint()) } else { -1 }; self.press_i.set(i); self.grab.set(None);
        if i >= 0 { let r = self.w.tabRect(i); let x = ev.position().x(); self.grab.set(Some((x - r.left() as f64, r.right() as f64 - x))); }   // gdzie chwycono kartę: odstęp kursora od jej lewej i prawej krawędzi
        false
    }
    fn moved(&self, ev: QMouseEvent) -> bool {
        let (pos, g) = (ev.position(), ev.globalPosition()); let (y, left) = (pos.y(), ev.buttons() & Mb::LeftButton != 0);
        if self.press_i.get() >= 0 && left && (y < -28.0 || y > (self.w.height() + 28) as f64) {
            self.press_i.set(-1);   // kończymy wewnętrzne przesuwanie karty, zanim zacznie się przeciąganie
            let r = QMouseEvent::new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(Et::MouseButtonRelease, &pos, &g, Mb::LeftButton, Mb::NoButton, Qt::KeyboardModifier::NoModifier); self.base(RELEASE, r.0); r.delete();
            self.hover_tab.emit(-1); self.drag_out.emit(self.w.currentIndex()); return true;
        }
        let i = self.w.tabAt(&pos.toPoint());
        if i != self.hov.get() { self.hov.set(i); self.hover_tab.emit(-1); if i >= 0 && !left { self.ht.start_i(450); } }
        if let (Some((a, b)), true, true) = (self.grab.get(), self.press_i.get() >= 0, left) {
            // przesuwana karta zostaje w obrębie paska: bez tego Qt rysował ją poza paskiem (znikała przy skrajnej prawej)
            let x = pos.x(); let cx = x.max(a).min((self.w.width() - 1) as f64 - b);
            if cx != x {
                let n = QMouseEvent::new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(ev.type_(), &pf(cx, y), &pf(g.x() + cx - x, g.y()), ev.button(), ev.buttons(), ev.modifiers());
                self.base(MOVE, n.0); n.delete(); return true;
            }
        }
        false
    }
}
impl Default for TabBar { fn default() -> Self { TabBar::new() } }

/// Karta „oderwana” od paska podczas przeciągania: ciemna pigułka z ikoną i tytułem (lekko przechylona, z cieniem),
/// pod nią miniatura strony, jeśli jest. Zwraca (obraz, punkt chwytu).
pub fn tab_ghost(title: &str, icon: &QIcon, thumb: Option<&QPixmap>, dpr: f64) -> (QPixmap, QPoint) {
    const W: f64 = 220.0; const H: f64 = 36.0; const PAD: f64 = 14.0; const TW: f64 = 200.0;
    let f = QFont::new_Font(&QApplication::font()); f.setPixelSize(13); f.setWeight(QFontE::Weight::DemiBold); let fm = QFontMetrics::new(&f);
    let thumb = thumb.filter(|t| !t.isNull()).map(|t| t.scaledToWidth_i_TransformationMode((TW * dpr) as i64, Qt::TransformationMode::SmoothTransformation));
    let th = thumb.as_ref().map_or(0.0, |t| t.height() as f64 / dpr); let extra = if thumb.is_some() { th + 8.0 } else { 0.0 };
    let (cw, ch) = (W + 2.0 * PAD, H + extra + 2.0 * PAD + 6.0);
    let pm = QPixmap::new_i_i((cw * dpr) as i64, (ch * dpr) as i64); pm.setDevicePixelRatio(dpr); pm.fill_Color(&QColor::new_GlobalColor(Qt::GlobalColor::transparent));
    let p = Pt::aa(&pm); p.setRenderHint(QPainterE::RenderHint::SmoothPixmapTransform);
    p.translate_f_f(cw / 2.0, ch / 2.0); p.rotate(-3.0); p.translate_f_f(-cw / 2.0, -ch / 2.0);
    let body = rf(PAD, PAD, W, H); p.no_pen();
    for i in (1..=6).rev() { let i = i as f64; p.setBrush(&QBrush::new_Color(&rgba(0, 0, 0, 16))); p.drawRoundedRect(&body.adjusted(-i, -i + 4.0, i, i + 4.0 + extra), 12.0 + i, 12.0 + i); }   // miękki cień
    if let Some(t) = &thumb {
        let tr = rf(PAD + (W - TW) / 2.0, PAD + H + 8.0, TW, th); let clip = QPainterPath::new(); clip.addRoundedRect(&tr, 10.0, 10.0);
        p.save(); p.setClipPath(&clip); p.drawPixmap_RectF_Pixmap_RectF(&tr, t, &QRectF::new_Rect(&t.rect())); p.restore();
        p.setPen_Pen(&pen(&rgba(255, 255, 255, 40), 1.0)); crate::ext::no_brush(&p); p.drawRoundedRect(&tr, 10.0, 10.0);
    }
    p.setPen_Pen(&pen(&col("#3a3a3a"), 1.0)); p.brush("#262626"); p.drawRoundedRect(&body, 11.0, 11.0);
    icon.paint(&p, &QRect::new_i_i_i_i((PAD + 12.0) as i64, (PAD + (H - 16.0) / 2.0) as i64, 16, 16));
    p.setFont(&f); p.pen("#f0f0f0");
    p.drawText_RectF_i_s(&rf(PAD + 38.0, PAD, W - 50.0, H), Al::AlignVCenter | Al::AlignLeft, &fm.elidedText(title, Qt::TextElideMode::ElideRight, W as i64 - 52));
    drop(p); (pm, QPoint::new_i_i((PAD + 40.0) as i64, (PAD + H / 2.0) as i64))
}
