//! „Gdzie ja to czytałem?”: tekst przeczytanych stron, po którym można szukać. Leży zaszyfrowany na tym komputerze (folder .luna_przeczytane, plik na dzień);
//! banki, poczta, komunikatory i strony logowania nie trafiają tu nigdy.
use crate::sealed::{seal, unseal};
use luna_base::{data_file, host_of, now};
use std::{cell::{Cell, OnceCell, RefCell}, collections::BTreeSet, fs, path::PathBuf, rc::Rc, sync::mpsc::{Receiver, channel}};

/// Najdłuższy zapamiętany tekst strony (znaki), najwięcej tekstu razem (bajty) i jak długo zostaje (dni).
const PAGE_MAX: usize = 24_000; const TOTAL: usize = 10 << 20; const KEEP: i64 = 365; const DAY: i64 = 86_400;

/// Przeczytana strona; `key` – ten sam tekst bez ogonków i wielkich liter, znak w znak.
#[derive(Clone, Debug, PartialEq)] pub struct Read { pub url: String, pub title: String, pub text: String, pub t: i64, key: String }
/// Znalezione miejsce: skrót z zakresami do podświetlenia (znaki) i całe zdanie, do którego strona ma się przewinąć.
#[derive(Clone, Debug, PartialEq)] pub struct Hit { pub url: String, pub title: String, pub t: i64, pub snip: String, pub marks: Vec<(usize, usize)>, pub sentence: String, pub words: String }

fn plain(c: char) -> char {
    if c.is_ascii() { return if c.is_ascii_whitespace() { ' ' } else { c.to_ascii_lowercase() }; } if c.is_whitespace() { return ' '; }
    let c = c.to_lowercase().next().unwrap_or(c); match c { 'ł' => 'l', 'ø' => 'o', 'đ' => 'd', 'ı' => 'i', '’' | '‘' => '\'', '–' | '—' => '-', _ => { let mut f = None; unicode_normalization::char::decompose_canonical(c, |x| { f.get_or_insert(x); }); f.unwrap_or(c) } }
}
fn key_of(s: &str) -> String { s.chars().map(plain).collect() }
/// Zwija odstępy; koniec wiersza zostaje jako granica zdania.
fn tidy(s: &str, max: usize) -> String {
    let (mut o, mut gap, mut n) = (String::with_capacity(s.len().min(max * 2)), None, 0);
    for c in s.chars() { if c.is_whitespace() || c == '\u{200b}' { gap = Some(if c == '\n' || gap == Some('\n') { '\n' } else { ' ' }); continue; } if let Some(g) = gap.take() { if n > 0 { o.push(g); n += 1; } } if n >= max { break; } o.push(c); n += 1; } o
}
/// Strony, których treści Luna nie zapamiętuje: pieniądze, poczta, rozmowy, zdrowie, urzędy, dokumenty i logowanie.
pub fn readable(url: &str) -> bool {
    if !(url.starts_with("http://") || url.starts_with("https://")) { return false; } let h = host_of(url).to_lowercase(); if h.is_empty() || h == "localhost" || !h.contains('.') || h.chars().all(|c| c.is_ascii_digit() || c == '.') { return false; }
    let is = |d: &str| h == d || h.ends_with(&format!(".{d}"));
    if ["ipko.pl", "pkobp.pl", "ing.pl", "pekao24.pl", "pekao.com.pl", "santander.pl", "revolut.com", "wise.com", "blik.com", "paypal.com", "payu.pl", "przelewy24.pl", "tpay.com", "stripe.com", "xtb.com", "binance.com", "coinbase.com", "gmail.com", "outlook.com", "live.com", "office.com", "icloud.com", "proton.me", "messenger.com", "facebook.com", "instagram.com", "whatsapp.com", "telegram.org", "discord.com", "slack.com", "linkedin.com", "chatgpt.com", "claude.ai", "gov.pl", "zus.pl", "mojeid.pl", "medicover.pl", "luxmed.pl", "znanylekarz.pl"].iter().any(|d| is(d)) { return false; }
    if h.contains("bank") || h.split('.').any(|p| matches!(p, "mail" | "poczta" | "webmail" | "login" | "logowanie" | "konto" | "account" | "accounts" | "auth" | "sso" | "secure" | "moj" | "my" | "docs" | "drive" | "calendar" | "meet" | "teams" | "chat" | "gemini" | "pay" | "checkout" | "intranet")) { return false; }
    let path = url.split_once("://").map_or("", |x| x.1).split_once('/').map_or("", |x| x.1).to_lowercase(); let path = path.split(['?', '#']).next().unwrap_or("");
    !path.split('/').any(|p| matches!(p, "login" | "logowanie" | "signin" | "sign-in" | "konto" | "account" | "accounts" | "checkout" | "koszyk" | "cart" | "zamowienie" | "platnosc" | "payment" | "inbox" | "messages" | "wiadomosci-prywatne" | "admin" | "wp-admin"))
}
fn same_page(url: &str) -> &str { url.split('#').next().unwrap_or(url) }

pub struct Reads { list: RefCell<Vec<Read>>, dirty: RefCell<BTreeSet<i64>>, load: RefCell<Option<Receiver<Vec<Read>>>>, gone: Cell<bool>, dir: PathBuf }
thread_local! { static INST: OnceCell<Rc<Reads>> = const { OnceCell::new() }; }
pub fn reads() -> Rc<Reads> { INST.with(|i| i.get_or_init(|| Rc::new(Reads::open(data_file(".luna_przeczytane")))).clone()) }

fn pack(l: &[&Read]) -> Vec<u8> { let mut o = b"LUNA1".to_vec(); for r in l { o.extend(r.t.to_le_bytes()); for s in [&r.url, &r.title, &r.text] { o.extend((s.len() as u32).to_le_bytes()); o.extend(s.as_bytes()); } } o }
fn unpack(b: &[u8]) -> Vec<Read> {
    let mut l = vec![]; let Some(mut b) = b.strip_prefix(b"LUNA1") else { return l };
    fn cut<'a>(b: &mut &'a [u8], n: usize) -> Option<&'a [u8]> { let (x, r) = b.split_at_checked(n)?; *b = r; Some(x) }
    while let Some(t) = cut(&mut b, 8) { let mut s = || { let n = u32::from_le_bytes(cut(&mut b, 4)?.try_into().ok()?) as usize; String::from_utf8(cut(&mut b, n)?.to_vec()).ok() }; let (Some(url), Some(title), Some(text)) = (s(), s(), s()) else { break }; let key = key_of(&text); l.push(Read { url, title, text, key, t: i64::from_le_bytes(t.try_into().unwrap_or_default()) }); } l
}
/// Miejsca, w których `w` zaczyna słowo.
fn starts<'a>(k: &'a str, w: &'a str) -> impl Iterator<Item = usize> + 'a { k.match_indices(w).map(|x| x.0).filter(|p| *p == 0 || !k[..*p].ends_with(|c: char| c.is_alphanumeric())) }
fn word_end(k: &str, p: usize) -> usize { k[p..].find(|c: char| !c.is_alphanumeric()).map_or(k.len(), |n| p + n) }
fn boundary(k: &str, mut p: usize) -> usize { while p > 0 && !k.is_char_boundary(p) { p -= 1; } p }

impl Reads {
    /// Wczytuje zapisane strony w osobnym wątku – okno nie czeka na odszyfrowanie.
    pub fn open(dir: PathBuf) -> Reads {
        let (tx, rx) = channel(); let d = dir.clone();
        std::thread::spawn(move || {
            let old = now() as i64 / DAY - KEEP; let mut l = vec![];
            for f in fs::read_dir(&d).into_iter().flatten().flatten() { let p = f.path(); let Some(day) = p.file_stem().and_then(|s| s.to_str()).and_then(|s| s.parse::<i64>().ok()) else { continue }; if day < old { let _ = fs::remove_file(&p); continue; } if let Some(b) = fs::read(&p).ok().and_then(|b| unseal(&b).ok()) { l.extend(unpack(&b)); } }
            l.sort_by_key(|r| -r.t); let _ = tx.send(l);
        });
        Reads { list: RefCell::default(), dirty: RefCell::default(), load: RefCell::new(Some(rx)), gone: Cell::new(false), dir }
    }
    /// Dołącza to, co wczytał wątek; `wait` – poczekaj na niego.
    fn pull(&self, wait: bool) -> bool {
        let got = { let l = self.load.borrow(); let Some(rx) = l.as_ref() else { return true }; if wait { rx.recv().ok() } else { match rx.try_recv() { Ok(x) => Some(x), Err(std::sync::mpsc::TryRecvError::Empty) => return false, Err(_) => None } } };
        *self.load.borrow_mut() = None; if self.gone.get() { return true; } let mut l = self.list.borrow_mut(); let new: BTreeSet<String> = l.iter().map(|r| r.url.clone()).collect(); for r in got.unwrap_or_default() { if new.contains(&r.url) { self.dirty.borrow_mut().insert(r.t / DAY); } else { l.push(r); } } true
    }
    pub fn len(&self) -> usize { self.pull(true); self.list.borrow().len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn bytes(&self) -> usize { self.pull(true); self.list.borrow().iter().map(|r| r.text.len() + r.title.len() + r.url.len()).sum() }
    /// Zapamiętuje stronę (ponowne otwarcie podmienia wcześniejszy tekst).
    pub fn add(&self, url: &str, title: &str, text: &str, t: i64) {
        self.pull(false); let url = same_page(url).to_owned(); let text = tidy(text, PAGE_MAX); if text.chars().count() < 160 { return; } let key = key_of(&text); let mut l = self.list.borrow_mut(); let mut d = self.dirty.borrow_mut();
        l.retain(|r| { let same = r.url == url; if same { d.insert(r.t / DAY); } !same }); l.insert(0, Read { url, title: tidy(title, 200).replace('\n', " "), text, key, t }); d.insert(t / DAY);
        let mut sum: usize = l.iter().map(|r| r.text.len()).sum(); while sum > TOTAL && l.len() > 1 { if let Some(r) = l.pop() { sum -= r.text.len(); d.insert(r.t / DAY); } }
    }
    /// Zapisuje zmienione dni.
    pub fn save(&self) {
        if self.dirty.borrow().is_empty() { return; } self.pull(true); let days = std::mem::take(&mut *self.dirty.borrow_mut()); let l = self.list.borrow(); let _ = fs::create_dir_all(&self.dir);
        for day in days { let p = self.dir.join(format!("{day}.dat")); let mine: Vec<&Read> = l.iter().filter(|r| r.t / DAY == day).collect(); if mine.is_empty() { let _ = fs::remove_file(&p); continue; } match seal(&pack(&mine)) { Ok(b) => { let tmp = p.with_extension("tmp"); if fs::write(&tmp, b).is_ok() { let _ = fs::rename(&tmp, &p); } } Err(_) => { self.dirty.borrow_mut().insert(day); } } }
    }
    /// Strona zniknęła z historii – znika też jej tekst.
    pub fn forget(&self, gone: impl Fn(&str) -> bool) { self.pull(true); let mut d = self.dirty.borrow_mut(); let n = self.list.borrow().len(); self.list.borrow_mut().retain(|r| { let g = gone(&r.url); if g { d.insert(r.t / DAY); } !g }); drop(d); if self.list.borrow().len() != n { self.save(); } }
    pub fn clear(&self) {
        self.gone.set(true); self.pull(true); self.gone.set(false); self.list.borrow_mut().clear(); self.dirty.borrow_mut().clear(); for f in fs::read_dir(&self.dir).into_iter().flatten().flatten() { if f.path().extension().is_some_and(|e| e == "dat" || e == "tmp") { let _ = fs::remove_file(f.path()); } }
    }
    /// Strony, w których treści są wpisane słowa: najpierw dokładnie ten ciąg, potem słowa stojące blisko siebie. `skip` – strony już pokazane wyżej.
    pub fn search(&self, q: &str, n: usize, skip: impl Fn(&str) -> bool) -> Vec<Hit> {
        self.pull(false); let q = key_of(&tidy(q, 80).replace('\n', " ")); let words: Vec<&str> = q.split(' ').filter(|w| !w.is_empty()).collect(); let long = words.iter().map(|w| w.chars().count()).max().unwrap_or(0);
        if long < 3 || (words.len() == 1 && long < 5) || q.chars().count() < 5 { return vec![]; } let t = now() as i64; let list = self.list.borrow(); let mut out: Vec<(f64, &Read, Vec<(usize, usize)>)> = vec![];
        for r in list.iter() {
            let k = &r.key[..]; let age = ((t - r.t) as f64 / DAY as f64).clamp(0.0, 365.0) * 0.12;
            let found = starts(k, &q).next().map(|p| (100.0, vec![(p, word_end(k, p + q.len()))])).or_else(|| if words.len() > 1 { near(k, &words) } else { None }); let Some((s, m)) = found else { continue }; if skip(&r.url) { continue; } out.push((s - age, r, m));
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0)); out.truncate(n); out.into_iter().map(|(_, r, m)| hit(r, &m)).collect()
    }
}
/// Wszystkie słowa w promieniu kilku linijek od najdłuższego z nich.
fn near(k: &str, words: &[&str]) -> Option<(f64, Vec<(usize, usize)>)> {
    if words.iter().any(|w| !k.contains(w)) { return None; } let lead = words.iter().max_by_key(|w| w.len())?; let mut best: Option<(f64, Vec<(usize, usize)>)> = None;
    for p in starts(k, lead).take(60) {
        let (a, b) = (boundary(k, p.saturating_sub(160)), boundary(k, (p + 160).min(k.len()))); let part = &k[a..b];
        let mut m: Vec<(usize, usize)> = vec![]; for w in words { let Some(x) = starts(part, w).map(|x| x + a).filter(|x| *x > 0 || a == 0).min_by_key(|x| x.abs_diff(p)) else { break }; m.push((x, word_end(k, x + w.len()))); } if m.len() < words.len() { continue; }
        m.sort_unstable(); m.dedup(); let span = m.last().map_or(0, |x| x.1) - m[0].0; let s = 78.0 - span as f64 * 0.2; if best.as_ref().is_none_or(|b| s > b.0) { best = Some((s, m)); }
    } best
}
fn hit(r: &Read, m: &[(usize, usize)]) -> Hit {
    let at = |b: usize| r.key[..b].chars().count(); let c: Vec<char> = r.text.chars().collect(); let m: Vec<(usize, usize)> = m.iter().map(|x| (at(x.0), at(x.1).min(c.len()))).collect(); let (a, b) = (m[0].0, m[m.len() - 1].1);
    let edge = |x: char| x == '\n'; let mut s = a.saturating_sub(26); if s > 0 { while s < a && c[s] != ' ' && !edge(c[s]) { s += 1; } while s < a && (c[s] == ' ' || edge(c[s])) { s += 1; } } if let Some(p) = c[s..a].iter().rposition(|x| edge(*x)) { s += p + 1; } let e = (s + 130).max(b).min(c.len());
    let cut = s > 0; let lead = cut as usize; let snip: String = cut.then_some('…').into_iter().chain(c[s..e].iter().map(|x| if edge(*x) { ' ' } else { *x })).chain((e < c.len()).then_some('…')).collect(); let marks = m.iter().map(|x| (x.0 - s + lead, x.1 - s + lead)).collect();
    let stop = |i: usize| edge(c[i]) || (matches!(c[i], '.' | '!' | '?') && c.get(i + 1).is_none_or(|x| x.is_whitespace())); let mut f = a; while f > 0 && a - f < 220 && !stop(f - 1) { f -= 1; } let mut g = b.max(1) - 1; while g < c.len() && g - a < 320 && !stop(g) { g += 1; }
    let sentence: String = c[f..g.min(c.len())].iter().collect(); Hit { url: r.url.clone(), title: r.title.clone(), t: r.t, snip, marks, sentence: sentence.trim().to_owned(), words: c[a..b].iter().collect::<String>().replace('\n', " ") }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ZUPA: &str = "Zupa z dyni, która wychodzi zawsze\nDynię kroję w kostkę i piekę pół godziny, aż brzegi się zrumienią. Dzięki temu zupa jest słodsza.\n\n  Podsmaż czosnek i imbir na maśle. Wersja bez cebuli jest łagodniejsza i smakuje też dzieciom.\nNa koniec łyżka soku z cytryny i pestki prażone na suchej patelni.";
    fn r(n: &str) -> Reads { let d = std::env::temp_dir().join(format!("luna-recall-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); let r = Reads::open(d); r.pull(true); r }
    #[test] fn szukanie() {
        let r = r("a"); let t = now() as i64; r.add("https://kuchnia.pl/zupa#x", "Zupa z dyni", ZUPA, t - 5 * DAY); r.add("https://inna.pl/", "Inna", &ZUPA.replace("bez cebuli", "z cebulą"), t);
        let h = r.search("BEZ ceb", 3, |_| false); assert_eq!(h.len(), 1); assert_eq!((&h[0].url[..], &h[0].words[..], &h[0].sentence[..]), ("https://kuchnia.pl/zupa", "bez cebuli", "Wersja bez cebuli jest łagodniejsza i smakuje też dzieciom"));
        let m = h[0].marks[0]; assert_eq!(h[0].snip.chars().skip(m.0).take(m.1 - m.0).collect::<String>(), "bez cebuli"); assert!(h[0].snip.starts_with('…'), "{}", h[0].snip);
        assert_eq!(r.search("czosnek maslo", 3, |_| false).len(), 0); assert_eq!(r.search("imbir masle", 3, |_| false).len(), 2); assert_eq!(r.search("maśle imbir czosnek", 3, |_| false)[0].url, "https://inna.pl/"); assert_eq!(r.search("lagodniejsza", 1, |u| u.contains("inna")).len(), 1); assert!(r.search("aż", 3, |_| false).is_empty() && r.search("ebuli", 3, |_| false).is_empty());
    }
    #[test] fn zapis_i_usuwanie() {
        let a = r("b"); let t = now() as i64; a.add("https://a.pl/1", "A", ZUPA, t); a.add("https://a.pl/2", "B", ZUPA, t - 3 * DAY); a.save(); let d = a.dir.clone();
        if seal(b"x").is_err() { assert_eq!((fs::read_dir(&d).unwrap().count(), a.len()), (0, 2), "bez pęku kluczy tekst zostaje tylko w pamięci"); let _ = fs::remove_dir_all(d); return; }   // np. Linux bez pęku kluczy
        let raw = fs::read(d.join(format!("{}.dat", t / DAY))).unwrap(); assert!(!raw.windows(6).any(|w| w == b"cebuli"));
        let b = Reads::open(d.clone()); assert_eq!(b.len(), 2); b.forget(|u| u.ends_with("/2")); assert_eq!(Reads::open(d.clone()).len(), 1); b.clear(); assert_eq!(Reads::open(d.clone()).len(), 0); let _ = fs::remove_dir_all(d);
    }
    #[test] fn pomijane() { for u in ["https://www.mbank.pl/", "https://mail.google.com/x", "https://poczta.onet.pl/", "https://a.pl/logowanie", "https://sklep.pl/koszyk?x=1", "http://192.168.1.1/", "https://chatgpt.com/c/1", "file:///c:/a", "https://moj.gov.pl/"] { assert!(!readable(u), "{u}"); } for u in ["https://pl.wikipedia.org/wiki/Bank_centralny", "https://kuchnia.pl/zupa", "https://github.com/a/b", "https://www.onet.pl/x"] { assert!(readable(u), "{u}"); } }
}
