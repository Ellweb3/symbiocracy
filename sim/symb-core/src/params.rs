//! Simulation parameters: immutable after construction.

use crate::{Bundle, Tick};
use serde::{Deserialize, Serialize};

/// All tunable knobs for a single simulation run.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SimParams {
    // ----- §3 Personal quotas -----
    /// Equal issuance per person per tick.
    pub issue: Bundle,
    /// How many ticks a tranche stays valid (≥ 1).
    pub lifetime: Tick,

    // ----- §5 Scarce slots -----
    /// Total number of scarce slots in the economy.
    pub num_slots: usize,
    /// Fixed term length in ticks for each use-right.
    pub slot_term: Tick,
    /// Denominator for the lottery weight formula: `1 + waiting / wait_scale`.
    pub wait_scale: f64,

    // ----- §4 AI mandates -----
    /// Maximum ticks a single mandate renewal may grant.
    pub max_mandate_term: Tick,

    // ----- Agent behaviour -----
    /// Probability that an agent applies for a slot each tick.
    pub slot_apply_prob: f64,
    /// Maximum fraction of current balance an agent may consume each tick.
    pub consume_fraction_max: f64,

    // ----- Run shape -----
    pub num_persons: usize,
    pub num_ticks: Tick,
}
