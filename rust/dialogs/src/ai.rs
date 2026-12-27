//! Ustawienia → Asystent AI: kto jest w panelu i w jakiej kolejności, a dla LunaAI – dostawca, klucz API, model i zgoda na zarządzanie przeglądarką.
use crate::{kit::*, pages, settings::SettingsDialog};
use luna_base::{Store, host_of, txt};
use luna_core::{qt::*, *};
use luna_secure::{ai::*, talk};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc};

const ROW: i64 = 62;
class! {
    /// Lista asystentów: wiersze przesuwa się uchwytem albo strzałkami, a przełącznik pokazuje lub chowa asystenta w panelu.
    pub struct AiOrder(QWidget) { store: Store, rows: RefCell<Vec<(String, QWidget)>>, /** Przeciągany wiersz: nazwa i miejsce chwytu. */ drag: RefCell<Option<(String, i64)>>, on: Rc<dyn Fn(&str, bool)> }
}
impl AiOrder {
    pub fn new(store: &Store, on: impl Fn(&str, bool) + 'static) -> AiOrder {
        let w = sub_widget("AiOrder", Nil); let me = AiOrder::make(w, store.clone(), RefCell::default(), RefCell::default(), Rc::new(on)); let l = ai_list(&store.settings); w.setFixedHeight(l.len() as i64 * ROW);
        for (n, on) in l { let r = me.line(&n, on); me.rows.borrow_mut().push((n, r)); }
        w.set_resizeEvent(bind!(me, |e| { me.w.base_resizeEvent(e); me.place(false); }));
        w.set_paintEvent(bind!(me, |_e| { let p = Pt::widget(&me.w); for i in 1..me.rows.borrow().len() as i64 { p.fillRect_Rect_Color(&QRect::new_i_i_i_i(16, i * ROW, me.w.width() - 32, 1), &col("#252525")); } })); me
    }
    fn line(&self, name: &str, on: bool) -> QWidget {
        let r = QFrame::new_Widget(self.w); r.setObjectName(b"airow"); let h = QHBoxLayout::new_Widget(r); h.setContentsMargins(8, 0, 16, 0); h.setSpacing(12); let own = name == LUNA_AI;
        let g = QToolButton::new(); g.setObjectName(b"aigrip"); g.setIcon(&glyph_c("grip", "#8c8c8c")); g.setIconSize(&QSize::new_i_i(20, 20)); g.setFixedSize_i_i(30, 36); g.setCursor(&cursor(Qt::CursorShape::SizeVerCursor)); g.setToolTip("Przeciągnij, żeby zmienić kolejność. Z klawiatury: strzałki w górę i w dół."); g.setFocusPolicy(11 /* StrongFocus */); h.addWidget(g);
        let url = txt::PROVIDERS().get(name).s(); let ic = QLabel::new(); ic.setFixedSize_i_i(30, 30); ic.setPixmap(&ai_icon(name, &url).pixmap_i_i(30, 30)); h.addWidget(ic);
        let c = QVBoxLayout::new(); c.setSpacing(3); c.addStretch(); let t = QHBoxLayout::new(); t.setSpacing(8); t.addWidget(lbl(name, "h3")); if own { t.addWidget(QLabel::new_s("Własne API")); let b = QLabel(t.itemAt(1).widget().0); b.setObjectName(b"aibadge"); b.setFixedHeight(20); } t.addStretch(); c.addLayout(t);
        c.addWidget(lbl(&if own { "Wbudowany asystent na Twoim kluczu API".to_owned() } else { format!("Strona {} – logujesz się swoim kontem", host_of(&url)) }, "muted")); c.addStretch(); h.addLayout_Layout_i(c, 1);
        let (me, n) = (self.clone(), name.to_owned()); let sw = switch(on, bind!(me, |on| { ai_show(&me.store.settings, &n, on); me.saved(); me.sync(); (me.on)(&n, on); })); sw.setToolTip(&format!("Pokazuj {name} w panelu AI")); h.addWidget(sw);
        note(&r, name, if own { "Wbudowany asystent na Twoim kluczu API" } else { "Asystent w panelu z boku" }); set_attr(&r, "_szukaj", if own { "luna ai klucz api byok własny model dostawca openai anthropic claude gemini deepseek inferaft ollama lm studio testuj połączenie zarządzać przeglądarką kolejność widoczność" } else { "asystent ai kolejność widoczność panel" }.to_owned());
        let n = name.to_owned(); g.set_mousePressEvent(bind!(me, |e| { *me.drag.borrow_mut() = Some((n.clone(), g.mapTo(r, &QPoint::new_i_i(0, 0)).y() + e.position().y() as i64)); r.raise_(); me.look(&r, true); }));
        g.set_mouseMoveEvent(bind!(me, |e| me.drag_to(g.mapTo(me.w, &QPoint::new_i_i(0, 0)).y() + e.position().y() as i64)));
        g.set_mouseReleaseEvent(bind!(me, |_e| { let d = me.drag.take(); if let Some((n, _)) = d { me.look(&r, false); me.keep(&n); me.place(true); } }));
        let n = name.to_owned(); g.set_keyPressEvent(bind!(me, |e| { let d = match e.key() { k if k == Qt::Key::Key_Up => -1, k if k == Qt::Key::Key_Down => 1, _ => return g.base_keyPressEvent(e) }; me.step(&n, d); })); r.show(); QWidget(r.0)
    }
    fn look(&self, r: &QWidget, on: bool) { r.setProperty("lift", &on.into()); r.style().unpolish(*r); r.style().polish(*r); }
    fn at(&self, name: &str) -> Option<usize> { self.rows.borrow().iter().position(|r| r.0 == name) }
    fn drag_to(&self, y: i64) {
        let Some((n, grab)) = self.drag.borrow().clone() else { return }; let Some(i) = self.at(&n) else { return }; let k = self.rows.borrow().len(); let r = self.rows.borrow()[i].1; let y = (y - grab).clamp(0, (k as i64 - 1) * ROW); r.move_i_i(0, y);
        let to = ((y + ROW / 2) / ROW) as usize; if to != i { let mut v = self.rows.borrow_mut(); let x = v.remove(i); v.insert(to, x); drop(v); self.place(true); }
    }
    /// Przesuwa asystenta o jedno miejsce.
    pub fn step(&self, name: &str, d: i64) { let Some(i) = self.at(name) else { return }; let to = i as i64 + d; if to < 0 || to >= self.rows.borrow().len() as i64 { return; } { let mut v = self.rows.borrow_mut(); let x = v.remove(i); v.insert(to as usize, x); } self.keep(name); self.place(true); }
    /// Zapisuje miejsce wiersza z ekranu.
    fn keep(&self, name: &str) { if let Some(i) = self.at(name) { if ai_list(&self.store.settings).iter().position(|x| x.0 == name) != Some(i) { ai_move(&self.store.settings, name, i); self.saved(); } } }
    fn saved(&self) { self.store.save_soon(); ai_changed(); }
    /// Kolejność wierszy jak w ustawieniach (pierwsze włączenie LunaAI przenosi ją na początek).
    fn sync(&self) { let l = ai_list(&self.store.settings); self.rows.borrow_mut().sort_by_key(|r| l.iter().position(|x| x.0 == r.0)); self.place(true); }
    fn place(&self, smooth: bool) {
        let held = self.drag.borrow().as_ref().map(|d| d.0.clone()); let w = self.w.width();
        for (i, (n, r)) in self.rows.borrow().iter().enumerate() {
            r.resize_i_i(w, ROW); if held.as_deref() == Some(n) { continue; } let (from, to, r) = (r.y(), i as i64 * ROW, *r); if let Some(t) = get_attr::<Tween>(&r, "_ruch") { t.stop(false); }
            if from == to { continue; } if !smooth || !self.w.isVisible() || !window_anims() { r.move_i_i(0, to); continue; } let t = Tween::new(&r, move |k| r.move_i_i(0, from + ((to - from) as f64 * k).round() as i64), 170, None); set_attr(&r, "_ruch", t.clone()); t.start();
        }
    }
    /// Uchwyt wiersza (do testów).
    #[doc(hidden)] pub fn grip(&self, name: &str) -> Option<QWidget> { self.at(name).map(|i| self.rows.borrow()[i].1.layout().itemAt(0).widget()) }
    /// Asystenci po kolei, tak jak widać ich na liście.
    pub fn names(&self) -> Vec<String> { self.rows.borrow().iter().map(|r| r.0.clone()).collect() }
}

thread_local! { static MODELS: RefCell<HashMap<String, Vec<String>>> = RefCell::default(); }   // listy modeli dostawców, do zamknięcia Luny
/// Dostawca, klucz, model i zgody LunaAI.
fn luna_box(dlg: &SettingsDialog) -> QWidget {
    let w = QWidget::new(); w.setObjectName(b"clear"); let l = QVBoxLayout::new_Widget(w); l.setContentsMargins(0, 0, 0, 0); l.setSpacing(0); let st = dlg.store.clone();
    section(&l, "", ""); l.takeAt(0).delete(); let head = section(&l, "Ustawienia LunaAI", "Rozmowy idą z tego komputera prosto do wybranego dostawcy. To on pobiera za nie opłaty i obowiązują jego zasady prywatności."); head.show();
    let fill: Rc<Cell<bool>> = Rc::new(Cell::new(false));   // pola wypełnia program, nie użytkownik
    // dostawca i adres
    let (r, v) = block("Dostawca", "Firma albo program, z którego modelu korzysta LunaAI."); let pc = QComboBox::new(); for p in AI_PROVIDERS { pc.addItem_s_v(p.name, &p.id.into()); } pc.setCurrentIndex(pc.findData(&ai_cfg(None).id[..].into()).max(0)); v.addWidget(pc);
    let ab = QWidget::new(); ab.setObjectName(b"clear"); let al = QVBoxLayout::new_Widget(ab); al.setContentsMargins(0, 4, 0, 0); al.setSpacing(6); al.addWidget(lbl_wrap("Adres API", "muted2")); let url = glass_in("https://adres-serwera/v1"); al.addWidget(url); let bad = lbl_wrap("", "aiwarn"); al.addWidget(bad); v.addWidget(ab); add_row(&l, r);
    // klucz
    let (r, v) = block("Klucz API", " "); let kd = { let h = v.itemAt(0).layout(); QLabel(h.itemAt(h.count() - 1).widget().0) }; let h = hbox(8); let key = glass_in("Wklej klucz"); hide_text(&key, true); let eye = key.addAction_Icon_ActionPosition(&glyph_c("eye", "#8c8c8c"), 1 /* TrailingPosition */); eye.setToolTip("Pokaż klucz");
    { let on = Cell::new(false); eye.on_triggered(move |_| { on.set(!on.get()); hide_text(&key, !on.get()); eye.setIcon(&glyph_c("eye", if on.get() { "#ececec" } else { "#8c8c8c" })); eye.setToolTip(if on.get() { "Ukryj klucz" } else { "Pokaż klucz" }); }); }
    h.addWidget_Widget_i(key, 1); let (dw, br) = (dlg.w, dlg.browser.clone()); let get = push("Skąd wziąć klucz", move || { let u = ai_cfg(None).provider().keys; if !u.is_empty() { let b = br.clone(); dw.accept(); single_shot(120, move || if alive(b.window().0) { b.open_url_new_tab(u); }); } }); h.addWidget(get); v.addLayout(h); add_row(&l, r);
    // model
    let (r, v) = block("Model", "Nazwa modelu u dostawcy. Listę podaje sam dostawca, po wklejeniu klucza."); let h = hbox(8); let model = glass_in(""); h.addWidget_Widget_i(model, 1); let pick = QPushButton::new_s("Wybierz…"); h.addWidget(pick); v.addLayout(h); add_row(&l, r);
    // test
    let test = main_btn(QPushButton::new_s("Testuj połączenie")); let r = row("Połączenie", "Luna wyśle jedno krótkie pytanie i sprawdzi odpowiedź.", test); let stat = row_desc(&r); add_row(&l, r);
    add_row(&l, switch_row("Pozwól LunaAI zarządzać przeglądarką", "Na Twoją prośbę: karty, strony, formularze, zakładki, historia i podstawowe ustawienia. Przed zamknięciem kilku kart i wypełnieniem formularza Luna zapyta. Hasła, karty płatnicze i okna prywatne są poza zasięgiem. Pozostali asystenci to zwykłe strony, więc nie dostają tej możliwości.", ai_may_act(), |on| { set_ai_may_act(on); }));
    let nr = Rc::new(Cell::new(0u32));   // wynik testu liczy się tylko dla ustawień, które wtedy były wpisane
    let say = move |t: &str, kind: &str| { stat.setText(t); stat.setObjectName(kind.as_bytes()); stat.style().unpolish(stat); stat.style().polish(stat); };
    let saved = { let nr = nr.clone(); move |ok: bool| { nr.set(nr.get() + 1); test.setEnabled(true); if ok { say("Luna wyśle jedno krótkie pytanie i sprawdzi odpowiedź.", "muted") } else { say("System nie udostępnia bezpiecznego schowka, więc klucz zostanie tylko do zamknięcia Luny.", "aiwarn") } } };
    let show: Rc<dyn Fn()> = { let (fill, st) = (fill.clone(), st.clone()); let _ = &st; Rc::new(move || {
        let c = ai_cfg(None); let p = c.provider(); fill.set(true); ab.setVisible(p.open); url.setText(&if p.open && ai_raw(p.id, "url").is_empty() { p.base.to_owned() } else { ai_raw(p.id, "url") }); bad.hide(); key.setText(&c.key); model.setText(&ai_raw(p.id, "model")); model.setPlaceholderText(if p.model.is_empty() { "Wybierz model z listy" } else { p.model });
        kd.setText(if p.open { "Programy na tym komputerze zwykle go nie potrzebują. Zapisany klucz jest zaszyfrowany i nie trafia do kopii zapasowej ani synchronizacji." } else { "Zaszyfrowany na tym komputerze. Nie trafia do kopii zapasowej ani synchronizacji." }); get.setVisible(!p.keys.is_empty()); fill.set(false);
    }) }; show();
    { let (s, sv) = (show.clone(), saved.clone()); pc.on_currentIndexChanged(move |_| { let ok = ai_pick(&V::from(pc.currentData()).s()); s(); sv(ok); }); }
    let edit = |field: &'static str| { let (f, sv) = (fill.clone(), saved.clone()); move |t: String| if !f.get() { let id = ai_cfg(None).id; let ok = ai_put(&id, field, &t); sv(ok); if field == "url" { let e = if t.trim().is_empty() { None } else { clean_url(&t).err() }; bad.setVisible(e.is_some()); bad.setText(&e.unwrap_or_default()); } } };
    url.on_textChanged(edit("url")); key.on_textChanged(edit("key")); model.on_textChanged(edit("model"));
    let ok_here = { let nr = nr.clone(); let id = serial(stat.0); move |n: u32| nr.get() == n && serial(stat.0) == id };   // ustawienia mogły zostać zamknięte
    let menu = move |list: &[String]| {
        let m = QMenu::new_Widget(pick); let now = ai_cfg(None).model; for n in list.iter().take(200) { let a = m.addAction(n); a.setCheckable(true); a.setChecked(*n == now); let n = n.clone(); a.on_triggered(move |_| model.setText(&n)); }
        m.on_aboutToHide(move || m.deleteLater()); m.popup(&pick.mapToGlobal(&QPoint::new_i_i(0, pick.height() + 4)));
    };
    { let (st, nr, ok_here) = (st.clone(), nr.clone(), ok_here.clone()); pick.on_clicked(move |_| {
        let c = ai_cfg(None); let have = MODELS.with(|m| m.borrow().get(&format!("{}{}", c.id, c.url)).cloned()); if let Some(l) = have { return menu(&l); }
        let mut need = c.clone(); need.model = "?".into(); if let Some(t) = need.missing() { return say(&t, "aiwarn"); } nr.set(nr.get() + 1); let n = nr.get(); say("Pobieram listę modeli…", "muted"); let ok_here = ok_here.clone();
        talk::models(&st.nam, &c.clone(), move |r| if ok_here(n) { match r {
            Ok(l) if l.is_empty() => say("Dostawca nie podał listy modeli. Wpisz nazwę ręcznie.", "aiwarn"), Ok(l) => { say("Luna wyśle jedno krótkie pytanie i sprawdzi odpowiedź.", "muted"); MODELS.with(|m| m.borrow_mut().insert(format!("{}{}", c.id, c.url), l.clone())); menu(&l); } Err(f) => say(&fail(&f), "aiwarn"),
        } });
    }); }
    test.on_clicked(move |_| {
        nr.set(nr.get() + 1); let n = nr.get(); let c = ai_cfg(None); test.setEnabled(false); say("Łączę się…", "muted"); let (ok_here, fill, id, url) = (ok_here.clone(), fill.clone(), c.id.clone(), c.url.clone());
        talk::test_link(st.nam, c, move |r| if ok_here(n) { test.setEnabled(true); match r {
            Ok((list, m, ms)) => { if !list.is_empty() { MODELS.with(|x| x.borrow_mut().insert(format!("{id}{url}"), list)); } if ai_cfg(None).model.is_empty() { ai_put(&id, "model", &m); fill.set(true); model.setText(&m); fill.set(false); } say(&format!("Działa. Model {m} odpowiedział po {} s.", format!("{:.1}", ms.max(100) as f64 / 1000.0).replace('.', ",")), "aiok"); }
            Err(f) => say(&fail(&f), "aiwarn"),
        } });
    }); w
}
/// Błąd z dopiskiem od dostawcy (bez klucza).
fn fail(f: &talk::Fail) -> String { if f.more.is_empty() { f.text.clone() } else { format!("{}\nOdpowiedź dostawcy: {}", f.text, f.more) } }

pub(crate) fn page_ai(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Asystent AI", "Panel z boku: kto w nim odpowiada i w jakiej kolejności."); section(&l, "Panel", ""); pages::feats(dlg, &l, &["assistant"]);
    section(&l, "Asystenci", "Włącz tych, których chcesz widzieć w panelu. Kolejność zmienisz, przeciągając za uchwyt."); let bx = collect_options(|| luna_box(dlg)).0;   // pola LunaAI wyszukiwarka znajduje przez jej wiersz – bywają schowane
    let o = AiOrder::new(&dlg.store, move |n, on| if n == LUNA_AI { bx.setVisible(on); }); add_row(&l, o.w); set_attr(&dlg.w, "_ai", o); l.addWidget(bx); bx.setVisible(ai_active(&dlg.store.settings).iter().any(|n| n == LUNA_AI)); l.addStretch_i(1); scroll_page(&w)
}
