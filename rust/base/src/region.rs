//! Język, region i położenie urządzenia: z nich korzystają pogoda, Nocne światło, wyszukiwarki i język stron.
//! Ustawienia: „lang” i „country” (puste = automatycznie), „geo” (zgoda na położenie), „geo_place” (ostatnie miejsce).
use crate::*;
use luna_core::{qt::*, *};
use std::{cell::Cell, ffi::c_void};

unsafe extern "C" { fn lb_locate(d: *mut c_void, f: Cb, r: Dr); fn lb_languages(out: *mut u8, cap: usize) -> usize; }

/// Kraje do wyboru: kod i polska nazwa.
pub const COUNTRIES: &[(&str, &str)] = &[("AL", "Albania"), ("SA", "Arabia Saudyjska"), ("AR", "Argentyna"), ("AU", "Australia"), ("AT", "Austria"), ("BE", "Belgia"), ("BY", "Białoruś"), ("BA", "Bośnia i Hercegowina"), ("BR", "Brazylia"), ("BG", "Bułgaria"), ("CL", "Chile"), ("CN", "Chiny"), ("HR", "Chorwacja"), ("CY", "Cypr"), ("ME", "Czarnogóra"), ("CZ", "Czechy"), ("DK", "Dania"), ("EG", "Egipt"), ("EE", "Estonia"), ("PH", "Filipiny"), ("FI", "Finlandia"), ("FR", "Francja"), ("GR", "Grecja"), ("GE", "Gruzja"), ("ES", "Hiszpania"), ("NL", "Holandia"), ("IN", "Indie"), ("ID", "Indonezja"), ("IE", "Irlandia"), ("IS", "Islandia"), ("IL", "Izrael"), ("JP", "Japonia"), ("CA", "Kanada"), ("KZ", "Kazachstan"), ("CO", "Kolumbia"), ("KR", "Korea Południowa"), ("LI", "Liechtenstein"), ("LT", "Litwa"), ("LU", "Luksemburg"), ("LV", "Łotwa"), ("MK", "Macedonia Północna"), ("MT", "Malta"), ("MA", "Maroko"), ("MX", "Meksyk"), ("MD", "Mołdawia"), ("DE", "Niemcy"), ("NO", "Norwegia"), ("NZ", "Nowa Zelandia"), ("PL", "Polska"), ("PT", "Portugalia"), ("ZA", "Republika Południowej Afryki"), ("RU", "Rosja"), ("RO", "Rumunia"), ("RS", "Serbia"), ("SG", "Singapur"), ("SK", "Słowacja"), ("SI", "Słowenia"), ("US", "Stany Zjednoczone"), ("CH", "Szwajcaria"), ("SE", "Szwecja"), ("TH", "Tajlandia"), ("TR", "Turcja"), ("UA", "Ukraina"), ("HU", "Węgry"), ("GB", "Wielka Brytania"), ("VN", "Wietnam"), ("IT", "Włochy"), ("AE", "Zjednoczone Emiraty Arabskie")];
/// Regiony, które zna DuckDuckGo (parametr kl).
const DDG: &[(&str, &str)] = &[("AR", "ar-es"), ("AU", "au-en"), ("AT", "at-de"), ("BE", "be-fr"), ("BR", "br-pt"), ("BG", "bg-bg"), ("CA", "ca-en"), ("CL", "cl-es"), ("HR", "hr-hr"), ("CZ", "cz-cs"), ("DK", "dk-da"), ("EE", "ee-et"), ("FI", "fi-fi"), ("FR", "fr-fr"), ("DE", "de-de"), ("GR", "gr-el"), ("HU", "hu-hu"), ("IN", "in-en"), ("IE", "ie-en"), ("IT", "it-it"), ("JP", "jp-jp"), ("LV", "lv-lv"), ("LT", "lt-lt"), ("MX", "mx-es"), ("NL", "nl-nl"), ("NZ", "nz-en"), ("NO", "no-no"), ("PL", "pl-pl"), ("PT", "pt-pt"), ("RO", "ro-ro"), ("SK", "sk-sk"), ("SI", "sl-sl"), ("ZA", "za-en"), ("ES", "es-es"), ("SE", "se-sv"), ("CH", "ch-de"), ("TR", "tr-tr"), ("UA", "ua-uk"), ("GB", "uk-en"), ("US", "us-en")];

pub fn country_name(code: &str) -> String { COUNTRIES.iter().find(|c| c.0 == code).map_or(code, |c| c.1).to_owned() }
/// Języki systemu od najważniejszego, np. ["pl-PL", "en-US"].
pub fn system_languages() -> Vec<String> { let mut b = [0u8; 512]; let n = unsafe { lb_languages(b.as_mut_ptr(), b.len()) }; String::from_utf8_lossy(&b[..n]).split(',').filter(|x| !x.is_empty()).map(str::to_owned).collect() }
fn base(tag: &str) -> &str { tag.split('-').next().unwrap_or(tag) }
/// Kod z listy tłumacza → kod języka stron.
fn web_code(c: &str) -> &str { match c { "iw" => "he", "jw" | "jv" => "jv", "tl" => "fil", c => c } }

/// Język stron: wybrany albo pierwszy język systemu (kod jak w `txt::LANGS`).
pub fn language() -> String {
    let c = settings().get("lang").s(); let langs = txt::LANGS().d(); if langs.has(&c) { return c; }
    let s = system_languages(); let s = s.first().map_or("pl", |x| &x[..]); if langs.has(s) { return s.to_owned(); }
    let b = match base(s) { "he" => "iw", "nb" | "nn" => "no", "fil" => "tl", b => b }; if b == "zh" { return if s.contains("TW") || s.contains("Hant") || s.contains("HK") { "zh-TW" } else { "zh-CN" }.into(); }
    if langs.has(b) { b.to_owned() } else { "en".into() }
}
/// Region: wybrany, z położenia urządzenia albo z ustawień systemu.
pub fn country() -> String {
    let st = settings(); let ok = |c: &str| c.len() == 2 && c.bytes().all(|b| b.is_ascii_uppercase()); let c = st.get("country").s(); if ok(&c) { return c; }
    if st.get("geo").truthy() { let c = st.get("geo_place").get("country").s(); if ok(&c) { return c; } }
    let n = QLocale::new().name(); let c = n.rsplit('_').next().unwrap_or("").to_owned(); if ok(&c) { c } else { "PL".into() }
}
/// Nagłówek Accept-Language: wybrany język (z regionem, jeśli się w nim mówi tym językiem), potem języki systemu i angielski.
pub fn accept_language() -> String { accept(web_code(&language()), &country(), &system_languages(), |l, c| QLocale::new_s(&format!("{}_{c}", l.replace('-', "_"))).name().replace('_', "-")) }
fn accept(lang: &str, country: &str, system: &[String], tag: impl Fn(&str, &str) -> String) -> String {
    let mut v: Vec<String> = vec![]; let mut add = |x: &str| if !x.is_empty() && x != "C" && !v.iter().any(|y| y == x) { v.push(x.into()) };
    if lang.contains('-') { add(lang); } else { let t = tag(lang, country); if base(&t) == lang { add(&t); } } add(base(lang));
    for s in system { add(s); add(base(s)); } add("en"); v.truncate(8);
    v.iter().enumerate().map(|(i, x)| if i == 0 { x.clone() } else { format!("{x};q=0.{}", 10 - i.min(9)) }).collect::<Vec<_>>().join(",")
}

/// Adres wyszukiwania w wybranej wyszukiwarce; `q` jest już zakodowane.
pub fn search_url(q: &str) -> String { let e = current_engine(); txt::ENGINES().get(&e).s() + q + &search_params(&e, web_code(&language()), &country()) }
/// Język i region w zapytaniu o podpowiedzi. Bez nich Brave i inne odpowiadają po angielsku („krak” → „kraken”).
pub fn suggest_params(engine: &str) -> String {
    let (l, c) = (language(), country()); let l = web_code(&l); let short = base(l);
    match engine { "Brave" => format!("&country={}&lang={}-{}", c.to_lowercase(), short, c.to_lowercase()), "Google" => format!("&hl={l}&gl={c}&ie=utf-8&oe=utf-8"), "Qwant" => String::new(), e => search_params(e, l, &c) }
}
/// Język i region w adresie wyszukiwarki; pozostałe biorą je z Accept-Language.
pub fn search_params(engine: &str, lang: &str, country: &str) -> String {
    match engine {
        "Google" => format!("&hl={lang}&gl={country}"), "Bing" => format!("&setlang={lang}&cc={country}"),
        "DuckDuckGo" => DDG.iter().find(|x| x.0 == country).map(|x| format!("&kl={}", x.1)).unwrap_or_default(), _ => String::new(),
    }
}

/// Wynik pytania o położenie.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Located { Ok, Denied, Failed }
/// Położenie z systemu (Windows, macOS, Linux); pierwsze użycie pokazuje pytanie systemu. cb(wynik, szerokość, długość).
fn device_position(cb: impl Fn(Located, f64, f64) + 'static) {
    let done = Cell::new(false);
    let (d, f, r) = pack_cb(move |a| if !done.replace(true) { cb(match a[0] { 1 => Located::Ok, 2 => Located::Denied, _ => Located::Failed }, f64::from_bits(a[1]), f64::from_bits(a[2])) }); unsafe { lb_locate(d, f, r) }
}
/// Ustawienia prywatności systemu, w których włącza się lokalizację.
pub fn open_location_settings() { let u = if cfg!(windows) { "ms-settings:privacy-location" } else if cfg!(target_os = "macos") { "x-apple.systempreferences:com.apple.preference.security?Privacy_LocationServices" } else { return }; QDesktopServices::openUrl(&QUrl::new_s(u)); }
/// Do dwóch miejsc po przecinku (około kilometra): tyle wystarcza pogodzie, a dokładny adres nie wychodzi z komputera.
fn rough(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
/// Odpowiedź Photon (OpenStreetMap) → {name, region, country, lat, lon, t}.
pub fn parse_place(j: &V, lat: f64, lon: f64) -> Dict {
    let a = j.get("features").at(0).get("properties"); let name = ["name", "city", "county", "state"].iter().map(|k| a.get(k).s()).find(|s| !s.is_empty()).unwrap_or_else(|| "Twoja lokalizacja".into());
    dict! {"name" => name, "region" => short_region(&a.get("state").s().replace("województwo ", "Województwo ")), "country" => a.get("countrycode").s().to_uppercase(), "lat" => lat, "lon" => lon, "t" => now()}
}
impl Store {
    pub fn geo_on(&self) -> bool { self.settings.get("geo").truthy() }
    /// Ostatnie położenie urządzenia (pusty – brak zgody albo jeszcze nie ustalono).
    pub fn geo_place(&self) -> Dict { let p = self.settings.get("geo_place"); if self.geo_on() && !p.get("lat").is_null() { p.d() } else { Dict::new() } }
    /// Pyta urządzenie o położenie, ustala miejscowość i kraj, odświeża pogodę. cb(wynik) – już po zapisaniu.
    pub fn locate(&self, cb: impl Fn(Located) + 'static) {
        let me = self.clone(); let cb = std::rc::Rc::new(cb);
        device_position(bind!(me, |r, la, lo| {
            if r != Located::Ok { cb(r); return; } let (la, lo) = (rough(la), rough(lo)); let old = me.settings.get("geo_place");
            if old.get("lat").f() == la && old.get("lon").f() == lo && !old.get("country").s().is_empty() { me.fetch_weather(); cb(r); return; }   // to samo miejsce – bez pytania o nazwę
            let (me2, cb) = (me.clone(), cb.clone());
            me.place_name(la, lo, move |p| { if me2.geo_on() { me2.settings.set("geo_place", p); me2.save_settings(); me2.fetch_weather(); me2.features_changed.emit(()); } cb(Located::Ok); });
        }));
    }
    pub fn set_geo(&self, on: bool) { self.settings.set("geo", on); self.settings.set("geo_asked", true); if !on { self.settings.pop("geo_place"); } self.save_settings(); if on { return; } self.fetch_weather(); self.features_changed.emit(()); }
    /// Zapis wybranego języka albo regionu („” – automatycznie).
    pub fn set_region(&self, key: &str, v: &str) { if v.is_empty() { self.settings.pop(key); } else { self.settings.set(key, v); } self.save_settings(); self.features_changed.emit(()); }
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn jezyk_stron() {
        let q = |l: &str, c: &str, s: &[&str]| accept(l, c, &s.iter().map(|x| x.to_string()).collect::<Vec<_>>(), |l, c| match (l, c) { ("de", "AT") => "de-AT".into(), ("de", _) => "de-DE".into(), ("pl", _) => "pl-PL".into(), _ => "C".into() });
        assert_eq!(q("pl", "PL", &["pl-PL"]), "pl-PL,pl;q=0.9,en;q=0.8"); assert_eq!(q("de", "AT", &["pl-PL", "en-US"]), "de-AT,de;q=0.9,pl-PL;q=0.8,pl;q=0.7,en-US;q=0.6,en;q=0.5");
        assert_eq!(q("pl", "DE", &["pl-PL"]), "pl-PL,pl;q=0.9,en;q=0.8"); assert_eq!(q("zh-CN", "CN", &[]), "zh-CN,zh;q=0.9,en;q=0.8"); assert_eq!(q("xx", "PL", &[]), "xx,en;q=0.9");
    }
    #[test] fn wyszukiwarki() {
        assert_eq!(search_params("Google", "pl", "PL"), "&hl=pl&gl=PL"); assert_eq!(search_params("DuckDuckGo", "en", "GB"), "&kl=uk-en"); assert_eq!(search_params("DuckDuckGo", "en", "GE"), ""); assert_eq!(search_params("Bing", "de", "AT"), "&setlang=de&cc=AT"); assert_eq!(search_params("Brave", "pl", "PL"), "");
        for (c, _) in DDG { assert!(COUNTRIES.iter().any(|x| x.0 == *c), "{c}"); }
    }
    #[test] fn miejsce() {
        let p = parse_place(&json_loads(r#"{"features":[{"properties":{"name":"Olsztyn","county":"powiat częstochowski","state":"województwo śląskie","countrycode":"PL"}}]}"#).unwrap(), 50.75, 19.27); assert_eq!((p.get("name").s(), p.get("region").s(), p.get("country").s()), ("Olsztyn".into(), "Śląskie".into(), "PL".into()));
        assert_eq!(parse_place(&V::Null, 1.0, 2.0).get("name").s(), "Twoja lokalizacja"); assert_eq!(rough(52.22977), 52.23);
    }
}
