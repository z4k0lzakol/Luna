//! Kod QR: tryb bajtowy, poziom korekcji M, wersje 1–40; maska wybierana według oceny z normy.
use luna_base::txt;
use luna_core::qt::*;
use luna_ui::{brush, col, Pt};

struct Tab { ecc: Vec<i64>, blocks: Vec<i64> }
fn tab() -> Tab { let g = |v: luna_core::V| v.l().iter().map(|x| x.i()).collect(); Tab { ecc: g(txt::_QR_ECC()), blocks: g(txt::_QR_BLOCKS()) } }
fn raw_modules(ver: i64) -> i64 {
    let mut r = (16 * ver + 128) * ver + 64;
    if ver >= 2 { let n = ver / 7 + 2; r -= (25 * n - 10) * n - 55; if ver >= 7 { r -= 36; } } r
}
fn gf_mul(x: u8, y: u8) -> u8 { let mut z = 0u32; for i in (0..8).rev() { z = (z << 1) ^ ((z >> 7) * 0x11D); z ^= ((y as u32 >> i) & 1) * x as u32; } z as u8 }
fn rs_divisor(degree: usize) -> Vec<u8> {
    let mut res = vec![0u8; degree]; res[degree - 1] = 1; let mut root = 1;
    for _ in 0..degree { for j in 0..degree { res[j] = gf_mul(res[j], root); if j + 1 < degree { res[j] ^= res[j + 1]; } } root = gf_mul(root, 2); } res
}
fn rs_remainder(data: &[u8], div: &[u8]) -> Vec<u8> {
    let mut res = vec![0u8; div.len()];
    for b in data { let f = b ^ res.remove(0); res.push(0); for (r, c) in res.iter_mut().zip(div) { *r ^= gf_mul(*c, f); } } res
}
struct Grid { n: usize, m: Vec<bool>, f: Vec<bool> }
impl Grid {
    fn set(&mut self, x: usize, y: usize, dark: bool) { let i = y * self.n + x; self.m[i] = dark; self.f[i] = true; }
    fn format(&mut self, mask: u32) {
        let mut r = mask; for _ in 0..10 { r = (r << 1) ^ ((r >> 9) * 0x537); } let v = (mask << 10 | r) ^ 0x5412; let bit = |i: usize| (v >> i) & 1 != 0; let n = self.n;   // poziom M = 00
        for i in 0..6 { self.set(8, i, bit(i)); } self.set(8, 7, bit(6)); self.set(8, 8, bit(7)); self.set(7, 8, bit(8));
        for i in 9..15 { self.set(14 - i, 8, bit(i)); } for i in 0..8 { self.set(n - 1 - i, 8, bit(i)); } for i in 8..15 { self.set(8, n - 15 + i, bit(i)); } self.set(8, n - 8, true);
    }
    fn apply(&mut self, mask: u32) {
        for y in 0..self.n { for x in 0..self.n { let i = y * self.n + x; if self.f[i] { continue; }
            let on = match mask { 0 => (x + y) % 2 == 0, 1 => y % 2 == 0, 2 => x % 3 == 0, 3 => (x + y) % 3 == 0, 4 => (x / 3 + y / 2) % 2 == 0, 5 => x * y % 2 + x * y % 3 == 0, 6 => (x * y % 2 + x * y % 3) % 2 == 0, _ => ((x + y) % 2 + x * y % 3) % 2 == 0 };
            if on { self.m[i] = !self.m[i]; } } }
    }
    /// Ocena maski wg normy: serie, bloki 2×2, wzory podobne do znaczników narożników, równowaga.
    fn penalty(&self) -> i64 {
        let n = self.n; let mut s = 0; let mut line = vec![false; n];
        let count = |l: &[bool], p: &[u8; 11]| { let (mut k, mut i) = (0, 0); while i + 11 <= l.len() { if (0..11).all(|j| l[i + j] == (p[j] == b'1')) { k += 1; i += 11; } else { i += 1; } } k };   // jak str.count: bez nakładania
        for k in 0..2 * n {
            for (j, v) in line.iter_mut().enumerate() { *v = if k < n { self.m[k * n + j] } else { self.m[j * n + k - n] }; }
            s += 40 * (count(&line, b"10111010000") + count(&line, b"00001011101")); let mut run = 1;
            for w in line.windows(2) { if w[0] == w[1] { run += 1; } else { if run >= 5 { s += run - 2; } run = 1; } } if run >= 5 { s += run - 2; }
        }
        for y in 0..n - 1 { for x in 0..n - 1 { let v = self.m[y * n + x]; if v == self.m[y * n + x + 1] && v == self.m[(y + 1) * n + x] && v == self.m[(y + 1) * n + x + 1] { s += 3; } } }
        let (dark, sq) = (self.m.iter().filter(|v| **v).count() as i64, (n * n) as i64); s + (dark * 20 - sq * 10).abs() / sq * 10
    }
}
/// Macierz kodu QR (wiersze; true = ciemny moduł) dla tekstu, np. adresu strony. None – za długi tekst. `mask` – wymuszona maska 0–7.
pub fn qr_matrix(text: &str, mask: Option<u32>) -> Option<Vec<Vec<bool>>> {
    let data = text.as_bytes(); let t = tab(); let words_in = |v: i64| raw_modules(v) / 8 - t.ecc[v as usize] * t.blocks[v as usize];
    let ver = (1..=40).find(|v| 4 + if *v < 10 { 8 } else { 16 } + data.len() as i64 * 8 <= words_in(*v) * 8)?; let cap = words_in(ver) as usize * 8;
    let mut bits: Vec<bool> = vec![]; let mut put = |v: usize, n: usize| { bits.extend((0..n).rev().map(|i| (v >> i) & 1 == 1)); bits.len() };
    put(4, 4); put(data.len(), if ver < 10 { 8 } else { 16 }); let mut len = 0; for b in data { len = put(*b as usize, 8); } if data.is_empty() { len = put(0, 0); }
    len = put(0, (cap - len).min(4)); len = put(0, len.wrapping_neg() % 8); let mut pad = 0xEC; while len < cap { len = put(pad, 8); pad ^= 0xEC ^ 0x11; }
    let words: Vec<u8> = bits.chunks(8).map(|c| c.iter().fold(0, |a, b| a << 1 | *b as u8)).collect();
    let (nb, ecl, raw) = (t.blocks[ver as usize] as usize, t.ecc[ver as usize] as usize, raw_modules(ver) as usize / 8);
    let (nshort, slen) = (nb - raw % nb, raw / nb); let div = rs_divisor(ecl); let mut k = 0;
    let blocks: Vec<Vec<u8>> = (0..nb).map(|i| { let n = slen - ecl + (i >= nshort) as usize; let mut d = words[k..k + n].to_vec(); k += n; let e = rs_remainder(&d, &div); if i < nshort { d.push(0); } d.extend(e); d }).collect();
    let seq: Vec<u8> = (0..blocks[0].len()).flat_map(|i| blocks.iter().enumerate().filter(move |(j, _)| i != slen - ecl || *j >= nshort).map(move |(_, b)| b[i])).collect();
    let n = ver as usize * 4 + 17; let mut g = Grid { n, m: vec![false; n * n], f: vec![false; n * n] };
    for i in 0..n { g.set(6, i, i % 2 == 0); g.set(i, 6, i % 2 == 0); }
    for (cx, cy) in [(3, 3), (n as i64 - 4, 3), (3, n as i64 - 4)] { for dy in -4i64..5 { for dx in -4i64..5 { let (x, y) = (cx + dx, cy + dy); if (0..n as i64).contains(&x) && (0..n as i64).contains(&y) { g.set(x as usize, y as usize, !matches!(dx.abs().max(dy.abs()), 2 | 4)); } } } }
    if ver > 1 {
        let c = ver / 7 + 2; let step = (ver * 8 + c * 3 + 5) / (c * 4 - 4) * 2; let mut pos: Vec<i64> = (0..c - 1).map(|i| n as i64 - 7 - i * step).collect(); pos.push(6); pos.sort(); let c = c as usize;
        for (i, a) in pos.iter().enumerate() { for (j, b) in pos.iter().enumerate() { if (i, j) != (0, 0) && (i, j) != (0, c - 1) && (i, j) != (c - 1, 0) { for dy in -2i64..3 { for dx in -2i64..3 { g.set((a + dx) as usize, (b + dy) as usize, dx.abs().max(dy.abs()) != 1); } } } } }
    }
    g.format(0);
    if ver >= 7 {
        let mut r = ver as u32; for _ in 0..12 { r = (r << 1) ^ ((r >> 11) * 0x1F25); } let v = (ver as u32) << 12 | r;
        for i in 0..18 { let b = (v >> i) & 1 != 0; let (a, c) = (n - 11 + i % 3, i / 3); g.set(a, c, b); g.set(c, a, b); }
    }
    let (mut i, mut right, total) = (0, n as i64 - 1, seq.len() * 8);
    while right >= 1 {
        if right == 6 { right = 5; }
        for vert in 0..n { for j in 0..2 { let x = (right - j) as usize; let y = if (right + 1) & 2 == 0 { n - 1 - vert } else { vert }; let k = y * n + x; if !g.f[k] && i < total { g.m[k] = (seq[i >> 3] >> (7 - (i & 7))) & 1 != 0; i += 1; } } }
        right -= 2;
    }
    let mut best: Option<(i64, u32)> = None;
    for m in mask.map_or(0..8, |m| m..m + 1) { g.apply(m); g.format(m); let p = g.penalty(); if best.is_none_or(|b| p < b.0) { best = Some((p, m)); } g.apply(m); }
    let m = best?.1; g.apply(m); g.format(m); Some(g.m.chunks(n).map(<[bool]>::to_vec).collect())
}
/// Obrazek kodu QR (`px` – bok modułu, `border` – margines w modułach). W Pythonie domyślnie px=4, border=4. None – tekst za długi.
pub fn qr_pixmap_ex(text: &str, px: i64, border: i64, dark: &str, light: &str) -> Option<QPixmap> {
    let m = qr_matrix(text, None)?; let s = (m.len() as i64 + 2 * border) * px; let pm = QPixmap::new_i_i(s, s); pm.fill_Color(&col(light));
    let p = Pt::on(&pm); p.no_pen(); p.setBrush(&brush(dark));
    for (y, row) in m.iter().enumerate() { for (x, v) in row.iter().enumerate() { if *v { p.drawRect_i_i_i_i((x as i64 + border) * px, (y as i64 + border) * px, px, px); } } }
    drop(p); Some(pm)
}
pub fn qr_pixmap(text: &str, px: i64) -> Option<QPixmap> { qr_pixmap_ex(text, px, 4, "#111111", "#ffffff") }
