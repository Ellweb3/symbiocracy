//! Shock definitions and application.
//!
//! Implements **§6 Shocks** from `docs/core-model.md`.

use crate::{Bundle, Tick};
use serde::{Deserialize, Serialize};

/// A disturbance injected into the economy.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Shock {
    /// Reduces the energy component of issuance between `from_tick` and
    /// `to_tick` (inclusive) by multiplying by `factor ∈ [0, 1]`.
    /// Invariant Q still holds because issuance only shrinks.
    EnergyShortfall {
        from_tick: Tick,
        to_tick: Tick,
        /// Multiplier applied to energy issuance; must be in [0, 1].
        factor: f64,
    },
    /// Each tick a fraction `rate` of agents *try* to transfer quota.
    /// No transfer action exists, so every attempt is rejected and logged.
    BarterAttempt {
        /// Fraction of agents that attempt barter per tick, in [0, 1].
        rate: f64,
    },
}

impl Shock {
    /// Compute effective issuance for tick `t`, applying this shock if active.
    ///
    /// For `EnergyShortfall`: multiplies energy by `factor` during the window.
    /// For `BarterAttempt`: issuance is unchanged (affects agent behaviour only).
    pub fn apply_to_issue(&self, t: Tick, base_issue: Bundle) -> Bundle {
        match self {
            Shock::EnergyShortfall {
                from_tick,
                to_tick,
                factor,
            } => {
                if t >= *from_tick && t <= *to_tick {
                    Bundle {
                        energy: (base_issue.energy as f64 * factor) as u64,
                        ..base_issue
                    }
                } else {
                    base_issue
                }
            }
            Shock::BarterAttempt { .. } => base_issue,
        }
    }

    /// Barter rate active at tick `t`, if any.
    pub fn barter_rate(&self, _t: Tick) -> Option<f64> {
        match self {
            Shock::BarterAttempt { rate } => Some(*rate),
            _ => None,
        }
    }
}

/// Compute effective issuance at tick `t` after applying all shocks.
pub fn effective_issue(shocks: &[Shock], t: Tick, base_issue: Bundle) -> Bundle {
    shocks
        .iter()
        .fold(base_issue, |acc, s| s.apply_to_issue(t, acc))
}

/// Maximum barter rate active at tick `t` across all shocks.
pub fn max_barter_rate(shocks: &[Shock], t: Tick) -> f64 {
    shocks
        .iter()
        .filter_map(|s| s.barter_rate(t))
        .fold(0.0_f64, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn energy_shortfall_reduces_energy() {
        let shock = Shock::EnergyShortfall {
            from_tick: 10,
            to_tick: 20,
            factor: 0.6,
        };
        let base = Bundle::new(300, 20, 900);
        // Inside window
        let reduced = shock.apply_to_issue(15, base);
        assert_eq!(reduced.energy, 180); // 300 * 0.6
        assert_eq!(reduced.compute, 20);
        assert_eq!(reduced.land, 900);
        // Outside window
        assert_eq!(shock.apply_to_issue(5, base), base);
        assert_eq!(shock.apply_to_issue(21, base), base);
    }

    #[test]
    fn barter_attempt_does_not_change_issuance() {
        let shock = Shock::BarterAttempt { rate: 0.3 };
        let base = Bundle::new(300, 20, 900);
        assert_eq!(shock.apply_to_issue(50, base), base);
    }

    #[test]
    fn invariant_q_still_holds_under_shortfall() {
        // Issuance only shrinks, so the max balance bound can only be tighter.
        let shock = Shock::EnergyShortfall {
            from_tick: 0,
            to_tick: 100,
            factor: 0.0,
        };
        let base = Bundle::new(300, 20, 900);
        let eff = shock.apply_to_issue(50, base);
        assert_eq!(eff.energy, 0);
        // Max balance = lifetime * effective_issue ≤ lifetime * base_issue ✓
    }
}
