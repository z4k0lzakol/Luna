//! Drobne wspólne klocki: okienka systemowe, układy, schowek na hasła, odczyt procesów i baterii.
use crate::hooks::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use std::cell::OnceCell;
use unicode_normalization::{UnicodeNormalization, char::canonical_combining_class};
use Qt::AlignmentFlag as Al;

unsafe extern "C" {
    fn d_get_text(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize, _: i32) -> P;
    fn d_file(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize, _: i32) -> P;
    fn d_hide_text(_: P, _: i32);
    fn d_selected(_: P, _: *mut P, _: usize) -> usize;
}
fn text(parent: &QWidget, title: &str, label: &str, text: &str, hidden: bool) -> Option<String> {
    let p = unsafe { d_get_text(parent.0, title.as_ptr(), title.len(), label.as_ptr(), label.len(), text.as_ptr(), text.len(), hidden as i32) }; if p.is_null() { None } else { Some(take_str(p)) }
}
/// `QInputDialog.getText(parent, tytuł, etykieta, text=…)`; None – anulowano.
pub(crate) fn get_text(parent: &QWidget, title: &str, label: &str, t: &str) -> Option<String> { text(parent, title, label, t, false) }
/// To samo z ukrytymi znakami (hasło).
pub(crate) fn get_password(parent: &QWidget, title: &str, label: &str) -> Option<String> { text(parent, title, label, "", true) }
fn file(parent: &QWidget, title: &str, path: &str, filter: &str, save: bool) -> Option<String> {
    let s = take_str(unsafe { d_file(parent.0, title.as_ptr(), title.len(), path.as_ptr(), path.len(), filter.as_ptr(), filter.len(), save as i32) }); (!s.is_empty()).then_some(s)
}
pub(crate) fn save_file(parent: &QWidget, title: &str, path: &str, filter: &str) -> Option<String> { file(parent, title, path, filter, true) }
pub(crate) fn open_file(parent: &QWidget, title: &str, dir: &str, filter: &str) -> Option<String> { file(parent, title, dir, filter, false) }
/// `QMessageBox.question(…) == Yes`
pub(crate) fn question(parent: &QWidget, title: &str, text: &str) -> bool { QMessageBox::question(parent, title, text) == QMessageBoxE::StandardButton::Yes }
/// Opis błędu pliku jak `str(OSError)` w Pythonie: „[Errno 13] Permission denied: 'ścieżka'”.
pub(crate) fn os_error(e: &std::io::Error, path: &str) -> String {
    use std::io::ErrorKind::*;
    let t = match e.kind() { NotFound => "[Errno 2] No such file or directory", PermissionDenied | IsADirectory => "[Errno 13] Permission denied", StorageFull => "[Errno 28] No space left on device", _ => return luna_secure::util::os_text(e) };
    format!("{t}: '{}'", if cfg!(windows) { path.replace('\\', "\\\\") } else { path.into() })
}
/// Nazwa pliku ze ścieżki.
pub(crate) fn file_name(p: &str) -> String { std::path::Path::new(p).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() }

/// Zakrywa albo odsłania znaki w polu (`setEchoMode(Password / Normal)`).
pub(crate) fn hide_text(e: &QLineEdit, on: bool) { if alive(e.0) { unsafe { d_hide_text(e.0, on as i32) } } }
/// `selectedItems()` w kolejności zaznaczania.
pub(crate) fn selected_items(l: &QListWidget) -> Vec<QListWidgetItem> {
    if !alive(l.0) { return vec![]; } let mut v = vec![std::ptr::null_mut(); l.count().max(0) as usize]; let n = unsafe { d_selected(l.0, v.as_mut_ptr(), v.len()) }; v.truncate(n); v.into_iter().map(QListWidgetItem).collect()
}
pub(crate) fn user_data(i: &QListWidgetItem) -> V { if i.is_null() { V::Null } else { V::from(i.data(Qt::ItemDataRole::UserRole)) } }
/// Lista w stylu ustawień (`wlist`) o ograniczonej wysokości.
pub(crate) fn wlist(max_h: i64) -> QListWidget { let l = QListWidget::new(); l.setObjectName(b"wlist"); if max_h > 0 { l.setMaximumHeight(max_h); } l.viewport().setAutoFillBackground(false); l }
pub(crate) fn add_items(l: &QListWidget, v: &V) { for s in v.l().strs() { l.addItem_s(&s); } }
/// Usuwa zaznaczony wiersz.
pub(crate) fn take_current(l: &QListWidget) { let it = l.takeItem(l.currentRow()); if !it.is_null() { it.delete(); } }

pub(crate) fn hbox(spacing: i64) -> QHBoxLayout { let h = QHBoxLayout::new(); h.setSpacing(spacing); h }
pub(crate) fn push(text: &str, f: impl Fn() + 'static) -> QPushButton { let b = QPushButton::new_s(text); b.on_clicked(move |_| f()); b }
pub(crate) fn main_btn(b: QPushButton) -> QPushButton { b.setObjectName(b"primary"); b }
pub(crate) fn glass_in(placeholder: &str) -> QLineEdit { let e = QLineEdit::new(); e.setObjectName(b"glassin"); e.setPlaceholderText(placeholder); e }
/// `l.addWidget(w, 0, AlignLeft)`
pub(crate) fn add_left(l: &QVBoxLayout, w: impl Ptr<QWidget>) { l.addWidget_Widget_i_AlignmentFlag(w, 0, Al::AlignLeft) }
/// Rząd zwykłych przycisków z rozpórką po prawej.
pub(crate) fn button_row(l: &QVBoxLayout, items: Vec<(&str, Box<dyn Fn()>)>) { let row = hbox(8); for (t, f) in items { row.addWidget(push(t, f)); } row.addStretch(); l.addLayout(row); }
/// Treść formularza (pola dokłada `field_row`).
pub(crate) fn form() -> (QWidget, QVBoxLayout) { let w = QWidget::new(); w.setObjectName(b"clear"); let v = QVBoxLayout::new_Widget(w); v.setSpacing(0); (w, v) }
pub(crate) fn centered(w: QLabel) -> QLabel { w.setAlignment(Al::AlignCenter); w }
/// Okrągła ikona karty wyboru (`tileicon`).
pub(crate) fn tile_icon(kind: &str, size: i64, icon: i64) -> QLabel { let t = centered(QLabel::new()); t.setObjectName(b"tileicon"); t.setFixedSize_i_i(size, size); t.setPixmap(&glyph_c(kind, "#ececec").pixmap_i_i(icon, icon)); t }
/// Kropki postępu (kreator i przewodnik).
pub(crate) fn dots(n: usize, cur: usize, on: &str, off: &str, px: i64, gap: &str) -> String { (0..n).map(|k| format!("<span style='color:{}; font-size:{px}px'>●</span>{gap}", if k == cur { on } else { off })).collect() }

/// `f"{n:,}".replace(",", " ")`
pub(crate) fn thousands(n: i64) -> String {
    let s = n.unsigned_abs().to_string(); let mut o = String::from(if n < 0 { "-" } else { "" });
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push(' '); } o.push(c); } o
}
/// Do wyszukiwania: małe litery bez polskich znaków („Tłumacz” ~ „tlumacz”).
pub(crate) fn fold(s: &str) -> String { s.to_lowercase().replace('ł', "l").nfkd().filter(|c| canonical_combining_class(*c) == 0).collect() }
/// Adres bez protokołu i końcowych ukośników.
pub(crate) fn short_url(u: &str) -> String { u.split_once("://").map_or(u, |x| x.1).trim_end_matches('/').to_owned() }
/// `tab_icon`: favicon (albo ciemny kwadracik) + kropka kontenera; uśpiona karta – przygaszona.
pub(crate) fn tab_icon(icon: Option<&QIcon>, color: Option<&str>, asleep: bool) -> QIcon {
    let pm = clear_pixmap(32, 32); let p = Pt::aa(&pm); if asleep { p.setOpacity(0.4); }
    match icon.filter(|i| !i.isNull()) { Some(i) => p.drawPixmap_i_i_Pixmap(2, 2, &i.pixmap_i_i(28, 28)), None => p.drawPixmap_i_i_Pixmap(2, 2, &luna_ui::site_logo_px(28)) }
    p.setOpacity(1.0); if let Some(c) = color { p.setPen_Pen(&pen(&col("#111111"), 2.0)); p.brush(c); p.drawEllipse_i_i_i_i(19, 19, 12, 12); }
    drop(p); QIcon::new_Pixmap(&pm)
}
/// Kursor „czekaj” na czas życia obiektu.
pub(crate) struct Wait;
impl Wait { pub fn new() -> Wait { QGuiApplication::setOverrideCursor(&cursor(Qt::CursorShape::WaitCursor)); Wait } }
impl Drop for Wait { fn drop(&mut self) { QGuiApplication::restoreOverrideCursor(); } }

#[cfg(windows)]
fn battery() -> bool {
    let mut s = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
    unsafe { windows::Win32::System::Power::GetSystemPowerStatus(&mut s) }.is_ok() && s.BatteryLifePercent != 255 && s.BatteryFlag & 128 == 0
}
#[cfg(not(windows))]
fn battery() -> bool { std::fs::read_dir("/sys/class/power_supply").into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().starts_with("BAT")) }
/// Czy komputer ma baterię (sprawdzane raz).
pub(crate) fn has_battery() -> bool {
    thread_local! { static H: OnceCell<bool> = const { OnceCell::new() }; }
    dialog_hooks(|h| h.test.battery.get()).unwrap_or_else(|| H.with(|h| *h.get_or_init(battery)))
}
/// Pamięć prywatna procesu w bajtach (Windows: PrivateUsage, Linux: VmRSS) albo None.
pub(crate) fn proc_memory(pid: i64) -> Option<i64> { match hook!(test.memory) { Some(f) => f(pid), None => memory(pid) } }
/// Procesy potomne (silnik stron: GPU, sieć, strony).
pub(crate) fn child_pids(pid: i64) -> Vec<i64> { match hook!(test.children) { Some(f) => f(pid), None => children(pid) } }
#[cfg(windows)]
fn memory(pid: i64) -> Option<i64> {
    use windows::Win32::{Foundation::CloseHandle, System::{ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX}, Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION}}};
    if pid <= 0 { return None; } let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, u32::try_from(pid).ok()?) }.ok()?;
    let mut c = PROCESS_MEMORY_COUNTERS_EX::default(); let n = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32; c.cb = n;
    let ok = unsafe { K32GetProcessMemoryInfo(h, (&raw mut c).cast(), n) }.as_bool(); let _ = unsafe { CloseHandle(h) }; ok.then_some(c.PrivateUsage as i64)
}
#[cfg(windows)]
fn children(pid: i64) -> Vec<i64> {
    use windows::Win32::{Foundation::CloseHandle, System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS}};
    let mut out = vec![]; let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else { return out };
    let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() }; let mut ok = unsafe { Process32FirstW(snap, &mut e) }.is_ok();
    while ok { if e.th32ParentProcessID as i64 == pid { out.push(e.th32ProcessID as i64); } ok = unsafe { Process32NextW(snap, &mut e) }.is_ok(); }
    let _ = unsafe { CloseHandle(snap) }; out
}
#[cfg(not(windows))]
fn memory(pid: i64) -> Option<i64> { let s = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?; s.lines().find_map(|l| Some(l.strip_prefix("VmRSS:")?.split_whitespace().next()?.parse::<i64>().ok()? * 1024)) }
#[cfg(not(windows))]
fn children(pid: i64) -> Vec<i64> {
    std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| { let n: i64 = e.file_name().to_str()?.parse().ok()?; let s = std::fs::read_to_string(e.path().join("stat")).ok()?; (s.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse::<i64>().ok()? == pid).then_some(n) }).collect()
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn liczby() { assert_eq!([0, 999, 1000, 1234567, -1500].map(thousands), ["0", "999", "1 000", "1 234 567", "-1 500"]); }
    #[test] fn szukanie() { assert_eq!(fold("Żółta ŁÓDŹ"), "zolta lodz"); assert_eq!(short_url("https://a.pl/b//"), "a.pl/b"); }
}
