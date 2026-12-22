//! Serwer dla testów w Pythonie: wiersz JSON [nazwa, argumenty] na wejściu → wiersz JSON na wyjściu.
//! Z przełącznikiem --luna-adblock-compile działa jak podproces kompilatora.
#[path = "../tests/rpc/mod.rs"] mod rpc;
use std::io::{BufRead, Write};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); if a.first().is_some_and(|x| x == "--luna-adblock-compile") { std::process::exit(luna_adblock::compiler::main(&a[1..])) }
    let run = || { let mut s = rpc::Server::default(); let mut o = std::io::stdout().lock();
        for l in std::io::stdin().lock().lines() { let Ok(l) = l else { break }; let v: serde_json::Value = serde_json::from_str(&l).expect("wiersz JSON"); let r = s.call(v[0].as_str().unwrap_or(""), v[1].as_array().map_or(&[], |x| &x[..])); writeln!(o, "{r}").unwrap(); o.flush().unwrap(); } };
    std::thread::Builder::new().stack_size(64 << 20).spawn(run).unwrap().join().unwrap();
}
