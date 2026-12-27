//! Tarcza (blokada reklam), hasła, kody 2FA, aliasy e-mail i pęk kluczy.
use crate::prelude::*;

impl Browser {
    /// Adres strony bieżącej karty; pusty na ekranie głównym.
    fn web_url(&self) -> String { self.web().map(|v| v.url()).unwrap_or_default() }
    pub fn shield_menu(&self, m: &QMenu) {
        drop_submenus(m); m.clear(); let url = self.web_url(); let off = |t: &str| m.addAction(t).setEnabled(false);
        match crate::shield().filter(|_| self.feature("adblock")) {
            None => off("Blokada reklam i śledzenia jest wyłączona"),
            Some(s) => {
                off(&format!("Zablokowano na tej stronie: {}", s.count(&url))); off(&format!("Łącznie od początku: {}", s.total.get())); self.act(m, "shield", "Raport prywatności tygodnia…", "", true, |b| b.show_privacy_report());
                if s.net.borrow().is_some() { off(&format!("Aktywnych reguł: {}", spaced(s.rules_total()))); } else { let t = s.status_text(); if !t.is_empty() { off(&t); } }
                if !url.is_empty() {
                    let dom = ab::base_domain(&QUrl::new_s(&url).host()); let allowed = s.allow.borrow().contains(&dom); let a = m.addAction(&format!("Blokuj na {dom}")); a.setCheckable(true); a.setChecked(!allowed); let (me, d) = (self, dom.clone()); a.on_toggled(bind!(me, |on| me.shield_allow(&d, !on)));
                    if !allowed { self.shield_details(m, &s, &url, &dom); }
                }
            }
        }
        if self.feature("consent") && url.starts_with("http") {
            m.addSeparator(); let s = ab::base_domain(&QUrl::new_s(&url).host()); let a = m.addAction(&format!("Odmawiaj ciasteczek na {s}")); a.setCheckable(true); a.setChecked(self.consent_on(&s)); let me = self; let k = s.clone(); a.on_toggled(bind!(me, |on| me.set_consent_on(&k, on))); self.act_plain(m, "Pokaż pytanie strony o ciasteczka", |b| b.consent_ask());
        }
        m.addSeparator(); self.act_plain(m, "Prywatność…", |b| b.open_settings("privacy"));
    }
    /// Co zablokowano na tej stronie (domeny i liczby) + odblokowanie jednej domeny tylko na tej stronie.
    fn shield_details(&self, m: &QMenu, s: &ab::AdBlock, url: &str, dom: &str) {
        let rows = s.breakdown(url); let exc = |m: &QMenu, t: &str, d: &str, on: bool| { let (u, d) = (url.to_owned(), d.to_owned()); self.act_plain(m, t, move |b| b.shield_exception(&u, &d, on)); };
        if !rows.is_empty() {
            m.addSeparator(); m.addAction("Zablokowane domeny (kliknij, by odblokować tylko tutaj):").setEnabled(false);
            for (d, n) in rows.iter().take(12) { let x = m.addMenu_s(&format!("{d}  ·  {n}")); exc(&x, &format!("Odblokuj {d} na {dom}"), d, true); let d = d.clone(); self.act_plain(&x, "Kopiuj nazwę domeny", move |_| QGuiApplication::clipboard().setText(&d)); }
            if rows.len() > 12 { m.addAction(&format!("…i jeszcze {} domen ({} zapytań)", rows.len() - 12, rows[12..].iter().map(|r| r.1).sum::<i64>())).setEnabled(false); }
        }
        let p = format!("{dom}##"); let n = s.user_filters().lines().filter(|l| l.starts_with(&p)).count(); if n > 0 { m.addSeparator(); let d = dom.to_owned(); self.act_plain(m, &format!("Przywróć elementy ukryte na {dom} ({n})"), move |b| b.restore_hidden(&d)); }
        let e = s.site_exceptions(url); if !e.is_empty() { m.addSeparator(); m.addAction(&format!("Odblokowane na {dom}:")).setEnabled(false); for d in e { exc(m, &format!("Przywróć blokadę: {d}"), &d, false); } }
    }
    fn shield_exception(&self, url: &str, d: &str, on: bool) { if let Some(s) = crate::shield() { s.set_site_exception(url, d, on); } self.nav("reload"); }
    pub fn shield_allow(&self, dom: &str, allow: bool) {
        let mut l = self.store.settings.get("shield_allow").l().strs(); l.retain(|d| d != dom); if allow { l.push(dom.into()); } self.store.settings.set("shield_allow", l); self.store.save_soon(); if let Some(s) = crate::shield() { s.reload(false); } self.nav("reload");
    }
    pub fn update_shield(&self) {
        let (sh, b) = (crate::shield().filter(|_| self.feature("adblock")), self.ui.shield); let on = sh.is_some(); let url = self.web_url(); let n = sh.filter(|_| !url.is_empty()).map_or(0, |s| s.count(&url)); b.setIcon(&glyph_c("shield", if on { "#e6e6e6" } else { "#6f6f6f" }));
        let l = self.s.badge.get().unwrap_or_else(|| { let l = QLabel::new_Widget(b); l.setObjectName(b"shieldbadge"); l.setAlignment(Qt::AlignmentFlag::AlignCenter); l.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_TransparentForMouseEvents, true); self.s.badge.set(Some(l)); l });
        l.setText(&if n < 1000 { n.to_string() } else { "999+".into() }); l.adjustSize(); let w = l.sizeHint().width().max(20); l.setFixedSize_i_i(w, 16); l.move_i_i(b.width() - w - 1, 1); l.setVisible(n > 0); l.raise_();
        if n > 0 && self.s.block_url.borrow().as_ref() != Some(&url) { *self.s.block_url.borrow_mut() = Some(url); ui_sound("block", 0.8, 0); }
        b.setToolTip(&if on { format!("Blokada reklam i śledzenia: zablokowano {n} na tej stronie") } else { "Blokada reklam i śledzenia wyłączona".into() });
    }

    // --- hasła, generator i aliasy e-mail ---
    pub fn vault(&self) -> Option<Rc<Vault>> { luna_secure::vault().filter(|_| self.feature("passwords")) }
    pub fn on_pw(&self, d: &Dict) {
        let Some(v) = self.vault().filter(|_| !self.private) else { return }; let (o, mut u, p) = (d.get("origin").s(), strip(&d.get("u").s()).to_owned(), d.get("p").s()); if !o.starts_with("http") { return; }
        if p.is_empty() { if !u.is_empty() { self.s.last_user.borrow_mut().insert(o, u); } return; }   // pierwszy krok logowania dwuetapowego – zapamiętaj login
        if u.is_empty() { u = self.s.last_user.borrow().get(&o).cloned().unwrap_or_default(); } let x = v.find(&o, &u); let key = (o.clone(), u.clone(), p.clone());
        if v.is_never(&o) || x.as_ref().is_some_and(|x| x.get("pw") == p[..]) || self.s.pw_pending.borrow().as_ref() == Some(&key) { return; } *self.s.pw_pending.borrow_mut() = Some(key);
        let t = format!("{} hasło dla {}{}?", if x.is_some() { "Zaktualizować" } else { "Zapisać" }, QUrl::new_s(&o).host(), if u.is_empty() { String::new() } else { format!(" ({u})") }); let (v2, o2) = (v.clone(), o.clone());
        self.notice().ask(&t, vec![("Zapisz".into(), self.act_fn(move |b| { v.put(&o, &u, &p); let e = v.error.borrow().clone(); b.notice().info(if e.is_empty() { "Hasło zapisane – zaszyfrowane na tym komputerze." } else { &e }, 6000, "key"); }), true), ("Nie teraz".into(), None, false), ("Nigdy dla tej strony".into(), Some(Rc::new(move || v2.set_never(&o2, true))), false)], "key");
    }
    pub fn show_keychain(&self) { let d = KeychainDialog::new(self.w); d.d.exec(); d.w.deleteLater(); }
    /// Jedno konto dla tej strony – wypełniamy od razu (tylko ta sama domena i protokół).
    pub fn autofill(&self, v: &WebView) { let Some(s) = self.vault() else { return }; let l = s.logins(Some(&origin_of(&v.url()))); if l.len() == 1 { fill_login(v, &l[0].get("user").s(), &l[0].get("pw").s()); } }
    pub fn key_menu(&self, m: &QMenu) {
        m.clear(); let web = self.web(); let host = |o: &str| QUrl::new_s(o).host();
        match self.vault() {
            None => m.addAction("Menedżer haseł jest wyłączony lub niedostępny").setEnabled(false),
            Some(s) => if let Some(v) = &web {
                let o = origin_of(&v.url()); let l = s.logins(Some(&o)); m.addAction(&format!("Zapisane dla {}: {}", host(&o), l.len())).setEnabled(false);
                for x in l {
                    let (v1, x1, o1) = (v.clone(), x.clone(), o.clone()); self.act(m, "key", &format!("Wypełnij: {}", x.get("user").s_or("(bez loginu)")), "", true, move |_| if v1.exists() { fill_login_at(&v1, &o1, &x1.get("user").s(), &x1.get("pw").s()); });
                    if x.get("totp").truthy() && let Some((c, left)) = totp_code(&x.get("totp").s(), None) { let v2 = v.clone(); self.act(m, "timer", &format!("Kod 2FA: {} {}  (jeszcze {left} s) – wpisz", &c[..3], &c[3..]), "", true, move |b| b.totp(&v2, &x, "")); }
                }
            }
        }
        if let Some(v) = &web {
            m.addSeparator(); let w = v.clone(); self.act_plain(m, "Wygeneruj silne hasło i wpisz", move |b| b.generated(&w)); let w = v.clone(); self.act_plain(m, "Wstaw alias e-mail", move |b| b.fill_alias(&w));
            for c in luna_secure::saved("cards").iter() { let (w, c) = (v.clone(), c.d()); self.act(m, "card", &format!("Wypełnij kartę: {}", luna_secure::card_title(&c)), "", true, move |_| if w.exists() { fill_card(&w, &c); }); }
        }
        m.addSeparator(); self.act(m, "key", "Pęk kluczy…", "", true, |b| b.show_keychain()); self.act_plain(m, "Hasła i aliasy…", |b| b.open_settings("passwords"));
    }
    /// Wpisuje bieżący kod 2FA w pole kodu (i kopiuje go do schowka). `origin`: strona, dla której zadano pytanie.
    fn totp(&self, v: &WebView, x: &Dict, origin: &str) {
        if !v.exists() { return; } let me = self;
        match fill_totp(v, &x.get("totp").s(), origin, bind!(me, |ok| me.notice().info(if ok { "Wpisano kod 2FA." } else { "Kod 2FA jest w schowku (Ctrl+V)." }, 3000, "key"))) { Totp::Moved => self.notice().info("Strona się zmieniła – kod 2FA nie został wpisany.", 4000, "key"), Totp::BadKey => {} Totp::Sent(c) => copy_secret(&c) }
    }
    /// Strona prosi o kod 2FA, a w sejfie jest klucz dla tej witryny → propozycja wpisania kodu.
    pub fn offer_totp(&self, v: &WebView) {
        let Some(s) = self.vault().filter(|_| self.feature("otp_offer")) else { return }; let o = origin_of(&v.url()); let mut c: Vec<Dict> = s.logins(None).into_iter().filter(|x| x.get("totp").truthy() && same_site(&x.get("origin").s(), &o)).collect(); c.sort_by_key(|x| x.get("origin") != o[..]); let Some(x) = c.into_iter().next() else { return };
        for ms in [500, 2500] { let (v, x, o) = (v.clone(), x.clone(), o.clone()); self.later(ms, move |b| if v.exists() { let (me, v2, x, o) = (b, v.clone(), x.clone(), o.clone()); otp_fields(&v, bind!(me, |n| me.totp_found(&v2, &x, &o, n))); }); }
    }
    fn totp_found(&self, v: &WebView, x: &Dict, o: &str, n: i64) {
        if n == 0 || self.web().as_ref() != Some(v) || origin_of(&v.url()) != o || self.notice().asking() { return; } let u = x.get("user").s(); let who = if u.is_empty() { QUrl::new_s(&x.get("origin").s()).host() } else { u }; let (v, x, o) = (v.clone(), x.clone(), o.to_owned());
        self.notice().ask(&format!("Strona prosi o kod 2FA. Wpisać kod dla {who}?"), vec![("Wpisz kod".into(), self.act_fn(move |b| b.totp(&v, &x, &o)), true), ("Nie".into(), None, false)], "key");
    }
    fn generated(&self, v: &WebView) {
        if !v.exists() { return; } let n = self.store.settings.get("pw_len"); let pw = gen_password(py_to_int(&n).unwrap_or(20).max(0) as usize); luna_page::fill_generated(v, &pw); copy_secret(&pw); self.notice().info("Wpisano silne hasło (też w schowku). Luna zaproponuje zapis po wysłaniu formularza.", 6000, "key");
    }
    /// DuckDuckGo (adres @duck.com), gdy jest zapamiętana sesja; inaczej alias z plusem (adres+strona@…).
    fn fill_alias(&self, v: &WebView) {
        let sv = luna_secure::vault(); let tok = sv.as_ref().map(|s| s.data().get("ddg").s()).unwrap_or_default(); if tok.is_empty() { return self.plus_alias(v); }
        let req = QNetworkRequest::new_Url(&QUrl::new_s("https://quack.duckduckgo.com/api/email/addresses")); req.setRawHeader(b"Authorization", format!("Bearer {tok}").as_bytes()); req.setTransferTimeout_i(15000); let r = self.store.nam.post_NetworkRequest_y(&req, b""); let (me, v) = (self, v.clone());
        r.on_finished(bind!(me, | | {
            let st = V::from(r.attribute(QNetworkRequestE::Attribute::HttpStatusCodeAttribute)).i(); let a = String::from_utf8(r.readAll()).ok().and_then(|t| json_loads(&t)).unwrap_or_default().get("address").s(); r.deleteLater(); if !a.is_empty() { return me.put_alias(&v, &format!("{a}@duck.com"), "DuckDuckGo"); }
            if [401, 403].contains(&st) && let Some(s) = &sv { s.data().set("ddg", ""); s.save(); } me.plus_alias(&v);   // sesja DuckDuckGo wygasła
        }));
    }
    fn plus_alias(&self, v: &WebView) {
        let mut a = self.store.settings.get("alias_base").s();
        if a.is_empty() { a = get_text(&self.w, "Alias e-mail", "Twój adres e-mail (aliasy: adres+strona@…), podajesz raz:", "", false).map(|s| strip(&s).to_owned()).unwrap_or_default(); if !a.contains('@') { return; } self.store.settings.set("alias_base", &a[..]); self.store.save_soon(); }
        let Some((l, dom)) = a.split_once('@') else { return }; let site = match self.web() { Some(v) => ab::base_domain(&v.w.url().host()).split('.').next().unwrap_or("").to_lowercase(), None => "luna".into() }; let s: String = site.chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect();
        self.put_alias(v, &format!("{}+{}@{dom}", l.split('+').next().unwrap_or(""), if s.is_empty() { "luna" } else { &s }), "alias z plusem");
    }
    fn put_alias(&self, v: &WebView, a: &str, src: &str) { if v.exists() { fill_email(v, a); } QGuiApplication::clipboard().setText(a); self.notice().info(&format!("Wstawiono alias {a} ({src}) – jest też w schowku."), 6000, "key"); }
}
/// `f"{n:,}"` ze spacjami.
fn spaced(n: i64) -> String { let s = n.to_string(); let k = s.len(); s.chars().enumerate().flat_map(|(i, c)| (i > 0 && (k - i) % 3 == 0).then_some(' ').into_iter().chain([c])).collect() }
