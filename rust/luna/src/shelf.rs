//! Półka: podręczny schowek z boku okna na obrazy, teksty, linki i pliki – wkładasz na jednej stronie, wyjmujesz na innej.
//! Zawartość leży na tym komputerze (.luna_polka.json i folder .luna_polka); w oknie prywatnym Półki nie ma.
use crate::{pages::open_file, prelude::*};

unsafe extern "C" {
    fn l_shelf_watch(_: P, _: Cb, _: Dr); fn l_mouse_down() -> i32; fn l_mime_read(_: P) -> P; fn l_mime_image(_: P, _: *const u8, _: usize) -> i32; fn l_pixmap_save(_: P, _: *const u8, _: usize) -> i32; fn l_image_kind(_: *const u8, _: usize) -> P;
    fn l_data_url(_: *const u8, _: usize, _: *mut usize) -> P; fn l_bytes(_: P) -> *const u8; fn l_bytes_free(_: P); fn l_thumb(_: *const u8, _: usize, _: i32, _: i32, _: f64) -> P; fn l_mime_make(_: i32, _: *const u8, _: usize, _: *const u8, _: usize) -> P; fn l_copy_mime(_: P); fn l_resolve(_: *const u8, _: usize, _: *const u8, _: usize) -> P; fn l_origin(_: *const u8, _: usize) -> P; fn l_clip(_: P, _: f64, _: f64, _: f64, _: f64);
}
const COPY: i64 = 1;   // Qt::CopyAction
const MAX: usize = 40; const MAX_FILE: usize = 25 << 20;
const WIDE: i64 = 132; const CARD: (f64, f64) = (108.0, 80.0); const TOP: f64 = 38.0; const GAP: f64 = 8.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Text = 0, Link = 1, Image = 2, File = 3 }
#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub id: i64, pub kind: Kind, /** Tekst albo adres linku. */ pub text: String, pub title: String, /** Strona, z której to jest. */ pub from: String, /** Plik: pełna ścieżka albo nazwa w folderze Półki. */ pub file: String, pub ts: i64 }
impl Item {
    pub(crate) fn path(&self) -> String { if self.file.is_empty() || Path::new(&self.file).is_absolute() { self.file.clone() } else { dir().join(&self.file).to_string_lossy().into_owned() } }
    fn own_file(&self) -> bool { !self.file.is_empty() && !Path::new(&self.file).is_absolute() }
    pub(crate) fn mime(&self) -> QMimeData { let p = self.path(); QMimeData(unsafe { l_mime_make(self.kind as i32, self.text.as_ptr(), self.text.len(), p.as_ptr(), p.len()) }) }
}
fn dir() -> PathBuf { data_file(".luna_polka") }
fn file() -> PathBuf { data_file(".luna_polka.json") }
struct Data { items: RefCell<Vec<Item>>, changed: Signal, next: Cell<i64> }
thread_local! { static DATA: OnceCell<Rc<Data>> = const { OnceCell::new() }; }
fn data() -> Rc<Data> {
    DATA.with(|d| d.get_or_init(|| {
        let v: Vec<Item> = load_json(&file(), List::new(), true).l().iter().filter_map(|x| x.dict()).filter_map(|x| { let kind = match &x.get("k").s()[..] { "text" => Kind::Text, "link" => Kind::Link, "image" => Kind::Image, "file" => Kind::File, _ => return None };
            Some(Item { id: x.get("id").i(), kind, text: x.get("text").s(), title: x.get("title").s(), from: x.get("from").s(), file: x.get("file").s(), ts: x.get("ts").i() }) }).collect();
        let next = v.iter().map(|x| x.id).max().unwrap_or(0) + 1; Rc::new(Data { items: RefCell::new(v), changed: Signal::new(), next: Cell::new(next) })
    }).clone())
}
fn save() {
    let d = data(); let l: List = d.items.borrow().iter().map(|x| V::from(dict! {"id" => x.id, "k" => match x.kind { Kind::Text => "text", Kind::Link => "link", Kind::Image => "image", Kind::File => "file" }, "text" => &x.text[..], "title" => &x.title[..], "from" => &x.from[..], "file" => &x.file[..], "ts" => x.ts})).collect();
    write_json(&file(), l); d.changed.emit(());
}
fn drop_file(x: &Item) { if x.own_file() { let _ = std::fs::remove_file(x.path()); } }
/// Dokłada na górę; to samo drugi raz tylko wraca na górę, najstarsze ponad limit znikają.
fn put(mut x: Item) {
    let d = data(); let mut l = d.items.borrow_mut(); let same = |a: &Item| a.kind == x.kind && a.text == x.text && if x.own_file() { std::fs::read(a.path()).ok().is_some_and(|b| std::fs::read(x.path()).is_ok_and(|c| b == c)) } else { a.file == x.file };
    if let Some(i) = l.iter().position(same) { if x.own_file() { drop_file(&x); } let old = l.remove(i); x = old; }
    x.id = d.next.replace(d.next.get() + 1); x.ts = now() as i64; l.insert(0, x); let gone: Vec<Item> = if l.len() > MAX { l.drain(MAX..).collect() } else { vec![] }; drop(l); for g in &gone { drop_file(g); } save();
}
fn remove(id: i64) { let d = data(); let x = { let mut l = d.items.borrow_mut(); l.iter().position(|x| x.id == id).map(|i| l.remove(i)) }; if let Some(x) = x { drop_file(&x); save(); } }
pub(crate) fn new_item(kind: Kind, text: &str, title: &str, from: &str, file: &str) -> Item { Item { id: 0, kind, text: text.into(), title: title.into(), from: from.into(), file: file.into(), ts: 0 } }
/// Zapisuje bajty obrazu w folderze Półki; None – to nie obraz albo za duży.
pub(crate) fn keep_image(dir: &Path, b: &[u8]) -> Option<String> {
    if b.is_empty() || b.len() > MAX_FILE { return None; } let k = take_str(unsafe { l_image_kind(b.as_ptr(), b.len()) }); if k.is_empty() { return None; } let _ = std::fs::create_dir_all(dir);
    let n = format!("obraz-{}.{}", (now() * 1000.0) as i64, if k == "jpeg" { "jpg" } else { &k }); std::fs::write(dir.join(&n), b).ok().map(|_| n)
}
/// Pierwszy obraz w przeciąganym kawałku strony.
fn img_src(html: &str) -> Option<String> { let i = html.find("<img")?; let t = &html[i..]; let t = &t[..t.find('>')?]; let j = t.find("src=")?; let t = &t[j + 4..]; let q = t.chars().next().filter(|c| *c == '"' || *c == '\'')?; let t = &t[1..]; Some(t[..t.find(q)?].replace("&amp;", "&")) }
fn is_image(p: &str) -> bool { let p = p.to_lowercase(); [".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp", ".svg", ".ico"].iter().any(|e| p.ends_with(e)) }

/// Co jest w przeciąganych albo wklejanych danych; Err – adres obrazu do pobrania.
pub(crate) fn from_mime(m: &QMimeData, from: &str, title: &str, dir: &Path) -> Result<Vec<Item>, String> {
    let mut out = vec![]; let d = json_loads(&take_str(unsafe { l_mime_read(m.0) })).unwrap_or_default();
    let (urls, html, text) = (d.get("urls").l(), d.get("html").s(), d.get("text").s()); let files: Vec<String> = urls.iter().map(|u| u.get("file").s()).filter(|f| !f.is_empty()).collect(); let tmp = std::env::temp_dir().to_string_lossy().to_lowercase().replace('\\', "/");
    if let Some(src) = img_src(&html).filter(|_| files.is_empty()) { return Err(src); }
    if !files.is_empty() { for f in files { let name = Path::new(&f).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(); if is_image(&f) && f.to_lowercase().replace('\\', "/").starts_with(&tmp) && let Some(n) = std::fs::read(&f).ok().and_then(|x| keep_image(dir, &x)) { out.push(new_item(Kind::Image, "", &name, from, &n)); } else { out.push(new_item(if is_image(&f) { Kind::Image } else { Kind::File }, "", &name, from, &f)); } } return Ok(out); }
    if d.get("image").truthy() { let _ = std::fs::create_dir_all(dir); let n = format!("obraz-{}.png", (now() * 1000.0) as i64); let p = dir.join(&n).to_string_lossy().into_owned(); if unsafe { l_mime_image(m.0, p.as_ptr(), p.len()) } != 0 { return Ok(vec![new_item(Kind::Image, "", title, from, &n)]); } }
    let link = urls.iter().map(|u| u.get("url").s()).find(|u| u.starts_with("http://") || u.starts_with("https://")); if let Some(u) = link { let t = split_ws(&text).join(" "); return Ok(vec![new_item(Kind::Link, &u, if t.is_empty() || t.starts_with("http") { "" } else { &t }, from, "")]); }
    if !strip(&text).is_empty() { out.push(new_item(Kind::Text, strip(&text), title, from, "")); } Ok(out)
}
/// Obraz ze strony: pobiera go i zapisuje w folderze; gdy się nie uda, oddaje sam link.
pub(crate) fn fetch_image(b: &Browser, src: &str, from: &str, title: &str, dir: &Path, put: Rc<dyn Fn(Item)>) {
    let sorry = || b.notice().info("Nie udało się pobrać tego obrazu.", 3500, "layers");
    if src.starts_with("data:") { let mut n = 0; let d = unsafe { l_data_url(src.as_ptr(), src.len(), &mut n) }; let f = keep_image(dir, unsafe { std::slice::from_raw_parts(l_bytes(d), n) }); unsafe { l_bytes_free(d) } return match f { Some(f) => put(new_item(Kind::Image, "", title, from, &f)), None => sorry() }; }
    let url = take_str(unsafe { l_resolve(from.as_ptr(), from.len(), src.as_ptr(), src.len()) }); if !url.starts_with("http") { return sorry(); }
    // Referer jak w przeglądarkach: obca strona widzi tylko domenę
    let (u, f, t, dir) = (url.clone(), from.to_owned(), title.to_owned(), dir.to_owned()); let org = take_str(unsafe { l_origin(from.as_ptr(), from.len()) }); let head = [("Referer", &org[..])]; b.store.http_ex(&url, if from.starts_with("http") { &head } else { &[] }, 20000, true, move |r| put(match keep_image(&dir, &r.data).filter(|_| r.err.is_none()) { Some(n) => new_item(Kind::Image, "", &t, &f, &n), None => new_item(Kind::Link, &u, &t, &f, "") }));
}
pub(crate) fn shelf_items() -> Vec<Item> { data().items.borrow().clone() }

class! {
    /// Pasek Półki nad prawą krawędzią strony.
    pub struct Shelf(QWidget) { b: W<Browser>, /** Wysunięta przez użytkownika (nie na czas przeciągania). */ pub open: Cell<bool>, out: Cell<f64>, over: Cell<bool>, hot: Cell<i64>, on_x: Cell<bool>, press: Cell<Option<(i64, i64, i64)>>, scroll: Cell<f64>, thumbs: RefCell<HashMap<i64, Option<QPixmap>>>, watch: QTimer, idle: Cell<i64>, menu: Cell<bool>, gap: Cell<i64> }
}
impl Shelf {
    fn new(b: &Browser) -> Shelf {
        let w = luna_ui::sub_widget("Shelf", b.ui.bg.w); w.setAcceptDrops(true); w.setMouseTracking(true); w.hide(); let t = QTimer::new_Object(w);
        let me = Shelf::make(w, b.weak(), Cell::new(false), Cell::new(0.0), Cell::new(false), Cell::new(-1), Cell::new(false), Cell::new(None), Cell::new(0.0), RefCell::default(), t, Cell::new(0), Cell::new(false), Cell::new(0));
        t.on_timeout(bind!(me, | | me.tick())); w.set_paintEvent(bind!(me, |_e| me.paint())); data().changed.connect(w, bind!(me, |_x| { me.fit_scroll(); me.w.update(); }));
        w.set_dragEnterEvent(bind!(me, |e| { me.over.set(true); e.acceptProposedAction(); me.w.update(); })); w.set_dragMoveEvent(bind!(me, |e| e.acceptProposedAction())); w.set_dragLeaveEvent(bind!(me, |_e| { me.over.set(false); me.w.update(); }));
        w.set_dropEvent(bind!(me, |e| { me.over.set(false); e.acceptProposedAction(); if me.press.get().is_none() { me.take(&e.mimeData()); } me.idle.set(0); me.w.update(); }));
        w.set_mouseMoveEvent(bind!(me, |e| me.moved(&e))); w.set_leaveEvent(bind!(me, |_e| { me.hot.set(-1); me.on_x.set(false); me.w.update(); }));
        w.set_mousePressEvent(bind!(me, |e| { let p = e.position().toPoint(); let i = me.at(p.x(), p.y()); if e.button() == Qt::MouseButton::LeftButton { me.press.set(Some((i, p.x(), p.y()))); } }));
        w.set_mouseReleaseEvent(bind!(me, |e| { let p = e.position().toPoint(); let (i, was) = (me.at(p.x(), p.y()), me.press.replace(None)); if was.is_none_or(|w| w.0 != i) { return; } if me.on_close(p.x(), p.y()) { return me.toggle(false); } if i >= 0 { if me.on_x(i, p.x(), p.y()) { me.drop_nr(i); } else { me.item_menu(i, &e.globalPosition().toPoint()); } } }));
        w.set_contextMenuEvent(bind!(me, |e| { let p = e.pos(); let i = me.at(p.x(), p.y()); if i >= 0 { me.item_menu(i, &e.globalPos()); } else { me.shelf_menu(&e.globalPos()); } }));
        w.set_wheelEvent(bind!(me, |e| { me.scroll.set(me.scroll.get() - e.angleDelta().y() as f64 * 0.7); me.fit_scroll(); me.w.update(); e.accept(); }));
        let k = me.clone(); w.set_eventFilter(bind!(k => false, |_o, e| { if e.type_() == QEventE::Type::Resize { k.place(); k.room(); } false })); b.ui.bg.w.installEventFilter(w); me
    }
    fn len(&self) -> usize { data().items.borrow().len() }
    fn place(&self) { let Some(b) = self.b.up() else { return }; let g = b.ui.bg.w; self.w.setGeometry_i_i_i_i(g.width() - ((WIDE + 8) as f64 * self.out.get()).round() as i64, 8, WIDE, (g.height() - 16).max(120)); }
    /// Otwarta na stałe odsuwa stronę (raz, bez ruszania układu w trakcie animacji); na czas przeciągania i w wąskim oknie leży na wierzchu.
    fn room(&self) { if let Some(b) = self.b.up() { let r = if self.open.get() && b.ui.bg.w.width() > 760 { WIDE + 8 } else { 0 }; if self.gap.replace(r) != r { b.ui.body.setContentsMargins(0, 0, r, 0); } } }
    fn slide(&self, to: f64) {
        if let Some(t) = get_attr::<Tween>(&self.w, "_wysuw") { t.stop(false); } let from = self.out.get(); if to > 0.0 { self.place(); self.w.show(); self.w.raise_(); } let (a, z) = (self.weak(), self.weak());
        let t = Tween::new(&self.w, move |k| if let Some(m) = a.up() { m.out.set(from + (to - from) * k); m.place(); }, 180, Some(Rc::new(move || if let Some(m) = z.up() && m.out.get() <= 0.0 { m.w.hide(); }))); set_attr(&self.w, "_wysuw", t.clone()); t.start();
    }
    pub fn toggle(&self, on: bool) { self.open.set(on); self.watch.stop(); self.room(); self.slide(on as i64 as f64); }
    /// Na czas przeciągania; chowa się sama chwilę po puszczeniu.
    fn peek(&self) { self.idle.set(0); if self.open.get() { return; } if !self.watch.isActive() { self.slide(1.0); self.watch.start_i(200); } }
    fn tick(&self) { let busy = unsafe { l_mouse_down() } != 0 || self.over.get() || self.w.underMouse() || self.menu.get(); self.idle.set(if busy { 0 } else { self.idle.get() + 1 }); if self.idle.get() > 8 { self.watch.stop(); if !self.open.get() { self.slide(0.0); } } }

    // --- wkładanie ---
    fn take(&self, m: &QMimeData) {
        let Some(b) = self.b.up() else { return }; let (from, title) = b.web().map(|v| (v.url(), v.w.title())).unwrap_or_default(); match from_mime(m, &from, &title, &dir()) { Ok(l) => for i in l { put(i); }, Err(src) => b.shelf_image(&src, &from, &title) }
    }
    fn drop_nr(&self, i: i64) { let id = data().items.borrow().get(i as usize).map(|x| x.id); if let Some(id) = id { remove(id); } }

    // --- mysz ---
    fn at(&self, x: i64, y: i64) -> i64 { let (x, y) = (x as f64 - 12.0, y as f64 - TOP + self.scroll.get()); if x < 0.0 || x >= CARD.0 || y < 0.0 || y as i64 - self.scroll.get() as i64 >= self.w.height() - TOP as i64 { return -1; } let i = (y / (CARD.1 + GAP)) as i64; if y - i as f64 * (CARD.1 + GAP) < CARD.1 && (i as usize) < self.len() { i } else { -1 } }
    fn on_x(&self, i: i64, x: i64, y: i64) -> bool { let t = TOP - self.scroll.get() + i as f64 * (CARD.1 + GAP); (x as f64) > 12.0 + CARD.0 - 24.0 && (y as f64) < t + 24.0 }
    fn on_close(&self, x: i64, y: i64) -> bool { y < 32 && x > WIDE - 34 }
    fn moved(&self, e: &QMouseEvent) {
        let p = e.position().toPoint(); let i = self.at(p.x(), p.y());
        if let Some((n, x, y)) = self.press.get() && n >= 0 && (p.x() - x).abs() + (p.y() - y).abs() >= QApplication::startDragDistance() { return self.drag(n); }
        let x = i >= 0 && self.on_x(i, p.x(), p.y()) || self.on_close(p.x(), p.y()); if i >= 0 || x { self.w.setCursor(&luna_ui::cursor(Qt::CursorShape::PointingHandCursor)); } else { self.w.unsetCursor(); } if (i, x) != (self.hot.get(), self.on_x.get()) { self.hot.set(i); self.on_x.set(x); self.w.update(); }
    }
    fn drag(&self, n: i64) {
        let Some(x) = data().items.borrow().get(n as usize).cloned() else { return }; let d = QDrag::new(self.w); d.setMimeData(x.mime()); let y = TOP - self.scroll.get() + n as f64 * (CARD.1 + GAP); let pm = self.w.grab_Rect(&QRect::new_i_i_i_i(12, y as i64, CARD.0 as i64, CARD.1 as i64)); d.setPixmap(&pm); d.setHotSpot(&QPoint::new_i_i(CARD.0 as i64 / 2, CARD.1 as i64 / 2));
        let me = self.clone(); d.exec_DropAction(COPY); if alive(me.w.0) { me.press.set(None); me.hot.set(-1); me.over.set(false); me.w.update(); }
    }
    fn item_menu(&self, i: i64, at: &QPoint) {
        let (Some(b), Some(x)) = (self.b.up(), data().items.borrow().get(i as usize).cloned()) else { return }; let m = &QMenu::new_Widget(b.w); let (id, path) = (x.id, x.path());
        { let x = x.clone(); b.act(m, "copy", "Kopiuj", "", true, move |b| { unsafe { l_copy_mime(x.mime().0) }; b.notice().info("Skopiowane – wklej w dowolnym miejscu (Ctrl+V).", 2500, "copy"); }); }
        match x.kind {
            Kind::Link => { let u = x.text.clone(); b.act(m, "external", "Otwórz w nowej karcie", "", true, move |b| b.open_url_new_tab(&u, "")); }
            Kind::Text => { let u = x.text.clone(); b.act(m, "search", "Szukaj w internecie", "", x.text.chars().count() < 300, move |b| b.open_url_new_tab(&(txt::ENGINES().get(&current_engine()).s() + &quote(&u, "/")), "")); }
            Kind::Image | Kind::File => { let p = path.clone(); b.act(m, "external", "Otwórz", "", Path::new(&path).exists(), move |_| open_file(&p)); let p = path.clone(); b.act(m, "folder", "Pokaż w folderze", "", Path::new(&path).exists(), move |_| show_in_folder(&p)); }
        }
        if x.from.starts_with("http") { let u = x.from.clone(); b.act(m, "back", "Wróć na stronę źródłową", "", true, move |b| b.open_url_new_tab(&u, "")); }
        m.addSeparator(); b.act(m, "trash", "Usuń z Półki", "", true, move |_| remove(id)); self.pop(m, at);
    }
    fn shelf_menu(&self, at: &QPoint) {
        let Some(b) = self.b.up() else { return }; let m = &QMenu::new_Widget(b.w); b.act(m, "paste", "Wklej ze schowka", "Ctrl+V", true, |b| if let Some(s) = b.shelf() { let c = QGuiApplication::clipboard().mimeData(); if !c.is_null() { s.take(&c); } });
        m.addSeparator(); b.act(m, "trash", "Wyczyść Półkę", "", self.len() > 0, |_| { let d = data(); let l = d.items.take(); for x in &l { drop_file(x); } save(); }); self.pop(m, at);
    }
    fn pop(&self, m: &QMenu, at: &QPoint) { self.menu.set(true); m.exec_Point(at); m.deleteLater(); if alive(self.w.0) { self.menu.set(false); self.idle.set(0); } }

    // --- rysowanie ---
    fn fit_scroll(&self) { let need = self.len() as f64 * (CARD.1 + GAP) + TOP + 6.0 - self.w.height() as f64; self.scroll.set(self.scroll.get().clamp(0.0, need.max(0.0))); }
    fn paint(&self) {
        let p = Pt::aa(&self.w); let (w, h) = (self.w.width() as f64, self.w.height() as f64); let over = self.over.get(); let font = |px: i64, wt: i64| { let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(px); f.setWeight(wt); p.setFont(&f); };
        p.setPen_Pen(&pen(&col(if over { "#efe9d8" } else { "#2f2f34" }), if over { 1.6 } else { 1.0 })); p.brush(if over { "#1a1a1d" } else { "#131315" }); p.drawRoundedRect(&rf(1.0, 1.0, w - 2.0, h - 2.0), 14.0, 14.0);
        font(12, 600); p.pen("#d8d8dc"); p.drawText_RectF_i_s(&rf(14.0, 0.0, w - 40.0, TOP - 4.0), 0x81, "Półka"); let x = self.on_x.get() && self.hot.get() < 0; p.setPen_Pen(&round_pen(&col(if x { "#ffffff" } else { "#8a8a90" }), 1.5)); for (a, b, c, d) in [(-4.0, -4.0, 4.0, 4.0), (4.0, -4.0, -4.0, 4.0)] { p.polyline(&[(w - 20.0 + a, 17.0 + b), (w - 20.0 + c, 17.0 + d)]); }
        let d = data(); let l = d.items.borrow();
        if l.is_empty() { let r = rf(12.0, TOP, CARD.0, (h - TOP - 12.0).clamp(60.0, 190.0)); p.setPen_Pen(&luna_ui::cap_pen(&col(if over { "#efe9d8" } else { "#3a3a40" }), 1.2, Qt::PenStyle::DashLine)); p.brush("transparent"); p.drawRoundedRect(&r, 12.0, 12.0); font(12, 400); p.pen("#8a8a90"); p.drawText_RectF_i_s(&rf(20.0, TOP + 6.0, CARD.0 - 16.0, r.height() - 12.0), 0x84 | 0x1000, "Przeciągnij tu obraz, zaznaczony tekst, link albo plik"); return; }
        unsafe { l_clip(p.0.0, 0.0, TOP - 2.0, w, h - TOP - 4.0) }; let dpr = crate::ext::dpr(&self.w);
        for (i, x) in l.iter().enumerate() {
            let y = TOP - self.scroll.get() + i as f64 * (CARD.1 + GAP); if y > h || y + CARD.1 < TOP { continue; } let r = rf(12.0, y, CARD.0, CARD.1); let hot = self.hot.get() == i as i64;
            p.no_pen(); p.brush(if hot { "#303035" } else { "#232327" }); p.drawRoundedRect(&r, 10.0, 10.0);
            let small = |t: &str, y: f64, lines: i64, c: &str, px: i64, wt: i64| { font(px, wt); p.pen(c); let fm = p.fontMetrics(); let mut left = split_ws(t).join(" "); let ww = CARD.0 as i64 - 18; for n in 0..lines { if left.is_empty() { break; } let line = if n == lines - 1 { fm.elidedText(&left, Qt::TextElideMode::ElideRight, ww) } else { cut_line(&fm, &left, ww) }; p.drawText_RectF_i_s(&rf(21.0, y + n as f64 * (px as f64 + 4.0), ww as f64 + 2.0, px as f64 + 4.0), 0x81, &line); left = left.get(line.len()..).unwrap_or("").trim_start().to_owned(); } };
            match x.kind {
                Kind::Image => { let pm = self.thumbs.borrow().get(&x.id).cloned(); let pm = pm.unwrap_or_else(|| { let path = x.path(); let q = unsafe { l_thumb(path.as_ptr(), path.len(), (CARD.0 * dpr) as i32, (CARD.1 * dpr) as i32, 10.0 * dpr) }; let v = (!q.is_null()).then_some(QPixmap(q)); self.thumbs.borrow_mut().insert(x.id, v.clone()); v });
                    match pm { Some(pm) => p.drawPixmap_RectF_Pixmap_RectF(&r, &pm, &QRectF::new_Rect(&pm.rect())), None => { p.drawPixmap_i_i_Pixmap(20, y as i64 + 10, &glyph_c("app", "#8a8a90").pixmap_i_i(18, 18)); small(if x.title.is_empty() { "Obraz" } else { &x.title }, y + 34.0, 2, "#b9b9bf", 11, 400); } } }
                Kind::Text => small(&x.text, y + 8.0, 4, "#d6d6da", 11, 400),
                Kind::Link => { let host = host_of(&x.text); p.drawPixmap_i_i_Pixmap(20, y as i64 + 9, &mini_icon(if x.title.is_empty() { &host } else { &x.title }, &x.text).pixmap_i_i(16, 16)); small(if x.title.is_empty() { &x.text } else { &x.title }, y + 29.0, 2, "#e4e4e8", 11, 500); small(&host, y + 59.0, 1, "#8a8a90", 10, 400); }
                Kind::File => { let ok = Path::new(&x.path()).exists(); p.drawPixmap_i_i_Pixmap(19, y as i64 + 9, &glyph_c("text", if ok { "#c9c9c9" } else { "#66666c" }).pixmap_i_i(18, 18)); small(&x.title, y + 32.0, 2, if ok { "#e4e4e8" } else { "#77777d" }, 11, 500); if !ok { small("brak pliku", y + 61.0, 1, "#8a8a90", 10, 400); } }
            }
            if hot { let (cx, cy) = (12.0 + CARD.0 - 13.0, y + 13.0); p.no_pen(); p.setBrush(&QBrush::new_Color(&rgba(12, 12, 13, if self.on_x.get() { 255 } else { 190 }))); p.drawEllipse_PointF_f_f(&pf(cx, cy), 9.0, 9.0); p.setPen_Pen(&round_pen(&col("#e6e6ea"), 1.4)); for (a, b, c, d) in [(-3.0, -3.0, 3.0, 3.0), (3.0, -3.0, -3.0, 3.0)] { p.polyline(&[(cx + a, cy + b), (cx + c, cy + d)]); } }
        }
    }
}
/// Tyle całych słów, ile mieści się w szerokości (choć jedno, w razie potrzeby urwane).
pub(crate) fn cut_line(fm: &QFontMetrics, t: &str, w: i64) -> String {
    let mut end = 0; for (i, c) in t.char_indices().chain([(t.len(), ' ')]) { if c == ' ' { if fm.horizontalAdvance(&t[..i]) > w { break; } end = i; } } if end > 0 { return t[..end].to_owned(); }
    let mut s = String::new(); for c in t.chars() { s.push(c); if fm.horizontalAdvance(&s) > w { s.pop(); break; } } s
}

impl Browser {
    /// Półka tego okna; w oknie prywatnym i po wyłączeniu funkcji – None.
    pub fn shelf(&self) -> Option<Shelf> { if self.private || !self.feature("shelf") { return None; } let s = self.s.shelf.borrow().up(); Some(s.unwrap_or_else(|| { let s = Shelf::new(self); *self.s.shelf.borrow_mut() = s.weak(); s })) }
    pub fn toggle_shelf(&self) { match self.shelf() { Some(s) => s.toggle(!s.open.get()), None => self.notice().info(if self.private { "W oknie prywatnym Półka nie działa." } else { "Półka jest wyłączona (Ustawienia → Funkcje)." }, 3500, "layers") } }
    /// Po wyłączeniu funkcji pasek znika od razu.
    pub fn apply_shelf(&self) { if self.shelf().is_none() { if let Some(s) = self.s.shelf.borrow().up() { s.open.set(false); s.room(); s.w.hide(); s.w.deleteLater(); } *self.s.shelf.borrow_mut() = W::none(); } }
    pub fn shelf_text(&self, text: &str) { let (u, t) = self.web().map(|v| (v.url(), v.w.title())).unwrap_or_default(); put(new_item(Kind::Text, text, &t, &u, "")); self.shelf_told(); }
    pub fn shelf_link(&self, url: &str, title: &str) { put(new_item(Kind::Link, url, title, &self.web().map(|v| v.url()).unwrap_or_default(), "")); self.shelf_told(); }
    fn shelf_told(&self) { if let Some(s) = self.shelf() { s.peek(); s.idle.set(0); } }
    /// Obraz ze strony: pobiera go i zapisuje na Półce; gdy się nie uda – odkłada sam link.
    pub fn shelf_image(&self, src: &str, from: &str, title: &str) { let me = self.weak(); fetch_image(self, src, from, title, &dir(), Rc::new(move |i| { put(i); if let Some(b) = me.up() { b.shelf_told(); } })); }
    pub fn shelf_pixmap(&self, pm: &QPixmap) { let _ = std::fs::create_dir_all(dir()); let n = format!("obraz-{}.png", (now() * 1000.0) as i64); let p = dir().join(&n).to_string_lossy().into_owned(); if unsafe { l_pixmap_save(pm.0, p.as_ptr(), p.len()) } != 0 { let (u, t) = self.web().map(|v| (v.url(), v.w.title())).unwrap_or_default(); put(new_item(Kind::Image, "", &t, &u, &n)); self.shelf_told(); } }
}
/// Przeciąganie nad dowolnym oknem wysuwa jego Półkę.
pub fn watch_drags() { let (d, c, r) = pack_cb(|a| if let Some(s) = window_of(&QWidget(a[0] as P)).and_then(|b| b.shelf()) { s.peek(); }); unsafe { l_shelf_watch(d, c, r) } }

#[doc(hidden)]
pub fn test_drag(w: &QWidget, json: &str, drop: bool) { unsafe extern "C" { fn l_test_drag(_: P, _: *const u8, _: usize, _: i32); } unsafe { l_test_drag(w.0, json.as_ptr(), json.len(), drop as i32) } }
#[doc(hidden)]
pub fn test_state(s: &Shelf) -> String { format!("mysz {} nad {} pod {} menu {} bezczynna {} zegar {} wysunięta {:.2}", unsafe { l_mouse_down() }, s.over.get(), s.w.underMouse(), s.menu.get(), s.idle.get(), s.watch.isActive(), s.out.get()) }
#[doc(hidden)]
pub fn test_list() -> Vec<(String, String, String, bool)> { data().items.borrow().iter().map(|x| (format!("{:?}", x.kind), x.text.clone(), x.title.clone(), !x.file.is_empty() && Path::new(&x.path()).exists())).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn obraz_z_html() { assert_eq!(img_src("<html><body><!--StartFragment--><img alt='x' src=\"https://a.pl/k.png?a=1&amp;b=2\" width=3><!--End-->").as_deref(), Some("https://a.pl/k.png?a=1&b=2")); assert_eq!(img_src("<a href='x'>y</a>"), None); assert_eq!(img_src("<img src='q"), None); }
}
