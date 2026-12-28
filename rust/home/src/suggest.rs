//! Inteligentny pasek wyszukiwania (podpowiedzi: sieć + historia + kafelki + otwarte karty).
use crate::{answer::answer, hooks::*, rank::{Index, Kind, Page, fits, fold, page_key, query_of}};
use luna_base::{app_match, current_engine, curtain_down, host_of, icon_path, icons_version, normalize, now, quote, search_url, split_ws, strip, suggest_params, txt, win_id, HttpReply, Store};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc};
use Qt::{AlignmentFlag as Al, Key, ItemDataRole::UserRole};

/// Mała ikona wiersza (16×16, zapamiętana); w Pythonie domyślnie #9a9a9a.
pub fn gpix(kind: &str, color: &str) -> QPixmap {
    thread_local! { static G: RefCell<HashMap<(String, String), QPixmap>> = RefCell::default(); }
    let k = (kind.to_owned(), color.to_owned()); if let Some(p) = G.with(|g| g.borrow().get(&k).cloned()) { return p; }
    let p = glyph_c(kind, color).pixmap_i_i(16, 16); G.with(|g| g.borrow_mut().insert(k, p.clone())); p
}
/// Ikona strony, jeśli Luna już ją ma (sama nic nie pobiera); inaczej zwykły symbol.
fn site_pix(url: &str, kind: &str) -> QPixmap {
    // None – strona bez ikony; to też zostaje zapamiętane, więc rysowanie listy nie pyta dysku. Zapis nowej ikony czyści pamięć.
    thread_local! { static G: RefCell<(u64, HashMap<String, Option<QPixmap>>)> = RefCell::default(); }
    let (h, v) = (host_of(url), icons_version()); let known = G.with(|g| { let mut g = g.borrow_mut(); if g.0 != v || g.1.len() > 300 { *g = (v, HashMap::new()); } g.1.get(&h).cloned() });
    let p = known.unwrap_or_else(|| { let p = (!h.is_empty() && icon_path(url).exists()).then(|| mini_icon(&h, url).pixmap_i_i(16, 16)); G.with(|g| g.borrow_mut().1.insert(h, p.clone())); p }); p.unwrap_or_else(|| gpix(kind, "#9a9a9a"))
}
/// Szerokość pola z krzyżykiem (usuń z historii) przy prawej krawędzi wiersza.
const DEL_W: i64 = 34;
/// Wysokość wiersza podpowiedzi.
pub const SUGGEST_ROW: i64 = 36;
/// Wiersz z treści strony: tytuł, dzień i kawałek zdania; pierwszy ma nad sobą nagłówek.
pub const READ_ROW: i64 = 56; const READ_HEAD: i64 = 26;
fn row_height(d: &V) -> i64 { if d.get("type").str() != Some("read") { SUGGEST_ROW } else { READ_ROW + if d.get("part").truthy() { READ_HEAD } else { 0 } } }
/// Rysuje kawałek zdania z podświetlonymi słowami; za długi koniec zastępuje wielokropek.
fn draw_snip(p: &QPainter, r: &QRectF, d: &V) {
    let c: Vec<char> = d.get("snip").s().chars().collect(); let mut at = 0; let mut x = r.left(); let fm = p.fontMetrics(); let y = r.center().y(); let h = fm.height() as f64 + 3.0;
    let mut parts: Vec<(String, bool)> = vec![]; for m in d.get("marks").l().iter() { let (a, b) = ((m.at(0).i().max(0) as usize).min(c.len()), (m.at(1).i().max(0) as usize).min(c.len())); if a < at || b <= a { continue; } parts.push((c[at..a].iter().collect(), false)); parts.push((c[a..b].iter().collect(), true)); at = b; } parts.push((c[at..].iter().collect(), false));
    for (t, on) in parts {
        if t.is_empty() { continue; } let left = r.right() - x; if left < 18.0 { break; } let pad = if on { 4.0 } else { 0.0 }; let w = fm.horizontalAdvance(&t) as f64; let s = if w + 2.0 * pad > left { fm.elidedText(&t, Qt::TextElideMode::ElideRight, (left - 2.0 * pad) as i64) } else { t }; let w = fm.horizontalAdvance(&s) as f64;
        if on { p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&QBrush::new_Color(&col("#efe6c8"))); p.drawRoundedRect(&rf(x, y - h / 2.0, w + 2.0 * pad, h), 4.0, 4.0); } p.setPen(&col(if on { "#1a1814" } else { "#9c9ca4" })); p.drawText_RectF_i_s(&rf(x + pad, r.top(), w + 4.0, r.height()), Al::AlignVCenter | Al::AlignLeft, &s); x += w + 2.0 * pad;
    }
}
/// Rysuje wiersz: ikona, tekst (dopisana część pogrubiona) i wskazówka po prawej, a pod myszą krzyżyk usuwania z historii – bez widgetów-wierszy (lekko). (`SuggestDelegate`)
pub fn suggest_delegate(list: &QListWidget) -> QStyledItemDelegate {
    let (d, list) = (QStyledItemDelegate::new_Object(*list), *list);
    d.set_sizeHint(|o, i| QSize::new_i_i(o.rect().width(), row_height(&V::from(i.data_i(UserRole)))));
    d.set_paint(move |p, o, i| {
        let d = V::from(i.data_i(UserRole)); let g = |k: &str, x: &str| d.get(k).s_or(x);
        p.save(); p.setRenderHint(QPainterE::RenderHint::Antialiasing);
        let read = d.get("type").str() == Some("read"); let part = d.get("part").s(); let top = if part.is_empty() { 0.0 } else { READ_HEAD as f64 };
        let r = QRectF::new_Rect(&o.rect()).adjusted(3.0, 1.0 + top, -3.0, -1.0); let st = o.state(); let f0 = QFont::new_Font(&p.font());
        if !part.is_empty() { let f = QFont::new_Font(&f0); if f.pixelSize() > 0 { f.setPixelSize(f.pixelSize() - 1); } p.setFont(&f); p.setPen(&col("#7d7d85")); p.drawText_RectF_i_s(&rf(r.left() + 10.0, r.top() - top, r.width() - 20.0, top), Al::AlignVCenter | Al::AlignLeft, &part); p.setFont(&f0); }
        let bg = |a: i64| { p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&QBrush::new_Color(&rgba(255, 255, 255, a))); p.drawRoundedRect(&r, 9.0, 9.0); };
        if st & QStyleE::StateFlag::State_Selected != 0 { bg(34) } else if st & QStyleE::StateFlag::State_MouseOver != 0 { bg(16) }
        p.drawPixmap_i_i_Pixmap((r.left() + 10.0) as i64, (r.center().y() - 8.0) as i64, &if !g("fav", "").is_empty() { site_pix(&g("fav", ""), &g("icon", "history")) } else { gpix(&g("icon", "search"), "#9a9a9a") });
        let del = d.get("del").truthy() && st & (QStyleE::StateFlag::State_Selected | QStyleE::StateFlag::State_MouseOver) != 0;
        let hint = if del { String::new() } else { g("hint", "") }; let fm = list.fontMetrics();
        let hw = if del { DEL_W as f64 - 8.0 } else if hint.is_empty() { 0.0 } else { (fm.horizontalAdvance(&hint) + 6) as f64 };
        if read { draw_snip(&p, &rf(r.left() + 36.0, r.top() + 27.0, r.width() - 50.0, 22.0), &d); let f = QFont::new_Font(&f0); f.setWeight(QFontE::Weight::DemiBold); p.setFont(&f); }
        let r = if read { rf(r.left(), r.top() + 3.0, r.width(), 25.0) } else { r }; let tr = rf(r.left() + 36.0, r.top(), (r.width() - 36.0 - hw - 14.0).max(20.0), r.height());
        p.setPen(&col("#ececec"));
        let text = g("text", ""); let head: String = text.chars().take(d.get("head").i().max(0) as usize).collect(); let hd = if head.is_empty() { 0.0 } else { fm.horizontalAdvance(&head) as f64 };
        if head.is_empty() || head.len() == text.len() || hd >= tr.width() - 20.0 { p.drawText_RectF_i_s(&tr, Al::AlignVCenter | Al::AlignLeft, &fm.elidedText(&text, Qt::TextElideMode::ElideRight, tr.width() as i64)); }
        else {   // jak w wyszukiwarkach: wpisany początek zwykły, dopisany ciąg dalszy pogrubiony
            p.drawText_RectF_i_s(&tr, Al::AlignVCenter | Al::AlignLeft, &head); let (f0, f) = (QFont::new_Font(&p.font()), QFont::new_Font(&p.font())); f.setWeight(QFontE::Weight::DemiBold); p.setFont(&f);
            let rest = rf(tr.left() + hd, tr.top(), tr.width() - hd, tr.height()); p.drawText_RectF_i_s(&rest, Al::AlignVCenter | Al::AlignLeft, &p.fontMetrics().elidedText(&text[head.len()..], Qt::TextElideMode::ElideRight, rest.width() as i64)); p.setFont(&f0);
        }
        if read { p.setFont(&f0); } if del { p.drawPixmap_i_i_Pixmap((r.right() - DEL_W as f64 / 2.0 - 8.0) as i64, (r.center().y() - 8.0) as i64, &gpix("close", "#9a9a9a")); }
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
        list.on_itemClicked(bind!(me, |it| {
            let d = V::from(it.data(UserRole)).d(); let v = me.list.viewport(); let x = v.mapFromGlobal(&QCursor::pos()).x();
            if d.get("del").truthy() && x >= v.width() - DEL_W { if let Some(o) = me.owner() { o.remove(&d); } return; } me.activated.emit(d);
        })); me
    }
    pub fn owner(&self) -> Option<SuggestController> { self.owner.borrow().as_ref().and_then(|w| w.up()) }
    pub fn set_owner(&self, c: &SuggestController) { let old = self.owner.replace(Some(c.weak())); drop(old); }
    pub fn set_entries(&self, entries: &[Dict]) {
        self.list.clear();
        for e in entries { let it = QListWidgetItem::new_s(&e.get("text").s()); it.setData(UserRole, &V::from(e).json()); self.list.addItem(it); }
        self.list.setFixedHeight(entries.iter().map(|e| row_height(&V::from(e))).sum::<i64>() + 4);
        self.list.setCurrentRow(0);   // pierwszy wiersz to właśnie to, co zrobi Enter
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

/// Podpowiedź z sieci: tekst albo adres strony z tytułem.
#[derive(Clone)] struct Net { text: String, url: String }
thread_local! {
    static INDEX: RefCell<Option<Ready>> = const { RefCell::new(None) };
    /// Kłopoty z siecią: do kiedy nie pytać i ile razy z rzędu się nie udało.
    static REST: Cell<(f64, u32)> = const { Cell::new((0.0, 0)) };
    /// Ostatnie odpowiedzi wyszukiwarki – powrót do tego samego tekstu nie pyta drugi raz. Tylko w pamięci.
    #[allow(clippy::type_complexity)] static CACHE: RefCell<Vec<((String, String), Vec<Net>)>> = const { RefCell::new(Vec::new()) };
}
/// Gotowy indeks razem z danymi, z których powstał.
struct Ready { at: f64, hist: List, tiles: (List, usize), marks: (List, usize), idx: Rc<Index> }
/// Historia, kafelki i zakładki gotowe do oceny. Powstają od nowa, gdy coś się w nich zmieni (najrzadziej co 20 s), a nie w trakcie pisania.
fn index(store: &Store) -> Rc<Index> {
    let hide = curtain_down(); let marks = if hide { List::new() } else { home_hooks(|h| h.bookmarks.borrow().clone()).map(|f| f()).unwrap_or_default() }; let (hist, tiles) = (if hide { List::new() } else { store.history() }, store.items());   // Kurtyna: bez historii i zakładek
    let fresh = |r: &&Ready| (now() - r.at).abs() < 20.0 && r.hist.same(&hist) && r.tiles.0.same(&tiles) && r.tiles.1 == tiles.len() && r.marks.0.same(&marks) && r.marks.1 == marks.len();
    if let Some(i) = INDEX.with(|x| x.borrow().as_ref().filter(fresh).map(|x| x.idx.clone())) { return i; }
    let page = |h: &V, name: &str, kind| Page { url: h.get("url").s(), title: h.get(name).s(), visits: if kind == Kind::History { h.get("n").f().max(1.0) } else { 0.0 }, t: h.get("t").f(), kind };
    let mut l: Vec<Page> = tiles.iter().map(|b| page(&b, "name", Kind::Tile)).collect();
    l.extend(marks.iter().map(|b| Page { t: 0.0, ..page(&b, "title", Kind::Bookmark) })); l.extend(hist.iter().map(|h| page(&h, "name", Kind::History)));
    let i = Rc::new(Index::new(l, now())); let (n, m) = (tiles.len(), marks.len()); let old = INDEX.with(|x| x.replace(Some(Ready { at: now(), hist, tiles: (tiles, n), marks: (marks, m), idx: i.clone() }))); drop(old); i
}
fn forget_index() { INDEX.with(|x| *x.borrow_mut() = None); }
fn parse_net(j: &V) -> Vec<Net> {
    let t = |text: String, url: &str| Net { text, url: url.to_owned() };
    if let Some(l) = j.get("data").get("items").list() { return l.iter().filter_map(|x| x.get("value").str().map(|x| t(x.to_owned(), ""))).take(10).collect(); }   // Qwant
    let (titles, kinds) = (j.at(2), j.at(4).get("google:suggesttype")); let Some(l) = j.at(1).list() else { return vec![] };
    l.iter().enumerate().filter_map(|(i, x)| { let x = x.str()?.to_owned(); if strip(&x).is_empty() { return None; } if kinds.at(i as i64).str() == Some("NAVIGATION") { let n = titles.at(i as i64).s(); return Some(t(if n.is_empty() { x.clone() } else { n }, &x)); } Some(t(x, "")) }).take(10).collect()
}

class! {
    /// Podpowiedzi pod polem tekstowym. Historia, zakładki, kafelki i otwarte karty – od razu, z oceny w `rank.rs`; sieć – po chwili
    /// pisania i nigdy z okna prywatnego. Adres znanej strony dopełnia się w polu („you” → „youtube.com”). Strzałki / Enter / Esc / Shift+Delete.
    pub struct SuggestController(QObject) {
        pub edit: QLineEdit, br: Rc<dyn HomeBrowser>, store: Store, net: RefCell<Vec<Net>>, net_for: RefCell<String>, seq: Cell<i64>,
        /// Zapytania w drodze; „false” – odpowiedź już nikogo nie obchodzi.
        waiting: RefCell<Vec<(Rc<Cell<bool>>, QNetworkReply)>>,
        /// To, co naprawdę wpisano: w polu może stać dopełniony adres albo wiersz wybrany strzałką.
        typed: RefCell<String>, inline: RefCell<Option<(String, String)>>, nav: Cell<bool>, busy: Cell<bool>, wait: Cell<f64>,
        /// Czeka na zapytanie do sieci.
        pub timer: QTimer,
    }
}
/// O dłuższy tekst (np. wklejony akapit) Luna nie pyta wyszukiwarki.
const LONGEST: usize = 200;
unsafe extern "C" { fn h_edit_cursor(_: P) -> i32; fn h_edit_select(_: P, _: i32, _: i32); }
fn cursor(e: &QLineEdit) -> i64 { if alive(e.0) { unsafe { h_edit_cursor(e.0) as i64 } } else { -1 } }
/// Zaznaczenie od `at`; ujemna długość zostawia kursor przed zaznaczonym tekstem.
fn select(e: &QLineEdit, at: i64, n: i64) { if alive(e.0) { unsafe { h_edit_select(e.0, at as i32, n as i32) } } }
fn u16len(x: &str) -> i64 { x.encode_utf16().count() as i64 }
fn row(t: &str, text: &str, hint: &str, icon: &str) -> Dict { dict! {"type" => t, "text" => text, "hint" => hint, "icon" => icon} }
fn url_row(text: &str, hint: &str, icon: &str, url: &str) -> Dict { let d = row("url", text, hint, icon); d.set("url", url); d }
/// Podpowiedź do wyszukania; `q` – wpisany początek, który zostaje niepogrubiony.
fn search_row(text: &str, q: &str, past: bool) -> Dict {
    let d = row("search", text, "", if past { "history" } else { "search" }); if past { d.set("del", true); }
    let n = q.chars().count(); if n > 0 && text.chars().count() > n && fold(&text.chars().take(n).collect::<String>()) == fold(q) { d.set("head", n as i64); } d
}
impl SuggestController {
    pub fn new(edit: &QLineEdit, browser: Rc<dyn HomeBrowser>) -> SuggestController {
        let o = QObject::new_Object(*edit); let store = browser.store();
        let timer = QTimer::new_Object(o); timer.setSingleShot(true);
        let me = SuggestController::make(o, *edit, browser, store, RefCell::default(), RefCell::default(), Cell::new(0), RefCell::default(), RefCell::default(), RefCell::default(), Cell::new(false), Cell::new(false), Cell::new(0.0), timer);
        timer.on_timeout(bind!(me, | | me.fetch_net()));
        o.set_eventFilter(bind!(me => false, |obj, ev| me.event_filter(&obj, &ev)));
        edit.installEventFilter(o); edit.on_textEdited(bind!(me, |t| me.on_text(&t))); me
    }
    /// Okienko należące teraz do tego pola.
    fn mine(&self) -> Option<SuggestPopup> { self.br.suggest().get().filter(|p| p.owner().is_some_and(|o| o == *self)) }
    /// Chowa okienko, jeśli należy do tego pola.
    pub fn hide_popup(&self) { if let Some(p) = self.mine() { p.w.hide(); } }
    pub fn looks_like_url(t: &str) -> bool { t.contains("://") || (!t.contains(' ') && t.contains('.')) }
    pub fn visible(&self) -> bool { self.mine().is_some_and(|p| p.w.isVisible()) }
    pub fn hide(&self) { self.timer.stop(); self.abort(); self.nav.set(false); self.hide_popup(); }
    /// Odpowiedzi na wcześniejsze zapytania przestają być ważne.
    pub fn abort(&self) { self.seq.set(self.seq.get() + 1); self.drop_oldest(0); }
    /// Przerywa najstarsze zapytania, aż zostanie najwyżej `keep`.
    fn drop_oldest(&self, keep: usize) { loop { let x = { let mut w = self.waiting.borrow_mut(); if w.len() <= keep { return; } w.remove(0) }; x.0.set(false); x.1.abort(); } }
    fn text(&self) -> String { strip(&self.typed.borrow()).to_owned() }
    /// Tekst dla wyszukiwarki; po słowie kluczowym aplikacji tylko to, co po nim. None – nie ma o co pytać.
    fn net_text(&self) -> Option<String> { let t = self.text(); let t = match app_match(&t) { Some((_, _, q)) if q.is_empty() || q.starts_with(['@', '#']) => return None, Some((_, _, q)) => q, None => t }; (!t.is_empty() && t.chars().count() <= LONGEST).then_some(t) }
    pub fn on_text(&self, raw: &str) {
        if self.busy.get() { return; }
        self.nav.set(false); let old = self.typed.replace(raw.to_owned());
        let old = self.inline.take().filter(|x| raw.starts_with(&x.0)).map_or(old, |x| x.0);   // dopełnienie przyjęte strzałką: dalej dopełnia się ścieżka
        let t = strip(raw).to_owned();
        if t.is_empty() || !self.store.feature("suggest") { self.hide(); return; }
        if self.net_on() && !Self::looks_like_url(&t) { self.br.connect_early(); }
        self.complete(raw, &old); let net = self.net_on() && t.chars().count() >= 2 && !Self::looks_like_url(&t); let q = self.net_text().unwrap_or_default();
        let known = net && self.recall(&q); if !known { self.keep_net(&q, false); } self.rebuild(); if !net || known || q.is_empty() { self.timer.stop(); return; }
        // pauza 90 ms w pisaniu, ale przy szybkim pisaniu bez przerw i tak najwyżej 300 ms od ostatniego pytania
        if !self.timer.isActive() { self.wait.set(now()); } if now() - self.wait.get() > 0.3 { self.timer.stop(); self.fetch_net(); } else { self.timer.start_i(90); }
    }
    /// Dopełnia adres znanej strony: dopisana część jest zaznaczona, więc następna litera ją zastępuje, a Backspace usuwa.
    fn complete(&self, raw: &str, old: &str) {
        let (n, o) = (raw.chars().count(), old.chars().count()); let grew = (n == 1 && !old.starts_with(raw)) || (n > o && n - o <= 2 && raw.starts_with(old));
        if !grew || !self.store.feature("suggest_inline") || cursor(&self.edit) != u16len(raw) || self.edit.text() != raw || app_match(raw).is_some() { return; }
        let Some((full, url)) = index(&self.store).inline(raw) else { return }; let rest = &full[raw.len()..];
        if !rest.is_empty() { self.busy.set(true); self.edit.insert(rest); select(&self.edit, u16len(&full), -u16len(rest)); self.busy.set(false); }
        *self.inline.borrow_mut() = Some((full, url));
    }
    /// Okno prywatne: wpisywany tekst nie wychodzi do wyszukiwarki, dopóki nie zostanie zatwierdzony.
    fn net_on(&self) -> bool { self.store.feature("suggest_net") && !self.br.private() }
    /// Zapytanie do sieci o obecny tekst (woła je `timer`).
    pub fn fetch_net(&self) {
        if !self.store.feature("suggest") || !self.net_on() || (0.0..=15.0).contains(&(REST.get().0 - now())) { return; } let Some(t) = self.net_text() else { return };
        let n = self.seq.get(); let urls = txt::SUGGEST_URLS().d(); let eng = current_engine(); let eng = if urls.has(&eng) { eng } else { "DuckDuckGo".to_owned() };
        let url = urls.get(&eng).s() + &quote(&t, "/") + &suggest_params(&eng);
        let (me, live) = (self.clone(), Rc::new(Cell::new(true))); let mine = live.clone();
        let done: Rc<dyn Fn(HttpReply)> = Rc::new(bind!(me, |r| { me.waiting.borrow_mut().retain(|x| !Rc::ptr_eq(&x.0, &mine)); if mine.get() { me.got_net(n, &t, &r); } }));
        if let Some(h) = home_hooks(|h| h.http.borrow().clone()) && h(&url, done.clone()) { return; }
        self.drop_oldest(1); let r = self.store.http_ex(&url, &[], 6000, false, move |r| done(r)); self.waiting.borrow_mut().push((live, r));   // na wolnym łączu najwyżej dwa naraz
    }
    /// Odpowiedź przydaje się też wtedy, gdy w międzyczasie dopisano kolejne litery.
    fn got_net(&self, n: i64, q: &str, r: &HttpReply) {
        if r.err.is_some() || r.status.is_some_and(|s| s >= 400) { return self.failed(n); } REST.set((0.0, 0));
        let l = parse_net(&r.json); if !l.is_empty() { CACHE.with(|c| { let mut c = c.borrow_mut(); let k = (current_engine(), q.to_owned()); c.retain(|x| x.0 != k); if c.len() >= 80 { c.remove(0); } c.push((k, l.clone())); }); }
        if n != self.seq.get() || !self.visible() { return; } let Some(t) = self.net_text().filter(|t| t.starts_with(q)) else { return };
        if t != q && self.net_for.borrow().len() > q.len() { return; }   // nowsza odpowiedź już jest
        *self.net_for.borrow_mut() = q.to_owned(); *self.net.borrow_mut() = l; self.keep_net(&t, t == q); if !self.nav.get() { self.rebuild(); }   // wiersz wybrany strzałką nie ucieka
    }
    /// Bez sieci: zostają poprzednie podpowiedzi, które dalej pasują, a następne pytanie idzie dopiero po przerwie (2, 5, potem 15 s).
    fn failed(&self, n: i64) {
        let k = REST.get().1; REST.set((now() + [2.0, 5.0, 15.0][k.min(2) as usize], k + 1)); if n != self.seq.get() || !self.visible() { return; } let Some(q) = self.net_text().map(|q| fold(&q)) else { return };
        let gone = { let mut l = self.net.borrow_mut(); let was = l.len(); l.retain(|x| fold(&x.text).contains(&q)); l.len() != was }; if gone && !self.nav.get() { self.rebuild(); }
    }
    fn recall(&self, q: &str) -> bool { let e = current_engine(); let Some(l) = CACHE.with(|c| c.borrow().iter().find(|x| x.0.0 == e && x.0.1 == q).map(|x| x.1.clone())) else { return false }; *self.net.borrow_mut() = l; *self.net_for.borrow_mut() = q.to_owned(); true }
    /// Zanim przyjdzie nowa odpowiedź, zostają poprzednie podpowiedzi: pasujące na początku, więc lista nie miga i nie skacze.
    fn keep_net(&self, q: &str, exact: bool) {
        if exact { return; } let had = self.net_for.borrow().clone(); if had.is_empty() || !q.starts_with(&had) { self.net.borrow_mut().clear(); self.net_for.borrow_mut().clear(); return; }
        let k = fold(q); self.net.borrow_mut().sort_by_key(|x| !fold(&x.text).starts_with(&k));
    }
    /// Zapomina ostatnie podpowiedzi z sieci (testy).
    #[doc(hidden)] pub fn clear_net(&self) { self.net.borrow_mut().clear(); self.net_for.borrow_mut().clear(); CACHE.with(|c| c.borrow_mut().clear()); REST.set((0.0, 0)); forget_index(); }
    /// Podpowiedzi dla tekstu: słowniki type, text, hint, icon oraz url albo index (numer karty). Pierwsza to działanie klawisza Enter.
    pub fn entries(&self, q: &str) -> Vec<Dict> {
        let net = self.net.borrow().clone(); let eng = current_engine();
        if let Some((name, url, aq)) = app_match(q) {   // słowo kluczowe aplikacji: najpierw wyszukiwanie w niej, podpowiedzi też do niej
            let mut out = vec![if aq.is_empty() { url_row(&format!("Otwórz {name}"), "Enter", "external", &url) } else { url_row(&format!("Szukaj w {name}: {aq}"), "Enter", "search", &url) }];
            if !aq.is_empty() && !aq.starts_with(['@', '#']) {
                let key = split_ws(q).first().copied().unwrap_or("").to_owned();
                for x in net.iter().filter(|x| x.url.is_empty() && fold(&x.text) != fold(&aq)).take(7) { out.push(url_row(&x.text, &name, "search", &normalize(&format!("{key} {}", x.text)))); }
            }
            return out;
        }
        let idx = index(&self.store); let mut out = vec![]; let mut urls: Vec<String> = vec![]; let mut said = vec![fold(q)]; let find = format!("Szukaj w {eng}");
        match self.inline.borrow().clone() {
            Some((full, url)) => { let d = url_row(&full, "Otwórz stronę", "external", &url); d.set("fav", &url[..]); d.set("head", q.chars().count() as i64); out.push(d); urls.push(page_key(&url)); if !q.contains('.') { let d = search_row(q, "", false); d.set("hint", find); out.push(d); } }
            None => { let web = query_of(&normalize(q)).is_none(); out.push(row("go", q, if web { "Otwórz adres" } else { &find }, if web { "external" } else { "search" })); if web { urls.push(page_key(&normalize(q))); } }
        }
        if let Some(a) = answer(q) { let d = row("answer", &format!("= {a}"), "Kopiuj wynik", "copy"); d.set("copy", a); out.push(d); }
        let cur = self.br.cur(); let mut tabs = 0;
        for (i, t) in self.br.tabs().iter().enumerate() {
            if tabs >= 2 { break; } if t.0 == cur.0 { continue; } let Some((title, url)) = self.br.tab_web(t) else { continue };
            if fits(q, &title, &url) { let d = row("tab", if title.is_empty() { &url } else { &title }, "Przejdź do karty", "tabs"); d.set("index", i); out.push(d); tabs += 1; urls.push(page_key(&url)); }
        }
        let short = q.chars().count() < 2; let mut n = if short || !net.is_empty() { 3 } else { 5 };
        for p in idx.pages(q, 8) {
            let k = page_key(&p.url); if n == 0 { break; } if urls.contains(&k) { continue; } n -= 1; urls.push(k); let d = url_row(if p.title.is_empty() { &p.url } else { &p.title }, &host_of(&p.url), match p.kind { Kind::Tile => "app", Kind::Bookmark => "star", Kind::History => "history" }, &p.url);
            d.set("fav", &p.url[..]); if p.kind == Kind::History { d.set("del", true); } out.push(d);
        }
        if let Some(f) = home_hooks(|h| h.recall.borrow().clone()).filter(|_| !self.br.private()) {   // słowa z treści przeczytanych stron
            for (i, d) in f(q, &|u| urls.contains(&page_key(u))).into_iter().enumerate() { if i == 0 { d.set("part", "Z treści stron w Twojej historii"); } urls.push(page_key(&d.get("url").s())); out.push(d); }
        }
        let most = 10 - out.iter().filter(|d| d.get("type").str() == Some("read")).count();
        for x in idx.past(q, if net.is_empty() { 4 } else { 2 }) { said.push(fold(x)); out.push(search_row(x, q, true)); }
        for x in &net {
            if out.len() >= most { break; } if x.url.is_empty() { let k = fold(&x.text); if !said.contains(&k) { said.push(k); out.push(search_row(&x.text, q, false)); } }
            else { let k = page_key(&x.url); if !urls.contains(&k) { urls.push(k); let d = url_row(&x.text, &host_of(&x.url), "external", &x.url); d.set("fav", &x.url[..]); out.push(d); } }
        }
        out
    }
    /// Puste pole po kliknięciu: ostatnie wyszukiwania i najczęstsze strony. W oknie prywatnym nic.
    pub fn empty_entries(&self) -> Vec<Dict> {
        if self.br.private() { return vec![]; } let idx = index(&self.store); let mut out: Vec<Dict> = idx.past("", 4).into_iter().map(|x| search_row(x, "", true)).collect();
        for (name, url) in idx.top(5) { let h = host_of(url); let d = url_row(name, if h == name { "" } else { &h }, "history", url); d.set("fav", url); out.push(d); } out
    }
    fn show_empty(&self) {
        if !self.store.feature("suggest") { return; } let es = self.empty_entries(); if es.is_empty() { return self.hide_popup(); } self.typed.borrow_mut().clear(); self.inline.take();
        let p = self.br.suggest().popup(); p.set_owner(self); p.set_entries(&es); p.list.setCurrentRow(-1); p.show_below(&self.edit);
    }
    pub fn rebuild(&self) {
        let q = self.text(); let es = if q.is_empty() { vec![] } else { self.entries(&q) };
        if es.is_empty() { return self.hide_popup(); }
        let p = self.br.suggest().popup(); p.set_owner(self); p.set_entries(&es); p.show_below(&self.edit);
    }
    pub fn choose(&self, e: &Dict) {
        let typed = self.typed.take(); self.inline.take(); self.hide(); let tab = self.br.cur();
        if e.get("type").str() == Some("answer") { QGuiApplication::clipboard().setText(&e.get("copy").s()); self.edit.setText(&typed); self.typed.replace(typed); return; }
        self.edit.setModified(false);
        match e.get("type").str() {
            Some("tab") => { if let Some(t) = self.br.tabs().get(e.get("index").i() as usize) { self.br.activate(t); } }
            Some("url") => self.br.go(&tab, &e.get("url").s()),
            Some("read") => self.br.go_read(&tab, e),
            Some("search") => self.br.go(&tab, &search_url(&quote(&e.get("text").s(), "/"))),
            _ => { let t = if typed.is_empty() { self.edit.text() } else { typed }; if !self.br.ai_login_link(&t) { self.br.go(&tab, &t); } }
        }
        if self.edit.0 != self.br.address().0 { self.edit.clear(); }
    }
    /// Usuwa podpowiedź z historii: stronę albo wcześniejsze wyszukiwanie.
    pub fn remove(&self, e: &Dict) {
        if !e.get("del").truthy() { return; }
        if matches!(e.get("type").str(), Some("url" | "read")) { let k = page_key(&e.get("url").s()); self.store.remove_history(|h| page_key(&h.get("url").s()) == k); }
        else { let k = fold(&e.get("text").s()); self.store.remove_history(|h| query_of(&h.get("url").s()).is_some_and(|q| fold(&q) == k)); }
        forget_index(); self.nav.set(false); let t = self.typed.borrow().clone(); self.edit.setText(&t); self.inline.take(); if strip(&t).is_empty() { self.show_empty(); } else { self.rebuild(); }
    }
    /// Strzałki: wybrany wiersz widać też w polu, więc można go jeszcze poprawić.
    fn step(&self, p: &SuggestPopup, d: i64) {
        p.move_sel(d); self.nav.set(true); let Some(e) = p.current() else { return }; let typed = self.typed.borrow().clone();
        let t = if p.list.currentRow() == 0 && !typed.is_empty() { self.inline.borrow().as_ref().map_or(typed, |x| x.0.clone()) } else { match e.get("type").str() { Some("url" | "read") => e.get("url").s(), Some("search") => e.get("text").s(), _ => typed } };
        self.edit.setText(&t); self.edit.setModified(true);
    }
    fn event_filter(&self, obj: &QObject, ev: &QEvent) -> bool {
        if obj.0 != self.edit.0 { return false; }
        let t = ev.type_();
        if t == QEventE::Type::FocusOut { self.hide(); self.typed.borrow_mut().clear(); }
        else if t == QEventE::Type::MouseButtonRelease { if self.edit.text().is_empty() && !self.visible() { self.show_empty(); } }
        else if t == QEventE::Type::KeyPress && self.store.feature("suggest") {
            let k = QKeyEvent(ev.0); let (k, shift) = (k.key(), k.modifiers() & 0x0200_0000 != 0); let enter = k == Key::Key_Return || k == Key::Key_Enter;
            if self.visible() {
                let Some(p) = self.mine() else { return false };
                match k {
                    Key::Key_Down => { self.step(&p, 1); return true; }
                    Key::Key_Up => { self.step(&p, -1); return true; }
                    Key::Key_Escape => { if self.nav.get() || self.inline.borrow().is_some() { let t = self.typed.borrow().clone(); self.edit.setText(&t); self.edit.setModified(true); self.inline.take(); } self.hide(); return true; }
                    0x0100_0007 if shift && self.nav.get() => if let Some(c) = p.current().filter(|c| c.get("del").truthy()) { self.remove(&c); return true; },
                    _ if enter && self.nav.get() => if let Some(c) = p.current() { self.choose(&c); return true; },
                    _ => {}
                }
            } else if k == Key::Key_Down { let t = self.edit.text(); if strip(&t).is_empty() { self.show_empty(); } else { *self.typed.borrow_mut() = t; self.rebuild(); } return true; }
            if enter {   // dopełniony adres: dokładnie ta strona, którą Luna zna (także „www.” i http)
                let hit = self.inline.borrow().as_ref().filter(|x| x.0 == self.edit.text()).map(|x| x.1.clone()); if let Some(u) = hit { self.choose(&url_row("", "", "", &u)); return true; }
            }
        }
        false
    }
}
