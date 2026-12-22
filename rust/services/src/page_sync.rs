//! Strona ustawień „Synchronizacja” (przez folder w chmurze).
use crate::{hooks::*, syncman::*};
use luna_base::strip;
use luna_core::{qt::*, *};
use luna_secure::vault;
use luna_ui::{lbl, lbl_wrap, page_box, scroll_page, SmoothScroll};
use Qt::AlignmentFlag as Al;

class! { struct Page(QWidget) { dlg: Dlg, sm: SyncManager, on: QCheckBox, folder: QLineEdit, pw: QPushButton, name: QLineEdit, stat: QLabel, onedrive: String } }
fn is_dir(v: &V) -> bool { v.str().is_some_and(|f| !f.is_empty() && std::path::Path::new(f).is_dir()) }
/// `page_sync(dlg)`: strona do okna ustawień (id „sync”, tytuł „Synchronizacja”).
pub fn page_sync(dlg: &Dlg) -> SmoothScroll {
    let (w, l) = page_box("Synchronizacja między komputerami", "Kafelki, zakładki, zakreślenia, „Do przeczytania”, hasła, adresy, ustawienia i otwarte karty – przez folder synchronizowany z chmurą (OneDrive, Dysk Google, Dropbox). Dane są zaszyfrowane hasłem synchronizacji, zanim trafią do folderu – usługa chmurowa widzi tylko szyfr.");
    let sm = sync_manager(&dlg.store()); let c = sm.sync.cfg();
    if vault().is_none() { l.addWidget(lbl_wrap("Synchronizacja wymaga sejfu haseł (Windows).", "muted2")); l.addStretch_i(1); return scroll_page(&w); }
    let on = QCheckBox::new_s("Synchronizuj ten komputer"); on.setChecked(c.get("on").truthy()); l.addWidget(on);
    l.addWidget(lbl("Folder (ten sam na wszystkich komputerach)", "h3")); let row = QHBoxLayout::new(); let folder = QLineEdit::new_s(&c.get("folder").s()); folder.setObjectName(b"glassin"); folder.setReadOnly(true);
    let pick = QPushButton::new_s("Wybierz…"); row.addWidget_Widget_i(folder, 1); row.addWidget(pick); l.addLayout(row);
    let env = |n: &str| std::env::var(n).ok().filter(|x| !x.is_empty()); let onedrive = env("OneDrive").or_else(|| env("OneDriveConsumer")).unwrap_or_default();
    if !onedrive.is_empty() && !c.get("folder").truthy() { l.addWidget(lbl_wrap(&format!("Podpowiedź: Twój OneDrive to {onedrive}"), "muted")); }
    l.addWidget(lbl("Hasło synchronizacji", "h3")); l.addWidget(lbl_wrap("Takie samo na każdym komputerze. Zapisane w sejfie haseł tego komputera.", "muted"));
    let pw = QPushButton::new_s(if sm.sync.password().is_empty() { "Ustaw hasło…" } else { "Zmień hasło…" }); l.addWidget_Widget_i_AlignmentFlag(pw, 0, Al::AlignLeft);
    l.addWidget(lbl("Nazwa tego komputera", "h3")); let name = QLineEdit::new_s(&c.get("name").s()); name.setObjectName(b"glassin"); l.addWidget(name);
    let stat = lbl_wrap("", "muted2"); l.addWidget(stat); let now_b = QPushButton::new_s("Synchronizuj teraz"); l.addWidget_Widget_i_AlignmentFlag(now_b, 0, Al::AlignLeft);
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
