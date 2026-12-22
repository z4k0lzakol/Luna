//! Odbiorca sygnału, który został usunięty, nie „ożywa”, gdy nowy obiekt dostanie jego adres.
use luna_core::{Signal, qt::*};
use std::{cell::Cell, rc::Rc};
fn obrot() { single_shot(0, QCoreApplication::quit); QApplication::exec(); }
#[test] fn adres_uzyty_ponownie() {
    unsafe { std::env::set_var("QT_QPA_PLATFORM", "offscreen"); }
    let _a = app_new(&["t".into()]); let (zle, dobre, powtorki) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)), Cell::new(0));
    for _ in 0..300 {
        let s: Signal = Signal::new(); let o = QObject::new(); let adres = o.0; let z = zle.clone(); s.connect(&o, move |_| z.set(z.get() + 1));
        o.deleteLater(); obrot(); assert!(!alive(adres));
        let nowe: Vec<_> = (0..8).map(|_| QObject::new()).collect(); if nowe.iter().any(|x| x.0 == adres) { powtorki.set(powtorki.get() + 1); }
        let d = dobre.clone(); s.connect(&nowe[0], move |_| d.set(d.get() + 1)); s.emit(()); for x in nowe { x.deleteLater(); } obrot();
    }
    assert!(powtorki.get() > 0, "adres ani razu się nie powtórzył – test niczego nie sprawdza");
    assert_eq!((zle.get(), dobre.get()), (0, 300));
}
