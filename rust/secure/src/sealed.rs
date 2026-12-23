//! Małe zaszyfrowane pliki. Windows: DPAPI (klucz konta Windows). macOS i Linux: AES-256-GCM z kluczem w pęku kluczy systemu.
use crate::util::write_replace;
use luna_base::{json_dumps, json_loads};
use luna_core::V;
use std::path::Path;

#[cfg(windows)] pub fn seal(b: &[u8]) -> Result<Vec<u8>, String> { crate::crypto::dpapi(b, true) }
#[cfg(windows)] pub fn unseal(b: &[u8]) -> Result<Vec<u8>, String> { crate::crypto::dpapi(b, false) }
#[cfg(not(windows))]
mod unix {
    use crate::{crypto::{aes_gcm_decrypt, aes_gcm_encrypt}, keyring, util::{b64, random, unb64}};
    use std::cell::RefCell;
    thread_local! { static KEY: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) }; }
    fn key(make: bool) -> Result<Vec<u8>, String> {
        if let Some(k) = KEY.with(|k| k.borrow().clone()) { return Ok(k); }
        let k = match keyring::get("Luna", "klucz-danych")?.and_then(|s| unb64(&s)).filter(|k| k.len() == 32) {
            Some(k) => k, None if make => { let k = random::<32>().to_vec(); keyring::set("Luna", "klucz-danych", &b64(&k))?; k } None => return Err("brak klucza".into()),
        };
        KEY.with(|x| *x.borrow_mut() = Some(k.clone())); Ok(k)
    }
    pub fn seal(b: &[u8]) -> Result<Vec<u8>, String> { let n = random::<12>(); let (c, t) = aes_gcm_encrypt(&key(true)?, &n, b)?; Ok([&n[..], &t, &c].concat()) }
    pub fn unseal(b: &[u8]) -> Result<Vec<u8>, String> { if b.len() < 28 { return Err("za krótkie".into()); } aes_gcm_decrypt(&key(false)?, &b[..12], &b[28..], &b[12..28]) }
}
#[cfg(not(windows))] pub use unix::{seal, unseal};

pub fn save_sealed(path: &Path, v: &V) -> Result<(), String> { write_replace(path, &path.with_extension("tmp"), &seal(json_dumps(v, None).as_bytes())?).map_err(|e| e.to_string()) }
/// None – pliku nie ma albo nie da się go odczytać (inne konto, uszkodzony).
pub fn load_sealed(path: &Path) -> Option<V> { json_loads(std::str::from_utf8(&unseal(&std::fs::read(path).ok()?).ok()?).ok()?) }
