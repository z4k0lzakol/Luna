//! Rynek Widgetów: katalog modułów (instalacja do lewego lub prawego panelu) i lista zainstalowanych (kolejność,
//! przeniesienie na drugą stronę, odinstalowanie). Nie tworzy żadnych widgetów – tylko zmienia układ; widget powstaje
//! dopiero po dodaniu do panelu i jest niszczony od razu po odinstalowaniu.
use crate::{hooks::*, kit::*};
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use std::cell::Cell;

class! {
    pub struct WidgetMarket(QDialog) { store: Store, host: WidgetHost, /** Karty okna: Katalog, Zainstalowane. */ pub tabs: [QToolButton; 2], pub search: QLineEdit, stack: QStackedWidget, cat_area: SmoothScroll, cols: [QVBoxLayout; 2], sub: Cell<u64>, shown: Cell<i64> }
}
/// (ikona, kategoria, opis) widgetu w katalogu.
fn info(wid: &str) -> (String, String, String) { match txt::WIDGET_INFO().get(wid) { V::List(l) => (l.at(0).s(), l.at(1).s(), l.at(2).s()), _ => ("app".into(), "Inne".into(), String::new()) } }
fn title(wid: &str) -> String { txt::WIDGETS().get(wid).at(0).s() }
fn no_frame(s: &SmoothScroll) { s.w.setWidgetResizable(true); s.w.setFrameShape(QFrameE::Shape::NoFrame); s.w.viewport().setAutoFillBackground(false); }
impl WidgetMarket {
    /// `parent` – okno przeglądarki, `host` – jego panele.
    pub fn new(parent: impl Ptr<QWidget>, store: &Store, host: &WidgetHost) -> WidgetMarket {
        let w = QDialog::new_Widget(parent); w.setObjectName(b"settings"); w.setWindowFlag_WindowType_b(Qt::WindowType::FramelessWindowHint, true); w.setModal(true); w.resize(&fit_size(960, 660)); w.setMinimumSize(&fit_size_frac(700, 480, 0.8));
        let root = QVBoxLayout::new_Widget(w); root.setContentsMargins(1, 1, 1, 1); root.setSpacing(0); let bar = drag_bar(); let bl = QHBoxLayout::new_Widget(bar); bl.setContentsMargins(EDGE, 8, 18, 8); bl.setSpacing(8);
        let ic = QLabel::new(); ic.setPixmap(&glyph_c("grid", "#ececec").pixmap_i_i(20, 20)); bl.addWidget(ic); bl.addSpacing(2); bl.addWidget(lbl("Rynek Widgetów", "h1")); bl.addSpacing(16); let grp = QButtonGroup::new_Object(w);
        let tabs = ["Katalog", "Zainstalowane"].map(|t| { let b = QToolButton::new(); b.setObjectName(b"aipick"); b.setCheckable(true); b.setText(t); b.setStyleSheet("QToolButton{padding:6px 12px;border-radius:8px}"); hand(&b); grp.addButton(b); bl.addWidget(b); b }); bl.addStretch();
        let search = glass_in("Szukaj widgetu…"); search.setFixedWidth(220); bl.addWidget(search); let x = tool("close", 20, 32, ""); x.on_clicked(move |_| w.accept()); bl.addWidget(x); root.addWidget(bar);
        let stack = QStackedWidget::new(); stack.setObjectName(b"clear"); root.addWidget_Widget_i(stack, 1); let cat_area = SmoothScroll::new(); no_frame(&cat_area); cat_area.w.setHorizontalScrollBarPolicy(Qt::ScrollBarPolicy::ScrollBarAlwaysOff); stack.addWidget(cat_area.w);
        let inst = clear_widget(); let il = QHBoxLayout::new_Widget(inst); il.setContentsMargins(EDGE, EDGE, EDGE, EDGE); il.setSpacing(16);
        let cols = ["Lewy panel", "Prawy panel"].map(|t| {
            let b = QFrame::new(); b.setObjectName(b"acc"); let v = QVBoxLayout::new_Widget(b); v.setContentsMargins(16, 14, 16, 14); v.setSpacing(12); v.addWidget(lbl(t, "h3")); let sa = SmoothScroll::new(); no_frame(&sa); sa.w.setObjectName(b"clear"); sa.w.viewport().setObjectName(b"clear");
            let holder = clear_widget(); let c = QVBoxLayout::new_Widget(holder); c.setContentsMargins(0, 0, 0, 0); c.setSpacing(4); sa.w.setWidget(holder); holder.layout().setContentsMargins(0, 0, 16, 0); gutter(&sa.w, &holder.layout(), 16); bleed(&v, &sa.w, 16); il.addWidget_Widget_i(b, 1); c
        });
        stack.addWidget(inst); let me = WidgetMarket::make(w, store.clone(), host.clone(), tabs, search, stack, cat_area, cols, Cell::new(0), Cell::new(0));
        for (i, t) in tabs.iter().enumerate() { t.on_clicked(bind!(me, |_c| me.show_tab(i))); } live_search(&search, bind!(me, | | me.fill_catalog()));
        me.sub.set(store.layout_changed.connect(w, bind!(me, |_x| single_shot(0, bind!(me, | | { me.fill_catalog(); me.fill_installed(); }))))); w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); if me.columns() != me.shown.get() { single_shot(0, bind!(me, | | if me.columns() != me.shown.get() { me.fill_catalog(); })); } })); window_open(&w); w.set_done(bind!(me, |r| { window_ghost(&me.w); me.store.layout_changed.disconnect(me.sub.get()); me.w.base_done(r); })); me.show_tab(0); me
    }
    /// 0 – Katalog, 1 – Zainstalowane.
    pub fn show_tab(&self, i: usize) { self.tabs[i].setChecked(true); self.search.setVisible(i == 0); self.stack.setCurrentIndex(i as i64); if i == 0 { self.fill_catalog() } else { self.fill_installed() } }
    pub fn installed(&self, wid: &str) -> bool { self.store.wcfg(wid).get("on").truthy() }
    /// Dodaje widget na koniec panelu `side` („left” albo „right”).
    pub fn install(&self, wid: &str, side: &str) {
        let st = &self.store; let gate = txt::WIDGETS().get(wid).at(4); let feats = || st.settings.sub("features");
        if let Some(g) = gate.str() && !st.feature(g) { feats().set(g, true); st.features_changed.emit(()); }   // np. Gmail włącza integrację z Google
        if !feats().get(side).b_or(true) { feats().set(side, true); st.features_changed.emit(()); }   // panel był wyłączony – włącz go
        let ids = |s: &str| { let mut v: Vec<String> = st.side_order(s).into_iter().filter(|w| w != wid).collect(); if s == side { v.push(wid.to_owned()); } v }; let (l, r) = (ids("left"), ids("right"));
        st.set_wcfg(wid, false, &dict! {"on" => true, "collapsed" => false}); st.apply_layout(&l, &r, None); let left = side == "left"; if if left { &self.host.left } else { &self.host.right }.user_collapsed.get() { self.host.browser.toggle_sidebar(side); }
        if let Some(b) = browser_of(&self.host) { b.notice_info(&format!("Dodano „{}” do {} panelu.", title(wid), if left { "lewego" } else { "prawego" })); }
    }
    /// `WidgetHost.sync` niszczy obiekt: zatrzymuje timery i zapytania, zwalnia pamięć.
    pub fn uninstall(&self, wid: &str) { self.store.set_wcfg(wid, true, &dict! {"on" => false}); }
    fn card(&self, wid: &str) -> QFrame {
        let gate = txt::WIDGETS().get(wid).at(4); let (kind, cat, desc) = info(wid); let c = QFrame::new(); c.setObjectName(b"mcard"); c.setFixedHeight(176); let v = QVBoxLayout::new_Widget(c); v.setContentsMargins(16, 14, 16, 14); v.setSpacing(8); let top = hbox(10);
        let ic = QLabel::new(); ic.setPixmap(&glyph_c(&kind, "#ececec").pixmap_i_i(26, 26)); ic.setFixedSize_i_i(38, 38); ic.setObjectName(b"micon"); ic.setAlignment(Qt::AlignmentFlag::AlignCenter); top.addWidget(ic); let tc = vbox(0); tc.addWidget(lbl(&title(wid), "h3")); tc.addWidget(lbl(&cat, "muted"));
        top.addLayout_Layout_i(tc, 1); v.addLayout(top); let more = gate.str().filter(|g| !self.store.feature(g)).map_or(String::new(), |g| format!(" Włączy integrację: {}.", txt::FEATURES().get(g).at(0).s())); v.addWidget_Widget_i(lbl_wrap(&(desc + &more), "muted2"), 1); let row = hbox(6); let (me, id) = (self.weak(), wid.to_owned());
        if self.installed(wid) {
            let st = lbl(&format!("Zainstalowany · {} panel", if self.store.wcfg(wid).get("side") == "left" { "lewy" } else { "prawy" }), "muted2"); st.setWordWrap(true); st.setStyleSheet("color:#3ddc84"); row.addWidget_Widget_i(st, 1);
            let un = push("Odinstaluj"); un.on_clicked(move |_| if let Some(m) = me.up() { m.uninstall(&id) }); row.addWidget(un);
        } else {
            for (side, t) in [("left", "+ Lewy panel"), ("right", "+ Prawy panel")] {
                let b = push(t); b.setObjectName(if txt::WIDGETS().get(wid).at(1) == side { b"primary" } else { b"" }); let (me, id) = (me.clone(), id.clone()); b.on_clicked(move |_| if let Some(m) = me.up() { m.install(&id, side) }); row.addWidget_Widget_i(b, 1);
            }
        }
        v.addLayout(row); c
    }
    fn count(&self) { let n = txt::WIDGETS().d().keys().iter().filter(|w| self.installed(w)).count(); self.tabs[1].setText(&format!("Zainstalowane ({n})")); }
    /// Ile kart mieści się obok siebie (zwykle trzy).
    fn columns(&self) -> i64 { ((self.w.width() - 2 * EDGE + 12) / 284).clamp(1, 3) }
    pub fn fill_catalog(&self) {
        let n = self.columns(); self.shown.set(n);
        let q = Query::new(&self.search.text()); let inner = clear_widget(); let outer = QVBoxLayout::new_Widget(inner); outer.setContentsMargins(EDGE, EDGE, EDGE, EDGE); outer.setSpacing(0); self.count();
        outer.addWidget(lbl_wrap("Dodaj widget do lewego albo prawego panelu. Niezainstalowane widgety nie zajmują pamięci i nie wysyłają żadnych zapytań.", "muted2"));
        let all: Vec<(String, String, String)> = txt::WIDGETS().d().keys().into_iter().map(|w| { let (_, cat, desc) = info(&w); (fold(&format!("{} {desc} {cat}", title(&w))), cat, w.to_string()) }).collect(); let found: Vec<(&str, &str)> = q.pick(all.iter().map(|x| &x.0[..])).0.into_iter().map(|i| (&all[i].1[..], &all[i].2[..])).collect();
        for cat in ["Produktywność", "Narzędzia", "Informacje", "System", "Multimedia", "Konta", "Inne"] {
            let mut ids = found.iter().filter(|x| x.0 == cat).map(|x| x.1).peekable(); if ids.peek().is_none() { continue; } outer.addSpacing(EDGE); outer.addWidget(lbl(&cat.to_uppercase(), "seclabel")); outer.addSpacing(8); let g = QGridLayout::new(); g.setSpacing(12);
            for (i, w) in ids.enumerate() { g.addWidget_Widget_i_i(self.card(w), i as i64 / n, i as i64 % n); } for k in 0..n { g.setColumnStretch(k, 1); } outer.addLayout(g);
        }
        if found.is_empty() { outer.addSpacing(EDGE); outer.addWidget(lbl("Nic nie znaleziono.", "muted2")); } outer.addStretch_i(1); let old = self.cat_area.w.takeWidget(); self.cat_area.w.setWidget(inner); gutter(&self.cat_area.w, &outer, EDGE); if !old.is_null() { old.deleteLater(); }
    }
    pub fn fill_installed(&self) {
        for (side, c) in ["left", "right"].iter().zip(&self.cols) {
            empty(c); let ids: Vec<String> = self.store.side_order(side).into_iter().filter(|w| self.installed(w)).collect();
            for (i, wid) in ids.iter().enumerate() {
                let row = QFrame::new(); row.setObjectName(b"mrow"); let h = QHBoxLayout::new_Widget(row); h.setContentsMargins(10, 6, 6, 6); h.setSpacing(4); let ic = QLabel::new(); ic.setPixmap(&glyph(&info(wid).0).pixmap_i_i(18, 18)); h.addWidget(ic); h.addWidget_Widget_i(lbl(&title(wid), ""), 1);
                let act = |kind: &str, tip: &str, on: bool, f: fn(&WidgetMarket, &str)| {
                    let b = tool(kind, 16, 28, tip); let (me, id) = (self.weak(), wid.clone()); b.on_clicked(move |_| if let Some(m) = me.up() { f(&m, &id) }); h.addWidget(b); let sp = b.sizePolicy(); sp.setRetainSizeWhenHidden(true); b.setSizePolicy(&sp); b.setVisible(on);
                };
                act("up", "W górę", i > 0, |m, w| m.host.move_by(w, -1)); act("chev_down", "W dół", i + 1 < ids.len(), |m, w| m.host.move_by(w, 1)); act("swap", if *side == "left" { "Przenieś do prawego panelu" } else { "Przenieś do lewego panelu" }, true, |m, w| m.host.flip(w)); act("trash", "Odinstaluj", true, |m, w| m.uninstall(w)); c.addWidget(row);
            }
            if ids.is_empty() { c.addWidget(lbl_wrap("Brak widgetów – dodaj je w Katalogu.", "muted2")); } c.addStretch_i(1);
        }
        self.count();
    }
}
