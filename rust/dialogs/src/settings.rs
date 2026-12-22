//! Okno ustawień i rejestr stron. Strony z innych pakietów (aktualizacje, synchronizacja, urządzenia) dokłada `settings_page`.
use crate::{hooks::*, pages, passwords, privacy};
use luna_base::{Store, fit_size, fit_size_frac, txt};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::RefCell, rc::Rc};
use Qt::ItemDataRole::UserRole;

/// Funkcja budująca stronę: treść (`page_box`) w przewijanym polu (`scroll_page`).
pub type PageFn = Rc<dyn Fn(&SettingsDialog) -> SmoothScroll>;
type Page = (String, String, PageFn);
thread_local! { static PAGES: RefCell<Vec<Page>> = RefCell::new(built_in()); }
fn built_in() -> Vec<Page> {
    let f = |id: &str, t: &str, f: fn(&SettingsDialog) -> SmoothScroll| -> Page { (id.into(), t.into(), Rc::new(f)) };
    let mut v = vec![f("features", "Funkcje", pages::page_features), f("look", "Wygląd", pages::page_look), f("keys", "Skróty", pages::page_keys), f("tabs", "Karty i przestrzenie", pages::page_tabs),
        f("privacy", "Prywatność", privacy::page_privacy), f("passwords", "Hasła i aliasy", passwords::page_passwords)];
    sort(&mut v); v
}
fn sort(v: &mut [Page]) { let o = txt::_ORDER().l().strs(); v.sort_by_key(|p| o.iter().position(|x| *x == p.0).unwrap_or(o.len())); }
/// Dodaje stronę ustawień (albo zastępuje stronę o tym samym identyfikatorze). Kolejność ustala `txt::_ORDER`; nieznane trafiają na koniec.
pub fn settings_page(id: &str, title: &str, f: impl Fn(&SettingsDialog) -> SmoothScroll + 'static) {
    PAGES.with(|p| { let mut p = p.borrow_mut(); p.retain(|x| x.0 != id); p.push((id.into(), title.into(), Rc::new(f))); sort(&mut p); });
}
/// Zarejestrowane strony po kolei: (identyfikator, tytuł).
pub fn settings_pages() -> Vec<(String, String)> { PAGES.with(|p| p.borrow().iter().map(|x| (x.0.clone(), x.1.clone())).collect()) }

class! {
    /// Okno ustawień: lista stron po lewej, strony budowane dopiero przy pierwszym wejściu.
    pub struct SettingsDialog(QDialog) { pub store: Store, pub browser: Br, pub nav: QListWidget, pub stack: QStackedWidget, built: RefCell<Vec<(String, QWidget)>> }
}
impl SettingsDialog {
    pub fn new(b: &Br) -> SettingsDialog {
        let w = QDialog::new_Widget(b.window()); w.setObjectName(b"settings"); w.setWindowFlag_WindowType_b(Qt::WindowType::FramelessWindowHint, true);
        w.setModal(true); w.resize(&fit_size(940, 640)); w.setMinimumSize(&fit_size_frac(660, 460, 0.8));
        let root = QVBoxLayout::new_Widget(w); root.setContentsMargins(1, 1, 1, 1); root.setSpacing(0);
        let bar = drag_bar(); let bl = QHBoxLayout::new_Widget(bar); bl.setContentsMargins(18, 8, 8, 8);
        let lg = QLabel::new(); lg.setPixmap(&logo_pixmap(20)); lg.setFixedSize_i_i(20, 20);
        bl.addWidget(lg); bl.addSpacing(6); bl.addWidget(lbl("Ustawienia", "h1")); bl.addStretch();
        let x = QToolButton::new(); x.setIcon(&glyph("close")); x.setIconSize(&QSize::new_i_i(22, 22)); x.setFixedSize_i_i(32, 32); x.on_clicked(move |_| w.accept());
        bl.addWidget(x); root.addWidget(bar);
        let body = QHBoxLayout::new(); body.setSpacing(0); body.setContentsMargins(0, 0, 0, 0);
        let nav = QListWidget::new(); nav.setObjectName(b"nav"); nav.setFixedWidth(190);
        for (id, title) in settings_pages() { let it = QListWidgetItem::new_s(&title); it.setData(UserRole, &id.into()); nav.addItem(it); }
        let stack = QStackedWidget::new(); stack.setObjectName(b"clear"); body.addWidget(nav); body.addWidget_Widget_i(stack, 1); root.addLayout_Layout_i(body, 1);
        let me = SettingsDialog::make(w, b.store(), b.clone(), nav, stack, RefCell::default());
        nav.on_currentRowChanged(bind!(me, |r| if r >= 0 { me.show_page(&crate::kit::user_data(&me.nav.item(r)).s()) })); nav.setCurrentRow(0); me
    }
    pub fn show_page(&self, id: &str) {
        let find = || self.built.borrow().iter().find(|x| x.0 == id).map(|x| x.1);
        let page = match find() { Some(p) => p, None => {
            let Some(f) = PAGES.with(|p| p.borrow().iter().find(|x| x.0 == id).map(|x| x.2.clone())) else { return };
            let p: QWidget = ***f(self).w; self.built.borrow_mut().push((id.into(), p)); self.stack.addWidget(p); p
        } };
        self.stack.setCurrentWidget(page);
        if let Some(i) = (0..self.nav.count()).find(|i| crate::kit::user_data(&self.nav.item(*i)) == *id) && self.nav.currentRow() != i { self.nav.setCurrentRow(i); }
    }
    pub fn exec(&self) -> bool { let ok = self.w.exec() == QDialogE::DialogCode::Accepted; self.w.deleteLater(); ok }
}
/// `open_settings(strona)`: otwiera okno ustawień i czeka na zamknięcie.
pub fn open_settings(b: &Br, page: Option<&str>) { let d = SettingsDialog::new(b); if let Some(p) = page { d.show_page(p); } d.exec(); }
