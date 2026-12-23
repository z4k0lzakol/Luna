//! Blokada Luny: sekrety (PIN, kolejność faz Księżyca, kod awaryjny) jako skróty scrypt z solą, przerwy po nieudanych próbach.
//! Plik jest zaszyfrowany jak hasła. Bez pęku kluczy (Linux) zostaje zwykły plik – same skróty.
use crate::{sealed::{load_sealed, save_sealed}, util::{b64, random, random_below, unb64}};
use luna_base::{json_loads, read_text, write_json};
use luna_core::{Dict, V, dict};
use std::{cell::RefCell, path::PathBuf, rc::Rc};
use subtle::ConstantTimeEq;

/// Sposoby odblokowania.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Way { Pin, Moon, Hello, Code }
impl Way { pub fn key(self) -> &'static str { match self { Way::Pin => "pin", Way::Moon => "moon", Way::Hello => "hello", Way::Code => "code" } } }
/// Tyle prób bez czekania; potem 30 s, 1 min, 2 min… najwyżej pół godziny.
pub const FREE_TRIES: i64 = 5;
pub const PIN_LEN: (usize, usize) = (4, 12);
pub const MOON_LEN: (usize, usize) = (4, 10);
const LN: u8 = if cfg!(debug_assertions) { 10 } else { 15 };

pub struct Lock { data: RefCell<Dict>, path: PathBuf }
fn hash(secret: &str, salt: &[u8], ln: u8) -> Option<[u8; 32]> { let mut o = [0; 32]; scrypt::scrypt(secret.as_bytes(), salt, &scrypt::Params::new(ln, 8, 1).ok()?, &mut o).ok()?; Some(o) }
/// Przygotowane sprawdzenie sekretu – liczy się ok. 0,1 s, więc poza wątkiem okna.
pub struct Check { secret: String, salt: Vec<u8>, want: Vec<u8>, ln: u8 }
impl Check { pub fn run(self) -> bool { hash(&self.secret, &self.salt, self.ln).is_some_and(|h| bool::from(h.ct_eq(&self.want[..]))) } }
/// Kod awaryjny bez mylących znaków: XXXX-XXXX-XXXX-XXXX.
pub fn new_code() -> String { const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; (0..4).map(|_| (0..4).map(|_| A[random_below(A.len() as u64) as usize] as char).collect::<String>()).collect::<Vec<_>>().join("-") }
fn clean(way: Way, s: &str) -> String { if way == Way::Code { s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase() } else { s.to_owned() } }

impl Lock {
    pub fn open(path: PathBuf) -> Rc<Lock> { let d = load_sealed(&path).or_else(|| json_loads(&read_text(&path).ok()?)).unwrap_or_default().d(); Rc::new(Lock { data: RefCell::new(d), path }) }
    fn d(&self) -> Dict { self.data.borrow().clone() }
    fn save(&self) { let v = V::from(self.d()); if save_sealed(&self.path, &v).is_err() { write_json(&self.path, v); luna_base::chmod600(&self.path); } }
    fn put(&self, k: &str, v: impl Into<V>) { self.d().set(k, v); self.save(); }
    /// Ustawione sposoby (bez kodu awaryjnego).
    pub fn ways(&self) -> Vec<Way> { [Way::Pin, Way::Moon, Way::Hello].into_iter().filter(|w| self.has(*w)).collect() }
    pub fn has(&self, w: Way) -> bool { let v = self.d().get(w.key()); if w == Way::Hello { v.truthy() } else { v.get("h").truthy() } }
    /// Blokada działa: włączona i jest czym odblokować.
    pub fn on(&self) -> bool { self.d().get("on").truthy() && !self.ways().is_empty() }
    pub fn set_on(&self, on: bool) { if !on { *self.data.borrow_mut() = dict! {"after" => self.after(), "start" => self.at_start(), "sys" => self.with_system()}; self.save(); } else { self.put("on", true); } }
    pub fn set_hello(&self, on: bool) { self.put("hello", on); }
    pub fn set_secret(&self, w: Way, s: &str) -> bool {
        let s = clean(w, s); let salt = random::<16>(); let Some(h) = hash(&s, &salt, LN) else { return false }; self.put(w.key(), dict! {"s" => b64(&salt), "h" => b64(&h), "ln" => LN as i64, "n" => s.chars().count()}); true
    }
    pub fn remove(&self, w: Way) { self.d().pop(w.key()); self.save(); }
    /// Długość sekretu – po wpisaniu tylu znaków Luna sprawdza go sama.
    pub fn len(&self, w: Way) -> usize { self.d().get(w.key()).get("n").i().max(0) as usize }
    pub fn check(&self, w: Way, s: &str) -> Option<Check> { let v = self.d().get(w.key()); Some(Check { secret: clean(w, s), salt: unb64(&v.get("s").s())?, want: unb64(&v.get("h").s()).filter(|h| h.len() == 32)?, ln: u8::try_from(v.get("ln").i()).ok().filter(|n| (1..=20).contains(n))? }) }
    /// Minuty bez ruchu do samoczynnej blokady (0 – nigdy).
    pub fn after(&self) -> i64 { let v = self.d().get("after"); if v.is_null() { 5 } else { v.i().clamp(0, 24 * 60) } }
    pub fn set_after(&self, m: i64) { self.put("after", m); }
    pub fn at_start(&self) -> bool { let v = self.d().get("start"); v.is_null() || v.truthy() }
    pub fn set_at_start(&self, on: bool) { self.put("start", on); }
    /// Blokada razem z Windows: gdy użytkownik blokuje komputer albo go usypia.
    pub fn with_system(&self) -> bool { let v = self.d().get("sys"); v.is_null() || v.truthy() }
    pub fn set_with_system(&self, on: bool) { self.put("sys", on); }
    /// Luna jest zablokowana – pamiętane na dysku, żeby zabicie programu nie zdejmowało blokady.
    pub fn was_locked(&self) -> bool { self.d().get("locked").truthy() }
    pub fn set_locked(&self, on: bool) { if self.was_locked() != on { self.put("locked", on); } }
    /// Sekundy do następnej próby.
    pub fn wait(&self, now: i64) -> i64 { (self.d().get("until").i() - now).clamp(0, 1800) }
    pub fn failed(&self, now: i64) { let n = self.d().get("fails").i() + 1; let d = self.d(); d.set("fails", n); if n >= FREE_TRIES { d.set("until", now + (30i64 << (n - FREE_TRIES).min(6)).min(1800)); } self.save(); }
    pub fn tries_left(&self) -> i64 { (FREE_TRIES - self.d().get("fails").i()).max(0) }
    pub fn passed(&self) { let d = self.d(); d.pop("fails"); d.pop("until"); d.pop("locked"); self.save(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sekrety() {
        let dir = tempfile::tempdir().unwrap(); let p = dir.path().join("b.bin"); let l = Lock::open(p.clone()); assert!(!l.on() && l.ways().is_empty() && l.after() == 5 && l.at_start());
        l.set_on(true); assert!(!l.on(), "bez sposobu odblokowania nie ma blokady"); assert!(l.set_secret(Way::Pin, "2580")); assert!(l.on() && l.len(Way::Pin) == 4); l.set_secret(Way::Moon, "0374"); let c = new_code(); l.set_secret(Way::Code, &c);
        let n = Lock::open(p.clone()); assert_eq!(n.ways(), [Way::Pin, Way::Moon]); let ok = |w, s: &str| n.check(w, s).unwrap().run();
        assert!(ok(Way::Pin, "2580") && !ok(Way::Pin, "2581") && ok(Way::Moon, "0374") && !ok(Way::Moon, "2580") && ok(Way::Code, &c.to_lowercase().replace('-', " "))); assert!(n.check(Way::Hello, "").is_none());
        let raw = String::from_utf8_lossy(&std::fs::read(&p).unwrap()).into_owned(); assert!(!raw.contains("2580")); n.set_on(false); assert!(Lock::open(p).ways().is_empty());
    }
    #[test] fn przerwy() {
        let dir = tempfile::tempdir().unwrap(); let l = Lock::open(dir.path().join("b.bin")); for _ in 0..4 { l.failed(100); } assert_eq!((l.wait(100), l.tries_left()), (0, 1)); l.failed(100); assert_eq!(l.wait(100), 30); assert_eq!(l.wait(131), 0); l.failed(200); assert_eq!(l.wait(200), 60);
        for _ in 0..80 { l.failed(300); } assert_eq!(l.wait(300), 1800); assert_eq!(l.wait(-9_000_000), 1800); l.set_locked(true); l.passed(); assert!(l.wait(300) == 0 && l.tries_left() == 5 && !l.was_locked());
    }
    #[test] fn kod() { let c = new_code(); assert_eq!(c.len(), 19); assert_ne!(c, new_code()); assert!(!c.contains(['O', 'I', '0', '1'])); }
}
