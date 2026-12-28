//! Okno widziane przez pozostałe pakiety (traity) i wypełnienie ich `Hooks`.
use crate::prelude::*;
use luna_widgets::{AudioTab, AudioView, WidgetBrowser};

type B = Browser;
fn tw(t: &QWidget) -> Option<Tab> { tab_of(t) }

impl HomeBrowser for Browser {
    fn window(&self) -> QWidget { *self.w } fn store(&self) -> Store { self.store.clone() } fn private(&self) -> bool { self.private } fn suggest(&self) -> &SuggestSlot { &self.slot }
    fn connect_early(&self) {   // po narysowaniu wpisanej litery; tylko w zwykłej karcie i tylko gdy podpowiedzi i tak pytają tę wyszukiwarkę
        let e = luna_base::current_engine(); if self.private || !txt::SUGGEST_URLS().d().has(&e) || !B::cur(self).is_some_and(|t| t.container.borrow().is_empty()) { return; }
        let w = *self.w; let u = txt::ENGINES().get(&e).s(); single_shot(30, move || if alive(w.0) { luna_page::connect_early(&w, &u); });
    }
    fn address(&self) -> QLineEdit { self.ui.address }
    fn tabs(&self) -> Vec<QWidget> { let s = self.ui.stack; (0..s.count()).map(|i| s.widget(i)).collect() } fn cur(&self) -> QWidget { self.ui.stack.currentWidget() }
    fn activate(&self, t: &QWidget) { if let Some(t) = tw(t) { B::activate(self, &t); } } fn go(&self, t: &QWidget, s: &str) { if let Some(t) = tw(t) { if self.ui.stack.currentWidget().0 == t.w.0 { self.trail_root(); } t.go(s); } }
    fn go_read(&self, t: &QWidget, e: &Dict) { if let Some(t) = tw(t) { self.open_read(&t, e); } }
    fn veiled(&self, t: &QWidget) -> bool { tw(t).is_some_and(|t| crate::curtain::veiled(&t)) } fn tab_web(&self, t: &QWidget) -> Option<(String, String)> { tw(t).filter(|t| !t.on_home() && !crate::curtain::veiled(t))?.web().map(|v| (v.w.title(), v.url())) }
    fn tab_info(&self, t: &QWidget) -> luna_home::TabInfo {
        let Some(t) = tw(t) else { return Default::default() }; let c = t.container.borrow().clone(); luna_home::TabInfo { title: t.title_text(), url: t.page_url(), ws: t.ws.borrow().clone(), group: t.group.borrow().clone(), icon: t.icon(), color: self.container_color(&c), asleep: t.asleep.get() || !t.pending.borrow().is_empty() }
    }
    fn find_page(&self) -> Option<QWebEnginePage> { self.web().map(|v| v.page.w) } fn ai_login_link(&self, s: &str) -> bool { B::ai_login_link(self, s) }
    fn ws(&self) -> String { B::ws(self) } fn workspaces(&self) -> Vec<String> { B::workspaces(self) } fn switch_ws(&self, n: &str) { B::switch_ws(self, n) }
    fn closed(&self) -> Vec<ClosedTab> { self.s.closed.borrow().iter().map(|c| ClosedTab { id: c.id, title: c.title.clone(), url: c.url.clone() }).collect() } fn restore_closed(&self, i: usize) { B::restore_closed(self, Some(i)) } fn open_read_later(&self, it: &Dict) { B::open_read_later(self, it, false) }
    fn palette_entries(&self) -> Vec<PaletteEntry> { B::palette_entries(self) } fn palette_go(&self, s: &str) { B::palette_go(self, s) }
}
impl PageBrowser for Browser {
    fn go_home(&self) { B::go_home(self) } fn open_url_new_tab(&self, u: &str, c: &str) { B::open_url_new_tab(self, u, c) } fn raise_window(&self) { self.w.raise_(); self.w.activateWindow(); }
    /// Strona otworzyła nowe okno (window.open, target=_blank): gotowy widok trafia do nowej karty obok.
    fn adopt_popup(&self, v: &WebView, o: &Rc<dyn TabOwner>) {
        let (c, g) = o.as_any().downcast_ref::<TabLink>().and_then(|l| l.0.up()).map(|t| (t.container.borrow().clone(), t.group.borrow().clone())).unwrap_or_default(); let from = o.as_any().downcast_ref::<TabLink>().and_then(|l| l.0.up()); let t = self.new_tab(NewTab { container: c, group: g, activate: true, ..NewTab::default() }); self.trail_from(&t, from.as_ref()); t.wire(v); t.adopt_view(v);
        let u = v.w.url(); if !u.isEmpty() { self.on_url(&t, &u); B::on_view_url(self, v, &u, false); }   // adres, który strona dostała, zanim karta zaczęła słuchać
    }
    fn page_context_menu(&self, v: &WebView, d: &PageMenu, hl: &str, p: &QPoint) { B::page_context_menu(self, v, d, hl, p) }
    fn tab_from_mime(&self, m: &QMimeData) -> Option<Rc<dyn Any>> { tab_from_data(self, &m.data(TAB_MIME)).map(tab_any) } fn drop_tab_on_view(&self, v: &WebView, t: Option<Rc<dyn Any>>) { B::drop_tab_on_view(self, v, t.and_then(|t| any_tab(&t))) }
    fn pip_closed(&self, v: &WebView, t: f64, show: bool) { B::pip_closed(self, v, t, show) } fn open_in_split(&self, u: &str) { B::open_in_split(self, u) }
}
impl TabBrowser for Browser {
    fn bar(&self) -> TabBar { self.ui.bar.clone() } fn stack(&self) -> QStackedWidget { self.ui.stack } fn primary(&self) -> bool { self.primary } fn new_tab(&self, o: NewTab) -> Tab { B::new_tab(self, o) } fn close_tab(&self, t: &Tab, r: bool) { B::close_tab(self, t, r) }
    fn in_view(&self, t: &Tab) -> bool { B::in_view(self, t) } fn decorate(&self, t: &Tab) { B::decorate(self, t) } fn set_tab_text(&self, t: &Tab, s: &str) { B::set_tab_text(self, t, s) } fn tabs_changed(&self) { B::tabs_changed(self) }
    fn split_candidates(&self, t: &Tab) -> Vec<(Tab, String)> { B::split_candidates(self, t) } fn split_drop(&self, a: &Tab, t: &Tab, z: i64, v: bool) { B::split_drop(self, a, t, z, v) }
    fn on_title(&self, t: &Tab, s: &str) { B::on_title(self, t, s) } fn on_icon(&self, t: &Tab, i: &QIcon) { B::on_icon(self, t, i) } fn on_url(&self, t: &Tab, u: &QUrl) { B::on_url(self, t, u) } fn on_view_url(&self, v: &WebView, u: &QUrl) { B::on_view_url(self, v, u, false) }
    fn on_load_started(&self, t: &Tab, v: &WebView) { B::on_load_started(self, t, v) } fn on_loaded(&self, t: &Tab, ok: bool, v: &WebView) { B::on_loaded(self, t, ok, v) } fn audio_changed(&self) { self.audio.emit(()) }
    fn on_sponsor_skipped(&self, v: &WebView, d: &Dict) { B::on_sponsor_skipped(self, v, d) } fn on_pw(&self, d: &Dict) { B::on_pw(self, d) } fn on_form(&self, v: &WebView, d: &Dict) { luna_tabs::on_form(self, &self.ui.notice, v, d) } fn on_call(&self, v: &WebView, on: bool) { self.mixer_call(v, on) } fn on_extra(&self, v: &WebView, d: &Dict) { B::page_extra(self, v, d) } fn on_draft(&self, v: &WebView, d: &Dict) { B::on_draft(self, v, d) } fn on_reader(&self, v: &WebView, d: &Dict) { B::on_reader(self, v, d) }
    fn peek(&self, u: &str, c: &str) { B::peek(self, u, c) } fn sync_address(&self) { B::sync_address(self) } fn update_sidebars_soon(&self) { B::update_sidebars_soon(self) } fn view_change(&self, t: &Tab, done: bool) { if self.is_cur(t) { B::view_change(self, done); } } fn update_page_bg(&self) { B::update_page_bg(self) } fn split_focus_changed(&self, t: &Tab) { if self.is_cur(t) { B::sync_address(self); B::update_page_bg(self); } }
    fn container_color(&self, id: &str) -> Option<String> { B::container_color(self, id) } fn container_name(&self, id: &str) -> String { B::container_name(self, id) } fn group_dialog(&self, t: Option<&Tab>) { B::group_dialog(self, t) }
    fn container_menu(&self, p: &QPoint) { B::container_menu(self, p, None) } fn group_menu(&self, g: &str, p: &QPoint) { B::group_menu(self, g, p) } fn tab_menu(&self, t: &Tab, p: &QPoint) { B::tab_menu(self, t, p) }
    fn switch_side_panel(&self, to: &str, from: i64) { B::switch_side_panel(self, to, from) } fn close_side_panel(&self) { if self.ai().w.isVisible() { self.toggle_assistant(); } else if self.apps().w.isVisible() { self.toggle_webapps(); } } fn side_width(&self, px: i64, done: bool) { B::side_width(self, px, done) }
    fn apps_unread(&self) -> i64 { if self.parts.get().is_some() { self.apps().unread() } else { 0 } } fn apps_unread_changed(&self) { if self.parts.get().is_some() { for p in [self.ai(), self.apps()] { p.switch.w.update(); } } }
    fn ai_ask(&self, m: &str) { B::ai_ask(self, m, "") } fn show_settings(&self, p: &str) { B::open_settings(self, p) } fn ai_tools(&self) -> Vec<luna_secure::talk::Tool> { B::ai_tools(self) } fn ai_run(&self, k: &luna_secure::talk::Call, c: luna_tabs::Ctx) { B::ai_run(self, k, c) } fn open_read_later_as(&self, it: &Dict, off: bool) { B::open_read_later(self, it, off) }
}
impl DialogBrowser for Browser {
    fn window(&self) -> QWidget { *self.w } fn store(&self) -> Store { self.store.clone() } fn primary(&self) -> bool { self.primary } fn notice(&self) -> NoticeBar { self.ui.notice.clone() } fn open_url_new_tab(&self, u: &str) { B::open_url_new_tab(self, u, "") }
    fn go(&self, u: &str) { if let Some(t) = B::cur(self) { t.go(u); } } fn open_settings(&self, p: &str) { B::open_settings(self, p) } fn show_welcome(&self) { B::show_welcome(self) } fn session_data(&self) -> V { B::session_data(self).into() } fn quit_all(&self) { B::quit_all(self) }
    fn repaint_background(&self) { self.ui.bg.recompute(); self.host().repaint_all(); } fn repaint_panels(&self) { self.host().repaint_all(); } fn refresh_tab_frames(&self) { for t in B::tabs(self) { t.frame_margins(); for v in t.views() { if let Some(c) = PageCorners::of(&v) { c.place(); } } } }
    fn set_compact(&self, on: bool) { B::set_compact(self, on) } fn set_dark_except(&self, d: &str, on: bool) { B::set_dark_except(self, d, on) } fn shield_allow(&self, d: &str, a: bool) { B::shield_allow(self, d, a) } fn build_picks(&self) { self.apps().build_picks() }
    fn tabs(&self) -> Vec<QWidget> { HomeBrowser::tabs(self) } fn cur(&self) -> QWidget { HomeBrowser::cur(self) } fn activate(&self, t: &QWidget) { HomeBrowser::activate(self, t) } fn sleep_now(&self, t: &QWidget) { if let Some(t) = tw(t) { B::sleep_now(self, &t); } } fn close_tab(&self, t: &QWidget) { if let Some(t) = tw(t) { B::close_tab(self, &t, true); } }
    fn tab_info(&self, t: &QWidget) -> luna_dialogs::TabInfo {
        let Some(t) = tw(t) else { return Default::default() };
        luna_dialogs::TabInfo { title: t.title_text(), url: t.main().map(|v| v.url()), icon: t.icon(), asleep: t.asleep.get(), pending: !t.pending.borrow().is_empty(), split: !t.sides().is_empty(), audible: t.audible(), ws: t.ws.borrow().clone(), container: t.container.borrow().clone(), pids: t.views().iter().map(|v| v.page.w.renderProcessPid()).collect() }
    }
    fn reopen_in(&self, t: &QWidget, c: &str) { if let Some(t) = tw(t) { B::reopen_in(self, &t, c); } } fn tabs_changed(&self) { B::tabs_changed(self) } fn ws(&self) -> String { B::ws(self) } fn workspaces(&self) -> Vec<String> { B::workspaces(self) } fn switch_ws(&self, n: &str) { B::switch_ws(self, n) }
    fn apply_extras(&self) { B::apply_extras(self) }
    fn new_ws(&self) { B::new_ws(self) } fn rename_ws(&self) { B::rename_ws(self) } fn delete_ws(&self) { B::delete_ws(self) } fn containers(&self) -> List { B::containers(self) } fn new_container(&self) { B::new_container(self); }
}
impl LunaWindow for Browser {
    fn widget(&self) -> QWidget { *self.w } fn is_private(&self) -> bool { self.private } fn open_url_new_tab(&self, u: &str) { B::open_url_new_tab(self, u, "") } fn new_tab(&self) { self.new_tab_here(); } fn new_window(&self, p: bool) { B::new_window(self, p); }
}
impl ServiceBrowser for Browser {
    fn notice(&self) -> NoticeBar { self.ui.notice.clone() } fn session_tabs(&self) -> List { B::session_data(self).get("tabs").l() } fn used_workspaces(&self) -> Vec<String> { B::tabs(self).iter().map(|t| t.ws.borrow().clone()).collect() } fn cycle_tab(&self, d: i64) { B::cycle_tab(self, d) }
    fn run_js(&self, js: &str) { if let Some(v) = B::cur(self).and_then(|t| t.web()) { safe_js(&v.w, js); } } fn on_new_release(&self, v: &str, u: &str, a: &Dict) { B::on_new_release(self, v, u, a) } fn apply_update(&self) { B::apply_update(self) }
}
impl WidgetBrowser for Browser {
    fn current_url(&self) -> Option<String> { self.web().map(|v| v.url()) } fn start_focus(&self, s: i64) { B::start_focus(self, s, false, true) } fn focus_from_pomodoro(&self) -> bool { self.s.focus_pomo.get() } fn end_focus(&self) { B::end_focus(self, false) }
    fn audio_tabs(&self) -> Vec<AudioTab> { B::tabs(self).into_iter().map(|t| AudioTab { tab: **t.w, views: t.views().into_iter().map(|v| Rc::new(v.w) as Rc<dyn AudioView>).collect() }).filter(|a| !a.views.is_empty()).collect() } fn audio_changed(&self) -> Rc<Signal> { self.audio.clone() }
    fn activate_tab(&self, t: &QWidget) { HomeBrowser::activate(self, t) } fn notice_info(&self, s: &str) { self.ui.notice.info(s, 6000, "key") }
}

// --- blokada reklam dla stron, pobieranie i strony usług dla okien dialogowych ---
struct ShieldLink(ab::AdBlock);
impl luna_page::Shield for ShieldLink {
    fn install(&self, p: &QWebEngineProfile) { self.0.install(p) } fn prepare(&self, p: &QWebEnginePage, u: &QUrl, main: bool) { self.0.prepare_page(p, u, main) } fn popup_blocked(&self, u: &QUrl, o: &QUrl) -> bool { self.0.popup_blocked(u, o) }
    fn has_psl(&self) -> bool { self.0.psl.borrow().has_data() } fn registrable(&self, h: &str) -> String { self.0.psl.borrow().registrable(h) } fn public_suffix(&self, h: &str) -> String { self.0.psl.borrow().public_suffix(h) }
}
struct AbStore(Store);
impl ab::Store for AbStore { fn settings(&self) -> Dict { self.0.settings.clone() } fn feature(&self, n: &str) -> bool { self.0.feature(n) } fn save_soon(&self) { self.0.save_soon() } }
struct Files(DownloadManager);
impl Downloads for Files {
    fn folder(&self) -> String { self.0.folder() } fn items(&self) -> Vec<DownloadInfo> { self.0.items().iter().map(|r| DownloadInfo { name: r.downloadFileName(), path: self.0.path(r), state: r.state(), total: r.totalBytes(), received: r.receivedBytes(), speed: self.0.speed(r) }).collect() }
    fn cancel(&self, i: usize) { if let Some(r) = self.0.items().get(i) { r.cancel(); } } fn changed(&self) -> &Signal<()> { &self.0.changed }
}
/// Okno ustawień dla stron „Synchronizacja”, „Połączone urządzenia” i „Aktualizacje” (słabo – strona nie podtrzymuje okna).
struct Host(W<SettingsDialog>, Store);
impl SettingsHost for Host {
    fn widget(&self) -> QWidget { self.0.up().map_or(QWidget::null(), |d| *d.w) } fn store(&self) -> Store { self.1.clone() } fn accept(&self) { if let Some(d) = self.0.up() { d.w.accept(); } }
    fn browser(&self) -> Option<Rc<dyn ServiceBrowser>> { let b = self.0.up()?.browser.window(); window_of(&b).map(|b| Rc::new(b) as Rc<dyn ServiceBrowser>) }
}

thread_local! { static SHIELD: RefCell<Option<ab::AdBlock>> = const { RefCell::new(None) }; }
/// `SHIELD[0]`
pub fn shield() -> Option<ab::AdBlock> { SHIELD.with(|s| s.borrow().clone()) }
fn phones(title: &str, text: &str, kind: &str) { if let Some(l) = link_opt() { l.notify_phones(title, text, kind); } }
fn qr(t: &str, px: i64) -> Option<QPixmap> { luna_widgets::qr_pixmap(t, px) }
fn put<F: ?Sized>(h: &RefCell<Option<Rc<F>>>, f: Rc<F>) { let old = h.replace(Some(f)); drop(old); }

/// Wypełnia `Hooks` wszystkich pakietów – raz, przed `Store::new()`.
pub fn install() {
    hand_everywhere();
    luna_services::install(); luna_widgets::init(); ReadLater::install(); set_vault(Some(Vault::new())); ab::add_request_hook(google_signin_headers);
    luna_base::hooks(|h| {
        put(&h.full_style, Rc::new(full_style)); put(&h.downloads, Rc::new(|_| { DownloadManager::install(); }));
        put(&h.shield, Rc::new(|st| {
            if shield().is_some() { return; } let base = &paths().base_home; let a = ab::AdBlock::new(Rc::new(AbStore(st.clone())), Some(base), txt::TRACKERS().l().strs(), Some(&base.join(".luna_blokady.txt")), QCoreApplication::instance());
            set_shield(Some(Rc::new(ShieldLink(a.clone())))); SHIELD.with(|s| *s.borrow_mut() = Some(a));
        }));
    });
    home_hooks(|h| { put(&h.bookmarks, Rc::new(Bookmarks::items)); put(&h.add_dialog, Rc::new(|w, have| { let l: Vec<String> = have.iter().cloned().collect(); let d = luna_widgets::AddDialog::new(*w, &l); let r = d.exec().then(|| d.chosen()); d.w.deleteLater(); r })); });
    lock_hooks(|h| { h.tabs.set(Some(|| windows().iter().filter(|b| !b.private).map(|b| b.tabs().len() as i64).sum())); h.audible.set(Some(|| windows().iter().any(|b| b.tabs().iter().any(|t| t.audible())))); });
    page_hooks(|h| { put(&h.notice, Rc::new(|w| window_of(w).map(|b| b.ui.notice.clone()))); put(&h.curtain, Rc::new(crate::curtain::from_page)); put(&h.qr_pixmap, Rc::new(qr)); put(&h.notify_phones, Rc::new(phones)); });
    widget_hooks(|h| {
        put(&h.browser, Rc::new(|x| windows().into_iter().find(|b| b.parts.get().is_some_and(|p| p.host == *x)).map(|b| Rc::new(b) as Rc<dyn WidgetBrowser>))); put(&h.browser_windows, Rc::new(|| windows().iter().filter_map(|b| b.parts.get().map(|p| p.host.clone())).collect()));
        put(&h.gen_password, Rc::new(|n| gen_password(n.max(0) as usize))); put(&h.downloads_folder, Rc::new(|| downloads().map(|d| d.folder()).unwrap_or_default())); put(&h.notify_phones, Rc::new(phones));
    });
    dialog_hooks(|h| {
        put(&h.browser_windows, Rc::new(|| windows().iter().map(|b| b.br()).collect())); put(&h.pop_container, Rc::new(|id| pop_container(id).map(|p| Rc::new(p) as Rc<dyn luna_dialogs::WebProfile>)));
        put(&h.profiles, Rc::new(|| std::iter::once((String::new(), get_profile(""))).chain(container_profiles()).map(|(id, p)| (id, Rc::new(p) as Rc<dyn luna_dialogs::WebProfile>)).collect())); put(&h.shield, Rc::new(shield));
        put(&h.sync_enabled, Rc::new(|| sync_opt().is_some_and(|s| s.sync.enabled()))); put(&h.sync_now, Rc::new(|| if let Some(s) = sync_opt() { s.sync.write(); })); put(&h.highlights, Rc::new(Highlights::data)); put(&h.read_later, Rc::new(|| ReadLater::get().items()));
        put(&h.show_qr, Rc::new(|w, u| show_qr(*w, u))); put(&h.show_in_folder, Rc::new(show_in_folder)); put(&h.install_update, Rc::new(install_waiting_update));
    });
    services_hooks(|h| {
        put(&h.windows, Rc::new(|| windows().into_iter().map(|b| Rc::new(b) as Rc<dyn ServiceBrowser>).collect())); put(&h.highlights, Rc::new(Highlights::data)); put(&h.set_highlights, Rc::new(|d| { Highlights::set_data(d); Highlights::save(); }));
        put(&h.readlater, Rc::new(|| ReadLater::get().items())); put(&h.set_readlater, Rc::new(|l| { let r = ReadLater::get(); r.set_items(l); r.save(); })); put(&h.qr_pixmap, Rc::new(qr));
    });
    let part = |id: &str, f: fn(&luna_services::Dlg) -> QWidget| settings_part(id, move |d| f(&(Rc::new(Host(d.weak(), d.store.clone())) as luna_services::Dlg)));
    part("sync", page_sync); part("devices", page_devices); part("updates", page_updates);
}
/// Pobieranie dla okien dialogowych – po `Store::new()`, bo dopiero wtedy istnieje.
pub fn install_downloads() { if let Some(d) = downloads() { dialog_hooks(|h| { let old = h.downloads.replace(Some(Rc::new(Files(d)))); drop(old); }); } }
