//! Szybkość wyszukiwania i okien na pełnych danych: 1000 stron w historii, 500 zakładek, 40 kart.
//!     szybkosc      (USERPROFILE i HOME → katalog tymczasowy)
use luna_app::{ext::testy, prelude::*};

const WORDS: [&str; 12] = ["Żółta łódź", "Przepis na żurek", "Pogoda w górach", "Rower miejski", "Teleskop", "Mapa nieba", "Kurs języka", "Kino", "Księżyc", "Zdjęcia", "Muzyka", "Wiadomości"];
fn host(i: usize) -> String { format!("strona{}.example", i % 250) }
fn pump(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { testy::flush(); QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
/// Czas jednego działania razem z układem i malowaniem.
fn raz(f: impl FnOnce()) -> f64 { let t = Instant::now(); f(); testy::flush(); QCoreApplication::processEvents(); t.elapsed().as_secs_f64() * 1000.0 }
fn wypisz(co: &str, mut v: Vec<f64>) { let first = v[0]; v.sort_by(f64::total_cmp); println!("{co:44} pierwsze {first:7.1} ms   mediana {:7.1} ms   najgorsze {:7.1} ms   (n={})", v[v.len() / 2], v[v.len() - 1], v.len()); }
/// Wpisuje tekst litera po literze, potem kasuje; czasy kolejnych liter.
fn pisz(e: &QLineEdit, t: &str) -> Vec<f64> { e.setFocus(); let v = t.chars().map(|c| { let r = raz(|| testy::key(e, 0, 0, &c.to_string())); pump(12); r }).collect(); assert!(fold(&e.text()).starts_with(&fold(t)), "wpisano „{}” zamiast „{t}”", e.text()); e.clear(); pump(40); v }

fn dane() {
    let hist: List = (0..1000).map(|i| dict! {"name" => format!("{} – artykuł numer {i}", WORDS[i % 12]), "url" => format!("https://{}/artykul/{i}?a=1", host(i)), "t" => now() as i64 - i as i64 * 4000, "n" => 1 + (i % 9) as i64}).map(V::from).collect(); write_json(&hist_path(), hist);
    let _ = std::fs::create_dir_all(icons_dir()); for i in 0..200 { let pm = QPixmap::new_i_i(64, 64); pm.fill_Color(&col(["#c0392b", "#2980b9", "#27ae60"][i % 3])); pm.save_s_s(&icon_path(&format!("https://{}/", host(i))).to_string_lossy(), "PNG"); }
}
fn go() {
    let a: Vec<String> = std::env::args().collect(); assert!(paths().base_home.to_string_lossy().contains("Temp"), "tylko tymczasowy katalog domowy");
    ab::register_schemes(); no_vsync(); let app = app_new(&a[..1]); testy::setup(9); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") };
    install_crash_log(); load_local_fonts(); QCoreApplication::setApplicationName("Luna"); luna_app::hooks::install(); app.setStyleSheet(&full_style()); dane();
    let b = luna_app::start::open_main(); b.w.resize_i_i(1536, 816); b.store.settings.sub("features").set("suggest_net", false);
    Bookmarks::add_many(&(0..500).map(|i| dict! {"title" => format!("Zakładka {i}: {}", WORDS[i % 12]), "url" => format!("https://{}/zakladka/{i}", host(i)), "folder" => format!("Folder {}", i % 8)}).collect::<Vec<_>>());
    let dom = b.cur().unwrap(); for i in 0..40 { let t = b.new_tab(NewTab { activate: false, ..Default::default() }); *t.pending.borrow_mut() = format!("https://{}/karta/{i}", host(i)); } b.activate(&dom); pump(2500);
    let e = HomeBrowser::address(&b); e.setFocus(); let mut v = vec![]; for t in ["artykul", "zolta lodz", "strona12", "ksiezyc numer 7"] { v.extend(pisz(&e, t)); } wypisz("pasek adresu: jedna litera", v);
    let mut v = vec![]; for _ in 0..4 { pump(5200); v.push(raz(|| testy::key(&e, 0, 0, "a"))); assert!(!e.text().is_empty()); e.clear(); pump(50); } wypisz("pasek adresu: pierwsza litera po przerwie", v);
    let mut v = vec![]; for _ in 0..4 { v.push(raz(|| b.palette())); pump(30); b.s.palette.borrow().up().unwrap().w.hide(); pump(30); } wypisz("paleta Ctrl+K: otwarcie", v);
    b.palette(); let p = b.s.palette.borrow().up().unwrap(); wypisz("paleta Ctrl+K: jedna litera", pisz(&p.edit, "zolta lodz artykul")); p.w.hide();
    let mut v = vec![]; for _ in 0..4 { v.push(raz(|| b.search_tabs())); pump(30); b.s.tab_search.borrow().up().unwrap().w.hide(); } wypisz("szukanie kart: otwarcie", v); b.search_tabs(); let p = b.s.tab_search.borrow().up().unwrap(); wypisz("szukanie kart: jedna litera", pisz(&p.edit, "strona1")); p.w.hide(); pump(50);
    let br = b.br();
    let mut v = vec![]; for _ in 0..3 { v.push(raz(|| { let d = BookmarksDialog::new(&br); d.w.show(); d.w.deleteLater(); })); pump(60); } wypisz("zakładki: otwarcie", v);
    let d = BookmarksDialog::new(&br); d.w.show(); pump(200); wypisz("zakładki: jedna litera", pisz(&d.search, "zakladka 12")); let v = ["a", "zakladka", "zolta", "nic takiego", ""].iter().map(|q| { d.search.setText(q); raz(|| d.fill()) }).collect(); wypisz("zakładki: odświeżenie wyników", v); d.w.deleteLater(); pump(60);
    for grid in [false, true] {
        b.store.settings.set("history_grid", grid); let n = if grid { "miniatury" } else { "lista" };
        let mut v = vec![]; for _ in 0..3 { v.push(raz(|| { let d = HistoryDialog::new(&br); d.w.show(); d.w.deleteLater(); })); pump(60); } wypisz(&format!("historia ({n}): otwarcie"), v);
        let d = HistoryDialog::new(&br); d.w.show(); pump(200); let v = ["a", "zolta", "strona12", "nic takiego", ""].iter().map(|q| { d.search.setText(q); raz(|| d.fill()) }).collect(); wypisz(&format!("historia ({n}): szukanie"), v); d.w.deleteLater(); pump(60);
    }
    let mut v = vec![]; for _ in 0..3 { v.push(raz(|| { let d = SettingsDialog::new(&br); d.w.show(); d.w.deleteLater(); })); pump(60); } wypisz("ustawienia: otwarcie", v);
    let d = SettingsDialog::new(&br); d.w.show(); pump(200); d.search.setFocus(); pump(250); wypisz("ustawienia: pierwsze szukanie, litera", pisz(&d.search, "haslo")); pump(400); wypisz("ustawienia: następne szukanie, litera", pisz(&d.search, "ksiezyc")); d.w.deleteLater(); pump(60);
    let v = (0..10).map(|i| raz(|| b.store.add_recent("Nowa strona", &format!("https://nowa{i}.example/")))).collect(); wypisz("wejście na stronę: zapis do historii", v);
    let v = (0..10).map(|i| { b.store.add_recent("Nowa strona", &format!("https://nowa{i}.example/x")); let t = Instant::now(); b.store.save_settings(); t.elapsed().as_secs_f64() * 1000.0 }).collect(); wypisz("zapis ustawień i historii na dysk", v); pump(300);
    let v = (0..10).map(|_| { let t = Instant::now(); b.store.save_settings(); t.elapsed().as_secs_f64() * 1000.0 }).collect(); wypisz("zapis samych ustawień", v);
    // wycieki: okna otwierane tak jak z menu; po zamknięciu liczba widżetów wraca do stanu sprzed otwarcia
    let zamknij = || { let t = QTimer::new_Object(b.w); t.on_timeout(move || { let m = testy::modal(); if alive(m.0) && m.isVisible() { t.stop(); QDialog(m.0).reject(); t.deleteLater(); } }); t.start_i(15); };
    let okna: Vec<(&str, Box<dyn Fn()>)> = vec![("historia", Box::new(|| b.show_history())), ("zakładki", Box::new(|| b.show_bookmarks())), ("pęk kluczy", Box::new(|| b.show_keychain())), ("ustawienia", Box::new(|| b.open_settings("look"))), ("pobrane", Box::new(|| b.show_downloads())), ("zadania", Box::new(|| b.task_manager()))];
    for (n, f) in &okna { zamknij(); f(); pump(60); let n0 = testy::widgets(); for _ in 0..5 { zamknij(); f(); pump(40); } pump(400); println!("{n:12} widżety po 5 otwarciach: {n0} → {}", testy::widgets()); }
    b.w.close(); pump(300);
}
fn main() { prepare_process(); let r = std::panic::catch_unwind(go); luna_app::start::cleanup(); exit_process(r.is_err() as i32) }
