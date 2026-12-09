//! CPython's integer-seeded MT19937 stream for R4 starting bonuses.

pub(super) struct PythonRandom {
    state: [u32; 624],
    cursor: usize,
}

impl PythonRandom {
    pub(super) fn new(seed: u32, stage: &str) -> Self {
        let words = super::seed_stream::entropy(seed, stage);
        Self::from_words(&words)
    }

    pub(super) fn from_seed(seed: u32) -> Self {
        Self::from_words(&[seed])
    }

    pub(super) fn from_words(mut words: &[u32]) -> Self {
        while words.len() > 1 && words.last() == Some(&0) {
            words = &words[..words.len() - 1];
        }
        let mut state = [0; 624];
        state[0] = 19650218_u32;
        for i in 1..624 {
            state[i] = 1812433253_u32
                .wrapping_mul(state[i - 1] ^ (state[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        let mut i = 1;
        for j in 0..624 {
            state[i] = (state[i] ^ (state[i - 1] ^ (state[i - 1] >> 30)).wrapping_mul(1664525))
                .wrapping_add(words[j % words.len()])
                .wrapping_add((j % words.len()) as u32);
            i = Self::increment(&mut state, i);
        }
        for _ in 0..623 {
            state[i] = (state[i] ^ (state[i - 1] ^ (state[i - 1] >> 30)).wrapping_mul(1566083941))
                .wrapping_sub(i as u32);
            i = Self::increment(&mut state, i);
        }
        state[0] = 0x80000000;
        Self { state, cursor: 624 }
    }

    fn increment(state: &mut [u32; 624], index: usize) -> usize {
        if index + 1 < 624 {
            index + 1
        } else {
            state[0] = state[623];
            1
        }
    }

    fn word(&mut self) -> u32 {
        if self.cursor == 624 {
            for i in 0..624 {
                let v = (self.state[i] & 0x80000000) | (self.state[(i + 1) % 624] & 0x7fffffff);
                self.state[i] = self.state[(i + 397) % 624]
                    ^ (v >> 1)
                    ^ (if v & 1 == 1 { 0x9908b0df } else { 0 });
            }
            self.cursor = 0;
        }
        let mut v = self.state[self.cursor];
        self.cursor += 1;
        v ^= v >> 11;
        v ^= (v << 7) & 0x9d2c5680;
        v ^= (v << 15) & 0xefc60000;
        v ^ (v >> 18)
    }

    pub(super) fn unit(&mut self) -> f64 {
        let high = u64::from(self.word() >> 5);
        let low = u64::from(self.word() >> 6);
        ((high << 26) | low) as f64 * (1.0 / (1_u64 << 53) as f64)
    }

    pub(super) fn below(&mut self, bound: u32) -> u32 {
        let shift = bound.leading_zeros();
        loop {
            let draw = self.word() >> shift;
            if draw < bound {
                return draw;
            }
        }
    }

    pub(super) fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (1..values.len()).rev() {
            values.swap(i, self.below(i as u32 + 1) as usize);
        }
    }
}
