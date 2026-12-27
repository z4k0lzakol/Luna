//! Wspólne szukanie w listach Luny: bez wielkości liter i polskich znaków, słowa w dowolnej kolejności, a gdy nic nie pasuje
//! dokładnie – z drobną literówką. `near` działa tak samo na telefonie (mobile/lib/rank.dart) – zmieniaj oba naraz.
use unicode_normalization::{UnicodeNormalization, char::canonical_combining_class};

/// Małe litery bez polskich znaków i akcentów: „Łódź” → „lodz”.
pub fn fold(s: &str) -> String {
    if s.is_ascii() { return s.to_ascii_lowercase(); }
    s.to_lowercase().replace('ł', "l").nfkd().filter(|c| canonical_combining_class(*c) == 0).collect()
}
/// Ile liter może się nie zgadzać: krótkie słowa i liczby muszą pasować dokładnie.
fn slack(w: &[char]) -> usize { if w.iter().any(|c| c.is_ascii_digit()) { 0 } else { match w.len() { 0..=4 => 0, 5..=8 => 1, _ => 2 } } }
/// Czy słowo `w` zaczyna któreś słowo tekstu mimo drobnej literówki: litery złej, brakującej, zbędnej albo zamienionej z sąsiednią.
/// Pierwsza litera musi się zgadzać (albo być zamieniona z drugą). Oba teksty po `fold`.
pub fn near(hay: &str, w: &str) -> bool {
    let w: Vec<char> = w.chars().collect(); let (n, max) = (w.len(), slack(&w)); if max == 0 { return false; } let mut t: Vec<char> = vec![];
    for x in hay.split(|c: char| !c.is_alphanumeric()) {
        t.clear(); t.extend(x.chars().take(n + max)); if t.len() + max < n || t.len() < 2 || !(t[0] == w[0] || (t[0] == w[1] && t[1] == w[0])) { continue; }
        // odległość Damerau–Levenshteina od początku słowa, wiersz po wierszu
        let m = t.len(); let mut a: Vec<usize> = vec![0; m + 1]; let mut b: Vec<usize> = (0..=m).collect();
        for i in 1..=n {
            let mut c = vec![i; m + 1];
            for j in 1..=m { let same = w[i - 1] == t[j - 1]; let mut v = (b[j - 1] + !same as usize).min(b[j] + 1).min(c[j - 1] + 1); if i > 1 && j > 1 && w[i - 1] == t[j - 2] && w[i - 2] == t[j - 1] { v = v.min(a[j - 2] + 1); } c[j] = v; }
            a = std::mem::replace(&mut b, c);
        }
        if b.iter().any(|d| *d <= max) { return true; }
    }
    false
}
/// Wpisany tekst podzielony na słowa. Wiersze listy podaje się jako teksty po `fold`, przygotowane raz.
#[derive(Clone, Default, PartialEq, Debug)] pub struct Query(Vec<String>);
impl Query {
    pub fn new(text: &str) -> Query { Query(fold(text).split_whitespace().map(str::to_owned).collect()) }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn words(&self) -> &[String] { &self.0 }
    /// Wszystkie słowa są w tekście; puste zapytanie pasuje do wszystkiego.
    pub fn hits(&self, hay: &str) -> bool { self.0.iter().all(|w| hay.contains(&w[..])) }
    /// To samo, ale słowo może mieć drobną literówkę.
    pub fn close(&self, hay: &str) -> bool { self.0.iter().all(|w| hay.contains(&w[..]) || near(hay, w)) }
    /// Numery pasujących wierszy: dokładne trafienia, a dopiero gdy nie ma żadnego – te z literówką (wtedy true).
    pub fn pick<'a>(&self, rows: impl Iterator<Item = &'a str> + Clone) -> (Vec<usize>, bool) {
        let l: Vec<usize> = rows.clone().enumerate().filter(|x| self.hits(x.1)).map(|x| x.0).collect(); if !l.is_empty() || self.is_empty() { return (l, false); }
        let l: Vec<usize> = rows.enumerate().filter(|x| self.close(x.1)).map(|x| x.0).collect(); let any = !l.is_empty(); (l, any)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn literowki() {
        for (hay, w) in [("youtube.com", "youtbe"), ("youtube.com", "yotuube"), ("youtube.com", "yuotube"), ("allegro.pl", "alegro"), ("allegro.pl", "lalegro"), ("facebook.com", "fcebook"), ("prognoza pogody", "pogoda"), ("zolta lodz", "zolat"), ("wiadomosci sportowe", "wiadmosic")] { assert!(near(hay, w), "{w} → {hay}"); }
        for (hay, w) in [("kot", "kos"), ("youtube.com", "you"), ("mapa", "mala"), ("rok 12346", "12345"), ("allegro.pl", "kalegro"), ("pogoda", "przepis"), ("", "pogoda"), ("a b c", "pogoda"), ("pogoda", "")] { assert!(!near(hay, w), "{w} → {hay}"); }
    }
    #[test] fn zapytania() {
        let l = ["zolta lodz podwodna", "przepis na zurek", "prognoza pogody"]; let f = |q: &str| Query::new(q).pick(l.iter().copied());
        assert_eq!(f("Łódź żółta"), (vec![0], false)); assert_eq!(f("  "), (vec![0, 1, 2], false)); assert_eq!(f("p"), (vec![0, 1, 2], false)); assert_eq!(f("porgnoza"), (vec![2], true)); assert_eq!(f("nic takiego"), (vec![], false));
        for q in ["%", "\\", "(", "[a-z", "\"", "'; --", "\u{0}", "🙂", "ﬁ", "ẞ", &"długi tekst ".repeat(2000)] { let _ = f(q); }   // znaki specjalne i bardzo długi tekst niczego nie psują
    }
    #[test] fn szybkosc() {
        let l: Vec<String> = (0..1000).map(|i| fold(&format!("Żółty artykuł numer {i} o pogodzie https://strona{i}.example/artykul/{i}"))).collect(); let q = Query::new("artukul pogdzie"); let t = std::time::Instant::now();
        let n = q.pick(l.iter().map(|x| &x[..])).0.len(); println!("1000 wierszy z literówką: {:?}", t.elapsed()); assert_eq!(n, 1000);
    }
}
