//! `LunaPage`: strona z kanałem zwrotnym z naszych skryptów (hasła, token DuckDuckGo) przez komunikaty konsoli z kluczem sesji.
//! Pilnuje też ciemnego trybu: włączony w silniku przed wczytaniem strony (wyjątki dla wybranych domen).
use crate::*;
use luna_base::{host_of, json_loads, log_error, py_to_float, strip};
use luna_core::{qt::*, *};
use luna_secure::vault;
use luna_ui::luna_confirm;
use std::{cell::{Cell, RefCell}, rc::Rc, time::Instant};
use {QWebEngineLoadingInfoE as Li, QWebEnginePageE::WebAction, QWebEngineSettingsE::WebAttribute as A};

/// Nieudane wczytanie, którego strona błędu jest teraz na karcie.
pub struct PageError { pub url: QUrl, pub code: i64, pub text: String, pub cert: bool }
class! {
    pub struct LunaPage(QWebEnginePage) {
        /// Dane wysłane formularzem logowania: {"u": login, "p": hasło, "n": ile pól haseł, "origin": pochodzenie}.
        pub pw_captured: Signal<Dict>,
        /// Karta, adres albo formularz wysłany na stronie ({"k": "card"|"addr"|"form", …}) i wejście w pole do wypełnienia ({"k": "focus", …});
        /// zawsze z "origin". Zawiera numer karty – nie zapisywać do dziennika.
        pub form_event: Signal<Dict>,
        /// Ratunek tekstu: {"k": "put"|"gone"|"sent", "key": pole, "label", "text"}.
        pub draft_event: Signal<Dict>,
        /// Strona zaczęła (true) albo skończyła używać mikrofonu.
        pub call_event: Signal<bool>,
        /// Wiadomości nowszych funkcji: {"k": rodzaj, …}.
        pub extra_event: Signal<Dict>,
        /// Tryb czytania: {"state": "on"|"off"|"none", "prefs": {…}}.
        pub reader_state: Signal<Dict>,
        /// YouTube: pominięty fragment sponsorowany {"c": kategoria, "d": sekundy}.
        pub sb_skipped: Signal<Dict>,
        /// Shift+klik na linku → podgląd w okienku.
        pub peek_requested: Signal<String>,
        err: RefCell<Option<Rc<PageError>>>,
        /// Okienka alert/confirm/prompt pod rząd, kiedy zamknięto ostatnie, czy zablokowane.
        dlg: Cell<(i64, Option<Instant>, bool)>,
    }
}
/// Nazwa stanu zakończenia procesu strony (do dziennika błędów).
fn status_name(s: i64) -> &'static str { match s { 0 => "NormalTerminationStatus", 1 => "AbnormalTerminationStatus", 2 => "CrashedTerminationStatus", _ => "KilledTerminationStatus" } }

impl LunaPage {
    pub fn new(profile: &QWebEngineProfile, parent: impl Ptr<QObject>) -> LunaPage {
        let w = new_page(profile, parent); track(&w);
        let me = LunaPage::make(w, Signal::new(), Signal::new(), Signal::new(), Signal::new(), Signal::new(), Signal::new(), Signal::new(), Signal::new(), RefCell::new(None), Cell::new((0, None, false))); register_page(&me);
        on_dialog(&w, bind!(me => false, |closed| me.dialog(closed)));
        w.on_fullScreenRequested(bind!(me, |r| fullscreen_requested(&me, &r)));
        w.on_loadingChanged(bind!(me, |i| me.loading_changed(&i)));
        on_render_gone(&w, bind!(me, |s, c| me.render_gone(s, c)));
        w.on_permissionRequested(bind!(me, |p| ask_permission(&me.w, &p)));
        w.on_desktopMediaRequested(bind!(me, |r| choose_screen(&me.w, &r)));
        w.set_acceptNavigationRequest(bind!(me => false, |u, t, main| me.accept_navigation(&u, t, main)));
        w.set_javaScriptConsoleMessage(bind!(me, |lvl, msg, line, src| me.console(lvl, &msg, line, &src)));
        me
    }
    /// Błąd, którego strona jest teraz pokazana.
    pub fn error(&self) -> Option<Rc<PageError>> { self.err.borrow().clone() }
    /// Ciemny tryb dla adresu (None – obecny); działa od razu, bez przeładowania.
    pub fn apply_dark(&self, url: Option<&str>) { let u = url.map(str::to_owned).unwrap_or_else(|| self.w.url().toString()); self.w.settings().setAttribute(A::ForceDarkMode, dark_for(&u)); }

    /// Nieudane wczytanie (brak sieci, DNS, odmowa, limit czasu, certyfikat) → strona błędu Luny zamiast silnika.
    fn loading_changed(&self, i: &QWebEngineLoadingInfo) {
        let st = i.status();
        if st == Li::LoadStatus::LoadStartedStatus { let old = self.err.take(); drop(old); let d = self.dlg.get(); self.dlg.set((d.0, d.1, false)); return; }
        if st != Li::LoadStatus::LoadFailedStatus || !i.isErrorPage() || i.isDownload() || i.errorCode() == -3 { return; }   // -3: przerwane (Stop, nowa nawigacja) – bez komunikatu
        let e = Rc::new(PageError { url: i.url(), code: i.errorCode(), text: i.errorString(), cert: i.errorDomain() == Li::ErrorDomain::CertificateErrorDomain });
        let old = self.err.replace(Some(e.clone())); drop(old); self.show_error(e, 0);
    }
    fn show_error(&self, e: Rc<PageError>, tries: i64) {
        if !self.error().is_some_and(|x| Rc::ptr_eq(&x, &e)) { return; }
        let (me, e2) = (self.clone(), e.clone());
        self.w.runJavaScript_s_cb(&error_page_js(&PW_KEY, &e.url.toString(), e.code, &e.text, e.cert), bind!(me, |r| if r != "ok" && tries < 5 {   // strona błędu silnika jeszcze się nie pokazała
            let e = e2.clone(); single_shot(120, bind!(me, | | me.show_error(e.clone(), tries + 1)));
        }));
    }
    /// Strona zalewająca okienkami (alert w pętli) nie może uwięzić użytkownika: po 5 okienkach pod rząd (przerwa poniżej 2 s) Luna
    /// proponuje zablokowanie kolejnych do następnego wczytania strony. Wołane przed okienkiem (true = pokaż) i po jego zamknięciu.
    fn dialog(&self, closed: bool) -> bool {
        let (n, last, off) = self.dlg.get(); if closed { self.dlg.set((n, Some(Instant::now()), off)); return true; } if off { return false; }
        let mut n = if last.is_some_and(|t| t.elapsed().as_secs_f64() < 2.0) { n + 1 } else { 1 };
        if n > 5 {
            let v = QWebEngineView::forPage(self.w); let win = if v.is_null() { QWidget(std::ptr::null_mut()) } else { v.window() }; n = 0;
            if luna_confirm(win, "Okienka strony", &format!("Strona {} otwiera okienko za okienkiem. Zablokować kolejne do następnego wczytania?", host_of(&self.w.url().toString())), "Zablokuj okienka", "shield") { self.dlg.set((0, None, true)); return false; }
        }
        self.dlg.set((n, last, off)); true
    }
    fn error_action(&self, what: &str) {
        let Some(e) = self.error() else { return }; if !url_eq(&self.w.url(), &e.url) { return; }
        match what { "retry" => self.w.triggerAction(WebAction::Reload), "back" => page_go_back_or_home(&self.w), _ => {} }
    }
    /// Proces strony zakończył się awarią (albo zabił go system) → zasłona „Ta strona przestała działać”.
    /// Zwykłe zakończenie (np. uśpienie karty) pomijamy.
    fn render_gone(&self, status: i64, code: i64) {
        if status == QWebEnginePageE::RenderProcessTerminationStatus::NormalTerminationStatus || QCoreApplication::closingDown() { return; }
        let host = if self.w.profile().isOffTheRecord() { "okno prywatne".into() } else { Some(self.w.url().host()).filter(|h| !h.is_empty()).unwrap_or_else(|| "?".into()) };
        log_error(&format!("Proces strony zakończył się nieoczekiwanie ({}, kod {code}) – {host}", status_name(status)));
        let v = QWebEngineView::forPage(self.w); if !v.is_null() { let p = self.w; single_shot(0, move || CrashCover::show_on(&v, &p)); }
    }
    fn accept_navigation(&self, url: &QUrl, kind: i64, main: bool) -> bool {
        if main { self.apply_dark(Some(&url.toString())); }
        if let Some(s) = shield() { s.prepare(&self.w, url, main); }   // skrypty blokady dla hosta – przed załadowaniem dokumentu (też nawigacje z service workera)
        if main { yt_autoplay(&self.w, url); }   // autoodtwarzanie YouTube – ustawione przed wczytaniem dokumentu (później nie działa)
        self.w.base_acceptNavigationRequest(url, kind, main)
    }
    fn console(&self, level: i64, msg: &str, line: i64, src: &str) {
        let Some(body) = msg.strip_prefix(PW_KEY.as_str()) else { self.w.base_javaScriptConsoleMessage(level, msg, line, src); return };
        let me = self.clone(); let json = |s: &str| json_loads(s).and_then(|v| v.dict());
        if let Some(x) = body.strip_prefix("err:") { let x = strip(x).to_owned(); single_shot(0, bind!(me, | | me.error_action(&x))); }   // przyciski strony błędu Luny
        else if let Some(x) = body.strip_prefix("reader:") { if let Some(d) = json(x) { self.reader_state.emit(d); } }
        else if let Some(x) = body.strip_prefix("peek:") { let u = strip(x); if u.starts_with("http://") || u.starts_with("https://") { self.peek_requested.emit(u.into()); } }
        else if let Some(x) = body.strip_prefix("form:") { if let Some(d) = json(x) { d.set("origin", origin_of(&self.w.url().toString())); self.form_event.emit(d); } }
        else if let Some(x) = body.strip_prefix("draft:") { if let Some(d) = json(x) { self.draft_event.emit(d); } }
        else if let Some(x) = body.strip_prefix("call:") { self.call_event.emit(strip(x) == "1"); }
        else if let Some(x) = body.strip_prefix("x:") { if let Some(d) = json(x) { self.extra_event.emit(d); } }
        else if let Some(x) = body.strip_prefix("sb:") { if let Some(d) = json(x) { self.sb_skipped.emit(d); } }
        else if let Some(x) = body.strip_prefix("scroll:") {   // wspólne przewijanie stron podziału ekranu
            let Some(r) = py_to_float(&x.into()) else { return };
            if let Some(v) = WebView::from_qt(QWebEngineView::forPage(self.w).0) && let Some(o) = v.owner() { o.sync_scroll_from(&v, r); }
        }
        else if let Some(x) = body.strip_prefix("ddg:") { if self.w.url().host().ends_with("duckduckgo.com") && let Some(v) = vault() { v.set_ddg_token(strip(x)); } }
        else if let Some(d) = json(body) { d.set("origin", origin_of(&self.w.url().toString())); self.pw_captured.emit(d); }
    }
}
/// Widok, na którym jest strona, jako widok Luny.
pub fn view_of(page: &QWebEnginePage) -> Option<WebView> { WebView::from_qt(QWebEngineView::forPage(page).0) }
