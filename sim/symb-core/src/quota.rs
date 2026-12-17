//! Personal quota management: tranches with FIFO consumption and expiry.
//!
//! Implements **§3 Personal quotas** from `docs/core-model.md`.
//! **Invariant Q**: `balance(p) ≤ lifetime · issue` (component-wise).

use crate::{Bundle, Tick};
use serde::{Deserialize, Serialize};

/// Returned by [`PersonQuota::consume`] when the balance is insufficient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsufficientBalance;

/// A single quota tranche: a bundle that expires at a specific tick.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tranche {
    pub amount: Bundle,
    pub expires_at: Tick,
}

/// All quota tranches held by one person, kept sorted by `expires_at` ascending.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PersonQuota {
    /// Invariant: sorted by `expires_at` ascending, non-empty amounts.
    pub tranches: Vec<Tranche>,
}

impl PersonQuota {
    /// Total balance across all live tranches.
    pub fn balance(&self) -> Bundle {
        self.tranches.iter().fold(Bundle::ZERO, |acc, t| {
            acc.checked_add(t.amount)
                .expect("balance overflow — issue too large")
        })
    }

    /// **Issue** (§3 Rule 1): add a new tranche `(issue, t + lifetime)`.
    pub fn issue(&mut self, amount: Bundle, expires_at: Tick) {
        // Insert in sorted order (new tranche always has the furthest expiry).
        self.tranches.push(Tranche { amount, expires_at });
        // Keep sorted ascending by expires_at.
        self.tranches.sort_unstable_by_key(|t| t.expires_at);
    }

    /// **Expire** (§3 Rule 2): remove all tranches with `expires_at ≤ t`.
    ///
    /// Returns the aggregate bundle of expired quota.
    pub fn expire_at(&mut self, t: Tick) -> Vec<Tranche> {
        let expired: Vec<Tranche> = self
            .tranches
            .iter()
            .take_while(|tr| tr.expires_at <= t)
            .cloned()
            .collect();
        let n = expired.len();
        self.tranches.drain(0..n);
        expired
    }

    /// **Consume** (§3 Rule 3): draw `amount` from earliest-expiring tranches first.
    ///
    /// Returns `Err(InsufficientBalance)` if the total balance is insufficient.
    pub fn consume(&mut self, amount: Bundle) -> Result<(), InsufficientBalance> {
        let bal = self.balance();
        if !amount.le(bal) {
            return Err(InsufficientBalance);
        }
        let mut remaining = amount;
        for tranche in self.tranches.iter_mut() {
            if remaining.is_zero() {
                break;
            }
            let take = Bundle {
                energy: remaining.energy.min(tranche.amount.energy),
                compute: remaining.compute.min(tranche.amount.compute),
                land: remaining.land.min(tranche.amount.land),
            };
            tranche.amount.energy -= take.energy;
            tranche.amount.compute -= take.compute;
            tranche.amount.land -= take.land;
            remaining.energy -= take.energy;
            remaining.compute -= take.compute;
            remaining.land -= take.land;
        }
        // Remove zero tranches.
        self.tranches.retain(|t| !t.amount.is_zero());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> PersonQuota {
        let mut q = PersonQuota::default();
        q.issue(Bundle::new(100, 10, 500), 5);
        q.issue(Bundle::new(100, 10, 500), 10);
        q
    }

    #[test]
    fn balance_sums_tranches() {
        let q = setup();
        assert_eq!(q.balance(), Bundle::new(200, 20, 1000));
    }

    #[test]
    fn expire_removes_old_tranches() {
        let mut q = setup();
        let expired = q.expire_at(5);
        assert_eq!(expired.len(), 1);
        assert_eq!(q.balance(), Bundle::new(100, 10, 500));
    }

    #[test]
    fn consume_fifo() {
        let mut q = PersonQuota::default();
        q.issue(Bundle::new(50, 5, 200), 5);
        q.issue(Bundle::new(100, 10, 500), 10);

        // Consume 60 energy only.
        // Takes 50 from tranche 1 (expires 5), then 10 from tranche 2 (expires 10).
        q.consume(Bundle::new(60, 0, 0)).unwrap();
        assert_eq!(q.balance().energy, 90);

        // Tranche 1 still has compute=5 and land=200 — not fully exhausted, so it stays.
        assert_eq!(q.tranches.len(), 2);
        assert_eq!(q.tranches[0].expires_at, 5);
        assert_eq!(q.tranches[0].amount.energy, 0);
        assert_eq!(q.tranches[0].amount.compute, 5);

        // Now consume all remaining compute and land from tranche 1 too.
        q.consume(Bundle::new(0, 5, 200)).unwrap();
        // Now tranche 1 is fully exhausted and removed.
        assert_eq!(q.tranches.len(), 1);
        assert_eq!(q.tranches[0].expires_at, 10);
    }

    #[test]
    fn consume_insufficient_fails() {
        let mut q = setup();
        assert!(q.consume(Bundle::new(300, 0, 0)).is_err());
    }

    #[test]
    fn invariant_q_single_person() {
        // After `lifetime` ticks of issue without any consumption,
        // balance == lifetime * issue.
        let issue = Bundle::new(100, 10, 500);
        let lifetime: Tick = 7;
        let mut q = PersonQuota::default();
        for t in 0..lifetime {
            q.expire_at(t);
            q.issue(issue, t + lifetime);
        }
        let max_balance = issue.saturating_mul(lifetime);
        let bal = q.balance();
        assert!(
            bal.le(max_balance),
            "Invariant Q violated: {:?} > {:?}",
            bal,
            max_balance
        );
    }
}
