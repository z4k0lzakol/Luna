//! Zakładki (~/.luna_zakladki.json) i plik zakładek HTML zgodny z innymi przeglądarkami.
use crate::util::{now_i, write_replace};
use luna_base::{data_file, frozen_data, json_dumps, load_json, sync_touch, txt::HOME_FOLDER};
use luna_core::{Dict, List, V, dict};
use std::{cell::RefCell, collections::{HashMap, HashSet}, path::PathBuf};

pub fn bookmarks_path() -> PathBuf { data_file(".luna_zakladki.json") }
thread_local! { static ITEMS: RefCell<Option<List>> = const { RefCell::new(None) }; }
/// Zbiór zakładek `[{title, url, folder}]` – jeden na program.
pub struct Bookmarks;
impl Bookmarks {
    pub fn items() -> List {
        if let Some(l) = ITEMS.with(|i| i.borrow().clone()) { return l; }
        let l = load_json(&bookmarks_path(), List::new(), true).l(); l.retain(|b| b.get("url").str().is_some()); Self::set_items(l.clone()); l
    }
    /// Podmienia listę w pamięci (synchronizacja); zapis – `save()`.
    pub fn set_items(l: List) { ITEMS.with(|i| *i.borrow_mut() = Some(l)); }
    /// Dopisuje zakładki o nowych adresach; zwraca ich liczbę.
    pub fn add_many(new: &[Dict]) -> usize {
        let l = Self::items(); let mut have: HashSet<String> = l.iter().map(|b| b.get("url").s()).collect(); let mut n = 0;
        for b in new { if have.insert(b.get("url").s()) { l.push(b); n += 1; } }
        Self::save(); n
    }
    pub fn save() {
        if frozen_data() { return; }   // po przywróceniu kopii zapasowej
        let p = bookmarks_path(); let _ = write_replace(&p, &p.with_extension("tmp"), json_dumps(&V::List(Self::items()), None).as_bytes()); sync_touch();
    }
    /// Dodaje stronę (albo zmienia folder istniejącej); zwraca true, gdy to nowa zakładka.
    pub fn add(title: &str, url: &str, folder: &str) -> bool {
        let cur = Self::items().iter().find(|b| b.get("url") == *url).and_then(|b| b.dict()); let new = cur.is_none();
        match cur { Some(c) => { let t = if title.is_empty() { c.get("title").s_or(url) } else { title.into() }; c.set("title", t); c.set("folder", folder); } None => Self::items().push(dict! {"title" => if title.is_empty() { url } else { title }, "url" => url, "folder" => folder}) }
        Self::save(); new
    }
    pub fn remove(urls: &[String]) { Self::set_items(Self::items().iter().filter(|b| !urls.contains(&b.get("url").s())).collect()); Self::save(); }
    pub fn has(url: &str) -> bool { Self::items().iter().any(|b| b.get("url") == *url) }
}

fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;") }
/// Plik zakładek w standardowym formacie (Netscape Bookmark File) – czytają go Chrome, Edge, Firefox, Brave, Opera, Safari i Luna;
/// kafelki ekranu głównego trafiają do osobnego folderu.
pub fn bookmarks_html(tiles: &List, bookmarks: &List) -> String { html_at(tiles, bookmarks, now_i()) }
fn html_at(tiles: &List, bookmarks: &List, now: i64) -> String {
    let mut o = String::from("<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n");
    let mut groups: Vec<(String, Vec<(String, String)>)> = vec![(HOME_FOLDER.into(), tiles.iter().filter(|t| t.get("url").truthy()).map(|t| (t.get("name").s(), t.get("url").s())).collect())];
    for b in bookmarks.iter() {
        let f = b.get("folder").s(); let f = if f.is_empty() { "Zakładki".into() } else { f }; let x = (b.get("title").s(), b.get("url").s());
        match groups.iter_mut().find(|g| g.0 == f) { Some(g) => g.1.push(x), None => groups.push((f, vec![x])) }
    }
    for (f, items) in groups.iter().filter(|g| !g.1.is_empty()) {
        o += &format!("    <DT><H3 ADD_DATE=\"{now}\">{}</H3>\n    <DL><p>\n", esc(f));
        for (t, u) in items { o += &format!("        <DT><A HREF=\"{}\" ADD_DATE=\"{now}\">{}</A>\n", esc(u), esc(if t.is_empty() { u } else { t })); }
        o += "    </DL><p>\n";
    }
    o + "</DL><p>\n"
}

/// `html.unescape` z Pythona (pełna lista nazw HTML5 w encje.txt).
pub fn unescape(s: &str) -> String {
    thread_local! { static E: HashMap<&'static str, String> = include_str!("encje.txt").lines().filter_map(|l| { let (k, v) = l.split_once(' ')?; Some((k, v.split(' ').filter_map(|h| char::from_u32(u32::from_str_radix(h, 16).ok()?)).collect())) }).collect(); }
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

/// Atrybuty znacznika (nazwy małymi literami, wartości po `unescape`).
fn attrs(mut s: &str) -> Vec<(String, String)> {
    let mut out = vec![]; let ws = |c: char| c.is_ascii_whitespace() || c == '/';
    loop {
        s = s.trim_start_matches(ws); if s.is_empty() { return out; }
        let n = s.char_indices().skip(1).find(|(_, c)| ws(*c) || *c == '=').map_or(s.len(), |x| x.0); let name = s[..n].to_lowercase(); s = &s[n..]; let mut val = "";
        if let Some(r) = s.trim_start().strip_prefix('=') {
            let r = r.trim_start(); let q = r.chars().next().filter(|c| *c == '"' || *c == '\'');
            if let Some(q) = q { let r = &r[1..]; let e = r.find(q).unwrap_or(r.len()); val = &r[..e]; s = r.get(e + 1..).unwrap_or(""); } else { let e = r.find(|c: char| c.is_ascii_whitespace()).unwrap_or(r.len()); val = &r[..e]; s = &r[e..]; }
        }
        out.push((name, unescape(val)));
    }
}
/// Koniec znacznika `>` z pominięciem wartości w cudzysłowach.
fn tag_end(s: &str) -> Option<usize> {
    let (mut q, mut eq) = (None, false);
    for (i, c) in s.char_indices() { match q { Some(x) => if c == x { q = None; }, None => match c { '>' => return Some(i), '"' | '\'' if eq => q = Some(c), _ => {} } } if !c.is_ascii_whitespace() { eq = c == '=' && q.is_none(); } }
    None
}
/// Zakładki z pliku HTML (eksport z dowolnej przeglądarki): `[{title, url, folder}]` – foldery zagnieżdżone jako „A / B”.
pub fn parse_bookmarks_html(text: &str) -> Vec<Dict> {
    #[derive(PartialEq)] enum M { No, H3, A }
    let (mut out, mut stack, mut pending, mut mode, mut buf, mut href) = (vec![], Vec::<String>::new(), None::<String>, M::No, String::new(), String::new()); let mut r = text;
    while !r.is_empty() {
        let next = r.char_indices().find(|(i, c)| *c == '<' && r[i + 1..].starts_with(|c: char| c.is_ascii_alphabetic() || "/!?".contains(c))).map_or(r.len(), |x| x.0);
        if next > 0 { if mode != M::No { buf += &unescape(&r[..next]); } r = &r[next..]; continue; }
        if let Some(c) = r.strip_prefix("<!--") { r = c.find("-->").map_or("", |e| &c[e + 3..]); continue; }
        if r.starts_with("<!") || r.starts_with("<?") { r = r.find('>').map_or("", |e| &r[e + 1..]); continue; }
        let Some(e) = tag_end(r) else { break }; let (t, rest) = (&r[1..e], &r[e + 1..]); r = rest;
        let (end, t) = match t.strip_prefix('/') { Some(t) => (true, t), None => (false, t) }; let n = t.find(|c: char| c.is_ascii_whitespace() || c == '/').unwrap_or(t.len()); let tag = t[..n].to_lowercase();
        match (end, tag.as_str()) {
            (false, "h3") => { mode = M::H3; buf.clear(); }
            (false, "a") => { mode = M::A; buf.clear(); href = attrs(&t[n..]).into_iter().rfind(|a| a.0 == "href").map(|a| a.1).unwrap_or_default(); }
            (false, "dl") => stack.push(pending.take().unwrap_or_default()),
            (false, "script" | "style" | "title" | "textarea") => {   // treść bez znaczników – aż do zamknięcia
                let low = r.to_ascii_lowercase(); let e = low.find(&format!("</{tag}")).unwrap_or(r.len()); if mode != M::No { buf += &if tag == "title" || tag == "textarea" { unescape(&r[..e]) } else { r[..e].to_owned() }; } r = &r[e..];
            }
            (true, "h3") if mode == M::H3 => { pending = Some(buf.trim().to_owned()); mode = M::No; }
            (true, "a") if mode == M::A => {
                if href.starts_with("http://") || href.starts_with("https://") {
                    let folder = stack.iter().filter(|f| !f.is_empty()).cloned().collect::<Vec<_>>().join(" / "); let t = buf.trim(); out.push(dict! {"title" => if t.is_empty() { &href } else { t }, "url" => &href, "folder" => folder});
                }
                mode = M::No;
            }
            (true, "dl") => { stack.pop(); }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn tam_i_z_powrotem() {
        let b = List::new(); b.push(dict! {"title" => "A & <b> \"ż\" 'x'", "url" => "https://a.pl/?a=1&b=2", "folder" => "Praca / Ważne"}); b.push(dict! {"title" => "", "url" => "http://b.pl", "folder" => ""});
        let k = List::new(); k.push(dict! {"name" => "Kafel", "url" => "https://k.pl"}); let r = parse_bookmarks_html(&bookmarks_html(&k, &b));
        assert_eq!(V::from(r).dumps(None), r#"[{"title": "Kafel", "url": "https://k.pl", "folder": "Ekran główny Luny"}, {"title": "A & <b> \"ż\" 'x'", "url": "https://a.pl/?a=1&b=2", "folder": "Praca / Ważne"}, {"title": "http://b.pl", "url": "http://b.pl", "folder": "Zakładki"}]"#);
    }
}
