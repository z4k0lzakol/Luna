//! „Obserwowane”: miejsca na stronach, których Luna pilnuje, z historią zmian.
use crate::{hooks::*, kit::question};
use luna_base::{ago, host_of, local_parts, now};
use luna_core::{qt::*, *};
use luna_page::watch::{EVERY, Watch, When, every_name, number, short, watcher};
use luna_ui::*;
use std::{cell::{Cell, OnceCell, RefCell}, time::{Duration, UNIX_EPOCH}};

const MON: [&str; 12] = ["sty", "lut", "mar", "kwi", "maj", "cze", "lip", "sie", "wrz", "paź", "lis", "gru"];
fn stamp(t: i64) -> String { let p = local_parts(UNIX_EPOCH + Duration::from_secs(t.max(0) as u64)); format!("{} {}  {:02}:{:02}", p[2], MON[(p[1] - 1).clamp(0, 11) as usize], p[3], p[4]) }
/// Liczba po polsku: „1 249,99”.
fn plain(v: f64) -> String {
    let c = (v.abs() * 100.0).round() as i64; let mut s = (c / 100).to_string(); let mut i = s.len(); while i > 3 { i -= 3; s.insert(i, ' '); } if c % 100 != 0 { s += &format!(",{:02}", c % 100); } if v < 0.0 { "-".to_owned() + &s } else { s }
}

class! {
    /// Szczegóły wybranego wpisu: bieżąca wartość, wykres liczb i ostatnie zmiany.
    pub struct WatchView(QWidget) { it: RefCell<Option<Watch>>, busy: Cell<bool> }
}
impl WatchView {
    fn new() -> WatchView { let w = sub_widget("WatchView", Nil); w.setFixedHeight(176); let me = WatchView::make(w, RefCell::default(), Cell::new(false)); w.set_paintEvent(bind!(me, |_e| me.paint())); me }
    fn set(&self, x: Option<Watch>, busy: bool) { *self.it.borrow_mut() = x; self.busy.set(busy); self.w.update(); }
    fn paint(&self) {
        let it = self.it.borrow(); let Some(x) = it.as_ref() else { return }; let p = Pt::aa(&self.w); let w = self.w.width() as f64;
        let text = |s: &str, x: f64, y: f64, w: f64, px: i64, wt: i64, c: &str, al: i64| { let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(px); f.setWeight(wt); p.setFont(&f); p.pen(c); let s = p.fontMetrics().elidedText(s, Qt::TextElideMode::ElideRight, w as i64); p.drawText_RectF_i_s(&rf(x, y, w + 2.0, px as f64 + 8.0), al, &s); };
        p.no_pen(); p.brush("#141416"); p.drawRoundedRect(&rf(0.0, 0.0, w, 176.0), 12.0, 12.0);
        let nums: Vec<(i64, f64)> = x.hist.iter().filter_map(|(t, s)| number(s).map(|n| (*t, n))).collect(); let chart = nums.len() >= 2 && nums.len() * 2 > x.hist.len(); let cut = if chart && w > 520.0 { w * 0.52 } else { w - 18.0 };
        text(x.value(), 18.0, 14.0, cut - 26.0, 21, 500, "#f2f2f4", 0x81);
        let state = if self.busy.get() { "sprawdzam teraz…".into() } else if x.lost { "nie widać tego miejsca na stronie – wskaż je ponownie".to_owned() } else if x.paused { "wstrzymane".into() } else if x.fresh { "pierwsze sprawdzenie w tle za chwilę".into() } else if x.fails > 0 { format!("strona się nie wczytała, ostatnio odczytane {}", ago(now() as i64 - x.ok)) } else { format!("sprawdzone {}", ago(now() as i64 - x.ok)) };
        text(&state, 18.0, 46.0, cut - 26.0, 12, 400, if x.lost { "#e8c27a" } else { "#8f8f96" }, 0x81);
        let rows: Vec<(usize, &(i64, String))> = x.hist.iter().enumerate().rev().take(4).collect();
        for (k, (i, (t, s))) in rows.iter().enumerate() {
            let y = 78.0 + k as f64 * 22.0; let on = k == 0; text(&stamp(*t), 18.0, y, 96.0, 12, 400, "#77777d", 0x81);
            let dir = if *i > 0 { match (number(&x.hist[i - 1].1), number(s)) { (Some(a), Some(b)) if a != b => if b < a { -1.0 } else { 1.0 }, _ => 0.0 } } else { 0.0 };
            if dir != 0.0 { let (cx, cy) = (124.0, y + 10.0); p.no_pen(); p.brush(if on { "#efe9d8" } else { "#8f8f96" }); p.polygon(&[(cx - 4.0, cy + 2.6 * dir), (cx + 4.0, cy + 2.6 * dir), (cx, cy - 3.0 * dir)]); }
            text(s, 138.0, y, cut - 146.0, 12, if on { 500 } else { 400 }, if on { "#e4e4e8" } else { "#a2a2a8" }, 0x81);
        }
        if cut > w - 20.0 { return; }
        let (lo, hi) = nums.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(x.1), a.1.max(x.1))); let span = if hi > lo { hi - lo } else { 1.0 }; let (x0, y0, cw, ch) = (cut + 14.0, 48.0, w - cut - 38.0, 92.0); let (t0, t1) = (nums[0].0 as f64, (now() as i64).max(nums[nums.len() - 1].0 + 1) as f64);
        text(&format!("najniżej {}", plain(lo)), x0, 146.0, cw / 2.0, 12, 400, "#8f8f96", 0x81); text(&format!("najwyżej {}", plain(hi)), x0 + cw / 2.0, 146.0, cw / 2.0, 12, 400, "#8f8f96", 0x82);
        let at = |t: f64, v: f64| (x0 + (t - t0) / (t1 - t0) * cw, y0 + ch - (v - lo) / span * ch); let mut pts = vec![]; for (i, (t, v)) in nums.iter().enumerate() { let q = at(*t as f64, *v); if i > 0 { pts.push((q.0, at(0.0, nums[i - 1].1).1)); } pts.push(q); } pts.push((x0 + cw, at(0.0, nums[nums.len() - 1].1).1));
        p.setPen_Pen(&pen(&col("#26262a"), 1.0)); for k in 0..3 { let y = y0 + ch * k as f64 / 2.0; p.polyline(&[(x0, y), (x0 + cw, y)]); } p.setPen_Pen(&round_pen(&col("#efe9d8"), 1.8)); p.brush("transparent"); p.polyline(&pts);
        p.no_pen(); p.brush("#efe9d8"); let q = pts[pts.len() - 1]; p.drawEllipse_PointF_f_f(&pf(q.0, q.1), 3.4, 3.4);
    }
}

class! { pub struct WatchDialog(QDialog) { pub d: LunaDialog, b: Br, pub list: QListWidget, view: WatchView, btns: OnceCell<Vec<QPushButton>>, shown: RefCell<Vec<i64>> } }
impl WatchDialog {
    pub fn new(b: &Br) -> WatchDialog {
        let d = LunaDialog::new(b.window(), "Obserwowane", "eye", DlgOpts { size: (780, 620), subtitle: "Ceny, terminy, oceny i inne miejsca na stronach, których Luna pilnuje za Ciebie. Sprawdza je w tle, dopóki jest uruchomiona, i daje znać o zmianie.", ..DlgOpts::default() });
        let list = row_list(false); let view = WatchView::new(); let me = WatchDialog::make(d.w, d.clone(), b.clone(), list, view.clone(), OnceCell::new(), RefCell::default());
        list.on_currentItemChanged(bind!(me, |_a, _b| me.update())); list.on_itemDoubleClicked(bind!(me, |_i| me.open_page())); list.setContextMenuPolicy(Qt::ContextMenuPolicy::CustomContextMenu); list.on_customContextMenuRequested(bind!(me, |p| if me.list.itemAt(&p).0 != std::ptr::null_mut() { me.options(&me.list.viewport().mapToGlobal(&p)); }));
        d.panel(&list, "eye", "Nic jeszcze nie obserwujesz", "Na dowolnej stronie kliknij prawym przyciskiem cenę, datę albo inny napis i wybierz „Obserwuj ten fragment…”."); d.body.addSpacing(8); d.body.addWidget(view.w);
        let f = d.footer(vec![primary("Otwórz stronę", bind!(me, | | me.open_page())), btn("Sprawdź teraz", bind!(me, | | me.check()))], vec![btn("Opcje", bind!(me, | | { let b = me.btns.get().map(|b| b[2]); if let Some(b) = b { me.options(&b.mapToGlobal(&QPoint::new_i_i(0, b.height() + 4))); } })), btn("Usuń", bind!(me, | | me.remove()))]);
        let _ = me.btns.set(f); watcher().changed.connect(me.w, bind!(me, |_x| me.fill())); me.fill(); me
    }
    fn sel(&self) -> Option<Watch> { let i = usize::try_from(self.list.currentRow()).ok()?; let id = *self.shown.borrow().get(i)?; watcher().get(id) }
    pub fn fill(&self) {
        let l = watcher().all(); let cur = self.sel().map(|x| x.id); let busy = watcher().busy(); let t = now() as i64; *self.shown.borrow_mut() = vec![]; self.list.clear(); *self.shown.borrow_mut() = l.iter().map(|x| x.id).collect();
        for x in &l {
            let state = if x.lost { "wskaż ponownie".into() } else if x.paused { "wstrzymane".into() } else if busy == Some(x.id) { "sprawdzam…".into() } else if x.fails > 0 { "strona się nie wczytała".into() } else { format!("sprawdzone {}", ago(t - x.ok)) };
            let sub = format!("{}  ·  {}  ·  {state}{}", host_of(&x.url), every_name(x.every), if x.news { "  ·  nowa wartość" } else { "" }); self.list.addItem(row_item(&x.name, Row { sub: &sub, side: &short(x.value(), 26), icon: Some(mini_icon(&x.name, &x.url)), data: x.id.into(), tip: &x.url, ..Row::default() }));
        }
        let none = l.is_empty(); self.d.show_empty(none, None); self.view.w.setVisible(!none); if !none { self.list.setCurrentRow(cur.and_then(|c| l.iter().position(|x| x.id == c)).unwrap_or(0) as i64); } self.update();
    }
    fn update(&self) {
        let s = self.sel(); let busy = s.as_ref().is_some_and(|x| watcher().busy() == Some(x.id)); if let Some(b) = self.btns.get() { for x in b { x.setEnabled(s.is_some()); } b[0].setText(if s.as_ref().is_some_and(|x| x.lost) { "Wskaż ponownie" } else { "Otwórz stronę" }); b[1].setEnabled(s.as_ref().is_some_and(|x| !x.lost) && !busy); }
        let id = s.as_ref().filter(|x| x.news).map(|x| x.id); self.view.set(s, busy); if let Some(id) = id { let me = self.clone(); single_shot(1200, bind!(me, | | if me.sel().is_some_and(|x| x.id == id) { watcher().seen(id); })); }
    }
    /// Otwiera stronę; gdy miejsce zniknęło – z prośbą o wskazanie go jeszcze raz.
    fn open_page(&self) {
        let Some(x) = self.sel() else { return }; watcher().seen(x.id); self.b.open_url_new_tab(&x.url); if x.lost { watcher().repick.set(x.id); self.b.notice().info("Kliknij prawym przyciskiem właściwe miejsce i wybierz „Obserwuj ten fragment…”. Historia zostanie zachowana.", 9000, "eye"); } self.w.accept();
    }
    fn check(&self) { if let Some(x) = self.sel() { watcher().check(x.id); } }
    fn options(&self, at: &QPoint) {
        let Some(x) = self.sel() else { return }; let m = QMenu::new_Widget(self.w); let id = x.id; let pick = |t: &str, on: bool, f: Box<dyn Fn()>| { let a = m.addAction(t); a.setCheckable(true); a.setChecked(on); a.on_triggered(move |_| f()); };
        for (n, t) in EVERY { pick(&format!("Sprawdzaj {t}"), x.every == n, Box::new(move || watcher().edit(id, |w| w.every = n))); } m.addSeparator();
        for k in [When::Any, When::Down, When::Up] { pick(&format!("Powiadamiaj {}", k.name()), x.when == k, Box::new(move || watcher().edit(id, |w| w.when = k))); } m.addSeparator();
        let me = self.clone(); m.addAction_Icon_s(&glyph("edit"), "Zmień nazwę…").on_triggered(bind!(me, |_c| if let Some(n) = luna_prompt(me.w, "Zmień nazwę", "Nazwa na liście i w powiadomieniach", &x.name, "edit") { watcher().edit(id, |w| w.name = short(&n, 80)); }));
        m.addAction_Icon_s(&glyph(if x.paused { "play" } else { "pause" }), if x.paused { "Wznów sprawdzanie" } else { "Wstrzymaj sprawdzanie" }).on_triggered(move |_| watcher().edit(id, |w| w.paused = !w.paused)); m.exec_Point(at); m.deleteLater();
    }
    fn remove(&self) { if let Some(x) = self.sel() && question(&self.w, "Przestać obserwować", &format!("Usunąć „{}” razem z historią zmian?", short(&x.name, 60))) { watcher().remove(x.id); } }
}
