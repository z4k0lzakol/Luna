// Kompiluje warstwę C++ i wskazuje biblioteki Qt (ścieżka: zmienna QT_DIR – patrz rust/budowa).
fn main() {
    println!("cargo:rerun-if-changed=cpp"); println!("cargo:rerun-if-changed=build.rs"); let mut b = luna_budowa::cpp();
    for f in std::fs::read_dir("cpp").unwrap().flatten() { if f.path().extension().is_some_and(|x| x == "cpp") { b.file(f.path()); } }
    b.compile("lunaqt"); luna_budowa::link();
}
