//! Pasek zadań Windows: postęp pobierania na ikonie, identyfikator aplikacji i lista skoków.
use crate::*;
use luna_core::qt::*;

pub fn app_user_model_id() -> String {
    let (fam, p) = (msix_family(), &paths().profile);
    if !fam.is_empty() && p.is_empty() { return format!("{fam}!{}", txt::MSIX_APP_ID); }   // Luna ze Sklepu: identyfikator nadany pakietowi (przypięcia, lista skoków)
    if p.is_empty() { "pl.luna.browser".into() } else { format!("pl.luna.browser.{p}") }
}
/// Własna ikona i grupa na pasku zadań; pakiet MSIX ma już własny identyfikator.
pub fn set_process_app_id() {
    #[cfg(windows)] if msix_family().is_empty() || !paths().profile.is_empty() { unsafe { let _ = windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(&windows::core::HSTRING::from(app_user_model_id())); } }
}

/// Postęp na przycisku okna na pasku zadań: None – brak, ujemny – nieokreślony, 0…1 – część całości.
/// Wywoływane tylko przy zmianie pobierania (bez odpytywania w tle).
pub fn taskbar_progress(win: &QWidget, frac: Option<f64>) {
    #[cfg(windows)] {
        use windows::Win32::{Foundation::HWND, UI::Shell::{ITaskbarList3, TBPF_INDETERMINATE, TBPF_NOPROGRESS, TBPF_NORMAL, TaskbarList}};
        thread_local! { static TB: std::cell::RefCell<Option<Option<ITaskbarList3>>> = const { std::cell::RefCell::new(None) }; }   // Some(None) – brak paska zadań, bez kolejnych prób
        if TB.with(|t| matches!(*t.borrow(), Some(None))) { return; }
        let key = frac.map(|f| if f < 0.0 { -1 } else { (f * 1000.0) as i64 });
        if win.property("_tb_progress").as_f64().map(|x| x as i64) == key { return; }
        let tb = TB.with(|t| t.borrow().clone()).flatten().or_else(|| unsafe { let tb: ITaskbarList3 = com(&TaskbarList).ok()?; tb.HrInit().ok()?; Some(tb) });
        TB.with(|t| *t.borrow_mut() = Some(tb.clone())); let Some(tb) = tb else { return };
        let h = HWND(win_id(win) as *mut _);
        unsafe {
            let _ = tb.SetProgressState(h, match key { None => TBPF_NOPROGRESS, Some(-1) => TBPF_INDETERMINATE, _ => TBPF_NORMAL });
            if let Some(k) = key && k >= 0 { let _ = tb.SetProgressValue(h, k as u64, 1000); }
        }
        win.setProperty("_tb_progress", &key.map_or(Json::Null, Json::from));
    }
    #[cfg(not(windows))] let _ = (win, frac);
}
#[cfg(windows)]
unsafe fn com<T: windows::core::Interface>(id: &windows::core::GUID) -> windows::core::Result<T> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); CoCreateInstance(id, None, CLSCTX_INPROC_SERVER) }   // Qt już uruchomił COM w tym wątku – wtedy nic nie zmienia
}

/// Zadanie listy skoków.
#[derive(Clone, Debug, PartialEq)]
pub struct JumpTask { pub title: String, pub exe: String, pub args: String, pub icon: String, pub desc: String }
pub fn jump_list_tasks() -> Vec<JumpTask> {
    let exe = exe_path().to_string_lossy().into_owned(); let p = &paths().profile; let prof = if p.is_empty() { String::new() } else { format!(" \"--luna-profile={p}\"") };
    [("Nowa karta", "--luna-new-tab", "Otwiera nową kartę w Lunie"), ("Nowe okno prywatne", "--luna-private", "Okno bez zapisywania historii, ciasteczek i haseł")]
        .map(|(t, a, d)| JumpTask { title: t.into(), exe: exe.clone(), args: format!("{a}{prof}"), icon: exe.clone(), desc: d.into() }).into()
}
#[cfg(windows)]
pub(crate) fn task_collection() -> windows::core::Result<windows::Win32::UI::Shell::Common::IObjectCollection> {
    use windows::{Win32::{Foundation::PROPERTYKEY, System::{Com::StructuredStorage::{PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0}, Variant::VT_LPWSTR}, UI::Shell::{Common::IObjectCollection, EnumerableObjectCollection, IShellLinkW, PropertiesSystem::IPropertyStore, ShellLink}}, core::{GUID, HSTRING, Interface, PWSTR}};
    use std::mem::ManuallyDrop;
    const TITLE: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xF29F85E0_4FF9_1068_AB91_08002B27B3D9), pid: 2 };   // PKEY_Title
    unsafe {
        let col: IObjectCollection = com(&EnumerableObjectCollection)?;
        for t in jump_list_tasks() {
            let l: IShellLinkW = com(&ShellLink)?; l.SetPath(&HSTRING::from(t.exe))?; l.SetArguments(&HSTRING::from(t.args))?; l.SetDescription(&HSTRING::from(t.desc))?; l.SetIconLocation(&HSTRING::from(t.icon), 0)?;
            let mut w: Vec<u16> = t.title.encode_utf16().chain([0]).collect();
            // tekst należy do `w`, więc PROPVARIANT nie może go zwolnić
            let pv = ManuallyDrop::new(PROPVARIANT { Anonymous: PROPVARIANT_0 { Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 { vt: VT_LPWSTR, wReserved1: 0, wReserved2: 0, wReserved3: 0, Anonymous: PROPVARIANT_0_0_0 { pwszVal: PWSTR(w.as_mut_ptr()) } }) } });
            let s: IPropertyStore = l.cast()?; s.SetValue(&TITLE, &*pv)?; s.Commit()?; col.AddObject(&l)?;
        }
        Ok(col)
    }
}
/// Windows: zadania „Nowa karta” i „Nowe okno prywatne” po kliknięciu prawym przyciskiem ikony Luny na pasku zadań.
/// Kopia z folderu kompilacji robi to tylko z LUNA_JUMPLIST=1, żeby nie nadpisać listy zainstalowanej Luny.
pub fn set_jump_list() -> bool {
    #[cfg(windows)] {
        use windows::{Win32::UI::Shell::{Common::IObjectArray, DestinationList, ICustomDestinationList}, core::{HSTRING, Interface}};
        if cfg!(test) || crate::system::SIDE_BY_SIDE || !frozen() && std::env::var_os("LUNA_JUMPLIST").is_none_or(|x| x.is_empty()) { return false; }
        unsafe {
            let Ok(l) = com::<ICustomDestinationList>(&DestinationList) else { return false };
            let run = || -> windows::core::Result<()> {
                let _ = l.SetAppID(&HSTRING::from(app_user_model_id()));   // ta sama co AppUserModelID procesu
                let mut slots = 0; let _removed: IObjectArray = l.BeginList(&mut slots)?;
                l.AddUserTasks(&task_collection()?.cast::<IObjectArray>()?)?; l.CommitList()
            };
            let ok = run().is_ok(); if !ok { let _ = l.AbortList(); } ok
        }
    }
    #[cfg(not(windows))] false
}
