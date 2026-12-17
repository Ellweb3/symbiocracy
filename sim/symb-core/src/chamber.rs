//! Governance chamber trait and M0 placeholder implementations.
//!
//! The real sortition chamber (many-hands, adversarial AIs, Lean-checked)
//! comes in **M2**.  Here we provide two trivial stubs so that mandate
//! renewal code can be tested end-to-end.

use crate::Tick;
use rand::Rng;

/// A governance body that approves or rejects mandate renewals.
///
/// M2 will implement a full sortition chamber with JSONL traces.
pub trait Chamber {
    /// Return `true` iff a renewal of `term` ticks at tick `t` is approved.
    fn approve(&mut self, t: Tick, term: Tick) -> bool;
}

/// Always approves every renewal — useful as a baseline.
pub struct AlwaysApprove;

impl Chamber for AlwaysApprove {
    fn approve(&mut self, _t: Tick, _term: Tick) -> bool {
        true
    }
}

/// Approves each renewal independently with probability `p`.
pub struct RandomApprove<R: Rng> {
    pub p: f64,
    pub rng: R,
}

impl<R: Rng> Chamber for RandomApprove<R> {
    fn approve(&mut self, _t: Tick, _term: Tick) -> bool {
        self.rng.r#gen::<f64>() < self.p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn always_approve_always_returns_true() {
        let mut ch = AlwaysApprove;
        for t in 0..100 {
            assert!(ch.approve(t, 1));
        }
    }

    #[test]
    fn random_approve_zero_always_rejects() {
        let mut ch = RandomApprove {
            p: 0.0,
            rng: ChaCha8Rng::seed_from_u64(0),
        };
        for t in 0..100 {
            assert!(!ch.approve(t, 1));
        }
    }

    #[test]
    fn random_approve_one_always_accepts() {
        let mut ch = RandomApprove {
            p: 1.0,
            rng: ChaCha8Rng::seed_from_u64(0),
        };
        for t in 0..100 {
            assert!(ch.approve(t, 1));
        }
    }
}
