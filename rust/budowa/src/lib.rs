//! Wspólne dla wszystkich build.rs: gdzie jest Qt i jak kompilować dodatki C++ na Windows, Linuksie i Macu.
//! Ścieżka Qt: zmienna QT_DIR (na Windows domyślnie C:\Qt\6.11.3\msvc2022_64).
use std::{env, fs, path::Path};

const MODS: [&str; 14] = ["Core", "Gui", "Widgets", "Network", "Svg", "Multimedia", "PrintSupport", "WebEngineCore", "WebEngineWidgets", "Positioning", "WebChannel", "Qml", "Quick", "OpenGL"];
/// Moduły, z którymi łączy się program (pozostałe dociąga samo Qt).
const LINK: usize = 9;

pub fn qt() -> String {
    println!("cargo:rerun-if-env-changed=QT_DIR");
    env::var("QT_DIR").unwrap_or_else(|_| if cfg!(windows) { r"C:\Qt\6.11.3\msvc2022_64".into() } else { panic!("ustaw QT_DIR na folder Qt, np. ~/Qt/6.11.3/gcc_64") })
}
fn os() -> String { env::var("CARGO_CFG_TARGET_OS").unwrap() }
/// Kompilator C++ z nagłówkami Qt, także prywatnymi (Core, Gui, Widgets).
pub fn cpp() -> cc::Build {
    let qt = qt(); let mac = os() == "macos"; let mut b = cc::Build::new();
    b.cpp(true).std("c++17").warnings(false).define("QT_NO_DEBUG", None);
    for f in ["/Zc:__cplusplus", "/permissive-", "/utf-8", "/bigobj", "/EHsc"] { b.flag_if_supported(f); }
    if mac { b.flag(format!("-F{qt}/lib")); } b.include(format!("{qt}/include"));   // na Macu tylko moduły z samych nagłówków
    for m in MODS {
        // Mac: moduły są „frameworkami”, nagłówki leżą w lib/QtCore.framework/Headers
        let d = if mac { format!("{qt}/lib/Qt{m}.framework/Headers") } else { format!("{qt}/include/Qt{m}") }; b.include(&d);
        if ["Core", "Gui", "Widgets"].contains(&m) {
            let v = fs::read_dir(&d).ok().into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.starts_with(|c: char| c.is_ascii_digit())).unwrap_or_else(|| panic!("brak prywatnych nagłówków Qt w {d}"));
            b.include(format!("{d}/{v}")).include(format!("{d}/{v}/Qt{m}"));
        }
    }
    b
}
/// Typowy pakiet: cpp/dodatki.cpp z mostem z rust/qt.
pub fn dodatki(nazwa: &str) { let mut b = cpp(); dodatki_z(&mut b, nazwa); }
pub fn dodatki_z(b: &mut cc::Build, nazwa: &str) {
    for f in ["build.rs", "cpp", "../qt/cpp/most.h"] { if Path::new(f).exists() { println!("cargo:rerun-if-changed={f}"); } }
    b.include("../qt/cpp").file("cpp/dodatki.cpp").compile(nazwa);
}
/// Łączenie z bibliotekami Qt.
pub fn link() {
    let qt = qt(); let mac = os() == "macos"; println!("cargo:rustc-link-search={}={qt}/lib", if mac { "framework" } else { "native" });
    for m in &MODS[..LINK] { if mac { println!("cargo:rustc-link-lib=framework=Qt{m}"); } else { println!("cargo:rustc-link-lib=Qt6{m}"); } }
}
/// Gdzie gotowy program szuka Qt: obok siebie (AppImage: ../lib, Mac: Frameworks w pakiecie .app).
pub fn rpath() {
    match os().as_str() { "linux" => println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN/../lib"), "macos" => println!("cargo:rustc-link-arg-bins=-Wl,-rpath,@executable_path/../Frameworks"), _ => {} }
}
