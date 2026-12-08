//! Slater's rules for orbital screening constants and effective principal
//! quantum numbers.
//!
//! J. C. Slater, "Atomic Shielding Constants", Phys. Rev. 36, 57 (1930).
//!
//! Electrons are grouped as `[1s] [2s,2p] [3s,3p] [3d] [4s,4p] [4d] [4f]
//! [5s,5p] [5d] ...`. The screening of one electron is the sum of the
//! contributions of all other electrons, and its effective nuclear charge is
//! `Z - screening`. Together with the effective principal quantum number
//! `n*` this defines a Slater-type orbital with exponent `(Z - s) / n*`.

/// Screening by each other electron in the same group, except in `1s`.
pub const SLATER_SAME_GROUP: f64 = 0.35;

/// Screening by the other electron in the `1s` group.
pub const SLATER_SAME_GROUP_1S: f64 = 0.30;

/// Screening of an `s` or `p` electron by each electron with principal
/// quantum number one lower.
pub const SLATER_NEXT_INNER_SHELL: f64 = 0.85;

/// Screening by each electron further in: for `s` and `p` electrons, those
/// two or more shells lower; for `d` and `f` electrons, every group to the
/// left of their own.
pub const SLATER_DEEP_INNER: f64 = 1.00;

/// Effective principal quantum number `n*`, indexed by `n - 1`. Slater gives
/// values for `n = 1` to `6`; the entry for `n = 7` repeats the `n = 6`
/// value, as his paper defines nothing beyond it.
pub const SLATER_EFFECTIVE_N: [f64; 7] = [1.0, 2.0, 3.0, 3.7, 4.0, 4.2, 4.2];
