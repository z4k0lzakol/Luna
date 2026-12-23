//! Systemowe sterowanie multimediami Windows (SMTC) – to samo, co pokazuje nakładka głośności Windows. Działa z aplikacją
//! Spotify (i innymi odtwarzaczami) bez logowania i bez kluczy. Wszystkie wywołania systemu idą w osobnym wątku; zdarzenia
//! (zmiana utworu/stanu) przychodzą same – nic nie jest odpytywane w tle. Wyniki trafiają do wątku okna przez `post`.
use luna_base::{txt, upper_first};
use luna_core::{qt::*, *};
use std::{cell::{Cell, RefCell}, sync::{atomic::{AtomicBool, AtomicI64, Ordering::SeqCst}, mpsc::{channel, Sender}, Arc}};

/// „SpotifyAB.SpotifyMusic_…!Spotify” / „Spotify.exe” / „MSEdge” → czytelna nazwa aplikacji.
pub fn app_label(aumid: &str) -> String {
    let a = aumid.rsplit('!').next().unwrap_or(""); let a = a.rsplit('\\').next().unwrap_or("");
    let a = match a.char_indices().rev().nth(3) { Some((i, _)) if a[i..].eq_ignore_ascii_case(".exe") => &a[..i], _ => a };
    let a = match a.rsplit_once('.') { Some((n, x)) if !n.is_empty() && x.len() >= 20 && x.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) => n, _ => a };   // „Brave.MK45UGGFX…” – identyfikator instalacji
    let n = txt::APP_NAMES().get(&a.to_lowercase()).s(); if !n.is_empty() { n } else if aumid.to_lowercase().contains("spotify") { "Spotify".into() } else { upper_first(a) }
}
/// Odtwarzany utwór. `pos` i `dur` w sekundach, `at` – kiedy odtwarzacz podał pozycję (do płynnego paska postępu).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaState { pub app: String, pub title: String, pub artist: String, pub playing: bool, pub prev: bool, pub next: bool, pub toggle: bool, pub pos: f64, pub dur: f64, pub at: f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub enum MediaUpdate { /** Nic nie gra. */ #[default] Empty, Error(String), Playing(MediaState) }

#[derive(Clone, Copy, PartialEq)]
enum Msg { Attach, Detach, Kick, Cmd(MediaCmd), Quit }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MediaCmd { TogglePlayPause, SkipNext, SkipPrevious }
impl MediaCmd { pub fn name(self) -> &'static str { match self { MediaCmd::TogglePlayPause => "toggle_play_pause", MediaCmd::SkipNext => "skip_next", MediaCmd::SkipPrevious => "skip_previous" } } }

class! {
    pub struct MediaSession(QObject) {
        pub updated: Signal<MediaUpdate>, /** Okładka (bajty obrazu; puste – brak). */ pub cover_ready: Signal<Vec<u8>>,
        state: RefCell<MediaUpdate>, tx: RefCell<Option<Sender<Msg>>>, subs: Arc<AtomicI64>, serial: u64, live: bool, #[doc(hidden)] pub sent: RefCell<Vec<MediaCmd>>,
    }
}
impl MediaSession {
    pub fn new() -> MediaSession { Self::build(cfg!(windows)) }
    /// Bez systemu: stan podaje się przez `emit` (testy). `available` jak w Windows.
    #[doc(hidden)] pub fn detached() -> MediaSession { Self::build(false) }
    fn build(live: bool) -> MediaSession {
        thread_local! { static N: Cell<u64> = const { Cell::new(0) }; } let n = N.with(|n| { n.set(n.get() + 1); n.get() });
        let me = MediaSession::make(QObject::new(), Signal::new(), Signal::new(), RefCell::default(), RefCell::new(None), Arc::default(), n, live, RefCell::default());
        me.w.on_destroyed(bind!(me, |_o| me.send(Msg::Quit))); me
    }
    /// Sterowanie systemowe istnieje tylko w Windows.
    pub fn available() -> bool { cfg!(windows) }
    /// Ostatnio odczytany stan.
    pub fn state(&self) -> MediaUpdate { self.state.borrow().clone() }
    #[doc(hidden)] pub fn emit(&self, u: MediaUpdate) { *self.state.borrow_mut() = u.clone(); self.updated.emit(u); }
    fn send(&self, m: Msg) { if let Some(t) = &*self.tx.borrow() { let _ = t.send(m); } }
    /// Widget stał się widoczny. Nasłuch zdarzeń działa tylko, gdy jakiś widget jest widoczny.
    pub fn register(&self) {
        if self.subs.fetch_add(1, SeqCst) != 0 || !self.live { return; }
        if self.tx.borrow().is_none() {   // bezczynny wątek czeka na wiadomość i nie zużywa CPU
            let (tx, rx) = channel(); *self.tx.borrow_mut() = Some(tx.clone()); let (id, serial, subs) = (self.w.0 as usize, self.serial, self.subs.clone());
            let out = Out { id, serial }; let _ = std::thread::Builder::new().name("luna-smtc".into()).spawn(move || worker::run(rx, tx, subs, out));
        }
        self.send(Msg::Attach);
    }
    pub fn unregister(&self) { let left = self.subs.load(SeqCst) - 1; self.subs.store(left.max(0), SeqCst); if left <= 0 { self.send(Msg::Detach); } }
    pub fn subscribers(&self) -> i64 { self.subs.load(SeqCst) }
    pub fn cmd(&self, c: MediaCmd) { if self.live { self.send(Msg::Cmd(c)) } else { self.sent.borrow_mut().push(c) } }
}
impl Default for MediaSession { fn default() -> Self { MediaSession::new() } }

/// Droga z wątku systemu do obiektu w wątku okna (numer chroni przed trafieniem w nowy obiekt pod tym samym adresem).
#[derive(Clone, Copy)]
struct Out { id: usize, serial: u64 }
#[cfg_attr(not(windows), allow(dead_code))]
impl Out {
    fn with(self, f: impl FnOnce(MediaSession) + Send + 'static) { post(move || if let Some(m) = MediaSession::from_qt(self.id as P).filter(|m| m.serial == self.serial) { f(m) }) }
    fn update(self, u: MediaUpdate) { self.with(move |m| m.emit(u)) }
    fn cover(self, d: Vec<u8>) { self.with(move |m| m.cover_ready.emit(d)) }
}

#[cfg(not(windows))]
mod worker {
    use super::*;
    pub fn run(rx: std::sync::mpsc::Receiver<Msg>, _tx: Sender<Msg>, _subs: Arc<AtomicI64>, _out: Out) { let _: Arc<AtomicBool> = Arc::default(); while !matches!(rx.recv(), Ok(Msg::Quit) | Err(_)) {} }
}
#[cfg(windows)]
mod worker {
    use super::*;
    use std::{sync::mpsc::{Receiver, RecvTimeoutError}, time::{Duration, Instant}};
    use windows::{core::Result, Foundation::TypedEventHandler, Media::Control::{GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status}, Storage::Streams::DataReader};

    struct Smtc { tx: Sender<Msg>, pending: Arc<AtomicBool>, subs: Arc<AtomicI64>, out: Out, mgr: Option<Manager>, mgr_tokens: Option<(i64, i64)>, sess: Option<(Session, String, [i64; 3])>, cover: Option<(String, String, String)> }
    fn id(s: &Session) -> String { s.SourceAppUserModelId().map(|h| h.to_string_lossy()).unwrap_or_default() }
    fn kick<A: windows::core::RuntimeType + 'static, B: windows::core::RuntimeType + 'static>(tx: &Sender<Msg>, p: &Arc<AtomicBool>) -> TypedEventHandler<A, B> {
        let (tx, p) = (tx.clone(), p.clone()); TypedEventHandler::new(move |_, _| { if !p.swap(true, SeqCst) { let _ = tx.send(Msg::Kick); } Ok(()) })   // serię zdarzeń zbieramy w jeden odczyt
    }
    pub fn run(rx: Receiver<Msg>, tx: Sender<Msg>, subs: Arc<AtomicI64>, out: Out) {
        let mut s = Smtc { tx, pending: Arc::default(), subs, out, mgr: None, mgr_tokens: None, sess: None, cover: None }; let mut due: Option<Instant> = None;
        loop {
            let m = match due { Some(t) => rx.recv_timeout(t.saturating_duration_since(Instant::now())), None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected) };
            let r = match m {
                Ok(Msg::Attach) => s.attach(), Ok(Msg::Detach) => { s.detach(); Ok(()) } Ok(Msg::Cmd(c)) => s.cmd(c), Ok(Msg::Kick) => { due = Some(Instant::now() + Duration::from_millis(150)); Ok(()) }
                Err(RecvTimeoutError::Timeout) => { due = None; s.read() } Ok(Msg::Quit) | Err(RecvTimeoutError::Disconnected) => { s.detach(); return; }
            };
            if let Err(e) = r { eprintln!("SMTC: {e:?}"); out.update(MediaUpdate::Error("Nie udało się odczytać odtwarzacza systemowego.".into())); }   // błąd systemu nie może zatrzymać programu
        }
    }
    impl Smtc {
        fn attach(&mut self) -> Result<()> {
            if self.mgr.is_none() { self.mgr = Some(Manager::RequestAsync()?.join()?); }
            if let (Some(m), None) = (&self.mgr, self.mgr_tokens) { self.mgr_tokens = Some((m.SessionsChanged(&kick(&self.tx, &self.pending))?, m.CurrentSessionChanged(&kick(&self.tx, &self.pending))?)); }
            self.read()
        }
        fn detach(&mut self) { if let (Some(m), Some((a, b))) = (&self.mgr, self.mgr_tokens.take()) { let _ = m.RemoveSessionsChanged(a); let _ = m.RemoveCurrentSessionChanged(b); } let _ = self.bind(None); }
        /// Nasłuch zdarzeń tylko na wybranej sesji (utwór, stan odtwarzania, pozycja).
        fn bind(&mut self, s: Option<&Session>) -> Result<()> {
            if let (Some(n), Some((_, old, _))) = (s, &self.sess) && id(n) == *old { return Ok(()); }
            if let Some((o, _, [a, b, c])) = self.sess.take() { let _ = o.RemoveMediaPropertiesChanged(a); let _ = o.RemovePlaybackInfoChanged(b); let _ = o.RemoveTimelinePropertiesChanged(c); }
            if let Some(n) = s { let (t, p) = (&self.tx, &self.pending); self.sess = Some((n.clone(), id(n), [n.MediaPropertiesChanged(&kick(t, p))?, n.PlaybackInfoChanged(&kick(t, p))?, n.TimelinePropertiesChanged(&kick(t, p))?])); }
            Ok(())
        }
        /// Najpierw Spotify, potem sesja, którą Windows uznaje za bieżącą, potem cokolwiek, co gra.
        fn pick(&self) -> Option<Session> {
            let m = self.mgr.as_ref()?; let v: Vec<Session> = m.GetSessions().map(|l| l.into_iter().collect()).unwrap_or_default();
            if let Some(s) = v.iter().find(|s| id(s).to_lowercase().contains("spotify")) { return Some(s.clone()); }
            if let Ok(s) = m.GetCurrentSession() { return Some(s); }
            v.iter().find(|s| s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()) == Ok(Status::Playing)).or(v.first()).cloned()
        }
        fn read(&mut self) -> Result<()> {
            self.pending.store(false, SeqCst); if self.subs.load(SeqCst) == 0 || self.mgr.is_none() { return Ok(()); }
            let s = self.pick(); self.bind(s.as_ref())?; let Some(s) = s else { self.out.update(MediaUpdate::Empty); return Ok(()) };
            let p = s.TryGetMediaPropertiesAsync()?.join()?; let (pb, tl) = (s.GetPlaybackInfo()?, s.GetTimelineProperties()?); let ctl = pb.Controls()?;
            let secs = |t: i64| (t / 10) as f64 / 1e6; let text = |h: Result<windows::core::HSTRING>| h.map(|h| h.to_string_lossy()).unwrap_or_default();
            let dur = secs(tl.EndTime()?.Duration - tl.StartTime()?.Duration); let now = luna_base::now(); let at = (tl.LastUpdatedTime().map_or(0, |t| t.UniversalTime) - 116_444_736_000_000_000) as f64 / 1e7;
            let artist = text(p.Artist()); let artist = if artist.is_empty() { text(p.AlbumArtist()) } else { artist };
            let st = MediaState { app: app_label(&id(&s)), title: text(p.Title()), artist, playing: pb.PlaybackStatus()? == Status::Playing, prev: ctl.IsPreviousEnabled()?, next: ctl.IsNextEnabled()?,
                toggle: ctl.IsPlayPauseToggleEnabled()?, pos: secs(tl.Position()?.Duration), dur: dur.max(0.0), at: if at > 1e9 && at <= now { at } else { now } };
            let key = (st.app.clone(), st.title.clone(), st.artist.clone()); self.out.update(MediaUpdate::Playing(st));
            if self.cover.as_ref() != Some(&key) {
                self.cover = Some(key); let mut data = vec![];
                if let Ok(t) = p.Thumbnail() {
                    let st = t.OpenReadAsync()?.join()?; let r = DataReader::CreateDataReader(&st.GetInputStreamAt(0)?)?;
                    let n = r.LoadAsync(st.Size()?.min(u32::MAX as u64) as u32)?.join()?; data = vec![0; n as usize]; r.ReadBytes(&mut data)?;
                }
                self.out.cover(data);
            }
            Ok(())
        }
        fn cmd(&self, c: MediaCmd) -> Result<()> {
            let Some(s) = self.pick() else { return Ok(()) };
            match c { MediaCmd::TogglePlayPause => s.TryTogglePlayPauseAsync()?, MediaCmd::SkipNext => s.TrySkipNextAsync()?, MediaCmd::SkipPrevious => s.TrySkipPreviousAsync()? }.join()?; Ok(())
        }
    }
}
