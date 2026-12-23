//! Strona ustawień „Aktualizacje”.
use crate::{hooks::*, update::*};
use luna_base::txt;
use luna_core::{qt::*, *};
use luna_ui::{add_row, block, lbl_wrap, page_box, row, scroll_page, section, switch_row, SmoothScroll};
use std::cell::Cell;

/// `page_updates(dlg)`: strona do okna ustawień (id „updates”, tytuł „Aktualizacje”).
pub fn page_updates(dlg: &Dlg) -> SmoothScroll {
    let side = side_by_side(); let up = updater();
    let (w, l) = page_box("Aktualizacje", if side { "To dodatkowa wersja Luny, napisana w Rust. Wydania na GitHubie zawierają główną Lunę, dlatego ta wersja tylko sprawdza, czy są nowe – sama niczego nie pobiera ani nie instaluje." } else { "Luna aktualizuje się z repozytorium na GitHubie: pobiera nowe zmiany i uruchamia się ponownie z tymi samymi kartami." });
    if from_store() {   // Luna ze Sklepu Microsoft: aktualizuje Sklep, nie Luna
        section(&l, "Aktualizacje", ""); add_row(&l, row("", "Lunę zainstalowaną ze Sklepu Microsoft aktualizuje Sklep – nowe wersje przychodzą same, podpisane przez Microsoft. Twoje dane zostają.", Nil)); l.addStretch_i(1); return scroll_page(&w);
    }
    section(&l, "Aktualizacje", ""); feature_row(&l, dlg, "updates"); if up.available() { git_page(dlg, w, l, up) } else { release_page(dlg, w, l) }
}
fn feature_row(l: &QVBoxLayout, dlg: &Dlg, key: &'static str) { let st = dlg.store(); let f = txt::FEATURES().get(key); let on = st.feature(key); add_row(l, switch_row(&f.at(0).s(), &f.at(1).s(), on, move |v| st.set_feature(key, v))); }

class! { struct Release(QWidget) { dlg: Dlg, stat: QLabel, hooked: Cell<bool> } }
fn release_page(dlg: &Dlg, w: QWidget, l: QVBoxLayout) -> SmoothScroll {
    feature_row(&l, dlg, "auto_update"); section(&l, "Nowe wydanie", "");
    let (r, bv) = block("Luna", if side_by_side() { "Oba przełączniki dotyczą głównej Luny, bo ustawienia są wspólne. Nową wersję główną instalujesz ze strony wydań, a wersję w Rust budujesz z kodu. Twoje dane zostają." }
        else if AutoInstaller::supported() { "Luna sprawdza po starcie, czy na GitHubie jest nowsze wydanie. Z automatycznymi aktualizacjami pobiera je sama i instaluje przy zamknięciu – bez ponownego pobierania instalatora. Twoje dane zostają." }
        else { "Luna sprawdza po starcie, czy na GitHubie jest nowsze wydanie, i proponuje jego pobranie. Nową wersję instalujesz tak samo jak pierwszą – Twoje dane zostają." });
    let stat = lbl_wrap("", "muted2"); stat.hide(); let (chk, dl) = (QPushButton::new_s("Sprawdź teraz"), QPushButton::new_s("Strona wydań"));
    let h = QHBoxLayout::new(); h.setSpacing(8); h.addWidget(chk); h.addWidget(dl); h.addStretch_i(1); bv.addLayout(h); bv.addWidget(stat); add_row(&l, r);
    dl.on_clicked(|_| { QDesktopServices::openUrl(&QUrl::new_s(txt::RELEASES_URL)); });
    let me = Release::make(w, dlg.clone(), stat, Cell::new(false)); chk.on_clicked(bind!(me, |_c| me.check())); l.addStretch_i(1); scroll_page(&w)
}
impl Release {
    fn say(&self, t: &str) { self.stat.setText(t); self.stat.show(); }
    fn check(&self) {
        let rc = ReleaseCheck::new(self.w); self.say("Sprawdzanie…"); let me = self.clone(); let r2 = rc.weak();
        rc.found.connect(self.w, bind!(me, |(ver, url)| if let Some(rc) = r2.up() { me.found(&ver, &url, &rc.assets()); rc.w.deleteLater(); }));
        let (side, r3) = (side_by_side(), rc.weak());
        rc.done.connect(self.w, bind!(me, |ok| { me.say(if !ok { "Nie udało się sprawdzić – spróbuj później." } else if side { "Główna Luna nie ma nowszego wydania." } else { "Masz najnowszą wersję." }); if let Some(rc) = r3.up() { rc.w.deleteLater(); } })); rc.check();
    }
    fn found(&self, ver: &str, url: &str, assets: &Dict) {
        if side_by_side() { self.say(&format!("Jest nowsze wydanie głównej Luny ({ver}) – kliknij „Strona wydań”, aby je pobrać.")); return; }
        if !(self.dlg.store().feature("auto_update") && AutoInstaller::supported() && !assets.is_empty()) { self.say("Dostępna nowa wersja – kliknij „Strona wydań”, aby ją pobrać."); return; }
        let ai = auto_installer(); self.say("Pobieranie nowej wersji…"); let me = self.clone();
        if !self.hooked.replace(true) {   // raz na stronę; połączenia znikają razem z nią
            ai.progress.connect(self.w, bind!(me, |pc| me.say(&format!("Pobieranie nowej wersji… {pc}%"))));
            ai.ready.connect(self.w, bind!(me, |_x| me.say("Nowa wersja gotowa – zainstaluje się przy zamknięciu Luny.")));
            ai.failed.connect(self.w, bind!(me, |m| me.say(&format!("Nie udało się pobrać: {m}. Użyj „Strona wydań”."))));
        }
        if let Some(b) = self.dlg.browser() { b.on_new_release(ver, url, assets); }
    }
}

class! { struct GitPage(QWidget) { up: Updater, stat: QLabel, chk: QPushButton, upd: QPushButton, login: QPushButton } }
fn git_page(dlg: &Dlg, w: QWidget, l: QVBoxLayout, up: Updater) -> SmoothScroll {
    section(&l, "Nowe zmiany", ""); let (r, bv) = block("Luna z repozytorium GitHub", "Gdy sprawdzanie zgłasza brak logowania, „Zaloguj do GitHuba” otwiera bezpieczne logowanie Git Credential Manager w przeglądarce; dane logowania przechowuje system, nie Luna."); let stat = lbl_wrap("", "muted2"); bv.addWidget(stat); let h = QHBoxLayout::new(); h.setSpacing(8);
    let (chk, upd, login) = (QPushButton::new_s("Sprawdź teraz"), QPushButton::new_s("Zaktualizuj i uruchom ponownie"), QPushButton::new_s("Zaloguj do GitHuba")); upd.setObjectName(b"primary");
    h.addWidget(chk); h.addWidget(upd); h.addWidget(login); h.addStretch_i(1); bv.addLayout(h); add_row(&l, r);
    let me = GitPage::make(w, up.clone(), stat, chk, upd, login); let dlg = dlg.clone();
    chk.on_clicked(bind!(me, |_c| me.run(false))); login.on_clicked(bind!(me, |_c| me.run(true)));
    upd.on_clicked(move |_| { let b = dlg.browser(); dlg.accept(); if let Some(b) = b { b.apply_update(); } });
    up.result.connect(w, bind!(me, |_s| me.show())); me.show(); l.addStretch_i(1); scroll_page(&w)
}
impl GitPage {
    fn run(&self, interactive: bool) { self.up.check(interactive); self.show(); }
    fn show(&self) {
        let (s, side) = (self.up.state(), side_by_side()); let (behind, dirty, auth) = s.as_ref().map_or((0, false, true), |s| (s.behind, s.dirty, s.auth));
        self.upd.setVisible(behind > 0 && !dirty && !side); self.login.setVisible(!auth); self.chk.setEnabled(!self.up.busy());
        self.stat.setText(&match s {
            _ if self.up.busy() => "Sprawdzanie…".into(),
            None => "Jeszcze nie sprawdzano w tej sesji.".into(),
            Some(s) if !s.error.is_empty() => format!("Nie udało się sprawdzić: {}.", s.error),
            Some(s) if behind > 0 => format!("Dostępna nowa wersja: {behind} zm.{}{}", s.changes.iter().take(5).map(|c| format!("\n• {c}")).collect::<String>(),
                if side { "\nPobierz zmiany w GitHub Desktop i zbuduj tę wersję od nowa." } else if dirty { "\nW folderze Luny są niezapisane zmiany – zaktualizuj przez GitHub Desktop." } else { "" }),
            Some(s) => format!("Masz najnowszą wersję (sprawdzono {}).", stamp(&V::Num(s.checked), "").split(' ').nth(1).unwrap_or("")),
        });
    }
}
