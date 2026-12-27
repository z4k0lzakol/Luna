//! Lokalizacja pogody: automatycznie (z urządzenia, a bez zgody przybliżona z adresu IP) albo ręcznie – wyszukiwarka miejscowości pokazuje województwo,
//! powiat, kraj i współrzędne, więc da się rozróżnić miejscowości o tej samej nazwie.
use crate::{fmt::py_group, kit::*};
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use std::cell::{Cell, RefCell};

const HINT: (&str, &str) = ("Wyszukaj miejscowość", "Lista pokaże województwo, powiat i współrzędne.");
class! { pub struct WeatherPlaceDialog(QDialog) { pub dlg: LunaDialog, store: Store, pub search: QLineEdit, pub list: QListWidget, cities: RefCell<Vec<Dict>>, seq: Cell<u64>, t: QTimer } }
impl WeatherPlaceDialog {
    pub fn new(parent: impl Ptr<QWidget>, store: &Store) -> WeatherPlaceDialog {
        let dlg = LunaDialog::new(parent, "Lokalizacja pogody", "search", DlgOpts { size: (600, 520), ..DlgOpts::default() }); let w = dlg.w; let c = store.settings.get("weather_city"); let auto = store.weather_auto(); let extra = |t: String, a: &str, b: &str| if t.is_empty() { t } else { format!("{a}{t}{b}") };
        dlg.sub.setText(&if c.truthy() { format!("Teraz: {}{} (ustawione ręcznie)", c.get("name").s(), extra(c.get("region").s(), " · ", "")) } else { format!("Teraz: automatycznie{}", extra(auto, " (", ")")) }); dlg.sub.setVisible(true);
        let b = push("  Wykryj automatycznie"); b.setIcon(&glyph("pin")); hand(&b); dlg.body.addWidget(b); dlg.body.addWidget(lbl_wrap("Lokalizacja tego komputera – zmienia się sama, gdy zmienisz miejsce. Bez zgody systemu Luna ustala ją w przybliżeniu z połączenia z internetem.", "muted")); dlg.section("Albo ustaw ręcznie");
        let search = glass_in(HINT.0); search.setClearButtonEnabled(true); dlg.body.addWidget(search); let t = timer(&w, true); let list = row_list(false); dlg.panel(&list, "search", HINT.0, HINT.1); dlg.show_empty(true, None);
        let me = WeatherPlaceDialog::make(w, dlg, store.clone(), search, list, RefCell::default(), Cell::new(0), t); b.on_clicked(bind!(me, |_c| { me.store.set_geo(true); me.store.auto_city(); me.w.accept(); })); t.on_timeout(bind!(me, | | me.find()));
        search.on_textChanged(move |_| t.start_i(350)); search.on_returnPressed(bind!(me, | | me.enter())); list.on_itemActivated(bind!(me, |_i| me.ok())); me.dlg.footer(vec![], vec![btn("Anuluj", move || w.reject()), primary("Wybierz", bind!(me, | | me.ok()))]); search.setFocus(); me
    }
    pub fn find(&self) {
        let q = self.search.text(); let q = strip(&q); if q.chars().count() < 2 { self.cities.borrow_mut().clear(); self.list.clear(); self.dlg.show_empty(true, Some(HINT)); return; }
        let me = self.clone(); let n = self.seq.get() + 1; self.seq.set(n); self.dlg.show_empty(true, Some(("Szukam…", ""))); self.store.find_cities(q, bind!(me, |v| match v { Some(v) => me.fill(v, n), None if n == me.seq.get() && me.w.isVisible() => { me.cities.borrow_mut().clear(); me.list.clear(); me.dlg.show_empty(true, Some(("Brak połączenia", "Sprawdź internet i spróbuj jeszcze raz."))); } None => {} }));
    }
    /// Pokazuje wyniki wyszukiwania numer `n` (starsze są pomijane).
    pub fn fill(&self, v: Vec<Dict>, n: u64) {
        if n != self.seq.get() || !self.w.isVisible() { return; } *self.cities.borrow_mut() = v.clone(); self.list.clear();
        for (k, c) in v.iter().enumerate() { let p = c.get("pop"); let side = if p.truthy() { format!("{} mieszk.", py_group(p.f(), 0)) } else { String::new() }; self.list.addItem(row_item(&city_title(c), Row { sub: &city_details(c), side: &side, icon: Some(glyph_c("pin", "#8c8c8c")), data: (k as i64).into(), ..Row::default() })); }
        if v.is_empty() { self.dlg.show_empty(true, Some(("Nie znaleziono", &format!("Brak miejscowości „{}”.", strip(&self.search.text()))))); } else { self.list.setCurrentRow(0); self.dlg.show_empty(false, None); }
    }
    fn enter(&self) { if self.t.isActive() { self.t.stop(); self.find(); } else if !self.cities.borrow().is_empty() { self.ok(); } }
    pub fn ok(&self) { let it = self.list.currentItem(); if it.is_null() { return; } let c = it.data(Qt::ItemDataRole::UserRole).as_i64().and_then(|i| self.cities.borrow().get(i as usize).cloned()); if let Some(c) = c { self.store.set_city(&c); self.w.accept(); } }
    /// true – wybrano miejsce (ręcznie albo automatycznie).
    pub fn exec(&self) -> bool { let r = self.dlg.exec(); self.w.deleteLater(); r }
}
