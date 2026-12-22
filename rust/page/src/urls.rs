//! Adresy: pochodzenie, ta sama witryna, czysty link (bez parametrów śledzących), składanie i rozkładanie jak w `urllib`.
use crate::shield;
use luna_base::quote_plus;
use luna_core::qt::*;
use regex::Regex;
use std::sync::LazyLock;
use unicode_normalization::{UnicodeNormalization, char::canonical_combining_class};

/// `origin_of(url)`: protokół, serwer i port.
pub fn origin_of(url: &str) -> String { let u = QUrl::new_s(url); let p = u.port(); format!("{}://{}", u.scheme(), u.host()) + &if p > 0 { format!(":{p}") } else { String::new() } }
/// Czy dwa adresy należą do tej samej witryny (lista sufiksów publicznych: login.bank.pl i bank.pl – tak,
/// jan.github.io i ewa.github.io – nie). Bez wczytanej listy liczy się tylko ten sam serwer.
pub fn same_site(a: &str, b: &str) -> bool {
    let (a, b) = (QUrl::new_s(a), QUrl::new_s(b)); let (ha, hb) = (a.host().to_lowercase(), b.host().to_lowercase());
    if ha.is_empty() || a.scheme() != b.scheme() { return false; }
    if ha == hb { return true; }
    let Some(s) = shield().filter(|s| s.has_psl()) else { return false }; let r = s.registrable(&ha); r == s.registrable(&hb) && r != s.public_suffix(&r)
}
/// Do wyszukiwania: małe litery bez polskich znaków („Tłumacz” ~ „tlumacz”).
pub fn fold(s: &str) -> String { s.to_lowercase().replace('ł', "l").nfkd().filter(|c| canonical_combining_class(*c) == 0).collect() }

/// `urllib.parse.unquote`
pub fn unquote(s: &str) -> String {
    let mut o = String::with_capacity(s.len()); let mut run = vec![]; let b = s.as_bytes(); let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii() { o.push_str(&String::from_utf8_lossy(&run)); run.clear(); let n = s[i..].chars().next().map_or(1, char::len_utf8); o.push_str(&s[i..i + n]); i += n; continue; }
        if b[i] == b'%' && let Some(h) = b.get(i + 1..i + 3).filter(|h| h.iter().all(u8::is_ascii_hexdigit)) { run.push(h.iter().fold(0, |a, c| a * 16 + (*c as char).to_digit(16).unwrap_or(0) as u8)); i += 3; } else { run.push(b[i]); i += 1; }
    }
    o.push_str(&String::from_utf8_lossy(&run)); o
}
pub fn unquote_plus(s: &str) -> String { unquote(&s.replace('+', " ")) }
/// `parse_qsl(q, keep_blank_values)`
pub fn parse_qsl(q: &str, blank: bool) -> Vec<(String, String)> {
    q.split('&').filter(|x| !x.is_empty()).filter_map(|x| { let (k, v) = x.split_once('=').unwrap_or((x, "")); (blank || !v.is_empty()).then(|| (unquote_plus(k), unquote_plus(v))) }).collect()
}
struct Parts { scheme: String, netloc: String, path: String, query: String, fragment: String }
/// `urlsplit`; None – ValueError.
fn urlsplit(url: &str) -> Option<Parts> {
    let u = url.trim_start_matches(|c| c <= ' ').replace(['\t', '\r', '\n'], ""); let (mut scheme, mut u, mut netloc) = (String::new(), u.as_str(), "");
    if let Some(i) = u.find(':') && i > 0 && u.as_bytes()[0].is_ascii_alphabetic() && u[..i].bytes().all(|c| c.is_ascii_alphanumeric() || b"+-.".contains(&c)) { scheme = u[..i].to_ascii_lowercase(); u = &u[i + 1..]; }
    if let Some(r) = u.strip_prefix("//") {
        (netloc, u) = r.split_at(r.find(['/', '?', '#']).unwrap_or(r.len())); let (a, b) = (netloc.contains('['), netloc.contains(']'));
        if a != b || (a && !bracketed(netloc)) { return None; }
    }
    let (u, fragment) = u.split_once('#').unwrap_or((u, "")); let (path, query) = u.split_once('?').unwrap_or((u, ""));
    if !netloc.is_ascii() { let n = netloc.replace(['@', ':', '#', '?'], ""); let k: String = n.nfkc().collect(); if n != k && k.contains(['/', '?', '#', '@', ':']) { return None; } }
    Some(Parts { scheme, netloc: netloc.into(), path: path.into(), query: query.into(), fragment: fragment.into() })
}
fn bracketed(netloc: &str) -> bool {
    let h = netloc.rsplit_once('@').map_or(netloc, |x| x.1);
    let host = match h.split_once('[') { Some((before, r)) => { let (host, port) = r.split_once(']').unwrap_or((r, "")); if !before.is_empty() || !(port.is_empty() || port.starts_with(':')) { return false; } host } None => h.split_once(':').map_or(h, |x| x.0) };
    static F: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[vV][a-fA-F0-9]+\..+$").unwrap());
    if host.starts_with(['v', 'V']) { return F.is_match(host); }
    let (ip, zone) = host.split_once('%').map_or((host, None), |(a, z)| (a, Some(z))); ip.parse::<std::net::Ipv6Addr>().is_ok() && zone.is_none_or(|z| !z.is_empty() && !z.contains('%'))
}
const USES_NETLOC: [&str; 26] = ["ftp", "http", "gopher", "nntp", "telnet", "imap", "wais", "file", "mms", "https", "shttp", "snews", "prospero", "rtsp", "rtsps", "rtspu", "rsync", "svn", "svn+ssh", "sftp", "nfs", "git", "git+ssh", "ws", "wss", "itms-services"];
fn urlunsplit(p: &Parts) -> String {
    let mut u = p.path.clone();
    if !p.netloc.is_empty() || (USES_NETLOC.contains(&p.scheme.as_str()) && (u.is_empty() || u.starts_with('/'))) { if !u.is_empty() && !u.starts_with('/') { u.insert(0, '/'); } u = format!("//{}{u}", p.netloc); }
    else if u.starts_with("//") { u.insert_str(0, "//"); }
    if !p.scheme.is_empty() { u = format!("{}:{u}", p.scheme); }
    if !p.query.is_empty() { u = format!("{u}?{}", p.query); }
    if !p.fragment.is_empty() { u = format!("{u}#{}", p.fragment); }
    u
}
// --- czysty link: bez parametrów śledzących (utm_*, fbclid, gclid…) ---
static TRACK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(utm_[\p{L}\p{N}_]+|fbclid|gclid|dclid|gbraid|wbraid|msclkid|mc_eid|mc_cid|yclid|_hsenc|_hsmi|igshid|igsh|si|ref_src|ref_url|spm|scm|_ga|_gl|vero_id|oly_[\p{L}\p{N}_]+|wickedid|twclid|ttclid|srsltid)\n?$").unwrap());
/// Adres bez parametrów śledzących; pozostałe parametry zostają znak w znak (np. polskie litery w ISO-8859-2).
pub fn clean_url(url: &str) -> String {
    let Some(mut p) = urlsplit(url) else { return url.into() };
    p.query = p.query.split('&').filter(|x| !TRACK.is_match(&unquote_plus(x.split('=').next().unwrap_or("")))).collect::<Vec<_>>().join("&"); urlunsplit(&p)
}
/// Dawna postać (przekodowane parametry) – pod takimi kluczami są zapisane starsze zakreślenia.
pub fn clean_url_old(url: &str) -> String {
    let Some(mut p) = urlsplit(url) else { return url.into() };
    p.query = parse_qsl(&p.query, true).iter().filter(|x| !TRACK.is_match(&x.0)).map(|(k, v)| format!("{}={}", quote_plus(k), quote_plus(v))).collect::<Vec<_>>().join("&"); urlunsplit(&p)
}
