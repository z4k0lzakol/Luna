//! Wyrażenia regularne o składni i znaczeniu modułu `re` z Pythona: własny parser (przyjmuje i odrzuca dokładnie to samo),
//! a dopasowanie robi `regex` (czas liniowy) albo `fancy-regex` (asercje, odwołania wsteczne).
use std::{collections::HashMap, sync::OnceLock};

const I: u8 = 1; const M: u8 = 2; const S: u8 = 4; const X: u8 = 8; const A: u8 = 16; const U: u8 = 32;
const MAXREPEAT: u64 = 4294967295; const MAXGROUPS: usize = 2147483647 / 2;
#[derive(Debug, Clone, PartialEq)] enum At { Begin, BeginStr, Bound, NonBound, End, EndStr }
#[derive(Debug, Clone, PartialEq)] enum Ci { Lit(u32), Range(u32, u32), Cat(char) }
#[derive(Debug, Clone, PartialEq)] enum Kind { Greedy, Lazy, Possessive }
#[derive(Debug, Clone)] enum N {
    Lit(u32), NotLit(u32), Any, In(bool, Vec<Ci>), At(At), Branch(Vec<Vec<N>>), Rep(u64, u64, Kind, Vec<N>), Grp(Option<usize>, u8, u8, Vec<N>),
    Atomic(Vec<N>), Ref(usize), RefEx(usize, Vec<N>, Option<Vec<N>>), Look(bool, bool, Vec<N>), Fail,
}
type R<T> = Result<T, ()>;
type Tok = (char, Option<char>);

struct P { s: Vec<char>, i: usize, next: Option<Tok>, flags: u8, names: HashMap<String, usize>, widths: Vec<Option<(u128, u128)>>, lb: Option<usize>, refpos: Vec<usize>, depth: usize }
impl P {
    fn adv(&mut self) -> R<()> {
        self.next = match self.s.get(self.i) {
            None => return { self.next = None; Ok(()) },
            Some('\\') => { self.i += 1; Some(('\\', Some(*self.s.get(self.i).ok_or(())?))) }
            Some(c) => Some((*c, None)),
        };
        self.i += 1; Ok(())
    }
    fn tell(&self) -> usize { self.i - self.next.map_or(0, |t| 1 + t.1.is_some() as usize) }
    fn is(&self, c: char) -> bool { self.next == Some((c, None)) }
    fn eat(&mut self, c: char) -> R<bool> { if self.is(c) { self.adv()?; Ok(true) } else { Ok(false) } }
    fn get(&mut self) -> R<Option<Tok>> { let t = self.next; self.adv()?; Ok(t) }
    fn getwhile(&mut self, n: usize, o: &mut String, f: impl Fn(char) -> bool) -> R<()> { for _ in 0..n { match self.next { Some((c, None)) if f(c) => { o.push(c); self.adv()?; } _ => break } } Ok(()) }
    fn until(&mut self, e: char) -> R<String> { let mut o = String::new(); loop { let c = self.get()?.ok_or(())?; if c == (e, None) { return if o.is_empty() { Err(()) } else { Ok(o) }; } o.push(c.0); if let Some(x) = c.1 { o.push(x) } } }
    fn ident(n: &str) -> R<()> { let mut c = n.chars(); if c.next().is_some_and(|c| c == '_' || c.is_alphabetic()) && c.all(|c| c == '_' || c.is_alphanumeric()) { Ok(()) } else { Err(()) } }
    fn checkgroup(&self, g: usize) -> bool { g < self.widths.len() && self.widths[g].is_some() }
    fn checklb(&self, g: usize) -> R<()> { if let Some(l) = self.lb && (!self.checkgroup(g) || g >= l) { return Err(()); } Ok(()) }

    fn hexesc(&mut self, n: usize) -> R<u32> { let mut o = String::new(); self.getwhile(n, &mut o, |c| c.is_ascii_hexdigit())?; if o.len() != n { return Err(()); } let v = u32::from_str_radix(&o, 16).map_err(|_| ())?; if v > 0x10ffff { Err(()) } else { Ok(v) } }
    /// Wspólne sekwencje ucieczki; None = zależne od miejsca (w klasie / poza nią).
    fn esc(&mut self, c: char) -> R<Option<u32>> {
        Ok(Some(match c { 'a' => 7, 'f' => 12, 'n' => 10, 'r' => 13, 't' => 9, 'v' => 11, '\\' => 92, 'x' => self.hexesc(2)?, 'u' => self.hexesc(4)?, 'U' => self.hexesc(8)?, _ => return Ok(None) }))
    }
    fn class_esc(&mut self, c: char) -> R<Ci> {
        if c == 'b' { return Ok(Ci::Lit(8)); }
        if "dDsSwW".contains(c) { return Ok(Ci::Cat(c)); }
        if let Some(v) = self.esc(c)? { return Ok(Ci::Lit(v)); }
        if ('0'..='7').contains(&c) { let mut o = c.to_string(); self.getwhile(2, &mut o, |c| ('0'..='7').contains(&c))?; let v = u32::from_str_radix(&o, 8).map_err(|_| ())?; return if v > 0o377 { Err(()) } else { Ok(Ci::Lit(v)) }; }
        if c.is_ascii_alphanumeric() { Err(()) } else { Ok(Ci::Lit(c as u32)) }
    }
    fn escape(&mut self, c: char) -> R<N> {
        Ok(match c {
            'A' => N::At(At::BeginStr), 'b' => N::At(At::Bound), 'B' => N::At(At::NonBound), 'z' | 'Z' => N::At(At::EndStr), 'd' | 'D' | 's' | 'S' | 'w' | 'W' => N::In(false, vec![Ci::Cat(c)]),
            '0' => { let mut o = String::from("0"); self.getwhile(2, &mut o, |c| ('0'..='7').contains(&c))?; N::Lit(u32::from_str_radix(&o, 8).map_err(|_| ())?) }
            '1'..='9' => {
                let mut o = c.to_string(); let oct = |c: char| ('0'..='7').contains(&c);
                if let Some((d, None)) = self.next && d.is_ascii_digit() {
                    self.adv()?; o.push(d);
                    if oct(c) && oct(d) && let Some((e, None)) = self.next && oct(e) { self.adv()?; o.push(e); let v = u32::from_str_radix(&o, 8).map_err(|_| ())?; return if v > 0o377 { Err(()) } else { Ok(N::Lit(v)) }; }
                }
                let g: usize = o.parse().map_err(|_| ())?; if !self.checkgroup(g) { return Err(()); } self.checklb(g)?; N::Ref(g)
            }
            _ => match self.esc(c)? { Some(v) => N::Lit(v), None if c.is_ascii_alphanumeric() => return Err(()), None => N::Lit(c as u32) },
        })
    }

    fn sub(&mut self, verbose: bool, nested: bool) -> R<Vec<N>> {
        self.depth += 1; if self.depth > 200 { return Err(()); }   // Python: RecursionError
        let (mut v, mut items) = (verbose, vec![]);
        loop { let f = !nested && items.is_empty(); items.push(self.seq(v, f)?); if !self.eat('|')? { break; } if !nested { v = self.flags & X != 0; } }
        self.depth -= 1;
        Ok(if items.len() == 1 { items.pop().unwrap() } else { vec![N::Branch(items)] })
    }
    fn close(&mut self) -> R<()> { if self.eat(')')? { Ok(()) } else { Err(()) } }
    fn seq(&mut self, mut verbose: bool, first: bool) -> R<Vec<N>> {
        let mut o: Vec<N> = vec![];
        while let Some(t) = self.next {
            if t == ('|', None) || t == (')', None) { break; }
            self.adv()?;
            if let Some(e) = t.1 { let n = self.escape(e)?; o.push(n); continue; }
            let c = t.0;
            if verbose { if " \t\n\r\u{b}\u{c}".contains(c) { continue; } if c == '#' { while let Some(x) = self.get()? { if x == ('\n', None) { break; } } continue; } }
            match c {
                '[' => { let n = self.class()?; o.push(n); }
                '?' | '*' | '+' | '{' => {
                    let (mut mn, mut mx) = match c { '?' => (0, 1), '+' => (1, MAXREPEAT), _ => (0, MAXREPEAT) };
                    if c == '{' {
                        if self.is('}') { o.push(N::Lit('{' as u32)); continue; }
                        let here = self.tell(); let (mut lo, mut hi) = (String::new(), String::new());
                        self.getwhile(usize::MAX, &mut lo, |c| c.is_ascii_digit())?;
                        if self.eat(',')? { self.getwhile(usize::MAX, &mut hi, |c| c.is_ascii_digit())?; } else { hi = lo.clone(); }
                        if !self.eat('}')? { o.push(N::Lit('{' as u32)); self.i = here; self.adv()?; continue; }
                        let num = |s: &str| s.parse::<u64>().ok().filter(|x| *x < MAXREPEAT).ok_or(());
                        if !lo.is_empty() { mn = num(&lo)?; }
                        if !hi.is_empty() { mx = num(&hi)?; if mx < mn { return Err(()); } }
                    }
                    if matches!(o.last(), None | Some(N::At(_) | N::Rep(..))) { return Err(()); }
                    let it = o.pop().unwrap(); let it = if let N::Grp(None, 0, 0, p) = it { p } else { vec![it] };
                    let k = if self.eat('?')? { Kind::Lazy } else if self.eat('+')? { Kind::Possessive } else { Kind::Greedy };
                    o.push(N::Rep(mn, mx, k, it));
                }
                '.' => o.push(N::Any), '^' => o.push(N::At(At::Begin)), '$' => o.push(N::At(At::End)),
                '(' => if let Some(n) = self.group(&mut verbose, first && o.is_empty())? { o.push(n) },
                _ => o.push(N::Lit(c as u32)),
            }
        }
        // grupy bez flag i numeru są przezroczyste (jak w _parser.py)
        if o.iter().any(|n| matches!(n, N::Grp(None, 0, 0, _))) { let mut r = vec![]; for n in o { if let N::Grp(None, 0, 0, p) = n { r.extend(p) } else { r.push(n) } } return Ok(r); }
        Ok(o)
    }
    fn class(&mut self) -> R<N> {
        let neg = self.eat('^')?; let mut set: Vec<Ci> = vec![];
        loop {
            let t = self.get()?.ok_or(())?;
            if t == (']', None) && !set.is_empty() { break; }
            let a = if let Some(e) = t.1 { self.class_esc(e)? } else { Ci::Lit(t.0 as u32) };
            if self.eat('-')? {
                let u = self.get()?.ok_or(())?;
                if u == (']', None) { set.push(a); set.push(Ci::Lit('-' as u32)); break; }
                let b = if let Some(e) = u.1 { self.class_esc(e)? } else { Ci::Lit(u.0 as u32) };
                match (a, b) { (Ci::Lit(x), Ci::Lit(y)) if y >= x => set.push(Ci::Range(x, y)), _ => return Err(()) }
            } else { set.push(a); }
        }
        Ok(match (&set[..], neg) { ([Ci::Lit(c)], true) => N::NotLit(*c), ([Ci::Lit(c)], false) => N::Lit(*c), _ if set.iter().all(|x| *x == set[0]) && matches!(set[0], Ci::Lit(_)) => { let Ci::Lit(c) = set[0] else { return Err(()) }; if neg { N::NotLit(c) } else { N::Lit(c) } } _ => N::In(neg, set) })
    }
    fn flag(c: char) -> Option<u8> { Some(match c { 'i' => I, 'm' => M, 's' => S, 'x' => X, 'a' => A, 'u' => U, 'L' => 64, _ => return None }) }
    /// None = flagi globalne `(?i)`.
    fn parse_flags(&mut self, mut c: char) -> R<Option<(u8, u8)>> {
        let (mut add, mut del) = (0, 0); let one = |t: Option<Tok>| t.filter(|t| t.1.is_none()).map(|t| t.0).ok_or(());
        if c != '-' { loop {
            let f = Self::flag(c).ok_or(())?; if f == 64 { return Err(()); }
            add |= f; if f & (A | U) != 0 && add & (A | U) != f { return Err(()); }
            c = one(self.get()?)?; if ")-:".contains(c) { break; } Self::flag(c).ok_or(())?;
        } }
        if c == ')' { self.flags |= add; return Ok(None); }
        if c == '-' { c = one(self.get()?)?; loop { let f = Self::flag(c).ok_or(())?; if f & (A | U | 64) != 0 { return Err(()); } del |= f; c = one(self.get()?)?; if c == ':' { break; } } }
        if add & del != 0 { return Err(()); }
        Ok(Some((add, del)))
    }
    fn group(&mut self, verbose: &mut bool, first: bool) -> R<Option<N>> {
        let (mut cap, mut atomic, mut name, mut add, mut del) = (true, false, None, 0, 0);
        if self.eat('?')? {
            let t = self.get()?.ok_or(())?; if t.1.is_some() { return Err(()); }
            match t.0 {
                'P' => if self.eat('<')? { let n = self.until('>')?; Self::ident(&n)?; name = Some(n); }
                    else if self.eat('=')? { let n = self.until(')')?; Self::ident(&n)?; let g = *self.names.get(&n).ok_or(())?; if !self.checkgroup(g) { return Err(()); } self.checklb(g)?; return Ok(Some(N::Ref(g))); }
                    else { return Err(()); },
                ':' => cap = false,
                '#' => loop { if self.next.is_none() { return Err(()); } if self.get()? == Some((')', None)) { return Ok(None); } },
                c @ ('=' | '!' | '<') => {
                    let (mut c, mut ahead, old) = (c, true, self.lb);
                    if c == '<' { let u = self.get()?.ok_or(())?; if u != ('=', None) && u != ('!', None) { return Err(()); } c = u.0; ahead = false; if old.is_none() { self.lb = Some(self.widths.len()); } }
                    let p = self.sub(*verbose, true)?; if !ahead && old.is_none() { self.lb = None; }
                    self.close()?;
                    return Ok(Some(if c == '=' { N::Look(ahead, false, p) } else if !p.is_empty() { N::Look(ahead, true, p) } else { N::Fail }));
                }
                '(' => {
                    let n = self.until(')')?;
                    let g = if n.bytes().all(|b| b.is_ascii_digit()) { let g: usize = n.parse().map_err(|_| ())?; if g == 0 || g >= MAXGROUPS { return Err(()); } self.refpos.push(g); g } else { Self::ident(&n)?; *self.names.get(&n).ok_or(())? };
                    self.checklb(g)?;
                    let y = self.seq(*verbose, false)?; let mut no = None; if self.eat('|')? { no = Some(self.seq(*verbose, false)?); if self.is('|') { return Err(()); } }
                    self.close()?; return Ok(Some(N::RefEx(g, y, no)));
                }
                '>' => { cap = false; atomic = true; }
                c if c == '-' || Self::flag(c).is_some() => match self.parse_flags(c)? { None => { if !first { return Err(()); } *verbose = self.flags & X != 0; return Ok(None); } Some((a, d)) => { add = a; del = d; cap = false; } },
                _ => return Err(()),
            }
        }
        let g = if cap { let g = self.widths.len(); self.widths.push(None); if let Some(n) = name && self.names.insert(n, g).is_some() { return Err(()); } Some(g) } else { None };
        let p = self.sub((*verbose || add & X != 0) && del & X == 0, true)?; self.close()?;
        if let Some(g) = g { let w = self.width(&p); self.widths[g] = Some(w); }
        Ok(Some(if atomic { N::Atomic(p) } else { N::Grp(g, add, del, p) }))
    }
    fn width(&self, p: &[N]) -> (u128, u128) {
        const MX: u128 = 1 << 64; let (mut lo, mut hi) = (0u128, 0u128);
        for n in p {
            let (a, b) = match n {
                N::Branch(v) => v.iter().map(|x| self.width(x)).fold((MX, 0), |r, x| (r.0.min(x.0), r.1.max(x.1))),
                N::Atomic(p) | N::Grp(_, _, _, p) => self.width(p),
                N::Rep(m, x, _, p) => { let (i, j) = self.width(p); (i.saturating_mul(*m as u128), if *x == MAXREPEAT && j > 0 { MX } else { j.saturating_mul(*x as u128) }) }
                N::Lit(_) | N::NotLit(_) | N::Any | N::In(..) => (1, 1),
                N::Ref(g) => self.widths[*g].unwrap_or((0, MX)),
                N::RefEx(_, y, no) => { let (i, j) = self.width(y); match no { Some(n) => { let (l, h) = self.width(n); (i.min(l), j.max(h)) } None => (0, j) } }
                N::At(_) | N::Look(..) | N::Fail => (0, 0),
            };
            lo = lo.saturating_add(a); hi = hi.saturating_add(b);
        }
        (lo.min(MX), hi.min(MX))
    }
    /// Kompilator `re` wymaga stałej szerokości wyrażeń patrzących wstecz.
    fn check_lookbehind(&self, p: &[N]) -> R<()> {
        for n in p { match n {
            N::Look(ahead, _, q) => { if !ahead { let (a, b) = self.width(q); if a != b || a > u32::MAX as u128 { return Err(()); } } self.check_lookbehind(q)?; }
            N::Branch(v) => for x in v { self.check_lookbehind(x)? }, N::Atomic(q) | N::Grp(_, _, _, q) | N::Rep(_, _, _, q) => self.check_lookbehind(q)?,
            N::RefEx(_, y, no) => { self.check_lookbehind(y)?; if let Some(x) = no { self.check_lookbehind(x)?; } } _ => {}
        } }
        Ok(())
    }
}
fn needs_fancy(p: &[N]) -> bool {
    p.iter().any(|n| match n { N::Look(..) | N::Atomic(_) | N::Ref(_) | N::RefEx(..) => true, N::Rep(_, _, k, q) => *k == Kind::Possessive || needs_fancy(q), N::Branch(v) => v.iter().any(|x| needs_fancy(x)), N::Grp(_, _, _, q) => needs_fancy(q), _ => false })
}

/// Zapis drzewa w składni `regex`. `ascii`: tekst ma same znaki ASCII i nie ma końca wiersza (prawie zawsze adresy i nazwy hostów).
struct Out { o: String, ascii: bool, fancy: bool }
impl Out {
    fn cat(c: char, x: u32) -> bool { let b = x as u8; let v = match c.to_ascii_lowercase() { 'd' => b.is_ascii_digit(), 'w' => b.is_ascii_alphanumeric() || b == b'_', _ => matches!(b, 9..=13 | 0x1c..=0x20) }; v != c.is_ascii_uppercase() }
    fn set(&mut self, neg: bool, set: &[Ci], ic: bool) {
        use std::fmt::Write;
        if self.ascii {
            let mut m = [false; 128];
            // odpowiedniki wielkości liter spoza ASCII: ſ=s, K=k, ı=i, İ=i
            const EXTRA: [(u32, u8); 4] = [(0x17f, b's'), (0x212a, b'k'), (0x131, b'i'), (0x130, b'i')];
            for x in set { match x {
                Ci::Lit(a) => { if *a < 128 { m[*a as usize] = true } else if ic { for e in EXTRA { if e.0 == *a { m[e.1 as usize] = true } } } }
                Ci::Range(a, b) => { for i in *a..=(*b).min(127) { m[i as usize] = true } if ic { for e in EXTRA { if (*a..=*b).contains(&e.0) { m[e.1 as usize] = true } } } }
                Ci::Cat(c) => for i in 0..128 { if Self::cat(*c, i) { m[i as usize] = true } },
            } }
            if ic { for i in b'a'..=b'z' { let (l, u) = (i as usize, i as usize - 32); let v = m[l] || m[u]; m[l] = v; m[u] = v; } }
            if neg { for x in &mut m { *x = !*x } }
            if !m.contains(&true) { self.o.push_str(if self.fancy { r"[^\s\S]" } else { r"[^\x00-\xFF]" }); return; }
            self.o.push('['); let mut i = 0;
            while i < 128 { if m[i] { let a = i; while i < 128 && m[i] { i += 1 } let _ = write!(self.o, "\\x{a:02X}"); if i - a > 1 { let _ = write!(self.o, "-\\x{:02X}", i - 1); } } else { i += 1 } }
            self.o.push(']'); return;
        }
        self.o.push_str(if neg { "[^" } else { "[" });
        let sur = |a: u32| (0xd800..0xe000).contains(&a);
        for x in set { match x {
            Ci::Lit(a) => { if !sur(*a) { let _ = write!(self.o, "\\x{{{a:X}}}"); } }
            Ci::Range(a, b) => { let (a, b) = (if sur(*a) { 0xe000 } else { *a }, if sur(*b) { 0xd7ff } else { *b }); if a <= b { let _ = write!(self.o, "\\x{{{a:X}}}-\\x{{{b:X}}}"); } }
            Ci::Cat('s') => self.o.push_str(r"\s\x1C-\x1F"), Ci::Cat('S') => self.o.push_str(r"[^\s\x1C-\x1F]"), Ci::Cat(c) => { self.o.push('\\'); self.o.push(*c); }
        } }
        if self.o.ends_with('[') || self.o.ends_with("[^") { self.o.push_str(if neg { r"&&[^\s\S]" } else { r"^\s\S" }); }
        self.o.push(']');
    }
    fn seq(&mut self, p: &[N], fl: u8) { for n in p { self.node(n, fl) } }
    fn node(&mut self, n: &N, fl: u8) {
        use std::fmt::Write;
        match n {
            N::Lit(c) => if *c < 128 && (*c as u8).is_ascii_alphanumeric() { self.o.push(*c as u8 as char) } else if *c < 128 { let _ = write!(self.o, "\\x{c:02X}"); } else { self.set(false, &[Ci::Lit(*c)], fl & I != 0) },
            N::NotLit(c) => self.set(true, &[Ci::Lit(*c)], fl & I != 0),
            N::Any => self.o.push_str(if fl & S != 0 { r"(?s:.)" } else if self.ascii && !self.fancy { r"[^\x0A]" } else { r"[^\n]" }),
            N::In(neg, s) => self.set(*neg, s, fl & I != 0),
            N::At(a) => self.o.push_str(match a {
                At::BeginStr => r"\A", At::Begin => if fl & M != 0 { "(?m:^)" } else { r"\A" }, At::EndStr => r"\z",
                At::End => if fl & M != 0 { "(?m:$)" } else if self.ascii { r"\z" } else { r"(?=\n?\z)" }, At::Bound => r"\b", At::NonBound => r"\B",
            }),
            N::Branch(v) => { self.o.push_str("(?:"); for (i, x) in v.iter().enumerate() { if i > 0 { self.o.push('|') } self.seq(x, fl) } self.o.push(')'); }
            N::Rep(a, b, k, q) => {
                if zero(q) {   // puste powtórzenie, np. (?=a)* – silniki Rusta go nie przyjmują; liczy się tylko „raz albo wcale”
                    self.o.push_str("(?:"); if *a == 0 && *k == Kind::Lazy { self.o.push('|') } if *b > 0 { self.seq(q, fl) } if *a == 0 && *k != Kind::Lazy { self.o.push('|') } self.o.push(')'); return;
                }
                if *k == Kind::Possessive { self.o.push_str("(?>"); }
                self.o.push_str("(?:"); self.seq(q, fl); self.o.push(')');
                match (*a, *b) { (0, 1) => self.o.push('?'), (0, MAXREPEAT) => self.o.push('*'), (1, MAXREPEAT) => self.o.push('+'), (a, MAXREPEAT) => { let _ = write!(self.o, "{{{a},}}"); } (a, b) => { let _ = write!(self.o, "{{{a},{b}}}"); } }
                match k { Kind::Lazy => self.o.push('?'), Kind::Possessive => self.o.push(')'), _ => {} }
            }
            N::Grp(g, add, del, q) => { let f = (fl | add) & !del; self.o.push_str(if g.is_some() && self.fancy { "(" } else if (f ^ fl) & I == 0 { "(?:" } else if f & I != 0 { "(?i:" } else { "(?-i:" }); self.seq(q, f); self.o.push(')'); }
            N::Atomic(q) => { self.o.push_str("(?>"); self.seq(q, fl); self.o.push(')'); }
            N::Ref(g) => { let _ = write!(self.o, "(?:\\{g})"); }
            N::RefEx(g, y, no) => { let _ = write!(self.o, "(?({g})"); self.seq(y, fl); if let Some(x) = no { self.o.push('|'); self.seq(x, fl) } self.o.push(')'); }
            N::Look(ahead, neg, q) => { self.o.push_str(match (ahead, neg) { (true, false) => "(?=", (true, true) => "(?!", (false, false) => "(?<=", (false, true) => "(?<!" }); self.seq(q, fl); self.o.push(')'); }
            N::Fail => self.o.push_str(if self.ascii && !self.fancy { r"[^\x00-\xFF]" } else { r"[^\s\S]" }),
        }
    }
}
fn zero(p: &[N]) -> bool { p.iter().all(|n| match n { N::At(_) | N::Look(..) => true, N::Branch(v) => v.iter().all(|x| zero(x)), N::Rep(_, _, _, q) | N::Grp(_, _, _, q) | N::Atomic(q) => zero(q), _ => false }) }
#[derive(Debug)] enum Eng { Fast(regex::bytes::Regex), Fancy(Box<fancy_regex::Regex>), Bad }

/// Wyrażenie sprawdzone jak przez `re.compile`; silnik powstaje dopiero przy pierwszym użyciu.
#[derive(Debug)]
pub struct PyRe { tree: Vec<N>, flags: u8, ascii: OnceLock<Eng>, general: OnceLock<Eng> }
impl PyRe {
    /// None = `re.error`.
    pub fn new(src: &str, ignore_case: bool) -> Option<PyRe> {
        let mut p = P { s: src.chars().collect(), i: 0, next: None, flags: if ignore_case { I } else { 0 }, names: HashMap::new(), widths: vec![None], lb: None, refpos: vec![], depth: 0 };
        let tree = (|| { p.adv()?; let t = p.sub(false, false)?; if p.next.is_some() || p.refpos.iter().any(|g| *g >= p.widths.len()) || p.flags & A != 0 && p.flags & U != 0 { return Err(()); } p.check_lookbehind(&t)?; Ok(t) })().ok()?;
        Some(PyRe { tree, flags: p.flags, ascii: OnceLock::new(), general: OnceLock::new() })
    }
    fn build(&self, ascii: bool) -> Eng {
        let fancy = !ascii || needs_fancy(&self.tree); let ic = self.flags & I != 0;
        let mut o = Out { o: String::new(), ascii, fancy }; o.seq(&self.tree, self.flags);
        if fancy { let s = if ic { format!("(?i){}", o.o) } else { o.o }; return fancy_regex::RegexBuilder::new(&s).backtrack_limit(2_000_000).delegate_size_limit(64 << 20).build().map_or(Eng::Bad, |r| Eng::Fancy(Box::new(r))); }
        regex::bytes::RegexBuilder::new(&o.o).unicode(false).case_insensitive(ic).size_limit(64 << 20).build().map_or(Eng::Bad, Eng::Fast)
    }
    /// `re.search(s) is not None`
    pub fn search(&self, s: &str) -> bool {
        let a = s.is_ascii() && !s.contains('\n');
        match if a { self.ascii.get_or_init(|| self.build(true)) } else { self.general.get_or_init(|| self.build(false)) } { Eng::Fast(r) => r.is_match(s.as_bytes()), Eng::Fancy(r) => r.is_match(s).unwrap_or(false), Eng::Bad => false }
    }
    /// Czy silnik dał się zbudować (do testów).
    pub fn usable(&self) -> bool { !matches!(self.ascii.get_or_init(|| self.build(true)), Eng::Bad) }
}
