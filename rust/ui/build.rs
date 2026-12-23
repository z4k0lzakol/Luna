// Drobne dodatki C++ do Qt, których nie obejmuje generator (rust/qt).
fn main() {
    luna_budowa::dodatki("lunaui");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() { println!("cargo:rustc-link-lib=winmm"); }
}
