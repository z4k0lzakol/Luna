//! „Rok w Lunie”: skromny dziennik liczb (minuty, wyszukiwania, pobrania, zablokowane reklamy, godziny i domeny miesiącami).
//! Leży tylko na tym komputerze (.luna_rok.json), nie jest synchronizowany ani wysyłany; okna prywatnego nie obejmuje.
use crate::{data_file, days_from_civil, from_iso, host_of, iso, load_json, local_parts, settings, today, txt, write_json};
use luna_core::*;
use std::{cell::{Cell, OnceCell}, collections::{BTreeMap, BTreeSet, HashMap}, rc::Rc, time::SystemTime};

const HOSTS: usize = 400;
/// Okres podsumowania: cały rok albo jeden miesiąc.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct Period { pub year: i64, /** 0 – cały rok. */ pub month: i64 }
impl Period {
    pub fn first(self) -> i64 { days_from_civil(self.year, self.month.max(1), 1) }
    /// Pierwszy dzień po okresie.
    pub fn end(self) -> i64 { match self.month { 0 | 12 => days_from_civil(self.year + 1, 1, 1), m => days_from_civil(self.year, m + 1, 1) } }
    fn key(self, m: i64) -> String { format!("{:04}-{m:02}", self.year) }
    fn months(self) -> Vec<String> { if self.month == 0 { (1..=12).map(|m| self.key(m)).collect() } else { vec![self.key(self.month)] } }
}
/// Wszystko, co pokazują slajdy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recap { /** Dni z Luną: (dzień, otwarte strony). */ pub days: Vec<(i64, i64)>, pub pages: i64, pub minutes: i64, pub blocked: i64, pub searches: i64, pub downloads: i64, pub tabs: i64, /** Najdłuższa seria: (pierwszy dzień, ile). */ pub streak: (i64, i64), pub best: Option<(i64, i64)>, pub hours: [i64; 24], pub hosts: Vec<(String, i64)> }

pub struct YearLog { d: Dict, dirty: Cell<bool>, on: Cell<bool>, shield: Cell<i64> }
thread_local! { static INST: OnceCell<Rc<YearLog>> = const { OnceCell::new() }; }
pub fn year_log() -> Rc<YearLog> { INST.with(|i| i.get_or_init(|| Rc::new(YearLog::of(load_json(&data_file(".luna_rok.json"), Dict::new(), true).d()))).clone()) }
fn add(d: &Dict, k: &str, n: i64) { d.set(k, d.get(k).i() + n); }
/// Czy to strona wyników którejś wyszukiwarki.
fn is_search(url: &str) -> bool {
    let cut = |u: &str| { let u = u.split('#').next().unwrap_or("").to_owned(); let (a, q) = u.split_once('?').unwrap_or((&u, "")); (a.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").trim_end_matches('/').to_owned(), q.to_owned()) };
    let (a, q) = cut(url); !q.is_empty() && txt::ENGINES().d().items().iter().any(|(_, e)| { let (b, p) = cut(&e.s()); a == b && q.split('&').any(|x| x.starts_with(p.split('&').next_back().unwrap_or("q="))) })
}
impl YearLog {
    pub fn of(d: Dict) -> YearLog { YearLog { d, dirty: Cell::new(false), on: Cell::new(true), shield: Cell::new(-1) } }
    #[doc(hidden)] pub fn test_set(&self, d: &Dict) { for (k, v) in d.items() { self.d.set(&k, v); } }
    pub fn set_on(&self, on: bool) { self.on.set(on); }
    fn day(&self, k: &str) -> Dict { self.d.sub("days").sub(k) }
    fn bump(&self, k: &str, n: i64) { if self.on.get() && n > 0 { add(&self.day(&iso(today())), k, n); self.dirty.set(true); } }
    fn visit(&self, url: &str, p: [i64; 6]) {
        let m = format!("{:04}-{:02}", p[0], p[1]); let h = self.d.sub("hours"); let l = h.get(&m).l(); let l: List = (0..24).map(|i| V::Int(l.at(i).i() + (i == p[3]) as i64)).collect(); h.set(&m, l);
        if (url.starts_with("http://") || url.starts_with("https://")) && !is_search(url) { let host = host_of(url); if !host.is_empty() { let s = self.d.sub("hosts").sub(&m); add(&s, &host, 1);
            if s.len() > HOSTS + 50 { let mut v = s.items(); v.sort_by_key(|x| std::cmp::Reverse(x.1.i())); for (k, _) in &v[HOSTS..] { s.pop(k); } } } } self.dirty.set(true);
    }
    /// Otwarta strona (wołane razem z wpisem do historii).
    pub fn page(&self, url: &str) { if !self.on.get() { return; } self.visit(url, local_parts(SystemTime::now())); if is_search(url) { self.bump("s", 1); } }
    pub fn download(&self) { self.bump("d", 1); }
    /// Minuta używania Luny; `tabs` – ile kart jest otwartych, `shield` – stan licznika blokady reklam.
    pub fn minute(&self, active: bool, tabs: i64, shield: i64) {
        if !self.on.get() { self.shield.set(shield); return; } if active { self.bump("m", 1); let d = self.day(&iso(today())); if tabs > d.get("t").i() { d.set("t", tabs); } } let old = self.shield.replace(shield); if old >= 0 { self.bump("b", shield - old); } self.save();
    }
    pub fn save(&self) { if self.dirty.replace(false) { write_json(&data_file(".luna_rok.json"), self.d.clone()); } }
    /// Raz: godziny i domeny z dotychczasowej historii oraz reklamy z dziennych zapisów licznika.
    pub fn seed(&self, history: &List, shield: i64) {
        if self.d.get("seed").truthy() { return; } self.d.set("seed", 1);
        for h in history.iter() { let t = h.get("t").i(); if t > 0 { self.visit(&h.get("url").s(), local_parts(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(t as u64))); } }
        let snaps: BTreeMap<String, i64> = settings().get("shield_days").d().items().into_iter().map(|(k, v)| (k.to_string(), v.i())).collect(); let first = settings().get("days").d().keys().into_iter().map(|k| k.to_string()).min();
        let v: Vec<(String, i64)> = snaps.into_iter().collect(); if let (Some((_, n)), Some(f)) = (v.first(), first) { add(&self.day(&f), "b", *n); } for (i, (k, n)) in v.iter().enumerate() { let next = v.get(i + 1).map_or(shield, |x| x.1); if next > *n { add(&self.day(k), "b", next - n); } } self.dirty.set(true); self.save();
    }
    // --- prywatność ---
    /// Po usunięciu strony z historii jej domena znika też z podsumowania.
    pub fn forget(&self, hosts: &BTreeSet<String>) { let all = self.d.sub("hosts"); for m in all.keys() { let s = all.sub(&m); for h in hosts { if s.has(h) { s.pop(h); self.dirty.set(true); } } } self.save(); }
    /// Wyczyszczona historia: domeny i godziny znikają, zostają same liczby dzienne.
    pub fn clear_sites(&self) { self.d.set("hosts", Dict::new()); self.d.set("hours", Dict::new()); self.dirty.set(true); self.save(); }
    pub fn clear(&self) { for k in ["hosts", "hours", "days"] { self.d.set(k, Dict::new()); } self.dirty.set(true); self.save(); }

    // --- podsumowanie ---
    /// Okresy z danymi, od najnowszego: najpierw rok, potem jego miesiące.
    pub fn periods(&self, days: &Dict) -> Vec<Period> {
        let mut s: BTreeSet<(i64, i64)> = BTreeSet::new(); for (k, v) in days.items() { if v.f() > 0.0 && k.len() == 10 && from_iso(&k).is_some() { s.insert((k[..4].parse().unwrap_or(0), k[5..7].parse().unwrap_or(0))); } }
        let mut out = vec![]; let mut last = 0; for (y, m) in s.into_iter().rev() { if y != last { out.push(Period { year: y, month: 0 }); last = y; } out.push(Period { year: y, month: m }); } out
    }
    pub fn recap(&self, days: &Dict, p: Period) -> Recap {
        let (a, z) = (p.first(), p.end()); let mut r = Recap::default(); let mut act: Vec<(i64, i64)> = days.items().into_iter().filter_map(|(k, v)| Some((from_iso(&k)?, v.i()))).filter(|x| x.1 > 0 && x.0 >= a && x.0 < z).collect(); act.sort();
        r.pages = act.iter().map(|x| x.1).sum(); r.best = act.iter().copied().max_by_key(|x| (x.1, x.0)); let mut run = (0, 0); for (i, (d, _)) in act.iter().enumerate() { run = if i > 0 && act[i - 1].0 == d - 1 { (run.0, run.1 + 1) } else { (*d, 1) }; if run.1 > r.streak.1 { r.streak = run; } } r.days = act;
        for (k, v) in self.d.get("days").d().items() { if from_iso(&k).is_some_and(|d| d >= a && d < z) { r.minutes += v.get("m").i(); r.blocked += v.get("b").i(); r.searches += v.get("s").i(); r.downloads += v.get("d").i(); r.tabs = r.tabs.max(v.get("t").i()); } }
        let (hours, hosts) = (self.d.get("hours").d(), self.d.get("hosts").d()); let mut sum: HashMap<String, i64> = HashMap::new();
        for m in p.months() { let h = hours.get(&m).l(); for (i, x) in r.hours.iter_mut().enumerate() { *x += h.at(i as i64).i(); } for (k, v) in hosts.get(&m).d().items() { *sum.entry(k.to_string()).or_default() += v.i(); } }
        r.hosts = sum.into_iter().collect(); r.hosts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))); r.hosts.truncate(12); r
    }
}
/// Okres, który Luna podpowiada sama: od 27 grudnia bieżący rok, w styczniu poprzedni.
pub fn year_ready(t: SystemTime) -> Option<i64> { let p = local_parts(t); match (p[1], p[2]) { (12, 27..) => Some(p[0]), (1, _) => Some(p[0] - 1), _ => None } }

#[cfg(test)]
mod tests {
    use super::*;
    fn d(s: &str) -> Dict { V::parse(s).unwrap().d() }
    #[test] fn wyszukiwania() { for u in ["https://www.google.com/search?sca=1&q=luna", "https://search.brave.com/search?q=a", "https://duckduckgo.com/?q=x&ia=web"] { assert!(is_search(u), "{u}"); } for u in ["https://www.google.com/maps?q=a", "https://duckduckgo.com/", "https://a.pl/search?q=1"] { assert!(!is_search(u), "{u}"); } }
    #[test] fn podsumowanie() {
        let y = YearLog::of(d(r#"{"days":{"2026-11-02":{"m":60,"b":10,"s":2,"t":7},"2026-12-01":{"m":30,"b":5,"d":1},"2027-01-01":{"m":999}},"hours":{"2026-11":[1,0,3],"2026-12":[0,2]},"hosts":{"2026-11":{"a.pl":4,"b.pl":1},"2026-12":{"b.pl":9}}}"#));
        let days = d(r#"{"2026-11-01":5,"2026-11-02":9,"2026-11-03":0,"2026-11-04":9,"2026-12-01":1,"2027-01-01":4,"zepsuty":3}"#); let r = y.recap(&days, Period { year: 2026, month: 0 });
        assert_eq!((r.days.len(), r.pages, r.minutes, r.blocked, r.searches, r.downloads, r.tabs), (4, 24, 90, 15, 2, 1, 7)); assert_eq!(r.streak, (days_from_civil(2026, 11, 1), 2)); assert_eq!(r.best, Some((days_from_civil(2026, 11, 4), 9)));
        assert_eq!(r.hosts, [("b.pl".to_string(), 10), ("a.pl".to_string(), 4)]); assert_eq!(&r.hours[..3], [1, 2, 3]);
        let m = y.recap(&days, Period { year: 2026, month: 12 }); assert_eq!((m.days.len(), m.pages, m.hosts.len()), (1, 1, 1)); assert_eq!(y.periods(&days), [(2027, 0), (2027, 1), (2026, 0), (2026, 12), (2026, 11)].map(|(year, month)| Period { year, month }));
    }
}
