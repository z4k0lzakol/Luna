#![allow(non_snake_case)]
//! Wykonuje kroki z dane.json – to samo co tests/home.py na oryginale; całość uruchamia tests/porownaj.sh.
//!     cargo run -p luna-home --example home DANE.json KATALOG_WYNIKÓW     (USERPROFILE i HOME → katalog tymczasowy)
use luna_base::*;
use luna_core::{qt::*, *};
use luna_home::{testy, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc, time::{Duration, Instant}};

type Odb = Rc<dyn Fn(HttpReply)>;
thread_local! { static OUT: RefCell<PathBuf> = RefCell::default(); static LOG: List = List::new(); static REQ: RefCell<Vec<(String, Odb)>> = RefCell::default(); static SIEC: Cell<bool> = const { Cell::new(true) }; static KROKI: Dict = Dict::new(); }
fn log(l: List) { LOG.with(|x| x.push(l)); }
fn pump() { for _ in 0..4 { QCoreApplication::processEvents(); } }
fn wait(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
fn save(name: &str, pm: &QPixmap) { let f = OUT.with(|o| o.borrow().join(format!("{name}.png"))); if !pm.save_s_s(&f.to_string_lossy(), "PNG") { println!("nie zapisano {name}"); } }
fn plain(c: &str) -> QIcon { let pm = QPixmap::new_i_i(64, 64); pm.fill_Color(&col(c)); QIcon::new_Pixmap(&pm) }

#[derive(Clone)]
struct Karta { w: QWidget, d: Dict }
struct Okno { w: QWidget, store: Store, slot: SuggestSlot, karty: RefCell<Vec<Karta>>, nr: Cell<usize>, ws: RefCell<String>, closed: RefCell<List>, reading: RefCell<List>, address: QLineEdit, pal: List, strona: Cell<Option<QWebEngineView>>, add: RefCell<V> }
impl Okno { fn karta(&self, t: &QWidget) -> Option<(usize, Karta)> { self.karty.borrow().iter().cloned().enumerate().find(|k| k.1.w.0 == t.0) } }
#[derive(Clone)] struct O(Rc<Okno>);
impl std::ops::Deref for O { type Target = Okno; fn deref(&self) -> &Okno { &self.0 } }
impl HomeBrowser for O {
    fn window(&self) -> QWidget { self.w }
    fn store(&self) -> Store { self.store.clone() }
    fn private(&self) -> bool { std::env::var_os("LUNA_TEST_PRYWATNE").is_some() }
    fn suggest(&self) -> &SuggestSlot { &self.slot }
    fn address(&self) -> QLineEdit { self.address }
    fn tabs(&self) -> Vec<QWidget> { self.karty.borrow().iter().map(|k| k.w).collect() }
    fn cur(&self) -> QWidget { self.karty.borrow().get(self.nr.get()).map_or(QWidget::null(), |k| k.w) }
    fn activate(&self, t: &QWidget) { log(list!["activate", self.karta(t).unwrap().0]); }
    fn go(&self, t: &QWidget, s: &str) { log(list!["go", self.karta(t).unwrap().0, s]); }
    fn tab_web(&self, t: &QWidget) -> Option<(String, String)> { let l = self.karta(t)?.1.d.get("web").list()?; Some((l.at(0).s(), QUrl::new_s(&l.at(1).s()).toString())) }
    fn tab_info(&self, t: &QWidget) -> TabInfo {
        let d = self.karta(t).unwrap().1.d; let g = |k: &str| d.get(k).s(); let p = g("pending");
        TabInfo { title: g("title_text"), asleep: d.get("asleep").truthy() || !p.is_empty(), url: if !p.is_empty() { p } else if d.get("home").truthy() || g("url").is_empty() { String::new() } else { QUrl::new_s(&g("url")).toString() }, ws: g("ws"), group: g("group"), icon: d.get("icon").str().map(plain), color: d.get("container").str().map(str::to_owned) }
    }
    fn find_page(&self) -> Option<QWebEnginePage> { if let Some(v) = self.strona.get() { return Some(v.page()); } assert!(self.karta(&self.cur()).is_some()); None }
    fn ai_login_link(&self, t: &str) -> bool { let r = t.contains("claude.ai/magic-link"); log(list!["ai", t, r]); r }
    fn ws(&self) -> String { self.ws.borrow().clone() }
    fn workspaces(&self) -> Vec<String> { ["Główna", "Praca", "Żółta"].map(String::from).to_vec() }
    fn switch_ws(&self, n: &str) { *self.ws.borrow_mut() = n.into(); log(list!["ws", n]); }
    fn closed(&self) -> Vec<ClosedTab> { self.closed.borrow().iter().map(|c| ClosedTab { id: c.get("id").i(), title: c.get("title").s(), url: c.get("url").s() }).collect() }
    fn restore_closed(&self, i: usize) { log(list!["restore", i]); }
    fn open_read_later(&self, x: &Dict) { log(list!["read", x.get("id")]); }
    fn palette_entries(&self) -> Vec<PaletteEntry> {
        self.pal.iter().enumerate().map(|(i, e)| { let k = match e.at(0).str() { Some("cmd") => "cmd", Some("tab") => "tab", Some("tile") => "tile", _ => "hist" }; let t = e.at(3).s();
            PaletteEntry::new(k, e.at(1).i(), glyph(&e.at(2).s()), &t.clone(), &e.at(4).s(), &e.at(5).s(), move || log(list!["cmd", k, t.as_str(), i])) }).collect()
    }
    fn palette_go(&self, t: &str) { log(list!["palgo", t]); }
}
#[derive(Clone)]
struct Test { b: O, home: HomePage, frame: BgFrame, addr: SuggestController, find: FindBar, ts: TabSearch, pal: CommandPalette, dane: V }
fn rows(l: &QListWidget) -> List { (0..l.count()).map(|i| V::from(l.item(i).text())).collect() }
fn lista(w: &QWidget, l: &QListWidget, e: &QLineEdit) -> V {
    if !w.isVisible() { return V::Null; } let each = |f: &dyn Fn(QListWidgetItem) -> V| (0..l.count()).map(|i| f(l.item(i))).collect::<List>();
    list![rows(l), each(&|i| V::from(V::from(i.data(3)).s())), each(&|i| i.font().bold().into()), l.currentRow(), l.height(), w.width(), w.height(), w.x(), w.y(), e.text()].into()
}
fn plik() -> String { std::fs::read(data_path()).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default() }
fn klawisz(w: &QWidget, k: &str, m: &V) {
    let (k, t) = match k { "Down" => (Qt::Key::Key_Down, ""), "Up" => (Qt::Key::Key_Up, ""), "Return" => (Qt::Key::Key_Return, "\r"), "Enter" => (Qt::Key::Key_Enter, "\r"), "Escape" => (Qt::Key::Key_Escape, "\x1b"), _ => (0x01000003, "\x08") };
    if alive(w.0) && w.isVisible() { testy::key(w, k, match m.str() { Some("ctrl") => Qt::KeyboardModifier::ControlModifier, Some("shift") => 0x02000000, _ => 0 }, t); }
}
fn odpowiedzi(v: Vec<V>) { single_shot(40, move || {
    let Some(d) = testy::input_opis() else { return }; log(list!["okienko", d]); odpowiedzi(v.iter().skip(1).cloned().collect()); testy::input(v.first().and_then(|x| x.str())); }) }
impl Test {
    fn popup(&self) -> Option<SuggestPopup> { self.b.slot.get() }
    fn suggs(&self) -> [SuggestController; 2] { [self.home.sugg().unwrap(), self.addr.clone()] }
    fn pop_dane(&self) -> List { self.popup().map(|p| (0..p.list.count()).map(|i| V::from(p.list.item(i).data(256))).collect()).unwrap_or_default() }
    fn stan(&self) -> V {
        let h = &self.home; let [s, a] = self.suggs(); let seg = h.seg_buttons();
        let r = list![h.search.text(), h.search.isModified(), self.b.address.text(), self.b.address.isModified(),
            self.popup().filter(|p| p.w.isVisible()).map(|p| V::from(list![if p.owner() == Some(s.clone()) { "search" } else { "address" }, self.pop_dane(), p.list.currentRow(), p.w.x(), p.w.y(), p.w.width(), p.w.height()])),
            list![s.timer.isActive(), s.hide_t.isActive(), a.timer.isActive(), a.hide_t.isActive(), h.rt.isActive()], lista(&self.ts.w, &self.ts.list, &self.ts.edit), lista(&self.pal.w, &self.pal.list, &self.pal.edit),
            list![rows(&h.grid), h.grid.width(), h.grid.height(), h.search.width()], list![rows(&h.recent), seg.iter().map(|b| V::from(b.text())).collect::<List>(), seg.iter().map(|b| V::from(b.isChecked())).collect::<List>()],
            h.count.text(), list![self.find.w.isVisible(), self.find.count.text(), self.find.edit.text()], testy::focus_name(), LOG.with(|l| l.iter().collect::<List>())];
        LOG.with(|l| l.clear()); r.into()
    }
    fn reset(&self, i: i64) {
        let c = self.dane.get("configs").at(i).deep(); let (st, h) = (&self.b.store, &self.home); self.ts.w.hide(); self.pal.w.hide(); self.find.w.hide();
        for e in [&h.search, &self.b.address, &self.find.edit] { e.clear(); }
        for s in self.suggs() { s.hide(); s.clear_net(); } h.rt.stop();
        st.settings.clear(); st.settings.update(&c.get("settings").d()); set_current_engine(&c.get("engine").s()); st.set_items(c.get("items").l()); st.set_history(c.get("history").l()); st.set_recent(c.get("recent").l());
        *self.b.closed.borrow_mut() = c.get("closed").l(); *self.b.reading.borrow_mut() = c.get("reading").l(); h.reload_mode();
        for k in self.b.karty.take() { k.w.deleteLater(); }
        *self.b.karty.borrow_mut() = c.get("tabs").l().iter().map(|d| Karta { w: QWidget::new(), d: d.d() }).collect(); self.b.nr.set(c.get("cur").i() as usize); *self.b.ws.borrow_mut() = "Główna".into();
        REQ.with(|r| r.borrow_mut().clear()); h.refresh(); pump(); LOG.with(|l| l.clear());
    }
    fn cel(&self, n: &str) -> Option<QWidget> { Some(match n { "main" => self.b.w, "ts" => *self.ts.w, "pal" => *self.pal.w, "find" => *self.find.w, "frame" => self.frame.w, _ => *self.popup()?.w }) }
    fn edit(&self, n: &str) -> QLineEdit { match n { "search" => self.home.search, "address" => self.b.address, "ts" => self.ts.edit, "pal" => self.pal.edit, _ => self.find.edit } }
    fn miejsce(&self, n: &str, row: i64) -> Option<(QWidget, i64, i64)> {
        let l = match n { "grid" => self.home.grid, "recent" => self.home.recent, "ts" => self.ts.list, "pal" => self.pal.list, _ => self.popup()?.list };
        if !l.isVisible() || row < 0 || row >= l.count() { return None; } let c = testy::item_rect(&l, &l.item(row)).center(); Some((l.viewport(), c.x(), c.y()))
    }
    fn net(&self, i: i64, j: &V) { let r = REQ.with(|r| { let r = r.borrow(); let i = if i >= 0 { i } else { r.len() as i64 + i }; usize::try_from(i).ok().and_then(|i| r.get(i).map(|x| x.1.clone())) }); if let Some(f) = r { f(HttpReply { json: j.clone(), status: Some(200), ..HttpReply::default() }); } }
    fn krok(&self, s: &V) {
        let a = |i: i64| s.at(i + 1); let n = |i: i64| a(i).s(); let h = &self.home; let k = s.at(0).s();
        match k.as_str() {
            "reset" => self.reset(a(0).i()), "focus" => { self.edit(&n(0)).setFocus(); pump(); }
            "ins" => self.edit(&n(0)).insert(&n(1)), "set" => self.edit(&n(0)).setText(&n(1)),
            "key" => if let Some(w) = self.cel(&n(0)) { klawisz(&w, &n(1), &a(2)); },
            "click" | "hover" => match self.miejsce(&n(0), a(1).i()) { None => log(list!["brak"]), Some((v, x, y)) => { testy::mouse(&v, 5, x, y, 0); if k == "hover" { pump(); } else { testy::mouse(&v, 2, x, y, a(2).i()); testy::mouse(&v, 3, x, y, a(2).i()); } } },
            "tick" => for c in self.suggs() { if c.timer.isActive() { c.timer.stop(); c.fetch_net(); } },
            "hidetick" => for c in self.suggs() { if c.hide_t.isActive() { c.hide_t.stop(); c.hide_popup(); } },
            "net" => self.net(a(0).i(), &a(1)), "settle" => if h.rt.isActive() { h.rt.stop(); h.refresh(); }, "changed" => self.b.store.changed.emit(()), "wait" => wait(a(0).i() as u64), "mode" => h.set_list_mode(&n(0)),
            "open" => { if n(0) == "ts" { self.ts.open() } else { self.pal.open() } pump(); } "hide" => { if n(0) == "ts" { self.ts.w.hide() } else { self.pal.w.hide() } self.b.w.activateWindow(); pump(); }
            "size" => { self.b.w.resize_i_i(a(0).i(), a(1).i()); pump(); } "bg" => { self.b.store.settings.set("bg", a(0)); h.w.update(); }
            "lista" => { h.recent.setVisible(a(0).truthy()); h.seg_buttons()[0].parentWidget().setVisible(a(0).truthy()); pump(); } "priv" => self.b.w.setWindowTitle("Luna – okno prywatne"),
            "find" => { self.find.open(); pump(); } "found" => self.find.count.setText(&if a(1).truthy() { format!("{} z {}", a(0).i(), a(1).i()) } else { "Brak wyników".into() }),
            "shot" => { pump(); match self.cel(&n(1)).filter(|w| w.isVisible()) { None => log(list!["brak okna", n(0)]), Some(w) => { if n(1) == "frame" { self.frame.recompute(); pump(); } save(&n(0), &w.grab()); } } }
            "addans" => *self.b.add.borrow_mut() = a(0), "add" => { *self.b.add.borrow_mut() = a(0); h.add_dialog(); log(list!["plik", plik()]); }
            "drag" => {
                let Some((v, x, y)) = self.miejsce("grid", a(0).i()) else { return log(list!["brak"]) }; let (tx, ty) = (a(1).i(), a(2).i());
                single_shot(60, move || testy::mouse(&v, 5, tx, ty, 0)); single_shot(90, move || testy::mouse(&v, 5, tx + 1, ty, 0)); single_shot(120, move || testy::mouse(&v, 3, tx + 1, ty, 1));
                testy::mouse(&v, 2, x, y, 1); for d in [4, 14, 20] { testy::mouse(&v, 5, x + d, y, 0); } wait(170); log(list!["plik", plik()]);
            }
            "menu" | "menushot" => {
                let shot = k == "menushot"; let ile = if shot { -1 } else { a(1).i() }; let (name, odp) = (n(1), a(2).l().to_vec());
                let Some((_, x, y)) = self.miejsce("grid", a(0).i()) else { return log(list!["brak"]) };
                single_shot(40, move || {
                    let w = QApplication::activePopupWidget(); if w.is_null() || !w.inherits("QMenu") { return log(list!["bez menu"]); }
                    log(list!["menu", w.actions().iter().map(|q| V::from(q.text())).collect::<List>(), w.x(), w.y(), w.width(), w.height()]);
                    if shot { save(&name, &w.grab()); } else { odpowiedzi(odp.clone()); }
                    for _ in 0..ile + 1 { klawisz(&w, "Down", &V::Null); } klawisz(&w, if ile >= 0 { "Return" } else { "Escape" }, &V::Null);
                });
                testy::menu_at(&h.grid, x, y); wait(60); log(list!["plik", plik()]);
            }
            x => panic!("nieznany krok {x}"),
        }
    }
}
fn main() {
    let home = std::env::var("USERPROFILE").or(std::env::var("HOME")).unwrap_or_default(); assert!(home.contains("Temp") || home.contains("scratchpad"), "tylko tymczasowy katalog domowy");
    let arg = |i: usize| std::env::args().nth(i).expect("DANE.json KATALOG"); let out: PathBuf = arg(2).into(); std::fs::create_dir_all(&out).unwrap(); OUT.with(|o| *o.borrow_mut() = out.clone());
    let dane = json_loads(&std::fs::read_to_string(arg(1)).unwrap()).unwrap(); let port: i32 = std::env::var("LUNA_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(1);
    let app = app_new(&["luna".into()]); testy::setup(port); luna_ui::load_local_fonts(); app.setStyleSheet(&full_style()); test_freeze(Some(1767441845.25));
    let store = Store::new(); let w = QWidget::new(); w.setObjectName(b"okno"); let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(0, 0, 0, 0); v.setSpacing(0); let address = QLineEdit::new(); address.setObjectName(b"address"); v.addWidget(address);
    let b = O(Rc::new(Okno { w, store: store.clone(), slot: SuggestSlot::default(), karty: RefCell::default(), nr: Cell::new(0), ws: RefCell::new("Główna".into()), closed: RefCell::default(), reading: RefCell::default(), address, pal: dane.get("palette").l(), strona: Cell::new(None), add: RefCell::default() }));
    let rb = Rc::new(b.clone()); let (b1, b2) = (b.clone(), b.clone());
    home_hooks(|h| {
        *h.read_later.borrow_mut() = Some(Rc::new(move || b1.reading.borrow().clone()));
        *h.add_dialog.borrow_mut() = Some(Rc::new(move |_, have| { let mut v: Vec<_> = have.iter().cloned().collect(); v.sort(); log(list!["dodaj", v]); let a = b2.add.borrow().clone(); a.list().map(|l| l.iter().map(|x| (x.at(0).s(), x.at(1).s())).collect()) }));
        *h.http.borrow_mut() = Some(Rc::new(|u, f| { if !SIEC.get() { return false; } REQ.with(|r| r.borrow_mut().push((u.into(), f))); log(list!["net", u, 6000]); true }));
    });
    let addr = SuggestController::new(&address, rb.clone()); let find = FindBar::new(rb.clone()); v.addWidget(find.w);
    let frame = BgFrame::new(); let h = QHBoxLayout::new_Widget(frame.w); h.setContentsMargins(6, 6, 6, 6); let page = HomePage::new(&store); page.attach_suggest(rb.clone()); h.addWidget(page.w); v.addWidget_Widget_i(frame.w, 1);
    page.opened.connect_static(|t| log(list!["opened", t]));
    w.setGeometry_i_i_i_i(40, 30, 1100, 800); w.show(); w.activateWindow();
    let t = Test { ts: TabSearch::new(rb.clone()), pal: CommandPalette::new(rb.clone()), b: b.clone(), home: page.clone(), frame, addr, find: find.clone(), dane: dane.clone() };
    let s = page.sugg().unwrap(); s.hide(); pump(); let kroki = |k: &str, v: V| KROKI.with(|d| d.set(k, v));
    // --- podpowiedzi: ten sam tekst i ta sama odpowiedź sieci → ta sama lista
    let n0 = Instant::now(); let wyn = List::new(); let mut last = -1;
    for x in dane.get("cases").l().iter() {
        let (c, q) = (x.at(0).i(), x.at(1).s()); if c != last { t.reset(c); last = c; page.search.setFocus(); pump(); }
        s.hide(); s.clear_net(); REQ.with(|r| r.borrow_mut().clear()); page.search.setText(&q); s.on_text(&q); let ent = |v: Vec<Dict>| v.iter().map(V::from).collect::<List>();
        let v = s.visible(); let e1 = if strip(&q).is_empty() { List::new() } else { ent(s.entries(strip(&q))) }; let tt = s.timer.isActive(); s.timer.stop();
        let r = list![q.as_str(), v, e1, tt, normalize(&q), SuggestController::looks_like_url(&q)];
        if tt { s.fetch_net(); let u = REQ.with(|r| r.borrow().last().map(|x| x.0.clone())); let any = u.is_some(); r.push(u); if any { t.net(-1, &x.at(2)); r.push(s.visible()); r.push(if s.visible() { t.pop_dane().into() } else { V::Null }); } }
        wyn.push(r);
    }
    println!("rust: podpowiedzi {} {:.1?}", wyn.len(), n0.elapsed()); kroki("przypadki", wyn.into()); LOG.with(|l| l.clear());
    for (name, ss) in dane.get("seqs").d().items() {
        let r = List::new(); w.resize_i_i(1100, 800); w.activateWindow(); pump();
        for s in ss.l().iter() { t.krok(&s); r.push(list![&s, t.stan()]); }
        kroki(&name, r.into());
    }
    println!("rust: kroki {:.1?}", n0.elapsed());
    // --- animacja wejścia, zegar, ukrycie i odświeżenie w tle
    t.reset(1); store.settings.sub("features").set("animations", true); page.w.hide(); store.items().push(dict! {"name" => "W tle", "url" => "https://tlo.pl"}); store.changed.emit(()); let (d, c) = page.test_state(); let a = list![d, page.rt.isActive(), c];
    let eff = || [page.headbox, QWidget(page.search.0), QWidget(page.grid.0)].map(|x| !x.graphicsEffect().is_null()); let neg = |v: [bool; 3]| v.map(|x| !x).to_vec();
    page.w.show(); let e = eff().to_vec(); let (d, c) = page.test_state(); let bb = list![d, c]; wait(1000); t.frame.recompute(); pump(); save("dom_po_animacji", &t.frame.w.grab());
    kroki("wejscie", list![a, e, bb, neg(eff()), rows(&page.grid), page.clock.text(), page.date.text()].into()); store.settings.sub("features").set("animations", false);
    let daty = List::new(); for i in 0..60 { test_freeze(Some((1767441845i64 + 86400 * 17 * i + 3671 * i) as f64)); page.tick_clock(); daty.push(list![page.clock.text(), page.date.text()]); } kroki("daty", daty.into());
    // --- ikony kart, tekst bez polskich znaków
    for (i, (c, k, s)) in [(None, None, false), (Some("#ff8800"), None, false), (Some("#ff8800"), Some("#7aa2ff"), true), (None, Some("#ff8a8a"), true), (None, Some(""), false)].into_iter().enumerate() { save(&format!("karta_{i}"), &tab_icon(c.map(plain).as_ref(), k, s).pixmap_i_i(32, 32)); }
    kroki("fold", dane.get("cases").l().iter().map(|c| c.at(1).s()).chain(["ZAŻÓŁĆ GĘŚLĄ JAŹŃ", "ﬁ ½ Å ệ ǆ", "ΆΣ", "", "한국어", "İI"].map(String::from)).map(|x| V::from(fold(&x))).collect::<List>().into());
    for k in ["search", "app", "history", "tabs", "external"] { save(&format!("gpix_{k}"), &gpix(k, "#9a9a9a")); }
    // --- zaznaczanie fragmentu
    page.clock.setText("12:00"); pump(); let src = t.frame.w.grab();
    for d in [1.0, 2.0] {
        let pm = src.clone(); pm.setDevicePixelRatio(d); let r = RegionPicker::new(&pm, &QRect::new_i_i_i_i(20, 20, 500, 300)); let got: Rc<RefCell<Vec<QPixmap>>> = Rc::default(); let g = got.clone(); r.picked.connect_static(move |p| g.borrow_mut().push(p));
        r.w.show(); pump(); save(&format!("region_{d:.0}_pusty"), &r.w.grab()); let l = List::new();
        for (x0, y0, x1, y1) in [(50, 60, 250, 180), (300, 200, 100, 5), (10, 10, 12, 12), (450, 280, 700, 500)] {
            if !r.w.isVisible() { r.w.show(); pump(); }
            testy::mouse(&r.w, 2, x0, y0, 1); testy::mouse(&r.w, 5, (x0 + x1) / 2, (y0 + y1) / 2, 0); testy::mouse(&r.w, 5, x1, y1, 0); save(&format!("region_{d:.0}_{x0}"), &r.w.grab()); let q = r.sel(); testy::mouse(&r.w, 3, x1, y1, 1);
            let g = got.borrow(); l.push(list![q.x(), q.y(), q.width(), q.height(), r.w.isVisible(), g.len(), g.last().map(|p| V::from(list![p.width(), p.height(), p.devicePixelRatio()]))]); if let Some(p) = g.last() { save(&format!("region_{d:.0}_{x0}_wynik"), p); }
        }
        r.w.show(); pump(); klawisz(&r.w, "Escape", &V::Null); l.push(r.w.isVisible()); kroki(&format!("region_{d:.0}"), l.into());
    }
    // --- prawdziwa sieć przez pośrednika: opóźnienie, przerwanie poprzedniego zapytania, błędna odpowiedź
    if port > 1 {
        SIEC.set(false); t.reset(1); w.activateWindow(); page.search.setFocus(); pump(); let r = List::new(); let u = txt::SUGGEST_URLS().d(); for n in u.keys() { u.set(&n, format!("http://{}.test/ac?q=", n.to_lowercase())); }
        for (q, ms) in [("wolno", 450), (" kot", 600), ("", 900), ("zepsute", 700), ("latin", 700), ("blad", 700)] { if !q.is_empty() { if !q.starts_with(' ') { page.search.clear(); } page.search.insert(q); } wait(ms); r.push(t.stan().at(4)); }
        kroki("siec", r.into()); SIEC.set(true); s.hide(); t.reset(1);
    }
    // --- szukanie na prawdziwej stronie
    let v = QWebEngineView::new(); let ok = Rc::new(Cell::new(false)); let o = ok.clone(); v.on_loadFinished(move |_| o.set(true)); v.resize_i_i(400, 300); v.setHtml(&format!("<p>Kot, kotek i żółw. KOT.</p>{}<p>kot na końcu</p>", "<p>inne</p>".repeat(50))); v.show();
    let e = Instant::now(); while !ok.get() && e.elapsed() < Duration::from_secs(20) { wait(10); }
    b.strona.set(Some(v)); w.activateWindow(); find.edit.clear(); find.open(); let r = list![ok.get()];
    let czekaj = |f: &dyn Fn()| { let old = find.count.text(); f(); let e = Instant::now(); while find.count.text() == old && e.elapsed() < Duration::from_secs(3) { wait(10); } wait(60); r.push(find.count.text()); };
    czekaj(&|| find.edit.insert("kot")); for (k, m) in [("Return", V::Null), ("Return", V::Null), ("Return", "shift".into()), ("Return", "shift".into()), ("Enter", V::Null)] { czekaj(&|| klawisz(&w, k, &m)); }
    let bt = testy::tool_buttons(&find.w); for i in [0, 1] { czekaj(&|| bt[i].click()); }
    czekaj(&|| find.edit.setText("nie ma")); czekaj(&|| find.edit.setText("żółw")); klawisz(&w, "Escape", &V::Null); r.push(find.w.isVisible()); czekaj(&|| find.open()); bt[2].click(); r.push(find.w.isVisible()); kroki("na_stronie", r.into());
    std::fs::write(out.join("info.json"), V::from(dict! {"style" => full_style()}).dumps(None)).unwrap(); std::fs::write(out.join("kroki.json"), KROKI.with(|k| V::from(k).dumps(None))).unwrap();
    println!("rust: gotowe {:.1?}", n0.elapsed()); exit_process(0);
}
