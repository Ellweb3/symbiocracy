//! Simulation metrics.
//!
//! Implements **§7 Metrics** from `docs/core-model.md`.

use serde::{Deserialize, Serialize};

/// Aggregate statistics for one simulation run, serialisable to JSON.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Summary {
    /// Gini coefficient of total consumption per person (0 = perfect equality).
    pub gini_consumption: f64,
    /// `max(balance / (lifetime · issue))` over all persons and ticks; must be ≤ 1.0.
    pub max_balance_ratio: f64,
    /// Longest wait (in ticks) before any applicant received a scarce slot.
    pub slot_max_wait: u64,
    /// Total number of barter attempts that were rejected.
    pub rejected_transfers: u64,
}

/// Compute the Gini coefficient of a slice of non-negative scalars.
///
/// Returns 0.0 if the slice is empty or all values are zero.
pub fn gini(values: &[f64]) -> f64 {
    let n = values.len();
    if n == 0 {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
    let total: f64 = sorted.iter().sum();
    if total == 0.0 {
        return 0.0;
    }
    let numerator: f64 = sorted
        .iter()
        .enumerate()
        .map(|(i, &v)| (2 * (i + 1)) as f64 * v)
        .sum::<f64>()
        - (n + 1) as f64 * total;
    numerator / (n as f64 * total)
}

/// Compute max `balance_component / (lifetime * issue_component)` over all
/// persons and over all three components, clamped to avoid division by zero.
///
/// `balances`: current balance for each person.
/// `max_bundle`: `lifetime · issue` (saturating multiply of issue and lifetime).
pub fn max_balance_ratio_now(balances: &[crate::Bundle], max_bundle: crate::Bundle) -> f64 {
    let mut ratio = 0.0_f64;
    for b in balances {
        if max_bundle.energy > 0 {
            ratio = ratio.max(b.energy as f64 / max_bundle.energy as f64);
        }
        if max_bundle.compute > 0 {
            ratio = ratio.max(b.compute as f64 / max_bundle.compute as f64);
        }
        if max_bundle.land > 0 {
            ratio = ratio.max(b.land as f64 / max_bundle.land as f64);
        }
    }
    ratio
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gini_perfect_equality() {
        let v = vec![1.0, 1.0, 1.0, 1.0];
        let g = gini(&v);
        assert!((g - 0.0).abs() < 1e-10, "expected 0, got {g}");
    }

    #[test]
    fn gini_maximum_inequality() {
        // One person has everything, all others have zero.
        let v = vec![0.0, 0.0, 0.0, 100.0];
        let g = gini(&v);
        // Gini = (n-1)/n for this case
        let expected = 3.0 / 4.0;
        assert!((g - expected).abs() < 1e-10, "expected {expected}, got {g}");
    }

    #[test]
    fn gini_empty_is_zero() {
        assert_eq!(gini(&[]), 0.0);
    }

    #[test]
    fn gini_all_zero_is_zero() {
        assert_eq!(gini(&[0.0, 0.0, 0.0]), 0.0);
    }

    #[test]
    fn max_balance_ratio_at_capacity() {
        use crate::Bundle;
        let issue = Bundle::new(100, 10, 500);
        let lifetime = 7u64;
        let max_b = issue.saturating_mul(lifetime);
        // Balance exactly at capacity → ratio = 1.0
        let balances = vec![max_b];
        let r = max_balance_ratio_now(&balances, max_b);
        assert!((r - 1.0).abs() < 1e-10, "expected 1.0, got {r}");
    }
}
