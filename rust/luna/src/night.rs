//! Nocne światło: jak ciepłe mają być strony o tej porze.
use crate::prelude::*;
use std::time::SystemTime;

/// Wysokość Słońca nad horyzontem w stopniach (wzór przybliżony z Astronomical Almanac, błąd poniżej 0,1°).
pub fn sun_height(unix: f64, lat: f64, lon: f64) -> f64 {
    let d = unix / 86400.0 - 10957.5; let r = std::f64::consts::PI / 180.0; let g = (357.529 + 0.98560028 * d) * r; let l = (280.459 + 0.98564736 * d + 1.915 * g.sin() + 0.02 * (2.0 * g).sin()) * r; let e = 23.439 * r;
    let (dec, ra) = ((e.sin() * l.sin()).asin(), (e.cos() * l.sin()).atan2(l.cos())); let h = (280.46061837 + 360.98564736629 * d + lon) * r - ra; let la = lat * r; (la.sin() * dec.sin() + la.cos() * dec.cos() * h.cos()).asin() / r
}
fn smooth(x: f64) -> f64 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
/// Godziny „od–do” (minuty doby): łagodne wejście przez 40 minut i zejście w ostatnich 40.
pub fn by_hours(now: f64, from: f64, to: f64) -> f64 { let len = (to - from).rem_euclid(1440.0); let t = (now - from).rem_euclid(1440.0); if t >= len { 0.0 } else { smooth(t / 40.0).min(smooth((len - t) / 40.0)) } }
/// Miejsce z ustawień pogody albo z urządzenia, a bez nich środek strefy czasowej.
fn place(st: &Dict) -> (f64, f64) {
    let c = st.get("weather_city"); if c.truthy() && !c.get("lat").is_null() { return (c.get("lat").f(), c.get("lon").f()); }
    let g = st.get("geo_place"); if st.get("geo").truthy() && !g.get("lat").is_null() { return (g.get("lat").f(), g.get("lon").f()); }
    let t = SystemTime::now(); let p = local_parts(t); let loc = days_from_civil(p[0], p[1], p[2]) as f64 * 86400.0 + (p[3] * 3600 + p[4] * 60 + p[5]) as f64; let h = ((loc - now()) / 1800.0).round() / 2.0; if (1.0..=2.0).contains(&h) { (52.1, 19.4) } else { (45.0, h * 15.0) }
}
fn level(st: &Dict) -> f64 {
    let n = st.get("night"); let s = if n.get("k").is_null() { 70.0 } else { n.get("k").f().clamp(10.0, 100.0) }; let p = local_parts(SystemTime::now()); let m = (p[3] * 60 + p[4]) as f64;
    s / 100.0 * match &n.get("when").s()[..] { "always" => 1.0, "20" => by_hours(m, 1200.0, 420.0), "22" => by_hours(m, 1320.0, 420.0), _ => { let (la, lo) = place(st); smooth((3.0 - sun_height(now(), la, lo)) / 9.0) } }
}
impl Browser { pub fn apply_night(&self) { set_night(if self.feature("night_light") { level(&self.store.settings) } else { 0.0 }); } }
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn slonce() {   // Warszawa, 21.06.2026: południe słoneczne ok. 10:38 UTC (61,2°), zachód ok. 19:01 UTC; 22.12.2026 zachód ok. 14:25 UTC
        let j = 1_782_000_000.0 - 1_782_000_000.0 % 86400.0; let h = |d: f64, t: f64| sun_height(d + t * 3600.0, 52.23, 21.01); assert!((h(j, 10.63) - 61.2).abs() < 0.4, "{}", h(j, 10.63)); assert!((h(j, 19.02) + 0.8).abs() < 0.6, "{}", h(j, 19.02)); let g = j + 184.0 * 86400.0; assert!((h(g, 14.42) + 0.8).abs() < 0.7, "{}", h(g, 14.42));
    }
    #[test] fn godziny() { assert_eq!(by_hours(1199.0, 1200.0, 420.0), 0.0); assert_eq!(by_hours(1300.0, 1200.0, 420.0), 1.0); assert_eq!(by_hours(60.0, 1200.0, 420.0), 1.0); assert!((by_hours(1220.0, 1200.0, 420.0) - 0.5).abs() < 1e-9); assert_eq!(by_hours(420.0, 1200.0, 420.0), 0.0); }
}
