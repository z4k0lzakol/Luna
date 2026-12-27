//! Pełna historia (Ctrl+H): wyszukiwanie po tytule i adresie, grupy według dni, otwieranie, kopiowanie i usuwanie wpisów.
use crate::{hooks::*, kit::*};
use luna_base::{Query, Store, days_from_civil, host_of, strip, thumb_path};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet}, rc::Rc};
use Qt::{ContextMenuPolicy::CustomContextMenu, ItemDataRole::UserRole};

const MONTHS: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
class! { pub struct HistoryDialog(QDialog) { pub d: LunaDialog, b: Br, store: Store, pub search: QLineEdit, pub grid_btn: QToolButton, pub count: QLabel, pub list: QListWidget, pub grid: QListWidget, views: QStackedWidget, blank: RefCell<HashMap<String, QIcon>>, rows: RefCell<Option<(List, Rc<Vec<Entry>>)>> } }
/// Wpis przygotowany do szukania; `hay` – tytuł i adres po `fold`.
struct Entry { name: String, url: String, t: f64, hay: String }
/// „Dziś”, „Wczoraj”, „3 maja”, „3 maja 2024”; bez daty – „Wcześniej”.
fn day_label(t: f64) -> String {
    if t == 0.0 { return "Wcześniej".into(); } let p = parts(t); let (d, now) = (days_from_civil(p[0], p[1], p[2]), today());
    if d == now { return "Dziś".into(); } if d == now - 1 { return "Wczoraj".into(); }
    let n = format!("{} {}", p[2], MONTHS[(p[1] - 1).clamp(0, 11) as usize]); if p[0] != luna_base::civil_from_days(now).0 { format!("{n} {}", p[0]) } else { n }
}
fn hour(t: f64) -> String { if t == 0.0 { return String::new(); } let p = parts(t); format!("{:02}:{:02}", p[3], p[4]) }
/// Podpis miniatury: tytuł skrócony do szerokości obrazka i zawsze widoczna data pod nim.
fn cell_width(g: &QListWidget) -> i64 { let w = g.viewport().width(); (w - 18) / ((w + 239) / 240).max(1) }
fn caption(g: &QListWidget, it: &QListWidgetItem) { let w = (cell_width(g) - 24).clamp(80, 208); it.setText(&format!("{}\n{}", g.fontMetrics().elidedText(&V::from(it.data(UserRole + 1)).s(), Qt::TextElideMode::ElideRight, w), V::from(it.data(UserRole + 2)).s())); }
impl HistoryDialog {
    pub fn new(b: &Br) -> HistoryDialog {
        let d = LunaDialog::new(b.window(), "Historia", "history", DlgOpts { size: (860, 660), ..DlgOpts::default() }); let (w, store) = (d.w, b.store()); let search = glass_in("Szukaj w historii (tytuł lub adres)…"); search.setClearButtonEnabled(true); d.head_widget(&search, true);
        let gb = QToolButton::new(); gb.setObjectName(b"acct"); gb.setCheckable(true); gb.setIcon(&glyph("grid")); gb.setIconSize(&QSize::new_i_i(18, 18)); gb.setFixedSize_i_i(34, 34); gb.setToolTip("Miniatury stron / lista"); hand(&gb);
        let thumbs = store.feature("history_thumbs"); gb.setVisible(thumbs); gb.setChecked(thumbs && store.settings.get("history_grid").b_or(true)); d.head_widget(&gb, false);
        let count = lbl("", "muted2"); d.body.addWidget(count); let list = row_list(true); let grid = QListWidget::new(); grid.setObjectName(b"thumbgrid"); grid.setViewMode(QListViewE::ViewMode::IconMode);
        let wide = Cell::new(0);   // kolumny wypełniają całą szerokość; miniatury zmniejszają się razem z nimi
        let fit = move || { let cell = cell_width(&grid); let iw = (cell - 24).clamp(80, 208); let ih = iw * 130 / 208; if wide.replace(cell) != cell { grid.setIconSize(&QSize::new_i_i(iw, ih)); grid.setGridSize(&QSize::new_i_i(cell, ih + 56)); for i in 0..grid.count() { caption(&grid, &grid.item(i)); } } };
        fit(); grid.set_resizeEvent(move |e| { fit(); grid.base_resizeEvent(e); }); grid.setWordWrap(true); grid.setResizeMode(QListViewE::ResizeMode::Adjust); grid.setMovement(QListViewE::Movement::Static); grid.setUniformItemSizes(true);
        grid.setSelectionMode(QAbstractItemViewE::SelectionMode::ExtendedSelection); grid.setVerticalScrollMode(QAbstractItemViewE::ScrollMode::ScrollPerPixel); grid.setFrameShape(QFrameE::Shape::NoFrame); grid.viewport().setAutoFillBackground(false);
        let views = QStackedWidget::new(); views.setObjectName(b"clear"); for l in [list, grid] { let h = QWidget::new(); h.setObjectName(b"clear"); let v = QVBoxLayout::new_Widget(h); v.setContentsMargins(0, 0, 8, 0); v.addWidget(l); gutter(&l, &v, 8); views.addWidget(h); } views.setCurrentIndex(gb.isChecked() as i64); d.panel(&views, "history", "", "").layout().setContentsMargins(8, 8, 0, 8);
        let me = HistoryDialog::make(w, d.clone(), b.clone(), store, search, gb, count, list, grid, views, RefCell::default(), RefCell::default());
        live_search(&search, bind!(me, | | me.fill())); gb.on_toggled(bind!(me, |on| { me.store.settings.set("history_grid", on); me.store.save_soon(); me.views.setCurrentIndex(on as i64); me.fill(); }));
        for l in [list, grid] { l.on_itemActivated(bind!(me, |i| me.open(&i, false))); l.setContextMenuPolicy(CustomContextMenu); l.on_customContextMenuRequested(bind!(me, |p| me.menu(&p, &l))); shortcut("Delete", l, bind!(me, | | me.remove_selected())); }
        d.footer(vec![primary("Otwórz", bind!(me, | | for i in me.selected() { me.open(&i, false); })), btn("Usuń zaznaczone", bind!(me, | | me.remove_selected()))], vec![btn("Wyczyść całą historię…", bind!(me, | | me.clear_all()))]);
        shortcut("Ctrl+F", w, move || { search.setFocus(); search.selectAll(); }); me.fill(); search.setFocus(); me
    }
    fn thumb(&self, url: &str) -> QIcon {
        let f = thumb_path(url); if f.exists() { return QIcon::new_s(&f.to_string_lossy()); }
        let h = host_of(url); if let Some(i) = self.blank.borrow().get(&h) { return i.clone(); }   // bez miniatury: jeden obrazek na witrynę zamiast osobnego dla każdego wpisu
        let pm = QPixmap::new_i_i(208, 130); pm.fill_Color(&col("#161616")); let p = Pt::aa(&pm); site_icon(url).paint(&p, &QRect::new_i_i_i_i(88, 49, 32, 32)); drop(p); let i = QIcon::new_Pixmap(&pm); self.blank.borrow_mut().insert(h, i.clone()); i
    }
    /// Wpisy gotowe do szukania; powstają od nowa tylko po zmianie historii.
    fn rows(&self) -> Rc<Vec<Entry>> {
        let l = self.store.history(); if let Some(r) = self.rows.borrow().as_ref().filter(|r| r.0.same(&l)) { return r.1.clone(); }
        let r: Rc<Vec<Entry>> = Rc::new(l.iter().map(|h| { let (name, url) = (h.get("name").s(), h.get("url").s()); Entry { hay: fold(&format!("{name} {url}")), t: h.get("t").f(), name, url } }).collect()); *self.rows.borrow_mut() = Some((l, r.clone())); r
    }
    pub fn fill(&self) {
        let raw = self.search.text(); let q = Query::new(&raw); self.list.clear(); self.grid.clear(); let grid = self.views.currentIndex() == 1; let (mut shown, mut last) = (0, String::new()); let all = self.rows();
        for i in q.pick(all.iter().map(|h| &h.hay[..])).0 {
            let (url, t) = (&all[i].url, all[i].t); let title = if all[i].name.is_empty() { host_of(url) } else { all[i].name.clone() };
            if grid {
                if shown < 300 {
                    let time = hour(t); let it = QListWidgetItem::new_Icon_s(&self.thumb(url), "");
                    it.setData(UserRole + 1, &title[..].into()); it.setData(UserRole + 2, &format!("{}{}{time}", day_label(t), if time.is_empty() { "" } else { ", " })[..].into());
                    it.setData(UserRole, &url[..].into()); it.setToolTip(url); caption(&self.grid, &it); self.grid.addItem(it);
                }
                shown += 1; continue;
            }
            let day = day_label(t); if day != last { self.list.addItem(head_item(&day)); last = day; }
            self.list.addItem(row_item(&title, Row { sub: &short_url(url), side: &hour(t), icon: Some(site_icon(url)), data: V::from(&url[..]), tip: url, ..Row::default() })); shown += 1;
        }
        let n = all.len(); self.count.setText(&if q.is_empty() { format!("{n} {} w historii", if n == 1 { "strona" } else { "stron" }) } else { format!("Znaleziono {shown} z {n}") }); self.count.setVisible(n > 0);
        if q.is_empty() { self.d.show_empty(shown == 0, Some(("Historia jest pusta", "Odwiedzone strony pojawią się tutaj, pogrupowane według dni."))); } else { self.d.show_empty(shown == 0, Some(("Brak wyników", &format!("Nic w historii nie pasuje do „{}”.", strip(&raw))))); }
    }
    fn selected(&self) -> Vec<QListWidgetItem> { selected_items(if self.views.currentIndex() == 1 { &self.grid } else { &self.list }).into_iter().filter(|i| user_data(i).truthy()).collect() }
    fn open(&self, it: &QListWidgetItem, same_tab: bool) { let u = user_data(it).s(); if u.is_empty() { return; } if same_tab { self.b.go(&u); } else { self.b.open_url_new_tab(&u); } self.w.accept(); }
    fn menu(&self, pos: &QPoint, l: &QListWidget) {
        let it = l.itemAt(pos); let url = user_data(&it).s(); if url.is_empty() { return; } if !it.isSelected() { l.clearSelection(); it.setSelected(true); } let host = host_of(&url); let me = self.clone(); let m = QMenu::new_Widget(self.w);
        m.addAction_Icon_s_cb(&glyph("plus"), "Otwórz w nowej karcie", bind!(me, | | me.open(&it, false))); m.addAction_Icon_s_cb(&glyph("external"), "Otwórz w bieżącej karcie", bind!(me, | | me.open(&it, true))); m.addAction_Icon_s_cb(&glyph("copy"), "Kopiuj link", move || QGuiApplication::clipboard().setText(&url));
        m.addSeparator(); m.addAction_Icon_s_cb(&glyph("trash"), "Usuń z historii", bind!(me, | | me.remove_selected())); let t = format!("Usuń wszystko z {host}"); m.addAction_Icon_s_cb(&glyph("trash"), &t, bind!(me, | | me.remove(|h| host_of(&h.get("url").s()) == host)));
        m.exec_Point(&l.viewport().mapToGlobal(pos)); m.deleteLater();
    }
    fn remove(&self, pred: impl Fn(&V) -> bool) { self.store.remove_history(pred); self.fill(); }
    pub fn remove_selected(&self) { let u: HashSet<String> = self.selected().iter().map(|i| user_data(i).s()).collect(); if !u.is_empty() { self.remove(|h| u.contains(&h.get("url").s())); } }
    fn clear_all(&self) { if luna_confirm(self.w, "Wyczyścić historię?", "Cała historia przeglądania i sekcja „Ostatnie” zostaną usunięte. Tej operacji nie można cofnąć.", "Wyczyść", "trash") { self.store.clear_history(); self.fill(); } }
}
