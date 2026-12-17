//! `symb-metrics` — simulation metrics.
//!
//! Re-exports `Summary` and helpers from `symb-core::metrics`.
//! Provides `collect_summary` to finalise a completed `World`.

pub use symb_core::Bundle;
pub use symb_core::metrics::{Summary, gini, max_balance_ratio_now};

use symb_core::World;

/// Build the final `Summary` from a completed `World`.
///
/// This should be called after the last tick.  It finalises `slot_max_wait`
/// for any applicants still waiting at simulation end.
pub fn collect_summary(world: &World) -> Summary {
    // Finalise slot_max_wait for remaining applicants.
    let mut slot_max_wait = world.slot_max_wait;
    let t_end = world.tick;
    for slot in &world.slots {
        for applicant in &slot.applicants {
            let wait = t_end.saturating_sub(applicant.waiting_since);
            if wait > slot_max_wait {
                slot_max_wait = wait;
            }
        }
    }

    // Gini coefficient over scalar consumption (sum of all three components).
    let gini_val = gini(&world.total_consumption_scalar);

    Summary {
        gini_consumption: gini_val,
        max_balance_ratio: world.max_balance_ratio,
        slot_max_wait,
        rejected_transfers: world.rejected_transfers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use symb_core::{SimParams, step};

    fn run_world(num_persons: usize, num_ticks: u64, seed: u64) -> World {
        let params = SimParams {
            issue: Bundle::new(100, 10, 500),
            lifetime: 7,
            num_slots: 2,
            slot_term: 20,
            wait_scale: 5.0,
            max_mandate_term: 24,
            slot_apply_prob: 0.3,
            consume_fraction_max: 0.5,
            num_persons,
            num_ticks,
        };
        let mut w = World::new(params, vec![], seed);
        for _ in 0..num_ticks {
            step(&mut w);
        }
        w
    }

    #[test]
    fn summary_max_balance_ratio_le_one() {
        let w = run_world(50, 60, 1);
        let s = collect_summary(&w);
        assert!(
            s.max_balance_ratio <= 1.0 + 1e-9,
            "max_balance_ratio={} > 1.0",
            s.max_balance_ratio
        );
    }

    #[test]
    fn summary_gini_in_range() {
        let w = run_world(50, 60, 2);
        let s = collect_summary(&w);
        assert!(s.gini_consumption >= 0.0);
        assert!(s.gini_consumption <= 1.0);
    }

    // Proptest: Gini is always in [0, 1] for any consumption distribution.
    proptest! {
        #[test]
        fn prop_gini_range(
            values in proptest::collection::vec(0.0_f64..1e9_f64, 1..50),
        ) {
            let g = gini(&values);
            prop_assert!(g >= 0.0, "gini < 0: {g}");
            prop_assert!(g <= 1.0 + 1e-9, "gini > 1: {g}");
        }
    }

    #[test]
    fn collect_summary_serialises_to_json() {
        let w = run_world(10, 20, 3);
        let s = collect_summary(&w);
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("gini_consumption"));
        assert!(json.contains("max_balance_ratio"));
    }
}
