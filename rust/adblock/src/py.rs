//! Drobne funkcje Pythona, od których zależy wynik filtrów: strip, splitlines, IDNA 2003, punycode, quote, json.dumps.
use crate::nameprep as np;
use unicode_normalization::UnicodeNormalization;

/// `str.isspace` – także znaki 0x1c–0x1f, których Rust nie uznaje za odstęp.
pub fn is_space(c: char) -> bool { c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c) }
pub fn strip(s: &str) -> &str { s.trim_matches(is_space) }
pub fn lstrip(s: &str) -> &str { s.trim_start_matches(is_space) }
/// `str.lower()` bez przydziału pamięci, gdy tekst jest już mały.
pub fn lower(s: &str) -> std::borrow::Cow<'_, str> {
    if s.is_ascii() { if s.bytes().any(|b| b.is_ascii_uppercase()) { s.to_ascii_lowercase().into() } else { s.into() } } else { s.to_lowercase().into() }
}
/// Długość w znakach jest większa niż `n` (bez liczenia, gdy bajtów jest mniej).
pub fn longer(s: &str, n: usize) -> bool { s.len() > n && s.chars().count() > n }

/// `str.splitlines()`
pub fn lines(s: &str) -> Lines<'_> { Lines(s) }
pub struct Lines<'a>(&'a str);
impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        if self.0.is_empty() { return None; }
        let b = self.0.as_bytes(); let mut i = 0;
        while i < b.len() {
            let n = match b[i] {
                b'\n' | 0x0b | 0x0c | 0x1c..=0x1e => 1,
                b'\r' => if b.get(i + 1) == Some(&b'\n') { 2 } else { 1 },
                0xc2 if b.get(i + 1) == Some(&0x85) => 2,
                0xe2 if b.get(i + 1) == Some(&0x80) && matches!(b.get(i + 2), Some(0xa8 | 0xa9)) => 3,
                _ => { i += 1; continue; }
            };
            let r = &self.0[..i]; self.0 = &self.0[i + n..]; return Some(r);
        }
        let r = self.0; self.0 = ""; Some(r)
    }
}

/// `s.encode("punycode")`
pub fn punycode(s: &str) -> String {
    let t: Vec<u32> = s.chars().map(|c| c as u32).collect();
    let mut out: String = s.chars().filter(|c| c.is_ascii()).collect();
    let base = out.len(); if base > 0 { out.push('-'); }
    let mut ext: Vec<u32> = t.iter().copied().filter(|c| *c >= 128).collect(); ext.sort_unstable(); ext.dedup();
    let (mut n, mut delta, mut bias, mut h) = (128u64, 0u64, 72u64, base as u64);
    for m in ext {
        delta += (m as u64 - n) * (h + 1); n = m as u64;
        for &c in &t {
            if (c as u64) < n { delta += 1; }
            if c as u64 == n {
                let (mut q, mut k) = (delta, 36u64);
                loop {
                    let th = if k <= bias + 1 { 1 } else if k >= bias + 26 { 26 } else { k - bias };
                    let d = |x: u64| (if x < 26 { b'a' + x as u8 } else { b'0' + (x - 26) as u8 }) as char;
                    if q < th { out.push(d(q)); break; }
                    out.push(d(th + (q - th) % (36 - th))); q = (q - th) / (36 - th); k += 36;
                }
                let mut dl = if h == base as u64 { delta / 700 } else { delta / 2 };
                dl += dl / (h + 1); let mut kk = 0; while dl > 455 { dl /= 35; kk += 36; }
                bias = kk + 36 * dl / (dl + 38); delta = 0; h += 1;
            }
        }
        delta += 1; n += 1;
    }
    out
}

fn inr(t: &[(u32, u32)], c: char) -> bool { let c = c as u32; t.binary_search_by(|r| if r.1 < c { std::cmp::Ordering::Less } else if r.0 > c { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal }).is_ok() }
fn to_ascii(label: &str) -> Option<String> {
    let fin = |l: &str| (!l.is_empty() && l.len() < 64).then(|| l.to_owned());
    if label.is_ascii() { return fin(label); }
    let mut m = String::new();
    for c in label.chars() {
        if c.is_ascii() { m.push(c.to_ascii_lowercase()); continue; }
        match np::MAP.binary_search_by_key(&(c as u32), |x| x.0) { Ok(i) => m.push_str(np::MAP[i].1), Err(_) => m.push(c) }
    }
    let l: String = m.nfkc().collect();
    if l.chars().any(|c| inr(np::PROHIBITED, c)) { return None; }
    if l.chars().any(|c| inr(np::RANDAL, c)) {
        if l.chars().any(|c| inr(np::LCAT, c)) { return None; }
        if !l.chars().next().is_some_and(|c| inr(np::RANDAL, c)) || !l.chars().last().is_some_and(|c| inr(np::RANDAL, c)) { return None; }
    }
    if l.is_ascii() { return fin(&l); }
    if l.to_lowercase().starts_with("xn--") { return None; }
    let r = format!("xn--{}", punycode(&l)); (r.len() < 64).then_some(r)
}
/// `s.encode("idna")` (IDNA 2003); None = wyjątek UnicodeError.
pub fn idna(s: &str) -> Option<String> {
    if s.is_empty() { return Some(String::new()); }
    if s.is_ascii() {
        let l: Vec<&str> = s.split('.').collect();
        return (l[..l.len() - 1].iter().all(|x| !x.is_empty()) && l.iter().all(|x| x.len() < 64)).then(|| s.to_owned());
    }
    let mut l: Vec<&str> = s.split(['.', '\u{3002}', '\u{ff0e}', '\u{ff61}']).collect();
    let dot = l.last().is_some_and(|x| x.is_empty()); if dot { l.pop(); }
    let mut o = String::new();
    for x in l { let a = to_ascii(x)?; if !o.is_empty() { o.push('.'); } o.push_str(&a); }
    if dot { o.push('.'); }
    Some(o)
}
/// Zapasowa zamiana nazwy, której IDNA 2003 nie przyjmuje: każda część osobno przez punycode.
pub fn puny_labels(h: &str) -> String {
    h.split('.').map(|l| if l.is_ascii() { l.to_owned() } else { format!("xn--{}", punycode(l)) }).collect::<Vec<_>>().join(".")
}

/// `urllib.parse.quote(s, safe="")`
pub fn quote(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 16);
    for b in s.bytes() { if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) { o.push(b as char) } else { o.push('%'); o.push(HEX[b as usize >> 4] as char); o.push(HEX[b as usize & 15] as char) } }
    o
}
const HEX: &[u8; 16] = b"0123456789ABCDEF";
fn hx(b: u8) -> Option<u8> { (b as char).to_digit(16).map(|x| x as u8) }
/// `urllib.parse.unquote(s)`
pub fn unquote(s: &str) -> String {
    if !s.contains('%') { return s.to_owned(); }
    let b = s.as_bytes(); let mut o = Vec::with_capacity(b.len()); let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && let (Some(x), Some(y)) = (hx(b[i + 1]), hx(b[i + 2])) { o.push(x << 4 | y); i += 3; continue; }
        o.push(b[i]); i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

/// Napis JSON z samych znaków ASCII (`json.dumps(s, ensure_ascii=True)`) – poprawny także jako literał JS.
pub fn js_str(o: &mut String, s: &str) {
    use std::fmt::Write;
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            '\u{8}' => o.push_str("\\b"), '\u{c}' => o.push_str("\\f"), ' '..='~' => o.push(c),
            _ => { let mut u = [0u16; 2]; for x in c.encode_utf16(&mut u) { let _ = write!(o, "\\u{x:04x}"); } }
        }
    }
    o.push('"');
}
/// `json.dumps(v, ensure_ascii=True, separators=(",", ":"))`
pub fn js(v: &serde_json::Value) -> String { let mut o = String::new(); js_to(&mut o, v); o }
pub fn js_to(o: &mut String, v: &serde_json::Value) {
    use serde_json::Value::*;
    match v {
        String(s) => js_str(o, s),
        Array(a) => { o.push('['); for (i, x) in a.iter().enumerate() { if i > 0 { o.push(','); } js_to(o, x); } o.push(']'); }
        Object(m) => { o.push('{'); for (i, (k, x)) in m.iter().enumerate() { if i > 0 { o.push(','); } js_str(o, k); o.push(':'); js_to(o, x); } o.push('}'); }
        x => o.push_str(&x.to_string()),
    }
}

/// Szybki skrót 64-bitowy (mnożenie z zawinięciem) – taki sam przy zapisie i odczycie danych na każdym systemie.
#[inline] pub fn h64(b: &[u8]) -> u64 {
    const K: u64 = 0x9e37_79b9_7f4a_7c15;
    #[inline] fn mix(a: u64, b: u64) -> u64 { let r = (a as u128).wrapping_mul(b as u128); r as u64 ^ (r >> 64) as u64 }
    let mut h = K ^ (b.len() as u64).wrapping_mul(0xa076_1d64_78bd_642f); let mut c = b.chunks_exact(8);
    for x in &mut c { h = mix(h ^ u64::from_le_bytes(x.try_into().unwrap()), 0xe703_7ed1_a0b4_28db); }
    let r = c.remainder(); let mut t = 0u64; for (i, x) in r.iter().enumerate() { t |= (*x as u64) << (8 * i); }
    mix(h ^ t, 0x8ebc_6af0_9c88_c6e3) ^ h.rotate_left(29)
}
/// Losowy napis szesnastkowy z `n` bajtów (`secrets.token_hex`).
pub fn token_hex(n: usize) -> String { random(n).iter().map(|b| format!("{b:02x}")).collect() }
pub fn random(n: usize) -> Vec<u8> { let mut v = vec![0; n]; getrandom::fill(&mut v).expect("generator losowy systemu"); v }
