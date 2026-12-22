//! Elementy menu Luny: wiersz z kontrolkami, rzędy kafelków, pole szukania, podpis grupy.
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::Cell, rc::Rc};
use {QSizePolicyE::Policy, Qt::{ToolButtonStyle::ToolButtonTextUnderIcon, WidgetAttribute as Wa}, QToolButtonE::ToolButtonPopupMode::InstantPopup};

/// Przycisk w wierszu menu: `row.button(Chip { kind: "min", tip: "Pomniejsz", f: Some(Rc::new(…)), ..Chip::default() })`.
#[derive(Default)]
pub struct Chip<'a> { pub text: &'a str, /** Ikona z `glyph`; pusta – brak. */ pub kind: &'a str, pub tip: &'a str, pub f: Option<Rc<dyn Fn()>>, /** Some – przycisk z zaznaczeniem. */ pub checked: Option<bool> }
class! {
    /// Wiersz menu z ikoną, etykietą i własnymi kontrolkami po prawej (Powiększ, Pasek boczny).
    pub struct MenuRow(QWidget) { pub h: QHBoxLayout }
}
impl MenuRow {
    pub fn new(kind: &str, text: &str) -> MenuRow {
        let w = sub_widget("MenuRow", Nil); w.setObjectName(b"menurow");
        let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(4, 3, 12, 3); h.setSpacing(6);
        let ic = QLabel::new(); ic.setPixmap(&glyph(kind).pixmap_i_i(18, 18)); ic.setFixedSize_i_i(20, 20);
        h.addWidget(ic); h.addSpacing(2); h.addWidget(lbl(text, "")); h.addStretch_i(1); MenuRow::make(w, h)
    }
    pub fn button(&self, c: Chip) -> QToolButton {
        let b = QToolButton::new(); b.setObjectName(b"menuchip"); hand(&b);
        if !c.kind.is_empty() { b.setIcon(&glyph(c.kind)); b.setIconSize(&QSize::new_i_i(16, 16)); }
        if !c.text.is_empty() { b.setText(c.text); }
        if let Some(on) = c.checked { b.setCheckable(true); b.setChecked(on); }
        b.setToolTip(c.tip); if let Some(f) = c.f { b.on_clicked(move |_| f()); }
        self.h.addWidget(b); b
    }
}

thread_local! { static COMPACT: Cell<bool> = const { Cell::new(false) }; }
/// Dodatki kafelka menu: `Tile { tip: "Nowa karta (Ctrl+T)", ..Tile::default() }`.
pub struct Tile<'a> { /** Pusta podpowiedź – sam podpis. */ pub tip: &'a str, pub enabled: bool, pub checked: Option<bool>, /** Podmenu kafelka (wtedy funkcja nie jest używana). */ pub menu: Option<QMenu>, /** Zamiast ikony z `glyph`. */ pub icon: Option<QIcon> }
impl Default for Tile<'_> { fn default() -> Self { Tile { tip: "", enabled: true, checked: None, menu: None, icon: None } } }
class! {
    /// Rząd kafelków w menu Luny (styl kafelków ekranu głównego): ikona + krótki podpis; kliknięcie zamyka menu.
    pub struct MenuTiles(QWidget) { pub menu: QMenu, pub h: QHBoxLayout }
}
impl MenuTiles {
    /// Niższe kafelki, gdy menu nie mieści się pod przyciskiem (Browser.show_burger).
    pub fn set_compact(on: bool) { COMPACT.with(|c| c.set(on)); }
    pub fn compact() -> bool { COMPACT.with(|c| c.get()) }
    pub fn new(menu: &QMenu) -> MenuTiles {
        let w = sub_widget("MenuTiles", Nil); w.setObjectName(b"clear"); let m = if Self::compact() { 2 } else { 4 };
        let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(2, m, 2, m); h.setSpacing(6); MenuTiles::make(w, *menu, h)
    }
    pub fn tile(&self, kind: &str, text: &str, f: impl Fn() + 'static, o: Tile) -> QToolButton {
        let b = QToolButton::new(); b.setObjectName(b"menutile"); b.setIcon(&o.icon.unwrap_or_else(|| glyph_c(kind, "#d6d6d6"))); b.setIconSize(&QSize::new_i_i(20, 20));
        b.setText(text); b.setToolButtonStyle(ToolButtonTextUnderIcon); b.setFixedHeight(if Self::compact() { 50 } else { 62 });
        b.setSizePolicy_Policy_Policy(Policy::Expanding, Policy::Fixed);
        b.setToolTip(if o.tip.is_empty() { text } else { o.tip }); hand(&b); b.setEnabled(o.enabled);
        b.on_pressed(|| ui_sound("click", 0.6, 0));
        if let Some(on) = o.checked { b.setCheckable(true); b.setChecked(on); }
        let m = self.menu;
        if let Some(sub) = o.menu {   // kafelek z podmenu (np. Historia, Zakładki): wybór zamyka też całe menu Luny
            b.setMenu(sub); b.setPopupMode(InstantPopup); b.setStyleSheet("QToolButton::menu-indicator { image:none; width:0; }"); sub.on_triggered(move |_| { m.close(); });
        } else { let f = Rc::new(f); b.on_clicked(move |_| { m.close(); let f = f.clone(); single_shot(0, move || f()); }); }
        self.h.addWidget(b); b
    }
}

/// Pierwszy wiersz menu Luny: „Szukaj poleceń i ustawień” – otwiera paletę poleceń (Ctrl+K).
pub fn menu_search(f: impl Fn() + 'static) -> QFrame {
    let w = QFrame::new(); subclass(&w, "MenuSearch"); w.setObjectName(b"menusearchrow"); hand(&w); w.setAttribute(Wa::WA_Hover);
    let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(10, 7, 10, 7); h.setSpacing(8);
    let ic = QLabel::new(); ic.setPixmap(&glyph_c("search", "#8c8c8c").pixmap_i_i(16, 16)); h.addWidget(ic);
    h.addWidget_Widget_i(lbl("Szukaj poleceń i ustawień…", "muted2"), 1); h.addWidget(lbl("Ctrl+K", "muted"));
    w.set_mouseReleaseEvent(move |e| if e.button() == Qt::MouseButton::LeftButton { f(); }); w
}
/// Podpis grupy w menu (zamiast samej kreski) – łatwiej znaleźć opcję.
pub fn menu_section(menu: &QMenu, text: &str) -> QWidgetAction {
    let w = QLabel::new_s(&text.to_uppercase()); w.setObjectName(b"menusec"); let a = menu_row_action(menu, &w); a.setEnabled(false); a
}
pub fn menu_row_action(menu: &QMenu, row: &QWidget) -> QWidgetAction { let a = QWidgetAction::new(menu); a.setDefaultWidget(row); menu.addAction_Action(a); a }
