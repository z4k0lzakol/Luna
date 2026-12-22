//! Rysuje okienka stron do PNG – to samo co testy/obrazy.py oryginałem; porównuje testy/obrazy.sh.   obrazy KATALOG KATALOG_PYTHONA
use luna_base::Store;
use luna_core::{qt::*, *};
use luna_page::*;
use luna_ui::*;
use std::{any::Any, cell::{Cell, RefCell}, path::Path, rc::Rc};

struct Okno;
impl PageBrowser for Okno {
    fn go_home(&self) {}
    fn open_url_new_tab(&self, _: &str, _: &str) {}
    fn raise_window(&self) {}
    fn adopt_popup(&self, _: &WebView, _: &Rc<dyn TabOwner>) {}
    fn page_context_menu(&self, _: &WebView, _: &PageMenu, _: &str, _: &QPoint) {}
    fn tab_from_mime(&self, _: &QMimeData) -> Option<Rc<dyn Any>> { None }
    fn drop_tab_on_view(&self, _: &WebView, _: Option<Rc<dyn Any>>) {}
    fn pip_closed(&self, _: &WebView, _: f64, _: bool) {}
    fn open_in_split(&self, _: &str) {}
}
thread_local! { static OUT: RefCell<String> = RefCell::default(); static INFO: Dict = Dict::new(); }
fn info(k: &str, v: impl Into<V>) { INFO.with(|i| i.set(k, v)); }
fn ls<const N: usize>(a: [V; N]) -> List { a.into_iter().collect() }
fn title(w: &QWidget) -> String { w.property("windowTitle").as_str().unwrap_or("").into() }
fn savep(n: &str, p: &QPixmap) { p.save_s_s(&OUT.with(|o| format!("{}/{n}.png", o.borrow())), "PNG"); info(n, ls([p.width().into(), p.height().into()])); }
fn save(n: &str, w: &QWidget) { savep(n, &w.grab()); info(n, ls([w.width().into(), w.height().into()])); }
const HTML: &str = "data:text/html,<title>Strona testowa</title><body style='margin:0;background:%23345'><p style='font:20px Inter;color:white'>Tekst strony</p>";
fn view(w: i64, h: i64) -> (QWidget, WebView) { let p = QWidget::new(); p.resize_i_i(w, h); let v = WebView::new(p, ""); v.w.setGeometry_i_i_i_i(0, 0, w, h); p.show(); v.w.setUrl(&QUrl::new_s(HTML)); wait(700); (p, v) }
/// Zrzut okna pokazanego w `exec()` i zamknięcie go.
fn inside(name: String, d: &QDialog) { let q = *d; single_shot(250, move || { save(&name, &q); info(&format!("t_{name}"), title(&q)); q.reject(); }); d.exec(); }

fn main() {
    let a: Vec<String> = std::env::args().collect(); assert!(std::env::var("USERPROFILE").unwrap_or_default().contains("scratchpad"), "tylko tymczasowy katalog domowy");
    OUT.with(|o| *o.borrow_mut() = a[1].clone());
    let app = app_new(&["luna".into()]); app.setProperty("quitOnLastWindowClosed", &json!(false)); load_local_fonts(); app.setStyleSheet(&full_style());
    single_shot(0, move || {
        run(&a[2]); info("style", ""); std::fs::write(OUT.with(|o| format!("{}/info.json", o.borrow())), INFO.with(|i| V::from(i.clone()).compact())).unwrap(); close_pages(); luna_base::exit_process(0);
    });
    QApplication::exec();
}
fn run(py: &str) {
    let b: Rc<dyn PageBrowser> = Rc::new(Okno);
    for (i, (w, h)) in [(900, 600), (420, 380), (1300, 760)].into_iter().enumerate() {
        let (p, v) = view(w, h); let c = CrashCover::new(&v.w, &v.page.w); c.w.setGeometry(&v.w.rect()); c.w.show(); wait(80); save(&format!("zaslona_{i}"), &c.w); save(&format!("zaslona_okno_{i}"), &p);
    }
    for (i, (w, h)) in [(1000, 700), (613, 487)].into_iter().enumerate() {
        let m = QMainWindow::new(); m.setCentralWidget(QWidget::new()); m.resize_i_i(w, h); m.show(); let o = PeekOverlay::new(m.centralWidget(), b.clone()); o.open(HTML, "");
        save(&format!("podglad_start_{i}"), &m); wait(900); save(&format!("podglad_{i}"), &m); m.resize_i_i(w + 90, h + 41); wait(300); save(&format!("podglad_rozmiar_{i}"), &m);
    }
    let st = Store::new(); st.settings.set("translate_target", "de"); let bw = QMainWindow::new(); let long = "Długi tekst, który się zawija. ".repeat(30);
    for (i, (t, s)) in [("Guten Morgen", "Wykryty język: angielski"), (long.as_str(), "Wykryty język: nieznany")].into_iter().enumerate() {
        let q = TranslatePopup::new(bw, &st, "x", &QPoint::new_i_i(40, 50)); save(&format!("tlumacz_start_{i}"), &q.w); wait(400); q.out.setPlainText(t); q.src.setText(s); wait(80); save(&format!("tlumacz_{i}"), &q.w);
        info(&format!("tl_{i}"), ls([q.w.x().into(), q.w.y().into(), q.combo.count().into(), q.combo.currentText().into()])); q.w.close();
    }
    let (p, v) = view(800, 500);
    for k in 1..11 {
        let t = format!("spotkania.przyklad.pl prosi o dostęp do {}.", perm_name(k)); if [1, 4, 7].contains(&k) { inside(format!("zgoda_{k}"), &permission_box(&p, &t).0); }
        let n = NoticeBar::new(); n.w.setParent(p); n.w.setGeometry_i_i_i_i(0, 0, 800, 60); n.ask(&t, vec![("Zezwól".into(), None, true), ("Blokuj".into(), None, false)], "shield"); wait(80); save(&format!("pasek_{k}"), &n.w); n.w.deleteLater();
    }
    v.w.setHtml_s_Url("<title>s</title>", &QUrl::new_s("https://spotkania.przyklad.pl/x")); wait(500);
    let mut w = vec!["Notatnik".to_string(), "Bardzo długa nazwa okna, która na pewno nie zmieści się w wierszu listy wyboru".into()]; w.extend((0..12).map(|k| format!("Okno {k}")));
    for (i, (s, w)) in [(vec!["Ekran 1".to_string(), "Ekran 2".into()], w), (vec![], vec![])].into_iter().enumerate() { inside(format!("ekran_{i}"), &screen_dialog(&p, &v.w.url().host(), &s, &w).0); }
    info("anulowano", 2);
    let f = open_fullscreen(&v.page.w, &v.w); wait(400); save("pelny", &f.w); info("pelny_tytul", title(&f.w)); f.restore(); wait(200);
    // obrazek kodu QR rysuje inny pakiet – tu bierzemy gotowy z oryginału
    let n = Rc::new(Cell::new(0)); let (m, py) = (n.clone(), py.to_owned());
    page_hooks(|h| *h.qr_pixmap.borrow_mut() = Some(Rc::new(move |_, _| { let f = format!("{py}/qr_{}.png", m.get()); Path::new(&f).exists().then(|| QPixmap::new_s(&f)) })));
    for (i, u) in ["https://przyklad.pl/artykul?id=7".to_string(), format!("https://przyklad.pl/{}", "bardzo-dlugi-adres/".repeat(12)), "x".repeat(5000)].iter().enumerate() { n.set(i); inside(format!("okno_qr_{i}"), &qr_dialog(p, u)); }
    for (i, t) in ["Tytuł filmu, który jest bardzo długi i nie zmieści się w pasku okienka", ""].into_iter().enumerate() {
        let d = Dict::new(); d.set("title", t); d.set("url", HTML); d.set("t", 0); let w = PipWindow::new(b.clone(), &v, &d); w.w.show(); wait(900); save(&format!("pip_{i}"), &w.w); info(&format!("pip_g{i}"), ls([w.w.x().into(), w.w.y().into()])); w.w.close();
    }
    for (i, (f, d)) in [(None, false), (Some(0.0), false), (Some(0.01), false), (Some(0.34), false), (Some(0.5), false), (Some(1.0), false), (Some(1.7), false), (None, true)].into_iter().enumerate() {
        let c = download_icon(f, d); savep(&format!("pobieranie_{i}"), &c.pixmap_i_i(44, 44)); savep(&format!("pobieranie22_{i}"), &c.pixmap_i_i(22, 22));
    }
    for (i, (c, cert)) in [(-105, false), (-102, false), (-106, false), (-202, true), (-7, false)].into_iter().enumerate() {
        let (_p, v) = view(900, 600); v.w.setUrl(&QUrl::new_s("http://nie-ma.przyklad.pl/")); wait(1100); v.page.w.runJavaScript_s_i(&error_page_js("K", "https://przyklad.pl/x", c, "net::ERR_X", cert), 1); wait(900); save(&format!("blad_{i}"), &v.w);
    }
}
