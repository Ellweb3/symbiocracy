import Symb.Bundle

/-!
# Personal quotas — the second contour

See `docs/core-model.md`, §3.

## Representation

A person's quotas are a list of exactly `lifetime` **slots**. Slot `i` holds what remains of the
tranche that expires `i + 1` ticks from now. This encodes the rules of the core model directly:

* one tranche is issued per tick (a new slot is appended at the end);
* a tranche lives `lifetime` ticks (the head slot is dropped at each tick: it expires);
* consumption may only *decrease* slots (FIFO or any other order — the theorem below holds for
  every consumption policy, which is stronger than FIFO).

## No transfer

The only operations on a quota are `tick` and `consume`. Neither takes a second person's quota as
input, and no operation increases a slot except issuance at a tick. A transfer between people is
therefore not expressible in this model — by construction, not by convention.
-/

namespace Symb

open Bundle

/-- Quota parameters: lifetime of a tranche (in ticks) and the equal per-tick issuance. -/
structure QuotaParams where
  lifetime : Nat
  issue : Bundle
  lifetime_pos : 0 < lifetime

/-- A person's quota: `lifetime` slots, slot `i` expiring `i + 1` ticks from now. -/
abbrev Quota := List Bundle

/-- Total balance of a quota. -/
def Quota.balance (q : Quota) : Bundle := Bundle.sum q

/-- One tick: the oldest tranche expires, a new tranche `new` is issued.
`new` may be smaller than the nominal issue (e.g. during an energy shortfall). -/
def Quota.tick (q : Quota) (new : Bundle) : Quota := q.tail ++ [new]

/-- Consumption: `q'` is obtained from `q` by decreasing slots (never increasing any). -/
inductive Shrinks : Quota → Quota → Prop
  | nil : Shrinks [] []
  | cons {a b : Bundle} {q q' : Quota} : b ≤ a → Shrinks q q' → Shrinks (a :: q) (b :: q')

/-- States reachable from the initial empty quota by ticks and consumption only. -/
inductive Reachable (p : QuotaParams) : Quota → Prop
  | init : Reachable p (List.replicate p.lifetime Bundle.zero)
  | tick {q : Quota} {new : Bundle} :
      Reachable p q → new ≤ p.issue → Reachable p (q.tick new)
  | consume {q q' : Quota} : Reachable p q → Shrinks q q' → Reachable p q'

namespace Shrinks

theorem length_eq {q q' : Quota} (h : Shrinks q q') : q'.length = q.length := by
  induction h with
  | nil => rfl
  | cons _ _ ih => simp [ih]

theorem mem_le {q q' : Quota} (h : Shrinks q q') : ∀ b' ∈ q', ∃ b ∈ q, b' ≤ b := by
  induction h with
  | nil => intro b' hb'; cases hb'
  | @cons a b q q' hab _ ih =>
    intro x hx
    cases hx with
    | head => exact ⟨a, List.mem_cons_self .., hab⟩
    | tail _ hx' =>
      obtain ⟨y, hy, hxy⟩ := ih x hx'
      exact ⟨y, List.mem_cons_of_mem _ hy, hxy⟩

/-- Consumption never increases the balance. -/
theorem balance_le {q q' : Quota} (h : Shrinks q q') : q'.balance ≤ q.balance := by
  induction h with
  | nil => exact Bundle.le_refl _
  | cons hab _ ih => exact Bundle.add_le_add hab ih

end Shrinks

/-- The inductive invariant: exactly `lifetime` slots, each at most the nominal issue. -/
def QuotaInv (p : QuotaParams) (q : Quota) : Prop :=
  q.length = p.lifetime ∧ ∀ b ∈ q, b ≤ p.issue

theorem reachable_inv {p : QuotaParams} {q : Quota} (h : Reachable p q) : QuotaInv p q := by
  induction h with
  | init =>
    refine ⟨List.length_replicate .., fun b hb => ?_⟩
    rw [List.eq_of_mem_replicate hb]
    exact Bundle.zero_le _
  | @tick q new _ hnew ih =>
    obtain ⟨hlen, hmem⟩ := ih
    refine ⟨?_, fun b hb => ?_⟩
    · have := p.lifetime_pos
      simp only [Quota.tick, List.length_append, List.length_tail, List.length_singleton, hlen]
      omega
    · simp only [Quota.tick, List.mem_append, List.mem_singleton] at hb
      rcases hb with hb | rfl
      · exact hmem b (List.mem_of_mem_tail hb)
      · exact hnew
  | consume _ hs ih =>
    obtain ⟨hlen, hmem⟩ := ih
    refine ⟨by rw [hs.length_eq, hlen], fun b hb => ?_⟩
    obtain ⟨c, hc, hbc⟩ := hs.mem_le b hb
    exact Bundle.le_trans hbc (hmem c hc)

/-- **Invariant Q (bounded holdings).** In every reachable state, a person's balance is at most
`lifetime · issue`, component-wise. Quotas cannot be accumulated into wealth. -/
theorem quota_bounded {p : QuotaParams} {q : Quota} (h : Reachable p q) :
    q.balance ≤ Bundle.smul p.lifetime p.issue := by
  obtain ⟨hlen, hmem⟩ := reachable_inv h
  have := Bundle.sum_le_smul q p.issue hmem
  rw [hlen] at this
  exact this

end Symb
