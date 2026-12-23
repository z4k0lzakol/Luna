//! Stan wspólny całego programu: ścieżki danych i ustawienia (te same pliki co w wersji w Pythonie).
use crate::txt;
use luna_core::{qt::*, *};
use std::{cell::RefCell, path::PathBuf, sync::OnceLock};

pub struct Paths { pub profile: String, pub base_home: PathBuf, pub profiles_dir: PathBuf, pub home: PathBuf }
fn home_dir() -> PathBuf {   // jak Path.home() w Pythonie
    let v = |n: &str| std::env::var_os(n).filter(|x| !x.is_empty());
    if cfg!(windows) { return v("USERPROFILE").map(PathBuf::from).or_else(|| { let mut d = v("HOMEDRIVE").unwrap_or_default(); d.push(v("HOMEPATH")?); Some(d.into()) }).unwrap_or_else(|| ".".into()); }
    v("HOME").map(PathBuf::from).unwrap_or_else(|| ".".into())
}
fn profile_arg() -> String { std::env::args_os().skip(1).find_map(|a| a.to_string_lossy().strip_prefix("--luna-profile=").map(str::to_owned)).unwrap_or_else(|| std::env::var("LUNA_PROFILE").unwrap_or_default()) }
/// Katalogi profilu; ustalane raz, przy starcie.
pub fn paths() -> &'static Paths {
    static P: OnceLock<Paths> = OnceLock::new();
    P.get_or_init(|| {
        let p = regex::Regex::new(r"[^\p{L}\p{N}_ \-]").unwrap().replace_all(&profile_arg(), "").into_owned();
        let profile: String = p.trim().chars().take(40).collect(); let base_home = home_dir(); let profiles_dir = base_home.join(".luna_profile_uzytkownikow");
        let home = if profile.is_empty() { base_home.clone() } else { profiles_dir.join(&profile) };
        if !profile.is_empty() { let _ = std::fs::create_dir_all(&home); }
        Paths { profile, base_home, profiles_dir, home }
    })
}
/// Plik danych profilu, np. `data_file(".luna_ustawienia.json")`.
pub fn data_file(name: &str) -> PathBuf { paths().home.join(name) }
/// Katalog wspólny dla wszystkich profili (ikony, fonty, słowniki).
pub fn shared_dir(name: &str) -> PathBuf { paths().base_home.join(name) }
/// Pliki i katalogi danych (DATA, RECENT, HIST, SETTINGS, ICONS, FONT_DIR, DICT_DIR, THUMBS z luna.py).
pub fn data_path() -> PathBuf { data_file(".luna.json") }
pub fn recent_path() -> PathBuf { data_file(".luna_ostatnie.json") }
pub fn hist_path() -> PathBuf { data_file(".luna_historia.json") }
pub fn settings_path() -> PathBuf { data_file(".luna_ustawienia.json") }
pub fn icons_dir() -> PathBuf { shared_dir(".luna_ikony") }
pub fn font_dir() -> PathBuf { shared_dir(".luna_fonty") }
pub fn dict_dir() -> PathBuf { shared_dir(".luna_slowniki") }
pub fn thumbs_dir() -> PathBuf { data_file(".luna_miniatury") }
/// Pierwsze uruchomienie (tego profilu) – przewodnik powitalny. Sprawdzane raz, zanim powstanie plik ustawień.
pub fn first_run() -> bool { static F: OnceLock<bool> = OnceLock::new(); *F.get_or_init(|| !settings_path().exists()) }

/// `os.environ[name] = value`: na Windows także w środowisku biblioteki C, z którego czyta Qt. Tylko na początku programu (jeden wątek).
pub fn set_env(name: &str, value: &str) {
    unsafe { std::env::set_var(name, value) }
    #[cfg(windows)] {
        unsafe extern "C" { fn _wputenv_s(n: *const u16, v: *const u16) -> i32; }
        let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        unsafe { _wputenv_s(w(name).as_ptr(), w(value).as_ptr()); }
    }
}
/// Przygotowanie przed `app_new`: katalogi, słowniki pisowni, ustawienia silnika stron, identyfikator na pasku zadań Windows.
pub fn prepare_process() {
    let _ = first_run();
    let _ = std::fs::create_dir(dict_dir());   // katalog musi istnieć przy starcie silnika, inaczej Qt nie użyje słowników w tej sesji
    if std::env::var_os("QTWEBENGINE_DICTIONARIES_PATH").is_none() { set_env("QTWEBENGINE_DICTIONARIES_PATH", &dict_dir().to_string_lossy()); }
    // rasteryzacja stron na GPU i przesyłanie bez kopiowania – płynniejsze przewijanie i animacje (można nadpisać zmienną)
    // --process-per-site: karty tej samej witryny dzielą jeden proces strony – wyraźnie mniej RAM przy wielu kartach
    if std::env::var_os("QTWEBENGINE_CHROMIUM_FLAGS").is_none() { set_env("QTWEBENGINE_CHROMIUM_FLAGS", "--enable-gpu-rasterization --enable-zero-copy --process-per-site --enable-quic"); }
    // okno od razu rysowane przez Direct3D: bez tego Qt przy pierwszej otwartej stronie tworzy całe okno od nowa (mignięcie i przycięcie)
    if cfg!(windows) && std::env::var_os("QT_WIDGETS_RHI").is_none() { set_env("QT_WIDGETS_RHI", "1"); set_env("QT_WIDGETS_RHI_BACKEND", "d3d11"); }
    crate::set_process_app_id();
}
/// Przenosi dane z poprzednich nazw programu (Lekka przeglądarka, Lumen) do Luna.
pub fn migrate_old_data() {
    for prefix in [".lumen", ".lekka_przegladarka"] {   // nowsza nazwa ma pierwszeństwo
        for (old, new) in [(".json", data_path()), ("_ostatnie.json", recent_path()), ("_ustawienia.json", settings_path()), ("_ikony", icons_dir()), ("_fonty", font_dir())] {
            let o = data_file(&format!("{prefix}{old}")); if o.exists() && !new.exists() { let _ = std::fs::rename(o, new); }
        }
    }
}

thread_local! { static SETTINGS: RefCell<Dict> = RefCell::default(); }
/// Ustawienia głównego okna (wspólny słownik, ten sam co `Store.settings`).
pub fn settings() -> Dict { SETTINGS.with(|s| s.borrow().clone()) }
pub fn set_settings(d: Dict) { SETTINGS.with(|s| *s.borrow_mut() = d) }
/// `feature_on(name)` – funkcja włączona w ustawieniach (domyślna wartość z listy FEATURES).
pub fn feature_on(name: &str) -> bool { let f = settings().get("features").d(); if f.has(name) { f.get(name).truthy() } else { txt::FEATURES().get(name).at(2).truthy() } }

/// Ekran, na którym jest kursor (przy kilku monitorach okno otwiera się tam, gdzie pracuje użytkownik).
pub fn cur_screen() -> QScreen { let s = QGuiApplication::screenAt(&QCursor::pos()); if s.is_null() { QGuiApplication::primaryScreen() } else { s } }
/// Rozmiar okna dialogowego przycięty do ekranu (małe laptopy, duże skalowanie Windows 125–200%).
pub fn fit_size(w: i64, h: i64) -> QSize { fit_size_frac(w, h, 0.92) }
pub fn fit_size_frac(w: i64, h: i64, frac: f64) -> QSize { let a = cur_screen().availableGeometry(); QSize::new_i_i(w.min((a.width() as f64 * frac) as i64), h.min((a.height() as f64 * frac) as i64)) }
/// `host_of(url)`: nazwa hosta bez „www.”.
pub fn host_of(url: &str) -> String { let h = QUrl::new_s(url).host(); h.strip_prefix("www.").map(str::to_owned).unwrap_or(h) }
