#![allow(non_snake_case)]
//! Te same kroki co tests/karty.py (oryginał); całość uruchamia tests/porownaj.sh.
//!     karty KROKI.json KATALOG_WYNIKÓW PORT     (USERPROFILE i HOME → katalog tymczasowy)
//!     karty pek CZĘŚĆ, karty pek-los DANE WYNIK     – zapis i wypełnianie kart, adresów i formularzy (pek/testy.rs, tests/pek.sh)
//! `Okno` jest przy okazji najprostszą implementacją `TabBrowser`.
use luna_base::{txt::{HOME_TAB, PRIVATE, TAB_MIME}, *};
use luna_core::{qt::*, *};
use luna_home::*;
use luna_page::{living, press_button, window_texts, Highlights, PageBrowser, PageMenu, TabOwner, WebView};
use luna_tabs::{ext::testy, *};
use luna_ui::*;
use std::{any::Any, cell::{Cell, RefCell}, path::PathBuf, rc::Rc, time::{Duration, Instant}};
use {QTabBarE::ButtonPosition::RightSide, Qt::WidgetAttribute as Wa};

#[path = "pek/testy.rs"] mod pek;

thread_local! { static OUT: RefCell<PathBuf> = RefCell::default(); static LOG: RefCell<Vec<List>> = RefCell::default(); static PORT: RefCell<String> = RefCell::default(); static DANE: RefCell<V> = RefCell::default(); }
fn log(l: List) { LOG.with(|x| x.borrow_mut().push(l)); }
fn port() -> String { PORT.with(|p| p.borrow().clone()) }
fn url(s: &str) -> String { s.replace("{P}", &port()) }
fn bez(s: &str) -> String { s.replace(&port(), "{P}") }
fn bez_v(v: &V) -> V { match v { V::Str(s) => bez(s).into(), V::List(l) => l.iter().map(|x| bez_v(&x)).collect::<List>().into(), V::Dict(d) => d.items().into_iter().map(|(k, x)| (k, bez_v(&x))).collect::<Dict>().into(), x => x.clone() } }
fn url_v(v: &V) -> V { match v { V::Str(s) => url(s).into(), V::List(l) => l.iter().map(|x| url_v(&x)).collect::<List>().into(), V::Dict(d) => d.items().into_iter().map(|(k, x)| (k, url_v(&x))).collect::<Dict>().into(), x => x.clone() } }
fn dane(k: &str) -> V { DANE.with(|d| d.borrow().get(k)) }
fn pump() { for _ in 0..6 { QCoreApplication::processEvents(); } }
fn poki(ms: u64, f: impl Fn() -> bool) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) && f() { QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
fn wait(ms: u64) { poki(ms, || true); }
fn save(name: &str, pm: &QPixmap) { let f = OUT.with(|o| o.borrow().join(format!("{name}.png"))); if !pm.save_s_s(&f.to_string_lossy(), "PNG") { println!("nie zapisano {name}"); } }
fn js(v: &WebView, s: &str) -> V { let r: Rc<RefCell<Option<V>>> = Rc::default(); let q = r.clone(); v.page.w.runJavaScript_s_cb(s, move |x| *q.borrow_mut() = Some(x.into())); poki(4000, || r.borrow().is_none()); r.take().unwrap_or("brak odpowiedzi".into()) }

#[derive(Default)] struct Zamknieta { view: Option<WebView>, url: String, title: String, ws: String, group: String, container: String, index: i64, pinned: bool, split: Option<Dict> }
class! {
    struct Okno(QWidget) {
        store: Store, slot: SuggestSlot, bar: TabBar, strip: TitleStrip, central: QWidget, bg: BgFrame, stack: QStackedWidget, address: QLineEdit, logo: QToolButton, ws: RefCell<String>, prev: RefCell<W<Tab>>, closed: RefCell<Vec<Zamknieta>>,
        panel: RefCell<Option<TabPanel>>, ai: RefCell<Option<Assistant>>, apps: RefCell<Option<Assistant>>, preview: RefCell<Option<TabPreview>>, ov: RefCell<Option<SplitDropOverlay>>, nad: RefCell<W<Tab>>, prywatne: Cell<bool>,
    }
}
impl Okno {
    fn new(store: &Store, w0: i64, h0: i64) -> Okno {
        let w = QWidget::new(); w.setObjectName(b"okno"); let v0 = QVBoxLayout::new_Widget(w); v0.setContentsMargins(0, 0, 0, 0); let central = window_frame(); v0.addWidget(central); let v = QVBoxLayout::new_Widget(central); v.setContentsMargins(5, 5, 5, 5); v.setSpacing(0);
        let strip = TitleStrip::new(); strip.middle_new.connect_static(|_| log(list!["środek paska"])); let sl = QHBoxLayout::new_Widget(strip.w); sl.setContentsMargins(10, 5, 6, 4); sl.setSpacing(6);
        let bar = TabBar::new(); let b = bar.w; b.setExpanding(false); b.setMovable(true); b.setFixedHeight(34); b.setDrawBase(false); b.setElideMode(Qt::TextElideMode::ElideRight);
        let logo = QToolButton::new(); logo.setObjectName(b"logo"); logo.setFixedSize_i_i(28, 28); logo.setAcceptDrops(true); let address = QLineEdit::new(); address.setObjectName(b"address"); let bg = BgFrame::new(); let stack = QStackedWidget::new();
        let me = Okno::make(w, store.clone(), SuggestSlot::default(), bar.clone(), strip.clone(), central, bg.clone(), stack, address, logo, RefCell::new("Główna".into()), RefCell::new(W::none()), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::new(W::none()), Cell::new(false));
        register_window(&me); b.on_currentChanged(bind!(me, |i| me.on_tab_changed(i))); b.on_tabMoved(bind!(me, |a, z| { let t = me.stack.widget(a); me.stack.removeWidget(t); me.stack.insertWidget(z, t); me.stack.setCurrentIndex(me.bar.w.currentIndex()); }));
        bar.middle_close.connect(b, bind!(me, |i| { log(list!["środek", i]); let t = me.t(i); if !t.pinned.get() { me.close_tab(&t, true); } })); bar.middle_new.connect_static(|_| log(list!["środek nowa"]));
        bar.set_pinned_fn(bind!(me => false, |i| tab_of(&me.stack.widget(i)).is_some_and(|t| t.pinned.get())));
        bar.hover_tab.connect_static(|i| log(list!["najazd", i])); bar.drag_out.connect_static(|i| log(list!["wyciągnięta", i])); bar.hover_tab.connect(b, bind!(me, |i| me.tab_hover(i)));
        drop_filter(TAB_MIME, &logo, bind!(me, |d| log(list!["upuszczono na przycisk", tab_from_data(&me, &d).map(|t| me.nr(&t))])));
        sl.addWidget(logo); sl.addWidget(b); sl.addStretch(); v.addWidget(strip.w); v.addWidget(address); v.addWidget_Widget_i(bg.w, 1); let h = QHBoxLayout::new_Widget(bg.w); h.setContentsMargins(0, 0, 0, 0); h.setSpacing(0);
        let rc = || Rc::new(me.clone()) as Rc<dyn TabBrowser>; let panel = TabPanel::new(rc()); h.addWidget(panel.w); h.addWidget_Widget_i(stack, 1); let (ai, apps) = (Assistant::new(store, rc()), Assistant::web_apps(store, rc())); h.addWidget(ai.w); h.addWidget(apps.w);
        for x in [panel.w, ai.w, apps.w] { x.hide(); } *me.panel.borrow_mut() = Some(panel); *me.ai.borrow_mut() = Some(ai); *me.apps.borrow_mut() = Some(apps); w.setGeometry_i_i_i_i(40, 30, w0, h0); me
    }
    fn t(&self, i: i64) -> Tab { tab_of(&self.stack.widget(if i < 0 { i + self.stack.count() } else { i })).expect("nie ma takiej karty") }
    fn nr(&self, t: &Tab) -> i64 { self.stack.indexOf(t.w) }
    fn is_cur(&self, t: &Tab) -> bool { self.stack.currentWidget().0 == t.w.0 }
    fn ov(&self) -> SplitDropOverlay { self.ov.borrow_mut().get_or_insert_with(|| SplitDropOverlay::new(Rc::new(self.clone()))).clone() }
    fn panel(&self) -> TabPanel { self.panel.borrow().clone().unwrap() }
    fn ai(&self, n: &str) -> Assistant { if n == "asystent" { &self.ai } else { &self.apps }.borrow().clone().unwrap() }
    fn on_tab_changed(&self, i: i64) {
        let prev = self.prev.borrow().up().filter(|p| self.all_tabs().contains(p)); if let Some(p) = prev { p.last_active.set(now()); self.snap(&p); }
        if let Some(t) = tab_of(&self.stack.widget(i)) { self.stack.setCurrentIndex(i); *self.prev.borrow_mut() = t.weak(); if t.asleep.get() || !t.pending.borrow().is_empty() { t.wake(); self.decorate(&t); } }
        self.refresh_close_icons();
    }
    fn snap(&self, t: &Tab) {
        let Some(w) = t.web_widget().filter(|w| !t.on_home() && w.isVisible()) else { return }; let pm = w.grab();
        if !pm.isNull() && pm.width() > 40 { let pm = pm.scaledToWidth_i_TransformationMode(260, Qt::TransformationMode::SmoothTransformation); *t.thumb.borrow_mut() = Some(pm.copy_i_i_i_i(0, 0, 260, pm.height().min(160))); }
    }
    fn tab_hover(&self, i: i64) {
        let Some(t) = tab_of(&self.stack.widget(i)).filter(|_| self.store.feature("tab_preview")) else { if let Some(p) = &*self.preview.borrow() { p.w.hide(); } return };
        let p = self.preview.borrow_mut().get_or_insert_with(TabPreview::new).clone(); let url = t.page_url(); let title = Some(t.title_text()).filter(|s| !s.is_empty()).unwrap_or(if url.is_empty() { "Ekran główny".into() } else { url.clone() });
        let info: Vec<String> = [host_of(&url)].into_iter().chain(self.bar.w.tabToolTip(i).split('\n').skip(1).map(str::to_owned)).collect(); let r = self.bar.w.tabRect(i);
        p.show_for(Some(&t).filter(|t| !self.is_cur(t)), &title, &info, &self.bar.w.mapToGlobal(&QPoint::new_i_i(r.left(), r.bottom() + 6)));
    }
    fn refresh_close_icons(&self) { let cur = self.bar.w.currentIndex(); for i in 0..self.bar.w.count() { let b = testy::close_button(&self.bar.w, i); if !b.is_null() { b.setIcon(&glyph_c("close", if i == cur { "#bdbdbd" } else { "#8c8c8c" })); } } }
    fn close_btn(&self, t: &Tab, on: bool) {
        let i = self.nr(t); if i < 0 { return; } let mut holder = QWidget::null();
        if on {
            holder = QWidget::new(); holder.setObjectName(b"clear"); holder.setFixedSize_i_i(TabBar::CLOSE_W, 18); holder.setAttribute_WidgetAttribute_b(Wa::WA_TranslucentBackground, true);
            let cb = QToolButton::new_Widget(holder); cb.setObjectName(b"tabclose"); cb.setFixedSize_i_i(18, 18); cb.setIconSize(&QSize::new_i_i(12, 12)); cb.move_i_i(0, 0); cb.setIcon(&glyph_c("close", "#8c8c8c")); hand(&cb); cb.setToolTip("Zamknij kartę");
            let (me, t) = (self.clone(), t.weak()); cb.on_clicked(bind!(me, |_c| if let Some(t) = t.up() { me.close_tab(&t, true); }));
        }
        self.bar.w.setTabButton(i, RightSide, holder);
    }
    fn pin_tab(&self, t: &Tab, on: bool) {
        if t.pinned.get() == on || self.nr(t) < 0 { return; } t.pinned.set(on); let n = self.all_tabs().iter().filter(|x| x.pinned.get() && *x != t).count() as i64; self.bar.w.moveTab(self.nr(t), n);
        self.close_btn(t, !on); let s = t.title_text(); self.set_tab_text(t, if s.is_empty() { HOME_TAB } else { &s }); self.decorate(t); self.refresh_close_icons(); self.bar.w.updateGeometry(); self.bar.w.adjustSize();
    }
    fn remember_closed(&self, t: &Tab, index: i64) {
        let (url, split) = t.saved(); if url.is_empty() { return; }
        let v = if t.pending.borrow().is_empty() && t.main().is_some_and(|m| m.url() == url && m.w.history().count() > 0) { t.take_main() } else { None };
        if let Some(v) = &v { v.w.setParent(self.w); v.w.hide(); v.page.w.setLifecycleState(QWebEnginePageE::LifecycleState::Discarded); }
        let c = Zamknieta { view: v, url, title: t.title_text(), ws: t.ws.borrow().clone(), group: t.group.borrow().clone(), container: t.container.borrow().clone(), index, pinned: t.pinned.get(), split };
        self.closed.borrow_mut().push(c); while self.closed.borrow().len() > 10 { let old = self.closed.borrow_mut().remove(0); if let Some(v) = old.view { v.w.deleteLater(); } }
    }
    fn restore(&self, i: Option<usize>) {
        let n = self.closed.borrow().len(); if n == 0 { return; } let d = self.closed.borrow_mut().remove(i.unwrap_or(n - 1)); let ws = if self.workspaces().contains(&d.ws) { d.ws } else { self.ws() };
        let t = self.new_tab(NewTab { container: d.container, ws: Some(ws.clone()), group: d.group, ..NewTab::default() }); self.bar.w.moveTab(self.nr(&t), d.index.min(self.bar.w.count() - 1).max(0));
        match d.view { Some(v) => { v.w.setParent(Nil); v.page.w.setLifecycleState(QWebEnginePageE::LifecycleState::Active); t.adopt_view(&v); v.w.show(); } None => t.go(&d.url) }
        if let Some(s) = d.split { t.apply_split(&s.into()); } if d.pinned { self.pin_tab(&t, true); } if ws != self.ws() { self.switch_ws(&ws); } self.activate(&t.w);
    }
    fn split_with_tab(&self, t: &Tab, o: &Tab) { self.activate(&t.w); if t.split().is_none() { t.split_with("", None); } let s = t.sides(); if s.len() > 1 { t.adopt_tab(s[1..].iter().find(|s| s.view().is_none()).unwrap_or(&s[1]), o); } }
}
impl HomeBrowser for Okno {
    fn window(&self) -> QWidget { self.w } fn store(&self) -> Store { self.store.clone() } fn private(&self) -> bool { self.prywatne.get() } fn suggest(&self) -> &SuggestSlot { &self.slot } fn address(&self) -> QLineEdit { self.address }
    fn tabs(&self) -> Vec<QWidget> { (0..self.stack.count()).map(|i| self.stack.widget(i)).collect() }
    fn cur(&self) -> QWidget { self.stack.currentWidget() }
    fn activate(&self, w: &QWidget) {
        let Some(t) = tab_of(w).filter(|t| self.nr(t) >= 0) else { return }; let i = self.nr(&t); if !self.in_view(&t) { let s = t.ws.borrow().clone(); self.switch_ws(&s); }
        if self.bar.w.currentIndex() == i { t.wake(); self.decorate(&t); } self.bar.w.setCurrentIndex(i);
    }
    fn go(&self, t: &QWidget, s: &str) { if let Some(t) = tab_of(t) { t.go(s); } }
    fn tab_web(&self, t: &QWidget) -> Option<(String, String)> { tab_of(t)?.web().map(|v| (v.w.title(), v.url())) }
    fn tab_info(&self, _: &QWidget) -> TabInfo { TabInfo::default() } fn find_page(&self) -> Option<QWebEnginePage> { None } fn ai_login_link(&self, _: &str) -> bool { false }
    fn ws(&self) -> String { self.ws.borrow().clone() } fn workspaces(&self) -> Vec<String> { vec!["Główna".into(), "Praca".into()] }
    fn switch_ws(&self, n: &str) { *self.ws.borrow_mut() = n.into(); log(list!["przestrzeń", n]); for i in 0..self.bar.w.count() { self.bar.w.setTabVisible(i, self.in_view(&self.t(i))); } }
    fn closed(&self) -> Vec<ClosedTab> { vec![] } fn restore_closed(&self, i: usize) { self.restore(Some(i)); } fn open_read_later(&self, it: &Dict) { self.open_read_later_as(it, false); }
    fn palette_entries(&self) -> Vec<PaletteEntry> { vec![] } fn palette_go(&self, _: &str) {}
}
impl PageBrowser for Okno {
    fn go_home(&self) {} fn open_url_new_tab(&self, u: &str, c: &str) { log(list!["nowa karta", bez(u), c]); } fn raise_window(&self) {}
    fn adopt_popup(&self, v: &WebView, o: &Rc<dyn TabOwner>) {
        let Some(o) = o.as_any().downcast_ref::<TabLink>().and_then(|l| l.0.up()) else { return };
        let t = self.new_tab(NewTab { container: o.container.borrow().clone(), group: o.group.borrow().clone(), activate: true, ..NewTab::default() }); t.wire(v); t.adopt_view(v); log(list!["okno strony", bez(&v.url())]);
    }
    fn page_context_menu(&self, _: &WebView, _: &PageMenu, _: &str, _: &QPoint) {}
    fn tab_from_mime(&self, m: &QMimeData) -> Option<Rc<dyn Any>> { tab_from_data(self, &m.data(TAB_MIME)).map(tab_any) }
    fn drop_tab_on_view(&self, v: &WebView, t: Option<Rc<dyn Any>>) {
        let (Some(t), Some(T)) = (t.and_then(|t| any_tab(&t)), owner_tab(v)) else { return }; let all = self.all_tabs(); if T == t || !all.contains(&T) || !all.contains(&t) { return; }
        let s = T.sides(); let side = if !s.is_empty() { Some(s.iter().find(|s| s.view().as_ref() == Some(v)).unwrap_or(&s[1]).clone()) } else { T.split_with("", None); T.sides().get(1).cloned() }; if let Some(s) = side { T.adopt_tab(&s, &t); }
    }
    fn pip_closed(&self, _: &WebView, _: f64, _: bool) {} fn open_in_split(&self, _: &str) {}
}
impl TabBrowser for Okno {
    fn bar(&self) -> TabBar { self.bar.clone() } fn stack(&self) -> QStackedWidget { self.stack } fn primary(&self) -> bool { true }
    fn new_tab(&self, o: NewTab) -> Tab {
        let c = if self.private() { PRIVATE.into() } else if self.container_color(&o.container).is_some() { o.container } else { String::new() }; let t = Tab::new(&self.store, Rc::new(self.clone()), &o.ws.unwrap_or(self.ws()), &o.group, &c);
        self.stack.addWidget(t.w); let i = self.bar.w.addTab(&if o.title.is_empty() { HOME_TAB.into() } else { o.title.chars().take(26).collect::<String>() }); self.close_btn(&t, true);
        if !o.lazy_url.is_empty() { *t.pending.borrow_mut() = o.lazy_url; *t.title.borrow_mut() = o.title; } self.decorate(&t); if o.activate { self.bar.w.setCurrentIndex(i); } self.refresh_close_icons(); t
    }
    fn close_tab(&self, t: &Tab, remember: bool) {
        if self.bar.w.count() <= 1 { log(list!["zamknij okno"]); return; } let ws = t.ws.borrow().clone();
        if self.store.feature("workspaces") && self.all_tabs().iter().filter(|x| *x.ws.borrow() == ws).count() == 1 { self.new_tab(NewTab { ws: Some(ws), ..NewTab::default() }); }
        let i = self.nr(t); if self.is_cur(t) { let vis: Vec<i64> = (0..self.stack.count()).filter(|j| *j != i && self.in_view(&self.t(*j))).collect(); if let Some(l) = vis.last() { self.bar.w.setCurrentIndex(*vis.iter().find(|j| **j > i).unwrap_or(l)); } }
        if remember { self.remember_closed(t, i); } self.stack.removeWidget(t.w); self.bar.w.removeTab(i); t.w.deleteLater(); self.stack.setCurrentIndex(self.bar.w.currentIndex()); self.sync_address();
    }
    fn in_view(&self, t: &Tab) -> bool { !self.store.feature("workspaces") || *t.ws.borrow() == *self.ws.borrow() }
    fn decorate(&self, t: &Tab) {
        let i = self.nr(t); if i < 0 { return; } let asleep = t.asleep.get() || !t.pending.borrow().is_empty(); let c = t.container.borrow().clone(); self.bar.w.setTabIcon(i, &tab_icon(t.icon().as_ref(), self.container_color(&c).as_deref(), asleep));
        let mut tip = t.title_text(); if tip.is_empty() { tip = "Ekran główny".into(); } let g = t.group.borrow().clone(); if !g.is_empty() { tip += &format!("\nGrupa: {g}"); } if !c.is_empty() { tip += &format!("\nKontener: {}", self.container_name(&c)); }
        let o: Vec<String> = t.sides().iter().skip(1).filter_map(|s| s.view()).map(|v| { let s = v.w.title(); if s.is_empty() { host_of(&v.url()) } else { s } }).collect(); if !o.is_empty() { tip += &format!("\nPodzielony ekran z: {}", o.join(", ")); }
        if asleep { tip += "\nUśpiona – wybudzi się po kliknięciu"; } self.bar.w.setTabToolTip(i, &plain_tip(&tip));
    }
    fn set_tab_text(&self, t: &Tab, s: &str) { let i = self.nr(t); if i >= 0 { let x: String = s.chars().take(26).collect(); self.bar.w.setTabText(i, if t.pinned.get() { "" } else if x.is_empty() { "…" } else { &x }); } }
    fn tabs_changed(&self) {}
    fn split_candidates(&self, tab: &Tab) -> Vec<(Tab, String)> { self.all_tabs().into_iter().filter(|o| o != tab && o.split().is_none() && o.pending_split.borrow().is_none() && self.in_view(o)).map(|o| { let u = o.page_url(); (o, u) }).filter(|x| !x.1.is_empty()).collect() }
    fn split_drop(&self, T: &Tab, t: &Tab, zone: i64, vert: bool) {
        let all = self.all_tabs(); if !all.contains(T) || !all.contains(t) || T == t { return; } let s = T.sides();
        if !s.is_empty() {
            let Some(side) = s.get(zone as usize) else {   // add_tab_as_side
                self.activate(&T.w); let Some(s) = T.add_side("") else { return self.split_with_tab(T, t) }; T.adopt_tab(&s, t); if self.all_tabs().contains(t) && T.sides().contains(&s) && s.view().is_none() { T.close_side(&s); } return;
            };
            T.adopt_tab(side, t); return;
        }
        T.split_with("", Some(vert)); let Some(s) = T.sides().get(1).cloned() else { return }; T.adopt_tab(&s, t); if self.all_tabs().contains(t) { if let Some(s) = T.sides().get(1) { T.close_side(s); } return; } if zone == 0 { T.swap_split(None); }
    }
    fn on_title(&self, t: &Tab, s: &str) { *t.title.borrow_mut() = s.into(); self.set_tab_text(t, s); self.decorate(t); }
    fn on_icon(&self, t: &Tab, i: &QIcon) { *t.icon.borrow_mut() = Some(i.clone()); self.decorate(t); }
    fn on_url(&self, t: &Tab, u: &QUrl) { if self.is_cur(t) { self.address.setText(&u.toString()); } }
    fn on_view_url(&self, _: &WebView, u: &QUrl) { log(list!["adres", bez(&u.toString())]); }
    fn on_load_started(&self, _: &Tab, _: &WebView) {}
    fn on_loaded(&self, t: &Tab, ok: bool, v: &WebView) { log(list!["wczytana", self.nr(t), ok, bez(&v.url())]); }
    fn audio_changed(&self) { log(list!["dźwięk"]); }
    fn on_sponsor_skipped(&self, _: &WebView, d: &Dict) { log(list!["sponsor", d]); } fn on_pw(&self, d: &Dict) {
        let (Some(n), Some(v), (o, u, p)) = (get_attr::<NoticeBar>(&self.w, "notice"), luna_secure::vault(), (d.get("origin").s(), d.get("u").s(), d.get("p").s())) else { return log(list!["hasło", d]) }; if self.private() || p.is_empty() { return; }
        n.ask(&format!("Zapisać hasło dla {}?", host_of(&o)), vec![("Zapisz".into(), Some(Rc::new(move || v.put(&o, &u, &p))), true), ("Nie teraz".into(), None, false)], "key");
    }
    fn on_draft(&self, _: &WebView, _: &Dict) {}
    fn on_form(&self, v: &WebView, d: &Dict) { match get_attr::<NoticeBar>(&self.w, "notice") { Some(n) => luna_tabs::on_form(self, &n, v, d), None => log(list!["formularz", d.get("k"), d.get("t")]) } }
    fn on_reader(&self, _: &WebView, d: &Dict) { log(list!["czytanie", d]); } fn peek(&self, u: &str, c: &str) { log(list!["podgląd", bez(u), c]); }
    fn sync_address(&self) { log(list!["pasek"]); } fn update_sidebars_soon(&self) {} fn update_page_bg(&self) { log(list!["tło"]); }
    fn split_focus_changed(&self, t: &Tab) { log(list!["aktywna strona", self.nr(t), t.active_side()]); }
    fn container_color(&self, id: &str) -> Option<String> { dane("kontenery").l().iter().find(|c| !id.is_empty() && c.get("id") == id).map(|c| c.get("color").s()) }
    fn container_name(&self, id: &str) -> String { dane("kontenery").l().iter().find(|c| !id.is_empty() && c.get("id") == id).map(|c| c.get("name").s()).unwrap_or_default() }
    fn group_dialog(&self, t: Option<&Tab>) { log(list!["nowa grupa", t.map(|t| self.nr(t))]); }
    fn container_menu(&self, p: &QPoint) { log(list!["menu kontenerów", p.x(), p.y()]); } fn group_menu(&self, g: &str, p: &QPoint) { log(list!["menu grupy", g, p.x(), p.y()]); } fn tab_menu(&self, t: &Tab, p: &QPoint) { log(list!["menu karty", self.nr(t), p.x(), p.y()]); }
    fn switch_side_panel(&self, to: &str, f: i64) { log(list!["panel", to, f]); } fn ai_ask(&self, m: &str) { log(list!["ai", m]); } fn open_read_later_as(&self, it: &Dict, off: bool) { log(list!["czytaj", it.get("id"), off]); }
}

fn mysz(x: &QWidget, typ: i64, px: i64, py: i64, b: i64) { myszm(x, typ, px, py, b, 0); }
fn myszm(x: &QWidget, typ: i64, px: i64, py: i64, b: i64, m: i64) {
    let (p, o) = (QPointF::new_f_f(px as f64, py as f64), x.mapToGlobal(&QPoint::new_i_i(0, 0))); let g = QPointF::new_f_f((o.x() + px) as f64, (o.y() + py) as f64);
    let e = QMouseEvent::new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(typ, &p, &g, if typ == 5 { 0 } else { b }, if typ == 3 { 0 } else { b }, m); testy::send(x, e.0); e.delete();
}
fn klik(x: &QWidget, px: i64, py: i64, b: i64) { mysz(x, 2, px, py, b); mysz(x, 3, px, py, b); }
fn ciag(x: &QWidget, typ: i32, px: i64, py: i64, t: &Tab) -> bool { testy::drag(x, typ, px, py, TAB_MIME, &tab_key(t)) }
fn zdarzenie(x: &QWidget, typ: i64) { let e = QEvent::new(typ); testy::send(x, e.0); e.delete(); }
fn rogi(v: &QWidget) -> List { let r = v.geometry(); list![v.isVisible(), r.x(), r.y(), r.width(), r.height()] }
fn strona(s: &SplitSide) -> List {
    let b = s.buttons(); let l = s.list.get();
    list![s.view().map(|v| bez(&v.url())), s.title.text(), V::from(s.w.property("active")).truthy(), b[..5].iter().map(|b| { let q = testy::props(b); V::from(list![b.isEnabled(), !q.0, q.3]) }).collect::<List>(), list![if s.addr.get().is_null() { V::Null } else { (0..l.count()).map(|i| V::from(l.item(i).text())).collect::<List>().into() }]]
}
fn karta(t: &Tab) -> List {
    let (u, ps) = t.saved(); let r = |d: Option<Dict>| d.map(|d| bez_v(&d.into())); let g = |s: &RefCell<String>| s.borrow().clone(); let sd = t.sides(); let sp = t.split(); let vs = t.views();
    list![g(&t.title), g(&t.ws), g(&t.group), g(&t.container), t.pinned.get(), t.asleep.get(), bez(&g(&t.pending)), r(t.pending_split.borrow().clone()), t.on_home(), bez(&u), r(ps), t.active_side(), t.scroll_sync.get(), t.side_empty(), t.web().map(|v| bez(&v.url())), t.main().map(|v| bez(&v.url())),
        t.icon().is_some_and(|i| !i.isNull()), testy::props(&t.w).1, sd.iter().map(|s| V::from(strona(s))).collect::<List>(), sp.map(|s| s.sizes()), vs.iter().map(|v| V::from(testy::lifecycle(&v.page.w))).collect::<List>(), vs.iter().map(|v| V::from(v.w.history().count())).collect::<List>(), vs.iter().map(|v| { let p = v.page.w.profile(); V::from(list![p.isOffTheRecord(), v.container.as_str()]) }).collect::<List>()]
}
fn uporzadkuj(l: Vec<List>) -> List {
    let siec = |x: &List| matches!(x.at(0).str(), Some("adres" | "wczytana" | "dźwięk")); let mut s: Vec<String> = l.iter().filter(|x| siec(x) && x.at(0) != "dźwięk").map(|x| V::from(x).dumps(None)).collect(); s.sort(); s.dedup();
    l.iter().filter(|x| !siec(x)).map(V::from).chain(s.into_iter().map(V::from)).collect()
}
fn rect(r: &QRect) -> [i64; 4] { [r.x(), r.y(), r.width(), r.height()] }
impl Okno {
    fn stan(&self) -> List {
        let b = self.bar.w; let l = LOG.with(|l| l.take());
        list![b.currentIndex(), self.stack.currentIndex(), (0..b.count()).map(|i| { let r = rect(&b.tabRect(i)); V::from(list![b.tabText(i), b.tabToolTip(i), b.isTabVisible(i), r[0], r[1], r[2], r[3]]) }).collect::<List>(), self.all_tabs().iter().map(|t| V::from(karta(t))).collect::<List>(),
            self.closed.borrow().iter().map(|c| V::from(list![bez(&c.url), c.title.as_str(), c.index, c.pinned, c.view.is_some()])).collect::<List>(), uporzadkuj(l)]
    }
    fn laduje(&self) -> bool { self.all_tabs().iter().any(|t| !t.asleep.get() && t.views().iter().any(|v| testy::loading(&v.page.w))) }
    fn gotowe(&self) { pump(); poki(12000, || self.laduje()); wait(150); }
    fn cel(&self, n: &str) -> Option<QWidget> { Some(match n { "podgląd" => *self.preview.borrow().as_ref()?.w, "nakładka" => self.ov.borrow().as_ref()?.w, "okno" => self.w, "pasek" => self.strip.w, "bar" => *self.bar.w, "panel" => self.panel().w, "stos" => **self.stack, "asystent" | "komunikatory" => self.ai(n).w, _ => self.cur() }) }
    fn menu(&self) -> (QMenu, MenuTiles, MenuRow, QFrame) {
        let m = QMenu::new_Widget(self.w); m.setObjectName(b"t"); let sz = menu_search(|| log(list!["szukaj"])); menu_row_action(&m, &sz); let f = |l: fn() -> List| -> Option<Rc<dyn Fn()>> { Some(Rc::new(move || log(l()))) };
        let q = MenuTiles::new(&m); q.tile("plus", "Nowa karta", || log(list!["kafelek", 1]), Tile { tip: "Nowa karta (Ctrl+T)", ..Tile::default() }); q.tile("gear", "Ustawienia", || (), Tile::default()); q.tile("print", "Drukuj", || (), Tile { enabled: false, ..Tile::default() }); q.tile("moon", "Ciemny tryb", || log(list!["kafelek", 4]), Tile { tip: "x", checked: Some(true), ..Tile::default() });
        let s = QMenu::new_Widget(m); s.addAction("Pozycja").on_triggered(|_| log(list!["podmenu"])); q.tile("history", "Historia", || (), Tile { menu: Some(s), icon: Some(mini_icon("Wikipedia", "https://pl.wikipedia.org")), ..Tile::default() }); menu_row_action(&m, &q.w);
        menu_section(&m, "Ta strona"); let r = MenuRow::new("zoom", "Powiększ"); r.button(Chip { kind: "min", tip: "Pomniejsz", f: f(|| list!["wiersz", 1]), ..Chip::default() }); r.button(Chip { text: "100%", tip: "Przywróć", ..Chip::default() }).setMinimumWidth(52); r.button(Chip { kind: "plus", tip: "Powiększ", ..Chip::default() }); r.button(Chip { text: "Lewa", checked: Some(true), ..Chip::default() }); r.button(Chip { text: "Prawa", checked: Some(false), ..Chip::default() }); menu_row_action(&m, &r.w);
        m.addAction_Icon_s(&glyph("star"), "Zwykła pozycja"); menu_section(&m, "Żółta łódź"); (m, q, r, sz)
    }
    fn przewiniecie(&self, t: &Tab) -> List { t.views().iter().map(|v| js(v, "Math.round(scrollY)")).collect() }
    fn krok(&self, s: &V) {
        let a = |i: i64| s.at(i + 1); let n = |i: i64| a(i).i(); let x = |i: i64| a(i).s(); let t = |i: i64| self.t(n(i)); let side = |i: i64| self.t(n(0)).sides()[n(i) as usize].clone(); let k = s.at(0).s(); let sub = |v: List| self.krok(&v.into()); let b = self.bar.w;
        match k.as_str() {
            "nowa" => {
                let o = a(0); let t = self.new_tab(NewTab { container: o.get("kontener").s(), ws: o.get("ws").str().map(str::to_owned), group: o.get("grupa").s(), title: o.get("tytul").s(), lazy_url: url(&o.get("czeka").s()), activate: o.get("aktywna").b_or(true) });
                if let V::Dict(_) = o.get("podzial") { *t.pending_split.borrow_mut() = Some(url_v(&o.get("podzial")).d()); }
            }
            "idz" => t(0).go(&url(&x(1))), "post" => { let r = QWebEngineHttpRequest::new_Url_Method(&QUrl::new_s(&url(&x(1))), 1); r.setPostData(x(2).as_bytes()); t(0).load_request(&r); }
            "gotowe" => self.gotowe(), "czekaj" => wait(n(0) as u64), "zamknij" => self.close_tab(&t(0), a(1).truthy()), "przywroc" => self.restore(usize::try_from(a(0).i_or(-1)).ok()), "przypnij" => self.pin_tab(&t(0), a(1).truthy()), "aktywuj" => self.activate(&t(0).w),
            "przestrzen" => self.switch_ws(&x(0)), "uspij" => { t(0).sleep(); self.decorate(&t(0)); wait(120); } "ekran" => if a(1).truthy() { t(0).show_home() } else { t(0).show_web() },
            "podziel" => t(0).split_with(&url(&x(1)), if a(2) == V::Null { None } else { Some(a(2).truthy()) }), "strona" => { t(0).add_side(&url(&x(1))); } "przycisk" => match t(0).sides().get(n(1) as usize) { Some(s) => klik(&s.buttons()[n(2) as usize], 8, 8, 1), None => log(list!["WYJĄTEK", "IndexError('list index out of range')"]) },
            "naglowek" => klik(&side(1).w, 60, 12, 1), "wybierz" => { let l = side(1).list.get(); let p = luna_home::testy::item_rect(&l, &l.item(n(2))).center(); klik(&l.viewport(), p.x(), p.y(), 1); }
            "adres" => { let e = side(1).addr.get(); e.setText(&url(&x(2))); let k = QKeyEvent::new_Type_i_KeyboardModifier_s(6, Qt::Key::Key_Return, 0, "\r"); testy::send(&e, k.0); k.delete(); }
            "zamien" => t(0).swap_split(if a(1) == V::Null { None } else { Some(side(1)) }.as_ref()),
            "uchwyt" => { let h = testy::split_handle(&t(0).split().unwrap(), 1); let d = n(1); if d != 0 { mysz(&h, 2, 5, 100, 1); mysz(&h, 5, 5 + d, 100 + d, 1); mysz(&h, 3, 5 + d, 100 + d, 1); } else { mysz(&h, 4, 5, 100, 1); } }
            "koniec" => t(0).unsplit(), "razem" => t(0).set_scroll_sync(a(1).truthy()), "przewin" => { js(&t(0).views()[n(1) as usize], &format!("window.scrollTo(0,{});1", n(2))); wait(350); } "gdzie" => log(list!["przewinięcie", self.przewiniecie(&t(0))]), "wstecz" => t(0).web().unwrap().w.back(),
            "tab" => klik(&b, b.tabRect(n(0)).center().x(), 15, n(1)), "krzyzyk" => klik(&testy::close_button(&b, n(0)), 9, 9, 1), "pusto" => if n(0) != 4 { klik(&b, b.width() - 1, 1, n(0)) } else { klik(&self.strip.w, self.strip.w.width() - 5, 10, 4) },
            "ruch" => mysz(&b, n(0), n(1), n(2), n(3)), "najedz" => { mysz(&b, 5, b.tabRect(n(0)).center().x(), 15, 0); wait(560); } "zjedz" => { zdarzenie(&b, 11); pump(); } "miniatura" => { let p = QPixmap::new_i_i(260, 120); p.fill_Color(&col(&x(1))); *t(0).thumb.borrow_mut() = Some(p); }
            "nakladka" => { let o = self.ov(); let c = if a(0) == V::Null { None } else { Some(t(0)) }; o.start(c.as_ref(), &t(1)); let r3 = |x: f64| (x * 1000.0).round_ties_even() / 1000.0; *self.nad.borrow_mut() = t(1).weak();
                log(list!["nakładka", o.message(), o.zones().iter().map(|(r, z)| { let (k, i) = match z { Zone::Half(i) => (0, *i), Zone::Side(i) => (1, *i), Zone::Add(i) => (2, *i) }; V::from(list![r3(r.x()), r3(r.y()), r3(r.width()), r3(r.height()), k, i]) }).collect::<List>()]); }
            "nad" => { let o = self.ov(); let t = self.nad.borrow().up().unwrap(); let r = ciag(&o.w, n(0) as i32, (o.w.width() as f64 * a(1).f()) as i64, (o.w.height() as f64 * a(2).f()) as i64, &t); log(list!["nad", r, o.zone()]); pump(); }
            "obok" => { let o = self.ov(); testy::drag_leave(&o.w); log(list!["obok", o.zone()]); } "schowaj" => self.ov().stop(),
            "nastrone" => { let (s, t) = (side(1).w, t(2)); log(list!["na stronę", ciag(&s, 60, 50, 10, &t), ciag(&s, 63, 50, 10, &t)]); pump(); } "nawidok" => { let f = t(0).main().unwrap().w.focusProxy(); let t = t(1); log(list!["na widok", ciag(&f, 60, 50, 50, &t), ciag(&f, 63, 50, 50, &t)]); pump(); }
            "nalogo" => { let l = self.logo; log(list!["na logo", ciag(&l, 60, 5, 5, &t(0)), ciag(&l, 63, 5, 5, &t(0))]); pump(); }
            "duch" => { let th = a(1).str().filter(|c| !c.is_empty()).map(|c| { let p = QPixmap::new_i_i(260, 160); p.fill_Color(&col(c)); p }); let (pm, h) = tab_ghost(&SplitDropOverlay::title(Some(&t(0))), &tab_icon(t(0).icon().as_ref(), None, false), th.as_ref(), a(2).f()); pm.setDevicePixelRatio(1.0); save(&x(3), &pm); log(list!["chwyt", h.x(), h.y()]); }
            "panel" => { let p = self.panel(); p.w.setVisible(a(0).truthy()); p.rebuild(); pump(); }
            "wpanelu" => {
                let p = self.panel(); let tr = p.tree; let its = testy::tree_items(&tr); let it = its[n(0) as usize]; let c = testy::tree_rect(&tr, &it).center();
                match n(1) { 1 => klik(&tr.viewport(), c.x(), c.y(), 1), 2 => testy::menu_at(&tr, c.x(), c.y()), m => { it.setExpanded(m == 4); log(list!["zwinięte", self.store.settings.get("tab_groups").d()]); } }
                log(list!["panel", testy::tree_items(&tr).iter().map(|i| { let (e, tip) = testy::tree_info(i); V::from(list![i.text(0), tip, e, i.0 == tr.currentItem().0]) }).collect::<List>(), p.title.text()]);
            }
            "wpaneluprzycisk" => { let q = testy::tool_buttons(&self.panel().w)[n(0) as usize]; if n(1) == 1 { klik(&q, 8, 8, 1) } else { testy::menu_at(&q, 2, 2) } }
            "tlo" => { self.store.settings.set("bg", a(0)); self.bg.recompute(); for t in self.all_tabs() { t.frame_margins(); } for t in self.all_tabs() { for v in t.views() { if let Some(c) = PageCorners::of(&v) { c.place(); } } } pump(); }
            "cecha" => self.store.settings.sub("features").set(&x(0), a(1)), "rozmiar" => { self.w.resize_i_i(n(0), n(1)); pump(); wait(60); }
            "obraz" => { for t in self.all_tabs() { t.home.clock.setText("12:00"); t.home.date.setText("poniedziałek"); } let c = self.cel(&x(1)); wait(60); self.bg.recompute(); pump(); match c.filter(|c| c.isVisible()) { Some(c) => save(&x(0), &c.grab()), None => log(list!["niewidoczne", x(0)]) } }
            "menu" => {
                let (m, q, r, _) = self.menu(); m.ensurePolished(); m.popup(&QPoint::new_i_i(100, 100)); pump(); save(&x(0), &m.grab()); log(list!["menu", m.width(), m.height()]); klik(&testy::tool_buttons(&r.w)[0], 5, 5, 1); klik(&testy::tool_buttons(&q.w)[3], 9, 9, 1); wait(20); log(list!["menu widoczne", m.isVisible()]);
                MenuTiles::set_compact(true); let (m2, _, _, sz) = self.menu(); MenuTiles::set_compact(false); m2.popup(&QPoint::new_i_i(100, 100)); pump(); save(&(x(0) + "_nizsze"), &m2.grab()); klik(&sz, 9, 9, 1); m2.close(); m.deleteLater(); m2.deleteLater();
            }
            "ai" => { let o = if x(0) == "asystent" { "komunikatory" } else { "asystent" }; self.ai(o).w.hide(); self.ai(&x(0)).w.setVisible(a(1).truthy()); pump(); } "aiwybor" => { let p = self.ai(&x(0)); let q = p.picks().into_iter().find(|q| q.0 == x(1)).unwrap().1; klik(&q, 8, 8, 1); wait(700); }
            "ailista" => { let p = self.ai("k"); p.show_overview(); wait(900); log(list!["komunikatory", p.rows().iter().map(|r| V::from(list![r.name.as_str(), r.sub.borrow().clone(), r.count.get()])).collect::<List>()]); }
            "ainajazd" => { let r = self.ai("k").rows()[n(0) as usize].w; if a(1).truthy() { testy::enter(&r, 5, 5) } else { zdarzenie(&r, 11) } pump(); } "ailicznik" => { let p = self.ai("k"); let r = p.rows()[n(0) as usize].clone(); r.count.set(n(1)); r.w.update(); p.update_ctx(); } "aiwiersz" => { klik(&self.ai("k").rows()[n(0) as usize].w, 9, 9, 1); wait(600); }
            "aistan" => { let p = self.ai(&x(0)); let st = &self.store.settings; log(list!["panel ai", p.provider(), p.views().iter().map(|v| V::from(v.0.as_str())).collect::<List>(), p.current().map(|v| bez(&v.url())), p.hint.text(), testy::props(&p.hint).3, p.picks().iter().map(|q| V::from(list![q.0.as_str(), q.1.isChecked()])).collect::<List>(), !testy::props(&p.picks_box).0, !testy::props(&p.switch.w).0, p.provider_for(&url(&x(1))), st.get("webapps"), st.get("webapps_known")]); }
            "aimenu" => { let m = QMenu::new(); self.ai(&x(0)).more_menu(&m); log(list!["menu ai", testy::actions(&m).iter().map(|s| V::from(s.rsplit_once('|').unwrap().0)).collect::<List>()]); testy::trigger(&m, n(1)); pump(); } "aiotworz" => { self.ai(&x(0)).open_in_panel(&url(&x(1))); wait(700); } "aizamknij" => self.ai(&x(0)).close_app(&x(1)), "aiusun" => { self.ai(&x(0)).remove_app(&x(1)); wait(400); }
            "aidodaj" => { odpowiedzi(a(0).l().iter().map(|v| v.str().map(url)).collect()); self.ai("k").add_app(); wait(400); } "aikopiuj" => { self.ai("asystent").copy_page(); wait(300); log(list!["schowek", bez(&QGuiApplication::clipboard().text())]); }
            "przelacznik" => { let p = self.ai(&x(0)).switch.clone(); klik(&p.w, n(1), 10, 1); p.slide_in(n(2)); wait(400); } "zwolnij" => self.ai(&x(0)).release(),
            "rogi" => log(list!["rogi", PageCorners::of(&t(0).main().unwrap()).unwrap().parts().iter().map(|w| V::from(rogi(w))).collect::<List>()]),
            "czytaj" => {
                let rl = ReadLater::get(); rl.set_items(a(0).deep().l()); let _ = std::fs::create_dir_all(data_file(".luna_offline")); for i in rl.items().iter() { if i.get("id").s().starts_with('o') { std::fs::write(rl.offline_path(&i.d()), "x").unwrap(); } }
                let d = ReadLaterDialog::new(Rc::new(self.clone())); d.w.show(); pump(); save(&x(1), &d.w.grab());
                for s in a(2).l().iter() {
                    if s.at(0) != V::Null { d.list.setCurrentRow(s.at(0).i()); } let bt = d.buttons(); klik(&bt[s.at(1).i() as usize], 9, 9, 1); pump();
                    log(list!["lista", (0..d.list.count()).map(|j| V::from(d.list.item(j).text())).collect::<List>(), bt.iter().map(|b| V::from(b.isEnabled())).collect::<List>(), bt[2].text(), rl.items().iter().map(|i| V::from(list![i.get("id"), i.get("read")])).collect::<List>()]);
                }
                save(&(x(1) + "_po"), &d.w.grab()); d.w.close(); d.w.deleteLater(); let mut f: Vec<String> = std::fs::read_dir(data_file(".luna_offline")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect(); f.sort(); log(list!["plik", std::fs::read_to_string(data_file(".luna_do_przeczytania.json")).unwrap_or_default(), f]);
            }
            "dodajdoczytania" => { let rl = ReadLater::get(); let it = rl.add(&t(0).main().unwrap()); wait(900); log(list!["dodano", bez(&it.get("url").s()), it.get("title"), it.get("read"), it.get("id").s().len(), rl.unread().len(), rl.offline_path(&it).exists()]); rl.remove(&it); log(list!["usunięto", rl.items().len(), rl.offline_path(&it).exists()]); }
            "zakreslenia" => {
                Highlights::set_data(a(0).deep().d()); let d = HighlightsDialog::new(Rc::new(self.clone())); d.w.show(); pump(); save(&x(1), &d.w.grab());
                for s in a(2).l().iter() { if s.at(0) != V::Null { d.list.setCurrentRow(s.at(0).i()); } press_button(&d.w, if s.at(1).i() == 0 { "Otwórz stronę" } else { "Usuń zaznaczone" }); pump(); log(list!["zakreślenia", (0..d.list.count()).map(|j| V::from(d.list.item(j).text())).collect::<List>(), V::from(Highlights::data()).dumps(None)]); } d.w.close(); d.w.deleteLater();
            }
            "kursor" => { let f = self.central; let (w, h) = (dane("okno").at(0).i(), dane("okno").at(1).i()); let r = [(2, 2), (2, 300), (300, 2), (w - 2, 2), (2, h - 2), (w - 2, h - 2), (300, 300), (w - 2, 300), (300, h - 2)].map(|(x, y)| { mysz(&f, 5, x, y, 0); V::from(testy::props(&f).2) }); log(list!["kursor", r.to_vec()]); }
            "ikony" => { let ic = mini_icon("Wikipedia", "https://pl.wikipedia.org"); for (i, d) in [None, Some("#27c46b"), Some("#f0a020")].into_iter().enumerate() { save(&format!("stan_{i}"), &status_icon(&ic, d).pixmap_i_i(44, 44)); } log(list!["kolory", a(0).l().iter().map(|c| V::from(css_color(&c.s()).name())).collect::<List>()]); }
            "dzwiek" => { poki(6000, || t(0).audible() != a(1).truthy()); log(list!["słychać", t(0).audible()]); }
            "plik" => { testy::flush_deletes(); self.store.save_settings(); wait(700); let mut d = json_loads(&std::fs::read_to_string(data_file(".luna_ustawienia.json")).unwrap()).unwrap(); posortuj(&mut d); log(list!["ustawienia", bez(&d.dumps(None))]); }
            "prywatne" => self.prywatne.set(a(0).truthy()), "klikstrona" => { let f = t(0).main().unwrap().w.focusProxy(); let m = if a(2).truthy() { 0x02000000 } else { 0 }; myszm(&f, 5, 60, 60, 0, m); wait(100); myszm(&f, 2, 60, 60, n(1), m); myszm(&f, 3, 60, 60, n(1), m); wait(700); }
            "stan" | "rogi_brak" | "swobodnie" => (),
            "los" => {
                let (op, X, Y, z) = (x(0), n(1), n(2), n(3)); let c = self.stack.count(); let (i, j) = (X % c, Y % c); let t = self.t(i); let sd = t.sides(); let m = sd.len() as i64; let si = if m > 0 { z % m } else { 0 }; let A = format!("http://127.0.0.1:{}/s?t=L{X}{Y}&h={}", port(), X * 100); let yy = Y % 2 == 1;
                let s = |i: i64| sd[i as usize].clone();
                match op.as_str() {
                    "nowa" => sub(list!["nowa", dict! {"aktywna" => yy, "grupa" => ["", "G"][(z % 2) as usize], "kontener" => if X % 7 == 0 { "praca-1" } else { "" }, "ws" => if Y % 5 == 0 { Some("Praca") } else { None }}]), "czeka" => sub(list!["nowa", dict! {"aktywna" => false, "tytul" => format!("Czeka {X}"), "czeka" => A}]),
                    "idz" => t.go(&A), "zamknij" if c > 1 => self.close_tab(&t, yy), "przypnij" => self.pin_tab(&t, !t.pinned.get()), "przywroc" => self.restore(None), "aktywuj" => self.activate(&t.w), "uspij" => { self.gotowe(); if !self.is_cur(&t) { sub(list!["uspij", i]); } } "ekran" => sub(list!["ekran", i, yy]),
                    "przestrzen" => self.switch_ws(["Główna", "Praca"][(X % 2) as usize]), "podziel" => t.split_with(if yy { "" } else { &A }, [None, Some(true), Some(false)][(z % 3) as usize]), "strona" => { t.add_side(if yy { "" } else { &A }); }
                    "przycisk" if m > 0 => { self.gotowe(); s(si).buttons()[(Y % 6) as usize].click(); } "naglowek" if m > 0 => sub(list!["naglowek", i, si]), "wybierz" if m > 0 && !s(si).addr.get().is_null() => { self.gotowe(); let l = s(si).list.get(); if l.count() > 0 { testy::item_clicked(&l, Y % l.count()); } }
                    "adres" if m > 0 && !s(si).addr.get().is_null() => sub(list!["adres", i, si, A]), "zamien" => { self.gotowe(); t.swap_split(if m > 0 && yy { Some(s(si)) } else { None }.as_ref()); } "koniec" => t.unsplit(), "razem" => t.set_scroll_sync(yy), "tab" => b.setCurrentIndex(i), "krzyzyk" if c > 1 && !t.pinned.get() => testy::close_button(&b, i).click(), "przeciagnij" => b.moveTab(i, j),
                    "nastrone" if m > 0 => { self.gotowe(); sub(list!["nastrone", i, si, j]); } "nawidok" if t.main().is_some() => { self.gotowe(); self.drop_tab_on_view(&t.main().unwrap(), Some(tab_any(self.t(j)))); } "upusc" => { self.gotowe(); sub(list!["nakladka", self.stack.currentIndex(), j]); sub(list!["nad", 60, a(4), a(5)]); sub(list!["nad", 63, a(4), a(5)]); self.ov().stop(); }
                    _ => log(list!["pominięto"]),
                }
                pump(); self.gotowe();
            }
            x => panic!("nieznany krok {x}"),
        }
    }
}
/// Strona zmieniła adres, ale nie zgłosiła jeszcze końca wczytywania.
fn czeka() -> bool { LOG.with(|l| { let l = l.borrow(); l.iter().any(|x| x.at(0) == "adres" && !l.iter().any(|y| y.at(0) == "wczytana" && y.at(3) == x.at(1))) }) }
fn posortuj(v: &mut V) { match v { V::Dict(d) => { let mut i = d.items(); i.sort_by(|a, b| a.0.cmp(&b.0)); *v = i.into_iter().map(|(k, mut x)| { posortuj(&mut x); (k, x) }).collect::<Dict>().into(); } V::List(l) => *v = l.iter().map(|mut x| { posortuj(&mut x); x }).collect::<List>().into(), _ => () } }
fn odpowiedzi(v: Vec<Option<String>>) { single_shot(60, move || {
    let Some(d) = luna_home::testy::input_opis() else { return }; let d: Vec<&str> = d.splitn(3, '|').collect(); log(list!["pytanie", d[0], d[1], bez(d[2])]); if v.len() > 1 { odpowiedzi(v[1..].to_vec()); } luna_home::testy::input(v[0].as_deref()); }) }
/// Wycieki: karty (też podzielone, uśpione, przenoszone) otwierane i zamykane – potem nie zostaje żaden obiekt.
fn wycieki(o: &Okno) {
    let zyje = Rc::new(Cell::new(0i64)); let sledz = |x: &QObject| { zyje.set(zyje.get() + 1); let z = zyje.clone(); x.on_destroyed(move |_| z.set(z.get() - 1)); }; let mut slabe: Vec<W<Tab>> = vec![]; let mut strony = 0;
    let A = |t: &str| format!("http://127.0.0.1:{}/s?t={t}", port()); o.new_tab(NewTab { activate: true, ..NewTab::default() }); o.krok(&list!["panel", true].into()); o.ov().stop(); let mut licz: Vec<i64> = vec![]; let porzadek = || { wait(60); testy::flush_deletes(); pump(); testy::flush_deletes(); }; let mut rc = vec![];
    for r in 0..12 {
        let mut ts = vec![]; for k in 0..4 { let t = o.new_tab(NewTab { activate: k % 2 == 0, container: if k == 3 { "praca-1".into() } else { String::new() }, ..NewTab::default() }); t.go(&A(&format!("w{r}{k}"))); sledz(&t.w); slabe.push(t.weak()); ts.push(t); }
        o.gotowe(); ts[0].split_with("", None); let s = ts[0].sides()[1].clone(); ts[0].adopt_tab(&s, &ts[1]); ts[0].add_side(&A("trzecia")); ts[0].set_scroll_sync(true); o.gotowe(); ts[2].sleep(); ts[2].wake(); o.panel().rebuild();
        for t in &ts { for v in t.views() { sledz(&v.w); sledz(&v.page.w); strony += 1; } } drop(s); for t in ts { if t.exists() && o.nr(&t) >= 0 { o.close_tab(&t, r % 3 == 0); } }
        for c in o.closed.take() { if let Some(v) = c.view { v.w.deleteLater(); } } porzadek(); o.panel().rebuild(); porzadek(); licz.push(testy::children(&o.w)); rc.push(Rc::strong_count(&o.0) as i64); LOG.with(|l| l.borrow_mut().clear());
    }
    let zywe = slabe.iter().filter(|t| t.up().is_some()).count(); let profile = luna_page::luna_pages().len(); let dobrze = zyje.get() == 0 && zywe == 0 && licz[1..].iter().all(|x| *x == licz[1]) && rc[1..].iter().all(|x| *x == rc[1]);
    println!("WYCIEKI: kart {}, stron {strony}; zostało obiektów Qt {}, danych kart {zywe}, stron {profile}; dzieci okna po rundach {licz:?}; uchwyty okna {rc:?}: {}", slabe.len(), zyje.get(), if dobrze { "BRAK WYCIEKÓW" } else { "BŁĄD" });
    // zamknięcie okna: okno i wszystkie karty znikają, okno wypada z listy okien
    let n = browser_windows().len(); let (st, w) = (o.store.clone(), Okno::new(&o.store, 800, 600)); let slabe_o = w.weak(); let t = w.new_tab(NewTab { activate: true, ..NewTab::default() }); t.go(&A("okno")); w.w.show(); w.gotowe(); w.krok(&list!["ai", "asystent", true].into()); w.ai("asystent").ensure(); wait(500); let tw = t.weak(); drop(t); let qw = w.w; w.w.close(); drop(w); qw.deleteLater(); porzadek(); drop(st);
    println!("OKNO: dane okna {}, karta {}, okien {} → {}, stron {}: {}", slabe_o.up().is_some(), tw.up().is_some(), n, browser_windows().len(), luna_page::luna_pages().len(), if slabe_o.up().is_none() && tw.up().is_none() && !living(qw.0) && browser_windows().len() == n && luna_page::luna_pages().len() == profile { "BRAK WYCIEKÓW" } else { "BŁĄD" });
}
fn main() {
    let home = std::env::var("USERPROFILE").or(std::env::var("HOME")).unwrap_or_default(); assert!(home.contains("Temp") || home.contains("scratchpad"), "tylko tymczasowy katalog domowy");
    let a: Vec<String> = std::env::args().skip(1).collect(); match a.first().map(String::as_str) { Some("pek") => return pek::main(app_new(&["luna".into()]), &a[1]), Some("pek-los") => return pek::los(app_new(&["luna".into()]), &a[1], &a[2]), _ => () }
    let arg = |i: usize| std::env::args().nth(i).expect("KROKI.json KATALOG PORT"); let out: PathBuf = arg(2).into(); std::fs::create_dir_all(&out).unwrap(); OUT.with(|o| *o.borrow_mut() = out.clone()); PORT.with(|p| *p.borrow_mut() = arg(3));
    DANE.with(|d| *d.borrow_mut() = json_loads(&std::fs::read_to_string(arg(1)).unwrap()).unwrap()); let app = app_new(&["luna".into()]); testy::setup(); luna_ui::load_local_fonts(); app.setStyleSheet(&full_style());
    let p = txt::PROVIDERS().d(); p.clear(); for (k, v) in dane("ai").d().items() { p.set(&k, url(&v.s())); } home_hooks(|h| *h.http.borrow_mut() = Some(Rc::new(|_, _| true)));
    let puste: Vec<String> = txt::ENGINES().d().values().iter().map(|v| v.s()).chain(["https://pl.wikipedia.org".into(), url("http://127.0.0.1:{P}/")]).collect(); let _ = std::fs::create_dir_all(data_file(".luna_ikony")); for u in puste { let f = icon_path(&u); let _ = std::fs::create_dir_all(f.parent().unwrap()); std::fs::write(f, "").unwrap(); }   // bez pytania sieci o ikony
    let store = Store::new(); store.settings.clear(); store.settings.update(&dane("ustawienia").d()); store.set_items(List::new()); store.set_recent(List::new()); store.set_history(List::new());
    let o = Okno::new(&store, dane("okno").at(0).i(), dane("okno").at(1).i()); o.w.show(); o.w.activateWindow(); store.save_settings(); let kroki = dane("kroki").l(); let mut f = String::new();
    if std::env::var_os("WYCIEKI").is_some() { wycieki(&o); exit_process(0); }
    let mut swobodnie = false; for (i, s) in kroki.iter().enumerate() { o.krok(&s); pump(); if s.at(0) == "swobodnie" { swobodnie = s.at(1).truthy(); } else if !swobodnie && { wait(20); poki(1500, czeka); o.laduje() } { o.gotowe(); } testy::flush_deletes(); f += &format!("{}\n{}\n", V::from(list![i, &s]).dumps(None), V::from(o.stan()).dumps(None)); std::fs::write(out.join("stan.txt"), &f).unwrap(); }
    std::fs::write(out.join("info.json"), "{\"style\": \"\"}").unwrap(); println!("kroków {}", kroki.len()); let _ = window_texts(&o.w, false); exit_process(0);
}
