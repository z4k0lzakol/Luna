//! Pobieranie przez HTTPS dla aktualizacji: Qt w wątku okna (certyfikaty i serwer pośredniczący systemu), dane do wątku pracy.
use luna_core::qt::*;
use std::{sync::mpsc::{Receiver, channel}, time::Duration};

/// Kolejne części odpowiedzi. `End(Err)` – brak sieci, zły certyfikat, kod HTTP ≥ 400…
pub enum Part { Head(i64), Data(Vec<u8>), End(Result<(), String>) }
unsafe extern "C" { fn s_reason(_: P) -> P; }
thread_local! { static NAM: QNetworkAccessManager = QNetworkAccessManager::new(); }

/// Czy wolno pobierać spod tego adresu: tylko https; zwykłe http wyłącznie w testach z tym komputerem.
fn allowed(url: &QUrl) -> bool { url.isValid() && !url.host().is_empty() && (url.scheme() == "https" || (crate::update::proba::active() && url.scheme() == "http" && url.host() == "127.0.0.1")) }
/// Zapytanie GET (z dowolnego wątku). `timeout`: najdłuższa cisza w połączeniu. Przekierowania tylko https → https.
pub fn get(url: &str, accept: Option<&'static str>, timeout: Duration) -> Receiver<Part> {
    let (tx, rx) = channel(); let url = url.to_owned();
    post(move || {
        let u = QUrl::new_s(&url); if !allowed(&u) { let _ = tx.send(Part::End(Err("niedozwolony adres pobierania".into()))); return; }
        let r = QNetworkRequest::new_Url(&u); r.setTransferTimeout_i(timeout.as_millis() as i64);
        r.setAttribute(QNetworkRequestE::Attribute::RedirectPolicyAttribute, &json!(QNetworkRequestE::RedirectPolicy::NoLessSafeRedirectPolicy));
        r.setHeader(QNetworkRequestE::KnownHeaders::UserAgentHeader, &json!("Luna-browser")); r.setRawHeader(b"Accept-Encoding", b"identity");
        if let Some(a) = accept { r.setRawHeader(b"Accept", a.as_bytes()); }
        let q = NAM.with(|n| n.get(&r)); let head = std::rc::Rc::new(std::cell::Cell::new(false));
        let status = move || q.attribute(QNetworkRequestE::Attribute::HttpStatusCodeAttribute).as_i64().unwrap_or(0);
        let send = { let (tx, head) = (tx.clone(), head.clone()); move || {
            if !(200..300).contains(&status()) { return; }
            if !head.replace(true) { let n = q.header(CONTENT_LENGTH); let _ = tx.send(Part::Head(n.as_i64().or_else(|| n.as_str().and_then(|s| s.parse().ok())).unwrap_or(0))); }
            // odbiorca zniknął (błąd zapisu na dysk) – nie pobieraj reszty
            let d = q.readAll(); if !d.is_empty() && tx.send(Part::Data(d)).is_err() { q.abort(); }
        } };
        let s2 = send.clone(); q.on_readyRead(move || s2());
        q.on_finished(move || {
            send(); let (e, s) = (q.error(), status());
            let r = if s >= 400 { Err(format!("HTTP Error {s}: {}", take_str(unsafe { s_reason(q.0) }))) }
                else if e == 0 && !(200..300).contains(&s) { Err(format!("HTTP Error {s}")) }
                else if e == 0 || (e == REMOTE_CLOSED && head.get()) { Ok(()) }   // połączenie urwane w trakcie: ucięty plik odrzuci suma kontrolna
                else { Err(q.errorString()) };
            let _ = tx.send(Part::End(r)); q.deleteLater();
        });
    });
    rx
}
const CONTENT_LENGTH: i64 = 1;   // QNetworkRequest::ContentLengthHeader
const REMOTE_CLOSED: i64 = 2;    // QNetworkReply::RemoteHostClosedError
/// Cała odpowiedź naraz, najwyżej `max` bajtów. Nie wołać w wątku okna (czeka na niego).
pub fn read(url: &str, accept: Option<&'static str>, timeout: Duration, max: usize) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    for p in get(url, accept, timeout) { match p { Part::Head(_) => {} Part::Data(d) => { out.extend(d); if out.len() > max { return Err("za duża odpowiedź serwera".into()); } } Part::End(r) => return r.map(|_| out) } }
    Err("przerwano".into())
}
