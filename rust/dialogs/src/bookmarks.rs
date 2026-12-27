//! Menedżer zakładek: wyszukiwanie, foldery, otwieranie i usuwanie; przenoszenie między urządzeniami – synchronizacja przez folder
//! w chmurze albo plik HTML (eksport / import, zgodny z innymi przeglądarkami).
use crate::{hooks::*, kit::*};
use luna_base::{Query, host_of, iso, read_text_lossy, txt, write_text};
use luna_core::{qt::*, *};
use luna_secure::{Bookmarks, bookmarks_html, parse_bookmarks_html};
use luna_ui::*;
use std::{cell::RefCell, collections::HashSet, path::Path, rc::Rc};
use txt::HOME_FOLDER;

class! { pub struct BookmarksDialog(QDialog) { pub d: LunaDialog, b: Br, pub search: QLineEdit, pub sync_lbl: QLabel, pub sync_btn: QPushButton, pub list: QListWidget, rows: RefCell<Vec<Entry>> } }
/// Wiersz przygotowany do szukania (kolejno według folderów); `hay` – tytuł, adres i folder po `fold`.
struct Entry { folder: Rc<str>, title: String, url: String, tile: bool, hay: String }
const HINT: &str = "Dodaj stronę z menu (Zakładki i listy → Dodaj do zakładek), zaimportuj plik HTML albo zakładki z innej przeglądarki.";
impl BookmarksDialog {
    pub fn new(b: &Br) -> BookmarksDialog {
        let d = LunaDialog::new(b.window(), "Zakładki", "bookmark", DlgOpts { size: (760, 620), ..DlgOpts::default() });
        let search = glass_in("Szukaj w zakładkach…"); search.setClearButtonEnabled(true); d.head_widget(&search, true);
        let row = hbox(16); let sync_lbl = lbl_wrap("", "muted2"); row.addWidget_Widget_i(sync_lbl, 1); let sync_btn = QPushButton::new(); hand(&sync_btn); row.addWidget(sync_btn); d.body.addLayout(row);
        let list = row_list(true); let me = BookmarksDialog::make(d.w, d.clone(), b.clone(), search, sync_lbl, sync_btn, list, RefCell::default());
        live_search(&search, bind!(me, | | me.show())); sync_btn.on_clicked(bind!(me, |_c| me.sync_action())); list.on_itemActivated(bind!(me, |it| me.open(&[it])));
        list.setContextMenuPolicy(Qt::ContextMenuPolicy::CustomContextMenu); list.on_customContextMenuRequested(bind!(me, |p| me.menu(&p)));
        d.panel(&list, "bookmark", "Brak zakładek", HINT);
        d.footer(vec![primary("Otwórz", bind!(me, | | me.open(&me.selected()))), btn("Usuń", bind!(me, | | me.remove_selected()))], vec![btn("Importuj plik…", bind!(me, | | me.import_file())), btn("Eksportuj plik…", bind!(me, | | me.export_file()))]);
        shortcut("Delete", list, bind!(me, | | me.remove_selected())); me.refresh_sync(); me.fill(); search.setFocus(); me
    }
    pub fn refresh_sync(&self) {
        let (t, b) = if sync_enabled() { ("Synchronizacja włączona – zakładki i kafelki przechodzą na Twoje pozostałe komputery z Luną przez folder w chmurze.", "Synchronizuj teraz") }
            else { ("Na inne urządzenie: włącz synchronizację przez folder OneDrive / Dysku Google (inne komputery z Luną) albo użyj „Eksportuj plik…” – plik HTML otworzy każda przeglądarka.", "Włącz synchronizację…") };
        self.sync_lbl.setText(t); self.sync_btn.setText(b);
    }
    fn sync_action(&self) {
        if sync_enabled() { if let Some(f) = hook!(sync_now) { f() } self.b.notice().info("Synchronizuję zakładki…", 3000, "reload"); } else { let b = self.b.clone(); self.w.accept(); b.open_settings("sync"); }
    }
    /// Czyta zakładki i kafelki od nowa (po otwarciu i po zmianie).
    pub fn fill(&self) {
        let mut groups: Vec<(String, Vec<(String, String, bool)>)> = vec![(HOME_FOLDER.into(), self.b.store().items().iter().map(|t| (t.get("name").s(), t.get("url").s(), true)).collect())];
        for bm in Bookmarks::items().iter() {
            let f = bm.get("folder").s(); let f = if f.is_empty() { "Zakładki".to_owned() } else { f }; let x = (bm.get("title").s(), bm.get("url").s(), false);
            match groups.iter_mut().find(|g| g.0 == f) { Some(g) => g.1.push(x), None => groups.push((f, vec![x])) }
        }
        *self.rows.borrow_mut() = groups.into_iter().flat_map(|(f, l)| { let f: Rc<str> = f.into(); l.into_iter().map(move |(title, url, tile)| Entry { hay: fold(&format!("{title} {url} {f}")), folder: f.clone(), title, url, tile }) }).collect(); self.show();
    }
    /// Wiersze pasujące do tekstu z pola.
    fn show(&self) {
        let q = Query::new(&self.search.text()); let all = self.rows.borrow(); let l = q.pick(all.iter().map(|x| &x.hay[..])).0; self.list.clear();
        for g in l.chunk_by(|a, b| Rc::ptr_eq(&all[*a].folder, &all[*b].folder)) {
            self.list.addItem(head_item(&format!("{}  ·  {}", all[g[0]].folder, g.len())));
            for x in g.iter().map(|i| &all[*i]) {
                let name = if x.title.is_empty() { host_of(&x.url) } else { x.title.clone() }; let icon = mini_icon(if x.title.is_empty() { &x.url } else { &x.title }, &x.url);
                self.list.addItem(row_item(&name, Row { sub: &short_url(&x.url), side: if x.tile { "kafelek" } else { "" }, icon: Some(icon), data: list![&x.url[..], if x.tile { "tile" } else { "bm" }].into(), tip: &x.url, ..Row::default() }));
            }
        }
        self.d.show_empty(l.is_empty(), Some(if q.is_empty() { ("Brak zakładek", HINT) } else { ("Brak wyników", "") }));
    }
    fn selected(&self) -> Vec<QListWidgetItem> { selected_items(&self.list).into_iter().filter(|i| user_data(i).truthy()).collect() }
    fn open(&self, items: &[QListWidgetItem]) {
        let urls: Vec<String> = items.iter().map(user_data).filter(|d| d.truthy()).map(|d| d.at(0).s()).collect(); for u in &urls { self.b.open_url_new_tab(u); } if !items.is_empty() { self.w.accept(); }
    }
    pub fn remove_selected(&self) {
        let sel: Vec<V> = self.selected().iter().map(user_data).collect(); if sel.is_empty() { return; }
        let of = |k: &str| -> Vec<String> { sel.iter().filter(|d| d.at(1) == *k).map(|d| d.at(0).s()).collect() }; let bms = of("bm"); let tiles: HashSet<String> = of("tile").into_iter().collect();
        if !tiles.is_empty() && !luna_confirm(self.w, "Usunąć kafelki?", &format!("Zaznaczone kafelki ({}) znikną z ekranu głównego.", tiles.len()), "Usuń", "trash") { return; }
        if !bms.is_empty() { Bookmarks::remove(&bms); }
        if !tiles.is_empty() { let st = self.b.store(); st.set_items(st.items().iter().filter(|t| !tiles.contains(&t.get("url").s())).collect()); st.save(true); }
        self.fill();
    }
    fn menu(&self, pos: &QPoint) {
        let it = self.list.itemAt(pos); let d = user_data(&it); if !d.truthy() { return; } let (me, url) = (self.clone(), d.at(0).s());
        if !it.isSelected() { self.list.clearSelection(); it.setSelected(true); }
        let m = QMenu::new_Widget(self.w); let w = self.w; let (u1, u2) = (url.clone(), url);
        m.addAction_Icon_s_cb(&glyph("plus"), "Otwórz w nowej karcie", bind!(me, | | me.open(&[it]))); m.addAction_Icon_s_cb(&glyph("copy"), "Kopiuj link", move || QGuiApplication::clipboard().setText(&u1));
        m.addAction_Icon_s_cb(&glyph("qr"), "Kod QR (otwórz na telefonie)", move || if let Some(f) = hook!(show_qr) { f(&w, &u2) });
        m.addSeparator(); m.addAction_Icon_s_cb(&glyph("trash"), "Usuń", bind!(me, | | me.remove_selected())); m.exec_Point(&self.list.viewport().mapToGlobal(pos)); m.deleteLater();
    }
    pub fn export_file(&self) {
        let Some(path) = save_file(&self.w, "Eksportuj zakładki", &in_downloads(&format!("Zakladki-Luna-{}.html", iso(today()))), "Plik zakładek (*.html)") else { return }; let (tiles, bms) = (self.b.store().items(), Bookmarks::items());
        if let Err(e) = write_text(Path::new(&path), &bookmarks_html(&tiles, &bms)) { self.b.notice().info(&format!("Nie udało się zapisać pliku: {}", os_error(&e, &path)), 6000, "save"); return; }
        let text = format!("Zapisano {} zakładek do {}. Na innym urządzeniu: Luna → Zakładki → Importuj plik, albo import zakładek z pliku HTML w Chrome, Edge, Firefoksie.", tiles.len() + bms.len(), file_name(&path));
        self.b.notice().ask(&text, vec![("Pokaż w folderze".into(), Some(Rc::new(move || show_in_folder(&path))), true), ("OK".into(), None, false)], "bookmark");
    }
    pub fn import_file(&self) {
        let Some(path) = open_file(&self.w, "Importuj zakładki", &download_dir(), "Plik zakładek (*.html *.htm)") else { return };
        let items = match read_text_lossy(Path::new(&path)) { Ok(t) => parse_bookmarks_html(&t), Err(e) => { self.b.notice().info(&format!("Nie udało się odczytać pliku: {}", os_error(&e, &path)), 6000, "bookmark"); return; } };
        let st = self.b.store(); let mut have: HashSet<String> = st.items().iter().map(|t| t.get("url").s()).collect(); let (all, mut tiles) = (items.len(), 0);
        let (home, rest): (Vec<Dict>, Vec<Dict>) = items.into_iter().partition(|x| x.get("folder").s().rsplit(" / ").next() == Some(HOME_FOLDER));
        for x in home { let u = x.get("url").s(); if !have.contains(&u) { st.add(&x.get("title").s().chars().take(40).collect::<String>(), &u, false); have.insert(u); tiles += 1; } }
        if tiles > 0 { st.save(true); } let n = Bookmarks::add_many(&rest); self.fill();
        self.b.notice().info(&format!("Zaimportowano: zakładki {n} nowych, kafelki {tiles} (z {all} w pliku)."), 6000, "bookmark");
    }
}
