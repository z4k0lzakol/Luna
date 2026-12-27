//! Wspólne importy plików tego pakietu.
#![allow(ambiguous_glob_reexports, hidden_glob_reexports)]
pub use crate::{browser::*, ext::*, features::tool_items, pages::address_name};
pub use luna_adblock as ab;
pub use luna_base::{txt::{HOME_TAB, PRIVATE, TAB_MIME}, *};
pub use luna_core::{qt::*, *};
pub use luna_dialogs::{lock_at_start, lock_hooks, lock_luna, lock_refresh, luna_lock, BackupDialog, BookmarksDialog, Br, Change, ClearDataDialog, DialogBrowser, DownloadInfo, Downloads, DownloadsDialog, DraftsDialog, HistoryDialog, ImportDialog, KeychainDialog, LunaTour, PrivacyReportDialog, ProblemDialog, SettingsDialog, TaskManager, WatchDialog, WelcomeWizard, WhatsNewDialog, YearStory, YourNight, year_notice, blocked_mb, dialog_hooks, profile_icon, settings_part, week_blocked};
pub use luna_home::{ClosedTab, CommandPalette, EntryIcon, FindBar, HomeBrowser, PaletteEntry, RegionPicker, SuggestController, SuggestSlot, TabSearch, home_hooks, tab_icon};
pub use luna_page::*;
pub use luna_secure::{Bookmarks, Vault, gen_password, phish, set_vault, totp_code, vault};
pub use luna_services::{AutoInstaller, ReleaseCheck, SettingsHost, ServiceBrowser, State as UpdateState, auto_installer, install_waiting_update, link_manager, link_opt, page_devices, page_sync, page_updates, send_to_device_menu, services_hooks, side_by_side, sync_manager, sync_opt, updater};
pub use luna_tabs::{Assistant, Chip, HighlightsDialog, MenuDownload, MenuRow, MenuTiles, NewTab, PageCorners, ReadLater, ReadLaterDialog, SplitDropOverlay, SplitSide, Tab, TabBar, TabBrowser, TabLink, TabPanel, TabPreview, Tile, TitleStrip, any_tab, drop_filter, later_due, menu_row_action, menu_search, menu_section, owner_tab, register_window, tab_any, tab_from_data, tab_ghost, tab_key, tab_of, window_frame};
pub use luna_ui::*;
pub use luna_widgets::{WidgetMarket, has_battery, power_status, widget_hooks};
pub use std::{any::Any, cell::{Cell, OnceCell, RefCell}, collections::{HashMap, HashSet}, path::{Path, PathBuf}, rc::Rc, time::{Duration, Instant, UNIX_EPOCH}};

/// `tekst[:n]`
pub fn cut(s: &str, n: usize) -> String { s.chars().take(n).collect() }
pub use luna_ui::load_local_fonts;
#[allow(unused_imports)]
pub(crate) use crate::bind;
