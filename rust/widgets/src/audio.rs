//! Widget dźwięku: System (Spotify i inne odtwarzacze przez sterowanie Windows, bez logowania), Karty (dźwięk z otwartych kart)
//! albo Pliki (lokalny odtwarzacz). Każdy tryb jest tworzony leniwie, a nieaktywne tryby nie mają timerów ani nasłuchiwaczy.
use crate::{fmt::cut, hooks::*, kit::{now, *}, media::*};
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{cell::{Cell, RefCell}, path::Path, rc::{Rc, Weak}};

/// Jeden tryb widgetu dźwięku.
trait Pane { fn w(&self) -> QWidget; fn start(&self) {} fn stop(&self) {} fn teardown(&self) {} }
fn pane(class: &str, spacing: i64) -> (QWidget, QVBoxLayout) { let w = sub_widget(class, Nil); w.setObjectName(b"clear"); let l = QVBoxLayout::new_Widget(w); l.setContentsMargins(0, 0, 0, 0); l.setSpacing(spacing); (w, l) }
fn cover_label() -> QLabel { let c = QLabel::new(); c.setFixedSize_i_i(58, 58); c.setObjectName(b"cover"); c }

// ---------------------------------------------------------------- dźwięk z kart
struct TabRow { tab: QWidget, w: QWidget, title: QLabel, sub: QLabel, play: QToolButton, mute: QToolButton, view: RefCell<Option<Rc<dyn AudioView>>> }
impl TabRow {
    fn new(p: &Rc<TabsPane>, tab: QWidget) -> Rc<TabRow> {
        let w = sub_widget("TabAudioRow", Nil); w.setObjectName(b"clear"); let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(0, 3, 0, 3); h.setSpacing(4); let c = vbox(0); let (title, sub) = (lbl("", "h3"), lbl("", "muted")); c.addWidget(title); c.addWidget(sub); h.addLayout_Layout_i(c, 1);
        let [play, mute, go] = [("play", "Odtwarzaj / pauza"), ("volume", "Wycisz kartę"), ("external", "Przejdź do karty")].map(|(k, t)| { let b = tool(k, 16, 30, t); h.addWidget(b); b });
        let r = Rc::new(TabRow { tab, w, title, sub, play, mute, view: RefCell::new(None) }); let pw = Rc::downgrade(p);
        play.on_clicked(wk!(r, |_c| if let Some(v) = r.view() { v.run_js(txt::TAB_JS_TOGGLE); let pw = pw.clone(); single_shot(400, move || if let Some(p) = pw.upgrade() { p.refresh() }); })); let pw = Rc::downgrade(p);
        mute.on_clicked(wk!(r, |_c| if let Some(v) = r.view() { v.set_muted(!v.muted()); if let Some(p) = pw.upgrade() { p.refresh(); } })); let wf = p.f.clone();
        go.on_clicked(move |_| if let Some(b) = wf.up().and_then(|f| browser(&f)) { b.activate_tab(&tab) }); r
    }
    fn view(&self) -> Option<Rc<dyn AudioView>> { self.view.borrow().clone() }
    fn update_from(self: &Rc<Self>, v: &Rc<dyn AudioView>) {
        *self.view.borrow_mut() = Some(v.clone()); let t = [v.title(), host_of(&v.url()), "Karta".into()].into_iter().find(|t| !t.is_empty()).unwrap_or_default(); self.title.setText(&cut(&t, 34));
        gicon(&self.mute, if v.muted() { "mute" } else { "volume" }, 16); self.state(v.audible()); let me = self; v.run_js_cb(txt::TAB_JS_INFO, Box::new(wk!(me, |j| me.got(&j))));
    }
    fn state(&self, on: bool) { gicon(&self.play, if on { "pause" } else { "play" }, 16); self.sub.setText(if on { "gra" } else { "wstrzymano" }); }
    fn got(&self, j: &Json) {
        let Some(d) = j.as_str().and_then(V::parse).and_then(|v| v.dict()) else { return }; let t: Vec<String> = [d.get("a").s(), d.get("t").s()].into_iter().filter(|x| !x.is_empty()).collect();
        if !t.is_empty() { self.title.setText(&cut(&t.join(" – "), 34)); } self.state(d.get("playing").truthy());
    }
}
/// Nasłuchuje, które karty odtwarzają dźwięk (YouTube, SoundCloud…), i pozwala je wyciszyć / zatrzymać.
struct TabsPane { f: W<WidgetFrame>, w: QWidget, list: QVBoxLayout, empty: QLabel, rows: RefCell<Vec<Rc<TabRow>>>, known: RefCell<Vec<P>>, timer: QTimer, sub: RefCell<Option<(Rc<Signal>, u64)>>, me: Weak<TabsPane> }
impl TabsPane {
    fn new(f: &WidgetFrame) -> Rc<dyn Pane> {
        let (w, l) = pane("TabsPane", 2); let list = vbox(0); let empty = lbl_wrap("Żadna karta nie odtwarza teraz dźwięku.", "muted2"); l.addLayout(list); l.addWidget(empty); l.addWidget(lbl_wrap("Sterowanie działa dla stron z odtwarzaczem HTML5 (YouTube, SoundCloud i inne).", "muted"));
        let t = timer(&w, false); let me = Rc::new_cyclic(|me| TabsPane { f: f.weak(), w, list, empty, rows: RefCell::default(), known: RefCell::default(), timer: t, sub: RefCell::new(None), me: me.clone() }); t.on_timeout(wk!(me, | | me.refresh())); me
    }
    fn refresh(self: &Rc<Self>) {
        let Some(b) = self.f.up().and_then(|f| browser(&f)) else { return }; let mut live: Vec<(QWidget, Rc<dyn AudioView>)> = vec![];
        for t in b.audio_tabs() {
            let Some(v) = t.views.iter().find(|v| v.audible()).or(t.views.first()) else { continue }; let mut k = self.known.borrow_mut();   // przy podziale ekranu: strona, która gra
            if v.audible() && !k.contains(&t.tab.0) { k.push(t.tab.0); } if k.contains(&t.tab.0) { live.push((t.tab, v.clone())); }
        }
        let has = |p: P| live.iter().any(|x| x.0.0 == p); self.known.borrow_mut().retain(|p| has(*p)); let (keep, gone) = self.rows.take().into_iter().partition::<Vec<_>, _>(|r| has(r.tab.0)); for r in gone { r.w.deleteLater(); } *self.rows.borrow_mut() = keep;
        for (t, v) in &live {
            let old = self.rows.borrow().iter().find(|r| r.tab.0 == t.0).cloned(); let r = old.unwrap_or_else(|| { let r = TabRow::new(self, *t); self.list.addWidget(r.w); self.rows.borrow_mut().push(r.clone()); r }); r.update_from(v);
        }
        self.empty.setVisible(live.is_empty());
    }
}
impl Pane for TabsPane {
    fn w(&self) -> QWidget { self.w }
    fn start(&self) {
        let Some(me) = self.me.upgrade() else { return }; if let Some(b) = self.f.up().and_then(|f| browser(&f)) { let s = b.audio_changed(); let id = s.connect(self.w, wk!(me, |_x| me.refresh())); *self.sub.borrow_mut() = Some((s, id)); }
        self.timer.start_i(3000); me.refresh();
    }
    fn stop(&self) { self.timer.stop(); if let Some((s, id)) = self.sub.borrow_mut().take() { s.disconnect(id); } }
}

// ---------------------------------------------------------------- pliki
/// Prosty odtwarzacz lokalnych plików audio.
struct LocalPane { w: QWidget, player: QMediaPlayer, files: RefCell<Vec<String>>, idx: Cell<i64>, cover: QLabel, song: QLabel, artist: QLabel }
impl LocalPane {
    fn new(_f: &WidgetFrame) -> Rc<dyn Pane> {
        let (w, l) = pane("LocalPane", 6); let player = QMediaPlayer::new_Object(w); let out = QAudioOutput::new_Object(w); player.setAudioOutput(out); out.setVolume(0.6);
        let top = hbox(10); let cover = cover_label(); let info = vbox(0); let song = lbl_wrap("Brak utworu", "h3"); let artist = lbl("Dodaj pliki audio przyciskiem +", "muted"); info.addWidget(song); info.addWidget(artist); top.addWidget(cover); top.addLayout_Layout_i(info, 1); l.addLayout(top);
        let pos = QSlider::new_Orientation(Qt::Orientation::Horizontal); pos.setRange(0, 0); pos.on_sliderMoved(move |p| player.setPosition(p)); l.addWidget(pos); let row = hbox(4); let [prev, play, next] = ["prev", "play", "next"].map(|k| { let b = tool(k, 20, 34, ""); row.addWidget(b); b });
        let add = tool("plus", 18, 34, "Dodaj pliki audio"); row.addStretch(); row.addWidget(add); l.addLayout(row); let me = Rc::new(LocalPane { w, player, files: RefCell::default(), idx: Cell::new(-1), cover, song, artist });
        prev.on_clicked(wk!(me, |_c| me.step(-1))); play.on_clicked(wk!(me, |_c| me.toggle())); next.on_clicked(wk!(me, |_c| me.step(1))); add.on_clicked(wk!(me, |_c| me.add()));
        player.on_positionChanged(move |p| if !pos.isSliderDown() { pos.setValue(p) }); player.on_durationChanged(move |d| pos.setRange(0, d)); player.on_metaDataChanged(wk!(me, | | me.meta()));
        player.on_mediaStatusChanged(wk!(me, |s| if s == QMediaPlayerE::MediaStatus::EndOfMedia { me.step(1) })); player.on_playbackStateChanged(move |s| gicon(&play, if s == QMediaPlayerE::PlaybackState::PlayingState { "pause" } else { "play" }, 20)); me
    }
    fn add(&self) {
        let fs = open_files(&self.w, "Wybierz muzykę", &paths().base_home.to_string_lossy(), "Audio (*.mp3 *.flac *.wav *.ogg *.m4a *.aac)"); if fs.is_empty() { return; } let first = self.files.borrow().is_empty(); self.files.borrow_mut().extend(fs);
        if first { self.idx.set(0); self.load(); self.player.play(); }
    }
    fn load(&self) { let f = self.files.borrow().get(self.idx.get() as usize).cloned().unwrap_or_default(); self.player.setSource(&QUrl::fromLocalFile(&f)); self.song.setText(&Path::new(&f).file_stem().unwrap_or_default().to_string_lossy()); }
    fn step(&self, d: i64) { let n = self.files.borrow().len() as i64; if n > 0 { self.idx.set((self.idx.get() + d).rem_euclid(n)); self.load(); self.player.play(); } }
    fn toggle(&self) { if self.files.borrow().is_empty() { self.add(); } else if self.player.playbackState() == QMediaPlayerE::PlaybackState::PlayingState { self.player.pause() } else { self.player.play() } }
    fn meta(&self) {
        use QMediaMetaDataE::Key as K; let md = self.player.metaData(); let t = md.stringValue(K::Title); if !t.is_empty() { self.song.setText(&t); } self.artist.setText(&md.stringValue(K::ContributingArtist));
        match meta_image(&md, K::ThumbnailImage).or_else(|| meta_image(&md, K::CoverArtImage)) { Some(i) => self.cover.setPixmap(&fit(&QPixmap::fromImage(&i), 58, true)), None => self.cover.clear() }
    }
}
impl Pane for LocalPane { fn w(&self) -> QWidget { self.w } fn teardown(&self) { self.player.stop(); } }   // muzyka gra dalej po zwinięciu panelu

// ---------------------------------------------------------------- System
/// Tryb „System”: aplikacja Spotify (lub inny odtwarzacz) przez systemowe sterowanie Windows – bez logowania.
struct SystemPane { f: W<WidgetFrame>, w: QWidget, st: RefCell<MediaUpdate>, msg: QLabel, card: QWidget, cover: QLabel, song: QLabel, artist: QLabel, app: QLabel, bar: QProgressBar, btns: [QToolButton; 3], tick: QTimer, subs: Cell<Option<(u64, u64)>>, me: Weak<SystemPane> }
impl SystemPane {
    fn new(f: &WidgetFrame) -> Rc<dyn Pane> {
        let (w, l) = pane("SystemPane", 6); let msg = lbl_wrap("", "muted2"); let card = clear_widget(); let c = QVBoxLayout::new_Widget(card); c.setContentsMargins(0, 0, 0, 0); c.setSpacing(6); let top = hbox(10); let cover = cover_label(); let info = vbox(0);
        let elided = |t: &str, o: &[u8]| { let e = elide_label(); e.setText(t); e.setObjectName(o); info.addWidget(e); e }; let song = elided("Nic nie gra", b"h3"); let artist = elided("", b"muted"); let app = lbl("", "muted"); info.addWidget(app); top.addWidget(cover); top.addLayout_Layout_i(info, 1); c.addLayout(top);
        let bar = QProgressBar::new(); bar.setRange(0, 1000); bar.setTextVisible(false); bar.setFixedHeight(5); c.addWidget(bar); let row = hbox(4); row.addStretch(); let wf = f.weak();
        let btns = [("prev", MediaCmd::SkipPrevious), ("play", MediaCmd::TogglePlayPause), ("next", MediaCmd::SkipNext)].map(|(k, x)| { let b = tool(k, 20, 36, ""); hand(&b); let wf = wf.clone(); b.on_clicked(move |_| if let Some(m) = media_of(&wf) { m.cmd(x) }); row.addWidget(b); b });
        row.addStretch(); c.addLayout(row); l.addWidget(msg); l.addWidget(card); let tick = timer(&w, false);
        let me = Rc::new_cyclic(|me| SystemPane { f: wf, w, st: RefCell::default(), msg, card, cover, song, artist, app, bar, btns, tick, subs: Cell::new(None), me: me.clone() }); tick.on_timeout(wk!(me, | | me.progress())); me   // tylko pasek postępu, bez zapytań
    }
    fn message(&self, t: &str) { self.card.hide(); self.msg.show(); self.msg.setText(t); }
    fn show_state(&self, st: MediaUpdate) {
        *self.st.borrow_mut() = st.clone();
        let s = match st { MediaUpdate::Playing(s) => s, MediaUpdate::Error(e) => { self.tick.stop(); self.message(&e); return; } MediaUpdate::Empty => { self.tick.stop(); self.message("Nic nie gra. Włącz muzykę w aplikacji Spotify (albo innym odtwarzaczu) – utwór pojawi się tu sam, bez logowania."); return; } };
        self.msg.hide(); self.card.show(); self.song.setText(if s.title.is_empty() { "Bez tytułu" } else { &s.title }); self.artist.setText(&s.artist); self.app.setText(&s.app);
        self.btns[1].setIcon(&glyph(if s.playing { "pause" } else { "play" })); for (b, on) in self.btns.iter().zip([s.prev, s.toggle, s.next]) { b.setEnabled(on); }
        self.bar.setVisible(s.dur > 0.0); self.progress(); if s.playing && s.dur > 0.0 { self.tick.start_i(1000); } else { self.tick.stop(); }
    }
    fn progress(&self) { if let MediaUpdate::Playing(s) = &*self.st.borrow() && s.dur != 0.0 { let pos = s.pos + if s.playing { now() - s.at } else { 0.0 }; self.bar.setValue((1000.0 * pos.min(s.dur).max(0.0) / s.dur) as i64); } }
    fn set_cover(&self, d: &[u8]) { let pm = QPixmap::new(); if !d.is_empty() && pm.loadFromData(d) { self.cover.setPixmap(&fit(&pm, 58, true)); } else { self.cover.clear(); } }
}
fn media_of(f: &W<WidgetFrame>) -> Option<MediaSession> { Some((*f.up()?.host()?.media(MediaSession::new)).clone()) }
impl Pane for SystemPane {
    fn w(&self) -> QWidget { self.w }
    fn start(&self) {
        if !MediaSession::available() { self.message("Sterowanie systemowe jest dostępne tylko w Windows. Użyj trybu Karty lub Spotify."); return; }
        let (Some(m), Some(me)) = (media_of(&self.f), self.me.upgrade()) else { return }; let a = m.updated.connect(self.w, wk!(me, |s| me.show_state(s))); let b = m.cover_ready.connect(self.w, wk!(me, |d| me.set_cover(&d))); self.subs.set(Some((a, b))); m.register(); self.show_state(m.state());
    }
    fn stop(&self) { self.tick.stop(); if let (Some((a, b)), Some(m)) = (self.subs.take(), media_of(&self.f)) { m.updated.disconnect(a); m.cover_ready.disconnect(b); m.unregister(); } }
}

/// Tryby: (klucz ustawień, nazwa).
const MODES: [(&str, &str); 3] = [("system", "System"), ("tabs", "Karty"), ("local", "Pliki")];
pub struct AudioWidget { f: W<WidgetFrame>, btns: [QToolButton; 3], panes: RefCell<[Option<Rc<dyn Pane>>; 3]>, mode: Cell<Option<usize>> }
impl AudioWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let row = hbox(4); let group = QButtonGroup::new_Object(f.w); let btns = MODES.map(|(_, name)| { let b = QToolButton::new(); b.setObjectName(b"aipick"); b.setCheckable(true); b.setText(name); hand(&b); group.addButton(b); row.addWidget(b); b }); row.addStretch(); f.lay.addLayout(row);
        let me = Rc::new(AudioWidget { f: f.weak(), btns, panes: RefCell::default(), mode: Cell::new(None) }); for (b, (k, _)) in btns.iter().zip(MODES) { b.on_clicked(wk!(me, |_c| me.select(k))); }
        let m = f.store.settings.get("audio_mode").s(); me.select(if MODES.iter().any(|x| x.0 == m) { &m } else if MediaSession::available() { "system" } else { "tabs" }); me   // dawny tryb „Spotify” (logowanie) → System steruje aplikacją Spotify
    }
    fn cur(&self) -> Option<Rc<dyn Pane>> { self.panes.borrow()[self.mode.get()?].clone() }
    /// Przełącza tryb: „system”, „tabs” albo „local”.
    pub fn select(&self, key: &str) {
        let (Some(f), Some(k)) = (self.f.up(), MODES.iter().position(|m| m.0 == key)) else { return }; if self.mode.get() == Some(k) { return; } if f.running.get() && let Some(p) = self.cur() { p.stop(); }
        self.mode.set(Some(k)); f.store.settings.set("audio_mode", key); f.store.save_soon();
        if self.cur().is_none() { let p = [SystemPane::new, TabsPane::new, LocalPane::new][k](&f); f.lay.addWidget(p.w()); self.panes.borrow_mut()[k] = Some(p); }
        for (i, p) in self.panes.borrow().clone().iter().enumerate() { if let Some(p) = p { p.w().setVisible(i == k); } } self.btns[k].setChecked(true); if f.running.get() && let Some(p) = self.cur() { p.start(); }
    }
}
impl Widget for AudioWidget {
    fn start(&self) { if let Some(p) = self.cur() { p.start(); } }
    fn stop(&self) { if let Some(p) = self.cur() { p.stop(); } }
    fn teardown(&self) { let v = self.panes.borrow().clone(); for p in v.iter().flatten() { p.teardown(); } }
    any!();
}
