//! „Rok w Lunie”: pokaz slajdów z podsumowaniem roku albo miesiąca i plakat do zapisania. Slajdy rysuje yearart.rs.
use crate::{hooks::*, kit::save_file, yearart::*};
use luna_base::{Period, today, year_log};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, OnceCell, RefCell}, rc::Rc, time::Instant};

const NEXT_MS: f64 = 8000.0; const KEY_LEFT: i64 = 0x01000012; const KEY_RIGHT: i64 = 0x01000014; const KEY_SPACE: i64 = 0x20;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit { None, Close, Pause, Period, Save, Prev, Next, SavePoster, CopyPoster, Again }

class! {
    /// Pokaz na całe okno Luny: karta 9:16 na przyciemnionym tle.
    pub struct YearStory(QWidget) { over: QWidget, b: Br, show: RefCell<Rc<Show>>, i: Cell<usize>, from: Cell<Option<usize>>, ms: Cell<f64>, last: Cell<Option<Instant>>, paused: Cell<bool>, hot: Cell<Hit>, snap: RefCell<Option<QPixmap>>, still: RefCell<Option<QPixmap>>, t: QTimer, back: Cell<QWidget>, on_close: OnceCell<Rc<dyn Fn()>> }
}
/// Okresy, dla których są dane (najpierw najnowszy rok).
pub fn year_periods(b: &Br) -> Vec<Period> { year_log().periods(&b.store().settings.get("days").d()) }
impl YearStory {
    /// None – nie ma jeszcze żadnych danych. Pokaz usuwa się sam po zamknięciu.
    pub fn open(b: &Br, period: Option<Period>) -> Option<YearStory> {
        let ps = year_periods(b); let p = period.filter(|p| ps.contains(p)).or(ps.first().copied())?; let over = b.window(); let w = sub_widget("YearStory", over); w.setObjectName(b"lunayear"); w.setMouseTracking(true); w.setFocusPolicy(11); let t = QTimer::new_Object(w); t.setTimerType(0);
        let me = YearStory::make(w, over, b.clone(), RefCell::new(Rc::new(Show::new(b, p))), Cell::new(0), Cell::new(None), Cell::new(0.0), Cell::new(None), Cell::new(false), Cell::new(Hit::None), RefCell::new(None), RefCell::new(None), t, Cell::new(crate::locker::focus_in(&over)), OnceCell::new());
        { let pm = over.grab(); let q = Pt::on(&pm); q.no_pen(); q.setBrush(&QBrush::new_Color(&rgba(4, 4, 5, 224))); q.drawRect(&rf(0.0, 0.0, over.width() as f64, over.height() as f64)); drop(q); *me.snap.borrow_mut() = Some(pm); }
        w.set_paintEvent(bind!(me, |_e| me.paint())); t.on_timeout(bind!(me, | | me.tick())); { let m = me.clone(); w.set_eventFilter(bind!(m => false, |o, e| { if o.0 == m.over.0 && e.type_() == QEventE::Type::Resize { *m.snap.borrow_mut() = None; *m.still.borrow_mut() = None; m.w.setGeometry(&m.over.rect()); m.w.raise_(); m.w.update(); } false })); } over.installEventFilter(w);
        w.set_mouseMoveEvent(bind!(me, |e| { let p = e.position(); let h = me.hit(p.x(), p.y()); if h != me.hot.replace(h) { if h == Hit::None { me.w.unsetCursor(); } else { hand(&me.w); } me.w.update(); } }));
        w.set_mousePressEvent(bind!(me, |e| { let p = e.position(); if e.button() == Qt::MouseButton::LeftButton { me.act(me.hit(p.x(), p.y())); } })); w.set_wheelEvent(|e| e.accept());
        w.set_keyPressEvent(bind!(me, |e| match e.key() { Qt::Key::Key_Escape => me.act(Hit::Close), KEY_RIGHT | Qt::Key::Key_Down | Qt::Key::Key_Return | Qt::Key::Key_Enter => me.act(Hit::Next), KEY_LEFT | Qt::Key::Key_Up => me.act(Hit::Prev), KEY_SPACE => me.act(Hit::Pause), _ => {} }));
        w.setGeometry(&over.rect()); w.show(); w.raise_(); w.setFocus(); me.go(0, false); Some(me)
    }
    pub fn slide(&self) -> usize { self.i.get() }
    pub fn count(&self) -> usize { self.show.borrow().slides.len() }
    /// Slajd `i`; `soft` – z przejściem od poprzedniego.
    pub fn go(&self, i: usize, soft: bool) {
        let n = self.count(); let i = i.min(n.saturating_sub(1)); let anim = window_anims(); self.from.set((soft && anim).then_some(self.i.get()).filter(|f| *f != i)); self.i.set(i); *self.still.borrow_mut() = None; self.ms.set(if anim { 0.0 } else { MOVE_MS }); self.last.set(Some(Instant::now())); self.t.start_i(if anim { 16 } else { 80 }); self.w.update();
    }
    /// Od razu gotowy obraz slajdu (testy i zrzuty).
    #[doc(hidden)] pub fn settle(&self) { self.ms.set(MOVE_MS); self.paused.set(true); self.from.set(None); self.w.update(); }
    #[doc(hidden)] pub fn test_images(&self) -> (QPixmap, QPixmap) { let s = self.show.borrow().clone(); (slide_image(&s, self.i.get()), poster_image(&s)) }
    fn moving(&self) -> bool { self.ms.get() < MOVE_MS }
    fn tick(&self) {
        let dt = self.last.replace(Some(Instant::now())).map_or(16.0, |t| t.elapsed().as_secs_f64() * 1000.0).min(120.0); let was = self.moving(); if self.paused.get() && !was { return; } if !was && !self.w.window().isActiveWindow() { return; }   // Luna w tle: pokaz czeka
        self.ms.set(self.ms.get() + dt); if was { self.w.update(); if !self.moving() { self.t.start_i(50); let me = self.clone(); single_shot(120, move || if alive(me.w.0) { let (_, _, w, _) = me.card(); let s = me.show.borrow().clone(); warm(&s, me.i.get(), w / W * me.w.dpr()); }); } return; }
        if self.ms.get() >= NEXT_MS { if self.i.get() + 1 < self.count() && window_anims() { return self.go(self.i.get() + 1, true); } self.t.stop(); } let (x, y, w, _) = self.card(); self.w.update_i_i_i_i(x as i64, y as i64, w as i64, (w * 0.04) as i64);
    }
    /// Karta 9:16 pośrodku okna.
    fn card(&self) -> (f64, f64, f64, f64) { let (w, h) = (self.w.width() as f64, self.w.height() as f64); let ch = (h - 36.0).min(1080.0).min((w - 24.0) * H / W).max(200.0); let cw = ch * W / H; (((w - cw) / 2.0).round(), ((h - ch) / 2.0).round(), cw.round(), ch.round()) }
    fn kind(&self) -> Slide { self.show.borrow().slides.get(self.i.get()).copied().unwrap_or(Slide::Poster) }
    fn arrows(&self) -> [(f64, f64); 2] { let (x, y, w, h) = self.card(); [(x - 44.0, y + h / 2.0), (x + w + 44.0, y + h / 2.0)] }
    fn hit(&self, px: f64, py: f64) -> Hit {
        let (x, y, w, h) = self.card(); let k = w / W; let v = ((px - x) / k, (py - y) / k); let near = |c: (f64, f64), r: f64| (v.0 - c.0).abs() <= r && (v.1 - c.1).abs() <= r;
        for (i, a) in self.arrows().iter().enumerate() { if (px - a.0).abs() < 26.0 && (py - a.1).abs() < 34.0 && a.0 > 22.0 { return if i == 0 { if self.i.get() > 0 { Hit::Prev } else { Hit::None } } else if self.i.get() + 1 < self.count() { Hit::Next } else { Hit::None }; } }
        if px < x || py < y || px > x + w || py > y + h { return Hit::None; } if near(CLOSE, 44.0) { return Hit::Close; } if near(PAUSE, 44.0) { return Hit::Pause; } if v.1 > 52.0 && v.1 < 128.0 && v.0 < 640.0 { return Hit::Period; } let kind = self.kind();
        if kind == Slide::Poster { for (r, h) in POSTER_BTNS.iter().zip([Hit::SavePoster, Hit::CopyPoster, Hit::Again]) { if v.0 >= r.0 && v.0 <= r.0 + r.2 && v.1 >= r.1 && v.1 <= r.1 + r.3 { return h; } } return Hit::None; }
        if kind.shareable() && near(SAVE, 52.0) { return Hit::Save; } if v.0 < W * 0.34 { if self.i.get() > 0 { Hit::Prev } else { Hit::None } } else if self.i.get() + 1 < self.count() { Hit::Next } else { Hit::None }
    }
    fn act(&self, h: Hit) {
        match h {
            Hit::None => {} Hit::Close => self.close(), Hit::Pause => { self.paused.set(!self.paused.get()); self.w.update(); } Hit::Next => if self.i.get() + 1 < self.count() { self.go(self.i.get() + 1, true); }, Hit::Prev => if self.i.get() > 0 { self.go(self.i.get() - 1, true); }, Hit::Again => self.go(0, true),
            Hit::Period => self.choose(), Hit::Save => { let s = self.show.borrow().clone(); self.save(&slide_image(&s, self.i.get()), "slajd"); } Hit::SavePoster => { let s = self.show.borrow().clone(); self.save(&poster_image(&s), "plakat"); }
            Hit::CopyPoster => { let s = self.show.borrow().clone(); QGuiApplication::clipboard().setPixmap(&poster_image(&s)); self.b.notice().info("Plakat skopiowany – wklej go w wiadomości albo dokumencie.", 3500, "copy"); self.paused.set(true); }
        }
    }
    fn save(&self, pm: &QPixmap, what: &str) {
        let was = self.paused.replace(true); let p = self.show.borrow().p; let name = if p.month == 0 { format!("Luna-{what}-{}.png", p.year) } else { format!("Luna-{what}-{}-{:02}.png", p.year, p.month) };
        if let Some(f) = save_file(&self.w, "Zapisz obraz", &in_downloads(&name), "Obraz PNG (*.png)") { if pm.save_s_s(&f, "PNG") { self.b.notice().info("Obraz zapisany.", 3500, "save"); } else { self.b.notice().info("Nie udało się zapisać obrazu w tym miejscu.", 4500, "save"); } } if alive(self.w.0) { self.paused.set(was); self.w.setFocus(); }
    }
    /// Menu z latami i miesiącami, z których są dane.
    fn choose(&self) {
        let was = self.paused.replace(true); let m = QMenu::new_Widget(self.w); let cur = self.show.borrow().p; let me = self.clone();
        for p in year_periods(&self.b) { let a = m.addAction(&if p.month == 0 { format!("Cały rok {}", p.year) } else { format!("{} {}", big(MONTHS[p.month as usize - 1]), p.year) }); a.setCheckable(true); a.setChecked(p == cur); a.on_triggered(bind!(me, |_c| { *me.show.borrow_mut() = Rc::new(Show::new(&me.b, p)); me.go(0, false); })); }
        m.addSeparator(); let me2 = self.clone(); m.addAction_Icon_s(&glyph("trash"), "Usuń dane podsumowania…").on_triggered(bind!(me2, |_c| me2.wipe()));
        let (x, y, w, _) = self.card(); m.exec_Point(&self.w.mapToGlobal(&QPoint::new_i_i((x + 40.0 * w / W) as i64, (y + 132.0 * w / W) as i64))); m.deleteLater(); if alive(self.w.0) { self.paused.set(was); }
    }
    fn wipe(&self) {
        if luna_confirm(self.w, "Usunąć dane podsumowania?", "Znikną policzone minuty, pory dnia, domeny, wyszukiwania i pobrania. Historia, zakładki i sam licznik otwartych stron w kolejnych dniach zostają. Tej operacji nie można cofnąć.", "Usuń", "trash") { year_log().clear(); self.close(); self.b.notice().info("Dane podsumowania usunięte.", 3500, "trash"); }
    }
    pub fn close(&self) { self.t.stop(); let b = self.back.get(); self.w.hide(); self.w.deleteLater(); if alive(b.0) { b.setFocus(); } }

    fn paint(&self) {
        let p = Pt::aa(&self.w); let (ww, wh) = (self.w.width() as f64, self.w.height() as f64); p.no_pen(); match &*self.snap.borrow() { Some(s) => p.drawPixmap_i_i_Pixmap(0, 0, s), None => { p.brush("#050506"); p.drawRect(&rf(0.0, 0.0, ww, wh)); } }
        let (x, y, w, h) = self.card(); let (k, dpr) = (w / W, self.w.dpr()); let show = self.show.borrow().clone(); let i = self.i.get(); let clip = QPainterPath::new(); clip.addRoundedRect(&rf(x, y, w, h), 20.0, 20.0);
        if self.moving() { p.save(); p.setClipPath(&clip); p.translate(&pf(x, y)); p.scale(k, k); scene(&p, k * dpr, &show, i, self.from.get(), self.ms.get()); p.restore(); }
        else {
            if self.still.borrow().is_none() { let pm = clear_pixmap((w * dpr).round() as i64, (h * dpr).round() as i64); let q = Pt::aa(&pm); let c = QPainterPath::new(); c.addRoundedRect(&rf(0.0, 0.0, w * dpr, h * dpr), 20.0 * dpr, 20.0 * dpr); q.setClipPath(&c); q.scale(k * dpr, k * dpr); scene(&q, k * dpr, &show, i, None, MOVE_MS); drop(q); *self.still.borrow_mut() = Some(pm); }
            if let Some(pm) = &*self.still.borrow() { p.drawPixmap_RectF_Pixmap_RectF(&rf(x, y, w, h), pm, &QRectF::new_Rect(&pm.rect())); }
        }
        p.setPen_Pen(&pen(&rgba(255, 255, 255, 22), 1.0)); p.brush("transparent"); p.drawRoundedRect(&rf(x + 0.5, y + 0.5, w - 1.0, h - 1.0), 20.0, 20.0);
        p.save(); p.translate(&pf(x, y)); p.scale(k, k); let hot = self.hot.get(); let n = show.slides.len(); let (gap, bw) = (9.0, (W - 96.0 - 9.0 * (n as f64 - 1.0)) / n as f64); p.no_pen();
        for j in 0..n { let bx = 48.0 + j as f64 * (bw + gap); p.setBrush(&QBrush::new_Color(&rgba(255, 255, 255, 46))); p.drawRoundedRect(&rf(bx, 30.0, bw, 6.0), 3.0, 3.0); let f = if j < i { 1.0 } else if j == i { (self.ms.get() / NEXT_MS).min(1.0) } else { 0.0 }; let f = if j == i && !window_anims() { 1.0 } else { f }; if f > 0.02 { p.brush("#efe9d8"); p.drawRoundedRect(&rf(bx, 30.0, (bw * f).max(6.0), 6.0), 3.0, 3.0); } }
        let ink = |h: Hit| if hot == h { "#ffffff" } else { "#a9a9b0" }; font(&p, 30.0, 500, false); p.pen(ink(Hit::Period)); let name = show.title(); p.drawText_RectF_i_s(&rf(48.0, 62.0, 600.0, 56.0), 0x81, &name); let tw = p.fontMetrics().horizontalAdvance(&name) as f64;
        p.setPen_Pen(&round_pen(&col(ink(Hit::Period)), 3.4)); p.brush("transparent"); p.polyline(&[(48.0 + tw + 18.0, 86.0), (48.0 + tw + 27.0, 95.0), (48.0 + tw + 36.0, 86.0)]);
        let cross = |c: (f64, f64), r: f64| { p.polyline(&[(c.0 - r, c.1 - r), (c.0 + r, c.1 + r)]); p.polyline(&[(c.0 + r, c.1 - r), (c.0 - r, c.1 + r)]); }; p.setPen_Pen(&round_pen(&col(ink(Hit::Close)), 4.4)); cross(CLOSE, 13.0);
        p.setPen_Pen(&round_pen(&col(ink(Hit::Pause)), 4.8)); if self.paused.get() { p.brush(ink(Hit::Pause)); p.polygon(&[(PAUSE.0 - 8.0, PAUSE.1 - 13.0), (PAUSE.0 + 13.0, PAUSE.1), (PAUSE.0 - 8.0, PAUSE.1 + 13.0)]); } else { for d in [-7.0, 7.0] { p.polyline(&[(PAUSE.0 + d, PAUSE.1 - 13.0), (PAUSE.0 + d, PAUSE.1 + 13.0)]); } }
        let kind = self.kind(); if kind.shareable() && kind != Slide::Poster && !self.moving() { let on = hot == Hit::Save; p.no_pen(); p.setBrush(&QBrush::new_Color(&if on { rgba(70, 70, 76, 240) } else { rgba(34, 34, 38, 225) })); p.drawEllipse_PointF_f_f(&pf(SAVE.0, SAVE.1), 42.0, 42.0); let (cx, cy) = SAVE; p.setPen_Pen(&round_pen(&col(if on { "#ffffff" } else { "#c9c9ce" }), 4.2)); p.brush("transparent"); p.polyline(&[(cx, cy - 17.0), (cx, cy + 8.0)]); p.polyline(&[(cx - 10.0, cy - 2.0), (cx, cy + 8.0), (cx + 10.0, cy - 2.0)]); p.polyline(&[(cx - 17.0, cy + 9.0), (cx - 17.0, cy + 18.0), (cx + 17.0, cy + 18.0), (cx + 17.0, cy + 9.0)]); }
        if kind == Slide::Poster && !self.moving() { for (j, (r, (t, h))) in POSTER_BTNS.iter().zip([("Zapisz plakat", Hit::SavePoster), ("Kopiuj", Hit::CopyPoster), ("Od początku", Hit::Again)]).enumerate() { let on = hot == h; p.no_pen(); p.brush(match (j, on) { (0, false) => "#ececec", (0, true) => "#ffffff", (_, true) => "#34343a", _ => "#232327" }); p.drawRoundedRect(&rf(r.0, r.1, r.2, r.3), 30.0, 30.0); font(&p, 34.0, 600, false); p.pen(if j == 0 { "#101012" } else { "#e6e6ea" }); p.drawText_RectF_i_s(&rf(r.0, r.1, r.2, r.3), 0x84, t); } }
        p.restore(); for (j, a) in self.arrows().iter().enumerate() { let (h, there) = if j == 0 { (Hit::Prev, i > 0) } else { (Hit::Next, i + 1 < n) }; if !there || a.0 <= 22.0 { continue; } let d = if j == 0 { 1.0 } else { -1.0 }; p.setPen_Pen(&round_pen(&col(if hot == h { "#ffffff" } else { "#77777d" }), 2.2)); p.brush("transparent"); p.polyline(&[(a.0 + 5.0 * d, a.1 - 10.0), (a.0 - 5.0 * d, a.1), (a.0 + 5.0 * d, a.1 + 10.0)]); }
    }
}
/// Czy przypomnieć o gotowym podsumowaniu roku (raz na rok, od 27 grudnia do końca stycznia).
pub fn year_notice(b: &Br) -> Option<i64> {
    let y = luna_base::year_ready(std::time::SystemTime::now())?; let s = b.store(); if s.settings.get("year_told").i() >= y { return None; } let days = s.settings.get("days").d(); let r = year_log().recap(&days, Period { year: y, month: 0 }); if r.days.len() < 7 || today() < 0 { return None; } Some(y)
}
