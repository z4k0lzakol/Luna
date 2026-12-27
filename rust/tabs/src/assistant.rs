//! Panel boczny: asystent AI albo komunikatory i dowolne strony.
use crate::{ext::*, *};
use luna_base::{has_app, host_of, icon_path, json_loads, odm, open_outside, strip, txt, Store};
use luna_core::{qt::*, *};
use luna_page::{map_hide, safe_js_cb, WebView};
use luna_secure::{ai::{LUNA_AI, ai_active, on_ai_changed}, base_domain};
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
        let w = sub_widget("PanelSwitch", Nil); w.setFixedHeight(36); hand(&w); let me = PanelSwitch::make(w, br, idx, Cell::new(idx as f64), RefCell::new(None));
        w.set_mousePressEvent(bind!(me, |e| { let i = if e.position().x() < me.w.width() as f64 / 2.0 { 0 } else { 1 }; if i != me.idx && let Some(b) = me.br.get() { b.switch_side_panel(if i == 0 { "assistant" } else { "webapps" }, me.idx); } }));
        w.set_paintEvent(bind!(me, |_e| me.paint())); me
    }
    /// Gałka startuje z poprzedniego panelu i dojeżdża na ten (po przełączeniu paneli).
    pub fn slide_in(&self, from: i64) {
        let (a, b) = (from as f64, self.idx as f64); let old = self.tw.take(); if let Some(t) = old { t.stop(false); }
        if a == b { self.pos.set(b); self.w.update(); return; }
        let me = self.clone(); let t = Tween::new(&self.w, bind!(me, |k| { me.pos.set(a + (b - a) * k); me.w.update(); }), 260, None); *self.tw.borrow_mut() = Some(t.clone()); t.start();
    }
    fn paint(&self) {
        let p = Pt::aa(&self.w); let r = QRectF::new_Rect(&self.w.rect()).adjusted(0.5, 0.5, -0.5, -0.5);
        p.setPen_Pen(&pen(&col("#262626"), 1.0)); p.brush("#0a0a0a"); p.drawRoundedRect(&r, 11.0, 11.0); let half = (r.width() - 6.0) / 2.0; let pos = self.pos.get();
        p.no_pen(); p.brush("#ececec"); p.drawRoundedRect(&rf(r.left() + 3.0 + pos * half, r.top() + 3.0, half, r.height() - 6.0), 8.5, 8.5);
        let mut f = px_font(&self.w, 13, Weight::DemiBold); if QFontMetrics::new(&f).horizontalAdvance("Komunikatory") as f64 > half - 12.0 { f = px_font(&self.w, 12, Weight::DemiBold); } p.setFont(&f); let new = self.br.get().is_some_and(|b| b.apps_unread() > 0);
        for (i, text) in ["Asystent AI", "Komunikatory"].iter().enumerate() {
            let k = (1.0 - (pos - i as f64).abs()).max(0.0); let c = (141.0 + (17.0 - 141.0) * k) as i64;   // tekst na gałce ciemnieje razem z jej ruchem
            let c = QColor::new_i_i_i(c, c, c); p.setPen(&c); let b = rf(r.left() + 3.0 + i as f64 * half, r.top(), half, r.height()); p.drawText_RectF_i_s(&b, Al::AlignCenter, text);
            if i == 1 && new && k < 0.5 { let x = (b.center().x() + QFontMetrics::new(&f).horizontalAdvance(text) as f64 / 2.0 + 3.0).min(b.right() - 7.0); p.no_pen(); p.brush("#ececec"); p.drawEllipse(&rf(x, r.top() + 9.0, 6.0, 6.0)); }   // są nieprzeczytane wiadomości
        }
    }
}
fn px_font(w: &QWidget, px: i64, weight: i64) -> QFont { let f = w.font(); f.setPixelSize(px); f.setWeight(weight); f }

class! {
    /// Wiersz na liście komunikatorów: awatar, nazwa, stan i liczba nieprzeczytanych (jak w filmie).
    pub struct ChatRow(QAbstractButton) { pub name: String, pub url: String, pub sub: RefCell<String>, pub count: Cell<i64>, /** Wiersz „dodaj”. */ pub add: Cell<bool>, /** Otwarty w tle. */ pub open: Cell<bool>, /** Menu wiersza: „⋯” po najechaniu i prawy przycisk. */ menu: RefCell<Option<Rc<dyn Fn()>>>, hover: Cell<bool> }
}
impl ChatRow {
    pub fn new(name: &str, url: &str) -> ChatRow {
        let slot: Rc<RefCell<W<ChatRow>>> = Rc::new(RefCell::new(W::none())); let s = slot.clone();
        let (d, f, r) = pack_cr(move |a| { let me = s.borrow().up(); if let Some(me) = me { if a[0] == 0 { me.paint(); } else { me.hover.set(a[0] == 1); me.w.update(); } } 0 });
        let w = QAbstractButton(unsafe { t_row_new(d, f, r) }); subclass(&w, "ChatRow"); let me = ChatRow::make(w, name.into(), url.into(), RefCell::default(), Cell::new(0), Cell::new(false), Cell::new(false), RefCell::default(), Cell::new(false)); *slot.borrow_mut() = me.weak(); w.setFixedHeight(64); hand(&w); me
    }
    fn paint(&self) {
        let w: &QWidget = &self.w; let p = Pt::aa(w); p.setRenderHint(QPainterE::RenderHint::SmoothPixmapTransform); let r = QRectF::new_Rect(&w.rect()); let h = r.height(); let add = self.add.get();
        let (hover, focus) = (self.hover.get(), w.hasFocus()); let n = pen(&col(if focus { "#8c8c8c" } else if hover { "#3a3a3a" } else { "#242424" }), 1.0); if add { n.setStyle(Qt::PenStyle::DashLine); }
        p.setPen_Pen(&n); if add && !hover { no_brush(&p) } else { p.brush(if hover { "#1d1d1d" } else { "#161616" }) } p.drawRoundedRect(&r.adjusted(0.5, 0.5, -0.5, -0.5), 14.0, 14.0);
        let av = rf(12.0, (h - 40.0) / 2.0, 40.0, 40.0); p.no_pen();
        if add {   // wiersz „dodaj”: krążek z plusem
            p.brush("#1c1c1c"); p.drawEllipse(&av); p.setPen_Pen(&cap_pen(&col("#9a9a9a"), 2.0, Qt::PenStyle::SolidLine));
            let c = av.center(); let (x, y) = (c.x(), c.y()); p.drawLine_PointF_PointF(&pf(x, y - 7.0), &pf(x, y + 7.0)); p.drawLine_PointF_PointF(&pf(x - 7.0, y), &pf(x + 7.0, y));
        } else {   // kolorowy krążek z logo usługi (albo literą, gdy Luna nie ma logo)
            p.brush(chat_color(&self.name).unwrap_or("#3a3a3a")); p.drawEllipse(&av);
            if draw_brand(&p, &self.name, &av.adjusted(10.0, 10.0, -10.0, -10.0), Some("#ffffff")) {}
            else if icon_path(&self.url).exists() { mini_icon(&self.name, &self.url).paint(&p, &av.toRect()); }
            else {
                p.setFont(&px_font(w, 16, Weight::ExtraBold)); p.pen("#ffffff"); p.drawText_RectF_i_s(&av, Al::AlignCenter, &self.name.chars().next().unwrap_or('?').to_uppercase().to_string());
            }
        }
        if self.open.get() { p.no_pen(); p.brush(if hover { "#1d1d1d" } else { "#161616" }); p.drawEllipse(&rf(av.right() - 12.0, av.bottom() - 12.0, 14.0, 14.0)); p.brush("#ececec"); p.drawEllipse(&rf(av.right() - 9.0, av.bottom() - 9.0, 8.0, 8.0)); }   // kropka: działa w tle
        let mut right = r.width() - 14.0; let n = self.count.get();
        if hover && self.menu.borrow().is_some() { glyph_c("dots", if self.on_dots() { "#ffffff" } else { "#9a9a9a" }).paint(&p, &QRect::new_i_i_i_i(right as i64 - 18, (h as i64 - 18) / 2, 18, 18)); right -= 28.0; }
        if n != 0 {
            let txt = if n < 100 { n.to_string() } else { "99+".into() }; let f = px_font(w, 11, Weight::ExtraBold); p.setFont(&f);
            let bw = (QFontMetrics::new(&f).horizontalAdvance(&txt) + 12).max(22) as f64; let b = rf(right - bw, (h - 20.0) / 2.0, bw, 20.0);
            p.no_pen(); p.brush("#ececec"); p.drawRoundedRect(&b, 10.0, 10.0); p.pen("#111111"); p.drawText_RectF_i_s(&b, Al::AlignCenter, &txt); right = b.left() - 8.0;
        }
        let left = Al::AlignLeft | Al::AlignVCenter; let tx = av.right() + 12.0; let f = px_font(w, 14, Weight::DemiBold); p.setFont(&f); p.pen(if add { "#9a9a9a" } else { "#ececec" });
        p.drawText_RectF_i_s(&rf(tx, 12.0, right - tx, 20.0), left, &QFontMetrics::new(&f).elidedText(&self.name, ElideRight, (right - tx) as i64)); let f = px_font(w, 12, Weight::Normal); p.setFont(&f); p.pen("#8a8a8a");
        p.drawText_RectF_i_s(&rf(tx, 32.0, right - tx, 18.0), left, &QFontMetrics::new(&f).elidedText(&self.sub.borrow(), ElideRight, (right - tx) as i64));
    }
    #[doc(hidden)] pub fn test_hover(&self) { self.hover.set(true); self.w.update(); }
    /// Kursor stoi nad „⋯” w wierszu.
    fn on_dots(&self) -> bool { let w = &self.w; w.underMouse() && w.mapFromGlobal(&QCursor::pos()).x() > w.width() - 44 }
    /// `open` – kliknięcie wiersza, `menu` – „⋯” i prawy przycisk.
    fn wire(&self, open: impl Fn() + 'static, menu: Option<Rc<dyn Fn()>>) {
        if let Some(m) = &menu { let m = m.clone(); self.w.setContextMenuPolicy(Qt::ContextMenuPolicy::CustomContextMenu); self.w.on_customContextMenuRequested(move |_p| m()); } *self.menu.borrow_mut() = menu;
        let me = self.clone(); self.w.on_clicked(bind!(me, |_c| { let m = if me.on_dots() { me.menu.borrow().clone() } else { None }; match m { Some(m) => m(), None => open() } }));
    }
}

/// Otwarta usługa. `bad`: 0 – działa, kod HTTP odmowy albo −1 (strona chce nowszej przeglądarki); `force` – pokaż stronę mimo to;
/// `want` – najmniejsza szerokość, w jakiej mieści się strona (0 – nie wiadomo), `key` – część witryny, dla której ją zmierzono.
struct App { name: String, view: WebView, ready: Cell<bool>, bad: Cell<i64>, force: Cell<bool>, want: Cell<f64>, tries: Cell<i64>, key: RefCell<String> }
/// Usługa nie wpuszcza Luny: logo, wyjaśnienie i wyjście z sytuacji zamiast angielskiego błędu.
struct Refuse { w: QWidget, icon: QLabel, title: QLabel, text: QLabel, app: QPushButton, web: QPushButton }
const MESSENGER: &str = "https://www.facebook.com/messages/";
/// Programy usług na komputerze: (nazwa w panelu, schemat adresu, adres otwierający program).
const PROGRAMS: &[(&str, &str, &str)] = &[("Discord", "discord", "discord://-/channels/@me"), ("Slack", "slack", "slack://open"), ("WhatsApp", "whatsapp", "whatsapp://"), ("Telegram", "tg", "tg://"), ("Teams", "msteams", "msteams://"), ("Signal", "sgnl", "sgnl://")];
/// Kod odpowiedzi serwera, strona sprawdzająca przeglądarkę (Cloudflare – trzeba poczekać), prośba o nowszą przeglądarkę, pole do wpisania i szerokość: potrzebna / dostępna.
const CHECK_JS: &str = r#"(function(){var n=performance.getEntriesByType('navigation')[0]||{},t=document.body?document.body.innerText.slice(0,4001):'',d=document.scrollingElement||document.documentElement;
var W=d?d.clientWidth:0,N=d?d.scrollWidth:0,q=[document.body],i=0,e,w;   // część stron przewija się w bok dopiero w środku (WhatsApp)
while(q.length&&i++<400){e=q.shift();if(!e)continue;w=e.clientWidth;if(w&&w<W*.75)continue;if(w&&e.clientHeight>=innerHeight*.5&&e.scrollWidth>w+3&&/auto|scroll/.test(getComputedStyle(e).overflowX))N=Math.max(N,e.scrollWidth+W-w);q.push.apply(q,Array.prototype.slice.call(e.children,0,40))}
return JSON.stringify({code:n.responseStatus||0,wait:Array.prototype.some.call(document.scripts,function(s){return s.text.indexOf('_cf_chl_opt')>=0}),old:t.length<4000&&/no longer support\w* this (version of your )?browser|browser is(n.t| not| no longer) supported|unsupported browser|(update|upgrade) your browser|nieobsługiwan\w* przeglądark|przeglądark\w+ nie jest obsługiwana|zaktualizuj (swoją )?przeglądarkę/i.test(t),form:!!document.querySelector('input:not([type=hidden]),textarea,[contenteditable=true]'),need:N,have:W})})()"#;
type Tool = (&'static str, &'static str, fn(&Assistant));
class! {
    /// Panel boczny ze stronami-usługami (własne logowanie, sesja zapamiętana). `Assistant::new` – asystent AI (ChatGPT, Claude,
    /// Gemini, DeepSeek); `Assistant::web_apps` (w Pythonie `WebAppsPanel`) – ten sam układ dla komunikatorów i dowolnych stron:
    /// działają w tle (powiadomienia o wiadomościach); „Zwolnij pamięć” zamyka wybraną aplikację.
    pub struct Assistant(QWidget) {
        br: Br, store: Store, /** Komunikatory i strony zamiast asystenta AI. */ pub apps: bool, pub switch: PanelSwitch, title: QLabel, /** Kafelki usług. */ pub picks_box: QWidget, pick_row: QHBoxLayout, group: QButtonGroup, pub ctx: QFrame, ctx_icon: QLabel, pub hint: QLabel, wide: Cell<QToolButton>, body: QVBoxLayout, pub stack: QStackedWidget, grip: QWidget, fit_t: QTimer,
        views: RefCell<Vec<Rc<App>>>, refuse: OnceCell<Refuse>, picks: RefCell<Vec<(String, QToolButton)>>, all_btn: Cell<QToolButton>, more: Cell<QToolButton>, ov: OnceCell<(QScrollArea, QVBoxLayout, QLabel)>, rows: RefCell<Vec<ChatRow>>,
        /** Ikony komunikatorów, które mogą zawinąć się do drugiego wiersza. */ flow: FlowBox, luna: OnceCell<LunaChat>, /** Widok, gdy wszyscy asystenci są ukryci. */ none: OnceCell<QWidget>,
    }
}
/// Kafelek usługi: samo logo, nazwa w podpowiedzi i pod spodem, gdy jest wybrana; kropka – działa w tle, liczba – nieprzeczytane.
fn tile(icon: &QIcon, tip: &str) -> QToolButton {
    let b = QToolButton::new(); b.setObjectName(b"aitile"); hand(&b); b.setCheckable(true); b.setIcon(icon); b.setToolTip(tip);
    b.setIconSize(&QSize::new_i_i(22, 22)); b.setFixedSize_i_i(36, 36);
    set_attr(&b, "_mark", Cell::new((false, 0i64)));
    b.set_paintEvent(move |e| {
        b.base_paintEvent(e); let (open, n) = get_attr::<Cell<(bool, i64)>>(&b, "_mark").map_or((false, 0), |m| m.get()); let (w, h) = (b.width() as f64, b.height() as f64); let p = Pt::aa(&**b); p.no_pen();
        if n > 0 { let t = if n < 100 { n.to_string() } else { "99+".into() }; let f = px_font(&b, 10, Weight::ExtraBold); p.setFont(&f); let k = (QFontMetrics::new(&f).horizontalAdvance(&t) + 8).max(16) as f64; let r = rf(w - k - 1.0, 1.0, k, 16.0); p.brush("#ececec"); p.drawRoundedRect(&r, 8.0, 8.0); p.pen("#111111"); p.drawText_RectF_i_s(&r, Al::AlignCenter, &t); }
        else if open && !b.isChecked() { p.brush("#8c8c8c"); p.drawEllipse(&rf(w / 2.0 - 2.0, h - 5.0, 4.0, 4.0)); }
    }); b
}
/// Mały przycisk w nagłówku (`aihbtn`) albo w pasku usługi (`aibtn`).
fn small(kind: &str, tip: &str, head: bool) -> QToolButton { let b = QToolButton::new(); b.setObjectName(if head { b"aihbtn" } else { b"aibtn" }); b.setIcon(&glyph(kind)); let (i, s) = if head { (16, 36) } else { (15, 28) }; b.setIconSize(&QSize::new_i_i(i, i)); b.setFixedSize_i_i(s, s); b.setToolTip(tip); hand(&b); b }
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
        let head = QWidget::new(); head.setObjectName(b"aihead"); let h = QVBoxLayout::new_Widget(head); h.setContentsMargins(14, 14, 14, 12); h.setSpacing(10);
        // góra taka sama w obu panelach: przełącznik (albo nazwa, gdy drugi panel jest wyłączony), menu „⋯” i zamknięcie
        let top = QHBoxLayout::new(); top.setSpacing(6); let switch = PanelSwitch::new(br.clone(), apps as i64); let title = lbl(if apps { "Komunikatory" } else { "Asystent AI" }, "h1"); title.setFixedHeight(36); title.hide(); top.addWidget_Widget_i(switch.w, 1); top.addWidget_Widget_i(title, 1);
        let more = small("dots", "Więcej: akcje i narzędzia panelu", true); more.setPopupMode(InstantPopup); top.addWidget(more); let shut = small("close", if apps { "Zamknij panel (Ctrl+Shift+K)" } else { "Zamknij panel (Ctrl+J)" }, true); top.addWidget(shut); h.addLayout(top);
        let picks_box = QWidget::new(); picks_box.setObjectName(b"clear"); let pick_row = QHBoxLayout::new_Widget(picks_box); pick_row.setContentsMargins(0, 0, 0, 0); pick_row.setSpacing(6);
        let group = QButtonGroup::new_Object(w); group.setExclusive(true);
        let ctx = QFrame::new(); ctx.setObjectName(b"aictx"); let (hint, ctx_icon) = (QLabel::new(), QLabel::new()); let stack = QStackedWidget::new(); let body = QVBoxLayout::new(); let grip = sub_widget("PanelGrip", w); let fit_t = QTimer::new_Object(w); fit_t.setSingleShot(true); fit_t.setInterval(250);
        let me = Assistant::make(w, br, store.clone(), apps, switch, title, picks_box, pick_row, group, ctx, ctx_icon, hint, Cell::new(QToolButton::null()), body, stack, grip, fit_t, RefCell::default(), OnceCell::new(), RefCell::default(), Cell::new(QToolButton::null()), Cell::new(more), OnceCell::new(), RefCell::default(), FlowBox::new(), OnceCell::new(), OnceCell::new());
        let m = QMenu::new_Widget(more); m.on_aboutToShow(bind!(me, | | me.more_menu(&m))); more.setMenu(m); shut.on_clicked(bind!(me, |_c| if let Some(b) = me.br.get() { b.close_side_panel(); }));
        pick_row.addWidget_Widget_i(me.flow.w, 1); me.build_picks(); h.addWidget(picks_box); if !apps { on_ai_changed(w, bind!(me, | | me.ai_list_changed())); }
        // komunikator: pasek z nazwą i przyciskami; asystent: sama linia z otwartą stroną, a wszystkie akcje są w menu „⋯”
        ctx.setToolTip(me.hint_text()); let cv = QVBoxLayout::new_Widget(ctx); if apps { cv.setContentsMargins(12, 6, 6, 6); } else { ctx.setObjectName(b"clear"); cv.setContentsMargins(4, 2, 4, 0); } let cl = QHBoxLayout::new(); cl.setSpacing(8); let ci = ctx_icon; ci.setPixmap(&glyph_c(if apps { "chat" } else { "book" }, "#9a9a9a").pixmap_i_i(16, 16)); ci.setFixedSize_i_i(16, 16);
        hint.setText(me.hint_text()); hint.setSizePolicy_Policy_Policy(Policy::Ignored, Policy::Preferred); cl.addWidget(ci); cl.addWidget_Widget_i(hint, 1); let bs = QHBoxLayout::new(); bs.setSpacing(2);
        if apps { let act = |kind: &str, tip: &str, f: fn(&Assistant)| { let b = small(kind, tip, false); b.on_clicked(bind!(me, |_c| f(&me))); bs.addWidget(b); b }; me.wide.set(act("sidebar", "Poszerz panel, żeby zmieściła się cała strona", |a| a.widen())); me.wide.get().hide(); act("reload", "Odśwież", |a| a.reload()); act("external", "Otwórz w zwykłej karcie", |a| a.open_tab()); act("moon", "Zwolnij pamięć (zamknij do następnego kliknięcia)", |a| a.close_current()); } cl.addLayout(bs); cv.addLayout(cl);
        h.addWidget(ctx);
        lay.addWidget(head); body.setContentsMargins(0, 0, 0, 0); body.addWidget_Widget_i(stack, 1); lay.addLayout_Layout_i(body, 1);
        me.wire_grip(); fit_t.on_timeout(bind!(me, | | { let a = me.app(&me.provider()); if let Some(a) = a { a.tries.set(0); me.check(&a.name); } })); w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); me.resized(); }));
        let ri = QTimer::new_Object(w); ri.setSingleShot(true); ri.on_timeout(bind!(me, | | me.refresh_icons())); ri.setInterval(400); store.changed.connect(w, move |_| ri.start());   // połączenie znika razem z panelem
        w.set_showEvent(bind!(me, |e| { me.w.base_showEvent(e); me.update_ctx(); let two = me.store.feature("assistant") && me.store.feature("webapps"); me.switch.w.setVisible(two); me.title.setVisible(!two); me.resized(); })); me
    }
    fn key(&self) -> &'static str { if self.apps { "webapp_current" } else { "ai_provider" } }
    fn default(&self) -> &'static str { if self.apps { "WhatsApp" } else { "ChatGPT" } }
    fn hint_text(&self) -> &'static str { if self.apps { "Komunikatory i strony z boku. Prawy przycisk na ikonie: więcej." } else { "Zaloguj się raz – Luna zapamięta sesję." } }
    /// (nazwa, adres) usług panelu, w kolejności.
    pub fn providers(&self) -> Vec<(String, String)> {
        if !self.apps { let p = txt::PROVIDERS().d(); return ai_active(&self.store.settings).into_iter().map(|n| { let u = p.get(&n).s(); (n, u) }).collect(); }
        let s = &self.store.settings; let lst = s.get("webapps").list();
        if let Some(l) = &lst { for x in l.iter() { if host_of(&x.at(1).s()) == "messenger.com" && let Some(x) = x.list() { x.set(1, MESSENGER); self.store.save_soon(); } } }   // Meta zamknęła messenger.com w kwietniu 2026 – rozmowy są na facebook.com/messages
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
    /// Pasek usługi: asystent „zna” otwartą stronę – jej tytuł; komunikator – nazwa i liczba nieprzeczytanych.
    pub fn update_ctx(&self) {
        let h = self.hint; if let Some(c) = self.luna.get() && self.on_luna() { c.refresh(); }
        if self.apps {
            let (name, all) = (self.provider(), self.unread()); let n = self.view(&name).map_or(0, |v| unread_in(&v.w.title())); if !name.is_empty() { self.ctx_icon.setPixmap(&mini_icon(&name, &self.url_of(&name)).pixmap_i_i(16, 16)); }
            h.setText(&format!("<b style='color:#eeeeee'>{}</b>{}", escape(&name), if n != 0 { format!("&nbsp; {n} {}", odm(n, "nieprzeczytana", "nieprzeczytane", "nieprzeczytanych")) } else { String::new() })); h.setToolTip(self.hint_text());
            if let Some(o) = self.ov.get() { o.2.setText(&if all != 0 { format!("Nieprzeczytane: {all}") } else { "Wszystkie komunikatory w jednym miejscu".into() }); } return;
        }
        let page = self.page(); let title = page.as_ref().map(|v| v.w.title()).unwrap_or_default(); let width = if h.width() != 0 { h.width() } else { 300 }; let fm = h.fontMetrics();
        self.ctx_icon.setPixmap(&page.as_ref().map_or_else(|| glyph_c("book", "#9a9a9a"), |v| site_icon(&v.url())).pixmap_i_i(16, 16));
        let name = self.provider(); if title.is_empty() { h.setText(&fm.elidedText(&format!("{name}. {}", self.hint_text()), ElideRight, width.max(80))); h.setToolTip(self.hint_text()); return; }
        let room = (width - fm.horizontalAdvance(&format!("{name} zna stronę „”")) - 14).max(80); let short = QFontMetrics::new(&h.font()).elidedText(&title, ElideRight, room);
        h.setText(&format!("<b style='color:#eeeeee'>{}</b> zna stronę „{}”", escape(&name), escape(&short))); h.setToolTip(&format!("{name} zna tę stronę: „{title}”"));
    }
    fn url_of(&self, name: &str) -> String { self.providers().into_iter().find(|x| x.0 == name).map(|x| x.1).unwrap_or_default() }
    /// Nieprzeczytane we wszystkich otwartych komunikatorach.
    pub fn unread(&self) -> i64 { if !self.apps { return 0; } self.views().iter().map(|v| unread_in(&v.1.w.title())).fold(0, i64::saturating_add) }
    /// Kropki i liczby na kafelkach i na liście – na bieżąco, gdy przyjdzie wiadomość.
    fn marks(&self) {
        if !self.apps { return; } for (n, b) in self.picks() { let a = self.app(&n); let now = (a.as_ref().is_some_and(|a| a.bad.get() == 0), a.map_or(0, |a| unread_in(&a.view.w.title()))); if let Some(m) = get_attr::<Cell<(bool, i64)>>(&b, "_mark") && m.replace(now) != now { b.update(); } }
        for r in self.rows.borrow().iter().filter(|r| alive(r.w.0)) { self.row_state(r); } self.update_ctx(); if let Some(b) = self.br.get() { b.apps_unread_changed(); }
    }
    /// Stan wiersza na liście.
    fn row_state(&self, r: &ChatRow) {
        let a = self.app(&r.name); r.open.set(a.as_ref().is_some_and(|a| a.bad.get() == 0)); r.count.set(a.as_ref().map_or(0, |a| unread_in(&a.view.w.title())));
        *r.sub.borrow_mut() = match (&a, r.count.get()) { (None, _) => "Kliknij, aby otworzyć", (Some(a), _) if a.bad.get() < 0 => "Chce nowszej przeglądarki", (Some(a), _) if a.bad.get() != 0 => "Nie wpuszcza teraz Luny", (_, 0) => "Otwarte w tle", _ => "Nowe wiadomości" }.into(); r.w.update();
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
        let name = self.provider_for(url).unwrap_or_else(|| self.provider()); let name = if name == LUNA_AI { self.providers().into_iter().map(|x| x.0).find(|n| n != LUNA_AI).unwrap_or_default() } else { name }; if name.is_empty() { return; } self.select(&name); if let Some(v) = self.view(&name) { v.w.setUrl(&QUrl::new_s(url)); }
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
        m.clear(); let me = self.clone(); let own = self.on_luna();
        if !self.apps {
            for (text, mode) in [("Podsumuj stronę", "summary"), ("Zapytaj o stronę", "ask"), ("Porównaj karty", "compare")] { let br = self.br.clone(); m.addAction_Icon_s(&glyph("assistant"), text).on_triggered(move |_| if let Some(b) = br.get() { b.ai_ask(mode); }); }
            m.addSeparator();
        }
        if own { if let Some(c) = self.luna.get() { c.menu(m); } } else if !self.apps || !self.on_overview() { for (kind, tip, f) in self.tool_defs() { m.addAction_Icon_s(&glyph(kind), tip).on_triggered(bind!(me, |_c| f(&me))); } }
        if self.apps { if !self.on_overview() { m.addSeparator(); m.addAction_Icon_s(&glyph("grid"), "Wszystkie komunikatory").on_triggered(bind!(me, |_c| me.show_overview())); } m.addAction_Icon_s(&glyph("plus"), "Dodaj komunikator lub stronę").on_triggered(bind!(me, |_c| me.add_app())); }
        if self.store.settings.get("side_panel_w").truthy() { m.addAction_Icon_s(&glyph("sidebar"), "Zwykła szerokość panelu").on_triggered(bind!(me, |_c| if let Some(b) = me.br.get() { b.side_width(0, true); })); }
        if !self.apps { m.addSeparator(); m.addAction_Icon_s(&glyph("gear"), "Ustawienia asystentów").on_triggered(bind!(me, |_c| if let Some(b) = me.br.get() { b.show_settings("ai"); })); }
    }
    pub fn build_picks(&self) {
        let me = self.clone(); let old = self.picks.take(); for (_, b) in &old { self.group.removeButton(*b); b.hide(); }
        let a = self.all_btn.get(); if alive(a.0) { self.group.removeButton(a); }
        let mut tiles: Vec<QWidget> = vec![];
        if self.apps { let b = tile(&glyph("grid"), "Wszystkie komunikatory"); b.setIconSize(&QSize::new_i_i(17, 17)); b.on_clicked(bind!(me, |_c| me.show_overview())); self.group.addButton(b); self.all_btn.set(b); tiles.push(**b); }
        for (name, url) in self.providers() {
            let b = if self.apps { tile(&mini_icon(&name, &url), &name) } else { tile(&ai_icon(&name, &url), if name == LUNA_AI { "LunaAI – wbudowany asystent na Twoim kluczu API" } else { &name }) };
            let n = name.clone(); b.on_clicked(bind!(me, |_c| me.select(&n))); b.setContextMenuPolicy(Qt::ContextMenuPolicy::CustomContextMenu);
            let n = name.clone(); b.on_customContextMenuRequested(bind!(me, |_p| me.pick_menu(&n))); self.group.addButton(b); tiles.push(**b); self.picks.borrow_mut().push((name, b));
        }
        if self.apps { let a = tile(&glyph("plus"), "Dodaj komunikator lub stronę"); a.setCheckable(false); a.setIconSize(&QSize::new_i_i(17, 17)); a.on_clicked(bind!(me, |_c| me.add_app())); tiles.push(**a); } self.flow.set(tiles); self.marks();
    }
    /// Przyciski usług (nazwa, przycisk) i przycisk „…” z menu.
    pub fn picks(&self) -> Vec<(String, QToolButton)> { self.picks.borrow().clone() }
    pub fn more_button(&self) -> QToolButton { self.more.get() }
    /// Zwalnia strony z pamięci (po wyłączeniu funkcji).
    pub fn release(&self) { if let Some(c) = self.luna.get() { c.clear(); } let v = self.views.take(); for a in v { self.drop_view(&a); } }
    fn drop_view(&self, a: &App) { if a.view.exists() { self.stack.removeWidget(a.view.w); a.view.w.deleteLater(); } }
    /// Wybrana usługa; "" – brak usług.
    pub fn provider(&self) -> String {
        let p = self.providers(); let has = |n: &str| p.iter().any(|x| x.0 == n); let s = self.store.settings.get(self.key()).s_or(if !self.apps && p.first().is_some_and(|x| x.0 == LUNA_AI) { LUNA_AI } else { self.default() });
        if has(&s) { s } else if has(self.default()) { self.default().into() } else { p.first().map(|x| x.0.clone()).unwrap_or_default() }
    }
    fn refresh_icons(&self) { if self.apps { let p = self.providers(); for (n, b) in self.picks() { if let Some(x) = p.iter().find(|x| x.0 == n) { b.setIcon(&mini_icon(&n, &x.1)); } } } else { let p = self.providers(); for (n, b) in self.picks() { if let Some(x) = p.iter().find(|x| x.0 == n) { b.setIcon(&ai_icon(&n, &x.1)); } } } }
    /// Wywoływane przy otwarciu panelu: ładuje aktualnie wybraną stronę.
    pub fn ensure(&self) { let p = self.provider(); if !p.is_empty() { self.select(&p); } else if !self.apps { self.nobody(); } }
    /// Rozmowa z LunaAI (powstaje przy pierwszym użyciu).
    pub fn luna(&self) -> Option<LunaChat> { let b = self.br.get()?; Some(self.luna.get_or_init(|| { let c = LunaChat::new(&self.store, b); self.stack.addWidget(c.w); c }).clone()) }
    /// Czy w panelu wybrana jest LunaAI.
    pub fn on_luna(&self) -> bool { !self.apps && self.provider() == LUNA_AI }
    fn nobody(&self) {
        let w = *self.none.get_or_init(|| { let e = EmptyState::new("assistant", "Wszyscy asystenci są ukryci", "Włącz tych, których chcesz tu widzieć."); let b = QPushButton::new_s("Wybierz asystentów"); b.setObjectName(b"primary"); hand(&b); let me = self.clone(); b.on_clicked(bind!(me, |_c| if let Some(b) = me.br.get() { b.show_settings("ai"); })); let v = QVBoxLayout(e.w.layout().0); let gap = QWidget::new(); gap.setObjectName(b"clear"); gap.setFixedHeight(12); v.insertWidget(v.count() - 1, gap); v.insertWidget_i_Widget_i_AlignmentFlag(v.count() - 1, b, 0, Al::AlignHCenter); self.stack.addWidget(e.w); e.w });
        self.stack.setCurrentWidget(w); self.ctx.hide(); self.framed(false);
    }
    /// W ustawieniach zmieniła się lista asystentów: przyciski, zamknięcie ukrytych stron, inny wybór, gdy bieżący zniknął.
    fn ai_list_changed(&self) {
        let now: Vec<String> = self.providers().into_iter().map(|x| x.0).collect(); if now == self.picks.borrow().iter().map(|p| p.0.clone()).collect::<Vec<_>>() { return; } self.build_picks();
        for (n, _) in self.views() { if !now.contains(&n) { self.close_app(&n); } } if !now.iter().any(|n| n == LUNA_AI) && let Some(c) = self.luna.get() { c.clear(); }
        if self.w.isVisible() { self.ensure(); } else { let p = self.provider(); if let Some(b) = self.picks.borrow().iter().find(|x| x.0 == p).map(|x| x.1) { b.setChecked(true); } }
    }
    pub fn select(&self, name: &str) {
        if !self.apps { self.ctx.setVisible(name != LUNA_AI); }
        if !self.apps && name == LUNA_AI { let Some(c) = self.luna() else { return }; self.store.settings.set(self.key(), name); self.store.save_settings(); self.stack.setCurrentWidget(c.w); self.framed(false); if let Some(b) = self.picks.borrow().iter().find(|p| p.0 == name).map(|p| p.1) { b.setChecked(true); } c.refresh(); c.focus(); return; }
        if let Some((_, url)) = self.providers().into_iter().find(|x| x.0 == name) {
            self.store.settings.set(self.key(), name); self.store.save_settings();
            let a = self.app(name).unwrap_or_else(|| {
                let v = WebView::new(Nil, ""); let br = self.br.clone(); set_attr(&v.w, "_gap", "#101010"); PageCorners::new(&v.w);
                let a = Rc::new(App { name: name.into(), view: v.clone(), ready: Cell::new(false), bad: Cell::new(0), force: Cell::new(false), want: Cell::new(0.0), tries: Cell::new(0), key: RefCell::default() });
                v.link_requested.connect(v.w, move |u| if let Some(b) = br.get() { b.open_url_new_tab(&u, ""); }); let (me, n, r) = (self.clone(), name.to_owned(), a.clone());
                v.w.on_loadFinished(bind!(me, |_| { r.ready.set(true); map_hide(&r.view, true); me.moved(&r); me.check(&n); me.check_soon(&n); })); let r = a.clone(); v.w.on_urlChanged(bind!(me, |_u| { me.moved(&r); me.check_soon(&r.name); })); let r = a.clone(); v.w.on_titleChanged(bind!(me, |_t| { me.marks(); if r.want.get() == 0.0 { me.check_soon(&r.name); } }));
                v.w.setUrl(&QUrl::new_s(&url)); self.views.borrow_mut().push(a.clone()); self.stack.addWidget(v.w); a
            });
            self.zoom(&a); self.show_app(&a); if let Some(b) = self.picks.borrow().iter().find(|p| p.0 == name).map(|p| p.1) { b.setChecked(true); } self.fit_t.start();
        }
        if self.apps { self.chrome(true); self.marks(); } else { self.update_ctx(); }
    }
    /// Strona usługi w zaokrąglonej ramce jak karta przeglądarki, a gdy usługa nie wpuszcza Luny – plansza z wyjaśnieniem.
    fn show_app(&self, a: &Rc<App>) {
        if a.bad.get() == 0 || a.force.get() { self.stack.setCurrentWidget(a.view.w); return self.framed(true); }
        let r = self.refuse.get_or_init(|| self.make_refuse()); let (n, code) = (&a.name, a.bad.get()); r.icon.setPixmap(&if self.apps { mini_icon(n, &self.url_of(n)) } else { ai_icon(n, &self.url_of(n)) }.pixmap_i_i(56, 56));
        r.title.setText(&if code < 0 { format!("{n} chce nowszej przeglądarki") } else if code >= 500 { format!("{n} ma teraz awarię") } else { format!("{n} nie wpuszcza teraz Luny") });
        r.text.setText(&if code < 0 { "Usługa nie obsługuje jeszcze silnika stron, na którym działa Luna. Twoje konto jest w porządku.".into() } else if code >= 500 { format!("Serwer usługi odpowiedział błędem {code}. Zwykle mija to po kilku minutach.") } else { format!("Serwer usługi odrzucił połączenie (błąd {code}), zanim strona się otworzyła. Twoje konto i internet są w porządku.") });
        let prog = PROGRAMS.iter().find(|p| p.0 == n && has_app(p.1)); r.app.setText(&format!("Otwórz aplikację {n}")); r.app.setVisible(prog.is_some()); r.web.setObjectName(if prog.is_some() { b"" } else { b"primary" }); r.web.style().unpolish(&r.web); r.web.style().polish(&r.web);
        self.stack.setCurrentWidget(r.w); self.framed(false);
    }
    fn make_refuse(&self) -> Refuse {
        let w = QWidget::new(); w.setObjectName(b"clear"); let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(28, 20, 28, 28); v.setSpacing(8); v.addStretch_i(2); let mid = Al::AlignHCenter;
        let icon = QLabel::new(); icon.setFixedSize_i_i(56, 56); v.addWidget_Widget_i_AlignmentFlag(icon, 0, mid); v.addSpacing(10); let title = lbl_wrap("", "h1"); title.setAlignment(Al::AlignCenter); v.addWidget(title); let text = lbl_wrap("", "muted2"); text.setAlignment(Al::AlignCenter); v.addWidget(text); v.addSpacing(12);
        let me = self.clone(); let btn = |t: &str, name: &[u8], f: fn(&Assistant)| { let b = QPushButton::new_s(t); b.setObjectName(name); b.setMinimumWidth(236); hand(&b); b.on_clicked(bind!(me, |_c| f(&me))); v.addWidget_Widget_i_AlignmentFlag(b, 0, mid); b };
        let app = btn("", b"primary", |a| { let n = a.provider(); if let Some(p) = PROGRAMS.iter().find(|p| p.0 == n) { QDesktopServices::openUrl(&QUrl::new_s(p.2)); } });
        let web = btn("Otwórz w innej przeglądarce", b"", |a| { open_outside(&a.url_of(&a.provider())); }); btn("Spróbuj ponownie", b"", |a| a.reload()); btn("Pokaż stronę mimo to", b"ailink", |a| { let x = a.app(&a.provider()); if let Some(x) = x { x.force.set(true); a.show_app(&x); } });
        v.addStretch_i(3); self.stack.addWidget(w); Refuse { w, icon, title, text, app, web }
    }
    /// Plansza „nie wpuszcza Luny”: tytuł, gdy jest na wierzchu.
    pub fn refused(&self) -> Option<String> { let r = self.refuse.get()?; (self.stack.currentWidget().0 == r.w.0).then(|| r.title.text()) }
    fn framed(&self, on: bool) { if on { self.body.setContentsMargins(8, 0, 8, 8) } else { self.body.setContentsMargins(0, 0, 0, 0) } }

    // --- sprawdzanie i dopasowanie strony do panelu ---
    fn app(&self, name: &str) -> Option<Rc<App>> { self.views.borrow().iter().find(|a| a.name == name && a.view.exists()).cloned() }
    /// Inna część witryny (np. po zalogowaniu) – szerokość trzeba zmierzyć od nowa.
    fn moved(&self, a: &App) { let u = a.view.w.url(); let k = format!("{}/{}", u.host(), u.path().trim_start_matches('/').split('/').next().unwrap_or("")); if *a.key.borrow() != k { *a.key.borrow_mut() = k; a.want.set(0.0); a.tries.set(0); a.force.set(false); } self.zoom(a); }
    fn check_soon(&self, name: &str) { for ms in [900, 3500] { let (me, n) = (self.weak(), name.to_owned()); single_shot(ms, move || if let Some(me) = me.up() && alive(me.w.0) { me.check(&n); }); } }
    fn check(&self, name: &str) {
        let Some(a) = self.app(name) else { return }; let (me, n) = (self.weak(), name.to_owned());
        safe_js_cb(&a.view.w, CHECK_JS, move |r| { let Some(me) = me.up() else { return }; let (Some(a), Some(d)) = (me.app(&n), r.str().and_then(json_loads)) else { return }; me.checked(&a, &d); });
    }
    fn checked(&self, a: &Rc<App>, d: &V) {
        let code = d.get("code").i(); let bad = if d.get("wait").truthy() { 0 } else if matches!(code, 403 | 429 | 451 | 500..) && !d.get("form").truthy() { code } else if self.apps && d.get("old").truthy() { -1 } else { 0 };
        if a.bad.replace(bad) != bad { if self.w.isVisible() && self.provider() == a.name && !self.on_overview() && self.none.get().is_none_or(|n| self.stack.currentWidget().0 != n.0) { self.show_app(a); } self.marks(); }
        // strona szersza niż panel: zmniejszamy ją tak, żeby zmieściła się bez przewijania w bok
        let (need, have, z, w) = (d.get("need").f(), d.get("have").f(), a.view.w.zoomFactor(), a.view.w.width() as f64);
        if bad == 0 && have > 60.0 && need > have + 3.0 && a.tries.get() < 4 && a.view.w.isVisible() { a.tries.set(a.tries.get() + 1); a.want.set(need + (w / z - have).max(0.0)); self.zoom(a); let (me, n) = (self.weak(), a.name.clone()); single_shot(300, move || if let Some(me) = me.up() && alive(me.w.0) { me.check(&n); }); }
    }
    fn zoom(&self, a: &App) { let v = a.view.w; let z = if a.want.get() > 0.0 { (v.width() as f64 / a.want.get()).clamp(0.6, 1.0) } else { 1.0 }; if (v.zoomFactor() - z).abs() > 0.005 { v.setZoomFactor(z); } if self.apps && a.name == self.provider() { self.wide.get().setVisible(z < 0.8); } }
    /// Panel tak szeroki, żeby strona mieściła się w czytelnej wielkości.
    fn widen(&self) { if let (Some(a), Some(b)) = (self.app(&self.provider()), self.br.get()) { b.side_width((a.want.get() * 0.85) as i64 + 16, true); } }
    fn resized(&self) { self.grip.setGeometry_i_i_i_i(0, 0, 7, self.w.height()); self.grip.raise_(); let a = self.app(&self.provider()); if let Some(a) = a && a.want.get() > 0.0 { self.zoom(&a); } self.fit_t.start(); if !self.apps && self.w.isVisible() { self.update_ctx(); } }
    /// Lewa krawędź panelu: przeciąganie zmienia szerokość, dwa kliknięcia przywracają zwykłą.
    fn wire_grip(&self) {
        let g = self.grip; let me = self.clone(); let hold: Rc<Cell<Option<(f64, i64)>>> = Rc::default(); let hot = Rc::new(Cell::new(false)); g.setCursor(&cursor(Qt::CursorShape::SizeHorCursor)); g.setToolTip("Przeciągnij, aby zmienić szerokość panelu. Dwa kliknięcia przywracają zwykłą."); g.setAttribute(Wa::WA_NoSystemBackground);
        let (h, o) = (hold.clone(), hot.clone()); g.set_paintEvent(move |_| if h.get().is_some() || o.get() { Pt::widget(&g).fillRect_Rect_Color(&QRect::new_i_i_i_i(0, 0, 2, g.height()), &col("#5a5a5a")); });
        let o = hot.clone(); g.set_enterEvent(move |_| { o.set(true); g.update(); }); g.set_leaveEvent(move |_| { hot.set(false); g.update(); });
        let h = hold.clone(); g.set_mousePressEvent(bind!(me, |e| h.set(Some((e.globalPosition().x(), me.w.width()))))); let h = hold.clone(); g.set_mouseMoveEvent(bind!(me, |e| if let (Some((x, w)), Some(b)) = (h.get(), me.br.get()) { b.side_width(w + (x - e.globalPosition().x()) as i64, false); }));
        g.set_mouseReleaseEvent(bind!(me, |_e| if hold.take().is_some() && let Some(b) = me.br.get() { let w = me.store.settings.get("side_panel_w").i(); b.side_width(w, true); })); g.set_mouseDoubleClickEvent(bind!(me, |_e| if let Some(b) = me.br.get() { b.side_width(0, true); }));
    }
    /// Otwarte strony panelu (`views`) i jedna z nich.
    pub fn views(&self) -> Vec<(String, WebView)> { self.views.borrow().iter().filter(|a| a.view.exists()).map(|a| (a.name.clone(), a.view.clone())).collect() }
    pub fn view(&self, name: &str) -> Option<WebView> { self.views().into_iter().find(|x| x.0 == name).map(|x| x.1) }
    /// `view._ready`: strona usługi już się wczytała (można wkleić tekst do czatu).
    pub fn ready(&self, name: &str) -> bool { self.views.borrow().iter().any(|a| a.name == name && a.ready.get()) }
    /// Otwarta strona (None, gdy nic nie wybrano albo widać listę wszystkich komunikatorów).
    pub fn current(&self) -> Option<WebView> { WebView::from_qt(self.stack.currentWidget().0) }
    pub fn reload(&self) {
        if self.refused().is_none() { if let Some(v) = self.current() { v.w.reload(); } return; }
        let a = self.app(&self.provider()); if let Some(a) = a { a.bad.set(0); self.show_app(&a); self.marks(); a.view.w.setUrl(&QUrl::new_s(&self.url_of(&a.name))); }   // z planszy: od początku, pod właściwy adres
    }
    pub fn open_tab(&self) { let u = if self.refused().is_some() { self.url_of(&self.provider()) } else { self.current().map(|v| v.url()).unwrap_or_default() }; if let (false, Some(b)) = (u.is_empty(), self.br.get()) { b.open_url_new_tab(&u, ""); } }
    pub fn copy_page(&self) {
        let Some(v) = self.page() else { tip_here(&self.w, "Najpierw otwórz jakąś stronę w karcie."); return }; let (title, url, me) = (v.w.title(), v.url(), self.clone());
        v.page.w.toPlainText(bind!(me, |t| { QGuiApplication::clipboard().setText(&format!("Strona: {title}\n{url}\n\n{}", t.chars().take(20000).collect::<String>())); tip_here(&me.w, "Skopiowano treść strony – wklej ją w czacie (Ctrl+V)."); }));
    }

    // --- komunikatory i dowolne strony (`WebAppsPanel`) ---
    fn overview(&self) -> &(QScrollArea, QVBoxLayout, QLabel) {
        self.ov.get_or_init(|| {
            let o = QScrollArea::new(); o.setObjectName(b"chatlist"); o.setWidgetResizable(true); o.setFrameShape(QFrameE::Shape::NoFrame); o.viewport().setAutoFillBackground(false);
            let inner = QWidget::new(); inner.setObjectName(b"clear"); let all = QVBoxLayout::new_Widget(inner); all.setContentsMargins(14, 2, 14, 14); all.setSpacing(10); let sum = lbl("", "muted2"); all.addWidget(sum); let l = QVBoxLayout::new(); l.setSpacing(8); all.addLayout_Layout_i(l, 1); o.setWidget(inner); self.stack.addWidget(o); (o, l, sum)
        })
    }
    pub fn fill_overview(&self) {
        let (l, me) = (self.overview().1, self.clone()); while l.count() > 0 { let it = l.takeAt(0); let w = it.widget(); it.delete(); if !w.is_null() { w.deleteLater(); } }
        let mut rows = vec![];
        for (name, url) in self.providers() {
            let r = ChatRow::new(&name, &url); self.row_state(&r); let n = name.clone(); let menu: Rc<dyn Fn()> = Rc::new(bind!(me, | | me.pick_menu(&n)));
            r.wire(bind!(me, | | me.select(&name)), Some(menu)); l.addWidget(r.w); rows.push(r);
        }
        let add = ChatRow::new("Dodaj komunikator lub stronę", ""); add.add.set(true); *add.sub.borrow_mut() = "Dowolna strona w panelu z boku".into(); add.wire(bind!(me, | | me.add_app()), None); l.addWidget(add.w); l.addStretch_i(1);
        let old = self.rows.replace(rows); drop(old); self.update_ctx();
    }
    /// Lista wszystkich komunikatorów (tylko panel aplikacji).
    pub fn show_overview(&self) {
        if !self.apps { return; } self.fill_overview(); self.stack.setCurrentWidget(self.overview().0); self.framed(false); self.chrome(false); self.all_btn.get().setChecked(true);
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
        let (m, me) = (QMenu::new_Widget(self.w), self.clone()); let open = self.app(name).is_some();
        let add = |kind: &str, text: &str, f: fn(&Assistant, &str)| { let n = name.to_owned(); m.addAction_Icon_s(&glyph(kind), text).on_triggered(bind!(me, |_c| f(&me, &n))); };
        if name == LUNA_AI { add("gear", "Ustawienia asystentów", |a, _| if let Some(b) = a.br.get() { b.show_settings("ai"); }); }
        else {
            if open { add("reload", "Odśwież", |a, n| { a.select(n); a.reload(); }); } add("external", "Otwórz w zwykłej karcie", |a, n| if let Some(b) = a.br.get() { b.open_url_new_tab(&a.url_of(n), ""); }); if open { add("moon", "Zwolnij pamięć", |a, n| a.free(n)); }
            m.addSeparator(); if self.apps { add("trash", "Usuń z panelu", |a, n| a.remove_app(n)); } else { add("gear", "Ustawienia asystentów", |a, _| if let Some(b) = a.br.get() { b.show_settings("ai"); }); }
        }
        m.exec_Point(&QCursor::pos()); if is_menu(&m) { m.deleteLater(); }
    }
    pub fn close_app(&self, name: &str) { let i = self.views.borrow().iter().position(|a| a.name == name); if let Some(i) = i { let a = self.views.borrow_mut().remove(i); self.drop_view(&a); self.marks(); } }
    /// „Zwolnij pamięć” z menu: gdy ta usługa jest na wierzchu, komunikatory wracają do listy.
    fn free(&self, name: &str) { let here = self.provider() == name && !self.on_overview(); self.close_app(name); if here && self.apps { self.show_overview(); } tip_here(&self.w, &format!("Zamknięto {name} – otworzy się ponownie po kliknięciu.")); }
    pub fn close_current(&self) {
        let n = self.provider(); if self.app(&n).is_some() && !self.on_overview() { self.free(&n); }
    }
    pub fn remove_app(&self, name: &str) { self.close_app(name); let mut p = self.providers(); p.retain(|x| x.0 != name); let list = self.on_overview(); self.save(p); self.build_picks(); if self.apps { if list || self.providers().is_empty() { self.show_overview(); } else { self.ensure(); } } }
}
fn is_menu(m: &QMenu) -> bool { alive(m.0) }
/// `słownik[nazwa] = adres`
fn put(v: &mut Vec<(String, String)>, n: &str, u: &str) { match v.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 = u.into(), None => v.push((n.into(), u.into())) } }
#[cfg(test)] mod t { use super::unread_in; #[test] fn licznik() { assert_eq!(["(3) Czat", " (12)x", "()", "(a) b", "Czat (4)", "(100"].map(unread_in), [3, 12, 0, 0, 0, 0]); } }
