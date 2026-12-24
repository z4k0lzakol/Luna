//! Płynność okna: ile trwa każde przejście pętli zdarzeń (układ + malowanie) podczas animacji i ruchu myszy.
//!     plynnosc KATALOG_WYNIKÓW      (USERPROFILE i HOME → katalog tymczasowy)
use luna_app::{ext::testy, prelude::*};

/// Czas procesora wątku okna (ms): odróżnia liczenie od czekania.
#[cfg(windows)] fn praca() -> f64 {
    unsafe extern "system" { fn GetCurrentThread() -> isize; fn GetThreadTimes(h: isize, a: *mut u64, b: *mut u64, k: *mut u64, u: *mut u64) -> i32; }
    let (mut a, mut b, mut k, mut u) = (0, 0, 0, 0); unsafe { GetThreadTimes(GetCurrentThread(), &mut a, &mut b, &mut k, &mut u); } (k + u) as f64 / 1e4
}
#[cfg(not(windows))] fn praca() -> f64 { 0.0 }
fn start() -> Instant { static S: std::sync::OnceLock<Instant> = std::sync::OnceLock::new(); *S.get_or_init(Instant::now) }

/// Czasy (ms) kolejnych klatek przez `ms`; `f` co klatkę.
fn klatki(ms: u64, mut f: impl FnMut(u64)) -> Vec<f64> {
    let t = Instant::now(); let mut v = vec![]; let mut n = 0;
    while t.elapsed() < Duration::from_millis(ms) { let (k, c0) = (Instant::now(), praca()); f(n); testy::flush(); QCoreApplication::processEvents(); let d = k.elapsed().as_secs_f64() * 1000.0; if d > 60.0 { println!("  zacięcie {d:.0} ms (praca okna {:.0} ms) w {:.2} s", praca() - c0, start().elapsed().as_secs_f64()); } if d > 0.7 { v.push(d); } n += 1; std::thread::sleep(Duration::from_micros(500)); } v
}
/// Klatki razem z samym kliknięciem (pierwsza klatka).
fn klik(ms: u64, f: impl FnOnce()) -> Vec<f64> { let mut f = Some(f); klatki(ms, move |_| if let Some(f) = f.take() { f() }) }
fn wypisz(co: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp); if v.is_empty() { println!("{co:34} bez pracy"); return; } let q = |x: f64| v[((v.len() - 1) as f64 * x) as usize]; let (wolne, zle) = (v.iter().filter(|x| **x > 8.3).count(), v.iter().filter(|x| **x > 16.7).count());
    println!("{co:34} klatek {:4}  średnia {:5.1}  mediana {:5.1}  95% {:5.1}  najgorsza {:6.1}  >8 ms: {wolne:3}  >16 ms: {zle:3}", v.len(), v.iter().sum::<f64>() / v.len() as f64, q(0.5), q(0.95), v[v.len() - 1]);
}
fn serwer() -> u16 {
    use std::io::{Read, Write}; let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let p = l.local_addr().unwrap().port();
    std::thread::spawn(move || for c in l.incoming().flatten() { std::thread::spawn(move || { let mut c = c; let mut b = [0u8; 4096]; let _ = c.read(&mut b); let h = "<title>Strona</title><body style='background:#234;color:#fff'><h1>Strona testowa</h1>"; let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{h}", h.len()); }); }); p
}
fn go() {
    let a: Vec<String> = std::env::args().collect(); assert!(paths().base_home.to_string_lossy().contains("Temp"), "tylko tymczasowy katalog domowy");
    ab::register_schemes(); if std::env::var_os("VSYNC").is_none() { no_vsync(); } let app = app_new(&a[..1]); testy::setup(9); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") };
    install_crash_log(); load_local_fonts(); QCoreApplication::setApplicationName("Luna"); luna_app::hooks::install(); app.setStyleSheet(&full_style()); let u = format!("http://127.0.0.1:{}/", serwer());
    let b = luna_app::start::open_main(); if std::env::var("QT_QPA_PLATFORM").is_ok_and(|p| p == "windows") { b.w.showNormal(); b.w.move_i_i(0, 0); b.w.lower(); } b.w.resize_i_i(1536, 816); klatki(2500, |_| {}); let h = b.host(); println!("okno {}×{} skala {} ekran {} ms/klatkę, widżetów z lewej {} z prawej {}", b.w.width(), b.w.height(), b.w.dpr(), frame_ms(), h.left.frames().len(), h.right.frames().len());
    let dom = b.cur().unwrap(); for s in [&h.left, &h.right] { s.set_user_collapsed(true); } b.update_sidebars(None); klatki(700, |_| {});
    wypisz("spoczynek", klatki(1500, |_| {}));
    for (co, c) in [("panel widgetów: wysuwanie", false), ("panel widgetów: chowanie", true)] { wypisz(co, klik(900, || { h.left.set_user_collapsed(c); b.update_sidebars(Some("left")); })); }
    for s in [&h.left, &h.right] { s.set_user_collapsed(false); } b.update_sidebars(None); klatki(700, |_| {});
    if std::env::var_os("CZESCI").is_some() { let t = Instant::now(); let a = b.apps(); let t1 = t.elapsed(); a.w.ensurePolished(); let t2 = t.elapsed(); let i = b.ai(); let t3 = t.elapsed(); i.w.ensurePolished(); println!("  panele: komunikatory {t1:?}, styl {:?}, asystent {:?}, styl {:?}", t2 - t1, t3 - t2, t.elapsed() - t3); }
    for (co, i) in [("komunikatory", 1), ("asystent", 0)] { for r in ["otwieranie", "zamykanie"] { wypisz(&format!("{co}: {r}"), klik(700, || if i == 1 { b.toggle_webapps() } else { b.toggle_assistant() })); } klatki(500, |_| {}); }
    if let Some(f) = h.left.frames().into_iter().chain(h.right.frames()).max_by_key(|f| f.w.height()) { for r in ["zwijanie", "rozwijanie"] { wypisz(&format!("widget {}: {r}", f.wid), klik(500, || f.toggle())); } }
    let sb = h.right.scroll.w.vbar(); let a1 = FluidAnimation::new(&sb, "value", &sb); a1.set_duration(600); a1.set_start(0i64); a1.set_end(sb.maximum()); a1.start(); wypisz(&format!("przewijanie widgetów ({} px)", sb.maximum()), klatki(700, |_| {})); sb.setValue(0);
    b.new_tab(NewTab { activate: true, ..Default::default() }).go(&u); klatki(1500, |_| {}); let s = b.cur().unwrap();
    wypisz("strona → ekran główny", klik(900, || { b.activate(&dom); })); wypisz("ekran główny → strona", klik(900, || { b.activate(&s); }));
    wypisz("komunikatory przy stronie", klik(700, || b.toggle_webapps())); wypisz("komunikatory przy stronie: koniec", klik(700, || b.toggle_webapps()));
    for _ in 0..3 { let t = Instant::now(); let hp = luna_home::HomePage::new(&b.store); let t1 = t.elapsed(); b.tabs_changed(); println!("  strona główna karty {:?}, tabs_changed {:?}", t1, t.elapsed() - t1); hp.w.deleteLater(); }
    klatki(1500, |_| {}); let t = Instant::now(); let nt = b.new_tab(NewTab { activate: true, ..Default::default() }); let t1 = t.elapsed(); testy::flush(); let t2 = t.elapsed(); QCoreApplication::processEvents(); println!("nowa karta w częściach: tworzenie {:?}, sprzątanie {:?}, układ i malowanie {:?}", t1, t2 - t1, t.elapsed() - t2); klatki(900, |_| {}); b.close_tab(&nt, false); klatki(600, |_| {});
    klatki(1500, |_| {}); wypisz("nowa karta", klik(900, || { b.new_tab(NewTab { activate: true, ..Default::default() }); }));
    wypisz("menu Luny", klik(500, || b.show_burger())); b.ui.burger_m.close(); klatki(300, |_| {});
    let w = b.w; wypisz("zmiana rozmiaru okna", klatki(800, |n| if n % 4 == 0 { w.resize_i_i(1536 - (n as i64 % 200), 816) })); klatki(500, |_| {});
    b.activate(&dom); klatki(1500, |_| {}); for co in ["ekran główny", "Spokojny ekran"] { let (c, t) = (praca(), Instant::now()); klatki(2500, |_| {}); println!("bezczynność: {co:20} procesor {:.1}%", (praca() - c) / t.elapsed().as_secs_f64() / 10.0); b.show_calm(); klatki(4500, |_| {}); }
    b.w.close(); klatki(500, |_| {});
}
fn main() { prepare_process(); let r = std::panic::catch_unwind(go); luna_app::start::cleanup(); exit_process(r.is_err() as i32) }
