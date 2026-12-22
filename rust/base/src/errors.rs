//! Dziennik błędów ~/.luna_bledy.log i zapis awarii procesu ~/.luna_awaria.log. Zostają na tym komputerze – Luna nigdzie ich nie wysyła.
use crate::*;
use luna_core::qt::*;
use std::{fs, io::Write, path::PathBuf, sync::Mutex, time::SystemTime};

pub fn error_log() -> PathBuf { data_file(".luna_bledy.log") }
/// Zapis awarii samego procesu – przenoszony do `error_log()`.
pub fn crash_log() -> PathBuf { data_file(".luna_awaria.log") }
static PREV_FATAL: Mutex<Vec<(SystemTime, String)>> = Mutex::new(vec![]);   // (czas, treść) awarii z poprzedniego uruchomienia

/// Wpis w dzienniku błędów (max ok. 256 KB, starsze wpisy obcinane). Można wołać z każdego wątku.
pub fn log_error(text: &str) { log_error_at(text, SystemTime::now()) }
pub fn log_error_at(text: &str, when: SystemTime) {
    static L: Mutex<()> = Mutex::new(()); let _g = L.lock().unwrap_or_else(|e| e.into_inner());
    let all = read_text_lossy(&error_log()).unwrap_or_default() + &format!("--- {} · Luna {}\n{}\n\n", local_stamp(when), txt::VERSION, rstrip(text));
    let _ = write_text(&error_log(), last_chars(&all, 256 * 1024));
}
pub fn open_error_log() {
    if error_log().exists() { QDesktopServices::openUrl(&QUrl::fromLocalFile(&error_log().to_string_lossy())); }
    else { QMessageBox::information(Nil, "Dziennik błędów", "Dziennik błędów jest pusty – Luna nie zapisała żadnego błędu."); }
}
/// Nieobsłużony błąd (panika) w wywołaniu zwrotnym Qt albo w wątku w tle nie zamyka Luny: trafia do dziennika i na stderr.
pub fn install_error_guard() {
    std::panic::set_hook(Box::new(|i| {
        let text = format!("{i}\nwątek: {}\n{}", std::thread::current().name().unwrap_or("?"), std::backtrace::Backtrace::force_capture());
        let _ = writeln!(std::io::stderr(), "{text}"); log_error(&text);
    }));
}
/// Awaria całego procesu (błąd w kodzie natywnym): stos trafia do ~/.luna_awaria.log. Po kolejnym starcie, jeśli Luna nie zamknęła się
/// poprawnie, zapis trafia do dziennika błędów. Wołać po zajęciu profilu (drugi proces nie może wyczyścić pliku działającej Luny).
pub fn install_crash_log() {
    let p = crash_log(); let _ = fs::create_dir_all(&paths().home);
    if let Ok(m) = fs::metadata(&p) && m.len() > 0 && let Ok(t) = read_text_lossy(&p) {
        PREV_FATAL.lock().unwrap_or_else(|e| e.into_inner()).push((m.modified().unwrap_or_else(|_| SystemTime::now()), last_chars(&t, 64 * 1024).to_owned()));
    }
    if let Ok(f) = fs::File::create(&p) { fatal::arm(f); }
}
/// Poprzednie uruchomienie skończyło się awarią: jej zapis (jeśli jest) → dziennik błędów.
pub fn record_previous_crash() {
    let v = std::mem::take(&mut *PREV_FATAL.lock().unwrap_or_else(|e| e.into_inner()));
    for (when, text) in v { log_error_at(&format!("Luna zakończyła się awarią:\n{text}"), when); }
}

// Odpowiednik faulthandler: zapis wprost do otwartego pliku, bez przydziału pamięci.
struct Buf { b: [u8; 1024], n: usize }
impl std::fmt::Write for Buf { fn write_str(&mut self, s: &str) -> std::fmt::Result { let k = s.len().min(self.b.len() - self.n); self.b[self.n..self.n + k].copy_from_slice(&s.as_bytes()[..k]); self.n += k; Ok(()) } }

#[cfg(windows)]
mod fatal {
    use super::Buf;
    use std::{fmt::Write, os::windows::io::IntoRawHandle, sync::atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed}};
    use windows::{Win32::{Foundation::{HANDLE, HMODULE, MAX_PATH}, Storage::FileSystem::WriteFile, System::{Diagnostics::Debug::{AddVectoredExceptionHandler, EXCEPTION_POINTERS, RtlCaptureStackBackTrace}, LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW, GetModuleHandleExW}, Threading::GetCurrentThreadId}}, core::PCWSTR};
    static FILE: AtomicIsize = AtomicIsize::new(0);
    static COUNT: AtomicU32 = AtomicU32::new(0);
    fn put(b: &Buf) { unsafe { let _ = WriteFile(HANDLE(FILE.load(Relaxed) as *mut _), Some(&b.b[..b.n]), None, None); } }
    fn line(a: std::fmt::Arguments) { let mut b = Buf { b: [0; 1024], n: 0 }; let _ = b.write_fmt(a); put(&b); }
    fn stack(what: std::fmt::Arguments, at: usize) {
        if COUNT.fetch_add(1, Relaxed) >= 100 { return; }   // wyjątki obsłużone przez biblioteki też tu trafiają – plik nie może rosnąć bez końca
        line(what);
        line(format_args!("Current thread {:#x} (most recent call first):\r\n", unsafe { GetCurrentThreadId() }));
        let mut f = [std::ptr::null_mut(); 48]; let n = unsafe { RtlCaptureStackBackTrace(0, &mut f, None) } as usize;
        for a in std::iter::once(at).chain(f[..n].iter().map(|x| *x as usize)).filter(|a| *a != 0) {
            let mut m = HMODULE::default(); let mut w = [0u16; MAX_PATH as usize]; let mut b = Buf { b: [0; 1024], n: 0 };
            let k = unsafe { if GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, PCWSTR(a as *const u16), &mut m).is_ok() { GetModuleFileNameW(Some(m), &mut w) as usize } else { 0 } };
            let _ = b.write_str("  File \"");
            let s = w[..k].iter().rposition(|c| *c == b'\\' as u16).map_or(0, |i| i + 1);
            for c in char::decode_utf16(w[s..k].iter().copied()) { let _ = b.write_char(c.unwrap_or('?')); }
            let _ = write!(b, "\" +{:#x}\r\n", a.wrapping_sub(m.0 as usize)); put(&b);
        }
        line(format_args!("\r\n"));
    }
    unsafe extern "system" fn handler(p: *mut EXCEPTION_POINTERS) -> i32 {
        let (code, at) = unsafe { let r = &*(*p).ExceptionRecord; (r.ExceptionCode.0 as u32, r.ExceptionAddress as usize) };
        if code & 0x8000_0000 == 0 || code == 0xE06D_7363 || code == 0xE043_4352 { return 0; }   // zwykłe wyjątki C++ i .NET to nie awaria
        let name = match code { 0xC000_0005 => "access violation", 0xC000_008E => "float divide by zero", 0xC000_0091 => "float overflow", 0xC000_0094 => "int divide by zero", 0xC000_0095 => "integer overflow", 0xC000_0006 => "page error", 0xC000_00FD => "stack overflow", _ => "" };
        if name.is_empty() { stack(format_args!("Windows fatal exception: code {code:#010x}\r\n\r\n"), at) } else { stack(format_args!("Windows fatal exception: {name}\r\n\r\n"), at) }
        0
    }
    unsafe extern "C" { fn signal(s: i32, f: usize) -> usize; fn raise(s: i32) -> i32; }
    extern "C" fn aborted(s: i32) { stack(format_args!("Fatal error: Aborted\r\n\r\n"), 0); unsafe { signal(s, 0); raise(s); } }
    pub fn arm(f: std::fs::File) {   // plik zostaje otwarty przez cały czas działania
        let first = FILE.swap(f.into_raw_handle() as isize, Relaxed) == 0;
        if first { unsafe { AddVectoredExceptionHandler(1, Some(handler)); signal(22, aborted as *const () as usize); } }
    }
}
#[cfg(unix)]
mod fatal {
    use super::Buf;
    use std::{fmt::Write, os::fd::IntoRawFd, sync::atomic::{AtomicI32, Ordering::Relaxed}};
    static FILE: AtomicI32 = AtomicI32::new(-1);
    #[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
    unsafe extern "C" { fn backtrace(b: *mut *mut libc::c_void, n: i32) -> i32; fn backtrace_symbols_fd(b: *const *mut libc::c_void, n: i32, fd: i32); }
    extern "C" fn handler(s: i32) {
        let fd = FILE.load(Relaxed); let name = match s { libc::SIGSEGV => "Segmentation fault", libc::SIGFPE => "Floating-point exception", libc::SIGABRT => "Aborted", libc::SIGBUS => "Bus error", _ => "Illegal instruction" };
        let mut b = Buf { b: [0; 1024], n: 0 }; let _ = write!(b, "Fatal error: {name}\n\nCurrent thread (most recent call first):\n");
        unsafe {
            libc::write(fd, b.b.as_ptr().cast(), b.n);
            #[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))] { let mut f = [std::ptr::null_mut(); 64]; let n = backtrace(f.as_mut_ptr(), 64); backtrace_symbols_fd(f.as_ptr(), n, fd); }
            libc::signal(s, libc::SIG_DFL); libc::raise(s);
        }
    }
    pub fn arm(f: std::fs::File) {
        FILE.store(f.into_raw_fd(), Relaxed);
        #[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))] unsafe { let mut f = [std::ptr::null_mut(); 1]; backtrace(f.as_mut_ptr(), 1); }   // wczytuje bibliotekę stosu zawczasu
        for s in [libc::SIGSEGV, libc::SIGFPE, libc::SIGABRT, libc::SIGBUS, libc::SIGILL] { unsafe {
            let mut a: libc::sigaction = std::mem::zeroed(); a.sa_sigaction = handler as *const () as usize; a.sa_flags = libc::SA_NODEFER | libc::SA_ONSTACK; libc::sigemptyset(&mut a.sa_mask); libc::sigaction(s, &a, std::ptr::null_mut());
        } }
    }
}
