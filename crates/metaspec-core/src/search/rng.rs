//! The random stream of a search: SplitMix64, its state set to the seed. One stream serves a
//! whole run and continues from step to step, so one seed on one document gives one result.
//!
//! [`Sample`] draws points without repeat from `1..=n` by a partial Fisher-Yates from the front,
//! in the memory and the draws of the points it gives, so a space too wide to list is sampled.
//! [`shuffle`] orders a short list, the neighbours of a hill climb's step.

use std::collections::HashMap;

/// A SplitMix64 stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// The stream whose state is `seed`.
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    /// The next output: `state += 0x9E3779B97F4A7C15`, then the SplitMix64 mix of the state,
    /// all arithmetic modulo 2^64.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// A partial Fisher-Yates from the front over the virtual list whose item `i` is the point
/// `i + 1`, of `n` items: the `k`-th call (from 0) draws `r`, swaps the items `k` and
/// `k + r mod (n - k)` and gives item `k`. Only the swapped items are held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    n: u64,
    k: u64,
    swapped: HashMap<u64, u64>,
}

impl Sample {
    /// A sample of the points `1..=n`.
    pub fn new(n: u64) -> Sample {
        Sample {
            n,
            k: 0,
            swapped: HashMap::new(),
        }
    }

    /// The next point, drawn from `rng`; none once all `n` are given.
    pub fn next(&mut self, rng: &mut Rng) -> Option<u64> {
        if self.k >= self.n {
            return None;
        }
        let k = self.k;
        let j = k + rng.next_u64() % (self.n - k);
        let at = |s: &Self, i: u64| s.swapped.get(&i).copied().unwrap_or(i);
        let (item_k, item_j) = (at(self, k), at(self, j));
        // Item k is given and never read again; item j takes item k's place.
        self.swapped.remove(&k);
        if j != k {
            self.swapped.insert(j, item_k);
        }
        self.k += 1;
        Some(item_j + 1)
    }
}

/// Shuffles `items` by a Fisher-Yates from the back: for `k` from the last item down to item 1,
/// draws `r` and swaps the items `k` and `r mod (k + 1)`. A list of fewer than two items draws
/// nothing.
pub fn shuffle<T>(rng: &mut Rng, items: &mut [T]) {
    for k in (1..items.len()).rev() {
        let j = rng.next_u64() % (k as u64 + 1);
        items.swap(k, usize::try_from(j).expect("j is at most k"));
    }
}

/// The first `k` points of a [`Sample`] of `1..=n` (all `n` when `k` is larger).
pub fn sample(rng: &mut Rng, n: u64, k: u64) -> Vec<u64> {
    let mut s = Sample::new(n);
    (0..k).map_while(|_| s.next(rng)).collect()
}
