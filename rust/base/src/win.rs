//! Rejestr Windows (tylko to, czego używa Luna).
use windows::{Win32::{Foundation::{ERROR_SUCCESS, WIN32_ERROR}, System::Registry::*}, core::{HSTRING, PCWSTR, PWSTR}};
pub use windows::Win32::System::Registry::{HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER};

pub struct Key(pub HKEY);
impl Drop for Key { fn drop(&mut self) { unsafe { let _ = RegCloseKey(self.0); } } }
fn ok(e: WIN32_ERROR) -> Result<(), String> { if e == ERROR_SUCCESS { Ok(()) } else { Err(windows::core::Error::from(e).message()) } }
fn h(s: &str) -> HSTRING { HSTRING::from(s) }
impl Key {
    /// `winreg.CreateKey` (z podkluczami pośrednimi)
    pub fn create(root: HKEY, path: &str) -> Result<Key, String> { let mut k = HKEY::default(); ok(unsafe { RegCreateKeyExW(root, &h(path), None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_READ | KEY_WRITE, None, &mut k, None) })?; Ok(Key(k)) }
    pub fn open(root: HKEY, path: &str, access: REG_SAM_FLAGS) -> Result<Key, String> { let mut k = HKEY::default(); ok(unsafe { RegOpenKeyExW(root, &h(path), None, access, &mut k) })?; Ok(Key(k)) }
    pub fn set_sz(&self, name: &str, val: &str) -> Result<(), String> { let v: Vec<u8> = val.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect(); ok(unsafe { RegSetValueExW(self.0, &h(name), None, REG_SZ, Some(&v)) }) }
    pub fn set_dword(&self, name: &str, val: u32) -> Result<(), String> { ok(unsafe { RegSetValueExW(self.0, &h(name), None, REG_DWORD, Some(&val.to_le_bytes())) }) }
    pub fn delete_value(&self, name: &str) -> Result<(), String> { ok(unsafe { RegDeleteValueW(self.0, &h(name)) }) }
    fn first_sub(&self) -> Option<String> { let mut b = [0u16; 256]; let mut n = 256u32; ok(unsafe { RegEnumKeyExW(self.0, 0, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None) }).ok()?; Some(String::from_utf16_lossy(&b[..n as usize])) }
}
/// Wartość tekstowa; None – brak klucza, wartości albo inny typ.
pub fn get_sz(root: HKEY, path: &str, name: &str) -> Option<String> {
    let (p, v) = (h(path), h(name)); let mut n = 0u32;
    ok(unsafe { RegGetValueW(root, &p, &v, RRF_RT_REG_SZ, None, None, Some(&mut n)) }).ok()?;
    let mut b = vec![0u16; n as usize / 2 + 1]; let mut n = (b.len() * 2) as u32;
    ok(unsafe { RegGetValueW(root, &p, &v, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr().cast()), Some(&mut n)) }).ok()?;
    let s = String::from_utf16_lossy(&b[..n as usize / 2]); Some(s.trim_end_matches('\0').to_owned())
}
pub fn delete_key(root: HKEY, path: &str) -> Result<(), String> { ok(unsafe { RegDeleteKeyW(root, &h(path)) }) }
/// Usuwa klucz razem z podkluczami.
pub fn drop_tree(root: HKEY, path: &str) {
    if let Ok(k) = Key::open(root, path, KEY_ALL_ACCESS) {
        while let Some(s) = k.first_sub() { let p = format!("{path}\\{s}"); drop_tree(root, &p); if Key::open(root, &p, KEY_READ).is_ok() { break; } }   // nie dało się usunąć – bez pętli w nieskończoność
    }
    let _ = delete_key(root, path);
}
