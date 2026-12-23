//! Parowanie urządzeń: okno z kodem QR i łączenie z komputerem z listy wykrytych.
use crate::{hooks::*, linkman::*};
use luna_core::{qt::*, *};
use luna_secure::link::{LinkError, Nearby};
use luna_ui::{btn, lbl, lbl_wrap, DlgOpts, LunaDialog};
use std::collections::HashSet;
use Qt::AlignmentFlag as Al;

class! { struct Pairing(QDialog) { state: QLabel, lm: LinkManager } }
class! { struct Guard(QObject) { } }

/// Okno parowania: kod QR dla telefonu i 6-cyfrowy kod dla innego komputera. Zamyka się po udanym parowaniu. Połączenie musi
/// już działać (`link().running()`), inaczej None. `exec()` pokazuje okno i czeka.
pub fn pair_dialog(parent: impl Ptr<QWidget>, lm: &LinkManager) -> Option<LunaDialog> { let l = lm.link()?; let uri = l.pair_uri(); let code = l.code()?; Some(pair_dialog_with(parent, lm, &uri, &code, &l.name())) }
/// To samo dla podanego adresu, kodu i nazwy (podgląd, testy).
pub fn pair_dialog_with(parent: impl Ptr<QWidget>, lm: &LinkManager, uri: &str, code: &str, name: &str) -> LunaDialog {
    let d = LunaDialog::new(parent, "Sparuj urządzenie", "signal", DlgOpts { size: (520, 640), subtitle: "Telefon: zeskanuj kod w Lunie na telefonie (Menu → Połączone urządzenia → Skanuj kod). Inny komputer: wybierz ten komputer i wpisz kod.", ..DlgOpts::default() });
    let lm = lm.clone(); let w = d.w; let before: HashSet<String> = lm.peers().into_iter().map(|p| p.id).collect();
    let q = QLabel::new(); if let Some(pm) = services_hooks(|h| h.qr_pixmap.borrow().clone()).and_then(|f| f(uri, 4)) { q.setPixmap(&pm); } q.setAlignment(Al::AlignCenter); d.body.addWidget(q);
    let c = lbl(&format!("{} {}", code.get(..3).unwrap_or(code), code.get(3..).unwrap_or("")), "h1"); c.setAlignment(Al::AlignCenter); c.setStyleSheet("font-size:34px; letter-spacing:6px;"); d.body.addWidget(c);
    d.body.addWidget(lbl_wrap(&format!("Ten komputer: {name} · kod ważny 5 minut, jednorazowy"), "muted2"));
    let state = lbl_wrap("Czekam na drugie urządzenie…", "muted2"); d.body.addWidget(state); d.body.addStretch_i(1); d.footer(vec![], vec![btn("Zamknij", move || w.reject())]); d.fit();
    // słaby uchwyt zamiast samych wskaźników: Qt potrafi dać nowemu oknu adres zamkniętego
    let me = Pairing::make(w, state, lm.clone());
    lm.peers_sig.connect(w, bind!(me, |_x| if let Some(p) = me.lm.peers().into_iter().find(|p| !before.contains(&p.id)) { me.state.setText(&format!("Sparowano: {} ✓", p.name)); single_shot(1200, bind!(me, | | me.w.accept())); })); d
}

/// Inny komputer z listy wykrytych: wpisz kod pokazany na nim.
pub fn pair_with_nearby(parent: &QWidget, lm: &LinkManager, dev: &Nearby) {
    let q = format!("Na urządzeniu „{}” otwórz Ustawienia → Połączone urządzenia → Sparuj urządzenie i wpisz pokazany kod:", dev.name);
    let Some(code) = get_text(parent, "Połącz z urządzeniem", &q, false) else { return };
    let code: String = code.chars().filter(char::is_ascii_digit).collect(); if code.len() != 6 { return; }
    let Some(l) = lm.link() else { return }; let (d, a, parent) = (dev.clone(), lm.clone(), *parent); let g = Guard::make(QObject::new_Object(parent)); let ok = g.weak();   // istnieje tak długo jak okno
    bg(move || -> Result<_, LinkError> { l.pair_with(&d.addr, d.port, &d.fp, &code) }, move |p| a.say(&format!("Sparowano: {}.", p.name), "signal", 6000),
        move |e| { if ok.up().is_some() { QMessageBox::warning(parent, "Połącz z urządzeniem", &format!("Nie udało się: {e}")); } });
}
