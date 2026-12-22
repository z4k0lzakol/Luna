//! Zwykłe funkcje dla porównania z oryginałem (testy/funkcje.py): plik JSON z wywołaniami → plik z wynikami.
use luna_base::{json_dumps, json_loads};
use luna_core::{qt::*, *};
use luna_page::*;
use std::{cell::RefCell, path::Path, rc::Rc};
struct Psl;
impl Shield for Psl {
    fn install(&self, _: &QWebEngineProfile) {} fn prepare(&self, _: &QWebEnginePage, _: &QUrl, _: bool) {} fn popup_blocked(&self, _: &QUrl, _: &QUrl) -> bool { false } fn has_psl(&self) -> bool { true }
    fn registrable(&self, h: &str) -> String { let s = self.public_suffix(h); if s == h { return s; } format!("{}.{s}", h[..h.len() - s.len() - 1].rsplit('.').next().unwrap()) }
    fn public_suffix(&self, h: &str) -> String { let l: Vec<&str> = h.split('.').collect(); (0..l.len()).map(|i| l[i..].join(".")).find(|s| ["pl", "com", "com.pl", "github.io", "co.uk", "uk", "io"].contains(&s.as_str())).unwrap_or(l[l.len() - 1].into()) }
}
fn pairs(v: Vec<(String, String)>) -> V { v.into_iter().map(|(a, b)| V::from(vec![a, b])).collect::<List>().into() }
fn free(name: &str, k: i64) -> String {
    let busy = RefCell::new(vec![name.to_lowercase()]); let mut n = name.to_owned();
    for _ in 0..k { n = free_name(Path::new("C:/zz/nie ma").join(name).as_path(), |q| busy.borrow().contains(&q.file_name().unwrap().to_string_lossy().to_lowercase())).unwrap(); busy.borrow_mut().push(n.to_lowercase()); } n
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); set_shield(Some(Rc::new(Psl))); let t = json_loads(&std::fs::read_to_string(&a[1]).unwrap()).unwrap().l(); let o = List::new();
    for c in t.iter() {
        let s = |i: i64| c.at(i).s(); let x = s(1); let x = x.as_str();
        let r: V = match s(0).as_str() {
            "clean_url" => clean_url(x).into(), "clean_url_old" => clean_url_old(x).into(), "key" => Highlights::key(x).into(), "origin_of" => origin_of(x).into(), "same_site" => same_site(x, &s(2)).into(), "youtube_id" => youtube_id(&QUrl::new_s(x)).into(),
            "lang_code" => lang_code(x).into(), "lang_name" => lang_name(x).into(), "fold" => fold(x).into(), "error_page_js" => error_page_js(x, &s(2), c.at(3).i(), &s(4), c.at(5).truthy()).into(), "unquote" => unquote(x).into(), "qsl" => pairs(parse_qsl(x, c.at(2).truthy())), "langs" => pairs(langs_sorted()),
            "net_error_text" => { let (a, b, t, r) = net_error_text(c.at(1).i(), &s(2), c.at(3).truthy()); [V::from(a), b.into(), t.into(), r.into()].into_iter().collect::<List>().into() }
            "error_icon" => error_icon_svg(x, &s(2)).into(), "perm" => perm_name(c.at(1).i()).into(), "free_name" => free(x, c.at(2).i()).into(), "js_str" => js_str(x).into(), "base_domain" => luna_secure::base_domain(x).into(),
            "dark" => { let d = luna_base::txt::DARK().d(); d.set("on", c.at(1)); d.set("except", c.at(2)); dark_for(&s(3)).into() } n => panic!("{n}"),
        }; o.push(r);
    }
    std::fs::write(&a[2], json_dumps(&o.into(), None)).unwrap();
}
