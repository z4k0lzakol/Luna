//! Składa paczkę scriptletów (świat strony). Pliki: adblock/js/scriptlets/<nazwa>.js – jedno wyrażenie `function (R, ...args)`,
//! przed nim komentarze `// @deps: a, b` (pomocnicy dostępni jako R.deps["a"]).
use crate::{pliki, py, scriptlet_names as sn};
use rustc_hash::{FxHashMap, FxHashSet};
use std::{fmt::Write, sync::{LazyLock, RwLock}};

/// Sekret procesu dla prywatnego kanału między ramkami (strony go nie widzą).
pub static SECRET: LazyLock<String> = LazyLock::new(|| py::token_hex(12));
static SR: RwLock<String> = RwLock::new(String::new());
/// Adres bazowy schematu („x<hex>://l/<token>/”), w scriptletach jako R.SR.
pub fn configure(sr: &str) { *SR.write().unwrap_or_else(|e| e.into_inner()) = sr.to_owned() }
pub fn sr() -> String { SR.read().unwrap_or_else(|e| e.into_inner()).clone() }

/// Lekkie, bezpieczne zmniejszenie: bez wierszy z samym komentarzem, wcięć i pustych wierszy.
pub fn strip(src: &str) -> String { let mut o = String::with_capacity(src.len()); for l in py::lines(src) { let l = py::strip(l); if l.is_empty() || l.starts_with("//") { continue; } if !o.is_empty() { o.push('\n') } o.push_str(l) } o }
static RUNTIME: LazyLock<String> = LazyLock::new(|| strip(pliki::RUNTIME));
pub fn runtime_source() -> &'static str { &RUNTIME }
struct S { src: String, deps: Vec<&'static str> }
static ALL: LazyLock<FxHashMap<&str, S>> = LazyLock::new(|| pliki::SCRIPTLETS.iter().filter_map(|(n, raw)| {
    let mut deps = vec![];
    for l in py::lines(raw) { let l = py::strip(l); if l.is_empty() { continue; } let Some(c) = l.strip_prefix("//") else { break }; if let Some(d) = py::lstrip(c).strip_prefix("@deps:") { deps.extend(d.split(',').map(py::strip).filter(|x| !x.is_empty())) } }
    let src = strip(raw); src.starts_with("function").then_some((*n, S { src, deps }))
}).collect());
/// Nazwy scriptletów, które mają plik.
pub fn available() -> Vec<&'static str> { let mut v: Vec<_> = ALL.keys().copied().collect(); v.sort_unstable(); v }

/// Odczyt base64url tak pobłażliwy jak w Pythonie (obce znaki i dopełnienie pominięte).
fn b64(s: &str) -> Option<Vec<u8>> {
    let (mut o, mut q, mut left) = (vec![], 0, 0u8);
    for b in s.bytes() {
        let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => continue };
        match q { 0 => { left = v; q = 1 } 1 => { o.push(left << 2 | v >> 4); left = v & 15; q = 2 } 2 => { o.push(left << 4 | v >> 2); left = v & 3; q = 3 } _ => { o.push(left << 6 | v); q = 0 } }
    }
    (q != 1).then_some(o)
}
/// Treść dla adresu SR + "x/<spec>" (udawane odpowiedzi prevent-xhr): spec = base64url JSON {"t": mime, "b": tekst} albo {"t": mime, "n": długość}.
pub fn fake_body(spec: &str, method: &str) -> Option<(String, Vec<u8>)> {
    static MIME: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"^[A-Za-z0-9][A-Za-z0-9.+-]*/[A-Za-z0-9][A-Za-z0-9.+-]*(?:;\s*charset=[A-Za-z0-9_-]+)?\n?\z").expect("stały wzorzec"));
    if py::longer(spec, 4 << 20) { return None; }
    let raw = spec.split(['?', '#']).next().unwrap_or(""); if !raw.is_ascii() { return None; } 
    let c: serde_json::Value = serde_json::from_slice(&b64(raw)?).ok()?; let c = c.as_object()?;
    let mime = match c.get("t") { None => "text/plain", Some(t) => t.as_str()? }; if !MIME.is_match(mime) { return None; }
    let body = match c.get("n") {
        Some(n) => { let n = n.as_u64().filter(|n| *n <= 500_000)? as usize; let mut o = Vec::with_capacity(n); while o.len() < n { o.extend(py::random(n - o.len() + 16).iter().filter(|b| **b < 248).map(|b| b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"[*b as usize % 62])) } o.truncate(n); o }
        None => { let b = match c.get("b") { None => "", Some(b) => b.as_str()? }; if py::longer(b, 2 << 20) { return None; } b.as_bytes().to_vec() }
    };
    Some((mime.to_owned(), if method.eq_ignore_ascii_case("HEAD") { vec![] } else { body }))
}

/// Reguła `+js(…)` po odjęciu wyjątków.
#[derive(Debug, Clone, PartialEq, Eq, Hash)] pub struct Rule { pub name: String, pub args: Vec<String>, pub trusted: bool }
/// Paczka JS (jedna funkcja; bez warunku hosta) albo None. Pomija nieznane, powtórzone i zaufane z niezaufanych list. `sr`: None = z `configure`.
pub fn build(rules: &[Rule], sr: Option<&str>) -> Option<String> {
    let mut seen = FxHashSet::default(); let mut inv: Vec<(&'static str, &[String])> = vec![];
    for r in rules {
        let Some(c) = sn::canonical(&r.name) else { continue }; let Some((c, _)) = ALL.get_key_value(c).filter(|_| r.trusted || !sn::TRUSTED_ONLY.contains(c)) else { continue };
        let a = &r.args[..r.args.len().min(32)]; if a.iter().any(|x| py::longer(x, 65536)) { continue; } if seen.insert((*c, a)) { inv.push((c, a)) }
    }
    if inv.is_empty() { return None; }
    fn need(n: &'static str, depth: u32, order: &mut Vec<&'static str>, ids: &mut FxHashMap<&'static str, String>) { if ids.contains_key(n) || depth > 8 { return; } let Some(s) = ALL.get(n) else { return }; for d in &s.deps { need(d, depth + 1, order, ids) } ids.insert(n, format!("a{}", order.len())); order.push(n) }
    let (mut order, mut ids) = (vec![], FxHashMap::default()); for (c, _) in &inv { need(c, 0, &mut order, &mut ids) }
    let mut o = String::from("(function(){\"use strict\";var M="); o.push_str(runtime_source()); o.push_str(";var R=M(window,"); match sr { Some(s) => py::js_str(&mut o, s), None => py::js_str(&mut o, &self::sr()) } o.push(','); py::js_str(&mut o, &SECRET); o.push_str(",null);\n");
    for n in &order { let _ = writeln!(o, "var {}={};", ids[n], ALL[n].src); }
    let mut deps: Vec<&str> = order.iter().flat_map(|n| ALL[n].deps.iter().copied()).filter(|d| ids.contains_key(d)).collect(); deps.sort_unstable(); deps.dedup();
    o.push_str("var D={"); for (i, d) in deps.iter().enumerate() { if i > 0 { o.push(',') } py::js_str(&mut o, d); let _ = write!(o, ":{}", ids[d]); } o.push_str("};\nR.boot(function(R){R.deps=D;\n");
    for (c, a) in &inv { let _ = write!(o, "try{{{}(R", ids[c]); for x in *a { o.push(','); py::js_str(&mut o, x) } o.push_str(");}catch(e){}\n") }
    o.push_str("},M);})();"); Some(o)
}
