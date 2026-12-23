//! Tło okna (gwiazdy, noc, obraz SVG, gradient, jednolite) i szklane karty na nim.
use crate::{ext::*, frame::all_frames, rnd::PyRandom};
use luna_base::{settings, txt};
use luna_core::{qt::*, *};
use std::{cell::{Cell, OnceCell, RefCell}, fmt::Write};

const KEEP_NOT: i64 = Qt::AspectRatioMode::IgnoreAspectRatio;
const SMOOTH: i64 = Qt::TransformationMode::SmoothTransformation;
thread_local! { static BG: Background = Background::default(); }
/// Krycie szkła (`GLASS_ALPHA[0]`; ustawienie „glass”).
pub fn glass_alpha() -> i64 { txt::GLASS_ALPHA().at(0).i() }
pub fn set_glass_alpha(v: i64) { txt::GLASS_ALPHA().l().set(0, v) }

/// Wektorowe tło (SVG 1920×1080): ciemne, ukośne arkusze z miękkimi cieniami + poświata „księżyca”.
/// Wektor skaluje się bez utraty ostrości (Retina/HiDPI); losowość jest ustalona, więc wynik jest powtarzalny.
pub fn luna_bg_svg() -> String {
    let mut r = PyRandom::new(11); let (mut s, mut x) = (String::new(), -900.0);
    while x < 2900.0 {
        let w = r.choice(&[44, 66, 92, 128, 176, 236]) as f64 * r.uniform(0.8, 1.25);
        let fill = if r.random() < 0.55 { "url(#sl)" } else { "url(#sd)" };
        let _ = write!(s, r#"<rect x="{x:.1}" y="-1300" width="{w:.1}" height="3700" fill="{fill}" opacity="{:.2}"/>"#, r.uniform(0.55, 1.0));
        let _ = write!(s, r##"<rect x="{x:.1}" y="-1300" width="1.5" height="3700" fill="#ffffff" opacity="{:.2}"/>"##, r.uniform(0.05, 0.15));
        let _ = write!(s, r#"<rect x="{:.1}" y="-1300" width="{:.1}" height="3700" fill="url(#sh)"/>"#, x + w, r.uniform(16.0, 46.0));
        x += w + r.uniform(0.0, 12.0);
    }
    SVG.replace("{stripes}", &s)
}
const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 1080" width="1920" height="1080">
<defs>
<linearGradient id="base" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#1d1e23"/><stop offset="0.55" stop-color="#101114"/><stop offset="1" stop-color="#08080a"/></linearGradient>
<linearGradient id="sl" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#4a4c54" stop-opacity="0.55"/><stop offset="1" stop-color="#25262b" stop-opacity="0.30"/></linearGradient>
<linearGradient id="sd" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#202126" stop-opacity="0.85"/><stop offset="1" stop-color="#0c0c0e" stop-opacity="0.95"/></linearGradient>
<linearGradient id="sh" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#000000" stop-opacity="0.5"/><stop offset="1" stop-color="#000000" stop-opacity="0"/></linearGradient>
<radialGradient id="g1" gradientUnits="userSpaceOnUse" cx="1560" cy="170" r="820"><stop offset="0" stop-color="#eceef6" stop-opacity="0.26"/><stop offset="0.4" stop-color="#a6adc2" stop-opacity="0.09"/><stop offset="1" stop-color="#a6adc2" stop-opacity="0"/></radialGradient>
<radialGradient id="g2" gradientUnits="userSpaceOnUse" cx="240" cy="1020" r="900"><stop offset="0" stop-color="#56627f" stop-opacity="0.20"/><stop offset="1" stop-color="#56627f" stop-opacity="0"/></radialGradient>
<radialGradient id="vig" gradientUnits="userSpaceOnUse" cx="960" cy="540" r="1180"><stop offset="0.45" stop-color="#000000" stop-opacity="0"/><stop offset="1" stop-color="#000000" stop-opacity="0.62"/></radialGradient>
</defs>
<rect width="1920" height="1080" fill="url(#base)"/>
<g transform="rotate(30 960 540)">{stripes}</g>
<rect width="1920" height="1080" fill="url(#g1)"/>
<rect width="1920" height="1080" fill="url(#g2)"/>
<rect width="1920" height="1080" fill="url(#vig)"/>
</svg>"##;

/// Klucz tła: rozmiar, tryb i gęstość ekranu (DPR zaokrąglony do 0,01).
#[derive(Clone, PartialEq, Debug)]
pub struct BgKey { pub w: i64, pub h: i64, pub mode: String, pub dpr: f64 }
/// Tło okna w trybie „cover” w rozdzielczości fizycznej ekranu + rozmyta kopia pod szklane panele.
/// Pamięć podręczna zależy od rozmiaru, trybu i DPR; przeliczana dopiero po zakończeniu zmiany rozmiaru.
#[derive(Default)]
pub struct Background { frame: RefCell<Option<W<BgFrame>>>, svg: OnceCell<QSvgRenderer>, noise: OnceCell<QPixmap>, cache: RefCell<Vec<(BgKey, QPixmap, QPixmap)>> }
const MAX_PIXELS: f64 = 8_300_000.0;   // limit pamięci (~4K): przy większych oknach obniżamy skalę HiDPI

/// Wybrany rodzaj tła: „stars” (domyślnie, jak w filmie), „night”, „image”, „solid”, „gradient”.
pub fn bg_mode() -> String { settings().get("bg").s_or("stars") }
/// Czy szkło to płaska karta z filmu (noc, gwiazdy).
pub fn bg_flat() -> bool { matches!(bg_mode().as_str(), "night" | "stars") }
/// Gotowe (tło, rozmyte tło) dla klucza ramki.
pub fn bg_entry(key: Option<&BgKey>) -> Option<(QPixmap, QPixmap)> { let k = key?; BG.with(|b| b.cache.borrow().iter().find(|e| e.0 == *k).map(|e| (e.1.clone(), e.2.clone()))) }
/// Klucz tła dla rozmiaru i okna (None – ostatnio pokazana ramka).
pub fn bg_wanted_key(size: &QSize, frame: Option<&BgFrame>) -> BgKey {
    let f = frame.cloned().or_else(|| BG.with(|b| b.frame.borrow().as_ref().and_then(|w| w.up())));
    let dpr = f.map_or(1.0, |f| f.w.dpr());
    BgKey { w: size.width(), h: size.height(), mode: bg_mode(), dpr: (dpr * 100.0).round_ties_even() / 100.0 }
}
fn noise(scale: f64) -> QPixmap {   // drobne ziarno nakładane na tło – likwiduje „schodki” (banding) w ciemnych gradientach
    let pm = BG.with(|b| b.noise.get_or_init(|| {
        let mut r = PyRandom::new(3); let mut d = Vec::with_capacity(128 * 128 * 4);
        for _ in 0..128 * 128 { let v = r.below(256) as u8; d.extend([v, v, v, 9]); }
        QPixmap::fromImage(&QImage::from_data(&d, 128, 128, 128 * 4, QImageE::Format::Format_RGBA8888))
    }).clone());
    pm.setDevicePixelRatio(scale); pm
}
/// Przygotowuje tło dla rozmiaru; zwraca jego klucz.
pub fn bg_prepare(size: &QSize, frame: Option<&BgFrame>) -> BgKey {
    let key = bg_wanted_key(size, frame);
    if BG.with(|b| b.cache.borrow().iter().any(|e| e.0 == key)) { return key; }
    let (w, h) = (key.w.max(1), key.h.max(1)); let (fw, fh) = (w as f64, h as f64);
    let hidpi = || { let k = key.dpr.min((MAX_PIXELS / (w * h) as f64).sqrt()).max(1.0); let pm = QPixmap::new_i_i(((fw * k) as i64).max(1), ((fh * k) as i64).max(1)); pm.setDevicePixelRatio(k); (pm, k) };
    let pm = match key.mode.as_str() {
        "image" => {
            let (pm, scale) = hidpi(); let p = Pt::aa(&pm); let k = (fw / 1920.0).max(fh / 1080.0);   // „cover”: bez zniekształceń, wyśrodkowane
            let r = BG.with(|b| *b.svg.get_or_init(|| QSvgRenderer::new_y(luna_bg_svg().as_bytes())));
            r.render_Painter_RectF(&*p, &rf((fw - 1920.0 * k) / 2.0, (fh - 1080.0 * k) / 2.0, 1920.0 * k, 1080.0 * k));
            p.drawTiledPixmap_Rect_Pixmap(&QRect::new_i_i_i_i(0, 0, w, h), &noise(scale)); drop(p); pm
        }
        "night" => { let pm = QPixmap::new_i_i(w, h); pm.fill_Color(&col(txt::PAGE_GAP)); pm }   // jak w filmie pokazowym: gładka czerń okna
        "stars" => {   // noc: głęboka czerń, miękka poświata księżyca i drobne gwiazdy
            let (pm, scale) = hidpi(); pm.fill_Color(&col("#070708")); let p = Pt::aa(&pm);
            let g = QRadialGradient::new_PointF_f(&pf(fw * 0.5, fh * 0.36), w.max(h) as f64 * 0.55);
            g.setColorAt(0.0, &rgba(243, 238, 230, 20)); g.setColorAt(0.55, &rgba(243, 238, 230, 7)); g.setColorAt(1.0, &rgba(0, 0, 0, 0));
            p.fillRect(&rf(0.0, 0.0, fw, fh), &grad(&g));
            let mut r = PyRandom::new(7); p.no_pen();
            for _ in 0..((w * h) as f64 / 7800.0) as i64 {   // gęstość gwiazd niezależna od rozmiaru okna
                let (x, y, a, z) = (r.random() * fw, r.random() * fh, 0.08 + r.random() * 0.45, 0.3 + r.random() * 1.1);
                p.setBrush(&QBrush::new_Color(&rgba(243, 238, 230, (255.0 * a) as i64))); p.drawEllipse_PointF_f_f(&pf(x, y), z, z);
            }
            p.drawTiledPixmap_Rect_Pixmap(&QRect::new_i_i_i_i(0, 0, w, h), &noise(scale)); drop(p); pm
        }
        "solid" => { let pm = QPixmap::new_i_i(w, h); pm.fill_Color(&col("#111111")); pm }
        _ => {   // gradient
            let pm = QPixmap::new_i_i(w, h); let p = Pt::on(&pm); let g = QLinearGradient::new_f_f_f_f(0.0, 0.0, fw, fh);
            g.setColorAt(0.0, &col("#26282d")); g.setColorAt(0.55, &col("#16171a")); g.setColorAt(1.0, &col("#0b0b0d"));
            p.fillRect_Rect_Brush(&pm.rect(), &grad(&g)); drop(p); pm
        }
    };
    let small = pm.toImage().scaled_i_i_AspectRatioMode_TransformationMode((w / 14).max(1), (h / 14).max(1), KEEP_NOT, SMOOTH);
    let big = small.scaled_i_i_AspectRatioMode_TransformationMode(w, h, KEEP_NOT, SMOOTH); big.setDevicePixelRatio(1.0);
    let blur = QPixmap::fromImage(&big);
    BG.with(|b| { let mut c = b.cache.borrow_mut(); c.push((key.clone(), pm, blur)); while c.len() > 3 { c.remove(0); } });   // najstarsze rozmiary wypadają (pamięć)
    key
}
/// Ramka tła okna, w którym jest widget.
pub fn bg_frame_of(w: &QWidget) -> Option<BgFrame> { let mut f = w.parentWidget(); while !f.is_null() { if let Some(b) = BgFrame::from_qt(f.0) { return Some(b); } f = f.parentWidget(); } None }
/// Rysuje rozmyty fragment tła znajdujący się pod widgetem (efekt matowego szkła).
pub fn draw_under(p: &QPainter, w: &QWidget) {
    let Some(f) = bg_frame_of(w) else { return };
    if f.page_color.borrow().is_some() { if let Some(c) = f.color_for(w) { p.fillRect_Rect_Color(&w.rect(), &c); } return; }   // na stronie WWW: pod szkłem kolor strony
    let key = f.key.borrow().clone(); let Some((_, blur)) = bg_entry(key.as_ref()) else { return };
    let pos = w.mapTo(f.w, &QPoint::new_i_i(0, 0));
    p.drawPixmap_i_i_Pixmap_i_i_i_i(0, 0, &blur, pos.x(), pos.y(), w.width(), w.height());
}
/// Czy widget leży na jasnej stronie WWW (wtedy szkło jest mniej przezroczyste, żeby tekst był czytelny).
pub fn page_light(w: &QWidget) -> bool { bg_frame_of(w).and_then(|f| f.color_for(w)).is_some_and(|c| c.lightnessF() > 0.55) }

class! {
    /// Kontener obszaru roboczego z tłem. Przeliczenie tła po zmianie rozmiaru jest opóźnione (debounce).
    pub struct BgFrame(QWidget) {
        /// klucz gotowego tła (None – jeszcze nie policzone)
        pub key: RefCell<Option<BgKey>>,
        /// kolor tła otwartej strony WWW (None = tło Luny, np. na ekranie głównym)
        pub page_color: RefCell<Option<QColor>>,
        /// podział ekranu w poziomie: kolor strony po prawej (prawy panel); None = jak page_color
        pub page_color_r: RefCell<Option<QColor>>,
        t: QTimer,
    }
}
fn same(a: &Option<QColor>, b: &Option<QColor>) -> bool { match (a, b) { (None, None) => true, (Some(a), Some(b)) => a.name_NameFormat(1) == b.name_NameFormat(1), _ => false } }   // 1 = HexArgb
impl BgFrame {
    pub fn new() -> BgFrame {
        let w = sub_widget("BgFrame", Nil); w.setObjectName(b"bgframe"); let t = QTimer::new_Object(&w); t.setSingleShot(true);
        let me = BgFrame::make(w, RefCell::default(), RefCell::default(), RefCell::default(), t);
        t.on_timeout(bind!(me, | | me.recompute()));
        w.set_showEvent(bind!(me, |ev| {
            BG.with(|b| *b.frame.borrow_mut() = Some(me.weak()));
            if me.key.borrow().is_none() { let k = bg_prepare(&me.w.size(), Some(&me)); *me.key.borrow_mut() = Some(k); }
            me.w.base_showEvent(ev);
        }));
        w.set_resizeEvent(bind!(me, |e| { if me.key.borrow().is_some() && me.page_color.borrow().is_none() { me.t.start_i(90); } me.w.base_resizeEvent(e); }));   // samo malowanie nie wystarcza: po skoku rozmiaru zostawało stare tło
        w.set_paintEvent(bind!(me, |_e| me.paint()));
        me
    }
    /// Przelicza tło od nowa (po zmianie rozmiaru albo rodzaju tła).
    pub fn recompute(&self) { let k = bg_prepare(&self.w.size(), Some(self)); *self.key.borrow_mut() = Some(k); self.w.update(); self.update_glass(); }
    /// Odmalowuje szklane widgety na tym tle (`findChildren(WidgetFrame)`).
    fn update_glass(&self) { for f in all_frames() { if self.w.isAncestorOf(f.w) { f.w.update(); } } }
    pub fn set_page_color(&self, color: Option<QColor>, right: Option<QColor>) {
        let right = if right.is_some() && color.is_some() && same(&right, &color) { None } else { right };
        let changed = !same(&color, &self.page_color.borrow()) || !same(&right, &self.page_color_r.borrow());
        if changed { let r = if color.is_some() { right } else { None }; *self.page_color.borrow_mut() = color; *self.page_color_r.borrow_mut() = r; self.w.update(); self.update_glass(); }
    }
    /// Kolor tła pod widgetem: przy podziale ekranu lewa połowa okna – lewa strona, prawa – prawa.
    pub fn color_for(&self, w: &QWidget) -> Option<QColor> {
        let (l, r) = (self.page_color.borrow().clone(), self.page_color_r.borrow().clone());
        if r.is_none() || w.is_null() { return l; }
        let x = if w.0 != self.w.0 { w.mapTo(self.w, &QPoint::new_i_i(w.width() / 2, 0)).x() } else { 0 };
        if (x as f64) < self.w.width() as f64 / 2.0 { l } else { r }
    }
    fn paint(&self) {
        let w = self.w; let p = Pt::on(&*w); let (l, r) = (self.page_color.borrow().clone(), self.page_color_r.borrow().clone());
        if let Some(l) = l {   // panele boczne na stronie: to samo tło co strona, nic nie odstaje
            let Some(r) = r else { p.fillRect_Rect_Color(&w.rect(), &l); return };
            let half = w.width() / 2; p.fillRect_i_i_i_i_Color(0, 0, half, w.height(), &l); p.fillRect_i_i_i_i_Color(half, 0, w.width() - half, w.height(), &r); return;
        }
        p.fillRect_Rect_Color(&w.rect(), &col("#111111"));
        let key = self.key.borrow().clone();
        if key != Some(bg_wanted_key(&w.size(), Some(self))) { self.t.start_i(90); }   // trwa zmiana rozmiaru – rysujemy stary obraz, nowy po 90 ms ciszy
        if let Some((cover, _)) = bg_entry(key.as_ref()) { p.drawPixmap_i_i_Pixmap(0, 0, &cover); }
    }
}
impl Default for BgFrame { fn default() -> Self { BgFrame::new() } }

/// Szklana karta widgetu (promień 18) albo – przy tle „noc”/„gwiazdy” – płaska karta z filmu.
pub fn paint_glass(w: &QWidget) { paint_glass_r(w, 18.0) }
pub fn paint_glass_r(w: &QWidget, radius: f64) {
    let p = Pt::aa(w); let r = QRectF::new_Rect(&w.rect()).adjusted(0.5, 0.5, -0.5, -0.5);
    if bg_flat() { p.setPen_Pen(&pen(&col("#242424"), 1.0)); p.brush("#151515"); p.drawRoundedRect(&r, 16.0, 16.0); return; }
    let path = QPainterPath::new(); path.addRoundedRect(&r, radius, radius);
    p.setClipPath(&path); draw_under(&p, w);
    let a = glass_alpha();
    p.fillPath(&path, &QBrush::new_Color(&rgba(14, 14, 16, if page_light(w) { a.max(228) } else { a })));
    let g = QLinearGradient::new_f_f_f_f(0.0, 0.0, 0.0, 70.min(w.height().max(1)) as f64);
    g.setColorAt(0.0, &rgba(255, 255, 255, 18)); g.setColorAt(1.0, &rgba(255, 255, 255, 0)); p.fillPath(&path, &grad(&g));
    p.setClipping(false); p.setPen_Pen(&pen(&rgba(255, 255, 255, 30), 1.0)); p.drawPath(&path);
}

/// Fragment tła okna (gwiazdy / czerń) nad wskazanym miejscem – podkład pod przesuwany obraz panelu.
pub fn bg_patch(frame: &BgFrame, rect: &QRect) -> QWidget {
    let w = sub_widget("BgPatch", frame.w); w.setGeometry(rect); w.setAttribute(Qt::WidgetAttribute::WA_TransparentForMouseEvents);
    let f = frame.weak();
    w.set_paintEvent(move |_| {
        let p = Pt::on(&*w); p.fillRect_Rect_Color(&w.rect(), &col(txt::PAGE_GAP));
        let key = f.up().and_then(|f| f.key.borrow().clone());
        if let Some((cover, _)) = bg_entry(key.as_ref()) {
            let d = cover.devicePixelRatio(); let (x, y, a, b) = (w.x() as f64 * d, w.y() as f64 * d, w.width() as f64 * d, w.height() as f64 * d);
            p.drawPixmap_RectF_Pixmap_RectF(&QRectF::new_Rect(&w.rect()), &cover, &rf(x, y, a, b));
        }
    });
    w.show(); w.raise_(); w
}

class! {
    /// Miniaturowy wykres liniowy (zielony/czerwony zależnie od trendu).
    pub struct Sparkline(QWidget) { vals: RefCell<Vec<f64>>, up: Cell<bool> }
}
impl Sparkline {
    pub fn new(w: i64, h: i64) -> Sparkline {
        let q = sub_widget("Sparkline", Nil); let me = Sparkline::make(q, RefCell::default(), Cell::new(true)); q.setFixedSize_i_i(w, h);
        q.set_paintEvent(bind!(me, |_e| me.paint())); me
    }
    pub fn set_data(&self, vals: impl IntoIterator<Item = Option<f64>>, up: bool) { *self.vals.borrow_mut() = vals.into_iter().flatten().collect(); self.up.set(up); self.w.update(); }
    fn paint(&self) {
        let v = self.vals.borrow().clone(); if v.len() < 2 { return; }
        let (lo, hi) = (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max)); let span = if hi - lo != 0.0 { hi - lo } else { 1.0 };
        let (w, h, full) = ((self.w.width() - 2) as f64, (self.w.height() - 4) as f64, self.w.height() as f64);
        let pts: Vec<(f64, f64)> = v.iter().enumerate().map(|(i, x)| (1.0 + i as f64 * w / (v.len() - 1) as f64, 2.0 + h - (x - lo) / span * h)).collect();
        let c = col(if self.up.get() { "#3ddc84" } else { "#ff5c5c" }); let p = Pt::aa(&*self.w);
        let fill = QPainterPath::new(); fill.moveTo_f_f(pts[0].0, full); for q in &pts { fill.lineTo_f_f(q.0, q.1); } fill.lineTo_f_f(pts[pts.len() - 1].0, full); fill.closeSubpath();
        let g = QLinearGradient::new_f_f_f_f(0.0, 0.0, 0.0, full); let (c1, c2) = (c.clone(), c.clone()); c1.setAlpha(70); c2.setAlpha(0);
        g.setColorAt(0.0, &c1); g.setColorAt(1.0, &c2); p.fillPath(&fill, &grad(&g));
        p.setPen_Pen(&round_pen(&c, 1.6)); p.polyline(&pts);
    }
}
class! {
    /// Szkielet ładowania (shimmer). Animacja działa tylko, gdy widget jest widoczny.
    pub struct Skeleton(QWidget) { rows: i64, pub phase: Cell<f64>, pub t: QTimer }
}
impl Skeleton {
    pub fn new(rows: i64) -> Skeleton {
        let w = sub_widget("Skeleton", Nil); w.setFixedHeight(rows * 30); let t = QTimer::new_Object(&w); let me = Skeleton::make(w, rows, Cell::new(0.0), t);
        t.on_timeout(bind!(me, | | { me.phase.set((me.phase.get() + 0.045) % 1.0); me.w.update(); }));
        w.set_showEvent(bind!(me, |e| { me.t.start_i(50); me.w.base_showEvent(e); }));
        w.set_hideEvent(bind!(me, |e| { me.t.stop(); me.w.base_hideEvent(e); }));
        w.set_paintEvent(bind!(me, |_e| me.paint())); me
    }
    fn paint(&self) {
        let p = Pt::aa(&*self.w); p.no_pen(); let (dim, lit) = (rgba(255, 255, 255, 14), rgba(255, 255, 255, 40));
        for i in 0..self.rows {
            let r = rf(0.0, (i * 30 + 4) as f64, self.w.width() as f64 * if i % 2 == 0 { 0.95 } else { 0.7 }, 20.0);
            let g = QLinearGradient::new_f_f_f_f(r.left(), 0.0, r.right(), 0.0); let x = (self.phase.get() + i as f64 * 0.12) % 1.0;
            g.setColorAt(0.0, &dim); g.setColorAt((x - 0.0001).max(0.0), &dim); g.setColorAt(x, &lit); g.setColorAt((x + 0.0001).min(1.0), &dim); g.setColorAt(1.0, &dim);
            p.setBrush(&grad(&g)); p.drawRoundedRect(&r, 7.0, 7.0);
        }
    }
}
