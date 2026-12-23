//! Synchronizacja między urządzeniami – dane i scalanie (klasa SyncManager bez timerów i obserwatora folderu) oraz przełączniki
//! Luna Link. Każdy komputer zapisuje własny zaszyfrowany plik w folderze synchronizowanym przez OneDrive / Dysk Google /
//! Dropbox, a czyta pliki pozostałych; ten sam ładunek idzie przez Luna Link w sieci domowej.
use crate::{bookmarks::Bookmarks, crypto::{backup_decrypt, backup_encrypt}, http::hex, link::Peer, util::{now_i, os_text, random, v_int, write_replace}, vault::vault};
use luna_base::{good_highlights, good_rows, good_settings, json_dumps, load_failed, load_failed_discard, txt};
use luna_core::{Dict, List, Signal, V, dict};
use std::{cell::{Cell, RefCell}, collections::HashSet, fs, path::PathBuf, rc::Rc, time::UNIX_EPOCH};

pub const SYNC_DIR: &str = "Luna-sync";
/// Dane trzymane przez wyższe pakiety. `set_*` podmieniają i zapisują (jak w `merge`).
pub trait SyncData {
    fn settings(&self) -> Dict;
    fn tiles(&self) -> List;
    fn set_tiles(&self, l: List);
    fn highlights(&self) -> Dict;
    fn set_highlights(&self, d: Dict);
    fn readlater(&self) -> List;
    fn set_readlater(&self, l: List);
    /// Otwarte karty nieprywatnych okien `[{url, title}]`.
    fn tabs(&self) -> List;
    /// `store.save_quiet()` – zapis ustawień bez uruchamiania kolejnej synchronizacji.
    fn save_quiet(&self);
    /// Ustawienia przyszły z innego urządzenia: dopisz używane przestrzenie do „workspaces”, ustaw wyszukiwarkę, zapisz
    /// i wyślij sygnały `features_changed`, `changed`.
    fn settings_merged(&self);
}
/// Kolekcje wysyłane w sieci domowej.
pub const LINK_COLS: [&str; 6] = ["tiles", "bookmarks", "highlights", "readlater", "addresses", "settings"];

pub struct Sync { host: Rc<dyn SyncData>, pub remote: RefCell<Vec<(String, Dict)>>, pub error: RefCell<String>, applying: Cell<bool>, pub changed: Signal<()> }
struct Applying<'a>(&'a Cell<bool>);
impl Drop for Applying<'_> { fn drop(&mut self) { self.0.set(false); } }
impl Sync {
    pub fn new(host: Rc<dyn SyncData>) -> Rc<Sync> {
        let s = Sync { host, remote: RefCell::default(), error: RefCell::default(), applying: Cell::new(false), changed: Signal::new() }; let c = s.cfg();
        // identyfikator jest nazwą pliku w folderze synchronizacji
        if !c.get("device").str().is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_alphanumeric())) { c.set("device", hex(&random::<6>())); }
        c.setdefault("name", title(&std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Ten komputer".into()))); Rc::new(s)
    }
    pub fn cfg(&self) -> Dict { self.host.settings().sub("sync") }
    pub fn password(&self) -> String { vault().map(|v| v.sync_password()).unwrap_or_default() }
    pub fn enabled(&self) -> bool { let c = self.cfg(); c.get("on").truthy() && c.get("folder").str().is_some_and(|f| !f.is_empty() && std::path::Path::new(f).is_dir()) && !self.password().is_empty() }
    pub fn folder(&self) -> PathBuf { PathBuf::from(self.cfg().get("folder").s()).join(SYNC_DIR) }
    /// Trwa scalanie – zapisy, które ono wywołuje, nie mogą planować kolejnej synchronizacji.
    pub fn applying(&self) -> bool { self.applying.get() }

    // --- dane lokalne ---
    pub fn collections(&self) -> Dict {
        let (c, st, v) = (self.cfg(), self.host.settings(), vault().filter(|v| !v.unreadable()));
        let sets: Dict = txt::SYNC_SETTINGS().l().strs().iter().filter(|k| st.has(k)).map(|k| (k.as_str().into(), st.get(k))).collect();
        let cols = dict! {"tiles" => self.host.tiles(), "bookmarks" => Bookmarks::items(), "highlights" => self.host.highlights(), "readlater" => self.host.readlater()};
        match v {
            Some(v) => cols.set("addresses", v.data().get("addresses").l()),
            None => { c.sub("state").pop("addresses"); }   // bez dostępu do sejfu lista jest pusta tylko pozornie – nie może nadpisać adresów na innych urządzeniach
        }
        cols.set("settings", sets);
        for (k, f) in [("tiles", ".luna.json"), ("bookmarks", ".luna_zakladki.json"), ("highlights", ".luna_zakreslenia.json"), ("readlater", ".luna_do_przeczytania.json")] {
            if load_failed(f) { load_failed_discard(f); c.sub("state").pop(k); c.set("met", List::new()); }   // plik był uszkodzony: przy najbliższej wymianie suma obu stron, nie „nowsza wygrywa”
        }
        cols
    }
    /// Skrót zapisu z posortowanymi kluczami – ten sam co w wersji w Pythonie.
    pub fn hash(x: &V) -> String { hex(ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, json_dumps(&sorted(x), None).as_bytes()).as_ref()) }
    /// Czas ostatniej zmiany każdej kolekcji (zmiana skrótu = teraz).
    fn stamp(&self, cols: &Dict) -> Dict {
        let c = self.cfg(); let state = c.sub("state"); let out = Dict::new(); if state.is_empty() { c.sublist("met"); }
        for (k, val) in cols.items() {
            let h = Self::hash(&val); let mut s = state.get(&k).d();
            if s.get("hash") != *h {
                // pierwszy raz widziana pusta (albo domyślna) kolekcja nie jest „nowsza” – świeża instalacja nie może przy
                // pierwszej synchronizacji nadpisać zakładek i kafelków na drugim urządzeniu
                let fresh = s.is_empty() && (!val.truthy() || (&*k == "tiles" && val == txt::DEFAULTS()));
                s = dict! {"hash" => h, "mtime" => if fresh { 0 } else { now_i().max(v_int(&s.get("mtime")).saturating_add(1)) }};   // + 1: po danych z urządzenia z zegarem w przyszłości zmiana zrobiona tutaj i tak jest nowsza
                state.set(&k, &s);
            }
            out.set(&k, s.get("mtime"));
        }
        out
    }
    /// Ładunek synchronizacji – do pliku w chmurze i do Luna Link. `only`: kolekcje do wysłania.
    pub fn payload(&self, logins: bool, only: Option<&[&str]>) -> Dict {
        let cols: Dict = self.collections().items().into_iter().filter(|(k, _)| only.is_none_or(|o| o.contains(&&**k))).collect(); let mt = self.stamp(&cols); let c = self.cfg(); let v = vault().filter(|_| logins);
        dict! {"v" => 1, "device" => c.get("device"), "name" => c.get("name"), "t" => now_i(), "cols" => cols, "mtime" => mt, "logins" => v.as_ref().map_or_else(List::new, |v| v.logins(None).into_iter().map(V::from).collect()),
            "deleted" => v.map_or_else(Dict::new, |v| v.data().get("deleted").d()), "tabs" => self.host.tabs().iter().take(100).collect::<List>()}
    }
    /// Zapisuje własny plik w folderze synchronizacji.
    pub fn write(&self) {
        if !self.enabled() { return; }
        let r = backup_encrypt(&self.payload(true, None).into(), &self.password()).and_then(|b| {
            let dir = self.folder(); let f = format!("{}.lunasync", self.cfg().get("device").s()); write_replace(&dir.join(&f), &dir.join(f + ".tmp"), &b).map_err(|e| os_text(&e))
        });
        match r { Ok(()) => { self.cfg().set("last_write", now_i()); self.error.borrow_mut().clear(); self.host.save_quiet(); } Err(e) => *self.error.borrow_mut() = format!("Nie udało się zapisać: {e}") }
        self.changed.emit(());
    }

    // --- dane z innych komputerów ---
    pub fn read_all(&self) {
        if !self.enabled() { return; }
        self.error.borrow_mut().clear(); let seen = self.cfg().sub("seen"); let me = self.cfg().get("device").s(); let Ok(dir) = fs::read_dir(self.folder()) else { return };
        for e in dir.flatten() {
            let f = e.file_name().to_string_lossy().into_owned(); if !f.ends_with(".lunasync") || f.starts_with(&me) { continue; }
            let mt = fs::metadata(e.path()).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as i64);
            if seen.get(&f) == V::Int(mt) && self.remote.borrow().iter().any(|r| r.0 == f) { continue; }
            let Ok(b) = fs::read(e.path()) else { continue };
            let Ok(V::Dict(d)) = backup_decrypt(&b, &self.password()) else { *self.error.borrow_mut() = format!("Plik {f}: inne hasło synchronizacji – ustaw to samo hasło na wszystkich komputerach."); continue };
            seen.set(&f, mt); { let mut r = self.remote.borrow_mut(); match r.iter_mut().find(|r| r.0 == f) { Some(r) => r.1 = d.clone(), None => r.push((f, d.clone())) } }
            self.merge(&d, true, None);
        }
        self.cfg().set("last_read", now_i()); self.host.save_quiet(); self.changed.emit(());
    }
    /// Pierwsze spotkanie dwóch urządzeń z własnymi danymi: suma list (bez powtórzeń) zamiast „nowsza wygrywa”.
    fn union(k: &str, mine: &V, other: &V) -> V {
        if k == "highlights" { let d = other.d().copy(); d.update(&mine.d()); return d.into(); }
        let key = |x: &V| if k == "addresses" { json_dumps(&sorted(x), None) } else { let u = x.get("url"); (if u.is_null() { String::new() } else { u.text() }).trim_end_matches('/').to_owned() };
        let have: HashSet<String> = mine.l().iter().map(|x| key(&x)).collect(); mine.l().iter().chain(other.l().iter().filter(|x| !have.contains(&key(x)))).collect::<List>().into()
    }
    /// True tylko przy pierwszej wymianie z danym urządzeniem. Instalacje sprzed tej wersji (mają już stan synchronizacji)
    /// uznają pierwsze zgłoszone urządzenie za znane – usunięte zakładki nie wrócą.
    fn first_meeting(&self, who: &V) -> bool {
        let c = self.cfg(); let who = if who.truthy() { who.text() } else { String::new() };
        if !c.has("met") { let l = List::new(); if c.get("state").truthy() { l.push(&who); } c.set("met", l); }
        let met = c.sublist("met"); if who.is_empty() || met.has_str(&who) { return false; }
        met.push(who); let n = met.len(); if n > 200 { met.replace(met.to_vec().split_off(n - 200)); } true
    }
    /// Kolekcje: nowsza wygrywa w całości, a przy pierwszym spotkaniu urządzeń – suma obu. Hasła: wpis po wpisie (nowszy wygrywa),
    /// usunięcia przenoszone.
    pub fn merge(&self, r: &Dict, logins: bool, only: Option<&[&str]>) {
        self.applying.set(true); let _g = Applying(&self.applying); let (cols, mts) = (r.get("cols").d(), r.get("mtime").d());
        let first = self.first_meeting(&r.get("device")); let local = self.collections(); self.stamp(&local); let state = self.cfg().sub("state"); let mut settings = false;
        for (k, val) in cols.items() {
            if only.is_some_and(|o| !o.contains(&&*k)) || !local.has(&k) { continue; }
            let mine = local.get(&k); if std::mem::discriminant(&mine) != std::mem::discriminant(&val) { continue; }
            let mut val = clean(&k, &val); let (lt, mut rt) = (v_int(&state.get(&k).get("mtime")), v_int(&mts.get(&k)));
            if first && &*k != "settings" && lt != 0 && rt != 0 && mine.truthy() && val.truthy() { val = Self::union(&k, &mine, &val); rt = lt.max(rt).max(now_i()) + 1; } else if rt < lt || rt == 0 || rt == lt && Self::hash(&val) <= Self::hash(&mine) { continue; }   // obie strony mają własne dane → suma; zmiany w tej samej sekundzie: obie wybierają tę samą wersję (większy skrót)
            match &*k {
                "tiles" => self.host.set_tiles(val.l()),
                "bookmarks" => { Bookmarks::set_items(val.l()); Bookmarks::save(); }
                "highlights" => self.host.set_highlights(val.d()),
                "readlater" => self.host.set_readlater(val.l()),
                "addresses" => if let Some(v) = vault() { v.data().set("addresses", val.l()); v.save(); },
                "settings" => { let ok = txt::SYNC_SETTINGS().l(); let st = self.host.settings(); for (x, y) in val.d().items() { if ok.has_str(&x) { st.set(&x, y); } } settings = true; }
                _ => {}
            }
            state.set(&k, dict! {"hash" => Self::hash(&val), "mtime" => rt});
        }
        if logins && let Some(v) = vault() { v.merge_logins(&r.get("logins").l(), &r.get("deleted").d()); }
        if settings { self.host.settings_merged(); }
    }
    /// `[(nazwa komputera, czas, [karty])]` z innych komputerów, od najnowszych.
    pub fn other_tabs(&self) -> Vec<(String, i64, List)> { let mut v: Vec<_> = self.remote.borrow().iter().map(|(_, d)| (d.get("name").s_or("?"), v_int(&d.get("t")), d.get("tabs").l())).collect(); v.sort_by_key(|x| std::cmp::Reverse(x.1)); v }

    // --- Luna Link ---
    /// Odpowiedź na ładunek innego urządzenia (`_exchange`): scala go i zwraca własny.
    pub fn exchange(&self, payload: &Dict) -> Dict {
        let (only, pw) = link_sync_parts(&self.host.settings()); if payload.get("cols").truthy() || payload.get("logins").truthy() { self.merge(payload, pw, Some(only)); }
        let o = self.link_payload(); self.host.save_quiet(); o   // czasy zmian od razu na dysk: po awarii stara lista dostałaby nowy czas i wygrała z nowszą
    }
    /// Ładunek do wysłania przez Luna Link, według przełączników.
    pub fn link_payload(&self) -> Dict { let st = self.host.settings(); let (only, pw) = link_sync_parts(&st); let o = self.payload(pw, Some(only)); if !link_feature(&st, "tabs") { o.set("tabs", List::new()); } o }
    /// Scalenie odpowiedzi urządzenia (`_sync_one` → `done`).
    pub fn merge_link(&self, r: &Dict) { let (only, pw) = link_sync_parts(&self.host.settings()); self.merge(r, pw, Some(only)); }
}
/// Wpisy, które dalsze moduły czytają bez sprawdzania, muszą być słownikami z adresem.
fn clean(k: &str, v: &V) -> V {
    match k {   // zepsute wpisy z innego urządzenia nie mogą trafić do danych
        "tiles" => good_rows(&v.l(), &["name"]).into(), "bookmarks" => good_rows(&v.l(), &["title"]).into(), "readlater" => good_rows(&v.l(), &["title", "id"]).into(),
        "highlights" => good_highlights(&v.d()).into(), "settings" => { let d = v.d().copy(); good_settings(&d); d.into() }
        "addresses" => v.l().iter().filter(|x| x.dict().is_some()).collect::<List>().into(), _ => v.clone() }
}
fn sorted(v: &V) -> V { match v { V::Dict(d) => { let mut i = d.items(); i.sort_by(|a, b| a.0.cmp(&b.0)); i.into_iter().map(|(k, v)| (k, sorted(&v))).collect::<Dict>().into() } V::List(l) => l.iter().map(|x| sorted(&x)).collect::<List>().into(), x => x.clone() } }
/// `str.title()`
pub fn title(s: &str) -> String { let mut up = true; s.chars().flat_map(|c| { let r: Vec<char> = if up { c.to_uppercase().collect() } else { c.to_lowercase().collect() }; up = !c.is_alphabetic(); r }).collect() }

// --- przełączniki Luna Link (settings["link"]) ---
pub fn link_cfg(settings: &Dict) -> Dict { let c = settings.sub("link"); c.setdefault("on", false); c.sub("feat"); c }
pub fn link_feature(settings: &Dict, key: &str) -> bool {
    let v = link_cfg(settings).sub("feat").get(key); if !v.is_null() { return v.truthy(); }
    txt::LINK_FEATS().l().iter().find(|f| f.at(0) == *key).is_some_and(|f| f.at(3).truthy())
}
/// Nazwy włączonych funkcji (`Handler::features`).
pub fn link_features(settings: &Dict) -> Vec<String> { txt::LINK_FEATS().l().iter().map(|f| f.at(0).s()).filter(|k| link_feature(settings, k)).collect() }
/// `LinkManager.allowed` – `on`: główny przełącznik. Komputer prosi telefon o zgodę, nie odwrotnie.
pub fn link_allowed(settings: &Dict, on: bool, feature: &str) -> bool { on && feature != "approve" && link_feature(settings, feature) }
/// (kolekcje, hasła) do synchronizacji w sieci – według przełączników.
pub fn link_sync_parts(settings: &Dict) -> (&'static [&'static str], bool) { if link_feature(settings, "sync") { (&LINK_COLS, link_feature(settings, "passwords")) } else { (&[], false) } }
/// Domyślna nazwa tego komputera w sieci.
pub fn link_default_name() -> String { let h = crate::util::hostname(); title(if h.is_empty() { "Komputer" } else { &h }).chars().take(40).collect() }
/// „Sparowano: …” po udanym parowaniu.
pub fn link_paired_text(p: &Peer) -> String { format!("Sparowano: {} ({}).", p.name, txt::LINK_LABEL().get(&p.kind).s_or("urządzenie")) }
/// Znacznik „pobrane z internetu” zaraz po odebraniu pliku – Windows ostrzeże przed uruchomieniem.
pub fn mark_downloaded(path: &std::path::Path) { if cfg!(windows) { let mut p = path.as_os_str().to_owned(); p.push(":Zone.Identifier"); let _ = fs::write(p, "[ZoneTransfer]\r\nZoneId=3\r\n"); } }
/// Skrypt pilota dla aktywnej karty albo `None` dla nieznanego polecenia (`next_tab`/`prev_tab` obsługuje okno).
pub fn link_remote_js(cmd: &str, value: &V) -> Option<String> {
    let n = value.num().or_else(|| value.str().and_then(|s| s.trim().parse().ok())).filter(|n: &f64| n.is_finite()).unwrap_or(0.0); let n = luna_core::py_float(n);
    let js = match cmd {
        "playpause" => "m.paused?m.play():m.pause()".into(), "seek" => format!("m.currentTime=Math.max(0,m.currentTime+({n}))"), "volume" => format!("m.volume=Math.min(1,Math.max(0,{n}))"), "mute" => "m.muted=!m.muted".into(),
        "fullscreen" => "document.fullscreenElement?document.exitFullscreen():(m.requestFullscreen&&m.requestFullscreen())".to_owned(), _ => return None,
    };
    Some(format!("(function(){{var a=[].slice.call(document.querySelectorAll('video,audio'));var m=a.filter(function(x){{return !x.paused}})[0]||a.sort(function(x,y){{return (y.duration||0)-(x.duration||0)}})[0];if(m){{{js}}}}})()"))
}
