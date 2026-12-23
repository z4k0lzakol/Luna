//! Drobne zachowania Pythona, od których zależy zgodność danych: białe znaki, liczby z tekstu, JSON, pliki tekstowe, daty.
use luna_core::*;
use regex::Regex;
use std::{fs, io, path::{Path, PathBuf}, sync::LazyLock, time::{SystemTime, UNIX_EPOCH}};

/// `str.isspace()` dla znaku (w Pythonie białe są też \x1c–\x1f).
pub fn is_space(c: char) -> bool { c.is_whitespace() || ('\x1c'..='\x1f').contains(&c) }
/// `s.strip()`
pub fn strip(s: &str) -> &str { s.trim_matches(is_space) }
/// `s.rstrip()`
pub fn rstrip(s: &str) -> &str { s.trim_end_matches(is_space) }
/// `s.split()`
pub fn split_ws(s: &str) -> Vec<&str> { s.split(is_space).filter(|x| !x.is_empty()).collect() }
/// `x[:1].upper() + x[1:]`
pub fn upper_first(s: &str) -> String { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default() }
/// `s[-n:]` w znakach
pub fn last_chars(s: &str, n: usize) -> &str { match s.char_indices().rev().nth(n.wrapping_sub(1)) { Some((i, _)) if n > 0 => &s[i..], _ if n == 0 => "", _ => s } }
/// `re.sub(r"\W", "_", s)`
pub fn nonword_to_underscore(s: &str) -> String { static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^\p{L}\p{N}_]").unwrap()); R.replace_all(s, "_").into_owned() }
/// `a or b`
pub fn or(a: V, b: impl Into<V>) -> V { if a.truthy() { a } else { b.into() } }
/// `time.time()`
pub fn now() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()) }

/// `urllib.parse.quote(s, safe=…)`
pub fn quote(s: &str, safe: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for b in s.bytes() { if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) || (b < 128 && safe.as_bytes().contains(&b)) { o.push(b as char) } else { o.push_str(&format!("%{b:02X}")) } }
    o
}
/// `urllib.parse.quote_plus(s)`
pub fn quote_plus(s: &str) -> String { quote(s, " ").replace(' ', "+") }

fn digits(s: &str) -> Option<String> {   // podkreślenie tylko między cyframi, jak w int("1_000")
    let c: Vec<char> = s.chars().collect();
    for (i, x) in c.iter().enumerate() { if *x == '_' && !(i > 0 && c[i - 1].is_ascii_digit() && c.get(i + 1).is_some_and(char::is_ascii_digit)) { return None; } }
    Some(c.into_iter().filter(|x| *x != '_').collect())
}
/// `float(x)`; None – wyjątek w Pythonie
pub fn py_to_float(v: &V) -> Option<f64> { match v { V::Str(s) => digits(strip(s))?.parse().ok(), _ => v.num() } }
/// `int(x)`; None – wyjątek w Pythonie
pub fn py_to_int(v: &V) -> Option<i64> { match v { V::Str(s) => digits(strip(s))?.parse().ok(), _ => v.int() } }

// --- JSON ---
struct P<'a> { s: &'a str, i: usize }
impl P<'_> {
    fn peek(&self) -> Option<u8> { self.s.as_bytes().get(self.i).copied() }
    fn ws(&mut self) { while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) { self.i += 1 } }
    fn lit(&mut self, t: &str, v: V) -> Option<V> { self.s[self.i..].starts_with(t).then(|| { self.i += t.len(); v }) }
    fn digits(&mut self) -> usize { let a = self.i; while self.peek().is_some_and(|c| c.is_ascii_digit()) { self.i += 1 } self.i - a }
    fn value(&mut self, depth: usize) -> Option<V> {
        if depth > 900 { return None; }   // Python przerywa podobnie głębokie dane błędem rekurencji
        match self.peek()? {
            b'"' => Some(V::Str(self.string()?.into())),
            b'{' => {
                self.i += 1; self.ws(); let d = Dict::new();
                if self.peek()? == b'}' { self.i += 1; return Some(V::Dict(d)); }
                loop {
                    if self.peek()? != b'"' { return None; }
                    let k = self.string()?; self.ws(); if self.peek()? != b':' { return None; }
                    self.i += 1; self.ws(); let v = self.value(depth + 1)?; d.set(&k, v); self.ws();
                    match self.peek()? { b',' => { self.i += 1; self.ws(); } b'}' => { self.i += 1; return Some(V::Dict(d)); } _ => return None }
                }
            }
            b'[' => {
                self.i += 1; self.ws(); let l = List::new();
                if self.peek()? == b']' { self.i += 1; return Some(V::List(l)); }
                loop {
                    let v = self.value(depth + 1)?; l.push(v); self.ws();
                    match self.peek()? { b',' => { self.i += 1; self.ws(); } b']' => { self.i += 1; return Some(V::List(l)); } _ => return None }
                }
            }
            b'n' => self.lit("null", V::Null), b't' => self.lit("true", V::Bool(true)), b'f' => self.lit("false", V::Bool(false)),
            b'N' => self.lit("NaN", V::Num(f64::NAN)), b'I' => self.lit("Infinity", V::Num(f64::INFINITY)),
            b'-' if self.s[self.i..].starts_with("-Infinity") => self.lit("-Infinity", V::Num(f64::NEG_INFINITY)),
            _ => self.number(),
        }
    }
    fn number(&mut self) -> Option<V> {
        let a = self.i; if self.peek()? == b'-' { self.i += 1 }
        if self.peek()? == b'0' { self.i += 1 } else if self.digits() == 0 { return None; }
        let int_end = self.i;
        if self.peek() == Some(b'.') { self.i += 1; if self.digits() == 0 { self.i = int_end } }
        let e = self.i;
        if matches!(self.peek(), Some(b'e' | b'E')) { self.i += 1; if matches!(self.peek(), Some(b'+' | b'-')) { self.i += 1 } if self.digits() == 0 { self.i = e } }
        let t = &self.s[a..self.i];
        if self.i == int_end && let Ok(n) = t.parse::<i64>() { return Some(V::Int(n)); }
        t.parse().ok().map(V::Num)
    }
    fn hex4(&mut self) -> Option<u32> { let h = self.s.get(self.i..self.i + 4)?; if !h.bytes().all(|c| c.is_ascii_hexdigit()) { return None; } self.i += 4; u32::from_str_radix(h, 16).ok() }
    fn string(&mut self) -> Option<String> {
        self.i += 1; let mut o = String::new();
        loop {
            let a = self.i;
            while self.peek().is_some_and(|c| c != b'"' && c != b'\\' && c >= 0x20) { self.i += 1 }
            o.push_str(&self.s[a..self.i]);
            match self.peek()? {
                b'"' => { self.i += 1; return Some(o); }
                b'\\' => {
                    self.i += 1; let c = self.peek()?; self.i += 1;
                    o.push(match c {
                        b'"' => '"', b'\\' => '\\', b'/' => '/', b'b' => '\x08', b'f' => '\x0c', b'n' => '\n', b'r' => '\r', b't' => '\t',
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xD800..0xDC00).contains(&u) && self.s[self.i..].starts_with("\\u") {
                                let back = self.i; self.i += 2;
                                match self.hex4() { Some(l) if (0xDC00..0xE000).contains(&l) => u = 0x10000 + ((u - 0xD800) << 10) + (l - 0xDC00), Some(_) => self.i = back, None => return None }
                            }
                            char::from_u32(u).unwrap_or('\u{fffd}')   // samotna połówka pary – Rust nie ma takich znaków
                        }
                        _ => return None,
                    });
                }
                _ => return None,   // znak sterujący w napisie
            }
        }
    }
}
/// `json.loads(s)`; None – ValueError. Przyjmuje to samo co Python (NaN, Infinity, powtórzone klucze), odrzuca to samo.
pub fn json_loads(s: &str) -> Option<V> { let mut p = P { s, i: 0 }; p.ws(); let v = p.value(0)?; p.ws(); (p.i == s.len()).then_some(v) }

fn js_str(o: &mut String, s: &str, ascii: bool) {
    o.push('"');
    for c in s.chars() { match c {
        '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"), '\x08' => o.push_str("\\b"), '\x0c' => o.push_str("\\f"),
        c if (c as u32) < 0x20 || (ascii && c as u32 > 0x7e) => { let mut b = [0u16; 2]; for u in c.encode_utf16(&mut b) { o.push_str(&format!("\\u{u:04x}")) } }
        c => o.push(c),
    } }
    o.push('"');
}
fn js(o: &mut String, v: &V, ind: Option<usize>, lvl: usize, ascii: bool) {
    let nl = |o: &mut String, l: usize| if let Some(n) = ind { o.push('\n'); o.extend(std::iter::repeat_n(' ', n * l)); };
    let comma = if ind.is_some() { "," } else { ", " };
    match v {
        V::Num(f) if f.is_nan() => o.push_str("NaN"), V::Num(f) if f.is_infinite() => o.push_str(if *f > 0.0 { "Infinity" } else { "-Infinity" }),
        V::Str(s) => js_str(o, s, ascii),
        V::List(l) if !l.is_empty() => { o.push('['); for (i, x) in l.iter().enumerate() { if i > 0 { o.push_str(comma) } nl(o, lvl + 1); js(o, &x, ind, lvl + 1, ascii); } nl(o, lvl); o.push(']'); }
        V::Dict(d) if !d.is_empty() => { o.push('{'); for (i, (k, x)) in d.items().iter().enumerate() { if i > 0 { o.push_str(comma) } nl(o, lvl + 1); js_str(o, k, ascii); o.push_str(": "); js(o, x, ind, lvl + 1, ascii); } nl(o, lvl); o.push('}'); }
        x => o.push_str(&x.dumps(None)),
    }
}
/// `json.dumps(v, ensure_ascii=False, indent=…)` (z NaN i Infinity jak w Pythonie).
pub fn json_dumps(v: &V, indent: Option<usize>) -> String { let mut o = String::new(); js(&mut o, v, indent, 0, false); o }
/// `json.dumps(v)` – znaki spoza ASCII jako \uXXXX.
pub fn json_dumps_ascii(v: &V) -> String { let mut o = String::new(); js(&mut o, v, None, 0, true); o }

// --- pliki tekstowe ---
fn newlines(s: String) -> String { if s.contains('\r') { s.replace("\r\n", "\n").replace('\r', "\n") } else { s } }
/// `path.read_text(encoding="utf-8")`; błędne UTF-8 → `ErrorKind::InvalidData`.
pub fn read_text(p: &Path) -> io::Result<String> { String::from_utf8(fs::read(p)?).map(newlines).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)) }
/// `read_text(encoding="utf-8", errors="replace")`
pub fn read_text_lossy(p: &Path) -> io::Result<String> { Ok(newlines(String::from_utf8_lossy(&fs::read(p)?).into_owned())) }
/// `path.write_text(s, encoding="utf-8")` – na Windows końce wierszy \r\n, jak zapisuje Python.
pub fn write_text(p: &Path, s: &str) -> io::Result<()> { fs::write(p, text_bytes(s).as_bytes()) }
/// Tekst do pliku: końce wierszy systemu.
pub fn text_bytes(s: &str) -> std::borrow::Cow<'_, str> { if cfg!(windows) { s.replace('\n', "\r\n").into() } else { s.into() } }
/// `Path(p).resolve()` – bez przedrostka \\?\ i bez błędu, gdy końcówka ścieżki nie istnieje.
pub fn resolve(p: &Path) -> PathBuf {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_owned()); let mut head = abs.as_path(); let mut tail = vec![];
    loop {
        if let Ok(c) = fs::canonicalize(head) {
            let s = c.to_string_lossy().into_owned();
            let mut c = if !cfg!(windows) { c } else if let Some(r) = s.strip_prefix(r"\\?\UNC\") { PathBuf::from(format!(r"\\{r}")) } else if let Some(r) = s.strip_prefix(r"\\?\") { PathBuf::from(r) } else { c };
            c.extend(tail.iter().rev()); return c;
        }
        match (head.parent(), head.file_name()) { (Some(h), Some(n)) => { tail.push(n.to_owned()); head = h; } _ => return abs }
    }
}

// --- daty (kalendarz lokalny) ---
/// Liczba dni od 1970-01-01.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400; let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 }
pub fn civil_from_days(z: i64) -> (i64, i64, i64) { let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097; let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1) }
/// `date.isoformat()`
pub fn iso(day: i64) -> String { let (y, m, d) = civil_from_days(day); format!("{y:04}-{m:02}-{d:02}") }
/// `date.fromisoformat(s)` dla zapisu RRRR-MM-DD
pub fn from_iso(s: &str) -> Option<i64> {
    let b = s.as_bytes(); if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) { return None; }
    let day = days_from_civil(s[..4].parse().ok()?, s[5..7].parse().ok()?, s[8..].parse().ok()?);
    (&s[..4] != "0000" && iso(day) == s).then_some(day)
}
/// Rok, miesiąc, dzień, godzina, minuta, sekunda czasu lokalnego.
pub fn local_parts(t: SystemTime) -> [i64; 6] {
    let secs = t.duration_since(UNIX_EPOCH).map_or_else(|e| -(e.duration().as_secs_f64().ceil() as i64), |d| d.as_secs() as i64);
    #[cfg(windows)] {
        use windows::Win32::{Foundation::{FILETIME, SYSTEMTIME}, System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime}};
        let n = ((secs + 11_644_473_600) * 10_000_000) as u64; let f = FILETIME { dwLowDateTime: n as u32, dwHighDateTime: (n >> 32) as u32 };
        let (mut u, mut l) = (SYSTEMTIME::default(), SYSTEMTIME::default());
        unsafe { if FileTimeToSystemTime(&f, &mut u).is_ok() && SystemTimeToTzSpecificLocalTime(None, &u, &mut l).is_ok() { return [l.wYear as i64, l.wMonth as i64, l.wDay as i64, l.wHour as i64, l.wMinute as i64, l.wSecond as i64]; } }
    }
    #[cfg(unix)] unsafe {
        let mut tm: libc::tm = std::mem::zeroed(); let s = secs as libc::time_t;
        if !libc::localtime_r(&s, &mut tm).is_null() { return [tm.tm_year as i64 + 1900, tm.tm_mon as i64 + 1, tm.tm_mday as i64, tm.tm_hour as i64, tm.tm_min as i64, tm.tm_sec as i64]; }
    }
    let (y, m, d) = civil_from_days(secs.div_euclid(86400)); let r = secs.rem_euclid(86400); [y, m, d, r / 3600, r / 60 % 60, r % 60]
}
/// `strftime("%Y-%m-%d %H:%M:%S")` czasu lokalnego
pub fn local_stamp(t: SystemTime) -> String { let p = local_parts(t); format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", p[0], p[1], p[2], p[3], p[4], p[5]) }
/// `date.today()` jako numer dnia (patrz `iso`)
pub fn today() -> i64 { let p = local_parts(SystemTime::now()); days_from_civil(p[0], p[1], p[2]) }
