//! Adresy, skróty aplikacji („yt kot”), miasta i odmiana słów.
use crate::*;
use luna_core::{qt::*, *};
use regex::Regex;
use sha1::{Digest, Sha1};
use std::{path::PathBuf, sync::LazyLock};

/// (nazwa aplikacji, adres, zapytanie) dla „yt kot” / „ig #morze” / „tt @ktoś” / samego „yt”; None – zwykły tekst.
pub fn app_match(text: &str) -> Option<(String, String, String)> {
    let t = text.trim_start_matches(is_space); let (w, rest) = t.split_once(is_space).unwrap_or((t, "")); let q = strip(rest);
    if w.is_empty() || w.contains("://") || !feature_on("app_keywords") { return None; }
    let app = txt::APPS().get(txt::APP_KEYWORDS().get(&w.to_lowercase()).str()?);
    let (name, home, search, user, tag) = (app.at(0).s(), app.at(1).s(), app.at(2).s(), app.at(3).s(), app.at(4).s());
    if q.is_empty() { return Some((name, home, String::new())); }
    let one = !q.contains(' ') && q.chars().count() > 1;
    if let Some(u) = q.strip_prefix('@') && !user.is_empty() && one { return Some((name, user.replace("{u}", &quote(u, "._-")), q.into())); }
    if let Some(u) = q.strip_prefix('#') && !tag.is_empty() && one { return Some((name, tag.replace("{t}", &quote(u, "._-")), q.into())); }
    // jedno przejście, żeby „{p}” wpisane przez użytkownika nie zostało podmienione
    let url = search.split("{q}").map(|x| x.replace("{p}", &quote(q, ""))).collect::<Vec<_>>().join(&quote_plus(q));
    Some((name, url, q.into()))
}

/// Wybrana wyszukiwarka (`CURRENT[0]`).
pub fn current_engine() -> String { txt::CURRENT().at(0).s() }
pub fn set_current_engine(name: &str) { txt::CURRENT().l().set(0, name) }

/// Tekst z paska adresu → adres strony albo wyszukiwania.
pub fn normalize(text: &str) -> String {
    static KEEP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?i:data:[\w/+.-]+[;,]|blob:https?|about:\w|view-source:)[^\s\x1c-\x1f]*$").unwrap());
    static LOCAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?i:(localhost|127\.0\.0\.1|\[::1\])(:\d{1,5})?([/?#][^\s\x1c-\x1f]*)?|[a-z][\w-]*:\d{2,5}(/[^\s\x1c-\x1f]*)?)$").unwrap());
    let text = strip(text);
    if let Some(a) = app_match(text) { return a.1; }
    if text.contains("://") || KEEP.is_match(text) { return text.into(); }
    if LOCAL.is_match(text) { return format!("http://{text}"); }   // serwer na tym komputerze albo „nazwa:port” w sieci domowej – to adres, nie szukanie
    if text.contains(' ') || !text.contains('.') { return search_url(&String::from_utf8_lossy(&QUrl::toPercentEncoding(text))); }
    format!("https://{text}")
}

pub fn icon_path(url: &str) -> PathBuf { icons_dir().join(host_of(url) + ".png") }
thread_local! { static ICONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
/// Zmienia się po każdym zapisie ikony strony – gotowe ikony trzymane w pamięci wiedzą wtedy, że trzeba je wczytać od nowa.
pub fn icons_version() -> u64 { ICONS.with(|x| x.get()) }
pub fn icon_saved() { ICONS.with(|x| x.set(x.get() + 1)) }

/// Tryb skupienia: `txt::FOCUS()` = {"until": do kiedy, "held": ile powiadomień stron wstrzymano}.
pub fn focus_active() -> bool { txt::FOCUS().get("until").f() > now() }

pub fn thumb_path(url: &str) -> PathBuf { let h: String = Sha1::digest(url.as_bytes()).iter().map(|b| format!("{b:02x}")).collect(); thumbs_dir().join(format!("{}.jpg", &h[..24])) }

/// Klucz notatki: host + ścieżka (bez parametrów i kotwicy).
pub fn note_key(url: &str) -> String { let u = QUrl::new_s(url); let h = u.host(); if h.is_empty() { return h; } let l = h.to_lowercase(); l.strip_prefix("www.").unwrap_or(&l).to_owned() + u.path().trim_end_matches('/') }

/// „Województwo śląskie” → „Śląskie” (krótko, do nagłówka widgetu).
pub fn short_region(admin1: &str) -> String { let a = strip(admin1); a.strip_prefix("Województwo ").unwrap_or(a).split('-').map(upper_first).collect::<Vec<_>>().join("-") }

/// Wyniki geokodowania Open-Meteo → lista miejscowości bez powtórzeń (ta sama nazwa i region w promieniu ~10 km).
pub fn city_results(j: &V) -> Vec<Dict> {
    let mut out: Vec<Dict> = vec![];
    for r in j.get("results").l().iter().filter_map(|r| r.dict()) {
        let (Some(lat), Some(lon)) = (py_to_float(&r.get("latitude")), py_to_float(&r.get("longitude"))) else { continue };
        let c = dict! {"name" => or(r.get("name"), "?"), "region" => short_region(&r.get("admin1").s()), "admin1" => or(r.get("admin1"), ""),
            "admin2" => or(r.get("admin2"), ""), "country" => or(or(r.get("country"), r.get("country_code")), ""), "cc" => r.get("country_code").s().to_uppercase(),
            "lat" => lat, "lon" => lon, "pop" => or(r.get("population"), 0)};
        if out.iter().any(|o| o.get("name") == c.get("name") && o.get("admin1") == c.get("admin1") && (o.get("lat").f() - lat).abs() < 0.1 && (o.get("lon").f() - lon).abs() < 0.15) { continue; }
        out.push(c);
    }
    out
}
/// Nazwa do listy wyboru: miasto i województwo (w Polsce) albo miasto i region (za granicą).
pub fn city_title(c: &Dict) -> String {
    let (n, r) = (c.get("name").text(), c.get("region"));
    if !r.truthy() { n } else if c.get("cc") == "PL" { format!("{n}, Woj. {}", r.text()) } else { format!("{n}, {}", r.text()) }
}
/// Opis pod nazwą: powiat, kraj, współrzędne (województwo / region jest już w nazwie).
pub fn city_details(c: &Dict) -> String {
    let mut parts = vec![]; let a2 = c.get("admin2");
    if a2.truthy() && a2 != c.get("name") { parts.push(split_ws(&a2.text()).iter().map(|w| w.split('-').map(upper_first).collect::<Vec<_>>().join("-")).collect::<Vec<_>>().join(" ")); }
    if c.get("admin1").truthy() && !c.get("region").truthy() { parts.push(c.get("admin1").text()); }
    if c.get("country").truthy() { parts.push(c.get("country").text()); }
    let (lat, lon) = (c.get("lat").f(), c.get("lon").f());
    let n = |x: f64| if x.is_nan() { "nan".into() } else { format!("{:.2}", x.abs()) };
    parts.push(format!("{}°{} {}°{}", n(lat), if lat >= 0.0 { 'N' } else { 'S' }, n(lon), if lon >= 0.0 { 'E' } else { 'W' }).replace('.', ","));
    parts.join(" · ")
}

/// Odmiana po liczebniku: 1 karta, 2–4 karty, 5 kart, 12 kart, 22 karty.
pub fn odm<'a>(n: i64, one: &'a str, few: &'a str, many: &'a str) -> &'a str { if n == 1 { one } else if (2..=4).contains(&n.rem_euclid(10)) && !(12..=14).contains(&n.rem_euclid(100)) { few } else { many } }
/// „przed chwilą”, „5 min temu”, „3 godz. temu”, „2 dni temu”.
pub fn ago(sec: i64) -> String { match sec { ..60 => "przed chwilą".into(), ..3600 => format!("{} min temu", sec / 60), ..86400 => format!("{} godz. temu", sec / 3600), _ => { let d = sec / 86400; format!("{d} {} temu", odm(d, "dzień", "dni", "dni")) } } }
pub fn plural(n: i64) -> &'static str { odm(n, "aplikacja", "aplikacje", "aplikacji") }
