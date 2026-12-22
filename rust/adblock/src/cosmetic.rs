//! Filtry kosmetyczne: silnik w świecie 7 (adblock/js/cosmetic.js), ogólne selektory (cos.luna) i dane dla hosta.
use crate::{bin::*, netfilter::{DOC, EHIDE, GHIDE, SHIDE}, pliki, py};
use rustc_hash::{FxHashMap, FxHashSet};
use serde_json::{Map, Value as J, json};
use std::collections::{BTreeSet, HashSet};

pub const WORLD_ID: i64 = 7; const MAX_TOKENS: usize = 4096; const MAX_TOKEN_LEN: usize = 256;
pub(crate) const MAGIC: &[u8; 8] = b"LUNACOS1";
/// Źródło silnika (jedno wyrażenie funkcji JS).
pub fn engine_source() -> String { py::strip(&pliki::COSMETIC.replace("\r\n", "\n")).to_owned() }

/// Ogólne selektory: „lowly” po tokenie .klasa/#id, „high” sprawdzane zawsze, „unhide” – ogólne wyjątki.
#[derive(Default)] pub struct Generic { lowly: FxHashMap<Box<str>, Vec<Box<str>>>, high: Vec<Box<str>>, unhide: FxHashSet<Box<str>> }
impl Generic {
    pub fn new<'a>(lowly: impl IntoIterator<Item = (&'a str, Vec<&'a str>)>, high: impl IntoIterator<Item = &'a str>, unhide: impl IntoIterator<Item = &'a str>) -> Generic {
        let unhide: FxHashSet<Box<str>> = unhide.into_iter().filter(|s| !s.is_empty()).map(Into::into).collect(); let ok = |s: &&str| !s.is_empty() && !unhide.contains(*s); let mut seen = FxHashSet::default();
        let high = high.into_iter().filter(|s| ok(s) && seen.insert(*s)).map(Into::into).collect();
        let lowly = lowly.into_iter().filter_map(|(k, v)| { let v: Vec<Box<str>> = v.into_iter().filter(ok).map(Into::into).collect(); (!v.is_empty()).then(|| (k.into(), v)) }).collect();
        Generic { lowly, high, unhide }
    }
    pub fn from_bytes(b: &[u8]) -> Result<Generic, Bad> {
        fn list<'a>(r: &mut Rd<'a>) -> Result<Vec<&'a str>, Bad> { let n = r.n(4)?; (0..n).map(|_| r.str()).collect() }
        let mut r = Rd::new(b, MAGIC)?; let n = r.n(8)?; let lowly = (0..n).map(|_| Ok((r.str()?, list(&mut r)?))).collect::<Result<Vec<_>, Bad>>()?; let (high, un) = (list(&mut r)?, list(&mut r)?); Ok(Generic::new(lowly, high, un))
    }
    /// (klucze lowly, selektory lowly, high, unhide)
    pub fn stats(&self) -> (usize, usize, usize, usize) { (self.lowly.len(), self.lowly.values().map(Vec::len).sum(), self.high.len(), self.unhide.len()) }
    pub fn high_selectors(&self) -> &[Box<str>] { &self.high }
    pub fn generic_unhide(&self) -> Vec<&str> { let mut v: Vec<&str> = self.unhide.iter().map(|s| &**s).collect(); v.sort_unstable(); v }
    /// Selektory „lowly” dla podanych tokenów, bez wyjątków ogólnych i wyjątków hosta.
    pub fn lookup<'a>(&'a self, tokens: &[&str], host_unhide: &HashSet<String>) -> Vec<&'a str> {
        let mut seen: FxHashSet<&str> = FxHashSet::default(); let mut o = vec![];
        for t in tokens.iter().take(MAX_TOKENS) { for s in self.lowly.get(*t).into_iter().flatten() { if !host_unhide.contains(&**s) && seen.insert(s) { o.push(&**s) } } } o
    }
    /// Zapytanie `c?t=…` silnika (surowe, zakodowane – „+” i „%2B” to różne znaki) → treść JSON.
    pub fn lookup_json(&self, query: &str, host_unhide: &HashSet<String>) -> Vec<u8> {
        let un = |s: &str| py::unquote(&s.replace('+', " "));
        let t = query.split('&').filter(|p| !p.is_empty()).map(|p| p.split_once('=').unwrap_or((p, ""))).find(|p| un(p.0) == "t").map_or(String::new(), |p| un(p.1));
        dumps(self.lookup(&parse_tokens(&t), host_unhide)).into_bytes()
    }
    /// Skrypt profilu z danymi tego zbioru.
    pub fn script<'a>(&self, sr: &str, allow: impl IntoIterator<Item = &'a str>) -> String { static_script(sr, self.high.iter().map(|s| &**s), &self.generic_unhide(), allow) }
}
fn dumps<'a>(v: impl IntoIterator<Item = &'a str>) -> String { let mut o = String::from("["); for (i, s) in v.into_iter().enumerate() { if i > 0 { o.push(',') } py::js_str(&mut o, s) } o.push(']'); o }
/// Wartość `t` (już odkodowana) → tokeny ".klasa" / "#id".
pub fn parse_tokens(v: &str) -> Vec<&str> { v.split(' ').filter(|t| t.starts_with(['.', '#']) && t.len() > 1 && !py::longer(t, MAX_TOKEN_LEN)).take(MAX_TOKENS).collect() }

/// Skrypt profilu (świat 7): silnik + {sr, high, gen_unhide, allow}.
pub fn static_script<'a, 'b>(sr: &str, high: impl IntoIterator<Item = &'a str>, gen_unhide: &[&str], allow: impl IntoIterator<Item = &'b str>) -> String {
    let gu: FxHashSet<&str> = gen_unhide.iter().copied().collect(); let allow: BTreeSet<String> = allow.into_iter().filter(|s| !s.is_empty()).map(|d| d.to_lowercase().trim_matches('.').to_owned()).collect();
    let mut o = String::from("(function(){try{("); o.push_str(&engine_source()); o.push_str(")({\"sr\":"); py::js_str(&mut o, sr);
    o.push_str(",\"high\":"); o.push_str(&dumps(high.into_iter().filter(|s| !s.is_empty() && !gu.contains(s) && !s.contains(['{', '}'])))); o.push_str(",\"gen_unhide\":"); o.push_str(&dumps(gen_unhide.iter().copied().filter(|s| !s.is_empty())));
    o.push_str(",\"allow\":"); o.push_str(&dumps(allow.iter().map(|s| &**s))); o.push_str("});}catch(e){}})();"); o
}
/// Skrypt świata 7 z danymi hosta – działa tylko w ramkach, których location.hostname == host.
pub fn host_script(host: &str, data: &J) -> String {
    let mut o = String::from("(function(){if(location.hostname!=="); py::js_str(&mut o, &host.to_lowercase()); o.push_str(")return;var d=");
    if data.is_object() { py::js_to(&mut o, data) } else { o.push_str("{}") } o.push_str(",g=globalThis;if(typeof g.__lc===\"function\")g.__lc(d);else g.__lcq=d;})();"); o
}
fn list(v: &J) -> Vec<&str> { match v { J::String(s) => vec![s], J::Array(a) => a.iter().filter_map(|x| x.as_str()).filter(|s| !s.is_empty()).collect(), _ => vec![] } }
/// Łączy wiersze reguł hosta, uwzględnia wyjątki `#@#` i flagi strony → {flags, hide, style, remove, proc, unhide} (puste pominięte).
pub fn host_data(rows: &[J], flags: u8) -> J {
    let rows: Vec<&Map<String, J>> = rows.iter().filter_map(|r| r.as_object()).collect(); let mut o = Map::new(); o.insert("flags".into(), flags.into()); if flags & (EHIDE | DOC) != 0 { return J::Object(o); }
    let get = |r: &'_ Map<String, J>, k: &str| r.get(k).cloned().unwrap_or(J::Null); let un: BTreeSet<String> = rows.iter().flat_map(|r| r.get("unhide").map(list).unwrap_or_default()).map(str::to_owned).collect();
    if flags & SHIDE == 0 {
        let (mut hide, mut style, mut remove, mut proc): (Vec<J>, Vec<J>, Vec<J>, Vec<J>) = Default::default(); let mut seen: [HashSet<String>; 4] = Default::default();
        for r in &rows {
            for s in list(&get(r, "hide")) { if !un.contains(s) && seen[0].insert(s.into()) { hide.push(s.into()) } }
            for p in get(r, "style").as_array().into_iter().flatten() {
                let Some([J::String(a), J::String(b)]) = p.as_array().map(|x| &x[..]) else { continue }; if a.is_empty() || b.is_empty() || un.contains(&format!("{a}:style({b})")) { continue; }
                if seen[1].insert(format!("{a}\0{b}")) { style.push(json!([a, b])) }
            }
            for s in list(&get(r, "remove")) { if !un.contains(&format!("{s}:remove()")) && seen[2].insert(s.into()) { remove.push(s.into()) } }
            for p in get(r, "proc").as_array().into_iter().flatten() { if !p["t"].is_array() { continue; } let k = p["s"].as_str().map_or_else(|| py::js(p), str::to_owned); if !un.contains(&k) && seen[3].insert(k) { proc.push(p.clone()) } }
        }
        for (k, v) in [("hide", hide), ("style", style), ("remove", remove), ("proc", proc)] { if !v.is_empty() { o.insert(k.into(), v.into()); } }
    }
    if !un.is_empty() && flags & GHIDE == 0 { o.insert("unhide".into(), un.into_iter().collect::<Vec<_>>().into()); }   // silnik odejmuje je od selektorów ogólnych
    J::Object(o)
}
