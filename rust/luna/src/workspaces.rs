//! Przestrzenie robocze, grupy, kontenery, menu karty, podział ekranu, profile i zapisane układy.
use crate::prelude::*;

/// Akcja menu karty: karta trzymana słabo, żeby menu jej nie podtrzymywało.
fn on_tab(t: &Tab, f: impl Fn(&Browser, &Tab) + 'static) -> impl Fn(&Browser) + 'static { let t = t.weak(); move |b| if let Some(t) = t.up().filter(|t| b.has(t)) { f(b, &t); } }
fn main_name(n: &str) -> &str { if n.is_empty() { "Główny" } else { n } }

impl Browser {
    pub fn ws_list(&self) -> List { let l = self.store.settings.setdefault("workspaces", list!["Ogólna"]).l(); if l.iter().any(|x| x.str().is_none_or(str::is_empty)) { l.retain(|x| x.str().is_some_and(|s| !s.is_empty())); } if l.is_empty() { l.push("Ogólna"); } l }
    pub fn workspaces(&self) -> Vec<String> { self.ws_list().strs() }
    pub fn switch_ws(&self, name: &str) {
        if name == self.ws() { return; } if let Some(c) = self.cur() { let k = c.ws.borrow().clone(); self.s.ws_last.borrow_mut().insert(k, c.weak()); }
        *self.s.ws.borrow_mut() = name.into(); self.store.settings.set("ws_current", name); self.store.save_soon(); self.apply_tabs();
    }
    /// Karta widoczna w bieżącym widoku (bez przestrzeni roboczych widać wszystkie karty).
    pub fn in_view(&self, t: &Tab) -> bool { (!self.feature("workspaces") || *t.ws.borrow() == *self.s.ws.borrow()) && !crate::curtain::veiled(t) }
    pub fn ws_menu(&self, m: &QMenu) {
        m.clear(); m.addAction_Icon_s(&glyph("layers"), "Przestrzenie robocze").setEnabled(false); let (ws, all) = (self.workspaces(), self.tabs()); let n = ws.len();
        for w in ws { let c = all.iter().filter(|t| *t.ws.borrow() == w).count(); let x = w.clone(); let a = self.act_plain(m, &format!("{w}  ·  {c}"), move |b| b.switch_ws(&x)); a.setCheckable(true); a.setChecked(w == self.ws()); }
        m.addSeparator(); self.act_plain(m, "Nowa przestrzeń…", |b| b.new_ws()); self.act_plain(m, "Zmień nazwę bieżącej…", |b| b.rename_ws()); self.act_plain(m, "Usuń bieżącą (zamyka jej karty)", |b| b.delete_ws()).setEnabled(n > 1);
    }
    fn ask(&self, title: &str, label: &str, text: &str) -> Option<String> { get_text(&self.w, title, label, text, false).map(|s| strip(&s).to_owned()).filter(|s| !s.is_empty()) }
    pub fn new_ws(&self) { if let Some(n) = self.ask("Nowa przestrzeń", "Nazwa (np. Praca, Zakupy, Hobby):", "").filter(|n| !self.workspaces().contains(n)) { self.ws_list().push(&n[..]); self.store.save_soon(); self.switch_ws(&n); } }
    pub fn rename_ws(&self) {
        let old = self.ws(); let Some(n) = self.ask("Zmień nazwę", "Nowa nazwa przestrzeni:", &old).filter(|n| !self.workspaces().contains(n)) else { return };
        let l = self.ws_list(); if let Some(i) = l.strs().iter().position(|w| *w == old) { l.set(i, &n[..]); } self.store.settings.set("ws_current", &n[..]);
        for w in windows() {   // karty tej przestrzeni mogą być też w innych oknach
            for t in w.tabs() { if *t.ws.borrow() == old { *t.ws.borrow_mut() = n.clone(); } } w.s.ws_last.borrow_mut().remove(&old); if w.ws() == old { *w.s.ws.borrow_mut() = n.clone(); } w.apply_tabs();
        }
    }
    pub fn delete_ws(&self) {
        let l = self.ws_list(); if l.len() <= 1 { return; } let gone = self.ws(); let mine: Vec<Tab> = self.tabs().into_iter().filter(|t| *t.ws.borrow() == gone).collect();
        if QMessageBox::question(self.w, "Luna", &format!("Usunąć przestrzeń „{gone}” i zamknąć jej karty ({})?", mine.len())) != QMessageBoxE::StandardButton::Yes { return; }
        l.retain(|w| *w != gone[..]); for w in windows() { if w != *self { w.adopt_orphans(); } } self.switch_ws(&l.at(0).s()); if mine.len() as i64 == self.ui.stack.count() { self.new_tab_here(); }   // wyłączone przestrzenie: to były wszystkie karty – okno nie zostaje puste; karty z innych okien przechodzą do pierwszej przestrzeni
        for t in mine { let i = self.nr(&t); if i >= 0 { self.drop_tab(&t, i); } } self.ui.stack.setCurrentIndex(self.bar().currentIndex()); self.tabs_changed();
    }
    /// Karty z przestrzeni, której już nie ma na liście (usunięta w innym oknie albo na innym komputerze).
    pub fn adopt_orphans(&self) {
        let ws = self.workspaces(); let lost: Vec<Tab> = self.tabs().into_iter().filter(|t| !ws.contains(&t.ws.borrow())).collect(); for t in &lost { *t.ws.borrow_mut() = ws[0].clone(); }
        if !ws.contains(&self.ws()) { *self.s.ws.borrow_mut() = ws[0].clone(); } else if lost.is_empty() { return; } self.apply_tabs();
    }
    pub fn move_to_ws(&self, t: &Tab, name: &str) { *t.ws.borrow_mut() = name.into(); self.tabs_changed(); }
    pub fn move_new_ws(&self, t: &Tab) { if let Some(n) = self.ask("Nowa przestrzeń", "Nazwa:", "") { if !self.workspaces().contains(&n) { self.ws_list().push(&n[..]); } self.move_to_ws(t, &n); } }

    // --- grupy kart ---
    pub fn groups(&self) -> Vec<String> { let mut v: Vec<String> = vec![]; for t in self.tabs() { let g = t.group.borrow().clone(); if self.in_view(&t) && !g.is_empty() && !v.contains(&g) { v.push(g); } } v }
    pub(crate) fn put_group(&self, t: &Tab, g: &str) { *t.group.borrow_mut() = g.into(); self.decorate(t); self.tabs_changed(); }
    pub fn group_dialog(&self, t: Option<&Tab>) {
        let Some(t) = t else { return }; let mut g = self.groups(); if g.is_empty() { g.push("Projekt".into()); } let Some(n) = get_item_text(&self.w, "Grupa kart", "Nazwa grupy (projektu):", &g).map(|s| strip(&s).to_owned()).filter(|s| !s.is_empty() && self.has(t)) else { return };
        self.put_group(t, &n); if !self.feature("vertical_tabs") { self.tip("Grupy widać pod przyciskiem „Karty i grupy” na pasku narzędzi."); }
    }
    /// Panel kart: przypięty po lewej (Funkcje) albo w okienku pod przyciskiem „Karty i grupy”.
    pub fn dock_tabpanel(&self, docked: bool) {
        let (p, pop) = (self.panel().w, self.ui.tab_popup);
        if docked { pop.hide(); if self.ui.body.indexOf(p) < 0 { self.ui.body.insertWidget(0, p); } p.setFixedWidth(self.tabpanel_w()); p.setObjectName(b"tabpanel"); p.show(); }
        else { let l = pop.layout(); if l.indexOf(p) < 0 { l.addWidget(p); } p.setFixedWidth(320); p.setObjectName(b"tabpanelpop"); }
        p.style().unpolish(p); p.style().polish(p);
    }
    pub fn toggle_tab_popup(&self) {
        let (p, tp) = (self.ui.tab_popup, self.panel()); if self.feature("vertical_tabs") { tp.w.setVisible(!tp.w.isVisible()); if tp.w.isVisible() { tp.rebuild(); } return; }   // panel przypięty: logo zwija / rozwija panel
        if p.isVisible() { return p.hide(); } *self.s.popup_from.borrow_mut() = self.cur().map_or_else(W::none, |t| t.weak()); tp.rebuild(); p.resize_i_i(322, 560.min(260.max(self.w.height() - 140)));
        let b = self.ui.logo; p.move_(&b.mapToGlobal(&QPoint::new_i_i(0, b.height() + 6))); p.show(); tp.tree.setFocus();
    }
    pub fn group_menu(&self, name: &str, at: &QPoint) {
        let m = QMenu::new_Widget(self.w); let n = || name.to_owned(); let g = n(); self.act_plain(&m, "Nowa karta w grupie", move |b| { b.new_tab(NewTab { group: g.clone(), activate: true, ..NewTab::default() }); }); let g = n(); self.act_plain(&m, "Zmień nazwę…", move |b| b.rename_group(&g));
        let g = n(); self.act_plain(&m, "Rozgrupuj", move |b| b.set_group(&g, "")); m.addSeparator(); let g = n(); self.act_plain(&m, "Zamknij wszystkie karty grupy", move |b| b.close_group(&g)); m.exec_Point(at); m.deleteLater();
    }
    fn grouped(&self, name: &str) -> Vec<Tab> { self.tabs().into_iter().filter(|t| self.in_view(t) && *t.group.borrow() == name).collect() }
    pub fn set_group(&self, old: &str, new: &str) { for t in self.grouped(old) { *t.group.borrow_mut() = new.into(); self.decorate(&t); } self.tabs_changed(); }
    pub fn rename_group(&self, name: &str) { if let Some(n) = self.ask("Zmień nazwę grupy", "Nowa nazwa:", name) { self.set_group(name, &n); } }
    pub fn close_group(&self, name: &str) { let ts = self.grouped(name); if ts.len() as i64 == self.bar().count() { self.new_tab_here(); } for t in ts { self.close_tab(&t, true); } }   // wszystkie karty w grupie – okno zostaje z pustą kartą

    // --- kontenery (osobne ciasteczka i logowania) ---
    pub fn containers(&self) -> List { self.store.settings.setdefault("containers", List::new()).l() }
    fn container(&self, id: &str) -> Option<Dict> { if id.is_empty() { None } else { self.containers().iter().find(|c| c.get("id") == id).map(|c| c.d()) } }
    pub fn container_color(&self, id: &str) -> Option<String> { self.container(id).map(|c| c.get("color").s()) }
    pub fn container_name(&self, id: &str) -> String { self.container(id).map(|c| c.get("name").s()).unwrap_or_default() }
    pub fn new_container(&self) -> Option<String> {
        let name = self.ask("Nowy kontener", "Nazwa (np. Praca, Konto 2, Zakupy):", "")?; let mut s = String::new(); for c in name.to_lowercase().chars() { if c.is_ascii_lowercase() || c.is_ascii_digit() { s.push(c); } else if !s.ends_with('-') { s.push('-'); } }
        let s = s.trim_matches('-'); let id = format!("{}-{}", if s.is_empty() { "k" } else { s }, random_hex()); let (l, c) = (self.containers(), txt::CONTAINER_COLORS().l()); l.push(dict! {"id" => &id[..], "name" => name, "color" => c.at((l.len() % c.len()) as i64)}); self.store.save_soon(); Some(id)
    }
    /// Nowa karta w kontenerze albo (dla karty) otwarcie jej strony ponownie w wybranym kontenerze.
    pub fn container_menu(&self, at: &QPoint, tab: Option<&Tab>) {
        let m = QMenu::new_Widget(self.w); let t = tab.map(|t| t.weak()); let act: Rc<dyn Fn(&Browser, &str)> = Rc::new(move |b, id| match &t { Some(t) => if let Some(t) = t.up() { b.reopen_in(&t, id); }, None => { b.new_tab(NewTab { container: id.into(), activate: true, ..NewTab::default() }); } });
        let f = act.clone(); self.act_plain(&m, "Bez kontenera (zwykły profil)", move |b| f(b, "")); for c in self.containers().iter() { let (f, id) = (act.clone(), c.get("id").s()); self.act_icon(&m, &tab_icon(None, Some(&c.get("color").s()), false), &c.get("name").s(), move |b| f(b, &id)); }
        m.addSeparator(); self.act_plain(&m, "Nowy kontener…", move |b| if let Some(id) = b.new_container() { act(b, &id); }); m.exec_Point(at); m.deleteLater();
    }
    pub fn reopen_in(&self, tab: &Tab, id: &str) {
        if *tab.container.borrow() == id || !self.has(tab) { return; } let url = tab.page_url(); let (ws, g) = (tab.ws.borrow().clone(), tab.group.borrow().clone()); let t = self.new_tab(NewTab { container: id.into(), ws: Some(ws), group: g, activate: true, ..NewTab::default() }); self.bar().moveTab(self.nr(&t), self.nr(tab) + 1);
        if !url.is_empty() { t.go(&url); if let Some(s) = tab.saved().1 { t.apply_split(&s.into()); } } if tab.pinned.get() { self.pin_tab(&t, true); } self.close_tab(tab, true);
    }

    // --- menu karty (pasek poziomy i panel pionowy) ---
    pub fn tab_menu(&self, t: &Tab, at: &QPoint) {
        let m = QMenu::new_Widget(self.w); let pinned = t.pinned.get(); self.act_icon(&m, &glyph("pin"), if pinned { "Odepnij kartę" } else { "Przypnij kartę" }, on_tab(t, |b, t| b.pin_tab(t, !t.pinned.get()))); m.addSeparator(); let g = t.group.borrow().clone();
        if !g.is_empty() { self.act_plain(&m, "Nowa karta w tej grupie", on_tab(t, |b, t| { let (g, c) = (t.group.borrow().clone(), t.container.borrow().clone()); b.new_tab(NewTab { group: g, container: c, activate: true, ..NewTab::default() }); })); }
        let gm = m.addMenu_s("Grupa"); for x in self.groups().into_iter().filter(|x| *x != g) { let n = x.clone(); self.act_plain(&gm, &format!("Przenieś do „{x}”"), on_tab(t, move |b, t| b.put_group(t, &n))); } self.act_plain(&gm, "Nowa grupa…", on_tab(t, |b, t| b.group_dialog(Some(t))));
        if !g.is_empty() { self.act_plain(&gm, "Usuń z grupy", on_tab(t, |b, t| b.put_group(t, ""))); }
        let wm = m.addMenu_s("Przenieś do przestrzeni"); wm.menuAction().setVisible(self.feature("workspaces")); let ws = t.ws.borrow().clone(); for w in self.workspaces().into_iter().filter(|w| *w != ws) { let n = w.clone(); self.act_plain(&wm, &w, on_tab(t, move |b, t| b.move_to_ws(t, &n))); }
        self.act_plain(&wm, "Nowa przestrzeń…", on_tab(t, |b, t| b.move_new_ws(t))); self.act_plain(&m, "Otwórz w kontenerze…", on_tab(t, |b, t| b.container_menu(&QCursor::pos(), Some(t)))); self.split_menu(&m, t);
        if self.feature("later_tabs") { let l = m.addMenu_Icon_s(&glyph("moon"), "Odłóż na później"); l.setEnabled((t.main().is_some() && !t.on_home()) || !t.pending.borrow().is_empty()); self.later_when(&l, false, Some(t)); }
        self.act_plain(&m, "Uśpij teraz", on_tab(t, |b, t| b.sleep_now(t))).setEnabled(!self.is_cur(t) && t.web().is_some() && !t.asleep.get()); if let Some(v) = t.web().filter(|_| !t.on_home()) { send_to_device_menu(&m, &v.url(), &t.title_text()); }
        m.addSeparator(); self.act_plain(&m, "Zamknij kartę", on_tab(t, |b, t| b.close_tab(t, true))); m.exec_Point(at); m.deleteLater();
    }
    fn split_menu(&self, m: &QMenu, t: &Tab) {
        let s = m.addMenu_Icon_s(&glyph("split"), "Podziel ekran"); if t.main().is_none() || !t.pending.borrow().is_empty() { s.setEnabled(false); } if t.split().is_none() { self.act_plain(&s, "Wybierz stronę…", on_tab(t, |b, t| { b.activate(t); t.split_with("", None); })); }
        let c = self.split_candidates(t); if !c.is_empty() { s.addSeparator(); }
        let cand = |m: &QMenu, f: fn(&Browser, &Tab, &Tab)| for (o, url) in &c { let w = o.weak(); let n = o.title_text(); self.act_icon(m, &tab_icon(o.icon().as_ref(), None, false), &cut(if n.is_empty() { url } else { &n }, 40), on_tab(t, move |b, t| if let Some(o) = w.up().filter(|o| b.has(o)) { f(b, t, &o); })); };
        cand(&s, |b, t, o| b.split_with_tab(t, o)); let sides = t.sides(); let Some(last) = sides.last() else { return };
        if sides.len() < Tab::MAX_SIDES { let a = s.addMenu_Icon_s(&glyph("plus"), "Dodaj trzecią stronę"); self.act_plain(&a, "Wybierz stronę…", on_tab(t, |b, t| { b.activate(t); t.add_side(""); })); if !c.is_empty() { a.addSeparator(); } cand(&a, |b, t, o| b.add_tab_as_side(t, o)); }
        s.addSeparator(); self.act_icon(&s, &glyph("swap"), "Zamień strony miejscami", on_tab(t, |_, t| t.swap_split(None))); self.act_icon(&s, &glyph("splitv"), "Układ pionowy / poziomy", on_tab(t, |_, t| t.turn_split()));
        let y = s.addAction_Icon_s(&glyph("scrollsync"), "Przewijaj strony razem"); y.setCheckable(true); y.setChecked(t.scroll_sync.get()); let w = t.weak(); y.on_toggled(move |on| if let Some(t) = w.up() { t.set_scroll_sync(on); }); self.act_icon(&s, &glyph("layouts"), "Zapisz ten układ…", on_tab(t, |b, t| b.save_layout(Some(t))));
        let nm = if sides.len() > 2 { "trzecią" } else { "drugą" }; if last.view().is_some() { self.act_icon(&s, &glyph("external"), &format!("Odłącz {nm} stronę do karty"), on_tab(t, |_, t| if let Some(l) = t.sides().last() { t.detach_side(l); })); }
        self.act_icon(&s, &glyph("close"), &format!("Zamknij {nm} stronę"), on_tab(t, |_, t| t.unsplit()));
    }
    pub fn bar_menu(&self, p: &QPoint) { if let Some(t) = self.tab(self.bar().tabAt(p)) { self.tab_menu(&t, &self.bar().mapToGlobal(p)); } }
    /// Ctrl+\: włącza podział (wybór drugiej strony); ponownie – druga strona wraca do osobnej karty (nic nie ginie).
    pub fn split_current(&self) {
        let Some(t) = self.cur() else { return }; if let Some(s) = t.sides().last() { if s.view().is_some() { t.detach_side(s) } else { t.close_side(s) } } else if t.main().is_some() && !t.on_home() { t.split_with("", None); }
    }
    pub fn split_with_tab(&self, t: &Tab, o: &Tab) { self.activate(t); if t.split().is_none() { t.split_with("", None); } let s = t.sides(); if s.len() > 1 { t.adopt_tab(s[1..].iter().find(|s| s.view().is_none()).unwrap_or(&s[1]), o); } }   // pusta strona podziału, jeśli jest – inaczej druga
    /// Karta o jako kolejna (trzecia) strona podziału karty t.
    pub fn add_tab_as_side(&self, t: &Tab, o: &Tab) {
        self.activate(t); let Some(s) = (!t.sides().is_empty()).then(|| t.add_side("")).flatten() else { return self.split_with_tab(t, o) }; t.adopt_tab(&s, o); if self.has(o) && t.sides().contains(&s) && s.view().is_none() { t.close_side(&s); }   // nie udało się – bez pustej strony
    }
    /// Karty, które można dołożyć do podziału: z bieżącej przestrzeni, ze stroną i bez własnego podziału.
    pub fn split_candidates(&self, tab: &Tab) -> Vec<(Tab, String)> { self.tabs().into_iter().filter(|o| o != tab && o.split().is_none() && o.pending_split.borrow().is_none() && self.in_view(o)).map(|o| { let u = o.page_url(); (o, u) }).filter(|x| !x.1.is_empty()).collect() }
    pub fn focus_changed(&self, new: &QWidget) { let Some(t) = self.cur() else { return }; if new.is_null() { return; } if let Some(s) = t.sides().iter().find(|s| s.w.isAncestorOf(*new)) { t.set_active_side(s); } }

    // --- profile: osobne Luny (praca / dom) – każdy w swoim oknie i procesie ---
    pub fn profiles_menu(&self, m: &QMenu) {
        drop_submenus(m); m.clear(); let cur = &paths().profile[..]; let all = list_profiles();
        for n in &all { let l = main_name(n); if n == cur { m.addAction_Icon_s(&profile_icon(n), &format!("{l}  (to okno)")).setEnabled(false); } else { let x = n.clone(); self.act_icon(m, &profile_icon(n), &format!("Otwórz profil „{l}”"), move |b| b.switch_profile(&x)); } }
        m.addSeparator(); self.act(m, "plus", "Nowy profil…", "", true, |b| b.new_profile()); let o: Vec<String> = all.into_iter().filter(|n| !n.is_empty() && n != cur).collect();
        if !o.is_empty() { let d = m.addMenu_Icon_s(&glyph("trash"), "Usuń profil"); for n in o { let x = n.clone(); self.act_icon(&d, &profile_icon(&n), &n, move |b| b.delete_profile(&x)); } }
    }
    pub fn switch_profile(&self, name: &str) {
        let (l, n) = (profile_lock(name), main_name(name)); if name != paths().profile && !l.tryLock_i(0) { return self.notice().info(&format!("Profil „{n}” jest już otwarty w innym oknie."), 5000, "window"); }
        l.unlock(); open_profile(name); self.notice().info(&format!("Otwieram profil „{n}” w nowym oknie…"), 4000, "window");
    }
    fn save_meta(&self, m: Dict) -> std::io::Result<()> { write_text(&paths().profiles_dir.join("profile.json"), &json_dumps(&m.into(), None)) }
    pub fn new_profile(&self) {
        let Some(n) = luna_prompt(self.w, "Nowy profil", "Nazwa profilu (np. Praca, Dom, Szkoła). Nowy profil ma własne kafelki, karty, hasła, historię i logowania – jak osobna przeglądarka.", "", "plus").filter(|n| !n.is_empty()) else { return };
        let n: String = n.chars().filter(|c| c.is_alphanumeric() || "_ -".contains(*c)).collect(); let n = cut(strip(&n), 40); let low = n.to_lowercase();
        if n.is_empty() || ["główny", "glowny"].contains(&&low[..]) || list_profiles().iter().any(|x| x.to_lowercase() == low) { return self.notice().info("Taki profil już istnieje albo nazwa jest niepoprawna.", 5000, "plus"); }
        let (meta, c) = (profile_meta(), txt::PROFILE_COLORS().l().strs()); let used: Vec<String> = meta.items().iter().map(|x| x.1.get("color").s()).collect(); let col = c.iter().find(|x| !used.contains(x)).unwrap_or(&c[meta.len() % c.len()]).clone(); meta.set(&n, dict! {"color" => col});
        if let Err(e) = std::fs::create_dir_all(paths().profiles_dir.join(&n)).and_then(|_| self.save_meta(meta)) { return self.notice().info(&format!("Nie udało się utworzyć profilu: {e}"), 6000, "plus"); }
        self.ui.prof.setVisible(true); open_profile(&n); self.notice().info(&format!("Utworzono profil „{n}” – otwiera się w nowym oknie z krótkim przewodnikiem."), 5000, "plus");
    }
    pub fn delete_profile(&self, n: &str) {
        if n.is_empty() || n == paths().profile || !list_profiles().iter().any(|x| x == n) { return; }
        if !luna_confirm(self.w, &format!("Usunąć profil „{n}”?"), "Wszystkie dane tego profilu – kafelki, karty, historia, hasła, zakładki i logowania do stron – zostaną usunięte z tego komputera. Nie da się tego cofnąć.", "Usuń profil", "trash") { return; }
        let l = profile_lock(n); if !l.tryLock_i(0) { return self.notice().info(&format!("Profil „{n}” jest otwarty – zamknij jego okno i spróbuj ponownie."), 6000, "trash"); } l.unlock(); drop(l); let meta = profile_meta(); meta.pop(n);
        if let Err(e) = std::fs::remove_dir_all(paths().profiles_dir.join(n)).and_then(|_| self.save_meta(meta)) { return self.notice().info(&format!("Nie udało się usunąć wszystkich plików profilu: {e}"), 6000, "trash"); }
        self.ui.prof.setVisible(!paths().profile.is_empty() || list_profiles().len() > 1); self.notice().info(&format!("Profil „{n}” został usunięty."), 4000, "trash");
    }

    // --- zapisane układy podziału („Praca: Gmail + Kalendarz + Notion”) – jedno kliknięcie otwiera wszystkie strony ---
    pub fn layouts(&self) -> Vec<Dict> { self.store.settings.get("layouts").l().iter().filter_map(|x| x.dict()).collect() }
    fn layout_of(&self, t: Option<&Tab>) -> Option<Dict> {
        let t = t?; let sp = t.split()?; let u: Vec<String> = t.sides().iter().filter_map(|s| s.view()).map(|v| v.url()).filter(|u| ["http://", "https://", "file:"].iter().any(|p| u.starts_with(p))).collect(); if u.len() < 2 { return None; }
        Some(dict! {"urls" => u, "v" => sp.orientation() == Qt::Orientation::Vertical, "sizes" => sp.sizes(), "sync" => t.scroll_sync.get()})
    }
    pub fn save_layout(&self, t: Option<&Tab>) {
        let Some(l) = self.layout_of(t.or(self.cur().as_ref())) else { return self.notice().info("Najpierw podziel ekran na 2 albo 3 strony – wtedy można zapisać układ.", 5000, "layouts") };
        let names: Vec<String> = l.get("urls").l().strs().iter().map(|u| { let h = host_of(u).split('.').next().unwrap_or("").to_lowercase(); upper_first(&h) }).collect();
        let Some(n) = luna_prompt(self.w, "Zapisz układ podziału", "Nazwa układu (pojawi się w menu i w palecie Ctrl+K):", &names.join(" + "), "layouts").filter(|n| !n.is_empty()) else { return };
        let mut v = self.layouts(); v.retain(|x| x.get("name") != n[..]); l.set("name", &n[..]); v.push(l); self.store.settings.set("layouts", v); self.store.save_settings(); self.notice().info(&format!("Zapisano układ „{n}” – znajdziesz go w menu: Karty i okna → Układy podziału."), 5000, "layouts");
    }
    /// Otwiera zapisany układ: na ekranie głównym bieżącej karty albo w nowej karcie.
    pub fn open_layout(&self, l: &Dict) {
        let u: Vec<String> = l.get("urls").l().iter().filter_map(|x| x.str().map(str::to_owned)).take(Tab::MAX_SIDES).collect(); if u.is_empty() { return; }
        let t = self.cur().filter(|t| (t.main().is_none() || t.on_home()) && t.sides().is_empty() && t.pending.borrow().is_empty()).unwrap_or_else(|| self.new_tab_here()); self.activate(&t); t.go(&u[0]); if u.len() < 2 { return; }
        t.split_with(&u[1], Some(l.get("v").truthy())); for x in &u[2..] { t.add_side(x); } let sz = l.get("sizes").l();
        if t.split().is_some() && sz.len() == t.sides().len() && sz.iter().all(|x| x.int().is_some()) { let (w, z) = (t.weak(), sz.iter().map(|x| x.i()).collect::<Vec<_>>()); single_shot(0, move || if let Some(s) = w.up().filter(Tab::exists).and_then(|t| t.split()) { s.set_sizes(&z); }); }
        if let Some(s) = t.sides().first() { t.set_active_side(s); } if l.get("sync").truthy() { t.set_scroll_sync(true); }
    }
    pub fn layouts_menu(&self, m: &QMenu) {
        drop_submenus(m); m.clear(); let l = self.layouts(); let name = |x: &Dict| x.get("name").s_or("Układ");
        for x in &l { let h: Vec<String> = x.get("urls").l().strs().iter().map(|u| host_of(u)).collect(); let y = x.clone(); self.act(m, "layouts", &name(x), "", true, move |b| b.open_layout(&y)).setToolTip(&h.join(", ")); } if l.is_empty() { m.addAction("Brak zapisanych układów").setEnabled(false); }
        m.addSeparator(); self.act(m, "save", "Zapisz bieżący układ…", "", self.layout_of(self.cur().as_ref()).is_some(), |b| b.save_layout(None)); if l.is_empty() { return; } let d = m.addMenu_Icon_s(&glyph("trash"), "Usuń układ");
        for x in &l { let n = x.get("name"); self.act_plain(&d, &name(x), move |b| { let mut v = b.layouts(); v.retain(|x| x.get("name") != n); b.store.settings.set("layouts", v); b.store.save_settings(); }); }
    }
}
/// `secrets.token_hex(3)`
fn random_hex() -> String { luna_secure::util::random::<3>().iter().map(|b| format!("{b:02x}")).collect() }
