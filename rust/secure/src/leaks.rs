//! Sprawdzanie wycieków haseł (Have I Been Pwned, k-anonimowość: wysyłane jest 5 pierwszych znaków skrótu SHA-1).
//! Sama logika – zapytania HTTP i lista na ekranie należą do okna ustawień.
use crate::http::hex;
use luna_base::host_of;
use luna_core::Dict;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub struct LeakCheck { hashes: BTreeMap<String, Vec<Dict>>, pub total: usize, left: BTreeSet<String>, bad: Vec<(Dict, u64)>, errors: usize }
impl LeakCheck {
    /// Hasła do sprawdzenia; `None`, gdy żadnych nie ma („Nie ma zapisanych haseł.”).
    pub fn new(logins: &[Dict]) -> Option<LeakCheck> {
        let l: Vec<&Dict> = logins.iter().filter(|x| x.get("pw").truthy()).collect(); if l.is_empty() { return None; }
        let mut hashes = BTreeMap::<String, Vec<Dict>>::new();
        for x in &l { let h = ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, x.get("pw").s().as_bytes()); hashes.entry(hex(h.as_ref()).to_uppercase()).or_default().push((*x).clone()); }
        Some(LeakCheck { total: l.len(), left: hashes.keys().map(|h| h[..5].to_owned()).collect(), hashes, bad: vec![], errors: 0 })
    }
    /// Pięcioznakowe początki skrótów do zapytania (bez powtórzeń, posortowane).
    pub fn prefixes(&self) -> Vec<String> { self.left.iter().cloned().collect() }
    pub fn url(prefix: &str) -> String { format!("https://api.pwnedpasswords.com/range/{prefix}") }
    /// Nagłówek dopełniający odpowiedź do stałej wielkości – rozmiar nie zdradza wyniku.
    pub const HEADERS: [(&'static str, &'static str); 1] = [("Add-Padding", "true")];
    /// Odpowiedź serwisu (`status`, treść). Zwraca true, gdy to była ostatnia.
    pub fn got(&mut self, prefix: &str, status: i64, data: &[u8]) -> bool {
        if !self.left.remove(prefix) { return self.left.is_empty(); }
        if status != 200 || data.is_empty() { self.errors += 1; return self.left.is_empty(); }
        let t: String = data.iter().filter(|c| c.is_ascii()).map(|c| *c as char).collect();
        let seen: HashMap<String, u64> = t.lines().filter_map(|l| { let (s, n) = l.trim().split_once(':')?; Some((prefix.to_owned() + &s.to_uppercase(), n.parse().ok().filter(|n| *n > 0)?)) }).collect();
        for (h, xs) in &self.hashes { if let Some(n) = seen.get(h) { self.bad.extend(xs.iter().map(|x| (x.clone(), *n))); } }
        self.left.is_empty()
    }
    pub fn start_text(&self) -> String { format!("Sprawdzam {} haseł…", self.total) }
    /// (komunikat, wiersze listy) po ostatniej odpowiedzi.
    pub fn result(&self) -> (String, Vec<String>) {
        if self.bad.is_empty() { return (if self.errors > 0 { "Nie udało się połączyć z Have I Been Pwned.".into() } else { format!("Żadne z {} haseł nie występuje w znanych wyciekach.", self.total) }, vec![]); }
        let mut b = self.bad.clone(); b.sort_by_key(|x| std::cmp::Reverse(x.1));
        (format!("Hasła z wycieków: {} – zmień je jak najszybciej:", b.len()), b.iter().map(|(x, n)| { let o = x.get("origin").s(); let h = host_of(&o); format!("{}  ·  {}  ·  w wyciekach {} razy", if h.is_empty() { &o } else { &h }, x.get("user").s(), thousands(*n)).replace(',', " ") }).collect())
    }
}
fn thousands(n: u64) -> String { let s = n.to_string(); s.char_indices().flat_map(|(i, c)| (i > 0 && (s.len() - i).is_multiple_of(3)).then_some(' ').into_iter().chain([c])).collect() }

#[cfg(test)]
mod t {
    use super::*; use luna_core::dict;
    #[test] fn wycieki() {
        let l = |u: &str, p: &str| dict! {"origin" => "https://www.a.pl", "user" => u, "pw" => p}; assert!(LeakCheck::new(&[l("x", "")]).is_none());
        let mut c = LeakCheck::new(&[l("ja", "password"), l("ty", "inne-dlugie-haslo-1")]).unwrap(); let p = c.prefixes(); assert_eq!(p.len(), 2); assert!(p.contains(&"5BAA6".to_owned()) && p.iter().all(|x| x.len() == 5));
        for x in &p { c.got(x, 200, b"1E4C9B93F3F0682250B6CF8331B7EE68FD8:1234567\r\n00000000000000000000000000000000000:0\r\n"); }
        let (t, r) = c.result(); assert_eq!(t, "Hasła z wycieków: 1 – zmień je jak najszybciej:"); assert_eq!(r, ["a.pl  ·  ja  ·  w wyciekach 1 234 567 razy"]);
        let mut c = LeakCheck::new(&[l("ja", "password")]).unwrap(); assert!(c.got("5BAA6", 0, b"")); assert!(c.result().0.starts_with("Nie udało"));
    }
}
