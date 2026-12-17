//! Sortition: drawing a chamber by lot, and how likely a faction is to capture it.
//!
//! A chamber of `k` members is drawn uniformly without replacement from `n` citizens. If `f` of
//! them belong to a faction, the faction's seat count is hypergeometric. Capture means holding
//! at least `m` seats (simple majority, or two thirds for critical decisions).

use rand::Rng;

/// Draw `k` distinct citizens out of `n` (indices `0..n`), uniformly.
pub fn draw<R: Rng + ?Sized>(n: usize, k: usize, rng: &mut R) -> Vec<usize> {
    rand::seq::index::sample(rng, n, k.min(n)).into_vec()
}

fn ln_choose(n: usize, k: usize) -> f64 {
    if k > n {
        return f64::NEG_INFINITY;
    }
    let k = k.min(n - k);
    (0..k)
        .map(|i| ((n - i) as f64).ln() - ((i + 1) as f64).ln())
        .sum()
}

/// Probability that exactly `x` of the `k` drawn members belong to a faction of size `f`.
pub fn seats_pmf(n: usize, f: usize, k: usize, x: usize) -> f64 {
    if x > k || x > f || k - x > n - f {
        return 0.0;
    }
    (ln_choose(f, x) + ln_choose(n - f, k - x) - ln_choose(n, k)).exp()
}

/// Probability that a faction of size `f` gets at least `m` of the `k` seats.
pub fn capture_probability(n: usize, f: usize, k: usize, m: usize) -> f64 {
    (m..=k).map(|x| seats_pmf(n, f, k, x)).sum::<f64>().min(1.0)
}

/// Seats needed for a simple majority of `k`.
pub fn majority(k: usize) -> usize {
    k / 2 + 1
}

/// Seats needed for a two-thirds supermajority of `k`.
pub fn two_thirds(k: usize) -> usize {
    (2 * k).div_ceil(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn pmf_sums_to_one() {
        let s: f64 = (0..=15).map(|x| seats_pmf(300, 60, 15, x)).sum();
        assert!((s - 1.0).abs() < 1e-9, "{s}");
    }

    #[test]
    fn thresholds() {
        assert_eq!(majority(15), 8);
        assert_eq!(two_thirds(15), 10);
    }

    #[test]
    fn small_faction_rarely_captures() {
        // 20% faction, 15 seats, simple majority: well under 1%.
        let p = capture_probability(300, 60, 15, 8);
        assert!(p < 0.01, "{p}");
        // Capture is monotone in faction size.
        let mut last = 0.0;
        for f in (0..=300).step_by(15) {
            let q = capture_probability(300, f, 15, 8);
            assert!(q + 1e-12 >= last);
            last = q;
        }
    }

    #[test]
    fn simulation_matches_theory() {
        let mut rng = ChaCha8Rng::seed_from_u64(7);
        let (n, f, k, m) = (300, 120, 15, 8);
        let trials = 20_000;
        let hits = (0..trials)
            .filter(|_| draw(n, k, &mut rng).iter().filter(|&&i| i < f).count() >= m)
            .count();
        let freq = hits as f64 / trials as f64;
        let p = capture_probability(n, f, k, m);
        assert!((freq - p).abs() < 0.01, "freq {freq} vs theory {p}");
    }

    #[test]
    fn draw_is_distinct() {
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut d = draw(50, 15, &mut rng);
        d.sort_unstable();
        d.dedup();
        assert_eq!(d.len(), 15);
    }
}
