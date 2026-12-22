//! Wypełnianie pól na stronie: hasła, kody 2FA, karty, adresy, formularze, wygenerowane hasło, alias; prędkość filmów, ukrywanie elementów, przewijanie.
use crate::*;
use luna_base::{json_dumps, json_loads, txt};
use luna_core::{qt::*, *};
use luna_secure::{address_values, field, totp_code, vault};

/// Wpisuje login i hasło (`Browser.fill`). Jedno przejście: nazwa użytkownika z napisem „%P%” nie może zepsuć skryptu.
/// Pochodzenie strony sprawdza wołający – albo `fill_login_at`.
pub fn fill_login(view: &WebView, user: &str, pw: &str) {
    let (mut o, mut r) = (String::new(), txt::FILL_JS);
    while let Some(i) = r.find('%') { o.push_str(&r[..i]); r = &r[i..]; if let Some(t) = r.strip_prefix("%U%") { o.push_str(&js_str(user)); r = t; } else if let Some(t) = r.strip_prefix("%P%") { o.push_str(&js_str(pw)); r = t; } else { o.push('%'); r = &r[1..]; } }
    o.push_str(r); safe_js(&view.w, &o);
}
/// Jak `fill_login`, ale tylko gdy na karcie nadal jest strona o tym pochodzeniu (sprawdzane tuż przed wpisaniem).
pub fn fill_login_at(view: &WebView, origin: &str, user: &str, pw: &str) -> bool { let ok = origin_of(&view.url()) == origin; if ok { fill_login(view, user, pw); } ok }
/// Wynik `fill_totp`.
#[derive(Clone, Debug, PartialEq)]
pub enum Totp {
    /// Karta przeszła na inną stronę – nic nie wpisano.
    Moved,
    /// Niepoprawny klucz – nic nie wpisano.
    BadKey,
    /// Kod przekazany stronie; ten sam kod trzeba skopiować do schowka (`copy_secret`).
    Sent(String),
}
/// Wpisuje bieżący kod 2FA w pole kodu na stronie. origin: strona, dla której zadano pytanie ("" – bez sprawdzania); gdy karta
/// w międzyczasie przeszła gdzie indziej, kod nie zostaje wpisany. `done(true)` – pole było i zostało wypełnione.
pub fn fill_totp(view: &WebView, secret: &str, origin: &str, done: impl Fn(bool) + 'static) -> Totp {
    if !origin.is_empty() && origin_of(&view.url()) != origin { return Totp::Moved; }
    let Some((c, _)) = totp_code(secret, None) else { return Totp::BadKey }; safe_js_cb(&view.w, &js_fmt(txt::OTP_FILL_JS, &[&js_str(c.as_str()), "true"]), move |n| done(n.truthy())); Totp::Sent(c)
}
/// Ile pól kodu 2FA jest na stronie.
pub fn otp_fields(view: &WebView, cb: impl Fn(i64) + 'static) { safe_js_cb(&view.w, &js_fmt(txt::OTP_FILL_JS, &["\"\"", "false"]), move |n| cb(n.i())); }
/// Wpisuje wygenerowane hasło (i jego powtórzenie).
pub fn fill_generated(view: &WebView, pw: &str) { safe_js(&view.w, &txt::GEN_FILL_JS.replace("%P%", &js_str(pw))); }
/// Wstawia adres e-mail (alias).
pub fn fill_email(view: &WebView, addr: &str) { safe_js(&view.w, &txt::EMAIL_FILL_JS.replace("%V%", &js_str(addr))); }

/// Adresy z sejfu haseł (dane zaszyfrowane); pusta lista, gdy sejf niedostępny.
pub fn addresses() -> List { vault().filter(|v| v.available()).map(|v| v.addresses()).unwrap_or_default() }
/// Wypełnia formularz adresu; cb dostaje {"filled": n, "address": bool, "kinds": […]}.
pub fn fill_address(view: &WebView, a: &Dict, cb: impl Fn(V) + 'static) { address(view, &json_dumps(&address_values(a).into(), None), "true", cb); }
/// Sprawdza, czy strona ma formularz adresu (bez wypełniania).
pub fn probe_address(view: &WebView, cb: impl Fn(V) + 'static) { address(view, "{}", "false", cb); }
fn address(view: &WebView, a: &str, fill: &str, cb: impl Fn(V) + 'static) { safe_js_cb(&view.w, &js_fmt(txt::ADDR_JS, &[a, fill]), move |r| cb(r.str().and_then(json_loads).unwrap_or_default())); }

/// Wypełnia kartę na stronie i w ramce płatności, w której użytkownik wszedł w pole karty (inne ramki odmawiają same –
/// sprawdza to skrypt). Kod CVC użytkownik wpisuje sam.
pub fn fill_card(view: &WebView, c: &Dict) {
    if !view.exists() { return; }
    let d = Dict::new(); for k in ["number", "month", "year", "name"] { d.set(k, field(c, k)); } let src = js_fmt(txt::CARD_FILL_JS, &[&json_dumps(&d.into(), None)]);
    for f in frames(&view.w.page()) { f.runJavaScript_s_i(&src, APP_WORLD); }
}
/// Wypełnia puste pola formularza zapisanymi danymi (`{"fields": [{n, l, v}]}`).
pub fn fill_form(view: &WebView, f: &Dict) { safe_js(&view.w, &js_fmt(txt::FORM_FILL_JS, &[&json_dumps(&f.get("fields").l().into(), None)])); }

/// Prędkość filmów i dźwięku na stronie.
pub fn set_speed(view: &WebView, rate: f64) { safe_js(&view.w, &js_fmt(txt::SPEED_JS, &[&V::Num(rate).text()])); }
/// „Ukryj ten element”: wskazuje i podświetla element pod punktem widoku (None – ostatni wskazany), `up` – o ile poziomów wyżej.
/// cb: {"sel": selektor, "w", "h", "n": pasujących} albo Null.
pub fn pick_element(view: &WebView, at: Option<(i64, i64)>, up: i64, cb: impl Fn(V) + 'static) {
    let z = Some(view.w.zoomFactor()).filter(|z| *z != 0.0).unwrap_or(1.0); let a = at.map_or("null,null".into(), |(x, y)| format!("{:.1},{:.1}", x as f64 / z, y as f64 / z));
    safe_js_cb(&view.w, &js_fmt(txt::PICK_JS, &[&a, &up.to_string()]), move |r| cb(r.str().and_then(json_loads).filter(|d| d.get("sel").truthy()).unwrap_or_default()));
}
pub fn pick_cancel(view: &WebView) { safe_js(&view.w, txt::PICK_CANCEL_JS); }
pub fn pick_hide(view: &WebView, sel: &str) { safe_js(&view.w, &js_fmt(txt::PICK_HIDE_JS, &[&js_str(sel)])); }
/// Wspólne przewijanie: włącza albo wyłącza zgłaszanie położenia przez stronę.
pub fn scroll_sync(view: &QWebEngineView, on: bool) { if on { safe_js(view, &txt::SCROLL_SYNC_JS.replace("%K%", &js_str(PW_KEY.as_str()))) } else { safe_js(view, txt::SCROLL_SYNC_OFF_JS) } }
/// Ustawia położenie strony (0…1 wysokości).
pub fn scroll_set(view: &QWebEngineView, r: f64) { safe_js(view, &format!("window.__lunaSS && window.__lunaSS.set({r:.5});")); }
