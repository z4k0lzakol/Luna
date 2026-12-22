//! Kanały RSS i Atom. Parser bez encji zewnętrznych i z limitem rozwijania encji wewnętrznych.
use luna_base::strip;
use roxmltree::{Document, Node, ParsingOptions};

const ATOM: &str = "http://www.w3.org/2005/Atom";
#[derive(Clone, Debug, PartialEq)]
pub struct FeedItem { pub title: String, pub link: String }

/// Bajty → tekst: BOM, deklaracja `encoding=…` albo UTF-8; None – nieznane kodowanie lub błędne znaki.
fn decode(d: &[u8]) -> Option<String> {
    let utf16 = |d: &[u8], be: bool| { if d.len() % 2 != 0 { return None; } let u: Vec<u16> = d.chunks_exact(2).map(|c| if be { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) }).collect(); String::from_utf16(&u).ok() };
    match d { [0xFF, 0xFE, r @ ..] => return utf16(r, false), [0xFE, 0xFF, r @ ..] => return utf16(r, true), [b'<', 0, ..] => return utf16(d, false), [0, b'<', ..] => return utf16(d, true), _ => {} }
    if let Some(r) = d.strip_prefix(b"\xEF\xBB\xBF") { return String::from_utf8(r.to_vec()).ok(); }
    let head = String::from_utf8_lossy(&d[..d.len().min(200)]).into_owned(); let decl = head.strip_prefix("<?xml").and_then(|h| h.split_once("?>")).map_or("", |h| h.0);
    let enc = decl.split_once("encoding").and_then(|(_, r)| { let r = r.trim_start().strip_prefix('=')?.trim_start(); let q = r.chars().next().filter(|c| matches!(c, '"' | '\''))?; r[1..].split(q).next() }).unwrap_or("utf-8").to_lowercase();
    match enc.as_str() {
        "utf-8" | "utf8" => String::from_utf8(d.to_vec()).ok(), "us-ascii" | "ascii" => d.is_ascii().then(|| d.iter().map(|b| *b as char).collect()),
        "iso-8859-1" | "latin1" | "latin-1" => Some(d.iter().map(|b| *b as char).collect()),
        "utf-16" | "utf-16le" | "utf-16be" => None,
        e => { let e = encoding_rs::Encoding::for_label(e.as_bytes()).filter(|e| e.is_single_byte())?; let (s, bad) = e.decode_without_bom_handling(d); (!bad).then(|| s.into_owned()) }
    }
}
/// `findtext(nazwa)`: tekst przed pierwszym elementem w środku.
fn findtext(n: &Node, ns: Option<&str>, tag: &str) -> String {
    n.children().find(|c| c.is_element() && c.tag_name().name() == tag && c.tag_name().namespace() == ns).map(|c| c.children().take_while(|x| !x.is_element()).filter(|x| x.is_text()).filter_map(|x| x.text()).collect()).unwrap_or_default()
}
/// Pierwsze 5 wpisów kanału; None – to nie jest poprawny XML.
pub fn parse_feed(data: &[u8]) -> Option<Vec<FeedItem>> {
    let s = decode(data)?; let doc = Document::parse_with_options(&s, ParsingOptions { allow_dtd: true, ..ParsingOptions::default() }).ok()?;
    // „<:link>” i „:rel=” (pusty przedrostek) roxmltree przyjmuje, a Python uznaje za błąd
    if doc.descendants().any(|n| n.is_element() && (s[n.range()].starts_with("<:") || n.attributes().any(|a| s[a.range()].starts_with(':')))) { return None; }
    let root = doc.root_element(); let all = |ns: Option<&str>, tag: &str| root.descendants().skip(1).filter(|n| n.is_element() && n.tag_name().name() == tag && n.tag_name().namespace() == ns).take(5).collect::<Vec<_>>();
    let mut v = all(None, "item"); if v.is_empty() { v = all(Some(ATOM), "entry"); }
    Some(v.iter().map(|it| {
        let mut title = findtext(it, None, "title"); if title.is_empty() { title = findtext(it, Some(ATOM), "title"); }
        let mut link = strip(&findtext(it, None, "link")).to_owned();
        if link.is_empty() {   // Atom: adres wpisu ma rel="alternate" albo nie ma rel (inne to komentarze, edycja…)
            let ls: Vec<_> = it.children().filter(|c| c.is_element() && c.tag_name().name() == "link" && c.tag_name().namespace() == Some(ATOM)).collect();
            link = ls.iter().find(|x| matches!(x.attribute("rel"), None | Some("alternate"))).or(ls.first()).and_then(|x| x.attribute("href")).map(|x| strip(x).to_owned()).unwrap_or_default();
        }
        FeedItem { title: strip(&title).to_owned(), link }
    }).collect())
}
