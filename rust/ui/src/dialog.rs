//! Okna w stylu Luny: `LunaDialog`, pytania, pole tekstowe, „O Lunie”, pasek powiadomień, podpis na ekranie głównym, elementy ustawień.
use crate::{anim::FluidAnimation, ext::*, frame::SmoothScroll, icons::*, layout::*, rnd::PyRandom, rows::EmptyState, text::*};
use luna_base::{fit_size, fit_size_frac, strip, txt};
use luna_core::{qt::*, *};
use std::{cell::{Cell, RefCell}, rc::Rc};
use Qt::{AlignmentFlag as Al, MouseButton::LeftButton};

/// Nagłówek okna, za który można je przeciągać.
pub fn drag_bar() -> QWidget {
    let w = sub_widget("DragBar", Nil); w.setObjectName(b"setHead"); w.setAttribute(Qt::WidgetAttribute::WA_StyledBackground);
    w.set_mousePressEvent(move |e| if e.button() == LeftButton { w.window().system_move(); }); w
}
/// Ikona w nagłówku okna: nazwa z `glyph`, gotowy obrazek albo nic.
#[derive(Clone, Default)]
pub enum DlgIcon { #[default] None, Glyph(String), Pixmap(QPixmap) }
impl From<&str> for DlgIcon { fn from(s: &str) -> Self { DlgIcon::Glyph(s.into()) } }
impl From<QPixmap> for DlgIcon { fn from(p: QPixmap) -> Self { DlgIcon::Pixmap(p) } }
/// Element dolnego rzędu okna: przycisk (tekst, funkcja, główny) albo gotowy widżet.
#[derive(Clone)]
pub enum Foot { Btn(String, Rc<dyn Fn()>, bool), Widget(QWidget) }
/// Zwykły przycisk.
pub fn btn(text: &str, f: impl Fn() + 'static) -> Foot { Foot::Btn(text.into(), Rc::new(f), false) }
/// Przycisk główny (jasny).
pub fn primary(text: &str, f: impl Fn() + 'static) -> Foot { Foot::Btn(text.into(), Rc::new(f), true) }

class! {
    /// Wspólny wygląd okien Luny (historia, pobrane, menedżer zadań, kopia, import…): bez systemowej ramki, ciemny
    /// nagłówek do przeciągania z ikoną, tytułem, opcjonalnym polem (np. wyszukiwarką) i krzyżykiem; pod nim opis, treść
    /// i przyciski na dole (główny – jasny). Esc zamyka; róg w prawym dolnym rogu zmienia rozmiar.
    pub struct LunaDialog(QDialog) {
        pub head: QHBoxLayout, pub title_lbl: QLabel, pub xbtn: QToolButton, pub body: QVBoxLayout, pub sub: QLabel, pub grip: QSizeGrip,
        sp: Cell<bool>, stack: Cell<QStackedWidget>, empty: RefCell<Option<EmptyState>>,
    }
}
/// Ustawienia okna: `DlgOpts { size: (760, 560), ..DlgOpts::default() }`.
pub struct DlgOpts<'a> { pub size: (i64, i64), pub subtitle: &'a str, pub modal: bool }
impl Default for DlgOpts<'_> { fn default() -> Self { DlgOpts { size: (640, 520), subtitle: "", modal: true } } }
impl LunaDialog {
    pub fn new(parent: impl Ptr<QWidget>, title: &str, icon: impl Into<DlgIcon>, o: DlgOpts) -> LunaDialog {
        let w = QDialog::new_Widget(parent); w.setObjectName(b"settings"); w.setWindowTitle(title);
        w.setWindowFlag_WindowType_b(Qt::WindowType::FramelessWindowHint, true); w.setModal(o.modal);
        w.resize(&fit_size(o.size.0, o.size.1)); w.setMinimumSize(&fit_size_frac(o.size.0.min(440), o.size.1.min(260), 0.8));
        let root = QVBoxLayout::new_Widget(w); root.setContentsMargins(1, 1, 1, 1); root.setSpacing(0);
        let bar = drag_bar(); let head = QHBoxLayout::new_Widget(bar); head.setContentsMargins(EDGE, 8, 18, 8); head.setSpacing(8);
        let pm = match icon.into() { DlgIcon::None => None, DlgIcon::Glyph(g) => Some(glyph_c(&g, "#ececec").pixmap_i_i(20, 20)), DlgIcon::Pixmap(p) => Some(p) };
        if let Some(pm) = pm { let ic = QLabel::new(); ic.setFixedSize_i_i(20, 20); ic.setPixmap(&pm); head.addWidget(ic); head.addSpacing(2); }
        let title_lbl = lbl(title, "h1"); head.addWidget(title_lbl); head.addSpacing(10); head.addStretch_i(1);
        let xbtn = QToolButton::new(); xbtn.setIcon(&glyph("close")); xbtn.setIconSize(&QSize::new_i_i(20, 20)); xbtn.setFixedSize_i_i(32, 32); xbtn.setToolTip("Zamknij (Esc)"); hand(&xbtn);
        xbtn.on_clicked(move |_| w.reject()); head.addWidget(xbtn); root.addWidget(bar);
        let body = QVBoxLayout::new(); body.setContentsMargins(EDGE, 20, EDGE, 20); body.setSpacing(12);
        let sub = lbl_wrap(o.subtitle, "muted2"); body.addWidget(sub); root.addLayout_Layout_i(body, 1); sub.setVisible(!o.subtitle.is_empty());
        let grip = QSizeGrip::new(w); grip.setFixedSize_i_i(16, 16);
        w.set_resizeEvent(move |e| { w.base_resizeEvent(e); grip.move_i_i(w.width() - 17, w.height() - 17); grip.raise_(); }); animate_window(&w);
        LunaDialog::make(w, head, title_lbl, xbtn, body, sub, grip, Cell::new(true), Cell::new(QStackedWidget::null()), RefCell::default())
    }
    /// Pole w nagłówku przed krzyżykiem (fill – zajmuje wolne miejsce, np. wyszukiwarka).
    pub fn head_widget(&self, w: &QWidget, fill: bool) {
        if fill && self.sp.replace(false) {   // rozpórka stoi tuż przed krzyżykiem albo wcześniej dodanymi polami
            let it = (0..self.head.count()).rev().map(|i| self.head.itemAt(i)).find(|it| it.widget().is_null() && it.layout().is_null());
            if let Some(it) = it { self.head.removeItem(&it); it.delete(); }
        }
        self.head.insertWidget_i_Widget_i(self.head.indexOf(self.xbtn), w, fill as i64);
    }
    /// Lista / drzewo w zaokrąglonym panelu z pustym stanem (`show_empty`).
    pub fn panel(&self, widget: &QWidget, empty_kind: &str, empty_title: &str, empty_hint: &str) -> QFrame {
        let fr = QFrame::new(); fr.setObjectName(b"dlgpanel"); let lay = QVBoxLayout::new_Widget(fr); lay.setContentsMargins(8, 8, 8, 8);
        let st = QStackedWidget::new(); st.setObjectName(b"clear"); let e = EmptyState::new(empty_kind, empty_title, empty_hint);
        st.addWidget(widget); st.addWidget(e.w); lay.addWidget(st); self.body.addWidget_Widget_i(fr, 1);
        if widget.inherits("QAbstractScrollArea") { gutter(&QAbstractScrollArea(widget.0), &lay, 8); } self.stack.set(st); *self.empty.borrow_mut() = Some(e); fr
    }
    pub fn empty(&self) -> Option<EmptyState> { self.empty.borrow().clone() }
    /// Pokazuje pusty stan zamiast listy; `text` = (tytuł, podpowiedź).
    pub fn show_empty(&self, on: bool, text: Option<(&str, &str)>) {
        if let (Some((t, h)), Some(e)) = (text, self.empty()) { e.set_text(t, h); }
        self.stack.get().setCurrentIndex(on as i64);
    }
    pub fn section(&self, text: &str) -> QLabel { if self.body.count() > 1 { self.body.addSpacing(12); } let w = lbl(&text.to_uppercase(), "seclabel"); self.body.addWidget(w); w }
    /// Przyciski na dole: lewa grupa, odstęp, prawa grupa. Zwraca same przyciski, po kolei.
    pub fn footer(&self, left: Vec<Foot>, right: Vec<Foot>) -> Vec<QPushButton> {
        self.body.addSpacing(8); let row = QHBoxLayout::new(); row.setSpacing(8); let mut out = vec![]; let none = right.is_empty();
        for (i, g) in [left, right].into_iter().enumerate() {
            if i == 1 { row.addStretch_i(1); }
            for s in g { match s {
                Foot::Widget(w) => row.addWidget(w),
                Foot::Btn(t, f, main) => { let b = QPushButton::new_s(&t); hand(&b); if main { b.setObjectName(b"primary"); } b.on_clicked(move |_| f()); row.addWidget(b); out.push(b); }
            } }
        }
        if none { row.addStretch_i(1); }
        self.body.addLayout(row); out
    }
    /// Wysokość okna według treści (nie większa niż ekran).
    pub fn fit(&self) { fit_height(&self.w, false); self.w.setMinimumSize_i_i(self.w.width(), self.w.height()); }
    /// Powiększa okno, gdy treść urosła (np. pojawił się komunikat).
    pub fn grow(&self) { fit_height(&self.w, true); self.w.setMinimumHeight(self.w.height()); }
    /// Pokazuje okno i czeka; true – zaakceptowane.
    pub fn exec(&self) -> bool { self.w.exec() == QDialogE::DialogCode::Accepted }
}

/// Okno pytania bez pokazywania (do `luna_confirm` i podglądu).
pub fn confirm_dialog(parent: impl Ptr<QWidget>, title: &str, text: &str, yes: &str, icon: &str) -> LunaDialog {
    let d = LunaDialog::new(parent, title, icon, DlgOpts { size: (460, 210), ..DlgOpts::default() }); let w = d.w;
    d.sub.setText(text); d.sub.setVisible(true); d.body.addStretch_i(1); d.footer(vec![], vec![btn("Anuluj", move || w.reject()), primary(yes, move || w.accept())]); d.fit(); d
}
/// Pytanie w stylu Luny (zamiast systemowego okienka). W Pythonie domyślnie yes="Tak", icon="help".
pub fn luna_confirm(parent: impl Ptr<QWidget>, title: &str, text: &str, yes: &str, icon: &str) -> bool { let d = confirm_dialog(parent, title, text, yes, icon); let ok = d.exec(); d.w.deleteLater(); ok }
/// Okno z polem tekstowym bez pokazywania: (okno, pole).
pub fn prompt_dialog(parent: impl Ptr<QWidget>, title: &str, label: &str, text: &str, icon: &str) -> (LunaDialog, QLineEdit) {
    let d = LunaDialog::new(parent, title, icon, DlgOpts { size: (480, 230), ..DlgOpts::default() }); let w = d.w;
    d.sub.setText(label); d.sub.setVisible(true); d.body.setSpacing(6);
    let e = QLineEdit::new_s(text); e.setObjectName(b"glassin"); e.selectAll(); d.body.addWidget(e); d.body.addStretch_i(1);
    let b = d.footer(vec![], vec![btn("Anuluj", move || w.reject()), primary("Zapisz", move || w.accept())]);
    e.on_returnPressed(move || w.accept());
    if let Some(&ok) = b.get(1) { ok.setEnabled(!strip(text).is_empty()); e.on_textChanged(move |s| ok.setEnabled(!strip(&s).is_empty())); }
    d.fit(); e.setFocus(); (d, e)
}
/// Pole tekstowe w stylu Luny (zamiast systemowego okienka); zwraca tekst albo None. W Pythonie domyślnie text="", icon="edit".
pub fn luna_prompt(parent: impl Ptr<QWidget>, title: &str, label: &str, text: &str, icon: &str) -> Option<String> {
    let (d, e) = prompt_dialog(parent, title, label, text, icon); let ok = d.exec(); let t = strip(&e.text()).to_owned(); d.w.deleteLater(); (ok && !t.is_empty()).then_some(t)
}
/// O Lunie: logo, wersja silnika, linki. `open` otwiera adres w nowej karcie.
pub fn about_dialog(parent: impl Ptr<QWidget>, open: impl Fn(&str) + 'static) -> LunaDialog {
    let d = LunaDialog::new(parent, "O Lunie", "help", DlgOpts { size: (500, 400), ..DlgOpts::default() }); let w = d.w;
    d.body.addStretch_i(1); let lg = QLabel::new(); lg.setPixmap(&logo_pixmap(64)); lg.setFixedSize_i_i(64, 64); d.body.addWidget_Widget_i_AlignmentFlag(lg, 0, Al::AlignHCenter);
    let t = lbl("Luna", "h1"); t.setAlignment(Al::AlignCenter); d.body.addWidget(t);
    for (text, cls) in [("Lekka przeglądarka z kafelkami, widgetami, blokadą reklam i asystentem AI.".to_owned(), "muted2"), (format!("Silnik Chromium {} (Qt WebEngine)", chromium_version()), "muted"),
        ("Wolne oprogramowanie na licencji GNU GPL v3 – bez żadnej gwarancji. Korzystając z Luny, akceptujesz regulamin.".to_owned(), "muted")] { let l = lbl_wrap(&text, cls); l.setAlignment(Al::AlignCenter); d.body.addWidget(l); }
    d.body.addStretch_i(1); let open = Rc::new(open); let o2 = open.clone();
    d.footer(vec![btn("Polityka prywatności", move || { open(txt::PRIVACY_URL); w.accept(); }), btn("Regulamin i licencje", move || { o2(txt::TERMS_URL); w.accept(); })], vec![primary("OK", move || w.accept())]); d.fit(); d
}

/// Wiersz ustawień: tytuł, opis i przełącznik.
pub fn switch_row(title: &str, desc: &str, checked: bool, on_toggle: impl Fn(bool) + 'static) -> QWidget { row(title, desc, switch(checked, on_toggle)) }
pub(crate) fn scroll_area(inner: &QWidget) -> SmoothScroll {
    let s = SmoothScroll::new(); let a = s.w; a.setWidgetResizable(true); a.setFrameShape(QFrameE::Shape::NoFrame); a.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff);
    a.viewport().setAutoFillBackground(false); a.setWidget(inner); s
}
/// Przewijana strona ustawień; pasek przewijania mieści się w prawym marginesie strony.
pub fn scroll_page(inner: &QWidget) -> SmoothScroll { let s = scroll_area(inner); gutter(&s.w, &inner.layout(), EDGE); s }
/// Treść strony ustawień z tytułem: (widget, układ). Dalej: `section`, `add_row`.
pub fn page_box(title: &str, subtitle: &str) -> (QWidget, QVBoxLayout) {
    let w = QWidget::new(); w.setObjectName(b"clear"); let l = QVBoxLayout::new_Widget(w); l.setContentsMargins(EDGE, EDGE, EDGE, EDGE); l.setSpacing(0);
    l.addWidget(lbl(title, "h1")); if !subtitle.is_empty() { l.addSpacing(4); l.addWidget(lbl_wrap(subtitle, "muted2")); } (w, l)
}
/// Część strony ustawień z własnym tytułem (kilka takich części tworzy jeden dział): (widget, układ).
pub fn part_box(title: &str, subtitle: &str) -> (QWidget, QVBoxLayout) {
    let w = QWidget::new(); w.setObjectName(b"clear"); let l = QVBoxLayout::new_Widget(w); l.setContentsMargins(0, EDGE, 0, 0); l.setSpacing(0);
    l.addWidget(lbl(title, "h2")); if !subtitle.is_empty() { l.addSpacing(4); l.addWidget(lbl_wrap(subtitle, "muted2")); } (w, l)
}

/// Przycisk paska powiadomień: (tekst, funkcja albo None – tylko zamknij, główny).
pub type Action = (String, Option<Rc<dyn Fn()>>, bool);
class! {
    /// Pasek pod narzędziami: pytanie (np. „Zapisać hasło?”) z przyciskami albo krótka informacja.
    pub struct NoticeBar(QFrame) { pub ic: QLabel, pub text: QLabel, pub btns: QHBoxLayout, t: QTimer, /** Pytania (tekst, przyciski, ikona) czekające, aż użytkownik odpowie na bieżące. */ pub queue: RefCell<Vec<(String, Vec<Action>, String)>> }
}
impl NoticeBar {
    pub fn new() -> NoticeBar {
        let w = QFrame::new(); w.setObjectName(b"notice"); w.hide(); let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(16, 6, 10, 6); h.setSpacing(6);
        let ic = QLabel::new(); ic.setPixmap(&glyph_c("key", "#ececec").pixmap_i_i(18, 18)); ic.setFixedSize_i_i(20, 20); let text = lbl("", "h3"); h.addWidget(ic); h.addWidget_Widget_i(text, 1);
        let btns = QHBoxLayout::new(); btns.setSpacing(6); h.addLayout(btns); let t = QTimer::new_Object(w); t.setSingleShot(true); t.on_timeout(move || w.hide());
        NoticeBar::make(w, ic, text, btns, t, RefCell::default())
    }
    /// Na pasku jest pytanie, na które użytkownik jeszcze nie odpowiedział.
    pub fn asking(&self) -> bool { self.w.isVisible() && self.btns.count() > 0 }
    fn next(&self) { if self.asking() { return; } let q = { let mut q = self.queue.borrow_mut(); (!q.is_empty()).then(|| q.remove(0)) }; if let Some((text, actions, icon)) = q { self.ask(&text, actions, &icon); } }
    /// Pytanie o zapis (`Browser._ask_save`): gdy na pasku jest już inne (np. o hasło z tego samego formularza), czeka na swoją kolej.
    pub fn ask_or_queue(&self, text: &str, actions: Vec<Action>, icon: &str) {
        if !self.asking() || self.text.text() == text { return self.ask(text, actions, icon); }
        let mut q = self.queue.borrow().clone(); q.retain(|x| x.0 != text); let n = q.len().saturating_sub(2); q.drain(..n); q.push((text.into(), actions, icon.into())); let old = self.queue.replace(q); drop(old);
    }
    fn clear(&self) { while self.btns.count() > 0 { let it = self.btns.takeAt(0); let w = it.widget(); if !w.is_null() { w.deleteLater(); } it.delete(); } }
    pub fn set_icon(&self, kind: &str) { self.ic.setPixmap(&glyph_c(kind, "#ececec").pixmap_i_i(18, 18)); }
    /// Pytanie z przyciskami; każdy zamyka pasek. W Pythonie domyślnie icon="key".
    pub fn ask(&self, text: &str, actions: Vec<Action>, icon: &str) {
        self.t.stop(); self.clear(); self.text.setText(text); self.set_icon(icon); let w = self.w;
        for (label, f, main) in actions {
            let b = QPushButton::new_s(&label); if main { b.setObjectName(b"primary"); }
            let me = self.clone(); b.on_clicked(bind!(me, |_c| { w.hide(); if let Some(f) = &f { f(); } let me = me.clone(); single_shot(0, bind!(me, | | me.next())) })); self.btns.addWidget(b);
        }
        w.show();
    }
    /// Informacja na `ms` milisekund (w Pythonie domyślnie 6000).
    pub fn info(&self, text: &str, ms: i64, icon: &str) { self.clear(); self.text.setText(text); self.set_icon(icon); self.w.show(); self.t.start_i(ms); }
}
impl Default for NoticeBar { fn default() -> Self { NoticeBar::new() } }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Idle, Out, In }
class! {
    /// Podpis nad wyszukiwarką – zmienia się co kilka sekund (płynne przejście); klik = następny.
    pub struct Caption(QLabel) { pool: Vec<String>, i: Cell<usize>, phase: Cell<Phase>, pub anim: FluidAnimation, pub timer: QTimer }
}
impl Caption {
    pub fn new() -> Caption {
        let w = QLabel::new(); w.setObjectName(b"headline"); w.setWordWrap(true); w.setMinimumHeight(46); w.setAlignment(Al::AlignCenter); w.setTextFormat(Qt::TextFormat::RichText); hand(&w);
        let h = QDateTime::currentDateTime().toString_s("H").parse().unwrap_or(12);
        let mut pool = vec![Caption::greeting(h).to_owned()]; pool.extend(PyRandom::seeded().shuffled(&txt::CAPTIONS().l().strs())); w.setText(&pool[0]);
        let eff = QGraphicsOpacityEffect::new_Object(w); w.setGraphicsEffect(eff);
        let anim = FluidAnimation::new(&eff, "opacity", &w); anim.set_duration(380); anim.set_easing(QEasingCurveE::Type::InOutSine);   // przenikanie podpisu bez „skoku” jasności
        let timer = QTimer::new_Object(w); let me = Caption::make(w, pool, Cell::new(0), Cell::new(Phase::Idle), anim, timer);
        me.anim.finished.connect(w, bind!(me, |_x| me.step())); timer.on_timeout(bind!(me, | | me.next()));
        w.set_showEvent(bind!(me, |e| { me.timer.start_i(9000); me.w.base_showEvent(e); }));
        w.set_hideEvent(bind!(me, |e| { me.timer.stop(); me.w.base_hideEvent(e); }));
        w.set_mousePressEvent(bind!(me, |_e| me.next())); me
    }
    /// Powitanie zależne od godziny.
    pub fn greeting(h: i64) -> &'static str {
        match h { 5..=11 => "Dzień dobry. Od czego <u>zaczniemy</u>?", 12..=17 => "Miłego dnia. Dokąd <u>dziś</u>?", 18..=22 => "Dobry wieczór. Co dziś <u>odkryjesz</u>?", _ => "Jeszcze nie śpisz? Zostań w <u>spokoju</u>." }
    }
    pub fn phase(&self) -> Phase { self.phase.get() }
    pub fn pool(&self) -> &[String] { &self.pool }
    /// Następny podpis (gdy poprzednie przejście się skończyło).
    pub fn next(&self) { if self.phase.get() != Phase::Idle || !self.w.isVisible() { return; } self.phase.set(Phase::Out); self.anim.set_start(1.0); self.anim.set_end(0.0); self.anim.start(); }
    fn step(&self) {
        if self.phase.get() != Phase::Out { self.phase.set(Phase::Idle); return; }
        let i = (self.i.get() + 1) % self.pool.len(); self.i.set(i); self.w.setText(&self.pool[i]);
        self.phase.set(Phase::In); self.anim.set_start(0.0); self.anim.set_end(1.0); self.anim.start();
    }
}
impl Default for Caption { fn default() -> Self { Caption::new() } }
