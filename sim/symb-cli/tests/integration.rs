//! Integration tests: run all three canonical scenarios and assert expectations.
//! Also verifies determinism (same seed ⇒ identical summary).

use std::path::PathBuf;

fn scenarios_dir() -> PathBuf {
    // The scenarios live at the repo root, two levels above sim/.
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .unwrap() // sim/
        .parent()
        .unwrap() // repo root
        .join("scenarios")
}

fn run_scenario(name: &str, seed: u64) -> symb_metrics::Summary {
    use symb_core::{World, step};
    use symb_metrics::collect_summary;

    let path = scenarios_dir().join(name);
    let scenario =
        symb_cli_scenario::load(&path).unwrap_or_else(|e| panic!("failed to load {name}: {e}"));

    let mut world = World::new(scenario.params.clone(), scenario.shocks.clone(), seed);
    for _ in 0..scenario.params.num_ticks {
        step(&mut world);
    }
    let summary = collect_summary(&world);
    // Verify built-in expectations
    let s = &summary;
    let e = &scenario.expect;
    if let Some(le) = e.max_balance_ratio_le {
        assert!(
            s.max_balance_ratio <= le + 1e-9,
            "[{name}] max_balance_ratio={} > {le}",
            s.max_balance_ratio
        );
    }
    if let Some(ge) = e.rejected_transfers_ge {
        assert!(
            s.rejected_transfers >= ge,
            "[{name}] rejected_transfers={} < {ge}",
            s.rejected_transfers
        );
    }
    if let Some(le) = e.gini_consumption_le {
        assert!(
            s.gini_consumption <= le + 1e-9,
            "[{name}] gini_consumption={} > {le}",
            s.gini_consumption
        );
    }
    if let Some(le) = e.slot_max_wait_le {
        assert!(
            s.slot_max_wait <= le,
            "[{name}] slot_max_wait={} > {le}",
            s.slot_max_wait
        );
    }
    summary
}

// Make scenario loader accessible from tests via a re-export path.
// We use a module alias to access the internal `scenario` module.
mod symb_cli_scenario {
    // The `scenario` module is `pub(crate)` in symb-cli so we cannot import it
    // from an integration test.  Instead, we re-implement the thin loader here
    // using the same public types.
    use anyhow::{Context, Result, bail};
    use serde::Deserialize;
    use std::path::Path;
    use symb_core::chaos::Shock;
    use symb_core::{Bundle, SimParams, Tick};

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
        #[serde(default = "def_slot_apply_prob")]
        slot_apply_prob: f64,
        #[serde(default = "def_consume_fraction_max")]
        consume_fraction_max: f64,
    }
    fn def_slot_apply_prob() -> f64 {
        0.1
    }
    fn def_consume_fraction_max() -> f64 {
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

    #[derive(Deserialize, Default, Clone)]
    pub struct ExpectConfig {
        pub max_balance_ratio_le: Option<f64>,
        pub rejected_transfers_ge: Option<u64>,
        pub gini_consumption_le: Option<f64>,
        pub slot_max_wait_le: Option<u64>,
    }

    pub struct Scenario {
        pub params: SimParams,
        pub shocks: Vec<Shock>,
        pub expect: ExpectConfig,
        #[allow(dead_code)]
        pub name: String,
    }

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
}

// ── Scenario tests ──────────────────────────────────────────────────────────

#[test]
fn baseline_scenario_passes_expectations() {
    run_scenario("baseline.toml", 0);
}

#[test]
fn energy_shock_scenario_passes_expectations() {
    run_scenario("energy-shock.toml", 0);
}

#[test]
fn barter_attack_scenario_passes_expectations() {
    run_scenario("barter-attack.toml", 0);
}

// ── Determinism test ────────────────────────────────────────────────────────

#[test]
fn determinism_same_seed_same_summary() {
    use symb_core::{World, step};
    use symb_metrics::collect_summary;

    let path = scenarios_dir().join("baseline.toml");
    let scenario = symb_cli_scenario::load(&path).unwrap();

    let run = |seed: u64| {
        let mut w = World::new(scenario.params.clone(), scenario.shocks.clone(), seed);
        for _ in 0..scenario.params.num_ticks {
            step(&mut w);
        }
        collect_summary(&w)
    };

    let seed = 12345;
    let a = run(seed);
    let b = run(seed);

    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap(),
        "same seed must produce identical summary"
    );

    // Different seed should (almost always) differ in at least one metric.
    let c = run(seed + 1);
    // We just ensure it doesn't panic; exact values aren't mandated.
    let _ = c;
}

// ── Invariant Q across all scenarios ────────────────────────────────────────

#[test]
fn invariant_q_holds_in_all_scenarios() {
    use symb_core::{World, step};

    for name in &["baseline.toml", "energy-shock.toml", "barter-attack.toml"] {
        let path = scenarios_dir().join(name);
        let scenario = symb_cli_scenario::load(&path).unwrap();
        let mut world = World::new(scenario.params.clone(), scenario.shocks.clone(), 42);
        let max_b = world.max_bundle();
        for _ in 0..scenario.params.num_ticks {
            step(&mut world);
            for p in &world.persons {
                let bal = p.balance();
                assert!(
                    bal.le(max_b),
                    "[{name}] Invariant Q violated: balance={bal:?} max={max_b:?}"
                );
            }
        }
    }
}
