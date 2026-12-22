//! „Co nowego w Lunie”: lista zmian z opisów aktualizacji (najnowsze na górze).
use crate::{hooks::*, kit::hbox};
use luna_base::strip;
use luna_core::{qt::*, *};
use luna_ui::*;

/// Jedna zmiana: skrót commita, data, tytuł, punkty i zwykły opis.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Change { pub hash: String, pub date: String, pub title: String, pub points: Vec<String>, pub note: String }
/// Wpisy z `git log --format=%h%x1f%cd%x1f%s%x1f%b%x1e` (punkty z linii „- …”).
pub fn parse_changes(raw: &str) -> Vec<Change> {
    let mut out = vec![];
    for rec in raw.split('\x1e') {
        let p: Vec<&str> = rec.trim_matches('\n').split('\x1f').collect(); if p.len() < 4 || strip(p[2]).is_empty() { continue; }
        let (mut points, mut para): (Vec<String>, Vec<String>) = (vec![], vec![]);
        let body = p[3].replace("\r\n", "\n");
        for ln in body.split(['\n', '\r', '\x0b', '\x0c', '\x1c', '\x1d', '\u{85}', '\u{2028}', '\u{2029}']) {
            let s = strip(ln); let low = s.to_lowercase(); if s.is_empty() || low.starts_with("co-authored-by") || low.starts_with("signed-off-by") { continue; }
            if ln.starts_with("- ") { points.push(s.chars().skip(2).collect()); } else if let (Some(l), true) = (points.last_mut(), ln.starts_with("  ")) { l.push(' '); l.push_str(s); } else { para.push(s.into()); }
        }
        out.push(Change { hash: strip(p[0]).into(), date: strip(p[1]).into(), title: strip(p[2]).into(), points, note: para.join(" ") });
    }
    out
}
class! { pub struct WhatsNewDialog(QDialog) { pub d: LunaDialog } }
impl WhatsNewDialog {
    pub fn new(b: &Br, changes: &[Change], subtitle: &str) -> WhatsNewDialog {
        let d = LunaDialog::new(b.window(), "Co nowego w Lunie", "star", DlgOpts { size: (640, 600), subtitle, ..DlgOpts::default() });
        let area = QScrollArea::new(); area.setWidgetResizable(true); area.setFrameShape(QFrameE::Shape::NoFrame); let inner = QWidget::new(); inner.setObjectName(b"clear"); let v = QVBoxLayout::new_Widget(inner); v.setContentsMargins(4, 4, 10, 4); v.setSpacing(6);
        for (i, c) in changes.iter().enumerate() {
            if i > 0 { v.addSpacing(10); } let card = QFrame::new(); card.setObjectName(b"optcard"); let cv = QVBoxLayout::new_Widget(card); cv.setContentsMargins(16, 14, 16, 14); cv.setSpacing(6);
            cv.addWidget(lbl(&c.date, "seclabel")); cv.addWidget(lbl_wrap(&c.title, "h3"));
            for p in &c.points { let row = hbox(8); let dot = lbl("•", "muted2"); dot.setAlignment(Qt::AlignmentFlag::AlignTop); row.addWidget(dot); row.addWidget_Widget_i(lbl_wrap(p, "muted2"), 1); cv.addLayout(row); }
            if !c.note.is_empty() && c.points.is_empty() { cv.addWidget(lbl_wrap(&c.note, "muted2")); } v.addWidget(card);
        }
        if changes.is_empty() { v.addWidget(EmptyState::new("star", "Brak opisu zmian", "Ta wersja Luny nie została uruchomiona z repozytorium git.").w); }
        v.addStretch_i(1); area.setWidget(inner); d.body.addWidget_Widget_i(area, 1); let w = d.w; d.footer(vec![], vec![primary("Świetnie", move || w.accept())]); WhatsNewDialog::make(w, d)
    }
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn zmiany() {
        let v = parse_changes("a1\x1f2.01.2026\x1fTytuł\x1fWstęp\n- punkt\n  dalej\r\n- drugi\n\nCo-Authored-By: X\n\x1e\nb2\x1f1.01\x1f \x1fnic\x1e\nc3\x1f1.01\x1fBez punktów\x1f  opis\nkoniec\x1e");
        assert_eq!(v.len(), 2); assert_eq!((v[0].points.clone(), v[0].note.as_str()), (vec!["punkt dalej".to_owned(), "drugi".into()], "Wstęp")); assert_eq!((v[1].hash.as_str(), v[1].note.as_str()), ("c3", "opis koniec"));
        assert!(parse_changes("").is_empty());
    }
}
