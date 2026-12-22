//! Funkcje Qt z cpp/dodatki.cpp: schemat adresów, przechwytywanie zapytań, pobieranie, podproces.
use luna_core::qt::*;
use std::ffi::CString;
/// Napis C++ ważny tylko w czasie wywołania.
#[repr(C)] pub struct Txt { d: *const u8, n: usize }
impl Txt { pub fn bytes(&self) -> &[u8] { if self.n == 0 { &[] } else { unsafe { std::slice::from_raw_parts(self.d, self.n) } } } pub fn s(&self) -> &str { std::str::from_utf8(self.bytes()).unwrap_or("") } pub fn latin1(&self) -> String { self.bytes().iter().map(|b| *b as char).collect() } }
/// Zapytanie strony (ważne w czasie wywołania). `rt` = `netfilter::RT`.
#[repr(C)] pub struct Request { info: P, pub url: Txt, pub scheme: Txt, pub host: Txt, pub fp_host: Txt, pub initiator: Txt, pub method: Txt, pub rt: i32, worker: i32 }
/// Zapytanie do naszego schematu.
#[repr(C)] pub struct Job { job: P, pub host: Txt, pub path: Txt, pub query: Txt, pub method: Txt }
unsafe extern "C" {
    fn ab_scheme_register(n: *const i8) -> i32; fn ab_url_encoded(u: P) -> P; fn ab_script_world(s: P) -> i64;
    fn ab_intercept(p: P, d: P, f: Cb, r: Dr) -> P; fn ab_block(i: P); fn ab_redirect(i: P, s: *const u8, n: usize);
    fn ab_handler(p: P, d: P, f: Cb, r: Dr) -> P; fn ab_install(p: P, s: *const i8, h: P); fn ab_fail(j: P, missing: i32); fn ab_reply(j: P, m: *const u8, mn: usize, d: *const u8, n: usize);
    fn ab_fetch(nam: P, u: *const i8, e: *const i8, l: *const i8, cap: i64, d: P, f: Cb, r: Dr); fn ab_process(p: P, prog: *const i8, a: *const u8, n: usize, t: i32, d: P, f: Cb, r: Dr) -> P;
}
fn c(s: &str) -> CString { CString::new(s.replace(['\0', '\r', '\n'], "")).unwrap_or_default() }
/// Nagłówek z zapisanego tekstu (latin-1, inne znaki jako „?”).
fn l1(s: &str) -> CString { CString::new(s.chars().filter(|c| !['\0', '\r', '\n'].contains(c)).map(|c| u8::try_from(c as u32).unwrap_or(b'?')).collect::<Vec<_>>()).unwrap_or_default() }
impl Request {
    pub fn info(&self) -> QWebEngineUrlRequestInfo { QWebEngineUrlRequestInfo(self.info) }
    pub fn is_worker(&self) -> bool { self.worker != 0 }
    pub fn block(&self) { unsafe { ab_block(self.info) } }
    pub fn redirect(&self, url: &str) { unsafe { ab_redirect(self.info, url.as_ptr(), url.len()) } }
}
impl Job {
    pub fn fail(&self, missing: bool) { unsafe { ab_fail(self.job, missing as i32) } }
    pub fn reply(&self, mime: &str, body: &[u8]) { unsafe { ab_reply(self.job, mime.as_ptr(), mime.len(), body.as_ptr(), body.len()) } }
}
pub fn scheme_register(name: &str) -> bool { unsafe { ab_scheme_register(c(name).as_ptr() as *const i8) != 0 } }
/// `QUrl.toEncoded()` jako tekst ASCII.
pub fn encoded(u: &QUrl) -> String { if u.is_null() { return String::new(); } String::from_utf8(take_bytes(unsafe { ab_url_encoded(u.0) })).unwrap_or_default() }
/// Ustawia przechwytywanie zapytań profilu; zwraca adres obiektu.
pub fn intercept(p: &QWebEngineProfile, f: impl Fn(&Request) + 'static) -> usize { let (d, f, r) = pack_cb(move |a| f(unsafe { &*(a[0] as *const Request) })); unsafe { ab_intercept(p.0, d, f, r) as usize } }
#[derive(Clone, Copy)] pub struct Handler(P);
pub fn handler(parent: &QObject, f: impl Fn(&Job) + 'static) -> Handler { let (d, f, r) = pack_cb(move |a| f(unsafe { &*(a[0] as *const Job) })); Handler(unsafe { ab_handler(parent.0, d, f, r) }) }
pub fn install(p: &QWebEngineProfile, scheme: &str, h: Handler) { unsafe { ab_install(p.0, c(scheme).as_ptr() as *const i8, h.0) } }
/// Odpowiedź serwera.
pub struct Reply<'a> { pub status: i64, pub https: bool, pub ok: bool, pub data: &'a [u8], pub etag: String, pub modified: String }
pub fn fetch(nam: &QNetworkAccessManager, url: &str, etag: &str, modified: &str, cap: i64, f: impl Fn(Reply) + 'static) {
    let (d, f, r) = pack_cb(move |a| { let t = unsafe { std::slice::from_raw_parts(a[3] as *const Txt, 3) }; f(Reply { status: a[0] as i64, https: a[1] != 0, ok: a[2] != 0, data: t[0].bytes(), etag: t[1].latin1(), modified: t[2].latin1() }) });
    unsafe { ab_fetch(nam.0, c(url).as_ptr() as *const i8, l1(etag).as_ptr() as *const i8, l1(modified).as_ptr() as *const i8, cap, d, f, r) }
}
/// Uruchamia program bez okna konsoli; `f(kod, wyjście)` po zakończeniu (kod -1 = nie wystartował).
pub fn process(parent: &QObject, prog: &str, args: &[String], timeout_ms: i32, f: impl Fn(i64, String) + 'static) {
    let (d, f, r) = pack_cb(move |a| f(a[0] as i64, String::from_utf8_lossy(unsafe { &*(a[1] as *const Txt) }.bytes()).into_owned())); let a = args.join("\0"); unsafe { ab_process(parent.0, c(prog).as_ptr() as *const i8, a.as_ptr(), a.len(), timeout_ms, d, f, r); }
}
/// Świat, w którym działa skrypt.
pub fn script_world(s: &QWebEngineScript) -> i64 { unsafe { ab_script_world(s.0) } }
