#![allow(non_snake_case)]
//! Wykonuje kroki z dane.json – to samo co tests/okna.py na oryginale; całość uruchamia tests/porownaj.sh.
//!     okna DANE.json KATALOG_WYNIKÓW [ciągi…]     (USERPROFILE, HOME, LOCALAPPDATA i APPDATA → katalog tymczasowy)
use luna_adblock::AdBlock;
use luna_base::*;
use luna_core::{qt::*, *};
use luna_dialogs::*;
use luna_secure::{Bookmarks, Vault, backup_decrypt, set_vault, vault};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, ffi::CString, path::PathBuf, rc::Rc, time::{Duration, Instant}};

unsafe extern "C" {
    fn d_key(_: P, _: i32, _: i32, _: *const u8, _: usize); fn d_mouse(_: P, _: i32, _: i32, _: i32, _: i32, _: i32); fn d_visual_rect(_: P, _: P, _: *mut i32); fn d_dump(_: P) -> P; fn d_pick(_: P, _: *const i8, _: *const u8, _: usize, _: i32) -> P;
    fn d_reveal(_: P); fn d_scroll(_: P, _: f64) -> i32; fn d_opacity(_: P) -> f64; fn d_flush(); fn d_kids(_: P) -> i32; fn d_modal() -> P; fn d_describe(_: P) -> P; fn d_answer(_: P, _: i32, _: *const u8, _: usize); fn d_clip_has(_: *const u8, _: usize) -> i32; fn d_context(_: P, _: i32, _: i32); fn d_setup(_: i32); fn d_icon_buttons(_: P) -> bool; fn d_no_hover(_: P); fn d_scroll_to(_: P, _: P); fn d_tree_select(_: P, _: i32);
}
thread_local! { static LOG: List = List::new(); static OUT: RefCell<PathBuf> = RefCell::default(); static T: RefCell<Option<Test>> = const { RefCell::new(None) }; static PROC: Cell<i64> = const { Cell::new(0) }; }
fn log(l: List) { LOG.with(|x| x.push(l)); }
fn pump() { for _ in 0..4 { QCoreApplication::processEvents(); } }
fn wait(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
fn home() -> String { std::env::var("USERPROFILE").or(std::env::var("HOME")).unwrap_or_default().replace('\\', "/") }
fn dom(s: &str) -> String { s.replace("{D}", &home()) }
fn save(n: &str, p: &QPixmap) { let f = OUT.with(|o| o.borrow().join(format!("{n}.png"))); if !p.save_s_s(&f.to_string_lossy(), "PNG") { println!("nie zapisano {n}"); } }
fn plain(c: &str) -> QIcon { let pm = QPixmap::new_i_i(64, 64); pm.fill_Color(&col(c)); QIcon::new_Pixmap(&pm) }
fn dump(w: &QWidget) -> V { V::parse(&take_str(unsafe { d_dump(w.0) })).unwrap() }
fn pick(w: &QWidget, k: &str, t: &str, n: i64) -> QWidget { let k = CString::new(k).unwrap(); QWidget(unsafe { d_pick(w.0, k.as_ptr().cast(), t.as_ptr(), t.len(), n as i32) }) }

struct Okno { n: i64, w: QWidget, store: Store, notice: NoticeBar, karty: RefCell<Vec<(QWidget, Dict)>>, nr: Cell<usize>, ws: RefCell<String> }
impl Okno { fn nk(&self, t: &QWidget) -> usize { self.karty.borrow().iter().position(|k| k.0.0 == t.0).unwrap() } fn d(&self, t: &QWidget) -> Dict { self.karty.borrow()[self.nk(t)].1.clone() } }
impl DialogBrowser for Okno {
    fn window(&self) -> QWidget { self.w }
    fn store(&self) -> Store { self.store.clone() }
    fn primary(&self) -> bool { self.n == 0 }
    fn notice(&self) -> NoticeBar { self.notice.clone() }
    fn open_url_new_tab(&self, u: &str) { log(list!["open_url_new_tab", u]) }
    fn go(&self, u: &str) { log(list!["go", u]) }
    fn open_settings(&self, p: &str) { log(list!["open_settings", p]) }
    fn show_welcome(&self) { log(list!["show_welcome"]) }
    fn session_data(&self) -> V { dict! {"tabs" => list![1, "ż"]}.into() }
    fn quit_all(&self) { log(list!["quit_all"]) }
    fn repaint_background(&self) { log(list!["tło", self.n]); log(list!["panele", self.n]) }
    fn repaint_panels(&self) { log(list!["panele", self.n]) }
    fn refresh_tab_frames(&self) { log(list!["ramki"]) }
    fn set_compact(&self, on: bool) { log(list!["set_compact", on]) }
    fn set_dark_except(&self, d: &str, on: bool) { log(list!["set_dark_except", d, on]) }
    fn shield_allow(&self, d: &str, on: bool) { log(list!["shield_allow", d, on]) }
    fn build_picks(&self) { log(list!["build_picks"]) }
    fn tabs(&self) -> Vec<QWidget> { self.karty.borrow().iter().map(|k| k.0).collect() }
    fn cur(&self) -> QWidget { self.karty.borrow().get(self.nr.get()).map_or(QWidget::null(), |k| k.0) }
    fn tab_info(&self, t: &QWidget) -> TabInfo {
        let d = self.d(t); let (g, b) = (|k: &str| d.get(k).s(), |k: &str| d.get(k).truthy());
        TabInfo { title: g("title"), url: d.get("url").str().map(|u| QUrl::new_s(u).toString()), icon: d.get("icon").str().map(plain), asleep: b("asleep"), pending: b("pending"), split: b("split"), audible: b("audible"), ws: g("ws"), container: g("container"), pids: d.get("pids").l().iter().map(|p| p.i()).collect() }
    }
    fn activate(&self, t: &QWidget) { self.nr.set(self.nk(t)); log(list!["activate", self.n, self.nr.get()]) }
    fn sleep_now(&self, t: &QWidget) { self.d(t).set("asleep", true); log(list!["sleep", self.n, self.nk(t)]) }
    fn close_tab(&self, t: &QWidget) { let i = self.nk(t); log(list!["close", self.n, i]); self.karty.borrow_mut().remove(i); t.setParent(Nil); t.deleteLater() }
    fn reopen_in(&self, t: &QWidget, c: &str) { self.d(t).set("container", c); log(list!["reopen", self.n, self.nk(t), c]) }
    fn tabs_changed(&self) { log(list!["tabs_changed"]) }
    fn ws(&self) -> String { self.ws.borrow().clone() }
    fn workspaces(&self) -> Vec<String> { let w = self.store.settings.get("workspaces"); if w.is_null() { vec!["Główna".into()] } else { w.l().strs() } }
    fn switch_ws(&self, w: &str) { *self.ws.borrow_mut() = w.into(); log(list!["ws", w]) }
    fn new_ws(&self) { if !self.store.settings.has("workspaces") { self.store.settings.set("workspaces", list!["Główna"]); } self.store.settings.sublist("workspaces").push("Nowa"); log(list!["new_ws"]) }
    fn rename_ws(&self) { log(list!["rename_ws"]) }
    fn delete_ws(&self) { log(list!["delete_ws"]) }
    fn containers(&self) -> List { self.store.settings.sublist("containers") }
    fn new_container(&self) { self.containers().push(dict! {"id" => "n", "name" => "Nowy", "color" => "#88ff88"}); log(list!["new_container"]) }
}
struct Prof { n: &'static str, per: List }
impl WebProfile for Prof {
    fn permissions(&self) -> Vec<Permission> {
        self.per.iter().filter(|p| !p.at(2).is_null()).map(|p| { let (l, h) = (self.per.clone(), p.at(0).s()); Permission { host: h.clone(), name: txt::PERM_TEXT().get(&p.at(1).s()).s(), granted: p.at(2).truthy(), reset: Rc::new(move || { l.retain(|x| x.at(0) != *h); log(list!["reset", &h[..]]) }) } }).collect()
    }
    fn delete_cookies(&self) { log(list!["ciasteczka", self.n]) }
    fn clear_cache(&self) { log(list!["cache", self.n]) }
    fn clear_visited(&self) { log(list!["odwiedzone", self.n]) }
}
#[derive(Default)] struct Dl { l: RefCell<List>, ch: Signal<()> }
fn dfolder() -> String { home().replace('/', "\\") + "\\Downloads" }
impl Downloads for Dl {
    fn folder(&self) -> String { dfolder() }
    fn items(&self) -> Vec<DownloadInfo> { self.l.borrow().iter().map(|x| DownloadInfo { name: x.at(0).s(), path: format!("{}\\{}", dfolder().replace('/', "\\"), x.at(0).s()), state: x.at(1).i(), total: x.at(2).i(), received: x.at(3).i(), ..DownloadInfo::default() }).collect() }
    fn cancel(&self, i: usize) { log(list!["anuluj", self.l.borrow().at(i as i64).at(0)]) }
    fn changed(&self) -> &Signal<()> { &self.ch }
}
struct AbStore(Store);
impl luna_adblock::Store for AbStore { fn settings(&self) -> Dict { self.0.settings.clone() } fn feature(&self, n: &str) -> bool { self.0.feature(n) } fn save_soon(&self) { self.0.save_soon() } }

#[derive(Clone)]
struct Test { dane: V, b: [Rc<Okno>; 2], store: Store, sh: AdBlock, va: Rc<Vault>, dl: Rc<Dl>, per: List, cfg: Rc<RefCell<Dict>>, hl: Rc<RefCell<(Dict, List)>>, http: Rc<RefCell<String>>, cel: Rc<RefCell<Vec<QWidget>>>, tour: Rc<RefCell<Option<LunaTour>>>, sett: Rc<RefCell<Option<SettingsDialog>>>, odp: Rc<RefCell<Vec<V>>>, generacja: Rc<Cell<u64>>, stare: Rc<RefCell<Vec<(String, String)>>> }
fn t() -> Test { T.with(|x| x.borrow().clone().unwrap()) }
fn klik(w: &QWidget, x: i64, y: i64, typ: i32, m: &str) { unsafe { d_mouse(w.0, typ, x as i32, y as i32, 1, if m == "ctrl" { 0x04000000 } else { 0 }) } }
fn opis(w: &QWidget) -> String { take_str(unsafe { d_describe(w.0) }) }
fn odpowiedz(w: &QWidget, ok: bool, s: &str) { if opis(w).starts_with("okno|") { QDialog(w.0).reject(); } else { unsafe { d_answer(w.0, ok as i32, s.as_ptr(), s.len()) } } }
fn pliki() -> V {
    let r = Dict::new(); let mut v: Vec<_> = std::fs::read_dir(home()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with(".luna") && n.ends_with(".json") && n[5..n.len() - 5].chars().all(|c| c.is_alphanumeric() || c == '_')).collect(); v.sort();
    for n in v { r.set(&n, std::fs::read_to_string(format!("{}/{n}", home())).unwrap()); } let s = Vault::new(); r.set("sejf", if std::path::Path::new(&format!("{}/.luna_hasla.bin", home())).exists() { V::from(s.data()) } else { V::Null }); r.into()
}
impl Test {
    fn cel(&self) -> QWidget { self.cel.borrow().last().copied().unwrap_or(QWidget::null()) }
    fn czekaj_na_okno(&self, g: u64) {
        let me = self.clone(); single_shot(15, move || {
            if g != me.generacja.get() { return; } let d = QWidget(unsafe { d_modal() }); if d.0.is_null() || me.cel.borrow().iter().any(|c| c.0 == d.0) { return me.czekaj_na_okno(g); }
            log(list!["okienko", opis(&d)]); let a = { let mut o = me.odp.borrow_mut(); (!o.is_empty()).then(|| o.remove(0)) }; me.czekaj_na_okno(g);
            match a {
                None => { log(list!["bez odpowiedzi"]); odpowiedz(&d, false, ""); }
                Some(a) if a.at(0).list().is_some() => { me.cel.borrow_mut().push(d); log(list!["ui", dump(&d)]); for s in a.l().iter() { me.krok(&s, true); } me.cel.borrow_mut().pop(); if alive(d.0) && d.isVisible() { log(list!["nadal otwarte"]); QDialog(d.0).reject(); } }
                Some(a) => odpowiedz(&d, a.at(0) != *"nie", &dom(&a.at(1).s())),
            }
        });
    }
    fn z_oknami(&self, l: Vec<V>, w_oknie: bool, f: impl FnOnce()) {
        let g = || { self.generacja.set(self.generacja.get() + 1); self.generacja.get() }; let stare = self.odp.replace(l); self.czekaj_na_okno(g()); f(); pump();
        let n = self.odp.replace(stare).len(); if n > 0 { log(list!["nieużyte odpowiedzi", n]); } let n = g(); if w_oknie { self.czekaj_na_okno(n); }
    }
    fn zamknij(&self) { let d = self.cel.borrow_mut().pop(); if let Some(d) = d && alive(d.0) { if d.isVisible() { QDialog(d.0).done(0); } d.deleteLater(); pump(); } *self.tour.borrow_mut() = None; *self.sett.borrow_mut() = None; }
    fn otworz(&self, n: &str) {
        self.zamknij(); let b: Br = self.b[0].clone(); let news = |s: &str| luna_dialogs::parse_changes(s);
        let w: QWidget = *match n {
            "settings" => { let d = SettingsDialog::new(&b); d.search.setProperty("nowe", &json!(true)); *self.sett.borrow_mut() = Some(d.clone()); d.w } "backup" => BackupDialog::new(&b).w, "bookmarks" => BookmarksDialog::new(&b).w, "import" => ImportDialog::new(&b).w, "history" => HistoryDialog::new(&b).w, "report" => PrivacyReportDialog::new(&b).w, "downloads" => DownloadsDialog::new(&b).w, "tasks" => TaskManager::new(&b).w, "clear" => ClearDataDialog::new(&b).w, "keychain" => KeychainDialog::new(b.window()).w,
            "news" => WhatsNewDialog::new(&b, &news(&self.dane.get("news").s()), "Wersja z 2 stycznia").w, "news0" => WhatsNewDialog::new(&b, &[], "").w, "wizard" => WelcomeWizard::new(&b).w, "tour" => { let t = LunaTour::new(&b); *self.tour.borrow_mut() = Some(t.clone()); t.w } _ => panic!("{n}") };
        self.cel.borrow_mut().push(w); w.show(); w.activateWindow(); pump();
    }
    fn reset(&self, i: i64) {
        self.zamknij(); let c = self.dane.get("cfg").at(i).deep().d(); set_frozen_data(false); let st = &self.store; *self.cfg.borrow_mut() = c.clone(); let g = |k: &str| c.get(k);
        let s = g("settings").d(); st.settings.clear(); st.settings.update(&s); st.set_items(g("items").l()); st.set_recent(g("recent").l()); st.set_history(g("history").l()); set_current_engine(&s.get("engine").s_or("Brave")); set_glass_alpha(if s.has("glass") { s.get("glass").i() } else { 168 });
        Bookmarks::set_items(g("bookmarks").l()); self.va.replace_data(&g("vault").d()); *self.hl.borrow_mut() = (g("highlights").d(), g("readlater").l()); self.per.retain(|_| false); for p in g("perms").l().iter() { self.per.push(p); } *self.dl.l.borrow_mut() = g("dl").l();
        self.sh.total.set(s.get("shield_total").i()); *self.sh.by_domain.borrow_mut() = g("dom").d().items().into_iter().map(|(k, v)| (k.to_string(), v.d().items().into_iter().map(|(a, b)| (a.to_string(), b.i())).collect())).collect(); self.sh.reload(true);
        dialog_hooks(|h| { h.test.battery.set(Some(g("battery").truthy())); h.test.default_browser.set(Some(g("default").truthy())); });
        for (b, k) in self.b.iter().zip(["tabs", "tabs2"]) { for (w, _) in b.karty.take() { w.setParent(Nil); w.deleteLater(); } *b.karty.borrow_mut() = g(k).l().iter().map(|d| (QWidget::new_Widget(b.w), d.d())).collect(); b.nr.set(if b.n == 0 { g("cur").i() as usize } else { 0 }); *b.ws.borrow_mut() = "Główna".into(); b.notice.w.hide(); }
        st.save_settings(); st.save(true); Bookmarks::save(); self.va.save(); txt::SECRET_CLIP().l().set(0, ""); QGuiApplication::clipboard().setText("poprzednio"); pump(); LOG.with(|l| l.retain(|_| false));
    }
    fn krok(&self, s: &V, w_oknie: bool) {
        let a = |i: i64| s.at(i + 1); let n = |i: i64| a(i).s(); let w = self.cel(); let k = s.at(0).s();
        if ["row", "dbl", "type", "set", "combo", "slider", "ctx"].contains(&&k[..]) { unsafe { d_scroll(w.0, 0.0); } }   // numeracja elementów zawsze od góry strony
        match k.as_str() {
            "reset" => self.reset(a(0).i()), "open" => self.otworz(&n(0)), "close" => self.zamknij(), "page" => { let d = self.sett.borrow().clone().unwrap(); d.show_page(&n(0)); pump(); }
            "size" => { w.resize_i_i(a(0).i(), a(1).i()); pump(); } "shot" => { if unsafe { d_icon_buttons(w.0) } { wait(300); } unsafe { d_no_hover(w.0) }; save(&n(0), &w.grab()); }, "scroll" => { unsafe { d_scroll(w.0, a(0).f()); } pump(); }
            "click" | "los" => {
                let c = if k == "click" { pick(&w, &n(0), &n(1), a(2).i()) } else {
                    let omit = a(2).l().strs(); let v: Vec<V> = dump(&w).at(3).l().iter().enumerate().filter(|(_, e)| e.at(0) == *n(0)).map(|x| x.1).enumerate().filter(|(_, e)| !omit.contains(&e.at(2).s()) && !omit.contains(&e.at(3).s()) && !(omit.iter().any(|o| o == "CLOSE") && [1, 2, 3].iter().all(|i| e.at(*i).s().is_empty()))).map(|(i, e)| V::from(list![i as i64, e.at(3)])).collect();
                    let e = &v[a(1).i() as usize % v.len()]; let c = pick(&w, &n(0), "", e.at(0).i()); log(list!["los", QAbstractButton(c.0).text(), e.at(1)]); c
                };
                if c.0.is_null() { log(list!["brak", n(1)]); } else { assert!(!QAbstractButton(c.0).text().contains("domyślną")); unsafe { d_reveal(c.0); } let y = c.height().div_euclid(2); self.z_oknami(if k == "click" { a(3).l().to_vec() } else { vec![] }, w_oknie, || klik(&c, 10, y, 1, "")); }
            }
            "type" => { let c = pick(&w, &n(0), "", a(1).i()); c.setFocus(); if n(0) == "E" { QLineEdit(c.0).insert(&n(2)); } else { let e = QPlainTextEdit(c.0); e.setPlainText(&(n(2) + &e.toPlainText())); } pump(); }
            "set" => { let c = QLineEdit(pick(&w, &n(0), "", a(1).i()).0); c.setFocus(); c.setText(&n(2)); pump(); }
            "combo" => { let c = pick(&w, "C", "", a(0).i()); if !c.0.is_null() { QComboBox(c.0).setCurrentIndex(a(1).i()); pump(); } } "slider" => { let c = pick(&w, "S", "", a(0).i()); if !c.0.is_null() { QSlider(c.0).setValue(a(1).i()); pump(); } }
            "row" | "dbl" => {
                let l = QListWidget(pick(&w, "W", "", a(0).i()).0); let it = l.item(a(1).i()); if !it.is_null() { unsafe { d_scroll_to(l.0, it.0) }; } unsafe { d_reveal(l.0); } pump(); if it.is_null() { log(list!["brak wiersza"]); return; }
                let (x, y) = srodek(&l, &it); let v = l.viewport(); self.z_oknami(vec![], w_oknie, || klik(&v, x, y, if k == "row" { 1 } else { 2 }, &n(2)));
            }
            "trow" => { unsafe { d_tree_select(pick(&w, "T", "", a(0).i()).0, a(1).i() as i32) }; pump(); }
            "ctx" => { let l = QListWidget(pick(&w, "W", "", a(0).i()).0); let it = l.item(a(1).i()); unsafe { d_scroll_to(l.0, it.0) }; pump(); let (x, y) = srodek(&l, &it); self.z_oknami(a(2).l().to_vec(), w_oknie, || unsafe { d_context(l.0, x as i32, y as i32) }); }
            "key" => {
                let c = match n(0).as_str() { "Right" => 0x01000014, "Left" => 0x01000012, "Escape" => 0x01000000, "Tab" => 0x01000001, "Return" => 0x01000004, "Delete" => 0x01000007, "F" => 0x46, x => panic!("{x}") };
                let x = n(1); self.z_oknami(vec![], w_oknie, || unsafe { d_key(w.0, c, if n(2) == "ctrl" { 0x04000000 } else { 0 }, x.as_ptr(), x.len()) });
            }
            "wait" => wait(a(0).i() as u64), "prog" => { let t = self.tour.borrow().clone().unwrap(); t.set_progress(a(0).f()); pump(); }
            "anim_on" => self.store.settings.sub("features").set("animations", true), "anim" => { let r = self.tour.borrow().as_ref().map(|t| t.stan_animacji()); log(list!["trwa", r.map(|r| r.0), r.map(|r| r.1)]); }
            "http" => *self.http.borrow_mut() = n(0), "dl" => { *self.dl.l.borrow_mut() = a(0).l(); self.dl.ch.emit(()); pump(); } "sig" => { self.sh.status_changed.emit(()); pump(); }
            "clip" => log(list!["schowek", QGuiApplication::clipboard().text(), txt::SECRET_CLIP().at(0)]), "exists" => log(list!["istnieje", std::path::Path::new(&format!("{}/{}", home(), n(0))).exists()]),
            "dec" => { let d = backup_decrypt(&std::fs::read(format!("{}/{}", home(), n(0))).unwrap(), &n(1)).unwrap().d(); d.set("created", d.get("created").s().len()); log(list!["kopia", d]); }
            "read" => log(list!["plik", std::fs::read_to_string(format!("{}/{}", home(), n(0))).unwrap().replace("\r\n", "\n")]),
            "notice" => { let c = pick(&self.b[0].w, "B", &n(0), 0); if c.0.is_null() { log(list!["brak"]); } else { QAbstractButton(c.0).click(); } }
            "files" => log(list!["pliki", pliki()]), "flush" => { wait(700); log(list!["pliki", pliki()]); }
            "szukaj" => { let d = self.sett.borrow().clone().unwrap(); d.search.setFocus(); d.search.setText(&n(0)); wait(a(1).i().max(50) as u64); log(list!["wyniki", (0..d.found.count()).map(|i| d.found.item(i).text()).collect::<Vec<_>>(), d.stack.count()]); }
            "ruch" => self.ruch(),
            "icons" => for (i, n) in ["", "Praca", "żona", "ß", "日"].into_iter().enumerate() { save(&format!("profil_{i}"), &profile_icon(n).pixmap_i_i(64, 64)); },
            _ => panic!("{k}"),
        }
    }
    /// Animacje okien: przebieg, szybkie zamykanie, okna w oknach, sprzątanie po sobie.
    fn ruch(&self) {
        let b: Br = self.b[0].clone(); b.window().show(); pump(); let vis = || QApplication::topLevelWidgets().into_iter().filter(|w| w.isVisible()).count(); let base = vis();
        let feat = |a: bool, o: bool| { let f = self.store.settings.sub("features"); f.set("animations", a); f.set("window_animations", o); }; let op = |w: &QWidget| unsafe { d_opacity(w.0) };
        let mut n = 0; let mut ok = |x: bool, t: &str| { n += 1; if !x { println!("BŁĄD ruch: {t}"); } };
        for (a, o) in [(true, true), (true, false), (false, true), (false, false)] {
            feat(a, o); let on = a && o; let d = BackupDialog::new(&b); let w: QWidget = *d.w; d.w.show(); let y = w.y(); let first = op(&w); ok(on == (first < 0.5), &format!("pierwsza klatka {a} {o} {first}"));
            let mut v = vec![]; for _ in 0..8 { wait(15); v.push(op(&w)); } if on { ok(v.windows(2).all(|p| p[0] <= p[1] + 1e-6), "przezroczystość rośnie"); ok(v.iter().any(|x| *x > 0.05 && *x < 0.95), "są klatki pośrednie"); }
            wait(150); ok(op(&w) > 0.99, "pełna po otwarciu"); ok(w.y() == y - if on { 8 } else { 0 }, &format!("wraca na miejsce {} {y}", w.y())); ok(hires_count() == 0, "zegar stoi po otwarciu");
            d.w.reject(); ok(!w.isVisible(), "znika od razu"); ok(vis() == base + on as usize, &format!("obraz zamykania {a} {o}: {}", vis())); d.w.reject(); d.w.reject(); ok(vis() == base + on as usize, "drugi Esc nic nie dodaje"); wait(220); ok(vis() == base, "obraz posprzątany"); ok(hires_count() == 0, "zegar stoi po zamknięciu");
            d.w.show(); wait(20); d.w.accept(); ok(d.w.result() == 1 && !w.isVisible(), "zamknięte w trakcie otwierania"); wait(250); ok(!w.isVisible() && vis() == base && hires_count() == 0, "nie wraca po szybkim zamknięciu"); d.w.show(); wait(220); ok(op(&w) > 0.99, "drugie otwarcie"); d.w.reject(); w.deleteLater(); wait(220);
            // okno modalne w oknie: wynik od razu, okna pod spodem żyją
            let p = BackupDialog::new(&b); let pw = p.w; let got = Rc::new(Cell::new(None)); let g = got.clone(); single_shot(30, move || { let c = confirm_dialog(pw); let cw = c.w; single_shot(40, move || cw.accept()); g.set(Some(c.exec())); let still = pw.isVisible(); pw.reject(); if !still { g.set(None); } });
            let t0 = std::time::Instant::now(); let r = p.w.exec(); ok(got.get() == Some(true) && r == 0, "okno w oknie"); ok(t0.elapsed().as_millis() < 400, "bez opóźnienia"); p.w.deleteLater(); wait(250); ok(vis() == base && hires_count() == 0, "sprzątanie po oknach w oknach");
            // zamknięcie z natychmiastowym usunięciem i 40 szybkich okien
            for i in 0..40 { let d = BackupDialog::new(&b); d.w.show(); if i % 3 == 0 { wait(10); } d.w.reject(); d.w.deleteLater(); } wait(300); ok(vis() == base && hires_count() == 0, &format!("40 okien: {} {}", vis() as i64 - base as i64, hires_count()));
            // strony ustawień i przełączniki
            let s = SettingsDialog::new(&b); s.w.show(); wait(200); for p in ["tabs", "look", "keys", "features", "privacy", "features"] { s.show_page(p); wait(12); } let kids = || unsafe { d_flush(); d_kids(s.stack.0) as usize }; wait(250); let k = kids(); s.show_page("keys"); let k2 = kids(); ok(k2 == k + on as usize, &format!("obraz poprzedniej strony {a} {o} {k} {k2}")); wait(250); ok(kids() == k && hires_count() == 0, &format!("strona posprzątana {} {k} {}", kids(), hires_count()));
            s.show_page("features"); wait(200); let c = QAbstractButton(pick(&s.w, "B", "", 3).0); let was = V::from(self.store.settings.sub("features")).dumps(None); c.click(); ok(V::from(self.store.settings.sub("features")).dumps(None) != was, "przełącznik zapisuje od razu"); c.click(); wait(200); ok(hires_count() == 0, "przełącznik stoi"); feat(a, o);
            s.w.setProperty("nowe", &json!(true)); s.search.setText("animacje okien"); unsafe { let e = ""; d_key(s.search.0, 0x01000000, 0, e.as_ptr(), 0) }; ok(s.w.isVisible() && s.search.text().is_empty(), "Esc najpierw czyści"); unsafe { let e = ""; d_key(s.search.0, 0x01000000, 0, e.as_ptr(), 0) }; ok(!s.w.isVisible(), "drugi Esc zamyka"); s.w.deleteLater(); wait(250); ok(vis() == base, "po ustawieniach");
        }
        println!("ruch: {n} sprawdzeń");
    }
    fn stan(&self) -> V {
        let w = self.cel.borrow().first().copied().filter(|w| alive(w.0) && w.isVisible()); let r = Dict::new(); r.set("log", LOG.with(|l| { let v: List = l.iter().map(|x| x.deep()).collect(); l.retain(|_| false); v })); let nb = &self.b[0].notice;
        let x: Vec<(&str, V)> = vec![("ui", w.map(|w| dump(&w)).unwrap_or_default()), ("set", self.store.settings.clone().into()), ("items", self.store.items().into()), ("recent", self.store.recent().into()), ("hist", self.store.history().into()), ("bm", Bookmarks::items().into()), ("sejf", self.va.data().into()),
            ("nb", list![nb.w.isVisible(), nb.text.text(), (0..nb.btns.count()).map(|i| V::from(QAbstractButton(nb.btns.itemAt(i).widget().0).text())).collect::<List>()].into())];
        let mut s = self.stare.borrow_mut(); for (k, v) in x { let j = v.dumps(None); match s.iter_mut().find(|o| o.0 == k) { Some(o) if o.1 == j => continue, Some(o) => o.1 = j, None => s.push((k.into(), j)) } r.set(k, v.deep()); } r.into()
    }
}
fn confirm_dialog(p: QDialog) -> LunaDialog { let d = LunaDialog::new(*p, "Pytanie", "info", DlgOpts::default()); d.fit(); d }
fn srodek(l: &QListWidget, it: &QListWidgetItem) -> (i64, i64) { let mut o = [0i32; 4]; unsafe { d_visual_rect(l.0, it.0, o.as_mut_ptr()) }; let c = QRect::new_i_i_i_i(o[0] as i64, o[1] as i64, o[2] as i64, o[3] as i64).center(); (c.x(), c.y()) }
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); if args.first().is_some_and(|a| a == "--luna-adblock-compile") { std::process::exit(luna_adblock::compiler::main(&args[1..])); }
    let h = home(); assert!(h.contains("Temp") || h.contains("scratchpad"), "tylko tymczasowy katalog domowy"); for k in ["LOCALAPPDATA", "APPDATA"] { assert!(std::env::var(k).unwrap().replace('\\', "/").starts_with(&h)); }
    let out: PathBuf = args[1].clone().into(); std::fs::create_dir_all(&out).unwrap(); OUT.with(|o| *o.borrow_mut() = out.clone()); let dane = json_loads(&std::fs::read_to_string(&args[0]).unwrap()).unwrap();
    luna_adblock::register_schemes(); let app = app_new(&["luna".into()]); unsafe { d_setup(1) }; luna_ui::load_local_fonts(); app.setStyleSheet(&full_style());
    let store = Store::new(); let sh = AdBlock::new(Rc::new(AbStore(store.clone())), Some(&PathBuf::from(&h)), txt::TRACKERS().l().strs(), Some(&PathBuf::from(format!("{h}/.luna_blokady.txt"))), app); let va = Vault::new(); set_vault(Some(va.clone())); assert!(vault().is_some());
    let okno = |n: i64| { let w = QWidget::new(); let notice = NoticeBar::new(); QVBoxLayout::new_Widget(w).addWidget(notice.w); Rc::new(Okno { n, w, store: store.clone(), notice, karty: RefCell::default(), nr: Cell::new(0), ws: RefCell::new("Główna".into()) }) };
    for (id, t) in [("updates", "Aktualizacje"), ("devices", "Połączone urządzenia"), ("sync", "Synchronizacja")] { let t = if let Some(x) = dane.get("strony").get(id).str() { x.to_owned() } else { t.to_owned() }; settings_page(id, &t, move |_| { let (w, _l) = page_box("", ""); scroll_page(&w) }); }
    let t = Test { dane: dane.clone(), b: [okno(0), okno(1)], store, sh, va, dl: Rc::default(), per: List::new(), cfg: Rc::default(), hl: Rc::default(), http: Rc::new(RefCell::new("czysto".into())), cel: Rc::default(), tour: Rc::default(), sett: Rc::default(), odp: Rc::default(), generacja: Rc::default(), stare: Rc::default() }; T.with(|x| *x.borrow_mut() = Some(t.clone()));
    PROC.set(std::process::id() as i64);
    dialog_hooks(|h| {
        *h.browser_windows.borrow_mut() = Some(Rc::new(|| { let t = self::t(); let two = t.cfg.borrow().get("tabs2").truthy(); t.b.iter().take(1 + two as usize).map(|b| b.clone() as Br).collect() })); *h.downloads.borrow_mut() = Some(t.dl.clone());
        let p = t.per.clone(); *h.profiles.borrow_mut() = Some(Rc::new(move || { let mut v: Vec<(String, Rc<dyn WebProfile>)> = vec![("".into(), Rc::new(Prof { n: "", per: p.clone() }))]; if POP.with(|p| !p.get()) { v.push(("k2".into(), Rc::new(Prof { n: "k2", per: List::new() }))); } v }));
        *h.pop_container.borrow_mut() = Some(Rc::new(|id| { if id == "k2" && !POP.with(|p| p.replace(true)) { Some(Rc::new(Prof { n: "k2", per: List::new() }) as Rc<dyn WebProfile>) } else { None } }));
        *h.shield.borrow_mut() = Some(Rc::new(|| { let t = self::t(); let on = t.cfg.borrow().get("shield").truthy(); on.then(|| t.sh.clone()) })); *h.sync_enabled.borrow_mut() = Some(Rc::new(|| self::t().cfg.borrow().get("sync").truthy())); *h.sync_now.borrow_mut() = Some(Rc::new(|| log(list!["sync", 0])));
        *h.highlights.borrow_mut() = Some(Rc::new(|| self::t().hl.borrow().0.clone())); *h.read_later.borrow_mut() = Some(Rc::new(|| self::t().hl.borrow().1.clone())); *h.show_qr.borrow_mut() = Some(Rc::new(|_, u| log(list!["qr", u]))); *h.show_in_folder.borrow_mut() = Some(Rc::new(|p| log(list!["folder", p.replace('\\', "/")]))); *h.restart.borrow_mut() = Some(Rc::new(|_| log(list!["restart"])));
        let x = &h.test; *x.open_path.borrow_mut() = Some(Rc::new(|p| log(list!["otwórz", p.replace('\\', "/")]))); *x.gen_password.borrow_mut() = Some(Rc::new(|n| "Ab3$".repeat(20)[..n].to_owned())); *x.memory.borrow_mut() = Some(Rc::new(|p| if p == 102 { None } else { Some(if p == PROC.get() { 300 << 20 } else { (p << 20) + 5 }) })); *x.children.borrow_mut() = Some(Rc::new(|_| vec![101, 201, 202])); x.now.set(Some(1767441845.25));
        *x.http.borrow_mut() = Some(Rc::new(|u, cb| { log(list!["http", u]); let m = self::t().http.borrow().clone(); if m == "blad" { cb(HttpReply { err: Some("blad".into()), ..HttpReply::default() }); return true; }
            let x = "5BAA61E4C9B93F3F0682250B6CF8331B7EE68FD8"; let mut d = "0".repeat(35) + ":5\r\n"; if m == "wyciek" && u.ends_with(&x[..5]) { d += &format!("{}:12345678\r\n", &x[5..]); } cb(HttpReply { data: d.into_bytes(), status: Some(200), ..HttpReply::default() }); true }));
    });
    let w = t.b[0].w; w.setGeometry_i_i_i_i(100, 50, 1100, 700); w.show(); let r = Dict::new(); let n0 = Instant::now(); let only = &args[2..];
    let pasuje = |n: &str| only.is_empty() || only.iter().any(|o| n.starts_with(&o[..]));
    for (name, ss) in dane.get("seqs").d().items() {
        if !pasuje(&name) { continue; } w.activateWindow(); t.stare.borrow_mut().clear(); let l = List::new();
        for (i, s) in ss.l().iter().enumerate() { if std::env::var_os("LUNA_KROKI").is_some() { eprintln!("{name}[{i}] {}", s.dumps(None)); } if s.at(0) == *"reset" { POP.with(|p| p.set(false)); } t.krok(&s, false); l.push(list![&s, t.stan()]); } r.set(&name, l); t.zamknij();
    }
    // --- schowek: wyłączenie z historii systemu i samoczynne czyszczenie (tylko w wersji Rust)
    let clip = QGuiApplication::clipboard(); test_clip_ms(150); copy_secret("tajne"); let has = |n: &str| unsafe { d_clip_has(n.as_ptr(), n.len()) } != 0; let f = |n: &str| has(&format!("application/x-qt-windows-mime;value=\"{n}\""));
    assert_eq!(clip.text(), "tajne"); if cfg!(windows) { assert!(f("ExcludeClipboardContentFromMonitorProcessing") && f("CanIncludeInClipboardHistory") && f("CanUploadToCloudClipboard")); } wait(300); assert_eq!(clip.text(), "", "hasło zostało w schowku");
    copy_secret("tajne2"); clip.setText("coś innego"); wait(300); assert_eq!(clip.text(), "coś innego", "nie wolno czyścić cudzej treści"); copy_secret("tajne3"); clear_secret(); assert_eq!(clip.text(), ""); println!("rust: schowek w porządku");
    std::fs::write(out.join("info.json"), V::from(dict! {"style" => full_style()}).dumps(None)).unwrap(); std::fs::write(out.join("kroki.json"), V::from(r.clone()).dumps(None)).unwrap(); println!("rust: gotowe {} {:.1?}", r.len(), n0.elapsed()); std::process::exit(0);
}
thread_local! { static POP: Cell<bool> = const { Cell::new(false) }; }
