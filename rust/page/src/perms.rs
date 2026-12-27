//! Uprawnienia stron, wybór ekranu do udostępnienia, powiadomienia stron.
use crate::*;
use luna_base::txt;
use luna_core::{qt::*, *};
use luna_ui::{app_icon, btn, primary, switch_row, DlgOpts, LunaDialog};
use std::{cell::{Cell, RefCell}, rc::Rc};
use QMessageBoxE::ButtonRole::{AcceptRole, RejectRole};

/// Nazwy `QWebEnginePermission::PermissionType` w kolejności wartości.
const KINDS: [&str; 11] = ["Unsupported", "MediaAudioCapture", "MediaVideoCapture", "MediaAudioVideoCapture", "DesktopVideoCapture", "DesktopAudioVideoCapture", "MouseLock", "Notifications", "Geolocation", "ClipboardReadWrite", "LocalFontsAccess"];
/// „prosi o dostęp do …”
pub fn perm_name(kind: i64) -> String { txt::PERM_TEXT().get(KINDS.get(kind as usize).copied().unwrap_or("")).s_or("dodatkowych uprawnień") }
/// Prośba strony o uprawnienie: pasek „Zezwolić?” w oknie Luny (albo okienko, gdy to wyskakujące okno).
/// Decyzja zapamiętywana przez silnik dla tej witryny (profil na dysku); lista i cofanie w Ustawienia → Prywatność.
pub fn ask_permission(page: &QWebEnginePage, perm: &QWebEnginePermission) {
    let perm = perm.clone();   // kopia: obiekt z sygnału żyje tylko do końca tego wywołania
    if perm.permissionType() == 0 { perm.deny(); return; }
    let o = perm.origin(); let host = Some(o.host()).filter(|h| !h.is_empty()).unwrap_or_else(|| o.toString());
    let text = format!("{host} prosi o dostęp do {}.", perm_name(perm.permissionType()));
    let v = QWebEngineView::forPage(page); let win = if v.is_null() { QWidget::null() } else { v.window() };
    let notice = page_hooks(|h| h.notice.borrow().clone()).filter(|_| !win.is_null()).and_then(|f| f(&win));
    if let Some(n) = notice {
        win.raise_(); let (a, b) = (perm.clone(), perm);
        n.ask(&text, vec![("Zezwól".into(), Some(Rc::new(move || a.grant())), true), ("Blokuj".into(), Some(Rc::new(move || b.deny())), false)], "shield"); return;
    }
    let (mb, ok) = permission_box(&win, &text); mb.exec();
    if mb.clickedButton().0 == ok.0 { perm.grant() } else { perm.deny() }
    mb.deleteLater();
}
/// Okienko pytania o uprawnienie i jego przycisk „Zezwól”.
pub fn permission_box(win: &QWidget, text: &str) -> (QMessageBox, QPushButton) {
    let mb = QMessageBox::new_Widget(*win); mb.setWindowTitle("Luna – uprawnienia"); mb.setText(text);
    let ok = mb.addButton_s_ButtonRole("Zezwól", AcceptRole); mb.addButton_s_ButtonRole("Blokuj", RejectRole); (mb, ok)
}
/// Udostępnianie ekranu (np. w Google Meet): wybór całego ekranu albo jednego okna.
pub fn choose_screen(page: &QWebEnginePage, req: &QWebEngineDesktopMediaRequest) {
    let v = QWebEngineView::forPage(page); let win = if v.is_null() { QWidget::null() } else { v.window() };
    let (d, l, veil) = screen_dialog(&win, &page.url().host(), &media_rows(req, false), &media_rows(req, true));
    let pick = (d.exec() == 1).then(|| l.currentItem()).filter(|i| !i.is_null()).map(|i| V::from(i.data(Qt::ItemDataRole::UserRole)));
    match pick { Some(p) => { if veil.get() && let Some(f) = page_hooks(|h| h.curtain.borrow().clone()) { f(page); } media_select(req, p.at(0) == "window", p.at(1).i()) } None => req.cancel() }
    d.deleteLater();
}
/// Okno wyboru ekranu albo okna; w `UserRole` wierszy: ["screen"|"window", numer]. Trzecia wartość: stan przełącznika Kurtyny.
pub fn screen_dialog(win: &QWidget, host: &str, screens: &[String], windows: &[String]) -> (QDialog, QListWidget, Rc<Cell<bool>>) {
    let ld = LunaDialog::new(*win, "Udostępnij ekran", "external", DlgOpts { size: (520, 500), subtitle: &format!("{host} chce zobaczyć Twój ekran. Wybierz, co udostępnić:"), ..DlgOpts::default() }); let d = ld.w; let lay = ld.body;
    let l = QListWidget::new(); l.setObjectName(b"wlist"); l.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff); l.viewport().setAutoFillBackground(false); lay.addWidget_Widget_i(l, 1);
    for (kind, label, rows) in [("screen", "Cały ekran: ", screens), ("window", "Okno: ", windows)] {
        for (r, name) in rows.iter().enumerate() { let it = QListWidgetItem::new_s(&format!("{label}{name}")); it.setData(Qt::ItemDataRole::UserRole, &json!([kind, r])); l.addItem(it); }
    }
    if l.count() > 0 { l.setCurrentRow(0); }
    let veil = Rc::new(Cell::new(luna_base::feature_on("curtain") && !luna_base::curtain_down())); if veil.get() { let v = veil.clone(); lay.addWidget(switch_row("Kurtyna", "Schowa pozostałe karty, powiadomienia i podpowiedzi z historii.", true, move |on| v.set(on))); }
    ld.footer(vec![], vec![btn("Anuluj", move || d.reject()), primary("Udostępnij", move || d.accept())]); l.on_itemDoubleClicked(move |_| d.accept()); (d, l, veil)
}

class! {
    /// Powiadomienia stron (Notification API) jako dymki systemu Windows; kliknięcie pokazuje kartę strony.
    pub struct SiteNotifications(QObject) { tray: QSystemTrayIcon, last: Cell<QWebEngineNotification>, nr: Cell<u64>, cb: RefCell<Option<Rc<dyn Fn()>>> }
}
thread_local! { static INST: RefCell<W<SiteNotifications>> = RefCell::new(W::none()); }
impl SiteNotifications {
    fn inst() -> SiteNotifications {
        if let Some(s) = INST.with(|i| i.borrow().up()) { return s; }
        let w = QObject::new_Object(app()); let tray = QSystemTrayIcon::new_Icon_Object(&app_icon(), w); tray.setToolTip("Luna");
        let me = SiteNotifications::make(w, tray, Cell::new(QWebEngineNotification::null()), Cell::new(0), RefCell::new(None)); tray.on_messageClicked(bind!(me, | | me.clicked()));
        INST.with(|i| *i.borrow_mut() = me.weak()); me
    }
    fn set(&self, n: QWebEngineNotification, cb: Option<Rc<dyn Fn()>>) {
        let (old, nr) = (self.last.replace(n), self.nr.replace(if n.is_null() { 0 } else { serial(n.0) })); if !old.is_null() && old.0 != n.0 && alive(old.0) && serial(old.0) == nr { old.deleteLater(); }
        let old = self.cb.replace(cb); drop(old); if !self.tray.isVisible() { self.tray.show(); }
    }
    /// Dymek systemu od samej Luny (np. koniec pobierania); kliknięcie wywołuje `on_click`.
    pub fn toast(title: &str, text: &str, on_click: Option<Rc<dyn Fn()>>) { let s = Self::inst(); let (title, text) = if luna_base::screen_locked() || luna_base::curtain_down() { ("Luna", title) } else { (title, text) };   // zablokowana Luna nie pokazuje treści
        s.set(QWebEngineNotification::null(), on_click); s.tray.showMessage_s_s_Icon_i(title, text, &app_icon(), 6000); }
    /// Powiadomienie strony (podpięte do każdego profilu).
    pub fn present(n: QWebEngineNotification) {
        if held_by_focus() { n.deleteLater(); return; }   // tryb skupienia: powiadomienia stron czekają (strona i tak pokaże je u siebie)
        let s = Self::inst(); s.set(n, None); let host = n.origin().host(); let t = n.title();
        let m = n.message() + &if host.is_empty() { String::new() } else { format!("\n{host}") };
        if luna_base::screen_locked() { s.tray.showMessage_s_s_Icon_i("Luna", "Nowe powiadomienie – odblokuj Lunę, żeby je przeczytać.", &app_icon(), 8000); } else { s.tray.showMessage_s_s_Icon_i(if t.is_empty() { &host } else { &t }, &m, &app_icon(), 8000); } n.show();
    }
    fn clicked(&self) { let cb = self.cb.borrow().clone(); if let Some(f) = cb { f() } else { self.last.get().click() } }
}
