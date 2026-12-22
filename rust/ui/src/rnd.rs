//! `random.Random(ziarno)` z Pythona (Mersenne Twister) – te same liczby, więc te same gwiazdy, tło i dźwięki.
pub struct PyRandom { mt: [u32; 624], i: usize }
impl PyRandom {
    pub fn new(seed: u64) -> PyRandom {
        let key: Vec<u32> = if seed >> 32 == 0 { vec![seed as u32] } else { vec![seed as u32, (seed >> 32) as u32] };
        let mut m = [0u32; 624]; m[0] = 19650218;
        for i in 1..624 { m[i] = 1812433253u32.wrapping_mul(m[i - 1] ^ (m[i - 1] >> 30)).wrapping_add(i as u32); }
        let (mut i, mut j) = (1, 0);
        for _ in 0..624.max(key.len()) {
            m[i] = (m[i] ^ (m[i - 1] ^ (m[i - 1] >> 30)).wrapping_mul(1664525)).wrapping_add(key[j]).wrapping_add(j as u32); i += 1; j += 1;
            if i >= 624 { m[0] = m[623]; i = 1; } if j >= key.len() { j = 0; }
        }
        for _ in 0..623 { m[i] = (m[i] ^ (m[i - 1] ^ (m[i - 1] >> 30)).wrapping_mul(1566083941)).wrapping_sub(i as u32); i += 1; if i >= 624 { m[0] = m[623]; i = 1; } }
        m[0] = 0x8000_0000; PyRandom { mt: m, i: 624 }
    }
    /// Ziarno z zegara – gdy powtarzalność nie jest potrzebna.
    pub fn seeded() -> PyRandom { PyRandom::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)) }
    fn u32(&mut self) -> u32 {
        if self.i >= 624 {
            for k in 0..624 { let y = (self.mt[k] & 0x8000_0000) | (self.mt[(k + 1) % 624] & 0x7fff_ffff); self.mt[k] = self.mt[(k + 397) % 624] ^ (y >> 1) ^ if y & 1 != 0 { 0x9908_b0df } else { 0 }; }
            self.i = 0;
        }
        let mut y = self.mt[self.i]; self.i += 1;
        y ^= y >> 11; y ^= (y << 7) & 0x9d2c_5680; y ^= (y << 15) & 0xefc6_0000; y ^ (y >> 18)
    }
    /// `random()` – 0 ≤ x < 1
    pub fn random(&mut self) -> f64 { let a = (self.u32() >> 5) as f64; let b = (self.u32() >> 6) as f64; (a * 67108864.0 + b) * (1.0 / 9007199254740992.0) }
    pub fn uniform(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.random() }
    /// `randrange(n)` (n ≤ 2³²−1)
    pub fn below(&mut self, n: usize) -> usize { if n == 0 { return 0; } let k = usize::BITS - n.leading_zeros(); loop { let r = (self.u32() >> (32 - k)) as usize; if r < n { return r; } } }
    pub fn choice<T: Copy>(&mut self, v: &[T]) -> T { v[self.below(v.len())] }
    /// Losowa kolejność (jak `random.sample(v, len(v))`).
    pub fn shuffled<T: Clone>(&mut self, v: &[T]) -> Vec<T> { let mut pool = v.to_vec(); let n = v.len(); (0..n).map(|i| { let j = self.below(n - i); let x = pool[j].clone(); pool[j] = pool[n - i - 1].clone(); x }).collect() }
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn jak_w_pythonie() {   // wartości z Pythona: random.Random(11)
        let mut r = PyRandom::new(11); let v: Vec<f64> = (0..3).map(|_| r.random()).collect(); assert_eq!(v, [0.4523795535098186, 0.559772386080496, 0.9242105840237294]);
        let mut r = PyRandom::new(3); let v: Vec<usize> = (0..12).map(|_| r.below(256)).collect(); assert_eq!(v, [121, 66, 189, 242, 33, 6, 240, 132, 119, 98, 240, 243]);
        let mut r = PyRandom::new(7); assert_eq!(r.shuffled(&[1, 2, 3, 4, 5, 6, 7, 8]), [6, 2, 4, 1, 5, 3, 8, 7]);
    }
}
