//! Rysunki „Roku w Lunie”: slajdy 1080×1920 i plakat 1080×1350. Jeden Księżyc przechodzi przez wszystkie sceny.
use crate::{hooks::*, kit::thousands, report::blocked_mb};
use luna_base::{Period, Recap, civil_from_days, days_from_civil, local_parts, odm, year_log};
use luna_core::qt::*;
use luna_ui::*;
use std::{collections::HashMap, time::{Duration, SystemTime, UNIX_EPOCH}};

pub const W: f64 = 1080.0; pub const H: f64 = 1920.0;
/// Tyle trwa wejście slajdu; potem obraz stoi w miejscu.
pub const MOVE_MS: f64 = 2200.0;
pub const CLOSE: (f64, f64) = (1010.0, 90.0); pub const PAUSE: (f64, f64) = (926.0, 90.0); pub const SAVE: (f64, f64) = (1000.0, 1836.0);
pub const POSTER_BTNS: [(f64, f64, f64, f64); 3] = [(110.0, 1600.0, 370.0, 96.0), (500.0, 1600.0, 190.0, 96.0), (710.0, 1600.0, 260.0, 96.0)];
pub const MONTHS: [&str; 12] = ["styczeń", "luty", "marzec", "kwiecień", "maj", "czerwiec", "lipiec", "sierpień", "wrzesień", "październik", "listopad", "grudzień"];
const OF: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const SHORT: [&str; 12] = ["sty", "lut", "mar", "kwi", "maj", "cze", "lip", "sie", "wrz", "paź", "lis", "gru"];
const WDAY: [&str; 7] = ["w poniedziałek", "we wtorek", "w środę", "w czwartek", "w piątek", "w sobotę", "w niedzielę"];
/// Dawne nazwy pełni w kolejnych miesiącach.
const FULL: [&str; 12] = ["Wilczy Księżyc", "Śnieżny Księżyc", "Robaczy Księżyc", "Różowy Księżyc", "Kwiatowy Księżyc", "Truskawkowy Księżyc", "Koźli Księżyc", "Jesiotrowy Księżyc", "Żniwny Księżyc", "Księżyc Łowców", "Bobrowy Księżyc", "Zimny Księżyc"];
const CREAM: &str = "#efe9d8"; const SOFT: &str = "#a9a49a"; const GREY: &str = "#8f8f96";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slide { Intro, Days, Time, Pages, Clock, Ads, Sites, Streak, Full, Poster }
impl Slide { /** Slajd z nazwami stron zostaje tylko na ekranie. */ pub fn shareable(self) -> bool { self != Slide::Sites } }

pub fn big(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }
fn day_name(d: i64) -> String { let (_, m, n) = civil_from_days(d); format!("{n} {}", OF[(m - 1) as usize]) }
fn midnight(day: i64) -> SystemTime { let utc = day * 86400; let p = local_parts(UNIX_EPOCH + Duration::from_secs(utc.max(0) as u64)); let off = days_from_civil(p[0], p[1], p[2]) * 86400 + p[3] * 3600 + p[4] * 60 - utc; UNIX_EPOCH + Duration::from_secs((utc - off).max(0) as u64) }
/// Faza w południe danego dnia.
pub fn phase(day: i64) -> f64 { moon_angle(midnight(day) + Duration::from_secs(43200)) }
fn phase_name(a: f64) -> &'static str { let i = match a as i64 { 0..=22 | 338..=360 => 0, 23..=67 => 1, 68..=112 => 2, 113..=164 => 3, 165..=195 => 4, 196..=247 => 5, 248..=292 => 6, _ => 7 }; PHASES[i].1 }
/// Dni, w których wypadła pełnia.
fn full_moons(a: i64, z: i64) -> Vec<i64> { (a..z).filter(|d| { let (x, y) = (moon_angle(midnight(*d)), moon_angle(midnight(*d + 1))); x < 180.0 && y >= 180.0 && y - x < 40.0 }).collect() }

/// Dane pokazu dla jednego okresu, policzone raz.
pub struct Show { pub p: Period, pub r: Recap, pub slides: Vec<Slide>, now: i64, first: i64, last: i64, full: Vec<i64>, active: HashMap<i64, i64>, icons: Vec<QIcon> }
impl Show {
    pub fn new(b: &Br, p: Period) -> Show { let st = b.store(); let r = year_log().recap(&st.settings.get("days").d(), p); let ic = r.hosts.iter().take(5).map(|h| mini_icon(&h.0, &format!("https://{}/", h.0))).collect(); Show::of(p, r, luna_base::today(), ic) }
    pub fn of(p: Period, r: Recap, now: i64, icons: Vec<QIcon>) -> Show {
        let first = r.days.first().map_or(p.first(), |x| x.0); let last = r.days.last().map_or(first, |x| x.0); let full = full_moons(first, p.end().min(now + 1)); let hours: i64 = r.hours.iter().sum();
        let slides = [(Slide::Intro, true), (Slide::Days, true), (Slide::Time, r.minutes >= 30), (Slide::Pages, r.pages > 0), (Slide::Clock, hours >= 20), (Slide::Ads, r.blocked >= 10), (Slide::Sites, r.hosts.len() >= 3), (Slide::Streak, r.streak.1 >= 2), (Slide::Full, !full.is_empty()), (Slide::Poster, true)].into_iter().filter(|x| x.1).map(|x| x.0).collect();
        Show { active: r.days.iter().copied().collect(), p, r, slides, now, first, last, full, icons }
    }
    /// „Rok w Lunie 2026” albo „Grudzień 2026”.
    pub fn title(&self) -> String { if self.p.month == 0 { format!("Rok w Lunie {}", self.p.year) } else { format!("{} {}", big(MONTHS[self.p.month as usize - 1]), self.p.year) } }
    /// Pora, w której Luna jest używana najczęściej: (0 – rano, 1 – dzień, 2 – wieczór, 3 – noc).
    fn part(&self) -> usize { let h = &self.r.hours; let s = |r: &[usize]| r.iter().map(|i| h[*i]).sum::<i64>() as f64 / r.len() as f64; let v = [s(&[5, 6, 7, 8, 9]), s(&[10, 11, 12, 13, 14, 15, 16]), s(&[17, 18, 19, 20, 21]), s(&[22, 23, 0, 1, 2, 3, 4])]; (0..4).fold(0, |b, i| if v[i] > v[b] { i } else { b }) }
}

// --- drobne narzędzia ---
pub fn font(p: &QPainter, px: f64, weight: i64, serif: bool) { let f = QFont::new_s(if serif { "Playfair Display, Georgia, Noto Serif" } else { "Inter, Segoe UI, Noto Sans" }); f.setPixelSize(px.round().max(1.0) as i64); f.setWeight(weight); if px >= 90.0 && !serif { f.setLetterSpacing(1, -px * 0.03); } p.setFont(&f); }
fn ease(x: f64) -> f64 { let x = x.clamp(0.0, 1.0); 1.0 - (1.0 - x).powi(3) }
fn both(x: f64) -> f64 { let x = x.clamp(0.0, 1.0); if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 } }
fn mix(a: f64, b: f64, k: f64) -> f64 { a + (b - a) * k }
/// Malarz slajdu: czas od wejścia, przezroczystość i skala ekranu.
struct Ink<'a> { p: &'a QPainter, scale: f64, t: f64, a: f64 }
impl Ink<'_> {
    /// Postęp elementu wchodzącego po `from` ms przez `dur` ms.
    fn e(&self, from: f64, dur: f64) -> f64 { ease((self.t - from) / dur) }
    fn alpha(&self, a: f64) { self.p.setOpacity((self.a * a).clamp(0.0, 1.0)); }
    /// Napis wjeżdżający lekko z dołu; `al` – jak w Qt (0x84 środek, 0x81 lewo, 0x82 prawo).
    #[allow(clippy::too_many_arguments)] fn text(&self, s: &str, x: f64, y: f64, w: f64, h: f64, px: f64, wt: i64, serif: bool, c: &str, al: i64, from: f64) {
        let e = self.e(from, 620.0); if e <= 0.0 { return; } self.alpha(e); font(self.p, px, wt, serif); self.p.pen_(c); self.p.drawText_RectF_i_s(&rf(x, y + (1.0 - e) * 34.0, w, h), al, s);
    }
    /// Napis na środku; za długi jest zmniejszany do szerokości karty.
    #[allow(clippy::too_many_arguments)] fn mid(&self, s: &str, y: f64, px: f64, wt: i64, serif: bool, c: &str, from: f64) { font(self.p, px, wt, serif); let w = self.p.fontMetrics().horizontalAdvance(s) as f64; let px = if w > W - 130.0 { px * (W - 130.0) / w } else { px }; self.text(s, 0.0, y, W, px * 1.4, px, wt, serif, c, 0x84, from); }
    fn wrap(&self, s: &str, y: f64, px: f64, c: &str, from: f64) { self.text(s, 110.0, y, W - 220.0, px * 4.6, px, 400, false, c, 0x24 | 0x1000, from); }
    fn kicker(&self, s: &str, y: f64, from: f64) { let e = self.e(from, 620.0); if e <= 0.0 { return; } self.alpha(e); let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(30); f.setWeight(600); f.setLetterSpacing(1, 6.0); self.p.setFont(&f); self.p.pen_(SOFT); self.p.drawText_RectF_i_s(&rf(0.0, y + (1.0 - e) * 24.0, W, 44.0), 0x84, &s.to_uppercase()); }
    /// Liczba, która dolicza do wartości.
    fn count(&self, n: i64, y: f64, px: f64, from: f64) { let k = ease((self.t - from) / 1150.0); self.mid(&thousands((n as f64 * k).round() as i64), y, px, 300, false, "#fbf8ef", from); }
    fn moon(&self, x: f64, y: f64, d: f64, angle: f64, a: f64) { if a <= 0.01 { return; } self.alpha(a); disc(self.p, x, y, d, angle, self.scale); }
    fn round(&self, x: f64, y: f64, w: f64, h: f64, r: f64, c: &str) { self.p.setPen_PenStyle(Qt::PenStyle::NoPen); self.p.setBrush(&brush(c)); self.p.drawRoundedRect(&rf(x, y, w, h), r, r); }
}
trait PenStr { fn pen_(&self, c: &str); } impl PenStr for QPainter { fn pen_(&self, c: &str) { self.setPen(&col(c)); } }
/// Mały Księżyc; faza zaokrąglona do 12°, żeby cały rok korzystał z trzydziestu gotowych obrazków.
fn disc(p: &QPainter, x: f64, y: f64, d: f64, angle: f64, scale: f64) { draw_disc(p, (x, y), d, (angle / 12.0).round() * 12.0, scale, false); }

/// Gdzie na slajdzie jest wielki Księżyc. `red` – zaćmienie: 1 brak, 0 pełne.
#[derive(Clone, Copy)] struct Spot { x: f64, y: f64, d: f64, angle: f64, a: f64, red: f64, tint: [f64; 3] }
fn spot(s: &Show, k: Slide, t: f64) -> Spot {
    let o = Spot { x: 540.0, y: 700.0, d: 620.0, angle: 180.0, a: 1.0, red: 1.0, tint: [26.0, 25.0, 28.0] };
    match k {
        Slide::Intro => Spot { y: 660.0, d: 640.0, angle: phase(s.last).clamp(40.0, 320.0), ..o }, Slide::Days => Spot { y: 350.0, d: 270.0, angle: 90.0, tint: [20.0, 26.0, 38.0], ..o },
        Slide::Time => { let (x, y) = orbit(orbit_part(s) * both((t - 300.0) / 1500.0)); Spot { x, y, d: 150.0, angle: 90.0, tint: [18.0, 28.0, 44.0], ..o } }
        Slide::Pages => { let d = s.r.best.map_or(s.last, |b| b.0); Spot { y: 500.0, d: 500.0, angle: phase(d).clamp(30.0, 330.0), tint: [34.0, 29.0, 22.0], ..o } }
        Slide::Clock => { let (a, tint) = [(310.0, [44.0, 32.0, 30.0]), (270.0, [30.0, 36.0, 46.0]), (90.0, [40.0, 28.0, 42.0]), (180.0, [18.0, 22.0, 42.0])][s.part()]; Spot { y: 720.0, d: 330.0, angle: a, tint, ..o } }
        Slide::Ads => Spot { y: 600.0, d: 560.0, red: 1.0 - both((t - 250.0) / 1500.0), tint: [52.0, 22.0, 14.0], ..o }, Slide::Sites => Spot { x: 960.0, y: 260.0, d: 760.0, angle: 230.0, a: 0.34, ..o },
        Slide::Streak => Spot { y: 2130.0, d: 1500.0, a: 0.85, tint: [40.0, 34.0, 24.0], ..o }, Slide::Full => Spot { y: 400.0, d: 420.0, tint: [38.0, 35.0, 28.0], ..o }, Slide::Poster => Spot { y: 780.0, d: 900.0, a: 0.0, ..o },
    }
}
/// Orbita na slajdzie z czasem: `f` – część obiegu.
fn orbit(f: f64) -> (f64, f64) { let a = -2.62 + f * std::f64::consts::TAU; let (x, y) = (390.0 * a.cos(), 165.0 * a.sin()); let r: f64 = -0.24; (540.0 + x * r.cos() - y * r.sin(), 560.0 + x * r.sin() + y * r.cos()) }
/// Księżyc przelatuje 3680 km na godzinę, a cała orbita to 2,4 mln km.
fn km(s: &Show) -> f64 { s.r.minutes as f64 / 60.0 * 3680.0 }
fn orbit_part(s: &Show) -> f64 { (km(s) / 2_400_000.0).clamp(0.05, 0.97) }

/// Cały slajd z tłem; `from` – poprzedni, z którego płynnie przechodzi Księżyc i napisy.
pub fn scene(p: &QPainter, scale: f64, s: &Show, i: usize, from: Option<usize>, t: f64) {
    let Some(kind) = s.slides.get(i).copied() else { return }; let k = both(t / 900.0); let to = spot(s, kind, t); let old = from.and_then(|f| s.slides.get(f)).map(|f| (*f, spot(s, *f, MOVE_MS)));
    let m = match old { Some((_, o)) => { let j = |a: f64, b: f64| mix(a, b, k); Spot { x: j(o.x, to.x), y: j(o.y, to.y), d: j(o.d, to.d), angle: if k < 0.5 { o.angle } else { to.angle }, a: j(o.a, to.a), red: if o.red < 1.0 { j(o.red, to.red) } else { to.red }, tint: [j(o.tint[0], to.tint[0]), j(o.tint[1], to.tint[1]), j(o.tint[2], to.tint[2])] } } None => Spot { a: to.a * ease(t / 700.0), y: to.y + (1.0 - ease(t / 900.0)) * 60.0, ..to } };
    p.setOpacity(1.0); p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&brush("#060607")); p.drawRect(&rf(0.0, 0.0, W, H)); let g = QRadialGradient::new_PointF_f(&pf(m.x, m.y.min(1700.0)), 1150.0); let c = m.tint; g.setColorAt(0.0, &rgba(c[0] as i64, c[1] as i64, c[2] as i64, 255)); g.setColorAt(1.0, &rgba(6, 6, 7, 255)); p.setBrush(&grad(&g)); p.drawRect(&rf(0.0, 0.0, W, H));
    let shift = old.map_or(i as f64, |_| mix(from.unwrap_or(i) as f64, i as f64, k)); stars(p, shift); let ink = |t: f64, a: f64| Ink { p, scale, t, a };
    if kind == Slide::Time || old.is_some_and(|o| o.0 == Slide::Time) { let a = if kind == Slide::Time { ease(t / 700.0) } else { 1.0 - k }; earth(&ink(t, a), s, if kind == Slide::Time { both((t - 300.0) / 1500.0) } else { 1.0 }); }
    if m.a > 0.01 { p.setOpacity(m.a); let px = old.map_or(to.d, |(_, o)| if t < MOVE_MS { moon_px(&o, &to) } else { to.d }) * scale; match old { Some((_, o)) if (o.angle - to.angle).abs() > 6.0 && k > 0.0 && k < 1.0 => { draw_disc_px(p, (m.x, m.y), m.d, o.angle, o.d * scale, false); p.setOpacity(m.a * k); draw_disc_px(p, (m.x, m.y), m.d, to.angle, px, false); } _ => draw_disc_px(p, (m.x, m.y), m.d, m.angle, px, false) } if m.red < 1.0 { p.setOpacity(m.a); shadow(p, m.x, m.y, m.d, m.red); } }
    if let Some((o, _)) = old && t < 260.0 { let a = 1.0 - t / 260.0; p.save(); p.translate(&pf(0.0, -40.0 * (1.0 - a))); body(&ink(MOVE_MS, a), s, o); p.restore(); }
    let t0 = if old.is_some() { t - 400.0 } else { t }; body(&ink(if t >= MOVE_MS { f64::MAX / 4.0 } else { t0 }, 1.0), s, kind); p.setOpacity(1.0);
}
/// Wielkość obrazu Księżyca na czas przejścia; gdy na końcu go nie widać, wystarcza dotychczasowa.
fn moon_px(o: &Spot, to: &Spot) -> f64 { if to.a <= 0.01 { o.d } else { o.d.max(to.d) } }
/// Przygotowuje obraz Księżyca dla następnego slajdu.
pub fn warm(s: &Show, i: usize, scale: f64) { if let (Some(a), Some(b)) = (s.slides.get(i), s.slides.get(i + 1)) { let (o, to) = (spot(s, *a, MOVE_MS), spot(s, *b, MOVE_MS)); if to.a > 0.01 { warm_disc(moon_px(&o, &to) * scale, to.angle); warm_disc(to.d * scale, to.angle); } } }
fn stars(p: &QPainter, shift: f64) {
    let mut r: u32 = 77; let mut n = || { r = r.wrapping_mul(1103515245).wrapping_add(12345); ((r >> 16) & 0x7fff) as f64 / 32767.0 }; p.setPen_PenStyle(Qt::PenStyle::NoPen);
    for _ in 0..130 { let (x, y, z, q) = (n(), n(), n(), n()); let x = (x * 1200.0 - shift * (30.0 + 70.0 * z)).rem_euclid(1200.0) - 60.0; p.setBrush(&QBrush::new_Color(&rgba(236, 232, 222, (26.0 + 110.0 * q * q) as i64))); let s = 1.0 + 1.5 * z; p.drawEllipse_PointF_f_f(&pf(x, y * H), s, s); }
}
/// Cień Ziemi wchodzący na tarczę – jak na ekranie blokady.
fn shadow(p: &QPainter, x: f64, y: f64, d: f64, s: f64) {
    let r = d / 2.0; let disc = QPainterPath::new(); disc.addEllipse(&rf(x - r - 0.6, y - r - 0.6, d + 1.2, d + 1.2)); let q = d * 1.06; let cx = x + s * d * 1.05; let sh = QPainterPath::new(); sh.addEllipse(&rf(cx - q / 2.0, y - q / 2.0, q, q)); let part = if s == 0.0 { disc } else { disc.subtracted(&disc.subtracted(&sh)) };
    let g = QRadialGradient::new_PointF_f(&pf(cx - r * 0.25, y - r * 0.3), d * 0.82); g.setColorAt(0.0, &rgba(22, 8, 4, 244)); g.setColorAt(0.5, &rgba(62, 23, 11, 236)); g.setColorAt(0.85, &rgba(138, 59, 30, 222)); g.setColorAt(1.0, &rgba(184, 92, 52, 206)); p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&grad(&g)); p.drawPath(&part);
}
fn earth(g: &Ink, s: &Show, k: f64) {
    let p = g.p; let line = |a: f64, z: f64| { let n = ((z - a) * 160.0).ceil().max(2.0) as usize; (0..=n).map(|i| orbit(a + (z - a) * i as f64 / n as f64)).collect::<Vec<_>>() }; g.alpha(1.0); p.setBrush(&brush("transparent")); p.setPen_Pen(&cap_pen(&rgba(255, 255, 255, 38), 3.0, 3)); p.polyline(&line(0.0, 1.0)); let z = orbit_part(s) * k; if z > 0.004 { p.setPen_Pen(&round_pen(&col(CREAM), 5.0)); p.polyline(&line(0.0, z)); }
    let (x, y, d) = (540.0, 560.0, 210.0); let q = QRadialGradient::new_PointF_f(&pf(x - 50.0, y - 55.0), d * 0.85); q.setColorAt(0.0, &rgba(132, 170, 206, 255)); q.setColorAt(0.45, &rgba(48, 84, 124, 255)); q.setColorAt(1.0, &rgba(8, 14, 24, 255)); p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&grad(&q)); p.drawEllipse_PointF_f_f(&pf(x, y), d / 2.0, d / 2.0);
}

fn body(g: &Ink, s: &Show, kind: Slide) {
    let (p, r) = (g.p, &s.r); let year = s.p.month == 0;
    match kind {
        Slide::Intro => {
            g.kicker("Luna", 1080.0, 250.0); let (a, b) = if year { ("Twój rok".to_owned(), "w Lunie") } else { (big(MONTHS[s.p.month as usize - 1]), "w Lunie") }; g.mid(&a, 1130.0, 150.0, 500, true, "#f7f3e8", 330.0); g.mid(b, 1300.0, 150.0, 500, true, "#f7f3e8", 420.0);
            g.mid(&s.p.year.to_string(), 1530.0, 54.0, 400, false, CREAM, 620.0); let range = if s.first == s.last { day_name(s.first) } else { format!("{} – {}", day_name(s.first), day_name(s.last)) }; g.mid(&range, 1620.0, 38.0, 400, false, GREY, 720.0);
        }
        Slide::Days => {
            let n = r.days.len() as i64; g.count(n, 520.0, 260.0, 150.0); g.mid(&format!("{} z Luną", odm(n, "dzień", "dni", "dni")), 860.0, 62.0, 400, false, CREAM, 350.0);
            g.mid(&if year { format!("Pierwszy w tym roku: {}", day_name(s.first)) } else { format!("Pierwszy: {}", day_name(s.first)) }, 960.0, 36.0, 400, false, GREY, 470.0); let e = g.e(560.0, 1300.0); if year { moons_year(g, s, 128.0, 1130.0, 29.0, 52.0, 23.0, e); } else { moons_month(g, s, 1160.0, 122.0, 82.0, e); }
        }
        Slide::Time => {
            let h = r.minutes / 60; g.kicker("Czas z Luną", 900.0, 150.0); if h >= 1 { g.count(h, 960.0, 260.0, 220.0); g.mid(odm(h, "godzina", "godziny", "godzin"), 1300.0, 62.0, 400, false, CREAM, 380.0); } else { g.count(r.minutes, 960.0, 260.0, 220.0); g.mid(odm(r.minutes, "minuta", "minuty", "minut"), 1300.0, 62.0, 400, false, CREAM, 380.0); }
            let k = km(s); let far = if k >= 1e6 { format!("{:.1} mln km", k / 1e6).replace('.', ",") } else if k >= 10000.0 { format!("{} tys. km", (k / 1000.0).round() as i64) } else { format!("{} km", thousands((k / 10.0).round() as i64 * 10)) }; let n = (k / 40075.0).floor() as i64;
            g.wrap(&format!("W tym czasie Księżyc przeleciał po swojej orbicie około {far}.{}", if n >= 1 { format!(" To jak {n} {} dookoła Ziemi.", odm(n, "podróż", "podróże", "podróży")) } else { String::new() }), 1440.0, 42.0, "#b9b7b0", 560.0);
        }
        Slide::Pages => {
            g.kicker("Otwarte strony", 850.0, 150.0); g.count(r.pages, 900.0, 250.0, 220.0); if let Some((d, n)) = r.best { let wd = WDAY[(d + 3).rem_euclid(7) as usize]; g.mid(&format!("Najwięcej {wd}, {}", day_name(d)), 1240.0, 46.0, 500, false, CREAM, 420.0); g.mid(&format!("{} {} pod Księżycem w fazie: {}", thousands(n), odm(n, "strona", "strony", "stron"), phase_name(phase(d)).to_lowercase().replace("księżyc", "Księżyc")), 1320.0, 36.0, 400, false, GREY, 500.0); }
            let c: Vec<(i64, &str)> = [(r.searches, odm(r.searches, "wyszukiwanie", "wyszukiwania", "wyszukiwań")), (r.downloads, odm(r.downloads, "pobrany plik", "pobrane pliki", "pobranych plików")), (r.tabs, odm(r.tabs, "karta naraz", "karty naraz", "kart naraz"))].into_iter().filter(|x| x.0 > 0).collect(); let w = 296.0; let x0 = 540.0 - (c.len() as f64 * (w + 24.0) - 24.0) / 2.0;
            for (i, (n, t)) in c.iter().enumerate() { let e = g.e(640.0 + 110.0 * i as f64, 600.0); if e <= 0.0 { continue; } let x = x0 + i as f64 * (w + 24.0); let y = 1470.0; g.alpha(e * 0.9); g.round(x, y + 30.0 * (1.0 - e), w, 190.0, 30.0, "#17171a"); g.text(&thousands(*n), x, y + 26.0, w, 80.0, 64.0, 400, false, "#f4f1e6", 0x84, 640.0 + 110.0 * i as f64); g.text(t, x, y + 114.0, w, 44.0, 28.0, 400, false, "#9a9aa0", 0x84, 640.0 + 110.0 * i as f64); }
        }
        Slide::Clock => {
            let (cx, cy, r0) = (540.0, 720.0, 235.0); let max = *r.hours.iter().max().unwrap_or(&1) as f64; let top = (0..24).max_by_key(|h| r.hours[*h]).unwrap_or(0);
            for h in 0..24 { let e = g.e(200.0 + 28.0 * h as f64, 700.0); if e <= 0.0 { continue; } let a = (h as f64 + 0.5) / 24.0 * std::f64::consts::TAU + std::f64::consts::FRAC_PI_2; let l = 14.0 + 170.0 * r.hours[h] as f64 / max.max(1.0) * e; let (c, z) = (a.cos(), a.sin()); g.alpha(e); p.setPen_Pen(&round_pen(&col(if h == top { "#fffaf0" } else if r.hours[h] as f64 > max * 0.45 { CREAM } else { "#6f6b62" }), 22.0)); p.polyline(&[(cx + c * r0, cy + z * r0), (cx + c * (r0 + l), cy + z * (r0 + l))]); }
            for (h, x, y) in [("0", 540.0, 1190.0), ("6", 62.0, 720.0), ("12", 540.0, 250.0), ("18", 1018.0, 720.0)] { g.text(h, x - 60.0, y - 24.0, 120.0, 48.0, 32.0, 500, false, GREY, 0x84, 420.0); }
            let (n, d) = [("Poranny sierp", "Dzień zaczyna się u Ciebie wcześnie, tak jak wschód ubywającego sierpa."), ("Dzienny Księżyc", "Najwięcej dzieje się u Ciebie za dnia. Księżyc też często widać wtedy na niebie."), ("Wieczorny wschód", "Luna towarzyszy Ci głównie wieczorem, kiedy pierwsza kwadra świeci najwyżej."), ("Nocna pełnia", "Kiedy inni śpią, Ty masz pełnię. Najwięcej kart otwiera się u Ciebie nocą.")][s.part()];
            g.kicker("Twoja faza dnia", 1290.0, 420.0); g.mid(n, 1340.0, 112.0, 500, true, "#f7f3e8", 500.0); g.mid(&format!("Najczęściej między {top} a {}", (top + 1) % 24), 1520.0, 42.0, 500, false, CREAM, 620.0); g.wrap(d, 1600.0, 36.0, GREY, 700.0);
        }
        Slide::Ads => {
            for i in 0..26 { let a = i as f64 * 2.399; let q = ((g.t - 100.0 - 34.0 * i as f64) / 900.0).clamp(0.0, 1.0); if q <= 0.0 || q >= 1.0 { continue; } let d = mix(760.0, 290.0, q * q); let (x, y) = (540.0 + a.cos() * d, 600.0 + a.sin() * d); g.alpha((q * 4.0).min(1.0) * (1.0 - q).min(0.5) * 1.6); g.round(x - 38.0, y - 24.0, 76.0, 48.0, 9.0, "#5a4a44"); }
            g.kicker("W cieniu tarczy", 960.0, 150.0); g.count(r.blocked, 1010.0, 230.0, 220.0); g.mid(odm(r.blocked, "zablokowana reklama i element śledzący", "zablokowane reklamy i elementy śledzące", "zablokowanych reklam i elementów śledzących"), 1330.0, 44.0, 400, false, CREAM, 380.0); g.wrap(&format!("Dzięki temu strony wczytały się bez około {} zbędnych danych.", weight(&blocked_mb(r.blocked))), 1450.0, 40.0, "#b9b7b0", 560.0);
        }
        Slide::Sites => {
            g.text("Najczęściej", 96.0, 320.0, 900.0, 150.0, 110.0, 500, true, "#f7f3e8", 0x81, 150.0); g.text("odwiedzane", 96.0, 450.0, 900.0, 150.0, 110.0, 500, true, "#f7f3e8", 0x81, 230.0); let max = r.hosts.first().map_or(1, |h| h.1).max(1) as f64;
            for (i, (h, n)) in r.hosts.iter().take(5).enumerate() { let from = 380.0 + 120.0 * i as f64; let e = g.e(from, 620.0); if e <= 0.0 { continue; } let y = 740.0 + 176.0 * i as f64; g.text(&(i + 1).to_string(), 96.0, y + 20.0, 60.0, 60.0, 44.0, 300, false, GREY, 0x81, from); g.alpha(e); if let Some(ic) = s.icons.get(i) { let px = (84.0 * g.scale).ceil() as i64; let pm = ic.pixmap_i_i(px, px); p.drawPixmap_RectF_Pixmap_RectF(&rf(166.0, y + 6.0, 84.0, 84.0), &pm, &QRectF::new_Rect(&pm.rect())); }
                g.text(h, 286.0, y - 4.0, 540.0, 66.0, 46.0, 500, false, "#f2f2f4", 0x81, from); g.text(&thousands(*n), 780.0, y - 4.0, 204.0, 66.0, 40.0, 400, false, CREAM, 0x82, from); g.alpha(e); g.round(286.0, y + 74.0, 698.0, 10.0, 5.0, "#26262a"); g.round(286.0, y + 74.0, (698.0 * *n as f64 / max * e).max(10.0), 10.0, 5.0, CREAM); }
            g.wrap("Tylko dla Ciebie: nazwy stron nie trafiają na plakat i nie opuszczają tego komputera.", 1690.0, 32.0, GREY, 1000.0);
        }
        Slide::Streak => {
            let (d0, n) = r.streak; let m = n.clamp(2, 13); for i in 0..m { let e = g.e(200.0 + 70.0 * i as f64, 500.0); let a = (200.0 + 140.0 * i as f64 / (m - 1) as f64).to_radians(); let day = d0 + if n <= 13 { i } else { i * (n - 1) / (m - 1) }; g.moon(540.0 + a.cos() * 420.0, 860.0 + a.sin() * 420.0, 66.0 * (0.6 + 0.4 * e), phase(day).clamp(24.0, 336.0), e); }
            g.count(n, 620.0, 290.0, 250.0); g.mid(&format!("{} z rzędu", odm(n, "dzień", "dni", "dni")), 990.0, 62.0, 400, false, CREAM, 420.0); g.mid(&format!("Od {} do {}", day_name(d0), day_name(d0 + n - 1)), 1090.0, 38.0, 400, false, GREY, 520.0);
        }
        Slide::Full => {
            let n = s.full.len() as i64; let with = s.full.iter().filter(|d| s.active.contains_key(d)).count() as i64; g.mid(&format!("{n} {}", odm(n, "pełnia", "pełnie", "pełni")), 660.0, 150.0, 500, true, "#f7f3e8", 200.0); g.mid(&if with == n { if n == 1 { "Luna była wtedy z Tobą".to_owned() } else { "Każda z nich z Luną".to_owned() } } else if with == 0 { "Następna może być z Luną".into() } else { format!("{with} z {n} z Luną") }, 860.0, 42.0, 400, false, CREAM, 330.0);
            let step = if n > 8 { 66.0 } else { 104.0 }; let f = if n > 8 { 0.72 } else { 1.0 }; let y0 = 1000.0 + ((8.0 - n as f64).max(0.0) * 14.0); for (i, d) in s.full.iter().enumerate() { let from = 440.0 + 80.0 * i as f64; let e = g.e(from, 560.0); if e <= 0.0 { continue; } let y = y0 + step * i as f64; let on = s.active.contains_key(d); let (_, m, _) = civil_from_days(*d); g.moon(160.0, y + 34.0, 64.0 * f, 180.0, e * if on { 1.0 } else { 0.3 }); g.text(FULL[(m - 1) as usize], 226.0, y, 560.0, 68.0, 42.0 * f, 500, false, if on { "#f2f2f4" } else { "#77777d" }, 0x81, from); g.text(&day_name(*d), 640.0, y, 344.0, 68.0, 36.0 * f, 400, false, GREY, 0x82, from); }
        }
        Slide::Poster => { let e = g.e(120.0, 900.0); if e <= 0.0 { return; } g.alpha(e); let k = 0.92; let (w, h) = (W * k, 1350.0 * k); p.save(); p.translate(&pf(540.0 - w / 2.0, 220.0 + (1.0 - e) * 70.0)); let c = QPainterPath::new(); c.addRoundedRect(&rf(0.0, 0.0, w, h), 34.0, 34.0); p.setClipPath_PainterPath_ClipOperation(&c, 2); p.scale(k, k); poster(&Ink { p, scale: g.scale * k, t: f64::MAX / 4.0, a: g.a * e }, s); p.restore(); g.alpha(e); p.setPen_Pen(&pen(&rgba(255, 255, 255, 40), 2.0)); p.setBrush(&brush("transparent")); p.drawRoundedRect(&rf(540.0 - w / 2.0, 220.0 + (1.0 - e) * 70.0, w, h), 34.0, 34.0); }
    }
}
/// „2788 MB” → „2,8 GB”; mniejsze bez zmian.
fn weight(mb: &str) -> String { match mb.split_once(' ').and_then(|(n, u)| (u == "MB").then(|| n.parse::<f64>().ok())?) { Some(n) if n >= 1000.0 => format!("{:.1} GB", n / 1000.0).replace('.', ","), _ => mb.to_owned() } }
/// Każdy dzień roku jako Księżyc w swojej fazie: jasny – dzień z Luną, ciemny – pozostałe.
#[allow(clippy::too_many_arguments)] fn moons_year(g: &Ink, s: &Show, x0: f64, y0: f64, dx: f64, dy: f64, d: f64, e: f64) {
    for m in 0..12 { let y = y0 + m as f64 * dy; g.alpha(e); font(g.p, d * 0.95, 400, false); g.p.pen_("#77777d"); g.p.drawText_RectF_i_s(&rf(x0 - 84.0, y - 20.0, 60.0, 40.0), 0x81, SHORT[m]); let a = days_from_civil(s.p.year, m as i64 + 1, 1); let z = if m == 11 { days_from_civil(s.p.year + 1, 1, 1) } else { days_from_civil(s.p.year, m as i64 + 2, 1) };
        for day in a..z { let i = (day - a) as f64; let q = ((e * 1.6 - (m as f64 * 31.0 + i) / 372.0) * 4.0).clamp(0.0, 1.0); if q <= 0.0 { continue; } dot(g, s, x0 + i * dx, y, d, day, q); } }
}
fn moons_month(g: &Ink, s: &Show, y0: f64, step: f64, d: f64, e: f64) {
    let a = s.p.first(); let off = (a + 3).rem_euclid(7); let step_y = step * 0.86; for (i, n) in ["pn", "wt", "śr", "cz", "pt", "sb", "nd"].iter().enumerate() { g.alpha(e); font(g.p, 26.0, 400, false); g.p.pen_("#77777d"); g.p.drawText_RectF_i_s(&rf(540.0 + (i as f64 - 3.0) * step - 40.0, y0 - 66.0, 80.0, 36.0), 0x84, n); }
    for day in a..s.p.end() { let n = day - a + off; let q = ((e * 1.5 - (day - a) as f64 / 62.0) * 3.0).clamp(0.0, 1.0); if q > 0.0 { dot(g, s, 540.0 + ((n % 7) as f64 - 3.0) * step, y0 + (n / 7) as f64 * step_y + 30.0, d, day, q); } }
}
fn dot(g: &Ink, s: &Show, x: f64, y: f64, d: f64, day: i64, q: f64) {
    if s.active.contains_key(&day) { let ph = phase(day); g.alpha(q); g.p.setPen_PenStyle(Qt::PenStyle::NoPen); g.p.setBrush(&brush("#34333a")); g.p.drawEllipse_PointF_f_f(&pf(x, y), d / 2.0, d / 2.0); disc(g.p, x, y, d, ph, g.scale); if s.full.contains(&day) { g.p.setPen_Pen(&pen(&rgba(239, 233, 216, 150), 2.0)); g.p.setBrush(&brush("transparent")); g.p.drawEllipse_PointF_f_f(&pf(x, y), d / 2.0 + 3.0, d / 2.0 + 3.0); } }
    else { g.alpha(q); g.p.setPen_PenStyle(Qt::PenStyle::NoPen); g.p.setBrush(&brush(if day > s.now { "#121214" } else { "#1b1b1f" })); g.p.drawEllipse_PointF_f_f(&pf(x, y), d / 2.0, d / 2.0); }
}
/// Plakat: same liczby i Księżyce, bez żadnych nazw stron.
fn poster(g: &Ink, s: &Show) {
    let (p, r) = (g.p, &s.r); let base = g.a; g.alpha(1.0); p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&brush("#060607")); p.drawRect(&rf(0.0, 0.0, W, 1350.0)); let q = QRadialGradient::new_PointF_f(&pf(540.0, 60.0), 1100.0); q.setColorAt(0.0, &rgba(28, 27, 31, 255)); q.setColorAt(1.0, &rgba(6, 6, 7, 255)); p.setBrush(&grad(&q)); p.drawRect(&rf(0.0, 0.0, W, 1350.0)); p.setOpacity(base);
    let year = s.p.month == 0; g.text(&if year { "Mój rok w Lunie".to_owned() } else { format!("Mój {} w Lunie", MONTHS[s.p.month as usize - 1]) }, 70.0, 64.0, 800.0, 116.0, if year { 84.0 } else { 72.0 }, 300, false, "#f4f1e6", 0x81, 0.0); g.text(&s.p.year.to_string(), 770.0, 84.0, 240.0, 80.0, 44.0, 400, false, SOFT, 0x82, 0.0);
    if year { moons_year(g, s, 154.0, 256.0, 28.6, 64.0, 23.0, 1.0); } else { moons_month(g, s, 316.0, 138.0, 96.0, 1.0); }
    let n = r.days.len() as i64; let mut c = vec![(thousands(n), odm(n, "dzień z Luną", "dni z Luną", "dni z Luną"))]; if r.streak.1 >= 2 { c.push((r.streak.1.to_string(), "dni z rzędu")); } if r.minutes >= 60 { let h = r.minutes / 60; c.push((thousands(h), odm(h, "godzina", "godziny", "godzin"))); } if r.blocked >= 10 { c.push((thousands(r.blocked), odm(r.blocked, "zablokowana reklama", "zablokowane reklamy", "zablokowanych reklam"))); } if c.len() < 3 { c.push((thousands(r.pages), odm(r.pages, "otwarta strona", "otwarte strony", "otwartych stron"))); }
    let four = c.len() > 3; let w = if four { 205.0 } else { 940.0 / c.len() as f64 }; for (i, (a, t)) in c.iter().enumerate() { let x = 70.0 + w * i as f64; let w = if four && i == 3 { 325.0 } else { w }; g.text(a, x, 1062.0, w, 86.0, 64.0, 300, false, "#fbf8ef", 0x81, 0.0); g.text(t, x, 1146.0, w, 40.0, if four { 25.0 } else { 27.0 }, 400, false, "#9a9aa0", 0x81, 0.0); }
    g.moon(88.0, 1278.0, 32.0, 96.0, 1.0); g.text("Luna Web Browser", 120.0, 1254.0, 500.0, 48.0, 28.0, 500, false, "#c9c9ce", 0x81, 0.0);
}
/// Gotowy slajd do zapisania (1080×1920) z podpisem Luny.
pub fn slide_image(s: &Show, i: usize) -> QPixmap { let pm = QPixmap::new_i_i(W as i64, H as i64); let p = Pt::aa(&pm); scene(&p, 1.0, s, i, None, MOVE_MS); let g = Ink { p: &p, scale: 1.0, t: f64::MAX / 4.0, a: 1.0 }; g.moon(404.0, 1846.0, 30.0, 96.0, 1.0); g.text("Luna Web Browser", 434.0, 1822.0, 400.0, 48.0, 28.0, 500, false, "#a9a9b0", 0x81, 0.0); drop(p); pm }
pub fn poster_image(s: &Show) -> QPixmap { let pm = QPixmap::new_i_i(W as i64, 1350); let p = Pt::aa(&pm); poster(&Ink { p: &p, scale: 1.0, t: f64::MAX / 4.0, a: 1.0 }, s); drop(p); pm }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pelnie_2026() { let a = days_from_civil(2026, 10, 1); let l: Vec<String> = full_moons(a, days_from_civil(2027, 1, 1)).into_iter().map(day_name).collect(); assert_eq!(l, ["26 października", "24 listopada", "24 grudnia"]); assert_eq!(full_moons(days_from_civil(2026, 1, 1), days_from_civil(2027, 1, 1)).len(), 13); }
    #[test] fn slajdy() { let p = Period { year: 2026, month: 0 }; let s = Show::of(p, Recap { days: vec![(p.first(), 3)], pages: 3, ..Recap::default() }, p.first(), vec![]); assert_eq!(s.slides.last(), Some(&Slide::Poster)); assert!(!s.slides.contains(&Slide::Ads) && !Slide::Sites.shareable()); assert_eq!(big("styczeń"), "Styczeń"); assert_eq!((weight("2788 MB"), weight("410 MB")), ("2,8 GB".into(), "410 MB".into())); }
}
