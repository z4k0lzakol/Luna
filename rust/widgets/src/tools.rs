//! Notatki, zadania, Pomodoro, schowek, kalkulator, tłumacz, odliczanie, hasła i QR, próbnik kolorów, konwerter, licznik tekstu.
use crate::{calc::*, fmt::*, hooks::*, kit::*, qr::*};
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use regex::Regex;
use std::{cell::{Cell, RefCell}, path::Path, rc::Rc, sync::LazyLock, time::Instant};
use Qt::AlignmentFlag as Al;

fn set_clip(t: &str) { QGuiApplication::clipboard().setText(t); }

// ---------------------------------------------------------------- notatki i zadania
pub struct NotesWidget { f: W<WidgetFrame>, pub edit: QPlainTextEdit, t: QTimer }
impl NotesWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let edit = QPlainTextEdit::new(); edit.setObjectName(b"note"); edit.setMinimumHeight(150); edit.setPlaceholderText("Szybkie notatki… (zapisują się automatycznie)");
        edit.setPlainText(&f.store.settings.get("notes").s()); f.lay.addWidget(edit); let t = timer(&f.w, true);
        let me = Rc::new(NotesWidget { f: f.weak(), edit, t }); t.on_timeout(wk!(me, | | me.save())); edit.on_textChanged(move || t.start_i(700)); me   // autozapis po przerwie w pisaniu
    }
    pub fn save(&self) {
        let Some(f) = self.f.up() else { return }; self.t.stop(); f.store.settings.set("notes", self.edit.toPlainText()); f.store.save_soon();
        for w in same_widgets(&f) { if let Some(i) = w.widget() { i.reload(); } }
    }
}
impl Widget for NotesWidget {
    fn reload(&self) {   // notatka zmieniona w drugim oknie
        let Some(f) = self.f.up() else { return }; let t = f.store.settings.get("notes").s();
        if !self.t.isActive() && self.edit.toPlainText() != t { self.edit.blockSignals(true); self.edit.setPlainText(&t); self.edit.blockSignals(false); }
    }
    fn teardown(&self) { if self.t.isActive() { self.t.stop(); self.save(); } }
    any!();
}

pub struct TodoWidget { f: W<WidgetFrame>, pub inp: QLineEdit, rows: QVBoxLayout }
impl TodoWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let inp = glass_in("Dodaj zadanie i naciśnij Enter"); let rows = vbox(2); f.lay.addWidget(inp); f.lay.addLayout(rows);
        let me = Rc::new(TodoWidget { f: f.weak(), inp, rows }); f.menu.addAction_s_cb("Usuń ukończone", wk!(me, | | me.clear_done())); inp.on_returnPressed(wk!(me, | | me.add())); me.render(); me
    }
    /// Jedna lista wspólna dla wszystkich okien.
    pub fn items(&self) -> List { self.f.up().map(|f| f.store.settings.sublist("todo")).unwrap_or_default() }
    fn save(&self) {
        let Some(f) = self.f.up() else { return }; f.store.save_soon();
        for w in same_widgets(&f) { let w = w.weak(); single_shot(0, move || with::<TodoWidget>(&w, |m| m.render())); }
    }
    pub fn add(&self) { let t = self.inp.text(); let t = strip(&t); if !t.is_empty() { self.items().insert(0, dict! {"t" => t, "d" => false}); self.inp.clear(); self.save(); self.render(); } }
    pub fn clear_done(&self) { self.items().retain(|x| !x.get("d").truthy()); self.save(); self.render(); }
    pub fn render(&self) {
        empty(&self.rows); let items = self.items();
        for it in items.iter() {
            let (t, d) = (it.get("t").s(), it.get("d").truthy()); let cb = ElideCheck::new(&t); let w = cb.w; w.setObjectName(b"todo"); w.setChecked(d); w.setToolTip(&t);
            w.setStyleSheet(if d { "color:#7a7a7a; text-decoration:line-through;" } else { "" }); let wf = self.f.clone(); w.on_toggled(move |v| with::<TodoWidget>(&wf, |m| m.toggled(&it, v))); self.rows.addWidget(w);
        }
        if items.is_empty() { self.rows.addWidget(lbl("Brak zadań. Świetnie!", "muted")); }
    }
    fn toggled(&self, it: &V, v: bool) { it.d().set("d", v); self.save(); let wf = self.f.clone(); single_shot(0, move || with::<TodoWidget>(&wf, |m| m.render())); if v { ui_sound("tick", 1.0, 0); } }
}
impl Widget for TodoWidget { fn reload(&self) { self.render(); } any!(); }

// ---------------------------------------------------------------- Pomodoro
pub struct PomodoroWidget { f: W<WidgetFrame>, time: QLabel, state: QLabel, pub go: QPushButton, work: Cell<bool>, left: Cell<i64>, end: Cell<Option<(Instant, i64)>>, ui: QTimer, alarm: QTimer }
impl PomodoroWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let l = f.lay; let time = al(lbl("25:00", "clock"), Al::AlignCenter); let state = al(lbl("Praca · 25 min", "muted2"), Al::AlignCenter); let row = hbox(6); let (go, rs, sw) = (push("Start"), push("Reset"), push("Przerwa / praca"));
        row.addWidget(go); row.addWidget(rs); l.addWidget(time); l.addWidget(state); l.addLayout(row); l.addWidget(sw); let (ui, alarm) = (timer(&f.w, false), timer(&f.w, true));
        let me = Rc::new(PomodoroWidget { f: f.weak(), time, state, go, work: Cell::new(true), left: Cell::new(25 * 60), end: Cell::new(None), ui, alarm });
        go.on_clicked(wk!(me, |_c| me.toggle_run())); rs.on_clicked(wk!(me, |_c| me.reset())); sw.on_clicked(wk!(me, |_c| me.switch()));
        ui.on_timeout(wk!(me, | | me.tick()));   // odświeżanie widoku (tylko gdy widoczny)
        alarm.on_timeout(wk!(me, | | me.finish()));   // działa też w tle
        me
    }
    fn mode(&self) -> (&'static str, i64) { if self.work.get() { ("Praca", 25 * 60) } else { ("Przerwa", 5 * 60) } }
    pub fn remaining(&self) -> i64 { match self.end.get() { Some((t, n)) => ((n as f64 - t.elapsed().as_secs_f64()).round_ties_even() as i64).max(0), None => self.left.get() } }
    pub fn tick(&self) { let r = self.remaining(); let (m, n) = self.mode(); self.time.setText(&format!("{:02}:{:02}", r / 60, r % 60)); self.go.setText(if self.end.get().is_some() { "Pauza" } else { "Start" }); self.state.setText(&format!("{m} · {} min", n / 60)); }
    pub fn toggle_run(&self) {
        let Some(f) = self.f.up() else { return };
        if self.end.get().is_some() { self.left.set(self.remaining()); self.end.set(None); self.alarm.stop(); self.ui.stop(); }
        else { let n = self.left.get(); self.end.set(Some((Instant::now(), n))); self.alarm.start_i(n * 1000); if f.running.get() { self.ui.start_i(1000); } }
        self.focus(&f, self.end.get().is_some() && self.work.get()); self.tick();
    }
    fn focus(&self, f: &WidgetFrame, on: bool) {
        let Some(b) = browser(f) else { return }; if !f.store.feature("focus_pomodoro") { return; }
        if on { b.start_focus(self.left.get()); } else if b.focus_from_pomodoro() { b.end_focus(); }
    }
    pub fn reset(&self) {
        if let (Some(_), Some(f)) = (self.end.get(), self.f.up()) { self.focus(&f, false); }
        self.end.set(None); self.alarm.stop(); self.ui.stop(); self.left.set(self.mode().1); self.tick();
    }
    pub fn switch(&self) { self.work.set(!self.work.get()); self.reset(); }
    /// Koniec odliczania: dźwięk, zmiana trybu, powiadomienie telefonu.
    pub fn finish(&self) {
        QApplication::beep(); self.end.set(None); self.ui.stop(); self.work.set(!self.work.get()); let (m, n) = self.mode(); self.left.set(n); self.tick();
        let t = format!("Koniec! Teraz: {}", m.to_lowercase()); self.state.setText(&t); let h = widget_hooks(|h| h.notify_phones.borrow().clone()); if let Some(h) = h { h("Pomodoro", &t, "pomodoro"); }
    }
}
impl Widget for PomodoroWidget {
    fn start(&self) { self.tick(); if self.end.get().is_some() { self.ui.start_i(1000); } }
    fn stop(&self) { self.ui.stop(); }
    fn teardown(&self) { self.alarm.stop(); self.ui.stop(); }
    any!();
}

// ---------------------------------------------------------------- schowek
pub struct ClipboardWidget { f: W<WidgetFrame>, rows: QVBoxLayout, hist: RefCell<Vec<String>>, own: Cell<bool>, t: QTimer, sub: u64 }
impl ClipboardWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let rows = vbox(3); f.lay.addLayout(rows); f.lay.addWidget(lbl_wrap("Historia tylko w pamięci – nie zapisuje się na dysku.", "muted")); let t = timer(&f.w, true);
        let sub = clipboard_changed().connect(f.w, move |_| t.start_i(150));   // nasłuch zdejmowany w teardown()
        let me = Rc::new(ClipboardWidget { f: f.weak(), rows, hist: RefCell::default(), own: Cell::new(false), t, sub });
        f.menu.addAction_s_cb("Wyczyść historię", wk!(me, | | me.clear())); t.on_timeout(wk!(me, | | me.capture())); me.render(); me
    }
    pub fn capture(&self) {
        if self.own.replace(false) { return; } let t = QGuiApplication::clipboard().text(); let t = strip(&t);
        if t.is_empty() || txt::SECRET_CLIP().at(0) == *t { return; }   // hasło skopiowane przez menedżer haseł
        { let mut h = self.hist.borrow_mut(); if h.first().is_some_and(|x| x == t) { return; } h.retain(|x| x != t); h.truncate(7); h.insert(0, t.to_owned()); }
        self.render();
    }
    pub fn clear(&self) { self.hist.borrow_mut().clear(); self.render(); }
    pub fn copy(&self, t: &str) { self.own.set(true); set_clip(t); }
    /// Zapamiętane teksty, od najnowszego.
    pub fn history(&self) -> Vec<String> { self.hist.borrow().clone() }
    fn render(&self) {
        empty(&self.rows); let hist = self.history();
        for t in &hist {
            let b = ElideButton::new(&(cut(&t.replace('\n', " "), 42) + if t.chars().count() > 42 { "…" } else { "" })); b.w.setObjectName(b"clipitem"); b.w.setToolTip("Kliknij, aby skopiować ponownie");
            let (wf, t) = (self.f.clone(), t.clone()); b.w.on_clicked(move |_| with::<ClipboardWidget>(&wf, |m| m.copy(&t))); self.rows.addWidget(b.w);
        }
        if hist.is_empty() { self.rows.addWidget(lbl("Skopiuj coś, a pojawi się tutaj.", "muted")); }
    }
}
impl Widget for ClipboardWidget { fn teardown(&self) { clipboard_changed().disconnect(self.sub); self.t.stop(); } any!(); }

// ---------------------------------------------------------------- kalkulator i tłumacz
pub struct CalcWidget { pub inp: QLineEdit, pub res: QLabel, hist: QVBoxLayout, log: RefCell<Vec<(String, String)>> }
fn calc(t: &str) -> Option<String> { calc_fmt(&safe_eval(t)?) }
impl CalcWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let inp = glass_in("np. 2*(3+4) , sqrt(81) , 12%5"); let res = lbl("", "temp"); selectable(&res); let hist = vbox(2); f.lay.addWidget(inp); f.lay.addWidget(res); f.lay.addLayout(hist);
        let me = Rc::new(CalcWidget { inp, res, hist, log: RefCell::default() }); inp.on_returnPressed(wk!(me, | | me.run())); inp.on_textChanged(move |t| { res.setText(&calc(&t).map_or(String::new(), |r| format!("= {r}"))); }); me
    }
    pub fn run(&self) {
        let t = self.inp.text(); let Some(r) = calc(&t) else { self.res.setText("błąd"); return };
        { let mut l = self.log.borrow_mut(); l.truncate(3); l.insert(0, (t, r.clone())); } self.inp.setText(&r); empty(&self.hist);
        for (a, b) in self.log.borrow().clone() { self.hist.addWidget(lbl(&format!("{a} = {b}"), "muted")); }
    }
}
impl Widget for CalcWidget { any!(); }

const LANGS: [(&str, &str); 8] = [("pl", "Polski"), ("en", "Angielski"), ("de", "Niemiecki"), ("es", "Hiszpański"), ("fr", "Francuski"), ("it", "Włoski"), ("uk", "Ukraiński"), ("cs", "Czeski")];
pub struct TranslateWidget { f: W<WidgetFrame>, pub src: QPlainTextEdit, pub a: QComboBox, pub b: QComboBox, pub out: QLabel, seq: Cell<u64> }
impl TranslateWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let l = f.lay; let src = QPlainTextEdit::new(); src.setObjectName(b"note"); src.setFixedHeight(70); src.setPlaceholderText("Wpisz tekst do przetłumaczenia…"); let row = hbox(6);
        let (a, b) = (shrinkable(QComboBox::new()), shrinkable(QComboBox::new())); for (c, n) in LANGS { a.addItem_s_v(n, &c.into()); b.addItem_s_v(n, &c.into()); } a.setCurrentIndex(0); b.setCurrentIndex(1);
        let sw = tool("swap", 16, 28, ""); sw.on_clicked(move |_| swap(&a, &b)); row.addWidget_Widget_i(a, 1); row.addWidget(sw); row.addWidget_Widget_i(b, 1);
        let out = lbl_wrap("", "muted2"); selectable(&out); let cp = push("Kopiuj wynik"); cp.on_clicked(move |_| set_clip(&out.text())); l.addWidget(src); l.addLayout(row); l.addWidget(out); l.addWidget(cp); let t = timer(&f.w, true);
        let me = Rc::new(TranslateWidget { f: f.weak(), src, a, b, out, seq: Cell::new(0) }); t.on_timeout(wk!(me, | | me.go()));
        src.on_textChanged(move || t.start_i(700));   // tłumaczy po przerwie w pisaniu
        a.on_currentIndexChanged(move |_| t.start_i(200)); b.on_currentIndexChanged(move |_| t.start_i(200)); me
    }
    pub fn go(&self) {
        let Some(f) = self.f.up() else { return }; let t = self.src.toPlainText(); let t = cut(strip(&t), 480); if t.is_empty() { self.out.setText(""); return; }
        let n = self.seq.get() + 1; self.seq.set(n); self.out.setText("Tłumaczę…"); let pair = format!("{}|{}", self.a.currentData().as_str().unwrap_or(""), self.b.currentData().as_str().unwrap_or("")); let wf = self.f.clone();
        net(&f, &format!("https://api.mymemory.translated.net/get?q={}&langpair={}", quote(&t, "/"), quote(&pair, "/")), false, move |r| with::<TranslateWidget>(&wf, |m| if n == m.seq.get() {   // nieaktualne odpowiedzi pomijamy
            m.out.setText(&r.json.get("responseData").get("translatedText").str().map_or_else(|| "Nie udało się przetłumaczyć (limit lub brak sieci).".into(), unescape));
        }));
    }
}
impl Widget for TranslateWidget { any!(); }
fn swap(a: &QComboBox, b: &QComboBox) { let (i, j) = (a.currentIndex(), b.currentIndex()); a.setCurrentIndex(j); b.setCurrentIndex(i); }

// ---------------------------------------------------------------- odliczanie
/// Odliczanie dni, godzin i minut do wybranej daty (np. urlop, egzamin, premiera).
pub struct CountdownWidget { f: W<WidgetFrame>, title: QLabel, cells: [QLabel; 3], when: QLabel, pub edit_box: QWidget, pub name_in: QLineEdit, pub dt: QDateTimeEdit, timer: QTimer }
impl CountdownWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let title = lbl("", "h3"); f.lay.addWidget(title); let row = hbox(8);
        let cells = ["dni", "godz.", "min"].map(|name| { let c = vbox(0); let n = al(lbl("–", "clock"), Al::AlignCenter); c.addWidget(n); c.addWidget(al(lbl(name, "muted"), Al::AlignCenter)); row.addLayout_Layout_i(c, 1); n });
        f.lay.addLayout(row); let when = al(lbl("", "muted2"), Al::AlignCenter); f.lay.addWidget(when); let edit_box = clear_widget(); let e = QVBoxLayout::new_Widget(edit_box); e.setContentsMargins(0, 4, 0, 0);
        let name_in = glass_in("Nazwa celu, np. Urlop"); let dt = QDateTimeEdit::new_DateTime(&current().addDays(7)); dt.setCalendarPopup(true); dt.setDisplayFormat("dd.MM.yyyy HH:mm"); let ok = push("Zapisz");
        e.addWidget(name_in); e.addWidget(dt); e.addWidget(ok); f.lay.addWidget(edit_box); let t = timer(&f.w, false);
        let me = Rc::new(CountdownWidget { f: f.weak(), title, cells, when, edit_box, name_in, dt, timer: t }); ok.on_clicked(wk!(me, |_c| me.save())); f.menu.addAction_s_cb("Zmień cel…", wk!(me, | | me.edit()));
        t.on_timeout(wk!(me, | | me.tick())); edit_box.setVisible(!f.store.settings.get("countdown").truthy()); me.tick(); me
    }
    pub fn edit(&self) {
        let Some(f) = self.f.up() else { return }; let c = f.store.settings.get("countdown");
        if c.truthy() { self.name_in.setText(&c.get("name").s()); let at = QDateTime::fromString_s_DateFormat(&c.get("at").s(), Qt::DateFormat::ISODate); if at.isValid() { self.dt.setDateTime(&at); } }   // formularz zaczyna od zapisanego celu
        self.edit_box.setVisible(true);
    }
    pub fn save(&self) {
        let Some(f) = self.f.up() else { return }; let n = self.name_in.text(); let n = strip(&n);
        f.store.settings.set("countdown", dict! {"name" => if n.is_empty() { "Cel" } else { n }, "at" => self.dt.dateTime().toString_DateFormat(Qt::DateFormat::ISODate)}); f.store.save_soon(); self.edit_box.hide(); self.tick();
    }
    pub fn tick(&self) {
        let Some(f) = self.f.up() else { return }; let c = f.store.settings.get("countdown"); if !c.truthy() { self.title.setText("Ustaw datę, do której liczyć"); return; }
        let at = QDateTime::fromString_s_DateFormat(&c.get("at").s(), Qt::DateFormat::ISODate); self.title.setText(&c.get("name").s()); self.when.setText(&pl_datetime(&at, "dddd, d MMMM yyyy, HH:mm")); let secs = current().secsTo(&at);
        if secs <= 0 { for x in &self.cells { x.setText("0"); } self.when.setText(&format!("Cel osiągnięty – {}", at.toString_s("d.MM.yyyy HH:mm"))); return; }
        let m = secs / 60; for (x, v) in self.cells.iter().zip([m / 1440, m / 60 % 24, m % 60]) { x.setText(&v.to_string()); }
    }
}
impl Widget for CountdownWidget { fn start(&self) { self.tick(); self.timer.start_i(15000); } fn stop(&self) { self.timer.stop(); } any!(); }

// ---------------------------------------------------------------- hasła i kod QR
/// Generator silnych haseł i kod QR z adresu aktywnej karty (do szybkiego otwarcia strony na telefonie).
pub struct PwQrWidget { f: W<WidgetFrame>, pub pw: QLineEdit, pub len: QComboBox, qr: QLabel, qr_txt: QLabel, text: RefCell<String> }
impl PwQrWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let l = f.lay; let row = hbox(4); let pw = QLineEdit::new(); pw.setObjectName(b"glassin"); pw.setReadOnly(true); let len = QComboBox::new(); for n in [12, 16, 20, 24, 32] { len.addItem_s_v(&n.to_string(), &n.into()); } len.setCurrentIndex(2); len.setFixedWidth(58);
        row.addWidget_Widget_i(pw, 1); row.addWidget(len); l.addLayout(row); let pair = |a: &str, b: &str| { let r = hbox(6); let v = [push(a), push(b)]; for x in v { r.addWidget(x); } l.addLayout(r); v };
        let [new, copy] = pair("Nowe hasło", "Kopiuj"); l.addWidget(sep()); let qr = QLabel::new(); qr.setAlignment(Al::AlignCenter); qr.setMinimumHeight(60); let qr_txt = al(lbl_wrap("", "muted"), Al::AlignCenter); l.addWidget(qr); l.addWidget(qr_txt);
        let [tab, png] = pair("Z bieżącej karty", "Zapisz PNG"); let me = Rc::new(PwQrWidget { f: f.weak(), pw, len, qr, qr_txt, text: RefCell::default() });
        len.on_currentIndexChanged(wk!(me, |_i| me.new_pw())); new.on_clicked(wk!(me, |_c| me.new_pw())); copy.on_clicked(move |_| copy_secret(&pw.text())); tab.on_clicked(wk!(me, |_c| me.from_tab())); png.on_clicked(wk!(me, |_c| me.save_png())); me.new_pw(); me
    }
    pub fn new_pw(&self) { let n = self.len.currentData().as_i64().filter(|n| *n != 0).unwrap_or(20); let g = widget_hooks(|h| h.gen_password.borrow().clone()); if let Some(g) = g { self.pw.setText(&g(n)); } }
    pub fn from_tab(&self) {
        let t = self.f.up().and_then(|f| browser(&f)).and_then(|b| b.current_url()).unwrap_or_default();
        if t.is_empty() { self.qr.clear(); self.qr_txt.setText("Otwórz stronę w karcie, aby utworzyć jej kod QR"); return; } if t == *self.text.borrow() { return; }
        *self.text.borrow_mut() = t.clone();
        match qr_pixmap(&t, if t.chars().count() < 120 { 3 } else { 2 }) { Some(p) => { self.qr.setPixmap(&p); self.qr_txt.setText(&t); } None => { self.qr.clear(); self.qr_txt.setText("Adres tej strony jest za długi na kod QR"); } }   // np. przekierowania logowania
    }
    pub fn save_png(&self) {
        let Some(f) = self.f.up() else { return }; let t = self.text.borrow().clone(); if t.is_empty() { return; }
        let dir = widget_hooks(|h| h.downloads_folder.borrow().clone()).map_or_else(|| paths().home.to_string_lossy().into_owned(), |d| d()); let p = save_file(&f.w, "Zapisz kod QR", &Path::new(&dir).join("kod-qr.png").to_string_lossy(), "PNG (*.png)");
        if !p.is_empty() && let Some(q) = qr_pixmap(&t, 10) { q.save_s_s(&p, "PNG"); }
    }
}
impl Widget for PwQrWidget { fn start(&self) { self.from_tab(); } any!(); }

// ---------------------------------------------------------------- próbnik kolorów
class! {
    /// Nakładka ze zrzutem jednego ekranu (razem z oknem Luny): lupa pod kursorem, klik = wybór koloru, Esc = anuluj.
    /// Na każdym monitorze jest osobna nakładka – kolor można pobrać z przeglądarki i z dowolnego innego miejsca.
    pub struct ScreenPicker(QWidget) { shot: QPixmap, img: QImage, dpr: f64, pos: Cell<(i64, i64)>, inside: Cell<bool>, /** Wybrany kolor; None – anulowano. */ pub done: Signal<Option<QColor>> }
}
impl ScreenPicker {
    pub fn new(scr: &QScreen) -> ScreenPicker { ScreenPicker::with_shot(&scr.grabWindow(), &scr.geometry()) }
    /// Nakładka z gotowym obrazem ekranu.
    pub fn with_shot(shot: &QPixmap, geo: &QRect) -> ScreenPicker {
        let w = QWidget::new_Widget_WindowType(Nil, Qt::WindowType::FramelessWindowHint | Qt::WindowType::WindowStaysOnTopHint | Qt::WindowType::Tool); subclass(&w, "ScreenPicker"); w.setAttribute(Qt::WidgetAttribute::WA_DeleteOnClose);
        let d = shot.devicePixelRatio(); w.setGeometry(geo); w.setCursor(&cursor(Qt::CursorShape::CrossCursor)); w.setMouseTracking(true); let p = w.mapFromGlobal(&QCursor::pos());
        let me = ScreenPicker::make(w, QPixmap::new_Pixmap(shot), shot.toImage(), if d == 0.0 { 1.0 } else { d }, Cell::new((p.x(), p.y())), Cell::new(w.rect().contains(&p)), Signal::new());
        w.set_enterEvent(bind!(me, |_e| { me.inside.set(true); me.w.setFocus(); me.w.update(); })); w.set_leaveEvent(bind!(me, |_e| { me.inside.set(false); me.w.update(); }));
        w.set_mouseMoveEvent(bind!(me, |e| { let p = e.position().toPoint(); me.pos.set((p.x(), p.y())); me.inside.set(true); me.w.update(); }));
        w.set_mousePressEvent(bind!(me, |e| { let p = e.position().toPoint(); me.done.emit((e.button() == Qt::MouseButton::LeftButton).then(|| me.color_at(p.x(), p.y()))); }));
        w.set_keyPressEvent(bind!(me, |e| if e.key() == Qt::Key::Key_Escape { me.done.emit(None) })); w.set_paintEvent(bind!(me, |_e| me.paint())); me
    }
    /// Nakładki na wszystkich ekranach; wybór na jednym zamyka wszystkie.
    pub fn pick_all(on_color: impl Fn(QColor) + 'static) -> Vec<ScreenPicker> {
        let v: Vec<ScreenPicker> = QGuiApplication::screens().iter().map(ScreenPicker::new).collect(); let all: Vec<W<ScreenPicker>> = v.iter().map(|o| o.weak()).collect(); let f = Rc::new(move |c: Option<QColor>| { for o in all.iter().filter_map(|o| o.up()) { o.w.close(); } if let Some(c) = c { on_color(c); } });
        for o in &v { let f = f.clone(); o.done.connect_static(move |c| f(c)); o.w.show(); } if let Some(o) = v.first() { o.w.activateWindow(); o.w.setFocus(); } v
    }
    pub fn color_at(&self, x: i64, y: i64) -> QColor { let c = |v: i64, n: i64| ((v as f64 * self.dpr) as i64).max(0).min(n - 1); self.img.pixelColor_i_i(c(x, self.img.width()), c(y, self.img.height())) }
    fn paint(&self) {
        let w = self.w; let p = Pt::on(&w); let r = |x, y, w, h| QRect::new_i_i_i_i(x, y, w, h); p.drawPixmap_Rect_Pixmap(&w.rect(), &self.shot); let top = r(0, 0, w.width(), 30);
        p.fillRect_Rect_Color(&top, &rgba(17, 17, 17, 200)); p.pen("#ececec"); p.drawText_Rect_i_s(&top, Al::AlignCenter, "Kliknij, aby pobrać kolor (także z okna Luny) · Esc lub prawy przycisk – anuluj"); if !self.inside.get() { return; }
        let (x, y) = self.pos.get(); let c = self.color_at(x, y); const Z: i64 = 10; const N: i64 = 11; let b = r(x + 18, y + 18, Z * N, Z * N + 26);
        if b.right() > w.width() { b.moveRight(x - 18); } if b.bottom() > w.height() { b.moveBottom(y - 18); }
        let src = self.img.copy_i_i_i_i((x as f64 * self.dpr) as i64 - N / 2, (y as f64 * self.dpr) as i64 - N / 2, N, N); p.setRenderHint_RenderHint_b(QPainterE::RenderHint::SmoothPixmapTransform, false);
        p.fillRect_Rect_Color(&b, &col("#111111")); p.drawImage_Rect_Image(&r(b.x(), b.y(), Z * N, Z * N), &src); p.setPen_Pen(&pen(&col("#ffffff"), 1.0));
        p.drawRect_i_i_i_i(b.x() + Z * (N / 2), b.y() + Z * (N / 2), Z, Z); p.drawRect_Rect(&b.adjusted(0, 0, -1, -1)); p.fillRect_Rect_Color(&r(b.x() + 6, b.bottom() - 19, 14, 14), &c);
        p.drawText_Rect_i_s(&r(b.x() + 26, b.bottom() - 22, b.width() - 30, 20), Al::AlignVCenter, &c.name().to_uppercase());
    }
}
/// Zapis koloru: HEX, RGB i HSL.
pub fn color_codes(c: &QColor) -> [String; 3] {
    let [h, s, l] = hsl(c); let r = |v: f64| v.round_ties_even() as i64;
    [c.name().to_uppercase(), format!("rgb({}, {}, {})", c.red(), c.green(), c.blue()), format!("hsl({}, {}%, {}%)", r(h.max(0.0) * 360.0), r(s * 100.0), r(l * 100.0))]
}
/// Próbnik kolorów: kolor dowolnego piksela z ekranu, kody HEX / RGB / HSL do skopiowania i historia ostatnich kolorów.
pub struct ColorPickerWidget { f: W<WidgetFrame>, sw: QLabel, pub codes: [QPushButton; 3], histrow: QHBoxLayout }
impl ColorPickerWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let row = hbox(10); let sw = QLabel::new(); sw.setFixedSize_i_i(54, 54); row.addWidget(sw); let c = vbox(2);
        let codes = [(); 3].map(|_| { let b = push(""); b.setObjectName(b"mailitem"); b.setToolTip("Kliknij, aby skopiować"); b.on_clicked(move |_| { let t = b.text(); set_clip(t.split_once("  ").map_or(t.as_str(), |x| x.1)); }); c.addWidget(b); b });
        row.addLayout_Layout_i(c, 1); f.lay.addLayout(row); let pick = push("Pobierz kolor z ekranu"); f.lay.addWidget(pick); let histrow = hbox(4); f.lay.addLayout(histrow);
        let me = Rc::new(ColorPickerWidget { f: f.weak(), sw, codes, histrow }); pick.on_clicked(wk!(me, |_c| me.pick())); let h = f.store.settings.get("colors"); me.show_color(&col(&if h.truthy() { h.at(0).s() } else { "#ececec".into() }), false); me
    }
    /// Zrzut ekranów razem z Luną (bez minimalizowania) – kolor z przeglądarki albo spoza niej.
    pub fn pick(&self) {
        let Some(f) = self.f.up() else { return }; let m = f.menu_btn.menu(); if !m.is_null() { m.hide(); } let wf = self.f.clone();
        single_shot(120, move || if let Some(f) = wf.up() { let w = wf.clone(); ScreenPicker::pick_all(f.guard(move |c: QColor| with::<ColorPickerWidget>(&w, |m| m.show_color(&c, true)))); });
    }
    pub fn show_color(&self, c: &QColor, remember: bool) {
        let Some(f) = self.f.up() else { return }; let name = c.name(); self.sw.setStyleSheet(&format!("background:{name}; border-radius:12px; border:1px solid #3a3a3a;"));
        for ((b, k), v) in self.codes.iter().zip(["HEX", "RGB", "HSL"]).zip(color_codes(c)) { b.setText(&format!("{k}  {v}")); }
        let mut hist = f.store.settings.get("colors").l().strs(); if remember { hist.retain(|x| *x != name); hist.truncate(7); hist.insert(0, name); f.store.settings.set("colors", hist.clone()); f.store.save_soon(); }
        empty(&self.histrow);
        for hx in hist.into_iter().take(8) {
            let b = QToolButton::new(); b.setFixedSize_i_i(24, 24); b.setToolTip(&hx.to_uppercase()); b.setStyleSheet(&format!("background:{hx}; border-radius:6px; border:1px solid #3a3a3a;"));
            let wf = self.f.clone(); b.on_clicked(move |_| with::<ColorPickerWidget>(&wf, |m| m.show_color(&col(&hx), false))); self.histrow.addWidget(b);
        }
        self.histrow.addStretch();
    }
}
impl Widget for ColorPickerWidget { any!(); }

// ---------------------------------------------------------------- konwerter
/// Wynik przeliczenia jednostek („= 2,54 cm”); None – to nie jest liczba.
pub fn convert_unit(cat: &str, val: &str, a: &str, b: &str) -> Option<String> {
    let v = parse_float(&val.replace(',', ".").replace(' ', ""))?;
    let r = if cat == "Temperatura" {
        let k = match a { "°C" => v + 273.15, "°F" => (v - 32.0) * 5.0 / 9.0 + 273.15, _ => v }; match b { "°C" => k - 273.15, "°F" => (k - 273.15) * 9.0 / 5.0 + 32.0, _ => k }
    } else { let u = txt::UNITS().get(cat); v * u.get(a).num()? / u.get(b).num()? };
    Some(format!("= {} {b}", py_g(r, if r.abs() >= 1e5 { 10 } else { 6 })).replace('.', ","))
}
/// Godzina w innej strefie: (wynik, ta sama chwila w sześciu miastach). `a`, `b` – numery stref z listy.
pub fn convert_zone(when: &QDateTime, a: i64, b: i64) -> (String, String) {
    let z = txt::ZONES(); let id = |i: i64| z.at(i).at(1).s(); let src = when.with_zone(&id(a)); let out = src.to_zone(&id(b)); let day = |d: &QDateTime| d.toString_s("yyyy-MM-dd");
    let r = out.toString_s("HH:mm") + &if day(&out) != day(&src) { format!("  ({})", out.toString_s("d.MM")) } else { String::new() }; let own = z.at(a).at(0);
    (r, z.l().iter().take(6).filter(|x| x.at(0) != own).map(|x| format!("{} {}", x.at(0).s(), src.to_zone(&x.at(1).s()).toString_s("HH:mm"))).collect::<Vec<_>>().join("  ·  "))
}
const TZ: &str = "Strefy czasowe";
/// Konwerter jednostek (długość, masa, objętość, prędkość, dane, temperatura) i stref czasowych – bez internetu.
pub struct ConverterWidget { pub cat: QComboBox, units: QWidget, zones: QWidget, pub val: QLineEdit, pub a: QComboBox, pub b: QComboBox, pub res: QLabel, pub when: QDateTimeEdit, pub za: QComboBox, pub zb: QComboBox, zres: QLabel, zall: QLabel }
impl ConverterWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let cat = QComboBox::new(); for c in txt::UNITS().d().keys() { cat.addItem(&c); } cat.addItem(TZ); f.lay.addWidget(cat); let boxed = || { let w = clear_widget(); let l = QVBoxLayout::new_Widget(w); l.setContentsMargins(0, 0, 0, 0); (w, l) };
        let (units, u) = boxed(); let val = QLineEdit::new_s("1"); val.setObjectName(b"glassin"); let row = hbox(4); let (a, b) = (QComboBox::new(), QComboBox::new()); let sw = tool("swap", 16, 28, ""); sw.on_clicked(move |_| swap(&a, &b));
        row.addWidget_Widget_i(a, 1); row.addWidget(sw); row.addWidget_Widget_i(b, 1); let res = lbl("", "temp"); selectable(&res); u.addWidget(val); u.addLayout(row); u.addWidget(res); f.lay.addWidget(units);
        let (zones, z) = boxed(); let when = QDateTimeEdit::new_DateTime(&current()); when.setCalendarPopup(true); when.setDisplayFormat("dd.MM.yyyy HH:mm"); let zr = hbox(4); let (za, zb) = (QComboBox::new(), QComboBox::new()); for n in txt::ZONES().l().iter() { let n = n.at(0).s(); za.addItem(&n); zb.addItem(&n); }
        zb.setCurrentIndex(2); zr.addWidget_Widget_i(za, 1); zr.addWidget(lbl("→", "muted2")); zr.addWidget_Widget_i(zb, 1); let zres = lbl("", "temp"); let zall = lbl_wrap("", "muted2"); z.addWidget(when); z.addLayout(zr); z.addWidget(zres); z.addWidget(zall); f.lay.addWidget(zones);
        let me = Rc::new(ConverterWidget { cat, units, zones, val, a, b, res, when, za, zb, zres, zall }); val.on_textChanged(wk!(me, |_t| me.calc())); for w in [a, b, za, zb] { w.on_currentIndexChanged(wk!(me, |_i| me.calc())); }
        when.on_dateTimeChanged(wk!(me, |_d| me.calc())); cat.on_currentIndexChanged(wk!(me, |_i| me.set_cat())); me.set_cat(); me
    }
    pub fn set_cat(&self) {
        let c = self.cat.currentText(); let tz = c == TZ; self.units.setVisible(!tz); self.zones.setVisible(tz);
        if !tz { for w in [self.a, self.b] { w.blockSignals(true); w.clear(); for k in txt::UNITS().get(&c).d().keys() { w.addItem(&k); } w.blockSignals(false); } self.b.setCurrentIndex(1.min(self.b.count() - 1)); }
        self.calc();
    }
    pub fn calc(&self) {
        let c = self.cat.currentText(); if c == TZ { let (r, all) = convert_zone(&self.when.dateTime(), self.za.currentIndex(), self.zb.currentIndex()); self.zres.setText(&r); self.zall.setText(&all); return; }
        self.res.setText(&convert_unit(&c, &self.val.text(), &self.a.currentText(), &self.b.currentText()).unwrap_or_default());
    }
}
impl Widget for ConverterWidget { any!(); }

// ---------------------------------------------------------------- licznik tekstu
/// `TextStatsWidget.mmss`: minuty → „1 min 05 s”.
pub fn mmss(minutes: f64) -> String { let s = (minutes * 60.0).round_ties_even() as i64; if s >= 60 { format!("{} min {:02} s", s / 60, s % 60) } else { format!("{s} s") } }
/// Znaki, bez spacji, słowa, zdania, akapity, czytanie, mówienie, średnia długość słowa.
pub fn text_stats(t: &str) -> [String; 8] {
    static R: LazyLock<[Regex; 3]> = LazyLock::new(|| [r"[\p{L}\p{N}_'’-]+", r"[.!?…]+", r"\n[\s\x1c-\x1f]*\n"].map(|r| Regex::new(r).unwrap()));
    let words: Vec<usize> = R[0].find_iter(t).map(|m| m.as_str().chars().count()).collect(); let (n, parts) = (words.len(), |r: &Regex| r.split(t).filter(|s| !strip(s).is_empty()).count());
    [t.chars().count().to_string(), t.chars().filter(|c| !is_space(*c)).count().to_string(), n.to_string(), parts(&R[1]).to_string(), parts(&R[2]).to_string(), mmss(n as f64 / 200.0), mmss(n as f64 / 130.0), if n > 0 { py_f(words.iter().sum::<usize>() as f64 / n as f64, 1) } else { "0".into() }]
}
/// Licznik znaków i słów: znaki (ze spacjami i bez), słowa, zdania, akapity, szacowany czas czytania i mówienia.
pub struct TextStatsWidget { pub edit: QPlainTextEdit, vals: [QLabel; 8] }
impl TextStatsWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let edit = QPlainTextEdit::new(); edit.setObjectName(b"note"); edit.setPlaceholderText("Wklej lub wpisz tekst…"); edit.setFixedHeight(110); f.lay.addWidget(edit); let g = QGridLayout::new(); g.setHorizontalSpacing(10); g.setVerticalSpacing(2); let mut i = 0;
        let vals = ["Znaki", "Bez spacji", "Słowa", "Zdania", "Akapity", "Czytanie", "Mówienie", "Śr. długość słowa"].map(|t| { let v = lbl("0", "h3"); g.addWidget_Widget_i_i(lbl(t, "muted2"), i / 2, i % 2 * 2); g.addWidget_Widget_i_i(v, i / 2, i % 2 * 2 + 1); i += 1; v });
        f.lay.addLayout(g); let t = timer(&f.w, true); let me = Rc::new(TextStatsWidget { edit, vals }); t.on_timeout(wk!(me, | | me.count())); edit.on_textChanged(move || t.start_i(150)); let clr = push("Wyczyść"); clr.on_clicked(move |_| edit.clear()); f.lay.addWidget(clr); me
    }
    pub fn count(&self) { for (l, v) in self.vals.iter().zip(text_stats(&self.edit.toPlainText())) { l.setText(&v); } }
}
impl Widget for TextStatsWidget { any!(); }
