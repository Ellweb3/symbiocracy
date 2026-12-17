# Decision, generative and learned layers (planned, M3)

The Rust simulator is fast and exact, but its agents are simple rules. Two kinds of model can add
what rules cannot.

## 1. Generative agents — DeepMind Concordia v2

[Concordia](https://github.com/google-deepmind/concordia) (`pip install gdm-concordia`) is Google
DeepMind's library for generative agent-based modelling. A *Game Master* consumes agent actions and
produces observations; version 2 uses an entity–component design and supports three uses the
authors call *Simulationist*, *Dramatist* and *Evaluationist*
([paper](https://arxiv.org/abs/2507.08892)).

**Bridge design.** The Rust engine stays the ground truth for resources, quotas and mandates. A
Concordia Game Master calls it over JSON-RPC to validate and apply actions. LLM agents decide what
to say and what to try. An action the Charter forbids (e.g. a quota transfer) is rejected by the
engine, not by the LLM.

**Uses.**

| Mode | Scenario |
|---|---|
| Simulationist | Sortition chamber deliberation: does an AI mediator drown out the minority? (the "Habermas machine" problem) |
| Evaluationist | **Red team the Charter:** agents are told to seize power while staying within the rules. Every loophole found becomes a Rust scenario and, if possible, a Lean theorem that rules it out. |
| Evaluationist | AI-rights procedures: an AI administrator asks the Council on the Status of Minds for a right of refusal; are the procedures robust to manipulation in both directions? |
| Dramatist | Readable narratives of a day in Symbiocracy for public explanation |

**Caveat.** LLM agents are not validated proxies for real people. Their output generates
hypotheses, never evidence. All runs log the model name and seed; models are configured through any
OpenAI-compatible endpoint.

## 2. Learned world model — Dreamer 4 as the reference design

Google DeepMind's [Dreamer 4](https://arxiv.org/abs/2509.24527) ("Training Agents Inside of
Scalable World Models", 2025) learns the dynamics of an environment from offline data and then
trains agents by reinforcement learning **inside the learned model** ("imagination training").
It models pixels and physics, not economies, so we do not use it as-is; we use its *recipe*:

1. **Train a latent world model on trajectories from our own simulator.** The Rust engine exports
   JSONL traces (state features, actions, shocks, metrics). A Dreamer-style model learns to predict
   the next latent state and the metrics from them.
2. **Imagination search for worst cases.** Inside the surrogate, search shock sequences and policy
   combinations that push the Charter's metrics over their thresholds fastest (capture index,
   AI decision share, inequality of consumption).
3. **Adversaries trained in imagination.** Train a faction policy whose reward is capturing the
   planning apparatus or accumulating control while staying within the rules — in the spirit of
   reinforcement-learning policy design such as Salesforce's *AI Economist*.
4. **Verify in the exact engine.** Every candidate found in the surrogate is replayed in the Rust
   engine (and, from M2, its trace is checked against the Lean spec). Only confirmed failures become
   scenarios in `scenarios/`.

The surrogate only proposes; the Rust engine and the Lean spec decide. Generative world models such
as DeepMind's [Genie](https://deepmind.google/blog/genie-3-a-new-frontier-for-world-models/) line
may later be useful for *visualising* scenarios, not for deciding them.

## 3. Fast decision models — Gemini Decision 2 and Jev

A new class of models answers *structured questions with calibrated probabilities* instead of
generating text:

- **Gemini Decision 2** (Google, December 2026, preview): evaluates 1–1,000 yes/no,
  multiple-choice or rubric questions against shared input in a single prefill pass, returning
  calibrated probabilities with zero output tokens
  ([announcement](https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-decision-2/),
  [docs](https://docs.cloud.google.com/gemini/platform/models/gemini/decision)).
- **Jev** (TypeSafe AI, September 2026): a non-autoregressive "System 1" decision model that
  classifies, routes, scores and decides
  ([overview](https://zapier.com/blog/jev/)). Architecture undisclosed; speed claims are vendor-reported.

They fill the gap between rule-based agents (fast, simplistic) and generative agents (rich, slow,
expensive). The simulator gets a **three-tier agent population**:

| Tier | Engine | Scale per tick | Used for |
|---|---|---|---|
| Rule agents | Rust | 10⁵–10⁶ | Consumption, applications, exit — the bulk of the population |
| Decision agents | Gemini Decision 2 / Jev | 10²–10⁴ | Calibrated choices: vote on a proposal, apply or not, comply or barter, exit or stay, given a persona and the current situation |
| Generative agents | Concordia v2 + LLM | 10¹–10² | Deliberation, persuasion, red-teaming |

**Concrete uses.**

1. **Calibrated agent policies.** A persona + situation becomes a batch of questions ("Do you apply
   for the seaside slot?", "Do you try to trade your quota?", "Do you leave the commune?"). The
   returned probabilities are *sampled* by the seeded Rust RNG, so the run stays reproducible.
2. **Sortition chamber at scale.** Hundreds of drawn citizens score each proposal against a rubric
   in one call; the distribution of scores, not a single answer, enters the vote.
3. **Auditor of human agency.** Classify each logged AI action: is it *critical* (needs many hands)?
   Was a human meaningfully involved? This feeds the "AI decision share" metric.
4. **Red-team triage.** Score thousands of candidate loopholes produced by generative agents or by
   the world-model search; only the most promising go to exact replay in Rust.
5. **Plurality of AI suppliers, inside the model.** Using two independent vendors (Google and
   TypeSafe) as separate "AI suppliers" in the simulation lets us test the Charter's own rule:
   what happens when one supplier is biased, captured or simply disagrees with the other?

**Engineering.** In Rust, a `DecisionOracle` trait with implementations for each vendor (HTTP),
a deterministic mock, and a **record/replay cache**: every call is stored with its inputs, so any
run can be replayed bit-for-bit without network access and reviewed by others.

**Caveat.** Calibrated probabilities are calibrated against the model's training data, not against
real human behaviour. Decision agents are hypotheses about behaviour; their aggregate output must
be compared with the empirical anchors in `assumptions/registry.toml`.
