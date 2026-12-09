//! Compatibility with the R4 named streams: BLAKE2b-128, SeedSequence and PCG64.

const IV: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];
const PERMUTATIONS: [[usize; 16]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
];

fn mix_block(v: &mut [u64; 16], [a, b, c, d]: [usize; 4], x: u64, y: u64) {
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
    v[d] = (v[d] ^ v[a]).rotate_right(32);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(24);
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
    v[d] = (v[d] ^ v[a]).rotate_right(16);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(63);
}

// Named stream payloads fit one BLAKE2b block. The digest-size parameter
// is part of the hash; truncating a 64-byte digest gives another stream.
pub(super) fn entropy(seed: u32, stage: &str) -> [u32; 4] {
    let payload = format!("settlers3-mapgen/v2/{seed}/{stage}");
    let mut block = [0; 128];
    block[..payload.len()].copy_from_slice(payload.as_bytes());
    let words: [u64; 16] =
        std::array::from_fn(|i| u64::from_le_bytes(block[8 * i..8 * i + 8].try_into().unwrap()));
    let mut h = IV;
    h[0] ^= 0x0101_0010;
    let mut v = [0; 16];
    v[..8].copy_from_slice(&h);
    v[8..].copy_from_slice(&IV);
    v[12] ^= payload.len() as u64;
    v[14] = !v[14];
    let groups = [
        [0, 4, 8, 12],
        [1, 5, 9, 13],
        [2, 6, 10, 14],
        [3, 7, 11, 15],
        [0, 5, 10, 15],
        [1, 6, 11, 12],
        [2, 7, 8, 13],
        [3, 4, 9, 14],
    ];
    for round in 0..12 {
        let p = PERMUTATIONS[round % 10];
        for (i, group) in groups.into_iter().enumerate() {
            mix_block(&mut v, group, words[p[2 * i]], words[p[2 * i + 1]]);
        }
    }
    let a = h[0] ^ v[0] ^ v[8];
    let b = h[1] ^ v[1] ^ v[9];
    [a as u32, (a >> 32) as u32, b as u32, (b >> 32) as u32]
}

fn seed_sequence(words: [u32; 4]) -> [u64; 4] {
    let mut constant = 0x43b0_d7e5_u32;
    let mut hash = |word: u32| {
        let value = word ^ constant;
        constant = constant.wrapping_mul(0x931e_8875);
        let value = value.wrapping_mul(constant);
        value ^ (value >> 16)
    };
    let mut pool = words.map(&mut hash);
    for source in 0..4 {
        for dest in 0..4 {
            if source != dest {
                let mixed = pool[dest]
                    .wrapping_mul(0xca01_f9dd)
                    .wrapping_sub(hash(pool[source]).wrapping_mul(0x4973_f715));
                pool[dest] = mixed ^ (mixed >> 16);
            }
        }
    }
    let mut constant = 0x8b51_f9dd_u32;
    let state: [u32; 8] = std::array::from_fn(|i| {
        let word = pool[i % 4] ^ constant;
        constant = constant.wrapping_mul(0x58f3_8ded);
        let word = word.wrapping_mul(constant);
        word ^ (word >> 16)
    });
    std::array::from_fn(|i| u64::from(state[i * 2]) | (u64::from(state[i * 2 + 1]) << 32))
}

const MULTIPLIER: u128 = 47026247687942121848144207491837523525;

pub(super) struct SeedStream {
    state: u128,
    increment: u128,
    high_word: Option<u32>,
}

impl SeedStream {
    pub(super) fn new(seed: u32, stage: &str) -> Self {
        Self::from_words(entropy(seed, stage))
    }

    pub(super) fn from_seed(seed: u32) -> Self {
        Self::from_seed_u64(seed.into())
    }

    pub(super) fn from_seed_u64(seed: u64) -> Self {
        Self::from_words([seed as u32, (seed >> 32) as u32, 0, 0])
    }

    fn from_words(words: [u32; 4]) -> Self {
        let [a, b, c, d] = seed_sequence(words);
        let initial = (u128::from(a) << 64) | u128::from(b);
        let increment = (((u128::from(c) << 64) | u128::from(d)) << 1) | 1;
        let state = initial
            .wrapping_add(increment)
            .wrapping_mul(MULTIPLIER)
            .wrapping_add(increment);
        Self {
            state,
            increment,
            high_word: None,
        }
    }

    pub(super) fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(MULTIPLIER)
            .wrapping_add(self.increment);
        let high = (self.state >> 64) as u64;
        let low = self.state as u64;
        (high ^ low).rotate_right((high >> 58) as u32)
    }

    pub(super) fn uniform(&mut self, low: f64, high: f64) -> f64 {
        let value = (self.next_u64() >> 11) as f64 * (1.0 / (1_u64 << 53) as f64);
        low + (high - low) * value
    }

    fn next_word(&mut self) -> u32 {
        if let Some(word) = self.high_word.take() {
            return word;
        }
        let bits = self.next_u64();
        self.high_word = Some((bits >> 32) as u32);
        bits as u32
    }

    pub(super) fn below(&mut self, bound: usize) -> usize {
        if bound == 1 {
            return 0;
        }
        let bound = bound as u32;
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let product = u64::from(self.next_word()) * u64::from(bound);
            if product as u32 >= threshold {
                return (product >> 32) as usize;
            }
        }
    }

    /// NumPy's uint8 uniform loop consumes four draws per 32-bit word.
    /// Its byte buffer is local to each array invocation.
    pub(super) fn resource_quantities(&mut self, count: usize) -> impl Iterator<Item = u8> + '_ {
        let mut word = 0;
        let mut remaining = 0;
        (0..count).map(move |_| loop {
            if remaining == 0 {
                word = self.next_word();
                remaining = 4;
            }
            let product = u16::from(word as u8) * 15;
            word >>= 8;
            remaining -= 1;
            if product as u8 >= 1 {
                break (product >> 8) as u8 + 1;
            }
        })
    }

    /// NumPy's int16 bounded loop uses two draws per 32-bit word.
    pub(super) fn int16_range(
        &mut self,
        count: usize,
        low: u16,
        high: u16,
    ) -> impl Iterator<Item = u16> + '_ {
        let bound = high - low;
        let threshold = bound.wrapping_neg() % bound;
        let mut word = 0;
        let mut upper = false;
        (0..count).map(move |_| loop {
            let draw = if upper {
                word >> 16
            } else {
                word = self.next_word();
                word & 0xffff
            };
            upper = !upper;
            let product = draw * u32::from(bound);
            if product as u16 >= threshold {
                break low + (product >> 16) as u16;
            }
        })
    }

    /// NumPy's inversion route for the small mean of the standard stone stock.
    pub(super) fn binomial_small(&mut self, count: usize, p: f64) -> usize {
        let n = count as f64;
        let q = 1.0 - p;
        let mean = n * p;
        let initial = libm::exp(n * libm::log(q));
        let limit = n.min(mean + 10.0 * (mean * q + 1.0).sqrt()) as usize;
        loop {
            let mut uniform = self.uniform(0.0, 1.0);
            let mut mass = initial;
            let mut successes = 0;
            while uniform > mass && successes <= limit {
                successes += 1;
                uniform -= mass;
                mass *= (n - successes as f64 + 1.0) * p / (successes as f64 * q);
            }
            if successes <= limit {
                return successes;
            }
        }
    }

    fn interval(&mut self, maximum: usize) -> usize {
        let maximum = maximum as u32;
        let mask = u32::MAX >> maximum.leading_zeros();
        loop {
            let draw = self.next_word() & mask;
            if draw <= maximum {
                return draw as usize;
            }
        }
    }

    pub(super) fn permutation(&mut self, count: usize) -> Vec<usize> {
        let mut order: Vec<_> = (0..count).collect();
        for i in (1..count).rev() {
            order.swap(i, self.interval(i));
        }
        order
    }

    pub(super) fn choice(&mut self, population: usize, count: usize) -> Vec<usize> {
        if population > 10_000 && count > population / 50 {
            let mut order: Vec<_> = (0..population).collect();
            for i in (population.saturating_sub(count).max(1)..population).rev() {
                order.swap(i, self.below(i + 1));
            }
            return order.split_off(population - count);
        }

        // Floyd's sampling and the final bounded shuffle match Generator.choice.
        let mut used = vec![false; population];
        let mut sample = Vec::with_capacity(count);
        for i in population - count..population {
            let draw = self.below(i + 1);
            let value = if used[draw] { i } else { draw };
            used[value] = true;
            sample.push(value);
        }
        for i in (1..count).rev() {
            sample.swap(i, self.below(i + 1));
        }
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_stream_matches_numpy_draws_and_both_sampling_paths() {
        let mut rng = SeedStream::new(2026100817, "starts_bridge");
        assert_eq!(
            std::array::from_fn::<_, 10, _>(|_| rng.below(1000)),
            [584, 93, 915, 515, 210, 577, 567, 759, 912, 39]
        );
        assert_eq!(rng.permutation(12), [1, 8, 3, 10, 11, 2, 5, 9, 0, 6, 4, 7]);
        assert_eq!(rng.choice(300, 8), [185, 52, 9, 231, 116, 114, 213, 132]);
        assert_eq!(
            &rng.choice(18000, 16000)[..8],
            [16073, 653, 12853, 2646, 10893, 7993, 14950, 1583]
        );
    }
}
