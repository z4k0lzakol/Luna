//! Public Suffix List (publicsuffix.org, MPL-2.0; pobierana w trakcie działania). Bez danych – przybliżenie jak `base_domain` Luny.
use crate::{bin::*, py};
use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

pub const RULE: u8 = 1; pub const WILD: u8 = 2; pub const EXC: u8 = 4;
pub type Rules = IndexMap<Box<str>, u8, FxBuildHasher>;
const SLD: [&str; 8] = ["co", "com", "org", "net", "gov", "edu", "ac", "gob"];
const MAGIC: &[u8; 8] = b"LUNAPSL1";

/// Tekst listy → {przyrostek (punycode): flagi}.
pub fn parse(text: &str) -> Rules {
    let mut d = Rules::default();
    for l in py::lines(text) {
        let l = py::strip(l); if l.is_empty() || l.starts_with("//") { continue; }
        let r = l.split(py::is_space).next().unwrap_or("");
        let (f, r) = if let Some(r) = r.strip_prefix('!') { (EXC, r) } else if let Some(r) = r.strip_prefix("*.") { (WILD, r) } else if r.contains('*') { continue } else { (RULE, r) };
        let r = py::lower(py::strip(r)); let r = r.trim_end_matches('.');
        let r = if r.is_ascii() { r.to_owned() } else { py::idna(r).unwrap_or_else(|| py::puny_labels(r)) };
        if !r.is_empty() { *d.entry(r.into()).or_insert(0) |= f }
    }
    d
}
pub fn bytes(d: &Rules) -> Vec<u8> { let mut w = W::new(MAGIC); w.u32(d.len() as u32); for (k, f) in d { w.str(k); w.u8(*f) } w.0 }
fn read(b: &[u8]) -> Result<Rules, Bad> { let mut r = Rd::new(b, MAGIC)?; let n = r.n(5)?; let mut d = Rules::with_capacity_and_hasher(n, FxBuildHasher); for _ in 0..n { let k = r.str()?; d.insert(k.into(), r.u8()?); } Ok(d) }

fn is_ip(h: &str) -> bool { h.contains(':') || h.starts_with('[') || { let mut n = 0; h.split('.').all(|x| { n += 1; !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()) }) && n == 4 } }
fn clean(h: &str) -> std::borrow::Cow<'_, str> { match py::lower(h) { std::borrow::Cow::Borrowed(s) => s.trim_end_matches('.').into(), std::borrow::Cow::Owned(s) => s.trim_end_matches('.').to_owned().into() } }

#[derive(Debug, Default, Clone)] pub struct Psl { data: Option<Rules> }
impl Psl {
    pub fn new(data: Option<Rules>) -> Psl { Psl { data: data.filter(|d| !d.is_empty()) } }
    /// Plik psl.luna albo tekst listy; brak lub uszkodzony = przybliżenie.
    pub fn load(path: &std::path::Path) -> Psl { match std::fs::read(path) { Ok(b) => Psl::new(Some(read(&b).unwrap_or_else(|_| parse(&String::from_utf8_lossy(&b))))), Err(_) => Psl::new(None) } }
    pub fn has_data(&self) -> bool { self.data.is_some() }
    pub fn public_suffix(&self, host: &str) -> String { let h = clean(host); self.suffix(&h).to_owned() }
    fn suffix<'a>(&self, h: &'a str) -> &'a str {
        if h.is_empty() || is_ip(h) { return h; }
        let last = h.rfind('.').map_or(0, |k| k + 1);
        let Some(d) = &self.data else {
            if last > 0 && let Some(k) = h[..last - 1].rfind('.') && SLD.contains(&&h[k + 1..last - 1]) { return &h[k + 1..]; }
            return &h[last..];
        };
        let get = |s: &str| d.get(s).copied().unwrap_or(0); let mut s = h;
        loop {
            let up = s.find('.').map(|k| &s[k + 1..]); let f = get(s);
            if f & EXC != 0 { return up.unwrap_or(""); }
            if f & RULE != 0 || up.is_some_and(|u| get(u) & WILD != 0) { return s; }
            match up { Some(u) => s = u, None => return &h[last..] }
        }
    }
    /// Część przed przyrostkiem publicznym (bez kropki); None gdy host sam jest przyrostkiem albo adresem IP.
    fn split<'a>(&self, h: &'a str) -> Option<(&'a str, &'a str)> { let ps = self.suffix(h); if ps.is_empty() || ps.len() == h.len() { return None; } h.strip_suffix(ps)?.strip_suffix('.').map(|a| (a, ps)) }
    /// 'a.b.example.co.uk' → 'example.co.uk'; sam przyrostek i adres IP zwraca bez zmian.
    pub fn registrable(&self, host: &str) -> String { let h = clean(host); match self.split(&h) { Some((a, ps)) => format!("{}.{ps}", a.rsplit('.').next().unwrap_or(a)), None => h.into_owned() } }
    /// 'b.example.co.uk' → ['example.*', 'b.example.*']
    pub fn entity_keys(&self, host: &str) -> Vec<String> {
        let h = clean(host); if h.is_empty() || is_ip(&h) { return vec![]; } let Some((a, _)) = self.split(&h) else { return vec![] };
        let mut o: Vec<String> = a.rmatch_indices('.').map(|(k, _)| format!("{}.*", &a[k + 1..])).collect(); o.push(format!("{a}.*")); o
    }
}
