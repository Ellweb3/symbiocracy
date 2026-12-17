//! `symb-agents` — person state and per-tick behaviour.
//!
//! Re-exports from `symb-core::agents`; unit tests for behaviour helpers.

pub use symb_core::agents::PersonState;
pub use symb_core::{AgentId, Bundle};

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // ── consume_amount never exceeds balance ─────────────────────────────
    proptest! {
        #[test]
        fn prop_consume_amount_le_balance(
            energy  in 0u64..10000u64,
            compute in 0u64..1000u64,
            land    in 0u64..50000u64,
            fraction in 0.0_f64..1.0_f64,
        ) {
            let mut p = PersonState::new(AgentId(0));
            p.issue(Bundle::new(energy, compute, land), 999);
            let bal = p.balance();
            let amt = p.consume_amount(fraction);
            prop_assert!(amt.le(bal),
                "consume_amount {:?} exceeds balance {:?}", amt, bal);
        }
    }

    // ── consume then balance decreases correctly ─────────────────────────
    #[test]
    fn balance_decreases_after_consume() {
        let mut p = PersonState::new(AgentId(0));
        p.issue(Bundle::new(200, 20, 1000), 100);
        let before = p.balance();
        let take = Bundle::new(50, 5, 250);
        p.consume(take).unwrap();
        let after = p.balance();
        assert_eq!(after.energy, before.energy - 50);
        assert_eq!(after.compute, before.compute - 5);
        assert_eq!(after.land, before.land - 250);
    }

    // ── expire removes all stale tranches ────────────────────────────────
    #[test]
    fn expire_clears_old_tranches() {
        let mut p = PersonState::new(AgentId(0));
        p.issue(Bundle::new(100, 10, 500), 3); // expires at 3
        p.issue(Bundle::new(100, 10, 500), 10); // expires at 10
        let expired = p.expire_at(3);
        assert_eq!(expired.len(), 1);
        assert_eq!(p.balance(), Bundle::new(100, 10, 500));
    }
}
