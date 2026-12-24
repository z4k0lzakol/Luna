//! Program testowy modułu services; to samo na oryginale robi tests/uslugi.py. Katalog domowy musi być tymczasowy.
//!   uslugi obrazy SCENA.json KATALOG    – strony ustawień, parowanie i menu do PNG
//!   uslugi agent OPCJE.json             – Luna sterowana liniami JSON (tests/dzialanie.py)
use luna_base::*;
use luna_core::{qt::*, *};
use luna_secure::{link::*, util::py_text, vault, set_vault, Bookmarks, Vault};
use luna_services::{hooks::testy as T, update::proba, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc, sync::atomic::{AtomicBool, Ordering::SeqCst}, time::{Duration, Instant}};

thread_local! { static LOG: List = List::new(); static HI: RefCell<Dict> = RefCell::default(); static RL: RefCell<List> = RefCell::default(); static OKNO: RefCell<Option<Rc<Okno>>> = const { RefCell::new(None) }; static STRONA: RefCell<Option<(Dlg, QDialog, SmoothScroll)>> = const { RefCell::new(None) }; static MENU: Cell<QMenu> = Cell::new(QMenu::null()); }
fn log(l: List) { LOG.with(|x| x.push(l)); }
fn out(v: V) { use std::io::Write; let mut o = std::io::stdout().lock(); let _ = writeln!(o, "{}", json_dumps(&v, None)); let _ = o.flush(); }
fn pump() { for _ in 0..6 { QCoreApplication::processEvents(); } }

struct Okno { w: QWidget, store: Store, notice: NoticeBar, tabs: List, private: bool }
#[derive(Clone)] struct O(Rc<Okno>);
impl LunaWindow for O {
    fn widget(&self) -> QWidget { self.0.w }
    fn is_private(&self) -> bool { self.0.private }
    fn open_url_new_tab(&self, url: &str) { log(list!["open", url]); }
    fn new_tab(&self) {} fn new_window(&self, _: bool) {}
}
impl ServiceBrowser for O {
    fn notice(&self) -> NoticeBar { self.0.notice.clone() }
    fn session_tabs(&self) -> List { self.0.tabs.clone() }
    fn used_workspaces(&self) -> Vec<String> { vec!["Główna".into(), "Używana".into()] }
    fn cycle_tab(&self, s: i64) { log(list!["cycle", s]); }
    fn run_js(&self, js: &str) { log(list!["js", js]); }
    fn on_new_release(&self, v: &str, u: &str, a: &Dict) { log(list!["release", v, u]); auto_installer().fetch(v, a); }
    fn apply_update(&self) { let r = updater().pull(); log(list!["pull", r.0, r.1]); }
}
struct D(QDialog, O);
impl SettingsHost for D { fn widget(&self) -> QWidget { *self.0 } fn store(&self) -> Store { self.1.0.store.clone() } fn browser(&self) -> Option<Rc<dyn ServiceBrowser>> { alive(self.1.0.w.0).then(|| Rc::new(self.1.clone()) as _) } fn accept(&self) { self.0.accept() } }

fn text(v: &V) -> String { if v.is_null() { return String::new(); } v.str().map_or_else(|| v.text(), str::to_owned) }
fn setup(o: &V) -> O {
    let app = app_new(&["luna".into()]); T::setup(); luna_ui::load_local_fonts(); app.setStyleSheet(&full_style()); install();
    if !o.get("bez_sejfu").truthy() { set_vault(Some(Vault::new())); }
    let store = Store::new(); let w = QWidget::new(); w.setObjectName(b"okno"); w.resize_i_i(900, 600); let v = QVBoxLayout::new_Widget(w); let notice = NoticeBar::new(); v.addWidget(notice.w); v.addStretch_i(1);
    let priv_ = O(Rc::new(Okno { w: QWidget::new(), store: store.clone(), notice: NoticeBar::new(), tabs: list![dict! {"url" => "https://tajne.example/", "title" => "Tajne"}], private: true }));
    let b = O(Rc::new(Okno { w, store, notice, tabs: o.get("tabs").l(), private: false })); w.show(); OKNO.with(|x| *x.borrow_mut() = Some(b.0.clone()));
    let read = |n: &str| std::fs::read_to_string(data_file(n)).ok().and_then(|t| json_loads(&t)).unwrap_or_default(); HI.with(|h| *h.borrow_mut() = read(".luna_zakreslenia.json").d()); RL.with(|h| *h.borrow_mut() = read(".luna_do_przeczytania.json").l());
    let (b2, opt) = (b.clone(), o.clone()); let files = o.get("files").str().map(PathBuf::from); let qr = o.get("qr").str().map(str::to_owned);
    services_hooks(|h| {
        *h.windows.borrow_mut() = Some(Rc::new(move || [priv_.clone(), b2.clone()].into_iter().filter(|x| alive(x.0.w.0)).map(|x| Rc::new(x) as Rc<dyn ServiceBrowser>).collect()));
        *h.highlights.borrow_mut() = Some(Rc::new(|| HI.with(|h| h.borrow().clone()))); *h.readlater.borrow_mut() = Some(Rc::new(|| RL.with(|h| h.borrow().clone())));
        *h.set_highlights.borrow_mut() = Some(Rc::new(|d| { write_json(&data_file(".luna_zakreslenia.json"), &d); HI.with(|h| *h.borrow_mut() = d); luna_base::sync_touch(); }));
        *h.set_readlater.borrow_mut() = Some(Rc::new(|d| { write_json(&data_file(".luna_do_przeczytania.json"), &d); RL.with(|h| *h.borrow_mut() = d); luna_base::sync_touch(); }));
        *h.test_link.borrow_mut() = Some(Rc::new(move |x| { x.listen = std::net::Ipv4Addr::LOCALHOST; x.port = 0; x.discovery = opt.get("discovery").truthy(); x.discovery_port = opt.get("discovery_port").i_or(0) as u16; x.name = opt.get("name").s_or("Komputer testowy"); }));
        if let Some(f) = files { *h.test_files_dir.borrow_mut() = Some(Rc::new(move || f.clone())); }
        if let Some(q) = qr { *h.qr_pixmap.borrow_mut() = Some(Rc::new(move |_, _| { let p = QPixmap::new_s(&q); (!p.isNull()).then_some(p) })); }
    });
    if let Some(u) = o.get("up").dict() {
        let p = |k: &str| u.get(k).str().map(PathBuf::from); let kind = ["win", "mac", "appimage", "tar"].into_iter().find(|k| u.get("kind") == **k);
        proba::original(proba::Opts { kind, msix: u.get("msix").truthy(), repo: p("repo"), api: u.get("api").str().map(str::to_owned), folder: p("folder"), signature: u.get("signature").str().map(str::to_owned) });
    }
    b
}
fn dialog(b: &O, page: &str) -> (Dlg, QDialog, SmoothScroll) {
    let d = QDialog::new_Widget(b.0.w); d.setObjectName(b"settings"); d.setWindowFlag_WindowType_b(Qt::WindowType::FramelessWindowHint, true); d.resize_i_i(750, 590); let l = QVBoxLayout::new_Widget(d); l.setContentsMargins(1, 1, 1, 1);
    let st = QStackedWidget::new(); st.setObjectName(b"clear"); l.addWidget(st); let dlg: Dlg = Rc::new(D(d, b.clone()));
    let s = scroll_page(&match page { "devices" => page_devices(&dlg), "sync" => page_sync(&dlg), _ => page_updates(&dlg) }); st.addWidget(s.w); (dlg, d, s)
}
fn near(lm: &LinkManager, n: &List) { if let Some(l) = lm.link() { for x in n.iter() { let s = |i: i64| x.at(i).s(); l.saw(&s(0), &s(1), &s(2), &s(3), &s(4), x.at(5).i() as u16); } } }
fn state_of(u: &V) -> Option<State> { let d = u.dict()?; if d.is_empty() { return None; } Some(State { checked: d.get("checked").f(), behind: d.get("behind").i(), dirty: d.get("dirty").truthy(), error: d.get("error").s(), auth: d.get("auth").b_or(true), changes: d.get("changes").l().strs() }) }

fn obrazy(o: &V, dir: &str) {
    let b = setup(o); std::fs::create_dir_all(dir).unwrap(); let store = b.0.store.clone(); let name = o.get("name_").s();
    let save = |n: &str, p: &QPixmap| { if !p.save_s_s(&format!("{dir}/{name}{n}.png"), "PNG") { println!("nie zapisano {name}{n}"); } };
    let lm = link_manager(&store); if o.get("start").truthy() { lm.start(); near(&lm, &o.get("near").l()); }
    if let Some(p) = o.get("pw").str() { vault().unwrap().set_sync_password(p); }
    let sm = sync_manager(&store); if o.get("sync").truthy() { sm.start(); } if let Some(e) = o.get("sync_error").str() { *sm.sync.error.borrow_mut() = e.into(); }
    updater().set_state(state_of(&o.get("state")), o.get("busy").truthy());
    match o.get("page").s().as_str() {
        "pair" => {
            let d = pair_dialog_with(b.0.w, &lm, "luna://pair?d=test", "042917", "Komputer testowy"); d.w.show(); pump(); save("", &d.w.grab());
            if let Some(l) = lm.link() { let p = o.get("paired"); std::fs::write(data_file("nowe.json"), "").ok(); add_peer(&l, &p); lm.peers_sig.emit(()); pump(); save("_po", &d.w.grab()); }
        }
        "menu" => {
            let m = QMenu::new_Widget(b.0.w); m.addAction("Otwórz w nowej karcie"); m.addSeparator(); send_to_device_menu(&m, "https://example.com/", "Tytuł"); m.addAction("Kopiuj adres"); m.popup(&QPoint::new_i_i(5, 5)); pump(); save("", &m.grab());
            let e = T::menu(&m); println!("{e:?}"); if let Some(i) = e.iter().position(|x| x.2) { let s = T::submenu(&m, i as i32); s.popup(&QPoint::new_i_i(50, 5)); pump(); save("_pod", &s.grab()); }
        }
        "notice" => {}
        p => {
            let (_dlg, d, s) = dialog(&b, p); d.show(); pump(); save("", &d.grab());
            if o.get("klik").truthy() { T::click(&d, &o.get("klik").s(), 0); let t = Instant::now(); while t.elapsed() < Duration::from_millis(7000) { pump(); std::thread::sleep(Duration::from_millis(5)); } save("_klik", &d.grab()); }
            let _ = s; d.resize_i_i(750, 1500); pump(); save("_cala", &d.grab());
        }
    }
    shutdown(); exit_process(0)
}
/// Nowe sparowane urządzenie: prawdziwe parowanie z drugim połączeniem w tym samym programie.
fn add_peer(l: &Link, p: &V) {
    let d = std::env::temp_dir().join(format!("luna_para_{}.json", std::process::id())); let _ = std::fs::remove_file(&d);
    let other = Link::new(&d, std::sync::Arc::new(NoHandler), Options { name: p.get("name").s(), kind: p.get("type").s(), port: 0, discovery: false, listen: std::net::Ipv4Addr::LOCALHOST, ..Options::default() }); other.start().unwrap();
    let uri = Link::parse_pair_uri(&l.pair_uri()).unwrap(); let (o2, fp, port) = (other.clone(), l.fp(), l.port().unwrap()); std::thread::spawn(move || o2.pair_with("127.0.0.1", port, &fp, &py_text(&uri["code"])).map(|_| ())).join().unwrap().unwrap(); other.stop(); let _ = std::fs::remove_file(&d);
}

fn peer_v(p: &Peer) -> V { dict! {"id" => p.id.as_str(), "name" => p.name.as_str(), "type" => p.kind.as_str(), "fp" => p.fp.as_str()}.into() }
fn bg(id: V, f: impl FnOnce() -> Result<V2, LinkError> + Send + 'static) { let id = id.i(); std::thread::spawn(move || { let r = f(); let d = match r { Ok(v) => dict! {"id" => id, "r" => V::from(v)}, Err(e) => dict! {"id" => id, "err" => e.to_string()} }; out(d.into()); }); }
type V2 = Json;
fn cmd(b: &O, c: &V) -> Option<V> {
    let store = b.0.store.clone(); let lm = link_manager(&store); let a = c.get("a").l(); let s = |i: i64| text(&a.at(i)); let id = c.get("id"); let link = || lm.link().expect("bez połączenia");
    Some(match c.get("c").s().as_str() {
        "start" => { let ok = lm.start(); let l = lm.link(); dict! {"ok" => ok, "error" => lm.error(), "port" => l.as_ref().and_then(|l| l.port()).map(i64::from), "id" => l.as_ref().map(|l| l.id()), "fp" => l.as_ref().map(|l| l.fp())}.into() }
        "stop" => { lm.stop(); V::Null } "on" => { lm.set_on(a.at(0).truthy()); V::Null } "feat" => { lm.set_feat(&s(0), a.at(1).truthy()); V::Null }
        "code" => py_text(&Link::parse_pair_uri(&link().pair_uri()).unwrap()["code"]).into(),
        "pair" => { let l = link(); let (x, p, f, k) = (s(0), a.at(1).i() as u16, s(2), s(3)); bg(id, move || Ok(json!({"id": l.pair_with(&x, p, &f, &k)?.id}))); return None; }
        "saw" => { near(&lm, &list![V::List(a.clone())]); V::Null } "peers" => lm.peers().iter().map(peer_v).collect::<List>().into(), "reachable" => lm.reachable(&s(0)).into(),
        "nearby" => link().nearby().iter().map(|n| V::from(list![n.id.as_str(), n.name.as_str(), n.kind.as_str(), n.fp.as_str(), n.addr.as_str(), n.port as i64, n.paired])).collect::<List>().into(),
        "send_url" => { lm.send_url(&s(0), &s(1), &s(2)); V::Null }
        "send_files" => { let to = match link().nearby().into_iter().find(|n| n.id == s(0) && !n.paired) { Some(n) => Dest::Near(n), None => Dest::Peer(s(0)) }; lm.send_files(to, a.at(1).l().strs()); V::Null }
        "cancel" => { lm.cancel_files(); V::Null } "sync" => { lm.sync_all(); V::Null } "clip" => { QGuiApplication::clipboard().setText(&s(0)); V::Null } "secret" => { copy_secret(&s(0)); V::Null } "clip?" => QGuiApplication::clipboard().text().into(),
        "notify" => { lm.notify_phones(&s(0), &s(1), ""); V::Null }
        "remote" => { let l = link(); let (p, k, v) = (s(0), s(1), a.at(2).json()); bg(id, move || l.remote(&p, &k, v)); return None; }
        "tabs" => { let l = link(); let p = s(0); bg(id, move || l.tabs_of(&p)); return None; }
        "forget" => { link().forget(&s(0), a.at(1).truthy()); V::Null }
        "set" => { let v = a.at(1); match s(0).as_str() {
            "tiles" => { store.set_items(v.l()); store.save(true); } "bookmarks" => { Bookmarks::set_items(v.l()); Bookmarks::save(); }
            "highlights" => services_hooks(|h| h.set_highlights.borrow().clone()).unwrap()(v.d()), "readlater" => services_hooks(|h| h.set_readlater.borrow().clone()).unwrap()(v.l()),
            "settings" => { store.settings.update(&v.d()); store.save_settings(); } "logins" => { vault().unwrap().data().set("logins", v); vault().unwrap().save(); } "deleted" => { vault().unwrap().data().set("deleted", v); vault().unwrap().save(); }
            "addresses" => { vault().unwrap().data().set("addresses", v); vault().unwrap().save(); } "sync_pw" => vault().unwrap().set_sync_password(&v.s()), k => { vault().unwrap().data().set(k, v); vault().unwrap().save(); } } V::Null }
        "state" => { let v = vault(); let d = v.as_ref().map(|v| v.data()).unwrap_or_default(); let ot = |x: Vec<(String, i64, List)>| x.into_iter().map(|t| V::from(list![t.0, t.1, t.2])).collect::<List>();
            dict! {"tiles" => store.items(), "bookmarks" => Bookmarks::items(), "highlights" => HI.with(|h| h.borrow().clone()), "readlater" => RL.with(|h| h.borrow().clone()), "settings" => &store.settings, "logins" => d.get("logins"), "deleted" => d.get("deleted"), "addresses" => d.get("addresses"),
                "link_tabs" => ot(lm.other_tabs()), "sync_tabs" => ot(sync_manager(&store).sync.other_tabs()), "sync_error" => sync_manager(&store).sync.error.borrow().as_str(), "peers" => lm.peers().iter().map(peer_v).collect::<List>()}.into() }
        "vault" => Vault::new().data().into(),   // na nowo z dysku
        "file" => std::fs::read_to_string(data_file(&s(0))).ok().and_then(|t| json_loads(&t)).unwrap_or_default(),
        "notice" => { let n = &b.0.notice; dict! {"text" => n.text.text(), "visible" => n.w.isVisible(), "buttons" => (0..n.btns.count()).map(|i| V::from(QPushButton(n.btns.itemAt(i).widget().0).text())).collect::<List>()}.into() }
        "nclick" => T::click(&b.0.notice.w, &s(0), 0).into(), "log" => { let l = LOG.with(|l| V::from(l.clone()).deep()); LOG.with(|l| l.clear()); l }
        "sync_start" => { sync_manager(&store).start(); V::Null } "sync_write" => { sync_manager(&store).sync.write(); V::Null } "sync_read" => { sync_manager(&store).sync.read_all(); V::Null }
        "page" => { let p = dialog(b, &s(0)); p.1.show(); let old = STRONA.with(|x| x.borrow_mut().replace(p)); if let Some(o) = old { o.1.deleteLater(); } V::Null }
        "page_close" => { let old = STRONA.with(|x| x.borrow_mut().take()); if let Some(o) = old { o.1.deleteLater(); } V::Null }
        "labels" => { let d = STRONA.with(|x| x.borrow().as_ref().map(|x| x.1)).unwrap(); T::labels(&d).into() } "pclick" => { let d = STRONA.with(|x| x.borrow().as_ref().map(|x| x.1)).unwrap(); T::click(&d, &s(0), a.at(1).i() as i32).into() }
        "check" => { let d = STRONA.with(|x| x.borrow().as_ref().map(|x| x.1)).unwrap(); T::check_box(&d, a.at(0).i() as i32).setChecked(a.at(1).truthy()); V::Null }
        "edit" => { let d = STRONA.with(|x| x.borrow().as_ref().map(|x| x.1)).unwrap(); T::type_in(&T::line_edit(&d, a.at(0).i() as i32), &s(1)); V::Null }
        "dialog" => T::dialog().into(), "answer" => { T::answer(&s(0), a.at(1).truthy()); V::Null }
        "menu" => { let m = QMenu::new(); send_to_device_menu(&m, &s(0), &s(1)); MENU.set(m); let e = T::menu(&m); let sub = e.first().map(|_| T::menu(&T::submenu(&m, 0))).unwrap_or_default(); list![e.len(), sub.into_iter().map(|x| V::from(list![x.0, x.1])).collect::<List>()].into() }
        "trigger" => { T::trigger(&T::submenu(&MENU.get(), 0), a.at(0).i() as i32); V::Null }
        "fetch" => { let ai = auto_installer(); thread_local! { static ONCE: Cell<bool> = const { Cell::new(false) }; } if !ONCE.replace(true) { ai.ready.connect_static(|r| log(list!["ready", r.0, r.1])); ai.failed.connect_static(|e| log(list!["failed", e])); ai.progress.connect_static(|p| log(list!["progress", p])); } ai.fetch(&s(0), &a.at(1).d()); V::Null }
        "install" => { let r = auto_installer().install(a.at(0).truthy()); let v = proba::RUNS.lock().unwrap(); list![r, v.iter().map(|x| V::from(list![x.0.as_str(), x.1.clone(), x.2.iter().map(|(k, v)| V::from(list![k.as_str(), v.as_str()])).collect::<List>()])).collect::<List>()].into() }
        "release" => { let rc = ReleaseCheck::new(QCoreApplication::instance()); let r = rc.weak(); rc.found.connect_static(move |x| log(list!["found", x.0, x.1, r.up().map(|r| r.assets())])); rc.done.connect_static(|x| log(list!["done", x])); rc.check(); V::Null }
        "up_check" => { let u = updater(); u.result.connect_static(|s| log(list!["result", s.behind, s.dirty, s.error, s.auth, s.changes])); u.check(false); u.available().into() }
        "up_news" => { let u = updater(); u.news.connect_static(|x| log(list!["news", x.0, x.1])); u.changes_since(&s(0), 5); V::Null } "up_version" => updater().version().into(), "up_pull" => { let r = updater().pull(); list![r.0, r.1].into() }
        "side" => { proba::off(); list![side_by_side(), AutoInstaller::supported()].into() }
        "block" => { std::thread::sleep(Duration::from_millis(a.at(0).i() as u64)); V::Null }
        "close_window" => { b.0.w.deleteLater(); V::Null }
        "quit" => { let t = Instant::now(); shutdown(); out(dict! {"id" => id, "r" => t.elapsed().as_secs_f64()}.into()); exit_process(0) }
        x => format!("nieznane polecenie {x}").into(),
    })
}
static READY: AtomicBool = AtomicBool::new(false);
fn agent(o: &V) {
    let _b = setup(o); let app = QCoreApplication::instance(); app.setProperty("x", &json!(1)); READY.store(true, SeqCst);
    std::thread::spawn(|| { for l in std::io::stdin().lines() { let Ok(l) = l else { break }; post(move || { let c = json_loads(&l).unwrap_or_default(); let b = O(OKNO.with(|x| x.borrow().clone()).unwrap()); if let Some(r) = cmd(&b, &c) { out(dict! {"id" => c.get("id"), "r" => r}.into()); } }); } exit_process(0) });
    out(dict! {"ready" => true}.into()); QApplication::exec(); exit_process(0)
}
fn main() {
    let home = std::env::var("USERPROFILE").or(std::env::var("HOME")).unwrap_or_default(); assert!(home.contains("Temp") || home.contains("scratchpad"), "tylko tymczasowy katalog domowy");
    let a = argv(); let o = json_loads(&std::fs::read_to_string(&a[2]).unwrap()).unwrap(); if a[1] == "obrazy" { obrazy(&o, &a[3]) } else { agent(&o) }
}
