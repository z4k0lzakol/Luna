//! Menu Luny (burger) i jego podmenu, nowe okno.
use crate::prelude::*;
use {QWebEngineDownloadRequestE::DownloadState as Ds, QWebEnginePageE::WebAction as A};

type Act = fn(&Browser);
/// Stan przełącznika w menu; `stay` – kliknięcie nie zamyka menu.
struct Stay { on: Cell<bool>, stay: bool }
unsafe extern "C" { fn l_menu_at(_: P, _: i32, _: i32) -> P; fn l_menu_active(_: P) -> P; fn l_menu_select(_: P, _: P); fn l_menu_rect(_: P, _: P, _: *mut i32); fn l_menu_head(_: P, _: P, _: P); fn l_menu_fire(_: P); fn l_menu_again(_: P, _: i32, _: i32); }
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
    /// Menu Luny pod przyciskiem, wyrównane do jego prawej krawędzi. Gdy pod przyciskiem brakuje miejsca, menu zaczyna się wyżej (ale nie nad paskiem kart).
    pub fn show_burger(&self) {
        let (m, b) = (self.ui.burger_m, self.ui.burger); if m.isVisible() || self.s.burger_shut.get().is_some_and(|t| t.elapsed() < Duration::from_millis(300)) { m.close(); return; }   // klik przy otwartym menu tylko je zamyka
        self.s.burger_at.borrow_mut().clear(); self.burger_menu(); let p = self.burger_place(); b.setDown(true); m.popup(&p);
    }
    fn burger_place(&self) -> QPoint {
        let (m, b) = (self.ui.burger_m, self.ui.burger); let s = b.screen(); let scr = if s.is_null() { QGuiApplication::primaryScreen() } else { s }.availableGeometry(); let tl = b.mapToGlobal(&QPoint::new_i_i(0, 0)); let below = tl.y() + b.height() + 4;
        m.ensurePolished(); if self.s.burger_at.borrow().is_empty() { m.setMinimumWidth(0); set_attr(&m, "_szer", m.sizeHint().width()); } else if let Some(w) = get_attr::<i64>(&m, "_szer") { m.setMinimumWidth(*w); }   // grupy tak szerokie jak krótka lista
        let size = m.sizeHint(); let size = QSize::new_i_i(size.width().max(if self.s.burger_at.borrow().is_empty() { 0 } else { get_attr::<i64>(&m, "_szer").map_or(0, |w| *w) }), size.height()); let x = (scr.left() + 6).max((tl.x() + b.width() - size.width()).min(scr.right() - size.width() - 6)); QPoint::new_i_i(x, if below + size.height() <= scr.bottom() - 6 { below } else { scr.top().max(scr.bottom() - 6 - size.height()) })
    }
    /// Przechodzi do grupy w tym samym okienku („<” – z powrotem); `keys` – zaznacza pierwszy wiersz, bo ktoś używa klawiatury.
    pub fn burger_go(&self, to: &'static str, keys: bool) {
        { let mut at = self.s.burger_at.borrow_mut(); if to == "<" { at.pop(); } else if !to.is_empty() { at.push(to); } }
        self.later(0, move |b| {
            let m = b.ui.burger_m; if !m.isVisible() { return; } b.burger_menu(); let p = b.burger_place(); unsafe { l_menu_again(m.0, p.x() as i32, p.y() as i32) };
            if keys && let Some(a) = m.actions().into_iter().find(|a| a.isEnabled() && !a.text().is_empty()) { unsafe { l_menu_select(m.0, a.0) } }
        });
    }
    /// Wiersz otwiera grupę albo jest przełącznikiem: obsługa bez zamykania menu; false – zwykłe polecenie.
    fn burger_click(&self, a: P, keys: bool) -> bool {
        let a = QAction(a); if a.0.is_null() || !a.isEnabled() { return false; }
        if let Some(to) = get_attr::<&'static str>(&a, "_idz") { self.burger_go(*to, keys); return true; }
        let Some(k) = get_attr::<Stay>(&a, "_stan") else { return false }; if !k.stay { return false; } k.on.set(!k.on.get()); unsafe { l_menu_fire(a.0) }; self.ui.burger_m.update(); true
    }
    /// Zdarzenia menu: grupy w tym samym okienku, przełączniki i strzałki przy wierszach.
    pub fn burger_events(&self) {
        let (m, me) = (self.ui.burger_m, self); let at = move |e: &QMouseEvent| { let p = e.pos(); unsafe { l_menu_at(m.0, p.x() as i32, p.y() as i32) } };
        let own = |a: P| !a.is_null() && (get_attr::<&'static str>(&QAction(a), "_idz").is_some() || get_attr::<Stay>(&QAction(a), "_stan").is_some_and(|k| k.stay));
        m.set_mousePressEvent(move |e| if !own(at(&e)) { m.base_mousePressEvent(e); });
        m.set_mouseReleaseEvent(bind!(me, |e| { let a = at(&e); if !(own(a) && (e.button() != Qt::MouseButton::LeftButton || me.burger_click(a, false))) { m.base_mouseReleaseEvent(e); } }));
        m.set_keyPressEvent(bind!(me, |e| {
            const SPACE: i64 = 0x20; const BACK: i64 = 0x01000003; const LEFT: i64 = 0x01000012; const RIGHT: i64 = 0x01000014; use Qt::Key::*; let k = e.key(); let a = unsafe { l_menu_active(m.0) }; let deep = !me.s.burger_at.borrow().is_empty();
            if deep && [Key_Escape, BACK, LEFT].contains(&k) { me.burger_go("<", true); } else if !([Key_Return, Key_Enter, SPACE, RIGHT].contains(&k) && own(a) && me.burger_click(a, true)) { m.base_keyPressEvent(e); }
        }));
        m.set_paintEvent(move |e| {
            m.base_paintEvent(e); let p = Pt::aa(&QWidget(m.0));
            for a in m.actions() {
                let to = get_attr::<&'static str>(&a, "_idz"); let st = get_attr::<Stay>(&a, "_stan"); if to.is_none() && st.is_none() || to.as_ref().is_some_and(|t| **t == "<") { continue; }
                let mut r = [0i32; 4]; unsafe { l_menu_rect(m.0, a.0, r.as_mut_ptr()) }; let (x, y) = ((r[0] + r[2]) as f64, r[1] as f64 + r[3] as f64 / 2.0); if r[3] < 1 { continue; }
                match st {
                    Some(k) => { let on = k.on.get(); p.setOpacity(if a.isEnabled() { 1.0 } else { 0.4 }); p.no_pen(); p.brush(if on { "#ececec" } else { "#3a3a3a" }); p.drawRoundedRect(&rf(x - 44.0, y - 9.0, 32.0, 18.0), 9.0, 9.0); p.brush(if on { "#111111" } else { "#bdbdbd" }); p.drawEllipse_PointF_f_f(&pf(if on { x - 21.0 } else { x - 35.0 }, y), 6.0, 6.0); p.setOpacity(1.0); }
                    None => p.drawPixmap_i_i_Pixmap(x as i64 - 28, y as i64 - 8, &glyph_c("chev_right", "#8c8c8c").pixmap_i_i(16, 16)),
                }
            }
        });
    }
    /// Środek wiersza w menu (do testów).
    pub fn burger_row(&self, a: &QAction) -> (f64, f64) { let mut r = [0i32; 4]; unsafe { l_menu_rect(self.ui.burger_m.0, a.0, r.as_mut_ptr()) }; (r[0] as f64 + r[2] as f64 / 2.0, r[1] as f64 + r[3] as f64 / 2.0) }
    /// Wiersz, który otwiera grupę w tym samym okienku.
    fn go_row(&self, m: &QMenu, kind: &str, text: &str, to: &'static str) -> QAction { let a = m.addAction_Icon_s(&glyph(kind), text); set_attr(&a, "_idz", to); a }
    /// Przełącznik w menu; `stay` – po zmianie menu zostaje otwarte.
    fn flip(&self, m: &QMenu, kind: &str, text: &str, on: bool, stay: bool, f: impl Fn(&Browser) + 'static) -> QAction { let a = self.act(m, kind, text, "", true, f); set_attr(&a, "_stan", Stay { on: Cell::new(on), stay }); a }

    /// Treść menu: krótka lista najczęstszych poleceń albo wybrana grupa z nagłówkiem „wstecz”.
    pub fn burger_menu(&self) {
        let m = &self.ui.burger_m; *self.s.zoom_lbl.borrow_mut() = None; drop_submenus(m); m.clear(); let at = self.s.burger_at.borrow().last().copied();
        let Some(at) = at else { self.burger_root(m); round_submenus(m); return }; self.burger_group(m, at);
        let title = match at { "strona" => "Ta strona", "moje" => "Twoje rzeczy", "karty" => "Karty i okna", "luna" => "Luna i dodatki", "historia" => "Historia", "zakladki" => "Zakładki", "czytanie" => "Do przeczytania", "hasla" => "Hasła i formularze", "przestrzen" => "Przestrzenie", "uklady" => "Układy podziału", "pozniej" => "Karty na później",
            "skupienie" => "Tryb skupienia", "profile" => "Profile", "wyszukiwarka" => "Wyszukiwarka", "tarcza" => "Tarcza", "rozszerzenia" => "Rozszerzenia", "ikony" => "Ikony na pasku", "narzedzia" => "Narzędzia", _ => "Pomoc i skróty" };
        let h = self.go_row(m, "back", &format!("{title}\t{}", "\u{a0}".repeat(18)), "<");   // pusta kolumna skrótu: wiersze sięgają brzegu także w grupach bez skrótów
        let s = m.addSeparator(); unsafe { l_menu_head(m.0, h.0, s.0) }; round_submenus(m);
    }
    fn burger_root(&self, m: &QMenu) {
        let web = self.web(); let w = web.is_some(); let (me, m2) = (self, *m); let tip = |t: &'static str| Tile { tip: t, ..Tile::default() }; MenuTiles::set_compact(false);
        menu_row_action(m, &menu_search(bind!(me, | | { m2.close(); me.later(0, |b| b.palette()); })));
        let r = MenuTiles::new(m); self.tile(&r, "plus", "Nowa karta", |b| { b.new_tab_here(); }, tip("Nowa karta (Ctrl+T)")); self.tile(&r, "window", "Nowe okno", |b| { b.new_window(false); }, tip("Nowe okno (Ctrl+N)")); self.tile(&r, "private", "Prywatne", |b| { b.new_window(true); }, tip("Nowe okno prywatne (Ctrl+Shift+N)")); menu_row_action(m, &r.w);
        m.addSeparator(); self.act(m, "history", "Historia", "Ctrl+H", true, |b| b.show_history()); self.act(m, "bookmark", "Zakładki", "Ctrl+Shift+B", true, |b| b.show_bookmarks()); let dl = self.act(m, "download", "Pobrane", "Ctrl+Shift+Y", true, |b| b.show_downloads()); self.menu_downloads(m, dl); self.go_row(m, "dots", "Więcej Twoich rzeczy", "moje");
        m.addSeparator(); let z = MenuRow::new("zoom", "Powiększenie"); let chip = |k: &'static str, t: &'static str, f: Act| Chip { kind: k, tip: t, f: self.act_fn(f), ..Chip::default() }; z.button(chip("min", "Pomniejsz (Ctrl+-)", |b| b.zoom(-1)));
        let pct = format!("{}%", (web.as_ref().map_or(1.0, |v| v.w.zoomFactor()) * 100.0).round_ties_even() as i64); let l = z.button(Chip { text: &pct, ..chip("", "Przywróć 100% (Ctrl+0)", |b| b.zoom(0)) }); l.setMinimumWidth(52); *self.s.zoom_lbl.borrow_mut() = Some(l); z.button(chip("plus", "Powiększ (Ctrl++)", |b| b.zoom(1)));
        let sep = QFrame::new(); sep.setObjectName(b"vsep"); sep.setFixedSize_i_i(1, 22); z.h.addWidget(sep); z.button(chip("fullscreen", "Pełny ekran (F11)", |b| { b.ui.burger_m.close(); b.toggle_fullscreen(); })); menu_row_action(m, &z.w);
        self.act(m, "swap", self.translate_name(), "Ctrl+Shift+L", w, |b| b.translate_page()); self.act(m, "search", "Znajdź na stronie", "Ctrl+F", w, |b| b.find_bar().open()); self.go_row(m, "dots", "Więcej dla tej strony", "strona");
        m.addSeparator(); self.go_row(m, "tabs", "Karty i okna", "karty"); self.go_row(m, "moon", "Luna i dodatki", "luna"); m.addSeparator();
        let z = sub_widget("MenuRow", Nil); z.setObjectName(b"menurow"); let h = QHBoxLayout::new_Widget(z); h.setContentsMargins(0, 2, 0, 0); h.setSpacing(6);
        for (k, t, tp, f) in [("gear", "Ustawienia", "Ustawienia (Ctrl+,)", (|b| b.open_settings("")) as Act)] {
            let b = QPushButton::new(); b.setObjectName(b"menufoot"); no_auto_default(&b); b.setIcon(&glyph(k)); b.setIconSize(&QSize::new_i_i(18, 18)); b.setText(t); b.setToolTip(tp); b.setSizePolicy_Policy_Policy(QSizePolicyE::Policy::Expanding, QSizePolicyE::Policy::Fixed); hand(&b); b.on_clicked(bind!(me, |_c| { m2.close(); me.later(0, f); })); h.addWidget(b);
        }
        menu_row_action(m, &z);
    }
    fn translate_name(&self) -> &'static str { if self.web().is_some_and(|v| self.translating(&v)) { "Pokaż oryginał" } else { "Przetłumacz stronę" } }
    fn burger_group(&self, m: &QMenu, at: &str) {
        let web = self.web(); let w = web.is_some(); let f = |n: &str| self.feature(n); let public = !self.private;
        match at {
            "strona" => {
                let url = web.as_ref().map(|v| v.w.url()); self.flip(m, "book", "Tryb czytania", web.as_ref().is_some_and(|v| self.reader_on(v)), false, |b| b.toggle_reader()).setEnabled(w); self.act(m, "swap", self.translate_name(), "Ctrl+Shift+L", w, |b| b.translate_page()); self.act(m, "search", "Znajdź na stronie", "Ctrl+F", w, |b| b.find_bar().open());
                self.flip(m, "moon", "Ciemny tryb stron", f("dark_pages"), true, |b| { b.toggle_dark(); b.burger_go("", false); });
                if let Some(u) = &url && f("dark_pages") && !u.host().is_empty() { let dom = ab::base_domain(&u.host()); let is = |d: &str| txt::DARK().get("except").l().has_str(d); let d = dom.clone(); self.flip(m, "sun", &format!("Bez ciemnego trybu na {}", cut(&dom, 22)), is(&dom), true, move |b| b.set_dark_except(&d, !is(&d))); }
                self.flip(m, "lamp", "Nocne światło", f("night_light"), true, |b| { let on = !b.feature("night_light"); b.store.set_feature("night_light", on); }); m.addSeparator();
                if f("page_notes") { let has = web.as_ref().is_some_and(|v| !self.page_note(&v.url()).is_empty()); self.act(m, "edit", if has { "Edytuj notatkę do strony…" } else { "Notatka do strony…" }, "", url.as_ref().is_some_and(|u| ["http", "https"].contains(&&u.scheme()[..])), |b| b.edit_page_note()); }
                self.act(m, "star", "Dodaj do ekranu głównego", "Ctrl+D", w, |b| b.pin_current()); self.act(m, "bookmark", "Dodaj do zakładek", "", w, |b| b.bookmark_current()); self.act(m, "external", "Film w okienku", "Ctrl+Shift+P", w, |b| b.pip()); self.act(m, "eye", "Szukaj obrazem", "Ctrl+Shift+X", w, |b| b.image_search()); m.addSeparator();
                self.act(m, "share", "Kopiuj link", "", w, |b| if let Some(v) = b.web() { QGuiApplication::clipboard().setText(&v.url()); }); self.act(m, "save", "Zapisz stronę jako…", "Ctrl+S", w, |b| b.save_page()); self.act(m, "save", "Zapisz jako PDF…", "", w, |b| b.save_pdf());
                let s = m.addMenu_Icon_s(&glyph("target"), "Zrzut ekranu"); s.setEnabled(w); self.act(&s, "copy", "Widoczna część", "", true, |b| b.screenshot("visible")); self.act(&s, "copy", "Cała strona", "", true, |b| b.screenshot("full")); self.act(&s, "copy", "Zaznaczony fragment…", "Ctrl+Shift+S", true, |b| b.screenshot("region"));
                self.act(m, "print", "Drukuj", "Ctrl+P", w, |b| b.print_page()); let s = m.addMenu_Icon_s(&glyph("cut"), "Wytnij, kopiuj, wklej"); s.setEnabled(w);
                if w { for (k, t, a, sc) in [("cut", "Wytnij", A::Cut, "Ctrl+X"), ("copy", "Kopiuj", A::Copy, "Ctrl+C"), ("paste", "Wklej", A::Paste, "Ctrl+V"), ("select", "Zaznacz wszystko", A::SelectAll, "Ctrl+A")] { self.act(&s, k, t, sc, true, move |b| if let Some(v) = b.web() { v.page.w.triggerAction(a); }); } }
            }
            "moje" => {
                self.go_row(m, "history", "Ostatnie i zamknięte strony", "historia"); self.go_row(m, "bookmark", "Zakładki i foldery", "zakladki"); self.act(m, "download", "Pobrane", "Ctrl+Shift+Y", true, |b| b.show_downloads()); self.go_row(m, "key", "Hasła i formularze", "hasla"); self.go_row(m, "book", "Do przeczytania", "czytanie"); self.act(m, "edit", "Zakreślenia i notatki", "", true, |b| b.show_highlights());
                let (shelf, watch, text, year) = (f("shelf") && public, f("watch") && public, f("text_rescue") && public, f("year") && public); if shelf || watch || text || year || self.board_on() { m.addSeparator(); }
                if shelf { self.act(m, "shelf", "Półka", "Ctrl+Shift+H", true, |b| b.toggle_shelf()); } if self.board_on() { self.act(m, "board", "Tablica", "", true, |b| b.show_board()); }
                if watch { let n = watcher().news(); self.act(m, "eye", &if n > 0 { format!("Obserwowane strony ({n})") } else { "Obserwowane strony".into() }, "", true, |b| b.show_watched()); } if text { self.act(m, "text", "Zachowane teksty", "", true, |b| b.show_drafts()); } if year { self.act(m, "year", "Twój rok w Lunie", "", true, |b| b.show_year()); } if f("your_night") { self.act(m, "moon", "Twoja noc", "", true, |b| b.show_night()); }
            }
            "karty" => {
                self.act(m, "search", "Szukaj w kartach", "Ctrl+Shift+Space", true, |b| b.search_tabs()); self.act(m, "tabs", "Karty i grupy", "Ctrl+Shift+A", true, |b| b.toggle_tab_popup()); let n = self.s.closed.borrow().len(); self.act(m, "reload", "Przywróć zamkniętą kartę", "Ctrl+Shift+T", n > 0, |b| b.restore_closed(None)); self.other_devices(m); m.addSeparator();
                let on = self.cur().is_some_and(|t| !t.sides().is_empty()); self.act(m, "split", if on { "Zakończ podział ekranu" } else { "Podziel ekran" }, "Ctrl+\\", on || w, |b| b.split_current()); self.go_row(m, "layouts", "Układy podziału", "uklady"); if f("workspaces") { self.go_row(m, "layers", &format!("Przestrzeń: {}", cut(&self.ws(), 22)), "przestrzen"); }
                if f("later_tabs") { self.go_row(m, "moon", &format!("Karty na później ({})", self.later_items().len()), "pozniej"); } self.go_row(m, "timer", &if self.focusing() { format!("Skupienie, zostało {}", self.focus_left()) } else { "Tryb skupienia".into() }, "skupienie"); m.addSeparator();
                if f("mixer") { self.act(m, "sliders", "Mikser", "", true, |b| b.show_mixer()); } if f("trail") && public { self.act(m, "trail", "Szlak", "", true, |b| b.show_trail()); }
                let e = current_engine(); self.go_row(m, "search", &format!("Wyszukiwarka: {e}"), "wyszukiwarka").setIcon(&mini_icon(&e, &txt::ENGINES().get(&e).s())); let p = &paths().profile[..]; self.go_row(m, "window", &format!("Profil: {}", if p.is_empty() { "Główny".into() } else { cut(p, 24) }), "profile").setIcon(&profile_icon(p));
            }
            "luna" => {
                self.act(m, "home", "Ekran główny", "", true, |b| b.go_home()); self.act(m, "grid", "Rynek Widgetów", "Ctrl+Shift+E", true, |b| b.open_market()); self.act(m, "sidebar", "Pokaż albo schowaj panele", "", true, |b| b.toggle_widgets());
                if f("assistant") { self.act(m, "assistant", "Asystent AI", "Ctrl+J", true, |b| b.toggle_assistant()); } if f("webapps") { self.act(m, "chat", "Komunikatory", "Ctrl+Shift+K", true, |b| b.toggle_webapps()); } self.act(m, "signal", "Połączone urządzenia…", "", true, |b| b.open_settings("devices")); m.addSeparator();
                self.go_row(m, "shield", "Tarcza na tej stronie", "tarcza"); if f("calm") { self.act(m, "moon", "Spokojny ekran", "", true, |b| b.show_calm()); } if f("curtain") { self.act(m, "curtain", if curtain_down() { "Podnieś kurtynę" } else { "Kurtyna" }, "Ctrl+Alt+K", true, |b| b.toggle_curtain()); } if luna_lock().on() { self.act(m, "lock", "Zablokuj Lunę", "Ctrl+Alt+B", true, |b| { b.lock_now(); }); } let snd = f("ui_sounds"); self.flip(m, if snd { "volume" } else { "mute" }, "Dźwięki", snd, true, |b| b.toggle_sounds());
                self.flip(m, "min", "Tryb kompaktowy", self.store.settings.get("compact").truthy(), false, |b| b.toggle_compact()); m.addSeparator(); self.go_row(m, "puzzle", "Rozszerzenia", "rozszerzenia"); self.go_row(m, "pin", "Ikony na pasku", "ikony"); self.go_row(m, "tools", "Narzędzia", "narzedzia"); self.go_row(m, "help", "Pomoc i skróty", "pomoc");
            }
            "ikony" => { let pins = self.pins(); for (k, name) in tool_items() { let on = pins.contains(&k); let icon = match &k[..] { "ai" => "assistant", "apps" => "chat", "widgets" => "grid", x if GLYPHS.contains(&x) => x, _ => "pin" }.to_owned(); self.flip(m, &icon, &name, on, true, move |b| { let on = b.pins().contains(&k); b.set_pin(&k, !on); }); } }
            "historia" => self.history_menu(m), "zakladki" => self.bookmarks_menu(m, w), "czytanie" => self.read_later_menu(m), "hasla" => self.key_menu(m), "przestrzen" => self.ws_menu(m), "uklady" => self.layouts_menu(m), "pozniej" => self.later_menu(m), "skupienie" => self.focus_menu(m), "profile" => self.profiles_menu(m),
            "wyszukiwarka" => self.engine_items(m, &current_engine()), "tarcza" => self.shield_menu(m), "rozszerzenia" => self.extensions_menu(m), "narzedzia" => self.tools_menu(m, w), _ => self.help_menu(m),
        }
    }
    /// Trwające pobierania pod wierszem „Pobrane” (najwyżej 3); pasek, prędkość i czas zmieniają się, gdy menu jest otwarte.
    fn menu_downloads(&self, m: &QMenu, tile: QAction) {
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
