//! Skróty, przełączniki funkcji, panele boczne, tryb skupienia, ikony na pasku.
use crate::prelude::*;

impl Browser {
    pub fn update_engine_ui(&self) {
        let (u, cur) = (&self.ui, current_engine()); let eng = txt::ENGINES().d(); u.chip.setText(&cur); u.chip.setIcon(&mini_icon(&cur, &eng.get(&cur).s())); u.address.setPlaceholderText("Szukaj lub wpisz adres");
        let m = u.chip.menu(); m.clear(); self.engine_items(&m, &cur); u.chip.adjustSize();
        self.fit_chips();
    }
    /// Tekst adresu kończy się przed znacznikami po prawej.
    pub fn fit_chips(&self) { let u = &self.ui; let w: i64 = [u.consent, u.curtain, u.chip].iter().filter(|c| c.isVisibleTo(u.address)).map(|c| c.sizeHint().width() + 6).sum(); u.address.setTextMargins(0, 0, if w > 0 { w + 6 } else { 0 }, 0); }
    pub fn engine_items(&self, m: &QMenu, cur: &str) {
        for (n, url) in txt::ENGINES().d().items() { let a = m.addAction_Icon_s(&mini_icon(&n, &url.s()), &n); a.setCheckable(true); a.setChecked(*n == *cur); let me = self; a.on_triggered(bind!(me, |_c| { let n = n.clone(); me.later(0, move |me| me.store.set_engine(&n)); })); }
    }
    pub fn ui_refresh(&self) { self.update_engine_ui(); self.update_star(); }
    pub fn setup_shortcuts(&self) {
        type F = fn(&Browser);
        let defs: [(&str, F); 51] = [("Ctrl+Alt+K", |b| b.toggle_curtain()), ("Ctrl+Shift+H", |b| b.toggle_shelf()), ("Ctrl+T", |b| { b.new_tab_here(); }), ("Ctrl+W", |b| if let Some(t) = b.cur() { b.close_tab(&t, true) }), ("F5", |b| b.reload_current()), ("Ctrl+R", |b| b.reload_current()), ("Ctrl+Tab", |b| b.cycle_tab(1)), ("Ctrl+Shift+Tab", |b| b.cycle_tab(-1)),
            ("Ctrl+Backtab", |b| b.cycle_tab(-1)), ("Ctrl+PgDown", |b| b.cycle_tab(1)), ("Ctrl+PgUp", |b| b.cycle_tab(-1)), ("Ctrl+J", |b| b.toggle_assistant()), ("Ctrl+,", |b| b.open_settings("")), ("Ctrl+\\", |b| b.split_current()), ("F9", |b| b.toggle_reader()), ("Ctrl+Alt+R", |b| b.toggle_reader()),
            ("Ctrl+Shift+T", |b| b.restore_closed(None)), ("Ctrl+Shift+L", |b| b.translate_page()), ("Ctrl+Shift+K", |b| b.toggle_webapps()), ("Ctrl+K", |b| b.palette()), ("Ctrl+Shift+B", |b| b.show_bookmarks()), ("Ctrl+Shift+X", |b| b.image_search()), ("Ctrl+Shift+O", |b| b.read_later_add()),
            ("Ctrl+Shift+Space", |b| b.search_tabs()), ("Shift+Esc", |b| b.task_manager()), ("Ctrl+Shift+S", |b| b.screenshot("region")), ("Ctrl+Shift+P", |b| b.pip()), ("Ctrl+Shift+G", |b| b.group_dialog(b.cur().as_ref())), ("Ctrl+Shift+A", |b| b.toggle_tab_popup()), ("Ctrl+N", |b| { b.new_window(false); }),
            ("Ctrl+Shift+E", |b| b.open_market()), ("Ctrl+H", |b| b.show_history()), ("Ctrl+Shift+D", |b| b.toggle_dark()), ("Ctrl+Shift+N", |b| { b.new_window(true); }), ("Ctrl+Shift+Y", |b| b.show_downloads()), ("Ctrl+Shift+Del", |b| b.clear_data()), ("Ctrl+P", |b| b.print_page()), ("Ctrl+F", |b| b.find_bar().open()),
            ("Ctrl+S", |b| b.save_page()), ("F12", |b| b.devtools()), ("Ctrl+U", |b| b.view_source()), ("F11", |b| b.toggle_fullscreen()), ("Ctrl+=", |b| b.zoom(1)), ("Ctrl++", |b| b.zoom(1)), ("Ctrl+-", |b| b.zoom(-1)), ("Ctrl+0", |b| b.zoom(0)), ("Ctrl+D", |b| b.pin_current()),
            ("Ctrl+L", |b| { b.reveal_toolbar(); b.ui.address.setFocus(); b.ui.address.selectAll(); }), ("Ctrl+Shift+F", |b| b.toggle_compact()), ("Ctrl+Alt+F", |b| b.toggle_focus()), ("Ctrl+Alt+B", |b| b.lock_now())];
        let me = self; let v = defs.iter().map(|&(k, f)| shortcut(k, self.w, bind!(me, | | f(&me)))).collect(); *self.s.shortcuts.borrow_mut() = v;
    }
    /// Włącza/wyłącza moduły zgodnie z przełącznikami (wyłączone nie zajmują zasobów).
    pub fn apply_features(&self) {
        luna_page::refresh_language();
        let (f, u) = (|n: &str| self.feature(n), &self.ui); let on = f("shortcuts"); for s in self.s.shortcuts.borrow().iter() { s.setEnabled(on); }
        let ai = f("assistant"); u.ai.setVisible(ai); if !ai { self.ai().w.hide(); self.ai().release(); } if !f("webapps") { self.apps().w.hide(); self.apps().release(); }
        u.ws_btn.setVisible(false);   // jak w filmie: przestrzenie robocze są w menu Luny i w menu karty
        self.apply_dark(); self.adopt_orphans(); self.dock_tabpanel(f("vertical_tabs")); self.apply_focus_ui(); self.apply_pins(); if let Some(s) = crate::shield() { s.reload(false); }
        let bf = f("instant_back"); if bf != txt::BFCACHE().get("on").truthy() || !self.s.bf_init.replace(true) { self.s.bf_init.set(true); set_bfcache(bf); }
        set_drafts(f("text_rescue")); self.apply_shelf(); year_log().set_on(f("year")); set_page_map(f("page_map")); self.apply_extras(); if !f("board") { self.close_board(); } let sp = f("spellcheck");
        if sp != txt::SPELL().get("on").truthy() || !self.s.spell_init.get() {
            self.s.spell_init.set(true); set_spellcheck(sp); if sp && spell_langs().len() < txt::DICTS().d().len() { self.later(6000, |me| ensure_dictionaries(&me.store, None)); }   // pierwsze uruchomienie: pobierz słowniki w tle, po starcie
        }
        self.update_shield(); self.tabs_changed(); self.update_sidebars(None);
    }

    // --- responsywne panele boczne ---
    /// Panele nigdy nie wystają poza okno: gdy brakuje miejsca, zwijają się do szyn; panel wskazany przez użytkownika ma
    /// pierwszeństwo. Zwraca strony paneli, które mogą być rozwinięte.
    pub fn update_sidebars(&self, prefer: Option<&str>) -> Vec<String> {
        const MIN_CENTER: i64 = 480; const HARD_CENTER: i64 = 300;   // minimalna szerokość środka (px) przy automatycznym zwijaniu paneli
        let host = self.host(); let both = [host.left.clone(), host.right.clone()]; let ok = (self.cur().is_some_and(|t| t.on_home()) || self.feature("everywhere") || self.s.force_widgets.get()) && !self.focusing() && !curtain_down();   // tryb skupienia: bez paneli z widgetami
        let sbs: Vec<Sidebar> = both.iter().filter(|s| self.feature(&s.side) && ok && s.has_widgets()).cloned().collect(); for s in &both { s.w.setVisible(sbs.contains(s)); }
        let side = [self.ai(), self.apps()].into_iter().find(|p| p.w.isVisible()); if let Some(p) = &side { p.w.setFixedWidth(self.side_w()); }   // panel asystenta / aplikacji też się dopasowuje do szerokości okna
        let total = self.w.width() - 12 - side.map_or(0, |p| p.w.width()); let rails = sbs.len() as i64 * SIDEBAR_RAIL; let mut cap = (total - rails - MIN_CENTER).div_euclid(SIDEBAR_W).max(0);
        let prefer = prefer.map(str::to_owned).or_else(|| self.s.pinned.borrow().clone());   // panel otwarty ręcznie zostaje otwarty, dopóki mieści się w oknie
        let mut wants: Vec<&Sidebar> = sbs.iter().filter(|s| !s.user_collapsed.get()).collect(); wants.sort_by_key(|s| Some(&s.side) != prefer.as_ref());
        if cap == 0 && wants.iter().any(|s| Some(&s.side) == prefer.as_ref()) { cap = (total - rails - HARD_CENTER).div_euclid(SIDEBAR_W).max(0); }   // jawna prośba: pozwól zmniejszyć środek
        let keep: Vec<String> = wants.iter().take(cap as usize).map(|s| s.side.clone()).collect(); let laid = self.s.laid.replace(true); for s in &sbs { s.set_state(!keep.contains(&s.side), laid); } self.update_page_bg(); keep
    }
    /// Panele boczne zawsze na tle Luny (gwiazdy / czerń) – także obok stron WWW.
    pub fn update_page_bg(&self) { self.ui.bg.set_page_color(None, None); }
    pub fn update_sidebars_soon(&self) { self.ui.sb_t.start_i(40); }
    /// Przejście ekran główny ↔ strona. Przed zmianą: obraz obecnego widoku kładzie się na wierzch. Po zmianie: panele boczne
    /// od razu dostają docelowy układ (bez przeskoku o ich szerokość), a obraz miękko znika – silnik ma czas narysować stronę.
    pub fn view_change(&self, done: bool) { self.view_change_shot(done); }
    /// To samo; przy zmianie zwraca świeży obraz całego obszaru (podgląd karty wycina z niego swój fragment, bez drugiego zrzutu).
    pub fn view_change_shot(&self, done: bool) -> Option<QPixmap> {
        if self.parts.get().is_none() || !self.s.laid.get() || !self.w.isVisible() { return None; }
        if done {   // jeden raz na całą zmianę: nowa karta z linkiem przechodzi po drodze przez swój ekran główny
            if self.s.cover.borrow().as_ref().is_none_or(|c| !c.waiting()) { self.update_sidebars(None); return None; }   // bez obrazu na wierzchu (animacje wyłączone) – od razu
            if self.s.settling.replace(true) { return None; }
            self.later(0, |b| { b.s.settling.set(false); b.update_sidebars(None); let c = b.s.cover.borrow().clone(); if let Some(c) = c { c.go(); } }); return None;
        }
        if !feature_on("animations") || self.s.cover.borrow().as_ref().is_some_and(|c| c.waiting()) { return None; }
        let bf = self.ui.bg.w; let pm = bf.grab(); let old = self.s.cover.replace(None); if let Some(c) = old { c.drop_now(); } if pm.isNull() { return None; } *self.s.cover.borrow_mut() = Some(FadeCover::new(&bf, &pm)); Some(pm)
    }

    // --- tryb skupienia: bez paska kart, paneli i powiadomień komunikatorów; cichy dźwięk na koniec ---
    pub fn focusing(&self) -> bool { self.s.focus_until.get() > now() }
    pub fn focus_left(&self) -> String { let r = ((self.s.focus_until.get() - now()) as i64).max(0); format!("{}:{:02}", r / 60, r % 60) }
    pub fn toggle_focus(&self) { if self.focusing() { self.end_focus(false) } else { self.start_focus(25 * 60, false, false) } }
    pub fn focus_menu(&self, m: &QMenu) {
        m.clear();
        if self.focusing() {
            self.act(m, "plus", "Dodaj 5 minut", "", true, |b| b.start_focus((b.s.focus_until.get() - now()) as i64 + 300, true, false)); self.act(m, "close", "Zakończ teraz", "Ctrl+Alt+F", true, |b| b.end_focus(false)); return;
        }
        self.act(m, "timer", "25 minut", "Ctrl+Alt+F", true, |b| b.start_focus(25 * 60, false, false)); self.act(m, "timer", "50 minut", "", true, |b| b.start_focus(50 * 60, false, false)); m.addSeparator(); m.addAction("Chowa karty, panele i powiadomienia komunikatorów").setEnabled(false);
    }
    pub fn start_focus(&self, seconds: i64, keep: bool, pomodoro: bool) {
        let (sec, s, f) = (seconds.max(60), &self.s, txt::FOCUS().d()); s.focus_until.set(now() + sec as f64); if !keep { s.focus_len.set(sec); f.set("held", 0); s.focus_pomo.set(pomodoro); }
        f.set("until", f.get("until").f().max(s.focus_until.get())); for p in [self.ai(), self.apps()] { if p.w.isVisible() { p.w.hide(); } }
        self.ui.focus_t.start_i(1000); self.apply_focus_ui(); self.update_sidebars(None); self.focus_tick();
        if !keep { ui_sound("pop2", 0.5, 0); self.notice().info(&format!("Tryb skupienia: {} min. Karty, panele i powiadomienia wrócą po czasie (Ctrl+Alt+F – zakończ).", sec / 60), 5000, "timer"); }
    }
    pub fn end_focus(&self, done: bool) {
        let s = &self.s; if s.focus_until.get() == 0.0 { return; } let (mins, held) = (((s.focus_len.get() as f64 / 60.0).round_ties_even() as i64).max(1), txt::FOCUS().get("held").i());
        s.focus_until.set(0.0); self.ui.focus_t.stop(); s.focus_pomo.set(false); self.focus_others(); self.apply_focus_ui(); self.update_sidebars(None); if !done { return; }
        ui_sound("chime", 0.35, 0); let mut msg = format!("Koniec skupienia – {mins} min za Tobą."); if held != 0 { msg += &format!(" W tym czasie strony chciały pokazać {held} {}.", odm(held, "powiadomienie", "powiadomienia", "powiadomień")); }
        self.notice().ask(&msg, vec![("Jeszcze 25 min".into(), self.act_fn(|b| b.start_focus(25 * 60, false, false)), false), ("OK".into(), None, true)], "timer");
    }
    pub fn focus_tick(&self) { let u = self.s.focus_until.get(); if u == 0.0 { return; } if now() >= u { return self.end_focus(true); } self.ui.focus_pill.setText(&format!(" Skupienie · {}", self.focus_left())); }
    pub fn focus_pill_menu(&self) { let m = QMenu::new_Widget(self.w); self.focus_menu(&m); m.exec_Point(&self.ui.focus_pill.mapToGlobal(&QPoint::new_i_i(0, self.ui.focus_pill.height() + 4))); m.deleteLater(); }
    pub fn apply_focus_ui(&self) {
        let (on, vt) = (self.focusing(), self.feature("vertical_tabs")); self.bar().setVisible(!vt && !on); self.ui.plus.setVisible(!vt && !on); if vt { self.panel().w.setVisible(!on); } self.ui.focus_pill.setVisible(on);
    }

    // --- ikony na pasku ---
    pub fn pins(&self) -> Vec<String> {
        let st = &self.store.settings; let items: Vec<String> = tool_items().into_iter().map(|x| x.0).collect(); let def = txt::TOOL_DEFAULT().l().strs();
        if !st.get("look_film").truthy() { st.set("look_film", true); st.set("toolbar_pins", def.clone()); st.set("toolbar_known", items.clone()); self.store.save_soon(); }   // raz: pasek jak w filmie pokazowym
        let Some(l) = st.get("toolbar_pins").list() else { return def }; let mut p = l.strs(); let known = st.setdefault("toolbar_known", items.iter().filter(|k| *k != "apps").cloned().collect::<Vec<_>>()).l();
        let new: Vec<String> = def.into_iter().filter(|k| !known.has_str(k)).collect();   // nowe ikony (np. panel aplikacji) – raz przypięte domyślnie
        if !new.is_empty() { for k in new { if !p.contains(&k) { p.push(k.clone()); } known.push(k); } st.set("toolbar_pins", items.into_iter().filter(|k| p.contains(k)).collect::<Vec<_>>()); self.store.save_soon(); }
        p
    }
    pub fn set_pin(&self, key: &str, on: bool) {
        let mut p = self.pins(); p.retain(|k| k != key); if on { p.push(key.into()); }
        self.store.settings.set("toolbar_pins", tool_items().into_iter().map(|x| x.0).filter(|k| p.contains(k)).collect::<Vec<_>>()); self.store.save_soon(); self.apply_pins();
    }
    /// Ikony przypięte widać obok wyszukiwarki; pozostałe są w menu burgera (skrajnie po prawej).
    pub fn apply_pins(&self) {
        let (p, u) = (self.pins(), &self.ui);
        for (k, b) in [("home", u.home), ("shield", u.shield), ("key", u.key), ("split", u.split), ("reader", u.reader), ("star", u.star), ("ai", u.ai), ("apps", u.apps), ("widgets", u.widgets), ("gear", u.gear)] {
            b.setVisible(p.iter().any(|x| x == k) && match k { "ai" => self.feature("assistant"), "apps" => self.feature("webapps"), _ => true });
        }
    }

    // --- panele i przyciski ---
    pub fn tip(&self, text: &str) { QToolTip::showText_Point_s_Widget(&QCursor::pos(), text, self.w); }
    pub fn toggle_sounds(&self) { let on = !self.feature("ui_sounds"); self.store.set_feature("ui_sounds", on); if on { ui_sound("pop2", 1.0, 0); } self.tip(if on { "Dźwięki interfejsu włączone" } else { "Dźwięki interfejsu wyciszone" }); }
    /// Przycisk widgetów (jak w filmie): wysuwa oba panele boczne z widgetami albo je chowa – także na stronie WWW.
    pub fn toggle_widgets(&self) {
        let h = self.host(); let sbs: Vec<Sidebar> = [h.left.clone(), h.right.clone()].into_iter().filter(|s| self.feature(&s.side) && s.has_widgets()).collect(); if sbs.is_empty() { return self.tip("Brak widgetów – dodaj je w Rynku Widgetów (Ctrl+Shift+E)."); }
        let show = sbs.iter().all(|s| s.user_collapsed.get()); self.s.force_widgets.set(show); for s in &sbs { if s.user_collapsed.get() == show { s.set_user_collapsed(!show); } }
        let p = show.then(|| sbs[0].side.clone()); *self.s.pinned.borrow_mut() = p.clone(); self.update_sidebars(p.as_deref()); self.ui.widgets.setIcon(&glyph_c("grid", if show { "#ffffff" } else { "#c9c9c9" }));
    }
    pub fn toggle_sidebar(&self, side: &str) {
        let h = self.host(); let sb = if side == "left" { h.left.clone() } else { h.right.clone() }; let open = sb.collapsed.get(); sb.set_user_collapsed(!open);
        { let mut p = self.s.pinned.borrow_mut(); if open { *p = Some(side.into()); } else if p.as_deref() == Some(side) { *p = None; } }
        let keep = self.update_sidebars(open.then_some(side)); if open && !keep.contains(&sb.side) { self.tip("Za mało miejsca – powiększ okno albo zamknij asystenta."); }
    }
    /// Wąskie okno (mały laptop, pół ekranu): mniejsze przyciski i marginesy paska, węższy panel kart.
    pub fn apply_density(&self) {
        let c = self.w.width() < 1000; if self.s.compact.get() == Some(c) { return; } self.s.compact.set(Some(c)); let s = if c { 30 } else { 32 };   // jak w filmie: przyciski 32 px, cienkie ikony
        for b in &self.ui.dense { b.setFixedSize_i_i(s, s); b.setIconSize(&QSize::new_i_i(s - 12, s - 12)); }
        if c { self.ui.tool_lay.setContentsMargins(8, 5, 8, 5) } else { self.ui.tool_lay.setContentsMargins(12, 8, 12, 8) } self.ui.tool_lay.setSpacing(2); if self.parts.get().is_some() && self.feature("vertical_tabs") { self.panel().w.setFixedWidth(self.tabpanel_w()); }
    }
    pub fn tabpanel_w(&self) -> i64 { if self.s.compact.get() == Some(true) { 204 } else { TabPanel::W } }
    /// Pusta strona – „Funkcje”.
    pub fn open_settings(&self, page: &str) { luna_dialogs::open_settings(&self.br(), Some(if page.is_empty() { "features" } else { page })); }
    pub fn mmb_new(&self) { if self.feature("shortcuts") { self.new_tab_here(); } }
    pub fn reload_current(&self) { match self.web() { Some(v) => v.w.reload(), None => { self.host().refresh_all(); self.store.changed.emit(()); } } }
    pub fn refresh_close_icons(&self) { let b = self.bar(); let cur = b.currentIndex(); for i in 0..b.count() { let c = close_button(&b, i); if !c.is_null() { c.setIcon(&glyph_c("close", if i == cur { "#bdbdbd" } else { "#8c8c8c" })); } } }
    pub fn update_star(&self) {
        let on = self.web().is_some_and(|v| { let h = host_of(&v.url()); !h.is_empty() && self.store.items().iter().any(|b| host_of(&b.get("url").s()) == h) }); self.ui.star.setIcon(&glyph(if on { "starfill" } else { "star" }));
    }
    pub fn toggle_assistant(&self) {
        if !self.feature("assistant") { return; } let (p, o) = (self.ai(), self.apps()); let show = !p.w.isVisible(); if show && o.w.isVisible() { return self.switch_side_panel("assistant", 1); }   // jeden panel boczny naraz
        self.slide(0, show); self.ui.ai.setIcon(&glyph(if show { "assistantfill" } else { "assistant" })); if show { self.fill_panel(&p); } self.update_sidebars_soon();
    }
    /// Strona w panelu ładuje się dopiero po jego wysunięciu – start silnika nie zatrzymuje ruchu.
    fn fill_panel(&self, p: &Assistant) { if !feature_on("animations") { return p.ensure(); } let p = p.weak(); self.later(330, move |_| if let Some(p) = p.up() && alive(p.w.0) && p.w.isVisible() { p.ensure(); }); }
    pub fn toggle_webapps(&self) {
        if !self.feature("webapps") { return; } let (p, o) = (self.apps(), self.ai()); let show = !p.w.isVisible(); if show && o.w.isVisible() { return self.switch_side_panel("webapps", 0); }
        self.slide(1, show); self.ui.apps.setIcon(&glyph(if show { "chatfill" } else { "chat" })); if show { self.fill_panel(&p); } self.update_sidebars_soon();
    }
    /// Szerokość panelu bocznego: ustawiona przeciągnięciem krawędzi albo ~27% okna (jak w filmie).
    pub fn side_w(&self) -> i64 { let all = self.w.width(); match self.store.settings.get("side_panel_w").int() { Some(w) if w > 0 => w.clamp(320, (all * 55 / 100).clamp(320, 900)), _ => ((all as f64 * 0.27) as i64).clamp(320, 440) } }
    /// Przeciąganie krawędzi panelu; 0 – zwykła szerokość.
    pub fn side_width(&self, px: i64, done: bool) {
        let s = &self.store.settings; if px <= 0 { s.pop("side_panel_w"); } else { s.set("side_panel_w", px.clamp(320, 900)); let w = self.side_w(); s.set("side_panel_w", w); }
        for p in [self.ai(), self.apps()] { if p.w.isVisible() { p.w.setFixedWidth(self.side_w()); } } if done { self.store.save_soon(); self.update_sidebars_soon(); }
    }
    /// Przełącznik „Asystent AI | Komunikatory”: drugi panel pojawia się w tym samym miejscu (bez zwijania).
    pub fn switch_side_panel(&self, to: &str, from: i64) {
        let ai = to == "assistant"; let (new, old) = if ai { (self.ai(), self.apps()) } else { (self.apps(), self.ai()) }; if !self.feature(if ai { "assistant" } else { "webapps" }) { return; }
        let w = if old.w.isVisible() { old.w.width() } else { self.side_w() }; old.w.hide(); new.w.setFixedWidth(w); new.w.show(); new.ensure(); new.switch.slide_in(from); ui_sound("switch", 1.0, 0);
        self.ui.ai.setIcon(&glyph(if ai { "assistantfill" } else { "assistant" })); self.ui.apps.setIcon(&glyph(if ai { "chat" } else { "chatfill" })); self.update_sidebars_soon();
    }
    /// Panel asystenta / komunikatorów wysuwa się z prawej krawędzi i tak samo chowa (~300 ms, OutCubic). Płynnie: układ strony
    /// zmienia się tylko raz, a w klatkach animacji przesuwa się gotowy obraz panelu.
    fn slide(&self, i: usize, show: bool) {
        let p = if i == 0 { self.ai() } else { self.apps() }.w; let old = self.s.slide_tw.borrow()[i].clone(); if let Some(t) = old { t.stop(true); }
        let tgt = self.side_w(); if !self.s.laid.get() || !self.w.isVisible() || p.isVisible() == show || !feature_on("animations") { p.setVisible(show); p.setFixedWidth(tgt); return; }
        if self.cur().is_some_and(|t| t.on_home()) { return self.slide_home(i, p, show, tgt); }
        let bf = &self.ui.bg; let full = bf.w.width(); let mut cover = QWidget::null();
        let (g, pm, x0, x1) = if show { p.setFixedWidth(tgt); p.show(); bf.w.layout().activate(); let (g, pm) = (p.geometry(), p.grab()); cover = bg_patch(bf, &g); let x = g.x(); (g, pm, full, x) }   // w miejscu panelu tło, a nad nim wjeżdża obraz panelu
            else { let (g, pm) = (p.geometry(), p.grab()); p.hide(); let x = g.x(); (g, pm, x, full) };
        let lab = QLabel::new_Widget(bf.w); lab.setPixmap(&pm); lab.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_TransparentForMouseEvents, true); lab.setGeometry_i_i_i_i(x0, g.y(), g.width(), g.height()); lab.show(); lab.raise_();
        let (y, me) = (g.y(), self); let done: Rc<dyn Fn()> = Rc::new(bind!(me, | | { lab.deleteLater(); if !cover.is_null() { cover.deleteLater(); } me.update_sidebars_soon(); }));
        let t = Tween::new(&self.w, move |k| lab.move_i_i((x0 as f64 + (x1 - x0) as f64 * k) as i64, y), 300, Some(done)); let old = self.s.slide_tw.borrow_mut()[i].replace(t.clone()); if let Some(o) = old { o.stop(false); }
        t.start(); ui_sound(if show { "panel_open" } else { "panel_close" }, 0.6, 0);
    }
    /// To samo nad ekranem głównym: on nie jest stroną WWW, więc może zwężać się w każdej klatce – zegar, wyszukiwarka i kafelki
    /// płyną razem z panelem (zamiast przeskoczyć od razu na nowe miejsce).
    fn slide_home(&self, i: usize, p: QWidget, show: bool, tgt: i64) {
        let bf = self.ui.bg.w; let body = QHBoxLayout(bf.layout().0); let room = move |x: i64| body.setContentsMargins(0, 0, x, 0); let me = self;
        let (mv, done): (QWidget, Rc<dyn Fn()>) = if show {   // na czas ruchu panel jest poza układem okna; miejsce robi mu margines
            p.setFixedWidth(tgt); body.removeWidget(p); p.setGeometry_i_i_i_i(bf.width(), 0, tgt, bf.height()); p.show(); p.raise_();
            (p, Rc::new(bind!(me, | | { room(0); body.insertWidget(4 + i as i64, p); me.update_sidebars_soon(); })))
        } else {
            let (g, pm) = (p.geometry(), p.grab()); p.hide(); room(tgt); let l = QLabel::new_Widget(bf); l.setPixmap(&pm); l.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_TransparentForMouseEvents, true); l.setGeometry(&g); l.show(); l.raise_();
            (QWidget(l.0), Rc::new(bind!(me, | | { l.deleteLater(); room(0); me.update_sidebars_soon(); })))
        };
        self.update_sidebars(None);   // panele z widgetami zwijają się lub rozwijają w tym samym czasie
        let t = Tween::new(&self.w, move |k| { let x = (tgt as f64 * if show { k } else { 1.0 - k }).round() as i64; room(x); mv.setGeometry_i_i_i_i(bf.width() - x, 0, tgt, bf.height()); }, 300, Some(done));
        let old = self.s.slide_tw.borrow_mut()[i].replace(t.clone()); if let Some(o) = old { o.stop(false); } t.start(); ui_sound(if show { "panel_open" } else { "panel_close" }, 0.6, 0);
    }
    /// Link logowania usługi AI (np. claude.ai/magic-link z e-maila) → otwiera się w panelu AI, nie w karcie, żeby to panel był
    /// zalogowany. true – link przejęty.
    pub fn ai_login_link(&self, url: &str) -> bool {
        let q = QUrl::new_s(&if url.contains("://") { url.to_owned() } else { format!("https://{url}") }); let (h, p) = (q.host().to_lowercase(), q.path());
        if !self.feature("assistant") || !["claude.ai", "claude.com"].iter().any(|d| (h == *d || h.ends_with(&format!(".{d}"))) && p.starts_with("/magic-link")) || !luna_secure::ai::ai_active(&self.store.settings).iter().any(|n| n == "Claude") { return false; }
        if !self.ai().w.isVisible() { self.toggle_assistant(); } self.ai().open_in_panel(&q.toString()); self.notice().info("Link logowania otwarty w panelu AI – sesja zostanie zapamiętana.", 5000, "key"); true
    }
    pub fn open_url_new_tab(&self, url: &str, container: &str) {
        if self.ai_login_link(url) { return; }
        let g = self.cur().filter(|c| *c.container.borrow() == container).map(|c| c.group.borrow().clone()).unwrap_or_default();   // link z karty w grupie trafia do tej samej grupy
        let from = self.cur().filter(|c| !c.on_home()); let t = self.new_tab(NewTab { container: container.into(), group: g, activate: true, ..NewTab::default() }); self.trail_from(&t, from.as_ref()); t.go(url);
    }
    /// Panele z widgetami: „on” – także na stronach, „auto” – tylko na ekranie głównym, „off” – bez paneli.
    pub fn sidebar_mode(&self) -> &'static str { if !(self.feature("left") || self.feature("right")) { "off" } else if self.feature("everywhere") { "on" } else { "auto" } }
    pub fn set_sidebar_mode(&self, mode: &str) {
        let f = self.store.settings.sub("features"); f.set("left", mode != "off"); f.set("right", mode != "off"); f.set("everywhere", mode == "on"); self.store.save_settings(); self.store.features_changed.emit(()); self.store.layout_changed.emit(());
    }
    pub fn apply_dark(&self) { set_dark(self.feature("dark_pages"), &self.store.settings.get("dark_except").l().strs()); self.later(300, |b| b.update_page_bg()); }
    pub fn set_dark_except(&self, dom: &str, on: bool) {
        let mut l = self.store.settings.get("dark_except").l().strs(); l.retain(|d| d != dom); if on { l.push(dom.into()); } self.store.settings.set("dark_except", l); self.store.save_soon(); for w in windows() { w.apply_dark(); }
    }
    pub fn toggle_dark(&self) { self.store.set_feature("dark_pages", !self.feature("dark_pages")); }
}
/// `TOOL_ITEMS`: (klucz, nazwa) ikon paska.
pub fn tool_items() -> Vec<(String, String)> { txt::TOOL_ITEMS().l().iter().map(|x| (x.at(0).s(), x.at(1).s())).collect() }
