//! Kurtyna: podczas udostępniania ekranu widać tylko jedną kartę. Panele, powiadomienia i podpowiedzi z historii wracają po spotkaniu.
use crate::prelude::*;

struct Fall { hidden: HashSet<u64>, /** Strona, która udostępnia ekran; None – włączona ręcznie. */ owner: Option<(P, u64)>, /** Panele do przywrócenia: okno i czy to asystent. */ panels: Vec<(W<Browser>, bool)>, held: i64 }
thread_local! { static FALL: RefCell<Option<Fall>> = const { RefCell::new(None) }; }
fn nr(t: &Tab) -> u64 { serial(t.w.0) }
/// Kurtyna zasłania tę kartę.
pub fn veiled(t: &Tab) -> bool { FALL.with(|f| f.borrow().as_ref().is_some_and(|f| f.hidden.contains(&nr(t)))) }
fn held() -> i64 { txt::FOCUS().get("held").i() }

/// Strona zaczyna udostępniać ekran i w okienku została włączona Kurtyna.
pub(crate) fn from_page(p: &QWebEnginePage) { let v = QWebEngineView::forPage(*p); if let Some(b) = windows().into_iter().find(|b| b.tabs().iter().any(|t| t.views().iter().any(|x| x.w.0 == v.0))) { b.drop_curtain(WebView::from_qt(v.0).as_ref()); } }

/// Czerwona kropka: ekran jest udostępniany.
pub fn red_dot() -> QIcon { let pm = clear_pixmap(28, 28); let p = Pt::aa(&pm); p.no_pen(); p.brush("#ef5350"); p.drawEllipse(&rf(7.0, 7.0, 14.0, 14.0)); drop(p); QIcon::new_Pixmap(&pm) }

impl Browser {
    /// Skrót, menu i paleta: opuszcza albo podnosi.
    pub fn toggle_curtain(&self) {
        if curtain_down() { return self.lift_curtain(); } if !self.feature("curtain") { return self.notice().info("Kurtyna jest wyłączona (Ustawienia → Dodatki).", 3500, "curtain"); }
        self.drop_curtain(None); self.notice().info("Kurtyna opuszczona. Podniesiesz ją skrótem Ctrl+Alt+K.", 3500, "curtain");
    }
    pub fn drop_curtain(&self, owner: Option<&WebView>) {
        if curtain_down() { return; } let mut f = Fall { hidden: HashSet::new(), owner: owner.map(|v| (v.w.0, serial(v.w.0))), panels: vec![], held: held() };
        for b in windows() {
            f.hidden.extend(b.tabs().iter().filter(|t| !b.is_cur(t)).map(nr)); b.ui.tab_popup.hide(); b.suggest().hide(); if let Some(s) = b.s.tab_search.borrow().up() { s.w.hide(); }
            if b.parts.get().is_some() { for (p, ai) in [(b.ai(), true), (b.apps(), false)] { if p.w.isVisible() { p.w.hide(); f.panels.push((b.weak(), ai)); } } }
        }
        FALL.with(|x| *x.borrow_mut() = Some(f)); set_curtain_down(true); self.curtain_moved();
        if let Some(v) = owner { let k = (v.w.0, serial(v.w.0)); let gone = move |_o| single_shot(0, move || gone_page(k)); v.w.on_destroyed(gone); v.w.on_renderProcessTerminated(move |_a, _b| single_shot(0, move || gone_page(k))); }
    }
    pub fn lift_curtain(&self) {
        let Some(f) = FALL.with(|x| x.borrow_mut().take()) else { return }; set_curtain_down(false); self.curtain_moved();
        for (b, ai) in f.panels { if let Some(b) = b.up() { let p = if ai { b.ai() } else { b.apps() }; if !p.w.isVisible() { if ai { b.toggle_assistant(); } else { b.toggle_webapps(); } } } }
        let n = held() - f.held; let more = if n > 0 { format!(" W tym czasie strony chciały pokazać {n} {}.", odm(n, "powiadomienie", "powiadomienia", "powiadomień")) } else { String::new() }; self.notice().info(&format!("Kurtyna podniesiona.{more}"), if n > 0 { 7000 } else { 2500 }, "curtain");
    }
    fn curtain_moved(&self) { for b in windows() { b.apply_tabs(); b.bar().updateGeometry(); b.bar().adjustSize(); b.update_sidebars(None); b.curtain_chip(); b.host().repaint_all(); b.clips_relayout(); if let Some(t) = b.cur().filter(|t| t.on_home()) { t.home.w.update(); } } }
    /// Pokazuje jedną z zasłoniętych kart (klik w menu Kurtyny, przejście do karty z innego miejsca).
    pub fn unveil(&self, t: &Tab) { let n = nr(t); if FALL.with(|x| x.borrow_mut().as_mut().is_some_and(|f| f.hidden.remove(&n))) { self.apply_tabs(); self.curtain_chip(); } }
    /// Zasłonięte karty tego okna.
    fn behind(&self) -> Vec<Tab> { self.tabs().into_iter().filter(veiled).collect() }
    pub fn curtain_chip(&self) {
        let c = &self.ui.curtain; let on = curtain_down(); if on { let n = self.behind().len(); c.setText(&if n > 0 { format!("Kurtyna: {n} {}", odm(n as i64, "ukryta", "ukryte", "ukrytych")) } else { "Kurtyna".into() }); } c.setVisible(on); self.fit_chips();
    }
    pub(crate) fn curtain_menu(&self, m: &QMenu) {
        m.clear(); self.act(m, "eye", "Podnieś kurtynę", "Ctrl+Alt+K", true, |b| b.lift_curtain()); let l = self.behind();
        if !l.is_empty() {   // tytuły widać dopiero po wejściu w podmenu – cały ekran może być właśnie udostępniony
            let s = m.addMenu_Icon_s(&glyph("tabs"), "Pokaż też inną kartę"); let me = self;
            s.on_aboutToShow(bind!(me, | | { s.clear(); for t in me.behind() { let w = t.weak(); let name = Some(t.title_text()).filter(|x| !x.is_empty()).unwrap_or_else(|| "Ekran główny".into()); me.act_icon(&s, &tab_icon(t.icon().as_ref(), None, false), &cut(&name, 60).replace('&', "&&"), move |b| if let Some(t) = w.up() { b.unveil(&t); b.activate(&t); }); } }));
        }
        if FALL.with(|x| x.borrow().as_ref().is_some_and(|f| f.owner.is_some())) { m.addSeparator(); m.addAction("Podniesie się sama, gdy skończysz udostępniać").setEnabled(false); }
    }
    /// Wiadomości stron dla nowszych funkcji.
    pub(crate) fn page_extra(&self, v: &WebView, d: &Dict) { match &d.get("k").s()[..] { "share" => self.share_changed(v, d.get("on").truthy()), "consent" => self.consent_said(v), "tile" => self.clip_picked(v, d), _ => {} } }
    /// Strona zaczęła albo skończyła udostępniać ekran.
    pub(crate) fn share_changed(&self, v: &WebView, on: bool) { if !on { gone_page((v.w.0, serial(v.w.0))); } }
    /// Wyłączenie funkcji w ustawieniach podnosi kurtynę.
    pub(crate) fn apply_curtain(&self) { let on = self.feature("curtain"); set_share_watch(on); if !on && curtain_down() { self.lift_curtain(); } }
}
fn gone_page(k: (P, u64)) { if FALL.with(|x| x.borrow().as_ref().is_some_and(|f| f.owner == Some(k))) && let Some(b) = windows().into_iter().find(|b| b.primary).or_else(|| windows().into_iter().next()) { b.lift_curtain(); } }
#[doc(hidden)] pub fn test_from_page(v: &WebView) { test_share(v); from_page(&v.w.page()); }
#[doc(hidden)] pub fn test_curtain() -> Option<(usize, bool)> { FALL.with(|x| x.borrow().as_ref().map(|f| (f.hidden.len(), f.owner.is_some()))) }
