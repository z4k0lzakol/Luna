//! Schowek na hasła i kody: skopiowane z Luny znikają same.
use luna_base::txt;
use luna_core::qt::*;
use std::cell::{Cell, RefCell};

unsafe extern "C" { fn u_clip_clear(); }
/// Po tylu milisekundach skopiowane hasło znika ze schowka.
pub const SECRET_CLIP_MS: i64 = 300_000;
thread_local! { static CLIP_TIMER: RefCell<Option<QTimer>> = const { RefCell::new(None) }; static SECRET: RefCell<String> = const { RefCell::new(String::new()) }; static CLIP_MS: Cell<i64> = const { Cell::new(SECRET_CLIP_MS) }; }
#[doc(hidden)] pub fn test_clip_ms(ms: i64) { CLIP_MS.with(|c| c.set(ms)) }
/// Kopiuje hasło: widget Schowek go nie zapamiętuje, system nie dodaje do historii schowka (Win+V) ani do chmury,
/// a po 5 minutach Luna czyści schowek, jeśli nadal jest w nim to hasło.
pub fn copy_secret(text: &str) {
    txt::SECRET_CLIP().l().set(0, text); let m = QMimeData::new(); m.setText(text);
    if cfg!(windows) {
        let f = |n: &str| format!("application/x-qt-windows-mime;value=\"{n}\"");
        m.setData(&f("ExcludeClipboardContentFromMonitorProcessing"), b"1"); for n in ["CanIncludeInClipboardHistory", "CanUploadToCloudClipboard"] { m.setData(&f(n), &0u32.to_le_bytes()); }
    } else if cfg!(target_os = "macos") { m.setData("application/x-nspasteboard-concealed-type", text.as_bytes()); } else { m.setData("x-kde-passwordManagerHint", b"secret"); }
    QGuiApplication::clipboard().setMimeData(&m); SECRET.with(|s| *s.borrow_mut() = text.to_owned());
    let t = CLIP_TIMER.with(|t| *t.borrow_mut().get_or_insert_with(|| { let t = QTimer::new(); t.setSingleShot(true); t.on_timeout(clear_secret); t })); t.start_i(CLIP_MS.with(|c| c.get()));
}
/// Czy `text` to ostatnie hasło albo kod skopiowany przez `copy_secret` (`text == SECRET_CLIP[0]`) – nie trafia na inne urządzenia.
pub fn is_secret(text: &str) -> bool { !text.is_empty() && txt::SECRET_CLIP().l().at(0).str() == Some(text) }
/// Czyści schowek, jeśli nadal jest w nim hasło skopiowane przez `copy_secret`. Wołać też przy zamykaniu Luny.
pub fn clear_secret() {
    let s = SECRET.with(|s| s.take()); if s.is_empty() { return; }
    if let Some(t) = CLIP_TIMER.with(|t| *t.borrow()) { t.stop(); }
    if QGuiApplication::clipboard().text() == s { unsafe { u_clip_clear() } }
}
