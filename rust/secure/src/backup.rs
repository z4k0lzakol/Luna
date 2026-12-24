//! Zawartość kopii zapasowej: zebranie danych i przywrócenie ich na dysk (szyfrowanie – `crypto::backup_encrypt`).
use crate::{bookmarks::{Bookmarks, bookmarks_path}, util::{b64, unb64}, vault::vault};
use luna_base::{data_file, data_path, hist_path, icons_dir, load_json, recent_path, set_frozen_data, settings_path, write_json, year_log};
use luna_core::{Dict, List, V, dict, qt::QDateTime};
use std::fs;

/// Pliki „Roku w Lunie” i obserwowanych fragmentów stron.
const YEAR: &str = ".luna_rok.json"; const WATCHED: &str = ".luna_obserwowane.json"; const BOARD: &str = ".luna_tablica.json"; const BOARD_MAX: usize = 60 << 20;   // tyle obrazów z Tablicy mieści kopia
/// Nazwa obrazu z Tablicy – tylko taka, jaką nadaje Luna (bez ścieżek).
fn board_image(n: &str) -> bool { n.starts_with("obraz-") && n.len() < 80 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') }
fn board_images() -> Dict {
    let (out, mut left) = (Dict::new(), BOARD_MAX); for f in fs::read_dir(data_file(".luna_tablica")).into_iter().flatten().flatten() { let n = f.file_name().to_string_lossy().into_owned(); if board_image(&n) && let Ok(b) = fs::read(f.path()) && b.len() <= left { left -= b.len(); out.set(&n, b64(&b)); } } out
}

/// Dane, które trzyma wyższy pakiet (Store, zakreślenia, „Do przeczytania”). `settings` z zapisaną już sesją kart.
pub struct BackupParts { pub items: List, pub recent: List, pub history: List, pub settings: Dict, pub highlights: Dict, pub readlater: List }
/// Kompletny ładunek pliku .lunabak (z zakładkami, ikonami i hasłami z tego pakietu).
pub fn backup_payload(p: &BackupParts) -> V {
    let icons = Dict::new();
    for f in fs::read_dir(icons_dir()).into_iter().flatten().flatten() {
        if f.metadata().is_ok_and(|m| m.is_file() && m.len() < 256 * 1024) && let Ok(b) = fs::read(f.path()) { icons.set(&f.file_name().to_string_lossy(), b64(&b)); }
    }
    year_log().save(); let year = load_json(&data_file(YEAR), V::Null, true);
    let created = QDateTime::currentDateTime().toString_s("yyyy-MM-ddTHH:mm:ss");
    dict! {"v" => 1, "created" => created, "items" => &p.items, "recent" => &p.recent, "history" => &p.history, "settings" => &p.settings, "vault" => vault().map(|v| v.data()),
        "icons" => icons, "bookmarks" => Bookmarks::items(), "highlights" => &p.highlights, "readlater" => &p.readlater,
        "year" => year, "watched" => load_json(&data_file(WATCHED), V::Null, true), "board" => load_json(&data_file(BOARD), V::Null, true), "board_images" => board_images()}.into()
}
/// Tekst pytania przed przywróceniem.
pub fn restore_question(d: &V) -> String {
    format!("Kopia z {}: kafelki {}, hasła {}.\n\nObecne kafelki, ustawienia, karty, historia i hasła zostaną zastąpione. Luna uruchomi się ponownie. Kontynuować?",
        d.get("created").s_or("?").replace('T', " "), d.get("items").l().len(), d.get("vault").get("logins").l().len())
}
/// Zapis przywróconych danych na dysk; hasła szyfrowane od nowa kluczem tego komputera. Potem trzeba uruchomić Lunę ponownie.
pub fn apply_backup(d: &V) {
    let list = |k: &str| V::from(d.get(k).l()); let st = d.get("settings").d().copy(); st.set("running", false);   // kopia powstała przy otwartej Lunie – to nie awaria
    if let Some(s) = st.get("sync").dict() {   // tożsamość w synchronizacji zostaje na tamtym komputerze (dwa takie same identyfikatory
        // nadpisywałyby sobie jeden plik); folder i włączenie wracają z kopii
        st.set("sync", s.items().into_iter().filter(|(k, _)| !["device", "name", "seen", "state", "met", "last_read", "last_write"].contains(&&**k)).collect::<Dict>());
    }
    for (f, v) in [(data_path(), list("items")), (recent_path(), list("recent")), (hist_path(), list("history")), (settings_path(), st.into())] { write_json(&f, v); }
    // starsze kopie ich nie mają – wtedy obecne zostają
    if d.get("bookmarks").list().is_some() { write_json(&bookmarks_path(), d.get("bookmarks")); }
    if d.get("highlights").dict().is_some() { write_json(&data_file(".luna_zakreslenia.json"), d.get("highlights")); }
    if d.get("readlater").list().is_some() { write_json(&data_file(".luna_do_przeczytania.json"), d.get("readlater")); }
    if d.get("year").dict().is_some() { write_json(&data_file(YEAR), d.get("year")); }
    if d.get("watched").list().is_some() { write_json(&data_file(WATCHED), d.get("watched")); }
    if d.get("board").dict().is_some() {
        write_json(&data_file(BOARD), d.get("board")); let dir = data_file(".luna_tablica"); let _ = fs::create_dir_all(&dir); for (n, v) in d.get("board_images").d().items() { if board_image(&n) && let Some(b) = v.str().and_then(unb64) { let _ = fs::write(dir.join(&*n), b); } }
    }
    let icons = icons_dir(); let _ = fs::create_dir_all(&icons);
    for (n, v) in d.get("icons").d().items() {
        // tylko proste nazwy plików (bez ścieżek)
        if !n.is_empty() && !n.chars().all(|c| c == '.') && n.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-')) && let Some(b) = v.str().and_then(unb64) { let _ = fs::write(icons.join(&*n), b); }
    }
    if let (Some(v), Some(x)) = (vault(), d.get("vault").dict()) { v.replace_data(&x); v.save(); }
    set_frozen_data(true);
}
