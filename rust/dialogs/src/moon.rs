//! Ustawienia → Wygląd: Księżyc na ekranie głównym – cztery warianty z podglądem i dopasowanie wyglądu.
use crate::{hooks::*, kit::*, settings::SettingsDialog};
use luna_core::{qt::*, *};
use luna_ui::*;
use std::{rc::Rc, time::SystemTime};

const VIEW: (f64, f64) = (760.0, 500.0);   // rozmiar pomniejszonego ekranu głównego na podglądzie
const TILE: (i64, i64) = (128, 85);

/// Podgląd wariantu: mały ekran główny z zegarem, wyszukiwarką i kafelkami.
fn preview(kind: &str, dpr: f64) -> QIcon {
    let pm = clear_pixmap((TILE.0 as f64 * dpr).round() as i64, (TILE.1 as f64 * dpr).round() as i64); let k = pm.width() as f64 / VIEW.0; let p = Pt::aa(&pm); p.scale(k, k); let (w, h) = VIEW;
    let g = QRadialGradient::new_PointF_f(&pf(w / 2.0, h * 0.3), 500.0); g.setColorAt(0.0, &rgba(26, 26, 26, 255)); g.setColorAt(1.0, &rgba(14, 14, 14, 255)); p.no_pen(); p.setBrush(&grad(&g)); p.drawRoundedRect(&rf(0.0, 0.0, w, h), 34.0, 34.0);
    let look = MoonLook { kind: kind.into(), ..moon_look() }; let low = kind == "above"; let y = if low { 176.0 } else { 118.0 };
    draw_moon(&p, &look, &MoonPlace { w, h, head_top: y, head_bottom: y + 104.0, tiles_bottom: y + 238.0 }, k, SystemTime::now());
    let f = QFont::new_s("Inter, Segoe UI, Noto Sans"); f.setPixelSize(104); f.setWeight(300); p.setFont(&f); p.pen("#f1f1f1"); p.drawText_RectF_i_s(&rf(0.0, y, w, 104.0), 0x84, "14:09");
    p.no_pen(); p.setBrush(&QBrush::new_Color(&col("#2b2b2b"))); p.drawRoundedRect(&rf(w / 2.0 - 220.0, y + 126.0, 440.0, 44.0), 22.0, 22.0); for i in 0..4 { p.drawRoundedRect(&rf(w / 2.0 - 146.0 + i as f64 * 80.0, y + 190.0, 52.0, 48.0), 14.0, 14.0); }
    drop(p); QIcon::new_Pixmap(&pm)
}

pub(crate) fn moon_section(dlg: &SettingsDialog, l: &QVBoxLayout) {
    let (st, br) = (dlg.store.clone(), dlg.browser.clone()); section(l, "Księżyc na ekranie głównym", "Świeci w prawdziwej fazie z dzisiejszej nocy albo w tej, którą wybierzesz.");
    let (r, v) = block("Wariant", ""); let tiles = hbox(10); let group = QButtonGroup::new_Object(r); let look = moon_look();
    let btns: Vec<(&'static str, QToolButton)> = MOONS.iter().map(|(key, name, desc)| {
        let b = QToolButton::new(); b.setObjectName(b"moonpick"); b.setCheckable(true); b.setText(name); b.setToolTip(desc); b.setToolButtonStyle(3); b.setIconSize(&QSize::new_i_i(TILE.0, TILE.1)); b.setChecked(*key == look.kind); hand(&b); group.addButton(b); tiles.addWidget(b); (*key, b)
    }).collect();
    tiles.addStretch(); v.addLayout(tiles); add_row(l, r);
    more(l, "Dopasuj Księżyc", |l| {
    let phase = QComboBox::new(); phase.addItem_s_v("Dzisiejsza", &"".into()); for (a, n) in PHASES { phase.addItem_s_v(n, &a.to_string()[..].into()); }
    let own = st.settings.get("moon_phase") == "noc"; if let Some(t) = crate::night::home_night() { phase.addItem_s_v(&format!("Twoja noc: {t}"), &"noc".into()); }
    phase.setCurrentIndex(phase.findData(&if own { "noc".to_owned() } else { look.phase.map(|a| a.to_string()).unwrap_or_default() }[..].into()).max(0));
    let tint = QComboBox::new(); for (k, n, _) in TINTS { tint.addItem_s_v(n, &k.into()); } tint.setCurrentIndex(look.tint as i64);
    let slider = |a, b, v| { let s = QSlider::new_Orientation(Qt::Orientation::Horizontal); s.setRange(a, b); s.setValue(v); s }; let (size, light) = (slider(60, 140, look.size), slider(40, 160, look.light));
    let icons = { let b = btns.clone(); let w = dlg.w; move || { let d = w.dpr(); for (k, b) in &b { if alive(b.0) { b.setIcon(&preview(k, d)); } } } }; icons();
    // podglądy i ekran główny odświeżają się raz po serii ruchów suwakiem
    let t = QTimer::new_Object(dlg.w); t.setSingleShot(true); { let br = br.clone(); t.on_timeout(move || { icons(); for o in windows_of(&br) { o.repaint_background(); } }); }
    let set: Rc<dyn Fn(&str, V)> = { let st = st.clone(); Rc::new(move |k, v| { st.settings.set(k, v); st.save_soon(); t.start_i(40); }) };
    let glow = { let s = set.clone(); switch(look.glow, move |on| s("moon_glow", on.into())) };
    let rows = [row("Faza", "Dzisiejsza zmienia się sama, razem z prawdziwym Księżycem.", in_column(phase)), row("Rozmiar", "", in_column(size)), row("Jasność", "", in_column(light)), row("Barwa", "", in_column(tint)), row("Poświata", "Miękkie światło wokół tarczy.", glow),
        row("Wygląd domyślny", "Dzisiejsza faza, zwykły rozmiar i jasność, srebrna barwa, z poświatą.", push("Przywróć", move || { phase.setCurrentIndex(0); size.setValue(100); light.setValue(100); tint.setCurrentIndex(0); glow.setChecked(true); }))];
    for r in &rows { r.setEnabled(look.kind != "off"); add_row(l, *r); }
    for (k, b) in btns { let s = set.clone(); b.on_clicked(move |_| { s("moon", k.into()); for r in &rows { r.setEnabled(k != "off"); } }); }
    let s = set.clone(); phase.on_currentIndexChanged(move |_| { let d = V::from(phase.currentData()).s(); s("moon_phase", if d == "noc" { "noc".into() } else { d.parse::<i64>().map_or(V::Null, |a| a.into()) }) });
    let s = set.clone(); tint.on_currentIndexChanged(move |_| s("moon_tint", V::from(tint.currentData())));
    let s = set.clone(); size.on_valueChanged(move |v| s("moon_size", v.into())); light.on_valueChanged(move |v| set("moon_light", v.into()));
    });
}
