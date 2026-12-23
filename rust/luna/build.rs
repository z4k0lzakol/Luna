// Dodatki C++ do Qt (jak w pozostałych pakietach) oraz zasoby luna.exe: ikona, manifest Windows 10 i opis pliku.
use std::{env, fs, path::Path};

/// Jeden zasób w formacie .res: nagłówek + dane, wyrównane do 4 bajtów.
fn res(out: &mut Vec<u8>, kind: u16, id: u16, lang: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes()); out.extend(32u32.to_le_bytes());
    for x in [0xffff, kind, 0xffff, id] { out.extend(x.to_le_bytes()); }
    out.extend(0u32.to_le_bytes()); out.extend(0x1030u16.to_le_bytes()); out.extend(lang.to_le_bytes()); out.extend([0; 8]);
    out.extend(data); while out.len() % 4 != 0 { out.push(0); }
}
/// Blok VERSIONINFO: długość, długość wartości, rodzaj, nazwa, wartość, bloki podrzędne.
fn block(name: &str, text: bool, val: &[u8], kids: &[Vec<u8>]) -> Vec<u8> {
    let pad = |v: &mut Vec<u8>| while v.len() % 4 != 0 { v.push(0); };
    let n = if text { val.len() / 2 } else { val.len() }; let mut v = vec![0, 0]; v.extend((n as u16).to_le_bytes()); v.extend((text as u16).to_le_bytes()); v.extend(wide(name));
    pad(&mut v); v.extend(val); for k in kids { pad(&mut v); v.extend(k); }
    let n = v.len() as u16; v[..2].copy_from_slice(&n.to_le_bytes()); v
}
fn wide(s: &str) -> Vec<u8> { s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect() }

/// luna.res: ikona Luny (luna.ico) i „Szczegóły” pliku w Eksploratorze (jak w packaging/luna.spec).
fn resources(ico: &[u8], ver: &str) -> Vec<u8> {
    let mut o = vec![0, 0, 0, 0, 32, 0, 0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff, 0, 0]; o.extend([0; 16]);
    let u = |i: usize| u32::from_le_bytes(ico[i..i + 4].try_into().unwrap()) as usize; let n = u16::from_le_bytes([ico[4], ico[5]]) as usize; let mut group = ico[..6].to_vec();
    for i in 0..n {
        let e = 6 + 16 * i; res(&mut o, 3, i as u16 + 1, 0, &ico[u(e + 12)..u(e + 12) + u(e + 8)]);
        group.extend(&ico[e..e + 12]); group.extend((i as u16 + 1).to_le_bytes());
    }
    res(&mut o, 14, 1, 0, &group);
    let p: Vec<u32> = ver.split('.').map(|x| x.parse().unwrap_or(0)).chain([0; 4]).take(4).collect(); let (hi, lo) = (p[0] << 16 | p[1], p[2] << 16 | p[3]);
    let fixed: Vec<u8> = [0xfeef04bd, 0x10000, hi, lo, hi, lo, 0x3f, 0, 0x40004, 1, 0, 0, 0].iter().flat_map(|x: &u32| x.to_le_bytes()).collect();
    let texts: Vec<Vec<u8>> = [("CompanyName", "Kasper Stęclik"), ("FileDescription", "Luna – przeglądarka"), ("FileVersion", ver), ("InternalName", "Luna"), ("LegalCopyright", "Kasper Stęclik – GNU GPL v3"), ("OriginalFilename", "Luna.exe"), ("ProductName", "Luna"), ("ProductVersion", ver)]
        .iter().map(|(k, v)| block(k, true, &wide(v), &[])).collect();
    let strings = block("StringFileInfo", true, &[], &[block("041504B0", true, &[], &texts)]);
    let vars = block("VarFileInfo", true, &[], &[block("Translation", false, &[0x15, 0x04, 0xb0, 0x04], &[])]);
    res(&mut o, 16, 1, 0x415, &block("VS_VERSION_INFO", false, &fixed, &[strings, vars])); o
}
fn main() {
    let qt = env::var("QT_DIR").unwrap_or_else(|_| r"C:\Qt\6.11.2\msvc2022_64".into()); let here = env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rerun-if-env-changed=QT_DIR"); for f in ["build.rs", "cpp", "luna.manifest", "../../luna.ico", "../qt/cpp/most.h"] { println!("cargo:rerun-if-changed={f}"); }
    let mut b = cc::Build::new();
    b.cpp(true).std("c++17").warnings(false).define("QT_NO_DEBUG", None).include("../qt/cpp").include(format!("{qt}/include"));
    for m in ["Core", "Gui", "Widgets", "Network", "Svg", "Multimedia", "PrintSupport", "WebEngineCore", "WebEngineWidgets", "Positioning", "WebChannel", "Qml", "Quick", "OpenGL"] { b.include(format!("{qt}/include/Qt{m}")); }
    for f in ["/Zc:__cplusplus", "/permissive-", "/utf-8", "/bigobj", "/EHsc"] { b.flag_if_supported(f); }
    b.file("cpp/dodatki.cpp").compile("lunaokno");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let ico = fs::read(Path::new(&here).join("../../luna.ico")).expect("brak luna.ico"); let r = Path::new(&env::var("OUT_DIR").unwrap()).join("luna.res");
        fs::write(&r, resources(&ico, &env::var("CARGO_PKG_VERSION").unwrap())).unwrap();
        println!("cargo:rustc-link-arg-bins={}", r.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED"); println!("cargo:rustc-link-arg=/MANIFESTINPUT:{here}/luna.manifest");
    }
}
