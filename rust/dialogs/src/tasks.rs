//! Menedżer zadań Luny: pamięć procesów stron i silnika, uśpij / zamknij / przejdź. Odświeża się tylko, gdy jest otwarty.
//! Tu także ikona profilu użytkownika.
use crate::{hooks::*, kit::*};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, collections::HashSet};
use Qt::AlignmentFlag as Al;

/// Kółko w kolorze profilu z pierwszą literą (główny profil – księżyc Luny).
pub fn profile_icon(name: &str) -> QIcon {
    const S: i64 = 64; let pm = clear_pixmap(S, S); let p = Pt::aa(&pm); p.no_pen(); p.brush(&luna_base::profile_color(name)); p.drawEllipse_i_i_i_i(4, 4, S - 8, S - 8);
    match name.chars().next() {
        Some(c) => { let f = QFont::new(); f.setPixelSize(30); f.setBold(true); p.setFont(&f); p.pen("#111111"); p.drawText_Rect_i_s(&QRect::new_i_i_i_i(0, 0, S, S), Al::AlignCenter, &c.to_uppercase().collect::<String>()); }
        None => p.drawPixmap_Rect_Pixmap(&QRect::new_i_i_i_i(14, 14, S - 28, S - 28), &logo_pixmap(36)),
    }
    drop(p); QIcon::new_Pixmap(&pm)
}
class! { pub struct TaskManager(QDialog) { pub d: LunaDialog, b: Br, pub tree: QTreeWidget, pub total: QLabel, pub buttons: Cell<[QPushButton; 3]>, rows: RefCell<Vec<Option<QWidget>>>, timer: QTimer } }
fn mb(n: Option<i64>) -> String { n.map_or("–".into(), |n| format!("{:.0} MB", n as f64 / 1048576.0)) }
impl TaskManager {
    pub fn new(b: &Br) -> TaskManager {
        let d = LunaDialog::new(b.window(), "Menedżer zadań", "tools", DlgOpts { size: (760, 520), subtitle: "Pamięć zajmowana przez karty i silnik Luny. Karty tej samej witryny mogą dzielić jeden proces.", ..DlgOpts::default() });
        let tree = QTreeWidget::new(); tree.setObjectName(b"vtabs"); tree.setRootIsDecorated(false); tree.setHeaderLabels(&["Karta", "Stan", "Pamięć"]); tree.setIconSize(&QSize::new_i_i(16, 16)); let h = tree.header(); h.setStyleSheet("QHeaderView{background:transparent;border:0}QHeaderView::section{background:transparent;border:0;border-bottom:1px solid #252525;color:#7f7f7f;padding:4px 6px 8px 6px}"); h.setStretchLastSection(false);
        h.setSectionResizeMode_i_ResizeMode(0, QHeaderViewE::ResizeMode::Stretch); for c in [1, 2] { h.setSectionResizeMode_i_ResizeMode(c, QHeaderViewE::ResizeMode::Fixed); }
        for (c, side, px) in [(0, Al::AlignLeft, 0), (1, Al::AlignLeft, 130), (2, Al::AlignRight, 190)] { tree_align(&tree, c, side | Al::AlignVCenter, px); }
        let (w, total) = (d.w, lbl("", "muted2")); let timer = QTimer::new_Object(w); let me = TaskManager::make(w, d.clone(), b.clone(), tree, total, Cell::new([QPushButton::null(); 3]), RefCell::default(), timer);
        tree.on_itemDoubleClicked(bind!(me, |_i, _c| me.go())); d.panel(&tree, "tools", "", "");
        let v = d.footer(vec![primary("Przejdź do karty", bind!(me, | | me.go())), btn("Uśpij", bind!(me, | | me.sleep())), btn("Zamknij kartę", bind!(me, | | me.close_tab()))], vec![Foot::Widget(QWidget(total.0))]); me.buttons.set([v[0], v[1], v[2]]);
        tree.on_currentItemChanged(bind!(me, |_a, _b| me.update_buttons())); timer.on_timeout(bind!(me, | | me.fill())); w.on_finished(move |_| timer.stop()); timer.start_i(2000); me.fill(); me
    }
    pub fn fill(&self) {
        let index = self.tree.indexOfTopLevelItem(self.tree.currentItem()); let sel = usize::try_from(index).ok().and_then(|i| self.rows.borrow().get(i).copied().flatten()); let cur = self.b.cur();
        let tabs: Vec<(QWidget, TabInfo)> = windows_of(&self.b).iter().flat_map(|w| w.tabs().into_iter().map(|t| { let mut i = w.tab_info(&t); i.pids.retain(|p| *p != 0); (t, i) }).collect::<Vec<_>>()).collect();
        let mut pids: Vec<(i64, HashSet<P>)> = vec![]; for (t, i) in &tabs { for p in &i.pids { match pids.iter_mut().find(|x| x.0 == *p) { Some(x) => { x.1.insert(t.0); } None => pids.push((*p, HashSet::from([t.0]))) } } }
        let mem: Vec<(i64, i64)> = pids.iter().map(|p| (p.0, proc_memory(p.0).unwrap_or(0))).collect(); let of = |p: i64| mem.iter().find(|m| m.0 == p).map_or(0, |m| m.1);
        let me = std::process::id() as i64; let core: i64 = proc_memory(me).unwrap_or(0) + child_pids(me).into_iter().filter(|p| !pids.iter().any(|x| x.0 == *p)).filter_map(proc_memory).sum::<i64>();
        self.tree.clear(); let root = QTreeWidgetItem::new_ss(&["Luna (okno, silnik, grafika)", "", &mb(Some(core))]); root.setTextAlignment(2, Al::AlignRight | Al::AlignVCenter); root.setIcon(0, &QIcon::new_Pixmap(&logo_pixmap(32))); self.tree.addTopLevelItem(root); *self.rows.borrow_mut() = vec![None];
        for (t, i) in &tabs {
            let mut ps = i.pids.clone(); ps.sort(); ps.dedup();
            let (state, m) = if i.asleep || i.pending || ps.is_empty() { (if i.asleep || i.pending { "uśpiona" } else { "ekran główny" }, "0 MB".to_owned()) } else {
                let shared = ps.iter().filter_map(|p| pids.iter().find(|x| x.0 == *p)).map(|x| x.1.len()).max().unwrap_or(0);
                (if t.0 == cur.0 { "aktywna" } else if i.audible { "gra dźwięk" } else { "w tle" }, mb(Some(ps.iter().map(|p| of(*p)).sum())) + &if shared > 1 { format!("  (wspólnie z {})", shared - 1) } else { String::new() })
            };
            let mut name = if i.title.is_empty() { i.url.clone().unwrap_or_else(|| "Ekran główny".into()) } else { i.title.clone() }; if i.split { name += "  (podzielony ekran)"; }
            let row = QTreeWidgetItem::new_ss(&[&name, state, &m]); row.setTextAlignment(2, Al::AlignRight | Al::AlignVCenter); row.setIcon(0, &tab_icon(i.icon.as_ref(), None, i.asleep || i.pending)); self.tree.addTopLevelItem(row); self.rows.borrow_mut().push(Some(*t)); if sel.is_some_and(|s| s.0 == t.0) { self.tree.setCurrentItem(row); }
        }
        self.total.setText(&format!("Razem: {}  ·  procesów stron: {}", mb(Some(core + mem.iter().map(|m| m.1).sum::<i64>())), pids.len())); self.update_buttons();
    }
    /// Zaznaczona karta i okno, do którego teraz należy.
    fn cur_tab(&self) -> Option<(QWidget, Br)> {
        let i = usize::try_from(self.tree.indexOfTopLevelItem(self.tree.currentItem())).ok()?; let t = self.rows.borrow().get(i).copied().flatten().filter(|t| alive(t.0))?; windows_of(&self.b).into_iter().find(|w| w.tabs().iter().any(|x| x.0 == t.0)).map(|w| (t, w))
    }
    fn update_buttons(&self) {
        let c = self.cur_tab(); let [go, sleep, close] = self.buttons.get(); go.setEnabled(c.is_some()); close.setEnabled(c.is_some());
        sleep.setEnabled(c.is_some_and(|(t, w)| { let i = w.tab_info(&t); !i.asleep && !i.pending && i.url.is_some() && t.0 != w.cur().0 }));
    }
    fn go(&self) {
        let Some((t, w)) = self.cur_tab() else { return }; let ws = w.tab_info(&t).ws; if ws != w.ws() && w.store().feature("workspaces") { w.switch_ws(&ws); } w.activate(&t); let q = w.window(); q.raise_(); q.activateWindow();
    }
    fn later(&self) { let me = self.clone(); single_shot(300, bind!(me, | | me.fill())); }
    fn sleep(&self) { if let Some((t, w)) = self.cur_tab() { w.sleep_now(&t); self.later(); } }
    fn close_tab(&self) { if let Some((t, w)) = self.cur_tab() { w.close_tab(&t); self.later(); } }
}
