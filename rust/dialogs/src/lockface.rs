//! Tarcza blokady: zaćmiony Księżyc i wpisywanie PIN-u, kolejności faz albo kodu awaryjnego. Ta sama na ekranie blokady i w ustawieniach.
//! Rysowana w całości tutaj – klikalne miejsca zapisuje malowanie, a obsługuje mysz i klawiatura.
use luna_core::{qt::*, *};
use luna_secure::lock::{MOON_LEN, PIN_LEN, Way};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, f64::consts::PI, rc::Rc};
use Qt::Key as K;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit { Key(char), Back, Go, Way(Way), Lost }
const CENTER: i64 = 0x84; const STRONG_FOCUS: i64 = 11; const BACKSPACE: i64 = 0x0100_0003; const KEY_V: i64 = 0x56;
const LIT: &str = "#efe9d8";
pub fn way_name(w: Way) -> &'static str { match w { Way::Pin => "PIN", Way::Moon => "Fazy Księżyca", Way::Hello => "Windows Hello", Way::Code => "Kod awaryjny" } }

class! {
    pub struct LockFace(QWidget) {
        pub way: Cell<Way>, /** Sposoby do przełączania na dole. */ pub ways: RefCell<Vec<Way>>, /** Odnośnik „Nie pamiętam”. */ pub lost: Cell<bool>,
        /** Długość, po której wpis sprawdza się sam (0 – przyciskiem „Dalej”). */ pub want: Cell<usize>,
        title: RefCell<String>, sub: RefCell<String>, err: RefCell<String>, typed: RefCell<String>, /** Liczenie skrótu albo okienko Windows. */ pub busy: Cell<bool>, /** Przerwa po nieudanych próbach. */ pub paused: Cell<bool>,
        /** Położenie cienia: 0 – pełne zaćmienie, ±1 – odsłonięty. */ shade: Cell<f64>, angle: Cell<f64>, shake: Cell<f64>, /** Przezroczystość całości. */ pub alpha: Cell<f64>, /** Tło na cały widżet (ekran blokady). */ pub solid: Cell<bool>, /** Odblokowana: zostaje sam Księżyc i tytuł. */ pub done: Cell<bool>,
        hits: RefCell<Vec<(f64, f64, f64, f64, Hit)>>, hot: Cell<Option<Hit>>, down: Cell<Option<Hit>>,
        pub entered: Signal<String>, pub hello: Signal, pub way_picked: Signal<Way>, pub forgot: Signal
    }
}
thread_local! { static LAST: RefCell<Vec<W<LockFace>>> = const { RefCell::new(vec![]) }; }
/// Testy: ostatnio pokazana tarcza.
#[doc(hidden)] pub fn test_lock_face() -> Option<LockFace> { LAST.with(|l| { let mut l = l.borrow_mut(); l.retain(|w| w.up().is_some()); l.iter().rev().filter_map(|w| w.up()).find(|f| f.w.isVisible()) }) }
impl LockFace {
    pub fn new(parent: impl Ptr<QWidget>, way: Way) -> LockFace {
        let w = sub_widget("LockFace", QWidget(parent.p())); w.setMouseTracking(true); w.setFocusPolicy(STRONG_FOCUS);
        let me = LockFace::make(w, Cell::new(way), RefCell::default(), Cell::new(false), Cell::new(0), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), Cell::new(false), Cell::new(false), Cell::new(0.0), Cell::new(180.0), Cell::new(0.0),
            Cell::new(1.0), Cell::new(false), Cell::new(false), RefCell::default(), Cell::new(None), Cell::new(None), Signal::new(), Signal::new(), Signal::new(), Signal::new());
        LAST.with(|l| l.borrow_mut().push(me.weak())); w.set_paintEvent(bind!(me, |_e| me.paint()));
        w.set_mouseMoveEvent(bind!(me, |e| { let h = me.at(e.position().x(), e.position().y()); if h != me.hot.replace(h) { if h.is_some() { me.w.setCursor(&cursor(Qt::CursorShape::PointingHandCursor)); } else { me.w.unsetCursor(); } me.w.update(); } }));
        w.set_leaveEvent(bind!(me, |_e| if me.hot.replace(None).is_some() { me.w.update(); }));
        w.set_mousePressEvent(bind!(me, |e| { me.w.setFocus(); if e.button() != Qt::MouseButton::LeftButton { return; } let h = me.at(e.position().x(), e.position().y()); me.down.set(h); if h.is_none() && me.solid.get() { me.w.window().system_move(); } me.w.update(); }));
        w.set_mouseReleaseEvent(bind!(me, |e| { let h = me.at(e.position().x(), e.position().y()); if let Some(d) = me.down.replace(None) && h == Some(d) { me.press(d); } me.w.update(); }));
        w.set_mouseDoubleClickEvent(bind!(me, |e| { let h = me.at(e.position().x(), e.position().y()); me.down.set(h); me.w.update(); }));   // szybkie klikanie tej samej cyfry
        w.set_keyPressEvent(bind!(me, |e| me.key(&e))); me
    }
    pub fn set_text(&self, title: &str, sub: &str) { *self.title.borrow_mut() = title.into(); *self.sub.borrow_mut() = sub.into(); self.w.update(); }
    pub fn set_error(&self, t: &str) { *self.err.borrow_mut() = t.into(); self.w.update(); }
    pub fn typed(&self) -> String { self.typed.borrow().clone() }
    pub fn clear(&self) { self.typed.borrow_mut().clear(); self.w.update(); }
    pub fn set_way(&self, w: Way) { self.way.set(w); self.clear(); self.set_error(""); if w == Way::Moon { self.turn(180.0); } self.w.update(); }
    fn blocked(&self) -> bool { self.busy.get() || self.paused.get() }
    fn max(&self) -> usize { match self.way.get() { Way::Pin => PIN_LEN.1, Way::Moon => MOON_LEN.1, Way::Code => 16, Way::Hello => 0 } }
    fn min(&self) -> usize { match self.way.get() { Way::Pin => PIN_LEN.0, Way::Moon => MOON_LEN.0, Way::Code => 16, Way::Hello => 0 } }

    // --- wpisywanie ---
    fn at(&self, x: f64, y: f64) -> Option<Hit> { self.hits.borrow().iter().rev().find(|h| x >= h.0 && x < h.0 + h.2 && y >= h.1 && y < h.1 + h.3).map(|h| h.4) }
    fn press(&self, h: Hit) {
        match h {
            Hit::Way(w) => self.way_picked.emit(w), Hit::Lost => self.forgot.emit(()), _ if self.blocked() => {}
            Hit::Key(c) => self.put(c), Hit::Back => { self.typed.borrow_mut().pop(); if self.way.get() == Way::Moon { let a = self.typed.borrow().chars().last().map_or(180.0, phase_of); self.turn(a); } self.w.update(); }
            Hit::Go => if self.way.get() == Way::Hello { self.hello.emit(()) } else if self.typed.borrow().len() >= self.min() { let t = self.typed(); self.entered.emit(t); },
        }
    }
    fn put(&self, c: char) {
        if self.typed.borrow().len() >= self.max() { return; } self.set_error(""); self.typed.borrow_mut().push(c); if self.way.get() == Way::Moon { self.turn(phase_of(c)); } self.w.update();
        let n = self.typed.borrow().len(); if n == self.want.get() || self.way.get() == Way::Code && n == 16 { let t = self.typed(); self.entered.emit(t); }
    }
    fn key(&self, e: &QKeyEvent) {
        let k = e.key(); if k == BACKSPACE { return self.press(Hit::Back); } if k == K::Key_Return || k == K::Key_Enter { return self.press(Hit::Go); }
        if k == K::Key_Escape { if self.typed.borrow().is_empty() { return self.w.base_keyPressEvent(e); } self.clear(); if self.way.get() == Way::Moon { self.turn(180.0); } return; }
        if self.blocked() { return; }
        if self.way.get() == Way::Code && k == KEY_V && e.modifiers() & Qt::KeyboardModifier::ControlModifier != 0 { for c in QGuiApplication::clipboard().text().chars().filter(char::is_ascii_alphanumeric).take(16) { self.put(c.to_ascii_uppercase()); } return; }
        for c in e.text().chars() { match self.way.get() { Way::Pin if c.is_ascii_digit() => self.put(c), Way::Moon if ('1'..='8').contains(&c) => self.put(c), Way::Code if c.is_ascii_alphanumeric() => self.put(c.to_ascii_uppercase()), _ => {} } }
    }

    // --- ruch ---
    fn run(&self, name: &'static str, ms: i64, f: impl Fn(&LockFace, f64) + 'static, done: Option<Rc<dyn Fn()>>) {
        if let Some(t) = get_attr::<Tween>(&self.w, name) { t.stop(false); } let me = self.weak();
        let t = Tween::new(&self.w, move |k| if let Some(m) = me.up() { f(&m, k); m.w.update(); }, ms, done); set_attr(&self.w, name, t.clone()); t.start();
    }
    /// Cień: 1 – poza tarczą po prawej, 0 – pełne zaćmienie, −1 – zsunięty w lewo.
    pub fn slide(&self, to: f64, ms: i64, done: Option<Rc<dyn Fn()>>) { let from = self.shade.get(); self.run("_cien", ms, move |m, k| m.shade.set(from + (to - from) * k), done); }
    pub fn set_shade(&self, v: f64) { self.shade.set(v); self.w.update(); }
    pub fn fade(&self, to: f64, ms: i64, done: Option<Rc<dyn Fn()>>) { let from = self.alpha.get(); self.run("_krycie", ms, move |m, k| m.alpha.set(from + (to - from) * k), done); }
    fn turn(&self, to: f64) { let from = self.angle.get(); let by = (to - from).rem_euclid(360.0); self.run("_faza", 260, move |m, k| m.angle.set(if k >= 1.0 { to } else { ((from + by * k) / 5.0).round() * 5.0 }), None); }
    /// Zły wpis: tarcza drży, wpis znika.
    pub fn refuse(&self, text: &str) { self.clear(); self.set_error(text); self.turn(180.0); self.run("_drzenie", 420, |m, k| m.shake.set((k * PI * 6.0).sin() * 9.0 * (1.0 - k)), None); }

    // --- rysowanie ---
    fn paint(&self) {
        let p = Pt::aa(&self.w); let (w, h) = (self.w.width() as f64, self.w.height() as f64); let a = self.alpha.get(); p.setOpacity(a);
        if self.solid.get() { p.no_pen(); p.setBrush(&brush("#050506")); p.drawRoundedRect(&rf(0.0, 0.0, w, h), 11.0, 11.0); }
        let mut hits = vec![]; let way = self.way.get(); let dpr = self.w.dpr(); let mid = w / 2.0;
        if w < 200.0 || h < 150.0 { self.moon(&p, mid, h / 2.0, w.min(h) * 0.5, 180.0, dpr); *self.hits.borrow_mut() = hits; return; }
        if self.done.get() { let d = (w.min(h) * 0.5).min(190.0); self.moon(&p, mid, h / 2.0 - 34.0, d, 180.0, dpr); let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(20); f.setWeight(600); p.setFont(&f); p.pen("#f1f1f1"); p.drawText_RectF_i_s(&rf(0.0, h / 2.0 + d / 2.0 - 12.0, w, 32.0), CENTER, &self.title.borrow()); return self.hits.borrow_mut().clear(); }
        let keys = way == Way::Pin && h >= 430.0 && w >= 250.0; let ring = way == Way::Moon && w >= 250.0 && h >= 380.0;
        // wysokości w skali 1; przy małym oknie wszystko się zmniejsza
        let (disc, body) = match way { Way::Pin if keys => (132.0, 292.0), Way::Moon if ring => (366.0, 0.0), Way::Hello => (190.0, 62.0), Way::Code => (150.0, 66.0), _ => (120.0, 0.0) };
        let picks = self.want.get() == 0 && matches!(way, Way::Pin | Way::Moon); let need = disc + 24.0 + 30.0 + 22.0 + if matches!(way, Way::Pin | Way::Moon) { 40.0 } else { 14.0 } + body + if picks { 54.0 } else { 0.0 };
        let foot = if self.ways.borrow().len() > 1 || self.lost.get() || way == Way::Code && !self.ways.borrow().is_empty() { 52.0 } else { 0.0 }; let k = ((h - foot - 30.0) / need).min((w - 24.0) / 390.0).clamp(0.45, 1.0);
        let mut y = ((h - foot - need * k) / 2.0).max(12.0); let dx = self.shake.get();
        let font = |px: f64, weight: i64| { let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(px.round().max(9.0) as i64); f.setWeight(weight); p.setFont(&f); };
        let text = |t: &str, y: f64, px: f64, weight: i64, c: &str| { font(px, weight); p.pen(c); p.drawText_RectF_i_s(&rf(8.0, y, w - 16.0, px * 1.5), CENTER, t); };

        if ring { self.ring(&p, mid + dx, y + disc * k / 2.0, k, dpr, &mut hits); } else { self.moon(&p, mid, y + disc * k / 2.0, disc * k * 0.94, 180.0, dpr); }
        y += (disc + 24.0) * k; let tk = k.max(0.8); text(&self.title.borrow(), y, 19.0 * tk, 600, "#f1f1f1"); y += 30.0 * tk;
        let err = self.err.borrow(); if err.is_empty() { text(&self.sub.borrow(), y, 13.0 * tk, 400, "#8d8d93"); } else { text(&err, y, 13.0 * tk, 500, "#e9a08f"); } y += 22.0 * tk;
        if matches!(way, Way::Pin | Way::Moon) {
            let (n, have) = (if self.want.get() > 0 { self.want.get() } else { self.typed.borrow().len().max(self.min()) }, self.typed.borrow().len()); let gap = 22.0 * k; let x0 = mid + dx - gap * (n as f64 - 1.0) / 2.0; let cy = y + 18.0 * k;
            for i in 0..n { let c = pf(x0 + gap * i as f64, cy); if i < have { p.no_pen(); p.brush(LIT); p.drawEllipse_PointF_f_f(&c, 5.2 * k, 5.2 * k); } else { p.setPen_Pen(&pen(&col("#4a4a50"), 1.4)); p.brush("transparent"); p.drawEllipse_PointF_f_f(&c, 4.6 * k, 4.6 * k); } }
            y += 40.0 * k;
        }
        if keys { self.keypad(&p, mid + dx, y, k, &mut hits, &font); y += body * k; }
        let on = self.typed.borrow().len() >= self.min(); let pill = |p: &Pt, cx: f64, y: f64, t: &str, on: bool, hits: &mut Vec<(f64, f64, f64, f64, Hit)>| {
            font(14.0, 600); let bw = p.fontMetrics().horizontalAdvance(t) as f64 + 44.0; let hot = on && self.hot.get() == Some(Hit::Go); p.no_pen(); p.brush(if !on { "#1b1b1e" } else if hot { "#ffffff" } else { "#ececec" }); p.drawRoundedRect(&rf(cx - bw / 2.0, y, bw, 40.0), 12.0, 12.0);
            p.pen(if on { "#111111" } else { "#66666c" }); p.drawText_RectF_i_s(&rf(cx - bw / 2.0, y, bw, 40.0), CENTER, t); if on { hits.push((cx - bw / 2.0, y, bw, 40.0, Hit::Go)); }
        };
        if picks { pill(&p, mid, y + 6.0, "Dalej", on, &mut hits); }
        match way {
            Way::Hello => pill(&p, mid, y + 14.0 * k, if self.busy.get() { "Czekam na Windows…" } else { "Odblokuj" }, !self.blocked(), &mut hits),
            Way::Code => {
                let t = self.typed.borrow(); let bw = (330.0f64).min(w - 24.0); let r = rf(mid + dx - bw / 2.0, y + 10.0 * k, bw, 46.0); p.setPen_Pen(&pen(&col("#34343a"), 1.0)); p.brush("#0d0d0f"); p.drawRoundedRect(&r, 12.0, 12.0);
                let s: String = (0..16).map(|i| format!("{}{}", t.chars().nth(i).unwrap_or('·'), if i % 4 == 3 && i < 15 { "  " } else { "" })).collect(); font((bw / 330.0 * 17.0).min(17.0), 500); p.pen(if t.is_empty() { "#5a5a60" } else { "#f1f1f1" }); p.drawText_RectF_i_s(&r, CENTER, &s);
            }
            _ => {}
        }
        drop(err); self.links(&p, mid, h - foot + 8.0, foot, &mut hits, &font); *self.hits.borrow_mut() = hits;
    }
    /// Księżyc i cień Ziemi nasuwający się z boku.
    fn moon(&self, p: &Pt, cx: f64, cy: f64, d: f64, angle: f64, dpr: f64) {
        let s = self.shade.get(); let glow = s.abs(); draw_disc(p, (cx, cy), d, angle, dpr, glow > 0.5); if glow >= 1.0 { return; }
        let r = d / 2.0; let disc = QPainterPath::new(); disc.addEllipse(&rf(cx - r - 0.6, cy - r - 0.6, d + 1.2, d + 1.2)); let q = d * 1.06; let x = cx + s * d * 1.05; let shadow = QPainterPath::new(); shadow.addEllipse(&rf(x - q / 2.0, cy - q / 2.0, q, q));
        let part = if s == 0.0 { disc } else { disc.subtracted(&disc.subtracted(&shadow)) };
        let g = QRadialGradient::new_PointF_f(&pf(x - r * 0.25, cy - r * 0.3), d * 0.82); g.setColorAt(0.0, &rgba(0x16, 0x08, 0x04, 244)); g.setColorAt(0.5, &rgba(0x3e, 0x17, 0x0b, 236)); g.setColorAt(0.85, &rgba(0x8a, 0x3b, 0x1e, 222)); g.setColorAt(1.0, &rgba(0xb8, 0x5c, 0x34, 206)); p.no_pen(); p.setBrush(&grad(&g)); p.drawPath(&part);
    }
    fn keypad(&self, p: &Pt, mid: f64, top: f64, k: f64, hits: &mut Vec<(f64, f64, f64, f64, Hit)>, font: &dyn Fn(f64, i64)) {
        let (d, gx, gy) = (58.0 * k, 78.0 * k, 70.0 * k); let off = self.blocked();
        for (i, c) in "123456789 0<".chars().enumerate() {
            if c == ' ' { continue; } let (cx, cy) = (mid + (i % 3) as f64 * gx - gx, top + d / 2.0 + 6.0 * k + (i / 3) as f64 * gy); let hit = if c == '<' { Hit::Back } else { Hit::Key(c) };
            let (hot, down) = (!off && self.hot.get() == Some(hit), !off && self.down.get() == Some(hit) && self.hot.get() == Some(hit)); p.no_pen();
            if c != '<' || hot { p.brush(if down { "#34343a" } else if hot { "#2a2a2f" } else if self.solid.get() { "#151518" } else { "#1e1e22" }); p.drawEllipse_PointF_f_f(&pf(cx, cy), d / 2.0, d / 2.0); }
            let ink = if off { "#55555b" } else { "#ececec" };
            if c == '<' { p.setPen_Pen(&round_pen(&col(if off { "#55555b" } else { "#a9a9af" }), 1.8 * k)); p.brush("transparent"); let q = |x: f64, y: f64| (cx + x * k, cy + y * k); p.polygon(&[q(-12.0, 0.0), q(-5.0, -8.0), q(12.0, -8.0), q(12.0, 8.0), q(-5.0, 8.0)]); for v in [[q(-1.0, -3.5), q(6.0, 3.5)], [q(6.0, -3.5), q(-1.0, 3.5)]] { p.polyline(&v); } }
            else { font(22.0 * k, 400); p.pen(ink); p.drawText_RectF_i_s(&rf(cx - d / 2.0, cy - d / 2.0, d, d), CENTER, &c.to_string()); }
            hits.push((cx - d / 2.0, cy - d / 2.0, d, d, hit));
        }
    }
    /// Zamek z faz: osiem małych Księżyców wokół dużego, który obraca się do wybranej fazy.
    fn ring(&self, p: &Pt, cx: f64, cy: f64, k: f64, dpr: f64, hits: &mut Vec<(f64, f64, f64, f64, Hit)>) {
        let off = self.blocked(); let fresh = self.typed.borrow().is_empty(); let d = 168.0 * k; if fresh { self.moon(p, cx, cy, d, 180.0, dpr); } else { draw_disc(p, (cx, cy), d, self.angle.get(), dpr, false); }
        for (i, (a, _)) in PHASES.iter().enumerate() {
            let t = i as f64 * PI / 4.0 - PI / 2.0; let (x, y) = (cx + 150.0 * k * t.cos(), cy + 150.0 * k * t.sin()); let c = (b'1' + i as u8) as char; let hit = Hit::Key(c); let hot = !off && self.hot.get() == Some(hit); let r = 23.0 * k;
            if hot { p.no_pen(); p.brush(if self.down.get() == Some(hit) { "#2e2e34" } else { "#1d1d21" }); p.drawEllipse_PointF_f_f(&pf(x, y), r + 8.0 * k, r + 8.0 * k); }
            p.setPen_Pen(&pen(&col("#2b2b30"), 1.0)); p.brush("#0b0b0c"); p.drawEllipse_PointF_f_f(&pf(x, y), r, r); let o = self.alpha.get(); if off { p.setOpacity(o * 0.4); } draw_disc(p, (x, y), r * 2.0, *a as f64, dpr, false); p.setOpacity(o);
            let q = r + 8.0 * k; hits.push((x - q, y - q, q * 2.0, q * 2.0, hit));
        }
    }
    fn links(&self, p: &Pt, mid: f64, y: f64, foot: f64, hits: &mut Vec<(f64, f64, f64, f64, Hit)>, font: &dyn Fn(f64, i64)) {
        if foot == 0.0 { return; } let way = self.way.get(); let mut v: Vec<(&str, Hit)> = self.ways.borrow().iter().filter(|w| **w != way).map(|w| (way_name(*w), Hit::Way(*w))).collect(); if self.lost.get() && way != Way::Code { v.push(("Nie pamiętam", Hit::Lost)); }
        font(12.5, 500); let fm = p.fontMetrics(); let wd: Vec<f64> = v.iter().map(|x| fm.horizontalAdvance(x.0) as f64 + 24.0).collect(); let mut x = mid - wd.iter().sum::<f64>() / 2.0;
        for ((t, h), w) in v.into_iter().zip(wd) { let r = rf(x, y, w, 30.0); if self.hot.get() == Some(h) { p.no_pen(); p.brush("#1b1b1e"); p.drawRoundedRect(&r, 9.0, 9.0); } p.pen(if self.hot.get() == Some(h) { "#f1f1f1" } else { "#85858b" }); p.drawText_RectF_i_s(&r, CENTER, t); hits.push((x, y, w, 30.0, h)); x += w; }
    }
}
fn phase_of(c: char) -> f64 { PHASES.get((c as usize).wrapping_sub('1' as usize)).map_or(180.0, |p| p.0 as f64) }
