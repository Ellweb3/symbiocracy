//! Serde-serialisable event log entries.
//!
//! Each `Event` is emitted during [`crate::step`] and can be written to a
//! JSONL trace file via `--trace`.

use crate::{AgentId, AiId, Bundle, SlotId, Tick};
use serde::{Deserialize, Serialize};

/// A single observable occurrence produced during a simulation step.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Event {
    /// A new quota tranche was issued to an agent.
    Issued {
        agent: AgentId,
        amount: Bundle,
        tranche_expires_at: Tick,
    },
    /// A quota tranche expired and was removed.
    Expired {
        agent: AgentId,
        amount: Bundle,
        tranche_expires_at: Tick,
    },
    /// An agent consumed some quota.
    Consumed { agent: AgentId, amount: Bundle },
    /// An agent applied for a scarce slot.
    SlotApplied { agent: AgentId, slot: SlotId },
    /// A weighted lottery granted a slot to an agent.
    SlotGranted {
        agent: AgentId,
        slot: SlotId,
        term_until: Tick,
        wait_ticks: Tick,
    },
    /// A slot's term ended and it returned to the lottery pool.
    SlotReturned {
        previous_holder: AgentId,
        slot: SlotId,
    },
    /// An AI mandate was renewed.
    MandateRenewed { ai: AiId, expires_at: Tick },
    /// An AI mandate was not renewed and lapsed.
    MandateExpired { ai: AiId },
    /// A barter attempt was rejected (§6 BarterAttempt shock).
    BarterRejected { agent: AgentId },
    /// An EnergyShortfall shock is active this tick.
    EnergyShortfallActive { tick: Tick, factor: f64 },
}
