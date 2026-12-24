//! Szlak: droga między stronami jako drzewo gwiazd. Tylko w pamięci – znika z zamknięciem Luny i z wyczyszczeniem historii.
use std::cell::RefCell;

#[derive(Clone, Debug, PartialEq)]
pub struct Star { pub id: i64, pub url: String, pub title: String, /** Gwiazda, z której tu się przyszło; 0 – początek szlaku. */ pub from: i64 }
/// Miejsce jednej karty na szlaku: gwiazdy kolejnych wpisów jej historii.
#[derive(Clone, Debug, Default)]
pub struct Track { pub hist: Vec<i64>, pub at: usize, /** Gwiazda, do której karta właśnie wraca. */ pub want: i64, /** Następna strona zaczyna nowy szlak (wpisany adres). */ pub root: bool, /** Gwiazda karty, z której otwarto tę. */ pub from: i64 }
#[derive(Default)]
pub struct Trail { pub stars: Vec<Star>, next: i64 }
const MAX: usize = 300; const FULL: usize = 50;   // tyle wpisów trzyma historia karty w silniku

/// Ta sama strona, choć inne miejsce na niej (#sekcja); adresy „#/…” to osobne strony.
fn same(a: &str, b: &str) -> bool { let cut = |s: &str| match s.split_once('#') { Some((x, f)) if !f.starts_with('/') && !f.starts_with('!') => x.to_owned(), _ => s.to_owned() }; cut(a) == cut(b) }
impl Trail {
    pub fn get(&self, id: i64) -> Option<&Star> { self.stars.iter().find(|s| s.id == id) }
    fn add(&mut self, url: &str, from: i64) -> i64 {
        if let Some(s) = self.stars.iter().find(|s| from != 0 && s.from == from && same(&s.url, url)) { return s.id; }
        if self.stars.len() >= MAX { let id = self.stars.remove(0).id; for s in &mut self.stars { if s.from == id { s.from = 0; } } }
        self.next += 1; self.stars.push(Star { id: self.next, url: url.into(), title: String::new(), from }); self.next
    }
    /// Uzgadnia szlak z historią karty; zwraca bieżącą gwiazdę (0 – brak).
    pub fn sync(&mut self, t: &mut Track, urls: &[String], at: usize, title: &str) -> i64 {
        let Some(url) = urls.get(at) else { return 0 }; t.hist.retain(|_| true); let known = |s: &Trail, i: usize| t.hist.get(i).and_then(|id| s.get(*id)).is_some_and(|s| same(&s.url, url));
        let id = if known(self, at) { t.hist[at] }
        else if at == t.at && at + 1 == t.hist.len() && urls.len() == t.hist.len() && at + 1 < FULL && t.want == 0 && !t.root && self.get(t.hist[at]).is_some() && !self.stars.iter().any(|s| s.from == t.hist[at]) {   // przekierowanie albo podmieniony adres
            let id = t.hist[at]; if let Some(s) = self.stars.iter_mut().find(|s| s.id == id) { s.url = url.clone(); s.title.clear(); } id
        } else {
            if at == t.at && at + 1 == t.hist.len() && at + 1 >= FULL { t.hist.remove(0); } t.hist.truncate(at);   // pełna historia przesuwa się o jeden wpis
            while t.hist.len() < at { let from = t.hist.last().copied().unwrap_or(t.from); let id = self.add(&urls[t.hist.len()], from); t.hist.push(id); }
            let id = if self.get(t.want).is_some() { t.want } else { let from = if t.root { 0 } else { t.hist.last().copied().unwrap_or(t.from) }; if self.get(from).is_some_and(|s| same(&s.url, url)) { from } else { self.add(url, from) } }; t.hist.push(id); id
        };
        t.at = at; t.want = 0; t.root = false; if !title.is_empty() && let Some(s) = self.stars.iter_mut().find(|s| s.id == id) { s.title = title.into(); } id
    }
    /// Droga od początku szlaku do gwiazdy.
    pub fn path(&self, id: i64) -> Vec<i64> { let (mut v, mut i) = (vec![], id); while let Some(s) = self.get(i) { if v.contains(&i) { break; } v.push(i); i = s.from; } v.reverse(); v }
    pub fn root(&self, id: i64) -> i64 { self.path(id).first().copied().unwrap_or(0) }
    /// Początki szlaków, najnowsze pierwsze.
    pub fn roots(&self) -> Vec<Star> { self.stars.iter().rev().filter(|s| self.get(s.from).is_none()).cloned().collect() }
    /// Położenie gwiazd szlaku: (id, kolumna, wiersz); ostatnie liczby – ile kolumn i wierszy.
    pub fn layout(&self, root: i64) -> (Vec<(i64, f64, f64)>, f64, f64) {
        let (mut out, mut row, mut deep) = (vec![], 0.0, 0.0); self.place(root, 0.0, &mut row, &mut deep, &mut out); (out, deep + 1.0, row)
    }
    fn place(&self, id: i64, x: f64, row: &mut f64, deep: &mut f64, out: &mut Vec<(i64, f64, f64)>) -> f64 {
        if x > *deep { *deep = x; } let kids: Vec<i64> = self.stars.iter().filter(|s| s.from == id && s.id != id).map(|s| s.id).collect();
        let y = if kids.is_empty() { *row += 1.0; *row - 1.0 } else { let ys: Vec<f64> = kids.iter().map(|k| self.place(*k, x + 1.0, row, deep, out)).collect(); (ys[0] + ys[ys.len() - 1]) / 2.0 }; out.push((id, x, y)); y
    }
}
thread_local! { static TRAIL: RefCell<Trail> = RefCell::default(); }
pub fn trail<R>(f: impl FnOnce(&mut Trail) -> R) -> R { TRAIL.with(|t| f(&mut t.borrow_mut())) }
pub fn clear_trail() { trail(|t| t.stars.clear()); }

#[cfg(test)]
mod t {
    use super::*;
    fn u(s: &str) -> Vec<String> { s.split(' ').map(|x| format!("https://{x}/")).collect() }
    #[test] fn odnoga_zostaje() {
        let (mut s, mut t) = (Trail::default(), Track::default()); let a = s.sync(&mut t, &u("a"), 0, "A"); let b = s.sync(&mut t, &u("a b"), 1, "B"); let c = s.sync(&mut t, &u("a b c"), 2, "");
        assert_eq!(s.sync(&mut t, &u("a b c"), 1, ""), b); let d = s.sync(&mut t, &u("a b d"), 2, ""); assert_ne!(c, d); assert_eq!(s.path(d), [a, b, d]); assert_eq!(s.path(c), [a, b, c]); assert_eq!(s.stars.len(), 4);
        t.want = c; assert_eq!(s.sync(&mut t, &u("a b d c"), 3, ""), c); assert_eq!(s.path(c), [a, b, c]); assert_eq!(s.stars.len(), 4);   // powrót na starą odnogę nie dokłada gwiazdy
        let (l, w, h) = s.layout(a); assert_eq!((l.len(), w, h), (4, 3.0, 2.0));
    }
    #[test] fn przekierowanie_i_sekcje() {
        let (mut s, mut t) = (Trail::default(), Track::default()); let a = s.sync(&mut t, &["https://a/x".into()], 0, ""); assert_eq!(s.sync(&mut t, &["https://a/y".into()], 0, "Y"), a); assert_eq!(s.get(a).unwrap().url, "https://a/y");
        assert_eq!(s.sync(&mut t, &["https://a/y".into(), "https://a/y#dalej".into()], 1, ""), a); assert_eq!(s.stars.len(), 1);
        t.root = true; let r = s.sync(&mut t, &["https://a/y".into(), "https://a/y#dalej".into(), "https://b/".into()], 2, ""); assert_eq!(s.get(r).unwrap().from, 0); assert_eq!(s.roots().len(), 2);
    }
    #[test] fn pelna_historia_i_limit() {
        let (mut s, mut t) = (Trail::default(), Track::default()); let all: Vec<String> = (0..400).map(|i| format!("https://s/{i}")).collect(); let mut last = 0;
        for i in 0..400 { let a = (i as usize + 1).saturating_sub(50); let h = &all[a..=i]; last = s.sync(&mut t, h, h.len() - 1, ""); } assert_eq!(s.stars.len(), 300); assert_eq!(s.path(last).len(), 300); assert_eq!(t.hist.len(), 50);
        clear_trail(); s.stars.clear(); assert!(s.sync(&mut t, &all[..3], 2, "") > 0); assert!(s.stars.len() >= 1);
    }
}
