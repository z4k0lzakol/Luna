//! Ustawienia dodatków: Nocne światło, Spokojny ekran i limity Przypływu.
use crate::{kit::*, pages::feature_row, settings::SettingsDialog};
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;

fn choice(items: &[(&str, &str)], now: &str) -> QComboBox { let c = QComboBox::new(); for (k, n) in items { c.addItem_s_v(n, &(*k).into()); } c.setCurrentIndex(c.findData(&now.into()).max(0)); c }
/// Wygląd: wieczorne światło stron i Spokojny ekran.
pub(crate) fn evening_section(dlg: &SettingsDialog, l: &QVBoxLayout) {
    let (st, br) = (dlg.store.clone(), dlg.browser.clone()); section(l, "Nocne światło", ""); add_row(l, feature_row(dlg, "night_light", "")); let n = st.settings.get("night");
    let when = choice(&[("sun", "Od zachodu do wschodu słońca"), ("20", "Od 20:00 do 7:00"), ("22", "Od 22:00 do 7:00"), ("always", "Zawsze")], &n.get("when").s_or("sun")); let k = QSlider::new_Orientation(Qt::Orientation::Horizontal); k.setRange(10, 100); k.setValue(if n.get("k").is_null() { 70 } else { n.get("k").i() });
    let put = { let (st, br) = (st.clone(), br.clone()); move || { st.settings.set("night", dict! {"when" => V::from(when.currentData()), "k" => k.value()}); st.save_soon(); br.apply_extras(); } }; { let p = put.clone(); when.on_currentIndexChanged(move |_| p()); } k.on_valueChanged(move |_| put());
    add_row(l, row("Kiedy", "Godziny słońca Luna liczy na tym komputerze: dla miasta z widgetu pogody, a bez niego w przybliżeniu dla Twojej strefy czasowej.", in_column(when))); add_row(l, row("Siła", "Im mocniej, tym cieplejsze i ciemniejsze kolory.", in_column(k)));
    section(l, "Spokojny ekran", ""); add_row(l, feature_row(dlg, "calm", "")); let m = st.settings.get("calm_min").i(); let c = QComboBox::new(); for x in [2, 5, 10, 15, 30] { c.addItem_s_v(&format!("{x} {}", odm(x, "minuta", "minuty", "minut")), &x.into()); } c.setCurrentIndex(c.findData(&(if m > 0 { m } else { 5 }).into()).max(0));
    c.on_currentIndexChanged(move |_| { st.settings.set("calm_min", V::from(c.currentData())); st.save_soon(); }); add_row(l, row("Po jakim czasie", "Liczy się czas bez ruchu myszą i bez pisania w Lunie.", in_column(c)));
}
/// Funkcje: strony z dziennym limitem.
pub(crate) fn tide_section(dlg: &SettingsDialog, l: &QVBoxLayout) {
    let (st, br) = (dlg.store.clone(), dlg.browser.clone()); section(l, "Przypływ – strony z limitem", "Czas liczy się tylko wtedy, gdy strona jest na widoku. O północy zaczyna się od nowa."); let (r, v) = block("Strony", "Limit obejmuje też poddomeny. Działa, gdy funkcja „Przypływ” jest włączona.");
    let list = wlist(150); let fill = { let st = st.clone(); move || { list.clear(); for x in st.settings.get("tide_sites").l().iter() { let m = x.at(1).i(); list.addItem_s(&format!("{}  –  {m} {} dziennie", x.at(0).s(), odm(m, "minuta", "minuty", "minut"))); } } }; fill(); v.addWidget(list);
    let h = hbox(8); let site = glass_in("np. youtube.com"); let min = QComboBox::new(); for m in [5, 10, 15, 20, 30, 45, 60, 90, 120, 180, 240] { min.addItem_s_v(&format!("{m} min dziennie"), &m.into()); } min.setCurrentIndex(5); min.setFixedWidth(170); h.addWidget_Widget_i(site, 1); h.addWidget(min);
    let add = { let (st, br, fill) = (st.clone(), br.clone(), fill.clone()); move || { let d = domain(&site.text()); if d.is_empty() { return br.notice().info("Wpisz adres strony, na przykład youtube.com.", 3000, "waves"); } let o = st.settings.get("tide_sites").l(); let n: List = o.iter().filter(|x| x.at(0) != d[..]).collect(); n.push(list![&d[..], V::from(min.currentData()).i()]); st.settings.set("tide_sites", n); st.save_soon(); site.clear(); fill(); if !st.feature("tide") { st.set_feature("tide", true); br.notice().info("Przypływ włączony.", 3000, "waves"); } br.apply_extras(); } };
    { let a = add.clone(); site.on_returnPressed(move || a()); } h.addWidget(push("Dodaj", add)); v.addLayout(h); add_left(&v, push("Usuń zaznaczoną", move || { let i = list.currentRow(); if i < 0 { return; } let o = st.settings.get("tide_sites").l(); let n: List = o.iter().enumerate().filter(|x| x.0 as i64 != i).map(|x| x.1).collect(); st.settings.set("tide_sites", n); st.save_soon(); fill(); br.apply_extras(); })); add_row(l, r);
}
/// Sama domena z tego, co ktoś wpisał: „https://www.youtube.com/watch” → „youtube.com”.
fn domain(s: &str) -> String { let s = s.trim().to_lowercase(); let s = s.split_once("://").map_or(&s[..], |x| x.1); let s = s.split(['/', '?', '#', ':']).next().unwrap_or(""); let s = s.strip_prefix("www.").unwrap_or(s).trim_matches('.'); if s.contains('.') && !s.contains(char::is_whitespace) || s == "localhost" { s.to_owned() } else { String::new() } }
#[cfg(test)]
mod t { #[test] fn domeny() { for (a, b) in [("https://www.youtube.com/watch?v=1", "youtube.com"), (" Reddit.com ", "reddit.com"), ("m.x.pl:80/a", "m.x.pl"), ("coś tam", ""), ("youtube", "")] { assert_eq!(super::domain(a), b); } } }
