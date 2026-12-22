//! Filtry sieciowe w stylu uBO. `compile_network` działa w podprocesie kompilatora, `NetEngine` w wątku okna.
//!
//! Zbiory: B (blokada), E (wyjątki), R (przekierowania), RE (wyjątki przekierowań), P (removeparam), PE (wyjątki removeparam),
//! F (flagi strony z wyjątków). Zwykłe `||host^` to same skróty nazw hostów. Każdy filtr leży w jednym indeksie: host, token,
//! domena strony albo (bez punktu zaczepienia) typ zapytania.
use crate::{bin::*, py, pyre::PyRe, tabele};
use indexmap::IndexMap;
use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use std::{borrow::Cow, rc::Rc, sync::{Arc, LazyLock, Mutex, OnceLock}};

/// Typy zapytań.
#[allow(non_snake_case)] pub mod RT { pub const DOCUMENT: u8 = 1; pub const SUBDOCUMENT: u8 = 2; pub const STYLESHEET: u8 = 3; pub const SCRIPT: u8 = 4; pub const IMAGE: u8 = 5; pub const FONT: u8 = 6; pub const OBJECT: u8 = 7; pub const MEDIA: u8 = 8; pub const XHR: u8 = 9; pub const PING: u8 = 10; pub const WEBSOCKET: u8 = 11; pub const OTHER: u8 = 12; pub const POPUP: u8 = 13; }
/// Bity `page_flags`.
pub const GHIDE: u8 = 1; pub const SHIDE: u8 = 2; pub const EHIDE: u8 = 4; pub const DOC: u8 = 8; pub const JS_OFF: u8 = 16;

const DOC_BIT: u16 = 1 << RT::DOCUMENT; const POPUP_BIT: u16 = 1 << RT::POPUP;
const ALL_NET: u16 = 0b1_1111_1111_1100; const ALL: u16 = ALL_NET | DOC_BIT | POPUP_BIT;
fn type_of(n: &str) -> Option<u8> {
    use RT::*;
    Some(match n { "script" => SCRIPT, "image" => IMAGE, "stylesheet" | "css" => STYLESHEET, "xmlhttprequest" | "xhr" => XHR, "subdocument" | "frame" => SUBDOCUMENT, "media" => MEDIA, "font" => FONT,
        "object" | "object-subrequest" => OBJECT, "ping" | "beacon" => PING, "websocket" => WEBSOCKET, "other" => OTHER, "document" | "doc" => DOCUMENT, "popup" => POPUP, _ => return None })
}
/// Opcje znane, ale nie do zastosowania w Qt (filtr jest pomijany i liczony).
const UNSUPPORTED: &[&str] = &["csp", "header", "permissions", "replace", "urlskip", "uritransform", "ipaddress", "inline-script", "inline-font", "cname", "rewrite", "popunder", "genericblock", "webrtc", "top", "requestheader",
    "removeheader", "stealth", "cookie", "jsinject", "urlblock", "content", "extension", "app", "network", "hls", "jsonprune", "referrerpolicy", "redirect-url", "xmlprune", "responseheader", "elemhide-only"];
fn method_bit(m: &str) -> Option<u32> {
    const T: [(&str, u32); 8] = [("get", 1), ("post", 2), ("head", 4), ("put", 8), ("delete", 16), ("options", 32), ("patch", 64), ("connect", 128)];
    T.iter().find(|x| x.0.eq_ignore_ascii_case(m)).map(|x| x.1)
}
const P1: u8 = 1; const P3: u8 = 2; const S1: u8 = 4; const S3: u8 = 8; const IMP: u8 = 16; const DSLOW: u8 = 32; const TSLOW: u8 = 64;
const HOST: u8 = 1; const LEFT: u8 = 2; const RIGHT: u8 = 4;
const REGEX_CAP: usize = 2048; const TOKEN_CAP: usize = 4096;
const RP_CAP: usize = 8192;   // dłuższych adresów removeparam nie rusza (ograniczona praca w wątku okna)

/// Alias → nazwa kanoniczna zasobu; None = nieznana.
pub fn canonical_redirect(name: &str, known: Option<&Known>) -> Option<String> {
    static T: LazyLock<FxHashMap<&str, &str>> = LazyLock::new(|| tabele::REDIRECTS.iter().copied().collect());
    let n = py::strip(name); let n = n.strip_prefix("abp-resource:").unwrap_or(n);
    T.get(n).map(|x| x.to_string()).or_else(|| known.filter(|k| k.contains(n)).map(|_| n.to_owned()))
}
/// Zbiór nazw zasobów, które umiemy podać.
pub type Known = std::collections::HashSet<String>;
/// Domyślny zbiór: nazwy z `resources` sprowadzone do kanonicznych.
pub fn default_known() -> &'static Known { static K: LazyLock<Known> = LazyLock::new(|| crate::resources::names().map(|n| canonical_redirect(n, None).unwrap_or_else(|| n.to_owned())).collect()); &K }

const SLD: [&str; 8] = ["co", "com", "org", "net", "gov", "edu", "ac", "gob"];
/// Przybliżona domena rejestrowana bez Public Suffix List (jak `base_domain` Luny).
pub fn default_registrable(h: &str) -> String {
    if h.is_empty() || is_ip(h) { return h.to_owned(); }
    let p: Vec<&str> = h.trim_matches('.').split('.').collect(); let n = p.len();
    p[n - if n >= 3 && SLD.contains(&p[n - 2]) { 3 } else { n.min(2) }..].join(".")
}
fn is_ip(h: &str) -> bool { h.starts_with('[') || h.contains(':') || h.bytes().last().is_some_and(|b| b.is_ascii_digit()) && h.bytes().all(|b| b.is_ascii_digit() || b == b'.') }
/// (początek, koniec) hosta w adresie.
pub fn host_span(u: &str) -> (usize, usize) {
    let b = u.as_bytes(); let Some(i) = memchr::memmem::find(b, b"://") else { return (0, 0) };
    let mut s = i + 3; let mut e = memchr::memchr3(b'/', b'?', b'#', &b[s..]).map_or(b.len(), |k| s + k);
    if let Some(a) = memchr::memrchr(b'@', &b[s..e]) { s += a + 1; }
    if b.get(s) == Some(&b'[') { return (s, memchr::memchr(b']', &b[s..e]).map_or(e, |k| s + k + 1)); }
    if let Some(k) = memchr::memchr(b':', &b[s..e]) { e = s + k; }
    (s, e)
}
/// Host adresu małymi literami; "" gdy brak.
pub fn host_of(url: &str) -> String { let (s, e) = host_span(url); let h = py::lower(&url[s..e]); if h.starts_with('[') { h.into_owned() } else { h.trim_end_matches('.').to_owned() } }

// ------------------------------------------------------------------ dopasowanie wzorców (liniowe, bez wyrażeń regularnych)
fn nonsep(b: u8) -> bool { b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'%') }
#[derive(Clone, Copy)] struct Seg<'a> { s: &'a [u8], caret: bool }
/// Fragment pasuje dokładnie od `p` → koniec. `^` = znak rozdzielający albo koniec adresu.
#[inline] fn at(u: &[u8], g: Seg, mut p: usize) -> Option<usize> {
    if !g.caret { return u.get(p..)?.starts_with(g.s).then(|| p + g.s.len()); }
    for &c in g.s {
        if c == b'^' { match u.get(p) { None => {} Some(b) if nonsep(*b) => return None, Some(_) => { p += 1; while u.get(p).is_some_and(|b| b & 0xc0 == 0x80) { p += 1 } } } }
        else if u.get(p) == Some(&c) { p += 1 } else { return None }
    }
    Some(p)
}
/// Pierwsze wystąpienie od `p` → koniec.
fn find(u: &[u8], g: Seg, p: usize) -> Option<usize> {
    if p > u.len() { return None; }
    if !g.caret { return memchr::memmem::find(&u[p..], g.s).map(|i| p + i + g.s.len()); }
    let lead = g.s.iter().take_while(|c| **c == b'^').count(); let part = &g.s[lead..]; let part = &part[..memchr::memchr(b'^', part).unwrap_or(part.len())];
    if part.is_empty() { return (p..=u.len()).find_map(|i| if u.get(i).is_some_and(|b| b & 0xc0 == 0x80) { None } else { at(u, g, i) }); }
    let mut q = p;
    while let Some(i) = u.get(q..).and_then(|x| memchr::memmem::find(x, part)) {
        let i = q + i; q = i + 1;
        let mut s = i; let mut ok = true;   // cofnięcie o `lead` znaków
        for _ in 0..lead { if s <= p { ok = false; break; } s -= 1; while s > p && u[s] & 0xc0 == 0x80 { s -= 1 } }
        if ok && let Some(e) = at(u, g, s) { return Some(e); }
    }
    None
}
/// Fragment kończy się dokładnie na końcu adresu i zaczyna nie wcześniej niż w `p`.
fn tail(u: &[u8], g: Seg, p: usize) -> bool {
    if !g.caret { return u.ends_with(g.s) && u.len() - g.s.len() >= p; }
    let z = g.s.iter().rev().take_while(|c| **c == b'^').count(); let n = g.s.len(); let mut st = u.len();
    for k in 0..=n { if k >= n - z && st >= p && at(u, g, st) == Some(u.len()) { return true; } if st == 0 { break; } st -= 1; while st > 0 && u[st] & 0xc0 == 0x80 { st -= 1 } }
    false
}
/// Ile znaków adresu ogląda filtr regex: 2 KB, a przy co najmniej 2 nieograniczonych powtórzeniach 512.
fn re_cap(src: &str) -> usize {
    let (b, mut i, mut n) = (src.as_bytes(), 0, 0); let q = |i: usize| matches!(b.get(i), Some(b'*' | b'+'));
    while i < b.len() { if matches!(b[i], b'.' | b']') && q(i + 1) { n += 1; i += 2 } else if b[i] == b'\\' && b.get(i + 1).is_some_and(|c| b"DSWdsw".contains(c)) && q(i + 2) { n += 1; i += 3 } else { i += 1 } }
    if n >= 2 { 512 } else { REGEX_CAP }
}
fn cut(s: &str, n: usize) -> &str { if s.len() <= n { return s; } if s.is_ascii() { return &s[..n]; } s.char_indices().nth(n).map_or(s, |x| &s[..x.0]) }
/// Zapis JavaScript → Python: `(?<nazwa` i `[^]`.
fn js2py(src: &str) -> String {
    let mut o = String::with_capacity(src.len() + 8); let mut r = src;
    while let Some(i) = r.find("(?<") { o.push_str(&r[..i]); r = &r[i + 3..]; o.push_str(if r.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') { "(?P<" } else { "(?<" }); }
    o.push_str(r); o.replace("[^]", r"[\s\S]")
}
/// Wyrażenie z filtra (składnia JS sprowadzona do Pythona); None = niepoprawne.
pub fn filter_regex(src: &str, match_case: bool) -> Option<PyRe> { PyRe::new(&js2py(src), !match_case) }

// ------------------------------------------------------------------ rozbiór filtra
/// Powód pominięcia wiersza: rodzaj ("comment", "cosmetic", "unsupported", "unknown", "invalid") i opis.
#[derive(Debug, Clone, PartialEq)] pub struct Skip(pub &'static str, pub String);
fn skip<T>(k: &'static str, w: &str) -> Result<T, Skip> { Err(Skip(k, w.to_owned())) }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub enum Role { B, E, R, RE, P, PE, F }
pub const SETS: [&str; 7] = ["B", "E", "R", "RE", "P", "PE", "F"];
#[derive(Debug, Clone, PartialEq, Eq, Hash)] pub enum Pat { All, Host(Rc<str>), Lit(Rc<str>), Wild(u8, Rc<str>), Re(Rc<str>, bool) }
#[derive(Debug, Clone, PartialEq, Eq, Hash)] pub enum Extra { None, Redirect(Rc<str>, i64), Name(Rc<str>), Param { key: Rc<str>, mode: u8, arg: Rc<str>, case: bool }, Flags(u8) }
type Doms = Option<Rc<[Rc<str>]>>;
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Key { exc: bool, pat: Pat, tmask: u16, fl: u8, dpos: Doms, dneg: Doms, tpos: Doms, tneg: Doms, meth: u32, role: Role, extra: Extra }
/// Filtr w czasie kompilacji (jeden wiersz może dać dwa: B+R albo F+E).
#[derive(Debug, Clone)] pub struct Filter { k: Key, hostkey: Option<Rc<str>>, toks: Rc<[String]>, pub text: Rc<str>, has_opts: bool, pub bad: bool }
impl Filter { pub fn role(&self) -> Role { self.k.role } pub fn tmask(&self) -> u16 { self.k.tmask } fn purehost(&self) -> Option<&Rc<str>> { if let Pat::Host(h) = &self.k.pat { Some(h) } else { None } } }

fn optname(o: &str) -> bool { let b = o.strip_prefix('~').unwrap_or(o).as_bytes(); let n = b.iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_' || **c == b'-').count(); n > 0 && matches!(b.get(n), None | Some(b'=')) }
fn split_commas(s: &str) -> Vec<Cow<'_, str>> {
    if !s.contains("\\,") { return s.split(',').map(Cow::from).collect(); }
    let (mut o, mut cur, mut c) = (vec![], String::new(), s.chars().peekable());
    while let Some(x) = c.next() { if x == '\\' && c.peek() == Some(&',') { cur.push(','); c.next(); } else if x == ',' { o.push(std::mem::take(&mut cur).into()) } else { cur.push(x) } }
    o.push(cur.into()); o
}
/// Opcje zaczynają się od najdalszego `$`, za którym wszystko wygląda jak opcje.
fn split_opts(body: &str) -> (&str, Vec<Cow<'_, str>>) {
    let mut e = body.len();
    while let Some(k) = body[..e].rfind('$') { if k + 1 < body.len() { let p = split_commas(&body[k + 1..]); if p.iter().all(|o| optname(o)) { return (&body[..k], p); } } e = k; }
    (body, vec![])
}
fn idna(h: &str) -> String { if h.is_ascii() { h.to_owned() } else { py::idna(h).unwrap_or_else(|| py::puny_labels(h)) } }
fn split_domains(v: &str) -> Vec<(bool, &str)> {
    let (b, n, mut i, mut o) = (v.as_bytes(), v.len(), 0, vec![]);
    while i < n {
        let neg = b[i] == b'~'; if neg { i += 1 }
        if i < n && b[i] == b'/' {
            let mut j = i + 1; while j < n { if b[j] == b'\\' { j += 2; continue; } if b[j] == b'/' && (j + 1 == n || b[j + 1] == b'|') { break; } j += 1 }
            o.push((neg, v.get(i..(j + 1).min(n)).unwrap_or(""))); i = j + 2;
        } else { let j = v[i..].find('|').map_or(n, |k| i + k); o.push((neg, &v[i..j])); i = j + 1 }
    }
    o
}
fn dom_sets(v: &str, neg_ok: bool, entity_ok: bool) -> Result<(Doms, Doms, bool), Skip> {
    let (mut pos, mut neg, mut slow): (Vec<Rc<str>>, Vec<Rc<str>>, bool) = (vec![], vec![], false);
    for (ng, d) in split_domains(v) {
        let d = py::strip(d); if d.is_empty() { continue; }
        let d: Rc<str> = if d.len() > 2 && d.starts_with('/') && d.ends_with('/') { if filter_regex(&d[1..d.len() - 1], false).is_none() { continue; } slow = true; d.into() }
            else { let d = idna(py::lower(d).trim_matches('.')); if d.is_empty() || d == "*" || !entity_ok && d.ends_with(".*") { continue; } d.into() };
        if ng { if !neg_ok { return skip("invalid", "negated"); } neg.push(d) } else { pos.push(d) }
    }
    if !pos.is_empty() && !neg.is_empty() { slow = true }
    Ok((doms(pos), doms(neg), slow))
}
fn doms(mut v: Vec<Rc<str>>) -> Doms { if v.is_empty() { return None; } v.sort_unstable(); v.dedup(); Some(v.into()) }
fn norm_nonascii(p: &str) -> String {
    let (mut o, mut r) = (String::new(), p);
    if let Some(x) = p.strip_prefix("||") { let n = x.find(['/', '^', '*', ':', '|', '?']).unwrap_or(x.len()); o.push_str("||"); o.push_str(&idna(&x[..n])); r = &x[n..]; }
    let mut u = [0; 4]; for c in r.chars() { if c.is_ascii() { o.push(c) } else { o.push_str(&py::quote(c.encode_utf8(&mut u)).to_ascii_lowercase()) } }
    o
}
fn tokch(b: u8) -> bool { b.is_ascii_lowercase() || b.is_ascii_digit() }
fn hex(b: u8) -> bool { b.is_ascii_digit() || (b'a'..=b'f').contains(&b) }
/// Pewne tokeny wzorca (z obu stron ograniczone znakiem, który tokenem nie jest).
fn pattern_tokens(p: &str, anch: u8) -> Vec<String> {
    let (b, n, mut i, mut o) = (p.as_bytes(), p.len(), 0, vec![]);
    while i < n {
        if b[i] == b'%' { i += if i + 2 < n && hex(b[i + 1]) && hex(b[i + 2]) { 3 } else { 1 }; continue; }
        if !tokch(b[i]) { i += 1; continue; }
        let mut j = i; while j < n && tokch(b[j]) { j += 1 }
        if j - i >= 2 && (if i == 0 { anch & (HOST | LEFT) != 0 } else { b[i - 1] != b'*' }) && (if j == n { anch & RIGHT != 0 } else { b[j] != b'*' }) { o.push(p[i..j].to_owned()) }
        i = j;
    }
    o
}
/// Pewne tokeny wyrażenia regularnego (ostrożnie; [] gdy nie ma pewności).
pub fn regex_tokens(src: &str) -> Vec<String> {
    #[derive(Clone, Copy, PartialEq)] enum T { U, B, C(char) }
    use T::*;
    let s: Vec<char> = src.chars().collect(); let n = s.len(); let mut q: Vec<T> = vec![]; let mut i = 0;
    let find = |c: char, i: usize| s.get(i..).and_then(|x| x.iter().position(|y| *y == c)).map(|k| i + k);
    let class_end = |mut j: usize| { if j < n && s[j] == '^' { j += 1 } if j < n && s[j] == ']' { j += 1 } while j < n && s[j] != ']' { if s[j] == '\\' { j += 1 } j += 1 } j };
    while i < n {
        let c = s[i];
        match c {
            '\\' => {
                if i + 1 >= n { return vec![]; }
                let d = s[i + 1]; i += 2;
                if !d.is_alphanumeric() { q.push(C(d)); continue; }
                let end = |c: char, i: usize| find(c, i).filter(|k| *k > 0).map_or(n, |k| k + 1);
                match d { 'x' => i += 2, 'u' => if i < n && s[i] == '{' { i = end('}', i) } else { i += 4 }, 'c' => i += 1, '0'..='9' => while i < n && s[i].is_ascii_digit() { i += 1 }, 'p' | 'P' | 'k' if i < n && (s[i] == '{' || s[i] == '<') => i = end(if s[i] == '{' { '}' } else { '>' }, i), _ => {} }
                q.push(U); continue;
            }
            '[' => { let j = class_end(i + 1); if j >= n { return vec![]; } q.push(U); i = j + 1; continue; }
            '(' => {
                let (mut d, mut j) = (1, i + 1);
                while j < n && d > 0 { match s[j] { '\\' => { j += 2; continue; } '[' => j = class_end(j + 1), '(' => d += 1, ')' => d -= 1, _ => {} } j += 1 }
                if d > 0 { return vec![]; } q.push(U); i = j; continue;
            }
            '|' => return vec![],
            '.' | '+' => q.push(U), '^' => q.push(if i == 0 { B } else { U }), '$' => q.push(if i == n - 1 { B } else { U }),
            '?' | '*' => { if let Some(x) = q.last_mut() { *x = U } q.push(U) }
            '{' => match find('}', i) {
                None => q.push(C('{')),
                Some(k) => { let t: String = s[i + 1..k].iter().collect(); let (a, b) = t.split_once(',').unwrap_or((&t, "")); let dg = |x: &str| x.bytes().all(|b| b.is_ascii_digit());
                    if !a.is_empty() && dg(a) && dg(b) { if a == "0" && let Some(x) = q.last_mut() { *x = U } q.push(U); i = k } else { q.push(C('{')) } }
            },
            _ => q.push(C(c)),
        }
        i += 1;
    }
    let tk = |t: T| if let C(c) = t && c.is_ascii() && tokch(c.to_ascii_lowercase() as u8) { Some(c.to_ascii_lowercase()) } else { None };
    let (mut o, mut k) = (vec![], 0);
    while k < q.len() {
        if tk(q[k]).is_none() { k += 1; continue; }
        let mut j = k; let mut run = String::new(); while j < q.len() && let Some(c) = tk(q[j]) { run.push(c); j += 1 }
        let left = if k > 0 { q[k - 1] } else { U }; let right = q.get(j).copied().unwrap_or(U);
        let mut lok = left != U;
        if left == C('%') { let b = run.as_bytes(); if k >= 2 && q[k - 2] == U { lok = false } else if b.len() >= 2 && hex(b[0]) && hex(b[1]) { run.drain(..2); } }
        if lok && right != U && run.len() >= 2 { o.push(run) }
        k = j;
    }
    o
}
/// Zagnieżdżone powtórzenia `(a+)+` – wykładniczy czas dopasowania w Pythonie; odrzucane tak samo.
fn redos(src: &str) -> bool {
    let b = src.as_bytes();
    (0..b.len()).any(|s| {
        if b[s] != b'(' { return false; }
        let (mut i, mut q) = (s + 1, false);
        while i < b.len() { match b[i] { b'\\' => { i += 2; continue; } b'(' => return false, b')' => break, b'+' | b'*' if b[i - 1] != b'\\' => q = true, _ => {} } i += 1 }
        if !q || i >= b.len() { return false; }
        match b.get(i + 1) { Some(b'+' | b'*') => true, Some(b'{') => { let mut j = i + 2; while b.get(j).is_some_and(|c| c.is_ascii_digit()) { j += 1 } b.get(j) == Some(&b',') } _ => false }
    })
}
fn hostch(b: u8) -> bool { b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-' }
fn labels(h: &str, min: usize) -> bool { h.split('.').all(|l| !l.is_empty() && l.bytes().all(hostch)) && h.bytes().filter(|b| *b == b'.').count() + 1 >= min }
fn bare_host(p: &str) -> bool { labels(p, 2) && p.split('.').all(|l| !l.starts_with('-') && !l.ends_with('-')) }
fn fast_host(t: &str) -> Option<&str> { t.strip_prefix("||")?.strip_suffix('^').filter(|h| labels(h, 2)) }
fn cosmetic_mark(t: &str) -> bool { let b = t.as_bytes(); memchr::memchr_iter(b'#', b).any(|i| b[i + 1..].iter().find(|c| !b"@?$%".contains(c)) == Some(&b'#')) }

fn redirect_spec(v: &str, known: Option<&Known>) -> Result<(Rc<str>, i64), Skip> {
    let num = |s: &str| { let d = s.strip_prefix('-').unwrap_or(s); (!d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().unwrap_or(if s.starts_with('-') { i64::MIN } else { i64::MAX })) };
    let (name, pr) = v.rsplit_once(':').filter(|x| !x.0.is_empty()).and_then(|(a, b)| num(b).map(|p| (a, p))).unwrap_or((v, 0));
    match canonical_redirect(name, known) { Some(c) if known.is_none_or(|k| k.contains(&c) || c == "none" || c == "empty") => Ok((c.into(), pr)), _ => skip("unsupported", "redirect-resource") }
}
fn param_spec(v: &str) -> Result<Extra, Skip> {
    let v = py::strip(v); let mk = |mode, arg: &str, case| Ok(Extra::Param { key: v.into(), mode, arg: arg.into(), case });
    if v.is_empty() { return mk(0, "", false); }
    if v.starts_with('/') && let Some(k) = v.rfind('/').filter(|k| *k > 0) { let (src, case) = (&v[1..k], !v[k + 1..].contains('i')); return if filter_regex(src, case).is_none() { skip("invalid", "removeparam-regex") } else { mk(3, src, case) }; }
    if let Some(r) = v.strip_prefix('~') { return mk(2, r, false); }
    mk(1, v, false)
}

/// Jeden wiersz filtra sieciowego → filtry (`bad` = $badfilter).
pub fn parse_filter(text: &str, known: Option<&Known>) -> Result<Vec<Filter>, Skip> {
    let t = py::strip(text);
    if t.is_empty() || t.starts_with(['!', '#', '[']) || py::longer(t, 8192) { return skip("comment", ""); }
    if cosmetic_mark(t) { return skip("cosmetic", ""); }
    let exc = t.starts_with("@@"); let (pat, opts) = split_opts(if exc { &t[2..] } else { t });
    // ---- opcje
    let (mut pos_t, mut neg_t, mut fl, mut meth, mut cflags) = (0u16, 0u16, 0u8, 0u32, 0u8);
    let (mut imp, mut mc, mut bad, mut all_t, mut party1, mut party3, mut dslow, mut tslow) = (false, false, false, false, false, false, false, false);
    let (mut dpos, mut dneg, mut tpos, mut tneg): (Doms, Doms, Doms, Doms) = (None, None, None, None);
    let (mut redirect, mut rrule, mut rp): (Option<String>, Option<String>, Option<String>) = (None, None, None);
    let (mut has_opts, mut denyallow) = (false, false);
    for o in &opts {
        let o = py::strip(o); if o.is_empty() { continue; }
        let (name, val, eq) = match o.split_once('=') { Some((a, b)) => (a, b, true), None => (o, "", false) };
        let name = name.to_lowercase(); let name = py::strip(&name); let (neg, name) = match name.strip_prefix('~') { Some(n) => (true, n), None => (false, name) };
        let under = |s: &str| !s.is_empty() && s.bytes().all(|b| b == b'_');
        let low = py::lower(o); if low != "badfilter" && !low.starts_with("reason=") && !under(o) { has_opts = true } if low.starts_with("denyallow=") { denyallow = true }
        if let Some(ty) = type_of(name) { if neg { neg_t |= 1 << ty } else { pos_t |= 1 << ty } continue; }
        match name {
            "all" => all_t = true,
            "third-party" | "3p" => if neg { party1 = true } else { party3 = true }, "first-party" | "1p" => if neg { party3 = true } else { party1 = true },
            "strict1p" | "strict-first-party" => fl |= S1, "strict3p" | "strict-third-party" => fl |= S3,
            "important" => imp = true, "badfilter" => bad = true, "match-case" => mc = true,
            "domain" | "from" => { if val.is_empty() { return skip("invalid", "domain"); } (dpos, dneg, dslow) = dom_sets(val, true, true)?; if dpos.is_none() && dneg.is_none() { return skip("invalid", "domain"); } }
            "to" => { if val.is_empty() { return skip("invalid", "to"); } (tpos, tneg, tslow) = dom_sets(val, true, true)?; if tpos.is_none() && tneg.is_none() { return skip("invalid", "to"); } }
            "denyallow" => { if val.is_empty() { return skip("invalid", "denyallow"); } if let (Some(p), ..) = dom_sets(val, false, false)? { tneg = doms(tneg.iter().flat_map(|x| x.iter()).chain(p.iter()).cloned().collect()) } }
            "method" => for m in val.to_lowercase().split('|') { let Some(b) = method_bit(m.trim_start_matches('~')) else { return skip("invalid", "method") }; meth |= if m.starts_with('~') { b << 10 } else { b } },
            "redirect" | "redirect-rule" => { if val.is_empty() && !exc { return skip("invalid", name); } *(if name == "redirect" { &mut redirect } else { &mut rrule }) = Some(val.to_owned()) }
            "empty" => redirect = Some("empty".into()), "mp4" => { redirect = Some("noop-1s.mp4".into()); if pos_t == 0 { pos_t = 1 << RT::MEDIA } }
            "removeparam" | "queryprune" => rp = Some(if eq { val.to_owned() } else { String::new() }),
            "generichide" | "ghide" => cflags |= GHIDE, "specifichide" | "shide" => cflags |= SHIDE, "elemhide" | "ehide" => cflags |= EHIDE,
            _ if name == "reason" || under(name) => {}
            _ => return skip(if UNSUPPORTED.contains(&name) { "unsupported" } else { "unknown" }, name),
        }
    }
    // ---- wzorzec
    let pat: Cow<str> = if pat.is_ascii() { pat.into() } else { norm_nonascii(pat).into() };
    let mut hostkey: Option<Rc<str>> = None; let mut toks = vec![];
    let cpat = if pat.len() > 2 && pat.starts_with('/') && pat.ends_with('/') {
        let src = &pat[1..pat.len() - 1];
        if redos(src) { return skip("invalid", "regex-redos"); }
        if filter_regex(src, mc).is_none() { return skip("invalid", "regex"); }
        toks = regex_tokens(src); Pat::Re(src.into(), mc)
    } else {
        if mc { return skip("unsupported", "match-case"); }   // uBO: match-case tylko dla wyrażeń regularnych
        let mut low = pat.to_ascii_lowercase(); let mut anch = 0;
        if bare_host(&low) { low = format!("||{low}^") }   // uBO: sama nazwa hosta = ||host^
        let mut p = &low[..];
        if let Some(r) = p.strip_prefix("||") { anch |= HOST; p = r } else if let Some(r) = p.strip_prefix('|') { anch |= LEFT; p = r }
        if let Some(r) = p.strip_suffix('|') { anch |= RIGHT; p = r }
        let mut q = p.to_owned(); while q.contains("**") { q = q.replace("**", "*") } let mut p = &q[..];
        if let Some(r) = p.strip_prefix('*') { anch &= !(HOST | LEFT); p = r }
        if let Some(r) = p.strip_suffix('*') { anch &= !RIGHT; p = r }
        if p.is_empty() && anch & HOST != 0 { anch = 0 }
        if p.is_empty() && anch == 0 { Pat::All }
        else if anch == HOST && let Some(h) = p.strip_suffix('^').filter(|h| labels(h, 1)) { let h: Rc<str> = h.into(); hostkey = Some(h.clone()); Pat::Host(h) }
        else {
            toks = pattern_tokens(p, anch);
            if anch == 0 && !p.contains(['*', '^']) { Pat::Lit(p.into()) }
            else {
                if anch & HOST != 0 { let s0 = p.split('*').next().unwrap(); let n = s0.bytes().take_while(|b| hostch(*b) || *b == b'.').count(); if labels(&s0[..n], 2) && matches!(s0.as_bytes().get(n), Some(b'/' | b'^' | b':')) { hostkey = Some(s0[..n].into()) } }
                Pat::Wild(anch, p.into())
            }
        }
    };
    // ---- typy i strona
    let explicit = pos_t != 0 || all_t; if all_t { pos_t |= ALL }
    // uBO: samo „||host^” bez opcji typu blokuje też wejście na stronę
    let tmask = if pos_t != 0 { pos_t & !neg_t } else { (ALL_NET | if matches!(cpat, Pat::Host(_)) && neg_t == 0 { DOC_BIT } else { 0 }) & !neg_t };
    if party1 && !party3 { fl |= P1 } else if party3 && !party1 { fl |= P3 }
    if fl & S1 != 0 && fl & S3 != 0 { fl &= !(S1 | S3) }
    if dslow { fl |= DSLOW } if tslow { fl |= TSLOW }
    let (toks, text): (Rc<[String]>, Rc<str>) = (toks.into(), t.into());
    let mk = |role, extra, tmask, fl| Filter { k: Key { exc, pat: cpat.clone(), tmask, fl, dpos: dpos.clone(), dneg: dneg.clone(), tpos: tpos.clone(), tneg: tneg.clone(), meth, role, extra }, hostkey: hostkey.clone(), toks: toks.clone(), text: text.clone(), has_opts, bad };
    let mut out = vec![];
    if !exc {
        if cflags != 0 { return skip("invalid", "cosmetic-option-on-block"); }
        if dpos.is_none() && denyallow { return skip("invalid", "denyallow"); }
        let fl = fl | if imp { IMP } else { 0 };
        if let Some(rp) = rp { out.push(mk(Role::P, param_spec(&rp)?, if pos_t != 0 { tmask } else { tmask | DOC_BIT }, fl)) }
        else if let Some(v) = rrule.as_ref().or(redirect.as_ref()) {
            let (n, p) = redirect_spec(v, known)?; let rtm = if pos_t == 0 { tmask & !(DOC_BIT | POPUP_BIT) } else { tmask };
            if rtm == 0 { return skip("invalid", "redirect-type"); }
            if rrule.is_none() { out.push(mk(Role::B, Extra::None, rtm, fl)) }
            out.push(mk(Role::R, Extra::Redirect(n, p), rtm, fl));
        } else { if tmask == 0 { return skip("invalid", "types"); } out.push(mk(Role::B, Extra::None, tmask, fl)) }
    } else if let Some(rp) = rp { out.push(mk(Role::PE, Extra::Name(py::strip(&rp).into()), if pos_t != 0 { tmask } else { tmask | DOC_BIT }, fl)) }
    else if let Some(v) = rrule.as_ref().or(redirect.as_ref()) { let n = if v.is_empty() { "".into() } else { redirect_spec(v, known)?.0 }; out.push(mk(Role::RE, Extra::Name(n), if pos_t != 0 { tmask } else { ALL_NET }, fl)) }
    else {
        let mut fb = cflags; if pos_t & DOC_BIT != 0 { fb |= DOC | GHIDE | SHIDE | EHIDE | JS_OFF } if fb & EHIDE != 0 { fb |= JS_OFF }
        if fb != 0 { out.push(mk(Role::F, Extra::Flags(fb), ALL, fl)) }
        if cflags == 0 || explicit { if tmask == 0 { return skip("invalid", "types"); } out.push(mk(Role::E, Extra::None, tmask, fl)) }
    }
    Ok(out)
}

// ------------------------------------------------------------------ kompilacja
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats { pub lines: u64, pub accepted: u64, pub hosts: u64, pub duplicates: u64, pub badfiltered: u64, pub badfilter_rules: u64, pub unsupported: u64, pub unknown: u64, pub invalid: u64, pub per_list: IndexMap<String, u64>, pub skipped_options: IndexMap<String, u64>, pub by_set: [u64; 7] }
const MAGIC: &[u8; 8] = b"LUNANET1";
/// Indeks jednego zbioru: klucz → numery filtrów (kolejność jak na listach).
#[derive(Debug, Default)] pub struct SetIdx { pub host: IndexMap<String, Vec<u32>>, pub token: IndexMap<String, Vec<u32>>, pub domain: IndexMap<String, Vec<u32>>, pub untok: [Vec<u32>; 14] }
/// Wynik kompilacji; `bytes()` = plik net.luna.
pub struct Compiled { pub hosts: Vec<u64>, pub sets: [SetIdx; 7], pub stats: Stats, filters: Vec<Filter> }
static BAD_TOKENS: LazyLock<rustc_hash::FxHashSet<&str>> = LazyLock::new(|| "http https www com net org js html htm php asp aspx jpg jpeg png gif webp svg ico css json xml txt static cdn img images image assets api min v1 v2 v3 pl de uk co io fr it ru eu us info media content files file www2 en js2 ad ads".split(' ').collect());

/// `items`: (tekst, lista, zaufana). Bez `known` używa nazw z `resources`.
pub fn compile_network<'a>(items: impl IntoIterator<Item = (&'a str, &'a str)>, known: Option<&Known>) -> Compiled {
    let known = Some(known.unwrap_or_else(|| default_known())); let mut st = Stats::default();
    let mut recs: Vec<Option<Filter>> = vec![]; let mut index: FxHashMap<Key, usize> = FxHashMap::default();
    let mut bads: Vec<Filter> = vec![]; let mut plain: rustc_hash::FxHashSet<Rc<str>> = Default::default();
    let mut per: IndexMap<&str, u64> = IndexMap::new();
    for (text, lid) in items {
        st.lines += 1; let t = py::strip(text);
        if let Some(h) = fast_host(t) { if plain.contains(h) { st.duplicates += 1 } else { plain.insert(h.into()); *per.entry(lid).or_default() += 1 } continue; }
        let fs = match parse_filter(t, known) { Ok(f) => f, Err(Skip(k, w)) => {
            match k { "unsupported" => st.unsupported += 1, "unknown" => st.unknown += 1, "invalid" => st.invalid += 1, _ => continue }
            if !w.is_empty() { *st.skipped_options.entry(format!("{k}:{w}")).or_default() += 1 } continue;
        } };
        let mut ok = false;
        for f in fs {
            if f.bad { bads.push(f); continue; }
            if f.k.role == Role::B && !f.has_opts && let Some(h) = f.purehost() { if plain.contains(h) { st.duplicates += 1 } else { plain.insert(h.clone()); ok = true } continue; }
            if index.contains_key(&f.k) { st.duplicates += 1; continue; }
            index.insert(f.k.clone(), recs.len()); recs.push(Some(f)); ok = true;
        }
        if ok { *per.entry(lid).or_default() += 1 }
    }
    st.per_list = per.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
    // ---- $badfilter
    st.badfilter_rules = bads.len() as u64;
    for b in bads {
        if b.k.role == Role::B && !b.has_opts && let Some(h) = b.purehost() { if plain.remove(h) { st.badfiltered += 1 } continue; }
        if let Some(i) = index.remove(&b.k) { recs[i] = None; st.badfiltered += 1; continue; }
        // uBO: *, |http://, |https:// z samymi domain= – odejmuje tylko podane domeny
        let general = match &b.k.pat { Pat::All => true, Pat::Wild(LEFT, p) | Pat::Lit(p) => &**p == "http://" || &**p == "https://", _ => false };
        let (Some(bd), None, true) = (&b.k.dpos, &b.k.dneg, general) else { continue };
        let mut dead = vec![];
        for (key, &i) in &index {
            let Some(f) = &mut recs[i] else { continue }; let (x, y) = (&f.k, &b.k);
            if !(x.pat == y.pat && x.dneg.is_none() && x.exc == y.exc && x.role == y.role && x.tmask == y.tmask && x.fl == y.fl && x.tpos == y.tpos && x.tneg == y.tneg && x.meth == y.meth && (x.extra == y.extra || x.role == Role::B)) { continue; }
            let Some(fd) = &x.dpos else { continue }; let rest: Vec<Rc<str>> = fd.iter().filter(|d| !bd.contains(d)).cloned().collect();
            if rest.len() != fd.len() { st.badfiltered += 1; if rest.is_empty() { dead.push(key.clone()) } else { f.k.dpos = Some(rest.into()) } }
        }
        for k in dead { if let Some(i) = index.remove(&k) { recs[i] = None } }
    }
    // ---- podział na zbiory
    let filters: Vec<Filter> = recs.into_iter().flatten().collect();
    let mut hosts: Vec<u64> = plain.iter().map(|h| py::h64(h.as_bytes())).collect(); hosts.sort_unstable(); hosts.dedup();
    st.hosts = hosts.len() as u64; st.accepted = filters.len() as u64 + st.hosts;
    let mut groups: [Vec<u32>; 7] = Default::default(); for (i, f) in filters.iter().enumerate() { groups[f.k.role as usize].push(i as u32) }
    for (i, g) in groups.iter().enumerate() { st.by_set[i] = g.len() as u64 }
    let sets = groups.map(|g| build_set(&filters, &g));
    Compiled { hosts, sets, stats: st, filters }
}
fn build_set(all: &[Filter], g: &[u32]) -> SetIdx {
    let mut freq: FxHashMap<&str, u32> = FxHashMap::default(); let uniq = |f: &'_ Filter| -> SmallVec<[usize; 8]> { (0..f.toks.len()).filter(|i| !f.toks[..*i].contains(&f.toks[*i])).collect() };
    for &i in g { let f = &all[i as usize]; if f.hostkey.is_none() { for k in uniq(f) { *freq.entry(&f.toks[k]).or_default() += 1 } } }
    let mut o = SetIdx::default();
    for &i in g {
        let f = &all[i as usize];
        if let Some(h) = &f.hostkey { o.host.entry(h.to_string()).or_default().push(i); continue; }
        let bad = |t: &str| BAD_TOKENS.contains(t);
        let mut best = f.toks.iter().map(|t| &t[..]).min_by(|a, b| { let k = |t: &str| (freq[t] + if bad(t) { 100000 } else { 0 }, usize::MAX - t.len()); k(a).cmp(&k(b)).then(a.cmp(b)) });
        let dom_ok = f.k.dpos.is_some() && f.k.fl & DSLOW == 0;
        if let Some(b) = best && bad(b) && !dom_ok && f.k.tmask.count_ones() <= 3 { best = None }   // np. „https”: taniej sprawdzać tylko przy jego nielicznych typach
        if let Some(b) = best && (!bad(b) && freq[b] <= 64 || !dom_ok) { o.token.entry(b.to_owned()).or_default().push(i) }
        else if dom_ok { for d in f.k.dpos.iter().flat_map(|d| d.iter()) { o.domain.entry(d.to_string()).or_default().push(i) } }
        else { for rt in 1..14 { if f.k.tmask & 1 << rt != 0 { o.untok[rt].push(i) } } }
    }
    o
}
const NONE: u32 = u32::MAX;
#[derive(Default)] struct Ids { v: Vec<Str>, m: FxHashMap<String, u32> }
impl Ids { fn id(&mut self, s: &str, p: &mut Pool) -> u32 { if let Some(i) = self.m.get(s) { return *i; } let i = self.v.len() as u32; self.v.push(p.add(s)); self.m.insert(s.to_owned(), i); i } }
impl Compiled {
    /// Zawartość pliku net.luna.
    pub fn bytes(&self) -> Vec<u8> {
        let (mut pool, mut names, mut toks, mut segs) = (Pool::default(), Ids::default(), Ids::default(), W::default()); let mut nsegs = 0u32;
        let (mut dl, mut ds, mut dm): (Vec<u32>, Vec<(u32, u32)>, FxHashMap<Rc<[Rc<str>]>, u32>) = Default::default();
        let mut fw = W::default();
        for f in &self.filters {
            let k = &f.k;
            let (kind, a, b) = match &k.pat {
                Pat::All | Pat::Host(_) => (0, 0, 0), Pat::Lit(s) => { let s = pool.add(s); (1, s.0, s.1) } Pat::Re(s, c) => { let s = pool.add(s); (2 + *c as u8, s.0, s.1) }
                Pat::Wild(anch, p) => { let st = nsegs; for s in p.split('*') { segs.s(pool.add(s)); segs.u8(s.contains('^') as u8); nsegs += 1 } (16 | anch, st, nsegs - st) }
            };
            fw.u8(kind); fw.u32(a); fw.u32(b); fw.u8(k.fl); fw.u32(k.tmask as u32); fw.u32(k.meth);
            for d in [&k.dpos, &k.dneg, &k.tpos, &k.tneg] {
                fw.u32(match d { None => NONE, Some(d) => *dm.entry(d.clone()).or_insert_with(|| { let mut v: Vec<u32> = d.iter().map(|n| names.id(n, &mut pool)).collect(); v.sort_unstable(); ds.push((dl.len() as u32, v.len() as u32)); dl.extend(v); ds.len() as u32 - 1 }) });
            }
            let e: Str = Str(0, 0); let (k, x, y, n) = match &k.extra { Extra::None => (0, e, e, 0), Extra::Redirect(n, p) => (1, pool.add(n), e, *p), Extra::Name(n) => (2, pool.add(n), e, 0), Extra::Param { key, mode, arg, case } => (3, pool.add(key), pool.add(arg), *mode as i64 | (*case as i64) << 8), Extra::Flags(b) => (4, e, e, *b as i64) };
            fw.u8(k); fw.s(x); fw.s(y); fw.u64(n as u64); fw.s(pool.add(&f.text));
        }
        let mut sw = W::default();
        for s in &self.sets {
            for (m, ids) in [(&s.host, &mut names), (&s.token, &mut toks)] { sw.u32(m.len() as u32); for (k, v) in m { sw.u32(ids.id(k, &mut pool)); sw.u32(v.len() as u32); for i in v { sw.u32(*i) } } }
            sw.u32(s.domain.len() as u32); for (k, v) in &s.domain { sw.u32(names.id(k, &mut pool)); sw.u32(v.len() as u32); for i in v { sw.u32(*i) } }
            for v in &s.untok { sw.u32(v.len() as u32); for i in v { sw.u32(*i) } }
        }
        let mut w = W::new(MAGIC); w.str(&pool.text); w.u64(self.stats.accepted);
        w.u32(self.hosts.len() as u32); for h in &self.hosts { w.u64(*h) }
        for i in [&names, &toks] { w.u32(i.v.len() as u32); for s in &i.v { w.s(*s) } }
        w.u32(nsegs); w.0.extend(segs.0); w.u32(dl.len() as u32); for d in dl { w.u32(d) } w.u32(ds.len() as u32); for d in ds { w.u32(d.0); w.u32(d.1) }
        w.u32(self.filters.len() as u32); w.0.extend(fw.0); w.0.extend(sw.0); w.0
    }
}

// ------------------------------------------------------------------ silnik
#[derive(Debug)] enum RPat { All, Lit(Str), Wild(u8, u32, u32), Re(Box<(PyRe, usize)>), Never }
#[derive(Debug)] enum RExtra { None, Redirect(Str, i64), Name(Str), Param(Str, u8, Str, Option<Box<PyRe>>), Flags(u8) }
#[derive(Debug)] struct F { tmask: u16, fl: u8, meth: u32, d: [u32; 4], pat: RPat, extra: RExtra, text: Str }
/// Numer → lista filtrów, bez osobnych przydziałów pamięci.
#[derive(Default)] struct Csr { start: Vec<u32>, ids: Vec<u32> }
impl Csr { #[inline] fn get(&self, i: u32) -> &[u32] { match self.start.get(i as usize..i as usize + 2) { Some(s) => &self.ids[s[0] as usize..s[1] as usize], None => &[] } } }
#[derive(Default)] struct RSet { host: Csr, tok: Csr, dom: Csr, untok: [Vec<u32>; 14], any: bool }
/// Tablica mieszająca napis z puli → numer.
#[derive(Default)] struct Table { mask: usize, slot: Vec<u32> }
impl Table {
    fn new(v: &[Str], pool: &str) -> Table { let n = (v.len() * 2).next_power_of_two().max(2); let mut t = Table { mask: n - 1, slot: vec![NONE; n] }; for (i, s) in v.iter().enumerate() { let mut k = py::h64(st(pool, *s).as_bytes()) as usize & t.mask; while t.slot[k] != NONE { k = k + 1 & t.mask } t.slot[k] = i as u32 } t }
    #[inline] fn get(&self, s: &[u8], v: &[Str], pool: &str) -> Option<u32> { if self.slot.is_empty() { return None; } let mut k = py::h64(s) as usize & self.mask; loop { let i = self.slot[k]; if i == NONE { return None; } if st(pool, v[i as usize]).as_bytes() == s { return Some(i); } k = k + 1 & self.mask } }
}
#[inline] fn st(p: &str, s: Str) -> &str { &p[s.0 as usize..s.0 as usize + s.1 as usize] }
/// Wiadomości o hoście: numery nazw przyrostków i kluczy strony (od najdokładniejszego), domena rejestrowana, trafienie w `||host^`.
struct HInfo { host: Box<str>, sfx: SmallVec<[u32; 4]>, ctx: SmallVec<[u32; 6]>, reg: Box<str>, hit: Option<Box<str>> }
/// Funkcja domeny rejestrowanej (`Psl::registrable`).
pub type Registrable = Box<dyn Fn(&str) -> String + Send + Sync>;
/// Tekst filtra, który zdecydował.
#[derive(Clone)] pub struct Text<'a>(TextIn<'a>);
#[derive(Clone)] enum TextIn<'a> { S(&'a str), H(Arc<HInfo>) }
impl std::ops::Deref for Text<'_> { type Target = str; fn deref(&self) -> &str { match &self.0 { TextIn::S(s) => s, TextIn::H(h) => h.hit.as_deref().unwrap_or("") } } }
impl std::fmt::Debug for Text<'_> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { (**self).fmt(f) } }
/// Decyzja o zapytaniu; brak decyzji = przepuść.
#[derive(Debug, Clone)] pub enum Decision<'a> { Block(Text<'a>), Redirect(&'a str, &'a str), RemoveParam(String, &'a str) }

/// Skompilowane filtry sieciowe. `Send + Sync`; `matches` nie przydziela pamięci dla typowego adresu.
pub struct NetEngine { pool: String, hosts: Vec<u64>, names: Vec<Str>, ntab: Table, toks: Vec<Str>, ttab: Table, segs: Vec<(Str, bool)>, dl: Vec<u32>, ds: Vec<(u32, u32)>, fs: Vec<F>, sets: [RSet; 7], name_re: FxHashMap<u32, OnceLock<Option<PyRe>>>, accepted: u64, reg: Option<Registrable>, cache: Mutex<FxHashMap<Box<str>, Arc<HInfo>>> }
struct Q<'q> { u: Cow<'q, str>, url: &'q str, hs: usize, he: usize, hi: Arc<HInfo>, fi: Arc<HInfo>, third: bool, same: bool, tbit: u16, rt: u8, mbit: u32, toks: SmallVec<[u32; 32]> }
impl NetEngine {
    /// Pusty silnik – wszystko przepuszcza.
    pub fn empty() -> NetEngine { NetEngine { pool: String::new(), hosts: vec![], names: vec![], ntab: Table::default(), toks: vec![], ttab: Table::default(), segs: vec![], dl: vec![], ds: vec![], fs: vec![], sets: Default::default(), name_re: FxHashMap::default(), accepted: 0, reg: None, cache: Mutex::default() } }
    /// Wczytuje net.luna; każde odwołanie jest sprawdzone.
    pub fn from_bytes(b: &[u8]) -> Result<NetEngine, Bad> {
        let mut r = Rd::new(b, MAGIC)?; let mut e = NetEngine::empty(); e.pool = r.str()?.to_owned(); let pool = &e.pool[..];
        e.accepted = r.u64()?; e.hosts = r.u64s()?; e.names = r.strs(pool)?; e.toks = r.strs(pool)?;
        let n = r.n(9)?; e.segs = (0..n).map(|_| Ok((r.s(pool)?, r.u8()? != 0))).collect::<Result<_, Bad>>()?;
        e.dl = r.u32s()?; if e.dl.iter().any(|x| *x as usize >= e.names.len()) { return Err(Bad); }
        let n = r.n(8)?; e.ds = (0..n).map(|_| { let x = (r.u32()?, r.u32()?); if x.0 as usize + x.1 as usize > e.dl.len() { Err(Bad) } else { Ok(x) } }).collect::<Result<_, Bad>>()?;
        let n = r.n(40)?; e.fs.reserve(n);
        for _ in 0..n {
            let (k, a, b) = (r.u8()?, r.u32()?, r.u32()?); let chk = |s: Str| pool.get(s.0 as usize..s.0 as usize + s.1 as usize).ok_or(Bad);
            let pat = match k { 0 => RPat::All, 1 => { chk(Str(a, b))?; RPat::Lit(Str(a, b)) } 2 | 3 => { let s = chk(Str(a, b))?; filter_regex(s, k == 3).map_or(RPat::Never, |x| RPat::Re(Box::new((x, re_cap(s))))) } 16..=23 => { if b == 0 || a as usize + b as usize > e.segs.len() { return Err(Bad); } RPat::Wild(k & 7, a, b) } _ => return Err(Bad) };
            let (fl, tmask, meth) = (r.u8()?, r.u32()? as u16, r.u32()?); let mut d = [0; 4]; for x in &mut d { *x = r.u32()?; if *x != NONE && *x as usize >= e.ds.len() { return Err(Bad); } }
            let (k, x, y, n) = (r.u8()?, r.s(pool)?, r.s(pool)?, r.u64()? as i64);
            let extra = match k { 0 => RExtra::None, 1 => RExtra::Redirect(x, n), 2 => RExtra::Name(x), 3 => { let m = n as u8; RExtra::Param(x, m, y, if m == 3 { filter_regex(st(pool, y), n >> 8 != 0).map(Box::new) } else { None }) } 4 => RExtra::Flags(n as u8), _ => return Err(Bad) };
            e.fs.push(F { tmask, fl, meth, d, pat, extra, text: r.s(pool)? });
        }
        let nf = e.fs.len() as u32; let ids = |r: &mut Rd| { let v = r.u32s()?; if v.iter().any(|x| *x >= nf) { Err(Bad) } else { Ok(v) } };
        for s in &mut e.sets {
            for (c, n) in [(&mut s.host, e.names.len()), (&mut s.tok, e.toks.len()), (&mut s.dom, e.names.len())] {
                let m = r.n(8)?; if m == 0 { continue; }
                let mut v: Vec<(u32, Vec<u32>)> = (0..m).map(|_| { let k = r.u32()?; if k as usize >= n { return Err(Bad); } Ok((k, ids(&mut r)?)) }).collect::<Result<_, Bad>>()?;
                v.sort_by_key(|x| x.0); c.start = vec![0; n + 1]; for (k, x) in &v { c.start[*k as usize + 1] += x.len() as u32 } for i in 0..n { c.start[i + 1] += c.start[i] }
                c.ids = v.into_iter().flat_map(|x| x.1).collect(); s.any = true;
            }
            for u in &mut s.untok { *u = ids(&mut r)?; s.any |= !u.is_empty() }
        }
        e.ntab = Table::new(&e.names, pool); e.ttab = Table::new(&e.toks, pool);
        e.name_re = e.names.iter().enumerate().filter(|(_, s)| st(pool, **s).starts_with('/')).map(|(i, _)| (i as u32, OnceLock::new())).collect();
        Ok(e)
    }
    pub fn set_registrable(&mut self, f: Option<Registrable>) { self.reg = f; self.cache.get_mut().unwrap_or_else(|e| e.into_inner()).clear(); }
    /// (wszystkie filtry, w tym same nazwy hostów)
    pub fn stats(&self) -> (u64, u64) { (self.accepted, self.hosts.len() as u64) }
    #[inline] fn t(&self, s: Str) -> &str { st(&self.pool, s) }

    fn hinfo(&self, h: &str) -> Arc<HInfo> {
        let mut c = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(r) = c.get(h) { return r.clone(); }
        if c.len() > 4096 { c.clear() }
        let reg = self.reg.as_ref().map_or_else(|| default_registrable(h), |f| f(h)); let reg = if reg.is_empty() { h.to_owned() } else { reg };
        let id = |s: &str| self.ntab.get(s.as_bytes(), &self.names, &self.pool); let mut o = HInfo { host: h.into(), sfx: SmallVec::new(), ctx: SmallVec::new(), reg: "".into(), hit: None };
        let ip = h.is_empty() || is_ip(h); let dot = reg.find('.').filter(|k| *k > 0 && !ip); let mut s = h;
        loop {
            if let Some(i) = id(s) { o.sfx.push(i); o.ctx.push(i) }
            if let Some(k) = dot && s.ends_with(&reg[..]) && let Some(i) = id(&format!("{}*", &s[..s.len() - (reg.len() - k - 1)])) { o.ctx.push(i) }
            if o.hit.is_none() && self.hosts.binary_search(&py::h64(s.as_bytes())).is_ok() { o.hit = Some(format!("||{s}^").into()) }
            match s.find('.') { Some(k) if !ip => s = &s[k + 1..], _ => break }
        }
        o.reg = reg.into(); let r = Arc::new(o); c.insert(h.into(), r.clone()); r
    }
    fn tokens(&self, u: &str) -> SmallVec<[u32; 32]> {
        let b = cut(u, TOKEN_CAP).as_bytes(); let (n, mut i, mut o) = (b.len(), 0, SmallVec::<[u32; 32]>::new());
        while i < n {
            if b[i] == b'%' { i += if i + 2 < n && hex(b[i + 1]) && hex(b[i + 2]) { 3 } else { 1 }; continue; }
            if !tokch(b[i]) { i += 1; continue; }
            let a = i; while i < n && tokch(b[i]) { i += 1 }
            if i - a >= 2 && let Some(t) = self.ttab.get(&b[a..i], &self.toks, &self.pool) && (o.len() > 64 || !o.contains(&t)) { o.push(t) }
        }
        if o.len() > 64 { o.sort_unstable(); o.dedup() }
        o
    }
    fn query<'q>(&self, url: &'q str, host: &str, fp: &str, rt: u8, method: &str) -> Q<'q> {
        let u = py::lower(url); let (hs, he) = host_span(&u); let hi = self.hinfo(host); let same = host == fp; let fi = if same { hi.clone() } else { self.hinfo(fp) };
        Q { hs, he, third: hi.reg != fi.reg, same, tbit: 1 << rt, rt, mbit: if method.is_empty() { 1 } else { method_bit(method).unwrap_or(256) }, toks: self.tokens(&u), u, url, hi, fi }
    }
    #[inline] fn dset(&self, i: u32) -> &[u32] { let (a, n) = self.ds[i as usize]; &self.dl[a as usize..a as usize + n as usize] }
    #[inline] fn meets(&self, i: u32, ctx: &[u32]) -> bool { let s = self.dset(i); ctx.iter().any(|c| if s.len() <= 12 { s.contains(c) } else { s.binary_search(c).is_ok() }) }
    /// Domeny i wyjątki od nich: szybka droga albo (mieszane, wyrażenia regularne) wygrywa najdokładniejszy klucz.
    #[inline] fn dom_ok(&self, pos: u32, neg: u32, slow: bool, h: &HInfo) -> bool {
        if slow { return self.dslow(pos, neg, h); }
        (pos == NONE || self.meets(pos, &h.ctx)) && (neg == NONE || !self.meets(neg, &h.ctx))
    }
    fn dslow(&self, pos: u32, neg: u32, h: &HInfo) -> bool {
        for c in &h.ctx { let c = std::slice::from_ref(c); if neg != NONE && self.meets(neg, c) { return false; } if pos != NONE && self.meets(pos, c) { return true; } }
        let rx = |s: u32| self.dset(s).iter().any(|i| self.name_re.get(i).is_some_and(|c| c.get_or_init(|| { let s = self.t(self.names[*i as usize]); s.get(1..s.len().max(2) - 1).and_then(|x| filter_regex(x, false)) }).as_ref().is_some_and(|r| r.search(&h.host))));
        if neg != NONE && rx(neg) { return false; }
        pos == NONE || rx(pos)
    }
    fn wild(&self, anch: u8, a: u32, n: u32, q: &Q) -> bool {
        let u = q.u.as_bytes(); let seg = |i: usize| { let (s, c) = self.segs[a as usize + i]; Seg { s: self.t(s).as_bytes(), caret: c } }; let (n, right) = (n as usize, anch & RIGHT != 0);
        let rest = |mut i: usize, mut cur: usize| { while i < n { if i == n - 1 && right { return tail(u, seg(i), cur); } match find(u, seg(i), cur) { Some(e) => cur = e, None => return false } i += 1 } !right || cur == u.len() };
        if anch & HOST != 0 { let mut pos = q.hs; loop { if at(u, seg(0), pos).is_some_and(|e| rest(1, e)) { return true; } match u.get(pos..q.he).and_then(|x| memchr::memchr(b'.', x)) { Some(k) => pos += k + 1, None => return false } } }
        if anch & LEFT != 0 { return at(u, seg(0), 0).is_some_and(|e| rest(1, e)); }
        rest(0, 0)
    }
    /// Przegląda filtry zbioru pasujące do zapytania; `f` zwraca true, gdy wystarczy.
    fn scan<'a>(&'a self, set: Role, q: &Q, important: bool, tbit: u16, mut f: impl FnMut(&'a F) -> bool) {
        let s = &self.sets[set as usize]; if !s.any { return; }
        let mut go = |ids: &[u32]| ids.iter().any(|i| { let x = &self.fs[*i as usize]; self.hit(x, q, important, tbit) && f(x) });
        let _ = (!s.host.start.is_empty() && q.hi.sfx.iter().any(|i| go(s.host.get(*i)))) || (!s.tok.start.is_empty() && q.toks.iter().any(|i| go(s.tok.get(*i))))
            || (!s.dom.start.is_empty() && q.fi.ctx.iter().any(|i| go(s.dom.get(*i)))) || go(&s.untok[q.rt as usize]);
    }
    #[inline] fn hit(&self, f: &F, q: &Q, important: bool, tbit: u16) -> bool {
        if f.tmask & tbit == 0 || important && f.fl & IMP == 0 { return false; }
        if f.fl & 15 != 0 && (f.fl & P1 != 0 && q.third || f.fl & P3 != 0 && !q.third || f.fl & S1 != 0 && !q.same || f.fl & S3 != 0 && q.same) { return false; }
        if (f.d[0] & f.d[1] != NONE || f.fl & DSLOW != 0) && !self.dom_ok(f.d[0], f.d[1], f.fl & DSLOW != 0, &q.fi) { return false; }
        if (f.d[2] & f.d[3] != NONE || f.fl & TSLOW != 0) && !self.dom_ok(f.d[2], f.d[3], f.fl & TSLOW != 0, &q.hi) { return false; }
        if f.meth != 0 && (f.meth & 1023 != 0 && f.meth & q.mbit == 0 || f.meth >> 10 & q.mbit != 0) { return false; }
        match &f.pat { RPat::All => true, RPat::Lit(s) => memchr::memmem::find(q.u.as_bytes(), self.t(*s).as_bytes()).is_some(), RPat::Wild(a, s, n) => self.wild(*a, *s, *n, q), RPat::Re(r) => r.0.search(cut(q.url, r.1)), RPat::Never => false }
    }
    fn first(&self, set: Role, q: &Q, important: bool) -> Option<&F> { let mut r = None; self.scan(set, q, important, q.tbit, |f| { r = Some(f); true }); r }

    /// Decyzja dla zapytania: `url` zakodowany (ASCII), `host` i `fp_host` małymi literami (puste = z adresu), `method` "" = GET.
    pub fn matches<'a>(&'a self, url: &str, host: &str, fp_host: &str, rtype: u8, method: &str, fp_url: &str) -> Option<Decision<'a>> {
        if url.is_empty() || !(1..=13).contains(&rtype) { return None; }
        let (h, fh); let host = if host.is_empty() { h = host_of(url); &h[..] } else { host };
        let fp = if !fp_host.is_empty() { fp_host } else if fp_url.is_empty() { host } else { fh = host_of(fp_url); &fh[..] };
        let q = self.query(url, host, fp, rtype, method); let page = rtype <= RT::SUBDOCUMENT;
        let mut text = if rtype != RT::POPUP && q.hi.hit.is_some() { Some((Text(TextIn::H(q.hi.clone())), false)) } else { None };
        if text.is_none() { text = self.first(Role::B, &q, false).map(|f| (Text(TextIn::S(self.t(f.text))), f.fl & IMP != 0)) }
        let Some((mut text, imp)) = text else { return if page { self.remove_param(&q) } else { None } };
        if !imp && self.first(Role::E, &q, false).is_some() {
            match self.first(Role::B, &q, true) { None => return if page { self.remove_param(&q) } else { None }, Some(f) => text = Text(TextIn::S(self.t(f.text))) }
        }
        if rtype != RT::DOCUMENT && rtype != RT::POPUP && let Some((n, t)) = self.redirect(&q) { return Some(Decision::Redirect(n, t)); }
        Some(Decision::Block(text))
    }
    fn names_of(&self, set: Role, q: &Q) -> SmallVec<[&str; 8]> { let mut o = SmallVec::new(); self.scan(set, q, false, q.tbit, |f| { if let RExtra::Name(n) = &f.extra { o.push(self.t(*n)) } false }); o }
    fn redirect(&self, q: &Q) -> Option<(&str, &str)> {
        let mut c: SmallVec<[&F; 8]> = SmallVec::new(); self.scan(Role::R, q, false, q.tbit, |f| { c.push(f); false }); if c.is_empty() { return None; }
        let mut exc = None; let mut best: Option<((bool, i64), &str, &str)> = None;
        for f in c {
            let RExtra::Redirect(n, pr) = &f.extra else { continue }; let n = self.t(*n); let imp = f.fl & IMP != 0;
            if !imp && exc.get_or_insert_with(|| self.names_of(Role::RE, q)).iter().any(|e| e.is_empty() || *e == n) { continue; }
            if best.as_ref().is_none_or(|b| (imp, *pr) > b.0) { best = Some(((imp, *pr), n, self.t(f.text))) }
        }
        best.filter(|b| b.1 != "none").map(|b| (b.1, b.2))
    }
    fn remove_param(&self, q: &Q) -> Option<Decision<'_>> {
        if !q.url.contains('?') || py::longer(q.url, RP_CAP) { return None; }
        let mut c: SmallVec<[&F; 8]> = SmallVec::new(); self.scan(Role::P, q, false, q.tbit, |f| { c.push(f); false }); if c.is_empty() { return None; }
        let exc = self.names_of(Role::PE, q); if exc.contains(&"") { return None; }
        let (mut specs, mut text, mut seen): (SmallVec<[Spec; 8]>, Option<&str>, SmallVec<[&str; 8]>) = Default::default();
        for f in c {
            let RExtra::Param(key, mode, arg, rx) = &f.extra else { continue }; let key = self.t(*key); if exc.contains(&key) || seen.contains(&key) { continue; }
            seen.push(key); specs.push(match mode { 0 => Spec::All, 1 => Spec::Name(self.t(*arg)), 2 => Spec::Not(self.t(*arg)), _ => match rx { Some(r) => Spec::Re(r), None => Spec::Nothing } }); text.get_or_insert(self.t(f.text));
        }
        let nu = apply_removeparam(q.url, &specs)?; if nu.is_empty() || nu == q.url { None } else { Some(Decision::RemoveParam(nu, text?)) }
    }
    /// Flagi strony (GHIDE, SHIDE, EHIDE, DOC, JS_OFF) z wyjątków `@@…$ghide` itd.
    pub fn page_flags(&self, doc_url: &str, host: &str) -> u8 {
        if !self.sets[Role::F as usize].any || doc_url.is_empty() { return 0; }
        let h; let host = if host.is_empty() { h = host_of(doc_url); &h[..] } else { host };
        let q = self.query(doc_url, host, host, RT::DOCUMENT, "GET"); let mut b = 0;
        self.scan(Role::F, &q, false, u16::MAX, |f| { if let RExtra::Flags(x) = f.extra { b |= x } false }); b
    }
    /// Tekst filtra $popup, który blokuje otwarcie `url` ze strony `opener`.
    pub fn popup(&self, url: &str, host: &str, opener: &str) -> Option<&str> {
        if url.is_empty() { return None; }
        let h; let host = if host.is_empty() { h = host_of(url); &h[..] } else { host };
        let q = self.query(url, host, if opener.is_empty() { host } else { opener }, RT::POPUP, "GET"); let mut b = self.first(Role::B, &q, false)?;
        if b.fl & IMP == 0 && self.first(Role::E, &q, false).is_some() { b = self.first(Role::B, &q, true)? }
        Some(self.t(b.text))
    }
    /// Teksty wszystkich filtrów zbioru pasujących do zapytania (do testów i diagnostyki).
    pub fn all_matching(&self, set: Role, url: &str, host: &str, fp: &str, rt: u8, method: &str) -> Vec<&str> { let q = self.query(url, host, fp, rt, method); let mut o = vec![]; self.scan(set, &q, false, q.tbit, |f| { o.push(self.t(f.text)); false }); o }
}
enum Spec<'a> { All, Name(&'a str), Not(&'a str), Re(&'a PyRe), Nothing }
fn apply_removeparam(url: &str, specs: &[Spec]) -> Option<String> {
    let h = url.find('#').unwrap_or(url.len()); let (base, frag) = url.split_at(h); let q = base.find('?')?; let query = &base[q + 1..]; if query.is_empty() { return None; }
    if specs.iter().any(|s| matches!(s, Spec::All)) { return Some(format!("{}{frag}", &base[..q])); }
    let mut o = base[..q].to_owned(); let (mut n, mut all) = (0, 0);
    for p in query.split('&') {
        all += 1; let nm = p.split('=').next().unwrap_or("");
        if specs.iter().any(|s| match s { Spec::Name(a) => nm == *a, Spec::Not(a) => nm != *a, Spec::Re(r) => r.search(p), _ => false }) { continue; }
        o.push(if n == 0 { '?' } else { '&' }); o.push_str(p); n += 1;
    }
    (n != all).then(|| o + frag)
}
