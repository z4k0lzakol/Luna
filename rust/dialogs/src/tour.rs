//! Przewodnik po Lunie: ciemna karta z gwiazdami jak w filmie pokazowym, animowane ilustracje i krótkie opisy.
use crate::{hooks::*, kit::{dots, hbox}};
use luna_base::txt;
use luna_core::{qt::*, *};
use luna_ui::*;
use std::cell::{Cell, OnceCell, RefCell};
use Qt::AlignmentFlag as Al;
use QFontE::Weight::{Bold, Light, Normal};

class! {
    /// Ilustracje przewodnika – miniatury Luny z krótką animacją przy każdym kroku.
    pub struct TourArt(QWidget) { kind: RefCell<String>, k: Cell<f64>, tw: RefCell<Option<Tween>> }
}
fn ease(x: f64) -> f64 { 1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3) }   // wyhamowanie (OutCubic)
fn rr(p: &Pt, r: &QRectF, rad: f64, fill: &str, line: &str, width: f64) {
    if line.is_empty() { p.no_pen(); } else { p.setPen_Pen(&pen(&col(line), width)); } if fill.is_empty() { p.setBrush_BrushStyle(Qt::BrushStyle::NoBrush); } else { p.brush(fill); } p.drawRoundedRect(r, rad, rad);
}
fn bar(p: &Pt, r: &QRectF, c: &str) { p.fillRect_RectF_Color(r, &col(c)); }
fn mid(r: &QRectF) -> (f64, f64) { let c = r.center(); (c.x(), c.y()) }
/// Miniatura okna Luny: pasek kart, pasek adresu; zwraca obszar strony.
fn window(p: &Pt, r: &QRectF) -> QRectF {
    rr(p, r, 12.0, "#111111", "#2a2a2a", 1.0); p.save(); let clip = QPainterPath::new(); clip.addRoundedRect(r, 12.0, 12.0); p.setClipPath(&clip); let (l, t, w) = (r.left(), r.top(), r.width());
    bar(p, &rf(l, t, w, 22.0), "#0c0c0c"); rr(p, &rf(l + 26.0, t + 4.0, 74.0, 15.0), 5.0, "#1d1d1d", "", 1.0);
    bar(p, &rf(l, t + 22.0, w, 24.0), "#151515"); rr(p, &rf(l + 44.0, t + 27.0, w - 130.0, 14.0), 7.0, "#0e0e0e", "#262626", 0.8);
    for i in 0..4 { rr(p, &rf(r.right() - 76.0 + i as f64 * 16.0, t + 29.0, 10.0, 10.0), 3.0, "#2a2a2a", "", 1.0); }
    p.restore(); rf(l + 6.0, t + 52.0, w - 12.0, r.height() - 58.0)
}
impl TourArt {
    pub fn new() -> TourArt {
        let w = sub_widget("TourArt", Nil); w.setMinimumSize_i_i(360, 300); let me = TourArt::make(w, RefCell::new("welcome".into()), Cell::new(1.0), RefCell::default());
        w.set_paintEvent(bind!(me, |_e| me.paint())); me
    }
    /// Pokazuje ilustrację i zaczyna jej animację (1,4 s, równomiernie).
    pub fn show_kind(&self, kind: &str) {
        self.stop(); *self.kind.borrow_mut() = kind.into(); self.k.set(0.0); let me = self.clone();
        let t = Tween::new(&self.w, bind!(me, |v| { me.k.set(1.0 - f64::cbrt(1.0 - v)); me.w.update(); }), 1400, None);   // `Tween` hamuje (OutCubic) – odwrotność daje równy postęp
        let old = self.tw.replace(Some(t.clone())); if let Some(o) = old { o.w.deleteLater(); } t.start();
    }
    pub fn stop(&self) { let t = self.tw.borrow().clone(); if let Some(t) = t { t.stop(false); } }
    pub fn running(&self) -> bool { self.tw.borrow().as_ref().is_some_and(|t| t.running()) }
    /// Zatrzymuje animację w podanym miejscu (0…1) – do podglądu i testów.
    #[doc(hidden)] pub fn set_progress(&self, k: f64) { self.stop(); self.k.set(k); self.w.update(); }
    fn seg(&self, a: f64, b: f64) -> f64 { ease((self.k.get() - a) / (b - a).max(1e-6)) }
    fn text(&self, p: &Pt, r: &QRectF, t: &str, size: i64, color: &str, weight: i64, align: i64) { let f = QFont::new_Font(&self.w.font()); f.setPixelSize(size); f.setWeight(weight); p.setFont(&f); p.pen(color); p.drawText_RectF_i_s(r, align, t); }
    fn paint(&self) {
        let p = Pt::aa(&self.w); let r = QRectF::new_Rect(&self.w.rect()).adjusted(8.0, 8.0, -8.0, -8.0); let (cx, cy) = mid(&r); let w = rf(cx - 170.0, cy - 118.0, 340.0, 236.0); let kind = self.kind.borrow().clone();
        match kind.as_str() { "home" => self.home(&p, &w), "split" => self.split(&p, &w), "toolbar" => self.toolbar(&p, &r), "panels" => self.panels(&p, &w), "ai" => self.ai(&p, &w), "menu" => self.menu(&p, &r), "privacy" => self.privacy(&p, &r), _ => self.welcome(&p, &r) }
    }
    fn welcome(&self, p: &Pt, r: &QRectF) {
        let (cx, cy) = mid(r); let a = self.seg(0.0, 0.5); rr(p, &rf(cx - 56.0, cy - 80.0, 112.0, 112.0), 28.0, "#141414", "#2a2a2a", 1.0);
        let moon = QPainterPath::new(); moon.addEllipse_PointF_f_f(&pf(cx, cy - 24.0), 32.0, 32.0); let sh = QPainterPath::new(); let off = 60.0 * (1.0 - a); sh.addEllipse_PointF_f_f(&pf(cx + 17.0 + off, cy - 44.0 - off), 33.0, 33.0);
        p.fillPath(&moon.subtracted(&sh), &brush("#f3eee6")); let t = self.seg(0.35, 0.8); p.setOpacity(t); self.text(p, &rf(r.left(), cy + 44.0 - 10.0 * (1.0 - t), r.width(), 50.0), "Luna", 40, "#f1f1f1", Bold, Al::AlignCenter); p.setOpacity(1.0);
    }
    fn home(&self, p: &Pt, w: &QRectF) {
        let a = window(p, w); let ax = mid(&a).0; rr(p, &a, 8.0, "#161616", "#222222", 1.0); p.setOpacity(self.seg(0.0, 0.4)); self.text(p, &rf(a.left(), a.top() + 18.0, a.width(), 40.0), "09:41", 32, "#f1f1f1", Light, Al::AlignCenter);
        rr(p, &rf(ax - 80.0, a.top() + 66.0, 160.0, 18.0), 9.0, "#1b1b1b", "#2d2d2d", 0.8); p.setOpacity(1.0);
        for (i, ch) in ["Y", "G", "W", "+"].into_iter().enumerate() {
            let i = i as f64; let t = self.seg(0.3 + i * 0.12, 0.6 + i * 0.12); if t <= 0.0 { continue; } p.setOpacity(t); let q = rf(ax - 66.0 + i * 36.0, a.top() + 102.0 + 8.0 * (1.0 - t), 24.0, 24.0); let plus = ch == "+";
            rr(p, &q, 7.0, if plus { "#161616" } else { "#1d1d1d" }, if plus { "#3a3a3a" } else { "#2a2a2a" }, 1.0); self.text(p, &q, ch, 11, "#dddddd", Bold, Al::AlignCenter);
        }
        p.setOpacity(1.0);
    }
    fn split(&self, p: &Pt, w: &QRectF) {
        let a = window(p, w); let k = self.k.get(); let (m, s) = (self.seg(0.0, 0.45), self.seg(0.55, 0.85)); let (ax, ay) = mid(&a); let half = a.width() / 2.0;
        let left = rf(a.left(), a.top(), a.width() - (half + 3.0) * s, a.height()); rr(p, &left, 7.0, "#161616", "#222222", 1.0);
        for i in 0..5 { bar(p, &rf(left.left() + 10.0, left.top() + 12.0 + i as f64 * 14.0, (left.width() * if i % 2 == 1 { 0.7 } else { 0.85 } - 10.0).max(0.0), 5.0), "#262626"); }
        if 0.3 < k && k < 0.6 {   // strefa upuszczenia
            let n = pen(&rgba(243, 238, 230, 150), 1.2); n.setStyle(Qt::PenStyle::DashLine); p.setPen_Pen(&n); p.setBrush(&QBrush::new_Color(&rgba(243, 238, 230, 18))); p.drawRoundedRect(&rf(ax + 3.0, a.top() + 2.0, half - 5.0, a.height() - 4.0), 7.0, 7.0);
        }
        if s > 0.0 {
            let q = rf(a.right() - (half - 3.0) * s, a.top(), (half - 3.0) * s, a.height()); rr(p, &q, 7.0, "#161616", "#222222", 1.0);
            p.setOpacity(s); rr(p, &rf(q.left() + 10.0, q.top() + 12.0, q.width() * 0.5, 34.0), 5.0, "#2a2f3a", "", 1.0); p.setOpacity(1.0);
        }
        if k < 0.6 {   // karta leci za kursorem
            let x = w.left() + 26.0 + (ax + 40.0 - w.left() - 26.0) * m; let y = w.top() + 4.0 + (ay - w.top() - 4.0) * m;
            p.save(); p.translate_f_f(x, y); p.rotate(-4.0 * m); rr(p, &rf(0.0, 0.0, 74.0, 16.0), 5.0, "#262626", "#3a3a3a", 1.0); rr(p, &rf(5.0, 4.0, 8.0, 8.0), 2.0, "#3b5bdb", "", 1.0); p.restore();
        }
    }
    fn toolbar(&self, p: &Pt, r: &QRectF) {
        let b = rf(r.left() + 10.0, mid(r).1 - 26.0, r.width() - 20.0, 52.0); rr(p, &b, 14.0, "#151515", "#262626", 1.0); rr(p, &rf(b.left() + 12.0, b.top() + 13.0, b.width() * 0.42, 26.0), 13.0, "#0e0e0e", "#262626", 1.0);
        let kinds = ["shield", "split", "assistant", "grid", "menu"]; let k = self.k.get(); let hl = (k * 5.2) as usize % 5;
        for (i, kd) in kinds.into_iter().enumerate() {
            let q = rf(b.right() - 14.0 - (kinds.len() - i) as f64 * 38.0 - if i == 4 { 16.0 } else { 0.0 }, b.top() + 10.0, 32.0, 32.0);
            if i == hl && k < 0.97 { rr(p, &q, 9.0, "#232323", "#3a3a3a", 1.0); }
            glyph_c(kd, if i == hl { "#e6e6e6" } else { "#bdbdbd" }).paint(p, &q.adjusted(7.0, 7.0, -7.0, -7.0).toRect());
            if i == 0 {   // licznik zablokowanych
                let t = ((128.0 * self.seg(0.0, 0.8)) as i64).to_string(); let bw = 10.0 + 6.0 * t.len() as f64; let c = rf(q.right() - bw + 4.0, q.top() - 4.0, bw, 14.0);
                rr(p, &c, 7.0, "#ececec", "", 1.0); self.text(p, &c, &t, 9, "#111111", Bold, Al::AlignCenter);
            }
        }
    }
    fn panels(&self, p: &Pt, w: &QRectF) {
        let a = window(p, w); let pw = 96.0 * self.seg(0.0, 0.4); let gap = if pw != 0.0 { 4.0 } else { 0.0 }; let page = rf(a.left() + pw + gap, a.top(), a.width() - pw - gap, a.height()); rr(p, &page, 7.0, "#161616", "#222222", 1.0);
        let left = Al::AlignLeft | Al::AlignVCenter;
        for (i, name) in ["POGODA", "ZADANIA", "PACZKI"].into_iter().enumerate() {
            let n = i as f64; let t = self.seg(0.35 + n * 0.12, 0.65 + n * 0.12); if t <= 0.0 || pw < 20.0 { continue; } p.setOpacity(t); let c = rf(a.left(), a.top() + n * 52.0, pw, 46.0); rr(p, &c, 7.0, "#151515", "#242424", 1.0);
            self.text(p, &rf(c.left() + 8.0, c.top() + 4.0, pw - 10.0, 12.0), name, 7, "#7d7d7d", Bold, left);
            if i == 0 { self.text(p, &rf(c.left() + 8.0, c.top() + 16.0, 60.0, 26.0), "12°", 18, "#f1f1f1", Light, left); }
            else { bar(p, &rf(c.left() + 8.0, c.top() + 22.0, pw * 0.7, 5.0), "#2a2a2a"); bar(p, &rf(c.left() + 8.0, c.top() + 32.0, pw * 0.5, 5.0), "#2a2a2a"); }
        }
        p.setOpacity(1.0); rr(p, &rf(page.left() + 2.0, mid(&a).1 - 14.0, 7.0, 28.0), 3.0, "#1f1f1f", "#333333", 1.0);   // uchwyt przy krawędzi
    }
    fn ai(&self, p: &Pt, w: &QRectF) {
        let a = window(p, w); let pw = 118.0 * self.seg(0.0, 0.4); rr(p, &rf(a.left(), a.top(), a.width() - pw - if pw != 0.0 { 4.0 } else { 0.0 }, a.height()), 7.0, "#161616", "#222222", 1.0); if pw < 10.0 { return; }
        let q = rf(a.right() - pw, a.top(), pw, a.height()); rr(p, &q, 7.0, "#101010", "#222222", 1.0); let (l, t) = (q.left(), q.top());
        let seg = rf(l + 6.0, t + 6.0, pw - 12.0, 18.0); rr(p, &seg, 6.0, "#0a0a0a", "#262626", 0.8); let kx = self.seg(0.55, 0.8); let half = seg.width() / 2.0 - 2.0;
        rr(p, &rf(seg.left() + 2.0 + half * kx, seg.top() + 2.0, half, 14.0), 5.0, "#ececec", "", 1.0);
        if kx < 0.5 {
            for i in 0..3 { rr(p, &rf(l + 6.0 + i as f64 * 36.0, t + 30.0, 32.0, 12.0), 6.0, if i == 0 { "#1f1f1f" } else { "" }, "#2c2c2c", 0.8); }
            rr(p, &rf(l + 6.0, t + 48.0, pw - 12.0, 14.0), 5.0, "#161616", "#262626", 0.8); rr(p, &rf(q.right() - 70.0, t + 72.0, 64.0, 16.0), 7.0, "#ececec", "", 1.0); rr(p, &rf(l + 6.0, t + 96.0, 80.0, 30.0), 7.0, "#1a1a1a", "#2a2a2a", 0.8);
        } else {
            for (i, c) in ["#25d366", "#0a7cff", "#2aabee", "#5865f2"].into_iter().enumerate() {
                let i = i as f64; p.setOpacity(self.seg(0.75 + i * 0.05, 0.9 + i * 0.05)); p.no_pen(); p.brush(c); p.drawEllipse_PointF_f_f(&pf(l + 16.0, t + 40.0 + i * 24.0), 7.0, 7.0); bar(p, &rf(l + 28.0, t + 36.0 + i * 24.0, pw * 0.5, 5.0), "#2e2e2e");
            }
            p.setOpacity(1.0);
        }
    }
    fn menu(&self, p: &Pt, r: &QRectF) {
        let (cx, cy) = mid(r); let m = rf(cx - 130.0, cy - 110.0, 260.0, 220.0); p.setOpacity(self.seg(0.0, 0.3)); rr(p, &m, 14.0, "#121212", "#262626", 1.0); rr(p, &rf(m.left() + 10.0, m.top() + 10.0, m.width() - 20.0, 18.0), 9.0, "#1b1b1b", "#2d2d2d", 0.8); p.setOpacity(1.0);
        for (i, kd) in ["plus", "window", "private", "download", "gear", "history", "bookmark", "book", "key", "grid", "puzzle", "volume"].into_iter().enumerate() {
            let n = i as f64; let t = self.seg(0.2 + n * 0.05, 0.45 + n * 0.05); if t <= 0.0 { continue; } p.setOpacity(t);
            let q = rf(m.left() + 10.0 + (i % 6) as f64 * 41.0, m.top() + 40.0 + (i / 6) as f64 * 52.0 + 6.0 * (1.0 - t), 36.0, 44.0); rr(p, &q, 8.0, "#1a1a1a", "#262626", 0.8);
            glyph_c(kd, "#d6d6d6").paint(p, &rf(mid(&q).0 - 8.0, q.top() + 8.0, 16.0, 16.0).toRect()); bar(p, &rf(q.left() + 7.0, q.bottom() - 12.0, q.width() - 14.0, 4.0), "#333333");
        }
        for i in 0..3 { let i = i as f64; p.setOpacity(self.seg(0.75 + i * 0.05, 0.95)); bar(p, &rf(m.left() + 16.0, m.top() + 156.0 + i * 18.0, 120.0 - i * 20.0, 6.0), "#2a2a2a"); }
        p.setOpacity(1.0);
    }
    fn privacy(&self, p: &Pt, r: &QRectF) {
        let (cx, cy) = mid(r); let a = ease(self.k.get() / 0.4); let sc = 0.7 + 0.3 * a; let b = rf(cx - 40.0 * sc, cy - 80.0 * sc, 80.0 * sc, 80.0 * sc); p.setOpacity((a * 1.4).min(1.0)); rr(p, &b, 22.0 * sc, "#141414", "#2a2a2a", 1.0);
        glyph_c("lock", "#f3eee6").paint(p, &b.adjusted(22.0 * sc, 22.0 * sc, -22.0 * sc, -22.0 * sc).toRect()); p.setOpacity(1.0);
        for (i, (kd, t)) in [("shield", "Bez śledzenia"), ("user", "Bez kont"), ("reload", "Sama się aktualizuje")].into_iter().enumerate() {
            let i = i as f64; let k = self.seg(0.35 + i * 0.12, 0.65 + i * 0.12); if k <= 0.0 { continue; } p.setOpacity(k); let q = rf(cx - 90.0, cy + 18.0 + i * 30.0 + 6.0 * (1.0 - k), 180.0, 24.0); rr(p, &q, 12.0, "#141414", "#2a2a2a", 1.0);
            if kd != "user" { glyph_c(kd, "#cfcfcf").paint(p, &rf(q.left() + 10.0, q.top() + 5.0, 14.0, 14.0).toRect()); } self.text(p, &q.adjusted(28.0, 0.0, -8.0, 0.0), t, 11, "#dddddd", Normal, Al::AlignCenter);
        }
        p.setOpacity(1.0);
    }
}
impl Default for TourArt { fn default() -> Self { TourArt::new() } }

const STYLE: &str = r#"
            QLabel#tkick { color:#8a8a8a; font-size:11px; font-weight:700; letter-spacing:1.6px; }
            QLabel#ttitle { color:#f2f2f2; font-size:30px; font-weight:700; letter-spacing:-0.5px; }
            QLabel#tbody { color:#a8a8a8; font-size:15px; }
            QLabel#tkey { background:#1a1a1a; border:1px solid #2c2c2c; border-radius:8px; color:#d6d6d6;
                          font-size:12px; font-weight:600; padding:4px 9px; }
            QPushButton#tmain { background:#f3eee6; color:#111111; border:0; border-radius:19px; padding:0 22px;
                                min-height:38px; font-size:14px; font-weight:700; }
            QPushButton#tmain:hover { background:#ffffff; }
            QPushButton#tghost { background:transparent; color:#9a9a9a; border:0; border-radius:19px; padding:0 14px;
                                 min-height:38px; font-size:13px; }
            QPushButton#tghost:hover { background:#1c1c1c; color:#ffffff; }
            QPushButton#tsoft { background:#1a1a1a; color:#e6e6e6; border:1px solid #2c2c2c; border-radius:19px; padding:0 18px;
                                min-height:38px; font-size:13px; font-weight:600; }
            QPushButton#tsoft:hover { background:#222222; }"#;
class! {
    /// Przewodnik (pierwsze uruchomienie i menu Pomoc). Na końcu – opcjonalnie kreator ustawień (import, wyszukiwarka…).
    pub struct LunaTour(QDialog) { b: Br, pub art: TourArt, kick: QLabel, title: QLabel, body: QLabel, keys: QHBoxLayout, pub skip: QPushButton, pub setup: QPushButton, pub back: QPushButton, pub next: QPushButton, dots: QLabel, eff: QGraphicsOpacityEffect, i: Cell<usize>, fade: RefCell<Option<Tween>>, stars: OnceCell<Vec<[f64; 4]>> }
}
fn steps() -> List { txt::TOUR().l() }
impl LunaTour {
    pub fn new(b: &Br) -> LunaTour {
        let w = QDialog::new_Widget_WindowType(b.window(), Qt::WindowType::Dialog | Qt::WindowType::FramelessWindowHint); subclass(&w, "LunaTour");
        w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_TranslucentBackground, true); w.setFixedSize_i_i(900, 560); w.setStyleSheet(STYLE);
        let root = QVBoxLayout::new_Widget(w); root.setContentsMargins(28, 26, 28, 22); root.setSpacing(10); let mid = hbox(26); let art = TourArt::new(); mid.addWidget_Widget_i(art.w, 11);
        let tw = QWidget::new(); tw.setObjectName(b"clear"); let tv = QVBoxLayout::new_Widget(tw); tv.setContentsMargins(0, 0, 0, 0); tv.setSpacing(12); tv.addStretch_i(1);
        let label = |n: &[u8], wrap: bool| { let l = QLabel::new(); l.setObjectName(n); if wrap { l.setWordWrap(true); } tv.addWidget(l); l }; let (kick, title, body) = (label(b"tkick", false), label(b"ttitle", true), label(b"tbody", true));
        let keys = hbox(6); tv.addSpacing(4); tv.addLayout(keys); tv.addStretch_i(1); mid.addWidget_Widget_i(tw, 10); root.addLayout_Layout_i(mid, 1);
        let foot = hbox(8); let bt = |t: &str, n: &[u8]| { let b = QPushButton::new_s(t); b.setObjectName(n); hand(&b); b };
        let (skip, setup, back, next) = (bt("Pomiń", b"tghost"), bt("Przenieś dane i ustaw Lunę", b"tsoft"), bt("Wstecz", b"tghost"), bt("Dalej", b"tmain")); let dots = QLabel::new(); dots.setTextFormat(Qt::TextFormat::RichText);
        foot.addWidget(skip); foot.addStretch_i(1); foot.addWidget(dots); foot.addStretch_i(1); foot.addWidget(setup); foot.addWidget(back); foot.addWidget(next); root.addLayout(foot);
        let eff = QGraphicsOpacityEffect::new_Object(tw); tw.setGraphicsEffect(eff);
        let me = LunaTour::make(w, b.clone(), art, kick, title, body, keys, skip, setup, back, next, dots, eff, Cell::new(0), RefCell::default(), OnceCell::new());
        skip.on_clicked(bind!(me, |_c| me.finish())); setup.on_clicked(bind!(me, |_c| me.open_wizard())); back.on_clicked(bind!(me, |_c| me.prev())); next.on_clicked(bind!(me, |_c| me.advance()));
        shortcut("Right", w, bind!(me, | | me.advance())); shortcut("Left", w, bind!(me, | | me.prev())); w.on_finished(bind!(me, |_r| me.stop()));   // po zamknięciu nic już nie pracuje w tle
        w.set_paintEvent(bind!(me, |_e| me.paint()));
        w.set_showEvent(bind!(me, |e| { me.w.base_showEvent(e); let p = me.w.parentWidget(); if !p.is_null() { let c = p.mapToGlobal(&p.rect().center()); me.w.move_i_i(c.x() - me.w.width().div_euclid(2), c.y() - me.w.height().div_euclid(2)); } }));
        me.go(0, false); me
    }
    /// Pokazuje przewodnik bez czekania; po zamknięciu okno samo się usuwa.
    pub fn open(b: &Br) -> LunaTour { let t = LunaTour::new(b); let w = t.w; w.on_finished(move |_| w.deleteLater()); w.open(); t }
    pub fn step(&self) -> usize { self.i.get() }
    fn stop(&self) { self.art.stop(); let f = self.fade.borrow().clone(); if let Some(f) = f { f.stop(false); } }
    /// Czy któraś animacja jeszcze trwa.
    pub fn animating(&self) -> bool { self.art.running() || self.fade.borrow().as_ref().is_some_and(|f| f.running()) }
    #[doc(hidden)] pub fn stan_animacji(&self) -> (bool, bool) { (self.fade.borrow().as_ref().is_some_and(|f| f.running()), self.art.running()) }
    /// Kończy pojawianie się tekstu i ustawia ilustrację w danym miejscu – do podglądu i testów.
    #[doc(hidden)] pub fn set_progress(&self, k: f64) { self.stop(); self.eff.setOpacity(1.0); self.art.set_progress(k); }
    fn paint(&self) {
        let p = Pt::aa(&*self.w); let r = QRectF::new_Rect(&self.w.rect()).adjusted(1.0, 1.0, -1.0, -1.0); let (w, h) = (r.width(), r.height()); let path = QPainterPath::new(); path.addRoundedRect(&r, 22.0, 22.0); p.fillPath(&path, &brush("#070708"));
        let g = QRadialGradient::new_PointF_f(&pf(w * 0.3, h * 0.42), w * 0.55); g.setColorAt(0.0, &rgba(243, 238, 230, 22)); g.setColorAt(1.0, &rgba(0, 0, 0, 0)); p.fillPath(&path, &grad(&g));
        let stars = self.stars.get_or_init(|| { let mut n = PyRandom::new(5); (0..90).map(|_| { let x = n.random() * w; let y = n.random() * h; let a = 0.1 + n.random() * 0.45; [x, y, a, 0.3 + n.random()] }).collect() });
        p.save(); p.setClipPath(&path); p.no_pen(); for [x, y, a, z] in stars { p.setBrush(&QBrush::new_Color(&rgba(243, 238, 230, (255.0 * a) as i64))); p.drawEllipse_PointF_f_f(&pf(*x, *y), *z, *z); }
        p.restore(); p.setPen_Pen(&pen(&col("#262626"), 1.0)); p.setBrush_BrushStyle(Qt::BrushStyle::NoBrush); p.drawPath(&path);
    }
    pub fn advance(&self) { if self.i.get() + 1 >= steps().len() { self.finish(); } else { self.go(self.i.get() + 1, true); } }
    pub fn prev(&self) { self.go(self.i.get().saturating_sub(1), true); }
    pub fn go(&self, i: usize, sound: bool) {
        let all = steps(); let n = all.len(); let i = i.min(n.saturating_sub(1)); self.i.set(i); let s = all.at(i as i64);
        self.kick.setText(&format!("{}   ·   {} / {n}", s.at(1).s(), i + 1)); self.title.setText(&s.at(2).s()); self.body.setText(&s.at(3).s());
        while self.keys.count() > 0 { let it = self.keys.takeAt(0); let w = it.widget(); if !w.is_null() { w.deleteLater(); } it.delete(); }
        for k in s.at(4).l().strs() { let l = QLabel::new_s(&k); l.setObjectName(b"tkey"); self.keys.addWidget(l); } self.keys.addStretch_i(1);
        let last = i + 1 == n; self.next.setText(if last { "Zaczynamy" } else { "Dalej" }); self.back.setVisible(i > 0); self.skip.setVisible(!last); self.setup.setVisible(last); self.dots.setText(&dots(n, i, "#f3eee6", "#333333", 14, "&nbsp;"));
        self.art.show_kind(&s.at(0).s()); let old = self.fade.borrow_mut().take(); if let Some(o) = old { o.stop(false); o.w.deleteLater(); }
        self.eff.setOpacity(0.0); let e = self.eff; let t = Tween::new(&self.w, move |v| e.setOpacity(v), 420, None); *self.fade.borrow_mut() = Some(t.clone()); t.start(); if sound { ui_sound(&format!("pop{}", i % 5), 0.4, 0); }
    }
    pub fn finish(&self) { let st = self.b.store(); st.settings.set("tour_seen", true); st.settings.set("onboarded", true); st.save_soon(); self.w.accept(); }
    pub fn open_wizard(&self) { let b = self.b.clone(); self.finish(); single_shot(0, move || b.show_welcome()); }
}
