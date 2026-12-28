//! Pomiary startu i wczytywania stron na danych testowych.
//!     pomiar start        – czas kolejnych etapów startu i odczytu filtrów
//!     pomiar siec         – izolacja stron, wcześniejsze połączenie i czas otwarcia pierwszej strony (własny serwer na tym komputerze)
//! USERPROFILE i HOME → katalog tymczasowy.
use luna_app::{ext::testy, prelude::*};
use std::{io::{Read, Write}, net::TcpListener, sync::{Arc, Mutex}};

fn pump(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { testy::flush(); QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
fn until(f: impl Fn() -> bool, ms: u64) -> f64 { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) && !f() { testy::flush(); QCoreApplication::processEvents(); std::thread::sleep(Duration::from_micros(300)); } t.elapsed().as_secs_f64() * 1000.0 }

fn start() {
    let t0 = Instant::now(); let last = Cell::new(t0); let e = |n: &str| { println!("{n:44} {:7.1} ms   razem {:7.1}", last.get().elapsed().as_secs_f64() * 1000.0, t0.elapsed().as_secs_f64() * 1000.0); last.set(Instant::now()); };
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let app = app_new(&a[..1]); e("silnik okien"); testy::setup(9); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") };
    install_crash_log(); load_local_fonts(); e("czcionki"); QCoreApplication::setApplicationName("Luna"); luna_app::hooks::install(); let st = full_style(); e("tekst stylu"); if std::env::var_os("CZCIONKA").is_some() { let f = QFont::new_s("Inter"); let n = QFontMetrics::new(&f).horizontalAdvance("Szukaj lub wpisz adres"); e(&format!("pierwszy pomiar tekstu ({n})")); let x = QPushButton::new_s("bez stylu"); x.sizeHint(); e("pierwszy przycisk bez stylu"); }
    app.setStyleSheet(&st); e(&format!("styl ({} znaków)", st.len())); if std::env::var_os("CZCIONKA").is_some() { let x = QPushButton::new_s("ze stylem"); x.sizeHint(); e("pierwszy przycisk ze stylem"); let x = QToolButton::new(); x.sizeHint(); e("drugi ze stylem"); } let b = Browser::new(None, false); e("okno: budowa"); b.w.resize_i_i(1536, 816); b.w.show(); e("okno: show"); testy::flush(); QCoreApplication::processEvents(); e("pierwsze malowanie"); pump(300); e("300 ms później");
    let root = paths().base_home.join(".luna_adblock"); let d = std::fs::read_dir(&root).unwrap().flatten().map(|e| e.path()).find(|p| p.is_dir() && p.join("net.luna").is_file());
    if let Some(d) = d {
        for _ in 0..3 {
            let t = Instant::now(); let x = std::fs::read(d.join("net.luna")).unwrap(); let r = t.elapsed(); let n = ab::netfilter::NetEngine::from_bytes(&x).ok(); let s = t.elapsed(); let g = ab::cosmetic::Generic::from_bytes(&std::fs::read(d.join("cos.luna")).unwrap()).ok(); let c = t.elapsed(); let p = ab::psl::Psl::load(&d.join("psl.luna"));
            println!("filtry: odczyt {:.1} ms, sieć {:.1}, wygląd {:.1}, domeny {:.1}", r.as_secs_f64() * 1e3, (s - r).as_secs_f64() * 1e3, (c - s).as_secs_f64() * 1e3, (t.elapsed() - c).as_secs_f64() * 1e3); drop((n, g, p));
        }
    }
    b.w.close(); pump(200);
}

type Log = Arc<Mutex<Vec<(u32, String, Instant)>>>;
/// Mały serwer: każde połączenie ma numer, a dziennik mówi, którym przyszło zapytanie.
fn serwer(log: Log) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap(); let port = l.local_addr().unwrap().port();
    let nr = Arc::new(std::sync::atomic::AtomicU32::new(0));   // IPv4 i IPv6: bez drugiego Chromium czeka 250–300 ms na zapasowy adres
    for l in [Some(l), TcpListener::bind(("::1", port)).ok()].into_iter().flatten() { let (log, nr) = (log.clone(), nr.clone()); std::thread::spawn(move || for s in l.incoming() { let i = nr.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Ok(mut s) = s else { continue }; let log = log.clone(); log.lock().unwrap().push((i as u32, "połączenie".into(), Instant::now()));
        std::thread::spawn(move || { let mut buf = vec![]; let mut b = [0u8; 4096]; loop {
            let Ok(n) = s.read(&mut b) else { return }; if n == 0 { return; } buf.extend_from_slice(&b[..n]); if !buf.windows(4).any(|w| w == b"\r\n\r\n") { continue; }
            let q = String::from_utf8_lossy(&buf).into_owned(); buf.clear(); let path = q.split(' ').nth(1).unwrap_or("").to_owned(); let host = q.lines().find_map(|l| l.strip_prefix("Host: ")).unwrap_or("").to_owned(); log.lock().unwrap().push((i as u32, format!("{host}{path}"), Instant::now()));
            let port = port; let body = if let Some(h) = path.strip_prefix("/petla?") { format!("<title>x</title><h1>strona</h1><script>var m=0,o=performance.now();setInterval(function(){{var n=performance.now();m=Math.max(m,n-o);o=n;document.documentElement.dataset.m=m}},10)</script><iframe src='http://{h}:{port}/licz'></iframe>") } else if path == "/licz" { "<script>setTimeout(function(){var t=performance.now();while(performance.now()-t<1500);},900)</script>ramka".to_owned() } else if path.starts_with("/ramka") { format!("<title>x</title><h1>strona</h1><iframe src='http://b.localhost:{port}/w'></iframe>") } else { "<title>x</title><h1>strona</h1>".to_owned() };
            let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: keep-alive\r\n\r\n{body}", body.len()).as_bytes());
        } });
    }); } port
}
fn procesy() -> usize {
    let o = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &format!("@(Get-CimInstance Win32_Process -Filter \"ParentProcessId={}\" | Where-Object {{ $_.CommandLine -match 'type=renderer' }}).Count", std::process::id())]).output().unwrap(); String::from_utf8_lossy(&o.stdout).trim().parse().unwrap_or(0)
}
fn siec() {
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let _app = app_new(&a[..1]); testy::setup(9); let log: Log = Arc::default(); let port = serwer(log.clone()); let prof = get_profile(""); pump(500);
    let view = |w: i64| { let v = QWebEngineView::new(); let p = QWebEnginePage::new_WebEngineProfile(&prof); v.setPage(&p); v.resize_i_i(w, 700); v.move_i_i(-4000, 0); v.show(); (v, p) };
    let load = |p: &QWebEnginePage, u: &str| -> f64 { let ok = Rc::new(Cell::new(false)); let o = ok.clone(); p.on_loadFinished(move |_| o.set(true)); p.load(&QUrl::new_s(u)); until(|| ok.get(), 15000) };
    println!("Chromium: {}", std::env::var("QTWEBENGINE_CHROMIUM_FLAGS").unwrap_or_default());
    let (_v, p) = view(900); println!("pierwsza strona (nowy proces): {:.0} ms", load(&p, &format!("http://zimna.localhost:{port}/"))); pump(400); let n0 = procesy();
    let (_v1, p1) = view(901); load(&p1, &format!("http://a.localhost:{port}/ramka")); pump(900); println!("procesy stron: {n0} → {} po stronie z obcą ramką (izolacja: +2 bez zapasowego)", procesy());
    let (_v2, p2) = view(902); load(&p2, &format!("http://a.localhost:{port}/ramka")); pump(900); println!("procesy stron: {} po drugiej karcie tej samej witryny", procesy());
    for (host, how) in [("bez", 0), ("polaczenie", 1), ("adres", 2)] {
        let u = format!("http://{host}.localhost:{port}/"); let hidden = QWebEnginePage::new_WebEngineProfile(&prof); let h = format!("<link rel=preconnect href='http://{host}.localhost:{port}'>");
        match how { 1 => hidden.setHtml(&h), 2 => hidden.setHtml_s_Url(&h, &QUrl::new_s(&u)), _ => {} } pump(700);
        let before = log.lock().unwrap().len(); println!("{host}: połączenia przed otwarciem: {:?}", log.lock().unwrap().iter().rev().take(3).map(|x| format!("{} {}", x.0, x.1)).collect::<Vec<_>>());
        let (_v, p) = view(910); pump(100); let t = Instant::now(); let ms = load(&p, &u); let l = log.lock().unwrap(); println!("   wczytanie {ms:.0} ms; dziennik: {:?}", l[before..].iter().map(|x| format!("{} {} +{:.0} ms", x.0, x.1, x.2.duration_since(t).as_secs_f64() * 1e3)).collect::<Vec<_>>()); drop(l); hidden.deleteLater(); pump(300);
    }
    println!("pamięć podręczna profilu: {:?}", std::fs::read_dir(paths().home.join(".luna_profile/cache")).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>());
}
/// Czy obca ramka działa w osobnym procesie: jej pętla nie może zatrzymać strony, w której siedzi.
fn izolacja() {
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let _app = app_new(&a[..1]); testy::setup(9); let log: Log = Arc::default(); let port = serwer(log.clone()); let prof = get_profile("");
    for (n, host) in [("ta sama witryna", "a.localhost"), ("obca witryna", "b.localhost")] {
        let v = QWebEngineView::new(); let p = QWebEnginePage::new_WebEngineProfile(&prof); v.setPage(&p); v.resize_i_i(900, 700); v.move_i_i(-4000, 0); v.show(); let ok = Rc::new(Cell::new(false)); let o = ok.clone(); p.on_loadFinished(move |_| o.set(true)); p.load(&QUrl::new_s(&format!("http://a.localhost:{port}/petla?{host}"))); until(|| ok.get(), 9000); pump(3200);
        let w = Rc::new(RefCell::new(String::new())); let w2 = w.clone(); p.on_titleChanged(move |t| *w2.borrow_mut() = t); safe_js(&v, "document.title = 'max ' + Math.round(document.documentElement.dataset.m)"); until(|| !w.borrow().is_empty(), 3000); println!("{n}: najdłuższa przerwa strony, gdy ramka liczy 1500 ms: {}", w.borrow());
    }
}
/// Prawdziwe okno Luny: od Enter na nowej karcie do pierwszego zapytania na serwerze i do końca wczytywania.
fn karta() {
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let app = app_new(&a[..1]); testy::setup(9); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") }; load_local_fonts(); luna_app::hooks::install(); app.setStyleSheet(&full_style());
    let log: Log = Arc::default(); let port = serwer(log.clone()); let b = Browser::new(None, false); b.w.resize_i_i(1536, 816); b.w.show(); pump(3500); let prof = get_profile("");
    let mut wyn: Vec<Vec<f64>> = vec![vec![]; 3];
    for i in 0..15 {
        let how = i % 3; let host = format!("h{i}.localhost"); let t = b.new_tab_here(); pump(700); let hidden = QWebEnginePage::new_WebEngineProfile(&prof);
        match how { 1 => hidden.setHtml("<title>x</title>"), 2 => hidden.setHtml(&format!("<link rel=preconnect href='http://{host}:{port}'>")), _ => {} } pump(900);
        let q = Instant::now(); t.go(&format!("http://{host}:{port}/")); let got = |l: &Log| l.lock().unwrap().iter().any(|x| x.1 == format!("{host}/") || x.1 == format!("{host}:{port}/")); until(|| got(&log), 9000); wyn[how].push(q.elapsed().as_secs_f64() * 1e3); hidden.deleteLater(); pump(500); b.close_tab(&t, false); pump(300);
    }
    for (n, v) in ["bez przygotowania", "rozgrzany proces", "wcześniejsze połączenie"].iter().zip(&wyn) { let mut s = v.clone(); s.sort_by(f64::total_cmp); println!("{n:26} mediana {:.0} ms   {:?}", s[s.len() / 2], v.iter().map(|x| x.round() as i64).collect::<Vec<_>>()); }
    b.w.close(); pump(200);
}
/// Pamięć i liczba procesów po otwarciu kilku prawdziwych stron (adresy w argumentach).
fn pamiec() {
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let app = app_new(&a[..1]); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") }; load_local_fonts(); luna_app::hooks::install(); app.setStyleSheet(&full_style());
    let b = Browser::new(None, false); b.w.resize_i_i(1536, 816); b.w.show(); pump(2500); for u in &a[2..] { let t = b.new_tab_here(); t.go(u); pump(4500); } pump(6000);
    let q = format!("$k=@(Get-CimInstance Win32_Process -Filter \"ParentProcessId={}\"); $r=@($k|?{{$_.CommandLine -match 'type=renderer'}}); $m=(($k|%{{$_.PrivatePageCount}})|Measure-Object -Sum).Sum/1MB; $n=(($r|%{{$_.PrivatePageCount}})|Measure-Object -Sum).Sum/1MB; \"stron: $($r.Count) procesów, $([int]$n) MB; wszystkie procesy silnika: $([int]$m) MB\"", std::process::id());
    let o = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &q]).output().unwrap(); println!("{}", String::from_utf8_lossy(&o.stdout).trim()); for t in b.tabs() { println!("   {}", cut(&t.title_text(), 60)); } b.w.close(); pump(200);
}
/// Czy skrypty Luny trafiają do ramki z obcej witryny.
fn ramka() {
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let _app = app_new(&a[..1]); testy::setup(9); let log: Log = Arc::default(); let port = serwer(log.clone()); let prof = get_profile("");
    let v = QWebEngineView::new(); let p = QWebEnginePage::new_WebEngineProfile(&prof); v.setPage(&p); v.resize_i_i(900, 700); v.move_i_i(-4000, 0); v.show(); let ok = Rc::new(Cell::new(false)); let o = ok.clone(); p.on_loadFinished(move |_| o.set(true)); p.load(&QUrl::new_s(&format!("http://a.localhost:{port}/ramka"))); until(|| ok.get(), 9000); pump(900);
    for f in luna_page::frames(&p) { for w in [0i64, 1, 2] { let u = f.url().toString(); f.runJavaScript_s_i_cb("location.href+' forms:'+(window.__lunaForm||0)", w, move |r| println!("   świat {w} ramka {u}: {}", V::from(r).text())); } } pump(900);
}
/// Pierwsze wejście na stronę wyszukiwarki bez połączenia i z połączeniem przygotowanym wcześniej (WCZESNIEJ=1).
fn szukaj() {
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let app = app_new(&a[..1]); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") }; load_local_fonts(); luna_app::hooks::install(); app.setStyleSheet(&full_style());
    let b = Browser::new(None, false); b.w.resize_i_i(1536, 816); b.w.show(); pump(2500); let prof = get_profile(""); let pre = std::env::var_os("WCZESNIEJ").is_some(); let mut all = vec![];
    for u in ["https://duckduckgo.com/", "https://search.brave.com/", "https://www.bing.com/", "https://www.startpage.com/", "https://www.ecosia.org/", "https://www.qwant.com/", "https://www.google.com/"] {
        let t = b.new_tab_here(); pump(500); if pre { let q = Instant::now(); let h = QWebEnginePage::new_WebEngineProfile(&prof); h.setHtml(&format!("<link rel=preconnect href='{u}'>")); let ms = q.elapsed().as_secs_f64() * 1e3; { let h = QObject(h.0); single_shot(2500, move || h.deleteLater()); } print!("[przygotowanie {ms:.1} ms] "); }
        pump(1500); t.go(u); pump(3200); let Some(v) = t.main() else { continue }; let r = Rc::new(RefCell::new(String::new())); let r2 = r.clone(); v.w.page().runJavaScript_s_i_cb("var n=performance.getEntriesByType('navigation')[0];JSON.stringify([n.requestStart,n.responseStart,n.connectEnd-n.connectStart,n.domContentLoadedEventEnd].map(Math.round))", 1, move |x| *r2.borrow_mut() = V::from(x).s()); until(|| !r.borrow().is_empty(), 2000);
        println!("{u:32} zapytanie po, pierwszy bajt po, łączenie, gotowa: {}", r.borrow()); if let Ok(x) = serde_json::from_str::<Vec<f64>>(&r.borrow()) { all.push(x); }
    }
    let med = |i: usize| { let mut v: Vec<f64> = all.iter().map(|x| x[i]).collect(); v.sort_by(f64::total_cmp); v[v.len() / 2] }; println!("mediana: zapytanie {} ms, pierwszy bajt {} ms, łączenie {} ms", med(0), med(1), med(2)); b.w.close(); pump(200);
}
/// Prawdziwe szukanie: pisanie w pasku adresu, chwila przerwy i Enter (BEZ=1: bez wcześniejszego połączenia, jak przed zmianą).
fn pasek() {
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let app = app_new(&a[..1]); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") }; load_local_fonts(); luna_app::hooks::install(); app.setStyleSheet(&full_style());
    let b = Browser::new(None, false); b.w.resize_i_i(1536, 816); b.w.show(); pump(3000); luna_base::set_current_engine(a.get(2).map_or("Brave", |x| x)); let e = b.ui.address; let mut worst = 0f64;
    if std::env::var_os("BEZ").is_some() { let f = b.store.settings.get("features").d(); f.set("suggest_net", false); b.store.settings.set("features", f); }
    println!("podpowiedzi z sieci: {}", b.store.feature("suggest_net"));
    b.new_tab_here(); pump(700); e.setFocus(); for c in "pogoda kra".chars() { let q = Instant::now(); testy::key(&e, if c == ' ' { 32 } else { c.to_ascii_uppercase() as i64 }, 0, &c.to_string()); worst = worst.max(q.elapsed().as_secs_f64() * 1e3); pump(110); } pump(250);
    println!("w pasku: {:?}, najdłuższa litera {worst:.1} ms", e.text()); testy::key(&e, 0x01000004, 0, "\r"); pump(3500); let Some(v) = b.web() else { return println!("brak strony") };
    let r = Rc::new(RefCell::new(String::new())); let r2 = r.clone(); v.w.page().runJavaScript_s_i_cb("var n=performance.getEntriesByType('navigation')[0];JSON.stringify([n.requestStart,n.responseStart,n.connectEnd-n.connectStart,n.domContentLoadedEventEnd].map(Math.round))", 1, move |x| *r2.borrow_mut() = V::from(x).s()); until(|| !r.borrow().is_empty(), 2000);
    println!("{} zapytanie po, pierwszy bajt po, łączenie, gotowa: {}", v.w.url().host(), r.borrow()); b.w.close(); pump(200);
}
/// Blokada reklam w ramce z obcej witryny: pojemniki reklam mają mieć „absolute” (poza ekranem), zwykły element „static”.
fn reklamy() {
    prepare_process(); ab::register_schemes(); no_vsync(); let a: Vec<String> = std::env::args().collect(); let app = app_new(&a[..1]); let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") }; load_local_fonts(); luna_app::hooks::install(); app.setStyleSheet(&full_style()); let port = serwer(Arc::default());
    let b = Browser::new(None, false); b.w.resize_i_i(1200, 800); b.w.show(); pump(2500); let t = b.new_tab_here(); pump(400); t.go(&format!("http://{}:{port}/ramka", std::env::var("STRONA").unwrap_or("a.localhost".into()))); pump(3500); println!("blokada: {}, stan {:?}, reguły: {:?}", b.store.feature("adblock"), luna_app::shield().map(|s| s.state.get()), luna_app::shield().map(|s| s.net.borrow().is_some())); let v = b.web().expect("strona");
    for f in luna_page::frames(&v.w.page()) { let u = f.url().host(); f.runJavaScript_s_i("['ad-accordion','ad-adhesion','ad-affiliate','zwykly'].forEach(function(c){var d=document.createElement('div');d.className=c;d.textContent='x';document.body.appendChild(d)})", 0);
        pump(1500); f.runJavaScript_s_i_cb("['ad-accordion','ad-adhesion','ad-affiliate','zwykly'].map(function(c){var e=document.querySelector('.'+c);return c+':'+(e?getComputedStyle(e).position:'brak')}).join(' ')", 0, move |r| println!("{u}: {}", V::from(r).s())); pump(400); }
    b.w.close(); pump(200);
}
/// Obraz napisów w wielu alfabetach: czy jedna czcionka zamiast listy zmienia wygląd.
fn litery() {
    prepare_process(); let a: Vec<String> = std::env::args().collect(); let app = app_new(&a[..1]); load_local_fonts(); app.setStyleSheet(&full_style());
    let w = QWidget::new(); let l = QVBoxLayout::new_Widget(w); for x in ["Zażółć gęślą jaźń – „Łódź” … 0123 €", "→ ← ↑ ↓ ⇧ ⌘ ⌥ ✓ ✕ ★ ☆ ● ○ ■ ▶ ⏸ ∞ ≈ ≠ ½ ² № ™", "Привет мир Ελληνικά Việt Nam", "مرحبا بالعالم שלום עולם", "你好世界 こんにちは 안녕하세요", "हिन्दी ไทย বাংলা தமிழ்", "😀 🌙 🎄 ❤️ 👩‍💻 🇵🇱 ⚡", "𝒜 ℵ ∑ ∫ ⟨ ⟩ ⠿ ᚠ ☾ ♜ ♫"] { for n in ["homedate", ""] { let q = QLabel::new_s(x); q.setObjectName(n.as_bytes()); l.addWidget(q); } let q = QLineEdit::new(); q.setText(x); l.addWidget(q); let q = QPushButton::new_s(x); l.addWidget(q); }
    w.resize_i_i(760, 1100); w.show(); until(|| false, 200); let t = Instant::now(); w.grab().save_s_s(&std::env::var("OBRAZ").unwrap(), "PNG"); println!("obraz {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
}
/// Napisy malowane bez arkusza: obraz czcionki wybranej jedną nazwą i dawną listą nazw musi być ten sam co do piksela.
fn czcionki() {
    prepare_process(); let a: Vec<String> = std::env::args().collect(); let _app = app_new(&a[..1]); load_local_fonts(); let (mut n, mut zle) = (0, 0);
    for t in ["Zażółć gęślą jaźń „Łódź” – … 0123456789 €", "→ ← ↑ ↓ ✓ ✕ ★ ● ■ ½ ² № ™ ≈ ∞", "Привет Ελληνικά Việt Nam", "你好 こんにちは 안녕", "Pełnia za 3 dni · 12:45", "🌙 🎬 🎉"] {
        for px in [9, 11, 12, 13, 15, 18, 22, 28, 40, 72] { for wt in [400, 500, 600, 700, 800] { for (new, old) in [(luna_ui::sans_font(), "Inter, Segoe UI, Noto Sans"), (luna_ui::serif_font(), "Playfair Display, Georgia, Noto Serif")] {
            let draw = |f: &QFont| { f.setPixelSize(px); f.setWeight(wt); let pm = QPixmap::new_i_i(1600, 110); pm.fill(); let p = QPainter::new_PaintDevice(&pm); p.setFont(f); p.drawText_i_i_s(8, 84, t); p.end(); pm.png() };
            n += 1; if draw(&new) != draw(&QFont::new_s(old)) { zle += 1; println!("inaczej: {t} {px}px {wt} {old}"); }
        } } }
    }
    println!("porównanych napisów {n}, różnych {zle}");
}
/// Które reguły stylu kosztują najwięcej: każda część na świeżym przycisku.
fn styl() {
    prepare_process(); let a: Vec<String> = std::env::args().collect(); let app = app_new(&a[..1]); load_local_fonts(); QPushButton::new_s("x").sizeHint(); let st = full_style();
    let time = |s: &str| { let t = Instant::now(); app.setStyleSheet(s); let x = QPushButton::new_s("ze stylem"); x.sizeHint(); t.elapsed().as_secs_f64() * 1e3 };
    if let Some(w) = std::env::args().nth(2) { println!("sam początek: {w}: {:.1} ms", time(&w)); }
    println!("całość {:.1}, drugi raz {:.1}, trzeci {:.1}", time(&st), time(&format!("{st}/*2*/")), time(&format!("{st}/*3*/")));
    let rules: Vec<String> = st.split_inclusive('}').map(str::to_owned).collect(); println!("reguł: {}", rules.len()); let mut l: Vec<(f64, String)> = vec![]; let n = 12; for c in rules.chunks(rules.len().div_ceil(n)) { let t = c.concat(); l.push((time(&t), t.trim().chars().take(90).collect())); }
    for (t, r) in l { println!("{t:7.1} ms  {}", r.replace('\n', " ")); }
}
fn main() {
    assert!(paths().base_home.to_string_lossy().contains("Temp"), "tylko tymczasowy katalog domowy"); let m = std::env::args().nth(1).unwrap_or_default();
    let r = std::panic::catch_unwind(|| if m == "siec" { siec() } else if m == "izolacja" { izolacja() } else if m == "karta" { karta() } else if m == "styl" { styl() } else if m == "litery" { litery() } else if m == "szukaj" { szukaj() } else if m == "reklamy" { reklamy() } else if m == "czcionki" { czcionki() } else if m == "pasek" { pasek() } else if m == "ramka" { ramka() } else if m == "pamiec" { pamiec() } else { start() }); luna_app::start::cleanup(); exit_process(r.is_err() as i32)
}
