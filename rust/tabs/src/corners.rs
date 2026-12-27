//! Zaokrąglone rogi strony WWW.
use luna_base::txt::{PAGE_GAP, PANE_LINE};
use luna_core::{qt::*, *};
use luna_page::{living, WebView};
use luna_ui::*;
use std::cell::{Cell, OnceCell};
use {QEventE::Type as Et, Qt::WidgetAttribute as Wa};

class! {
    /// Zaokrąglone rogi strony WWW (wygląd „karty” jak w filmie pokazowym). Silnik stron nie daje się przyciąć
    /// wygładzoną maską, więc na rogach leżą cztery maleńkie nakładki malujące tło odstępu poza łukiem.
    /// Pojedyncza strona – wszystkie rogi; strona w podziale ekranu – tylko dolne (u góry jest nagłówek ramki).
    pub struct PageCorners(QObject) { pub view: QWidget, radius: Cell<i64>, corners: OnceCell<[QWidget; 4]>, edges: OnceCell<[QWidget; 4]> }
}
/// Kolejność narożników i krawędzi: góra-lewo, góra-prawo, dół-lewo, dół-prawo; góra, dół, lewa, prawa.
const START: [i64; 4] = [90, 0, 180, 270];
fn cover(view: &QWidget, class: &str) -> QWidget {
    let w = sub_widget(class, *view); w.setAttribute(Wa::WA_TransparentForMouseEvents);
    if class == "_Corner" { w.setAttribute(Wa::WA_NoSystemBackground); } w.setFocusPolicy(Qt::FocusPolicy::NoFocus); w
}
impl PageCorners {
    /// Zakłada rogi na widok strony (`view._corners`).
    pub fn new(view: &QWidget) -> PageCorners {
        let o = QObject::new_Object(view); let me = PageCorners::make(o, *view, Cell::new(12), OnceCell::new(), OnceCell::new());
        let c = [0, 1, 2, 3].map(|i| { let w = cover(view, "_Corner"); w.set_paintEvent(bind!(me, |_e| me.paint_corner(&w, i))); w });
        let e = [0; 4].map(|_| { let w = cover(view, "_Edge"); w.set_paintEvent(move |_| Pt::widget(&w).fillRect_Rect_Color(&w.rect(), &col(PANE_LINE))); w });   // cienka obwódka ramki strony (1 px) wzdłuż krawędzi widoku
        let _ = (me.corners.set(c), me.edges.set(e)); set_attr(view, "_corners", me.weak());
        o.set_eventFilter(bind!(me => false, |_o, e| {
            if [Et::Resize, Et::Show, Et::ParentChange, Et::ChildAdded].contains(&e.type_()) { let me = me.clone(); single_shot(0, bind!(me, | | me.place())); }   // ChildAdded: silnik dokłada własny widok renderujący – rogi muszą być nad nim
            false
        }));
        view.installEventFilter(o); me.place(); me
    }
    /// `getattr(view, "_corners", None)`
    pub fn of(view: &WebView) -> Option<PageCorners> { if !living(view.w.0) { return None; } get_attr::<W<PageCorners>>(&view.w, "_corners").and_then(|c| c.up()) }
    fn side(&self) -> Option<QWidget> { Some(self.view.parentWidget()).filter(|p| !p.is_null() && p.objectName() == "splitside") }
    /// Cztery rogi i cztery krawędzie (do testów).
    #[doc(hidden)] pub fn parts(&self) -> Vec<QWidget> { self.corners.get().into_iter().chain(self.edges.get()).flatten().copied().collect() }
    pub fn in_split(&self) -> bool { self.side().is_some() }
    pub fn border(&self) -> QColor { col(if self.side().is_some_and(|p| V::from(p.property("active")).truthy()) { "#4a4a4a" } else { PANE_LINE }) }
    pub fn gap(&self) -> &'static str { if let Some(g) = get_attr::<&'static str>(&self.view, "_gap") { *g } else if self.in_split() { "#141414" } else { PAGE_GAP } }
    pub fn place(&self) {
        let (Some(c), Some(e)) = (self.corners.get(), self.edges.get()) else { return }; let v = self.view;
        let split = self.in_split(); let r = if split { 11 } else { 12 }; self.radius.set(r);
        let on = !get_attr::<bool>(&v, "no_corners").is_some_and(|x| *x); let (w, h) = (v.width(), v.height());
        for (i, (c, (x, y))) in c.iter().zip([(0, 0), (w - r, 0), (0, h - r), (w - r, h - r)]).enumerate() {
            let vis = on && !(split && i < 2); c.setGeometry_i_i_i_i(x, y, r, r); c.setVisible(vis); if vis { c.raise_(); c.update(); }
        }
        // obwódka tylko pojedynczej strony (strona podziału ma ramkę z nagłówkiem)
        for (e, (x, y, a, b)) in e.iter().zip([(r, 0, w - 2 * r, 1), (r, h - 1, w - 2 * r, 1), (0, r, 1, h - 2 * r), (w - 1, r, 1, h - 2 * r)]) {
            let vis = on && !split && w > 2 * r && h > 2 * r; e.setGeometry_i_i_i_i(x, y, a, b); e.setVisible(vis); if vis { e.raise_(); }
        }
    }
    /// Jeden narożnik: maluje tło odstępu poza łukiem (i ewentualnie łuk ramki).
    fn paint_corner(&self, wd: &QWidget, i: usize) {
        let r = self.radius.get() as f64; let p = Pt::aa(wd); let (left, top) = (i % 2 == 0, i < 2);
        // okrąg narożnika: środek w wewnętrznym rogu kwadratu r×r
        let (cx, cy) = (if left { r } else { 0.0 }, if top { r } else { 0.0 });
        let outer = QPainterPath::new(); outer.addRect(&rf(-2.0, -2.0, r + 4.0, r + 4.0));   // poza krawędź: bez jasnej linii przy skalowaniu
        let circ = QPainterPath::new(); circ.addEllipse_PointF_f_f(&pf(cx, cy), r, r); let area = outer.subtracted(&circ);
        let stars = (!self.in_split() && bg_mode() == "stars").then(|| bg_frame_of(wd)).flatten().and_then(|f| { let k = f.key.borrow().clone(); bg_entry(k.as_ref()).map(|e| (f, e.0)) });
        if let Some((f, pm)) = stars {
            let pos = wd.mapTo(f.w, &QPoint::new_i_i(0, 0)); p.save(); p.setClipPath(&area); let d = pm.devicePixelRatio();
            p.drawPixmap_RectF_Pixmap_RectF(&rf(0.0, 0.0, r, r), &pm, &rf(pos.x() as f64 * d, pos.y() as f64 * d, r * d, r * d)); p.restore();
        } else { p.fillPath(&area, &brush(self.gap())); }
        p.setPen_Pen(&pen(&self.border(), 1.0)); crate::ext::no_brush(&p);
        p.drawArc(&rf(cx - r + 0.5, cy - r + 0.5, 2.0 * r - 1.0, 2.0 * r - 1.0), START[i] * 16, 90 * 16);
    }
}
