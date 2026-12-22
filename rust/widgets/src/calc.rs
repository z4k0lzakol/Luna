//! Bezpieczny kalkulator (`safe_eval`): liczby, + - * / // % ** ( ) i wybrane funkcje, z arytmetyką jak w Pythonie
//! (duże liczby całkowite, dzielenie w dół, liczby zespolone w środku obliczeń). Bez wykonywania kodu.
use crate::fmt::py_g;
use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use num_traits::{FromPrimitive, One, Signed, ToPrimitive, Zero};
use regex::Regex;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

/// Wartość pośrednia: bool, int, float albo complex.
#[derive(Clone, Debug, PartialEq)]
pub enum Num { B(bool), I(BigInt), F(f64), C(f64, f64) }
use Num::*;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Op { Add, Sub, Mul, Div, Floor, Mod, Pow }
enum Node { Val(Num), Name(String), Bin(Op, Box<Node>, Box<Node>), Un(bool, Box<Node>), Call(String, Box<Node>), Bad }
#[derive(Clone, PartialEq, Debug)]
enum Tok { Num(Num), Name(String), Op(Op), L, R }

const MAX_DIGITS: usize = 4300;   // sys.get_int_max_str_digits()
const MAX_DEPTH: usize = 975;     // limit zagnieżdżenia wywołań w Pythonie

fn tokens(s: &str) -> Option<Vec<Tok>> {
    static FLOAT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:(?:[0-9](?:_?[0-9])*\.(?:[0-9](?:_?[0-9])*)?|\.[0-9](?:_?[0-9])*)(?:[eE][-+]?[0-9](?:_?[0-9])*)?|[0-9](?:_?[0-9])*[eE][-+]?[0-9](?:_?[0-9])*)").unwrap());
    static INT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:0[xX](?:_?[0-9a-fA-F])+|0[oO](?:_?[0-7])+|0[bB](?:_?[01])+|0(?:_?0)*|[1-9](?:_?[0-9])*)").unwrap());
    let ident = |c: char| c == '_' || c.is_alphanumeric() || (!c.is_ascii() && !c.is_whitespace());
    let (mut out, mut i, mut depth) = (vec![], 0, 0usize);
    while let Some(c) = s[i..].chars().next() {
        let r = &s[i..];
        match c {
            ' ' | '\t' | '\x0c' => { i += 1; continue; }
            '#' => { i += r.find(['\n', '\r']).unwrap_or(r.len()); continue; }
            '\n' | '\r' if out.is_empty() => {   // wiersze z samym komentarzem przed wyrażeniem; wcięcie po nich to błąd
                i += 1; let l = &s[i..]; let t = l.trim_start_matches([' ', '\t', '\x0c']); let pre = &l[..l.len() - t.len()];
                if !t.starts_with(['#', '\n', '\r']) && pre.rsplit('\x0c').next().is_some_and(|p| !p.is_empty()) { return None; } continue;
            }
            '\n' | '\r' => { if depth == 0 && r.lines().any(|l| { let l = l.trim_start_matches([' ', '\t', '\x0c', '\r']); !l.is_empty() && !l.starts_with('#') }) { return None; } i += 1; continue; }
            '\\' if r[1..].starts_with('\n') => { i += 2; continue; }
            '(' => { depth += 1; if depth > 200 { return None; } out.push(Tok::L); i += 1; continue; }
            ')' => { depth = depth.checked_sub(1)?; out.push(Tok::R); i += 1; continue; }
            _ => {}
        }
        let (op, n) = if r.starts_with("**") { (Op::Pow, 2) } else if r.starts_with("//") { (Op::Floor, 2) } else { match c { '+' => (Op::Add, 1), '-' => (Op::Sub, 1), '*' => (Op::Mul, 1), '/' => (Op::Div, 1), '%' => (Op::Mod, 1), _ => (Op::Add, 0) } };
        if n > 0 { out.push(Tok::Op(op)); i += n; continue; }
        if c.is_ascii_digit() || c == '.' {
            let (v, n) = if let Some(m) = FLOAT.find(r) { (F(m.as_str().replace('_', "").parse().ok()?), m.end()) } else {
                let m = INT.find(r)?; let t = m.as_str().replace('_', "").to_lowercase();
                let (d, radix) = match t.get(..2) { Some("0x") => (&t[2..], 16), Some("0o") => (&t[2..], 8), Some("0b") => (&t[2..], 2), _ => (t.as_str(), 10) };
                if radix == 10 && d.len() > MAX_DIGITS { return None; }
                (I(BigInt::parse_bytes(d.as_bytes(), radix)?), m.end())
            };
            if s[i + n..].chars().next().is_some_and(ident) { return None; }
            out.push(Tok::Num(v)); i += n; continue;
        }
        if ident(c) && !c.is_numeric() {
            let n = r.find(|c| !ident(c)).unwrap_or(r.len()); let t: String = r[..n].nfkc().collect(); i += n;
            out.push(match t.as_str() { "True" => Tok::Num(B(true)), "False" => Tok::Num(B(false)), _ => Tok::Name(t) }); continue;
        }
        return None;
    }
    Some(out)
}

struct Parser { t: Vec<Tok>, i: usize, unary: usize }
impl Parser {
    fn op(&self) -> Option<Op> { if let Some(Tok::Op(o)) = self.t.get(self.i) { Some(*o) } else { None } }
    fn eat(&mut self, t: Tok) -> Option<()> { (self.t.get(self.i) == Some(&t)).then(|| self.i += 1) }
    fn sum(&mut self) -> Option<Node> { let mut a = self.term()?; while let Some(o @ (Op::Add | Op::Sub)) = self.op() { self.i += 1; a = Node::Bin(o, a.into(), self.term()?.into()); } Some(a) }
    fn term(&mut self) -> Option<Node> { let mut a = self.factor()?; while let Some(o @ (Op::Mul | Op::Div | Op::Floor | Op::Mod)) = self.op() { self.i += 1; a = Node::Bin(o, a.into(), self.factor()?.into()); } Some(a) }
    fn factor(&mut self) -> Option<Node> {
        if let Some(o @ (Op::Add | Op::Sub)) = self.op() { self.i += 1; self.unary += 1; if self.unary > MAX_DEPTH { return None; } let n = Node::Un(o == Op::Sub, self.factor()?.into()); self.unary -= 1; return Some(n); }
        let a = self.primary()?; if self.op() != Some(Op::Pow) { return Some(a); }
        self.i += 1; self.unary += 1; if self.unary > MAX_DEPTH { return None; } let b = self.factor()?; self.unary -= 1; Some(Node::Bin(Op::Pow, a.into(), b.into()))
    }
    fn primary(&mut self) -> Option<Node> {
        let mut a = match self.t.get(self.i)?.clone() { Tok::Num(v) => { self.i += 1; Node::Val(v) } Tok::Name(n) => { self.i += 1; Node::Name(n) } Tok::L => { self.i += 1; let n = self.sum()?; self.eat(Tok::R)?; n } _ => return None };
        while self.eat(Tok::L).is_some() { let x = self.sum()?; self.eat(Tok::R)?; a = if let Node::Name(n) = &a { Node::Call(n.clone(), x.into()) } else { Node::Bad }; }
        Some(a)
    }
}

fn to_f(b: &BigInt) -> Option<f64> { b.to_f64().filter(|f| f.is_finite()) }
fn int(n: &Num) -> Option<BigInt> { match n { B(b) => Some(BigInt::from(*b as i32)), I(i) => Some(i.clone()), _ => None } }
fn float(n: &Num) -> Option<f64> { match n { F(f) => Some(*f), C(..) => None, x => to_f(&int(x)?) } }
fn ldexp(mut x: f64, mut e: i64) -> f64 { while e > 1000 { x *= 2f64.powi(1000); e -= 1000; } while e < -1000 { x *= 2f64.powi(-1000); e += 1000; } x * 2f64.powi(e as i32) }
/// Dzielenie liczb całkowitych z poprawnym zaokrągleniem (jak `int / int` w Pythonie).
fn int_div(a: &BigInt, b: &BigInt) -> Option<f64> {
    if b.is_zero() { return None; } if a.is_zero() { return Some(if b.is_negative() { -0.0 } else { 0.0 }); }
    let neg = a.is_negative() != b.is_negative(); let (x, y) = (a.magnitude(), b.magnitude()); let sg = |v: f64| if neg { -v } else { v };
    let diff = x.bits() as i64 - y.bits() as i64; if diff > 1024 { return None; } if diff < -1021 - 53 - 1 { return Some(sg(0.0)); }
    let shift = diff.max(-1021) - 53 - 2; let mut inexact = false;
    let n = if shift <= 0 { x << (-shift) as u64 } else { let q = x >> shift as u64; inexact = &q << shift as u64 != *x; q };
    let (q, r) = n.div_rem(y); inexact |= !r.is_zero(); let mut q = q.to_u64()?; let bits = 64 - q.leading_zeros() as i64;
    let extra = bits.max(-1021 - shift) - 53; let mask = 1u64 << (extra - 1); let low = q | inexact as u64;
    if low & mask != 0 && low & (3 * mask - 1) != 0 { q = low + mask; } else { q = low; } q &= !(2 * mask - 1); let dx = q as f64;
    if shift + bits >= 1024 && (shift + bits > 1024 || dx == ldexp(1.0, bits)) { return None; }
    Some(sg(ldexp(dx, shift)))
}
fn fmod(x: f64, y: f64) -> (f64, f64) {   // (część całkowita, reszta) jak float.__divmod__
    let mut m = x % y; let mut d = (x - m) / y;
    if m != 0.0 { if (y < 0.0) != (m < 0.0) { m += y; d -= 1.0; } } else { m = 0f64.copysign(y); }
    let q = if d != 0.0 { let f = d.floor(); if d - f > 0.5 { f + 1.0 } else { f } } else { 0f64.copysign(x / y) }; (q, m)
}
fn float_pow(a: f64, b: f64) -> Option<Num> {
    if b == 0.0 { return Some(F(1.0)); } if a.is_nan() { return Some(F(a)); } if b.is_nan() { return Some(F(if a == 1.0 { 1.0 } else { b })); }
    let odd = b.abs() % 2.0 == 1.0;
    if b.is_infinite() { let a = a.abs(); return Some(F(if a == 1.0 { 1.0 } else if (b > 0.0) == (a > 1.0) { b.abs() } else { 0.0 })); }
    if a.is_infinite() { return Some(F(if b > 0.0 { if odd { a } else { a.abs() } } else if odd { 0f64.copysign(a) } else { 0.0 })); }
    if a == 0.0 { return if b < 0.0 { None } else { Some(F(if odd { a } else { 0.0 })) }; }
    let (mut x, mut neg) = (a, false);
    if a < 0.0 { if b != b.floor() { return c_pow((a, 0.0), (b, 0.0)); } x = -a; neg = odd; }
    let r = if x == 1.0 { 1.0 } else { x.powf(b) }; if r.is_infinite() { return None; }
    Some(F(if neg { -r } else { r }))
}
type Cx = (f64, f64);
fn c_mul(a: Cx, b: Cx) -> Cx { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) }
fn c_div(a: Cx, b: Cx) -> Option<Cx> {
    let (r, i) = (b.0.abs(), b.1.abs());
    if r >= i { if r == 0.0 { return None; } let q = b.1 / b.0; let d = b.0 + b.1 * q; Some(((a.0 + a.1 * q) / d, (a.1 - a.0 * q) / d)) }
    else if i >= r { let q = b.0 / b.1; let d = b.0 * q + b.1; Some(((a.0 * q + a.1) / d, (a.1 * q - a.0) / d)) } else { Some((f64::NAN, f64::NAN)) }
}
fn c_pow(a: Cx, b: Cx) -> Option<Num> {
    let r = if b.1 == 0.0 && b.0 == b.0.floor() && b.0.abs() <= 100.0 {
        let n = b.0 as i64; let (mut p, mut x, mut k) = ((1.0, 0.0), a, n.unsigned_abs()); let mut first = true;
        while k > 0 { if k & 1 == 1 { p = if first { x } else { c_mul(p, x) }; first = false; } k >>= 1; if k > 0 { x = c_mul(x, x); } }
        if n > 0 { p } else if n < 0 { c_div((1.0, 0.0), p)? } else { p }
    } else if b == (0.0, 0.0) { (1.0, 0.0) } else if a == (0.0, 0.0) { if b.1 != 0.0 || b.0 < 0.0 { return None; } (0.0, 0.0) } else {
        let v = a.0.hypot(a.1); let mut len = v.powf(b.0); let at = a.1.atan2(a.0); let mut ph = at * b.0;
        if b.1 != 0.0 { len *= (-at * b.1).exp(); ph += b.1 * v.ln(); } (len * ph.cos(), len * ph.sin())
    };
    if r.0.is_infinite() || r.1.is_infinite() { None } else { Some(C(r.0, r.1)) }
}
fn binary(op: Op, a: Num, b: Num) -> Option<Num> {
    if op == Op::Pow {
        let big = match &b { C(r, i) => { let h = r.hypot(*i); if h.is_infinite() { return None; } h > 1000.0 } F(f) => f.abs() > 1000.0, x => int(x)?.magnitude() > BigInt::from(1000).magnitude() };
        if big { return None; }   // wykładnik za duży
        if let (Some(x), Some(y)) = (int(&a), int(&b)) {
            if x.bits() as i64 * y.abs().to_i64()? > 100_000 { return None; }   // np. ((9**999)**999)**9 zawiesiłoby okno na długo
            if !y.is_negative() { return Some(I(x.pow(y.to_u32()?))); }
            return float_pow(to_f(&x)?, to_f(&y)?);
        }
    }
    if matches!(a, C(..)) || matches!(b, C(..)) {
        let cx = |n: &Num| if let C(r, i) = n { Some((*r, *i)) } else { Some((float(n)?, 0.0)) }; let (x, y) = (cx(&a)?, cx(&b)?);
        let r = match op {
            Op::Add => (x.0 + y.0, x.1 + y.1), Op::Sub => (x.0 - y.0, x.1 - y.1),
            Op::Mul => match (&a, &b) { (C(..), C(..)) => c_mul(x, y), (C(..), _) => (x.0 * y.0, x.1 * y.0), _ => (x.0 * y.0, x.0 * y.1) },
            Op::Div => if matches!(b, C(..)) { c_div(x, y)? } else if y.0 == 0.0 { return None } else { (x.0 / y.0, x.1 / y.0) },
            Op::Pow => return c_pow(x, y), _ => return None,
        };
        return Some(C(r.0, r.1));
    }
    if let (Some(x), Some(y)) = (int(&a), int(&b)) {
        return Some(match op {
            Op::Add => I(x + y), Op::Sub => I(x - y), Op::Mul => I(x * y), Op::Div => F(int_div(&x, &y)?),
            Op::Floor => { if y.is_zero() { return None; } I(x.div_floor(&y)) } Op::Mod => { if y.is_zero() { return None; } I(x.mod_floor(&y)) } Op::Pow => return None,
        });
    }
    let (x, y) = (float(&a)?, float(&b)?);
    if y == 0.0 && matches!(op, Op::Div | Op::Floor | Op::Mod) { return None; }
    Some(F(match op { Op::Add => x + y, Op::Sub => x - y, Op::Mul => x * y, Op::Div => x / y, Op::Floor => fmod(x, y).0, Op::Mod => fmod(x, y).1, Op::Pow => return float_pow(x, y) }))
}
/// Logarytm także z liczb całkowitych spoza zakresu float.
fn log(n: &Num, f: fn(f64) -> f64) -> Option<Num> {
    if let Some(i) = int(n) {
        if i.sign() != Sign::Plus { return None; }
        if let Some(x) = to_f(&i) { return Some(F(f(x))); }
        let e = i.bits() as i64; let one = BigInt::one() << e as u64; return Some(F(f(2.0).mul_add(e as f64, f(int_div(&i, &one)?))));
    }
    let x = float(n)?; if x.is_nan() || x > 0.0 { Some(F(f(x))) } else { None }
}
fn call(name: &str, n: Num) -> Option<Num> {
    let trig = |f: fn(f64) -> f64| { let x = float(&n)?; if x.is_infinite() { None } else { Some(F(f(x))) } };
    match name {
        "sqrt" => { let x = float(&n)?; if x < 0.0 { None } else { Some(F(x.sqrt())) } }
        "sin" => trig(f64::sin), "cos" => trig(f64::cos), "tan" => trig(f64::tan), "log" => log(&n, f64::log10), "ln" => log(&n, f64::ln),
        "abs" => Some(match &n { F(f) => F(f.abs()), C(r, i) => { let h = r.hypot(*i); if h.is_infinite() && r.is_finite() && i.is_finite() { return None; } F(h) } x => I(int(x)?.abs()) }),
        "round" => match &n { F(f) => Some(I(BigInt::from_f64(f.round_ties_even())?)), C(..) => None, x => Some(I(int(x)?)) },
        _ => None,
    }
}
fn ev(n: &Node, depth: usize) -> Option<Num> {
    if depth > MAX_DEPTH { return None; }
    match n {
        Node::Val(v) => Some(v.clone()), Node::Name(s) => match s.as_str() { "pi" => Some(F(std::f64::consts::PI)), "e" => Some(F(std::f64::consts::E)), _ => None },
        Node::Bin(o, a, b) => { let a = ev(a, depth + 1)?; binary(*o, a, ev(b, depth + 1)?) }
        Node::Un(neg, a) => { let v = ev(a, depth + 1)?; if !neg { return Some(v); } Some(match v { F(f) => F(-f), C(r, i) => C(-r, -i), x => I(-int(&x)?) }) }
        Node::Call(f, a) => { if !["sqrt", "sin", "cos", "tan", "log", "ln", "abs", "round"].contains(&f.as_str()) { return None; } call(f, ev(a, depth + 1)?) }
        Node::Bad => None,
    }
}
impl Drop for Node {   // długie działania („1+1+1+…”) tworzą głębokie drzewo – zwalniamy je bez rekurencji
    fn drop(&mut self) {
        let mut st = vec![]; let take = |n: &mut Node, st: &mut Vec<Node>| match n { Node::Bin(_, a, b) => { st.push(std::mem::replace(&mut **a, Node::Bad)); st.push(std::mem::replace(&mut **b, Node::Bad)); } Node::Un(_, a) | Node::Call(_, a) => st.push(std::mem::replace(&mut **a, Node::Bad)), _ => {} };
        take(self, &mut st); while let Some(mut n) = st.pop() { take(&mut n, &mut st); }
    }
}
/// Wynik działania; None – błąd (składnia, dzielenie przez zero, za duży wykładnik…).
pub fn safe_eval(expr: &str) -> Option<Num> {
    let s = expr.replace(',', ".").replace('^', "**").replace('×', "*").replace('÷', "/");
    let t = tokens(luna_base::strip(&s))?; let mut p = Parser { t, i: 0, unary: 0 }; let n = p.sum()?;
    if p.i != p.t.len() { return None; }
    match ev(&n, 1)? { C(..) => None, r => Some(r) }   // np. pierwiastek z liczby ujemnej
}
/// Zapis wyniku (`CalcWidget.fmt`); None – liczba za długa do pokazania.
pub fn calc_fmt(v: &Num) -> Option<String> {
    Some(match v {
        F(f) if f.is_finite() && f.fract() == 0.0 && f.abs() < 1e15 => (*f as i64).to_string(), F(f) => py_g(*f, 15),
        B(b) => if *b { "True" } else { "False" }.into(), I(i) => { let s = i.to_string(); if s.trim_start_matches('-').len() > MAX_DIGITS { return None; } s } C(..) => return None,
    })
}
