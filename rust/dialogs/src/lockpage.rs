//! Ustawienia → Blokada: sposoby odblokowania, kiedy Luna blokuje się sama, kod awaryjny.
use crate::{hooks::*, kit::*, locker::*, settings::SettingsDialog};
use luna_base::hello_available;
use luna_core::qt::*;
use luna_secure::lock::{Way, new_code};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};

const TIMES: [(i64, &str); 8] = [(0, "Nigdy"), (1, "Po minucie"), (2, "Po 2 minutach"), (5, "Po 5 minutach"), (10, "Po 10 minutach"), (15, "Po 15 minutach"), (30, "Po 30 minutach"), (60, "Po godzinie")];

pub(crate) fn page_lock(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Blokada Luny", "Zasłania karty, gdy odchodzisz od komputera. Chroni przed ciekawskimi, którzy siądą przy Twoim komputerze – nie zastępuje hasła do Windows ani szyfrowania dysku."); let win = dlg.w; let b = dlg.browser.clone(); let sure = Rc::new(Cell::new(false));   // potwierdzona tożsamość – raz na otwarcie ustawień
    let ask: Rc<dyn Fn() -> bool> = { let s = sure.clone(); Rc::new(move || { if !s.get() { s.set(confirm_identity(&win, "Zmieniasz ustawienia blokady")); } s.get() }) };
    l.addSpacing(18);
    let redraw: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::default(); let again = { let r = redraw.clone(); move || { lock_refresh(); let f = r.borrow().clone(); if let Some(f) = f { f() } } };
    let quiet = Rc::new(Cell::new(false));   // przełączniki ustawiane przez samą stronę nie wywołują zmian

    let main = { let (ask, again, q) = (ask.clone(), again.clone(), quiet.clone()); switch(luna_lock().on(), move |on| {
        if q.get() { return; } let k = luna_lock();
        if on { if k.ways().is_empty() { if let Some(way) = pick_way(&win) { add_way(&win, way); } } } else if ask() { k.set_on(false); }
        again();
    }) };
    add_row(&l, row("Włącz blokadę", "Domyślnie wyłączona. Przy włączaniu wybierzesz sposób odblokowania i dostaniesz kod awaryjny.", main));
    let lock_now = main_btn(push("Zablokuj", { let b = b.clone(); move || { win.accept(); let b = b.clone(); single_shot(120, move || if !lock_luna(false) { b.notice().info("Blokada jest wyłączona.", 3000, "lock"); }); } })); let now_row = row("Zablokuj teraz", "Skrót: Ctrl+Alt+B. Znajdziesz to też w menu Luny.", lock_now); add_row(&l, now_row);

    section(&l, "Sposoby odblokowania", "Możesz ustawić jeden albo kilka naraz – na ekranie blokady wybierzesz, którego użyć.");
    let secret = |way: Way, title: &str, desc: &str| {
        let h = hbox(8); let c = QWidget::new(); c.setObjectName(b"clear"); c.setLayout(h); h.setContentsMargins(0, 0, 0, 0);
        let set = push("Ustaw…", { let (ask, again) = (ask.clone(), again.clone()); move || if ask() { add_way(&win, way); again(); } });
        let del = push("Usuń", { let (ask, again) = (ask.clone(), again.clone()); move || if ask() { drop_way(&win, way); again(); } }); h.addWidget(set); h.addWidget(del); add_row(&l, row(title, desc, c)); (set, del)
    };
    let pin = secret(Way::Pin, "PIN", "Od 4 do 12 cyfr, z klawiatury albo myszką."); let moon = secret(Way::Moon, "Zamek z faz Księżyca", "Klikasz fazy w kolejności, którą znasz tylko Ty (albo klawisze 1–8).");
    let hello = { let (ask, again, q) = (ask.clone(), again.clone(), quiet.clone()); switch(luna_lock().has(Way::Hello), move |on| { if q.get() { return; } if ask() { if on { add_way(&win, Way::Hello); } else { drop_way(&win, Way::Hello); } } again(); }) };
    let hello_row = row("Windows Hello", if cfg!(windows) { "Odcisk palca, twarz albo PIN Windows – to, co masz ustawione w systemie." } else { "Odcisk palca i twarz działają tylko w Windows." }, hello); add_row(&l, hello_row); let can = Rc::new(Cell::new(luna_lock().has(Way::Hello)));
    if cfg!(windows) { let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || { let _ = tx.send(hello_available()); }); let t = QTimer::new_Object(win); let (c, a) = (can.clone(), again.clone()); t.on_timeout(move || match rx.try_recv() { Ok(ok) => { t.stop(); c.set(ok || c.get()); a(); } Err(std::sync::mpsc::TryRecvError::Disconnected) => t.stop(), _ => {} }); t.start_i(120); }

    section(&l, "Kiedy blokować", "");
    let after = QComboBox::new(); let cur = luna_lock().after(); for (m, t) in TIMES { after.addItem_s_v(t, &m.into()); } after.setCurrentIndex(TIMES.iter().position(|t| t.0 == cur).unwrap_or(3) as i64);
    { let (ask, again, q) = (ask.clone(), again.clone(), quiet.clone()); after.on_currentIndexChanged(move |i| { if q.get() { return; } if ask() { luna_lock().set_after(TIMES[(i.max(0) as usize).min(TIMES.len() - 1)].0); } again(); }); }
    let r_after = row("Gdy nic nie robisz", "Film, muzyka i rozmowa liczą się jak używanie Luny.", in_column(after)); add_row(&l, r_after);
    let toggle = |on: bool, set: fn(bool)| { let (ask, again, q) = (ask.clone(), again.clone(), quiet.clone()); switch(on, move |on| { if q.get() { return; } if ask() { set(on); } again(); }) };
    let start = toggle(luna_lock().at_start(), |on| luna_lock().set_at_start(on)); let r_start = row("Po uruchomieniu Luny", "Luna zamknięta w stanie blokady i tak uruchomi się zablokowana.", start); add_row(&l, r_start);
    let sys = toggle(luna_lock().with_system(), |on| luna_lock().set_with_system(on)); let r_sys = row("Razem z Windows", "Gdy blokujesz komputer (Win+L) albo go usypiasz.", sys); if cfg!(windows) { add_row(&l, r_sys); } else { r_sys.hide(); }

    section(&l, "Na wszelki wypadek", "");
    let code = push("Nowy kod…", { let ask = ask.clone(); move || if ask() { new_recovery(&win); } }); let r_code = row("Kod awaryjny", "Odblokuje Lunę, gdy zapomnisz PIN-u albo kolejności. Po jego użyciu blokada się wyłącza. Nowy kod unieważnia poprzedni.", code); add_row(&l, r_code);

    let fill: Rc<dyn Fn()> = Rc::new(move || {
        if !alive(main.0) { return; } let k = luna_lock(); let on = k.on(); quiet.set(true); main.setChecked(on); hello.setChecked(k.has(Way::Hello)); start.setChecked(k.at_start()); sys.setChecked(k.with_system()); after.setCurrentIndex(TIMES.iter().position(|t| t.0 == k.after()).unwrap_or(3) as i64); quiet.set(false);
        for (way, (set, del)) in [(Way::Pin, pin), (Way::Moon, moon)] { set.setText(if k.has(way) { "Zmień…" } else { "Ustaw…" }); del.setVisible(k.has(way)); }
        hello_row.setEnabled(can.get()); for r in [now_row, r_after, r_start, r_sys, r_code] { r.setEnabled(on); }
    });
    fill(); *redraw.borrow_mut() = Some(fill); l.addStretch(); scroll_page(&w)
}

/// Pierwsze włączenie: czym odblokowywać.
fn pick_way(parent: &QWidget) -> Option<Way> {
    let d = LunaDialog::new(*parent, "Jak chcesz odblokowywać Lunę?", "lock", DlgOpts { size: (560, 300), subtitle: "Pozostałe sposoby możesz dodać później w tym samym miejscu.", ..DlgOpts::default() }); let got = Rc::new(Cell::new(None)); let row = hbox(12); let w = d.w;
    let mut v = vec![(Way::Pin, "grid", "PIN", "Od 4 do 12 cyfr"), (Way::Moon, "moon", "Fazy Księżyca", "Własna kolejność faz")]; if cfg!(windows) { v.push((Way::Hello, "eye", "Windows Hello", "Odcisk palca lub twarz")); }
    for (way, icon, name, tip) in v { let b = QToolButton::new(); b.setObjectName(b"moonpick"); b.setText(name); b.setToolTip(tip); b.setToolButtonStyle(3); b.setIcon(&glyph_c(icon, "#ececec")); b.setIconSize(&QSize::new_i_i(44, 44)); b.setMinimumSize_i_i(150, 116); hand(&b); let g = got.clone(); b.on_clicked(move |_| { g.set(Some(way)); w.accept(); }); row.addWidget(b); }
    row.addStretch(); d.body.addLayout(row); d.body.addStretch_i(1); let ok = d.exec(); w.deleteLater(); got.get().filter(|_| ok)
}
/// Dodaje sposób; pierwszy włącza blokadę i pokazuje kod awaryjny.
fn add_way(parent: &QWidget, way: Way) {
    let k = luna_lock(); let first = !k.on();
    if way == Way::Hello { if !hello_check(parent) { return; } k.set_hello(true); } else { let Some(s) = choose_secret(parent, way) else { return }; k.set_secret(way, &s); }
    if first { k.set_on(true); new_recovery(parent); }
}
fn drop_way(parent: &QWidget, way: Way) {
    let k = luna_lock(); if k.ways() == [way] { if question(parent, "Luna", "To jedyny sposób odblokowania. Usunięcie go wyłączy blokadę. Wyłączyć?") { k.set_on(false); } return; } if way == Way::Hello { k.set_hello(false); } else { k.remove(way); }
}
/// Próbne potwierdzenie w okienku Windows, zanim Luna zacznie na nim polegać.
fn hello_check(parent: &QWidget) -> bool {
    use luna_base::{Hello, hello_verify, win_id}; let win = win_id(parent); let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || { let _ = tx.send(hello_verify(win, "Włącz odblokowywanie Luny przez Windows Hello")); });
    let r = loop { match rx.try_recv() { Ok(r) => break r, Err(std::sync::mpsc::TryRecvError::Disconnected) => break Hello::Missing, _ => { QCoreApplication::processEvents(); std::thread::sleep(std::time::Duration::from_millis(8)); } } };
    if r == Hello::Missing { QMessageBox::information(parent, "Luna", "Windows Hello nie jest skonfigurowane na tym komputerze. Ustawisz je w Windows: Ustawienia → Konta → Opcje logowania."); } r == Hello::Ok
}
/// Tworzy nowy kod awaryjny i pokazuje go – tylko ten jeden raz.
fn new_recovery(parent: &QWidget) {
    let code = new_code(); luna_lock().set_secret(Way::Code, &code);
    let d = LunaDialog::new(*parent, "Kod awaryjny", "key", DlgOpts { size: (520, 320), subtitle: "Zapisz go poza komputerem, na przykład na kartce. Odblokuje Lunę, gdy zapomnisz PIN-u albo kolejności faz. Luna pokazuje go tylko teraz – nikt, także autor Luny, nie może go odczytać.", ..DlgOpts::default() });
    let t = centered(lbl(&code, "")); t.setStyleSheet("font-size:26px; font-weight:600; letter-spacing:2px; color:#efe9d8; background:#0d0d0f; border:1px solid #2b2b30; border-radius:14px; padding:20px;"); t.setTextInteractionFlags(1); d.body.addWidget(t); d.body.addStretch_i(1);
    let w = d.w; let (a, c) = (code.clone(), code); d.footer(vec![btn("Kopiuj", move || copy_secret(&a)), btn("Zapisz do pliku…", move || {
        let Some(p) = save_file(&w, "Zapisz kod awaryjny", &in_downloads("Luna – kod awaryjny.txt"), "Pliki tekstowe (*.txt)") else { return }; if let Err(e) = std::fs::write(&p, format!("Kod awaryjny blokady Luny: {c}\r\nOdblokuje Lunę, gdy zapomnisz PIN-u albo kolejności faz. Po użyciu blokada się wyłącza.\r\n")) { QMessageBox::warning(&w, "Luna", &os_error(&e, &p)); }
    })], vec![primary("Mam zapisany", move || w.accept())]); d.fit(); d.exec(); w.deleteLater();
}
