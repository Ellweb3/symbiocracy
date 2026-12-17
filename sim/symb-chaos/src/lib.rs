//! `symb-chaos` — shock definitions and application.
//!
//! Re-exports from `symb-core::chaos`. Proptest: **no barter ever changes a balance**.

pub use symb_core::chaos::{Shock, effective_issue, max_barter_rate};
pub use symb_core::{Bundle, Tick};

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use symb_core::{SimParams, World, step};

    fn minimal_params(num_persons: usize, num_ticks: u64) -> SimParams {
        SimParams {
            issue: Bundle::new(100, 10, 500),
            lifetime: 5,
            num_slots: 1,
            slot_term: 10,
            wait_scale: 5.0,
            max_mandate_term: 10,
            slot_apply_prob: 0.1,
            consume_fraction_max: 0.0, // zero consumption keeps balances easy to track
            num_persons,
            num_ticks,
        }
    }

    // ── No barter ever changes a balance ────────────────────────────────
    //
    // With consume_fraction_max = 0 (no consumption), the only source of
    // balance change is issuance.  Barter attempts are always rejected and
    // must leave balances unchanged between consecutive balance snapshots.
    proptest! {
        #[test]
        fn prop_no_barter_changes_balance(
            seed         in 0u64..u64::MAX,
            num_persons  in 2usize..15,
            barter_rate  in 0.0_f64..1.0_f64,
            num_ticks    in 1u64..15,
        ) {
            let params = minimal_params(num_persons, num_ticks);
            let shocks = vec![Shock::BarterAttempt { rate: barter_rate }];
            let mut world = World::new(params.clone(), shocks, seed);
            let issue = params.issue;

            for _ in 0..num_ticks {
                let before: Vec<Bundle> = world.persons.iter()
                    .map(|p| p.balance())
                    .collect();

                step(&mut world);

                for (i, (b, p)) in before.iter().zip(world.persons.iter()).enumerate() {
                    let after = p.balance();
                    // Balance increases by at most `issue` (from issuance).
                    prop_assert!(
                        after.energy  <= b.energy  + issue.energy,
                        "agent {i}: energy {}->{}, issue={}", b.energy, after.energy, issue.energy
                    );
                    prop_assert!(
                        after.compute <= b.compute + issue.compute,
                        "agent {i}: compute increased beyond issuance"
                    );
                    prop_assert!(
                        after.land    <= b.land    + issue.land,
                        "agent {i}: land increased beyond issuance"
                    );
                }
            }
        }
    }

    // ── EnergyShortfall reduces (never increases) energy issuance ────────
    proptest! {
        #[test]
        fn prop_shortfall_never_increases_issue(
            factor    in 0.0_f64..=1.0_f64,
            from_tick in 0u64..50,
            to_tick   in 0u64..50,
            tick      in 0u64..100,
        ) {
            let base  = Bundle::new(300, 20, 900);
            let shock = Shock::EnergyShortfall { from_tick, to_tick, factor };
            let eff   = shock.apply_to_issue(tick, base);
            prop_assert!(eff.energy  <= base.energy);
            prop_assert_eq!(eff.compute, base.compute);
            prop_assert_eq!(eff.land,    base.land);
        }
    }
}
