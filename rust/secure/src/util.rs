//! Drobiazgi wspólne dla pakietu: losowość, base64, pliki danych jak w `Store`, JSON z sieci, opisy błędów.
use base64::{Engine, engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig, general_purpose::{STANDARD, URL_SAFE_NO_PAD}}};
use luna_core::V;
use serde_json::Value as Json;
use std::{borrow::Cow, fs, io, path::Path, time::Duration};

pub fn now_i() -> i64 { luna_base::now() as i64 }
/// Bezpieczne losowe bajty z systemu. Bez nich nie wolno tworzyć kluczy, więc brak losowości kończy działanie.
pub fn random<const N: usize>() -> [u8; N] { let mut b = [0; N]; ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut b).expect("brak losowości systemu"); b }
/// Równomiernie losowa liczba 0..n (`secrets.randbelow`).
pub fn random_below(n: u64) -> u64 { let lim = u64::MAX - u64::MAX % n; loop { let x = u64::from_le_bytes(random()); if x < lim { return x % n; } } }

pub fn b64(b: &[u8]) -> String { STANDARD.encode(b) }
/// Jak `base64.b64decode`: pomija obce znaki.
pub fn unb64(s: &str) -> Option<Vec<u8>> {
    const E: GeneralPurpose = GeneralPurpose::new(&base64::alphabet::STANDARD, GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::RequireCanonical).with_decode_allow_trailing_bits(true));
    let c: Vec<u8> = s.bytes().filter(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'=')).collect(); E.decode(c).ok()
}
pub fn b64u(b: &[u8]) -> String { URL_SAFE_NO_PAD.encode(b) }
pub fn unb64u(s: &str) -> Option<Vec<u8>> { URL_SAFE_NO_PAD.decode(s.trim_end_matches('=')).ok() }

/// `ensure_ascii=True`: znaki spoza ASCII jako \uXXXX.
pub fn ascii_json(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() { if c < '\x7f' { o.push(c); } else { for u in c.encode_utf16(&mut [0; 2]) { o.push_str(&format!("\\u{u:04x}")); } } }
    o
}
/// `str(x)` dla danych JSON.
pub fn py_text(v: &Json) -> String { if let Json::String(s) = v { s.clone() } else { V::from(v.clone()).text() } }
/// `int(x)` dla danych JSON.
pub fn py_int(v: &Json) -> Option<i64> { match v { Json::Array(_) | Json::Object(_) | Json::Null => None, x => luna_base::py_to_int(&V::from(x.clone())) } }
/// `int(x or 0)` z danych, które mogą być uszkodzone.
pub fn v_int(v: &V) -> i64 { luna_base::py_to_int(v).unwrap_or(0) }

/// Opis błędu systemu w tym samym układzie co w Pythonie.
pub fn os_text(e: &io::Error) -> String {
    if matches!(e.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) { return "timed out".into(); }
    match e.raw_os_error() {
        Some(n) => { let s = e.to_string(); let s = s.rsplit_once(" (os error").map_or(s.as_str(), |x| x.0); format!("[{} {n}] {}", if cfg!(windows) { "WinError" } else { "Errno" }, s.trim_end_matches('.')) }
        None if e.kind() == io::ErrorKind::UnexpectedEof => "połączenie przerwane".into(),
        None => e.to_string(),
    }
}
pub fn hostname() -> String {
    if cfg!(windows) { return std::env::var("COMPUTERNAME").unwrap_or_default(); }
    fs::read_to_string("/etc/hostname").ok().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).or_else(|| std::process::Command::new("hostname").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())).unwrap_or_default()
}

/// Tekst do pliku: końce linii systemu, jak `write_text` w Pythonie.
pub fn file_text(s: &str) -> Cow<'_, str> { if cfg!(windows) { s.replace('\n', "\r\n").into() } else { s.into() } }
/// Podmiana pliku; na Windows ponawiana, gdy plik jest chwilowo zablokowany (antywirus, synchronizacja w chmurze).
pub fn replace(from: &Path, to: &Path) -> io::Result<()> {
    for n in 0.. { match fs::rename(from, to) { Err(e) if cfg!(windows) && n < 5 && matches!(e.kind(), io::ErrorKind::PermissionDenied | io::ErrorKind::ResourceBusy) => std::thread::sleep(Duration::from_millis(40)), r => return r } }
    Ok(())
}
/// Zapis obok i podmiana – przerwany zapis nie zostawi połowy pliku.
pub fn write_replace(path: &Path, tmp: &Path, data: &[u8]) -> io::Result<()> { fs::write(tmp, data)?; replace(tmp, path) }

/// JSON z sieci: zwykle serde (szybkie), a gdy odmówi – tak wyrozumiale jak Python (NaN, samotne połówki znaków z telefonu).
pub fn parse_json(b: &[u8]) -> Option<Json> { serde_json::from_slice(b).ok().or_else(|| luna_base::json_loads(std::str::from_utf8(b).ok()?).map(|v| v.json())) }
