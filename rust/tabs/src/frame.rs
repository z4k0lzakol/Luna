//! Tło okna bez ramki systemowej i pasek tytułu.
use crate::ext::system_resize;
use luna_core::{qt::*, *};
use luna_ui::*;
use Qt::{CursorShape as Cs, Edge, MouseButton as Mb, WidgetAttribute::WA_StyledBackground};

/// Wąski margines `Frame` do zmiany rozmiaru okna.
pub const FRAME_M: i64 = 6;
/// Krawędzie okna (`Qt::Edge`) w danym miejscu tła; 0 – środek albo okno zmaksymalizowane.
pub fn frame_edges(f: &QWidget, pos: &QPoint) -> i64 {
    let w = f.window(); if w.isMaximized() || w.isFullScreen() { return 0; } let (x, y, mut e) = (pos.x(), pos.y(), 0);
    if x <= FRAME_M { e |= Edge::LeftEdge; } if x >= f.width() - FRAME_M { e |= Edge::RightEdge; }
    if y <= FRAME_M { e |= Edge::TopEdge; } if y >= f.height() - FRAME_M { e |= Edge::BottomEdge; } e
}
/// Kształt kursora dla krawędzi; None – zwykły.
pub fn edge_cursor(e: i64) -> Option<i64> {
    let (l, t) = (e & Edge::LeftEdge != 0, e & Edge::TopEdge != 0); let (h, v) = (l || e & Edge::RightEdge != 0, t || e & Edge::BottomEdge != 0);
    match (h, v) { (true, true) => Some(if l == t { Cs::SizeFDiagCursor } else { Cs::SizeBDiagCursor }), (true, _) => Some(Cs::SizeHorCursor), (_, true) => Some(Cs::SizeVerCursor), _ => None }
}
/// Tło okna bez ramki systemowej; wąski margines służy do zmiany rozmiaru okna (`Frame`).
pub fn window_frame() -> QWidget {
    let w = sub_widget("Frame", Nil); w.setObjectName(b"frame"); w.setMouseTracking(true); w.setAttribute(WA_StyledBackground);
    w.set_mouseMoveEvent(move |ev| match edge_cursor(frame_edges(&w, &ev.position().toPoint())) { Some(c) => w.setCursor(&cursor(c)), None => w.unsetCursor() });
    w.set_mousePressEvent(move |ev| { let e = frame_edges(&w, &ev.position().toPoint()); if ev.button() == Mb::LeftButton && e != 0 { system_resize(&w, e); } }); w
}
class! {
    /// Pasek kart pełni też rolę paska tytułu: przeciąganie okna, dwuklik = maksymalizacja.
    pub struct TitleStrip(QWidget) { /** Środkowy przycisk na pustym miejscu – nowa karta. */ pub middle_new: Signal }
}
impl TitleStrip {
    pub fn new() -> TitleStrip {
        let w = sub_widget("TitleStrip", Nil); w.setObjectName(b"strip"); w.setAttribute(WA_StyledBackground); let me = TitleStrip::make(w, Signal::new());
        w.set_mousePressEvent(bind!(me, |e| if e.button() == Mb::MiddleButton { me.middle_new.emit(()) } else if e.button() == Mb::LeftButton { me.w.window().system_move(); }));
        w.set_mouseDoubleClickEvent(move |_| { let t = w.window(); if t.isMaximized() { t.showNormal() } else { t.showMaximized() } }); me
    }
}
impl Default for TitleStrip { fn default() -> Self { TitleStrip::new() } }
