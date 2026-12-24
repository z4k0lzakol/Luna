//! Tablica: płótno na jeden temat – obrazy, cytaty, linki i notatki z różnych stron obok siebie, każde z pamięcią, skąd pochodzi.
//! Leży na tym komputerze (.luna_tablica.json i folder .luna_tablica); w oknie prywatnym jej nie ma.
use crate::{pages::open_file, prelude::*, shelf::{Item, Kind, cut_line, fetch_image, from_mime, new_item, shelf_items}};
use luna_ui::btn;

unsafe extern "C" { fn l_thumb(_: *const u8, _: usize, _: i32, _: i32, _: f64) -> P; fn l_image_size(_: *const u8, _: usize) -> i64; fn l_text_height(_: *const u8, _: usize, _: i32, _: i32, _: i32) -> i32; fn l_clip(_: P, _: f64, _: f64, _: f64, _: f64); fn l_copy_mime(_: P); fn l_pixmap_save(_: P, _: *const u8, _: usize) -> i32; }
const COLORS: [(&str, &str, &str, &str); 5] = [("", "Ciemna", "#1d1d20", "#e6e6ea"), ("sand", "Piaskowa", "#e9dfc6", "#2a2418"), ("blue", "Niebieska", "#22344a", "#dbe7f4"), ("green", "Zielona", "#25382c", "#dcefe1"), ("rose", "Różowa", "#47282f", "#f6dee3")];
const MAX: usize = 400; const PAD: f64 = 14.0;

#[derive(Clone, PartialEq)]
struct Clip { it: Item, note: bool, x: f64, y: f64, w: f64, h: f64, color: String }
#[derive(Clone)]
struct Page { id: i64, name: String, clips: Vec<Clip>, /** Przesunięcie widoku i powiększenie. */ see: (f64, f64, f64) }
struct Data { pages: RefCell<Vec<Page>>, cur: Cell<i64>, next: Cell<i64>, changed: Signal }
thread_local! { /** Szerokość płótna: nowe wycinki trafiają tam, gdzie je widać. */ static WIDE: Cell<f64> = const { Cell::new(1020.0) }; static DATA: OnceCell<Rc<Data>> = const { OnceCell::new() }; static WIN: RefCell<W<Board>> = RefCell::new(W::none()); }
fn dir() -> PathBuf { data_file(".luna_tablica") }
fn file() -> PathBuf { data_file(".luna_tablica.json") }
fn path(i: &Item) -> String { if i.file.is_empty() || Path::new(&i.file).is_absolute() { i.file.clone() } else { dir().join(&i.file).to_string_lossy().into_owned() } }
fn data() -> Rc<Data> {
    DATA.with(|d| d.get_or_init(|| {
        let v = load_json(&file(), Dict::new(), true).d(); let mut top = 0; let mut seen = |i: i64| { top = top.max(i); i };
        let mut pages: Vec<Page> = v.get("pages").l().iter().filter_map(|p| p.dict()).map(|p| { let s = p.get("see").l(); Page { id: seen(p.get("id").i()), name: p.get("name").s(), see: (s.at(0).f(), s.at(1).f(), if s.at(2).f() > 0.0 { s.at(2).f().clamp(0.3, 2.5) } else { 1.0 }), clips: p.get("clips").l().iter().filter_map(|x| x.dict()).map(|x| {
            let k = x.get("k").s(); Clip { note: k == "note", it: Item { id: seen(x.get("id").i()), kind: match &k[..] { "link" => Kind::Link, "image" => Kind::Image, "file" => Kind::File, _ => Kind::Text }, text: x.get("text").s(), title: x.get("title").s(), from: x.get("from").s(), file: x.get("file").s(), ts: x.get("ts").i() }, x: x.get("x").f(), y: x.get("y").f(), w: x.get("w").f().clamp(90.0, 1600.0), h: x.get("h").f().clamp(40.0, 1600.0), color: x.get("c").s() } }).collect() } }).collect();
        if pages.is_empty() { pages.push(Page { id: seen(1), name: "Moja tablica".into(), clips: vec![], see: (0.0, 0.0, 1.0) }); }
        // pliki wycinków usuniętych w poprzednim uruchomieniu (do tej pory można było je cofnąć)
        let used: HashSet<&str> = pages.iter().flat_map(|p| p.clips.iter().map(|c| &c.it.file[..])).collect(); if file().exists() { for f in std::fs::read_dir(dir()).into_iter().flatten().flatten() { let n = f.file_name().to_string_lossy().into_owned(); if n.starts_with("obraz-") && !used.contains(&n[..]) { let _ = std::fs::remove_file(f.path()); } } }
        let cur = v.get("cur").i(); let cur = if pages.iter().any(|p| p.id == cur) { cur } else { pages[0].id }; Rc::new(Data { pages: RefCell::new(pages), cur: Cell::new(cur), next: Cell::new(top + 1), changed: Signal::new() })
    }).clone())
}
fn save() {
    let d = data(); let l: List = d.pages.borrow().iter().map(|p| V::from(dict! {"id" => p.id, "name" => &p.name[..], "see" => list![p.see.0, p.see.1, p.see.2], "clips" => p.clips.iter().map(|c| V::from(dict! {"id" => c.it.id, "k" => if c.note { "note" } else { match c.it.kind { Kind::Text => "text", Kind::Link => "link", Kind::Image => "image", Kind::File => "file" } }, "text" => &c.it.text[..], "title" => &c.it.title[..], "from" => &c.it.from[..], "file" => &c.it.file[..], "ts" => c.it.ts, "x" => c.x, "y" => c.y, "w" => c.w, "h" => c.h, "c" => &c.color[..]})).collect::<List>()})).collect();
    write_json(&file(), dict! {"pages" => l, "cur" => d.cur.get()}); d.changed.emit(());
}
fn next() -> i64 { let d = data(); d.next.replace(d.next.get() + 1) }
fn page<R>(f: impl FnOnce(&mut Page) -> R) -> R { let d = data(); let mut p = d.pages.borrow_mut(); let i = p.iter().position(|p| p.id == d.cur.get()).unwrap_or(0); f(&mut p[i]) }
fn text_height(t: &str, w: f64, px: i32, wt: i32) -> f64 { unsafe { l_text_height(t.as_ptr(), t.len(), w as i32, px, wt) as f64 } }
fn image_size(p: &str) -> (f64, f64) { let n = unsafe { l_image_size(p.as_ptr(), p.len()) }; ((n >> 32) as f64, (n & 0xffff_ffff) as f64) }
/// Rozmiar nowego wycinka według treści.
fn fit(i: &Item, note: bool) -> (f64, f64) {
    match i.kind {
        Kind::Image => { let (w, h) = image_size(&path(i)); if w < 1.0 || h < 1.0 { return (240.0, 150.0); } let k = (300.0 / w).min(320.0 / h).min(1.0).max(90.0 / w); ((w * k).max(90.0), (h * k).clamp(40.0, 900.0) + 30.0) }
        Kind::Link => (250.0, 92.0), Kind::File => (230.0, 74.0), Kind::Text if note => (230.0, 130.0), Kind::Text => (270.0, (text_height(&i.text, 270.0 - 2.0 * PAD, 14, 400) + 2.0 * PAD + 24.0).clamp(80.0, 420.0)),
    }
}
/// Wolne miejsce blisko punktu: przesuwa w prawo i w dół, aż nic nie zasłania.
fn free(p: &Page, x: f64, y: f64, w: f64, h: f64) -> (f64, f64) {
    let hit = |x: f64, y: f64| p.clips.iter().any(|c| x < c.x + c.w + 12.0 && x + w + 12.0 > c.x && y < c.y + c.h + 12.0 && y + h + 12.0 > c.y); let wide = (WIDE.get() / p.see.2 - 60.0 - w).max(0.0); for row in 0..80 { let mut c = 0.0; while c <= wide { let (a, b) = (x + c, y + row as f64 * 28.0); if !hit(a, b) { return (a, b); } c += 14.0; } } (x, y)
}
/// Dokłada wycinek w punkcie płótna (środek) albo w wolnym miejscu.
fn add(mut i: Item, note: bool, at: Option<(f64, f64)>) -> Option<i64> {
    if page(|p| p.clips.len()) >= MAX { return None; } i.id = next(); i.ts = now() as i64; let (id, (w, h)) = (i.id, fit(&i, note)); page(|p| { let (x, y) = match at { Some((x, y)) => (x - w / 2.0, y - h / 2.0), None => free(p, 30.0 - p.see.0 / p.see.2, 30.0 - p.see.1 / p.see.2, w, h) }; p.clips.push(Clip { it: i, note, x, y, w, h, color: String::new() }); }); save(); Some(id)
}
/// Wycinek z Półki: obraz dostaje własną kopię, żeby został, gdy z Półki zniknie.
fn own_copy(mut i: Item) -> Item { if i.kind == Kind::Image { let p = i.path(); if let Some(n) = std::fs::read(&p).ok().and_then(|b| crate::shelf::keep_image(&dir(), &b)) { i.file = n; } else { i.file = p; } } else if i.kind == Kind::File { i.file = i.path(); } i }

#[derive(Clone, Copy, PartialEq)] enum Grab { None, Pan, Move, Size }
class! { pub struct Board(QDialog) { d: LunaDialog, b: W<Browser>, sky: QWidget, pick: QComboBox, sel: Cell<i64>, hot: Cell<i64>, grab: Cell<Grab>, from: Cell<(f64, f64, f64, f64)>, moved: Cell<bool>, over: Cell<bool>, edit: Cell<(i64, QPlainTextEdit)>, thumbs: RefCell<HashMap<i64, (i64, Option<QPixmap>)>>, gone: RefCell<Vec<(i64, Clip)>>, save: QTimer, filling: Cell<bool> } }
impl Board {
    fn new(b: &Browser) -> Board {
        let d = LunaDialog::new(Nil, "Tablica", "board", DlgOpts { size: (1080, 720), modal: false, ..DlgOpts::default() }); d.w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true);
        let pick = QComboBox::new(); pick.setMinimumWidth(220); pick.setToolTip("Wybór tablicy"); d.head_widget(&pick, false); let sky = luna_ui::sub_widget("BoardSky", Nil); sky.setMouseTracking(true); sky.setAcceptDrops(true); sky.setFocusPolicy(11); sky.setMinimumHeight(180); d.body.addWidget_Widget_i(sky, 1); let t = QTimer::new_Object(d.w); t.setSingleShot(true); t.on_timeout(save);
        let me = Board::make(d.w, d, b.weak(), sky, pick, Cell::new(0), Cell::new(0), Cell::new(Grab::None), Cell::new((0.0, 0.0, 0.0, 0.0)), Cell::new(false), Cell::new(false), Cell::new((0, QPlainTextEdit::null())), RefCell::default(), RefCell::default(), t, Cell::new(false));
        let shelf = btn("Dodaj z Półki", bind!(me, | | me.from_shelf())); me.d.footer(vec![btn("Nowa tablica", bind!(me, | | me.new_page())), btn("Zmień nazwę", bind!(me, | | me.rename())), btn("Usuń tablicę", bind!(me, | | me.remove_page()))], vec![btn("Pokaż wszystko", bind!(me, | | me.show_all())), shelf, primary("Notatka", bind!(me, | | me.note(None)))]);
        me.fill(); pick.on_activated(bind!(me, |_i| { me.commit(); data().cur.set(V::from(me.pick.currentData()).i()); me.sel.set(0); save(); })); data().changed.connect(me.w, bind!(me, |_x| { me.fill(); me.sky.update(); }));
        sky.set_resizeEvent(bind!(me, |_e| WIDE.set(me.sky.width() as f64))); sky.set_paintEvent(bind!(me, |_e| me.paint())); sky.set_dragEnterEvent(bind!(me, |e| { me.over.set(true); e.acceptProposedAction(); me.sky.update(); })); sky.set_dragMoveEvent(bind!(me, |e| e.acceptProposedAction())); sky.set_dragLeaveEvent(bind!(me, |_e| { me.over.set(false); me.sky.update(); }));
        sky.set_dropEvent(bind!(me, |e| { me.over.set(false); e.acceptProposedAction(); let p = e.position(); me.take(&e.mimeData(), Some(me.to(p.x(), p.y()))); me.sky.update(); }));
        sky.set_mousePressEvent(bind!(me, |e| me.press(&e))); sky.set_mouseMoveEvent(bind!(me, |e| me.drag(&e))); sky.set_mouseReleaseEvent(bind!(me, |_e| if me.grab.replace(Grab::None) != Grab::None && me.moved.get() { me.thumbs.borrow_mut().remove(&me.sel.get()); save(); }));
        sky.set_mouseDoubleClickEvent(bind!(me, |e| { let p = e.position(); let i = me.at(p.x(), p.y()); if i == 0 { me.note(Some(me.to(p.x(), p.y()))); } else { me.open(i); } })); sky.set_leaveEvent(bind!(me, |_e| { me.hot.set(0); me.sky.update(); }));
        sky.set_wheelEvent(bind!(me, |e| { me.commit(); let (a, p) = (e.angleDelta(), e.position()); let (dx, dy) = (a.x() as f64, a.y() as f64); if e.modifiers() & (Qt::KeyboardModifier::ControlModifier as i64) != 0 { me.zoom((dy / 600.0).exp(), p.x(), p.y()); } else if e.modifiers() & (0x0200_0000 as i64) != 0 { me.pan(dy * 0.6, 0.0); } else { me.pan(dx * 0.6, dy * 0.6); } e.accept(); }));
        sky.set_contextMenuEvent(bind!(me, |e| { let p = e.pos(); me.menu(me.at(p.x() as f64, p.y() as f64), &e.globalPos(), me.to(p.x() as f64, p.y() as f64)); }));
        sky.set_keyPressEvent(bind!(me, |e| { let ctrl = e.modifiers() & (Qt::KeyboardModifier::ControlModifier as i64) != 0; let s = me.sel.get(); let mv = |x: f64, y: f64| { page(|p| if let Some(c) = p.clips.iter_mut().find(|c| c.it.id == s) { c.x += x; c.y += y; }); me.save.start_i(400); me.sky.update(); };
            match e.key() { k if (k == 0x0100_0007 || k == 0x0100_0003) && s > 0 => me.remove(s), k if k == 0x56 && ctrl => { let c = QGuiApplication::clipboard().mimeData(); if !c.is_null() { me.take(&c, None); } } k if k == 0x5a && ctrl => me.undo(), k if (k == Qt::Key::Key_Return || k == Qt::Key::Key_Enter) && s > 0 => me.open(s), k if k == 0x0100_0012 && s > 0 => mv(-10.0, 0.0), k if k == 0x0100_0014 && s > 0 => mv(10.0, 0.0), k if k == Qt::Key::Key_Up && s > 0 => mv(0.0, -10.0), k if k == Qt::Key::Key_Down && s > 0 => mv(0.0, 10.0), _ => e.ignore() } }));
        let m = me.clone(); me.w.on_finished(bind!(m, |_r| { m.commit(); if m.save.isActive() { m.save.stop(); save(); } })); me
    }
    fn fill(&self) { if self.filling.replace(true) { return; } let d = data(); self.pick.clear(); for p in d.pages.borrow().iter() { self.pick.addItem_s_v(&p.name, &p.id.into()); } self.pick.setCurrentIndex(self.pick.findData(&d.cur.get().into()).max(0)); self.filling.set(false); }
    fn to(&self, x: f64, y: f64) -> (f64, f64) { let s = page(|p| p.see); ((x - s.0) / s.2, (y - s.1) / s.2) }
    fn at(&self, x: f64, y: f64) -> i64 { let (x, y) = self.to(x, y); page(|p| p.clips.iter().rev().find(|c| x >= c.x && x < c.x + c.w && y >= c.y && y < c.y + c.h).map_or(0, |c| c.it.id)) }
    fn corner(&self, i: i64, x: f64, y: f64) -> bool { let (x, y) = self.to(x, y); let k = 18.0 / page(|p| p.see.2); page(|p| p.clips.iter().find(|c| c.it.id == i).is_some_and(|c| x > c.x + c.w - k && y > c.y + c.h - k)) }
    fn get(&self, i: i64) -> Option<Clip> { page(|p| p.clips.iter().find(|c| c.it.id == i).cloned()) }
    fn pan(&self, x: f64, y: f64) { page(|p| { p.see.0 += x; p.see.1 += y; }); self.save.start_i(600); self.sky.update(); }
    fn zoom(&self, k: f64, x: f64, y: f64) { page(|p| { let z = (p.see.2 * k).clamp(0.3, 2.5); let k = z / p.see.2; p.see = (x - (x - p.see.0) * k, y - (y - p.see.1) * k, z); }); self.save.start_i(600); self.sky.update(); }
    fn show_all(&self) {
        let (w, h) = (self.sky.width() as f64, self.sky.height() as f64); page(|p| { if p.clips.is_empty() { p.see = (0.0, 0.0, 1.0); return; } let f = |g: fn(&Clip) -> f64, hi: bool| p.clips.iter().map(g).fold(if hi { f64::MIN } else { f64::MAX }, if hi { f64::max } else { f64::min }); let (a, b, c, d) = (f(|c| c.x, false), f(|c| c.y, false), f(|c| c.x + c.w, true), f(|c| c.y + c.h, true)); let z = ((w - 60.0) / (c - a)).min((h - 60.0) / (d - b)).clamp(0.3, 1.0); p.see = ((w - (a + c) * z) / 2.0, (h - (b + d) * z) / 2.0, z); }); save();
    }
    fn press(&self, e: &QMouseEvent) {
        self.commit(); self.sky.setFocus(); let p = e.position(); let i = self.at(p.x(), p.y()); self.sel.set(i); self.moved.set(false); if e.button() == 2 { return self.sky.update(); } let see = page(|p| p.see); if i == 0 || e.button() == Qt::MouseButton::MiddleButton { self.grab.set(Grab::Pan); self.from.set((p.x(), p.y(), see.0, see.1)); return self.sky.update(); }
        let Some(c) = self.get(i) else { return }; let size = self.corner(i, p.x(), p.y()); self.grab.set(if size { Grab::Size } else { Grab::Move }); self.from.set(if size { (p.x(), p.y(), c.w, c.h) } else { (p.x(), p.y(), c.x, c.y) }); page(|p| if let Some(n) = p.clips.iter().position(|c| c.it.id == i) { let c = p.clips.remove(n); p.clips.push(c); }); self.sky.update();
    }
    fn drag(&self, e: &QMouseEvent) {
        let p = e.position(); let (g, f) = (self.grab.get(), self.from.get()); let (dx, dy) = (p.x() - f.0, p.y() - f.1);
        if g == Grab::None { let i = self.at(p.x(), p.y()); let c = i > 0 && self.corner(i, p.x(), p.y()); if c { self.sky.setCursor(&luna_ui::cursor(Qt::CursorShape::SizeFDiagCursor)); } else if i > 0 { hand(&self.sky); } else { self.sky.unsetCursor(); } if i != self.hot.replace(i) { self.sky.update(); } return; }
        if !self.moved.get() && dx.abs() + dy.abs() < 5.0 { return; } self.moved.set(true); let s = self.sel.get();
        page(|p| { let z = p.see.2; match g { Grab::Pan => { p.see.0 = f.2 + dx; p.see.1 = f.3 + dy; } Grab::Move => if let Some(c) = p.clips.iter_mut().find(|c| c.it.id == s) { c.x = f.2 + dx / z; c.y = f.3 + dy / z; }, _ => if let Some(c) = p.clips.iter_mut().find(|c| c.it.id == s) { c.w = (f.2 + dx / z).clamp(90.0, 1600.0); c.h = if c.it.kind == Kind::Image { ((f.3 - 30.0) * c.w / f.2 + 30.0).clamp(40.0, 1600.0) } else { (f.3 + dy / z).clamp(50.0, 1600.0) }; } } }); self.sky.update();
    }
    fn take(&self, m: &QMimeData, at: Option<(f64, f64)>) {
        let (from, title) = self.b.up().and_then(|b| b.web()).map(|v| (v.url(), v.w.title())).unwrap_or_default(); match from_mime(m, &from, &title, &dir()) { Ok(l) => for (n, i) in l.into_iter().enumerate() { let i = add(i, false, at.map(|a| (a.0 + n as f64 * 28.0, a.1 + n as f64 * 28.0))); self.told(i); }, Err(src) => if let Some(b) = self.b.up() { let me = self.weak(); fetch_image(&b, &src, &from, &title, &dir(), Rc::new(move |i| { let i = add(i, false, at); if let Some(me) = me.up() { me.told(i); } })); } }
    }
    fn told(&self, i: Option<i64>) { match i { Some(i) => self.sel.set(i), None => if let Some(b) = self.b.up() { b.notice().info(&format!("Na jednej tablicy mieści się {MAX} wycinków. Załóż kolejną."), 4000, "board"); } } self.sky.update(); }
    fn note(&self, at: Option<(f64, f64)>) { self.commit(); if let Some(i) = add(new_item(Kind::Text, "", "", "", ""), true, at) { self.sel.set(i); self.write(i); } }
    /// Pisanie wprost na wycinku; kończy je Esc albo kliknięcie obok.
    fn write(&self, i: i64) {
        self.commit(); let Some(c) = self.get(i) else { return }; let s = page(|p| p.see); let e = QPlainTextEdit::new(); e.setParent(self.sky); let col = COLORS.iter().find(|x| x.0 == c.color).unwrap_or(&COLORS[0]); e.setStyleSheet(&format!("QPlainTextEdit{{background:{};color:{};border:1px solid #efe9d8;border-radius:10px;padding:6px;font-size:{}px}}", col.2, col.3, (14.0 * s.2).round().max(9.0))); e.setPlainText(&c.it.text);
        e.setGeometry_i_i_i_i((c.x * s.2 + s.0) as i64, (c.y * s.2 + s.1) as i64, (c.w * s.2) as i64, (c.h * s.2) as i64); let me = self; self.sky.set_eventFilter(bind!(me => false, |_o, x| { let t = x.type_(); if t == QEventE::Type::KeyPress && QKeyEvent(x.0).key() == Qt::Key::Key_Escape { let me = me.weak(); single_shot(0, move || if let Some(m) = me.up() { m.commit(); m.sky.setFocus(); }); return true; } if t == QEventE::Type::FocusOut && QApplication::activePopupWidget().is_null() { let me = me.weak(); single_shot(0, move || if let Some(m) = me.up() { m.commit(); }); } false }));
        e.installEventFilter(self.sky); self.edit.set((i, e)); e.show(); e.setFocus(); e.selectAll();
    }
    fn commit(&self) {
        let (i, e) = self.edit.replace((0, QPlainTextEdit::null())); if i == 0 || !alive(e.0) { return; } let t = strip(&e.toPlainText()).to_owned(); e.hide(); e.deleteLater(); let empty = page(|p| { let Some(c) = p.clips.iter_mut().find(|c| c.it.id == i) else { return false }; if t.is_empty() && c.note { return true; } let h = text_height(&t, c.w - 2.0 * PAD, 14, 400) + 2.0 * PAD + if c.it.from.is_empty() { 0.0 } else { 24.0 }; c.it.text = t; c.h = c.h.max(h.min(700.0)); false }); if empty { page(|p| p.clips.retain(|c| c.it.id != i)); self.sel.set(0); } save();
    }
    fn open(&self, i: i64) { let (Some(c), Some(b)) = (self.get(i), self.b.up()) else { return }; if c.note { return self.write(i); } match c.it.kind { Kind::Link => self.go(&b, &c.it.text), Kind::File => open_file(&path(&c.it)), Kind::Image if !c.it.from.starts_with("http") => open_file(&path(&c.it)), _ if c.it.from.starts_with("http") => self.go(&b, &c.it.from), _ => self.write(i) } }
    fn go(&self, b: &Browser, u: &str) { b.open_url_new_tab(u, ""); b.w.raise_(); b.w.activateWindow(); }
    fn remove(&self, i: i64) { let c = page(|p| p.clips.iter().position(|c| c.it.id == i).map(|n| p.clips.remove(n))); if let Some(c) = c { self.gone.borrow_mut().push((data().cur.get(), c)); self.sel.set(0); save(); } }
    fn undo(&self) { let Some((p, c)) = self.gone.borrow_mut().pop() else { return }; let d = data(); let ok = d.pages.borrow_mut().iter_mut().find(|x| x.id == p).map(|x| x.clips.push(c.clone())).is_some(); if ok { d.cur.set(p); self.sel.set(c.it.id); save(); } }
    fn from_shelf(&self) {
        let l = shelf_items(); let Some(b) = self.b.up() else { return }; let m = &QMenu::new_Widget(self.w); if l.is_empty() { b.act(m, "shelf", "Półka jest pusta", "", false, |_| {}); } let me = self.weak();
        for x in l.iter().take(20) { let n = split_ws(if x.kind == Kind::Text || x.title.is_empty() { &x.text } else { &x.title }).join(" "); let (x, me) = (x.clone(), me.clone()); b.act(m, match x.kind { Kind::Text => "text", Kind::Link => "external", Kind::Image => "app", Kind::File => "folder" }, &cut(if n.is_empty() { "Obraz" } else { &n }, 44).replace('&', "&&"), "", true, move |_| { let i = add(own_copy(x.clone()), false, None); if let Some(m) = me.up() { m.told(i); } }); }
        if l.len() > 1 { m.addSeparator(); let me = me.clone(); b.act(m, "layers", "Dodaj wszystko", "", true, move |_| { for x in l.iter().rev() { let i = add(own_copy(x.clone()), false, None); if let Some(m) = me.up() { m.told(i); } } }); } m.exec_Point(&QCursor::pos()); m.deleteLater();
    }
    fn menu(&self, i: i64, at: &QPoint, pt: (f64, f64)) {
        let Some(b) = self.b.up() else { return }; self.sel.set(i); self.sky.update(); let m = &QMenu::new_Widget(self.w); let me = self.weak(); let on = |f: fn(&Board, i64)| { let me = me.clone(); move |_: &Browser| if let Some(m) = me.up() { f(&m, i); } };
        let Some(c) = self.get(i) else { let k = me.clone(); b.act(m, "edit", "Nowa notatka", "", true, move |_| if let Some(m) = k.up() { m.note(Some(pt)); }); let k = me.clone(); b.act(m, "paste", "Wklej", "Ctrl+V", true, move |_| if let Some(m) = k.up() { let c = QGuiApplication::clipboard().mimeData(); if !c.is_null() { m.take(&c, Some(pt)); } }); b.act(m, "back", "Cofnij usunięcie", "Ctrl+Z", !self.gone.borrow().is_empty(), on(|m, _| m.undo())); b.act(m, "fullscreen", "Pokaż wszystko", "", true, on(|m, _| m.show_all())); m.exec_Point(at); return m.deleteLater(); };
        if c.it.kind == Kind::Link { let u = c.it.text.clone(); b.act(m, "external", "Otwórz link", "", true, move |b| b.open_url_new_tab(&u, "")); } if c.it.from.starts_with("http") { let u = c.it.from.clone(); b.act(m, "back", "Otwórz stronę źródłową", "", true, move |b| b.open_url_new_tab(&u, "")); }
        if matches!(c.it.kind, Kind::Image | Kind::File) { let p = path(&c.it); let q = p.clone(); let ok = Path::new(&p).exists(); b.act(m, "app", "Otwórz plik", "", ok, move |_| open_file(&p)); b.act(m, "folder", "Pokaż w folderze", "", ok, move |_| show_in_folder(&q)); }
        if c.it.kind == Kind::Text { b.act(m, "edit", "Edytuj", "", true, on(|m, i| m.write(i))); } { let mut x = c.it.clone(); x.file = path(&x); b.act(m, "copy", "Kopiuj", "", true, move |_| unsafe { l_copy_mime(x.mime().0) }); }
        if c.it.kind != Kind::Image { let s = m.addMenu_Icon_s(&glyph("droplet"), "Kolor"); for (k, n, ..) in COLORS { let a = b.act(&s, "", n, "", true, move |_| { page(|p| if let Some(c) = p.clips.iter_mut().find(|c| c.it.id == i) { c.color = k.into(); }); save(); }); a.setCheckable(true); a.setChecked(c.color == k); } }
        let others: Vec<(i64, String)> = data().pages.borrow().iter().filter(|p| p.id != data().cur.get()).map(|p| (p.id, p.name.clone())).collect(); if !others.is_empty() { let s = m.addMenu_Icon_s(&glyph("board"), "Przenieś na tablicę"); for (id, n) in others { b.act(&s, "", &n.replace('&', "&&"), "", true, move |_| { let c = page(|p| p.clips.iter().position(|c| c.it.id == i).map(|n| p.clips.remove(n))); if let Some(c) = c { if let Some(p) = data().pages.borrow_mut().iter_mut().find(|p| p.id == id) { p.clips.push(c); } save(); } }); } }
        m.addSeparator(); b.act(m, "trash", "Usuń z Tablicy", "Del", true, on(|m, i| m.remove(i))); m.exec_Point(at); m.deleteLater();
    }
    fn new_page(&self) { self.commit(); if let Some(n) = get_text(&self.w, "Nowa tablica", "Temat, na przykład „Wakacje” albo „Remont”:", "", false).map(|n| cut(strip(&n), 60)).filter(|n| !n.is_empty()) { let id = next(); let d = data(); d.pages.borrow_mut().push(Page { id, name: n, clips: vec![], see: (0.0, 0.0, 1.0) }); d.cur.set(id); self.sel.set(0); save(); } }
    fn rename(&self) { self.commit(); let old = page(|p| p.name.clone()); if let Some(n) = get_text(&self.w, "Zmień nazwę", "Nazwa tablicy:", &old, false).map(|n| cut(strip(&n), 60)).filter(|n| !n.is_empty()) { page(|p| p.name = n); save(); } }
    fn remove_page(&self) {
        self.commit(); let (name, n) = page(|p| (p.name.clone(), p.clips.len() as i64)); if n > 0 && !luna_confirm(self.w, "Usunąć tablicę?", &format!("Tablica „{name}” i {n} {} z niej znikną na stałe.", odm(n, "wycinek", "wycinki", "wycinków")), "Usuń", "trash") { return; }
        let d = data(); { let mut p = d.pages.borrow_mut(); let c = d.cur.get(); p.retain(|p| p.id != c); if p.is_empty() { let id = d.next.replace(d.next.get() + 1); p.push(Page { id, name: "Moja tablica".into(), clips: vec![], see: (0.0, 0.0, 1.0) }); } d.cur.set(p[0].id); } self.sel.set(0); save();
    }
    fn paint(&self) {
        let p = Pt::aa(&self.sky); let (w, h) = (self.sky.width() as f64, self.sky.height() as f64); let over = self.over.get(); p.setPen_Pen(&pen(&col(if over { "#efe9d8" } else { "#26262a" }), if over { 1.8 } else { 1.0 })); p.brush("#0d0d0f"); p.drawRoundedRect(&rf(1.0, 1.0, w - 2.0, h - 2.0), 14.0, 14.0); unsafe { l_clip(p.0.0, 2.0, 2.0, w - 4.0, h - 4.0) };
        let font = |px: i64, wt: i64| { let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(px); f.setWeight(wt); p.setFont(&f); }; let (see, clips) = page(|p| (p.see, p.clips.clone())); let step = 28.0 * see.2 * if see.2 < 0.6 { 2.0 } else { 1.0 }; p.no_pen(); p.brush("#1c1c20"); let mut y = see.1.rem_euclid(step); while y < h { let mut x = see.0.rem_euclid(step); while x < w { p.drawRect(&rf(x, y, 1.5, 1.5)); x += step; } y += step; }
        if clips.is_empty() { font(17, 600); p.pen("#d8d8dc"); p.drawText_RectF_i_s(&rf(40.0, h / 2.0 - 40.0, w - 80.0, 26.0), 0x84, "Przeciągnij tu obraz, cytat albo link"); font(14, 400); p.pen("#8a8a90"); p.drawText_RectF_i_s(&rf(40.0, h / 2.0 - 8.0, w - 80.0, 48.0), 0x84 | 0x1000, "Możesz też kliknąć coś na stronie prawym przyciskiem i wybrać „Przypnij na Tablicę”. Dwuklik w pustym miejscu dodaje notatkę."); return; }
        let ratio = dpr(&self.sky); p.translate_f_f(see.0, see.1); p.scale(see.2, see.2); let (vx, vy) = ((-see.0 / see.2, -see.1 / see.2), ((w - see.0) / see.2, (h - see.1) / see.2));
        for c in &clips {
            if c.x > vy.0 || c.y > vy.1 || c.x + c.w < vx.0 || c.y + c.h < vx.1 { continue; } let r = rf(c.x, c.y, c.w, c.h); let (sel, hot) = (self.sel.get() == c.it.id, self.hot.get() == c.it.id); let (_, _, bg, fg) = *COLORS.iter().find(|x| x.0 == c.color).unwrap_or(&COLORS[0]);
            p.no_pen(); p.setBrush(&QBrush::new_Color(&rgba(0, 0, 0, 90))); p.drawRoundedRect(&rf(c.x, c.y + 4.0, c.w, c.h), 12.0, 12.0); p.setPen_Pen(&pen(&col(if sel { "#efe9d8" } else if hot { "#4a4a52" } else { "#2b2b30" }), if sel { 1.8 } else { 1.0 })); p.brush(bg); p.drawRoundedRect(&r, 12.0, 12.0);
            let src = |y: f64| { let h = host_of(&c.it.from); if !h.is_empty() { font(11, 400); p.setPen(&{ let k = col(fg); k.setAlpha(150); k }); p.drawText_RectF_i_s(&rf(c.x + PAD, y, c.w - 2.0 * PAD, 18.0), 0x81, &p.fontMetrics().elidedText(&h, Qt::TextElideMode::ElideRight, (c.w - 2.0 * PAD) as i64)); } };
            let lines = |t: &str, y: f64, px: i64, wt: i64, n: i64| { font(px, wt); p.pen(fg); let fm = p.fontMetrics(); let ww = (c.w - 2.0 * PAD) as i64; let mut y = y; let mut n = n; for par in t.split('\n') { let mut left = split_ws(par).join(" "); if left.is_empty() { n -= 1; y += px as f64 * 0.7; continue; } while !left.is_empty() && n > 0 { let l = if n == 1 { fm.elidedText(&left, Qt::TextElideMode::ElideRight, ww) } else { cut_line(&fm, &left, ww) }; p.drawText_RectF_i_s(&rf(c.x + PAD, y, ww as f64 + 2.0, px as f64 * 1.42), 0x81, &l); left = left.get(l.len()..).unwrap_or("").trim_start().to_owned(); y += px as f64 * 1.42; n -= 1; } if n <= 0 { break; } } };
            match c.it.kind {
                Kind::Image => { let want = (c.w * see.2 * ratio) as i64; let old = self.thumbs.borrow().get(&c.it.id).cloned(); let pm = match old { Some((n, pm)) if self.grab.get() != Grab::None || (n >= want && n < want * 3) => pm, _ => { let n = (want * 5 / 4).clamp(120, 2400); let k = n as f64 / c.w; let f = path(&c.it); let q = unsafe { l_thumb(f.as_ptr(), f.len(), n as i32, ((c.h - 30.0) * k) as i32, 11.0 * k) }; let v = (!q.is_null()).then_some(QPixmap(q)); self.thumbs.borrow_mut().insert(c.it.id, (if n == 2400 { i64::MAX / 4 } else { n }, v.clone())); v } };
                    match pm { Some(pm) => { p.setRenderHint(QPainterE::RenderHint::SmoothPixmapTransform); p.drawPixmap_RectF_Pixmap_RectF(&rf(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 30.0), &pm, &QRectF::new_Rect(&pm.rect())); } None => lines("Nie ma już tego obrazu na dysku.", c.y + PAD, 13, 400, 3) } src(c.y + c.h - 24.0); }
                Kind::Text => { let foot = if c.it.from.is_empty() { 0.0 } else { 24.0 }; lines(&c.it.text, c.y + PAD - 2.0, 14, 400, (((c.h - 2.0 * PAD - foot + 6.0) / 19.9) as i64).max(1)); src(c.y + c.h - 26.0); }
                Kind::Link => { let host = host_of(&c.it.text); lines(if c.it.title.is_empty() { &c.it.text } else { &c.it.title }, c.y + PAD - 2.0, 14, 600, (((c.h - 44.0) / 19.9) as i64).max(1)); p.drawPixmap_RectF_Pixmap_RectF(&rf(c.x + PAD, c.y + c.h - 26.0, 14.0, 14.0), &mini_icon(&host, &c.it.text).pixmap_i_i(28, 28), &rf(0.0, 0.0, 28.0 * ratio, 28.0 * ratio)); font(11, 400); p.setPen(&{ let k = col(fg); k.setAlpha(150); k }); p.drawText_RectF_i_s(&rf(c.x + PAD + 20.0, c.y + c.h - 28.0, c.w - 2.0 * PAD - 20.0, 18.0), 0x81, &p.fontMetrics().elidedText(&host, Qt::TextElideMode::ElideRight, (c.w - 2.0 * PAD - 20.0) as i64)); }
                Kind::File => { lines(&c.it.title, c.y + PAD - 2.0, 14, 500, (((c.h - 42.0) / 19.9) as i64).max(1)); font(11, 400); p.setPen(&{ let k = col(fg); k.setAlpha(150); k }); p.drawText_RectF_i_s(&rf(c.x + PAD, c.y + c.h - 26.0, c.w - 2.0 * PAD, 18.0), 0x81, if Path::new(&c.it.file).exists() { "Plik na tym komputerze" } else { "Tego pliku już nie ma" }); }
            }
            if sel || hot { p.setPen_Pen(&round_pen(&col(if sel { "#efe9d8" } else { "#77777d" }), 1.5)); for d in [5.0, 10.0] { p.polyline(&[(c.x + c.w - 5.0 - d, c.y + c.h - 5.0), (c.x + c.w - 5.0, c.y + c.h - 5.0 - d)]); } }
        }
    }
}
impl Browser {
    pub fn board_on(&self) -> bool { !self.private && self.feature("board") }
    pub fn show_board(&self) {
        if !self.board_on() { return self.notice().info(if self.private { "W oknie prywatnym Tablica nie działa." } else { "Tablica jest wyłączona (Ustawienia → Dodatki)." }, 3500, "board"); }
        let w = WIN.with(|w| w.borrow().up()).unwrap_or_else(|| { let w = Board::new(self); WIN.with(|x| *x.borrow_mut() = w.weak()); w }); w.w.show(); w.w.raise_(); w.w.activateWindow(); w.sky.setFocus();
    }
    pub fn close_board(&self) { if let Some(w) = WIN.with(|w| w.borrow().up()) { w.w.close(); } }
    fn pinned(&self, ok: Option<i64>) { let n = page(|p| p.name.clone()); if ok.is_none() { return self.notice().info(&format!("Tablica „{n}” jest pełna. Załóż kolejną."), 4000, "board"); } self.notice().ask(&format!("Przypięte na tablicy „{n}”."), vec![("Pokaż".into(), self.act_fn(|b| b.show_board()), false), ("OK".into(), None, false)], "board"); }
    fn page_source(&self) -> (String, String) { self.web().map(|v| (v.url(), v.w.title())).unwrap_or_default() }
    pub fn board_text(&self, t: &str) { let (u, n) = self.page_source(); self.pinned(add(new_item(Kind::Text, t, &n, &u, ""), false, None)); }
    pub fn board_link(&self, url: &str, title: &str) { let (u, _) = self.page_source(); self.pinned(add(new_item(Kind::Link, url, title, &u, ""), false, None)); }
    pub fn board_image(&self, src: &str) { let (u, n) = self.page_source(); let me = self.weak(); fetch_image(self, src, &u, &n, &dir(), Rc::new(move |i| { let i = add(i, false, None); if let Some(b) = me.up() { b.pinned(i); } })); }
    pub fn board_pixmap(&self, pm: &QPixmap) { let _ = std::fs::create_dir_all(dir()); let n = format!("obraz-{}.png", (now() * 1000.0) as i64); let p = dir().join(&n).to_string_lossy().into_owned(); if unsafe { l_pixmap_save(pm.0, p.as_ptr(), p.len()) } != 0 { let (u, t) = self.page_source(); self.pinned(add(new_item(Kind::Image, "", &t, &u, &n), false, None)); } }
}
#[doc(hidden)] pub fn test_board() -> Vec<String> { page(|p| p.clips.iter().map(|c| format!("{:?}{} „{}” z {} plik {} {}x{}", c.it.kind, if c.note { " notatka" } else { "" }, cut(&c.it.text, 30), host_of(&c.it.from), !c.it.file.is_empty() && Path::new(&path(&c.it)).exists(), c.w as i64, c.h as i64)).collect()) }
#[doc(hidden)] pub fn test_note(t: &str, color: &str) { let i = add(new_item(Kind::Text, t, "", "", ""), true, None); if let Some(i) = i { page(|p| if let Some(c) = p.clips.iter_mut().find(|c| c.it.id == i) { c.color = color.into(); }); save(); } }
