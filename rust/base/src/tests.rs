//! Wyniki porównane z luna.py (testy/wzorce.json, tworzy testy/wzorce.py); reszta porównań: testy/porownaj.py.
use crate::*;
use luna_core::{qt::*, *};
use std::{path::{Path, PathBuf}, sync::Once, time::{Duration, SystemTime}};

/// Tymczasowy katalog domowy – testy nigdy nie dotykają danych użytkownika.
fn home() -> PathBuf {
    static O: Once = Once::new(); let d = std::env::temp_dir().join(format!("luna_base_test_{}", std::process::id()));
    O.call_once(|| { std::fs::create_dir_all(&d).unwrap(); for k in ["USERPROFILE", "HOME", "LOCALAPPDATA", "APPDATA"] { unsafe { std::env::set_var(k, &d) } } unsafe { std::env::remove_var("LUNA_PROFILE") } assert_eq!(paths().home, d); });
    d
}
fn cases(name: &str) -> Vec<(V, V)> { home(); let v = json_loads(include_str!("../testy/wzorce.json")).unwrap().get(name).l(); assert!(v.len() > 5, "{name}"); v.iter().map(|r| (r.at(0), r.at(1))).collect() }
fn check(name: &str, f: impl Fn(&V) -> V) {
    let c = cases(name); let bad: Vec<_> = c.iter().filter_map(|(a, want)| { let got = f(a); (json_dumps(&got, None) != json_dumps(want, None)).then(|| format!("{a:?}\n   jest {got:?}\n   ma być {want:?}")) }).collect();
    assert!(bad.is_empty(), "{name}: {} z {} różnych\n{}", bad.len(), c.len(), bad[..bad.len().min(12)].join("\n")); println!("{name}: {} zgodnych", c.len());
}
fn strs(v: &V) -> Vec<String> { v.l().strs() }

#[test] fn adresy() {
    check("app_match", |t| app_match(&t.s()).map_or(V::Null, |r| list![r.0, r.1, r.2].into()));
    // wyszukiwarki dostają też język i region (region.rs), których luna.py nie dodaje
    check("normalize", |a| { set_current_engine(&a.at(0).s()); { let u = normalize(&a.at(1).s()); let p = search_params(&current_engine(), &language(), &country()); u.strip_suffix(&p[..]).unwrap_or(&u).into() } }); set_current_engine("Brave");
    check("host_of", |u| host_of(&u.s()).into()); check("note_key", |u| note_key(&u.s()).into());
    let name = |p: PathBuf| V::from(p.file_name().unwrap().to_string_lossy().into_owned());
    check("thumb", |u| name(thumb_path(&u.s()))); check("icon", |u| name(icon_path(&u.s())));
    check("quote", |a| quote(&a.at(0).s(), &a.at(1).s()).into()); check("quote_plus", |a| quote_plus(&a.s()).into());
}
#[test] fn miasta_i_odmiana() {
    check("short_region", |a| short_region(&a.s()).into());
    let clean = |v: V| if v.f().is_nan() { V::Null } else { v };
    check("city_results", |j| city_results(j).into_iter().map(|c| { let r = list![&c, city_title(&c), city_details(&c)]; for k in ["lat", "lon"] { c.set(k, clean(c.get(k))) } V::List(r) }).collect::<List>().into());
    check("odm", |n| list![odm(n.i(), "a", "b", "c"), plural(n.i())].into());
    check("version", |s| version_tuple(&s.s()).into_iter().map(|x| V::Int(x as i64)).collect::<List>().into());
}
#[test] fn json_jak_w_pythonie() { check("json", |s| json_loads(&s.s()).map_or(V::Null, |v| list![json_dumps(&v, None), json_dumps(&v, Some(1)), json_dumps_ascii(&v)].into())); }
#[test] fn json_glebokie_i_polowki() { assert!(json_loads(&"[".repeat(100_000)).is_none()); assert!(json_loads(r#"["\ud83d"]"#).unwrap().at(0) == "\u{fffd}"); }
#[test] fn polecenia_i_pogoda() {
    check("luna_args", |a| [None, Some(""), Some("Dom ż")].map(|p| V::from(luna_args(&strs(a), p))).into_iter().collect::<List>().into());
    check("startup", |a| list![startup_urls(&strs(a)), startup_cmd(&strs(a))].into());
    check("forecast", |j| parse_forecast(j, "Łódź").unwrap_or_else(|| dict! {"error" => "Brak danych pogodowych"}).into());
    check("color", |n| profile_color(&n.s()).into());
    assert_eq!(parse_message("{\"urls\": [\"a\", 5], \"cmd\": \"private\"}".as_bytes()), (vec!["a".into()], "private".into())); assert_eq!(parse_message(b"\xff"), (vec![], String::new()));
}
#[test] fn daty() {
    for d in (-800_000..800_000).step_by(37) { let (y, m, x) = civil_from_days(d); assert_eq!(days_from_civil(y, m, x), d); }
    assert_eq!(iso(0), "1970-01-01"); assert_eq!(from_iso("2024-02-29"), Some(19782)); assert!(["2023-02-29", "2024-13-01", "2024-1-01", "x", "", "20240101zz", "ąą-0-01-01"].iter().all(|s| from_iso(s).is_none()));
    assert_eq!(local_stamp(SystemTime::now())[..16], QDateTime::currentDateTime().toString_s("yyyy-MM-dd HH:mm"));
}
#[test] fn dziennik() {
    home(); log_error("błąd ą\n\n"); log_error_at("drugi", SystemTime::now() - Duration::from_secs(5)); let t = read_text(&error_log()).unwrap();
    assert!(t.starts_with("--- 2") && t.contains(&format!(" · Luna {}\nbłąd ą\n\n--- ", txt::VERSION)) && t.ends_with("\ndrugi\n\n"), "{t}");
    for _ in 0..3 { log_error(&"ż".repeat(100_000)); } assert_eq!(read_text(&error_log()).unwrap().chars().count(), 256 * 1024); let _ = std::fs::remove_file(error_log());
}
#[cfg(windows)]
#[test] fn srodowisko_widoczne_dla_qt() {
    unsafe extern "C" { fn _wgetenv(n: *const u16) -> *const u16; }
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>(); set_env("LUNA_PROBA", "zażółć");
    let p = unsafe { _wgetenv(w("LUNA_PROBA").as_ptr()) }; assert!(!p.is_null()); assert_eq!(unsafe { std::slice::from_raw_parts(p, 7) }, w("zażółć")); assert_eq!(std::env::var("LUNA_PROBA").unwrap(), "zażółć");
}
/// Zadania listy skoków powstają i mają tytuły; samej listy użytkownika test nie zmienia (bez BeginList / CommitList).
#[cfg(windows)]
#[test] fn zadania_listy_skokow() {
    use windows::{Win32::{Foundation::PROPERTYKEY, UI::Shell::PropertiesSystem::IPropertyStore}, core::GUID};
    home(); let c = task_collection().unwrap(); assert_eq!(unsafe { c.GetCount() }.unwrap(), 2);
    for (i, t) in ["Nowa karta", "Nowe okno prywatne"].iter().enumerate() { unsafe {
        let s: IPropertyStore = c.GetAt(i as u32).unwrap(); let v = s.GetValue(&PROPERTYKEY { fmtid: GUID::from_u128(0xF29F85E0_4FF9_1068_AB91_08002B27B3D9), pid: 2 }).unwrap();
        assert_eq!(v.Anonymous.Anonymous.Anonymous.pwszVal.to_string().unwrap(), *t);
    } }
    let t = jump_list_tasks(); assert_eq!(t[0].args, "--luna-new-tab"); assert!(!frozen() && !can_self_install() && msix_family().is_empty()); assert_eq!(app_user_model_id(), "pl.luna.browser");
}
/// Uruchamia testy/porownaj.py: rejestr przekierowany w tym procesie do osobnego pliku (HKCU użytkownika nietknięte).
#[cfg(windows)]
#[test] #[ignore] fn instalacja_i_rejestr() {
    use windows::Win32::System::Registry::*;
    let v = |n: &str| std::env::var(n).expect("uruchamiać przez testy/porownaj.py"); home();
    let mut k = HKEY::default(); let hive = windows::core::HSTRING::from(v("T_HIVE"));
    unsafe { assert!(RegLoadAppKeyW(&hive, &mut k, KEY_ALL_ACCESS.0, 0, None).is_ok()); assert!(RegOverridePredefKey(HKEY_CURRENT_USER, Some(k)).is_ok()); }
    win::Key::create(win::HKEY_CURRENT_USER, "LunaProba").unwrap(); assert!(win::Key::open(k, "LunaProba", KEY_READ).is_ok(), "przekierowanie nie działa"); win::delete_key(k, "LunaProba").unwrap();
    assert!(!is_default_browser());   // zapisu wyboru domyślnej przeglądarki (UserChoice) broni sam Windows – test go nie rusza
    let exe = install_from(Path::new(&v("T_SRC")), true).unwrap(); assert!(exe.exists());
    if v("T_STEP") != "instalacja" { assert!(register_default_browser(Some(&exe))); }
    if v("T_STEP") == "usuniecie" { unregister_default_browser(); remove_dir_later(&install_dir()); }
    unsafe { let _ = RegOverridePredefKey(HKEY_CURRENT_USER, None); let _ = RegCloseKey(k); }
    let _ = std::fs::remove_dir_all(home());
}
/// Lista usuniętych kontenerów z podstawionymi ścieżkami: znika tylko folder w środku katalogu kontenerów.
#[test] fn usuniete_kontenery() {
    let d = home().join("kont"); let k = d.join("kontenery"); let mk = |p: PathBuf| { std::fs::create_dir_all(&p).unwrap(); std::fs::write(p.join("dane"), "x").unwrap(); };
    for x in ["praca-1", "nadal", "Duze", "ostatni"] { mk(k.join(x)); } mk(d.join("wazne")); mk(k.join("praca-1").join("glebiej"));
    let abs = d.join("wazne").to_string_lossy().into_owned();
    let st = dict! {"containers" => list![dict! {"id" => "nadal", "name" => "N", "color" => "#fff"}], "containers_gone" => list!["..", ".", "", "../wazne", "..\\wazne", "ostatni/../../wazne", abs, "Duze", "ostatni\n", "ostatni ", "ą", "C:", "*", V::Null, 5, list![".."], dict! {"id" => ".."}, "nadal", "nie-ma", "praca-1"]};
    crate::store::remove_gone_containers(&st, &k);
    for x in [d.join("wazne/dane"), k.join("nadal/dane"), k.join("Duze/dane"), k.join("ostatni/dane")] { assert!(x.exists(), "{x:?}"); }
    assert!(!k.join("praca-1").exists() && !st.has("containers_gone")); for z in [V::Null, "x".into(), 7.into(), dict! {"a" => 1}.into()] { st.set("containers_gone", z); crate::store::remove_gone_containers(&st, &k); } assert!(k.join("nadal").exists());
}
#[test] fn zepsute_ustawienia_i_wpisy() {
    let d = json_loads(r#"{"bg": 5, "features": [], "session": 1, "sleep_after": "x", "widgets": {"a": 1, "b": {}}, "days": {"d": 2, "e": "x"}, "containers": [null, {"id": 1}, {"id": "a", "name": "b", "color": "c"}], "layouts": [1, {}],
        "later_tabs": [{"url": 1}, {"url": "u"}], "todo": [{"t": "a", "d": 1}, {"t": 1}], "workspaces": [1, "Praca"], "webapps": [["a", "b"], ["a"], 1], "inne": 0}"#).unwrap().d(); good_settings(&d);
    assert_eq!(json_dumps(&d.into(), None), r#"{"widgets": {"b": {}}, "days": {"d": 2}, "containers": [{"id": "a", "name": "b", "color": "c"}], "layouts": [{}], "later_tabs": [{"url": "u"}], "todo": [{"t": "a", "d": true}], "workspaces": ["Praca"], "webapps": [["a", "b"]], "inne": 0}"#);
    let l = json_loads(r#"[null, 5, {"name": "x"}, {"url": ""}, {"url": "a", "title": "t"}, {"url": "b", "name": 3}, {"url": "c", "name": "n", "id": "1"}]"#).unwrap().l(); let l = good_rows(&l, &["name", "id"]);
    assert_eq!(l.iter().map(|x| x.get("name").s()).collect::<Vec<_>>(), ["t", "b", "n"]); assert!(l.at(0).get("id").s().len() == 12 && l.at(0).get("id") != l.at(1).get("id") && l.at(2).get("id") == "1");
}
#[cfg(windows)] #[test] fn zapis_przy_blokadzie() {
    use std::os::windows::fs::OpenOptionsExt; let d = home().join("blok"); std::fs::create_dir_all(&d).unwrap(); let (f, tmp) = (d.join("a.json"), d.join("a.tmp")); std::fs::write(&f, "stare").unwrap();
    let zablokuj = |p: &Path, ms| { let h = std::fs::OpenOptions::new().read(true).share_mode(0).open(p).unwrap(); std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(ms)); drop(h); }) };
    let t = zablokuj(&f, 120); write_file(&f, b"nowe", &tmp).unwrap(); t.join().unwrap(); assert_eq!(std::fs::read(&f).unwrap(), b"nowe"); assert!(!tmp.exists());
    let t = zablokuj(&f, 900); assert!(write_file(&f, b"x", &tmp).is_err()); t.join().unwrap(); assert_eq!(std::fs::read(&f).unwrap(), b"nowe");
    assert!(write_file(&f, b"x", &d.join("nie ma/a.tmp")).is_err()); assert_eq!(std::fs::read(&f).unwrap(), b"nowe");
}
/// Dane zapisane przez Lunę wczytują się po ponownym uruchomieniu, także gdy wartość domyślna jest pusta.
#[test] fn dane_po_ponownym_starcie() {
    let p = std::env::temp_dir().join(format!("luna_start_{}.json", std::process::id())); let l = List::new(); l.push(dict! {"a" => 1}); write_json(&p, l);
    assert_eq!(load_json(&p, List::new(), false).l().len(), 1); assert_eq!(load_json(&p, V::Null, false).l().len(), 1); assert!(p.is_file());
    assert_eq!(load_json(&p, Dict::new(), false).d().len(), 0); let bad = p.with_file_name(format!("{}.uszkodzony", p.file_name().unwrap().to_string_lossy())); assert!(bad.is_file() && !p.is_file()); let _ = std::fs::remove_file(bad);
}
