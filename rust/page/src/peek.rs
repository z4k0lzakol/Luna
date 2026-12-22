//! Podgląd linku (Shift+klik) i wysuwany pasek trybu kompaktowego.
use crate::*;
use luna_base::{Store, host_of};
use luna_core::{qt::*, *};
use luna_ui::{glyph, hand, lbl, rgba, sub_widget};
use std::{cell::RefCell, rc::Rc};

class! {
    /// Pływające okienko z podglądem linku nad stroną; Esc / klik obok zamyka, przyciski: do karty albo do podziału.
    pub struct PeekOverlay(QWidget) { b: Rc<dyn PageBrowser>, url: RefCell<String>, container: RefCell<String>, pub card: QFrame, pub title: QLabel, view: RefCell<Option<WebView>>, v: QVBoxLayout }
}
impl PeekOverlay {
    /// parent: `centralWidget()` okna.
    pub fn new(parent: impl Ptr<QWidget>, browser: Rc<dyn PageBrowser>) -> PeekOverlay {
        let w = sub_widget("PeekOverlay", parent); w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_StyledBackground, true); w.setStyleSheet("PeekOverlay{background:rgba(0,0,0,150);}");
        let card = QFrame::new_Widget(w); card.setObjectName(b"tabpop"); let sh = QGraphicsDropShadowEffect::new_Object(card); sh.setBlurRadius(40.0); sh.setOffset_f_f(0.0, 10.0); sh.setColor(&rgba(0, 0, 0, 200)); card.setGraphicsEffect(sh);
        let v = QVBoxLayout::new_Widget(card); v.setContentsMargins(8, 8, 8, 8); v.setSpacing(6); let head = QHBoxLayout::new(); let title = lbl("", "h3"); head.addWidget_Widget_i(title, 1);
        let me = PeekOverlay::make(w, browser, RefCell::default(), RefCell::default(), card, title, RefCell::new(None), v);
        for (kind, tip, f) in [("plus", "Otwórz w nowej karcie", Self::to_tab as fn(&Self)), ("split", "Otwórz w podziale ekranu", Self::to_split), ("close", "Zamknij podgląd (Esc)", Self::close_peek)] {
            let b = QToolButton::new(); b.setIcon(&glyph(kind)); b.setIconSize(&QSize::new_i_i(20, 20)); b.setFixedSize_i_i(30, 30); b.setToolTip(tip); hand(&b); b.on_clicked(bind!(me, |_| f(&me))); head.addWidget(b);
        }
        v.addLayout(head); shortcut("Esc", w, bind!(me, | | me.close_peek()));
        w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); me.place(); })); w.set_mousePressEvent(bind!(me, |e| if !me.card.geometry().contains(&e.position().toPoint()) { me.close_peek(); }));
        w.hide(); me
    }
    pub fn view(&self) -> Option<WebView> { self.view.borrow().clone() }
    pub fn open(&self, url: &str, container: &str) {
        *self.url.borrow_mut() = url.into(); *self.container.borrow_mut() = container.into();
        let view = match self.view().filter(|v| v.container == container) { Some(v) => v, None => {
            if let Some(v) = self.view.take() { v.w.deleteLater(); }
            let v = WebView::new(Nil, container); let me = self.clone(); v.link_requested.connect(self.w, bind!(me, |u| { let c = me.container.borrow().clone(); me.b.open_url_new_tab(&u, &c); }));
            v.w.on_titleChanged(bind!(me, |t| me.title.setText(&t.chars().take(90).collect::<String>()))); self.v.addWidget_Widget_i(v.w, 1); *self.view.borrow_mut() = Some(v.clone()); v
        } };
        self.title.setText(&host_of(url)); view.w.setUrl(&QUrl::new_s(url)); self.w.setGeometry(&self.w.parentWidget().rect()); self.place(); self.w.show(); self.w.raise_(); view.w.setFocus();
    }
    fn place(&self) { let r = self.w.rect(); let (w, h) = ((r.width() as f64 * 0.78) as i64, (r.height() as f64 * 0.84) as i64); self.card.setGeometry_i_i_i_i((r.width() - w).div_euclid(2), (r.height() - h).div_euclid(2) + 10, w, h); }
    pub fn current_url(&self) -> String { self.view().map(|v| v.w.url()).filter(|u| u.isValid()).map(|u| u.toString()).unwrap_or_else(|| self.url.borrow().clone()) }
    pub fn close_peek(&self) { self.w.hide(); if let Some(v) = self.view() { v.w.setUrl(&QUrl::new_s("about:blank")); } }   // zwolnij stronę (dźwięk, pamięć)
    pub fn to_tab(&self) { let (u, c) = (self.current_url(), self.container.borrow().clone()); self.close_peek(); self.b.open_url_new_tab(&u, &c); }
    pub fn to_split(&self) { let u = self.current_url(); self.close_peek(); self.b.open_in_split(&u); }
}

class! {
    /// Tryb kompaktowy: pasek narzędzi wysuwa się, gdy mysz jest nad paskiem kart, i chowa 0,7 s po jej zjechaniu (nie chowa się
    /// przy pisaniu w pasku adresu ani przy otwartym menu). Tylko zdarzenia – bez odpytywania.
    pub struct CompactHover(QObject) { store: Store, tool: QWidget, strip: QWidget, address: QWidget, t: QTimer }
}
impl CompactHover {
    /// Filtr zdarzeń do podpięcia: `widżet.installEventFilter(hover.w)`.
    pub fn new(parent: impl Ptr<QObject>, store: &Store, tool: &QWidget, strip: &QWidget, address: &QWidget) -> CompactHover {
        let w = QObject::new_Object(parent); let t = QTimer::new_Object(w); t.setSingleShot(true); let me = CompactHover::make(w, store.clone(), *tool, *strip, *address, t); t.on_timeout(bind!(me, | | me.maybe_hide()));
        w.set_eventFilter(bind!(me => false, |_o, e| { if me.on() { match e.type_() { QEventE::Type::Enter => { me.t.stop(); me.tool.show(); } QEventE::Type::Leave => me.hide_later(), _ => {} } } false })); me
    }
    fn on(&self) -> bool { self.store.settings.get("compact").truthy() }
    pub fn hide_later(&self) { self.t.start_i(700); }
    fn maybe_hide(&self) {
        if !self.on() { return; }
        if self.tool.underMouse() || self.strip.underMouse() || self.address.hasFocus() || !QApplication::activePopupWidget().is_null() { self.hide_later(); return; }
        self.tool.hide();
    }
}
