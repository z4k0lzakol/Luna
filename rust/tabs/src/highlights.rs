//! Okno „Zakreślenia i notatki”.
use crate::{ext::Br, *};
use luna_base::host_of;
use luna_core::{qt::*, *};
use luna_home::tab_icon;
use luna_page::Highlights;
use luna_ui::*;
use std::rc::Rc;
use Qt::ItemDataRole::UserRole;

class! {
    /// Wszystkie zakreślenia i notatki: strona → fragmenty; dwuklik otwiera stronę.
    pub struct HighlightsDialog(QDialog) { pub dlg: LunaDialog, br: Br, pub list: QListWidget }
}
fn newest(v: &V) -> f64 { v.l().iter().map(|h| h.get("t").f()).reduce(f64::max).unwrap_or(0.0) }
impl HighlightsDialog {
    pub fn new(browser: Rc<dyn TabBrowser>) -> HighlightsDialog {
        let dlg = LunaDialog::new(browser.window(), "Zakreślenia i notatki", "edit", DlgOpts { size: (720, 580), subtitle: "Zakreślenia wracają, gdy otworzysz stronę ponownie. Dwuklik otwiera stronę.", ..DlgOpts::default() });
        let list = row_list(false); let me = HighlightsDialog::make(dlg.w, dlg.clone(), Br::new(browser, &dlg.w), list); list.on_itemDoubleClicked(bind!(me, |it| me.open(&it)));
        dlg.panel(&list, "edit", "Brak zakreśleń", "Zaznacz tekst na stronie → prawy przycisk → Zakreśl.");
        dlg.footer(vec![primary("Otwórz stronę", bind!(me, | | me.open(&me.list.currentItem())))], vec![btn("Usuń zaznaczone", bind!(me, | | me.remove()))]); me.fill(); me
    }
    pub fn fill(&self) {
        self.list.clear(); let mut data = Highlights::data().items(); let none = data.is_empty(); data.sort_by(|a, b| newest(&b.1).total_cmp(&newest(&a.1)));
        for (url, v) in data {
            let items = v.l(); let n = items.len(); let word = if n == 1 { "zakreślenie" } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) { "zakreślenia" } else { "zakreśleń" };
            let t = items.at(0).get("title").s(); let t = if t.is_empty() { url.to_string() } else { t };
            self.list.addItem(row_item(&t, Row { sub: &host_of(&url), side: &format!("{n} {word}"), icon: Some(mini_icon(&t, &url)), data: vec![V::from(&*url), V::Null].into(), tip: &url, ..Row::default() }));
            for h in items.iter() {
                let txt: Vec<char> = h.get("text").s().replace('\n', " ").chars().collect(); let (short, note) = (txt.iter().take(160).collect::<String>(), h.get("note").s().chars().take(120).collect::<String>());
                self.list.addItem(row_item(&format!("„{short}{}”", if txt.len() > 160 { "…" } else { "" }), Row { sub: &note, icon: Some(tab_icon(None, Some(&h.get("color").s_or("#fff176")), false)), data: vec![V::from(&*url), h.get("id")].into(), indent: 26, ..Row::default() }));
            }
        }
        self.dlg.show_empty(none, None);
    }
    fn data(it: &QListWidgetItem) -> Option<(String, String)> { if it.is_null() { return None; } let d = V::from(it.data(UserRole)); Some((d.at(0).str()?.to_owned(), d.at(1).s())) }
    fn open(&self, it: &QListWidgetItem) { if let (Some(d), Some(b)) = (Self::data(it), self.br.get()) { b.open_url_new_tab(&d.0, ""); self.w.accept(); } }
    fn remove(&self) {
        let Some((url, id)) = Self::data(&self.list.currentItem()) else { return };
        if id.is_empty() { Highlights::data().pop(&Highlights::key(&url)); Highlights::save(); } else { Highlights::remove(&url, &id); } self.fill();
    }
    /// Pokazuje okno, czeka na zamknięcie i usuwa je.
    pub fn exec(&self) { self.dlg.exec(); self.w.deleteLater(); }
}
