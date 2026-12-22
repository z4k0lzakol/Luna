//! Odczyt systemu i multimediów Windows na żywo (tylko odczyt: nie steruje odtwarzaniem i nie wypisuje tytułów).     system PID
use luna_core::{qt::*, *};
use luna_widgets::*;
use std::{cell::RefCell, rc::Rc, time::{Duration, Instant}};
fn wait(ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { QCoreApplication::processEvents(); std::thread::sleep(Duration::from_millis(5)); } }
fn main() {
    let _app = app_new(&["luna".into()]); let pid: i64 = std::env::args().nth(1).and_then(|p| p.parse().ok()).expect("PID");
    read_system(); wait(600); let s = read_system(); let (bat, ac) = power_status(); let mut kids = child_pids(pid); kids.sort();
    let m = MediaSession::new(); let log: Rc<RefCell<Vec<&str>>> = Rc::default(); let l = log.clone();
    m.updated.connect_static(move |u| l.borrow_mut().push(match u { MediaUpdate::Empty => "pusto", MediaUpdate::Error(_) => "błąd", MediaUpdate::Playing(_) => "odtwarzacz" }));
    let ok = MediaSession::available(); m.register(); let t = Instant::now(); while log.borrow().is_empty() && t.elapsed().as_secs() < 8 { wait(20); } let first = t.elapsed().as_millis() as i64; wait(1500); m.unregister(); let n = log.borrow().len(); wait(2500); let after = log.borrow().len() - n; let kinds = log.borrow().join(","); let t = Instant::now(); drop(m);
    println!("{}", V::from(dict! {"cpu" => s.cpu, "ram" => s.ram, "bat" => s.bat, "plugged" => s.plugged, "power" => list![bat, ac], "has_battery" => has_battery(), "mem" => proc_memory(pid), "brak" => proc_memory(4_000_000_000), "dzieci" => kids, "ja" => std::process::id() as i64,
        "smtc" => dict! {"dostępne" => ok, "pierwsza_ms" => first, "rodzaje" => kinds, "po_wyrejestrowaniu" => after as i64, "koniec_ms" => t.elapsed().as_millis() as i64}}).dumps(None));
    std::process::exit(0);
}
