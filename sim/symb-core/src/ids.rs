//! Strongly-typed identifiers used throughout the simulator.

use serde::{Deserialize, Serialize};

/// Identifies a simulated person / agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AgentId(pub u64);

/// Identifies an AI system that holds a mandate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AiId(pub u64);

/// Identifies a scarce slot (indivisible positional good).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SlotId(pub u64);
