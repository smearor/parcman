//! [`MazeRng`] - the deterministic generator of walls and choices.

use crate::MazeSeed;
use rand::RngExt;
use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_pcg::Pcg64;

/// A deterministic generator the maze generation and the ghost AI
/// share - same seed, same game, so levels stay reproducible and
/// tests need no entropy. Backed by [`Pcg64`], a fixed published
/// algorithm: unlike `StdRng`/`SmallRng` its stream is stable
/// across dependency updates, so a level's seed keeps its maze.
#[derive(Debug, Clone)]
pub struct MazeRng {
    /// The seeded generator.
    rng: Pcg64,
}

impl MazeRng {
    /// A generator seeded by `seed`.
    pub fn new(seed: MazeSeed) -> Self {
        Self {
            rng: Pcg64::seed_from_u64(seed.0),
        }
    }

    /// The next pseudo-random `u64`.
    pub fn next_u64(&mut self) -> u64 {
        self.rng.random()
    }

    /// A pseudo-random `f64` in `0.0..1.0`.
    pub fn next_f64(&mut self) -> f64 {
        self.rng.random()
    }

    /// A pseudo-random index `0..n` - `0` for empty ranges.
    /// `random_range` samples without modulo bias.
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { self.rng.random_range(0..n) }
    }

    /// Fisher-Yates shuffle of `items` driven by this generator.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        items.shuffle(&mut self.rng);
    }
}

#[cfg(test)]
mod tests {
    use super::MazeRng;
    use super::MazeSeed;

    #[test]
    fn same_seed_same_stream() {
        let mut a = MazeRng::new(MazeSeed(42));
        let mut b = MazeRng::new(MazeSeed(42));
        for _ in 0..16 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn below_stays_in_range() {
        let mut rng = MazeRng::new(MazeSeed(7));
        assert_eq!(rng.below(0), 0);
        for _ in 0..64 {
            assert!(rng.below(9) < 9);
        }
    }
}
