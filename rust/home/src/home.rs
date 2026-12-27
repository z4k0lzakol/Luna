//! Ekran główny: zegar, wyszukiwarka, kafelki aplikacji i lista ostatnich stron.
use crate::{hooks::*, suggest::SuggestController};
use luna_base::{host_of, local_parts, normalize, plural, strip, txt, Store};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, collections::HashSet, rc::Rc, time::{Duration, SystemTime, UNIX_EPOCH}};
use Qt::{AlignmentFlag as Al, ItemDataRole::UserRole, ScrollBarPolicy::ScrollBarAlwaysOff};

const DAYS: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const MONTHS: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
/// Adres kafelka „Dodaj” na końcu siatki.
const ADD: &str = "__add__";

thread_local! { static PANE: RefCell<Option<((i64, i64, i64, bool), QPixmap)>> = const { RefCell::new(None) }; }   // gotowe tło ramki – wspólne dla wszystkich kart
thread_local! { static SPARE: RefCell<Option<HomePage>> = const { RefCell::new(None) }; }
thread_local! { static FAKE: Cell<Option<f64>> = const { Cell::new(None) }; }
/// Zamraża zegar ekranu głównego (testy obrazów); None – prawdziwy czas.
#[doc(hidden)] pub fn test_freeze(t: Option<f64>) { FAKE.with(|f| f.set(t)) }
fn now() -> SystemTime { FAKE.with(|f| f.get()).map_or_else(SystemTime::now, at) }
fn at(t: f64) -> SystemTime { UNIX_EPOCH + Duration::try_from_secs_f64(t).unwrap_or_default() }

class! {
    /// Ekran główny karty. `opened` – adres albo tekst do otwarcia.
    pub struct HomePage(QWidget) {
        pub opened: Signal<String>, store: Store, pub headbox: QWidget, pub clock: QLabel, pub date: QLabel, ct: QTimer, pub search: QLineEdit, pub count: QLabel, pub grid: QListWidget, pub recent: QListWidget,
        seg_btns: Vec<(&'static str, QToolButton)>, list_mode: RefCell<String>, br: RefCell<Option<Rc<dyn HomeBrowser>>>, sugg: RefCell<Option<SuggestController>>, dirty: Cell<bool>,
        /// Odkłada odświeżenie po zmianie danych (120 ms).
        pub rt: QTimer,
        /// Dokładne tło ramki po zakończeniu zmiany rozmiaru.
        pt: QTimer,
        /// Okno prywatne: zaćmienie i krótka informacja zamiast zegara, kafelków i Księżyca.
        pub private: Option<PrivateInfo>,
    }
}
/// Części ekranu okna prywatnego: miejsce na zaćmienie i trzy wiersze informacji.
#[derive(Clone, Copy)] pub struct PrivateInfo { pub disc: QWidget, pub info: QWidget }
fn clear_box() -> QWidget { let w = QWidget::new(); w.setObjectName(b"clear"); w }
fn single(parent: &QObject) -> QTimer { let t = QTimer::new_Object(parent); t.setSingleShot(true); t }

impl HomePage {
    pub fn new(store: &Store) -> HomePage { HomePage::build(store, false) }
    /// Ekran główny karty w oknie prywatnym.
    pub fn private(store: &Store) -> HomePage { HomePage::build(store, true) }
    fn build(store: &Store, private: bool) -> HomePage {
        let w = sub_widget("HomePage", Nil);
        let outer = QHBoxLayout::new_Widget(w); outer.setContentsMargins(24, 0, 24, 0);
        let content = clear_box(); content.setMaximumWidth(940);
        outer.addStretch_i(1); outer.addWidget_Widget_i(content, 100); outer.addStretch_i(1);
        let lay = QVBoxLayout::new_Widget(content); lay.setContentsMargins(0, 26, 0, 14); lay.setSpacing(10);

        // nagłówek jak w filmie pokazowym: duży, cienki zegar i data (zmieniające się podpisy nie są wyświetlane)
        let headbox = clear_box(); let hb = QVBoxLayout::new_Widget(headbox); hb.setContentsMargins(0, 10, 0, 0); hb.setSpacing(0);
        let big = |name: &[u8]| { let l = QLabel::new(); l.setObjectName(name); l.setAlignment(Al::AlignCenter); hb.addWidget(l); l };
        let disc = if private { clear_box() } else { QWidget::null() }; if private {   // bez rodzica zostałby w pamięci po zamknięciu karty
            disc.setFixedHeight(200); hb.addWidget(disc); hb.addSpacing(6); let t = big(b"privtitle"); t.setText("Okno prywatne"); hb.addSpacing(8);
            big(b"privsub").setText("Gdy zamkniesz ostatnie okno prywatne, Luna zapomni, co tu było.");
        }
        let clock = big(b"homeclock"); let date = big(b"homedate"); if private { clock.hide(); date.hide(); }
        lay.addStretch_i(1);   // treść wyśrodkowana w pionie, jak w filmie
        lay.addWidget(headbox); lay.addSpacing(30);

        let search = QLineEdit::new(); search.setObjectName(b"search");
        search.addAction_Icon_ActionPosition(&glyph("search"), QLineEditE::ActionPosition::LeadingPosition);
        search.setMaximumWidth(560); search.setMinimumWidth(320); search.setFixedHeight(50);   // jak w filmie
        lay.addWidget_Widget_i_AlignmentFlag(search, 0, Al::AlignHCenter);

        let apps_head = clear_box(); let top = QHBoxLayout::new_Widget(apps_head); top.setContentsMargins(0, 0, 0, 0);
        let title = QLabel::new_s("Aplikacje"); title.setObjectName(b"h1");
        let count = QLabel::new(); count.setObjectName(b"muted");
        let add = QPushButton::new(); gicon(&add, "plus", 18); add.setObjectName(b"round"); add.setFixedSize_i_i(34, 34); add.setToolTip("Dodaj aplikację");
        top.addWidget(title); top.addStretch(); top.addWidget(count); top.addSpacing(8); top.addWidget(add);
        lay.addWidget(apps_head); apps_head.hide();   // liczba i „+” → kafelek „+” na końcu (jak w filmie)
        lay.addSpacing(30);

        let grid = QListWidget::new(); grid.setObjectName(b"grid");
        grid.setViewMode(QListViewE::ViewMode::IconMode);
        grid.setIconSize(&QSize::new_i_i(54, 54)); grid.setGridSize(&QSize::new_i_i(82, 88));
        grid.setHorizontalScrollBarPolicy(ScrollBarAlwaysOff); grid.setVerticalScrollBarPolicy(ScrollBarAlwaysOff);
        grid.setMovement(QListViewE::Movement::Snap);
        grid.setResizeMode(QListViewE::ResizeMode::Adjust);
        grid.setDragDropMode(QAbstractItemViewE::DragDropMode::InternalMove);
        grid.setContextMenuPolicy(Qt::ContextMenuPolicy::CustomContextMenu);
        grid.setWordWrap(true); QListView(grid.0).setSpacing(6);
        lay.addWidget_Widget_i_AlignmentFlag(grid, 0, Al::AlignHCenter);
        let private = private.then(|| {
            grid.hide(); let info = clear_box(); let v = QVBoxLayout::new_Widget(info); v.setContentsMargins(0, 0, 0, 0); v.setSpacing(12);
            for (icon, name, text) in [("private", "Znika", "historia, wpisane frazy, ciasteczka i logowania"), ("download", "Zostaje", "pobrane pliki i dodane zakładki"), ("eye", "Nadal widoczne", "strony i dostawca internetu widzą Twoje połączenie")] {
                let row = clear_box(); let h = QHBoxLayout::new_Widget(row); h.setContentsMargins(0, 0, 0, 0); h.setSpacing(12);
                let i = QLabel::new(); i.setPixmap(&glyph_c(icon, "#d9c7ff").pixmap_i_i(18, 18)); i.setFixedSize_i_i(18, 18); h.addWidget(i);
                let t = QLabel::new_s(&format!("<span style='color:#ececec;font-weight:500'>{name}:</span> {text}")); t.setObjectName(b"privsub"); h.addWidget(t); h.addStretch(); v.addWidget(row);
            }
            lay.addWidget_Widget_i_AlignmentFlag(info, 0, Al::AlignHCenter); PrivateInfo { disc, info }
        });
        lay.addStretch_i(1);

        let seg_box = clear_box(); let seg = QHBoxLayout::new_Widget(seg_box); seg.setContentsMargins(0, 0, 0, 0); seg.setSpacing(6); let sg = QButtonGroup::new_Object(w); let mut seg_btns = vec![];
        for (key, text) in [("recent", "Ostatnie"), ("closed", "Ostatnio zamknięte"), ("reading", "Kontynuuj czytanie")] {
            let b = QToolButton::new(); b.setObjectName(b"aipick"); b.setCheckable(true); b.setText(text); hand(&b);
            sg.addButton(b); seg.addWidget(b); seg_btns.push((key, b));
        }
        seg.addStretch(); lay.addWidget(seg_box);
        seg_box.hide();   // jak w filmie: ostatnie / zamknięte / do przeczytania są w menu Luny → Historia i Do przeczytania
        let recent = QListWidget::new(); recent.setObjectName(b"recent");
        recent.setIconSize(&QSize::new_i_i(38, 38)); QListView(recent.0).setSpacing(6);
        lay.addWidget_Widget_i(recent, 2); recent.hide();
        grid.viewport().setMouseTracking(true); grid.viewport().installEventFilter(w);   // rączka tylko nad kafelkiem
        w.set_eventFilter(move |o, e| {
            if alive(grid.0) && o.0 == grid.viewport().0 && e.type_() == 5 {   /* MouseMove */ if grid.itemAt(&QMouseEvent(e.0).position().toPoint()).is_null() { grid.viewport().unsetCursor(); } else { hand(&grid.viewport()); } }
            w.base_eventFilter(o, e)
        });
        grid.viewport().setAutoFillBackground(false); recent.viewport().setAutoFillBackground(false);

        let me = HomePage::make(w, Signal::new(), store.clone(), headbox, clock, date, single(&w), search, count, grid, recent, seg_btns,
            RefCell::new(store.settings.get("home_list").s_or("recent")), RefCell::default(), RefCell::default(), Cell::new(false), single(&w), single(&w), private);
        if private.is_some() { search.setObjectName(b"privsearch"); }
        me.pt.on_timeout(move || w.update()); me.ct.on_timeout(bind!(me, | | me.tick_clock())); me.tick_clock();
        search.on_returnPressed(bind!(me, | | me.do_search())); add.on_clicked(bind!(me, |_| me.add_dialog()));
        grid.on_itemClicked(bind!(me, |it| me.tile_clicked(&it))); grid.on_customContextMenuRequested(bind!(me, |p| me.menu(&p)));
        grid.model().on_rowsMoved(bind!(me, |_, _, _, _, _| me.reordered()));
        for (key, b) in me.seg_btns.clone() { b.on_clicked(bind!(me, |_| me.set_list_mode(key))); }
        recent.on_itemClicked(bind!(me, |it| me.recent_clicked(&it)));
        w.set_paintEvent(bind!(me, |_| me.paint())); w.set_hideEvent(bind!(me, |e| { me.ct.stop(); me.w.base_hideEvent(e); }));
        w.set_showEvent(bind!(me, |e| me.shown(&e))); w.set_resizeEvent(bind!(me, |e| me.resized(&e)));
        me.rt.on_timeout(bind!(me, | | me.refresh()));
        store.changed.connect(&w, bind!(me, |_| me.soon()));
        me.refresh(); me
    }

    /// Ekran główny dla nowej karty: przygotowany wcześniej w wolnej chwili albo budowany od razu. Trzeba go od razu włożyć do karty (do tej pory należy do okna z `prepare`).
    pub fn take(store: &Store) -> HomePage {
        let me = SPARE.with(|s| s.take()).filter(|x| alive(x.w.0) && x.store == *store); let Some(me) = me else { return HomePage::new(store) };
        if me.dirty.get() { me.refresh(); } me.tick_clock(); me
    }
    /// Przygotowuje jeden ekran na zapas: style i układ są już policzone, gdy użytkownik otworzy kartę. `host` – okno, z którym zapas znika.
    pub fn prepare(store: &Store, host: &QWidget, w: i64, h: i64) {
        if SPARE.with(|s| s.borrow().as_ref().is_some_and(|x| alive(x.w.0))) { return; }
        let me = HomePage::new(store); me.w.hide(); me.w.setParent(host); me.w.move_i_i(-w - 50, 0); me.w.resize_i_i(w, h); polish_all(&me.w); if !me.w.layout().is_null() { me.w.layout().activate(); } let old = SPARE.with(|s| s.replace(Some(me))); drop(old);
    }

    /// Odświeżanie kafelków tylko gdy strona jest widoczna; w tle jedynie znacznik „do odświeżenia”.
    fn soon(&self) { if self.w.isVisible() { self.rt.start_i(120) } else { self.dirty.set(true) } }
    pub fn attach_suggest(&self, browser: Rc<dyn HomeBrowser>) {
        let s = SuggestController::new(&self.search, browser.clone()); let old = self.br.replace(Some(browser)); drop(old);
        self.search.on_returnPressed(bind!(s, | | s.hide())); let old = self.sugg.replace(Some(s)); drop(old);
    }
    /// Podpowiedzi pola wyszukiwania (po `attach_suggest`).
    pub fn sugg(&self) -> Option<SuggestController> { self.sugg.borrow().clone() }
    fn browser(&self) -> Option<Rc<dyn HomeBrowser>> { self.br.borrow().clone() }

    /// Przyciski „Ostatnie”, „Ostatnio zamknięte”, „Kontynuuj czytanie” (ukryte jak w oryginale).
    pub fn seg_buttons(&self) -> Vec<QToolButton> { self.seg_btns.iter().map(|b| b.1).collect() }
    #[doc(hidden)] pub fn reload_mode(&self) { *self.list_mode.borrow_mut() = self.store.settings.get("home_list").s_or("recent"); }
    /// (do odświeżenia, zegar chodzi) – testy
    #[doc(hidden)] pub fn test_state(&self) -> (bool, bool) { (self.dirty.get(), self.ct.isActive()) }

    fn paint(&self) { if let Some(x) = &self.private { return self.paint_private(x); } self.paint_pane(); self.paint_moon(); }
    /// Okno prywatne: ciemnofioletowa ramka i całkowite zaćmienie nad nagłówkiem.
    fn paint_private(&self, x: &PrivateInfo) {
        let p = Pt::aa(&*self.w); let r = rf(0.5, 0.5, self.w.width() as f64 - 1.0, self.w.height() as f64 - 1.0); p.setPen_Pen(&pen(&col("#241b33"), 1.0)); p.setBrush(&brush("#0c0911")); p.drawRoundedRect(&r, 12.0, 12.0);
        let c = x.disc.mapTo(self.w, &QPoint::new_i_i(x.disc.width() / 2, x.disc.height() / 2)); draw_eclipse(&p, (c.x() as f64, c.y() as f64), x.disc.height() as f64);
    }
    /// Księżyc wybrany w Ustawienia → Wygląd; bez niego nic się nie rysuje.
    fn paint_moon(&self) {
        let look = moon_look(); let bright = look.kind == "behind"; if get_attr::<bool>(&self.date, "jasna").is_some_and(|x| *x) != bright {   // data na tle tarczy musi być jaśniejsza; styl zmienia się po malowaniu
            set_attr(&self.date, "jasna", bright); let d = self.date; single_shot(0, move || if alive(d.0) { d.setStyleSheet(if bright { "color:#d6d6d6" } else { "" }) });
        }
        if look.kind == "off" || self.w.width() < 200 || self.w.height() < 200 { return; }
        let y = |x: &QWidget, dy: i64| x.mapTo(self.w, &QPoint::new_i_i(0, dy)).y() as f64; let g = QWidget(self.grid.0); let p = Pt::aa(&*self.w);
        draw_moon(&p, &look, &MoonPlace { w: self.w.width() as f64, h: self.w.height() as f64, head_top: y(&self.headbox, 0), head_bottom: y(&self.headbox, self.headbox.height()), tiles_bottom: y(&g, g.height()) }, self.w.dpr(), now());
    }
    fn paint_pane(&self) {
        let mode = bg_mode(); if mode != "night" && mode != "stars" { return; }
        let (w, h, d) = (self.w.width(), self.w.height(), self.w.dpr()); if w < 2 || h < 2 { return; } let key = (w, h, (d * 100.0).round() as i64, mode == "stars"); let p = Pt::on(&*self.w);
        let old = PANE.with(|c| c.borrow().clone());
        if let Some((k, pm)) = &old {
            if *k == key { p.drawPixmap_i_i_Pixmap(0, 0, pm); return; }
            if (k.2, k.3) == (key.2, key.3) && (self.pt.isActive() || (k.0 - w).abs() + (k.1 - h).abs() < 60) && self.w.isVisible() {   // trwa zmiana rozmiaru: rozciągnięty poprzedni obraz, dokładny po 60 ms ciszy
                self.pt.start_i(60); p.drawPixmap_RectF_Pixmap_RectF(&QRectF::new_Rect(&self.w.rect()), pm, &QRectF::new_Rect(&pm.rect())); return;
            }
        }
        let pm = QPixmap::new_i_i((w as f64 * d).ceil() as i64, (h as f64 * d).ceil() as i64); pm.setDevicePixelRatio(d); pm.fill_Color(&rgba(0, 0, 0, 0)); Self::draw_pane(&pm, w, h, &mode);
        p.drawPixmap_i_i_Pixmap(0, 0, &pm); PANE.with(|c| *c.borrow_mut() = Some((key, pm)));
    }
    /// Ramka jak w filmie: poświata i obwódka.
    fn draw_pane(pm: &QPixmap, w: i64, h: i64, mode: &str) {
        let p = Pt::aa(pm); let r = QRectF::new_Rect(&QRect::new_i_i_i_i(0, 0, w, h)).adjusted(0.5, 0.5, -0.5, -0.5);
        let g = QRadialGradient::new_PointF_f(&pf(r.center().x(), r.top() + r.height() * 0.3), (r.width() * 0.55).max(500.0));
        let a = if mode == "stars" { 120 } else { 255 };   // przy gwiazdach ramka półprzezroczysta – gwiazdy prześwitują
        g.setColorAt(0.0, &rgba(26, 26, 26, a)); g.setColorAt(1.0, &rgba(18, 18, 18, a));
        p.setPen_Pen(&pen(&col(txt::PANE_LINE), 1.0)); p.setBrush(&grad(&g)); p.drawRoundedRect(&r, 12.0, 12.0);
    }
    /// Zegar ekranu głównego: odświeżany raz na minutę (w pełnej minucie) i tylko, gdy ekran jest widoczny.
    pub fn tick_clock(&self) {
        let now = now(); let [y, m, d, h, min, sec] = local_parts(now);
        let ms = now.duration_since(UNIX_EPOCH).map_or(0, |x| x.subsec_millis()) as i64;
        self.clock.setText(&format!("{h:02}:{min:02}"));
        self.date.setText(&format!("{}, {d} {}", DAYS[(luna_base::days_from_civil(y, m, d) + 3).rem_euclid(7) as usize], MONTHS[(m - 1).clamp(0, 11) as usize]));   // 1970-01-01 to czwartek
        if min == 0 && moon_look().kind != "off" { self.w.update(); }   // faza przesuwa się o pół stopnia na godzinę
        if self.w.isVisible() { self.ct.start_i(500.max((60 - sec) * 1000 - ms + 30)); }
    }
    fn shown(&self, e: &QShowEvent) {
        self.w.base_showEvent(*e); self.tick_clock();
        // wejście jak w filmie: zegar, wyszukiwarka i aplikacje wyłaniają się po kolei
        soft_reveal(&[self.headbox, QWidget(self.search.0), self.private.map_or(QWidget(self.grid.0), |x| x.info)], 0, 80, 420, 0.45);
        self.side(true); if self.dirty.get() { self.refresh(); } else if *self.list_mode.borrow() != "recent" { self.fill_list(); }   // zamknięte karty i lista do przeczytania zmieniają się poza ekranem głównym
    }

    /// Lista pod kafelkami: „recent”, „closed” albo „reading”.
    pub fn set_list_mode(&self, key: &str) { *self.list_mode.borrow_mut() = key.into(); self.store.settings.set("home_list", key); self.store.save_soon(); self.fill_list(); }
    fn recent_clicked(&self, it: &QListWidgetItem) {
        let d = V::from(it.data(UserRole)); let br = self.browser();
        match (&d, d.at(0).str(), br) {
            (V::Str(u), _, _) if !u.is_empty() => self.opened.emit(u.to_string()),
            (_, Some("closed"), Some(b)) => { if let Some(i) = b.closed().iter().position(|c| c.id == d.at(1).i()) { b.restore_closed(i); } }
            (_, Some("read"), Some(b)) => { if let Some(x) = read_later().iter().find(|x| x.get("id") == d.at(1)).and_then(|x| x.dict()) { b.open_read_later(&x); } }
            _ => {}
        }
    }
    /// Lista pod kafelkami: ostatnio odwiedzone, ostatnio zamknięte karty albo niedokończone „Do przeczytania”.
    pub fn fill_list(&self) {
        let mode = self.list_mode.borrow().clone(); let btn = |k: &str| self.seg_btns.iter().find(|b| b.0 == k).map(|b| b.1);
        let b = btn(&mode); let mode = if b.is_some() { mode } else { "recent".into() }; if let Some(b) = b.or(btn("recent")) { b.setChecked(true); }
        let mut closed = self.browser().map(|b| b.closed()).unwrap_or_default(); closed.reverse();
        let mut reading = read_later().to_vec(); reading.sort_by(|a, b| b.get("t").f().total_cmp(&a.get("t").f())); reading.retain(|x| !x.get("read").truthy());
        for (k, t, n) in [("closed", "Ostatnio zamknięte", closed.len()), ("reading", "Kontynuuj czytanie", reading.len())] { if let Some(b) = btn(k) { b.setText(&if n > 0 { format!("{t} · {n}") } else { t.into() }); } }
        self.recent.clear();
        let add = |title: &str, sub: &str, data: V, tip: &str| {
            let it = QListWidgetItem::new_Icon_s(&make_icon(title, 0), &format!("{title}\n{sub}")); it.setData(UserRole, &data.json());
            it.setSizeHint(&QSize::new_i_i(0, 60)); it.setToolTip(tip); self.recent.addItem(it);
        };
        let (empty, n) = match mode.as_str() {
            "closed" => {
                for c in &closed { add(if c.title.is_empty() { &c.url } else { &c.title }, &(host_of(&c.url) + "  ·  kliknij, aby przywrócić"), list!["closed", c.id].into(), &c.url); }
                ("Brak zamkniętych kart w tej sesji. Przywracanie: Ctrl+Shift+T.", closed.len())
            }
            "reading" => {
                for x in reading.iter().take(12) { let u = x.get("url").s(); let p = local_parts(at(x.get("t").f())); add(&x.get("title").s(), &format!("{}  ·  odłożone {:02}.{:02}", host_of(&u), p[2], p[1]), list!["read", x.get("id")].into(), &u); }
                ("Nic nie czeka na przeczytanie – odłóż stronę skrótem Ctrl+Shift+O.", reading.len())
            }
            _ => {
                let r = self.store.recent(); for x in r.iter() { let u = x.get("url").s(); add(&x.get("name").s(), &host_of(&u), u.as_str().into(), &u); }
                ("Tu pojawią się ostatnio odwiedzane strony.", r.len())
            }
        };
        if n == 0 { let it = QListWidgetItem::new_s(empty); it.setFlags(Qt::ItemFlag::NoItemFlags); it.setForeground(&brush("#6f6f6f")); self.recent.addItem(it); }
    }

    pub fn refresh(&self) {
        self.dirty.set(false);
        self.search.setPlaceholderText(if self.private.is_some() { "Szukaj prywatnie lub wpisz adres" } else { "Szukaj lub wpisz adres" });
        let items = self.store.items(); let n = items.len() as i64;
        self.count.setText(&format!("{n} {}", plural(n)));
        self.grid.blockSignals(true); self.grid.clear();
        let add = |icon: &QIcon, name: &str, url: &str, tip: &str| {
            let it = QListWidgetItem::new_Icon_s(icon, name); it.setData(UserRole, &url.into()); it.setTextAlignment(Al::AlignHCenter); it.setToolTip(tip); it
        };
        for b in items.iter() { let (name, url) = (b.get("name").s(), b.get("url").s()); self.grid.addItem(add(&make_icon(&name, 0), &name, &url, &url)); }
        let it = add(&add_tile_icon(), "Dodaj", ADD, "Dodaj aplikację do ekranu głównego");
        it.setFlags(Qt::ItemFlag::ItemIsEnabled);   // nie da się go przesunąć – zawsze na końcu
        self.grid.addItem(it);
        self.grid.blockSignals(false); self.fit_grid();
        self.fill_list();
    }
    fn tile_clicked(&self, it: &QListWidgetItem) { let u = V::from(it.data(UserRole)).s(); if u == ADD { self.add_dialog() } else { self.opened.emit(u) } }
    /// Rząd kafelków wyśrodkowany pod wyszukiwarką (jak w filmie): siatka ma dokładnie szerokość kafelków.
    fn fit_grid(&self) {
        let n = self.grid.count().max(1); let g = self.grid.gridSize(); let (gw, gh) = (g.width(), g.height());
        let cols = 1.max(n.min(300.max(self.w.width() - 120).div_euclid(gw))); let rows = (n + cols - 1) / cols;
        self.grid.setFixedSize_i_i(cols * gw + 8, rows.min(4) * gh + 8); if moon_look().kind != "off" { self.w.update(); }
    }
    fn resized(&self, e: &QResizeEvent) {
        self.fit_grid();
        self.w.base_resizeEvent(*e);   // pole wyszukiwania: szerokie, ale z marginesem po bokach
        self.search.setFixedWidth(((self.w.width() as f64 * 0.86) as i64).clamp(320, 560));
        self.side(false); if let Some(x) = &self.private { x.disc.setFixedHeight((self.w.height() - 330).clamp(90, 220)); }   // niskie okno: mniejsza tarcza, treść się mieści
    }
    fn side(&self, shown: bool) { if self.private.is_none() && !SPARE.with(|s| s.borrow().as_ref().is_some_and(|x| x == self)) { if let Some(f) = home_hooks(|h| h.side.borrow().clone()) { let me = self.clone(); if shown { f(&me, true) } else { single_shot(0, move || if alive(me.w.0) { f(&me, false) }) } } } }
    fn do_search(&self) { let t = self.search.text(); let t = strip(&t); if !t.is_empty() { self.opened.emit(t.into()); self.search.clear(); } }
    /// Po przeciągnięciu kafelka: nowa kolejność trafia do pliku.
    fn reordered(&self) {
        let l = List::new();
        for i in 0..self.grid.count() { let it = self.grid.item(i); let u = V::from(it.data(UserRole)); if u != ADD { l.push(dict! {"name" => it.text(), "url" => u}); } }
        self.store.set_items(l); self.store.save(false);
    }
    pub fn add_dialog(&self) {
        let have: HashSet<String> = self.store.items().iter().map(|b| b.get("url").s()).collect();
        let Some(f) = home_hooks(|h| h.add_dialog.borrow().clone()) else { return };
        if let Some(v) = f(&self.w, &have) { for (n, u) in v { self.store.add(&n, &u, false); } self.store.save(true); }
    }
    fn menu(&self, pos: &QPoint) {
        let it = self.grid.itemAt(pos); if it.is_null() || V::from(it.data(UserRole)) == ADD { return; }
        let m = QMenu::new_Widget(self.w); let (edit, icon, del) = (m.addAction("Edytuj"), m.addAction("Odśwież ikonę"), m.addAction("Usuń"));
        let row0 = self.grid.row(it); let b = usize::try_from(row0).ok().filter(|i| *i < self.store.items().len()).map(|i| self.store.items().at(i as i64).d().copy());
        let act = m.exec_Point(&self.grid.mapToGlobal(pos)); m.deleteLater();
        // w czasie otwartego menu lista mogła się odświeżyć (np. pobrana ikona) – kafelek szukamy po nazwie i adresie
        let Some(b) = b else { return };
        let find = || self.store.items().iter().position(|x| x.get("url") == b.get("url") && x.get("name") == b.get("name"));
        let Some(row) = find() else { return }; if act.is_null() { return; }
        let (name0, url0) = (b.get("name").s(), b.get("url").s());
        if act.0 == del.0 { self.store.items().remove(row); self.store.save(true); }
        else if act.0 == icon.0 { self.store.fetch_icon(&url0, true); }
        else if act.0 == edit.0 {
            let Some(name) = get_text(&self.w, "Edytuj", "Nazwa:", &name0) else { return }; if strip(&name).is_empty() { return; }
            let Some(url) = get_text(&self.w, "Edytuj", "Adres:", &url0) else { return };
            if !strip(&url).is_empty() {
                let url = normalize(&url); let Some(row) = find() else { return };
                self.store.items().set(row, dict! {"name" => strip(&name), "url" => url.as_str()});
                self.store.fetch_icon(&url, false); self.store.save(true);
            }
        }
    }
}
