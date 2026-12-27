//! Przypływ: dzienny limit czasu na wybranych stronach. Woda podnosi się powoli, a po limicie zasłania stronę.
use crate::{calm::app_idle, prelude::*};

const TICK: i64 = 5; const MORE: i64 = 10;
fn file() -> PathBuf { data_file(".luna_przyplyw.json") }
#[derive(Default)] struct Day { day: i64, used: HashMap<String, i64>, more: HashMap<String, i64>, dirty: i64 }
thread_local! { static DAY: RefCell<Option<Day>> = const { RefCell::new(None) }; }
fn day<R>(f: impl FnOnce(&mut Day) -> R) -> R {
    DAY.with(|d| { let mut d = d.borrow_mut(); let t = today(); if d.is_none() { let v = load_json(&file(), Dict::new(), true).d(); let m = |k: &str| v.get(k).d().items().into_iter().map(|(k, n)| (k.to_string(), n.i())).collect(); *d = Some(Day { day: v.get("day").i(), used: m("used"), more: m("more"), dirty: 0 }); }
        let x = d.as_mut().unwrap(); if x.day != t { *x = Day { day: t, dirty: 1, ..Day::default() }; } f(x) })
}
pub fn save_tide() { day(|d| if d.dirty > 0 { d.dirty = 0; let m = |h: &HashMap<String, i64>| h.iter().map(|(k, n)| (k.as_str().into(), V::from(*n))).collect::<Dict>(); write_json(&file(), dict! {"day" => d.day, "used" => m(&d.used), "more" => m(&d.more)}); }); }
/// (strona, limit w minutach razem z dołożonymi, użyte sekundy)
fn limit_for(b: &Browser, v: &WebView) -> Option<(String, i64, i64)> {
    if b.private || !b.feature("tide") || v.container == PRIVATE { return None; } let u = v.w.url(); if !u.scheme().starts_with("http") { return None; } let h = u.host().to_lowercase();
    let (s, m) = b.store.settings.get("tide_sites").l().iter().map(|x| (x.at(0).s(), x.at(1).i())).filter(|x| !x.0.is_empty() && x.1 > 0 && (h == x.0 || h.ends_with(&format!(".{}", x.0)))).max_by_key(|x| x.0.len())?; let (used, more) = day(|d| (d.used.get(&s).copied().unwrap_or(0), d.more.get(&s).copied().unwrap_or(0))); Some((s, m + more, used))
}
fn drop_cover(v: &WebView) { if let Some(c) = get_attr::<W<TideCover>>(&v.w, "_przyplyw").and_then(|c| c.up()) { c.w.hide(); c.w.deleteLater(); set_attr(&v.w, "_przyplyw", W::<TideCover>::none()); } }
impl Browser {
    /// Stan wody na stronie; `fresh` – strona wczytała się od nowa.
    pub fn tide_show(&self, v: &WebView, fresh: bool) {
        if !v.exists() { return; } let l = limit_for(self, v); let was = get_attr::<f64>(&v.w, "_woda").map_or(0.0, |x| *x); let over = l.as_ref().is_some_and(|l| l.2 >= l.1 * 60); let k = l.as_ref().map_or(0.0, |l| (l.2 as f64 / (l.1 * 60) as f64).min(1.0).powi(3) * 0.97);
        if fresh && k > 0.0 || (k - was).abs() > 0.002 || (k == 0.0) != (was == 0.0) { set_attr(&v.w, "_woda", k); set_tide(v, k, !self.feature("animations")); }
        if !over { return drop_cover(v); } let Some((s, m, _)) = l else { return }; if get_attr::<W<TideCover>>(&v.w, "_przyplyw").and_then(|c| c.up()).is_none() { pause_page(v); let c = TideCover::new(self, v, &s, m); set_attr(&v.w, "_przyplyw", c.weak()); } else if fresh || v.w.page().recentlyAudible() { pause_page(v); }
    }
    fn tide_tick(&self) {
        if !self.feature("tide") || self.store.settings.get("tide_sites").l().is_empty() { return; } let idle = app_idle() > 120; let mut done: HashSet<String> = HashSet::new();
        for b in windows().into_iter().filter(|b| !b.private && !b.s.closing.get()) { let Some(t) = b.cur().filter(|t| !t.on_home()) else { continue }; let seen = b.w.isVisible() && !b.w.isMinimized() && !screen_locked();
            for v in t.views() { let Some((s, m, used)) = limit_for(&b, &v) else { b.tide_show(&v, false); continue }; let play = v.w.page().recentlyAudible(); if used < m * 60 && seen && (play || b.w.isActiveWindow() && !idle) && done.insert(s.clone()) { day(|d| { *d.used.entry(s).or_insert(0) += TICK; d.dirty += 1; }); } b.tide_show(&v, false); } }
        if day(|d| d.dirty >= 6) { save_tide(); }
    }
    /// Zegary wspólne dla wszystkich okien: Nocne światło, Spokojny ekran i Przypływ.
    pub fn start_extras(&self) {
        let me = self; app_idle(); let t = QTimer::new_Object(self.w); t.on_timeout(bind!(me, | | { me.tide_tick(); me.calm_tick(); })); t.start_i(TICK * 1000); let t = QTimer::new_Object(self.w); t.on_timeout(bind!(me, | | me.apply_night())); t.start_i(60_000);
        if let Some(f) = self.parts.get().and_then(|p| p.find.up()) { f.asked.connect(self.w, bind!(me, |s| if let Some(v) = me.web() { map_find(&v.page.w, &s); })); }
    }
    pub fn apply_extras(&self) { self.apply_curtain(); self.apply_consent(); self.clips_relayout(); self.apply_night(); self.apply_mixer(); self.apply_trail(); self.apply_tide(); }
    /// Po zmianie ustawień od razu na otwartych stronach.
    pub fn apply_tide(&self) { for b in windows() { for t in b.tabs() { for v in t.views() { b.tide_show(&v, false); } } } }
}
class! { /** Zasłona po limicie: strona zostaje pod wodą. */ pub struct TideCover(QWidget) { t: Cell<f64> } }
impl TideCover {
    fn new(b: &Browser, v: &WebView, site: &str, min: i64) -> TideCover {
        let view = v.w; let w = luna_ui::sub_widget("TideCover", view); let l = QVBoxLayout::new_Widget(w); l.setContentsMargins(24, 24, 24, 24); l.setSpacing(0); l.addStretch_i(5); let mid = Qt::AlignmentFlag::AlignCenter;
        let t = QLabel::new_s(&format!("Minęło {min} {}", odm(min, "minuta", "minuty", "minut"))); t.setStyleSheet("font-size:32px;font-weight:600;color:#f1f0ec;background:transparent"); t.setAlignment(mid); l.addWidget(t); l.addSpacing(8); let s = QLabel::new_s(&format!("Na dziś to cały zaplanowany czas na {site}.")); s.setStyleSheet("font-size:15px;color:#c2ccd6;background:transparent"); s.setAlignment(mid); s.setWordWrap(true); l.addWidget(s); l.addSpacing(24);
        let r = QHBoxLayout::new(); r.setSpacing(10); r.addStretch(); let mk = |t: &str| { let b = QPushButton::new_s(t); hand(&b); r.addWidget(b); b }; let shut = mk("Zamknij kartę"); shut.setObjectName(b"primary"); let more = mk(&format!("Jeszcze {MORE} minut")); r.addStretch(); l.addLayout(r); l.addStretch_i(4); let me = TideCover::make(w, Cell::new(0.0));
        w.set_paintEvent(bind!(me, |_e| me.paint())); w.set_mousePressEvent(|e| e.accept()); w.set_wheelEvent(|e| e.accept()); w.set_contextMenuEvent(|e| e.accept()); let m = me.clone(); w.set_eventFilter(bind!(m => false, |_o, e| { if e.type_() == QEventE::Type::Resize { m.w.setGeometry(&m.w.parentWidget().rect()); } false })); view.installEventFilter(w);
        { let (b, v) = (b.weak(), v.clone()); shut.on_clicked(move |_| if let Some(b) = b.up() { match owner_tab(&v) { Some(t) if b.bar().count() > 1 => b.close_tab(&t, true), _ => b.go_home() } }); }
        { let (b, s) = (b.weak(), site.to_owned()); more.on_clicked(move |_| if let Some(b) = b.up() { day(|d| { *d.more.entry(s.clone()).or_insert(0) += MORE; d.dirty += 1; }); save_tide(); b.apply_tide(); }); }
        w.setGeometry(&view.rect()); w.show(); w.raise_(); shut.setFocus(); let a = me.weak(); Tween::new(&w, move |k| if let Some(m) = a.up() { m.t.set(k); m.w.update(); }, 900, None).start(); me
    }
    fn paint(&self) {
        let p = Pt::aa(&self.w); let (w, h) = (self.w.width() as f64, self.w.height() as f64); let top = h * (1.0 - self.t.get()) - 30.0 * self.t.get(); p.no_pen();
        for (c, off, f) in [(rgba(32, 52, 76, 235), 0.0, 0.0), (rgba(13, 26, 43, 235), 14.0, 2.0)] { let a = QPainterPath::new(); a.moveTo(&pf(0.0, h)); let mut x = 0.0; while x <= w + 20.0 { a.lineTo(&pf(x, top + off + 8.0 * (x / 110.0 + f).sin())); x += 20.0; } a.lineTo(&pf(w + 20.0, h)); p.setBrush(&QBrush::new_Color(&c)); p.drawPath(&a); }
    }
}
#[doc(hidden)] pub fn test_tide(site: &str, sec: i64) { day(|d| { d.used.insert(site.into(), sec); d.dirty += 1; }); save_tide(); }
#[doc(hidden)] pub fn test_tide_used(site: &str) -> i64 { day(|d| d.used.get(site).copied().unwrap_or(-1)) }
#[doc(hidden)] pub fn test_tide_more(v: &WebView) -> bool { get_attr::<W<TideCover>>(&v.w, "_przyplyw").and_then(|c| c.up()).is_some() }
