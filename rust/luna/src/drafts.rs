//! Ratunek tekstu: przyjmowanie tekstów od stron, propozycja przywrócenia po powrocie na stronę, lista zachowanych.
use crate::prelude::*;
use luna_secure::{Draft, draft_page, drafts};

const TOLD: &str = "draft_told";
/// Po wysłaniu formularza Luna przez tyle sekund sprawdza, czy zamiast odpowiedzi nie przyszedł błąd albo logowanie.
const SENT_WATCH: i64 = 180;
thread_local! { static SAVING: Cell<bool> = const { Cell::new(false) }; }
fn save_soon() { if !SAVING.with(|s| s.replace(true)) { single_shot(2500, || { SAVING.with(|s| s.set(false)); drafts().flush(); }); } }
fn now_i() -> i64 { now() as i64 }
/// Początek tekstu do pokazania w jednej linii.
fn head(t: &str, n: usize) -> String { let one = split_ws(t).join(" "); if one.chars().count() > n { cut(&one, n).trim_end().to_owned() + "…" } else { one } }

impl Browser {
    fn rescues(&self, v: &WebView) -> bool { !self.private && self.feature("text_rescue") && v.exists() && !v.page.w.profile().isOffTheRecord() }
    /// Wiadomość od skryptu strony: tekst się zmienił, zniknął albo został wysłany.
    pub fn on_draft(&self, v: &WebView, d: &Dict) {
        let (url, key) = (QUrl::new_s(&d.get("u").s()).toString(), d.get("key").s());   // ten sam zapis co `v.url()` („%20” i spacja)
        if !self.rescues(v) || !url.starts_with("http") || key.is_empty() { return; } let (s, p) = (drafts(), draft_page(&url));
        match &d.get("k").s()[..] {
            "put" => s.put(Draft { url, key, label: d.get("label").s(), title: cut(&v.w.title(), 120), text: d.get("text").s(), ..Draft::default() }, now_i()),
            "gone" => s.remove(&p, &key), "sent" => s.mark(&p, &key, now_i()), _ => return,
        }
        save_soon();
    }
    /// Strona się wczytała: błąd albo prośba o logowanie zaraz po wysłaniu formularza cofają oznaczenie „wysłany”; potem propozycja przywrócenia.
    pub fn drafts_loaded(&self, v: &WebView, ok: bool) {
        if !self.rescues(v) { return; } set_attr(&v.w, TOLD, Vec::<String>::new()); let host = host_of(&v.url()); let t = now_i();
        let sent: Vec<Draft> = drafts().all(t).into_iter().filter(|d| d.sent > t - SENT_WATCH && host_of(&d.url) == host).collect();
        if !sent.is_empty() {
            if !ok { for d in &sent { drafts().mark(&d.page, &d.key, 0); } save_soon(); }
            else { let heads: Vec<String> = sent.iter().map(|d| cut(&split_ws(&d.text).join(" "), 40)).collect(); let (me, v2) = (self, v.clone()); draft_state(v, &heads, bind!(me, |r| {
                if !(r.get("p").truthy() || r.get("x").truthy()) { return; }   // zwykła odpowiedź strony – tekst dotarł
                for (i, d) in sent.iter().enumerate() { if !r.get("h").at(i as i64).truthy() { drafts().mark(&d.page, &d.key, 0); } } save_soon(); me.offer_drafts(&v2);
            })); }
        }
        if ok { self.offer_drafts(v); }
    }
    /// Pola dorysowywane skryptami pojawiają się później, więc Luna zagląda na stronę kilka razy.
    pub fn offer_drafts(&self, v: &WebView) {
        if !self.rescues(v) { return; } let u = v.url(); if !u.starts_with("http") || drafts().for_page(&u, now_i()).is_empty() { return; }
        for ms in [500, 2500, 7000] { let (v, u) = (v.clone(), u.clone()); self.later(ms, move |b| if v.exists() && v.url() == u && b.web().as_ref() == Some(&v) { b.offer_draft(&v); }); }
    }
    fn offer_draft(&self, v: &WebView) {
        let list = drafts().for_page(&v.url(), now_i()); if list.is_empty() || !self.rescues(v) { return; } let (me, v2) = (self, v.clone());
        draft_state(v, &[], bind!(me, |r| {
            let told = get_attr::<Vec<String>>(&v2.w, TOLD).map(|x| (*x).clone()).unwrap_or_default(); let f = r.get("f"); let id = |d: &Draft| format!("{}|{}", d.key, d.ts);
            let Some(d) = list.iter().find(|d| f.get(&d.key).int() == Some(0) && !told.contains(&id(d))) else { return }; if me.web().as_ref() != Some(&v2) { return; }
            set_attr(&v2.w, TOLD, told.into_iter().chain([id(d)]).collect::<Vec<String>>()); let (a, b, c, w) = (d.clone(), d.clone(), d.clone(), v2.clone()); let n = d.text.chars().count() as i64;
            me.notice().ask_or_queue(&format!("Luna zachowała Twój tekst: „{}” ({n} {}, {}).", head(&d.text, 46), odm(n, "znak", "znaki", "znaków"), ago(now_i() - d.ts)), vec![("Przywróć".into(), me.act_fn(move |m| m.restore_draft(&w, &a)), true),
                ("Kopiuj".into(), Some(Rc::new(move || QGuiApplication::clipboard().setText(&b.text))), false), ("Usuń".into(), Some(Rc::new(move || { drafts().remove(&c.page, &c.key); save_soon(); })), false)], "text");
        }));
    }
    fn restore_draft(&self, v: &WebView, d: &Draft) {
        let (me, t) = (self, d.text.clone()); if !v.exists() || draft_page(&v.url()) != d.page { QGuiApplication::clipboard().setText(&t); return self.notice().info("Strona się zmieniła – tekst jest w schowku (Ctrl+V).", 6000, "text"); }
        v.w.setFocus(); draft_restore(v, &d.key, &d.text, bind!(me, |ok| if ok { me.notice().info("Tekst wrócił na swoje miejsce.", 3000, "text"); } else { QGuiApplication::clipboard().setText(&t); me.notice().info("Nie udało się wpisać tekstu w pole – jest w schowku (Ctrl+V).", 7000, "text"); }));
    }
    /// Zasłania Lunę; gdy blokada nie jest włączona, prowadzi do jej ustawień.
    pub fn lock_now(&self) {
        if lock_luna(false) { return; } self.notice().ask("Blokada Luny nie jest jeszcze włączona. Ustaw PIN, zamek z faz Księżyca albo Windows Hello.", vec![("Ustaw".into(), self.act_fn(|b| b.open_settings("lock")), true), ("Nie teraz".into(), None, false)], "lock");
    }
    pub fn show_drafts(&self) { DraftsDialog::new(&self.br()).exec(); }
}
