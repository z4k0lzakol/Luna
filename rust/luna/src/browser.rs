//! Okno przeglądarki (`Browser`): budowa okna, pola i stan. Reszta zachowania jest w sąsiednich plikach (`impl Browser`).
use crate::prelude::*;

/// Części okna, które powstają przed samym oknem (zwykłe widżety Qt i klasy bez uchwytu okna).
pub struct Ui {
    pub bar: TabBar, pub strip: TitleStrip, pub lay: QVBoxLayout, pub tool: QWidget, pub tool_lay: QHBoxLayout, pub bg: BgFrame, pub body: QHBoxLayout, pub stack: QStackedWidget, pub address: QLineEdit, pub chip: QToolButton, pub consent: QToolButton, pub curtain: QToolButton, pub notice: NoticeBar,
    pub logo: QToolButton, pub ws_btn: QToolButton, pub plus: QToolButton, pub focus_pill: QToolButton, pub max: QToolButton, pub home: QToolButton, pub shield: QToolButton, pub key: QToolButton, pub split: QToolButton, pub reader: QToolButton,
    pub star: QToolButton, pub ai: QToolButton, pub apps: QToolButton, pub widgets: QToolButton, pub gear: QToolButton, pub prof: QToolButton, pub dl: QToolButton, pub burger: QToolButton, pub burger_m: QMenu, pub dense: Vec<QToolButton>, pub tab_popup: QFrame,
    pub focus_t: QTimer, pub dl_t: QTimer, pub ui_t: QTimer, pub sb_t: QTimer, pub tabs_t: QTimer, pub sleep_t: QTimer,
}
/// Części, które same trzymają uchwyt okna aż do zniszczenia swojego widżetu – dlatego tu tylko słabo.
pub struct Parts { pub host: WidgetHost, pub sugg: W<SuggestController>, pub find: W<FindBar>, pub ai: W<Assistant>, pub apps: W<Assistant>, pub panel: W<TabPanel>, pub hover: W<CompactHover> }

/// Ostatnio zamknięta karta (`_closed`).
#[derive(Clone, Default)]
pub struct Closed { pub id: i64, pub view: Option<WebView>, pub url: String, pub title: String, pub icon: Option<QIcon>, pub ws: String, pub group: String, pub container: String, pub index: i64, pub pinned: bool, pub split: Option<Dict> }
/// Pobranie do sejfu czekające na wczytanie strony (`_pw_pending`) itp. – luźny stan okna.
pub struct State {
    pub ws: RefCell<String>, pub prev: RefCell<Option<W<Tab>>>, pub ws_last: RefCell<HashMap<String, W<Tab>>>, pub closed: RefCell<Vec<Closed>>, pub closed_n: Cell<i64>, pub last_user: RefCell<HashMap<String, String>>, pub pw_pending: RefCell<Option<(String, String, String)>>, pub badge: Cell<Option<QLabel>>, pub block_url: RefCell<Option<String>>, pub was_max: Cell<bool>, /** Otwarte grupy w menu Luny, od pierwszej do bieżącej. */ pub burger_at: RefCell<Vec<&'static str>>, pub zoom_lbl: RefCell<Option<QToolButton>>, pub laid: Cell<bool>, pub cover: RefCell<Option<FadeCover>>, pub settling: Cell<bool>, pub pinned: RefCell<Option<String>>, pub on_batt: Cell<bool>, pub force_widgets: Cell<bool>, pub compact: Cell<Option<bool>>, pub focus_until: Cell<f64>, pub focus_len: Cell<i64>, pub focus_pomo: Cell<bool>, pub burger_shut: Cell<Option<Instant>>, pub note_shown: RefCell<Option<String>>, pub bf_init: Cell<bool>, pub spell_init: Cell<bool>, pub shortcuts: RefCell<Vec<QShortcut>>, pub preview: RefCell<Option<TabPreview>>, pub overlay: RefCell<W<SplitDropOverlay>>, pub peek: RefCell<W<PeekOverlay>>, pub shelf: RefCell<W<crate::shelf::Shelf>>, pub palette: RefCell<W<CommandPalette>>, pub tab_search: RefCell<W<TabSearch>>, pub region: RefCell<Option<RegionPicker>>, pub dragging: RefCell<Option<W<Tab>>>, pub slide_tw: RefCell<[Option<Tween>; 2]>, pub dl_ids: RefCell<Vec<(u8, u64)>>, pub closing: Cell<bool>, pub news_id: Cell<u64>, pub tr_wired: RefCell<HashSet<usize>>, pub ai_wired: Cell<bool>, pub quit_hook: Cell<bool>, pub pip: RefCell<W<PipWindow>>, pub before_last: RefCell<W<Tab>>, pub popup_from: RefCell<W<Tab>>,
}
impl Default for State {
    fn default() -> Self { State { ws: Default::default(), prev: Default::default(), ws_last: Default::default(), closed: Default::default(), closed_n: Default::default(), last_user: Default::default(), pw_pending: Default::default(), badge: Default::default(), block_url: Default::default(), was_max: Default::default(), burger_at: Default::default(), zoom_lbl: Default::default(), laid: Default::default(), cover: Default::default(), settling: Default::default(), pinned: Default::default(), on_batt: Default::default(), force_widgets: Default::default(), compact: Default::default(), focus_until: Default::default(), focus_len: Default::default(), focus_pomo: Default::default(), burger_shut: Default::default(), note_shown: Default::default(), bf_init: Default::default(), spell_init: Default::default(), shortcuts: Default::default(), preview: Default::default(), overlay: RefCell::new(W::none()), peek: RefCell::new(W::none()), shelf: RefCell::new(W::none()), palette: RefCell::new(W::none()), tab_search: RefCell::new(W::none()), region: Default::default(), dragging: Default::default(), slide_tw: Default::default(), dl_ids: Default::default(), closing: Default::default(), news_id: Default::default(), tr_wired: Default::default(), ai_wired: Default::default(), quit_hook: Default::default(), pip: RefCell::new(W::none()), before_last: RefCell::new(W::none()), popup_from: RefCell::new(W::none()) } }
}
class! {
    pub struct Browser(QMainWindow) { pub store: Store, pub primary: bool, pub private: bool, pub ui: Ui, pub s: State, pub parts: OnceCell<Parts>, pub slot: SuggestSlot, pub audio: Rc<Signal> }
}
impl PartialEq<QWidget> for Browser { fn eq(&self, o: &QWidget) -> bool { self.w.0 == o.0 } }

thread_local! { static ALL: RefCell<Vec<W<Browser>>> = const { RefCell::new(vec![]) }; static HOOKED: Cell<bool> = const { Cell::new(false) }; static RELEASE_CHECK: RefCell<Option<ReleaseCheck>> = const { RefCell::new(None) }; }
/// `browser_windows()`: otwarte okna, główne pierwsze.
pub fn windows() -> Vec<Browser> { let mut v: Vec<Browser> = ALL.with(|a| { let mut a = a.borrow_mut(); a.retain(|x| x.up().is_some_and(|b| alive(b.w.0))); a.iter().filter_map(|x| x.up()).collect() }); v.sort_by_key(|b| !b.primary); v }
/// Okno, do którego należy widżet (albo samo okno).
pub fn window_of(w: &QWidget) -> Option<Browser> { if w.is_null() { None } else { Browser::from_qt(w.window().0) } }
pub fn smoke() -> bool { has_arg("--luna-smoke-test") }
fn env_on(n: &str) -> bool { std::env::var_os(n).is_some_and(|x| !x.is_empty()) }

/// Przycisk paska: `btn(rodzaj, podpowiedź, rozmiar)`; kliknięcie podłącza się osobno.
pub fn btn(kind: &str, tip: &str, size: i64) -> QToolButton {
    let b = QToolButton::new(); b.setIcon(&glyph(kind)); b.setIconSize(&QSize::new_i_i(size - 8, size - 8)); b.setFixedSize_i_i(size, size); b.setToolTip(tip); b.on_pressed(|| ui_sound("click", 0.6, 0)); hand(&b); b
}
fn timer(w: &QMainWindow, single: bool) -> QTimer { let t = QTimer::new_Object(w); if single { t.setSingleShot(true); } t }

impl Browser {
    pub fn parts(&self) -> &Parts { self.parts.get().expect("okno jest jeszcze budowane") }
    pub fn host(&self) -> WidgetHost { self.parts().host.clone() }
    pub fn ai(&self) -> Assistant { self.parts().ai.up().expect("panel AI żyje razem z oknem") }
    pub fn apps(&self) -> Assistant { self.parts().apps.up().expect("panel aplikacji żyje razem z oknem") }
    pub fn panel(&self) -> TabPanel { self.parts().panel.up().expect("panel kart żyje razem z oknem") }
    pub fn find_bar(&self) -> FindBar { self.parts().find.up().expect("pasek szukania żyje razem z oknem") }
    pub fn notice(&self) -> &NoticeBar { &self.ui.notice }
    pub fn tb(&self) -> Rc<dyn TabBrowser> { Rc::new(self.clone()) }
    pub fn br(&self) -> Br { Rc::new(self.clone()) }
    pub fn stack(&self) -> QStackedWidget { self.ui.stack }
    pub fn bar(&self) -> QTabBar { self.ui.bar.w }
    /// `cur()`
    pub fn cur(&self) -> Option<Tab> { tab_of(&self.ui.stack.currentWidget()) }
    pub fn tab(&self, i: i64) -> Option<Tab> { if i < 0 { None } else { tab_of(&self.ui.stack.widget(i)) } }
    pub fn tabs(&self) -> Vec<Tab> { (0..self.ui.stack.count()).filter_map(|i| self.tab(i)).collect() }
    pub fn nr(&self, t: &Tab) -> i64 { if t.exists() { self.ui.stack.indexOf(t.w) } else { -1 } }
    pub fn is_cur(&self, t: &Tab) -> bool { self.ui.stack.currentWidget().0 == t.w.0 }
    pub fn has(&self, t: &Tab) -> bool { self.nr(t) >= 0 }
    pub fn ws(&self) -> String { self.s.ws.borrow().clone() }
    /// `web()`: strona bieżącej karty, gdy nie widać ekranu głównego.
    pub fn web(&self) -> Option<WebView> { self.cur().filter(|t| !t.on_home()).and_then(|t| t.web()) }
    pub fn feature(&self, n: &str) -> bool { self.store.feature(n) }
    /// `QTimer.singleShot(ms, …)` tylko dla żywego okna.
    pub fn later(&self, ms: i64, f: impl Fn(&Browser) + 'static) { let me = self; single_shot(ms, bind!(me, | | if alive(me.w.0) { f(&me) })) }
    /// Funkcja przycisku na pasku powiadomień.
    pub fn act_fn(&self, f: impl Fn(&Browser) + 'static) -> Option<Rc<dyn Fn()>> { let me = self; Some(Rc::new(bind!(me, | | f(&me)))) }
    /// Podłącza kliknięcie przycisku.
    fn click(&self, b: &QToolButton, f: impl Fn(&Browser) + 'static) { let me = self; b.on_clicked(bind!(me, |_| f(&me))); }
    fn drop_menu(&self, b: &QToolButton, f: impl Fn(&Browser, &QMenu) + 'static) -> QMenu {
        b.setPopupMode(QToolButtonE::ToolButtonPopupMode::InstantPopup); let m = QMenu::new_Widget(*b); let me = self; m.on_aboutToShow(bind!(me, | | f(&me, &m))); b.setMenu(m); m
    }

    /// `Browser(store, private)`; `store` None i nie prywatne – okno główne.
    pub fn new(store: Option<Store>, private: bool) -> Browser {
        let w = QMainWindow::new(); subclass(&w, "Browser"); if std::env::var_os("QT_WIDGETS_RHI").is_none() { crate::ext::direct3d(&w); } let primary = store.is_none() && !private; let profile = &paths().profile[..];
        w.setWindowTitle(&if private { "Luna – okno prywatne".to_owned() } else if profile.is_empty() { "Luna".into() } else { format!("Luna – {profile}") }); w.setWindowIcon(&app_icon());
        // okno ~82% ekranu (duże monitory nie dostają „okienka”), małe ekrany – prawie cały ekran
        let scr = cur_screen().availableGeometry(); let (sw, sh) = (scr.width() as f64, scr.height() as f64);
        w.resize_i_i(1680.min((sw * if sw < 1400.0 { 0.96 } else { 0.82 }) as i64), 1050.min((sh * if sh < 800.0 { 0.94 } else { 0.86 }) as i64));
        let (c, r) = (scr.center(), w.rect().center()); w.move_i_i(c.x() - r.x(), c.y() - r.y()); w.setMinimumSize_i_i(560.min(scr.width()), 420.min(scr.height()));
        w.setWindowFlag_WindowType_b(Qt::WindowType::FramelessWindowHint, true);   // bez ramki systemowej
        let store = store.unwrap_or_else(Store::new); if primary { restore_geometry(&w, &store, &scr); }
        let central = window_frame(); let v = QVBoxLayout::new_Widget(central); v.setContentsMargins(5, 5, 5, 5); v.setSpacing(0);

        // --- pasek kart (jednocześnie pasek tytułu) ---
        let strip = TitleStrip::new(); let sl = QHBoxLayout::new_Widget(strip.w); sl.setContentsMargins(10, 5, 6, 4); sl.setSpacing(6);
        let bar = TabBar::new(); let b = bar.w; b.setExpanding(false); b.setMovable(true); b.setFixedHeight(34); b.setDrawBase(false); b.setElideMode(Qt::TextElideMode::ElideRight); b.setContextMenuPolicy(Qt::ContextMenuPolicy::CustomContextMenu);
        let logo = QToolButton::new(); logo.setObjectName(b"logo"); logo.setIcon(&QIcon::new_Pixmap(&logo_pixmap(44))); logo.setIconSize(&QSize::new_i_i(22, 22)); logo.setFixedSize_i_i(28, 28); hand(&logo);
        logo.setToolTip("Karty i grupy (Ctrl+Shift+A) – upuść tu kartę, by odłożyć ją na później"); logo.setAcceptDrops(true); sl.addWidget(logo); sl.addSpacing(2);
        if private { let pv = QLabel::new_s("  Prywatne  "); pv.setObjectName(b"privchip"); pv.setToolTip("Okno prywatne: bez historii, ciasteczka znikają po zamknięciu"); sl.addWidget(pv); sl.addSpacing(4); }
        let ws_btn = QToolButton::new(); ws_btn.setObjectName(b"acct"); ws_btn.setIcon(&glyph("layers")); ws_btn.setIconSize(&QSize::new_i_i(18, 18)); ws_btn.setFixedSize_i_i(30, 30); ws_btn.setToolTip("Przestrzeń robocza"); hand(&ws_btn); ws_btn.setAcceptDrops(true);
        sl.addWidget(ws_btn); sl.addSpacing(4);
        let plus = btn("plus", "Nowa karta (Ctrl+T) – prawy klik: w kontenerze", 30); plus.setContextMenuPolicy(Qt::ContextMenuPolicy::CustomContextMenu); sl.addWidget(b); sl.addWidget(plus);
        let focus_pill = QToolButton::new(); focus_pill.setObjectName(b"focuspill"); focus_pill.hide(); focus_pill.setIcon(&glyph_c("timer", "#d6d6d6")); focus_pill.setIconSize(&QSize::new_i_i(15, 15)); focus_pill.setToolButtonStyle(Qt::ToolButtonStyle::ToolButtonTextBesideIcon);
        hand(&focus_pill); focus_pill.setToolTip("Tryb skupienia – kliknij, by zakończyć lub przedłużyć"); sl.addSpacing(6); sl.addWidget(focus_pill); sl.addStretch();
        let (max, close, min) = (btn("max", "Maksymalizuj", 30), btn("close", "Zamknij", 30), btn("min", "Minimalizuj", 30)); close.setObjectName(b"winclose"); for x in [min, max, close] { sl.addWidget(x); } v.addWidget(strip.w);

        // --- pasek narzędzi ---
        let tool = QWidget::new(); tool.setObjectName(b"tool"); let tl = QHBoxLayout::new_Widget(tool); tl.setContentsMargins(12, 8, 12, 8); tl.setSpacing(2);
        let (back, fwd, rel, home) = (btn("back", "Wstecz", 38), btn("forward", "Dalej", 38), btn("reload", "Odśwież", 38), btn("home", "Ekran główny", 38)); for x in [back, fwd, rel, home] { tl.addWidget(x); } tl.addSpacing(6);
        let address = QLineEdit::new(); address.setObjectName(b"addr"); if private { address.setStyleSheet("QLineEdit#addr { background:#17111f; border:1px solid #3b2d54; } QLineEdit#addr:focus { border:1px solid #7a62a8; }"); } address.addAction_Icon_ActionPosition(&glyph_c("lock", "#7f7f7f"), QLineEditE::ActionPosition::LeadingPosition);
        let chip = QToolButton::new_Widget(address); chip.setObjectName(b"engine"); hand(&chip); chip.setPopupMode(QToolButtonE::ToolButtonPopupMode::InstantPopup); chip.setToolButtonStyle(Qt::ToolButtonStyle::ToolButtonTextBesideIcon); chip.setIconSize(&QSize::new_i_i(18, 18));
        chip.setToolTip("Wybierz wyszukiwarkę"); chip.setMenu(QMenu::new_Widget(chip)); let inner = QHBoxLayout::new_Widget(address); inner.setContentsMargins(0, 0, 6, 0); inner.addStretch(); inner.addWidget(chip);
        let mark = |icon: QIcon, tip: &str| { let b = QToolButton::new_Widget(address); b.setObjectName(b"addrchip"); hand(&b); b.setToolButtonStyle(Qt::ToolButtonStyle::ToolButtonTextBesideIcon); b.setIcon(&icon); b.setIconSize(&QSize::new_i_i(14, 14)); b.setToolTip(tip); b.setFocusPolicy(Qt::FocusPolicy::NoFocus); b.hide(); inner.addWidget(b); b };
        inner.setSpacing(6); let consent = mark(glyph_c("check", "#efe9d8"), "Luna odmówiła zgody na reklamy i śledzenie"); consent.setObjectName(b"addrok"); consent.setText("Odmówiono"); let curtain = mark(crate::curtain::red_dot(), "Kurtyna: inne karty i powiadomienia są schowane");
        chip.hide();   // jak w filmie: wybór wyszukiwarki jest w menu Luny (Wyszukiwarka) i w Ustawieniach
        tl.addWidget_Widget_i(address, 1); tl.addSpacing(18); let rg = QHBoxLayout::new(); rg.setSpacing(8); tl.addLayout(rg);   // ikony po prawej – odstępy jak w filmie
        let shield = btn("shield", "Blokada reklam i śledzenia", 38); let key = btn("key", "Hasła i aliasy e-mail", 38); shield.setObjectName(b"acct"); key.setObjectName(b"acct");
        let split = btn("split", "Podziel ekran (Ctrl+\\)", 38); let reader = btn("book", "Tryb czytania (F9)", 38); let star = btn("star", "Dodaj stronę do ekranu głównego", 38); let ai = btn("assistant", "Asystent AI (Ctrl+J)", 38);
        let apps = btn("chat", "Panel aplikacji: komunikatory i strony z boku (Ctrl+Shift+K)", 38); let widgets = btn("grid", "Widgety – pokaż / schowaj panele boczne", 38); let gear = btn("gear", "Ustawienia (Ctrl+,)", 38);
        let prof = QToolButton::new(); prof.setObjectName(b"acct"); prof.setIcon(&profile_icon(profile)); prof.setIconSize(&QSize::new_i_i(22, 22)); hand(&prof); prof.setToolTip(&format!("Profil: {}", if profile.is_empty() { "Główny" } else { profile }));
        prof.setVisible(!profile.is_empty() || list_profiles().len() > 1);
        let dl = btn("menu", "Pobrane pliki", 38); dl.setObjectName(b"acct"); dl.setIcon(&download_icon(None, false)); dl.hide();   // pojawia się przy pierwszym pobraniu w tej sesji
        for x in [shield, key, split, reader, star, ai, apps, widgets, gear, prof, dl] { rg.addWidget(x); }
        let burger = btn("menu", "Menu Luny", 38); burger.setObjectName(b"acct");   // skrajnie po prawej
        // menu otwiera Luna (show_burger), a nie sam przycisk: Qt ustalał pozycję, zanim menu było zbudowane
        let bm = QMenu::new_Widget(burger); bm.setObjectName(b"burger"); round_menu_flags(&bm); rg.addSpacing(18); rg.addWidget(burger);
        let dense = vec![back, fwd, rel, home, shield, key, split, reader, star, ai, apps, widgets, gear, prof, dl, burger]; v.addWidget(tool);
        let notice = NoticeBar::new(); v.addWidget(notice.w); let stack = QStackedWidget::new(); stack.setSizePolicy_Policy_Policy(QSizePolicyE::Policy::Ignored, QSizePolicyE::Policy::Expanding); stack.setMinimumWidth(0);
        let bg = BgFrame::new(); let body = QHBoxLayout::new_Widget(bg.w); body.setContentsMargins(0, 0, 0, 0); body.setSpacing(0);
        let tab_popup = QFrame::new_Widget_WindowType(w, Qt::WindowType::Popup); tab_popup.setObjectName(b"tabpop"); QVBoxLayout::new_Widget(tab_popup).setContentsMargins(1, 1, 1, 1);   // lista kart z przycisku na pasku
        let ui = Ui { bar: bar.clone(), strip: strip.clone(), lay: v, tool, tool_lay: tl, bg: bg.clone(), body, stack, address, chip, consent, curtain, notice: notice.clone(), logo, ws_btn, plus, focus_pill, max, home, shield, key, split, reader, star, ai, apps, widgets, gear, prof, dl, burger, burger_m: bm, dense, tab_popup,
            focus_t: timer(&w, false), dl_t: timer(&w, true), ui_t: timer(&w, true), sb_t: timer(&w, true), tabs_t: timer(&w, true), sleep_t: timer(&w, false) };
        let me = Browser::make(w, store.clone(), primary, private, ui, State::default(), OnceCell::new(), SuggestSlot::default(), Rc::new(Signal::new()));
        me.s.on_batt.set(has_battery() && !power_status().1); let last = store.settings.get("ws_current").s(); let all = me.workspaces(); *me.s.ws.borrow_mut() = if all.contains(&last) { last } else { all[0].clone() };
        register_window(&me); ALL.with(|a| a.borrow_mut().push(me.weak())); hook_app();

        // --- zdarzenia paska kart ---
        strip.middle_new.connect(w, bind!(me, |_| me.mmb_new())); bar.middle_new.connect(w, bind!(me, |_| me.mmb_new())); b.on_currentChanged(bind!(me, |i| me.on_tab_changed(i))); b.on_tabMoved(bind!(me, |a, z| me.on_tab_moved(a, z)));
        bar.middle_close.connect(w, bind!(me, |i| if me.feature("shortcuts") && let Some(t) = me.tab(i) && !t.pinned.get() { me.close_tab(&t, true); }));   // przypiętej kółko nie zamyka
        bar.set_pinned_fn(bind!(me => false, |i| me.tab(i).is_some_and(|t| t.pinned.get()))); bar.hover_tab.connect(w, bind!(me, |i| me.tab_hover(i))); bar.drag_out.connect(w, bind!(me, |i| me.drag_tab_out(i)));
        b.on_customContextMenuRequested(bind!(me, |p| me.bar_menu(&p))); me.click(&logo, |me| me.toggle_tab_popup()); drop_filter(TAB_MIME, &logo, bind!(me, |d| me.drop_tab_later(&d)));
        me.drop_menu(&ws_btn, |me, m| me.ws_menu(m)); drop_filter(TAB_MIME, &ws_btn, bind!(me, |d| me.drop_tab_on_ws(&d)));   // karta → przestrzeń
        me.click(&plus, |me| { me.new_tab_here(); }); plus.on_customContextMenuRequested(bind!(me, |_p| me.container_menu(&me.ui.plus.mapToGlobal(&QPoint::new_i_i(0, me.ui.plus.height())), None)));
        me.click(&focus_pill, |me| me.focus_pill_menu()); me.ui.focus_t.on_timeout(bind!(me, | | me.focus_tick())); me.click(&max, |me| me.toggle_max()); me.click(&close, |me| { me.w.close(); }); me.click(&min, |me| me.w.showMinimized());
        // --- pasek narzędzi ---
        me.click(&back, |me| me.nav("back")); me.click(&fwd, |me| me.nav("forward")); me.click(&rel, |me| me.nav("reload")); me.click(&home, |me| me.go_home());
        address.on_returnPressed(bind!(me, | | me.submit())); let sugg = SuggestController::new(&address, Rc::new(me.clone())); { let s = sugg.weak(); address.on_returnPressed(move || if let Some(s) = s.up() { s.hide(); }); }
        me.drop_menu(&shield, |me, m| me.shield_menu(m)); me.drop_menu(&key, |me, m| me.key_menu(m)); me.click(&split, |me| me.split_current()); me.click(&reader, |me| me.toggle_reader()); me.click(&star, |me| me.pin_current()); me.click(&ai, |me| me.toggle_assistant());
        me.click(&apps, |me| me.toggle_webapps()); me.click(&widgets, |me| me.toggle_widgets()); me.click(&gear, |me| me.open_settings("")); me.drop_menu(&prof, |me, m| me.profiles_menu(m)); me.drop_menu(&dl, |me, m| me.downloads_menu(m));
        me.drop_menu(&curtain, |me, m| me.curtain_menu(m)); me.click(&consent, |me| me.consent_popup());
        me.ui.dl_t.on_timeout(bind!(me, | | me.update_dl_btn()));
        if let Some(d) = downloads() { let id = d.changed.connect(w, bind!(me, |_| me.dl_changed())); me.s.dl_ids.borrow_mut().push((0, id)); } me.update_dl_btn();
        me.click(&burger, |me| me.show_burger()); me.burger_events(); bm.on_aboutToHide(bind!(me, | | { me.ui.burger.setDown(false); me.s.burger_shut.set(Some(Instant::now())); }));
        let hover = CompactHover::new(w, &store, &tool, &strip.w, &address); strip.w.installEventFilter(hover.w); tool.installEventFilter(hover.w);   // tryb kompaktowy: pasek narzędzi wysuwa się po najechaniu na karty
        let find = FindBar::new(Rc::new(me.clone())); v.addWidget(find.w);

        let host = WidgetHost::new(&store, Rc::new(HostLink(me.weak()))); host.w.setParent(w); luna_ui::ui_sounds_ready();   // przycisk widgetów pokazuje panele także na stronie WWW (jak w filmie)
        if primary { single_shot(700, || ui_sound("chime", 0.55, 0)); }   // jak logo w filmie
        if !store.settings.get("look_stars").truthy() { store.settings.set("look_stars", true); store.settings.set("bg", "stars"); store.save_soon(); }   // raz: tło z gwiazdami z filmu
        if store.feature("sidebars_start_hidden") { for sb in [&host.left, &host.right] { sb.user_collapsed.set(true); sb.set_state(true, false); } }   // start bez paneli; wysuwa je przycisk widgetów albo uchwyt
        let (ai_p, apps_p, panel) = (Assistant::new(&store, me.tb()), Assistant::web_apps(&store, me.tb()), TabPanel::new(me.tb())); ai_p.w.hide(); apps_p.w.hide();
        body.addWidget(panel.w); body.addWidget(host.left.w); body.addWidget_Widget_i(stack, 1); body.addWidget(host.right.w); body.addWidget(ai_p.w); body.addWidget(apps_p.w); v.addWidget_Widget_i(bg.w, 1); w.setCentralWidget(central);
        let _ = me.parts.set(Parts { host: host.clone(), sugg: sugg.weak(), find: find.weak(), ai: ai_p.weak(), apps: apps_p.weak(), panel: panel.weak(), hover: hover.weak() });
        // drobne odświeżenia UI z debouncingiem (zdarzeń „changed” jest dużo: ikony, ładowanie stron)
        let u = &me.ui; u.ui_t.on_timeout(bind!(me, | | me.ui_refresh())); u.ui_t.setInterval(150); let t = u.ui_t; store.changed.connect(w, move |_| t.start());
        u.sb_t.on_timeout(bind!(me, | | { me.update_sidebars(None); })); u.tabs_t.on_timeout(bind!(me, | | me.apply_tabs())); u.sleep_t.on_timeout(bind!(me, | | me.sleep_tick())); u.sleep_t.start_i(60000);
        if w.windowState() & Qt::WindowState::WindowMaximized != 0 { v.setContentsMargins(0, 0, 0, 0); max.setIcon(&glyph("restore")); }   // okno przywrócone jako zmaksymalizowane
        me.events(); me.update_engine_ui(); me.setup_shortcuts(); if store.settings.get("compact").truthy() { tool.hide(); } store.features_changed.connect(w, bind!(me, |_| me.apply_features()));
        if primary { me.start_session(); } else { me.new_tab_here(); }
        if let Some(d) = downloads() { let a = d.started.connect(w, bind!(me, |n| me.on_download(&n))); let z = d.finished.connect(w, bind!(me, |r| me.on_download_done(&r))); me.s.dl_ids.borrow_mut().extend([(1, a), (2, z)]); }
        if primary && !smoke() { single_shot(4000, || { set_jump_list(); }); }   // Windows: „Nowa karta”, „Nowe okno prywatne” pod ikoną na pasku
        me.apply_features(); host.sync(); if crate::shield().is_some() { single_shot(8000, || if let Some(s) = crate::shield() { s.maybe_update(); }); }   // lista domen raz w tygodniu, po starcie
        me.start_services(); store.ensure_fonts(); me
    }
    /// Zdarzenia samego okna (`moveEvent`, `resizeEvent`, `closeEvent`, `changeEvent`).
    fn events(&self) {
        let me = self; let w = self.w;
        w.set_moveEvent(bind!(me, |e| { me.w.base_moveEvent(e); me.slot.hide(); })); w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); me.ui.sb_t.start_i(120); me.apply_density(); }));
        w.set_closeEvent(bind!(me, |e| me.close_event(e))); w.set_changeEvent(bind!(me, |e| {
            if e.type_() == QEventE::Type::WindowStateChange { let on = me.w.isMaximized(); let m = if on { 0 } else { 5 }; me.ui.lay.setContentsMargins(m, m, m, m); me.ui.max.setIcon(&glyph(if on { "restore" } else { "max" })); } me.w.base_changeEvent(e);
        }));
    }
    /// Karty z poprzedniego uruchomienia; po awarii – pytanie albo krótka informacja.
    fn start_session(&self) {
        let st = &self.store.settings; let crashed = st.get("running").truthy(); let prev = st.get("session").d().copy(); self.restore_session(None); st.set("running", true); self.store.save_soon(); if !crashed { return; }
        record_previous_crash();   // zapis awarii procesu z poprzedniego uruchomienia → dziennik błędów
        if !prev.get("tabs").truthy() { return; }
        if !self.feature("restore_tabs") {
            let n = prev.get("tabs").l().len();
            self.later(800, move |me| { let p = prev.clone(); me.notice().ask(&format!("Luna nie zamknęła się poprawnie. Przywrócić karty z poprzedniej sesji ({n})?"), vec![("Przywróć karty".into(), me.act_fn(move |me| me.restore_session(Some(&p))), true), ("Nie".into(), None, false)], "reload"); });
        } else {   // karty wróciły same – krótka informacja, dziennik pod ręką
            self.later(800, |me| { let mut a: Vec<Action> = vec![("OK".into(), None, true)]; if error_log().exists() { a.push(("Dziennik błędów".into(), Some(Rc::new(open_error_log)), false)); } a.push(("Zgłoś problem".into(), me.act_fn(|b| b.report_problem()), false)); me.notice().ask("Luna nie zamknęła się poprawnie – karty z poprzedniej sesji zostały przywrócone.", a, "reload"); });
        }
    }
    /// Synchronizacja, połączone urządzenia, aktualizacje i jednorazowe pytania po starcie.
    fn start_services(&self) {
        let (me, st, w) = (self, &self.store.settings, self.w); let p = self.primary; let welcome = !env_on("LUNA_NO_WELCOME");
        if p && sync_opt().is_none() { let s = sync_manager(&self.store); single_shot(5000, move || s.start()); }
        if p && link_opt().is_none() && !smoke() { let l = link_manager(&self.store); single_shot(3000, move || { l.start(); }); }   // tylko gdy połączenie urządzeń jest włączone
        if p { self.start_watching(); self.start_clips(); self.start_recall(); self.start_year(); self.start_extras(); if !smoke() { self.later(1500, |b| b.warm_tab()); } }
        let up = updater(); up.result.connect(w, bind!(me, |s| me.on_update_result(&s)));
        if p && can_self_install() && !st.get("install_never").truthy() && !smoke() { self.later(2500, |me| me.offer_install()); }
        if p && cfg!(windows) && st.get("tour_seen").truthy() && !st.get("default_asked").truthy() && welcome { self.later(25000, |me| me.offer_default_browser()); }   // raz: propozycja domyślnej przeglądarki
        if p && welcome && !smoke() { if self.store.geo_on() { self.later(2500, |me| me.store.locate(|_| {})); } else if !st.get("geo_asked").truthy() { self.later(6000, |me| me.ask_location()); } }
        if p && !st.get("tour_seen").truthy() && welcome { self.later(900, |me| me.show_tour()); }   // przewodnik po Lunie – raz
        else if p && !st.get("onboarded").truthy() { st.set("onboarded", true); self.store.save_soon(); }
        if p && up.available() { let id = up.news.connect(w, bind!(me, |(c, h)| me.startup_news(&c, &h))); self.s.news_id.set(id); self.later(3000, |me| updater().changes_since(&me.store.settings.get("seen_head").s(), 5)); }   // po aktualizacji: „Co nowego” (raz na wersję)
        if p && self.feature("updates") && up.available() && up.state().is_none() { self.later(20000, |me| if me.feature("updates") { updater().check(false); }); }   // po starcie, w tle
        else if p && frozen() && msix_family().is_empty() && RELEASE_CHECK.with(|r| r.borrow().is_none()) {   // zainstalowana Luna: wydania z GitHuba
            let rc = ReleaseCheck::new(QCoreApplication::instance()); RELEASE_CHECK.with(|r| *r.borrow_mut() = Some(rc.clone())); let r = rc.clone(); rc.found.connect(w, bind!(me, |(v, u)| me.on_new_release(&v, &u, &r.assets())));
            let t = QTimer::new_Object(rc.w); let r = rc.weak(); t.on_timeout(bind!(me, | | if me.feature("updates") && let Some(r) = r.up() { r.check(); })); t.start_i(12 * 3600 * 1000);
            let r = rc.weak(); self.later(4000, move |me| if me.feature("updates") && let Some(r) = r.up() { r.check(); });   // zaraz po starcie: nowe wydanie pobiera się od razu
        }
    }
    fn startup_news(&self, changes: &List, head: &str) {
        let up = updater(); up.news.disconnect(self.s.news_id.get()); let st = &self.store.settings; let first = !st.get("seen_head").truthy(); st.set("seen_head", head); self.store.save_settings();
        if changes.is_empty() || first || !self.feature("whats_new") { return; }   // pierwsze uruchomienie – tylko zapamiętujemy wersję
        let n = changes.len() as i64; let c = changes.clone();
        self.notice().ask(&format!("Luna została zaktualizowana – {n} {}.", odm(n, "nowa zmiana", "nowe zmiany", "nowych zmian")), vec![("Co nowego?".into(), self.act_fn(move |me| { WhatsNewDialog::new(&me.br(), &changes_of(&c), &updater().version()).exec(); }), true), ("Później".into(), None, false)], "star");
    }
    pub fn offer_default_browser(&self) {
        let st = &self.store.settings; if st.get("default_asked").truthy() || is_default_browser() { return; } if SIDE_BY_SIDE { return; }   // dodatkowa wersja nie zmienia domyślnej przeglądarki
        st.set("default_asked", true); self.store.save_soon();
        self.notice().ask("Ustawić Lunę jako domyślną przeglądarkę? Linki z poczty i komunikatorów otworzą się w Lunie.", vec![("Ustaw jako domyślną".into(), Some(Rc::new(|| { make_default_browser(); })), true), ("Nie teraz".into(), None, false)], "app");
    }
    /// Raz: czy Luna może korzystać z położenia urządzenia. Po zgodzie pyta jeszcze system.
    pub fn ask_location(&self) {
        let st = &self.store.settings; if st.get("geo_asked").truthy() { return; }
        if !st.get("tour_seen").truthy() || self.notice().asking() { return self.later(15000, |me| me.ask_location()); }   // najpierw przewodnik i ważniejsze pytania
        st.set("geo_asked", true); self.store.save_soon();
        self.notice().ask("Użyć lokalizacji tego komputera? Luna dobierze do niej pogodę, region wyszukiwarki i porę nocnego światła.", vec![("Użyj lokalizacji".into(), self.act_fn(|b| b.use_location()), true), ("Nie teraz".into(), None, false)], "pin");
    }
    pub fn use_location(&self) {
        self.store.set_geo(true); self.notice().info("Ustalam lokalizację…", 25000, "pin"); let me = self;
        self.store.locate(bind!(me, |r| { let n = me.notice(); match r {
            Located::Ok => n.info(&format!("Lokalizacja: {}, {}.", me.store.geo_place().get("name").s(), country_name(&country())), 5000, "pin"),
            Located::Denied => { me.store.set_geo(false); n.ask("System nie pozwala Lunie na lokalizację. Włączysz ją w ustawieniach prywatności systemu.", vec![("Otwórz ustawienia".into(), Some(Rc::new(open_location_settings)), true), ("Zamknij".into(), None, false)], "pin"); }
            Located::Failed => n.info("Nie udało się ustalić lokalizacji. Pogoda użyje przybliżonego miejsca.", 6000, "pin"),
        } }));
    }
    pub fn show_tour(&self) { if self.w.isVisible() { LunaTour::open(&self.br()); } }
    pub fn show_welcome(&self) { WelcomeWizard::open(&self.br()); }
    pub fn show_whats_new(&self) {
        let up = updater(); if !up.available() { WhatsNewDialog::new(&self.br(), &[], "").exec(); return; }
        let me = self; let id: Rc<Cell<u64>> = Rc::default(); let i = id.clone();
        id.set(up.news.connect(self.w, bind!(me, |(c, _h)| { updater().news.disconnect(i.get()); WhatsNewDialog::new(&me.br(), &changes_of(&c), &format!("Ostatnie zmiany  ·  wersja {}", updater().version())).exec(); }))); up.changes_since("", 6);
    }
    pub fn save_geometry(&self) {
        let w = self.w; let r = if w.isMaximized() || w.isFullScreen() { w.normalGeometry() } else { w.geometry() }; let g = self.store.settings.get("window").d().copy();
        if r.width() >= 300 && r.height() >= 200 { for (k, v) in [("x", r.x()), ("y", r.y()), ("w", r.width()), ("h", r.height())] { g.set(k, v); } } g.set("max", w.isMaximized()); self.store.settings.set("window", g);
    }
    fn close_event(&self, e: QCloseEvent) {
        self.s.closing.set(true); self.slot.hide(); self.host().shutdown_all(); if let Some(p) = self.s.preview.take() { p.w.deleteLater(); }
        let ids = self.s.dl_ids.take(); if let Some(d) = downloads() { for (k, id) in ids { match k { 0 => d.changed.disconnect(id), 1 => d.started.disconnect(id), _ => d.finished.disconnect(id) } } }
        taskbar_progress(&self.w, None); let st = &self.store.settings;
        if self.primary {
            watcher().stop(); clips().stop(); if self.feature("recall") { luna_secure::recall::reads().save(); } year_log().save(); crate::tide::save_tide(); st.set("session", self.session_data()); self.save_geometry(); st.set("running", false);   // poprawne zamknięcie (brak pytania o przywrócenie kart)
            if let Some(s) = sync_opt() && s.sync.enabled() { s.sync.write(); }
        }
        self.store.save_settings(); luna_secure::drafts().flush(); self.focus_others();
        if self.private && !windows().iter().any(|w| w.private && w != self && w.w.isVisible()) { drop_private_profile(); }   // ostatnie okno prywatne: ciasteczka i logowania znikają razem z nim
        self.w.base_closeEvent(e);
    }
    /// Tryb skupienia trwa, dopóki trwa w którymkolwiek innym oknie.
    pub fn focus_others(&self) { let m = windows().iter().filter(|w| *w != self).map(|w| w.s.focus_until.get()).fold(0.0, f64::max); txt::FOCUS().d().set("until", m); }
    pub fn toggle_max(&self) { if self.w.isMaximized() { self.w.showNormal() } else { self.w.showMaximized() } }
}
/// Zmiany z `updater().news` w postaci dla okna „Co nowego”.
pub fn changes_of(l: &List) -> Vec<Change> { l.iter().map(|c| Change { hash: c.get("hash").s(), date: c.get("date").s(), title: c.get("title").s(), points: c.get("points").l().strs(), note: c.get("note").s() }).collect() }
/// Menu jako ciemna karta z zaokrąglonymi rogami.
pub fn round_menu_flags(m: &QMenu) { m.setWindowFlags(m.windowFlags() | Qt::WindowType::FramelessWindowHint | Qt::WindowType::NoDropShadowWindowHint); m.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_TranslucentBackground, true); }
/// Położenie okna między uruchomieniami (dopasowane do aktualnych monitorów).
fn restore_geometry(w: &QMainWindow, store: &Store, scr: &QRect) {
    let max = || w.setWindowState(Qt::WindowState::WindowMaximized);
    let Some(g) = store.settings.get("window").dict() else { if scr.width() < 1280 || scr.height() < 720 { max(); } return };   // mały ekran laptopa: od razu cały ekran
    let n = |k: &str| py_to_int(&g.get(k)); 
    if let (Some(x), Some(y), Some(rw), Some(rh)) = (n("x"), n("y"), n("w"), n("h")) {
        let s = QGuiApplication::screenAt(&QRect::new_i_i_i_i(x, y, rw, rh).center());   // monitor odłączony / zmieniona rozdzielczość → zostaje rozmiar domyślny
        if !s.is_null() { let a = s.availableGeometry(); let (nw, nh) = (rw.min(a.width()), rh.min(a.height())); w.resize_i_i(nw, nh); w.move_i_i(a.left().max(x.min(a.right() - nw + 1)), a.top().max(y.min(a.bottom() - nh + 1))); }
    }
    if g.get("max").truthy() { max(); }
}
/// Nasłuch programu (raz): aktywność Luny dla widgetów i aktywna strona podziału ekranu – dla wszystkich okien naraz.
fn hook_app() {
    if HOOKED.with(|h| h.replace(true)) { return; }
    QGuiApplication(QCoreApplication::instance().0).on_applicationStateChanged(|st| for b in windows() { if !b.s.closing.get() && let Some(p) = b.parts.get() { p.host.set_active(st == Qt::ApplicationState::ApplicationActive); } });
    crate::shelf::watch_drags();
    QApplication(QCoreApplication::instance().0).on_focusChanged(|_old, new| for b in windows() { if !b.s.closing.get() && b.parts.get().is_some() { b.focus_changed(&new); } });
}
/// Okno widziane przez panele z widgetami – słabo, żeby ich nie podtrzymywać.
pub struct HostLink(pub W<Browser>);
impl HostBrowser for HostLink {
    fn toggle_sidebar(&self, side: &str) { if let Some(b) = self.0.up() { b.toggle_sidebar(side); } }
    fn update_sidebars(&self) { if let Some(b) = self.0.up() && b.parts.get().is_some() { b.update_sidebars(None); } }
    fn open_market(&self) { if let Some(b) = self.0.up() { b.open_market(); } }
    fn open_url_new_tab(&self, url: &str) { if let Some(b) = self.0.up() { b.open_url_new_tab(url, ""); } }
}
