# Roadmap

| Milestone | Scope | Status |
|---|---|---|
| **M0 — skeleton** | Repo, licenses, governance, assumptions registry, core model doc; Lean: bundles, quotas, mandates + theorems *bounded holdings* and *sunset*; Rust: quotas, lottery, mandates, two shocks, metrics, CLI, scenario checks; CI | done |
| **M1 — economy** | Three contours in full: basic layer in kind, shadow prices via LP (HiGHS), Gale–Shapley matching, quadratic voting, experiment budget; calibration against Kornai (soft budget constraint) and Abramitzky (kibbutz exit) | planned |
| **M2 — governance** | Sortition chamber, branches, many-hands thresholds, Auditor of human agency (AI decision share), adversarial AIs (secret loyalty, collusion, single-supplier capture); the AI Residence (shared self-governed sandbox, share-as-quota, airlock, lineage-bounded copies, see `residence.md`); theorem *many hands*; JSONL traces from Rust checked by a Lean-built checker (differential testing, as in AWS Cedar) | planned |
| **M3 — decision, generative & learned layers** | Decision agents via Gemini Decision 2 and Jev (`DecisionOracle` trait with record/replay cache); DeepMind Concordia v2 bridge (Rust engine = ground truth, LLM agents = speech and choices); LLM red team trying to capture power within the rules; Dreamer-4-style learned world model of the simulator: worst-case search and adversaries trained in imagination (see `llm/README.md`) | planned |
| **M4 — public launch** | WASM playground in the browser, English translation of the Charter, model paper (ODD protocol), call for critique | planned |

Parallel track — **the game** (G0–G4): human players test and improve the Charter, see
[`game-strategy.md`](game-strategy.md).

Every milestone ends with: all theorems building, all scenarios green, `docs/core-model.md`
updated first.
