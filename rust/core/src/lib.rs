//! Podstawy Luny w Rust: `V` (wartość jak w Pythonie: słowniki i listy są wspólne, nie kopiowane),
//! `class!` (obiekt związany z obiektem Qt), `bind!` (wywołanie zwrotne bez wycieków) i `Signal`.
pub mod val; pub mod obj;
pub use obj::*; pub use val::*;
pub use luna_qt as qt;
