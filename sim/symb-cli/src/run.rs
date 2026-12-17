//! Implementation of `symb run`.

use crate::scenario::{Scenario, load};
use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::io::Write as IoWrite;
use std::path::Path;
use symb_core::{World, step};
use symb_metrics::{Summary, collect_summary};

/// Output for a single run.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SingleRunOutput {
    pub seed: u64,
    pub ticks: u64,
    #[serde(flatten)]
    pub summary: Summary,
}

/// Aggregate statistics across K runs.
#[derive(Serialize, Deserialize, Debug)]
pub struct AggregateOutput {
    pub runs: usize,
    pub seeds: Vec<u64>,
    pub gini_consumption: Stat,
    pub max_balance_ratio: Stat,
    pub slot_max_wait: Stat,
    pub rejected_transfers: Stat,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Stat {
    pub mean: f64,
    pub min: f64,
    pub max: f64,
}

impl Stat {
    fn from_values(vals: &[f64]) -> Self {
        let n = vals.len() as f64;
        let mean = vals.iter().sum::<f64>() / n;
        let min = vals.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        Stat { mean, min, max }
    }
}

/// Run the scenario once and return the summary.
pub fn run_once(scenario: &Scenario, seed: u64, trace: Option<&Path>) -> Result<SingleRunOutput> {
    let mut world = World::new(scenario.params.clone(), scenario.shocks.clone(), seed);
    for _ in 0..scenario.params.num_ticks {
        step(&mut world);
    }
    let summary = collect_summary(&world);

    // Write JSONL trace if requested.
    if let Some(trace_path) = trace {
        let mut file = std::fs::File::create(trace_path)
            .map_err(|e| anyhow::anyhow!("cannot create trace file: {e}"))?;
        for te in &world.events {
            let line = serde_json::to_string(te)?;
            writeln!(file, "{line}")?;
        }
    }

    Ok(SingleRunOutput {
        seed,
        ticks: scenario.params.num_ticks,
        summary,
    })
}

/// Run the scenario K times in parallel (rayon) across consecutive seeds
/// starting from `base_seed`, then aggregate.
pub fn run_many(scenario: &Scenario, base_seed: u64, k: usize) -> Result<AggregateOutput> {
    let seeds: Vec<u64> = (0..k as u64).map(|i| base_seed + i).collect();

    let results: Vec<Summary> = seeds
        .par_iter()
        .map(|&seed| {
            let mut world = World::new(scenario.params.clone(), scenario.shocks.clone(), seed);
            for _ in 0..scenario.params.num_ticks {
                step(&mut world);
            }
            collect_summary(&world)
        })
        .collect();

    let ginis: Vec<f64> = results.iter().map(|s| s.gini_consumption).collect();
    let ratios: Vec<f64> = results.iter().map(|s| s.max_balance_ratio).collect();
    let waits: Vec<f64> = results.iter().map(|s| s.slot_max_wait as f64).collect();
    let rejects: Vec<f64> = results
        .iter()
        .map(|s| s.rejected_transfers as f64)
        .collect();

    Ok(AggregateOutput {
        runs: k,
        seeds,
        gini_consumption: Stat::from_values(&ginis),
        max_balance_ratio: Stat::from_values(&ratios),
        slot_max_wait: Stat::from_values(&waits),
        rejected_transfers: Stat::from_values(&rejects),
    })
}

/// Entry point called from `main.rs`.
pub fn cmd_run(
    scenario_path: &Path,
    seed: u64,
    trace: Option<&Path>,
    runs: Option<usize>,
) -> Result<()> {
    let scenario = load(scenario_path)?;
    if let Some(k) = runs {
        let agg = run_many(&scenario, seed, k)?;
        println!("{}", serde_json::to_string_pretty(&agg)?);
    } else {
        let out = run_once(&scenario, seed, trace)?;
        println!("{}", serde_json::to_string_pretty(&out)?);
    }
    Ok(())
}
