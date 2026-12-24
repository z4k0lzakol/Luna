//! Strony ustawień: Funkcje, Wygląd, Skróty, Karty i przestrzenie.
use crate::{hooks::*, kit::*, settings::SettingsDialog};
use luna_base::{is_default_browser, make_default_browser, odm, py_to_int, txt};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::rc::Rc;

/// Wiersz przełącznika funkcji; `extra` – dopisek do opisu.
pub(crate) fn feature_row(dlg: &SettingsDialog, id: &str, extra: &str) -> QWidget {
    let f = txt::FEATURES().get(id); let (st, k) = (dlg.store.clone(), id.to_owned());
    switch_row(&f.at(0).s(), &(f.at(1).s() + extra), dlg.store.feature(id), move |v| st.set_feature(&k, v))
}
const GROUPS: [(&str, &[&str]); 6] = [
    ("Wygląd i wygoda", &["animations", "window_animations", "ui_sounds", "focus_pomodoro", "dark_pages", "night_light", "calm", "tab_preview", "sidebars_start_hidden", "left", "right", "everywhere", "vertical_tabs", "workspaces"]),
    ("Pasek adresu i wyszukiwanie", &["app_keywords", "suggest", "suggest_net"]),
    ("Karty i strony", &["tab_drag_split", "link_peek", "later_tabs", "page_notes", "history_thumbs", "restore_tabs", "sleep_tabs", "instant_back", "battery_saver", "translate_offer", "text_rescue", "shelf", "board", "watch", "year", "page_map", "mixer", "trail", "tide", "spellcheck", "sponsorblock", "shortcuts"]),
    ("Prywatność i bezpieczeństwo", &["adblock", "privacy_report", "passwords", "autofill", "login_guard", "otp_offer"]),
    ("AI i komunikatory", &["assistant", "webapps"]),
    ("Aktualizacje", &["updates", "auto_update", "whats_new"])];

pub(crate) fn page_features(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Zarządzanie funkcjami", "Wyłączone moduły nie ładują zasobów ani nie wysyłają zapytań w tle. Zmiany zapisują się automatycznie."); let st = dlg.store.clone();
    if cfg!(windows) {   // domyślna przeglądarka
        section(&l, "Domyślna przeglądarka", ""); let db = main_btn(QPushButton::new_s("Ustaw jako domyślną")); let r = row("", " ", db); note(&r, "Domyślna przeglądarka", ""); add_row(&l, r); let stat = row_desc(&r);
        let refresh = move || {
            let on = dialog_hooks(|h| h.test.default_browser.get()).unwrap_or_else(is_default_browser);
            stat.setText(if on { "Luna jest Twoją domyślną przeglądarką – linki z innych programów otwierają się tutaj." } else {
                "Linki z poczty, komunikatorów i dokumentów otwierają się teraz w innej przeglądarce. Przycisk otworzy Ustawienia Windows – wybierz tam Lunę." });
            db.setVisible(!on);
        };
        db.on_clicked(move |_| { make_default_browser(); let nr = serial(stat.0); single_shot(4000, move || if serial(stat.0) == nr { refresh() }); });   // okno ustawień mogło zostać zamknięte, a adres zajęty przez inny obiekt
        refresh();
    }
    let feats = txt::FEATURES().d(); let listed = |f: &str| GROUPS.iter().any(|g| g.1.contains(&f));
    let mut groups: Vec<(&str, Vec<String>)> = GROUPS.iter().map(|g| (g.0, g.1.iter().map(|x| x.to_string()).collect())).collect();
    groups.push(("Inne", feats.keys().into_iter().filter(|f| !listed(f)).collect()));
    for (title, mut ids) in groups {
        ids.retain(|f| feats.has(f) && (f != "battery_saver" || has_battery()));   // stacjonarny – bez baterii
        if ids.is_empty() { continue; }
        section(&l, title, ""); for id in ids { add_row(&l, feature_row(dlg, &id, "")); }
    }
    crate::extras::tide_section(dlg, &l); section(&l, "Tłumaczenie i historia", "");
    let lc = QComboBox::new(); let langs = txt::LANGS().d(); let mut v: Vec<_> = langs.items().into_iter().map(|(k, n)| (fold(&n.s()), n.s(), k)).collect(); v.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, name, code) in v { lc.addItem_s_v(&name, &code[..].into()); }
    let t = st.settings.get("translate_target").s(); lc.setCurrentIndex(lc.findData(&(if langs.has(&t) { &t[..] } else { "pl" }).into()).max(0));
    let s = st.clone(); lc.on_currentIndexChanged(move |_| { s.settings.set("translate_target", V::from(lc.currentData())); s.save_soon(); });
    add_row(&l, row("Język tłumaczenia", "Na ten język Luna tłumaczy strony i zaznaczony tekst (z dowolnego języka).", in_column(lc)));
    add_row(&l, row("Historia", "Usuwa odwiedzone strony i sekcję „Ostatnie”.", push("Wyczyść historię przeglądania", move || st.clear_history()))); l.addStretch_i(1); scroll_page(&w)
}

pub(crate) fn page_look(dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Wygląd", "Tło jest grafiką wektorową (SVG) renderowaną w rozdzielczości ekranu – ostrą także na Retina/HiDPI. Skaluje się w trybie „cover”."); let (st, b) = (dlg.store.clone(), dlg.browser.clone());
    let combo = QComboBox::new();
    for (key, name) in [("stars", "Gwiazdy – czerń z poświatą i gwiazdami"), ("night", "Gładka czerń, strony w ramkach"), ("image", "Wektorowe – ukośne arkusze i poświata (ostre na HiDPI)"), ("gradient", "Gradient"), ("solid", "Jednolite czarne")] { combo.addItem_s_v(name, &key.into()); }
    combo.setCurrentIndex(combo.findData(&st.settings.get("bg").s_or("stars").into()).max(0));
    let (s, br) = (st.clone(), b.clone());
    combo.on_currentIndexChanged(move |_| {
        s.settings.set("bg", V::from(combo.currentData())); s.save_settings(); br.repaint_background();
        for o in windows_of(&br) { if o.window().0 != br.window().0 { o.repaint_background(); o.refresh_tab_frames(); } }   // ekran główny w ramce tylko w niektórych wyglądach
    });
    let sl = QSlider::new_Orientation(Qt::Orientation::Horizontal); sl.setRange(60, 235); sl.setValue(glass_alpha());
    let (s, br) = (st.clone(), b.clone()); sl.on_valueChanged(move |v| { set_glass_alpha(v); s.settings.set("glass", v); s.save_soon(); br.repaint_panels(); });
    section(&l, "Tło i panele", ""); let (r, v) = block("Tło", ""); v.addWidget(combo); add_row(&l, r); add_row(&l, row("Nieprzezroczystość paneli (szkło)", "", in_column(sl)));
    crate::moon::moon_section(dlg, &l); crate::extras::evening_section(dlg, &l);
    section(&l, "Ciemny tryb stron", ""); add_row(&l, feature_row(dlg, "dark_pages", " Skrót: Ctrl+Shift+D.")); let (r, v) = block("Strony bez ciemnego trybu", "");
    let ex = wlist(120); add_items(&ex, &st.settings.get("dark_except")); v.addWidget(ex);
    add_left(&v, push("Usuń zaznaczoną (ciemny tryb wróci)", move || { let it = ex.currentItem(); if !it.is_null() { b.set_dark_except(&it.text(), false); take_current(&ex); } })); add_row(&l, r); l.addStretch_i(1);
    scroll_page(&w)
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
pub(crate) fn page_keys(_dlg: &SettingsDialog) -> SmoothScroll {
    let (w, l) = page_box("Skróty klawiszowe i gesty", "Można je wyłączyć w Funkcje → Skróty klawiszowe i gesty myszy.");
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
    let (w, l) = page_box("Karty i przestrzenie", "Pionowe karty z grupami, przestrzenie robocze (np. Praca, Zakupy, Hobby), podział ekranu i usypianie nieaktywnych kart."); let (st, b) = (dlg.store.clone(), dlg.browser.clone());
    section(&l, "Karty", ""); for id in ["workspaces", "vertical_tabs", "restore_tabs", "sleep_tabs"].into_iter().chain(has_battery().then_some("battery_saver")) { add_row(&l, feature_row(dlg, id, "")); }
    let combo = QComboBox::new(); for m in [5i64, 15, 30, 60, 120] { combo.addItem_s_v(&format!("po {m} min bez używania"), &m.into()); }
    combo.setCurrentIndex(combo.findData(&py_to_int(&st.settings.get("sleep_after")).unwrap_or(15).into()).max(0));
    let s = st.clone(); combo.on_currentIndexChanged(move |_| { s.settings.set("sleep_after", V::from(combo.currentData())); s.save_soon(); });
    add_row(&l, row("Usypiaj karty", "", in_column(combo)));
    section(&l, "Przestrzenie i podział ekranu", ""); let (r, v) = block("Przestrzenie robocze", "Każda przestrzeń ma własne karty – nie mieszają się. Przełączasz je ikoną obok logo na pasku kart."); let lw = wlist(150);
    let br = b.clone();
    let fill = Rc::new(move || {
        lw.clear(); let tabs: Vec<String> = br.tabs().iter().map(|t| br.tab_info(t).ws).collect(); let cur = br.ws();
        for name in br.workspaces() { let n = tabs.iter().filter(|t| **t == name).count() as i64; lw.addItem_s(&format!("{name}  ·  {n} {}{}", odm(n, "karta", "karty", "kart"), if name == cur { "  (bieżąca)" } else { "" })); }
    });
    fill(); v.addWidget(lw);
    let act = |f: fn(&dyn DialogBrowser)| -> Box<dyn Fn()> { let (b, fill) = (b.clone(), fill.clone()); Box::new(move || { f(&*b); fill(); }) };
    button_row(&v, vec![("Nowa przestrzeń…", act(|b| b.new_ws())), ("Zmień nazwę bieżącej…", act(|b| b.rename_ws())), ("Usuń bieżącą", act(|b| b.delete_ws()))]); add_row(&l, r);
    add_row(&l, row("Podział ekranu", "Ctrl+\\ albo prawy klik na karcie → Podziel ekran: dwie strony obok siebie w jednej karcie.", Nil)); l.addStretch_i(1);
    scroll_page(&w)
}
