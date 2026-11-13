// Physical constants, CODATA 2018. The ones CODATA defines as products of
// exact constants are computed from them here rather than typed in.
// <https://www.physics.nist.gov/cgi-bin/cuu/Value?eshbar|search_for=elecmag_in!>
// Physicochemical constants
// <https://www.physics.nist.gov/cgi-bin/cuu/Value?na|search_for=physchem_in!>
pub const AVOGADRO_PER_MOL: f64 = 6.022_140_76e23; // mol^-1
pub const BOLTZMANN_J_PER_K: f64 = 1.380_649e-23; // J K^-1
pub const GAS_CONSTANT_J_PER_MOL_K: f64 = 8.314_462_618_153_24; // J K^-1 mol^-1
pub const MOLAR_VOLUME_M3_PER_MOL: f64 = GAS_CONSTANT_J_PER_MOL_K * ZERO_CELSIUS_K / ATMOSPHERE_PA; // m^3 mol^-1 (ideal gas at 0°C and 1 atm)
pub const MOLAR_MASS_KG_PER_MOL: f64 = 0.999_999_999_65e-3; // kg mol^-1
pub const MOLAR_PLANCK_J_S_PER_MOL: f64 = AVOGADRO_PER_MOL * PLANCK_J_S; // J s mol^-1
pub const AMU_KG: f64 = 1.660_539_066_60e-27; // kg

// Atomic constants
// <https:// www.physics.nist.gov/cgi-bin/cuu/Value?bohrrada0|search_for=atomnuc!>
pub const HARTREE_J: f64 = 4.359_744_722_207_1e-18; // J
pub const HARTREE_EV: f64 = 27.211_386_245_988; // eV
pub const BOHR_MAGNETON_J_PER_T: f64 = 9.274_010_078_3e-24; // J T^-1
/// Bohr radius in angstroms, using the same CODATA value as `BOHR_RADIUS_M`.
pub const BOHR_RADIUS_ANGSTROM: f64 = 0.529_177_210_903;
pub const BOHR_RADIUS_M: f64 = 5.291_772_109_03e-11; // m
pub const NEUTRON_MASS_KG: f64 = 1.674_927_498_04e-27; // kg
pub const NEUTRON_MASS_AMU: f64 = NEUTRON_MASS_KG / AMU_KG;
pub const PROTON_MASS_KG: f64 = 1.672_621_923_69e-27; // kg
pub const PROTON_MASS_AMU: f64 = PROTON_MASS_KG / AMU_KG;
pub const ELECTRON_MASS_KG: f64 = 9.109_383_701_5e-31; // kg
pub const ELECTRON_MASS_AMU: f64 = ELECTRON_MASS_KG / AMU_KG;
pub const FINE_STRUCTURE: f64 = 7.297_352_569_3e-3; // dimensionless
pub const RYDBERG_PER_M: f64 = 10_973_731.568_160; // m^-1

// Fundamental physical constants
// <https:// physics.nist.gov/cgi-bin/cuu/Value?c|search_for=universal_in!>
pub const PLANCK_J_S: f64 = 6.626_070_15e-34; // J s
pub const HBAR_J_S: f64 = PLANCK_J_S / (2.0 * std::f64::consts::PI); // J s (reduced Planck constant)
pub const PLANCK_LENGTH_M: f64 = 1.616255e-35; // m
pub const PLANCK_MASS_KG: f64 = 2.176434e-8; // kg
pub const PLANCK_TIME_S: f64 = 5.391247e-44; // s
pub const SPEED_OF_LIGHT_M_PER_S: f64 = 299_792_458.0; // m s^-1
pub const VACUUM_PERMITTIVITY_F_PER_M: f64 = 8.854_187_812_8e-12; // F m^-1
pub const VACUUM_PERMEABILITY_N_PER_A2: f64 = 1.256_637_062_12e-6; // N A^-2
pub const STANDARD_GRAVITY_M_PER_S2: f64 = 9.806_65; // m s^-2
pub const ELEMENTARY_CHARGE_C: f64 = 1.602_176_634e-19; // C
pub const ELECTRON_VOLT_J: f64 = 1.602_176_634e-19; // J
pub const FARADAY_C_PER_MOL: f64 = 96_485.332_12; // C mol^-1
pub const COULOMB_N_M2_PER_C2: f64 =
    1.0 / (4.0 * std::f64::consts::PI * VACUUM_PERMITTIVITY_F_PER_M); // N m^2 C^-2 (Coulomb's constant)
pub const CALORIE_J: f64 = 4.184; // J
pub const ATMOSPHERE_PA: f64 = 101_325.0; // Pa
pub const ZERO_CELSIUS_K: f64 = 273.15; // K
pub const ANGSTROM_M: f64 = 1e-10; // m
pub const STEFAN_BOLTZMANN_W_PER_M2_K4: f64 = 5.670_374_419e-8; // W m^-2 K^-4
pub const NUCLEAR_MAGNETON_J_PER_T: f64 = 5.050_783_746_1e-27; // J T^-1
pub const HARTREE_KJ_PER_MOL: f64 = HARTREE_J * AVOGADRO_PER_MOL * 1e-3; // kJ mol^-1
pub const HARTREE_KCAL_PER_MOL: f64 = HARTREE_KJ_PER_MOL / CALORIE_J; // kcal mol^-1
pub const ELECTRON_VOLT_KJ_PER_MOL: f64 = ELECTRON_VOLT_J * AVOGADRO_PER_MOL * 1e-3; // kJ mol^-1
pub const ELECTRON_VOLT_KCAL_PER_MOL: f64 = ELECTRON_VOLT_KJ_PER_MOL / CALORIE_J; // kcal mol^-1

// The values are taken from: <https:// physics.nist.gov/cgi-bin/Compositions/stand_alone.pl?ele=&isotype=some
// The padding is necessary to make the array index match the atomic number
// Some elements are not stable and therefore do not have a standard atomic weight
pub const STANDARD_ATOMIC_WEIGHTS: [Option<f64>; 119] = [
    None,               // Dummy value
    Some(1.007975),     // H
    Some(4.002602),     // He
    Some(6.9675),       // Li
    Some(9.0121831),    // Be
    Some(10.8135),      // B
    Some(12.0106),      // C
    Some(14.006855),    // N
    Some(15.9994),      // O
    Some(18.998403163), // F
    Some(20.1797),      // Ne
    Some(22.98976928),  // Na
    Some(24.3055),      // Mg
    Some(26.9815385),   // Al
    Some(28.085),       // Si
    Some(30.973761998), // P
    Some(32.0675),      // S
    Some(35.4515),      // Cl
    Some(39.948),       // Ar
    Some(39.0983),      // K
    Some(40.078),       // Ca
    Some(44.955908),    // Sc
    Some(47.867),       // Ti
    Some(50.9415),      // V
    Some(51.9961),      // Cr
    Some(54.938044),    // Mn
    Some(55.845),       // Fe
    Some(58.933194),    // Co
    Some(58.6934),      // Ni
    Some(63.546),       // Cu
    Some(65.38),        // Zn
    Some(69.723),       // Ga
    Some(72.63),        // Ge
    Some(74.921595),    // As
    Some(78.971),       // Se
    Some(79.904),       // Br
    Some(83.798),       // Kr
    Some(85.4678),      // Rb
    Some(87.62),        // Sr
    Some(88.90584),     // Y
    Some(91.224),       // Zr
    Some(92.90637),     // Nb
    Some(95.95),        // Mo
    Some(98.0),         // Tc
    Some(101.07),       // Ru
    Some(102.9055),     // Rh
    Some(106.42),       // Pd
    Some(107.8682),     // Ag
    Some(112.414),      // Cd
    Some(114.818),      // In
    Some(118.71),       // Sn
    Some(121.76),       // Sb
    Some(127.6),        // Te
    Some(126.90447),    // I
    Some(131.293),      // Xe
    Some(132.90545196), // Cs
    Some(137.327),      // Ba
    Some(138.90547),    // La
    Some(140.116),      // Ce
    Some(140.90766),    // Pr
    Some(144.242),      // Nd
    Some(145.0),        // Pm
    Some(150.36),       // Sm
    Some(151.964),      // Eu
    Some(157.25),       // Gd
    Some(158.92535),    // Tb
    Some(162.5),        // Dy
    Some(164.93033),    // Ho
    Some(167.259),      // Er
    Some(168.93422),    // Tm
    Some(173.054),      // Yb
    Some(174.9668),     // Lu
    Some(178.49),       // Hf
    Some(180.94788),    // Ta
    Some(183.84),       // W
    Some(186.207),      // Re
    Some(190.23),       // Os
    Some(192.217),      // Ir
    Some(195.084),      // Pt
    Some(196.966569),   // Au
    Some(200.592),      // Hg
    Some(204.3835),     // Tl
    Some(207.2),        // Pb
    Some(208.9804),     // Bi
    Some(209.0),        // Po
    Some(210.0),        // At
    Some(222.0),        // Rn
    Some(223.0),        // Fr
    Some(226.0),        // Ra
    Some(227.0),        // Ac
    Some(232.0377),     // Th
    Some(231.03588),    // Pa
    Some(238.02891),    // U
    Some(237.0),        // Np
    Some(244.0),        // Pu
    None,               // Am
    None,               // Cm
    None,               // Bk
    None,               // Cf
    None,               // Es
    None,               // Fm
    None,               // Md
    None,               // No
    None,               // Lr
    None,               // Rf
    None,               // Db
    None,               // Sg
    None,               // Bh
    None,               // Hs
    None,               // Mt
    None,               // Ds
    None,               // Rg
    None,               // Cn
    None,               // Nh
    None,               // Fl
    None,               // Mc
    None,               // Lv
    None,               // Ts
    None,               // Og
];

// This array represent the covalent radii of the elements in angstroms (Å) only single bond radii are used as they are the largest and therefore most restrictive
// The values up to Cm are Cordero et al., Dalton Trans. 2008, 2832: <https://doi.org/10.1039/b801115j>
// (sp3 carbon, low-spin Mn, Fe and Co). From Bk on they are Pyykkö & Atsumi's single-bond radii,
// Chem. Eur. J. 2009, 15, 186: <https://doi.org/10.1002/chem.200800987>
pub const COVALENT_RADII: [f64; 119] = [
    0.0,  // Dummy value
    0.31, // H
    0.28, // HE
    1.28, // LI
    0.96, // BE
    0.84, // B
    0.76, // C
    0.71, // N
    0.66, // O
    0.57, // F
    0.58, // NE
    1.66, // NA
    1.41, // MG
    1.21, // AL
    1.11, // SI
    1.07, // P
    1.05, // S
    1.02, // CL
    1.06, // AR
    2.03, // K
    1.76, // CA
    1.70, // SC
    1.60, // TI
    1.53, // V
    1.39, // CR
    1.39, // MN
    1.32, // FE
    1.26, // CO
    1.24, // NI
    1.32, // CU
    1.22, // ZN
    1.22, // GA
    1.20, // GE
    1.19, // AS
    1.20, // SE
    1.20, // BR
    1.16, // KR
    2.20, // RB
    1.95, // SR
    1.90, // Y
    1.75, // ZR
    1.64, // NB
    1.54, // MO
    1.47, // TC
    1.46, // RU
    1.42, // RH
    1.39, // PD
    1.45, // AG
    1.44, // CD
    1.42, // IN
    1.39, // SN
    1.39, // SB
    1.38, // TE
    1.39, // I
    1.40, // XE
    2.44, // CS
    2.15, // BA
    2.07, // LA
    2.04, // CE
    2.03, // PR
    2.01, // ND
    1.99, // PM
    1.98, // SM
    1.98, // EU
    1.96, // GD
    1.94, // TB
    1.92, // DY
    1.92, // HO
    1.89, // ER
    1.90, // TM
    1.87, // YB
    1.87, // LU
    1.75, // HF
    1.70, // TA
    1.62, // W
    1.51, // RE
    1.44, // OS
    1.41, // IR
    1.36, // PT
    1.36, // AU
    1.32, // HG
    1.45, // TL
    1.46, // PB
    1.48, // BI
    1.40, // PO
    1.50, // AT
    1.50, // RN
    2.60, // FR
    2.21, // RA
    2.15, // AC
    2.06, // TH
    2.00, // PA
    1.96, // U
    1.90, // NP
    1.87, // PU
    1.80, // AM
    1.69, // CM
    1.68, // BK
    1.68, // CF
    1.65, // ES
    1.67, // FM
    1.73, // MD
    1.76, // NO
    1.61, // LR
    1.57, // RF
    1.49, // DB
    1.43, // SG
    1.41, // BH
    1.34, // HS
    1.29, // MT
    1.28, // DS
    1.21, // RG
    1.22, // CN
    1.36, // NH
    1.43, // FL
    1.62, // MC
    1.75, // LV
    1.65, // TS
    1.57, // OG
];

// The following values were taken from rdkit and are subject to change
// Source: <https://raw.githubusercontent.com/rdkit/rdkit/9e1dbd2f336b8c381d4e7ef8d8ce8b9641ec3bc8/Code/GraphMol/atomic_data.cpp>
pub const VALENCIES: [Option<[Option<i8>; 4]>; 119] = [
    None,                                       //Padding
    Some([Some(1), None, None, None]),          //H
    Some([Some(0), None, None, None]),          //HE
    Some([Some(1), Some(-1), None, None]),      //LI
    Some([Some(2), None, None, None]),          //BE
    Some([Some(3), None, None, None]),          //B
    Some([Some(4), None, None, None]),          //C
    Some([Some(3), None, None, None]),          //N
    Some([Some(2), None, None, None]),          //O
    Some([Some(1), None, None, None]),          //F
    Some([Some(0), None, None, None]),          //NE
    Some([Some(1), Some(-1), None, None]),      //NA
    Some([Some(2), Some(-1), None, None]),      //MG
    Some([Some(3), Some(6), None, None]),       //AL
    Some([Some(4), Some(6), None, None]),       //SI
    Some([Some(3), Some(5), Some(7), None]),    //P
    Some([Some(2), Some(4), Some(6), None]),    //S
    Some([Some(1), None, None, None]),          //CL
    Some([Some(0), None, None, None]),          //AR
    Some([Some(1), Some(-1), None, None]),      //K
    Some([Some(2), Some(-1), None, None]),      //CA
    None,                                       //SC
    None,                                       //TI
    None,                                       //V
    None,                                       //CR
    None,                                       //MN
    None,                                       //FE
    None,                                       //CO
    None,                                       //NI
    None,                                       //CU
    None,                                       //ZN
    Some([Some(3), None, None, None]),          //GA
    Some([Some(4), None, None, None]),          //GE
    Some([Some(3), Some(5), Some(7), None]),    //AS
    Some([Some(2), Some(4), Some(6), None]),    //SE
    Some([Some(1), None, None, None]),          //BR
    Some([Some(0), None, None, None]),          //KR
    Some([Some(1), None, None, None]),          //RB
    Some([Some(2), Some(-1), None, None]),      //SR
    None,                                       //Y
    None,                                       //ZR
    None,                                       //NB
    None,                                       //MO
    None,                                       //TC
    None,                                       //RU
    None,                                       //RH
    None,                                       //PD
    None,                                       //AG
    None,                                       //CD
    Some([Some(3), None, None, None]),          //IN
    Some([Some(2), Some(4), None, None]),       //SN
    Some([Some(3), Some(5), Some(7), None]),    //SB
    Some([Some(2), Some(4), Some(6), None]),    //TE
    Some([Some(1), Some(3), Some(5), None]),    //I
    Some([Some(0), Some(2), Some(4), Some(6)]), //XE
    Some([Some(1), None, None, None]),          //CS
    Some([Some(2), Some(-1), None, None]),      //BA
    None,                                       //LA
    None,                                       //CE
    None,                                       //PR
    None,                                       //ND
    None,                                       //PM
    None,                                       //SM
    None,                                       //EU
    None,                                       //GD
    None,                                       //TB
    None,                                       //DY
    None,                                       //HO
    None,                                       //ER
    None,                                       //TM
    None,                                       //YB
    None,                                       //LU
    None,                                       //HF
    None,                                       //TA
    None,                                       //W
    None,                                       //RE
    None,                                       //OS
    None,                                       //IR
    None,                                       //PT
    None,                                       //AU
    None,                                       //HG
    Some([Some(3), None, None, None]),          //TL
    Some([Some(2), Some(4), None, None]),       //PB
    Some([Some(3), Some(5), Some(7), None]),    //BI
    Some([Some(2), Some(4), Some(6), None]),    //PO
    Some([Some(1), Some(3), Some(5), None]),    //AT
    Some([Some(0), None, None, None]),          //RN
    Some([Some(1), None, None, None]),          //FR
    Some([Some(2), Some(-1), None, None]),      //RA
    None,                                       //AC
    None,                                       //TH
    None,                                       //PA
    None,                                       //U
    None,                                       //NP
    None,                                       //PU
    None,                                       //AM
    None,                                       //CM
    None,                                       //BK
    None,                                       //CF
    None,                                       //ES
    None,                                       //FM
    None,                                       //MD
    None,                                       //NO
    None,                                       //LR
    None,                                       //RF
    None,                                       //DB
    None,                                       //SG
    None,                                       //BH
    None,                                       //HS
    None,                                       //MT
    None,                                       //DS
    None,                                       //RG
    None,                                       //CN
    None,                                       //NH
    None,                                       //FL
    None,                                       //MC
    None,                                       //LV
    None,                                       //TS
    None,                                       //OG
];

// Mass of each element's MOST ABUNDANT isotope, indexed by atomic number.
//
// Derived from ISOTOPE_TABLE rather than written out, because the two are the same
// fact and keeping them as two hand-maintained tables is what went wrong: this
// array used to hold each element's LIGHTEST isotope instead, which differs
// from the most abundant one for 39 elements. Helium read 3.0160 (helium-3,
// abundance 0.0001%) instead of 4.0026, lithium 6.015 instead of 7.016, iron
// 53.940 instead of 55.935. Anything computing an exact mass was wrong for
// every molecule containing one of them, silently, because both values are
// plausible masses for the element. Deriving it makes that class of drift
// impossible.
//
// ISOTOPE_TABLE is ordered by decreasing abundance, so entry 0 is the one wanted.
// For the 34 elements with no stable isotope it has none and the value
// comes from UNSTABLE_ELEMENT_MASSES below.
pub const MONOISOTOPIC_MASSES: [f64; 119] = build_monoisotopic_masses();

// Reference nuclide masses for the elements that have no stable isotope, where
// ISOTOPE_TABLE has nothing to offer.
//
// The convention is the IUPAC one: the longest-lived nuclide. That is also the
// nuclide STANDARD_ATOMIC_WEIGHTS names for these elements, and the five marked
// below used to contradict it -- radon read Rn-211 (15 hours) where the weight
// table says Rn-222 (3.8 days), radium Ra-223 against Ra-226, plutonium Pu-238
// against Pu-244. Two tables in one crate naming different nuclides for the
// same element is the same failure as the drift above, one table further out.
//
// Elements 95 and up have no standard atomic weight to check against. Am, Cm
// and Cf named a shorter-lived nuclide and now follow the same convention; the
// masses are NIST's.
const UNSTABLE_ELEMENT_MASSES: [(u8, f64); 34] = [
    (43, 97.9072124),   // Tc-98, was Tc-97
    (61, 144.9127559),  // Pm
    (84, 208.9824308),  // Po
    (85, 209.9871479),  // At
    (86, 222.0175777),  // Rn, was Rn-211
    (87, 223.019736),   // Fr
    (88, 226.0254098),  // Ra, was Ra-223
    (89, 227.0277523),  // Ac
    (93, 237.0481734),  // Np, was Np-236
    (94, 244.064204),   // Pu, was Pu-238
    (95, 243.0613813),  // Am-243, was Am-241
    (96, 247.0703541),  // Cm-247, was Cm-243
    (97, 247.0703073),  // Bk
    (98, 251.0795886),  // Cf-251, was Cf-249
    (99, 252.08298),    // Es
    (100, 257.0951061), // Fm
    (101, 258.0984315), // Md
    (102, 259.10103),   // No
    (103, 262.10961),   // Lr
    (104, 267.12179),   // Rf
    (105, 268.12567),   // Db
    (106, 271.13393),   // Sg
    (107, 272.13826),   // Bh
    (108, 270.13429),   // Hs
    (109, 276.15159),   // Mt
    (110, 281.16451),   // Ds
    (111, 280.16514),   // Rg
    (112, 285.17712),   // Cn
    (113, 284.17873),   // Nh
    (114, 289.19042),   // Fl
    (115, 288.19274),   // Mc
    (116, 293.20449),   // Lv
    (117, 292.20746),   // Ts
    (118, 294.21392),   // Og
];

const fn build_monoisotopic_masses() -> [f64; 119] {
    let mut masses = [0.0; 119];
    let mut z = 1;
    while z < 119 {
        let isotopes = isotopes_of(z as u8);
        masses[z] = if isotopes.is_empty() {
            unstable_element_mass(z as u8)
        } else {
            isotopes[0].mass
        };
        z += 1;
    }
    masses
}

const fn unstable_element_mass(atomic_number: u8) -> f64 {
    let mut index = 0;
    while index < UNSTABLE_ELEMENT_MASSES.len() {
        if UNSTABLE_ELEMENT_MASSES[index].0 == atomic_number {
            return UNSTABLE_ELEMENT_MASSES[index].1;
        }
        index += 1;
    }
    0.0
}

// These values are simply based on the respective elements group in the periodic table
pub const VALENCE_ELECTRONS: [u8; 119] = [
    0,  // Dummy value
    1,  // H
    2,  // HE
    1,  // LI
    2,  // BE
    3,  // B
    4,  // C
    5,  // N
    6,  // O
    7,  // F
    8,  // NE
    1,  // NA
    2,  // MG
    3,  // AL
    4,  // SI
    5,  // P
    6,  // S
    7,  // CL
    8,  // AR
    1,  // K
    2,  // CA
    3,  // SC
    4,  // TI
    5,  // V
    6,  // CR
    7,  // MN
    8,  // FE
    9,  // CO
    10, // NI
    11, // CU
    2,  // ZN
    3,  // GA
    4,  // GE
    5,  // AS
    6,  // SE
    7,  // BR
    8,  // KR
    1,  // RB
    2,  // SR
    3,  // Y
    4,  // ZR
    5,  // NB
    6,  // MO
    7,  // TC
    8,  // RU
    9,  // RH
    10, // PD
    11, // AG
    2,  // CD
    3,  // IN
    4,  // SN
    5,  // SB
    6,  // TE
    7,  // I
    8,  // XE
    1,  // CS
    2,  // BA
    3,  // LA
    4,  // CE
    3,  // PR
    4,  // ND
    5,  // PM
    6,  // SM
    7,  // EU
    8,  // GD
    9,  // TB
    10, // DY
    11, // HO
    12, // ER
    13, // TM
    14, // YB
    15, // LU
    4,  // HF
    5,  // TA
    6,  // W
    7,  // RE
    8,  // OS
    9,  // IR
    10, // PT
    11, // AU
    2,  // HG
    3,  // TL
    4,  // PB
    5,  // BI
    6,  // PO
    7,  // AT
    8,  // RN
    1,  // FR
    2,  // RA
    3,  // AC
    4,  // TH
    3,  // PA
    4,  // U
    5,  // NP
    6,  // PU
    7,  // AM
    8,  // CM
    9,  // BK
    10, // CF
    11, // ES
    12, // FM
    13, // MD
    14, // NO
    15, // LR
    4,  // RF
    5,  // DB
    6,  // SG
    7,  // BH
    8,  // HS
    9,  // MT
    10, // DS
    11, // RG
    2,  // CN
    3,  // NH
    4,  // FL
    5,  // MC
    6,  // LV
    7,  // TS
    8,  // OG
];

pub const ATOMIC_SYMBOLS: [&str; 119] = [
    "None", "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S",
    "Cl", "Ar", "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge",
    "As", "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd",
    "In", "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd", "Pm", "Sm", "Eu", "Gd",
    "Tb", "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir", "Pt", "Au", "Hg",
    "Tl", "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa", "U", "Np", "Pu", "Am", "Cm",
    "Bk", "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn",
    "Nh", "Fl", "Mc", "Lv", "Ts", "Og",
];

macro_rules! generate_match {
    ( $target:expr; $(($key:literal, $result:expr)),*$(,)? ) => {
        {
            match $target {
                $(
                    $key => Some($result),
                )*
                _ => None,
            }
        }
    };
}

/// The atomic number of an element symbol, in any capitalisation.
///
/// `"Fe"`, `"FE"` and `"fe"` all give iron. It used to accept only the
/// uppercase form, which meant the crate would not take back the symbol it had
/// just handed out -- `ATOMIC_SYMBOLS` and [`ElementProperties::atomic_symbol`]
/// return the conventional mixed case -- and every caller wrapped this in a
/// `to_uppercase()` that allocated a `String` per lookup.
///
/// Folding case here costs nothing instead. An element symbol is one or two
/// ASCII letters, so the uppercase form fits in two bytes on the stack, and the
/// comparison happens against byte strings rather than `&str`. Anything longer
/// than two bytes, or not ASCII, cannot be a symbol and returns `None` before
/// the table is consulted.
pub fn atomic_numbers(symbol: &str) -> Option<u8> {
    let mut uppercase = [0u8; 2];
    let length = match *symbol.as_bytes() {
        [first] => {
            uppercase[0] = first.to_ascii_uppercase();
            1
        }
        [first, second] => {
            uppercase[0] = first.to_ascii_uppercase();
            uppercase[1] = second.to_ascii_uppercase();
            2
        }
        _ => return None,
    };

    generate_match!(&uppercase[..length];
   (b"H", 1),
   (b"HE", 2),
   (b"LI", 3),
   (b"BE", 4),
   (b"B", 5),
   (b"C", 6),
   (b"N", 7),
   (b"O", 8),
   (b"F", 9),
   (b"NE", 10),
    (b"NA", 11),
   (b"MG", 12),
   (b"AL", 13),
   (b"SI", 14),
   (b"P", 15),
   (b"S", 16),
   (b"CL", 17),
   (b"AR", 18),
   (b"K", 19),
   (b"CA", 20),
   (b"SC", 21),
   (b"TI", 22),
   (b"V", 23),
   (b"CR", 24),
   (b"MN", 25),
   (b"FE", 26),
   (b"CO", 27),
   (b"NI", 28),
   (b"CU", 29),
   (b"ZN", 30),
   (b"GA", 31),
   (b"GE", 32),
   (b"AS", 33),
   (b"SE", 34),
   (b"BR", 35),
   (b"KR", 36),
   (b"RB", 37),
   (b"SR", 38),
   (b"Y", 39),
   (b"ZR", 40),
   (b"NB", 41),
   (b"MO", 42),
   (b"TC", 43),
   (b"RU", 44),
   (b"RH", 45),
   (b"PD", 46),
   (b"AG", 47),
   (b"CD", 48),
   (b"IN", 49),
   (b"SN", 50),
   (b"SB", 51),
   (b"TE", 52),
   (b"I", 53),
   (b"XE", 54),
   (b"CS", 55),
   (b"BA", 56),
   (b"LA", 57),
   (b"CE", 58),
   (b"PR", 59),
   (b"ND", 60),
   (b"PM", 61),
   (b"SM", 62),
   (b"EU", 63),
   (b"GD", 64),
   (b"TB", 65),
   (b"DY", 66),
   (b"HO", 67),
   (b"ER", 68),
   (b"TM", 69),
   (b"YB", 70),
   (b"LU", 71),
   (b"HF", 72),
   (b"TA", 73),
   (b"W", 74),
   (b"RE", 75),
   (b"OS", 76),
   (b"IR", 77),
   (b"PT", 78),
   (b"AU", 79),
   (b"HG", 80),
   (b"TL", 81),
   (b"PB", 82),
   (b"BI", 83),
   (b"PO", 84),
   (b"AT", 85),
   (b"RN", 86),
   (b"FR", 87),
   (b"RA", 88),
   (b"AC", 89),
   (b"TH", 90),
   (b"PA", 91),
   (b"U", 92),
   (b"NP", 93),
   (b"PU", 94),
   (b"AM", 95),
   (b"CM", 96),
   (b"BK", 97),
   (b"CF", 98),
   (b"ES", 99),
   (b"FM", 100),
   (b"MD", 101),
   (b"NO", 102),
   (b"LR", 103),
   (b"RF", 104),
   (b"DB", 105),
   (b"SG", 106),
   (b"BH", 107),
   (b"HS", 108),
   (b"MT", 109),
   (b"DS", 110),
   (b"RG", 111),
   (b"CN", 112),
   (b"NH", 113),
   (b"FL", 114),
   (b"MC", 115),
   (b"LV", 116),
   (b"TS", 117),
   (b"OG", 118),)
}

// Electronegativities on the Pauling scale, times 100, so carbon's 2.55 is 255
// Sources:
// L. Pauling, The Nature of the Chemical Bond, Cornell Univ., USA, 3rd ed., 1960.
// Allred, A. Louis. "Electronegativity values from thermochemical data." Journal of inorganic and nuclear chemistry 17.3-4 (1961): 215-221.
// Elements 95-102 are based on the work of J. E. Huheey, E. A. Keiter, and R. L. Keiter in their book "Inorganic Chemistry: Principles of Structure and Reactivity"
pub const ELECTRONEGATIVITIES_PAULING: [Option<u16>; 119] = [
    None,      // Dummy value
    Some(220), // H
    None,      // HE
    Some(98),  // LI
    Some(157), // BE
    Some(204), // B
    Some(255), // C
    Some(304), // N
    Some(344), // O
    Some(398), // F
    None,      // NE
    Some(93),  // NA
    Some(131), // MG
    Some(161), // AL
    Some(190), // SI
    Some(219), // P
    Some(258), // S
    Some(316), // CL
    None,      // AR
    Some(82),  // K
    Some(100), // CA
    Some(136), // SC
    Some(154), // TI
    Some(163), // V
    Some(166), // CR
    Some(155), // MN
    Some(183), // FE
    Some(188), // CO
    Some(191), // NI
    Some(190), // CU
    Some(165), // ZN
    Some(181), // GA
    Some(201), // GE
    Some(218), // AS
    Some(255), // SE
    Some(296), // BR
    Some(300), // KR
    Some(82),  // RB
    Some(95),  // SR
    Some(122), // Y
    Some(133), // ZR
    Some(160), // NB
    Some(216), // MO
    Some(190), // TC
    Some(220), // RU
    Some(228), // RH
    Some(220), // PD
    Some(193), // AG
    Some(169), // CD
    Some(178), // IN
    Some(196), // SN
    Some(205), // SB
    Some(210), // TE
    Some(266), // I
    Some(260), // XE
    Some(79),  // CS
    Some(89),  // BA
    Some(110), // LA
    Some(112), // CE
    Some(113), // PR
    Some(114), // ND
    None,      // PM
    Some(117), // SM
    None,      // EU
    Some(120), // GD
    None,      // TB
    Some(122), // DY
    Some(123), // HO
    Some(124), // ER
    Some(125), // TM
    None,      // YB
    Some(127), // LU
    Some(130), // HF
    Some(150), // TA
    Some(236), // W
    Some(190), // RE
    Some(220), // OS
    Some(220), // IR
    Some(228), // PT
    Some(254), // AU
    Some(200), // HG
    Some(162), // TL
    Some(233), // PB
    Some(202), // BI
    Some(200), // PO
    Some(220), // AT
    Some(220), // RN
    Some(79),  // FR
    Some(90),  // RA
    Some(110), // AC
    Some(130), // TH
    Some(150), // PA
    Some(138), // U
    Some(136), // NP
    Some(128), // PU
    Some(130), // AM
    Some(130), // CM
    Some(130), // BK
    Some(130), // CF
    Some(130), // ES
    Some(130), // FM
    Some(130), // MD
    Some(130), // NO
    Some(130), // LR
    None,      // RF
    None,      // DB
    None,      // SG
    None,      // BH
    None,      // HS
    None,      // MT
    None,      // DS
    None,      // RG
    None,      // CN
    None,      // NH
    None,      // FL
    None,      // MC
    None,      // LV
    None,      // TS
    None,      // OG
];

// Allen electronegativities, times 1000, so carbon's 2.544 is 2544.
// L. C. Allen, J. Am. Chem. Soc. 1989, 111, 9003; J. B. Mann, T. L. Meek and
// L. C. Allen, J. Am. Chem. Soc. 2000, 122, 2780.
pub const ELECTRONEGATIVITIES_ALLEN: [Option<u16>; 119] = [
    None,       // Dummy value
    Some(2300), // H
    Some(4160), // HE
    Some(912),  // LI
    Some(1576), // BE
    Some(2051), // B
    Some(2544), // C
    Some(3066), // N
    Some(3610), // O
    Some(4193), // F
    Some(4787), // NE
    Some(869),  // NA
    Some(1293), // MG
    Some(1613), // AL
    Some(1916), // SI
    Some(2253), // P
    Some(2589), // S
    Some(2869), // CL
    Some(3242), // AR
    Some(734),  // K
    Some(1034), // CA
    Some(1190), // SC
    Some(1380), // TI
    Some(1530), // V
    Some(1650), // CR
    Some(1750), // MN
    Some(1800), // FE
    Some(1840), // CO
    Some(1880), // NI
    Some(1850), // CU
    Some(1588), // ZN
    Some(1756), // GA
    Some(1994), // GE
    Some(2211), // AS
    Some(2424), // SE
    Some(2685), // BR
    Some(2966), // KR
    Some(706),  // RB
    Some(963),  // SR
    Some(1120), // Y
    Some(1320), // ZR
    Some(1410), // NB
    Some(1470), // MO
    Some(1510), // TC
    Some(1540), // RU
    Some(1560), // RH
    Some(1580), // PD
    Some(1870), // AG
    Some(1521), // CD
    Some(1656), // IN
    Some(1824), // SN
    Some(1984), // SB
    Some(2158), // TE
    Some(2359), // I
    Some(2582), // XE
    Some(659),  // CS
    Some(881),  // BA
    None,       // LA
    None,       // CE
    None,       // PR
    None,       // ND
    None,       // PM
    None,       // SM
    None,       // EU
    None,       // GD
    None,       // TB
    None,       // DY
    None,       // HO
    None,       // ER
    None,       // TM
    None,       // YB
    Some(1090), // LU
    Some(1160), // HF
    Some(1340), // TA
    Some(1470), // W
    Some(1600), // RE
    Some(1650), // OS
    Some(1680), // IR
    Some(1720), // PT
    Some(1920), // AU
    Some(1765), // HG
    Some(1789), // TL
    Some(1854), // PB
    Some(2009), // BI
    Some(2190), // PO
    Some(2390), // AT
    Some(2600), // RN
    Some(670),  // FR
    Some(890),  // RA
    None,       // AC
    None,       // TH
    None,       // PA
    None,       // U
    None,       // NP
    None,       // PU
    None,       // AM
    None,       // CM
    None,       // BK
    None,       // CF
    None,       // ES
    None,       // FM
    None,       // MD
    None,       // NO
    None,       // LR
    None,       // RF
    None,       // DB
    None,       // SG
    None,       // BH
    None,       // HS
    None,       // MT
    None,       // DS
    None,       // RG
    None,       // CN
    None,       // NH
    None,       // FL
    None,       // MC
    None,       // LV
    None,       // TS
    None,       // OG
];

// This list is taken from Wikipedia, and only includes the major oxidation states: <https:// en.wikipedia.org/wiki/Oxidation_state#List_of_oxidation_states_of_the_elements>
pub const OXIDATION_STATES: [Option<[Option<i8>; 9]>; 119] = [
    None,                                                                //Padding
    Some([Some(-1), Some(1), None, None, None, None, None, None, None]), //H
    Some([Some(0), None, None, None, None, None, None, None, None]),     //HE
    Some([Some(1), None, None, None, None, None, None, None, None]),     //LI
    Some([Some(2), None, None, None, None, None, None, None, None]),     //BE
    Some([Some(3), None, None, None, None, None, None, None, None]),     //B
    Some([
        Some(-4),
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
    ]), //C
    Some([
        Some(-3),
        Some(3),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //N
    Some([Some(-2), None, None, None, None, None, None, None, None]),    //O
    Some([Some(-1), None, None, None, None, None, None, None, None]),    //F
    Some([Some(0), None, None, None, None, None, None, None, None]),     //NE
    Some([Some(1), None, None, None, None, None, None, None, None]),     //NA
    Some([Some(2), None, None, None, None, None, None, None, None]),     //MG
    Some([Some(3), None, None, None, None, None, None, None, None]),     //AL
    Some([Some(4), None, None, None, None, None, None, None, None]),     //SI
    Some([
        Some(-3),
        Some(3),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //P
    Some([
        Some(-2),
        Some(2),
        Some(4),
        Some(6),
        None,
        None,
        None,
        None,
        None,
    ]), //S
    Some([
        Some(-1),
        Some(1),
        Some(3),
        Some(5),
        Some(7),
        None,
        None,
        None,
        None,
    ]), //CL
    Some([Some(0), None, None, None, None, None, None, None, None]),     //AR
    Some([Some(1), None, None, None, None, None, None, None, None]),     //K
    Some([Some(2), None, None, None, None, None, None, None, None]),     //CA
    Some([Some(3), None, None, None, None, None, None, None, None]),     //SC
    Some([
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //TI
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
    ]), //V
    Some([
        Some(2),
        Some(3),
        Some(6),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CR
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(6),
        Some(7),
        None,
        None,
        None,
        None,
    ]), //MN
    Some([Some(2), Some(3), None, None, None, None, None, None, None]),  //FE
    Some([Some(2), Some(3), None, None, None, None, None, None, None]),  //CO
    Some([Some(2), None, None, None, None, None, None, None, None]),     //NI
    Some([Some(1), Some(2), None, None, None, None, None, None, None]),  //CU
    Some([Some(2), None, None, None, None, None, None, None, None]),     //ZN
    Some([Some(3), None, None, None, None, None, None, None, None]),     //GA
    Some([Some(2), Some(4), None, None, None, None, None, None, None]),  //GE
    Some([
        Some(-3),
        Some(3),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //AS
    Some([
        Some(-2),
        Some(2),
        Some(4),
        Some(6),
        None,
        None,
        None,
        None,
        None,
    ]), //SE
    Some([
        Some(-1),
        Some(1),
        Some(3),
        Some(5),
        None,
        None,
        None,
        None,
        None,
    ]), //BR
    Some([Some(0), None, None, None, None, None, None, None, None]),     //KR
    Some([Some(1), None, None, None, None, None, None, None, None]),     //RB
    Some([Some(2), None, None, None, None, None, None, None, None]),     //SR
    Some([Some(3), None, None, None, None, None, None, None, None]),     //Y
    Some([Some(4), None, None, None, None, None, None, None, None]),     //ZR
    Some([Some(5), None, None, None, None, None, None, None, None]),     //NB
    Some([Some(4), Some(6), None, None, None, None, None, None, None]),  //MO
    Some([Some(4), Some(7), None, None, None, None, None, None, None]),  //TC
    Some([Some(3), Some(4), None, None, None, None, None, None, None]),  //RU
    Some([Some(3), None, None, None, None, None, None, None, None]),     //RH
    Some([
        Some(0),
        Some(2),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //PD
    Some([Some(1), None, None, None, None, None, None, None, None]),     //AG
    Some([Some(2), None, None, None, None, None, None, None, None]),     //CD
    Some([Some(3), None, None, None, None, None, None, None, None]),     //IN
    Some([Some(2), Some(4), None, None, None, None, None, None, None]),  //SN
    Some([Some(3), Some(5), None, None, None, None, None, None, None]),  //SB
    Some([
        Some(-2),
        Some(2),
        Some(4),
        Some(6),
        None,
        None,
        None,
        None,
        None,
    ]), //TE
    Some([
        Some(-1),
        Some(1),
        Some(3),
        Some(5),
        Some(7),
        None,
        None,
        None,
        None,
    ]), //I
    Some([Some(0), None, None, None, None, None, None, None, None]),     //XE
    Some([Some(1), None, None, None, None, None, None, None, None]),     //CS
    Some([Some(2), None, None, None, None, None, None, None, None]),     //BA
    Some([Some(3), None, None, None, None, None, None, None, None]),     //LA
    Some([Some(3), Some(4), None, None, None, None, None, None, None]),  //CE
    Some([Some(3), None, None, None, None, None, None, None, None]),     //PR
    Some([Some(3), None, None, None, None, None, None, None, None]),     //ND
    Some([Some(3), None, None, None, None, None, None, None, None]),     //PM
    Some([Some(3), None, None, None, None, None, None, None, None]),     //SM
    Some([Some(2), Some(3), None, None, None, None, None, None, None]),  //EU
    Some([Some(3), None, None, None, None, None, None, None, None]),     //GD
    Some([Some(3), None, None, None, None, None, None, None, None]),     //TB
    Some([Some(3), None, None, None, None, None, None, None, None]),     //DY
    Some([Some(3), None, None, None, None, None, None, None, None]),     //HO
    Some([Some(3), None, None, None, None, None, None, None, None]),     //ER
    Some([Some(3), None, None, None, None, None, None, None, None]),     //TM
    Some([Some(3), None, None, None, None, None, None, None, None]),     //YB
    Some([Some(3), None, None, None, None, None, None, None, None]),     //LU
    Some([Some(4), None, None, None, None, None, None, None, None]),     //HF
    Some([Some(5), None, None, None, None, None, None, None, None]),     //TA
    Some([Some(4), Some(6), None, None, None, None, None, None, None]),  //W
    Some([
        Some(3),
        Some(4),
        Some(7),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //RE
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(8),
        None,
        None,
        None,
        None,
        None,
    ]), //OS
    Some([
        Some(1),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //IR
    Some([Some(2), Some(4), None, None, None, None, None, None, None]),  //PT
    Some([Some(1), Some(3), None, None, None, None, None, None, None]),  //AU
    Some([Some(1), Some(2), None, None, None, None, None, None, None]),  //HG
    Some([Some(1), Some(3), None, None, None, None, None, None, None]),  //TL
    Some([Some(2), Some(4), None, None, None, None, None, None, None]),  //PB
    Some([Some(3), None, None, None, None, None, None, None, None]),     //BI
    Some([
        Some(-2),
        Some(2),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //PO
    Some([Some(-1), Some(1), None, None, None, None, None, None, None]), //AT
    Some([Some(2), None, None, None, None, None, None, None, None]),     //RN
    Some([Some(1), None, None, None, None, None, None, None, None]),     //FR
    Some([Some(2), None, None, None, None, None, None, None, None]),     //RA
    Some([Some(3), None, None, None, None, None, None, None, None]),     //AC
    Some([Some(4), None, None, None, None, None, None, None, None]),     //TH
    Some([Some(5), None, None, None, None, None, None, None, None]),     //PA
    Some([Some(4), Some(6), None, None, None, None, None, None, None]),  //U
    Some([Some(5), None, None, None, None, None, None, None, None]),     //NP
    Some([Some(4), None, None, None, None, None, None, None, None]),     //PU
    Some([Some(3), None, None, None, None, None, None, None, None]),     //AM
    Some([Some(3), None, None, None, None, None, None, None, None]),     //CM
    Some([Some(3), None, None, None, None, None, None, None, None]),     //BK
    Some([Some(3), None, None, None, None, None, None, None, None]),     //CF
    Some([Some(3), None, None, None, None, None, None, None, None]),     //ES
    Some([Some(3), None, None, None, None, None, None, None, None]),     //FM
    Some([Some(3), None, None, None, None, None, None, None, None]),     //MD
    Some([Some(2), None, None, None, None, None, None, None, None]),     //NO
    Some([Some(3), None, None, None, None, None, None, None, None]),     //LR
    Some([Some(4), None, None, None, None, None, None, None, None]),     //RF
    Some([Some(5), None, None, None, None, None, None, None, None]),     //DB
    Some([Some(6), None, None, None, None, None, None, None, None]),     //SG
    Some([Some(7), None, None, None, None, None, None, None, None]),     //BH
    Some([Some(8), None, None, None, None, None, None, None, None]),     //HS
    None,                                                                //MT
    None,                                                                //DS
    None,                                                                //RG
    Some([Some(2), None, None, None, None, None, None, None, None]),     //CN
    None,                                                                //NH
    None,                                                                //FL
    None,                                                                //MC
    None,                                                                //LV
    None,                                                                //TS
    None,                                                                //OG
];

// This array provides all known oxidation states for each element based on the wikipedia entry
// which lists many sources
pub const OXIDATION_STATES_EXHAUSTIVE: [Option<[Option<i8>; 13]>; 119] = [
    None, //Padding
    Some([
        Some(-1),
        Some(0),
        Some(1),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //H
    Some([
        Some(0),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //HE
    Some([
        Some(0),
        Some(1),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //LI
    Some([
        Some(0),
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //BE
    Some([
        Some(-5),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //B
    Some([
        Some(-4),
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
    ]), //C
    Some([
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
    ]), //N
    Some([
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //O
    Some([
        Some(-1),
        Some(0),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //F
    Some([
        Some(0),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //NE
    Some([
        Some(-1),
        Some(0),
        Some(1),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //NA
    Some([
        Some(0),
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //MG
    Some([
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //AL
    Some([
        Some(-4),
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
    ]), //SI
    Some([
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
    ]), //P
    Some([
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
        None,
    ]), //S
    Some([
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
        None,
        None,
    ]), //CL
    Some([
        Some(0),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //AR
    Some([
        Some(-1),
        Some(1),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //K
    Some([
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CA
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //SC
    Some([
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //TI
    Some([
        Some(-3),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
    ]), //V
    Some([
        Some(-4),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
    ]), //CR
    Some([
        Some(-3),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
        None,
    ]), //MN
    Some([
        Some(-4),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
    ]), //FE
    Some([
        Some(-3),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
    ]), //CO
    Some([
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //NI
    Some([
        Some(-2),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CU
    Some([
        Some(-2),
        Some(0),
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //ZN
    Some([
        Some(-5),
        Some(-4),
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
    ]), //GA
    Some([
        Some(-4),
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
    ]), //GE
    Some([
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
    ]), //AS
    Some([
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
        None,
    ]), //SE
    Some([
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(7),
        None,
        None,
        None,
        None,
        None,
    ]), //BR
    Some([
        Some(0),
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //KR
    Some([
        Some(-1),
        Some(1),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //RB
    Some([
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //SR
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //Y
    Some([
        Some(-2),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //ZR
    Some([
        Some(-3),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
    ]), //NB
    Some([
        Some(-4),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
    ]), //MO
    Some([
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
        None,
        None,
    ]), //TC
    Some([
        Some(-4),
        Some(-2),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        Some(8),
        None,
        None,
    ]), //RU
    Some([
        Some(-3),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
        None,
    ]), //RH
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //PD
    Some([
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //AG
    Some([
        Some(-2),
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CD
    Some([
        Some(-5),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //IN
    Some([
        Some(-4),
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
    ]), //SN
    Some([
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
    ]), //SB
    Some([
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
        None,
    ]), //TE
    Some([
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
        None,
        None,
    ]), //I
    Some([
        Some(0),
        Some(2),
        Some(4),
        Some(6),
        Some(8),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //XE
    Some([
        Some(-1),
        Some(1),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CS
    Some([
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //BA
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //LA
    Some([
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CE
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //PR
    Some([
        Some(0),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //ND
    Some([
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //PM
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //SM
    Some([
        Some(0),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //EU
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //GD
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //TB
    Some([
        Some(0),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //DY
    Some([
        Some(0),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //HO
    Some([
        Some(0),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //ER
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //TM
    Some([
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //YB
    Some([
        Some(0),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //LU
    Some([
        Some(-2),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //HF
    Some([
        Some(-3),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
    ]), //TA
    Some([
        Some(-4),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
    ]), //W
    Some([
        Some(-3),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
        None,
    ]), //RE
    Some([
        Some(-4),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        Some(8),
        None,
    ]), //OS
    Some([
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        Some(8),
        Some(9),
    ]), //IR
    Some([
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
    ]), //PT
    Some([
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(5),
        None,
        None,
        None,
        None,
        None,
    ]), //AU
    Some([
        Some(-2),
        Some(1),
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //HG
    Some([
        Some(-5),
        Some(-2),
        Some(-1),
        Some(1),
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //TL
    Some([
        Some(-4),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
    ]), //PB
    Some([
        Some(-3),
        Some(-2),
        Some(-1),
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
    ]), //BI
    Some([
        Some(-2),
        Some(2),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //PO
    Some([
        Some(-1),
        Some(1),
        Some(3),
        Some(5),
        Some(7),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //AT
    Some([
        Some(2),
        Some(6),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //RN
    Some([
        Some(1),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //FR
    Some([
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //RA
    Some([
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //AC
    Some([
        Some(-1),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //TH
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //PA
    Some([
        Some(-1),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //U
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //NP
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        Some(8),
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //PU
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //AM
    Some([
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CM
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //BK
    Some([
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CF
    Some([
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //ES
    Some([
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //FM
    Some([
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //MD
    Some([
        Some(2),
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //NO
    Some([
        Some(3),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //LR
    Some([
        Some(4),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //RF
    Some([
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //DB
    Some([
        Some(0),
        Some(6),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //SG
    Some([
        Some(7),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //BH
    Some([
        Some(8),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //HS
    None, //MT
    None, //DS
    None, //RG
    Some([
        Some(2),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]), //CN
    None, //NH
    None, //FL
    None, //MC
    None, //LV
    None, //TS
    None, //OG
];

/// One naturally occurring isotope of an element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Isotope {
    /// Nuclide mass, in daltons.
    pub mass: f64,
    /// Fraction of the element's atoms on Earth, from 0 to 1.
    pub abundance: f64,
    /// Nucleon count. Exact, where rounding `mass` is not quite: no nuclide's
    /// mass is half a dalton from it, but reading it off saves the guess.
    pub mass_number: u16,
}

/// An element's natural isotopes, most abundant first.
#[derive(Clone)]
pub struct IsotopeIter {
    isotopes: std::slice::Iter<'static, Isotope>,
}

impl IsotopeIter {
    pub fn new(isotopes: &'static [Isotope]) -> IsotopeIter {
        IsotopeIter {
            isotopes: isotopes.iter(),
        }
    }
}

impl Iterator for IsotopeIter {
    type Item = Isotope;

    fn next(&mut self) -> Option<Self::Item> {
        self.isotopes.next().copied()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.isotopes.size_hint()
    }
}

impl ExactSizeIterator for IsotopeIter {}

pub struct OxidationStateIter {
    oxidation_states: [Option<i8>; 9],
    index: usize,
}

impl OxidationStateIter {
    pub fn new(oxidation_states: [Option<i8>; 9]) -> OxidationStateIter {
        OxidationStateIter {
            oxidation_states,
            index: 0,
        }
    }
}

impl Iterator for OxidationStateIter {
    type Item = i8;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.oxidation_states.len() {
            if let Some(oxidation_state) = self.oxidation_states[self.index] {
                self.index += 1;
                return Some(oxidation_state);
            }
            self.index += 1;
        }
        None
    }
}

pub struct OxidationStateExhaustiveIter {
    oxidation_states: [Option<i8>; 13],
    index: usize,
}

impl OxidationStateExhaustiveIter {
    pub fn new(oxidation_states: [Option<i8>; 13]) -> OxidationStateExhaustiveIter {
        OxidationStateExhaustiveIter {
            oxidation_states,
            index: 0,
        }
    }
}

impl Iterator for OxidationStateExhaustiveIter {
    type Item = i8;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.oxidation_states.len() {
            if let Some(oxidation_state) = self.oxidation_states[self.index] {
                self.index += 1;
                return Some(oxidation_state);
            }
            self.index += 1;
        }
        None
    }
}

pub struct ValencyIter {
    valencies: [Option<i8>; 4],
    index: usize,
}

impl ValencyIter {
    fn new(valencies: [Option<i8>; 4]) -> ValencyIter {
        ValencyIter {
            valencies,
            index: 0,
        }
    }
}

impl Iterator for ValencyIter {
    type Item = i8;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.valencies.len() {
            if let Some(valency) = self.valencies[self.index] {
                self.index += 1;
                return Some(valency);
            }
            self.index += 1;
        }
        None
    }
}

// This is to shorten the isotopes table.
const fn iso(mass_number: u16, mass: f64, abundance: f64) -> Isotope {
    Isotope {
        mass,
        abundance,
        mass_number,
    }
}

/// The isotopes of element `z` are `ISOTOPE_TABLE[ISOTOPE_OFFSETS[z]..ISOTOPE_OFFSETS[z + 1]]`;
/// [`isotopes_of`] reads them out.
///
/// Every naturally occurring isotope, from NIST's Atomic Weights and Isotopic
/// Compositions: <https://physics.nist.gov/cgi-bin/Compositions/stand_alone.pl?ele=&all=all&ascii=ascii&isotype=some>.
/// Within an element they are ordered by decreasing abundance, so the first is
/// the most abundant. One flat table and an offset per element rather than a
/// fixed number of slots per element: tin has ten isotopes, and a slot array
/// wide enough for it would be mostly padding. It is 288 entries and 120
/// offsets, and a lookup is two loads and a slice.
pub const ISOTOPE_TABLE: [Isotope; 288] = [
    iso(1, 1.00782503223, 0.999885),    // H-1
    iso(2, 2.01410177812, 0.000115),    // H-2
    iso(4, 4.00260325413, 0.99999866),  // He-4
    iso(3, 3.0160293201, 0.00000134),   // He-3
    iso(7, 7.0160034366, 0.9241),       // Li-7
    iso(6, 6.0151228874, 0.0759),       // Li-6
    iso(9, 9.012183065, 1.0),           // Be-9
    iso(11, 11.00930536, 0.801),        // B-11
    iso(10, 10.01293695, 0.199),        // B-10
    iso(12, 12.0000000, 0.9893),        // C-12
    iso(13, 13.00335483507, 0.0107),    // C-13
    iso(14, 14.00307400443, 0.99636),   // N-14
    iso(15, 15.00010889888, 0.00364),   // N-15
    iso(16, 15.99491461957, 0.99757),   // O-16
    iso(18, 17.99915961286, 0.00205),   // O-18
    iso(17, 16.99913175650, 0.00038),   // O-17
    iso(19, 18.99840316273, 1.0),       // F-19
    iso(20, 19.9924401762, 0.9048),     // Ne-20
    iso(22, 21.991385114, 0.0925),      // Ne-22
    iso(21, 20.993846685, 0.0027),      // Ne-21
    iso(23, 22.9897692820, 1.0),        // Na-23
    iso(24, 23.985041697, 0.7899),      // Mg-24
    iso(26, 25.982592968, 0.1101),      // Mg-26
    iso(25, 24.985836976, 0.1000),      // Mg-25
    iso(27, 26.98153853, 1.0),          // Al-27
    iso(28, 27.97692653465, 0.92223),   // Si-28
    iso(29, 28.97649466490, 0.04685),   // Si-29
    iso(30, 29.973770136, 0.03092),     // Si-30
    iso(31, 30.97376199842, 1.0),       // P-31
    iso(32, 31.9720711744, 0.9499),     // S-32
    iso(34, 33.967867004, 0.0425),      // S-34
    iso(33, 32.9714589098, 0.0075),     // S-33
    iso(36, 35.96708071, 0.0001),       // S-36
    iso(35, 34.968852682, 0.7576),      // Cl-35
    iso(37, 36.965902602, 0.2424),      // Cl-37
    iso(40, 39.9623831237, 0.996035),   // Ar-40
    iso(36, 35.967545105, 0.003336),    // Ar-36
    iso(38, 37.96273211, 0.000629),     // Ar-38
    iso(39, 38.9637064864, 0.932581),   // K-39
    iso(41, 40.9618252579, 0.067302),   // K-41
    iso(40, 39.963998166, 0.000117),    // K-40
    iso(40, 39.962590863, 0.96941),     // Ca-40
    iso(44, 43.95548156, 0.02086),      // Ca-44
    iso(42, 41.95861783, 0.00647),      // Ca-42
    iso(48, 47.95252276, 0.00187),      // Ca-48
    iso(43, 42.95876644, 0.00135),      // Ca-43
    iso(46, 45.9536890, 0.00004),       // Ca-46
    iso(45, 44.95590828, 1.0),          // Sc-45
    iso(48, 47.94794198, 0.7372),       // Ti-48
    iso(46, 45.95262772, 0.0825),       // Ti-46
    iso(47, 46.95175879, 0.0744),       // Ti-47
    iso(49, 48.94786568, 0.0541),       // Ti-49
    iso(50, 49.94478689, 0.0518),       // Ti-50
    iso(51, 50.94395704, 0.99750),      // V-51
    iso(50, 49.94715601, 0.00250),      // V-50
    iso(52, 51.94050623, 0.83789),      // Cr-52
    iso(53, 52.94064815, 0.09501),      // Cr-53
    iso(50, 49.94604183, 0.04345),      // Cr-50
    iso(54, 53.93887916, 0.02365),      // Cr-54
    iso(55, 54.93804391, 1.0),          // Mn-55
    iso(56, 55.93493633, 0.91754),      // Fe-56
    iso(54, 53.93960899, 0.05845),      // Fe-54
    iso(57, 56.93539284, 0.02119),      // Fe-57
    iso(58, 57.93327443, 0.00282),      // Fe-58
    iso(59, 58.93319429, 1.0),          // Co-59
    iso(58, 57.93534241, 0.68077),      // Ni-58
    iso(60, 59.93078588, 0.26223),      // Ni-60
    iso(62, 61.92834537, 0.036346),     // Ni-62
    iso(61, 60.93105557, 0.011399),     // Ni-61
    iso(64, 63.92796682, 0.009255),     // Ni-64
    iso(63, 62.92959772, 0.6915),       // Cu-63
    iso(65, 64.92778970, 0.3085),       // Cu-65
    iso(64, 63.92914201, 0.4917),       // Zn-64
    iso(66, 65.92603381, 0.2773),       // Zn-66
    iso(68, 67.92484455, 0.1845),       // Zn-68
    iso(67, 66.92712775, 0.0404),       // Zn-67
    iso(70, 69.9253192, 0.0061),        // Zn-70
    iso(69, 68.9255735, 0.60108),       // Ga-69
    iso(71, 70.92470258, 0.39892),      // Ga-71
    iso(74, 73.921177761, 0.3650),      // Ge-74
    iso(72, 71.922075826, 0.2745),      // Ge-72
    iso(70, 69.92424875, 0.2057),       // Ge-70
    iso(73, 72.923458956, 0.0775),      // Ge-73
    iso(76, 75.921402726, 0.0773),      // Ge-76
    iso(75, 74.92159457, 1.0),          // As-75
    iso(80, 79.9165218, 0.4961),        // Se-80
    iso(78, 77.91730928, 0.2377),       // Se-78
    iso(76, 75.919213704, 0.0937),      // Se-76
    iso(82, 81.9166995, 0.0873),        // Se-82
    iso(77, 76.919914154, 0.0763),      // Se-77
    iso(74, 73.922475934, 0.0089),      // Se-74
    iso(79, 78.9183376, 0.5069),        // Br-79
    iso(81, 80.9162897, 0.4931),        // Br-81
    iso(84, 83.9114977282, 0.56987),    // Kr-84
    iso(86, 85.9106106269, 0.17279),    // Kr-86
    iso(82, 81.91348273, 0.11593),      // Kr-82
    iso(83, 82.91412716, 0.11500),      // Kr-83
    iso(80, 79.91637808, 0.02286),      // Kr-80
    iso(78, 77.92036494, 0.00355),      // Kr-78
    iso(85, 84.9117897379, 0.7217),     // Rb-85
    iso(87, 86.9091805310, 0.2783),     // Rb-87
    iso(88, 87.9056125, 0.8258),        // Sr-88
    iso(86, 85.9092606, 0.0986),        // Sr-86
    iso(87, 86.9088775, 0.0700),        // Sr-87
    iso(84, 83.9134191, 0.0056),        // Sr-84
    iso(89, 88.9058403, 1.0),           // Y-89
    iso(90, 89.9046977, 0.5145),        // Zr-90
    iso(94, 93.9063108, 0.1738),        // Zr-94
    iso(92, 91.9050347, 0.1715),        // Zr-92
    iso(91, 90.9056396, 0.1122),        // Zr-91
    iso(96, 95.9082714, 0.0280),        // Zr-96
    iso(93, 92.9063730, 1.0),           // Nb-93
    iso(98, 97.90540482, 0.2439),       // Mo-98
    iso(96, 95.90467612, 0.1667),       // Mo-96
    iso(95, 94.90583877, 0.1584),       // Mo-95
    iso(92, 91.90680796, 0.1453),       // Mo-92
    iso(100, 99.9074718, 0.0982),       // Mo-100
    iso(97, 96.90601812, 0.0960),       // Mo-97
    iso(94, 93.90508490, 0.0915),       // Mo-94
    iso(102, 101.9043441, 0.3155),      // Ru-102
    iso(104, 103.9054275, 0.1862),      // Ru-104
    iso(101, 100.9055769, 0.1706),      // Ru-101
    iso(99, 98.9059341, 0.1276),        // Ru-99
    iso(100, 99.9042143, 0.1260),       // Ru-100
    iso(96, 95.90759025, 0.0554),       // Ru-96
    iso(98, 97.9052868, 0.0187),        // Ru-98
    iso(103, 102.9054980, 1.0),         // Rh-103
    iso(106, 105.9034804, 0.2733),      // Pd-106
    iso(108, 107.9038916, 0.2646),      // Pd-108
    iso(105, 104.9050796, 0.2233),      // Pd-105
    iso(110, 109.90517220, 0.1172),     // Pd-110
    iso(104, 103.9040305, 0.1114),      // Pd-104
    iso(102, 101.9056022, 0.0102),      // Pd-102
    iso(107, 106.9050916, 0.51839),     // Ag-107
    iso(109, 108.9047553, 0.48161),     // Ag-109
    iso(114, 113.90336509, 0.2873),     // Cd-114
    iso(112, 111.90276287, 0.2413),     // Cd-112
    iso(111, 110.90418287, 0.1280),     // Cd-111
    iso(110, 109.90300661, 0.1249),     // Cd-110
    iso(113, 112.90440813, 0.1222),     // Cd-113
    iso(116, 115.90476315, 0.0749),     // Cd-116
    iso(106, 105.9064599, 0.0125),      // Cd-106
    iso(108, 107.9041834, 0.0089),      // Cd-108
    iso(115, 114.903878776, 0.9571),    // In-115
    iso(113, 112.90406184, 0.0429),     // In-113
    iso(120, 119.90220163, 0.3258),     // Sn-120
    iso(118, 117.90160657, 0.2422),     // Sn-118
    iso(116, 115.90174280, 0.1454),     // Sn-116
    iso(119, 118.90331117, 0.0859),     // Sn-119
    iso(117, 116.90295398, 0.0768),     // Sn-117
    iso(124, 123.9052766, 0.0579),      // Sn-124
    iso(122, 121.9034438, 0.0463),      // Sn-122
    iso(112, 111.90482387, 0.0097),     // Sn-112
    iso(114, 113.9027827, 0.0066),      // Sn-114
    iso(115, 114.903344699, 0.0034),    // Sn-115
    iso(121, 120.9038120, 0.5721),      // Sb-121
    iso(123, 122.9042132, 0.4279),      // Sb-123
    iso(130, 129.906222748, 0.3408),    // Te-130
    iso(128, 127.90446128, 0.3174),     // Te-128
    iso(126, 125.9033109, 0.1884),      // Te-126
    iso(125, 124.9044299, 0.0707),      // Te-125
    iso(124, 123.9028171, 0.0474),      // Te-124
    iso(122, 121.9030435, 0.0255),      // Te-122
    iso(123, 122.9042698, 0.0089),      // Te-123
    iso(120, 119.9040593, 0.0009),      // Te-120
    iso(127, 126.9044719, 1.0),         // I-127
    iso(132, 131.9041550856, 0.269086), // Xe-132
    iso(129, 128.9047808611, 0.264006), // Xe-129
    iso(131, 130.90508406, 0.212324),   // Xe-131
    iso(134, 133.90539466, 0.104357),   // Xe-134
    iso(136, 135.907214484, 0.088573),  // Xe-136
    iso(130, 129.903509349, 0.040710),  // Xe-130
    iso(128, 127.9035310, 0.019102),    // Xe-128
    iso(124, 123.9058920, 0.000952),    // Xe-124
    iso(126, 125.9042983, 0.000890),    // Xe-126
    iso(133, 132.9054519610, 1.0),      // Cs-133
    iso(138, 137.90524700, 0.71698),    // Ba-138
    iso(137, 136.90582714, 0.11232),    // Ba-137
    iso(136, 135.90457573, 0.07854),    // Ba-136
    iso(135, 134.90568838, 0.06592),    // Ba-135
    iso(134, 133.90450818, 0.02417),    // Ba-134
    iso(130, 129.9063207, 0.00106),     // Ba-130
    iso(132, 131.9050611, 0.00101),     // Ba-132
    iso(139, 138.9063563, 0.9991119),   // La-139
    iso(138, 137.9071149, 0.0008881),   // La-138
    iso(140, 139.9054431, 0.88450),     // Ce-140
    iso(142, 141.9092504, 0.11114),     // Ce-142
    iso(138, 137.905991, 0.00251),      // Ce-138
    iso(136, 135.90712921, 0.00185),    // Ce-136
    iso(141, 140.9076576, 1.0),         // Pr-141
    iso(142, 141.9077290, 0.27152),     // Nd-142
    iso(144, 143.9100930, 0.23798),     // Nd-144
    iso(146, 145.9131226, 0.17189),     // Nd-146
    iso(143, 142.9098200, 0.12174),     // Nd-143
    iso(145, 144.9125793, 0.08293),     // Nd-145
    iso(148, 147.9168993, 0.05756),     // Nd-148
    iso(150, 149.9209022, 0.05638),     // Nd-150
    iso(152, 151.9197397, 0.2675),      // Sm-152
    iso(154, 153.9222169, 0.2275),      // Sm-154
    iso(147, 146.9149044, 0.1499),      // Sm-147
    iso(149, 148.9171921, 0.1382),      // Sm-149
    iso(148, 147.9148292, 0.1124),      // Sm-148
    iso(150, 149.9172829, 0.0738),      // Sm-150
    iso(144, 143.9120065, 0.0307),      // Sm-144
    iso(153, 152.9212380, 0.5219),      // Eu-153
    iso(151, 150.9198578, 0.4781),      // Eu-151
    iso(158, 157.9241123, 0.2484),      // Gd-158
    iso(160, 159.9270624, 0.2186),      // Gd-160
    iso(156, 155.9221312, 0.2047),      // Gd-156
    iso(157, 156.9239686, 0.1565),      // Gd-157
    iso(155, 154.9226305, 0.1480),      // Gd-155
    iso(154, 153.9208741, 0.0218),      // Gd-154
    iso(152, 151.9197995, 0.0020),      // Gd-152
    iso(159, 158.9253547, 1.0),         // Tb-159
    iso(164, 163.9291819, 0.28260),     // Dy-164
    iso(162, 161.9268056, 0.25475),     // Dy-162
    iso(163, 162.9287383, 0.24896),     // Dy-163
    iso(161, 160.9269405, 0.18889),     // Dy-161
    iso(160, 159.9252046, 0.02329),     // Dy-160
    iso(158, 157.9244159, 0.00095),     // Dy-158
    iso(156, 155.9242847, 0.00056),     // Dy-156
    iso(165, 164.9303288, 1.0),         // Ho-165
    iso(166, 165.9302995, 0.33503),     // Er-166
    iso(168, 167.9323767, 0.26978),     // Er-168
    iso(167, 166.9320546, 0.22869),     // Er-167
    iso(170, 169.9354702, 0.14910),     // Er-170
    iso(164, 163.9292088, 0.01601),     // Er-164
    iso(162, 161.9287884, 0.00139),     // Er-162
    iso(169, 168.9342179, 1.0),         // Tm-169
    iso(174, 173.9388664, 0.32026),     // Yb-174
    iso(172, 171.9363859, 0.2168),      // Yb-172
    iso(173, 172.9382151, 0.16103),     // Yb-173
    iso(171, 170.9363302, 0.1409),      // Yb-171
    iso(176, 175.9425764, 0.12996),     // Yb-176
    iso(170, 169.9347664, 0.02982),     // Yb-170
    iso(168, 167.9338896, 0.00123),     // Yb-168
    iso(175, 174.9407752, 0.97401),     // Lu-175
    iso(176, 175.9426897, 0.02599),     // Lu-176
    iso(180, 179.9465570, 0.3508),      // Hf-180
    iso(178, 177.9437058, 0.2728),      // Hf-178
    iso(177, 176.9432277, 0.1860),      // Hf-177
    iso(179, 178.9458232, 0.1362),      // Hf-179
    iso(176, 175.9414076, 0.0526),      // Hf-176
    iso(174, 173.9400461, 0.0016),      // Hf-174
    iso(181, 180.9479958, 0.9998799),   // Ta-181
    iso(180, 179.9474648, 0.0001201),   // Ta-180
    iso(184, 183.95093092, 0.3064),     // W-184
    iso(186, 185.9543628, 0.2843),      // W-186
    iso(182, 181.94820394, 0.2650),     // W-182
    iso(183, 182.95022275, 0.1431),     // W-183
    iso(180, 179.9467108, 0.0012),      // W-180
    iso(187, 186.9557501, 0.6260),      // Re-187
    iso(185, 184.9529545, 0.3740),      // Re-185
    iso(192, 191.9614770, 0.4078),      // Os-192
    iso(190, 189.9584437, 0.2626),      // Os-190
    iso(189, 188.9581442, 0.1615),      // Os-189
    iso(188, 187.9558352, 0.1324),      // Os-188
    iso(187, 186.9557474, 0.0196),      // Os-187
    iso(186, 185.9538350, 0.0159),      // Os-186
    iso(184, 183.9524885, 0.0002),      // Os-184
    iso(193, 192.9629216, 0.627),       // Ir-193
    iso(191, 190.9605893, 0.373),       // Ir-191
    iso(195, 194.9647917, 0.3378),      // Pt-195
    iso(194, 193.9626809, 0.3286),      // Pt-194
    iso(196, 195.96495209, 0.2521),     // Pt-196
    iso(198, 197.9678949, 0.07356),     // Pt-198
    iso(192, 191.9610387, 0.00782),     // Pt-192
    iso(190, 189.9599297, 0.00012),     // Pt-190
    iso(197, 196.96656879, 1.0),        // Au-197
    iso(202, 201.97064340, 0.2986),     // Hg-202
    iso(200, 199.96832659, 0.2310),     // Hg-200
    iso(199, 198.96828064, 0.1687),     // Hg-199
    iso(201, 200.97030284, 0.1318),     // Hg-201
    iso(198, 197.96676860, 0.0997),     // Hg-198
    iso(204, 203.97349398, 0.0687),     // Hg-204
    iso(196, 195.9658326, 0.0015),      // Hg-196
    iso(205, 204.9744278, 0.7048),      // Tl-205
    iso(203, 202.9723446, 0.2952),      // Tl-203
    iso(208, 207.9766525, 0.524),       // Pb-208
    iso(206, 205.9744657, 0.241),       // Pb-206
    iso(207, 206.9758973, 0.221),       // Pb-207
    iso(204, 203.9730440, 0.014),       // Pb-204
    iso(209, 208.9803991, 1.0),         // Bi-209
    iso(232, 232.0380558, 1.0),         // Th-232
    iso(231, 231.0358842, 1.0),         // Pa-231
    iso(238, 238.0507884, 0.992742),    // U-238
    iso(235, 235.0439301, 0.007204),    // U-235
    iso(234, 234.0409523, 0.000054),    // U-234
];

/// Where each element's isotopes start in [`ISOTOPE_TABLE`]; see there.
pub const ISOTOPE_OFFSETS: [u16; 120] = [
    0, 0, 2, 4, 6, 7, 9, 11, 13, 16, 17, 20, 21, 24, 25, 28, 29, 33, 35, 38, 41, 47, 48, 53, 55,
    59, 60, 64, 65, 70, 72, 77, 79, 84, 85, 91, 93, 99, 101, 105, 106, 111, 112, 119, 119, 126,
    127, 133, 135, 143, 145, 155, 157, 165, 166, 175, 176, 183, 185, 189, 190, 197, 197, 204, 206,
    213, 214, 221, 222, 228, 229, 236, 238, 244, 246, 251, 253, 260, 262, 268, 269, 276, 278, 282,
    283, 283, 283, 283, 283, 283, 283, 284, 285, 288, 288, 288, 288, 288, 288, 288, 288, 288, 288,
    288, 288, 288, 288, 288, 288, 288, 288, 288, 288, 288, 288, 288, 288, 288, 288, 288,
];

/// An element's natural isotopes, most abundant first; empty for an element
/// with none, or for a number that is not an element.
pub const fn isotopes_of(atomic_number: u8) -> &'static [Isotope] {
    let z = atomic_number as usize;
    if z + 1 >= ISOTOPE_OFFSETS.len() {
        return &[];
    }
    let (start, end) = (ISOTOPE_OFFSETS[z] as usize, ISOTOPE_OFFSETS[z + 1] as usize);
    ISOTOPE_TABLE.split_at(end).0.split_at(start).1
}

pub trait ElementProperties {
    fn atomic_number(&self) -> Option<u8>;
    fn atomic_symbol(&self) -> Option<&str>;
    fn monoisotopic_mass(&self) -> Option<f64>;
    fn standard_atomic_weight(&self) -> Option<f64> {
        self.atomic_number()
            .and_then(|n| STANDARD_ATOMIC_WEIGHTS.get(n as usize).copied())?
    }
    /// The Pauling electronegativity of the element
    /// <https://en.wikipedia.org/wiki/Electronegativities_of_the_elements_(data_page)>
    /// The values are scaled by 100, so hydrogen's 2.20 reads 220.
    /// The return type was chosen to be u16 as it is the smallest integer type that can hold all the values
    fn electronegativity(&self) -> Option<u16> {
        self.atomic_number()
            .and_then(|n| ELECTRONEGATIVITIES_PAULING.get(n as usize).copied())?
    }
    /// The Allen electronegativity of the element, scaled by 1000, so
    /// hydrogen's 2.300 reads 2300.
    /// <https://en.wikipedia.org/wiki/Electronegativities_of_the_elements_(data_page)>
    /// The return type was chosen to be u16 as it is the smallest integer type that can hold all the values
    fn electronegativity_allen(&self) -> Option<u16> {
        self.atomic_number()
            .and_then(|n| ELECTRONEGATIVITIES_ALLEN.get(n as usize).copied())?
    }
    fn is_valid_element(&self) -> bool {
        self.atomic_number().is_some()
    }
    /// This function returns the typical oxidation states of the element
    /// The values are sorted in increasing order
    /// For an exhaustive list of oxidation states use the `oxidation_states_exhaustive` function
    fn oxidation_states(&self) -> Option<OxidationStateIter> {
        self.atomic_number().map(|n| {
            let oxidation_states = OXIDATION_STATES[n as usize]?;
            Some(OxidationStateIter::new(oxidation_states))
        })?
    }
    fn oxidation_states_exhaustive(&self) -> Option<OxidationStateExhaustiveIter> {
        self.atomic_number().map(|n| {
            let oxidation_states = OXIDATION_STATES_EXHAUSTIVE[n as usize]?;
            Some(OxidationStateExhaustiveIter::new(oxidation_states))
        })?
    }
    fn isotopes(&self) -> Option<IsotopeIter> {
        self.atomic_number()
            .map(|n| IsotopeIter::new(isotopes_of(n)))
    }
    fn valencies(&self) -> Option<ValencyIter> {
        self.atomic_number().map(|n| {
            let valencies = VALENCIES[n as usize]?;
            Some(ValencyIter::new(valencies))
        })?
    }
    fn covalent_radius(&self) -> Option<f64> {
        self.atomic_number()
            .and_then(|n| COVALENT_RADII.get(n as usize).copied())
    }
    /// The MASS NUMBER of the element's most abundant isotope, or `None` for an
    /// element with no stable isotope.
    fn most_abundant_isotope(&self) -> Option<u16> {
        self.isotopes()
            .and_then(|mut isotopes| isotopes.next())
            .map(|isotope| isotope.mass_number)
    }
}

/// A symbol in any capitalisation; [`ElementProperties::atomic_symbol`] gives
/// it back in the conventional one, and nothing for a symbol that is not an
/// element's.
impl ElementProperties for &str {
    fn atomic_number(&self) -> Option<u8> {
        atomic_numbers(self)
    }
    fn atomic_symbol(&self) -> Option<&str> {
        self.atomic_number().map(|n| ATOMIC_SYMBOLS[n as usize])
    }
    fn monoisotopic_mass(&self) -> Option<f64> {
        self.atomic_number()
            .map(|n| MONOISOTOPIC_MASSES[n as usize])
    }
}

// Can't make this generic due to the &str impl
impl ElementProperties for u8 {
    fn atomic_number(&self) -> Option<u8> {
        if *self < 1 || *self > 118 {
            None
        } else {
            Some(*self)
        }
    }
    fn atomic_symbol(&self) -> Option<&str> {
        self.atomic_number().map(|n| ATOMIC_SYMBOLS[n as usize])
    }
    fn monoisotopic_mass(&self) -> Option<f64> {
        self.atomic_number()
            .map(|n| MONOISOTOPIC_MASSES[n as usize])
    }
}

impl ElementProperties for u16 {
    fn atomic_number(&self) -> Option<u8> {
        if *self < 1 || *self > 118 {
            None
        } else {
            Some(*self as u8)
        }
    }
    fn atomic_symbol(&self) -> Option<&str> {
        self.atomic_number().map(|n| ATOMIC_SYMBOLS[n as usize])
    }
    fn monoisotopic_mass(&self) -> Option<f64> {
        self.atomic_number()
            .map(|n| MONOISOTOPIC_MASSES[n as usize])
    }
}

impl ElementProperties for u32 {
    fn atomic_number(&self) -> Option<u8> {
        if *self < 1 || *self > 118 {
            None
        } else {
            Some(*self as u8)
        }
    }
    fn atomic_symbol(&self) -> Option<&str> {
        self.atomic_number().map(|n| ATOMIC_SYMBOLS[n as usize])
    }
    fn monoisotopic_mass(&self) -> Option<f64> {
        self.atomic_number()
            .map(|n| MONOISOTOPIC_MASSES[n as usize])
    }
}

impl ElementProperties for u64 {
    fn atomic_number(&self) -> Option<u8> {
        if *self < 1 || *self > 118 {
            None
        } else {
            Some(*self as u8)
        }
    }
    fn atomic_symbol(&self) -> Option<&str> {
        self.atomic_number().map(|n| ATOMIC_SYMBOLS[n as usize])
    }
    fn monoisotopic_mass(&self) -> Option<f64> {
        self.atomic_number()
            .map(|n| MONOISOTOPIC_MASSES[n as usize])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hybridization {
    Sp3,
    Sp2,
    Sp,
    /// Specific to Sulfoxides
    So,
    /// Specific to Sulfones
    So2,
    Unspecified,
}

/// Returns the Gasteiger (a, b, c) parameters based on atomic number (u8) and Hybridization.
/// Data sourced directly from RDKit's GasteigerParams.cpp see: <https://github.com/rdkit/rdkit/blob/872b054d5caa868da0ab7e8a616760ca306e95ff/Code/GraphMol/PartialCharges/GasteigerParams.cpp>
pub fn get_gasteiger_params(atomic_number: u8, mode: Hybridization) -> Option<(f64, f64, f64)> {
    match (atomic_number, mode) {
        // H (Hydrogen)
        (1, Hybridization::Unspecified) => Some((7.17, 6.24, -0.56)),

        // Be (Beryllium)
        (4, Hybridization::Sp3) => Some((3.845, 6.755, 3.165)),
        (4, Hybridization::Sp2) => Some((4.005, 6.725, 3.035)),

        // B (Boron)
        (5, Hybridization::Sp3) => Some((5.980, 6.820, 1.605)),
        (5, Hybridization::Sp2) => Some((6.420, 6.807, 1.322)),

        // C (Carbon)
        (6, Hybridization::Sp3) => Some((7.98, 9.18, 1.88)),
        (6, Hybridization::Sp2) => Some((8.79, 9.32, 1.51)),
        (6, Hybridization::Sp) => Some((10.39, 9.45, 0.73)),

        // N (Nitrogen)
        (7, Hybridization::Sp3) => Some((11.54, 10.82, 1.36)),
        (7, Hybridization::Sp2) => Some((12.87, 11.15, 0.85)),
        (7, Hybridization::Sp) => Some((15.68, 11.7, -0.27)),

        // O (Oxygen)
        (8, Hybridization::Sp3) => Some((14.18, 12.92, 1.39)),
        (8, Hybridization::Sp2) => Some((17.07, 13.79, 0.47)),

        // F (Fluorine)
        (9, Hybridization::Sp3) => Some((14.66, 13.85, 2.31)),

        // Mg (Magnesium)
        (12, Hybridization::Sp3) => Some((3.300, 5.587, 2.447)),
        (12, Hybridization::Sp2) => Some((3.565, 5.572, 2.197)),
        (12, Hybridization::Sp) => Some((4.040, 5.472, 1.823)),

        // Al (Aluminum)
        (13, Hybridization::Sp3) => Some((5.375, 4.953, 0.867)),
        (13, Hybridization::Sp2) => Some((5.795, 5.020, 0.695)),

        // Si (Silicon)
        (14, Hybridization::Sp3) => Some((7.300, 6.567, 0.657)),
        (14, Hybridization::Sp2) => Some((7.905, 6.748, 0.443)),
        (14, Hybridization::Sp) => Some((9.065, 7.027, -0.002)),

        // P (Phosphorus)
        (15, Hybridization::Sp3) => Some((8.90, 8.24, 0.96)),
        (15, Hybridization::Sp2) => Some((9.665, 8.530, 0.735)),

        // S (Sulfur)
        (16, Hybridization::Sp3) => Some((10.14, 9.13, 1.38)),
        (16, Hybridization::Sp2) => Some((10.88, 9.49, 1.33)),
        (16, Hybridization::So) => Some((10.14, 9.13, 1.38)),
        (16, Hybridization::So2) => Some((12.00, 10.81, 1.20)),

        // Cl (Chlorine)
        (17, Hybridization::Sp3) => Some((11.00, 9.69, 1.35)),

        // Br (Bromine)
        (35, Hybridization::Sp3) => Some((10.08, 8.47, 1.16)),

        // I (Iodine)
        (53, Hybridization::Sp3) => Some((9.9, 7.96, 0.96)),

        // X (Dummy atom, represented as atomic number 0)
        (0, Hybridization::Unspecified) => Some((0.00, 0.00, 0.00)),

        // Fallback for missing elements or unrecognized hybridization states
        _ => None,
    }
}

/// Bondi-style van der Waals radii in angstroms, keyed by atomic number.
/// This sparse table covers common organic elements. Hydrogen uses 1.20 Å,
/// not the smaller crystal-contact revision. Missing elements have no entry;
/// choosing a fallback radius is the caller's policy.
pub const BONDI_VDW_RADII_ANGSTROM: &[(u8, f64)] = &[
    (1, 1.20),  // H
    (6, 1.70),  // C
    (7, 1.55),  // N
    (8, 1.52),  // O
    (9, 1.47),  // F
    (15, 1.80), // P
    (16, 1.80), // S
    (17, 1.75), // Cl
    (35, 1.85), // Br
    (53, 1.98), // I
];

#[cfg(test)]
// The tables are indexed by atomic number, so the tests walk them that way.
#[allow(clippy::needless_range_loop)]
mod tests {
    use super::*;

    /// Number of elements, ignoring the padding entry at index 0.
    const ELEMENTS: usize = 118;

    /// Every table is indexed by atomic number, so they all need the padding
    /// entry and they all need to be the same length.
    #[test]
    fn every_table_is_indexed_by_atomic_number() {
        assert_eq!(STANDARD_ATOMIC_WEIGHTS.len(), ELEMENTS + 1);
        assert_eq!(COVALENT_RADII.len(), ELEMENTS + 1);
        assert_eq!(VALENCIES.len(), ELEMENTS + 1);
        assert_eq!(MONOISOTOPIC_MASSES.len(), ELEMENTS + 1);
        assert_eq!(VALENCE_ELECTRONS.len(), ELEMENTS + 1);
        assert_eq!(ATOMIC_SYMBOLS.len(), ELEMENTS + 1);
        assert_eq!(ELECTRONEGATIVITIES_PAULING.len(), ELEMENTS + 1);
        assert_eq!(ELECTRONEGATIVITIES_ALLEN.len(), ELEMENTS + 1);
        assert_eq!(OXIDATION_STATES.len(), ELEMENTS + 1);
        assert_eq!(OXIDATION_STATES_EXHAUSTIVE.len(), ELEMENTS + 1);
        assert_eq!(ISOTOPE_OFFSETS.len(), ELEMENTS + 2);
    }

    /// A symbol has to map back to the atomic number it is stored under.
    ///
    /// Exactly as handed out, with no uppercasing on the way in. The lookup
    /// used to accept only the uppercase form while `ATOMIC_SYMBOLS` returns
    /// the conventional mixed case, so the crate would not take back its own
    /// output and this test had to launder it through `to_uppercase()` to
    /// pass -- which hid the problem rather than catching it.
    #[test]
    fn symbols_and_atomic_numbers_agree() {
        for (atomic_number, symbol) in ATOMIC_SYMBOLS.iter().enumerate().skip(1) {
            assert_eq!(
                atomic_numbers(symbol),
                Some(atomic_number as u8),
                "{symbol} does not map back to {atomic_number}"
            );
        }
    }

    /// Capitalisation does not change which element a symbol names.
    #[test]
    fn symbol_lookup_ignores_case() {
        for (atomic_number, symbol) in ATOMIC_SYMBOLS.iter().enumerate().skip(1) {
            let expected = Some(atomic_number as u8);
            assert_eq!(atomic_numbers(&symbol.to_uppercase()), expected, "{symbol}");
            assert_eq!(atomic_numbers(&symbol.to_lowercase()), expected, "{symbol}");
            assert_eq!(symbol.atomic_number(), expected, "{symbol}");
        }
        // Including the mixed case nobody writes, since nothing distinguishes it.
        assert_eq!(atomic_numbers("hE"), Some(2));
        assert_eq!(atomic_numbers("fE"), Some(26));
    }

    /// Anything that is not one or two ASCII letters is not a symbol.
    ///
    /// The multi-byte cases matter: uppercasing runs over raw bytes, so a
    /// character that does not fit in one must be rejected rather than folded
    /// into something that accidentally matches.
    #[test]
    fn non_symbols_are_rejected() {
        for input in [
            "", "Xx", "Q", "Zzz", "H2", "  ", "\u{e9}", "\u{4e2d}", "H\u{e9}",
        ] {
            assert_eq!(
                atomic_numbers(input),
                None,
                "{input:?} was taken for an element"
            );
        }
    }

    /// ISOTOPE_TABLE is ordered by decreasing abundance, which is the whole reason
    /// entry 0 can be read as "the most abundant one".
    #[test]
    fn isotopes_are_ordered_by_decreasing_abundance() {
        for atomic_number in 1..=ELEMENTS {
            let mut previous = f64::INFINITY;
            for isotope in isotopes_of(atomic_number as u8) {
                assert!(
                    isotope.abundance <= previous,
                    "{} is not ordered by abundance",
                    ATOMIC_SYMBOLS[atomic_number]
                );
                previous = isotope.abundance;
            }
        }
    }

    /// An abundance is a fraction, and the fractions of one element cannot add
    /// up to more than the whole.
    ///
    /// Every natural isotope is in the table, so they add up to one, to the
    /// precision NIST gives. What this also catches is
    /// a value that is not an abundance at all, which is exactly how thorium
    /// and uranium were broken -- each carried a leading entry whose abundance
    /// field held the element's standard atomic weight, so it sorted ahead of
    /// the real most abundant nuclide and everything downstream read the wrong
    /// isotope.
    #[test]
    fn abundances_are_fractions() {
        for atomic_number in 1..=ELEMENTS {
            let mut total = 0.0;
            for isotope in isotopes_of(atomic_number as u8) {
                assert!(
                    isotope.abundance > 0.0 && isotope.abundance <= 1.0,
                    "{} has an abundance of {}, which is not a fraction",
                    ATOMIC_SYMBOLS[atomic_number],
                    isotope.abundance
                );
                total += isotope.abundance;
            }
            assert!(
                total == 0.0 || (total - 1.0).abs() < 2e-3,
                "{} abundances sum to {total}",
                ATOMIC_SYMBOLS[atomic_number]
            );
        }
    }

    /// Every natural isotope is there, not the first four.
    #[test]
    fn elements_with_many_isotopes_have_all_of_them() {
        for (atomic_number, count) in [(34, 6), (48, 8), (50, 10), (54, 9), (80, 7)] {
            assert_eq!(isotopes_of(atomic_number).len(), count, "{atomic_number}");
        }
        assert!(isotopes_of(0).is_empty());
        assert!(isotopes_of(43).is_empty());
        assert!(isotopes_of(200).is_empty());
        assert_eq!(34u8.isotopes().unwrap().len(), 6);
    }

    /// The mass number is the nucleon count the mass rounds to.
    #[test]
    fn mass_numbers_match_masses() {
        for isotope in ISOTOPE_TABLE {
            assert_eq!(isotope.mass.round() as u16, isotope.mass_number);
        }
    }

    /// A nuclide's mass is close to its nucleon count, and its nucleon count is
    /// at least the proton count.
    #[test]
    fn isotope_masses_are_near_a_whole_number_of_nucleons() {
        for atomic_number in 1..=ELEMENTS {
            for isotope in isotopes_of(atomic_number as u8) {
                let nucleons = isotope.mass.round();
                assert!(
                    (isotope.mass - nucleons).abs() < 0.2,
                    "{} has a nuclide mass of {}, which is not near a whole number",
                    ATOMIC_SYMBOLS[atomic_number],
                    isotope.mass
                );
                assert!(
                    nucleons >= atomic_number as f64,
                    "{} has a nuclide with fewer nucleons than protons",
                    ATOMIC_SYMBOLS[atomic_number]
                );
            }
        }
    }

    /// MONOISOTOPIC_MASSES is derived from ISOTOPE_TABLE, and has to stay that way.
    ///
    /// This is the invariant that was violated for years: the two were
    /// maintained separately and this one drifted onto each element's lightest
    /// isotope rather than its most abundant.
    #[test]
    fn monoisotopic_masses_come_from_the_isotope_table() {
        for atomic_number in 1..=ELEMENTS {
            if let Some(isotope) = isotopes_of(atomic_number as u8).first() {
                assert_eq!(
                    MONOISOTOPIC_MASSES[atomic_number], isotope.mass,
                    "{} disagrees with its isotope table entry",
                    ATOMIC_SYMBOLS[atomic_number]
                );
            } else {
                assert!(
                    MONOISOTOPIC_MASSES[atomic_number] > 0.0,
                    "{} has no mass at all",
                    ATOMIC_SYMBOLS[atomic_number]
                );
            }
        }
    }

    /// Spot checks for the elements the drift actually broke, so a regression
    /// names itself instead of showing up as a wrong molecular mass much later.
    #[test]
    fn the_most_abundant_isotope_is_not_the_lightest_one() {
        for (symbol, expected) in [
            ("HE", 4.00260325413),
            ("LI", 7.0160034366),
            ("B", 11.00930536),
            ("FE", 55.93493633),
            ("TH", 232.0380558),
            ("U", 238.0507884),
        ] {
            assert_eq!(
                symbol.monoisotopic_mass(),
                Some(expected),
                "{symbol} is back on its lightest isotope"
            );
        }
    }

    /// A mass number is a count of nucleons, so it is the rounded nuclide mass.
    ///
    /// Truncating instead gave oxygen 15 and fluorine 18: the mass defect puts
    /// almost every nuclide just below its integer.
    #[test]
    fn the_most_abundant_isotope_is_a_mass_number() {
        for (symbol, expected) in [("H", 1), ("C", 12), ("O", 16), ("F", 19), ("FE", 56)] {
            assert_eq!(symbol.most_abundant_isotope(), Some(expected), "{symbol}");
        }
        for atomic_number in 1..=ELEMENTS as u8 {
            let Some(mass_number) = atomic_number.most_abundant_isotope() else {
                continue;
            };
            assert_eq!(
                f64::from(mass_number),
                MONOISOTOPIC_MASSES[atomic_number as usize].round(),
                "{} mass number does not match its mass",
                ATOMIC_SYMBOLS[atomic_number as usize]
            );
        }
    }

    /// An element with no stable isotope cannot report a most abundant one.
    #[test]
    fn unstable_elements_have_no_most_abundant_isotope() {
        for symbol in ["TC", "PM", "PO", "RN", "PU", "OG"] {
            assert_eq!(symbol.most_abundant_isotope(), None, "{symbol}");
            assert!(
                symbol.monoisotopic_mass().is_some_and(|m| m > 0.0),
                "{symbol}"
            );
        }
    }

    /// For an element with several isotopes the most abundant one sits near the
    /// standard atomic weight, which is the abundance-weighted average.
    ///
    /// The bound is loose on purpose. The most abundant nuclide need not be the
    /// one nearest the average: tellurium's Te-130 is 2.3 units above a weight
    /// of 127.6 because six of its eight isotopes are lighter, and neodymium
    /// sits 2.3 below for the mirror-image reason. What this still catches is a
    /// nuclide several mass units out, which is what picking the lightest
    /// isotope produced -- helium was off by one, iron by two, uranium by five.
    #[test]
    fn monoisotopic_masses_track_the_standard_atomic_weights() {
        for atomic_number in 1..=ELEMENTS {
            let Some(weight) = STANDARD_ATOMIC_WEIGHTS[atomic_number] else {
                continue;
            };
            if isotopes_of(atomic_number as u8).is_empty() {
                continue; // handled exactly by the next test
            }
            let mass = MONOISOTOPIC_MASSES[atomic_number];
            assert!(
                (mass - weight).abs() < 3.0,
                "{}: most abundant isotope {mass} is far from its atomic weight {weight}",
                ATOMIC_SYMBOLS[atomic_number]
            );
        }
    }

    /// An element with no stable isotope has no average to be near, so the two
    /// tables have to name the same nuclide outright.
    ///
    /// Radon disagreed by eleven mass units, naming Rn-211 here and Rn-222
    /// there, and radium, technetium, neptunium and plutonium disagreed too.
    #[test]
    fn unstable_elements_name_one_nuclide_in_both_tables() {
        for atomic_number in 1..=ELEMENTS {
            if !isotopes_of(atomic_number as u8).is_empty() {
                continue;
            }
            let Some(weight) = STANDARD_ATOMIC_WEIGHTS[atomic_number] else {
                continue; // element 95 and up: no weight to check against
            };
            assert_eq!(
                MONOISOTOPIC_MASSES[atomic_number].round(),
                weight.round(),
                "{}: nuclide {} here, {weight} in the atomic weights",
                ATOMIC_SYMBOLS[atomic_number],
                MONOISOTOPIC_MASSES[atomic_number]
            );
        }
    }

    #[test]
    fn symbols_come_back_in_their_conventional_case() {
        assert_eq!("fe".atomic_symbol(), Some("Fe"));
        assert_eq!("CL".atomic_symbol(), Some("Cl"));
        assert_eq!("Xx".atomic_symbol(), None);
        assert_eq!("Xx".monoisotopic_mass(), None);
    }

    #[test]
    fn numbers_that_are_not_elements_have_no_properties() {
        assert_eq!(0u8.atomic_symbol(), None);
        assert_eq!(0u8.monoisotopic_mass(), None);
        assert_eq!(119u16.atomic_symbol(), None);
        assert_eq!(119u32.monoisotopic_mass(), None);
        assert_eq!(6u64.atomic_symbol(), Some("C"));
    }

    #[test]
    fn derived_constants_follow_from_the_defining_ones() {
        // CODATA 2018 prints these two as exact, cut off after ten digits.
        assert!((MOLAR_VOLUME_M3_PER_MOL - 22.413_969_54e-3).abs() < 1e-11);
        assert!((MOLAR_PLANCK_J_S_PER_MOL - 3.990_312_712e-10).abs() < 1e-19);
        assert!((HARTREE_KCAL_PER_MOL - 627.509_474_063).abs() < 1e-9);
    }

    #[test]
    fn scaled_electronegativities_are_not_truncated() {
        // 2.55 * 100 is 254.99999999999997 in floating point; a table built by
        // truncating read carbon as 254.
        assert_eq!(6u8.electronegativity(), Some(255));
        assert_eq!(8u8.electronegativity(), Some(344));
        assert_eq!(1u8.electronegativity(), Some(220));
        assert_eq!(6u8.electronegativity_allen(), Some(2544));
    }

    #[test]
    fn lutetium_and_hafnium_radii_are_in_order() {
        assert_eq!(71u8.covalent_radius(), Some(1.87));
        assert_eq!(72u8.covalent_radius(), Some(1.75));
    }
}
