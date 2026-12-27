//! Nawigacja, zakładki, zdarzenia stron, pasek adresu.
use crate::prelude::*;

impl Browser {
    pub fn nav(&self, what: &str) {
        let Some(t) = self.cur() else { return };
        if let Some(v) = self.web() { match what { "back" => v.w.back(), "forward" => v.page.w.triggerAction(QWebEnginePageE::WebAction::Forward), _ => v.w.reload() } }
        else if what == "forward" && t.web().is_some() { t.show_web(); if let Some(v) = t.main() { self.on_title(&t, &v.w.title()); self.on_icon(&t, &v.icon()); } self.sync_address(); }
    }
    pub fn go_home(&self) {
        let Some(t) = self.cur() else { return }; t.show_home(); t.title.borrow_mut().clear(); let old = t.icon.take(); drop(old); self.set_tab_text(&t, HOME_TAB); self.decorate(&t); self.tabs_changed(); self.ui.address.clear(); self.update_sidebars_soon();
    }
    pub fn submit(&self) { let s = strip(&self.ui.address.text()).to_owned(); self.ui.address.setModified(false); if !s.is_empty() && !self.ai_login_link(&s) && let Some(t) = self.cur() { self.trail_root(); t.go(&s); } }
    pub fn show_bookmarks(&self) { BookmarksDialog::new(&self.br()).exec(); }
    pub fn bookmark_current(&self) {
        let Some(v) = self.web() else { return }; let u = v.url(); if !u.starts_with("http://") && !u.starts_with("https://") { return; } let t = v.w.title(); let new = !Bookmarks::has(&u) && Bookmarks::add(&cut(&if t.is_empty() { host_of(&u) } else { t }, 120), &u, "Luna");   // zapisana zostaje, jaka była
        self.notice().ask(if new { "Dodano do zakładek (folder „Luna”)." } else { "Ta strona jest już w zakładkach." }, vec![("Menedżer zakładek".into(), self.act_fn(|b| b.show_bookmarks()), false), ("OK".into(), None, false)], "bookmark");
    }
    pub fn pin_current(&self) {
        let Some(v) = self.web() else { return }; let t = v.w.title(); let n = cut(&if t.is_empty() { host_of(&v.url()) } else { t }, 24); let Some(n) = get_text(&self.w, "Dodaj do ekranu głównego", "Nazwa:", &n, false).map(|s| strip(&s).to_owned()).filter(|s| !s.is_empty() && v.exists()) else { return };
        let (u, ic) = (v.url(), v.icon()); if !ic.isNull() { let pm = ic.pixmap_i_i(128, 128); if !pm.isNull() && std::fs::create_dir_all(icons_dir()).is_ok() { pm.save_s_s(&icon_path(&u).to_string_lossy(), "PNG"); icon_saved(); } }   // favicon już załadowany przez stronę – użyj go
        self.store.add(&n, &u, true);
    }

    // --- zdarzenia strony ---
    pub fn on_title(&self, t: &Tab, s: &str) { self.trail_later(t); *t.title.borrow_mut() = s.into(); if self.is_cur(t) && self.ai().w.isVisible() { self.ai().update_ctx(); } if self.has(t) { self.set_tab_text(t, s); self.decorate(t); } self.tabs_changed(); }
    pub fn on_icon(&self, t: &Tab, i: &QIcon) { let old = t.icon.replace(Some(i.clone())); drop(old); self.decorate(t); self.tabs_changed(); }
    pub fn on_load_started(&self, _t: &Tab, v: &WebView) {
        if self.reader_on(v) { set_attr(&v.w, "reader_on", false); if self.web().as_ref() == Some(v) { self.update_reader_btn(); } }   // nowa strona – nakładka czytania znika razem ze starą
        if let Some(s) = crate::shield() { s.reset(&v.url()); } self.mixer_left(v); self.consent_left(v);
    }
    pub fn on_loaded(&self, t: &Tab, ok: bool, v: &WebView) {
        if !v.exists() { return; } let cur = self.is_cur(t); let main = t.main().as_ref() == Some(v);
        if cur && t.web().as_ref() == Some(v) { self.update_shield(); self.update_page_bg(); if ok { self.offer_translation(v); } else if !self.ui.address.hasFocus() { self.sync_address(); } }   // strona błędu: adres zostaje widoczny (literówkę można poprawić)
        else if cur && !t.sides().is_empty() { self.update_page_bg(); }   // inna strona podziału – jej kolor ma swój panel boczny
        self.drafts_loaded(v, ok); self.tide_show(v, true); if !ok { return; } if main { self.recall_loaded(t, v); self.recall_later(v); } self.mixer_loaded(v); self.trail_later(t); if t.scroll_sync.get() && !t.sides().is_empty() { scroll_sync(&v.w, true); } let sch = v.w.url().scheme(); let web = sch == "http" || sch == "https";
        if web || sch == "file" {
            apply_highlights(v); self.apply_site_zoom(v); self.on_view_url(v, &v.w.url(), true); if !addresses().is_empty() { self.offer_address(v); }
            if web {
                self.check_phishing(v); if main && !self.private && self.feature("history_thumbs") { let (w, u) = (v.clone(), v.url()); self.later(1800, move |b| b.save_thumb(&w, &u)); }
                if main && cur { self.show_page_note(&v.url()); } if self.vault().is_some() { self.offer_totp(v); }
            }
        }
        self.autofill(v); let u = v.url(); if self.private || !u.starts_with("http") { return; } let n = v.w.title(); self.store.add_recent(&cut(&if n.is_empty() { host_of(&u) } else { n }, 40), &u);
    }
    pub fn on_url(&self, t: &Tab, u: &QUrl) {
        self.trail_later(t); if let Some(v) = t.main() { self.recall_later(&v); }
        if !self.is_cur(t) || t.on_home() || (self.ui.address.hasFocus() && self.ui.address.isModified()) { return; } self.ui.address.setText(&u.toString()); self.update_star();   // ktoś właśnie wpisuje adres – nie kasuj mu tekstu
    }
    pub fn sync_address(&self) {
        self.update_shield(); self.consent_chip(); let t = self.cur(); self.ui.address.setText(&t.as_ref().filter(|t| !t.on_home() && !t.side_empty()).and_then(|t| t.web()).map(|v| v.url()).unwrap_or_default()); self.update_star(); self.update_reader_btn();
        let (on, b) = (t.is_some_and(|t| !t.sides().is_empty()), self.ui.split); if V::from(b.property("on")) == V::Bool(on) { return; }   // podświetlona ikona = podział włączony
        b.setProperty("on", &on.into()); b.setIcon(&glyph_c("split", if on { "#ffffff" } else { "#c9c9c9" })); b.setToolTip(if on { "Zakończ podział ekranu (Ctrl+\\)" } else { "Podziel ekran (Ctrl+\\)" });
    }
}
