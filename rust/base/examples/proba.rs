//! Program testowy dla testy/porownaj.py – to samo robi testy/proba.py z oryginalną Luną. Działa tylko w podanym (tymczasowym) katalogu domowym.
use luna_base::*;
use luna_core::{qt::*, *};
use std::{cell::{Cell, RefCell}, io::Read, rc::Rc};

struct Okno { w: QWidget, private: bool, lista: Rc<RefCell<Vec<Rc<dyn LunaWindow>>>> }
impl LunaWindow for Okno {
    fn widget(&self) -> QWidget { self.w } fn is_private(&self) -> bool { self.private }
    fn open_url_new_tab(&self, u: &str) { say("URL", u) } fn new_tab(&self) { say("KARTA", "") }
    fn new_window(&self, p: bool) { say("OKNO", if p { "prywatne" } else { "" }); let o = okno(p, self.lista.clone()); self.lista.borrow_mut().push(o); }
}
fn okno(private: bool, lista: Rc<RefCell<Vec<Rc<dyn LunaWindow>>>>) -> Rc<dyn LunaWindow> { let w = QWidget::new(); w.show(); Rc::new(Okno { w, private, lista }) }
fn say(a: &str, b: &str) { use std::io::Write; println!("{}", json_dumps_ascii(&list![a, b].into())); let _ = std::io::stdout().flush(); }

fn magazyn(ops: List) {
    let s = Store::new(); let n: [Rc<Cell<i64>>; 4] = Default::default();
    for (sig, c) in [&s.changed, &s.weather_changed, &s.layout_changed, &s.features_changed].into_iter().zip(n.clone()) { sig.connect_static(move |_| c.set(c.get() + 1)); }
    let out = List::new(); out.push(list![s.items(), s.recent(), s.history(), &s.settings, current_engine(), txt::GLASS_ALPHA().at(0), s.settings.same(&settings())]); let out = V::List(out).deep().l();
    for o in ops.iter() {
        let (a, b, c) = (o.at(1), o.at(2), o.at(3)); let r: V = match o.at(0).s().as_str() {
            "engine" => { s.set_engine(&a.s()); V::Null } "feature" => { s.set_feature(&a.s(), b.truthy()); s.feature(&a.s()).into() }
            "features" => txt::FEATURES().d().keys().iter().map(|k| V::from(s.feature(k))).collect::<List>().into(),
            "wcfg" => txt::WIDGETS().d().keys().iter().map(|k| V::from(s.wcfg(k))).collect::<List>().into(), "set_wcfg" => { s.set_wcfg(&a.s(), b.truthy(), &c.d()); V::Null }
            "side" => list![s.side_order("left"), s.side_order("right")].into(), "layout" => { s.apply_layout(&a.l().strs(), &b.l().strs(), c.dict().as_ref()); V::Null }
            "add" => { s.add(&a.s(), &b.s(), c.truthy()); V::Null } "recent" => { s.add_recent(&a.s(), &b.s()); V::Null } "bump" => { s.bump_day(a.i(), b.truthy()); V::Null }
            "remove" => { let t = a.s(); s.remove_history(|h| h.get("url").s().contains(&t)); V::Null } "clear" => { s.clear_history(); V::Null }
            "streak" => { let r = s.streak(); list![r.0, r.1].into() } "stats" => s.stats().into(), "save" => { s.save(true); s.save_settings(); V::Null } "quiet" => { s.save_quiet(); V::Null }
            "city" => { s.set_city(&a.d()); V::Null } "failed" => [".luna.json", ".luna_ustawienia.json", ".luna_historia.json", ".luna_ostatnie.json"].iter().map(|f| V::from(load_failed(f))).collect::<List>().into(),
            "frozen" => { set_frozen_data(a.truthy()); V::Null } x => panic!("{x}"),
        };
        out.push(list![r.deep(), n.iter().map(|c| V::Int(c.get())).collect::<List>()]);
    }
    println!("{}", json_dumps_ascii(&out.into()));
}
fn siec(urls: List) {
    let s = Store::new(); let (out, left) = (Dict::new(), Rc::new(Cell::new(urls.len())));
    for (i, u) in urls.iter().enumerate() { let (o, l) = (out.clone(), left.clone());
        s.http_ex(&u.at(0).s(), &[("Add-Padding", "tak")], 3000, u.at(1).truthy(), move |r| { o.set(&i.to_string(), list![if u.at(1).truthy() { V::from(String::from_utf8_lossy(&r.data).into_owned()) } else { r.json }, r.err.is_some(), r.status]); l.set(l.get() - 1); if l.get() == 0 { QCoreApplication::quit(); } }); }
    QApplication::exec(); println!("{}", json_dumps_ascii(&(0..urls.len()).map(|i| out.get(&i.to_string())).collect::<List>().into()));
}
fn main() {
    let r = std::panic::catch_unwind(run); exit_process(if r.is_ok() { 0 } else { 101 })
}
fn run() {
    let a = argv(); let real = std::env::var("LUNA_TEST_HOME").expect("uruchamiać przez testy/porownaj.py"); assert_eq!(paths().base_home.to_string_lossy(), real);
    prepare_process(); wait_for_previous(); let app = app_new(&a); let cmd = a.iter().skip(1).find(|x| !x.starts_with("--")).cloned().unwrap_or_default();
    let input = || { let mut t = String::new(); std::io::stdin().read_to_string(&mut t).unwrap(); json_loads(&t).unwrap().l() };
    match cmd.as_str() {
        "magazyn" => magazyn(input()), "siec" => siec(input()),
        "profil" => {
            let args = argv(); let urls = startup_urls(&args.iter().filter(|x| **x != "profil").cloned().collect::<Vec<_>>());
            let l = match acquire_profile(&urls, startup_cmd(&args)) { Acquired::Locked(l) => l, Acquired::Forwarded => { say("PRZEKAZANO", ""); exit_process(0) } Acquired::Busy => { say("ZAJETY", ""); exit_process(0) } };
            let lista: Rc<RefCell<Vec<Rc<dyn LunaWindow>>>> = Rc::default(); let g = okno(false, lista.clone()); lista.borrow_mut().push(g); let l2 = lista.clone();
            let srv = listen_for_instances(&app, Rc::new(move || l2.borrow().clone())); say("DZIALA", &srv.map_or("bez serwera".into(), |_| app_user_model_id()));
            std::thread::spawn(|| { let _ = std::io::stdin().read(&mut [0]); post(QCoreApplication::quit); }); QApplication::exec(); drop(l);
        }
        "awaria" => { install_error_guard(); install_crash_log(); record_previous_crash(); say("DZIENNIK", &read_text(&error_log()).unwrap_or_default());
            if has_arg("--padnij") { unsafe { std::ptr::write_volatile(std::hint::black_box(16 as *mut i32), 1); } }
            if has_arg("--panika") { single_shot(0, || panic!("próba ąę")); single_shot(300, QCoreApplication::quit); QApplication::exec(); let _ = std::thread::Builder::new().name("w tle".into()).spawn(|| panic!("wątek ż")).unwrap().join(); say("DZIENNIK", &read_text(&error_log()).unwrap_or_default()); } }
        "pasek" => { let w = QWidget::new(); let p = |f| { taskbar_progress(&w, f); w.property("_tb_progress").to_string() }; say("PASEK", &[p(None), p(Some(0.42)), p(Some(-1.0)), p(Some(1.0)), p(None)].join(" ")); }
        "zywe" => {   // prawdziwa sieć: ikona, miasta, pogoda, czcionki
            let s = Store::new(); let k = Rc::new(Cell::new(0)); let c = k.clone(); s.fetch_icon("https://www.wikipedia.org/", false); s.ensure_fonts(); s.set_city(&dict! {"name" => "Łódź", "region" => "Łódzkie", "lat" => 51.77, "lon" => 19.46});
            s.find_cities("Olsztyn", move |l| { c.set(l.map_or(0, |l| l.len())); }); hooks(|h| *h.full_style.borrow_mut() = Some(Rc::new(|| { say("STYL", ""); String::new() })));
            single_shot(9000, QCoreApplication::quit); QApplication::exec(); say("ZYWE", &format!("miasta {} pogoda {:?} ikona {} czcionki {}", k.get(), s.weather(), icon_path("https://www.wikipedia.org/").exists(), std::fs::read_dir(font_dir()).map_or(0, |d| d.count())));
        }
        "profile" => { let l = profile_lock(""); say("BLOKADA", &format!("{} {:?} {}", l.tryLock_i(0), list_profiles(), is_default_browser())); }
        x => panic!("nieznane polecenie {x}"),
    }
}
