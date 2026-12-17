//! `Bundle` — the three-component resource vector.
//!
//! Corresponds to **§2 Resource units** in `docs/core-model.md`.

use serde::{Deserialize, Serialize};

/// A triple `(energy, compute, land)` representing resource quantities.
///
/// All arithmetic is component-wise. Subtraction is only defined when every
/// component satisfies `b ≤ a` (checked via [`Bundle::checked_sub`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bundle {
    pub energy: u64,
    pub compute: u64,
    pub land: u64,
}

impl Bundle {
    /// The zero bundle.
    pub const ZERO: Bundle = Bundle {
        energy: 0,
        compute: 0,
        land: 0,
    };

    /// Constructor.
    #[inline]
    pub const fn new(energy: u64, compute: u64, land: u64) -> Self {
        Self {
            energy,
            compute,
            land,
        }
    }

    /// Component-wise `self ≤ rhs`.
    #[inline]
    pub fn le(self, rhs: Bundle) -> bool {
        self.energy <= rhs.energy && self.compute <= rhs.compute && self.land <= rhs.land
    }

    /// Component-wise addition, returning `None` on overflow.
    pub fn checked_add(self, rhs: Bundle) -> Option<Bundle> {
        Some(Bundle {
            energy: self.energy.checked_add(rhs.energy)?,
            compute: self.compute.checked_add(rhs.compute)?,
            land: self.land.checked_add(rhs.land)?,
        })
    }

    /// Component-wise subtraction; returns `None` unless `rhs ≤ self`.
    pub fn checked_sub(self, rhs: Bundle) -> Option<Bundle> {
        if !rhs.le(self) {
            return None;
        }
        Some(Bundle {
            energy: self.energy - rhs.energy,
            compute: self.compute - rhs.compute,
            land: self.land - rhs.land,
        })
    }

    /// Saturating component-wise multiplication by a scalar.
    pub fn saturating_mul(self, scalar: u64) -> Bundle {
        Bundle {
            energy: self.energy.saturating_mul(scalar),
            compute: self.compute.saturating_mul(scalar),
            land: self.land.saturating_mul(scalar),
        }
    }

    /// Scale each component by a floating-point factor (floor).
    pub fn scale_f64(self, factor: f64) -> Bundle {
        Bundle {
            energy: (self.energy as f64 * factor) as u64,
            compute: (self.compute as f64 * factor) as u64,
            land: (self.land as f64 * factor) as u64,
        }
    }

    /// Component-wise maximum.
    pub fn max_components(self, rhs: Bundle) -> Bundle {
        Bundle {
            energy: self.energy.max(rhs.energy),
            compute: self.compute.max(rhs.compute),
            land: self.land.max(rhs.land),
        }
    }

    /// True iff all components are zero.
    pub fn is_zero(self) -> bool {
        self.energy == 0 && self.compute == 0 && self.land == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_component_wise() {
        let a = Bundle::new(10, 5, 100);
        let b = Bundle::new(10, 5, 100);
        assert!(b.le(a));
        assert!(Bundle::new(1, 1, 1).le(a));
        assert!(!Bundle::new(11, 5, 100).le(a));
    }

    #[test]
    fn checked_sub_requires_le() {
        let a = Bundle::new(10, 5, 100);
        assert!(a.checked_sub(Bundle::new(5, 5, 50)).is_some());
        assert!(a.checked_sub(Bundle::new(11, 5, 100)).is_none());
    }

    #[test]
    fn checked_add_overflow() {
        let big = Bundle::new(u64::MAX, 0, 0);
        assert!(big.checked_add(Bundle::new(1, 0, 0)).is_none());
    }

    #[test]
    fn scale_f64_floor() {
        let b = Bundle::new(100, 10, 1000);
        let s = b.scale_f64(0.33);
        assert_eq!(s.energy, 33);
        assert_eq!(s.compute, 3);
        assert_eq!(s.land, 330);
    }
}
