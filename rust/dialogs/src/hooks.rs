//! Połączenia „w górę”: okno przeglądarki (`DialogBrowser`), profile stron i pobieranie (traity) oraz `Hooks`.
use luna_adblock::AdBlock;
use luna_base::{HttpReply, Store, txt};
use luna_core::{qt::*, *};
use luna_ui::NoticeBar;
use std::{cell::{Cell, RefCell}, rc::Rc};

/// Karta widziana przez menedżera zadań i ustawienia.
#[derive(Clone, Default)]
pub struct TabInfo {
    /// `title_text`
    pub title: String,
    /// `t.main.url().toString()`; None – karta nie ma strony (`t.main is None`).
    pub url: Option<String>,
    pub icon: Option<QIcon>,
    /// `asleep`, `bool(pending)` – karta uśpiona albo czekająca na wczytanie.
    pub asleep: bool, pub pending: bool,
    /// `bool(t.sides)`: podzielony ekran.
    pub split: bool,
    /// `t.audible()`
    pub audible: bool,
    /// Przestrzeń i identyfikator kontenera.
    pub ws: String, pub container: String,
    /// `v.page().renderProcessPid()` każdej strony karty (0 – brak procesu).
    pub pids: Vec<i64>,
}

/// Okno przeglądarki widziane przez ustawienia i okna. Karty są przekazywane jako ich widżety.
pub trait DialogBrowser {
    /// Samo okno – rodzic okien dialogowych.
    fn window(&self) -> QWidget;
    fn store(&self) -> Store;
    /// Główne okno (jego karty trafiają do kopii zapasowej).
    fn primary(&self) -> bool;
    fn notice(&self) -> NoticeBar;
    fn open_url_new_tab(&self, url: &str);
    /// `cur().go(url)`: adres w bieżącej karcie.
    fn go(&self, url: &str);
    /// `open_settings(strona)`
    fn open_settings(&self, page: &str);
    /// `show_welcome()`: kreator pierwszego uruchomienia.
    fn show_welcome(&self);
    /// `session_data()`
    fn session_data(&self) -> V;
    /// `quit_all()`
    fn quit_all(&self);

    /// `bgframe._recompute(); host.repaint_all()`
    fn repaint_background(&self);
    /// Nocne światło, Przypływ i Mikser po zmianie ustawień.
    fn apply_extras(&self) {}
    /// `host.repaint_all()`
    fn repaint_panels(&self);
    /// Dla każdej karty: `_frame_margins()` i rogi stron – po zmianie tła w innym oknie.
    fn refresh_tab_frames(&self);
    fn set_compact(&self, on: bool);
    /// `set_dark_except(domena, on)`
    fn set_dark_except(&self, domain: &str, on: bool);
    /// `shield_allow(domena, allow)`
    fn shield_allow(&self, domain: &str, allow: bool);
    /// `webapps.build_picks()`
    fn build_picks(&self);

    /// Karty okna (`all_tabs()`), bieżąca (`cur()`, `QWidget::null()` – brak) i opis karty.
    fn tabs(&self) -> Vec<QWidget>;
    fn cur(&self) -> QWidget;
    fn tab_info(&self, t: &QWidget) -> TabInfo;
    fn activate(&self, t: &QWidget);
    fn sleep_now(&self, t: &QWidget);
    fn close_tab(&self, t: &QWidget);
    /// `reopen_in(karta, kontener)`
    fn reopen_in(&self, t: &QWidget, container: &str);
    fn tabs_changed(&self);

    /// Przestrzenie robocze: bieżąca, wszystkie, przełączenie oraz okienka „Nowa…”, „Zmień nazwę…”, „Usuń”.
    fn ws(&self) -> String;
    fn workspaces(&self) -> Vec<String>;
    fn switch_ws(&self, name: &str);
    fn new_ws(&self);
    fn rename_ws(&self);
    fn delete_ws(&self);
    /// `containers()`: wspólna lista słowników (id, name, color) z ustawień.
    fn containers(&self) -> List;
    /// `new_container()`: okienko z nazwą nowego kontenera.
    fn new_container(&self);
}
pub type Br = Rc<dyn DialogBrowser>;

/// Decyzja strony o uprawnieniu (kamera, mikrofon…).
#[derive(Clone)]
pub struct Permission { pub host: String, /** `perm_name`: „kamery”, „Twojej lokalizacji”… */ pub name: String, pub granted: bool, pub reset: Rc<dyn Fn()> }
/// Profil stron (`QWebEngineProfile` – gotowe).
pub trait WebProfile {
    /// Tylko wpisy zezwolone i zablokowane.
    fn permissions(&self) -> Vec<Permission>;
    fn delete_cookies(&self);
    fn clear_cache(&self);
    fn clear_visited(&self);
}
const KINDS: [&str; 11] = ["Unsupported", "MediaAudioCapture", "MediaVideoCapture", "MediaAudioVideoCapture", "DesktopVideoCapture", "DesktopAudioVideoCapture", "MouseLock", "Notifications", "Geolocation", "ClipboardReadWrite", "LocalFontsAccess"];
impl WebProfile for QWebEngineProfile {
    fn permissions(&self) -> Vec<Permission> {
        use QWebEnginePermissionE::State::{Denied, Granted};
        self.listAllPermissions().into_iter().filter(|p| [Granted, Denied].contains(&p.state())).map(|p| Permission {
            host: p.origin().host(), name: txt::PERM_TEXT().get(KINDS.get(p.permissionType() as usize).copied().unwrap_or("")).s_or("dodatkowych uprawnień"), granted: p.state() == Granted, reset: Rc::new(move || p.reset()) }).collect()
    }
    fn delete_cookies(&self) { self.cookieStore().deleteAllCookies() }
    fn clear_cache(&self) { self.clearHttpCache() }
    fn clear_visited(&self) { self.clearAllVisitedLinks() }
}

/// Pobierany plik; `state` – `QWebEngineDownloadRequestE::DownloadState`.
#[derive(Clone, Default)]
pub struct DownloadInfo { pub name: String, pub path: String, pub state: i64, pub total: i64, pub received: i64, /** Bajty na sekundę (0 – nieznana). */ pub speed: f64 }
/// Menedżer pobierania (`DOWNLOADS[0]`).
pub trait Downloads {
    fn folder(&self) -> String;
    fn items(&self) -> Vec<DownloadInfo>;
    /// Anuluje pobieranie o tym numerze na liście.
    fn cancel(&self, i: usize);
    fn changed(&self) -> &Signal<()>;
}

type Hook<F> = RefCell<Option<Rc<F>>>;
/// Puste pole = ta część nic nie robi albo pokazuje, że jej nie ma.
#[derive(Default)]
pub struct Hooks {
    /// `browser_windows()`: wszystkie okna Luny, główne pierwsze. Puste – tylko okno, z którego otwarto dialog.
    pub browser_windows: Hook<dyn Fn() -> Vec<Br>>,
    /// `DOWNLOADS[0]`. Puste – folder domowy i pusta lista.
    pub downloads: RefCell<Option<Rc<dyn Downloads>>>,
    /// `[get_profile("")] + _CONTAINER_PROFILES.items()`: (identyfikator kontenera, profil); główny ma pusty identyfikator.
    #[allow(clippy::type_complexity)]
    pub profiles: Hook<dyn Fn() -> Vec<(String, Rc<dyn WebProfile>)>>,
    /// `_CONTAINER_PROFILES.pop(id, None)`
    pub pop_container: Hook<dyn Fn(&str) -> Option<Rc<dyn WebProfile>>>,
    /// `SHIELD[0]`: blokada reklam. Puste – „Blokada niedostępna.”
    pub shield: Hook<dyn Fn() -> Option<AdBlock>>,
    /// `SYNC[0].enabled()` i `SYNC[0].touch(0)`.
    pub sync_enabled: Hook<dyn Fn() -> bool>, pub sync_now: Hook<dyn Fn()>,
    /// `Highlights.data()` i `ReadLater.get().items` – do kopii zapasowej.
    pub highlights: Hook<dyn Fn() -> Dict>, pub read_later: Hook<dyn Fn() -> List>,
    /// `show_qr(rodzic, adres)`
    pub show_qr: Hook<dyn Fn(&QWidget, &str)>,
    /// `show_in_folder(ścieżka)`
    pub show_in_folder: Hook<dyn Fn(&str)>,
    /// `AUTOINST[0].install(relaunch=True)`: czeka pobrana aktualizacja i sama uruchomi Lunę (true – nie uruchamiaj drugi raz).
    pub install_update: Hook<dyn Fn() -> bool>,
    /// Ponowne uruchomienie po przywróceniu kopii. Puste – `luna_base::restart_luna` z `install_update` i `quit_all()`.
    pub restart: Hook<dyn Fn(&Br)>,
    #[doc(hidden)] pub test: TestHooks,
}
/// Podmiany w testach (w programie puste): sieć, hasła z generatora, otwieranie plików, pamięć procesów.
#[doc(hidden)] #[derive(Default)]
pub struct TestHooks {
    #[allow(clippy::type_complexity)] pub http: Hook<dyn Fn(&str, Rc<dyn Fn(HttpReply)>) -> bool>,
    pub gen_password: Hook<dyn Fn(usize) -> String>, pub open_path: Hook<dyn Fn(&str)>, pub memory: Hook<dyn Fn(i64) -> Option<i64>>, pub children: Hook<dyn Fn(i64) -> Vec<i64>>,
    pub battery: Cell<Option<bool>>, pub default_browser: Cell<Option<bool>>, pub now: Cell<Option<f64>>,
}
thread_local! { static HOOKS: Hooks = Hooks::default(); }
pub fn dialog_hooks<R>(f: impl FnOnce(&Hooks) -> R) -> R { HOOKS.with(f) }

macro_rules! hook { ($($f:ident).+) => { dialog_hooks(|h| h.$($f).+.borrow().clone()) } }
pub(crate) use hook;
pub(crate) fn windows_of(b: &Br) -> Vec<Br> { hook!(browser_windows).map(|f| f()).unwrap_or_else(|| vec![b.clone()]) }
pub(crate) fn downloads() -> Option<Rc<dyn Downloads>> { hook!(downloads) }
pub(crate) fn download_dir() -> String { downloads().map(|d| d.folder()).unwrap_or_else(|| luna_base::paths().home.to_string_lossy().into_owned()) }
/// Plik w folderze pobranych, zapisany jak `str(Path(folder) / nazwa)`.
pub(crate) fn in_downloads(name: &str) -> String { std::path::Path::new(&download_dir()).join(name).to_string_lossy().into_owned() }
pub(crate) fn profiles() -> Vec<(String, Rc<dyn WebProfile>)> { hook!(profiles).map(|f| f()).unwrap_or_default() }
pub(crate) fn shield() -> Option<AdBlock> { hook!(shield).and_then(|f| f()) }
pub(crate) fn sync_enabled() -> bool { hook!(sync_enabled).is_some_and(|f| f()) }
pub(crate) fn show_in_folder(path: &str) { if let Some(f) = hook!(show_in_folder) { f(path) } }
pub(crate) fn open_path(path: &str) { match hook!(test.open_path) { Some(f) => f(path), None => { QDesktopServices::openUrl(&QUrl::fromLocalFile(path)); } } }
pub(crate) fn restart(b: &Br) {
    match hook!(restart) { Some(f) => f(b), None => luna_base::restart_luna(|| hook!(install_update).is_some_and(|f| f()), || b.quit_all()) }
}
pub(crate) fn gen_password(n: usize) -> String { match hook!(test.gen_password) { Some(f) => f(n), None => luna_secure::gen_password(n) } }
/// `time.time()` i `date.today()` (w testach zamrożone).
pub(crate) fn now() -> f64 { dialog_hooks(|h| h.test.now.get()).unwrap_or_else(luna_base::now) }
pub(crate) fn today() -> i64 { let p = parts(now()); luna_base::days_from_civil(p[0], p[1], p[2]) }
/// `datetime.fromtimestamp(t)`: rok, miesiąc, dzień, godzina, minuta, sekunda.
pub(crate) fn parts(t: f64) -> [i64; 6] { luna_base::local_parts(std::time::UNIX_EPOCH + std::time::Duration::try_from_secs_f64(t.max(0.0)).unwrap_or_default()) }
