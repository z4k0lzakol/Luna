//! Luna: ustawienia i okna (kopia zapasowa, zakładki, import, nowości, przewodnik, kreator, zadania, pobrane, historia, raport, usuwanie danych, pęk kluczy).
mod ai; mod backup; mod bookmarks; mod clear; mod downloads; mod drafts; mod history; mod hooks; mod import; mod keychain; mod kit; mod lockface; mod locker; mod lockpage; mod extras; mod moon; mod night; mod pages; mod passwords; mod privacy; mod problem; mod report; mod settings; mod tasks; mod tour; mod watch; mod whatsnew; mod wizard; mod year; mod yearart;
pub use ai::AiOrder; pub use backup::*; pub use bookmarks::*; pub use clear::*; pub use downloads::*; pub use drafts::*; pub use history::*; pub use hooks::*; pub use import::*; pub use keychain::*; pub use lockface::{LockFace, test_lock_face}; pub use locker::*; pub use night::*; pub use problem::*; pub use report::*; pub use settings::*; pub use tasks::*; pub use tour::*; pub use watch::*; pub use whatsnew::*; pub use wizard::*; pub use year::*;
pub use luna_ui::{SECRET_CLIP_MS, clear_secret, copy_secret};
#[doc(hidden)] pub use luna_ui::test_clip_ms;

/// `exec()` okna zbudowanego na `LunaDialog`: pokazuje, czeka i usuwa je; true – zaakceptowane.
macro_rules! exec { ($n:ident) => { impl $n {
    /// Pokazuje okno, czeka na zamknięcie i usuwa je; true – zaakceptowane.
    pub fn exec(&self) -> bool { let ok = self.d.exec(); self.w.deleteLater(); ok }
} } }
exec!(BackupDialog); exec!(BookmarksDialog); exec!(ImportDialog); exec!(WhatsNewDialog); exec!(WelcomeWizard); exec!(TaskManager); exec!(DownloadsDialog); exec!(DraftsDialog); exec!(WatchDialog); exec!(HistoryDialog); exec!(PrivacyReportDialog); exec!(ProblemDialog); exec!(ClearDataDialog); exec!(KeychainDialog);
