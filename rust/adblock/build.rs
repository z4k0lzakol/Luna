// Dołącza oryginalne pliki z adblock/ (scriptlety, zasoby, filtry Luny) i kompiluje brakujące funkcje Qt (cpp/dodatki.cpp).
use std::{fmt::Write, path::Path};
fn main() {
    let ab = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../adblock"); let mut o = String::new();
    let list = |d: &str, ext: &str| { println!("cargo:rerun-if-changed={}", ab.join(d).display()); let mut v: Vec<_> = std::fs::read_dir(ab.join(d)).unwrap().flatten().map(|f| (f.file_name().into_string().unwrap(), f.path())).filter(|f| f.1.is_file() && f.0.ends_with(ext) && !f.0.ends_with(".py")).collect(); v.sort(); v };
    let _ = writeln!(o, "/// adblock/js/scriptlets: nazwa → treść\npub static SCRIPTLETS: &[(&str, &str)] = &["); for (n, p) in list("js/scriptlets", ".js") { let _ = writeln!(o, "({:?}, include_str!({p:?})),", n.trim_end_matches(".js")); }
    let _ = writeln!(o, "];\n/// adblock/res: plik → treść\npub static RES: &[(&str, &[u8])] = &["); for (n, p) in list("res", "") { let _ = writeln!(o, "({n:?}, include_bytes!({p:?})),"); } let _ = writeln!(o, "];");
    for (n, f) in [("RUNTIME", "js/runtime.js"), ("COSMETIC", "js/cosmetic.js"), ("YT_START", "js/youtube_start.js"), ("LUNA_FILTERS", "luna-filters.txt")] { let _ = writeln!(o, "pub static {n}: &str = include_str!({:?});", ab.join(f)); }
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("pliki.rs"), o).unwrap();

    let qt = std::env::var("QT_DIR").unwrap_or_else(|_| r"C:\Qt\6.11.2\msvc2022_64".into());
    println!("cargo:rerun-if-env-changed=QT_DIR"); println!("cargo:rerun-if-changed=cpp"); println!("cargo:rerun-if-changed=build.rs"); println!("cargo:rerun-if-changed=../qt/cpp/most.h");
    let mut b = cc::Build::new(); b.cpp(true).std("c++17").warnings(false).define("QT_NO_DEBUG", None).include(format!("{qt}/include")).include("../qt/cpp");
    for m in ["Core", "Gui", "Widgets", "Network", "Svg", "Multimedia", "PrintSupport", "WebEngineCore", "WebEngineWidgets", "Positioning", "WebChannel", "Qml", "Quick", "OpenGL"] { b.include(format!("{qt}/include/Qt{m}")); }
    for f in ["/Zc:__cplusplus", "/permissive-", "/utf-8", "/bigobj", "/EHsc"] { b.flag_if_supported(f); }
    b.file("cpp/dodatki.cpp").compile("lunaadblock");
}
