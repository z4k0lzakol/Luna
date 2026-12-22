//! Usunięty obiekt nigdy nie wraca do rejestru żywych, także gdy ma podpięte `on_destroyed` i umiera razem z rodzicem.
use luna_core::qt::*;
use std::{cell::Cell, rc::Rc};
#[test] fn usuniete_obiekty() {
    unsafe { std::env::set_var("QT_QPA_PLATFORM", "offscreen"); }
    let _a = app_new(&["t".into()]); let (n, zle) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0))); let mut all = vec![];
    for _ in 0..200 {
        let (w, o, k, wew) = (QWidget::new(), QObject::new(), QLabel::new(), QObject::new()); k.setParent(&w); wew.setParent(&k);
        for x in [w.0, o.0, k.0, wew.0] { let (n, zle) = (n.clone(), zle.clone()); QObject(x).on_destroyed(move |_| { if alive(x) { zle.set(zle.get() + 1); } n.set(n.get() + 1); }); all.push(x); }
        w.show(); k.setFocus(); w.deleteLater(); o.deleteLater();
    }
    assert!(all.iter().all(|p| alive(*p)));
    single_shot(100, QCoreApplication::quit); QApplication::exec();
    assert_eq!((n.get(), zle.get(), all.iter().filter(|p| alive(**p)).count()), (800, 0, 0), "usunięte, żywe w trakcie niszczenia, żywe po usunięciu");
}
