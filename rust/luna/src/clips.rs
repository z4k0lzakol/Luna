//! Żywe kafelki na ekranie głównym: rysowanie po bokach zegara, menu i odświeżanie, gdy ekran główny widać.
use crate::prelude::*;

const FOOT: i64 = 28; const EDGE: i64 = 16; const GAP: i64 = 12; const WIDE: i64 = 304; const TALL: f64 = 300.0;

class! {
    /// Jeden kafelek; treść zawsze z `clips()`.
    pub struct ClipTile(QWidget) { id: i64, b: W<Browser>, hot: Cell<bool>, down: Cell<bool> }
}
impl ClipTile {
    fn new(b: &Browser, home: &QWidget, id: i64) -> ClipTile {
        let w = luna_ui::sub_widget("ClipTile", *home); hand(&w); w.setMouseTracking(true); let me = ClipTile::make(w, id, b.weak(), Cell::new(false), Cell::new(false));
        w.set_paintEvent(bind!(me, |_e| me.paint())); w.set_enterEvent(bind!(me, |_e| { me.hot.set(true); me.w.update(); })); w.set_leaveEvent(bind!(me, |_e| { me.hot.set(false); me.w.update(); }));
        w.set_mousePressEvent(bind!(me, |e| if e.button() == Qt::MouseButton::LeftButton { me.down.set(true) })); w.set_mouseReleaseEvent(bind!(me, |e| { let hit = me.down.replace(false) && me.w.rect().contains(&e.position().toPoint()); if hit { me.open(e.modifiers() & Qt::KeyboardModifier::ControlModifier != 0); } }));
        w.set_keyPressEvent(bind!(me, |e| if matches!(e.key(), 0x0100_0004 | 0x0100_0005 | 0x20) { me.open(false) } else { e.ignore() })); w.set_contextMenuEvent(bind!(me, |e| me.menu(&e.globalPos()))); me
    }
    fn open(&self, new: bool) { let (Some(b), Some(c)) = (self.b.up(), clips().get(self.id)) else { return }; if new || !c.container.is_empty() { b.open_url_new_tab(&c.url, &c.container); } else if let Some(t) = b.cur() { t.go(&c.url); } }
    fn paint(&self) {
        let Some(c) = clips().get(self.id) else { return }; let (w, h) = (self.w.width() as f64, self.w.height() as f64); let foot = FOOT as f64; let p = Pt::aa(&*self.w); p.setRenderHint(QPainterE::RenderHint::SmoothPixmapTransform);
        let shape = QPainterPath::new(); shape.addRoundedRect(&rf(1.0, 1.0, w - 2.0, h - 2.0), 13.0, 13.0); p.save(); p.setClipPath_PainterPath_ClipOperation(&shape, 1); p.fillRect_RectF_Color(&rf(0.0, 0.0, w, h), &col("#1d1d1b"));
        let area = (w, h - foot);
        if let Some(pic) = clips().pic(self.id) {
            let d = pic.devicePixelRatio(); let (pw, ph) = (pic.width() as f64 / d, pic.height() as f64 / d); let k = (area.0 / pw).min(1.15); let (dw, dh) = (pw * k, ph * k);
            let img = pic.toImage(); p.fillRect_RectF_Color(&rf(0.0, 0.0, w, area.1), &img.pixelColor_i_i((img.width() - 3).max(0), (img.height() / 2).max(0)));   // tło strony, gdy kawałek jest węższy niż kafelek
            let cut = (area.1 / dh).min(1.0); let y = if dh < area.1 { (area.1 - dh) / 2.0 } else { 0.0 }; p.drawPixmap_RectF_Pixmap_RectF(&rf((area.0 - dw) / 2.0, y, dw, dh * cut), &pic, &rf(0.0, 0.0, pic.width() as f64, pic.height() as f64 * cut));
        } else { p.setPen_Pen(&pen(&col("#8f8b80"), 1.0)); p.drawText_RectF_i_s(&rf(0.0, 0.0, w, area.1), Qt::AlignmentFlag::AlignCenter, "Wczytywanie…"); }
        p.fillRect_RectF_Color(&rf(0.0, area.1, w, foot), &col(if self.hot.get() { "#2a2a27" } else { "#1d1d1b" })); let f = self.w.font(); f.setPixelSize(11); p.setFont(&f); let fm = QFontMetrics::new(&f);
        let when = if clips().busy() == Some(self.id) && c.at == 0 { "wczytywanie".into() } else { ago((now() as i64 - c.at).max(0)) }; let tw = fm.horizontalAdvance(&when) as f64; p.setPen_Pen(&pen(&col("#a9a498"), 1.0));
        p.drawText_RectF_i_s(&rf(w - 14.0 - tw - 2.0, area.1, tw + 4.0, foot), Qt::AlignmentFlag::AlignVCenter | Qt::AlignmentFlag::AlignRight, &when); let left = w - 14.0 * 2.0 - tw - 10.0; p.drawText_RectF_i_s(&rf(14.0, area.1, left, foot), Qt::AlignmentFlag::AlignVCenter | Qt::AlignmentFlag::AlignLeft, &fm.elidedText(&c.name, Qt::TextElideMode::ElideRight, left as i64)); p.restore();
        p.setBrush(&QBrush::new()); p.setPen_Pen(&pen(&col(if self.hot.get() || self.w.hasFocus() { "#fffbea" } else { "#efe9d8" }), 2.0)); p.drawRoundedRect(&rf(1.0, 1.0, w - 2.0, h - 2.0), 13.0, 13.0);
    }
    fn menu(&self, at: &QPoint) {
        let (Some(b), Some(c)) = (self.b.up(), clips().get(self.id)) else { return }; let id = self.id; let m = QMenu::new_Widget(b.w); m.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true);
        let (u, k) = (c.url.clone(), c.container.clone()); b.act(&m, "app", "Otwórz stronę w nowej karcie", "", true, move |b| { b.open_url_new_tab(&u, &k); }); b.act(&m, "reload", "Odśwież teraz", "", true, move |_| clips().check(id));
        let s = m.addMenu_Icon_s(&glyph("clock"), "Odświeżaj"); for (n, t) in CLIP_EVERY { let a = s.addAction(t); a.setCheckable(true); a.setChecked(c.every == n); a.on_triggered(move |_| clips().edit(id, |c| c.every = n)); } m.addSeparator();
        b.act_plain(&m, if c.right { "Przenieś na lewą stronę" } else { "Przenieś na prawą stronę" }, move |_| clips().edit(id, |c| c.right = !c.right));
        let col: Vec<i64> = clips().all().iter().filter(|x| x.right == c.right).map(|x| x.id).collect(); let i = col.iter().position(|x| *x == id).unwrap_or(0); if i > 0 { b.act_plain(&m, "Przesuń wyżej", move |_| clips().shift(id, true)); } if i + 1 < col.len() { b.act_plain(&m, "Przesuń niżej", move |_| clips().shift(id, false)); }
        m.addSeparator(); b.act(&m, "trash", "Odepnij kafelek", "", true, move |b| b.clip_remove(id)); m.popup(at);
    }
}

/// Wysokości zdjęć w kolumnie: naturalne, a gdy brakuje miejsca – równo przycięte. None – nie zmieści się nawet skrót.
fn fit(natural: &[f64], room: f64) -> Option<Vec<f64>> {
    let free = room - natural.len() as f64 * FOOT as f64 - (natural.len().max(1) - 1) as f64 * GAP as f64; if free < natural.len() as f64 * 44.0 { return None; }
    let (mut lo, mut hi) = (44.0, TALL); if natural.iter().map(|x| x.min(hi)).sum::<f64>() <= free { return Some(natural.iter().map(|x| x.clamp(44.0, hi)).collect()); }
    for _ in 0..24 { let mid = (lo + hi) / 2.0; if natural.iter().map(|x| x.clamp(44.0, mid)).sum::<f64>() <= free { lo = mid } else { hi = mid } } Some(natural.iter().map(|x| x.clamp(44.0, lo)).collect())
}

type Shown = RefCell<Vec<ClipTile>>;
impl Browser {
    fn clips_on(&self) -> bool { !self.private && self.feature("live_tiles") }
    pub(crate) fn clip_pick(&self, v: &WebView, x: i64, y: i64) {
        if clips().len() >= MAX_CLIPS { return self.notice().info(&format!("Na ekranie głównym jest już {MAX_CLIPS} kafelków. Odepnij któryś prawym przyciskiem i spróbuj ponownie."), 6000, "home"); } clip_pick(v, x, y);
    }
    /// Strona zgłosiła wskazany kawałek.
    pub(crate) fn clip_picked(&self, v: &WebView, d: &Dict) {
        if d.get("off").truthy() || !self.clips_on() || !v.url().starts_with("http") { return; }
        match clips().add(v, d) {
            Some(id) => self.clip_said("Kawałek strony jest na ekranie głównym.", vec![("Pokaż".into(), self.act_fn(|b| { b.new_tab(NewTab::default()); }), true), ("Cofnij".into(), Some(Rc::new(move || { clips().remove(id); })), false)]),
            None => self.notice().info("Nie udało się przypiąć tego miejsca. Wskaż większy fragment.", 4500, "home"),
        }
    }
    fn clip_remove(&self, id: i64) { let Some(x) = clips().remove(id) else { return }; let x = RefCell::new(Some(x)); self.clip_said("Kafelek odpięty.", vec![("Cofnij".into(), Some(Rc::new(move || if let Some(x) = x.take() { clips().put_back(x); })), true)]); }
    /// Pasek z przyciskami, który sam znika po ośmiu sekundach.
    fn clip_said(&self, text: &'static str, l: Vec<(String, Option<Rc<dyn Fn()>>, bool)>) { self.notice().ask(text, l, "home"); self.later(8000, move |b| if b.notice().w.isVisible() && b.notice().text.text() == text { b.notice().w.hide(); }); }

    /// Układa kafelki po bokach zegara tak, żeby nie zasłaniały zegara, wyszukiwarki ani aplikacji.
    pub(crate) fn clips_layout(&self, h: &luna_home::HomePage) {
        let keep = get_attr::<Shown>(&h.w, "_kafelki").unwrap_or_else(|| { set_attr(&h.w, "_kafelki", Shown::default()); get_attr::<Shown>(&h.w, "_kafelki").unwrap() });
        let l = if self.clips_on() && !curtain_down() { clips().all() } else { vec![] }; let same = keep.borrow().iter().map(|t| t.id).eq(l.iter().map(|c| c.id));
        if !same { let old = keep.replace(l.iter().map(|c| ClipTile::new(self, &h.w, c.id)).collect()); for t in old { t.w.hide(); t.w.deleteLater(); } }
        if l.is_empty() { return; } let (w, tall) = (h.w.width(), h.w.height()); let wide = WIDE.min((w - 300) / 2 - EDGE - 20); let tiles = keep.borrow();
        if wide < 170 || tall < 220 { for t in tiles.iter() { t.w.hide(); } return; }
        // przeszkody: zegar (środkowe 300 px), pole wyszukiwania i rząd aplikacji
        let top = |x: &QWidget| x.mapTo(h.w, &QPoint::new_i_i(0, 0)); let hidden = |x: &QWidget| !x.isVisibleTo(&h.w); let mut walls = vec![((w - 300) / 2, top(&h.headbox).y())]; for x in [QWidget(h.search.0), QWidget(h.grid.0)] { if !hidden(&x) { let p = top(&x); walls.push(((w - x.width()) / 2, p.y())); } }
        let floor = walls.iter().filter(|(x, _)| EDGE + wide + 16 > *x).map(|(_, y)| y - 14).min().unwrap_or(tall - EDGE);
        for right in [false, true] {
            let mine: Vec<(&ClipTile, &Clip)> = tiles.iter().zip(&l).filter(|(_, c)| c.right == right).collect(); let natural: Vec<f64> = mine.iter().map(|(_, c)| c.h as f64 * (wide as f64 / c.w.max(1) as f64).min(1.15)).collect();
            let (mut n, mut hs) = (mine.len(), None); while n > 0 && hs.is_none() { hs = fit(&natural[..n], (floor - EDGE) as f64); if hs.is_none() { n -= 1; } } let hs = hs.unwrap_or_default(); let mut y = EDGE;
            for (i, (t, _)) in mine.iter().enumerate() { let Some(ph) = hs.get(i) else { t.w.hide(); continue }; let hh = ph.round() as i64 + FOOT; t.w.setGeometry_i_i_i_i(if right { w - EDGE - wide } else { EDGE }, y, wide, hh); t.w.show(); t.w.raise_(); t.w.update(); y += hh + GAP; }
        }
    }
    pub(crate) fn clips_relayout(&self) { for t in self.tabs() { if t.on_home() { self.clips_layout(&t.home); } } }
    /// Czy ktoś patrzy teraz na ekran główny w którymś oknie.
    fn home_seen() -> bool { !curtain_down() && !screen_locked() && windows().iter().any(|b| b.clips_on() && b.w.isVisible() && !b.w.isMinimized() && b.cur().is_some_and(|t| t.on_home())) }
    pub(crate) fn clips_tick(&self) { if clips().is_empty() { return; } if self.s.closing.get() || !Self::home_seen() { return clips().calm(); } clips().check_due(); self.clips_repaint(); }
    fn clips_repaint(&self) { for b in windows() { if let Some(t) = b.cur().filter(|t| t.on_home()) { if let Some(k) = get_attr::<Shown>(&t.home.w, "_kafelki") { for x in k.borrow().iter() { x.w.update(); } } } } }
    /// Raz na program: zegar odświeżania; układ po każdej zmianie listy.
    pub(crate) fn start_clips(&self) {
        let me = self; let t = QTimer::new_Object(self.w); t.on_timeout(bind!(me, | | me.clips_tick())); t.start_i(30_000); clips().changed.connect(self.w, bind!(me, |_x| { for b in windows() { b.clips_relayout(); } me.clips_repaint(); }));
        home_hooks(|h| *h.side.borrow_mut() = Some(Rc::new(|h: &luna_home::HomePage, shown: bool| { let Some(b) = windows().into_iter().find(|b| b.w.0 == h.w.window().0).or_else(|| windows().into_iter().next()) else { return }; b.clips_layout(h); if shown { b.later(700, |b| b.clips_tick()); } })));
    }
    #[doc(hidden)] pub fn test_clips(&self) -> V { let t = self.cur(); let l: List = t.and_then(|t| get_attr::<Shown>(&t.home.w, "_kafelki")).map(|k| k.borrow().iter().map(|x| { let g = x.w.geometry(); V::from(list![x.id, x.w.isVisible(), g.x(), g.y(), g.width(), g.height()]) }).collect()).unwrap_or_default(); let c: List = clips().all().iter().map(|c| V::from(list![c.id, &c.name[..], &c.place.sel[..], c.w, c.h, c.right, c.at, c.fails, clips().pic(c.id).is_some()])).collect(); list![l, c].into() }
    #[doc(hidden)] pub fn test_clip_menu(&self, i: usize) { if let Some(k) = self.cur().and_then(|t| get_attr::<Shown>(&t.home.w, "_kafelki")) { if let Some(x) = k.borrow().get(i) { x.menu(&x.w.mapToGlobal(&QPoint::new_i_i(40, 40))); } } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wysokosci() {
        assert_eq!(fit(&[100.0, 80.0], 400.0), Some(vec![100.0, 80.0])); let v = fit(&[300.0, 60.0, 300.0], 420.0).unwrap(); assert!((v.iter().sum::<f64>() - (420.0 - 84.0 - 24.0)).abs() < 0.1 && (v[1] - 60.0).abs() < 0.1, "{v:?}"); assert_eq!(fit(&[100.0, 100.0], 120.0), None);
    }
}
