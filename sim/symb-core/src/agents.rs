//! Person state and per-tick behaviour.
//!
//! Each tick an agent:
//!   1. Consumes a seeded-random fraction of their balance.
//!   2. With probability `slot_apply_prob`, joins the queue for the first
//!      eligible slot they are not already in.
//!   3. When a `BarterAttempt` shock is active, may attempt a barter (always
//!      rejected and logged per §6).

use crate::quota::PersonQuota;
use crate::{AgentId, Bundle, Tick};
use serde::{Deserialize, Serialize};

/// All runtime state for one simulated person.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PersonState {
    pub id: AgentId,
    pub quota: PersonQuota,
}

impl PersonState {
    pub fn new(id: AgentId) -> Self {
        Self {
            id,
            quota: PersonQuota::default(),
        }
    }

    /// Current total balance.
    pub fn balance(&self) -> Bundle {
        self.quota.balance()
    }

    /// Compute the amount to consume this tick: `fraction * balance` (floor).
    ///
    /// `fraction` ∈ [0, 1] should be drawn from seeded RNG by the caller.
    pub fn consume_amount(&self, fraction: f64) -> Bundle {
        self.balance().scale_f64(fraction)
    }

    /// Apply consumption; delegates to [`PersonQuota::consume`].
    pub fn consume(&mut self, amount: Bundle) -> Result<(), crate::quota::InsufficientBalance> {
        self.quota.consume(amount)
    }

    /// Issue a new tranche; delegates to [`PersonQuota::issue`].
    pub fn issue(&mut self, amount: Bundle, expires_at: Tick) {
        self.quota.issue(amount, expires_at);
    }

    /// Expire stale tranches; delegates to [`PersonQuota::expire_at`].
    pub fn expire_at(&mut self, t: Tick) -> Vec<crate::quota::Tranche> {
        self.quota.expire_at(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consume_amount_scales_balance() {
        let mut p = PersonState::new(AgentId(0));
        p.issue(Bundle::new(100, 10, 500), 10);
        let amt = p.consume_amount(0.5);
        assert_eq!(amt.energy, 50);
        assert_eq!(amt.compute, 5);
        assert_eq!(amt.land, 250);
    }

    #[test]
    fn consume_reduces_balance() {
        let mut p = PersonState::new(AgentId(0));
        p.issue(Bundle::new(100, 10, 500), 10);
        p.consume(Bundle::new(60, 6, 300)).unwrap();
        assert_eq!(p.balance().energy, 40);
    }
}
