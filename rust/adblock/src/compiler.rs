//! Kompilator list filtrów (działa w podprocesie, nigdy w wątku okna).
//!
//! `main(args)`: <katalog list> <katalog wyniku> <config.json>. Wynik powstaje w `<wynik>.tmp` i na końcu dostaje właściwą nazwę:
//! net.luna (filtry sieciowe), cos.luna (ogólna kosmetyka), site.luna (reguły stron: klucz → JSON), psl.luna, info.json.
//! Opis wpisów `proc`: adblock/PROC_AST.md.
use crate::{bin::*, catalog, netfilter, psl, py, scriptlet_names as sn};
use indexmap::{IndexMap, IndexSet};
use rustc_hash::FxBuildHasher;
use serde_json::{Map, Value as J, json};
use std::{borrow::Cow, path::{Path, PathBuf}, time::Instant};

pub const FORMAT: i64 = 1; const MAX_LINE: usize = 8192; const MAX_FILE: u64 = 25 * 1024 * 1024; const MAX_INCLUDE_DEPTH: u32 = 3;
pub type Counts = IndexMap<String, u64>;
fn inc(d: &mut Counts, k: &str) { if let Some(x) = d.get_mut(k) { *x += 1 } else { d.insert(k.to_owned(), 1); } }

// ------------------------------------------------------------------ preprocesor (!#if / !#else / !#endif / !#include)
const ENV_TRUE: [&str; 5] = ["ext_ublock", "env_chromium", "cap_user_stylesheet", "adguard_ext_chromium", "adguard_ext_opera"];
/// Wyrażenie `!#if`; nieznane nazwy i błędy składni = fałsz.
pub fn eval_cond(expr: &str) -> bool {
    let e = py::strip(expr); let b = e.as_bytes(); let (mut t, mut i) = (vec![], 0);
    while i < e.len() {
        let r = py::lstrip(&e[i..]); i = e.len() - r.len(); if r.is_empty() { break; }
        let n = if r.starts_with("&&") || r.starts_with("||") { 2 } else if b"()!".contains(&b[i]) { 1 } else { r.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count() };
        if n == 0 { return false; } t.push(&r[..n]); i += n;
    }
    struct P<'a> { t: Vec<&'a str>, i: usize, d: u32 }
    impl P<'_> {
        fn is(&self, s: &str) -> bool { self.t.get(self.i) == Some(&s) }
        fn or(&mut self) -> Option<bool> { let mut v = self.and()?; while self.is("||") { self.i += 1; v = self.and()? || v } Some(v) }
        fn and(&mut self) -> Option<bool> { let mut v = self.not()?; while self.is("&&") { self.i += 1; v = self.not()? && v } Some(v) }
        fn not(&mut self) -> Option<bool> {
            self.d += 1; if self.d > 300 { return None; }
            let r = if self.is("!") { self.i += 1; !self.not()? } else if self.is("(") { self.i += 1; let v = self.or()?; if self.is(")") { self.i += 1 } v } else { let v = self.t.get(self.i).is_some_and(|x| ENV_TRUE.contains(x)); self.i += 1; v };
            self.d -= 1; Some(r)
        }
    }
    let mut p = P { t, i: 0, d: 0 }; p.or() == Some(true) && p.i >= p.t.len()
}
/// Podaje `f` kolejne czynne, przycięte, niepuste wiersze. `load(nazwa)` zwraca treść dołączanego pliku.
pub fn preprocess(text: &str, load: &mut dyn FnMut(&str) -> Option<String>, stats: &mut Counts, f: &mut dyn FnMut(&str)) { prep(text, load, stats, f, 0) }
fn prep(text: &str, load: &mut dyn FnMut(&str) -> Option<String>, stats: &mut Counts, f: &mut dyn FnMut(&str), depth: u32) {
    let (mut stack, mut active): (Vec<(bool, bool)>, bool) = (vec![], true); let mut skipped = 0;
    for l in py::lines(text.strip_prefix('\u{feff}').unwrap_or(text)) {
        let l = py::strip(l); if l.is_empty() { continue; }
        if let Some(d) = l.strip_prefix("!#") {
            if let Some(e) = d.strip_prefix("if").filter(|e| e.is_empty() || e.starts_with([' ', '\t', '('])) { let v = eval_cond(e); stack.push((v, active)); active &= v; }
            else if d.starts_with("else") { if let Some(x) = stack.last_mut() { active = x.1 && !x.0; x.0 = !x.0 } }
            else if d.starts_with("endif") { if let Some(x) = stack.pop() { active = x.1 } }
            else if let Some(n) = d.strip_prefix("include") && active && depth < MAX_INCLUDE_DEPTH {
                if let Some(s) = load(py::strip(n)) { inc(stats, "includes"); prep(&s, load, stats, f, depth + 1) } else { inc(stats, "include_missing") }
            }
            continue;
        }
        if active { f(l) } else { skipped += 1 }
    }
    if skipped > 0 { *stats.entry("pre_skipped".into()).or_insert(0) += skipped }
}

// ------------------------------------------------------------------ nazwy hostów
/// Host małymi literami w punycode, bez końcowej kropki; None = niepoprawny.
pub fn norm_host(h: &str) -> Option<String> {
    let h = py::lower(py::strip(h)); let h = h.trim_end_matches('.'); if h.is_empty() { return None; }
    let h: Cow<str> = if h.is_ascii() { h.into() } else { py::idna(h)?.into() };
    if h.starts_with('[') && h.ends_with(']') { return Some(h.into_owned()); }
    let ok = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'; let b = h.as_bytes();
    (!b.is_empty() && ok(b[0]) && ok(b[b.len() - 1]) && b.iter().all(|c| ok(*c) || matches!(c, b'.' | b'-')) && !h.contains("..")).then(|| h.into_owned())
}
/// Dzieli listę hostów po przecinkach, nie tnąc wpisów /regex/.
pub fn split_domains(s: &str) -> Vec<&str> {
    let (b, n, mut i, mut o) = (s.as_bytes(), s.len(), 0, vec![]);
    while i < n {
        let j = if b[i] == b'~' { i + 1 } else { i };
        if j < n && b[j] == b'/' {
            let mut k = j + 1; while k < n { if b[k] == b'\\' { k += 2; continue; } if b[k] == b'/' && (k + 1 >= n || b[k + 1] == b',') { break; } k += 1 }
            o.push(s.get(i..(k + 1).min(n)).unwrap_or("")); i = k + 2;
        } else { let k = s[i..].find(',').map_or(n, |x| i + x); o.push(&s[i..k]); i = k + 1 }
    }
    o.into_iter().map(py::strip).filter(|t| !t.is_empty()).collect()
}
#[derive(Debug, Default, PartialEq)] pub struct Hosts { pub pos: Vec<String>, pub neg: Vec<String>, pub anc: Vec<String>, pub bad: u32, pub star: bool }
/// Klucze: host, 'nazwa.*', przodkowie jako '>>host', /regex/ bez zmian.
pub fn parse_hosts(prefix: &str) -> Hosts {
    let mut o = Hosts::default();
    for tok in split_domains(prefix) {
        let (neg, t) = match tok.strip_prefix('~') { Some(t) => (true, py::strip(t)), None => (false, tok) };
        if t.is_empty() { o.bad += 1; continue; }
        if t.starts_with('/') { if neg || t.chars().nth(2).is_none() || !t.ends_with('/') || py::longer(t, 512) { o.bad += 1 } else { o.pos.push(t.to_owned()) } continue; }
        let (anc, t) = match t.strip_suffix(">>") { Some(t) => (true, t), None => (false, t) };
        if t == "*" { if !neg && !anc { o.star = true } else { o.bad += 1 } continue; }
        let key = match t.strip_suffix(".*") { Some(h) => norm_host(h).map(|h| h + ".*"), None => norm_host(t) };
        match key { None => o.bad += 1, Some(_) if anc && neg => o.bad += 1, Some(k) if anc => o.anc.push(format!(">>{k}")), Some(k) if neg => o.neg.push(k), Some(k) => o.pos.push(k) }
    }
    o
}

// ------------------------------------------------------------------ przeglądanie selektorów
#[derive(Debug, Clone, PartialEq)] pub enum SelErr { Invalid(&'static str), Unsupported }
use SelErr::{Invalid, Unsupported};
type R<T> = Result<T, SelErr>;
const OPS: &[&str] = &["has", "-abp-has", "if", "not", "if-not", "has-text", "contains", "-abp-contains", "matches-attr", "matches-css", "matches-css-before", "matches-css-after", "matches-media", "matches-path", "matches-prop",
    "matches-property", "min-text-length", "nth-ancestor", "others", "upward", "watch-attr", "xpath", "style", "remove", "remove-attr", "remove-class", "-abp-properties"];
const ACTIONS: &[&str] = &["style", "remove", "remove-attr", "remove-class"]; const GATES: &[&str] = &["matches-path", "matches-media", "watch-attr"]; const HAS: &[&str] = &["has", "-abp-has", "if"];
const HINT: &[&str] = &["-abp-", "has-text", "contains", "if", "matches-", "min-text", "nth-ancestor", "others", "upward", "watch-attr", "xpath", "style", "remove"];
fn proc_hint(s: &str) -> bool { s.match_indices(':').any(|(i, _)| HINT.iter().any(|h| s[i + 1..].starts_with(h))) }
/// `s[i]` to cudzysłów → miejsce za zamykającym.
fn skip_quote(b: &[u8], i: usize) -> Option<usize> { let mut j = i + 1; while j < b.len() { if b[j] == b'\\' { j += 2; continue; } if b[j] == b[i] { return Some(j + 1); } j += 1 } None }
/// `s[j] == '/'` → miejsce za '/regex/flagi'.
fn scan_regex(s: &str, j: usize) -> Option<usize> {
    let b = s.as_bytes(); let (mut k, mut cls) = (j + 1, false);
    while k < b.len() {
        match b[k] { b'\\' => { k += 2; continue; } b']' if cls => cls = false, _ if cls => {} b'[' => cls = true, b'/' => { if k == j + 1 { return None; } k += 1; return Some(k + s[k..].chars().take_while(|c| c.is_alphabetic()).map(char::len_utf8).sum::<usize>()); } _ => {} }
        k += 1;
    }
    None
}
/// `s[i-1] == '('` → miejsce pasującego ')'. Pomija cudzysłowy, znaki po `\` i początkowe /regex/.
fn find_close(s: &str, mut i: usize) -> Option<usize> {
    let b = s.as_bytes(); let ws = |mut j: usize| { while j < b.len() && matches!(b[j], b' ' | b'\t') { j += 1 } j };
    let j = ws(i); if b.get(j) == Some(&b'/') && let Some(k) = scan_regex(s, j) { let k = ws(k); if b.get(k) == Some(&b')') { return Some(k); } }
    let mut d = 1;
    while i < b.len() { match b[i] { b'\\' => { i += 2; continue; } b'"' | b'\'' => if let Some(k) = skip_quote(b, i) { i = k; continue; }, b'(' => d += 1, b')' => { d -= 1; if d == 0 { return Some(i); } } _ => {} } i += 1 }
    None
}
fn find_bracket(b: &[u8], i: usize) -> Option<usize> { let mut j = i + 1; while j < b.len() { match b[j] { b'\\' => { j += 2; continue; } b'"' | b'\'' => { j = skip_quote(b, j)?; continue; } b']' => return Some(j), _ => j += 1 } } None }
#[derive(Debug, Clone, PartialEq)] pub enum Seg<'a> { Css(Cow<'a, str>), Op(String, &'a str) }
/// `:nazwa(` od pozycji i → (nazwa, miejsce za nawiasem).
fn func(b: &[u8], i: usize) -> Option<(usize, usize)> { let mut j = i + 1; if b.get(j) == Some(&b'-') { j += 1 } if !b.get(j)?.is_ascii_alphabetic() { return None; } while b.get(j).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'-') { j += 1 } (b.get(j) == Some(&b'(')).then_some((j, j + 1)) }
/// Dzieli selektor na zwykły CSS i operatory z najwyższego poziomu.
pub fn segments(s: &str) -> R<Vec<Seg<'_>>> {
    let (b, mut o, mut st, mut i) = (s.as_bytes(), vec![], 0, 0);
    while i < b.len() {
        match b[i] {
            b'\\' => { i += 2; continue; }
            b'[' => i = find_bracket(b, i).ok_or(Invalid("bracket"))?, b'"' | b'\'' => { i = skip_quote(b, i).ok_or(Invalid("quote"))?; continue; }
            b'(' => i = find_close(s, i + 1).ok_or(Invalid("paren"))?, b')' | b']' => return Err(Invalid("unbalanced")),
            b':' => if let Some((e, a)) = func(b, i) {
                let name = s[i + 1..e].to_ascii_lowercase(); let k = find_close(s, a).ok_or(Invalid("paren"))?; let arg = &s[a..k];
                if OPS.contains(&&name[..]) { if i > st { o.push(Seg::Css(s[st..i].into())) } o.push(Seg::Op(name, arg)); st = k + 1 }
                else if proc_hint(arg) && has_proc(arg) { return Err(Unsupported); }
                i = k;
            },
            _ => {}
        }
        i += 1;
    }
    if st < s.len() { o.push(Seg::Css(s[st..].into())) }
    Ok(o)
}
fn has_proc(s: &str) -> bool { match segments(s) { Err(Unsupported) => true, Err(_) => false, Ok(v) => v.iter().any(|g| matches!(g, Seg::Op(n, a) if n != "has" && n != "not" || has_proc(a))) } }
/// Argument `:has`/`:not` to zwykły CSS, który Chromium przyjmie sam.
fn native_arg(arg: &str, in_has: bool) -> R<bool> {
    for g in segments(arg)? { match g {
        Seg::Css(t) => if in_has && t.contains(":scope") { return Ok(false); },
        Seg::Op(n, a) if HAS.contains(&&n[..]) => if in_has || a.contains(":scope") || !native_arg(a, true)? { return Ok(false); },
        Seg::Op(n, a) if n == "not" => if !native_arg(a, in_has)? { return Ok(false); }, _ => return Ok(false),
    } }
    Ok(true)
}
fn rebuild(v: &[Seg]) -> R<String> { let mut o = String::new(); for g in v { match g { Seg::Css(t) => o.push_str(t), Seg::Op(n, a) => { o.push_str(if HAS.contains(&&n[..]) { ":has(" } else { ":not(" }); o.push_str(&rebuild(&segments(a)?)?); o.push(')') } } } Ok(o) }
/// Bez { } ; poza cudzysłowem, bez @ na początku i komentarzy, nawiasy i cudzysłowy domknięte.
pub fn valid_css(sel: &str) -> bool {
    let s = py::strip(sel); if s.is_empty() || s.starts_with('@') || s.contains("/*") { return false; }
    let (b, mut i, mut q, mut p) = (s.as_bytes(), 0, 0, 0);
    while i < b.len() { match b[i] { b'\\' => { i += 2; continue; } b'"' | b'\'' => match skip_quote(b, i) { Some(k) => { i = k; continue; } None => return false }, b'{' | b'}' | b';' => return false, b'[' => q += 1, b']' => { q -= 1; if q < 0 { return false; } } b'(' => p += 1, b')' => { p -= 1; if p < 0 { return false; } } _ => {} } i += 1 }
    q == 0 && p == 0
}
fn sanitize_decl(d: &str) -> R<String> {
    const BAD: [&str; 14] = ["url(", "image-set(", "@import", "expression", "\\", "/*", "*/", "//", "{", "}", "javascript:", "-moz-binding", "behavior:", "<"];
    let d = py::strip(d); let l = py::lower(d);
    if d.is_empty() || BAD.iter().any(|b| l.contains(b)) || d.match_indices('/').any(|(i, _)| py::lstrip(&d[i + 1..]).starts_with('/')) { Err(Invalid("style")) } else { Ok(d.to_owned()) }
}
/// Ta sama długość; treść cudzysłowów, [] i () zastąpiona '_'.
fn mask(s: &str) -> Vec<u8> {
    let (mut o, b, mut i, n) = (s.as_bytes().to_vec(), s.as_bytes(), 0, s.len());
    while i < n {
        let (a, z, next) = match b[i] {
            b'\\' => { i += 2; continue; }
            b'"' | b'\'' => { let k = skip_quote(b, i).unwrap_or(n); (i + 1, k.min(n).saturating_sub(1), k) }
            b'[' | b'(' => { let k = if b[i] == b'[' { find_bracket(b, i) } else { find_close(s, i + 1) }.unwrap_or(n - 1); (i + 1, k, k + 1) }
            _ => { i += 1; continue; }
        };
        if a < z { o[a..z].fill(b'_') } i = next;
    }
    o
}
/// Podział po przecinkach z najwyższego poziomu.
pub fn split_top(s: &str) -> Vec<&str> { let m = mask(s); let (mut o, mut st) = (vec![], 0); for k in memchr::memchr_iter(b',', &m) { o.push(py::strip(&s[st..k])); st = k + 1 } o.push(py::strip(&s[st..])); o.retain(|p| !p.is_empty()); o }
/// '.klasa' albo '#id' z ostatniego członu selektora; None = selektor sprawdzany zawsze.
pub fn lowly_key(s: &str) -> Option<&str> {
    let m = mask(s); let mut i = m.iter().rposition(|c| b" >+~\t".contains(c)).map_or(0, |k| k + 1); let mut best = None; let start = |c: u8| c.is_ascii_alphabetic() || c == b'_';
    while i < m.len() {
        if !matches!(m[i], b'#' | b'.') { i += 1; continue; }
        let mut j = i + 1; if m.get(j) == Some(&b'-') { j += 1 } if !m.get(j).is_some_and(|c| start(*c)) { i += 1; continue; }
        while j < m.len() && (m[j].is_ascii_alphanumeric() || matches!(m[j], b'_' | b'-')) { j += 1 }
        let a = i; i = j; if m.get(j).is_some() && s.as_bytes()[j] == b'\\' { continue; }
        if m[a] == b'#' { return Some(&s[a..j]); } best.get_or_insert(&s[a..j]);
    }
    best
}

// ------------------------------------------------------------------ selektor proceduralny → drzewo
fn js_escape(s: &str) -> String { let mut o = String::new(); for c in s.chars() { if "\\^$.|?*+()[]{}/".contains(c) { o.push('\\') } o.push(c) } o }
fn unquote(a: &str) -> Option<String> { let q = a.chars().next().filter(|c| *c == '"' || *c == '\'')?; (a.len() >= 2 && a.ends_with(q)).then(|| a[1..a.len() - 1].replace(&format!("\\{q}"), &q.to_string()).replace("\\\\", "\\")) }
fn re_lit(a: &str) -> Option<J> { let r = a.strip_prefix('/')?; let k = r.rfind('/').filter(|k| *k > 0)?; let f = &r[k + 1..]; f.bytes().all(|b| b.is_ascii_alphabetic()).then(|| json!({"r": &r[..k], "f": f.chars().filter(|c| "imsu".contains(*c)).collect::<String>()})) }
/// Wzorzec tekstu: {"r": wyrażenie, "f": flagi} albo {"t": fragment}.
pub fn parse_pat(arg: &str) -> J { let a = py::strip(arg); if let Some(l) = unquote(a) { return json!({"t": l}); } re_lit(a).unwrap_or_else(|| json!({"t": a})) }
fn exact_pat(arg: &str, wild: bool) -> R<J> {
    let p = parse_pat(arg); let Some(t) = p["t"].as_str() else { return Ok(p) };
    if let Some(r) = re_lit(t) { return Ok(r); } if t.is_empty() { return Err(Invalid("empty")); }
    let mut s = js_escape(t); if wild { s = s.replace("\\*", ".*") } Ok(json!({"r": format!("^{s}$"), "f": ""}))
}
fn is_comb(c: u8) -> bool { matches!(c, b'>' | b'+' | b'~') }
fn comb(t: &str) -> bool { t.bytes().next().is_some_and(is_comb) }
fn norm_comb(t: &str) -> String { let t = py::lstrip(t); if comb(t) { format!(" {} {}", &t[..1], py::lstrip(&t[1..])) } else { format!(" {t}") } }
fn split_compound(t: &str) -> (&str, &str) { t.split_at(mask(t).iter().position(|c| b" >+~\t\n".contains(c)).unwrap_or(t.len())) }
fn frag_ok(f: &str) -> R<()> { let f = py::strip(f); if if comb(f) { valid_css(&format!("*{f}")) } else { valid_css(f) } { Ok(()) } else { Err(Invalid("css")) } }
#[derive(Clone, Copy, PartialEq)] enum Mode { Top, Has, Not }
fn gate(t: &J) -> bool { t[0].as_str().is_some_and(|n| GATES.contains(&n)) }
fn build_chain(segs: Vec<Seg>, mode: Mode, forced: bool) -> R<Vec<J>> {
    // zwykłe :has()/:not() doklejane do sąsiedniego CSS
    let mut m: Vec<Seg> = vec![];
    for g in segs {
        let t: Cow<str> = match g {
            Seg::Css(t) => t,
            Seg::Op(ref n, a) => { let native = if HAS.contains(&&n[..]) && !(forced && mode == Mode::Top) { !a.contains(":scope") && native_arg(a, true)? } else if n == "not" { native_arg(a, false)? } else { false }; if !native { m.push(g); continue; } rebuild(std::slice::from_ref(&g))?.into() }
        };
        if let Some(Seg::Css(x)) = m.last_mut() { x.to_mut().push_str(&t) } else { m.push(Seg::Css(t)) }
    }
    let (mut tasks, mut selecting, mut root): (Vec<J>, bool, usize) = (vec![], false, 0); let last = m.len().wrapping_sub(1);
    let compound = |tasks: &mut Vec<J>, t: &str| -> R<()> { let (c, rest) = split_compound(t); frag_ok(c)?; tasks.push(json!(["matches", c])); if !py::strip(rest).is_empty() { let s = norm_comb(rest); frag_ok(&s)?; tasks.push(json!(["spath", s])) } Ok(()) };
    let rel = |t: &str| if comb(t) { format!("{} {}", &t[..1], py::lstrip(&t[1..])) } else { t.to_owned() };
    for (i, g) in m.into_iter().enumerate() { match g {
        Seg::Css(mut text) => {
            if py::strip(&text).is_empty() && i != last && (selecting || !tasks.is_empty() || mode != Mode::Top) { text.to_mut().push('*') }   // „a:has-text(x) :upward(1)” → dowolny potomek
            let t = py::strip(&text); if t.is_empty() { continue; }
            if mode == Mode::Top && !selecting { if comb(t) { return Err(Invalid("leading combinator")); } frag_ok(t)?; tasks.push(json!(["css", t])); selecting = true }
            else if tasks.is_empty() && mode == Mode::Has { let t = rel(t); frag_ok(&t)?; tasks.push(json!(["css", t])) }
            else if tasks.is_empty() && mode == Mode::Not { if comb(t) { let t = rel(t); frag_ok(&t)?; tasks.push(json!(["has", [["css", t]]])) } else { compound(&mut tasks, t)? } }
            else if b" >+~\t\n".contains(&text.as_bytes()[0]) { let s = norm_comb(&text); frag_ok(&s)?; tasks.push(json!(["spath", s])) }
            else { compound(&mut tasks, &text)? }
        }
        Seg::Op(n, a) => {
            let n = &n[..]; if ACTIONS.contains(&n) { return Err(Invalid("action not last")); }
            if mode == Mode::Top && !selecting && !GATES.contains(&n) {
                selecting = true;
                if n != "xpath" {
                    let t = op_task(n, a)?;
                    // „:not(:matches-path(x)) sel” – zanegowany warunek strony: łańcuch zaczyna się od <html>
                    if n == "not" && t[1].as_array().is_some_and(|x| x.iter().all(gate)) { tasks.push(json!(["css", "html"])); tasks.push(t); root = tasks.len(); continue; }
                    tasks.push(json!(["css", "*"]));
                }
            }
            tasks.push(op_task(n, a)?);
        }
    } }
    if mode == Mode::Top && (!selecting || root > 0 && tasks[root..].iter().all(gate)) { return Err(Invalid("no subject")); }   // inaczej ukryłoby <html>
    if tasks.is_empty() { return Err(Invalid("empty")); }
    Ok(tasks)
}
fn number(a: &str) -> Option<u64> { (!a.is_empty() && a.bytes().all(|b| b.is_ascii_digit())).then(|| a.parse().unwrap_or(u64::MAX)) }
fn op_task(name: &str, arg: &str) -> R<J> {
    let a = py::strip(arg);
    Ok(match name {
        "has" | "-abp-has" | "if" => json!(["has", build_chain(segments(a)?, Mode::Has, false)?]), "not" => json!(["not", build_chain(segments(a)?, Mode::Not, false)?]),
        "if-not" => json!(["not", [["has", build_chain(segments(a)?, Mode::Has, false)?]]]), "has-text" | "contains" | "-abp-contains" => json!(["has-text", parse_pat(a)]),
        "matches-css" | "matches-css-before" | "matches-css-after" => {
            let (p, v) = a.split_once(':').ok_or(Invalid("matches-css"))?; let (p, v) = (py::strip(p).to_lowercase(), py::strip(v)); if p.is_empty() || v.is_empty() { return Err(Invalid("matches-css")); }
            json!(["matches-css", name.strip_prefix("matches-css-"), p, exact_pat(v, false)?])   // jak w uBO: cała wartość, nie fragment
        }
        "matches-attr" => {
            if a.is_empty() { return Err(Invalid("matches-attr")); }
            let (n, rest) = if a.starts_with(['"', '\'']) { a.split_at(skip_quote(a.as_bytes(), 0).ok_or(Invalid("matches-attr"))?) } else { a.split_at(a.find('=').unwrap_or(a.len())) };
            let (n, rest) = (exact_pat(py::strip(n), true)?, py::strip(rest));
            let v = if rest.is_empty() { J::Null } else { let v = py::strip(rest.strip_prefix('=').ok_or(Invalid("matches-attr"))?); if v == "\"\"" || v == "''" { json!({"r": "^$", "f": ""}) } else { exact_pat(v, true)? } };
            json!(["matches-attr", n, v])
        }
        "matches-media" => if a.is_empty() || a.contains(['{', '}', ';']) { return Err(Invalid("matches-media")) } else { json!(["matches-media", a]) },
        "matches-path" => if a.is_empty() { return Err(Invalid("matches-path")) } else { json!(["matches-path", parse_pat(a)]) },
        "matches-prop" | "matches-property" => {
            let (c, v) = a.split_once('=').map_or((a, None), |(c, v)| (c, Some(v))); let c = py::strip(c);
            if c.is_empty() || !c.bytes().all(|b| b.is_ascii_alphanumeric() || b"_$.[]-".contains(&b)) { return Err(Invalid("matches-prop")); }
            json!(["matches-prop", c, match v { Some(v) => exact_pat(py::strip(v), false)?, None => J::Null }])
        }
        "min-text-length" => json!(["min-text-length", number(a).ok_or(Invalid("min-text-length"))?]),
        "upward" | "nth-ancestor" => match number(a) { Some(n @ 1..=255) => json!(["upward", n]), None if name == "upward" && !a.is_empty() && valid_css(a) && !has_proc(a) => json!(["upward", a]), _ => return Err(Invalid("upward")) },
        "watch-attr" => { let u = unquote(a); json!(["watch-attr", u.as_deref().unwrap_or(a).split(',').map(py::strip).filter(|x| !x.is_empty()).collect::<Vec<_>>()]) }
        "xpath" => if a.is_empty() { return Err(Invalid("xpath")) } else { json!(["xpath", a]) }, "others" => if a.is_empty() { json!(["others"]) } else { return Err(Invalid("others")) },
        _ => return Err(Unsupported),
    })
}
/// Wynik kompilacji selektora.
#[derive(Debug, Clone, PartialEq)] pub enum Sel { Hide(String), Style(String, String), Remove(String), Proc(J) }
pub fn compile_selector(raw: &str, forced: bool) -> R<Sel> {
    let s = py::strip(raw); if s.is_empty() || py::longer(s, 4096) { return Err(Invalid("empty")); }
    let mut segs = segments(s)?; let mut action = None;
    if let Some(Seg::Op(n, a)) = segs.last() && ACTIONS.contains(&&n[..]) {
        let a = py::strip(a);
        action = Some(match &n[..] { "style" => json!(["style", sanitize_decl(a)?]), "remove" => if a.is_empty() { json!(["remove"]) } else { return Err(Invalid("remove")) }, n => json!([n, exact_pat(a, false)?]) });
        segs.pop(); if segs.is_empty() { return Err(Invalid("action only")); }
    }
    if segs.iter().any(|g| matches!(g, Seg::Op(n, _) if n == "-abp-properties")) { return Err(Unsupported); }
    let mut native = true;
    for g in &segs { if let Seg::Op(n, a) = g { native = if HAS.contains(&&n[..]) && !forced { !a.contains(":scope") && native_arg(a, true)? } else if n == "not" { native_arg(a, false)? } else { false }; if !native { break; } } }
    let mk = |t: J, a: Option<J>| { let mut m = Map::new(); m.insert("s".into(), s.into()); m.insert("t".into(), t); if let Some(a) = a { m.insert("a".into(), a); } Sel::Proc(J::Object(m)) };
    if native && !forced {
        let css = rebuild(&segs)?; let css = py::strip(&css).to_owned(); if !valid_css(&css) { return Err(Invalid("css")); }
        return Ok(match action { None => Sel::Hide(css), Some(a) => match a[0].as_str() { Some("style") => Sel::Style(css, a[1].as_str().unwrap_or("").to_owned()), Some("remove") => Sel::Remove(css), _ => mk(json!([["css", css]]), Some(a)) } });
    }
    Ok(mk(J::Array(build_chain(segs, Mode::Top, forced)?), action))
}
/// 'sel { decl }' → 'sel:style(decl)'; '{ remove: true; }' → 'sel:remove()'; None = inna postać.
fn css_injection(body: &str) -> Option<String> {
    let b = py::strip(body); if !b.ends_with('}') { return None; } let i = memchr::memchr(b'{', &mask(b)).filter(|i| *i > 0)?;
    let (s, d) = (py::strip(&b[..i]), py::strip(b.get(i + 1..b.len() - 1).unwrap_or(""))); if s.is_empty() || d.is_empty() || d.contains(['{', '}']) { return None; }
    let rm = d.get(..6).filter(|x| x.eq_ignore_ascii_case("remove")).and_then(|_| py::lstrip(&d[6..]).strip_prefix(':')).map(py::lstrip).filter(|x| x.get(..4).is_some_and(|y| y.eq_ignore_ascii_case("true"))).map(|x| py::strip(&x[4..])).is_some_and(|x| x.is_empty() || x == ";");
    Some(if rm { format!("{s}:remove()") } else { format!("{s}:style({d})") })
}
/// Tekst, którym wyjątek `#@#` znosi tę regułę.
fn ident(r: &Sel) -> String { match r { Sel::Hide(c) => c.clone(), Sel::Style(c, d) => format!("{c}:style({d})"), Sel::Remove(c) => format!("{c}:remove()"), Sel::Proc(a) => a["s"].as_str().unwrap_or("").to_owned() } }

// ------------------------------------------------------------------ scriptlety
/// Podział argumentów `+js(…)`.
pub fn split_args(s: &str) -> Vec<String> {
    let (b, n, mut o, mut i) = (s.as_bytes(), s.len(), vec![], 0); let ws = |mut i: usize| { while i < n && matches!(b[i], b' ' | b'\t') { i += 1 } i };
    loop {
        i = ws(i); if i >= n { if !o.is_empty() { o.push(String::new()) } break; }
        let q = b[i];
        if matches!(q, b'\'' | b'"' | b'`') {
            let (mut j, mut closed) = (i + 1, false); while j < n { if b[j] == b'\\' && b.get(j + 1) == Some(&q) { j += 2; continue; } if b[j] == q { closed = true; j += 1; break; } j += 1 }
            let k = ws(j);
            if closed && (k >= n || b[k] == b',') { let q = q as char; o.push(s[i + 1..j - 1].replace(&format!("\\{q}"), &q.to_string())); if k >= n { break; } i = k + 1; if i >= n { o.push(String::new()); break; } continue; }
        }
        let mut j = i; while j < n && b[j] != b',' { j += if b[j] == b'\\' && b.get(j + 1) == Some(&b',') { 2 } else { 1 } }
        o.push(s[i..j].replace("\\,", ",").trim_end_matches([' ', '\t']).to_owned()); if j >= n { break; } i = j + 1; if i >= n { o.push(String::new()); break; }
    }
    o
}
fn canonical_name(n: &str) -> String { let n = py::strip(n); if let Some(c) = sn::canonical(n) { return c.to_owned(); } let n = n.strip_prefix("ubo-").unwrap_or(n); let n = n.strip_suffix(".js").unwrap_or(n); sn::ALIASES.get(n).map_or(n, |x| x).to_owned() }

// ------------------------------------------------------------------ rozpoznanie wierszy i zbieranie danych
/// Znacznik reguły kosmetycznej: (początek, koniec) pierwszego `##`, `#@#`, `#?#`, `#$#`, `#%#`, `$$`, `$@$`…
fn cos_sep(b: &[u8]) -> Option<(usize, usize)> {
    memchr::memchr2_iter(b'#', b'$', b).find_map(|i| {
        let mut j = i + 1; if b.get(j) == Some(&b'@') { j += 1 }
        if b[i] == b'#' { match b.get(j) { Some(b'?' | b'%') => j += 1, Some(b'$') => { j += 1; if b.get(j) == Some(&b'?') { j += 1 } } _ => {} } }
        (b.get(j) == Some(&b[i])).then_some((i, j + 1))
    })
}
fn hosts_line(l: &str) -> Option<&str> { let r = ["0.0.0.0", "127.0.0.1", "0", "::1", "::"].iter().find_map(|p| l.strip_prefix(p).filter(|r| r.starts_with(py::is_space)))?; let r = py::lstrip(r); (!r.is_empty()).then_some(r) }
const HOSTS_SKIP: [&str; 7] = ["localhost", "localhost.localdomain", "local", "broadcasthost", "0.0.0.0", "ip6-localhost", "ip6-loopback"];
type Fx<K, V> = IndexMap<K, V, FxBuildHasher>;
type Entry = Vec<(&'static str, Fx<String, J>)>;
/// Zbiera reguły ze wszystkich list.
#[derive(Default)] pub struct Builder {
    pub site: Fx<String, Entry>, pub lowly: Fx<String, IndexSet<String, FxBuildHasher>>, pub high: IndexSet<String, FxBuildHasher>, pub unhide: IndexSet<String, FxBuildHasher>,
    /// (filtr, numer listy w `ids`)
    pub net: Vec<(String, u32)>, pub ids: Vec<String>, pub counts: Counts, pub detail: IndexMap<String, Counts>, pub dropped: Counts, pub errors: u64, re_keys: Vec<String>, last: usize,
}
impl Builder {
    pub fn new() -> Self { Self::default() }
    fn drop(&mut self, w: &str) { inc(&mut self.dropped, w) }
    fn ok(&mut self, id: &str, kind: &str) { inc(&mut self.counts, id); if let Some(d) = self.detail.get_mut(id) { inc(d, kind) } else { inc(self.detail.entry(id.to_owned()).or_default(), kind) } }
    fn field(&mut self, key: &str, f: &'static str) -> &mut Fx<String, J> {
        let i = match self.site.get_index_of(key) { Some(i) => i, None => { if key.starts_with('/') { self.re_keys.push(key.to_owned()) } self.site.insert(key.to_owned(), vec![]); self.site.len() - 1 } };
        let e = &mut self.site[i]; let k = e.iter().position(|x| x.0 == f).unwrap_or_else(|| { e.push((f, Fx::default())); e.len() - 1 }); &mut e[k].1
    }
    fn put(&mut self, key: &str, f: &'static str, dk: &str, v: impl FnOnce() -> J) { let m = self.field(key, f); if !m.contains_key(dk) { m.insert(dk.to_owned(), v()); } }
    fn text(&mut self, key: &str, f: &'static str, s: &str) { self.put(key, f, s, || s.into()) }
    fn network(&mut self, l: String, id: &str, kind: &str) { if self.ids.get(self.last).is_none_or(|x| x != id) { self.last = self.ids.iter().position(|x| x == id).unwrap_or_else(|| { self.ids.push(id.to_owned()); self.ids.len() - 1 }) } self.net.push((l, self.last as u32)); self.ok(id, kind) }
    /// Jeden wiersz listy (po preprocesorze).
    pub fn add(&mut self, l: &str, id: &str, trusted: bool) {
        if py::longer(l, MAX_LINE) { return self.drop("line_too_long"); }
        let b = l.as_bytes(); let c0 = b.first().copied().unwrap_or(b'!'); if c0 == b'!' { return; }
        if c0 == b'[' { if ["[Adblock", "[uBlock", "[AdGuard"].iter().any(|p| l.starts_with(p)) { return; } if l.starts_with("[$") { return self.drop("adguard_modifier"); } }
        if b"0123:".contains(&c0) && let Some(r) = hosts_line(l) { return self.hosts(r, id); }
        if c0 == b'|' || l.starts_with("@@") { return self.network(l.to_owned(), id, "net"); }
        if let Some((a, z)) = cos_sep(b) {
            let p = &l[..a];
            if p.is_empty() || !p.contains([' ', '\t']) && (!p.contains(['|', '^', '@', '"', '\'']) || p.starts_with('/') || p.starts_with("~/") || p.contains(",/") || p.contains(",~/")) {
                if c0 == b'#' && a != 0 { return; }   // „# komentarz” (pliki hosts)
                return self.cosmetic(p, &l[a..z], &l[z..], id, trusted);
            }
        }
        if c0 == b'#' { return; }
        self.network(l.to_owned(), id, "net")
    }
    fn hosts(&mut self, r: &str, id: &str) {
        for h in r.split('#').next().unwrap_or("").split(py::is_space).filter(|h| !h.is_empty() && !HOSTS_SKIP.contains(h)) {
            match norm_host(h).filter(|k| k.contains('.')) { Some(k) => self.network(format!("||{k}^"), id, "hosts"), None => self.drop("hosts_invalid") }
        }
    }
    fn cosmetic(&mut self, prefix: &str, sep: &str, body: &str, id: &str, trusted: bool) {
        let mut body: Cow<str> = py::strip(body).into(); if body.is_empty() { self.errors += 1; return; }
        if sep == "$$" || sep == "$@$" { return self.drop("html_filter"); } if sep.contains('%') { return self.drop("adguard_js"); }
        let (exc, forced, inj) = (sep.contains('@'), sep.contains('?'), sep.contains('$'));
        if inj || body.ends_with('}') && body.contains('{') && !body.starts_with("+js(") {   // AdGuard #$# i ABP „##sel {decl}” → :style() / :remove()
            match css_injection(&body) { Some(c) => { body = c.into(); inc(self.detail.entry(id.to_owned()).or_default(), "css_injection") } None if inj => { self.errors += 1; return self.drop("css_injection_invalid"); } None => {} }
        }
        let mut h = parse_hosts(prefix);
        if h.bad > 0 { self.drop("bad_hostname"); if h.pos.is_empty() && h.neg.is_empty() && h.anc.is_empty() && !h.star { return; } }
        if !forced && body.starts_with("+js(") && (sep == "##" || sep == "#@#") { return self.scriptlet(&body, exc, h, id, trusted); }
        if body.starts_with('^') { return self.drop("html_filter"); }
        if !h.anc.is_empty() { self.drop("cos_ancestor"); h.anc.clear(); if h.pos.is_empty() && !h.star { return; } }
        if exc { return self.exception(&body, forced, &h, id); }
        let r = match compile_selector(&body, forced) { Ok(r) => r, Err(Unsupported) => return self.drop("cos_unsupported"), Err(_) => { self.errors += 1; return self.drop("cos_invalid"); } };
        if h.star || h.pos.is_empty() {
            let Sel::Hide(css) = &r else { return self.drop("generic_procedural") };
            let pieces = if h.star { vec![&css[..]] } else { split_top(css) };
            for p in &pieces { match lowly_key(p).filter(|_| !h.star) { Some(k) => { if let Some(s) = self.lowly.get_mut(k) { s.insert(p.to_string()); } else { self.lowly.entry(k.to_owned()).or_default().insert(p.to_string()); } } None => { self.high.insert(p.to_string()); } } }
            for n in &h.neg { for p in &pieces { self.text(n, "unhide", p) } }
            return self.ok(id, "generic");
        }
        let idt = ident(&r);
        for k in &h.pos { match &r { Sel::Hide(c) => self.text(k, "hide", c), Sel::Style(c, d) => self.put(k, "style", &idt, || json!([c, d])), Sel::Remove(c) => self.text(k, "remove", c), Sel::Proc(a) => self.put(k, "proc", &idt, || a.clone()) } }
        for k in &h.neg { self.text(k, "unhide", &idt) }
        self.ok(id, "specific")
    }
    fn exception(&mut self, body: &str, forced: bool, h: &Hosts, id: &str) {
        let r = compile_selector(body, forced).ok(); let mut texts = vec![body.to_owned()]; if let Some(t) = r.as_ref().map(ident).filter(|t| t != body) { texts.push(t) }
        if h.pos.is_empty() || h.star {
            if !h.neg.is_empty() && h.pos.is_empty() && !h.star { return self.drop("cos_exception_negated_only"); }
            for t in &texts { if matches!(r, Some(Sel::Hide(_))) { for p in split_top(t) { self.unhide.insert(p.to_owned()); } } else { self.unhide.insert(t.clone()); } }
            return self.ok(id, "generic_unhide");
        }
        for k in &h.pos { for t in &texts { self.text(k, "unhide", t) } }
        self.ok(id, "unhide")
    }
    fn scriptlet(&mut self, body: &str, exc: bool, mut h: Hosts, id: &str, trusted: bool) {
        let Some(inner) = body[4..].strip_suffix(')') else { self.errors += 1; return self.drop("js_invalid") };
        let mut keys = std::mem::take(&mut h.pos); keys.append(&mut h.anc);
        if py::strip(inner).is_empty() {
            if !exc { return self.drop("js_empty"); } if keys.is_empty() { return self.drop("unjs_generic"); }
            for k in &keys { self.put(k, "unjs", "*", || json!(["*"])) } return self.ok(id, "unjs");
        }
        let mut args = split_args(inner); let name = canonical_name(&args.remove(0)); if name.is_empty() { self.errors += 1; return self.drop("js_invalid"); }
        let dk = json!([name, args]).to_string();
        if exc { if keys.is_empty() { return self.drop("unjs_generic"); } for k in &keys { self.put(k, "unjs", &dk, || json!([name, args])) } return self.ok(id, "unjs"); }
        if keys.is_empty() { return self.drop("js_generic"); }
        if (name.starts_with("trusted-") || sn::TRUSTED_ONLY.contains(&name[..])) && !trusted { return self.drop("js_untrusted"); }
        if !sn::KNOWN.contains(&name[..]) { return self.drop("js_unknown"); }
        let set = name == "set-attr" || name == "trusted-set-attr";
        if set && args.len() >= 2 && args[1].split('|').any(|a| py::strip(a).to_lowercase().starts_with("on")) || (set || name == "href-sanitizer") && args.iter().any(|a| a.to_lowercase().contains("javascript:")) { return self.drop("js_unsafe"); }
        for k in &keys { let m = self.field(k, "js"); match m.get_mut(&dk) { None => { m.insert(dk.clone(), json!([name, args, trusted])); } Some(c) => if trusted { c[2] = true.into() } } }
        for k in &h.neg { self.put(k, "unjs", &dk, || json!([name, args])) }
        self.ok(id, "js")
    }
    /// Reguły stron: (klucz, JSON).
    pub fn site_rows(&self) -> impl Iterator<Item = (&str, String)> {
        self.site.iter().map(|(k, e)| {
            let mut s = String::from("{"); for (i, (f, m)) in e.iter().enumerate() { if i > 0 { s.push(',') } s.push('"'); s.push_str(f); s.push_str("\":["); for (j, v) in m.values().enumerate() { if j > 0 { s.push(',') } s.push_str(&v.to_string()) } s.push(']') } s.push('}'); (&k[..], s)
        }).chain((!self.re_keys.is_empty()).then(|| ("/", json!({"re": self.re_keys}).to_string())))
    }
    pub fn compile_net(&self) -> netfilter::Compiled { netfilter::compile_network(self.net.iter().map(|(t, i)| (&t[..], &self.ids[*i as usize][..])), None) }
    /// cos.luna
    pub fn cos_bytes(&self) -> Vec<u8> {
        let mut w = W::new(crate::cosmetic::MAGIC); let list = |w: &mut W, v: &IndexSet<String, FxBuildHasher>| { w.u32(v.len() as u32); for s in v { w.str(s) } };
        w.u32(self.lowly.len() as u32); for (k, v) in &self.lowly { w.str(k); list(&mut w, v) } list(&mut w, &self.high); list(&mut w, &self.unhide); w.0
    }
}

// ------------------------------------------------------------------ baza reguł stron
const SITE_MAGIC: &[u8; 8] = b"LUNASIT1";
/// site.luna: indeks (skrót klucza, miejsce, długość) w pamięci, a treść czytana z dysku dopiero dla odwiedzanej strony.
pub struct SiteDb { f: std::sync::Mutex<std::fs::File>, ix: Vec<(u64, u32, u32)>, base: u64 }
impl SiteDb {
    pub fn write<'a>(path: &Path, rows: impl Iterator<Item = (&'a str, String)>) -> std::io::Result<()> {
        let (mut ix, mut d) = (vec![], Vec::<u8>::new()); for (k, v) in rows { let a = d.len() as u32; let mut w = W::default(); w.str(k); w.str(&v); d.extend(w.0); ix.push((py::h64(k.as_bytes()), a, d.len() as u32 - a)) }
        ix.sort_unstable(); let mut w = W::new(SITE_MAGIC); w.u32(ix.len() as u32); w.u32(d.len() as u32); for (h, a, n) in ix { w.u64(h); w.u32(a); w.u32(n) } w.0.extend(d); std::fs::write(path, w.0)
    }
    pub fn open(path: &Path) -> std::io::Result<SiteDb> {
        use std::io::{Error, ErrorKind, Read}; let bad = |_: Bad| Error::new(ErrorKind::InvalidData, "uszkodzona baza reguł stron");
        let mut f = std::fs::File::open(path)?; let size = f.metadata()?.len(); let mut h = [0; 16]; f.read_exact(&mut h)?;
        let mut r = Rd::new(&h, SITE_MAGIC).map_err(bad)?; let (n, len) = (r.u32().map_err(bad)? as u64, r.u32().map_err(bad)? as u64); let base = 16 + n * 16; if base + len != size { return Err(bad(Bad)); }
        let mut b = vec![0; n as usize * 16]; f.read_exact(&mut b)?; let mut r = Rd(&b); let mut ix = Vec::with_capacity(n as usize);
        for _ in 0..n { let x = (r.u64().map_err(bad)?, r.u32().map_err(bad)?, r.u32().map_err(bad)?); if x.1 as u64 + x.2 as u64 > len { return Err(bad(Bad)); } ix.push(x) }
        if !ix.is_sorted() { return Err(bad(Bad)); } Ok(SiteDb { f: std::sync::Mutex::new(f), ix, base })
    }
    pub fn len(&self) -> usize { self.ix.len() }
    pub fn is_empty(&self) -> bool { self.ix.is_empty() }
    pub fn get(&self, key: &str) -> Option<J> {
        use std::io::{Read, Seek, SeekFrom}; let h = py::h64(key.as_bytes()); let i = self.ix.partition_point(|x| x.0 < h);
        for x in self.ix[i..].iter().take_while(|x| x.0 == h) {
            let mut b = vec![0; x.2 as usize]; { let mut f = self.f.lock().unwrap_or_else(|e| e.into_inner()); f.seek(SeekFrom::Start(self.base + x.1 as u64)).ok()?; f.read_exact(&mut b).ok()?; }
            let mut r = Rd(&b); if r.str().ok()? == key { return serde_json::from_str(r.str().ok()?).ok(); }
        }
        None
    }
}

// ------------------------------------------------------------------ całość
fn read(path: &Path, dropped: &mut Counts) -> Option<String> {
    if path == Path::new(catalog::LUNA_PATH) { return Some(catalog::LUNA_FILTERS.to_owned()); }
    if std::fs::metadata(path).is_ok_and(|m| m.len() > MAX_FILE) { inc(dropped, "file_too_big"); return None; }
    match std::fs::read(path) { Ok(b) => Some(String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())), Err(_) => { inc(dropped, "file_missing"); None } }
}
/// Kompiluje konfigurację (`catalog::build_config`) do katalogu `out`; zwraca zawartość info.json.
pub fn compile_lists(cfg: &J, out: &Path, lists_dir: Option<&Path>) -> std::io::Result<J> {
    let t0 = Instant::now(); std::fs::create_dir_all(out)?; let (mut b, mut ps) = (Builder::new(), Counts::new()); let s = |v: &J| v.as_str().unwrap_or("").to_owned();
    for e in cfg["lists"].as_array().into_iter().flatten() {
        let id = Some(s(&e["id"])).filter(|x| !x.is_empty()).unwrap_or("?".into()); let path = PathBuf::from(s(&e["path"]));
        let path = match lists_dir { Some(d) if !path.is_absolute() && path != Path::new(catalog::LUNA_PATH) => d.join(path), _ => path };
        let text = read(&path, &mut b.dropped); b.counts.entry(id.clone()).or_insert(0); let Some(text) = text else { continue };
        let trusted = e["trusted"].as_bool().unwrap_or(false); let mut incs: IndexMap<String, PathBuf> = IndexMap::new();
        for p in e["includes"].as_array().into_iter().flatten() { let p = PathBuf::from(s(p)); let n = p.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(); if let Some((_, x)) = n.split_once("__") { incs.entry(x.to_owned()).or_insert(p.clone()); } incs.insert(n, p); }
        let mut dropped = Counts::new();
        let mut load = |n: &str| { if !catalog::safe_include_name(n) { return None; } let p = incs.get(n).cloned().or_else(|| lists_dir.map(|d| d.join(format!("{id}__{n}"))).filter(|p| p.is_file()))?; read(&p, &mut dropped) };
        preprocess(&text, &mut load, &mut ps, &mut |l| b.add(l, &id, trusted));
        for (k, v) in dropped { *b.dropped.entry(k).or_insert(0) += v }
    }
    let user = s(&cfg["user"]); if !py::strip(&user).is_empty() { b.counts.entry("user".into()).or_insert(0); preprocess(&user, &mut |_| None, &mut ps, &mut |l| b.add(l, "user", false)) }
    let parse = t0.elapsed().as_millis() as u64;
    // trzy niezależne pliki – równolegle
    let (net, rest) = std::thread::scope(|sc| {
        let (b, cfg) = (&b, cfg);
        let n = sc.spawn(move || { let c = b.compile_net(); std::fs::write(out.join("net.luna"), c.bytes()) });
        let p = sc.spawn(move || -> std::io::Result<Counts> { let mut d = Counts::new(); if let Some(p) = cfg["psl"].as_str().filter(|p| !p.is_empty()) && let Some(t) = read(Path::new(p), &mut d).filter(|t| !t.is_empty()) { std::fs::write(out.join("psl.luna"), psl::bytes(&psl::parse(&t)))? } Ok(d) });
        let r = std::fs::write(out.join("cos.luna"), b.cos_bytes()).and_then(|_| SiteDb::write(&out.join("site.luna"), b.site_rows()));
        let fail = || std::io::Error::other("wątek kompilatora przerwany"); (n.join().unwrap_or_else(|_| Err(fail())), r.and(p.join().unwrap_or_else(|_| Err(fail()))))
    });
    net?; for (k, v) in rest? { *b.dropped.entry(k).or_insert(0) += v }
    let ms = t0.elapsed().as_millis() as u64;
    let info = json!({"format": FORMAT, "counts": b.counts, "total": b.counts.values().sum::<u64>(), "errors": b.errors, "ms": ms, "detail": b.detail, "dropped": b.dropped, "preprocessor": ps,
        "sizes": {"site_keys": b.site.len(), "generic_lowly": b.lowly.values().map(|v| v.len()).sum::<usize>(), "generic_high": b.high.len(), "generic_unhide": b.unhide.len(), "net_items": b.net.len()},
        "timing_ms": {"parse": parse, "net": ms - parse}, "built": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())});
    std::fs::write(out.join("info.json"), pretty(&info))?; Ok(info)
}
/// `json.dumps(…, ensure_ascii=False, indent=1)`
pub(crate) fn pretty(v: &J) -> Vec<u8> { let mut o = vec![]; let mut s = serde_json::Serializer::with_formatter(&mut o, serde_json::ser::PrettyFormatter::with_indent(b" ")); let _ = serde::Serialize::serialize(v, &mut s); o }
fn with_ext(p: &Path, e: &str) -> PathBuf { let mut s = p.as_os_str().to_owned(); s.push(e); s.into() }
/// Podproces kompilatora (`Luna --luna-adblock-compile <listy> <wynik> <config.json>`); `args` bez nazwy programu i przełącznika. Zwraca kod wyjścia.
pub fn main(args: &[String]) -> i32 {
    let [lists, out, cfg] = args else { eprintln!("usage: compiler <lists_dir> <out_dir> <config.json>"); return 2 };
    let out = std::path::absolute(out.trim_end_matches(['\\', '/'])).unwrap_or_else(|_| out.into()); let tmp = with_ext(&out, ".tmp"); let (lists, cfg, o2, t2) = (PathBuf::from(lists), cfg.clone(), out.clone(), tmp.clone());
    let run = move || -> Result<(), String> {
        let e = |e: &dyn std::fmt::Display| e.to_string(); let c: J = serde_json::from_str(&std::fs::read_to_string(&cfg).map_err(|x| e(&x))?).map_err(|x| e(&x))?;
        if t2.exists() { let _ = std::fs::remove_dir_all(&t2); } compile_lists(&c, &t2, Some(&lists)).map_err(|x| e(&x))?;
        if o2.exists() { std::fs::remove_dir_all(&o2).map_err(|x| e(&x))? } std::fs::rename(&t2, &o2).map_err(|x| e(&x))
    };
    // głęboko zagnieżdżone selektory: duży stos zamiast wyjątku RecursionError
    let r = std::thread::Builder::new().stack_size(64 << 20).spawn(run).map_err(|e| e.to_string()).and_then(|t| t.join().unwrap_or_else(|_| Err("nieoczekiwany błąd kompilatora".into())));
    match r { Ok(()) => 0, Err(e) => { eprintln!("{e}"); let _ = std::fs::write(with_ext(&out, ".err"), &e); let _ = std::fs::remove_dir_all(&tmp); 1 } }
}
impl SiteDb {
    /// Wszystkie wiersze (klucz, JSON) – do testów i diagnostyki.
    pub fn rows(&self) -> std::io::Result<Vec<(String, String)>> {
        use std::io::{Read, Seek, SeekFrom}; let mut d = vec![]; { let mut f = self.f.lock().unwrap_or_else(|e| e.into_inner()); f.seek(SeekFrom::Start(self.base))?; f.read_to_end(&mut d)?; }
        Ok(self.ix.iter().filter_map(|x| { let mut r = Rd(d.get(x.1 as usize..x.1 as usize + x.2 as usize)?); Some((r.str().ok()?.to_owned(), r.str().ok()?.to_owned())) }).collect())
    }
}
