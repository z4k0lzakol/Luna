//! Narzędzia LunaAI: karty, strony, formularze, zakładki, historia i podstawowe ustawienia. Działają tylko po włączeniu
//! „Pozwól LunaAI zarządzać przeglądarką” i nigdy w oknie prywatnym. Haseł, kart płatniczych, sejfu i kluczy nie da się tędy odczytać ani wpisać.
//! Luna pyta przed zamknięciem kilku kart, wypełnieniem formularza, a po przeczytaniu cudzej treści także przed otwarciem nieznanego adresu,
//! dodaniem go do zakładek i zmianą ustawień – strona mogłaby próbować wydać modelowi polecenie.
use crate::prelude::*;
use luna_secure::talk::{Call, Tool};
use luna_tabs::{Ctx, Done, Seen};
use serde_json::{Value as J, json};

/// Tyle znaków strony naraz; dalszy ciąg przez „start”.
const PART: usize = 14_000;
/// Ustawienia, które LunaAI może zmienić: wygląd i wygoda. Prywatność, hasła, blokady i aktualizacje zostają w rękach użytkownika.
const MAY_SET: &[&str] = &["dark_pages", "night_light", "calm", "vertical_tabs", "workspaces", "left", "right", "everywhere", "sidebars_start_hidden", "tab_preview", "link_peek", "tab_drag_split", "sleep_tabs", "battery_saver", "restore_tabs", "instant_back",
    "suggest_inline", "app_keywords", "animations", "window_animations", "ui_sounds", "page_map", "mixer", "shelf", "board", "trail", "later_tabs", "page_notes", "focus_pomodoro", "translate_offer", "sponsorblock", "spellcheck"];
/// Pola formularza; tablica zostaje w osobnym świecie skryptów Luny, strona jej nie widzi.
const FORM_READ: &str = r#"(function(){var BAD=/passw|has[lł]|card|kart[ayę]|cc-|ccnum|cvc|cvv|csc|iban|nr.?(konta|rachunku)|numer.?(konta|rachunku|dowodu)|account.?n|routing|otp|one-time|jednoraz|kod.?(sms|weryf|autor)|verif|captcha|pesel|\bpin\b|pass?port|paszport|\bssn\b/;
function lab(i){var t='';var w=function(l){l=l.cloneNode(true);l.querySelectorAll('select,textarea,option,script,style').forEach(function(x){x.remove()});return l.textContent};if(i.labels&&i.labels.length)t=w(i.labels[0]);if(!t)t=i.getAttribute('aria-label')||i.placeholder||'';return (t||i.name||i.id||'').trim().replace(/\s+/g,' ').slice(0,90)}
var A=[],o=[];document.querySelectorAll('input,textarea,select').forEach(function(i){var ty=(i.tagName==='INPUT'?(i.type||'text'):i.tagName.toLowerCase()).toLowerCase(),r=i.getBoundingClientRect();
if(/^(hidden|password|file|submit|button|reset|image|range|color)$/.test(ty)||i.disabled||i.readOnly||r.width<2||r.height<2||o.length>=80)return;
if(BAD.test(((i.getAttribute('autocomplete')||'')+' '+(i.name||'')+' '+(i.id||'')+' '+(i.placeholder||'')+' '+lab(i)).toLowerCase()))return;
var x={field:A.length,label:lab(i),type:ty};if(i.required)x.required=true;if(ty==='select')x.options=[].slice.call(i.options,0,40).map(function(p){return p.text.trim()});else if(ty==='checkbox'||ty==='radio')x.checked=i.checked;else x.empty=!i.value;A.push(i);o.push(x)});
window.__lunaAiForm=A;return JSON.stringify({url:location.href,fields:o})})()"#;
const FORM_WRITE: &str = r#"(function(F,U){var A=window.__lunaAiForm||[],n=0,bad=[];if(location.href!==U)return JSON.stringify({n:0,bad:['strona się zmieniła']});
F.forEach(function(f){var i=A[f.field],v=String(f.value);if(!i||!i.isConnected||i.type==='password'||i.disabled||i.readOnly){bad.push(f.field);return}
if(i.type==='checkbox'||i.type==='radio'){var w=/^(1|true|tak|yes|on)$/i.test(v);if(i.checked!==w)i.click();n++;return}
if(i.tagName==='SELECT'){var o=[].slice.call(i.options),l=v.trim().toLowerCase(),h=o.filter(function(p){return p.text.trim().toLowerCase()===l||p.value.toLowerCase()===l})[0]||o.filter(function(p){return l&&p.text.toLowerCase().indexOf(l)>=0})[0];if(!h){bad.push(f.field);return}i.value=h.value}
else Object.getOwnPropertyDescriptor((i.tagName==='TEXTAREA'?HTMLTextAreaElement:HTMLInputElement).prototype,'value').set.call(i,v);
i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));if(i.type!=='select-one'&&i.value!==v){bad.push(f.field);return}n++});return JSON.stringify({n:n,bad:bad})})(%s,%s)"#;
const FIND: &str = r#"(function(q){var t=document.body?document.body.innerText:'',l=t.toLowerCase(),k=q.toLowerCase(),o=[],n=0,i=-1;while(k&&(i=l.indexOf(k,i+1))>=0){n++;if(o.length<12)o.push(t.slice(Math.max(0,i-100),i+k.length+160).replace(/\s+/g,' ').trim())}return JSON.stringify({count:n,fragments:o})})(%s)"#;
const TEXT: &str = r#"(function(a,n){var m=document.querySelector('article')||document.querySelector('main,[role=main]')||document.body,t=(m&&m.innerText||'').replace(/\n{3,}/g,'\n\n').trim();if(t.length<400&&document.body)t=document.body.innerText.replace(/\n{3,}/g,'\n\n').trim();
return JSON.stringify({title:document.title,url:location.href,length:t.length,text:t.slice(a,a+n)})})(%s,%s)"#;

fn obj(props: J, need: &[&str]) -> J { json!({"type": "object", "properties": props, "required": need, "additionalProperties": false}) }
fn web_url(s: &str) -> Option<QUrl> { let s = s.trim(); let s = if s.contains("://") { s.to_owned() } else { format!("https://{s}") }; let u = QUrl::new_s(&s); (["http", "https"].contains(&&u.scheme()[..]) && !u.host().is_empty() && !s.contains(|c: char| c.is_whitespace() || c == '\\') && !u.toString().split('/').nth(2).unwrap_or("@").contains('@')).then_some(u) }
fn plain(u: &str) -> &str { u.trim_end_matches('/') }
fn names(v: &[Tab]) -> String { let n = v.len(); let l: Vec<String> = v.iter().take(12).map(|t| format!("•  {}", if t.on_home() { "Ekran główny".into() } else { cut(&t.title_text(), 60) })).collect(); l.join("\n") + &if n > 12 { format!("\n…i jeszcze {}", n - 12) } else { String::new() } }
fn ok(line: String, icon: &'static str, out: impl Into<String>) -> Done { Done { out: out.into(), line, icon, ..Done::default() } }
fn bad(out: impl Into<String>) -> Done { Done { out: out.into(), bad: true, ..Done::default() } }
fn seen(mut d: Done, s: Seen) -> Done { d.seen = s; d }
fn refused(line: &str) -> Done { Done { out: "Użytkownik nie wyraził zgody. Nie próbuj tego inną drogą.".into(), bad: true, line: format!("Bez zgody: {line}"), icon: "close", ..Done::default() } }
/// Karta, karty, kart – przy liczbie.
fn tabs_word(n: usize) -> &'static str { match (n, n % 10, n % 100) { (1, ..) => "kartę", (_, 2..=4, x) if !(12..=14).contains(&x) => "karty", _ => "kart" } }

/// Opis narzędzi dla modelu.
pub fn tools() -> Vec<Tool> {
    let t = |name, about, params| Tool { name, about, params }; let id = || json!({"type": "integer", "description": "Numer karty z list_tabs"}); let f = txt::FEATURES(); let set: Vec<String> = MAY_SET.iter().map(|k| format!("{k} – {}", f.get(k).at(0).s())).collect();
    let mut keys: Vec<J> = MAY_SET.iter().map(|k| json!(k)).collect(); keys.push(json!("search_engine")); let eng = txt::ENGINES().d().keys().join(", ");
    thread_local! { static ABOUT: OnceCell<&'static str> = const { OnceCell::new() }; } let about = ABOUT.with(|a| *a.get_or_init(|| Box::leak(format!("Zmienia ustawienie Luny, o które prosi użytkownik. Wartość: on albo off; dla search_engine nazwa wyszukiwarki ({eng}). Ustawienia: {}.", set.join("; ")).into_boxed_str())));
    vec![
        t("list_tabs", "Lista otwartych kart: numer, tytuł, adres, grupa, która jest aktywna.", obj(json!({}), &[])),
        t("open_tab", "Otwiera adres w nowej karcie.", obj(json!({"url": {"type": "string"}, "background": {"type": "boolean", "description": "true – karta w tle, bez przełączania"}}), &["url"])),
        t("go_to", "Otwiera adres w bieżącej karcie.", obj(json!({"url": {"type": "string"}}), &["url"])),
        t("search_web", "Otwiera w nowej karcie wyniki wyszukiwarki użytkownika. Wyniki przeczytasz przez read_page.", obj(json!({"query": {"type": "string"}}), &["query"])),
        t("switch_tab", "Przełącza na wskazaną kartę.", obj(json!({"tab_id": id()}), &["tab_id"])),
        t("close_tabs", "Zamyka wskazane karty. Można je potem przywrócić skrótem Ctrl+Shift+T.", obj(json!({"tab_ids": {"type": "array", "items": {"type": "integer"}}}), &["tab_ids"])),
        t("group_tabs", "Wkłada karty do grupy o podanej nazwie; pusta nazwa wyjmuje je z grupy.", obj(json!({"tab_ids": {"type": "array", "items": {"type": "integer"}}, "group": {"type": "string"}}), &["tab_ids", "group"])),
        t("read_page", "Czyta tekst strony z bieżącej albo wskazanej karty. Długą stronę czytaj częściami: start to numer znaku.", obj(json!({"tab_id": id(), "start": {"type": "integer"}}), &[])),
        t("find_on_page", "Szuka słów na otwartej stronie i zwraca fragmenty z trafieniami.", obj(json!({"text": {"type": "string"}, "tab_id": id()}), &["text"])),
        t("read_form", "Pola formularza na bieżącej stronie. Haseł, kart i kodów tu nie ma i nie wolno o nie prosić.", obj(json!({}), &[])),
        t("fill_form", "Wpisuje wartości w pola z read_form. Luna najpierw pokazuje je użytkownikowi. Formularza nie wysyła – robi to użytkownik.", obj(json!({"fields": {"type": "array", "items": {"type": "object", "properties": {"field": {"type": "integer"}, "value": {"type": "string"}}, "required": ["field", "value"]}}}), &["fields"])),
        t("add_bookmark", "Dodaje do zakładek bieżącą stronę albo podany adres.", obj(json!({"url": {"type": "string"}, "title": {"type": "string"}}), &[])),
        t("search_bookmarks", "Szuka w zakładkach po tytule i adresie.", obj(json!({"query": {"type": "string"}}), &["query"])),
        t("search_history", "Szuka w historii po tytule i adresie; najnowsze pierwsze.", obj(json!({"query": {"type": "string"}, "days": {"type": "integer", "description": "Tylko tyle ostatnich dni"}}), &["query"])),
        t("get_settings", "Obecny stan ustawień, które można zmienić.", obj(json!({}), &[])),
        t("change_setting", about, obj(json!({"name": {"type": "string", "enum": keys}, "value": {"type": "string"}}), &["name", "value"])),
    ]
}

/// Szukanie po słowach: każde musi wystąpić w tytule albo adresie, bez względu na wielkość liter i polskie znaki.
fn matches(q: &Query, name: &str, url: &str) -> bool { q.hits(&luna_base::fold(&format!("{name} {url}"))) }

impl Browser {
    fn ai_id(t: &Tab) -> i64 { serial(t.w.0) as i64 }
    fn ai_tab(&self, a: &J) -> Result<Tab, String> { match a["tab_id"].as_i64() { None => self.cur().ok_or("Brak otwartej karty.".into()), Some(n) => self.tabs().into_iter().find(|t| Self::ai_id(t) == n).ok_or(format!("Nie ma karty {n}. Użyj list_tabs.")) } }
    fn ai_tabs(&self, a: &J) -> Vec<Tab> { let l: Vec<i64> = a["tab_ids"].as_array().map(|v| v.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_default(); self.tabs().into_iter().filter(|t| l.contains(&Self::ai_id(t))).collect() }
    /// Adres, którego nie mogła podsunąć strona: podany przez użytkownika, z kart, zakładek, kafelków albo historii.
    fn ai_known(&self, u: &QUrl, said: &str) -> bool {
        let s = u.toString(); let host = host_of(&s).to_lowercase(); let said = said.to_lowercase(); let bare = s.to_lowercase(); let bare = bare.split_once("://").map_or(&bare[..], |x| x.1); if said.contains(plain(bare.strip_prefix("www.").unwrap_or(bare))) { return true; }
        let mut all: Vec<String> = self.tabs().iter().map(|t| t.page_url()).collect(); all.extend(self.store.history().iter().chain(self.store.items().iter()).chain(Bookmarks::items().iter()).map(|x| x.get("url").s())); if all.iter().any(|x| plain(x) == plain(&s)) { return true; }
        u.query().is_empty() && u.fragment().is_empty() && u.path().trim_matches('/').is_empty() && (said.contains(&host) || all.iter().any(|x| host_of(x).to_lowercase() == host))   // sama strona główna znanej witryny
    }
    fn ai_open(&self, u: &QUrl, how: i64) {
        let s = u.toString(); match how { 0 => self.open_url_new_tab(&s, ""), 1 => { self.new_tab(NewTab { title: host_of(&s), lazy_url: s, activate: false, ..NewTab::default() }); } _ => match self.cur() { Some(t) => t.go(&s), None => self.open_url_new_tab(&s, "") } }
    }
    /// Skrypt na stronie karty; czeka, aż strona się wczyta (najwyżej 12 s).
    fn ai_js(&self, t: &Tab, js: String, tries: i64, f: Rc<dyn Fn(Option<J>)>) {
        if t.on_home() && t.pending.borrow().is_empty() { return f(None); } if t.asleep.get() || !t.pending.borrow().is_empty() { t.wake(); } let v = t.main().filter(|v| v.exists());
        let busy = v.as_ref().is_none_or(|v| luna_tabs::page_loading(&v.page.w)); if busy && tries < 60 { let t = t.weak(); return self.later(200, move |b| match t.up().filter(|t| b.has(t)) { Some(t) => b.ai_js(&t, js.clone(), tries + 1, f.clone()), None => f(None) }); }
        let Some(v) = v.filter(|v| ["http", "https", "file"].contains(&&v.w.url().scheme()[..])) else { return f(None) }; let one = Cell::new(false); safe_js_cb(&v.w, &js, move |r| if !one.replace(true) { f(r.str().and_then(|s| serde_json::from_str(s).ok())) });
    }
    pub fn ai_tools(&self) -> Vec<Tool> { if self.private { vec![] } else { tools() } }
    pub fn ai_run(&self, call: &Call, c: Ctx) {
        if self.private { return (c.done)(bad("Narzędzia nie działają w oknie prywatnym.")); } let (a, done, me) = (&call.args, c.done.clone(), self); let s = |k: &str| a[k].as_str().unwrap_or("").trim().to_owned();
        // zgoda → działanie; bez zgody model dostaje odmowę
        let ask = |need: bool, q: String, yes: &str, short: String, act: Rc<dyn Fn(&Browser) -> Done>| { let d = done.clone(); if !need { return d(act(self)); } (c.ask)(&q, yes, Rc::new(bind!(me, |yes| d(if yes { act(&me) } else { refused(&short) })))); };
        match &call.name[..] {
            "list_tabs" => {
                let cur = self.cur(); let l: Vec<J> = self.tabs().iter().map(|t| { let mut j = json!({"tab_id": Self::ai_id(t), "title": if t.on_home() { "Ekran główny Luny".into() } else { cut(&t.title_text(), 120) }, "url": cut(&t.page_url(), 300)}); if cur.as_ref() == Some(t) { j["active"] = json!(true); } let g = t.group.borrow(); if !g.is_empty() { j["group"] = json!(*g); } if t.pinned.get() { j["pinned"] = json!(true); } let w = t.ws.borrow(); if *w != self.ws() { j["workspace"] = json!(*w); } j }).collect();
                done(seen(ok(format!("Przejrzano karty ({})", l.len()), "tabs", json!(l).to_string()), Seen::Titles))
            }
            "open_tab" | "go_to" => {
                let Some(u) = web_url(&s("url")) else { return done(bad("To nie jest adres strony (http albo https).")) }; let full = u.toString(); let host = host_of(&full); let here = call.name == "go_to"; let back = a["background"].as_bool() == Some(true); let how = if here { 2 } else { back as i64 };
                ask(c.seen > Seen::Nothing && !self.ai_known(&u, &c.said), format!("LunaAI chce otworzyć adres, którego nie ma w Twojej historii:\n{}", cut(&full, 400)), "Otwórz", format!("otwarcie {host}"), Rc::new(move |b| { b.ai_open(&u, how); ok(format!("{}: {host}", if here { "Otwarto" } else if back { "Otwarto w tle" } else { "Otwarto kartę" }), "external", "Otwarto. Treść przeczytasz przez read_page.") }));
            }
            "search_web" => { let q = s("query"); if q.is_empty() { return done(bad("Puste zapytanie.")); } let u = QUrl::new_s(&search_url(&String::from_utf8_lossy(&QUrl::toPercentEncoding(&q)))); let short = cut(&q, 80);
                ask(c.seen == Seen::Pages, format!("LunaAI chce wyszukać w {}:\n„{}”", current_engine(), cut(&q, 300)), "Szukaj", format!("wyszukanie „{short}”"), Rc::new(move |b| { b.ai_open(&u, 0); ok(format!("Wyszukano „{short}”"), "search", "Otwarto wyniki w nowej karcie. Przeczytasz je przez read_page.") })); }
            "switch_tab" => done(match self.ai_tab(a) { Ok(t) => { self.activate(&t); ok(format!("Przełączono na „{}”", cut(&t.title_text(), 60)), "tabs", "Przełączono.") } Err(e) => bad(e) }),
            "close_tabs" => {
                let v = self.ai_tabs(a); if v.is_empty() { return done(bad("Nie ma takich kart. Użyj list_tabs.")); } let n = v.len(); let pin = v.iter().any(|t| t.pinned.get()); let one = cut(&v[0].title_text(), 60); let w: Vec<_> = v.iter().map(|t| t.weak()).collect();
                ask(n > 1 || pin || c.before > 0, format!("Zamknąć {n} {}?\n{}", tabs_word(n), names(&v)), "Zamknij", if n == 1 { format!("zamknięcie „{one}”") } else { format!("zamknięcie {n} kart") }, Rc::new(move |b| {
                    let v: Vec<Tab> = w.iter().filter_map(|t| t.up()).filter(|t| b.has(t)).collect(); if v.len() as i64 >= b.bar().count() { b.new_tab_here(); } let k = v.len(); for t in v { b.close_tab(&t, true); } ok(if k == 1 { format!("Zamknięto „{one}”") } else { format!("Zamknięto {k} {}", tabs_word(k)) }, "close", format!("Zamknięto kart: {k}. Przywrócenie: Ctrl+Shift+T."))
                }));
            }
            "group_tabs" => { let v = self.ai_tabs(a); let g = cut(&s("group"), 40); if v.is_empty() { return done(bad("Nie ma takich kart. Użyj list_tabs.")); } for t in &v { self.put_group(t, &g); } done(ok(if g.is_empty() { format!("Wyjęto z grupy {} {}", v.len(), tabs_word(v.len())) } else { format!("Grupa „{g}”: {} {}", v.len(), tabs_word(v.len())) }, "folder", "Gotowe.")) }
            "read_page" => { let t = match self.ai_tab(a) { Ok(t) => t, Err(e) => return done(bad(e)) }; let from = a["start"].as_i64().unwrap_or(0).max(0) as usize;
                self.ai_js(&t, js_fmt(TEXT, &[&from.to_string(), &PART.to_string()]), 0, Rc::new(move |r| done(match r { Some(j) => { let (u, n) = (j["url"].as_str().unwrap_or("").to_owned(), j["length"].as_i64().unwrap_or(0) as usize); let mut j = j; if from + PART < n { j["next_start"] = json!(from + PART); } seen(ok(format!("Przeczytano stronę {}", host_of(&u)), "book", j.to_string()), Seen::Pages) } None => bad("W tej karcie nie ma strony do przeczytania.") }))); }
            "find_on_page" => { let t = match self.ai_tab(a) { Ok(t) => t, Err(e) => return done(bad(e)) }; let q = cut(&s("text"), 200); if q.is_empty() { return done(bad("Podaj szukany tekst.")); } let cur = self.is_cur(&t); let (w, q2) = (t.weak(), q.clone());
                self.ai_js(&t, js_fmt(FIND, &[&json!(q).to_string()]), 0, Rc::new(move |r| done(match r { Some(j) => { let n = j["count"].as_i64().unwrap_or(0); if n > 0 && cur && let Some(v) = w.up().and_then(|t| t.main()) { v.page.w.find(&q2, 0, |_, _| {}); } seen(ok(format!("Szukano „{}”: {}", cut(&q2, 40), if n == 0 { "brak wyników".into() } else { format!("trafień {n}") }), "search", j.to_string()), Seen::Pages) } None => bad("W tej karcie nie ma strony do przeszukania.") }))); }
            "read_form" => { let Some(t) = self.cur() else { return done(bad("Brak otwartej karty.")) }; self.ai_js(&t, FORM_READ.into(), 0, Rc::new(move |r| done(match r { Some(j) => { let n = j["fields"].as_array().map_or(0, |f| f.len()); seen(ok(format!("Sprawdzono formularz (pól: {n})"), "edit", if n == 0 { "Na stronie nie ma pól, które można wypełnić.".to_owned() } else { j["fields"].to_string() }), Seen::Pages) } None => bad("W tej karcie nie ma strony.") }))); }
            "fill_form" => {
                let Some(t) = self.cur() else { return done(bad("Brak otwartej karty.")) }; let want: Vec<(i64, String)> = a["fields"].as_array().map(|v| v.iter().filter_map(|x| { let v = &x["value"]; Some((x["field"].as_i64()?, v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()))) }).take(80).collect()).unwrap_or_default(); if want.is_empty() { return done(bad("Brak pól do wypełnienia.")); }
                // pola czytane jeszcze raz: użytkownik widzi prawdziwe nazwy, a zgoda dotyczy dokładnie tej strony
                let (w, askf) = (t.weak(), c.ask.clone()); self.ai_js(&t, FORM_READ.into(), 0, Rc::new(bind!(me, |r| {
                    let Some(j) = r else { return done(bad("W tej karcie nie ma strony.")) }; let f = j["fields"].as_array().cloned().unwrap_or_default(); let url = j["url"].as_str().unwrap_or("").to_owned(); let good: Vec<(i64, String, String)> = want.iter().filter_map(|(n, v)| { let x = f.iter().find(|x| x["field"].as_i64() == Some(*n))?; Some((*n, x["label"].as_str().unwrap_or("").to_owned(), v.clone())) }).collect();
                    if good.is_empty() { return done(bad("Tych pól nie ma na stronie. Użyj read_form.")); } let list: Vec<String> = good.iter().map(|(_, l, v)| format!("•  {}: {}", if l.is_empty() { "pole bez nazwy" } else { l }, cut(v, 120))).collect(); let host = host_of(&url);
                    let args = json!(good.iter().map(|(n, _, v)| json!({"field": n, "value": v})).collect::<Vec<_>>()).to_string(); let (d, w, me2) = (done.clone(), w.clone(), me.weak());
                    askf(&format!("Wypełnić formularz na {host}?\n{}\n\nLuna go nie wyśle – zrobisz to samodzielnie.", list.join("\n")), "Wypełnij", Rc::new(move |yes| {
                        if !yes { return d(refused("wypełnienie formularza")); } let (Some(b), Some(t)) = (me2.up(), w.up()) else { return d(bad("Karta została zamknięta.")) }; let d = d.clone();
                        b.ai_js(&t, js_fmt(FORM_WRITE, &[&args, &json!(url).to_string()]), 0, Rc::new(move |r| d(match r { Some(j) => { let n = j["n"].as_i64().unwrap_or(0); Done { out: format!("Wypełnione pola: {n}. Nie udało się: {}. Formularz nie został wysłany.", j["bad"]), bad: n == 0, line: format!("Wypełniono pola: {n}"), icon: "edit", seen: Seen::Pages } } None => bad("Strona nie odpowiada.") })));
                    }));
                })));
            }
            "add_bookmark" => {
                let own = s("url").is_empty(); let (u, t) = if own { match self.web() { Some(v) => (v.url(), v.w.title()), None => return done(bad("W bieżącej karcie nie ma strony.")) } } else { (s("url"), s("title")) }; let Some(q) = web_url(&u) else { return done(bad("Tego adresu nie da się zapisać.")) }; let u = q.toString(); let given = s("title"); let t = cut(&if !given.is_empty() { given } else if t.is_empty() { host_of(&u) } else { t }, 120);
                if Bookmarks::has(&u) { return done(ok(format!("„{t}” jest już w zakładkach"), "bookmark", "Ta strona już jest w zakładkach.")); }
                // zapisany adres staje się znany i otwiera się potem bez pytania, więc obcy wymaga tej samej zgody co otwarcie
                ask(!own && c.seen > Seen::Nothing && !self.ai_known(&q, &c.said), format!("LunaAI chce dodać do zakładek adres, którego nie ma w Twojej historii:\n{}", cut(&u, 400)), "Dodaj", format!("zakładka {}", host_of(&u)), Rc::new(move |_b| { Bookmarks::add(&t, &u, "Luna"); ok(format!("Dodano zakładkę „{t}”"), "bookmark", "Dodano do zakładek, folder „Luna”.") }));
            }
            "search_bookmarks" | "search_history" => {
                let hist = call.name == "search_history"; let q = Query::new(&s("query")); let after = a["days"].as_i64().filter(|d| *d > 0 && *d < 4000).map_or(0, |d| now() as i64 - d * 86400); let (mut l, mut n) = (vec![], 0);
                for x in if hist { self.store.history() } else { Bookmarks::items() }.iter() {
                    let (name, url) = (x.get(if hist { "name" } else { "title" }).s(), x.get("url").s()); if !matches(&q, &name, &url) || (hist && x.get("t").i() < after) { continue; } n += 1; if l.len() >= 40 { continue; }
                    let mut j = json!({"title": cut(&name, 120), "url": cut(&url, 300)}); if hist && x.get("t").i() > 0 { let p = local_parts(UNIX_EPOCH + Duration::from_secs(x.get("t").i() as u64)); j["visited"] = json!(format!("{}-{:02}-{:02} {:02}:{:02}", p[0], p[1], p[2], p[3], p[4])); } if !hist { j["folder"] = json!(x.get("folder").s()); } l.push(j);
                }
                done(seen(ok(format!("Przeszukano {}: {}", if hist { "historię" } else { "zakładki" }, if n == 0 { "brak wyników".into() } else { format!("wyników {n}") }), if hist { "history" } else { "bookmark" }, json!({"count": n, "results": l}).to_string()), Seen::Titles))
            }
            "get_settings" => { let f = txt::FEATURES(); let mut j: Vec<J> = MAY_SET.iter().map(|k| json!({"name": k, "title": f.get(k).at(0).s(), "value": if self.feature(k) { "on" } else { "off" }})).collect(); j.push(json!({"name": "search_engine", "title": "Wyszukiwarka", "value": current_engine()})); done(ok("Sprawdzono ustawienia".into(), "sliders", json!(j).to_string())) }
            "change_setting" => {
                let (k, v) = (s("name"), a["value"].as_str().map(|x| x.trim().to_owned()).unwrap_or_else(|| a["value"].to_string())); let need = c.seen == Seen::Pages;
                if k == "search_engine" {
                    let Some(e) = txt::ENGINES().d().keys().into_iter().find(|n| n.eq_ignore_ascii_case(&v)) else { return done(bad(format!("Nie ma takiej wyszukiwarki. Do wyboru: {}.", txt::ENGINES().d().keys().join(", ")))) }; let old = current_engine(); if old == e { return done(ok(format!("Wyszukiwarka to już {e}"), "sliders", "Bez zmian.")); }
                    return ask(need, format!("Zmienić wyszukiwarkę z {old} na {e}?"), "Zmień", "zmiana wyszukiwarki".into(), Rc::new(move |b| { b.store.set_engine(&e); ok(format!("Wyszukiwarka: {e} (wcześniej {old})"), "sliders", "Zmieniono.") }));
                }
                if !MAY_SET.contains(&&k[..]) { return done(bad("Tego ustawienia LunaAI nie może zmienić. Użytkownik zrobi to w ustawieniach Luny.")); } let on = match &v.to_lowercase()[..] { "on" | "true" | "1" | "tak" | "włącz" => true, "off" | "false" | "0" | "nie" | "wyłącz" => false, _ => return done(bad("Wartość to on albo off.")) };
                let name = txt::FEATURES().get(&k).at(0).s(); let state = if on { "włączone" } else { "wyłączone" }; if self.feature(&k) == on { return done(ok(format!("„{name}” – już {state}"), "sliders", "Bez zmian.")); }
                ask(need, format!("{} „{name}”?", if on { "Włączyć" } else { "Wyłączyć" }), if on { "Włącz" } else { "Wyłącz" }, format!("zmiana „{name}”"), Rc::new(move |b| { b.store.set_feature(&k, on); ok(format!("„{name}” – {state}"), "sliders", format!("Zmieniono: {k} = {}.", if on { "on" } else { "off" })) }));
            }
            _ => done(bad("Nie ma takiego narzędzia.")),
        }
    }
}

#[cfg(test)] mod t {
    use super::*;
    #[test] fn opis_i_lista_ustawien() {
        let f = txt::FEATURES().d(); for k in MAY_SET { assert!(f.has(k), "{k}"); } for k in ["adblock", "passwords", "autofill", "login_guard", "otp_offer", "updates", "auto_update", "suggest_net", "assistant", "privacy_report", "text_rescue"] { assert!(!MAY_SET.contains(&k), "{k}"); }
        let t = tools(); assert_eq!(t.len(), 16); for x in &t { assert_eq!(x.params["type"], "object"); for r in x.params["required"].as_array().unwrap() { assert!(x.params["properties"][r.as_str().unwrap()].is_object(), "{}", x.name); } assert!(x.about.chars().count() < 1800, "{} {}", x.name, x.about.chars().count()); }
    }
    #[test] fn adresy_i_szukanie() {
        assert!(web_url("example.com").is_some_and(|u| u.toString() == "https://example.com")); for u in ["javascript:alert(1)", "file:///c:/x", "data:text/html,x", "ftp://a.pl", "https://jan:tajne@a.pl", "luna://x", "https://", "a b.pl"] { assert!(web_url(u).is_none(), "{u}"); }
        let q = Query::new("żółw"); assert!(matches(&q, "Zolw błotny", "https://a.pl") && !matches(&q, "Kot", "https://a.pl")); assert_eq!([1, 2, 4, 5, 12, 22, 25].map(tabs_word), ["kartę", "karty", "karty", "kart", "kart", "karty", "kart"]);
    }
}
