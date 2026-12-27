//! Uruchamianie Luny, profile, jedna Luna na profil, instalacja i domyślna przeglądarka.
use crate::*;
use luna_core::{qt::*, *};
use std::{cell::RefCell, ffi::c_void, fs, io, path::{Path, PathBuf}, process::{Command, Stdio}, rc::Rc, sync::{LazyLock, Mutex, OnceLock}, time::{Duration, Instant}};

unsafe extern "C" { fn lb_write(d: *mut c_void, s: *const u8, n: usize) -> i64; fn lb_start_detached(p: *const u8, pn: usize, a: *const u8, an: usize, c: i32) -> i32; fn lb_desktop(o: *mut u8, cap: usize) -> usize; fn lb_win_id(w: *mut c_void) -> i64; }
/// `int(widget.winId())` (generator pomija tę metodę).
pub fn win_id(w: &QWidget) -> i64 { if !alive(w.0) { return 0; } unsafe { lb_win_id(w.0) } }
/// `QIODevice.write(bytes)` (generator pomija tę metodę).
pub fn io_write(d: &QIODevice, b: &[u8]) -> i64 { if !alive(d.0) { return -1; } unsafe { lb_write(d.0, b.as_ptr(), b.len()) } }
/// `QProcess.startDetached(program, argumenty)`
pub fn start_detached(prog: &str, args: &[String]) -> bool { let a = args.join("\0"); unsafe { lb_start_detached(prog.as_ptr(), prog.len(), a.as_ptr(), a.len(), args.len() as i32) != 0 } }

// --- uruchomienie ---
static ARGV: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect()));
/// `sys.argv` (bez --luna-wait po `wait_for_previous`).
pub fn argv() -> Vec<String> { ARGV.lock().unwrap_or_else(|e| e.into_inner()).clone() }
pub fn has_arg(a: &str) -> bool { argv().iter().any(|x| x == a) }
/// `sys.executable`
pub fn exe_path() -> PathBuf { std::env::current_exe().unwrap_or_else(|_| argv().into_iter().next().unwrap_or_default().into()) }
/// `sys.frozen`: gotowy program, a nie kopia z folderu kompilacji cargo (odpowiednik `python luna.py` ze źródeł).
pub fn frozen() -> bool { static F: OnceLock<bool> = OnceLock::new(); *F.get_or_init(|| !exe_path().ancestors().skip(1).take(12).any(|d| d.join("CACHEDIR.TAG").exists())) }
/// Folder programu.
pub fn app_dir() -> PathBuf { resolve(&exe_path()).parent().map(Path::to_owned).unwrap_or_default() }

/// `version_tuple("v1.0.20")` = [1, 0, 20]; porównuje się jak krotki w Pythonie.
pub fn version_tuple(v: &str) -> Vec<u64> { let r: Vec<u64> = v.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).take(3).map(|x| x.parse().unwrap_or(u64::MAX)).collect(); if r.is_empty() { vec![0] } else { r } }

/// (program, argumenty) do uruchomienia Luny – ten sam profil albo wskazany ("" = główny).
pub fn luna_command(profile: Option<&str>) -> (String, Vec<String>) {
    let prog = std::env::var("APPIMAGE").ok().filter(|x| !x.is_empty() && frozen()).unwrap_or_else(|| exe_path().to_string_lossy().into_owned());   // AppImage: plik, a nie jego tymczasowy montaż
    (prog, luna_args(&argv(), profile))
}
/// Tylko ustawienia programu – link albo polecenie, którym uruchomiono Lunę, nie może otworzyć się drugi raz.
pub fn luna_args(argv: &[String], profile: Option<&str>) -> Vec<String> {
    let mut a: Vec<String> = argv.iter().skip(1).filter(|a| a.starts_with("--") && !a.starts_with("--luna-wait=") && *a != "--luna-new-tab" && *a != "--luna-private").cloned().collect();
    if let Some(p) = profile { a.retain(|x| !x.starts_with("--luna-profile=")); if !p.is_empty() { a.push(format!("--luna-profile={p}")); } }
    a
}
fn wait_arg() -> String { format!("--luna-wait={}", std::process::id()) }
/// Nowy proces Luny i zamknięcie bieżącego. `install_update`: pobrana aktualizacja czeka i sama uruchomi Lunę (`AutoInstaller.install(relaunch=True)`);
/// `quit`: `browser.quit_all()`.
pub fn restart_luna(install_update: impl FnOnce() -> bool, quit: impl FnOnce()) {
    if !install_update() { let (p, mut a) = luna_command(None); a.push(wait_arg()); start_detached(&p, &a); }   // instalacja i jedno uruchomienie, nie dwa naraz
    quit();
}
/// Po instalacji: uruchomienie zainstalowanej Luny, gdy ta się zamknie (`start_installed`).
pub fn start_installed(exe: &Path) -> bool { let mut a = luna_command(None).1; a.push(wait_arg()); start_detached(&exe.to_string_lossy(), &a) }

/// Po przywróceniu kopii nowa Luna czeka, aż poprzednia zamknie się i zwolni profil przeglądarki (maks. 15 s).
pub fn wait_for_previous() {
    let w: Vec<String> = { let mut v = ARGV.lock().unwrap_or_else(|e| e.into_inner()); let w = v.iter().filter(|a| a.starts_with("--luna-wait=")).cloned().collect(); v.retain(|a| !a.starts_with("--luna-wait=")); w };
    for a in w { if let Some(pid) = py_to_int(&V::from(&a["--luna-wait=".len()..])).and_then(|p| u32::try_from(p).ok()) { wait_pid(pid); } }
}
#[cfg(windows)]
fn wait_pid(pid: u32) {
    use windows::Win32::{Foundation::CloseHandle, System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject}};
    unsafe { if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) { WaitForSingleObject(h, 15000); let _ = CloseHandle(h); } }
}
#[cfg(unix)]
fn wait_pid(pid: u32) {   // sygnał 0 tylko sprawdza, czy proces istnieje (na macOS nie ma /proc)
    let end = Instant::now() + Duration::from_secs(15); if pid == 0 { return; }
    while Instant::now() < end { if unsafe { libc::kill(pid as i32, 0) } != 0 && io::Error::last_os_error().raw_os_error() != Some(libc::EPERM) { break; } std::thread::sleep(Duration::from_millis(200)); }
}

// --- profile ---
/// Nazwy i kolory profili (profile.json).
pub fn profile_meta() -> Dict { read_text(&paths().profiles_dir.join("profile.json")).ok().and_then(|t| json_loads(&t)).unwrap_or_default().d() }
/// ["" (główny), "Praca", …] – profile z folderu ~/.luna_profile_uzytkownikow.
pub fn list_profiles() -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(&paths().profiles_dir).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort(); v.insert(0, String::new()); v
}
pub fn profile_color(name: &str) -> String {
    if name.is_empty() { return "#c9c9c9".into(); }
    let c = txt::PROFILE_COLORS().l(); or(profile_meta().get(name).get("color"), c.at((name.chars().map(|x| x as u64).sum::<u64>() % c.len().max(1) as u64) as i64)).s()
}
/// Blokada profilu (`.luna.lock`, wspólna z Luną w Pythonie); zwalnia się razem z tym obiektem.
pub struct ProfileLock(QLockFile);
impl std::ops::Deref for ProfileLock { type Target = QLockFile; fn deref(&self) -> &QLockFile { &self.0 } }
impl Drop for ProfileLock { fn drop(&mut self) { self.0.delete() } }
pub fn profile_lock(name: &str) -> ProfileLock {
    let home = if name.is_empty() { paths().base_home.clone() } else { paths().profiles_dir.join(name) };
    let l = QLockFile::new(&home.join(".luna.lock").to_string_lossy()); l.setStaleLockTime(0); ProfileLock(l)
}
pub fn open_profile(name: &str) -> bool { let (p, a) = luna_command(Some(name)); start_detached(&p, &a) }
/// Czy Luna działa jeszcze w innym profilu (osobny proces, ten sam program).
pub fn other_profiles_open() -> bool { list_profiles().iter().filter(|n| **n != paths().profile).any(|n| !profile_lock(n).tryLock_i(0)) }

// --- jedna Luna na profil: kolejne uruchomienie przekazuje linki działającej ---
/// Linki i pliki przekazane przy uruchomieniu (np. kliknięty link w innym programie, gdy Luna jest domyślna).
pub fn startup_urls(argv: &[String]) -> Vec<String> {
    let mut out = vec![];
    for a in argv.iter().skip(1).filter(|a| !a.is_empty() && !a.starts_with("--")) {
        let l = a.to_lowercase();
        if ["http:", "https:", "ftp:", "file:", "www."].iter().any(|p| l.starts_with(p)) { out.push(a.clone()); }
        else if Path::new(a).exists() { out.push(QUrl::fromLocalFile(&std::path::absolute(a).unwrap_or_else(|_| a.into()).to_string_lossy()).toString()); }
    }
    out
}
pub fn instance_name() -> String {
    let e = |n: &str| std::env::var_os(n).map(|x| x.to_string_lossy().into_owned()).filter(|x| !x.is_empty()); let p = &paths().profile;
    format!("luna-{}", nonword_to_underscore(&format!("{}-{}", e("USERNAME").or_else(|| e("USER")).unwrap_or_else(|| "u".into()), if p.is_empty() { "glowny" } else { p })))
}
/// Polecenie z listy skoków Windows (prawy przycisk na ikonie Luny): nowa karta albo nowe okno prywatne.
pub fn startup_cmd(argv: &[String]) -> &'static str { let h = |x: &str| argv.iter().any(|a| a == x); if h("--luna-new-tab") { "new-tab" } else if h("--luna-private") { "private" } else { "" } }

/// Okno przeglądarki widziane z tego pakietu (implementuje je Browser).
pub trait LunaWindow { fn widget(&self) -> QWidget; fn is_private(&self) -> bool; fn open_url_new_tab(&self, url: &str); fn new_tab(&self); fn new_window(&self, private: bool); }
/// Lista okien: główne pierwsze, najnowsze ostatnie.
pub type Windows = Rc<dyn Fn() -> Vec<Rc<dyn LunaWindow>>>;

/// Wykonuje polecenie z listy skoków w oknie w. Zwraca okno, które ma trafić na wierzch.
pub fn run_instance_cmd(w: Rc<dyn LunaWindow>, cmd: &str, windows: &Windows) -> Rc<dyn LunaWindow> {
    match cmd { "new-tab" => w.new_tab(), "private" => { w.new_window(true); return windows().pop().unwrap_or(w); } _ => {} }
    w
}
/// Luna z tym profilem już działa: przekaż jej linki (albo prośbę o pokazanie okna). true = przekazano.
pub fn forward_to_running(urls: &[String], cmd: &str) -> bool { forward_to(&instance_name(), urls, cmd) }
pub fn forward_to(name: &str, urls: &[String], cmd: &str) -> bool {
    let s = QLocalSocket::new(); s.connectToServer_s(name);
    if !s.waitForConnected_i(1500) { s.deleteLater(); return false; }
    #[cfg(windows)] unsafe { let _ = windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(u32::MAX); }   // działająca Luna może wyjść na wierzch (Windows blokuje to obcym procesom)
    let m = dict! {"urls" => urls.to_vec()}; if !cmd.is_empty() { m.set("cmd", cmd); }
    io_write(&s, json_dumps_ascii(&m.into()).as_bytes()); s.flush(); s.waitForBytesWritten_i(1500); s.disconnectFromServer();
    s.deleteLater(); true
}
/// Treść wiadomości od drugiej Luny → (linki, polecenie).
pub fn parse_message(b: &[u8]) -> (Vec<String>, String) {
    let d = std::str::from_utf8(b).ok().and_then(json_loads).unwrap_or_default();
    (d.get("urls").l().iter().filter_map(|u| u.str().map(str::to_owned)).collect(), or(d.get("cmd"), "").text())
}
/// Kolejne uruchomienia Luny (np. link z innego programu) trafiają do tego procesu: nowa karta z linkiem.
pub fn listen_for_instances(app: &QObject, windows: Windows) -> Option<QLocalServer> { listen_as(&instance_name(), app, windows) }
pub fn listen_as(name: &str, app: &QObject, windows: Windows) -> Option<QLocalServer> {
    let srv = QLocalServer::new_Object(app); QLocalServer::removeServer(name);
    if !srv.listen(name) { srv.deleteLater(); return None; }
    srv.on_newConnection(move || {
        let c = srv.nextPendingConnection(); if c.is_null() { return; }
        let buf = Rc::new(RefCell::new(Vec::<u8>::new())); let b = buf.clone(); let windows = windows.clone();
        c.on_readyRead(move || { let d = c.readAll(); b.borrow_mut().extend(d); });
        c.on_disconnected(move || {
            let d = c.readAll(); buf.borrow_mut().extend(d); c.deleteLater(); let msg = buf.borrow().clone(); let (urls, cmd) = parse_message(&msg);
            let live: Vec<_> = windows().into_iter().filter(|w| alive(w.widget().0)).collect();
            let Some(w) = live.iter().find(|w| w.widget().isVisible() && !w.is_private()).or(live.first()).cloned() else {
                if !urls.is_empty() || !cmd.is_empty() {   // Luna właśnie się zamyka – link otworzy nowy proces
                    let (p, mut a) = luna_command(None); a.push(wait_arg()); a.extend(urls); if !cmd.is_empty() { a.push(format!("--luna-{cmd}")); } start_detached(&p, &a);
                }
                return;
            };
            for u in &urls { w.open_url_new_tab(u); }
            if w.widget().isMinimized() { w.widget().showNormal(); }
            let w = if cmd.is_empty() { w } else { run_instance_cmd(w, &cmd, &windows) };
            w.widget().raise_(); w.widget().activateWindow();
        });
    });
    Some(srv)
}
/// Wynik zajęcia profilu przy starcie.
pub enum Acquired { /** profil jest nasz – trzymaj blokadę do końca programu */ Locked(ProfileLock), /** działająca Luna dostała linki – zakończ program */ Forwarded, /** inna Luna trzyma profil i nie odpowiada */ Busy }
/// Ten sam profil w dwóch procesach zepsułby dane przeglądarki: zajmij go albo przekaż linki działającej Lunie (do 15 s prób).
pub fn acquire_profile(urls: &[String], cmd: &str) -> Acquired {
    let l = profile_lock(&paths().profile); let end = Instant::now() + Duration::from_secs(15);
    while !l.tryLock_i(200) {
        if forward_to_running(urls, cmd) { return Acquired::Forwarded; }
        if Instant::now() >= end { return Acquired::Busy; }   // wcześniej: tamta dopiero się uruchamia albo zamyka – za chwilę odbierze link albo zwolni profil
    }
    Acquired::Locked(l)
}
/// Komunikat dla `Acquired::Busy`.
pub fn show_profile_busy() { let p = &paths().profile; QMessageBox::information(Nil, "Luna", &format!("Profil „{}” jest już otwarty w innym oknie Luny.", if p.is_empty() { "Główny" } else { p })); }

// --- paczki systemowe ---
/// Nazwa rodziny pakietu MSIX, gdy Luna działa jako aplikacja ze Sklepu Microsoft (np. "Luna_abc123"), inaczej "".
/// Taką Lunę podpisał Microsoft, aktualizuje Sklep, a folder programu jest tylko do odczytu.
pub fn msix_family() -> &'static str {
    static F: OnceLock<String> = OnceLock::new();
    F.get_or_init(|| {
        #[cfg(windows)] if frozen() {
            use windows::{Win32::{Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS}, Storage::Packaging::Appx::GetCurrentPackageFamilyName}, core::PWSTR};
            let mut n = 0u32;
            unsafe { if GetCurrentPackageFamilyName(&mut n, None) == ERROR_INSUFFICIENT_BUFFER && n > 0 {
                let mut b = vec![0u16; n as usize]; if GetCurrentPackageFamilyName(&mut n, Some(PWSTR(b.as_mut_ptr()))) == ERROR_SUCCESS { return String::from_utf16_lossy(&b).trim_end_matches('\0').to_owned(); }
            } }
        }
        String::new()
    })
}
#[cfg(unix)]
fn writable(p: &Path) -> bool { use std::os::unix::ffi::OsStrExt; std::ffi::CString::new(p.as_os_str().as_bytes()).is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) == 0 }) }
#[cfg(not(unix))]
fn writable(p: &Path) -> bool { fs::metadata(p).is_ok_and(|m| m.is_dir() || !m.permissions().readonly()) }   // jak os.access na Windows
/// Folder Luna.app uruchomionej Luny (macOS), o ile Luna może go podmienić – czyli nie działa z obrazu .dmg ani
/// z kopii tymczasowej Gatekeepera (App Translocation) i ma prawo zapisu w folderze z aplikacją.
pub fn mac_app_bundle() -> Option<PathBuf> { mac_bundle_of(&resolve(&exe_path())) }
pub(crate) fn mac_bundle_of(exe: &Path) -> Option<PathBuf> {
    let app = exe.ancestors().nth(3)?; let s = app.to_string_lossy();
    (app.extension().is_some_and(|e| e == "app") && !s.contains("/AppTranslocation/") && !s.starts_with("/Volumes/") && app.parent().is_some_and(writable) && writable(app)).then(|| app.to_owned())
}
/// Ścieżka pliku AppImage, z którego działa Luna (zmienna APPIMAGE z AppImage), o ile Luna może go podmienić; inaczej "".
pub fn linux_appimage() -> String {
    let p = std::env::var("APPIMAGE").unwrap_or_default(); let f = Path::new(&p);
    let dir = f.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    if cfg!(target_os = "linux") && !p.is_empty() && f.is_file() && writable(dir) && writable(f) { p } else { String::new() }
}
/// Folder Luny rozpakowanej z .tar.gz (Linux) – z programem i katalogiem bibliotek obok (`_internal`, `lib` albo `libexec`) – o ile Luna może go podmienić.
pub fn linux_app_folder() -> Option<PathBuf> { let d = app_dir(); (frozen() && ["_internal", "lib", "libexec"].iter().any(|x| d.join(x).is_dir()) && writable(&d) && d.parent().is_some_and(writable)).then_some(d) }

// ---------------------------------------------------------------- samoinstalacja (Windows, wersja z pliku .zip)
// Inteligentna kontrola aplikacji (Windows 11) blokuje pobrane instalatory bez podpisu cyfrowego, ale luna.exe z rozpakowanego
// archiwum działa. Dlatego Luna instaluje się sama: kopiuje swój folder do folderu programów użytkownika, dodaje skróty i pozycję
// „Odinstaluj” w ustawieniach Windows (ten sam klucz co instalator, więc nie powstaje druga pozycja). Dane użytkownika (.luna* w
// folderze domowym) nie są ruszane.
pub const EXE_NAME: &str = "Luna.exe";   // Windows nie rozróżnia wielkości liter – to ten sam plik co luna.exe
fn env_or(n: &str) -> Option<String> { std::env::var_os(n).map(|x| x.to_string_lossy().into_owned()).filter(|x| !x.is_empty()) }
pub fn install_dir() -> PathBuf { env_or("LUNA_INSTALL_DIR").map(PathBuf::from).unwrap_or_else(|| env_or("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| paths().base_home.clone()).join("Programs").join("Luna")).components().collect() }
/// Zbudowana Luna na Windows, uruchomiona spoza folderu instalacji (np. z rozpakowanego .zip).
/// Kompilacja próbna (zwykłe `cargo build`) działa OBOK zainstalowanej Luny: nie podmienia jej (ten sam folder, wpis w rejestrze
/// i skróty) ani nie przejmuje roli domyślnej przeglądarki. Wydanie buduje packaging/zbuduj_rust.ps1 – ze zmienną LUNA_WYDANIE.
/// Testy instalacji podają własny folder i klucz (LUNA_INSTALL_DIR + LUNA_INSTALL_REGKEY), więc je przepuszcza.
pub const SIDE_BY_SIDE: bool = option_env!("LUNA_WYDANIE").is_none();
pub fn install_blocked() -> bool { SIDE_BY_SIDE && !cfg!(test) && !(env_or("LUNA_INSTALL_DIR").is_some() && env_or("LUNA_INSTALL_REGKEY").is_some()) }
pub fn can_self_install() -> bool {
    if install_blocked() { return false; }
    cfg!(windows) && frozen() && msix_family().is_empty() && !app_dir().join("unins000.exe").exists()   // instalator: inny folder albo „dla wszystkich użytkowników”
        && !same_path(&app_dir(), &resolve(&install_dir()))
}
fn same_path(a: &Path, b: &Path) -> bool { if cfg!(windows) { a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase() } else { a == b } }
fn shortcut_dirs() -> (PathBuf, PathBuf) {
    if let Some(d) = env_or("LUNA_SHORTCUT_DIR") { return (PathBuf::from(&d), d.into()); }   // testy: skróty w podanym folderze
    let mut b = vec![0u8; 4096]; let n = unsafe { lb_desktop(b.as_mut_ptr(), b.len()) }; b.truncate(n); let desk = String::from_utf8_lossy(&b).into_owned();   // pulpit bywa przeniesiony do OneDrive
    let app = env_or("APPDATA").map(PathBuf::from).unwrap_or_else(|| paths().base_home.clone());
    (["Microsoft", "Windows", "Start Menu", "Programs"].iter().fold(app, |a, x| a.join(x)), if desk.is_empty() { paths().base_home.join("Desktop") } else { desk.into() })
}
#[cfg(windows)]
fn quiet(c: &mut Command) -> &mut Command { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()) }
/// Skrót .lnk przez wbudowany w Windows PowerShell (WScript.Shell).
#[cfg(windows)]
fn make_shortcut(lnk: &Path, target: &Path) -> Result<(), String> {
    let ps = "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:L_LNK);$s.TargetPath=$env:L_TGT;$s.WorkingDirectory=$env:L_DIR;$s.IconLocation=$env:L_TGT+',0';$s.Description='Luna';$s.Save()";
    let mut c = Command::new("powershell"); c.args(["-NoProfile", "-NonInteractive", "-Command", ps]).env("L_LNK", lnk).env("L_TGT", target).env("L_DIR", target.parent().unwrap_or(target));
    let mut p = quiet(&mut c).spawn().map_err(|e| e.to_string())?; let end = Instant::now() + Duration::from_secs(60);
    loop { match p.try_wait() { Ok(Some(_)) => return Ok(()), Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(50)), Err(e) => return Err(e.to_string()), _ => { let _ = p.kill(); return Err("tworzenie skrótu trwało zbyt długo".into()); } } }
}
/// Kopia folderu (istniejące pliki są zastępowane); błędy pojedynczych plików zbierane, reszta kopiowana dalej.
fn copy_tree(src: &Path, dst: &Path, errs: &mut Vec<String>) {
    if let Err(e) = fs::create_dir_all(dst) { errs.push(format!("{}: {e}", dst.display())); return; }
    match fs::read_dir(src) {
        Err(e) => errs.push(format!("{}: {e}", src.display())),
        Ok(r) => for f in r.flatten() { let (a, b) = (f.path(), dst.join(f.file_name())); if a.is_dir() { copy_tree(&a, &b, errs) } else if let Err(e) = fs::copy(&a, &b) { errs.push(format!("{}: {e}", a.display())) } }
    }
}
fn tree_size(d: &Path) -> u64 { fs::read_dir(d).into_iter().flatten().flatten().map(|f| { let p = f.path(); if p.is_dir() { tree_size(&p) } else { fs::metadata(p).map_or(0, |m| m.len()) } }).sum() }
#[cfg(windows)]
fn install_key() -> String { env_or("LUNA_INSTALL_REGKEY").unwrap_or_else(|| txt::INSTALL_KEY.into()) }
/// Kopiuje Lunę do folderu programów, tworzy skróty i wpis odinstalowania. Zwraca ścieżkę do Luna.exe.
#[cfg(windows)]
pub fn self_install(desktop: bool) -> Result<PathBuf, String> { if install_blocked() { return Err("ta wersja Luny działa bez instalowania".into()); } install_from(&app_dir(), desktop) }
#[cfg(windows)]
pub(crate) fn install_from(src: &Path, desktop: bool) -> Result<PathBuf, String> {
    use win::*;
    let dst = install_dir(); let mut errs = vec![]; copy_tree(src, &dst, &mut errs); if !errs.is_empty() { return Err(errs.join("; ")); }
    if !src.join("_internal").exists() { let _ = fs::remove_dir_all(dst.join("_internal")); }   // biblioteki dawnej Luny (w Pythonie) – ok. 300 MB, już niepotrzebne
    let exe = dst.join(EXE_NAME); let (start, desk) = shortcut_dirs(); fs::create_dir_all(&start).map_err(|e| e.to_string())?;
    make_shortcut(&start.join("Luna.lnk"), &exe)?; if desktop { make_shortcut(&desk.join("Luna.lnk"), &exe)?; }
    let (e, size) = (exe.to_string_lossy(), tree_size(&dst) / 1024);
    let k = Key::create(HKEY_CURRENT_USER, &install_key())?;
    for (n, v) in [("DisplayName", "Luna"), ("DisplayVersion", txt::VERSION), ("Publisher", "Kasper Stęclik"), ("DisplayIcon", &format!("{e},0")), ("InstallLocation", &dst.to_string_lossy()), ("UninstallString", &format!("\"{e}\" --luna-uninstall")),
        ("URLInfoAbout", "https://z4k0lzakol.github.io/Luna/"), ("HelpLink", "https://github.com/z4k0lzakol/Luna/issues")] { k.set_sz(n, v)?; }
    for (n, v) in [("NoModify", 1), ("NoRepair", 1), ("EstimatedSize", size as u32)] { k.set_dword(n, v)?; }
    // rozpakowana Luna była już domyślną przeglądarką: linki mają otwierać zainstalowaną, a nie folder do usunięcia
    if env_or("LUNA_INSTALL_REGKEY").is_none() && Key::open(HKEY_CURRENT_USER, &format!(r"Software\Classes\{}\shell\open\command", txt::PROGID), windows::Win32::System::Registry::KEY_READ).is_ok() { register_default_browser(Some(&exe)); }
    Ok(exe)
}
#[cfg(not(windows))]
pub fn self_install(_desktop: bool) -> Result<PathBuf, String> { Err("samodzielna instalacja działa tylko w Windows".into()) }

/// luna.exe --luna-uninstall (z ustawień Windows): pytanie, potem usunięcie skrótów, wpisu i folderu programu.
/// Dane użytkownika zostają. Folder znika po zamknięciu Luny (działający plik nie może usunąć sam siebie).
pub fn self_uninstall(ask: bool) -> bool {
    if install_blocked() { return false; }
    if ask && QMessageBox::question(Nil, "Odinstaluj Lunę", "Usunąć Lunę z tego komputera?\n\nTwoje dane (karty, zakładki, hasła) zostaną w folderze użytkownika – po ponownej instalacji wrócą.") != QMessageBoxE::StandardButton::Yes { return false; }
    let (start, desk) = shortcut_dirs(); for d in [start, desk] { let _ = fs::remove_file(d.join("Luna.lnk")); }
    #[cfg(windows)] {
        unregister_default_browser(); let _ = win::delete_key(win::HKEY_CURRENT_USER, &install_key());
        // folder usuwamy tylko wtedy, gdy to zainstalowana Luna – nie np. rozpakowany .zip w Pobranych
        let d = app_dir(); if frozen() && same_path(&d, &resolve(&install_dir())) { remove_dir_later(&d); }
    }
    true
}
#[cfg(windows)]
pub(crate) fn remove_dir_later(d: &Path) {
    use std::os::windows::process::CommandExt;   // jeden napis, nie lista: cmd nie rozumie cudzysłowów \"
    let mut c = Command::new("cmd"); c.raw_arg(format!("/c ping 127.0.0.1 -n 4 >nul & rmdir /s /q \"{}\"", d.display())); if let Some(p) = d.parent() { c.current_dir(p); } let _ = quiet(&mut c).spawn();
}
/// `--luna-self-install` i `--luna-uninstall` (bez okna przeglądarki). Some(kod) – zakończ program z tym kodem. Wołać po `app_new`.
pub fn run_install_args() -> Option<i32> {
    if has_arg("--luna-self-install") { return Some(match self_install(!has_arg("--no-desktop")) { Ok(e) => { out(&format!("LUNA INSTALLED {}", e.display())); 0 } Err(e) => { out(&format!("LUNA INSTALL FAILED {e}")); 1 } }); }
    if has_arg("--luna-uninstall") { self_uninstall(!has_arg("--quiet")); return Some(0); }
    None
}
fn out(s: &str) { use io::Write; let mut o = io::stdout(); let _ = writeln!(o, "{s}"); let _ = o.flush(); }   // program okienkowy może nie mieć wyjścia

// --- Luna jako domyślna przeglądarka (Windows) ---
/// Wpisy rejestru (HKCU): klucz, nazwa, wartość.
pub fn browser_entries(exe: &Path) -> Vec<(String, String, String)> {
    let e = exe.to_string_lossy(); let (cmd, bare, icon) = (format!("\"{e}\" \"%1\""), format!("\"{e}\""), format!("\"{e}\",0"));
    let cls = format!(r"Software\Classes\{}", txt::PROGID); let b = txt::BROWSER_KEY; let cap = format!(r"{b}\Capabilities");
    let mut v: Vec<(String, &str, &str)> = vec![(cls.clone(), "", "Luna HTML"), (cls.clone(), "URL Protocol", ""), (format!(r"{cls}\Application"), "ApplicationName", "Luna"), (format!(r"{cls}\Application"), "ApplicationIcon", &icon),
        (format!(r"{cls}\DefaultIcon"), "", &icon), (format!(r"{cls}\shell\open\command"), "", &cmd), (b.into(), "", "Luna"), (cap.clone(), "ApplicationName", "Luna"), (cap.clone(), "ApplicationIcon", &icon),
        (cap.clone(), "ApplicationDescription", "Lekka, ciemna przeglądarka – przejrzysta jak gwieździste niebo.")];
    for s in ["http", "https"] { v.push((format!(r"{cap}\URLAssociations"), s, txt::PROGID)); }
    for x in [".html", ".htm", ".xhtml", ".pdf", ".svg"] { v.push((format!(r"{cap}\FileAssociations"), x, txt::PROGID)); }
    v.extend([(format!(r"{cap}\StartMenu"), "StartMenuInternet", "Luna"), (format!(r"{b}\DefaultIcon"), "", &*icon), (format!(r"{b}\shell\open\command"), "", &bare), (r"Software\RegisteredApplications".into(), "Luna", &cap)]);
    v.into_iter().map(|(a, b, c)| (a, b.into(), c.into())).collect()
}
/// Rejestruje Lunę w Windows jako przeglądarkę (HKCU, bez uprawnień administratora): skojarzenia http/https
/// i plików .html/.htm/.pdf. Wybór domyślnej przeglądarki zostaje po stronie użytkownika (Ustawienia Windows).
pub fn register_default_browser(exe: Option<&Path>) -> bool {
    if install_blocked() { return false; }
    if !cfg!(windows) { return false; }
    if !msix_family().is_empty() { return true; }   // Luna ze Sklepu: skojarzenia http/https i plików deklaruje manifest pakietu
    #[cfg(windows)] {
        for (p, n, v) in browser_entries(exe.unwrap_or(&exe_path())) { if win::Key::create(win::HKEY_CURRENT_USER, &p).and_then(|k| k.set_sz(&n, &v)).is_err() { return false; } }
        if !cfg!(test) { unsafe { windows::Win32::UI::Shell::SHChangeNotify(windows::Win32::UI::Shell::SHCNE_ASSOCCHANGED, windows::Win32::UI::Shell::SHCNF_IDLIST, None, None); } }   // Explorer odświeża skojarzenia
    }
    let _ = exe; true
}
pub fn unregister_default_browser() {
    if install_blocked() { return; }
    #[cfg(windows)] {
        use win::*;
        drop_tree(HKEY_CURRENT_USER, &format!(r"Software\Classes\{}", txt::PROGID)); drop_tree(HKEY_CURRENT_USER, txt::BROWSER_KEY);
        if let Ok(k) = Key::open(HKEY_CURRENT_USER, r"Software\RegisteredApplications", windows::Win32::System::Registry::KEY_SET_VALUE) { let _ = k.delete_value("Luna"); }
    }
}
/// Czy na komputerze jest program obsługujący adresy `schemat://` (np. aplikacja Discord).
pub fn has_app(scheme: &str) -> bool { #[cfg(windows)] { win::get_sz(win::HKEY_CLASSES_ROOT, scheme, "URL Protocol").is_some() } #[cfg(not(windows))] { let _ = scheme; false } }
/// Otwiera adres poza Luną: w domyślnej przeglądarce, a gdy jest nią Luna – w Edge (Windows).
pub fn open_outside(url: &str) { let u = if cfg!(windows) && is_default_browser() { format!("microsoft-edge:{url}") } else { url.to_owned() }; QDesktopServices::openUrl(&QUrl::new_s(&u)); }
pub fn is_default_browser() -> bool {
    #[cfg(windows)] {
        use win::*;
        let Some(prog) = get_sz(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice", "ProgId") else { return false };
        let fam = msix_family(); if fam.is_empty() { return prog == txt::PROGID; }
        // Luna ze Sklepu: ProgId nadaje Windows (AppX…), a jego AppUserModelID wskazuje pakiet
        get_sz(HKEY_CLASSES_ROOT, &format!(r"{prog}\Application"), "AppUserModelID").is_some_and(|a| a.to_lowercase().starts_with(&format!("{}!", fam.to_lowercase())))
    }
    #[cfg(not(windows))] false
}
/// Rejestracja + otwarcie właściwej strony Ustawień Windows (Windows 10/11 nie pozwala programom zmienić tego samemu).
pub fn make_default_browser() -> bool {
    if install_blocked() { return false; }
    let ok = register_default_browser(None); let fam = msix_family();
    QDesktopServices::openUrl(&QUrl::new_s(&if fam.is_empty() { "ms-settings:defaultapps?registeredAppUser=Luna".into() } else { format!("ms-settings:defaultapps?registeredAUMID={fam}!{}", txt::MSIX_APP_ID) }));
    ok
}
/// Nazwa systemu tak jak na liście w formularzu zgłoszenia błędu na GitHubie.
pub fn os_label() -> &'static str {
    #[cfg(windows)] {
        #[repr(C)] struct Ver { size: u32, major: u32, minor: u32, build: u32, platform: u32, csd: [u16; 128] }
        #[link(name = "ntdll")] unsafe extern "system" { fn RtlGetVersion(v: *mut Ver) -> i32; }
        let mut v = Ver { size: size_of::<Ver>() as u32, major: 0, minor: 0, build: 0, platform: 0, csd: [0; 128] };
        if unsafe { RtlGetVersion(&mut v) } == 0 && v.build < 22000 { "Windows 10" } else { "Windows 11" }
    }
    #[cfg(target_os = "macos")] { "macOS" }
    #[cfg(not(any(windows, target_os = "macos")))] { "Linux" }
}
/// Koniec programu po `QApplication::exec()`; zawsze zamiast zwykłego powrotu z `main`. Zwykły powrót potrafi zawiesić proces na stałe:
/// Windows zabija wątek sieci Qt, a biblioteka Qt przy zwalnianiu na niego czeka. Wcześniej zapisz dane i usuń profile przeglądarki.
pub fn exit_process(code: i32) -> ! {
    use io::Write; let _ = io::stdout().flush(); let _ = io::stderr().flush();
    #[cfg(windows)] unsafe { let _ = windows::Win32::System::Threading::TerminateProcess(windows::Win32::System::Threading::GetCurrentProcess(), code as u32); }
    #[cfg(unix)] unsafe { libc::_exit(code); }
    #[allow(unreachable_code)] std::process::exit(code)
}
