//! `WebView`: widok strony. Linki „w nowej karcie” otwierają kartę Luny, okna logowania – osobne okienko.
use crate::*;
use luna_base::txt;
use luna_core::{qt::*, *};
use luna_ui::{app_icon, col};
use std::{cell::{Cell, RefCell}, rc::Rc};
use QWebEnginePageE::WebWindowType as Wt;
use QEventE::Type as Et;

/// Dane menu prawego przycisku (słownik `d` z `page_context_menu`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageMenu { pub link: String, pub link_text: String, pub media: i64, pub media_url: String, pub sel: String, pub edit: bool, pub miss: String, pub sugg: Vec<String>, pub image: bool, pub video: bool, pub pt: (i64, i64) }
class! {
    pub struct WebView(QWebEngineView) {
        pub link_requested: Signal<String>,
        /// Identyfikator kontenera ("" – główny profil, `txt::PRIVATE` – prywatny).
        pub container: String,
        /// Strona tego widoku (należy do niego).
        pub page: LunaPage,
        owner: RefCell<Option<Rc<dyn TabOwner>>>, drop_fp: Cell<P>, taken: Cell<bool>, icon: RefCell<Option<QIcon>>,
        pub(crate) sb_vid: RefCell<String>, pub(crate) translator: RefCell<W<PageTranslator>>,
    }
}
thread_local! { static POPUPS: RefCell<Vec<WebView>> = const { RefCell::new(vec![]) }; }
/// Otwarte wyskakujące okna (`POPUPS`).
pub fn popups() -> Vec<WebView> { POPUPS.with(|p| p.borrow().clone()) }

impl WebView {
    pub fn new(parent: impl Ptr<QWidget>, container: &str) -> WebView {
        let w = QWebEngineView::new_Widget(parent); track(&w); let page = LunaPage::new(&get_profile(container), w); w.setPage(page.w); page.w.setBackgroundColor(&col("#111111"));
        let me = WebView::make(w, Signal::new(), container.into(), page, RefCell::new(None), Cell::new(std::ptr::null_mut()), Cell::new(false), RefCell::new(None), RefCell::default(), RefCell::new(W::none()));
        // karta przeciągnięta z paska kart → podział ekranu (ta strona + przeciągnięta). Przeciąganie nad stroną trafia do
        // wewnętrznego widżetu silnika (focusProxy), więc tam podpinamy filtr; inne przeciągane dane idą do strony jak dotąd.
        w.set_showEvent(bind!(me, |e| { me.w.base_showEvent(e); let fp = me.w.focusProxy(); if !fp.is_null() && me.drop_fp.get() != fp.0 { me.drop_fp.set(fp.0); fp.installEventFilter(me.w); } }));
        w.set_eventFilter(bind!(me => false, |o, e| me.event_filter(o, e)));
        w.set_contextMenuEvent(bind!(me, |e| me.context_menu(e)));
        w.set_createWindow(bind!(me => QWebEngineView::null(), |t| me.create_window(t)));
        w.on_iconChanged(bind!(me, |i| { let old = me.icon.replace(Some(i.clone())); drop(old); })); me
    }
    /// Ikona strony z ostatniego `iconChanged`. NIE pytać o nią Qt (`w.icon()`): po uwolnieniu strony z pamięci (uśpiona albo
    /// zamknięta karta) Qt 6.11 wywraca wtedy program – w luna.py zdarza się to przy Ctrl+Shift+T.
    pub fn icon(&self) -> QIcon { self.icon.borrow().clone().unwrap_or_else(QIcon::new) }
    /// Czy widok jeszcze istnieje.
    pub fn exists(&self) -> bool { living(self.w.0) }
    /// `view.owner`
    pub fn owner(&self) -> Option<Rc<dyn TabOwner>> { self.owner.borrow().clone() }
    pub fn set_owner(&self, o: Option<Rc<dyn TabOwner>>) { let old = self.owner.replace(o); drop(old); }
    pub fn url(&self) -> String { if living(self.w.0) { self.w.url().toString() } else { String::new() } }
    /// Usuwa widok razem ze stroną od razu (na koniec programu).
    pub fn delete_now(&self) { self.set_owner(None); delete_object(&self.page.w); delete_object(&self.w); }

    fn event_filter(&self, o: QObject, e: QEvent) -> bool {
        let t = e.type_();
        if [Et::DragEnter, Et::DragMove, Et::Drop].contains(&t) {
            let d = QDropEvent(e.0);
            if d.mimeData().hasFormat(txt::TAB_MIME) {
                let Some(own) = self.owner() else { return false }; d.acceptProposedAction();
                if t == Et::Drop && let Some(b) = own.browser() { let tab = b.tab_from_mime(&d.mimeData()); let me = self.clone(); single_shot(0, bind!(me, | | b.drop_tab_on_view(&me, tab.clone()))); }
                return true;
            }
        }
        self.w.base_eventFilter(o, e)
    }
    /// Polskie menu prawego przycisku z akcjami Luny (karty widoku Luny); wyskakujące okna – menu silnika.
    fn context_menu(&self, e: QContextMenuEvent) {
        let (Some(b), Some(r)) = (self.owner().and_then(|o| o.browser()), menu_request(&self.w)) else { self.w.base_contextMenuEvent(e); return };
        let m = r.get("media").i(); let s = |k: &str| r.get(k).s();
        let d = PageMenu { link: s("link"), link_text: s("link_text"), media: m, media_url: s("media_url"), sel: s("sel"), edit: r.get("edit").truthy(), miss: s("miss"), sugg: r.get("sugg").l().strs(),
            image: m == 1, video: m == 2 || m == 3, pt: (e.pos().x(), e.pos().y()) };
        let (pos, me) = (e.globalPos(), self.clone()); safe_js_cb(&self.w, txt::HL_HOVER, bind!(me, |id| b.page_context_menu(&me, &d, &id.s(), &pos)));
    }
    fn create_window(&self, kind: i64) -> QWebEngineView {
        if kind == Wt::WebDialog || kind == Wt::WebBrowserWindow { return self.popup().w; }   // np. okno logowania Google/OAuth
        // nowa karta: strona ładuje się w ukrytym widoku; po pierwszym adresie (i sprawdzeniu filtra $popup) ten sam widok
        // trafia do nowej karty – bez wczytywania od nowa, więc formularz POST wysyła się raz i z danymi, a strona, która
        // sama wpisuje treść do okna (faktura, wydruk), jest widoczna
        let (me, tmp) = (self.clone(), WebView::new(self.w, &self.container)); let t = tmp.weak();
        tmp.page.w.on_urlChanged(bind!(me, |u| if let Some(t) = t.up() { me.grab(&u, &t); }));
        if self.owner().is_some() { self.watch_blank(&tmp, 0); }
        tmp.w
    }
    fn popup(&self) -> WebView {
        let pop = WebView::new(Nil, &self.container); let w = pop.w; w.setAttribute_WidgetAttribute_b(Qt::WidgetAttribute::WA_DeleteOnClose, true);
        w.resize_i_i(520, 720); w.setWindowTitle("Luna – logowanie"); w.setWindowIcon(&app_icon()); pop.page.w.on_windowCloseRequested(move || { w.close(); });
        let (opener, first) = (self.w.url(), Cell::new(true));
        pop.page.w.on_urlChanged(move |u| if first.replace(false) && shield().is_some_and(|s| s.popup_blocked(&u, &opener)) { w.close(); });   // wyskakujące okno reklamowe ($popup) – zamykamy przy pierwszym adresie
        if let Some(b) = self.owner().and_then(|o| o.browser()) {   // linki target=_blank z tego okna – nowa karta w oknie głównym
            let c = self.container.clone(); pop.link_requested.connect(w, move |u| { b.open_url_new_tab(&u, &c); b.raise_window(); });
        }
        POPUPS.with(|p| p.borrow_mut().push(pop.clone()));
        let k = w.0; w.on_destroyed(move |_| { let old = POPUPS.try_with(|p| { let mut p = p.borrow_mut(); p.iter().position(|x| x.w.0 == k).map(|i| p.remove(i)) }); drop(old); });
        w.show(); pop
    }
    fn grab(&self, url: &QUrl, tmp: &WebView) {
        let u = url.toString(); if u.is_empty() || u == "about:blank" || tmp.taken.replace(true) { return; }
        if shield().is_some_and(|s| s.popup_blocked(url, &self.w.url())) { tmp.w.stop(); tmp.w.deleteLater(); return; }   // filtr $popup: nie otwieramy karty
        let Some(own) = self.owner() else { tmp.w.stop(); tmp.w.deleteLater(); self.link_requested.emit(u); return };   // okno logowania, podgląd linku, panel – adres otwiera się w oknie głównym
        if let Some(b) = own.browser() { b.adopt_popup(tmp, &own); }
    }
    /// `window.open('')` bez adresu: karta powstaje, gdy strona coś w nim napisze (sprawdzane przez kilka sekund).
    fn watch_blank(&self, tmp: &WebView, n: i64) {
        let (me, tmp) = (self.clone(), tmp.clone());
        single_shot(if n < 4 { 250 } else { 800 }, bind!(tmp, | | {
            if tmp.taken.get() { return; }
            let me = me.weak(); let t2 = tmp.clone();
            tmp.page.w.runJavaScript_s_cb("!!document.body&&document.body.childNodes.length>0", bind!(t2, |has| {
                if t2.taken.get() { return; }
                if V::from(has).truthy() { t2.taken.set(true); if let Some(o) = me.up().and_then(|m| m.owner()) && let Some(b) = o.browser() { b.adopt_popup(&t2, &o); } }
                else if n < 12 { if let Some(m) = me.up() { m.watch_blank(&t2, n + 1); } }
                else { let t = t2.clone(); single_shot(60000, bind!(t, | | if !t.taken.get() { t.w.deleteLater() })); }   // puste okno, do którego nikt nic nie wpisał i które nigdzie nie przeszło
            }));
        }));
    }
}
