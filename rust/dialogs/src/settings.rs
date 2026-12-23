//! Okno ustawień i rejestr stron. Strony z innych pakietów (aktualizacje, synchronizacja, urządzenia) dokłada `settings_page`.
use crate::{hooks::*, kit::{fold, glass_in, user_data}, pages, passwords, privacy};
use luna_base::{Store, fit_size, fit_size_frac, split_ws, strip, txt};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};
use Qt::ItemDataRole::UserRole;

/// Funkcja budująca stronę: treść (`page_box`) w przewijanym polu (`scroll_page`).
pub type PageFn = Rc<dyn Fn(&SettingsDialog) -> SmoothScroll>;
type Page = (String, String, PageFn);
thread_local! { static PAGES: RefCell<Vec<Page>> = RefCell::new(built_in()); }
fn built_in() -> Vec<Page> {
    let f = |id: &str, t: &str, f: fn(&SettingsDialog) -> SmoothScroll| -> Page { (id.into(), t.into(), Rc::new(f)) };
    let mut v = vec![f("features", "Funkcje", pages::page_features), f("look", "Wygląd", pages::page_look), f("keys", "Skróty", pages::page_keys), f("tabs", "Karty i przestrzenie", pages::page_tabs),
        f("privacy", "Prywatność", privacy::page_privacy), f("passwords", "Hasła i aliasy", passwords::page_passwords), f("lock", "Blokada", crate::lockpage::page_lock)];
    sort(&mut v); v
}
fn sort(v: &mut [Page]) { let o = txt::_ORDER().l().strs(); v.sort_by_key(|p| o.iter().position(|x| *x == p.0).unwrap_or(o.len())); }
/// Dodaje stronę ustawień (albo zastępuje stronę o tym samym identyfikatorze). Kolejność ustala `txt::_ORDER`; nieznane trafiają na koniec.
pub fn settings_page(id: &str, title: &str, f: impl Fn(&SettingsDialog) -> SmoothScroll + 'static) {
    PAGES.with(|p| { let mut p = p.borrow_mut(); p.retain(|x| x.0 != id); p.push((id.into(), title.into(), Rc::new(f))); sort(&mut p); });
}
/// Zarejestrowane strony po kolei: (identyfikator, tytuł).
pub fn settings_pages() -> Vec<(String, String)> { PAGES.with(|p| p.borrow().iter().map(|x| (x.0.clone(), x.1.clone())).collect()) }

/// Zbudowana strona: identyfikator, widżet, opcje do wyszukiwania.
pub struct Built { id: String, w: QWidget, area: SmoothScroll, opts: Vec<Opt> }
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
        bl.addWidget(lg); bl.addSpacing(2); bl.addWidget(lbl("Ustawienia", "h1")); bl.addStretch(); let search = glass_in("Szukaj w ustawieniach…"); search.setClearButtonEnabled(true); search.setFixedWidth(280); bl.addWidget(search);
        let x = QToolButton::new(); x.setIcon(&glyph("close")); x.setIconSize(&QSize::new_i_i(20, 20)); x.setFixedSize_i_i(32, 32); x.on_clicked(move |_| w.accept());
        bl.addWidget(x); root.addWidget(bar);
        let body = QHBoxLayout::new(); body.setSpacing(0); body.setContentsMargins(0, 0, 0, 0);
        let nav = QListWidget::new(); nav.setObjectName(b"nav"); nav.setFixedWidth(190);
        for (id, title) in settings_pages() { let it = QListWidgetItem::new_s(&title); it.setData(UserRole, &id.into()); nav.addItem(it); }
        let stack = QStackedWidget::new(); stack.setObjectName(b"clear"); let views = QStackedWidget::new(); views.setObjectName(b"clear"); let results = QWidget::new(); results.setObjectName(b"clear"); let rl = QVBoxLayout::new_Widget(results); rl.setContentsMargins(EDGE, EDGE, EDGE, EDGE);
        let fr = QFrame::new(); fr.setObjectName(b"dlgpanel"); let fl = QVBoxLayout::new_Widget(fr); fl.setContentsMargins(8, 8, 8, 8); let found = row_list(false); let empty = QStackedWidget::new(); empty.setObjectName(b"clear");
        empty.addWidget(found); empty.addWidget(EmptyState::new("search", "Nic nie znaleziono", "Spróbuj innego słowa.").w); fl.addWidget(empty); gutter(&found, &fl, 8); rl.addWidget(fr); views.addWidget(stack); views.addWidget(results);
        body.addWidget(nav); body.addWidget_Widget_i(views, 1); root.addLayout_Layout_i(body, 1);
        let me = SettingsDialog::make(w, b.store(), b.clone(), nav, stack, RefCell::default(), search, found, views, empty, RefCell::default(), Cell::new(false));
        nav.on_currentRowChanged(bind!(me, |r| if r >= 0 { me.show_page(&user_data(&me.nav.item(r)).s()) })); nav.setCurrentRow(0); nav.on_itemClicked(bind!(me, |_i| me.search.setText("")));
        search.on_textChanged(bind!(me, |_t| me.find())); found.on_itemClicked(bind!(me, |i| me.open_hit(me.found.row(&i)))); found.on_itemActivated(bind!(me, |i| me.open_hit(me.found.row(&i))));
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
        let f = PAGES.with(|p| p.borrow().iter().find(|x| x.0 == id).map(|x| x.2.clone()))?; let (area, opts) = collect_options(|| f(self));
        let w: QWidget = ***area.w; self.stack.addWidget(w); self.built.borrow_mut().push(Built { id: id.into(), w, area, opts }); Some(w)
    }
    pub fn show_page(&self, id: &str) {
        let Some(page) = self.page(id) else { return }; if self.stack.currentWidget().0 != page.0 { page_fade(&self.stack, || self.stack.setCurrentWidget(page)); }   // zmiana wiersza na liście woła to drugi raz
        if let Some(i) = (0..self.nav.count()).find(|i| user_data(&self.nav.item(*i)) == *id) && self.nav.currentRow() != i { self.nav.setCurrentRow(i); }
    }
    /// Wyniki dla tekstu z pola; strony, na których jeszcze nikt nie był, powstają po kolei, bez blokowania pisania.
    fn find(&self) {
        let text = self.search.text(); let fold = |s: &str| fold(s).replace(" + ", "+"); let q = fold(strip(&text));   // „Ctrl+T” znajduje też „Ctrl + T”
        self.views.setCurrentIndex(!q.is_empty() as i64); if q.is_empty() { self.hits.borrow_mut().clear(); self.found.clear(); return; }
        let words = split_ws(&q); let mut hits: Vec<(bool, String, String, Opt)> = vec![];
        for (id, page) in settings_pages() {
            let b = self.built.borrow(); let Some(b) = b.iter().find(|b| b.id == id) else { continue };
            for o in &b.opts { if !alive(o.w.0) { continue; } let t = fold(&o.title); let all = format!("{t} {} {}", fold(&o.desc), fold(&page)); if words.iter().all(|w| all.contains(w)) { hits.push((!words.iter().all(|w| t.contains(w)), id.clone(), page.clone(), o.clone())); } }
        }
        hits.sort_by_key(|h| h.0); let row = self.found.currentRow(); self.found.clear();   // najpierw trafienia w tytule
        for (_, _, page, o) in &hits { self.found.addItem(row_item(&format!("{page}  ›  {}", o.title), Row { sub: strip(&o.desc), ..Row::default() })); }
        let ready = !self.build_next(); if !hits.is_empty() { self.found.setCurrentRow(row.clamp(0, hits.len() as i64 - 1)); } self.empty.setCurrentIndex((hits.is_empty() && ready) as i64);
        *self.hits.borrow_mut() = hits.into_iter().map(|h| (h.1, h.3)).collect();
    }
    /// Buduje następną brakującą stronę w wolnej chwili i odświeża wyniki; false – wszystkie są gotowe.
    fn build_next(&self) -> bool {
        let Some(id) = settings_pages().into_iter().map(|p| p.0).find(|id| !self.built.borrow().iter().any(|b| b.id == *id)) else { return false }; let me = self.clone();
        if !self.building.replace(true) { single_shot(0, bind!(me, | | { me.building.set(false); if !me.search.text().is_empty() { me.page(&id); me.find(); } })); } true
    }
    /// Otwiera stronę z wynikiem, przewija do opcji i na chwilę ją podświetla.
    fn open_hit(&self, i: i64) {
        let Some((id, o)) = usize::try_from(i).ok().and_then(|i| self.hits.borrow().get(i).cloned()) else { return }; self.search.setText(""); self.show_page(&id); let me = self.clone();
        single_shot(0, bind!(me, | | {
            if !alive(o.w.0) { return; } let area = me.built.borrow().iter().find(|b| b.id == id).map(|b| b.area.clone()); let Some(a) = area else { return };
            let inner = a.w.widget(); let y = o.w.mapTo(inner, &QPoint::new_i_i(0, 0)).y(); a.w.vbar().setValue(y - (a.w.height() - o.w.height()).max(0) / 3); flash(&o.w);
        }));
    }
    pub fn exec(&self) -> bool { let ok = self.w.exec() == QDialogE::DialogCode::Accepted; self.w.deleteLater(); ok }
}
/// `open_settings(strona)`: otwiera okno ustawień i czeka na zamknięcie.
pub fn open_settings(b: &Br, page: Option<&str>) { let d = SettingsDialog::new(b); if let Some(p) = page { d.show_page(p); } d.exec(); }
