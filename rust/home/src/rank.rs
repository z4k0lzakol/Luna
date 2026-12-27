//! Ocena podpowiedzi: co z historii, kafelków i zakładek pasuje do wpisywanego tekstu i jak wysoko ma stać.
//! Liczy tylko na danych z tego komputera. Ta sama ocena działa na telefonie (mobile/lib/rank.dart) – zmieniaj obie naraz.
use std::collections::HashMap;
use luna_base::near;
pub use luna_base::fold;

#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Kind { History, Bookmark, Tile }
/// Strona znana Lunie; `visits` – ile razy otwarta, `t` – kiedy ostatnio (sekundy).
#[derive(Clone, Debug)] pub struct Page { pub url: String, pub title: String, pub visits: f64, pub t: f64, pub kind: Kind }
struct Row { p: Page, host: String, full: String, title: String, usage: f64 }
struct Host { name: String, url: String, title: String, visits: f64, t: f64, usage: f64, sure: bool, best: f64 }
struct Past { text: String, key: String, visits: f64, t: f64, usage: f64 }
#[derive(Default)] pub struct Index { rows: Vec<Row>, hosts: Vec<Host>, past: Vec<Past> }

/// Adres http(s) → (schemat, host jak w adresie, host bez „www.”, reszta od „/”).
fn parts(url: &str) -> Option<(&str, &str, &str, &str)> {
    let (sch, r) = url.split_once("://")?; if sch != "http" && sch != "https" { return None; }
    let end = r.find(['/', '?', '#']).unwrap_or(r.len()); let host = r[..end].rsplit('@').next()?; if host.is_empty() { return None; }
    Some((sch, host, host.strip_prefix("www.").unwrap_or(host), &r[end..]))
}
fn unquote(s: &str) -> String {
    let b = s.as_bytes(); let (mut o, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        let hex = |k: usize| b.get(k).and_then(|c| (*c as char).to_digit(16));
        match (b[i], hex(i + 1), hex(i + 2)) { (b'%', Some(x), Some(y)) => { o.push((x * 16 + y) as u8); i += 3; } (b'+', ..) => { o.push(b' '); i += 1; } (c, ..) => { o.push(c); i += 1; } }
    }
    String::from_utf8_lossy(&o).into_owned()
}
/// Szukany tekst z adresu wyników wyszukiwarki; None – to zwykła strona.
pub fn query_of(url: &str) -> Option<String> {
    let (_, _, host, rest) = parts(url)?; let (path, q) = rest.split_once('?')?;
    let key = match host {
        "search.brave.com" | "duckduckgo.com" | "qwant.com" | "perplexity.ai" => "q", "bing.com" | "ecosia.org" if path == "/search" => "q", h if h.starts_with("google.") && path == "/search" => "q",
        "startpage.com" => "query", "search.yahoo.com" => "p", "yandex.com" | "yandex.ru" => "text", _ => return None,
    };
    let v = q.split('#').next()?.split('&').find_map(|x| x.strip_prefix(key)?.strip_prefix('='))?; let v = unquote(v).split_whitespace().collect::<Vec<_>>().join(" ");
    (!v.is_empty() && v.chars().count() <= 120).then_some(v)
}
/// Ta sama strona pod różnymi zapisami adresu: bez „www.”, końcowego „/”, kotwicy i znaczników reklam.
fn same_page(host: &str, rest: &str) -> String {
    let rest = match rest.find('#') { Some(i) if !rest[i..].starts_with("#/") && !rest[i..].starts_with("#!") => &rest[..i], _ => rest };
    let (path, q) = rest.split_once('?').unwrap_or((rest, "")); let q: Vec<_> = q.split('&').filter(|x| !x.is_empty() && !["utm_", "fbclid=", "gclid="].iter().any(|p| x.starts_with(p))).collect();
    format!("{host}{}{}{}", path.trim_end_matches('/'), if q.is_empty() { "" } else { "?" }, q.join("&"))
}
/// Klucz strony do porównań: różne zapisy tego samego adresu dają to samo.
pub fn page_key(url: &str) -> String { parts(url).map_or_else(|| url.to_owned(), |(_, _, h, r)| same_page(&h.to_lowercase(), r)) }
/// Czy każde wpisane słowo zaczyna jakieś słowo tytułu albo adresu (otwarte karty).
pub fn fits(q: &str, title: &str, url: &str) -> bool {
    let (q, t) = (fold(q), fold(title)); let u = parts(url).map_or_else(|| fold(url), |(_, _, h, r)| fold(&format!("{h}{}", unquote(r))));
    q.split_whitespace().next().is_some() && q.split_whitespace().all(|w| { let b = at_word(&t, w).max(at_word(&u, w)); b == 2 || (b == 1 && w.chars().count() >= 3) })
}
/// Częstość i świeżość razem: strona otwierana codziennie wygrywa z otwartą raz, a po dwóch tygodniach przerwy traci połowę.
fn usage(visits: f64, t: f64, now: f64) -> f64 { (1.0 + visits).ln() * (0.25 + 0.75 * 0.5f64.powf(((now - t) / 86400.0).max(0.0) / 14.0)) }
/// 2 – od początku słowa, 1 – w środku, 0 – brak.
fn at_word(hay: &str, w: &str) -> u8 {
    let mut best = 0; for (i, _) in hay.match_indices(w) { if hay[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric()) { return 2; } best = 1; } best
}
impl Row {
    fn path(&self) -> &str { &self.full[self.host.len()..] }
    /// Jak dobrze strona pasuje do jednego słowa; None – wcale.
    fn word(&self, w: &str) -> Option<f64> {
        if self.full.starts_with(w) { return Some(10.0); } let long = w.chars().count() >= 3; let (h, t) = (at_word(&self.host, w), at_word(&self.title, w));
        if self.title.starts_with(w) || h == 2 { return Some(7.0); } if t == 2 { return Some(6.0); } let p = at_word(self.path(), w);
        if p == 2 && long { return Some(3.0); } if long && (h == 1 || t == 1) { return Some(2.0); } (long && p == 1).then_some(1.0)
    }
    /// To samo z drobną literówką: „youtbe” → youtube.com. Tylko w nazwie strony i w tytule.
    fn typo(&self, w: &str) -> Option<f64> { self.word(w).or_else(|| if near(&self.host, w) { Some(5.0) } else { near(&self.title, w).then_some(3.0) }) }
    fn score(&self, words: &[&str], joined: &str, typo: bool) -> Option<f64> {
        let all: Option<f64> = words.iter().map(|w| if typo { self.typo(w) } else { self.word(w) }).sum(); let m = match all { Some(s) => s / words.len() as f64, None if words.len() > 1 && self.host.starts_with(joined) => 8.0, None => return None };
        let root = matches!(self.path(), "" | "/"); let k = match self.p.kind { Kind::Tile => 1.3, Kind::Bookmark => 1.15, Kind::History => 1.0 };
        Some(m * (0.5 + self.usage) * k * if root { 1.2 } else if self.full.len() > 100 { 0.8 } else { 1.0 })
    }
}
fn desc<T>(l: &mut [T], f: impl Fn(&T) -> f64) { l.sort_by(|a, b| f(b).total_cmp(&f(a))); }
impl Index {
    pub fn new(pages: impl IntoIterator<Item = Page>, now: f64) -> Index {
        let mut me = Index::default(); let (mut seen, mut hosts, mut past): (HashMap<String, usize>, HashMap<String, usize>, HashMap<String, usize>) = Default::default();
        for p in pages {
            if let Some(q) = query_of(&p.url) {
                let key = fold(&q); let i = *past.entry(key.clone()).or_insert_with(|| { me.past.push(Past { text: q.clone(), key, visits: 0.0, t: 0.0, usage: 0.0 }); me.past.len() - 1 });
                let x = &mut me.past[i]; x.visits += p.visits; if p.t > x.t { x.t = p.t; x.text = q; } continue;
            }
            let Some((_, _, host, rest)) = parts(&p.url) else { continue }; let key = same_page(host, rest);
            match seen.get(&key) {
                Some(&i) => { let r = &mut me.rows[i]; r.p.visits += p.visits; r.p.t = r.p.t.max(p.t); if r.p.kind == Kind::History { r.p.kind = p.kind; } if r.title.is_empty() { r.title = fold(&p.title); r.p.title = p.title; } }
                None => { let r = Row { host: fold(host), full: fold(&format!("{host}{}", unquote(rest))), title: fold(&p.title), usage: 0.0, p }; seen.insert(key, me.rows.len()); me.rows.push(r); }
            }
        }
        for r in &mut me.rows {
            r.usage = usage(r.p.visits, r.p.t, now); let Some((sch, raw, _, rest)) = parts(&r.p.url) else { continue }; let root = rest.is_empty() || rest == "/";
            let i = *hosts.entry(r.host.clone()).or_insert_with(|| { me.hosts.push(Host { name: r.host.clone(), url: String::new(), title: String::new(), visits: 0.0, t: 0.0, usage: 0.0, sure: false, best: -1.0 }); me.hosts.len() - 1 });
            let h = &mut me.hosts[i]; h.visits += r.p.visits; h.t = h.t.max(r.p.t); h.sure |= r.p.kind == Kind::Tile || (root && r.p.kind == Kind::Bookmark); if root { h.title = r.p.title.clone(); }
            let b = r.usage + if root { 100.0 } else { 0.0 }; if b > h.best { h.best = b; h.url = format!("{sch}://{raw}/"); }
        }
        for h in &mut me.hosts { h.usage = usage(h.visits, h.t, now) + if h.sure { 0.7 } else { 0.0 }; } for x in &mut me.past { x.usage = usage(x.visits, x.t, now); }
        me
    }
    /// Strony pasujące do tekstu, od najtrafniejszej; najwyżej dwie z jednej witryny. Gdy nic nie pasuje dokładnie – najwyżej trzy z drobną literówką.
    pub fn pages(&self, q: &str, max: usize) -> Vec<&Page> {
        let q = fold(q); let bare = |w: &'_ str| -> usize { ["https://www.", "http://www.", "https://", "http://", "www."].iter().find(|p| w.starts_with(**p)).map_or(0, |p| p.len()) };
        let words: Vec<&str> = q.split_whitespace().map(|w| &w[bare(w)..]).filter(|w| !w.is_empty()).collect(); if words.is_empty() { return vec![]; } let joined = words.concat();
        let mut l: Vec<(f64, &Row)> = self.rows.iter().filter_map(|r| Some((r.score(&words, &joined, false)?, r))).collect(); let typo = l.is_empty(); if typo { l = self.rows.iter().filter_map(|r| Some((r.score(&words, &joined, true)?, r))).collect(); } desc(&mut l, |x| x.0); let max = if typo { max.min(3) } else { max };
        let mut n: HashMap<&str, i32> = HashMap::new(); l.into_iter().filter(|(_, r)| { let k = n.entry(&r.host).or_default(); *k += 1; *k <= 2 }).take(max).map(|x| &x.1.p).collect()
    }
    /// Wcześniejsze wyszukiwania pasujące do tekstu (pusty – ostatnie).
    pub fn past(&self, q: &str, max: usize) -> Vec<&str> {
        let q = fold(q.trim()); let mut l: Vec<(f64, &Past)> = if q.is_empty() { self.past.iter().map(|x| (x.t, x)).collect() } else {
            self.past.iter().filter(|x| x.key != q).filter_map(|x| if x.key.starts_with(&q) { Some((2.0 * x.usage, x)) } else if q.len() >= 3 && q.split_whitespace().all(|w| at_word(&x.key, w) == 2) { Some((x.usage, x)) } else { None }).collect()
        };
        if l.is_empty() && !q.is_empty() { l = self.past.iter().filter(|x| x.key != q && q.split_whitespace().all(|w| at_word(&x.key, w) == 2 || near(&x.key, w))).map(|x| (x.usage, x)).collect(); }   // „pogdoa” → „pogoda w górach”
        desc(&mut l, |x| x.0); l.into_iter().take(max).map(|x| &x.1.text[..]).collect()
    }
    /// Najczęściej otwierane witryny: (nazwa, adres).
    pub fn top(&self, max: usize) -> Vec<(&str, &str)> {
        let mut l: Vec<&Host> = self.hosts.iter().filter(|h| h.sure || h.visits >= 2.0).collect(); desc(&mut l, |h| h.usage); l.into_iter().take(max).map(|h| (if h.title.is_empty() { &h.name[..] } else { &h.title[..] }, &h.url[..])).collect()
    }
    /// Dopełnienie adresu: „you” → („youtube.com”, adres strony). Tylko witryny, które naprawdę są w użyciu.
    pub fn inline(&self, typed: &str) -> Option<(String, String)> {
        if typed.is_empty() || typed.contains(char::is_whitespace) || !typed.is_ascii() { return None; }
        let low = typed.to_ascii_lowercase(); let skip = ["https://www.", "http://www.", "https://", "http://", "www."].iter().find(|p| low.starts_with(**p)).map_or(0, |p| p.len()); let rest = &low[skip..]; if rest.is_empty() { return None; }
        if !rest.contains('/') {
            let h = self.hosts.iter().filter(|h| h.name.starts_with(rest) && (h.sure || h.visits >= if rest.len() == 1 { 5.0 } else { 2.0 })).max_by(|a, b| a.usage.total_cmp(&b.usage))?;
            if self.past.iter().any(|x| x.key == rest && x.usage >= h.usage) { return None; }   // to samo słowo częściej jest szukane niż otwierane
            return Some((format!("{typed}{}", &h.name[rest.len()..]), h.url.clone()));
        }
        let mut best: Option<(f64, String, String)> = None;
        for r in &self.rows {
            let Some((sch, raw, host, tail)) = parts(&r.p.url) else { continue }; let full = format!("{host}{tail}"); if !full.is_ascii() || !full.to_ascii_lowercase().starts_with(rest) || (full.contains(['?', '#']) && !rest.contains(['?', '#'])) { continue; }
            let end = full[rest.len()..].find('/').map_or(full.len(), |i| rest.len() + i + 1); if best.as_ref().is_some_and(|b| b.0 >= r.usage) { continue; }
            best = Some((r.usage, format!("{typed}{}", &full[rest.len()..end]), format!("{sch}://{raw}{}", &full[host.len()..end])));
        }
        best.map(|b| (b.1, b.2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: f64 = 1_000_000_000.0;
    fn p(url: &str, title: &str, visits: f64, days: f64) -> Page { Page { url: url.into(), title: title.into(), visits, t: NOW - days * 86400.0, kind: Kind::History } }
    fn index() -> Index {
        Index::new([p("https://www.youtube.com/", "YouTube", 40.0, 0.1), p("https://www.youtube.com/watch?v=1", "Żółwie morskie – film", 1.0, 1.0), p("https://www.youtube.com/watch?v=2", "Koncert", 1.0, 2.0), p("https://www.youtube.com/watch?v=3", "Koncert drugi", 1.0, 2.0),
            p("https://young.example/", "Raz otwarta", 1.0, 0.0), p("https://github.com/luna/luna/issues", "Zgłoszenia", 9.0, 1.0), p("https://github.com/luna/luna", "Luna", 3.0, 1.0), p("http://192.168.1.1/", "Router", 3.0, 3.0),
            p("https://search.brave.com/search?q=pogoda+w+g%C3%B3rach", "pogoda w górach - Brave", 2.0, 1.0), p("https://www.google.com/search?q=pogoda&hl=pl", "pogoda", 1.0, 0.0), p("https://meteo.example/pogoda?utm_source=x", "Pogoda długoterminowa", 5.0, 1.0), p("https://meteo.example/pogoda#mapa", "", 1.0, 0.0),
            Page { kind: Kind::Tile, ..p("https://allegro.pl/", "Allegro", 0.0, 9999.0) }], NOW)
    }
    fn urls(q: &str) -> Vec<String> { index().pages(q, 5).iter().map(|p| p.url.replace("https://", "")).collect() }
    #[test] fn trafnosc() {
        assert_eq!(urls("you")[0], "www.youtube.com/"); assert_eq!(urls("koncert").len(), 2);
        assert_eq!(urls("zolwie"), ["www.youtube.com/watch?v=1"]); assert_eq!(urls("film żółwie"), ["www.youtube.com/watch?v=1"]);   // bez polskich znaków i w innej kolejności
        assert_eq!(urls("you tube")[0], "www.youtube.com/"); assert_eq!(urls("github issues"), ["github.com/luna/luna/issues"]); assert_eq!(urls("https://github.com/luna/luna/i"), ["github.com/luna/luna/issues"]); assert_eq!(urls("www.you")[0], "www.youtube.com/"); assert!(urls("x").is_empty() && urls("nic takiego").is_empty());
        assert_eq!(urls("pogoda"), ["meteo.example/pogoda?utm_source=x"]);   // jedna strona mimo dwóch zapisów, a wyniki wyszukiwania to nie strony
    }
    #[test] fn literowki() {
        assert_eq!(urls("youtbe")[0], "www.youtube.com/"); assert_eq!(urls("gihub")[0], "github.com/luna/luna/issues"); assert_eq!(urls("alegro"), ["allegro.pl/"]); assert_eq!(urls("konecrt").len(), 2); assert_eq!(urls("koncret drugi"), ["www.youtube.com/watch?v=3"]);
        assert!(urls("kot").is_empty() && urls("192.169").is_empty() && urls("przepis").is_empty()); assert_eq!(urls("koncert").len(), 2);   // krótkie słowa, liczby i inne słowa – bez zgadywania
        let i = index(); assert_eq!(i.past("pogdoa", 5), ["pogoda w górach", "pogoda"]); assert!(i.past("przepis", 5).is_empty() && i.past("pogoda xyz", 5).is_empty()); assert_eq!(i.inline("youtbe"), None);
        for q in ["%", "\\", "(", "[a-z", "?", "#", "&", "://", "https://", "\u{0}", "🙂🙂🙂🙂🙂", &"długi tekst ".repeat(2000)] { i.pages(q, 8); i.past(q, 4); i.inline(q); }
    }
    #[test] fn dopelnianie() {
        let i = index(); let f = |s: &str| i.inline(s).unwrap_or_default();
        assert_eq!(f("yo"), ("youtube.com".into(), "https://www.youtube.com/".into())); assert_eq!(f("Www.You").0, "Www.Youtube.com"); assert_eq!(f("al").1, "https://allegro.pl/"); assert_eq!(f("192").1, "http://192.168.1.1/");
        assert_eq!(f("github.com/l"), ("github.com/luna/".into(), "https://github.com/luna/".into())); assert_eq!(f("github.com/luna/luna/i").0, "github.com/luna/luna/issues");
        for x in ["", "young", "kot", "you tube", "żó", "https://", "youtube.com/w"] { assert_eq!(i.inline(x), None, "{x}"); }
    }
    #[test] fn wczesniejsze() {
        let i = index(); assert_eq!(i.past("pog", 5), ["pogoda w górach", "pogoda"]); assert_eq!(i.past("gor", 5), ["pogoda w górach"]); assert_eq!(i.past("", 5), ["pogoda", "pogoda w górach"]); assert_eq!(i.past("pogoda", 5), ["pogoda w górach"]);
        assert_eq!(i.top(2), [("YouTube", "https://www.youtube.com/"), ("github.com", "https://github.com/")]); assert_eq!(query_of("https://www.google.com/maps?q=x"), None);
    }
    #[test] fn szybkosc() {
        let l: Vec<Page> = (0..1000).map(|i| p(&format!("https://strona{}.example/artykul/{i}?a=1", i % 300), &format!("Żółty artykuł numer {i} o pogodzie"), 1.0, i as f64 / 10.0)).collect();
        let t = std::time::Instant::now(); let i = Index::new(l, NOW); let a = t.elapsed(); let t = std::time::Instant::now(); for q in ["a", "ar", "art", "artykul", "zolty numer 7", "strona1"] { i.pages(q, 4); i.past(q, 2); i.inline(q); } println!("indeks {a:?}, sześć wpisanych tekstów {:?}", t.elapsed());
    }
}
