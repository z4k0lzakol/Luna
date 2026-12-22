#![allow(non_snake_case)]
//! Wykonuje testy/scenariusz.txt wersją w Rust – to samo co testy/scenariusz.py oryginałem; porównuje testy/porownaj.sh.
use luna_base::{data_file, paths, txt, Store};
use luna_core::{qt::*, *};
use luna_page::*;
use luna_ui::{NoticeBar, get_attr, set_attr};
use std::{any::Any, cell::{Cell, RefCell}, collections::HashMap, rc::Rc, time::{Duration, Instant}};

#[derive(Default)] struct St { log: Vec<String>, v: HashMap<String, WebView>, ok: HashMap<String, Rc<Cell<i64>>>, win: HashMap<String, QWidget>, adopt: Vec<WebView>, args: Vec<String> }
thread_local! { static T: RefCell<St> = RefCell::default(); static PIP: RefCell<W<PipWindow>> = RefCell::new(W::none()); static PEEK: RefCell<W<PeekOverlay>> = RefCell::new(W::none()); }
fn t<R>(f: impl FnOnce(&mut St) -> R) -> R { T.with(|t| f(&mut t.borrow_mut())) }
fn norm(s: &str) -> String { let a = t(|t| t.args.clone()); let mut s = s.replace(PW_KEY.as_str(), "KEY:"); for (i, k) in ["P", "S", "Z"].iter().enumerate() { s = s.replace(&a[i], k); } s.replace("?rs", "?W").replace(&*paths().home.to_string_lossy(), "DOM") }
fn line(s: &str) { let s = norm(s); t(|t| t.log.push(s)) }
macro_rules! ev { ($($x:expr),*) => {{ let mut s = String::from(" "); $( s.push(' '); let v: V = $x.into(); match v.str() { Some(x) => s.push_str(x), None => s.push_str(&v.compact()) } )* line(&s); }} }
fn l<const N: usize>(a: [V; N]) -> List { a.into_iter().collect() }
fn until(f: impl Fn() -> bool, ms: u64) -> bool { let e = Instant::now(); while e.elapsed() < Duration::from_millis(ms) { if f() { return true; } wait(20); } false }
fn v(n: &str) -> WebView { t(|t| t.v[n].clone()) }

struct Osl;
impl Shield for Osl {
    fn install(&self, p: &QWebEngineProfile) { ev!("install", p.isOffTheRecord()) }
    fn prepare(&self, _: &QWebEnginePage, u: &QUrl, main: bool) { ev!("prepare", u.toString().chars().take(60).collect::<String>(), main) }
    fn popup_blocked(&self, u: &QUrl, o: &QUrl) -> bool { ev!("popup?", u.toString(), o.toString()); u.toString().contains("reklama") }
    fn has_psl(&self) -> bool { false } fn registrable(&self, h: &str) -> String { h.into() } fn public_suffix(&self, h: &str) -> String { h.into() }
}
struct Okno;
impl PageBrowser for Okno {
    fn go_home(&self) { ev!("go_home") }
    fn open_url_new_tab(&self, u: &str, c: &str) { ev!("nowa karta", u, c) }
    fn raise_window(&self) { ev!("okno na wierzch") }
    fn adopt_popup(&self, v: &WebView, own: &Rc<dyn TabOwner>) { let n = own.as_any().downcast_ref::<Karta>().unwrap().n.clone(); ev!("adopt", v.url(), n); v.w.setParent(Nil); v.set_owner(Some(own.clone())); v.w.resize_i_i(800, 600); v.w.show(); t(|t| t.adopt.push(v.clone())); }
    fn page_context_menu(&self, _: &WebView, d: &PageMenu, hid: &str, _: &QPoint) {
        ev!("menu", dict! {"link" => d.link.as_str(), "link_text" => d.link_text.as_str(), "media" => d.media, "media_url" => d.media_url.as_str(), "sel" => d.sel.as_str(), "edit" => d.edit, "miss" => d.miss.as_str(), "sugg" => d.sugg.clone(), "image" => d.image, "video" => d.video, "pt" => l([d.pt.0.into(), d.pt.1.into()])}, hid)
    }
    fn tab_from_mime(&self, m: &QMimeData) -> Option<Rc<dyn Any>> { Some(Rc::new(String::from_utf8(m.data(txt::TAB_MIME)).unwrap())) }
    fn drop_tab_on_view(&self, _: &WebView, tab: Option<Rc<dyn Any>>) { ev!("upuszczono", tab.unwrap().downcast_ref::<String>().unwrap().as_str()) }
    fn pip_closed(&self, _: &WebView, t: f64, show: bool) { ev!("pip_closed", t >= 0.0, show) }
    fn open_in_split(&self, u: &str) { ev!("podział", u) }
}
struct Karta { n: String, cur: bool }
impl TabOwner for Karta {
    fn browser(&self) -> Option<Rc<dyn PageBrowser>> { Some(Rc::new(Okno)) } fn is_main(&self, _: &WebView) -> bool { true } fn is_current(&self) -> bool { self.cur } fn show_home(&self) { ev!("show_home") }
    fn sync_scroll_from(&self, _: &WebView, r: f64) { ev!("przewinięto", format!("{r:.2}")) } fn as_any(&self) -> &dyn Any { self }
}
fn wire(n: &str, v: &WebView) {
    let k = Rc::new(Cell::new(0)); t(|t| { t.ok.insert(n.into(), k.clone()); t.v.insert(n.into(), v.clone()); }); let p = &v.page; let s = |x: &str| x.to_owned();
    let m = s(n); p.pw_captured.connect_static(move |d| ev!(m.as_str(), "hasło", d)); let m = s(n); p.peek_requested.connect_static(move |u| ev!(m.as_str(), "peek", u)); let m = s(n); p.sb_skipped.connect_static(move |d| ev!(m.as_str(), "sb", d));
    let m = s(n); v.link_requested.connect_static(move |u| ev!(m.as_str(), "link", u)); let m = s(n); v.w.on_loadFinished(move |ok| { k.set(k.get() + 1); ev!(m.as_str(), "wczytano", ok) });
    let m = s(n); v.w.on_urlChanged(move |u| ev!(m.as_str(), "adres", u.toString().chars().take(90).collect::<String>())); let m = s(n); v.w.on_titleChanged(move |x| ev!(m.as_str(), "tytuł", x.chars().take(90).collect::<String>()));
}
fn view(n: &str, cont: &str, owned: bool, cur: bool, notice: bool) {
    let w = QWidget::new(); w.resize_i_i(900, 700); if notice { let b = NoticeBar::new(); b.w.setParent(w); set_attr(&w, "notice", b); }
    let v = WebView::new(w, cont); v.w.setGeometry_i_i_i_i(0, 0, 900, 700); if owned { v.set_owner(Some(Rc::new(Karta { n: n.into(), cur }))); } t(|t| t.win.insert(n.into(), w)); wire(n, &v); w.show(); w.activateWindow(); wait(50);
}
fn cb(f: impl FnOnce(Box<dyn Fn(V)>)) -> V { let r = Rc::new(RefCell::new(None)); let q = r.clone(); f(Box::new(move |v| *q.borrow_mut() = Some(v))); until(|| r.borrow().is_some(), 5000); r.take().unwrap_or("BRAK".into()) }
fn js(p: &QWebEnginePage, c: &str, world: i64) { ev!("js", cb(|f| p.runJavaScript_s_i_cb(c, world, move |r| f(r.into())))) }
fn load(n: &str, f: impl Fn(&WebView)) { let k = t(|t| t.ok[n].clone()); let a = k.get(); f(&v(n)); until(|| k.get() > a, 15000); wait(150); }
fn mouse(v: &WebView, x: i64, y: i64, right: bool, shift: bool) {
    let f = v.w.focusProxy(); let f = if f.is_null() { *v.w } else { f }; let (p, g) = (QPointF::new_f_f(x as f64, y as f64), QPointF::new_Point(&f.mapToGlobal(&QPoint::new_i_i(x, y)))); let (b, m) = (if right { 2 } else { 1 }, if shift { 0x02000000 } else { 0 });
    for (k, b1, b2) in [(5, 0, 0), (2, b, b), (3, b, 0)] { let e = QMouseEvent::new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(k, &p, &g, b1, b2, m); send_event(&f, e.0); e.delete(); }
}
fn auto(label: String, left: i64) {
    let w = QApplication::topLevelWidgets().into_iter().find(|w| w.isVisible() && w.inherits("QDialog")).unwrap_or(QWidget::null()); if w.is_null() { if left > 0 { single_shot(20, move || auto(label.clone(), left - 1)); } return; }
    let x = if w.inherits("QMessageBox") { QMessageBox(w.0).text() } else { window_texts(&w, false).join(" ") }; ev!("okno", title(&w), x, window_texts(&w, true)); press_button(&w, &label);
}
fn hid(n: &str) -> String { Highlights::for_url(&v(n).url()).at(0).get("id").s() }
fn press(p: &str, w: &QWidget) { press_button(w, if p == "retry" { "Spróbuj ponownie" } else { "Wróć" }); }
fn title(w: &QWidget) -> String { w.property("windowTitle").as_str().unwrap_or("").into() }
fn dir(p: std::path::PathBuf) -> Vec<String> { let mut v: Vec<String> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect(); v.sort(); v }
fn otp(n: &str, secret: &str, origin: &str) {   // komunikaty jak w Browser.fill_totp
    let done = |b: bool| ev!("info", if b { "Wpisano kod 2FA." } else { "Kod 2FA jest w schowku (Ctrl+V)." });
    match fill_totp(&v(n), secret, origin, done) { Totp::Moved => ev!("info", "Strona się zmieniła – kod 2FA nie został wpisany."), Totp::BadKey => (), Totp::Sent(c) => ev!("schowek", c.len() as i64) } wait(200);
}

fn compact(st: &Store, on: bool) {
    let w = QWidget::new(); w.resize_i_i(400, 200); let s = QWidget::new_Widget(w); let t = QWidget::new_Widget(w); let a = QLineEdit::new_Widget(w); s.setGeometry_i_i_i_i(0, 0, 400, 40); t.setGeometry_i_i_i_i(0, 40, 400, 40); a.setGeometry_i_i_i_i(0, 90, 200, 30); w.show(); t.hide();
    st.settings.set("compact", on); let h = CompactHover::new(w, st, &t, &s, &a); s.installEventFilter(h.w); t.installEventFilter(h.w); let o = List::new(); let look = || o.push(t.isVisible());
    let ent = |x: &QWidget, k: i64| { let e = QEvent::new(k); send_event(x, e.0); e.delete(); }; let (en, le) = (QEventE::Type::Enter, QEventE::Type::Leave);
    look(); ent(&s, en); look(); ent(&s, le); ent(&t, en); wait(900); look(); ent(&t, le); look(); wait(300); look(); wait(700); look();
    ent(&s, en); w.activateWindow(); a.setFocus(); wait(50); o.push(a.hasFocus()); ent(&s, le); wait(900); look(); w.setFocus(); wait(900); look(); w.close(); ev!("pasek narzędzi", o);
}

fn step(st: &Store, c: &List) {
    let (n, a, b, d) = (c.at(1).s(), c.at(2), c.at(3), c.at(4)); let n = n.as_str(); let page = || v(n).page.w;
    match c.at(0).s().as_str() {
        "view" => view(n, &a.s(), b.truthy(), d.b_or(true), c.at(5).b_or(true)), "go" => load(n, |v| v.w.setUrl(&QUrl::new_s(&a.s()))), "wait" => wait(c.at(1).i()), "js" => js(&page(), &a.s(), 0), "jsapp" => js(&page(), &a.s(), 1),
        "html" => load(n, |v| v.w.setHtml_s_Url(&a.s(), &QUrl::new_s(&b.s()))),
        "attrs" => { let d = Dict::new(); for (k, x) in [("ScrollAnimatorEnabled", 11), ("PluginsEnabled", 13), ("FullScreenSupportEnabled", 14), ("ScreenCaptureEnabled", 15), ("Accelerated2dCanvasEnabled", 17), ("PlaybackRequiresUserGesture", 26), ("DnsPrefetchEnabled", 29), ("PdfViewerEnabled", 30), ("ForceDarkMode", 33), ("BackForwardCacheEnabled", 37)] { d.set(k, page().settings().testAttribute(x)); } ev!("ustawienia", d) }
        "fill" => fill_login(&v(n), &a.s(), &b.s()), "fillat" => if fill_login_at(&v(n), &a.s(), &b.s(), &d.s()) { ev!("wpisano") } else { ev!("inna strona") }, "gen" => fill_generated(&v(n), &a.s()), "email" => fill_email(&v(n), &a.s()),
        "click" => mouse(&v(n), a.i(), b.i(), false, d == "shift"), "rclick" => mouse(&v(n), a.i(), b.i(), true, false),
        "drop" => { v(n).w.hide(); v(n).w.show(); wait(50); let m = QMimeData::new(); m.setData(txt::TAB_MIME, b"karta-7"); for k in [60, 61, 63] { let e = QDropEvent::new_PointF_DropAction_MimeData_MouseButton_KeyboardModifier_Type(&QPointF::new_f_f(9.0, 9.0), 2, m, 1, 0, k); e.set_accepted(false); let r = send_event(&v(n).w.focusProxy(), e.0); ev!("przeciąganie", r); } }
        "adopted" => match t(|t| (!t.adopt.is_empty()).then(|| t.adopt.remove(0))) { Some(x) => t(|t| { t.v.insert(n.into(), x); }), None => ev!("BRAK przejętej karty") },
        "popups" => ev!("okienka", popups().iter().map(|p| V::from(l([title(&p.w).into(), p.url().into(), p.w.width().into(), p.w.height().into()]))).collect::<List>()), "popjs" => js(&popups()[0].page.w, n, 0), "popclick" => mouse(&popups()[0], c.at(1).i(), a.i(), false, false),
        "del" => { let (x, w) = t(|t| (t.v.remove(n), t.win.remove(n))); x.unwrap().w.deleteLater(); if let Some(w) = w { w.close(); } wait(100); }
        "err" => match v(n).page.error() { None => ev!("błąd", V::Null), Some(e) => ev!("błąd", l([e.url.toString().into(), e.code.into(), e.text.as_str().into(), e.cert.into()])) },
        "download" => { download_url(&page(), &QUrl::new_s(&a.s())); wait(250); } "files" => ev!("pliki", dir(data_file("Pobrane testowe"))),
        "notice" => { let b = get_attr::<NoticeBar>(&v(n).w.window(), "notice").unwrap(); let q: Vec<QWidget> = (0..b.btns.count()).map(|i| b.btns.itemAt(i).widget()).collect(); ev!("pasek", b.text.text(), q.iter().map(|x| QPushButton(x.0).text()).collect::<Vec<_>>(), b.w.isVisible()); for x in q { if QPushButton(x.0).text() == a.s() { QPushButton(x.0).click(); } } }
        "auto" => auto(n.into(), 250), "full" => match fullscreen_of(&page()) { None => ev!("pełny ekran", V::Null), Some(f) => ev!("pełny ekran", l([title(&f.w).into(), f.w.isFullScreen().into(), f.hint.isVisible().into(), (f.view.page() == page()).into()])) }, "fullclose" => { fullscreen_of(&page()).unwrap().w.close(); }
        "bright" => { let i = v(n).w.grab().toImage(); ev!(if i.pixelColor_i_i(i.width() / 2, i.height() - 40).lightnessF() > 0.5 { "jasna" } else { "ciemna" }) } "dark" => set_dark(c.at(1).truthy(), &a.l().strs()),
        "hl" => { let r = cb(|f| capture_highlight(&v(n), &a.s(), &b.s(), move |x| f(x.into()))); ev!("zakreślono", r) } "hldata" => { let s = std::fs::read_to_string(data_file(".luna_zakreslenia.json")).unwrap(); let s = regex::Regex::new(r#""id": "h[0-9a-z]+""#).unwrap().replace_all(&s, "\"id\": ID").into_owned(); ev!("plik", regex::Regex::new(r#""t": \d+"#).unwrap().replace_all(&s, "\"t\": T").into_owned()) }
        "hlapply" => apply_highlights(&v(n)), "hlnote" => note_highlight(&v(n), &hid(n), &a.s()), "hlrem" => remove_highlight(&v(n), &hid(n)),
        "tr" => { let x = v(n); let new = translator_of(&x).is_none(); let q = translator_for(st, &x); if new { let w = q.weak(); q.status.connect(q.w, move |s| ev!("tłumacz", s, w.up().unwrap().done_items.get() as i64)); } q.start(a.str()); } "trrestore" => translator_of(&v(n)).unwrap().restore(),
        "trstat" => { let q = translator_of(&v(n)).unwrap(); ev!("tłumacz", l([q.active.get().into(), q.busy.get().into(), q.failed.get().into(), (q.done_items.get() as i64).into(), q.target().into()])) }
        "sb" => { let u = QUrl::new_s(&a.s()); yt_autoplay(&page(), &u); sponsor_url(st, &v(n), &u, b.truthy()); let r = cb(|f| SponsorBlock::segments(st, &youtube_id(&u), move |s| f(s.iter().map(|x| V::from(l([V::Num(x.0), V::Num(x.1), x.2.as_str().into()]))).collect::<List>().into()))); ev!("fragmenty", r) }
        "ddg" => ev!("ddg", luna_secure::vault().unwrap().data().get("ddg")), "speed" => set_speed(&v(n), a.f()),
        "pip" => { let r = cb(|f| find_video(&v(n), f)); if let Some(i) = r.dict() { ev!("film", l([i.get("url"), i.get("title")])); let p = PipWindow::new(Rc::new(Okno), &v(n), &i); p.w.show(); PIP.with(|x| *x.borrow_mut() = p.weak()); } else { ev!("film", V::Null) } }
        "compact" => compact(st, c.at(1).truthy()), "resume" => resume_video(&v(n), a.f()), "pipstate" => match PIP.with(|p| p.borrow().up()).filter(|p| alive(p.w.0)) { None => ev!("pip", V::Null), Some(p) => { ev!("pip", l([p.w.width().into(), p.w.height().into(), p.youtube().into(), p.web.url().into()])); js(&p.web.page.w, "!!window.__lunaV&&document.querySelector('video').style.position", 1); } }, "pipclose" => PIP.with(|p| p.borrow().up()).unwrap().finish(c.at(1).truthy()),
        "otpn" => ev!("pola", cb(|f| otp_fields(&v(n), move |x| f(x.into())))), "otp" => otp(n, &a.s(), &b.s()), "probe" => ev!("formularz", cb(|f| probe_address(&v(n), f))), "addr" => ev!("adres", cb(|f| fill_address(&v(n), &a.d(), f))),
        "pick" => ev!("element", cb(|f| pick_element(&v(n), a.int().map(|x| (x, b.i())), d.i(), f))), "pickhide" => pick_hide(&v(n), &a.s()), "scroll" => scroll_sync(&v(n).w, a.truthy()), "scrollset" => scroll_set(&v(n).w, a.f()),
        "peek" => { let o = PEEK.with(|p| p.borrow().up()).unwrap_or_else(|| { let w = QMainWindow::new(); w.setCentralWidget(QWidget::new()); w.resize_i_i(1000, 700); w.show(); let o = PeekOverlay::new(w.centralWidget(), Rc::new(Okno)); PEEK.with(|p| *p.borrow_mut() = o.weak()); o }); o.open(n, &a.s()); }
        "peekstate" => { let o = PEEK.with(|p| p.borrow().up()).unwrap(); let g = o.card.geometry(); ev!("podgląd", l([o.w.isVisible().into(), o.title.text().into(), o.current_url().into(), o.view().unwrap().container.as_str().into(), l([g.x().into(), g.y().into(), g.width().into(), g.height().into()]).into()])) }
        "peekcmd" => { let o = PEEK.with(|p| p.borrow().up()).unwrap(); match n { "tab" => o.to_tab(), "split" => o.to_split(), _ => o.close_peek() } }
        "privdrop" => drop_private_profile(), "disk" => { let p = paths().home.join(".luna_profile"); ev!("profile na dysku", dir(p.join("kontenery")), dir(p)) }
        "crash" => { page().triggerAction(2); v(n).w.setUrl(&QUrl::new_s("chrome://crash")); } "cover" => ev!("zasłona", CrashCover::on_view(&v(n).w).is_some_and(|c| c.w.isVisible())), "coverbtn" => press(&a.s(), &CrashCover::on_view(&v(n).w).unwrap().w),
        "errlog" => { let s = std::fs::read_to_string(data_file(".luna_bledy.log")).unwrap_or_default(); let r = regex::Regex::new(r"kod -?\d+").unwrap(); let mut o: Vec<String> = s.lines().filter(|x| !x.is_empty() && !x.starts_with("---")).map(|x| r.replace_all(x, "kod N").into_owned()).collect(); o.sort(); ev!("dziennik", o) }
        "counts" => ev!("stron", !luna_pages().is_empty(), "okienek", popups().len() as i64), x => ev!("NIEZNANE", x),
    }
}
fn main() {
    let h = std::panic::take_hook(); std::panic::set_hook(Box::new(move |i| { h(i); std::process::exit(101) }));
    let a: Vec<String> = std::env::args().skip(1).collect(); let home = std::env::var("USERPROFILE").unwrap_or_default(); assert!(home.contains("scratchpad"), "tylko tymczasowy katalog domowy");
    let (out, plan) = (a[3].clone(), std::fs::read_to_string(&a[4]).unwrap()); let base = format!("http://127.0.0.1:{}", a[0]); t(|t| t.args = a.clone());
    let _app = app_new(&["luna".into()]); _app.setProperty("quitOnLastWindowClosed", &json!(false)); std::fs::create_dir_all(data_file("Pobrane testowe")).unwrap();
    page_hooks(|h| { *h.notice.borrow_mut() = Some(Rc::new(|w| get_attr::<NoticeBar>(w, "notice").map(|b| (*b).clone()))); *h.test_url.borrow_mut() = Some(Rc::new(move |u| u.replace("https://sponsor.ajay.app/api/skipSegments", &format!("{base}/sb")).replace("https://translate.googleapis.com/translate_a/t?client=gtx&sl=auto&", &format!("{base}/tr?")))); });
    luna_base::hooks(|h| *h.downloads.borrow_mut() = Some(Rc::new(|_| { DownloadManager::install(); }))); luna_secure::set_vault(Some(luna_secure::Vault::new())); set_shield(Some(Rc::new(Osl)));
    let st = Store::new(); let d = downloads().unwrap(); d.set_folder(Some(&data_file("Pobrane testowe").to_string_lossy())); d.started.connect_static(|n| ev!("pobieranie", n)); let d2 = d.clone(); d.finished.connect_static(move |r| ev!("pobrano", std::path::Path::new(&d2.path(&r)).file_name().unwrap().to_string_lossy().into_owned()));
    let only = std::env::var("TYLKO").unwrap_or_default();
    single_shot(0, move || {
        let mut on = true;
        for s in plan.lines() {
            if s.is_empty() || s.starts_with('#') { continue; }
            if s.starts_with("==") { on = only.is_empty() || only.split(',').chain(["profil"]).any(|x| s.contains(x)); t(|t| t.log.push(s.into())); println!("{s}"); continue; }
            if !on { continue; }
            let c = V::parse(&s.replace("{P}", &a[0]).replace("{S}", &a[1]).replace("{Z}", &a[2]).replace("{W}", "rs")).expect(s); line(&c.compact()); step(&st, &c.l());
        }
        std::fs::write(&out, t(|t| t.log.join("\n")) + "\n").unwrap(); close_pages(); println!("stron po zamknięciu: {}, profili: {}", luna_pages().len(), all_profiles().len()); luna_base::exit_process(0);
    });
    QApplication::exec();
}
