//! Windows Hello: odcisk palca, twarz albo PIN systemu. Poza Windows niedostępne. Oba wywołania czekają – wołać z osobnego wątku.
use std::{cell::Cell, sync::Mutex};

thread_local! { static LOCKED: Cell<bool> = const { Cell::new(false) }; }
/// Luna jest zablokowana: dymki systemu nie pokazują treści powiadomień.
pub fn screen_locked() -> bool { LOCKED.with(Cell::get) }
pub fn set_screen_locked(on: bool) { LOCKED.with(|l| l.set(on)) }
thread_local! { static CURTAIN: Cell<bool> = const { Cell::new(false) }; }
/// Kurtyna jest opuszczona: ktoś ogląda ekran, więc powiadomienia, historia i inne karty czekają.
pub fn curtain_down() -> bool { CURTAIN.with(Cell::get) }
pub fn set_curtain_down(on: bool) { CURTAIN.with(|l| l.set(on)) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hello { /** Tożsamość potwierdzona. */ Ok, /** Anulowano albo nie rozpoznano. */ No, /** Nie ma czym potwierdzić (brak czytnika, wyłączone, inny system). */ Missing }
/// Udawany wynik dla testów (examples/, tests/).
#[doc(hidden)] pub static TEST: Mutex<Option<Hello>> = Mutex::new(None);
fn fake() -> Option<Hello> { *TEST.lock().unwrap_or_else(|e| e.into_inner()) }

/// Czy ten komputer ma skonfigurowane Windows Hello.
pub fn hello_available() -> bool { match fake() { Some(h) => h != Hello::Missing, None => sys::available() } }
/// Okienko systemu z prośbą o potwierdzenie; `win` – uchwyt okna Luny (`win_id`).
pub fn hello_verify(win: i64, text: &str) -> Hello { match fake() { Some(h) => h, None => sys::verify(win, text) } }

#[cfg(windows)]
mod sys {
    use super::Hello;
    use windows::{Security::Credentials::UI::{UserConsentVerificationResult as R, UserConsentVerifier, UserConsentVerifierAvailability as A}, Win32::{Foundation::HWND, System::WinRT::IUserConsentVerifierInterop}, core::{HSTRING, factory}};
    use windows_future::IAsyncOperation;
    pub fn available() -> bool { UserConsentVerifier::CheckAvailabilityAsync().and_then(|o| o.join()).is_ok_and(|a| a == A::Available) }
    pub fn verify(win: i64, text: &str) -> Hello {
        let ask = || -> windows::core::Result<R> {
            let f = factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
            // SAFETY: zwykłe wywołanie WinRT; uchwyt okna może być już nieważny – system zwróci wtedy błąd
            let o: IAsyncOperation<R> = unsafe { f.RequestVerificationForWindowAsync(HWND(win as _), &HSTRING::from(text))? }; o.join()
        };
        match ask() { Ok(R::Verified) => Hello::Ok, Ok(R::Canceled | R::RetriesExhausted | R::DeviceBusy) => Hello::No, _ => Hello::Missing }
    }
}
#[cfg(not(windows))]
mod sys { pub fn available() -> bool { false } pub fn verify(_: i64, _: &str) -> super::Hello { super::Hello::Missing } }
