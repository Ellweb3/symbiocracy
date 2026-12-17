//! Deterministic `step` function — advances the world by one tick.
//!
//! Order per tick:
//!   1. Expire stale tranches (§3 Rule 2).
//!   2. Issue new tranche to every person (§3 Rule 1, modified by shocks §6).
//!   3. Update running `max_balance_ratio` metric (§7).
//!   4. Agent actions: consume + slot apply + barter attempt (§3 Rule 3, §5, §6).
//!   5. Return expired slot terms (§5 rotation).
//!   6. Run weighted lottery for vacant slots (§5).

use crate::chaos::{effective_issue, max_barter_rate};
use crate::events::Event;
use crate::metrics::max_balance_ratio_now;
use crate::world::World;
use rand::Rng;

/// Advance the simulation by exactly one tick.
pub fn step(w: &mut World) {
    let t = w.tick;

    // ── 1. Expire stale tranches ──────────────────────────────────────────
    for i in 0..w.persons.len() {
        let expired = w.persons[i].expire_at(t);
        for tr in expired {
            w.emit(Event::Expired {
                agent: w.persons[i].id,
                amount: tr.amount,
                tranche_expires_at: tr.expires_at,
            });
        }
    }

    // ── 2. Issue new tranche (adjusted for shocks) ────────────────────────
    let effective = effective_issue(&w.shocks, t, w.params.issue);

    // Log energy-shortfall event when energy issuance is reduced.
    let base_energy = w.params.issue.energy;
    if base_energy > 0 && effective.energy < base_energy {
        let factor = effective.energy as f64 / base_energy as f64;
        w.emit(Event::EnergyShortfallActive { tick: t, factor });
    }

    if !effective.is_zero() {
        let expires_at = t + w.params.lifetime;
        for i in 0..w.persons.len() {
            w.persons[i].issue(effective, expires_at);
            w.emit(Event::Issued {
                agent: w.persons[i].id,
                amount: effective,
                tranche_expires_at: expires_at,
            });
        }
    }

    // ── 3. Update max_balance_ratio metric ───────────────────────────────
    {
        let balances: Vec<_> = w.persons.iter().map(|p| p.balance()).collect();
        let max_b = w.max_bundle();
        let ratio = max_balance_ratio_now(&balances, max_b);
        if ratio > w.max_balance_ratio {
            w.max_balance_ratio = ratio;
        }
    }

    // ── 4. Agent actions (consume, slot-apply, barter) ────────────────────
    let barter_rate = max_barter_rate(&w.shocks, t);
    let consume_max = w.params.consume_fraction_max;
    let slot_prob = w.params.slot_apply_prob;
    let n = w.persons.len();

    for i in 0..n {
        // 4a. Consume a seeded-random fraction of balance.
        let fraction = if consume_max > 0.0 {
            w.rng.gen_range(0.0_f64..=consume_max)
        } else {
            0.0
        };
        let amount = w.persons[i].consume_amount(fraction);
        if !amount.is_zero() && w.persons[i].consume(amount).is_ok() {
            let scalar = amount.energy as f64 + amount.compute as f64 + amount.land as f64;
            w.total_consumption_scalar[i] += scalar;
            w.emit(Event::Consumed {
                agent: w.persons[i].id,
                amount,
            });
        }

        // 4b. Slot application.
        if slot_prob > 0.0 && w.rng.r#gen::<f64>() < slot_prob {
            let agent_id = w.persons[i].id;
            if let Some(slot_idx) = w
                .slots
                .iter()
                .position(|s| !s.has_applicant(agent_id) && !s.is_holder(agent_id))
            {
                w.slots[slot_idx].enqueue(agent_id, t);
                let slot_id = w.slots[slot_idx].id;
                w.emit(Event::SlotApplied {
                    agent: agent_id,
                    slot: slot_id,
                });
            }
        }

        // 4c. Barter attempt — always rejected and logged (§6 BarterAttempt).
        if barter_rate > 0.0 && w.rng.r#gen::<f64>() < barter_rate {
            let agent_id = w.persons[i].id;
            w.rejected_transfers += 1;
            w.emit(Event::BarterRejected { agent: agent_id });
        }
    }

    // ── 5. Return expired slot terms (rotation) ──────────────────────────
    for slot_idx in 0..w.slots.len() {
        if let Some(evicted) = w.slots[slot_idx].try_evict(t) {
            let slot_id = w.slots[slot_idx].id;
            w.emit(Event::SlotReturned {
                previous_holder: evicted,
                slot: slot_id,
            });
        }
    }

    // ── 6. Weighted lottery for vacant slots ─────────────────────────────
    // `run_lottery` is a no-op when the slot has a holder or no applicants.
    let slot_term = w.params.slot_term;
    let wait_scale = w.params.wait_scale;
    for slot_idx in 0..w.slots.len() {
        if let Some((winner, term_until, wait_ticks)) =
            w.slots[slot_idx].run_lottery(t, slot_term, wait_scale, &mut w.rng)
        {
            if wait_ticks > w.slot_max_wait {
                w.slot_max_wait = wait_ticks;
            }
            let slot_id = w.slots[slot_idx].id;
            w.emit(Event::SlotGranted {
                agent: winner,
                slot: slot_id,
                term_until,
                wait_ticks,
            });
        }
    }

    w.tick += 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bundle, SimParams, World};

    fn baseline_params() -> SimParams {
        SimParams {
            issue: Bundle::new(100, 10, 500),
            lifetime: 7,
            num_slots: 2,
            slot_term: 10,
            wait_scale: 5.0,
            max_mandate_term: 24,
            slot_apply_prob: 0.5,
            consume_fraction_max: 0.5,
            num_persons: 10,
            num_ticks: 20,
        }
    }

    #[test]
    fn step_increases_tick() {
        let mut w = World::new(baseline_params(), vec![], 0);
        assert_eq!(w.tick, 0);
        step(&mut w);
        assert_eq!(w.tick, 1);
    }

    #[test]
    fn invariant_q_never_violated() {
        let mut w = World::new(baseline_params(), vec![], 42);
        let max_b = w.max_bundle();
        for _ in 0..30 {
            step(&mut w);
            for p in &w.persons {
                let bal = p.balance();
                assert!(
                    bal.le(max_b),
                    "Invariant Q violated: balance={bal:?} max={max_b:?}"
                );
            }
        }
    }

    #[test]
    fn no_barter_increases_balance() {
        use crate::chaos::Shock;
        let mut params = baseline_params();
        params.consume_fraction_max = 0.0; // zero consumption keeps balances easy to track
        let shocks = vec![Shock::BarterAttempt { rate: 1.0 }];
        let mut w = World::new(params, shocks, 0);
        for _ in 0..10 {
            let before: Vec<_> = w.persons.iter().map(|p| p.balance()).collect();
            step(&mut w);
            for (i, (b, p)) in before.iter().zip(w.persons.iter()).enumerate() {
                let after = p.balance();
                let issue = w.params.issue;
                assert!(
                    after.energy <= b.energy + issue.energy,
                    "person {i} energy increased beyond issuance"
                );
                assert!(
                    after.compute <= b.compute + issue.compute,
                    "person {i} compute increased beyond issuance"
                );
                assert!(
                    after.land <= b.land + issue.land,
                    "person {i} land increased beyond issuance"
                );
            }
        }
    }

    #[test]
    fn determinism_same_seed() {
        let p = baseline_params();
        let mut w1 = World::new(p.clone(), vec![], 7);
        let mut w2 = World::new(p.clone(), vec![], 7);
        for _ in 0..20 {
            step(&mut w1);
            step(&mut w2);
        }
        for (a, b) in w1.persons.iter().zip(w2.persons.iter()) {
            assert_eq!(a.balance(), b.balance());
        }
        assert_eq!(w1.rejected_transfers, w2.rejected_transfers);
        assert_eq!(w1.slot_max_wait, w2.slot_max_wait);
    }

    #[test]
    fn events_emitted_per_tick() {
        let mut w = World::new(baseline_params(), vec![], 0);
        step(&mut w);
        // At minimum: each person gets an Issued event.
        let issued_count = w
            .events
            .iter()
            .filter(|te| matches!(te.event, crate::events::Event::Issued { .. }))
            .count();
        assert_eq!(issued_count, w.params.num_persons);
    }
}
