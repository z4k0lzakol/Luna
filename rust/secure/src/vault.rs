//! Menedżer haseł: zaszyfrowany plik ~/.luna_hasla.bin (Windows DPAPI) albo pęk kluczy systemu. Odszyfrowany tylko w pamięci
//! tego procesu. Zawiera też token DuckDuckGo do aliasów e-mail, adresy i hasło synchronizacji.
use crate::{crypto::dpapi, util::{now_i, v_int, write_replace}};
use luna_base::{json_dumps, json_loads, sync_touch};
use luna_core::{Dict, List, Signal, V, dict};
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Dpapi, Keyring, None }
pub struct Vault {
    pub mode: Mode,
    /// `{"logins": [{origin, user, pw, ts}], "never": […], "ddg": "…", "deleted": {…}, "addresses": […], "sync_pw": "…"}`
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
        match std::str::from_utf8(&raw).ok().and_then(json_loads) { Some(V::Dict(d)) => Ok(Some(d)), Some(v) if !v.truthy() => Ok(None), _ => Err("uszkodzone dane".into()) }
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
        if self.write(&json_dumps(&V::Dict(self.data()), None)).is_err() { *self.error.borrow_mut() = "Nie udało się zapisać haseł.".into(); }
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
    pub fn put(&self, origin: &str, user: &str, pw: &str) { self.set_login(origin, user, pw); self.save(); }
    fn set_login(&self, origin: &str, user: &str, pw: &str) {
        if let Some(x) = self.find(origin, user) { x.set("pw", pw); x.set("ts", now_i()); } else { self.list().push(dict! {"origin" => origin, "user" => user, "pw" => pw, "ts" => now_i()}); }
    }
    pub fn remove(&self, origin: &str, user: &str) {
        self.list().retain(|x| !(x.get("origin") == *origin && x.get("user") == *user));
        self.data().sub("deleted").set(&format!("{origin}\n{user}"), now_i());   // usunięcie trafi też na inne komputery
        self.save();
    }
    /// Usuwa wszystkie hasła, zostawiając znaczniki usunięcia (inaczej synchronizacja przywróci je z innych urządzeń).
    pub fn clear_logins(&self) {
        let del = self.data().sub("deleted"); for x in self.logins(None) { del.set(&format!("{}\n{}", x.get("origin").s(), x.get("user").s()), now_i()); }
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
            if let Some(x) = self.find(o, u) && v_int(&x.get("ts")) < v_int(&ts) { self.list().retain(|y| !y.dict().is_some_and(|y| y.same(&x))); changed = true; }
        }
        for x in remote.iter().filter_map(|x| x.dict()) {
            let (V::Str(o), V::Str(u)) = (x.get("origin"), x.get("user")) else { continue };   // wpis bez strony albo loginu jest uszkodzony
            let ts = v_int(&x.get("ts")); if v_int(&del.get(&format!("{o}\n{u}"))) >= ts { continue; }
            match self.find(&o, &u) { None => { self.list().push(x.copy()); changed = true; } Some(c) if ts > v_int(&c.get("ts")) => { c.update(&x); changed = true; } _ => {} }
        }
        if changed { self.save(); }
    }
}
/// `address_values(a)` – adres z dodanym polem „full” (imię i nazwisko).
pub fn address_values(a: &Dict) -> Dict { let d = a.copy(); d.set("full", format!("{} {}", a.get("first").s(), a.get("last").s()).trim()); d }
