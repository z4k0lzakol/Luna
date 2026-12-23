//! Menedżer haseł: zaszyfrowany plik ~/.luna_hasla.bin (Windows DPAPI) albo pęk kluczy systemu. Odszyfrowany tylko w pamięci
//! tego procesu. Zawiera też token DuckDuckGo do aliasów e-mail, adresy i hasło synchronizacji.
use crate::{crypto::dpapi, util::{now_i, v_int, write_replace}};
use luna_base::{json_dumps, json_loads, last_chars, strip, sync_touch};
use luna_core::{Dict, List, Signal, V, dict};
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Dpapi, Keyring, None }
pub struct Vault {
    pub mode: Mode,
    /// `{"logins": [{origin, user, pw, ts}], "never": […], "ddg": "…", "deleted": {…}, "addresses": […], "sync_pw": "…",
    /// "cards": [{number, month, year, name, label, ts}], "forms": [{origin, fields: [{n, l, v}], ts}], "never_fill": ["rodzaj pochodzenie"]}`
    /// Kodu CVC nie ma tu nigdy. Nieznane klucze (np. z nowszej wersji) zostają bez zmian.
    data: RefCell<Dict>,
    pub error: RefCell<String>,
    pub changed: Signal<()>,
    path: PathBuf,
    #[cfg_attr(windows, allow(dead_code))] key: String,
    unreadable: Cell<bool>,   // nieudany odczyt: pierwszy zapis nie może zniszczyć starego pliku z hasłami
}
fn empty() -> Dict { dict! {"logins" => List::new(), "never" => List::new(), "ddg" => ""} }
thread_local! { static VAULT: RefCell<Option<Rc<Vault>>> = const { RefCell::new(None) }; }
/// `VAULT[0]`, jeśli istnieje i działa.
pub fn vault() -> Option<Rc<Vault>> { VAULT.with(|v| v.borrow().clone()).filter(|v| v.available()) }
pub fn set_vault(v: Option<Rc<Vault>>) { VAULT.with(|x| *x.borrow_mut() = v) }

impl Vault {
    /// Sejf bieżącego profilu.
    pub fn new() -> Rc<Vault> {
        let p = luna_base::paths();
        Self::open(luna_base::data_file(".luna_hasla.bin"), if p.profile.is_empty() { "hasla".into() } else { format!("hasla:{}", p.profile) })
    }
    /// Sejf w podanym pliku (Windows) albo pod podaną nazwą w pęku kluczy.
    pub fn open(path: PathBuf, key: String) -> Rc<Vault> {
        #[cfg(windows)] let mode = Mode::Dpapi;
        #[cfg(not(windows))] let mode = if crate::keyring::available() { Mode::Keyring } else { Mode::None };
        let v = Vault { mode, data: RefCell::new(empty()), error: RefCell::default(), changed: Signal::new(), path, key, unreadable: Cell::new(false) };
        match v.read() {
            Ok(d) => if let Some(d) = d { v.data().update(&d); v.repair(); },
            Err(_) => { v.unreadable.set(true); *v.error.borrow_mut() = "Nie udało się odczytać zapisanych haseł (inne konto Windows albo uszkodzony plik).".into(); }
        }
        Rc::new(v)
    }
    pub fn available(&self) -> bool { self.mode != Mode::None }
    pub fn unreadable(&self) -> bool { self.unreadable.get() }
    /// Dane sejfu (wspólny słownik).
    pub fn data(&self) -> Dict { self.data.borrow().clone() }
    /// `data = {puste, **d}` – przywrócenie z kopii; zapisz potem `save()`.
    pub fn replace_data(&self, d: &Dict) { let n = empty(); n.update(d); *self.data.borrow_mut() = n; self.repair(); }
    /// Listy muszą być listami, nawet gdy dane są uszkodzone.
    fn repair(&self) { let d = self.data(); d.sublist("logins").retain(|x| x.dict().is_some()); d.sublist("never"); }

    /// Zapisane dane albo `None`, gdy sejf jest pusty; błąd, gdy nie da się go odczytać.
    fn read(&self) -> Result<Option<Dict>, String> {
        let raw: Option<Vec<u8>> = match self.mode {
            Mode::Dpapi => match std::fs::read(&self.path) { Ok(b) => Some(dpapi(&b, false)?), Err(e) if e.kind() == std::io::ErrorKind::NotFound => None, Err(e) => return Err(e.to_string()) },
            #[cfg(not(windows))] Mode::Keyring => crate::keyring::get("Luna", &self.key)?.map(String::into_bytes),
            _ => None,
        };
        let Some(raw) = raw.filter(|r| !r.is_empty()) else { return Ok(None) };
        match std::str::from_utf8(&raw).ok().and_then(json_loads) { Some(V::Dict(d)) => Ok(Some(d.items().into_iter().filter(|x| !x.1.is_null()).collect())), Some(V::Null) => Ok(None), _ => Err("uszkodzone dane".into()) }
    }
    fn write(&self, raw: &str) -> Result<(), String> {
        match self.mode {
            Mode::Dpapi => write_replace(&self.path, &self.path.with_extension("tmp"), &dpapi(raw.as_bytes(), true)?).map_err(|e| e.to_string()),
            #[cfg(not(windows))] Mode::Keyring => crate::keyring::set("Luna", &self.key, raw),
            _ => Ok(()),
        }
    }
    pub fn save(&self) {
        if self.unreadable.get() && !self.recover() {
            *self.error.borrow_mut() = "Nie udało się zapisać haseł – poprzednich nie da się odczytać ani zachować.".into(); self.changed.emit(()); return;
        }
        *self.error.borrow_mut() = if self.write(&json_dumps(&V::Dict(self.data()), None)).is_err() { "Nie udało się zapisać haseł.".into() } else { String::new() };
        self.changed.emit(()); sync_touch();
    }
    /// Przed pierwszym zapisem po nieudanym odczycie: druga próba (plik mógł być chwilowo zablokowany, pęk kluczy zamknięty),
    /// a gdy dalej się nie da – kopia starych danych obok. False = nie wolno nic nadpisać.
    fn recover(&self) -> bool {
        match self.read() {
            Err(_) => if self.keep_old().is_err() { return false; },
            Ok(Some(old)) => {   // jednak czytelne: stare dane + to, co dodano w tej sesji
                let new = self.data(); self.replace_data(&old); let d = self.data();
                for x in new.get("logins").l().iter() { match self.find(&x.get("origin").s(), &x.get("user").s()) { Some(cur) => cur.update(&x.d()), None => d.sublist("logins").push(x) } }
                let never = d.sublist("never"); for o in new.get("never").l().iter() { if !never.contains(&o) { never.push(o); } }
                for (k, v) in new.items() {
                    if &*k == "logins" || &*k == "never" || !v.truthy() { continue; }
                    if ["cards", "addresses", "forms", "never_fill"].contains(&&*k) {   // suma obu list: odczytane + dodane w tej sesji
                        let have = d.get(&k).l(); let all: List = have.iter().chain(v.l().iter().filter(|x| !have.contains(x))).collect(); d.set(&k, all); continue;
                    }
                    match (v.dict(), d.get(&k).dict()) { (Some(n), Some(o)) => { let m = o.copy(); m.update(&n); d.set(&k, m); } _ => d.set(&k, v) }
                }
            }
            Ok(None) => {}
        }
        self.unreadable.set(false); self.error.borrow_mut().clear(); true
    }
    fn keep_old(&self) -> Result<(), String> {
        match self.mode {
            Mode::Dpapi => match std::fs::copy(&self.path, self.path.with_file_name(format!(".luna_hasla.nieczytelny-{}.bin", now_i()))) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()), _ => Ok(()) },
            #[cfg(not(windows))] Mode::Keyring => match crate::keyring::get("Luna", &self.key)? { Some(v) if !v.is_empty() => crate::keyring::set("Luna", &format!("{}-nieczytelne", self.key), &v), _ => Ok(()) },
            _ => Ok(()),
        }
    }

    fn list(&self) -> List { self.data().sublist("logins") }
    /// Zapisane loginy – wszystkie albo jednej strony.
    pub fn logins(&self, origin: Option<&str>) -> Vec<Dict> { self.list().iter().filter_map(|x| x.dict()).filter(|x| origin.is_none_or(|o| x.get("origin") == *o)).collect() }
    pub fn find(&self, origin: &str, user: &str) -> Option<Dict> { self.list().iter().filter_map(|x| x.dict()).find(|x| x.get("origin") == *origin && x.get("user") == *user) }
    /// Czas zmiany hasła do synchronizacji: zawsze późniejszy niż poprzednia zmiana i usunięcie tego wpisu – także gdy inne urządzenie ma
    /// zegar w przyszłości albo wszystko dzieje się w jednej sekundzie (inaczej nowsza zmiana by przegrała).
    pub fn stamp(&self, origin: &str, user: &str) -> i64 {
        let next = |v: V| v_int(&v).saturating_add(1);
        now_i().max(next(self.find(origin, user).unwrap_or_default().get("ts"))).max(next(self.data().get("deleted").get(&format!("{origin}\n{user}"))))
    }
    pub fn put(&self, origin: &str, user: &str, pw: &str) { self.set_login(origin, user, pw); self.save(); }
    fn set_login(&self, origin: &str, user: &str, pw: &str) {
        let ts = self.stamp(origin, user); if let Some(x) = self.find(origin, user) { x.set("pw", pw); x.set("ts", ts); } else { self.list().push(dict! {"origin" => origin, "user" => user, "pw" => pw, "ts" => ts}); }
    }
    pub fn remove(&self, origin: &str, user: &str) {
        let ts = self.stamp(origin, user); self.list().retain(|x| !(x.get("origin") == *origin && x.get("user") == *user));
        self.data().sub("deleted").set(&format!("{origin}\n{user}"), ts);   // usunięcie trafi też na inne komputery
        self.save();
    }
    /// Usuwa wszystkie hasła, zostawiając znaczniki usunięcia (inaczej synchronizacja przywróci je z innych urządzeń).
    pub fn clear_logins(&self) {
        let del = self.data().sub("deleted"); for x in self.logins(None) { let (o, u) = (x.get("origin").s(), x.get("user").s()); del.set(&format!("{o}\n{u}"), self.stamp(&o, &u)); }
        self.data().set("logins", List::new()); self.save();
    }
    pub fn is_never(&self, origin: &str) -> bool { self.data().sublist("never").has_str(origin) }
    pub fn set_never(&self, origin: &str, add: bool) { let l = self.data().sublist("never"); l.retain(|o| *o != *origin); if add { l.push(origin); } self.save(); }
    pub fn set_ddg_token(&self, tok: &str) { if !tok.is_empty() && self.data().get("ddg") != *tok { self.data().set("ddg", tok); self.save(); } }
    pub fn sync_password(&self) -> String { self.data().get("sync_pw").s() }
    pub fn set_sync_password(&self, pw: &str) { self.data().set("sync_pw", pw); self.save(); }
    /// Adresy do formularzy (wspólna lista; po zmianie `save()`).
    pub fn addresses(&self) -> List { self.data().sublist("addresses") }
    /// Zapis haseł z importu; zwraca liczbę nowych i zmienionych.
    pub fn import(&self, lst: &[Dict]) -> usize {
        let mut n = 0;
        for x in lst { let (o, u, p) = (x.get("origin").s(), x.get("user").s(), x.get("pw").s()); if self.find(&o, &u).is_none_or(|c| c.get("pw") != *p) { self.set_login(&o, &u, &p); n += 1; } }
        if n > 0 { self.save(); } n
    }
    /// Scalanie haseł z innego urządzenia: wpis po wpisie (nowszy wygrywa), usunięcia przenoszone.
    pub fn merge_logins(&self, remote: &List, rdel: &Dict) {
        let del = self.data().sub("deleted"); let mut changed = false;
        for (k, ts) in rdel.items() { let ts = v_int(&ts); if ts > v_int(&del.get(&k)) { del.set(&k, ts); changed = true; } }
        for (k, ts) in del.items() {
            let (o, u) = k.split_once('\n').unwrap_or((&k, ""));
            if let Some(x) = self.find(o, u) && v_int(&x.get("ts")) <= v_int(&ts) { self.list().retain(|y| !y.dict().is_some_and(|y| y.same(&x))); changed = true; }
        }
        for x in remote.iter().filter_map(|x| x.dict()) {
            let (V::Str(o), V::Str(u)) = (x.get("origin"), x.get("user")) else { continue };   // wpis bez strony albo loginu jest uszkodzony
            let ts = v_int(&x.get("ts")); if v_int(&del.get(&format!("{o}\n{u}"))) >= ts { continue; }
            match self.find(&o, &u) { None => { self.list().push(x.copy()); changed = true; } Some(c) if (ts, x.get("pw").s()) > (v_int(&c.get("ts")), c.get("pw").s()) => { c.update(&x); changed = true; } _ => {} }
        }
        if changed { self.save(); }
    }
}
/// `address_values(a)` – adres z dodanym polem „full” (imię i nazwisko).
pub fn address_values(a: &Dict) -> Dict { let d = a.copy(); d.set("full", format!("{} {}", a.get("first").s(), a.get("last").s()).trim()); d }

// --- karty, adresy i formularze (kod CVC nigdy nie jest odczytywany ani zapisywany) ---
/// `saved(kind)`: lista zapisanych kart („cards”) albo formularzy („forms”) z sejfu; pusta, gdy sejf jest niedostępny.
/// To wspólna lista – po zmianie `save()`.
pub fn saved(kind: &str) -> List { vault().map(|v| v.data().sublist(kind)).unwrap_or_default() }
/// `str(x.get(k, ""))`
pub fn field(d: &Dict, k: &str) -> String { if d.has(k) { d.get(k).text() } else { String::new() } }
/// Poprawny numer karty: 12–19 cyfr i suma kontrolna Luhna.
pub fn card_ok(number: &str) -> bool {
    if !(12..=19).contains(&number.len()) || !number.bytes().all(|c| c.is_ascii_digit()) { return false; }
    number.bytes().rev().enumerate().map(|(i, c)| { let n = (c - b'0') as u32 * if i % 2 == 1 { 2 } else { 1 }; if n > 9 { n - 9 } else { n } }).sum::<u32>() % 10 == 0
}
/// Nazwa sieci po pierwszych cyfrach numeru.
pub fn card_brand(number: &str) -> &'static str {
    match number.as_bytes() {
        [b'4', ..] => "Visa", [b'5', b'1'..=b'5', ..] | [b'2', b'2'..=b'7', ..] => "Mastercard", [b'3', b'4' | b'7', ..] => "American Express",
        [b'5', b'0' | b'6'..=b'8', ..] | [b'6', ..] => "Maestro", _ => "Karta",
    }
}
/// („04”, „2029”) z tego, co wpisano na stronie, albo puste napisy, gdy to nie jest data ważności.
pub fn card_date(month: &V, year: &V) -> (String, String) {
    let t = |v: &V| if v.truthy() { strip(&v.text()).to_owned() } else { String::new() }; let (m, y) = (t(month), t(year)); let num = |s: &str| s.bytes().all(|c| c.is_ascii_digit());
    let ok = (1..=2).contains(&m.len()) && num(&m) && [2, 4].contains(&y.len()) && num(&y); let n: u32 = if ok { m.parse().unwrap_or(0) } else { 0 };
    if !(1..=12).contains(&n) { return Default::default(); } (format!("{n:02}"), if y.len() == 4 { y } else { format!("20{y}") })
}
/// „Visa •••• 1111” (albo nazwa nadana karcie).
pub fn card_title(c: &Dict) -> String {
    let (l, n) = (c.get("label"), field(c, "number")); format!("{} •••• {}", if l.truthy() { l.text() } else { card_brand(&n).into() }, last_chars(&n, 4))
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn karty() {
        assert!(card_ok("4111111111111111")); for n in ["4111111111111112", "", "4111 1111", "41111111111", "٤111111111111111"] { assert!(!card_ok(n)); }
        let d = |m: &str, y: &str| card_date(&m.into(), &y.into()); let p = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert_eq!([d("4", "29"), d(" 12 ", "2031"), d("13", "29"), d("0", "29"), d("1", "029"), d("", "")], [p("04", "2029"), p("12", "2031"), p("", ""), p("", ""), p("", ""), p("", "")]); assert_eq!(card_date(&4.into(), &29.into()), p("04", "2029"));
        assert_eq!(["4", "51", "2720", "28", "37", "5018", "6011", "59", ""].map(card_brand), ["Visa", "Mastercard", "Mastercard", "Karta", "American Express", "Maestro", "Maestro", "Karta", "Karta"]);
        assert_eq!(card_title(&dict! {"number" => "4111111111111111"}), "Visa •••• 1111"); assert_eq!(card_title(&dict! {"number" => "4111111111111111", "label" => "Moja"}), "Moja •••• 1111"); assert_eq!(card_title(&Dict::new()), "Karta •••• ");
    }
}
