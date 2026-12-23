//! Wywołania z oryginalnych testów (tests/adblock) z wynikami policzonymi przez kod w Pythonie (dane: tests/zgodnosc/przypadki.py),
//! odporność na zepsute pliki, wątki, szybkość oraz połączenie z Qt (examples/klej.rs w osobnym procesie).
mod rpc;
use luna_adblock::{catalog, compiler, cosmetic::Generic, netfilter as nf, psl::Psl, py, resources, scriptlets};
use serde_json::{Value as J, json};
use std::{path::PathBuf, time::Instant};
fn data() -> J { serde_json::from_slice(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/dane/przypadki.json")).unwrap()).unwrap() }
/// Liczby 1 i 1.0 są równe jak w Pythonie; kolejność kluczy bez znaczenia.
fn same(a: &J, b: &J) -> bool { a == b || match (a, b) { (J::Number(x), J::Number(y)) => x.as_f64() == y.as_f64(), (J::Array(x), J::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)), (J::Object(x), J::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))), _ => false } }
struct Tmp(PathBuf);
impl Tmp { fn new(n: &str) -> Tmp { let p = std::env::temp_dir().join(format!("luna-adblock-{n}-{}", std::process::id())); std::fs::create_dir_all(&p).unwrap(); Tmp(p) } }
impl Drop for Tmp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

#[test] fn proste_wywolania() {
    let d = data(); let (mut n, mut bad) = (0, vec![]); let mut s = rpc::Server::default();
    for (k, v) in d["proste"].as_object().unwrap() { for x in v.as_array().unwrap() { let r = s.call(k, x[0].as_array().unwrap()); n += 1; if let Some(l) = x[1].get("losowe") { if r[0] != l[0] || r[1].as_str().map(|x| x.len() as u64) != l[1].as_u64() { bad.push(format!("{k} {}", x[0])) } continue; } let r = rpc::short(r); if !same(&r, &x[1]) { bad.push(format!("{k} {}\n  jest {r}\n  ma być {}", x[0], x[1])) } } }
    println!("przypadków: {n}"); assert!(bad.is_empty(), "{} z {n}:\n{}", bad.len(), bad.iter().take(8).map(|x| x.chars().take(900).collect::<String>()).collect::<Vec<_>>().join("\n")); assert!(n > 5000);
}
#[test] fn silniki_sieciowe() {
    let d = data(); let (mut n, mut q, mut bad) = (0, 0, vec![]);
    for e in d["silniki"].as_array().unwrap() {
        let mut s = rpc::Server::default(); let r = s.call("nf.compile", e[0].as_array().unwrap()); n += 1; if !same(&r["stats"], &e[1]) { bad.push(format!("statystyki {}\n  jest {}\n  ma być {}", e[0], r["stats"], e[1])) }
        for x in e[2].as_array().unwrap() { let mut a = vec![json!(0)]; a.extend(x[1].as_array().unwrap().iter().cloned()); let r = s.call(x[0].as_str().unwrap(), &a); q += 1; if !same(&r, &x[2]) { bad.push(format!("{} {} {}\n  jest {r}\n  ma być {}", x[0], e[0], x[1], x[2])) } }
    }
    println!("silników: {n}, zapytań: {q}"); assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.iter().take(8).map(|x| x.chars().take(900).collect::<String>()).collect::<Vec<_>>().join("\n")); assert!(n > 3000 && q > 4000);
}
#[test] fn wywolania_ze_stanem() {
    let d = data(); let mut s = rpc::Server::default(); let mut n = 0;
    for x in d["stany"].as_array().unwrap() { let k = x[0].as_str().unwrap(); if k == "#" { s = rpc::Server::default(); continue; } let r = rpc::short(s.call(k, x[1].as_array().unwrap())); if k != "psl.new" && k != "cos.load" { n += 1; assert!(same(&r, &x[2]), "{k} {}\n  jest {r}\n  ma być {}", x[1], x[2]) } } println!("wywołań: {n}"); assert!(n > 50);
}
#[test] fn silnik_dziala_w_watkach() {
    fn ok<T: Send + Sync>() {} ok::<nf::NetEngine>(); ok::<Generic>(); ok::<Psl>(); ok::<compiler::SiteDb>();
    let e = nf::NetEngine::from_bytes(&nf::compile_network([("||reklama.example^$third-party", "x")], None).bytes()).unwrap();
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| for i in 0..2000 { let u = format!("https://reklama.example/{i}"); assert!(e.matches(&u, "reklama.example", "strona.pl", nf::RT::SCRIPT, "GET", "").is_some()); assert!(e.matches(&u, "reklama.example", "www.reklama.example", nf::RT::SCRIPT, "GET", "").is_none()) }); });
}
/// Ucięte i przekręcone pliki dają błąd albo działający silnik – nigdy awarię.
#[test] fn zepsute_pliki() {
    let t = Tmp::new("zepsute"); let (lists, out) = (t.0.join("lists"), t.0.join("out")); std::fs::create_dir_all(&lists).unwrap(); let cfg = catalog::build_config(&[], "||a.example^$script\n/ad[0-9]+/$image\n@@||a.example/ok\n##.reklama\nb.example##+js(set-constant, x, true)\nb.example##.y\n", &t.0); compiler::compile_lists(&cfg, &out, Some(&lists)).unwrap();
    for f in ["net.luna", "cos.luna", "site.luna", "psl.luna"] {
        let Ok(b) = std::fs::read(out.join(f)) else { continue }; let p = t.0.join(format!("x-{f}")); let step = (b.len() / 400).max(1); let mut n = 0;
        for i in (0..b.len()).step_by(step) { for kind in 0..3 {
            let mut c = b.clone(); match kind { 0 => c.truncate(i), 1 => c[i] ^= 0xff, _ => { for x in c.iter_mut().skip(i).take(4) { *x = 0xff } } } n += 1;
            match f { "net.luna" => if let Ok(e) = nf::NetEngine::from_bytes(&c) { for u in ["https://a.example/x.js", "https://b.example/ad12.png"] { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _ = e.matches(u, &nf::host_of(u), "c.example", nf::RT::SCRIPT, "GET", ""); let _ = e.page_flags(u, &nf::host_of(u)); })).map_err(|_| panic!("awaria silnika: bajt {i}, rodzaj {kind}")); } },
                "cos.luna" => { let _ = Generic::from_bytes(&c).map(|g| g.lookup_json(".reklama", &Default::default())); }
                "site.luna" => { std::fs::write(&p, &c).unwrap(); if let Ok(d) = compiler::SiteDb::open(&p) { let _ = (d.get("b.example"), d.get("/"), d.rows().is_ok()); } }
                _ => { std::fs::write(&p, &c).unwrap(); let _ = Psl::load(&p).registrable("a.b.co.uk"); } }
        } } assert!(n > 20, "{f}");
    }
}
#[test] fn pliki_list_i_dane_o_listach() {
    let t = Tmp::new("dane"); let m = json!({"easylist": {"etag": "\"ąę\"", "fetched": 1000.5, "ok": true, "tried": 1000.5}, "_build": {"dir": "build-3", "sig": "x"}}); let m = m.as_object().unwrap();
    catalog::save_meta(m, &t.0).unwrap(); assert_eq!(catalog::load_meta(&t.0), *m); std::fs::write(catalog::meta_path(&t.0), "{zepsute").unwrap(); assert!(catalog::load_meta(&t.0).is_empty());
    // wbudowana lista Luny kompiluje się bez błędów i daje reguły
    let out = t.0.join("out"); let cfg = catalog::build_config(&[], "", &t.0); let i = compiler::compile_lists(&cfg, &out, None).unwrap(); assert!(i["total"].as_i64().unwrap() > 0, "{i}"); let code = compiler::main(&["brak".into()]); assert_ne!(code, 0);
}
/// Decyzja nie wolniejsza niż w Pythonie (tam mediana ok. 45 µs na pełnych listach) – tu mała lista, więc duży zapas.
#[test] fn szybkosc() {
    let u = "https://cdn.przyklad.example/static/js/app/main.bundle.min.js?v=123456&lang=pl"; let t = Instant::now(); for _ in 0..2000 { std::hint::black_box(resources::known_library(std::hint::black_box(u), None)); } let a = t.elapsed() / 2000; println!("known_library {a:?}"); assert!(a.as_micros() < 15);
    let l: Vec<String> = (0..20000).map(|i| match i % 4 { 0 => format!("||ads{i}.example^"), 1 => format!("/banner{i}/*$image"), 2 => format!("-adv{i}-$script,third-party"), _ => format!("||cdn{i}.example/x/$domain=a{i}.pl|b{i}.pl") }).collect();
    let e = nf::NetEngine::from_bytes(&nf::compile_network(l.iter().map(|x| (&x[..], "t")), None).bytes()).unwrap(); let t = Instant::now(); for _ in 0..5000 { std::hint::black_box(e.matches(std::hint::black_box(u), "cdn.przyklad.example", "strona.pl", nf::RT::SCRIPT, "GET", "")); } let a = t.elapsed() / 5000; println!("decyzja {a:?}"); assert!(a.as_micros() < if cfg!(debug_assertions) { 200 } else { 30 });
    assert_eq!(py::quote("ż /"), "%C5%BC%20%2F"); assert!(scriptlets::available().len() > 50);
}
/// Prawdziwy Qt WebEngine: examples/klej.rs (cargo test buduje przykłady przed testami).
#[test] fn polaczenie_z_qt() {
    let me = std::env::current_exe().unwrap(); let exe = me.ancestors().map(|p| p.join("examples").join(if cfg!(windows) { "klej.exe" } else { "klej" })).find(|p| p.is_file()).expect("brak examples/klej – uruchom: cargo test -p luna-adblock"); let t = Tmp::new("klej");
    let o = std::process::Command::new(exe).arg(&t.0).env("QT_QPA_PLATFORM", "offscreen").output().unwrap(); let s = String::from_utf8_lossy(&o.stdout); println!("{s}"); assert!(o.status.success(), "{}\n{s}\n{}", o.status, String::from_utf8_lossy(&o.stderr));
}
