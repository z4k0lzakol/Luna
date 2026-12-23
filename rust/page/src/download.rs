//! Pobieranie plików ze wszystkich profili (także kontenerów i okien prywatnych) do folderu Pobrane.
use crate::*;
use luna_base::{data_file, focus_active, paths, resolve};
use luna_core::{qt::*, *};
use luna_ui::{Pt, cap_pen, clear_pixmap, col, pen, pf, rf, round_pen};
use std::{cell::RefCell, collections::HashMap, time::Instant, path::{Path, PathBuf}, rc::Rc};
use QWebEngineDownloadRequestE::DownloadState as Ds;

class! {
    pub struct DownloadManager(QObject) {
        /// Zaczęte pobieranie (nazwa pliku).
        pub started: Signal<String>, pub changed: Signal,
        /// Pobieranie skończone.
        pub finished: Signal<QWebEngineDownloadRequest>,
        items: RefCell<Vec<QWebEngineDownloadRequest>>, folder: RefCell<Option<String>>,
        /// Prędkość każdego pliku: (chwila pomiaru, bajty, wygładzone bajty/s).
        rates: RefCell<HashMap<usize, (Instant, i64, f64)>>,
    }
}
thread_local! { static DOWNLOADS: RefCell<W<DownloadManager>> = RefCell::new(W::none()); }
/// `DOWNLOADS[0]`
pub fn downloads() -> Option<DownloadManager> { DOWNLOADS.with(|d| d.borrow().up()) }
impl DownloadManager {
    /// `DOWNLOADS.append(DownloadManager())` – przed pierwszym profilem (`luna_base::Hooks::downloads`); żyje tak długo jak program.
    pub fn install() -> DownloadManager {
        if let Some(d) = downloads() { return d; }
        let me = DownloadManager::make(QObject::new_Object(app()), Signal::new(), Signal::new(), Signal::new(), RefCell::default(), RefCell::new(None), RefCell::default()); DOWNLOADS.with(|d| *d.borrow_mut() = me.weak()); me
    }
    /// Najnowsze na początku, do 50; usunięte przez silnik są pomijane.
    pub fn items(&self) -> Vec<QWebEngineDownloadRequest> { self.items.borrow().iter().copied().filter(|r| living(r.0)).collect() }
    /// Zmienia listę (usunięcie wpisu, wyczyszczenie).
    pub fn retain(&self, f: impl Fn(&QWebEngineDownloadRequest) -> bool) { let v: Vec<_> = self.items().into_iter().filter(|r| f(r)).collect(); *self.items.borrow_mut() = v; }
    pub fn folder(&self) -> String { if let Some(f) = self.folder.borrow().clone() { return f; } let d = downloads_dir(); if d.is_empty() { paths().home.to_string_lossy().into_owned() } else { d } }
    /// Inny folder niż systemowe Pobrane (None – systemowy).
    pub fn set_folder(&self, f: Option<&str>) { *self.folder.borrow_mut() = f.map(str::to_owned); }
    pub fn on_request(&self, r: &QWebEngineDownloadRequest) {
        let r = *r;
        if r.isSavePageDownload() && resolve(Path::new(&r.downloadDirectory())) == resolve(&data_file(".luna_offline")) { if r.state() == Ds::DownloadRequested { r.accept(); } return; }   // kopia offline „Do przeczytania” – zapis do własnego folderu, bez listy pobranych
        if r.state() != Ds::DownloadRequested { return; }
        r.setDownloadDirectory(&self.folder()); self.free_name(&r); let me = self.clone();
        self.rates.borrow_mut().insert(r.0 as usize, (Instant::now(), 0, 0.0)); r.on_receivedBytesChanged(bind!(me, | | { me.measure(&r); me.changed.emit(()); }));
        r.on_stateChanged(bind!(me, |s| { me.changed.emit(()); if s == Ds::DownloadCompleted { if let Some(f) = page_hooks(|h| h.notify_phones.borrow().clone()) { f("Pobieranie skończone", &r.downloadFileName(), "download"); } me.done(&r); } }));
        r.accept(); { let mut l = self.items.borrow_mut(); l.insert(0, r); l.truncate(50); } self.started.emit(r.downloadFileName()); self.changed.emit(());
    }
    /// Pomiar co najmniej co pół sekundy, wygładzony – żeby „zostało” nie skakało.
    fn measure(&self, r: &QWebEngineDownloadRequest) {
        let mut m = self.rates.borrow_mut(); let Some((t, b, v)) = m.get_mut(&(r.0 as usize)) else { return }; let dt = t.elapsed().as_secs_f64(); if dt < 0.5 { return; }
        let got = r.receivedBytes(); let now = (got - *b).max(0) as f64 / dt; *v = if *v > 0.0 { *v * 0.7 + now * 0.3 } else { now }; *t = Instant::now(); *b = got;
    }
    /// Bajty na sekundę; 0 – jeszcze nieznana, plik nie jest pobierany albo od kilku sekund nic nie przychodzi.
    pub fn speed(&self, r: &QWebEngineDownloadRequest) -> f64 { if r.state() != Ds::DownloadInProgress { return 0.0; } self.rates.borrow().get(&(r.0 as usize)).filter(|x| x.0.elapsed().as_secs() < 4).map_or(0.0, |x| x.2) }
    /// Dwa pliki o tej samej nazwie pobierane naraz nie mogą pisać do jednego pliku → „raport (1).pdf”.
    fn free_name(&self, r: &QWebEngineDownloadRequest) {
        let busy: Vec<String> = self.items().iter().filter(|x| [Ds::DownloadRequested, Ds::DownloadInProgress].contains(&x.state())).map(|x| self.path(x).to_lowercase()).collect();
        let p = self.path(r); if !busy.contains(&p.to_lowercase()) { return; }   // plik, który już leży na dysku, Chromium numeruje sam
        if let Some(n) = free_name(Path::new(&p), |q| busy.contains(&q.to_string_lossy().to_lowercase()) || q.exists()) { r.setDownloadFileName(&n); }
    }
    pub fn path(&self, r: &QWebEngineDownloadRequest) -> String { Path::new(&r.downloadDirectory()).join(r.downloadFileName()).components().collect::<PathBuf>().to_string_lossy().into_owned() }
    fn done(&self, r: &QWebEngineDownloadRequest) {
        self.finished.emit(*r);
        // Luna w tle (inny program na wierzchu): dymek systemu; kliknięcie pokazuje plik w folderze
        if QApplication::activeWindow().is_null() && !focus_active() { let p = self.path(r); SiteNotifications::toast("Pobieranie zakończone", &r.downloadFileName(), Some(Rc::new(move || show_in_folder(&p)))); }
    }
}
/// Pierwsza wolna nazwa „nazwa (n).roz” obok `p`; `.tar.gz` liczy się jako jedno rozszerzenie.
pub fn free_name(p: &Path, taken: impl Fn(&Path) -> bool) -> Option<String> {
    let name = p.file_name()?.to_string_lossy().into_owned(); let core = name.trim_start_matches('.'); let suf: Vec<&str> = core.split('.').skip(1).collect();
    let k = if name.to_lowercase().ends_with(".tar.gz") { 2 } else { 1 }.min(suf.len()); let ext: usize = suf[suf.len() - k..].iter().map(|s| s.len() + 1).sum(); let (base, ext) = name.split_at(name.len() - ext);
    (1..).map(|n| format!("{base} ({n}){ext}")).find(|q| !taken(&p.with_file_name(q)))
}
/// Eksplorator z zaznaczonym plikiem (funkcja powłoki Windows – bez uruchamiania osobnego programu).
pub fn show_in_folder(path: &str) {
    let p = Path::new(path); let there = p.exists();
    #[cfg(windows)] if there {
        use windows::{Win32::UI::Shell::{ILCreateFromPathW, ILFree, SHOpenFolderAndSelectItems}, core::HSTRING};
        let full: PathBuf = p.components().collect();
        unsafe { let id = ILCreateFromPathW(&HSTRING::from(full.as_os_str())); if !id.is_null() { let ok = SHOpenFolderAndSelectItems(id, None, 0).is_ok(); ILFree(Some(id)); if ok { return; } } }
    }
    let t = if there { p.parent().unwrap_or(p) } else { p }; QDesktopServices::openUrl(&QUrl::fromLocalFile(&t.to_string_lossy()));
}
/// Ikona pobierania: strzałka + pierścień postępu (frac 0..1); po zakończeniu – pełny pierścień i kropka.
pub fn download_icon(frac: Option<f64>, done: bool) -> QIcon {
    let pm = clear_pixmap(44, 44); let p = Pt::aa(&pm); p.setPen_Pen(&round_pen(&col("#c9c9c9"), 3.0));
    p.drawLine_i_i_i_i(22, 12, 22, 27); let g = QPolygonF::new(); for (x, y) in [(16.0, 21.0), (22.0, 27.0), (28.0, 21.0)] { g.append(&pf(x, y)); } p.drawPolyline(&g); p.drawLine_i_i_i_i(15, 32, 29, 32);
    if frac.is_some() || done {
        let r = rf(5.0, 5.0, 34.0, 34.0); p.setPen_Pen(&pen(&col("#2e2e2e"), 3.0)); p.drawEllipse(&r); p.setPen_Pen(&cap_pen(&col("#ffffff"), 3.0, Qt::PenStyle::SolidLine));
        p.drawArc(&r, 90 * 16, -((360.0 * 16.0 * if done { 1.0 } else { frac.unwrap_or(0.0).clamp(0.03, 1.0) }) as i64));
    }
    drop(p); QIcon::new_Pixmap(&pm)
}
