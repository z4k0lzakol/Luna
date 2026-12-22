//! Stan wspólny całego programu: ścieżki danych i ustawienia (te same pliki co w wersji w Pythonie).
use crate::txt;
use luna_core::{qt::*, *};
use std::{cell::RefCell, path::PathBuf, sync::OnceLock};

pub struct Paths { pub profile: String, pub base_home: PathBuf, pub profiles_dir: PathBuf, pub home: PathBuf }
fn home_dir() -> PathBuf { std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_else(|| ".".into()) }
fn profile_arg() -> String { std::env::args().find_map(|a| a.strip_prefix("--luna-profile=").map(str::to_owned)).unwrap_or_else(|| std::env::var("LUNA_PROFILE").unwrap_or_default()) }
/// Katalogi profilu; ustalane raz, przy starcie.
pub fn paths() -> &'static Paths {
    static P: OnceLock<Paths> = OnceLock::new();
    P.get_or_init(|| {
        let p: String = profile_arg().chars().filter(|c| c.is_alphanumeric() || matches!(c, '_' | ' ' | '-')).collect();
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

thread_local! { static SETTINGS: RefCell<Dict> = RefCell::default(); }
/// Ustawienia głównego okna (wspólny słownik, ten sam co `Store.settings`).
pub fn settings() -> Dict { SETTINGS.with(|s| s.borrow().clone()) }
pub fn set_settings(d: Dict) { SETTINGS.with(|s| *s.borrow_mut() = d) }
/// `feature_on(name)` – funkcja włączona w ustawieniach (domyślna wartość z listy FEATURES).
pub fn feature_on(name: &str) -> bool { let v = settings().get("features").get(name); if v.is_null() { txt::FEATURES().get(name).at(2).truthy() } else { v.truthy() } }

/// Ekran, na którym jest kursor (przy kilku monitorach okno otwiera się tam, gdzie pracuje użytkownik).
pub fn cur_screen() -> QScreen { let s = QGuiApplication::screenAt(&QCursor::pos()); if s.is_null() { QGuiApplication::primaryScreen() } else { s } }
/// Rozmiar okna dialogowego przycięty do ekranu (małe laptopy, duże skalowanie Windows 125–200%).
pub fn fit_size(w: i64, h: i64) -> QSize { fit_size_frac(w, h, 0.92) }
pub fn fit_size_frac(w: i64, h: i64, frac: f64) -> QSize { let a = cur_screen().availableGeometry(); QSize::new_i_i(w.min((a.width() as f64 * frac) as i64), h.min((a.height() as f64 * frac) as i64)) }
/// `host_of(url)`: nazwa hosta bez „www.”.
pub fn host_of(url: &str) -> String { let h = QUrl::new_s(url).host(); h.strip_prefix("www.").map(str::to_owned).unwrap_or(h) }
