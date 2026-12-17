//! Scarce-slot weighted lottery with rotation and term limits.
//!
//! Implements **§5 Scarce slots** from `docs/core-model.md`.
//! Weight formula: `1 + waiting_ticks / wait_scale`.

use crate::{AgentId, SlotId, Tick};
use rand::Rng;
use rand::distributions::{Distribution, WeightedIndex};
use serde::{Deserialize, Serialize};

/// One person waiting in the queue for a slot.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Applicant {
    pub agent: AgentId,
    /// Tick when the agent first joined this queue.
    pub waiting_since: Tick,
}

/// An indivisible positional good allocated as a time-limited use-right.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScarceSlot {
    pub id: SlotId,
    /// Current holder `(agent, term_until_tick)`, or `None` if free.
    pub holder: Option<(AgentId, Tick)>,
    /// Agents currently in the lottery queue.
    pub applicants: Vec<Applicant>,
}

impl ScarceSlot {
    pub fn new(id: SlotId) -> Self {
        Self {
            id,
            holder: None,
            applicants: Vec::new(),
        }
    }

    /// Whether `agent` is already queued.
    pub fn has_applicant(&self, agent: AgentId) -> bool {
        self.applicants.iter().any(|a| a.agent == agent)
    }

    /// Whether `agent` is the current holder.
    pub fn is_holder(&self, agent: AgentId) -> bool {
        self.holder.map(|(h, _)| h) == Some(agent)
    }

    /// Add agent to the queue if not already in it.
    pub fn enqueue(&mut self, agent: AgentId, tick: Tick) {
        if !self.has_applicant(agent) && !self.is_holder(agent) {
            self.applicants.push(Applicant {
                agent,
                waiting_since: tick,
            });
        }
    }

    /// Run the weighted lottery; returns `(agent, term_until, wait_ticks)` or `None`.
    ///
    /// Returns `None` if the slot already has a holder, or if there are no applicants.
    /// Weight = `1 + waiting_ticks / wait_scale`.
    pub fn run_lottery(
        &mut self,
        tick: Tick,
        slot_term: Tick,
        wait_scale: f64,
        rng: &mut impl Rng,
    ) -> Option<(AgentId, Tick, Tick)> {
        // Returns (agent, term_until, wait_ticks)
        if self.holder.is_some() || self.applicants.is_empty() {
            return None;
        }
        let weights: Vec<f64> = self
            .applicants
            .iter()
            .map(|a| {
                let waiting = tick.saturating_sub(a.waiting_since) as f64;
                1.0 + waiting / wait_scale.max(1.0)
            })
            .collect();

        let dist = WeightedIndex::new(&weights).ok()?;
        let idx = dist.sample(rng);
        let winner = self.applicants.remove(idx);
        let wait_ticks = tick.saturating_sub(winner.waiting_since);
        let term_until = tick + slot_term;
        self.holder = Some((winner.agent, term_until));
        Some((winner.agent, term_until, wait_ticks))
    }

    /// Return the slot: evict the current holder (if term ended) and re-enqueue them.
    ///
    /// Returns the evicted agent if eviction happened.
    pub fn try_evict(&mut self, tick: Tick) -> Option<AgentId> {
        if let Some((holder, _term_until)) = self.holder.filter(|&(_, tu)| tick >= tu) {
            self.holder = None;
            // Previous holder re-enters with waiting_since = tick (wait = 0).
            self.applicants.push(Applicant {
                agent: holder,
                waiting_since: tick,
            });
            return Some(holder);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn lottery_grants_slot() {
        let mut slot = ScarceSlot::new(SlotId(0));
        slot.enqueue(AgentId(0), 0);
        slot.enqueue(AgentId(1), 0);
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let result = slot.run_lottery(0, 10, 5.0, &mut rng);
        assert!(result.is_some());
        assert!(slot.holder.is_some());
        // Winner removed from applicants
        assert_eq!(slot.applicants.len(), 1);
    }

    #[test]
    fn eviction_re_enqueues_holder() {
        let mut slot = ScarceSlot::new(SlotId(0));
        slot.holder = Some((AgentId(0), 5));
        let evicted = slot.try_evict(5);
        assert_eq!(evicted, Some(AgentId(0)));
        assert!(slot.holder.is_none());
        assert!(slot.has_applicant(AgentId(0)));
    }

    #[test]
    fn no_duplicate_applicants() {
        let mut slot = ScarceSlot::new(SlotId(0));
        slot.enqueue(AgentId(0), 0);
        slot.enqueue(AgentId(0), 1);
        assert_eq!(slot.applicants.len(), 1);
    }
}
