//! Kreator przy pierwszym uruchomieniu (i z menu Pomoc): przeniesienie danych, wyszukiwarka, prywatność, wygląd, widgety,
//! AI i komunikatory, najważniejsze skróty. Każda zmiana działa od razu; „Pomiń” niczego nie psuje.
use crate::{bookmarks::BookmarksDialog, hooks::*, import::ImportDialog, kit::*};
use luna_base::{Store, current_engine, paths, py_to_int, txt};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::cell::{Cell, RefCell};
use Qt::AlignmentFlag as Al;

class! {
    pub struct WelcomeWizard(QDialog) { pub d: LunaDialog, b: Br, st: Store, pub stack: QStackedWidget, titles: RefCell<Vec<&'static str>>, dots: QLabel, pub skip: Cell<QPushButton>, pub back: Cell<QPushButton>, pub next: Cell<QPushButton>, imp: ImportDialog, sync_after: Cell<QCheckBox> }
}
const WIDGET_PICK: [&str; 14] = ["weather", "clock", "todo", "notes", "pomodoro", "markets", "currency", "rss", "parcels", "audio", "system", "calc", "countdown", "translate"];
fn page(heading: &str, text: &str) -> (QWidget, QVBoxLayout) {
    let w = QWidget::new(); w.setObjectName(b"clear"); let v = QVBoxLayout::new_Widget(w); v.setContentsMargins(0, 0, EDGE, 0); v.setSpacing(0);
    if !heading.is_empty() { v.addWidget(lbl(heading, "h1")); } if !text.is_empty() { v.addSpacing(4); v.addWidget(lbl_wrap(text, "muted2")); } if !heading.is_empty() { v.addSpacing(20); } (w, v)
}
fn check(v: &QVBoxLayout, title: &str, hint: &str, on: bool, f: impl Fn(bool) + 'static) {
    add_row(v, switch_row(title, hint, on, f));
}
/// Wiersz z przyciskami wyboru w ramce.
fn inline(v: &QVBoxLayout, h: QHBoxLayout) { let w = QWidget::new(); w.setObjectName(b"clear"); w.setLayout(h); h.setContentsMargins(16, 12, 16, 12); h.setSpacing(20); add_row(v, w); }
fn todo(text: &str) -> QCheckBox { let c = QCheckBox::new_s(text); c.setObjectName(b"todo"); c }
fn card(icon: &str, title: &str, text: &str) -> (QFrame, QVBoxLayout) {
    let c = QFrame::new(); c.setObjectName(b"optcard"); let v = QVBoxLayout::new_Widget(c); v.setContentsMargins(16, 14, 16, 14); v.setSpacing(8);
    let top = QHBoxLayout::new(); top.setSpacing(12); top.addWidget(tile_icon(icon, 34, 18)); top.addWidget_Widget_i(lbl(title, "h3"), 1); v.addLayout(top); let t = lbl_wrap(text, "muted2"); t.setAlignment(Al::AlignLeft | Al::AlignTop); v.addWidget_Widget_i(t, 1); (c, v)
}
/// Lista komunikatorów z ustawień albo domyślna.
fn webapps(st: &Store) -> List { let w = st.settings.get("webapps"); if w.is_null() { txt::WEBAPPS_DEFAULT().l() } else { w.l() } }
impl WelcomeWizard {
    pub fn new(b: &Br) -> WelcomeWizard {
        let prof = &paths().profile; let title = if prof.is_empty() { "Witaj w Lunie".to_owned() } else { format!("Witaj w profilu „{prof}”") };
        let d = LunaDialog::new(b.window(), &title, "help", DlgOpts { size: (760, 640), ..DlgOpts::default() }); let stack = QStackedWidget::new(); stack.setObjectName(b"clear"); bleed(&d.body, &stack, EDGE);
        let imp = ImportDialog::new(b); imp.w.hide(); let dots = QLabel::new(); dots.setTextFormat(Qt::TextFormat::RichText); let nb = || Cell::new(QPushButton::null());
        let me = WelcomeWizard::make(d.w, d.clone(), b.clone(), b.store(), stack, RefCell::default(), dots, nb(), nb(), nb(), imp, Cell::new(QCheckBox::null()));
        for f in [Self::p_welcome, Self::p_import, Self::p_search, Self::p_privacy, Self::p_look, Self::p_widgets, Self::p_ai, Self::p_done] {
            let (t, w) = f(&me); me.titles.borrow_mut().push(t); let sc = scroll_page(&w); sc.w.viewport().setObjectName(b"clear"); stack.addWidget(sc.w);
        }
        let bt = d.footer(vec![btn("Pomiń przewodnik", bind!(me, | | me.finish())), Foot::Widget(QWidget(dots.0))], vec![btn("Wstecz", bind!(me, | | me.go(-1))), primary("Dalej", bind!(me, | | me.advance()))]);
        me.skip.set(bt[0]); me.back.set(bt[1]); me.next.set(bt[2]); me.go(0); me
    }
    /// Pokazuje kreator bez czekania; po zamknięciu okno samo się usuwa.
    pub fn open(b: &Br) -> WelcomeWizard { let t = WelcomeWizard::new(b); let w = t.w; w.on_finished(move |_| w.deleteLater()); w.open(); t }
    fn last(&self) -> i64 { self.titles.borrow().len() as i64 - 1 }
    pub fn advance(&self) { if self.stack.currentIndex() == self.last() { self.finish() } else { self.go(1) } }
    /// O tyle stron dalej (0 – początek).
    pub fn go(&self, d: i64) {
        let (n, last) = (self.titles.borrow().len(), self.last()); let i = if d == 0 { 0 } else { (self.stack.currentIndex() + d).clamp(0, last) }; self.stack.setCurrentIndex(i);
        self.back.get().setVisible(i > 0); self.next.get().setText(if i == last { "Zaczynamy" } else { "Dalej" }); self.skip.get().setVisible(i != last);
        self.d.sub.setText(&format!("Krok {} z {n}  ·  {}", i + 1, self.titles.borrow()[i as usize])); self.d.sub.setVisible(true); self.dots.setText(&dots(n, i as usize, "#ececec", "#3a3a3a", 16, " "));
    }
    pub fn finish(&self) {
        self.st.settings.set("onboarded", true); self.st.save_settings(); let b = self.b.clone(); if self.sync_after.get().isChecked() { single_shot(0, move || b.open_settings("sync")); } self.w.accept();
    }
    fn feature(&self, v: &QVBoxLayout, key: &'static str, title: &str, hint: &str) { let st = self.st.clone(); check(v, title, hint, self.st.feature(key), move |on| st.set_feature(key, on)); }

    fn p_welcome(&self) -> (&'static str, QWidget) {
        let (w, v) = page("", ""); let prof = &paths().profile; v.addStretch_i(1); let lg = QLabel::new(); lg.setPixmap(&logo_pixmap(72)); lg.setFixedSize_i_i(72, 72); v.addWidget_Widget_i_AlignmentFlag(lg, 0, Al::AlignHCenter); v.addSpacing(16);
        v.addWidget(centered(lbl(&if prof.is_empty() { "Witaj w Lunie".to_owned() } else { format!("Nowy profil: {prof}") }, "h1"))); v.addSpacing(8);
        v.addWidget(centered(lbl_wrap("Lekka, ciemna przeglądarka z kafelkami, widgetami, podziałem ekranu, blokadą reklam i asystentem AI. Ustawmy ją w minutę – wszystko zmienisz później w Ustawieniach.", "muted2"))); v.addSpacing(12);
        v.addWidget(centered(lbl_wrap("Prywatność: Luna nie ma kont ani własnych serwerów. Z usługami zewnętrznymi (np. pogoda, tłumacz, AI, aktualizacje) łączy się tylko dla funkcji, których używasz – każdą wyłączysz w Ustawieniach. Pełna lista: menu Luny → Pomoc → Polityka prywatności.", "muted"))); v.addSpacing(24);
        let g = QGridLayout::new(); g.setSpacing(12);
        for (i, (ic, ti, tx)) in [("download", "Przenieś dane", "Zakładki, historia i hasła z innej przeglądarki."), ("shield", "Prywatnie", "Blokada reklam i śledzenia od pierwszej strony."), ("grid", "Po Twojemu", "Wygląd, widgety, AI i komunikatory.")].into_iter().enumerate() { g.addWidget_Widget_i_i(card(ic, ti, tx).0, 0, i as i64); }
        v.addLayout(g); v.addStretch_i(2); ("Powitanie", w)
    }
    fn p_import(&self) -> (&'static str, QWidget) {
        let (w, v) = page("Przenieś swoje dane", "Luna zabierze zakładki, historię i hasła z przeglądarki, której używasz teraz. Dane zostają na tym komputerze; hasła są od razu szyfrowane."); let imp = &self.imp; let any = !imp.profiles.is_empty();
        v.addWidget(lbl("Z przeglądarki na tym komputerze", "grlabel")); v.addSpacing(8); let combo = QComboBox::new(); for p in &imp.profiles { combo.addItem(&p.label); }
        if !any { combo.addItem("Nie znaleziono Brave, Chrome, Edge, Vivaldi ani Opery"); combo.setEnabled(false); } let ic = imp.combo; combo.on_currentIndexChanged(move |i| ic.setCurrentIndex(i)); v.addWidget(combo); v.addSpacing(12);
        let row = QHBoxLayout::new(); row.setSpacing(20); for (t, to) in ["Zakładki", "Historia", "Hasła"].into_iter().zip(imp.checks) { let c = todo(t); c.setChecked(to.isChecked()); c.setEnabled(to.isEnabled()); c.on_toggled(move |on| to.setChecked(on)); row.addWidget(c); } row.addStretch(); v.addLayout(row); v.addSpacing(12);
        let go = main_btn(QPushButton::new_s("Importuj teraz")); go.setEnabled(any); let out = lbl_wrap("Najlepiej zamknij tamtą przeglądarkę przed importem.", "muted"); let me = self.clone();
        go.on_clicked(bind!(me, |_c| { go.setEnabled(false); me.imp.run(); out.setText(&me.imp.out.text()); go.setText("Zaimportowano"); me.st.changed.emit(()); })); add_left(&v, go); v.addSpacing(8); v.addWidget(out);
        section(&v, "Z pliku zakładek (HTML)", "Eksport zakładek z Firefoksa, Safari albo innej Luny."); let b = self.b.clone();
        add_left(&v, push("Wybierz plik zakładek…", move || { let d = BookmarksDialog::new(&b); d.import_file(); d.w.deleteLater(); }));
        section(&v, "Z innego komputera z Luną", ""); let s = todo("Po przewodniku otwórz ustawienia synchronizacji (folder OneDrive / Dysku Google)"); self.sync_after.set(s); v.addWidget(s); v.addStretch_i(1); ("Przeniesienie danych", w)
    }
    fn p_search(&self) -> (&'static str, QWidget) {
        let (w, v) = page("Wyszukiwarka", "Używana w pasku adresu i na ekranie głównym. Wskazówka: „yt koncert”, „sp lofi” albo „ig #morze” szuka od razu w aplikacji."); let grp = QButtonGroup::new_Object(w); let cur = current_engine();
        let about = [("Brave", "prywatna, bez profilowania"), ("Google", "najpopularniejsza"), ("DuckDuckGo", "prywatna"), ("Bing", "Microsoft"), ("Startpage", "wyniki Google bez śledzenia"), ("Ecosia", "sadzi drzewa")];
        for name in txt::ENGINES().d().keys() {
            let rb = QRadioButton::new_s(&match about.iter().find(|a| a.0 == name) { Some(a) => format!("{name}  –  {}", a.1), None => name.clone() }); rb.setChecked(name == cur); let st = self.st.clone();
            rb.on_toggled(move |on| if on { st.set_engine(&name); }); grp.addButton(rb); let h = QHBoxLayout::new(); h.addWidget(rb); inline(&v, h);
        }
        v.addSpacing(16); self.feature(&v, "suggest_net", "Podpowiedzi z sieci", "Wpisywany tekst trafia do wyszukiwarki po propozycje. Wyłącz dla pełnej prywatności."); v.addStretch_i(1); ("Wyszukiwarka", w)
    }
    fn p_privacy(&self) -> (&'static str, QWidget) {
        let (w, v) = page("Prywatność i bezpieczeństwo", "Domyślne ustawienia chronią dobrze – możesz je tu dopasować.");
        for (k, t, h) in [("adblock", "Blokada reklam i śledzenia", "Wbudowana – bez wtyczek. Wyjątki ustawisz dla pojedynczych stron tarczą na pasku."), ("passwords", "Menedżer haseł", "Proponuje zapis po zalogowaniu i sam wypełnia formularze; hasła szyfrowane na tym komputerze."),
            ("translate_offer", "Propozycja tłumaczenia stron", "Strona w obcym języku → pytanie, czy przetłumaczyć na polski."), ("sleep_tabs", "Usypianie nieużywanych kart", "Zwalnia pamięć; karta wraca po kliknięciu.")] { self.feature(&v, k, t, h); }
        v.addSpacing(12); v.addWidget(lbl_wrap("Luna zawsze ostrzega przed fałszywymi stronami logowania (podróbki banków i serwisów) – tego nie da się wyłączyć.", "muted")); v.addStretch_i(1); ("Prywatność", w)
    }
    fn p_look(&self) -> (&'static str, QWidget) {
        let (w, v) = page("Wygląd i układ", "Wybierz, gdzie mają być karty, i jak ma wyglądać okno."); let row = hbox(12); let grp = QButtonGroup::new_Object(w); let vt = self.st.feature("vertical_tabs");
        for (side, ic, ti, tx) in [(false, "tabs", "Karty u góry", "Klasyczny pasek kart nad paskiem adresu."), (true, "sidebar", "Karty z boku", "Lista kart z grupami po lewej – wygodna przy wielu kartach.")] {
            let (c, cv) = card(ic, ti, tx); let rb = QRadioButton::new_s("Ten układ"); rb.setChecked(vt == side); let st = self.st.clone(); rb.on_toggled(move |on| if on { st.set_feature("vertical_tabs", side); }); grp.addButton(rb); cv.addWidget(rb); row.addWidget_Widget_i(c, 1);
        }
        v.addLayout(row); v.addSpacing(16); self.feature(&v, "dark_pages", "Ciemny tryb stron", "Jasne strony wyświetlają się w ciemnych kolorach, jak Luna."); let b = self.b.clone();
        check(&v, "Tryb kompaktowy", "Pasek adresu schowany – pojawia się po najechaniu na karty (Ctrl+Shift+F).", self.st.settings.get("compact").truthy(), move |on| b.set_compact(on));
        for (k, t, h) in [("workspaces", "Przestrzenie robocze", "Osobne zestawy kart, np. Praca, Zakupy, Hobby."), ("ui_sounds", "Dźwięki interfejsu", "Ciche dźwięki: karty, podział ekranu, panele, widgety."), ("animations", "Animacje interfejsu", "Płynne wysuwanie paneli i pojawianie się elementów.")] { self.feature(&v, k, t, h); }
        let vol = QSlider::new_Orientation(Qt::Orientation::Horizontal); vol.setRange(0, 100); vol.setValue(py_to_int(&self.st.settings.get("ui_volume")).unwrap_or(60)); vol.setToolTip("Głośność dźwięków interfejsu");
        let text = |x: i64| format!("{x}%"); let r = luna_ui::row("Głośność dźwięków", &text(vol.value()), in_column(vol)); let vl = row_desc(&r); let st = self.st.clone();
        vol.on_valueChanged(move |x| { st.settings.set("ui_volume", x); st.save_soon(); vl.setText(&text(x)); }); vol.on_sliderReleased(|| ui_sound("pop2", 1.0, 0));   // podgląd głośności
        add_row(&v, r); v.addStretch_i(1); ("Wygląd", w)
    }
    fn p_widgets(&self) -> (&'static str, QWidget) {
        let (w, v) = page("Widgety w panelach bocznych", "Zaznacz, co chcesz mieć pod ręką. Więcej znajdziesz w Rynku Widgetów (Ctrl+Shift+E)."); let g = QGridLayout::new(); g.setSpacing(8); let all = txt::WIDGETS().d();
        for (i, id) in WIDGET_PICK.into_iter().filter(|x| all.has(x)).enumerate() {
            let info = txt::WIDGET_INFO().get(id); let b = QToolButton::new(); b.setObjectName(b"aipick"); b.setCheckable(true); b.setChecked(self.st.wcfg(id).get("on").truthy());
            b.setText(&format!("  {}", all.get(id).at(0).s())); b.setIcon(&glyph(&info.at(0).s_or("app"))); b.setIconSize(&QSize::new_i_i(18, 18)); b.setToolTip(&info.at(2).s()); b.setToolButtonStyle(Qt::ToolButtonStyle::ToolButtonTextBesideIcon); b.setMinimumHeight(40);
            b.setSizePolicy_Policy_Policy(QSizePolicyE::Policy::Expanding, QSizePolicyE::Policy::Fixed); hand(&b); let st = self.st.clone(); b.on_toggled(move |on| st.set_wcfg(id, true, &dict! {"on" => on})); g.addWidget_Widget_i_i(b, i as i64 / 3, i as i64 % 3);
        }
        v.addLayout(g); v.addSpacing(16); self.feature(&v, "everywhere", "Panele także na stronach", "Domyślnie widgety są tylko na ekranie głównym."); v.addStretch_i(1); ("Widgety", w)
    }
    fn p_ai(&self) -> (&'static str, QWidget) {
        let (w, v) = page("Asystent AI i komunikatory", "Panele z boku okna – logujesz się raz, Luna pamięta sesję."); self.feature(&v, "assistant", "Asystent AI (Ctrl+J)", "ChatGPT, Claude, Gemini albo DeepSeek obok strony; „Podsumuj stronę” jednym kliknięciem.");
        let row = QHBoxLayout::new(); let grp = QButtonGroup::new_Object(w); let cur = self.st.settings.get("ai_provider").s_or("ChatGPT"); let prov = txt::PROVIDERS(); let names = prov.dict().map(|d| d.keys()).unwrap_or_else(|| prov.l().iter().map(|x| if x.list().is_some() { x.at(0).s() } else { x.s() }).collect());
        for name in names { let rb = QRadioButton::new_s(&name); rb.setChecked(name == cur); grp.addButton(rb); row.addWidget(rb); let st = self.st.clone(); rb.on_toggled(move |on| if on { st.settings.set("ai_provider", &name[..]); st.save_soon(); }); }
        row.addStretch(); inline(&v, row);
        self.feature(&v, "webapps", "Panel komunikatorów (Ctrl+Shift+K)", "Wiadomości obok przeglądanej strony. Zaznacz, które chcesz mieć:"); let have: Vec<String> = webapps(&self.st).iter().map(|x| x.at(0).s()).collect(); let r2 = QHBoxLayout::new(); let me = self.clone();
        for x in txt::WEBAPPS_DEFAULT().l().iter() { let (n, u) = (x.at(0).s(), x.at(1).s()); let c = todo(&n); c.setChecked(have.contains(&n)); r2.addWidget(c); c.on_toggled(bind!(me, |on| me.webapp(&n, &u, on))); }
        r2.addStretch(); inline(&v, r2); v.addStretch_i(1); ("AI i komunikatory", w)
    }
    fn webapp(&self, name: &str, url: &str, on: bool) {
        let l: List = webapps(&self.st).iter().filter(|x| x.at(0) != *name).map(|x| x.deep()).collect(); if on { l.push(list![name, url]); } let s = &self.st.settings; s.set("webapps", l);
        let known = s.sublist("webapps_known"); for n in txt::WEBAPPS_ADDED().l().strs() { if !known.has_str(&n) { known.push(n); } } self.st.save_soon(); self.b.build_picks();
    }
    fn p_done(&self) -> (&'static str, QWidget) {
        let (w, v) = page("Gotowe! Kilka rzeczy, które warto znać", ""); let g = QGridLayout::new(); g.setSpacing(12);
        for (i, (ic, ti, tx)) in [("search", "Ctrl+K – wszystko w jednym", "Polecenia, karty, historia i ustawienia – wpisz, czego szukasz."), ("split", "Podział ekranu", "Przeciągnij kartę na stronę – dwie albo trzy strony obok siebie."), ("external", "Szukanie w aplikacjach", "„yt koncert”, „sp lofi”, „tt @nazwa” wpisane w pasek adresu."),
            ("bookmark", "Zakładki", "Ctrl+Shift+B – menedżer, eksport i przeniesienie na inne urządzenie."), ("zoom", "Szukaj obrazem", "Ctrl+Shift+X – zaznacz fragment strony: Google Lens albo pytanie do AI."), ("window", "Profile", "Osobna Luna do pracy i domu – menu Luny → Karty i okna → Profil.")].into_iter().enumerate() { g.addWidget_Widget_i_i(card(ic, ti, tx).0, i as i64 / 2, i as i64 % 2); }
        v.addLayout(g); v.addSpacing(16); v.addWidget(lbl_wrap("Ten przewodnik otworzysz ponownie w menu Luny: Luna i dodatki → Pomoc i skróty. Tam są też regulamin, polityka prywatności i licencje. Luna jest darmowa (licencja GNU GPL v3) i dostarczana bez gwarancji.", "muted")); v.addStretch_i(1); ("Gotowe", w)
    }
}
