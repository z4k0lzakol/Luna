//! Przypomnienia kart odłożonych na później, kolory CSS, ikona ze stanem, upuszczanie karty na przycisk.
use crate::ext::*;
use luna_base::{local_parts, now, days_from_civil};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::RefCell, rc::Rc, time::{Duration, UNIX_EPOCH}};
use QEventE::Type as Et;

/// Kiedy karta odłożona na później ma wrócić (sekundy od 1970); None – bez przypomnienia. Klucze: `txt::LATER_WHEN()`.
/// `at` – chwila odłożenia (None – teraz).
pub fn later_due(key: &str, at: Option<f64>) -> Option<i64> {
    let at = at.unwrap_or_else(now).max(0.0); let p = local_parts(UNIX_EPOCH + Duration::from_secs_f64(at));
    let (day, sec) = (days_from_civil(p[0], p[1], p[2]), (p[3] * 3600 + p[4] * 60 + p[5]) as f64 + at.fract());
    let (d, s) = match key {
        "hour" => { let s = sec as i64 + 3600; (day + s / 86400, s % 86400) }
        "evening" => (if 19.0 * 3600.0 > sec + 600.0 { day } else { day + 1 }, 19 * 3600),
        "morning" => (day + 1, 8 * 3600),
        "week" => (day + 7 - (day + 3).rem_euclid(7), 8 * 3600),   // 1.01.1970 to czwartek
        _ => return None,
    };
    Some(local_epoch(d, s))
}
/// „rgb(…)” / „rgba(…)” z CSS → QColor; brak tła = kolor podkładu kart Luny (#111111), półprzezroczyste – zmieszane z nim.
pub fn css_color(v: &str) -> QColor {
    let n: Vec<f64> = v.split(|c: char| !(c.is_ascii_digit() || c == '.')).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap_or(0.0)).collect();
    if n.len() < 3 { return col("#111111"); }
    let a = n.get(3).copied().unwrap_or(1.0); let mix = |c: f64| (c * a + 17.0 * (1.0 - a)).round_ties_even() as i64;
    QColor::new_i_i_i(mix(n[0]), mix(n[1]), mix(n[2]))
}
/// Ikona z kolorową kropką stanu w prawym dolnym rogu (np. konto Google: połączono / logowanie).
pub fn status_icon(icon: &QIcon, dot: Option<&str>) -> QIcon {
    const S: i64 = 44; let pm = clear_pixmap(S, S); let p = Pt::aa(&pm); p.drawPixmap_i_i_Pixmap(0, 0, &icon.pixmap_i_i(S, S));
    if let Some(d) = dot.filter(|d| !d.is_empty()) { p.setPen_Pen(&pen(&col("#111111"), 3.0)); p.brush(d); p.drawEllipse_i_i_i_i(29, 29, 13, 13); }
    drop(p); QIcon::new_Pixmap(&pm)
}
/// Przyjmuje przeciąganie danego typu na zwykły widżet (np. przycisk) i wywołuje `f(dane)` po upuszczeniu (`_DropFilter`).
pub fn drop_filter(mime: &'static str, target: &QWidget, f: impl Fn(Vec<u8>) + 'static) {
    let o = QObject::new_Object(target); let f = Rc::new(f);
    o.set_eventFilter(move |_, e| {
        let t = e.type_(); if ![Et::DragEnter, Et::DragMove, Et::Drop].contains(&t) { return false; }
        let d = QDropEvent(e.0); if !d.mimeData().hasFormat(mime) { return false; }
        d.acceptProposedAction();
        if t == Et::Drop { let (data, f) = (d.mimeData().data(mime), f.clone()); single_shot(0, move || f(data.clone())); }
        true
    });
    target.installEventFilter(o);
}
class! {
    /// Przyciski układane w wierszach: gdy brakuje miejsca, następne schodzą niżej. Wysokość według liczby wierszy.
    pub struct FlowBox(QWidget) { items: RefCell<Vec<QWidget>> }
}
impl FlowBox {
    pub fn new() -> FlowBox { let w = sub_widget("FlowBox", Nil); w.setObjectName(b"clear"); w.setSizePolicy_Policy_Policy(QSizePolicyE::Policy::Ignored, QSizePolicyE::Policy::Fixed); let me = FlowBox::make(w, RefCell::default()); w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); me.place(); })); w.set_showEvent(bind!(me, |e| { me.w.base_showEvent(e); me.place(); })); me }
    pub fn set(&self, v: Vec<QWidget>) { for w in &v { w.setParent(self.w); w.show(); } let old = self.items.replace(v); for w in old { if alive(w.0) { w.hide(); w.deleteLater(); } } self.place(); }
    fn place(&self) {
        const GAP: i64 = 6; let (max, mut x, mut y, mut high) = (self.w.width(), 0, 0, 0);
        for w in self.items.borrow().iter() { w.ensurePolished(); let s = w.size(); let k = s.width().min(max.max(40)); if x > 0 && x + k > max { x = 0; y += high + GAP; high = 0; } w.setGeometry_i_i_i_i(x, y, k, s.height()); x += k + GAP; high = high.max(s.height()); }
        let h = (y + high).max(1); if self.w.height() != h { self.w.setFixedHeight(h); }
    }
}
impl Default for FlowBox { fn default() -> Self { FlowBox::new() } }
#[cfg(test)] mod t { use super::*;
    // wyniki z luna.py (strefa Europa/Warszawa): tests/later.py
    #[test] fn terminy() {
        for l in include_str!("../tests/later.txt").lines() {
            let v: Vec<&str> = l.split(' ').collect(); let at: f64 = v[0].parse().unwrap();
            for (k, w) in ["hour", "evening", "morning", "week", "never"].iter().zip(&v[1..]) { assert_eq!(later_due(k, Some(at)), w.parse().ok(), "{k} {at}"); }
        }
    }
}
