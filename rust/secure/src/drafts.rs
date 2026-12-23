//! Ratunek tekstu: dłuższe teksty wpisane na stronach, zaszyfrowane na tym komputerze, najwyżej przez dobę.
use crate::sealed::{load_sealed, save_sealed};
use luna_core::{List, V, dict};
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc};

pub const DRAFT_TTL: i64 = 24 * 3600;
const MAX: usize = 40;
const MAX_TEXT: usize = 100_000;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Draft { /** Adres bez kotwicy i parametrów sesji. */ pub page: String, pub url: String, /** Pole na stronie. */ pub key: String, pub label: String, pub title: String, pub text: String, pub ts: i64, /** Kiedy wysłano go formularzem (0 – nie): zostaje na liście, ale Luna sama go nie proponuje. */ pub sent: i64 }
pub struct Drafts { list: RefCell<Vec<Draft>>, path: PathBuf, dirty: Cell<bool>, loaded: Cell<bool> }

/// Ta sama strona po odświeżeniu: bez kotwicy oraz znaczników sesji i kampanii w adresie.
pub fn draft_page(url: &str) -> String {
    let u = url.split('#').next().unwrap_or(""); let Some((p, q)) = u.split_once('?') else { return u.to_owned() };
    let skip = |k: &str| { let k = k.to_lowercase(); k.starts_with("utm_") || ["sid", "session", "sessid", "phpsessid", "jsessionid", "token", "csrf", "nonce", "_", "ts", "t_", "fbclid", "gclid"].iter().any(|x| k == *x) || k.contains("csrf") || k.ends_with("sessionid") };
    let q: Vec<&str> = q.split('&').filter(|x| !x.is_empty() && !skip(x.split('=').next().unwrap_or(""))).collect(); if q.is_empty() { p.to_owned() } else { format!("{p}?{}", q.join("&")) }
}
thread_local! { static DRAFTS: Rc<Drafts> = Rc::new(Drafts::open(luna_base::data_file(".luna_teksty.bin"))); }
/// Zachowane teksty tego profilu Luny.
pub fn drafts() -> Rc<Drafts> { DRAFTS.with(Rc::clone) }
impl Drafts {
    /// Plik czytany jest dopiero przy pierwszym użyciu.
    pub fn open(path: PathBuf) -> Drafts { Drafts { list: RefCell::default(), path, dirty: Cell::new(false), loaded: Cell::new(false) } }
    fn load(&self, now: i64) {
        if !self.loaded.replace(true) && let Some(v) = load_sealed(&self.path) {
            *self.list.borrow_mut() = v.l().iter().filter_map(|d| d.dict()).map(|d| Draft { page: d.get("page").s(), url: d.get("url").s(), key: d.get("key").s(), label: d.get("label").s(), title: d.get("title").s(), text: d.get("text").s(), ts: d.get("ts").i(), sent: d.get("sent").i() }).filter(|d| !d.text.is_empty()).collect();
        }
        let n = self.list.borrow().len(); self.list.borrow_mut().retain(|d| d.ts > now - DRAFT_TTL && d.ts <= now + 600); if self.list.borrow().len() != n { self.dirty.set(true); }
    }
    pub fn put(&self, mut d: Draft, now: i64) {
        self.load(now); d.page = draft_page(&d.url); d.ts = now; if d.text.chars().count() > MAX_TEXT { d.text = d.text.chars().take(MAX_TEXT).collect(); }
        let mut l = self.list.borrow_mut(); l.retain(|x| !(x.page == d.page && x.key == d.key)); l.insert(0, d); l.truncate(MAX); self.dirty.set(true);
    }
    /// Najnowsze pierwsze.
    pub fn all(&self, now: i64) -> Vec<Draft> { self.load(now); self.list.borrow().clone() }
    /// Teksty z tej strony, których nie wysłano.
    pub fn for_page(&self, url: &str, now: i64) -> Vec<Draft> { let p = draft_page(url); self.all(now).into_iter().filter(|d| d.page == p && d.sent == 0).collect() }
    pub fn remove(&self, page: &str, key: &str) { let mut l = self.list.borrow_mut(); let n = l.len(); l.retain(|d| !(d.page == page && d.key == key)); if l.len() != n { self.dirty.set(true); } }
    pub fn mark(&self, page: &str, key: &str, sent: i64) { for d in self.list.borrow_mut().iter_mut().filter(|d| d.page == page && d.key == key && d.sent != sent) { d.sent = sent; self.dirty.set(true); } }
    pub fn clear(&self) { self.loaded.set(true); self.list.borrow_mut().clear(); self.dirty.set(true); self.flush(); }
    /// Zapis na dysk; bez szyfrowania (brak pęku kluczy) teksty zostają tylko w pamięci.
    pub fn flush(&self) {
        if !self.dirty.replace(false) { return; } let l = self.list.borrow(); if l.is_empty() { let _ = std::fs::remove_file(&self.path); return; }
        let v: List = l.iter().map(|d| V::from(dict! {"page" => &d.page[..], "url" => &d.url[..], "key" => &d.key[..], "label" => &d.label[..], "title" => &d.title[..], "text" => &d.text[..], "ts" => d.ts, "sent" => d.sent})).collect(); let _ = save_sealed(&self.path, &v.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(url: &str, key: &str, text: &str) -> Draft { Draft { url: url.into(), key: key.into(), text: text.into(), ..Draft::default() } }
    #[test] fn adres() {
        assert_eq!(draft_page("https://a.pl/f?mode=reply&t=12&sid=99#dol"), "https://a.pl/f?mode=reply&t=12"); assert_eq!(draft_page("https://a.pl/x?utm_source=q&PHPSESSID=1"), "https://a.pl/x"); assert_eq!(draft_page("https://a.pl/x#a"), "https://a.pl/x");
    }
    #[test] fn zycie_tekstu() {
        let dir = tempfile::tempdir().unwrap(); let p = dir.path().join("t.bin"); let s = Drafts::open(p.clone());
        s.put(d("https://a.pl/f?t=1", "o", "pierwszy"), 1000); s.put(d("https://a.pl/f?t=1#x", "o", "drugi"), 1010); s.put(d("https://a.pl/f?t=2", "o", "inny"), 1020);
        assert_eq!(s.for_page("https://a.pl/f?t=1", 1030).iter().map(|x| &x.text[..]).collect::<Vec<_>>(), ["drugi"]);
        s.mark("https://a.pl/f?t=1", "o", 1025); assert!(s.for_page("https://a.pl/f?t=1", 1030).is_empty()); assert_eq!(s.all(1030).len(), 2); s.mark("https://a.pl/f?t=1", "o", 0); s.flush();
        if cfg!(windows) { let raw = std::fs::read(&p).unwrap(); assert!(!String::from_utf8_lossy(&raw).contains("drugi")); let n = Drafts::open(p.clone()); assert_eq!(n.for_page("https://a.pl/f?t=1", 1040)[0].text, "drugi"); assert!(Drafts::open(p.clone()).all(1020 + DRAFT_TTL + 1).is_empty()); }
        s.remove("https://a.pl/f?t=1", "o"); s.remove("https://a.pl/f?t=2", "o"); s.flush(); assert!(!p.exists());
    }
    #[test] fn granice() {
        let dir = tempfile::tempdir().unwrap(); let s = Drafts::open(dir.path().join("g.bin")); for i in 0..60 { s.put(d(&format!("https://a.pl/{i}"), "o", "tekst"), 1000 + i); } assert_eq!(s.all(1100).len(), 40); assert_eq!(s.all(1100)[0].url, "https://a.pl/59");
        s.put(d("https://a.pl/x", "o", &"ż".repeat(MAX_TEXT + 5)), 1100); assert_eq!(s.all(1100)[0].text.chars().count(), MAX_TEXT);
    }
}
