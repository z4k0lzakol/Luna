//! Pasek „Znajdź na stronie”.
use crate::hooks::HomeBrowser;
use luna_core::{qt::*, *};
use luna_ui::*;
use std::rc::Rc;

class! {
    /// Znajdź na stronie (Ctrl+F): liczba trafień, poprzednie / następne, Esc zamyka.
    pub struct FindBar(QFrame) { b: Rc<dyn HomeBrowser>, pub edit: QLineEdit, pub count: QLabel, t: QTimer, /** Tekst, którego naprawdę szuka strona. */ pub asked: Signal<String> }
}
impl FindBar {
    pub fn new(browser: Rc<dyn HomeBrowser>) -> FindBar {
        let w = QFrame::new(); subclass(&w, "FindBar"); w.setObjectName(b"notice"); w.hide();
        let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(16, 5, 10, 5); h.setSpacing(6);
        let ic = QLabel::new(); ic.setPixmap(&glyph_c("search", "#ececec").pixmap_i_i(18, 18)); h.addWidget(ic);
        let edit = QLineEdit::new(); edit.setObjectName(b"splitaddr"); edit.setPlaceholderText("Znajdź na stronie…"); edit.setMaximumWidth(340);
        let count = lbl("", "muted2"); h.addWidget(edit); h.addWidget(count); h.addStretch();
        let t = QTimer::new_Object(w); t.setSingleShot(true); let me = FindBar::make(w, browser, edit, count, t, Signal::new());
        // jedna albo dwie litery trafiają na długich stronach w tysiące miejsc, więc szukanie chwilę czeka na resztę słowa
        t.on_timeout(bind!(me, | | me.find(false))); edit.on_textChanged(bind!(me, |s| if s.is_empty() { me.find(false) } else { me.t.start_i(if s.chars().count() < 3 { 200 } else { 60 }) })); edit.on_returnPressed(bind!(me, | | me.find(false)));
        for (i, (kind, tip)) in [("forward", "Następne (Enter)"), ("back", "Poprzednie (Shift+Enter)"), ("close", "Zamknij (Esc)")].into_iter().enumerate() {
            let b = QToolButton::new(); b.setIcon(&glyph(kind)); b.setIconSize(&QSize::new_i_i(16, 16)); b.setFixedSize_i_i(26, 26); b.setToolTip(tip);
            b.on_clicked(bind!(me, |_| if i == 2 { me.close_bar() } else { me.find(i == 1) })); h.addWidget(b);
        }
        shortcut("Escape", edit, bind!(me, | | me.close_bar()));
        shortcut("Shift+Return", edit, bind!(me, | | me.find(true))); me
    }
    pub fn open(&self) { self.w.show(); self.edit.setFocus(); self.edit.selectAll(); if !self.edit.text().is_empty() { self.find(false); } }
    /// `back` – poprzednie trafienie.
    pub fn find(&self, back: bool) {
        self.t.stop(); let Some(v) = self.b.find_page() else { self.count.setText("Brak strony"); return };
        let me = self.clone(); self.asked.emit(self.edit.text());
        v.find(&self.edit.text(), if back { QWebEnginePageE::FindFlag::FindBackward } else { 0 }, bind!(me, |act, n| me.result(act, n)));
    }
    /// Wynik szukania: numer bieżącego trafienia i liczba wszystkich.
    pub fn result(&self, active: i64, n: i64) { self.count.setText(&if n != 0 { format!("{active} z {n}") } else if self.edit.text().is_empty() { String::new() } else { "Brak wyników".into() }); }
    pub fn close_bar(&self) { self.t.stop(); if let Some(v) = self.b.find_page() { v.find_clear(); } self.w.hide(); }
}
