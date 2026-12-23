//! „Zgłoś problem”: opis, wersja i oczyszczony koniec dziennika błędów → gotowy formularz na GitHubie. Luna niczego sama nie wysyła.
use crate::{hooks::*, kit::*};
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use regex::Regex;
use std::{cell::Cell, rc::Rc, sync::LazyLock};

const ISSUES_URL: &str = "https://github.com/z4k0lzakol/Luna/issues/new";
const MAX_URL: usize = 7000;   // GitHub odrzuca adresy dłuższe niż ok. 8 KB
/// Usuwa z dziennika to, co prywatne: adresy stron, e-maile, nazwę użytkownika w ścieżkach, adresy IP i długie ciągi (tokeny).
pub fn clean_log(t: &str) -> String {
    static R: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| [
        (r#"(?i)\b(?:[a-z][a-z0-9+.-]*://|www\.|data:|blob:)[^\s"'<>|)]+"#, "[adres]"), (r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+", "[e-mail]"),
        (r#"(?i)([\\/]+(?:users|home)[\\/]+)[^\\/:*?"<>|\r\n]+"#, "${1}…"), (r"\b\d{1,3}(?:\.\d{1,3}){3}\b", "[IP]"), (r"\b[A-Za-z0-9_-]{40,}\b", "[…]"),
    ].into_iter().map(|(r, z)| (Regex::new(r).unwrap(), z)).collect());
    R.iter().fold(t.to_owned(), |s, (r, z)| r.replace_all(&s, *z).into_owned())
}
fn enc(s: &str) -> String { String::from_utf8_lossy(&QUrl::toPercentEncoding(s)).into_owned() }
/// Adres wypełnionego formularza; za długi dziennik skraca od początku (najnowsze wpisy są na końcu).
pub fn report_url(what: &str, steps: &str, log: &str) -> String {
    let base = format!("{}?template=bug_report.yml&version={}&os={}&what={}&steps={}", ISSUES_URL, enc(&format!("{} (Chromium {})", txt::VERSION, chromium_version())), enc(os_label()), enc(cut_text(what, 1500)), enc(cut_text(steps, 1000)));
    let mut l = strip(log); if l.is_empty() { return base; }
    loop { let u = format!("{base}&log={}", enc(l)); if u.len() <= MAX_URL { return u; } let n = l.chars().count(); if n < 40 { return base; } l = last_chars(l, n * 4 / 5); }
}
fn cut_text(s: &str, n: usize) -> &str { let s = strip(s); s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i]) }
class! { pub struct ProblemDialog(QDialog) { pub d: LunaDialog } }
impl ProblemDialog {
    pub fn new(b: &Br) -> ProblemDialog {
        let d = LunaDialog::new(b.window(), "Zgłoś problem", "edit", DlgOpts { size: (620, 640), subtitle: "Luna otworzy gotowy formularz na GitHubie. Wyślesz go dopiero tam, po zalogowaniu, a zgłoszenie będzie publiczne.", ..DlgOpts::default() });
        let w = d.w; let (inner, l) = form(); l.addSpacing(8); let edit = |h: i64, hint: &str| { let e = QPlainTextEdit::new(); e.setObjectName(b"note"); e.setFixedHeight(h); e.setPlaceholderText(hint); e };
        section(&l, "Co się stało?", ""); let what = edit(96, "Na przykład: po przeciągnięciu karty na stronę podział ekranu się nie otwiera."); l.addWidget(what);
        section(&l, "Jak to powtórzyć?", ""); let steps = edit(84, "1. Otwórz dwie karty\n2. Przeciągnij drugą kartę na stronę"); l.addWidget(steps);
        let log = clean_log(last_chars(&read_text_lossy(&error_log()).unwrap_or_default(), 2500)); let has = !strip(&log).is_empty();
        let on = Rc::new(Cell::new(has)); let view = edit(150, ""); view.setPlainText(&log); l.addSpacing(EDGE);
        if has {   // użytkownik widzi dokładnie to, co trafi do formularza, i może to poprawić
            add_row(&l, switch_row("Dołącz koniec dziennika błędów", "Bez adresów stron, e-maili i nazwy użytkownika. Poniżej możesz sprawdzić i poprawić treść.", true, { let on = on.clone(); move |x| { on.set(x); view.setVisible(x); } })); l.addSpacing(8);
        }
        l.addWidget(view); view.setVisible(has); l.addSpacing(12);
        l.addWidget(lbl_wrap(&format!("Dołączona zostanie też wersja: Luna {} (Chromium {}), {}. Nie wpisuj haseł ani innych danych prywatnych.", txt::VERSION, chromium_version(), os_label()), "muted")); l.addStretch_i(1); dialog_scroll(&d.body, &inner);
        let br = b.clone(); let go = Rc::new(move || { br.open_url_new_tab(&report_url(&what.toPlainText(), &steps.toPlainText(), if on.get() { view.toPlainText() } else { String::new() }.as_str())); w.accept(); });
        let ok = d.footer(vec![], vec![btn("Anuluj", move || w.reject()), primary("Otwórz formularz", move || go())]);
        if let Some(&ok) = ok.get(1) { ok.setEnabled(false); what.on_textChanged(move || ok.setEnabled(!strip(&what.toPlainText()).is_empty())); }
        what.setFocus(); ProblemDialog::make(w, d)
    }
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn czysci_dziennik() {
        let t = clean_log("strona https://bank.example.com/konto?id=5 upadła\nFile \"C:\\Users\\Jan Nowak\\AppData\\x.dll\" +0x10\n/home/jan/.luna jan@example.com 192.168.1.7 tok_ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcdef");
        for zle in ["bank", "konto", "Jan", "Nowak", "jan", "192.168", "ABCDEF"] { assert!(!t.contains(zle), "{zle} w: {t}"); }
        for ok in ["upadła", "AppData\\x.dll", "+0x10", ".luna"] { assert!(t.contains(ok), "brak {ok} w: {t}"); }
    }
    #[test] fn adres_sie_miesci() {
        let u = report_url("ż & # opis", "krok", &"ąę\n".repeat(4000)); assert!(u.len() <= MAX_URL, "{}", u.len()); assert!(u.contains("&log=") && u.contains("what=%C5%BC%20%26%20%23%20opis"), "{}", &u[..300]);
        assert!(!report_url("a", "b", "  ").contains("&log="));
    }
}
