//! Strona ustawień „Synchronizacja” (przez folder w chmurze).
use crate::{hooks::*, syncman::*};
use luna_base::strip;
use luna_core::{qt::*, *};
use luna_secure::vault;
use luna_ui::{add_row, block, in_column, page_box, row, row_desc, scroll_page, section, switch, SmoothScroll};

class! { struct Page(QWidget) { dlg: Dlg, sm: SyncManager, on: QCheckBox, folder: QLineEdit, pw: QPushButton, name: QLineEdit, stat: QLabel, onedrive: String } }
fn is_dir(v: &V) -> bool { v.str().is_some_and(|f| !f.is_empty() && std::path::Path::new(f).is_dir()) }
/// `page_sync(dlg)`: strona do okna ustawień (id „sync”, tytuł „Synchronizacja”).
pub fn page_sync(dlg: &Dlg) -> SmoothScroll {
    let (w, l) = page_box("Synchronizacja między komputerami", "Kafelki, zakładki, zakreślenia, „Do przeczytania”, hasła, adresy, ustawienia i otwarte karty – przez folder synchronizowany z chmurą (OneDrive, Dysk Google, Dropbox). Dane są zaszyfrowane hasłem synchronizacji, zanim trafią do folderu – usługa chmurowa widzi tylko szyfr.");
    let sm = sync_manager(&dlg.store()); let c = sm.sync.cfg();
    if vault().is_none() { section(&l, "Synchronizacja", ""); add_row(&l, row("", "Synchronizacja wymaga sejfu haseł (Windows).", Nil)); l.addStretch_i(1); return scroll_page(&w); }
    let on = switch(c.get("on").truthy(), |_| {}); section(&l, "Synchronizacja", ""); add_row(&l, row("Synchronizuj ten komputer", "", on));
    let now_b = QPushButton::new_s("Synchronizuj teraz"); let sr = row("Stan", " ", now_b); let stat = row_desc(&sr); add_row(&l, sr); section(&l, "Ustawienia synchronizacji", "");
    let env = |n: &str| std::env::var(n).ok().filter(|x| !x.is_empty()); let onedrive = env("OneDrive").or_else(|| env("OneDriveConsumer")).unwrap_or_default();
    let hint = if !onedrive.is_empty() && !c.get("folder").truthy() { format!("Podpowiedź: Twój OneDrive to {onedrive}") } else { String::new() };
    let (r, bv) = block("Folder (ten sam na wszystkich komputerach)", &hint); let h = QHBoxLayout::new(); h.setSpacing(8); let folder = QLineEdit::new_s(&c.get("folder").s()); folder.setObjectName(b"glassin"); folder.setReadOnly(true);
    let pick = QPushButton::new_s("Wybierz…"); h.addWidget_Widget_i(folder, 1); h.addWidget(pick); bv.addLayout(h); add_row(&l, r);
    let pw = QPushButton::new_s(if sm.sync.password().is_empty() { "Ustaw hasło…" } else { "Zmień hasło…" }); add_row(&l, row("Hasło synchronizacji", "Takie samo na każdym komputerze. Zapisane w sejfie haseł tego komputera.", pw));
    let name = QLineEdit::new_s(&c.get("name").s()); name.setObjectName(b"glassin"); add_row(&l, row("Nazwa tego komputera", "", in_column(name)));
    let me = Page::make(w, dlg.clone(), sm.clone(), on, folder, pw, name, stat, onedrive);
    pick.on_clicked(bind!(me, |_c| me.choose())); pw.on_clicked(bind!(me, |_c| me.set_password()));
    name.on_editingFinished(bind!(me, | | { let t: String = strip(&me.name.text()).chars().take(40).collect(); me.sm.sync.cfg().set("name", if t.is_empty() { "Komputer".into() } else { t }); me.dlg.store().save_soon(); }));
    on.on_toggled(bind!(me, |_v| me.restart())); now_b.on_clicked(bind!(me, |_c| { me.sm.sync.read_all(); me.sm.sync.write(); me.show(); }));
    sm.sync.changed.connect(w, bind!(me, |_x| me.show())); me.show(); l.addStretch_i(1); scroll_page(&w)
}
impl Page {
    /// Strona nadal istnieje (mogła zniknąć, gdy otwarte było okno z pytaniem).
    fn here(&self) -> bool { Page::from_qt(self.w.0).as_ref() == Some(self) }
    fn show(&self) {
        let s = &self.sm.sync; let c = s.cfg(); if !c.get("on").truthy() { self.stat.setText("Wyłączona."); return; }
        let missing: Vec<&str> = [("folder", is_dir(&c.get("folder"))), ("hasło", !s.password().is_empty())].into_iter().filter(|x| !x.1).map(|x| x.0).collect();
        if !missing.is_empty() { self.stat.setText(&format!("Brakuje: {}.", missing.join(", "))); return; }
        let others = s.other_tabs().iter().map(|(n, t, _)| format!("{n} ({})", stamp(&V::Int(*t), "—"))).collect::<Vec<_>>().join(", "); let e = s.error.borrow().clone();
        self.stat.setText(&format!("Wysłano: {} · odebrano: {} · inne komputery: {}{}", stamp(&c.get("last_write"), "—"), stamp(&c.get("last_read"), "—"), if others.is_empty() { "jeszcze żaden" } else { &others }, if e.is_empty() { String::new() } else { format!("\n{e}") }));
    }
    fn restart(&self) { self.sm.sync.cfg().set("on", self.on.isChecked()); self.dlg.store().save_soon(); self.sm.start(); self.show(); }
    fn choose(&self) {
        let c = self.sm.sync.cfg(); let f = c.get("folder").s(); let dir = if !f.is_empty() { f } else if !self.onedrive.is_empty() { self.onedrive.clone() } else { luna_base::paths().home.to_string_lossy().into_owned() };
        let d = QFileDialog::getExistingDirectory_Widget_s_s(self.dlg.widget(), "Folder synchronizacji", &dir); if !d.is_empty() && self.here() { self.set_folder(&d); }
    }
    fn set_folder(&self, d: &str) { self.sm.sync.cfg().set("folder", d); self.folder.setText(d); self.dlg.store().save_soon(); self.restart(); }
    fn set_password(&self) {
        let dlg = self.dlg.widget(); let Some(a) = get_text(&dlg, "Hasło synchronizacji", "Hasło (min. 8 znaków):", true) else { return };
        if a.chars().count() < 8 { QMessageBox::warning(dlg, "Synchronizacja", "Hasło musi mieć co najmniej 8 znaków."); return; }
        if get_text(&dlg, "Hasło synchronizacji", "Powtórz hasło:", true).as_ref() != Some(&a) { QMessageBox::warning(dlg, "Synchronizacja", "Hasła się różnią."); return; }
        if !self.here() { return; } if let Some(v) = vault() { v.set_sync_password(&a); } self.pw.setText("Zmień hasło…"); self.restart();
    }
}
