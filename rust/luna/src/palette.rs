//! Paleta poleceń (Ctrl+K), „Do przeczytania”, szukanie w kartach.
use crate::prelude::*;

type Act = fn(&Browser);
type Cmd = (&'static str, String, &'static str, Rc<dyn Fn(&Browser)>);
impl Browser {
    pub fn palette(&self) { let old = self.s.palette.borrow().up(); old.unwrap_or_else(|| { let p = CommandPalette::new(Rc::new(self.clone())); *self.s.palette.borrow_mut() = p.weak(); p }).open(); }
    pub fn search_tabs(&self) { let old = self.s.tab_search.borrow().up(); old.unwrap_or_else(|| { let p = TabSearch::new(Rc::new(self.clone())); *self.s.tab_search.borrow_mut() = p.weak(); p }).open(); }
    /// (ikona, nazwa, skrót, funkcja) – polecenia Luny dostępne z palety.
    pub fn palette_commands(&self) -> Vec<Cmd> {
        let mut v: Vec<Cmd> = vec![]; let mut add = |l: &[(&'static str, &str, &'static str, Act)]| for &(i, n, k, f) in l { v.push((i, n.into(), k, Rc::new(f))); };
        add(&[("plus", "Nowa karta", "Ctrl+T", |b| { b.new_tab_here(); }), ("window", "Nowe okno", "Ctrl+N", |b| { b.new_window(false); }), ("private", "Nowe okno prywatne", "Ctrl+Shift+N", |b| { b.new_window(true); }), ("search", "Szukaj w kartach", "Ctrl+Shift+Space", |b| b.search_tabs()),
            ("reload", "Przywróć zamkniętą kartę", "Ctrl+Shift+T", |b| b.restore_closed(None)), ("tabs", "Karty i grupy", "Ctrl+Shift+A", |b| b.toggle_tab_popup()), ("history", "Historia", "Ctrl+H", |b| b.show_history()), ("timer", "Tryb skupienia – 25 minut", "Ctrl+Alt+F", |b| b.start_focus(25 * 60, false, false)),
            ("timer", "Tryb skupienia – 50 minut", "", |b| b.start_focus(50 * 60, false, false)), ("moon", "Odłóż tę kartę na później (wieczorem)", "", |b| if let Some(t) = b.cur() { b.postpone_tab(&t, "evening") }), ("moon", "Karty na później – lista", "", |b| b.later_menu_here()),
            ("edit", "Notatka do tej strony", "", |b| b.edit_page_note()), ("shield", "Raport prywatności tygodnia", "", |b| b.show_privacy_report()), ("bookmark", "Menedżer zakładek – eksport, import, przeniesienie", "Ctrl+Shift+B", |b| b.show_bookmarks()), ("plus", "Dodaj stronę do zakładek", "", |b| b.bookmark_current()),
            ("search", "Szukaj obrazem (Google Lens / AI)", "Ctrl+Shift+X", |b| b.image_search()), ("help", "Przewodnik po Lunie", "", |b| b.show_tour()), ("download", "Przenieś dane i ustaw Lunę (kreator)", "", |b| b.show_welcome()), ("plus", "Nowy profil", "", |b| b.new_profile()),
            ("layouts", "Zapisz układ podziału ekranu", "", |b| b.save_layout(None)), ("star", "Co nowego w Lunie", "", |b| b.show_whats_new()), ("download", "Pobrane pliki", "Ctrl+Shift+Y", |b| b.show_downloads()), ("edit", "Zgłoś problem z Luną", "", |b| b.report_problem()), ("help", "Dziennik błędów (tylko na tym komputerze)", "", |_| open_error_log()),
            ("book", "Do przeczytania – lista", "", |b| b.show_read_later()), ("edit", "Zakreślenia i notatki", "", |b| b.show_highlights()), ("download", "Importuj z innej przeglądarki (Brave, Chrome, Edge)", "", |b| b.show_import()), ("swap", "Język tłumaczenia (ustawienia)", "", |b| b.open_settings("features")),
            ("grid", "Rynek Widgetów", "Ctrl+Shift+E", |b| b.open_market()), ("moon", "Ciemny tryb stron – przełącz", "Ctrl+Shift+D", |b| b.toggle_dark()), ("tools", "Menedżer zadań", "Shift+Esc", |b| b.task_manager()), ("trash", "Usuń dane przeglądania", "Ctrl+Shift+Del", |b| b.clear_data()),
            ("text", "Zachowane teksty z formularzy", "", |b| b.show_drafts()), ("year", "Rok w Lunie – podsumowanie", "", |b| b.show_year()), ("curtain", "Kurtyna – schowaj inne karty i powiadomienia", "Ctrl+Alt+K", |b| b.toggle_curtain()), ("moon", "Twoja noc – Księżyc z wybranego dnia", "", |b| b.show_night()), ("eye", "Obserwowane fragmenty stron", "", |b| b.show_watched()), ("shelf", "Półka", "Ctrl+Shift+H", |b| b.toggle_shelf()), ("board", "Tablica – obrazy, cytaty i notatki", "", |b| b.show_board()), ("sliders", "Mikser – głośność kart", "", |b| b.show_mixer()), ("trail", "Szlak – droga między stronami", "", |b| b.show_trail()), ("moon", "Spokojny ekran – pokaż teraz", "", |b| b.show_calm()), ("lamp", "Nocne światło – przełącz", "", |b| b.store.set_feature("night_light", !b.feature("night_light"))), ("lock", "Zablokuj Lunę", "Ctrl+Alt+B", |b| b.lock_now()), ("save", "Kopia zapasowa", "", |b| b.show_backup()), ("gear", "Ustawienia", "Ctrl+,", |b| b.open_settings("")), ("exit", "Zakończ Lunę", "", |b| b.quit_all())]);
        if self.feature("assistant") { add(&[("assistant", "Asystent AI", "Ctrl+J", |b| b.toggle_assistant()), ("assistant", "AI: podsumuj stronę", "", |b| b.ai_ask("summary", "")), ("assistant", "AI: zapytaj o tę stronę", "", |b| b.ai_ask("ask", "")), ("assistant", "AI: porównaj otwarte karty", "", |b| b.ai_ask("compare", ""))]); }
        if self.feature("webapps") { add(&[("chat", "Panel aplikacji (WhatsApp, Messenger…)", "Ctrl+Shift+K", |b| b.toggle_webapps())]); }
        if self.web().is_some() {
            add(&[("book", "Tryb czytania", "F9", |b| b.toggle_reader()), ("swap", "Przetłumacz stronę na polski / pokaż oryginał", "Ctrl+Shift+L", |b| b.translate_page()), ("book", "Do przeczytania – dodaj tę stronę", "Ctrl+Shift+O", |b| b.read_later_add()), ("split", "Podziel ekran", "Ctrl+\\", |b| b.split_current()),
                ("external", "Obraz w obrazie", "Ctrl+Shift+P", |b| b.pip()), ("search", "Znajdź na stronie", "Ctrl+F", |b| b.find_bar().open()), ("star", "Dodaj stronę do ekranu głównego", "Ctrl+D", |b| b.pin_current()), ("print", "Drukuj", "Ctrl+P", |b| b.print_page()), ("print", "Zapisz jako PDF", "", |b| b.save_pdf()),
                ("save", "Zapisz stronę jako", "Ctrl+S", |b| b.save_page()), ("copy", "Kopiuj link do strony", "", |b| if let Some(v) = b.web() { QGuiApplication::clipboard().setText(&v.url()); }), ("copy", "Zrzut: widoczna część", "", |b| b.screenshot("visible")), ("copy", "Zrzut: cała strona", "", |b| b.screenshot("full")),
                ("copy", "Zrzut: zaznaczony fragment", "Ctrl+Shift+S", |b| b.screenshot("region")), ("zoom", "Powiększ", "Ctrl++", |b| b.zoom(1)), ("zoom", "Pomniejsz", "Ctrl+-", |b| b.zoom(-1)), ("zoom", "Powiększenie 100%", "Ctrl+0", |b| b.zoom(0)), ("play", "Prędkość filmu: 1,5×", "", |b| b.speed(1.5)),
                ("play", "Prędkość filmu: 2×", "", |b| b.speed(2.0)), ("play", "Prędkość filmu: normalna", "", |b| b.speed(1.0)), ("tools", "Narzędzia deweloperskie", "F12", |b| b.devtools()), ("app", "Źródło strony", "Ctrl+U", |b| b.view_source())]);
        }
        add(&[("window", "Pełny ekran", "F11", |b| b.toggle_fullscreen()), ("eye", "Tryb kompaktowy – przełącz", "Ctrl+Shift+F", |b| b.toggle_compact())]);
        for (id, title) in luna_dialogs::settings_pages() { v.push(("gear", format!("Ustawienia: {title}"), "", Rc::new(move |b| b.open_settings(&id)))); } v
    }
    fn speed(&self, r: f64) { if let Some(v) = self.web() { set_speed(&v, r); } }
    pub fn palette_entries(&self) -> Vec<PaletteEntry> {
        let mut v = vec![]; let me = self;
        let mut add = |kind: &'static str, rank: i64, icon: EntryIcon, title: &str, sub: &str, extra: &str, f: Rc<dyn Fn(&Browser)>| v.push(PaletteEntry::new(kind, rank, icon, title, sub, extra, bind!(me, | | f(&me))));
        let open = |u: &str| -> Rc<dyn Fn(&Browser)> { let u = u.to_owned(); Rc::new(move |b| b.open_url_new_tab(&u, "")) };
        let page = |n: &str, u: &str| { let (n, u) = (n.to_owned(), u.to_owned()); EntryIcon::lazy(move || mini_icon(&n, &u)) }; let sign = |k: &'static str| EntryIcon::lazy(move || glyph(k));
        for (ic, name, sc, f) in self.palette_commands() { add("cmd", 0, sign(ic), &name, sc, "polecenie", f); }
        for t in self.tabs().into_iter().filter(|t| !crate::curtain::veiled(t)) {
            let url = t.page_url(); let title = Some(t.title_text()).filter(|s| !s.is_empty()).unwrap_or_else(|| if url.is_empty() { "Ekran główny".into() } else { url.clone() }); let c = t.container.borrow().clone(); let icon = tab_icon(t.icon().as_ref(), self.container_color(&c).as_deref(), t.asleep.get() || !t.pending.borrow().is_empty());
            let sub = if url.is_empty() { "karta".into() } else { format!("karta  ·  {}", host_of(&url)) }; let w = t.weak(); add("tab", 1, icon.into(), &title, &sub, &url, Rc::new(move |b| if let Some(t) = w.up().filter(|t| b.has(t)) { let ws = t.ws.borrow().clone(); if b.feature("workspaces") { b.switch_ws(&ws); } b.activate(&t); }));
        }
        for l in self.layouts() { let h: Vec<String> = l.get("urls").l().strs().iter().map(|u| host_of(u)).collect(); let x = l.clone(); add("cmd", 0, sign("layouts"), &format!("Układ: {}", l.get("name").s()), &h.join("  +  "), "układ podziału ekranu", Rc::new(move |b| b.open_layout(&x))); }
        for it in self.store.items().iter().take(60) { let (n, u) = (it.get("name").s(), it.get("url").s()); add("tile", 2, page(&n, &u), &n, &format!("ekran główny  ·  {}", host_of(&u)), &u, open(&u)); }
        for b in Bookmarks::items().iter().take(500) { let (n, u) = (b.get("title").s(), b.get("url").s()); let d = b.get("folder").s(); add("tile", 2, page(&n, &u), &n, &format!("zakładka  ·  {}", if d.is_empty() { host_of(&u) } else { d }), &u, open(&u)); }
        for it in ReadLater::get().unread().into_iter().take(30) { let u = it.get("url").s(); let x = it.clone(); add("later", 2, sign("book"), &it.get("title").s(), &format!("do przeczytania  ·  {}", host_of(&u)), &u, Rc::new(move |b| b.open_read_later(&x, false))); }
        if curtain_down() { return v; } let mut seen = HashSet::new(); for h in self.store.history().iter().take(300) { let u = h.get("url").s(); if !seen.insert(u.clone()) { continue; } let n = h.get("name").s_or(&u); add("hist", 3, page(&n, &u), &n, &format!("historia  ·  {}", host_of(&u)), &u, open(&u)); }
        v
    }
    pub fn palette_go(&self, text: &str) { self.cur().filter(|t| t.on_home()).unwrap_or_else(|| self.new_tab_here()).go(text); }

    // --- do przeczytania ---
    pub fn read_later_add(&self) {
        let Some(v) = self.web().filter(|v| v.w.url().scheme().starts_with("http")) else { return self.notice().info("Do listy można dodać tylko stronę internetową.", 4000, "book") }; let it = ReadLater::get().add(&v);
        self.notice().ask(&format!("Dodano do „Do przeczytania” (z kopią offline): {}", cut(&it.get("title").s(), 60)), vec![("Pokaż listę".into(), self.act_fn(|b| b.show_read_later()), false), ("OK".into(), None, false)], "book");
    }
    pub fn show_read_later(&self) { ReadLaterDialog::new(self.tb()).exec(); }
    pub fn open_read_later(&self, it: &Dict, offline: bool) {
        let rl = ReadLater::get(); let p = rl.offline_path(it); if offline && p.exists() { self.open_url_new_tab(&QUrl::fromLocalFile(&p.to_string_lossy()).toString(), ""); } else { self.open_url_new_tab(&it.get("url").s(), ""); } rl.set_read(it, true);
    }
    pub fn read_later_menu(&self, m: &QMenu) {
        m.clear(); self.act(m, "plus", "Dodaj tę stronę", "Ctrl+Shift+O", self.web().is_some_and(|v| v.w.url().scheme().starts_with("http")), |b| b.read_later_add()); self.act(m, "book", "Cała lista…", "", true, |b| b.show_read_later()); let l = ReadLater::get().unread(); if l.is_empty() { return; } m.addSeparator();
        for it in l.into_iter().take(12) { let (t, u) = (it.get("title").s(), it.get("url").s()); self.act_icon(m, &mini_icon(&t, &u), &cut(&t, 56), move |b| b.open_read_later(&it, false)); }
    }
}
