//! Luna: widgety paneli bocznych, Rynek Widgetów, odczyt systemu, kody QR, sterowanie muzyką Windows.
mod kit;
pub mod audio; pub mod basic; pub mod calc; pub mod feed; pub mod fmt; pub mod hooks; pub mod info; pub mod market; pub mod media; pub mod place; pub mod qr; pub mod sysinfo; pub mod tools;
pub use basic::*; pub use calc::{calc_fmt, safe_eval}; pub use hooks::*; pub use luna_ui::copy_secret; pub use market::WidgetMarket; pub use media::{MediaCmd, MediaSession, MediaState, MediaUpdate}; pub use place::WeatherPlaceDialog;
pub use audio::AudioWidget; pub use info::*; pub use qr::{qr_matrix, qr_pixmap, qr_pixmap_ex}; pub use sysinfo::*; pub use tools::*;
#[doc(hidden)] pub use kit::{test_find, test_send, test_trigger, test_freeze, test_offline};
use luna_base::Store;
use luna_ui::{ui_hooks, Widget, WidgetFrame, WidgetHost};
use std::rc::Rc;

/// Tworzy zachowanie widgetu `wid` w ramce `f`.
fn build(wid: &str, f: &WidgetFrame) -> Rc<dyn Widget> {
    match wid {
        "streak" => StreakWidget::new(f), "clock" => ClockWidget::new(f), "weather" => WeatherWidget::new(f), "markets" => MarketsWidget::new(f), "currency" => CurrencyWidget::new(f), "notes" => NotesWidget::new(f), "todo" => TodoWidget::new(f),
        "pomodoro" => PomodoroWidget::new(f), "clipboard" => ClipboardWidget::new(f), "calc" => CalcWidget::new(f), "translate" => TranslateWidget::new(f), "system" => SystemWidget::new(f), "audio" => AudioWidget::new(f), "rss" => RssWidget::new(f),
        "parcels" => ParcelsWidget::new(f), "countdown" => CountdownWidget::new(f), "ping" => PingWidget::new(f), "pwqr" => PwQrWidget::new(f), "picker" => ColorPickerWidget::new(f), "convert" => ConverterWidget::new(f), "textstat" => TextStatsWidget::new(f),
        _ => Rc::new(Unknown),
    }
}
/// Nazwa spoza listy (w Pythonie KeyError): pusta ramka. `WidgetHost` pyta tylko o nazwy z `txt::WIDGETS`.
struct Unknown;
impl Widget for Unknown { fn as_any(&self) -> &dyn std::any::Any { self } }
/// `make_widget(wid, store, host)`
pub fn make_widget(wid: &str, store: &Store, host: &WidgetHost) -> WidgetFrame { WidgetFrame::new(wid, store, host, |f| build(wid, f)) }
/// Podłącza fabrykę widgetów do paneli. Wołać raz, przed pierwszym `WidgetHost`.
pub fn init() { ui_hooks(|h| *h.make_widget.borrow_mut() = Some(Rc::new(make_widget))); }
