//! Zasoby zastępcze (surrogates) dla przekierowań $redirect / $redirect-rule. Serwowane tylko z tej listy, nigdy po nazwie pliku z adresu.
use crate::{netfilter::RT, pliki, py, tabele::{LIBS, RES, RES_ALIASES, Src}};
use rustc_hash::FxHashMap;
use std::sync::LazyLock;

const JS: &str = "application/javascript";
/// Zarezerwowana dyrektywa bez przekierowania (unieważnia inne redirect-rule).
pub const NONE: &str = "none";
type Table = FxHashMap<&'static str, (&'static str, &'static [u8])>;
static TABLE: LazyLock<Table> = LazyLock::new(|| RES.iter().filter_map(|(n, m, s)| Some((*n, (*m, match s { Src::Bytes(b) => *b, Src::File(f) => pliki::RES.iter().find(|x| x.0 == *f)?.1 })))).collect());
static ALIASES: LazyLock<FxHashMap<&str, &str>> = LazyLock::new(|| RES_ALIASES.iter().copied().collect());
static BY_FILE: LazyLock<FxHashMap<&str, &[(Option<&str>, Option<&str>, &str)]>> = LazyLock::new(|| LIBS.iter().copied().collect());

/// Wszystkie przyjmowane nazwy, razem z "none".
pub fn names() -> impl Iterator<Item = &'static str> { RES.iter().map(|x| x.0).chain(RES_ALIASES.iter().map(|x| x.0)).chain([NONE]) }
/// Nazwa kanoniczna; przyjmuje przedrostek `abp-resource:` i końcówkę priorytetu `:N`.
pub fn canonical(name: &str) -> Option<&'static str> {
    let n = py::strip(name); let mut n = n.strip_prefix("abp-resource:").unwrap_or(n);
    loop {
        if let Some((k, _)) = TABLE.get_key_value(n) { return Some(k); } if let Some(a) = ALIASES.get(n) { return Some(a); }
        match n.rfind(':').filter(|i| *i > 0) { Some(i) if { let d = n[i + 1..].trim_start_matches('-'); !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) } => { n = py::strip(&n[..i]); n = n.strip_prefix("abp-resource:").unwrap_or(n); } _ => return (n == NONE).then_some(NONE) }
    }
}
/// (typ MIME, treść); None = nieznana nazwa albo "none".
pub fn get(name: &str) -> Option<(&'static str, &'static [u8])> { TABLE.get(canonical(name)?).copied() }
/// Treść JS zasobu; None, gdy to nie skrypt.
pub fn script_body(name: &str) -> Option<&'static str> { get(name).filter(|r| r.0 == JS).and_then(|r| std::str::from_utf8(r.1).ok()) }

fn path_of(url: &str) -> (String, String) {
    let rest = url.find("://").map_or(url, |i| &url[i + 3..]); let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let host = host.rfind('@').map_or(host, |i| &host[i + 1..]);
    let host = if host.starts_with('[') { &host[..host.find(']').map_or(0, |i| i + 1)] } else { &host[..host.find(':').unwrap_or(host.len())] };
    let path = path[..path.find(['?', '#']).unwrap_or(path.len())].to_lowercase();
    (host.to_lowercase().trim_end_matches('.').to_owned(), if path.is_empty() { "/".into() } else { path })
}
/// Domyślny zasób dla zablokowanego zapytania danego typu (None = zwykła blokada).
pub fn default_for(rtype: u8, url: &str) -> Option<&'static str> {
    Some(match rtype {
        RT::SCRIPT => "noop.js", RT::SUBDOCUMENT => "noop.html", RT::STYLESHEET => "noop.css", RT::XHR => "noop.txt",
        RT::IMAGE => { let p = path_of(url).1; if !url.is_empty() && (p.ends_with(".ico") || p.contains("favicon")) { "32x32.png" } else { "2x2.png" } }   // naturalWidth >= 2 (sondy obrazkowe)
        RT::MEDIA => { let p = path_of(url).1; if [".mp3", ".m4a", ".aac", ".ogg", ".oga", ".opus", ".wav", ".flac", ".weba"].iter().any(|e| p.ends_with(e)) { "noop-0.1s.mp3" } else { "noop-1s.mp4" } }
        _ => return None,
    })
}
/// Zasób zastępczy znanej biblioteki (gpt.js, adsbygoogle.js, analytics.js…); podany `rtype` inny niż SCRIPT → None.
pub fn known_library(url: &str, rtype: Option<u8>) -> Option<&'static str> {
    if rtype.is_some_and(|r| r != RT::SCRIPT) { return None; }
    let (host, path) = path_of(url); let c = BY_FILE.get(path.rsplit('/').next()?)?;
    c.iter().find(|(s, p, _)| s.is_none_or(|s| host == s || host.strip_suffix(s).is_some_and(|h| h.ends_with('.'))) && p.is_none_or(|p| path.contains(p))).map(|x| x.2)
}
