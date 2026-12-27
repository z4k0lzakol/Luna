//! „Rok w Lunie” w oknie: licznik minut i kart, otwieranie pokazu i jedno przypomnienie na przełomie roku.
use crate::prelude::*;

impl Browser {
    pub fn show_year(&self) {
        if !self.feature("year") { return self.notice().ask("„Rok w Lunie” jest wyłączony, więc nie zbiera danych.", vec![("Włącz".into(), self.act_fn(|b| b.open_settings("features")), true), ("Zamknij".into(), None, false)], "year"); }
        if YearStory::open(&self.br(), self.year_pick()).is_none() { self.notice().info("Podsumowanie zacznie się zapełniać od pierwszej otwartej strony.", 4500, "year"); }
    }
    /// „Twoja noc”: Księżyc z wybranego dnia.
    pub fn show_night(&self) { YourNight::open(&self.br(), None); }
    /// W styczniu od razu poprzedni rok, potem bieżący.
    fn year_pick(&self) -> Option<Period> { year_ready(std::time::SystemTime::now()).map(|y| Period { year: y, month: 0 }) }
    pub fn start_year(&self) {
        let me = self; year_log().set_on(self.feature("year")); if self.feature("year") { year_log().seed(&self.store.history(), crate::shield().map_or(0, |s| s.total.get())); }
        if let Some(d) = downloads() { d.finished.connect(self.w, |r| if living(r.0) && !(alive(r.page().0) && r.page().profile().isOffTheRecord()) { year_log().download(); }); }
        let t = QTimer::new_Object(self.w); t.on_timeout(bind!(me, | | me.year_minute())); t.start_i(60_000); self.later(70_000, |b| b.year_offer());
    }
    fn year_minute(&self) {
        unsafe extern "C" { fn l_idle_sec() -> i32; } if self.s.closing.get() { return; } let ws = windows(); let used = ws.iter().any(|b| b.w.isActiveWindow() && !b.private) && !screen_locked() && (unsafe { l_idle_sec() } < 300);
        year_log().minute(used, ws.iter().filter(|b| !b.private).map(|b| b.tabs().len() as i64).sum(), crate::shield().map_or(0, |s| s.total.get()));
    }
    fn year_offer(&self) {
        if !self.feature("year") || self.focusing() || screen_locked() { return; } let Some(y) = year_notice(&self.br()) else { return }; self.store.settings.set("year_told", y); self.store.save_soon();
        self.notice().ask_or_queue(&format!("Twój rok {y} w Lunie jest gotowy: krótki pokaz i plakat z Księżycami."), vec![("Zobacz".into(), self.act_fn(|b| b.show_year()), true), ("Później".into(), None, false)], "year");
    }
}
