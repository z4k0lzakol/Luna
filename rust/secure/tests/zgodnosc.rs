//! Synchronizacja kilku urządzeń (jak część „synchronizacja” w tests/test_zlozone.py): konflikty w tej samej sekundzie, zegary w przyszłości,
//! zepsute dane. Osobny proces, tymczasowy dom.
use luna_core::*;
use luna_secure::{bookmarks::Bookmarks, sync::{Sync, SyncData}, vault::{Vault, set_vault, vault}};
use std::{cell::RefCell, rc::Rc};

struct Mem { st: Dict, tiles: RefCell<List>, hl: RefCell<Dict>, rl: RefCell<List> }
impl SyncData for Mem {
    fn settings(&self) -> Dict { self.st.clone() } fn tiles(&self) -> List { self.tiles.borrow().clone() } fn set_tiles(&self, l: List) { *self.tiles.borrow_mut() = l; }
    fn highlights(&self) -> Dict { self.hl.borrow().clone() } fn set_highlights(&self, d: Dict) { *self.hl.borrow_mut() = d; } fn readlater(&self) -> List { self.rl.borrow().clone() } fn set_readlater(&self, l: List) { *self.rl.borrow_mut() = l; }
    fn tabs(&self) -> List { List::new() } fn save_quiet(&self) {} fn settings_merged(&self) {}
}
/// Jedno urządzenie; zakładki i sejf są jedne na program, więc przed użyciem trzeba je podłożyć.
struct Dev { m: Rc<Mem>, y: Rc<Sync>, books: RefCell<List>, pw: RefCell<Dict> }
impl Dev {
    fn new(n: &str) -> Dev {
        let m = Rc::new(Mem { st: dict! {"sync" => dict! {"device" => n, "name" => n, "on" => true}, "engine" => "Brave"}, tiles: RefCell::new(list![dict! {"name" => "Start", "url" => "https://start.pl"}]), hl: RefCell::default(), rl: RefCell::default() });
        Dev { y: Sync::new(m.clone()), m, books: RefCell::default(), pw: RefCell::default() }
    }
    fn on<R>(&self, f: impl FnOnce(&Dev) -> R) -> R {
        let v = vault().unwrap(); Bookmarks::set_items(self.books.borrow().clone()); v.replace_data(&self.pw.borrow()); let r = f(self); *self.books.borrow_mut() = Bookmarks::items(); *self.pw.borrow_mut() = v.data(); r
    }
    fn view(&self) -> String { self.on(|d| {
        let mut l: Vec<String> = vault().unwrap().logins(None).iter().map(|x| format!("{} {} {}", x.get("origin").s(), x.get("user").s(), x.get("pw").s())).collect(); l.sort();
        format!("{l:?} {:?} {:?} {:?} {:?} {:?}", d.m.tiles(), Bookmarks::items(), vault().unwrap().data().get("addresses").l(), d.m.st.get("engine"), d.m.st.get("sleep_after"))
    }) }
}
fn copy(d: &Dict) -> Dict { luna_base::json_loads(&luna_base::json_dumps(&d.clone().into(), None)).unwrap().d() }
/// b wysyła swoje dane, a scala i odsyła, b scala odpowiedź (jak Luna Link).
fn swap(a: &Dev, b: &Dev) {
    let o = b.on(|d| copy(&d.y.payload(true, None))); let r = a.on(|d| { d.y.merge(&o, true, None); copy(&d.y.payload(true, None)) }); b.on(|d| d.y.merge(&r, true, None));
}
struct Los(u64);
impl Los { fn n(&mut self, n: u64) -> usize { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((self.0 >> 33) % n) as usize } }
fn zmiana(d: &Dev, r: &mut Los, n: usize) {
    d.on(|d| { let v = vault().unwrap(); let o = format!("https://s{}.pl", r.n(3)); let push = |l: List, x: Dict| { let l: List = l.iter().chain([V::from(x)]).collect(); let k = l.len().saturating_sub(6); l.iter().skip(k).collect::<List>() };
        match r.n(9) {
            0..3 => v.put(&o, "u", &format!("h{n}")), 3 => v.remove(&o, "u"), 4 => { v.remove(&o, "u"); v.put(&o, "u", &format!("od-nowa{n}")); }
            5 => Bookmarks::set_items(push(Bookmarks::items(), dict! {"title" => format!("z{n}"), "url" => format!("https://z{n}.pl")})), 6 => d.m.set_tiles(push(d.m.tiles(), dict! {"name" => format!("k{n}"), "url" => format!("https://k{n}.pl")})),
            7 => v.data().set("addresses", list![dict! {"street" => format!("Ulica {n}"), "ts" => n}]), _ => d.m.st.set("sleep_after", 5 + n) } });
}
fn przygotuj() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap(); for k in ["USERPROFILE", "HOME", "LOCALAPPDATA", "APPDATA"] { unsafe { std::env::set_var(k, t.path()) } } assert_eq!(luna_base::paths().home, t.path());
    // nowy folder domowy na Macu nie ma pęku kluczy – bez tego system pyta w oknie i test czeka bez końca
    if let (true, Ok(k)) = (cfg!(target_os = "macos"), std::env::var("LUNA_TEST_KEYCHAIN")) {
        std::fs::create_dir_all(t.path().join("Library/Preferences")).unwrap();
        for a in ["list-keychains", "default-keychain"] { assert!(std::process::Command::new("security").args([a, "-d", "user", "-s", &k]).status().unwrap().success()); }
    }
    set_vault(Some(Vault::open(t.path().join("sejf.bin"), "test".into()))); t
}
// jeden test: dane programu (zakładki, sejf, ścieżki) są wspólne dla procesu
#[test] fn urzadzenia() {
    let _t = przygotuj(); if vault().is_none() { return; }   // Linux bez pęku kluczy
    // po kolei: zmiana na losowym urządzeniu i wymiana – ostatnia zmiana zawsze obowiązuje, choć wszystko dzieje się w jednej sekundzie
    for z in 0..12 {
        let mut r = Los(z); let d: Vec<Dev> = (0..3).map(|i| Dev::new(&format!("{i}-{z}"))).collect(); for _ in 0..2 { swap(&d[0], &d[1]); swap(&d[1], &d[2]); swap(&d[0], &d[2]); }
        for n in 0..30 { let k = r.n(3); zmiana(&d[k], &mut r, n); let want = d[k].view(); for i in 0..3 { if i != k { swap(&d[i], &d[k]); } } for (i, x) in d.iter().enumerate() { assert_eq!(x.view(), want, "ziarno {z}, krok {n}, urządzenie {i}, zmieniało {k}"); } }
    }
    // zmiany jednocześnie na kilku: po wymianach wszystkie mają to samo
    for z in 0..12 {
        let mut r = Los(100 + z); let d: Vec<Dev> = (0..4).map(|i| Dev::new(&format!("{i}-{z}"))).collect();
        for n in 0..25 { for (i, x) in d.iter().enumerate() { if r.n(2) == 0 { zmiana(x, &mut r, n * 10 + i); } } if r.n(10) < 6 { let a = r.n(4); let b = (a + 1 + r.n(3)) % 4; swap(&d[a], &d[b]); } }
        for _ in 0..4 { for a in 0..4 { for b in 0..a { swap(&d[a], &d[b]); } } } let w = d[0].view(); for x in &d { assert_eq!(x.view(), w, "ziarno {z}"); }
    }
    // dane z urządzenia z zegarem w przyszłości: późniejsza zmiana tutaj wygrywa
    let (a, b) = (Dev::new("a"), Dev::new("b")); swap(&a, &b); let far = luna_base::now() as i64 + 10_000_000;
    let p = b.on(|d| copy(&d.y.payload(true, None))); p.sub("cols").set("bookmarks", list![dict! {"title" => "tel", "url" => "https://tel.pl"}]); p.sub("mtime").set("bookmarks", far); p.set("logins", list![dict! {"origin" => "https://x.pl", "user" => "u", "pw" => "1", "ts" => far}]);
    a.on(|d| { d.y.merge(&p, true, None); assert_eq!(Bookmarks::items().len(), 1); let l = Bookmarks::items(); l.push(dict! {"title" => "pc", "url" => "https://pc.pl"}); let v = vault().unwrap(); v.put("https://x.pl", "u", "2");
        d.y.merge(&p, true, None); assert_eq!(Bookmarks::items().len(), 2); assert_eq!(v.logins(None)[0].get("pw"), V::from("2")); v.remove("https://x.pl", "u"); d.y.merge(&p, true, None); assert!(v.logins(None).is_empty()); });
    swap(&a, &b); assert_eq!(a.view(), b.view());
    // zepsute wpisy od innego urządzenia są pomijane, dobre wczytane
    let c = luna_base::json_loads(r#"{"tiles": [null, 5, {"name": "x"}, {"url": "https://ok.pl"}], "bookmarks": ["x", {"url": "https://ok2.pl"}, {"title": "bez"}], "readlater": [{"url": "https://ok3.pl"}, []], "highlights": {"https://a.pl": [null], "x": 5, "https://b.pl": [{"id": "1"}, 3]}, "settings": {"features": 7, "sleep_after": "x"}}"#).unwrap().d();
    let m = Dict::new(); for k in c.keys() { m.set(&k, far + 9); }
    a.on(|d| { d.m.st.set("sleep_after", 7); d.y.merge(&dict! {"device" => "zly", "cols" => c, "mtime" => m, "logins" => list![V::Null, 5, dict! {"origin" => 1}], "deleted" => Dict::new()}, true, None);
        assert_eq!(d.m.tiles().iter().map(|x| x.get("url").s()).filter(|u| u == "https://ok.pl").count(), 1); assert!(d.m.tiles().iter().all(|x| x.get("name").str().is_some())); assert!(Bookmarks::items().iter().any(|x| x.get("title") == "https://ok2.pl"));
        assert!(d.m.readlater().at(0).get("id").s().len() == 12); assert_eq!(d.m.highlights().keys(), ["https://b.pl"]); assert_eq!(d.m.st.get("sleep_after"), V::from(7)); });
}
