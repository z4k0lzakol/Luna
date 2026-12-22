// Drobne dodatki C++ do Qt, których nie obejmuje generator (rust/qt). Ścieżka Qt jak w rust/qt/build.rs.
fn main() {
    let qt = std::env::var("QT_DIR").unwrap_or_else(|_| r"C:\Qt\6.11.2\msvc2022_64".into());
    println!("cargo:rerun-if-env-changed=QT_DIR"); println!("cargo:rerun-if-changed=cpp");
    let mut b = cc::Build::new();
    b.cpp(true).std("c++17").warnings(false).define("QT_NO_DEBUG", None).include(format!("{qt}/include")).include(format!("{qt}/include/QtCore")).include(format!("{qt}/include/QtGui")).include(format!("{qt}/include/QtWidgets"));
    for f in ["/Zc:__cplusplus", "/permissive-", "/utf-8", "/EHsc"] { b.flag_if_supported(f); }
    b.file("cpp/dodatki.cpp").compile("lunabase");
}
