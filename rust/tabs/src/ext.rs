//! Drobne dodatki do Qt (cpp/dodatki.cpp) i pomocnicze używane w kilku miejscach.
use crate::*;
use luna_core::qt::*;
use std::{cell::RefCell, rc::Rc};

unsafe extern "C" {
    fn t_system_resize(_: P, _: i32) -> i32; fn t_get_text(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn t_local_epoch(_: i64, _: i32) -> i64; fn t_loading(_: P) -> i32;
}
/// `windowHandle().startSystemResize(krawędzie)`
pub(crate) fn system_resize(w: &QWidget, edges: i64) -> bool { alive(w.0) && unsafe { t_system_resize(w.0, edges as i32) != 0 } }
/// `QInputDialog.getText(parent, tytuł, etykieta, text=…)`; None – anulowano.
pub(crate) fn get_text(parent: &QWidget, title: &str, label: &str, text: &str) -> Option<String> {
    let p = unsafe { t_get_text(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), text.as_ptr(), text.len()) }; if p.is_null() { None } else { Some(take_str(p)) }
}
/// Czy strona właśnie się wczytuje.
pub fn page_loading(p: &QWebEnginePage) -> bool { alive(p.0) && unsafe { t_loading(p.0) != 0 } }
pub(crate) fn local_epoch(day: i64, sec: i64) -> i64 { unsafe { t_local_epoch(day, sec as i32) } }

/// Okno trzymane przez widżet. Puszczane, gdy widżet znika – nawet jeśli ktoś trzyma jeszcze jego uchwyt (bez cykli Rc).
#[derive(Clone, Default)]
pub struct Br(Rc<RefCell<Option<Rc<dyn TabBrowser>>>>);
impl Br {
    pub(crate) fn new(b: Rc<dyn TabBrowser>, w: &QObject) -> Br { let me = Br(Rc::new(RefCell::new(Some(b)))); let m = me.clone(); w.on_destroyed(move |_| { let old = m.0.take(); drop(old); }); me }
    pub fn get(&self) -> Option<Rc<dyn TabBrowser>> { self.0.borrow().clone() }
}
/// `w.style().unpolish(w); w.style().polish(w)`: styl zależny od właściwości.
pub(crate) fn repolish(w: &QWidget) { w.style().unpolish(w); w.style().polish(w); }
/// Prostokąt z inną wartością krawędzi – `QRectF(lewa, góra, szerokość, wysokość)`.
pub(crate) fn no_brush(p: &QPainter) { p.setBrush_BrushStyle(Qt::BrushStyle::NoBrush); }

/// Pomocnicze tylko dla testów (examples/).
#[doc(hidden)] pub mod testy {
    use luna_core::qt::*;
    unsafe extern "C" {
        fn t_send(_: P, _: P); fn t_flush(); fn t_count(_: P) -> i32; fn t_close_button(_: P, _: i32) -> P; fn t_enter(_: i32, _: i32) -> P; fn t_leave_drag() -> P;
        fn t_drag(_: P, _: i32, _: i32, _: i32, _: *const u8, _: usize, _: *const u8, _: usize, _: *mut i32); fn t_group(_: P, _: i32, _: i32); fn t_tool_button(_: P, _: i32) -> P;
        fn t_visual(_: P, _: P) -> P; fn t_scroll_y(_: P) -> i32; fn t_history(_: P, _: i32) -> i32; fn t_lifecycle(_: P) -> i32; fn t_actions(_: P) -> P; fn t_trigger(_: P, _: i32); fn t_popup_menu() -> P;
        fn t_handle(_: P, _: i32) -> P; fn t_tree(_: P) -> P; fn t_tree_info(_: P) -> P; fn t_setup(); fn t_props(_: P) -> P; fn t_item_clicked(_: P, _: i32); 
    }
    pub fn send(o: &QObject, e: P) { if alive(o.0) { unsafe { t_send(o.0, e) } } }
    pub fn flush_deletes() { unsafe { t_flush() } }
    pub fn children(o: &QObject) -> i64 { unsafe { t_count(o.0) as i64 } }
    pub fn close_button(bar: &QTabBar, i: i64) -> QToolButton { QToolButton(unsafe { t_close_button(bar.0, i as i32) }) }
    pub fn enter(w: &QWidget, x: i64, y: i64) { unsafe { t_send(w.0, t_enter(x as i32, y as i32)) } }
    pub fn drag_leave(w: &QWidget) { unsafe { t_send(w.0, t_leave_drag()) } }
    /// 60 wejście, 61 ruch, 63 upuszczenie; wynik – czy przyjęte.
    pub fn drag(w: &QWidget, kind: i32, x: i64, y: i64, mime: &str, data: &[u8]) -> bool { let mut r = 0; unsafe { t_drag(w.0, kind, x as i32, y as i32, mime.as_ptr(), mime.len(), data.as_ptr(), data.len(), &mut r) } r != 0 }
    pub fn menu_at(w: &QWidget, x: i64, y: i64) { unsafe { t_group(w.0, x as i32, y as i32) } }
    pub fn tool_buttons(w: &QWidget) -> Vec<QToolButton> { (0..).map(|i| QToolButton(unsafe { t_tool_button(w.0, i) })).take_while(|b| !b.is_null()).collect() }
    pub fn tree_rect(t: &QTreeWidget, i: &QTreeWidgetItem) -> QRect { QRect(unsafe { t_visual(t.0, i.0) }) }
    pub fn scroll_y(p: &QWebEnginePage) -> i64 { unsafe { t_scroll_y(p.0) as i64 } }
    pub fn history_back(p: &QWebEnginePage) -> i64 { unsafe { t_history(p.0, 1) as i64 } }
    /// 0 – aktywna, 1 – wstrzymana, 2 – uśpiona
    pub fn lifecycle(p: &QWebEnginePage) -> i64 { unsafe { t_lifecycle(p.0) as i64 } }
    /// „tekst|-1” / „tekst|1” kolejnych pozycji menu.
    pub fn actions(m: &QMenu) -> Vec<String> { take_str(unsafe { t_actions(m.0) }).split('\n').filter(|s| !s.is_empty()).map(str::to_owned).collect() }
    pub fn trigger(m: &QMenu, i: i64) { unsafe { t_trigger(m.0, i as i32) } }
    pub fn split_handle(s: &QSplitter, i: i64) -> QWidget { QWidget(unsafe { t_handle(s.0, i as i32) }) }
    /// Pozycje drzewa z góry na dół (dwa poziomy); `tree_info` – „1|podpowiedź”, gdy rozwinięta.
    pub fn tree_items(t: &QTreeWidget) -> Vec<QTreeWidgetItem> { take_list(unsafe { t_tree(t.0) }).into_iter().map(QTreeWidgetItem).collect() }
    pub fn tree_info(i: &QTreeWidgetItem) -> (bool, String) { let s = take_str(unsafe { t_tree_info(i.0) }); (s.starts_with('1'), s[2..].into()) }
    pub fn loading(p: &QWebEnginePage) -> bool { super::page_loading(p) }
    /// Kursor w polach bez migania.
    pub fn setup() { unsafe { t_setup() } }
    pub fn item_clicked(l: &QListWidget, i: i64) { unsafe { t_item_clicked(l.0, i as i32) } }
    /// (ukryty, lewy margines, kształt kursora, podpowiedź)
    pub fn props(w: &QWidget) -> (bool, i64, i64, String) { let s = take_str(unsafe { t_props(w.0) }); let v: Vec<&str> = s.splitn(4, '|').collect(); (v[0] == "1", v[1].parse().unwrap_or(-1), v[2].parse().unwrap_or(-1), v[3].into()) }
    pub fn popup_menu() -> QMenu { QMenu(unsafe { t_popup_menu() }) }
}
