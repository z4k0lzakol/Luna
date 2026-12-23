// Drobne dodatki C++ do Qt, których nie obejmuje generator (rust/qt).
fn main() {
    let mut b = luna_budowa::cpp();
    // bez wpisu o Windows 10 system podaje programowi wersję 6.2 i silnik wpisuje ją do przedstawiania się stronom (python.exe ten wpis ma)
    let m = format!("{}/testy/windows10.manifest", std::env::var("CARGO_MANIFEST_DIR").unwrap()); println!("cargo:rerun-if-changed={m}");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") { println!("cargo:rustc-link-arg-examples=/MANIFEST:EMBED"); println!("cargo:rustc-link-arg-examples=/MANIFESTINPUT:{m}"); }
    // klasa strony z rust/qt (bez zmian), po której dziedziczy P_Page w dodatki.cpp
    let g = std::fs::read_to_string("../qt/cpp/gen_QtWebEngineCore.cpp").expect("rust/qt/cpp"); println!("cargo:rerun-if-changed=../qt/cpp/gen_QtWebEngineCore.cpp");
    let i = g.find("class L_QWebEnginePage").expect("klasa strony"); let n = g[i..].find("\n};").expect("koniec klasy strony") + 4; let out = std::env::var("OUT_DIR").unwrap();
    std::fs::write(format!("{out}/strona.h"), &g[i..i + n]).unwrap(); b.include(out);
    luna_budowa::dodatki_z(&mut b, "lunapage");
}
