//! Obraz w obrazie (własne okienko – silnik Qt nie ma wbudowanego PiP).
use crate::*;
use luna_base::{cur_screen, json_loads, txt};
use luna_core::{qt::*, *};
use luna_ui::{WidgetExt, app_icon, glyph_c, subclass};
use std::{cell::Cell, rc::Rc};
use {QSizePolicyE::Policy, QWebEngineSettingsE::WebAttribute::PlaybackRequiresUserGesture as GESTURE};

class! {
    /// Małe okno zawsze na wierzchu z samym filmem; zamknięcie wznawia film w karcie od tego miejsca.
    pub struct PipWindow(QFrame) { b: Rc<dyn PageBrowser>, src: W<WebView>, yt: String, closing: Cell<bool>, pub web: WebView, grip: QSizeGrip }
}
impl PipWindow {
    /// info: {"t": sekundy, "url": …, "title": …} z `find_video`.
    pub fn new(browser: Rc<dyn PageBrowser>, src: &WebView, info: &Dict) -> PipWindow {
        let w = QFrame::new_Widget_WindowType(Nil, Qt::WindowType::Tool | Qt::WindowType::FramelessWindowHint | Qt::WindowType::WindowStaysOnTopHint); subclass(&w, "PipWindow");
        let url = QUrl::new_s(&info.get("url").s()); let yt = youtube_id(&url);
        w.setObjectName(b"pip"); w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true); w.setStyleSheet("QFrame#pip{background:#000;border:1px solid #2c2c2c} QWidget#piphead{background:#111}");
        w.setWindowTitle("Luna – obraz w obrazie"); w.setWindowIcon(&app_icon()); let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(1, 1, 1, 1); v.setSpacing(0);
        let head = QWidget::new(); head.setObjectName(b"piphead"); head.setFixedHeight(28); head.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_StyledBackground, true);
        let h = QHBoxLayout::new_Widget(head); h.setContentsMargins(10, 0, 4, 0); h.setSpacing(2);
        let t = QLabel::new(); t.setObjectName(b"splittitle"); t.setSizePolicy_Policy_Policy(Policy::Ignored, Policy::Preferred); t.setTextFormat(Qt::TextFormat::PlainText); t.setText(&luna_base::or(info.get("title"), "Film").s()); h.addWidget_Widget_i(t, 1);
        let bt = |kind: &str, tip: &str| { let b = QToolButton::new(); b.setObjectName(b"splitbtn"); b.setIcon(&glyph_c(kind, "#9a9a9a")); b.setIconSize(&QSize::new_i_i(15, 15)); b.setFixedSize_i_i(24, 24); b.setToolTip(tip); h.addWidget(b); b };
        let (back, close) = (bt("external", "Wróć do karty z filmem"), bt("close", "Zamknij (film wróci do karty)"));
        head.set_mousePressEvent(move |e| if e.button() == Qt::MouseButton::LeftButton { w.system_move(); }); v.addWidget(head);
        let web = WebView::new(Nil, &src.container); web.w.settings().setAttribute(GESTURE, false); v.addWidget_Widget_i(web.w, 1);
        let grip = QSizeGrip::new(w); grip.setFixedSize_i_i(16, 16); let t = luna_base::or(info.get("t"), 0);
        if !yt.is_empty() { web.w.setHtml_s_Url(&txt::PIP_YT_HTML.replace("%ID%", &yt).replace("%T%", &t.i().max(0).to_string()), &QUrl::new_s("https://luna.local/")); }
        else { let (js, p) = (txt::PIP_FIT_JS.replace("%T%", &t.text()), web.w); web.w.on_loadFinished(move |_| safe_js(&p, &js)); web.w.setUrl(&url); }
        let me = PipWindow::make(w, browser, src.weak(), yt, Cell::new(false), web, grip);
        back.on_clicked(bind!(me, |_| me.finish(true))); close.on_clicked(bind!(me, |_| me.finish(false)));
        w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); me.grip.move_i_i(me.w.width() - 17, me.w.height() - 17); me.grip.raise_(); }));
        w.set_closeEvent(bind!(me, |e| { if !me.closing.replace(true) { me.closed(-1.0, false); } me.web.w.setUrl(&QUrl::new_s("about:blank")); me.w.base_closeEvent(e); }));   // zamknięcie z systemu (np. Alt+F4) – też wznów film w karcie
        let a = cur_screen().availableGeometry(); w.resize_i_i(480, 298); w.move_i_i(a.right() - w.width() - 24, a.bottom() - w.height() - 24); me
    }
    /// Identyfikator filmu z YouTube albo "".
    pub fn youtube(&self) -> String { self.yt.clone() }
    fn closed(&self, t: f64, show: bool) { if let Some(s) = self.src.up() { self.b.pip_closed(&s, t, show); } }
    /// Zamyka okienko: film wraca do karty od miejsca, w którym skończył się tutaj.
    pub fn finish(&self, show_tab: bool) {
        if self.closing.replace(true) { return; }
        let me = self.clone(); single_shot(1500, bind!(me, | | { me.w.close(); }));   // zabezpieczenie, gdyby strona nie odpowiedziała
        let (js, world) = if self.yt.is_empty() { ("(window.__lunaV || document.querySelector('video') || {currentTime: -1}).currentTime", APP_WORLD) } else { ("window.__t", MAIN_WORLD) };
        self.web.page.w.runJavaScript_s_i_cb(js, world, bind!(me, |t| { me.closed(V::from(t).f_or(-1.0), show_tab); me.w.close(); }));
    }
}
/// Szuka największego filmu na stronie i zatrzymuje go w karcie; cb: {"t", "url", "title"} albo Null, gdy filmu nie ma.
pub fn find_video(view: &WebView, cb: impl Fn(V) + 'static) { safe_js_cb(&view.w, txt::PIP_FIND_JS, move |r| cb(r.str().and_then(json_loads).unwrap_or_default())); }
/// Film wraca do karty: od momentu `t` (−1 – bez przewijania) i gra dalej (środek `Browser.pip_closed`).
pub fn resume_video(view: &WebView, t: f64) {
    // wznowienie przychodzi z okienka, nie z kliknięcia na tej stronie – na chwilę zdejmujemy wymóg gestu
    let v = view.w; let nr = serial(v.0); v.page().settings().setAttribute(GESTURE, false); single_shot(3000, move || if living(v.0) && serial(v.0) == nr { v.page().settings().setAttribute(GESTURE, true); yt_autoplay(&v.page(), &v.url()); });
    let js = js_fmt("(function(t){ const v = document.querySelector('video[data-luna-pip]'); if (!v) return; v.removeAttribute('data-luna-pip'); const yt = document.getElementById('movie_player'); \
if (yt && yt.seekTo && yt.playVideo) { if (t >= 0) yt.seekTo(t, true); yt.playVideo(); return; } if (t >= 0) v.currentTime = t; v.play().catch(() => {}); })(%s)", &[&V::Num(t).text()]);
    v.page().runJavaScript_s_i(&js, MAIN_WORLD);
}
