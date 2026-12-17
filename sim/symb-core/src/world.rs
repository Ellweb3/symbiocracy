//! `World` — the complete simulation state.
//!
//! All mutable state lives here; [`crate::step`] advances it by one tick.

use crate::agents::PersonState;
use crate::chaos::Shock;
use crate::ids::AgentId;
use crate::lottery::ScarceSlot;
use crate::mandate::Mandate;
use crate::{Bundle, Event, SimParams, Tick};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// Timed event: an `Event` annotated with the tick it was emitted.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TimedEvent {
    pub tick: Tick,
    pub event: Event,
}

/// Complete simulation state.
pub struct World {
    pub tick: Tick,
    pub params: SimParams,
    pub shocks: Vec<Shock>,

    // Agents
    pub persons: Vec<PersonState>,

    // Scarce goods
    pub slots: Vec<ScarceSlot>,

    // Governance
    pub mandates: Vec<Mandate>,

    // Randomness — seeded, deterministic
    pub rng: ChaCha8Rng,

    // Event log (emitted this run, in order)
    pub events: Vec<TimedEvent>,

    // Metric accumulators
    /// Cumulative consumption per person (sum of all three components for Gini).
    pub total_consumption_scalar: Vec<f64>,
    /// Total barter attempts rejected.
    pub rejected_transfers: u64,
    /// Running max of balance / (lifetime * issue).
    pub max_balance_ratio: f64,
    /// Maximum wait observed across all slot grants.
    pub slot_max_wait: u64,
}

impl World {
    /// Construct a fresh world for a given scenario and seed.
    pub fn new(params: SimParams, shocks: Vec<Shock>, seed: u64) -> Self {
        use crate::ids::SlotId;
        use crate::lottery::ScarceSlot;
        let persons: Vec<PersonState> = (0..params.num_persons)
            .map(|i| PersonState::new(AgentId(i as u64)))
            .collect();
        let slots: Vec<ScarceSlot> = (0..params.num_slots)
            .map(|i| ScarceSlot::new(SlotId(i as u64)))
            .collect();
        let n = persons.len();
        Self {
            tick: 0,
            params,
            shocks,
            persons,
            slots,
            mandates: Vec::new(),
            rng: ChaCha8Rng::seed_from_u64(seed),
            events: Vec::new(),
            total_consumption_scalar: vec![0.0; n],
            rejected_transfers: 0,
            max_balance_ratio: 0.0,
            slot_max_wait: 0,
        }
    }

    /// Emit an event into the log.
    #[inline]
    pub fn emit(&mut self, event: Event) {
        self.events.push(TimedEvent {
            tick: self.tick,
            event,
        });
    }

    /// Total balance for person `i`.
    pub fn balance(&self, i: usize) -> Bundle {
        self.persons[i].balance()
    }

    /// Upper bound for the balance invariant: `lifetime * issue`.
    pub fn max_bundle(&self) -> Bundle {
        self.params.issue.saturating_mul(self.params.lifetime)
    }
}
