//! Widget usunięty, zanim ruszyło jego wyłanianie, a pod tym samym adresem powstał nowy: animacja nie może ruszyć na cudzym obiekcie
//! (awaria przy szybkim zamykaniu wielu kart – kafelki strony domowej).
use luna_core::qt::*;
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};
#[test] fn wylanianie_usunietego_widgetu() {
    let t = std::env::temp_dir().join(format!("luna_ruch_{}", std::process::id())); std::fs::create_dir_all(&t).unwrap();
    unsafe { for k in ["USERPROFILE", "HOME", "LOCALAPPDATA", "APPDATA"] { std::env::set_var(k, &t); } std::env::set_var("QT_QPA_PLATFORM", "offscreen"); }
    let _a = app_new(&["t".into()]); let okno = QWidget::new(); okno.resize_i_i(400, 300); okno.show();
    let (n, wspolne, zle, stare, nowe) = (Cell::new(0), Rc::new(Cell::new(0)), Rc::new(Cell::new(0)), RefCell::new(vec![]), RefCell::new(Vec::<QLabel>::new())); let (ws, z) = (wspolne.clone(), zle.clone());
    let zegar = QTimer::new(); zegar.on_timeout(move || {
        n.set(n.get() + 1); if n.get() > 600 { return QCoreApplication::quit(); }
        if n.get() % 2 == 1 {   // stare widgety: wyłanianie ma ruszyć za chwilę, a one znikają od razu
            for w in nowe.borrow_mut().drain(..) { if get_attr::<Tween>(&w, "_reveal").is_some() { z.set(z.get() + 1); } w.deleteLater(); }
            for _ in 0..20 { let w = QLabel::new_Widget(okno); w.show(); soft_reveal(&[**w], 4, 0, 30, 0.0); w.deleteLater(); stare.borrow_mut().push(w.0); }
        } else {   // nowe, część pod tymi samymi adresami
            for _ in 0..20 { let w = QLabel::new_Widget(okno); w.show(); if stare.borrow().contains(&w.0) { ws.set(ws.get() + 1); } nowe.borrow_mut().push(w); } stare.borrow_mut().clear();
        }
    });
    zegar.start_i(10); QApplication::exec(); let _ = std::fs::remove_dir_all(&t);
    assert!(wspolne.get() > 20, "adresy się nie powtarzają ({}) – test niczego nie sprawdza", wspolne.get()); assert_eq!(zle.get(), 0, "animacja usuniętego widgetu ruszyła na nowym ({} wspólnych adresów)", wspolne.get());
}
