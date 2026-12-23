//! Etykiety i przyciski skracające długi tekst, podpowiedzi, kwoty i rozmiary.
use crate::ext::*;
use luna_core::{qt::*, *};
use std::cell::RefCell;

pub fn elide_lines(fm: &QFontMetrics, full: &str, width: i64) -> String { full.split('\n').map(|x| fm.elidedText(x, Qt::TextElideMode::ElideRight, width.max(20))).collect::<Vec<_>>().join("\n") }
/// Etykieta skracająca długi tekst („…”) – nie rozpycha panelu (minimalna szerokość 0). Zwykły QLabel z własnym rysowaniem.
pub fn elide_label() -> QLabel {
    let w = QLabel::new();
    w.set_paintEvent(move |e| {
        if w.wordWrap() || w.textFormat() == Qt::TextFormat::RichText || w.textInteractionFlags() & 3 != 0 {   // 3 = zaznaczanie tekstu; domyślna flaga odnośników nie przeszkadza
            w.base_paintEvent(e); return; }
        let p = Pt::widget(&w); let r = w.contentsRect(); p.setPen(&w.palette().color(QPaletteE::ColorRole::WindowText));
        p.drawText_Rect_i_s(&r, w.alignment(), &w.fontMetrics().elidedText(&w.text(), Qt::TextElideMode::ElideRight, r.width()));
    });
    w.set_minimumSizeHint(move || QSize::new_i_i(0, w.base_minimumSizeHint().height())); w
}
/// Etykieta ze ścieżką skracaną w środku („C:\\Users\\…\\Pobrane”); pełna ścieżka w podpowiedzi.
pub fn path_label(before: &str, path: &str) -> QLabel {
    let w = lbl(&format!("{before}{path}"), "muted2"); w.setToolTip(&plain_tip(path)); let (b, p) = (before.to_owned(), path.to_owned());
    w.set_paintEvent(move |_| {
        let q = Pt::widget(&w); let r = w.contentsRect(); let fm = w.fontMetrics(); q.setPen(&w.palette().color(QPaletteE::ColorRole::WindowText));
        q.drawText_Rect_i_s(&r, w.alignment(), &format!("{b}{}", fm.elidedText(&p, 2 /* ElideMiddle */, r.width() - fm.horizontalAdvance(&b))));
    }); w
}
macro_rules! elide { ($(#[$m:meta])* $N:ident, $B:ident, $pad:expr) => {
    class! { $(#[$m])* pub struct $N($B) { full: RefCell<String> } }
    impl $N {
        pub fn new(text: &str) -> $N {
            let w = $B::new(); let me = $N::make(w, RefCell::default()); me.set_text(text);
            w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); me.elide(); }));
            w.set_minimumSizeHint(move || QSize::new_i_i(40, w.base_minimumSizeHint().height()));
            w.set_sizeHint(move || { let s = w.base_sizeHint(); QSize::new_i_i(s.width().min(240), s.height()) }); me
        }
        /// Pełny tekst (bez skracania).
        pub fn full(&self) -> String { self.full.borrow().clone() }
        /// Ustawia pełny tekst; na ekranie jest skracany do szerokości panelu. Używać zamiast `w.setText`.
        pub fn set_text(&self, t: &str) { *self.full.borrow_mut() = t.to_owned(); self.elide(); }
        fn elide(&self) { let t = elide_lines(&self.w.fontMetrics(), &self.full(), self.w.width() - $pad); if t != self.w.text() { self.w.setText(&t); } }
    }
} }
elide!(/** Przycisk z długim tekstem (nagłówki RSS, maile, schowek): tekst jest skracany do szerokości panelu. */ ElideButton, QPushButton, 26);
elide!(/** Pole wyboru ze skracanym tekstem (listy zadań). */ ElideCheck, QCheckBox, 36);

/// Lista rozwijana bez wymuszania szerokości najdłuższą pozycją.
pub fn shrinkable(c: QComboBox) -> QComboBox { c.setSizeAdjustPolicy(QComboBoxE::SizeAdjustPolicy::AdjustToMinimumContentsLengthWithIcon); c.setMinimumContentsLength(5); c.setSizePolicy_Policy_Policy(QSizePolicyE::Policy::Ignored, QSizePolicyE::Policy::Fixed); c }
/// Etykieta jednowierszowa ze skracaniem; `obj` – nazwa dla stylu („” – bez nazwy).
pub fn lbl(text: &str, obj: &str) -> QLabel { fill(elide_label(), text, obj) }
/// Etykieta z zawijaniem wierszy.
pub fn lbl_wrap(text: &str, obj: &str) -> QLabel { let w = fill(QLabel::new(), text, obj); w.setWordWrap(true); w }
fn fill(w: QLabel, text: &str, obj: &str) -> QLabel {
    w.setTextFormat(Qt::TextFormat::PlainText);   // tytuły stron i loginy to zwykły tekst – nigdy HTML (np. obrazek z file://)
    w.setText(text); if !obj.is_empty() { w.setObjectName(obj.as_bytes()); } w
}
/// `html.escape(t)`
pub fn escape(t: &str) -> String { t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;") }
/// Podpowiedź z cudzym tekstem (tytuł strony, kanału): Qt rozpoznaje w podpowiedziach HTML – tu ma zostać tekstem.
pub fn plain_tip(t: &str) -> String { if !t.is_empty() && might_be_rich(t) { escape(t).replace('\n', "<br>") } else { t.to_owned() } }
/// Kwota: `cur` przed liczbą, odstępy co trzy cyfry (w Pythonie domyślnie „$”).
pub fn money(v: Option<f64>, cur: &str) -> String {
    let Some(v) = v else { return "–".into() };
    let s = if v >= 1000.0 { group(&format!("{v:.0}")) } else if v >= 1.0 { group(&format!("{v:.2}")) } else { format!("{v:.4}") };
    format!("{cur}{s}").replace(',', " ")
}
fn group(s: &str) -> String { let (i, f) = s.split_at(s.find('.').unwrap_or(s.len())); let n = i.len(); i.char_indices().flat_map(|(k, c)| (k > 0 && (n - k).is_multiple_of(3)).then_some(' ').into_iter().chain([c])).collect::<String>() + f }
/// Rozmiar pliku: „12 KB”, „3,4 MB”; pusty tekst dla zera i braku danych.
pub fn human_size(n: f64) -> String {
    if n.is_nan() || n <= 0.0 { return String::new(); }
    let mut n = n;
    for u in ["B", "KB"] { if n < 1024.0 { return format!("{n:.0} {u}"); } n /= 1024.0; }
    for u in ["MB", "GB"] { if n < 1024.0 || u == "GB" { return format!("{n:.1} {u}").replace('.', ","); } n /= 1024.0; }
    String::new()
}
/// Czas do końca słownie: „8 s”, „3 min”, „1 godz. 20 min”.
pub fn left_text(s: f64) -> String {
    let s = s.ceil().max(1.0) as i64; if s < 60 { return format!("{s} s"); } let m = (s + 30) / 60; if m < 60 { return format!("{m} min"); }
    if m % 60 == 0 { format!("{} godz.", m / 60) } else { format!("{} godz. {} min", m / 60, m % 60) }
}
/// Opis trwającego pobierania: „12,0 MB z 40,0 MB  ·  3,2 MB/s  ·  zostało 9 s”; `speed` w bajtach na sekundę (0 – nieznana).
pub fn download_text(got: i64, total: i64, speed: f64) -> String {
    let g = human_size(got as f64); let mut v = vec![if g.is_empty() { "zaczynam…".to_owned() } else if total > 0 { format!("{g} z {}", human_size(total as f64)) } else { g }];
    if speed >= 1.0 { v.push(format!("{}/s", human_size(speed))); if total > got && got > 0 { let s = (total - got) as f64 / speed; if s < 172800.0 { v.push(format!("zostało {}", left_text(s))); } } } v.join("  ·  ")
}
