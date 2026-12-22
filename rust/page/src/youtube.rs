//! YouTube: autoodtwarzanie, identyfikator filmu i pomijanie fragmentów sponsorowanych (otwarta baza SponsorBlock; zapytanie
//! po 4 znakach skrótu SHA-256 identyfikatora filmu – serwis nie wie, który film oglądasz).
use crate::*;
use luna_base::{Store, json_loads, quote, txt};
use luna_core::{qt::*, *};
use regex::Regex;
use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::LazyLock};
use QWebEngineSettingsE::WebAttribute::PlaybackRequiresUserGesture as GESTURE;

/// YouTube może sam uruchomić film (jak w Chrome, który ma YouTube na liście stron z autoodtwarzaniem) – film otwarty z paska
/// adresu, zakładki albo linku spoza YouTube startuje bez klikania. Na innych stronach Qt nadal wymaga gestu.
pub fn yt_autoplay(page: &QWebEnginePage, u: &QUrl) {
    let h = u.host().to_lowercase(); let on = txt::AUTOPLAY_HOSTS().l().strs().iter().any(|d| h == *d || h.ends_with(&format!(".{d}"))); let s = page.settings();
    // ustawiamy zawsze (także tę samą wartość): Qt przekazuje ustawienia stronie dopiero przy wywołaniu, a wywołanie
    // z samego początku nawigacji, zanim strona jest gotowa, bywa pomijane – drugie (przy zmianie adresu) dociera
    if on || !s.testAttribute(GESTURE) { s.setAttribute(GESTURE, !on); }
}
pub fn youtube_id(q: &QUrl) -> String {
    static ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\p{L}\p{N}_-]{11}$").unwrap()); static P: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/(?:shorts|live|embed)/([\p{L}\p{N}_-]{11})").unwrap());
    let h = q.host().to_lowercase();
    let v = if h.ends_with("youtu.be") { q.path().trim_matches('/').chars().take(11).collect() }
        else if h.ends_with("youtube.com") { parse_qsl(&q.query(), false).into_iter().find(|x| x.0 == "v").map(|x| x.1).unwrap_or_else(|| P.captures(&q.path()).map(|c| c[1].to_owned()).unwrap_or_default()) }
        else { return String::new() };
    if ID.is_match(&v) { v } else { String::new() }
}
/// Fragment do pominięcia: (początek, koniec, rodzaj).
pub type Segment = (f64, f64, String);
thread_local! { static CACHE: RefCell<HashMap<String, Rc<Vec<Segment>>>> = RefCell::default(); }
pub struct SponsorBlock;
impl SponsorBlock {
    pub fn segments(store: &Store, vid: &str, cb: impl Fn(Rc<Vec<Segment>>) + 'static) {
        if let Some(s) = CACHE.with(|c| c.borrow().get(vid).cloned()) { cb(s); return; }
        let pre: String = ring::digest::digest(&ring::digest::SHA256, vid.as_bytes()).as_ref()[..2].iter().map(|b| format!("{b:02x}")).collect();
        let cats = quote(&js_str(txt::SB_CATS().d().keys()), ""); let vid = vid.to_owned();
        store.http_ex(&service_url(format!("https://sponsor.ajay.app/api/skipSegments/{pre}?categories={cats}&actionTypes=%5B%22skip%22%5D")), &[], 10000, true, move |r| {
            let mut s = vec![]; if r.status == Some(200) && let Some(j) = std::str::from_utf8(&r.data).ok().and_then(json_loads) { parse(&j, &vid, &mut s); }
            s.sort_by(|a: &Segment, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then_with(|| a.2.cmp(&b.2)));
            let s = Rc::new(s); CACHE.with(|c| c.borrow_mut().insert(vid.clone(), s.clone())); cb(s);
        });
    }
}
/// Zły wpis kończy czytanie (jak wyjątek w Pythonie), wcześniejsze fragmenty zostają.
fn parse(j: &V, vid: &str, out: &mut Vec<Segment>) -> Option<()> {
    let cats = txt::SB_CATS().d();
    for v in j.list()?.iter() {
        let v = v.dict()?; if v.get("videoID") != vid { continue; }
        for s in (if v.has("segments") { v.get("segments").list()? } else { List::new() }).iter() {
            let s = s.dict()?; let (a, b) = if s.has("segment") { let g = s.get("segment").list()?; if g.len() < 2 { return None; } (g.at(0), g.at(1)) } else { (0.into(), 0.into()) };
            if s.has("actionType") && s.get("actionType") != "skip" { continue; }
            let c = s.get("category").s(); if c.is_empty() || !cats.has(&c) { continue; }
            let (a, b) = (a.num()?, b.num()?); if b > a { out.push((a, b, c)); }
        }
    }
    Some(())
}
/// Zmiana adresu widoku (`Browser.on_view_url` bez sprawdzania przełącznika funkcji): fragmenty dla filmu z YouTube trafiają na
/// stronę. `reinject`: po wczytaniu strony od nowa.
pub fn sponsor_url(store: &Store, view: &WebView, u: &QUrl, reinject: bool) {
    let vid = youtube_id(u); if vid.is_empty() || (*view.sb_vid.borrow() == vid && !reinject) { return; }
    *view.sb_vid.borrow_mut() = vid.clone(); let view = view.clone(); let v = vid.clone();
    SponsorBlock::segments(store, &vid, bind!(view, |s| if *view.sb_vid.borrow() == v {
        let l: List = s.iter().map(|x| V::from([V::Num(x.0), V::Num(x.1), x.2.as_str().into()].into_iter().collect::<List>())).collect();
        safe_js(&view.w, &js_fmt(txt::SB_JS, &[&js_str(l), &js_str(v.as_str()), &js_str(PW_KEY.as_str())]));
    }));
}
