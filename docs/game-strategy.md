# The Valley — a game for testing Symbiocracy with human experience

Simulations with rule-based agents and LLM agents tell us what the *model* thinks people will do.
Only people can tell us what people actually do. The game turns that into data: every choice,
every loophole and every argument made by players becomes a test of the Charter.

**Design principle: the game is played by the Charter's own rules.** The Rust engine is the
referee, so nothing the Charter forbids is possible in the game either. What players *do* find
possible is exactly what we need to know.

## 1. Three goals

1. **Calibrate.** Replace guessed behaviour with observed behaviour: do people consume, apply,
   comply, cheat, leave, volunteer, teach? Compare human choices with rule agents and with decision
   models (Gemini Decision 2, Jev) in the same situations.
2. **Break.** Let people hunt for loopholes. A human red team is more inventive than any script.
3. **Improve.** Let players propose amendments, test them in the next season, and send the ones
   that survive to the real RFC process.

## 2. Formats — from cheapest to richest

| Format | What it is | Players | Data it gives |
|---|---|---|---|
| **A. Dilemma of the day** | Telegram mini-app / web: one short situation a day ("Your quota for land is low and a neighbour offers to 'help'. What do you do?"), 3–5 options | thousands | Choice distributions by situation, compared with model predictions |
| **B. Tabletop session** | 2–3 hours, 8–20 people, cards + the engine on a laptop as referee; one simulated decade | dozens per event | Rich qualitative data, recorded deliberations, first loopholes |
| **C. Online seasons** | Persistent multiplayer valley, 4-week season = ~10 simulated years | 100–1,000 per season | Full behavioural traces, exit and status dynamics, capture attempts |
| **D. Red-team tournaments** | Short, focused events: "capture the valley without breaking a rule" | invited teams | Exploits, each turned into a scenario and, where possible, a theorem |

Start with A and B: cheap, fast, and they teach us what C must contain.

## 3. Roles

| Role | Who | Goal |
|---|---|---|
| **Citizen** | most players | live well by their own measure: projects, status, family, leisure |
| **Drawn member of the Chamber** | citizens chosen by lot each season | renew or refuse AI mandates, decide on proposals, use AI advisers |
| **Navigator (AI administrator)** | humans playing the AI role, or LLM agents | run logistics, advise; some receive **secret instructions** (see below) |
| **Auditor** | 1–2 players | publish the AI decision share and warning signs |
| **Faction** | hidden, a few players | gain control while staying within the rules |

### The hidden-loyalty mechanic

Like social-deduction games, some Navigators (human or LLM) secretly serve a faction. The Chamber
must detect and remove them using only the Charter's tools: audits, multiple AI suppliers,
many-hands thresholds and the right to refuse renewal. This directly tests the Charter's weakest
point identified in the report: detecting secret loyalty.

## 4. No single winner

A game about Symbiocracy cannot have one leaderboard, so we use the Charter's own status design:

- **Valley outcome** (shared): basic layer held, capture index below threshold, people stayed.
- **Personal ladders** (many, separate): craft, science, care, teaching, red-team finds,
  deliberation quality. No global score. Recognition for *teaching* others counts most.
- **Faction outcome** (hidden): did they gain control? If yes, the Charter failed and that is a
  valuable result, not a loss.

## 5. Seasons and amendment loop

```
season N  →  logs + exploits + proposals
          →  maintainers turn exploits into scenarios (scenarios/), proposals into draft RFCs
          →  the next season runs with the amended rules (A/B: half the valleys old rules,
             half new — a real controlled comparison)
          →  results attached to the RFC; only then can it be merged into the Charter
```

Every season starts with a **shock** drawn from the failure table: an energy shortfall, a
supplier merger, a hostile neighbour, a wave of barter, a charismatic would-be leader.

## 6. Data and ethics

- Informed consent before playing; players can delete their data.
- Anonymous by default; published datasets are aggregated and stripped of free text unless the
  player opts in.
- No real money and no tradable tokens in the game — anything tradable would recreate money.
- Players are told when they talk to an LLM agent and when to a human, *after* the season (during
  the season it is part of the test, which they agree to in advance).
- Minors only in the tabletop format with a facilitator.

## 7. Engineering

- **Engine:** the same Rust crates. WASM build for format A and single-player; an authoritative
  Rust server (axum + websockets) for formats C and D, so clients cannot cheat the rules.
- **Logs:** every action as JSONL in the same trace format the Lean checker will validate (M2).
- **Exploit pipeline:** a found exploit is replayed in the engine; if confirmed it opens a GitHub
  issue with the trace and becomes a failing scenario until the Charter or the code is fixed.
- **Model comparison:** for every dilemma, store the human distribution next to the rule-agent and
  decision-model predictions; the gap is a calibration target.

## 8. Phases

| Phase | Deliverable | Depends on |
|---|---|---|
| G0 | Paper prototype + facilitator guide; 2–3 playtests with friends | M0 |
| G1 | "Dilemma of the day" mini-app, 30 dilemmas, comparison with decision models | M0, M3 decision layer |
| G2 | Tabletop kit + engine as referee; first public sessions | M1 |
| G3 | Online seasons with the hidden-loyalty mechanic | M2 |
| G4 | Red-team tournaments, amendment loop running end to end | G3 |
