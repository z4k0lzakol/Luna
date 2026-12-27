//! Magazyn danych Luny: kafelki, ostatnie, historia, ustawienia, pogoda, ikony stron, czcionki.
use crate::*;
use luna_core::{qt::*, *};
use std::{cell::{Cell, RefCell}, collections::HashSet, fs, io, path::Path, rc::Rc, time::Duration};

type Hook<F> = RefCell<Option<Rc<F>>>;
/// Połączenia „w górę” – wypełniają je wyższe pakiety przed `Store::new()`; puste pole = nic się nie dzieje.
#[derive(Default)]
pub struct Hooks {
    /// `sync_touch()`: dane zapisano na dysk – zaplanuj synchronizację (SyncManager i połączone urządzenia).
    pub sync_touch: Hook<dyn Fn()>,
    /// `BG.store = store`: tło okna dostaje magazyn (GLASS_ALPHA ustawia już Store).
    pub background: Hook<dyn Fn(&Store)>,
    /// `SHIELD.append(AdBlock(store, …))`: blokada reklam; wołane przed pierwszym profilem przeglądarki.
    pub shield: Hook<dyn Fn(&Store)>,
    /// `VAULT.append(Vault())`: sejf haseł.
    pub vault: Hook<dyn Fn(&Store)>,
    /// `DOWNLOADS.append(DownloadManager())`: pobieranie plików.
    pub downloads: Hook<dyn Fn(&Store)>,
    /// `full_style()`: arkusz stylów całej aplikacji – nakładany ponownie po pobraniu czcionek.
    pub full_style: Hook<dyn Fn() -> String>,
}
type Gone = std::rc::Rc<dyn Fn(Option<&std::collections::HashSet<String>>)>;
thread_local! { static GONE: std::cell::RefCell<Option<Gone>> = const { std::cell::RefCell::new(None) }; }
/// Kto jeszcze trzyma coś o stronach z historii: dostaje usunięte adresy (None – cała historia), żeby zapomnieć to samo.
pub fn on_history_gone(f: Gone) { GONE.with(|g| *g.borrow_mut() = Some(f)); }
fn history_gone(l: Option<&std::collections::HashSet<String>>) { if l.is_some_and(|l| l.is_empty()) { return; } let f = GONE.with(|g| g.borrow().clone()); if let Some(f) = f { f(l); } }
thread_local! {
    static HOOKS: Hooks = Hooks::default();
    static LOAD_FAILED: RefCell<HashSet<String>> = RefCell::default();
    /// Pliki zablokowane przy starcie: na dysku są dobre dane, których Luna nie zna – przed zapisem idą na bok.
    static UNREAD: RefCell<HashSet<String>> = RefCell::default();
}
pub fn hooks<R>(f: impl FnOnce(&Hooks) -> R) -> R { HOOKS.with(f) }
/// `sync_touch()` – wołają go też inne moduły zapisujące dane (zakładki, zaznaczenia, do przeczytania).
pub fn sync_touch() { if let Some(f) = hooks(|h| h.sync_touch.borrow().clone()) { f() } }
fn call(pick: impl Fn(&Hooks) -> &Hook<dyn Fn(&Store)>, s: &Store) { if let Some(f) = hooks(|h| pick(h).borrow().clone()) { f(s) } }

/// Nazwy uszkodzonych plików z tego uruchomienia (synchronizacja nie może ich uznać za „usunięto wszystko”).
pub fn load_failed(name: &str) -> bool { LOAD_FAILED.with(|l| l.borrow().contains(name)) }
pub fn load_failed_discard(name: &str) { LOAD_FAILED.with(|l| { l.borrow_mut().remove(name); }) }
/// `FROZEN[0]`: po przywróceniu kopii, do ponownego uruchomienia – nic już nie zapisuje danych.
pub fn frozen_data() -> bool { txt::FROZEN().at(0).truthy() }
pub fn set_frozen_data(on: bool) { txt::FROZEN().l().set(0, on) }

fn beside(p: &Path, ext: &str) -> std::path::PathBuf { let mut n = p.file_name().unwrap_or_default().to_os_string(); n.push(ext); p.with_file_name(n) }
fn read_retry(p: &Path) -> io::Result<String> {
    for n in 0.. {
        match read_text(p) {
            Err(e) if e.kind() == io::ErrorKind::InvalidData => return Ok(String::new()),
            Err(e) if e.kind() != io::ErrorKind::NotFound && n < 4 => std::thread::sleep(Duration::from_millis(100)),   // chwilowa blokada (antywirus, synchronizacja w chmurze) to nie uszkodzenie
            r => return r,
        }
    }
    unreachable!()
}
/// Bez wartości domyślnej (Null) pasuje każda lista i każdy słownik.
fn same_type(a: &V, b: &V) -> bool { matches!((a, b), (V::List(_) | V::Dict(_), V::Null) | (V::List(_), V::List(_)) | (V::Dict(_), V::Dict(_))) }
/// Plik JSON albo wartość domyślna (lista albo słownik). keep: przy każdym starcie zostaje kopia ostatniej dobrej wersji (.kopia) –
/// gdy plik okaże się uszkodzony (np. po zaniku zasilania), Luna wraca do niej zamiast do ustawień domyślnych.
pub fn load_json(path: &Path, default: impl Into<V>, keep: bool) -> V {
    let default = default.into(); let bak = beside(path, ".kopia");
    let text = match read_retry(path) { Ok(t) => t, Err(e) if e.kind() == io::ErrorKind::NotFound => return default, Err(_) => { unread(path, |u, n| { u.insert(n); }); String::new() } };
    if let Some(d) = json_loads(&text) && same_type(&d, &default) { if keep { let _ = write_file(&bak, text_bytes(&text).as_bytes(), &beside(&bak, ".tmp")); } return d; }
    LOAD_FAILED.with(|l| l.borrow_mut().insert(path.file_name().unwrap_or_default().to_string_lossy().into_owned()));
    if fs::rename(path, beside(path, ".uszkodzony")).is_ok() { unread(path, |u, n| { u.remove(&n); }); }   // uszkodzony plik zostaje obok do wglądu
    if keep && let Ok(t) = read_retry(&bak) && let Some(d) = json_loads(&t) && same_type(&d, &default) { return d; }
    default
}
fn unread<R>(p: &Path, f: impl FnOnce(&mut HashSet<String>, String) -> R) -> R { UNREAD.with(|u| f(&mut u.borrow_mut(), p.file_name().unwrap_or_default().to_string_lossy().into_owned())) }
/// Zapis przez plik tymczasowy i podmianę – przerwany zapis ani pełny dysk nie ruszą poprzedniej wersji. Chwilową blokadę (antywirus,
/// kopia zapasowa) przeczekuje do 0,25 s. Błąd = nie zapisano.
pub fn write_file(path: &Path, data: &[u8], tmp: &Path) -> io::Result<()> {
    if let Err(e) = fs::write(tmp, data) { let _ = fs::remove_file(tmp); return Err(e); }
    for n in 0.. {
        let aside = || if unread(path, |u, n| u.contains(&n)) { if path.exists() { fs::rename(path, beside(path, ".uszkodzony"))?; } unread(path, |u, n| { u.remove(&n); }); Ok(()) } else { io::Result::Ok(()) };
        match aside().and_then(|_| fs::rename(tmp, path)) {
            Err(e) if n < 5 && matches!(e.kind(), io::ErrorKind::PermissionDenied | io::ErrorKind::ResourceBusy) => std::thread::sleep(Duration::from_millis(50)),
            r => return r,
        }
    }
    Ok(())
}
/// Identyfikator wpisu bez własnego: 12 losowych znaków szesnastkowych.
fn new_id() -> String { use std::hash::{BuildHasher, RandomState}; format!("{:012x}", RandomState::new().hash_one(0) >> 16) }
/// Wpisy listy z pliku, które mają adres; brakująca nazwa = adres. Jeden zepsuty wpis nie może zatrzymać startu Luny.
pub fn good_rows(rows: &List, names: &[&str]) -> List {
    let out: List = rows.iter().filter(|x| x.get("url").str().is_some_and(|u| !u.is_empty())).collect();
    for x in out.iter() {
        let d = x.d();
        for k in names {
            if d.get(k).str().is_some() { continue; }
            d.set(k, if *k == "id" { new_id().into() } else { ["name", "title", "url"].into_iter().map(|n| d.get(n)).find(|v| v.str().is_some()).unwrap_or_default() });
        }
    }
    out
}
/// Zakreślenia: {adres: [słowniki]}; zepsute wpisy znikają.
pub fn good_highlights(d: &Dict) -> Dict {
    d.items().into_iter().filter_map(|(k, v)| { let l: List = v.list()?.iter().filter(|h| h.dict().is_some()).collect(); (!l.is_empty()).then(|| (k, l.into())) }).collect()
}
/// Ustawienia o niewłaściwym typie (plik zmieniony ręcznie lub uszkodzony) znikają – działa wartość domyślna.
pub fn good_settings(d: &Dict) {
    let (num, dic, text) = (|x: &V| x.num().is_some(), |x: &V| x.dict().is_some(), |x: &V| x.str().is_some());
    for k in ["sleep_after", "privacy_report_at"] { if d.has(k) && !num(&d.get(k)) { d.pop(k); } }
    if d.has("bg") && !text(&d.get("bg")) { d.pop("bg"); }
    for k in ["features", "session", "sync", "shield_days", "widgets", "days"] {
        if !d.has(k) { continue; } let Some(v) = d.get(k).dict() else { d.pop(k); continue };
        match k { "widgets" => d.set(k, v.items().into_iter().filter(|x| dic(&x.1)).collect::<Dict>()), "days" => d.set(k, v.items().into_iter().filter(|x| num(&x.1)).collect::<Dict>()), _ => {} }
    }
    for (k, need) in [("containers", &["id", "name", "color"][..]), ("layouts", &[]), ("later_tabs", &["url"]), ("todo", &["t"])] {
        if !d.has(k) { continue; } let Some(l) = d.get(k).list() else { d.pop(k); continue };
        d.set(k, l.iter().filter(|x| dic(x) && need.iter().all(|n| text(&x.get(n)))).collect::<List>());
    }
    for k in ["dark_except", "toolbar_known", "workspaces", "webapps"] {
        if !d.has(k) { continue; } let Some(l) = d.get(k).list() else { d.pop(k); continue };
        d.set(k, l.iter().filter(|x| if k == "webapps" { x.list().is_some_and(|p| p.len() == 2 && p.iter().all(|y| text(&y))) } else { text(x) }).collect::<List>());
    }
    for x in d.get("todo").l().iter() { let x = x.d(); x.set("d", x.get("d").truthy()); }
}
/// Usuwa foldery kontenerów z listy `containers_gone` (`re.fullmatch("[a-z0-9-]+")` – identyfikator z pliku ustawień nie może wyjść poza `dir`).
pub(crate) fn remove_gone_containers(settings: &Dict, dir: &Path) {
    for c in settings.pop("containers_gone").l().iter() {
        let id = c.text(); if id.is_empty() || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') || settings.get("containers").l().iter().any(|x| x.get("id") == id[..]) { continue; }
        let _ = fs::remove_dir_all(dir.join(&id));
    }
}
/// Zapis do pliku tymczasowego i podmiana – przerwany zapis nie zostawi połowy ustawień.
pub fn write_json(path: &Path, data: impl Into<V>) {
    if frozen_data() { return; }   // po przywróceniu kopii – zamykające się okna nie nadpisują przywróconych plików
    let text = json_dumps(&data.into(), Some(1)); let tmp = beside(path, ".tmp");
    // podmiana zablokowana (np. synchronizacja w chmurze) – zapis wprost; nigdy przy pełnym dysku (plik tymczasowy nie powstał)
    if write_file(path, text_bytes(&text).as_bytes(), &tmp).is_err() && tmp.is_file() && !unread(path, |u, n| u.contains(&n)) && write_text(path, &text).is_ok() { let _ = fs::remove_file(&tmp); }
}
/// `os.chmod(path, 0o600)`: dane tylko dla tego użytkownika (Linux/macOS); na Windows zdejmuje „tylko do odczytu”.
#[allow(clippy::permissions_set_readonly_false)]
pub fn chmod600(path: &Path) {
    #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600)); }
    #[cfg(not(unix))] if let Ok(m) = fs::metadata(path) { let mut p = m.permissions(); if p.readonly() { p.set_readonly(false); let _ = fs::set_permissions(path, p); } }
}

/// Odpowiedź `Store::http`: `json` (Null, gdy to nie JSON albo raw), `data` – bajty, `err` – opis błędu, `status` – kod HTTP.
#[derive(Clone, Default)]
pub struct HttpReply { pub json: V, pub data: Vec<u8>, pub err: Option<String>, pub status: Option<i64> }

class! {
    /// Dane Luny; jeden obiekt na proces, wspólny dla wszystkich okien. `settings` to ten sam słownik co `settings()`.
    pub struct Store(QObject) {
        pub changed: Signal, pub weather_changed: Signal, pub layout_changed: Signal, pub features_changed: Signal,
        pub nam: QNetworkAccessManager, pub settings: Dict,
        items: RefCell<List>, recent: RefCell<List>, history: RefCell<List>,
        weather: RefCell<Dict>, weather_auto: RefCell<String>, weather_ts: Cell<f64>,
        hist_dirty: Cell<bool>, save_timer: QTimer,
    }
}

const UA: &str = "Mozilla/5.0 Luna";
fn key(v: &V, k: &str) -> Option<V> { let d = v.dict()?; d.has(k).then(|| d.get(k)) }
fn idx(v: &V, i: i64) -> Option<V> { let l = v.list()?; (i < l.len() as i64).then(|| l.at(i)) }
fn entry(name: &str, url: &str) -> Dict { dict! {"name" => name, "url" => url} }

impl Store {
    pub fn new() -> Store {
        let _ = first_run();
        let q = QObject::new(); let nam = QNetworkAccessManager::new_Object(&q);
        let timer = QTimer::new_Object(&q); timer.setSingleShot(true);
        let items = load_json(&data_path(), txt::DEFAULTS().deep(), true).l();
        let items = good_rows(&items, &["name"]);
        let recent = good_rows(&load_json(&recent_path(), List::new(), false).l(), &["name"]); let history = good_rows(&load_json(&hist_path(), List::new(), false).l(), &["name"]);
        let settings = load_json(&settings_path(), Dict::new(), true).d(); good_settings(&settings);
        remove_gone_containers(&settings, &paths().home.join(".luna_profile").join("kontenery"));
        set_settings(settings.clone());
        let me = Store::make(q, Signal::new(), Signal::new(), Signal::new(), Signal::new(), nam, settings, RefCell::new(items), RefCell::new(recent), RefCell::new(history),
            RefCell::default(), RefCell::default(), Cell::new(0.0), Cell::new(false), timer);
        timer.on_timeout(bind!(me, | | me.save_settings()));
        let old: Vec<&str> = ["gemini_key", "gemini_model", "ai_keys", "ai_models"].into_iter().filter(|k| me.settings.has(k)).collect();
        for k in &old { me.settings.pop(k); }
        if !old.is_empty() { me.save_settings(); }
        let eng = me.settings.get("engine").s_or("Brave"); set_current_engine(if txt::ENGINES().d().has(&eng) { &eng } else { "Brave" });
        for b in me.items().iter().chain(me.recent().iter()) { me.fetch_icon(&b.get("url").s(), false); }
        for u in txt::ENGINES().d().values().iter().chain(&txt::PROVIDERS().d().values()) { me.fetch_icon(&u.s(), false); }
        for u in ["https://open.spotify.com", "https://discord.com"] { me.fetch_icon(u, false); }
        txt::GLASS_ALPHA().l().set(0, if me.settings.has("glass") { py_to_int(&me.settings.get("glass")).unwrap_or(168) } else { 168 });
        call(|h| &h.background, &me);
        me.bump_day(1, false);   // samo uruchomienie przeglądarki liczy się do serii
        call(|h| &h.shield, &me); call(|h| &h.vault, &me); call(|h| &h.downloads, &me);   // przed pierwszym profilem
        me
    }

    pub fn items(&self) -> List { self.items.borrow().clone() }
    pub fn set_items(&self, l: List) { let old = self.items.replace(l); drop(old); }
    pub fn recent(&self) -> List { self.recent.borrow().clone() }
    pub fn set_recent(&self, l: List) { let old = self.recent.replace(l); drop(old); }
    pub fn history(&self) -> List { self.history.borrow().clone() }
    pub fn set_history(&self, l: List) { let old = self.history.replace(l); drop(old); }
    /// Pogoda: city, temp, feels, hum, code, wind, day, max, min, daily [[data, kod, min, max]…] albo error; pusty – jeszcze nie pobrano.
    pub fn weather(&self) -> Dict { self.weather.borrow().clone() }
    /// Miejsce ustalone z adresu IP („” – nie ustalono).
    pub fn weather_auto(&self) -> String { self.weather_auto.borrow().clone() }
    pub fn weather_ts(&self) -> f64 { self.weather_ts.get() }

    pub fn set_engine(&self, name: &str) { set_current_engine(name); self.settings.set("engine", name); self.save_settings(); self.changed.emit(()); }
    pub fn save_settings(&self) {
        if frozen_data() { return; }
        if self.hist_dirty.get() { write_json(&hist_path(), self.history()); self.hist_dirty.set(false); }
        write_json(&settings_path(), &self.settings); sync_touch();
        chmod600(&settings_path());   // klucz API tylko dla Ciebie (Linux/macOS)
    }

    // --- ustawienia (odpowiednik localStorage: plik JSON w katalogu domowym) ---
    /// Usuwa wpisy historii spełniające warunek (także z sekcji „Ostatnie”).
    pub fn remove_history(&self, pred: impl Fn(&V) -> bool) {
        history_gone(Some(&self.history().iter().filter(|h| pred(h)).map(|h| h.get("url").s()).collect()));
        {   // domena bez żadnego wpisu w historii znika też z „Roku w Lunie”
            let (mut gone, mut kept) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new()); for h in self.history().iter() { let host = crate::host_of(&h.get("url").s()); if pred(&h) { gone.insert(host); } else { kept.insert(host); } }
            gone.retain(|h| !kept.contains(h)); if !gone.is_empty() { year_log().forget(&gone); }
        }
        for h in self.history().iter().filter(|h| pred(h)) { if let Some(u) = h.get("url").str() { let _ = fs::remove_file(thumb_path(u)); } }
        self.set_history(self.history().iter().filter(|h| !pred(h)).collect()); self.set_recent(self.recent().iter().filter(|r| !pred(r)).collect());
        self.hist_dirty.set(true); write_json(&recent_path(), self.recent()); self.save_soon(); self.changed.emit(());
    }
    pub fn clear_history(&self) {
        history_gone(None);
        for f in fs::read_dir(thumbs_dir()).into_iter().flatten().flatten() { if has_ext(&f.path(), &["jpg"]) { let _ = fs::remove_file(f.path()); } }
        self.set_history(List::new()); self.set_recent(List::new()); self.hist_dirty.set(true); year_log().clear_sites(); clear_trail();
        write_json(&recent_path(), List::new()); self.save_settings(); self.changed.emit(());
    }
    /// Zapis samych notatek synchronizacji (czasy, stan) – bez uruchamiania kolejnej synchronizacji.
    pub fn save_quiet(&self) { write_json(&settings_path(), &self.settings) }
    /// Zapis ustawień za pół sekundy ciszy.
    pub fn save_soon(&self) { self.save_timer.start_i(500) }
    pub fn feature(&self, name: &str) -> bool { let f = self.settings.get("features").d(); if f.has(name) { f.get(name).truthy() } else { txt::FEATURES().get(name).at(2).truthy() } }
    pub fn set_feature(&self, name: &str, val: bool) { self.settings.sub("features").set(name, val); self.save_settings(); self.features_changed.emit(()); self.layout_changed.emit(()); }
    /// Ustawienia widgetu: on, side, order, collapsed.
    pub fn wcfg(&self, wid: &str) -> Dict {
        let d = txt::WIDGETS().get(wid); let c = self.settings.get("widgets").get(wid).d(); let g = |k: &str, x: V| if c.has(k) { c.get(k) } else { x };
        dict! {"on" => g("on", d.at(3)), "side" => g("side", d.at(1)), "order" => g("order", d.at(2)), "collapsed" => g("collapsed", V::Bool(false))}
    }
    /// `set_wcfg("notes", true, &dict!{"on" => true})`
    pub fn set_wcfg(&self, wid: &str, emit: bool, kw: &Dict) { self.settings.sub("widgets").sub(wid).update(kw); self.save_soon(); if emit { self.layout_changed.emit(()); } }
    pub fn side_order(&self, side: &str) -> Vec<String> {
        let mut v: Vec<(f64, String)> = txt::WIDGETS().d().keys().into_iter().filter_map(|w| { let c = self.wcfg(&w); (c.get("side") == side).then(|| (c.get("order").f(), w)) }).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.into_iter().map(|x| x.1).collect()
    }
    /// Układ paneli po przeciągnięciu widgetów; `ons` – które mają być włączone.
    pub fn apply_layout(&self, left: &[String], right: &[String], ons: Option<&Dict>) {
        for (side, ids) in [("left", left), ("right", right)] { for (i, wid) in ids.iter().enumerate() {
            let c = self.settings.sub("widgets").sub(wid); c.set("side", side); c.set("order", i);
            if let Some(o) = ons && o.has(wid) { c.set("on", o.get(wid).truthy()); }
        } }
        self.save_settings(); self.layout_changed.emit(());
    }

    fn request(url: &str, timeout: i64) -> QNetworkRequest {
        let r = QNetworkRequest::new_Url(&QUrl::new_s(url));
        r.setAttribute(QNetworkRequestE::Attribute::RedirectPolicyAttribute, &json!(QNetworkRequestE::RedirectPolicy::NoLessSafeRedirectPolicy));
        r.setHeader(QNetworkRequestE::KnownHeaders::UserAgentHeader, &json!(UA)); r.setTransferTimeout_i(timeout); r
    }
    /// GET z wywołaniem zwrotnym; raw = true – bez czytania odpowiedzi jako JSON. Zwykły limit czasu: 12000 ms.
    pub fn http_ex(&self, url: &str, headers: &[(&str, &str)], timeout: i64, raw: bool, cb: impl Fn(HttpReply) + 'static) -> QNetworkReply {
        let req = Self::request(url, timeout); for (k, v) in headers { req.setRawHeader(k.as_bytes(), v.as_bytes()); }
        let r = self.nam.get(&req);
        r.on_finished(move || {
            let data = r.readAll(); let err = (r.error() != QNetworkReplyE::NetworkError::NoError).then(|| r.errorString());
            let status = r.attribute(QNetworkRequestE::Attribute::HttpStatusCodeAttribute).as_f64().map(|x| x as i64); r.deleteLater();
            let json = if raw { V::Null } else { let t = String::from_utf8(data.clone()).unwrap_or_else(|_| data.iter().map(|b| *b as char).collect()); json_loads(&t).unwrap_or_default() };
            cb(HttpReply { json, data, err, status });
        });
        r
    }
    /// GET, odpowiedź jako JSON, limit 12 s.
    pub fn http(&self, url: &str, cb: impl Fn(HttpReply) + 'static) -> QNetworkReply { self.http_ex(url, &[], 12000, false, cb) }

    pub fn save(&self, notify: bool) { write_json(&data_path(), self.items()); sync_touch(); if notify { self.changed.emit(()); } }
    pub fn add(&self, name: &str, url: &str, save: bool) { let url = normalize(url); self.items().push(entry(name, &url)); self.fetch_icon(&url, false); if save { self.save(true); } }

    // --- seria dni (kalendarz aktywności) ---
    pub fn bump_day(&self, n: i64, emit: bool) {
        let days = self.settings.sub("days"); let k = iso(today());
        days.set(&k, match days.get(&k) { V::Num(f) => V::Num(f + n as f64), v => V::Int(v.i() + n) });
        self.save_soon();   // dni zostają wszystkie (ok. 17 bajtów na dzień) – z nich liczą się seria, rekord i suma
        if emit { self.changed.emit(()); }
    }
    fn active_days(&self) -> Vec<(i64, V)> { self.settings.get("days").d().items().into_iter().filter(|x| x.1.f() > 0.0).filter_map(|(k, v)| Some((from_iso(&k)?, v))).collect() }
    /// (obecna seria, najdłuższa seria)
    pub fn streak(&self) -> (i64, i64) {
        let days: std::collections::BTreeSet<i64> = self.active_days().into_iter().map(|x| x.0).collect();
        let (mut d, mut cur) = (today(), 0); while days.contains(&d) { cur += 1; d -= 1; }
        let (mut best, mut run, mut prev) = (0, 0, None);
        for x in days { run = if prev == Some(x - 1) { run + 1 } else { 1 }; best = best.max(run); prev = Some(x); }
        (cur, best)
    }
    /// week, month, total – liczba dni; acts – suma aktywności.
    pub fn stats(&self) -> Dict {
        let days = self.active_days(); let t = today(); let mon = t - (t + 3).rem_euclid(7); let m = iso(t)[..7].to_owned();   // 1970-01-01 to czwartek
        let acts = if days.iter().any(|x| matches!(x.1, V::Num(_))) { V::Num(days.iter().map(|x| x.1.f()).sum()) } else { V::Int(days.iter().map(|x| x.1.i()).sum()) };
        dict! {"week" => days.iter().filter(|x| mon <= x.0 && x.0 <= t).count(), "month" => days.iter().filter(|x| iso(x.0).starts_with(&m)).count(), "total" => days.len(), "acts" => acts}
    }

    // --- pogoda (Open-Meteo; wybrane miasto, położenie urządzenia albo przybliżone z IP) ---
    fn get_json(&self, url: &str, cb: impl Fn(V) + 'static) {
        let r = self.nam.get(&Self::request(url, 8000));
        r.on_finished(move || { let d = r.readAll(); r.deleteLater(); cb(std::str::from_utf8(&d).ok().and_then(json_loads).unwrap_or_default()); });
    }
    pub fn fetch_weather(&self) {
        let c = self.settings.get("weather_city"); let me = self.clone();
        if c.truthy() {
            let reg = c.get("region");
            if let (Some(la), Some(lo), Some(n)) = (key(&c, "lat"), key(&c, "lon"), key(&c, "name")) { self.forecast(&la, &lo, n.text() + &if reg.truthy() { format!(" · {}", reg.text()) } else { String::new() }); }
            return;
        }
        let p = self.geo_place(); if p.has("lat") { let n = p.get("name").s(); *self.weather_auto.borrow_mut() = n.clone(); self.forecast(&p.get("lat"), &p.get("lon"), n); return; }   // położenie urządzenia
        self.get_json("https://ipwho.is/", bind!(me, |j| me.geo_done(&j)));
    }
    /// Miejscowość i kraj dla (zaokrąglonych) współrzędnych – Photon (OpenStreetMap).
    pub(crate) fn place_name(&self, lat: f64, lon: f64, cb: impl Fn(Dict) + 'static) {
        self.get_json(&format!("https://photon.komoot.io/reverse?lat={lat}&lon={lon}&layer=city&radius=30&limit=1"), move |j| cb(parse_place(&j, lat, lon)));
    }
    fn set_weather(&self, d: Dict) { let old = self.weather.replace(d); drop(old); }
    fn geo_done(&self, j: &V) {
        if j.get("latitude").is_null() { self.set_weather(dict! {"error" => "Nie udało się ustalić lokalizacji"}); self.weather_changed.emit(()); return; }
        let name = or(or(j.get("city"), j.get("region")), "Twoja lokalizacja").text(); *self.weather_auto.borrow_mut() = name.clone();
        if let Some(lon) = key(j, "longitude") { self.forecast(&j.get("latitude"), &lon, name); }
    }
    fn forecast(&self, lat: &V, lon: &V, name: String) {
        let me = self.clone();
        self.get_json(&format!("https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,is_day&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&wind_speed_unit=kmh", lat.text(), lon.text()),
            bind!(me, |j| { me.set_weather(parse_forecast(&j, &name).unwrap_or_else(|| dict! {"error" => "Brak danych pogodowych"})); me.weather_ts.set(now()); me.weather_changed.emit(()); }));
    }
    /// Szuka miejscowości (do 10); cb(lista) – każda z województwem/regionem, powiatem, krajem i współrzędnymi,
    /// żeby dało się rozróżnić miejscowości o tej samej nazwie (np. dwa Olsztyny).
    /// None – nie udało się połączyć.
    pub fn find_cities(&self, query: &str, cb: impl Fn(Option<Vec<Dict>>) + 'static) {
        let q = String::from_utf8_lossy(&QUrl::toPercentEncoding(query)).into_owned();
        self.get_json(&format!("https://geocoding-api.open-meteo.com/v1/search?name={q}&count=10&language={}&format=json", language()), move |j| cb((!j.is_null()).then(|| city_results(&j))));
    }
    /// Pogoda dla położenia urządzenia, a bez zgody na nie – dla przybliżonego miejsca z adresu IP – odświeża się sama po zmianie miejsca.
    pub fn auto_city(&self) { self.settings.pop("weather_city"); self.save_settings(); if self.geo_on() { let me = self.clone(); self.locate(move |r| if r != Located::Ok { me.fetch_weather(); }); } else { self.fetch_weather(); } }
    pub fn set_city(&self, c: &Dict) {
        self.settings.set("weather_city", dict! {"name" => c.get("name"), "region" => if c.has("region") { c.get("region") } else { "".into() }, "lat" => c.get("lat"), "lon" => c.get("lon")});
        self.save_settings(); self.fetch_weather();
    }

    pub fn add_recent(&self, name: &str, url: &str) {
        self.bump_day(1, false); year_log().page(url);
        let without = |l: List| l.iter().filter(|r| r.get("url") != url).collect::<List>();
        let r = without(self.recent()); r.insert(0, entry(name, url)); r.truncate(8); self.set_recent(r.clone()); write_json(&recent_path(), r);
        // ile razy otwarta – podpowiedzi stawiają wyżej strony używane często; odświeżenie w tej samej minucie się nie liczy
        let was = self.history().iter().find(|r| r.get("url") == url).unwrap_or_default(); let n = was.get("n").i().max(!was.is_null() as i64) + (now() - was.get("t").f() > 60.0) as i64;
        let h = without(self.history());   // pełna historia (podpowiedzi, Ctrl+H; max 1000)
        let e = entry(name, url); e.set("t", now() as i64); e.set("n", n.max(1)); h.insert(0, e); h.truncate(1000); self.set_history(h);
        self.hist_dirty.set(true); self.save_soon(); self.fetch_icon(url, false); self.changed.emit(());
    }

    // --- favicony ---
    pub fn fetch_icon(&self, url: &str, force: bool) {
        let host = QUrl::new_s(url).host(); if host.is_empty() || (!force && icon_path(url).exists()) { return; }
        self.try_icons(vec![format!("https://{host}/favicon.ico"), format!("https://icons.duckduckgo.com/ip3/{host}.ico")], url.into());
    }
    fn try_icons(&self, urls: Vec<String>, page: String) {
        let Some(u) = urls.first() else { return }; let me = self.clone(); let r = self.nam.get(&Self::request(u, 8000));
        r.on_finished(bind!(me, | | {
            let pm = QPixmap::new(); let ok = r.error() == QNetworkReplyE::NetworkError::NoError && pm.loadFromData(&r.readAll()) && pm.width() >= 16; r.deleteLater();
            if ok { let _ = fs::create_dir(icons_dir()); pm.save_s_s(&icon_path(&page).to_string_lossy(), "PNG"); icon_saved(); me.changed.emit(()); } else { me.try_icons(urls[1..].to_vec(), page.clone()); }
        }));
    }

    // --- fonty (Inter + Playfair Display) ---
    pub fn ensure_fonts(&self) {
        if fs::create_dir(font_dir()).is_err() && !font_dir().is_dir() { return; }
        for (name, url) in txt::FONT_URLS().d().items() {
            let path = font_dir().join(&*name); if path.exists() { continue; }
            let me = self.clone(); let r = self.nam.get(&Self::request(&url.s(), 40000));
            r.on_finished(bind!(me, | | {
                let data = if r.error() == QNetworkReplyE::NetworkError::NoError { r.readAll() } else { vec![] }; r.deleteLater();
                if data.len() <= 50000 || fs::write(&path, &data).is_err() { return; }
                if QFontDatabase::addApplicationFont(&path.to_string_lossy()) < 0 { let _ = fs::remove_file(&path); return; }
                if let Some(f) = hooks(|h| h.full_style.borrow().clone()) { let s = f(); QApplication(QCoreApplication::instance().0).setStyleSheet(&s); }
                me.changed.emit(());
            }));
        }
    }
}
impl Default for Store { fn default() -> Self { Store::new() } }

/// Odpowiedź Open-Meteo → dane widgetu pogody; None – brak któregoś pola.
pub fn parse_forecast(j: &V, name: &str) -> Option<Dict> {
    let (c, d) = (key(j, "current")?, key(j, "daily")?); let first = |k: &str| idx(&key(&d, k)?, 0);
    let time = key(&d, "time")?; let n = time.list()?.len().min(6) as i64; let daily = List::new();
    let out = dict! {"city" => name, "temp" => key(&c, "temperature_2m")?, "feels" => key(&c, "apparent_temperature")?, "hum" => key(&c, "relative_humidity_2m")?, "code" => key(&c, "weather_code")?,
        "wind" => key(&c, "wind_speed_10m")?, "day" => key(&c, "is_day").unwrap_or(V::Int(1)), "max" => first("temperature_2m_max")?, "min" => first("temperature_2m_min")?};
    for i in 1..n { let g = |k: &str| idx(&key(&d, k)?, i); daily.push(list![idx(&time, i)?, g("weather_code")?, g("temperature_2m_min")?, g("temperature_2m_max")?]); }
    out.set("daily", daily); Some(out)
}
/// Czy plik ma jedno z rozszerzeń (na Windows bez względu na wielkość liter, jak `glob`).
pub fn has_ext(p: &Path, exts: &[&str]) -> bool { let e = p.extension().unwrap_or_default().to_string_lossy().into_owned(); exts.iter().any(|x| if cfg!(windows) { x.eq_ignore_ascii_case(&e) } else { *x == e }) }
/// Pobrane wcześniej czcionki (przed utworzeniem okien).
pub fn load_local_fonts() { for f in fs::read_dir(font_dir()).into_iter().flatten().flatten() { if has_ext(&f.path(), &["ttf", "otf"]) { QFontDatabase::addApplicationFont(&f.path().to_string_lossy()); } } }
