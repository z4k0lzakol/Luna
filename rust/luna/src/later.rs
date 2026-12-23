//! Karty odłożone na później, notatki do stron, miniatury do historii, tygodniowy raport prywatności.
use crate::prelude::*;

impl Browser {
    pub fn later_items(&self) -> Vec<Dict> { self.store.settings.get("later_tabs").l().iter().filter_map(|d| d.dict()).filter(|d| d.get("url").truthy()).collect() }
    fn set_later(&self, v: Vec<Dict>) { self.store.settings.set("later_tabs", v); self.store.save_soon(); }
    /// Pozycje „Za godzinę”, „Dziś wieczorem”… w menu.
    pub fn later_when(&self, m: &QMenu, icon: bool, t: Option<&Tab>) {
        let me = self;
        for x in txt::LATER_WHEN().l().iter() {
            let (k, l) = (x.at(0).s(), x.at(1).s()); let a = if icon { m.addAction_Icon_s(&glyph("moon"), &l) } else { m.addAction(&l) }; let t = t.map(|t| t.weak());
            a.on_triggered(bind!(me, |_c| if let Some(t) = match &t { Some(t) => t.up(), None => me.cur() } { me.postpone_tab(&t, &k); }));
        }
    }
    pub fn drop_tab_later(&self, data: &[u8]) {
        let Some(t) = tab_from_data(self, data).or_else(|| self.dragged()).filter(|t| self.has(t) && self.feature("later_tabs")) else { return };
        let m = QMenu::new_Widget(self.w); m.addAction("Odłóż kartę na później:").setEnabled(false); self.later_when(&m, true, Some(&t)); m.exec_Point(&QCursor::pos()); m.deleteLater();
    }
    pub fn postpone_tab(&self, t: &Tab, when: &str) {
        if !self.has(t) { return; } if self.private { return self.notice().info("W oknie prywatnym nie można odkładać kart – adres zostałby zapisany.", 5000, "moon"); }   // lista „na później” jest zapisywana na dysku
        let pend = t.pending.borrow().clone(); let url = if !pend.is_empty() { pend } else if t.on_home() { String::new() } else { t.main().map(|v| v.url()).unwrap_or_default() };
        if !["http://", "https://", "file:"].iter().any(|p| url.starts_with(p)) { return self.notice().info("Na później można odłożyć tylko otwartą stronę.", 4000, "moon"); }
        let due = later_due(when, None); let title = Some(t.title_text()).filter(|x| !x.is_empty()).unwrap_or_else(|| url.clone()); let mut items = self.later_items(); items.retain(|d| d.get("url") != url[..]);
        items.push(dict! {"url" => &url[..], "title" => cut(&title, 120), "t" => now() as i64, "due" => due.unwrap_or(0)}); let n = items.len().saturating_sub(60); self.set_later(items.split_off(n));
        let (ws, g, c) = (t.ws.borrow().clone(), t.group.borrow().clone(), t.container.borrow().clone());
        if let Some(sp) = t.saved().1 {   // pozostałe strony podziału zostają jako osobne karty
            for u in std::iter::once(sp.get("url").s()).chain(sp.get("more").l().strs()) { self.new_tab(NewTab { container: c.clone(), ws: Some(ws.clone()), group: g.clone(), title: host_of(&u), lazy_url: u, activate: false }); }
        }
        if self.bar().count() <= 1 { self.new_tab_here(); } self.close_tab(t, false); ui_sound("pop1", 0.5, 0);
        let w = if due.is_some() { txt::LATER_WHEN().l().iter().find(|x| x.at(0) == when).map(|x| x.at(1).s().to_lowercase()).unwrap_or_default() } else { "bez przypomnienia".into() };
        self.notice().ask(&format!("Odłożono na później ({w}): {}", cut(&title, 50)), vec![("Cofnij".into(), self.act_fn(move |b| b.open_later(&url)), false), ("OK".into(), None, false)], "moon");
    }
    pub fn open_later(&self, url: &str) { let mut v = self.later_items(); v.retain(|d| d.get("url") != url); self.set_later(v); self.open_url_new_tab(url, ""); }
    /// Z palety: menu przy kursorze.
    pub fn later_menu_here(&self) { let m = QMenu::new_Widget(self.w); self.later_menu(&m); m.exec_Point(&QCursor::pos()); m.deleteLater(); }
    pub fn later_menu(&self, m: &QMenu) {
        drop_submenus(m); m.clear(); let om = m.addMenu_Icon_s(&glyph("moon"), "Odłóż tę kartę"); om.setEnabled(self.cur().is_some_and(|t| !t.pending.borrow().is_empty() || (t.main().is_some() && !t.on_home()))); self.later_when(&om, false, None);
        let mut items = self.later_items(); m.addSeparator(); if items.is_empty() { m.addAction("Pusto – przeciągnij kartę na logo Luny").setEnabled(false); return; } let n = items.len();
        let due = |d: &Dict| { let x = d.get("due").f(); if x == 0.0 { 1e12 } else { x } }; items.sort_by(|a, b| due(a).total_cmp(&due(b)));
        for d in items {
            let t = d.get("due").i(); let w = if t != 0 { let p = local_parts(UNIX_EPOCH + Duration::from_secs(t.max(0) as u64)); format!("{:02}.{:02} {:02}:{:02}", p[2], p[1], p[3], p[4]) } else { "bez przypomnienia".into() };
            let (title, u) = (d.get("title").s(), d.get("url").s()); let me = self; m.addAction_Icon_s(&mini_icon(&title, &u), &format!("{}  ·  {w}", cut(&title, 48))).on_triggered(bind!(me, |_c| me.open_later(&u)));
        }
        m.addSeparator(); if n > 1 { self.act(m, "tabs", &format!("Otwórz wszystkie ({n})"), "", true, |b| for d in b.later_items() { b.open_later(&d.get("url").s()); }); }
        self.act(m, "trash", "Wyczyść listę", "", true, |b| b.set_later(vec![]));
    }
    pub fn later_check(&self) {
        if !self.primary || !self.feature("later_tabs") || self.focusing() { return; } let (n, items) = (now(), self.later_items());
        let due: Vec<Dict> = items.iter().filter(|d| { let x = d.get("due").f(); x != 0.0 && x <= n && !d.get("told").truthy() }).cloned().collect(); if due.is_empty() { return; } for d in &due { d.set("told", true); }
        self.set_later(items); ui_sound("chime", 0.3, 0); let urls: Vec<String> = due.iter().map(|d| d.get("url").s()).collect(); let u2 = urls.clone();
        let t = if due.len() == 1 { format!("Wraca karta odłożona na później: {}", cut(&due[0].get("title").s(), 50)) } else { format!("Wracają karty odłożone na później: {}", due.len()) };
        self.notice().ask(&t, vec![("Otwórz".into(), self.act_fn(move |b| for u in &urls { b.open_later(u); }), true), ("Za godzinę".into(), self.act_fn(move |b| b.later_snooze(&u2)), false), ("Później".into(), None, false)], "moon");
    }
    fn later_snooze(&self, urls: &[String]) { let due = now() as i64 + 3600; for d in self.later_items() { if urls.contains(&d.get("url").s()) { d.set("due", due); d.set("told", false); } } self.store.save_soon(); }

    // --- notatki do stron ---
    pub fn page_note(&self, url: &str) -> String { if self.feature("page_notes") { self.store.settings.get("page_notes").get(&note_key(url)).s() } else { String::new() } }
    pub fn edit_page_note(&self) {
        let Some(v) = self.web().filter(|v| ["http", "https"].contains(&&v.w.url().scheme()[..])) else { return self.notice().info("Notatkę można dodać do strony internetowej.", 4000, "edit") }; let url = v.url(); let k = note_key(&url); if k.is_empty() { return; }
        let Some(t) = luna_prompt(self.w, "Notatka do strony", &format!("Pokaże się przy każdej wizycie na {}. Puste pole usuwa notatkę.", cut(&k, 60)), &self.page_note(&url), "edit") else { return };
        let n = self.store.settings.get("page_notes").d().copy(); let s = strip(&t); if s.is_empty() { n.pop(&k); } else { n.set(&k, cut(s, 500)); } self.store.settings.set("page_notes", n); self.store.save_soon(); *self.s.note_shown.borrow_mut() = None; self.show_page_note(&url);
    }
    pub fn show_page_note(&self, url: &str) {
        let (n, k) = (self.page_note(url), note_key(url)); if n.is_empty() || self.s.note_shown.borrow().as_ref() == Some(&k) { return; } *self.s.note_shown.borrow_mut() = Some(k);
        self.notice().ask(&format!("Twoja notatka: {n}"), vec![("Edytuj".into(), self.act_fn(|b| b.edit_page_note()), false), ("Ukryj".into(), None, false)], "edit");
    }

    // --- miniatury do historii ---
    pub fn save_thumb(&self, v: &WebView, url: &str) {
        if !v.exists() || !v.w.isVisible() || v.url() != url || v.w.width() < 200 { return; } let (p, dir) = (thumb_path(url), thumbs_dir());
        if std::fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() < 6 * 3600) { return; } let pm = v.w.grab(); if pm.isNull() { return; }
        let pm = pm.scaled_Size_AspectRatioMode_TransformationMode(&QSize::new_i_i(320, 200), Qt::AspectRatioMode::KeepAspectRatioByExpanding, Qt::TransformationMode::SmoothTransformation).copy_i_i_i_i(0, 0, 320, 200);
        if std::fs::create_dir_all(&dir).is_err() { return; } pm.save_s_s_i(&p.to_string_lossy(), "JPG", 72);
        if (now() * 1000.0) as i64 % 100 < 3 {   // sprzątanie: najwyżej 1500 miniatur
            let mut f: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "jpg")).filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect(); f.sort();
            for x in &f[..f.len().saturating_sub(1500)] { let _ = std::fs::remove_file(&x.1); }
        }
    }

    // --- tygodniowy raport prywatności ---
    pub fn privacy_check(&self) {
        let Some(sh) = crate::shield().filter(|_| self.primary) else { return }; let st = &self.store.settings; let (snaps, k) = (st.sub("shield_days"), iso(today()));
        if !snaps.has(&k) {   // stan licznika na początku dnia
            snaps.set(&k, sh.total.get()); let mut ks = snaps.keys(); ks.sort(); for o in &ks[..ks.len().saturating_sub(40)] { snaps.pop(o); } st.setdefault("privacy_report_at", now()); self.store.save_soon();
        }
        if !self.feature("privacy_report") || !self.feature("adblock") || self.focusing() || now() - st.get("privacy_report_at").f_or(now()) < 7.0 * 86400.0 { return; }
        if !self.cur().is_some_and(|t| t.on_home()) || self.notice().w.isVisible() { return; } let n = week_blocked(&self.store).0; st.set("privacy_report_at", now()); self.store.save_soon(); if n <= 0 { return; }
        self.notice().ask(&format!("Twój tydzień w Lunie: zablokowano {n} reklam i elementów śledzących (ok. {} mniej danych).", blocked_mb(n)), vec![("Szczegóły".into(), self.act_fn(|b| b.show_privacy_report()), false), ("OK".into(), None, true)], "shield");
    }
    pub fn report_problem(&self) { ProblemDialog::new(&self.br()).exec(); }
    pub fn show_privacy_report(&self) { PrivacyReportDialog::new(&self.br()).exec(); }
}
