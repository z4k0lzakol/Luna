// Drobne dodatki C++ do Qt, których nie obejmuje generator (rust/qt). Ścieżka Qt jak w rust/qt/build.rs.
fn main() {
    let qt = std::env::var("QT_DIR").unwrap_or_else(|_| r"C:\Qt\6.11.2\msvc2022_64".into());
    println!("cargo:rerun-if-env-changed=QT_DIR"); println!("cargo:rerun-if-changed=cpp"); println!("cargo:rerun-if-changed=../qt/cpp/most.h");
    let mut b = cc::Build::new();
    b.cpp(true).std("c++17").warnings(false).define("QT_NO_DEBUG", None).include("../qt/cpp").include(format!("{qt}/include"));
    for m in ["Core", "Gui", "Widgets", "Network", "Svg", "Multimedia", "PrintSupport", "WebEngineCore", "WebEngineWidgets", "Positioning", "WebChannel", "Qml", "Quick", "OpenGL"] { b.include(format!("{qt}/include/Qt{m}")); }
    for f in ["/Zc:__cplusplus", "/permissive-", "/utf-8", "/bigobj", "/EHsc"] { b.flag_if_supported(f); }
    let v = std::fs::read_dir(format!("{qt}/include/QtCore")).ok().into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.starts_with(|c: char| c.is_ascii_digit())).expect("brak prywatnych nagłówków QtCore");
    b.include(format!("{qt}/include/QtCore/{v}")).include(format!("{qt}/include/QtCore/{v}/QtCore"));   // private/qobject_p.h
    b.file("cpp/dodatki.cpp").compile("lunaui");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() { println!("cargo:rustc-link-lib=winmm"); }
}
