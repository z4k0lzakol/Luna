//! Połączenia „w górę”: okno przeglądarki, karty, hasła, pobieranie, telefon. Wypełnia je wyższy pakiet, zanim powstanie `WidgetHost`.
use luna_base::HttpReply;
use luna_core::{qt::*, *};
use luna_ui::{WidgetFrame, WidgetHost};
use std::{cell::RefCell, rc::Rc};

/// Strona w karcie widziana przez widget dźwięku (gotowe dla `QWebEngineView`).
pub trait AudioView {
    fn title(&self) -> String;
    fn url(&self) -> String;
    /// `page().recentlyAudible()`
    fn audible(&self) -> bool;
    fn muted(&self) -> bool;
    fn set_muted(&self, on: bool);
    fn run_js(&self, js: &str);
    /// Skrypt w głównym świecie strony z odpowiedzią.
    fn run_js_cb(&self, js: &str, f: Box<dyn Fn(Json)>);
}
impl AudioView for QWebEngineView {
    fn title(&self) -> String { QWebEngineView::title(self) }
    fn url(&self) -> String { QWebEngineView::url(self).toString() }
    fn audible(&self) -> bool { self.page().recentlyAudible() }
    fn muted(&self) -> bool { self.page().isAudioMuted() }
    fn set_muted(&self, on: bool) { self.page().setAudioMuted(on) }
    fn run_js(&self, js: &str) { self.page().runJavaScript(js) }
    fn run_js_cb(&self, js: &str, f: Box<dyn Fn(Json)>) { self.page().runJavaScript_s_i_cb(js, 0, f) }
}
/// Karta: jej widżet i strony (przy podziale ekranu kilka).
pub struct AudioTab { pub tab: QWidget, pub views: Vec<Rc<dyn AudioView>> }

/// Okno przeglądarki potrzebne widgetom (w Pythonie `self.host.browser`); reszta jest w `luna_ui::HostBrowser`.
pub trait WidgetBrowser {
    /// `web().url().toString()`; None – bieżąca karta nie ma strony.
    fn current_url(&self) -> Option<String>;
    /// `start_focus(seconds, from_pomodoro=True)`
    fn start_focus(&self, seconds: i64);
    /// `_focus_pomo`: tryb skupienia włączył Pomodoro.
    fn focus_from_pomodoro(&self) -> bool;
    /// `end_focus(done=False)`
    fn end_focus(&self);
    /// Karty okna w kolejności stosu (`stack.widget(i)` z `views()`).
    fn audio_tabs(&self) -> Vec<AudioTab>;
    /// `audio_changed`: któraś karta zaczęła albo przestała grać.
    fn audio_changed(&self) -> Rc<Signal>;
    /// `activate(tab)`
    fn activate_tab(&self, tab: &QWidget);
    /// `notice.info(text)` – pasek z informacją na 6 s.
    fn notice_info(&self, text: &str);
}
type Hook<F> = RefCell<Option<Rc<F>>>;
/// Puste pole = ta część widgetu nic nie robi.
#[derive(Default)]
pub struct Hooks {
    /// Okno przeglądarki, do którego należą panele.
    pub browser: Hook<dyn Fn(&WidgetHost) -> Option<Rc<dyn WidgetBrowser>>>,
    /// `browser_windows()`: panele wszystkich otwartych okien (wspólne notatki i zadania).
    pub browser_windows: Hook<dyn Fn() -> Vec<WidgetHost>>,
    /// `gen_password(n)`: silne hasło o długości n (pakiet secure).
    pub gen_password: Hook<dyn Fn(i64) -> String>,
    /// `DOWNLOADS[0].folder()`: folder pobranych; puste pole – katalog domowy profilu.
    pub downloads_folder: Hook<dyn Fn() -> String>,
    /// `LINK[0].notify_phones(tytuł, treść, rodzaj)`.
    pub notify_phones: Hook<dyn Fn(&str, &str, &str)>,
    /// Podmiana odpowiedzi sieci w testach: (adres, bez JSON) → odpowiedź; None – zwykłe pobieranie. W programie zostaje puste.
    pub http: Hook<dyn Fn(&str, bool) -> Option<HttpReply>>,
}
thread_local! { static HOOKS: Hooks = Hooks::default(); }
pub fn widget_hooks<R>(f: impl FnOnce(&Hooks) -> R) -> R { HOOKS.with(f) }
pub(crate) fn browser_of(h: &WidgetHost) -> Option<Rc<dyn WidgetBrowser>> { widget_hooks(|x| x.browser.borrow().clone())?(h) }
pub(crate) fn browser(f: &WidgetFrame) -> Option<Rc<dyn WidgetBrowser>> { browser_of(&f.host()?) }
/// `host.browser.open_url_new_tab(url)`
pub(crate) fn open_url(f: &WidgetFrame, url: &str) { if let Some(h) = f.host() { h.browser.open_url_new_tab(url) } }
/// Ten sam widget w pozostałych oknach Luny (wspólne dane).
pub(crate) fn same_widgets(me: &WidgetFrame) -> Vec<WidgetFrame> {
    widget_hooks(|x| x.browser_windows.borrow().clone()).map(|g| g()).unwrap_or_default().iter().filter_map(|h| h.get(&me.wid)).filter(|w| w != me).collect()
}
/// `store.http(url, self.guard(cb), raw=…)`: odpowiedź po usunięciu widgetu jest pomijana.
pub(crate) fn net(f: &WidgetFrame, url: &str, raw: bool, cb: impl Fn(HttpReply) + 'static) {
    let g = f.guard(cb);
    if let Some(h) = widget_hooks(|x| x.http.borrow().clone()) && let Some(r) = h(url, raw) { single_shot(0, move || g(r.clone())); return; }
    f.store.http_ex(url, &[], 12000, raw, g);
}
