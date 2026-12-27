//! Logo, ikony paska (`glyph`), kafelki aplikacji (`make_icon`), logo usług – odpowiednik ikon z luna.py.
use crate::{brands::brand_svg, ext::*};
use luna_base::{icon_path, strip};
use luna_core::qt::*;
use std::{cell::OnceCell, f64::consts::PI};
use QPainterE::RenderHint::{Antialiasing, SmoothPixmapTransform};

static LOGO: &[u8] = include_bytes!("../dane/logo.png");
fn logo_src() -> QPixmap { thread_local! { static L: OnceCell<QPixmap> = const { OnceCell::new() }; } L.with(|l| l.get_or_init(|| { let pm = QPixmap::new(); pm.loadFromData(LOGO); pm }).clone()) }
const KEEP: i64 = Qt::AspectRatioMode::KeepAspectRatio;
const SMOOTH: i64 = Qt::TransformationMode::SmoothTransformation;
/// Logo w podanym rozmiarze logicznym (ostre na ekranach HiDPI).
pub fn logo_pixmap(size: i64) -> QPixmap { let pm = logo_src().scaled_i_i_AspectRatioMode_TransformationMode(size * 2, size * 2, KEEP, SMOOTH); pm.setDevicePixelRatio(2.0); pm }
/// Logo Luny zamiast ikony strony, która jej nie ma (i na karcie, w której dopiero się szuka).
pub fn site_logo() -> QIcon {
    thread_local!(static L: std::cell::RefCell<Option<QIcon>> = const { std::cell::RefCell::new(None) });
    L.with(|l| l.borrow_mut().get_or_insert_with(|| QIcon::new_Pixmap(&logo_src().scaled_i_i_AspectRatioMode_TransformationMode(128, 128, KEEP, SMOOTH))).clone())
}
/// Logo w dokładnym rozmiarze w pikselach (niezależnie od skali ekranu).
pub fn site_logo_px(size: i64) -> QPixmap { site_logo().pixmap_Size_f(&QSize::new_i_i(size, size), 1.0) }
pub fn app_icon() -> QIcon {
    let ic = QIcon::new();
    for sz in [16, 24, 32, 48, 64, 128, 256] { ic.addPixmap(&logo_src().scaled_i_i_AspectRatioMode_TransformationMode(sz, sz, KEEP, SMOOTH)); }
    ic
}

/// Ikona wektorowa na przycisku zamiast znaku tekstowego (część symboli nie istnieje w czcionce Inter).
pub fn gicon(btn: &QAbstractButton, kind: &str, size: i64) { btn.setText(""); btn.setIcon(&glyph(kind)); btn.setIconSize(&QSize::new_i_i(size, size)); }

fn path(pts: &[(f64, f64)], close: bool) -> QPainterPath {
    let p = QPainterPath::new_PointF(&pf(pts[0].0, pts[0].1));
    for (x, y) in &pts[1..] { p.lineTo_f_f(*x, *y); }
    if close { p.closeSubpath(); }
    p
}
/// Wszystkie rodzaje ikon `glyph`.
pub const GLYPHS: &[&str] = &["back", "forward", "reload", "home", "star", "starfill", "plus", "min", "max", "restore", "gear", "chev_down", "chev_right", "history", "tabs", "app",
    "external", "copy", "close", "assistant", "assistantfill", "send", "search", "shield", "lock", "card", "key", "split", "book", "splitv", "folder", "swap", "scrollsync", "layouts", "layers",
    "moon", "sun", "dots", "volume", "mute", "up", "grid", "timer", "ruler", "text", "qr", "droplet", "package", "signal", "menu", "window", "private", "sidebar", "bookmark", "download", "shelf", "year", "board", "sliders", "trail", "waves", "lamp",
    "puzzle", "trash", "zoom", "fullscreen", "pin", "print", "cut", "paste", "select", "share", "save", "tools", "help", "exit", "play", "pause", "prev", "next", "chat", "chatfill",
    "edit", "eye", "target", "grip", "stop", "curtain", "cookie", "recall", "check"];
/// `glyph(kind)` w domyślnym kolorze #c9c9c9.
pub fn glyph(kind: &str) -> QIcon { glyph_c(kind, "#c9c9c9") }
/// Ikony paska rysowane liniowo (spójna, cienka kreska).
pub fn glyph_c(kind: &str, color: &str) -> QIcon {
    const S: i64 = 44;
    let pm = clear_pixmap(S, S); let p = Pt::aa(&pm); let c = col(color);
    p.setPen_Pen(&round_pen(&c, 3.0));
    let fill = || p.setBrush(&QBrush::new_Color(&c));
    let pl = |v: &[(f64, f64)]| p.polyline(v);
    let pg = |v: &[(f64, f64)]| p.polygon(v);
    let ln = |a, b, c, d| p.drawLine_i_i_i_i(a, b, c, d);
    let lf = |a, b, c, d| p.drawLine_PointF_PointF(&pf(a, b), &pf(c, d));
    let rr = |x, y, w, h, r| p.drawRoundedRect(&rf(x, y, w, h), r, r);
    let rc = |x, y, w, h| p.drawRect(&rf(x, y, w, h));
    let el = |x, y, w, h| p.drawEllipse_i_i_i_i(x, y, w, h);
    let ec = |x, y, r| p.drawEllipse_PointF_f_f(&pf(x, y), r, r);
    let arc = |x, y, w, h, a, n| p.drawArc(&rf(x, y, w, h), a, n);
    match kind {
        "back" => pl(&[(26., 11.), (15., 22.), (26., 33.)]),
        "forward" => pl(&[(18., 11.), (29., 22.), (18., 33.)]),
        "reload" => { arc(11., 11., 22., 22., 40 * 16, 280 * 16); pl(&[(31., 7.), (31., 16.), (22., 16.)]); }
        "home" => { pl(&[(10., 22.), (22., 11.), (34., 22.)]); pl(&[(15., 20.), (15., 33.), (29., 33.), (29., 20.)]); }
        "star" | "starfill" => {
            if kind == "starfill" { fill(); }
            let v: Vec<_> = (0..10).map(|i| { let r = if i % 2 == 0 { 13.0 } else { 5.5 }; let a = -PI / 2.0 + i as f64 * PI / 5.0; (22.0 + r * a.cos(), 23.0 + r * a.sin()) }).collect(); pg(&v);
        }
        "plus" => { ln(22, 12, 22, 32); ln(12, 22, 32, 22); }
        "min" => ln(13, 24, 31, 24),
        "max" => rr(13., 13., 18., 18., 3.),
        "restore" => { rr(11., 17., 16., 16., 3.); pl(&[(17., 17.), (17., 11.), (33., 11.), (33., 27.), (27., 27.)]); }
        "gear" => {
            ec(22., 22., 6.); ec(22., 22., 11.);
            for i in 0..8 { let a = i as f64 * PI / 4.0; lf(22. + 11. * a.cos(), 22. + 11. * a.sin(), 22. + 15.5 * a.cos(), 22. + 15.5 * a.sin()); }
        }
        "chev_down" => pl(&[(13., 17.), (22., 26.), (31., 17.)]),
        "chev_right" => pl(&[(17., 13.), (26., 22.), (17., 31.)]),
        "history" => { ec(22., 22., 12.); pl(&[(22., 14.), (22., 22.), (28., 26.)]); }
        "tabs" => { rr(9., 17., 20., 17., 3.); pl(&[(15., 12.), (35., 12.), (35., 28.)]); }
        "app" => for x in [11., 24.] { for y in [11., 24.] { rr(x, y, 9., 9., 2.); } },
        "external" => { pl(&[(19., 13.), (12., 13.), (12., 32.), (31., 32.), (31., 25.)]); pl(&[(24., 10.), (34., 10.), (34., 20.)]); ln(34, 10, 22, 22); }
        "copy" => { rr(17., 17., 16., 16., 3.); pl(&[(13., 27.), (13., 13.), (27., 13.)]); }
        "close" => { ln(14, 14, 30, 30); ln(30, 14, 14, 30); }
        "assistant" | "assistantfill" => { if kind == "assistantfill" { fill(); } pg(&[(22., 8.), (26., 18.), (36., 22.), (26., 26.), (22., 36.), (18., 26.), (8., 22.), (18., 18.)]); }
        "send" => { ln(22, 33, 22, 13); pl(&[(13., 22.), (22., 13.), (31., 22.)]); }
        "search" => { p.setPen_Pen(&cap_pen(&col("#9a9a9a"), 3.0, Qt::PenStyle::SolidLine)); el(9, 9, 18, 18); ln(24, 24, 34, 34); }
        "shield" => p.drawPath(&path(&[(22., 8.), (34., 13.), (33., 24.), (22., 36.), (11., 24.), (10., 13.)], true)),
        "lock" => { rr(12., 20., 20., 15., 3.); arc(15., 9., 14., 20., 0, 180 * 16); }
        "card" => { rr(8., 12., 28., 20., 4.); ln(8, 19, 36, 19); ln(13, 26, 19, 26); }
        "key" => { el(9, 15, 13, 13); ln(21, 21, 35, 21); ln(30, 21, 30, 27); ln(35, 21, 35, 26); }
        "split" => { rr(9., 11., 26., 22., 4.); ln(22, 11, 22, 33); }
        "book" => { pl(&[(22., 14.), (14., 11.), (8., 12.), (8., 31.), (14., 30.), (22., 33.)]); pl(&[(22., 14.), (30., 11.), (36., 12.), (36., 31.), (30., 30.), (22., 33.)]); ln(22, 14, 22, 33); }
        "splitv" => { rr(11., 9., 22., 26., 4.); ln(11, 22, 33, 22); }
        "folder" => p.drawPath(&path(&[(8., 14.), (17., 14.), (20., 17.), (36., 17.), (36., 32.), (8., 32.)], true)),
        "swap" => { pl(&[(11., 16.), (33., 16.)]); pl(&[(28., 11.), (33., 16.), (28., 21.)]); pl(&[(33., 28.), (11., 28.)]); pl(&[(16., 23.), (11., 28.), (16., 33.)]); }
        // dwie strzałki góra–dół obok siebie (przewijanie razem)
        "scrollsync" => for x in [15, 29] { ln(x, 11, x, 33); let x = x as f64; pl(&[(x - 5., 16.), (x, 11.), (x + 5., 16.)]); pl(&[(x - 5., 28.), (x, 33.), (x + 5., 28.)]); },
        "layouts" => { rr(8., 10., 28., 24., 4.); ln(17, 10, 17, 34); ln(27, 10, 27, 34); }   // trzy kolumny (zapisany układ podziału)
        "layers" => { pg(&[(22., 9.), (36., 16.), (22., 23.), (8., 16.)]); pl(&[(8., 22.), (22., 29.), (36., 22.)]); }
        "moon" => { let a = QPainterPath::new(); a.addEllipse(&rf(9., 9., 26., 26.)); let b = QPainterPath::new(); b.addEllipse(&rf(17., 4., 26., 26.)); p.drawPath(&a.subtracted(&b)); }
        "sun" => {
            ec(22., 22., 6.5);
            for i in 0..8 { let a = i as f64 * PI / 4.0; lf(22. + 11. * a.cos(), 22. + 11. * a.sin(), 22. + 15. * a.cos(), 22. + 15. * a.sin()); }
        }
        "grip" => { fill(); for y in [13., 22., 31.] { ec(17., y, 1.3); ec(27., y, 1.3); } }
        "stop" => { fill(); rr(14., 14., 16., 16., 3.); }
        "dots" => { fill(); for x in [12., 22., 32.] { ec(x, 22., 1.6); } }
        "volume" | "mute" => {
            pg(&[(9., 18.), (15., 18.), (22., 12.), (22., 32.), (15., 26.), (9., 26.)]);
            if kind == "volume" { arc(20., 15., 10., 14., -60 * 16, 120 * 16); arc(20., 10., 16., 24., -60 * 16, 120 * 16); } else { ln(27, 18, 35, 26); ln(35, 18, 27, 26); }
        }
        "up" => pl(&[(13., 26.), (22., 17.), (31., 26.)]),
        "grid" => for (x, y) in [(9., 9.), (24., 9.), (9., 24.), (24., 24.)] { rr(x, y, 11., 11., 2.5); },
        "timer" => { el(10, 12, 24, 24); ln(22, 24, 22, 17); ln(22, 24, 27, 27); ln(18, 7, 26, 7); }
        "ruler" => { rr(7., 15., 30., 14., 2.); for x in [13, 19, 25, 31] { ln(x, 15, x, if x % 2 != 0 { 21 } else { 23 }); } }
        "text" => { ln(11, 11, 33, 11); ln(22, 11, 22, 34); ln(17, 34, 27, 34); }
        "qr" => { for (x, y) in [(8., 8.), (24., 8.), (8., 24.)] { rc(x, y, 12., 12.); } rc(26., 26., 3., 3.); rc(32., 32., 3., 3.); rc(32., 25., 3., 3.); }
        "droplet" => p.drawPath(&path(&[(22., 7.), (32., 22.), (32., 27.), (28., 34.), (22., 36.), (16., 34.), (12., 27.), (12., 22.)], true)),
        "package" => { pg(&[(22., 7.), (36., 14.), (36., 30.), (22., 37.), (8., 30.), (8., 14.)]); pl(&[(8., 14.), (22., 21.), (36., 14.)]); ln(22, 21, 22, 37); }
        "signal" => for (i, x) in [10, 18, 26, 34].into_iter().enumerate() { ln(x, 34, x, 28 - i as i64 * 6); },
        "menu" => { ln(11, 14, 33, 14); ln(11, 22, 33, 22); ln(11, 30, 33, 30); }
        "window" => { rr(8., 10., 28., 24., 4.); ln(8, 17, 36, 17); }
        "private" => { el(9, 21, 10, 9); el(25, 21, 10, 9); ln(19, 25, 25, 25); pl(&[(7., 21.), (12., 11.), (32., 11.), (37., 21.)]); }
        "sidebar" => { rr(8., 10., 28., 24., 4.); ln(17, 10, 17, 34); }
        "shelf" => { pl(&[(6., 33.), (38., 33.)]); pl(&[(11., 33.), (11., 12.), (18., 12.), (18., 33.)]); pl(&[(18., 17.), (25., 17.), (25., 33.)]); pl(&[(28.5, 33.), (32.5, 15.5)]); }
        "year" => { pg(&[(8., 11.), (36., 11.), (36., 36.), (8., 36.)]); pl(&[(8., 18.), (36., 18.)]); pl(&[(15., 7.), (15., 13.)]); pl(&[(29., 7.), (29., 13.)]); ec(22., 27., 4.); }
        "board" => { rr(7., 8., 30., 28., 4.); rr(12., 13., 10., 9., 1.5); rr(26., 13., 6., 6., 1.5); rr(12., 26., 6., 5., 1.5); rr(22., 23., 10., 8., 1.5); }
        "sliders" => for (x, y) in [(13, 27.), (22, 16.), (31, 23.)] { ln(x, 9, x, y as i64 - 4); ln(x, y as i64 + 4, x, 35); ec(x as f64, y, 3.2); },
        "trail" => { pl(&[(9., 33.), (17., 21.), (28., 25.), (35., 10.)]); pl(&[(17., 21.), (15., 10.)]); fill(); for (x, y, r) in [(9., 33., 2.4), (17., 21., 2.4), (28., 25., 2.4), (35., 10., 3.4), (15., 10., 1.8)] { ec(x, y, r); } }
        "waves" => for y in [14., 23., 32.] { let a = QPainterPath::new(); a.moveTo(&pf(7., y)); a.quadTo_f_f_f_f(12., y - 7., 17., y); a.quadTo_f_f_f_f(22., y + 7., 27., y); a.quadTo_f_f_f_f(32., y - 7., 37., y); p.drawPath(&a); },
        "lamp" => { ec(22., 24., 7.); ln(8, 35, 36, 35); for (a, b, c, d) in [(22, 8, 22, 12), (10, 13, 13, 16), (34, 13, 31, 16)] { ln(a, b, c, d); } }
        "bookmark" => p.drawPath(&path(&[(13., 8.), (31., 8.), (31., 36.), (22., 29.), (13., 36.)], true)),
        "download" => { ln(22, 8, 22, 28); pl(&[(14., 21.), (22., 29.), (30., 21.)]); ln(10, 35, 34, 35); }
        "puzzle" => p.drawPath(&path(&[(10., 14.), (19., 14.), (19., 10.), (25., 10.), (25., 14.), (34., 14.), (34., 34.), (10., 34.)], true)),
        "trash" => { ln(9, 13, 35, 13); pl(&[(17., 13.), (18., 8.), (26., 8.), (27., 13.)]); p.drawPath(&path(&[(12., 13.), (14., 36.), (30., 36.), (32., 13.)], false)); }
        "zoom" => { el(9, 9, 20, 20); ln(26, 26, 35, 35); ln(14, 19, 24, 19); ln(19, 14, 19, 24); }
        "fullscreen" => for v in [[(9., 17.), (9., 9.), (17., 9.)], [(27., 9.), (35., 9.), (35., 17.)], [(35., 27.), (35., 35.), (27., 35.)], [(17., 35.), (9., 35.), (9., 27.)]] { pl(&v); },
        "pin" => { p.drawPath(&path(&[(16., 8.), (28., 8.), (26., 20.), (31., 26.), (13., 26.), (18., 20.)], true)); ln(22, 26, 22, 37); }
        "print" => { rc(14., 8., 16., 9.); rr(8., 17., 28., 13., 3.); rc(14., 25., 16., 11.); }
        "cut" => { el(9, 26, 9, 9); el(26, 26, 9, 9); ln(16, 27, 30, 9); ln(28, 27, 14, 9); }
        "paste" => { rr(10., 11., 24., 26., 3.); rr(16., 7., 12., 7., 2.); }
        "select" => { p.setPen_Pen(&cap_pen(&c, 3.0, Qt::PenStyle::DashLine)); rr(9., 9., 26., 26., 3.); }
        "share" => { el(9, 18, 8, 8); el(27, 8, 8, 8); el(27, 28, 8, 8); ln(16, 20, 28, 13); ln(16, 24, 28, 31); }
        "save" => { p.drawPath(&path(&[(9., 9.), (30., 9.), (35., 14.), (35., 35.), (9., 35.)], true)); rc(15., 9., 12., 8.); rc(14., 24., 16., 11.); }
        "tools" => { ln(11, 33, 24, 20); el(22, 9, 13, 13); }
        "help" => { el(8, 8, 28, 28); arc(17., 13., 10., 10., 160 * 16, -250 * 16); ln(22, 23, 22, 26); p.drawPoint_i_i(22, 31); }
        "exit" => { ln(13, 13, 31, 31); ln(31, 13, 13, 31); }
        "play" => { fill(); pg(&[(15., 11.), (33., 22.), (15., 33.)]); }
        "pause" => { fill(); rr(13., 11., 6., 22., 1.5); rr(25., 11., 6., 22., 1.5); }
        "prev" | "next" => { fill(); if kind == "next" { p.translate_f_f(S as f64, 0.0); p.scale(-1.0, 1.0); } ln(12, 12, 12, 32); pg(&[(32., 12.), (17., 22.), (32., 32.)]); }
        // dymek rozmowy – panel aplikacji (komunikatory)
        "chat" | "chatfill" => {
            let q = QPainterPath::new(); q.addRoundedRect(&rf(9., 10., 26., 19.), 7.0, 7.0); q.moveTo_f_f(15., 29.); q.lineTo_f_f(13., 35.); q.lineTo_f_f(21., 29.);
            if kind == "chatfill" { fill(); }
            p.drawPath(&q);
            if kind == "chat" { for x in [16., 22., 28.] { p.drawPoint(&pf(x, 19.5)); } }
        }
        "edit" => { pg(&[(13., 31.), (14., 25.), (28., 11.), (33., 16.), (19., 30.)]); ln(25, 14, 30, 19); }   // ołówek – zakreślenia i notatki
        // oko – tryb kompaktowy / pokaż ukryte
        "eye" => { let q = QPainterPath::new(); q.moveTo_f_f(8., 22.); q.quadTo_f_f_f_f(22., 8., 36., 22.); q.quadTo_f_f_f_f(22., 36., 8., 22.); p.drawPath(&q); ec(22., 22., 4.5); }
        // karnisz i dwie zebrane zasłony
        "curtain" => { ln(8, 11, 36, 11); for s in [1., -1.] { let x = |v: f64| 22. + s * v; let q = QPainterPath::new(); q.moveTo_f_f(x(-11.), 11.); q.lineTo_f_f(x(-11.), 34.); q.lineTo_f_f(x(-6.), 34.); q.quadTo_f_f_f_f(x(-6.), 22., x(-0.5), 11.); p.drawPath(&q); } }
        "check" => pl(&[(10., 23.), (18., 31.), (34., 13.)]),
        "cookie" => { ec(22., 22., 13.); fill(); for (x, y) in [(17., 18.), (26., 17.), (18., 27.), (27., 26.)] { ec(x, y, 1.1); } }
        // strona z lupą – szukanie w przeczytanych stronach
        "recall" => { pl(&[(17., 34.), (11., 34.), (11., 10.), (31., 10.), (31., 17.)]); ln(16, 16, 26, 16); ln(16, 22, 20, 22); ec(27., 26., 5.5); ln(31, 30, 36, 35); }
        // celownik – „Ukryj ten element”
        "target" => { ec(22., 22., 9.); for (a, b, c, d) in [(22, 7, 22, 13), (22, 31, 22, 37), (7, 22, 13, 22), (31, 22, 37, 22)] { ln(a, b, c, d); } }
        _ => {}
    }
    drop(p); QIcon::new_Pixmap(&pm)
}

/// Czy ikona strony jest ciemna (średnia jasność nieprzezroczystych pikseli) – wtedy potrzebuje jasnego tła.
pub fn icon_is_dark(pm: &QPixmap) -> bool {
    let img = pm.toImage().scaled_i_i(16, 16); let (mut tot, mut n) = (0.0, 0.0);
    for y in 0..img.height() { for x in 0..img.width() { let c = img.pixelColor_i_i(x, y); if c.alpha() > 60 { tot += c.lightnessF(); n += 1.0; } } }
    n > 0.0 && tot / n < 0.32
}
/// Kafelek „+” na końcu aplikacji ekranu głównego – dodawanie aplikacji (zamiast przycisku nad kafelkami).
pub fn add_tile_icon() -> QIcon {
    let s = 128.0; let pm = clear_pixmap(128, 128); let p = Pt::aa(&pm);
    let q = pen(&col("#3a3a3a"), 2.4); q.setStyle(Qt::PenStyle::DashLine); p.setPen_Pen(&q); p.brush("#161616");
    p.drawRoundedRect(&rf(1.2, 1.2, s - 2.4, s - 2.4), 38.0, 38.0);
    p.setPen_Pen(&cap_pen(&col("#9a9a9a"), 6.0, Qt::PenStyle::SolidLine));
    p.drawLine_PointF_PointF(&pf(64., 46.), &pf(64., 82.)); p.drawLine_PointF_PointF(&pf(46., 64.), &pf(82., 64.));
    drop(p); QIcon::new_Pixmap(&pm)
}
fn inter(px: i64) -> QFont { let f = QFont::new_s("Inter"); f.setPixelSize(px); f.setWeight(QFontE::Weight::Bold); f }
/// Ciemna karta z serifową literą; `count > 0` → plakietka z licznikiem (np. nieprzeczytane maile) w prawym górnym rogu.
pub fn make_icon(name: &str, count: i64) -> QIcon {
    let s = 128.0; let pm = clear_pixmap(128, 128); let p = Pt::aa(&pm); p.setRenderHint(SmoothPixmapTransform);
    // kafelek jak w filmie pokazowym: ciemny zaokrąglony kwadrat (#1d1d1d, obwódka #2a2a2a) z pogrubioną literą
    p.setPen_Pen(&pen(&col("#2a2a2a"), 2.4)); p.brush("#1d1d1d");
    p.drawRoundedRect(&rf(1.2, 1.2, s - 2.4, s - 2.4), 38.0, 38.0);
    p.setFont(&inter(47)); p.pen("#dddddd");
    let l: String = strip(name).chars().next().unwrap_or('?').to_uppercase().collect();
    p.drawText_Rect_i_s(&pm.rect(), Qt::AlignmentFlag::AlignCenter, &l);
    if count > 0 {
        let txt = if count < 100 { count.to_string() } else { "99+".into() };
        p.setFont(&inter(22));
        let w = 38.max(p.fontMetrics().horizontalAdvance(&txt) + 20) as f64; let r = rf(s - w - 2.0, 2.0, w, 38.0);
        p.setPen_Pen(&pen(&col("#1b1b1b"), 4.0)); p.brush("#ececec"); p.drawRoundedRect(&r, 19.0, 19.0);
        p.pen("#111111"); p.drawText_RectF_i_s(&r, Qt::AlignmentFlag::AlignCenter, &txt);
    }
    drop(p); QIcon::new_Pixmap(&pm)
}

/// Rysuje logo usługi (komunikator, AI) w prostokącie; false, gdy Luna nie ma jego logo.
pub fn draw_brand(p: &QPainter, name: &str, rect: &QRectF, color: Option<&str>) -> bool {
    let Some(svg) = brand_svg(name, color) else { return false };
    let r = QSvgRenderer::new_y(svg.as_bytes()); let ok = r.isValid();
    if ok { r.render_Painter_RectF(p, rect); }
    r.deleteLater(); ok
}
/// Logo usługi jako ikona albo None.
pub fn brand_icon(name: &str, color: Option<&str>, size: i64) -> Option<QIcon> {
    brand_svg(name, None)?;
    let pm = clear_pixmap(size, size); let p = Pt::aa(&pm);
    let ok = draw_brand(&p, name, &rf(0.0, 0.0, size as f64, size as f64), color); drop(p);
    ok.then(|| QIcon::new_Pixmap(&pm))
}
/// Kolory kółek komunikatorów (`ChatRow.COLORS`).
pub const CHAT_COLORS: &[(&str, &str)] = &[("WhatsApp", "#25d366"), ("Messenger", "#0a7cff"), ("Telegram", "#2aabee"), ("Instagram", "#e1306c"), ("Discord", "#5865f2"), ("Signal", "#3a76f0"), ("Slack", "#611f69"), ("Teams", "#5b5fc7")];
pub fn chat_color(name: &str) -> Option<&'static str> { CHAT_COLORS.iter().find(|c| c.0 == name).map(|c| c.1) }
/// Znak LunaAI: srebrny półksiężyc z gwiazdą na granatowo-fioletowym krążku.
pub fn luna_ai_icon() -> QIcon {
    let pm = clear_pixmap(128, 128); let p = Pt::aa(&pm); let r = QSvgRenderer::new_y(crate::LUNA_AI_SVG.as_bytes()); r.render_Painter_RectF(*p, &rf(0.0, 0.0, 128.0, 128.0)); r.deleteLater(); drop(p); QIcon::new_Pixmap(&pm)
}
/// Asystent na listach: logo usługi w jej kolorze na ciemnym kółku, znak LunaAI, favicon albo litera (ChatGPT nie ma wolnej ikony).
pub fn ai_icon(name: &str, url: &str) -> QIcon {
    if name == "LunaAI" { return luna_ai_icon(); }
    if brand_svg(name, None).is_none() { return mini_icon(name, if icon_path(url).exists() { url } else { "" }); }
    let pm = clear_pixmap(96, 96); let p = Pt::aa(&pm); p.no_pen(); p.brush("#232323"); p.drawEllipse_i_i_i_i(0, 0, 96, 96); draw_brand(&p, name, &rf(24., 24., 48., 48.), None); drop(p); QIcon::new_Pixmap(&pm)
}
/// Okrągła ikonka wyszukiwarki / AI / komunikatora: logo usługi na kółku w jej kolorze, favicon, logo Luny (strona bez ikony) albo monogram (wyszukiwarka).
/// Raz narysowana zostaje w pamięci (wspólna dla całej witryny), więc długie listy nie czytają dysku przy każdym odświeżeniu.
pub fn mini_icon(name: &str, url: &str) -> QIcon {
    const MAX: usize = 300;
    thread_local! { static DONE: std::cell::RefCell<(u64, std::collections::HashMap<String, QIcon>)> = std::cell::RefCell::default(); }
    if name == "LunaAI" { return luna_ai_icon(); } let host = luna_base::host_of(url);
    // logo usługi, wyszukiwarka i wpis bez adresu zależą od nazwy, a zwykła strona tylko od swojej ikony
    let page = !(host.is_empty() || chat_color(name).is_some() || engine(url)); let key = if page { host } else { format!("{name}\n{url}") };
    let v = luna_base::icons_version(); if let Some(i) = DONE.with(|d| { let mut d = d.borrow_mut(); if d.0 != v { *d = (v, Default::default()); } d.1.get(&key).cloned() }) { return i; }
    thread_local! { static PLAIN: std::cell::OnceCell<QIcon> = const { std::cell::OnceCell::new() }; }   // wszystkie strony bez ikony mają jeden wspólny obrazek
    let i = if page && !icon_path(url).exists() { PLAIN.with(|p| p.get_or_init(|| draw_mini("", "https://bez.ikony")).clone()) } else { draw_mini(name, url) }; let old = DONE.with(|d| { let mut d = d.borrow_mut(); let old = if d.1.len() >= MAX { std::mem::take(&mut d.1) } else { Default::default() }; d.1.insert(key, i.clone()); old }); drop(old); i
}
/// Sama ikona strony (bez kółka) albo logo Luny; też zapamiętana.
pub fn site_icon(url: &str) -> QIcon {
    thread_local! { static DONE: std::cell::RefCell<(u64, std::collections::HashMap<String, QIcon>)> = std::cell::RefCell::default(); }
    let (h, v) = (luna_base::host_of(url), luna_base::icons_version()); if let Some(i) = DONE.with(|d| { let mut d = d.borrow_mut(); if d.0 != v || d.1.len() > 300 { *d = (v, Default::default()); } d.1.get(&h).cloned() }) { return i; }
    let p = icon_path(url); let i = if p.exists() { QIcon::new_s(&p.to_string_lossy()) } else { site_logo() }; DONE.with(|d| d.borrow_mut().1.insert(h, i.clone())); i
}
fn engine(url: &str) -> bool { !url.is_empty() && luna_base::txt::ENGINES().d().values().iter().any(|u| u.s() == url) }
fn draw_mini(name: &str, url: &str) -> QIcon {
    const S: i64 = 64;
    let pm = clear_pixmap(S, S); let p = Pt::on(&pm); p.setRenderHint(Antialiasing); p.setRenderHint(SmoothPixmapTransform); p.no_pen();
    if let (Some(c), true) = (chat_color(name), brand_svg(name, None).is_some()) {
        p.brush(c); p.drawEllipse_i_i_i_i(0, 0, S, S); draw_brand(&p, name, &rf(16., 16., 32., 32.), Some("#ffffff"));
        drop(p); return QIcon::new_Pixmap(&pm);
    }
    let f = if url.is_empty() { None } else { Some(icon_path(url)) };
    let fav = match f { Some(f) if f.exists() => QPixmap::new_s(&f.to_string_lossy()), _ => QPixmap::new() };
    if !fav.isNull() {
        p.brush("#ececea"); p.drawEllipse_i_i_i_i(0, 0, S, S);
        let sc = fav.scaled_i_i_AspectRatioMode_TransformationMode(38, 38, KEEP, SMOOTH);
        p.drawPixmap_i_i_Pixmap((S - sc.width()).div_euclid(2), (S - sc.height()).div_euclid(2), &sc);
    } else if chat_color(name).is_none() && !url.is_empty() && !engine(url) {
        p.brush("#171717"); p.drawEllipse_i_i_i_i(0, 0, S, S); p.drawPixmap_i_i_Pixmap(8, 8, &site_logo_px(48));   // kółko w kolorze tła logo
    } else {
        p.brush(chat_color(name).unwrap_or("#303030")); p.drawEllipse_i_i_i_i(0, 0, S, S);   // znany komunikator bez logo: litera na jego kolorze
        let f = QFont::new(); f.setPixelSize(34); f.setBold(true); p.setFont(&f); p.pen("#ececec");
        let l: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        p.drawText_Rect_i_s(&pm.rect(), Qt::AlignmentFlag::AlignCenter, &l);
    }
    drop(p); QIcon::new_Pixmap(&pm)
}
