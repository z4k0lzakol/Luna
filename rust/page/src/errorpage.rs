//! Własna strona błędu i zasłona po awarii procesu strony.
//! Gdy strona się nie wczyta (brak internetu, zły adres, serwer nie odpowiada, zły certyfikat), Luna zastępuje treść domyślnej
//! strony błędu silnika polskim komunikatem w swoim stylu. Adres karty zostaje prawdziwy, więc „Spróbuj ponownie” i przycisk
//! Odśwież wczytują stronę jeszcze raz, a historia (Wstecz) działa jak zwykle.
use crate::*;
use luna_base::txt;
use luna_core::{qt::*, *};
use luna_ui::{WidgetExt, clear_pixmap, escape, get_attr, hand, set_attr, sub_widget};
use Qt::AlignmentFlag as Al;

pub fn error_icon_svg(kind: &str, color: &str) -> String {
    let i = txt::ERROR_ICONS().d(); let i = if i.has(kind) { i.get(kind) } else { i.get("alert") };
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>", i.s())
}
/// (ikona, tytuł, opis, ponów_po_powrocie_sieci) dla kodu błędu sieci Chromium (net::ERR_…).
pub fn net_error_text(code: i64, host: &str, cert: bool) -> (&'static str, &'static str, String, bool) {
    let h = if host.is_empty() { "ta strona" } else { host };
    if cert || (-299..=-200).contains(&code) {
        return ("lock", "Połączenie nie jest bezpieczne", format!("Certyfikat strony {h} jest nieprawidłowy, wygasł albo należy do innej strony. Luna jej nie otworzyła, żeby nikt nie mógł podejrzeć ani podmienić przesyłanych danych."), false);
    }
    match code {
        -106 => ("offline", "Brak połączenia z internetem", "Sprawdź Wi-Fi albo kabel sieciowy. Strona wczyta się sama, gdy połączenie wróci.".into(), true),
        -105 | -137 => ("search", "Nie można znaleźć strony", format!("Adres {h} nie istnieje albo serwer nazw (DNS) nie odpowiada. Sprawdź, czy adres jest wpisany poprawnie."), true),
        -102 => ("plug", "Serwer odmówił połączenia", format!("{h} nie przyjmuje teraz połączeń. Strona może być wyłączona albo działać pod innym adresem."), false),
        -7 | -118 => ("clock", "Strona nie odpowiada", format!("{h} zbyt długo nie odpowiada. Serwer może być przeciążony – spróbuj ponownie za chwilę."), true),
        -21 | -100 | -101 | -109 | -324 => ("offline", "Połączenie zostało przerwane", format!("Połączenie z {h} zostało nieoczekiwanie zerwane. Zwykle pomaga ponowne wczytanie strony."), true),
        -20 => ("shield", "Strona zablokowana", format!("Wczytanie {h} zablokowała Tarcza Luny albo rozszerzenie."), false),
        -310 => ("alert", "Za dużo przekierowań", format!("{h} przekierowuje w kółko i nie da się jej otworzyć. Często pomaga usunięcie ciasteczek tej strony."), false),
        -107 | -113 | -150 => ("lock", "Nie udało się nawiązać bezpiecznego połączenia", format!("{h} używa nieobsługiwanego albo przestarzałego szyfrowania."), false),
        _ => ("alert", "Nie udało się otworzyć strony", format!("Nie można teraz wczytać {h}."), false),
    }
}
/// Skrypt podmieniający domyślną stronę błędu silnika (chrome-error://) na stronę Luny. Na zwykłej stronie nic nie robi.
pub fn error_page_js(key: &str, url: &str, code: i64, err: &str, cert: bool) -> String {
    let u = QUrl::new_s(url); let host = Some(u.host()).filter(|h| !h.is_empty()).unwrap_or_else(|| u.toString());
    let (icon, title, text, auto) = net_error_text(code, &host, cert);
    let detail = escape(&host) + &if err.is_empty() { String::new() } else { format!(" · {}", escape(err)) };
    let body = format!("<div class=\"w\"><div class=\"i\">{}</div><h1>{}</h1><p>{}</p><div class=\"d\">{detail}</div><div class=\"b\"><button class=\"p\" id=\"lr\">Spróbuj ponownie</button><button id=\"lb\">Wróć</button></div></div>",
        error_icon_svg(icon, "currentColor"), escape(title), escape(&text));
    format!("(function(){{if(location.protocol!=='chrome-error:')return 'no';var K={},t=document.title;document.head.innerHTML='<meta charset=\"utf-8\"><style>'+{}+'</style>';document.title=t;\
document.documentElement.removeAttribute('style');var b=document.body;b.className='';b.removeAttribute('style');b.innerHTML={};\
document.getElementById('lr').onclick=function(){{console.log(K+'err:retry')}};document.getElementById('lb').onclick=function(){{console.log(K+'err:back')}};document.getElementById('lr').focus();{}return 'ok'}})()",
        js_str(key), js_str(txt::ERROR_PAGE_CSS), js_str(body), if auto { "window.addEventListener('online',function(){console.log(K+'err:retry')});" } else { "" })
}
/// „Wróć” na stronie błędu: poprzednia strona albo (gdy jej nie ma) ekran nowej karty.
pub fn page_go_back_or_home(page: &QWebEnginePage) {
    if page.history().canGoBack() { page.triggerAction(QWebEnginePageE::WebAction::Back); return; }
    let Some(v) = WebView::from_qt(QWebEngineView::forPage(page).0) else { return }; let Some(t) = v.owner() else { return }; let Some(b) = t.browser() else { return };
    if !t.is_main(&v) { return; }
    if t.is_current() { b.go_home() } else { t.show_home() }
}

class! {
    /// Proces strony przestał działać (awaria, brak pamięci): zasłona w stylu Luny nad stroną. „Spróbuj ponownie” uruchamia
    /// stronę od nowa w tej samej karcie (z historią), „Wróć” – poprzednia strona. Znika przy każdym wczytaniu.
    pub struct CrashCover(QWidget) { view: QWebEngineView, page: QWebEnginePage, pub retry_btn: QPushButton, pub back_btn: QPushButton }
}
const COVER: &str = "_crash_cover";
impl CrashCover {
    pub fn new(view: &QWebEngineView, page: &QWebEnginePage) -> CrashCover {
        let (view, page) = (*view, *page); let w = sub_widget("CrashCover", view);
        w.setObjectName(b"crashcover"); w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_StyledBackground, true);
        w.setStyleSheet(&format!("QWidget#crashcover{{background:#111111;}}QLabel#ct{{font-family:{};font-size:28px;color:#ececec;}}QLabel#cd{{color:#9a9a9a;font-size:14px;}}\
QLabel#ci{{background:#161616;border:1px solid #262626;border-radius:32px;}}QPushButton{{font-size:14px;font-weight:600;border-radius:18px;padding:9px 20px;border:1px solid #2d2d2d;background:#1b1b1b;color:#ececec;}}\
QPushButton:hover{{background:#232323;}}QPushButton#cp{{background:#ececec;color:#111111;border-color:#ececec;}}QPushButton#cp:hover{{background:#ffffff;}}", txt::SERIF));
        let lay = QVBoxLayout::new_Widget(w); lay.addStretch_i(3);
        let ic = QLabel::new(); ic.setObjectName(b"ci"); ic.setFixedSize_i_i(64, 64); ic.setAlignment(Al::AlignCenter);
        let dpr = Some(w.dpr()).filter(|d| *d != 0.0).unwrap_or(1.0); let s = (28.0 * dpr) as i64; let pm = clear_pixmap(s, s);
        let svg = QSvgRenderer::new_y(error_icon_svg("crash", "#c9c9c9").as_bytes()); let p = QPainter::new_PaintDevice(&pm); svg.render(p); p.end(); p.delete(); svg.deleteLater();
        pm.setDevicePixelRatio(dpr); ic.setPixmap(&pm);
        let centered = |x: &QWidget| { let r = QHBoxLayout::new(); r.addStretch(); r.addWidget(x); r.addStretch(); r };
        lay.addLayout(centered(&ic)); lay.addSpacing(20);
        let t = QLabel::new_s("Ta strona przestała działać"); t.setObjectName(b"ct"); t.setAlignment(Al::AlignCenter);
        let d = QLabel::new_s("Proces strony został nieoczekiwanie zamknięty, np. z braku pamięci. Pozostałe karty działają normalnie. Wczytaj stronę ponownie – historia karty zostaje.");
        d.setObjectName(b"cd"); d.setWordWrap(true); d.setAlignment(Al::AlignCenter); d.setFixedWidth(440);
        lay.addWidget(t); lay.addSpacing(10); lay.addLayout(centered(&d)); lay.addSpacing(24);
        let retry = QPushButton::new_s("Spróbuj ponownie"); retry.setObjectName(b"cp"); let back = QPushButton::new_s("Wróć"); hand(&retry); hand(&back);
        let row = QHBoxLayout::new(); row.addStretch(); row.addWidget(retry); row.addSpacing(10); row.addWidget(back); row.addStretch(); lay.addLayout(row); lay.addStretch_i(4);
        let me = CrashCover::make(w, view, page, retry, back);
        retry.on_clicked(bind!(me, |_| me.retry())); back.on_clicked(bind!(me, |_| me.back()));
        page.on_loadStarted(bind!(me, | | me.dismiss()));
        let me2 = me.clone(); w.set_eventFilter(bind!(me2 => false, |o, e| { if o.0 == me2.view.0 && e.type_() == QEventE::Type::Resize { me2.w.setGeometry(&me2.view.rect()); } false }));
        view.installEventFilter(w); w.setGeometry(&view.rect()); w.show(); w.raise_(); retry.setFocus(); me
    }
    /// Zasłona na widoku, jeśli jest.
    pub fn on_view(view: &QWebEngineView) -> Option<CrashCover> { get_attr::<W<CrashCover>>(view, COVER).and_then(|c| c.up()).filter(|c| living(c.w.0)) }
    pub fn show_on(view: &QWebEngineView, page: &QWebEnginePage) {
        if !living(view.0) || !living(page.0) { return; }   // karta już zamknięta
        if let Some(c) = CrashCover::on_view(view) { c.w.raise_(); return; }
        let c = CrashCover::new(view, page); set_attr(view, COVER, c.weak());
    }
    pub fn retry(&self) { self.view.reload(); }
    pub fn back(&self) { page_go_back_or_home(&self.page); }
    pub fn dismiss(&self) {
        if CrashCover::on_view(&self.view).is_some_and(|c| c == *self) { set_attr(&self.view, COVER, W::<CrashCover>::none()); }
        self.view.removeEventFilter(self.w); self.w.hide(); self.w.deleteLater();
    }
}
