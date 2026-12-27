//! Rozmowa LunaAI z dostawcą: treść zapytania, odpowiedź czytana na bieżąco (SSE), narzędzia i błędy po polsku.
//! Trzy sposoby rozmowy (`Api`): Chat Completions, Responses i Messages. Wiadomości modelu wracają do niego w całości, bo dostawcy
//! wymagają swoich pól pomocniczych (podpisy myśli Gemini, `reasoning_content` DeepSeeka, bloki `thinking` Claude'a).
use crate::{ai::*, util::b64};
use luna_core::qt::*;
use serde_json::{Map, Value as J, json};
use std::{cell::{Cell, RefCell}, rc::Rc};

/// Narzędzie dla modelu: nazwa, opis i parametry (JSON Schema).
#[derive(Clone)]
pub struct Tool { pub name: &'static str, pub about: &'static str, pub params: J }
/// Wywołanie narzędzia przez model.
#[derive(Clone, Debug, PartialEq)]
pub struct Call { pub id: String, pub name: String, pub args: J }
/// Kolejne części rozmowy. `by` – dostawca i model, od którego pochodzi `raw`; po zmianie modelu zostaje sam tekst.
#[derive(Clone)]
pub enum Turn { User { text: String, image: Option<Rc<Vec<u8>>> }, Ai { text: String, raw: J, by: String }, Results { list: Vec<(String, String, bool)>, by: String } }

/// Najwyżej tyle znaków rozmowy idzie do modelu; najstarsze wiadomości odpadają pierwsze.
const MAX_CHARS: usize = 240_000;
/// Limit odpowiedzi (Messages go wymaga).
const MAX_TOKENS: i64 = 16_000;
/// Najdłuższa cisza w połączeniu: model w sieci i na własnym komputerze (wczytanie modelu trwa).
const QUIET: i64 = 120_000; const QUIET_HOME: i64 = 600_000;

pub fn by(c: &AiCfg) -> String { format!("{}|{}|{}", c.id, c.url, c.model) }
fn mime(b: &[u8]) -> &'static str { if b.starts_with(&[0xff, 0xd8]) { "image/jpeg" } else { "image/png" } }
fn size(t: &Turn) -> usize { match t { Turn::User { text, .. } => text.len(), Turn::Ai { text, raw, .. } => text.len() + if raw.is_null() { 0 } else { raw.to_string().len() }, Turn::Results { list, .. } => list.iter().map(|x| x.1.len()).sum() } }
/// Końcówka rozmowy, która zmieści się w zapytaniu; zaczyna się od wiadomości użytkownika.
fn fit(all: &[Turn]) -> &[Turn] {
    let (mut sum, mut from) = (0, all.len()); for i in (0..all.len()).rev() { sum += size(&all[i]); if sum > MAX_CHARS && from < all.len() { break; } if matches!(all[i], Turn::User { .. }) { from = i; } } &all[from.min(all.len())..]
}
/// Treść zapytania. `tools` puste – bez narzędzi.
pub fn body(c: &AiCfg, system: &str, turns: &[Turn], tools: &[Tool]) -> J {
    let me = by(c); let api = c.provider().api; let mut m: Vec<J> = vec![]; let mut raw_ok = false;
    for t in fit(turns) { match t {
        Turn::User { text, image } => {
            let pic = image.as_ref().map(|b| (mime(b), b64(b)));
            m.push(match (api, pic) {
                (Api::Messages, Some((k, d))) => json!({"role": "user", "content": [{"type": "image", "source": {"type": "base64", "media_type": k, "data": d}}, {"type": "text", "text": text}]}),
                (Api::Responses, Some((k, d))) => json!({"role": "user", "content": [{"type": "input_text", "text": text}, {"type": "input_image", "image_url": format!("data:{k};base64,{d}")}]}),
                (Api::Chat, Some((k, d))) => json!({"role": "user", "content": [{"type": "text", "text": text}, {"type": "image_url", "image_url": {"url": format!("data:{k};base64,{d}")}}]}),
                (_, None) => json!({"role": "user", "content": text}),
            });
        }
        Turn::Ai { text, raw, by } => {
            raw_ok = *by == me && !raw.is_null();
            if raw_ok { match (api, raw) { (Api::Responses, J::Array(v)) => m.extend(v.iter().cloned()), (Api::Messages, v) => m.push(json!({"role": "assistant", "content": v})), (_, v) => m.push(v.clone()) } }
            else if !text.is_empty() { m.push(json!({"role": "assistant", "content": text})); }
        }
        Turn::Results { list, by } => if raw_ok && *by == me { match api {
            Api::Chat => m.extend(list.iter().map(|(id, r, _)| json!({"role": "tool", "tool_call_id": id, "content": r}))),
            Api::Responses => m.extend(list.iter().map(|(id, r, _)| json!({"type": "function_call_output", "call_id": id, "output": r}))),
            Api::Messages => m.push(json!({"role": "user", "content": list.iter().map(|(id, r, bad)| if *bad { json!({"type": "tool_result", "tool_use_id": id, "content": r, "is_error": true}) } else { json!({"type": "tool_result", "tool_use_id": id, "content": r}) }).collect::<Vec<_>>()})),
        } },
    } }
    let mut b = match api {
        Api::Chat => { m.insert(0, json!({"role": "system", "content": system})); json!({"model": c.model, "messages": m, "stream": true}) }
        Api::Responses => { let mut b = json!({"model": c.model, "instructions": system, "input": m, "stream": true, "store": false}); if thinks(&c.model) { b["include"] = json!(["reasoning.encrypted_content"]); } b }
        Api::Messages => json!({"model": c.model, "max_tokens": MAX_TOKENS, "system": system, "messages": m, "stream": true}),
    };
    if !tools.is_empty() { b["tools"] = tools.iter().map(|t| match api {
        Api::Chat => json!({"type": "function", "function": {"name": t.name, "description": t.about, "parameters": t.params}}),
        Api::Responses => json!({"type": "function", "name": t.name, "description": t.about, "parameters": t.params, "strict": false}),
        Api::Messages => json!({"name": t.name, "description": t.about, "input_schema": t.params}),
    }).collect(); } b
}
/// Starsze modele OpenAI nie rozumują i odrzucają prośbę o zaszyfrowany ślad rozumowania.
fn thinks(model: &str) -> bool { !["gpt-3", "gpt-4", "chatgpt"].iter().any(|p| model.starts_with(p)) }
fn endpoint(c: &AiCfg) -> String { format!("{}/{}", c.url, match c.provider().api { Api::Chat => "chat/completions", Api::Responses => "responses", Api::Messages => "messages" }) }
fn request(c: &AiCfg, url: &str) -> QNetworkRequest {
    use QNetworkRequestE::{Attribute::RedirectPolicyAttribute, KnownHeaders::*}; const COOKIE_LOAD: i64 = 11; const COOKIE_SAVE: i64 = 13; const MANUAL: i64 = 1; const NO_REDIRECT: i64 = 0;   // wartości z QNetworkRequest, których nie ma w rust/qt
    let r = QNetworkRequest::new_Url(&QUrl::new_s(url)); r.setTransferTimeout_i(if home_net(&c.host()) { QUIET_HOME } else { QUIET });
    r.setAttribute(RedirectPolicyAttribute, &json!(NO_REDIRECT));   // klucz nie idzie za przekierowaniem na inny serwer
    for a in [COOKIE_LOAD, COOKIE_SAVE] { r.setAttribute(a, &json!(MANUAL)); }
    r.setHeader(UserAgentHeader, &json!("Luna")); r.setHeader(ContentTypeHeader, &json!("application/json")); r.setRawHeader(b"Accept-Encoding", b"identity");
    if c.provider().api == Api::Messages { r.setRawHeader(b"x-api-key", c.key.as_bytes()); r.setRawHeader(b"anthropic-version", b"2026-10-21"); }
    else if !c.key.is_empty() { r.setRawHeader(b"Authorization", format!("Bearer {}", c.key).as_bytes()); } r
}

/// Odpowiedź składana z kolejnych kawałków.
pub struct Answer { api: Api, buf: Vec<u8>, data: String, plain: Vec<u8>, events: usize, /** Tekst dotychczas. */ pub text: String, /** Model się zastanawia (jeszcze bez tekstu). */ pub thinking: bool, /** Powód końca: "", "length", "filter". */ pub stop: String, pub error: Option<String>, msg: Map<String, J>, blocks: Vec<J>, args: Vec<String> }
impl Answer {
    pub fn new(api: Api) -> Answer { Answer { api, buf: vec![], data: String::new(), plain: vec![], events: 0, text: String::new(), thinking: false, stop: String::new(), error: None, msg: Map::new(), blocks: vec![], args: vec![] } }
    /// Kolejne bajty z sieci (mogą się urwać w połowie znaku albo wiersza).
    pub fn feed(&mut self, b: &[u8]) {
        if self.events == 0 && self.plain.len() < 1 << 20 { self.plain.extend(b); } self.buf.extend(b);
        while let Some(i) = self.buf.iter().position(|c| *c == b'\n') {
            let l: Vec<u8> = self.buf.drain(..=i).collect(); let l = String::from_utf8_lossy(&l); let l = l.trim_end_matches(['\n', '\r']);
            if l.is_empty() { self.flush(); } else if let Some(d) = l.strip_prefix("data:") { if !self.data.is_empty() { self.data.push('\n'); } self.data += d.strip_prefix(' ').unwrap_or(d); }
        }
    }
    fn flush(&mut self) { let d = std::mem::take(&mut self.data); if d.is_empty() || d == "[DONE]" { return; } if let Ok(j) = serde_json::from_str::<J>(&d) { self.events += 1; self.event(&j); } }
    /// Koniec połączenia; serwer, który nie umie wysyłać na bieżąco, oddaje wszystko naraz.
    pub fn end(&mut self) {
        if !self.buf.is_empty() { self.feed(b"\n"); } self.flush(); if self.events > 0 { return; } let Ok(j) = serde_json::from_slice::<J>(&self.plain) else { return }; self.plain.clear();
        if !j["error"].is_null() { self.error = Some(err_text(&j)); return; }
        match self.api {
            Api::Chat => { let c = &j["choices"][0]; if let J::Object(m) = &c["message"] { self.chat_delta(m); } self.chat_stop(&c["finish_reason"]); }
            Api::Responses => for x in arr(&j["output"]) { self.item(x); for p in arr(&x["content"]) { self.text += p["text"].as_str().unwrap_or(""); } },
            Api::Messages => { self.blocks = arr(&j["content"]).to_vec(); self.args = vec![String::new(); self.blocks.len()]; for x in &self.blocks { self.text += x["text"].as_str().unwrap_or(""); } self.msg_stop(&j["stop_reason"]); }
        }
    }
    fn event(&mut self, j: &J) {
        if j["type"] == "error" || (j["type"].is_null() && !j["error"].is_null()) { self.error = Some(err_text(j)); return; }
        match self.api {
            Api::Chat => { let c = &j["choices"][0]; if let J::Object(m) = &c["delta"] { self.chat_delta(m); } self.chat_stop(&c["finish_reason"]); }
            Api::Responses => match j["type"].as_str().unwrap_or("") {
                "response.output_text.delta" | "response.refusal.delta" => { self.text += j["delta"].as_str().unwrap_or(""); self.thinking = false; }
                "response.output_item.added" => if j["item"]["type"] == "reasoning" { self.thinking = true; },
                "response.output_item.done" => self.item(&j["item"]),
                "response.incomplete" => self.stop = if j["response"]["incomplete_details"]["reason"] == "content_filter" { "filter" } else { "length" }.into(),
                "response.failed" => self.error = Some(err_text(&j["response"])), _ => {}
            },
            Api::Messages => { let i = j["index"].as_u64().unwrap_or(0) as usize; match j["type"].as_str().unwrap_or("") {
                "content_block_start" => { if i > 4096 { return; } while self.blocks.len() <= i { self.blocks.push(J::Null); self.args.push(String::new()); } self.blocks[i] = j["content_block"].clone(); self.text += j["content_block"]["text"].as_str().unwrap_or(""); if j["content_block"]["type"] == "thinking" { self.thinking = true; } }
                "content_block_delta" => { let d = &j["delta"]; let Some(b) = self.blocks.get_mut(i) else { return }; let add = |b: &mut J, k: &str, v: &J| { let s = format!("{}{}", b[k].as_str().unwrap_or(""), v.as_str().unwrap_or("")); b[k] = s.into(); };
                    match d["type"].as_str().unwrap_or("") { "text_delta" => { add(b, "text", &d["text"]); self.text += d["text"].as_str().unwrap_or(""); self.thinking = false; } "thinking_delta" => add(b, "thinking", &d["thinking"]), "signature_delta" => add(b, "signature", &d["signature"]), "input_json_delta" => self.args[i] += d["partial_json"].as_str().unwrap_or(""), _ => {} } }
                "message_delta" => self.msg_stop(&j["delta"]["stop_reason"]), _ => {}
            } }
        }
    }
    fn item(&mut self, x: &J) { if x.is_object() { self.blocks.push(x.clone()); } }
    fn chat_stop(&mut self, f: &J) { match f.as_str() { Some("length") => self.stop = "length".into(), Some("content_filter") => self.stop = "filter".into(), _ => {} } }
    fn msg_stop(&mut self, f: &J) { match f.as_str() { Some("max_tokens" | "model_context_window_exceeded") => self.stop = "length".into(), Some("refusal") => self.stop = "filter".into(), _ => {} } }
    fn chat_delta(&mut self, d: &Map<String, J>) {
        for (k, v) in d { match (&k[..], v) {
            (_, J::Null) | ("role", _) => {}
            ("content", J::String(s)) => { self.text += s; if !s.is_empty() { self.thinking = false; } join(&mut self.msg, k, s); }
            ("reasoning_content" | "reasoning", J::String(s)) => { self.thinking = self.text.is_empty(); join(&mut self.msg, k, s); }
            ("tool_calls", J::Array(v)) => for (n, t) in v.iter().enumerate() {
                let i = t["index"].as_u64().map_or(n, |i| i as usize); if i > 256 { continue; } while self.blocks.len() <= i { self.blocks.push(json!({"id": "", "type": "function", "function": {"name": "", "arguments": ""}})); } let b = &mut self.blocks[i];
                for (k, v) in t.as_object().into_iter().flatten() { match &k[..] { "index" => {} "function" => { if let Some(s) = v["name"].as_str().filter(|s| !s.is_empty()) { b["function"]["name"] = s.into(); } let a = match &v["arguments"] { J::String(s) => s.clone(), J::Null => String::new(), o => o.to_string() }; let s = format!("{}{a}", b["function"]["arguments"].as_str().unwrap_or("")); b["function"]["arguments"] = s.into(); } _ => if !v.is_null() && *v != "" { b[&k[..]] = v.clone(); } } }   // też pola dostawcy, np. podpis myśli
            },
            _ => { self.msg.insert(k.clone(), v.clone()); }
        } }
    }
    /// Wywołania narzędzi z gotowej odpowiedzi.
    pub fn calls(&self) -> Vec<Call> {
        let args = |s: &str| if s.trim().is_empty() { json!({}) } else { serde_json::from_str(s).unwrap_or(J::Null) }; let s = |v: &J| v.as_str().unwrap_or("").to_owned();
        match self.api {
            Api::Chat => self.blocks.iter().enumerate().map(|(i, b)| Call { id: if b["id"] == "" { format!("call_{i}") } else { s(&b["id"]) }, name: s(&b["function"]["name"]), args: args(b["function"]["arguments"].as_str().unwrap_or("")) }).collect(),
            Api::Responses => self.blocks.iter().filter(|b| b["type"] == "function_call").map(|b| Call { id: s(&b["call_id"]), name: s(&b["name"]), args: args(b["arguments"].as_str().unwrap_or("")) }).collect(),
            Api::Messages => self.blocks.iter().zip(&self.args).filter(|(b, _)| b["type"] == "tool_use").map(|(b, a)| Call { id: s(&b["id"]), name: s(&b["name"]), args: if a.is_empty() { b["input"].clone() } else { args(a) } }).collect(),
        }
    }
    /// Wiadomość modelu w jego własnej postaci – wraca do niego w następnym zapytaniu.
    pub fn raw(&self) -> J {
        match self.api {
            Api::Chat => { let mut m = self.msg.clone(); m.insert("role".into(), "assistant".into()); m.entry("content").or_insert(if self.blocks.is_empty() { "".into() } else { J::Null }); if !self.blocks.is_empty() { let mut b = self.blocks.clone(); for (i, x) in b.iter_mut().enumerate() { if x["id"] == "" { x["id"] = format!("call_{i}").into(); } if x["function"]["arguments"] == "" { x["function"]["arguments"] = "{}".into(); } } m.insert("tool_calls".into(), b.into()); } m.into() }
            Api::Responses => self.blocks.clone().into(),
            Api::Messages => self.blocks.iter().zip(&self.args).filter(|(b, _)| b.is_object() && !(b["type"] == "text" && b["text"] == "")).map(|(b, a)| { let mut b = b.clone(); if b["type"] == "tool_use" && !a.is_empty() { b["input"] = serde_json::from_str(a).unwrap_or(json!({})); } b }).collect(),
        }
    }
}
fn arr(j: &J) -> &[J] { j.as_array().map_or(&[], |v| &v[..]) }
fn join(m: &mut Map<String, J>, k: &str, s: &str) { let o = m.get(k).and_then(|v| v.as_str()).unwrap_or("").to_owned() + s; m.insert(k.into(), o.into()); }
/// Opis błędu z odpowiedzi dostawcy: `{"error": {"message": …}}`, `{"error": "…"}`, `{"message": …}`, `{"detail": …}`.
fn err_text(j: &J) -> String { let j = if j.is_array() { &j[0] } else { j }; let e = &j["error"]; [&e["message"], e, &j["message"], &j["detail"]].iter().find_map(|v| v.as_str()).unwrap_or("").trim().to_owned() }

/// Nieudana rozmowa.
#[derive(Clone, Debug, PartialEq)]
pub struct Fail { /** Co się stało, po polsku. */ pub text: String, /** Słowa dostawcy (bez klucza). */ pub more: String, /** Model nie zna narzędzi – można spróbować bez nich. */ pub tools: bool }
/// `status` – kod HTTP (0: brak odpowiedzi), `said` – opis z serwera, `net` – numer błędu sieci z Qt.
pub fn explain(c: &AiCfg, status: i64, said: &str, net: i64) -> Fail {
    let said = if c.key.len() > 5 { said.replace(&c.key, "…") } else { said.to_owned() }; let said: String = said.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect(); let low = said.to_lowercase(); let name = c.provider().name.split(" (").next().unwrap_or(""); let who = if c.provider().open { c.host() } else { name.to_owned() };
    let text = match status {
        401 | 403 => format!("{who} nie przyjmuje tego klucza API. Sprawdź, czy jest wklejony w całości i czy należy do tego dostawcy."),
        400 if low.contains("api key") || low.contains("api_key") => format!("{who} nie przyjmuje tego klucza API. Sprawdź, czy jest wklejony w całości i czy należy do tego dostawcy."),
        402 => format!("Skończyły się środki na koncie u dostawcy ({who})."),
        404 => format!("Nie ma modelu „{}” albo adres API jest inny.", c.model),
        413 => "Rozmowa jest za długa dla tego modelu. Zacznij nową.".into(),
        400 if low.contains("context") && (low.contains("length") || low.contains("window") || low.contains("long")) => "Rozmowa jest za długa dla tego modelu. Zacznij nową.".into(),
        429 if ["quota", "credit", "billing", "balance"].iter().any(|w| low.contains(w)) => format!("Wyczerpany limit albo środki na koncie u dostawcy ({who})."),
        429 => format!("{who}: za dużo zapytań naraz. Spróbuj za chwilę."),
        300..=399 => "Serwer odsyła pod inny adres. Popraw adres API w ustawieniach.".into(),
        500.. => format!("{who} ma teraz kłopoty po swojej stronie (kod {status}). Spróbuj za chwilę."),
        0 if [5, 4].contains(&net) => format!("{who} nie odpowiada. Spróbuj jeszcze raz."),
        0 if home_net(&c.host()) => format!("Nie ma połączenia z {}. Sprawdź, czy program z modelem jest uruchomiony.", c.host()),
        0 if net == 6 => format!("Połączenie z {} nie jest bezpieczne, więc Luna nie wysłała klucza.", c.host()),
        0 => format!("Nie ma połączenia z {}. Sprawdź internet i adres API.", c.host()),
        _ => format!("{who} nie przyjmuje tego zapytania (kod {status})."),
    };
    Fail { text, tools: [400, 404, 422, 501].contains(&status) && ["tool", "function call"].iter().any(|w| low.contains(w)), more: said }
}
/// Trwające zapytanie.
#[derive(Clone)]
pub struct Talk { r: QNetworkReply, off: Rc<Cell<bool>> }
impl Talk { /// Przerywa odpowiedź; to, co już przyszło, zostaje.
    pub fn stop(&self) { self.off.set(true); if alive(self.r.0) { self.r.abort(); } } }

fn status(r: &QNetworkReply) -> i64 { r.attribute(QNetworkRequestE::Attribute::HttpStatusCodeAttribute).as_i64().unwrap_or(0) }
/// Wysyła zapytanie. `on` – po każdym kawałku; `done` – raz, na końcu: cała odpowiedź (też przerwana przez użytkownika) albo opis błędu.
pub fn talk(nam: &QNetworkAccessManager, c: &AiCfg, body: &J, on: impl Fn(&Answer) + 'static, done: impl Fn(Result<Answer, Fail>, bool) + 'static) -> Talk {
    let r = nam.post_NetworkRequest_y(&request(c, &endpoint(c)), body.to_string().as_bytes()); let off = Rc::new(Cell::new(false)); let a = Rc::new(RefCell::new(Answer::new(c.provider().api)));
    { let a = a.clone(); r.on_readyRead(move || { if status(&r) >= 300 { return; } a.borrow_mut().feed(&r.readAll()); on(&a.borrow()); }); }
    let (c, o) = (c.clone(), off.clone());
    r.on_finished(move || {
        let (s, e) = (status(&r), r.error()); let rest = r.readAll(); let mut a = a.replace(Answer::new(c.provider().api)); r.deleteLater(); let stopped = o.get();
        if s >= 300 { let j = serde_json::from_slice::<J>(&rest).unwrap_or(J::Null); return done(Err(explain(&c, s, &err_text(&j), e)), stopped); }
        a.feed(&rest); a.end(); if stopped { return done(Ok(a), true); }
        if let Some(t) = &a.error { return done(Err(explain(&c, if t.to_lowercase().contains("overload") { 529 } else { 400 }, t, e)), false); }
        if e != 0 && a.text.is_empty() { return done(Err(explain(&c, 0, "", e)), false); } if e != 0 { a.stop = "cut".into(); } done(Ok(a), false);
    });
    Talk { r, off }
}
/// Nazwy modeli dostawcy, które nadają się do rozmowy. Błąd – serwer nie podał listy.
pub fn models(nam: &QNetworkAccessManager, c: &AiCfg, done: impl Fn(Result<Vec<String>, Fail>) + 'static) {
    let r = nam.get(&request(c, &format!("{}/models{}", c.url, if c.provider().api == Api::Messages { "?limit=100" } else { "" }))); let c = c.clone();
    r.on_finished(move || {
        let (s, e) = (status(&r), r.error()); let j = serde_json::from_slice::<J>(&r.readAll()).unwrap_or(J::Null); r.deleteLater();
        if s >= 300 || e != 0 { return done(Err(explain(&c, s, &err_text(&j), e))); } done(Ok(chat_models(&j)));
    });
}
/// Z odpowiedzi `/models`: bez modeli do obrazów, dźwięku, wyszukiwania i moderacji.
pub fn chat_models(j: &J) -> Vec<String> {
    const NO: [&str; 21] = ["embed", "tts", "whisper", "moderation", "dall-e", "image", "audio", "realtime", "transcri", "rerank", "veo", "imagen", "lyria", "aqa", "robotics", "-live", "sora", "clip", "translate", "speech", "bge-"];
    let mut v: Vec<String> = arr(&j["data"]).iter().filter_map(|x| x["id"].as_str()).map(|s| s.strip_prefix("models/").unwrap_or(s).to_owned()).filter(|s| { let l = s.to_lowercase(); !s.is_empty() && !NO.iter().any(|n| l.contains(n)) }).collect(); let mut seen = std::collections::HashSet::new(); v.retain(|s| seen.insert(s.clone())); v
}
/// Sprawdza połączenie: lista modeli, a potem jedno krótkie pytanie do wybranego modelu. `done(Ok(modele, model, ms))`.
pub fn test_link(nam: QNetworkAccessManager, c: AiCfg, done: impl Fn(Result<(Vec<String>, String, u128), Fail>) + 'static) {
    let done = Rc::new(done); let mut need = c.clone(); if need.model.is_empty() { need.model = "?".into(); }
    if let Some(m) = need.missing() { return done(Err(Fail { text: m, more: String::new(), tools: false })); }
    models(&nam, &c.clone(), move |r| {
        let list = match r { Ok(l) => l, Err(f) if c.model.is_empty() => return done(Err(f)), Err(_) => vec![] }; let mut c = c.clone();   // brak listy to nie błąd – liczy się odpowiedź modelu
        if c.model.is_empty() { match list.first() { Some(m) => c.model = m.clone(), None => return done(Err(Fail { text: "Serwer działa, ale nie ma na nim żadnego modelu.".into(), more: String::new(), tools: false })) } }
        let b = body(&c, "Odpowiadaj jednym słowem.", &[Turn::User { text: "Napisz: działa".into(), image: None }], &[]); let (d, t, m) = (done.clone(), std::time::Instant::now(), c.model.clone());
        talk(&nam, &c, &b, |_| {}, move |r, _| d(match r { Ok(a) if a.text.is_empty() && a.events == 0 && a.plain.is_empty() => Err(Fail { text: "Serwer odpowiada, ale nie tak jak API zgodne z OpenAI. Sprawdź adres.".into(), more: String::new(), tools: false }), Ok(_) => Ok((list.clone(), m.clone(), t.elapsed().as_millis())), Err(f) => Err(f) }));
    });
}

#[cfg(test)]
mod t {
    use super::*;
    fn cfg(id: &str) -> AiCfg { AiCfg { id: id.into(), url: "https://x.pl/v1".into(), key: "sk-tajny-klucz".into(), model: "m1".into() } }
    fn user(s: &str) -> Turn { Turn::User { text: s.into(), image: None } }
    fn run(api: Api, s: &str) -> Answer { let mut a = Answer::new(api); for c in s.as_bytes().chunks(7) { a.feed(c); } a.end(); a }   // cięte co 7 bajtów, także w środku polskich znaków
    fn tool() -> Tool { Tool { name: "karty", about: "Lista kart", params: json!({"type": "object", "properties": {}}) } }
    #[test] fn czat_na_biezaco() {
        let a = run(Api::Chat, "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\",\"reasoning_content\":\"hm\"}}]}\r\n\r\n: ping\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"Zażółć \"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"gęślą\"},\"finish_reason\":\"length\"}]}\n\ndata: [DONE]\n\n");
        assert_eq!(a.text, "Zażółć gęślą"); assert_eq!(a.stop, "length"); assert!(!a.thinking && a.calls().is_empty()); assert_eq!(a.raw(), json!({"role": "assistant", "content": "Zażółć gęślą", "reasoning_content": "hm"}));
        let a = run(Api::Chat, "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"naraz\"},\"finish_reason\":\"stop\"}]}"); assert_eq!(a.text, "naraz");
        assert_eq!(run(Api::Chat, "data: {\"error\":{\"message\":\"zły klucz\"}}\n\n").error.unwrap(), "zły klucz");
    }
    #[test] fn czat_narzedzia_i_podpisy() {
        let a = run(Api::Chat, "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"type\":\"function\",\"extra_content\":{\"google\":{\"thought_signature\":\"PODPIS\"}},\"function\":{\"name\":\"otworz\",\"arguments\":\"\"}}]}}]}\n\ndata: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"url\\\":\"}}]}}]}\n\ndata: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"a.pl\\\"}\"}},{\"index\":1,\"id\":\"c2\",\"function\":{\"name\":\"karty\",\"arguments\":\"\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\n");
        assert_eq!(a.calls(), [Call { id: "c1".into(), name: "otworz".into(), args: json!({"url": "a.pl"}) }, Call { id: "c2".into(), name: "karty".into(), args: json!({}) }]);
        let r = a.raw(); assert_eq!(r["tool_calls"][0]["extra_content"]["google"]["thought_signature"], "PODPIS"); assert_eq!(r["tool_calls"][1]["function"]["arguments"], "{}"); assert!(r["tool_calls"][0]["index"].is_null());
        let c = cfg("gemini"); let t = [user("a"), Turn::Ai { text: String::new(), raw: r.clone(), by: by(&c) }, Turn::Results { list: vec![("c1".into(), "ok".into(), false), ("c2".into(), "[]".into(), false)], by: by(&c) }];
        let b = body(&c, "S", &t, &[tool()]); assert_eq!(b["messages"][0], json!({"role": "system", "content": "S"})); assert_eq!(b["messages"][2], r); assert_eq!(b["messages"][4], json!({"role": "tool", "tool_call_id": "c2", "content": "[]"})); assert_eq!(b["tools"][0]["function"]["name"], "karty");
        let b = body(&AiCfg { model: "inny".into(), ..c }, "S", &t, &[]); assert_eq!(b["messages"].as_array().unwrap().len(), 2); assert!(b["tools"].is_null());   // inny model: bez cudzych podpisów
    }
    #[test] fn responses() {
        let a = run(Api::Responses, "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"item\":{\"type\":\"reasoning\",\"id\":\"r\",\"encrypted_content\":\"X\",\"summary\":[]}}\n\ndata: {\"type\":\"response.output_text.delta\",\"delta\":\"Hej\"}\n\ndata: {\"type\":\"response.output_item.done\",\"item\":{\"type\":\"function_call\",\"id\":\"f\",\"call_id\":\"c9\",\"name\":\"karty\",\"arguments\":\"{}\"}}\n\ndata: {\"type\":\"response.completed\",\"response\":{}}\n\n");
        assert_eq!(a.text, "Hej"); assert_eq!(a.calls()[0].id, "c9"); let c = cfg("openai"); let b = body(&c, "S", &[user("a"), Turn::Ai { text: "Hej".into(), raw: a.raw(), by: by(&c) }, Turn::Results { list: vec![("c9".into(), "[]".into(), false)], by: by(&c) }], &[tool()]);
        assert_eq!(b["instructions"], "S"); assert_eq!(b["store"], false); assert_eq!(b["input"].as_array().unwrap().len(), 4); assert_eq!(b["input"][3], json!({"type": "function_call_output", "call_id": "c9", "output": "[]"})); assert_eq!(b["tools"][0]["name"], "karty"); assert!(b["include"].is_array());
        assert!(body(&AiCfg { model: "gpt-4.1".into(), ..c }, "S", &[user("a")], &[])["include"].is_null()); assert_eq!(run(Api::Responses, "data: {\"type\":\"response.failed\",\"response\":{\"error\":{\"message\":\"ups\"}}}\n\n").error.unwrap(), "ups");
    }
    #[test] fn messages() {
        let a = run(Api::Messages, "event: message_start\ndata: {\"type\":\"message_start\"}\n\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\",\"signature\":\"\"}}\n\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"SIG\"}}\n\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Już\"}}\n\ndata: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"tool_use\",\"id\":\"t1\",\"name\":\"otworz\",\"input\":{}}}\n\ndata: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"url\\\":\\\"a.pl\\\"}\"}}\n\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"}}\n\ndata: {\"type\":\"message_stop\"}\n\n");
        assert_eq!(a.text, "Już"); assert_eq!(a.calls(), [Call { id: "t1".into(), name: "otworz".into(), args: json!({"url": "a.pl"}) }]); let r = a.raw(); assert_eq!(r[0]["signature"], "SIG"); assert_eq!(r[2]["input"]["url"], "a.pl");
        let c = cfg("anthropic"); let b = body(&c, "S", &[Turn::User { text: "co to".into(), image: Some(Rc::new(vec![0xff, 0xd8, 1])) }, Turn::Ai { text: "Już".into(), raw: r.clone(), by: by(&c) }, Turn::Results { list: vec![("t1".into(), "nie".into(), true)], by: by(&c) }], &[tool()]);
        assert_eq!(b["system"], "S"); assert_eq!(b["messages"][0]["content"][0]["source"]["media_type"], "image/jpeg"); assert_eq!(b["messages"][1]["content"], r); assert_eq!(b["messages"][2]["content"][0]["is_error"], true); assert_eq!(b["tools"][0]["input_schema"]["type"], "object"); assert!(b["temperature"].is_null() && b["max_tokens"].is_i64());
        assert_eq!(run(Api::Messages, "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n").error.unwrap(), "Overloaded"); assert_eq!(run(Api::Messages, "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"refusal\"}}\n\n").stop, "filter");
    }
    #[test] fn dluga_rozmowa() { let big = "x".repeat(100_000); let t: Vec<Turn> = (0..4).flat_map(|i| [user(&format!("{i}{big}")), Turn::Ai { text: "ok".into(), raw: J::Null, by: String::new() }]).collect(); let f = fit(&t); assert_eq!(f.len(), 4); assert!(matches!(&f[0], Turn::User { text, .. } if text.starts_with('2'))); let one = [user(&"y".repeat(MAX_CHARS * 2))]; assert_eq!(fit(&one).len(), 1); assert!(fit(&[]).is_empty()); }
    #[test] fn bledy_po_polsku() {
        let c = cfg("openai"); let f = explain(&c, 401, "Incorrect API key provided: sk-tajny-klucz", 0); assert!(f.text.contains("klucza API") && !f.more.contains("tajny")); assert!(explain(&c, 429, "You exceeded your current quota", 0).text.contains("środki")); assert!(explain(&c, 429, "slow down", 0).text.contains("chwilę"));
        assert!(explain(&c, 400, "m1 does not support tools", 0).tools && !explain(&c, 401, "tool", 0).tools); assert!(explain(&c, 0, "", 3).text.contains("x.pl")); let l = AiCfg { url: "http://localhost:1/v1".into(), ..cfg("local") }; assert!(explain(&l, 0, "", 1).text.contains("uruchomiony"));
    }
    #[test] fn modele() { assert_eq!(chat_models(&json!({"data": [{"id": "models/gemini-helium"}, {"id": "text-embedding-3"}, {"id": "gpt-6-luna"}, {"id": "gpt-6-luna"}, {"id": "gpt-image-2"}, {}]})), ["gemini-helium", "gpt-6-luna"]); assert!(chat_models(&J::Null).is_empty()); }
}
