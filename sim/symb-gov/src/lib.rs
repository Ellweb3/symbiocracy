//! `symb-gov` — AI mandates and governance chamber.
//!
//! Re-exports from `symb-core`; proptest for **Theorem S** (sunset).

pub use symb_core::chamber::{AlwaysApprove, Chamber, RandomApprove};
pub use symb_core::mandate::Mandate;
pub use symb_core::{AiId, Tick};

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // ── Theorem S: mandate inactive at t0 + max_term without renewal ─────
    //
    // A mandate renewed at tick t_renew ≤ t0 for `term ≤ max_term` ticks
    // has expires_at = t_renew + term ≤ t0 + max_term.
    // Therefore is_active(t0 + max_term) = t0+max_term < expires_at = FALSE.
    proptest! {
        #[test]
        fn prop_theorem_s(
            max_term in 1u64..30,
            t0       in 0u64..200,
            t_renew_offset in 0u64..200,
            term     in 1u64..30,
        ) {
            let term    = term.min(max_term);       // must respect max_term
            let t_renew = t0.saturating_sub(t_renew_offset); // ≤ t0
            // Create mandate via renewal
            let mut m = Mandate { ai: AiId(0), expires_at: 0 };
            assert!(m.renew(t_renew, term, max_term, true));
            // expires_at = t_renew + term ≤ t0 + max_term
            // → inactive at t0 + max_term
            prop_assert!(
                !m.is_active(t0 + max_term),
                "expires_at={} still active at t0+max_term={}",
                m.expires_at, t0 + max_term
            );
        }
    }

    // ── renew: term bounds enforced ──────────────────────────────────────
    proptest! {
        #[test]
        fn prop_renew_term_bounds(
            max_term in 1u64..30,
            term     in 0u64..50,
            tick     in 0u64..100,
        ) {
            let mut m = Mandate { ai: AiId(0), expires_at: 0 };
            let ok = m.renew(tick, term, max_term, true);
            if term == 0 || term > max_term {
                prop_assert!(!ok);
            } else {
                prop_assert!(ok);
                prop_assert_eq!(m.expires_at, tick + term);
            }
        }
    }

    // ── AlwaysApprove / RandomApprove smoke tests ────────────────────────
    #[test]
    fn always_approve_works() {
        let mut ch = AlwaysApprove;
        let mut m = Mandate {
            ai: AiId(1),
            expires_at: 0,
        };
        assert!(m.renew(0, 10, 24, ch.approve(0, 10)));
        assert_eq!(m.expires_at, 10);
    }
}
