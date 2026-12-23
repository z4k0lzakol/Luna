//! Strona ustawień „Połączone urządzenia”.
use crate::{hooks::*, linkman::*, pair::*};
use luna_base::txt;
use luna_core::{qt::*, *};
use luna_secure::{link, link_cfg};
use luna_ui::{add_row, block, in_column, lbl, lbl_wrap, page_box, row, scroll_page, section, switch_row, SmoothScroll, EDGE};
use std::rc::Rc;

class! { struct Page(QWidget) { dlg: Dlg, lm: LinkManager, err: QLabel, inner: QWidget, name: QLineEdit, peers_box: QVBoxLayout, near_box: QVBoxLayout } }
type Btn = (&'static str, Rc<dyn Fn()>);
fn device_row(text: &str, sub: &str, buttons: Vec<Btn>) -> QWidget {
    let r = QWidget::new(); r.setObjectName(b"clear"); let h = QHBoxLayout::new_Widget(r); h.setContentsMargins(16, 12, 16, 12); h.setSpacing(8);
    let col = QVBoxLayout::new(); col.setSpacing(4); col.addWidget(lbl(text, "h3")); col.addWidget(lbl(sub, "muted")); h.addLayout_Layout_i(col, 1);
    for (label, f) in buttons { let b = QPushButton::new_s(label); b.on_clicked(move |_| { let f = f.clone(); f() }); h.addWidget(b); } r
}
fn kind(k: &str) -> String { txt::LINK_LABEL().get(k).s_or("urządzenie") }

/// `page_devices(dlg)`: strona do okna ustawień (id „devices”, tytuł „Połączone urządzenia”, zaraz po „sync”).
pub fn page_devices(dlg: &Dlg) -> SmoothScroll {
    let (w, l) = page_box("Połączone urządzenia", "Telefon i inne komputery z Luną w tej samej sieci Wi-Fi: wysyłanie stron i plików, wspólne zakładki, karty, schowek i pilot. Połączenie jest bezpośrednie i szyfrowane – bez serwerów Luny.");
    let st = dlg.store(); let lm = link_manager(&st);
    if !lm.available() {
        l.addSpacing(EDGE); l.addWidget(lbl_wrap("Połączenie urządzeń nie działa w tej wersji Luny: brakuje działającej biblioteki szyfrowania. Zaktualizuj Lunę.", "muted2"));
        l.addSpacing(8); l.addWidget(lbl_wrap(&link::unavailable_reason().chars().take(300).collect::<String>(), "muted")); l.addStretch_i(1); return scroll_page(&w);
    }
    let err = lbl_wrap("", "muted2"); err.setStyleSheet("color:#ff8a80"); let inner = QWidget::new(); inner.setObjectName(b"clear"); let (name, peers_box, near_box) = (QLineEdit::new(), QVBoxLayout::new(), QVBoxLayout::new());
    let me = Page::make(w, dlg.clone(), lm.clone(), err, inner, name, peers_box, near_box);
    section(&l, "Połączenie", ""); add_row(&l, switch_row("Połączenie urządzeń", "Wyłączone: Luna nie ogłasza się w sieci i nie przyjmuje połączeń.", lm.on(), bind!(me, |v| { me.lm.set_on(v); me.refresh(); })));
    l.addWidget(err); let bl = QVBoxLayout::new_Widget(inner); bl.setContentsMargins(0, 8, 0, 0); bl.setSpacing(0); l.addWidget(inner); err.setContentsMargins(0, 8, 0, 0);
    name.setObjectName(b"glassin"); add_row(&bl, row("Nazwa tego komputera", "", in_column(name)));
    name.on_editingFinished(bind!(me, | | if let Some(l) = me.lm.link() { l.set_name(&me.name.text()); }));
    let (r, bv) = block("", ""); let h = QHBoxLayout::new(); h.setSpacing(8); let pair = QPushButton::new_s("Sparuj urządzenie…"); pair.setObjectName(b"primary"); let send = QPushButton::new_s("Wyślij pliki…");
    h.addWidget(pair); h.addWidget(send); h.addStretch_i(1); bv.addLayout(h); add_row(&bl, r);
    section(&bl, "Sparowane urządzenia", ""); bl.addLayout(peers_box); section(&bl, "W tej sieci", ""); bl.addLayout(near_box); section(&bl, "Co mogą połączone urządzenia", "");
    for f in txt::LINK_FEATS().l().iter() { let key = f.at(0).s(); let on = lm.feat(&key); add_row(&bl, switch_row(&f.at(1).s(), &f.at(2).s(), on, bind!(me, |v| me.lm.set_feat(&key, v)))); }
    pair.on_clicked(bind!(me, |_c| me.do_pair())); send.on_clicked(bind!(me, |_c| me.send_any()));
    for s in [&lm.peers_sig, &lm.nearby_sig] { s.connect(w, bind!(me, |_x| me.refresh())); }
    me.refresh(); l.addStretch_i(1); scroll_page(&w)
}
impl Page {
    /// Strona nadal istnieje (mogła zniknąć, gdy otwarte było okno z pytaniem).
    fn here(&self) -> bool { Page::from_qt(self.w.0).as_ref() == Some(self) }
    fn refresh(&self) {
        if !self.here() { return; }
        let lm = &self.lm; let e = lm.error(); self.err.setText(&e); self.err.setVisible(!e.is_empty()); self.inner.setEnabled(lm.on() && e.is_empty());
        if let Some(l) = lm.link() { self.name.setText(&l.name()); }
        clear_layout(&self.peers_box); clear_layout(&self.near_box);
        let me = self.clone(); let last = link_cfg(&self.dlg.store().settings).get("last_sync"); let peers = lm.peers();
        for p in &peers {
            let place = if lm.reachable(&p.id) { "w tej sieci" } else { "poza siecią" }; let (a, b) = (p.id.clone(), p.id.clone());
            add_row(&self.peers_box, device_row(&p.name, &format!("{} · {place} · synchronizacja: {}", kind(&p.kind), stamp(&last.get(&p.id), "jeszcze nie")),
                vec![("Wyślij pliki…", Rc::new(bind!(me, | | me.pick_and_send(Dest::Peer(a.clone()))))), ("Usuń", Rc::new(bind!(me, | | me.forget(&b))))]));
        }
        if peers.is_empty() { add_row(&self.peers_box, row("", "Brak – kliknij „Sparuj urządzenie…”.", Nil)); }
        let near = self.near();
        for d in &near {
            let (a, b) = (d.clone(), d.clone());
            add_row(&self.near_box, device_row(&d.name, &format!("{} z Luną · niesparowane", kind(&d.kind)),
                vec![("Wyślij pliki…", Rc::new(bind!(me, | | me.pick_and_send(Dest::Near(a.clone()))))), ("Połącz…", Rc::new(bind!(me, | | pair_with_nearby(&me.dlg.widget(), &me.lm, &b))))]));
        }
        if near.is_empty() { add_row(&self.near_box, row("", if lm.on() { "Nie widać innych urządzeń z Luną (na nich też musi być włączone połączenie)." } else { "Włącz połączenie, aby zobaczyć urządzenia." }, Nil)); }
    }
    fn near(&self) -> Vec<link::Nearby> { self.lm.link().map(|l| l.nearby()).unwrap_or_default().into_iter().filter(|d| !d.paired).collect() }
    fn pick_and_send(&self, to: Dest) { let f = open_files(&self.dlg.widget(), "Wyślij pliki", &luna_base::paths().home.to_string_lossy()); if !f.is_empty() { self.lm.send_files(to, f); } }
    fn forget(&self, id: &str) {
        let Some(l) = self.lm.link() else { return }; let name = l.peer(id).map_or_else(|| "None".into(), |p| p.name);
        let q = format!("Usunąć „{name}” z połączonych urządzeń? Ponowne połączenie wymaga parowania.");
        if QMessageBox::question(self.dlg.widget(), "Usuń urządzenie", &q) == QMessageBoxE::StandardButton::Yes { l.forget(id, true); self.refresh(); }
    }
    fn do_pair(&self) {
        if !self.lm.on() { self.lm.set_on(true); self.refresh(); }
        if self.lm.link().is_some_and(|l| l.running()) {
            let parent = self.dlg.browser().map_or_else(|| self.dlg.widget(), |b| b.widget());
            if let Some(d) = pair_dialog(parent, &self.lm) { d.exec(); d.w.deleteLater(); } self.refresh();
        } else { let e = self.lm.error(); QMessageBox::warning(self.dlg.widget(), "Sparuj urządzenie", if e.is_empty() { "Nie udało się włączyć połączenia urządzeń." } else { &e }); }
    }
    fn send_any(&self) {
        let mut devs: Vec<(String, Dest)> = self.lm.peers().into_iter().map(|p| (p.name, Dest::Peer(p.id))).collect(); devs.extend(self.near().into_iter().map(|d| (format!("{} (niesparowane)", d.name), Dest::Near(d))));
        let dlg = self.dlg.widget(); if devs.is_empty() { QMessageBox::information(dlg, "Wyślij pliki", "Brak urządzeń – sparuj telefon albo włącz Lunę na drugim urządzeniu."); return; }
        let labels = unique_labels(devs.iter().map(|d| d.0.as_str()));
        if let Some(i) = get_item(&dlg, "Wyślij pliki", "Do urządzenia:", &labels) { self.pick_and_send(devs[i].1.clone()); }
    }
}
/// Takie same nazwy (np. dwa „Telefon”) dostają numer – plik musi trafić do wybranego urządzenia.
fn unique_labels<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = vec![]; for n in names { let (mut l, mut i) = (n.to_owned(), 2); while out.contains(&l) { l = format!("{n} ({i})"); i += 1; } out.push(l); } out
}
#[cfg(test)] mod t { #[test] fn nazwy() { assert_eq!(super::unique_labels(["Telefon", "Telefon", "Telefon (2)", "Telefon", "PC"].into_iter()), ["Telefon", "Telefon (2)", "Telefon (2) (2)", "Telefon (3)", "PC"]); } }
