//! Pionowe karty po lewej i podgląd karty po najechaniu.
use crate::{ext::*, *};
use luna_core::{qt::*, *};
use luna_home::tab_icon;
use luna_ui::*;
use std::{cell::RefCell, rc::Rc};
use {Qt::{ItemDataRole::UserRole, TextElideMode::ElideRight, WidgetAttribute as Wa, WindowType as Wt, ContextMenuPolicy::CustomContextMenu}};

class! {
    /// Pionowe karty po lewej: pełne tytuły, zwijane grupy (foldery projektów), tylko karty bieżącej przestrzeni.
    pub struct TabPanel(QWidget) { br: Br, pub title: QLabel, pub tree: QTreeWidget, /** Pozycja → karta (odbudowywane przy każdej zmianie). */ tabs: RefCell<Vec<(P, W<Tab>)>> }
}
impl TabPanel {
    pub const W: i64 = 248;
    pub fn new(browser: Rc<dyn TabBrowser>) -> TabPanel {
        let w = sub_widget("TabPanel", Nil); let br = Br::new(browser, &w); w.setObjectName(b"tabpanel"); w.setAttribute(Wa::WA_StyledBackground); w.setFixedWidth(Self::W);
        let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(8, 10, 8, 8); v.setSpacing(6);
        let head = QHBoxLayout::new(); head.setSpacing(4); let title = lbl("", "cap"); head.addWidget_Widget_i(title, 1);
        let b = |kind: &str, tip: &str, f: fn(&Rc<dyn TabBrowser>)| { let b = QToolButton::new(); b.setIcon(&glyph(kind)); b.setIconSize(&QSize::new_i_i(18, 18)); b.setFixedSize_i_i(28, 28); b.setToolTip(tip); let br = br.clone(); b.on_clicked(move |_| if let Some(b) = br.get() { f(&b); }); b };
        let g = b("folder", "Nowa grupa z bieżącej karty", |b| b.group_dialog(b.cur_tab().as_ref()));
        let n = b("plus", "Nowa karta (Ctrl+T) – prawy klik: w kontenerze", |b| { b.new_tab(NewTab { activate: true, ..NewTab::default() }); });
        n.setContextMenuPolicy(CustomContextMenu); let x = br.clone(); n.on_customContextMenuRequested(move |_| if let Some(b) = x.get() { b.container_menu(&n.mapToGlobal(&QPoint::new_i_i(0, n.height()))); });
        head.addWidget(g); head.addWidget(n); v.addLayout(head);
        let tree = QTreeWidget::new(); tree.setObjectName(b"vtabs"); tree.setHeaderHidden(true); tree.setIndentation(12); tree.setIconSize(&QSize::new_i_i(16, 16)); tree.setRootIsDecorated(true);
        tree.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff); tree.setTextElideMode(ElideRight); tree.viewport().setAutoFillBackground(false); tree.setContextMenuPolicy(CustomContextMenu);
        let me = TabPanel::make(w, br, title, tree, RefCell::default());
        tree.on_customContextMenuRequested(bind!(me, |p| me.menu(&p)));
        tree.on_itemClicked(bind!(me, |it, _c| if let (Some(t), Some(b)) = (me.tab_at(&it), me.br.get()) { b.activate(&t.w); }));
        tree.on_itemExpanded(bind!(me, |it| me.fold(&it, false))); tree.on_itemCollapsed(bind!(me, |it| me.fold(&it, true)));
        v.addWidget_Widget_i(tree, 1); me
    }
    fn tab_at(&self, it: &QTreeWidgetItem) -> Option<Tab> { self.tabs.borrow().iter().find(|x| x.0 == it.0).and_then(|x| x.1.up()).filter(Tab::exists) }
    fn group_at(it: &QTreeWidgetItem) -> Option<String> { let d = V::from(it.data(0, UserRole)); (d.at(0) == "g").then(|| d.at(1).s()) }
    pub fn rebuild(&self) {
        let Some(b) = self.br.get() else { return }; let (tree, store) = (self.tree, b.store()); tree.blockSignals(true); tree.clear(); self.tabs.borrow_mut().clear();
        let mut groups: Vec<(String, QTreeWidgetItem)> = vec![]; let (cur, mut sel) = (b.cur(), None); let folded = store.settings.get("tab_groups").d();
        self.title.setText(&if store.feature("workspaces") { b.ws().to_uppercase() } else { "KARTY".into() });
        for t in b.all_tabs() {
            if !b.in_view(&t) { continue; }
            let group = t.group.borrow().clone(); let mut parent = tree.invisibleRootItem();
            if !group.is_empty() {
                parent = match groups.iter().find(|g| g.0 == group) { Some(g) => g.1, None => {
                    let g = QTreeWidgetItem::new_ss(&[&group]); g.setData(0, UserRole, &V::from(vec!["g", &group]).json()); let f = g.font(0); f.setBold(true); g.setFont(0, &f); g.setIcon(0, &glyph_c("folder", "#9a9a9a"));
                    tree.addTopLevelItem(g); groups.push((group, g)); g
                } };
            }
            let mut tip = t.title_text(); if tip.is_empty() { tip = "Ekran główny".into(); }
            let it = QTreeWidgetItem::new_ss(&[&tip]); parent.addChild(it); let c = t.container.borrow().clone(); let idle = t.asleep.get() || !t.pending.borrow().is_empty();
            it.setIcon(0, &tab_icon(t.icon().as_ref(), b.container_color(&c).as_deref(), idle));
            if !c.is_empty() { tip += &format!("\nKontener: {}", b.container_name(&c)); }
            if idle { it.setForeground(0, &brush("#6f6f6f")); tip += "\nUśpiona – wybudzi się po kliknięciu"; }
            it.setToolTip(0, &tip); self.tabs.borrow_mut().push((it.0, t.weak())); if t.w.0 == cur.0 { sel = Some(it); }
        }
        for (name, g) in &groups { g.setText(0, &format!("{name}  ·  {}", g.childCount())); g.setExpanded(!folded.get(name).truthy()); }
        if let Some(s) = sel { tree.setCurrentItem(s); } tree.blockSignals(false);
    }
    fn fold(&self, it: &QTreeWidgetItem, folded: bool) { if let (Some(g), Some(b)) = (Self::group_at(it), self.br.get()) { let s = b.store(); s.settings.sub("tab_groups").set(&g, folded); s.save_soon(); } }
    fn menu(&self, pos: &QPoint) {
        let it = self.tree.itemAt(pos); let Some(b) = self.br.get() else { return }; if it.is_null() { return; } let gp = self.tree.viewport().mapToGlobal(pos);
        if let Some(g) = Self::group_at(&it) { b.group_menu(&g, &gp); } else if let Some(t) = self.tab_at(&it) { b.tab_menu(&t, &gp); }
    }
}
class! {
    /// Podgląd karty po najechaniu: tytuł, adres/informacje i miniatura zrobiona przy ostatnim opuszczeniu karty.
    pub struct TabPreview(QFrame) { pub title: QLabel, pub info: QLabel, pub img: QLabel }
}
impl TabPreview {
    pub fn new() -> TabPreview {
        let w = QFrame::new_Widget_WindowType(Nil, Wt::ToolTip | Wt::FramelessWindowHint); subclass(&w, "TabPreview"); w.setObjectName(b"tabprev"); w.setAttribute(Wa::WA_ShowWithoutActivating);
        w.setStyleSheet("QFrame#tabprev{background:#141414;border:1px solid #2c2c2c;border-radius:10px}QLabel{background:transparent}");
        let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(10, 8, 10, 10); v.setSpacing(4); let (title, info, img) = (lbl("", "h3"), lbl("", "muted2"), QLabel::new());
        title.setMaximumWidth(260); info.setMaximumWidth(260); v.addWidget(title); v.addWidget(info); v.addWidget(img); TabPreview::make(w, title, info, img)
    }
    /// `t` None – bieżąca karta (bez miniatury).
    pub fn show_for(&self, t: Option<&Tab>, title: &str, info: &[String], pos: &QPoint) {
        self.title.setText(&self.title.fontMetrics().elidedText(title, ElideRight, 260)); let fm = self.info.fontMetrics();
        let i = info.iter().filter(|x| !x.is_empty()).map(|x| fm.elidedText(x, ElideRight, 260)).collect::<Vec<_>>().join("\n"); self.info.setText(&i); self.info.setVisible(!i.is_empty());
        let th = t.and_then(|t| t.thumb.borrow().clone()); self.img.setVisible(th.as_ref().is_some_and(|t| !t.isNull())); if let Some(t) = th { self.img.setPixmap(&t); }
        self.w.adjustSize(); self.w.move_(pos); self.w.show();
    }
}
impl Default for TabPreview { fn default() -> Self { TabPreview::new() } }
