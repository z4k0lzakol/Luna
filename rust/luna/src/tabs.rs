//! Karty na pasku: tworzenie, zamykanie i przywracanie, przypinanie, przeciąganie, podgląd, usypianie, sesja.
use crate::prelude::*;
use {QWebEnginePageE::LifecycleState as Life, Qt::WidgetAttribute as Wa};

/// Ile zamkniętych kart czeka uśpionych na przywrócenie.
const CLOSED_MAX: usize = 10;
const PAUSE_VIDEO_JS: &str = "document.querySelectorAll('video').forEach(v => { if (!v.paused && document.pictureInPictureElement !== v) v.pause(); })";

impl Browser {
    pub fn new_tab(&self, o: NewTab) -> Tab {
        let c = if self.private { PRIVATE.into() } else if self.containers().iter().any(|c| c.get("id") == o.container[..]) { o.container } else { String::new() }; let ws = o.ws.filter(|w| !w.is_empty()).unwrap_or_else(|| self.ws());
        let t = Tab::new(&self.store, self.tb(), &ws, &o.group, &c); self.ui.stack.addWidget(t.w); let i = self.bar().addTab(&cut(if o.title.is_empty() { HOME_TAB } else { &o.title }, 26)); self.close_btn(&t, true);
        if !o.lazy_url.is_empty() { *t.pending.borrow_mut() = o.lazy_url; *t.title.borrow_mut() = o.title; }   // przywrócona karta: strona wczyta się dopiero po wejściu na kartę
        self.decorate(&t); if o.activate { self.bar().setCurrentIndex(i); self.warm_tab(); } self.refresh_close_icons(); self.tabs_changed(); t
    }
    /// Ekran główny następnej karty powstaje w wolnej chwili, więc sama karta otwiera się bez zacięcia.
    pub fn warm_tab(&self) { self.later(900, |b| if !b.private && !b.s.closing.get() && b.w.isVisible() { let s = b.ui.stack; luna_home::HomePage::prepare(&b.store, &b.w, s.width(), s.height()); }); }
    pub fn new_tab_here(&self) -> Tab { self.new_tab(NewTab { activate: true, ..NewTab::default() }) }
    fn close_btn(&self, t: &Tab, on: bool) {
        let i = self.nr(t); if i < 0 { return; } let mut holder = QWidget::null();
        if on {   // Qt stawia przycisk przy samej krawędzi karty – opakowanie z marginesem przesuwa krzyżyk do środka zaokrąglonego końca
            holder = QWidget::new(); holder.setObjectName(b"clear"); holder.setFixedSize_i_i(TabBar::CLOSE_W, 18); holder.setAttribute_WidgetAttribute_b(Wa::WA_TranslucentBackground, true);
            let b = QToolButton::new_Widget(holder); b.setObjectName(b"tabclose"); b.setFixedSize_i_i(18, 18); b.setIconSize(&QSize::new_i_i(12, 12)); b.move_i_i(0, 0); b.setIcon(&glyph_c("close", "#8c8c8c")); hand(&b); b.setToolTip("Zamknij kartę");
            let (me, t) = (self, t.weak()); b.on_clicked(bind!(me, |_c| if let Some(t) = t.up() { me.close_tab(&t, true); }));
        }
        self.bar().setTabButton(i, QTabBarE::ButtonPosition::RightSide, holder);
    }
    /// Tytuł na pasku kart; przypięta karta pokazuje samą ikonę (tytuł w podpowiedzi).
    pub fn set_tab_text(&self, t: &Tab, s: &str) { let i = self.nr(t); if i >= 0 { let x = cut(s, 26); self.bar().setTabText(i, if t.pinned.get() { "" } else if x.is_empty() { "…" } else { &x }); } }
    // --- przypięte karty: sama ikona na początku paska, bez krzyżyka, kółko ich nie zamyka ---
    pub fn pin_tab(&self, t: &Tab, on: bool) {
        if t.pinned.get() == on || !self.has(t) { return; } t.pinned.set(on); let n = self.tabs().iter().filter(|x| x.pinned.get() && *x != t).count() as i64; self.bar().moveTab(self.nr(t), n);   // przypięte trzymają się lewej strony
        self.close_btn(t, !on); let s = t.title_text(); self.set_tab_text(t, if s.is_empty() { HOME_TAB } else { &s }); self.decorate(t); self.refresh_close_icons(); self.tabs_changed(); self.bar().updateGeometry(); self.bar().adjustSize();   // wąska karta – pasek od razu się zwęża
    }
    pub fn activate(&self, t: &Tab) {
        let i = self.nr(t); if i < 0 { return; } self.unveil(t); if !self.in_view(t) { let ws = t.ws.borrow().clone(); self.s.ws_last.borrow_mut().insert(ws.clone(), t.weak()); self.switch_ws(&ws); }   // karta z innej przestrzeni roboczej
        if self.bar().currentIndex() == i { t.wake(); self.decorate(t); } self.bar().setCurrentIndex(i);
    }
    pub fn close_tab(&self, t: &Tab, remember: bool) {
        if !self.has(t) { return; } if self.bar().count() <= 1 { self.w.close(); return; } let ws = t.ws.borrow().clone();
        if self.feature("workspaces") && self.tabs().iter().filter(|x| *x.ws.borrow() == ws).count() == 1 { self.new_tab(NewTab { ws: Some(ws), ..NewTab::default() }); }   // przestrzeń nie zostaje pusta
        let i = self.nr(t);
        if self.is_cur(t) {   // sąsiad z tego samego widoku – Qt wybrałby ukrytą kartę innej przestrzeni i ją wczytał
            let vis: Vec<i64> = (0..self.ui.stack.count()).filter(|j| *j != i && self.tab(*j).is_some_and(|x| self.in_view(&x))).collect(); if let Some(l) = vis.last() { self.bar().setCurrentIndex(*vis.iter().find(|j| **j > i).unwrap_or(l)); }
        }
        if remember { self.remember_closed(t, i); } self.drop_tab(t, i); self.ui.stack.setCurrentIndex(self.bar().currentIndex()); self.sync_address(); self.tabs_changed();
    }
    /// Najpierw stos – `currentChanged` paska trafia we właściwą kartę.
    pub fn drop_tab(&self, t: &Tab, i: i64) { self.ui.stack.removeWidget(t.w); self.bar().removeTab(i); t.w.deleteLater(); }

    // --- zamknięte karty: widok zostaje uśpiony (Discarded – bez RAM-u stron), więc wraca z historią wstecz/dalej ---
    fn remember_closed(&self, t: &Tab, index: i64) {
        let (url, split) = t.saved(); if url.is_empty() { return; }
        let v = if t.pending.borrow().is_empty() && t.main().is_some_and(|m| m.url() == url && m.w.history().count() > 0) { t.take_main() } else { None };   // bez historii: po przywróceniu wczyta się z adresu
        if let Some(v) = &v { v.set_owner(None); v.w.setParent(self.w); v.w.hide(); v.page.w.setLifecycleState(Life::Discarded); } let id = self.s.closed_n.get() + 1; self.s.closed_n.set(id);
        let c = Closed { id, view: v, url, title: t.title_text(), icon: t.icon(), ws: t.ws.borrow().clone(), group: t.group.borrow().clone(), container: t.container.borrow().clone(), index, pinned: t.pinned.get(), split }; self.s.closed.borrow_mut().push(c);
        loop { let old = { let mut l = self.s.closed.borrow_mut(); if l.len() <= CLOSED_MAX { break; } l.remove(0) }; if let Some(v) = old.view { v.w.deleteLater(); } }
    }
    pub fn restore_closed(&self, i: Option<usize>) {
        let d = { let mut l = self.s.closed.borrow_mut(); if l.is_empty() { return; } let k = i.unwrap_or(l.len() - 1); if k >= l.len() { return; } l.remove(k) }; let ws = if self.workspaces().contains(&d.ws) { d.ws } else { self.ws() };
        let t = self.new_tab(NewTab { container: d.container, ws: Some(ws.clone()), group: d.group, ..NewTab::default() }); self.bar().moveTab(self.nr(&t), d.index.min(self.bar().count() - 1).max(0));
        match d.view.filter(|v| v.exists()) { Some(v) => { v.w.setParent(Nil); v.page.w.setLifecycleState(Life::Active); t.adopt_view(&v); v.w.show(); } None => t.go(&d.url) }
        if let Some(s) = d.split { t.apply_split(&s.into()); } if d.pinned { self.pin_tab(&t, true); } if ws != self.ws() { self.switch_ws(&ws); } self.activate(&t);
    }

    // --- przeciąganie kart: na stronę (podział ekranu) albo na ikonę przestrzeni roboczej ---
    /// Karta przeciągana w tej chwili (`_dragging`).
    pub fn dragged(&self) -> Option<Tab> { self.s.dragging.borrow().as_ref().and_then(|w| w.up()).filter(Tab::exists) }
    pub fn drag_tab_out(&self, i: i64) {
        let Some(t) = self.tab(i).filter(|_| self.feature("tab_drag_split")) else { return }; *self.s.dragging.borrow_mut() = Some(t.weak());
        let back = self.s.before_last.borrow().up().filter(|b| *b != t && self.has(b) && self.in_view(b)); if let Some(b) = back { self.activate(&b); }   // wciśnięcie aktywowało przeciąganą kartę – wracamy na poprzednią, to ją dzielimy
        let md = QMimeData::new(); md.setData(TAB_MIME, &tab_key(&t)); let d = QDrag::new(self.bar()); d.setMimeData(md); let th = t.thumb.borrow().clone();
        let (pm, hot) = tab_ghost(&SplitDropOverlay::title(Some(&t)), &tab_icon(t.icon().as_ref(), None, false), th.as_ref(), dpr(&self.w).max(1.0)); d.setPixmap(&pm); d.setHotSpot(&hot);
        let old = self.s.overlay.borrow().up(); let ov = old.unwrap_or_else(|| { let o = SplitDropOverlay::new(self.tb()); *self.s.overlay.borrow_mut() = o.weak(); o });
        ov.start(self.cur().as_ref(), &t); ui_sound("pick", 1.0, 0); d.exec_DropAction(Qt::DropAction::MoveAction); ov.stop(); self.later(50, |b| { let old = b.s.dragging.take(); drop(old); });   // po obsłudze upuszczenia
    }
    /// Karta t upuszczona na połowę ekranu karty `a` (0 – lewa/górna, 1 – prawa/dolna).
    pub fn split_drop(&self, a: &Tab, t: &Tab, zone: i64, vert: bool) {
        if a == t || !self.has(a) || !self.has(t) { return; } let s = a.sides(); if !s.is_empty() { return match s.get(zone.max(0) as usize) { Some(x) => a.adopt_tab(x, t), None => self.add_tab_as_side(a, t) }; }   // poza stronami: „dodaj jako trzecią stronę”
        a.split_with("", Some(vert)); let Some(x) = a.sides().get(1).cloned() else { return }; a.adopt_tab(&x, t); if self.has(t) { if let Some(x) = a.sides().get(1) { a.close_side(x); } return; } if zone == 0 { a.swap_split(None); }   // nie udało się przenieść – bez pustej połowy
    }
    /// Karta upuszczona na stronę: podział ekranu z tą stroną (przy podziale – na wskazaną stronę).
    pub fn drop_tab_on_view(&self, v: &WebView, t: Option<Tab>) {
        let (Some(t), Some(a)) = (t.or_else(|| self.dragged()), owner_tab(v)) else { return }; if a == t || !self.has(&a) || !self.has(&t) { return; } let s = a.sides();
        let side = if s.is_empty() { a.split_with("", None); a.sides().get(1).cloned() } else { s.iter().find(|x| x.view().as_ref() == Some(v)).or(s.get(1)).cloned() }; if let Some(x) = side { a.adopt_tab(&x, &t); }
    }
    pub fn drop_tab_on_ws(&self, data: &[u8]) {
        let Some(t) = tab_from_data(self, data).or_else(|| self.dragged()).filter(|t| self.has(t)) else { return }; let m = QMenu::new_Widget(self.w); m.addAction("Przenieś kartę do przestrzeni:").setEnabled(false); let cur = t.ws.borrow().clone();
        for w in self.workspaces().into_iter().filter(|w| *w != cur) { let (t, n) = (t.weak(), w.clone()); self.act_icon(&m, &glyph("layers"), &w, move |b| if let Some(t) = t.up() { b.move_to_ws(&t, &n); }); }
        let t = t.weak(); self.act_icon(&m, &glyph("plus"), "Nowa przestrzeń…", move |b| if let Some(t) = t.up() { b.move_new_ws(&t); }); m.exec_Point(&QCursor::pos()); m.deleteLater();
    }
    pub fn task_manager(&self) { TaskManager::new(&self.br()).exec(); }

    // --- tryb kompaktowy: pasek adresu i narzędzi schowany, wraca po najechaniu na pasek kart ---
    pub fn toggle_compact(&self) { self.set_compact(!self.store.settings.get("compact").truthy()); }
    pub fn set_compact(&self, on: bool) {
        self.store.settings.set("compact", on); self.store.save_soon(); self.ui.tool.setVisible(!on); if on { self.notice().info("Tryb kompaktowy: pasek adresu pojawia się po najechaniu na karty (Ctrl+L, Ctrl+Shift+F – wyłącz).", 4000, "eye"); }
    }
    pub fn reveal_toolbar(&self) { if self.store.settings.get("compact").truthy() { self.ui.tool.show(); if let Some(h) = self.parts().hover.up() { h.hide_later(); } } }

    // --- podgląd karty po najechaniu ---
    pub fn tab_hover(&self, i: i64) {
        let old = self.s.preview.borrow().clone(); let Some(t) = self.tab(i).filter(|_| self.feature("tab_preview")) else { if let Some(p) = old { p.w.hide(); } return };
        let p = old.unwrap_or_else(|| { let p = TabPreview::new(); *self.s.preview.borrow_mut() = Some(p.clone()); p }); let url = t.page_url(); let title = Some(t.title_text()).filter(|s| !s.is_empty()).unwrap_or_else(|| if url.is_empty() { "Ekran główny".into() } else { url.clone() });
        let b = self.bar(); let info: Vec<String> = std::iter::once(host_of(&url)).chain(b.tabToolTip(i).split('\n').skip(1).map(str::to_owned)).collect(); let r = b.tabRect(i);   // grupa, kontener, podział, uśpienie
        p.show_for(Some(&t).filter(|t| !self.is_cur(t)), &title, &info, &b.mapToGlobal(&QPoint::new_i_i(r.left(), r.bottom() + 6)));
    }
    /// Miniatura do podglądu – jedno zdjęcie strony w chwili jej opuszczania (bez pracy w tle).
    fn snap(&self, t: &Tab, shot: Option<QPixmap>) {
        let Some(w) = t.web_widget().filter(|w| !t.on_home() && w.isVisible()) else { return };
        let pm = match shot { Some(s) => { let (d, o) = (s.devicePixelRatio(), w.mapTo(self.ui.bg.w, &QPoint::new_i_i(0, 0))); let k = |x: i64| (x as f64 * d).round() as i64; s.copy_i_i_i_i(k(o.x()), k(o.y()), k(w.width()), k(w.height())) } None => w.grab() }; if pm.isNull() || pm.width() <= 40 { return; }
        let t = t.weak(); self.later(420, move |_| if let Some(t) = t.up().filter(|t| t.exists()) {   // zmniejszanie dopiero po przejściu między kartami
            let s = pm.scaledToWidth_i_TransformationMode(260, Qt::TransformationMode::SmoothTransformation); *t.thumb.borrow_mut() = Some(s.copy_i_i_i_i(0, 0, 260, s.height().min(160)));
        });
    }
    pub fn on_tab_changed(&self, i: i64) {
        let prev = self.s.prev.borrow().as_ref().and_then(|w| w.up()).filter(|p| self.has(p)); let old = self.s.preview.borrow().clone(); if let Some(p) = old { p.w.hide(); }
        if let Some(p) = &prev { p.last_active.set(now()); if self.saving() && self.tab(i).is_some_and(|t| t != *p) { for v in p.views() { safe_js(&v.w, PAUSE_VIDEO_JS); } } }   // na baterii film w opuszczonej karcie się zatrzymuje
        let cross = match (&prev, self.tab(i)) { (Some(p), Some(t)) => p.on_home() != (t.on_home() && t.pending.borrow().is_empty()), _ => false }; let shot = if cross { self.view_change_shot(false) } else { None }; if let Some(p) = &prev { self.snap(p, shot); }
        if let Some(t) = self.tab(i) {
            self.ui.stack.setCurrentIndex(i); if prev.as_ref() != Some(&t) { *self.s.before_last.borrow_mut() = prev.as_ref().map_or_else(W::none, |p| p.weak()); } *self.s.prev.borrow_mut() = Some(t.weak());
            if t.asleep.get() || !t.pending.borrow().is_empty() { t.wake(); self.decorate(&t); } t.last_active.set(now());
        }
        if self.parts.get().is_none() { return; } if cross { self.view_change(true); } self.sync_address(); self.refresh_close_icons(); self.update_sidebars_soon(); self.slot.hide(); self.tabs_changed(); if let Some(v) = self.web() { self.offer_drafts(&v); } let ai = self.ai(); if ai.w.isVisible() { ai.update_ctx(); }
    }
    pub fn on_tab_moved(&self, a: i64, z: i64) { let s = self.ui.stack; let w = s.widget(a); s.removeWidget(w); s.insertWidget(z, w); s.setCurrentIndex(self.bar().currentIndex()); self.tabs_changed(); }
    pub fn decorate(&self, t: &Tab) {
        let i = self.nr(t); if i < 0 { return; } let sleep = t.asleep.get() || !t.pending.borrow().is_empty(); let c = t.container.borrow().clone(); self.bar().setTabIcon(i, &tab_icon(t.icon().as_ref(), self.container_color(&c).as_deref(), sleep));   // jak w filmie: każda karta ma ikonę
        let mut tip = t.title_text(); if tip.is_empty() { tip = "Ekran główny".into(); } let g = t.group.borrow().clone(); if !g.is_empty() { tip += &format!("\nGrupa: {g}"); } if !c.is_empty() { tip += &format!("\nKontener: {}", self.container_name(&c)); }
        let o: Vec<String> = t.sides().iter().skip(1).filter_map(|s| s.view()).map(|v| { let s = v.w.title(); if s.is_empty() { host_of(&v.url()) } else { s } }).collect(); if !o.is_empty() { tip += &format!("\nPodzielony ekran z: {}", o.join(", ")); }
        if sleep { tip += "\nUśpiona – wybudzi się po kliknięciu"; } self.bar().setTabToolTip(i, &plain_tip(&tip));
    }
    pub fn tabs_changed(&self) { self.ui.tabs_t.start_i(30); }
    /// Pokazuje tylko karty bieżącej przestrzeni roboczej, odświeża pionowy panel i zapisuje sesję.
    pub fn apply_tabs(&self) {
        let all = self.tabs(); for (i, t) in all.iter().enumerate() { self.bar().setTabVisible(i as i64, self.in_view(t)); } let ws = self.ws(); let mut c = self.cur();
        if let Some(x) = &c && !self.in_view(x) {
            let mine: Vec<&Tab> = all.iter().filter(|t| self.in_view(t)).collect(); let last = self.s.ws_last.borrow().get(&ws).and_then(|w| w.up()); let Some(t) = last.filter(|l| mine.contains(&l)).or_else(|| mine.first().map(|t| (*t).clone())) else { self.new_tab_here(); return };
            self.activate(&t); c = Some(t);
        }
        if let Some(c) = &c { let k = c.ws.borrow().clone(); self.s.ws_last.borrow_mut().insert(k, c.weak()); }
        if self.panel().w.isVisible() { self.panel().rebuild(); if self.ui.tab_popup.isVisible() && self.cur() != self.s.popup_from.borrow().up() { self.ui.tab_popup.hide(); } }   // wybrano kartę z listy – zamknij
        self.ui.ws_btn.setToolTip(&format!("Przestrzeń robocza: {ws}")); if self.primary { self.store.settings.set("session", self.session_data()); self.store.save_soon(); }   // karty z prywatnego okna nie mogą trafić na dysk
    }
    pub fn cycle_tab(&self, d: i64) {
        let b = self.bar(); let vis: Vec<i64> = (0..b.count()).filter(|i| b.isTabVisible(*i)).collect(); if vis.len() < 2 { return; } let k = vis.iter().position(|i| *i == b.currentIndex()).unwrap_or(0) as i64; b.setCurrentIndex(vis[(k + d).rem_euclid(vis.len() as i64) as usize]);
    }

    // --- oszczędzanie baterii i usypianie kart (minutowy zegar) ---
    pub fn saving(&self) -> bool { self.s.on_batt.get() && self.feature("battery_saver") && has_battery() }
    fn check_power(&self) {
        if !has_battery() { return; } let b = !power_status().1; if b == self.s.on_batt.replace(b) { return; }
        if b && self.feature("battery_saver") && self.w.isActiveWindow() { self.notice().info("Zasilanie z baterii: karty usypiają się po 5 minutach, a filmy w tle są zatrzymywane.", 6000, "key"); }
    }
    /// Usypia karty nieużywane dłużej niż ustawiony czas (nie: bieżącą, grającą dźwięk ani ładującą się).
    pub fn sleep_tick(&self) {
        self.check_power(); self.later_check(); self.privacy_check(); let save = self.saving(); if !self.feature("sleep_tabs") && !save { return; } let s = self.store.settings.get("sleep_after"); let mut limit = py_to_int(&s).unwrap_or(15) * 60;
        if save { limit = limit.min(5 * 60); } if low_memory() { limit = limit.min(2 * 60); }   // mało wolnej pamięci RAM: usypiaj wcześniej
        let mut all = self.tabs(); all.sort_by(|a, b| a.last_active.get().total_cmp(&b.last_active.get())); let (n, mut ch) = (now(), false);   // najdawniej używane najpierw
        for t in all { if !self.is_cur(&t) && !t.asleep.get() && t.main().is_some() && n - t.last_active.get() > limit as f64 { t.sleep(); if t.asleep.get() { ch = true; self.decorate(&t); } } } if ch { self.tabs_changed(); }
    }
    pub fn sleep_now(&self, t: &Tab) { if !self.is_cur(t) { t.sleep(); self.decorate(t); self.tabs_changed(); } }

    // --- sesja (karty, grupy, przestrzenie i kontenery po ponownym uruchomieniu) ---
    pub fn session_data(&self) -> Dict {
        let l = List::new();
        for t in self.tabs() {
            let (url, sp) = t.saved(); let title = if url.is_empty() { String::new() } else { t.title_text() }; let d = dict! {"url" => url, "title" => title, "ws" => t.ws.borrow().clone(), "group" => t.group.borrow().clone(), "container" => t.container.borrow().clone()};
            if let Some(s) = sp { d.set("split", s); } if t.pinned.get() { d.set("pinned", true); } l.push(d);
        }
        dict! {"tabs" => l, "current" => self.ui.stack.currentIndex()}
    }
    /// `session`: zapisana sesja do odtworzenia (np. po awarii); None – ta z ustawień, gdy włączone przywracanie.
    pub fn restore_session(&self, session: Option<&Dict>) {
        let s = match session { Some(s) => s.clone(), None if self.feature("restore_tabs") => self.store.settings.get("session").d(), None => Dict::new() }; let tabs: Vec<Dict> = s.get("tabs").l().iter().filter_map(|d| d.dict()).collect();
        if tabs.is_empty() { if session.is_none() { self.new_tab_here(); } return; } let (known, mut made) = (self.workspaces(), vec![]);
        for d in tabs {
            let g = |k: &str| d.get(k).s(); let ws = Some(g("ws")).filter(|w| known.contains(w)).unwrap_or_else(|| known[0].clone()); let t = self.new_tab(NewTab { container: g("container"), ws: Some(ws), group: g("group"), title: g("title"), lazy_url: g("url"), activate: false });
            if d.get("url").truthy() && let Some(p) = d.get("split").dict() { *t.pending_split.borrow_mut() = Some(p); } if d.get("pinned").truthy() { self.pin_tab(&t, true); } made.push(t);
        }
        let t = usize::try_from(s.get("current").i()).ok().and_then(|i| made.get(i)).unwrap_or(&made[0]).clone(); let ws = t.ws.borrow().clone(); *self.s.ws.borrow_mut() = ws.clone(); self.store.settings.set("ws_current", ws);   // nie po numerze – przypięte karty zmieniają miejsce
        self.activate(&t); if !t.pending.borrow().is_empty() { t.wake(); self.decorate(&t); }
    }
}
