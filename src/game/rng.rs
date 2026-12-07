use std::time::{SystemTime, UNIX_EPOCH};

/// Deterministic xorshift64* PRNG so the core game engine stays pure and testable.
#[derive(Debug, Clone)]
pub struct GameRng {
    state: u64,
}

impl GameRng {
    /// Creates an RNG from an explicit 64-bit seed.
    pub fn from_seed(seed: u64) -> Self {
        let non_zero = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        Self { state: non_zero }
    }

    /// Creates an RNG seeded from the system clock.
    pub fn from_system_time() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xA5A5_5A5A_1234_5678);
        Self::from_seed(nanos ^ 0x517C_C1B7_2722_0A95)
    }

    /// Returns the next 64-bit pseudo-random unsigned integer.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Returns a uniform integer in `0..upper` (or `0` if `upper == 0`).
    pub fn gen_range(&mut self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % upper
    }

    /// Returns `true` with approximate probability `prob` in `[0.0, 1.0]`.
    pub fn chance(&mut self, prob: f32) -> bool {
        if prob <= 0.0 {
            return false;
        }
        if prob >= 1.0 {
            return true;
        }
        let unit = ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64);
        (unit as f32) < prob
    }

    /// Fisher-Yates in-place shuffle.
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        if slice.len() <= 1 {
            return;
        }
        for i in (1..slice.len()).rev() {
            let j = self.gen_range(i + 1);
            slice.swap(i, j);
        }
    }
}
