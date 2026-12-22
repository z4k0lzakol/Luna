//! Luna: synchronizacja między komputerami, połączone urządzenia (Luna Link) i aktualizacje – menedżery, okna i strony ustawień.
//!
//! Kolejność w programie: wypełnij `services_hooks`, wywołaj `install()`, a w głównym oknie po starcie:
//! `sync_manager(&store)` i po 5 s `.start()`, `link_manager(&store)` i po 3 s `.start()`; przed zamknięciem `shutdown()`.
pub mod hooks; pub mod linkman; pub mod net; pub mod page_devices; pub mod page_sync; pub mod page_updates; pub mod pair; pub mod proc; pub mod syncman; pub mod update;
pub use hooks::*; pub use linkman::*; pub use page_devices::*; pub use page_sync::*; pub use page_updates::*; pub use pair::*; pub use syncman::*; pub use update::*;

/// Podpina synchronizację pod zapisy danych (`luna_base::sync_touch`). Wołać raz, przed utworzeniem `Store`.
pub fn install() { luna_base::hooks(|h| *h.sync_touch.borrow_mut() = Some(std::rc::Rc::new(sync_touch))); }
/// `sync_touch()`: przy zapisie danych – zaplanuj wysłanie zmian (20 s ciszy).
pub fn sync_touch() { if let Some(s) = sync_opt() { s.touch(20000); } if let Some(l) = link_opt() { l.touch(); } }
/// Zamykanie programu: zatrzymuje połączenie urządzeń i zwalnia wątki czekające na okno.
pub fn shutdown() { linkman::close(); if let Some(l) = link_opt() { l.stop(); } }
