//! Pęk kluczy: zapisane hasła, karty, adresy i formularze w jednym miejscu – podgląd, zmiana, dodawanie i usuwanie.
use crate::{hooks::*, kit::*};
use luna_base::{last_chars, strip, txt};
use luna_core::{qt::*, *};
use luna_secure::{Vault, card_date, card_ok, card_title, field, vault};
use luna_ui::*;
use regex::Regex;
use std::{cell::RefCell, rc::Rc, sync::LazyLock};

const KINDS: [(&str, &str); 5] = [("", "Wszystko"), ("logins", "Hasła"), ("cards", "Karty"), ("addresses", "Adresy"), ("forms", "Formularze")];
static DIGITS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());
fn icon_of(kind: &str) -> &'static str { match kind { "logins" => "key", "cards" => "card", "addresses" => "home", _ => "edit" } }
fn host(x: &Dict) -> String { QUrl::new_s(&x.get("origin").s()).host() }
/// `f.get("l") or f["n"]`
fn field_name(f: &V) -> String { let l = f.get("l"); if l.truthy() { l.text() } else { field(&f.d(), "n") } }

class! {
    pub struct KeychainDialog(QDialog) { pub d: LunaDialog, v: Option<Rc<Vault>>, pub search: QLineEdit, pub kind: QComboBox, pub list: QListWidget, entries: RefCell<Vec<(String, Dict)>> }   // entries: wpisy wierszy listy
}
/// Wpis w bieżącej liście (synchronizacja mogła ją w międzyczasie podmienić) albo `None`, gdy już go tam nie ma.
fn current(v: &Vault, kind: &str, x: &Dict) -> Option<Dict> {
    if kind == "logins" { return v.find(&x.get("origin").s(), &x.get("user").s()); }
    let l: Vec<Dict> = v.data().get(kind).l().iter().filter_map(|y| y.dict()).collect(); l.iter().find(|y| y.same(x)).or_else(|| l.iter().find(|y| V::Dict((*y).clone()) == V::Dict(x.clone()))).cloned()
}
impl KeychainDialog {
    /// parent: okno przeglądarki. Otwarcie: `KeychainDialog::new(okno).exec();`
    pub fn new(parent: impl Ptr<QWidget>) -> KeychainDialog {
        let d = LunaDialog::new(parent, "Pęk kluczy", "key", DlgOpts { size: (720, 600), subtitle: "Zaszyfrowane na tym komputerze. Dwuklik pokazuje szczegóły. Kodu CVC karty Luna nigdy nie zapisuje.", ..DlgOpts::default() });
        let search = glass_in("Szukaj w zapisanych danych…"); search.setClearButtonEnabled(true); d.head_widget(&search, true);
        let kind = QComboBox::new(); for (k, n) in KINDS { kind.addItem_s_v(n, &k.into()); } d.head_widget(&kind, false);
        let list = row_list(true); d.panel(&list, "key", "", ""); let w = d.w; let me = KeychainDialog::make(w, d.clone(), vault(), search, kind, list, RefCell::default());
        live_search(&search, bind!(me, | | me.fill())); kind.on_currentIndexChanged(bind!(me, |_i| me.fill())); list.on_itemActivated(bind!(me, |it| me.open(&it)));
        d.footer(vec![primary("Pokaż", bind!(me, | | me.open(&me.list.currentItem()))), btn("Usuń zaznaczone", bind!(me, | | me.remove()))],
            vec![btn("Dodaj kartę", bind!(me, | | me.edit("cards", None))), btn("Dodaj adres", bind!(me, | | me.edit("addresses", None)))]);
        shortcut("Delete", list, bind!(me, | | me.remove())); shortcut("Ctrl+F", w, move || { search.setFocus(); search.selectAll(); });
        me.fill(); search.setFocus(); me
    }
    /// Wpisy danego rodzaju: (wpis, tytuł, druga linia, tekst po prawej).
    fn rows(&self, kind: &str) -> Vec<(Dict, String, String, String)> {
        let Some(v) = &self.v else { return vec![] }; let g = |x: &Dict, k: &str| field(x, k); let join = |a: String, b: String| strip(&format!("{a} {b}")).to_owned();
        let mut all: Vec<Dict> = v.data().get(kind).l().iter().filter_map(|x| x.dict()).collect(); if kind == "logins" { all.sort_by_key(|x| g(x, "origin")); }
        all.into_iter().map(|x| {
            let (title, sub, side) = match kind {
                "logins" => (host(&x), Some(g(&x, "user")).filter(|u| !u.is_empty()).unwrap_or_else(|| "(bez loginu)".into()), if x.get("totp").truthy() { "2FA".into() } else { String::new() }),
                "cards" => (card_title(&x), g(&x, "name"), format!("{}/{}", g(&x, "month"), last_chars(&g(&x, "year"), 2))),
                "addresses" => (["label", "street"].iter().map(|k| x.get(k)).find(|t| t.truthy()).map_or("Adres".into(), |t| t.text()),
                    [join(g(&x, "first"), g(&x, "last")), g(&x, "street"), join(g(&x, "postal"), g(&x, "city"))].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "), String::new()),
                _ => (host(&x), x.get("fields").l().iter().map(|f| field_name(&f)).collect::<Vec<_>>().join(", "), String::new()),
            };
            (x, title, sub, side)
        }).collect()
    }
    pub fn fill(&self) {
        self.list.clear(); self.entries.borrow_mut().clear(); let q = luna_base::Query::new(&self.search.text()); let only = V::from(self.kind.currentData()).s();
        let all: Vec<_> = KINDS[1..].iter().filter(|k| only.is_empty() || only == k.0).flat_map(|(kind, name)| self.rows(kind).into_iter().map(move |r| (*kind, *name, fold(&format!("{} {}", r.1, r.2)), r))).collect(); let mut fits: std::collections::HashSet<usize> = q.pick(all.iter().map(|x| &x.2[..])).0.into_iter().collect(); let mut n = 0;
        let mut all: Vec<_> = all.into_iter().filter(|_| { n += 1; fits.remove(&(n - 1)) }).collect();
        for (kind, name) in &KINDS[1..] {
            let k = all.iter().take_while(|x| x.0 == *kind).count(); let rows: Vec<_> = all.drain(..k).map(|x| x.3).collect(); if rows.is_empty() { continue; }
            self.list.addItem(head_item(&format!("{name} ({})", rows.len())));
            for (x, title, sub, side) in rows { self.list.addItem(row_item(&title, Row { sub: &sub, side: &side, icon: Some(glyph(icon_of(kind))), data: V::Int(self.entries.borrow().len() as i64).into(), ..Row::default() })); self.entries.borrow_mut().push((kind.to_string(), x)); }
        }
        let text = if q.is_empty() { ("Nic tu jeszcze nie ma", "Luna zapyta o zapis, gdy wpiszesz hasło, kartę, adres albo formularz na stronie.") } else { ("Nic nie znaleziono", "") };
        self.d.show_empty(self.list.count() == 0, Some(text));
    }
    /// Wpis sejfu, na który wskazuje wiersz listy.
    fn record(&self, it: &QListWidgetItem) -> Option<(String, Dict)> { let i = user_data(it).int()?; self.entries.borrow().get(i as usize).cloned() }
    /// Szczegóły wpisu z wiersza listy.
    pub fn open(&self, it: &QListWidgetItem) { if let Some((k, x)) = self.record(it) { self.edit(&k, Some(x)); } }
    /// Usuwa zaznaczone wpisy (po pytaniu).
    pub fn remove(&self) {
        let gone: Vec<(String, Dict)> = selected_items(&self.list).iter().filter_map(|i| self.record(i)).collect(); let Some(v) = &self.v else { return };
        if gone.is_empty() || !luna_confirm(self.w, "Usuń z pęku kluczy", &format!("Usunąć zaznaczone wpisy ({})? Tej operacji nie można cofnąć.", gone.len()), "Usuń", "trash") { return; }
        let d = v.data();
        for (k, x) in gone {
            if k == "logins" { d.sub("deleted").set(&format!("{}\n{}", x.get("origin").s(), x.get("user").s()), v.stamp(&x.get("origin").s(), &x.get("user").s())); }   // znacznik usunięcia – synchronizacja nie przywróci hasła z innego urządzenia
            if let Some(cur) = current(v, &k, &x) { d.sublist(&k).retain(|y| !y.dict().is_some_and(|y| y.same(&cur))); }
        }
        v.save(); self.fill();
    }
    /// Szczegóły wpisu: wszystkie pola do podglądu, skopiowania i zmiany; hasło i numer karty zakryte do kliknięcia „Pokaż”.
    /// x=None – nowa karta („cards”) albo adres („addresses”).
    pub fn edit(&self, kind: &str, x: Option<Dict>) {
        let Some(vault) = self.v.clone() else { return }; let old = x.clone().unwrap_or_default(); let val = |k: &str| field(&old, k);
        let spec: Vec<(String, String, String, u8)> = match kind {   // (klucz, nazwa, wartość, 0 – tylko do odczytu, 1 – zwykłe pole, 2 – zakryte)
            "logins" => [("origin", "Strona", 0), ("user", "Login", 0), ("pw", "Hasło", 2)].map(|(k, n, m)| (k.into(), n.into(), val(k), m)).into(),
            "cards" => [("label", "Nazwa (np. Karta firmowa)", 1), ("number", "Numer karty", 2), ("exp", "Ważna do (MM/RR)", 1), ("name", "Imię i nazwisko na karcie", 1)]
                .map(|(k, n, m)| (k.into(), n.into(), if k == "exp" && x.is_some() { format!("{}/{}", val("month"), last_chars(&val("year"), 2)) } else { val(k) }, m)).into(),
            "addresses" => [("label".to_owned(), "Nazwa (np. Dom, Praca)".to_owned())].into_iter().chain(txt::ADDR_FIELDS().l().iter().map(|f| (f.at(0).s(), f.at(1).s()))).map(|(k, n)| { let v = if x.is_none() && k == "country" { "Polska".into() } else { val(&k) }; (k, n, v, 1) }).collect(),
            _ => old.get("fields").l().iter().enumerate().map(|(i, f)| (i.to_string(), field_name(&f), field(&f.d(), "v"), 1)).collect(),
        };
        let title = match kind { "logins" => "Hasło", "cards" => "Karta", "addresses" => "Adres", _ => "Formularz" };
        let d = LunaDialog::new(self.w, title, icon_of(kind), DlgOpts { size: (540, 720), ..DlgOpts::default() }); let w = d.w;
        let (inner, f) = form(); let mut eds: Vec<(String, QLineEdit)> = vec![];
        for (k, name, v, mode) in spec {
            let row = field_row(&f, &name); let e = QLineEdit::new_s(&v); e.setObjectName(b"glassin"); e.setReadOnly(mode == 0); eds.push((k, e)); row.addWidget_Widget_i(e, 1);
            if mode == 2 && x.is_some() {
                hide_text(&e, true); let sb = QPushButton::new_s("Pokaż"); sb.setFixedWidth(84); row.addWidget(sb);
                sb.on_clicked(move |_| { let show = sb.text() == "Pokaż"; hide_text(&e, !show); sb.setText(if show { "Ukryj" } else { "Pokaż" }); });
            }
            if x.is_some() { let cb = push("Kopiuj", move || if mode == 2 { copy_secret(&e.text()) } else { QGuiApplication::clipboard().setText(&e.text()) }); cb.setFixedWidth(84); row.addWidget(cb); }
        }
        f.addStretch_i(1); let sc = dialog_scroll(&d.body, &inner); let err = lbl_wrap("", "muted2"); d.body.addWidget(err); err.hide();
        let (kind, sc2) = (kind.to_owned(), sc.clone()); let save = move || {
            let t = |k: &str| eds.iter().find(|e| e.0 == k).map(|e| strip(&e.1.text()).to_owned()).unwrap_or_default(); let fail = |s: &str| { err.setText(s); err.show(); fit_scroll(&w, &sc2); };
            let new = match kind.as_str() {
                "logins" => dict! {"pw" => eds[2].1.text()},
                "cards" => {
                    let parts = |s: &str| DIGITS.find_iter(s).map(|m| m.as_str().to_owned()).collect::<Vec<_>>(); let (num, p) = (parts(&t("number")).concat(), parts(&t("exp")));
                    let (m, y) = if let [m, y] = &p[..] { card_date(&m.into(), &y.into()) } else { Default::default() };
                    if m.is_empty() { return fail("Podaj datę ważności w postaci MM/RR."); } if !card_ok(&num) { return fail("Sprawdź numer karty."); }
                    dict! {"label" => t("label"), "number" => num, "month" => m, "year" => y, "name" => t("name")}
                }
                "forms" => { let l: List = old.get("fields").l().iter().enumerate().map(|(i, o)| { let o = o.d().copy(); o.set("v", t(&i.to_string())); V::from(o) }).collect(); dict! {"fields" => l} }
                _ => { if eds[1..].iter().all(|e| e.0 == "country" || t(&e.0).is_empty()) { return fail("Wpisz adres."); } let n = Dict::new(); for e in &eds { n.set(&e.0, t(&e.0)); } n }
            };
            let ts = now() as i64;
            match &x {
                None => { new.set("ts", ts); vault.data().sublist(&kind).push(new); }
                Some(x) if new.items().iter().any(|(k, v)| x.get(k) != *v) => {
                    let y = current(&vault, &kind, x); let ts = if kind == "logins" { vault.stamp(&x.get("origin").s(), &x.get("user").s()) } else { ts };
                    let y = y.unwrap_or_else(|| { let y = x.copy(); vault.data().sublist(&kind).push(y.clone()); y });   // w międzyczasie usunięty na innym urządzeniu – zmieniony wpis zostaje
                    y.update(&new); y.set("ts", ts);
                }
                Some(_) => { w.accept(); return; }
            }
            vault.save(); w.accept();
        };
        d.footer(vec![], vec![btn("Anuluj", move || w.reject()), primary("Zapisz", save)]); fit_scroll(&w, &sc);
        let ok = d.exec(); w.deleteLater(); if ok { self.fill(); }
    }
}
