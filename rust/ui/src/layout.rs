//! Wspólny układ okien i stron ustawień: grupy opcji w ramkach, wiersze, pola, płynne okna i przełączniki.
//! Jedna siatka: margines treści 24, odstęp między grupami 24, tytuł → opis 4, etykieta → pole 6, między polami 14.
use crate::{anim::*, ext::*, frame::SmoothScroll, text::*};
use luna_base::{feature_on, fit_size};
use luna_core::qt::*;
use std::{cell::{Cell, RefCell}, rc::Rc};
use Qt::{AlignmentFlag as Al, WidgetAttribute as Wa, WindowType as Wt};

unsafe extern "C" {
    fn u_opacity(_: P, _: f64); fn u_opacity_get(_: P) -> f64; fn u_gutter(_: P, _: P, _: i32); fn u_need_height(_: P, _: i32) -> i32; fn u_tree_align(_: P, _: i32, _: i32, _: i32); fn u_no_auto_default(_: P); fn u_spontaneous(_: P) -> i32; fn u_repaint(_: P);
}
/// Margines treści okien i stron ustawień.
pub const EDGE: i64 = 24;
/// Szerokość list wyboru i suwaków w prawej kolumnie ustawień.
pub const CONTROL_W: i64 = 240;
const PAD: i64 = 16;
// wartości z Qt, których nie ma w rust/qt
const WA_MOVED: i64 = 43; const WA_OPAQUE: i64 = 4; const WA_QUIT_ON_CLOSE: i64 = 76; const INPUT_TRANSPARENT: i64 = 0x80000;

// --- grupy i wiersze ---
/// Opcja znaleziona na stronie ustawień (dla wyszukiwarki).
#[derive(Clone)]
pub struct Opt { pub w: QWidget, pub title: String, pub desc: String }
thread_local! { static OPTS: RefCell<Option<Vec<Opt>>> = const { RefCell::new(None) }; }
/// Wykonuje `f` i zwraca opcje, które w tym czasie powstały.
pub fn collect_options<R>(f: impl FnOnce() -> R) -> (R, Vec<Opt>) { let old = OPTS.with(|o| o.replace(Some(vec![]))); let r = f(); (r, OPTS.with(|o| o.replace(old)).unwrap_or_default()) }
/// Zapamiętuje opcję dla wyszukiwarki ustawień (`row` i `block` robią to same).
pub fn note(w: &QWidget, title: &str, desc: &str) { if !title.is_empty() { OPTS.with(|o| if let Some(v) = o.borrow_mut().as_mut() { v.push(Opt { w: *w, title: title.into(), desc: desc.into() }) }); } }

/// Nagłówek grupy opcji (z odstępem od tego, co wyżej); następny `add_row` zaczyna pod nim nową ramkę.
pub fn section(l: &QVBoxLayout, title: &str, desc: &str) -> QLabel {
    if l.count() > 0 { l.addSpacing(EDGE); } let t = lbl(title, "grlabel"); l.addWidget(t);
    if !desc.is_empty() { l.addSpacing(4); l.addWidget(lbl_wrap(desc, "muted")); } l.addSpacing(8); t
}
/// Zwijana grupa „Więcej opcji (n)”: rzadziej zmieniane opcje. `f` dokłada wiersze do środka; liczba w nawiasie to ich liczba.
pub fn more(l: &QVBoxLayout, label: &str, f: impl FnOnce(&QVBoxLayout)) -> QWidget {
    let inner = clear(); let v = QVBoxLayout::new_Widget(inner); v.setContentsMargins(0, 8, 0, 0); v.setSpacing(0); let (_, opts) = collect_options(|| f(&v)); for o in &opts { note(&o.w, &o.title, &o.desc); }
    let b = QToolButton::new(); b.setObjectName(b"morebtn"); b.setToolButtonStyle(2 /* TextBesideIcon */); b.setIconSize(&QSize::new_i_i(16, 16)); b.setText(&format!("{label} ({})", opts.len())); b.setCheckable(true); hand(&b);
    b.setIcon(&crate::glyph("chev_right")); b.on_toggled(move |on| { b.setIcon(&crate::glyph(if on { "chev_down" } else { "chev_right" })); inner.setVisible(on); });
    l.addSpacing(10); l.addWidget_Widget_i_AlignmentFlag(b, 0, Al::AlignLeft); l.addWidget(inner); inner.hide(); set_attr(&inner, "_wiecej", b); inner
}
/// Rozwija wszystkie grupy „Więcej opcji”, w których leży `w` (wynik wyszukiwania).
pub fn unfold(w: &QWidget) { let mut p = w.parentWidget(); while !p.is_null() { if let Some(b) = get_attr::<QToolButton>(&p, "_wiecej") { b.setChecked(true); } p = p.parentWidget(); } }
/// Dodaje wiersz do ramki na końcu układu albo zaczyna nową ramkę; między wierszami jest cienka linia.
pub fn add_row(l: &QVBoxLayout, row: impl Ptr<QWidget>) {
    let last = if l.count() > 0 { l.itemAt(l.count() - 1).widget() } else { QWidget::null() };
    let fr = if !last.is_null() && get_attr::<bool>(&last, "grupa").is_some() { last } else {
        let f = QFrame::new(); f.setObjectName(b"dlgpanel"); let v = QVBoxLayout::new_Widget(f); v.setContentsMargins(1, 1, 1, 1); v.setSpacing(0); set_attr(&f, "grupa", true); l.addWidget(f); QWidget(f.0)
    };
    let v = QVBoxLayout(fr.layout().0);
    if v.count() > 0 { let h = QHBoxLayout::new(); h.setContentsMargins(PAD, 0, PAD, 0); let s = QFrame::new(); s.setObjectName(b"sep"); h.addWidget(s); v.addLayout(h); }
    v.addWidget(row);
}
fn clear() -> QWidget { let w = QWidget::new(); w.setObjectName(b"clear"); w }
/// Tytuł z opisem pod spodem; opis zawsze jest drugim elementem układu.
fn heading(title: &str, desc: &str) -> QVBoxLayout {
    let c = QVBoxLayout::new(); c.setSpacing(4); if !title.is_empty() { c.addWidget(lbl(title, "h3")); }
    let d = lbl_wrap(desc, "muted"); c.addWidget(d); if desc.is_empty() { d.hide(); } c
}
/// Wiersz: tytuł z opisem po lewej, kontrolka w prawej kolumnie (wyśrodkowana w pionie).
pub fn row(title: &str, desc: &str, control: impl Ptr<QWidget>) -> QWidget {
    let w = clear(); let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(PAD, 12, PAD, 12); h.setSpacing(PAD); h.addLayout_Layout_i(heading(title, desc), 1);
    let c = QWidget(control.p()); if !c.is_null() { h.addWidget_Widget_i_AlignmentFlag(c, 0, Al::AlignVCenter); unsafe extern "C" { fn u_name(w: P, s: *const u8, n: usize); } unsafe { u_name(c.0, title.as_ptr(), title.len()) } } note(&w, title, desc); w
}
/// Etykieta opisu w wierszu z `row` albo `switch_row`.
pub fn row_desc(row: &QWidget) -> QLabel { let h = row.layout().itemAt(0).layout(); QLabel(h.itemAt(h.count() - 1).widget().0) }
/// Wiersz z treścią pod opisem (lista, pole, przyciski): (wiersz, układ treści).
pub fn block(title: &str, desc: &str) -> (QWidget, QVBoxLayout) {
    let w = clear(); let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(PAD, 14, PAD, PAD); v.setSpacing(10);
    if !(title.is_empty() && desc.is_empty()) { v.addLayout(heading(title, desc)); } note(&w, title, desc); (w, v)
}
/// Lista wyboru do prawej kolumny ustawień.
pub fn in_column(w: impl Ptr<QWidget>) -> QWidget { let w = QWidget(w.p()); w.setFixedWidth(CONTROL_W); w }
/// Pole formularza: etykieta 6 px nad polem, 14 px odstępu od poprzedniego.
pub fn field_row(l: &QVBoxLayout, label: &str) -> QHBoxLayout {
    if l.count() > 0 { l.addSpacing(14); } l.addWidget(lbl_wrap(label, "muted2")); l.addSpacing(6); let h = QHBoxLayout::new(); h.setSpacing(8); l.addLayout(h); h
}
/// Krótkie podświetlenie wiersza (wynik wyszukiwania).
pub fn flash(row: &QWidget) {
    let o = sub_widget("Podswietlenie", *row); o.setAttribute(Wa::WA_TransparentForMouseEvents); o.setGeometry_i_i_i_i(4, 4, row.width() - 8, row.height() - 8); let a = Rc::new(Cell::new(1.0)); let b = a.clone();
    o.set_paintEvent(move |_| { let p = Pt::aa(&o); p.no_pen(); p.setBrush(&QBrush::new_Color(&rgba(255, 255, 255, (34.0 * b.get()) as i64))); p.drawRoundedRect(&rf(0.0, 0.0, o.width() as f64, o.height() as f64), 9.0, 9.0); });
    o.show(); o.raise_(); single_shot(700, move || { if !alive(o.0) { return; } let a = a.clone(); let t = Tween::new(&o, move |k| { a.set(1.0 - k); o.update(); }, 500, Some(Rc::new(move || o.deleteLater()))); t.start(); });
}

// --- przewijanie i rozmiar okien ---
/// Pasek przewijania `area` wchodzi w prawy margines układu `l` (`base` – margines bez paska).
pub fn gutter(area: &QAbstractScrollArea, l: &QLayout, base: i64) { if alive(area.0) && alive(l.0) { unsafe { u_gutter(area.0, l.0, base as i32) } } }
/// Przewijana treść okna: szerokość treści jak reszty okna, pasek w marginesie.
pub fn dialog_scroll(body: &QVBoxLayout, inner: &QWidget) -> SmoothScroll {
    let s = crate::dialog::scroll_area(inner); inner.layout().setContentsMargins(0, 0, EDGE, 0); gutter(&s.w, &inner.layout(), EDGE);
    s.w.viewport().setObjectName(b"clear"); bleed(body, &s.w, EDGE); s
}
/// Wstawia `w` do układu tak, że sięga jeszcze `px` w prawy margines okna (tam mieści się pasek przewijania).
pub fn bleed(l: &QVBoxLayout, w: &QWidget, px: i64) {
    let host = QWidget::new(); host.setObjectName(b"clear"); l.addWidget_Widget_i(host, 1); let w = *w; let p = host.parentWidget(); w.setParent(p); w.show(); set_attr(&w, "_host", host);
    let place = move || if alive(w.0) { let g = host.geometry(); w.setGeometry_i_i_i_i(g.x(), g.y(), g.width() + px, g.height()); };
    host.set_resizeEvent(move |e| { host.base_resizeEvent(e); place(); }); host.set_moveEvent(move |e| { host.base_moveEvent(e); place(); });
}
/// Wysokość potrzebna treści okna przy tej szerokości.
pub fn need_height(w: &QWidget, width: i64) -> i64 { if alive(w.0) { unsafe { u_need_height(w.0, width as i32) as i64 } } else { 0 } }
/// Dopasowuje wysokość okna do treści (`at_least` – nie mniej niż teraz), w granicach ekranu.
pub fn fit_height(w: &QWidget, at_least: bool) {
    let n = need_height(w, w.width()); let h = fit_size(w.width(), if at_least { n.max(w.height()) } else { n }).height(); if h < w.height() { w.setMinimumHeight(h.min(260)); } if h != w.height() { w.resize_i_i(w.width(), h); }
}
/// Wysokość okna z przewijaną treścią (`dialog_scroll`): widać wszystko, o ile zmieści się na ekranie.
pub fn fit_scroll(w: &QWidget, s: &SmoothScroll) {
    let inner = s.w.widget(); let n = need_height(&inner, w.width() - 2 - EDGE); let host = get_attr::<QWidget>(&s.w, "_host").map(|h| *h).unwrap_or(***s.w); host.setMinimumHeight(n); let all = need_height(w, w.width()); host.setMinimumHeight(0);
    let h = fit_size(w.width(), all).height(); w.setMinimumHeight(h.min(260)); w.resize_i_i(w.width(), h);
}
/// Wyrównanie nagłówka kolumny drzewa i jej szerokość (0 – bez zmiany).
pub fn tree_align(t: &QTreeWidget, col: i64, a: i64, width: i64) { if alive(t.0) { unsafe { u_tree_align(t.0, col as i32, a as i32, width as i32) } } }
/// Przycisk nie reaguje na Enter w polu tekstowym okna.
pub fn no_auto_default(b: &QPushButton) { if alive(b.0) { unsafe { u_no_auto_default(b.0) } } }

// --- animacje okien ---
/// „Animacje okien” włączone (i „Animacje interfejsu” też).
pub fn window_anims() -> bool { feature_on("animations") && feature_on("window_animations") }
fn opacity(w: &QWidget, v: f64) { if alive(w.0) { unsafe { u_opacity(w.0, v) } } }
/// Prawie 1: okno zostaje na Windows „warstwowe”; powrót do pełnej jedynki zmienia jego rodzaj i potrafi mignąć czernią.
const FULL: f64 = 0.999;
/// Okno otwiera się i zamyka płynnie. Wynik i zamknięcie są natychmiastowe – znika tylko obraz okna.
/// Zajmuje `showEvent` i `done` okna; kto ma własne `done`, woła `window_open` i `window_ghost` sam.
pub fn animate_window(w: &QDialog) { let w = *w; window_open(&w); w.set_done(move |r| { window_ghost(&w); w.base_done(r); }); }
pub fn window_open(w: &QDialog) {
    let w = *w;
    w.set_showEvent(move |e| {
        let on = unsafe { u_spontaneous(e.0) == 0 } && window_anims(); if on { opacity(&w, 0.0); } w.base_showEvent(e); if !on { return; }
        let (x, y) = (w.x(), w.y()); let last = Cell::new(y);   // użytkownik mógł w tym czasie przesunąć okno – wtedy zostaje tam, gdzie je ma
        let t = Tween::new(&w, move |k| {
            opacity(&w, FULL * k); let to = y + (8.0 * (1.0 - k)).round() as i64; if (w.x(), w.y()) == (x, last.get()) { if to != last.get() { last.set(to); w.move_i_i(x, to); } } else { last.set(i64::MIN); }
        }, 160, Some(Rc::new(move || w.setAttribute_WidgetAttribute_b(WA_MOVED, false))));
        set_attr(&w, "_otwieranie", t.clone()); t.start();
    });
}
/// Znikający obraz zamykanego okna (120 ms); samo okno zamyka się od razu.
pub fn window_ghost(w: &QDialog) {
    if let Some(t) = get_attr::<Tween>(w, "_otwieranie") { t.stop(false); }
    if !w.isVisible() || w.isMinimized() || !window_anims() { return; }
    let from = unsafe { u_opacity_get(w.0) }; let pm = w.grab(); let g = QWidget::new_Widget_WindowType(w.parentWidget(), Wt::Tool | Wt::FramelessWindowHint | Wt::WindowDoesNotAcceptFocus | INPUT_TRANSPARENT); subclass(&g, "Znikanie");
    for a in [Wa::WA_ShowWithoutActivating, Wa::WA_TransparentForMouseEvents, WA_OPAQUE] { g.setAttribute(a); } g.setAttribute_WidgetAttribute_b(WA_QUIT_ON_CLOSE, false);
    g.set_paintEvent(move |_| { let p = Pt::widget(&g); p.drawPixmap_i_i_Pixmap(0, 0, &pm); }); g.setGeometry_i_i_i_i(w.x(), w.y(), w.width(), w.height());
    opacity(&g, 0.0); g.show(); unsafe { u_repaint(g.0) }; opacity(&g, from.min(FULL));   // najpierw narysowany, potem widoczny – bez czarnego mignięcia
    let t = Tween::new(&g, move |k| opacity(&g, from.min(FULL) * (1.0 - k)), 120, Some(Rc::new(move || { g.hide(); g.deleteLater(); }))); t.start();
}
/// Przejście stron: `change` zmienia stronę od razu, a obraz poprzedniej strony miękko znika (140 ms).
pub fn page_fade(stack: &QStackedWidget, change: impl FnOnce()) {
    if let Some(t) = get_attr::<Tween>(stack, "_strona") { t.stop(true); }
    if !stack.isVisible() || stack.width() < 2 || !window_anims() { return change(); }
    let old = stack.currentWidget(); let pm = stack.grab(); change(); if stack.currentWidget().0 == old.0 { return; }
    let o = sub_widget("Przejscie", *stack); o.setAttribute(Wa::WA_TransparentForMouseEvents); o.setGeometry_i_i_i_i(0, 0, stack.width(), stack.height()); let a = Rc::new(Cell::new(1.0)); let b = a.clone();
    o.set_paintEvent(move |_| { let p = Pt::widget(&o); p.setOpacity(b.get()); p.drawPixmap_i_i_Pixmap(0, 0, &pm); }); o.show(); o.raise_();
    let t = Tween::new(stack, move |k| { a.set(1.0 - k); if alive(o.0) { o.update(); } }, 140, Some(Rc::new(move || if alive(o.0) { o.hide(); o.deleteLater(); }))); set_attr(stack, "_strona", t.clone()); t.start();
}

/// Przełącznik (wygląd jak obrazki z `ui_images`) z płynnym suwakiem.
pub fn switch(checked: bool, on_toggle: impl Fn(bool) + 'static) -> QCheckBox {
    let cb = QCheckBox::new(); cb.setObjectName(b"switch"); cb.setChecked(checked); cb.setFixedSize_i_i(36, 20); let at = Rc::new(Cell::new(checked as i64 as f64)); let k = at.clone();
    cb.set_paintEvent(move |_| {
        let p = Pt::aa(&QWidget(cb.0)); p.no_pen(); let k = k.get(); let mix = |a: i64, b: i64| (a as f64 + (b - a) as f64 * k).round() as i64; let gray = |v: i64| QBrush::new_Color(&rgba(v, v, v, 255));
        p.setBrush(&gray(mix(0x3a, 0xec))); p.drawRoundedRect_i_i_i_i_f_f(0, 0, 36, 20, 10.0, 10.0); p.setBrush(&gray(mix(0xbd, 0x11))); p.drawEllipse_PointF_f_f(&pf(10.0 + 16.0 * k, 10.0), 7.0, 7.0);
    });
    cb.on_toggled(move |on| {
        if let Some(t) = get_attr::<Tween>(&cb, "_suwak") { t.stop(false); } let end = on as i64 as f64;
        if cb.isVisible() && window_anims() { let (from, at) = (at.get(), at.clone()); let t = Tween::new(&cb, move |k| { at.set(from + (end - from) * k); cb.update(); }, 140, None); set_attr(&cb, "_suwak", t.clone()); t.start(); } else { at.set(end); cb.update(); }
        on_toggle(on);
    }); cb
}
