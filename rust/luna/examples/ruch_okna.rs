//! Ruch w oknie Luny: przejście ekran główny ↔ strona, panele boczne, kursor nad kafelkami, menu i pobieranie.
//!     ruch_okna KATALOG_WYNIKÓW      (USERPROFILE i HOME → katalog tymczasowy)
use luna_app::{ext::testy, prelude::*};
use std::io::{Read, Write};

fn pump(ms: u64, mut f: impl FnMut()) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { testy::flush(); QCoreApplication::processEvents(); f(); std::thread::sleep(Duration::from_millis(1)); } }
/// Kolejne różne położenia (x, szerokość) środka okna przez `ms` – tylko widoczne (nie pod nieruchomym obrazem przejścia).
fn sledz(b: &Browser, ms: u64) -> Vec<(i64, i64)> { let s = b.ui.stack; let mut v = vec![]; pump(ms, || { if zakryte(b) { return; } let g = (s.x(), s.width()); if v.last() != Some(&g) { v.push(g); } }); v }
fn zakryte(b: &Browser) -> bool { b.s.cover.borrow().as_ref().is_some_and(|c| c.waiting()) }
fn serwer() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let p = l.local_addr().unwrap().port();
    std::thread::spawn(move || for c in l.incoming().flatten() { std::thread::spawn(move || {
        let mut c = c; let mut b = [0u8; 4096]; let n = c.read(&mut b).unwrap_or(0); let q = String::from_utf8_lossy(&b[..n]).into_owned();
        if q.starts_with("GET /plik") {
            let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"Bardzo długa nazwa instalatora programu do montażu filmów 2026.zip\"\r\nContent-Length: 60000000\r\n\r\n");
            for _ in 0..600 { if c.write_all(&[7u8; 100000]).is_err() { return; } std::thread::sleep(Duration::from_millis(40)); }
        } else { let h = "<title>Strona</title><body style='background:#234;color:#fff'><h1>Strona testowa</h1>"; let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{h}", h.len()); }
    }); }); p
}
fn go() {
    let a: Vec<String> = std::env::args().collect(); assert!(paths().base_home.to_string_lossy().contains("Temp"), "tylko tymczasowy katalog domowy");
    ab::register_schemes(); let app = app_new(&a[..1]); testy::setup(9); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") };
    install_crash_log(); load_local_fonts(); QCoreApplication::setApplicationName("Luna"); luna_app::hooks::install(); app.setStyleSheet(&full_style());
    let out = PathBuf::from(&a[1]); let _ = std::fs::create_dir_all(&out); let zle = Cell::new(0); let ok = |b: bool, t: &str| { println!("{} {t}", if b { "ok" } else { zle.set(zle.get() + 1); "BŁĄD" }); };
    let zapisz = |x: &QWidget, n: &str| { x.grab().save_s_s(&out.join(format!("{n}.png")).to_string_lossy(), "PNG"); }; let u = format!("http://127.0.0.1:{}/", serwer());
    let b = luna_app::start::open_main(); b.w.resize_i_i(1500, 1000); pump(1500, || {}); if a.get(2).is_some_and(|x| x == "panele") { let h = b.host(); for s in [&h.left, &h.right] { s.set_user_collapsed(false); } b.update_sidebars(None); pump(700, || {}); } let dom = b.cur().unwrap();
    println!("ekran główny: {:?}", (b.ui.stack.x(), b.ui.stack.width()));
    b.new_tab(NewTab { activate: true, ..Default::default() }).go(&u); let v = sledz(&b, 1200); println!("nowa strona: {v:?}"); let str_ = b.cur().unwrap(); let szer = b.ui.stack.width();
    b.activate(&dom); let v = sledz(&b, 700); println!("strona → ekran główny: {v:?}"); ok(v.len() == 1, "powrót na ekran główny bez przeskoku"); zapisz(&b.w, "dom");
    let t = Instant::now(); b.activate(&str_); println!("przełączenie: {} ms", t.elapsed().as_millis()); let mut n = 0; let s = b.ui.stack; let mut v = vec![]; let bf = b.ui.bg.w; let t0 = Instant::now();
    pump(2500, || { let g = (s.x(), s.width()); if !zakryte(&b) && v.last() != Some(&g) { v.push(g); } if n < 4 && t0.elapsed().as_millis() as u64 > n * 60 + 10 { zapisz(&bf, &format!("przejscie{n}")); n += 1; } });
    println!("ekran główny → strona: {v:?}"); ok(v == [(0, szer)] || v.len() == 1, "przejście na kartę bez przeskoku"); ok(b.s.cover.borrow().as_ref().is_none_or(|c| !c.here()), "obraz przejścia zniknął"); zapisz(&b.w, "strona");
    for _ in 0..3 { let t = Instant::now(); let pm = b.ui.bg.w.grab(); let x = t.elapsed().as_millis(); let t = Instant::now(); b.view_change(false); b.view_change(true); println!("grab {x} ms ({}), osłona {} ms", pm.width(), t.elapsed().as_millis()); pump(700, || {}); }
    for _ in 0..6 { b.activate(&dom); pump(25, || {}); b.activate(&str_); pump(25, || {}); } pump(500, || {}); ok(b.is_cur(&str_) && b.ui.stack.width() == szer, "szybkie przełączanie");
    b.activate(&dom); pump(600, || {});
    let baza = b.ui.stack.width(); let mut ile = 0; for n in 0..30 { let ai = n % 3 == 0; for _ in 0..2 { if ai { b.toggle_assistant() } else { b.toggle_webapps() } pump(if n % 4 == 3 { 120 } else { 430 }, || {}); } pump(420, || {}); if b.ui.stack.width() != baza { ile += 1; } }
    println!("panele 30× tam i z powrotem: źle {ile}"); ok(ile == 0, "po zamknięciu panelu środek wraca na miejsce");
    for (co, i) in [("komunikatory", 1), ("asystent", 0)] {
        let klik = || if i == 1 { b.toggle_webapps() } else { b.toggle_assistant() }; let p = if i == 1 { b.apps() } else { b.ai() }.w;
        for ruch in ["otwarcie", "zamknięcie"] {
            let s0 = b.ui.stack.width(); klik(); let v = sledz(&b, 800); let s1 = b.ui.stack.width(); let mut skok = 0; let mut last = s0; for x in &v { skok = skok.max((x.1 - last).abs()); last = x.1; }
            println!("{co} {ruch}: {s0} → {s1}, kroków {}, największy {skok}", v.len()); ok(v.len() > 8 && skok < 130, &format!("{co}: {ruch} płynnie")); if ruch == "otwarcie" { zapisz(&b.w, co); ok(p.isVisible() && p.x() + p.width() == bf.width(), "panel przy krawędzi"); } else { ok(!p.isVisible(), "panel schowany"); }
        }
        klik(); pump(80, || {}); klik(); pump(60, || {}); klik(); pump(700, || {}); ok(p.isVisible() && b.ui.stack.x() + b.ui.stack.width() <= p.x(), "klikanie w trakcie ruchu"); klik(); pump(600, || {});
    }
    b.toggle_webapps(); pump(600, || {}); b.toggle_assistant(); pump(600, || {}); ok(b.ai().w.isVisible() && !b.apps().w.isVisible(), "jeden panel naraz"); b.toggle_assistant(); pump(600, || {});
    let g = dom.home.grid; let vp = g.viewport(); testy::mouse(&vp, 5, 45.0, 40.0, 0, 0); ok(vp.testAttribute(38), "rączka nad kafelkiem");
    testy::mouse(&vp, 5, 1.0, vp.height() as f64 - 1.0, 0, 0); ok(!vp.testAttribute(38), "zwykły kursor obok kafelków");
    for k in txt::WIDGETS().d().keys() { b.store.set_wcfg(&k, true, &dict! {"on" => true}); } pump(2500, || {}); let h = b.host(); let n = h.left.frames().len() + h.right.frames().len(); let x = testy::no_hand(&b.w); ok(n > 10 && x.is_empty(), &format!("rączka na wszystkich przyciskach okna i {n} widgetów {x}")); zapisz(&b.w, "widgety"); zapisz(&h.left.inner, "lewy"); zapisz(&h.right.inner, "prawy");
    b.show_burger(); pump(500, || {}); zapisz(&b.ui.burger_m, "menu"); b.ui.burger_m.close(); pump(400, || {});
    b.activate(&str_); b.web().unwrap().w.setUrl(&QUrl::new_s(&format!("{u}plik"))); pump(5000, || {}); let dm = downloads().unwrap(); let it = dm.items(); ok(it.len() == 1 && dm.speed(&it[0]) > 1e5, "prędkość pobierania"); println!("{}", download_text(it[0].receivedBytes(), it[0].totalBytes(), dm.speed(&it[0])));
    b.show_burger(); pump(900, || {}); zapisz(&b.ui.burger_m, "menu_pobieranie"); b.ui.burger_m.close(); pump(300, || {}); let d = DownloadsDialog::new(&b.br()); d.w.show(); pump(900, || {}); zapisz(&d.w, "pobrane"); d.w.close();
    b.downloads_menu(&b.ui.burger_m); zapisz(&b.ui.burger_m, "lista"); it[0].cancel(); pump(300, || {}); println!("błędów {}", zle.get()); b.w.close(); pump(500, || {});
}
fn main() { prepare_process(); let r = std::panic::catch_unwind(go); luna_app::start::cleanup(); exit_process(r.is_err() as i32) }
