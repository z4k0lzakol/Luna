//! Wartość dynamiczna odpowiadająca danym JSON w Lunie. `Dict` i `List` to wspólne uchwyty (jak w Pythonie):
//! klon wskazuje na te same dane, więc zmiana w jednym oknie jest widoczna w drugim.
use serde_json::Value as Json;
use std::{cell::RefCell, fmt, rc::Rc};

#[derive(Clone, Default)]
pub enum V { #[default] Null, Bool(bool), Int(i64), Num(f64), Str(Rc<str>), List(List), Dict(Dict) }
#[derive(Clone, Default)]
pub struct List(Rc<RefCell<Vec<V>>>);
#[derive(Clone, Default)]
pub struct Dict(Rc<RefCell<Vec<(Rc<str>, V)>>>);   // kolejność wpisów jak w Pythonie

impl V {
    pub fn is_null(&self) -> bool { matches!(self, V::Null) }
    /// Prawdziwość jak w Pythonie: `if x:`.
    pub fn truthy(&self) -> bool { match self { V::Null => false, V::Bool(b) => *b, V::Int(i) => *i != 0, V::Num(f) => *f != 0.0, V::Str(s) => !s.is_empty(), V::List(l) => l.len() > 0, V::Dict(d) => d.len() > 0 } }
    pub fn str(&self) -> Option<&str> { if let V::Str(s) = self { Some(s) } else { None } }
    /// Tekst albo pusty napis.
    pub fn s(&self) -> String { self.str().unwrap_or("").to_owned() }
    pub fn s_or(&self, d: &str) -> String { self.str().unwrap_or(d).to_owned() }
    /// `str(x)` z Pythona (liczby i wartości logiczne też).
    pub fn text(&self) -> String { match self { V::Null => "None".into(), V::Bool(true) => "True".into(), V::Bool(false) => "False".into(), V::Int(i) => i.to_string(), V::Num(f) => py_float(*f), V::Str(s) => s.to_string(), _ => self.dumps(None) } }
    pub fn int(&self) -> Option<i64> { match self { V::Int(i) => Some(*i), V::Bool(b) => Some(*b as i64), V::Num(f) if f.is_finite() => Some(*f as i64), _ => None } }
    pub fn i(&self) -> i64 { self.int().unwrap_or(0) }
    pub fn i_or(&self, d: i64) -> i64 { self.int().unwrap_or(d) }
    pub fn num(&self) -> Option<f64> { match self { V::Num(f) => Some(*f), V::Int(i) => Some(*i as f64), V::Bool(b) => Some(*b as i64 as f64), _ => None } }
    pub fn f(&self) -> f64 { self.num().unwrap_or(0.0) }
    pub fn f_or(&self, d: f64) -> f64 { self.num().unwrap_or(d) }
    /// Wartość logiczna; gdy brak – `d`.
    pub fn b_or(&self, d: bool) -> bool { if self.is_null() { d } else { self.truthy() } }
    pub fn dict(&self) -> Option<Dict> { if let V::Dict(d) = self { Some(d.clone()) } else { None } }
    /// Słownik albo nowy, pusty (niezwiązany z danymi) – do samego czytania.
    pub fn d(&self) -> Dict { self.dict().unwrap_or_default() }
    pub fn list(&self) -> Option<List> { if let V::List(l) = self { Some(l.clone()) } else { None } }
    pub fn l(&self) -> List { self.list().unwrap_or_default() }
    /// `x.get(k)` dla słownika, inaczej Null.
    pub fn get(&self, k: &str) -> V { if let V::Dict(d) = self { d.get(k) } else { V::Null } }
    /// `x[i]` dla listy (ujemne od końca), inaczej Null.
    pub fn at(&self, i: i64) -> V { if let V::List(l) = self { l.at(i) } else { V::Null } }
    pub fn parse(s: &str) -> Option<V> { serde_json::from_str::<Json>(s).ok().map(V::from) }
    pub fn json(&self) -> Json { match self { V::Null => Json::Null, V::Bool(b) => (*b).into(), V::Int(i) => (*i).into(), V::Num(f) => serde_json::Number::from_f64(*f).map_or(Json::Null, Json::Number), V::Str(s) => Json::String(s.to_string()), V::List(l) => l.iter().map(|v| v.json()).collect(), V::Dict(d) => Json::Object(d.items().into_iter().map(|(k, v)| (k.to_string(), v.json())).collect()) } }
    /// Głęboka kopia (`copy.deepcopy`).
    pub fn deep(&self) -> V { match self { V::List(l) => V::List(l.iter().map(|v| v.deep()).collect()), V::Dict(d) => V::Dict(d.items().into_iter().map(|(k, v)| (k, v.deep())).collect()), x => x.clone() } }
    /// Zapis jak `json.dumps(x, ensure_ascii=False, indent=…)`; `None` – jedna linia z ", " i ": ".
    pub fn dumps(&self, indent: Option<usize>) -> String { let mut o = String::new(); self.w(&mut o, indent, 0, (", ", ": ")); o }
    /// `separators=(",", ":")`.
    pub fn compact(&self) -> String { let mut o = String::new(); self.w(&mut o, None, 0, (",", ":")); o }
    fn w(&self, o: &mut String, ind: Option<usize>, lvl: usize, sep: (&str, &str)) {
        let nl = |o: &mut String, l: usize| if let Some(n) = ind { o.push('\n'); o.extend(std::iter::repeat_n(' ', n * l)); };
        let comma = if ind.is_some() { "," } else { sep.0 };
        match self {
            V::Null => o.push_str("null"), V::Bool(b) => o.push_str(if *b { "true" } else { "false" }), V::Int(i) => o.push_str(&i.to_string()),
            V::Num(f) => o.push_str(&if f.is_finite() { py_float(*f) } else { "null".into() }),
            V::Str(s) => o.push_str(&serde_json::to_string(&**s).unwrap()),
            V::List(l) => { let v = l.to_vec(); if v.is_empty() { o.push_str("[]"); return; } o.push('['); for (i, x) in v.iter().enumerate() { if i > 0 { o.push_str(comma); } nl(o, lvl + 1); x.w(o, ind, lvl + 1, sep); } nl(o, lvl); o.push(']'); }
            V::Dict(d) => { let v = d.items(); if v.is_empty() { o.push_str("{}"); return; } o.push('{'); for (i, (k, x)) in v.iter().enumerate() { if i > 0 { o.push_str(comma); } nl(o, lvl + 1); o.push_str(&serde_json::to_string(&**k).unwrap()); o.push_str(sep.1); x.w(o, ind, lvl + 1, sep); } nl(o, lvl); o.push('}'); }
        }
    }
}
/// `repr(float)` z Pythona: 5 → "5.0", 1e16 → "1e+16", 1e-5 → "1e-05".
pub fn py_float(f: f64) -> String {
    if f.is_nan() { return "nan".into(); } if f.is_infinite() { return if f > 0.0 { "inf" } else { "-inf" }.into(); }
    let a = f.abs();
    // najkrótszy zapis; przy dwóch równie bliskich Python bierze cyfrę parzystą (Rust – większą)
    let sh = format!("{f:e}"); let digits = sh.split('e').next().unwrap().bytes().filter(u8::is_ascii_digit).count();
    let even = format!("{f:.*e}", digits - 1); let e = if even.parse() == Ok(f) { even } else { sh };
    if a != 0.0 && !(1e-4..1e16).contains(&a) { let (m, e) = e.split_once('e').unwrap(); let n: i32 = e.parse().unwrap(); return format!("{m}e{}{:02}", if n < 0 { '-' } else { '+' }, n.abs()); }
    // z postaci „d.ddde±n” na zwykły zapis dziesiętny
    let (m, x) = e.split_once('e').unwrap(); let x: i32 = x.parse().unwrap(); let neg = m.starts_with('-');
    let d: String = m.chars().filter(char::is_ascii_digit).collect(); let n = x + 1;
    let r = if n <= 0 { format!("0.{}{d}", "0".repeat(-n as usize)) } else if d.len() <= n as usize { format!("{d}{}.0", "0".repeat(n as usize - d.len())) } else { format!("{}.{}", &d[..n as usize], &d[n as usize..]) };
    if neg { format!("-{r}") } else { r }
}
impl fmt::Debug for V { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(&self.dumps(None)) } }
impl fmt::Debug for Dict { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { V::Dict(self.clone()).fmt(f) } }
impl fmt::Debug for List { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { V::List(self.clone()).fmt(f) } }
/// Równość wartości jak w Pythonie (1 == 1.0; słowniki bez względu na kolejność).
impl PartialEq for V { fn eq(&self, o: &V) -> bool { match (self, o) { (V::Null, V::Null) => true, (V::Str(a), V::Str(b)) => a == b, (V::List(a), V::List(b)) => a.same(b) || a.to_vec() == b.to_vec(), (V::Dict(a), V::Dict(b)) => a.same(b) || (a.len() == b.len() && a.items().iter().all(|(k, v)| b.has(k) && b.get(k) == *v)), (V::Int(a), V::Int(b)) => a == b, (a, b) => matches!((a.num(), b.num()), (Some(x), Some(y)) if x == y) } } }
impl PartialEq<str> for V { fn eq(&self, o: &str) -> bool { self.str() == Some(o) } }
impl PartialEq<&str> for V { fn eq(&self, o: &&str) -> bool { self.str() == Some(*o) } }
impl PartialEq for Dict { fn eq(&self, o: &Dict) -> bool { V::Dict(self.clone()) == V::Dict(o.clone()) } }
impl PartialEq for List { fn eq(&self, o: &List) -> bool { V::List(self.clone()) == V::List(o.clone()) } }

impl List {
    pub fn new() -> List { List::default() }
    /// `a is b`
    pub fn same(&self, o: &List) -> bool { Rc::ptr_eq(&self.0, &o.0) }
    pub fn len(&self) -> usize { self.0.borrow().len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn at(&self, i: i64) -> V { let v = self.0.borrow(); let n = if i < 0 { i + v.len() as i64 } else { i }; v.get(n as usize).cloned().unwrap_or_default() }
    pub fn set(&self, i: usize, x: impl Into<V>) { let x = x.into(); if let Some(p) = self.0.borrow_mut().get_mut(i) { *p = x; } }
    pub fn push(&self, x: impl Into<V>) { self.0.borrow_mut().push(x.into()); }
    pub fn insert(&self, i: usize, x: impl Into<V>) { let x = x.into(); let mut v = self.0.borrow_mut(); let i = i.min(v.len()); v.insert(i, x); }
    pub fn remove(&self, i: usize) -> V { let mut v = self.0.borrow_mut(); if i < v.len() { v.remove(i) } else { V::Null } }
    pub fn pop(&self) -> Option<V> { self.0.borrow_mut().pop() }
    pub fn truncate(&self, n: usize) { self.0.borrow_mut().truncate(n); }
    pub fn clear(&self) { self.0.borrow_mut().clear(); }
    /// `l[:] = …` – podmienia zawartość, uchwyt zostaje ten sam.
    pub fn replace(&self, v: Vec<V>) { *self.0.borrow_mut() = v; }
    /// Kopia zawartości; po niej można bezpiecznie chodzić i zmieniać listę.
    pub fn to_vec(&self) -> Vec<V> { self.0.borrow().clone() }
    pub fn iter(&self) -> std::vec::IntoIter<V> { self.to_vec().into_iter() }
    pub fn retain(&self, f: impl Fn(&V) -> bool) { let v: Vec<V> = self.iter().filter(|x| f(x)).collect(); self.replace(v); }
    pub fn contains(&self, x: &V) -> bool { self.iter().any(|v| v == *x) }
    pub fn has_str(&self, x: &str) -> bool { self.0.borrow().iter().any(|v| v.str() == Some(x)) }
    pub fn strs(&self) -> Vec<String> { self.iter().map(|v| v.s()).collect() }
}
impl FromIterator<V> for List { fn from_iter<I: IntoIterator<Item = V>>(i: I) -> List { List(Rc::new(RefCell::new(i.into_iter().collect()))) } }
impl Dict {
    pub fn new() -> Dict { Dict::default() }
    pub fn same(&self, o: &Dict) -> bool { Rc::ptr_eq(&self.0, &o.0) }
    pub fn len(&self) -> usize { self.0.borrow().len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn has(&self, k: &str) -> bool { self.0.borrow().iter().any(|x| &*x.0 == k) }
    pub fn get(&self, k: &str) -> V { self.0.borrow().iter().find(|x| &*x.0 == k).map(|x| x.1.clone()).unwrap_or_default() }
    pub fn set(&self, k: &str, v: impl Into<V>) { let v = v.into(); let mut d = self.0.borrow_mut(); let old; if let Some(p) = d.iter_mut().find(|x| &*x.0 == k) { old = std::mem::replace(&mut p.1, v); } else { d.push((k.into(), v)); return; } drop(d); drop(old); }
    pub fn pop(&self, k: &str) -> V { let mut d = self.0.borrow_mut(); match d.iter().position(|x| &*x.0 == k) { Some(i) => d.remove(i).1, None => V::Null } }
    /// `d.setdefault(k, {})` – ten sam, wspólny słownik.
    pub fn sub(&self, k: &str) -> Dict { if let V::Dict(d) = self.get(k) { return d; } let d = Dict::new(); self.set(k, d.clone()); d }
    /// `d.setdefault(k, [])`
    pub fn sublist(&self, k: &str) -> List { if let V::List(l) = self.get(k) { return l; } let l = List::new(); self.set(k, l.clone()); l }
    pub fn setdefault(&self, k: &str, v: impl Into<V>) -> V { if !self.has(k) { self.set(k, v); } self.get(k) }
    pub fn items(&self) -> Vec<(Rc<str>, V)> { self.0.borrow().clone() }
    pub fn keys(&self) -> Vec<String> { self.0.borrow().iter().map(|x| x.0.to_string()).collect() }
    pub fn values(&self) -> Vec<V> { self.0.borrow().iter().map(|x| x.1.clone()).collect() }
    pub fn update(&self, o: &Dict) { for (k, v) in o.items() { self.set(&k, v); } }
    pub fn clear(&self) { self.0.borrow_mut().clear(); }
    /// Płytka kopia (`dict(d)`).
    pub fn copy(&self) -> Dict { self.items().into_iter().collect() }
}
impl FromIterator<(Rc<str>, V)> for Dict { fn from_iter<I: IntoIterator<Item = (Rc<str>, V)>>(i: I) -> Dict { let d = Dict::new(); for (k, v) in i { d.set(&k, v); } d } }
macro_rules! from { ($($t:ty => |$x:ident| $e:expr),* $(,)?) => { $(impl From<$t> for V { fn from($x: $t) -> V { $e } })* } }
from! { bool => |x| V::Bool(x), i64 => |x| V::Int(x), i32 => |x| V::Int(x as i64), u32 => |x| V::Int(x as i64), usize => |x| V::Int(x as i64), f64 => |x| V::Num(x), &str => |x| V::Str(x.into()), String => |x| V::Str(x.into()), &String => |x| V::Str(x.as_str().into()), Rc<str> => |x| V::Str(x), List => |x| V::List(x), Dict => |x| V::Dict(x), &List => |x| V::List(x.clone()), &Dict => |x| V::Dict(x.clone()), &V => |x| x.clone() }
impl<T: Into<V>> From<Option<T>> for V { fn from(x: Option<T>) -> V { x.map_or(V::Null, Into::into) } }
impl<T: Into<V>> From<Vec<T>> for V { fn from(x: Vec<T>) -> V { V::List(x.into_iter().map(Into::into).collect()) } }
impl From<Json> for V { fn from(j: Json) -> V { match j { Json::Null => V::Null, Json::Bool(b) => V::Bool(b), Json::Number(n) => n.as_i64().map(V::Int).unwrap_or_else(|| V::Num(n.as_f64().unwrap_or(0.0))), Json::String(s) => V::Str(s.into()), Json::Array(a) => V::List(a.into_iter().map(V::from).collect()), Json::Object(o) => V::Dict(o.into_iter().map(|(k, v)| (k.into(), v.into())).collect()) } } }
/// `dict!{"a" => 1, "b" => "x"}` / `list![1, "x"]`
#[macro_export] macro_rules! dict { ($($k:expr => $v:expr),* $(,)?) => {{ let d = $crate::Dict::new(); $( d.set($k, $v); )* d }} }
#[macro_export] macro_rules! list { ($($v:expr),* $(,)?) => {{ let l = $crate::List::new(); $( l.push($v); )* l }} }

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn wspolna_referencja() { let d = dict!{"a" => 1}; let l = list![d.clone()]; l.at(0).d().set("a", 2); assert_eq!(d.get("a"), V::Int(2)); let e = d.sub("x"); e.set("y", true); assert!(d.get("x").get("y").truthy()); }
    #[test] fn zapis_jak_python() {
        let d = dict!{"ż" => list![1, 2.0, V::Null], "e" => Dict::new(), "s" => "a\"\n", "f" => 1e-5, "g" => 1e16};
        assert_eq!(V::Dict(d.clone()).dumps(Some(1)), "{\n \"ż\": [\n  1,\n  2.0,\n  null\n ],\n \"e\": {},\n \"s\": \"a\\\"\\n\",\n \"f\": 1e-05,\n \"g\": 1e+16\n}");
        assert_eq!(V::parse(&V::from(&d).dumps(None)).unwrap(), V::Dict(d));
    }
    #[test] fn ulamki_jak_python() {   // plik "bity;repr" z Pythona (LUNA_ULAMKI), gdy podany
        assert_eq!([0.0, -0.0, 5.0, -2.5, 0.1, 1e-4, 9.9e-5, 1e15, 570073644471774.2, 123456.789].map(py_float), ["0.0", "-0.0", "5.0", "-2.5", "0.1", "0.0001", "9.9e-05", "1000000000000000.0", "570073644471774.2", "123456.789"].map(String::from));
        if let Ok(p) = std::env::var("LUNA_ULAMKI") { let mut n = 0; for l in std::fs::read_to_string(p).unwrap().lines() { let (b, r) = l.split_once(';').unwrap(); assert_eq!(py_float(f64::from_bits(b.parse().unwrap())), r); n += 1; } println!("porównano {n}"); }
    }
    #[test] fn rownosc() { assert!(V::Int(1) == V::Num(1.0) && V::parse("{\"a\":1,\"b\":2}") == V::parse("{\"b\":2,\"a\":1}") && V::Null != V::Int(0)); }
}
