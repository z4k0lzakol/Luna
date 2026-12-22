// Kompiluje warstwę C++ i wskazuje biblioteki Qt. Ścieżka Qt: zmienna QT_DIR (domyślnie C:\Qt\6.11.2\msvc2022_64).
fn main() {
    let qt = std::env::var("QT_DIR").unwrap_or_else(|_| r"C:\Qt\6.11.2\msvc2022_64".into());
    println!("cargo:rerun-if-env-changed=QT_DIR"); println!("cargo:rerun-if-changed=cpp");
    let mods = ["Core", "Gui", "Widgets", "Network", "Svg", "Multimedia", "PrintSupport", "WebEngineCore", "WebEngineWidgets"];
    let mut b = cc::Build::new();
    b.cpp(true).std("c++17").warnings(false).define("QT_NO_DEBUG", None).include(format!("{qt}/include"));
    for m in mods.iter().chain(&["Positioning", "WebChannel", "Qml", "Quick", "OpenGL"]) { b.include(format!("{qt}/include/Qt{m}")); }
    // prywatne nagłówki (most.cpp: rozpoznanie obiektu w trakcie niszczenia)
    let v = std::fs::read_dir(format!("{qt}/include/QtCore")).ok().into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.starts_with(|c: char| c.is_ascii_digit())).expect("brak prywatnych nagłówków Qt");
    for m in ["Core", "Gui", "Widgets"] { b.include(format!("{qt}/include/Qt{m}/{v}")).include(format!("{qt}/include/Qt{m}/{v}/Qt{m}")); }
    for f in ["/Zc:__cplusplus", "/permissive-", "/utf-8", "/bigobj", "/EHsc"] { b.flag_if_supported(f); }
    for f in std::fs::read_dir("cpp").unwrap().flatten() { if f.path().extension().is_some_and(|x| x == "cpp") { b.file(f.path()); } }
    b.compile("lunaqt");
    println!("cargo:rustc-link-search=native={qt}/lib");
    for m in mods { println!("cargo:rustc-link-lib=Qt6{m}"); }
}
