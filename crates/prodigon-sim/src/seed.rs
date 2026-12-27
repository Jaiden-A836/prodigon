//! Separate random streams drawn from one seed, so that using more numbers in
//! one part of a level never changes another.

use fastrand::Rng;

/// The stream belonging to `label` under this seed.
pub fn stream(seed: u64, label: &str) -> Rng {
    // FNV-1a over the label, mixed with the seed.
    let hash = label.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    Rng::with_seed(seed ^ hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stream repeats for the same seed and label and differs otherwise.
    #[test]
    fn streams_repeat_and_stay_apart() {
        let first = |seed, label| stream(seed, label).u64(..);
        assert_eq!(first(7, "layout"), first(7, "layout"));
        assert_ne!(first(7, "layout"), first(7, "loot"));
        assert_ne!(first(7, "layout"), first(8, "layout"));
    }
}
