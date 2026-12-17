# Symbiocracy Simulator (M0)

An agent-based, deterministic Rust simulator for the Symbiocracy post-AGI
political-economic model.  Implements Sections 1–7 of
[`docs/core-model.md`](../docs/core-model.md).

---

## Architecture

The workspace contains seven crates:

| Crate | Role |
|---|---|
| `symb-core` | Bundle, Tick, ids, event log, World state, deterministic `step` |
| `symb-econ` | Quota tranche FIFO + scarce-slot lottery (re-exports from `symb-core`, adds proptest suite) |
| `symb-gov` | AI mandates + governance chamber stubs (proptest Theorem S) |
| `symb-agents` | Person state and per-tick behaviour |
| `symb-chaos` | Shock definitions and application |
| `symb-metrics` | Gini, max-balance-ratio, slot-wait, rejected-transfers; `Summary` JSON |
| `symb-cli` | Binary `symb` with `run` and `check` sub-commands |

Dependency order (no cycles):

```
symb-core
  ↑
symb-econ  symb-gov  symb-agents  symb-chaos  symb-metrics
  ↑
symb-cli
```

All logic is in `symb-core`; the domain crates re-export their slices and add
domain-specific tests, so callers can write `use symb_econ::PersonQuota` or
`use symb_gov::Mandate` without depending on `symb-core` directly.

---

## How to run

```sh
# build everything
cd sim && cargo build --release

# run the baseline scenario (seed 0)
cargo run --release --bin symb -- run ../scenarios/baseline.toml

# run with a custom seed and write a JSONL trace
cargo run --release --bin symb -- run ../scenarios/baseline.toml --seed 42 --trace /tmp/trace.jsonl

# run 32 seeds in parallel, print aggregate stats
cargo run --release --bin symb -- run ../scenarios/baseline.toml --seed 0 --runs 32

# CI stress-test: check all scenarios in the scenarios/ directory
cargo run --release --bin symb -- check ../scenarios/

# full test suite (unit + proptest + integration + determinism)
cargo test --workspace

# lints
cargo clippy --workspace --all-targets -- -D warnings
```

---

## How to add a scenario

1. Create `scenarios/<name>.toml` with a `[sim]` section, optional `[[shocks]]`
   array, and an `[expect]` section:

```toml
[sim]
num_persons          = 500
num_ticks            = 60
issue_energy         = 300
issue_compute        = 20
issue_land           = 900
lifetime             = 14
num_slots            = 10
slot_term            = 30
wait_scale           = 10.0
max_mandate_term     = 24
slot_apply_prob      = 0.1
consume_fraction_max = 0.8

# Optional shocks:
[[shocks]]
type      = "EnergyShortfall"
from_tick = 5
to_tick   = 20
factor    = 0.5

[[shocks]]
type = "BarterAttempt"
rate = 0.1

[expect]
max_balance_ratio_le  = 1.0
rejected_transfers_ge = 1
# gini_consumption_le  = 0.5   # optional
# slot_max_wait_le     = 100   # optional
```

2. Run `cargo run --bin symb -- check ../scenarios/` to verify expectations.

---

## How to add a shock

1. Add a variant to `symb_core::chaos::Shock` (tagged enum, `#[serde(tag = "type")]`).
2. Implement `apply_to_issue` and/or `barter_rate` for the new variant.
3. Add the corresponding `ShockConfig` variant to `symb-cli/src/scenario.rs` and
   `symb-cli/tests/integration.rs` (the inline loader).
4. Write a scenario TOML that exercises it, with `[expect]` thresholds.
5. Run `cargo test --workspace` to confirm no regressions.

---

## Roadmap

| Milestone | Feature |
|---|---|
| **M0** (this crate) | Quota tranches, scarce-slot lottery, mandate sunset, shocks, Gini/metrics |
| **M1 Economy** | Shadow prices via LP (HiGHS); Gale–Shapley matching; quadratic voting on public-good allocations |
| **M2 Governance** | Full sortition chamber; many-hands deliberation; adversarial AI council; JSONL traces verified by a Lean 4 checker |
| **M3 LLM layer** | Google DeepMind Concordia v2 integration; learned world-model surrogates for fast Monte-Carlo policy evaluation |
| **M4 WASM playground** | Compile `symb-core` to WASM; interactive browser UI; real-time parameter sweeps |

---

## Model correspondence

Every implementation decision is cross-checked against
[`docs/core-model.md`](../docs/core-model.md).  If the simulator and the Lean
formalisation disagree, the markdown document is the arbiter.
