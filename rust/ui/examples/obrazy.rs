#![allow(non_snake_case)]
//! Rysuje warstwę wyglądu do PNG – to samo co tests/obrazy.py oryginałem; porównuje tests/porownaj.py.
//!     cargo run -p luna-ui --example obrazy KATALOG_WYNIKÓW     (USERPROFILE i HOME → katalog tymczasowy)
use luna_base::{set_settings, settings, txt, Store};
use luna_core::{qt::*, *};
#[allow(ambiguous_glob_reexports, unused_imports)]
use luna_ui::*;
use std::{any::Any, cell::{Cell, RefCell}, path::PathBuf, rc::Rc, time::{Duration, Instant}};

thread_local! { static OUT: RefCell<PathBuf> = RefCell::default(); static INFO: Dict = Dict::new(); static PRZEL: Cell<i64> = const { Cell::new(0) }; }
fn info(k: &str, v: impl Into<V>) { INFO.with(|i| i.set(k, v)); }
fn save(name: &str, pm: &QPixmap) { let f = OUT.with(|o| o.borrow().join(format!("{name}.png"))); if !pm.save_s_s(&f.to_string_lossy(), "PNG") { println!("nie zapisano {name}"); } }
fn savew(name: &str, w: &QWidget) { save(name, &w.grab()); }
fn pump() { for _ in 0..6 { QCoreApplication::processEvents(); } }
fn wait(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(1)); } }
fn shot(name: &str, w: &QWidget, size: Option<(i64, i64)>) { if let Some((a, b)) = size { w.resize_i_i(a, b); } w.show(); pump(); savew(name, w); }

fn glass_widget(parent: &QWidget, r: f64) -> QWidget { let w = sub_widget("GlassW", parent); w.set_paintEvent(move |_| paint_glass_r(&w, r)); w }
fn scene(mode: &str, alpha: i64, c: Option<&str>, r: Option<&str>) -> BgFrame {
    settings().set("bg", mode); set_glass_alpha(alpha);
    let f = BgFrame::new(); f.w.resize_i_i(700, 420); glass_widget(&f.w, 18.0).setGeometry_i_i_i_i(20, 20, 260, 180); glass_widget(&f.w, 9.0).setGeometry_i_i_i_i(410, 60, 270, 40);
    f.w.show(); f.set_page_color(c.map(col), r.map(col)); pump(); f
}
fn fill(l: &QListWidget) {
    let b = QFont::new(); b.setBold(true); let add = |i: QListWidgetItem| { l.addItem(i); i };
    add(head_item("dziś – środa")); add(row_item("Zwykły wiersz", Row::default())); add(row_item("Z opisem i ikoną", Row { sub: "https://przykład.pl/bardzo/długi/adres", side: "12:30", icon: Some(glyph("folder")), ..Row::default() }));
    add(row_item("Bardzo długi tytuł strony, który na pewno nie zmieści się w jednym wierszu listy", Row { sub: "I równie długi opis, który także zostanie skrócony na końcu wiersza", side: "14,5 MB", icon: Some(glyph_c("star", "#ffd166")), data: "dane".into(), tip: "podpowiedź", indent: 22 }));
    add(row_item("Postęp", Row { sub: "3,4 MB z 10 MB", side: "34%", icon: Some(glyph("download")), ..Row::default() })).setData(txt::ROW_PROG, &json!(0.34));
    add(row_item("Pogrubiony", Row::default())).setFont(&b); add(row_item("Kolor", Row::default())).setForeground(&brush("#ff8a8a"));
    add(row_item("Zero", Row { icon: Some(glyph("lock")), ..Row::default() })).setData(txt::ROW_PROG, &json!(0));
}
fn luna_dialog() -> LunaDialog {
    let d = LunaDialog::new(Nil, "Historia", "history", DlgOpts { subtitle: "Opis okna, który zawija się do kolejnego wiersza, gdy jest wystarczająco długi, żeby nie zmieścić się w jednym.", ..DlgOpts::default() }); let w = d.w;
    let q = QLineEdit::new(); q.setObjectName(b"glassin"); q.setPlaceholderText("Szukaj"); d.head_widget(&q, true); let t = QToolButton::new(); t.setIcon(&glyph("trash")); d.head_widget(&t, false);
    d.section("Ostatnie"); let l = row_list(false); fill(&l); d.panel(&l, "history", "Brak historii", "Podpowiedź"); d.footer(vec![btn("Wyczyść", || ())], vec![btn("Zamknij", move || w.reject()), primary("OK", move || w.accept())]); w.setFocus(); d
}
/// Zrzut okna pokazanego w `exec()` i zakończenie go.
fn inside<R>(name: &'static str, f: impl FnOnce() -> R, accept: bool) -> R {
    single_shot(120, move || {
        let Some(w) = QApplication::topLevelWidgets().into_iter().find(|w| w.isVisible() && w.inherits("QDialog")) else { println!("brak okna {name}"); return };
        pump(); savew(name, &w); let d = QDialog(w.0); if accept { d.accept() } else { d.reject() } });
    f()
}

struct Demo { f: W<WidgetFrame>, log: Rc<RefCell<Vec<String>>> }
impl Widget for Demo {
    fn build(&self, f: &WidgetFrame) {
        f.lay.addWidget(lbl(&format!("Pierwszy wiersz {}", f.wid), "h3")); f.lay.addWidget(lbl_wrap("Opis pod spodem, który zawija się, bo jest naprawdę długi i nie zmieści się w jednym wierszu", "muted"));
        f.lay.addWidget(ElideButton::new("Przycisk z długim tekstem w panelu bocznym Luny").w); f.menu.addAction_s_cb("Własna pozycja", || ());
        let s = Skeleton::new(2); s.w.set_showEvent(|_| ()); f.lay.addWidget(s.w);
    }
    fn start(&self) { assert!(self.f.up().is_some()); self.log.borrow_mut().push("start".into()); }
    fn stop(&self) { self.log.borrow_mut().push("stop".into()); }
    fn teardown(&self) { self.log.borrow_mut().push("teardown".into()); }
    fn as_any(&self) -> &dyn Any { self }
}
struct Okno;
impl HostBrowser for Okno {
    fn toggle_sidebar(&self, s: &str) { INFO.with(|i| i.sublist("toggle").push(s)); }
    fn update_sidebars(&self) { PRZEL.with(|p| p.set(p.get() + 1)); }
    fn open_market(&self) {}
    fn open_url_new_tab(&self, _u: &str) {}
}

fn main() {
    let home = std::env::var("USERPROFILE").or(std::env::var("HOME")).unwrap_or_default(); assert!(home.contains("Temp") || home.contains("scratchpad"), "tylko tymczasowy katalog domowy");
    let out: PathBuf = std::env::args().nth(1).expect("katalog wyników").into(); std::fs::create_dir_all(&out).unwrap(); OUT.with(|o| *o.borrow_mut() = out.clone());
    let app = app_new(&["luna".into()]); load_local_fonts(); app.setStyleSheet(&full_style());
    // --- ikony
    let mut g: Vec<&str> = GLYPHS.to_vec(); g.sort(); info("glyphs", g);
    for k in GLYPHS { for (i, c) in ["#c9c9c9", "#ffffff", "#7aa2ff", "#80ff8800"].iter().enumerate() { save(&format!("glyph_{k}_{i}"), &glyph_c(k, c).pixmap_i_i(44, 44)); } save(&format!("glyph18_{k}"), &glyph(k).pixmap_i_i(18, 18)); }
    for n in ["WhatsApp", "Messenger", "Telegram", "Instagram", "Discord", "Signal", "Claude", "Gemini", "DeepSeek", "ChatGPT", "Slack", "Teams"] {
        for (i, (c, s)) in [(None, 32), (Some("#ffffff"), 48), (Some("#80ff0000"), 17)].into_iter().enumerate() { let ic = brand_icon(n, c, s); info(&format!("brand_{n}_{i}"), ic.is_some()); if let Some(ic) = ic { save(&format!("brand_{n}_{i}"), &ic.pixmap_i_i(s, s)); } }
        save(&format!("mini_{n}"), &mini_icon(n, "").pixmap_i_i(64, 64));
    }
    save("mini_fav", &mini_icon("Google", "https://www.google.com/x").pixmap_i_i(64, 64)); save("mini_pusta", &mini_icon("", "").pixmap_i_i(64, 64)); save("mini_zolw", &mini_icon("żółw", "").pixmap_i_i(64, 64));
    for (i, n) in ["Google", "", "  żółw", "ßeta", "東京", "9gag", "Wikipedia"].iter().enumerate() { for c in [0, 5, 42, 150] { save(&format!("icon_{i}_{c}"), &make_icon(n, c).pixmap_i_i(128, 128)); } }
    for s in [18, 20, 64] { save(&format!("logo_{s}"), &logo_pixmap(s)); } for s in [16, 24, 32, 48, 64, 128, 256] { save(&format!("app_{s}"), &app_icon().pixmap_i_i(s, s)); }
    save("add_tile", &add_tile_icon().pixmap_i_i(128, 128)); save("chevron", &QPixmap::new_s(&chevron_path())); for (k, f) in ui_images() { save(&format!("ui_{k}"), &QPixmap::new_s(&f)); }
    info("dark", ["#101010", "#ffffff", "#525252"].map(|c| icon_is_dark(&glyph_c("back", c).pixmap_i_i(44, 44))).to_vec());
    // --- teksty
    info("style", full_style()); info("svg", luna_bg_svg());
    let mut v = vec![]; for x in [None, Some(0.0), Some(0.12345), Some(0.99999), Some(1.0), Some(12.345), Some(999.995), Some(1000.0), Some(1234567.5), Some(2500.5), Some(-5.5), Some(1e12)] { for c in ["$", "zł,"] { v.push(money(x, c)); } } info("money", v);
    info("size", [0.0, -1.0, 1.0, 1023.0, 1024.0, 1536.0, 1048575.0, 1048576.0, 5.25e6, 3.3e9, 9e12].map(human_size).to_vec());
    info("tip", ["", "zwykły", "<b>x</b>\n\"y\" & 'z'", "a < b", "<img src=x>"].map(plain_tip).to_vec()); info("greet", V::Null);
    // --- tło
    set_settings(Dict::new());
    for mode in ["stars", "night", "image", "solid", "gradient", "dziwny"] { settings().set("bg", mode); for (w, h) in [(800, 600), (1333, 777), (90, 13)] {
        let f = BgFrame::new(); f.w.resize_i_i(w, h); let k = bg_prepare(&f.w.size(), Some(&f)); let (c, b) = bg_entry(Some(&k)).unwrap(); save(&format!("bg_{mode}_{w}"), &c); save(&format!("blur_{mode}_{w}"), &b); info(&format!("key_{mode}_{w}"), list![k.w, k.h, k.mode, k.dpr]);
    } }
    for (i, (m, a, c, r)) in [("stars", 168, None, None), ("night", 168, None, None), ("image", 168, None, None), ("image", 80, None, None), ("solid", 168, None, None), ("gradient", 235, None, None), ("image", 168, Some("#ffffff"), None), ("image", 168, Some("#202020"), None), ("image", 168, Some("#ffffff"), Some("#103050")), ("stars", 168, Some("#fafafa"), Some("#112233")), ("gradient", 100, Some("#223344"), Some("#eeeeee"))].into_iter().enumerate() { savew(&format!("scene_{i}"), &scene(m, a, c, r).w); }
    set_glass_alpha(168); let f = scene("stars", 168, None, None); let p = bg_patch(&f, &QRect::new_i_i_i_i(100, 50, 300, 200)); pump(); savew("bgpatch", &p);
    for (i, (v, up)) in [(vec![Some(1.0), Some(2.0), Some(3.0), Some(2.5), Some(4.0)], true), (vec![Some(5.0), None, Some(4.0), Some(4.5), Some(1.0)], false), (vec![Some(2.0); 3], true), (vec![Some(1.0)], true)].into_iter().enumerate() { let (a, b) = if i % 2 == 0 { (64, 26) } else { (120, 40) }; let s = Sparkline::new(a, b); s.set_data(v, up); shot(&format!("spark_{i}"), &s.w, None); }
    for (i, ph) in [0.0, 0.3, 0.95].into_iter().enumerate() { let s = Skeleton::new(3); s.w.resize_i_i(260, 90); s.phase.set(ph); savew(&format!("skel_{i}"), &s.w); }
    // --- listy
    for sel in [-1, 1, 3, 4] { let l = row_list(sel == 3); fill(&l); if sel >= 0 { l.setCurrentRow(sel); } shot(&format!("lista_{sel}"), &l, Some((420, 420))); }
    let l = row_list(false); fill(&l); l.resize_i_i(420, 420); l.show(); pump(); let q = pf(60., 60.);
    let e = QMouseEvent::new_Type_PointF_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(5, &q, &q, &q, 0, 0, 0); { let v: QObject = *l.viewport(); app.notify(v, e) }; pump(); savew("lista_hover", &l);
    for (i, (a, b, c)) in [("history", "Brak historii", "Odwiedzone strony pojawią się tutaj."), ("download", "Pusto", "")].into_iter().enumerate() { let e = EmptyState::new(a, b, c); e.w.setStyleSheet("background:#141414"); shot(&format!("pusty_{i}"), &e.w, Some((380, 260))); }
    // --- okna
    let d = luna_dialog(); shot("dlg", &d.w, None); d.show_empty(true, Some(("Nic nie znaleziono", "Spróbuj innego słowa"))); pump(); savew("dlg_pusty", &d.w); d.show_empty(false, None); d.w.resize_i_i(500, 400); pump(); savew("dlg_maly", &d.w);
    let d = LunaDialog::new(Nil, "Bez ikony", DlgIcon::None, DlgOpts { size: (300, 200), ..DlgOpts::default() }); d.footer(vec![btn("Lewy", || ())], vec![]); shot("dlg_bez", &d.w, None);
    let d = LunaDialog::new(Nil, "Obraz", logo_pixmap(20), DlgOpts { size: (900, 700), modal: false, ..DlgOpts::default() }); shot("dlg_obraz", &d.w, None); let m = d.w.minimumSize_of(); info("dlg_size", list![d.w.width(), d.w.height(), m.0, m.1]);
    for w in QApplication::topLevelWidgets() { w.hide(); }
    info("confirm", list![inside("confirm", || luna_confirm(Nil, "Usunąć zakładkę?", "Tej operacji nie można cofnąć. Zakładka „Przykład” zniknie na wszystkich urządzeniach.", "Usuń", "trash"), true), inside("confirm2", || luna_confirm(Nil, "Pytanie", "Krótko?", "Tak", "help"), false)]);
    info("prompt", list![inside("prompt", || luna_prompt(Nil, "Zmień nazwę", "Nowa nazwa karty", "Karta żółta", "edit"), true), inside("prompt2", || luna_prompt(Nil, "Nazwa", "Podaj nazwę", "", "edit"), true)]);
    shot("about", &about_dialog(Nil, |_| ()).w, None);
    // --- pasek, podpis, ustawienia
    let n = NoticeBar::new(); n.ask("Zapisać hasło dla przyklad.pl?", vec![("Zapisz".into(), None, true), ("Nie teraz".into(), None, false)], "key"); shot("notice_ask", &n.w, Some((700, 46))); n.info("Skopiowano adres", 6000, "copy"); pump(); savew("notice_info", &n.w);
    let c = Caption::new(); c.timer.stop(); let cap = txt::CAPTIONS();
    for (i, t) in [cap.at(0).s(), cap.at(4).s(), "Dzień dobry. Od czego <u>zaczniemy</u>?".into()].iter().enumerate() { c.w.setText(t); shot(&format!("caption_{i}"), &c.w, Some((640, 60))); }
    QGraphicsOpacityEffect(c.w.graphicsEffect().0).setOpacity(0.4); pump(); savew("caption_pol", &c.w);
    for (i, on) in [false, true].into_iter().enumerate() { shot(&format!("switch_{i}"), &switch_row("Sprawdzanie pisowni", "Podkreśla błędy w polach tekstowych (polski i angielski); podpowiedzi pod prawym przyciskiem myszy.", on, |_| ()), Some((460, 90))); }
    let (w, l) = page_box("Zarządzanie funkcjami", "Wyłączone moduły nie ładują zasobów ani nie wysyłają zapytań w tle."); for i in 0..8 { l.addWidget(switch_row(&format!("Funkcja {i}"), "Opis funkcji", i % 3 == 0, |_| ())); }
    let s = scroll_page(&w); shot("strona", &s.w, Some((520, 400))); s.w.vbar().setValue(120); pump(); savew("strona_dol", &s.w);
    let e = ElideButton::new("Bardzo długi nagłówek wiadomości, który się nie zmieści\ndruga linia"); shot("elide_btn", &e.w, Some((200, 50))); let (a, b) = (e.w.sizeHint(), e.w.minimumSizeHint()); info("elide_btn", list![a.width(), a.height(), b.width(), b.height(), e.w.text()]);
    let e = ElideCheck::new("Bardzo długie zadanie do zrobienia jeszcze dziś"); shot("elide_chk", &e.w, Some((180, 30))); let (a, b) = (e.w.sizeHint(), e.w.minimumSizeHint()); info("elide_chk", list![a.width(), a.height(), b.width(), e.w.text()]);
    let e = lbl("Bardzo długi tekst etykiety, który się nie mieści", "h3"); shot("elide_lbl", &e, Some((150, 30))); let b = e.minimumSizeHint(); info("elide_lbl", list![b.width(), b.height(), e.sizeHint().width()]);
    let c = shrinkable(QComboBox::new()); c.addItems(&["Pierwsza bardzo długa pozycja", "Druga"]); shot("combo", &c, Some((120, 34))); info("combo", list![c.sizeHint().width(), c.minimumSizeHint().width()]);
    // --- ramki widgetów i panele
    let store = Store::new(); info("wcfg", store.wcfg("notes")); type Log = Rc<RefCell<Vec<String>>>; let logs: Rc<RefCell<Vec<(String, Log)>>> = Rc::default(); let l2 = logs.clone();
    ui_hooks(|h| *h.make_widget.borrow_mut() = Some(Rc::new(move |wid: &str, st: &Store, h: &WidgetHost| { let log = Log::default(); l2.borrow_mut().push((wid.into(), log.clone())); WidgetFrame::new(wid, st, h, move |f| Rc::new(Demo { f: f.weak(), log })) })));
    let ws = store.settings.sub("widgets"); for (i, w) in txt::WIDGETS().d().keys().iter().enumerate() { ws.set(w, dict! {"on" => i < 5, "side" => if i % 2 != 0 { "left" } else { "right" }, "order" => 20 - i as i64, "collapsed" => i == 1}); }
    let log = |w: &str| V::from(logs.borrow().iter().rfind(|x| x.0 == w).map(|x| x.1.borrow().clone()).unwrap_or_default());
    let host = WidgetHost::new(&store, Rc::new(Okno)); host.sync(); let names = |s: &Sidebar| V::from(s.frames().iter().map(|f| f.wid.clone()).collect::<Vec<_>>());
    for mode in ["stars", "image"] {
        store.settings.set("bg", mode); let f = BgFrame::new(); let h = QHBoxLayout::new_Widget(f.w); h.setContentsMargins(0, 0, 0, 0); h.addWidget(host.left.w); h.addStretch_i(1); h.addWidget(host.right.w); f.w.resize_i_i(760, 520); f.w.show(); wait(150); savew(&format!("panele_{mode}"), &f.w);
        if mode == "stars" { continue; }
        let both = || V::List(list![names(&host.left), names(&host.right)]); info("order", both()); let a = host.right.frames()[0].clone(); let b = host.left.frames()[0].clone(); info("log1", list![log(&a.wid), log(&b.wid)]);
        a.set_badge(12); a.toggle(); wait(400); savew("ramka_zwin", &a.w); savew("panele_zwin", &f.w); info("fold", list![a.collapsed.get(), a.body.isVisible(), a.body.maxh(), log(&a.wid)]);
        a.toggle(); wait(400); savew("ramka_rozwin", &a.w); info("unfold", list![a.collapsed.get(), a.body.height(), a.body.maxh(), log(&a.wid)]);
        info("menu", a.menu.actions().iter().map(|x| x.text()).collect::<Vec<_>>()); info("drop", [0, 60, 200, 400, 519].map(|y| host.right.drop_index(&QPoint::new_i_i(40, y))).to_vec());
        host.move_by(&a.wid, 1); wait(80); info("move", both()); host.flip(&a.wid); wait(80); info("flip", both());
        host.drop_widget(&a.wid, "right", 1); wait(80); info("drop2", both()); host.drop_widget("nieznany", "left", 0); host.drop_widget(&a.wid, "right", 1); wait(80); info("drop3", list![names(&host.left), names(&host.right), V::Dict(store.settings.sub("widgets")).deep()]);
        let l = &host.left; l.set_state(true, true); wait(500); savew("panele_szyna", &f.w); info("rail", list![l.scroll.w.isVisible(), l.w.width(), l.rail.toolTip_()]);
        l.set_state(false, true); wait(1100); savew("panele_wysun", &f.w); info("rail2", list![l.scroll.w.width(), l.w.width(), l.rail.toolTip_()]);
        l.rail.click(); host.set_active(false); info("log2", log(&a.wid)); host.set_active(true); store.set_wcfg(&a.wid, true, &dict! {"on" => false}); wait(80); let mut on: Vec<String> = host.frames().iter().map(|f| f.wid.clone()).collect(); on.sort(); info("off", list![log(&a.wid), names(&host.right), V::from(on)]);
        info("layouts", PRZEL.with(|p| p.get()));
    }
    host.left.set_user_collapsed(true); info("user", store.settings.sub("sidebar"));
    std::fs::write(out.join("info.json"), INFO.with(|i| V::from(i).dumps(Some(1)))).unwrap(); println!("rust: {} plików, dokładny zegar trzyma {}", std::fs::read_dir(&out).unwrap().count(), hires_count());
    std::process::exit(0);
}
/// Odczyty, których brak w połączeniu z Qt (przez właściwości obiektu).
trait Extra { fn maxh(&self) -> i64; fn minimumSize_of(&self) -> (i64, i64); fn toolTip_(&self) -> String; }
impl Extra for QWidget {
    fn maxh(&self) -> i64 { self.property("maximumHeight").as_i64().unwrap_or(-1) }
    fn minimumSize_of(&self) -> (i64, i64) { let p = |n: &str| self.property(n).as_i64().unwrap_or(-1); (p("minimumWidth"), p("minimumHeight")) }
    fn toolTip_(&self) -> String { self.property("toolTip").as_str().unwrap_or("").into() }
}
