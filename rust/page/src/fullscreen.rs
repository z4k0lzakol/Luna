//! Pełny ekran na prośbę strony (np. przycisk w odtwarzaczu YouTube).
use crate::*;
use luna_base::cur_screen;
use luna_core::{qt::*, *};
use luna_ui::{app_icon, subclass};
use std::cell::{Cell, RefCell};
use QWebEnginePageE::WebAction::ExitFullScreen;

thread_local! { static ALL: RefCell<Vec<(P, W<FullScreenWindow>)>> = const { RefCell::new(vec![]) }; }   // strona → okno (PAGE_FULLSCREEN)
/// `PAGE_FULLSCREEN.get(page)`
pub fn fullscreen_of(page: &QWebEnginePage) -> Option<FullScreenWindow> { ALL.with(|a| a.borrow().iter().find(|x| x.0 == page.0).and_then(|x| x.1.up())) }
pub(crate) fn close_fullscreens() { let v: Vec<_> = ALL.with(|a| a.borrow().iter().filter_map(|x| x.1.up()).collect()); for f in v { f.restore(); } }

/// Pokazuje stronę widoku na całym ekranie.
pub fn open_fullscreen(page: &QWebEnginePage, view: &QWebEngineView) -> FullScreenWindow { let f = FullScreenWindow::new(page, view); ALL.with(|a| a.borrow_mut().push((page.0, f.weak()))); f }

pub(crate) fn fullscreen_requested(page: &LunaPage, req: &QWebEngineFullScreenRequest) {
    let fs = fullscreen_of(&page.w);
    if req.toggleOn() {
        let v = QWebEngineView::forPage(page.w);
        if v.is_null() { req.reject(); return; }
        req.accept(); if fs.is_none() { open_fullscreen(&page.w, &v); }
    } else { req.accept(); if let Some(f) = fs { f.restore(); } }
}

class! {
    /// Strona (np. film) na całym ekranie: druga, pełnoekranowa kopia widoku przejmuje tę samą stronę, a po wyjściu strona wraca
    /// do karty (tak robi przykład Qt – bez przenoszenia widoku między układami okna).
    pub struct FullScreenWindow(QWidget) { page: Cell<QWebEnginePage>, old: QWebEngineView, pub view: QWebEngineView, pub hint: QLabel }
}
impl FullScreenWindow {
    fn new(page: &QWebEnginePage, old: &QWebEngineView) -> FullScreenWindow {
        let page = *page; let w = QWidget::new_Widget_WindowType(Nil, Qt::WindowType::Window | Qt::WindowType::FramelessWindowHint); subclass(&w, "FullScreenWindow");
        let t = page.title(); w.setWindowTitle(if t.is_empty() { "Luna" } else { &t }); w.setWindowIcon(&app_icon()); w.setStyleSheet("background:#000000;");
        let lay = QVBoxLayout::new_Widget(w); lay.setContentsMargins(0, 0, 0, 0); let view = QWebEngineView::new_Widget(w); lay.addWidget(view); view.setPage(page);
        let hint = QLabel::new_s_Widget("Naciśnij Esc, aby wyjść z pełnego ekranu", w);
        hint.setStyleSheet("background:rgba(20,20,20,220);color:#ececec;border-radius:10px;padding:10px 18px;font-size:14px;"); hint.adjustSize();
        let me = FullScreenWindow::make(w, Cell::new(page), *old, view, hint);
        for k in ["Esc", "F11"] { shortcut(k, w, bind!(me, | | me.page.get().triggerAction(ExitFullScreen))); }
        page.on_destroyed(bind!(me, |_o| me.gone()));
        w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); me.place_hint(); }));
        w.set_closeEvent(bind!(me, |e| if me.page.get().is_null() { me.w.base_closeEvent(e) } else { e.set_accepted(false); me.page.get().triggerAction(ExitFullScreen); }));   // Alt+F4: wyjście z pełnego ekranu zamiast zamknięcia strony
        let scr = Some(old.window().screen()).filter(|s| !s.is_null()).unwrap_or_else(cur_screen);
        w.setGeometry(&scr.geometry()); w.showFullScreen(); w.activateWindow(); view.setFocus(); me.place_hint(); hint.show(); hint.raise_();
        let t = QTimer::new_Object(w); t.setSingleShot(true); t.on_timeout(move || hint.hide()); t.start_i(3000);   // timer należy do okna – znika razem z nim
        me
    }
    fn place_hint(&self) { self.hint.move_i_i((self.w.width() - self.hint.width()).div_euclid(2), 40); }
    fn forget(&self) { ALL.with(|a| a.borrow_mut().retain(|x| x.1.up().is_some_and(|f| f != *self))); self.page.set(QWebEnginePage::null()); self.w.hide(); self.w.deleteLater(); }
    /// Wraca stronę do karty i zamyka okno.
    pub fn restore(&self) {
        let (p, old) = (self.page.get(), self.old); ALL.with(|a| a.borrow_mut().retain(|x| x.0 != p.0));
        if living(old.0) && living(p.0) { old.setPage(p); old.window().activateWindow(); old.setFocus(); }
        self.forget();
    }
    fn gone(&self) { self.forget() }
}
