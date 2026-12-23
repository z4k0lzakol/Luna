//! Import zakładek, historii i haseł z innej przeglądarki (albo hasła z pliku CSV).
use crate::{hooks::*, kit::*};
use luna_base::{hist_path, paths, write_json};
use luna_core::{qt::*, *};
use luna_secure::{Bookmarks, BrowserProfile, chromium_profiles, import_bookmarks, import_history, import_passwords, import_passwords_csv, vault};
use luna_ui::*;
use std::{collections::HashSet, path::Path};

class! { pub struct ImportDialog(QDialog) { pub d: LunaDialog, b: Br, pub combo: QComboBox, pub profiles: Vec<BrowserProfile>, /** Zakładki, historia, hasła. */ pub checks: [QCheckBox; 3], pub out: QLabel } }
impl ImportDialog {
    pub fn new(b: &Br) -> ImportDialog {
        let d = LunaDialog::new(b.window(), "Import z innej przeglądarki", "download", DlgOpts { size: (580, 470), subtitle: "Zakładki, historia i hasła z Brave, Chrome, Edge, Vivaldi albo Opery na tym komputerze. Dane zostają na tym komputerze; hasła są od razu szyfrowane w sejfie Luny.", ..DlgOpts::default() });
        d.section("Przeglądarka"); let combo = QComboBox::new(); let profiles = chromium_profiles(); for p in &profiles { combo.addItem(&p.label); }
        if profiles.is_empty() { combo.addItem("Nie znaleziono innych przeglądarek"); combo.setEnabled(false); } d.body.addWidget(combo); d.section("Co zaimportować");
        let checks = ["Zakładki", "Historia (ostatnie 1000 stron)", "Hasła"].map(|t| { let c = switch(true, |_| {}); add_row(&d.body, row(t, "", c)); c });
        if vault().is_none() { checks[2].setChecked(false); checks[2].setEnabled(false); }
        d.body.addStretch_i(1); let out = lbl_wrap("Najlepiej zamknij tamtą przeglądarkę przed importem.", "muted2"); d.body.addWidget(out);
        let any = !profiles.is_empty(); let w = d.w; let me = ImportDialog::make(w, d.clone(), b.clone(), combo, profiles, checks, out);
        let bt = d.footer(vec![primary("Importuj", bind!(me, | | me.run())), btn("Hasła z pliku CSV…", bind!(me, | | me.run_csv()))], vec![btn("Zamknij", move || w.accept())]); bt[0].setEnabled(any); me.d.fit(); me
    }
    /// Import zaznaczonych danych z wybranej przeglądarki; wynik trafia do `out`.
    pub fn run(&self) {
        let Some(p) = usize::try_from(self.combo.currentIndex()).ok().and_then(|i| self.profiles.get(i)) else { return }; let mut msg = vec![]; let wait = Wait::new(); let on = |i: usize| self.checks[i].isChecked();
        if on(0) { let bm = import_bookmarks(&p.profile); msg.push(format!("zakładki: {} nowych (z {})", Bookmarks::add_many(&bm), bm.len())); }
        if on(1) { match import_history(&p.profile, 1000) {
            Ok(h) => {
                let st = self.b.store(); let old = st.history().to_vec(); let seen: HashSet<String> = old.iter().map(|x| x.get("url").s()).collect(); let new: Vec<V> = h.into_iter().filter(|x| !seen.contains(&x.get("url").s())).map(V::from).collect(); let n = new.len();
                let mut all: Vec<V> = old.into_iter().chain(new).collect(); all.sort_by(|a, b| b.get("t").f().total_cmp(&a.get("t").f())); all.truncate(1000); st.set_history(all.into_iter().collect()); write_json(&hist_path(), st.history());
                msg.push(format!("historia: {n} stron"));
            }
            Err(e) => msg.push(format!("historia: błąd ({e})")),
        } }
        if on(2) && let Some(v) = vault() { match import_passwords(&p.root, &p.profile) {
            Ok((pw, v20)) => {
                msg.push(format!("hasła: {} zapisanych", v.import(&pw)));
                if v20 > 0 { msg.push(format!("{v20} haseł jest zaszyfrowanych tylko dla tamtej przeglądarki (nowy Chrome) – wyeksportuj je tam do pliku CSV (Ustawienia → Hasła → Eksportuj) i użyj „Hasła z pliku CSV…”, potem usuń plik")); }
            }
            Err(e) => msg.push(format!("hasła: nie udało się odczytać ({e})")),
        } }
        drop(wait); self.out.setText(&format!("{}: {}.", p.label, msg.join("; "))); self.d.grow();
    }
    pub fn run_csv(&self) {
        let Some(path) = open_file(&self.w, "Plik CSV z hasłami", &paths().home.to_string_lossy(), "CSV (*.csv)") else { return };
        self.out.setText(&match (import_passwords_csv(Path::new(&path)), vault()) {
            (Ok(l), Some(v)) => format!("Zaimportowano hasła z pliku: {}. Usuń teraz ten plik CSV – zawiera hasła jawnym tekstem.", v.import(&l)),
            (Ok(_), None) => "Nie udało się odczytać pliku: menedżer haseł jest niedostępny".into(), (Err(e), _) => format!("Nie udało się odczytać pliku: {e}") }); self.d.grow();
    }
}
