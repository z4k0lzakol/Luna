//! Karta przeglądarki.
use crate::{ext::*, *};
use luna_base::{normalize, now, txt::{self, PAGE_GAP}, Store};
use luna_core::{qt::*, *};
use luna_home::{HomeBrowser, HomePage};
use luna_page::{js_str, safe_js, WebView, PW_KEY};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};
use {QWebEnginePageE::LifecycleState as Life, Qt::Orientation};

class! {
    /// Karta: ekran główny, a po wejściu na stronę – widok WWW (tworzony leniwie). Należy do przestrzeni roboczej,
    /// opcjonalnie do grupy i kontenera; może mieć podział ekranu (druga strona obok) i może zostać uśpiona.
    pub struct Tab(QStackedWidget) {
        pub home: HomePage, br: Br,
        /// Zakładane przez okno: tytuł, ikona, przestrzeń, grupa, przypięcie i miniatura z ostatniego opuszczenia karty.
        pub title: RefCell<String>, pub icon: RefCell<Option<QIcon>>, pub ws: RefCell<String>, pub group: RefCell<String>, pub container: RefCell<String>, pub pinned: Cell<bool>, pub thumb: RefCell<Option<QPixmap>>,
        pub asleep: Cell<bool>,
        /// Adres (i podział) wczytywany dopiero po wejściu na kartę; "" – nic nie czeka.
        pub pending: RefCell<String>, pub pending_split: RefCell<Option<Dict>>,
        /// Kiedy karta była ostatnio używana (sekundy od 1970).
        pub last_active: Cell<f64>,
        /// Podział ekranu: strony przewijają się razem.
        pub scroll_sync: Cell<bool>,
        main: RefCell<Option<WebView>>, split: Cell<QSplitter>, sides: RefCell<Vec<SplitSide>>, act: Cell<i64>,
    }
}
fn upcast(b: Rc<dyn TabBrowser>) -> Rc<dyn HomeBrowser> { b }
fn vert_of(o: bool) -> i64 { if o { Orientation::Vertical } else { Orientation::Horizontal } }
impl Tab {
    /// Odstęp strony WWW od krawędzi obszaru roboczego (jak w filmie).
    pub const PAGE_MARGIN: i64 = 10;
    /// Podział ekranu: 2 albo 3 strony.
    pub const MAX_SIDES: usize = 3;
    pub fn new(store: &Store, browser: Rc<dyn TabBrowser>, ws: &str, group: &str, container: &str) -> Tab {
        let w = QStackedWidget::new(); subclass(&w, "Tab"); let home = if container == luna_base::txt::PRIVATE { HomePage::private(store) } else { HomePage::take(store) }; w.addWidget(home.w);
        let me = Tab::make(w, home.clone(), Br::new(browser.clone(), &w), RefCell::default(), RefCell::new(None), RefCell::new(ws.into()), RefCell::new(group.into()), RefCell::new(container.into()), Cell::new(false), RefCell::new(None),
            Cell::new(false), RefCell::default(), RefCell::new(None), Cell::new(now()), Cell::new(false), RefCell::new(None), Cell::new(QSplitter::null()), RefCell::default(), Cell::new(0));
        home.attach_suggest(upcast(browser)); home.opened.connect(w, bind!(me, |u| me.go(&u)));
        w.on_currentChanged(bind!(me, |_i| me.frame_margins())); w.set_paintEvent(bind!(me, |_e| if !me.on_home() && bg_mode() != "stars" { Pt::widget(&me.w).fillRect_Rect_Color(&me.w.rect(), &col(PAGE_GAP)); }));
        me.frame_margins(); me
    }
    /// Czy karta jeszcze istnieje (nie została usunięta).
    pub fn exists(&self) -> bool { alive(self.w.0) }
    pub fn browser(&self) -> Option<Rc<dyn TabBrowser>> { self.br.get() }
    pub fn title_text(&self) -> String { self.title.borrow().clone() }
    pub fn icon(&self) -> Option<QIcon> { self.icon.borrow().clone() }
    pub fn split(&self) -> Option<QSplitter> { Some(self.split.get()).filter(|s| !s.is_null()) }
    /// Strony podziału; pusta lista – karta bez podziału.
    pub fn sides(&self) -> Vec<SplitSide> { self.sides.borrow().clone() }
    /// Numer aktywnej strony podziału.
    pub fn active_side(&self) -> i64 { self.act.get() }
    /// Aktywna strona podziału.
    pub fn current_side(&self) -> Option<SplitSide> { usize::try_from(self.act.get()).ok().and_then(|i| self.sides.borrow().get(i).cloned()) }
    /// `_frame_margins()`: wołać też po zmianie tła (razem z `PageCorners::place`).
    pub fn frame_margins(&self) {
        let framed = matches!(bg_mode().as_str(), "night" | "stars");   // wygląd z filmu: ekran główny też leży w zaokrąglonej ramce
        let m = if !self.on_home() || framed { Self::PAGE_MARGIN } else { 0 }; self.w.setContentsMargins(m, m, m, m); self.w.update();
    }
    /// Główna (lewa / górna) strona karty – od niej karta bierze tytuł i ikonę, ją zapisuje sesja.
    pub fn main(&self) -> Option<WebView> { self.main.borrow().clone().filter(|v| v.exists()) }
    fn set_main(&self, v: Option<WebView>) { let old = self.main.replace(v); drop(old); }
    /// Strona, na którą działają pasek adresu i przyciski: przy podziale ekranu – aktywna (ostatnio kliknięta);
    /// gdy aktywna strona podziału jest jeszcze pusta, polecenia (drukuj, powiększ, czytanie…) działają na drugą.
    pub fn web(&self) -> Option<WebView> {
        let s = self.sides(); if s.is_empty() { return self.main(); }
        self.current_side().and_then(|s| s.view()).or_else(|| s.iter().find_map(|s| s.view()))
    }
    /// Aktywna strona podziału czeka na wybór (pasek adresu pokazuje wtedy puste pole).
    pub fn side_empty(&self) -> bool { self.current_side().is_some_and(|s| s.view().is_none()) }
    /// `t.main.url()`, gdy karta pokazuje stronę, albo adres czekający na wczytanie; "" – ekran główny.
    pub fn page_url(&self) -> String {
        let p = self.pending.borrow().clone(); if !p.is_empty() { return p; } if self.on_home() { return String::new(); } self.main().map(|v| v.url()).unwrap_or_default()
    }
    /// `_web_widget()`: podział ekranu albo pojedyncza strona (do miniatury karty).
    pub fn web_widget(&self) -> Option<QWidget> { self.split().map(|s| **s).or_else(|| self.main().map(|v| *v.w)) }

    /// Sygnały kierujemy przez właściciela widoku, więc widok można przenieść do innej karty bez przeładowania strony.
    fn new_view(&self) -> WebView { let c = self.container.borrow().clone(); let v = WebView::new(Nil, &c); self.wire(&v); v }
    /// `_wire(widok)`: podłącza gotowy widok (np. z wyskakującego okna) do karty; potem `adopt_view`.
    pub fn wire(&self, v: &WebView) {
        fn on(v: &WebView, f: impl FnOnce(&Tab, &Rc<dyn TabBrowser>)) { if let Some(t) = owner_tab(v) && let Some(b) = t.browser() { f(&t, &b); } }
        v.set_owner(Some(TabLink::new(self))); PageCorners::new(&v.w); let v = v.clone(); let (w, p) = (v.w, &v.page);
        v.link_requested.connect(w, bind!(v, |u| on(&v, |t, b| { let c = t.container.borrow().clone(); b.open_url_new_tab(&u, &c) })));
        p.w.on_recentlyAudibleChanged(bind!(v, |_a| on(&v, |_, b| b.audio_changed())));
        w.on_titleChanged(bind!(v, |s| on(&v, |t, b| { if t.main().as_ref() == Some(&v) && !t.on_home() { b.on_title(t, &s); } t.side_refresh(&v); })));
        w.on_urlChanged(bind!(v, |u| on(&v, |t, b| { if t.web().as_ref() == Some(&v) && !t.side_empty() { b.on_url(t, &u); } t.side_refresh(&v); })));
        w.on_iconChanged(bind!(v, |i| on(&v, |t, b| { if t.main().as_ref() == Some(&v) && !t.on_home() { b.on_icon(t, &i); } t.side_refresh(&v); })));
        w.on_loadFinished(bind!(v, |ok| on(&v, |t, b| b.on_loaded(t, ok, &v))));
        w.on_loadStarted(bind!(v, | | on(&v, |t, b| b.on_load_started(t, &v))));
        w.on_urlChanged(bind!(v, |u| on(&v, |_, b| b.on_view_url(&v, &u))));   // też nawigacje SPA (YouTube)
        p.sb_skipped.connect(w, bind!(v, |d| on(&v, |_, b| b.on_sponsor_skipped(&v, &d))));
        p.peek_requested.connect(w, bind!(v, |u| on(&v, |_, b| b.peek(&u, &v.container))));
        p.pw_captured.connect(w, bind!(v, |d| on(&v, |_, b| b.on_pw(&d))));
        p.form_event.connect(w, bind!(v, |d| on(&v, |_, b| b.on_form(&v, &d))));
        p.draft_event.connect(w, bind!(v, |d| on(&v, |_, b| b.on_draft(&v, &d))));
        p.call_event.connect(w, bind!(v, |c| on(&v, |_, b| b.on_call(&v, c))));
        p.extra_event.connect(w, bind!(v, |d| on(&v, |_, b| b.on_extra(&v, &d))));
        p.reader_state.connect(w, bind!(v, |d| on(&v, |_, b| b.on_reader(&v, &d))));
    }
    /// Główna strona karty = lewa/górna strona podziału (po podmianie tej strony – nowy tytuł i ikona karty).
    fn sync_main(&self) {
        let Some(first) = self.sides.borrow().first().cloned() else { return }; let v = first.view(); if v == self.main() { return; }
        self.set_main(v.clone()); if let (Some(v), Some(b)) = (v, self.browser()) { b.on_title(self, &v.w.title()); b.on_icon(self, &v.icon()); }
    }
    fn side_refresh(&self, v: &WebView) { for s in self.sides() { if s.view().as_ref() == Some(v) { s.refresh(); } } }
    fn refresh_sides(&self) { for s in self.sides() { s.refresh(); } }
    fn sidebars_soon(&self) { if let Some(b) = self.browser() { b.update_sidebars_soon(); } }
    fn has(&self, side: &SplitSide) -> bool { self.sides.borrow().contains(side) }
    fn ensure_main(&self) -> WebView { if let Some(v) = self.main() { return v; } let v = self.new_view(); self.set_main(Some(v.clone())); self.w.addWidget(v.w); v }

    /// Otwiera adres (albo szukany tekst) w karcie; przy podziale – w aktywnej stronie.
    pub fn go(&self, url: &str) {
        self.pending.borrow_mut().clear(); let sides = self.sides();
        if let Some(last) = sides.last() {
            let s = self.current_side().unwrap_or_else(|| last.clone());
            match s.view() { None => self.load_side(&s, url), Some(v) => { v.w.setUrl(&QUrl::new_s(&normalize(url))); self.w.setCurrentWidget(self.split.get()); } }
            self.sidebars_soon(); return;
        }
        let v = self.ensure_main(); v.w.setUrl(&QUrl::new_s(&normalize(url))); self.show_web(); self.sidebars_soon(); if let Some(b) = self.browser() { b.on_url(self, &v.w.url()); }   // adres przyszedł, gdy widać było jeszcze ekran główny
    }
    /// Strona z zapytaniem POST (np. obraz do Google Lens).
    pub fn load_request(&self, req: &QWebEngineHttpRequest) {
        self.pending.borrow_mut().clear(); let v = self.ensure_main(); v.w.load_WebEngineHttpRequest(req); self.swap(&v.w); self.sidebars_soon();
    }
    /// Przyjmuje gotową stronę z innej karty (bez przeładowania).
    pub fn adopt_view(&self, v: &WebView) {
        v.set_owner(Some(TabLink::new(self))); self.set_main(Some(v.clone())); self.w.addWidget(v.w); self.w.setCurrentWidget(v.w);
        if let Some(b) = self.browser() { b.on_title(self, &v.w.title()); b.on_icon(self, &v.icon()); }
    }
    pub fn show_home(&self) { self.swap(&self.home.w); self.sidebars_soon(); }
    pub fn show_web(&self) { if let Some(w) = self.web_widget() { self.swap(&w); } }
    /// Zmiana widoku karty; przejście ekran główny ↔ strona bez przeskoku układu okna.
    fn swap(&self, to: &QWidget) {
        let b = if (to.0 == self.home.w.0) != self.on_home() { self.browser() } else { None };
        if let Some(b) = &b { b.view_change(self, false); } self.w.setCurrentWidget(*to); if let Some(b) = &b { b.view_change(self, true); }
    }
    pub fn on_home(&self) -> bool { self.w.currentWidget().0 == self.home.w.0 }

    /// Zabiera główną stronę z zamykanej karty (`_remember_closed`): widok bez rodzica i bez właściciela, gotowy do uśpienia
    /// i do późniejszego `adopt_view`. Wołać po `saved()`.
    pub fn take_main(&self) -> Option<WebView> {
        let v = match self.sides().first() { Some(s) => s.take_view(), None => self.main().inspect(|v| self.w.removeWidget(v.w)) }; self.set_main(None);
        if let Some(v) = &v { v.set_owner(None); v.w.setParent(Nil); } v
    }

    // --- podział ekranu (dwie równorzędne strony w jednej karcie) ---
    fn picture(&self) -> Option<QPixmap> { self.w.isVisible().then(|| self.w.grab()) }
    fn wipe_soon(&self, pm: Option<QPixmap>) {   // po ułożeniu okna
        let me = self.clone(); single_shot(0, bind!(me, | | if let (true, Some(pm), Some(sp), Some(last)) = (me.exists(), &pm, me.split(), me.sides().last()) { wipe_split(&me.w, &sp, &last.w, pm, 380); }));
    }
    fn even_sizes(&self) { let n = self.sides.borrow().len(); if let Some(s) = self.split() { s.set_sizes(&vec![10000; n]); } }
    /// Dzieli ekran; `url` – adres drugiej strony ("" – pusta), `vertical` None – układ według kształtu okna.
    pub fn split_with(&self, url: &str, vertical: Option<bool>) {
        let Some(main) = self.main() else { return };
        if self.split().is_none() {
            let pm = self.picture();   // obraz pojedynczej strony – do płynnego odsłonięcia
            let vert = vertical.unwrap_or_else(|| (self.w.width() as f64) < self.w.height() as f64 * 0.9);   // wąskie okno albo monitor w pionie → strony jedna pod drugą
            let sp = split_view(vert_of(vert)); self.split.set(sp); self.w.removeWidget(main.w);
            let a = SplitSide::new(self, Some(&main)); self.sides.borrow_mut().push(a.clone()); let b = SplitSide::new(self, None); self.sides.borrow_mut().push(b.clone());
            sp.addWidget(a.w); sp.addWidget(b.w); self.even_sizes(); self.w.addWidget(sp); self.act.set(-1); self.set_active_side(&b); self.wipe_soon(pm);
        }
        let second = self.sides.borrow().get(1).cloned();
        if let (false, Some(s)) = (url.is_empty(), second) { match s.view() { None => self.load_side(&s, url), Some(v) => v.w.setUrl(&QUrl::new_s(&normalize(url))) } }
        self.w.setCurrentWidget(self.split.get()); self.refresh_sides();
        if let Some(b) = self.browser() { b.sync_address(); b.update_sidebars_soon(); b.decorate(self); }
    }
    pub fn set_scroll_sync(&self, on: bool) {
        let sides = self.sides(); let on = on && !sides.is_empty(); self.scroll_sync.set(on);
        for s in sides { if let Some(v) = s.view() { safe_js(&v.w, &if on { txt::SCROLL_SYNC_JS.replace("%K%", &js_str(PW_KEY.as_str())) } else { txt::SCROLL_SYNC_OFF_JS.into() }); } s.refresh(); }
    }
    /// Strona `v` przewinęła się do r (0…1) – pozostałe idą za nią.
    pub fn sync_scroll_from(&self, v: &WebView, r: f64) {
        if !self.scroll_sync.get() { return; } let r = r.min(1.0).max(0.0);
        for x in self.sides().iter().filter_map(|s| s.view()).filter(|x| x != v) { safe_js(&x.w, &format!("window.__lunaSS && window.__lunaSS.set({r:.5});")); }
    }
    /// Kolejna (trzecia) strona podziału: pusta (wybór karty / adres) albo od razu z adresem.
    pub fn add_side(&self, url: &str) -> Option<SplitSide> {
        let sp = self.split()?; let n = self.sides.borrow().len(); if n == 0 || n >= Self::MAX_SIDES { return None; }
        let pm = self.picture(); let s = SplitSide::new(self, None); self.sides.borrow_mut().push(s.clone()); sp.addWidget(s.w);
        self.even_sizes(); self.act.set(-1); self.set_active_side(&s); self.wipe_soon(pm); if !url.is_empty() { self.load_side(&s, url); }
        self.refresh_sides(); if let Some(b) = self.browser() { b.sync_address(); b.update_sidebars_soon(); b.decorate(self); } Some(s)
    }
    /// Usuwa (już pustą) stronę podziału; gdy zostaje jedna strona – koniec podziału.
    fn drop_side(&self, side: &SplitSide) {
        let sides = self.sides(); if sides.len() <= 2 { if let Some(o) = sides.iter().find(|s| *s != side) { self.dissolve(o); } return; }
        let i = sides.iter().position(|s| s == side).unwrap_or(0); let cur = self.current_side();
        self.sides.borrow_mut().retain(|s| s != side); side.w.setParent(Nil); side.w.deleteLater(); self.even_sizes();
        let left = self.sides(); self.act.set(-1); self.set_active_side(&cur.filter(|c| left.contains(c)).unwrap_or_else(|| left[i.saturating_sub(1)].clone()));
        self.sync_main(); self.refresh_sides(); if let Some(b) = self.browser() { b.sync_address(); b.decorate(self); b.update_sidebars_soon(); b.update_page_bg(); }
    }
    pub fn set_active_side(&self, side: &SplitSide) {
        let sides = self.sides(); let Some(i) = sides.iter().position(|s| s == side) else { return }; if i as i64 == self.act.get() { return; }
        self.act.set(i as i64); for (k, s) in sides.iter().enumerate() { s.set_active(k == i); } if let Some(b) = self.browser() { b.split_focus_changed(self); }
    }
    pub fn load_side(&self, side: &SplitSide, url: &str) {
        let v = self.new_view(); side.set_view(&v); v.w.setUrl(&QUrl::new_s(&normalize(url))); self.sync_main(); self.act.set(-1); self.set_active_side(side); v.w.setFocus(); self.refresh_sides();
    }
    /// Przenosi kartę o na wskazaną stronę podziału: ta sama strona, bez przeładowania (inny kontener – wczytuje adres).
    pub fn adopt_tab(&self, side: &SplitSide, o: &Tab) {
        let Some(b) = self.browser() else { return };
        if !self.has(side) || o == self || !b.all_tabs().contains(o) || o.split().is_some() || o.pending_split.borrow().is_some() { return; }
        let url = o.page_url(); if url.is_empty() { return; }
        self.clear_side(side);
        let same = o.pending.borrow().is_empty() && !o.on_home() && *o.container.borrow() == *self.container.borrow();
        if let (true, Some(v)) = (same, o.main()) {
            o.w.removeWidget(v.w); o.set_main(None); v.w.setParent(Nil); v.set_owner(Some(TabLink::new(self))); if o.asleep.get() { v.page.w.setLifecycleState(Life::Active); }
            side.set_view(&v); self.sync_main(); self.act.set(-1); self.set_active_side(side);
        } else { self.load_side(side, &url); }
        b.close_tab(o, false); self.w.setCurrentWidget(self.split.get()); b.activate(&self.w); self.refresh_sides(); b.sync_address(); b.decorate(self);
    }
    /// Strona zajęta → jej dotychczasowa zawartość przechodzi do osobnej karty (nic nie ginie).
    fn clear_side(&self, side: &SplitSide) { if let Some(v) = side.take_view() { self.to_new_tab(&v); } }
    fn to_new_tab(&self, v: &WebView) {
        let Some(b) = self.browser() else { return };
        let t = b.new_tab(NewTab { container: self.container.borrow().clone(), ws: Some(self.ws.borrow().clone()), group: self.group.borrow().clone(), ..NewTab::default() });
        b.bar().w.moveTab(b.stack().indexOf(t.w), b.stack().indexOf(self.w) + 1); t.adopt_view(v);
    }
    pub fn detach_side(&self, side: &SplitSide) { if self.has(side) { let v = side.take_view(); self.drop_side(side); if let Some(v) = v { self.to_new_tab(&v); } } }
    pub fn close_side(&self, side: &SplitSide) { if self.has(side) { let v = side.take_view(); self.drop_side(side); if let Some(v) = v { v.w.deleteLater(); } } }
    /// Zamyka ostatnią stronę podziału.
    pub fn unsplit(&self) { if let Some(s) = self.sides().last() { self.close_side(s); } }
    fn dissolve(&self, keep_side: &SplitSide) {
        let keep = keep_side.take_view(); if let (true, Some(k)) = (self.scroll_sync.get(), &keep) { safe_js(&k.w, txt::SCROLL_SYNC_OFF_JS); }
        self.scroll_sync.set(false); let sp = self.split.replace(QSplitter::null()); let old = self.sides.take(); self.act.set(0);
        self.w.removeWidget(sp); sp.deleteLater(); drop(old); self.set_main(keep.clone()); let Some(b) = self.browser() else { return };
        match keep {
            Some(k) => { self.w.addWidget(k.w); self.w.setCurrentWidget(k.w); b.on_title(self, &k.w.title()); b.on_icon(self, &k.icon()); k.w.setFocus(); }
            None => { self.title.borrow_mut().clear(); let i = self.icon.take(); drop(i); self.show_home(); b.set_tab_text(self, txt::HOME_TAB); }
        }
        b.decorate(self); b.sync_address(); b.update_sidebars_soon(); b.tabs_changed();
    }
    /// Zamienia stronę miejscami z sąsiednią (przy dwóch stronach – po prostu obie).
    pub fn swap_split(&self, side: Option<&SplitSide>) {
        let mut s = self.sides(); let n = s.len(); if n < 2 { return; }
        let i = side.and_then(|x| s.iter().position(|y| y == x)).unwrap_or(0); let j = if i + 1 < n { i + 1 } else { i - 1 }; if s[i].view().is_none() || s[j].view().is_none() { return; }
        let (cur, sp) = (self.current_side(), self.split.get()); let sz = sp.sizes(); s.swap(i, j); *self.sides.borrow_mut() = s.clone();
        for (k, x) in s.iter().enumerate() { sp.insertWidget(k as i64, x.w); } sp.set_sizes(&sz);
        self.act.set(cur.and_then(|c| s.iter().position(|x| *x == c)).unwrap_or(0) as i64); let main = s[0].view(); self.set_main(main.clone());
        if let Some(b) = self.browser() { if let Some(m) = main { b.on_title(self, &m.w.title()); b.on_icon(self, &m.icon()); } b.decorate(self); }
    }
    pub fn turn_split(&self) { if let Some(s) = self.split() { s.setOrientation(vert_of(s.orientation() == Orientation::Horizontal)); self.even_sizes(); self.refresh_sides(); } }

    /// (adres, podział) do sesji i zamkniętych kart: pierwsza niepusta strona, pozostałe w podziale.
    pub fn saved(&self) -> (String, Option<Dict>) {
        let p = self.pending.borrow().clone(); if !p.is_empty() { return (p, self.pending_split.borrow().clone()); }
        if self.on_home() { return Default::default(); }
        let us: Vec<String> = self.views().iter().map(|v| v.url()).filter(|u| !u.is_empty() && u != "about:blank").collect(); let Some(first) = us.first() else { return Default::default() };
        let ps = self.split().filter(|_| us.len() > 1).map(|s| dict! {"url" => us[1].clone(), "more" => us[2..].to_vec(), "v" => s.orientation() == Orientation::Vertical}); (first.clone(), ps)
    }
    /// Do zapisu sesji: adresy pozostałych stron podziału i układ (pionowy?).
    pub fn split_state(&self) -> Option<Dict> { self.saved().1 }
    /// Odtwarza zapisany podział ekranu na karcie z wczytaną główną stroną.
    pub fn apply_split(&self, ps: &V) {
        let url = ps.get("url").s(); if url.is_empty() { return; }
        self.split_with(&url, Some(ps.get("v").truthy())); for u in ps.get("more").l().strs().iter().take(Self::MAX_SIDES - 2) { self.add_side(u); }
        if let Some(s) = self.sides().first() { self.set_active_side(s); }
    }

    // --- usypianie (zwalnia RAM; strona wczyta się ponownie po powrocie) ---
    /// Wszystkie strony karty.
    pub fn views(&self) -> Vec<WebView> { let s = self.sides(); if s.is_empty() { self.main().into_iter().collect() } else { s.iter().filter_map(|s| s.view()).collect() } }
    pub fn audible(&self) -> bool { self.views().iter().any(|v| v.page.w.recentlyAudible()) }
    pub fn sleep(&self) {
        let v = self.views(); if self.asleep.get() || v.is_empty() || self.audible() || v.iter().any(|v| v.w.history().count() == 0) { return; }   // strona dopiero się otwiera – uśpiona straciłaby adres
        for v in v { v.page.w.setLifecycleState(Life::Discarded); } self.asleep.set(true);
    }
    pub fn wake(&self) {
        self.last_active.set(now()); let p = self.pending.borrow().clone();
        if !p.is_empty() { self.go(&p); let ps = self.pending_split.take(); if let Some(ps) = ps { self.apply_split(&ps.into()); } }   // przywrócony podział ekranu z poprzedniej sesji
        if self.asleep.replace(false) { for v in self.views() { v.page.w.setLifecycleState(Life::Active); } }
    }
}
