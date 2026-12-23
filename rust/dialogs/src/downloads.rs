//! Lista pobranych plików: postęp, otwarcie pliku lub folderu, anulowanie.
use crate::hooks::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::Cell, path::Path, rc::Rc};
use QWebEngineDownloadRequestE::DownloadState::{DownloadCancelled, DownloadCompleted, DownloadInProgress, DownloadInterrupted};

class! { pub struct DownloadsDialog(QDialog) { pub d: LunaDialog, pub list: QListWidget, /** Otwórz, pokaż w folderze, anuluj. */ pub buttons: Cell<[QPushButton; 3]>, icons: QFileIconProvider } }
fn items() -> Vec<DownloadInfo> { downloads().map(|d| d.items()).unwrap_or_default() }
impl DownloadsDialog {
    pub fn new(b: &Br) -> DownloadsDialog {
        let d = LunaDialog::new(b.window(), "Pobrane pliki", "download", DlgOpts { size: (620, 480), ..DlgOpts::default() }); d.body.addWidget(path_label("Folder: ", &download_dir())); let list = row_list(false);
        let me = DownloadsDialog::make(d.w, d.clone(), list, Cell::new([QPushButton::null(); 3]), QFileIconProvider::new());
        list.on_itemDoubleClicked(bind!(me, |_i| me.open_file())); list.on_currentRowChanged(bind!(me, |_r| me.update_buttons())); d.panel(&list, "download", "Brak pobranych plików", "Pliki pobrane w tej sesji pojawią się tutaj.");
        let v = d.footer(vec![primary("Otwórz plik", bind!(me, | | me.open_file())), btn("Pokaż w folderze", bind!(me, | | me.open_folder())), btn("Anuluj pobieranie", bind!(me, | | me.cancel()))], vec![btn("Otwórz folder Pobrane", || open_path(&download_dir()))]);
        me.buttons.set([v[0], v[1], v[2]]); if let Some(m) = downloads() { let (t, more) = (QTimer::new_Object(&d.w), Rc::new(Cell::new(false))); let mo = more.clone();   // postęp najwyżej 3× na sekundę; co sekundę także bez nowych danych (zanik połączenia)
            let n = Cell::new(0); t.on_timeout(bind!(me, | | { n.set(n.get() + 1); if mo.replace(false) || n.get() % 3 == 0 && items().iter().any(|r| r.state == DownloadInProgress) { me.fill(); } })); t.start_i(330);
            let last = Cell::new(String::new()); let id = m.changed().connect(d.w, bind!(me, |_x| { let k = items().iter().map(|r| format!("{}{};", r.path, r.state)).collect::<String>(); if last.replace(k.clone()) == k { more.set(true) } else { me.fill() } })); d.w.on_finished(move |_| m.changed().disconnect(id)); } me.fill(); me
    }
    pub fn fill(&self) {
        let cur = self.list.currentRow(); self.list.clear(); let all = items();
        for r in &all {
            let (tot, got, mut prog) = (r.total, r.received, None);
            let (info, side) = if r.state == DownloadInProgress {
                prog = Some(if tot > 0 { got as f64 / tot as f64 } else { 0.0 }); 
                (download_text(got, tot, r.speed), if tot > 0 { format!("{}%", got * 100 / tot) } else { String::new() })
            } else {
                ([(DownloadCompleted, "Gotowe"), (DownloadCancelled, "Anulowane"), (DownloadInterrupted, "Przerwane")].iter().find(|x| x.0 == r.state).map_or("", |x| x.1).to_owned(), if r.state == DownloadCompleted { human_size(if tot != 0 { tot } else { got } as f64) } else { String::new() })
            };
            let icon = if r.state == DownloadCompleted && Path::new(&r.path).exists() { self.icons.icon_FileInfo(&QFileInfo::new_s(&r.path)) } else { glyph("download") };
            let it = row_item(&r.name, Row { sub: &info, side: &side, icon: Some(icon), tip: &r.path, ..Row::default() }); if let Some(p) = prog { it.setData(luna_base::txt::ROW_PROG, &p.into()); }
            if [DownloadCancelled, DownloadInterrupted].contains(&r.state) { it.setForeground(&brush("#8c8c8c")); } self.list.addItem(it);
        }
        self.d.show_empty(all.is_empty(), None); if !all.is_empty() { self.list.setCurrentRow(cur.min(all.len() as i64 - 1).max(0)); } self.update_buttons();
    }
    fn sel(&self) -> Option<(usize, DownloadInfo)> { let i = usize::try_from(self.list.currentRow()).ok()?; items().into_iter().nth(i).map(|r| (i, r)) }
    fn update_buttons(&self) { let s = self.sel().map(|x| x.1.state); let [open, _, cancel] = self.buttons.get(); open.setEnabled(s == Some(DownloadCompleted)); cancel.setEnabled(s == Some(DownloadInProgress)); }
    fn open_file(&self) { if let Some((_, r)) = self.sel().filter(|x| x.1.state == DownloadCompleted) { open_path(&r.path); } }
    fn open_folder(&self) { match self.sel() { Some((_, r)) => show_in_folder(&r.path), None => open_path(&download_dir()) } }
    fn cancel(&self) { if let (Some((i, _)), Some(m)) = (self.sel().filter(|x| x.1.state == DownloadInProgress), downloads()) { m.cancel(i); } }
}
