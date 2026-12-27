//! Okno ustawień i rejestr stron. Części z innych pakietów (aktualizacje, synchronizacja, urządzenia) dokłada `settings_part`.
use crate::{ai, hooks::*, kit::{fold, glass_in, user_data}, pages, passwords, privacy};
use luna_base::{Store, fit_size, fit_size_frac, split_ws, strip};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};
use Qt::ItemDataRole::UserRole;

/// Funkcja budująca stronę: treść (`page_box`) w przewijanym polu (`scroll_page`).
pub type PageFn = Rc<dyn Fn(&SettingsDialog) -> SmoothScroll>;
type Page = (&'static str, &'static str, &'static str, PageFn);
/// Część działu z innego pakietu (`part_box`).
pub type PartFn = Rc<dyn Fn(&SettingsDialog) -> QWidget>;
thread_local! { static PARTS: RefCell<Vec<(String, PartFn)>> = const { RefCell::new(vec![]) }; }
/// Rejestruje część: „devices” i „sync” (dział Urządzenia), „updates” (dział O Lunie).
pub fn settings_part(id: &str, f: impl Fn(&SettingsDialog) -> QWidget + 'static) { PARTS.with(|p| { let mut p = p.borrow_mut(); p.retain(|x| x.0 != id); p.push((id.into(), Rc::new(f))); }); }
pub(crate) fn part(dlg: &SettingsDialog, id: &str) -> Option<QWidget> { let f = PARTS.with(|p| p.borrow().iter().find(|x| x.0 == id).map(|x| x.1.clone()))?; Some(f(dlg)) }
/// Dawne nazwy stron i opcja, od której zaczyna się ich treść w nowym układzie.
fn place(id: &str) -> (&str, &str) {
    match id { "" | "features" => ("general", ""), "lock" => ("passwords", "Włącz blokadę"), "sync" => ("devices", "Synchronizuj ten komputer"), "updates" => ("about", ""), x => (x, "") }
}
/// Tekst do szukania w ustawieniach: „Ctrl+T” znajduje też „Ctrl + T”.
fn look(s: &str) -> String { fold(s).replace(" + ", "+") }
/// Rdzeń słowa bez końcówki, więc „hasło” znajduje „hasła”, a „karta” – „karty”.
fn stem(w: &str) -> &str { if w.chars().count() > 4 { let s = w.trim_end_matches(['a', 'e', 'i', 'o', 'u', 'y']); if s.chars().count() > 2 { s } else { w } } else { w } }
thread_local! { static PAGES: RefCell<Vec<Page>> = RefCell::new(built_in()); }
fn built_in() -> Vec<Page> {
    let f = |id, t, icon, f: fn(&SettingsDialog) -> SmoothScroll| -> Page { (id, t, icon, Rc::new(f)) };
    vec![f("general", "Ogólne", "home", pages::page_general), f("look", "Wygląd", "moon", pages::page_look), f("tabs", "Karty", "tabs", pages::page_tabs), f("search", "Wyszukiwanie", "search", pages::page_search), f("privacy", "Prywatność", "shield", privacy::page_privacy),
        f("passwords", "Hasła i blokada", "key", passwords::page_passwords), f("extras", "Dodatki", "puzzle", pages::page_extras), f("ai", "Asystent AI", "assistant", ai::page_ai), f("devices", "Urządzenia", "signal", pages::page_devices), f("keys", "Skróty", "app", pages::page_keys), f("about", "O Lunie", "help", pages::page_about)]
}
/// Działy po kolei: (identyfikator, tytuł).
pub fn settings_pages() -> Vec<(String, String)> { PAGES.with(|p| p.borrow().iter().map(|x| (x.0.into(), x.1.into())).collect()) }

/// Ikona działu, która po zaznaczeniu jest jaśniejsza (Qt sam zabarwiłby ją na niebiesko).
fn nav_icon(kind: &str) -> QIcon { let i = glyph_c(kind, "#a8a8a8"); i.addPixmap_Pixmap_Mode(&glyph_c(kind, "#f2f2f2").pixmap_i_i(44, 44), 3 /* QIcon::Selected */); i }

/// Zbudowana strona: identyfikator, widżet, opcje do wyszukiwania.
pub struct Built { id: String, w: QWidget, area: SmoothScroll, opts: Vec<Opt>, /** Tytuł i cały opis każdej opcji, gotowe do szukania. */ hays: Vec<(String, String)> }
class! {
    /// Okno ustawień: lista stron po lewej, strony budowane dopiero przy pierwszym wejściu.
    pub struct SettingsDialog(QDialog) { pub store: Store, pub browser: Br, pub nav: QListWidget, pub stack: QStackedWidget, built: RefCell<Vec<Built>>,
        /** Wyszukiwarka ustawień: pole, wyniki i układ „strony albo wyniki”. */ pub search: QLineEdit, pub found: QListWidget, views: QStackedWidget, empty: QStackedWidget, hits: RefCell<Vec<(String, Opt)>>, building: Cell<bool> }
}
impl SettingsDialog {
    pub fn new(b: &Br) -> SettingsDialog {
        let w = QDialog::new_Widget(b.window()); w.setObjectName(b"settings"); w.setWindowFlag_WindowType_b(Qt::WindowType::FramelessWindowHint, true);
        w.setModal(true); w.resize(&fit_size(940, 640)); w.setMinimumSize(&fit_size_frac(780, 460, 0.8));
        let root = QVBoxLayout::new_Widget(w); root.setContentsMargins(1, 1, 1, 1); root.setSpacing(0);
        let bar = drag_bar(); let bl = QHBoxLayout::new_Widget(bar); bl.setContentsMargins(EDGE, 8, 18, 8); bl.setSpacing(8);
        let lg = QLabel::new(); lg.setPixmap(&logo_pixmap(20)); lg.setFixedSize_i_i(20, 20);
        bl.addWidget(lg); bl.addSpacing(2); bl.addWidget(lbl("Ustawienia", "h1")); bl.addStretch();
        let x = QToolButton::new(); x.setIcon(&glyph("close")); x.setIconSize(&QSize::new_i_i(20, 20)); x.setFixedSize_i_i(32, 32); x.on_clicked(move |_| w.accept());
        bl.addWidget(x); root.addWidget(bar);
        let body = QHBoxLayout::new(); body.setSpacing(0); body.setContentsMargins(0, 0, 0, 0);
        let col = QFrame::new(); col.setObjectName(b"navcol"); col.setFixedWidth(224); let cl = QVBoxLayout::new_Widget(col); cl.setContentsMargins(12, 14, 12, 12); cl.setSpacing(12);
        let search = glass_in("Szukaj ustawień"); search.setClearButtonEnabled(true); search.addAction_Icon_ActionPosition(&glyph_c("search", "#8c8c8c"), QLineEditE::ActionPosition::LeadingPosition); cl.addWidget(search);
        let nav = QListWidget::new(); nav.setObjectName(b"nav"); nav.setIconSize(&QSize::new_i_i(18, 18)); nav.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff); cl.addWidget_Widget_i(nav, 1);
        for (id, title, icon) in PAGES.with(|p| p.borrow().iter().map(|x| (x.0, x.1, x.2)).collect::<Vec<_>>()) { let it = QListWidgetItem::new_Icon_s(&nav_icon(icon), title); it.setData(UserRole, &id.into()); nav.addItem(it); }
        let stack = QStackedWidget::new(); stack.setObjectName(b"clear"); let views = QStackedWidget::new(); views.setObjectName(b"clear"); let results = QWidget::new(); results.setObjectName(b"clear"); let rl = QVBoxLayout::new_Widget(results); rl.setContentsMargins(EDGE, EDGE, EDGE, EDGE);
        let fr = QFrame::new(); fr.setObjectName(b"dlgpanel"); let fl = QVBoxLayout::new_Widget(fr); fl.setContentsMargins(8, 8, 8, 8); let found = row_list(false); let empty = QStackedWidget::new(); empty.setObjectName(b"clear");
        empty.addWidget(found); empty.addWidget(EmptyState::new("search", "Nic nie znaleziono", "Spróbuj innego słowa.").w); fl.addWidget(empty); gutter(&found, &fl, 8); rl.addWidget(fr); views.addWidget(stack); views.addWidget(results);
        body.addWidget(col); body.addWidget_Widget_i(views, 1); root.addLayout_Layout_i(body, 1);
        let me = SettingsDialog::make(w, b.store(), b.clone(), nav, stack, RefCell::default(), search, found, views, empty, RefCell::default(), Cell::new(false));
        nav.on_currentRowChanged(bind!(me, |r| if r >= 0 { me.show_page(&user_data(&me.nav.item(r)).s()) })); nav.setCurrentRow(0); nav.on_itemClicked(bind!(me, |_i| me.search.setText("")));
        search.on_textChanged(bind!(me, |_t| me.find())); found.on_itemClicked(bind!(me, |i| me.open_hit(me.found.row(&i)))); found.on_itemActivated(bind!(me, |i| me.open_hit(me.found.row(&i))));
        // kliknięte pole szukania: brakujące strony powstają po kolei w wolnych chwilach, zanim padnie pierwsza litera
        let o = QObject::new_Object(search); o.set_eventFilter(bind!(me => false, |_o, e| { if e.type_() == 8 /* FocusIn */ { me.build_next(); } false })); search.installEventFilter(o);
        search.set_keyPressEvent(bind!(me, |e| {
            use Qt::Key::{Key_Down, Key_Enter, Key_Return, Key_Up};
            let (k, n) = (e.key(), me.found.count()); let r = me.found.currentRow();
            if k == Key_Return || k == Key_Enter { me.open_hit(r.max(0)); } else if k == Key_Down && n > 0 { me.found.setCurrentRow((r + 1).min(n - 1)); } else if k == Key_Up && n > 0 { me.found.setCurrentRow((r - 1).max(0)); } else { me.search.base_keyPressEvent(e); }
        }));
        w.set_keyPressEvent(bind!(me, |e| if e.key() == Qt::Key::Key_Escape && !me.search.text().is_empty() { me.search.setText(""); me.search.setFocus(); } else { me.w.base_keyPressEvent(e); }));
        shortcut("Ctrl+F", w, move || { search.setFocus(); search.selectAll(); }); animate_window(&w); nav.setFocus(); me
    }
    fn page(&self, id: &str) -> Option<QWidget> {
        if let Some(p) = self.built.borrow().iter().find(|x| x.id == id).map(|x| x.w) { return Some(p); }
        let f = PAGES.with(|p| p.borrow().iter().find(|x| x.0 == id).map(|x| x.3.clone()))?; let (area, opts) = collect_options(|| f(self));
        let w: QWidget = ***area.w; self.stack.addWidget(w); let page = look(PAGES.with(|p| p.borrow().iter().find(|x| x.0 == id).map_or("", |x| x.1)));
        let hays = opts.iter().map(|o| { let t = look(&o.title); let all = format!("{t} {} {page} {}", look(&o.desc), get_attr::<String>(&o.w, "_szukaj").map_or(String::new(), |x| look(&x))); (t, all) }).collect();
        self.built.borrow_mut().push(Built { id: id.into(), w, area, opts, hays }); Some(w)
    }
    /// Otwiera dział; przyjmuje też dawne nazwy stron („sync”, „lock”, „updates”…).
    pub fn show_page(&self, id: &str) {
        let (id, at) = place(id);
        let Some(page) = self.page(id) else { return }; if self.stack.currentWidget().0 != page.0 { page_fade(&self.stack, || self.stack.setCurrentWidget(page)); }   // zmiana wiersza na liście woła to drugi raz
        if let Some(i) = (0..self.nav.count()).find(|i| user_data(&self.nav.item(*i)) == *id) && self.nav.currentRow() != i { self.nav.setCurrentRow(i); }
        if !at.is_empty() { let o = self.built.borrow().iter().find(|b| b.id == id).and_then(|b| b.opts.iter().find(|o| o.title == at).cloned()); if let Some(o) = o { self.reveal(id, o, false); } }
    }
    /// Wyniki dla tekstu z pola; strony, na których jeszcze nikt nie był, powstają po kolei, bez blokowania pisania.
    fn find(&self) {
        let q = look(strip(&self.search.text()));
        self.views.setCurrentIndex(!q.is_empty() as i64); if q.is_empty() { self.hits.borrow_mut().clear(); self.found.clear(); return; }
        let all = split_ws(&q); let words: Vec<&str> = all.iter().map(|w| stem(w)).collect(); let mut hits: Vec<(bool, String, String, Opt)> = vec![]; let all_built = settings_pages().iter().all(|p| self.built.borrow().iter().any(|b| b.id == p.0));
        for typo in [false, true] { if typo && !(hits.is_empty() && all_built) { break; }   // literówki dopiero wtedy, gdy na żadnej stronie nic nie pasuje dokładnie
        let has = |hay: &str| words.iter().zip(&all).all(|(w, full)| hay.contains(w) || typo && luna_base::near(hay, full));
        for (id, page) in settings_pages() {
            let b = self.built.borrow(); let Some(b) = b.iter().find(|b| b.id == id) else { continue };
            for (o, (t, hay)) in b.opts.iter().zip(&b.hays) { if alive(o.w.0) && has(hay) { hits.push((!has(t), id.clone(), page.clone(), o.clone())); } }
        } }
        hits.sort_by_key(|h| h.0); let row = self.found.currentRow(); self.found.clear();   // najpierw trafienia w tytule
        for (_, _, page, o) in &hits { self.found.addItem(row_item(&format!("{page}  ›  {}", o.title), Row { sub: strip(&o.desc), ..Row::default() })); }
        let ready = !self.build_next(); if !hits.is_empty() { self.found.setCurrentRow(row.clamp(0, hits.len() as i64 - 1)); } self.empty.setCurrentIndex((hits.is_empty() && ready) as i64);
        *self.hits.borrow_mut() = hits.into_iter().map(|h| (h.1, h.3)).collect();
    }
    /// Buduje następną brakującą stronę w wolnej chwili (najpierw rysuje się wpisana litera) i odświeża wyniki; false – wszystkie są gotowe.
    fn build_next(&self) -> bool {
        let Some(id) = settings_pages().into_iter().map(|p| p.0).find(|id| !self.built.borrow().iter().any(|b| b.id == *id)) else { return false }; let me = self.clone();
        if !self.building.replace(true) { single_shot(15, bind!(me, | | { me.building.set(false); if !me.search.text().is_empty() { me.page(&id); me.find(); } else if me.search.hasFocus() { me.page(&id); me.build_next(); } })); } true
    }
    /// Otwiera stronę z wynikiem, przewija do opcji i na chwilę ją podświetla.
    fn open_hit(&self, i: i64) {
        let Some((id, o)) = usize::try_from(i).ok().and_then(|i| self.hits.borrow().get(i).cloned()) else { return }; self.search.setText(""); self.show_page(&id); self.reveal(&id, o, true);
    }
    /// Przewija do opcji (rozwija „Więcej opcji”, jeśli tam jest); `mark` – z krótkim podświetleniem.
    fn reveal(&self, id: &str, o: Opt, mark: bool) {
        unfold(&o.w); let (me, id) = (self.clone(), id.to_owned());
        single_shot(0, bind!(me, | | {
            if !alive(o.w.0) { return; } let area = me.built.borrow().iter().find(|b| b.id == id).map(|b| b.area.clone()); let Some(a) = area else { return };
            let inner = a.w.widget(); inner.layout().activate(); let y = o.w.mapTo(inner, &QPoint::new_i_i(0, 0)).y(); a.w.vbar().setValue(y - if mark { (a.w.height() - o.w.height()).max(0) / 3 } else { 60 }); if mark { flash(&o.w); }
        }));
    }
    pub fn exec(&self) -> bool { let ok = self.w.exec() == QDialogE::DialogCode::Accepted; self.w.deleteLater(); ok }
}
/// `open_settings(strona)`: otwiera okno ustawień i czeka na zamknięcie.
pub fn open_settings(b: &Br, page: Option<&str>) { let d = SettingsDialog::new(b); if let Some(p) = page { d.show_page(p); } d.exec(); }
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn slowa() { for (a, b) in [("haslo", "hasl"), ("karty", "kart"), ("tlo", "tlo"), ("kopia", "kop"), ("ksiezyca", "ksiezyc"), ("aeiou", "aeiou")] { assert_eq!(stem(a), b); } }
    #[test] fn dawne_strony() { let ids: Vec<_> = settings_pages().into_iter().map(|p| p.0).collect(); for x in ["", "features", "tabs", "privacy", "passwords", "lock", "sync", "devices", "look", "keys", "updates", "general", "search", "extras", "ai", "about"] { assert!(ids.iter().any(|i| i == place(x).0), "{x}"); } }
}
