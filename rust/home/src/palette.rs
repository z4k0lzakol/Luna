//! Szybkie wyszukiwanie kart (Ctrl+Shift+Spacja) i paleta poleceń (Ctrl+K).
use crate::hooks::*;
use luna_base::{Query, fold, host_of, strip};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::RefCell, rc::Rc};
use Qt::{Key, WindowType as Wt};

/// Ikona karty: favicon (albo logo Luny) + kolorowa kropka kontenera; uśpiona karta – przygaszona.
pub fn tab_icon(icon: Option<&QIcon>, color: Option<&str>, asleep: bool) -> QIcon {
    let pm = clear_pixmap(32, 32); let p = Pt::aa(&pm);
    if asleep { p.setOpacity(0.4); }
    match icon {
        Some(i) if !i.is_null() && !i.isNull() => p.drawPixmap_i_i_Pixmap(2, 2, &i.pixmap_i_i(28, 28)),
        _ => p.drawPixmap_i_i_Pixmap(2, 2, &luna_ui::site_logo_px(28)),   // strona bez ikony albo ekran główny
    }
    p.setOpacity(1.0);
    if let Some(c) = color.filter(|c| !c.is_empty()) { p.setPen_Pen(&pen(&col("#111111"), 2.0)); p.brush(c); p.drawEllipse_i_i_i_i(19, 19, 12, 12); }
    drop(p); QIcon::new_Pixmap(&pm)
}

/// Pole szukania nad listą – wspólny wygląd obu okienek.
fn search_box(w: &QFrame, edit: &str, tip: &str, list: &str, margin: i64, spacing: i64) -> (QLineEdit, QListWidget) {
    let v = QVBoxLayout::new_Widget(*w); v.setContentsMargins(margin, margin, margin, margin); v.setSpacing(spacing);
    let e = QLineEdit::new(); e.setObjectName(edit.as_bytes()); e.setPlaceholderText(tip);
    e.addAction_Icon_ActionPosition(&glyph("search"), QLineEditE::ActionPosition::LeadingPosition);
    let l = QListWidget::new(); l.setObjectName(list.as_bytes()); l.setIconSize(&QSize::new_i_i(16, 16));
    l.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff);
    l.setTextElideMode(Qt::TextElideMode::ElideRight);
    v.addWidget(e); v.addWidget(l); (e, l)
}
/// Strzałki wybierają wiersz, Enter go uruchamia. Zwraca true, gdy klawisz został zużyty.
fn list_keys(list: &QListWidget, ev: &QEvent, choose: impl Fn(&QListWidgetItem)) -> bool {
    if ev.type_() != QEventE::Type::KeyPress { return false; }
    let (k, n) = (QKeyEvent(ev.0).key(), list.count());
    if (k == Key::Key_Down || k == Key::Key_Up) && n != 0 { list.setCurrentRow((list.currentRow() + if k == Key::Key_Down { 1 } else { -1 }).rem_euclid(n)); return true; }
    if k == Key::Key_Return || k == Key::Key_Enter { let it = list.currentItem(); if !it.is_null() { choose(&it); } return true; }
    false
}
/// Nad środkiem górnej krawędzi okna przeglądarki, `top` pikseli niżej.
fn place(w: &QFrame, b: &dyn HomeBrowser, top: i64) { let g = b.window().geometry(); w.move_i_i(g.x() + (g.width() - w.width()).div_euclid(2), g.y() + top); }

class! {
    /// Szybkie wyszukiwanie kart (Ctrl+Shift+Spacja): kilka liter → Enter przenosi do karty, także z innej przestrzeni.
    pub struct TabSearch(QFrame) { b: Rc<dyn HomeBrowser>, pub edit: QLineEdit, pub list: QListWidget, all: RefCell<Vec<TabRow>>, tabs: RefCell<Vec<QWidget>> }
}
/// Karta przygotowana do szukania przy otwarciu okienka; `hay` – po `fold`.
struct TabRow { t: QWidget, icon: QIcon, text: String, tip: String, hay: String, cur: bool }
impl TabSearch {
    pub fn new(browser: Rc<dyn HomeBrowser>) -> TabSearch {
        let w = QFrame::new_Widget_WindowType(browser.window(), Wt::Popup); subclass(&w, "TabSearch");
        w.setObjectName(b"tabpop"); w.setFixedWidth(560);
        let (edit, list) = search_box(&w, "splitaddr", "Szukaj w otwartych kartach…", "splitlist", 10, 8);
        let me = TabSearch::make(w, browser, edit, list, RefCell::default(), RefCell::default());
        edit.on_textChanged(bind!(me, |q| me.fill(&q)));
        w.set_eventFilter(bind!(me => false, |o, e| (o.0 == me.edit.0 && list_keys(&me.list, &e, |i| me.choose(i))) || me.w.base_eventFilter(o, e))); edit.installEventFilter(w);
        list.on_itemActivated(bind!(me, |i| me.choose(&i))); list.on_itemClicked(bind!(me, |i| me.choose(&i))); me
    }
    pub fn open(&self) { self.read(); self.edit.clear(); self.fill(""); place(&self.w, &*self.b, 90); self.w.show(); self.edit.setFocus(); }
    fn read(&self) {
        let b = &self.b; let multi = b.store().feature("workspaces") && b.workspaces().len() > 1; let cur = b.cur();
        let l = b.tabs().into_iter().filter(|t| !b.veiled(t)).map(|t| {
            let i = b.tab_info(&t); let title = if !i.title.is_empty() { i.title.clone() } else if i.url.is_empty() { "Ekran główny".into() } else { i.url.clone() };
            let host = host_of(&i.url); let extra = [&*host, if multi { &i.ws } else { "" }, &i.group].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ");
            TabRow { t, icon: tab_icon(i.icon.as_ref(), i.color.as_deref(), i.asleep), text: if extra.is_empty() { title.clone() } else { format!("{title}      {extra}") }, tip: plain_tip(if i.url.is_empty() { &title } else { &i.url }), hay: fold(&format!("{title} {} {} {}", i.url, i.ws, i.group)), cur: t.0 == cur.0 }
        }).collect(); let old = self.all.replace(l); drop(old);
    }
    pub fn fill(&self, q: &str) {
        self.list.clear(); let mut tabs = vec![]; let all = self.all.borrow();
        for i in Query::new(q).pick(all.iter().map(|r| &r.hay[..])).0 {
            let r = &all[i]; let it = QListWidgetItem::new_Icon_s(&r.icon, &r.text); it.setToolTip(&r.tip); self.list.addItem(it);
            if r.cur { let f = it.font(); f.setBold(true); it.setFont(&f); }
            tabs.push(r.t);
        }
        let any = !tabs.is_empty(); *self.tabs.borrow_mut() = tabs; self.list.setCurrentRow(if any { 0 } else { -1 });
        self.list.setFixedHeight(self.list.count().clamp(1, 10) * 34 + 6); self.w.adjustSize();
    }
    fn choose(&self, it: &QListWidgetItem) {
        let i = self.list.row(*it); let Some(t) = usize::try_from(i).ok().and_then(|i| self.tabs.borrow().get(i).copied()) else { return };
        self.w.hide(); let b = &self.b;
        if b.tabs().iter().any(|x| x.0 == t.0) {
            let ws = b.tab_info(&t).ws; if ws != b.ws() && b.store().feature("workspaces") { b.switch_ws(&ws); }
            b.activate(&t);
        }
    }
}

/// Ikona pozycji palety; rysuje się dopiero wtedy, gdy pozycja trafia na listę.
#[derive(Clone)] pub struct EntryIcon(Rc<dyn Fn() -> QIcon>);
impl EntryIcon { pub fn lazy(f: impl Fn() -> QIcon + 'static) -> EntryIcon { EntryIcon(Rc::new(f)) } }
impl From<QIcon> for EntryIcon { fn from(i: QIcon) -> EntryIcon { EntryIcon::lazy(move || i.clone()) } }
/// Pozycja palety poleceń.
#[derive(Clone)]
pub struct PaletteEntry {
    /// „cmd” i „tab” widać także bez wpisanego tekstu; pozostałe („tile”, „later”, „hist”) dopiero po wpisaniu.
    pub kind: &'static str,
    /// Kolejność grup: 0 polecenia, 1 karty, 2 kafelki i zakładki, 3 historia.
    pub rank: i64,
    pub icon: EntryIcon, pub title: String,
    /// Szary dopisek: skrót albo skąd jest pozycja.
    pub sub: String,
    /// Podpowiedź; pusta – tytuł.
    pub tip: String,
    /// Tekst, w którym szukamy (`fold`).
    pub hay: String, name: String,
    pub run: Rc<dyn Fn()>,
}
impl PaletteEntry {
    /// `add(kind, rank, icon, title, sub, fn, extra)` z `palette_entries`; `extra` – dodatkowe słowa do szukania.
    pub fn new(kind: &'static str, rank: i64, icon: impl Into<EntryIcon>, title: &str, sub: &str, extra: &str, run: impl Fn() + 'static) -> PaletteEntry {
        PaletteEntry { kind, rank, icon: icon.into(), title: title.into(), name: fold(title), sub: sub.into(), tip: String::new(), hay: fold(&format!("{title} {sub} {extra}")), run: Rc::new(run) }
    }
}
class! {
    /// Paleta poleceń (Ctrl+K): jedno pole do szukania poleceń Luny, otwartych kart, historii, kafelków
    /// i ustawień. Enter wykonuje; tekst bez dopasowań → otwórz adres albo szukaj w sieci.
    pub struct CommandPalette(QFrame) { b: Rc<dyn HomeBrowser>, pub edit: QLineEdit, pub list: QListWidget, entries: RefCell<Rc<Vec<PaletteEntry>>>, shown: RefCell<Vec<Rc<dyn Fn()>>> }
}
impl CommandPalette {
    pub fn new(browser: Rc<dyn HomeBrowser>) -> CommandPalette {
        let w = QFrame::new_Widget_WindowType(browser.window(), Wt::Popup | Wt::FramelessWindowHint | Wt::NoDropShadowWindowHint); subclass(&w, "CommandPalette");
        w.setObjectName(b"palette"); w.setFixedWidth(640);   // ciemna, zaokrąglona karta jak menu Luny
        w.setAttribute(Qt::WidgetAttribute::WA_TranslucentBackground);
        let (edit, list) = search_box(&w, "palin", "Polecenie, karta, strona z historii albo ustawienie…", "pallist", 12, 10);
        let me = CommandPalette::make(w, browser, edit, list, RefCell::default(), RefCell::default());
        edit.on_textChanged(bind!(me, |q| me.fill(&q)));
        w.set_eventFilter(bind!(me => false, |o, e| (o.0 == me.edit.0 && list_keys(&me.list, &e, |i| me.choose(i))) || me.w.base_eventFilter(o, e))); edit.installEventFilter(w);
        list.on_itemActivated(bind!(me, |i| me.choose(&i))); list.on_itemClicked(bind!(me, |i| me.choose(&i))); me
    }
    pub fn open(&self) {
        let e = Rc::new(self.b.palette_entries()); let old = self.entries.replace(e); drop(old);
        self.edit.clear(); self.fill(""); place(&self.w, &*self.b, 80); self.w.show(); self.edit.setFocus();
    }
    pub fn fill(&self, q: &str) {
        let query = Query::new(q); self.list.clear(); let mut shown: Vec<Rc<dyn Fn()>> = vec![];
        let all = self.entries.borrow().clone(); let (rows, typo) = query.pick(all.iter().map(|e| &e.hay[..])); let mut scored = vec![];
        for i in rows {
            let e = &all[i]; if query.is_empty() && !matches!(e.kind, "cmd" | "tab") { continue; }
            // wyżej: dopasowanie od początku tytułu, polecenia przed kartami przed historią
            let first = query.words().first().is_some_and(|w| e.name.starts_with(&w[..])); scored.push(((!first, e.rank, i), e));
        }
        scored.sort_by_key(|x| x.0); let mut put = |shown: &mut Vec<Rc<dyn Fn()>>| for (_, e) in scored.drain(..).take(if typo { 8 } else { 40 }) {
            let it = QListWidgetItem::new_Icon_s(&(e.icon.0)(), &if e.sub.is_empty() { e.title.clone() } else { format!("{}      {}", e.title, e.sub) });
            it.setToolTip(&plain_tip(if e.tip.is_empty() { &e.title } else { &e.tip })); self.list.addItem(it); shown.push(e.run.clone());
        };
        if !typo { put(&mut shown); }
        let u = strip(q).to_owned();
        if !u.is_empty() {
            let url = (u.contains('.') && !u.contains(' ')) || u.starts_with("http://") || u.starts_with("https://");
            self.list.addItem(QListWidgetItem::new_Icon_s(&glyph(if url { "external" } else { "search" }), &format!("{}{u}", if url { "Otwórz: " } else { "Szukaj w sieci: " })));
            let b = self.b.clone(); shown.push(Rc::new(move || b.palette_go(&u)));
        }
        if typo { put(&mut shown); }   // pasujące z literówką: pod wyszukiwaniem, więc Enter nie uruchomi przypadkiem polecenia
        let any = !shown.is_empty(); let old = self.shown.replace(shown); drop(old); self.list.setCurrentRow(if any { 0 } else { -1 });
        self.list.setFixedHeight(self.list.count().clamp(1, 12) * 34 + 6); self.w.adjustSize();
    }
    fn choose(&self, it: &QListWidgetItem) {
        let i = self.list.row(*it); let Some(f) = usize::try_from(i).ok().and_then(|i| self.shown.borrow().get(i).cloned()) else { return };
        self.w.hide(); single_shot(0, move || f());
    }
}
