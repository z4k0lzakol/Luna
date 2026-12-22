//! Podział ekranu: uchwyt, rozdzielacz i jedna strona podziału z nagłówkiem albo wyborem karty.
use crate::{ext::*, *};
use luna_base::{host_of, strip, txt::TAB_MIME};
use luna_core::{qt::*, *};
use luna_home::tab_icon;
use luna_page::WebView;
use luna_ui::*;
use std::{cell::{Cell, OnceCell, RefCell}, rc::Rc};
use {QSizePolicyE::Policy, Qt::{ItemDataRole::UserRole, Orientation, WidgetAttribute as Wa}};

/// Uchwyt podziału: cienka pigułka pośrodku, jaśniejsza pod kursorem; dwuklik wyrównuje strony 50/50.
fn split_handle(s: QSplitter) -> QSplitterHandle {
    let w = QSplitterHandle::new(s.orientation(), s); subclass(&w, "SplitHandle"); w.setMouseTracking(true); let hot = Rc::new(Cell::new(false));
    let h = hot.clone(); w.set_enterEvent(move |e| { h.set(true); w.update(); w.base_enterEvent(e); });
    let h = hot.clone(); w.set_leaveEvent(move |e| { h.set(false); w.update(); w.base_leaveEvent(e); });
    w.set_mouseDoubleClickEvent(move |_| { let s = w.splitter(); let n: i64 = s.sizes().iter().sum(); s.set_sizes(&[n / 2, n - n / 2]); });
    w.set_paintEvent(move |_| {
        let p = Pt::aa(&*w); p.no_pen(); p.brush(if hot.get() { "#8a8a8a" } else { "#2e2e2e" }); let (a, b) = (w.width() as f64, w.height() as f64);
        let r = if w.orientation() == Orientation::Horizontal { rf((a - 4.0) / 2.0, (b - 40.0) / 2.0, 4.0, 40.0) } else { rf((a - 40.0) / 2.0, (b - 4.0) / 2.0, 40.0, 4.0) };
        p.drawRoundedRect(&r, 2.0, 2.0);
    });
    w
}
/// `SplitView(orientacja)`
pub fn split_view(o: i64) -> QSplitter {
    let w = QSplitter::new_Orientation(o); subclass(&w, "SplitView"); w.setObjectName(b"split"); w.setChildrenCollapsible(false); w.setHandleWidth(10);
    w.setAttribute(Wa::WA_StyledBackground); w.set_createHandle(move || split_handle(w)); w
}

class! {
    /// Jedna strona podziału ekranu: cienki nagłówek (ikona, tytuł, akcje) i strona WWW – albo, gdy jeszcze pusta,
    /// wybór karty do dołączenia / pole adresu. Kliknięcie w stronę czyni ją aktywną (pasek adresu działa na nią).
    pub struct SplitSide(QFrame) {
        tab: W<Tab>, view: RefCell<Option<WebView>>, v: QVBoxLayout, pub ic: QLabel, pub title: QLabel,
        /// Przyciski nagłówka: dodaj, zamień, przewijaj razem, układ, odłącz, zamknij.
        btns: OnceCell<[QToolButton; 6]>, picker: Cell<QWidget>, /** Pole adresu i lista kart pustej strony. */ pub addr: Cell<QLineEdit>, pub list: Cell<QListWidget>, picks: RefCell<Vec<W<Tab>>>,
    }
}
impl SplitSide {
    pub fn new(tab: &Tab, view: Option<&WebView>) -> SplitSide {
        let w = QFrame::new(); subclass(&w, "SplitSide"); w.setObjectName(b"splitside"); w.setProperty("active", &false.into()); w.setMinimumSize_i_i(220, 160); w.setAcceptDrops(true);
        let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(1, 0, 1, 1); v.setSpacing(0);
        let head = QWidget::new(); head.setObjectName(b"splithead"); head.setFixedHeight(30);
        let h = QHBoxLayout::new_Widget(head); h.setContentsMargins(10, 2, 4, 0); h.setSpacing(2);
        let ic = QLabel::new(); ic.setFixedSize_i_i(16, 16); ic.setScaledContents(true);
        let title = QLabel::new_s("Nowa strona"); title.setObjectName(b"splittitle"); title.setSizePolicy_Policy_Policy(Policy::Ignored, Policy::Preferred);
        h.addWidget(ic); h.addSpacing(6); h.addWidget_Widget_i(title, 1);
        let me = SplitSide::make(w, tab.weak(), RefCell::new(None), v, ic, title, OnceCell::new(), Cell::new(QWidget::null()), Cell::new(QLineEdit::null()), Cell::new(QListWidget::null()), RefCell::default());
        let b = |kind: &str, tip: &str, f: fn(&Tab, &SplitSide)| {
            let b = QToolButton::new(); b.setObjectName(b"splitbtn"); b.setIcon(&glyph_c(kind, "#9a9a9a")); b.setIconSize(&QSize::new_i_i(15, 15));
            b.setFixedSize_i_i(26, 26); b.setToolTip(tip); hand(&b); b.on_clicked(bind!(me, |_c| if let Some(t) = me.tab() { f(&t, &me); })); h.addWidget(b); b
        };
        let _ = me.btns.set([
            b("plus", "Dodaj trzecią stronę", |t, _| { t.add_side(""); }), b("swap", "Zamień strony miejscami", |t, s| t.swap_split(Some(s))),
            b("scrollsync", "Przewijaj strony razem", |t, _| t.set_scroll_sync(!t.scroll_sync.get())), b("splitv", "Układ pionowy / poziomy", |t, _| t.turn_split()),
            b("external", "Odłącz do osobnej karty", |t, s| t.detach_side(s)), b("close", "Zamknij tę stronę", |t, s| t.close_side(s))]);
        v.addWidget(head);
        w.set_mousePressEvent(bind!(me, |e| { if let Some(t) = me.tab() { t.set_active_side(&me); } me.w.base_mousePressEvent(e); }));
        // karta upuszczona na nagłówek lub pustą stronę podziału
        w.set_dragEnterEvent(|e| { let d = QDropEvent(e.0); if d.mimeData().hasFormat(TAB_MIME) { d.acceptProposedAction(); } });
        w.set_dropEvent(bind!(me, |e| if e.mimeData().hasFormat(TAB_MIME) {
            e.acceptProposedAction();
            if let Some(o) = me.tab().and_then(|t| t.browser()).and_then(|b| tab_from_data(&*b, &e.mimeData().data(TAB_MIME))) { let (me, o) = (me.clone(), o.weak()); single_shot(0, bind!(me, | | if let (Some(t), Some(o)) = (me.tab(), o.up()) { t.adopt_tab(&me, &o); })); }
        }));
        match view { Some(x) => me.set_view(x), None => me.make_picker() } me
    }
    fn tab(&self) -> Option<Tab> { self.tab.up().filter(Tab::exists) }
    /// Strona WWW; None – strona podziału czeka na wybór.
    pub fn view(&self) -> Option<WebView> { self.view.borrow().clone().filter(|v| v.exists()) }
    pub fn exists(&self) -> bool { alive(self.w.0) }
    pub fn buttons(&self) -> [QToolButton; 6] { *self.btns.get().expect("przyciski powstają w new()") }
    pub fn set_active(&self, on: bool) {
        if V::from(self.w.property("active")) == V::Bool(on) { return; }
        self.w.setProperty("active", &on.into()); repolish(&self.w); repolish(&self.title);
        if let Some(c) = self.view().and_then(|v| PageCorners::of(&v)) { c.place(); }   // łuk ramki w rogach strony w kolorze aktywnej / nieaktywnej ramki
    }
    pub fn set_view(&self, view: &WebView) {
        let pk = self.picker.replace(QWidget::null()); if !pk.is_null() { self.addr.set(QLineEdit::null()); self.list.set(QListWidget::null()); pk.deleteLater(); }
        let old = self.view.replace(Some(view.clone())); drop(old); view.w.setParent(self.w); self.v.addWidget_Widget_i(view.w, 1); view.w.show(); self.refresh();
    }
    pub fn take_view(&self) -> Option<WebView> {
        let v = self.view.take().filter(|v| v.exists())?; self.v.removeWidget(v.w); v.w.setParent(Nil); Some(v)
    }
    pub fn refresh(&self) {
        let Some(tab) = self.tab() else { return }; let v = self.view();
        let t = v.as_ref().map(|v| { let t = v.w.title(); if t.is_empty() { host_of(&v.url()) } else { t } }).unwrap_or_default();
        self.title.setText(if t.is_empty() { "Nowa strona" } else { &t }); self.title.setToolTip(&plain_tip(&t));
        let ic = v.as_ref().map(|v| v.w.icon()).filter(|i| !i.isNull()).unwrap_or_else(luna_ui::site_logo); self.ic.setPixmap(&ic.pixmap_i_i(32, 32));
        let sides = tab.sides(); let n = sides.len() as i64; let at = sides.iter().position(|s| s == self); let i = at.unwrap_or(0) as i64; let j = if i + 1 < n { i + 1 } else { i - 1 };
        let [add, swap, sync, turn, out, _] = self.buttons();
        swap.setEnabled(j >= 0 && j < n && v.is_some() && sides[j as usize].view().is_some());
        swap.setToolTip(if n < 3 { "Zamień strony miejscami" } else if j > i { "Zamień z prawą stroną" } else { "Zamień z lewą stroną" });
        add.setVisible(sides.last() == Some(self) && n < Tab::MAX_SIDES as i64);
        let on = tab.scroll_sync.get(); sync.setIcon(&glyph_c("scrollsync", if on { "#ffffff" } else { "#9a9a9a" }));
        sync.setProperty("on", &on.into()); repolish(&sync); sync.setToolTip(if on { "Wspólne przewijanie: włączone (kliknij, aby wyłączyć)" } else { "Przewijaj strony razem" });
        let vert = tab.split().is_some_and(|s| s.orientation() == Orientation::Vertical);
        turn.setIcon(&glyph_c(if vert { "split" } else { "splitv" }, "#9a9a9a")); out.setVisible(v.is_some());
    }
    /// Pusta strona podziału: pole adresu i lista otwartych kart (wybrana karta przechodzi tu bez przeładowania).
    fn make_picker(&self) {
        let me = self.clone(); let pk = QWidget::new(); pk.setObjectName(b"clear"); self.picker.set(pk);
        let l = QVBoxLayout::new_Widget(pk); l.setContentsMargins(18, 14, 18, 14); l.setSpacing(10);
        let addr = QLineEdit::new(); addr.setObjectName(b"splitaddr"); addr.setPlaceholderText("Wpisz adres lub wyszukaj…"); self.addr.set(addr);
        addr.addAction_Icon_ActionPosition(&glyph("search"), QLineEditE::ActionPosition::LeadingPosition);
        addr.on_returnPressed(bind!(me, | | { let s = addr.text(); if !strip(&s).is_empty() && let Some(t) = me.tab() { t.load_side(&me, &s); } })); l.addWidget(addr);
        let lst = QListWidget::new(); lst.setObjectName(b"splitlist"); lst.setIconSize(&QSize::new_i_i(16, 16)); self.list.set(lst);
        lst.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff); lst.setTextElideMode(Qt::TextElideMode::ElideRight);
        let others = self.tab().and_then(|t| Some(t.browser()?.split_candidates(&t))).unwrap_or_default(); *self.picks.borrow_mut() = others.iter().map(|o| o.0.weak()).collect();
        for (i, (o, url)) in others.iter().enumerate() {
            let t = o.title_text(); let it = QListWidgetItem::new_Icon_s(&tab_icon(o.icon().as_ref(), None, false), if t.is_empty() { url } else { &t }); it.setToolTip(url); it.setData(UserRole, &(i as i64).into()); lst.addItem(it);
        }
        lst.on_itemClicked(bind!(me, |it| { let i = V::from(it.data(UserRole)).i() as usize; let o = me.picks.borrow().get(i).and_then(|o| o.up()); if let (Some(t), Some(o)) = (me.tab(), o) { t.adopt_tab(&me, &o); } }));
        l.addWidget(lbl(if others.is_empty() { "Brak innych otwartych kart – wpisz adres powyżej." } else { "Otwarte karty" }, "cap"));
        l.addWidget_Widget_i(lst, 1); lst.setVisible(!others.is_empty()); if others.is_empty() { l.addStretch(); }
        self.v.addWidget_Widget_i(pk, 1); self.refresh();
        single_shot(0, bind!(me, | | { let a = me.addr.get(); if !a.is_null() { a.setFocus(); } }));
    }
}
