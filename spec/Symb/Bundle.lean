/-!
# Bundles of residual scarcities

See `docs/core-model.md`, §2. A bundle is a triple of energy (kWh), compute (GPU-hours) and land
(m²·days of use rights). Bundles are compared component-wise.
-/

namespace Symb

/-- A bundle of the three residual scarcities of a post-AGI economy. -/
structure Bundle where
  energy : Nat
  compute : Nat
  land : Nat
  deriving Repr, DecidableEq

namespace Bundle

/-- The empty bundle. -/
def zero : Bundle := ⟨0, 0, 0⟩

/-- Component-wise addition. -/
def add (a b : Bundle) : Bundle :=
  ⟨a.energy + b.energy, a.compute + b.compute, a.land + b.land⟩

instance : Add Bundle := ⟨add⟩

/-- Component-wise order: `a ≤ b` iff every component of `a` is at most that of `b`. -/
def le (a b : Bundle) : Prop :=
  a.energy ≤ b.energy ∧ a.compute ≤ b.compute ∧ a.land ≤ b.land

instance : LE Bundle := ⟨le⟩

/-- `n` copies of a bundle. -/
def smul (n : Nat) (b : Bundle) : Bundle :=
  ⟨n * b.energy, n * b.compute, n * b.land⟩

/-- Total of a list of bundles. -/
def sum : List Bundle → Bundle
  | [] => zero
  | b :: bs => b + sum bs

theorem le_def (a b : Bundle) :
    a ≤ b ↔ a.energy ≤ b.energy ∧ a.compute ≤ b.compute ∧ a.land ≤ b.land := Iff.rfl

@[simp] theorem add_energy (a b : Bundle) : (a + b).energy = a.energy + b.energy := rfl
@[simp] theorem add_compute (a b : Bundle) : (a + b).compute = a.compute + b.compute := rfl
@[simp] theorem add_land (a b : Bundle) : (a + b).land = a.land + b.land := rfl

theorem le_refl (a : Bundle) : a ≤ a := ⟨Nat.le_refl _, Nat.le_refl _, Nat.le_refl _⟩

theorem le_trans {a b c : Bundle} (h₁ : a ≤ b) (h₂ : b ≤ c) : a ≤ c :=
  ⟨Nat.le_trans h₁.1 h₂.1, Nat.le_trans h₁.2.1 h₂.2.1, Nat.le_trans h₁.2.2 h₂.2.2⟩

theorem zero_le (a : Bundle) : zero ≤ a := ⟨Nat.zero_le _, Nat.zero_le _, Nat.zero_le _⟩

theorem add_le_add {a b c d : Bundle} (h₁ : a ≤ c) (h₂ : b ≤ d) : a + b ≤ c + d :=
  ⟨Nat.add_le_add h₁.1 h₂.1, Nat.add_le_add h₁.2.1 h₂.2.1, Nat.add_le_add h₁.2.2 h₂.2.2⟩

theorem smul_succ (n : Nat) (b : Bundle) : smul (n + 1) b = b + smul n b := by
  simp only [smul, Nat.succ_mul]
  show (⟨_, _, _⟩ : Bundle) = ⟨_, _, _⟩
  simp only [Nat.add_comm]

/-- If every element of a list is at most `c`, the total is at most `length · c`. -/
theorem sum_le_smul (l : List Bundle) (c : Bundle) (h : ∀ b ∈ l, b ≤ c) :
    sum l ≤ smul l.length c := by
  induction l with
  | nil => exact zero_le _
  | cons b bs ih =>
    rw [List.length_cons, smul_succ]
    exact add_le_add (h b (List.mem_cons_self ..)) (ih fun x hx => h x (List.mem_cons_of_mem _ hx))

end Bundle
end Symb
