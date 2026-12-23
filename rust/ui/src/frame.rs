//! Ramka widgetu, płynne przewijanie, panele boczne i ich zarządca.
use crate::{anim::*, bg::paint_glass, ext::*, icons::*, sound::ui_sound};
use luna_base::{txt, Store};
use luna_core::{qt::*, *};
use std::{any::Any, cell::{Cell, OnceCell, RefCell}, rc::Rc};
use Qt::{AlignmentFlag as Al, MouseButton::LeftButton};

/// Tworzy widget o podanej nazwie (w Pythonie `make_widget`): zwykle `|wid, store, host| WidgetFrame::new(wid, store, host, |f| Rc::new(Notatki::new(f)))`.
pub type MakeWidget = dyn Fn(&str, &Store, &WidgetHost) -> WidgetFrame;
/// Połączenia „w górę” warstwy wyglądu – wypełnia je pakiet z widgetami przed utworzeniem `WidgetHost`.
#[derive(Default)]
pub struct Hooks {
    /// `make_widget(wid, store, host)`: fabryka widgetów. Pusta – panele nie tworzą żadnych widgetów.
    pub make_widget: RefCell<Option<Rc<MakeWidget>>>,
}
thread_local! { static HOOKS: Hooks = Hooks::default(); static FRAMES: RefCell<Vec<W<WidgetFrame>>> = RefCell::default(); }
pub fn ui_hooks<R>(f: impl FnOnce(&Hooks) -> R) -> R { HOOKS.with(f) }
/// Okno przeglądarki widziane przez panele (w Pythonie `host.browser`).
pub trait HostBrowser {
    /// Kliknięto szynę panelu („left” albo „right”).
    fn toggle_sidebar(&self, side: &str);
    /// Zmienił się zestaw widgetów – przelicz szerokość paneli.
    fn update_sidebars(&self);
    /// „Rynek Widgetów…” z menu widgetu.
    fn open_market(&self);
    /// Otwiera adres w nowej karcie.
    fn open_url_new_tab(&self, url: &str);
}

/// Zachowanie konkretnego widgetu (metody do nadpisania z `WidgetFrame`). Timery i sieć tylko między `start` i `stop`.
pub trait Widget: 'static {
    /// Buduje treść w `f.lay` i pozycje w `f.menu`; wołane raz, w konstruktorze ramki.
    fn build(&self, _f: &WidgetFrame) {}
    fn start(&self) {}
    fn stop(&self) {}
    /// Sprzątanie przy wyłączeniu widgetu (zapis danych).
    fn teardown(&self) {}
    fn refresh_now(&self) {}
    /// Dane zmieniły się poza widgetem (np. synchronizacja) – wczytaj je ponownie.
    fn reload(&self) {}
    /// Dostęp do właściwego typu: `f.widget().as_any().downcast_ref::<Notatki>()`.
    fn as_any(&self) -> &dyn Any;
}

class! {
    /// Szklana ramka widgetu: nagłówek (tytuł, zwijanie, menu) + treść. Timery i sieć działają tylko, gdy
    /// widget jest widoczny i rozwinięty (start/stop); po wyłączeniu widget jest usuwany z pamięci.
    pub struct WidgetFrame(QFrame) {
        pub wid: String, pub store: Store, host: W<WidgetHost>,
        pub head: QWidget, pub title: QLabel, pub badge: QLabel, pub menu: QMenu, pub menu_btn: QToolButton, pub fold_btn: QToolButton,
        pub body: QWidget, /** Układ treści widgetu. */ pub lay: QVBoxLayout,
        pub collapsed: Cell<bool>, pub running: Cell<bool>, live: Cell<bool>, press: RefCell<Option<QPoint>>,
        anim: OnceCell<FluidAnimation>, imp: RefCell<Option<Rc<dyn Widget>>>,
    }
}
/// Wszystkie istniejące ramki widgetów.
pub fn all_frames() -> Vec<WidgetFrame> { FRAMES.with(|f| { f.borrow_mut().retain(|x| x.up().is_some_and(|f| alive(f.w.0))); f.borrow().iter().filter_map(|x| x.up()).collect() }) }
impl WidgetFrame {
    /// `make` dostaje gotową, pustą ramkę i zwraca zachowanie widgetu; zaraz potem ramka woła jego `build`.
    pub fn new(wid: &str, store: &Store, host: &WidgetHost, make: impl FnOnce(&WidgetFrame) -> Rc<dyn Widget>) -> WidgetFrame {
        let w = QFrame::new(); w.setObjectName(b"wf"); w.setSizePolicy_Policy_Policy(QSizePolicyE::Policy::Ignored, QSizePolicyE::Policy::Minimum);   // szerokość narzuca panel, nie zawartość
        let v = QVBoxLayout::new_Widget(&w); v.setContentsMargins(0, 0, 0, 0); v.setSpacing(0);
        let head = QWidget::new(); head.setObjectName(b"clear"); let h = QHBoxLayout::new_Widget(head); h.setContentsMargins(16, 9, 8, 4); h.setSpacing(2);
        let title = crate::elide_label(); title.setText(&txt::WIDGETS().get(wid).at(0).s().to_uppercase()); title.setObjectName(b"cap");
        let badge = QLabel::new(); badge.setObjectName(b"badge"); badge.hide();
        h.addWidget(title); h.addSpacing(6); h.addWidget(badge); h.addStretch();
        let menu = QMenu::new_Widget(&w); let menu_btn = QToolButton::new(); gicon(&menu_btn, "dots", 18); menu_btn.setObjectName(b"more");
        menu_btn.setFixedSize_i_i(26, 26); menu_btn.setPopupMode(QToolButtonE::ToolButtonPopupMode::InstantPopup); menu_btn.setMenu(menu);
        let fold_btn = QToolButton::new(); fold_btn.setFixedSize_i_i(26, 26); fold_btn.setIconSize(&QSize::new_i_i(16, 16)); fold_btn.setToolTip("Zwiń / rozwiń");
        h.addWidget(menu_btn); h.addWidget(fold_btn); v.addWidget(head);
        let body = QWidget::new(); body.setObjectName(b"clear"); let lay = QVBoxLayout::new_Widget(body); lay.setContentsMargins(16, 0, 16, 14); lay.setSpacing(6); v.addWidget(body);
        let collapsed = store.wcfg(wid).get("collapsed").truthy();
        let me = WidgetFrame::make(w, wid.to_owned(), store.clone(), host.weak(), head, title, badge, menu, menu_btn, fold_btn, body, lay, Cell::new(collapsed), Cell::new(false), Cell::new(true), RefCell::new(None), OnceCell::new(), RefCell::new(None));
        FRAMES.with(|f| f.borrow_mut().push(me.weak()));
        w.on_destroyed(bind!(me, |_o| { let x = me.imp.borrow_mut().take(); drop(x); }));   // widget trzyma ramkę, ramka widget – rozłączamy
        fold_btn.on_clicked(bind!(me, |_c| me.toggle()));
        // nagłówek: kliknięcie zwija, przeciągnięcie przenosi widget (kolejność albo drugi panel)
        hand(&head); head.set_mousePressEvent(bind!(me, |e| { let p = (e.button() == LeftButton).then(|| e.position().toPoint()); *me.press.borrow_mut() = p; }));
        head.set_mouseMoveEvent(bind!(me, |e| me.head_move(e)));
        head.set_mouseReleaseEvent(bind!(me, |e| { let p = me.press.borrow_mut().take(); if p.is_some() && e.button() == LeftButton { me.toggle(); } }));
        // zwijanie widgetu: łagodny start i koniec (InOutCubic) zamiast stałej prędkości – płynniejsze dla oka
        let anim = FluidAnimation::new(&body, "maximumHeight", &w); anim.set_duration(200); anim.set_easing(QEasingCurveE::Type::InOutCubic);
        anim.finished.connect(&w, bind!(me, |_x| { if me.collapsed.get() { me.body.hide(); } me.body.setMaximumHeight(16777215); })); let _ = me.anim.set(anim);
        w.set_showEvent(bind!(me, |e| { me.w.base_showEvent(e); single_shot(0, bind!(me, | | me.sync_active())); }));
        w.set_hideEvent(bind!(me, |e| { me.w.base_hideEvent(e); me.sync_active(); }));
        w.set_paintEvent(bind!(me, |_e| paint_glass(&me.w)));
        let imp = make(&me); *me.imp.borrow_mut() = Some(imp.clone()); imp.build(&me);
        if !menu.actions().is_empty() { menu.addSeparator(); }
        menu.addAction_s_cb("Zwiń / rozwiń", bind!(me, | | me.toggle()));
        menu.addAction_s_cb("Przesuń w górę", bind!(me, | | if let Some(h) = me.host() { h.move_by(&me.wid, -1) }));
        menu.addAction_s_cb("Przesuń w dół", bind!(me, | | if let Some(h) = me.host() { h.move_by(&me.wid, 1) }));
        menu.addAction_s_cb("Przenieś na drugą stronę", bind!(me, | | if let Some(h) = me.host() { h.flip(&me.wid) }));
        menu.addAction_s_cb("Odinstaluj widget", bind!(me, | | me.store.set_wcfg(&me.wid, true, &dict! {"on" => false})));
        menu.addAction_s_cb("Rynek Widgetów…", bind!(me, | | if let Some(h) = me.host() { h.browser.open_market() }));
        body.setVisible(!collapsed); me.fold_icon(); me
    }
    pub fn host(&self) -> Option<WidgetHost> { self.host.up() }
    /// Zachowanie widgetu (None dopiero po usunięciu ramki).
    pub fn widget(&self) -> Option<Rc<dyn Widget>> { self.imp.borrow().clone() }
    /// Czy widget jeszcze działa (po wyłączeniu odpowiedzi z sieci trzeba pominąć).
    pub fn is_live(&self) -> bool { self.live.get() }
    /// Opakowuje wywołanie zwrotne tak, by nie wywołać go po usunięciu widgetu.
    pub fn guard<A>(&self, f: impl Fn(A) + 'static) -> impl Fn(A) + 'static { let me = self.weak(); move |a| if me.up().is_some_and(|m| m.live.get()) { f(a) } }
    pub fn set_badge(&self, n: i64) { self.badge.setText(&n.to_string()); self.badge.setVisible(n != 0); }
    fn head_move(&self, e: QMouseEvent) {
        let Some(p0) = self.press.borrow().clone() else { return }; if e.buttons() & LeftButton == 0 { return; }
        let p = e.position().toPoint(); if (p.x() - p0.x()).abs() + (p.y() - p0.y()).abs() < QApplication::startDragDistance() { return; }
        *self.press.borrow_mut() = None;
        let md = QMimeData::new(); md.setData(txt::WIDGET_MIME, self.wid.as_bytes()); let d = QDrag::new(&self.head); d.setMimeData(md);
        let pm = self.w.grab_Rect(&QRect::new_i_i_i_i(0, 0, self.w.width(), self.w.height().min(140)));
        d.setPixmap(&pm.scaledToWidth_i_TransformationMode(((pm.width() as f64 / pm.devicePixelRatio().max(1.0) * 0.8) as i64).max(1), Qt::TransformationMode::SmoothTransformation));
        d.setHotSpot(&QPoint::new_i_i(20, 12)); d.exec_DropAction(Qt::DropAction::MoveAction);
    }
    fn fold_icon(&self) { self.fold_btn.setIcon(&glyph_c(if self.collapsed.get() { "chev_right" } else { "chev_down" }, "#9a9a9a")); }
    /// Zwija albo rozwija treść (stan zapisuje się w ustawieniach).
    pub fn toggle(&self) {
        let c = !self.collapsed.get(); self.collapsed.set(c); self.store.set_wcfg(&self.wid, false, &dict! {"collapsed" => c});
        let Some(a) = self.anim.get() else { return }; a.stop();
        if c { a.set_start(self.body.height()); a.set_end(0i64); } else { self.body.setMaximumHeight(0); self.body.show(); a.set_start(0i64); a.set_end(self.body.sizeHint().height().max(1)); }
        a.start(); self.fold_icon(); self.sync_active();
    }
    pub fn anim(&self) -> Option<&FluidAnimation> { self.anim.get() }
    /// Uruchamia albo zatrzymuje widget zależnie od widoczności, zwinięcia i aktywności okna.
    pub fn sync_active(&self) {
        let want = self.w.isVisible() && !self.collapsed.get() && self.host().is_none_or(|h| h.app_active.get());
        if want != self.running.get() { self.running.set(want); if let Some(i) = self.widget() { if want { i.start() } else { i.stop() } } }
    }
    pub fn shutdown(&self) {
        self.live.set(false); let Some(i) = self.widget() else { return };
        if self.running.replace(false) { i.stop(); } i.teardown();
    }
}

class! {
    /// Kółko myszy przewija płynnie (krótka animacja z wygaszeniem) zamiast skokami; gładzik zostaje bez zmian.
    /// Kolejne ruchy kółka w trakcie animacji sumują się do celu – przewijanie nie „szarpie” przy szybkim kręceniu.
    pub struct SmoothScroll(QScrollArea) { anim: OnceCell<FluidAnimation>, goal: Cell<i64> }
}
impl SmoothScroll {
    pub fn new() -> SmoothScroll { let w = QScrollArea::new(); let me = SmoothScroll::make(w, OnceCell::new(), Cell::new(0)); w.set_wheelEvent(bind!(me, |e| me.wheel(e))); me }
    /// Przewijany obszar panelu o stałej szerokości docelowej. Bez tego Qt przydzielał mu szerokość zawartości (bez
    /// pionowego paska); gdy pasek się pojawiał (wysoki panel), widok kurczył się o 8 px i obcinał prawą krawędź kart.
    pub fn sidebar() -> SmoothScroll { let s = SmoothScroll::new(); s.w.set_sizeHint(|| QSize::new_i_i(SIDEBAR_W, 400)); s.w.set_minimumSizeHint(|| QSize::new_i_i(0, 0)); s }
    pub fn anim(&self) -> Option<&FluidAnimation> { self.anim.get() }
    fn wheel(&self, e: QWheelEvent) {
        let sb = self.w.vbar(); let d = e.angleDelta().y();
        if d == 0 || !e.pixelDelta().isNull() || e.modifiers() & Qt::KeyboardModifier::ControlModifier != 0 { self.w.base_wheelEvent(e); return; }
        let a = self.anim.get_or_init(|| { let a = FluidAnimation::new(&sb, "value", &self.w); a.set_duration(220); a.set_easing(QEasingCurveE::Type::OutCubic); self.goal.set(sb.value()); a });
        let base = if a.running() { self.goal.get() } else { sb.value() }; let goal = (base - d).min(sb.maximum()).max(sb.minimum()); self.goal.set(goal);
        a.stop(); a.set_start(sb.value()); a.set_end(goal); a.start(); e.accept();
    }
}
impl Default for SmoothScroll { fn default() -> Self { SmoothScroll::new() } }

/// Szerokość panelu bocznego i jego szyny.
pub const SIDEBAR_W: i64 = 300;
pub const SIDEBAR_RAIL: i64 = 22;
/// Upuszczono widget: (nazwa, strona, miejsce).
pub type OnDrop = Rc<dyn Fn(&str, &str, usize)>;
class! {
    /// Boczny panel: przewijana kolumna widgetów + wąska szyna (drawer). Panel sam zwija się do szyny, gdy w oknie
    /// brakuje miejsca; kliknięcie szyny wysuwa go z powrotem (przeglądarka zwija wtedy drugi, jeśli trzeba).
    pub struct Sidebar(QWidget) {
        pub side: String, store: Store, pub rail_clicked: Signal<String>,
        pub scroll: SmoothScroll, pub inner: QWidget, pub col: QVBoxLayout, pub rail: QToolButton, pub anim: FluidAnimation, marker: QFrame,
        /** Wybór użytkownika (zapisywany). */ pub user_collapsed: Cell<bool>, /** Stan widoczny (może być wymuszony). */ pub collapsed: Cell<bool>,
        frames: RefCell<Vec<WidgetFrame>>, on_drop: RefCell<Option<OnDrop>>,
    }
}
impl Sidebar {
    /// `side`: „left” albo „right”.
    pub fn new(side: &str, store: &Store) -> Sidebar {
        let w = sub_widget("Sidebar", Nil); w.setObjectName(b"clear"); let left = side == "left";
        let lay = QHBoxLayout::new_Widget(w); lay.setContentsMargins(0, 0, 0, 0); lay.setSpacing(0);
        let scroll = SmoothScroll::sidebar(); let sc = scroll.w; sc.setObjectName(b"sb"); sc.setWidgetResizable(true); sc.setFrameShape(QFrameE::Shape::NoFrame);
        sc.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff); sc.viewport().setAutoFillBackground(false);
        // szerokość zawartości < widok (300 − pasek 8 = 292), więc nic nie jest obcinane z paskiem ani bez niego
        let inner = QWidget::new(); inner.setObjectName(b"clear"); inner.setFixedWidth(SIDEBAR_W - 16); let col = QVBoxLayout::new_Widget(inner);
        // marginesy lustrzane: większy po stronie krawędzi okna, mniejszy po stronie szyny
        if left { col.setContentsMargins(8, 12, 0, 12) } else { col.setContentsMargins(0, 12, 8, 12) } col.setSpacing(12); sc.setWidget(inner);
        if left { sc.setLayoutDirection(Qt::LayoutDirection::RightToLeft); inner.setLayoutDirection(Qt::LayoutDirection::LeftToRight); }   // lewy panel: pasek przewijania przy krawędzi okna (po lewej), zawartość bez odwracania
        sc.setAlignment(if left { Al::AlignLeft | Al::AlignAbsolute } else { Al::AlignRight } | Al::AlignTop);
        w.setSizePolicy_Policy_Policy(QSizePolicyE::Policy::Maximum, QSizePolicyE::Policy::Expanding);
        sc.vbar().on_valueChanged(move |_| sc.viewport().update());   // półprzezroczyste tło: pełne odmalowanie przy przewijaniu (bez artefaktów po kopiowaniu pikseli)
        sc.setMinimumWidth(0); sc.setMaximumWidth(SIDEBAR_W);
        let rail = QToolButton::new(); rail.setObjectName(b"rail"); rail.setFixedSize_i_i(18, 64); hand(&rail); rail.setIconSize(&QSize::new_i_i(14, 14));   // uchwyt: wysuń / zwiń panel
        let rb = QVBoxLayout::new(); rb.setContentsMargins(2, 0, 2, 0); rb.addStretch_i(1); rb.addWidget(rail); rb.addStretch_i(1);   // uchwyt w połowie wysokości
        if left { lay.addWidget(sc); lay.addLayout(rb); } else { lay.addLayout(rb); lay.addWidget(sc); }
        let anim = FluidAnimation::new(&sc, "maximumWidth", &w); anim.set_duration(300); anim.set_easing(QEasingCurveE::Type::OutCubic);   // wysuwanie/zwijanie panelu: szybki start, miękkie wyhamowanie
        let c = store.settings.get("sidebar").get(side).truthy(); sc.setVisible(!c);
        w.setAcceptDrops(true);   // upuszczenie widgetu: zmiana kolejności albo przeniesienie z drugiego panelu
        let marker = QFrame::new_Widget(inner); marker.setStyleSheet("background:#e6e6e6;border-radius:1px"); marker.setFixedHeight(3); marker.hide();
        let me = Sidebar::make(w, side.to_owned(), store.clone(), Signal::new(), scroll, inner, col, rail, anim, marker, Cell::new(c), Cell::new(c), RefCell::default(), RefCell::default());
        rail.on_clicked(bind!(me, |_c| me.rail_clicked.emit(me.side.clone())));
        me.anim.finished.connect(w, bind!(me, |_x| { if me.collapsed.get() { me.scroll.w.hide(); } me.scroll.w.setMaximumWidth(SIDEBAR_W); }));
        me.rail_icon();
        w.set_dragEnterEvent(|e| if e.mimeData().hasFormat(txt::WIDGET_MIME) { e.acceptProposedAction(); });
        w.set_dragMoveEvent(bind!(me, |e| {
            if !e.mimeData().hasFormat(txt::WIDGET_MIME) { return; }
            e.acceptProposedAction(); let y = me.marker_y(me.drop_index(&e.position().toPoint()));
            me.marker.setGeometry_i_i_i_i(12, y.max(2), me.inner.width() - 24, 3); me.marker.show(); me.marker.raise_();
        }));
        w.set_dragLeaveEvent(move |_| marker.hide());
        w.set_dropEvent(bind!(me, |e| {
            me.marker.hide(); let f = me.on_drop.borrow().clone();
            if let (true, Some(f)) = (e.mimeData().hasFormat(txt::WIDGET_MIME), f) {
                let wid = String::from_utf8_lossy(&e.mimeData().data(txt::WIDGET_MIME)).into_owned(); f(&wid, &me.side, me.drop_index(&e.position().toPoint())); e.acceptProposedAction();
            }
        }));
        me
    }
    pub fn set_on_drop(&self, f: OnDrop) { *self.on_drop.borrow_mut() = Some(f); }
    /// Widgety w panelu, w kolejności od góry.
    pub fn frames(&self) -> Vec<WidgetFrame> { self.frames.borrow().clone() }
    /// Miejsce, w którym wyląduje widget upuszczony w punkcie `pos` panelu.
    pub fn drop_index(&self, pos: &QPoint) -> usize {
        let y = self.inner.mapFrom(self.w, pos).y() as f64; let v = self.frames();
        v.iter().position(|f| f.w.isVisible() && y < f.w.y() as f64 + f.w.height() as f64 / 2.0).unwrap_or(v.len())
    }
    fn marker_y(&self, i: usize) -> i64 { let v = self.frames(); if let Some(f) = v.get(i) { f.w.y() - 7 } else { v.iter().rfind(|f| f.w.isVisible()).map_or(12, |f| f.w.y() + f.w.height() + 5) } }
    pub fn has_widgets(&self) -> bool { !self.frames.borrow().is_empty() }
    fn rail_icon(&self) {
        let (left, c) = (self.side == "left", self.collapsed.get());
        self.rail.setIcon(&glyph_c(if left != c { "back" } else { "forward" }, "#9a9a9a")); self.rail.setToolTip(if c { "Wysuń panel" } else { "Zwiń panel" });
    }
    pub fn set_user_collapsed(&self, c: bool) { self.user_collapsed.set(c); self.store.settings.sub("sidebar").set(&self.side, c); self.store.save_soon(); }
    /// Ustawia widoczny stan (zwinięty/rozwinięty) – bez zmiany wyboru użytkownika.
    pub fn set_state(&self, c: bool, animate: bool) {
        if c == self.collapsed.get() { return; }
        self.collapsed.set(c); let (a, s) = (&self.anim, self.scroll.w); a.stop();
        if !animate { s.setMaximumWidth(SIDEBAR_W); s.setVisible(!c); }
        else if c { a.set_start(s.width()); a.set_end(0i64); a.start(); ui_sound("panel_close", 0.55, 0); }
        else {
            s.setMaximumWidth(0); s.show(); a.set_start(0i64); a.set_end(SIDEBAR_W); a.start();
            soft_reveal(&self.frames().iter().map(|f| *f.w).collect::<Vec<_>>(), 90, 70, 380, 0.35); ui_sound("panel_open", 0.6, 0);
        }
        self.rail_icon();
    }
    pub fn set_widgets(&self, ws: Vec<WidgetFrame>) {
        while self.col.count() > 0 { self.col.takeAt(0).delete(); }
        for f in &ws { self.col.addWidget(f.w); f.w.show(); }
        self.col.addStretch_i(1); let old = self.frames.replace(ws); drop(old);
    }
}

class! {
    /// Tworzy i usuwa widgety zgodnie z ustawieniami (widoczność, strona, kolejność, funkcje).
    pub struct WidgetHost(QObject) {
        pub store: Store, pub browser: Rc<dyn HostBrowser>, inst: RefCell<Vec<(String, WidgetFrame)>>, media: RefCell<Option<Rc<dyn Any>>>,
        pub app_active: Cell<bool>, pub left: Sidebar, pub right: Sidebar, t: QTimer,
    }
}
impl WidgetHost {
    /// `browser` powinien trzymać okno słabym uchwytem (`W<Browser>`), żeby nie podtrzymywać go w pamięci.
    pub fn new(store: &Store, browser: Rc<dyn HostBrowser>) -> WidgetHost {
        let o = QObject::new(); let t = QTimer::new_Object(&o); t.setSingleShot(true); t.setInterval(30);
        let me = WidgetHost::make(o, store.clone(), browser, RefCell::default(), RefCell::default(), Cell::new(true), Sidebar::new("left", store), Sidebar::new("right", store), t);
        for s in [&me.left, &me.right] { s.rail_clicked.connect(o, bind!(me, |side| me.browser.toggle_sidebar(&side))); s.set_on_drop(Rc::new(bind!(me, |wid, side, i| me.drop_widget(wid, side, i)))); }
        t.on_timeout(bind!(me, | | me.sync())); store.layout_changed.connect(o, move |_| t.start()); me
    }
    /// Okno nieaktywne → wstrzymujemy odpytywanie API i timery widgetów (oszczędność baterii/CPU).
    pub fn set_active(&self, active: bool) { self.app_active.set(active); for f in self.frames() { f.sync_active(); } }
    /// Wspólny obiekt okna tworzony przy pierwszym użyciu (sterowanie muzyką – `MediaSession` z pakietu widgetów).
    pub fn media<T: 'static>(&self, make: impl FnOnce() -> T) -> Rc<T> {
        let old = self.media.borrow().clone(); if let Some(m) = old.and_then(|m| m.downcast::<T>().ok()) { return m; }
        let m = Rc::new(make()); *self.media.borrow_mut() = Some(m.clone()); m
    }
    pub fn frames(&self) -> Vec<WidgetFrame> { self.inst.borrow().iter().map(|x| x.1.clone()).collect() }
    /// Działający widget o tej nazwie.
    pub fn get(&self, wid: &str) -> Option<WidgetFrame> { self.inst.borrow().iter().find(|x| x.0 == wid).map(|x| x.1.clone()) }
    pub fn enabled(&self, wid: &str) -> bool {
        let gate = txt::WIDGETS().get(wid).at(4); let c = self.store.wcfg(wid);
        c.get("on").truthy() && gate.str().is_none_or(|g| self.store.feature(g)) && self.store.feature(&c.get("side").s())
    }
    /// Tworzy brakujące i usuwa wyłączone widgety, potem układa je w panelach.
    pub fn sync(&self) {
        for wid in txt::WIDGETS().d().keys() {
            let (want, have) = (self.enabled(&wid), self.get(&wid));
            match have {
                None if want => if let Some(f) = ui_hooks(|h| h.make_widget.borrow().clone()) { let w = f(&wid, &self.store, self); self.inst.borrow_mut().push((wid, w)); },
                Some(f) if !want => { self.inst.borrow_mut().retain(|x| x.0 != wid); f.shutdown(); f.w.setParent(Nil); f.w.deleteLater(); }
                _ => {}
            }
        }
        for sb in [&self.left, &self.right] {
            let mut v: Vec<(f64, WidgetFrame)> = self.frames().into_iter().filter_map(|f| { let c = self.store.wcfg(&f.wid); (c.get("side") == *sb.side).then(|| (c.get("order").f(), f)) }).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0)); sb.set_widgets(v.into_iter().map(|x| x.1).collect());
        }
        self.browser.update_sidebars();
    }
    fn side_of(&self, wid: &str) -> (String, &'static str) { let s = self.store.wcfg(wid).get("side").s(); let o = if s == "left" { "right" } else { "left" }; (s, o) }
    fn apply(&self, side: &str, a: &[String], b: &[String]) { if side == "left" { self.store.apply_layout(a, b, None) } else { self.store.apply_layout(b, a, None) } }
    /// Przesuwa widget o `delta` miejsc wśród zainstalowanych w tym samym panelu.
    pub fn move_by(&self, wid: &str, delta: i64) {
        let (side, other) = self.side_of(wid); let mut ids = self.store.side_order(&side); let on: Vec<usize> = (0..ids.len()).filter(|i| self.store.wcfg(&ids[*i]).get("on").truthy()).collect();
        let Some(i) = on.iter().position(|k| ids[*k] == wid) else { return }; let j = i as i64 + delta; if j < 0 || j >= on.len() as i64 { return; }
        ids.swap(on[i], on[j as usize]);   // pomijamy niezainstalowane
        self.apply(&side, &ids, &self.store.side_order(other));
    }
    /// Przeciągnięty widget ląduje w panelu `side` przed `index`-tym widocznym widgetem (lub na końcu).
    pub fn drop_widget(&self, wid: &str, side: &str, index: usize) {
        if !txt::WIDGETS().d().has(wid) { return; }
        let v = if side == "left" { &self.left } else { &self.right }.frames(); let before = v.iter().skip(index).find(|f| f.wid != wid).map(|f| f.wid.clone());   // upuszczony na siebie – zostaje na swoim miejscu
        let other = if side == "left" { "right" } else { "left" }; let without = |s: &str| self.store.side_order(s).into_iter().filter(|w| w != wid).collect::<Vec<_>>();
        let mut a = without(side); let at = before.and_then(|b| a.iter().position(|w| *w == b)).unwrap_or(a.len()); a.insert(at, wid.to_owned());
        self.apply(side, &a, &without(other));
    }
    /// Przenosi widget na koniec drugiego panelu.
    pub fn flip(&self, wid: &str) {
        let (side, other) = self.side_of(wid); let a: Vec<_> = self.store.side_order(&side).into_iter().filter(|w| w != wid).collect();
        let mut b = self.store.side_order(other); b.push(wid.to_owned()); self.apply(&side, &a, &b);
    }
    pub fn refresh_all(&self) { for f in self.frames() { if f.running.get() && let Some(i) = f.widget() { i.refresh_now(); } } }
    pub fn repaint_all(&self) { for f in self.frames() { f.w.update(); } }
    pub fn shutdown_all(&self) { for f in self.frames() { f.shutdown(); } }
}
