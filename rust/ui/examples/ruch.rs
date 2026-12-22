//! Sprawdza animacje (wartości, czas, krzywa, zatrzymanie zegarów), przewijanie, podział, dźwięki i zwalnianie pamięci.
//! To samo robi oryginał w tests/ruch.py.     cargo run -p luna-ui --example ruch KATALOG
#![allow(non_snake_case)]
use luna_base::{set_settings, settings, Store};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{any::Any, cell::{Cell, RefCell}, path::PathBuf, rc::Rc, time::Instant};

/// Prawdziwa pętla zdarzeń przez `ms` (usuwa też obiekty po `deleteLater`).
fn wait(ms: i64) { single_shot(ms, QCoreApplication::quit); QApplication::exec(); }
type Log = Rc<RefCell<Vec<(f64, f64)>>>;
/// Zgodność przebiegu z krzywą: największa różnica między wartością a krzywą w tej samej chwili (z zapasem 3 ms na odczyt zegara).
fn off_curve(log: &Log, a: f64, b: f64, ms: f64, kind: i64) -> f64 {
    let c = QEasingCurve::new_Type(kind); let at = |t: f64| a + (b - a) * c.valueForProgress((t / ms).clamp(0.0, 1.0));
    log.borrow().iter().map(|(t, v)| { let (x, y) = (at(t - 3.0), at(t + 0.5)); let (lo, hi) = (x.min(y), x.max(y)); if *v < lo { lo - v } else if *v > hi { v - hi } else { 0.0 } }).fold(0.0, f64::max)
}
struct Nic; impl Widget for Nic { fn build(&self, f: &WidgetFrame) { f.lay.addWidget(lbl("x", "")); } fn as_any(&self) -> &dyn Any { self } }
struct Okno; impl HostBrowser for Okno { fn toggle_sidebar(&self, _: &str) {} fn update_sidebars(&self) {} fn open_market(&self) {} fn open_url_new_tab(&self, _: &str) {} }

fn main() {
    let home = std::env::var("USERPROFILE").unwrap_or_default(); assert!(home.contains("Temp") || home.contains("scratchpad"), "tylko tymczasowy katalog domowy");
    let out: PathBuf = std::env::args().nth(1).expect("katalog").into(); std::fs::create_dir_all(&out).unwrap(); let app = app_new(&["luna".into()]); app.setStyleSheet(&full_style()); set_settings(Dict::new());
    let r = Dict::new(); let times = Dict::new();
    write_sounds(&out.join("dzwieki")).unwrap(); r.set("klatka", frame_ms());
    // FluidAnimation: liczby całkowite i ułamki, trzy krzywe
    for (name, prop, a, b, ms, kind) in [("wysokosc", "maximumHeight", Num::I(0), Num::I(200), 200, 7), ("zwijanie", "maximumHeight", Num::I(173), Num::I(0), 200, 7), ("szerokosc", "maximumWidth", Num::I(0), Num::I(300), 300, 6), ("krycie", "opacity", Num::F(1.0), Num::F(0.0), 380, 19)] {
        let w = QWidget::new(); let eff = QGraphicsOpacityEffect::new_Object(w); w.setGraphicsEffect(eff); let t: QObject = if prop == "opacity" { **eff } else { *w };
        let an = FluidAnimation::new(&t, prop, &w); an.set_duration(ms); an.set_easing(kind); an.set_start(a); an.set_end(b); let log = Log::default(); let t0 = Rc::new(Cell::new(Instant::now())); let end = Rc::new(Cell::new((0, 0.0)));
        let (l, t1) = (log.clone(), t0.clone()); an.value_changed.connect(w, move |v| l.borrow_mut().push((t1.get().elapsed().as_secs_f64() * 1000.0, v))); let (e, t1) = (end.clone(), t0.clone()); an.finished.connect(w, move |_| e.set((e.get().0 + 1, t1.get().elapsed().as_secs_f64() * 1000.0)));
        t0.set(Instant::now()); an.start(); let held = hires_count(); wait(ms + 150);
        let v = log.borrow().clone(); r.set(name, list![v[0].1, v[v.len() - 1].1, end.get().0, an.running(), t.property(prop).as_f64(), held, hires_count()]); times.set(name, list![end.get().1, v.len()]);
        let max = off_curve(&log, a.f(), b.f(), ms as f64, kind); let tol = if prop == "opacity" { 1e-9 } else { 0.5000001 }; println!("{name}: {} klatek, koniec po {:.0} ms, odchyłka od krzywej {max:.4}", v.len(), end.get().1); assert!(max <= tol, "{name}: krzywa");
    }
    // przerwanie: bez sygnału końca; usunięty cel; wyłączone animacje
    let w = QWidget::new(); let an = FluidAnimation::new(&w, "maximumHeight", &w); let n = Rc::new(Cell::new(0)); let m = n.clone(); an.finished.connect(w, move |_| m.set(m.get() + 1)); an.set_end(100i64); an.start(); wait(60); an.stop(); wait(300); r.set("stop", list![n.get(), an.running(), hires_count()]);
    settings().sub("features").set("animations", false); an.start(); r.set("wylaczone", list![n.get(), an.running(), w.property("maximumHeight").as_i64()]); let k = Rc::new(RefCell::new(vec![])); let k2 = k.clone(); let tw = Tween::new(&w, move |v| k2.borrow_mut().push(v), 200, None); tw.start(); r.set("tween_wyl", list![k.borrow().clone(), tw.running()]);
    settings().sub("features").set("animations", true);
    let host = QObject::new(); let t = QWidget::new(); let an = FluidAnimation::new(&t, "maximumHeight", &host); an.set_end(100i64); an.start(); t.deleteLater(); wait(60); r.set("cel_usuniety", list![an.running(), hires_count()]);
    let p = QWidget::new(); let an = FluidAnimation::new(&p, "maximumHeight", &p); an.set_duration(100); an.set_end(100i64); an.start(); p.deleteLater(); wait(40); let a = hires_count(); wait(1700); r.set("okno_usuniete", list![a, hires_count()]);
    // Tween
    let log = Log::default(); let l = log.clone(); let t0 = Instant::now(); let d = Rc::new(Cell::new(0)); let d2 = d.clone(); let tw = Tween::new(&w, move |v| l.borrow_mut().push((t0.elapsed().as_secs_f64() * 1000.0, v)), 280, Some(Rc::new(move || d2.set(d2.get() + 1)))); tw.start(); wait(420);
    let v = log.borrow().clone(); r.set("tween", list![v[0].1, v[v.len() - 1].1, d.get(), tw.running(), hires_count()]); assert!(off_curve(&log, 0.0, 1.0, 280.0, 6) < 1e-9, "tween: krzywa");
    tw.start(); wait(50); tw.stop(true); r.set("tween_koniec", list![log.borrow().last().unwrap().1, d.get(), tw.running(), hires_count()]); tw.stop(true); r.set("tween_drugi", d.get());
    // podział ekranu
    for (i, sizes) in [vec![1, 1], vec![300, 500, 1]].into_iter().enumerate() { let s = QSplitter::new(); for _ in &sizes { s.addWidget(QWidget::new()); } s.resize_i_i(811, 300); s.show(); wait(30); s.set_sizes(&sizes); animate_split(&s, 300); let first = s.sizes(); wait(420); r.set(&format!("podzial{i}"), list![first, s.sizes(), hires_count()]); s.hide(); }
    // zjeżdżający obraz poprzedniego widoku
    let tab = QWidget::new(); let lay = QVBoxLayout::new_Widget(tab); lay.setContentsMargins(0, 0, 0, 0); let sp = QSplitter::new(); let (a, b) = (QWidget::new(), QWidget::new()); sp.addWidget(a); sp.addWidget(b); lay.addWidget(sp); tab.resize_i_i(800, 300); let pm = QPixmap::new_i_i(800, 300); pm.fill_Color(&col("#ff0000"));
    wipe_split(&tab, &sp, &b, &pm, 380); r.set("zjazd_ukryty", tab.has_child("QLabel")); tab.show(); wait(30); wipe_split(&tab, &sp, &b, &pm, 380); let red = || { let i = tab.grab().toImage(); (0..800).filter(|x| i.pixelColor_i_i(*x, 150).red() > 128).count() };
    let full = red(); wait(450); let mid = red(); wait(260); r.set("zjazd", list![full, tab.has_child("QLabel"), red(), hires_count()]); times.set("zjazd_srodek", mid);
    // wyłanianie po kolei
    let v: Vec<QWidget> = (0..3).map(|i| { let w = QWidget::new(); if i != 1 { w.show(); } w }).collect(); wait(30); soft_reveal(&v, 40, 55, 260, 0.0); let on = || v.iter().map(|w| !w.graphicsEffect().is_null()).collect::<Vec<_>>(); let a = on(); wait(600); r.set("wylanianie", list![a, on(), hires_count()]);
    // przewijanie kółkiem
    let inner = QWidget::new(); inner.setFixedSize_i_i(200, 3000); let s = scroll_page(&inner); s.w.resize_i_i(220, 400); s.w.show(); wait(30); let sb = s.w.vbar(); let wheel = |d: i64, ctrl: bool| { let q = pf(50., 50.); let e = QWheelEvent::new(&q, &q, &QPoint::new_i_i(0, 0), &QPoint::new_i_i(0, d), 0, if ctrl { 0x04000000 } else { 0 }, 0, false); app.notify(s.w.viewport(), e); };
    let mut v = vec![]; wheel(-120, false); v.push(sb.value()); wait(300); v.push(sb.value()); for _ in 0..3 { wheel(-120, false); wait(30); } wait(300); v.push(sb.value()); wheel(1200, false); wait(300); v.push(sb.value()); wheel(-100000, false); wait(300); v.push(sb.value()); wheel(120, true); wait(50); v.push(sb.value()); r.set("kolko", v); r.set("kolko_stop", list![s.anim().is_some_and(|a| a.running()), hires_count()]);
    // podpis, szkielet, pasek
    let c = Caption::new(); let first = c.w.text(); c.next(); let hidden = c.phase() == Phase::Idle; c.w.show(); let on = c.timer.isActive(); c.next(); c.next(); wait(420); let swapped = c.w.text() == c.pool()[1] && c.phase() == Phase::In; wait(420); let end = c.phase() == Phase::Idle; c.w.hide();
    r.set("podpis", list![first == c.pool()[0], hidden, on, swapped, end, c.timer.isActive(), c.pool().len(), hires_count()]); r.set("powitania", (0..24).map(Caption::greeting).collect::<Vec<_>>());
    let k = Skeleton::new(3); k.w.show(); wait(170); let moved = k.phase.get() > 0.0; let on = k.t.isActive(); k.w.hide(); r.set("szkielet", list![moved, on, k.t.isActive(), k.w.height()]);
    let n = NoticeBar::new(); let clicks = Rc::new(Cell::new(0)); let c2 = clicks.clone(); n.info("a", 80, "key"); let a = n.w.isVisible(); wait(160); let b = n.w.isVisible(); n.info("a", 80, "key"); n.ask("b", vec![("x".into(), Some(Rc::new(move || c2.set(c2.get() + 1))), true)], "key"); wait(160); let still = n.w.isVisible(); QPushButton(n.btns.itemAt(0).widget().0).click(); r.set("pasek", list![a, b, still, n.w.isVisible(), clicks.get(), n.btns.count()]);
    // pamięć: usunięte ramki i okna nie zostają w pamięci
    let store = Store::new(); store.settings.set("bg", "stars"); let host = WidgetHost::new(&store, Rc::new(Okno)); let mut weak = vec![]; let mut dw = vec![];
    for _ in 0..50 { let f = WidgetFrame::new("notes", &store, &host, |_| Rc::new(Nic)); let g = f.clone(); let _keep = f.guard(move |_: i64| { let _ = &g; }); f.toggle(); weak.push(f.weak()); f.shutdown(); f.w.deleteLater(); let d = confirm_dialog(Nil, "a", "b", "c", "help"); dw.push(d.weak()); d.w.deleteLater(); let b = BgFrame::new(); b.w.deleteLater(); let c = Caption::new(); c.w.deleteLater(); let e = ElideButton::new("x"); e.w.deleteLater(); }
    wait(50); println!("zostało w pamięci: ramek {}, okien {}, all_frames {}", weak.iter().filter(|w| w.up().is_some()).count(), dw.iter().filter(|w| w.up().is_some()).count(), all_frames().len()); assert!(weak.iter().all(|w| w.up().is_none()) && dw.iter().all(|w| w.up().is_none()) && all_frames().is_empty(), "wyciek"); wait(1900); assert_eq!(hires_count(), 0);
    std::fs::write(out.join("ruch.json"), V::Dict(r).dumps(Some(1))).unwrap(); std::fs::write(out.join("czasy.json"), V::Dict(times).dumps(None)).unwrap(); println!("rust: gotowe"); std::process::exit(0);
}
