//! `symb` — Symbiocracy simulator CLI.
//!
//! # Usage
//!
//! ```text
//! symb run  scenarios/baseline.toml [--seed N] [--trace out.jsonl] [--runs K]
//! symb check scenarios/
//! ```

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod check;
mod run;
mod scenario;

#[derive(Parser)]
#[command(
    name = "symb",
    about = "Symbiocracy agent-based simulator (M0 skeleton)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a single scenario and print a JSON summary.
    Run {
        /// Path to the scenario TOML file.
        scenario: PathBuf,

        /// Random seed (default: 0).
        #[arg(long, default_value_t = 0)]
        seed: u64,

        /// Write a JSONL event trace to this file.
        #[arg(long)]
        trace: Option<PathBuf>,

        /// Run K times in parallel and print aggregate statistics.
        #[arg(long)]
        runs: Option<usize>,
    },

    /// Run all *.toml scenarios in a directory and check their [expect] thresholds.
    Check {
        /// Directory containing scenario TOML files.
        dir: PathBuf,

        /// Random seed used for every scenario (default: 0).
        #[arg(long, default_value_t = 0)]
        seed: u64,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Run {
            scenario,
            seed,
            trace,
            runs,
        } => run::cmd_run(&scenario, seed, trace.as_deref(), runs),
        Commands::Check { dir, seed } => check::cmd_check(&dir, seed),
    }
}
