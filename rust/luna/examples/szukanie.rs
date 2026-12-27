//! Szukanie w Lunie w trudnych warunkach: brak sieci, wolna sieć, literówki, znaki specjalne, bardzo długi tekst, brak wyników.
//!     szukanie [folder na obrazy palety]     (USERPROFILE i HOME → katalog tymczasowy)
use luna_app::{ext::testy, prelude::*};

type Pyt = (String, Rc<dyn Fn(HttpReply)>);
thread_local! { static ILE: Cell<(i32, i32)> = const { Cell::new((0, 0)) }; static SIEC: RefCell<Vec<Pyt>> = const { RefCell::new(vec![]) }; }
fn ok(co: &str, b: bool) { ILE.with(|x| { let (a, c) = x.get(); x.set((a + 1, c + !b as i32)); }); println!("{} {co}", if b { "ok " } else { "ŹLE" }); }
fn pump(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { testy::flush(); QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
fn pisz(e: &QLineEdit, t: &str, ms: u64) { e.setFocus(); for c in t.chars() { testy::key(e, 0, 0, &c.to_string()); pump(ms); } }
fn wiersze(l: &QListWidget) -> Vec<String> { (0..l.count()).map(|i| l.item(i).text()).collect() }
fn pytania() -> Vec<String> { SIEC.with(|s| s.borrow().iter().map(|x| x.0.clone()).collect()) }
/// Odpowiada na najstarsze pytanie: podpowiedzi albo błąd.
fn odpowiedz(l: Option<&[&str]>) { let x = SIEC.with(|s| { let mut s = s.borrow_mut(); (!s.is_empty()).then(|| s.remove(0)) }); let Some((_, f)) = x else { return ok("jest pytanie do sieci", false) }; f(match l { Some(l) => HttpReply { json: list!["", l.iter().map(|x| V::from(*x)).collect::<List>()].into(), status: Some(200), ..Default::default() }, None => HttpReply { err: Some("brak sieci".into()), ..Default::default() } }); }

fn go() {
    let a: Vec<String> = std::env::args().collect(); assert!(paths().base_home.to_string_lossy().contains("Temp"), "tylko tymczasowy katalog domowy");
    ab::register_schemes(); no_vsync(); let app = app_new(&a[..1]); testy::setup(9); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") };
    install_crash_log(); load_local_fonts(); QCoreApplication::setApplicationName("Luna"); luna_app::hooks::install(); app.setStyleSheet(&full_style());
    let h = |n: &str, u: &str, k: i64| V::from(dict! {"name" => n, "url" => u, "t" => now() as i64 - 60, "n" => k});
    write_json(&hist_path(), list![h("YouTube", "https://www.youtube.com/", 9), h("Żółwie morskie", "https://zwierzeta.example/zolwie", 3), h("Prognoza pogody", "https://meteo.example/prognoza", 5), h("Prognoza pogody", "https://www.meteo.example/prognoza/?utm_source=x#mapa", 1), h("", "https://bez-tytulu.example/", 1)]);
    let b = luna_app::start::open_main(); b.w.resize_i_i(1400, 800); home_hooks(|h| *h.http.borrow_mut() = Some(Rc::new(|u, f| { SIEC.with(|s| s.borrow_mut().push((u.into(), f))); true })));
    Bookmarks::add_many(&[dict! {"title" => "Łódź – mapa miasta", "url" => "https://mapa.example/lodz", "folder" => "Podróże"}, dict! {"title" => "Przepis na żurek", "url" => "https://kuchnia.example/zurek", "folder" => ""}]); pump(1500);

    // --- pasek adresu i sieć
    let e = HomeBrowser::address(&b); let lista = || HomeBrowser::suggest(&b).get().filter(|p| p.w.isVisible()).map(|p| wiersze(&p.list)).unwrap_or_default(); let czysto = || { e.clear(); SIEC.with(|s| s.borrow_mut().clear()); pump(150); };
    pisz(&e, "kot", 5); ok("szybkie pisanie nie pyta przy każdej literze", pytania().len() <= 1); pump(150); let n = pytania(); ok("po przerwie jedno pytanie o cały tekst", n.len() == 1 && n[0].contains("kot")); odpowiedz(Some(&["kotlet schabowy", "kot", "koty rasowe", "kotlet schabowy"])); pump(30);
    let l = lista(); ok("podpowiedzi bez powtórek", l.iter().filter(|x| *x == "kotlet schabowy").count() == 1 && l.iter().filter(|x| *x == "kot").count() == 1); ok("pierwszy wiersz to wpisany tekst", l.first().is_some_and(|x| x == "kot"));
    pisz(&e, "l", 5); pump(150); odpowiedz(None); pump(30); let l = lista(); ok("po błędzie sieci zostają pasujące podpowiedzi", l.contains(&"kotlet schabowy".into())); ok("a niepasujące znikają", !l.contains(&"koty rasowe".into()));
    pisz(&e, "e", 5); pump(200); ok("po błędzie Luna przez chwilę nie pyta", pytania().is_empty()); ok("lista dalej działa", !lista().is_empty()); pump(2000); pisz(&e, "t", 5); pump(200); ok("a potem pyta znowu", pytania().len() == 1); odpowiedz(Some(&["kotlet mielony"])); pump(30); ok("i pokazuje nową odpowiedź", lista().contains(&"kotlet mielony".into())); czysto();
    pisz(&e, "zolw", 5); pump(150); ok("bez polskich znaków znajduje Żółwie", lista().iter().any(|x| x == "Żółwie morskie")); czysto();
    pisz(&e, "youtbe", 5); pump(150); ok("literówka: youtbe → YouTube", lista().iter().any(|x| x == "YouTube")); ok("Enter dalej szuka wpisanego tekstu", lista()[0] == "youtbe"); czysto();
    pisz(&e, "prognoza", 5); pump(150); ok("ta sama strona pod dwoma adresami raz", lista().iter().filter(|x| *x == "Prognoza pogody").count() == 1); czysto();
    for t in ["%", "&&", "??", "#", "\\", "<b>x</b>", "a+b=c&d", "\"cytat\"", "ąćęłńóśźż", "🙂🙂", "://", "http://", "1/0", "((("] { pisz(&e, t, 2); pump(120); let l = lista(); ok(&format!("znaki specjalne: {t}"), l.first().is_some_and(|x| x.contains(t.trim()))); let p = pytania(); if let Some(p) = p.first() { ok("  adres pytania poprawny", QUrl::new_s(p).isValid() && !p.contains(' ')); } czysto(); }
    let dlugi = "bardzo długi wklejony tekst ".repeat(400); let t = Instant::now(); e.clear(); e.setFocus(); e.insert(&dlugi); pump(30); ok(&format!("wklejone {} znaków: {} ms", dlugi.chars().count(), t.elapsed().as_millis()), t.elapsed().as_millis() < 200); pump(200); ok("o tak długi tekst nie pyta sieci", pytania().is_empty()); czysto();
    pisz(&e, "   ", 5); pump(150); ok("same spacje: bez listy i bez pytania", lista().is_empty() && pytania().is_empty()); czysto();

    // --- paleta i szukanie kart
    let t = b.new_tab(NewTab { activate: false, ..Default::default() }); *t.title.borrow_mut() = "Żółta łódź podwodna".into(); *t.pending.borrow_mut() = "https://muzyka.example/lodz".into();
    b.search_tabs(); let p = b.s.tab_search.borrow().up().unwrap(); pisz(&p.edit, "lodz", 3); ok("szukanie kart bez polskich znaków", p.list.count() == 1); p.edit.clear(); pisz(&p.edit, "podwdona", 3); ok("szukanie kart z literówką", p.list.count() == 1); p.edit.clear(); pisz(&p.edit, "xyz", 3); ok("brak kart: pusta lista", p.list.count() == 0); testy::key(&p.edit, 0x0100_0004, 0, "\r"); p.w.hide();
    b.palette(); let p = b.s.palette.borrow().up().unwrap(); pisz(&p.edit, "historia", 3); ok("paleta: dokładne trafienie na górze", p.list.item(0).text().starts_with("Historia")); p.edit.clear(); pisz(&p.edit, "hisotria", 3); let l = wiersze(&p.list); ok("paleta: przy literówce Enter szuka w sieci", l[0].starts_with("Szukaj w sieci: hisotria")); ok("a polecenie stoi niżej", l.iter().any(|x| x.starts_with("Historia"))); if let Some(f) = a.get(1) { for (i, q) in ["mikser", "tablica", "rok w", "spokojny", "384400/12742", "noc", "", "m"].iter().enumerate() { p.edit.clear(); pisz(&p.edit, q, 3); pump(60); println!("{q}: {:?}", wiersze(&p.list)); p.w.grab().save_s_s(&format!("{f}/paleta{}.png", i + 1), "PNG"); } }
    p.edit.clear(); pisz(&p.edit, "zurek", 3); ok("paleta: zakładka bez polskich znaków", p.list.item(0).text().starts_with("Przepis na żurek")); p.w.hide(); pump(50);

    // --- okna z listami
    let br = b.br(); let d = BookmarksDialog::new(&br); d.w.show(); pump(100); let znajdz = |e: &QLineEdit, l: &QListWidget, t: &str| { e.setText(t); pump(140); wiersze(l) };
    ok("zakładki: „lodz”", znajdz(&d.search, &d.list, "lodz").contains(&"Łódź – mapa miasta".into())); ok("zakładki: folder", znajdz(&d.search, &d.list, "podroze mapa").len() == 2); ok("zakładki: literówka", znajdz(&d.search, &d.list, "pzrepis").contains(&"Przepis na żurek".into())); ok("zakładki: brak wyników", znajdz(&d.search, &d.list, "nic takiego tu nie ma").is_empty()); d.search.clear(); ok("zakładki: po wyczyszczeniu od razu wszystkie", d.list.count() >= 4); d.w.deleteLater();
    b.store.settings.set("history_grid", false); let d = HistoryDialog::new(&br); d.w.show(); pump(100); ok("historia: „zolwie”", znajdz(&d.search, &d.list, "zolwie").contains(&"Żółwie morskie".into())); ok("historia: literówka", znajdz(&d.search, &d.list, "progonza").len() >= 2); ok("historia: kolejność słów", znajdz(&d.search, &d.list, "morskie zolwie").len() == 2);
    b.store.add_recent("Nowa strona", "https://nowa.example/"); d.search.clear(); ok("historia: nowy wpis od razu na liście", { d.fill(); wiersze(&d.list).contains(&"Nowa strona".into()) }); d.w.deleteLater();
    let d = SettingsDialog::new(&br); d.w.show(); pump(100); ok("ustawienia: „hasło”", { let l = znajdz(&d.search, &d.found, "hasło"); pump(900); !l.is_empty() || d.found.count() > 0 }); ok("ustawienia: literówka", { znajdz(&d.search, &d.found, "wyszukiwrka"); pump(300); d.found.count() > 0 }); ok("ustawienia: brak wyników", { znajdz(&d.search, &d.found, "qqqq"); d.found.count() == 0 }); d.w.deleteLater(); pump(100);

    // --- ikony: nowa ikona strony pokazuje się od razu mimo pamięci
    let u = "https://ikona.example/"; let barwa = |i: QIcon| i.pixmap_i_i(64, 64).toImage().pixelColor(&QPoint::new_i_i(32, 32)).name(); let przed = barwa(mini_icon("x", u)); let _ = std::fs::create_dir_all(icons_dir()); let pm = QPixmap::new_i_i(64, 64); pm.fill_Color(&col("#ff0000")); pm.save_s_s(&icon_path(u).to_string_lossy(), "PNG"); icon_saved(); ok("nowa ikona strony od razu widoczna", barwa(mini_icon("x", u)) == "#ff0000" && przed != "#ff0000");
    b.w.close(); pump(300);
}
fn main() { prepare_process(); let r = std::panic::catch_unwind(go); let (n, zle) = ILE.get(); println!("sprawdzeń: {n}, błędów: {zle}{}", if r.is_err() { ", PRZERWANE" } else { "" }); luna_app::start::cleanup(); exit_process((r.is_err() || zle > 0) as i32) }
