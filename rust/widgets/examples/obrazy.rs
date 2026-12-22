#![allow(non_snake_case)]
//! Rysuje i klika widgety według tests/scenariusz.json – to samo co tests/obrazy.py oryginałem; porównuje ../ui/tests/porownaj.py.
//!     obrazy KATALOG_WYNIKÓW     (USERPROFILE i HOME → katalog tymczasowy)
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use luna_widgets::*;
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc, time::{Duration, Instant}};

const T0: f64 = 1773039907.0; const NM: i64 = 0; const LB: i64 = 1;
thread_local! { static OUT: RefCell<PathBuf> = RefCell::default(); static INFO: Dict = Dict::new(); static LOG: List = List::new(); static NET: RefCell<Dict> = RefCell::default(); }
fn info(k: &str, v: impl Into<V>) { INFO.with(|i| i.set(k, v)); }
fn log(l: List) { LOG.with(|x| x.push(l)); }
fn pump() { for _ in 0..6 { QCoreApplication::processEvents(); } }
fn wait(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
fn send(o: &QObject, e: QEvent) { test_send(o, e) }
fn widgets(root: &QWidget) -> Vec<QWidget> { test_find(root, c"QWidget").into_iter().map(|o| QWidget(o.0)).filter(|w| w.isVisibleTo(*root)).collect() }
fn at(w: &QWidget, root: &QWidget) -> (i64, i64) { let p = w.mapTo(*root, &QPoint::new_i_i(0, 0)); (p.y(), p.x()) }
const KINDS: [&str; 14] = ["QLabel", "QPushButton", "QToolButton", "QCheckBox", "QLineEdit", "QPlainTextEdit", "QComboBox", "QProgressBar", "QSlider", "QDateTimeEdit", "QListWidget", "QDialog", "QFrame", "QWidget"];
fn tree(root: &QWidget) -> Vec<String> {
    let mut v: Vec<String> = widgets(root).iter().map(|w| {
        let (y, x) = at(w, root); let s = |n: &str| V::from(w.property(n).as_str().unwrap_or("")); let k = KINDS.iter().find(|k| w.inherits(k)).unwrap();
        [y.into(), x.into(), (*k).into(), w.objectName().into(), w.width().into(), w.height().into(), w.isEnabled().into(), s("text"), s("plainText"), s("placeholderText"), s("currentText"), s("toolTip"), s("styleSheet"), w.property("checked").as_bool().unwrap_or(false).into()].iter().map(|v: &V| v.dumps(None)).collect::<Vec<_>>().join("|")
    }).collect(); v.sort(); v
}
fn save_pm(name: &str, pm: &QPixmap) { let f = OUT.with(|o| o.borrow().join(format!("{name}.png"))); assert!(pm.save_s_s(&f.to_string_lossy(), "PNG")); }
fn save(name: &str, w: &QWidget) { for o in test_find(w, c"QWidget") { if let Some(s) = Skeleton::from_qt(o.0) { s.phase.set(0.0); } } w.setFocus(); save_pm(name, &w.grab()); info(&format!("drzewo_{name}"), tree(w)); }
fn els(root: &QWidget, k: &str) -> Vec<QWidget> { let mut v: Vec<QWidget> = widgets(root).into_iter().filter(|w| w.inherits(k)).collect(); v.sort_by_key(|w| at(w, root)); v }
fn text(o: &QObject) -> String { o.property("text").as_str().unwrap_or("").into() }
fn tip(o: &QObject) -> String { o.property("toolTip").as_str().unwrap_or("").into() }
fn mouse(w: &QWidget, x: i64, y: i64, b: i64) {
    let q = pf(x as f64, y as f64); let g = w.mapToGlobal(&q.toPoint()); let g = pf(g.x() as f64, g.y() as f64);
    for (t, bs) in [(2, b), (3, 0)] { send(w, QEvent(QMouseEvent::new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(t, &q, &g, b, bs, NM).0)); }
}
fn click(w: &QWidget) { mouse(w, w.width() / 2, w.height() / 2, LB); }
fn key(w: &QWidget, k: i64, t: &str) { for e in [6, 7] { send(w, QEvent(QKeyEvent::new_Type_i_KeyboardModifier_s(e, k, NM, t).0)); } }
fn typ(w: &QWidget, t: &str) { for c in t.chars() { let k = if c == '\n' { 0x01000004 } else if c.is_ascii() { c.to_ascii_uppercase() as i64 } else { 0 }; key(w, k, &if c == '\n' { "\r".to_string() } else { c.to_string() }); } }
fn named(w: &QWidget, k: &str) { let (c, t) = match k { "Return" => (0x01000004, "\r"), "Backspace" => (0x01000003, "\u{8}"), _ => (0x01000011, "") }; key(w, c, t); }

struct Web { v: V, mut_: Cell<bool> }
impl AudioView for Web {
    fn title(&self) -> String { self.v.at(0).s() }
    fn url(&self) -> String { "https://www.muzyka.pl/x".into() }
    fn audible(&self) -> bool { self.v.at(1).truthy() }
    fn muted(&self) -> bool { self.mut_.get() }
    fn set_muted(&self, on: bool) { self.mut_.set(on); log(list!["mute", self.title(), on]); }
    fn run_js(&self, js: &str) { log(list!["js", self.title(), js]); }
    fn run_js_cb(&self, _js: &str, f: Box<dyn Fn(Json)>) { let t = self.title(); f(if t.is_empty() { Json::Null } else { Json::from(V::from(dict! {"t" => format!("{t}!"), "a" => "Kanał", "playing" => self.audible(), "n" => 1}).dumps(None)) }); }
}
#[derive(Default)]
struct Br { adr: RefCell<Option<String>>, tabs: RefCell<Vec<(QWidget, Rc<dyn AudioView>)>>, pomo: Cell<bool>, audio: Rc<Signal> }
impl HostBrowser for Br {
    fn toggle_sidebar(&self, s: &str) { log(list!["toggle", s]); }
    fn update_sidebars(&self) {}
    fn open_market(&self) { log(list!["market"]); }
    fn open_url_new_tab(&self, u: &str) { log(list!["open", u]); }
}
impl WidgetBrowser for Br {
    fn current_url(&self) -> Option<String> { self.adr.borrow().clone() }
    fn start_focus(&self, n: i64) { self.pomo.set(true); log(list!["focus", n]); }
    fn focus_from_pomodoro(&self) -> bool { self.pomo.get() }
    fn end_focus(&self) { self.pomo.set(false); log(list!["unfocus", false]); }
    fn audio_tabs(&self) -> Vec<AudioTab> { self.tabs.borrow().iter().map(|t| AudioTab { tab: t.0, views: vec![t.1.clone()] }).collect() }
    fn audio_changed(&self) -> Rc<Signal> { self.audio.clone() }
    fn activate_tab(&self, t: &QWidget) { log(list!["activate", self.tabs.borrow().iter().position(|x| x.0.0 == t.0).unwrap() as i64]); }
    fn notice_info(&self, t: &str) { log(list!["notice", t]); }
}
fn answer(url: &str, raw: bool) -> Option<HttpReply> {
    log(list!["http", url, raw]); let v = NET.with(|n| n.borrow().items().into_iter().find(|(k, _)| url.contains(&**k)).map(|x| x.1)).unwrap_or_default(); let mut st = (!v.is_null()).then_some(200); let mut j = v.clone();
    if v.dict().is_some_and(|d| d.has("_status")) { st = Some(v.get("_status").i()); j = v.get("_json"); }
    Some(HttpReply { json: if raw { V::Null } else { j.deep() }, data: if raw { j.s().into_bytes() } else { vec![] }, err: st.is_none().then(|| "brak".into()), status: st })
}
struct T { store: Store, host: WidgetHost, br: Rc<Br>, tabs: Vec<QWidget>, media: Rc<MediaSession>, logo: Vec<u8> }
fn sys(a: &V) -> SystemState { SystemState { cpu: a.at(0).num(), ram: a.at(1).num(), bat: a.at(2).num(), plugged: a.at(3).truthy() } }
fn me<W: 'static>(f: &WidgetFrame, g: impl FnOnce(&W)) { let i = f.widget().unwrap(); g(i.as_any().downcast_ref::<W>().unwrap()) }
impl T {
    fn call(&self, a: &V, f: &WidgetFrame, now: f64) {
        let x = a.at(2);
        match &*a.at(1).s() {
            "tick" => me::<ClockWidget>(f, |w| w.tick()), "weather" => { let w = self.store.weather(); w.clear(); w.update(&x.d()); self.store.weather_changed.emit(()); }
            "refresh" => f.widget().unwrap().refresh_now(), "finish" => me::<PomodoroWidget>(f, |w| w.finish()), "secret" => copy_secret(&x.s()), "clipread" => log(list!["schowek", QGuiApplication::clipboard().text()]),
            "system" => { test_system(Some(sys(&x))); me::<SystemWidget>(f, |w| w.tick()); }
            "media" => { let g = |k: &str| x.get(k); self.media.emit(if g("error").truthy() { MediaUpdate::Error(g("error").s()) } else { MediaUpdate::Playing(MediaState { app: g("app").s(), title: g("title").s(), artist: g("artist").s(), playing: g("playing").truthy(), prev: g("prev").truthy(), next: g("next").truthy(), toggle: g("toggle").truthy(), pos: g("pos").f(), dur: g("dur").f(), at: now + g("at").f() }) }); }
            "cover" => self.media.cover_ready.emit(self.logo.clone()),
            "tabs" => { *self.br.tabs.borrow_mut() = x.l().iter().zip(&self.tabs).map(|(v, t)| (*t, Rc::new(Web { mut_: Cell::new(v.at(2).truthy()), v }) as Rc<dyn AudioView>)).collect(); self.br.audio.emit(()); }
            "ping" => me::<PingWidget>(f, |w| { w.test_counts(a.at(3).i(), x.i()); for m in a.at(4).l().iter() { w.record(m.num()); } }),
            "color" => me::<ColorPickerWidget>(f, |w| w.show_color(&col(&x.s()), true)), o => panic!("{o}"),
        }
    }
    fn scenario(&mut self, n: usize, wid: &str, sett: V, steps: List) {
        let (st, mut now) = (self.store.clone(), T0); for k in ["days", "watch", "notes", "todo", "countdown", "colors", "audio_mode", "rss", "parcels", "features", "widgets"] { st.settings.pop(k); }
        if sett.get("days") == "DNI" { let d = Dict::new(); for i in 0..200 { if i < 5 || i * 7 % 5 != 0 { d.set(&iso(today() - i), (i * 13) % 20 + 1); } } st.settings.set("days", d); } else { st.settings.update(&sett.deep().d()); }
        st.weather().clear(); test_freeze(Some(T0)); NET.with(|n| *n.borrow_mut() = Dict::new()); test_system(Some(SystemState { cpu: Some(12.4), ram: Some(63.5), bat: Some(87.0), plugged: true })); info::test_clear_statuses();
        self.media.emit(MediaUpdate::Empty); self.media.sent.borrow_mut().clear(); self.br.tabs.borrow_mut().clear(); *self.br.adr.borrow_mut() = None; QGuiApplication::clipboard().setText(""); LOG.with(|l| l.clear()); pump();
        let bg = BgFrame::new(); bg.w.setFocusPolicy(11); let l = QVBoxLayout::new_Widget(bg.w); l.setContentsMargins(14, 14, 22, 14); let f = make_widget(wid, &st, &self.host); l.addWidget(f.w); l.addStretch_i(1); bg.w.resize_i_i(320, 700); let name = format!("{n:02}_{wid}");
        if !steps.iter().any(|s| s.at(0) == "show") { bg.w.show(); wait(20); } let body = f.body;
        for a in steps.iter() {
            let (i, x) = (a.at(2).i() as usize, a.at(1).s());
            match &*a.at(0).s() {
                "shot" => { pump(); save(&format!("{name}_{x}"), &bg.w); } "show" => { bg.w.show(); QCoreApplication::processEvents(); QCoreApplication::processEvents(); }
                "net" => NET.with(|n| *n.borrow_mut() = a.at(1).d()), "wait" => wait(a.at(1).i() as u64), "time" => { now = a.at(1).f(); test_freeze(Some(now)); } "fold" => { f.toggle(); wait(320); }
                "click" => { let t = a.at(3); click(&els(&body, &x).into_iter().filter(|w| t.is_null() || tip(w) == t.s()).collect::<Vec<_>>()[i]); } "type" => typ(&els(&body, &x)[i], &a.at(3).s()), "key" => named(&els(&body, &x)[i], &a.at(3).s()),
                "combo" => QComboBox(els(&body, "QComboBox")[a.at(1).i() as usize].0).setCurrentIndex(a.at(2).i()), "url" => *self.br.adr.borrow_mut() = Some(x), "clip" => QGuiApplication::clipboard().setText(&x),
                "menu" => { let v: Vec<QAction> = f.menu.actions().into_iter().flat_map(|m| { let mut v = vec![m]; if !m.menu().is_null() { v.extend(m.menu().actions()); } v }).filter(|m| m.text() == x).collect(); assert_eq!(v.len(), 1, "{x}"); let v = v[0]; single_shot(0, move || test_trigger(&v)); wait(5); }
                "call" => self.call(&a, &f, now), o => panic!("{o}"),
            }
        }
        wait(5); let timers = || { let mut v: Vec<i64> = test_find(&f.w, c"QTimer").into_iter().map(|t| QTimer(t.0)).filter(|t| t.isActive()).map(|t| t.interval()).collect(); v.sort(); v }; let on = timers(); let subs = self.media.subscribers();
        info(&format!("menu_{name}"), f.menu.actions().iter().map(|m| V::from(list![m.text(), if m.menu().is_null() { V::Null } else { m.menu().actions().iter().map(|y| y.text()).collect::<Vec<_>>().into() }])).collect::<Vec<_>>());
        for c in self.media.sent.borrow().iter().rev() { LOG.with(|l| l.insert(0, list!["media", c.name()])); } bg.w.hide(); pump(); let off = timers(); f.shutdown(); info(&format!("stan_{name}"), dict! {"timery" => on, "timery_po_stop" => off, "timery_na_koniec" => timers(), "nasluch" => vec![subs, self.media.subscribers()], "log" => LOG.with(|l| V::List(l.clone()).deep()), "badge" => f.badge.text()});
        let s = V::Dict(st.settings.clone()).deep(); s.d().pop("weather_city"); info(&format!("ust_{name}"), s); bg.w.deleteLater(); pump();
    }
}
fn main() {
    let home = std::env::var("USERPROFILE").or(std::env::var("HOME")).unwrap_or_default(); assert!(home.contains("Temp"), "tylko tymczasowy katalog domowy");
    let out: PathBuf = std::env::args().nth(1).expect("katalog wyników").into(); std::fs::create_dir_all(&out).unwrap(); OUT.with(|o| *o.borrow_mut() = out.clone());
    let app = app_new(&["luna".into()]); test_offline(); luna_ui::load_local_fonts(); app.setStyleSheet(&full_style()); init();
    let store = Store::new(); let nowhere = || dict! {"name" => "", "lat" => V::Null}; store.settings.set("weather_city", nowhere()); let br = Rc::new(Br::default()); let host = WidgetHost::new(&store, br.clone()); let media = host.media(MediaSession::detached); let hosts: Rc<RefCell<Vec<WidgetHost>>> = Rc::new(RefCell::new(vec![host.clone()]));
    widget_hooks(|h| {
        let b = br.clone(); *h.browser.borrow_mut() = Some(Rc::new(move |_| Some(b.clone() as Rc<dyn WidgetBrowser>))); let hs = hosts.clone(); *h.browser_windows.borrow_mut() = Some(Rc::new(move || hs.borrow().clone()));
        *h.gen_password.borrow_mut() = Some(Rc::new(|n| "Ab3-".repeat(n as usize / 4))); *h.notify_phones.borrow_mut() = Some(Rc::new(|a, b, c| log(list!["telefon", a, b, c]))); *h.http.borrow_mut() = Some(Rc::new(answer));
    });
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")); let logo = std::fs::read(here.join("../ui/dane/logo.png")).unwrap(); let mut t = T { store: store.clone(), host: host.clone(), br: br.clone(), tabs: (0..4).map(|_| QWidget::new()).collect(), media, logo };
    let only = std::env::var("TYLKO").unwrap_or_default(); let all = V::parse(&std::fs::read_to_string(here.join("tests/scenariusz.json")).unwrap()).unwrap();
    for (i, s) in all.l().iter().enumerate() { if only.is_empty() || only.split(',').any(|o| s.at(0) == o) { t.scenario(i, &s.at(0).s(), s.at(1), s.at(2).l()); } }
    if only.is_empty() { rest(&store, &host, &br, &hosts); }
    info("style", ""); std::fs::write(out.join("info.json"), INFO.with(|i| V::from(i).dumps(Some(1)))).unwrap(); println!("rust: {} plików", std::fs::read_dir(&out).unwrap().count()); std::process::exit(0);
}
fn rest(store: &Store, host: &WidgetHost, br: &Rc<Br>, hosts: &Rc<RefCell<Vec<WidgetHost>>>) {
    for k in ["sun", "moon", "partly", "cloud", "rain", "snow", "storm", "fog", "inne"] { save_pm(&format!("pogoda_{k}"), &weather_pixmap(k)); }
    for (i, (t, px, b)) in [("https://luna.pl".to_string(), 4, 4), ("a".into(), 7, 0), ("ż".repeat(300), 3, 2)].into_iter().enumerate() { let (d, l) = if i > 0 { ("#111111", "#ffffff") } else { ("#123456", "#fedcba") }; save_pm(&format!("qr_{i}"), &qr_pixmap_ex(&t, px, b, d, l).unwrap()); }
    for k in ["widgets", "features"] { store.settings.pop(k); } NET.with(|n| *n.borrow_mut() = Dict::new()); LOG.with(|l| l.clear()); store.weather().clear(); test_freeze(Some(T0)); test_system(Some(SystemState { cpu: Some(12.4), ram: Some(63.5), bat: Some(87.0), plugged: true })); host.media(MediaSession::detached).emit(MediaUpdate::Empty);
    let d = AddDialog::new(Nil, &["https://www.youtube.com".into(), txt::CATALOG().at(3).at(1).s()]); let ch = || d.chosen().into_iter().map(|(a, b)| V::from(list![a, b])).collect::<Vec<_>>(); d.w.show(); pump(); save("dodaj", &d.w); typ(&d.url, "wp.pl"); d.list.item(1).setCheckState(Qt::CheckState::Checked); pump(); save("dodaj2", &d.w); info("dodaj", ch()); typ(&d.name, " Poczta "); info("dodaj2", ch()); d.w.hide();
    let city = city_results(&V::parse(r#"{"results":[{"name":"Olsztyn","admin1":"warmińsko-mazurskie","admin2":"Olsztyn","country":"Polska","latitude":53.77995,"longitude":20.49416,"population":171803},{"name":"Olsztyn","admin1":"śląskie","admin2":"powiat częstochowski","country":"Polska","latitude":50.75,"longitude":19.26667,"population":0}]}"#).unwrap());
    let mut d = None; for (j, c) in [V::Null, dict! {"name" => "Kraków", "region" => "małopolskie", "lat" => 1, "lon" => 2}.into()].into_iter().enumerate() { store.settings.set("weather_city", c); let x = WeatherPlaceDialog::new(Nil, store); x.w.show(); pump(); save(&format!("miejsce_{j}"), &x.w); d = Some(x); } let d = d.unwrap();
    typ(&d.search, "O"); wait(400); typ(&d.search, "lsztyn"); wait(420); d.fill(vec![], 1); wait(1000); info("szukane", vec!["Olsztyn"]); save("miejsce_brak", &d.w); d.find(); save("miejsce_szukam", &d.w); let t = Instant::now(); while t.elapsed().as_secs() < 12 && !tree(&d.w).iter().any(|x| x.contains("Nie znaleziono")) { wait(100); } println!("brak sieci -> Nie znaleziono: {}, {:?}", tree(&d.w).iter().any(|x| x.contains("Nie znaleziono")), t.elapsed()); d.fill(city.clone(), 1); info("stare", d.list.count()); d.fill(city.clone(), 2); pump(); save("miejsce_lista", &d.w);
    d.list.setCurrentRow(1); d.ok(); info("miasto0", list![store.settings.get("weather_city").deep(), d.w.isVisible(), d.w.result()]); let d = WeatherPlaceDialog::new(Nil, store); d.w.show(); pump(); d.fill(city, 0); named(&d.search, "Return"); pump(); info("miasto", list![store.settings.get("weather_city").deep(), d.w.isVisible(), d.w.result()]); store.settings.set("weather_city", dict! {"name" => "", "lat" => V::Null});
    // --- próbnik
    let pm = QPixmap::new_i_i(500, 360); { let p = Pt::on(&pm); let g = QLinearGradient::new_f_f_f_f(0.0, 0.0, 500.0, 360.0); g.setColorAt(0.0, &col("#103050")); g.setColorAt(1.0, &col("#f0a020")); p.fillRect_Rect_Brush(&QRect::new_i_i_i_i(0, 0, 500, 360), &grad(&g)); }
    let o = ScreenPicker::with_shot(&pm, &QRect::new_i_i_i_i(0, 0, 500, 360)); let got = List::new(); let g2 = got.clone(); o.done.connect_static(move |c| g2.push(c.map(|c| c.name()))); let w = o.w; w.show(); pump();
    for (i, (x, y)) in [(60, 80), (480, 60), (30, 340), (499, 359), (0, 0)].into_iter().enumerate() { let q = pf(x as f64, y as f64); send(&w, QEvent(QMouseEvent::new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(5, &q, &q, 0, 0, NM).0)); pump(); save(&format!("probnik_{i}"), &w); mouse(&w, x, y, LB); }
    send(&w, QEvent::new(11)); pump(); save("probnik_poza", &w); mouse(&w, 5, 5, 2); key(&w, 0x01000000, ""); key(&w, 65, "a"); info("probnik", got); w.close(); pump();
    // --- Rynek Widgetów i wspólne dane dwóch okien
    let ids = txt::WIDGETS().d().keys(); let ws = Dict::new(); for (i, w) in ids.iter().enumerate() { ws.set(w, dict! {"on" => i % 4 == 0, "side" => if i % 3 != 0 { "left" } else { "right" }, "order" => i as i64, "collapsed" => false}); } store.settings.set("widgets", ws);
    let host2 = WidgetHost::new(store, br.clone()); hosts.borrow_mut().push(host2.clone()); let par = QWidget::new(); par.resize_i_i(1100, 800); host.sync(); let m = WidgetMarket::new(par, store, host); m.w.show(); pump(); save("rynek", &m.w); let area = QScrollArea(els(&m.w, "QScrollArea")[0].0);
    area.vbar().setValue(500); pump(); save("rynek2", &m.w); area.vbar().setValue(5000); pump(); save("rynek3", &m.w); typ(&m.search, "poGoda"); pump(); save("rynek_szukaj", &m.w); typ(&m.search, "zzz"); pump(); save("rynek_brak", &m.w); m.search.clear(); click(&m.tabs[1]); pump(); save("rynek_zainst", &m.w);
    let st = || V::Dict(store.settings.sub("widgets")).deep(); info("rynek0", st()); let tb = |t: &str, i: usize| { click(&els(&m.w, "QToolButton").into_iter().filter(|w| tip(w) == t).collect::<Vec<_>>()[i]); wait(60); };
    tb("W dół", 0); info("rynek1", st()); tb("W górę", 1); info("rynek2", st()); tb("Przenieś do prawego panelu", 0); info("rynek3", st()); tb("Odinstaluj", 2); info("rynek4", st()); pump(); save("rynek_zainst2", &m.w);
    let push = |t: &str, i: usize| { click(&els(&m.w, "QPushButton").into_iter().filter(|w| text(w) == t).collect::<Vec<_>>()[i]); wait(60); }; host.right.user_collapsed.set(true); click(&m.tabs[0]); pump(); store.settings.set("features", dict! {"right" => false});
    for i in 0..2 { push("+ Prawy panel", i); info(&format!("rynek_dodaj{i}"), list![st(), V::Dict(store.settings.sub("features")).deep()]); } push("Odinstaluj", 0); info("rynek_usun", list![st(), LOG.with(|l| V::List(l.clone()).deep())]); save("rynek_po", &m.w);
    for w in &ids { store.set_wcfg(w, false, &dict! {"on" => false}); } store.layout_changed.emit(()); wait(60); click(&els(&m.w, "QToolButton").into_iter().find(|w| text(w).starts_with("Zainst")).unwrap()); pump(); save("rynek_pusty", &m.w); m.w.accept(); LOG.with(|l| l.clear());
    for w in ["notes", "todo"] { store.set_wcfg(w, false, &dict! {"on" => true}); } store.settings.set("notes", "a"); store.settings.set("todo", List::new()); store.layout_changed.emit(()); wait(60); host2.sync(); let g = |h: &WidgetHost, w: &str| h.get(w).unwrap(); let (an, at_, bn, bt) = (g(host, "notes"), g(host, "todo"), g(&host2, "notes"), g(&host2, "todo"));
    me::<NotesWidget>(&an, |w| w.edit.setPlainText("wspólne")); wait(760); me::<TodoWidget>(&at_, |w| { w.inp.setText("razem"); named(&w.inp, "Return"); }); wait(30); let mut s = String::new(); me::<NotesWidget>(&bn, |w| s = w.edit.toPlainText());
    info("wspolne", list![s, tree(&bt.w) == tree(&at_.w), els(&bt.w, "QCheckBox").len() as i64]); me::<NotesWidget>(&bn, |w| w.edit.setPlainText("koniec")); bn.shutdown(); let mut s = String::new(); me::<NotesWidget>(&an, |w| s = w.edit.toPlainText()); info("wspolne2", list![store.settings.get("notes"), s]);
}
