# Formal specification (Lean 4)

Machine-checked core of Symbiocracy. It formalises sections 2–4 of
[`docs/core-model.md`](../docs/core-model.md). Lean core only (no Mathlib), toolchain in
`lean-toolchain`.

```bash
lake build
```

The build must succeed with no `sorry`, `admit` or new axioms (CI checks this). Both theorems
depend only on Lean's standard axioms `propext` and `Quot.sound`.

## Theorems

### `Symb.quota_bounded` — quotas cannot become wealth

```lean
theorem quota_bounded {p : QuotaParams} {q : Quota} (h : Reachable p q) :
    q.balance ≤ Bundle.smul p.lifetime p.issue
```

*In every state reachable by issuance and consumption, a person's quota balance is at most
`lifetime × issue`, component-wise (energy, compute, land).*

A quota is modelled as `lifetime` slots; slot `i` is what remains of the tranche expiring `i + 1`
ticks from now. A tick drops the expiring slot and appends the new tranche (which may be smaller
than nominal, e.g. in an energy shortfall). Consumption is any operation that only decreases slots,
so the theorem covers FIFO and every other consumption policy.

**There is no transfer operation.** The only operations on a quota are `tick` and `consume`, and
neither takes another person's quota as input. A transfer is not forbidden by a rule — it is not
expressible. Charter principle: *Common Heritage* / non-transferable expiring quotas.

### `Symb.mandate_sunset` — no perpetual AI mandate

```lean
theorem mandate_sunset (maxTerm : Nat) (history quiet : List MandateEvent)
    (hquiet : ∀ e ∈ quiet, e.accepted maxTerm = false) (_hlen : maxTerm ≤ quiet.length) :
    ¬ (runEvents maxTerm 0 ⟨0⟩ (history ++ quiet)).active (history.length + maxTerm)
```

*Whatever happened before, if no renewal is accepted for `maxTerm` ticks, the AI mandate is no
longer active.* A renewal is accepted only if the Sortition Chamber approved it and its term is
between 1 and `maxTerm`. Supporting lemmas: `run_quiet` (time passing alone never extends a
mandate) and `run_bound` (`expiresAt ≤ t + maxTerm` always). Charter principle: *Reversibility*.

## Not yet formalised

- Scarce-slot lottery and rotation (M1).
- Sortition chamber, branches, many-hands thresholds — theorem *no single actor can perform a
  critical action* (M2).
- Differential testing: the Rust simulator will export JSONL traces, and an executable checker
  built from this spec will validate every step (M2), as AWS does for Cedar.
