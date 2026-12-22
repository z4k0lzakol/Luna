//! Zaznaczanie fragmentu ekranu.
use luna_core::{qt::*, *};
use luna_ui::*;
use std::cell::RefCell;

class! {
    /// Zaznaczanie fragmentu strony myszą na nieruchomym zrzucie (Esc – anuluj). Zamknięte okno usuwa ten, kto je utworzył (`w.deleteLater()`).
    pub struct RegionPicker(QWidget) { pm: QPixmap, a: RefCell<Option<QPoint>>, b: RefCell<Option<QPoint>>, pub picked: Signal<QPixmap> }
}
impl RegionPicker {
    pub fn new(pm: &QPixmap, rect: &QRect) -> RegionPicker {
        use Qt::WindowType as Wt;
        let w = QWidget::new_Widget_WindowType(Nil, Wt::FramelessWindowHint | Wt::Tool | Wt::WindowStaysOnTopHint); subclass(&w, "RegionPicker");
        w.setGeometry(rect); w.setCursor(&cursor(Qt::CursorShape::CrossCursor)); w.setMouseTracking(true);
        let me = RegionPicker::make(w, pm.clone(), RefCell::default(), RefCell::default(), Signal::new());
        w.set_paintEvent(bind!(me, |_| me.paint()));
        w.set_mousePressEvent(bind!(me, |e| { let p = e.position().toPoint(); *me.a.borrow_mut() = Some(p.clone()); *me.b.borrow_mut() = Some(p); me.w.update(); }));
        w.set_mouseMoveEvent(bind!(me, |e| if me.a.borrow().is_some() && e.buttons() & Qt::MouseButton::LeftButton != 0 { *me.b.borrow_mut() = Some(e.position().toPoint()); me.w.update(); }));
        w.set_mouseReleaseEvent(bind!(me, |_| me.release()));
        w.set_keyPressEvent(bind!(me, |e| if e.key() == Qt::Key::Key_Escape { me.w.close(); })); me
    }
    /// Zaznaczenie (puste, gdy nic nie zaznaczono).
    pub fn sel(&self) -> QRect { match (&*self.a.borrow(), &*self.b.borrow()) { (Some(a), Some(b)) => QRect::new_Point_Point(a, b).normalized(), _ => QRect::new() } }
    fn paint(&self) {
        let p = Pt::widget(&self.w); let all = self.w.rect(); p.drawPixmap_Rect_Pixmap(&all, &self.pm);
        p.fillRect_Rect_Color(&all, &rgba(0, 0, 0, 120)); let s = self.sel();
        if !s.isEmpty() {
            let d = self.pm.devicePixelRatio();
            p.drawPixmap_RectF_Pixmap_RectF(&QRectF::new_Rect(&s), &self.pm, &rf(s.x() as f64 * d, s.y() as f64 * d, s.width() as f64 * d, s.height() as f64 * d));
            p.setPen_Pen(&pen(&col("#ffffff"), 1.0)); p.drawRect_Rect(&s.adjusted(0, 0, -1, -1));
            p.pen("#ffffff"); p.drawText_i_i_s(s.x() + 4, 14.max(s.y() - 6), &format!("{} × {}", s.width(), s.height()));
        } else { p.pen("#e6e6e6"); p.drawText_Rect_i_s(&all, Qt::AlignmentFlag::AlignCenter, "Zaznacz myszą fragment strony  ·  Esc – anuluj"); }
    }
    fn release(&self) {
        let s = self.sel(); self.w.close();
        if s.width() > 4 && s.height() > 4 {
            let d = self.pm.devicePixelRatio(); let k = |x: i64| (x as f64 * d) as i64;
            let out = self.pm.copy_Rect(&QRect::new_i_i_i_i(k(s.x()), k(s.y()), k(s.width()), k(s.height())));
            out.setDevicePixelRatio(d); self.picked.emit(out);
        }
    }
}
