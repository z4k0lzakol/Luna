//! „Do przeczytania”: lista stron odłożonych na później i jej okno.
use crate::{ext::Br, *};
use luna_base::{data_file, frozen_data, good_rows, host_of, json_dumps, load_json, local_parts, now, sync_touch, text_bytes, write_file};
use luna_core::{qt::*, *};
use luna_home::home_hooks;
use luna_page::WebView;
use luna_secure::util::random;
use luna_ui::*;
use std::{cell::{OnceCell, RefCell}, path::PathBuf, rc::Rc, time::{Duration, UNIX_EPOCH}};
use Qt::ItemDataRole::UserRole;

/// Strony odłożone na później: [{id, url, title, t, read}], najnowsze pierwsze; kopie offline w `.luna_offline`.
pub struct ReadLater { items: RefCell<List>, pub changed: Signal }
thread_local! { static ONE: OnceCell<Rc<ReadLater>> = const { OnceCell::new() }; }
impl ReadLater {
    pub fn get() -> Rc<ReadLater> { ONE.with(|o| o.get_or_init(|| Rc::new(ReadLater { items: RefCell::new(good_rows(&load_json(&data_file(".luna_do_przeczytania.json"), List::new(), true).l(), &["title", "id"])), changed: Signal::new() })).clone()) }
    /// Podłącza listę do palety poleceń (`home_hooks.read_later`). Wołać raz, przy starcie programu.
    pub fn install() { home_hooks(|h| *h.read_later.borrow_mut() = Some(Rc::new(|| ReadLater::get().items()))); }
    pub fn items(&self) -> List { self.items.borrow().clone() }
    /// Podmienia całą listę (dane z synchronizacji albo kopii zapasowej); zapis osobno.
    pub fn set_items(&self, l: List) { let old = self.items.replace(l); drop(old); }
    pub fn save(&self) {
        if frozen_data() { return; }
        let (f, tmp) = (data_file(".luna_do_przeczytania.json"), data_file(".luna_do_przeczytania.tmp")); let _ = write_file(&f, text_bytes(&json_dumps(&self.items().into(), None)).as_bytes(), &tmp);
        self.changed.emit(()); sync_touch();
    }
    pub fn find(&self, url: &str) -> Option<Dict> { self.items().iter().find(|x| x.get("url") == url).map(|x| x.d()) }
    pub fn offline_path(&self, it: &Dict) -> PathBuf { data_file(".luna_offline").join(format!("{}.mhtml", it.get("id").text())) }
    /// Dodaje stronę widoku i zapisuje jej kopię offline. Zwraca wpis.
    pub fn add(&self, web: &WebView) -> Dict {
        let url = web.w.url().toString_UrlFormattingOption(QUrlE::UrlFormattingOption::RemoveFragment);
        let it = match self.find(&url) { Some(it) => { it.set("read", false); it } None => {
            let id: String = random::<6>().iter().map(|b| format!("{b:02x}")).collect(); let t = web.w.title(); let t = if t.is_empty() { host_of(&url) } else { t };
            let it = dict! {"id" => id, "url" => url, "title" => t.chars().take(200).collect::<String>(), "t" => now() as i64, "read" => false}; self.items().insert(0, it.clone()); it
        } };
        let _ = std::fs::create_dir(data_file(".luna_offline"));
        web.page.w.save_s_SavePageFormat(&self.offline_path(&it).to_string_lossy(), QWebEngineDownloadRequestE::SavePageFormat::MimeHtmlSaveFormat); self.save(); it
    }
    pub fn set_read(&self, it: &Dict, read: bool) { it.set("read", read); self.save(); }
    pub fn remove(&self, it: &Dict) { let id = it.get("id"); self.set_items(self.items().iter().filter(|x| x.get("id") != id).collect()); let _ = std::fs::remove_file(self.offline_path(it)); self.save(); }
    pub fn unread(&self) -> Vec<Dict> { self.items().iter().filter(|x| !x.get("read").truthy()).map(|x| x.d()).collect() }
}

class! {
    /// Lista „Do przeczytania”: otwórz (online albo kopię offline), oznacz jako przeczytane, usuń.
    pub struct ReadLaterDialog(QDialog) { pub dlg: LunaDialog, br: Br, pub list: QListWidget, /** Otwórz, Otwórz offline, Oznacz…, Usuń. */ btns: OnceCell<Vec<QPushButton>> }
}
impl ReadLaterDialog {
    pub fn new(browser: Rc<dyn TabBrowser>) -> ReadLaterDialog {
        let dlg = LunaDialog::new(browser.window(), "Do przeczytania", "book", DlgOpts { size: (700, 560), subtitle: "Strony odłożone na później. Kopia offline (tekst i obrazki, bez skryptów strony) otwiera się bez internetu, np. w podróży.", ..DlgOpts::default() });
        let list = row_list(false); let me = ReadLaterDialog::make(dlg.w, dlg.clone(), Br::new(browser, &dlg.w), list, OnceCell::new());
        list.on_itemDoubleClicked(bind!(me, |_i| me.open_sel(false))); list.on_currentItemChanged(bind!(me, |_a, _b| me.update_buttons()));
        dlg.panel(&list, "book", "Lista jest pusta", "Dodaj stronę skrótem Ctrl+Shift+O albo z menu: Do przeczytania → Dodaj tę stronę.");
        let b = dlg.footer(vec![primary("Otwórz", bind!(me, | | me.open_sel(false))), btn("Otwórz offline", bind!(me, | | me.open_sel(true))), btn("Oznacz jako przeczytane", bind!(me, | | me.toggle_read()))], vec![btn("Usuń", bind!(me, | | me.remove_sel()))]);
        let _ = me.btns.set(b); me.fill(); me
    }
    pub fn buttons(&self) -> &[QPushButton] { self.btns.get().map_or(&[], |b| b) }
    pub fn fill(&self) {
        let rl = ReadLater::get(); self.list.clear(); let mut last = ""; let mut items: Vec<Dict> = rl.items().iter().map(|x| x.d()).collect();
        items.sort_by(|a, b| (a.get("read").truthy(), -a.get("t").f()).partial_cmp(&(b.get("read").truthy(), -b.get("t").f())).unwrap_or(std::cmp::Ordering::Equal));
        for it in &items {
            let read = it.get("read").truthy(); let grp = if read { "Przeczytane" } else { "Do przeczytania" }; if grp != last { self.list.addItem(head_item(grp)); last = grp; }
            let p = local_parts(UNIX_EPOCH + Duration::from_secs_f64(it.get("t").f().clamp(0.0, 1e11))); let when = format!("{:02}.{:02} {:02}:{:02}", p[2], p[1], p[3], p[4]);
            let (title, url) = (it.get("title").s(), it.get("url").s()); let sub = host_of(&url) + if rl.offline_path(it).exists() { "  ·  kopia offline" } else { "" };
            let li = row_item(&title, Row { sub: &sub, side: &when, icon: Some(mini_icon(&title, &url)), data: it.get("id"), tip: &url, ..Row::default() });
            if read { li.setForeground(&brush("#9a9a9a")); } else { let f = li.font(); f.setBold(true); li.setFont(&f); }
            self.list.addItem(li);
        }
        self.dlg.show_empty(items.is_empty(), None); if !items.is_empty() && self.list.count() > 1 { self.list.setCurrentRow(1); } self.update_buttons();
    }
    fn update_buttons(&self) {
        let [open, off, read, rm] = self.buttons() else { return }; let it = self.sel(); let ok = it.is_some(); for b in [open, read, rm] { b.setEnabled(ok); }
        off.setEnabled(it.as_ref().is_some_and(|i| ReadLater::get().offline_path(i).exists())); read.setText(if it.is_some_and(|i| i.get("read").truthy()) { "Oznacz jako nieprzeczytane" } else { "Oznacz jako przeczytane" });
    }
    fn sel(&self) -> Option<Dict> { let li = self.list.currentItem(); if li.is_null() { return None; } let id = V::from(li.data(UserRole)); ReadLater::get().items().iter().find(|x| x.get("id") == id).map(|x| x.d()) }
    fn open_sel(&self, offline: bool) { if let (Some(it), Some(b)) = (self.sel(), self.br.get()) { b.open_read_later_as(&it, offline); self.fill(); } }
    fn toggle_read(&self) { if let Some(it) = self.sel() { ReadLater::get().set_read(&it, !it.get("read").truthy()); self.fill(); } }
    fn remove_sel(&self) { if let Some(it) = self.sel() { ReadLater::get().remove(&it); self.fill(); } }
    /// Pokazuje okno, czeka na zamknięcie i usuwa je.
    pub fn exec(&self) { self.dlg.exec(); self.w.deleteLater(); }
}
