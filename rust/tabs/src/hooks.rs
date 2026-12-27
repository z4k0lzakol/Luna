//! Okno przeglądarki widziane przez karty (`TabBrowser`), lista okien i powiązanie strony z kartą.
use crate::*;
use luna_core::{qt::*, *};
use luna_home::HomeBrowser;
use luna_page::{PageBrowser, TabOwner, WebView};
use std::{any::Any, cell::RefCell, rc::Rc};

/// Parametry nowej karty (`Browser.new_tab(container, ws, group, title, lazy_url, activate)`).
#[derive(Clone, Default)]
pub struct NewTab { pub container: String, /** None – bieżąca przestrzeń. */ pub ws: Option<String>, pub group: String, pub title: String, /** Adres wczytywany dopiero po wejściu na kartę. */ pub lazy_url: String, pub activate: bool }

/// JEDYNE miejsce, które okno (Browser) ma zaimplementować dla kart – razem z nadrzędnymi `HomeBrowser` i `PageBrowser`.
///
/// Kto trzyma kogo: karty, panele i okienka trzymają `Rc<dyn TabBrowser>` do chwili zniszczenia swojego widżetu, więc okno
/// powinno być zwykłym `class!` (dane okna giną z oknem), a karty przechowywać w swoich polach słabo (`W<Tab>`); lista kart to `stack()`.
/// Własne pola, które `HomeBrowser` i `PageBrowser` opisują osobno, a tu są wspólne: `tab_from_mime` ma zwracać
/// `tab_from_data(self, &md.data(TAB_MIME)).map(tab_any)`, `tabs()` – kolejne `stack().widget(i)`, `cur()` – `stack().currentWidget()`.
pub trait TabBrowser: HomeBrowser + PageBrowser {
    // --- części okna ---
    /// Pasek kart (`bar`); kolejność kart zawsze taka jak w `stack()`.
    fn bar(&self) -> TabBar;
    /// Karty (`stack`): kolejne `Tab`.
    fn stack(&self) -> QStackedWidget;
    /// Główne okno (zapisuje sesję) – `browser_windows()` podaje je jako pierwsze.
    fn primary(&self) -> bool;

    // --- karty ---
    /// `new_tab(...)`: tworzy kartę (`Tab::new`), dodaje na koniec paska i stosu, zwraca ją.
    fn new_tab(&self, o: NewTab) -> Tab;
    /// `close_tab(karta, remember)`: remember=false – bez wpisu w „ostatnio zamkniętych”.
    fn close_tab(&self, t: &Tab, remember: bool);
    /// `in_view(karta)`: należy do bieżącej przestrzeni (albo przestrzenie są wyłączone).
    fn in_view(&self, t: &Tab) -> bool;
    /// `decorate(karta)`: ikona i podpowiedź na pasku kart.
    fn decorate(&self, t: &Tab);
    /// `set_tab_text(karta, tekst)`
    fn set_tab_text(&self, t: &Tab, text: &str);
    /// `tabs_changed()`: zmienił się zestaw albo opis kart (panel kart, zapis sesji).
    fn tabs_changed(&self);
    /// `split_candidates(karta)`: karty (i ich adresy), które można dołączyć do podziału.
    fn split_candidates(&self, t: &Tab) -> Vec<(Tab, String)>;
    /// `split_drop(T, t, strefa, pionowo)`: kartę t upuszczono na strefę karty T.
    fn split_drop(&self, target: &Tab, t: &Tab, zone: i64, vertical: bool);

    // --- wiadomości od stron karty ---
    /// `on_title(karta, tytuł)`, `on_icon(karta, ikona)`: główna strona karty.
    fn on_title(&self, t: &Tab, title: &str);
    fn on_icon(&self, t: &Tab, icon: &QIcon);
    /// `on_url(karta, adres)`: aktywna strona karty.
    fn on_url(&self, t: &Tab, url: &QUrl);
    /// `on_view_url(strona, adres)`: każda zmiana adresu, też nawigacje bez przeładowania (YouTube).
    fn on_view_url(&self, v: &WebView, url: &QUrl);
    /// `on_load_started(karta, strona)`, `on_loaded(karta, ok, strona)`
    fn on_load_started(&self, t: &Tab, v: &WebView);
    fn on_loaded(&self, t: &Tab, ok: bool, v: &WebView);
    /// `audio_changed.emit()`: któraś karta zaczęła albo przestała odtwarzać dźwięk.
    fn audio_changed(&self);
    /// `on_sponsor_skipped(strona, dane)`, `on_pw(dane)`, `on_reader(strona, dane)`: sygnały `LunaPage`.
    /// `on_form(strona, dane)`: karta, adres, formularz – gotowa treść: `luna_tabs::on_form(self, &self.notice, v, d)`. Danych nie zapisywać do dziennika (numer karty).
    fn on_sponsor_skipped(&self, v: &WebView, d: &Dict);
    fn on_pw(&self, d: &Dict);
    fn on_form(&self, v: &WebView, d: &Dict);
    /// `on_draft(strona, dane)`: tekst wpisywany na stronie (ratunek tekstu).
    fn on_draft(&self, v: &WebView, d: &Dict);
    /// Strona zaczęła albo skończyła używać mikrofonu (Mikser przycisza wtedy inne karty).
    fn on_call(&self, _v: &WebView, _on: bool) {}
    /// Wiadomość strony dla nowszych funkcji; `k` – rodzaj.
    fn on_extra(&self, _v: &WebView, _d: &Dict) {}
    fn on_reader(&self, v: &WebView, d: &Dict);
    /// `peek(adres, kontener)`: podgląd linku.
    fn peek(&self, url: &str, container: &str);

    // --- odświeżanie okna ---
    /// `sync_address()`: pasek adresu i przyciski według bieżącej karty.
    fn sync_address(&self);
    fn update_sidebars_soon(&self);
    /// Karta przechodzi między ekranem głównym a stroną: `false` – tuż przed zmianą, `true` – zaraz po niej.
    fn view_change(&self, _t: &Tab, _done: bool) {}
    fn update_page_bg(&self);
    /// `split_focus_changed(karta)`: inna strona podziału jest aktywna.
    fn split_focus_changed(&self, t: &Tab);

    // --- kontenery, grupy, menu ---
    /// `container_color(id)` (None – brak kontenera) i `container_name(id)`.
    fn container_color(&self, id: &str) -> Option<String>;
    fn container_name(&self, id: &str) -> String;
    /// `group_dialog(karta)`: „Nowa grupa”.
    fn group_dialog(&self, t: Option<&Tab>);
    /// `container_menu(gdzie)`, `group_menu(grupa, gdzie)`, `tab_menu(karta, gdzie)`: menu w miejscu na ekranie.
    fn container_menu(&self, at: &QPoint);
    fn group_menu(&self, group: &str, at: &QPoint);
    fn tab_menu(&self, t: &Tab, at: &QPoint);

    // --- panel AI i aplikacji, „Do przeczytania” ---
    /// `switch_side_panel("assistant"|"webapps", poprzedni)`: po pokazaniu nowego panelu wywołaj jego `switch.slide_in(poprzedni)`.
    fn switch_side_panel(&self, to: &str, from: i64);
    /// Zamyka otwarty panel boczny.
    fn close_side_panel(&self) {}
    /// Szerokość panelu bocznego podczas przeciągania krawędzi (`done` – puszczona); 0 – zwykła, zależna od okna.
    fn side_width(&self, _px: i64, _done: bool) {}
    /// Nieprzeczytane wiadomości w panelu komunikatorów (kropka na przełączniku obu paneli).
    fn apps_unread(&self) -> i64 { 0 }
    fn apps_unread_changed(&self) {}
    /// `ai_ask("summary"|"ask"|"compare")`
    fn ai_ask(&self, mode: &str);
    /// `open_read_later(wpis, offline)`; `HomeBrowser::open_read_later(wpis)` = to samo z offline=false.
    fn open_read_later_as(&self, it: &Dict, offline: bool);

    // --- LunaAI ---
    /// Otwiera ustawienia na danej stronie.
    fn show_settings(&self, _page: &str) {}
    /// Narzędzia dla modelu (puste – LunaAI tylko rozmawia).
    fn ai_tools(&self) -> Vec<luna_secure::talk::Tool> { vec![] }
    /// Wykonuje jedno narzędzie; `c.done` woła dokładnie raz.
    fn ai_run(&self, _call: &luna_secure::talk::Call, c: Ctx) { (c.done)(Done { out: "Brak narzędzi.".into(), bad: true, ..Done::default() }); }

    // --- gotowe ---
    /// `cur()` jako karta.
    fn cur_tab(&self) -> Option<Tab> { tab_of(&self.cur()) }
    /// `all_tabs()`
    fn all_tabs(&self) -> Vec<Tab> { self.tabs().iter().filter_map(tab_of).collect() }
}

/// Karta z widżetu stosu.
pub fn tab_of(w: &QWidget) -> Option<Tab> { Tab::from_qt(w.0).filter(Tab::exists) }
/// Dane przeciąganej karty (typ `TAB_MIME`) i z powrotem: `tab_from_mime`.
pub fn tab_key(t: &Tab) -> Vec<u8> { (t.w.0 as usize).to_string().into_bytes() }
pub fn tab_from_data(b: &dyn TabBrowser, data: &[u8]) -> Option<Tab> { let k: usize = std::str::from_utf8(data).ok()?.trim().parse().ok()?; b.all_tabs().into_iter().find(|t| t.w.0 as usize == k) }
/// Karta w postaci używanej przez `PageBrowser` (`tab_from_mime`, `drop_tab_on_view`).
pub fn tab_any(t: Tab) -> Rc<dyn Any> { Rc::new(t) }
pub fn any_tab(a: &Rc<dyn Any>) -> Option<Tab> { a.downcast_ref::<Tab>().cloned().filter(Tab::exists) }

/// `view.owner`: karta, do której należy strona (słabo). Widok bez właściciela (zamknięta karta) – `view.set_owner(None)`.
pub struct TabLink(pub W<Tab>);
impl TabLink { pub fn new(t: &Tab) -> Rc<dyn TabOwner> { Rc::new(TabLink(t.weak())) } }
impl TabOwner for TabLink {
    fn browser(&self) -> Option<Rc<dyn PageBrowser>> { self.0.up().and_then(|t| t.browser()).map(|b| b as Rc<dyn PageBrowser>) }
    fn is_main(&self, v: &WebView) -> bool { self.0.up().is_some_and(|t| t.main().as_ref() == Some(v)) }
    fn is_current(&self) -> bool { self.0.up().is_some_and(|t| t.browser().is_some_and(|b| b.cur().0 == t.w.0)) }
    fn show_home(&self) { if let Some(t) = self.0.up() { t.show_home(); } }
    fn sync_scroll_from(&self, v: &WebView, r: f64) { if let Some(t) = self.0.up() { t.sync_scroll_from(v, r); } }
    fn as_any(&self) -> &dyn Any { self }
}
/// Karta będąca właścicielem strony.
pub fn owner_tab(v: &WebView) -> Option<Tab> { v.owner()?.as_any().downcast_ref::<TabLink>()?.0.up().filter(Tab::exists) }

type Window = (QWidget, Rc<dyn Fn() -> Option<Rc<dyn TabBrowser>>>);
thread_local! { static OPEN: RefCell<Vec<Window>> = const { RefCell::new(vec![]) }; }
/// Zapisuje okno na liście `browser_windows()`; znika z niej samo. Wołać raz, w konstruktorze okna.
pub fn register_window<T: Class + TabBrowser>(b: &T) {
    let (w, weak) = (b.window(), b.weak()); let k = w.0;
    OPEN.with(|o| o.borrow_mut().push((w, Rc::new(move || weak.up().map(|b| Rc::new(b) as Rc<dyn TabBrowser>)))));
    w.on_destroyed(move |_| { let old = OPEN.try_with(|o| { let mut o = o.borrow_mut(); o.iter().position(|x| x.0.0 == k).map(|i| o.remove(i)) }); drop(old); });
}
/// Wszystkie otwarte okna Luny – główne jako pierwsze.
pub fn browser_windows() -> Vec<Rc<dyn TabBrowser>> {
    let all = OPEN.with(|o| o.borrow().clone()); let mut v: Vec<_> = all.iter().filter_map(|x| x.1()).collect(); v.sort_by_key(|b| !b.primary()); v
}
