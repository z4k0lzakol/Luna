//! Połączenia „w górę”: okno przeglądarki (`HomeBrowser`) oraz okna i listy z innych pakietów (`Hooks`).
use crate::{palette::PaletteEntry, suggest::SuggestSlot};
use luna_base::{HttpReply, Store};
use luna_core::{qt::*, *};
use std::{cell::RefCell, collections::HashSet, rc::Rc};

/// Karta widziana przez szukanie w kartach (Ctrl+Shift+Spacja).
#[derive(Clone, Default)]
pub struct TabInfo {
    /// `title_text` (pusty – nie ma jeszcze tytułu)
    pub title: String,
    /// `t.pending` albo adres strony głównej karty; pusty, gdy karta pokazuje ekran główny.
    pub url: String,
    /// Przestrzeń i grupa karty.
    pub ws: String, pub group: String,
    pub icon: Option<QIcon>,
    /// `container_color(t.container)`
    pub color: Option<String>,
    /// `t.asleep or bool(t.pending)` – ikona przygaszona.
    pub asleep: bool,
}
/// Ostatnio zamknięta karta (`_closed`); `id` – dowolny stały numer wpisu (w Pythonie `id(c)`).
#[derive(Clone, Default)]
pub struct ClosedTab { pub id: i64, pub title: String, pub url: String }

/// Okno przeglądarki potrzebne podpowiedziom, ekranowi głównemu, palecie, szukaniu kart i paskowi „znajdź”.
pub trait HomeBrowser {
    /// Samo okno – rodzic wyskakujących okienek i punkt odniesienia dla ich położenia.
    fn window(&self) -> QWidget;
    fn store(&self) -> Store;
    /// Okno prywatne (`private`): podpowiedzi nie wysyłają wpisywanego tekstu do sieci.
    fn private(&self) -> bool;
    /// Wspólne okienko podpowiedzi tego okna (pole `_suggest`): trzymaj w oknie `SuggestSlot::default()`.
    fn suggest(&self) -> &SuggestSlot;
    /// Zaczęło się pisanie zapytania: okno może z góry połączyć się z wyszukiwarką.
    fn connect_early(&self) {}
    /// Pasek adresu (`address`).
    fn address(&self) -> QLineEdit;

    /// Karty w kolejności stosu (`stack.widget(i)` = `all_tabs()`).
    fn tabs(&self) -> Vec<QWidget>;
    /// Karta zasłonięta Kurtyną.
    fn veiled(&self, _t: &QWidget) -> bool { false }
    /// Bieżąca karta (`cur()`); `QWidget::null()` – brak.
    fn cur(&self) -> QWidget;
    /// `activate(t)`
    fn activate(&self, t: &QWidget);
    /// `t.go(text)`: adres albo szukany tekst.
    fn go(&self, t: &QWidget, text: &str);
    /// Otwiera stronę znalezioną po treści i przewija do zdania.
    fn go_read(&self, t: &QWidget, e: &Dict) { self.go(t, &e.get("url").s()) }
    /// (tytuł, adres) strony karty (`t.web`); None – karta bez strony.
    fn tab_web(&self, t: &QWidget) -> Option<(String, String)>;
    fn tab_info(&self, t: &QWidget) -> TabInfo;
    /// Strona bieżącej karty do szukania tekstu; None – brak karty, brak strony albo ekran główny.
    fn find_page(&self) -> Option<QWebEnginePage>;
    /// `ai_login_link(text)`: link logowania usługi AI otwarto w panelu AI (true – nic więcej nie rób).
    fn ai_login_link(&self, text: &str) -> bool;

    /// Bieżąca przestrzeń (`ws`), nazwy wszystkich (`workspaces()`) i przełączenie.
    fn ws(&self) -> String;
    fn workspaces(&self) -> Vec<String>;
    fn switch_ws(&self, name: &str);

    /// Ostatnio zamknięte karty w kolejności zamykania (`_closed`) i przywrócenie wpisu o danym numerze na tej liście.
    fn closed(&self) -> Vec<ClosedTab>;
    fn restore_closed(&self, i: usize);
    /// `open_read_later(item)`
    fn open_read_later(&self, item: &Dict);

    /// Wszystko, co da się znaleźć w palecie (`palette_entries()`): polecenia, karty, kafelki, zakładki, historia.
    fn palette_entries(&self) -> Vec<PaletteEntry>;
    /// `palette_go(text)`: adres albo szukanie z palety.
    fn palette_go(&self, text: &str);
}

type Hook<F> = RefCell<Option<Rc<F>>>;
/// Puste pole = ta część nic nie robi.
#[derive(Default)]
pub struct Hooks {
    /// `AddDialog(parent, istniejące adresy).exec()` → wybrane (nazwa, adres); None – anulowano.
    #[allow(clippy::type_complexity)]
    pub add_dialog: Hook<dyn Fn(&QWidget, &HashSet<String>) -> Option<Vec<(String, String)>>>,
    /// `ReadLater.get().items`: lista „Do przeczytania” (słowniki id, url, title, t, read).
    pub read_later: Hook<dyn Fn() -> List>,
    /// Żywe kafelki po bokach zegara: wołane po zmianie rozmiaru (false) i pokazaniu ekranu głównego (true).
    pub side: Hook<dyn Fn(&crate::HomePage, bool)>,
    /// „Gdzie ja to czytałem?”: strony, w których treści są wpisane słowa (wiersze typu „read”); drugi argument mówi, które adresy już są na liście.
    #[allow(clippy::type_complexity)]
    pub recall: Hook<dyn Fn(&str, &dyn Fn(&str) -> bool) -> Vec<Dict>>,
    /// Zakładki (słowniki title, url) – do podpowiedzi.
    pub bookmarks: Hook<dyn Fn() -> List>,
    /// Podmiana sieci w testach: (adres, odbiorca odpowiedzi) → true, gdy przejęto. W programie zostaje puste.
    #[allow(clippy::type_complexity)]
    pub http: Hook<dyn Fn(&str, Rc<dyn Fn(HttpReply)>) -> bool>,
}
thread_local! { static HOOKS: Hooks = Hooks::default(); }
pub fn home_hooks<R>(f: impl FnOnce(&Hooks) -> R) -> R { HOOKS.with(f) }
pub(crate) fn read_later() -> List { home_hooks(|h| h.read_later.borrow().clone()).map(|f| f()).unwrap_or_default() }

unsafe extern "C" { fn h_get_text(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P; }
/// `QInputDialog.getText(parent, tytuł, etykieta, text=…)`; None – anulowano.
pub(crate) fn get_text(parent: &QWidget, title: &str, label: &str, text: &str) -> Option<String> {
    let p = unsafe { h_get_text(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), text.as_ptr(), text.len()) }; if p.is_null() { None } else { Some(take_str(p)) }
}
/// Pomocnicze tylko dla testów (examples/home.rs): zdarzenia przez kolejkę okna jak w QTest.
#[doc(hidden)] pub mod testy {
    use luna_core::qt::*;
    unsafe extern "C" { fn h_visual_rect(_: P, _: P) -> P; fn h_key(_: P, _: i32, _: i32, _: *const u8, _: usize); fn h_mouse(_: P, _: i32, _: i32, _: i32, _: i32); fn h_input_opis() -> P; fn h_input(_: *const u8, _: usize, _: i32); fn h_menu_at(_: P, _: i32, _: i32); fn h_tool_button(_: P, _: i32) -> P; fn h_focus_name() -> P; fn h_setup(_: i32); }
    pub fn item_rect(l: &QListWidget, i: &QListWidgetItem) -> QRect { QRect(unsafe { h_visual_rect(l.0, i.0) }) }
    pub fn key(w: &QWidget, key: i64, mods: i64, text: &str) { if alive(w.0) { unsafe { h_key(w.0, key as i32, mods as i32, text.as_ptr(), text.len()) } } }
    /// typ: 2 naciśnięcie, 3 puszczenie, 5 ruch; współrzędne widżetu
    pub fn mouse(w: &QWidget, typ: i32, x: i64, y: i64, button: i64) { if alive(w.0) { unsafe { h_mouse(w.0, typ, x as i32, y as i32, button as i32) } } }
    /// „tytuł|etykieta|tekst” otwartego okienka z polem tekstowym.
    pub fn input_opis() -> Option<String> { let p = unsafe { h_input_opis() }; if p.is_null() { None } else { Some(take_str(p)) } }
    /// Odpowiedź w tym okienku; None – anuluj.
    pub fn input(t: Option<&str>) { let s = t.unwrap_or(""); unsafe { h_input(s.as_ptr(), s.len(), t.is_some() as i32) } }
    pub fn menu_at(w: &QWidget, x: i64, y: i64) { unsafe { h_menu_at(w.0, x as i32, y as i32) } }
    pub fn tool_buttons(w: &QWidget) -> Vec<QToolButton> { (0..).map(|i| QToolButton(unsafe { h_tool_button(w.0, i) })).take_while(|b| !b.is_null()).collect() }
    /// Nazwa widżetu, który ma teraz fokus.
    pub fn focus_name() -> String { take_str(unsafe { h_focus_name() }) }
    /// Kursor bez migania i sieć tylko przez pośrednika na tym komputerze (port 1 – odcięta).
    pub fn setup(port: i32) { unsafe { h_setup(port) } }
}
