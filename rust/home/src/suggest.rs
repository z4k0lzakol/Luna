//! Inteligentny pasek wyszukiwania (podpowiedzi: sieć + historia + kafelki + otwarte karty).
use crate::hooks::*;
use luna_base::{country, language, search_params, search_url, app_match, current_engine, host_of, normalize, quote, split_ws, strip, txt, win_id, HttpReply, Store};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet}, rc::Rc};
use Qt::{AlignmentFlag as Al, Key, ItemDataRole::UserRole};

/// Mała ikona wiersza (16×16, zapamiętana); w Pythonie domyślnie #9a9a9a.
pub fn gpix(kind: &str, color: &str) -> QPixmap {
    thread_local! { static G: RefCell<HashMap<(String, String), QPixmap>> = RefCell::default(); }
    let k = (kind.to_owned(), color.to_owned()); if let Some(p) = G.with(|g| g.borrow().get(&k).cloned()) { return p; }
    let p = glyph_c(kind, color).pixmap_i_i(16, 16); G.with(|g| g.borrow_mut().insert(k, p.clone())); p
}
/// Wysokość wiersza podpowiedzi.
pub const SUGGEST_ROW: i64 = 36;
/// Rysuje wiersz: ikona typu, tekst (skracany) i wskazówka po prawej – bez widgetów-wierszy (lekko). (`SuggestDelegate`)
pub fn suggest_delegate(list: &QListWidget) -> QStyledItemDelegate {
    let (d, list) = (QStyledItemDelegate::new_Object(*list), *list);
    d.set_sizeHint(|o, _| QSize::new_i_i(o.rect().width(), SUGGEST_ROW));
    d.set_paint(move |p, o, i| {
        let d = V::from(i.data_i(UserRole)); let g = |k: &str, x: &str| d.get(k).s_or(x);
        p.save(); p.setRenderHint(QPainterE::RenderHint::Antialiasing);
        let r = QRectF::new_Rect(&o.rect()).adjusted(3.0, 1.0, -3.0, -1.0); let st = o.state();
        let bg = |a: i64| { p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&QBrush::new_Color(&rgba(255, 255, 255, a))); p.drawRoundedRect(&r, 9.0, 9.0); };
        if st & QStyleE::StateFlag::State_Selected != 0 { bg(34) } else if st & QStyleE::StateFlag::State_MouseOver != 0 { bg(16) }
        p.drawPixmap_i_i_Pixmap((r.left() + 10.0) as i64, (r.center().y() - 8.0) as i64, &gpix(&g("icon", "search"), "#9a9a9a"));
        let hint = g("hint", ""); let fm = list.fontMetrics();
        let hw = if hint.is_empty() { 0.0 } else { (fm.horizontalAdvance(&hint) + 6) as f64 };
        let tr = rf(r.left() + 36.0, r.top(), (r.width() - 36.0 - hw - 14.0).max(20.0), r.height());
        p.setPen(&col("#ececec"));
        p.drawText_RectF_i_s(&tr, Al::AlignVCenter | Al::AlignLeft, &fm.elidedText(&g("text", ""), Qt::TextElideMode::ElideRight, tr.width() as i64));
        if !hint.is_empty() { p.setPen(&col("#7d7d85")); p.drawText_RectF_i_s(&rf(r.right() - hw - 10.0, r.top(), hw, r.height()), Al::AlignVCenter | Al::AlignRight, &hint); }
        p.restore();
    });
    d
}

class! {
    /// Okno podpowiedzi: zaokrąglone, z miękkim cieniem; nie przejmuje fokusu, więc pisanie nie jest przerywane.
    pub struct SuggestPopup(QFrame) { pub card: QFrame, pub list: QListWidget, pub activated: Signal<Dict>, owner: RefCell<Option<W<SuggestController>>> }
}
#[cfg(windows)] #[link(name = "dwmapi")] unsafe extern "system" { fn DwmSetWindowAttribute(h: isize, a: u32, v: *const i32, n: u32) -> i32; }
impl SuggestPopup {
    pub fn new() -> SuggestPopup {
        use Qt::{WidgetAttribute as Wa, WindowType as Wt};
        let w = QFrame::new_Widget_WindowType(Nil, Wt::Tool | Wt::FramelessWindowHint | Wt::WindowStaysOnTopHint | Wt::WindowDoesNotAcceptFocus); subclass(&w, "SuggestPopup");
        w.setObjectName(b"sugg_popup"); w.setWindowTitle("Luna");
        w.setAttribute(Wa::WA_ShowWithoutActivating); w.setAttribute(Wa::WA_TranslucentBackground);
        // bez systemowej animacji pojawiania się (na Windows miga wtedy czarny prostokąt);
        // dopiero po WA_TranslucentBackground – wcześniejszy winId() daje czarne tło zamiast przezroczystego
        #[cfg(windows)] unsafe { DwmSetWindowAttribute(win_id(&w) as isize, 3, &1, 4); }
        let outer = QVBoxLayout::new_Widget(w); outer.setContentsMargins(12, 2, 12, 18);
        let card = QFrame::new(); card.setObjectName(b"sugg_card");
        let sh = QGraphicsDropShadowEffect::new_Object(card); sh.setBlurRadius(30.0); sh.setOffset_f_f(0.0, 8.0); sh.setColor(&rgba(0, 0, 0, 175));
        card.setGraphicsEffect(sh);
        let cl = QVBoxLayout::new_Widget(card); cl.setContentsMargins(6, 6, 6, 6);
        let list = QListWidget::new(); list.setObjectName(b"sugg_list"); list.setFrameShape(QFrameE::Shape::NoFrame);
        list.setItemDelegate(suggest_delegate(&list)); list.setMouseTracking(true);
        list.setFocusPolicy(Qt::FocusPolicy::NoFocus);
        list.setVerticalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff);
        list.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff);
        list.viewport().setAutoFillBackground(false);
        cl.addWidget(list); outer.addWidget(card);
        let me = SuggestPopup::make(w, card, list, Signal::new(), RefCell::default());
        list.on_itemClicked(bind!(me, |it| me.activated.emit(V::from(it.data(UserRole)).d()))); me
    }
    pub fn owner(&self) -> Option<SuggestController> { self.owner.borrow().as_ref().and_then(|w| w.up()) }
    pub fn set_owner(&self, c: &SuggestController) { let old = self.owner.replace(Some(c.weak())); drop(old); }
    pub fn set_entries(&self, entries: &[Dict]) {
        self.list.clear();
        for e in entries { let it = QListWidgetItem::new_s(&e.get("text").s()); it.setData(UserRole, &V::from(e).json()); self.list.addItem(it); }
        self.list.setFixedHeight(entries.len() as i64 * SUGGEST_ROW + 4);
        self.list.setCurrentRow(-1);
    }
    pub fn move_sel(&self, d: i64) {
        let (n, cur) = (self.list.count(), self.list.currentRow());
        if n != 0 { self.list.setCurrentRow(if cur >= 0 { (cur + d).rem_euclid(n) } else if d > 0 { 0 } else { n - 1 }); }
    }
    /// Dane zaznaczonego wiersza albo None.
    pub fn current(&self) -> Option<Dict> { let it = self.list.currentItem(); if it.is_null() || self.list.currentRow() < 0 { None } else { V::from(it.data(UserRole)).dict() } }
    pub fn show_below(&self, edit: &QLineEdit) {
        self.w.setFixedWidth(edit.width() + 24); self.w.adjustSize();
        self.w.move_(&edit.mapToGlobal(&QPoint::new_i_i(-12, edit.height() - 2)));
        if !self.w.isVisible() { self.w.show(); }
        self.w.raise_();
    }
}
impl Default for SuggestPopup { fn default() -> Self { SuggestPopup::new() } }

/// Jedno okienko podpowiedzi wspólne dla całego okna przeglądarki (`_suggest`, `suggest_popup`, `_suggest_choose`, `hide_suggest`).
#[derive(Default)]
pub struct SuggestSlot(RefCell<Option<SuggestPopup>>);
impl SuggestSlot {
    /// Okienko, jeśli już powstało.
    pub fn get(&self) -> Option<SuggestPopup> { self.0.borrow().clone().filter(|p| alive(p.w.0)) }
    /// Okienko; przy pierwszym użyciu jest tworzone.
    pub fn popup(&self) -> SuggestPopup {
        if let Some(p) = self.get() { return p; }
        let p = SuggestPopup::new(); p.activated.connect(&p.w, bind!(p, |e| if let Some(o) = p.owner() { o.choose(&e) }));
        let old = self.0.replace(Some(p.clone())); drop(old); p
    }
    /// `hide_suggest()` – np. przy przesuwaniu okna i zmianie karty.
    pub fn hide(&self) { if let Some(p) = self.get() && p.w.isVisible() { p.w.hide(); } }
}
impl Drop for SuggestSlot { fn drop(&mut self) { if let Some(p) = self.get() { p.w.deleteLater(); } } }

class! {
    /// Podpowiedzi pod polem tekstowym. Sieć: zapytanie dopiero po 250 ms ciszy (debounce), poprzednie jest przerywane;
    /// historia, kafelki i otwarte karty są filtrowane lokalnie (natychmiast, bez sieci). Strzałki / Enter / Esc działają.
    pub struct SuggestController(QObject) {
        pub edit: QLineEdit, br: Rc<dyn HomeBrowser>, store: Store, net: RefCell<Vec<String>>, seq: Cell<i64>, reply: Cell<Option<QNetworkReply>>,
        /// Czeka na zapytanie do sieci (250 ms) i na schowanie pustego okienka (400 ms).
        pub timer: QTimer, pub hide_t: QTimer,
    }
}
fn s(x: &str) -> V { x.into() }
fn low(x: &str) -> String { x.to_lowercase() }
impl SuggestController {
    pub fn new(edit: &QLineEdit, browser: Rc<dyn HomeBrowser>) -> SuggestController {
        let o = QObject::new_Object(*edit); let store = browser.store();
        let timer = QTimer::new_Object(o); timer.setSingleShot(true);
        // chowanie z opóźnieniem: przy pisaniu lista bywa na chwilę pusta (zanim przyjdą podpowiedzi z sieci) –
        // bez tego okienko znikało i wracało przy każdej literze (mignięcie)
        let hide_t = QTimer::new_Object(o); hide_t.setSingleShot(true);
        let me = SuggestController::make(o, *edit, browser, store, RefCell::default(), Cell::new(0), Cell::new(None), timer, hide_t);
        timer.on_timeout(bind!(me, | | me.fetch_net())); hide_t.on_timeout(bind!(me, | | me.hide_popup()));
        o.set_eventFilter(bind!(me => false, |obj, ev| me.event_filter(&obj, &ev)));
        edit.installEventFilter(o); edit.on_textEdited(bind!(me, |t| me.on_text(&t))); me
    }
    /// Okienko należące teraz do tego pola.
    fn mine(&self) -> Option<SuggestPopup> { self.br.suggest().get().filter(|p| p.owner().is_some_and(|o| o == *self)) }
    /// Chowa okienko, jeśli należy do tego pola.
    pub fn hide_popup(&self) { if let Some(p) = self.mine() { p.w.hide(); } }
    pub fn looks_like_url(t: &str) -> bool { t.contains("://") || (!t.contains(' ') && t.contains('.')) }
    pub fn visible(&self) -> bool { self.mine().is_some_and(|p| p.w.isVisible()) }
    pub fn hide(&self) { self.timer.stop(); self.hide_t.stop(); self.abort(); self.hide_popup(); }
    /// Odpowiedź na wcześniejsze zapytanie przestaje być ważna.
    pub fn abort(&self) { self.seq.set(self.seq.get() + 1); if let Some(r) = self.reply.take() { r.abort(); } }
    pub fn on_text(&self, t: &str) {
        let t = strip(t); let n = t.chars().take(2).count();
        if t.is_empty() || !self.store.feature("suggest") { self.hide(); return; }
        self.abort(); if n < 2 { self.net.borrow_mut().clear(); }
        self.rebuild();
        if self.net_on() && n >= 2 && !Self::looks_like_url(t) { self.timer.start_i(250); }   // debounce – zapytanie po 250 ms bez pisania
    }
    /// Okno prywatne: wpisywany tekst nie wychodzi do wyszukiwarki, dopóki nie zostanie zatwierdzony.
    fn net_on(&self) -> bool { self.store.feature("suggest_net") && !self.br.private() }
    /// Zapytanie do sieci o obecny tekst (woła je `timer`).
    pub fn fetch_net(&self) {
        let full = self.edit.text(); let mut t = strip(&full).to_owned();
        if t.is_empty() || !self.store.feature("suggest") || !self.net_on() { return; }
        let n = self.seq.get() + 1; self.seq.set(n);
        if let Some((_, _, q)) = app_match(&t) { if q.is_empty() || q.starts_with(['@', '#']) { return; } t = q; }
        let urls = txt::SUGGEST_URLS().d(); let eng = current_engine();
        let url = urls.get(if urls.has(&eng) { &eng } else { "DuckDuckGo" }).s() + &quote(&t, "/") + &search_params(&eng, &language(), &country());
        let me = self.clone(); let done: Rc<dyn Fn(HttpReply)> = Rc::new(bind!(me, |r| me.got_net(n, &r.json)));
        if let Some(h) = home_hooks(|h| h.http.borrow().clone()) && h(&url, done.clone()) { return; }
        self.reply.set(Some(self.store.http_ex(&url, &[], 6000, false, move |r| done(r))));
    }
    fn got_net(&self, n: i64, j: &V) {
        if n != self.seq.get() || !self.edit.hasFocus() { return; }
        if let Some(l) = j.at(1).list() { *self.net.borrow_mut() = l.iter().take(6).filter_map(|x| x.str().map(str::to_owned)).collect(); self.rebuild(); }
    }
    /// Zapomina ostatnie podpowiedzi z sieci (testy).
    #[doc(hidden)] pub fn clear_net(&self) { self.net.borrow_mut().clear(); }
    /// Podpowiedzi dla tekstu: słowniki type, text, hint, icon oraz url albo index (numer karty).
    pub fn entries(&self, q: &str) -> Vec<Dict> {
        let e = |t: &str, text: &str, hint: &str, icon: &str| dict! {"type" => t, "text" => text, "hint" => hint, "icon" => icon};
        let eu = |text: &str, hint: &str, icon: &str, url: V| { let d = e("url", text, hint, icon); d.set("url", url); d };
        let net = self.net.borrow().clone();
        if let Some((name, url, aq)) = app_match(q) {   // słowo kluczowe aplikacji: najpierw wyszukiwanie w niej, podpowiedzi też do niej
            let mut out = vec![if aq.is_empty() { eu(&format!("Otwórz {name}"), "Enter", "external", url.into()) } else { eu(&format!("Szukaj w {name}: {aq}"), "Enter", "search", url.into()) }];
            if !aq.is_empty() && !aq.starts_with(['@', '#']) {
                let key = split_ws(q).first().copied().unwrap_or("").to_owned();
                for x in net.iter().take(7) { if low(x) != low(&aq) { out.push(eu(x, &name, "search", normalize(&format!("{key} {x}")).into())); } }
            }
            return out;
        }
        let ql = low(q); let mut out = vec![e("go", q, "Enter", "search")]; let mut urls: HashSet<String> = HashSet::new();
        let has = |x: &str| low(x).contains(&ql);
        let cur = self.br.cur(); let mut tabs = 0;
        for (i, t) in self.br.tabs().iter().enumerate() {
            if tabs >= 2 { break; }
            if t.0 == cur.0 { continue; }
            let Some((title, url)) = self.br.tab_web(t) else { continue };
            if has(&title) || has(&url) {
                let d = e("tab", if title.is_empty() { &url } else { &title }, "Karta", "tabs"); d.set("index", i); out.push(d);
                tabs += 1; urls.insert(url);
            }
        }
        let mut apps = 0;
        for b in self.store.items().iter() {
            if apps >= 2 { break; }
            let (name, url) = (b.get("name").s(), b.get("url").s());
            if has(&name) || host_of(&url).contains(&ql) { out.push(eu(&name, "Kafelek", "app", s(&url))); apps += 1; urls.insert(url); }
        }
        let mut hist = 0;
        for h in self.store.history().iter() {
            if hist >= 4 { break; }
            let (name, url) = (h.get("name").s(), h.get("url").s());
            if !urls.contains(&url) && (has(&name) || has(&url)) { out.push(eu(if name.is_empty() { &url } else { &name }, &host_of(&url), "history", s(&url))); hist += 1; }
        }
        for x in &net { if low(x) != ql && out.len() < 10 { out.push(e("search", x, &current_engine(), "search")); } }
        out
    }
    pub fn rebuild(&self) {
        let full = self.edit.text(); let q = strip(&full); let es = if q.is_empty() { vec![] } else { self.entries(q) };
        if es.len() < 2 {
            if self.visible() && !q.is_empty() && !self.hide_t.isActive() { self.hide_t.start_i(400); }   // podpowiedzi z sieci zwykle zdążą – okienko zostaje bez mrugania
            else if q.is_empty() { self.hide_popup(); }
            return;
        }
        self.hide_t.stop();
        let p = self.br.suggest().popup(); p.set_owner(self); p.set_entries(&es); p.show_below(&self.edit);
    }
    pub fn choose(&self, e: &Dict) {
        self.hide(); let tab = self.br.cur(); self.edit.setModified(false);
        match e.get("type").str() {
            Some("tab") => { if let Some(t) = self.br.tabs().get(e.get("index").i() as usize) { self.br.activate(t); } }
            Some("url") => self.br.go(&tab, &e.get("url").s()),
            Some("search") => self.br.go(&tab, &search_url(&quote(&e.get("text").s(), "/"))),
            _ => { let t = self.edit.text(); if !self.br.ai_login_link(&t) { self.br.go(&tab, &t); } }
        }
        if self.edit.0 != self.br.address().0 { self.edit.clear(); }
    }
    fn event_filter(&self, obj: &QObject, ev: &QEvent) -> bool {
        if obj.0 != self.edit.0 { return false; }
        let t = ev.type_();
        if t == QEventE::Type::FocusOut { self.hide(); }
        else if t == QEventE::Type::KeyPress && self.store.feature("suggest") {
            let k = QKeyEvent(ev.0).key();
            if self.visible() {
                let Some(p) = self.mine() else { return false };
                match k {
                    Key::Key_Down => { p.move_sel(1); return true; }
                    Key::Key_Up => { p.move_sel(-1); return true; }
                    Key::Key_Escape => { self.hide(); return true; }
                    Key::Key_Return | Key::Key_Enter => if let Some(c) = p.current() { self.choose(&c); return true; },
                    _ => {}
                }
            } else if k == Key::Key_Down && !strip(&self.edit.text()).is_empty() { self.rebuild(); return true; }
        }
        false
    }
}
