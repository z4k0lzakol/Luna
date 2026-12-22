//! Panel boczny: asystent AI albo komunikatory i dowolne strony.
use crate::{ext::*, *};
use luna_base::{host_of, strip, txt, Store};
use luna_core::{qt::*, *};
use luna_page::WebView;
use luna_secure::base_domain;
use luna_ui::*;
use std::{cell::{Cell, OnceCell, RefCell}, rc::Rc};
use {Qt::{AlignmentFlag as Al, TextElideMode::ElideRight, WidgetAttribute as Wa}, QFontE::Weight, QSizePolicyE::Policy, QToolButtonE::ToolButtonPopupMode::InstantPopup};

unsafe extern "C" { fn t_row_new(_: P, _: Cr, _: Dr) -> P; }
class! {
    /// Przełącznik „Asystent AI | Komunikatory” na górze obu paneli (jak w filmie): jasna gałka przesuwa się płynnie.
    pub struct PanelSwitch(QWidget) { br: Br, /** 0 – asystent, 1 – komunikatory. */ pub idx: i64, pos: Cell<f64>, tw: RefCell<Option<Tween>> }
}
impl PanelSwitch {
    fn new(br: Br, idx: i64) -> PanelSwitch {
        let w = sub_widget("PanelSwitch", Nil); w.setFixedHeight(40); hand(&w); let me = PanelSwitch::make(w, br, idx, Cell::new(idx as f64), RefCell::new(None));
        w.set_mousePressEvent(bind!(me, |e| { let i = if e.position().x() < me.w.width() as f64 / 2.0 { 0 } else { 1 }; if i != me.idx && let Some(b) = me.br.get() { b.switch_side_panel(if i == 0 { "assistant" } else { "webapps" }, me.idx); } }));
        w.set_paintEvent(bind!(me, |_e| me.paint())); me
    }
    /// Gałka startuje z poprzedniego panelu i dojeżdża na ten (po przełączeniu paneli).
    pub fn slide_in(&self, from: i64) {
        let (a, b) = (from as f64, self.idx as f64); let old = self.tw.take(); if let Some(t) = old { t.stop(false); t.w.deleteLater(); }
        if a == b { self.pos.set(b); self.w.update(); return; }
        let me = self.clone(); let t = Tween::new(&self.w, bind!(me, |k| { me.pos.set(a + (b - a) * k); me.w.update(); }), 260, None); *self.tw.borrow_mut() = Some(t.clone()); t.start();
    }
    fn paint(&self) {
        let p = Pt::aa(&self.w); let r = QRectF::new_Rect(&self.w.rect()).adjusted(0.5, 0.5, -0.5, -0.5);
        p.setPen_Pen(&pen(&col("#262626"), 1.0)); p.brush("#0a0a0a"); p.drawRoundedRect(&r, 12.0, 12.0); let half = (r.width() - 8.0) / 2.0; let pos = self.pos.get();
        p.no_pen(); p.brush("#ececec"); p.drawRoundedRect(&rf(r.left() + 4.0 + pos * half, r.top() + 4.0, half, r.height() - 8.0), 9.0, 9.0);
        p.setFont(&px_font(&self.w, 13, Weight::DemiBold));
        for (i, text) in ["Asystent AI", "Komunikatory"].iter().enumerate() {
            let k = (1.0 - (pos - i as f64).abs()).max(0.0); let c = (141.0 + (17.0 - 141.0) * k) as i64;   // tekst na gałce ciemnieje razem z jej ruchem
            p.setPen(&QColor::new_i_i_i(c, c, c)); p.drawText_RectF_i_s(&rf(r.left() + 4.0 + i as f64 * half, r.top(), half, r.height()), Al::AlignCenter, text);
        }
    }
}
fn px_font(w: &QWidget, px: i64, weight: i64) -> QFont { let f = w.font(); f.setPixelSize(px); f.setWeight(weight); f }

class! {
    /// Wiersz na liście komunikatorów: awatar, nazwa, stan i liczba nieprzeczytanych (jak w filmie).
    pub struct ChatRow(QAbstractButton) { pub name: String, pub url: String, pub sub: RefCell<String>, pub count: Cell<i64>, /** Wiersz „dodaj”. */ pub add: Cell<bool>, hover: Cell<bool> }
}
impl ChatRow {
    pub fn new(name: &str, url: &str) -> ChatRow {
        let slot: Rc<RefCell<W<ChatRow>>> = Rc::new(RefCell::new(W::none())); let s = slot.clone();
        let (d, f, r) = pack_cr(move |a| { let me = s.borrow().up(); if let Some(me) = me { if a[0] == 0 { me.paint(); } else { me.hover.set(a[0] == 1); me.w.update(); } } 0 });
        let w = QAbstractButton(unsafe { t_row_new(d, f, r) }); subclass(&w, "ChatRow"); let me = ChatRow::make(w, name.into(), url.into(), RefCell::default(), Cell::new(0), Cell::new(false), Cell::new(false)); *slot.borrow_mut() = me.weak(); w.setFixedHeight(60); hand(&w); me
    }
    fn paint(&self) {
        let w: &QWidget = &self.w; let p = Pt::aa(w); p.setRenderHint(QPainterE::RenderHint::SmoothPixmapTransform); let r = QRectF::new_Rect(&w.rect()); let h = r.height(); let add = self.add.get();
        if self.hover.get() { p.no_pen(); p.brush("#1a1a1a"); p.drawRoundedRect(&r, 12.0, 12.0); }
        let av = rf(8.0, (h - 40.0) / 2.0, 40.0, 40.0); p.no_pen();
        if add {   // wiersz „dodaj”: przerywany krążek z plusem
            let n = pen(&col("#3a3a3a"), 1.4); n.setStyle(Qt::PenStyle::DashLine); p.setPen_Pen(&n); no_brush(&p); p.drawEllipse(&av.adjusted(1.0, 1.0, -1.0, -1.0)); p.setPen_Pen(&cap_pen(&col("#9a9a9a"), 2.0, Qt::PenStyle::SolidLine));
            let c = av.center(); let (x, y) = (c.x(), c.y()); p.drawLine_PointF_PointF(&pf(x, y - 7.0), &pf(x, y + 7.0)); p.drawLine_PointF_PointF(&pf(x - 7.0, y), &pf(x + 7.0, y));
        } else {   // kolorowy krążek z logo usługi (albo literą, gdy Luna nie ma logo)
            p.brush(chat_color(&self.name).unwrap_or("#3a3a3a")); p.drawEllipse(&av);
            if !draw_brand(&p, &self.name, &av.adjusted(10.0, 10.0, -10.0, -10.0), Some("#ffffff")) {
                p.setFont(&px_font(w, 16, Weight::ExtraBold)); p.pen("#ffffff"); p.drawText_RectF_i_s(&av, Al::AlignCenter, &self.name.chars().next().unwrap_or('?').to_uppercase().to_string());
            }
        }
        let mut right = r.width() - 12.0; let n = self.count.get();
        if n != 0 {
            let txt = if n < 100 { n.to_string() } else { "99+".into() }; let f = px_font(w, 11, Weight::ExtraBold); p.setFont(&f);
            let bw = (QFontMetrics::new(&f).horizontalAdvance(&txt) + 12).max(22) as f64; let b = rf(right - bw, (h - 20.0) / 2.0, bw, 20.0);
            p.no_pen(); p.brush("#ececec"); p.drawRoundedRect(&b, 10.0, 10.0); p.pen("#111111"); p.drawText_RectF_i_s(&b, Al::AlignCenter, &txt); right = b.left() - 8.0;
        }
        let left = Al::AlignLeft | Al::AlignVCenter; let tx = av.right() + 12.0; p.setFont(&px_font(w, 14, Weight::DemiBold)); p.pen(if add { "#9a9a9a" } else { "#ececec" });
        p.drawText_RectF_i_s(&rf(tx, 10.0, right - tx, 20.0), left, &self.name); let f = px_font(w, 12, Weight::Normal); p.setFont(&f); p.pen("#8a8a8a");
        p.drawText_RectF_i_s(&rf(tx, 30.0, right - tx, 18.0), left, &QFontMetrics::new(&f).elidedText(&self.sub.borrow(), ElideRight, (right - tx) as i64));
    }
}

struct App { name: String, view: WebView, ready: Rc<Cell<bool>> }
type Tool = (&'static str, &'static str, fn(&Assistant));
class! {
    /// Panel boczny ze stronami-usługami (własne logowanie, sesja zapamiętana). `Assistant::new` – asystent AI (ChatGPT, Claude,
    /// Gemini, DeepSeek); `Assistant::web_apps` (w Pythonie `WebAppsPanel`) – ten sam układ dla komunikatorów i dowolnych stron:
    /// działają w tle (powiadomienia o wiadomościach); „Zwolnij pamięć” zamyka wybraną aplikację.
    pub struct Assistant(QWidget) {
        br: Br, store: Store, /** Komunikatory i strony zamiast asystenta AI. */ pub apps: bool, pub switch: PanelSwitch, /** Rząd ikon usług. */ pub picks_box: QWidget, pick_row: QHBoxLayout, group: QButtonGroup, pub ctx: QFrame, pub hint: QLabel, pub stack: QStackedWidget,
        views: RefCell<Vec<App>>, picks: RefCell<Vec<(String, QToolButton)>>, all_btn: Cell<QToolButton>, more: Cell<QToolButton>, ov: OnceCell<(QScrollArea, QVBoxLayout)>, rows: RefCell<Vec<ChatRow>>,
    }
}
fn chip() -> QToolButton { let b = QToolButton::new(); b.setObjectName(b"aichip"); hand(&b); b }
fn tip_here(w: &QWidget, t: &str) { QToolTip::showText_Point_s_Widget(&QCursor::pos(), t, w); }
/// Liczba z początku tytułu: „(3) Czat” → 3.
fn unread_in(title: &str) -> i64 {
    let Some((n, _)) = luna_base::strip(title).strip_prefix('(').and_then(|t| t.split_once(')')) else { return 0 }; if n.is_empty() || !n.bytes().all(|c| c.is_ascii_digit()) { return 0; } n.parse().unwrap_or(i64::MAX)
}
impl Assistant {
    pub fn new(store: &Store, browser: Rc<dyn TabBrowser>) -> Assistant { Self::build(store, browser, false) }
    /// `WebAppsPanel(store, browser)`
    pub fn web_apps(store: &Store, browser: Rc<dyn TabBrowser>) -> Assistant { Self::build(store, browser, true) }
    fn build(store: &Store, browser: Rc<dyn TabBrowser>, apps: bool) -> Assistant {
        let w = sub_widget(if apps { "WebAppsPanel" } else { "Assistant" }, Nil); let br = Br::new(browser, &w); w.setObjectName(b"assistant"); w.setFixedWidth(440); w.setAttribute(Wa::WA_StyledBackground);
        let lay = QVBoxLayout::new_Widget(w); lay.setContentsMargins(0, 0, 0, 0); lay.setSpacing(0);
        let head = QWidget::new(); head.setObjectName(b"aihead"); let h = QVBoxLayout::new_Widget(head); h.setContentsMargins(16, 16, 16, 12); h.setSpacing(12);
        let switch = PanelSwitch::new(br.clone(), apps as i64); h.addWidget(switch.w);
        let picks_box = QWidget::new(); picks_box.setObjectName(b"clear"); let pick_row = QHBoxLayout::new_Widget(picks_box); pick_row.setContentsMargins(0, 0, 0, 0); pick_row.setSpacing(6);
        let group = QButtonGroup::new_Object(w); group.setExclusive(true);
        let ctx = QFrame::new(); ctx.setObjectName(b"aictx"); let hint = QLabel::new(); let stack = QStackedWidget::new();
        let me = Assistant::make(w, br, store.clone(), apps, switch, picks_box, pick_row, group, ctx, hint, stack, RefCell::default(), RefCell::default(), Cell::new(QToolButton::null()), Cell::new(QToolButton::null()), OnceCell::new(), RefCell::default());
        me.build_picks(); h.addWidget(picks_box);
        let tools = QHBoxLayout::new(); tools.setSpacing(2); ctx.setToolTip(me.hint_text()); let cl = QHBoxLayout::new_Widget(ctx); cl.setContentsMargins(10, 6, 10, 6); cl.setSpacing(8);
        let ci = QLabel::new(); ci.setPixmap(&glyph_c(if apps { "chat" } else { "book" }, "#9a9a9a").pixmap_i_i(16, 16)); ci.setFixedSize_i_i(16, 16);
        hint.setText(me.hint_text()); hint.setSizePolicy_Policy_Policy(Policy::Ignored, Policy::Preferred); cl.addWidget(ci); cl.addWidget_Widget_i(hint, 1);
        tools.addWidget_Widget_i(ctx, 1); h.addLayout(tools);   // jak w filmie: pod usługami tylko linia kontekstu; narzędzia są w menu „…” obok usług
        lay.addWidget(head); lay.addWidget_Widget_i(stack, 1);
        let ri = QTimer::new_Object(w); ri.setSingleShot(true); ri.on_timeout(bind!(me, | | me.refresh_icons())); ri.setInterval(400); store.changed.connect(w, move |_| ri.start());   // połączenie znika razem z panelem
        w.set_showEvent(bind!(me, |e| { me.w.base_showEvent(e); me.update_ctx(); me.switch.w.setVisible(me.store.feature("assistant") && me.store.feature("webapps")); })); me
    }
    fn key(&self) -> &'static str { if self.apps { "webapp_current" } else { "ai_provider" } }
    fn default(&self) -> &'static str { if self.apps { "WhatsApp" } else { "ChatGPT" } }
    fn hint_text(&self) -> &'static str { if self.apps { "Komunikatory i strony z boku. Prawy przycisk na ikonie: usuń." } else { "Zaloguj się raz – Luna zapamięta sesję." } }
    /// (nazwa, adres) usług panelu, w kolejności.
    pub fn providers(&self) -> Vec<(String, String)> {
        if !self.apps { return txt::PROVIDERS().d().items().into_iter().map(|(n, u)| (n.to_string(), u.s())).collect(); }
        let s = &self.store.settings; let lst = s.get("webapps").list();
        if let Some(l) = &lst {
            let known = s.sublist("webapps_known");
            for name in txt::WEBAPPS_ADDED().l().iter() {
                if known.contains(&name) { continue; } known.push(name.clone());
                if !l.iter().any(|x| x.at(0) == name) && let Some(x) = txt::WEBAPPS_DEFAULT().l().iter().find(|x| x.at(0) == name) { l.push(x.deep()); }
                self.store.save_soon();
            }
        }
        let mut out: Vec<(String, String)> = vec![];
        for x in lst.unwrap_or_else(|| txt::WEBAPPS_DEFAULT().l()).iter() { if let (Some(n), Some(u)) = (x.at(0).str(), x.at(1).str()) { put(&mut out, n, u); } } out
    }
    /// Linia kontekstu (jak w filmie): asystent „zna” otwartą stronę – jej tytuł; bez strony – podpowiedź.
    pub fn update_ctx(&self) {
        let h = self.hint;
        if self.apps { let n: i64 = self.rows.borrow().iter().map(|r| r.count.get()).fold(0, i64::saturating_add); h.setText(&if n != 0 { format!("Nieprzeczytane: {n}") } else { "Wszystkie komunikatory w jednym miejscu".into() }); h.setToolTip(self.hint_text()); return; }
        let title = self.page().map(|v| v.w.title()).unwrap_or_default(); let width = if h.width() != 0 { h.width() } else { 300 }; let fm = h.fontMetrics();
        if title.is_empty() { h.setText(&fm.elidedText(self.hint_text(), ElideRight, width.max(80))); h.setToolTip(self.hint_text()); return; }
        let room = (width - fm.horizontalAdvance("Zna tę stronę: „”") - 8).max(80); let short = QFontMetrics::new(&h.font()).elidedText(&title, ElideRight, room);
        h.setText(&format!("Zna tę stronę: <b style='color:#eeeeee'>„{}”</b>", escape(&short))); h.setToolTip(&format!("Zna tę stronę: „{title}”"));   // jak w filmie: tytuł strony wyróżniony
    }
    /// Strona otwarta w bieżącej karcie (None – ekran główny).
    fn page(&self) -> Option<WebView> { self.br.get()?.cur_tab().filter(|t| !t.on_home())?.web() }
    fn tool_defs(&self) -> &'static [Tool] {
        if self.apps { &[("reload", "Odśwież", |a| a.reload()), ("external", "Otwórz w zwykłej karcie", |a| a.open_tab()), ("trash", "Zwolnij pamięć tej aplikacji (zamknij ją do następnego kliknięcia)", |a| a.close_current())] }
        else { &[("key", "Zaloguj linkiem z e-maila (np. Claude) – wklej link, otworzy się tutaj", |a| a.login_link()), ("reload", "Odśwież", |a| a.reload()), ("external", "Otwórz w zwykłej karcie", |a| a.open_tab()), ("copy", "Skopiuj treść otwartej strony (do wklejenia w czacie)", |a| a.copy_page())] }
    }
    /// Usługa z panelu, do której należy adres (np. link logowania claude.ai → Claude).
    pub fn provider_for(&self, url: &str) -> Option<String> {
        let dom = |u: &str| base_domain(&QUrl::new_s(u).host()); let d = dom(url); if d.is_empty() { return None; } self.providers().into_iter().find(|x| dom(&x.1) == d).map(|x| x.0)
    }
    /// Otwiera adres w stronie panelu (ta sama sesja co panel) – np. link logowania z e-maila.
    pub fn open_in_panel(&self, url: &str) {
        let name = self.provider_for(url).unwrap_or_else(|| self.provider()); if name.is_empty() { return; } self.select(&name); if let Some(v) = self.view(&name) { v.w.setUrl(&QUrl::new_s(url)); }
    }
    /// Logowanie linkiem z e-maila (Claude i inne): link otwarty w zwykłej przeglądarce loguje tamtą przeglądarkę,
    /// więc wklejamy go tutaj – sesja zapisze się w Lunie.
    pub fn login_link(&self) {
        let clip = QGuiApplication::clipboard().text(); let clip = strip(&clip); let text = if clip.starts_with("https://") && !clip.contains(' ') && clip.chars().count() < 4000 { clip } else { "" };
        let url = luna_prompt(self.w.window(), "Logowanie linkiem z e-maila", "Poproś usługę o link logowania (np. Claude: „Kontynuuj z e-mailem”), skopiuj link z wiadomości (prawy przycisk na przycisku w mailu → Kopiuj adres linku) i wklej go tutaj.", text, "key");
        if let Some(u) = url.filter(|u| u.starts_with("https://") || u.starts_with("http://")) { self.open_in_panel(&u); }
    }
    /// Menu „…” przy usługach: akcje AI (podsumowanie, pytania o stronę, porównanie kart – treść trafia do czatu wybranej
    /// usługi) i narzędzia panelu (jak w filmie – bez rzędów przycisków na wierzchu).
    pub fn more_menu(&self, m: &QMenu) {
        m.clear(); let me = self.clone();
        if !self.apps {
            for (text, mode) in [("Podsumuj stronę", "summary"), ("Zapytaj o stronę", "ask"), ("Porównaj karty", "compare")] { let br = self.br.clone(); m.addAction_Icon_s(&glyph("assistant"), text).on_triggered(move |_| if let Some(b) = br.get() { b.ai_ask(mode); }); }
            m.addSeparator();
        }
        for (kind, tip, f) in self.tool_defs() { m.addAction_Icon_s(&glyph(kind), tip).on_triggered(bind!(me, |_c| f(&me))); }
    }
    pub fn build_picks(&self) {
        let (row, me) = (self.pick_row, self.clone());
        while row.count() > 0 { let it = row.takeAt(0); let w = it.widget(); it.delete(); if !w.is_null() { self.group.removeButton(QAbstractButton(w.0)); w.deleteLater(); } }
        self.picks.borrow_mut().clear();
        if self.apps {
            let b = chip(); b.setCheckable(true); b.setIcon(&glyph("grid")); b.setIconSize(&QSize::new_i_i(16, 16)); b.setFixedSize_i_i(36, 32); b.setToolTip("Wszystkie komunikatory");
            b.on_clicked(bind!(me, |_c| me.show_overview())); self.group.addButton(b); row.addWidget(b); self.all_btn.set(b);
        }
        for (name, url) in self.providers() {
            let b = chip(); b.setCheckable(true); b.setToolTip(&name);
            if self.apps { b.setIcon(&mini_icon(&name, &url)); b.setIconSize(&QSize::new_i_i(16, 16)); b.setFixedSize_i_i(36, 32); }   // jak w filmie: usługi AI jako same nazwy; komunikatory – ikony
            else {
                b.setText(&name); b.setToolButtonStyle(Qt::ToolButtonStyle::ToolButtonTextBesideIcon);
                if let Some(i) = brand_icon(&name, None, 32) { b.setIcon(&i); b.setIconSize(&QSize::new_i_i(15, 15)); }   // logo usługi AI przed nazwą (Claude, Gemini, DeepSeek)
            }
            let n = name.clone(); b.on_clicked(bind!(me, |_c| me.select(&n))); b.setContextMenuPolicy(Qt::ContextMenuPolicy::CustomContextMenu);
            let n = name.clone(); b.on_customContextMenuRequested(bind!(me, |_p| me.pick_menu(&n))); self.group.addButton(b); row.addWidget(b); self.picks.borrow_mut().push((name, b));
        }
        if self.apps {
            let a = QToolButton::new(); a.setObjectName(b"aipick"); a.setIcon(&glyph("plus")); a.setFixedSize_i_i(34, 30); a.setToolTip("Dodaj stronę do panelu"); hand(&a); a.on_clicked(bind!(me, |_c| me.add_app())); row.addWidget(a);
        }
        row.addStretch(); let more = chip(); more.setIcon(&glyph("dots")); more.setIconSize(&QSize::new_i_i(16, 16)); more.setFixedSize_i_i(36, 32); more.setToolTip("Więcej: akcje i narzędzia panelu"); more.setPopupMode(InstantPopup);
        let m = QMenu::new_Widget(more); m.on_aboutToShow(bind!(me, | | me.more_menu(&m))); more.setMenu(m); row.addWidget(more); self.more.set(more);
    }
    /// Przyciski usług (nazwa, przycisk) i przycisk „…” z menu.
    pub fn picks(&self) -> Vec<(String, QToolButton)> { self.picks.borrow().clone() }
    pub fn more_button(&self) -> QToolButton { self.more.get() }
    /// Zwalnia strony z pamięci (po wyłączeniu funkcji).
    pub fn release(&self) { let v = self.views.take(); for a in v { self.drop_view(a); } }
    fn drop_view(&self, a: App) { if a.view.exists() { self.stack.removeWidget(a.view.w); a.view.w.deleteLater(); } }
    /// Wybrana usługa; "" – brak usług.
    pub fn provider(&self) -> String {
        let p = self.providers(); let has = |n: &str| p.iter().any(|x| x.0 == n); let s = self.store.settings.get(self.key()).s_or(self.default());
        if has(&s) { s } else if has(self.default()) { self.default().into() } else { p.first().map(|x| x.0.clone()).unwrap_or_default() }
    }
    fn refresh_icons(&self) { if self.apps { let p = self.providers(); for (n, b) in self.picks() { if let Some(x) = p.iter().find(|x| x.0 == n) { b.setIcon(&mini_icon(&n, &x.1)); } } } }
    /// Wywoływane przy otwarciu panelu: ładuje aktualnie wybraną stronę.
    pub fn ensure(&self) { let p = self.provider(); if !p.is_empty() { self.select(&p); } }
    pub fn select(&self, name: &str) {
        if let Some((_, url)) = self.providers().into_iter().find(|x| x.0 == name) {
            self.store.settings.set(self.key(), name); self.store.save_settings();
            let v = self.view(name).unwrap_or_else(|| {
                let v = WebView::new(Nil, ""); let ready = Rc::new(Cell::new(false)); let (br, r) = (self.br.clone(), ready.clone());
                v.link_requested.connect(v.w, move |u| if let Some(b) = br.get() { b.open_url_new_tab(&u, ""); }); v.w.on_loadFinished(move |_| r.set(true)); v.w.setUrl(&QUrl::new_s(&url));
                self.views.borrow_mut().push(App { name: name.into(), view: v.clone(), ready }); self.stack.addWidget(v.w); v
            });
            self.stack.setCurrentWidget(v.w); if let Some(b) = self.picks.borrow().iter().find(|p| p.0 == name).map(|p| p.1) { b.setChecked(true); }
        }
        if self.apps { self.chrome(true); }
    }
    /// Otwarte strony panelu (`views`) i jedna z nich.
    pub fn views(&self) -> Vec<(String, WebView)> { self.views.borrow().iter().filter(|a| a.view.exists()).map(|a| (a.name.clone(), a.view.clone())).collect() }
    pub fn view(&self, name: &str) -> Option<WebView> { self.views().into_iter().find(|x| x.0 == name).map(|x| x.1) }
    /// `view._ready`: strona usługi już się wczytała (można wkleić tekst do czatu).
    pub fn ready(&self, name: &str) -> bool { self.views.borrow().iter().any(|a| a.name == name && a.ready.get()) }
    /// Otwarta strona (None, gdy nic nie wybrano albo widać listę wszystkich komunikatorów).
    pub fn current(&self) -> Option<WebView> { WebView::from_qt(self.stack.currentWidget().0) }
    pub fn reload(&self) { if let Some(v) = self.current() { v.w.reload(); } }
    pub fn open_tab(&self) { if let (Some(v), Some(b)) = (self.current(), self.br.get()) { b.open_url_new_tab(&v.url(), ""); } }
    pub fn copy_page(&self) {
        let Some(v) = self.page() else { tip_here(&self.w, "Najpierw otwórz jakąś stronę w karcie."); return }; let (title, url, me) = (v.w.title(), v.url(), self.clone());
        v.page.w.toPlainText(bind!(me, |t| { QGuiApplication::clipboard().setText(&format!("Strona: {title}\n{url}\n\n{}", t.chars().take(20000).collect::<String>())); tip_here(&me.w, "Skopiowano treść strony – wklej ją w czacie (Ctrl+V)."); }));
    }

    // --- komunikatory i dowolne strony (`WebAppsPanel`) ---
    fn overview(&self) -> &(QScrollArea, QVBoxLayout) {
        self.ov.get_or_init(|| {
            let o = QScrollArea::new(); o.setObjectName(b"chatlist"); o.setWidgetResizable(true); o.setFrameShape(QFrameE::Shape::NoFrame); o.viewport().setAutoFillBackground(false);
            let inner = QWidget::new(); inner.setObjectName(b"clear"); let l = QVBoxLayout::new_Widget(inner); l.setContentsMargins(10, 10, 10, 10); l.setSpacing(2); o.setWidget(inner); self.stack.addWidget(o); (o, l)
        })
    }
    pub fn fill_overview(&self) {
        let (l, me) = (self.overview().1, self.clone()); while l.count() > 0 { let it = l.takeAt(0); let w = it.widget(); it.delete(); if !w.is_null() { w.deleteLater(); } }
        let mut rows = vec![];
        for (name, url) in self.providers() {
            let r = ChatRow::new(&name, &url); let v = self.view(&name); r.count.set(v.as_ref().map_or(0, |v| unread_in(&v.w.title())));
            *r.sub.borrow_mut() = match (&v, r.count.get()) { (None, _) => "Kliknij, aby otworzyć", (_, 0) => "Otwarte w tle", _ => "Nowe wiadomości" }.into();
            r.w.on_clicked(bind!(me, |_c| me.select(&name))); l.addWidget(r.w); rows.push(r);
        }
        let add = ChatRow::new("Dodaj komunikator lub stronę", ""); add.add.set(true); *add.sub.borrow_mut() = "Dowolna strona w panelu z boku".into(); add.w.on_clicked(bind!(me, |_c| me.add_app())); l.addWidget(add.w); l.addStretch_i(1);
        let old = self.rows.replace(rows); drop(old); self.update_ctx();
    }
    /// Lista wszystkich komunikatorów (tylko panel aplikacji).
    pub fn show_overview(&self) {
        if !self.apps { return; } self.fill_overview(); self.stack.setCurrentWidget(self.overview().0); self.chrome(false); self.all_btn.get().setChecked(true);
        soft_reveal(&self.rows().iter().map(|r| *r.w).collect::<Vec<_>>(), 60, 70, 280, 0.7);   // rozmowy pojawiają się po kolei, jak w filmie
    }
    /// Czy widać listę wszystkich komunikatorów.
    pub fn on_overview(&self) -> bool { self.ov.get().is_some_and(|o| self.stack.currentWidget().0 == o.0.0) }
    pub fn rows(&self) -> Vec<ChatRow> { self.rows.borrow().clone() }
    /// Lista komunikatorów (jak w filmie): bez rzędu ikon i linii kontekstu; po otwarciu aplikacji – ikony do przełączania.
    fn chrome(&self, on: bool) { self.picks_box.setVisible(on); self.ctx.setVisible(on); }
    fn save(&self, p: Vec<(String, String)>) { self.store.settings.set("webapps", p.into_iter().map(|(n, u)| V::from(vec![n, u])).collect::<List>()); self.store.save_soon(); }
    pub fn add_app(&self) {
        const T: &str = "Dodaj do panelu aplikacji"; let cur = self.page().map_or("https://".into(), |v| v.url());
        let Some(url) = get_text(&self.w, T, "Adres strony:", &cur) else { return }; let u = strip(&url); if u.is_empty() { return; } let url = if u.contains("://") { u.to_owned() } else { format!("https://{u}") };
        let host = host_of(&url); let mut c = host.split('.').next().unwrap_or("").chars(); let word = c.next().map(|x| x.to_uppercase().chain(c.as_str().to_lowercase().chars()).collect::<String>()).unwrap_or_default();
        let Some(name) = get_text(&self.w, T, "Nazwa:", &word) else { return }; let name: String = strip(&name).chars().take(30).collect(); if name.is_empty() { return; }
        let mut p = self.providers(); put(&mut p, &name, &url); self.save(p); self.build_picks(); self.select(&name);
    }
    fn pick_menu(&self, name: &str) {
        if !self.apps { return; } let (m, me) = (QMenu::new_Widget(self.w), self.clone());
        let n = name.to_owned(); m.addAction("Zwolnij pamięć").on_triggered(bind!(me, |_c| me.close_app(&n))); let n = name.to_owned(); m.addAction("Usuń z panelu").on_triggered(bind!(me, |_c| me.remove_app(&n)));
        m.exec_Point(&QCursor::pos()); if is_menu(&m) { m.deleteLater(); }
    }
    pub fn close_app(&self, name: &str) { let i = self.views.borrow().iter().position(|a| a.name == name); if let Some(i) = i { let a = self.views.borrow_mut().remove(i); self.drop_view(a); } }
    pub fn close_current(&self) {
        let k = self.stack.currentWidget().0; if let Some((n, _)) = self.views().into_iter().find(|x| x.1.w.0 == k) { self.close_app(&n); tip_here(&self.w, &format!("Zamknięto {n} – otworzy się ponownie po kliknięciu.")); }
    }
    pub fn remove_app(&self, name: &str) { self.close_app(name); let mut p = self.providers(); p.retain(|x| x.0 != name); let any = !p.is_empty(); self.save(p); self.build_picks(); if any { self.ensure(); } }
}
fn is_menu(m: &QMenu) -> bool { alive(m.0) }
/// `słownik[nazwa] = adres`
fn put(v: &mut Vec<(String, String)>, n: &str, u: &str) { match v.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 = u.into(), None => v.push((n.into(), u.into())) } }
#[cfg(test)] mod t { use super::unread_in; #[test] fn licznik() { assert_eq!(["(3) Czat", " (12)x", "()", "(a) b", "Czat (4)", "(100"].map(unread_in), [3, 12, 0, 0, 0, 0]); } }
