//! Szyfrowanie: Windows DPAPI, kopia zapasowa (.lunabak, .lunasync), AES-GCM, hasła losowe i kody 2FA. Formaty jak w luna.py.
use crate::util::{now_i, random, random_below};
use luna_base::{json_dumps, json_loads, py_to_int};
use luna_core::V;
use ring::{aead, hmac};
use std::io::{Read, Write};

/// Silne hasło: litery, cyfry i znaki, bez mylących (l, I, 0, O).
pub fn gen_password(n: usize) -> String {
    const SETS: [&str; 4] = ["abcdefghijkmnopqrstuvwxyz", "ABCDEFGHJKLMNPQRSTUVWXYZ", "23456789", "!#$%&*+-=?@_"];
    let pick = |s: &[u8]| s[random_below(s.len() as u64) as usize]; let all = SETS.concat();
    let mut pw: Vec<u8> = SETS.iter().map(|s| pick(s.as_bytes())).collect();
    for _ in 4..n.max(4) { pw.push(pick(all.as_bytes())); }
    for i in (1..pw.len()).rev() { pw.swap(i, random_below(i as u64 + 1) as usize); }
    pw.into_iter().map(char::from).collect()
}

/// Szyfrowanie Windows DPAPI – klucz związany z kontem użytkownika Windows (jak w Chrome i Edge).
#[cfg(windows)]
pub fn dpapi(data: &[u8], protect: bool) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::{CRYPT_INTEGER_BLOB as Blob, CRYPTPROTECT_UI_FORBIDDEN as QUIET, CryptProtectData, CryptUnprotectData}};
    let blob = |b: &[u8]| -> Result<Blob, String> { Ok(Blob { cbData: u32::try_from(b.len()).map_err(|_| "DPAPI")?, pbData: b.as_ptr() as *mut u8 }) };
    let (inp, extra) = (blob(data)?, blob(b"Luna-hasla")?); let mut out = Blob { cbData: 0, pbData: std::ptr::null_mut() }; let nul = std::ptr::null_mut();
    // SAFETY: bufory wejściowe żyją do końca wywołania i są tylko czytane; wynik przydziela system, zwalniamy go raz
    unsafe {
        let ok = if protect { CryptProtectData(&inp, std::ptr::null(), &extra, nul, nul as _, QUIET, &mut out) } else { CryptUnprotectData(&inp, nul as _, &extra, nul, nul as _, QUIET, &mut out) };
        if ok == 0 || out.pbData.is_null() { return Err("DPAPI".into()); }
        let r = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        std::ptr::write_bytes(out.pbData, 0, out.cbData as usize); LocalFree(out.pbData as _); Ok(r)
    }
}
#[cfg(not(windows))]
pub fn dpapi(_: &[u8], _: bool) -> Result<Vec<u8>, String> { Err("DPAPI".into()) }

// --- kopia zapasowa: jeden plik zaszyfrowany hasłem (scrypt → klucze; strumień HMAC-SHA256 w trybie licznika; HMAC jako
// znacznik integralności). Hasła z DPAPI są w kopii odszyfrowane i chronione hasłem kopii. ---
pub const BACKUP_MAGIC: &[u8; 8] = b"LUNABAK1";
fn backup_keys(password: &str, salt: &[u8]) -> Result<(hmac::Key, hmac::Key), String> {
    let mut k = [0; 64]; let p = scrypt::Params::new(15, 8, 1).map_err(|e| e.to_string())?;
    scrypt::scrypt(password.as_bytes(), salt, &p, &mut k).map_err(|e| e.to_string())?;
    Ok((hmac::Key::new(hmac::HMAC_SHA256, &k[..32]), hmac::Key::new(hmac::HMAC_SHA256, &k[32..])))
}
fn keystream_xor(key: &hmac::Key, nonce: &[u8], data: &mut [u8]) {
    for (n, chunk) in data.chunks_mut(32).enumerate() {
        let mut c = hmac::Context::with_key(key); c.update(nonce); c.update(&(n as u64).to_be_bytes());
        for (a, b) in chunk.iter_mut().zip(c.sign().as_ref()) { *a ^= b; }
    }
}
pub fn backup_encrypt(payload: &V, password: &str) -> Result<Vec<u8>, String> {
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::best());
    let mut raw = z.write_all(json_dumps(payload, None).as_bytes()).and_then(|_| z.finish()).map_err(|e| e.to_string())?;
    let (salt, nonce) = (random::<16>(), random::<16>()); let (ek, mk) = backup_keys(password, &salt)?;
    keystream_xor(&ek, &nonce, &mut raw);
    let mut out = [&BACKUP_MAGIC[..], &salt, &nonce, &raw].concat(); let tag = hmac::sign(&mk, &out); out.extend_from_slice(tag.as_ref()); Ok(out)
}
/// Błąd z opisem po polsku: zły plik albo złe hasło.
pub fn backup_decrypt(blob: &[u8], password: &str) -> Result<V, String> {
    if blob.len() < 8 + 32 + 32 || !blob.starts_with(BACKUP_MAGIC) { return Err("To nie jest plik kopii zapasowej Luny.".into()); }
    let bad = "Złe hasło albo uszkodzony plik kopii."; let (body, tag) = blob.split_at(blob.len() - 32); let (salt, nonce) = (&body[8..24], &body[24..40]);
    let (ek, mk) = backup_keys(password, salt)?; hmac::verify(&mk, body, tag).map_err(|_| bad)?;
    let mut raw = body[40..].to_vec(); keystream_xor(&ek, nonce, &mut raw);
    let mut s = String::new(); flate2::read::ZlibDecoder::new(&raw[..]).read_to_string(&mut s).map_err(|_| bad)?;
    json_loads(&s).filter(|v| v.dict().is_some()).ok_or_else(|| bad.into())
}

fn gcm(key: &[u8], nonce: &[u8]) -> Result<(aead::LessSafeKey, aead::Nonce), String> {
    let alg = match key.len() { 16 => &aead::AES_128_GCM, 32 => &aead::AES_256_GCM, _ => return Err("klucz".into()) };
    Ok((aead::LessSafeKey::new(aead::UnboundKey::new(alg, key).map_err(|_| "klucz")?), aead::Nonce::try_assume_unique_for_key(nonce).map_err(|_| "AES-GCM: zły nonce")?))
}
pub fn aes_gcm_decrypt(key: &[u8], nonce: &[u8], data: &[u8], tag: &[u8]) -> Result<Vec<u8>, String> {
    let (k, n) = gcm(key, nonce)?; if tag.len() != 16 { return Err("AES-GCM: zły znacznik".into()); }
    let mut b = [data, tag].concat(); let l = k.open_in_place(n, aead::Aad::empty(), &mut b).map_err(|_| "AES-GCM: błąd 0xc000a002")?.len(); b.truncate(l); Ok(b)
}
/// (szyfrogram, znacznik)
pub fn aes_gcm_encrypt(key: &[u8], nonce: &[u8], data: &[u8]) -> Result<(Vec<u8>, [u8; 16]), String> {
    let (k, n) = gcm(key, nonce)?; let mut b = data.to_vec(); let t = k.seal_in_place_separate_tag(n, aead::Aad::empty(), &mut b).map_err(|_| "AES-GCM")?;
    let mut tag = [0; 16]; tag.copy_from_slice(t.as_ref()); Ok((b, tag))
}

// --- kody 2FA (TOTP, RFC 6238 – jak Google Authenticator): klucz Base32 albo adres otpauth:// ---
fn unquote_plus(s: &str) -> String {
    let b = s.as_bytes(); let (mut o, mut i) = (vec![], 0);
    while i < b.len() {
        let h = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten().filter(|h| h.iter().all(u8::is_ascii_hexdigit)).and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        if let Some(h) = h { o.push(h); i += 3; } else { o.push(if b[i] == b'+' { b' ' } else { b[i] }); i += 1; }
    }
    String::from_utf8_lossy(&o).into_owned()
}
fn b32decode(s: &str) -> Option<Vec<u8>> {
    let core = s.trim_end_matches('='); let pads = s.len().next_multiple_of(8) - core.len(); if ![0, 1, 3, 4, 6].contains(&pads) { return None; }
    let (mut o, mut acc, mut bits) = (vec![], 0u32, 0);
    for c in core.bytes() { let v = match c { b'A'..=b'Z' => c - b'A', b'2'..=b'7' => c - b'2' + 26, _ => return None }; acc = acc << 5 | v as u32; bits += 5; if bits >= 8 { bits -= 8; o.push((acc >> bits) as u8); acc &= (1 << bits) - 1; } }
    Some(o)
}
/// (kod, sekundy do zmiany) albo `None` dla niepoprawnego klucza. `now` – czas w sekundach (domyślnie teraz).
pub fn totp_code(secret: &str, now: Option<i64>) -> Option<(String, i64)> {
    let (mut digits, mut period, mut algo) = (6, 30, "sha1".to_owned()); let mut s = secret.trim().to_owned();
    if s.to_lowercase().starts_with("otpauth://") {
        s.retain(|c| !matches!(c, '\t' | '\r' | '\n')); let q = s.split('#').next().and_then(|u| u.split_once('?')).map_or("", |x| x.1).to_owned();
        let get = |k: &str| q.split('&').filter_map(|p| p.split_once('=')).find(|(n, v)| !v.is_empty() && unquote_plus(n) == k).map(|x| unquote_plus(x.1));
        s = get("secret").unwrap_or_default(); if let Some(d) = get("digits") { digits = py_to_int(&d.into())?; }
        if let Some(p) = get("period") { period = py_to_int(&p.into())?; }
        if let Some(a) = get("algorithm") { algo = a.to_lowercase(); }
    }
    let s = s.replace([' ', '-'], "").to_uppercase();
    let alg = match algo.as_str() { "sha1" => hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, "sha256" => hmac::HMAC_SHA256, "sha512" => hmac::HMAC_SHA512, _ => return None };
    if s.is_empty() || !(6..=8).contains(&digits) || period <= 0 { return None; }
    let key = b32decode(&s).filter(|k| k.len() >= 5)?; let t = now.unwrap_or_else(now_i); let step = u64::try_from(t.div_euclid(period)).ok()?;
    let mac = hmac::sign(&hmac::Key::new(alg, &key), &step.to_be_bytes()); let m = mac.as_ref(); let o = (m[m.len() - 1] & 0x0f) as usize;
    let code = (u32::from_be_bytes([m[o], m[o + 1], m[o + 2], m[o + 3]]) & 0x7fff_ffff) % 10u32.pow(digits as u32);
    Some((format!("{code:0w$}", w = digits as usize), period - t.rem_euclid(period)))
}

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn kopia() {
        let v = V::parse(r#"{"a":"ąę😀","b":[1,2.5,null]}"#).unwrap(); let b = backup_encrypt(&v, "hasło kopii").unwrap(); assert!(backup_decrypt(&b, "hasło kopii").unwrap() == v);
        assert!(backup_decrypt(&b, "inne").unwrap_err().starts_with("Złe hasło"));
        for i in [8, 30, 45, b.len() - 1] { let mut c = b.clone(); c[i] ^= 1; assert!(backup_decrypt(&c, "hasło kopii").is_err(), "{i}"); }
        for z in [&b[..], b"", b"LUNABAK1"].iter().map(|x| &x[..x.len().min(71)]) { assert!(backup_decrypt(z, "x").unwrap_err().starts_with("To nie jest")); }
    }
    #[test] fn totp_rfc6238() {
        let k = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"; assert_eq!(totp_code(k, Some(59)), Some(("287082".into(), 1)));
        assert_eq!(totp_code(&format!("otpauth://totp/x?secret={k}&digits=8&period=30"), Some(1111111109)).unwrap().0, "07081804");
        for z in ["", "abc", "0189", "otpauth://totp/x?secret=GEZDGNBVGY3TQOJQ&digits=9"] { assert_eq!(totp_code(z, Some(1)), None, "{z}"); }
    }
    #[test] fn haslo() { for n in [0, 4, 20, 64] { let p = gen_password(n); assert_eq!(p.len(), n.max(4)); assert!(!p.contains(['l', 'I', '0', 'O', '1'])); assert!(p.bytes().any(|c| c.is_ascii_digit()) && p.bytes().any(|c| c.is_ascii_uppercase())); } }
    #[cfg(windows)] #[test] fn system() { let e = dpapi(b"tajne", true).unwrap(); assert_ne!(e, b"tajne"); assert_eq!(dpapi(&e, false).unwrap(), b"tajne"); assert!(dpapi(b"smieci", false).is_err()); assert_eq!(dpapi(&dpapi(b"", true).unwrap(), false).unwrap(), b""); }
}
