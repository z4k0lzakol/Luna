// Drobne dodatki C++ do Qt, których nie obejmuje generator (rust/qt). Ścieżka Qt jak w rust/qt/build.rs.
fn main() {
    let qt = std::env::var("QT_DIR").unwrap_or_else(|_| r"C:\Qt\6.11.2\msvc2022_64".into());
    println!("cargo:rerun-if-env-changed=QT_DIR"); println!("cargo:rerun-if-changed=cpp"); println!("cargo:rerun-if-changed=../qt/cpp/most.h");
    let mut b = cc::Build::new();
    b.cpp(true).std("c++17").warnings(false).define("QT_NO_DEBUG", None).include("../qt/cpp").include(format!("{qt}/include"));
    for m in ["Core", "Gui", "Widgets", "Network", "Svg", "Multimedia", "PrintSupport", "WebEngineCore", "WebEngineWidgets", "Positioning", "WebChannel", "Qml", "Quick", "OpenGL"] { b.include(format!("{qt}/include/Qt{m}")); }
    for f in ["/Zc:__cplusplus", "/permissive-", "/utf-8", "/bigobj", "/EHsc"] { b.flag_if_supported(f); }
    // bez wpisu o Windows 10 system podaje programowi wersję 6.2 i silnik wpisuje ją do przedstawiania się stronom (python.exe ten wpis ma)
    let m = format!("{}/testy/windows10.manifest", std::env::var("CARGO_MANIFEST_DIR").unwrap()); println!("cargo:rerun-if-changed={m}");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") { println!("cargo:rustc-link-arg-examples=/MANIFEST:EMBED"); println!("cargo:rustc-link-arg-examples=/MANIFESTINPUT:{m}"); }
    // klasa strony z rust/qt (bez zmian), po której dziedziczy P_Page w dodatki.cpp
    let g = std::fs::read_to_string("../qt/cpp/gen_QtWebEngineCore.cpp").expect("rust/qt/cpp"); println!("cargo:rerun-if-changed=../qt/cpp/gen_QtWebEngineCore.cpp");
    let i = g.find("class L_QWebEnginePage").expect("klasa strony"); let n = g[i..].find("\n};").expect("koniec klasy strony") + 4; let out = std::env::var("OUT_DIR").unwrap();
    std::fs::write(format!("{out}/strona.h"), &g[i..i + n]).unwrap(); b.include(out);
    b.file("cpp/dodatki.cpp").compile("lunapage");
}
