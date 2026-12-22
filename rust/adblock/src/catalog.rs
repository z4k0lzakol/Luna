//! Katalog list i układ plików. Listy są pobierane w trakcie działania do HOME/.luna_adblock/lists/<id>.txt (wspólne z wersją w Pythonie).
use crate::{pliki, tabele};
use serde_json::{Map, Value as J, json};
use std::path::{Path, PathBuf};

/// Opis listy filtrów.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct List { pub id: &'static str, pub title: &'static str, pub desc: &'static str, pub url: &'static str, pub fallback: Option<&'static str>, pub homepage: &'static str, pub license: &'static str, pub expires_h: u32, pub trusted: bool, pub default_on: bool, pub includes: &'static [&'static str], pub kind: &'static str }
pub use tabele::LISTS;
/// „Moje filtry” (settings["adblock_user"]), nigdy zaufane.
pub const USER_ID: &str = "user";
/// Poprawki Luny dołączone do programu (adblock/luna-filters.txt).
pub const LUNA_ID: &str = "luna";
/// Oznaczenie wbudowanej listy w konfiguracji kompilatora (zamiast ścieżki pliku).
pub const LUNA_PATH: &str = ":luna-filters:";
pub static LUNA_FILTERS: &str = pliki::LUNA_FILTERS;
pub type Meta = Map<String, J>;

pub fn get(id: &str) -> Option<&'static List> { LISTS.iter().find(|l| l.id == id) }
pub fn filter_lists() -> impl Iterator<Item = &'static List> { LISTS.iter().filter(|l| l.kind == "filters") }
/// Włączone listy w kolejności katalogu; `set(id)` = wybór użytkownika.
pub fn enabled_ids(set: impl Fn(&str) -> Option<bool>) -> Vec<&'static str> { filter_lists().filter(|l| set(l.id).unwrap_or(l.default_on)).map(|l| l.id).collect() }
/// Adres pliku `!#include` z tego samego katalogu; None, gdy nazwa nie jest zwykłą nazwą pliku.
pub fn include_url(l: &List, name: &str) -> Option<String> { let b = l.url.split('?').next()?; safe_include_name(name).then(|| format!("{}/{name}", b.rsplit_once('/').map_or(b, |x| x.0))) }
pub fn safe_include_name(n: &str) -> bool { !n.is_empty() && !crate::py::longer(n, 128) && !n.contains(['/', '\\', ':', '?', '#', '%']) && !n.contains("..") && !n.starts_with('.') }

pub fn root(home: &Path) -> PathBuf { home.join(".luna_adblock") }
pub fn lists_dir(home: &Path) -> PathBuf { root(home).join("lists") }
pub fn list_path(id: &str, home: &Path) -> PathBuf { lists_dir(home).join(format!("{id}.txt")) }
/// <id>__<nazwa dołączanego pliku>, np. pol0__adblock_ublock.txt
pub fn include_path(id: &str, name: &str, home: &Path) -> PathBuf { lists_dir(home).join(format!("{id}__{name}")) }
pub fn meta_path(home: &Path) -> PathBuf { root(home).join("meta.json") }
pub fn load_meta(home: &Path) -> Meta { std::fs::read(meta_path(home)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
pub fn save_meta(meta: &Meta, home: &Path) -> std::io::Result<()> { let p = meta_path(home); std::fs::create_dir_all(root(home))?; let t = p.with_extension("json.tmp"); std::fs::write(&t, crate::compiler::pretty(&J::Object(meta.clone())))?; std::fs::rename(t, p) }
/// Czas w sekundach jak time.time().
pub fn now() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()) }
pub(crate) fn num(meta: &Meta, id: &str, k: &str) -> f64 { meta.get(id).and_then(|m| m[k].as_f64()).unwrap_or(0.0) }
/// Lista niepobrana, bez pliku albo po terminie ważności.
pub fn is_expired(id: &str, meta: &Meta, now: Option<f64>, home: &Path) -> bool { let Some(l) = get(id) else { return false }; let f = num(meta, id, "fetched"); f == 0.0 || !list_path(id, home).is_file() || now.unwrap_or_else(self::now) >= f + l.expires_h as f64 * 3600.0 }
/// Sekundy do najbliższego końca ważności wśród `ids`.
pub fn next_expiry(ids: &[&str], meta: &Meta, now: Option<f64>) -> Option<f64> { let now = now.unwrap_or_else(self::now); ids.iter().filter_map(|i| get(i)).map(|l| num(meta, l.id, "fetched") + l.expires_h as f64 * 3600.0 - now).reduce(f64::min).map(|x| x.max(0.0)) }
/// config.json dla `compiler::main`: tylko listy, których pliki istnieją; na końcu zawsze poprawki Luny.
pub fn build_config(ids: &[&str], user: &str, home: &Path) -> J {
    let s = |p: PathBuf| p.to_string_lossy().into_owned();
    let mut lists: Vec<J> = ids.iter().filter_map(|i| get(i)).filter(|l| l.kind == "filters" && list_path(l.id, home).is_file()).map(|l| json!({"id": l.id, "path": s(list_path(l.id, home)), "trusted": l.trusted, "includes": l.includes.iter().map(|n| include_path(l.id, n, home)).filter(|p| p.is_file()).map(s).collect::<Vec<_>>()})).collect();
    lists.push(json!({"id": LUNA_ID, "path": LUNA_PATH, "trusted": true, "includes": []}));
    let p = list_path("psl", home); json!({"lists": lists, "user": user, "psl": p.is_file().then(|| s(p)), "lists_dir": s(lists_dir(home))})
}
