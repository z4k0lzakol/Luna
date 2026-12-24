//! Gotowe odpowiedzi w pasku: „12*7”, „15% z 200”, „10 km na mile”. Liczone tutaj, bez sieci. Na telefonie: mobile/lib/answer.dart.

/// Wynik do pokazania, zapisany tak jak pytanie (z przecinkiem albo kropką); None – to nie jest działanie.
pub fn answer(q: &str) -> Option<String> {
    let q = q.trim().trim_end_matches('=').trim_end(); if q.len() > 80 || !q.bytes().any(|b| b.is_ascii_digit()) { return None; }
    let (v, unit) = units(q).or_else(|| percent_of(q).or_else(|| calc(q)).map(|v| (v, "")))?; if !v.is_finite() { return None; }
    let s = show(v); let s = if q.contains('.') { s } else { s.replace('.', ",") }; Some(if unit.is_empty() { s } else { format!("{s} {unit}") })
}
/// Najwyżej dziewięć cyfr znaczących po przecinku, bez zer na końcu.
fn show(v: f64) -> String {
    let a = v.abs(); if a != 0.0 && !(1e-6..1e15).contains(&a) { return format!("{v:.6e}"); }
    let s = format!("{v:.*}", if a >= 1000.0 { 4 } else if a >= 1.0 { 8 } else { 10 }); let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s }; if s == "-0" { "0".into() } else { s.into() }
}
fn num(s: &str) -> Option<f64> { let s = s.trim().replace(',', "."); if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'-') { None } else { s.parse().ok() } }
fn percent_of(q: &str) -> Option<f64> { let (a, b) = q.split_once('%')?; let b = b.trim_start(); let b = ["z ", "od ", "of "].iter().find_map(|p| b.strip_prefix(p))?; Some(num(a)? * num(b)? / 100.0) }

/// Działanie; data, telefon i sama liczba to nie działania.
fn calc(q: &str) -> Option<f64> {
    if !q.chars().all(|c| c.is_ascii_digit() || " .,+-*/x×÷:^()%".contains(c)) { return None; }
    let t: Vec<char> = q.chars().filter(|c| *c != ' ').map(|c| match c { 'x' | '×' => '*', '÷' | ':' => '/', ',' => '.', c => c }).collect();
    let ops = t.iter().enumerate().filter(|(i, c)| *i > 0 && "+-*/^".contains(**c)).count(); if ops == 0 { return None; }
    if !t.iter().any(|c| "+*^().%".contains(*c)) && (t.iter().filter(|c| **c == '-').count() > 1 || q.contains(':')) { return None; }   // 2026-12-24, 600-700-800, 12:30
    let mut p = P { t: &t, i: 0 }; let v = p.sum()?; (p.i == t.len()).then_some(v)
}
struct P<'a> { t: &'a [char], i: usize }
impl P<'_> {
    fn eat(&mut self, c: char) -> bool { let y = self.t.get(self.i) == Some(&c); self.i += y as usize; y }
    fn sum(&mut self) -> Option<f64> {
        let mut a = self.mul()?.0; loop { let s = if self.eat('+') { 1.0 } else if self.eat('-') { -1.0 } else { return Some(a) }; let (b, pct) = self.mul()?; a += s * if pct { a * b } else { b }; }   // 200+10% = 220
    }
    fn mul(&mut self) -> Option<(f64, bool)> { let (mut a, mut pct) = self.pow()?; loop { if self.eat('*') { a *= self.pow()?.0; } else if self.eat('/') { a /= self.pow()?.0; } else { return Some((a, pct)); } pct = false; } }
    fn pow(&mut self) -> Option<(f64, bool)> { if self.eat('-') { return self.pow().map(|x| (-x.0, false)); } let a = self.atom()?; let a = if self.eat('^') { a.powf(self.pow()?.0) } else { a }; Some(if self.eat('%') { (a / 100.0, true) } else { (a, false) }) }
    fn atom(&mut self) -> Option<f64> {
        if self.eat('(') { let v = self.sum()?; return self.eat(')').then_some(v); }
        let s = self.i; while self.t.get(self.i).is_some_and(|c| c.is_ascii_digit() || *c == '.') { self.i += 1; } self.t[s..self.i].iter().collect::<String>().parse().ok()
    }
}
/// Miary: rodzaj, ile to jednostek podstawowych, zapis wyniku, nazwy.
const UNITS: &[(u8, f64, &str, &str)] = &[
    (1, 0.001, "mm", "mm milimetry milimetrów"), (1, 0.01, "cm", "cm centymetry centymetrów"), (1, 1.0, "m", "m metr metry metrów"), (1, 1000.0, "km", "km kilometr kilometry kilometrów"), (1, 0.0254, "cala", "cal cale cali in inch"), (1, 0.3048, "stopy", "stopa stopy stóp ft"), (1, 1609.344, "mili", "mila mile mil mi"),
    (2, 1.0, "g", "g gram gramy gramów"), (2, 10.0, "dag", "dag deko dekagramów"), (2, 1000.0, "kg", "kg kilo kilogram kilogramy kilogramów"), (2, 1_000_000.0, "t", "t tona tony ton"), (2, 453.59237, "funta", "funt funty funtów lb lbs"), (2, 28.349523125, "uncji", "uncja uncje uncji oz"),
    (3, 0.001, "ml", "ml mililitry mililitrów"), (3, 1.0, "l", "l litr litry litrów"), (3, 3.785411784, "galona", "galon galony galonów gal"), (3, 0.25, "szklanki", "szklanka szklanki szklanek"),
    (4, 1.0, "km/h", "km/h kmh"), (4, 3.6, "m/s", "m/s"), (4, 1.609344, "mph", "mph"), (5, 1.0, "°C", "c °c"), (5, 1.0, "°F", "f °f"),
    (6, 1.0, "MB", "mb"), (6, 1024.0, "GB", "gb"), (6, 1_048_576.0, "TB", "tb"), (7, 1.0, "min", "min minuty minut"), (7, 60.0, "h", "h godziny godzin"), (7, 1440.0, "dnia", "dni dzień doby"), (7, 1.0 / 60.0, "s", "s sekundy sekund"),
];
fn units(q: &str) -> Option<(f64, &'static str)> {
    let q = q.to_lowercase(); let n = q.find(|c: char| !(c.is_ascii_digit() || " .,-".contains(c)))?; let v = num(&q[..n].replace(' ', ""))?; let w: Vec<&str> = q[n..].split_whitespace().collect(); let [a, mid, b] = w[..] else { return None }; if !["na", "w", "to", "in", "ile"].contains(&mid) { return None; }
    let find = |s: &str| UNITS.iter().find(|u| u.3.split(' ').any(|x| x == s)); let (a, b) = (find(a)?, find(b)?); if a.0 != b.0 || a.2 == b.2 { return None; }
    Some((if a.0 == 5 { if a.2 == "°C" { v * 9.0 / 5.0 + 32.0 } else { (v - 32.0) * 5.0 / 9.0 } } else { v * a.1 / b.1 }, b.2))
}

#[cfg(test)]
mod tests {
    use super::answer;
    #[test] fn odpowiedzi() {
        for (q, w) in [("12*7", "84"), ("2+2*2", "6"), ("(2+2)*2=", "8"), ("10/4", "2,5"), ("0,1+0,2", "0,3"), ("0.1+0.2", "0.3"), ("2^10", "1024"), ("3 x 4", "12"), ("200+10%", "220"), ("15% z 200", "30"), ("-5+3", "-2"), ("100-20-5*2", "70"), ("1000000*3", "3000000"),
            ("10 km na mile", "6,21371192 mili"), ("20 c na f", "68 °F"), ("1,5 h na min", "90 min"), ("2 GB w MB", "2048 MB"), ("5 stóp w cm", "152,4 cm")] { assert_eq!(answer(q).as_deref(), Some(w), "{q}"); }
        for q in ["2026", "2026-12-24", "600-700-800", "12:30", "1/0", "kot 2", "2+", "(2+2", "10 km", "10 km na kg", "192.168.1.1", "3.14", "", "+", "5 m na m"] { assert_eq!(answer(q), None, "{q}"); }
    }
}
