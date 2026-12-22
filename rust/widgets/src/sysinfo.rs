//! Odczyt systemu: procesor, pamięć, bateria, pamięć procesów, procesy potomne – wprost z API systemu (w Pythonie psutil / ctypes).
use std::{cell::OnceCell, cell::Cell};

/// Procesor %, pamięć %, bateria % (None – brak), ładowanie.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SystemState { pub cpu: Option<f64>, pub ram: Option<f64>, pub bat: Option<f64>, pub plugged: bool }
fn round1(x: f64) -> f64 { format!("{x:.1}").parse().unwrap_or(x) }

thread_local! { static FAKE: Cell<Option<SystemState>> = const { Cell::new(None) }; }
/// Podstawiony odczyt systemu (testy); None – prawdziwy.
#[doc(hidden)] pub fn test_system(s: Option<SystemState>) { FAKE.with(|f| f.set(s)) }
/// Czas procesora: (łącznie, bezczynność).
#[cfg(windows)]
fn cpu_times() -> Option<(u64, u64)> {
    use windows::Win32::{Foundation::FILETIME, System::Threading::GetSystemTimes};
    let mut t = [FILETIME::default(); 3]; let [i, k, u] = &mut t; unsafe { GetSystemTimes(Some(i), Some(k), Some(u)) }.ok()?;
    let v = t.map(|f| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64); Some((v[1] + v[2], v[0]))   // czas jądra zawiera już czas bezczynności
}
#[cfg(windows)]
fn memory() -> Option<f64> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() }; unsafe { GlobalMemoryStatusEx(&mut m) }.ok()?;
    (m.ullTotalPhys > 0).then(|| (m.ullTotalPhys - m.ullAvailPhys.min(m.ullTotalPhys)) as f64 / m.ullTotalPhys as f64 * 100.0)
}
/// (procent baterii albo None, stan zasilacza: 0 – bateria, 1 – sieć, inne – nieznany)
#[cfg(windows)]
fn power() -> Option<(Option<f64>, u8)> {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut p = SYSTEM_POWER_STATUS::default(); unsafe { GetSystemPowerStatus(&mut p) }.ok()?;
    Some(((p.BatteryLifePercent != 255 && p.BatteryFlag & 128 == 0).then_some(p.BatteryLifePercent as f64), p.ACLineStatus))
}
#[cfg(not(windows))]
fn cpu_times() -> Option<(u64, u64)> {
    let s = std::fs::read_to_string("/proc/stat").ok()?; let v: Vec<u64> = s.lines().next()?.split_whitespace().skip(1).take(7).filter_map(|x| x.parse().ok()).collect(); Some((v.iter().sum(), v.get(3)? + v.get(4)?))
}
#[cfg(not(windows))]
fn memory() -> Option<f64> {
    let s = std::fs::read_to_string("/proc/meminfo").ok()?; let g = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(':')?.split_whitespace().next()?.parse::<f64>().ok());
    Some(100.0 * (1.0 - g("MemAvailable")? / g("MemTotal")?))
}
#[cfg(not(windows))]
fn power() -> Option<(Option<f64>, u8)> {
    let mut v: Vec<_> = std::fs::read_dir("/sys/class/power_supply").ok()?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("BAT")).map(|e| e.path()).collect(); v.sort();
    let Some(b) = v.first() else { return Some((None, 1)) }; let r = |n: &str| std::fs::read_to_string(b.join(n)).ok(); Some((Some(r("capacity")?.trim().parse().ok()?), (r("status")?.trim() != "Discharging") as u8))
}
/// Użycie procesora liczone od poprzedniego odczytu (pierwszy odczyt: None), pamięć i bateria.
pub fn read_system() -> SystemState {
    if let Some(s) = FAKE.with(|f| f.get()) { return s; }
    thread_local! { static PREV: Cell<Option<(u64, u64)>> = const { Cell::new(None) }; }
    let now = cpu_times(); let prev = PREV.replace(now.or(PREV.get()));
    let cpu = now.zip(prev).map(|(a, b)| { let (t, i) = (a.0.saturating_sub(b.0), a.1.saturating_sub(b.1)); if t == 0 { 0.0 } else { round1((100.0 * (1.0 - i as f64 / t as f64)).clamp(0.0, 100.0)) } });
    let (bat, ac) = power().unwrap_or((None, 0)); SystemState { cpu, ram: memory().map(round1), bat, plugged: bat.is_some() && ac == 1 }
}
/// (jest bateria, zasilanie z sieci) – jednorazowy odczyt systemowy, bez odpytywania w tle.
pub fn power_status() -> (bool, bool) { match power() { Some((b, ac)) => (b.is_some(), ac != 0), None => (false, true) } }
/// Czy komputer ma baterię (sprawdzane raz).
pub fn has_battery() -> bool { thread_local! { static H: OnceCell<bool> = const { OnceCell::new() }; } H.with(|h| *h.get_or_init(|| power_status().0)) }

/// Pamięć prywatna procesu w bajtach (Windows: PrivateUsage, Linux: VmRSS) albo None.
#[cfg(windows)]
pub fn proc_memory(pid: i64) -> Option<i64> {
    use windows::Win32::{Foundation::CloseHandle, System::{ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX}, Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION}}};
    if pid <= 0 { return None; } let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, u32::try_from(pid).ok()?) }.ok()?;
    let mut c = PROCESS_MEMORY_COUNTERS_EX::default(); let n = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32; c.cb = n;
    let ok = unsafe { K32GetProcessMemoryInfo(h, (&raw mut c).cast(), n) }.as_bool(); let _ = unsafe { CloseHandle(h) }; ok.then_some(c.PrivateUsage as i64)
}
#[cfg(not(windows))]
pub fn proc_memory(pid: i64) -> Option<i64> { let s = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?; s.lines().find_map(|l| Some(l.strip_prefix("VmRSS:")?.split_whitespace().next()?.parse::<i64>().ok()? * 1024)) }

/// Procesy potomne (silnik stron: GPU, sieć, strony) – migawka listy procesów.
#[cfg(windows)]
pub fn child_pids(pid: i64) -> Vec<i64> {
    use windows::Win32::{Foundation::CloseHandle, System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS}};
    let mut out = vec![]; let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else { return out };
    let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() }; let mut ok = unsafe { Process32FirstW(snap, &mut e) }.is_ok();
    while ok { if e.th32ParentProcessID as i64 == pid { out.push(e.th32ProcessID as i64); } ok = unsafe { Process32NextW(snap, &mut e) }.is_ok(); }
    let _ = unsafe { CloseHandle(snap) }; out
}
#[cfg(not(windows))]
pub fn child_pids(pid: i64) -> Vec<i64> {
    std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| { let n: i64 = e.file_name().to_str()?.parse().ok()?; let s = std::fs::read_to_string(e.path().join("stat")).ok()?; (s.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse::<i64>().ok()? == pid).then_some(n) }).collect()
}
