//! Połączenia „w górę”: okno przeglądarki, karta, blokada reklam i kilka funkcji z wyższych pakietów.
use crate::*;
use luna_core::qt::*;
use luna_ui::NoticeBar;
use std::{any::Any, cell::RefCell, rc::Rc};

type Hook<F> = RefCell<Option<Rc<F>>>;
/// Puste pole = nic się nie dzieje (dla `qr_pixmap`: „Adres jest za długi na kod QR.”).
#[derive(Default)]
pub struct Hooks {
    /// `getattr(okno, "notice", None)`: pasek powiadomień okna Luny; None – zwykłe okienko (wtedy pytanie w QMessageBox).
    pub notice: Hook<dyn Fn(&QWidget) -> Option<NoticeBar>>,
    /// Strona zaczyna udostępniać ekran z włączoną Kurtyną.
    pub curtain: Hook<dyn Fn(&QWebEnginePage)>,
    /// `qr_pixmap(tekst, px)`; None – tekst za długi (ValueError).
    pub qr_pixmap: Hook<dyn Fn(&str, i64) -> Option<QPixmap>>,
    /// `LINK[0].notify_phones(tytuł, treść, rodzaj)`: powiadomienie na połączone telefony.
    pub notify_phones: Hook<dyn Fn(&str, &str, &str)>,
    /// Tylko testy: podmiana adresu usługi (tłumacz, SponsorBlock, słowniki) na serwer lokalny.
    #[doc(hidden)] pub test_url: Hook<dyn Fn(&str) -> String>,
}
thread_local! { static HOOKS: Hooks = Hooks::default(); static SHIELD: RefCell<Option<Rc<dyn Shield>>> = const { RefCell::new(None) }; }
pub fn page_hooks<R>(f: impl FnOnce(&Hooks) -> R) -> R { HOOKS.with(f) }
pub(crate) fn service_url(u: String) -> String { match page_hooks(|h| h.test_url.borrow().clone()) { Some(f) => f(&u), None => u } }

/// Blokada reklam widziana przez strony (`SHIELD[0]`). Podłącza ją pakiet wyższy: `set_shield(Some(Rc::new(Most(adblock))))`,
/// przed pierwszym profilem (najlepiej w `luna_base::Hooks::shield`).
pub trait Shield {
    /// `install(prof)`: interceptor zapytań, schemat zasobów zastępczych, kosmetyka. Interceptor ma dla każdego zapytania
    /// wołać `google_signin_headers(info)` (w Pythonie dopisane do `adblock.REQUEST_HOOKS`).
    fn install(&self, prof: &QWebEngineProfile);
    /// `prepare(page, url, is_main)`: skrypty dla hosta – przed wczytaniem dokumentu.
    fn prepare(&self, page: &QWebEnginePage, url: &QUrl, is_main: bool);
    /// `popup_blocked(url, opener)`: filtr $popup.
    fn popup_blocked(&self, url: &QUrl, opener: &QUrl) -> bool;
    /// Czy wczytana jest lista sufiksów publicznych (`psl is not None and psl.data is not None`).
    fn has_psl(&self) -> bool;
    /// `psl.registrable(host)`
    fn registrable(&self, host: &str) -> String;
    /// `psl.public_suffix(host)`
    fn public_suffix(&self, host: &str) -> String;
}
pub fn set_shield(s: Option<Rc<dyn Shield>>) { SHIELD.with(|x| { let old = x.replace(s); drop(old); }) }
/// `SHIELD[0]`, jeśli jest.
pub fn shield() -> Option<Rc<dyn Shield>> { SHIELD.with(|s| s.borrow().clone()) }

/// Karta (albo strona podziału) trzymająca widok: `view.owner`. Zwykle mały obiekt ze słabym uchwytem karty (`W<Tab>`),
/// żeby widok nie podtrzymywał życia karty.
pub trait TabOwner {
    /// `owner.browser`; None – okno już zamknięte.
    fn browser(&self) -> Option<Rc<dyn PageBrowser>>;
    /// `view is owner.main`
    fn is_main(&self, view: &WebView) -> bool;
    /// `owner is owner.browser.cur()`
    fn is_current(&self) -> bool;
    /// `owner.show_home()`: ekran nowej karty.
    fn show_home(&self);
    /// `owner.sync_scroll_from(view, r)`: wspólne przewijanie stron podziału (r = 0…1).
    fn sync_scroll_from(&self, view: &WebView, r: f64);
    /// Dostęp do właściwego typu karty.
    fn as_any(&self) -> &dyn Any;
}
/// Okno przeglądarki widziane przez strony i ich okienka.
pub trait PageBrowser {
    /// `b.go_home()`
    fn go_home(&self);
    /// `b.open_url_new_tab(url, container)`
    fn open_url_new_tab(&self, url: &str, container: &str);
    /// `b.raise_(); b.activateWindow()`
    fn raise_window(&self);
    /// `b.adopt_popup(view, opener)`: gotowy, już wczytujący się widok trafia do nowej karty (rodzic widoku się zmienia).
    fn adopt_popup(&self, view: &WebView, opener: &Rc<dyn TabOwner>);
    /// `b.page_context_menu(view, d, zakreślenie pod myszą, położenie na ekranie)`
    fn page_context_menu(&self, view: &WebView, d: &PageMenu, highlight: &str, pos: &QPoint);
    /// `b.tab_from_mime(dane)`: karta przeciągana z paska kart.
    fn tab_from_mime(&self, md: &QMimeData) -> Option<Rc<dyn Any>>;
    /// `b.drop_tab_on_view(view, karta)`: podział ekranu.
    fn drop_tab_on_view(&self, view: &WebView, tab: Option<Rc<dyn Any>>);
    /// `b.pip_closed(view, czas albo -1, pokaż kartę)`
    fn pip_closed(&self, view: &WebView, t: f64, show_tab: bool);
    /// `b.open_in_split(url)`
    fn open_in_split(&self, url: &str);
}
