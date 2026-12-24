//! Menu Luny (burger) i jego podmenu, nowe okno.
use crate::prelude::*;
use {QWebEngineDownloadRequestE::DownloadState as Ds, QWebEnginePageE::WebAction as A};

type Act = fn(&Browser);
impl Browser {
    /// `act(menu, ikona, tekst, …)`: pozycja menu z ikoną i skrótem pokazywanym obok (sam skrót działa osobno).
    pub fn act(&self, m: &QMenu, kind: &str, text: &str, sc: &str, enabled: bool, f: impl Fn(&Browser) + 'static) -> QAction {
        let a = m.addAction_Icon_s(&glyph(kind), text); if !sc.is_empty() { a.setShortcut(&QKeySequence::new_s(sc)); a.setShortcutContext(Qt::ShortcutContext::WidgetShortcut); }
        let me = self; a.on_triggered(bind!(me, |_c| f(&me))); a.setEnabled(enabled); a
    }
    /// Pozycja menu, której ikona jest gotowa.
    pub fn act_icon(&self, m: &QMenu, icon: &QIcon, text: &str, f: impl Fn(&Browser) + 'static) -> QAction { let me = self; let a = m.addAction_Icon_s(icon, text); a.on_triggered(bind!(me, |_c| f(&me))); a }
    /// Pozycja bez ikony.
    pub fn act_plain(&self, m: &QMenu, text: &str, f: impl Fn(&Browser) + 'static) -> QAction { let me = self; let a = m.addAction(text); a.on_triggered(bind!(me, |_c| f(&me))); a }
    fn tile(&self, r: &MenuTiles, kind: &str, text: &str, f: Act, o: Tile) -> QToolButton { let me = self; r.tile(kind, text, bind!(me, | | f(&me)), o) }
    /// Podmenu wypełniane przy każdym otwarciu.
    fn lazy(&self, m: &QMenu, f: fn(&Browser, &QMenu)) { let (me, m2) = (self, *m); m.on_aboutToShow(bind!(me, | | f(&me, &m2))); }

    /// Menu Luny pod przyciskiem, wyrównane do jego prawej krawędzi. Gdy pod przyciskiem brakuje miejsca, kafelki robią się niższe;
    /// dopiero gdy i to nie wystarcza, menu zaczyna się wyżej (ale nie nad paskiem kart).
    pub fn show_burger(&self) {
        let (m, b) = (self.ui.burger_m, self.ui.burger); if m.isVisible() || self.s.burger_shut.get().is_some_and(|t| t.elapsed() < Duration::from_millis(300)) { m.close(); return; }   // klik przy otwartym menu tylko je zamyka
        let s = b.screen(); let scr = if s.is_null() { QGuiApplication::primaryScreen() } else { s }.availableGeometry(); let tl = b.mapToGlobal(&QPoint::new_i_i(0, 0)); let below = tl.y() + b.height() + 4;
        MenuTiles::set_compact(false); self.burger_menu(); m.ensurePolished(); let mut size = m.sizeHint();
        if size.height() > scr.bottom() - below - 6 { MenuTiles::set_compact(true); self.burger_menu(); MenuTiles::set_compact(false); m.ensurePolished(); size = m.sizeHint(); }   // ciaśniej: budowa od nowa
        let x = (scr.left() + 6).max((tl.x() + b.width() - size.width()).min(scr.right() - size.width() - 6)); let y = if below + size.height() <= scr.bottom() - 6 { below } else { scr.top().max(scr.bottom() - 6 - size.height()) };
        b.setDown(true); m.popup(&QPoint::new_i_i(x, y));
    }
    /// Rzędy kafelków (podmenu otwierają się z kafelka) i krótka lista – mieści się w jednej kolumnie.
    pub fn burger_menu(&self) {
        let m = &self.ui.burger_m; drop_submenus(m); m.clear(); let web = self.web(); let w = web.is_some(); let (me, m2) = (self, *m); let f = |n: &str| self.feature(n);
        menu_row_action(m, &menu_search(bind!(me, | | { m2.close(); me.later(0, |b| b.palette()); })));
        let sub = || QMenu::new_Widget(*m); let tip = |t: &'static str| Tile { tip: t, ..Tile::default() }; let on_web = |t: &'static str| Tile { tip: t, enabled: w, ..Tile::default() };
        let r = MenuTiles::new(m); self.tile(&r, "plus", "Nowa karta", |b| { b.new_tab_here(); }, tip("Nowa karta (Ctrl+T)")); self.tile(&r, "window", "Nowe okno", |b| { b.new_window(false); }, tip("Nowe okno (Ctrl+N)")); self.tile(&r, "private", "Prywatne", |b| { b.new_window(true); }, tip("Nowe okno prywatne (Ctrl+Shift+N)"));
        let dl = self.tile(&r, "download", "Pobrane", |b| b.show_downloads(), tip("Pobrane pliki (Ctrl+Shift+Y)")); self.tile(&r, "gear", "Ustawienia", |b| b.open_settings(""), tip("Ustawienia (Ctrl+,)")); self.tile(&r, "exit", "Zakończ", |b| b.quit_all(), tip("Zakończ Lunę")); menu_row_action(m, &r.w); self.menu_downloads(m, dl);
        let pins = self.pins();
        for (k, name) in tool_items().into_iter().filter(|(k, _)| !pins.contains(k) && !["gear", "split", "key", "reader", "star"].contains(&&k[..])) {   // ikony schowane z paska (podział, hasła i czytanie mają stałe miejsca niżej)
            match &k[..] {
                "shield" => { let s = m.addMenu_Icon_s(&glyph("shield"), &name); self.lazy(&s, |b, m| b.shield_menu(m)); }
                "ai" if f("assistant") => { self.act(m, "assistant", "Asystent AI", "Ctrl+J", true, |b| b.toggle_assistant()); }
                "apps" if f("webapps") => { self.act(m, "chat", "Komunikatory (panel aplikacji)", "Ctrl+Shift+K", true, |b| b.toggle_webapps()); }
                "home" => { self.act(m, "home", "Ekran główny", "", true, |b| b.go_home()); }
                "widgets" => { self.act(m, "grid", "Widgety (panele boczne)", "", true, |b| b.toggle_widgets()); }
                _ => {}
            }
        }
        // 1. karty i okna
        menu_section(m, "Karty i okna"); let r = MenuTiles::new(m); self.tile(&r, "search", "Szukaj kart", |b| b.search_tabs(), tip("Szukaj w kartach (Ctrl+Shift+Space)")); let on = self.cur().is_some_and(|t| !t.sides().is_empty());
        self.tile(&r, "split", if on { "Połącz" } else { "Podziel" }, |b| b.split_current(), Tile { tip: if on { "Zakończ podział ekranu (Ctrl+\\)" } else { "Podziel ekran (Ctrl+\\)" }, enabled: on || w, checked: Some(on), ..Tile::default() });
        if f("workspaces") { let s = sub(); self.ws_menu(&s); self.tile(&r, "layers", "Przestrzeń", |_| {}, Tile { tip: &format!("Przestrzeń robocza: {}", self.ws()), menu: Some(s), ..Tile::default() }); }   // przeniesione z ikony przy logo
        let e = current_engine(); let s = sub(); self.engine_items(&s, &e); self.tile(&r, "search", "Wyszukiwarka", |_| {}, Tile { tip: &format!("Wyszukiwarka: {e}"), menu: Some(s), icon: Some(mini_icon(&e, &txt::ENGINES().get(&e).s())), ..Tile::default() });
        let p = &paths().profile[..]; let s = sub(); self.lazy(&s, |b, m| b.profiles_menu(m)); self.profiles_menu(&s); self.tile(&r, "window", "Profile", |_| {}, Tile { tip: &format!("Profile (teraz: {})", if p.is_empty() { "Główny" } else { p }), menu: Some(s), icon: Some(profile_icon(p)), ..Tile::default() });
        let s = sub(); self.lazy(&s, |b, m| b.layouts_menu(m)); self.layouts_menu(&s); self.tile(&r, "layouts", "Układy", |_| {}, Tile { tip: "Układy podziału", menu: Some(s), ..Tile::default() }); menu_row_action(m, &r.w);
        let s = m.addMenu_Icon_s(&glyph("timer"), &(String::from("Tryb skupienia") + &if self.focusing() { format!("  ·  zostało {}", self.focus_left()) } else { String::new() })); self.focus_menu(&s);
        if f("later_tabs") { let s = m.addMenu_Icon_s(&glyph("moon"), &format!("Karty na później ({})", self.later_items().len())); self.lazy(&s, |b, m| b.later_menu(m)); self.later_menu(&s); }
        self.other_devices(m);
        // 2. twoje rzeczy
        menu_section(m, "Twoje rzeczy"); let (hm, bm) = (sub(), sub()); self.history_menu(&hm); self.bookmarks_menu(&bm, w); let rl = sub(); self.lazy(&rl, |b, m| b.read_later_menu(m)); let pw = sub(); self.lazy(&pw, |b, m| b.key_menu(m));
        let r = MenuTiles::new(m); let menu = |t: &'static str, s: QMenu| Tile { tip: t, menu: Some(s), ..Tile::default() };
        self.tile(&r, "history", "Historia", |_| {}, menu("Historia, ostatnio zamknięte karty (Ctrl+H, Ctrl+Shift+T)", hm)); self.tile(&r, "bookmark", "Zakładki", |_| {}, menu("Zakładki i listy (Ctrl+Shift+B)", bm)); self.tile(&r, "book", "Do czytania", |_| {}, menu("Do przeczytania (Ctrl+Shift+O)", rl));
        self.tile(&r, "edit", "Zakreślenia", |b| b.show_highlights(), tip("Zakreślenia i notatki")); self.tile(&r, "key", "Hasła", |_| {}, menu("Hasła i autouzupełnianie", pw)); self.tile(&r, "star", "Na ekran", |b| b.pin_current(), on_web("Dodaj stronę do ekranu głównego (Ctrl+D)")); menu_row_action(m, &r.w);
        let (shelf, watch, text, year, lock) = (f("shelf") && !self.private, f("watch") && !self.private, f("text_rescue") && !self.private, f("year") && !self.private, luna_lock().on());
        let r = MenuTiles::new(m);   // miejsca i okna Luny
        if self.board_on() { self.tile(&r, "board", "Tablica", |b| b.show_board(), tip("Tablica – obrazy, cytaty i notatki na jeden temat")); }
        if f("mixer") { self.tile(&r, "sliders", "Mikser", |b| b.show_mixer(), tip("Głośność każdej karty osobno")); } if f("calm") { self.tile(&r, "moon", "Spokojnie", |b| b.show_calm(), tip("Spokojny ekran – pokaż teraz")); }
        if f("trail") && !self.private { self.tile(&r, "trail", "Szlak", |b| b.show_trail(), tip("Szlak – droga między stronami")); }
        if self.board_on() || f("mixer") || f("calm") || f("trail") && !self.private { menu_row_action(m, &r.w); } else { r.w.deleteLater(); }
        if shelf || watch || text || year || lock {
            let r = MenuTiles::new(m); let news = watcher().news(); if shelf { self.tile(&r, "shelf", "Półka", |b| b.toggle_shelf(), Tile { checked: self.shelf().map(|s| s.open.get()), ..tip("Półka na linki, teksty, obrazy i pliki (Ctrl+Shift+H)") }); }
            if watch { let t = if news > 0 { format!("Śledzone ({news})") } else { "Śledzone".into() }; self.tile(&r, "eye", &t, |b| b.show_watched(), tip("Obserwowane fragmenty stron – ceny, terminy, wyniki")); } if text { self.tile(&r, "text", "Teksty", |b| b.show_drafts(), tip("Teksty z formularzy, które Luna zachowała")); }
            if year { self.tile(&r, "year", "Twój rok", |b| b.show_year(), tip("Rok w Lunie – podsumowanie roku i miesięcy")); } if lock { self.tile(&r, "lock", "Zablokuj", |b| { b.lock_now(); }, tip("Zablokuj Lunę")); } menu_row_action(m, &r.w);
        }
        self.act(m, "signal", "Połączone urządzenia…", "", true, |b| b.open_settings("devices"));
        // 3. ta strona
        menu_section(m, "Ta strona"); let z = MenuRow::new("zoom", "Powiększ"); let chip = |k: &'static str, t: &'static str, f: Act| Chip { kind: k, tip: t, f: self.act_fn(f), ..Chip::default() }; z.button(chip("min", "Pomniejsz (Ctrl+-)", |b| b.zoom(-1)));
        let pct = format!("{}%", (web.as_ref().map_or(1.0, |v| v.w.zoomFactor()) * 100.0).round_ties_even() as i64); let l = z.button(Chip { text: &pct, ..chip("", "Przywróć 100% (Ctrl+0)", |b| b.zoom(0)) }); l.setMinimumWidth(52); *self.s.zoom_lbl.borrow_mut() = Some(l); z.button(chip("plus", "Powiększ (Ctrl++)", |b| b.zoom(1)));
        let sep = QFrame::new(); sep.setObjectName(b"vsep"); sep.setFixedSize_i_i(1, 22); z.h.addWidget(sep); z.button(chip("fullscreen", "Pełny ekran (F11)", |b| { b.ui.burger_m.close(); b.toggle_fullscreen(); })); menu_row_action(m, &z.w);
        let tr = web.as_ref().is_some_and(|v| self.translating(v)); let r = MenuTiles::new(m);   // narzędzia strony jako kafelki (te same polecenia i skróty)
        self.tile(&r, "book", "Czytanie", |b| b.toggle_reader(), Tile { checked: Some(web.as_ref().is_some_and(|v| self.reader_on(v))), ..on_web("Tryb czytania (F9)") });
        self.tile(&r, "swap", if tr { "Oryginał" } else { "Tłumacz" }, |b| b.translate_page(), Tile { checked: Some(tr), ..on_web(if tr { "Pokaż oryginał strony (Ctrl+Shift+L)" } else { "Przetłumacz stronę na polski (Ctrl+Shift+L)" }) });
        self.tile(&r, "external", "Okienko", |b| b.pip(), on_web("Obraz w obrazie – film w okienku (Ctrl+Shift+P)")); self.tile(&r, "moon", "Ciemny tryb", |b| b.toggle_dark(), Tile { checked: Some(f("dark_pages")), ..tip("Ciemny tryb stron (Ctrl+Shift+D)") });
        self.tile(&r, "lamp", "Nocne światło", |b| { let on = !b.feature("night_light"); b.store.set_feature("night_light", on); }, Tile { checked: Some(f("night_light")), ..tip("Cieplejsze kolory stron po zachodzie słońca") });
        self.tile(&r, "search", "Obrazem", |b| b.image_search(), on_web("Szukaj obrazem – zaznacz fragment (Ctrl+Shift+X)")); self.tile(&r, "print", "Drukuj", |b| b.print_page(), on_web("Drukuj (Ctrl+P)")); menu_row_action(m, &r.w); let url = web.as_ref().map(|v| v.w.url());
        if f("page_notes") { let has = web.as_ref().is_some_and(|v| !self.page_note(&v.url()).is_empty()); self.act(m, "edit", if has { "Edytuj notatkę do tej strony…" } else { "Notatka do tej strony…" }, "", url.as_ref().is_some_and(|u| ["http", "https"].contains(&&u.scheme()[..])), |b| b.edit_page_note()); }
        if let Some(u) = &url && f("dark_pages") {
            let dom = ab::base_domain(&u.host()); let is = |d: &str| txt::DARK().get("except").l().has_str(d); let d = dom.clone(); let a = self.act(m, "sun", &format!("Bez ciemnego trybu na {dom}"), "", true, move |b| b.set_dark_except(&d, !is(&d))); a.setCheckable(true); a.setChecked(is(&dom));
        }
        let s = m.addMenu_Icon_s(&glyph("search"), "Znajdź i edytuj"); s.setEnabled(w); self.act(&s, "search", "Znajdź na stronie…", "Ctrl+F", true, |b| b.find_bar().open()); s.addSeparator();
        if w { for (k, t, a, sc) in [("cut", "Wytnij", A::Cut, "Ctrl+X"), ("copy", "Kopiuj", A::Copy, "Ctrl+C"), ("paste", "Wklej", A::Paste, "Ctrl+V"), ("select", "Zaznacz wszystko", A::SelectAll, "Ctrl+A")] { self.act(&s, k, t, sc, true, move |b| if let Some(v) = b.web() { v.page.w.triggerAction(a); }); } }
        let s = m.addMenu_Icon_s(&glyph("share"), "Zapisz, zrzut ekranu, udostępnij"); s.setEnabled(w); self.act(&s, "save", "Zapisz stronę jako…", "Ctrl+S", true, |b| b.save_page()); self.act(&s, "print", "Zapisz jako PDF…", "", true, |b| b.save_pdf());
        self.act(&s, "copy", "Kopiuj link", "", true, |b| if let Some(v) = b.web() { QGuiApplication::clipboard().setText(&v.url()); }); s.addSeparator();
        self.act(&s, "copy", "Zrzut: widoczna część", "", true, |b| b.screenshot("visible")); self.act(&s, "copy", "Zrzut: cała strona", "", true, |b| b.screenshot("full")); self.act(&s, "copy", "Zrzut: zaznaczony fragment…", "Ctrl+Shift+S", true, |b| b.screenshot("region"));
        // 4. luna
        menu_section(m, "Dostosuj Lunę"); let em = sub(); self.lazy(&em, |b, m| b.extensions_menu(m)); let pm = sub();
        for (k, name) in tool_items() { let a = pm.addAction(&name); a.setCheckable(true); a.setChecked(pins.contains(&k)); a.on_toggled(bind!(me, |on| me.set_pin(&k, on))); }
        let tm = sub(); self.tools_menu(&tm, w); let r = MenuTiles::new(m);
        self.tile(&r, "grid", "Widgety", |b| b.open_market(), tip("Rynek Widgetów (Ctrl+Shift+E)")); self.tile(&r, "puzzle", "Rozszerzenia", |_| {}, menu("Rozszerzenia", em)); self.tile(&r, "eye", "Kompaktowy", |b| b.toggle_compact(), Tile { checked: Some(self.store.settings.get("compact").truthy()), ..tip("Tryb kompaktowy – pasek adresu schowany (Ctrl+Shift+F)") });
        self.tile(&r, "pin", "Ikony paska", |_| {}, menu("Ikony na pasku – co ma być widoczne obok adresu", pm)); self.tile(&r, "tools", "Narzędzia", |_| {}, menu("Więcej narzędzi", tm)); let snd = f("ui_sounds");
        self.tile(&r, if snd { "volume" } else { "mute" }, if snd { "Dźwięki" } else { "Wyciszone" }, |b| b.toggle_sounds(), Tile { checked: Some(snd), ..tip(if snd { "Dźwięki interfejsu – kliknij, aby wyciszyć (głośność: Ustawienia → Wygląd)" } else { "Dźwięki interfejsu – kliknij, aby włączyć (głośność: Ustawienia → Wygląd)" }) });
        menu_row_action(m, &r.w); let hp = m.addMenu_Icon_s(&glyph("help"), "Pomoc i skróty"); self.help_menu(&hp); round_submenus(m);
    }
    /// Trwające pobierania pod pierwszym rzędem kafelków (najwyżej 3); pasek, prędkość i czas zmieniają się, gdy menu jest otwarte.
    fn menu_downloads(&self, m: &QMenu, tile: QToolButton) {
        let Some(dm) = downloads() else { return }; let act: Vec<_> = dm.items().into_iter().filter(|r| r.state() == Ds::DownloadInProgress).collect(); if act.is_empty() { return; }
        let rows: Vec<_> = act.iter().take(3).map(|r| { let (me, m2) = (self, *m); let w = MenuDownload::new(bind!(me, | | { m2.close(); me.later(0, |b| b.show_downloads()); })); menu_row_action(m, &w.w); (*r, w) }).collect();
        let fill = Rc::new(move || {
            let (mut tot, mut got) = (0, 0);
            for (r, w) in &rows {
                if !alive(w.w.0) || !living(r.0) { continue; } let (t, g) = (r.totalBytes(), r.receivedBytes()); let k = (t > 0).then(|| g as f64 / t as f64); if t > 0 { tot += t; got += g; }
                match r.state() { Ds::DownloadInProgress => w.set(&r.downloadFileName(), k, &download_text(g, t, dm.speed(r))), Ds::DownloadCompleted => w.set(&r.downloadFileName(), Some(1.0), "Gotowe"), _ => w.set(&r.downloadFileName(), k, "Przerwane") }
            }
            if alive(tile.0) { tile.setIcon(&download_icon(Some(if tot > 0 { got as f64 / tot as f64 } else { 0.05 }), false)); }
        });
        fill(); let t = QTimer::new_Object(&tile); t.on_timeout(move || fill()); t.start_i(300);
    }
    /// „Karty z innych urządzeń”: z synchronizacji i z połączonych urządzeń.
    fn other_devices(&self, m: &QMenu) {
        let mut o: Vec<(String, List)> = vec![]; if let Some(s) = sync_opt() && s.sync.enabled() { o.extend(s.sync.other_tabs().into_iter().map(|x| (x.0, x.2))); } if let Some(l) = link_opt() && l.on() { o.extend(l.other_tabs().into_iter().map(|x| (x.0, x.2))); } if o.is_empty() { return; }
        let om = m.addMenu_Icon_s(&glyph("window"), "Karty z innych urządzeń");
        for (name, tabs) in o { let s = om.addMenu_s(&format!("{name} ({})", tabs.len())); for d in tabs.iter().take(40) { let u = d.get("url").s(); let t = d.get("title").s_or(&u); self.act_icon(&s, &mini_icon(&t, &u), &cut(&t, 60), move |b| b.open_url_new_tab(&u, "")); } }
    }
    fn history_menu(&self, m: &QMenu) {
        let n = self.s.closed.borrow().len(); self.act(m, "history", "Pełna historia…", "Ctrl+H", true, |b| b.show_history()); self.act(m, "reload", "Przywróć zamkniętą kartę", "Ctrl+Shift+T", n > 0, |b| b.restore_closed(None));
        if n > 0 { let c = m.addMenu_Icon_s(&glyph("tabs"), "Ostatnio zamknięte"); for (i, d) in self.s.closed.borrow().iter().enumerate().rev() { self.act_icon(&c, &tab_icon(d.icon.as_ref(), None, false), &cut(if d.title.is_empty() { &d.url } else { &d.title }, 48), move |b| b.restore_closed(Some(i))); } }
        m.addSeparator(); let rec = self.store.recent(); for r in rec.iter().take(10) { let u = r.get("url").s(); self.act(m, "history", &cut(&r.get("name").s_or(&u), 48), "", true, move |b| b.open_url_new_tab(&u, "")); }
        if rec.is_empty() { m.addAction("Brak historii").setEnabled(false); } m.addSeparator(); self.act(m, "trash", "Usuń dane przeglądania…", "Ctrl+Shift+Del", true, |b| b.clear_data());
    }
    fn bookmarks_menu(&self, m: &QMenu, w: bool) {
        self.act(m, "bookmark", "Menedżer zakładek…", "Ctrl+Shift+B", true, |b| b.show_bookmarks()); self.act(m, "plus", "Dodaj do zakładek", "", w, |b| b.bookmark_current()); self.act(m, "star", "Dodaj tę stronę do ekranu głównego", "Ctrl+D", w, |b| b.pin_current()); m.addSeparator();
        let open = |m: &QMenu, n: String, u: String, max: usize| { self.act_icon(m, &mini_icon(&n, &u), &cut(&n, max), move |b| b.open_url_new_tab(&u, "")); };
        for it in self.store.items().iter().take(20) { open(m, it.get("name").s(), it.get("url").s(), usize::MAX); } let imp = Bookmarks::items();
        if !imp.is_empty() {   // zaimportowane z innej przeglądarki – według folderów
            m.addSeparator(); let mut dirs: Vec<(String, Vec<V>)> = vec![]; for b in imp.iter() { let d = b.get("folder").s_or("Zakładki"); match dirs.iter_mut().find(|x| x.0 == d) { Some(x) => x.1.push(b), None => dirs.push((d, vec![b])) } }
            for (name, l) in dirs.into_iter().take(25) { let s = m.addMenu_Icon_s(&glyph("folder"), &cut(&name, 60)); for b in l.into_iter().take(60) { open(&s, b.get("title").s(), b.get("url").s(), 70); } }
        }
        m.addSeparator(); self.act(m, "download", "Importuj z innej przeglądarki…", "", true, |b| b.show_import()); self.act(m, "save", "Eksportuj / przenieś na inne urządzenie…", "", true, |b| b.show_bookmarks());
    }
    fn tools_menu(&self, m: &QMenu, w: bool) {
        self.act(m, "tools", "Menedżer zadań", "Shift+Esc", true, |b| b.task_manager()); self.act(m, "trash", "Usuń dane przeglądania…", "Ctrl+Shift+Del", true, |b| b.clear_data()); self.act(m, "save", "Kopia zapasowa…", "", true, |b| b.show_backup()); self.act(m, "download", "Importuj z innej przeglądarki…", "", true, |b| b.show_import()); m.addSeparator();
        self.act(m, "tabs", "Karty i grupy", "Ctrl+Shift+A", true, |b| b.toggle_tab_popup()); self.act(m, "layers", "Przestrzenie robocze…", "", true, |b| b.open_settings("tabs")); self.act(m, "shield", "Prywatność…", "", true, |b| b.open_settings("privacy")); m.addSeparator();
        self.act(m, "tools", "Narzędzia deweloperskie", "F12", w, |b| b.devtools()); self.act(m, "app", "Wyświetl źródło strony", "Ctrl+U", w, |b| b.view_source());
    }
    fn help_menu(&self, m: &QMenu) {
        self.act(m, "help", "Przewodnik po Lunie", "", true, |b| b.show_tour()); self.act(m, "download", "Przenieś dane i ustaw Lunę…", "", true, |b| b.show_welcome()); self.act(m, "star", "Co nowego w Lunie", "", true, |b| b.show_whats_new()); self.act(m, "search", "Wszystkie polecenia…", "Ctrl+K", true, |b| b.palette());
        self.act(m, "app", "Skróty klawiszowe", "", true, |b| b.open_settings("keys")); self.act(m, "edit", "Zgłoś problem…", "", true, |b| b.report_problem()); self.act(m, "help", "O Lunie", "", true, |b| b.about()); m.addSeparator();
        for (k, t, u) in [("shield", "Polityka prywatności", txt::PRIVACY_URL), ("book", "Regulamin", txt::TERMS_URL), ("app", "Licencje i źródła danych", txt::LICENSES_URL)] { self.act(m, k, t, "", true, move |b| b.open_url_new_tab(u, "")); }
    }
    pub fn show_import(&self) { ImportDialog::new(&self.br()).exec(); }
    pub fn show_backup(&self) { BackupDialog::new(&self.br()).exec(); }
    pub fn new_window(&self, private: bool) -> Browser { let b = Browser::new(Some(self.store.clone()), private); b.w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true); b.w.show(); b }
}
