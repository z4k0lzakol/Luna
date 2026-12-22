//! Dźwięki interfejsu: syntezowane przy pierwszym użyciu, zapisywane do ~/.luna_dzwieki (te same pliki co w luna.py).
use crate::rnd::PyRandom;
use luna_base::{data_file, feature_on, settings, txt};
use luna_core::{qt::*, *};
use std::{cell::{Cell, RefCell}, f64::consts::PI, path::Path};

const SR: f64 = 44100.0;
struct Tone { f0: f64, f1: Option<f64>, t0: f64, dur: f64, tau: f64, att: f64, gain: f64, harm: f64 }
impl Default for Tone { fn default() -> Tone { Tone { f0: 0.0, f1: None, t0: 0.0, dur: 0.2, tau: 0.08, att: 0.004, gain: 0.3, harm: 0.0 } } }
/// Ton z opadającą obwiednią (opcjonalnie z poślizgiem wysokości f0 → f1 w pierwszych 30 ms).
fn tone(n: usize, a: Tone) -> Vec<f64> {
    let mut out = vec![0.0; n]; let mut ph = 0.0; let i0 = (a.t0 * SR) as usize;
    for k in 0..(a.dur * SR) as usize {
        let i = i0 + k; if i >= n { break; }
        let t = k as f64 / SR; let f = match a.f1 { None => a.f0, Some(f1) => f1 + (a.f0 - f1) * (-t / 0.012).exp() };
        ph += 2.0 * PI * f / SR; let env = (t / a.att).min(1.0) * (-t / a.tau).exp();
        out[i] = a.gain * env * (ph.sin() + a.harm * (2.0 * ph).sin());
    }
    out
}
/// Szum filtrowany z przesuwaną częstotliwością (szelest / „whoosh”).
fn sweep(n: usize, f0: f64, f1: f64, dur: f64, gain: f64, seed: u64, peak: f64) -> Vec<f64> {
    let mut r = PyRandom::new(seed); let mut out = vec![0.0; n]; let (mut lp, mut lp2) = (0.0, 0.0); let m = (dur * SR) as usize;
    for (k, o) in out.iter_mut().enumerate().take(m) {
        let x = k as f64 / m.saturating_sub(1).max(1) as f64; let fc = f0 * (f1 / f0).powf(x); let a = 1.0 - (-2.0 * PI * fc / SR).exp();
        lp += a * (r.uniform(-1.0, 1.0) - lp); lp2 += a * (lp - lp2);
        let env = if x < peak { (x / peak).powf(1.6) } else { ((1.0 - x) / (1.0 - peak)).powf(1.3) };
        *o = gain * env * (lp - lp2 * 0.6) * 2.2;
    }
    out
}
fn mix(n: usize, parts: &[Vec<f64>]) -> Vec<f64> { let mut o = vec![0.0; n]; for p in parts { for (i, v) in p.iter().enumerate() { o[i] += v; } } o }
/// Dźwięki z filmu pokazowego: (nazwa, próbki −1…1, 44,1 kHz mono).
pub fn sound_defs() -> Vec<(String, Vec<f64>)> {
    let n = |d: f64| (d * SR) as usize; let mut d: Vec<(String, Vec<f64>)> = vec![]; let mut add = |k: &str, v| d.push((k.into(), v));
    let k = n(0.06); add("click", mix(k, &[tone(k, Tone { f0: 3200., dur: 0.05, tau: 0.006, gain: 0.25, ..Tone::default() }), sweep(k, 4000., 6000., 0.02, 0.12, 3, 0.55)]));
    let k = n(0.2); add("pick", mix(k, &[sweep(k, 600., 3000., 0.18, 0.3, 4, 0.7), tone(k, Tone { f0: 700., f1: Some(520.), dur: 0.12, tau: 0.05, gain: 0.12, ..Tone::default() })]));
    let k = n(0.09); add("hover", tone(k, Tone { f0: 1320., dur: 0.08, tau: 0.02, gain: 0.15, ..Tone::default() }));
    let k = n(0.26); add("drop", mix(k, &[tone(k, Tone { f0: 90., f1: Some(150.), dur: 0.25, tau: 0.07, gain: 0.55, harm: 0.3, ..Tone::default() }), sweep(k, 1400., 500., 0.06, 0.18, 5, 0.2)]));
    let k = n(0.34); add("split", sweep(k, 1600., 380., 0.32, 0.32, 6, 0.35));
    let k = n(0.36); add("slide_in", sweep(k, 380., 2300., 0.34, 0.3, 7, 0.62));
    let k = n(0.36); add("slide_out", sweep(k, 2300., 380., 0.34, 0.28, 8, 0.38));
    // panele: krótki, spokojny dźwięk – dwa ciche, miękkie tony (w górę przy otwieraniu, w dół przy zamykaniu)
    let k = n(0.32);
    add("panel_open", mix(k, &[tone(k, Tone { f0: 587.3, dur: 0.2, tau: 0.06, att: 0.008, gain: 0.09, ..Tone::default() }), tone(k, Tone { f0: 784.0, t0: 0.07, dur: 0.22, tau: 0.07, att: 0.008, gain: 0.08, ..Tone::default() })]));
    add("panel_close", mix(k, &[tone(k, Tone { f0: 784.0, dur: 0.2, tau: 0.06, att: 0.008, gain: 0.07, ..Tone::default() }), tone(k, Tone { f0: 587.3, t0: 0.07, dur: 0.22, tau: 0.07, att: 0.008, gain: 0.07, ..Tone::default() })]));
    let k = n(0.24); add("switch", mix(k, &[sweep(k, 800., 2600., 0.2, 0.22, 9, 0.5), tone(k, Tone { f0: 880., dur: 0.1, tau: 0.03, gain: 0.06, t0: 0.12, ..Tone::default() })]));
    for (i, f) in [587.3, 659.3, 740.0, 880.0, 987.8].into_iter().enumerate() {   // pentatonika D – kolejne „pyknięcia”
        let k = n(0.16); add(&format!("pop{i}"), tone(k, Tone { f0: f, f1: Some(f * 1.3), dur: 0.15, tau: 0.05, att: 0.002, gain: 0.3, harm: 0.15, ..Tone::default() }));
    }
    let k = n(0.06); add("tick", mix(k, &[tone(k, Tone { f0: 2400., dur: 0.05, tau: 0.008, gain: 0.28, ..Tone::default() }), sweep(k, 5000., 7000., 0.015, 0.12, 10, 0.55)]));
    let k = n(0.22); add("block", mix(k, &[tone(k, Tone { f0: 220., f1: Some(330.), dur: 0.2, tau: 0.05, gain: 0.35, harm: 0.2, ..Tone::default() }), tone(k, Tone { f0: 660., dur: 0.1, tau: 0.03, gain: 0.08, t0: 0.03, ..Tone::default() })]));
    let k = n(1.8); let v: Vec<_> = [587.3, 740.0, 880.0, 1174.7].into_iter().enumerate().map(|(i, f)| tone(k, Tone { f0: f, t0: i as f64 * 0.035, dur: 1.6, tau: 0.6, att: 0.003, gain: 0.12, harm: 0.08, ..Tone::default() })).collect(); add("chime", mix(k, &v));
    d
}
/// Plik WAV (16 bitów, mono) z próbek.
pub fn wav(data: &[f64]) -> Vec<u8> {
    let n = data.len() as u32 * 2; let mut o = Vec::with_capacity(44 + n as usize);
    o.extend(b"RIFF"); o.extend((36 + n).to_le_bytes()); o.extend(b"WAVEfmt "); o.extend(16u32.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend(1u16.to_le_bytes());
    o.extend(44100u32.to_le_bytes()); o.extend(88200u32.to_le_bytes()); o.extend(2u16.to_le_bytes()); o.extend(16u16.to_le_bytes()); o.extend(b"data"); o.extend(n.to_le_bytes());
    for v in data { o.extend(((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()); }
    o
}
/// Zapisuje dźwięki do katalogu, jeśli brakuje ich albo są w starej wersji.
pub fn write_sounds(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?; let stamp = dir.join("wersja.txt");
    if stamp.exists() && std::fs::read_to_string(&stamp)?.trim() == txt::SOUND_VER { return Ok(()); }
    for (name, data) in sound_defs() { std::fs::write(dir.join(name + ".wav"), wav(&data))?; }
    std::fs::write(stamp, txt::SOUND_VER)
}
class! {
    /// Odtwarzacz krótkich dźwięków interfejsu (QSoundEffect). Pliki powstają raz (synteza), potem tylko odtwarzanie.
    pub struct UiSounds(QObject) { fx: RefCell<Vec<(String, QSoundEffect)>>, ok: Cell<Option<bool>> }
}
impl UiSounds {
    fn new() -> UiSounds { UiSounds::make(QObject::new(), RefCell::default(), Cell::new(None)) }
    fn ensure(&self) -> bool {
        if let Some(ok) = self.ok.get() { return ok; }
        self.ok.set(Some(false));
        if std::env::var_os("LUNA_NO_SOUND").is_some_and(|v| !v.is_empty()) { return false; }
        let dir = data_file(".luna_dzwieki"); if write_sounds(&dir).is_err() { return false; }
        let Ok(l) = std::fs::read_dir(&dir) else { return false };
        for f in l.flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|x| x == "wav")) {
            let e = QSoundEffect::new_Object(self.w); e.setSource(&QUrl::fromLocalFile(&f.to_string_lossy()));
            self.fx.borrow_mut().push((f.file_stem().unwrap_or_default().to_string_lossy().into_owned(), e));
        }
        self.ok.set(Some(true)); true
    }
    fn play(&self, name: &str, vol: f64) {
        if !self.ensure() { return; }
        let e = self.fx.borrow().iter().find(|x| x.0 == name).map(|x| x.1); let Some(e) = e else { return };
        let level = settings().get("ui_volume").i_or(60).clamp(0, 100) as f64 / 100.0;
        if level > 0.0 { e.setVolume((0.85 * level * vol).clamp(0.0, 1.0)); e.play(); }
    }
}
thread_local! { static SND: RefCell<Option<UiSounds>> = const { RefCell::new(None) }; static READY: Cell<bool> = const { Cell::new(false) }; }
/// Włącza dźwięki po wczytaniu ustawień (w Pythonie: `_UISND[0].store = store` w konstruktorze okna). Wcześniej `ui_sound` milczy.
pub fn ui_sounds_ready() { READY.with(|r| r.set(true)); }
/// Krótki dźwięk interfejsu; `delay` w ms.
pub fn ui_sound(name: &str, vol: f64, delay: i64) {
    if QCoreApplication::instance().is_null() || !READY.with(|r| r.get()) || !feature_on("ui_sounds") { return; }
    if delay != 0 { let n = name.to_owned(); single_shot(delay, move || ui_sound(&n, vol, 0)); return; }
    let s = SND.with(|s| s.borrow_mut().get_or_insert_with(UiSounds::new).clone()); s.play(name, vol);
}
