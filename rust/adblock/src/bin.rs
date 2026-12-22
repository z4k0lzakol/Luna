//! Prosty zapis binarny danych filtrów (pliki *.luna w katalogu rust-build-N). Odczyt sprawdza granice – uszkodzony plik to błąd, nie awaria.
use rustc_hash::FxHashMap;
/// Napis w puli: początek i długość w bajtach.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)] pub struct Str(pub u32, pub u32);
#[derive(Default)] pub struct Pool { pub text: String, map: FxHashMap<Box<str>, Str> }
impl Pool { pub fn add(&mut self, s: &str) -> Str { if let Some(x) = self.map.get(s) { return *x; } let r = Str(self.text.len() as u32, s.len() as u32); self.text.push_str(s); self.map.insert(s.into(), r); r } }
#[derive(Default)] pub struct W(pub Vec<u8>);
impl W {
    pub fn new(magic: &[u8; 8]) -> W { W(magic.to_vec()) }
    pub fn u8(&mut self, x: u8) { self.0.push(x) }
    pub fn u32(&mut self, x: u32) { self.0.extend(x.to_le_bytes()) }
    pub fn u64(&mut self, x: u64) { self.0.extend(x.to_le_bytes()) }
    pub fn s(&mut self, s: Str) { self.u32(s.0); self.u32(s.1) }
    pub fn str(&mut self, s: &str) { self.u32(s.len() as u32); self.0.extend(s.as_bytes()) }
}
#[derive(Debug)] pub struct Bad;
impl std::fmt::Display for Bad { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("uszkodzony plik filtrów") } }
impl std::error::Error for Bad {}
pub struct Rd<'a>(pub &'a [u8]);
type R<T> = Result<T, Bad>;
impl<'a> Rd<'a> {
    pub fn new(b: &'a [u8], magic: &[u8; 8]) -> R<Rd<'a>> { b.strip_prefix(magic).map(Rd).ok_or(Bad) }
    pub fn take(&mut self, n: usize) -> R<&'a [u8]> { if n > self.0.len() { return Err(Bad); } let (a, b) = self.0.split_at(n); self.0 = b; Ok(a) }
    pub fn u8(&mut self) -> R<u8> { Ok(self.take(1)?[0]) }
    pub fn u32(&mut self) -> R<u32> { Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    pub fn u64(&mut self) -> R<u64> { Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap())) }
    pub fn str(&mut self) -> R<&'a str> { let n = self.u32()? as usize; std::str::from_utf8(self.take(n)?).map_err(|_| Bad) }
    /// Liczba elementów o rozmiarze co najmniej `size` bajtów (nie większa niż reszta pliku).
    pub fn n(&mut self, size: usize) -> R<usize> { let n = self.u32()? as usize; if n.saturating_mul(size) > self.0.len() { Err(Bad) } else { Ok(n) } }
    pub fn u32s(&mut self) -> R<Vec<u32>> { let n = self.n(4)?; Ok(self.take(n * 4)?.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()) }
    pub fn u64s(&mut self) -> R<Vec<u64>> { let n = self.n(8)?; Ok(self.take(n * 8)?.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect()) }
    /// Napis z puli – sprawdzony, więc późniejsze cięcie `pool[..]` nie zawiedzie.
    pub fn s(&mut self, pool: &str) -> R<Str> { let s = Str(self.u32()?, self.u32()?); if pool.get(s.0 as usize..s.0 as usize + s.1 as usize).is_some() { Ok(s) } else { Err(Bad) } }
    pub fn strs(&mut self, pool: &str) -> R<Vec<Str>> { let n = self.n(8)?; (0..n).map(|_| self.s(pool)).collect() }
}
