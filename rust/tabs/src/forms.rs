//! Karty, adresy i formularze wpisane na stronie: pytanie o zapis do sejfu i propozycja wypełnienia (`Browser.on_form`).
//! Kod CVC nigdy nie jest odczytywany ani zapisywany; tryb prywatny niczego nie zapisuje; numeru karty nie wolno zapisać w dzienniku.
use crate::*;
use luna_base::{split_ws, strip, txt};
use luna_core::{qt::QUrl, *};
use luna_page::{WebView, addresses, fill_card, fill_form, origin_of};
use luna_secure::{Vault, card_date, card_ok, card_title, field, saved, util::now_i, vault};
use luna_ui::{Action, NoticeBar};
use std::{collections::HashSet, rc::Rc};

/// `fill_vault()`: sejf, gdy działa i funkcja „Karty, adresy i formularze” jest włączona.
pub fn fill_vault(b: &dyn TabBrowser) -> Option<Rc<Vault>> { vault().filter(|_| b.store().feature("autofill")) }
/// `str(x or "").strip()[:n]`
fn text(x: &V, n: usize) -> String { if x.truthy() { strip(&x.text()).chars().take(n).collect() } else { String::new() } }
fn names(f: &Dict) -> HashSet<String> { f.get("fields").l().iter().map(|x| x.get("n").s()).collect() }
fn host(o: &str) -> String { QUrl::new_s(o).host() }
/// Wspólna lista w sejfie dla rodzaju z komunikatu strony.
fn list_of(k: &str) -> List { match k { "card" => saved("cards"), "addr" => addresses(), _ => saved("forms") } }
/// Zapisany wcześniej wpis o tym samym numerze karty, adresie albo zestawie pól.
fn existing(k: &str, new: &Dict) -> Option<Dict> {
    let low = |a: &Dict, x: &str| strip(&field(a, x)).to_lowercase();
    list_of(k).iter().filter_map(|x| x.dict()).find(|x| match k {
        "card" => x.get("number") == new.get("number"), "addr" => ["street", "last", "city"].iter().all(|f| low(x, f) == low(new, f)),
        _ => x.get("origin") == new.get("origin") && names(x) == names(new),
    })
}

/// Sygnał `form_event` strony. Wywołuje go okno: `fn on_form(&self, v: &WebView, d: &Dict) { luna_tabs::on_form(self, &self.notice, v, d) }`.
pub fn on_form(b: &dyn TabBrowser, notice: &NoticeBar, view: &WebView, d: &Dict) {
    let Some(v) = fill_vault(b) else { return }; let (o, k) = (d.get("origin").s(), d.get("k").s()); if !o.starts_with("http") { return; }
    if k == "focus" { return offer_fill(b, notice, view, d, &o); }
    let id = format!("{k} {o}"); if b.private() || view.container == txt::PRIVATE || v.data().get("never_fill").l().has_str(&id) { return; }
    let g = |x: &str, n: usize| text(&d.get(x), n); let or = |a: String, b: String| if a.is_empty() { b } else { a };
    let (new, what, icon, done) = match k.as_str() {
        "card" => {
            let ((m, y), num, name) = (card_date(&d.get("month"), &d.get("year")), g("number", 300), g("name", 80)); if !card_ok(&num) || m.is_empty() { return; }
            let n = dict! {"number" => num, "month" => m, "year" => y}; if !name.is_empty() { n.set("name", name); } let t = format!("kartę {}", card_title(&n));
            (n, t, "card", "Karta zapisana – zaszyfrowana na tym komputerze, bez kodu CVC.")
        }
        "addr" => {
            let n = Dict::new(); for f in txt::ADDR_FIELDS().l().iter() { let x = f.at(0).s(); let t = g(&x, 300); if !t.is_empty() { n.set(&x, t); } }
            let full = g("full", 300); let p = split_ws(&full);
            if let Some((last, first)) = p.split_last() && !n.get("last").truthy() { if first.is_empty() { n.set("first", *last); n.set("last", ""); } else { n.set("first", first.join(" ")); n.set("last", *last); } }
            let t = format!("adres {}, {}", field(&n, "street"), or(field(&n, "city"), field(&n, "postal"))); (n, t, "home", "Adres zapisany – zaszyfrowany na tym komputerze.")
        }
        "form" => {
            let Some(l) = d.get("f").list() else { return };
            let fs: List = l.iter().take(30).filter_map(|f| { let f = f.dict()?; let (n, l, v) = (text(&f.get("n"), 120), text(&f.get("l"), 60), text(&f.get("v"), 300)); (!n.is_empty() && !v.is_empty()).then(|| dict! {"n" => n, "l" => l, "v" => v}.into()) }).collect(); if fs.len() < 2 { return; }
            (dict! {"origin" => &o[..], "fields" => fs}, format!("dane formularza ze strony {}", host(&o)), "edit", "Formularz zapisany – zaszyfrowany na tym komputerze.")
        }
        _ => return,
    };
    let old = existing(&k, &new); if old.as_ref().is_some_and(|x| new.items().iter().all(|(a, b)| x.get(a) == *b)) { return; }
    let (n, v2) = (notice.clone(), v.clone());
    // wpis i lista szukane dopiero teraz: gdy pytanie czekało, sejf mógł się zmienić (pęk kluczy, synchronizacja, przywrócenie kopii)
    let save = bind!(n, | | {
        let ts = now_i(); match existing(&k, &new) { Some(x) => { x.update(&new); x.set("ts", ts); } None => { let x = new.copy(); x.set("ts", ts); list_of(&k).push(x); } }
        v.save(); let e = v.error.borrow().clone(); n.info(if e.is_empty() { done } else { &e }, 6000, icon);
    });
    let never = move || { v2.data().sublist("never_fill").push(&id[..]); v2.save(); };
    let acts: Vec<Action> = vec![("Zapisz".into(), Some(Rc::new(save)), true), ("Nie teraz".into(), None, false), ("Nigdy dla tej strony".into(), Some(Rc::new(never)), false)];
    notice.ask_or_queue(&format!("{} {what}?", if old.is_some() { "Zaktualizować" } else { "Zapisać" }), acts, icon);
}
/// Wejście w pole karty albo znanego formularza → pytanie, czy wypełnić zapisanymi danymi.
fn offer_fill(b: &dyn TabBrowser, notice: &NoticeBar, view: &WebView, d: &Dict, o: &str) {
    if b.cur_tab().and_then(|t| t.web()).as_ref() != Some(view) || notice.asking() { return; }
    // wypełnia tylko, gdy na karcie nadal jest ta sama strona
    let act = |f: fn(&WebView, &Dict), x: Dict| -> Option<Rc<dyn Fn()>> { let (v, o) = (view.clone(), o.to_owned()); Some(Rc::new(bind!(v, | | if origin_of(&v.url()) == o { f(&v, &x); }))) }; let no = || ("Nie".into(), None, false);
    if d.get("t") == *"card" {
        let cs: Vec<Dict> = saved("cards").iter().filter_map(|c| c.dict()).take(3).collect(); if cs.is_empty() { return; }
        let acts = cs.into_iter().enumerate().map(|(i, c)| (card_title(&c), act(fill_card, c), i == 0)).chain([no()]).collect();
        return notice.ask(&format!("Wypełnić dane karty na {}? Kod CVC wpisz samodzielnie.", host(o)), acts, "card");
    }
    let here: HashSet<String> = d.get("n").l().iter().map(|x| x.text()).collect(); let mut best: Option<(usize, Dict)> = None;
    for f in saved("forms").iter().filter_map(|f| f.dict()).filter(|f| f.get("origin") == *o) { let n = names(&f).intersection(&here).count(); if best.as_ref().is_none_or(|b| n > b.0) { best = Some((n, f)); } }
    if let Some((n, f)) = best && n > 1 { notice.ask("Wypełnić ten formularz zapisanymi danymi?", vec![("Wypełnij".into(), act(fill_form, f), true), no()], "edit"); }
}
