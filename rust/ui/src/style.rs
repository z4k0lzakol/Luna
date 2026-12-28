//! Styl programu (`full_style`), obrazki potrzebne w stylu i czcionki zapisane lokalnie.
use crate::ext::*;
use luna_base::{font_dir, icons_dir, txt};
use luna_core::qt::*;
use std::{cell::Cell, path::Path};
unsafe extern "C" { fn u_fallback_fonts(); fn u_read_fonts(); }

/// Ścieżka z ukośnikami `/` (jak `Path.as_posix()`), tak jak wymaga tego QSS.
pub fn posix(p: &Path) -> String { let s = p.to_string_lossy().into_owned(); if cfg!(windows) { s.replace('\\', "/") } else { s } }
fn save(pm: &QPixmap, f: &Path) { pm.save_s_s(&f.to_string_lossy(), "PNG"); }

/// Mała strzałka ▾ dla przycisków z menu (zapisywana raz jako PNG, bo QSS wymaga pliku).
pub fn chevron_path() -> String {
    let dir = icons_dir(); let f = dir.join("_chevron.png");
    if !f.exists() && (dir.is_dir() || std::fs::create_dir(&dir).is_ok()) {
        let pm = clear_pixmap(20, 20); let p = Pt::aa(&pm); p.setPen_Pen(&round_pen(&col("#9a9a9a"), 2.2)); p.polyline(&[(5., 8.), (10., 13.), (15., 8.)]); drop(p); save(&pm, &f);
    }
    posix(&f)
}
/// Przełącznik On/Off i okrągłe pole wyboru – rysowane raz do PNG (QSS potrzebuje plików). Zwraca (nazwa, ścieżka).
pub fn ui_images() -> Vec<(&'static str, String)> {
    let dir = icons_dir(); let mut out = vec![];
    if !dir.is_dir() && std::fs::create_dir(&dir).is_err() { return out; }
    for (name, w, h) in [("sw_off", 36, 20), ("sw_on", 36, 20), ("ck_off", 20, 20), ("ck_on", 20, 20)] {
        let f = dir.join(format!("_{name}.png"));
        if !f.exists() {
            let pm = clear_pixmap(w, h); let p = Pt::aa(&pm); p.no_pen(); let r = h as f64 / 2.0;
            match name {
                "sw_on" | "sw_off" => {
                    let on = name == "sw_on";
                    p.brush(if on { "#ececec" } else { "#3a3a3a" }); p.drawRoundedRect_i_i_i_i_f_f(0, 0, w, h, r, r);
                    p.brush(if on { "#111111" } else { "#bdbdbd" }); p.drawEllipse_PointF_f_f(&pf(if on { w - 10 } else { 10 } as f64, r), 7.0, 7.0);
                }
                "ck_on" => { p.brush("#ececec"); p.drawEllipse_i_i_i_i(1, 1, w - 2, h - 2); p.setPen_Pen(&round_pen(&col("#111111"), 2.0)); p.polyline(&[(6., 10.5), (9., 13.5), (14., 7.)]); }
                _ => { p.setPen_Pen(&pen(&col("#5a5a5a"), 1.6)); p.setBrush_BrushStyle(Qt::BrushStyle::NoBrush); p.drawEllipse_i_i_i_i(2, 2, w - 4, h - 4); }
            }
            drop(p); save(&pm, &f);
        }
        out.push((name, posix(&f)));
    }
    out
}
/// Cały styl programu ze ścieżkami obrazków.
pub fn full_style() -> String {
    let have = |f: &str| cfg!(windows) && font_dir().join(f).is_file(); OWN.set((have("Inter.ttf"), have("PlayfairDisplay.ttf")));   // także po pobraniu czcionek w trakcie pracy
    let mut s = txt::STYLE.replace("%CHEV%", &chevron_path()); let imgs = ui_images(); if OWN.get().0 { s = s.replace(SANS, "\"Inter\""); } if OWN.get().1 { s = s.replace(SERIF, "\"Playfair Display\""); }
    for (tok, key) in [("%SWOFF%", "sw_off"), ("%SWON%", "sw_on"), ("%CKOFF%", "ck_off"), ("%CKON%", "ck_on")] { s = s.replace(tok, imgs.iter().find(|i| i.0 == key).map_or("", |i| &i.1)); }
    s
}
// Czcionki Luny: jedna nazwa, gdy plik jest na miejscu; lista zapasowych tylko bez niego (dlaczego – cpp/dodatki.cpp, u_fallback_fonts).
const SANS: &str = r#""Inter","Segoe UI","Roboto","Noto Sans",sans-serif"#;
const SERIF: &str = r#""Playfair Display","Playfair","Georgia","Times New Roman",serif"#;
thread_local! { static OWN: Cell<(bool, bool)> = const { Cell::new((false, false)) }; }
/// Czcionka napisów malowanych bez arkusza stylu.
pub fn sans_font() -> QFont { QFont::new_s(if OWN.get().0 { "Inter" } else { "Inter, Segoe UI, Noto Sans" }) }
/// Ozdobna czcionka nagłówków.
pub fn serif_font() -> QFont { QFont::new_s(if OWN.get().1 { "Playfair Display" } else { "Playfair Display, Georgia, Noto Serif" }) }
/// Po starcie: reszta czcionek systemu w osobnym wątku, żeby pierwsze emoji w tytule strony nie zatrzymało okna.
pub fn read_fonts_later() { if cfg!(windows) { unsafe { u_read_fonts() } } }
/// Czcionki pobrane wcześniej do ~/.luna_fonty (*.ttf, *.otf). Pobieranie: `Store.ensure_fonts`.
pub fn load_local_fonts() {
    let Ok(d) = std::fs::read_dir(font_dir()) else { return };
    let mut v: Vec<_> = d.flatten().map(|e| e.path()).collect(); v.sort();
    for f in v {
        let n = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(); let n = if cfg!(windows) { n.to_lowercase() } else { n };
        if n.ends_with(".ttf") || n.ends_with(".otf") { QFontDatabase::addApplicationFont(&f.to_string_lossy()); }
    }
    if cfg!(windows) { unsafe { u_fallback_fonts() } }
}
