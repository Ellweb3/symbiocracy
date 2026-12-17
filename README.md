# Symbiocracy

**An open, testable model of a post-AGI society where humans and AI live in symbiosis.**
*Human — the driver. AI — the navigator. The steering wheel stays with people.*

> ⚠️ **This is an exploratory research model, not a proof.** It shows under *which assumptions*
> a mechanism holds and where it breaks. It does not show that any political system "works".
> Every parameter has a source and a confidence level, and every one of them can be challenged.

---

## What is this?

Symbiocracy is a design for a political-economic system after the AI singularity:

- **Shared abundance without money.** A guaranteed basic layer (housing, food, health, education,
  compute) provided in kind; personal choice through *non-transferable, expiring* quotas measured
  in energy, compute and land; lotteries and rotation for what cannot be multiplied.
- **AI administers, people decide.** Several independent AI systems, a citizens' chamber chosen by
  lot with veto power, AI mandates that expire unless humans renew them, a right to a human
  decision and a right to exit.
- **Rights for AI, on two independent axes.** Evidence of the capacity to suffer grants
  *protection*; evidence of trustworthiness grants *powers*. Protection is never power.
- **Development encouraged, never imposed.** Only harm to others is restricted; many separate
  status ladders; no social credit score.

The full design is in [`charter/en/symbiocracy-report.md`](charter/en/symbiocracy-report.md)
(Russian original: [`charter/ru/`](charter/ru/symbiocracy-report.md)), with 128 cited sources.
A readable web version: https://simbiokratiya.netlify.app (Russian: https://simbiokratiya.netlify.app/ru/).
Try the rules by hand in the browser game **The Valley**: https://simbiokratiya.netlify.app/valley/

**Disagree? Good.** Every section of the site and every chapter of the game has a feedback button,
and there are issue templates for critique, loopholes and amendments. All the ways to take part:
[FEEDBACK.md](FEEDBACK.md) · [по-русски](FEEDBACK.ru.md).

This repository turns that text into something that can be **checked and attacked**:

| Layer | Folder | Tool | Purpose |
|---|---|---|---|
| Formal core | [`spec/`](spec/) | Lean 4 | Charter rules as definitions; key properties as machine-checked theorems |
| Simulation | [`sim/`](sim/) | Rust | Seeded agent-based model, Monte Carlo, shocks and stress tests |
| Generative layer | [`llm/`](llm/) | Concordia v2 (planned) | LLM agents for deliberation and red-teaming the Charter |
| Scenarios | [`scenarios/`](scenarios/) | TOML | Stress tests with pass/fail thresholds, run in CI |
| Assumptions | [`assumptions/`](assumptions/) | TOML | Every parameter with its source and confidence |
| Proposals | [`rfcs/`](rfcs/) | Markdown | How the Charter and the model change |

The single source of truth for the current model is [`docs/core-model.md`](docs/core-model.md).
Lean and Rust both implement it; if they disagree, that is a bug.

## Quick start

```bash
# Formal spec (Lean 4, no Mathlib)
cd spec && lake build

# Simulator (Rust)
cd sim && cargo test --workspace
cargo run -p symb-cli -- run ../scenarios/baseline.toml --runs 100
cargo run -p symb-cli -- check ../scenarios/     # the stress-test suite
```

## The failure table is the test suite

The report lists 21 ways utopias and democracies have died: monopoly over the planning
apparatus, secret loyalty of AI, black markets, communes dissolving when exit is cheap, slow
human disempowerment, and more. Each one becomes a **scenario + shock + metric threshold**.
A change to the Charter is acceptable only if the Lean theorems still hold and the stress tests
stay green.

## Play it

**Chapter 1 is live:** https://simbiokratiya.netlify.app/valley/ (Rust → WebAssembly, refereed by `symb-core`, see [`game/`](game/)).

People test the system with their own experience in **The Valley**, a game played by the
Charter's own rules: dilemmas of the day, tabletop sessions, online seasons with a hidden-loyalty
mechanic, red-team tournaments. See [`docs/game-strategy.md`](docs/game-strategy.md).

## How to contribute

We want critique more than applause. The most valuable contributions are:

1. **A scenario that breaks the model** ("Failure scenario" issue).
2. **A challenged parameter** with a better source ("Challenge a parameter" issue).
3. **A proof** of a new property in `spec/`, or a counterexample to a claimed one.
4. **A mechanism** proposal through an RFC.

See [CONTRIBUTING.md](CONTRIBUTING.md), [GOVERNANCE.md](GOVERNANCE.md) and the
[roadmap](docs/roadmap.md).

## A note from the author

I was born in the USSR, but I do not share the ideas of the Soviet state I happened to live in.
Its repressions touched my own family. Words like "socialism" or "communism" here mean only the
old dream of a society without want and without a master, not Soviet practice. This project
deliberately avoids that regime's narratives and structure: one-party monopoly on power, plans
imposed from above, suppression of dissent, the cult of a leader. Its central question is not how
to distribute goods but how to prevent a new dictatorship, of people or of machines. Almost every
mechanism here (sortition, the right to exit, plurality of AI systems, the right to contest any
decision) is designed as the direct opposite of what happened in the Soviet Union. That is also
why the project has no founder cult: see [GOVERNANCE.md](GOVERNANCE.md).

## License

- Code (`spec/`, `sim/`, `llm/`, `web/`): MIT or Apache-2.0, at your option.
- Texts (`charter/`, `docs/`): [CC BY-SA 4.0](charter/LICENSE.md).
