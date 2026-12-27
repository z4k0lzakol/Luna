//! Narzędzia strony: tłumaczenie, czytanie, powiększenie, film w okienku, zrzuty, szukanie obrazem, pobieranie, zapis i druk, aktualizacje Luny.
use crate::prelude::*;
use {QWebEngineDownloadRequestE::DownloadState as Ds, QWebEnginePageE::WebAction as A};

fn json(r: &V) -> V { r.str().and_then(json_loads).unwrap_or_default() }
fn open_url(u: &str) { QDesktopServices::openUrl(&QUrl::new_s(u)); }
pub(crate) fn open_file(p: &str) { QDesktopServices::openUrl(&QUrl::fromLocalFile(p)); }
fn lang(code: &str) -> String { txt::LANGS().get(code).s() }

impl Browser {
    // --- tłumaczenie strony (Ctrl+Shift+L; ponowne wywołanie przywraca oryginał) ---
    pub fn translate_page(&self) {
        let Some(v) = self.web().filter(|v| v.w.url().scheme().starts_with("http")) else { return }; let fresh = translator_of(&v).is_none(); let tr = translator_for(&self.store, &v);
        if tr.active.get() { tr.restore(); return self.notice().info("Przywrócono oryginalny tekst strony.", 3000, "swap"); }
        if fresh || !self.s.tr_wired.borrow().contains(&(v.w.0 as usize)) { self.s.tr_wired.borrow_mut().insert(v.w.0 as usize); let me = self; tr.status.connect(self.w, bind!(me, |s| me.translate_status(&s))); let k = v.w.0 as usize; v.w.on_destroyed(bind!(me, |_o| { me.s.tr_wired.borrow_mut().remove(&k); })); }
        let t = translate_target(&self.store); self.notice().info(&format!("Tłumaczę stronę na: {}…", lang(&t)), 15000, "swap"); tr.start(Some(&t));
    }
    fn translate_status(&self, st: &str) {
        let n = self.notice(); if st == "error" { n.info("Nie udało się przetłumaczyć strony (brak połączenia z Tłumaczem Google).", 6000, "swap"); }
        else if st == "done" && n.w.isVisible() && n.text.text().starts_with("Tłumaczę") { n.ask(&format!("Strona przetłumaczona na: {}.", lang(&translate_target(&self.store))), vec![("Pokaż oryginał".into(), self.act_fn(|b| b.translate_page()), false), ("OK".into(), None, false)], "swap"); }
    }
    pub fn translating(&self, v: &WebView) -> bool { translator_of(v).is_some_and(|t| t.active.get()) }
    /// Po wczytaniu: strona deklaruje obcy język (atrybut lang) → pytanie, czy przetłumaczyć.
    pub fn offer_translation(&self, v: &WebView) {
        if !self.feature("translate_offer") || !v.exists() || !v.w.url().scheme().starts_with("http") { return; } let host = ab::base_domain(&v.w.url().host()); if self.store.settings.get("translate_never").l().has_str(&host) { return; }
        let (me, v2) = (self, v.clone());
        safe_js_cb(&v.w, "document.documentElement.lang", bind!(me, |l| {
            let (code, tgt) = (lang_code(&l.s()), translate_target(&me.store)); let base = |s: &str| s.split('-').next().unwrap_or("").to_owned();
            if code.is_empty() || base(&code) == base(&tgt) || me.web().as_ref() != Some(&v2) || me.translating(&v2) || me.notice().asking() { return; }   // inne pytanie (np. zapis hasła) ma pierwszeństwo
            let h = host.clone(); me.notice().ask(&format!("Język strony: {}. Przetłumaczyć ją na: {}?", lang(&code), lang(&tgt)), vec![("Przetłumacz".into(), me.act_fn(|b| b.translate_page()), true), ("Nigdy na tej stronie".into(), me.act_fn(move |b| b.translate_never(&h)), false), ("Nie".into(), None, false)], "swap");
        }));
    }
    fn translate_never(&self, host: &str) { let mut l = self.store.settings.get("translate_never").l().strs(); l.retain(|h| h != host); l.push(host.into()); self.store.settings.set("translate_never", l); self.store.save_soon(); }

    // --- tryb czytania (nakładka na stronę; ponowne wywołanie zamyka) ---
    pub fn toggle_reader(&self) {
        let Some(v) = self.web() else { return }; let js = txt::READER_JS.replace("%K%", &js_str(PW_KEY.as_str())).replace("%P%", &js_str(self.store.settings.get("reader").d())); let me = self;
        safe_js_cb(&v.w, &js, bind!(me, |r| if r == "none" { me.notice().info("Na tej stronie nie znaleziono artykułu do czytania.", 6000, "key"); }));
    }
    pub fn reader_on(&self, v: &WebView) -> bool { get_attr::<bool>(&v.w, "reader_on").is_some_and(|b| *b) }
    pub fn on_reader(&self, v: &WebView, d: &Dict) {
        set_attr(&v.w, "reader_on", d.get("state") == "on");
        if let Some(p) = d.get("prefs").dict() { let n = Dict::new(); for k in ["size", "serif", "width"] { if p.has(k) { n.set(k, p.get(k)); } } self.store.settings.set("reader", n); self.store.save_soon(); }
        if self.web().as_ref() == Some(v) { self.update_reader_btn(); }
    }
    pub fn update_reader_btn(&self) {
        let on = self.web().is_some_and(|v| self.reader_on(&v)); let b = self.ui.reader; if V::from(b.property("on")) == V::Bool(on) { return; }
        b.setProperty("on", &on.into()); b.setIcon(&glyph_c("book", if on { "#ffffff" } else { "#c9c9c9" })); b.setToolTip(if on { "Zamknij tryb czytania (F9)" } else { "Tryb czytania (F9)" });
    }
    pub fn open_market(&self) { let d = WidgetMarket::new(self.w, &self.store, &self.host()); d.show_tab(0); d.w.exec(); d.w.deleteLater(); }

    // --- aktualizacje Luny ---
    /// Wersja obok głównej Luny niczego nie proponuje: zmiany i wydania dotyczą oryginału, a tę wersję buduje się z kodu.
    pub fn on_update_result(&self, s: &UpdateState) {
        if !self.primary || s.behind == 0 || side_by_side() { return; } let n = s.behind;   // komunikat tylko w głównym oknie
        if s.dirty { return self.notice().ask(&format!("Dostępna nowa wersja Luny ({n} zm.), ale w folderze Luny są niezapisane zmiany – zaktualizuj przez GitHub Desktop."), vec![("OK".into(), None, false)], "app"); }
        self.notice().ask(&format!("Dostępna nowa wersja Luny ({n} {}).", odm(n, "zmiana", "zmiany", "zmian")), vec![("Zaktualizuj i uruchom ponownie".into(), self.act_fn(|b| b.apply_update()), true), ("Później".into(), None, false)], "app");
    }
    /// Luna z rozpakowanego .zip: propozycja instalacji (menu Start, pulpit, odinstalowanie w ustawieniach Windows).
    pub fn offer_install(&self) {
        self.notice().ask("Luna działa z rozpakowanego folderu. Zainstalować ją na tym komputerze? Dostaniesz skrót w menu Start i na pulpicie, a odinstalujesz ją w ustawieniach Windows.",
            vec![("Zainstaluj".into(), self.act_fn(|b| b.do_install()), true), ("Nie teraz".into(), None, false), ("Nie pytaj więcej".into(), self.act_fn(|b| { b.store.settings.set("install_never", true); b.store.save_settings(); }), false)], "download");
    }
    fn do_install(&self) {
        QGuiApplication::setOverrideCursor(&cursor(Qt::CursorShape::WaitCursor)); self.notice().info("Instaluję Lunę…", 60000, "download"); QCoreApplication::processEvents(); let r = self_install(true); QGuiApplication::restoreOverrideCursor();
        match r {
            Err(e) => self.notice().info(&format!("Nie udało się zainstalować Luny: {e}"), 8000, "download"),
            Ok(exe) => self.notice().ask("Luna jest zainstalowana – skrót jest w menu Start i na pulpicie. Uruchomić zainstalowaną Lunę? Rozpakowany folder możesz potem usunąć.", vec![("Uruchom zainstalowaną".into(), self.act_fn(move |b| { start_installed(&exe); b.quit_all(); }), true), ("Później".into(), None, false)], "download"),
        }
    }
    pub fn on_new_release(&self, ver: &str, url: &str, assets: &Dict) {
        if !self.primary || side_by_side() { return; }
        if self.feature("auto_update") && AutoInstaller::supported() && !assets.is_empty() {
            let ai = auto_installer();
            if !self.s.ai_wired.replace(true) {
                let me = self; let u = url.to_owned(); ai.ready.connect(self.w, bind!(me, |_r| me.update_ready()));
                ai.failed.connect(self.w, bind!(me, |m| { let u = u.clone(); me.notice().ask(&format!("Nie udało się automatycznie pobrać nowej wersji Luny: {m}."), vec![("Pobierz ręcznie".into(), Some(Rc::new(move || open_url(&u))), true), ("Później".into(), None, false)], "app"); }));
            }
            return ai.fetch(ver, assets);
        }
        let u = url.to_owned(); self.notice().ask("Dostępna nowa wersja Luny.", vec![("Pobierz".into(), Some(Rc::new(move || open_url(&u))), true), ("Później".into(), None, false)], "app");
    }
    /// Nowa wersja pobrana i sprawdzona: zainstaluje się przy zamknięciu Luny albo od razu po kliknięciu.
    fn update_ready(&self) {
        if !self.s.quit_hook.replace(true) { let st = self.store.clone(); QCoreApplication::instance().on_aboutToQuit(move || if st.feature("auto_update") { auto_installer().install(false); }); }
        self.notice().ask("Nowa wersja Luny jest pobrana i sprawdzona – zainstaluje się sama przy zamknięciu. Karty i dane zostają.", vec![("Uruchom ponownie i zaktualizuj".into(), self.act_fn(|b| b.install_update_now()), true), ("Przy zamknięciu".into(), None, false)], "app");
    }
    fn install_update_now(&self) { if auto_installer().install(true) { self.quit_all(); } else if AutoInstaller::other_profiles_open() { self.notice().info("Zamknij najpierw Lunę w pozostałych profilach – aktualizacja obejmuje wszystkie.", 7000, "app"); } }
    pub fn apply_update(&self) {
        QGuiApplication::setOverrideCursor(&cursor(Qt::CursorShape::WaitCursor)); let (ok, msg) = updater().pull(); QGuiApplication::restoreOverrideCursor();
        if ok { restart_luna(install_waiting_update, || self.quit_all()); } else { self.notice().ask(&format!("Nie udało się zaktualizować Luny: {}", if msg.is_empty() { "błąd git" } else { &msg }), vec![("OK".into(), None, false)], "app"); }
    }
    pub fn quit_all(&self) { for w in windows().into_iter().rev() { w.w.close(); } }   // główne okno na końcu – zapisuje sesję

    // --- powiększenie ---
    pub fn zoom(&self, step: i64) {
        let Some(v) = self.web() else { return }; let zs: Vec<f64> = txt::ZOOMS().l().iter().map(|x| x.f()).collect(); let mut z = v.w.zoomFactor();
        if step == 0 { z = 1.0; } else { let mut i = 0; for k in 1..zs.len() { if (zs[k] - z).abs() < (zs[i] - z).abs() { i = k; } } z = zs[(i as i64 + step).clamp(0, zs.len() as i64 - 1) as usize]; } v.w.setZoomFactor(z);
        let h = v.w.url().host().to_lowercase(); let one = (z - 1.0).abs(); let pct = (z * 100.0).round_ties_even() as i64;
        if !h.is_empty() && !self.private { let d = self.store.settings.sub("zoom_sites"); if one < 0.01 { d.pop(&h); } else { d.set(&h, (z * 100.0).round_ties_even() / 100.0); } self.store.save_soon(); }   // powiększenie zapamiętane dla tej witryny
        if let Some(b) = *self.s.zoom_lbl.borrow() { b.setText(&format!("{pct}%")); } self.tip(&(format!("Powiększenie: {pct}%") + &if !h.is_empty() && one > 0.01 { format!(" (zapamiętane dla {h})") } else { String::new() }));
    }
    /// Po wczytaniu: powiększenie zapamiętane dla witryny (albo 100%, gdy przechodzimy na inną witrynę).
    pub fn apply_site_zoom(&self, v: &WebView) { if v.exists() { let z = self.store.settings.get("zoom_sites").get(&v.w.url().host().to_lowercase()).f_or(1.0); if (v.w.zoomFactor() - z).abs() > 0.01 { v.w.setZoomFactor(z); } } }

    // --- YouTube ---
    pub fn on_view_url(&self, v: &WebView, u: &QUrl, reinject: bool) { yt_autoplay(&v.page.w, u); if self.feature("sponsorblock") { sponsor_url(&self.store, v, u, reinject); } }
    pub fn on_sponsor_skipped(&self, v: &WebView, d: &Dict) {
        if self.web().as_ref() == Some(v) { self.notice().info(&format!("Pominięto {} ({} s) – SponsorBlock.", txt::SB_CATS().get(&d.get("c").s()).s_or("fragment sponsorowany"), if d.has("d") { d.get("d").text() } else { "0".into() }), 3500, "play"); }
    }

    // --- adresy ---
    /// Strona z formularzem adresu (ulica + kod/miasto) → pytanie, czy wypełnić zapisanym adresem.
    pub fn offer_address(&self, v: &WebView) {
        if addresses().is_empty() || self.web().as_ref() != Some(v) { return; } let o = origin_of(&v.url());
        for ms in [600, 3000] { let (v, o) = (v.clone(), o.clone()); self.later(ms, move |me| if v.exists() { let (w, o, me2) = (v.clone(), o.clone(), me); probe_address(&v, bind!(me2, |r| me2.address_found(&w, &o, &r))); }); }   // formularze dorysowywane skryptami
    }
    fn address_found(&self, v: &WebView, o: &str, r: &V) {
        let u = v.url(); if !r.get("address").truthy() || self.web().as_ref() != Some(v) || origin_of(&u) != o || self.notice().asking() || get_attr::<String>(&v.w, "addr_offered").is_some_and(|x| *x == u) { return; }
        set_attr(&v.w, "addr_offered", u); let l = addresses(); let Some(a) = l.at(0).dict() else { return }; let same = |v: &WebView, o: &str| origin_of(&v.url()) == o;
        let (v1, o1, a1, v2, o2) = (v.clone(), o.to_owned(), a.clone(), v.clone(), o.to_owned());
        let mut acts: Vec<Action> = vec![(format!("Wypełnij: {}", address_name(&a, "adres")), Some(Rc::new(move || if same(&v1, &o1) { fill_address(&v1, &a1, |_| {}); })), true)];
        if l.len() > 1 { acts.push(("Inny adres…".into(), self.act_fn(move |b| if same(&v2, &o2) { b.pick_address(&v2); }), false)); }
        acts.push(("Nie".into(), None, false)); self.notice().ask("Ta strona ma formularz adresu. Wypełnić zapisanym adresem?", acts, "home");
    }
    fn pick_address(&self, v: &WebView) {
        let names: Vec<String> = addresses().iter().enumerate().map(|(i, a)| address_name(&a.d(), &format!("Adres {}", i + 1))).collect(); if let Some(i) = get_item(&self.w, "Wypełnij adres", "Adres:", &names) { fill_address(v, &addresses().at(i as i64).d(), |_| {}); }
    }

    pub fn toggle_fullscreen(&self) { let w = self.w; if w.isFullScreen() { if self.s.was_max.get() { w.showMaximized() } else { w.showNormal() } } else { self.s.was_max.set(w.isMaximized()); w.showFullScreen(); } }

    // --- obraz w obrazie (własne okienko – silnik Qt nie ma wbudowanego PiP) ---
    pub fn pip(&self) {
        let Some(v) = self.web() else { return }; let (me, src) = (self, v.clone());
        find_video(&v, bind!(me, |r| {
            let Some(info) = r.dict().filter(|d| !d.is_empty()) else { return me.notice().info("Na tej stronie nie ma filmu do obrazu w obrazie.", 6000, "app") };
            let old = me.s.pip.borrow().up(); if let Some(p) = old { p.finish(false); } let p = PipWindow::new(me.tb(), &src, &info); *me.s.pip.borrow_mut() = p.weak(); p.w.show();
        }));
    }
    /// Film wraca do karty: od momentu, w którym skończył się w okienku, i gra dalej.
    pub fn pip_closed(&self, v: &WebView, t: f64, show_tab: bool) { if !v.exists() { return; } resume_video(v, t); if show_tab && let Some(t) = owner_tab(v).filter(|t| self.has(t)) { self.activate(&t); self.w.raise_(); self.w.activateWindow(); } }

    // --- zrzut strony: widoczna część / cała strona / fragment; schowek + PNG w Obrazy\Luna ---
    fn pick_region(&self, v: &WebView, f: impl Fn(&Browser, QPixmap) + 'static) {
        let o = v.w.mapToGlobal(&QPoint::new_i_i(0, 0)); let p = RegionPicker::new(&v.w.grab(), &QRect::new_Point_Size(&o, &v.w.size())); let me = self; p.picked.connect(self.w, bind!(me, |pm| f(&me, pm)));
        p.w.show(); p.w.activateWindow(); p.w.setFocus(); let old = self.s.region.replace(Some(p)); drop(old);
    }
    pub fn screenshot(&self, mode: &str) {
        let Some(v) = self.web() else { return };
        match mode {
            "visible" => self.shot_done(&v.w.grab()), "region" => self.pick_region(&v, |b, p| b.shot_done(&p)),
            _ => { let (me, v2) = (self, v.clone()); safe_js_cb(&v.w, SHOT_SIZE_JS, bind!(me, |r| if v2.exists() { me.full_shot(&v2, &json(&r)) })); }
        }
    }
    fn full_shot(&self, v: &WebView, r: &V) {
        if r.l().len() != 3 || r.at(0).i() <= r.at(1).i() + 2 { return self.shot_done(&v.w.grab()); }
        // pasek z komunikatem zmniejsza stronę, więc wysokość kadru mierzymy dopiero, gdy już stoi
        self.notice().info("Robię zrzut całej strony…", 20000, "copy"); let v = v.clone();
        self.later(200, move |b| { if !v.exists() { return; } let (me, v2) = (b.clone(), v.clone()); safe_js_cb(&v.w, SHOT_SIZE_JS, bind!(me, |r| if v2.exists() { me.shot_start(&v2, &json(&r)) })); });
    }
    fn shot_start(&self, v: &WebView, r: &V) {
        let (total, inner) = (r.at(0).i(), r.at(1).i()); if r.l().len() != 3 || inner <= 0 { return self.shot_done(&v.w.grab()); }
        let k = v.w.height() as f64 / inner.max(1) as f64; let total = total.min((20000.0 / k) as i64); let d = v.w.grab().devicePixelRatio();   // k: piksele widoku na piksel CSS (powiększenie strony)
        let img = QImage::new_i_i_Format((v.w.width() as f64 * d) as i64, (total as f64 * k * d) as i64, QImageE::Format::Format_ARGB32_Premultiplied); img.fill_Color(&col("#111111"));
        luna_page::map_hide(v, true); self.shot_step(Rc::new(Shot { v: v.clone(), img, y: Cell::new(0), k, dpr: d, total, inner, y0: r.at(2).text() }));
    }
    fn shot_step(&self, s: Rc<Shot>) {
        if !s.v.exists() { return; } let (me, s2) = (self, s.clone()); safe_js_cb(&s.v.w, &format!("window.scrollTo({{top:{}, behavior:'instant'}}); window.scrollY", s.y.get()), bind!(me, |sy| { let (s, y) = (s2.clone(), sy.f()); me.later(260, move |b| b.shot_grab(&s, y)); }));
    }
    fn shot_grab(&self, s: &Rc<Shot>, sy: f64) {
        let v = &s.v; if !v.exists() { return; } let i = page_image(v); { let p = Pt::on(&s.img); p.drawImage_i_i_Image(0, (sy * s.k * s.dpr).round() as i64, &i); } let js = |x: &str| safe_js(&v.w, x);
        if s.y.get() == 0 { js(&txt::SHOT_FIXED_JS.replace("%ON%", "true")); }
        if sy + s.inner as f64 >= s.total as f64 || s.y.get() > s.total {
            js(&txt::SHOT_FIXED_JS.replace("%ON%", "false")); luna_page::map_hide(v, false); js(&format!("window.scrollTo({{top:{}, behavior:'instant'}})", s.y0)); let out = QPixmap::fromImage(&s.img); out.setDevicePixelRatio(s.dpr); return self.shot_done(&out);
        }
        s.y.set(s.y.get() + s.inner); self.shot_step(s.clone());
    }
    fn shot_done(&self, pm: &QPixmap) {
        if pm.isNull() { return; } QGuiApplication::clipboard().setPixmap(pm); let d = pictures_dir(); let dir = if d.is_empty() { paths().home.clone() } else { PathBuf::from(d) }.join("Luna");
        let name = format!("Luna {}.png", local_stamp(std::time::SystemTime::now()).replace(':', ".")); if std::fs::create_dir_all(&dir).is_err() { return self.notice().info("Zrzut jest w schowku (nie udało się zapisać pliku).", 6000, "copy"); }
        let p = dir.join(&name).to_string_lossy().into_owned(); pm.save_s_s(&p, "PNG"); let p2 = p.clone();
        self.notice().ask(&format!("Zrzut zapisany i skopiowany: {name}"), vec![("Otwórz".into(), Some(Rc::new(move || open_file(&p))), true), ("Pokaż w folderze".into(), Some(Rc::new(move || show_in_folder(&p2))), false), ("OK".into(), None, false)], "copy");
    }

    // --- szukanie obrazem: zaznaczony fragment strony albo obraz ze strony → Google Lens albo pytanie do AI ---
    pub fn image_search(&self) { match self.web() { Some(v) => self.pick_region(&v, |b, p| b.image_picked(p)), None => self.notice().info("Otwórz stronę, aby zaznaczyć na niej fragment do wyszukania.", 4000, "search") } }
    fn image_picked(&self, pm: QPixmap) {
        if pm.isNull() { return; } let pm = Rc::new(pm); let m = QMenu::new_Widget(self.w); let (a, b, c) = (pm.clone(), pm.clone(), pm); self.act(&m, "search", "Szukaj w Google Lens", "", true, move |x| x.lens_search(&a));
        if self.feature("assistant") { self.act(&m, "assistant", "Zapytaj AI o ten fragment", "", true, move |x| x.ai_image(&b)); } self.act(&m, "copy", "Kopiuj obraz", "", true, move |_| QGuiApplication::clipboard().setPixmap(&c)); m.exec_Point(&QCursor::pos()); m.deleteLater();
    }
    /// Wysyła obraz do Google Lens (jak „Szukaj obrazem” w Chrome) i otwiera wyniki w nowej karcie.
    pub fn lens_search(&self, pm: &QPixmap) {
        let pm = if pm.width().max(pm.height()) > 1600 { pm.scaled_i_i_AspectRatioMode_TransformationMode(1600, 1600, Qt::AspectRatioMode::KeepAspectRatio, Qt::TransformationMode::SmoothTransformation) } else { pm.copy() };
        let ns = now(); let bnd = format!("----LunaLens{:016x}", (ns * 1e6) as u64); let mut body = format!("--{bnd}\r\nContent-Disposition: form-data; name=\"encoded_image\"; filename=\"luna.png\"\r\nContent-Type: image/png\r\n\r\n").into_bytes(); body.extend(pm.png()); body.extend(format!("\r\n--{bnd}--\r\n").bytes());
        let req = Rc::new(QWebEngineHttpRequest::new_Url_Method(&QUrl::new_s(&format!("https://lens.google.com/v3/upload?hl={}&st={}", language(), (ns * 1000.0) as i64)), 1)); req.setHeader(b"Content-Type", format!("multipart/form-data; boundary={bnd}").as_bytes()); req.setPostData(&body);
        let t = self.new_tab_here(); t.load_request(&req); let Some(v) = t.main() else { return }; let (consent, over) = (Cell::new(false), Cell::new(false));
        // Google najpierw pyta o zgodę na ciasteczka (nowy profil) – potem wraca do Lens już bez obrazu, więc po zgodzie wysyłamy obraz jeszcze raz
        v.w.on_urlChanged(bind!(v, |u| if !over.get() {
            let h = u.host(); if h.starts_with("consent.google.") { consent.set(true); } else if consent.get() && h == "lens.google.com" && u.path().starts_with("/v3/upload") { over.set(true); v.w.load_WebEngineHttpRequest(&req); } else if !h.is_empty() && !h.ends_with("google.com") { over.set(true); }
        }));
    }
    pub fn lens_url(&self, url: &str) { self.open_url_new_tab(&format!("https://lens.google.com/uploadbyurl?hl={}&url={}", language(), quote(url, "")), ""); }
    pub fn ai_image(&self, pm: &QPixmap) { if self.feature("assistant") { self.ai_send("", "", false, Some(pm)); } else { self.notice().info("Asystent AI jest wyłączony (Ustawienia → Asystent AI).", 4000, "assistant"); } }
    /// Kopiuje obraz spod kursora (menu strony) i przekazuje go dalej, gdy trafi do schowka.
    pub fn clip_image_then(&self, v: &WebView, f: fn(&Browser, &QPixmap)) { v.page.w.triggerAction(A::CopyImageToClipboard); self.later(150, move |b| b.clip_check(0, f)); }
    fn clip_check(&self, tries: i64, f: fn(&Browser, &QPixmap)) {
        let pm = QGuiApplication::clipboard().pixmap(); if !pm.isNull() { f(self, &pm) } else if tries < 10 { self.later(150, move |b| b.clip_check(tries + 1, f)); } else { self.notice().info("Nie udało się skopiować tego obrazu.", 4000, "copy"); }
    }

    // --- pobieranie na pasku: pierścień postępu, lista z „Otwórz” / „Pokaż w folderze” ---
    pub fn show_downloads(&self) { DownloadsDialog::new(&self.br()).exec(); }
    pub fn dl_changed(&self) { if !self.ui.dl_t.isActive() { self.ui.dl_t.start_i(250); } }   // bajty przychodzą bardzo często – odświeżamy ikonę najwyżej 4× na sekundę
    pub fn update_dl_btn(&self) {
        let (b, items) = (self.ui.dl, downloads().map(|d| d.items()).unwrap_or_default()); if items.is_empty() { b.hide(); return taskbar_progress(&self.w, None); }
        let act: Vec<_> = items.iter().filter(|r| r.state() == Ds::DownloadInProgress).collect();
        if act.is_empty() { b.setIcon(&download_icon(None, true)); b.setToolTip("Pobrane pliki"); taskbar_progress(&self.w, None); } else {
            let known = || act.iter().filter(|r| r.totalBytes() > 0); let (tot, got): (i64, i64) = (known().map(|r| r.totalBytes()).sum(), known().map(|r| r.receivedBytes()).sum()); let f = if tot != 0 { got as f64 / tot as f64 } else { 0.05 };
            b.setIcon(&download_icon(Some(f), false)); b.setToolTip(&format!("Pobieranie: {} · {}%", act.len(), (f * 100.0).round_ties_even() as i64)); taskbar_progress(&self.w, Some(if tot != 0 { f } else { -1.0 }));   // postęp na ikonie Luny na pasku zadań Windows
        }
        b.show();
    }
    pub fn downloads_menu(&self, m: &QMenu) {
        drop_submenus(m); m.clear(); let Some(dm) = downloads() else { return };
        for r in dm.items().into_iter().take(8) {
            let (st, tot, got) = (r.state(), r.totalBytes(), r.receivedBytes());
            let info = match st { Ds::DownloadInProgress => if tot > 0 { format!("{}%  ·  {}", got * 100 / tot, download_text(got, tot, dm.speed(&r))) } else { download_text(got, tot, dm.speed(&r)) }, Ds::DownloadCompleted => "gotowe".into(), Ds::DownloadCancelled => "anulowane".into(), Ds::DownloadInterrupted => "przerwane".into(), _ => String::new() };
            let sm = m.addMenu_Icon_s(&glyph("download"), &format!("{}   ·   {info}", cut(&r.downloadFileName(), 40))); let p = dm.path(&r); let p2 = p.clone(); self.act(&sm, "external", "Otwórz", "", st == Ds::DownloadCompleted, move |_| open_file(&p));
            self.act(&sm, "folder", "Pokaż w folderze", "", true, move |_| show_in_folder(&p2)); if st == Ds::DownloadInProgress { self.act(&sm, "close", "Anuluj", "", true, move |_| r.cancel()); }
        }
        m.addSeparator(); self.act(m, "download", "Wszystkie pobrane…", "Ctrl+Shift+Y", true, |b| b.show_downloads());
    }
    pub fn on_download(&self, name: &str) { if self.w.isActiveWindow() { self.notice().ask(&format!("Pobieranie: {name}"), vec![("Pokaż pobrane".into(), self.act_fn(|b| b.show_downloads()), true), ("OK".into(), None, false)], "download"); } }
    /// Pobieranie skończone, okno na wierzchu: komunikat z „Otwórz” (gdy Luna w tle – dymek systemu).
    pub fn on_download_done(&self, r: &QWebEngineDownloadRequest) {
        if !self.w.isActiveWindow() || !living(r.0) { return; } let Some(p) = downloads().map(|d| d.path(r)) else { return }; let p2 = p.clone();
        self.notice().ask(&format!("Pobrano: {}", r.downloadFileName()), vec![("Otwórz".into(), Some(Rc::new(move || open_file(&p))), true), ("Pokaż w folderze".into(), Some(Rc::new(move || show_in_folder(&p2))), false)], "download");
    }
    pub fn clear_data(&self) { ClearDataDialog::new(&self.br()).exec(); }
    pub fn show_history(&self) { HistoryDialog::new(&self.br()).exec(); }

    // --- rozszerzenia ---
    pub fn extensions_menu(&self, m: &QMenu) {
        drop_submenus(m); m.clear(); let p = get_profile(""); let l = extensions(&p); let on = l.is_some(); let l = l.unwrap_or_default();
        for (id, name, enabled, builtin) in &l {
            if *builtin { m.addAction_Icon_s(&glyph("puzzle"), &format!("{name} (wbudowane)")).setEnabled(false); continue; }
            let sm = m.addMenu_Icon_s(&glyph("puzzle"), name); let a = sm.addAction("Włączone"); a.setCheckable(true); a.setChecked(*enabled); let i = id.clone(); a.on_toggled(move |on| extension_enable(&get_profile(""), &i, on)); let i = id.clone(); sm.addAction("Usuń").on_triggered(move |_| extension_remove(&get_profile(""), &i));
        }
        if l.is_empty() { m.addAction("Brak rozszerzeń").setEnabled(false); } m.addSeparator();
        self.act(m, "plus", "Zainstaluj z pliku (.zip / .crx)…", "", on, |b| b.install_extension(false)); self.act(m, "folder", "Wczytaj rozpakowane (folder)…", "", on, |b| b.install_extension(true)); m.addAction("Sklep Chrome nie działa w silniku Qt – rozszerzenia instaluje się z pliku").setEnabled(false);
    }
    fn install_extension(&self, folder: bool) {
        let p = if folder { QFileDialog::getExistingDirectory_Widget_s(self.w, "Folder rozszerzenia (z plikiem manifest.json)") } else { file_name(&self.w, "Rozszerzenie", "", "Rozszerzenia (*.zip *.crx)", false) };
        if !p.is_empty() { extension_add(&get_profile(""), &p, folder); self.notice().info("Rozszerzenie dodane – działa na nowo wczytanych stronach.", 6000, "key"); }
    }

    // --- druk i zapis ---
    pub fn print_page(&self) {
        let Some(v) = self.web() else { return }; let pr = QPrinter::new_PrinterMode(QPrinterE::PrinterMode::HighResolution); let d = QPrintDialog::new_Printer_Widget(pr, self.w); let ok = d.exec() == QDialogE::DialogCode::Accepted; d.deleteLater(); if !ok || !v.exists() { return; }
        let me = self; let once = Cell::new(false); v.w.on_printFinished(bind!(me, |ok| if !once.replace(true) { me.notice().info(if ok { "Wydrukowano." } else { "Nie udało się wydrukować." }, 6000, "key"); })); v.w.print(pr);   // drukarka musi przetrwać cały wydruk
    }
    fn save_name(&self, v: &WebView, ext: &str) -> String {
        let t = [v.w.title(), host_of(&v.url())].into_iter().find(|x| !x.is_empty()).unwrap_or_else(|| "strona".into()); let mut n = String::new(); let mut bad = false;
        for c in t.chars() { if "\\/:*?\"<>|".contains(c) { if !bad { n.push(' '); } bad = true; } else { n.push(c); bad = false; } }
        let dir = downloads().map(|d| d.folder()).unwrap_or_else(|| paths().home.to_string_lossy().into_owned()); Path::new(&dir).join(format!("{}.{ext}", cut(strip(&n), 80))).to_string_lossy().into_owned()
    }
    pub fn save_page(&self) {
        let Some(v) = self.web() else { return }; let p = file_name(&self.w, "Zapisz stronę", &self.save_name(&v, "mhtml"), "Cała strona w jednym pliku (*.mhtml);;Tylko HTML (*.html)", true); use QWebEngineDownloadRequestE::SavePageFormat as F;
        if !p.is_empty() { v.page.w.save_s_SavePageFormat(&p, if p.to_lowercase().ends_with(".mhtml") { F::MimeHtmlSaveFormat } else { F::SingleHtmlSaveFormat }); }
    }
    pub fn save_pdf(&self) {
        let Some(v) = self.web() else { return }; let p = file_name(&self.w, "Zapisz jako PDF", &self.save_name(&v, "pdf"), "PDF (*.pdf)", true); if p.is_empty() { return; } let me = self; let once = Cell::new(false);
        v.page.w.on_pdfPrintingFinished(bind!(me, |p, ok| if !once.replace(true) { let n = Path::new(&p).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(); me.notice().info(&if ok { format!("Zapisano PDF: {n}") } else { "Nie udało się zapisać PDF.".into() }, 6000, "key"); })); v.page.w.printToPdf(&p);
    }
    pub fn devtools(&self) {
        let Some(v) = self.web() else { return }; let d = QWebEngineView::new(); d.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true); d.setWindowTitle(&format!("Narzędzia deweloperskie – {}", v.w.title())); d.setWindowIcon(&app_icon()); d.resize_i_i(1000, 700);
        v.page.w.setDevToolsPage(d.page()); crate::start::keep_view(d); d.show();
    }
    pub fn view_source(&self) { if let (Some(v), Some(t)) = (self.web(), self.cur()) { let c = t.container.borrow().clone(); self.open_url_new_tab(&format!("view-source:{}", v.url()), &c); } }
    pub fn about(&self) { let me = self; let d = about_dialog(self.w, bind!(me, |u| me.open_url_new_tab(u, ""))); d.exec(); d.w.deleteLater(); }
}
const SHOT_SIZE_JS: &str = "JSON.stringify([document.documentElement.scrollHeight, window.innerHeight, window.scrollY])";
/// Kadr samej strony (bez zaokrąglonych rogów okna) w pikselach ekranu: przy powiększeniu 125–200% obraz z gęstością zostałby przy sklejaniu pomniejszony.
fn page_image(v: &WebView) -> QImage {
    let f = v.w.focusProxy(); let same = !f.is_null() && f.width() == v.w.width() && f.height() == v.w.height();
    let i = if same { f.grab() } else { v.w.grab() }.toImage(); i.setDevicePixelRatio(1.0); i
}
/// Zrzut całej strony w toku.
struct Shot { v: WebView, img: QImage, y: Cell<i64>, k: f64, dpr: f64, total: i64, inner: i64, y0: String }
/// `a.get("label") or a.get("street") or …`
pub fn address_name(a: &Dict, none: &str) -> String { ["label", "street"].iter().map(|k| a.get(k).s()).find(|x| !x.is_empty()).unwrap_or_else(|| none.into()) }
