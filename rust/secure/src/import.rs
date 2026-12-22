//! Import z Brave / Chrome / Edge / Vivaldi / Opery: zakładki, historia, hasła (Windows) oraz hasła z pliku CSV.
use crate::{crypto::{aes_gcm_decrypt, dpapi}, util::unb64};
use luna_core::{Dict, V, dict, qt::QUrl};
use rusqlite::{Connection, types::ValueRef};
use std::{fs, path::{Path, PathBuf}};

/// `origin_of(url)`: „https://host[:port]”.
pub fn origin_of(url: &str) -> String { let u = QUrl::new_s(url); let p = u.port(); format!("{}://{}", u.scheme(), u.host()) + &if p > 0 { format!(":{p}") } else { String::new() } }

#[derive(Clone, Debug, PartialEq)]
pub struct BrowserProfile { pub label: String, pub root: PathBuf, pub profile: PathBuf }
fn json(p: &Path) -> Option<V> { fs::read(p).ok().and_then(|b| String::from_utf8(b).ok()).and_then(|t| luna_base::json_loads(&t)) }
/// Zainstalowane przeglądarki na bazie Chromium i ich profile.
pub fn chromium_profiles() -> Vec<BrowserProfile> { let e = |k| PathBuf::from(std::env::var_os(k).unwrap_or_default()); profiles_in(&e("LOCALAPPDATA"), &e("APPDATA")) }
fn profiles_in(local: &Path, roam: &Path) -> Vec<BrowserProfile> {
    let mut out = vec![];
    for b in luna_base::txt::CHROMIUM_BROWSERS().l().iter() {
        let name = b.at(0).s(); let opera = name == "Opera";
        let root = if opera { roam.join("Opera Software").join("Opera Stable") } else { b.at(1).l().strs().iter().fold(local.to_owned(), |p, x| p.join(x)).join("User Data") };
        if !root.is_dir() { continue; }
        let names = json(&root.join("Local State")).unwrap_or_default().get("profile").get("info_cache"); let file = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let mut c: Vec<PathBuf> = if opera { vec![root.clone()] } else { fs::read_dir(&root).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| { let n = file(p); p.is_dir() && (n == "Default" || n.starts_with("Profile ")) }).collect() };
        c.sort_by_key(|p| if cfg!(windows) { p.to_string_lossy().to_lowercase() } else { p.to_string_lossy().into_owned() });
        for p in c {
            if !["Bookmarks", "History", "Login Data"].iter().any(|f| p.join(f).exists()) { continue; }
            let n = file(&p); let label = if opera { name.clone() } else { format!("{name} – {}", names.get(&n).get("name").s_or(&n)) }; out.push(BrowserProfile { label, root: root.clone(), profile: p });
        }
    }
    out
}

/// Zakładki profilu: `[{title, url, folder}]`.
pub fn import_bookmarks(profile: &Path) -> Vec<Dict> {
    fn walk(n: &V, folder: &str, out: &mut Vec<Dict>) {
        if n.get("type") == *"url" {
            let u = n.get("url").s(); if u.starts_with("http://") || u.starts_with("https://") { let t = n.get("name").s(); out.push(dict! {"title" => if t.is_empty() { u.clone() } else { t }, "url" => u, "folder" => folder}); }
        } else if n.get("type") == *"folder" {
            let sub = format!("{folder}{}{}", if folder.is_empty() { "" } else { " / " }, n.get("name").s()); for c in n.get("children").l().iter() { walk(&c, &sub, out); }
        }
    }
    let mut out = vec![];
    for (k, n) in json(&profile.join("Bookmarks")).unwrap_or_default().get("roots").d().items() {
        let f = match &*k { "bookmark_bar" => "Pasek zakładek", "other" => "Inne zakładki", "synced" => "Zakładki na telefonie", x => x };
        for c in n.get("children").l().iter() { walk(&c, f, &mut out); }
    }
    out
}

fn text(v: ValueRef) -> String { match v { ValueRef::Text(b) | ValueRef::Blob(b) => String::from_utf8_lossy(b).into_owned(), ValueRef::Integer(i) => i.to_string(), ValueRef::Real(f) => f.to_string(), ValueRef::Null => String::new() } }
/// Zapytanie na tymczasowej kopii bazy (tamta przeglądarka może ją trzymać otwartą). Kopia jest usuwana zawsze, także
/// po błędzie – baza haseł innej przeglądarki nie może zostać w katalogu tymczasowym.
fn query<T>(db: &Path, sql: &str, f: impl Fn(&rusqlite::Row) -> rusqlite::Result<T>) -> Result<Vec<T>, String> {
    let e = |e: rusqlite::Error| e.to_string(); let dir = tempfile::Builder::new().prefix("luna_imp_").tempdir().map_err(|e| e.to_string())?;
    let copy = dir.path().join("db"); fs::copy(db, &copy).map_err(|e| e.to_string())?;
    let c = Connection::open(&copy).map_err(e)?; let r: rusqlite::Result<Vec<T>> = (|| { let mut s = c.prepare(sql)?; s.query_map([], |r| f(r))?.collect() })();
    let _ = c.close(); let _ = dir.close(); r.map_err(e)
}
/// Ostatnie strony: `[{name, url, t}]`.
pub fn import_history(profile: &Path, limit: usize) -> Result<Vec<Dict>, String> {
    let p = profile.join("History"); if !p.exists() { return Ok(vec![]); }
    query(&p, &format!("SELECT url, title, last_visit_time FROM urls WHERE hidden=0 AND url LIKE 'http%' ORDER BY last_visit_time DESC LIMIT {limit}"), |r| {
        let lv = match r.get_ref(2)? { ValueRef::Integer(i) => i as f64, ValueRef::Real(f) => f, _ => 0.0 };
        Ok(dict! {"name" => text(r.get_ref(1)?).chars().take(200).collect::<String>(), "url" => text(r.get_ref(0)?), "t" => (lv / 1e6 - 11644473600.0).max(0.0) as i64})
    })
}
/// (`[{origin, user, pw}]`, liczba pominiętych v20). v10/v11: AES-GCM kluczem z „Local State” (DPAPI); v20 (szyfrowanie związane
/// z aplikacją, nowy Chrome) da się odczytać tylko w tamtej przeglądarce → eksport CSV.
pub fn import_passwords(root: &Path, profile: &Path) -> Result<(Vec<Dict>, usize), String> {
    let p = profile.join("Login Data"); if !p.exists() { return Ok((vec![], 0)); }
    let enc = json(&root.join("Local State")).and_then(|v| unb64(v.get("os_crypt").get("encrypted_key").str()?)).ok_or("brak klucza w pliku Local State")?;
    let key = dpapi(enc.strip_prefix(b"DPAPI").unwrap_or(&enc), false)?;
    let rows = query(&p, "SELECT origin_url, username_value, password_value FROM logins WHERE blacklisted_by_user=0", |r| Ok((text(r.get_ref(0)?), text(r.get_ref(1)?), match r.get_ref(2)? { ValueRef::Blob(b) | ValueRef::Text(b) => b.to_vec(), _ => vec![] })))?;
    let (mut out, mut v20) = (vec![], 0);
    for (origin, user, pv) in rows {
        let pw = match pv.get(..3) {
            Some(b"v20") => { v20 += 1; continue; }
            Some(b"v10" | b"v11") if pv.len() >= 31 => aes_gcm_decrypt(&key, &pv[3..15], &pv[15..pv.len() - 16], &pv[pv.len() - 16..]),
            _ if pv.is_empty() => continue,
            _ => dpapi(&pv, false),   // bardzo stare wersje
        };
        if let Some(pw) = pw.ok().and_then(|b| String::from_utf8(b).ok()).filter(|p| !p.is_empty() && !origin.is_empty()) { out.push(dict! {"origin" => origin_of(&origin), "user" => user, "pw" => pw}); }
    }
    Ok((out, v20))
}
/// Eksport haseł z Chrome/Brave/Edge/Firefox (kolumny name/url/username/password).
pub fn import_passwords_csv(path: &Path) -> Result<Vec<Dict>, String> {
    let t = String::from_utf8(fs::read(path).map_err(|e| crate::util::os_text(&e))?).map_err(|_| "plik nie jest zapisany w UTF-8")?;
    let mut r = csv::ReaderBuilder::new().flexible(true).from_reader(t.strip_prefix('\u{feff}').unwrap_or(&t).as_bytes());
    let head: Vec<String> = r.headers().map_err(|e| e.to_string())?.iter().map(|h| h.trim().to_lowercase()).collect(); let mut out = vec![];
    for row in r.records() {
        let row = row.map_err(|e| e.to_string())?; let get = |k: &str| head.iter().rposition(|h| h == k).and_then(|i| row.get(i)).unwrap_or("");
        let or = |a: &str, b: &str| if get(a).is_empty() { get(b).to_owned() } else { get(a).to_owned() }; let (url, pw) = (or("url", "origin"), get("password"));
        if (url.starts_with("http://") || url.starts_with("https://")) && !pw.is_empty() { out.push(dict! {"origin" => origin_of(&url), "user" => or("username", "login"), "pw" => pw}); }
    }
    Ok(out)
}

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn profile_przegladarek() {
        let d = tempfile::tempdir().unwrap(); let (l, r) = (d.path().join("l"), d.path().join("r")); let c = l.join("Google/Chrome/User Data");
        for p in ["Default", "Profile 2", "Profile 1", "System Profile"] { fs::create_dir_all(c.join(p)).unwrap(); fs::write(c.join(p).join("Bookmarks"), "{}").unwrap(); }
        fs::write(c.join("Local State"), r#"{"profile":{"info_cache":{"Default":{"name":"Żaneta"},"Profile 1":{}}}}"#).unwrap(); fs::create_dir_all(r.join("Opera Software/Opera Stable")).unwrap(); fs::write(r.join("Opera Software/Opera Stable/History"), "").unwrap();
        assert_eq!(profiles_in(&l, &r).iter().map(|p| p.label.clone()).collect::<Vec<_>>(), ["Chrome – Żaneta", "Chrome – Profile 1", "Chrome – Profile 2", "Opera"]);
    }
}
