//! Księżyc na ekranie głównym: prawdziwa faza dnia i światło liczone z zapisanej rzeźby powierzchni (dane/ksiezyc.jpg: R i G – nachylenie, B – jasność).
use crate::*;
use luna_base::{days_from_civil, from_iso, local_parts, settings};
use luna_core::{qt::*, *};
use std::{cell::{OnceCell, RefCell}, f64::consts::PI, time::{Duration, SystemTime, UNIX_EPOCH}};

unsafe extern "C" { fn u_rgb(_: *const u8, _: usize, _: *mut u8, _: usize) -> i32; }
static MAP: &[u8] = include_bytes!("../dane/ksiezyc.jpg");
/// Część obrazu zajęta przez tarczę – reszta to poświata.
const DISC: f64 = 0.86;
const MAX_PX: f64 = 1300.0;

/// Warianty: (klucz, nazwa, opis). „off” – ekran główny bez Księżyca, jak dotąd.
pub const MOONS: [(&str, &str, &str); 4] = [("off", "Bez Księżyca", "Ekran główny taki jak dotąd"), ("behind", "Za zegarem", "Przygaszona tarcza za godziną i datą"),
    ("horizon", "Horyzont", "Wielki Księżyc wschodzi pod kafelkami"), ("above", "Nad zegarem", "Mały, jasny Księżyc nad godziną")];
/// Osiem faz do wyboru zamiast dzisiejszej: (kąt, nazwa).
pub const PHASES: [(i64, &str); 8] = [(14, "Nów"), (50, "Przybywający sierp"), (90, "Pierwsza kwadra"), (130, "Przybywający Księżyc"), (180, "Pełnia"), (230, "Ubywający Księżyc"), (270, "Ostatnia kwadra"), (310, "Ubywający sierp")];
pub const TINTS: [(&str, &str, [f64; 3]); 3] = [("silver", "Srebrny", [1.0, 1.0, 1.0]), ("warm", "Ciepły, jak przy horyzoncie", [1.0, 0.84, 0.62]), ("blue", "Chłodny", [0.74, 0.86, 1.0])];

/// Wygląd Księżyca z ustawień.
#[derive(Clone, PartialEq, Debug)]
pub struct MoonLook { pub kind: String, pub size: i64, pub light: i64, /// None – dzisiejsza faza
    pub phase: Option<i64>, pub tint: usize, pub glow: bool }
impl Default for MoonLook { fn default() -> Self { MoonLook { kind: "off".into(), size: 100, light: 100, phase: None, tint: 0, glow: true } } }
pub fn moon_look() -> MoonLook {
    let s = settings(); let num = |k: &str, a: i64, b: i64| { let v = s.get(k); if v.is_null() { 100 } else { (v.f() as i64).clamp(a, b) } };
    let kind = s.get("moon").s(); let phase = s.get("moon_phase"); let phase = if phase == "noc" { from_iso(&s.get("moon_night").s()).map(|d| night_angle(d).round() as i64 % 360) } else if phase.is_null() { None } else { Some(phase.f() as i64).filter(|p| PHASES.iter().any(|x| x.0 == *p)) };
    MoonLook { kind: if MOONS.iter().any(|m| m.0 == kind) { kind } else { "off".into() }, size: num("moon_size", 60, 140), light: num("moon_light", 40, 160), phase,
        tint: { let t = s.get("moon_tint").s(); TINTS.iter().position(|x| x.0 == t).unwrap_or(0) }, glow: s.get("moon_glow") != V::from(false) }
}

/// Kąt fazy w stopniach: 0 – nów, 90 – pierwsza kwadra, 180 – pełnia (J. Meeus, wzór skrócony).
pub fn moon_angle(t: SystemTime) -> f64 { angle_at(t.duration_since(UNIX_EPOCH).map_or_else(|e| -e.duration().as_secs_f64(), |d| d.as_secs_f64())) }
/// Faza z wieczoru danego dnia (21:00 czasu lokalnego, dzień liczony od 1970-01-01), także sprzed 1970 roku.
pub fn night_angle(day: i64) -> f64 { hour_angle(day, 21) }
pub fn hour_angle(day: i64, hour: i64) -> f64 {
    let sec = day * 86400 + hour * 3600; let t = if sec < 0 { UNIX_EPOCH.checked_sub(Duration::from_secs(sec.unsigned_abs())) } else { UNIX_EPOCH.checked_add(Duration::from_secs(sec as u64)) };
    let off = t.map_or(0, |t| { let p = local_parts(t); days_from_civil(p[0], p[1], p[2]) * 86400 + p[3] * 3600 + p[4] * 60 - sec }); angle_at((sec - if off.abs() < 90000 { off } else { 0 }) as f64)
}
fn angle_at(sec: f64) -> f64 {
    let c = (sec / 86400.0 + 2440587.5 - 2451545.0) / 36525.0;
    let (d, m, a) = (297.8501921 + 445267.1114034 * c, 357.5291092 + 35999.0502909 * c, 134.9633964 + 477198.8675055 * c); let s = |x: f64| (x * PI / 180.0).sin();
    (d + 6.289 * s(a) - 2.1 * s(m) + 1.274 * s(2.0 * d - a) + 0.658 * s(2.0 * d) + 0.214 * s(2.0 * a) + 0.11 * s(d)).rem_euclid(360.0)
}

type Mip = (usize, Vec<[f32; 3]>);
/// Rzeźba w kolejnych pomniejszeniach (mały Księżyc nie ma wtedy ziarna).
fn mips() -> Vec<Mip> {
    let mut b = vec![0u8; 1024 * 1024 * 3]; let n = unsafe { u_rgb(MAP.as_ptr(), MAP.len(), b.as_mut_ptr(), b.len()) } as usize; if n == 0 { return vec![]; }
    let mut v: Vec<Mip> = vec![(n, b[..n * n * 3].chunks_exact(3).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]).collect())];
    while v[v.len() - 1].0 > 60 {
        let (n, a) = &v[v.len() - 1]; let (n, h) = (*n, *n / 2); let mut o = Vec::with_capacity(h * h);
        for y in 0..h { for x in 0..h { let q = [a[2 * y * n + 2 * x], a[2 * y * n + 2 * x + 1], a[(2 * y + 1) * n + 2 * x], a[(2 * y + 1) * n + 2 * x + 1]]; o.push(std::array::from_fn(|i| q.iter().map(|c| c[i]).sum::<f32>() / 4.0)); } }
        v.push((h, o));
    }
    v
}
fn step(a: f64, b: f64, x: f64) -> f64 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// Księżyc jako RGBA z przemnożoną przezroczystością (kolejność BGRA): ciemne miejsca przepuszczają tło, jasne świecą.
fn render(mip: &Mip, n: usize, angle: f64, tint: [f64; 3], glow: bool) -> Vec<u8> {
    let (s, map) = (mip.0, &mip.1); let a = angle * PI / 180.0; let l = [a.sin(), 0.1, -a.cos()]; let k = (l[0] * l[0] + 0.01 + l[2] * l[2]).sqrt(); let l = l.map(|x| x / k);
    let full = l[2].max(0.0); let lxy = (l[0] * l[0] + l[1] * l[1]).sqrt().max(1e-6); let relief = 0.62 + (0.3 - 0.62) * full; let hk = if glow { 0.25 + 0.375 * (1.0 - a.cos()) } else { 0.0 };
    let row = |y: usize, out: &mut [u8]| for (x, px) in out.chunks_exact_mut(4).enumerate() {
        let (ux, uy) = (((x as f64 + 0.5) / n as f64 * 2.0 - 1.0) / DISC, (1.0 - (y as f64 + 0.5) / n as f64 * 2.0) / DISC); let r = (ux * ux + uy * uy).sqrt(); if r > 1.16 { continue; }
        let soft = (1.5 / (n as f64 * DISC / 2.0)).max(0.005); let edge = 1.0 - step(1.0 - soft, 1.0, r); let mut c = [0.0; 3];
        if edge > 0.0 {
            let at = |v: f64| ((v * 0.5 + 0.5) * s as f64 - 0.5).clamp(0.0, s as f64 - 1.001); let (mx, my) = (at(ux), at(-uy)); let (ix, iy) = (mx as usize, my as usize); let (fx, fy) = ((mx - ix as f64) as f32, (my - iy as f64) as f32);
            let q = |i: usize| { let (a, b) = (map[iy * s + ix][i], map[iy * s + ix + 1][i]); let (c, d) = (map[(iy + 1) * s + ix][i], map[(iy + 1) * s + ix + 1][i]); ((a + (b - a) * fx) * (1.0 - fy) + (c + (d - c) * fx) * fy) as f64 };
            let slope = |v: f64| { let t = (v * 2.0 - 1.0).clamp(-0.985, 0.985); t / (1.0 - t.abs()) }; let z = (1.0 - r * r).max(0.0).sqrt(); let e = relief * (1.0 - step(0.93, 1.0, r));
            let nn = [ux - slope(q(0)) * e, uy - slope(q(1)) * e, z]; let nl = nn[0] * nn[0] + nn[1] * nn[1] + z * z; let nl = nl.sqrt().max(1e-6);
            let g = ux * l[0] + uy * l[1] + z * l[2]; let d = ((nn[0] * l[0] + nn[1] * l[1] + z * l[2]) / nl).max(0.0); let nv = z.max(0.06);
            let li = (d + (1.35 * d / (d + nv) - d) * 0.62) * step(-0.05, 0.16, g); let al = q(2) / 0.72; let base = al.powf(1.25) * li * 1.12;
            c = std::array::from_fn(|i| (1.0 - (-(base * [1.0, 0.985, 0.955][i] + [0.5, 0.62, 0.9][i] * al * 0.016 * (1.0 - full)) * 1.45).exp()).powf(0.86) * edge);
        }
        if hk > 0.0 && edge < 1.0 {
            let side = 0.5 + 0.5 * (ux * l[0] + uy * l[1]) / (r.max(1e-6) * lxy) * (1.0 - full); let h = hk * ((-(r - 1.0) * 15.0).exp() * 0.2 + (-(r - 1.0) * 5.0).exp() * 0.07) * side * (1.0 - step(1.04, 1.16, r));
            for i in 0..3 { c[i] += [0.86, 0.9, 1.0][i] * h * (1.0 - edge); }
        }
        let c: [u8; 3] = std::array::from_fn(|i| (c[i] * tint[i] * 255.0 + 0.5).clamp(0.0, 255.0) as u8); px.copy_from_slice(&[c[2], c[1], c[0], c[0].max(c[1]).max(c[2])]);
    };
    let mut o = vec![0u8; n * n * 4]; if n < 160 { for (y, line) in o.chunks_exact_mut(n * 4).enumerate() { row(y, line); } return o; }   // mały obraz: szybciej bez wątków
    let th = std::thread::available_parallelism().map_or(2, |x| x.get()).clamp(1, 6); let per = n.div_ceil(th);
    std::thread::scope(|sc| for (i, part) in o.chunks_mut(per * n * 4).enumerate() { let row = &row; sc.spawn(move || for (j, line) in part.chunks_exact_mut(n * 4).enumerate() { row(i * per + j, line); }); }); o
}

struct Ready { px: f64, angle: i64, tint: usize, glow: bool, pm: QPixmap }
thread_local! { static MIPS: OnceCell<Vec<Mip>> = const { OnceCell::new() }; static READY: RefCell<Vec<Ready>> = const { RefCell::new(vec![]) }; }
/// Gotowy obraz o tarczy co najmniej `px` pikseli. Trochę większy z pamięci wystarcza, więc zmiana rozmiaru okna nie liczy go co klatkę.
fn picture(px: f64, angle: i64, tint: usize, glow: bool) -> Option<QPixmap> {
    let px = px.min(MAX_PX); let fits = |r: &Ready| r.angle == angle && r.tint == tint && r.glow == glow && r.px + 0.5 >= px && r.px <= px * 1.35 + 2.0;
    if let Some(p) = READY.with(|c| { let mut c = c.borrow_mut(); let i = c.iter().position(fits)?; let r = c.remove(i); let p = r.pm.clone(); c.push(r); Some(p) }) { return Some(p); }
    let d = (px * 1.12).min(MAX_PX); let n = (d / DISC).ceil() as usize;
    let b = MIPS.with(|m| { let m = m.get_or_init(mips); let k = m.iter().rposition(|x| x.0 as f64 >= d).unwrap_or(0); m.get(k).map(|m| render(m, n, angle as f64, TINTS[tint].2, glow)) })?;
    let pm = QPixmap::fromImage(&QImage::from_data(&b, n as i32, n as i32, n as i32 * 4, QImageE::Format::Format_ARGB32_Premultiplied));
    READY.with(|c| { let mut c = c.borrow_mut(); let big = |r: &Ready| r.px > 420.0; let me = d > 420.0; if c.iter().filter(|r| big(r) == me).count() >= if me { 6 } else { 90 } && let Some(i) = c.iter().position(|r| big(r) == me) { c.remove(i); } c.push(Ready { px: d, angle, tint, glow, pm: pm.clone() }); }); Some(pm)
}

/// Sam Księżyc o średnicy `d` i środku (cx, cy); `scale` – piksele ekranu na jednostkę rysowania. Używany przez blokadę i „Rok w Lunie”.
pub fn draw_disc(p: &QPainter, c: (f64, f64), d: f64, angle: f64, scale: f64, glow: bool) { draw_disc_px(p, c, d, angle, d * scale, glow) }
/// Obraz tarczy o średnicy `px` gotowy, zanim będzie potrzebny (następny slajd rusza bez zacięcia).
pub fn warm_disc(px: f64, angle: f64) { let _ = picture(px, angle.round() as i64 % 360, 0, false); }
/// Jak `draw_disc`, ale z obrazu o stałej wielkości `px`: przy płynnej zmianie średnicy Księżyc nie jest liczony od nowa w każdej klatce.
pub fn draw_disc_px(p: &QPainter, (cx, cy): (f64, f64), d: f64, angle: f64, px: f64, glow: bool) {
    let Some(pm) = picture(px, angle.round() as i64 % 360, 0, glow) else { return }; let s = d / DISC;
    p.setRenderHint(QPainterE::RenderHint::SmoothPixmapTransform); p.drawPixmap_RectF_Pixmap_RectF(&rf(cx - s / 2.0, cy - s / 2.0, s, s), &pm, &QRectF::new_Rect(&pm.rect()));
}

/// Całkowite zaćmienie w kwadracie o boku `s` i środku (cx, cy): ciemna tarcza, fioletowa korona i jasny punkt na brzegu – znak okna prywatnego.
pub fn draw_eclipse(p: &Pt, (cx, cy): (f64, f64), s: f64) {
    let (r, big) = (s * 0.29, s / 2.0); let disc = |x: f64, y: f64, r: f64| p.drawEllipse(&rf(x - r, y - r, r * 2.0, r * 2.0));
    let glow = |x: f64, y: f64, r: f64, st: &[(f64, QColor)]| { let g = QRadialGradient::new_PointF_f(&pf(x, y), r); for (a, c) in st { g.setColorAt(*a, c); } p.setBrush(&grad(&g)); disc(x, y, r); };
    p.no_pen(); glow(cx, cy, big, &[(0.0, rgba(183, 155, 255, 0)), (r / big * 0.94, rgba(183, 155, 255, 0)), (r / big, rgba(183, 155, 255, 140)), (r / big * 1.28, rgba(111, 79, 184, 56)), (1.0, rgba(111, 79, 184, 0))]);
    p.brush("#08060c"); disc(cx, cy, r);
    let g = QLinearGradient::new_PointF_PointF(&pf(cx + r, cy - r), &pf(cx - r, cy + r)); for (a, c) in [(0.0, rgba(246, 240, 255, 255)), (0.5, rgba(183, 155, 255, 255)), (1.0, rgba(183, 155, 255, 64))] { g.setColorAt(a, &c); }
    p.setPen_Pen(&QPen::new_Brush_f(&grad(&g), (s * 0.009).max(1.0))); p.setBrush(&QBrush::new()); disc(cx, cy, r);
    let k = r * 0.7071; p.no_pen(); glow(cx + k, cy - k, r * 0.42, &[(0.0, rgba(255, 255, 255, 255)), (0.1, rgba(237, 227, 255, 204)), (0.38, rgba(217, 199, 255, 56)), (1.0, rgba(217, 199, 255, 0))]);
}

/// Miejsce na ekranie głównym: ramka, góra i dół zegara z datą, dół kafelków.
pub struct MoonPlace { pub w: f64, pub h: f64, pub head_top: f64, pub head_bottom: f64, pub tiles_bottom: f64 }
/// Rysuje Księżyc pod treścią ekranu głównego; `scale` – piksele ekranu na jednostkę rysowania.
pub fn draw_moon(p: &Pt, look: &MoonLook, at: &MoonPlace, scale: f64, now: SystemTime) {
    let k = look.size as f64 / 100.0; let short = at.w.min(at.h);
    let (d, cy, light) = match look.kind.as_str() {
        "behind" => ((short * 0.56).clamp(200.0, 620.0) * k, (at.head_top + at.head_bottom) / 2.0, 0.3),
        "horizon" => { let d = (at.w * 1.47).clamp(500.0, 1700.0) * k; let top = (at.tiles_bottom + 16.0).min(at.h - short * 0.14); (d, top + d / 2.0, 0.5) }
        "above" => { let room = at.head_top - 26.0; let d = (short * 0.155).clamp(72.0, 170.0) * k; let d = d.min(room); if d < 36.0 { return; } (d, at.head_top - 12.0 - d / 2.0, 0.95) }
        _ => return,
    };
    let angle = look.phase.unwrap_or_else(|| moon_angle(now).round() as i64 % 360); let Some(pm) = picture(d * scale, angle, look.tint, look.glow) else { return };
    let s = d / DISC; p.save(); let c = QPainterPath::new(); c.addRoundedRect(&rf(1.0, 1.0, at.w - 2.0, at.h - 2.0), 11.0, 11.0); p.setClipPath(&c);
    p.setRenderHint(QPainterE::RenderHint::SmoothPixmapTransform); p.setOpacity((light * look.light as f64 / 100.0).min(1.0)); p.drawPixmap_RectF_Pixmap_RectF(&rf(at.w / 2.0 - s / 2.0, cy - s / 2.0, s, s), &pm, &QRectF::new_Rect(&pm.rect()));
    if look.kind == "behind" {   // miękki cień pod godziną i datą – czytelne także w pełni
        let g = QRadialGradient::new_PointF_f(&pf(at.w / 2.0, cy), d * 0.42); g.setColorAt(0.0, &rgba(12, 12, 12, 120)); g.setColorAt(0.55, &rgba(12, 12, 12, 70)); g.setColorAt(1.0, &rgba(12, 12, 12, 0)); p.setOpacity(1.0); p.no_pen(); p.setBrush(&grad(&g)); p.drawEllipse(&rf(at.w / 2.0 - d * 0.42, cy - d * 0.42, d * 0.84, d * 0.84));
    }
    p.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn day(s: u64) -> SystemTime { UNIX_EPOCH + std::time::Duration::from_secs(s) }
    #[test] fn fazy() {   // znane daty: nów 2000-01-06 18:14 UTC, pełnia 2000-01-21 04:40, pierwsza kwadra 2000-01-14 13:34
        for (t, a) in [(947182440, 0.0), (948429600, 180.0), (947856840, 90.0)] { let d = (moon_angle(day(t)) - a + 540.0).rem_euclid(360.0) - 180.0; assert!(d.abs() < 1.0, "{t}: {d}"); }
    }
    #[test] fn swiatlo() {   // przybywa – jasna prawa strona, pełnia jaśniejsza od nowiu, tło przezroczyste
        let m: Mip = (4, vec![[0.5, 0.5, 0.5]; 16]); let n = 100; let sum = |v: &[u8], l: bool| v.chunks_exact(4).enumerate().filter(|(i, _)| (i % n < n / 2) == l).map(|(_, c)| c[2] as u64).sum::<u64>();
        let q = render(&m, n, 90.0, [1.0; 3], false); assert!(sum(&q, false) > 20 * sum(&q, true)); assert_eq!(q[3], 0); let u = render(&m, n, 270.0, [1.0; 3], false); assert!(sum(&u, true) > 20 * sum(&u, false));
        let f = render(&m, n, 180.0, [1.0; 3], true); let z = render(&m, n, 0.0, [1.0; 3], false); assert!(sum(&f, true) + sum(&f, false) > 10 * (sum(&z, true) + sum(&z, false)));
        assert!(f.chunks_exact(4).all(|c| c[0] <= c[3] && c[1] <= c[3] && c[2] <= c[3]));
    }
    #[test] #[ignore] fn czas() {   // cargo test --release -p luna-ui czas -- --ignored --nocapture
        let t = std::time::Instant::now(); let m = mips(); println!("wczytanie rzeźby: {:?}", t.elapsed());
        for n in [160usize, 700, 1500] { let k = m.iter().rposition(|x| x.0 as f64 >= n as f64 * DISC).unwrap_or(0); let t = std::time::Instant::now(); let v = render(&m[k], n, 90.0, [1.0; 3], true); println!("{n} px: {:?} ({})", t.elapsed(), v.len()); }
    }
}
