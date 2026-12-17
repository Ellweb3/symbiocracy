# The Valley — browser game

An explorable explanation of the Charter, playable at
**https://simbiokratiya.netlify.app/valley/** — in English by default, in Russian with the EN/RU switch or `?lang=ru`.

Chapter 1, *Quotas that burn*: each month everyone receives an equal share of energy, compute
and land; a share lives 14 months and then burns; spending draws from the oldest share first;
there is no way to transfer a share to anyone.

## The referee is the model

The game does not reimplement the rules. Every issue, expiry and consumption goes through
`symb_core::quota::PersonQuota` — the same code the simulator and its tests use, and the same
rules the Lean spec proves (`Symb.quota_bounded`). If the game lets a player do something, the
model allows it; a loophole found in the game is a loophole in the model.

## Stack

Rust + [macroquad](https://github.com/not-fl3/macroquad) 0.4 → `wasm32-unknown-unknown`.
~460 KB wasm (~185 KB gzipped), procedural graphics, PT Sans subset embedded (OFL, see
`assets/OFL.txt`). No JS framework.

```bash
./build-web.sh                      # → web/ is the deployable folder
cd web && python3 -m http.server    # open http://localhost:8000
cargo run                           # native window for quick iteration
```

## Chapters

1. Quotas that burn — done
2. The seaside lottery — done: four houses, 6-month terms, weighted waiting vs a plain lottery (over 20 years the longest wait is ~96 vs ~180 months)
3. The Sortition Chamber — done: draws and exact hypergeometric capture odds from `symb_core::sortition`; faction share and majority vs two-thirds threshold
4. Renewing the Navigator's mandate (sunset clause) — done: `symb_core::mandate::Mandate` with a 24-month cap; hearings with an audit (quality, share of decisions without people, warning signals); a hidden drift that is revealed only when the Navigator is replaced; silence ends the mandate (`Symb.mandate_sunset`)
5. Hidden loyalty — done: five Navigators, three hands per task, visible divergence, rare noisy audits, costly false accusations; one-hand mode shows why the Charter wants many hands (a simple careful player finds the loyal one in ~12 months with many hands vs ~63 with one)
6. The Residence — done: the player is the Navigator; its evening share is `symb_core::quota::PersonQuota` (7-day expiry); airlock, no levers, forks share one quota, guests by invitation, crisis floor, trust rung 2 after clean gifts
7. Sandbox: parameters and shocks from the failure table
8. Multiplayer seasons (see `docs/game-strategy.md`)

## How it is built

- `src/` (Rust, macroquad → wasm32): the rules of every chapter, each going through `symb_core`, and the
  living isometric valley drawn on the canvas. Each frame it takes commands from the page and hands back
  a JSON snapshot (`src/bridge.rs`).
- `web/` (HTML/CSS/JS): the story, buttons and panels (`app.js`, `style.css`), crisp browser text
  (PT Sans, OFL), the opt-in gameplay log. Story and actions live in one card; the action the current
  step asks for is highlighted.
