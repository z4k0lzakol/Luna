//! Liczy przypadki z pliku JSON (tests/roznice.py) wersją w Rust; wynik porównuje Python.
//!     roznice PRZYPADKI.json WYNIKI.json
use luna_core::{qt::*, *};
use luna_widgets::*;

fn hex(s: &str) -> Vec<u8> { (0..s.len() / 2).filter_map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()).collect() }
fn run(f: &str, a: &[V]) -> V {
    let s = |i: usize| a[i].s(); let n = |i: usize| a[i].num().or_else(|| a[i].str()?.parse::<f64>().ok());   // liczby jako tekst: czytnik JSON bywa niedokładny o ostatni bit
    match f {
        "eval" => safe_eval(&s(0)).and_then(|v| calc_fmt(&v)).into(),
        "qr" => qr_matrix(&s(0), a[1].int().map(|m| m as u32)).map(|m| m.iter().map(|r| r.iter().map(|v| if *v { '1' } else { '0' }).collect::<String>()).collect::<Vec<_>>().join("\n")).into(),
        "unit" => convert_unit(&s(0), &s(1), &s(2), &s(3)).unwrap_or_default().into(),
        "zone" => { let (r, all) = convert_zone(&QDateTime::fromString_s_DateFormat(&s(0), Qt::DateFormat::ISODate), a[1].i(), a[2].i()); list![r, all].into() }
        "stats" => text_stats(&s(0)).to_vec().into(),
        "mmss" => mmss(n(0).unwrap()).into(),
        "detect" => detect_carrier(&s(0)).into(),
        "link" => parcel_link(&s(0), &s(1)).into(),
        "parcel" => { let p = a[0].d(); parcel_update(&p, &a[1], a[2].int()); p.into() }
        "rss" => feed::parse_feed(&hex(&s(0))).map(|v| v.iter().map(|i| V::from(list![i.title.as_str(), i.link.as_str()])).collect::<Vec<_>>()).into(),
        "currency" => convert_money(&s(0), n(1), n(2), &s(3)).unwrap_or_else(|| "–".into()).into(),
        "money" => luna_ui::money(n(0), &s(1)).into(),
        "app" => media::app_label(&s(0)).into(),
        "color" => color_codes(&QColor::new_s(&s(0))).to_vec().into(),
        "unescape" => fmt::unescape(&s(0)).into(),
        "g" => fmt::py_g(n(0).unwrap(), a[1].i() as usize).into(),
        "f" => fmt::py_f(n(0).unwrap(), a[1].i() as usize).into(),
        "group" => fmt::py_group(n(0).unwrap(), a[1].i() as usize).into(),
        "float" => fmt::parse_float(&s(0)).map(|x| fmt::py_g(x, 17)).into(),
        "wmo" => wmo(&a[0]).map(|(x, y)| V::from(list![x, y])).into(),
        "tip" => { let st = luna_base::Store::new(); st.settings.set("days", a[0].clone()); let v: Vec<V> = a[1].l().iter().map(|p| heat_tip(&st, p.at(0).f(), p.at(1).f()).into()).collect(); v.into() }
        "dni" => dni(a[0].i()).into(),
        _ => panic!("{f}"),
    }
}
fn body() {
    let home = std::env::var("USERPROFILE").or(std::env::var("HOME")).unwrap_or_default(); assert!(home.contains("Temp"), "tylko tymczasowy katalog domowy");
    let v: Vec<String> = std::env::args().collect(); let _app = app_new(&["luna".into()]); test_offline();
    let cases = V::parse(&std::fs::read_to_string(&v[1]).unwrap()).unwrap().l(); let out: Vec<V> = cases.iter().map(|c| { let l = c.l().to_vec(); run(&l[0].s(), &l[1..]) }).collect();
    std::fs::write(&v[2], V::from(out).compact()).unwrap();
}
fn main() { std::thread::Builder::new().stack_size(8 << 20).spawn(body).unwrap().join().unwrap(); }
