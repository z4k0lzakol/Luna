//! „Twoja noc”: Księżyc z wybranego dnia. Pokaz na całe okno Luny, plakat do zapisania i ta sama faza na ekranie głównym.
use crate::{hooks::*, kit::save_file};
use luna_base::{civil_from_days, days_from_civil, fold, from_iso, iso, today};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, rc::Rc};

const OF: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const CREAM: &str = "#efe9d8"; const SOFT: &str = "#a9a49a"; const WHITE: &str = "#f4f1e6";
/// Plakat ma 1080×1350 punktów – tyle, ile plakat „Roku w Lunie”.
const PW: f64 = 1080.0; const PH: f64 = 1350.0;

/// Dzień zapisany słowami albo liczbami: „14 lutego 1998”, „14.02.1998”, „14 II 98”, „1998-02-14”.
pub fn read_day(s: &str) -> Option<i64> {
    let f = fold(s); let p: Vec<&str> = f.split(|c: char| !c.is_alphanumeric()).filter(|x| !matches!(*x, "" | "r" | "roku" | "dnia")).collect(); let [a, b, c] = p[..] else { return None };
    let month = |x: &str| x.parse::<i64>().ok().or_else(|| ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii"].iter().position(|m| *m == x).map(|i| i as i64 + 1))
        .or_else(|| ["sty", "lut", "mar", "kwi", "maj", "cze", "lip", "sie", "wrz", "paz", "lis", "gru"].iter().position(|m| x.starts_with(m)).map(|i| i as i64 + 1));
    let (y, d) = if a.len() == 4 { (a, c) } else { (c, a) }; let (m, d) = (month(b)?, d.parse::<i64>().ok()?);
    let y = match (y.len(), y.parse::<i64>().ok()?) { (4, y) => y, (2, y) => { let now = civil_from_days(today()).0; if 2000 + y > now { 1900 + y } else { 2000 + y } } _ => return None };
    let day = days_from_civil(y, m, d); ((1600..2400).contains(&y) && civil_from_days(day) == (y, m, d)).then_some(day)
}
/// „14 lutego 1998”
pub fn day_text(day: i64) -> String { let (y, m, d) = civil_from_days(day); format!("{d} {} {y}", OF[(m - 1) as usize]) }
/// Oświetlona część tarczy w procentach.
fn lit(day: i64) -> i64 { ((1.0 - night_angle(day).to_radians().cos()) * 50.0).round() as i64 }
/// Nazwa jak w kalendarzu: pełnia, nów i kwadry w dniu, w którym wypadają, a poza nimi według wieczornej tarczy.
fn phase_text(day: i64) -> &'static str {
    let (x, y) = (hour_angle(day, 0), hour_angle(day, 24)); for (q, n) in [(0.0, "Nów"), (90.0, "Pierwsza kwadra"), (180.0, "Pełnia"), (270.0, "Ostatnia kwadra")] { if (q - x).rem_euclid(360.0) < (y - x).rem_euclid(360.0) { return n; } }
    match night_angle(day) { a if !(8.0..=352.0).contains(&a) => "Nów", a if a < 82.0 => "Przybywający sierp", a if a < 98.0 => "Pierwsza kwadra", a if a < 172.0 => "Przybywa do pełni", a if a < 188.0 => "Pełnia", a if a < 262.0 => "Ubywa po pełni", a if a < 278.0 => "Ostatnia kwadra", _ => "Ubywający sierp" }
}
/// Najbliższy rok, w którym tego samego dnia świeci taki sam Księżyc (różnica do 8°, czyli niecały dzień).
fn again(day: i64, now: i64) -> Option<i64> {
    let (y0, m, d) = civil_from_days(day); let from = civil_from_days(now.max(day)).0; let a = night_angle(day);
    (from..from + 60).find(|y| { let x = days_from_civil(*y, m, d); *y != y0 && x > now && civil_from_days(x) == (*y, m, d) && ((night_angle(x) - a + 540.0).rem_euclid(360.0) - 180.0).abs() < 8.0 })
}
fn light_text(day: i64, now: i64) -> String { let n = lit(day); if n < 3 { return "Tarczy prawie nie widać na niebie.".into(); } format!("{} {n}% tarczy.", if day < now { "Świeciło" } else if day == now { "Świeci" } else { "Będzie świecić" }) }
fn poster_text(day: i64, now: i64) -> (&'static str, &'static str) { ("Taki Księżyc", if day < now { "świecił tamtej nocy" } else if day == now { "świeci tej nocy" } else { "zaświeci tamtej nocy" }) }

fn font(p: &QPainter, px: f64, weight: i64) { let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(px.round().max(1.0) as i64); f.setWeight(weight); if px >= 36.0 { f.setLetterSpacing(1, -px * 0.03); } p.setFont(&f); }
fn text(p: &QPainter, s: &str, r: (f64, f64, f64, f64), px: f64, wt: i64, c: &str, al: i64) { font(p, px, wt); p.setPen(&col(c)); p.drawText_RectF_i_s(&rf(r.0, r.1, r.2, r.3), al, s); }
fn stars(p: &QPainter, w: f64, h: f64, n: usize, k: f64) {
    let mut r: u32 = 4217; let mut f = || { r = r.wrapping_mul(1103515245).wrapping_add(12345); ((r >> 16) & 0x7fff) as f64 / 32767.0 }; p.setPen_PenStyle(Qt::PenStyle::NoPen);
    for _ in 0..n { let (x, y, z, q) = (f(), f(), f(), f()); p.setBrush(&QBrush::new_Color(&rgba(236, 232, 222, (22.0 + 100.0 * q * q) as i64))); let s = (0.6 + z) * k; p.drawEllipse_PointF_f_f(&pf(x * w, y * h), s, s); }
}
fn glow(p: &QPainter, x: f64, y: f64, r: f64) { let g = QRadialGradient::new_PointF_f(&pf(x, y), r); g.setColorAt(0.0, &rgba(34, 33, 38, 255)); g.setColorAt(1.0, &rgba(34, 33, 38, 0)); p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&grad(&g)); p.drawEllipse(&rf(x - r, y - r, 2.0 * r, 2.0 * r)); }
/// Plakat 1080×1350; `scale` – piksele ekranu na punkt plakatu.
fn poster(p: &QPainter, scale: f64, day: i64) {
    p.setPen_PenStyle(Qt::PenStyle::NoPen); p.setBrush(&brush("#060607")); p.drawRect(&rf(0.0, 0.0, PW, PH)); p.save(); let c = QPainterPath::new(); c.addRect(&rf(0.0, 0.0, PW, PH)); p.setClipPath_PainterPath_ClipOperation(&c, 2); glow(p, PW / 2.0, 440.0, 900.0); stars(p, PW, PH, 110, 1.3);
    draw_disc(p, (PW / 2.0, 440.0), 640.0, night_angle(day).round() % 360.0, scale, true); let (a, b) = poster_text(day, today());
    text(p, a, (0.0, 836.0, PW, 104.0), 88.0, 300, WHITE, 0x84); text(p, b, (0.0, 940.0, PW, 104.0), 88.0, 300, WHITE, 0x84); text(p, &day_text(day), (0.0, 1084.0, PW, 60.0), 44.0, 400, CREAM, 0x84); text(p, "Luna Web Browser", (0.0, 1256.0, PW, 40.0), 27.0, 500, "#77777d", 0x84); p.restore();
}
pub fn night_poster(day: i64) -> QPixmap { let pm = QPixmap::new_i_i(PW as i64, PH as i64); let p = Pt::aa(&pm); poster(&p, 1.0, day); drop(p); pm }

#[derive(Clone, Copy, PartialEq, Debug)] enum Stage { Ask, Sky, Poster }
class! {
    /// Pokaz na całe okno: pytanie o dzień, Księżyc z tamtej nocy, plakat.
    pub struct YourNight(QWidget) { over: QWidget, b: Br, snap: RefCell<Option<QPixmap>>, stage: Cell<Stage>, day: Cell<i64>, k: Cell<f64>, card: QFrame, edit: QLineEdit, err: QLabel, sky: [QPushButton; 3], post: [QPushButton; 4], shut: QToolButton, back: Cell<QWidget> }
}
impl YourNight {
    /// `day` – od razu pokazana noc; None – najpierw pytanie o dzień.
    pub fn open(b: &Br, day: Option<i64>) -> YourNight {
        let over = b.window(); let w = sub_widget("YourNight", over); w.setMouseTracking(true); w.setFocusPolicy(11);
        let card = QFrame::new_Widget(w); card.setObjectName(b"nightcard"); card.setStyleSheet("QFrame#nightcard{background:#17171a;border:1px solid #2b2b30;border-radius:16px}"); let l = QVBoxLayout::new_Widget(card); l.setContentsMargins(26, 24, 26, 24); l.setSpacing(6);
        l.addWidget(lbl("Twoja noc", "h1")); l.addWidget(lbl_wrap("Jaki Księżyc świecił tamtej nocy? Wpisz urodziny, ślub albo inny ważny dzień.", "muted2")); l.addSpacing(8);
        let edit = QLineEdit::new(); edit.setPlaceholderText("Na przykład 14 lutego 1998"); edit.setMinimumHeight(42); l.addWidget(edit); let err = lbl_wrap("", "muted2"); err.setStyleSheet("color:#e0a08a"); err.hide(); l.addWidget(err); l.addSpacing(8);
        let me_w = QWidget(w.0); let mk = |t: &str, main: bool, p: QWidget| { let b = QPushButton::new_s(t); b.setParent(&p); if main { b.setObjectName(b"primary"); } b.setMinimumHeight(40); no_auto_default(&b); hand(&b); b }; let go = mk("Pokaż Księżyc", true, QWidget(card.0)); let r = QHBoxLayout::new(); r.addWidget(go); r.addStretch(); l.addLayout(r);
        let sky = [mk("Zrób plakat", true, me_w), mk("Ustaw na ekranie głównym", false, me_w), mk("Inny dzień", false, me_w)]; let post = [mk("Zapisz plakat", true, me_w), mk("Kopiuj obraz", false, me_w), mk("Ustaw na ekranie głównym", false, me_w), mk("Wróć", false, me_w)];
        let shut = QToolButton::new_Widget(w); shut.setObjectName(b"acct"); shut.setIcon(&glyph("close")); shut.setIconSize(&QSize::new_i_i(20, 20)); shut.setFixedSize_i_i(38, 38); shut.setToolTip("Zamknij (Esc)"); hand(&shut);
        let me = YourNight::make(w, over, b.clone(), RefCell::new(None), Cell::new(Stage::Ask), Cell::new(day.unwrap_or(0)), Cell::new(1.0), card, edit, err, sky, post, shut, Cell::new(crate::locker::focus_in(&over)));
        *me.snap.borrow_mut() = Some(over.grab()); w.set_paintEvent(bind!(me, |_e| me.paint())); { let m = me.clone(); w.set_eventFilter(bind!(m => false, |o, e| { if o.0 == m.over.0 && e.type_() == QEventE::Type::Resize { *m.snap.borrow_mut() = None; m.w.setGeometry(&m.over.rect()); m.w.raise_(); m.place(); m.w.update(); } false })); } over.installEventFilter(w);
        w.set_mousePressEvent(|e| e.accept()); w.set_wheelEvent(|e| e.accept()); w.set_contextMenuEvent(|e| e.accept()); w.set_keyPressEvent(bind!(me, |e| if e.key() == Qt::Key::Key_Escape { me.leave(); }));
        edit.on_returnPressed(bind!(me, | | me.ask())); go.on_clicked(bind!(me, |_c| me.ask())); shut.on_clicked(bind!(me, |_c| me.close())); edit.on_textEdited(bind!(me, |_t| if me.err.isVisible() { me.err.hide(); me.place(); }));
        me.sky[0].on_clicked(bind!(me, |_c| me.show(Stage::Poster))); me.sky[1].on_clicked(bind!(me, |_c| me.on_home())); me.sky[2].on_clicked(bind!(me, |_c| me.show(Stage::Ask)));
        me.post[0].on_clicked(bind!(me, |_c| me.save())); me.post[1].on_clicked(bind!(me, |_c| { QGuiApplication::clipboard().setPixmap(&night_poster(me.day.get())); me.said(1, "Skopiowano"); })); me.post[2].on_clicked(bind!(me, |_c| me.on_home())); me.post[3].on_clicked(bind!(me, |_c| me.show(Stage::Sky)));
        w.setGeometry(&over.rect()); w.show(); w.raise_(); me.show(if day.is_some() { Stage::Sky } else { Stage::Ask }); me
    }
    pub fn stage(&self) -> i64 { self.stage.get() as i64 }
    /// Wpisuje dzień i go pokazuje (testy).
    #[doc(hidden)] pub fn test_ask(&self, s: &str) { self.edit.setText(s); self.ask(); }
    #[doc(hidden)] pub fn test_poster(&self) { self.show(Stage::Poster); }
    fn ask(&self) {
        match read_day(&self.edit.text()) { Some(d) => { self.day.set(d); self.show(Stage::Sky); } None => { self.err.setText("Wpisz dzień, miesiąc i rok, na przykład 14 lutego 1998 albo 14.02.1998."); self.err.show(); self.place(); self.edit.setFocus(); self.edit.selectAll(); } }
    }
    /// Esc: krok wstecz, a z pierwszego ekranu zamknięcie.
    fn leave(&self) { match self.stage.get() { Stage::Poster => self.show(Stage::Sky), _ => self.close() } }
    fn show(&self, s: Stage) {
        self.stage.set(s); self.err.hide(); self.card.setVisible(s == Stage::Ask); for b in &self.sky { b.setVisible(s == Stage::Sky); } for b in &self.post { b.setVisible(s == Stage::Poster); } self.place();
        match s { Stage::Ask => { self.edit.setFocus(); self.edit.selectAll(); } Stage::Sky => self.sky[0].setFocus(), Stage::Poster => self.post[0].setFocus() }
        if let Some(t) = get_attr::<Tween>(&self.w, "_ruch") { t.stop(false); } if s == Stage::Ask || !window_anims() { self.k.set(1.0); return self.w.update(); }
        self.k.set(0.0); let me = self.weak(); let t = Tween::new(&self.w, move |k| if let Some(m) = me.up() { m.k.set(k); m.w.update(); }, 900, None); set_attr(&self.w, "_ruch", t.clone()); t.start();
    }
    /// Wąskie okno: Księżyc nad tekstem zamiast obok.
    fn narrow(&self) -> bool { self.w.width() < 860 }
    /// Środek i średnica Księżyca oraz lewy górny róg tekstu.
    fn spot(&self) -> (f64, f64, f64, f64, f64) {
        let (w, h) = (self.w.width() as f64, self.w.height() as f64); if self.narrow() { let d = (h * 0.42).min(w * 0.7); let y = h * 0.08 + d / 2.0 + 20.0; return (w / 2.0, y, d, (w - 420.0).max(48.0) / 2.0, y + d / 2.0 + 24.0); }
        let d = (h * 0.62).min(w * 0.38); let gap = (w * 0.05).clamp(40.0, 90.0); let x = (w - d - gap - 400.0) / 2.0 + d / 2.0; (x, h / 2.0, d, x + d / 2.0 + gap, h / 2.0 - 128.0)
    }
    /// Miejsce i skala plakatu.
    fn sheet(&self) -> (f64, f64, f64) { let (w, h) = (self.w.width() as f64, self.w.height() as f64); let room = if self.narrow() { h - 300.0 } else { h - 90.0 }; let k = (room.min(900.0) / PH).min(w * if self.narrow() { 0.8 } else { 0.5 } / PW).max(0.12); if self.narrow() { ((w - PW * k) / 2.0, 46.0, k) } else { ((w - PW * k - 64.0 - 260.0) / 2.0, (h - PH * k) / 2.0, k) } }
    fn place(&self) {
        let (w, h) = (self.w.width(), self.w.height()); self.shut.move_i_i(w - 56, 18); let cw = 440.min(w - 32); self.card.setFixedWidth(cw); self.card.layout().activate(); self.card.adjustSize(); let ch = self.card.height(); self.card.move_i_i((w - cw) / 2, ((h - ch) as f64 * 0.42) as i64);
        let (_, _, _, tx, ty) = self.spot(); let mut x = tx as i64; let mut y = ty as i64 + if self.stage.get() == Stage::Sky { 210 } else { 0 }; for b in &self.sky { let bw = b.sizeHint().width().max(120); if x + bw > w - 24 { x = tx as i64; y += 50; } b.setGeometry_i_i_i_i(x, y, bw, 40); x += bw + 10; }
        let (px, py, k) = self.sheet(); let (x, mut y) = if self.narrow() { ((w - 260) / 2, (py + PH * k) as i64 + 18) } else { ((px + PW * k) as i64 + 64, h / 2 - 98) }; for b in &self.post { b.setGeometry_i_i_i_i(x, y, 260, 42); y += 52; }
    }
    fn paint(&self) {
        let p = Pt::aa(&self.w); let (w, h, k) = (self.w.width() as f64, self.w.height() as f64, self.k.get()); let s = self.stage.get(); p.no_pen();
        if s == Stage::Ask { if let Some(pm) = &*self.snap.borrow() { p.drawPixmap_i_i_Pixmap(0, 0, pm); } p.setBrush(&QBrush::new_Color(&rgba(4, 4, 5, if self.snap.borrow().is_some() { 214 } else { 255 }))); p.drawRect(&rf(0.0, 0.0, w, h)); return; }
        p.brush("#060607"); p.drawRect(&rf(0.0, 0.0, w, h)); stars(&p, w, h, 150, 1.0); let day = self.day.get();
        if s == Stage::Poster {
            let (x, y, z) = self.sheet(); p.setOpacity(k); p.save(); p.translate(&pf(x, y + (1.0 - k) * 26.0)); let c = QPainterPath::new(); c.addRoundedRect(&rf(0.0, 0.0, PW * z, PH * z), 14.0, 14.0); p.setClipPath(&c); p.scale(z, z); poster(&p, z * self.w.dpr(), day); p.restore();
            p.setPen_Pen(&pen(&rgba(255, 255, 255, 26), 1.0)); p.brush("transparent"); p.drawRoundedRect(&rf(x + 0.5, y + (1.0 - k) * 26.0 + 0.5, PW * z - 1.0, PH * z - 1.0), 14.0, 14.0); return;
        }
        let (cx, cy, d, tx, ty) = self.spot(); let a = night_angle(day); p.setOpacity(k); glow(&p, cx, cy, d * 1.25); draw_disc_px(&p, (cx, cy + (1.0 - k) * 40.0), d, a.round() % 360.0, d * self.w.dpr(), true);
        let tw = (w - tx - 24.0).max(200.0); let now = today(); let q = ((k - 0.25) / 0.75).clamp(0.0, 1.0); p.setOpacity(q); let ty = ty + (1.0 - q) * 14.0;
        text(&p, &format!("{}, godzina 21", day_text(day)), (tx, ty, tw, 28.0), 17.0, 400, SOFT, 0x81); text(&p, phase_text(day), (tx, ty + 32.0, tw, 64.0), 46.0, 300, WHITE, 0x81); text(&p, &light_text(day, now), (tx, ty + 110.0, tw, 28.0), 18.0, 500, "#ececec", 0x81);
        if let Some(y) = again(day, now) { text(&p, &format!("Taki sam Księżyc tego dnia: {y}."), (tx, ty + 144.0, tw, 28.0), 17.0, 400, SOFT, 0x81); }
    }
    /// Krótka odpowiedź w miejscu nazwy przycisku.
    fn said(&self, i: usize, t: &str) { let b = self.post[i]; let was = ["Zapisz plakat", "Kopiuj obraz"][i.min(1)]; b.setText(t); let nr = serial(b.0); single_shot(1800, move || if serial(b.0) == nr { b.setText(was); }); }
    fn save(&self) {
        let day = self.day.get(); if let Some(f) = save_file(&self.w, "Zapisz plakat", &in_downloads(&format!("Luna-noc-{}.png", iso(day))), "Obraz PNG (*.png)") { let ok = night_poster(day).save_s_s(&f, "PNG"); if alive(self.w.0) { self.said(0, if ok { "Zapisano" } else { "Tu nie da się zapisać" }); } } if alive(self.w.0) { self.w.activateWindow(); self.post[0].setFocus(); }
    }
    /// Faza z tamtej nocy na ekranie głównym; bez wybranego Księżyca staje za zegarem.
    fn on_home(&self) {
        let st = self.b.store(); let keys = ["moon", "moon_phase", "moon_night"]; let old: Vec<V> = keys.iter().map(|k| st.settings.get(k)).collect(); let day = self.day.get(); if moon_look().kind == "off" { st.settings.set("moon", "behind"); } st.settings.set("moon_night", iso(day)); st.settings.set("moon_phase", "noc"); st.save_soon();
        let b = self.b.clone(); let paint = move || for o in windows_of(&b) { o.repaint_background(); }; paint(); self.close();
        let undo = move || { for (k, v) in keys.iter().zip(&old) { if v.is_null() { st.settings.pop(k); } else { st.settings.set(k, v.clone()); } } st.save_soon(); paint(); };
        self.b.notice().ask(&format!("Na ekranie głównym świeci Księżyc z {}.", day_text(day)), vec![("Cofnij".into(), Some(Rc::new(undo)), false), ("OK".into(), None, true)], "moon");
    }
    pub fn close(&self) { let b = self.back.get(); self.w.hide(); self.w.deleteLater(); if alive(b.0) { b.setFocus(); } }
}
/// Noc wybrana na ekran główny: „14 lutego 1998”.
pub(crate) fn home_night() -> Option<String> { from_iso(&luna_base::settings().get("moon_night").s()).map(day_text) }

#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i64, m: i64, d: i64) -> i64 { days_from_civil(y, m, d) }
    #[test] fn dni() {
        for s in ["14 lutego 1998", "14.02.1998", "14 luty 1998 r.", "14 II 98", "1998-02-14", " 14/2/1998 ", "14 lut 1998"] { assert_eq!(read_day(s), Some(d(1998, 2, 14)), "{s}"); }
        assert_eq!(read_day("1 października 1939"), Some(d(1939, 10, 1))); assert_eq!(read_day("29.02.2024"), Some(d(2024, 2, 29))); for s in ["", "14 lutego", "30.02.1998", "1.13.2000", "14.02.123", "jutro rano 2020", "14 02 0998"] { assert_eq!(read_day(s), None, "{s}"); } assert_eq!(day_text(d(1998, 2, 14)), "14 lutego 1998");
    }
    /// Pełnie i nowie z tablic astronomicznych, także sprzed 1970 roku.
    #[test] fn fazy() {
        for (day, name) in [(d(1969, 7, 29), "Pełnia"), (d(1945, 9, 21), "Pełnia"), (d(1999, 8, 11), "Nów"), (d(2026, 12, 24), "Pełnia"), (d(1969, 7, 28), "Pełnia"), (d(1900, 1, 1), "Nów"), (d(1998, 2, 14), "Ubywa po pełni"), (d(2026, 12, 25), "Ubywa po pełni")] { assert_eq!(phase_text(day), name, "{}", iso(day)); }
        let day = d(1998, 2, 14); let now = d(2026, 12, 27); assert_eq!((lit(day), again(day, now)), (90, Some(2036))); assert_eq!(light_text(day, now), "Świeciło 90% tarczy."); assert!(light_text(d(2030, 1, 9), now).starts_with("Będzie świecić") && again(d(2020, 2, 29), now).is_none_or(|y| y % 4 == 0));
    }
}
