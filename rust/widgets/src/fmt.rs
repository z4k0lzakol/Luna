//! Zapis liczb jak w Pythonie, `html.unescape`, liczby z tekstu, drobne wyliczenia dat.
use luna_base::strip;
use std::collections::HashMap;

fn special(x: f64) -> Option<String> { if x.is_nan() { Some("nan".into()) } else if x.is_infinite() { Some(if x > 0.0 { "inf" } else { "-inf" }.into()) } else { None } }
/// `f"{x:.{p}g}"`
pub fn py_g(x: f64, p: usize) -> String {
    if let Some(s) = special(x) { return s; } let p = p.max(1); let trim = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s.to_owned() };
    let s = format!("{:.*e}", p - 1, x); let (m, e) = s.split_once('e').unwrap_or((&s, "0")); let e: i32 = e.parse().unwrap_or(0);
    if (-4..p as i32).contains(&e) { trim(&format!("{:.*}", (p as i32 - 1 - e) as usize, x)) } else { format!("{}e{}{:02}", trim(m), if e < 0 { '-' } else { '+' }, e.abs()) }
}
/// `f"{x:.{p}f}"`
pub fn py_f(x: f64, p: usize) -> String { special(x).unwrap_or_else(|| format!("{x:.p$}")) }
/// `f"{x:,.{p}f}".replace(",", " ")`
pub fn py_group(x: f64, p: usize) -> String {
    let s = py_f(x, p); if !x.is_finite() { return s; } let (neg, s) = s.strip_prefix('-').map_or(("", s.as_str()), |r| ("-", r)); let (i, f) = s.split_at(s.find('.').unwrap_or(s.len()));
    let n = i.len(); let mut o = String::from(neg); for (k, c) in i.chars().enumerate() { if k > 0 && (n - k).is_multiple_of(3) { o.push(' '); } o.push(c); } o + f
}
/// `round(x)`; None – nieskończoność albo NaN
pub fn py_round(x: f64) -> Option<i64> { x.is_finite().then(|| x.round_ties_even() as i64) }
/// Cyfra dziesiętna spoza ASCII (np. arabska) → jej wartość.
fn digit_value(c: char) -> Option<u8> {
    const ZERA: &[u32] = &[0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xde6, 0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90, 0x1b50, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0, 0xff10, 0x104a0, 0x10d30, 0x10d40, 0x11066, 0x110f0, 0x11136, 0x111d0, 0x112f0, 0x11450, 0x114d0, 0x11650, 0x116c0, 0x116d0, 0x116da, 0x11730, 0x118e0, 0x11950, 0x11bf0, 0x11c50, 0x11d50, 0x11da0, 0x11de0, 0x11f50, 0x16130, 0x16a60, 0x16ac0, 0x16b50, 0x16d70, 0x1ccf0, 0x1d7ce, 0x1d7d8, 0x1d7e2, 0x1d7ec, 0x1d7f6, 0x1e140, 0x1e2f0, 0x1e4f0, 0x1e5f1, 0x1e950, 0x1fbf0];
    let c = c as u32; let i = ZERA.partition_point(|z| *z <= c); (i > 0 && c - ZERA[i - 1] < 10).then(|| (c - ZERA[i - 1]) as u8)
}
/// `float(tekst)` – także cyfry spoza ASCII; None – ValueError
pub fn parse_float(s: &str) -> Option<f64> {
    if s.bytes().any(|b| (0x1c..=0x1f).contains(&b)) { return None; }   // tych odstępów float() nie uznaje
    let t: String = strip(s).chars().map(|c| if c.is_ascii() { c } else { digit_value(c).map_or(c, |d| (b'0' + d) as char) }).collect(); luna_base::py_to_float(&t.as_str().into())
}
/// `s[:n]`
pub fn cut(s: &str, n: usize) -> String { s.chars().take(n).collect() }
/// Dzień tygodnia (0 = poniedziałek) dla numeru dnia z `luna_base::today`.
pub fn weekday(day: i64) -> i64 { (day + 3).rem_euclid(7) }

/// `html.unescape` z Pythona (pełna lista nazw HTML5 w encje.txt).
pub fn unescape(s: &str) -> String {
    thread_local! { static E: HashMap<&'static str, String> = include_str!("../dane/encje.txt").lines().filter_map(|l| { let (k, v) = l.split_once(' ')?; Some((k, v.split(' ').filter_map(|h| char::from_u32(u32::from_str_radix(h, 16).ok()?)).collect())) }).collect(); }
    const C1: [u32; 32] = [0x20ac, 0x81, 0x201a, 0x192, 0x201e, 0x2026, 0x2020, 0x2021, 0x2c6, 0x2030, 0x160, 0x2039, 0x152, 0x8d, 0x17d, 0x8f, 0x90, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x2dc, 0x2122, 0x161, 0x203a, 0x153, 0x9d, 0x17e, 0x178];
    let (mut o, mut r) = (String::with_capacity(s.len()), s);
    while let Some(i) = r.find('&') {
        o.push_str(&r[..i]); r = &r[i..]; let t = &r[1..];
        if let Some(n) = t.strip_prefix('#') {
            let (hex, d) = match n.strip_prefix(['x', 'X']) { Some(h) => (true, h), None => (false, n) }; let len = d.bytes().take_while(|c| if hex { c.is_ascii_hexdigit() } else { c.is_ascii_digit() }).count();
            if len == 0 { o.push_str(&r[..2]); r = &r[2..]; continue; }
            let v = d[..len].trim_start_matches('0'); let v = if v.is_empty() { 0 } else if v.len() > 8 { u32::MAX } else { u32::from_str_radix(v, if hex { 16 } else { 10 }).unwrap_or(u32::MAX) };
            match v {
                0 => o.push('\u{fffd}'), 0x0d => o.push('\r'), 0x80..=0x9f => o.extend(char::from_u32(C1[v as usize - 0x80])),
                1..=8 | 0xb | 0xe..=0x1f | 0x7f | 0xfdd0..=0xfdef => {} v if v <= 0x10ffff && v & 0xfffe == 0xfffe => {}
                _ => o.push(char::from_u32(v).unwrap_or('\u{fffd}')),
            }
            r = &d[len..]; r = r.strip_prefix(';').unwrap_or(r); continue;
        }
        let len: usize = t.chars().take(32).take_while(|c| !"\t\n\x0c <&#;".contains(*c)).map(char::len_utf8).sum(); let semi = t[len..].starts_with(';');
        let hit = if len == 0 { None } else { E.with(|e| if semi && let Some(v) = e.get(&t[..len + 1]) { Some((v.clone(), len + 1)) } else { (1..=len).rev().filter(|n| t.is_char_boundary(*n)).find_map(|n| e.get(&t[..n]).map(|v| (v.clone(), n))) }) };
        match hit { Some((v, n)) => { o.push_str(&v); r = &t[n..]; } None => { o.push('&'); r = t; } }
    }
    o + r
}
