//! Wiersze list w oknach Luny i pusty stan listy.
use crate::{ext::*, icons::glyph_c, text::*};
use luna_base::txt::{ROW_HEAD, ROW_INDENT, ROW_PROG, ROW_SIDE, ROW_SUB};
use luna_core::{qt::*, *};
use Qt::{AlignmentFlag as Al, ItemDataRole as Role, TextElideMode::ElideRight};

fn font_step(f: &QFont, n: i64) -> QFont {
    let f = QFont::new_Font(f);
    if f.pixelSize() > 0 { f.setPixelSize((f.pixelSize() - n).max(9)); } else if f.pointSizeF() > 0.0 { f.setPointSizeF((f.pointSizeF() - n as f64 * 0.75).max(7.0)); }
    f
}
fn text(i: &QModelIndex, role: i64) -> String { i.data_i(role).as_str().unwrap_or("").to_owned() }
fn truthy(i: &QModelIndex, role: i64) -> bool { V::from(i.data_i(role)).truthy() }
/// Wspólny wygląd wierszy list w oknach Luny: ikona w zaokrąglonym kafelku, tytuł, szara druga linia,
/// tekst po prawej, opcjonalny pasek postępu; nagłówki grup małymi literami kapitalikami. (`RowDelegate`)
pub fn row_delegate(parent: impl Ptr<QObject>) -> QStyledItemDelegate {
    let d = QStyledItemDelegate::new_Object(parent);
    d.set_sizeHint(|_o, i| QSize::new_i_i(0, if truthy(&i, ROW_HEAD) { 34 } else if truthy(&i, ROW_SUB) { 54 } else { 40 }));
    d.set_paint(|p, o, i| { p.save(); paint_row(&p, &o, &i); p.restore(); }); d
}
fn paint_row(p: &QPainter, o: &QStyleOptionViewItem, i: &QModelIndex) {
    let fill = |c: &str| p.setBrush(&brush(c)); let ink = |c: &str| p.setPen(&col(c));
    p.setRenderHint(QPainterE::RenderHint::Antialiasing); p.setPen_PenStyle(Qt::PenStyle::NoPen);
    let r = QRectF::new_Rect(&o.rect()).adjusted(2.0, 1.0, -2.0, -1.0); let title = text(i, Role::DisplayRole); let base = o.font();
    if truthy(i, ROW_HEAD) {
        let f = font_step(&base, 2); f.setBold(true); f.setLetterSpacing(QFontE::SpacingType::AbsoluteSpacing, 0.6); p.setFont(&f); ink("#7d7d7d");
        p.drawText_RectF_i_s(&r.adjusted(12.0, 8.0, -12.0, 0.0), Al::AlignLeft | Al::AlignVCenter, &title.to_uppercase()); return;
    }
    let st = o.state(); let (sel, hov) = (st & QStyleE::StateFlag::State_Selected != 0, st & QStyleE::StateFlag::State_MouseOver != 0);
    if sel || hov { fill(if sel { "#2a2a2a" } else { "#1a1a1a" }); p.drawRoundedRect(&r, 9.0, 9.0); }
    let mut x = r.left() + 10.0 + i.data_i(ROW_INDENT).as_f64().unwrap_or(0.0); let mid = r.center().y();
    let ic = i.icon(Role::DecorationRole);
    if !ic.isNull() {
        let tile = rf(x, mid - 15.0, 30.0, 30.0); fill(if sel { "#333333" } else { "#1e1e1e" }); p.drawRoundedRect(&tile, 8.0, 8.0);
        ic.paint(p, &tile.adjusted(7.0, 7.0, -7.0, -7.0).toRect()); x += 42.0;
    }
    let mut right = r.right() - 12.0; let side = text(i, ROW_SIDE); let small = font_step(&base, 1); let sm = QFontMetrics::new(&small);
    if !side.is_empty() {
        let sw = (sm.horizontalAdvance(&side) + 2) as f64; p.setFont(&small); ink("#8c8c8c");
        p.drawText_RectF_i_s(&rf(right - sw, r.top(), sw, r.height()), Al::AlignRight | Al::AlignVCenter, &side); right -= sw + 16.0;
    }
    let tf = QFont::new_Font(&base); if let Some(b) = i.font_bold() { tf.setBold(b); }
    let fm = QFontMetrics::new(&tf); let w = (right - x).max(10.0); let sub = text(i, ROW_SUB);
    p.setFont(&tf); p.setPen(&i.foreground().unwrap_or_else(|| col(if sel { "#ffffff" } else { "#e4e4e4" }))); let l = Al::AlignLeft | Al::AlignVCenter;
    if !sub.is_empty() {
        let (h, sh) = (fm.height() as f64, sm.height() as f64); let y = mid - (h + 2.0 + sh) / 2.0;
        p.drawText_RectF_i_s(&rf(x, y, w, h), l, &fm.elidedText(&title, ElideRight, w as i64));
        p.setFont(&small); ink(if sel { "#9a9a9a" } else { "#858585" });
        p.drawText_RectF_i_s(&rf(x, y + h + 2.0, w, sh), l, &sm.elidedText(&sub, ElideRight, w as i64));
    } else { p.drawText_RectF_i_s(&rf(x, r.top(), w, r.height()), l, &fm.elidedText(&title, ElideRight, w as i64)); }
    if let Some(v) = i.data_i(ROW_PROG).as_f64() {
        let bw = r.right() - 12.0 - x; let top = r.bottom() - 6.0;
        fill("#2a2a2a"); p.drawRoundedRect(&rf(x, top, bw, 3.0), 1.5, 1.5); fill("#ececec"); p.drawRoundedRect(&rf(x, top, bw * v.clamp(0.0, 1.0), 3.0), 1.5, 1.5);
    }
}
/// Lista w stylu okien Luny; `multi` – zaznaczanie wielu wierszy.
pub fn row_list(multi: bool) -> QListWidget {
    let l = QListWidget::new(); l.setObjectName(b"histlist"); l.viewport().setAutoFillBackground(false);
    l.setItemDelegate(row_delegate(l)); l.setMouseTracking(true); l.setUniformItemSizes(false);
    l.setVerticalScrollMode(QAbstractItemViewE::ScrollMode::ScrollPerPixel); l.setFrameShape(QFrameE::Shape::NoFrame);
    if multi { l.setSelectionMode(QAbstractItemViewE::SelectionMode::ExtendedSelection); } l
}
/// Dodatki do wiersza listy: `row_item("Tytuł", Row { sub: "opis", side: "12:30", ..Row::default() })`.
#[derive(Default)]
pub struct Row<'a> { /** Druga (szara) linia. */ pub sub: &'a str, /** Krótki tekst po prawej (godzina, rozmiar, stan). */ pub side: &'a str, pub icon: Option<QIcon>, /** Dane pod UserRole. */ pub data: V, pub tip: &'a str, /** Wcięcie w pikselach. */ pub indent: i64 }
pub fn row_item(title: &str, r: Row) -> QListWidgetItem {
    let it = QListWidgetItem::new_s(title); if let Some(i) = &r.icon { it.setIcon(i); }
    if !r.sub.is_empty() { it.setData(ROW_SUB, &r.sub.into()); } if !r.side.is_empty() { it.setData(ROW_SIDE, &r.side.into()); }
    if r.indent != 0 { it.setData(ROW_INDENT, &r.indent.into()); } if !r.data.is_null() { it.setData(Role::UserRole, &r.data.json()); }
    if !r.tip.is_empty() { it.setToolTip(r.tip); } it
}
/// Szukanie na żywo w liście: `f` rusza po krótkiej przerwie w pisaniu, a po wyczyszczeniu pola od razu – lista nie powstaje od nowa przy każdej literze.
pub fn live_search(e: &QLineEdit, f: impl Fn() + 'static) {
    let t = QTimer::new_Object(*e); t.setSingleShot(true); let f = std::rc::Rc::new(f); let g = f.clone(); t.on_timeout(move || g());
    e.on_textChanged(move |s| if s.is_empty() { t.stop(); f() } else { t.start_i(80) });
}
/// Nagłówek grupy (dzień, strona).
pub fn head_item(text: &str) -> QListWidgetItem { let it = QListWidgetItem::new_s(text); it.setData(ROW_HEAD, &true.into()); it.setFlags(Qt::ItemFlag::NoItemFlags); it }

class! {
    /// Pusty stan listy: ikona w kółku, tytuł i podpowiedź, co zrobić.
    pub struct EmptyState(QWidget) { pub t: QLabel, pub h: QLabel }
}
impl EmptyState {
    pub fn new(kind: &str, title: &str, hint: &str) -> EmptyState {
        let w = sub_widget("EmptyState", Nil); let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(28, 28, 28, 28); v.setSpacing(4); v.addStretch_i(1);
        let ring = QLabel::new(); ring.setObjectName(b"emptyicon"); ring.setFixedSize_i_i(56, 56); ring.setAlignment(Al::AlignCenter);
        ring.setPixmap(&glyph_c(kind, "#8c8c8c").pixmap_i_i(26, 26)); v.addWidget_Widget_i_AlignmentFlag(ring, 0, Al::AlignHCenter); v.addSpacing(10);
        let t = lbl(title, "h3"); t.setAlignment(Al::AlignCenter); v.addWidget(t);
        let h = lbl_wrap(hint, "muted2"); h.setAlignment(Al::AlignCenter); v.addWidget(h); h.setVisible(!hint.is_empty()); v.addStretch_i(2);
        EmptyState::make(w, t, h)
    }
    pub fn set_text(&self, title: &str, hint: &str) { self.t.setText(title); self.h.setText(hint); self.h.setVisible(!hint.is_empty()); }
}
