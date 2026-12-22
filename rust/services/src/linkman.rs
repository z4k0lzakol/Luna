//! `LinkManager`: połączone urządzenia – start i stop, odbieranie (wątki sieci → wątek okna), synchronizacja w sieci domowej, wysyłanie.
//! Sieć i szyfrowanie: `luna_secure::link`, protokół: POLACZENIE_URZADZEN.md.
use crate::{hooks::*, syncman::*};
use luna_base::{data_file, odm, Store};
use luna_core::{qt::*, *};
use luna_secure::{link::{self, FileMeta, Handler, Link, LinkError, Nearby, Options, Peer, Target}, link_cfg, link_default_name, link_feature, link_features, link_paired_text, link_remote_js, mark_downloaded, util::now_i};
use luna_ui::{glyph, human_size};
use std::{any::Any, cell::{Cell, RefCell}, collections::{HashMap, HashSet}, path::{Path, PathBuf}, rc::Rc, sync::{Arc, Mutex, MutexGuard, atomic::{AtomicBool, Ordering::SeqCst}, mpsc::{Receiver, RecvTimeoutError, channel}}, thread, time::{Duration, Instant}};

// --- wątki sieci ↔ wątek okna ---
static CLOSING: AtomicBool = AtomicBool::new(false);
/// Program się zamyka: wątki czekające na okno kończą od razu.
pub(crate) fn close() { CLOSING.store(true, SeqCst); }
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
/// Czeka na odpowiedź okna; None – minął czas, okno odrzuciło pracę albo program się zamyka.
fn wait<T>(rx: &Receiver<T>, timeout: Duration) -> Option<T> {
    let end = Instant::now() + timeout;
    while !CLOSING.load(SeqCst) {
        let left = end.saturating_duration_since(Instant::now()); if left.is_zero() { return None; }
        match rx.recv_timeout(left.min(Duration::from_millis(100))) { Ok(v) => return Some(v), Err(RecvTimeoutError::Timeout) => {} Err(_) => return None }
    }
    None
}
/// `_GuiCall`: wykonuje `f` w wątku okna i czeka na wynik. NIE wołać w wątku okna.
pub fn gui_call<T: Send + 'static>(timeout: Duration, f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    let (tx, rx) = channel(); post(move || { let _ = tx.send(f()); }); wait(&rx, timeout).ok_or_else(|| "TimeoutError".into())
}
/// `_GuiCall.later`: menedżer w wątku okna, bez czekania na wynik.
fn later(f: impl FnOnce(LinkManager) + Send + 'static) { post(move || if let Some(m) = link_opt() { f(m) }) }

type Done = Box<dyn FnOnce(Result<Box<dyn Any + Send>, String>)>;
thread_local! { static JOBS: RefCell<HashMap<u64, Done>> = RefCell::default(); static NEXT: Cell<u64> = const { Cell::new(1) }; static LINK: RefCell<Option<LinkManager>> = const { RefCell::new(None) }; }
/// `_bg`: `work` w osobnym wątku, potem w wątku okna `done(wynik)` albo `fail(opis błędu)`.
pub(crate) fn bg<T: Send + 'static>(work: impl FnOnce() -> Result<T, LinkError> + Send + 'static, done: impl FnOnce(T) + 'static, fail: impl FnOnce(String) + 'static) {
    let id = NEXT.with(|n| n.replace(n.get() + 1));
    JOBS.with(|j| j.borrow_mut().insert(id, Box::new(move |r| match r { Ok(v) => if let Ok(v) = v.downcast::<T>() { done(*v) }, Err(e) => fail(e) })));
    let end = move |r: Result<Box<dyn Any + Send>, String>| if let Some(f) = JOBS.with(|j| j.borrow_mut().remove(&id)) { f(r) };
    let ok = thread::Builder::new().name("luna-link-bg".into()).spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| Err(LinkError::Msg("Exception".into())));   // stan nie może utknąć
        post(move || end(r.map(|v| Box::new(v) as Box<dyn Any + Send>).map_err(|e| e.to_string())));
    });
    if let Err(e) = ok { end(Err(e.to_string())); }
}

/// Stan czytany przez wątki sieci (ustawienia żyją tylko w wątku okna).
#[derive(Default)]
struct Shared { on: AtomicBool, feats: Mutex<Vec<String>>, tabs: Mutex<Option<Json>>, files: Mutex<Option<PathBuf>> }
impl Shared {
    fn feat(&self, k: &str) -> bool { lock(&self.feats).iter().any(|f| f == k) }
    /// Pobrane/Luna
    fn dir(&self) -> PathBuf {
        if let Some(d) = lock(&self.files).clone() { return d; }
        let d = downloads_dir(); (if d.is_empty() { luna_base::paths().home.join("Downloads") } else { d.into() }).join("Luna")
    }
}
/// Wywołania z wątków serwera.
struct Net(Arc<Shared>);
fn sender_name(p: &Peer) -> String { if p.name.is_empty() { p.addr.clone().unwrap_or_default() } else { p.name.clone() } }
impl Handler for Net {
    fn features(&self) -> Vec<String> { lock(&self.0.feats).clone() }
    fn allowed(&self, feature: &str, _: Option<&Peer>) -> bool { self.0.on.load(SeqCst) && !CLOSING.load(SeqCst) && feature != "approve" && self.0.feat(feature) }   // komputer prosi telefon o zgodę, nie odwrotnie
    fn nearby_changed(&self) { later(|m| m.nearby_sig.emit(())) }
    fn on_paired(&self, p: &Peer) { let t = link_paired_text(p); later(move |m| { m.peers_sig.emit(()); m.say(&t, "signal", 6000); }) }
    fn on_unpaired(&self, p: &Peer) { let id = p.id.clone(); later(move |m| { m.remote_tabs.borrow_mut().retain(|x| x.0 != id); m.peers_sig.emit(()); }) }
    fn on_open(&self, p: &Peer, url: &str, _title: &str) { let (n, u) = (p.name.clone(), url.to_owned()); later(move |m| m.open(&n, &u)) }
    fn get_tabs(&self, _: &Peer) -> Json { lock(&self.0.tabs).clone().unwrap_or_else(|| json!([])) }
    fn on_clip(&self, p: &Peer, text: &str) {
        let (n, t) = (p.name.clone(), text.to_owned());
        later(move |m| { *m.clip_ignore.borrow_mut() = Some(t.clone()); QGuiApplication::clipboard().setText(&t); m.say(&format!("Schowek z urządzenia {n} – możesz wkleić (Ctrl+V)."), "copy", 6000); });
    }
    fn on_sync(&self, p: &Peer, payload: Json) -> Result<Json, String> {
        let p = p.clone(); gui_call(Duration::from_secs(60), move || link_opt().map(|m| m.exchange(&p, payload)))?.ok_or_else(|| "RuntimeError".into())
    }
    fn offer_files(&self, s: &Peer, files: &[FileMeta]) -> Vec<usize> {
        let n = files.len(); if s.paired() && self.0.feat("files_auto") { return (0..n).collect(); }
        let size: f64 = files.iter().map(|f| f.size as f64).sum();
        let names = files.iter().take(3).map(|f| f.name.as_str()).collect::<Vec<_>>().join(", ") + &if n > 3 { format!(" i {} innych", n - 3) } else { String::new() };
        let text = format!("{}{} chce wysłać {n} {} ({}): {names}", sender_name(s), if s.paired() { "" } else { " (niesparowane urządzenie)" }, odm(n as i64, "plik", "pliki", "plików"), human_size(size));
        let (tx, rx) = channel();
        later(move |_| {
            let Some(w) = front_window() else { return };   // bez okna kanał się zamyka = odmowa
            let no = tx.clone(); let yes = move || { let _ = tx.send(true); }; let no = move || { let _ = no.send(false); };
            w.notice().ask(&text, vec![("Przyjmij".into(), Some(Rc::new(yes)), true), ("Odrzuć".into(), Some(Rc::new(no)), false)], "download");
        });
        if wait(&rx, Duration::from_secs(60)) == Some(true) { (0..n).collect() } else { vec![] }
    }
    fn files_dir(&self) -> PathBuf { self.0.dir() }
    fn on_file(&self, _: &Peer, path: &Path, _: &FileMeta) { mark_downloaded(path); }
    fn on_files_done(&self, s: &Peer, paths: &[PathBuf]) {
        let (who, paths, dir) = (sender_name(s), paths.to_vec(), self.0.dir());
        later(move |_| {
            let Some(w) = front_window() else { return }; let n = paths.len(); let one = n == 1;
            let folder = paths.first().and_then(|p| p.parent()).map(Path::to_owned).unwrap_or(dir);
            let what = if one { "plik".into() } else { format!("{n} {}", odm(n as i64, "plik", "pliki", "plików")) };
            let name = if one { format!(": {}", paths[0].file_name().unwrap_or_default().to_string_lossy()) } else { String::new() };
            let open = |p: PathBuf| -> Option<Rc<dyn Fn()>> { Some(Rc::new(move || { QDesktopServices::openUrl(&QUrl::fromLocalFile(&p.to_string_lossy())); })) };
            let mut a = vec![]; if one { a.push(("Otwórz".into(), open(paths[0].clone()), true)); } a.push(("Pokaż w folderze".into(), open(folder), !one));
            w.notice().ask(&format!("Odebrano {what} od {who}{name}."), a, "download");
        });
    }
    fn on_remote(&self, _: &Peer, cmd: &str, value: &Json) { let (c, v) = (cmd.to_owned(), value.clone()); later(move |m| m.remote(&c, &V::from(v))) }
    fn on_notify(&self, p: &Peer, title: &str, body: &str, _kind: &str) { let t = format!("{}: {title}{}", p.name, if body.is_empty() { String::new() } else { format!(" – {body}") }); later(move |m| m.say(&t, "signal", 9000)) }
}

/// Postęp wysyłania plików.
#[derive(Clone, Debug, PartialEq)]
pub struct Progress { pub done: u64, pub total: u64, pub name: String, pub peer: String }
/// Odbiorca plików: sparowane urządzenie (id) albo widoczne w sieci.
#[derive(Clone)]
pub enum Dest { Peer(String), Near(Nearby) }

class! {
    /// Połączone urządzenia (`LINK[0]`); jeden na program – `link_manager(&store)`.
    pub struct LinkManager(QObject) {
        store: Store, link: RefCell<Option<Link>>, shared: Arc<Shared>,
        /// Lista urządzeń w sieci / sparowanych się zmieniła; `status`: opis błędu startu; `progress_sig`: None – koniec wysyłania.
        pub nearby_sig: Signal, pub peers_sig: Signal, pub status: Signal<String>, pub progress_sig: Signal<Option<Progress>>,
        /// id → (nazwa, czas, karty)
        remote_tabs: RefCell<Vec<(String, (String, i64, List))>>, error: RefCell<String>, clip_ignore: RefCell<Option<String>>, busy_sync: RefCell<HashSet<String>>, cancel: RefCell<Arc<AtomicBool>>,
        tt: QTimer, st: QTimer, touch_t: QTimer,
    }
}
impl LinkManager {
    fn new(store: &Store) -> LinkManager {
        let o = QObject::new_Object(QCoreApplication::instance()); let t = || QTimer::new_Object(o); let (tt, st, touch_t) = (t(), t(), t()); touch_t.setSingleShot(true);
        let me = LinkManager::make(o, store.clone(), RefCell::default(), Arc::default(), Signal::new(), Signal::new(), Signal::new(), Signal::new(), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), RefCell::default(), tt, st, touch_t);
        tt.on_timeout(bind!(me, | | me.refresh())); st.on_timeout(bind!(me, | | me.sync_all())); touch_t.on_timeout(bind!(me, | | me.sync_all()));
        QGuiApplication::clipboard().on_dataChanged(bind!(me, | | me.clip_changed()));
        me.nearby_sig.connect(o, bind!(me, |_x| if me.on() { me.touch_t.start_i(3000); }));   // urządzenie pojawiło się w sieci → synchronizacja
        // przełączniki mogą się zmienić także poza stroną ustawień (przywrócenie kopii, synchronizacja)
        store.changed.connect(o, bind!(me, |_x| me.refresh_flags())); store.features_changed.connect(o, bind!(me, |_x| me.refresh_flags()));
        *lock(&me.shared.files) = services_hooks(|h| h.test_files_dir.borrow().clone()).map(|f| f()); me.refresh_flags(); me
    }

    // --- stan ---
    pub fn available(&self) -> bool { link::available() }
    pub fn on(&self) -> bool { link_cfg(&self.store.settings).get("on").truthy() && self.available() }
    pub fn feat(&self, key: &str) -> bool { link_feature(&self.store.settings, key) }
    /// Przełącznik funkcji (strona ustawień) – działa od razu, także dla trwających połączeń.
    pub fn set_feat(&self, key: &str, on: bool) { link_cfg(&self.store.settings).sub("feat").set(key, on); self.store.save_soon(); self.refresh_flags(); if key == "tabs" { self.refresh(); } }
    fn refresh_flags(&self) { let st = &self.store.settings; self.shared.on.store(self.on(), SeqCst); let f = link_features(st); *lock(&self.shared.feats) = f; }
    /// Opis błędu startu; pusty – wszystko działa.
    pub fn error(&self) -> String { self.error.borrow().clone() }
    /// Połączenie (`lm.link`); None – jeszcze nigdy nie włączone.
    pub fn link(&self) -> Option<Link> { self.link.borrow().clone() }
    pub fn start(&self) -> bool {
        self.refresh_flags(); if !self.on() { return false; }
        if self.link().is_none() {
            let mut o = Options { name: link_default_name(), ..Options::default() }; if let Some(f) = services_hooks(|h| h.test_link.borrow().clone()) { f(&mut o); }
            let l = Link::new(data_file(".luna_polaczenie.json"), Arc::new(Net(self.shared.clone())), o); *self.link.borrow_mut() = Some(l);
        }
        if let Some(Err(e)) = self.link().map(|l| l.start()) {
            let e = format!("Nie udało się włączyć połączenia: {e}"); *self.error.borrow_mut() = e.clone(); self.status.emit(e); self.peers_sig.emit(()); return false;
        }
        self.error.borrow_mut().clear(); self.refresh(); self.tt.start_i(8000); self.st.start_i(3 * 60 * 1000);
        let me = self.clone(); single_shot(4000, bind!(me, | | me.sync_all())); self.peers_sig.emit(()); true
    }
    pub fn stop(&self) { self.tt.stop(); self.st.stop(); if let Some(l) = self.link() { l.stop(); } self.nearby_sig.emit(()); }
    pub fn set_on(&self, on: bool) { link_cfg(&self.store.settings).set("on", on); self.store.save_soon(); self.refresh_flags(); if on { self.start(); } else { self.stop(); } }
    pub fn peers(&self) -> Vec<Peer> { self.link().map(|l| l.peers()).unwrap_or_default() }
    pub fn reachable(&self, id: &str) -> bool { self.link().is_some_and(|l| l.reachable(id)) }
    fn peer_name(&self, id: &str, dom: &str) -> String { self.link().and_then(|l| l.peer(id)).map_or_else(|| dom.into(), |p| p.name) }

    // --- w wątku okna ---
    /// Komunikat w pasku powiadomień aktywnego okna.
    pub fn say(&self, text: &str, icon: &str, ms: i64) { if let Some(w) = front_window() { w.notice().info(text, ms, icon); } }
    fn open(&self, name: &str, url: &str) {
        let Some(w) = front_window() else { return };
        w.open_url_new_tab(url); w.widget().raise_(); w.widget().activateWindow(); w.notice().info(&format!("Strona z urządzenia {name}."), 4000, "signal");
    }
    fn refresh(&self) { self.refresh_flags(); let t = if self.feat("tabs") { V::from(open_tabs()).json() } else { json!([]) }; *lock(&self.shared.tabs) = Some(t); }
    fn keep_tabs(&self, id: &str, name: &str, d: &V) {
        let v = (name.to_owned(), now_i(), d.l()); let mut r = self.remote_tabs.borrow_mut(); match r.iter_mut().find(|x| x.0 == id) { Some(x) => x.1 = v, None => r.push((id.into(), v)) }
    }
    fn exchange(&self, p: &Peer, payload: Json) -> Json { let d = V::from(payload).d(); let out = sync_manager(&self.store).sync.exchange(&d); self.keep_tabs(&p.id, &p.name, &d.get("tabs")); V::from(out).json() }
    fn remote(&self, cmd: &str, value: &V) {
        let Some(w) = front_window() else { return }; if cmd == "next_tab" || cmd == "prev_tab" { w.cycle_tab(if cmd == "next_tab" { 1 } else { -1 }); return; }
        if let Some(js) = link_remote_js(cmd, value) { w.run_js(&js); }
    }
    fn clip_changed(&self) {
        let Some(l) = self.link().filter(|_| self.on() && self.feat("clip")) else { return }; let text = QGuiApplication::clipboard().text();
        if text.is_empty() || self.clip_ignore.borrow().as_deref() == Some(text.as_str()) || text.chars().count() > 1_000_000 || luna_ui::is_secret(&text) { return; }   // hasła i kody skopiowane z Luny zostają na tym komputerze
        *self.clip_ignore.borrow_mut() = Some(text.clone());
        for p in self.peers() { if self.reachable(&p.id) { let (l, t) = (l.clone(), text.clone()); bg(move || l.clip_to(&p.id, &t), |_| {}, |_| {}); } }
    }

    // --- wysyłanie (w tle) ---
    /// Otwiera adres na sparowanym urządzeniu.
    pub fn send_url(&self, id: &str, url: &str, title: &str) {
        let Some(l) = self.link() else { return }; let name = self.peer_name(id, "urządzenie"); let n2 = name.clone(); let (a, b) = (self.clone(), self.clone()); let (id, url, title) = (id.to_owned(), url.to_owned(), title.to_owned());
        bg(move || l.open_on(&id, &url, &title), move |_| a.say(&format!("Wysłano na: {name}."), "signal", 3000), move |e| b.say(&format!("Nie udało się wysłać na {n2}: {e}"), "signal", 7000));
    }
    pub fn send_files(&self, to: Dest, paths: Vec<String>) {
        let Some(l) = self.link() else { return }; let (name, target) = match &to { Dest::Near(n) => (n.name.clone(), Target::from(n)), Dest::Peer(id) => (self.peer_name(id, "urządzenie"), Target::from(id.as_str())) };
        let stop = Arc::new(AtomicBool::new(false)); *self.cancel.borrow_mut() = stop.clone(); let all = paths.len();
        self.say(&format!("Wysyłanie do: {name}… czekam, aż odbiorca przyjmie pliki."), "send", 70000);
        let (a, b, n1, n2, n3) = (self.clone(), self.clone(), name.clone(), name.clone(), name);
        bg(move || {
            let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
            l.send_files(&target, &paths, &|done, total, n| { let p = Progress { done, total, name: n.to_owned(), peer: n1.clone() }; later(move |m| m.progress_sig.emit(Some(p))); }, &|| stop.load(SeqCst) || CLOSING.load(SeqCst))
        }, move |n| { a.progress_sig.emit(None); a.say(&format!("Wysłano {n} z {all} plików do: {n2}."), "send", 6000); }, move |e| { b.progress_sig.emit(None); b.say(&format!("Nie udało się wysłać do {n3}: {e}"), "send", 8000); });
    }
    /// Przerywa trwające wysyłanie plików (`_cancel = True`).
    pub fn cancel_files(&self) { self.cancel.borrow().store(true, SeqCst); }
    /// Synchronizacja ze wszystkimi sparowanymi urządzeniami w tej sieci.
    pub fn sync_all(&self) {
        if self.link().is_none() || !self.on() || !self.feat("sync") { return; }
        for p in self.peers() { if self.reachable(&p.id) && !self.busy_sync.borrow().contains(&p.id) { self.sync_one(&p); } }
    }
    fn sync_one(&self, p: &Peer) {
        let Some(l) = self.link() else { return }; let sync = sync_manager(&self.store).sync.clone(); let out = V::from(sync.link_payload()).json();
        self.busy_sync.borrow_mut().insert(p.id.clone()); let (a, b) = (self.clone(), self.clone()); let (i1, i2, i3, name) = (p.id.clone(), p.id.clone(), p.id.clone(), p.name.clone());
        bg(move || l.sync_with(&i1, &out), move |r| {
            a.busy_sync.borrow_mut().remove(&i2); let r = V::from(r).d(); if r.is_empty() { return; }
            sync.merge_link(&r); a.keep_tabs(&i2, &name, &r.get("tabs"));
            link_cfg(&a.store.settings).sub("last_sync").set(&i2, now_i()); a.store.save_quiet(); a.peers_sig.emit(());
        }, move |_| { b.busy_sync.borrow_mut().remove(&i3); });
    }
    /// Dane się zmieniły – synchronizacja po 20 s ciszy.
    pub fn touch(&self) { if self.on() && self.link().is_some() { self.touch_t.start_i(20000); } }
    /// Powiadomienie na sparowane telefony i tablety w tej sieci (gdy włączone „Wysyłaj powiadomienia na telefon”).
    pub fn notify_phones(&self, title: &str, body: &str, kind: &str) {
        let Some(l) = self.link().filter(|_| self.on() && self.feat("notify_send")) else { return };
        for p in self.peers() {
            if (p.kind == "phone" || p.kind == "tablet") && self.reachable(&p.id) { let (l, t, b, k) = (l.clone(), title.to_owned(), body.to_owned(), kind.to_owned()); bg(move || l.notify(&p.id, &t, &b, &k), |_| {}, |_| {}); }
        }
    }
    /// `[(nazwa, czas, [karty])]` z urządzeń połączonych przez sieć, od najnowszych.
    pub fn other_tabs(&self) -> Vec<(String, i64, List)> { let mut v: Vec<_> = self.remote_tabs.borrow().iter().map(|x| x.1.clone()).collect(); v.sort_by_key(|x| std::cmp::Reverse(x.1)); v }
}
/// `link_manager()`: menedżer, jeśli już powstał.
pub fn link_opt() -> Option<LinkManager> { LINK.with(|l| l.borrow().clone()) }
/// `link_manager(store)`: tworzony przy pierwszym użyciu.
pub fn link_manager(store: &Store) -> LinkManager { if let Some(l) = link_opt() { return l; } let m = LinkManager::new(store); LINK.with(|l| *l.borrow_mut() = Some(m.clone())); m }

/// Podmenu „Wyślij na urządzenie” (karta, link) – sparowane urządzenia; szare, gdy poza siecią.
pub fn send_to_device_menu(menu: &QMenu, url: &str, title: &str) {
    let Some(lm) = link_opt().filter(|l| l.on()) else { return }; let peers = lm.peers(); if peers.is_empty() { return; }
    let sm = menu.addMenu_Icon_s(&glyph("signal"), "Wyślij na urządzenie");
    for p in peers {
        let near = lm.reachable(&p.id); let a = sm.addAction(&format!("{}{}", p.name, if near { "" } else { "  (poza siecią)" }));
        a.setEnabled(near || p.addr.is_some()); let (lm, url, title) = (lm.clone(), url.to_owned(), title.to_owned()); a.on_triggered(bind!(lm, |_c| lm.send_url(&p.id, &url, &title)));
    }
}
