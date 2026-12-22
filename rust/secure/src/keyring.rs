//! Pęk kluczy systemu (macOS, Linux) – te same wpisy co pakiet `keyring` w Pythonie: usługa „Luna”, konto = klucz sejfu.
#![cfg(not(windows))]
#[cfg(target_os = "macos")]
mod sys {
    use security_framework::passwords::{get_generic_password, set_generic_password};
    const NOT_FOUND: i32 = -25300;   // errSecItemNotFound
    pub fn available() -> bool { true }
    pub fn get(service: &str, user: &str) -> Result<Option<String>, String> {
        match get_generic_password(service, user) { Ok(b) => String::from_utf8(b).map(Some).map_err(|e| e.to_string()), Err(e) if e.code() == NOT_FOUND => Ok(None), Err(e) => Err(e.to_string()) }
    }
    pub fn set(service: &str, user: &str, value: &str) -> Result<(), String> { set_generic_password(service, user, value.as_bytes()).map_err(|e| e.to_string()) }
}
#[cfg(not(target_os = "macos"))]
mod sys {
    use secret_service::{EncryptionType, blocking::SecretService};
    use std::collections::HashMap;
    pub fn available() -> bool { SecretService::connect(EncryptionType::Dh).is_ok() }
    fn attrs<'a>(service: &'a str, user: &'a str) -> HashMap<&'a str, &'a str> { HashMap::from([("service", service), ("username", user)]) }
    pub fn get(service: &str, user: &str) -> Result<Option<String>, String> {
        let e = |e: secret_service::Error| e.to_string(); let ss = SecretService::connect(EncryptionType::Dh).map_err(e)?;
        let r = ss.search_items(attrs(service, user)).map_err(e)?; let Some(i) = r.unlocked.first().or(r.locked.first()) else { return Ok(None) };
        if i.is_locked().map_err(e)? { i.unlock().map_err(e)?; }
        String::from_utf8(i.get_secret().map_err(e)?).map(Some).map_err(|e| e.to_string())
    }
    pub fn set(service: &str, user: &str, value: &str) -> Result<(), String> {
        let e = |e: secret_service::Error| e.to_string(); let ss = SecretService::connect(EncryptionType::Dh).map_err(e)?;
        let c = ss.get_default_collection().map_err(e)?; if c.is_locked().map_err(e)? { c.unlock().map_err(e)?; }
        let mut a = attrs(service, user); a.insert("application", "Python keyring library");
        c.create_item(&format!("Password for '{user}' on '{service}'"), a, value.as_bytes(), true, "text/plain").map_err(e)?; Ok(())
    }
}
pub use sys::*;
