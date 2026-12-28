//! Start i zamknięcie programu (`if __name__ == "__main__"` w luna.py).
use crate::prelude::*;
use std::io::Write;

thread_local! { static VIEWS: RefCell<Vec<QWebEngineView>> = const { RefCell::new(vec![]) }; }
/// Narzędzia deweloperskie: osobne okna, zamykane razem ze stronami przed końcem programu.
pub fn keep_view(v: QWebEngineView) { VIEWS.with(|l| { let mut l = l.borrow_mut(); l.retain(|x| alive(x.0)); l.push(v); }); }

/// Cały program: zwraca kod wyjścia. Kończy go zawsze `exit_process` w `main`.
fn run() -> i32 {
    prepare_process(); wait_for_previous(); install_error_guard(); ab::register_schemes(); no_vsync(); let app = app_new(&argv()); if let Some(c) = run_install_args() { return c; }
    let (urls, cmd) = (startup_urls(&argv()), startup_cmd(&argv())); let _lock = match acquire_profile(&urls, cmd) { Acquired::Locked(l) => l, Acquired::Forwarded => return 0, Acquired::Busy => { show_profile_busy(); return 0; } };
    install_crash_log(); migrate_old_data(); load_local_fonts(); QCoreApplication::setApplicationName("Luna"); QGuiApplication::setWindowIcon(&app_icon()); crate::hooks::install(); app.setStyleSheet(&full_style());
    let w = open_main(); if !smoke() { lock_at_start(); } let list: luna_base::Windows = Rc::new(|| windows().into_iter().map(|b| Rc::new(b) as Rc<dyn LunaWindow>).collect()); let _srv = listen_for_instances(&app, list.clone());
    for u in urls { w.later(300, move |b| b.open_url_new_tab(&u, "")); }   // link, którym uruchomiono Lunę (np. z innego programu)
    if !cmd.is_empty() { w.later(400, move |b| { run_instance_cmd(Rc::new(b.clone()), cmd, &list); }); }   // start z listy skoków, gdy Luna nie działała
    single_shot(1500, luna_ui::read_fonts_later); if smoke() { single_shot(12000, smoke_done); } drop(w); QApplication::exec() as i32
}
/// Główne okno; wołane też przez testy.
pub fn open_main() -> Browser { let w = Browser::new(None, false); crate::hooks::install_downloads(); w.w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true); w.w.show(); w }

fn say(s: &str) { let mut o = std::io::stdout(); let _ = writeln!(o, "{s}"); let _ = o.flush(); }
/// Budowanie wydania: start, wczytanie strony, zamknięcie (kod 0 = działa).
fn smoke_done() {
    let env = |n: &str| std::env::var(n).ok().filter(|x| !x.is_empty()); let w = windows().into_iter().next(); let mut ok = w.as_ref().is_some_and(|w| w.cur().is_some());
    let mut why = luna_secure::link::unavailable_reason(); if why.is_empty() && let Err(e) = luna_secure::link::make_cert(&"0".repeat(16)) { why = e.to_string(); } if !why.is_empty() { say(&format!("LUNA SMOKE: połączone urządzenia nie działają – {why}")); ok = false; }
    if env("LUNA_SMOKE_EXPECT_MSIX").is_some() && msix_family().is_empty() { say("LUNA SMOKE: Luna nie działa jako pakiet MSIX"); ok = false; }
    let r = format!("{} {} {}", if ok { "OK" } else { "FAIL" }, txt::VERSION, msix_family()); say(&format!("LUNA SMOKE {r}")); if let Some(p) = env("LUNA_SMOKE_REPORT") { let _ = write_text(Path::new(&p), &format!("{r}\n")); }   // wynik do pliku, gdy wyjście programu okienkowego nie dociera
    if let Some(w) = w { w.quit_all(); } CODE.with(|c| c.set(!ok as i32)); single_shot(1500, QCoreApplication::quit);
}
thread_local! { static CODE: Cell<i32> = const { Cell::new(0) }; }

/// Sprzątanie przed końcem procesu – także po panice, gdy część rzeczy już nie działa.
pub fn cleanup() {
    let quiet = |f: fn()| { let _ = std::panic::catch_unwind(f); }; quiet(clear_secret); quiet(luna_services::shutdown); quiet(|| for v in VIEWS.with(|l| l.take()) { delete_object(&v); }); quiet(close_pages);
}
pub fn main() -> ! {
    let a = argv(); if a.get(1).is_some_and(|x| x == "--luna-adblock-compile") { exit_process(ab::compiler::main(&a[2..])); }   // podproces kompilatora list
    let r = std::panic::catch_unwind(run); cleanup(); exit_process(match r { Ok(c) => c.max(CODE.with(|c| c.get())), Err(_) => 1 })
}
