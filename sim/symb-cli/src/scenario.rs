//! Scenario file parsing (TOML → `SimParams` + shocks + expectations).

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::Path;
use symb_core::chaos::Shock;
use symb_core::{Bundle, SimParams, Tick};

/// Raw TOML layout for a scenario file.
#[derive(Deserialize)]
struct ScenarioFile {
    sim: SimSection,
    #[serde(default)]
    shocks: Vec<ShockConfig>,
    #[serde(default)]
    expect: ExpectConfig,
}

#[derive(Deserialize)]
struct SimSection {
    num_persons: usize,
    num_ticks: Tick,
    issue_energy: u64,
    issue_compute: u64,
    issue_land: u64,
    lifetime: Tick,
    num_slots: usize,
    slot_term: Tick,
    wait_scale: f64,
    max_mandate_term: Tick,
    #[serde(default = "default_slot_apply_prob")]
    slot_apply_prob: f64,
    #[serde(default = "default_consume_fraction_max")]
    consume_fraction_max: f64,
}

fn default_slot_apply_prob() -> f64 {
    0.1
}
fn default_consume_fraction_max() -> f64 {
    0.8
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum ShockConfig {
    EnergyShortfall {
        from_tick: Tick,
        to_tick: Tick,
        factor: f64,
    },
    BarterAttempt {
        rate: f64,
    },
}

impl From<ShockConfig> for Shock {
    fn from(c: ShockConfig) -> Self {
        match c {
            ShockConfig::EnergyShortfall {
                from_tick,
                to_tick,
                factor,
            } => Shock::EnergyShortfall {
                from_tick,
                to_tick,
                factor,
            },
            ShockConfig::BarterAttempt { rate } => Shock::BarterAttempt { rate },
        }
    }
}

/// Threshold expectations for `symb check`.
#[derive(Deserialize, Default, Clone)]
pub struct ExpectConfig {
    pub max_balance_ratio_le: Option<f64>,
    pub rejected_transfers_ge: Option<u64>,
    pub gini_consumption_le: Option<f64>,
    pub slot_max_wait_le: Option<u64>,
}

/// A fully parsed scenario ready to run.
pub struct Scenario {
    pub params: SimParams,
    pub shocks: Vec<Shock>,
    pub expect: ExpectConfig,
    pub name: String,
}

/// Load and validate a scenario from a TOML file.
pub fn load(path: &Path) -> Result<Scenario> {
    let raw =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let file: ScenarioFile =
        toml::from_str(&raw).with_context(|| format!("parsing {}", path.display()))?;

    if file.sim.lifetime == 0 {
        bail!("lifetime must be ≥ 1");
    }
    if file.sim.max_mandate_term == 0 {
        bail!("max_mandate_term must be ≥ 1");
    }

    let params = SimParams {
        issue: Bundle::new(
            file.sim.issue_energy,
            file.sim.issue_compute,
            file.sim.issue_land,
        ),
        lifetime: file.sim.lifetime,
        num_slots: file.sim.num_slots,
        slot_term: file.sim.slot_term,
        wait_scale: file.sim.wait_scale,
        max_mandate_term: file.sim.max_mandate_term,
        slot_apply_prob: file.sim.slot_apply_prob,
        consume_fraction_max: file.sim.consume_fraction_max,
        num_persons: file.sim.num_persons,
        num_ticks: file.sim.num_ticks,
    };
    let shocks: Vec<Shock> = file.shocks.into_iter().map(Shock::from).collect();
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();

    Ok(Scenario {
        params,
        shocks,
        expect: file.expect,
        name,
    })
}
