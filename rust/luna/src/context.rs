//! Menu prawego przycisku na stronie, zakreślenia, ukrywanie elementów, ostrzeżenie o fałszywych stronach, podgląd linku, AI.
use crate::prelude::*;
use QWebEnginePageE::WebAction as A;

const NOTE: (&str, &str) = ("Notatka", "Notatka do zakreślenia:");
/// `szablon.format(**d)`: jedno przejście – klamry w treści strony niczego nie podmieniają.
pub fn fill(tpl: &str, d: &[(&str, &str)]) -> String {
    let mut o = String::new(); let mut s = tpl;
    while let Some(i) = s.find('{') { o += &s[..i]; let Some(z) = s[i..].find('}') else { break }; match d.iter().find(|x| x.0 == &s[i + 1..i + z]) { Some(x) => o += x.1, None => o += &s[i..=i + z] } s = &s[i + z + 1..]; } o + s
}
fn page_text(r: &V) -> Option<[String; 3]> { let d = r.str().and_then(json_loads)?.dict()?; Some(["title", "url", "text"].map(|k| d.get(k).s())) }

impl Browser {
    // --- ostrzeżenie przed fałszywą stroną logowania (domena udająca bank, sklep, pocztę…) ---
    pub fn check_phishing(&self, v: &WebView) {
        if !v.exists() { return; } let host = v.w.url().host().to_lowercase(); if host.is_empty() || !self.feature("login_guard") || self.store.settings.get("phish_trust").l().has_str(&host) { return; } let brand = phish::lookalike(&host, &phish::known_login_domains()); if brand.is_empty() { return; }
        for ms in [300, 2500] {   // formularze logowania dorysowywane skryptami
            let (v, host, brand) = (v.clone(), host.clone(), brand.clone());
            self.later(ms, move |b| { let (me, v2, h, br) = (b, v.clone(), host.clone(), brand.clone()); safe_js_cb(&v.w, "!!document.querySelector('input[type=password]')", bind!(me, |has| {
                if !has.truthy() || me.web().as_ref() != Some(&v2) || v2.w.url().host().to_lowercase() != h { return; } let (v3, u, h2) = (v2.clone(), format!("https://{br}"), h.clone());
                me.notice().ask(&format!("Uwaga: {h} może podszywać się pod {br}. Nie wpisuj tu hasła ani danych karty."), vec![(format!("Przejdź na {br}"), Some(Rc::new(move || if v3.exists() { v3.w.setUrl(&QUrl::new_s(&u)); })), true), ("To zaufana strona".into(), me.act_fn(move |b| b.phish_trust(&h2)), false)], "shield");
            })); });
        }
    }
    fn phish_trust(&self, h: &str) { let l = self.store.settings.sublist("phish_trust"); if !l.has_str(h) { l.push(h); self.store.save_soon(); } }

    // --- „Ukryj ten element” – reguła trafia do „Moich filtrów” ---
    pub fn pick_element(&self, v: &WebView, at: Option<(i64, i64)>, up: i64) {
        let (me, v2) = (self, v.clone());
        luna_page::pick_element(v, at, up, bind!(me, |d| {
            let sel = d.get("sel").s(); if sel.is_empty() { return me.notice().info("Nie udało się wskazać elementu.", 3000, "target"); } let (a, b, c) = (v2.clone(), v2.clone(), v2.clone());
            me.notice().ask(&format!("Ukryć zaznaczony element? ({}×{} px, pasujących: {})", d.get("w").text(), d.get("h").text(), d.get("n").text()), vec![("Ukryj na zawsze".into(), me.act_fn(move |x| x.hide_element(&a, &sel)), true), ("Większy obszar".into(), me.act_fn(move |x| x.pick_element(&b, None, 1)), false), ("Anuluj".into(), Some(Rc::new(move || pick_cancel(&c))), false)], "target");
        }));
    }
    fn hide_element(&self, v: &WebView, sel: &str) {
        if !v.exists() { return; } let rule = format!("{}##{sel}", ab::base_domain(&v.w.url().host())); pick_hide(v, sel);
        if let Some(s) = crate::shield() { let f = s.user_filters(); let cur = f.trim_end_matches('\n'); if !cur.lines().any(|l| l == rule) { s.set_user_filters(&if cur.is_empty() { format!("{rule}\n") } else { format!("{cur}\n{rule}\n") }); } }
        self.notice().info(&format!("Ukryto. Reguła zapisana w „Moich filtrach”: {rule}"), 5000, "target");
    }
    pub fn restore_hidden(&self, dom: &str) {
        let Some(s) = crate::shield() else { return }; let p = format!("{dom}##"); let f = s.user_filters(); let keep: Vec<&str> = f.lines().filter(|l| !l.starts_with(&p)).collect(); s.set_user_filters(&if keep.is_empty() { String::new() } else { keep.join("\n") + "\n" });
        self.notice().info(&format!("Przywrócono ukryte elementy na {dom} (odśwież stronę za chwilę)."), 4000, "target");
    }
    /// Podgląd linku (Shift+klik); wyłączony – link otwiera się w nowej karcie.
    pub fn peek(&self, url: &str, container: &str) {
        if !self.feature("link_peek") { return self.open_url_new_tab(url, container); } let old = self.s.peek.borrow().up(); old.unwrap_or_else(|| { let p = PeekOverlay::new(self.w, self.tb()); *self.s.peek.borrow_mut() = p.weak(); p }).open(url, container);
    }

    // --- AI znające stronę (podsumowanie, pytania, porównanie kart, wyjaśnienie zaznaczenia) ---
    pub fn ai_ask(&self, mode: &str, sel: &str) {
        if !self.feature("assistant") { return self.notice().info("Asystent AI jest wyłączony (Ustawienia → Asystent AI).", 4000, "assistant"); } let (me, tpl) = (self, txt::AI_PROMPTS().get(mode).s());
        if mode == "compare" {
            let v: Vec<WebView> = self.tabs().iter().filter(|t| !t.on_home() && !t.asleep.get() && t.pending.borrow().is_empty()).filter_map(|t| t.main()).filter(|v| v.w.url().scheme().starts_with("http")).take(6).collect();
            if v.len() < 2 { return self.notice().info("Do porównania otwórz co najmniej dwie karty ze stronami.", 4000, "assistant"); } let got: Rc<RefCell<Vec<Option<V>>>> = Rc::new(RefCell::new(vec![None; v.len()]));
            for (i, w) in v.iter().enumerate() { let (got, tpl) = (got.clone(), tpl.clone()); safe_js_cb(&w.w, &js_fmt(txt::PAGE_TEXT_JS, &["4000"]), bind!(me, |r| {
                got.borrow_mut()[i] = Some(r); if got.borrow().iter().any(|x| x.is_none()) { return; }
                let p: Vec<String> = got.borrow().iter().flatten().enumerate().filter_map(|(k, r)| page_text(r).map(|[t, u, x]| format!("### {}. {t}\n{u}\n\n{x}", k + 1))).collect(); me.ai_send(&format!("Porównaj otwarte karty ({})", p.len()), &fill(&tpl, &[("pages", &p.join("\n\n"))]), true, None);
            })); } return;
        }
        let Some(v) = self.web().filter(|v| ["http", "https", "file"].contains(&&v.w.url().scheme()[..])) else { return self.notice().info("Najpierw otwórz stronę w karcie.", 3000, "assistant") };
        if mode == "ask" && self.ai().on_luna() { if !self.ai().w.isVisible() { self.toggle_assistant(); } self.ai().ensure(); if let Some(c) = self.ai().luna() { c.attach_page(); } return; }
        if mode == "explain" { return self.ai_send(&format!("Wyjaśnij: „{}”", cut(sel, 300)), &fill(&tpl, &[("title", &v.w.title()), ("url", &v.url()), ("text", &cut(sel, 6000))]), true, None); } let send = mode != "ask";
        safe_js_cb(&v.w, &js_fmt(txt::PAGE_TEXT_JS, &["14000"]), bind!(me, |r| if let Some([t, u, x]) = page_text(&r) { me.ai_send(&format!("Podsumuj stronę „{}”", cut(&t, 120)), &fill(&tpl, &[("title", &t), ("url", &u), ("text", &x)]), send, None); }));
    }
    /// Wkleja tekst (albo obraz) w pole czatu otwartej usługi AI – prawdziwe wklejenie – i opcjonalnie wysyła Enterem. Bez kluczy API: używa Twojej sesji w panelu.
    /// Gdy wybrana jest LunaAI, tekst idzie prosto do rozmowy, a widać w niej krótkie `label`.
    pub fn ai_send(&self, label: &str, text: &str, submit: bool, image: Option<&QPixmap>) {
        if !self.ai().w.isVisible() { self.toggle_assistant(); } self.ai().ensure(); if self.ai().on_luna() && let Some(c) = self.ai().luna() { return match image { Some(p) => c.set_image(Some(p)), None => c.ask_about(label, text) }; } let Some(v) = self.ai().current() else { return };
        self.ai_go(Rc::new(AiJob { v, name: self.ai().provider(), text: text.into(), submit, image: image.map(|p| p.copy()), old: QGuiApplication::clipboard().text() }), 0);
    }
    fn ai_go(&self, j: Rc<AiJob>, tries: i64) {
        if !j.v.exists() { return; } if !self.ai().ready(&j.name) && tries < 40 { return self.later(500, move |b| b.ai_go(j.clone(), tries + 1)); }   // czat jeszcze się ładuje
        let (me, v) = (self, j.v.clone()); safe_js_cb(&v.w, txt::CHAT_INPUT_JS, bind!(me, |ok| { let (j, ok) = (j.clone(), ok.truthy()); if ok || tries >= 6 { me.later(if tries != 0 { 300 } else { 0 }, move |b| b.ai_paste(&j, ok)); } else { me.later(800, move |b| b.ai_go(j.clone(), tries + 1)); } }));
    }
    fn ai_paste(&self, j: &Rc<AiJob>, ok: bool) {
        let cb = QGuiApplication::clipboard(); match &j.image { Some(p) => cb.setPixmap(p), None => cb.setText(&j.text) }
        if !ok { return self.notice().info(&format!("Nie znalazłem pola czatu – zaloguj się w panelu AI. {}", if j.image.is_some() { "Obraz jest w schowku (Ctrl+V)." } else { "Treść strony jest w schowku (Ctrl+V)." }), 8000, "assistant"); }
        if !j.v.exists() { return; } j.v.w.setFocus(); j.v.page.w.triggerAction(A::Paste); if j.image.is_some() { return self.notice().info("Obraz wklejony do czatu – dopisz pytanie i wyślij.", 5000, "assistant"); }
        if j.submit { let v = j.v.clone(); let nr = serial(v.w.0); single_shot(700, move || if serial(v.w.0) == nr { press_enter(&v.w) }); } let j = j.clone(); single_shot(2000, move || { let c = QGuiApplication::clipboard(); if c.text() == j.text { c.setText(&j.old); } });   // przywróć schowek
    }

    // --- menu prawego przycisku na stronie ---
    pub fn page_context_menu(&self, v: &WebView, d: &PageMenu, hl: &str, pos: &QPoint) {
        if !v.exists() { return; } let m = &QMenu::new_Widget(self.w); m.on_aboutToHide({ let m = *m; move || m.deleteLater() }); let page = v.page.w; let shelf = !self.private && self.feature("shelf"); let board = self.board_on(); let (link, sel) = (d.link.clone(), strip(&d.sel).to_owned());
        let trig = |k: &str, t: &str, a: i64| self.act(m, k, t, "", true, move |_| if living(page.0) { page.triggerAction(a); }); let copy = |t: &str, k: &str, s: String| { self.act(m, k, t, "", true, move |_| QGuiApplication::clipboard().setText(&s)); }; let with = |k: &str, t: &str, f: fn(&Browser, &WebView)| { let v = v.clone(); self.act(m, k, t, "", true, move |b| if v.exists() { f(b, &v); }); };
        let open = |m: &QMenu, icon: &QIcon, t: &str, u: &str, c: &str| { let (u, c) = (u.to_owned(), c.to_owned()); self.act_icon(m, icon, t, move |b| b.open_url_new_tab(&u, &c)); };
        if !d.miss.is_empty() {   // podpowiedzi pisowni
            for s in d.sugg.iter().take(6) { let a = m.addAction(s); let f = a.font(); f.setBold(true); a.setFont(&f); let s = s.clone(); a.on_triggered(move |_| if living(page.0) { page.replaceMisspelledWord(&s); }); } if d.sugg.is_empty() { m.addAction("Brak podpowiedzi pisowni").setEnabled(false); } m.addSeparator();
        }
        if !hl.is_empty() {   // zakreślenie pod kursorem
            let (w, h) = (v.clone(), hl.to_owned()); self.act(m, "edit", "Notatka do zakreślenia…", "", true, move |b| b.highlight_note(&w, &h)); let (w, h) = (v.clone(), hl.to_owned()); self.act(m, "trash", "Usuń zakreślenie", "", true, move |_| if w.exists() { remove_highlight(&w, &h); }); m.addSeparator();
        }
        if !link.is_empty() {
            open(m, &glyph("plus"), "Otwórz link w nowej karcie", &link, &v.container); let u = link.clone(); self.act(m, "split", "Otwórz link w podziale ekranu", "", true, move |b| b.open_in_split(&u)); let c = m.addMenu_Icon_s(&glyph("layers"), "Otwórz link w kontenerze"); let u = link.clone(); self.act_plain(&c, "Bez kontenera (zwykły profil)", move |b| b.open_url_new_tab(&u, ""));
            for x in self.containers().iter() { open(&c, &tab_icon(None, Some(&x.get("color").s()), false), &x.get("name").s(), &link, &x.get("id").s()); } trig("window", "Otwórz link w nowym oknie", A::OpenLinkInNewWindow); m.addSeparator(); copy("Kopiuj link", "copy", link.clone()); let cl = clean_url(&link);
            if cl != link { copy("Kopiuj czysty link (bez śledzenia)", "copy", cl.clone()); } self.act(m, "qr", "Kod QR linku", "", true, move |b| show_qr(b.w, &cl)); send_to_device_menu(m, &link, ""); if shelf { let u = link.clone(); self.act(m, "shelf", "Odłóż link na Półkę", "", true, move |b| b.shelf_link(&u, "")); } if board { let u = link.clone(); self.act(m, "board", "Przypnij link na Tablicę", "", true, move |b| b.board_link(&u, "")); } trig("download", "Zapisz plik z linku…", A::DownloadLinkToDisk); m.addSeparator();
        }
        if d.image && !d.media_url.is_empty() {
            let u = d.media_url.clone(); open(m, &glyph("external"), "Otwórz obraz w nowej karcie", &u, &v.container); trig("save", "Zapisz obraz jako…", A::DownloadImageToDisk); trig("copy", "Kopiuj obraz", A::CopyImageToClipboard); trig("copy", "Kopiuj adres obrazu", A::CopyImageUrlToClipboard); if board { let u = u.clone(); self.act(m, "board", "Przypnij obraz na Tablicę", "", true, move |b| b.board_image(&u)); } if shelf { let (u, f, t) = (u.clone(), v.url(), v.w.title()); self.act(m, "shelf", "Odłóż obraz na Półkę", "", true, move |b| b.shelf_image(&u, &f, &t)); }
            if u.starts_with("http://") || u.starts_with("https://") { self.act(m, "search", "Szukaj tym obrazem (Google Lens)", "", true, move |b| b.lens_url(&u)); } else { with("search", "Szukaj tym obrazem (Google Lens)", |b, v| b.clip_image_then(v, |b, p| b.lens_search(p))); }
            if self.feature("assistant") { with("assistant", "Zapytaj AI o ten obraz", |b, v| b.clip_image_then(v, |b, p| b.ai_image(p))); } m.addSeparator();
        }
        if d.video { trig("play", "Odtwórz / wstrzymaj", A::ToggleMediaPlayPause); self.act(m, "external", "Obraz w obrazie", "", true, |b| b.pip()); self.speed_menu(m, v); trig("eye", "Pokaż / ukryj sterowanie", A::ToggleMediaControls); m.addSeparator(); }
        if d.edit {
            trig("undo", "Cofnij", A::Undo); trig("redo", "Ponów", A::Redo); m.addSeparator(); for (k, t, a) in [("cut", "Wytnij", A::Cut), ("copy", "Kopiuj", A::Copy), ("paste", "Wklej", A::Paste), ("paste", "Wklej jako zwykły tekst", A::PasteAndMatchStyle), ("select", "Zaznacz wszystko", A::SelectAll)] { trig(k, t, a); }
            let adr = addresses(); if !adr.is_empty() { let s = m.addMenu_Icon_s(&glyph("home"), "Wypełnij adres"); for a in adr.iter() { let (a, v) = (a.d(), v.clone()); self.act_plain(&s, &address_name(&a, "Adres"), move |_| if v.exists() { fill_address(&v, &a, |_| {}); }); } }
            let cards = luna_secure::saved("cards"); if !cards.is_empty() { let s = m.addMenu_Icon_s(&glyph("card"), "Wypełnij kartę"); for c in cards.iter() { let (c, v) = (c.d(), v.clone()); self.act_plain(&s, &luna_secure::card_title(&c), move |_| if v.exists() { fill_card(&v, &c); }); } } m.addSeparator();
        }
        if !sel.is_empty() {
            let short = cut(&sel, 28) + if sel.chars().count() > 28 { "…" } else { "" }; if !d.edit { trig("copy", "Kopiuj", A::Copy); } if shelf { let s = sel.clone(); self.act(m, "shelf", "Odłóż na Półkę", "", true, move |b| b.shelf_text(&s)); } if board { let s = sel.clone(); self.act(m, "board", "Przypnij na Tablicę", "", true, move |b| b.board_text(&s)); } let e = current_engine(); open(m, &glyph("search"), &format!("Szukaj „{short}” w {e}"), &search_url(&quote(&sel, "/")), &v.container);
            let s = sel.clone(); self.act(m, "swap", &format!("Przetłumacz „{short}”"), "", true, move |b| { TranslatePopup::new(b.w, &b.store, &s, &QCursor::pos()); }); if self.feature("assistant") { let s = sel.clone(); self.act(m, "assistant", "Wyjaśnij z AI", "", true, move |b| b.ai_ask("explain", &s)); }
            if !d.edit {
                let h = m.addMenu_Icon_s(&glyph("edit"), "Zakreśl"); let cs = txt::HL_COLORS().l(); for c in cs.iter() { let (col, v) = (c.at(1).s(), v.clone()); self.act_icon(&h, &tab_icon(None, Some(&col), false), &c.at(0).s(), move |b| b.highlight_selection(&v, &col, false)); }
                h.addSeparator(); let (v, col) = (v.clone(), cs.at(0).at(1).s()); self.act_plain(&h, "Zakreśl i dodaj notatkę…", move |b| b.highlight_selection(&v, &col, true));
            } m.addSeparator();
        }
        if link.is_empty() && sel.is_empty() && !d.edit && !d.image && !d.video {   // sama strona
            let h = v.w.history(); for (k, t, a, sc, on) in [("back", "Wstecz", A::Back, "Alt+Left", h.canGoBack()), ("forward", "Dalej", A::Forward, "Alt+Right", h.canGoForward()), ("reload", "Odśwież", A::Reload, "F5", true)] { self.act(m, k, t, sc, on, move |_| if living(page.0) { page.triggerAction(a); }); } m.addSeparator();
            self.act(m, "swap", &if self.translating(v) { "Pokaż oryginał".into() } else { format!("Przetłumacz stronę na: {}", txt::LANGS().get(&translate_target(&self.store)).s()) }, "Ctrl+Shift+L", true, |b| b.translate_page()); self.act(m, "book", "Tryb czytania", "F9", true, |b| b.toggle_reader());
            if self.feature("assistant") { let s = m.addMenu_Icon_s(&glyph("assistant"), "AI"); for (k, t, a) in [("assistant", "Podsumuj stronę", "summary"), ("assistant", "Zapytaj o tę stronę", "ask"), ("tabs", "Porównaj otwarte karty", "compare")] { self.act(&s, k, t, "", true, move |b| b.ai_ask(a, "")); } }
            self.act(m, "book", "Dodaj do „Do przeczytania”", "Ctrl+Shift+O", true, |b| b.read_later_add()); with("qr", "Kod QR strony", |b, v| show_qr(b.w, &clean_url(&v.url()))); send_to_device_menu(m, &v.url(), &v.w.title()); with("copy", "Kopiuj czysty link strony", |_, v| QGuiApplication::clipboard().setText(&clean_url(&v.url())));
            self.act(m, "save", "Zapisz stronę jako…", "Ctrl+S", true, |b| b.save_page()); self.act(m, "print", "Drukuj…", "Ctrl+P", true, |b| b.print_page()); self.speed_menu(m, v); m.addSeparator(); self.act(m, "app", "Wyświetl źródło strony", "Ctrl+U", true, |b| b.view_source());
        }
        if !self.private && self.feature("watch") && v.url().starts_with("http") { let (v, pt) = (v.clone(), d.pt); self.act(m, "eye", "Obserwuj ten fragment…", "", true, move |b| if v.exists() { b.watch_pick(&v, Some(pt), 0); }); }
        if !self.private && self.feature("live_tiles") && v.url().starts_with("http") { let (v, pt) = (v.clone(), d.pt); self.act(m, "home", "Przypnij kawałek do ekranu głównego", "", true, move |b| if v.exists() { b.clip_pick(&v, pt.0, pt.1); }); }
        if !d.edit { let (v, pt) = (v.clone(), d.pt); self.act(m, "target", "Ukryj ten element…", "", true, move |b| if v.exists() { b.pick_element(&v, Some(pt), 0); }); }
        if !link.is_empty() { let c = v.container.clone(); self.act(m, "eye", "Podgląd linku (Shift+klik)", "", true, move |b| b.peek(&link, &c)); } trig("tools", "Zbadaj element", A::InspectElement); m.popup(pos);
    }
    fn speed_menu(&self, m: &QMenu, v: &WebView) { let s = m.addMenu_Icon_s(&glyph("play"), "Prędkość odtwarzania filmu"); for r in [0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] { let v = v.clone(); self.act_plain(&s, &format!("{r}×{}", if r == 1.0 { "  (normalna)" } else { "" }), move |_| if v.exists() { set_speed(&v, r); }); } }
    pub fn open_in_split(&self, url: &str) {
        let Some(t) = self.cur() else { return }; if !t.sides().is_empty() { let c = t.container.borrow().clone(); return self.open_url_new_tab(url, &c); } if t.main().is_none() || t.on_home() { t.go(url) } else { t.split_with(url, None) }   // podział już jest – nowa karta z linkiem
    }

    // --- zakreślenia i notatki ---
    fn highlight_selection(&self, v: &WebView, color: &str, ask: bool) {
        let note = if ask { let Some(n) = get_text(&self.w, NOTE.0, NOTE.1, "", true) else { return }; n } else { String::new() }; if !v.exists() { return; } let me = self;
        capture_highlight(v, color, &note, bind!(me, |ok| if ok { me.notice().info("Zakreślenie zapisane – zobaczysz je po powrocie na tę stronę.", 3500, "edit"); }));
    }
    fn highlight_note(&self, v: &WebView, id: &str) { let cur = Highlights::for_url(&v.url()).iter().find(|h| h.get("id") == id).map(|h| h.get("note").s()).unwrap_or_default(); if let Some(n) = get_text(&self.w, NOTE.0, NOTE.1, &cur, true) && v.exists() { note_highlight(v, id, strip(&n)); } }
    pub fn show_highlights(&self) { HighlightsDialog::new(self.tb()).exec(); }
}
/// Tekst albo obraz czekający na wklejenie do czatu.
struct AiJob { v: WebView, name: String, text: String, submit: bool, image: Option<QPixmap>, old: String }
