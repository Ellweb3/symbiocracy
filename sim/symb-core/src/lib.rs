//! `symb-core` — core types, world state, and deterministic `step`.
//!
//! All concepts map 1-to-1 to sections 1–7 of `docs/core-model.md`.
//! Sections are referenced in each module's doc comment.

pub mod agents;
pub mod bundle;
pub mod chamber;
pub mod chaos;
pub mod events;
pub mod ids;
pub mod lottery;
pub mod mandate;
pub mod metrics;
pub mod params;
pub mod quota;
pub mod sortition;
pub mod step;
pub mod tick;
pub mod world;

// Convenience re-exports for downstream crates.
pub use bundle::Bundle;
pub use events::Event;
pub use ids::{AgentId, AiId, SlotId};
pub use params::SimParams;
pub use step::step;
pub use tick::Tick;
pub use world::World;
