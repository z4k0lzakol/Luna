//! „Obserwuj fragment” w oknie: wskazanie miejsca, sprawdzanie co kilka godzin i powiadomienia o zmianie.
use crate::prelude::*;
use luna_page::watch::{number, short, every_name};

impl Browser {
    pub fn show_watched(&self) { WatchDialog::new(&self.br()).exec(); }
    /// Podświetla miejsce pod kursorem i pyta, czy je obserwować; `up` – o ile poziomów szerzej.
    pub fn watch_pick(&self, v: &WebView, at: Option<(i64, i64)>, up: i64) {
        let (me, v2) = (self, v.clone());
        luna_page::pick_element(v, at, up, bind!(me, |d| {
            let (v3, no) = (v2.clone(), "W tym miejscu nie ma tekstu do obserwowania. Kliknij dokładnie na cenie, dacie albo napisie."); let sel = d.get("sel").s(); if sel.is_empty() { return me.notice().info(no, 4500, "eye"); }
            picked_place(&v2.w, &sel, bind!(me, |p| {
                let Some(p) = p else { pick_cancel(&v3); return me.notice().info(no, 4500, "eye") }; let (a, b, c, t) = (v3.clone(), v3.clone(), v3.clone(), short(&p.text, 70));
                me.notice().ask(&format!("Obserwować „{t}”?"), vec![("Obserwuj".into(), me.act_fn(move |x| x.watch_add(&a, &p)), true), ("Większy obszar".into(), me.act_fn(move |x| x.watch_pick(&b, None, 1)), false), ("Anuluj".into(), Some(Rc::new(move || pick_cancel(&c))), false)], "eye");
            }));
        }));
    }
    fn watch_add(&self, v: &WebView, p: &Place) {
        if !v.exists() { return; } pick_cancel(v); let w = watcher(); let url = v.url(); let old = w.get(w.repick.replace(0)).filter(|o| host_of(&o.url) == host_of(&url));
        let id = match old { Some(o) => { w.move_to(o.id, &url, p.clone()); o.id } None => w.add(&url, &v.w.title(), &v.container, p.clone()) };
        self.notice().info(&format!("Gotowe. Luna sprawdzi to miejsce {} i da znać o zmianie. Lista: menu Luny, „Obserwowane”.", w.get(id).map_or("co 6 godzin", |x| every_name(x.every))), 7000, "eye"); self.later(4000, move |_| watcher().check(id));
    }
    /// Raz na program: zegar sprawdzania i powiadomienia.
    pub fn start_watching(&self) {
        let (me, w) = (self, watcher()); let t = QTimer::new_Object(self.w); t.on_timeout(bind!(me, | | me.watch_tick())); t.start_i(60_000); self.later(45_000, |b| b.watch_tick());
        w.found.connect(self.w, bind!(me, |(id, old)| { let Some(x) = watcher().get(id) else { return }; let (o, n) = (short(&old, 60), short(x.value(), 60));
            let what = match (number(&old), number(x.value())) { (Some(a), Some(b)) if b < a => "mniej niż ostatnio", (Some(a), Some(b)) if b > a => "więcej niż ostatnio", _ => "zmieniło się" }; let text = if o == n { format!("{}: treść się zmieniła.", short(&x.name, 60)) } else { format!("{}\n{o} → {n} ({what})", short(&x.name, 60)) };
            SiteNotifications::toast("Zmiana na obserwowanej stronie", &text, Some(Rc::new(bind!(me, | | { me.w.raise_(); me.w.activateWindow(); watcher().seen(id); me.open_url_new_tab(&x.url, &x.container); })))); }));
        w.missing.connect(self.w, bind!(me, |id| if let Some(x) = watcher().get(id) { me.notice().ask_or_queue(&format!("Luna nie widzi już obserwowanego miejsca: „{}”. Strona się zmieniła albo wymaga zalogowania.", short(&x.name, 50)), vec![("Pokaż".into(), me.act_fn(|b| b.show_watched()), true), ("Później".into(), None, false)], "eye"); }));
    }
    fn watch_tick(&self) { if self.feature("watch") && !self.s.closing.get() { watcher().check_due(); } }
}
