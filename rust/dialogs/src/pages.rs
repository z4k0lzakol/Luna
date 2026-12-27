//! Strony ustawień. Najczęstsze opcje od razu, rzadsze pod „Więcej opcji”.
use crate::{backup::BackupDialog, extras, hooks::*, import::ImportDialog, kit::*, moon::moon_section, problem::ProblemDialog, settings::{SettingsDialog, part}, tour::LunaTour};
use luna_base::{Located, country, country_name, language, open_location_settings, system_languages, COUNTRIES, current_engine, is_default_browser, make_default_browser, odm, py_to_int, txt};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::rc::Rc;

/// Krótkie nazwy i opisy funkcji w ustawieniach; pełny opis z `txt::FEATURES` jest w dymku i w wyszukiwarce.
const SHORT: &[(&str, &str, &str)] = &[
    ("restore_tabs", "Przywracaj karty", "Po uruchomieniu wracają karty z ostatniego razu."), ("translate_offer", "Proponuj tłumaczenie", "Gdy strona jest w innym języku. Tekst trafia do Tłumacza Google dopiero po kliknięciu."), ("spellcheck", "Sprawdzaj pisownię", "Podkreśla błędy w polach tekstowych, po polsku i po angielsku."),
    ("whats_new", "Pokazuj „Co nowego”", "Lista zmian, raz po każdej aktualizacji."),
    ("dark_pages", "Ciemny tryb stron", "Jasne strony w ciemnych kolorach. Skrót: Ctrl+Shift+D."), ("night_light", "Nocne światło", "Cieplejsze kolory stron po zachodzie słońca."), ("calm", "Spokojny ekran", "Po kilku minutach bez ruchu ekran przygasa i wschodzi Księżyc."),
    ("left", "Lewy panel", "Widgety po lewej stronie."), ("right", "Prawy panel", "Widgety po prawej stronie."), ("sidebars_start_hidden", "Schowane na starcie", "Wysuwa je przycisk widgetów albo uchwyt przy krawędzi."), ("everywhere", "Panele także na stronach", "Nie tylko na ekranie głównym."), ("markets", "Notowania i kursy walut", "Widgety giełdy, krypto i przelicznik. Wyłączone: brak zapytań o notowania."),
    ("animations", "Animacje", "Ruch paneli, kart i elementów Luny."), ("window_animations", "Animacje okien", "Otwieranie i zamykanie okien oraz ruch przełączników. Wymaga włączonych animacji."), ("ui_sounds", "Dźwięki", "Ciche dźwięki kart, paneli i przycisków."),
    ("vertical_tabs", "Karty po lewej", "Lista kart z boku zamiast paska u góry."), ("tab_preview", "Podgląd po najechaniu", "Miniatura strony nad kartą."), ("tab_drag_split", "Dzielenie przeciąganiem", "Upuść kartę na stronę, żeby podzielić ekran."), ("later_tabs", "Karty na później", "Odłożona karta wraca z przypomnieniem o wybranej porze."), ("workspaces", "Przestrzenie", "Osobne zestawy kart, na przykład Praca i Dom."),
    ("sleep_tabs", "Usypiaj nieużywane karty", "Zwalnia pamięć i oszczędza baterię. Karty z dźwiękiem działają dalej."), ("battery_saver", "Oszczędzaj baterię", "Na baterii karty usypiają się po 5 minutach, a filmy w tle zatrzymują się."), ("instant_back", "Błyskawiczne „Wstecz”", "Szybszy powrót, ale około 50–100 MB pamięci więcej za każdą stronę."), ("link_peek", "Podgląd linku", "Shift i kliknięcie otwiera link bez nowej karty."),
    ("suggest", "Podpowiedzi z Luny", "Historia, kafelki i otwarte karty. Bez sieci."), ("suggest_inline", "Dopełnianie adresów", "Po pierwszych literach dopisuje adres strony, którą często otwierasz."), ("suggest_net", "Podpowiedzi z sieci", "Wpisywany tekst trafia do wyszukiwarki. Nigdy z okien prywatnych."), ("app_keywords", "Skróty aplikacji", "Wpisz „yt koncert”, żeby od razu szukać na YouTube. Lista jest w dziale Skróty."),
    ("adblock", "Blokuj reklamy i śledzenie", "Wbudowana blokada, bez wtyczek."), ("sponsorblock", "Pomijaj wstawki sponsorowane", "W filmach na YouTube, według otwartej bazy SponsorBlock. Wysyłane są tylko 4 znaki skrótu filmu."), ("login_guard", "Ostrzegaj przed fałszywymi stronami", "Gdy strona udaje bank albo inny serwis, na który się logujesz."),
    ("privacy_report", "Raport prywatności", "Raz w tygodniu, ile Luna zablokowała."), ("history_thumbs", "Miniatury w historii", "Małe zrzuty stron zostają tylko na tym komputerze."),
    ("passwords", "Zapisuj hasła", "Luna pyta po zalogowaniu i sama wypełnia formularz."), ("autofill", "Karty, adresy i formularze", "Luna pyta, czy zapisać. Kodu CVC nigdy nie zapisuje."), ("otp_offer", "Podpowiadaj kody 2FA", "Gdy strona prosi o kod, a jej klucz jest w sejfie."),
    ("shelf", "Półka", "Odłóż obraz, tekst, link albo plik na bok i wyjmij na innej stronie."), ("board", "Tablica", "Obrazy, cytaty i notatki na jeden temat."), ("page_notes", "Notatki do stron", "Krótka notatka przypięta do strony."), ("text_rescue", "Ratunek tekstu", "Dłuższy wpis z formularza nie przepada. Zaszyfrowany, znika po 24 godzinach."),
    ("watch", "Obserwowanie stron", "Luna da znać, gdy zmieni się cena, termin albo ocena."), ("page_map", "Mapa strony", "Nagłówki i zakreślenia przy prawej krawędzi."), ("mixer", "Mikser", "Osobna głośność każdej karty."), ("trail", "Szlak", "Droga między stronami jako gwiazdozbiór."), ("tide", "Przypływ", "Dzienny limit czasu dla wybranych stron."),
    ("assistant", "Asystent AI", "Asystent obok przeglądanej strony. Skrót: Ctrl+J."), ("webapps", "Komunikatory", "WhatsApp, Messenger i inne strony w panelu z boku (Ctrl+Shift+K)."), ("year", "Rok w Lunie", "Podsumowanie roku i miesięcy, liczone tylko na tym komputerze."), ("your_night", "Twoja noc", "Księżyc z wybranego dnia i plakat do zapisania."), ("curtain", "Kurtyna", "Chowa resztę kart i powiadomienia, gdy udostępniasz ekran. Skrót: Ctrl+Alt+K."), ("consent", "Ciasteczka bez pytania", "Luna sama odmawia zgody na reklamy i śledzenie. Nigdy jej nie udziela."),
    ("live_tiles", "Żywe kafelki", "Kawałek strony na ekranie głównym, zawsze świeży."), ("recall", "Szukanie w treści stron", "Znajdź przeczytaną stronę po kilku słowach. Tekst zostaje zaszyfrowany na tym komputerze."), ("focus_pomodoro", "Pomodoro włącza skupienie", "Start pracy w widgecie chowa karty, panele i powiadomienia."),
    ("shortcuts", "Skróty i gesty", "Wyłącz, jeśli przeszkadzają innym programom.")];

/// Wiersz przełącznika funkcji.
pub(crate) fn feature_row(dlg: &SettingsDialog, id: &str) -> QWidget {
    let f = txt::FEATURES().get(id); let (st, k) = (dlg.store.clone(), id.to_owned()); let (name, long) = (f.at(0).s(), f.at(1).s()); let (t, d) = SHORT.iter().find(|x| x.0 == id).map_or((&name[..], &long[..]), |x| (x.1, x.2));
    let r = switch_row(t, d, dlg.store.feature(id), move |v| st.set_feature(&k, v)); if long != d { r.setToolTip(&format!("<p>{long}</p>")); set_attr(&r, "_szukaj", format!("{name} {long}")); } r
}
pub(crate) fn feats(dlg: &SettingsDialog, l: &QVBoxLayout, ids: &[&str]) { for id in ids { if *id != "battery_saver" || has_battery() { add_row(l, feature_row(dlg, id)); } } }   // stacjonarny – bez baterii
fn finish(w: QWidget, l: QVBoxLayout) -> SmoothScroll { l.addStretch_i(1); scroll_page(&w) }
/// Zamyka ustawienia, a potem otwiera inne okno.
fn then(dlg: &SettingsDialog, f: impl Fn(&Br) + 'static) -> impl Fn() + 'static { let (w, b, f) = (dlg.w, dlg.browser.clone(), Rc::new(f)); move || { w.accept(); let (b, f) = (b.clone(), f.clone()); single_shot(120, move || if alive(b.window().0) { f(&b); }); } }

pub(crate) fn page_general(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Ogólne", "Start, język i Twoje dane. Zmiany zapisują się same."); let st = dlg.store.clone(); section(&l, "Start", "");
    if cfg!(windows) {   // domyślna przeglądarka
        let db = main_btn(QPushButton::new_s("Ustaw")); let r = row("Domyślna przeglądarka", " ", db); add_row(&l, r); let stat = row_desc(&r);
        let refresh = move || {
            let on = dialog_hooks(|h| h.test.default_browser.get()).unwrap_or_else(is_default_browser);
            stat.setText(if on { "Linki z innych programów otwierają się w Lunie." } else { "Linki z poczty i komunikatorów otwierają się w innej przeglądarce. Przycisk otworzy Ustawienia Windows – wybierz tam Lunę." });
            db.setVisible(!on);
        };
        db.on_clicked(move |_| { make_default_browser(); let nr = serial(stat.0); single_shot(4000, move || if serial(stat.0) == nr { refresh() }); });   // okno ustawień mogło zostać zamknięte, a adres zajęty przez inny obiekt
        refresh();
    }
    feats(dlg, &l, &["restore_tabs"]); region_rows(dlg, &l);
    let lc = QComboBox::new(); let langs = txt::LANGS().d(); let mut v: Vec<_> = langs.items().into_iter().map(|(k, n)| (fold(&n.s()), n.s(), k)).collect(); v.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, name, code) in v { lc.addItem_s_v(&name, &code[..].into()); }
    let t = st.settings.get("translate_target").s(); lc.setCurrentIndex(lc.findData(&(if langs.has(&t) { t } else { language() })[..].into()).max(0));
    let s = st.clone(); lc.on_currentIndexChanged(move |_| { s.settings.set("translate_target", V::from(lc.currentData())); s.save_soon(); });
    add_row(&l, row("Język tłumaczenia", "Na ten język Luna tłumaczy strony i zaznaczony tekst.", in_column(lc))); feats(dlg, &l, &["translate_offer", "spellcheck"]);
    section(&l, "Twoje dane", ""); add_row(&l, row("Kopia zapasowa", "Zapisz albo wczytaj ustawienia, zakładki i hasła z pliku.", push("Otwórz…", then(dlg, |b| { BackupDialog::new(b).exec(); }))));
    add_row(&l, row("Import z innej przeglądarki", "Hasła, zakładki i historia z Brave, Chrome, Edge i innych.", push("Importuj…", then(dlg, |b| { ImportDialog::new(b).exec(); }))));
    more(&l, "Więcej opcji", |l| feats(dlg, l, &["whats_new"])); finish(w, l)
}

/// Język stron, region i lokalizacja urządzenia.
fn region_rows(dlg: &SettingsDialog, l: &QVBoxLayout) {
    let st = dlg.store.clone(); section(l, "Język i region", ""); let langs = txt::LANGS().d(); let mut v: Vec<_> = langs.items().into_iter().map(|(k, n)| (fold(&n.s()), n.s(), k.to_string())).collect(); v.sort_by(|a, b| a.0.cmp(&b.0));
    let pick = |key: &'static str, auto: &str, all: Vec<(String, String)>| {
        let c = QComboBox::new(); c.addItem_s_v(auto, &"".into()); for (code, n) in all { c.addItem_s_v(&n, &code[..].into()); } c.setCurrentIndex(c.findData(&st.settings.get(key).s()[..].into()).max(0));
        let s = st.clone(); c.on_currentIndexChanged(move |_| s.set_region(key, &V::from(c.currentData()).s())); c
    };
    let sys = system_languages().first().map(|x| x.split('-').next().unwrap_or("").to_owned()).unwrap_or_default(); let auto = langs.get(&sys).s();
    let lang = pick("lang", &if auto.is_empty() { "Automatycznie".into() } else { format!("Automatycznie ({auto})") }, v.into_iter().map(|x| (x.2, x.1)).collect());
    add_row(l, row("Język stron", "Strony i wyniki wyszukiwania w tym języku, jeśli go mają. Otwarte strony trzeba odświeżyć.", in_column(lang)));
    let reg = pick("country", "Automatycznie", COUNTRIES.iter().map(|x| (x.0.to_owned(), x.1.to_owned())).collect()); let text = { let st = st.clone(); move || if st.settings.get("country").truthy() { "Wyniki wyszukiwania dla tego kraju.".to_owned() } else { format!("Teraz: {}. Zmienia się razem z lokalizacją.", country_name(&country())) } };
    let r = row("Region", &text(), in_column(reg)); let rd = row_desc(&r); add_row(l, r); { let t = text.clone(); reg.on_currentIndexChanged(move |_| rd.setText(&t())); }
    let now = { let st = st.clone(); move || { let n = st.geo_place().get("name").s(); if n.is_empty() { "Pogoda, region i Nocne światło dopasują się do miejsca, w którym jesteś.".to_owned() } else { format!("Teraz: {n}. Do serwisów trafia miejsce z dokładnością do około kilometra.") } } };
    let sw: Rc<std::cell::Cell<QCheckBox>> = Rc::new(std::cell::Cell::new(QCheckBox::null())); let desc = Rc::new(std::cell::Cell::new(QLabel::null())); let nr = Rc::new(std::cell::Cell::new(0));
    let c = luna_ui::switch(st.geo_on(), { let (s, d, sw, now, text, nr) = (st.clone(), desc.clone(), sw.clone(), now.clone(), text.clone(), nr.clone()); move |on| {
        if on == s.geo_on() { return; } s.set_geo(on); let (d, w, now, text, s2) = (d.get(), sw.get(), now.clone(), text.clone(), s.clone()); if !on { d.setText(&now()); rd.setText(&text()); return; }
        d.setText("Ustalam lokalizację…"); let id = serial(d.0); let nr = nr.clone(); nr.set(nr.get() + 1); let n = nr.get();
        s.locate(move |r| {
            if r == Located::Denied { s2.set_geo(false); } if serial(d.0) != id || nr.get() != n { return; }   // ustawienia już zamknięte albo przełącznik zmieniony
            match r { Located::Ok => { d.setText(&now()); rd.setText(&text()); } Located::Failed => d.setText("Nie udało się teraz ustalić lokalizacji. Luna spróbuje znowu po uruchomieniu."), Located::Denied => { w.setChecked(false); d.setText("System nie pozwala Lunie na lokalizację. Włącz ją w ustawieniach prywatności systemu i spróbuj ponownie."); open_location_settings(); } }
        });
    } }); sw.set(c); let r = row("Lokalizacja urządzenia", &now(), c); set_attr(&r, "_szukaj", "gdzie jestem miejsce położenie gps pogoda strony".to_owned()); desc.set(row_desc(&r)); add_row(l, r);
}

pub(crate) fn page_look(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Wygląd", "Księżyc, kolory, panele, animacje i dźwięki."); let (st, b) = (dlg.store.clone(), dlg.browser.clone()); moon_section(dlg, &l);
    let combo = QComboBox::new();
    for (key, name) in [("stars", "Gwiazdy"), ("night", "Gładka czerń"), ("image", "Wektorowe"), ("gradient", "Gradient"), ("solid", "Jednolite czarne")] { combo.addItem_s_v(name, &key.into()); }
    combo.setCurrentIndex(combo.findData(&st.settings.get("bg").s_or("stars").into()).max(0));
    let (s, br) = (st.clone(), b.clone());
    combo.on_currentIndexChanged(move |_| {
        s.settings.set("bg", V::from(combo.currentData())); s.save_settings(); br.repaint_background();
        for o in windows_of(&br) { if o.window().0 != br.window().0 { o.repaint_background(); o.refresh_tab_frames(); } }   // ekran główny w ramce tylko w niektórych wyglądach
    });
    section(&l, "Kolory i światło", ""); add_row(&l, row("Tło", "Tło okna i ekranu głównego. Przy gładkiej czerni strony są w ramkach.", in_column(combo))); feats(dlg, &l, &["dark_pages"]); extras::evening_rows(dlg, &l);
    let sl = QSlider::new_Orientation(Qt::Orientation::Horizontal); sl.setRange(60, 235); sl.setValue(glass_alpha());
    let (s, br) = (st.clone(), b.clone()); sl.on_valueChanged(move |v| { set_glass_alpha(v); s.settings.set("glass", v); s.save_soon(); br.repaint_panels(); });
    section(&l, "Panele z widgetami", ""); feats(dlg, &l, &["left", "right", "sidebars_start_hidden"]); add_row(&l, row("Nieprzezroczystość paneli", "Im dalej w lewo, tym więcej tła widać przez panel.", in_column(sl)));
    let vol = QSlider::new_Orientation(Qt::Orientation::Horizontal); vol.setRange(0, 100); vol.setValue(py_to_int(&st.settings.get("ui_volume")).unwrap_or(60)); let s = st.clone();
    let text = |x: i64| format!("{x}%"); section(&l, "Ruch i dźwięk", ""); feats(dlg, &l, &["animations", "ui_sounds"]); let r = row("Głośność dźwięków", &text(vol.value()), in_column(vol)); let vl = row_desc(&r); add_row(&l, r);
    vol.on_valueChanged(move |x| { s.settings.set("ui_volume", x); s.save_soon(); vl.setText(&text(x)); }); vol.on_sliderReleased(|| ui_sound("pop2", 1.0, 0));   // podgląd głośności
    more(&l, "Więcej opcji", |l| {
        feats(dlg, l, &["everywhere", "markets", "window_animations"]); let (r, v) = block("Strony bez ciemnego trybu", "Dodasz je w menu Luny: Więcej dla tej strony.");
        let ex = wlist(120); add_items(&ex, &st.settings.get("dark_except")); v.addWidget(ex);
        add_left(&v, push("Usuń zaznaczoną (ciemny tryb wróci)", move || { let it = ex.currentItem(); if !it.is_null() { b.set_dark_except(&it.text(), false); take_current(&ex); } })); add_row(l, r);
    });
    finish(w, l)
}

pub(crate) fn page_search(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Wyszukiwanie", "Wyszukiwarka i podpowiedzi w pasku adresu."); let st = dlg.store.clone();
    let c = QComboBox::new(); for (n, url) in txt::ENGINES().d().items() { c.addItem_Icon_s_v(&mini_icon(&n, &url.s()), &n, &n[..].into()); } c.setCurrentIndex(c.findData(&current_engine()[..].into()).max(0));
    c.on_currentIndexChanged(move |_| st.set_engine(&V::from(c.currentData()).s()));
    section(&l, "Pasek adresu", ""); add_row(&l, row("Wyszukiwarka", "Używana w pasku adresu i na ekranie głównym.", in_column(c))); feats(dlg, &l, &["suggest", "suggest_inline", "suggest_net", "app_keywords"]); section(&l, "Przeczytane strony", ""); feats(dlg, &l, &["recall"]); recall_row(dlg, &l); finish(w, l)
}
/// Ile tekstu stron Luna pamięta i przycisk, który go usuwa.
fn recall_row(dlg: &SettingsDialog, l: &QVBoxLayout) {
    let m = luna_secure::recall::reads(); let text = move || { let n = m.len() as i64; if n == 0 { "Nic nie jest zapamiętane. Banki, poczta, rozmowy i karty prywatne są zawsze pomijane.".to_owned() } else { format!("{n} {}, {:.1} MB. Banki, poczta, rozmowy i karty prywatne są zawsze pomijane.", odm(n, "strona", "strony", "stron"), (m.bytes() as f64 / 1_048_576.0).max(0.1)).replacen('.', ",", 1) } };
    let b = QPushButton::new_s("Wyczyść…"); let r = row("Zapamiętany tekst", &text(), b); add_row(l, r); let d = row_desc(&r); b.setEnabled(!luna_secure::recall::reads().is_empty()); let w = dlg.w;
    b.on_clicked(move |_| if luna_confirm(w, "Wyczyścić zapamiętany tekst stron?", "Luna zapomni treść przeczytanych stron. Historia i zakładki zostaną. Tej operacji nie można cofnąć.", "Wyczyść", "trash") { luna_secure::recall::reads().clear(); d.setText(&text()); b.setEnabled(false); });
}

pub(crate) fn page_extras(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Dodatki", "Włącz tylko to, czego używasz. Wyłączone dodatki niczego nie wczytują.");
    section(&l, "Zbieranie i notowanie", ""); feats(dlg, &l, &["shelf", "board", "page_notes", "text_rescue"]); section(&l, "Strony i dźwięk", ""); feats(dlg, &l, &["watch", "live_tiles", "page_map", "mixer", "curtain", "trail"]);
    section(&l, "Panele z boku", ""); let d = dlg.clone(); add_row(&l, row("Asystent AI", "Wybór asystentów, ich kolejność i LunaAI na Twoim kluczu API.", push("Ustaw…", bind!(d, | | d.show_page("ai"))))); feats(dlg, &l, &["webapps"]); section(&l, "Limit czasu", ""); feats(dlg, &l, &["tide"]); extras::tide_rows(dlg, &l);
    more(&l, "Więcej opcji", |l| { feats(dlg, l, &["year", "your_night", "focus_pomodoro"]); let all = txt::FEATURES().d().keys(); for id in all.iter().filter(|f| !PLACED.contains(&&f[..])) { add_row(l, feature_row(dlg, id)); } }); finish(w, l)
}
/// Funkcje, które mają już swoje miejsce; nowa funkcja spoza listy sama trafi do „Dodatki → Więcej opcji”.
const PLACED: &[&str] = &["restore_tabs", "translate_offer", "spellcheck", "whats_new", "dark_pages", "night_light", "calm", "left", "right", "sidebars_start_hidden", "everywhere", "markets", "animations", "window_animations", "ui_sounds", "vertical_tabs", "tab_preview", "tab_drag_split", "later_tabs", "workspaces", "sleep_tabs", "battery_saver",
    "instant_back", "link_peek", "suggest", "suggest_inline", "suggest_net", "app_keywords", "adblock", "sponsorblock", "login_guard", "privacy_report", "history_thumbs", "passwords", "autofill", "otp_offer", "shelf", "board", "page_notes", "text_rescue", "watch", "page_map", "mixer", "trail", "tide", "assistant", "webapps", "year", "your_night", "curtain", "consent", "live_tiles", "recall", "focus_pomodoro", "shortcuts", "updates", "auto_update"];

pub(crate) fn page_devices(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Urządzenia", "Telefon, inne komputery i synchronizacja."); for id in ["devices", "sync"] { if let Some(p) = part(dlg, id) { l.addWidget(p); } } finish(w, l)
}
pub(crate) fn page_about(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("O Lunie", "Wersja, aktualizacje i pomoc."); section(&l, "Luna", ""); let (dw, b) = (dlg.w, dlg.browser.clone());
    add_row(&l, row(&format!("Luna {}", txt::VERSION), "Autor: Kasper Stęclik. Wolne oprogramowanie na licencji GNU GPL v3.", push("Szczegóły…", move || { let b = b.clone(); let d = about_dialog(dw, move |u| { b.open_url_new_tab(u); dw.accept(); }); d.exec(); d.w.deleteLater(); })));
    if let Some(p) = part(dlg, "updates") { l.addWidget(p); }
    section(&l, "Pomoc", ""); add_row(&l, row("Przewodnik", "Krótko o tym, co gdzie jest.", push("Otwórz", then(dlg, |b| { LunaTour::open(b); })))); add_row(&l, row("Zgłoś problem", "Opisz, co nie działa.", push("Zgłoś…", then(dlg, |b| { ProblemDialog::new(b).exec(); })))); finish(w, l)
}

type Keys = &'static [(&'static str, &'static str)];
const KEYS: [(&str, Keys); 5] = [
    ("Karty", &[("Ctrl + T", "Nowa karta"), ("Ctrl + W", "Zamknij kartę"), ("Ctrl + Shift + T", "Przywróć zamkniętą kartę"), ("Ctrl + Tab / Ctrl + Shift + Tab", "Następna / poprzednia karta"),
        ("Ctrl + Shift + Spacja", "Szukaj w kartach"), ("Ctrl + Shift + G", "Dodaj kartę do grupy"), ("Ctrl + Shift + A / klik w logo", "Lista kart i grup"), ("Ctrl + \\", "Podział ekranu"),
        ("Środkowy przycisk na karcie", "Zamyka kartę"), ("Środkowy przycisk na pustym pasku", "Nowa karta")]),
    ("Strona", &[("F5 / Ctrl + R", "Odśwież kartę lub widgety"), ("Ctrl + F", "Znajdź na stronie"), ("Ctrl + + / − / 0", "Powiększenie"), ("F9", "Tryb czytania"), ("Ctrl + Shift + L", "Przetłumacz stronę / pokaż oryginał"),
        ("Ctrl + Shift + D", "Ciemny tryb stron"), ("Ctrl + Shift + O", "Dodaj do „Do przeczytania”"), ("Ctrl + Shift + S", "Zrzut fragmentu strony"), ("Ctrl + Shift + X", "Szukaj obrazem"), ("Ctrl + Shift + P", "Obraz w obrazie"),
        ("Ctrl + P", "Drukuj"), ("Ctrl + S", "Zapisz stronę")]),
    ("Szukanie i panele", &[("Ctrl + L", "Pasek adresu"), ("Ctrl + K", "Paleta poleceń: polecenia, karty, historia, ustawienia"), ("Ctrl + J", "Asystent AI"), ("Ctrl + Shift + E", "Rynek Widgetów")]),
    ("Okna i dane", &[("Ctrl + N / Ctrl + Shift + N", "Nowe okno / okno prywatne"), ("F11", "Pełny ekran"), ("Ctrl + ,", "Ustawienia"), ("Ctrl + H", "Historia"), ("Ctrl + Shift + Y", "Pobrane pliki"), ("Ctrl + Shift + B", "Menedżer zakładek"),
        ("Ctrl + Shift + Del", "Usuń dane przeglądania")]),
    ("Narzędzia", &[("Shift + Esc", "Menedżer zadań"), ("F12 / Ctrl + U", "Narzędzia deweloperskie / źródło strony")])];
pub(crate) fn page_keys(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Skróty", "Klawisze, gesty myszy i skróty aplikacji."); section(&l, "Klawisze i gesty", ""); feats(dlg, &l, &["shortcuts"]);
    let line = |k: &str, d: &str| {
        let r = QWidget::new(); r.setObjectName(b"clear"); let h = QHBoxLayout::new_Widget(r); h.setContentsMargins(16, 10, 16, 10); h.setSpacing(16);
        let key = lbl_wrap(k, "h3"); key.setFixedWidth(260); h.addWidget(key); h.addWidget_Widget_i(lbl_wrap(d, "muted2"), 1); note(&r, d, k); add_row(&l, r);
    };
    for (t, keys) in KEYS { section(&l, t, ""); for (k, d) in keys { line(k, d); } }
    section(&l, "Wyszukiwanie w aplikacjach (pasek adresu)", "Wpisz skrót i spację, potem szukany tekst – np. „yt koncert”, „sp lofi”, „ig #morze”, „tt @nazwa”. Sam skrót otwiera aplikację.");
    let mut keys: Vec<(String, Vec<String>)> = vec![];
    for (k, app) in txt::APP_KEYWORDS().d().items() { let app = app.s(); if *k != *app { match keys.iter_mut().find(|x| x.0 == app) { Some(x) => x.1.push(k.to_string()), None => keys.push((app, vec![k.to_string()])) } } }
    let apps = txt::APPS(); for (app, ks) in keys { line(&ks.join("  /  "), &apps.get(&app).at(0).s()); }
    l.addStretch_i(1); scroll_page(&w)
}

pub(crate) fn page_tabs(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Karty", "Pasek kart, przestrzenie, podział ekranu i usypianie."); let (st, b) = (dlg.store.clone(), dlg.browser.clone());
    section(&l, "Pasek kart", ""); feats(dlg, &l, &["vertical_tabs", "tab_preview", "tab_drag_split", "later_tabs"]); section(&l, "Pamięć i bateria", ""); feats(dlg, &l, &["sleep_tabs"]);
    let combo = QComboBox::new(); for m in [5i64, 15, 30, 60, 120] { combo.addItem_s_v(&format!("po {m} min bez używania"), &m.into()); }
    combo.setCurrentIndex(combo.findData(&py_to_int(&st.settings.get("sleep_after")).unwrap_or(15).into()).max(0));
    let s = st.clone(); combo.on_currentIndexChanged(move |_| { s.settings.set("sleep_after", V::from(combo.currentData())); s.save_soon(); });
    add_row(&l, row("Kiedy usypiać", "", in_column(combo)));
    section(&l, "Przestrzenie i podział ekranu", ""); feats(dlg, &l, &["workspaces"]); let (r, v) = block("Twoje przestrzenie", "Każda przestrzeń ma własne karty – nie mieszają się. Przełączasz je ikoną obok logo na pasku kart."); let lw = wlist(150);
    let br = b.clone();
    let fill = Rc::new(move || {
        lw.clear(); let tabs: Vec<String> = br.tabs().iter().map(|t| br.tab_info(t).ws).collect(); let cur = br.ws();
        for name in br.workspaces() { let n = tabs.iter().filter(|t| **t == name).count() as i64; lw.addItem_s(&format!("{name}  ·  {n} {}{}", odm(n, "karta", "karty", "kart"), if name == cur { "  (bieżąca)" } else { "" })); }
    });
    fill(); v.addWidget(lw);
    let act = |f: fn(&dyn DialogBrowser)| -> Box<dyn Fn()> { let (b, fill) = (b.clone(), fill.clone()); Box::new(move || { f(&*b); fill(); }) };
    button_row(&v, vec![("Nowa przestrzeń…", act(|b| b.new_ws())), ("Zmień nazwę bieżącej…", act(|b| b.rename_ws())), ("Usuń bieżącą", act(|b| b.delete_ws()))]); add_row(&l, r);
    add_row(&l, row("Podział ekranu", "Ctrl+\\ albo prawy klik na karcie → Podziel ekran: dwie strony obok siebie w jednej karcie.", Nil)); more(&l, "Więcej opcji", |l| feats(dlg, l, &["battery_saver", "instant_back", "link_peek"])); finish(w, l)
}
#[cfg(test)]
mod t {
    use super::*;
    /// Każda funkcja ma miejsce w ustawieniach, a każdy krótki opis odpowiada istniejącej funkcji.
    #[test] fn nic_nie_zginelo() {
        let all = txt::FEATURES().d(); for f in all.keys() { assert!(PLACED.contains(&&f[..]), "{f} bez miejsca"); } for f in PLACED { assert!(all.has(f), "{f} nie istnieje"); }
        for s in SHORT { assert!(all.has(s.0), "{}", s.0); } let src = include_str!("pages.rs"); let src = &src[..src.find("const PLACED").unwrap()].to_owned(); let rest = [&src[src.find("pub(crate) fn page_general").unwrap()..], include_str!("extras.rs"), include_str!("ai.rs"), include_str!("privacy.rs"), include_str!("passwords.rs"), &include_str!("pages.rs")[include_str!("pages.rs").find("type Keys").unwrap()..include_str!("pages.rs").find("#[cfg(test)]").unwrap()]].concat();
        for f in PLACED.iter().filter(|f| !["updates", "auto_update"].contains(f)) { assert!(rest.contains(&format!("\"{f}\"")), "{f} nie jest na żadnej stronie"); }
    }
}
