//! Tłumaczenie całej strony: tekst zbiera skrypt w świecie aplikacji (niewidoczny dla strony, bez CSP), tłumaczy Luna przez sieć
//! Qt, wynik wraca do tych samych węzłów tekstu; oryginał można przywrócić. Do tego okienko tłumaczenia zaznaczenia i kod QR.
use crate::*;
use luna_base::{Store, is_space, json_dumps, json_loads, language, quote, strip, txt};
use luna_core::{qt::*, *};
use luna_secure::bookmarks::unescape;
use luna_ui::{lbl, lbl_wrap, primary, subclass, DlgOpts, LunaDialog};
use std::{cell::{Cell, RefCell}, collections::VecDeque, rc::Rc};
use {QNetworkRequestE::KnownHeaders as Kh, QUrlE::UrlFormattingOption::RemoveFragment};

/// Atrybut lang strony / kod z tłumacza → kod z LANGS albo "" (nieznany).
pub fn lang_code(tag: &str) -> String {
    let t = strip(tag).replace('_', "-"); if t.is_empty() { return t; }
    let (low, alias, langs) = (t.to_lowercase(), txt::_LANG_ALIAS().d(), txt::LANGS().d());
    if alias.has(&low) { return alias.get(&low).s(); }
    if langs.has(&t) { return t; }
    let b = low.split('-').next().unwrap_or(""); if alias.has(b) { alias.get(b).s() } else if langs.has(b) { b.into() } else { String::new() }
}
pub fn lang_name(code: &str) -> String {
    let c = lang_code(code); let k = if c.is_empty() { code } else { &c }; let l = txt::LANGS().d();
    if l.has(k) { l.get(k).s() } else if code.is_empty() { "nieznany".into() } else { code.into() }
}
/// Języki (kod, nazwa) w kolejności nazw bez polskich znaków – jak na listach wyboru.
pub fn langs_sorted() -> Vec<(String, String)> { let mut v: Vec<_> = txt::LANGS().d().items().into_iter().map(|(k, n)| (k.to_string(), n.s())).collect(); v.sort_by_cached_key(|x| fold(&x.1)); v }
pub fn translate_target(store: &Store) -> String { let c = store.settings.get("translate_target").s(); if txt::LANGS().d().has(&c) { c } else { language() } }

/// Tłumaczy listę tekstów (dowolny język źródłowy) → cb(lista albo None, wykryty kod).
pub fn translate_texts(store: &Store, texts: &[String], target: &str, cb: impl Fn(Option<Vec<Option<String>>>, String) + 'static) -> QNetworkReply {
    let body = texts.iter().map(|t| format!("q={}", quote(t, ""))).collect::<Vec<_>>().join("&");
    let req = QNetworkRequest::new_Url(&QUrl::new_s(&service_url(js_fmt(txt::TR_URL, &[&quote(target, "")]))));
    req.setHeader(Kh::ContentTypeHeader, &json!("application/x-www-form-urlencoded;charset=utf-8")); req.setHeader(Kh::UserAgentHeader, &json!("Mozilla/5.0")); req.setTransferTimeout_i(20000);
    let (r, one) = (store.nam.post_NetworkRequest_y(&req, body.as_bytes()), texts.len() == 1);
    r.on_finished(move || {
        let (data, ok) = (r.readAll(), r.error() == 0); r.deleteLater();
        let Some(mut j) = ok.then_some(data).and_then(|d| String::from_utf8(d).ok()).and_then(|s| json_loads(&s)).and_then(|v| v.list()) else { cb(None, String::new()); return };
        if one && j.at(0).str().is_some() { j = [V::from(j)].into_iter().collect(); }
        let (mut out, mut src) = (vec![], String::new());
        for it in j.iter() {
            if let Some(l) = it.list().filter(|l| !l.is_empty()) { out.push(Some(unescape(&l.at(0).text()))); if src.is_empty() && l.len() > 1 { src = l.at(1).text(); } } else { out.push(it.str().map(unescape)); }
        }
        cb(Some(out), src);
    });
    r
}

class! {
    /// Tłumaczy jedną stronę (widok); doczytuje nowe treści co 2,5 s, dopóki tłumaczenie jest włączone.
    pub struct PageTranslator(QObject) {
        /// "done" – wszystko przetłumaczone, "error" – brak połączenia.
        pub status: Signal<String>,
        store: Store, web: QWebEngineView, pub active: Cell<bool>, queue: RefCell<VecDeque<(i64, Vec<String>)>>, pub busy: Cell<bool>, pub done_items: Cell<usize>, pub failed: Cell<bool>,
        target: RefCell<String>,
        gen_: Cell<u64>,   // numer tłumaczenia – odpowiedź dla poprzedniej strony nie może trafić na nową
        t: QTimer, url: RefCell<String>,
    }
}
impl PageTranslator {
    pub fn new(store: &Store, web: &QWebEngineView) -> PageTranslator {
        let w = QObject::new_Object(*web); let t = QTimer::new_Object(w); t.setInterval(2500); let u = web.url().toString_UrlFormattingOption(RemoveFragment);
        let me = PageTranslator::make(w, Signal::new(), store.clone(), *web, Cell::new(false), RefCell::default(), Cell::new(false), Cell::new(0), Cell::new(false), RefCell::new("pl".into()), Cell::new(0), t, RefCell::new(u));
        t.on_timeout(bind!(me, | | me.collect()));
        web.on_urlChanged(bind!(me, |u| if u.toString_UrlFormattingOption(RemoveFragment) != *me.url.borrow() { me.reset() })); me   // nowa strona: tłumaczenie od nowa (na prośbę)
    }
    pub fn target(&self) -> String { self.target.borrow().clone() }
    fn reset(&self) { self.gen_.set(self.gen_.get() + 1); self.active.set(false); self.busy.set(false); self.t.stop(); self.queue.borrow_mut().clear(); }
    /// target: None – język z ustawień.
    pub fn start(&self, target: Option<&str>) {
        self.reset(); *self.target.borrow_mut() = target.filter(|t| !t.is_empty()).map(str::to_owned).unwrap_or_else(|| translate_target(&self.store));
        self.active.set(true); self.failed.set(false); self.done_items.set(0); *self.url.borrow_mut() = self.web.url().toString_UrlFormattingOption(RemoveFragment); self.collect(); self.t.start();
    }
    pub fn restore(&self) { self.reset(); safe_js(&self.web, txt::TR_RESTORE); }
    fn collect(&self) { if self.active.get() { let (me, g) = (self.clone(), self.gen_.get()); safe_js_cb(&self.web, txt::TR_COLLECT, bind!(me, |r| if g == me.gen_.get() { me.got(&r) })); } }
    fn got(&self, r: &V) {
        let Some(d) = r.str().and_then(json_loads) else { return }; let texts = d.get("texts").l().strs(); if texts.is_empty() || !self.active.get() { return; }
        let (start, mut n, mut size, mut i0) = (d.get("start").i(), 0, 0, 0); let push = |a: usize, b: usize| self.queue.borrow_mut().push_back((start + a as i64, texts[a..b].to_vec()));
        for (i, t) in texts.iter().enumerate() { let c = strip(t).chars().count(); if n > 0 && (size + c > 3500 || n >= 120) { push(i0, i); (n, size, i0) = (0, 0, i); } n += 1; size += c + 3; }
        if n > 0 { push(i0, texts.len()); } self.next();
    }
    fn next(&self) {
        if self.busy.get() || !self.active.get() { return; }
        let Some((s, texts)) = self.queue.borrow_mut().pop_front() else { self.status.emit("done".into()); return };
        self.busy.set(true); let (me, g) = (self.clone(), self.gen_.get()); let q: Vec<String> = texts.iter().map(|t| strip(t).to_owned()).collect();
        translate_texts(&self.store, &q, &self.target(), bind!(me, |r, _src| if g == me.gen_.get() { me.reply(r, s, &texts) }));
    }
    fn reply(&self, r: Option<Vec<Option<String>>>, s: i64, texts: &[String]) {
        self.busy.set(false); let Some(r) = r else { self.failed.set(true); self.queue.borrow_mut().clear(); self.status.emit("error".into()); return };
        let out: List = r.into_iter().zip(texts).map(|(t, o)| match t { None => V::Null, Some(t) => format!("{}{t}{}", &o[..o.len() - o.trim_start_matches(is_space).len()], &o[o.trim_end_matches(is_space).len()..]).into() }).collect();
        let n = out.len(); let d = Dict::new(); d.set("s", s); d.set("t", out); safe_js(&self.web, &js_fmt(txt::TR_APPLY, &[&json_dumps(&d.into(), None)])); self.done_items.set(self.done_items.get() + n); self.next();
    }
}
/// Tłumacz widoku (jeden na widok, powstaje przy pierwszym użyciu).
pub fn translator_for(store: &Store, v: &WebView) -> PageTranslator { if let Some(t) = translator_of(v) { return t; } let t = PageTranslator::new(store, &v.w); *v.translator.borrow_mut() = t.weak(); t }
/// `getattr(view, "_translator", None)`
pub fn translator_of(v: &WebView) -> Option<PageTranslator> { v.translator.borrow().up() }

class! {
    /// Tłumaczenie zaznaczonego tekstu z dowolnego języka na wybrany (lista wszystkich języków).
    pub struct TranslatePopup(QFrame) { store: Store, text: String, pub src: QLabel, pub combo: QComboBox, pub out: QPlainTextEdit }
}
impl TranslatePopup {
    pub fn new(parent: impl Ptr<QWidget>, store: &Store, text: &str, pos: &QPoint) -> TranslatePopup {
        let w = QFrame::new_Widget_WindowType(parent, Qt::WindowType::Popup); subclass(&w, "TranslatePopup"); w.setObjectName(b"tabpop"); w.setFixedWidth(460);
        let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(12, 12, 12, 12); v.setSpacing(8);
        let row = QHBoxLayout::new(); let src = lbl("Tłumaczenie…", "muted2"); row.addWidget_Widget_i(src, 1); row.addWidget(lbl("na:", "muted2"));
        let combo = QComboBox::new(); for (c, n) in langs_sorted() { combo.addItem_s_v(&n, &json!(c)); } combo.setCurrentIndex(combo.findData(&json!(translate_target(store))).max(0)); row.addWidget(combo); v.addLayout(row);
        let out = QPlainTextEdit::new(); out.setReadOnly(true); out.setMinimumHeight(110); out.setMaximumHeight(260); v.addWidget(out);
        let bb = QHBoxLayout::new(); let cp = QPushButton::new_s("Kopiuj"); cp.on_clicked(move |_| QGuiApplication::clipboard().setText(&out.toPlainText())); bb.addStretch_i(1); bb.addWidget(cp); v.addLayout(bb);
        let me = TranslatePopup::make(w, store.clone(), text.into(), src, combo, out);
        combo.on_currentIndexChanged(bind!(me, |_i| { me.store.settings.set("translate_target", V::from(me.combo.currentData())); me.store.save_soon(); me.run(); }));
        w.move_(pos); w.show(); me.run(); me
    }
    pub fn run(&self) {
        self.out.setPlainText("Tłumaczę…"); let me = self.clone();
        translate_texts(&self.store, &[self.text.chars().take(4500).collect()], &V::from(self.combo.currentData()).s(), bind!(me, |r, src| {
            let Some(r) = r else { me.out.setPlainText("Nie udało się połączyć z Tłumaczem Google."); return };
            me.out.setPlainText(r.first().and_then(|x| x.as_deref()).unwrap_or("")); me.src.setText(&format!("Wykryty język: {}", if src.is_empty() { "nieznany".into() } else { lang_name(&src) }));
        }));
    }
}
/// Okno z kodem QR adresu (obrazek z `Hooks::qr_pixmap`).
pub fn qr_dialog(parent: impl Ptr<QWidget>, url: &str) -> QDialog {
    let ld = LunaDialog::new(parent, "Kod QR", "qr", DlgOpts { size: (440, 460), ..DlgOpts::default() }); let d = ld.w; let v = ld.body; let q = QLabel::new(); q.setAlignment(Qt::AlignmentFlag::AlignCenter); v.addWidget(q);
    match page_hooks(|h| h.qr_pixmap.borrow().clone()).and_then(|f| f(url, 5)) { Some(p) => q.setPixmap(&p), None => q.setText("Adres jest za długi na kod QR.") }
    let a = lbl_wrap(&url.chars().take(120).collect::<String>(), "muted2"); a.setAlignment(Qt::AlignmentFlag::AlignCenter); v.addWidget(a); let u: Rc<str> = url.into(); ld.footer(vec![], vec![primary("Kopiuj link", move || QGuiApplication::clipboard().setText(&u))]); ld.fit(); d
}
pub fn show_qr(parent: impl Ptr<QWidget>, url: &str) { let d = qr_dialog(parent, url); d.exec(); d.deleteLater(); }
