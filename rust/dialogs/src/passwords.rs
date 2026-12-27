//! Strona ustawień „Hasła i blokada”: sejf, generator, aliasy e-mail, wycieki, adresy do formularzy.
use crate::{hooks::*, import::ImportDialog, keychain::KeychainDialog, kit::*, pages::feature_row, settings::SettingsDialog};
use luna_base::{HttpReply, py_to_int, strip, txt};
use luna_core::{qt::*, *};
use luna_secure::{LeakCheck, totp_code, vault};
use luna_ui::*;
use std::{cell::RefCell, rc::Rc};
use Qt::ItemDataRole::UserRole;

const HIDDEN: &str = "••••••••";
fn entry(x: &Dict, pw: &str) -> String { let u = x.get("user").s(); format!("{}   ·   {}   ·   {pw}", QUrl::new_s(&x.get("origin").s()).host(), if u.is_empty() { "(bez loginu)" } else { &u }) }

pub(crate) fn page_passwords(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Hasła i blokada", "Hasła są szyfrowane na tym komputerze i nigdzie nie są wysyłane.");
    let (st, b, dw) = (dlg.store.clone(), dlg.browser.clone(), QWidget(dlg.w.0)); let v = vault(); section(&l, "Zapisywanie i wypełnianie", ""); for id in ["passwords", "autofill", "otp_offer"] { add_row(&l, feature_row(dlg, id)); }
    let kc = v.as_ref().map(|_| { let k = QPushButton::new_s("Otwórz…"); k.setIcon(&glyph("key")); add_row(&l, row("Pęk kluczy", "Zobacz, zmień albo usuń zapisane hasła, karty, adresy i formularze.", k)); k });
    match &v { None => add_row(&l, row("", "Menedżer haseł wymaga Windows albo pakietu keyring (pip install keyring).", Nil)), Some(v) => { let e = v.error.borrow().clone(); if !e.is_empty() { add_row(&l, row("", &e, Nil)); } } }
    crate::lockpage::lock_rows(dlg, &l);
    more(&l, "Więcej opcji", |l| {
    section(l, "Lista haseł", ""); let (r, bv) = block("Zapisane hasła", ""); let flt = glass_in("Szukaj strony lub loginu…"); bv.addWidget(flt); let lw = wlist(0); lw.setMinimumHeight(170); bv.addWidget(lw);
    let fill = Rc::new(move || {
        lw.clear(); let Some(v) = vault() else { return }; let q = luna_base::Query::new(&flt.text()); let mut all = v.logins(None); all.sort_by_key(|x| x.get("origin").s());
        let hay: Vec<String> = all.iter().map(|x| fold(&format!("{} {}", x.get("origin").s(), x.get("user").s()))).collect();
        for x in q.pick(hay.iter().map(|h| &h[..])).0.into_iter().map(|i| &all[i]) {
            let (o, u) = (x.get("origin").s(), x.get("user").s());
            let it = QListWidgetItem::new_s(&(entry(x, HIDDEN) + if x.get("totp").truthy() { "   ·   2FA" } else { "" })); it.setData(UserRole, &V::from(list![o, u]).json()); lw.addItem(it);
        }
    });
    let f = fill.clone(); live_search(&flt, move || f()); fill();
    let cur = move || { let d = user_data(&lw.currentItem()); if d.is_null() { return None; } vault()?.find(&d.at(0).s(), &d.at(1).s()) };
    let host = |x: &Dict| QUrl::new_s(&x.get("origin").s()).host();
    let f = fill.clone(); let remove = move || if let Some(x) = cur() && question(&dw, "Luna", &format!("Usunąć hasło dla {}?", host(&x))) && let Some(v) = vault() { v.remove(&x.get("origin").s(), &x.get("user").s()); f(); };
    let f = fill.clone(); let set_totp = move || {
        let Some(x) = cur() else { return };
        let label = format!("Klucz uwierzytelniania dwuskładnikowego dla {}\n(tekstowy klucz z ustawień 2FA strony albo adres otpauth://… z kodu QR;\npuste pole usuwa klucz):", host(&x));
        let Some(key) = get_text(&dw, "Klucz 2FA", &label, &x.get("totp").s()) else { return }; let key = strip(&key);
        if !key.is_empty() && totp_code(key, None).is_none() { QMessageBox::warning(dw, "Klucz 2FA", "To nie wygląda na poprawny klucz 2FA (Base32 albo otpauth://…)."); return; }
        x.set("totp", key); if let Some(v) = vault() { x.set("ts", v.stamp(&x.get("origin").s(), &x.get("user").s())); v.save(); } f();   // nowszy wpis – klucz trafi też na inne komputery
        if let Some((c, left)) = totp_code(key, None).filter(|_| !key.is_empty()) {
            let (a, z) = c.split_at(c.len().min(3)); QMessageBox::information(dw, "Klucz 2FA", &format!("Zapisano. Bieżący kod: {a} {z} (ważny {left} s).\nKod znajdziesz w menu klucza na pasku i Luna zaproponuje jego wpisanie."));
        }
    };
    button_row(&bv, vec![("Pokaż", Box::new(move || if let Some(x) = cur() { lw.currentItem().setText(&entry(&x, &x.get("pw").s())); })),
        ("Kopiuj hasło", Box::new(move || if let Some(x) = cur() { copy_secret(&x.get("pw").s()); })),
        ("Kopiuj login", Box::new(move || if let Some(x) = cur() { QGuiApplication::clipboard().setText(&x.get("user").s()); })), ("Klucz 2FA…", Box::new(set_totp)), ("Usuń", Box::new(remove))]);
    let never = v.as_ref().map_or(0, |v| v.data().get("never").l().len());
    if never > 0 { let nv = QPushButton::new_s(&format!("Wyczyść listę „Nigdy” ({never})")); nv.on_clicked(move |_| { if let Some(v) = vault() { v.data().set("never", List::new()); v.save(); } nv.hide(); }); add_left(&bv, nv); } add_row(l, r);
    let (r, bv) = block("Generator haseł", ""); let g = hbox(8); let n = py_to_int(&st.settings.get("pw_len")).unwrap_or(20);
    let out = QLineEdit::new_s(&gen_password(n.max(0) as usize)); out.setObjectName(b"glassin"); out.setReadOnly(true);
    let ln = QComboBox::new(); for n in [12i64, 16, 20, 24, 32] { ln.addItem_s_v(&format!("{n} znaków"), &n.into()); } ln.setCurrentIndex(ln.findData(&n.into()).max(0));
    let s = st.clone(); let regen = Rc::new(move || { let n = V::from(ln.currentData()); s.settings.set("pw_len", n.clone()); s.save_soon(); out.setText(&gen_password(n.i().max(0) as usize)); });
    let again = regen.clone(); ln.on_currentIndexChanged(move |_| again()); let nb = push("Nowe", move || regen()); let cb = push("Kopiuj", move || copy_secret(&out.text()));
    g.addWidget_Widget_i(out, 1); g.addWidget(ln); g.addWidget(nb); g.addWidget(cb); bv.addLayout(g); add_row(l, r);
    section(l, "Aliasy e-mail", ""); let ddg = v.as_ref().is_some_and(|v| v.data().get("ddg").truthy());
    let (r, bv) = block("Jednorazowe aliasy e-mail", if ddg { "DuckDuckGo: połączono – aliasy @duck.com przekazują pocztę na Twoją skrzynkę i ukrywają prawdziwy adres." } else {
        "DuckDuckGo: niepołączono. Kliknij „Połącz DuckDuckGo”, zaloguj się w karcie i raz kliknij „Generate Private Duck Address” – Luna zapamięta sesję. Do tego czasu Luna tworzy aliasy z plusem (adres+strona@…), które pozwalają odfiltrować spam i wykryć wyciek." });
    let br_row = hbox(8); let db = QPushButton::new_s(if ddg { "Rozłącz DuckDuckGo" } else { "Połącz DuckDuckGo" }); let br = b.clone();
    db.on_clicked(move |_| if ddg { if let Some(v) = vault() { v.data().set("ddg", ""); v.save(); } db.setText("Połącz DuckDuckGo"); } else { br.open_url_new_tab("https://duckduckgo.com/email/"); dw.close(); });
    br_row.addWidget(db); let base = QLineEdit::new_s(&st.settings.get("alias_base").s()); base.setObjectName(b"glassin"); base.setPlaceholderText("Adres do aliasów z plusem (np. ty@gmail.com)");
    let s = st.clone(); base.on_editingFinished(move || { s.settings.set("alias_base", strip(&base.text())); s.save_soon(); }); br_row.addWidget_Widget_i(base, 1); bv.addLayout(br_row); add_row(l, r);
    if v.is_some() {
        let b2 = b.clone(); let imp = push("Importuj hasła, zakładki i historię z innej przeglądarki…", move || { ImportDialog::new(&b).exec(); }); section(l, "Dane i bezpieczeństwo", ""); let (r, bv) = block("Import z innej przeglądarki", ""); add_left(&bv, imp); add_row(l, r);
        leak_section(l, dlg); let addr = address_section(l, dw);
        if let Some(k) = kc { let (b, f) = (b2, fill.clone()); k.on_clicked(move |_| { KeychainDialog::new(b.window()).exec(); f(); addr(); }); }   // adresy też mogły się zmienić, a przyciski niżej działają według numeru wiersza
    }
    });
    l.addStretch_i(1); scroll_page(&w)
}

/// Sprawdzanie wycieków haseł (Have I Been Pwned, k-anonimowość: wysyłane jest 5 znaków skrótu SHA-1).
fn leak_section(l: &QVBoxLayout, dlg: &SettingsDialog) {
    let (r, bv) = block("Wycieki haseł", "Sprawdza, czy zapisane hasła pojawiły się w znanych wyciekach danych. Do serwisu Have I Been Pwned trafia tylko 5 pierwszych znaków skrótu SHA-1 każdego hasła – nigdy samo hasło ani jego pełny skrót (tak samo działa to w Firefoksie i Chrome).");
    let out = lbl_wrap("", "muted2"); out.hide(); bv.addWidget(out); let lst = wlist(130); lst.hide(); bv.addWidget(lst); let bt = QPushButton::new_s("Sprawdź wycieki haseł"); add_left(&bv, bt); add_row(l, r); let st = dlg.store.clone();
    bt.on_clicked(move |_| {
        out.show(); let Some(v) = vault() else { return }; let Some(c) = LeakCheck::new(&v.logins(None)) else { out.setText("Nie ma zapisanych haseł."); return };
        bt.setEnabled(false); out.setText(&c.start_text()); lst.clear(); lst.hide(); let prefixes = c.prefixes(); let c = Rc::new(RefCell::new(c));
        for p in prefixes {
            let (c, url) = (c.clone(), LeakCheck::url(&p));
            let got: Rc<dyn Fn(HttpReply)> = Rc::new(move |r: HttpReply| {
                if !c.borrow_mut().got(&p, r.status.unwrap_or(0), &r.data) || !alive(bt.0) { return; }
                let (text, items) = c.borrow().result(); bt.setEnabled(true); out.setText(&text); for i in &items { lst.addItem_s(i); } if !items.is_empty() { lst.show(); }
            });
            if hook!(test.http).is_some_and(|f| f(&url, got.clone())) { continue; }
            st.http_ex(&url, &LeakCheck::HEADERS, 20000, true, move |r| got(r));
        }
    });
}

/// Adresy do autouzupełniania formularzy (zaszyfrowane razem z hasłami).
/// Zwraca odświeżanie listy.
fn address_section(l: &QVBoxLayout, dw: QWidget) -> Rc<dyn Fn()> {
    let (r, bv) = block("Adresy do formularzy", "Luna zaproponuje wypełnienie formularza adresu (zakupy, dostawy); także z prawego przycisku w polu tekstowym → Wypełnij adres. Dane są szyfrowane na tym komputerze jak hasła.");
    let lst = wlist(110); bv.addWidget(lst); let list = || vault().map(|v| v.addresses()).unwrap_or_default();
    let fill = Rc::new(move || {
        lst.clear(); for a in list().iter() { let g = |k: &str| a.get(k).s(); let n = g("label"); lst.addItem_s(&format!("{}  ·  {} {}, {}, {} {}", if n.is_empty() { "Adres" } else { &n }, g("first"), g("last"), g("street"), g("postal"), g("city"))); }
    });
    fill(); let (f, refresh) = (fill.clone(), fill.clone());
    let edit = Rc::new(move |i: Option<usize>| {
        let cur = match i { Some(i) => list().at(i as i64).d(), None => dict! {"country" => "Polska"} };
        let d = LunaDialog::new(dw, "Adres", "home", DlgOpts { size: (500, 720), ..DlgOpts::default() }); let w = d.w; let (inner, v) = form(); let mut edits = vec![];
        for (k, name) in [("label".to_owned(), "Nazwa (np. Dom, Praca)".to_owned())].into_iter().chain(txt::ADDR_FIELDS().l().iter().map(|x| (x.at(0).s(), x.at(1).s()))) { let e = QLineEdit::new_s(&cur.get(&k).s()); e.setObjectName(b"glassin"); field_row(&v, &name).addWidget(e); edits.push((k, e)); }
        let sc = dialog_scroll(&d.body, &inner); d.footer(vec![], vec![btn("Anuluj", move || w.reject()), primary("Zapisz", move || w.accept())]); fit_scroll(&w, &sc);
        if d.exec() {
            let new = Dict::new(); for (k, e) in &edits { new.set(k, strip(&e.text())); }
            match i { None => list().push(new), Some(i) => list().set(i, new) } if let Some(v) = vault() { v.save(); } f();
        }
        w.deleteLater();
    });
    let row = move || usize::try_from(lst.currentRow()).ok(); let e = edit.clone();
    button_row(&bv, vec![("Dodaj adres", Box::new(move || edit(None))), ("Edytuj", Box::new(move || if let Some(i) = row() { e(Some(i)); })),
        ("Usuń", Box::new(move || if let Some(i) = row() { list().remove(i); if let Some(v) = vault() { v.save(); } fill(); }))]); add_row(l, r);
    refresh
}
