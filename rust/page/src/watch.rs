//! „Obserwuj fragment”: Luna co kilka godzin wczytuje stronę w tle, czyta wskazany element i daje znać, gdy się zmieni.
//! Lista i historia leżą na tym komputerze (.luna_obserwowane.json). Sprawdza jedną stronę naraz i tylko, gdy Luna działa.
use crate::{ext::*, profile::get_profile};
use luna_base::{data_file, host_of, json_loads, load_json, now, split_ws, write_json};
use luna_core::{qt::*, *};
use std::{cell::{Cell, OnceCell, RefCell}, rc::Rc};

unsafe extern "C" { fn p_quiet_view(_: P) -> P; }
const LAST: usize = 5000; const SHORT: usize = 300; const KEEP: usize = 200; const LOST_AFTER: i64 = 3;
/// Co ile minut sprawdzać – do wyboru.
pub const EVERY: [(i64, &str); 6] = [(30, "co 30 minut"), (60, "co godzinę"), (180, "co 3 godziny"), (360, "co 6 godzin"), (720, "co 12 godzin"), (1440, "raz dziennie")];
pub fn every_name(m: i64) -> &'static str { EVERY.iter().find(|x| x.0 == m).map_or("co 6 godzin", |x| x.1) }

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum When { #[default] Any, Down, Up }
impl When { pub fn name(self) -> &'static str { match self { When::Any => "przy każdej zmianie", When::Down => "tylko gdy liczba spadnie", When::Up => "tylko gdy liczba wzrośnie" } } }

/// Wskazane miejsce na stronie: selektor, numer wśród pasujących i dokładna ścieżka na zapas.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place { pub sel: String, pub idx: i64, pub alt: String, pub text: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watch {
    pub id: i64, pub url: String, pub name: String, pub container: String, pub place: Place, /** Kolejne wartości: (czas, tekst); ostatnia jest bieżąca. */ pub hist: Vec<(i64, String)>, pub every: i64, pub when: When,
    /** Ostatnia próba i ostatnie udane odczytanie. */ pub tried: i64, pub ok: i64, pub fails: i64, /** Elementu nie ma na stronie – trzeba wskazać go jeszcze raz. */ pub lost: bool, pub news: bool, /** Pierwszy odczyt w tle jeszcze przed nami. */ pub fresh: bool, pub paused: bool,
}
impl Watch {
    pub fn value(&self) -> &str { self.hist.last().map_or("", |x| &x.1) }
    pub fn due(&self, now: i64) -> bool { !self.paused && !self.lost && (self.fresh || now - self.tried >= if self.fails > 0 { self.every.min(60) } else { self.every } * 60) }
    fn to_v(&self) -> V {
        let h: List = self.hist.iter().map(|(t, s)| V::from(list![*t, &s[..]])).collect();
        dict! {"id" => self.id, "url" => &self.url[..], "name" => &self.name[..], "container" => &self.container[..], "sel" => &self.place.sel[..], "idx" => self.place.idx, "alt" => &self.place.alt[..], "text" => &self.place.text[..], "hist" => h, "every" => self.every, "when" => self.when as i64,
            "tried" => self.tried, "ok" => self.ok, "fails" => self.fails, "lost" => self.lost, "news" => self.news, "fresh" => self.fresh, "paused" => self.paused}.into()
    }
    fn from_v(v: &V) -> Option<Watch> {
        let g = |k: &str| v.get(k); let url = g("url").s(); if !(url.starts_with("http://") || url.starts_with("https://")) || !g("sel").truthy() { return None; }
        Some(Watch { id: g("id").i(), url, name: g("name").s(), container: g("container").s(), place: Place { sel: g("sel").s(), idx: g("idx").i(), alt: g("alt").s(), text: g("text").s() }, hist: g("hist").l().iter().map(|x| (x.at(0).i(), x.at(1).s())).collect(), every: g("every").i().clamp(15, 10080),
            when: match g("when").i() { 1 => When::Down, 2 => When::Up, _ => When::Any }, tried: g("tried").i(), ok: g("ok").i(), fails: g("fails").i(), lost: g("lost").truthy(), news: g("news").truthy(), fresh: g("fresh").truthy(), paused: g("paused").truthy() })
    }
}
/// Pierwsza liczba w krótkim tekście: „1 249,99 zł” → 1249.99. Daty, godziny i długie teksty – None.
pub fn number(s: &str) -> Option<f64> {
    if s.chars().count() > 80 { return None; } let c: Vec<char> = s.chars().collect(); let i = c.iter().position(|x| x.is_ascii_digit())?; let sp = |x: char| matches!(x, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}' | '\''); let mut t = String::new(); let mut k = i;
    while k < c.len() {
        if c[k].is_ascii_digit() { t.push(c[k]); } else if (c[k] == ',' || c[k] == '.') && c.get(k + 1).is_some_and(|x| x.is_ascii_digit()) { t.push(c[k]); }
        else if sp(c[k]) && t.chars().rev().take_while(|x| x.is_ascii_digit()).count() <= 3 && !t.contains([',']) && c.len() >= k + 4 && c[k + 1..k + 4].iter().all(|x| x.is_ascii_digit()) && !c.get(k + 4).is_some_and(|x| x.is_ascii_digit()) {} else { break; } k += 1;
    }
    if matches!(c.get(k), Some(':' | '-' | '/')) && c.get(k + 1).is_some_and(|x| x.is_ascii_digit()) { return None; }
    let seps: Vec<(usize, char)> = t.char_indices().filter(|x| !x.1.is_ascii_digit()).collect();
    let dec = match &seps[..] { [] => None, [(p, _)] => (t.len() - p - 1 != 3 || t.starts_with('0')).then_some(*p), [.., (p, l)] => { let same = seps.iter().filter(|x| x.1 == *l).count(); let groups: Vec<usize> = t.split([',', '.']).skip(1).map(str::len).collect(); if same == seps.len() { if groups.iter().any(|g| *g != 3) { return None; } None } else if same > 1 { return None; } else { Some(*p) } } };
    let v: String = t.char_indices().filter_map(|(p, x)| if x.is_ascii_digit() { Some(x) } else if Some(p) == dec { Some('.') } else { None }).collect(); let v: f64 = v.parse().ok()?; let neg = i > 0 && matches!(c[i - 1], '-' | '−' | '–') && (i == 1 || sp(c[i - 2])); Some(if neg { -v } else { v })
}
fn clean(s: &str) -> String { split_ws(&s.replace(['\u{a0}', '\u{202f}', '\u{200b}'], " ")).join(" ").chars().take(LAST).collect() }
pub fn short(s: &str, n: usize) -> String { if s.chars().count() > n { s.chars().take(n - 1).collect::<String>().trim_end().to_owned() + "…" } else { s.to_owned() } }

const TEXT_JS: &str = r#"function T(e){var t='';if(/^(INPUT|TEXTAREA|SELECT)$/.test(e.tagName)){if(e.type==='password')return '';t=e.tagName==='SELECT'&&e.selectedOptions[0]?e.selectedOptions[0].text:e.value}else t=e.innerText||e.textContent;if(!t||!t.trim())t=e.getAttribute('aria-label')||e.getAttribute('content')||e.getAttribute('alt')||e.getAttribute('title')||'';return (t||'').replace(/\s+/g,' ').trim().slice(0,5000)}"#;
/// Opis elementu wskazanego przez `pick_element`; ramka wskazania dostaje kolor Księżyca zamiast czerwieni.
const PLACE_JS: &str = r#"var L=window.__lpick,e=L&&L.el;if(!e)return '';if(L.ov){L.ov.style.background='rgba(239,233,216,.18)';L.ov.style.outline='2px solid #efe9d8'}
var p=[],n=e;while(n&&n.nodeType===1&&n!==document.documentElement){if(n!==e&&n.id&&/^[a-zA-Z][\w-]{1,40}$/.test(n.id)&&!/\d{3,}/.test(n.id)&&document.querySelectorAll('#'+CSS.escape(n.id)).length===1){p.unshift('#'+CSS.escape(n.id));break}var k=1,q=n;while((q=q.previousElementSibling))if(q.tagName===n.tagName)k++;p.unshift(n.tagName.toLowerCase()+(n===document.body?'':':nth-of-type('+k+')'));n=n.parentElement}
var i=0;try{i=[].indexOf.call(document.querySelectorAll(%s),e)}catch(z){}return JSON.stringify({text:T(e),idx:Math.max(i,0),alt:p.join(' > ')})"#;
const READ_JS: &str = r#"var s=%s,a=%s,i=%d,e=null;try{var m=document.querySelectorAll(s);if(m.length===1)e=m[0]}catch(z){}if(!e&&a)try{e=document.querySelector(a)}catch(z){}if(!e&&m&&m.length)e=m[i]||null;return JSON.stringify(e?{t:T(e)}:{})"#;
fn wrap(js: &str) -> String { format!("(function(){{{TEXT_JS}{js}}})()") }
/// Wskazane przez `pick_element` miejsce razem z treścią.
pub fn picked_place(v: &QWebEngineView, sel: &str, cb: impl Fn(Option<Place>) + 'static) {
    let s = sel.to_owned(); safe_js_cb(v, &wrap(&js_fmt(PLACE_JS, &[&js_str(sel)])), move |r| { let d = r.str().and_then(json_loads).unwrap_or_default(); let text = clean(&d.get("text").s()); cb((!text.is_empty()).then(|| Place { sel: s.clone(), idx: d.get("idx").i(), alt: d.get("alt").s(), text })); });
}

/// Jedno sprawdzenie w toku.
struct Job { id: i64, view: QWebEngineView, t: QTimer, tries: Cell<i64>, loaded: Cell<Option<bool>>, seen: RefCell<Option<String>> }
pub struct Watcher { list: RefCell<Vec<Watch>>, /** Lista się zmieniła. */ pub changed: Signal, /** Nowa wartość: (numer, poprzednia). */ pub found: Signal<(i64, String)>, /** Elementu nie widać (numer). */ pub missing: Signal<i64>, next: Cell<i64>, job: RefCell<Option<Rc<Job>>>, queue: RefCell<Vec<i64>>, stopped: Cell<bool>, /** Wpis czekający na ponowne wskazanie miejsca (0 – żaden). */ pub repick: Cell<i64> }
thread_local! { static INST: OnceCell<Rc<Watcher>> = const { OnceCell::new() }; }
pub fn watcher() -> Rc<Watcher> { INST.with(|i| i.get_or_init(|| { let l: Vec<Watch> = load_json(&data_file(".luna_obserwowane.json"), List::new(), true).l().iter().filter_map(|x| Watch::from_v(&x)).collect(); let next = l.iter().map(|x| x.id).max().unwrap_or(0) + 1; Rc::new(Watcher { list: RefCell::new(l), changed: Signal::new(), found: Signal::new(), missing: Signal::new(), next: Cell::new(next), job: RefCell::default(), queue: RefCell::default(), stopped: Cell::new(false), repick: Cell::new(0) }) }).clone()) }
impl Watcher {
    pub fn all(&self) -> Vec<Watch> { self.list.borrow().clone() }
    pub fn get(&self, id: i64) -> Option<Watch> { self.list.borrow().iter().find(|x| x.id == id).cloned() }
    pub fn news(&self) -> i64 { self.list.borrow().iter().filter(|x| x.news || x.lost).count() as i64 }
    pub fn busy(&self) -> Option<i64> { self.job.borrow().as_ref().map(|j| j.id) }
    fn save(&self) { let l: List = self.list.borrow().iter().map(Watch::to_v).collect(); write_json(&data_file(".luna_obserwowane.json"), l); self.changed.emit(()); }
    /// Zmienia wpis i zapisuje listę.
    pub fn edit(&self, id: i64, f: impl FnOnce(&mut Watch)) { let hit = { let mut l = self.list.borrow_mut(); l.iter_mut().find(|x| x.id == id).map(f).is_some() }; if hit { self.save(); } }
    pub fn add(&self, url: &str, name: &str, container: &str, place: Place) -> i64 {
        let t = now() as i64; let id = self.next.replace(self.next.get() + 1); let host = host_of(url); let name = clean(name);
        let w = Watch { id, url: url.into(), name: if name.is_empty() { host } else { short(&name, 80) }, container: container.into(), hist: vec![(t, short(&place.text, SHORT))], place, every: 360, tried: t, ok: t, fresh: true, ..Watch::default() }; self.list.borrow_mut().insert(0, w); self.save(); id
    }
    /// Nowe miejsce dla istniejącego wpisu (element zniknął albo strona się przebudowała); historia zostaje.
    pub fn move_to(&self, id: i64, url: &str, place: Place) { let t = now() as i64; self.edit(id, |w| { let s = short(&place.text, SHORT); if w.value() != s { w.hist.push((t, s)); } w.url = url.into(); w.place = place; w.lost = false; w.fails = 0; w.news = false; w.fresh = true; w.ok = t; w.tried = t; }); }
    pub fn remove(self: &Rc<Self>, id: i64) { self.queue.borrow_mut().retain(|x| *x != id); if self.busy() == Some(id) { self.finish(); } self.list.borrow_mut().retain(|x| x.id != id); self.save(); }
    /// Zdejmuje oznaczenie nowości (lista obejrzana).
    pub fn seen(&self, id: i64) { if self.get(id).is_some_and(|w| w.news) { self.edit(id, |w| w.news = false); } }

    // --- sprawdzanie ---
    /// Dokłada do kolejki wpisy, na które przyszła pora.
    pub fn check_due(self: &Rc<Self>) { let t = now() as i64; let l: Vec<i64> = self.list.borrow().iter().filter(|w| w.due(t)).map(|w| w.id).collect(); for id in l { self.check(id); } }
    pub fn check(self: &Rc<Self>, id: i64) { if self.stopped.get() || self.busy() == Some(id) || self.queue.borrow().contains(&id) { return; } self.queue.borrow_mut().push(id); self.pump(); }
    fn pump(self: &Rc<Self>) {
        if self.stopped.get() || self.job.borrow().is_some() { return; } let id = { let mut q = self.queue.borrow_mut(); if q.is_empty() { return; } q.remove(0) }; let Some(w) = self.get(id) else { return self.pump() };
        let view = QWebEngineView(unsafe { p_quiet_view(get_profile(&w.container).0) }); let t = QTimer::new_Object(view); let job = Rc::new(Job { id, view, t, tries: Cell::new(0), loaded: Cell::new(None), seen: RefCell::new(None) }); *self.job.borrow_mut() = Some(job.clone());
        { let j = Rc::downgrade(&job); view.on_loadFinished(move |ok| if let Some(j) = j.upgrade() { j.loaded.set(Some(ok || j.loaded.get() == Some(true))); }); } let (me, j) = (Rc::downgrade(self), Rc::downgrade(&job)); t.on_timeout(move || if let (Some(me), Some(j)) = (me.upgrade(), j.upgrade()) { me.tick(&j); });
        view.load(&QUrl::new_s(&w.url)); t.start_i(700); self.changed.emit(());
    }
    /// Co chwilę czyta element; wynik liczy się, gdy dwa odczyty z rzędu są takie same (strony doczytują treść po wczytaniu).
    fn tick(self: &Rc<Self>, j: &Rc<Job>) {
        let n = j.tries.get() + 1; j.tries.set(n); let Some(w) = self.get(j.id) else { return self.finish() };
        if n > 45 || (n > 8 && j.loaded.get() == Some(false)) { return self.done(j, j.seen.borrow().clone().ok_or(j.loaded.get() == Some(true))); } if j.loaded.get().is_none() && n < 12 { return; } if n > 28 && j.loaded.get() == Some(true) && j.seen.borrow().is_none() { return self.done(j, Err(true)); }
        let (me, k) = (Rc::downgrade(self), Rc::downgrade(j)); let js = wrap(&js_fmt(READ_JS, &[&js_str(&w.place.sel), &js_str(&w.place.alt), &w.place.idx.to_string()]));
        safe_js_cb(&j.view, &js, move |r| { let (Some(me), Some(j)) = (me.upgrade(), k.upgrade()) else { return }; if me.busy() != Some(j.id) { return; } let t = clean(&r.str().and_then(json_loads).unwrap_or_default().get("t").s()); if t.is_empty() { return; } let same = j.seen.replace(Some(t.clone())).is_some_and(|o| o == t); if same { me.done(&j, Ok(t)); } });
    }
    /// Ok(tekst) – odczytano; Err(true) – strona jest, elementu nie ma; Err(false) – strona się nie wczytała.
    fn done(self: &Rc<Self>, j: &Rc<Job>, r: Result<String, bool>) { let id = j.id; self.finish(); self.apply(id, r, now() as i64); }
    fn apply(&self, id: i64, r: Result<String, bool>, t: i64) {
        let (mut found, mut missing) = (None, false);
        self.edit(id, |w| { w.tried = t; match r {
            Ok(full) => { let s = short(&full, SHORT); let old = w.value().to_owned(); let same = full == w.place.text; w.ok = t; w.fails = 0; w.lost = false;
                if !same { w.place.text = full; if s != old { w.hist.push((t, s.clone())); let n = w.hist.len(); if n > KEEP { w.hist.drain(..n - KEEP); } } let tell = !w.fresh && match w.when { When::Any => true, k => match (number(&old), number(&s)) { (Some(a), Some(b)) => if k == When::Down { b < a } else { b > a }, _ => false } }; if tell { w.news = true; found = Some(old); } } w.fresh = false; }
            Err(gone) => { w.fails += 1; if gone && !w.lost && (w.fails >= LOST_AFTER || w.fresh) { w.lost = true; missing = true; } if gone { w.fresh = false; } }
        } });
        if let Some(o) = found { self.found.emit((id, o)); } if missing { self.missing.emit(id); }
    }
    fn finish(self: &Rc<Self>) { let j = self.job.take(); if let Some(j) = j { j.t.stop(); j.view.hide(); j.view.deleteLater(); let me = Rc::downgrade(self); single_shot(1500, move || if let Some(m) = me.upgrade() { m.pump(); }); self.changed.emit(()); } }
    /// Koniec programu: strona w tle znika przed profilami.
    pub fn stop(&self) { self.stopped.set(true); self.queue.borrow_mut().clear(); let j = self.job.take(); if let Some(j) = j { j.t.stop(); delete_object(&j.view); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn liczby() {
        for (s, n) in [("249,00 zł", 249.0), ("1 249,99 zł", 1249.99), ("1\u{a0}249 zł", 1249.0), ("$1,299.50", 1299.5), ("1.299 zł", 1299.0), ("12.5%", 12.5), ("0,125", 0.125), ("Ocena 4,5 (231 opinii)", 4.5), ("-3,2°C", -3.2), ("Zostało 7 sztuk", 7.0), ("1.234.567,89", 1234567.89), ("5 1234567", 5.0)] { assert_eq!(number(s), Some(n), "{s}"); }
        for s in ["12:30", "23.12.2026", "2026-12-23", "Dostępny", "", "12/24"] { assert_eq!(number(s), None, "{s}"); }
    }
    fn w() -> Watcher { let p = Place { sel: ".c".into(), idx: 0, alt: String::new(), text: "249,00 zł".into() }; Watcher { list: RefCell::new(vec![Watch { id: 1, url: "https://a.pl/".into(), name: "a".into(), hist: vec![(1, "249,00 zł".into())], place: p, every: 360, ..Watch::default() }]), changed: Signal::new(), found: Signal::new(), missing: Signal::new(), next: Cell::new(2), job: RefCell::default(), queue: RefCell::default(), stopped: Cell::new(true), repick: Cell::new(0) } }
    #[test] fn zapis_i_odczyt() { let x = w().get(1).unwrap(); assert_eq!(Watch::from_v(&x.to_v()), Some(x)); }
    #[test] fn pora() { let mut x = w().get(1).unwrap(); x.tried = 1000; assert!(!x.due(1000 + 359 * 60) && x.due(1000 + 360 * 60)); x.fails = 1; assert!(x.due(1000 + 61 * 60)); x.lost = true; assert!(!x.due(1 << 40)); }
}
