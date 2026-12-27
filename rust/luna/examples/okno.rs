//! Całe okno Luny: te same kroki co tests/okno.py (oryginał); całość uruchamia tests/porownaj.sh.
//!     okno KROKI.json KATALOG_WYNIKÓW PORT     (USERPROFILE i HOME → katalog tymczasowy)
//!     okno wycieki N                            – otwieranie i zamykanie okien, liczba widżetów na końcu ma być stała
//!     okno agent OPCJE.json                    – okno sterowane liniami JSON (agent/mod.rs, tests/zlozone.py)
//! Flagi silnika tylko w QTWEBENGINE_CHROMIUM_FLAGS (Qt czyta środowisko C, nie `std::env`).
use luna_app::{ext::testy, prelude::*};
use luna_dialogs::{test_lock_face, test_lock_idle};
use std::io::Write;
mod agent;

thread_local! { static OUT: RefCell<PathBuf> = RefCell::default(); static ZAP: RefCell<Vec<V>> = RefCell::default(); static ODP: RefCell<Vec<List>> = RefCell::default(); static PORT: RefCell<String> = RefCell::default(); static NR: Cell<i64> = const { Cell::new(0) }; static OKNO: RefCell<Option<W<Browser>>> = RefCell::default(); }
trait Lst { fn lst(self) -> List; }
impl<T: Into<V>, I: Iterator<Item = T>> Lst for I { fn lst(self) -> List { self.map(Into::into).collect() } }
fn zap(v: impl Into<V>) { let v = v.into(); ZAP.with(|z| z.borrow_mut().push(v)); }
fn port() -> String { PORT.with(|p| p.borrow().clone()) }
fn bez(s: &str) -> String { let p = port(); if p.is_empty() { s.into() } else { s.replace(&p, "{P}") } }
fn url(s: &str) -> String { s.replace("{P}", &port()) }
fn pump(f: impl Fn() -> bool, ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) && f() { testy::flush(); QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
fn wait(ms: u64) { pump(|| true, ms); }
/// Obraz dopiero w spoczynku: żadna animacja nie trwa od 150 ms (kolejne kafelki ruszają co 55 ms).
fn spokoj() { let (t, ost) = (Instant::now(), Cell::new(Instant::now())); pump(|| { if luna_ui::hires_count() > 0 { ost.set(Instant::now()); } ost.get().elapsed().as_millis() < 150 && t.elapsed().as_secs() < 6 }, 7000); }
fn listy_gotowe() { let t = Instant::now(); pump(|| t.elapsed().as_millis() < 2500 || luna_app::shield().is_some_and(|s| !s.state.get().is_empty()), 60000); }   // listy filtrów: próba pobrania skończona, więc stan blokady jest ustalony
fn zapisz(x: &QWidget, n: &str) { let f = OUT.with(|o| o.borrow().join(format!("{:03}_{n}.png", NR.with(|n| n.get())))); x.grab().save_s_s(&f.to_string_lossy(), "PNG"); }
fn js(s: String) -> V { json_loads(&s).unwrap_or_default() }
thread_local! { static SERIA: Cell<bool> = const { Cell::new(false) }; }
static LISTA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn popup() -> QWidget { let p = testy::popup(); if alive(p.0) { p } else { testy::modal() } }
fn pilnuj(ost: &Cell<(P, i32)>) {   // menu i okna modalne: opis, obraz, wybór z listy odpowiedzi (domyślnie zamknięcie)
    if SERIA.get() { return; } let x = popup(); if !alive(x.0) || !x.isVisible() { return ost.set((std::ptr::null_mut(), 0)); } let (p, n) = ost.get(); if p != x.0 { return ost.set((x.0, 0)); } if n + 1 < 6 { return ost.set((p, n + 1)); } ost.set((p, 0));
    let o = ODP.with(|o| { let mut o = o.borrow_mut(); if o.is_empty() { list!["zamknij"] } else { o.remove(0) } }); testy::steady(&x); let k = ZAP.with(|z| z.borrow().len()); let menu = x.inherits("QMenu"); let co = o.at(0).s();
    if co != "cicho" { zap(if menu { list!["menu", x.width(), x.height(), js(testy::menu(&QMenu(x.0)))] } else { list!["okno", testy::title(&x), x.width(), x.height(), js(testy::tree(&x))] }); zapisz(&x, &format!("p{k}")); }
    single_shot(0, move || odpowiedz(x, &o));   // osobno: wybór może otworzyć następne okno, a zegar musi dalej działać
}
fn odpowiedz(x: QWidget, o: &List) {
    let co = o.at(0).s(); let wpis = list![o.clone(), V::Null]; zap(wpis.clone());
    let r: V = match &co[..] { "wybierz" => testy::choose(&x, &o.strs()[1..].join("\0")).into(), "wpisz" => testy::type_text(&x, &o.at(1).s()).into(), "guzik" => testy::press(&x, &o.at(1).s()).into(), "tarcza" => { if let Some(f) = test_lock_face() { for c in o.at(1).s().chars() { testy::key(&f.w, if c == '\n' { 0x0100_0004 } else { c.to_ascii_uppercase() as i64 }, 0, &c.to_string()); } } V::Null } "przewin" => { unsafe extern "C" { fn l_test_scroll(_: P, _: i32) -> i32; } unsafe { l_test_scroll(x.0, o.at(1).i() as i32) }.into() } "zaznacz" => testy::select(&x, &o.at(1).s()).into(), "sejf" => { if let Some(v) = luna_secure::vault::vault() { v.data().set(&o.at(1).s(), json_loads(&json_dumps(&o.at(2), None)).unwrap()); } V::Null } "zamknij" => { if x.inherits("QDialog") { QDialog(x.0).reject(); } else { x.close(); } V::Null } _ => V::Null }; wpis.set(1, r);
}
/// Okna w kolejności otwierania (Qt podaje je w przypadkowej).
fn okna() -> Vec<Browser> {
    thread_local! { static L: RefCell<Vec<W<Browser>>> = RefCell::default(); }
    L.with(|l| { let mut l = l.borrow_mut(); l.retain(|w| w.up().is_some()); for b in windows() { if !l.iter().any(|w| w.up().is_some_and(|x| x.w.0 == b.w.0)) { l.push(b.weak()); } } l.iter().filter_map(|w| w.up()).filter(|b| b.w.isVisible()).collect() })
}
fn w() -> Browser { let l = okna(); let c = OKNO.with(|o| o.borrow().as_ref().and_then(|w| w.up())); let c = c.filter(|c| l.is_empty() || l.iter().any(|x| x.w.0 == c.w.0)).or(l.into_iter().next()).expect("brak okna"); OKNO.with(|o| *o.borrow_mut() = Some(c.weak())); c }
fn laduje() -> bool { okna().iter().any(|b| b.tabs().iter().filter(|t| !t.asleep.get()).any(|t| t.views().iter().any(|v| testy::loading(&v.page.w)))) }
fn gotowe(ms: u64) {
    wait(60); let t = Instant::now(); let odp = || ODP.with(|o| !o.borrow().is_empty()); pump(|| laduje() || alive(popup().0) || odp() && t.elapsed().as_secs() < 3, 12000); if odp() { zap(list!["niewykonane", ODP.with(|o| o.take()).into_iter().lst()]); } wait(ms);
}
fn karta(w: &Browser, t: &Tab) -> List { list![t.title_text(), t.ws.borrow().clone(), t.group.borrow().clone(), t.container.borrow().clone(), t.pinned.get(), t.asleep.get(), bez(&t.pending.borrow()), t.on_home(), bez(&t.page_url()), t.sides().len(), w.is_cur(t), t.views().iter().map(|v| bez(&v.url())).lst(), t.icon().is_some_and(|i| !i.isNull())] }
fn stan() -> String {
    let w = w(); let s = &w.store; let ust: Dict = s.settings.items().into_iter().filter(|(k, _)| !["link", "seen_head", "session", "sync"].contains(&&k[..])).collect(); let g = w.w.geometry(); let nu = |l: &List| l.iter().map(|x| list![x.get("name"), bez(&x.get("url").s())]).lst();
    let r = dict! {"tytuł" => testy::title(&w.w), "geo" => list![g.x(), g.y(), g.width(), g.height()], "okna" => okna().iter().map(|b| list![b.private, b.primary, b.tabs().len()]).lst(), "ws" => w.ws(), "karty" => w.tabs().iter().map(|t| karta(&w, t)).lst(),
        "zamknięte" => w.s.closed.borrow().iter().map(|c| list![bez(&c.url), c.title.clone(), c.index]).lst(), "ust" => ust, "sesja" => if w.primary { w.session_data().into() } else { V::Null }, "elementy" => js(testy::tree(&w.w)), "popupy" => ZAP.with(|z| z.take()).into_iter().lst(), "ostatnie" => nu(&s.recent()), "kafelki" => nu(&s.items())};
    bez(&json_dumps(&r.into(), None))
}
thread_local! { static ROK: RefCell<Option<W<YearStory>>> = const { RefCell::new(None) }; static NOC: RefCell<Option<luna_core::W<luna_dialogs::YourNight>>> = const { RefCell::new(None) }; }
fn mysz(x: &QWidget, t: char, px: f64, py: f64, b: i64, km: i64) { testy::mouse(x, match t { 'd' => 2, 'u' => 3, 'm' => 5, _ => 4 }, px, py, b, km) }
fn krok(s: &List) {
    let w = w(); let a = |i: usize| s.at(i as i64 + 1); let t = |i: usize| w.tabs()[a(i).int().unwrap_or(0) as usize].clone(); let key = |t: Tab| tab_key(&t);
    let ile = match &s.at(0).s()[..] { "idz" | "karta" | "zamknij" | "przypnij" | "uspij" | "na_logo" | "na_przestrzen" => 1, "upusc" | "na_strone" | "z_boku" | "przesun" => 2, _ => 0 }; if (0..ile).any(|i| a(i).i() >= w.tabs().len() as i64) { return zap("brak karty"); }
    match &s.at(0).s()[..] {
        "menu_luny" => w.show_burger(), "menu_seria" => {   // przejścia w otwartym menu: grupa, klawisz albo klik w wiersz o podanej nazwie
            SERIA.set(true); let m = w.ui.burger_m; w.show_burger(); wait(200);
            for i in 0..s.len() - 1 {
                let k = a(i).l(); let n = k.at(1).s(); match &k.at(0).s()[..] { "idz" => w.burger_go(Box::leak(n.clone().into_boxed_str()), false), "klawisz" => testy::key(&m, k.at(1).i(), 0, ""), _ => match m.actions().into_iter().find(|a| a.text().split('\t').next() == Some(&n[..])) { Some(a) => { let (x, y) = w.burger_row(&a); for c in "mdu".chars() { mysz(&m, c, x, y, (c != 'm') as i64, 0); } } None => zap(list!["brak wiersza", n.clone()]) } }
                wait(250); let open = m.isVisible(); zap(list!["menu", k, open, m.actions().iter().map(|a| bez(&a.text())).lst()]); if open { zapisz(&QWidget(m.0), &format!("m{i:02}")); }
            }
            m.close(); SERIA.set(false);
        }, "kopia" => {   // rok i obserwowane przechodzą przez kopię zapasową
            let n = |f: &str| V::from(std::fs::metadata(luna_base::data_file(f)).map_or(-1, |m| m.len() as i64)); let d = luna_secure::backup_payload(&luna_secure::BackupParts { items: w.store.items(), recent: w.store.recent(), history: w.store.history(), settings: w.store.settings.clone(), highlights: Dict::new(), readlater: List::new() });
            let a = list![d.get("year").get("days").d().len() as i64, d.get("watched").l().len() as i64, n(".luna_rok.json"), n(".luna_obserwowane.json")]; for f in [".luna_rok.json", ".luna_obserwowane.json"] { let _ = std::fs::remove_file(luna_base::data_file(f)); } luna_secure::apply_backup(&d); zap(list!["kopia", a, n(".luna_rok.json"), n(".luna_obserwowane.json")]); } "skrot" => zap(list!["skrót", testy::shortcut(&w.w, &a(0).s())]), "guzik" => { let r = testy::press(&w.w, &a(0).s()); zap(list!["guzik", r]) } "adres" => { w.ui.address.setText(&url(&a(0).s())); w.ui.address.setModified(true); testy::emit(&w.ui.address, c"returnPressed", None); }
        "dodatek" => { let v = w.web(); match &a(0).s()[..] {
            "tablica" => { w.show_board(); } "tekst" => w.board_text(&a(1).s()), "link" => w.board_link(&url(&a(1).s()), &a(2).s()), "obraz" => w.board_image(&url(&a(1).s())), "notatka" => luna_app::board::test_note(&a(1).s(), &a(2).s()), "tablica?" => zap(V::from(luna_app::board::test_board().join("; "))),
            "mikser" => w.show_mixer(), "glosnosc" => luna_app::mixer::test_volume(&v.unwrap(), a(1).f()), "rozmowa" => w.mixer_call(&v.unwrap(), a(1).truthy()), "spokojny" => w.show_calm(), "wstan" => if let Some(c) = luna_app::calm::calm() { c.leave(); }, "bezczynnie" => { unsafe extern "C" { fn l_test_idle(_: i32); } unsafe { l_test_idle(a(1).i() as i32) } w.calm_tick(); zap(V::from(luna_app::calm::calm().is_some())); }
            "szukaj" => w.find_bar().edit.setText(&a(1).s()), "szlak" => w.show_trail(), "gwiazda" => { let u = url(&a(1).s()); let id = trail(|t| t.stars.iter().find(|s| s.url == u).map(|s| s.id)); w.trail_go(id.unwrap_or(0)); } "szlak?" => zap(V::from(trail(|t| t.stars.iter().map(|s| format!("{}<{} {}", s.id, s.from, s.url.rsplit('/').next().unwrap_or(""))).collect::<Vec<_>>().join("; ")))),
            "woda" => { luna_app::tide::test_tide(&a(1).s(), a(2).i()); w.apply_tide(); } "woda?" => zap(list![luna_app::tide::test_tide_used(&a(1).s()), luna_app::tide::test_tide_more(&v.unwrap())]), "okienko" => { unsafe extern "C" { fn l_test_top(_: P, _: usize) -> P; } let n = a(1).s(); let x = QWidget(unsafe { l_test_top(n.as_ptr() as P, n.len()) }); if x.is_null() { zap(V::from("BRAK OKNA")); } else { zapisz(&x, "okienko"); } } "noc?" => zap(V::from(night_level())), "mapa?" => test_map(&v.unwrap(), |x| zap(x)), x => panic!("dodatek {x}") } }
        "wstecz" => if let Some(v) = w.web() { v.w.back(); }, "idz" => t(0).go(&url(&a(1).s())), "nowa" => { let o = a(1); w.new_tab(NewTab { lazy_url: url(&a(0).s()), container: o.get("container").s(), ws: o.get("ws").str().map(|s| s.to_string()), group: o.get("group").s(), title: o.get("title").s(), activate: o.get("activate") != V::Bool(false) }); }
        "karta" => w.activate(&t(0)), "zamknij" => w.close_tab(&t(0), true), "przypnij" => w.pin_tab(&t(0), a(1).truthy()), "uspij" => w.sleep_now(&t(0)), "przesun" => w.ui.bar.w.moveTab(a(0).i(), a(1).i()), "przestrzen" => w.switch_ws(&a(0).s()), "usun_przestrzen" => w.delete_ws(), "pek" => w.show_keychain(),
        "menu_karty" => { let r = w.ui.bar.w.tabRect(a(0).i()).center(); testy::emit(&w.ui.bar.w, c"customContextMenuRequested", Some((r.x(), r.y()))); } "menu_plus" => testy::emit(&w.ui.plus, c"customContextMenuRequested", Some((3, 3))),
        "menu_strony" => { let d = a(0); let pt = d.get("pt").l(); let m = PageMenu { link: d.get("link").s(), media_url: d.get("media_url").s(), sel: d.get("sel").s(), edit: d.get("edit").truthy(), miss: d.get("miss").s(), sugg: d.get("sugg").l().strs(), image: d.get("image").truthy(), video: d.get("video").truthy(), pt: if pt.is_empty() { (50, 60) } else { (pt.at(0).i(), pt.at(1).i()) }, ..Default::default() };
            if let Some(v) = w.web() { w.page_context_menu(&v, &m, &a(1).s(), &w.w.mapToGlobal(&QPoint::new_i_i(300, 200))); } }
        "funkcja" => { w.store.settings.sub("features").set(&a(0).s(), a(1)); w.store.features_changed.emit(()); } "ustaw" => w.store.settings.set(&a(0).s(), a(1)), "paleta" => w.palette_go(&a(0).s()), "ustawienia" => w.open_settings(&a(0).s()),
        "upusc" => w.split_drop(&t(0), &t(1), a(2).i(), a(3).truthy()), "na_strone" => w.drop_tab_on_view(&t(0).main().expect("strona"), Some(t(1))), "z_boku" => w.split_with_tab(&t(0), &t(1)), "wyciagnij" => w.ui.bar.drag_out.emit(a(0).i()), "na_logo" => w.drop_tab_later(&key(t(0))), "na_przestrzen" => w.drop_tab_on_ws(&key(t(0))),
        "mysz" => { let x = match &a(0).s()[..] { "okno" => *w.w, "bar" => *w.ui.bar.w, "pasek" => QWidget(w.ui.strip.w.0), "adres" => QWidget(w.ui.address.0), "tło" => QWidget(w.ui.bg.w.0), _ => QWidget(w.ui.plus.0) }; for c in a(1).s().chars() { mysz(&x, c, a(2).f(), a(3).f(), a(4).int().unwrap_or(1), a(5).int().unwrap_or(0)); } }
        "rozmiar" => w.w.resize_i_i(a(0).i(), a(1).i()), "przelacz_okno" => { let l = okna(); let o = l[a(0).i() as usize % l.len()].weak(); OKNO.with(|x| *x.borrow_mut() = Some(o)); } "zamknij_okno" => if okna().len() > 1 { w.w.close(); }, "link" => w.open_url_new_tab(&url(&a(0).s()), &a(1).s()), "ai" => w.ai_ask(&a(0).s(), &a(1).s()),
        "kom" => { let p = w.apps();   // panel komunikatorów: co, dane
            match &a(0).s()[..] {
                "panel" => if p.w.isVisible() != a(1).truthy() { w.toggle_webapps(); }, "przelacz" => w.switch_side_panel(&a(1).s(), a(2).i()), "lista" => p.show_overview(), "wybierz" => p.select(&a(1).s()), "ponow" => p.reload(), "usun" => p.remove_app(&a(1).s()), "zamknij" => p.close_app(&a(1).s()), "x" => TabBrowser::close_side_panel(&w),
                "adresy" => w.store.settings.set("webapps", json_loads(&url(&a(1).dumps(None))).unwrap()), "buduj" => p.build_picks(), "szer" => w.side_width(a(1).i(), true), "najazd" => p.rows()[a(1).i() as usize].test_hover(), "menu" => { let b = p.more_button(); let m = b.menu(); m.popup(&b.mapToGlobal(&QPoint::new_i_i(0, 40))); } _ => {}
            }
            wait(a(3).int().unwrap_or(700) as u64); let q = if w.ai().w.isVisible() { w.ai() } else { w.apps() };
            zap(list![a(0), q.w.width(), q.provider(), q.refused().unwrap_or_default(), q.on_overview(), q.current().map(|v| list![bez(&v.url()), (v.w.zoomFactor() * 100.0).round() as i64, v.w.width()]), bez(&q.hint.text()), q.unread(), q.rows().iter().map(|r| V::from(format!("{}: {} ({})", r.name, r.sub.borrow(), r.count.get()))).collect::<List>(), w.store.settings.get("webapps").l().iter().map(|x| V::from(bez(&x.at(1).s()))).collect::<List>()]);
        }
        "lunaai" => {   // rozmowa z LunaAI: co, dane
            if a(0) == "ustaw" { luna_secure::ai::ai_put(&a(1).s(), &a(2).s(), &url(&a(3).s())); return; } if a(0) == "dostawca" { luna_secure::ai::TEST_BASE.with(|t| *t.borrow_mut() = Some(url("http://127.0.0.1:{P}/v1"))); luna_secure::ai::ai_pick(&a(1).s()); return; } if a(0) == "wolno" { luna_secure::ai::set_ai_may_act(a(1).truthy()); return; } if a(0) == "lista" { luna_secure::ai::ai_show(&w.store.settings, &a(1).s(), a(2).truthy()); luna_secure::ai::ai_changed(); return; }
            if a(0) == "kolejnosc" {   // uchwyt myszą na inne miejsce, potem strzałki; po każdym ruchu lista z ekranu i z ustawień
                let o = luna_dialogs::AiOrder::new(&w.store, |_, _| {}); o.w.resize_i_i(640, 310); o.w.show(); wait(50); let zap2 = |co: &str| zap(list![co, o.names().join(" "), luna_secure::ai::ai_list(&w.store.settings).into_iter().map(|x| x.0).collect::<Vec<_>>().join(" "), w.ai().picks().into_iter().map(|p| p.0).collect::<Vec<_>>().join(" ")]);
                let drag = |n: &str, to: i64| { let g = o.grip(n).unwrap(); let at = || g.mapTo(o.w, &QPoint::new_i_i(0, 0)).y(); mysz(&g, 'd', 15.0, 18.0, 1, 0); let from = at(); for i in 1..=12 { let y = from + (to - from) * i / 12 + 18; mysz(&g, 'm', 15.0, (y - at()) as f64, 1, 0); wait(12); } o.w.grab().save_s_s(&OUT.with(|x| x.borrow().join(format!("ciag_{n}.png"))).to_string_lossy(), "PNG"); mysz(&g, 'u', 15.0, 18.0, 1, 0); wait(260); };
                zap2("na początku"); drag("DeepSeek", 0); zap2("DeepSeek na górę"); drag("LunaAI", 400); zap2("LunaAI na dół"); for (n, k) in [("LunaAI", 0x0100_0013), ("DeepSeek", 0x0100_0015), ("ChatGPT", 0x0100_0013), ("ChatGPT", 0x0100_0013)] { testy::key(&o.grip(n).unwrap(), k, 0, ""); } wait(260); zap2("strzałki"); o.w.close(); o.w.deleteLater(); return;
            } if a(0) == "panel" { if w.ai().w.isVisible() != a(1).truthy() { w.toggle_assistant(); } return; } let Some(c) = w.ai().luna() else { return zap("brak panelu") }; let zgoda = || c.rows().iter().any(|r| luna_ui::get_attr::<bool>(r, "_zgoda").is_some());
            match &a(0).s()[..] { "pisz" => { c.edit.setPlainText(&a(1).s()); testy::key(&QWidget(c.edit.0), 0x0100_0004, 0, "\r"); } "klik" => { if !testy::press(&c.w, &a(1).s()) { zap(list!["BRAK PRZYCISKU", a(1)]); } }, "stop" => testy::key(&QWidget(c.edit.0), 0x0100_0000, 0, ""), "strona" => c.attach_page(), "obraz" => { let p = w.ui.address.grab(); c.set_image(Some(&p)); } "nowa" => c.clear(), "tekst" => zap(c.text()), "wybierz" => w.ai().select(&a(1).s()), "przewin" => { let b = c.scroll_bar(); b.setValue((b.maximum() as f64 * a(1).f()) as i64); } "menu" => mysz(&QWidget(w.ai().more_button().0), 'd', 18.0, 16.0, 1, 0), _ => {} }
            if s.at(-1).s() != "bez" { let t = Instant::now(); wait(30); pump(|| c.working() && !zgoda(), a(2).int().unwrap_or(9000) as u64); if a(0) != "stop" && t.elapsed().as_millis() > 8900 { zap("ZA DŁUGO"); } }
            fn napisy(o: &QWidget, l: &mut Vec<String>) {
                if !o.isVisible() { return; } if o.objectName() == "aitext" { if let Some(t) = luna_tabs::AiText::from_qt(o.0) { l.push(t.plain()); } return; } if o.inherits("QLabel") { let t = QLabel(o.0).text(); if !t.is_empty() { l.push(t); } return; } if o.inherits("QPushButton") { return l.push(format!("[{}]", QPushButton(o.0).text())); }
                fn uklad(y: &QLayout, l: &mut Vec<String>) { if y.is_null() { return; } for i in 0..y.count() { let it = y.itemAt(i); let w = it.widget(); if w.is_null() { uklad(&it.layout(), l); } else { napisy(&w, l); } } } uklad(&o.layout(), l);
            }
            zap(c.rows().iter().map(|r| { let mut l = vec![]; napisy(r, &mut l); V::from(bez(&l.join(" / "))) }).lst());
        }
        "obserwuj" => { let o = watcher();   // co, dane
            match &a(0).s()[..] { "wskaz" => if let Some(v) = w.web() { w.watch_pick(&v, Some((a(1).i(), a(2).i())), a(3).i()); }, "sprawdz" => for x in o.all() { o.check(x.id); }, "okno" => w.show_watched(), _ => {} }
            let l: List = o.all().iter().map(|x| V::from(list![x.id, &x.name[..], &x.place.sel[..], &x.place.alt[..], x.place.idx, x.hist.iter().map(|h| V::from(&h.1[..])).collect::<List>(), format!("fresh {} news {} lost {} fails {}", x.fresh, x.news, x.lost, x.fails)])).collect(); zap(list!["obserwuj", o.busy().unwrap_or(0), l]) }
        "rok" => { match &a(0).s()[..] { "dane" => { year_log().test_set(&a(1).d()); w.store.settings.set("days", a(2)); } "otworz" => { let p = a(1).int().map(|y| Period { year: y, month: a(2).i() }); let s = YearStory::open(&w.br(), p); ROK.with(|r| *r.borrow_mut() = s.map(|s| s.weak())); }
                "slajd" => if let Some(s) = ROK.with(|r| r.borrow().as_ref().and_then(|r| r.up())) { s.go(a(1).i() as usize, a(2).truthy()); if !a(2).truthy() { s.settle(); } }, "klik" => if let Some(s) = ROK.with(|r| r.borrow().as_ref().and_then(|r| r.up())) { for c in "du".chars() { if alive(s.w.0) { mysz(&s.w, c, a(1).f(), a(2).f(), 1, 0); } } }, "obrazy" => if let Some(s) = ROK.with(|r| r.borrow().as_ref().and_then(|r| r.up())) { let (a1, b1) = s.test_images(); let d = OUT.with(|o| o.borrow().clone()); a1.save_s_s(&d.join("slajd.png").to_string_lossy(), "PNG"); b1.save_s_s(&d.join("plakat.png").to_string_lossy(), "PNG"); }, "animacja" => if let Some(s) = ROK.with(|r| r.borrow().as_ref().and_then(|r| r.up())) { s.go(a(1).i() as usize, true); let mut l = vec![]; let t = Instant::now(); let mut k = 0; while t.elapsed().as_millis() < 2300 { let q = Instant::now(); let g = s.w.grab(); std::hint::black_box(&g); l.push(q.elapsed().as_secs_f64() * 1000.0); if [150, 450, 900, 1300].get(k).is_some_and(|m| t.elapsed().as_millis() > *m) { zapisz(&w.w, &format!("a{k}")); k += 1; } wait(5); } l.sort_by(f64::total_cmp); zap(list!["klatki", l.len() as i64, format!("mediana {:.1} ms", l[l.len() / 2]), format!("95% {:.1} ms", l[l.len() * 95 / 100]), format!("max {:.1} ms", l[l.len() - 1])]); }, "klawisz" => if let Some(s) = ROK.with(|r| r.borrow().as_ref().and_then(|r| r.up())) { testy::key(&s.w, a(1).i(), 0, ""); }, _ => {} }
            zap(list!["rok", ROK.with(|r| r.borrow().as_ref().and_then(|r| r.up())).map_or(-1, |s| s.slide() as i64), ROK.with(|r| r.borrow().as_ref().and_then(|r| r.up())).map_or(0, |s| s.count() as i64)]) }
        "tresc" => {   // co, dane
            match &a(0).s()[..] { "dodaj" => luna_secure::recall::reads().add(&a(1).s(), &a(2).s(), &a(3).s(), now() as i64 - a(4).i()), "zapisz" => luna_secure::recall::reads().save(), _ => {} } wait(s.at(-1).int().unwrap_or(300) as u64);
            if let Some(p) = w.slot.get().filter(|p| p.w.isVisible()) { zapisz(&p.w, "lista"); zap((0..p.list.count()).map(|i| V::from(p.list.item(i).text())).collect::<List>()); } zap(list!["tresc", w.test_reads()]);
        }
        "kawalek" => {   // co, dane
            match &a(0).s()[..] {
                "wskaz" => { if let Some(v) = w.web() { luna_page::clip_pick(&v, a(1).i(), a(2).i()); } } "klik" => { if let Some(v) = w.web() { let f = v.w.focusProxy(); mysz(&f, 'm', a(1).f(), a(2).f(), 0, 0); wait(120); mysz(&f, 'd', a(1).f(), a(2).f(), 1, 0); mysz(&f, 'u', a(1).f(), a(2).f(), 1, 0); } }
                "odswiez" => for c in luna_page::clips().all() { luna_page::clips().check(c.id); }, "menu" => w.test_clip_menu(a(1).i() as usize), "zmien" => { let l = luna_page::clips().all(); if let Some(c) = l.get(a(1).i() as usize) { luna_page::clips().edit(c.id, |c| { c.at -= a(2).i(); }); } } _ => {}
            }
            wait(s.at(-1).int().unwrap_or(500) as u64); let p = QApplication::activePopupWidget(); if !p.is_null() { zapisz(&p, "menu"); p.close(); } zap(w.test_clips());
        }
        "zgoda" => { match &a(0).s()[..] { "okienko" => testy::press(&w.ui.address, "Odmówiono"), "pytaj" => { w.consent_ask(); true } "strona" => { w.set_consent_on(&a(1).s(), a(2).truthy()); true } _ => true }; wait(s.at(-1).int().unwrap_or(500) as u64); let p = QApplication::activePopupWidget(); if !p.is_null() { zapisz(&p, "popup"); if a(0) == "okienko" { p.close(); } } zap(list!["zgoda", w.test_consent(), w.web().map(|v| v.w.title()).unwrap_or_default(), w.store.settings.get("consent_off")]) }
        "kurtyna" => {   // co, dane
            match &a(0).s()[..] { "przelacz" => w.toggle_curtain(), "strona" => if let Some(v) = w.web() { luna_app::curtain::test_from_page(&v); }, "klik" => if let Some(v) = w.web() { let p = v.w.focusProxy(); for c in "mdu".chars() { mysz(&p, c, a(1).f(), a(2).f(), (c != 'm') as i64, 0); } }
                "okienko" => { let t = a(1).s(); single_shot(1500, move || { unsafe extern "C" { fn l_modal() -> P; } let d = QWidget(unsafe { l_modal() }); if d.is_null() { zap("BRAK OKIENKA"); } else { zapisz(&d, "okienko"); if !testy::press(&d, &t) { zap("BRAK PRZYCISKU"); } } }); } "menu" => { let m = w.ui.curtain.menu(); m.popup(&w.ui.curtain.mapToGlobal(&QPoint::new_i_i(0, 30))); wait(200); zapisz(&QWidget(m.0), "menu"); m.close(); } _ => {} }
            wait(s.at(-1).int().unwrap_or(500) as u64); let c = luna_app::curtain::test_curtain(); zap(list!["kurtyna", c.map_or(-1, |c| c.0 as i64), c.is_some_and(|c| c.1), w.ui.curtain.text(), w.ui.curtain.isVisible(), w.tabs().iter().map(|t| V::from(w.ui.bar.w.isTabVisible(w.nr(t)))).collect::<List>(), w.web().map(|v| v.w.title()).unwrap_or_default(), w.ai().w.isVisible()]) }
        "noc" => { let n = NOC.with(|r| r.borrow().as_ref().and_then(|r: &luna_core::W<luna_dialogs::YourNight>| r.up()));   // Twoja noc: co, dane
            match (&a(0).s()[..], &n) { ("otworz", _) => { let x = luna_dialogs::YourNight::open(&w.br(), a(1).str().and_then(luna_dialogs::read_day)); NOC.with(|r| *r.borrow_mut() = Some(x.weak())); } ("data", Some(n)) => n.test_ask(&a(1).s()), ("plakat", Some(n)) => n.test_poster(), ("klik", Some(n)) => { if !testy::press(&n.w, &a(1).s()) { zap(list!["BRAK PRZYCISKU", a(1)]); } } ("obraz", _) => { luna_dialogs::night_poster(luna_dialogs::read_day(&a(1).s()).unwrap()).save_s_s(&OUT.with(|x| x.borrow().join("plakat_nocy.png")).to_string_lossy(), "PNG"); } _ => {} }
            wait(s.at(-1).int().unwrap_or(1100) as u64); zap(list!["noc", n.filter(|n| alive(n.w.0)).map_or(-1, |n| n.stage()), w.store.settings.get("moon"), w.store.settings.get("moon_phase"), w.store.settings.get("moon_night")]) }
        "polka" => { let s = w.shelf();   // co, dane
            match &a(0).s()[..] { "przelacz" => w.toggle_shelf(), "tekst" => w.shelf_text(&a(1).s()), "link" => w.shelf_link(&url(&a(1).s()), &a(2).s()), "obraz" => { let f = w.web().map(|v| v.url()).unwrap_or_default(); w.shelf_image(&url(&a(1).s()), &f, "Obraz"); }
                "nad_strona" => luna_app::shelf::test_drag(&w.ui.stack, &json_dumps(&a(1), None), false), "upusc" => if let Some(s) = &s { luna_app::shelf::test_drag(&s.w, &json_dumps(&a(1), None), true); }, "mysz" => if let Some(s) = &s { for c in a(1).s().chars() { mysz(&s.w, c, a(2).f(), a(3).f(), a(4).int().unwrap_or(1), a(5).int().unwrap_or(0)); } }, _ => {} }
            let l: List = luna_app::shelf::test_list().into_iter().map(|x| V::from(list![x.0, x.1, x.2, x.3])).collect(); if a(0) == "nic" && let Some(s) = &s { zap(list!["polka-stan", luna_app::shelf::test_state(s)]); } zap(list!["polka", s.is_some_and(|s| s.w.isVisible()), l]) }
        "blokada" => { let l = luna_lock(); let way = |s: &str| match s { "moon" => luna_secure::lock::Way::Moon, "code" => luna_secure::lock::Way::Code, _ => luna_secure::lock::Way::Pin };   // co, sposób, sekret
            match &a(0).s()[..] { "ustaw" => { l.set_secret(way(&a(1).s()), &a(2).s()); l.set_on(true); lock_refresh(); } "hello" => { *luna_base::hello::TEST.lock().unwrap() = Some(match &a(1).s()[..] { "tak" => luna_base::Hello::Ok, "nie" => luna_base::Hello::No, _ => luna_base::Hello::Missing }); l.set_hello(true); }
                "zablokuj" => { zap(lock_luna(a(1).truthy())); } "start" => lock_at_start(), "po" => { l.set_after(a(1).i()); lock_refresh(); } "przerwa" => test_lock_idle(a(1).i()), "wpisz" => if let Some(f) = test_lock_face() { for c in a(1).s().chars() { testy::key(&f.w, c.to_ascii_uppercase() as i64, 0, &c.to_string()); } }, "klawisz" => testy::key(&w.w, a(1).i(), a(3).i(), &a(2).s()), "mysz" => if let Some(f) = test_lock_face() { for c in "du".chars() { mysz(&f.w, c, a(1).f(), a(2).f(), 1, 0); } }, _ => {} }
            zap(list!["blokada", luna_base::screen_locked(), l.on(), l.tries_left()]) }
        "pisz" => {   // tekst litera po literze do paska adresu; „<” Backspace, „v”/„^” strzałki, „!” Enter, „~” Esc, „x” Shift+Delete – tylko w drugim polu
            let e = QLineEdit(w.ui.address.0); e.setFocus(); if a(2).truthy() { e.selectAll(); } for c in a(0).s().chars() { luna_home::testy::key(&QWidget(e.0), c.to_uppercase().next().unwrap() as i64, 0, &c.to_string()); }
            for c in a(1).s().chars() { let (k, m) = match c { '<' => (0x0100_0003, 0), 'v' => (0x0100_0015, 0), '^' => (0x0100_0013, 0), '!' => (0x0100_0004, 0), 'x' => (0x0100_0007, 0x0200_0000), _ => (0x0100_0000, 0) }; luna_home::testy::key(&QWidget(e.0), k, m, ""); }
            zap(list!["pisz", e.text(), e.selectedText()]); if a(3).truthy() { wait(a(3).i() as u64); }
            if let Some(p) = w.slot.get().filter(|p| p.w.isVisible()) { zap((0..p.list.count()).map(|i| V::from(p.list.item(i).text())).collect::<List>()); p.w.grab().save_s_s(&format!("{}/lista_{:02}.png", std::env::args().nth(2).unwrap(), LISTA.fetch_add(1, std::sync::atomic::Ordering::Relaxed)), "PNG"); } }
        "skroty" => zap(testy::shortcuts(&w.w).split('\n').collect::<Vec<_>>().into_iter().map(|x| x.to_owned()).lst()), "formularz" => { if let Some(v) = w.web() { let d = a(0).d(); d.set("origin", v.url().splitn(4, '/').take(3).collect::<Vec<_>>().join("/")); TabBrowser::on_form(&w, &v, &d); } } "jsw" => { if let Some(v) = w.web() { v.page.w.runJavaScript_s_cb(&a(0).s(), |r| zap(V::from(r))); wait(400); } } "js" => { if let Some(v) = w.web() { v.page.w.runJavaScript_s_cb(&a(0).s(), |_| {}); } } "czekaj" => wait(a(0).i() as u64), "paleta_lista" => zap(w.palette_commands().iter().map(|e| list![bez(&e.1), bez(&e.2)]).lst()), k => panic!("nieznany krok {k}"),
    }
}
fn wycieki(n: i64) {   // przestrzeń na rozgrzewkę: pierwsze okna tworzą rzeczy wspólne (dźwięki, czcionki)
    let main = luna_app::start::open_main(); wait(1500); let mut l = vec![];
    for i in 0..n {
        let b = main.new_window(i % 2 == 1); wait(250); b.new_tab(NewTab { activate: true, ..Default::default() }); b.toggle_assistant(); b.toggle_webapps(); b.palette(); wait(60); testy::emit(&b.ui.burger_m, c"aboutToShow", None); let k = b.weak(); drop(b); if let Some(b) = k.up() { b.w.close(); } wait(350); testy::flush(); wait(50); println!("okno {i}: żyje {} okien {} widżetów {}", k.up().is_some(), windows().len(), testy::widgets()); l.push(testy::widgets());
    }
    let half = l.len() / 2; println!("WYCIEKI: {}", if l[half..].iter().all(|x| *x == l[half]) { "brak" } else { "SĄ" }); main.w.close(); wait(500);
}
fn go() {
    let a: Vec<String> = std::env::args().collect(); assert!(paths().base_home.to_string_lossy().contains("Temp"), "tylko tymczasowy katalog domowy"); assert!(std::env::var("USERNAME").is_ok_and(|u| u.starts_with("test")), "USERNAME=test… – osobny kanał, nie ten z otwartej Luny");
    ab::register_schemes(); let app = app_new(&a[..1]); if std::env::var("LUNA_SIEC").is_err() { testy::setup(9); } let _l = match acquire_profile(&[], "") { Acquired::Locked(l) => l, _ => panic!("profil zajęty") };
    install_crash_log(); migrate_old_data(); load_local_fonts(); QCoreApplication::setApplicationName("Luna"); QGuiApplication::setWindowIcon(&app_icon()); luna_app::hooks::install(); app.setStyleSheet(&full_style());
    if a[1] == "agent" { return agent::start(&json_loads(&std::fs::read_to_string(&a[2]).unwrap()).unwrap()); }
    if a[1] == "wycieki" { return wycieki(a[2].parse().unwrap_or(8)); }
    OUT.with(|o| *o.borrow_mut() = PathBuf::from(&a[2])); let _ = std::fs::create_dir_all(&a[2]); PORT.with(|p| *p.borrow_mut() = a[3].clone()); let d = json_loads(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    drop(luna_app::start::open_main()); let list: luna_base::Windows = Rc::new(|| windows().into_iter().map(|b| Rc::new(b) as Rc<dyn LunaWindow>).collect()); let _srv = listen_for_instances(&app, list);
    let mut log = std::fs::File::create(Path::new(&a[2]).join("stan.txt")).unwrap(); let z = QTimer::new(); let ost = Cell::new((std::ptr::null_mut(), 0)); z.on_timeout(move || pilnuj(&ost)); z.start_i(25); listy_gotowe(); gotowe(1500); let czas = Instant::now();
    for s in std::iter::once(V::from(list!["start"])).chain(d.get("kroki").l().iter()) {
        let s = s.l(); let o = s.at(-1); let o = if o.get("odp") == V::Null { V::Null } else { o }; let s: List = if o == V::Null { s } else { s.iter().take(s.len() - 1).collect() }; ODP.with(|x| *x.borrow_mut() = o.get("odp").l().iter().map(|x| x.l()).collect());
        if s.at(0).s() != "start" { krok(&s); } if okna().is_empty() && windows().is_empty() { break; } gotowe(o.get("ms").int().or(d.get("ms").int()).unwrap_or(450) as u64); spokoj();
        let n = list![NR.with(|n| n.get())]; for x in s.iter() { n.push(x); } let _ = writeln!(log, "{}\n{}", json_dumps(&n.into(), None), stan()); if !o.get("bez_obrazu").truthy() && NR.with(|n| n.get()) % d.get("co_ile").int().unwrap_or(1) == 0 { zapisz(&w().w, "okno"); } NR.with(|n| n.set(n.get() + 1));
    }
    println!("kroków {}, czas {} s", NR.with(|n| n.get()), czas.elapsed().as_secs()); z.stop(); if d.get("koniec") == "awaria" { w().store.save_settings(); wait(300); std::process::exit(0); }
    for b in okna().iter().filter(|b| !b.primary) { b.w.close(); } for b in okna() { b.w.close(); } wait(800); println!("koniec");
}
fn main() {
    let ab: Vec<String> = std::env::args().collect(); if ab.get(1).is_some_and(|x| x == "--luna-adblock-compile") { std::process::exit(luna_adblock::compiler::main(&ab[2..])) } /* podproces kompilatora list, jak w start.rs */ prepare_process(); let r = std::panic::catch_unwind(go); luna_app::start::cleanup(); exit_process(r.is_err() as i32) }
