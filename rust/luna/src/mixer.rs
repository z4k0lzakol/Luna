//! Mikser: osobna głośność każdej karty; podczas rozmowy pozostałe karty przycichają.
use crate::prelude::*;
use luna_ui::btn;

const DUCK: f64 = 0.15;
fn vol(v: &WebView) -> f64 { get_attr::<f64>(&v.w, "_vol").map_or(1.0, |x| *x) }
fn calling(v: &WebView) -> bool { get_attr::<bool>(&v.w, "_call").is_some_and(|x| *x) }
fn all() -> Vec<(Browser, Tab, WebView)> { windows().into_iter().flat_map(|b| b.tabs().into_iter().flat_map(move |t| { let b = b.clone(); t.views().into_iter().map(move |v| (b.clone(), t.clone(), v)).collect::<Vec<_>>() }).collect::<Vec<_>>()).filter(|x| x.2.exists()).collect() }
thread_local! { static WIN: RefCell<W<Mixer>> = RefCell::new(W::none()); }

/// Ustawia głośność na stronie (własna × przyciszenie na czas rozmowy); nietkniętym stronom nic nie dokłada.
fn apply(v: &WebView, duck: bool) {
    let k = vol(v) * if duck && !calling(v) { DUCK } else { 1.0 }; let was = get_attr::<f64>(&v.w, "_vol_set").map_or(1.0, |x| *x); if k == 1.0 && was == 1.0 { return; } set_attr(&v.w, "_vol_set", k); let n: Rc<Cell<i64>> = Rc::default(); set_attr(&v.w, "_players", n.clone());
    set_volume(v, k, move |c| { n.set(n.get() + c); });
}
fn apply_all(b: &Browser) { let l = all(); let duck = b.feature("mixer") && b.store.settings.get("mixer_duck") != V::Bool(false) && l.iter().any(|x| calling(&x.2)); for (_, _, v) in &l { apply(v, duck); } if let Some(m) = WIN.with(|w| w.borrow().up()) { m.refresh(); } }

struct Line { v: WebView, w: QWidget, icon: QLabel, title: QLabel, sub: QLabel, s: QSlider, pct: QLabel, mute: QToolButton }
class! { pub struct Mixer(QDialog) { d: LunaDialog, list: QVBoxLayout, lines: RefCell<Vec<Rc<Line>>>, known: RefCell<HashSet<usize>>, empty: QLabel, call: QLabel, b: W<Browser> } }
impl Mixer {
    fn new(b: &Browser) -> Mixer {
        let d = LunaDialog::new(b.w, "Mikser", "sliders", DlgOpts { size: (620, 460), modal: false, ..DlgOpts::default() }); d.w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true);
        let inner = QWidget::new(); inner.setObjectName(b"clear"); let v = QVBoxLayout::new_Widget(inner); v.setContentsMargins(0, 0, 0, 0); v.setSpacing(4); let list = QVBoxLayout::new(); list.setSpacing(6); v.addLayout(list); let empty = lbl_wrap("Żadna karta teraz nie gra. Włącz film albo muzykę, a karta pojawi się tutaj sama.", "muted2"); v.addWidget(empty); v.addStretch_i(1);
        dialog_scroll(&d.body, &inner); let call = lbl_wrap("", "muted2"); d.body.addWidget(call); let st = b.store.clone(); let bw = b.weak();
        d.body.addWidget(switch_row("Przyciszaj podczas rozmowy", "Gdy strona zaczyna używać mikrofonu, pozostałe karty przycichają, a po rozmowie wracają.", st.settings.get("mixer_duck") != V::Bool(false), move |on| { st.settings.set("mixer_duck", on); st.save_soon(); if let Some(b) = bw.up() { apply_all(&b); } }));
        let me = Mixer::make(d.w, d, list, RefCell::default(), RefCell::default(), empty, call, b.weak());
        me.d.footer(vec![btn("Wycisz wszystkie", bind!(me, | | { for l in me.lines.borrow().iter() { l.v.w.page().setAudioMuted(true); } me.refresh(); }))], vec![primary("Przywróć głośność", bind!(me, | | { for l in me.lines.borrow().iter() { set_attr(&l.v.w, "_vol", 1.0f64); l.v.w.page().setAudioMuted(false); } if let Some(b) = me.b.up() { apply_all(&b); } }))]);
        let t = QTimer::new_Object(me.w); t.on_timeout(bind!(me, | | me.refresh())); t.start_i(1500); for b in windows() { b.audio.connect(me.w, bind!(me, |_x| me.refresh())); } me.refresh(); me
    }
    fn refresh(&self) {
        let l = all(); let key = |v: &WebView| v.w.0 as usize; let show: Vec<_> = l.iter().filter(|(_, _, v)| { let p = v.w.page(); let on = p.recentlyAudible() || p.isAudioMuted() || vol(v) != 1.0 || calling(v); if on { self.known.borrow_mut().insert(key(v)); } on || self.known.borrow().contains(&key(v)) }).collect();
        let (keep, gone): (Vec<_>, Vec<_>) = self.lines.take().into_iter().partition(|x| show.iter().any(|y| key(&y.2) == key(&x.v))); for g in gone { g.w.hide(); g.w.deleteLater(); } *self.lines.borrow_mut() = keep;
        for (b, t, v) in show { let old = self.lines.borrow().iter().find(|x| key(&x.v) == key(v)).cloned(); let r = old.unwrap_or_else(|| { let r = self.line(b, t, v); self.lines.borrow_mut().push(r.clone()); r }); self.fill(&r); }
        self.empty.setVisible(self.lines.borrow().is_empty()); let c = l.iter().find(|x| calling(&x.2)).map(|x| host_of(&x.2.url())); let on = self.b.up().is_some_and(|b| b.store.settings.get("mixer_duck") != V::Bool(false)); self.call.setVisible(c.is_some() && on); if let Some(c) = c { self.call.setText(&format!("Trwa rozmowa na {c}. Pozostałe karty są przyciszone.")); }
    }
    fn line(&self, b: &Browser, t: &Tab, v: &WebView) -> Rc<Line> {
        let w = QWidget::new(); w.setObjectName(b"clear"); let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(0, 6, 0, 6); h.setSpacing(12); let icon = QLabel::new(); icon.setFixedSize_i_i(24, 24); h.addWidget(icon); let c = QVBoxLayout::new(); c.setSpacing(1); let (title, sub) = (lbl("", "h3"), lbl("", "muted")); c.addWidget(title); c.addWidget(sub); h.addLayout_Layout_i(c, 1);
        let s = QSlider::new_Orientation(Qt::Orientation::Horizontal); s.setRange(0, 100); s.setFixedWidth(190); s.setToolTip("Głośność karty"); h.addWidget(s); let pct = lbl("", "muted2"); pct.setFixedWidth(46); h.addWidget(pct);
        let tool = |tip: &str| { let x = QToolButton::new(); x.setIconSize(&QSize::new_i_i(18, 18)); x.setFixedSize_i_i(32, 32); x.setToolTip(tip); hand(&x); h.addWidget(x); x }; let mute = tool("Wycisz kartę"); let go = tool("Przejdź do karty"); go.setIcon(&glyph("external"));
        s.setValue((vol(v) * 100.0).round() as i64); let me = self; { let v = v.clone(); s.on_valueChanged(bind!(me, |k| if v.exists() { set_attr(&v.w, "_vol", k as f64 / 100.0); if k > 0 && v.w.page().isAudioMuted() { v.w.page().setAudioMuted(false); } if let Some(b) = me.b.up() { let duck = b.store.settings.get("mixer_duck") != V::Bool(false) && all().iter().any(|x| calling(&x.2)); apply(&v, duck); } pct.setText(&format!("{k}%")); })); }
        { let v = v.clone(); mute.on_clicked(bind!(me, |_c| if v.exists() { let p = v.w.page(); p.setAudioMuted(!p.isAudioMuted()); me.refresh(); })); } { let (b, t) = (b.weak(), t.weak()); go.on_clicked(move |_| if let (Some(b), Some(t)) = (b.up(), t.up()) { b.w.raise_(); b.w.activateWindow(); b.activate(&t); }); }
        self.list.addWidget(w); Rc::new(Line { v: v.clone(), w, icon, title, sub, s, pct, mute })
    }
    fn fill(&self, r: &Line) {
        let (v, p) = (&r.v, r.v.w.page()); let host = host_of(&v.url()); let t = v.w.title(); r.title.setText(if t.is_empty() { &host } else { &t }); let ic = v.icon(); r.icon.setPixmap(&if ic.isNull() { mini_icon(&t, &v.url()) } else { ic }.pixmap_i_i(22, 22));
        let only = vol(v) != 1.0 && p.recentlyAudible() && get_attr::<Rc<Cell<i64>>>(&v.w, "_players").is_some_and(|n| n.get() == 0); let st = if calling(v) { "rozmowa" } else if p.isAudioMuted() { "wyciszona" } else if only { "tę stronę można tylko wyciszyć" } else if p.recentlyAudible() { "gra" } else { "wstrzymano" }; r.sub.setText(&format!("{host}  ·  {st}"));
        r.mute.setIcon(&glyph(if p.isAudioMuted() { "mute" } else { "volume" })); let k = (vol(v) * 100.0).round() as i64; if !r.s.isSliderDown() && r.s.value() != k { r.s.setValue(k); } r.pct.setText(&format!("{}%", r.s.value()));
    }
}
impl Browser {
    pub fn show_mixer(&self) {
        if !self.feature("mixer") { return self.notice().info("Mikser jest wyłączony (Ustawienia → Dodatki).", 3500, "sliders"); }
        let m = WIN.with(|w| w.borrow().up()).unwrap_or_else(|| { let m = Mixer::new(self); WIN.with(|w| *w.borrow_mut() = m.weak()); m }); m.w.show(); m.w.raise_(); m.w.activateWindow();
    }
    pub fn mixer_loaded(&self, v: &WebView) { if get_attr::<f64>(&v.w, "_vol_set").is_some_and(|k| *k != 1.0) { apply_all(self); } }
    /// Nowa strona w karcie: poprzednia rozmowa się skończyła.
    pub fn mixer_left(&self, v: &WebView) { if calling(v) { set_attr(&v.w, "_call", false); apply_all(self); } }
    pub fn mixer_call(&self, v: &WebView, on: bool) { set_attr(&v.w, "_call", on); apply_all(self); }
    pub fn apply_mixer(&self) {
        let on = self.feature("mixer"); set_call_watch(on); if on { return; } if let Some(m) = WIN.with(|w| w.borrow().up()) { m.w.close(); } for (_, _, v) in all() { if vol(&v) != 1.0 || calling(&v) { set_attr(&v.w, "_vol", 1.0f64); set_attr(&v.w, "_call", false); } apply(&v, false); }
    }
}
#[doc(hidden)] pub fn test_volume(v: &WebView, k: f64) { set_attr(&v.w, "_vol", k); if let Some(b) = windows().first() { apply_all(b); } }
