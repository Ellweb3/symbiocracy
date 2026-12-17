/-!
# AI mandates and the sunset clause

See `docs/core-model.md`, §4. An AI system exercising public authority holds a mandate that is
active while the current tick is before its expiry. Only an *accepted* renewal extends it:
approved by the Sortition Chamber and with a term between `1` and `maxTerm`.
-/

namespace Symb

/-- A mandate, characterised by the tick at which it expires. -/
structure Mandate where
  expiresAt : Nat
  deriving Repr, DecidableEq

/-- A mandate is active at tick `t` iff `t < expiresAt`. -/
def Mandate.active (m : Mandate) (t : Nat) : Prop := t < m.expiresAt

/-- What can happen to a mandate during one tick. -/
inductive MandateEvent
  /-- Nothing: time passes. -/
  | wait
  /-- A renewal request with a term, and whether the chamber approved it. -/
  | renew (term : Nat) (approved : Bool)
  deriving Repr, DecidableEq

/-- A renewal is accepted iff approved and `1 ≤ term ≤ maxTerm`. -/
def MandateEvent.accepted (maxTerm : Nat) : MandateEvent → Bool
  | .wait => false
  | .renew term approved => approved && decide (1 ≤ term) && decide (term ≤ maxTerm)

/-- The term carried by an event (0 for `wait`). -/
def MandateEvent.term : MandateEvent → Nat
  | .wait => 0
  | .renew term _ => term

/-- Apply one event at tick `t`. Only an accepted renewal changes the mandate. -/
def applyEvent (maxTerm t : Nat) (m : Mandate) (e : MandateEvent) : Mandate :=
  if e.accepted maxTerm then ⟨t + e.term⟩ else m

/-- Run a sequence of events, the `i`-th one happening at tick `t + i`. -/
def runEvents (maxTerm : Nat) : Nat → Mandate → List MandateEvent → Mandate
  | _, m, [] => m
  | t, m, e :: es => runEvents maxTerm (t + 1) (applyEvent maxTerm t m e) es

theorem accepted_term_le {maxTerm : Nat} {e : MandateEvent} (h : e.accepted maxTerm = true) :
    e.term ≤ maxTerm := by
  cases e with
  | wait => simp [MandateEvent.accepted] at h
  | renew term approved =>
    simp [MandateEvent.accepted] at h
    simp only [MandateEvent.term]
    omega

/-- Time passing alone never extends a mandate: a run with no accepted renewal leaves it unchanged. -/
theorem run_quiet (maxTerm : Nat) :
    ∀ (t : Nat) (m : Mandate) (es : List MandateEvent),
      (∀ e ∈ es, e.accepted maxTerm = false) → runEvents maxTerm t m es = m := by
  intro t m es
  induction es generalizing t with
  | nil => intro _; rfl
  | cons e es ih =>
    intro h
    have he : e.accepted maxTerm = false := h e (List.mem_cons_self ..)
    simp only [runEvents, applyEvent, he]
    exact ih (t + 1) fun x hx => h x (List.mem_cons_of_mem _ hx)

/-- The bound `expiresAt ≤ t + maxTerm` is preserved by any run. -/
theorem run_bound (maxTerm : Nat) :
    ∀ (t : Nat) (m : Mandate) (es : List MandateEvent),
      m.expiresAt ≤ t + maxTerm →
        (runEvents maxTerm t m es).expiresAt ≤ t + es.length + maxTerm := by
  intro t m es
  induction es generalizing t m with
  | nil => intro h; simpa [runEvents] using h
  | cons e es ih =>
    intro h
    simp only [runEvents, List.length_cons]
    have step : (applyEvent maxTerm t m e).expiresAt ≤ (t + 1) + maxTerm := by
      unfold applyEvent
      split
      · rename_i hacc
        have := accepted_term_le hacc
        show t + e.term ≤ t + 1 + maxTerm
        omega
      · omega
    have := ih (t + 1) _ step
    omega

/-- Running two event lists in a row is the same as running their concatenation. -/
theorem run_append (maxTerm : Nat) :
    ∀ (xs ys : List MandateEvent) (t : Nat) (m : Mandate),
      runEvents maxTerm t m (xs ++ ys) =
        runEvents maxTerm (t + xs.length) (runEvents maxTerm t m xs) ys := by
  intro xs ys
  induction xs with
  | nil => intro t m; rfl
  | cons e es ih =>
    intro t m
    simp only [List.cons_append, runEvents, List.length_cons]
    rw [ih]
    congr 1
    omega

/-- **Theorem S (sunset).** Take any history of events starting from a never-granted mandate at
tick 0. If afterwards no renewal is accepted for at least `maxTerm` ticks, the mandate is inactive
`maxTerm` ticks after the history ends. No mandate is ever perpetual: humans must actively renew it. -/
theorem mandate_sunset (maxTerm : Nat) (history quiet : List MandateEvent)
    (hquiet : ∀ e ∈ quiet, e.accepted maxTerm = false) (_hlen : maxTerm ≤ quiet.length) :
    ¬ (runEvents maxTerm 0 ⟨0⟩ (history ++ quiet)).active (history.length + maxTerm) := by
  have hb := run_bound maxTerm 0 ⟨0⟩ history (by simp)
  rw [run_append, run_quiet maxTerm _ _ _ hquiet]
  unfold Mandate.active
  omega

end Symb
