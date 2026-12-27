//! Ciasteczka bez pytania: znacznik „Odmówiono” w pasku adresu i wyjątki dla wybranych stron. Samą odmowę klika skrypt strony (`page/src/zgoda.js`).
use crate::prelude::*;

// Strony, które na chwilę mają zapytać same („Pokaż pytanie strony”).
thread_local! { static ONCE: RefCell<Vec<String>> = const { RefCell::new(vec![]) }; }
fn site(u: &str) -> String { ab::base_domain(&QUrl::new_s(u).host()) }
fn said_no(v: &WebView) -> bool { get_attr::<String>(&v.w, "_zgoda").is_some_and(|h| *h == site(&v.url())) }

impl Browser {
    pub(crate) fn apply_consent(&self) {
        let mut l = self.store.settings.get("consent_off").l().strs(); l.extend(ONCE.with(|o| o.borrow().clone())); set_consent(self.feature("consent").then_some(l)); for b in windows() { b.consent_chip(); }
    }
    pub(crate) fn consent_said(&self, v: &WebView) { let s = site(&v.url()); if !s.is_empty() { set_attr(&v.w, "_zgoda", s); self.consent_chip(); } }
    pub(crate) fn consent_left(&self, v: &WebView) { if get_attr::<String>(&v.w, "_zgoda").is_some_and(|h| !h.is_empty()) { set_attr(&v.w, "_zgoda", String::new()); self.consent_chip(); } }
    pub(crate) fn consent_chip(&self) { let on = self.feature("consent") && self.cur().is_some_and(|t| !t.on_home()) && self.web().is_some_and(|v| said_no(&v)); let c = self.ui.consent; if c.isVisibleTo(self.ui.address) != on { c.setVisible(on); self.fit_chips(); } }
    pub fn consent_on(&self, s: &str) -> bool { !self.store.settings.get("consent_off").l().has_str(s) }
    pub fn set_consent_on(&self, s: &str, on: bool) {
        let mut l = self.store.settings.get("consent_off").l().strs(); l.retain(|x| x != s); if !on { l.push(s.to_owned()); } self.store.settings.set("consent_off", l.iter().map(|x| V::from(&x[..])).collect::<List>()); self.store.save_soon(); self.apply_consent();
    }
    /// Strona pyta jeszcze raz: Luna kasuje tylko jej zapamiętaną odpowiedź i na trzy minuty się nie wtrąca.
    pub fn consent_ask(&self) {
        let Some(v) = self.web() else { return }; let s = site(&v.url()); ONCE.with(|o| o.borrow_mut().push(s.clone())); self.apply_consent(); ask_consent_again(&v);
        self.later(180_000, move |b| { ONCE.with(|o| o.borrow_mut().retain(|x| *x != s)); b.apply_consent(); });
    }
    pub(crate) fn consent_popup(&self) {
        let Some(v) = self.web() else { return }; let (s, host) = (site(&v.url()), host_of(&v.url())); let f = QFrame::new_Widget_WindowType(self.w, Qt::WindowType::Popup); f.setObjectName(b"tabpop"); f.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true); f.setFixedWidth(348);
        let l = QVBoxLayout::new_Widget(f); l.setContentsMargins(20, 18, 20, 18); l.setSpacing(6); l.addWidget(lbl(&host, "h3")); l.addWidget(lbl_wrap("Luna odmówiła zgody na reklamy i śledzenie. Koszyk i logowanie działają normalnie.", "muted2")); l.addSpacing(6);
        let line = |t: &str, on: bool, f: Rc<dyn Fn(bool)>| { let w = QWidget::new(); w.setObjectName(b"clear"); let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(0, 6, 0, 6); h.addWidget_Widget_i(lbl(t, ""), 1); h.addWidget(switch(on, move |x| f(x))); l.addWidget(w); };
        let (me, k) = (self, s.clone()); line("Odmawiaj na tej stronie", self.consent_on(&s), Rc::new(bind!(me, |on| me.set_consent_on(&k, on)))); line("Odmawiaj wszędzie", self.feature("consent"), Rc::new(bind!(me, |on| { me.store.set_feature("consent", on); })));
        l.addSpacing(8); let b = QPushButton::new_s("Pokaż pytanie strony"); no_auto_default(&b); hand(&b); b.on_clicked(bind!(me, |_c| { f.close(); me.consent_ask(); })); l.addWidget(b);
        f.adjustSize(); let c = self.ui.consent; f.move_(&c.mapToGlobal(&QPoint::new_i_i(c.width() - 348, c.height() + 8))); f.show(); b.setFocus();
    }
    #[doc(hidden)] pub fn test_consent(&self) -> bool { self.ui.consent.isVisible() }
}
