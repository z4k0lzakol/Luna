//! Aktualizacje Luny: `Updater` (kopia z repozytorium git), `ReleaseCheck` (nowe wydanie na GitHubie) i `AutoInstaller`
//! (pobranie, sprawdzenie sumy SHA-256 i podpisu, cicha instalacja).
//!
//! WAŻNE: wydania zawierają wersję w Pythonie. Dopóki `SIDE_BY_SIDE` jest włączone, wersja w Rust tylko sprawdza numer
//! wydania – niczego sama nie pobiera ani nie instaluje (`kind()` = None, `fetch`, `install` i `pull` odmawiają).
use crate::{net::{self, Part}, proc};
use luna_base::{exe_path, frozen, json_loads, list_profiles, mac_app_bundle, linux_app_folder, linux_appimage, msix_family, now, other_profiles_open, paths, strip, system, txt, version_tuple};
use luna_core::{qt::*, *};
use luna_secure::util::random;
use regex::Regex;
use std::{cell::{Cell, RefCell}, fs, io::{Read, Write}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::LazyLock, thread, time::{Duration, SystemTime}};

/// Tryb zgodny z oryginałem i podmiany dla testów. Nie da się go włączyć z zewnątrz (zmienną ani argumentem), a prawdziwe
/// uruchomienie instalatora jest w nim zastąpione zapisem polecenia.
#[doc(hidden)] pub mod proba {
    use super::*;
    use std::sync::{Mutex, atomic::{AtomicBool, Ordering::SeqCst}};
    #[derive(Clone, Default)]
    pub struct Opts { /** `AutoInstaller.kind()` */ pub kind: Option<&'static str>, pub msix: bool, /** Repozytorium git; None – Luna zainstalowana. */ pub repo: Option<PathBuf>, /** Adres listy wydań. */ pub api: Option<String>, /** Folder pobranych aktualizacji. */ pub folder: Option<PathBuf>, /** Podpis zamiast Get-AuthenticodeSignature. */ pub signature: Option<String> }
    static ON: AtomicBool = AtomicBool::new(false); static OPTS: Mutex<Option<Opts>> = Mutex::new(None);
    /// Polecenia, które uruchomiłby `install()`: (program, argumenty, zmienne L_…).
    pub static RUNS: Mutex<Vec<(String, Vec<String>, Vec<(String, String)>)>> = Mutex::new(vec![]);
    pub fn original(o: Opts) { *OPTS.lock().unwrap() = Some(o); ON.store(true, SeqCst); }
    pub fn off() { ON.store(false, SeqCst); }
    pub fn active() -> bool { ON.load(SeqCst) }
    pub(super) fn opts() -> Option<Opts> { if active() { OPTS.lock().unwrap().clone() } else { None } }
}
/// Czy ta Luna jest tylko dodatkiem do głównej (wydawanej) wersji – nie aktualizuje się sama.
pub fn side_by_side() -> bool { system::SIDE_BY_SIDE && !proba::active() }
/// Luna ze Sklepu Microsoft (aktualizuje ją Sklep).
pub(crate) fn from_store() -> bool { proba::opts().map_or_else(|| !msix_family().is_empty(), |o| o.msix) }
const REFUSED: &str = "ta wersja Luny nie aktualizuje się sama";

// ---------------------------------------------------------------- repozytorium git
/// Wpisy z `git log --format=%h%x1f%cd%x1f%s%x1f%b%x1e` → `[{hash, date, title, points, note}]` (punkty z linii „- …”).
pub fn parse_changes(raw: &str) -> List {
    let out = List::new();
    for rec in raw.split('\x1e') {
        let p: Vec<&str> = rec.trim_matches('\n').split('\x1f').collect(); if p.len() < 4 || strip(p[2]).is_empty() { continue; }
        let (mut points, mut para): (Vec<String>, Vec<&str>) = (vec![], vec![]);
        for ln in p[3].lines() {
            let s = strip(ln); let low = s.to_lowercase(); if s.is_empty() || low.starts_with("co-authored-by") || low.starts_with("signed-off-by") { continue; }
            if ln.starts_with("- ") { points.push(s.get(2..).unwrap_or("").to_owned()); } else if !points.is_empty() && ln.starts_with("  ") { if let Some(x) = points.last_mut() { x.push(' '); x.push_str(s); } } else { para.push(s); }
        }
        out.push(dict! {"hash" => strip(p[0]), "date" => strip(p[1]), "title" => strip(p[2]), "points" => points, "note" => para.join(" ")});
    }
    out
}
/// `shutil.which("git")`, a potem git z GitHub Desktop.
fn find_git() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["git.exe", "git.cmd"] } else { &["git"] };
    for d in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).filter(|d| d.is_absolute()) { for n in names { let p = d.join(n); if p.is_file() { return Some(p); } } }
    if !cfg!(windows) { return None; }
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("GitHubDesktop");
    let mut v: Vec<PathBuf> = fs::read_dir(root).ok()?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("app-")).map(|e| e.path().join(r"resources\app\git\cmd\git.exe")).filter(|p| p.is_file()).collect(); v.sort(); v.pop()
}
#[derive(Clone)]
struct Git { exe: PathBuf, repo: PathBuf }
impl Git {
    fn run(&self, args: &[&str], interactive: bool, timeout: u64) -> Result<(i32, String, String), String> {
        let mut c = Command::new(&self.exe); c.arg("-C").arg(&self.repo).args(args);
        if !interactive { c.env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never"); proc::no_window(&mut c); }
        proc::run(&mut c, Duration::from_secs(timeout))
    }
    /// fetch i porównanie z gałęzią na GitHubie. (behind, dirty, error, auth, changes)
    fn check(&self, interactive: bool) -> Result<State, String> {
        static AUTH: LazyLock<Regex> = LazyLock::new(|| Regex::new("(?i)could not read Username|Authentication failed|interactivity|403|401").unwrap());
        let mut s = State { checked: now(), auth: true, ..State::default() };
        let (rc, _, err) = self.run(&["fetch", "--quiet", "origin"], interactive, if interactive { 180 } else { 60 })?;
        if rc != 0 { s.auth = !AUTH.is_match(&err); s.error = if s.auth { cut(err.lines().last().unwrap_or("błąd git"), 160) } else { "brak logowania do GitHuba".into() }; return Ok(s); }
        let (rc, out, _) = self.run(&["rev-list", "--count", "HEAD..@{u}"], false, 20)?; if rc == 0 { s.behind = out.parse().unwrap_or(0); }
        let (rc, out, _) = self.run(&["status", "--porcelain", "--untracked-files=no"], false, 20)?; s.dirty = rc == 0 && out.lines().any(|l| !l.ends_with(".pyc"));
        if s.behind > 0 { let (rc, out, _) = self.run(&["log", "--format=%s", "HEAD..@{u}", "-n", "5"], false, 20)?; if rc == 0 { s.changes = out.lines().map(str::to_owned).collect(); } }
        Ok(s)
    }
}
fn cut(s: &str, n: usize) -> String { s.chars().take(n).collect() }
/// Wynik sprawdzenia repozytorium (`up.state`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State { /** Czas sprawdzenia. */ pub checked: f64, /** Liczba nowych zmian na GitHubie. */ pub behind: i64, /** Niezapisane zmiany w folderze Luny. */ pub dirty: bool, pub error: String, /** false – potrzebne logowanie. */ pub auth: bool, pub changes: Vec<String> }

class! {
    /// Luna uruchamiana z repozytorium git: w tle `git fetch` (bez okienek logowania), a gdy na GitHubie są nowe zmiany –
    /// pasek „Dostępna nowa wersja”. Dane logowania przechowuje system – Luna ich nie widzi.
    pub struct Updater(QObject) {
        pub result: Signal<State>, /** Zmiany od ostatnio oglądanej wersji, bieżący commit. */ pub news: Signal<(List, String)>,
        git: Option<Git>, state: RefCell<Option<State>>, busy: Cell<bool>, t: QTimer,
    }
}
thread_local! { static UPDATER: RefCell<Option<Updater>> = const { RefCell::new(None) }; static AUTOINST: RefCell<Option<AutoInstaller>> = const { RefCell::new(None) }; }
impl Updater {
    pub const EVERY_H: i64 = 12;
    fn new() -> Updater {
        let o = QObject::new_Object(QCoreApplication::instance()); let t = QTimer::new_Object(o); t.setSingleShot(true);
        let repo = match proba::opts() { Some(x) => x.repo, None if frozen() => None, None => exe_path().ancestors().skip(1).find(|d| d.join(".git").exists()).map(Path::to_owned) };
        let git = repo.filter(|r| r.join(".git").exists()).and_then(|repo| Some(Git { exe: find_git()?, repo }));
        let me = Updater::make(o, Signal::new(), Signal::new(), git, RefCell::default(), Cell::new(false), t); t.on_timeout(bind!(me, | | me.check(false))); me
    }
    /// Czy Luna działa z repozytorium git.
    pub fn available(&self) -> bool { self.git.is_some() }
    pub fn busy(&self) -> bool { self.busy.get() }
    /// Ostatni wynik; None – jeszcze nie sprawdzano.
    pub fn state(&self) -> Option<State> { self.state.borrow().clone() }
    #[doc(hidden)] pub fn set_state(&self, s: Option<State>, busy: bool) { *self.state.borrow_mut() = s; self.busy.set(busy); }
    /// „a91ed8e z 06.11.2026” – bieżąca wersja (bez sieci).
    pub fn version(&self) -> String {
        let Some(g) = &self.git else { return String::new() };
        match g.run(&["log", "-1", "--format=%h %cd", "--date=format:%d.%m.%Y"], false, 10) { Ok((0, o, _)) => o.replacen(' ', " z ", 1), _ => String::new() }
    }
    /// W tle: fetch i porównanie z gałęzią na GitHubie; wynik w sygnale `result`.
    pub fn check(&self, interactive: bool) {
        let Some(g) = self.git.clone().filter(|_| !self.busy.get()) else { return }; self.busy.set(true);
        thread::spawn(move || {
            let s = g.check(interactive).unwrap_or_else(|e| State { checked: now(), auth: true, error: cut(&e, 160), ..State::default() });
            post(move || if let Some(u) = updater_opt() { u.busy.set(false); *u.state.borrow_mut() = Some(s.clone()); u.t.start_i(Updater::EVERY_H * 3600 * 1000); u.result.emit(s); });
        });
    }
    /// W tle: opisy zmian od commitu `seen` (albo `limit` ostatnich) → sygnał `news`.
    pub fn changes_since(&self, seen: &str, limit: usize) {
        let Some(g) = self.git.clone() else { return }; let seen = seen.to_owned();
        thread::spawn(move || {
            let Ok((0, head, _)) = g.run(&["rev-parse", "HEAD"], false, 10) else { return };
            let send = |raw: Option<String>, head: String| post(move || if let Some(u) = updater_opt() { u.news.emit((raw.map(|r| parse_changes(&r)).unwrap_or_default(), head)) });
            if seen == head { send(None, head); return; }
            let (fmt, date, n, rng) = ("--format=%h%x1f%cd%x1f%s%x1f%b%x1e", "--date=format:%d.%m.%Y", limit.to_string(), format!("{seen}..HEAD"));
            let last = || g.run(&["log", fmt, date, "-n", &n], false, 15);
            let r = if seen.is_empty() || seen.starts_with('-') { last() } else { match g.run(&["log", fmt, date, &rng, "-n", "30"], false, 15) { Ok((c, ..)) if c != 0 => last(), r => r } };   // nieznany commit (np. po przepisaniu historii) – kilka ostatnich
            if let Ok((c, out, _)) = r { send((c == 0).then_some(out), head); }
        });
    }
    /// `git pull --ff-only`: (udało się, komunikat). Wersja dodatkowa odmawia: zmiany trzeba pobrać i zbudować samemu.
    pub fn pull(&self) -> (bool, String) {
        if side_by_side() { return (false, format!("{REFUSED} – pobierz zmiany w GitHub Desktop i zbuduj ją od nowa")); }
        let Some(g) = &self.git else { return (false, "błąd git".into()) };
        match g.run(&["pull", "--ff-only", "--quiet"], false, 120) { Ok((rc, out, err)) => (rc == 0, luna_base::last_chars(if err.is_empty() { &out } else { &err }, 200).to_owned()), Err(e) => (false, cut(&e, 200)) }
    }
}
fn updater_opt() -> Option<Updater> { UPDATER.with(|u| u.borrow().clone()) }
/// `updater()`: jeden na program.
pub fn updater() -> Updater { if let Some(u) = updater_opt() { return u; } let u = Updater::new(); UPDATER.with(|x| *x.borrow_mut() = Some(u.clone())); u }

// ---------------------------------------------------------------- wydania na GitHubie
class! {
    /// Sprawdza najnowsze wydanie na GitHubie. Jedno zapytanie po starcie (i co 12 godzin), nic poza numerem wersji.
    pub struct ReleaseCheck(QObject) {
        /// Jest nowsze wydanie: (wersja, adres strony wydania).
        pub found: Signal<(String, String)>,
        /// Sprawdzenie skończone bez nowej wersji (true) albo błędem (false).
        pub done: Signal<bool>, assets: RefCell<Dict>, id: u64,
    }
}
thread_local! { static CHECKS: RefCell<std::collections::HashMap<u64, W<ReleaseCheck>>> = RefCell::default(); static NEXT: Cell<u64> = const { Cell::new(0) }; }
impl ReleaseCheck {
    /// Żyje tak długo jak `parent` (okno ustawień albo program).
    pub fn new(parent: impl Ptr<QObject>) -> ReleaseCheck {
        let id = NEXT.with(|n| n.replace(n.get() + 1)); let me = ReleaseCheck::make(QObject::new_Object(parent), Signal::new(), Signal::new(), RefCell::default(), id);
        CHECKS.with(|c| c.borrow_mut().insert(id, me.weak())); me.w.on_destroyed(move |_| { let x = CHECKS.try_with(|c| c.borrow_mut().remove(&id)); drop(x); }); me
    }
    /// Nazwa pliku wydania → adres pobrania (po udanym sprawdzeniu).
    pub fn assets(&self) -> Dict { self.assets.borrow().clone() }
    pub fn check(&self) {
        let id = self.id; let api = proba::opts().and_then(|o| o.api).unwrap_or_else(|| txt::RELEASES_API.into());
        thread::spawn(move || {
            let r = net::read(&api, Some("application/vnd.github+json"), Duration::from_secs(15), 32 << 20).ok().and_then(|b| String::from_utf8(b).ok());
            post(move || {
                let Some(me) = CHECKS.with(|c| c.borrow().get(&id).cloned()).and_then(|w| w.up()) else { return };   // okno ustawień już zamknięte
                match r.and_then(|t| parse_release(&t)) {
                    None => me.done.emit(false),
                    Some(r) => if !r.ver.is_empty() && version_tuple(&r.ver) > version_tuple(txt::VERSION) { *me.assets.borrow_mut() = r.assets; me.found.emit((r.ver, r.url)); } else { me.done.emit(!r.ver.is_empty()); }
                }
            });
        });
    }
}
struct Release { ver: String, url: String, assets: Dict }
fn parse_release(t: &str) -> Option<Release> {
    let d = json_loads(t)?.dict()?; let tag = d.get("tag_name"); let ver = if d.has("tag_name") { tag.text() } else { String::new() }.trim_start_matches(['v', 'V']).to_owned();
    let a = d.get("assets").l(); if a.iter().any(|x| x.dict().is_none()) { return None; }
    let url = d.get("html_url").s(); Some(Release { ver, url: if url.is_empty() { txt::RELEASES_URL.into() } else { url }, assets: a.iter().map(|x| (x.get("name").s().into(), V::from(x.get("browser_download_url").s()))).collect() })
}

// ---------------------------------------------------------------- pobranie i instalacja
class! {
    /// Pobiera nowe wydanie w tle, sprawdza sumę SHA-256 z pliku SHA256SUMS.txt tego samego wydania (Windows: także podpis
    /// Authenticode) i instaluje po cichu – przy zamknięciu Luny albo od razu z ponownym uruchomieniem.
    pub struct AutoInstaller(QObject) {
        /// (wersja, ścieżka sprawdzonego instalatora)
        pub ready: Signal<(String, String)>, pub failed: Signal<String>, /** Procent pobrania. */ pub progress: Signal<i64>,
        got: RefCell<Option<(String, String)>>, busy: Cell<bool>, launched: Cell<bool>,
    }
}
/// `auto_installer()`: jeden na program.
pub fn auto_installer() -> AutoInstaller {
    if let Some(a) = auto_opt() { return a; }
    let o = QObject::new_Object(QCoreApplication::instance()); let a = AutoInstaller::make(o, Signal::new(), Signal::new(), Signal::new(), RefCell::default(), Cell::new(false), Cell::new(false)); AUTOINST.with(|x| *x.borrow_mut() = Some(a.clone())); a
}
fn auto_opt() -> Option<AutoInstaller> { AUTOINST.with(|a| a.borrow().clone()) }
/// Do `luna_base::restart_luna`: czeka pobrana aktualizacja – instalacja i jedno uruchomienie, nie dwa naraz.
pub fn install_waiting_update() -> bool { auto_opt().is_some_and(|a| a.install(true)) }
/// Wzorzec nazwy pliku wydania dla danego sposobu instalacji.
fn asset_pattern(kind: &str) -> Option<&'static str> { Some(match kind { "win" => r"^Luna-(?:[\d.]+-)?Windows-Setup\.exe$", "mac" => r"^Luna-(?:[\d.]+-)?macOS-arm64\.dmg$", "appimage" => r"^Luna-(?:[\d.]+-)?Linux-x86_64\.AppImage$", "tar" => r"^Luna-(?:[\d.]+-)?Linux-x86_64\.tar\.gz$", _ => return None }) }
fn is_sum(s: &str) -> bool { s.len() == 64 && s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) }
/// Suma pliku `name` z treści SHA256SUMS.txt.
fn wanted_sum(text: &str, name: &str) -> Option<String> { text.lines().find(|l| strip(l).ends_with(name)).and_then(|l| luna_base::split_ws(l).first().map(|s| s.to_lowercase())).filter(|s| is_sum(s)) }
fn sha(p: &Path) -> Result<String, String> {
    let mut f = fs::File::open(p).map_err(|e| e.to_string())?; let mut h = ring::digest::Context::new(&ring::digest::SHA256); let mut b = vec![0; 1 << 20];
    loop { let n = f.read(&mut b).map_err(|e| e.to_string())?; if n == 0 { break; } h.update(&b[..n]); } Ok(h.finish().as_ref().iter().map(|x| format!("{x:02x}")).collect())
}
fn download_dir() -> PathBuf {
    if let Some(d) = proba::opts().and_then(|o| o.folder) { return d; }
    let env = |n: &str| std::env::var_os(n).filter(|x| !x.is_empty()).map(PathBuf::from); let home = &paths().base_home;
    (if cfg!(target_os = "macos") { home.join("Library").join("Caches") } else if cfg!(windows) { env("LOCALAPPDATA").unwrap_or_else(|| home.clone()) } else { env("XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache")) }).join("Luna-aktualizacje")
}
impl AutoInstaller {
    /// Jak ta Luna się aktualizuje: „win”, „mac”, „appimage”, „tar” albo None (bez automatycznej aktualizacji).
    pub fn kind() -> Option<&'static str> {
        if let Some(o) = proba::opts() { return o.kind; } if side_by_side() || !frozen() { return None; }
        if cfg!(windows) { return (!system::can_self_install() && msix_family().is_empty()).then_some("win"); }
        if cfg!(target_os = "macos") { return mac_app_bundle().map(|_| "mac"); }
        if !linux_appimage().is_empty() { return Some("appimage"); } linux_app_folder().map(|_| "tar")
    }
    pub fn supported() -> bool { Self::kind().is_some() }
    pub fn busy(&self) -> bool { self.busy.get() }
    /// Pobiera i sprawdza wydanie; wynik w sygnałach `ready` albo `failed`.
    pub fn fetch(&self, ver: &str, assets: &Dict) {
        if side_by_side() { self.failed.emit(REFUSED.into()); return; } if self.busy.get() { return; }
        let got = self.got.borrow().clone(); if let Some(g) = got.filter(|g| g.0 == ver) { self.ready.emit(g); return; }
        let re = Self::kind().and_then(asset_pattern).and_then(|p| Regex::new(p).ok());
        let name = assets.keys().into_iter().find(|n| re.as_ref().is_some_and(|r| r.is_match(n))); let sums = assets.get("SHA256SUMS.txt").s();
        let Some(name) = name.filter(|_| !sums.is_empty()) else { self.failed.emit("w wydaniu brakuje instalatora albo sum kontrolnych".into()); return };
        self.busy.set(true); let (ver, url) = (ver.to_owned(), assets.get(&name).s());
        thread::spawn(move || {
            let r = std::panic::catch_unwind(|| download(&name, &url, &sums)).unwrap_or_else(|_| Err("Exception".into()));
            post(move || if let Some(a) = auto_opt() {
                a.busy.set(false); match r { Ok(p) => { let g = (ver, p.to_string_lossy().into_owned()); *a.got.borrow_mut() = Some(g.clone()); a.ready.emit(g); } Err(e) => a.failed.emit(cut(&e, 200)) }
            });
        });
    }
    /// Cicha instalacja po zamknięciu Luny (osobny proces czeka chwilę, instaluje i – na życzenie – uruchamia Lunę).
    pub fn install(&self, relaunch: bool) -> bool {
        let got = self.got.borrow().clone(); let Some((_, path)) = got else { return false };
        if side_by_side() || self.launched.get() || !Path::new(&path).exists() { return false; }
        if other_profiles_open() { return false; }   // podmiana plików działającej Luny psuje jej okna – zainstaluje się przy innym zamknięciu
        let run = |on: &str| (if relaunch { on } else { "" }).to_owned(); let arg = if paths().profile.is_empty() { String::new() } else { format!("--luna-profile={}", paths().profile) };
        let ok = match Self::kind() {
            Some("win") => {
                let ps = "Start-Sleep -Seconds 2; Start-Process -FilePath $env:L_SETUP -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/CLOSEAPPLICATIONS' -Wait; if ($env:L_RUN) { if ($env:L_ARG) { Start-Process -FilePath $env:L_RUN -ArgumentList ('\"' + $env:L_ARG + '\"') } else { Start-Process -FilePath $env:L_RUN } }";
                spawn("powershell", &["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", ps], vec![("L_SETUP", path), ("L_RUN", run(&exe_path().to_string_lossy())), ("L_ARG", arg)])
            }
            Some(k) => {
                let app = |p: Option<PathBuf>| p.map(|p| p.to_string_lossy().into_owned()).or_else(|| proba::active().then(|| "LUNA".into()));
                let (script, new, old, target) = match k { "mac" => (MAC_SCRIPT, "L_DMG", "L_APP", app(mac_app_bundle())), "appimage" => (APPIMAGE_SCRIPT, "L_NEW", "L_APP", app(Some(linux_appimage()).filter(|a| !a.is_empty()).map(PathBuf::from))), _ => (TAR_SCRIPT, "L_TGZ", "L_DIR", app(linux_app_folder())) };
                target.is_some_and(|t| spawn("/bin/bash", &["-c", script], vec![("L_PID", std::process::id().to_string()), ("L_RUN", run("1")), ("L_ARG", arg), (new, path), (old, t)]))
            }
            None => false,
        };
        if ok { self.launched.set(true); } ok
    }
    /// Czy Luna działa jeszcze w innym profilu – wtedy aktualizacja czeka (`install` zwraca false).
    pub fn other_profiles_open() -> bool { list_profiles().len() > 1 && other_profiles_open() }
}
/// Osobny proces, który przeżyje zamknięcie Luny. W trybie testów polecenie jest tylko zapisywane.
fn spawn(prog: &str, args: &[&str], env: Vec<(&'static str, String)>) -> bool {
    if proba::active() { proba::RUNS.lock().unwrap_or_else(|e| e.into_inner()).push((prog.into(), args.iter().map(|a| a.to_string()).collect(), env.into_iter().map(|(k, v)| (k.into(), v)).collect())); return true; }
    let mut c = Command::new(prog); c.args(args).envs(env).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000 | 0x0000_0200); }   // CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP
    #[cfg(unix)] { use std::os::unix::process::CommandExt; unsafe { c.pre_exec(|| { libc::setsid(); Ok(()) }); } }
    c.spawn().is_ok()
}
/// Pobiera `name` do folderu aktualizacji i sprawdza go. Zwraca ścieżkę sprawdzonego pliku.
fn download(name: &str, url: &str, sums_url: &str) -> Result<PathBuf, String> {
    let io = |e: std::io::Error| e.to_string(); let dir = download_dir(); fs::create_dir_all(&dir).map_err(io)?;
    for f in fs::read_dir(&dir).into_iter().flatten().flatten() {   // starsze pobrane wersje i porzucone części (świeża może należeć do innego profilu)
        let n = f.file_name().to_string_lossy().into_owned(); if !n.starts_with("Luna-") || n == name { continue; }
        let fresh = n.ends_with(".part") && f.metadata().and_then(|m| m.modified()).is_ok_and(|t| SystemTime::now().duration_since(t).map_or(true, |d| d.as_secs() < 3600)); if !fresh { let _ = fs::remove_file(f.path()); }
    }
    let sums = String::from_utf8_lossy(&net::read(sums_url, None, Duration::from_secs(30), 1 << 20)?).into_owned();
    let want = wanted_sum(&sums, name).ok_or("brak sumy kontrolnej instalatora")?;
    let dest = dir.join(name); let good = || dest.exists() && sha(&dest).is_ok_and(|s| s == want);
    if !good() {   // pobrane wcześniej i poprawne – bez ponownego pobierania
        let tail: String = random::<3>().iter().map(|x| format!("{x:02x}")).collect(); let part = Part_(dir.join(format!("{name}.{}-{tail}.part", std::process::id())));   // każdy profil (proces) pobiera do swojego pliku
        let mut f = fs::File::create(&part.0).map_err(io)?; let (mut total, mut got, mut last) = (0i64, 0i64, -1); let mut end = Err("przerwano".to_owned());
        for p in net::get(url, None, Duration::from_secs(60)) {
            match p {
                Part::Head(n) => total = n, Part::End(r) => { end = r; break; }
                Part::Data(d) => {
                    f.write_all(&d).map_err(io)?; got += d.len() as i64; let pc = if total > 0 { got * 100 / total } else { 0 };
                    if pc != last { last = pc; post(move || if let Some(a) = auto_opt() { a.progress.emit(pc) }); }
                }
            }
        }
        end?; f.sync_all().map_err(io)?; drop(f);
        if sha(&part.0)? != want { return Err("suma kontrolna się nie zgadza – plik odrzucony".into()); }   // suma z pliku na dysku – dokładnie tego, który będzie instalowany
        if let Err(e) = fs::rename(&part.0, &dest) && !good() { return Err(e.to_string()); }   // ten sam plik właśnie zapisał albo instaluje inny profil
    }
    if cfg!(windows) { check_signature(&dest)?; }   // macOS i Linux bez podpisu: wystarcza zgodna suma SHA-256 z tego samego wydania
    Ok(dest)
}
/// Niedokończony plik znika przy każdym wyjściu z błędem.
struct Part_(PathBuf);
impl Drop for Part_ { fn drop(&mut self) { let _ = fs::remove_file(&self.0); } }
/// Podpisany plik musi mieć ważny podpis; niepodpisany (wydania sprzed podpisu SignPath) przechodzi tylko dzięki zgodnej
/// sumie SHA-256 z tego samego wydania (pobranej szyfrowanym połączeniem z GitHuba).
fn check_signature(p: &Path) -> Result<(), String> {
    let status = match proba::opts().and_then(|o| o.signature) {
        Some(s) => s,
        None => {
            let mut c = Command::new("powershell"); c.args(["-NoProfile", "-NonInteractive", "-Command", "(Get-AuthenticodeSignature -LiteralPath $env:L_FILE).Status.ToString()"]).env("L_FILE", p);
            proc::run(proc::no_window(&mut c), Duration::from_secs(60))?.1
        }
    };
    if status == "Valid" || status == "NotSigned" { Ok(()) } else { Err(format!("podpis cyfrowy instalatora jest nieprawidłowy ({status}) – plik odrzucony")) }
}

/// Podmiana Luna.app po zamknięciu Luny: kopia z .dmg obok (Luna.app.new), zamiana nazw, przy błędzie powrót starej.
const MAC_SCRIPT: &str = r#"
for i in $(seq 1 240); do kill -0 "$L_PID" 2>/dev/null || break; sleep 0.5; done
MNT="$(mktemp -d)"
if hdiutil attach "$L_DMG" -nobrowse -readonly -noautoopen -mountpoint "$MNT" -quiet; then
  rm -rf "$L_APP.new" "$L_APP.old"
  if ditto "$MNT/Luna.app" "$L_APP.new"; then
    xattr -dr com.apple.quarantine "$L_APP.new" 2>/dev/null
    if mv "$L_APP" "$L_APP.old"; then
      if mv "$L_APP.new" "$L_APP"; then rm -rf "$L_APP.old"; else mv "$L_APP.old" "$L_APP"; fi
    fi
  fi
  rm -rf "$L_APP.new"
  hdiutil detach "$MNT" -quiet || hdiutil detach "$MNT" -force -quiet
fi
rmdir "$MNT" 2>/dev/null
[ -n "$L_RUN" ] && if [ -n "$L_ARG" ]; then open "$L_APP" --args "$L_ARG"; else open "$L_APP"; fi
"#;
/// Linux, AppImage: kopia obok (.new) i zamiana nazwy – w tym samym folderze, więc podmiana jest atomowa.
const APPIMAGE_SCRIPT: &str = r#"
for i in $(seq 1 240); do kill -0 "$L_PID" 2>/dev/null || break; sleep 0.5; done
if cp "$L_NEW" "$L_APP.new" && chmod +x "$L_APP.new"; then mv -f "$L_APP.new" "$L_APP"; else rm -f "$L_APP.new"; fi
[ -n "$L_RUN" ] && nohup "$L_APP" ${L_ARG:+"$L_ARG"} >/dev/null 2>&1 &
"#;
/// Linux, archiwum .tar.gz (folder Luna/): rozpakowanie obok (.new), zamiana folderów, przy błędzie powrót starego.
const TAR_SCRIPT: &str = r#"
for i in $(seq 1 240); do kill -0 "$L_PID" 2>/dev/null || break; sleep 0.5; done
rm -rf "$L_DIR.new" "$L_DIR.old"
if mkdir "$L_DIR.new" && tar -xzf "$L_TGZ" -C "$L_DIR.new" --strip-components=1 && [ -x "$L_DIR.new/Luna" ]; then
  if mv "$L_DIR" "$L_DIR.old"; then
    if mv "$L_DIR.new" "$L_DIR"; then rm -rf "$L_DIR.old"; else mv "$L_DIR.old" "$L_DIR"; fi
  fi
fi
rm -rf "$L_DIR.new"
[ -n "$L_RUN" ] && nohup "$L_DIR/Luna" ${L_ARG:+"$L_ARG"} >/dev/null 2>&1 &
"#;

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn sumy() {
        let a = "a".repeat(64); let n = "Luna-Windows-Setup.exe";
        assert_eq!(wanted_sum(&format!("{}  inny.exe\n{}  {n}\r\n", "b".repeat(64), "A".repeat(64)), n), Some(a.clone())); assert_eq!(wanted_sum(&format!("{a} *{n}"), n), Some(a));
        for t in ["", "abc  Luna-Windows-Setup.exe", &format!("{}  inny.exe", "b".repeat(64)), &format!("{}g  {n}", "a".repeat(63))] { assert_eq!(wanted_sum(t, n), None, "{t}"); }
    }
    #[test] fn nazwy_plikow() {
        let ok = |k: &str, n: &str| Regex::new(asset_pattern(k).unwrap()).unwrap().is_match(n);
        assert!(ok("win", "Luna-Windows-Setup.exe") && ok("win", "Luna-1.0.21-Windows-Setup.exe") && ok("mac", "Luna-macOS-arm64.dmg") && ok("tar", "Luna-1.2-Linux-x86_64.tar.gz") && ok("appimage", "Luna-Linux-x86_64.AppImage"));
        assert!(!ok("win", "Luna-Windows-Setup.exe.sig") && !ok("win", "../Luna-Windows-Setup.exe") && !ok("win", "Luna-Windows-Setup.exe\n") && !ok("mac", "Luna-Windows-Setup.exe")); assert!(asset_pattern("x").is_none());
    }
    #[test] fn wydania() {
        let r = parse_release(r#"{"tag_name":"v1.2.3","assets":[{"name":"a","browser_download_url":"u"}]}"#).unwrap(); assert_eq!((r.ver.as_str(), r.url.as_str(), r.assets.get("a").s().as_str()), ("1.2.3", txt::RELEASES_URL, "u"));
        assert!(parse_release("[]").is_none() && parse_release("{\"assets\":[1]}").is_none() && parse_release("nie json").is_none()); assert!(parse_release("{}").unwrap().ver.is_empty());
    }
    #[test] fn blokada_wersji_dodatkowej() { assert!(side_by_side() && !AutoInstaller::supported()); }
}
