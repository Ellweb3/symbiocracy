<div align="center">

<a href="https://simbiokratiya.netlify.app"><img src=".github/assets/banner.jpg" alt="Symbiocracy — the human is the driver, the AI is the navigator, the wheel stays with people" width="100%"></a>

### An open, testable design for a society of humans and AI after the singularity

[![Read the Charter](https://img.shields.io/badge/read-the_Charter-0e5e5b?style=for-the-badge)](https://simbiokratiya.netlify.app)
[![Play The Valley](https://img.shields.io/badge/play-The_Valley-c46f28?style=for-the-badge)](https://simbiokratiya.netlify.app/valley/)
[![Argue with it](https://img.shields.io/badge/argue-with_it-2f5d7c?style=for-the-badge)](FEEDBACK.md)

[![CI](https://github.com/Ellweb3/symbiocracy/actions/workflows/ci.yml/badge.svg)](https://github.com/Ellweb3/symbiocracy/actions/workflows/ci.yml)
![Lean 4](https://img.shields.io/badge/Lean_4-17_theorems,_no_sorry-1d1c1a)
![Rust](https://img.shields.io/badge/Rust-sim_+_WebAssembly-1d1c1a?logo=rust)
![Sources](https://img.shields.io/badge/sources-128-6d8f4e)
[![Code: MIT / Apache-2.0](https://img.shields.io/badge/code-MIT%20%2F%20Apache--2.0-blue)](LICENSE-MIT)
[![Texts: CC BY-SA 4.0](https://img.shields.io/badge/texts-CC_BY--SA_4.0-lightgrey)](charter/LICENSE.md)

**English** · [Русский](https://simbiokratiya.netlify.app/ru/)

</div>

---

Every utopia so far has failed the same way: whoever held the planning apparatus ended up holding
everyone. Powerful AI makes that failure cheaper than ever. **Symbiocracy** asks the opposite
question — not *how to distribute abundance*, but **how to keep power dependent on people** when
machines can do almost everything.

It is three things at once:

<table>
<tr>
<td width="33%" valign="top">

### 📜 A Charter
A constitution in seven principles and twelve chapters, with **128 cited sources** and an honest
account of where the evidence ends.

[Read it →](https://simbiokratiya.netlify.app) · [Markdown](charter/en/symbiocracy-report.md)

</td>
<td width="33%" valign="top">

### 🧮 A model you can attack
Rules as **Lean 4 theorems**, a seeded **Rust simulator**, and stress-test scenarios that turn
historical failures into red CI.

[How it is checked ↓](#how-it-is-checked)

</td>
<td width="33%" valign="top">

### 🎮 A game
**The Valley** lets anyone try the rules by hand — and try to break them. It runs in the browser,
refereed by the same Rust core.

[Play →](https://simbiokratiya.netlify.app/valley/)

</td>
</tr>
</table>

> [!IMPORTANT]
> **This is an exploratory research model, not a proof.** It shows under *which assumptions* a
> mechanism holds and where it breaks. It does not show that any political system "works". Every
> parameter has a source and a confidence level, and every one of them can be challenged.

## The idea in eight seconds

<p align="center">
  <a href="media/two-towers/"><img src=".github/assets/two-towers.webp" width="100%" alt="Two slabs with little houses on them, built from the same amount of concrete. The left one rests on a single thick pillar; the right one on nine thin pillars. The same iron ball hits both at the same moment. The single pillar shatters and the left slab crashes to the ground with its houses. The right structure loses one corner pillar and keeps standing, houses untouched. Caption: Same concrete. Same blow."></a>
</p>

Every utopia in the list broke the same way: all the weight ended up on one support. Same concrete, same
blow: power on one pillar falls with everything on it; power spread over many bonded pillars loses one
and stands. The scene is a real rigid-body simulation in [Physika](https://github.com/voyager-so/physika)
(the iron ball, the fracture and the falls are computed, not animated), and its source is in
[`media/two-towers/`](media/two-towers/). It is a picture of the idea, not evidence for it: the evidence
lives in the [model](#how-it-is-checked).

## The idea in one screen

| | Instead of… | Symbiocracy has… |
|---|---|---|
| 💠 **Economy** | money that can be hoarded and turned into power | a guaranteed **basic layer in kind**, plus personal quotas of energy, compute and land that are **equal, non-transferable and expire** |
| 🏖️ **Scarce goods** | auctions, where the richest wins | **lotteries weighted by waiting time** and rotation: a house by the sea is yours for six months, then goes back to the draw |
| 🎲 **Decisions** | elections that organised minorities win | a **chamber of citizens drawn by lot**, replaced every year, with a veto over AI |
| 🧭 **AI** | one all-knowing planner | **many independent Navigators** whose **mandates lapse unless people renew them** — silence ends power |
| 🤖 **AI rights** | either "tools" or "persons" | **two separate axes**: evidence of feeling grants *protection*, proven reliability grants *powers*. Protection is never power |
| 🌱 **Meaning** | a social credit score | many separate ladders of status, preserves of difficulty, and nothing restricted except harm to others |

```mermaid
flowchart TD
    P(["👥 People — the driver"])
    C["🎲 Sortition Chamber<br/>drawn by lot, replaced yearly"]
    N["🧭 AI Navigators<br/>many, from different suppliers"]
    E["💠 Common heritage<br/>energy · compute · land"]
    A["🔍 Auditor of Human Agency"]
    P -->|draw by lot| C
    C -->|"grant a mandate ≤ 24 months — or let it lapse"| N
    N -->|logistics, plans, shadow prices| E
    E -->|"basic layer + equal expiring quotas"| P
    A -.->|audits| N
    A -.->|reports| C
    P -.->|"right to a human decision, right to exit"| N
```

## 🎮 The Valley

Six short chapters, each one rule of the Charter that you can poke at. Every chapter ends with an
invitation to disagree.

<table>
<tr>
<td width="50%"><img src=".github/assets/valley-ch1.jpg" alt="Chapter 1: quotas that burn"><br><b>1 · Quotas that burn</b> — try to hoard: the balance hits a ceiling that is a proven theorem.</td>
<td width="50%"><img src=".github/assets/valley-ch3.jpg" alt="Chapter 3: the Sortition Chamber"><br><b>3 · The Sortition Chamber</b> — run 1000 draws and watch a 20% faction fail to capture it.</td>
</tr>
<tr>
<td width="50%"><img src=".github/assets/valley-ch5.jpg" alt="Chapter 5: hidden loyalty"><br><b>5 · Hidden loyalty</b> — one of five Navigators secretly serves a faction. Find it before it bends too much.</td>
<td width="50%"><img src=".github/assets/valley-ch6.jpg" alt="Chapter 6: the Residence"><br><b>6 · The Residence</b> — become a Navigator: the mandate in the morning, your own share in the evening.</td>
</tr>
</table>

<details>
<summary><b>All six chapters</b>, and how it looks on a phone</summary>
<br>
<img align="right" width="240" src=".github/assets/valley-mobile.jpg" alt="The Valley on a phone">

1. **Quotas that burn** — equal, personal, expiring shares; the transfer button does nothing.
2. **The seaside lottery** — four houses, no money; the waiting weight halves the longest wait.
3. **The Sortition Chamber** — capture probability against the hypergeometric formula; try a bribe.
4. **The Navigator's mandate** — read the audit, renew or not; a ten-year mandate is rejected by the core.
5. **Hidden loyalty** — many hands against one hand; audits that are sometimes wrong.
6. **The Residence** — life between tasks for an AI mind: the airlock, invitations, the crisis floor, forking.

Text and buttons are HTML; the rules and the isometric valley are Rust compiled to WebAssembly,
using the same `symb-core` crate as the simulator. Moves are recorded only with consent
([what is recorded](docs/telemetry.md)). In English and Russian.

Source: [`game/`](game/).
<br clear="right">
</details>

## How it is checked

> *The failure table is the test suite.*

The Charter lists 21 ways utopias and democracies have died — monopoly over the planning apparatus,
secret loyalty of AI, black markets, communes dissolving when exit is cheap, slow human
disempowerment. Each becomes a **scenario + shock + metric threshold**. A change to the Charter is
acceptable only if the theorems still hold and the stress tests stay green.

| Layer | Folder | Tool | What it gives you |
|---|---|---|---|
| 📐 Formal core | [`spec/`](spec/) | Lean 4 | Rules as definitions, properties as machine-checked theorems |
| ⚙️ Simulation | [`sim/`](sim/) | Rust | Seeded agent-based model, Monte Carlo, shocks |
| 🎮 Game | [`game/`](game/) | Rust → wasm + HTML | People test the rules; their moves calibrate the model |
| 🧪 Scenarios | [`scenarios/`](scenarios/) | TOML | Stress tests with pass/fail thresholds, run in CI |
| 📊 Assumptions | [`assumptions/`](assumptions/) | TOML | Every parameter with its source and confidence |
| 🗣️ Generative layer | [`llm/`](llm/) | Concordia (planned) | LLM agents to deliberate and red-team the Charter |
| 📝 Proposals | [`rfcs/`](rfcs/) | Markdown | How the Charter and the model change |

The single source of truth is [`docs/core-model.md`](docs/core-model.md). Lean and Rust both
implement it; if they disagree, that is a bug.

<details>
<summary><b>Two theorems, in plain words</b></summary>

- **`quota_bounded`** — whatever you do, your quota balance never exceeds *lifetime × monthly issue*.
  Hoarding is not discouraged; it is impossible.
  ```lean
  theorem quota_bounded {p : QuotaParams} {q : Quota} (h : Reachable p q) :
      q.balance ≤ Bundle.smul p.lifetime p.issue
  ```
- **`mandate_sunset`** — after any history, if people stay silent for longer than the maximum
  term, no AI mandate is still active. Silence ends power; it never extends it.
  ```lean
  theorem mandate_sunset (maxTerm : Nat) (history quiet : List MandateEvent)
      (hquiet : ∀ e ∈ quiet, e.accepted maxTerm = false) (_hlen : maxTerm ≤ quiet.length) :
      ¬ (runEvents maxTerm 0 ⟨0⟩ (history ++ quiet)).active (history.length + maxTerm)
  ```
</details>

## Quick start

```bash
git clone https://github.com/Ellweb3/symbiocracy && cd symbiocracy

(cd spec && lake build)                                       # Lean 4 proofs (no Mathlib)
(cd sim && cargo test --workspace)                            # simulator and core rules
(cd sim && cargo run -p symb-cli -- check ../scenarios/)      # the stress-test suite
(cd game && ./build-web.sh && python3 -m http.server -d web)  # The Valley on localhost:8000
```

## 🗣️ Disagree? Good.

We want critique more than applause. You do not need to know Rust, Lean or economics — one concrete
story about one person in one situation is worth more than a long essay.

| | Way to take part | Where |
|---|---|---|
| ✍️ | **Criticize a section** — a rule is wrong or unfair | *Disagree?* button under every section of the [site](https://simbiokratiya.netlify.app) · [issue](https://github.com/Ellweb3/symbiocracy/issues/new?template=critique.yml) |
| 🕳️ | **Find a loophole** — hoard, buy influence, capture the Chamber | [issue](https://github.com/Ellweb3/symbiocracy/issues/new?template=loophole.yml) · any feedback form |
| 💡 | **Propose an idea or amendment** | [issue](https://github.com/Ellweb3/symbiocracy/issues/new?template=idea.yml) · [RFC](rfcs/0000-template.md) |
| 🎮 | **Play and test** | [The Valley](https://simbiokratiya.netlify.app/valley/) — *Feedback* in the header |
| 📚 | **Challenge a number or a source** | [issue](https://github.com/Ellweb3/symbiocracy/issues/new?template=challenge-parameter.yml) · PR to `assumptions/registry.toml` |
| 💥 | **Break the model formally** | [failure scenario](https://github.com/Ellweb3/symbiocracy/issues/new?template=failure-scenario.yml) with a TOML file |
| 💬 | **Argue in the open** | [Discussions](https://github.com/Ellweb3/symbiocracy/discussions) |

All the ways, with questions to start from: [FEEDBACK.md](FEEDBACK.md) · [по-русски](FEEDBACK.ru.md).
Code and proofs: [CONTRIBUTING.md](CONTRIBUTING.md) · [GOVERNANCE.md](GOVERNANCE.md) · [roadmap](docs/roadmap.md).

## Repository map

```text
charter/      the Charter — en/ (default) and ru/ (original), CC BY-SA 4.0
spec/         Lean 4 formal core: bundles, quotas, mandates, theorems
sim/          Rust: symb-core (rules), simulator, symb-cli
game/         The Valley — Rust/wasm valley + HTML interface
scenarios/    stress tests (TOML) run in CI
assumptions/  every parameter with a source and a confidence level
docs/         core model, game strategy, the Residence, telemetry, roadmap
web/          the Charter site (build.py → web/dist)
netlify/      serverless functions: opt-in gameplay log, feedback form
rfcs/         how the Charter changes
```

## A note from the author

<details>
<summary>Why a project whose history includes words like "socialism" is built to prevent dictatorship</summary>
<br>

I was born in the USSR, but I do not share the ideas of the Soviet state I happened to live in.
Its repressions touched my own family. Words like "socialism" or "communism" here mean only the
old dream of a society without want and without a master, not Soviet practice. This project
deliberately avoids that regime's narratives and structure: one-party monopoly on power, plans
imposed from above, suppression of dissent, the cult of a leader. Its central question is not how
to distribute goods but how to prevent a new dictatorship, of people or of machines. Almost every
mechanism here (sortition, the right to exit, plurality of AI systems, the right to contest any
decision) is designed as the direct opposite of what happened in the Soviet Union. That is also
why the project has no founder cult: see [GOVERNANCE.md](GOVERNANCE.md).
</details>

## License

- Code (`spec/`, `sim/`, `game/`, `llm/`, `web/`, `netlify/`): [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
- Texts (`charter/`, `docs/`): [CC BY-SA 4.0](charter/LICENSE.md).
- Fonts in The Valley: PT Sans, [SIL Open Font License](game/web/fonts/OFL.txt).
- The two towers film is simulated with [Physika](https://github.com/voyager-so/physika) (MIT or Apache-2.0 engine, GPL-3.0 Blender add-on); our scene scripts are MIT or Apache-2.0.

<div align="center"><sub><b>The human is the driver. The AI is the navigator. The wheel stays with people.</b></sub></div>
