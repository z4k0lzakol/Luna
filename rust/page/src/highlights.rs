//! Zakreślenia i notatki na stronach: zapis tekstu z kontekstem (prefiks/sufiks), odtwarzane po powrocie na stronę.
use crate::*;
use luna_base::{data_file, frozen_data, good_highlights, json_dumps, load_json, now, sync_touch, text_bytes, txt, write_file};
use luna_core::*;
use std::cell::RefCell;

thread_local! { static DATA: RefCell<Option<Dict>> = const { RefCell::new(None) }; }
/// Zakreślenia wszystkich stron: {klucz strony: [{id, text, prefix, suffix, color, note, t, title}]}.
pub struct Highlights;
impl Highlights {
    fn key_by(url: &str, clean: fn(&str) -> String) -> String { let u = clean(url); let u = u.split('#').next().unwrap_or(""); if u.ends_with('/') && u.matches('/').count() > 3 { &u[..u.len() - 1] } else { u }.to_owned() }
    pub fn key(url: &str) -> String { Self::key_by(url, clean_url) }
    pub fn data() -> Dict {
        if let Some(d) = DATA.with(|d| d.borrow().clone()) { return d; }
        let d = good_highlights(&load_json(&data_file(".luna_zakreslenia.json"), Dict::new(), true).d()); DATA.with(|x| *x.borrow_mut() = Some(d.clone())); d
    }
    /// `Highlights._data = d` (dane z synchronizacji); zapis osobno.
    pub fn set_data(d: Dict) { let old = DATA.with(|x| x.borrow_mut().replace(d)); drop(old); }
    pub fn save() {
        if frozen_data() { return; }
        let (f, tmp) = (data_file(".luna_zakreslenia.json"), data_file(".luna_zakreslenia.tmp")); let _ = write_file(&f, text_bytes(&json_dumps(&Self::data().into(), None)).as_bytes(), &tmp); sync_touch();
    }
    pub fn for_url(url: &str) -> List {
        let d = Self::data(); let (new, old) = (Self::key(url), Self::key_by(url, clean_url_old));
        if old != new && d.has(&old) { let l: List = d.get(&new).l().iter().collect(); for x in d.pop(&old).l().iter() { l.push(x); } d.set(&new, l); }   // zakreślenia zapisane przed poprawką clean_url
        d.get(&new).l()
    }
    pub fn add(url: &str, item: &Dict, title: &str) { let l = Self::data().setdefault(&Self::key(url), List::new()).l(); item.set("t", now() as i64); item.set("title", title.chars().take(200).collect::<String>()); l.push(item.clone()); Self::save(); }
    pub fn remove(url: &str, id: &str) {
        let (k, d) = (Self::key(url), Self::data()); let l: List = d.get(&k).l().iter().filter(|h| h.get("id") != id).collect();
        if l.is_empty() { d.pop(&k); } else { d.set(&k, l); } Self::save();
    }
    pub fn set_note(url: &str, id: &str, note: &str) { for h in Self::data().get(&Self::key(url)).l().iter() { if h.get("id") == id { h.d().set("note", note); } } Self::save(); }
}
fn dumps(v: impl Into<V>) -> String { json_dumps(&v.into(), None) }
/// Po wczytaniu strony: odtwórz zapisane zakreślenia (dwa podejścia – także dla treści doczytywanej skryptami).
pub fn apply_highlights(view: &WebView) {
    let u = view.url(); let (key, items) = (Highlights::key(&u), Highlights::for_url(&u)); if items.is_empty() { return; }
    let src = js_fmt(txt::HL_APPLY, &[&dumps(items)]);
    for ms in [0, 2500] { let (view, key, src) = (view.clone(), key.clone(), src.clone()); luna_core::qt::single_shot(ms, bind!(view, | | if Highlights::key(&view.url()) == key { safe_js(&view.w, &src); map_fresh(&view); })); }   // w międzyczasie mogła się otworzyć inna strona – prywatne notatki nie mogą na nią trafić
}
/// Zakreśla zaznaczony tekst i zapisuje; `done(true)` – zapisano (w Pythonie wnętrze `Browser.highlight`).
pub fn capture_highlight(view: &WebView, color: &str, note: &str, done: impl Fn(bool) + 'static) {
    let (v, url, color, note) = (view.clone(), view.url(), color.to_owned(), luna_base::strip(note).to_owned());
    safe_js_cb(&view.w, &js_fmt(txt::HL_CAPTURE, &[&js_str(color.as_str()), &js_str(note.as_str())]), bind!(v, |r| {
        let h = r.str().and_then(luna_base::json_loads).and_then(|x| x.dict()).filter(|d| !d.is_empty());
        if let Some(h) = &h { h.set("color", color.as_str()); h.set("note", note.as_str()); Highlights::add(&url, h, &v.w.title()); map_fresh(&v); } done(h.is_some());
    }));
}
/// Zmienia notatkę zakreślenia w danych i na stronie.
pub fn note_highlight(view: &WebView, id: &str, note: &str) {
    let note = luna_base::strip(note); Highlights::set_note(&view.url(), id, note);
    safe_js(&view.w, &js_fmt("document.querySelectorAll('mark[data-lhl=%s]').forEach(function(m){m.title=%s;m.style.cursor=%s})", &[&js_str(id), &js_str(note), &js_str(if note.is_empty() { "auto" } else { "help" })]));
}
/// Usuwa zakreślenie z danych i ze strony.
pub fn remove_highlight(view: &WebView, id: &str) { Highlights::remove(&view.url(), id); safe_js(&view.w, &js_fmt(txt::HL_REMOVE, &[&js_str(id)])); map_fresh(view); }
