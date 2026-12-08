//! Free-atom electron densities for promolecular densities.
//!
//! Spherically averaged Hartree-Fock densities of the neutral atoms H to Ar,
//! fitted to `ρ(r) = Σ_i c_i exp(-r / ζ_i)` with three terms, from
//! E. R. Johnson, S. Keinan, P. Mori-Sánchez, J. Contreras-García,
//! A. J. Cohen and W. Yang, J. Am. Chem. Soc. 132, 6498 (2010), as
//! distributed with NCIPLOT (`src_nciplot_4.0/props.f90`).
//!
//! The fits target the valence region where molecular surfaces and
//! non-covalent interactions are drawn. They do not conserve the electron
//! count: integrated over all space they give between 0.80 and 1.36 times
//! the atomic number.

/// `(c_i, ζ_i)` for each of the three terms, indexed by atomic number - 1;
/// `c_i` in e/bohr³, `ζ_i` in bohr. Unused terms have `c_i = 0`.
pub const PROMOLECULAR_DENSITY_FITS: [[(f64, f64); 3]; 18] = [
    [(0.2815, 0.5288), (0.0, 1.0), (0.0, 1.0)],            // H
    [(2.437, 0.3379), (0.0, 1.0), (0.0, 1.0)],             // He
    [(11.84, 0.1912), (0.06332, 0.9992), (0.0, 1.0)],      // Li
    [(31.34, 0.1390), (0.3694, 0.6945), (0.0, 1.0)],       // Be
    [(67.82, 0.1059), (0.8527, 0.5300), (0.0, 1.0)],       // B
    [(120.2, 0.0884), (1.172, 0.5480), (0.0, 1.0)],        // C
    [(190.9, 0.0767), (2.247, 0.4532), (0.0, 1.0)],        // N
    [(289.5, 0.0669), (2.879, 0.3974), (0.0, 1.0)],        // O
    [(406.3, 0.0608), (3.049, 0.3994), (0.0, 1.0)],        // F
    [(561.3, 0.0549), (6.984, 0.3447), (0.0, 1.0)],        // Ne
    [(760.8, 0.0496), (22.42, 0.2511), (0.06358, 1.0236)], // Na
    [(1016.0, 0.0449), (37.17, 0.2150), (0.3331, 0.7753)], // Mg
    [(1319.0, 0.0411), (57.95, 0.1874), (0.8878, 0.5962)], // Al
    [(1658.0, 0.0382), (87.16, 0.1654), (0.7888, 0.6995)], // Si
    [(2042.0, 0.0358), (115.7, 0.1509), (1.465, 0.5851)],  // P
    [(2501.0, 0.0335), (158.0, 0.1369), (2.170, 0.5149)],  // S
    [(3024.0, 0.0315), (205.5, 0.1259), (3.369, 0.4974)],  // Cl
    [(3625.0, 0.0296), (260.0, 0.1168), (5.211, 0.4412)],  // Ar
];
