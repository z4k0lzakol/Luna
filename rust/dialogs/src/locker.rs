//! Blokada Luny: zasłania wszystkie okna zaćmionym Księżycem i odsłania je po PIN-ie, kolejności faz, Windows Hello albo kodzie awaryjnym.
//! Chroni przed ciekawskimi przy tym samym komputerze; nie zastępuje hasła do Windows ani szyfrowania dysku.
use crate::lockface::*;
use luna_base::{Hello, data_file, hello_verify, now, odm, screen_locked, set_screen_locked, win_id};
use luna_core::{qt::*, *};
use luna_secure::lock::{Lock, Way};
use luna_ui::*;
use std::{cell::{Cell, OnceCell, RefCell}, rc::Rc};

unsafe extern "C" {
    fn d_lock_install(_: P, _: Cb, _: Dr); fn d_lock_state(_: i32, _: i32, _: i64, _: i32); fn d_lock_touch(); fn d_lock_idle() -> i64; fn d_lock_windows(_: *mut P, _: usize) -> usize; fn d_lock_test(_: i64); fn d_focus(_: P) -> P;
}
/// Pytania do okna przeglądarki.
#[derive(Default)]
pub struct LockHooks { /** Ile kart czeka. */ pub tabs: Cell<Option<fn() -> i64>>, /** Czy coś gra (film, muzyka, rozmowa) – wtedy bezczynność nie blokuje. */ pub audible: Cell<Option<fn() -> bool>> }
thread_local! {
    static STORE: OnceCell<Rc<Lock>> = const { OnceCell::new() }; static HOOKS: LockHooks = LockHooks::default(); static SCREENS: RefCell<Vec<W<LockScreen>>> = const { RefCell::new(vec![]) }; static TIMER: Cell<QTimer> = const { Cell::new(QTimer(std::ptr::null_mut())) };
}
pub fn lock_hooks<R>(f: impl FnOnce(&LockHooks) -> R) -> R { HOOKS.with(f) }
/// Ustawienia blokady tego profilu Luny.
pub fn luna_lock() -> Rc<Lock> { STORE.with(|s| s.get_or_init(|| Lock::open(data_file(".luna_blokada.bin"))).clone()) }
fn now_i() -> i64 { now() as i64 }

/// Stosuje ustawienia: filtr klawiszy i licznik bezczynności działają tylko przy włączonej blokadzie.
pub fn lock_refresh() {
    let l = luna_lock(); let on = l.on(); if on { let (d, c, r) = pack_cb(|a| match a[0] { 1 => idle(), 2 => cover(&QWidget(a[1] as P), true), _ => { lock_luna(true); } }); unsafe { d_lock_install(d, c, r) } }
    let min = if on { l.after() } else { 0 }; unsafe { d_lock_state(screen_locked() as i32, (min > 0) as i32, min * 60_000, (on && l.with_system()) as i32) }
    let t = TIMER.with(Cell::get); let t = if alive(t.0) { t } else { let t = QTimer::new_Object(QCoreApplication::instance()); t.on_timeout(idle); TIMER.with(|x| x.set(t)); t }; if min > 0 { t.start_i(5000); } else { t.stop(); }
}
fn idle() {
    let min = luna_lock().after(); if min <= 0 || screen_locked() || !luna_lock().on() { return; } if lock_hooks(|h| h.audible.get()).is_some_and(|f| f()) { return unsafe { d_lock_touch() }; }
    if unsafe { d_lock_idle() } >= min * 60_000 { lock_luna(true); }
}
/// Przy starcie: zablokowana, jeśli tak ustawiono albo jeśli poprzednio zamknięto ją zablokowaną.
pub fn lock_at_start() { lock_refresh(); let l = luna_lock(); if l.on() && (l.at_start() || l.was_locked()) { lock_luna(true); if let Some(s) = SCREENS.with(|s| s.borrow().iter().find_map(|w| w.up())) && s.face.way.get() == Way::Hello { single_shot(700, move || if screen_locked() { s.hello(); }); } } }
/// Zasłania wszystkie okna; false – blokada nie jest włączona. `now` – od razu, bez animacji pojawiania się.
pub fn lock_luna(now: bool) -> bool {
    let l = luna_lock(); if !l.on() { return false; } if screen_locked() { return true; } set_screen_locked(true); l.set_locked(true); lock_refresh();
    let mut v = vec![std::ptr::null_mut(); 256]; let n = unsafe { d_lock_windows(v.as_mut_ptr(), v.len()) }; for w in &v[..n] { cover(&QWidget(*w), now); } true
}
fn cover(w: &QWidget, now: bool) { if screen_locked() && alive(w.0) && w.isVisible() && !SCREENS.with(|s| s.borrow().iter().any(|x| x.up().is_some_and(|x| x.over.0 == w.0))) { let s = LockScreen::new(w, now); SCREENS.with(|x| { let mut x = x.borrow_mut(); x.retain(|w| w.up().is_some()); x.push(s.weak()); }); } }
fn unlock() {
    if !screen_locked() { return; } set_screen_locked(false); luna_lock().passed(); unsafe { d_lock_touch() } lock_refresh(); for s in SCREENS.with(|s| s.take()).into_iter().filter_map(|w| w.up()) { s.open(); }
}
#[doc(hidden)] pub fn test_lock_idle(sec: i64) { unsafe { d_lock_test(sec * 1000) } }

/// Sprawdza wpis i mówi tarczy, co się stało; `ok` – po poprawnym. Skrót liczy się w osobnym wątku.
fn verify(f: &LockFace, text: String, ok: Rc<dyn Fn(Way)>) {
    let (l, way) = (luna_lock(), f.way.get()); if f.busy.get() || f.paused.get() { return; } let Some(c) = l.check(way, &text) else { return f.refuse("Ten sposób nie jest ustawiony.") }; f.busy.set(true);
    thread_local! { static NEXT: Cell<u64> = const { Cell::new(0) }; #[allow(clippy::type_complexity)] static WAIT: RefCell<Vec<(u64, Box<dyn FnOnce(bool)>)>> = const { RefCell::new(vec![]) }; }
    let id = NEXT.with(|n| { n.set(n.get() + 1); n.get() }); let me = f.weak();
    WAIT.with(|w| w.borrow_mut().push((id, Box::new(move |good| {
        let l = luna_lock(); if good { l.passed(); if screen_locked() { l.set_locked(true); } } else { l.failed(now_i()); } let Some(f) = me.up() else { return }; f.busy.set(false);
        if good { f.set_error(""); return ok(way); } let n = l.tries_left(); f.refuse(&if l.wait(now_i()) > 0 { String::new() } else { format!("{} {}", match way { Way::Pin => "To nie ten PIN.", Way::Moon => "To nie ta kolejność.", _ => "To nie ten kod." }, if n > 0 { format!("{} {n} {}.", if n == 1 { "Została" } else if n < 5 { "Zostały" } else { "Zostało" }, odm(n, "próba", "próby", "prób")) } else { "Spróbuj jeszcze raz.".into() }) }); pause(&f);
    }))));
    std::thread::spawn(move || { let good = c.run(); post(move || { let f = WAIT.with(|w| { let mut w = w.borrow_mut(); let i = w.iter().position(|x| x.0 == id)?; Some(w.remove(i).1) }); if let Some(f) = f { f(good) } }); });
}
/// Po kilku pomyłkach tarcza odlicza czas do następnej próby.
fn pause(f: &LockFace) {
    let left = luna_lock().wait(now_i()); if left <= 0 { if f.paused.replace(false) { f.set_error(""); } return; } f.paused.set(true); f.set_error(&format!("Za dużo prób. Następna za {}:{:02}.", left / 60, left % 60)); let me = f.weak(); single_shot(500, move || if let Some(f) = me.up() { pause(&f) });
}
/// Okienko Windows Hello; `ok` – po potwierdzeniu.
fn ask_hello(f: &LockFace, ok: Rc<dyn Fn(Way)>) {
    if f.busy.replace(true) { return; } f.set_error(""); f.w.update(); let win = win_id(&f.w.window()); let me = f.weak();
    thread_local! { #[allow(clippy::type_complexity)] static ONE: RefCell<Option<Box<dyn FnOnce(Hello)>>> = const { RefCell::new(None) }; }
    ONE.with(|o| *o.borrow_mut() = Some(Box::new(move |r| { let Some(f) = me.up() else { return }; f.busy.set(false); match r { Hello::Ok => { luna_lock().passed(); ok(Way::Hello) } Hello::No => f.set_error("Nie udało się potwierdzić – spróbuj jeszcze raz."), Hello::Missing => f.set_error("Windows Hello jest teraz niedostępne. Użyj innego sposobu.") } f.w.update(); })));
    std::thread::spawn(move || { let r = hello_verify(win, "Odblokuj Lunę"); post(move || { let f = ONE.with(|o| o.borrow_mut().take()); if let Some(f) = f { f(r) } }); });
}
fn hint(w: Way, l: usize) -> String { match w { Way::Pin => "Wpisz PIN".into(), Way::Moon => format!("Wybierz {l} {} w swojej kolejności", odm(l as i64, "fazę", "fazy", "faz")), Way::Hello => "Potwierdź odciskiem palca, twarzą albo PIN-em Windows".into(), Way::Code => "Wpisz kod zapisany przy włączaniu blokady".into() } }
/// Tarcza gotowa do odblokowania: sposoby, przełączanie, sprawdzanie. `title` dostaje bieżący sposób.
fn arm(f: &LockFace, title: Rc<dyn Fn(Way) -> (String, String)>, ok: Rc<dyn Fn(Way)>) {
    let l = luna_lock(); *f.ways.borrow_mut() = l.ways(); f.lost.set(l.has(Way::Code)); let me = f.clone();
    let show: Rc<dyn Fn(Way)> = Rc::new(bind!(me, |w| { me.set_way(w); me.want.set(luna_lock().len(w)); let (t, s) = title(w); me.set_text(&t, &s); pause(&me); me.w.setFocus(); }));
    { let (s, me, ok) = (show.clone(), f.clone(), ok.clone()); f.way_picked.connect(f.w, bind!(me, |w| { s(w); if w == Way::Hello { ask_hello(&me, ok.clone()); } })); } { let s = show.clone(); f.forgot.connect(f.w, move |_| s(Way::Code)); }
    { let (me, ok) = (f.clone(), ok.clone()); f.entered.connect(f.w, bind!(me, |t| verify(&me, t, ok.clone()))); } { let me = f.clone(); f.hello.connect(f.w, bind!(me, |_x| ask_hello(&me, ok.clone()))); }
    show(l.ways().first().copied().unwrap_or(Way::Code));
}

/// Widżet z klawiaturą w oknie `w`.
pub(crate) fn focus_in(w: &QWidget) -> QWidget { QWidget(unsafe { d_focus(w.0) }) }
class! {
    /// Ekran blokady na całe okno Luny.
    pub struct LockScreen(QWidget) { over: QWidget, pub face: LockFace, back: Cell<QWidget> }
}
impl LockScreen {
    fn new(over: &QWidget, at_once: bool) -> LockScreen {
        let w = sub_widget("LockScreen", *over); w.setObjectName(b"lunalock"); let face = LockFace::new(w, Way::Code); face.solid.set(true); let was = QWidget(unsafe { d_focus(over.0) });
        let me = LockScreen::make(w, *over, face.clone(), Cell::new(was)); w.set_resizeEvent(bind!(me, |_e| me.place())); { let m = me.clone(); w.set_eventFilter(bind!(m => false, |o, e| { if o.0 == m.over.0 && e.type_() == QEventE::Type::Resize { m.w.setGeometry(&m.over.rect()); m.w.raise_(); } false })); } over.installEventFilter(w);
        if !over.inherits("QDialog") && over.inherits("QWidget") && over.windowFlags() & Qt::WindowType::FramelessWindowHint != 0 { me.buttons(); }
        let title = Rc::new(|w: Way| { if w == Way::Code { return ("Kod awaryjny".to_owned(), hint(w, 0)); } let n = lock_hooks(|h| h.tabs.get()).map_or(0, |f| f()); ("Luna jest zablokowana".to_owned(), if w == Way::Hello && n > 0 { format!("{n} {}", odm(n, "karta czeka", "karty czekają", "kart czeka")) } else { hint(w, luna_lock().len(w)) }) });
        arm(&face, title, Rc::new(|w| { if w == Way::Code { luna_lock().set_on(false); } unlock(); if w == Way::Code { lock_refresh(); } }));
        w.setGeometry(&over.rect()); w.show(); w.raise_(); me.place(); face.w.setFocus();
        if at_once { face.set_shade(0.0); } else { face.set_shade(1.0); face.alpha.set(0.0); face.fade(1.0, 180, None); face.slide(0.0, 900, None); } me
    }
    fn place(&self) { self.face.w.setGeometry(&self.w.rect()); }
    /// Pasek systemowy okna jest zasłonięty, więc blokada ma własne przyciski: schowaj, powiększ, zamknij.
    fn buttons(&self) {
        let row = QHBoxLayout::new_Widget(self.w); row.setContentsMargins(0, 8, 10, 0); row.setSpacing(4); row.addStretch(); let o = self.over;
        let acts: [(&str, &str, Box<dyn Fn()>); 3] = [("min", "Zminimalizuj", Box::new(move || o.showMinimized())), ("max", "Maksymalizuj", Box::new(move || if o.isMaximized() { o.showNormal() } else { o.showMaximized() })), ("close", "Zamknij Lunę", Box::new(move || { o.close(); }))];
        for (i, t, f) in acts { let b = QToolButton::new(); b.setObjectName(b"winbtn"); b.setIcon(&glyph_c(i, "#8d8d93")); b.setIconSize(&QSize::new_i_i(18, 18)); b.setFixedSize_i_i(34, 30); b.setToolTip(t); b.setFocusPolicy(Qt::FocusPolicy::NoFocus); b.on_clicked(move |_| f()); row.addWidget_Widget_i_AlignmentFlag(b, 0, Qt::AlignmentFlag::AlignTop); }
    }
    pub fn hello(&self) { self.face.hello.emit(()); }
    /// Cień schodzi z Księżyca, a za nim odsłania się okno.
    fn open(&self) {
        let f = &self.face; f.done.set(true); f.set_text("Witaj z powrotem", ""); let me = self.weak(); let done: Rc<dyn Fn()> = Rc::new(move || if let Some(s) = me.up() { let was = s.back.get(); s.w.hide(); s.w.deleteLater(); if alive(was.0) { was.setFocus(); } });
        let a = f.weak(); f.slide(-1.0, 620, Some(Rc::new(move || if let Some(f) = a.up() { f.fade(0.0, 240, Some(done.clone())); }))); f.w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_TransparentForMouseEvents, true); self.w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_TransparentForMouseEvents, true);
    }
}

/// Prośba o potwierdzenie przed zmianą blokady; blokada wyłączona – od razu true.
pub fn confirm_identity(parent: &QWidget, why: &str) -> bool {
    if !luna_lock().on() { return true; } let d = LunaDialog::new(*parent, "Potwierdź, że to Ty", "lock", DlgOpts { size: (440, 600), ..DlgOpts::default() }); let f = LockFace::new(Nil, Way::Code); let w = d.w; let why = why.to_owned();
    arm(&f, Rc::new(move |w| (why.clone(), hint(w, luna_lock().len(w)))), Rc::new(move |_| w.accept())); d.body.addWidget_Widget_i(f.w, 1); f.w.setFocus(); let ok = d.exec(); w.deleteLater(); ok
}
/// Wybór nowego PIN-u albo kolejności faz: dwa razy to samo. None – anulowano.
pub fn choose_secret(parent: &QWidget, way: Way) -> Option<String> {
    let (title, first, again) = if way == Way::Pin { ("Ustaw PIN", ("Wybierz PIN", "Od 4 do 12 cyfr"), ("Powtórz PIN", "Jeszcze raz ten sam")) } else { ("Zamek z faz Księżyca", ("Ułóż swoją kolejność", "Od 4 do 10 faz – mogą się powtarzać"), ("Powtórz kolejność", "Jeszcze raz te same fazy")) };
    let d = LunaDialog::new(*parent, title, if way == Way::Pin { "lock" } else { "moon" }, DlgOpts { size: (440, 640), ..DlgOpts::default() }); let f = LockFace::new(Nil, way); f.set_text(first.0, first.1); d.body.addWidget_Widget_i(f.w, 1); f.w.setFocus();
    let got: Rc<RefCell<String>> = Rc::default(); let (g, me, w) = (got.clone(), f.clone(), d.w);
    f.entered.connect(f.w, bind!(me, |t| {
        if g.borrow().is_empty() {
            if weak(&t) { return me.refuse(if way == Way::Pin { "Zbyt łatwy PIN – wybierz mniej oczywisty." } else { "Zbyt prosta kolejność – użyj co najmniej dwóch faz." }); }
            *g.borrow_mut() = t; me.clear(); me.set_way(way); me.set_text(again.0, again.1); return;
        }
        if *g.borrow() == t { return w.accept(); } g.borrow_mut().clear(); me.refuse("To nie było to samo. Zacznij od początku."); me.set_text(first.0, first.1);
    }));
    let ok = d.exec(); w.deleteLater(); let s = got.borrow().clone(); (ok && !s.is_empty()).then_some(s)
}
/// Oczywiste wpisy: jeden powtórzony znak albo kolejne cyfry w górę lub w dół.
fn weak(s: &str) -> bool { let v: Vec<i64> = s.bytes().map(i64::from).collect(); [0, 1, -1].iter().any(|d| v.windows(2).all(|w| w[1] - w[0] == *d)) }

#[cfg(test)]
mod t { #[test] fn latwe() { for s in ["0000", "1234", "87654"] { assert!(super::weak(s), "{s}"); } for s in ["2580", "1123", "7391"] { assert!(!super::weak(s), "{s}"); } } }
