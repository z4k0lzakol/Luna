//! Strona ustawień „Prywatność”: blokada reklam i listy, wyjątki, uprawnienia stron, kontenery.
use crate::{hooks::*, kit::*, pages::feature_row, settings::SettingsDialog};
use luna_adblock::{AdBlock, catalog};
use luna_base::{strip, txt};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};
use Qt::ItemDataRole::UserRole;

fn when(ts: f64) -> String { if ts == 0.0 { return "jeszcze nie pobrano".into(); } let p = parts(ts); format!("{:02}.{:02}.{:04} {:02}:{:02}", p[2], p[1], p[0], p[3], p[4]) }
fn list_desc(sh: &AdBlock, x: &catalog::List) -> String {
    let meta = sh.meta.borrow().get(x.id).cloned().map(V::from).unwrap_or_default();
    format!("{} Licencja: {} · {} · reguł: {} · aktualizacja: {}{}", x.desc, x.license, x.homepage, thousands(sh.list_count(x.id)), when(meta.get("fetched").f()), if meta.get("ok").b_or(true) { "" } else { " (ostatnio bez połączenia)" })
}
/// Opis stanu blokady; `last` – wynik ostatniej ręcznej aktualizacji.
fn shield_text(sh: Option<&AdBlock>, last: Option<bool>) -> String {
    let Some(sh) = sh else { return "Blokada niedostępna.".into() };
    let head = if sh.net.borrow().is_none() { format!("Listy filtrów nie są jeszcze gotowe – działa podstawowa blokada ({} domen). Pobranie i przygotowanie list trwa kilka sekund.", sh.domains.borrow().len()) }
        else { format!("Aktywnych reguł: {} · ostatnia aktualizacja: {}", thousands(sh.rules_total()), when(sh.last_update())) };
    let st = sh.status_text();
    let tail = if !st.is_empty() { format!("  ·  {st}") } else { match last { None => "", Some(true) => "  ·  zaktualizowano", Some(false) => "  ·  nie udało się zaktualizować" }.into() };
    format!("{head} · zablokowano łącznie: {}{tail}", sh.total.get())
}
/// Etykieta opisu w wierszu `switch_row`.
fn row_desc(row: &QWidget) -> QLabel { QLabel(row.layout().itemAt(0).layout().itemAt(1).widget().0) }

pub(crate) fn page_privacy(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Prywatność i bezpieczeństwo", "Blokada śledzenia działa w silniku przeglądarki (bez wtyczek), a kontenery izolują ciasteczka i logowania."); let (st, b, dw) = (dlg.store.clone(), dlg.browser.clone(), QWidget(dlg.w.0));
    l.addWidget(feature_row(dlg, "adblock", "")); let sh = shield();
    let stat = lbl_wrap("", "muted2"); l.addWidget(stat); let last = Rc::new(Cell::new(None));
    let show: Rc<dyn Fn()> = { let (sh, last) = (sh.clone(), last.clone()); Rc::new(move || stat.setText(&shield_text(sh.as_ref(), last.get()))) }; show();
    let (s, sw) = (sh.clone(), show.clone());
    add_left(&l, push("Zaktualizuj teraz", move || if let Some(s) = &s { let (last, sw) = (last.clone(), sw.clone()); s.update_list(Some(Rc::new(move |ok| { last.set(Some(ok)); sw(); }))); })); l.addSpacing(8);
    if let Some(sh) = &sh { filters(&l, &w, sh, show); }
    l.addWidget(lbl("Strony z wyłączoną blokadą", "h3")); let al = wlist(110); add_items(&al, &st.settings.get("shield_allow")); l.addWidget(al); let br = b.clone();
    add_left(&l, push("Usuń zaznaczoną (włącz blokadę)", move || { let it = al.currentItem(); if !it.is_null() { br.shield_allow(&it.text(), false); take_current(&al); } })); l.addSpacing(10);
    l.addWidget(lbl("Domeny odblokowane na wybranych stronach", "h3")); l.addWidget(lbl_wrap("Dodajesz je z menu tarczy obok paska adresu: lista zablokowanych domen na bieżącej stronie.", "muted"));
    let el = wlist(110); let mut exc = st.settings.get("shield_exc").d().items(); exc.sort_by(|a, b| a.0.cmp(&b.0));
    for (site, doms) in exc { for d in doms.l().strs() { let it = QListWidgetItem::new_s(&format!("{d}  na  {site}")); it.setData(UserRole, &V::from(list![&site[..], d]).json()); el.addItem(it); } }
    l.addWidget(el);
    add_left(&l, push("Usuń zaznaczony wyjątek (blokuj znowu)", move || { let d = user_data(&el.currentItem()); if let (true, Some(sh)) = (d.truthy(), &sh) { sh.set_site_exception(&format!("https://{}/", d.at(0).s()), &d.at(1).s(), false); take_current(&el); } })); l.addSpacing(14);
    permissions(&l); containers(&l, st, b, dw); l.addStretch_i(1); scroll_page(&w)
}
fn filters(l: &QVBoxLayout, w: &QWidget, sh: &AdBlock, show: Rc<dyn Fn()>) {
    l.addWidget(lbl("Listy filtrów", "h3")); l.addWidget(lbl_wrap("Listy pobierają się automatycznie (zapytania warunkowe – tylko gdy się zmieniły) i są przygotowywane w tle. Należą do ich autorów; Luna jedynie je stosuje.", "muted"));
    let on = sh.enabled_ids(); let mut rows = vec![];
    for x in catalog::filter_lists() { let s = sh.clone(); let row = switch_row(x.title, &list_desc(sh, x), on.contains(&x.id), move |v| s.set_list_enabled(x.id, v)); rows.push((row_desc(&row), x)); l.addWidget(row); }
    if let Some(p) = catalog::get("psl") { l.addWidget(lbl_wrap(&format!("Rozpoznawanie domen: {} ({}, {}).", p.title, p.license, p.homepage), "muted")); }
    l.addSpacing(10); l.addWidget(lbl("Moje filtry", "h3"));
    l.addWidget(lbl_wrap("Własne reguły w składni uBlock Origin / Adblock Plus, np. ||reklamy.example.com^ albo example.com##.baner. Jedna reguła w wierszu, „!” zaczyna komentarz.", "muted"));
    let ed = QPlainTextEdit::new(); ed.setPlainText(&sh.user_filters()); ed.setMinimumHeight(110); ed.setMaximumHeight(180); ed.setPlaceholderText("! moje reguły\n||reklamy.example.com^\nexample.com##.baner"); l.addWidget(ed);
    let s = sh.clone(); add_left(l, push("Zapisz i zastosuj", move || s.set_user_filters(&ed.toPlainText()))); l.addSpacing(8);
    let s = sh.clone(); sh.status_changed.connect(*w, move |_| { show(); for (d, x) in &rows { d.setText(&list_desc(&s, x)); } });
}
fn permissions(l: &QVBoxLayout) {
    l.addWidget(lbl("Uprawnienia stron", "h3")); l.addWidget(lbl_wrap("Kamera, mikrofon, udostępnianie ekranu, powiadomienia i lokalizacja – strona pyta raz, a Luna pamięta decyzję. Usuń wpis, by strona zapytała ponownie.", "muted"));
    let pl = wlist(140); let perms: Rc<RefCell<Vec<Permission>>> = Rc::default(); let p2 = perms.clone();
    let fill = Rc::new(move || {
        pl.clear(); let v: Vec<Permission> = profiles().into_iter().filter(|p| p.0 != txt::PRIVATE).flat_map(|p| p.1.permissions()).collect();
        for p in &v { pl.addItem_s(&format!("{}  ·  {}  ·  {}", p.host, p.name, if p.granted { "zezwolono" } else { "zablokowano" })); }
        if v.is_empty() { pl.addItem_s("Żadna strona jeszcze nie prosiła o uprawnienia."); } let old = p2.replace(v); drop(old);
    });
    fill(); l.addWidget(pl);
    add_left(l, push("Usuń zaznaczone (strona zapyta ponownie)", move || { let p = usize::try_from(pl.currentRow()).ok().and_then(|i| perms.borrow().get(i).cloned()); if let Some(p) = p { (p.reset)(); fill(); } })); l.addSpacing(14);
}
fn containers(l: &QVBoxLayout, st: luna_base::Store, b: Br, dw: QWidget) {
    l.addWidget(lbl("Kontenery", "h3"));
    l.addWidget(lbl_wrap("Karta w kontenerze ma osobne ciasteczka i logowania – np. trzy konta w tym samym serwisie jednocześnie, a serwisy z innych kontenerów nie widzą Twoich wizyt. Nową kartę w kontenerze otworzysz prawym klikiem na przycisku +.", "muted"));
    let cl = wlist(140); let br = b.clone();
    let fill = Rc::new(move || { cl.clear(); for c in br.containers().iter() { let it = QListWidgetItem::new_Icon_s(&tab_icon(None, Some(&c.get("color").s()), false), &c.get("name").s()); it.setData(UserRole, &c.get("id").json()); cl.addItem(it); } });
    fill(); l.addWidget(cl);
    let br = b.clone(); let sel = Rc::new(move || { let id = user_data(&cl.currentItem()); br.containers().iter().find(|c| !id.is_null() && c.get("id") == id).and_then(|c| c.dict()) });
    let new = { let (b, fill) = (b.clone(), fill.clone()); move || { b.new_container(); fill(); } };
    let rename = { let (b, fill, sel, st) = (b.clone(), fill.clone(), sel.clone(), st.clone()); move || {
        let Some(c) = sel() else { return }; let Some(n) = get_text(&dw, "Zmień nazwę", "Nazwa kontenera:", &c.get("name").s()) else { return }; let n = strip(&n);
        if !n.is_empty() { c.set("name", n); st.save_soon(); fill(); b.tabs_changed(); }
    } };
    let delete = move || {
        let Some(c) = sel() else { return }; let id = c.get("id").s();
        if !question(&dw, "Luna", &format!("Usunąć kontener „{}”? Jego karty przejdą do zwykłego profilu, a zapisane w nim logowania zostaną usunięte.", c.get("name").s())) { return; }
        b.containers().retain(|x| !x.dict().is_some_and(|x| x.same(&c))); st.save_soon();
        for w in windows_of(&b) { for t in w.tabs() { if w.tab_info(&t).container == id { w.reopen_in(&t, ""); } } }
        if let Some(p) = hook!(pop_container).and_then(|f| f(&id)) { p.delete_cookies(); p.clear_cache(); }
        // pamięć stron (localStorage, IndexedDB – też logowania) silnik trzyma otwartą: folder znika przy następnym starcie
        st.settings.sublist("containers_gone").push(&id[..]); st.save_soon();
        fill();
    };
    button_row(l, vec![("Nowy kontener…", Box::new(new)), ("Zmień nazwę…", Box::new(rename)), ("Usuń", Box::new(delete))]);
}
