# Core model v0 (milestone M0)

This document is the **single source of truth** for the minimal state machine that both
implementations follow:

- `spec/` — Lean 4 formalisation (definitions + machine-checked theorems)
- `sim/`  — Rust simulator (executable, seeded, stochastic)

If the two disagree, this document decides, and the disagreement is a bug.
Later milestones extend the model; every extension must update this file first.

## 1. Time

Discrete ticks `t : Nat`, starting at `0`. One tick = one *period* (think: one month).

## 2. Resource units

The residual scarcities of a post-AGI economy (see Charter, "Economic layer"):

| Unit | Meaning | Rust type | Lean type |
|---|---|---|---|
| `energy` | kilowatt-hours | `u64` | `Nat` |
| `compute` | GPU-hours | `u64` | `Nat` |
| `land` | m²·days of use rights | `u64` | `Nat` |

A `Bundle` is a triple `(energy, compute, land)`. Bundles add and subtract component-wise;
subtraction is only defined when every component is sufficient (`b ≤ a`).

## 3. Personal quotas (second contour)

Parameters:

- `issue : Bundle` — equal issuance per adult per tick.
- `lifetime : Nat` (≥ 1) — number of ticks a tranche stays valid.

Each person holds a list of **tranches** `(amount : Bundle, expires_at : Nat)`.

Rules:

1. **Issue.** At each tick `t`, every person receives exactly one tranche `(issue, t + lifetime)`.
2. **Expire.** At the start of tick `t`, every tranche with `expires_at ≤ t` is removed.
3. **Consume.** A person may consume a bundle `c` if their total balance covers it. Consumption
   draws from the tranches that expire soonest first (FIFO by `expires_at`).
4. **No transfer.** There is *no* action that moves quota between people. Quotas cannot be lent,
   gifted, sold, pooled into capital, or inherited. (Voluntary pooling into shared projects is a
   later milestone and will be modelled as *joint consumption*, never as transfer.)

**Invariant Q (bounded holdings).** For every reachable state and every person `p`:

```
balance(p) ≤ lifetime · issue      (component-wise)
```

Intuition: at most `lifetime` live tranches exist, each at most `issue`. This is the formal
content of "quotas cannot be accumulated into wealth".

## 4. AI mandates (sunset clause)

Parameters:

- `max_term : Nat` (≥ 1) — the longest term a single renewal may grant.

An AI system exercising public authority holds a **mandate** `(ai : AiId, expires_at : Nat)`.

Rules:

1. A mandate is **active** at tick `t` iff `t < expires_at`.
2. **Renew.** `renew(ai, term)` is accepted only if
   - `1 ≤ term ≤ max_term`, and
   - the renewal is approved by the Sortition Chamber (in M0: a boolean `approved` supplied by the
     governance layer; the chamber model itself comes in M2).
   On acceptance: `expires_at := t + term`.
3. Nothing else extends a mandate. Time passing never extends it.

**Theorem S (sunset).** If no accepted renewal happens in ticks `t₀ … t₀ + max_term`, then the
mandate is inactive at tick `t₀ + max_term`. In particular, no mandate is ever perpetual.

## 5. Scarce slots (third contour) — Rust only in M0

Indivisible positional goods (e.g. a seaside house) are allocated as **use-rights for a fixed
term**, never owned.

- Each slot has a `term` (ticks). When it is free, a **weighted lottery** among applicants picks the
  next holder. Weight = `1 + waiting_ticks / wait_scale` (waiting time increases chances; it never
  guarantees them).
- When the term ends the slot returns to the lottery (rotation). The previous holder re-enters the
  queue with waiting time 0.

Statistical property tested in Rust: over many seeds, every persistent applicant eventually gets
the slot; no applicant holds a slot longer than `term` at a time.

## 6. Shocks (chaos layer) — Rust only in M0

- `EnergyShortfall { from, to, factor }` — between ticks `from` and `to` the *energy* component of
  issuance is multiplied by `factor ∈ [0, 1]`. Invariant Q still holds (issuance only shrinks).
- `BarterAttempt { rate }` — each tick a fraction `rate` of people *try* to trade quota. Because no
  transfer action exists, the attempt must be rejected and logged. The stress test passes iff no
  balance ever increases except through issuance.

## 7. Metrics (M0)

- `gini_consumption` — Gini coefficient of total consumption per person over the run.
- `max_balance_ratio` — max over persons and ticks of `balance / (lifetime · issue)`
  (must stay ≤ 1, per Invariant Q).
- `slot_max_wait` — longest wait of any applicant for a scarce slot.
- `rejected_transfers` — count of rejected barter attempts.

## 8. Correspondence checklist

| Concept | Lean | Rust |
|---|---|---|
| Bundle | `Symb.Bundle` | `symb_core::Bundle` |
| Tranche / quotas | `Symb.Quota` (as `lifetime` slots, see `spec/README.md`) | `symb_core::quota` (re-exported by `symb_econ`) |
| Invariant Q | `Symb.quota_bounded` (theorem) | `proptest` + scenario test |
| Mandate / renew | `Symb.Mandate`, `Symb.runEvents` | `symb_core::mandate` (re-exported by `symb_gov`) |
| Theorem S | `Symb.mandate_sunset` (theorem) | `proptest` |
| Lottery | — (M1) | `symb_core::lottery` (re-exported by `symb_econ`) |

## 6. Sortition (chamber by lot)

A chamber of `k` members is drawn uniformly without replacement from `n` citizens
(`symb_core::sortition::draw`). A faction of size `f` gets a hypergeometric number of seats;
`capture_probability(n, f, k, m)` is the exact probability of holding at least `m` seats.
Thresholds: simple majority `k/2 + 1`, two thirds `⌈2k/3⌉` for critical decisions.
Example (n = 300, k = 15): a 20% faction captures a majority with p ≈ 0.33%, a 35% faction
with p ≈ 10.7% (majority) or ≈ 1.1% (two thirds).
