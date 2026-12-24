//! Szlak: okno z gwiazdozbiorem odwiedzonych stron i zapisywanie, która strona otworzyła którą.
use crate::prelude::*;
use luna_ui::btn;

unsafe extern "C" { fn l_history(_: P) -> P; fn l_history_go(_: P, _: i32); }
const STEP: (f64, f64) = (168.0, 84.0); const EDGE: (f64, f64) = (90.0, 60.0);
type Trk = Rc<RefCell<Track>>;
fn track_of(t: &Tab) -> Trk { if let Some(x) = get_attr::<Trk>(&t.w, "_szlak") { return (*x).clone(); } let x = Trk::default(); set_attr(&t.w, "_szlak", x.clone()); x }
/// Bieżąca gwiazda karty.
fn star_of(t: &Tab) -> i64 { let k = track_of(t); let k = k.borrow(); k.hist.get(k.at).copied().unwrap_or(0) }
fn shake(id: i64) -> (f64, f64) { let h = (id as u64).wrapping_mul(0x9E3779B97F4A7C15); (((h >> 40) % 1000) as f64 / 1000.0 * 44.0 - 22.0, ((h >> 20) % 1000) as f64 / 1000.0 * 34.0 - 17.0) }

impl Browser {
    pub fn trail_on(&self) -> bool { !self.private && self.feature("trail") }
    /// Zdarzeń przy wczytywaniu jest kilka; historia karty jest gotowa chwilę później.
    pub fn trail_later(&self, t: &Tab) { if self.trail_on() { let t = t.weak(); self.later(250, move |b| if let Some(t) = t.up() { b.trail_sync(&t); }); } }
    fn trail_sync(&self, t: &Tab) {
        if !self.trail_on() || !self.has(t) || t.on_home() { return; } let Some(v) = t.main().filter(|v| v.exists() && v.container != PRIVATE) else { return }; let d = json_loads(&take_str(unsafe { l_history(v.w.page().0) })).unwrap_or_default(); let urls = d.get("u").l().strs(); let at = d.get("i").i(); if at < 0 || !v.url().starts_with("http") && !v.url().starts_with("file") { return; }
        let k = track_of(t); let title = v.w.title(); let title = if title.starts_with("http") { String::new() } else { title }; trail(|s| s.sync(&mut k.borrow_mut(), &urls, at as usize, &title)); if let Some(w) = WIN.with(|w| w.borrow().up()) { w.refresh(false); }
    }
    /// Karta `t` otwarta z linku na stronie karty `from`.
    pub fn trail_from(&self, t: &Tab, from: Option<&Tab>) { if self.trail_on() && let Some(f) = from { track_of(t).borrow_mut().from = star_of(f); } }
    /// Wpisany adres zaczyna nowy szlak.
    pub fn trail_root(&self) { if self.trail_on() && let Some(t) = self.cur() { track_of(&t).borrow_mut().root = true; } }
    pub fn show_trail(&self) {
        if !self.feature("trail") { return self.notice().ask("Szlak jest wyłączony, więc nie zapamiętuje drogi między stronami.", vec![("Włącz".into(), self.act_fn(|b| { b.store.set_feature("trail", true); b.notice().info("Szlak włączony. Zacznie się od następnej strony.", 4000, "trail"); }), true), ("Zamknij".into(), None, false)], "trail"); }
        if self.private { return self.notice().info("W oknie prywatnym Luna nie rysuje szlaku.", 3500, "trail"); } if let Some(t) = self.cur() { self.trail_sync(&t); }
        let old = WIN.with(|w| w.borrow().up()); if let Some(w) = old { w.w.close(); } let d = TrailDialog::new(self); WIN.with(|w| *w.borrow_mut() = d.weak()); d.w.show();
    }
    pub fn apply_trail(&self) { if !self.feature("trail") { clear_trail(); for b in windows() { for t in b.tabs() { *track_of(&t).borrow_mut() = Track::default(); } } if let Some(w) = WIN.with(|w| w.borrow().up()) { w.w.close(); } } }
    /// Wraca do gwiazdy: w historii tej karty, do karty, w której jest otwarta, albo wczytując stronę.
    pub fn trail_go(&self, id: i64) {
        let Some(s) = trail(|t| t.get(id).cloned()) else { return }; let Some(t) = self.cur() else { return }; let k = track_of(&t); let (i, here) = { let k = k.borrow(); (k.hist.iter().rposition(|x| *x == id), k.hist.get(k.at) == Some(&id)) };
        if !t.on_home() && here { return; } if let (Some(i), Some(v)) = (i, t.main().filter(|_| !t.on_home())) { return unsafe { l_history_go(v.w.page().0, i as i32) }; }
        if let Some(o) = self.tabs().into_iter().find(|o| *o != t && !o.on_home() && star_of(o) == id) { return self.activate(&o); } k.borrow_mut().want = id; t.go(&s.url);
    }
}
thread_local! { static WIN: RefCell<W<TrailDialog>> = RefCell::new(W::none()); }
class! { pub struct TrailDialog(QDialog) { d: LunaDialog, b: W<Browser>, sky: QWidget, pick: QComboBox, root: Cell<i64>, off: Cell<(f64, f64)>, press: Cell<Option<(f64, f64, f64, f64)>>, moved: Cell<bool>, hot: Cell<i64>, stat: QLabel, dust: Vec<(f64, f64, f64, i64)> } }
impl TrailDialog {
    fn new(b: &Browser) -> TrailDialog {
        let d = LunaDialog::new(b.w, "Szlak", "trail", DlgOpts { size: (940, 600), subtitle: "Kliknij gwiazdę, żeby wrócić na stronę. Jasna linia to droga, którą doszło się tutaj.", modal: false }); d.w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true);
        let pick = QComboBox::new(); pick.setFixedWidth(260); d.head_widget(&pick, false); let sky = luna_ui::sub_widget("TrailSky", Nil); sky.setMouseTracking(true); sky.setMinimumHeight(200); d.body.addWidget_Widget_i(sky, 1); let stat = lbl("", "muted2");
        let mut s = 7u64; let mut r = || { s = s * 16807 % 2147483647; s as f64 / 2147483647.0 }; let dust = (0..130).map(|_| (r(), r(), r() * 0.9 + 0.3, (r() * 90.0) as i64 + 20)).collect();
        let me = TrailDialog::make(d.w, d, b.weak(), sky, pick, Cell::new(0), Cell::new((0.0, 0.0)), Cell::new(None), Cell::new(false), Cell::new(0), stat, dust);
        me.d.footer(vec![Foot::Widget(QWidget(stat.0))], vec![btn("Wyczyść szlak", bind!(me, | | { clear_trail(); for b in windows() { for t in b.tabs() { *track_of(&t).borrow_mut() = Track::default(); } } me.refresh(true); }))]);
        sky.set_paintEvent(bind!(me, |_e| me.paint())); sky.set_leaveEvent(bind!(me, |_e| { me.hot.set(0); me.sky.update(); }));
        sky.set_mousePressEvent(bind!(me, |e| { let p = e.position(); let o = me.off.get(); me.moved.set(false); me.press.set(Some((p.x(), p.y(), o.0, o.1))); }));
        sky.set_mouseMoveEvent(bind!(me, |e| { let p = e.position(); if let Some(q) = me.press.get() { if me.moved.get() || (p.x() - q.0).abs() + (p.y() - q.1).abs() > 6.0 { me.moved.set(true); me.off.set((q.2 + p.x() - q.0, q.3 + p.y() - q.1)); me.fit(); me.sky.update(); } return; }
            let h = me.at(p.x(), p.y()); if h != me.hot.get() { me.hot.set(h); if h > 0 { hand(&me.sky); me.sky.setToolTip(&trail(|t| t.get(h).map(|s| plain_tip(&format!("{}\n{}", name(s), s.url)))).unwrap_or_default()); } else { me.sky.unsetCursor(); me.sky.setToolTip(""); } me.sky.update(); } }));
        sky.set_mouseReleaseEvent(bind!(me, |e| { let p = e.position(); me.press.set(None); if !me.moved.get() { let h = me.at(p.x(), p.y()); if h > 0 && let Some(b) = me.b.up() { b.trail_go(h); me.refresh(false); } } }));
        sky.set_wheelEvent(bind!(me, |e| { let (a, o) = (e.angleDelta(), me.off.get()); me.off.set((o.0 + a.x() as f64 * 0.6, o.1 + a.y() as f64 * 0.6)); me.fit(); me.sky.update(); e.accept(); })); sky.set_resizeEvent(bind!(me, |_e| me.fit()));
        pick.on_activated(bind!(me, |_i| { me.root.set(V::from(me.pick.currentData()).i()); me.center(); me.sky.update(); })); me.refresh(true); let m = me.clone(); single_shot(0, bind!(m, | | { m.center(); m.sky.update(); })); me
    }
    fn here(&self) -> i64 { self.b.up().and_then(|b| b.cur()).filter(|t| !t.on_home()).map_or(0, |t| star_of(&t)) }
    /// `jump` – pokaż szlak bieżącej strony; inaczej zostaje oglądany, chyba że już go nie ma.
    fn refresh(&self, jump: bool) {
        let here = self.here(); let (roots, r) = trail(|t| (t.roots(), t.root(here))); let was = self.root.get(); if r > 0 { self.root.set(r); } else if jump || !roots.iter().any(|s| s.id == was) { self.root.set(roots.first().map_or(0, |s| s.id)); }
        self.pick.clear(); for s in &roots { let n = trail(|t| t.layout(s.id).0.len()) as i64; self.pick.addItem_s_v(&format!("{} ({n})", cut(&name(s), 34)), &s.id.into()); } self.pick.setCurrentIndex(self.pick.findData(&self.root.get().into()).max(0)); self.pick.setVisible(roots.len() > 1); if self.root.get() != was { self.center(); }
        let n = trail(|t| t.stars.len()) as i64; self.stat.setText(&if n == 0 { String::new() } else { format!("{n} {}. Szlak zniknie po zamknięciu Luny.", odm(n, "strona", "strony", "stron")) }); self.sky.update();
    }
    fn spots(&self) -> (Vec<(i64, f64, f64)>, f64, f64) { let (l, w, h) = trail(|t| if self.root.get() == 0 { (vec![], 1.0, 1.0) } else { t.layout(self.root.get()) }); (l.into_iter().map(|(i, x, y)| { let s = shake(i); (i, EDGE.0 + x * STEP.0 + s.0, EDGE.1 + y * STEP.1 + s.1) }).collect(), EDGE.0 * 2.0 + (w - 1.0) * STEP.0, EDGE.1 * 2.0 + (h - 1.0).max(0.0) * STEP.1 + 20.0) }
    fn fit(&self) { let (_, w, h) = self.spots(); let (sw, sh) = (self.sky.width() as f64, self.sky.height() as f64); let o = self.off.get(); let f = |o: f64, all: f64, see: f64| if all <= see { (see - all) / 2.0 } else { o.clamp(see - all, 0.0) }; self.off.set((f(o.0, w, sw), f(o.1, h, sh))); }
    fn center(&self) { let h = self.here(); let (l, ..) = self.spots(); if let Some(s) = l.iter().find(|s| s.0 == h).or(l.first()) { self.off.set((self.sky.width() as f64 * 0.6 - s.1, self.sky.height() as f64 / 2.0 - s.2)); } self.fit(); }
    fn at(&self, x: f64, y: f64) -> i64 { let o = self.off.get(); self.spots().0.into_iter().map(|(i, a, b)| (i, (a + o.0 - x).hypot(b + o.1 - y), (a + o.0 - x).abs() < 70.0 && (12.0..34.0).contains(&(y - b - o.1)))).filter(|s| s.1 < 20.0 || s.2).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |s| s.0) }
    fn paint(&self) {
        let p = Pt::aa(&self.sky); let (w, h) = (self.sky.width() as f64, self.sky.height() as f64); p.no_pen(); p.setBrush(&brush("#0a0a0b")); p.drawRoundedRect(&rf(0.0, 0.0, w, h), 14.0, 14.0); for d in &self.dust { p.setBrush(&QBrush::new_Color(&rgba(255, 255, 255, d.3))); p.drawEllipse_PointF_f_f(&pf(d.0 * w, d.1 * h), d.2, d.2); }
        let font = |px: i64, wt: i64| { let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(px); f.setWeight(wt); p.setFont(&f); }; let (l, ..) = self.spots();
        if l.is_empty() { font(15, 400); p.pen("#9a9aa0"); p.drawText_RectF_i_s(&rf(40.0, 0.0, w - 80.0, h), 0x84 | 0x1000, "Szlak zaczyna się od pierwszej strony, którą otworzysz. Potem każdy kliknięty link dorysuje kolejną gwiazdę."); return; }
        let here = self.here(); let way = trail(|t| t.path(here)); let o = self.off.get(); let at = |i: i64| l.iter().find(|s| s.0 == i).map(|s| (s.1 + o.0, s.2 + o.1)); let stars: Vec<Star> = trail(|t| l.iter().filter_map(|s| t.get(s.0).cloned()).collect());
        for s in &stars { if let (Some(a), Some(b)) = (at(s.from), at(s.id)) { let on = way.contains(&s.id); p.setPen_Pen(&round_pen(&if on { rgba(239, 233, 216, 190) } else { rgba(255, 255, 255, 52) }, if on { 1.8 } else { 1.1 })); p.polyline(&[a, b]); } }
        for s in &stars {
            let Some((x, y)) = at(s.id) else { continue }; if x < -100.0 || x > w + 100.0 || y < -50.0 || y > h + 50.0 { continue; } let (on, me, hot) = (way.contains(&s.id), s.id == here, self.hot.get() == s.id); p.no_pen(); let r = if me { 8.0 } else if on { 5.5 } else { 4.0 };
            if on || hot { let g = QRadialGradient::new_PointF_f(&pf(x, y), r * 4.0); g.setColorAt(0.0, &rgba(239, 233, 216, if me { 120 } else { 70 })); g.setColorAt(1.0, &rgba(239, 233, 216, 0)); p.setBrush(&grad(&g)); p.drawEllipse_PointF_f_f(&pf(x, y), r * 4.0, r * 4.0); }
            p.brush(if me { "#fffaea" } else if on || hot { "#efe9d8" } else { "#8f8d86" }); p.drawEllipse_PointF_f_f(&pf(x, y), r, r); font(12, if me { 600 } else { 500 }); let t = p.fontMetrics().elidedText(&name(s), Qt::TextElideMode::ElideRight, STEP.0 as i64 - 22); let r = rf(x - STEP.0 / 2.0 + 8.0, y + 13.0, STEP.0 - 16.0, 19.0);
            p.pen("#0a0a0b"); for (a, b) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] { p.drawText_RectF_i_s(&rf(r.x() + a, r.y() + b, r.width(), r.height()), 0x84, &t); } p.pen(if me || hot { "#ffffff" } else if on { "#dcdad2" } else { "#96969c" }); p.drawText_RectF_i_s(&r, 0x84, &t);
        }
    }
}
fn name(s: &Star) -> String { if s.title.is_empty() { host_of(&s.url) } else { s.title.clone() } }
