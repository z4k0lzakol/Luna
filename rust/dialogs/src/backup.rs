//! Kopia zapasowa: utworzenie pliku .lunabak (hasło) albo przywrócenie z niego (Luna uruchamia się ponownie).
use crate::{hooks::*, kit::*};
use luna_base::iso;
use luna_core::{qt::*, *};
use luna_secure::{BackupParts, apply_backup, backup_decrypt, backup_encrypt, backup_payload, restore_question};
use luna_ui::*;
use std::rc::Rc;

class! { pub struct BackupDialog(QDialog) { pub d: LunaDialog, b: Br } }
const FILTER: &str = "Kopia Luny (*.lunabak)";
impl BackupDialog {
    pub fn new(b: &Br) -> BackupDialog {
        let d = LunaDialog::new(b.window(), "Kopia zapasowa", "save", DlgOpts { size: (620, 400), subtitle: "Jeden plik z kafelkami, zakładkami, zakreśleniami, listą „Do przeczytania”, ustawieniami, widgetami, kartami, historią, ikonami stron i hasłami, zaszyfrowany hasłem, które podasz – bez niego nikt go nie odczyta.", ..DlgOpts::default() });
        let me = BackupDialog::make(d.w, d.clone(), b.clone()); let row = hbox(12);
        let create: Box<dyn Fn()> = Box::new(bind!(me, | | me.create())); let restore: Box<dyn Fn()> = Box::new(bind!(me, | | me.restore()));
        for (kind, title, text, btn, f, primary) in [("save", "Utwórz kopię", "Zapisz plik .lunabak, np. na pendrive albo w chmurze.", "Utwórz kopię…", create, true),
            ("reload", "Przywróć z kopii", "Wczytaj plik .lunabak i podaj to samo hasło. Luna uruchomi się ponownie.", "Przywróć z kopii…", restore, false)] {
            let card = QFrame::new(); card.setObjectName(b"optcard"); let cv = QVBoxLayout::new_Widget(card); cv.setContentsMargins(16, 16, 16, 16); cv.setSpacing(4);
            cv.addWidget(tile_icon(kind, 40, 20)); cv.addSpacing(8); cv.addWidget(lbl(title, "h3")); cv.addWidget(lbl_wrap(text, "muted2")); cv.addSpacing(12); cv.addStretch_i(1);
            let p = push(btn, f); hand(&p); if primary { p.setObjectName(b"primary"); } cv.addWidget(p); row.addWidget_Widget_i(card, 1);
        }
        d.body.addLayout_Layout_i(row, 1); d.body.addWidget(lbl_wrap("Konta Google, Spotify i Discord trzeba po przywróceniu połączyć ponownie (logowania stron zostają w profilu tamtego komputera).", "muted")); me.d.fit(); me
    }
    fn password(&self, title: &str, confirm: bool) -> Option<String> {
        let p = get_password(&self.w, title, "Hasło kopii (min. 8 znaków):")?; let bad = |t: &str| { QMessageBox::warning(self.w, title, t); None };
        if p.chars().count() < 8 { return bad("Hasło musi mieć co najmniej 8 znaków."); }
        if confirm && get_password(&self.w, title, "Powtórz hasło:")? != p { return bad("Hasła się różnią."); } Some(p)
    }
    pub fn create(&self) {
        let st = self.b.store(); let Some(path) = save_file(&self.w, "Zapisz kopię zapasową", &in_downloads(&format!("Luna-kopia-{}.lunabak", iso(today()))), FILTER) else { return };
        let Some(pw) = self.password("Utwórz kopię", true) else { return };
        if self.b.primary() { st.settings.set("session", self.b.session_data()); }
        let r = { let _w = Wait::new(); let data = backup_payload(&BackupParts { items: st.items(), recent: st.recent(), history: st.history(), settings: st.settings.clone(), highlights: hook!(highlights).map(|f| f()).unwrap_or_default(), readlater: hook!(read_later).map(|f| f()).unwrap_or_default() });
            backup_encrypt(&data, &pw).and_then(|b| std::fs::write(&path, b).map_err(|e| os_error(&e, &path))) };
        if let Err(e) = r { QMessageBox::warning(self.w, "Kopia zapasowa", &format!("Nie udało się zapisać pliku: {e}")); return; }
        let n = luna_secure::vault().map_or(0, |v| v.logins(None).len()); let p = path.clone();
        self.b.notice().ask(&format!("Kopia zapisana: {} (kafelki: {}, hasła: {n})", file_name(&path), st.items().len()), vec![("Pokaż w folderze".into(), Some(Rc::new(move || show_in_folder(&p))), true), ("OK".into(), None, false)], "save"); self.w.accept();
    }
    pub fn restore(&self) {
        let t = "Przywróć z kopii"; let Some(path) = open_file(&self.w, t, &download_dir(), FILTER) else { return }; let Some(pw) = self.password(t, false) else { return };
        let r = { let _w = Wait::new(); std::fs::read(&path).map_err(|e| os_error(&e, &path)).and_then(|b| backup_decrypt(&b, &pw)) };
        match r { Err(e) => { QMessageBox::warning(self.w, t, &e); } Ok(d) => if question(&self.w, t, &restore_question(&d)) { apply_backup(&d); let b = self.b.clone(); self.w.accept(); restart(&b); } }
    }
}
