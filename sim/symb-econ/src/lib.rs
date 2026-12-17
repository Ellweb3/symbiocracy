//! `symb-econ` — quota tranches and scarce-slot lottery.
//!
//! All implementation lives in `symb-core`; this crate re-exports the
//! domain-facing APIs and adds domain-specific proptest suites.

pub use symb_core::lottery::{Applicant, ScarceSlot};
pub use symb_core::quota::{PersonQuota, Tranche};
pub use symb_core::{Bundle, Tick};

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;
    use symb_core::ids::SlotId;

    // ── Invariant Q ──────────────────────────────────────────────────────
    // For random params and consume sequences,
    // balance ≤ lifetime · issue (component-wise) always.
    proptest! {
        #[test]
        fn prop_invariant_q(
            lifetime  in 1u64..10,
            energy    in 1u64..1000u64,
            compute   in 1u64..100u64,
            land      in 1u64..10000u64,
            fractions in proptest::collection::vec(0.0_f64..1.0_f64, 1..40),
            num_ticks in 1u64..25,
        ) {
            let issue = Bundle::new(energy, compute, land);
            let max_balance = issue.saturating_mul(lifetime);
            let mut quota = PersonQuota::default();

            for tick in 0..num_ticks {
                quota.expire_at(tick);
                quota.issue(issue, tick + lifetime);
                let bal = quota.balance();
                // Consume a fraction from the cycling sequence
                let idx = (tick as usize) % fractions.len();
                let f   = fractions[idx];
                let consume_amount = bal.scale_f64(f);
                let _ = quota.consume(consume_amount);

                // ── Invariant Q ──────────────────────────────────────────
                let bal = quota.balance();
                prop_assert!(
                    bal.energy  <= max_balance.energy,
                    "energy violated: {} > {}", bal.energy, max_balance.energy
                );
                prop_assert!(
                    bal.compute <= max_balance.compute,
                    "compute violated: {} > {}", bal.compute, max_balance.compute
                );
                prop_assert!(
                    bal.land    <= max_balance.land,
                    "land violated: {} > {}", bal.land, max_balance.land
                );
            }
        }
    }

    // ── Lottery: holder never exceeds term ──────────────────────────────
    proptest! {
        #[test]
        fn prop_lottery_term_limit(
            seed      in 0u64..u64::MAX,
            slot_term in 1u64..30,
            num_ticks in 1u64..60,
            num_agents in 2usize..10,
        ) {
            let mut slot = ScarceSlot::new(SlotId(0));
            let wait_scale = 5.0_f64;
            let mut rng    = ChaCha8Rng::seed_from_u64(seed);

            use symb_core::ids::AgentId;
            // All agents enqueue at tick 0
            for i in 0..num_agents {
                slot.enqueue(AgentId(i as u64), 0);
            }

            for tick in 0..num_ticks {
                // Evict if term expired
                slot.try_evict(tick);

                // Run lottery if free
                if slot.holder.is_none() {
                    slot.run_lottery(tick, slot_term, wait_scale, &mut rng);
                }

                // Invariant: if there is a holder, term_until ≤ tick + slot_term
                if let Some((_holder, term_until)) = slot.holder {
                    // The holder was granted at some tick t_grant ≤ tick,
                    // and term_until = t_grant + slot_term ≤ tick + slot_term.
                    prop_assert!(
                        term_until <= tick + slot_term,
                        "holder term_until={term_until} > tick+slot_term={}",
                        tick + slot_term
                    );
                    // Also: slot has not expired (tick < term_until)
                    prop_assert!(
                        tick < term_until,
                        "holder should have been evicted: tick={tick} term_until={term_until}"
                    );
                }
            }
        }
    }

    // ── FIFO consumption: earliest tranche energy depleted first ─────────
    #[test]
    fn fifo_consumes_earliest_first() {
        let mut q = PersonQuota::default();
        q.issue(Bundle::new(50, 5, 200), 5); // expires at 5
        q.issue(Bundle::new(100, 10, 500), 10); // expires at 10

        // Consume exactly 50 energy — depletes energy in tranche 1 (expires 5).
        // Tranche 1 still has compute=5 and land=200, so it is NOT removed.
        q.consume(Bundle::new(50, 0, 0)).unwrap();
        assert_eq!(q.tranches.len(), 2);
        assert_eq!(q.tranches[0].expires_at, 5);
        assert_eq!(q.tranches[0].amount.energy, 0);

        // After exhausting tranche 1 fully, it is removed.
        q.consume(Bundle::new(0, 5, 200)).unwrap();
        assert_eq!(q.tranches.len(), 1);
        assert_eq!(q.tranches[0].expires_at, 10);
    }
}
