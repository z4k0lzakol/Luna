//! Raport prywatności: ile zablokowano w tym tygodniu i od początku, szacunek oszczędności, najczęstsze domeny.
use crate::{hooks::*, kit::*};
use luna_base::{Store, from_iso, iso, py_to_int};
use luna_core::{qt::*, *};
use luna_ui::*;

/// (zablokowane w ostatnich 7 dniach, od ilu dni liczone) – z dziennych zapisów licznika `shield_days`.
pub fn week_blocked(st: &Store) -> (i64, i64) {
    let snaps = st.settings.get("shield_days").d(); let Some(sh) = shield().filter(|_| !snaps.is_empty()) else { return (0, 0) }; let limit = iso(today() - 7); let mut keys = snaps.keys(); keys.sort();
    let Some(k) = keys.iter().find(|k| **k >= limit).or(keys.last()) else { return (0, 0) }; ((sh.total.get() - py_to_int(&snaps.get(k)).unwrap_or(0)).max(0), from_iso(k).map_or(0, |d| today() - d))
}
/// Szacunek zaoszczędzonych danych: ~25 KB na zablokowane zapytanie.
pub fn blocked_mb(n: i64) -> String { let mb = (n * 25) as f64 / 1024.0; if mb >= 10.0 { format!("{mb:.0} MB") } else { format!("{mb:.1} MB").replace('.', ",") } }
class! { pub struct PrivacyReportDialog(QDialog) { pub d: LunaDialog } }
impl PrivacyReportDialog {
    pub fn new(b: &Br) -> PrivacyReportDialog {
        let d = LunaDialog::new(b.window(), "Raport prywatności", "shield", DlgOpts { size: (560, 470), subtitle: "Liczby z tego komputera – nic nie jest nigdzie wysyłane.", ..DlgOpts::default() }); let sh = shield(); let (week, days) = week_blocked(&b.store()); let tiles = hbox(12);
        for (big, small) in [(thousands(week), if days >= 6 { "w tym tygodniu".to_owned() } else { format!("od {} dni", days.max(1)) }), (thousands(sh.as_ref().map_or(0, |s| s.total.get())), "od początku".into()), (blocked_mb(week), "mniej danych (szac.)".into())] {
            let f = QFrame::new(); f.setObjectName(b"dlgpanel"); let v = QVBoxLayout::new_Widget(f); v.setContentsMargins(16, 14, 16, 14); v.setSpacing(4); v.addWidget(lbl(&big, "h1")); v.addWidget(lbl(&small, "muted")); tiles.addWidget_Widget_i(f, 1);
        }
        let (inner, l) = crate::kit::form(); l.addLayout(tiles); let mut agg: Vec<(String, i64)> = vec![];
        if let Some(s) = &sh { for m in s.by_domain.borrow().values() { for (dom, c) in m { match agg.iter_mut().find(|a| a.0 == *dom) { Some(a) => a.1 += c, None => agg.push((dom.clone(), *c)) } } } }
        agg.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0))); agg.truncate(6); section(&l, "Najczęściej blokowane w tej sesji", "");
        for (dom, c) in &agg { let r = QWidget::new(); r.setObjectName(b"clear"); let h = QHBoxLayout::new_Widget(r); h.setContentsMargins(16, 9, 16, 9); h.setSpacing(16); h.addWidget_Widget_i(lbl(dom, ""), 1); h.addWidget(lbl(&c.to_string(), "muted2")); add_row(&l, r); } if agg.is_empty() { l.addWidget(lbl("Jeszcze nic w tej sesji – otwórz kilka stron.", "muted")); }
        l.addSpacing(12); l.addWidget(lbl_wrap("Szacunek danych: ok. 25 KB na zablokowane zapytanie (skrypty i obrazki reklam bywają mniejsze albo dużo większe).", "muted")); l.addStretch_i(1); let sc = dialog_scroll(&d.body, &inner); let w = d.w; d.footer(vec![], vec![primary("Zamknij", move || w.accept())]); fit_scroll(&w, &sc); PrivacyReportDialog::make(w, d)
    }
}
#[cfg(test)]
mod t { #[test] fn megabajty() { assert_eq!([0, 41, 409, 410, 2048].map(super::blocked_mb), ["0,0 MB", "1,0 MB", "10,0 MB", "10 MB", "50 MB"]); } }
