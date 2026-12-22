//! Okno „Dodaj aplikacje”, obrazki pogody, kalendarz aktywności i drobne elementy wspólne.
use crate::{fmt::weekday, kit::*};
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use Qt::AlignmentFlag as Al;

class! {
    /// Własna strona + wybór z listy popularnych aplikacji.
    pub struct AddDialog(QDialog) { pub name: QLineEdit, pub url: QLineEdit, pub list: QListWidget }
}
/// `str.capitalize()`
fn capitalize(s: &str) -> String { upper_first(&s.to_lowercase()) }
impl AddDialog {
    /// `existing` – adresy, które już są na ekranie głównym.
    pub fn new(parent: impl Ptr<QWidget>, existing: &[String]) -> AddDialog {
        let w = QDialog::new_Widget(parent); w.setWindowTitle("Dodaj aplikacje"); w.resize(&fit_size(420, 540));
        let lay = QVBoxLayout::new_Widget(w); lay.setSpacing(8); let h2 = |t: &str| { let l = QLabel::new_s(t); l.setObjectName(b"h2"); lay.addWidget(l); };
        h2("Własna strona"); let field = |t: &str| { let e = QLineEdit::new(); e.setPlaceholderText(t); lay.addWidget(e); e };
        let name = field("Nazwa (opcjonalnie)"); let url = field("Adres, np. wp.pl"); h2("Popularne – zaznacz, które dodać");
        let list = QListWidget::new();
        for c in txt::CATALOG().l().iter() {
            let (n, u) = (c.at(0).s(), c.at(1).s()); let have = existing.contains(&u);
            let it = QListWidgetItem::new_s(&(n + if have { "  (już dodano)" } else { "" })); it.setData(Qt::ItemDataRole::UserRole, &c.json());
            if have { it.setFlags(Qt::ItemFlag::NoItemFlags); } else { it.setFlags(it.flags() | Qt::ItemFlag::ItemIsUserCheckable); it.setCheckState(Qt::CheckState::Unchecked); }
            list.addItem(it);
        }
        lay.addWidget(list); let bb = QDialogButtonBox::new_StandardButton(QDialogButtonBoxE::StandardButton::Ok | QDialogButtonBoxE::StandardButton::Cancel);
        bb.on_accepted(move || w.accept()); bb.on_rejected(move || w.reject()); lay.addWidget(bb); AddDialog::make(w, name, url, list)
    }
    /// Wybrane pozycje: (nazwa, adres).
    pub fn chosen(&self) -> Vec<(String, String)> {
        let mut out = vec![]; let t = self.url.text();
        if !strip(&t).is_empty() { let u = normalize(&t); let n = strip(&self.name.text()).to_owned(); out.push((if n.is_empty() { capitalize(host_of(&u).split('.').next().unwrap_or("")) } else { n }, u)); }
        for i in 0..self.list.count() { let it = self.list.item(i); if it.checkState() == Qt::CheckState::Checked { let d = V::from(it.data(Qt::ItemDataRole::UserRole)); out.push((d.at(0).s(), d.at(1).s())); } }
        out
    }
    pub fn exec(&self) -> bool { self.w.exec() == QDialogE::DialogCode::Accepted }
}

/// Opis i rodzaj obrazka dla kodu pogody WMO.
pub fn wmo(code: &V) -> Option<(String, String)> { let k = code.num()?; if k.fract() != 0.0 { return None; } let v = txt::WMO().get(&(k as i64).to_string()); v.list().map(|l| (l.at(0).s(), l.at(1).s())) }
/// Obrazek pogody 64×64: sun, moon, partly, cloud, rain, snow, storm, fog.
pub fn weather_pixmap(kind: &str) -> QPixmap {
    let pm = clear_pixmap(64, 64); let p = Pt::aa(&pm); p.setPen_Pen(&round_pen(&col("#ececec"), 3.0)); let nob = || p.setBrush_BrushStyle(Qt::BrushStyle::NoBrush); nob();
    let sun = |cx: f64, cy: f64, r: f64, ray: f64| {
        p.drawEllipse_PointF_f_f(&pf(cx, cy), r, r);
        for i in 0..8 { let a = i as f64 * std::f64::consts::PI / 4.0; p.drawLine_PointF_PointF(&pf(cx + (r + 4.0) * a.cos(), cy + (r + 4.0) * a.sin()), &pf(cx + (r + 4.0 + ray) * a.cos(), cy + (r + 4.0 + ray) * a.sin())); }
    };
    let cloud = |x: f64, y: f64| {   // suma kształtów = jeden obrys chmury
        let q = QPainterPath::new(); q.setFillRule(Qt::FillRule::WindingFill); q.addEllipse(&rf(10.0 + x, 30.0 + y, 20.0, 20.0)); q.addEllipse(&rf(22.0 + x, 20.0 + y, 26.0, 26.0));
        q.addEllipse(&rf(40.0 + x, 30.0 + y, 18.0, 18.0)); q.addRect(&rf(20.0 + x, 36.0 + y, 30.0, 14.0)); p.brush("#161616"); p.drawPath(&q.simplified()); nob();
    };
    match kind {
        "sun" => sun(32.0, 32.0, 9.0, 6.0),
        "moon" => { let a = QPainterPath::new(); a.addEllipse(&rf(16.0, 12.0, 32.0, 32.0)); let b = QPainterPath::new(); b.addEllipse(&rf(26.0, 6.0, 32.0, 32.0)); p.drawPath(&a.subtracted(&b)); }
        "partly" => { sun(24.0, 24.0, 7.0, 5.0); cloud(4.0, 8.0); } "cloud" => cloud(0.0, 0.0),
        "rain" => { cloud(0.0, -8.0); for x in [22, 32, 42] { p.drawLine_i_i_i_i(x, 46, x - 3, 55); } }
        "snow" => { cloud(0.0, -8.0); p.brush("#ececec"); for (x, y) in [(22.0, 48.0), (32.0, 54.0), (42.0, 48.0)] { p.drawEllipse_PointF_f_f(&pf(x, y), 1.8, 1.8); } }
        "storm" => { cloud(0.0, -8.0); p.polyline(&[(35.0, 40.0), (28.0, 50.0), (35.0, 50.0), (30.0, 60.0)]); }
        "fog" => for (a, b, y) in [(14, 50, 24), (20, 54, 34), (14, 46, 44)] { p.drawLine_i_i_i_i(a, y, b, y); },
        _ => {}
    }
    drop(p); pm
}

fn count(days: &Dict, day: i64) -> f64 { days.get(&iso(day)).f() }
fn small_font(p: &Pt, px: i64) { let f = p.font(); f.setPixelSize(px); p.setFont(&f); }
const W: i64 = 15; const C: i64 = 12; const G: i64 = 3; const STEP: i64 = C + G;
const LX: i64 = 18; const TY: i64 = 16;   // miejsce na podpisy dni tygodnia (lewo) i miesięcy (góra)
const MONTHS: [&str; 12] = ["sty", "lut", "mar", "kwi", "maj", "cze", "lip", "sie", "wrz", "paź", "lis", "gru"];
/// Jasność pola kalendarza (0–4) dla liczby aktywności.
pub fn heat_level(n: f64) -> i64 { if n <= 0.0 { 0 } else if n <= 2.0 { 1 } else if n <= 6.0 { 2 } else if n <= 14.0 { 3 } else { 4 } }
fn heat_start(today: i64) -> i64 { today - weekday(today) - 7 * (W - 1) }
/// Podpowiedź nad polem kalendarza w punkcie (x, y).
pub fn heat_tip(store: &Store, x: f64, y: f64) -> String {
    let (c, r) = (((x - LX as f64) / STEP as f64).floor(), ((y - TY as f64) / STEP as f64).floor());
    if !(0.0..W as f64).contains(&c) || !(0.0..7.0).contains(&r) { return String::new(); }
    let t = today(); let d = heat_start(t) + c as i64 * 7 + r as i64; if d > t { return String::new(); }
    let (yy, m, dd) = civil_from_days(d); format!("{dd:02}.{m:02}.{yy} — aktywność: {}", get_or(&store.settings.get("days").d(), &iso(d), 0).text())
}
/// Kalendarz aktywności jak na GitHubie: kolumny = tygodnie (pn–nd), jasność = liczba aktywności. (`Heatmap`)
pub fn heatmap(store: &Store) -> QWidget {
    let w = sub_widget("Heatmap", Nil); w.setMouseTracking(true); w.setFixedSize_i_i(LX + W * STEP - G, TY + 7 * STEP - G + 26);
    let s = store.clone(); w.set_mouseMoveEvent(move |e| { let p = e.position(); w.setToolTip(&heat_tip(&s, p.x(), p.y())); });
    let s = store.clone(); w.set_paintEvent(move |_| {
        let p = Pt::aa(&w); let days = s.settings.get("days").d(); let t = today(); let start = heat_start(t); small_font(&p, 9); p.pen("#6b6b6b");
        let left = Al::AlignLeft | Al::AlignVCenter; let r = |x: i64, y: i64, w: i64, h: i64| rf(x as f64, y as f64, w as f64, h as f64);
        for (row, n) in [(0, "Pn"), (2, "Śr"), (4, "Pt")] { p.drawText_RectF_i_s(&r(0, TY + row * STEP - 1, LX - 2, C + 2), left, n); }
        let month = |c: i64| civil_from_days(start + 7 * c).1; let mut last = -9;
        for c in 0..W { let m = month(c); if (if c == 0 { month(1) == m } else { m != month(c - 1) }) && c - last >= 3 { p.drawText_RectF_i_s(&r(LX + c * STEP, 0, 30, TY - 3), left, MONTHS[m as usize - 1]); last = c; } }
        let lv = txt::LEVELS();
        for c in 0..W { for row in 0..7 {
            let d = start + c * 7 + row; if d > t { continue; } let q = r(LX + c * STEP, TY + row * STEP, C, C);
            p.no_pen(); p.brush(&lv.at(heat_level(count(&days, d))).s()); p.drawRoundedRect(&q, 3.0, 3.0);
            if d == t { p.setPen_Pen(&pen(&col("#ffffff"), 1.0)); p.setBrush_BrushStyle(Qt::BrushStyle::NoBrush); p.drawRoundedRect(&q.adjusted(0.5, 0.5, -0.5, -0.5), 3.0, 3.0); }
        } }
        let y = TY + 7 * STEP - G + 10; p.pen("#6b6b6b"); p.drawText_RectF_i_s(&r(LX, y, 40, C), left, "Mniej"); let mut x = LX + 36;
        for l in lv.l().iter() { p.no_pen(); p.brush(&l.s()); p.drawRoundedRect(&r(x, y, C, C), 3.0, 3.0); x += C + 2; }
        p.pen("#6b6b6b"); p.drawText_RectF_i_s(&r(x + 4, y, 50, C), left, "Więcej");
    }); w
}
/// Siedem kółek: które dni bieżącego tygodnia były aktywne. (`WeekStrip`)
pub fn week_strip(store: &Store) -> QWidget {
    let w = sub_widget("WeekStrip", Nil); w.setFixedHeight(48); let s = store.clone();
    w.set_paintEvent(move |_| {
        let p = Pt::aa(&w); let days = s.settings.get("days").d(); let t = today(); let mon = t - weekday(t); let step = w.width() as f64 / 7.0; small_font(&p, 10); let nob = || p.setBrush_BrushStyle(Qt::BrushStyle::NoBrush);
        for (i, n) in ["P", "W", "Ś", "C", "P", "S", "N"].iter().enumerate() {
            let d = mon + i as i64; let (cx, cy) = (step * (i as f64 + 0.5), 15.0);
            if count(&days, d) > 0.0 && d <= t {
                p.no_pen(); p.brush("#ececec"); p.drawEllipse_PointF_f_f(&pf(cx, cy), 11.0, 11.0); p.setPen_Pen(&round_pen(&col("#111111"), 2.0)); p.polyline(&[(cx - 4.0, cy), (cx - 1.0, cy + 3.5), (cx + 4.5, cy - 3.0)]);
            } else { p.setPen_Pen(&pen(&col("#2f2f2f"), 1.6)); nob(); p.drawEllipse_PointF_f_f(&pf(cx, cy), 10.5, 10.5); }
            if d == t { p.setPen_Pen(&pen(&col("#6f6f6f"), 1.0)); nob(); p.drawEllipse_PointF_f_f(&pf(cx, cy), 14.0, 14.0); }
            p.pen(if d == t { "#ffffff" } else { "#7a7a7a" }); p.drawText_RectF_i_s(&rf(cx - 12.0, 33.0, 24.0, 13.0), Al::AlignCenter, n);
        }
    }); w
}
pub fn dni(n: i64) -> &'static str { if n == 1 { "dzień" } else { "dni" } }
/// Wiersz „nazwa … wartość”; zwraca etykietę wartości.
pub fn stat_row(layout: &QBoxLayout, label: &str) -> QLabel {
    let h = QHBoxLayout::new(); let a = QLabel::new_s(label); a.setObjectName(b"muted2"); let v = QLabel::new_s("–"); v.setObjectName(b"h3");
    h.addWidget(a); h.addStretch(); h.addWidget(v); layout.addLayout(h); v
}
/// Nagłówek części widgetu.
pub fn section(text: &str) -> QLabel { let c = QLabel::new_s(&text.to_uppercase()); c.setObjectName(b"cap"); c }
