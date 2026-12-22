//! Usuń dane przeglądania (Ctrl+Shift+Del): historia, ciasteczka i dane stron, pamięć podręczna, hasła, karty, adresy i formularze.
use crate::hooks::*;
use luna_core::{qt::*, *};
use luna_secure::vault;
use luna_ui::*;

class! { pub struct ClearDataDialog(QDialog) { pub d: LunaDialog, b: Br, /** Historia, ciasteczka, pamięć podręczna, hasła, karty z adresami i formularzami. */ pub opts: [QCheckBox; 5] } }
impl ClearDataDialog {
    pub fn new(b: &Br) -> ClearDataDialog {
        let d = LunaDialog::new(b.window(), "Usuń dane przeglądania", "trash", DlgOpts { size: (520, 500), subtitle: "Wybierz, co usunąć z tego komputera. Tej operacji nie można cofnąć.", ..DlgOpts::default() });
        let opts = [("Historia przeglądania", "Odwiedzone strony i sekcja „Ostatnie” na ekranie głównym.", true), ("Ciasteczka i dane stron", "Wylogowuje ze stron – także w kontenerach.", false),
            ("Obrazy i pliki w pamięci podręcznej", "Strony wczytają się raz trochę wolniej.", true), ("Zapisane hasła", "Usuwa wszystkie hasła z sejfu Luny.", false),
            ("Karty, adresy i formularze", "Usuwa zapisane karty, adresy i formularze z sejfu Luny.", false)].map(|(text, hint, on)| {
            let v = QVBoxLayout::new(); v.setSpacing(0); v.setContentsMargins(0, 0, 0, 4); let c = QCheckBox::new_s(text); c.setChecked(on); v.addWidget(c); let h = lbl_wrap(hint, "muted"); h.setContentsMargins(30, 0, 0, 0); v.addWidget(h); d.body.addLayout(v); c
        });
        d.body.addStretch_i(1); let w = d.w; let me = ClearDataDialog::make(w, d.clone(), b.clone(), opts); d.footer(vec![], vec![btn("Anuluj", move || w.reject()), primary("Usuń dane", bind!(me, | | me.run()))]); me
    }
    pub fn run(&self) {
        let on = |i: usize| self.opts[i].isChecked(); let profs = profiles();
        if on(0) { self.b.store().clear_history(); for p in &profs { p.1.clear_visited(); } } if on(1) { for p in &profs { p.1.delete_cookies(); } } if on(2) { for p in &profs { p.1.clear_cache(); } }
        if on(3) && let Some(v) = vault() { v.clear_logins(); }   // ze znacznikami usunięcia – inaczej synchronizacja przywróci hasła z innych urządzeń
        if on(4) && let Some(v) = vault() { for k in ["cards", "addresses", "forms"] { v.data().set(k, List::new()); } v.save(); }
        self.b.notice().info("Dane przeglądania zostały usunięte.", 6000, "key"); self.w.accept();
    }
}
