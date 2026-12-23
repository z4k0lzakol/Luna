//! Zachowane teksty: lista z ostatniej doby – kopiowanie, powrót na stronę, usuwanie.
use crate::hooks::*;
use luna_base::{ago, host_of, odm, split_ws};
use luna_core::{qt::*, *};
use luna_secure::{Draft, drafts};
use luna_ui::*;
use std::cell::{OnceCell, RefCell};

class! { pub struct DraftsDialog(QDialog) { pub d: LunaDialog, b: Br, pub list: QListWidget, view: QPlainTextEdit, all: RefCell<Vec<Draft>>, btns: OnceCell<Vec<QPushButton>> } }
impl DraftsDialog {
    pub fn new(b: &Br) -> DraftsDialog {
        let d = LunaDialog::new(b.window(), "Zachowane teksty", "text", DlgOpts { size: (760, 580), subtitle: "Dłuższe teksty wpisane na stronach w ciągu ostatniej doby. Są zaszyfrowane, zostają na tym komputerze i po 24 godzinach znikają same. Haseł, danych kart i tekstów z okna prywatnego Luna nie zachowuje.", ..DlgOpts::default() });
        let list = row_list(false); let view = QPlainTextEdit::new(); view.setReadOnly(true); view.setFixedHeight(150); let me = DraftsDialog::make(d.w, d.clone(), b.clone(), list, view, RefCell::default(), OnceCell::new());
        list.on_currentItemChanged(bind!(me, |_a, _b| me.update())); list.on_itemDoubleClicked(bind!(me, |_i| me.open_page()));
        d.panel(&list, "text", "Nie ma zachowanych tekstów", "Gdy zaczniesz pisać dłuższy tekst w formularzu, na forum albo w poczcie, Luna będzie go tu trzymać przez dobę."); d.body.addSpacing(8); d.body.addWidget(view);
        let f = d.footer(vec![primary("Kopiuj", bind!(me, | | me.copy())), btn("Otwórz stronę", bind!(me, | | me.open_page()))], vec![btn("Usuń", bind!(me, | | me.remove())), btn("Usuń wszystkie", bind!(me, | | me.clear()))]);
        let _ = me.btns.set(f); me.fill(); me
    }
    pub fn fill(&self) {
        let now = now(); let l = drafts().all(now as i64); self.list.clear();
        for (i, x) in l.iter().enumerate() {
            let one = split_ws(&x.text).join(" "); let n = x.text.chars().count() as i64; let mut sub = format!("{}  ·  {n} {}", host_of(&x.url), odm(n, "znak", "znaki", "znaków")); if !x.label.is_empty() { sub += &format!("  ·  {}", x.label); } if x.sent != 0 { sub += "  ·  wysłany"; }
            self.list.addItem(row_item(&one.chars().take(90).collect::<String>(), Row { sub: &sub, side: &ago(now as i64 - x.ts), icon: Some(mini_icon(&x.title, &x.url)), data: (i as i64).into(), tip: &x.title, ..Row::default() }));
        }
        *self.all.borrow_mut() = l; let none = self.list.count() == 0; self.d.show_empty(none, None); self.view.setVisible(!none); if !none { self.list.setCurrentRow(0); } self.update();
    }
    fn sel(&self) -> Option<Draft> { let i = self.list.currentRow(); usize::try_from(i).ok().and_then(|i| self.all.borrow().get(i).cloned()) }
    fn update(&self) { let s = self.sel(); self.view.setPlainText(s.as_ref().map_or("", |x| &x.text)); if let Some(b) = self.btns.get() { for (i, b) in b.iter().enumerate() { b.setEnabled(if i == 3 { self.list.count() > 0 } else { s.is_some() }); } } }
    fn copy(&self) { if let Some(x) = self.sel() { QGuiApplication::clipboard().setText(&x.text); self.b.notice().info("Tekst skopiowany.", 2500, "copy"); } }
    /// Strona otwiera się w nowej karcie; gdy pole będzie puste, Luna sama zaproponuje wpisanie tekstu.
    fn open_page(&self) { if let Some(x) = self.sel() { drafts().mark(&x.page, &x.key, 0); drafts().flush(); self.b.open_url_new_tab(&x.url); self.w.accept(); } }
    fn remove(&self) { if let Some(x) = self.sel() { drafts().remove(&x.page, &x.key); drafts().flush(); self.fill(); } }
    fn clear(&self) { if luna_confirm(self.w, "Usuń zachowane teksty", "Usunąć wszystkie zachowane teksty? Tego nie można cofnąć.", "Usuń", "trash") { drafts().clear(); self.fill(); } }
}
