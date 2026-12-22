//! `SyncManager`: synchronizacja przez folder w chmurze – timery i obserwator folderu. Dane i scalanie: `luna_secure::Sync`.
use crate::hooks::*;
use luna_base::{set_current_engine, txt, Store};
use luna_core::{qt::*, *};
use luna_secure::{Sync, SyncData};
use std::{cell::{Cell, RefCell}, rc::Rc};

struct Host(Store);
fn hook<A: ?Sized>(pick: impl Fn(&Hooks) -> &RefCell<Option<Rc<A>>>) -> Option<Rc<A>> { services_hooks(|h| pick(h).borrow().clone()) }
impl SyncData for Host {
    fn settings(&self) -> Dict { self.0.settings.clone() }
    fn tiles(&self) -> List { self.0.items() }
    fn set_tiles(&self, l: List) { self.0.set_items(l); self.0.save(true); }
    fn highlights(&self) -> Dict { hook(|h| &h.highlights).map(|f| f()).unwrap_or_default() }
    fn set_highlights(&self, d: Dict) { if let Some(f) = hook(|h| &h.set_highlights) { f(d) } }
    fn readlater(&self) -> List { hook(|h| &h.readlater).map(|f| f()).unwrap_or_default() }
    fn set_readlater(&self, l: List) { if let Some(f) = hook(|h| &h.set_readlater) { f(l) } }
    fn tabs(&self) -> List { open_tabs() }
    fn save_quiet(&self) { self.0.save_quiet() }
    fn settings_merged(&self) {
        let st = &self.0;
        if let Some(ws) = st.settings.get("workspaces").list() {   // przestrzeń z otwartymi kartami nie może zniknąć z listy
            for x in windows().iter().flat_map(|w| w.used_workspaces()) { if !x.is_empty() && !ws.has_str(&x) { ws.push(x); } }
        }
        let e = st.settings.get("engine").s(); if txt::ENGINES().d().has(&e) { set_current_engine(&e); }
        st.save_settings(); st.features_changed.emit(()); st.changed.emit(());
    }
}
/// Otwarte karty nieprywatnych okien `[{url, title}]`, najwyżej 100.
pub(crate) fn open_tabs() -> List {
    windows().iter().filter(|w| !w.is_private()).flat_map(|w| w.session_tabs().iter()).filter(|d| d.get("url").truthy())
        .map(|d| V::from(dict! {"url" => d.get("url"), "title" => if d.d().has("title") { d.get("title") } else { "".into() }})).take(100).collect()
}

class! {
    /// Każdy komputer zapisuje własny zaszyfrowany plik w folderze synchronizowanym z chmurą, a czyta pliki pozostałych.
    pub struct SyncManager(QObject) { pub sync: Rc<Sync>, t: QTimer, watcher: Cell<QFileSystemWatcher> }
}
impl SyncManager {
    fn new(store: &Store) -> SyncManager {
        let o = QObject::new_Object(QCoreApplication::instance()); let t = QTimer::new_Object(o); t.setSingleShot(true);
        let me = SyncManager::make(o, Sync::new(Rc::new(Host(store.clone()))), t, Cell::new(QFileSystemWatcher::null())); t.on_timeout(bind!(me, | | me.sync.write())); me
    }
    /// Zaczyna obserwować folder i od razu czyta pliki innych komputerów. Wyłączona synchronizacja – nic nie robi.
    pub fn start(&self) {
        if !self.sync.enabled() { return; }
        let dir = self.sync.folder(); let _ = std::fs::create_dir_all(&dir); let dir = dir.to_string_lossy().into_owned();
        if self.watcher.get().is_null() {
            let (w, me) = (QFileSystemWatcher::new_Object(self.w), self.clone()); self.watcher.set(w);
            w.on_directoryChanged(bind!(me, |_d| { let me = me.clone(); single_shot(1500, bind!(me, | | me.sync.read_all())); }));
        }
        let w = self.watcher.get(); if !w.directories().contains(&dir) { w.addPath(&dir); }
        self.sync.read_all(); self.touch(5000);
    }
    /// Zaplanuj zapis za `ms` milisekund ciszy.
    pub fn touch(&self, ms: i64) { if self.sync.enabled() && !self.sync.applying() { self.t.start_i(ms); } }
}
thread_local! { static SYNC: RefCell<Option<SyncManager>> = const { RefCell::new(None) }; }
/// `SYNC[0]`, jeśli już powstał.
pub fn sync_opt() -> Option<SyncManager> { SYNC.with(|s| s.borrow().clone()) }
/// `SYNC[0]`, tworzony przy pierwszym użyciu.
pub fn sync_manager(store: &Store) -> SyncManager { if let Some(s) = sync_opt() { return s; } let m = SyncManager::new(store); SYNC.with(|s| *s.borrow_mut() = Some(m.clone())); m }
