//! AI mandate with sunset clause.
//!
//! Implements **§4 AI mandates** from `docs/core-model.md`.
//! **Theorem S**: without renewal in `[t₀, t₀+max_term]`, mandate inactive at `t₀+max_term`.

use crate::{AiId, Tick};
use serde::{Deserialize, Serialize};

/// An AI system's authorisation to exercise public authority.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mandate {
    pub ai: AiId,
    /// Tick at which the mandate lapses (exclusive upper bound).
    pub expires_at: Tick,
}

impl Mandate {
    /// §4 Rule 1: active iff `t < expires_at`.
    #[inline]
    pub fn is_active(&self, t: Tick) -> bool {
        t < self.expires_at
    }

    /// §4 Rule 2: renew with `term` ticks.
    ///
    /// Accepts iff `1 ≤ term ≤ max_term` **and** `approved` is `true`.
    /// Sets `expires_at := t + term` on acceptance.
    ///
    /// Returns `true` on success.
    pub fn renew(&mut self, t: Tick, term: Tick, max_term: Tick, approved: bool) -> bool {
        if term == 0 || term > max_term || !approved {
            return false;
        }
        self.expires_at = t + term;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inactive_after_expiry() {
        let m = Mandate {
            ai: AiId(0),
            expires_at: 10,
        };
        assert!(m.is_active(9));
        assert!(!m.is_active(10));
        assert!(!m.is_active(11));
    }

    #[test]
    fn renew_extends_mandate() {
        let mut m = Mandate {
            ai: AiId(0),
            expires_at: 5,
        };
        assert!(m.renew(10, 12, 24, true));
        assert_eq!(m.expires_at, 22);
    }

    #[test]
    fn renew_rejects_zero_term() {
        let mut m = Mandate {
            ai: AiId(0),
            expires_at: 5,
        };
        assert!(!m.renew(10, 0, 24, true));
    }

    #[test]
    fn renew_rejects_over_max_term() {
        let mut m = Mandate {
            ai: AiId(0),
            expires_at: 5,
        };
        assert!(!m.renew(10, 25, 24, true));
        assert_eq!(m.expires_at, 5); // unchanged
    }

    #[test]
    fn renew_rejects_unapproved() {
        let mut m = Mandate {
            ai: AiId(0),
            expires_at: 100,
        };
        assert!(!m.renew(10, 12, 24, false));
        assert_eq!(m.expires_at, 100);
    }

    #[test]
    fn theorem_s_holds() {
        // Mandate renewed at tick 0 for max_term ticks → expires at max_term.
        // No further renewal → inactive at max_term.
        let max_term = 24u64;
        let mut m = Mandate {
            ai: AiId(0),
            expires_at: 0,
        };
        assert!(m.renew(0, max_term, max_term, true));
        assert!(!m.is_active(max_term));
    }
}
