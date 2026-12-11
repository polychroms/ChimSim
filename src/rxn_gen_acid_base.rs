//! Programmatic acid-base reaction preset generator (`ReactionCategory::AcidBase`).
//!
//! Covers six authentic acid-base subdomains with full English and Romanian metadata:
//! 1. Aqueous mineral & organic acids × metal hydroxides -> salt + H2O(l)
//! 2. Mineral & organic acids × basic metal oxides -> salt + H2O(l)
//! 3. Acid anhydrides × alkali/alkaline-earth hydroxides -> salt + H2O(l) (and excess CO2/SO2 scrubbing)
//! 4. Acids × ammonia & organic amines -> ammonium/alkylammonium salts (proton transfer)
//! 5. Amphoteric oxides/hydroxides + strong alkali hydroxides -> hydroxo-metallates & oxo-metallates
//! 6. Acidic salts + strong bases -> normal salts + H2O(l) & stepwise polyprotic neutralizations

use std::collections::HashSet;

use crate::types::ReactionCategory;

use super::{eq_signature_owned, ionic_formula, GenReaction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SaltStyle {
    /// Standard inorganic/molecular order via `ionic_formula`: e.g. `NaCl`, `Ca(NO3)2`, `Na3C6H5O7`.
    CationFirst,
    /// Carboxylate/sulfonate order matching `substances_salts.rs`: e.g. `CH3COONa`, `(CH3COO)2Ca`.
    AnionFirst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AcidStrength {
    /// Strong mineral/sulfonic acid (`HCl`, `H2SO4`, `HNO3`, `HClO4`, `CH3SO3H`, etc.).
    Strong,
    /// Moderate-to-strong organic/mineral acid (`HF`, `H3PO4`, `HIO3`, `H3NSO3`, `H2C2O4`, `CF3COOH`, `CCl3COOH`).
    Moderate,
    /// Standard weak organic carboxylic/hydroxy acid (`HCOOH`, `CH3COOH`, `C6H8O7`, `C4H6O6`, `C3H6O3`, etc.).
    Weak,
    /// Very weak acid (`HCN`, `H3BO3`) that reacts cleanly only with strong alkali/alkaline-earth bases.
    VeryWeak,
}

#[derive(Debug, Clone, Copy)]
struct AcidSpec {
    slug: &'static str,
    formula: &'static str,
    phase: &'static str,
    en: &'static str,
    ro: &'static str,
    anion: &'static str,
    anion_charge: u8,
    en_salt_suffix: &'static str,
    ro_salt_prefix: &'static str,
    style: SaltStyle,
    strength: AcidStrength,
    oxidizing: bool,
    reducing: bool,
    poorly_soluble_acid: bool,
    fume_hood: bool,
    plastic_vessel: bool,
}

#[derive(Debug, Clone, Copy)]
struct HydroxideSpec {
    slug: &'static str,
    formula: &'static str,
    phase: &'static str,
    cation: &'static str,
    charge: u8,
    en: &'static str,
    ro: &'static str,
    en_cation: &'static str,
    ro_cation: &'static str,
    en_solid_desc: &'static str,
    ro_solid_desc: &'static str,
    strong_soluble: bool,
    group12: bool,
    refractory_weak: bool,
    reductant: bool,
    oxidizes_iodide: bool,
}

#[derive(Debug, Clone, Copy)]
struct OxideSpec {
    slug: &'static str,
    formula: &'static str,
    cation: &'static str,
    charge: u8,
    en: &'static str,
    ro: &'static str,
    en_cation: &'static str,
    ro_cation: &'static str,
    en_desc: &'static str,
    ro_desc: &'static str,
    strongly_basic: bool,
    refractory: bool,
    reductant: bool,
    oxidizes_iodide: bool,
    needs_heat: bool,
}

#[derive(Debug, Clone, Copy)]
struct AnhydrideSpec {
    slug: &'static str,
    formula: &'static str,
    phase: &'static str,
    en: &'static str,
    ro: &'static str,
    anion: &'static str,
    anion_charge: u8,
    en_salt_suffix: &'static str,
    ro_salt_prefix: &'static str,
    needs_heat: bool,
    allow_mg: bool,
    fume_hood: bool,
}

#[derive(Debug, Clone, Copy)]
struct AmineSpec {
    slug: &'static str,
    formula: &'static str,
    phase: &'static str,
    en: &'static str,
    ro: &'static str,
    cation: &'static str,
    cation_charge: u8,
    bracket_cation: bool,
    en_cation: &'static str,
    ro_cation: &'static str,
    weak_aromatic: bool,
    reductant: bool,
    fume_hood: bool,
}

#[derive(Debug, Clone, Copy)]
struct StrongBaseSpec {
    slug: &'static str,
    formula: &'static str,
    phase: &'static str,
    cation: &'static str,
    charge: u8,
    en: &'static str,
    ro: &'static str,
    en_cation: &'static str,
    ro_cation: &'static str,
}

struct Emitter {
    out: Vec<GenReaction>,
    seen_ids: HashSet<String>,
    seen_sigs: HashSet<(Vec<String>, Vec<String>)>,
}

impl Emitter {
    fn new() -> Self {
        Self {
            out: Vec::with_capacity(1800),
            seen_ids: HashSet::with_capacity(1800),
            seen_sigs: HashSet::with_capacity(1800),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        id: String,
        name: String,
        ro_name: String,
        reactants: Vec<(String, &'static str)>,
        products: Vec<(String, &'static str)>,
        reversible: bool,
        conditions: String,
        ro_conditions: String,
        dh_kj_mol: Option<f64>,
        observations: String,
        ro_observations: String,
    ) {
        if !self.seen_ids.insert(id.clone()) {
            return;
        }
        let sig = eq_signature_owned(&reactants, &products);
        if !self.seen_sigs.insert(sig) {
            self.seen_ids.remove(&id);
            return;
        }
        self.out.push(GenReaction {
            id,
            name,
            ro_name,
            category: ReactionCategory::AcidBase,
            reactants,
            products,
            reversible,
            conditions,
            ro_conditions,
            dh_kj_mol,
            observations,
            ro_observations,
        });
    }
}

fn gcd_u8(mut a: u8, mut b: u8) -> u8 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

fn lcm_u8(a: u8, b: u8) -> u8 {
    (a / gcd_u8(a, b)) * b
}

fn build_salt_formula(
    cation: &str,
    c_charge: u8,
    anion: &str,
    a_charge: u8,
    style: SaltStyle,
) -> String {
    match style {
        SaltStyle::CationFirst => ionic_formula(cation, c_charge, anion, a_charge),
        SaltStyle::AnionFirst => {
            debug_assert_eq!(a_charge, 1);
            if c_charge == 1 {
                format!("{anion}{cation}")
            } else {
                format!("({anion}){c_charge}{cation}")
            }
        }
    }
}

fn build_bracket_ionic(
    cation: &str,
    c_charge: u8,
    bracket_cation: bool,
    anion: &str,
    a_charge: u8,
    bracket_anion: bool,
) -> String {
    let g = gcd_u8(c_charge, a_charge);
    let c_cnt = a_charge / g;
    let a_cnt = c_charge / g;
    let mut out = String::new();
    push_part(&mut out, cation, c_cnt, bracket_cation);
    push_part(&mut out, anion, a_cnt, bracket_anion);
    out
}

fn is_polyatomic(ion: &str) -> bool {
    let mut upper = 0usize;
    let mut has_digit = false;
    for ch in ion.chars() {
        if ch.is_ascii_uppercase() {
            upper += 1;
        } else if ch.is_ascii_digit() {
            has_digit = true;
        }
    }
    upper > 1 || has_digit
}

fn push_part(out: &mut String, ion: &str, count: u8, bracket: bool) {
    if bracket {
        out.push('[');
        out.push_str(ion);
        out.push(']');
        if count > 1 {
            out.push_str(&count.to_string());
        }
    } else if count <= 1 {
        out.push_str(ion);
    } else if is_polyatomic(ion) {
        out.push('(');
        out.push_str(ion);
        out.push(')');
        out.push_str(&count.to_string());
    } else {
        out.push_str(ion);
        out.push_str(&count.to_string());
    }
}

/// Accurate aqueous/solid phase classification for inorganic and organic salts in water at 25 °C.
fn salt_phase(cation: &str, anion: &str) -> &'static str {
    let is_heavy_alkali = matches!(cation, "K" | "Rb" | "Cs");
    let is_alkali_no_li = matches!(cation, "Na" | "K" | "Rb" | "Cs");
    let is_alkali = matches!(cation, "Li" | "Na" | "K" | "Rb" | "Cs");

    match anion {
        "NO3" | "NO2" | "ClO" | "ClO3" | "H2NSO3" | "CH3SO3" | "CF3COO" | "CCl3COO" | "H2PO2" => {
            if cation == "Cs" && anion == "ClO3" {
                "s"
            } else {
                "aq"
            }
        }
        "ClO4" | "BF4" => {
            if is_heavy_alkali {
                "s"
            } else {
                "aq"
            }
        }
        "Cl" => {
            if matches!(cation, "Ag" | "Pb") {
                "s"
            } else {
                "aq"
            }
        }
        "Br" => {
            if matches!(cation, "Ag" | "Pb" | "Hg") {
                "s"
            } else {
                "aq"
            }
        }
        "I" => {
            if matches!(cation, "Ag" | "Pb" | "Hg" | "Bi") {
                "s"
            } else {
                "aq"
            }
        }
        "F" => {
            if matches!(cation, "Na" | "K" | "Rb" | "Cs" | "Ag" | "Be" | "Sn") {
                "aq"
            } else {
                "s"
            }
        }
        "SO4" => {
            if matches!(cation, "Ba" | "Sr" | "Pb" | "Ca" | "Ag" | "Hg" | "Bi") {
                "s"
            } else {
                "aq"
            }
        }
        "PO4" | "AsO4" => {
            if is_alkali_no_li {
                "aq"
            } else {
                "s"
            }
        }
        "CO3" | "SiO3" => {
            if is_alkali_no_li {
                "aq"
            } else {
                "s"
            }
        }
        "SO3" | "BO2" | "SeO3" | "VO3" | "HPO3" => {
            if is_alkali {
                "aq"
            } else {
                "s"
            }
        }
        "MoO4" | "WO4" => {
            if is_alkali || cation == "Mg" {
                "aq"
            } else {
                "s"
            }
        }
        "CrO4" => {
            if is_alkali || matches!(cation, "Mg" | "Ca") {
                "aq"
            } else {
                "s"
            }
        }
        "CN" => "aq",
        "BrO3" => {
            if matches!(cation, "Ba" | "Pb" | "Ag" | "Hg") {
                "s"
            } else {
                "aq"
            }
        }
        "IO3" => {
            if is_alkali || cation == "Mg" {
                "aq"
            } else {
                "s"
            }
        }
        "C2O4" => {
            if is_alkali || cation == "Be" {
                "aq"
            } else {
                "s"
            }
        }
        "C6H5O7" => {
            if is_alkali || matches!(cation, "Mg" | "Al" | "Fe" | "Cr") {
                "aq"
            } else {
                "s"
            }
        }
        "C4H4O6" | "C4H4O5" => {
            if is_alkali || matches!(cation, "Mg" | "Al" | "Fe" | "Cr") {
                "aq"
            } else {
                "s"
            }
        }
        "HCOO" | "CH3COO" | "C2H5COO" | "C3H7COO" | "HOCH2COO" | "C3H5O3" => {
            if cation == "Ag" && anion != "C3H5O3" {
                "s"
            } else {
                "aq"
            }
        }
        "C6H5COO" | "C7H5O3" => {
            if is_alkali || matches!(cation, "Mg" | "Ca" | "Sr" | "Ba" | "Zn" | "Mn" | "Co" | "Ni")
            {
                "aq"
            } else {
                "s"
            }
        }
        _ => "aq",
    }
}

/// Solution color `(en, ro)` for an aqueous metal salt, using feminine singular Romanian for `o soluție ...`.
fn aq_solution_color(cation: &str, charge: u8, anion: &str) -> (&'static str, &'static str) {
    if anion == "CrO4" {
        return ("bright yellow", "galbenă intens");
    }
    match (cation, charge) {
        ("Cu", 2) => {
            if anion == "Cl" || anion == "Br" {
                ("blue-green", "albastru-verzuie")
            } else {
                ("bright blue", "albastră")
            }
        }
        ("Ni", 2) => ("emerald-green", "verde-smarald"),
        ("Co", 2) => ("rose-pink", "roz"),
        ("Fe", 2) => ("pale green", "verde pal"),
        ("Fe", 3) => ("yellow-amber", "galben-chihlimbar"),
        ("Cr", 3) => ("blue-violet", "albastru-violet"),
        ("Mn", 2) => ("very pale pink", "roz foarte pal"),
        _ => ("colorless", "incoloră"),
    }
}

/// Solid precipitate color `(en, ro)` using neuter/masculine singular Romanian for `precipitatul ...`.
fn solid_salt_color(cation: &str, charge: u8, anion: &str) -> (&'static str, &'static str) {
    match (cation, anion) {
        ("Pb", "I") => return ("bright golden-yellow", "galben-auriu"),
        ("Ag", "I") | ("Ag", "PO4") => return ("bright yellow", "galben intens"),
        ("Ag", "Br") => return ("pale cream", "crem pal"),
        ("Hg", "I") => return ("scarlet-red", "roșu-stacojiu"),
        ("Bi", "I") => return ("black", "negru"),
        ("Ba" | "Sr", "CrO4") => return ("pale lemon-yellow", "galben-lămâie"),
        _ => {}
    }
    match (cation, charge) {
        ("Cu", 2) => ("pale blue", "albastru pal"),
        ("Ni", 2) => ("pale green", "verde pal"),
        ("Co", 2) => ("pale pink", "roz pal"),
        ("Fe", 2) => ("pale green", "verde pal"),
        ("Fe", 3) => ("yellowish-white", "alb-gălbui"),
        ("Cr", 3) => ("gray-green", "gri-verzui"),
        ("Mn", 2) => ("pale pink", "roz pal"),
        _ => ("white", "alb"),
    }
}

fn neutralization_dh(
    acid_strength: AcidStrength,
    acid_phase: &str,
    acid_protons: u8,
    base_strong_soluble: bool,
    base_charge: u8,
    salt_ph: &str,
) -> Option<f64> {
    if acid_strength == AcidStrength::Strong
        && acid_phase == "aq"
        && base_strong_soluble
        && salt_ph == "aq"
    {
        let n_h2o = lcm_u8(acid_protons, base_charge);
        let val = (-55.84_f64 * f64::from(n_h2o) * 10.0).round() / 10.0;
        Some(val)
    } else {
        None
    }
}

const ACIDS: &[AcidSpec] = &[
    // --- Mineral acids (15) ---
    AcidSpec {
        slug: "hcl",
        formula: "HCl",
        phase: "aq",
        en: "Hydrochloric acid",
        ro: "Acid clorhidric",
        anion: "Cl",
        anion_charge: 1,
        en_salt_suffix: "chloride",
        ro_salt_prefix: "clorură de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hbr",
        formula: "HBr",
        phase: "aq",
        en: "Hydrobromic acid",
        ro: "Acid bromhidric",
        anion: "Br",
        anion_charge: 1,
        en_salt_suffix: "bromide",
        ro_salt_prefix: "bromură de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hi",
        formula: "HI",
        phase: "aq",
        en: "Hydroiodic acid",
        ro: "Acid iodhidric",
        anion: "I",
        anion_charge: 1,
        en_salt_suffix: "iodide",
        ro_salt_prefix: "iodură de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: false,
        reducing: true,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hf",
        formula: "HF",
        phase: "aq",
        en: "Hydrofluoric acid",
        ro: "Acid fluorhidric",
        anion: "F",
        anion_charge: 1,
        en_salt_suffix: "fluoride",
        ro_salt_prefix: "fluorură de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Moderate,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: true,
        plastic_vessel: true,
    },
    AcidSpec {
        slug: "hno3",
        formula: "HNO3",
        phase: "aq",
        en: "Nitric acid",
        ro: "Acid azotic",
        anion: "NO3",
        anion_charge: 1,
        en_salt_suffix: "nitrate",
        ro_salt_prefix: "azotat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: true,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hclo4",
        formula: "HClO4",
        phase: "aq",
        en: "Perchloric acid",
        ro: "Acid percloric",
        anion: "ClO4",
        anion_charge: 1,
        en_salt_suffix: "perchlorate",
        ro_salt_prefix: "perclorat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hclo3",
        formula: "HClO3",
        phase: "aq",
        en: "Chloric acid",
        ro: "Acid cloric",
        anion: "ClO3",
        anion_charge: 1,
        en_salt_suffix: "chlorate",
        ro_salt_prefix: "clorat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: true,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hbro3",
        formula: "HBrO3",
        phase: "aq",
        en: "Bromic acid",
        ro: "Acid bromic",
        anion: "BrO3",
        anion_charge: 1,
        en_salt_suffix: "bromate",
        ro_salt_prefix: "bromat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: true,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hio3",
        formula: "HIO3",
        phase: "aq",
        en: "Iodic acid",
        ro: "Acid iodic",
        anion: "IO3",
        anion_charge: 1,
        en_salt_suffix: "iodate",
        ro_salt_prefix: "iodat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Moderate,
        oxidizing: true,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "h2so4",
        formula: "H2SO4",
        phase: "aq",
        en: "Sulfuric acid",
        ro: "Acid sulfuric",
        anion: "SO4",
        anion_charge: 2,
        en_salt_suffix: "sulfate",
        ro_salt_prefix: "sulfat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "h3po4",
        formula: "H3PO4",
        phase: "aq",
        en: "Phosphoric acid",
        ro: "Acid fosforic",
        anion: "PO4",
        anion_charge: 3,
        en_salt_suffix: "phosphate",
        ro_salt_prefix: "fosfat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Moderate,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hbf4",
        formula: "HBF4",
        phase: "aq",
        en: "Tetrafluoroboric acid",
        ro: "Acid tetrafluoroboric",
        anion: "BF4",
        anion_charge: 1,
        en_salt_suffix: "tetrafluoroborate",
        ro_salt_prefix: "tetrafluoroborat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Strong,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "h3nso3",
        formula: "H3NSO3",
        phase: "aq",
        en: "Sulfamic acid",
        ro: "Acid sulfamic",
        anion: "H2NSO3",
        anion_charge: 1,
        en_salt_suffix: "sulfamate",
        ro_salt_prefix: "sulfamat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Moderate,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hcn",
        formula: "HCN",
        phase: "aq",
        en: "Hydrocyanic acid",
        ro: "Acid cianhidric",
        anion: "CN",
        anion_charge: 1,
        en_salt_suffix: "cyanide",
        ro_salt_prefix: "cianură de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::VeryWeak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: true,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "h3bo3",
        formula: "H3BO3",
        phase: "aq",
        en: "Boric acid",
        ro: "Acid boric",
        anion: "BO2",
        anion_charge: 1,
        en_salt_suffix: "metaborate",
        ro_salt_prefix: "metaborat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::VeryWeak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    // --- Organic acids (15) ---
    AcidSpec {
        slug: "hcooh",
        formula: "HCOOH",
        phase: "aq",
        en: "Formic acid",
        ro: "Acid formic",
        anion: "HCOO",
        anion_charge: 1,
        en_salt_suffix: "formate",
        ro_salt_prefix: "formiat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "ch3cooh",
        formula: "CH3COOH",
        phase: "aq",
        en: "Acetic acid",
        ro: "Acid acetic",
        anion: "CH3COO",
        anion_charge: 1,
        en_salt_suffix: "acetate",
        ro_salt_prefix: "acetat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "c2h5cooh",
        formula: "C2H5COOH",
        phase: "aq",
        en: "Propionic acid",
        ro: "Acid propionic",
        anion: "C2H5COO",
        anion_charge: 1,
        en_salt_suffix: "propionate",
        ro_salt_prefix: "propionat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "c3h7cooh",
        formula: "C3H7COOH",
        phase: "aq",
        en: "Butyric acid",
        ro: "Acid butiric",
        anion: "C3H7COO",
        anion_charge: 1,
        en_salt_suffix: "butyrate",
        ro_salt_prefix: "butirat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: true,
        fume_hood: true,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "h2c2o4",
        formula: "H2C2O4",
        phase: "aq",
        en: "Oxalic acid",
        ro: "Acid oxalic",
        anion: "C2O4",
        anion_charge: 2,
        en_salt_suffix: "oxalate",
        ro_salt_prefix: "oxalat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Moderate,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "c6h8o7",
        formula: "C6H8O7",
        phase: "aq",
        en: "Citric acid",
        ro: "Acid citric",
        anion: "C6H5O7",
        anion_charge: 3,
        en_salt_suffix: "citrate",
        ro_salt_prefix: "citrat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "c4h6o6",
        formula: "C4H6O6",
        phase: "aq",
        en: "Tartaric acid",
        ro: "Acid tartric",
        anion: "C4H4O6",
        anion_charge: 2,
        en_salt_suffix: "tartrate",
        ro_salt_prefix: "tartrat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "c3h6o3",
        formula: "C3H6O3",
        phase: "aq",
        en: "Lactic acid",
        ro: "Acid lactic",
        anion: "C3H5O3",
        anion_charge: 1,
        en_salt_suffix: "lactate",
        ro_salt_prefix: "lactat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "c4h6o5",
        formula: "C4H6O5",
        phase: "aq",
        en: "Malic acid",
        ro: "Acid malic",
        anion: "C4H4O5",
        anion_charge: 2,
        en_salt_suffix: "malate",
        ro_salt_prefix: "malat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "c6h5cooh",
        formula: "C6H5COOH",
        phase: "s",
        en: "Benzoic acid",
        ro: "Acid benzoic",
        anion: "C6H5COO",
        anion_charge: 1,
        en_salt_suffix: "benzoate",
        ro_salt_prefix: "benzoat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: true,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "c7h6o3",
        formula: "C7H6O3",
        phase: "s",
        en: "Salicylic acid",
        ro: "Acid salicilic",
        anion: "C7H5O3",
        anion_charge: 1,
        en_salt_suffix: "salicylate",
        ro_salt_prefix: "salicilat de",
        style: SaltStyle::CationFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: true,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "cf3cooh",
        formula: "CF3COOH",
        phase: "aq",
        en: "Trifluoroacetic acid",
        ro: "Acid trifluoroacetic",
        anion: "CF3COO",
        anion_charge: 1,
        en_salt_suffix: "trifluoroacetate",
        ro_salt_prefix: "trifluoroacetat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Moderate,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: true,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "ccl3cooh",
        formula: "CCl3COOH",
        phase: "aq",
        en: "Trichloroacetic acid",
        ro: "Acid tricloroacetic",
        anion: "CCl3COO",
        anion_charge: 1,
        en_salt_suffix: "trichloroacetate",
        ro_salt_prefix: "tricloroacetat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Moderate,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "ch3so3h",
        formula: "CH3SO3H",
        phase: "aq",
        en: "Methanesulfonic acid",
        ro: "Acid metansulfonic",
        anion: "CH3SO3",
        anion_charge: 1,
        en_salt_suffix: "methanesulfonate",
        ro_salt_prefix: "metansulfonat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Strong,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
    AcidSpec {
        slug: "hoch2cooh",
        formula: "HOCH2COOH",
        phase: "aq",
        en: "Glycolic acid",
        ro: "Acid glicolic",
        anion: "HOCH2COO",
        anion_charge: 1,
        en_salt_suffix: "glycolate",
        ro_salt_prefix: "glicolat de",
        style: SaltStyle::AnionFirst,
        strength: AcidStrength::Weak,
        oxidizing: false,
        reducing: false,
        poorly_soluble_acid: false,
        fume_hood: false,
        plastic_vessel: false,
    },
];

const HYDROXIDES: &[HydroxideSpec] = &[
    HydroxideSpec {
        slug: "lioh",
        formula: "LiOH",
        phase: "aq",
        cation: "Li",
        charge: 1,
        en: "Lithium hydroxide",
        ro: "Hidroxid de litiu",
        en_cation: "lithium",
        ro_cation: "litiu",
        en_solid_desc: "",
        ro_solid_desc: "",
        strong_soluble: true,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "naoh",
        formula: "NaOH",
        phase: "aq",
        cation: "Na",
        charge: 1,
        en: "Sodium hydroxide",
        ro: "Hidroxid de sodiu",
        en_cation: "sodium",
        ro_cation: "sodiu",
        en_solid_desc: "",
        ro_solid_desc: "",
        strong_soluble: true,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "koh",
        formula: "KOH",
        phase: "aq",
        cation: "K",
        charge: 1,
        en: "Potassium hydroxide",
        ro: "Hidroxid de potasiu",
        en_cation: "potassium",
        ro_cation: "potasiu",
        en_solid_desc: "",
        ro_solid_desc: "",
        strong_soluble: true,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "rboh",
        formula: "RbOH",
        phase: "aq",
        cation: "Rb",
        charge: 1,
        en: "Rubidium hydroxide",
        ro: "Hidroxid de rubidiu",
        en_cation: "rubidium",
        ro_cation: "rubidiu",
        en_solid_desc: "",
        ro_solid_desc: "",
        strong_soluble: true,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "csoh",
        formula: "CsOH",
        phase: "aq",
        cation: "Cs",
        charge: 1,
        en: "Cesium hydroxide",
        ro: "Hidroxid de cesiu",
        en_cation: "cesium",
        ro_cation: "cesiu",
        en_solid_desc: "",
        ro_solid_desc: "",
        strong_soluble: true,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "mgoh2",
        formula: "Mg(OH)2",
        phase: "s",
        cation: "Mg",
        charge: 2,
        en: "Magnesium hydroxide",
        ro: "Hidroxid de magneziu",
        en_cation: "magnesium",
        ro_cation: "magneziu",
        en_solid_desc: "Milky white Mg(OH)2 suspension",
        ro_solid_desc: "Suspensia alb-lăptoasă de Mg(OH)2",
        strong_soluble: false,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "caoh2",
        formula: "Ca(OH)2",
        phase: "aq",
        cation: "Ca",
        charge: 2,
        en: "Calcium hydroxide",
        ro: "Hidroxid de calciu",
        en_cation: "calcium",
        ro_cation: "calciu",
        en_solid_desc: "",
        ro_solid_desc: "",
        strong_soluble: true,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "sroh2",
        formula: "Sr(OH)2",
        phase: "aq",
        cation: "Sr",
        charge: 2,
        en: "Strontium hydroxide",
        ro: "Hidroxid de stronțiu",
        en_cation: "strontium",
        ro_cation: "stronțiu",
        en_solid_desc: "",
        ro_solid_desc: "",
        strong_soluble: true,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "baoh2",
        formula: "Ba(OH)2",
        phase: "aq",
        cation: "Ba",
        charge: 2,
        en: "Barium hydroxide",
        ro: "Hidroxid de bariu",
        en_cation: "barium",
        ro_cation: "bariu",
        en_solid_desc: "",
        ro_solid_desc: "",
        strong_soluble: true,
        group12: true,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "beoh2",
        formula: "Be(OH)2",
        phase: "s",
        cation: "Be",
        charge: 2,
        en: "Beryllium hydroxide",
        ro: "Hidroxid de beriliu",
        en_cation: "beryllium",
        ro_cation: "beriliu",
        en_solid_desc: "White gelatinous Be(OH)2",
        ro_solid_desc: "Be(OH)2 alb gelatinos",
        strong_soluble: false,
        group12: false,
        refractory_weak: true,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "aloh3",
        formula: "Al(OH)3",
        phase: "s",
        cation: "Al",
        charge: 3,
        en: "Aluminum hydroxide",
        ro: "Hidroxid de aluminiu",
        en_cation: "aluminum",
        ro_cation: "aluminiu",
        en_solid_desc: "White gelatinous Al(OH)3",
        ro_solid_desc: "Al(OH)3 alb gelatinos",
        strong_soluble: false,
        group12: false,
        refractory_weak: true,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "znoh2",
        formula: "Zn(OH)2",
        phase: "s",
        cation: "Zn",
        charge: 2,
        en: "Zinc hydroxide",
        ro: "Hidroxid de zinc",
        en_cation: "zinc",
        ro_cation: "zinc",
        en_solid_desc: "White amphoteric Zn(OH)2",
        ro_solid_desc: "Hidroxidul amfoter alb Zn(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "feoh2",
        formula: "Fe(OH)2",
        phase: "s",
        cation: "Fe",
        charge: 2,
        en: "Iron(II) hydroxide",
        ro: "Hidroxid de fier(II)",
        en_cation: "iron(II)",
        ro_cation: "fier(II)",
        en_solid_desc: "Pale green Fe(OH)2 solid",
        ro_solid_desc: "Solidul verde pal de Fe(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: true,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "feoh3",
        formula: "Fe(OH)3",
        phase: "s",
        cation: "Fe",
        charge: 3,
        en: "Iron(III) hydroxide",
        ro: "Hidroxid de fier(III)",
        en_cation: "iron(III)",
        ro_cation: "fier(III)",
        en_solid_desc: "Rust-brown gelatinous Fe(OH)3",
        ro_solid_desc: "Fe(OH)3 gelatinos brun-ruginiu",
        strong_soluble: false,
        group12: false,
        refractory_weak: true,
        reductant: false,
        oxidizes_iodide: true,
    },
    HydroxideSpec {
        slug: "cuoh2",
        formula: "Cu(OH)2",
        phase: "s",
        cation: "Cu",
        charge: 2,
        en: "Copper(II) hydroxide",
        ro: "Hidroxid de cupru(II)",
        en_cation: "copper(II)",
        ro_cation: "cupru(II)",
        en_solid_desc: "Pale blue Cu(OH)2 solid",
        ro_solid_desc: "Solidul albastru pal de Cu(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: true,
    },
    HydroxideSpec {
        slug: "nioh2",
        formula: "Ni(OH)2",
        phase: "s",
        cation: "Ni",
        charge: 2,
        en: "Nickel(II) hydroxide",
        ro: "Hidroxid de nichel(II)",
        en_cation: "nickel(II)",
        ro_cation: "nichel(II)",
        en_solid_desc: "Apple-green Ni(OH)2 solid",
        ro_solid_desc: "Solidul verde-măr de Ni(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "cooh2",
        formula: "Co(OH)2",
        phase: "s",
        cation: "Co",
        charge: 2,
        en: "Cobalt(II) hydroxide",
        ro: "Hidroxid de cobalt(II)",
        en_cation: "cobalt(II)",
        ro_cation: "cobalt(II)",
        en_solid_desc: "Rose-pink Co(OH)2 solid",
        ro_solid_desc: "Solidul roz de Co(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "mnoh2",
        formula: "Mn(OH)2",
        phase: "s",
        cation: "Mn",
        charge: 2,
        en: "Manganese(II) hydroxide",
        ro: "Hidroxid de mangan(II)",
        en_cation: "manganese(II)",
        ro_cation: "mangan(II)",
        en_solid_desc: "Off-white Mn(OH)2 solid",
        ro_solid_desc: "Solidul alb-gălbui de Mn(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "croh3",
        formula: "Cr(OH)3",
        phase: "s",
        cation: "Cr",
        charge: 3,
        en: "Chromium(III) hydroxide",
        ro: "Hidroxid de crom(III)",
        en_cation: "chromium(III)",
        ro_cation: "crom(III)",
        en_solid_desc: "Gray-green gelatinous Cr(OH)3",
        ro_solid_desc: "Cr(OH)3 gelatinos gri-verzui",
        strong_soluble: false,
        group12: false,
        refractory_weak: true,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "cdoh2",
        formula: "Cd(OH)2",
        phase: "s",
        cation: "Cd",
        charge: 2,
        en: "Cadmium hydroxide",
        ro: "Hidroxid de cadmiu",
        en_cation: "cadmium",
        ro_cation: "cadmiu",
        en_solid_desc: "White Cd(OH)2 solid",
        ro_solid_desc: "Solidul alb de Cd(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "pboh2",
        formula: "Pb(OH)2",
        phase: "s",
        cation: "Pb",
        charge: 2,
        en: "Lead(II) hydroxide",
        ro: "Hidroxid de plumb(II)",
        en_cation: "lead(II)",
        ro_cation: "plumb(II)",
        en_solid_desc: "White amphoteric Pb(OH)2",
        ro_solid_desc: "Hidroxidul amfoter alb Pb(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "snoh2",
        formula: "Sn(OH)2",
        phase: "s",
        cation: "Sn",
        charge: 2,
        en: "Tin(II) hydroxide",
        ro: "Hidroxid de staniu(II)",
        en_cation: "tin(II)",
        ro_cation: "staniu(II)",
        en_solid_desc: "White amphoteric Sn(OH)2",
        ro_solid_desc: "Hidroxidul amfoter alb Sn(OH)2",
        strong_soluble: false,
        group12: false,
        refractory_weak: true,
        reductant: true,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "bioh3",
        formula: "Bi(OH)3",
        phase: "s",
        cation: "Bi",
        charge: 3,
        en: "Bismuth(III) hydroxide",
        ro: "Hidroxid de bismut(III)",
        en_cation: "bismuth(III)",
        ro_cation: "bismut(III)",
        en_solid_desc: "White Bi(OH)3 solid",
        ro_solid_desc: "Solidul alb de Bi(OH)3",
        strong_soluble: false,
        group12: false,
        refractory_weak: true,
        reductant: false,
        oxidizes_iodide: false,
    },
    HydroxideSpec {
        slug: "laoh3",
        formula: "La(OH)3",
        phase: "s",
        cation: "La",
        charge: 3,
        en: "Lanthanum(III) hydroxide",
        ro: "Hidroxid de lantan(III)",
        en_cation: "lanthanum(III)",
        ro_cation: "lantan(III)",
        en_solid_desc: "White basic La(OH)3 solid",
        ro_solid_desc: "Solidul bazic alb de La(OH)3",
        strong_soluble: false,
        group12: false,
        refractory_weak: false,
        reductant: false,
        oxidizes_iodide: false,
    },
];

const OXIDES: &[OxideSpec] = &[
    OxideSpec {
        slug: "li2o",
        formula: "Li2O",
        cation: "Li",
        charge: 1,
        en: "Lithium oxide",
        ro: "Oxid de litiu",
        en_cation: "lithium",
        ro_cation: "litiu",
        en_desc: "White Li2O powder",
        ro_desc: "Pulberea albă de Li2O",
        strongly_basic: true,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "na2o",
        formula: "Na2O",
        cation: "Na",
        charge: 1,
        en: "Sodium oxide",
        ro: "Oxid de sodiu",
        en_cation: "sodium",
        ro_cation: "sodiu",
        en_desc: "White basic Na2O solid",
        ro_desc: "Solidul bazic alb de Na2O",
        strongly_basic: true,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "k2o",
        formula: "K2O",
        cation: "K",
        charge: 1,
        en: "Potassium oxide",
        ro: "Oxid de potasiu",
        en_cation: "potassium",
        ro_cation: "potasiu",
        en_desc: "Pale yellow K2O solid",
        ro_desc: "Solidul galben pal de K2O",
        strongly_basic: true,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "rb2o",
        formula: "Rb2O",
        cation: "Rb",
        charge: 1,
        en: "Rubidium oxide",
        ro: "Oxid de rubidiu",
        en_cation: "rubidium",
        ro_cation: "rubidiu",
        en_desc: "Yellow reactive Rb2O solid",
        ro_desc: "Solidul galben reactiv de Rb2O",
        strongly_basic: true,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "cs2o",
        formula: "Cs2O",
        cation: "Cs",
        charge: 1,
        en: "Cesium oxide",
        ro: "Oxid de cesiu",
        en_cation: "cesium",
        ro_cation: "cesiu",
        en_desc: "Orange-red Cs2O solid",
        ro_desc: "Solidul portocaliu-roșcat de Cs2O",
        strongly_basic: true,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "mgo",
        formula: "MgO",
        cation: "Mg",
        charge: 2,
        en: "Magnesium oxide",
        ro: "Oxid de magneziu",
        en_cation: "magnesium",
        ro_cation: "magneziu",
        en_desc: "White basic MgO powder",
        ro_desc: "Pulberea bazică albă de MgO",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "cao",
        formula: "CaO",
        cation: "Ca",
        charge: 2,
        en: "Calcium oxide",
        ro: "Oxid de calciu",
        en_cation: "calcium",
        ro_cation: "calciu",
        en_desc: "White quicklime (CaO)",
        ro_desc: "Varul nestins alb (CaO)",
        strongly_basic: true,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "sro",
        formula: "SrO",
        cation: "Sr",
        charge: 2,
        en: "Strontium oxide",
        ro: "Oxid de stronțiu",
        en_cation: "strontium",
        ro_cation: "stronțiu",
        en_desc: "White basic SrO solid",
        ro_desc: "Solidul bazic alb de SrO",
        strongly_basic: true,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "bao",
        formula: "BaO",
        cation: "Ba",
        charge: 2,
        en: "Barium oxide",
        ro: "Oxid de bariu",
        en_cation: "barium",
        ro_cation: "bariu",
        en_desc: "White hygroscopic BaO solid",
        ro_desc: "Solidul alb higroscopic de BaO",
        strongly_basic: true,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "beo",
        formula: "BeO",
        cation: "Be",
        charge: 2,
        en: "Beryllium oxide",
        ro: "Oxid de beriliu",
        en_cation: "beryllium",
        ro_cation: "beriliu",
        en_desc: "White refractory BeO ceramic",
        ro_desc: "Ceramica albă refractară de BeO",
        strongly_basic: false,
        refractory: true,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "zno",
        formula: "ZnO",
        cation: "Zn",
        charge: 2,
        en: "Zinc oxide",
        ro: "Oxid de zinc",
        en_cation: "zinc",
        ro_cation: "zinc",
        en_desc: "White amphoteric ZnO powder",
        ro_desc: "Pulberea albă amfoteră de ZnO",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "cuo",
        formula: "CuO",
        cation: "Cu",
        charge: 2,
        en: "Copper(II) oxide",
        ro: "Oxid de cupru(II)",
        en_cation: "copper(II)",
        ro_cation: "cupru(II)",
        en_desc: "Black CuO powder",
        ro_desc: "Pulberea neagră de CuO",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: true,
        needs_heat: true,
    },
    OxideSpec {
        slug: "feo",
        formula: "FeO",
        cation: "Fe",
        charge: 2,
        en: "Iron(II) oxide",
        ro: "Oxid de fier(II)",
        en_cation: "iron(II)",
        ro_cation: "fier(II)",
        en_desc: "Black FeO powder",
        ro_desc: "Pulberea neagră de FeO",
        strongly_basic: false,
        refractory: false,
        reductant: true,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "fe2o3",
        formula: "Fe2O3",
        cation: "Fe",
        charge: 3,
        en: "Iron(III) oxide",
        ro: "Oxid de fier(III)",
        en_cation: "iron(III)",
        ro_cation: "fier(III)",
        en_desc: "Red-brown rust (Fe2O3)",
        ro_desc: "Oxidul roșu-brun de fier(III) (Fe2O3)",
        strongly_basic: false,
        refractory: true,
        reductant: false,
        oxidizes_iodide: true,
        needs_heat: true,
    },
    OxideSpec {
        slug: "nio",
        formula: "NiO",
        cation: "Ni",
        charge: 2,
        en: "Nickel(II) oxide",
        ro: "Oxid de nichel(II)",
        en_cation: "nickel(II)",
        ro_cation: "nichel(II)",
        en_desc: "Green NiO powder",
        ro_desc: "Pulberea verde de NiO",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "coo",
        formula: "CoO",
        cation: "Co",
        charge: 2,
        en: "Cobalt(II) oxide",
        ro: "Oxid de cobalt(II)",
        en_cation: "cobalt(II)",
        ro_cation: "cobalt(II)",
        en_desc: "Olive-green CoO powder",
        ro_desc: "Pulberea verde-măslinie de CoO",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "mno",
        formula: "MnO",
        cation: "Mn",
        charge: 2,
        en: "Manganese(II) oxide",
        ro: "Oxid de mangan(II)",
        en_cation: "manganese(II)",
        ro_cation: "mangan(II)",
        en_desc: "Olive-green MnO powder",
        ro_desc: "Pulberea verde-măslinie de MnO",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "al2o3",
        formula: "Al2O3",
        cation: "Al",
        charge: 3,
        en: "Aluminum oxide",
        ro: "Oxid de aluminiu",
        en_cation: "aluminum",
        ro_cation: "aluminiu",
        en_desc: "White alumina (Al2O3)",
        ro_desc: "Alumina albă (Al2O3)",
        strongly_basic: false,
        refractory: true,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "cr2o3",
        formula: "Cr2O3",
        cation: "Cr",
        charge: 3,
        en: "Chromium(III) oxide",
        ro: "Oxid de crom(III)",
        en_cation: "chromium(III)",
        ro_cation: "crom(III)",
        en_desc: "Olive-green Cr2O3 solid",
        ro_desc: "Solidul verde-măsliniu de Cr2O3",
        strongly_basic: false,
        refractory: true,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "cdo",
        formula: "CdO",
        cation: "Cd",
        charge: 2,
        en: "Cadmium oxide",
        ro: "Oxid de cadmiu",
        en_cation: "cadmium",
        ro_cation: "cadmiu",
        en_desc: "Red-brown CdO powder",
        ro_desc: "Pulberea brun-roșcată de CdO",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "pbo",
        formula: "PbO",
        cation: "Pb",
        charge: 2,
        en: "Lead(II) oxide",
        ro: "Oxid de plumb(II)",
        en_cation: "lead(II)",
        ro_cation: "plumb(II)",
        en_desc: "Yellow litharge (PbO)",
        ro_desc: "Litarga galbenă (PbO)",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "sno",
        formula: "SnO",
        cation: "Sn",
        charge: 2,
        en: "Tin(II) oxide",
        ro: "Oxid de staniu(II)",
        en_cation: "tin(II)",
        ro_cation: "staniu(II)",
        en_desc: "Blue-black SnO solid",
        ro_desc: "Solidul albastru-negru de SnO",
        strongly_basic: false,
        refractory: false,
        reductant: true,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "bi2o3",
        formula: "Bi2O3",
        cation: "Bi",
        charge: 3,
        en: "Bismuth(III) oxide",
        ro: "Oxid de bismut(III)",
        en_cation: "bismuth(III)",
        ro_cation: "bismut(III)",
        en_desc: "Pale yellow Bi2O3 powder",
        ro_desc: "Pulberea galben pal de Bi2O3",
        strongly_basic: false,
        refractory: true,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "ag2o",
        formula: "Ag2O",
        cation: "Ag",
        charge: 1,
        en: "Silver(I) oxide",
        ro: "Oxid de argint(I)",
        en_cation: "silver(I)",
        ro_cation: "argint(I)",
        en_desc: "Dark brown Ag2O powder",
        ro_desc: "Pulberea brun-închis de Ag2O",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
    OxideSpec {
        slug: "hgo",
        formula: "HgO",
        cation: "Hg",
        charge: 2,
        en: "Mercury(II) oxide",
        ro: "Oxid de mercur(II)",
        en_cation: "mercury(II)",
        ro_cation: "mercur(II)",
        en_desc: "Red-orange HgO powder",
        ro_desc: "Pulberea roșu-portocalie de HgO",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: true,
    },
    OxideSpec {
        slug: "la2o3",
        formula: "La2O3",
        cation: "La",
        charge: 3,
        en: "Lanthanum(III) oxide",
        ro: "Oxid de lantan(III)",
        en_cation: "lanthanum(III)",
        ro_cation: "lantan(III)",
        en_desc: "White basic La2O3 powder",
        ro_desc: "Pulberea bazică albă de La2O3",
        strongly_basic: false,
        refractory: false,
        reductant: false,
        oxidizes_iodide: false,
        needs_heat: false,
    },
];

const ANHYDRIDES: &[AnhydrideSpec] = &[
    AnhydrideSpec {
        slug: "co2",
        formula: "CO2",
        phase: "g",
        en: "Carbon dioxide",
        ro: "Dioxid de carbon",
        anion: "CO3",
        anion_charge: 2,
        en_salt_suffix: "carbonate",
        ro_salt_prefix: "carbonat de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: false,
    },
    AnhydrideSpec {
        slug: "so2",
        formula: "SO2",
        phase: "g",
        en: "Sulfur dioxide",
        ro: "Dioxid de sulf",
        anion: "SO3",
        anion_charge: 2,
        en_salt_suffix: "sulfite",
        ro_salt_prefix: "sulfit de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "so3",
        formula: "SO3",
        phase: "g",
        en: "Sulfur trioxide",
        ro: "Trioxid de sulf",
        anion: "SO4",
        anion_charge: 2,
        en_salt_suffix: "sulfate",
        ro_salt_prefix: "sulfat de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "n2o5",
        formula: "N2O5",
        phase: "s",
        en: "Dinitrogen pentoxide",
        ro: "Pentoxid de diazot",
        anion: "NO3",
        anion_charge: 1,
        en_salt_suffix: "nitrate",
        ro_salt_prefix: "azotat de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "n2o3",
        formula: "N2O3",
        phase: "l",
        en: "Dinitrogen trioxide",
        ro: "Trioxid de diazot",
        anion: "NO2",
        anion_charge: 1,
        en_salt_suffix: "nitrite",
        ro_salt_prefix: "azotit de",
        needs_heat: false,
        allow_mg: false,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "p4o10",
        formula: "P4O10",
        phase: "s",
        en: "Tetraphosphorus decoxide",
        ro: "Decaoxid de tetrafosfor",
        anion: "PO4",
        anion_charge: 3,
        en_salt_suffix: "phosphate",
        ro_salt_prefix: "fosfat de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: false,
    },
    AnhydrideSpec {
        slug: "cl2o7",
        formula: "Cl2O7",
        phase: "l",
        en: "Dichlorine heptoxide",
        ro: "Heptoxid de diclor",
        anion: "ClO4",
        anion_charge: 1,
        en_salt_suffix: "perchlorate",
        ro_salt_prefix: "perclorat de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "cl2o",
        formula: "Cl2O",
        phase: "g",
        en: "Dichlorine monoxide",
        ro: "Monoxid de diclor",
        anion: "ClO",
        anion_charge: 1,
        en_salt_suffix: "hypochlorite",
        ro_salt_prefix: "hipoclorit de",
        needs_heat: false,
        allow_mg: false,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "i2o5",
        formula: "I2O5",
        phase: "s",
        en: "Diiodine pentoxide",
        ro: "Pentoxid de diiod",
        anion: "IO3",
        anion_charge: 1,
        en_salt_suffix: "iodate",
        ro_salt_prefix: "iodat de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: false,
    },
    AnhydrideSpec {
        slug: "cro3",
        formula: "CrO3",
        phase: "s",
        en: "Chromium(VI) oxide",
        ro: "Oxid de crom(VI)",
        anion: "CrO4",
        anion_charge: 2,
        en_salt_suffix: "chromate",
        ro_salt_prefix: "cromat de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "sio2",
        formula: "SiO2",
        phase: "s",
        en: "Silicon dioxide",
        ro: "Dioxid de siliciu",
        anion: "SiO3",
        anion_charge: 2,
        en_salt_suffix: "metasilicate",
        ro_salt_prefix: "metasilicat de",
        needs_heat: true,
        allow_mg: false,
        fume_hood: false,
    },
    AnhydrideSpec {
        slug: "b2o3",
        formula: "B2O3",
        phase: "s",
        en: "Boron trioxide",
        ro: "Trioxid de bor",
        anion: "BO2",
        anion_charge: 1,
        en_salt_suffix: "metaborate",
        ro_salt_prefix: "metaborat de",
        needs_heat: true,
        allow_mg: true,
        fume_hood: false,
    },
    AnhydrideSpec {
        slug: "seo2",
        formula: "SeO2",
        phase: "s",
        en: "Selenium dioxide",
        ro: "Dioxid de seleniu",
        anion: "SeO3",
        anion_charge: 2,
        en_salt_suffix: "selenite",
        ro_salt_prefix: "selenit de",
        needs_heat: false,
        allow_mg: true,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "moo3",
        formula: "MoO3",
        phase: "s",
        en: "Molybdenum trioxide",
        ro: "Trioxid de molibden",
        anion: "MoO4",
        anion_charge: 2,
        en_salt_suffix: "molybdate",
        ro_salt_prefix: "molibdat de",
        needs_heat: true,
        allow_mg: false,
        fume_hood: false,
    },
    AnhydrideSpec {
        slug: "wo3",
        formula: "WO3",
        phase: "s",
        en: "Tungsten trioxide",
        ro: "Trioxid de wolfram",
        anion: "WO4",
        anion_charge: 2,
        en_salt_suffix: "tungstate",
        ro_salt_prefix: "wolframat de",
        needs_heat: true,
        allow_mg: false,
        fume_hood: false,
    },
    AnhydrideSpec {
        slug: "as2o5",
        formula: "As2O5",
        phase: "s",
        en: "Arsenic pentoxide",
        ro: "Pentoxid de arsen",
        anion: "AsO4",
        anion_charge: 3,
        en_salt_suffix: "arsenate",
        ro_salt_prefix: "arseniat de",
        needs_heat: false,
        allow_mg: false,
        fume_hood: true,
    },
    AnhydrideSpec {
        slug: "v2o5",
        formula: "V2O5",
        phase: "s",
        en: "Vanadium(V) oxide",
        ro: "Oxid de vanadiu(V)",
        anion: "VO3",
        anion_charge: 1,
        en_salt_suffix: "metavanadate",
        ro_salt_prefix: "metavanadat de",
        needs_heat: true,
        allow_mg: false,
        fume_hood: true,
    },
];

const AMINES: &[AmineSpec] = &[
    AmineSpec {
        slug: "nh3",
        formula: "NH3",
        phase: "aq",
        en: "Ammonia",
        ro: "Amoniac",
        cation: "NH4",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "ammonium",
        ro_cation: "amoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "ch3nh2",
        formula: "CH3NH2",
        phase: "aq",
        en: "Methylamine",
        ro: "Metilamină",
        cation: "CH3NH3",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "methylammonium",
        ro_cation: "metilamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "c2h5nh2",
        formula: "C2H5NH2",
        phase: "aq",
        en: "Ethylamine",
        ro: "Etilamină",
        cation: "C2H5NH3",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "ethylammonium",
        ro_cation: "etilamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "me2nh",
        formula: "(CH3)2NH",
        phase: "aq",
        en: "Dimethylamine",
        ro: "Dimetilamină",
        cation: "(CH3)2NH2",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "dimethylammonium",
        ro_cation: "dimetilamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "me3n",
        formula: "(CH3)3N",
        phase: "aq",
        en: "Trimethylamine",
        ro: "Trimetilamină",
        cation: "(CH3)3NH",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "trimethylammonium",
        ro_cation: "trimetilamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "et2nh",
        formula: "(C2H5)2NH",
        phase: "l",
        en: "Diethylamine",
        ro: "Dietilamină",
        cation: "(C2H5)2NH2",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "diethylammonium",
        ro_cation: "dietilamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "et3n",
        formula: "(C2H5)3N",
        phase: "l",
        en: "Triethylamine",
        ro: "Trietilamină",
        cation: "(C2H5)3NH",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "triethylammonium",
        ro_cation: "trietilamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "c3h7nh2",
        formula: "C3H7NH2",
        phase: "l",
        en: "1-Propylamine",
        ro: "1-Propilamină",
        cation: "C3H7NH3",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "propylammonium",
        ro_cation: "propilamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "c4h9nh2",
        formula: "C4H9NH2",
        phase: "l",
        en: "1-Butylamine",
        ro: "1-Butilamină",
        cation: "C4H9NH3",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "butylammonium",
        ro_cation: "butilamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "c5h5n",
        formula: "C5H5N",
        phase: "l",
        en: "Pyridine",
        ro: "Piridină",
        cation: "C5H5NH",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "pyridinium",
        ro_cation: "piridiniu",
        weak_aromatic: true,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "c6h5nh2",
        formula: "C6H5NH2",
        phase: "l",
        en: "Aniline",
        ro: "Anilină",
        cation: "C6H5NH3",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "anilinium",
        ro_cation: "aniliniu",
        weak_aromatic: true,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "c2h7no",
        formula: "C2H7NO",
        phase: "l",
        en: "Ethanolamine",
        ro: "Etanolamină",
        cation: "C2H8NO",
        cation_charge: 1,
        bracket_cation: true,
        en_cation: "2-hydroxyethylammonium",
        ro_cation: "etanolamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: false,
    },
    AmineSpec {
        slug: "c4h11no3",
        formula: "C4H11NO3",
        phase: "aq",
        en: "Tris (tromethamine)",
        ro: "Tris (trometamină)",
        cation: "C4H12NO3",
        cation_charge: 1,
        bracket_cation: true,
        en_cation: "tromethammonium",
        ro_cation: "trometamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: false,
    },
    AmineSpec {
        slug: "c5h11n",
        formula: "C5H11N",
        phase: "l",
        en: "Piperidine",
        ro: "Piperidină",
        cation: "C5H12N",
        cation_charge: 1,
        bracket_cation: true,
        en_cation: "piperidinium",
        ro_cation: "piperidiniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "c4h9no",
        formula: "C4H9NO",
        phase: "l",
        en: "Morpholine",
        ro: "Morfolină",
        cation: "C4H10NO",
        cation_charge: 1,
        bracket_cation: true,
        en_cation: "morpholinium",
        ro_cation: "morfoliniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
    AmineSpec {
        slug: "c3h4n2",
        formula: "C3H4N2",
        phase: "aq",
        en: "Imidazole",
        ro: "Imidazol",
        cation: "C3H5N2",
        cation_charge: 1,
        bracket_cation: true,
        en_cation: "imidazolium",
        ro_cation: "imidazoliu",
        weak_aromatic: true,
        reductant: false,
        fume_hood: false,
    },
    AmineSpec {
        slug: "n2h4",
        formula: "N2H4",
        phase: "aq",
        en: "Hydrazine",
        ro: "Hidrazină",
        cation: "N2H5",
        cation_charge: 1,
        bracket_cation: false,
        en_cation: "hydrazinium",
        ro_cation: "hidraziniu",
        weak_aromatic: false,
        reductant: true,
        fume_hood: true,
    },
    AmineSpec {
        slug: "nh2oh",
        formula: "NH2OH",
        phase: "aq",
        en: "Hydroxylamine",
        ro: "Hidroxilamină",
        cation: "NH3OH",
        cation_charge: 1,
        bracket_cation: true,
        en_cation: "hydroxylammonium",
        ro_cation: "hidroxilamoniu",
        weak_aromatic: true,
        reductant: true,
        fume_hood: true,
    },
    AmineSpec {
        slug: "en",
        formula: "H2NCH2CH2NH2",
        phase: "aq",
        en: "Ethylenediamine",
        ro: "Etilendiamină",
        cation: "H3NCH2CH2NH3",
        cation_charge: 2,
        bracket_cation: true,
        en_cation: "ethylenediammonium",
        ro_cation: "etilendiamoniu",
        weak_aromatic: false,
        reductant: false,
        fume_hood: true,
    },
];

const STRONG_ALKALI_BASES: &[StrongBaseSpec] = &[
    StrongBaseSpec {
        slug: "lioh",
        formula: "LiOH",
        phase: "aq",
        cation: "Li",
        charge: 1,
        en: "Lithium hydroxide",
        ro: "Hidroxid de litiu",
        en_cation: "lithium",
        ro_cation: "litiu",
    },
    StrongBaseSpec {
        slug: "naoh",
        formula: "NaOH",
        phase: "aq",
        cation: "Na",
        charge: 1,
        en: "Sodium hydroxide",
        ro: "Hidroxid de sodiu",
        en_cation: "sodium",
        ro_cation: "sodiu",
    },
    StrongBaseSpec {
        slug: "koh",
        formula: "KOH",
        phase: "aq",
        cation: "K",
        charge: 1,
        en: "Potassium hydroxide",
        ro: "Hidroxid de potasiu",
        en_cation: "potassium",
        ro_cation: "potasiu",
    },
    StrongBaseSpec {
        slug: "rboh",
        formula: "RbOH",
        phase: "aq",
        cation: "Rb",
        charge: 1,
        en: "Rubidium hydroxide",
        ro: "Hidroxid de rubidiu",
        en_cation: "rubidium",
        ro_cation: "rubidiu",
    },
    StrongBaseSpec {
        slug: "csoh",
        formula: "CsOH",
        phase: "aq",
        cation: "Cs",
        charge: 1,
        en: "Cesium hydroxide",
        ro: "Hidroxid de cesiu",
        en_cation: "cesium",
        ro_cation: "cesiu",
    },
    StrongBaseSpec {
        slug: "baoh2",
        formula: "Ba(OH)2",
        phase: "aq",
        cation: "Ba",
        charge: 2,
        en: "Barium hydroxide",
        ro: "Hidroxid de bariu",
        en_cation: "barium",
        ro_cation: "bariu",
    },
];

/// Section 1: Aqueous mineral & organic acids × metal hydroxides -> salt + H2O(l).
fn emit_acids_x_hydroxides(e: &mut Emitter) {
    for acid in ACIDS {
        for base in HYDROXIDES {
            // Very weak acids (HCN, H3BO3) only neutralize strong soluble Group 1/2 hydroxides.
            if acid.strength == AcidStrength::VeryWeak && !base.strong_soluble {
                continue;
            }
            // Redox exclusions: HI reduces Fe(III) and Cu(II); oxidizing acids oxidize Fe(II) and Sn(II).
            if acid.reducing && base.oxidizes_iodide {
                continue;
            }
            if acid.oxidizing && base.reductant {
                continue;
            }
            // Poorly soluble / weak bulky organic acids (benzoic, salicylic, butyric) skip weak refractory hydroxides.
            if acid.poorly_soluble_acid && base.refractory_weak {
                // Keep Bi(OH)3 + salicylic acid (bismuth salicylate family).
                if !(acid.slug == "c7h6o3" && base.slug == "bioh3") {
                    continue;
                }
            }
            // Bismuth(III) & tin(II) hydroxides skip weak unchelated monocarboxylic propionic/glycolic/malic.
            if matches!(base.slug, "bioh3" | "snoh2")
                && matches!(acid.slug, "c2h5cooh" | "hoch2cooh" | "c4h6o5")
            {
                continue;
            }
            if base.slug == "bioh3" && matches!(acid.slug, "hbro3" | "hio3") {
                continue;
            }

            let salt = build_salt_formula(
                base.cation,
                base.charge,
                acid.anion,
                acid.anion_charge,
                acid.style,
            );
            let salt_ph = salt_phase(base.cation, acid.anion);
            let en_salt_name = format!("{} {}", base.en_cation, acid.en_salt_suffix);
            let ro_salt_name = format!("{} {}", acid.ro_salt_prefix, base.ro_cation);

            let (cond_en, cond_ro) = if acid.plastic_vessel {
                (
                    "Room temperature, plastic vessel, fume hood".to_owned(),
                    "Temperatura camerei, vas din plastic, nișă".to_owned(),
                )
            } else if acid.fume_hood && base.phase == "s" {
                (
                    "Room temperature, stirring, fume hood".to_owned(),
                    "Temperatura camerei, agitare, nișă".to_owned(),
                )
            } else if acid.fume_hood {
                (
                    "Room temperature, aqueous, fume hood".to_owned(),
                    "Temperatura camerei, apos, nișă".to_owned(),
                )
            } else if acid.poorly_soluble_acid || (base.refractory_weak && acid.strength == AcidStrength::Weak) {
                (
                    "Warm aqueous solution, stirring".to_owned(),
                    "Soluție apoasă caldă, agitare".to_owned(),
                )
            } else if base.phase == "s" {
                (
                    "Room temperature, stirring".to_owned(),
                    "Temperatura camerei, agitare".to_owned(),
                )
            } else {
                (
                    "Room temperature, aqueous".to_owned(),
                    "Temperatura camerei, apos".to_owned(),
                )
            };

            let (obs_en, obs_ro) = if salt_ph == "aq" {
                let (col_en, col_ro) = aq_solution_color(base.cation, base.charge, acid.anion);
                if base.phase == "s" {
                    (
                        format!(
                            "{} dissolves in {} forming a clear {col_en} {salt}(aq) ({en_salt_name}) solution.",
                            base.en_solid_desc, acid.formula
                        ),
                        format!(
                            "{} se dizolvă în {} formând o soluție limpede {col_ro} de {salt}(aq) ({ro_salt_name}).",
                            base.ro_solid_desc, acid.formula
                        ),
                    )
                } else if acid.strength == AcidStrength::Strong {
                    (
                        format!(
                            "Exothermic neutralization yielding a clear {col_en} {salt}(aq) ({en_salt_name}) solution."
                        ),
                        format!(
                            "Neutralizare exotermă ce produce o soluție limpede {col_ro} de {salt}(aq) ({ro_salt_name})."
                        ),
                    )
                } else {
                    (
                        format!(
                            "Acid-base neutralization producing a clear {col_en} {salt}(aq) ({en_salt_name}) solution."
                        ),
                        format!(
                            "Neutralizare acid-bază ce produce o soluție limpede {col_ro} de {salt}(aq) ({ro_salt_name})."
                        ),
                    )
                }
            } else {
                let (pcol_en, pcol_ro) = solid_salt_color(base.cation, base.charge, acid.anion);
                if base.phase == "s" {
                    (
                        format!(
                            "{} converts to sparingly soluble {pcol_en} {salt}(s) ({en_salt_name}).",
                            base.en_solid_desc
                        ),
                        format!(
                            "{} se transformă în precipitatul {pcol_ro} puțin solubil de {salt}(s) ({ro_salt_name}).",
                            base.ro_solid_desc
                        ),
                    )
                } else {
                    (
                        format!(
                            "Exothermic neutralization precipitating {pcol_en} {salt}(s) ({en_salt_name})."
                        ),
                        format!(
                            "Neutralizare exotermă cu formarea precipitatului {pcol_ro} de {salt}(s) ({ro_salt_name})."
                        ),
                    )
                }
            };

            let dh = neutralization_dh(
                acid.strength,
                acid.phase,
                acid.anion_charge,
                base.strong_soluble,
                base.charge,
                salt_ph,
            );

            e.push(
                format!("gen_ab_oh_{}_{}", acid.slug, base.slug),
                format!("{} + {}", acid.en, base.en),
                format!("{} + {}", acid.ro, base.ro),
                vec![
                    (acid.formula.to_owned(), acid.phase),
                    (base.formula.to_owned(), base.phase),
                ],
                vec![(salt, salt_ph), ("H2O".to_owned(), "l")],
                false,
                cond_en,
                cond_ro,
                dh,
                obs_en,
                obs_ro,
            );
        }
    }
}

/// Section 2: Mineral & organic acids × basic metal oxides -> salt + H2O(l).
fn emit_acids_x_oxides(e: &mut Emitter) {
    for acid in ACIDS {
        for ox in OXIDES {
            // Very weak acids (HCN, H3BO3) only react cleanly with strongly basic Group 1/2 oxides.
            if acid.strength == AcidStrength::VeryWeak && !ox.strongly_basic {
                continue;
            }
            // Redox exclusions.
            if acid.reducing && ox.oxidizes_iodide {
                continue;
            }
            if acid.oxidizing && ox.reductant {
                continue;
            }
            // Refractory oxides (Al2O3, Cr2O3, BeO, Fe2O3, Bi2O3) need strong or chelating/moderate acids.
            if ox.refractory {
                match ox.slug {
                    "cr2o3" => {
                        if !matches!(
                            acid.slug,
                            "hcl" | "hbr" | "hf" | "hno3" | "hclo4" | "h2so4" | "h3po4" | "ch3so3h"
                        ) {
                            continue;
                        }
                    }
                    "al2o3" | "beo" => {
                        if !matches!(
                            acid.slug,
                            "hcl"
                                | "hbr"
                                | "hi"
                                | "hf"
                                | "hno3"
                                | "hclo4"
                                | "h2so4"
                                | "h3po4"
                                | "hbf4"
                                | "h3nso3"
                                | "ch3so3h"
                                | "cf3cooh"
                                | "ccl3cooh"
                        ) {
                            continue;
                        }
                    }
                    "fe2o3" => {
                        if !matches!(
                            acid.slug,
                            "hcl"
                                | "hbr"
                                | "hf"
                                | "hno3"
                                | "hclo4"
                                | "hclo3"
                                | "h2so4"
                                | "h3po4"
                                | "hbf4"
                                | "h3nso3"
                                | "h2c2o4"
                                | "c6h8o7"
                                | "c4h6o6"
                                | "cf3cooh"
                                | "ccl3cooh"
                                | "ch3so3h"
                        ) {
                            continue;
                        }
                    }
                    "bi2o3" => {
                        if !matches!(
                            acid.slug,
                            "hcl"
                                | "hbr"
                                | "hi"
                                | "hf"
                                | "hno3"
                                | "hclo4"
                                | "hclo3"
                                | "h2so4"
                                | "h3po4"
                                | "hbf4"
                                | "h3nso3"
                                | "h2c2o4"
                                | "c6h8o7"
                                | "c4h6o6"
                                | "c7h6o3"
                                | "cf3cooh"
                                | "ccl3cooh"
                                | "ch3so3h"
                                | "ch3cooh"
                        ) {
                            continue;
                        }
                    }
                    _ => {}
                }
            }
            // Poorly soluble weak organic acids skip inert transition oxides (NiO, CoO, SnO, FeO).
            if acid.poorly_soluble_acid && matches!(ox.slug, "nio" | "coo" | "sno" | "feo") {
                continue;
            }
            // SnO skips weak aliphatic propionic/glycolic/malic.
            if ox.slug == "sno" && matches!(acid.slug, "c2h5cooh" | "hoch2cooh" | "c4h6o5") {
                continue;
            }

            let salt = build_salt_formula(
                ox.cation,
                ox.charge,
                acid.anion,
                acid.anion_charge,
                acid.style,
            );
            let salt_ph = salt_phase(ox.cation, acid.anion);
            let en_salt_name = format!("{} {}", ox.en_cation, acid.en_salt_suffix);
            let ro_salt_name = format!("{} {}", acid.ro_salt_prefix, ox.ro_cation);

            let (cond_en, cond_ro) = if acid.plastic_vessel {
                (
                    "Warm aqueous HF, plastic vessel, fume hood".to_owned(),
                    "HF apos cald, vas din plastic, nișă".to_owned(),
                )
            } else if ox.refractory {
                (
                    "Heating in concentrated aqueous acid".to_owned(),
                    "Încălzire în acid apos concentrat".to_owned(),
                )
            } else if ox.needs_heat || acid.poorly_soluble_acid {
                if acid.fume_hood {
                    (
                        "Gentle heating, dilute acid, fume hood".to_owned(),
                        "Încălzire ușoară, acid diluat, nișă".to_owned(),
                    )
                } else {
                    (
                        "Gentle heating, dilute acid".to_owned(),
                        "Încălzire ușoară, acid diluat".to_owned(),
                    )
                }
            } else if ox.strongly_basic {
                if acid.fume_hood {
                    (
                        "Room temperature, exothermic, fume hood".to_owned(),
                        "Temperatura camerei, exotermă, nișă".to_owned(),
                    )
                } else {
                    (
                        "Room temperature, exothermic".to_owned(),
                        "Temperatura camerei, exotermă".to_owned(),
                    )
                }
            } else if acid.fume_hood {
                (
                    "Room temperature, stirring, fume hood".to_owned(),
                    "Temperatura camerei, agitare, nișă".to_owned(),
                )
            } else {
                (
                    "Room temperature, stirring".to_owned(),
                    "Temperatura camerei, agitare".to_owned(),
                )
            };

            let (obs_en, obs_ro) = if salt_ph == "aq" {
                let (col_en, col_ro) = aq_solution_color(ox.cation, ox.charge, acid.anion);
                if ox.strongly_basic {
                    (
                        format!(
                            "{} reacts vigorously with {} yielding hot {col_en} {salt}(aq) ({en_salt_name}).",
                            ox.en_desc, acid.formula
                        ),
                        format!(
                            "{} reacționează energic cu {} formând o soluție fierbinte {col_ro} de {salt}(aq) ({ro_salt_name}).",
                            ox.ro_desc, acid.formula
                        ),
                    )
                } else {
                    (
                        format!(
                            "{} dissolves in {} producing a clear {col_en} {salt}(aq) ({en_salt_name}) solution.",
                            ox.en_desc, acid.formula
                        ),
                        format!(
                            "{} se dizolvă în {} producând o soluție limpede {col_ro} de {salt}(aq) ({ro_salt_name}).",
                            ox.ro_desc, acid.formula
                        ),
                    )
                }
            } else {
                let (pcol_en, pcol_ro) = solid_salt_color(ox.cation, ox.charge, acid.anion);
                (
                    format!(
                        "{} reacts with {} forming {pcol_en} {salt}(s) ({en_salt_name}).",
                        ox.en_desc, acid.formula
                    ),
                    format!(
                        "{} reacționează cu {} formând precipitatul {pcol_ro} de {salt}(s) ({ro_salt_name}).",
                        ox.ro_desc, acid.formula
                    ),
                )
            };

            e.push(
                format!("gen_ab_ox_{}_{}", ox.slug, acid.slug),
                format!("{} + {}", ox.en, acid.en),
                format!("{} + {}", ox.ro, acid.ro),
                vec![
                    (ox.formula.to_owned(), "s"),
                    (acid.formula.to_owned(), acid.phase),
                ],
                vec![(salt, salt_ph), ("H2O".to_owned(), "l")],
                false,
                cond_en,
                cond_ro,
                None,
                obs_en,
                obs_ro,
            );
        }
    }
}

/// Section 3: Acid anhydrides × alkali/alkaline-earth hydroxides -> salt + H2O(l),
/// plus excess-CO2 / excess-SO2 scrubbing to bicarbonates & bisulfites.
fn emit_anhydrides_x_hydroxides(e: &mut Emitter) {
    let g12_bases: Vec<&HydroxideSpec> = HYDROXIDES.iter().filter(|b| b.group12).collect();

    for anh in ANHYDRIDES {
        for base in &g12_bases {
            if base.slug == "mgoh2" && !anh.allow_mg {
                continue;
            }
            let salt = ionic_formula(base.cation, base.charge, anh.anion, anh.anion_charge);
            let salt_ph = salt_phase(base.cation, anh.anion);
            let en_salt_name = format!("{} {}", base.en_cation, anh.en_salt_suffix);
            let ro_salt_name = format!("{} {}", anh.ro_salt_prefix, base.ro_cation);

            let (cond_en, cond_ro) = if anh.slug == "sio2" {
                (
                    "Hot concentrated alkali or hydrothermal fusion".to_owned(),
                    "Alcalii concentrate la cald sau topire hidrotermală".to_owned(),
                )
            } else if anh.needs_heat {
                if anh.fume_hood {
                    (
                        "Warm aqueous alkali, fume hood".to_owned(),
                        "Soluție alcalină caldă, nișă".to_owned(),
                    )
                } else {
                    (
                        "Warm aqueous alkali".to_owned(),
                        "Soluție alcalină caldă".to_owned(),
                    )
                }
            } else if anh.phase == "g" {
                if anh.fume_hood {
                    (
                        "Room temperature, gas bubbling, fume hood".to_owned(),
                        "Temperatura camerei, barbotare gaz, nișă".to_owned(),
                    )
                } else {
                    (
                        "Room temperature, gas bubbling".to_owned(),
                        "Temperatura camerei, barbotare gaz".to_owned(),
                    )
                }
            } else if anh.fume_hood {
                (
                    "Room temperature, aqueous alkali, fume hood".to_owned(),
                    "Temperatura camerei, mediu alcalin apos, nișă".to_owned(),
                )
            } else {
                (
                    "Room temperature, aqueous alkali".to_owned(),
                    "Temperatura camerei, mediu alcalin apos".to_owned(),
                )
            };

            let (obs_en, obs_ro) = if salt_ph == "aq" {
                let (col_en, col_ro) = aq_solution_color(base.cation, base.charge, anh.anion);
                (
                    format!(
                        "Acidic oxide {} is absorbed by {} forming a clear {col_en} {salt}(aq) ({en_salt_name}) solution.",
                        anh.formula, base.formula
                    ),
                    format!(
                        "Oxidul acid {} este absorbit de {} formând o soluție limpede {col_ro} de {salt}(aq) ({ro_salt_name}).",
                        anh.formula, base.formula
                    ),
                )
            } else {
                let (pcol_en, pcol_ro) = solid_salt_color(base.cation, base.charge, anh.anion);
                (
                    format!(
                        "Absorption of {} by {} precipitates {pcol_en} {salt}(s) ({en_salt_name}).",
                        anh.formula, base.formula
                    ),
                    format!(
                        "Absorbția {} de către {} formează precipitatul {pcol_ro} de {salt}(s) ({ro_salt_name}).",
                        anh.formula, base.formula
                    ),
                )
            };

            e.push(
                format!("gen_ab_anh_{}_{}", anh.slug, base.slug),
                format!("{} + {}", anh.en, base.en),
                format!("{} + {}", anh.ro, base.ro),
                vec![
                    (anh.formula.to_owned(), anh.phase),
                    (base.formula.to_owned(), base.phase),
                ],
                vec![(salt, salt_ph), ("H2O".to_owned(), "l")],
                false,
                cond_en,
                cond_ro,
                None,
                obs_en,
                obs_ro,
            );
        }
    }

    // Excess CO2 / SO2 scrubbing with strong soluble hydroxides -> bicarbonates & bisulfites (no H2O product).
    for base in &g12_bases {
        if !base.strong_soluble {
            continue;
        }
        // Excess CO2 -> MHCO3 / M(HCO3)2
        let bicarb = ionic_formula(base.cation, base.charge, "HCO3", 1);
        e.push(
            format!("gen_ab_anh_co2_exc_{}", base.slug),
            format!("{} (excess) + {}", "Carbon dioxide", base.en),
            format!("{} (exces) + {}", "Dioxid de carbon", base.ro),
            vec![
                ("CO2".to_owned(), "g"),
                (base.formula.to_owned(), base.phase),
            ],
            vec![(bicarb.clone(), "aq")],
            false,
            "Room temperature, excess CO2 bubbling".to_owned(),
            "Temperatura camerei, barbotare exces de CO2".to_owned(),
            None,
            format!(
                "Excess CO2 converts {} into soluble {} ({} bicarbonate).",
                base.formula, bicarb, base.en_cation
            ),
            format!(
                "Excesul de CO2 transformă {} în {}(aq) solubil (bicarbonat de {}).",
                base.formula, bicarb, base.ro_cation
            ),
        );

        // Excess SO2 -> MHSO3 / M(HSO3)2
        let bisulf = ionic_formula(base.cation, base.charge, "HSO3", 1);
        e.push(
            format!("gen_ab_anh_so2_exc_{}", base.slug),
            format!("{} (excess) + {}", "Sulfur dioxide", base.en),
            format!("{} (exces) + {}", "Dioxid de sulf", base.ro),
            vec![
                ("SO2".to_owned(), "g"),
                (base.formula.to_owned(), base.phase),
            ],
            vec![(bisulf.clone(), "aq")],
            false,
            "Room temperature, excess SO2 bubbling, fume hood".to_owned(),
            "Temperatura camerei, barbotare exces de SO2, nișă".to_owned(),
            None,
            format!(
                "Excess SO2 is scrubbed by {} yielding clear {}(aq) ({} bisulfite).",
                base.formula, bisulf, base.en_cation
            ),
            format!(
                "Excesul de SO2 este reținut de {} formând {}(aq) limpede (bisulfit de {}).",
                base.formula, bisulf, base.ro_cation
            ),
        );
    }
}

/// Section 4: Acids × ammonia & organic amines -> ammonium/alkylammonium salts (proton transfer).
fn emit_acids_x_amines(e: &mut Emitter) {
    for amine in AMINES {
        for acid in ACIDS {
            // Skip H3BO3 (Lewis acid needing water/OH-) and most HCN pairs (keep classic NH3 + HCN).
            if acid.slug == "h3bo3" {
                continue;
            }
            if acid.slug == "hcn" && amine.slug != "nh3" {
                continue;
            }
            // Oxidizing halogen oxoacids excluded with hydrazine/hydroxylamine reductants.
            if amine.reductant && acid.oxidizing {
                continue;
            }
            // Weak aromatic amines / hydroxylamine require strong or moderate/stronger organic acids.
            if amine.weak_aromatic
                && matches!(
                    acid.slug,
                    "ch3cooh" | "c2h5cooh" | "c3h7cooh" | "c6h5cooh" | "c3h6o3" | "c4h6o5" | "hoch2cooh"
                )
            {
                continue;
            }
            // For H3PO4, organic amines form the 1:1 dihydrogen phosphate salt (authentic aqueous pKa),
            // whereas NH3 forms MAP, DAP, and triammonium phosphate (emitted separately below).
            if acid.slug == "h3po4" {
                let salt = build_bracket_ionic(
                    amine.cation,
                    amine.cation_charge,
                    amine.bracket_cation,
                    "H2PO4",
                    1,
                    false,
                );
                let reversible = amine.weak_aromatic;
                let (cond_en, cond_ro) = if amine.fume_hood {
                    (
                        "Room temperature, aqueous, fume hood".to_owned(),
                        "Temperatura camerei, apos, nișă".to_owned(),
                    )
                } else {
                    (
                        "Room temperature, aqueous".to_owned(),
                        "Temperatura camerei, apos".to_owned(),
                    )
                };
                e.push(
                    format!("gen_ab_am_h3po4_1_{}", amine.slug),
                    format!("Phosphoric acid + {} (dihydrogen phosphate)", amine.en),
                    format!("Acid fosforic + {} (dihidrogenofosfat)", amine.ro),
                    vec![
                        ("H3PO4".to_owned(), "aq"),
                        (amine.formula.to_owned(), amine.phase),
                    ],
                    vec![(salt.clone(), "aq")],
                    reversible,
                    cond_en,
                    cond_ro,
                    None,
                    format!(
                        "Proton transfer from H3PO4 to {} yields aqueous {} ({} dihydrogen phosphate).",
                        amine.formula, salt, amine.en_cation
                    ),
                    format!(
                        "Transferul de proton de la H3PO4 la {} produce {}(aq) (dihidrogenofosfat de {}).",
                        amine.formula, salt, amine.ro_cation
                    ),
                );
                continue;
            }

            // Build clean ammonium / alkylammonium salt formula.
            let salt = if amine.slug == "nh3" && acid.style == SaltStyle::AnionFirst {
                format!("{}NH4", acid.anion)
            } else if acid.style == SaltStyle::AnionFirst {
                if amine.cation_charge == 1 {
                    format!("[{}][{}]", amine.cation, acid.anion)
                } else {
                    build_bracket_ionic(
                        amine.cation,
                        amine.cation_charge,
                        amine.bracket_cation,
                        acid.anion,
                        acid.anion_charge,
                        false,
                    )
                }
            } else {
                let bracket_anion = acid.slug == "h3nso3" && amine.slug != "nh3";
                build_bracket_ionic(
                    amine.cation,
                    amine.cation_charge,
                    amine.bracket_cation,
                    acid.anion,
                    acid.anion_charge,
                    bracket_anion,
                )
            };

            let reversible = acid.strength == AcidStrength::VeryWeak
                || (amine.weak_aromatic && acid.strength == AcidStrength::Weak);

            let (cond_en, cond_ro) = if acid.plastic_vessel {
                (
                    "Room temperature, plastic vessel, fume hood".to_owned(),
                    "Temperatura camerei, vas din plastic, nișă".to_owned(),
                )
            } else if acid.fume_hood || amine.fume_hood {
                (
                    "Room temperature, aqueous, fume hood".to_owned(),
                    "Temperatura camerei, apos, nișă".to_owned(),
                )
            } else {
                (
                    "Room temperature, aqueous".to_owned(),
                    "Temperatura camerei, apos".to_owned(),
                )
            };

            let en_salt_name = format!("{} {}", amine.en_cation, acid.en_salt_suffix);
            let ro_salt_name = format!("{} {}", acid.ro_salt_prefix, amine.ro_cation);

            e.push(
                format!("gen_ab_am_{}_{}", acid.slug, amine.slug),
                format!("{} + {}", acid.en, amine.en),
                format!("{} + {}", acid.ro, amine.ro),
                vec![
                    (acid.formula.to_owned(), acid.phase),
                    (amine.formula.to_owned(), amine.phase),
                ],
                vec![(salt.clone(), "aq")],
                reversible,
                cond_en,
                cond_ro,
                None,
                format!(
                    "Exothermic Brønsted proton transfer yields clear {salt}(aq) ({en_salt_name}); amine odor diminishes."
                ),
                format!(
                    "Transferul exoterm de proton Brønsted produce {salt}(aq) limpede ({ro_salt_name}); mirosul de amină se atenuează."
                ),
            );
        }
    }

    // Classic stepwise ammonium phosphate & bisulfate neutralizations with ammonia.
    let nh3_extra: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
        (
            "nh3_h2so4_bisulf",
            "Sulfuric acid + Ammonia (1:1 bisulfate)",
            "Acid sulfuric + Amoniac (1:1 bisulfat)",
            "H2SO4",
            "NH4HSO4",
            "Partial proton transfer forms acidic ammonium bisulfate NH4HSO4(aq).",
            "Transferul parțial de proton formează bisulfat de amoniu acid NH4HSO4(aq).",
        ),
        (
            "nh3_h3po4_dap",
            "Phosphoric acid + Ammonia (1:2 DAP)",
            "Acid fosforic + Amoniac (1:2 DAP)",
            "H3PO4",
            "(NH4)2HPO4",
            "Exothermic neutralization yields diammonium hydrogen phosphate (NH4)2HPO4(aq).",
            "Neutralizarea exotermă produce hidrogenofosfat de diamoniu (NH4)2HPO4(aq).",
        ),
        (
            "nh3_h3po4_tri",
            "Phosphoric acid + Ammonia (1:3 complete)",
            "Acid fosforic + Amoniac (1:3 completă)",
            "H3PO4",
            "(NH4)3PO4",
            "Excess ammonia neutralizes H3PO4 to triammonium phosphate (NH4)3PO4(aq).",
            "Excesul de amoniac neutralizează H3PO4 până la fosfat de triamoniu (NH4)3PO4(aq).",
        ),
        (
            "nh3_h2c2o4_biox",
            "Oxalic acid + Ammonia (1:1 bioxalate)",
            "Acid oxalic + Amoniac (1:1 bioxalat)",
            "H2C2O4",
            "NH4HC2O4",
            "1:1 neutralization forms ammonium hydrogen oxalate NH4HC2O4(aq).",
            "Neutralizarea 1:1 formează hidrogenooxalat de amoniu NH4HC2O4(aq).",
        ),
        (
            "nh3_c4h6o6_bitart",
            "Tartaric acid + Ammonia (1:1 bitartrate)",
            "Acid tartric + Amoniac (1:1 bitartrat)",
            "C4H6O6",
            "NH4HC4H4O6",
            "1:1 proton transfer yields ammonium hydrogen tartrate NH4HC4H4O6(aq).",
            "Transferul de proton 1:1 produce hidrogenotartrat de amoniu NH4HC4H4O6(aq).",
        ),
    ];

    for &(slug, en, ro, acid_f, salt_f, obs_en, obs_ro) in nh3_extra {
        e.push(
            format!("gen_ab_am_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            vec![(acid_f.to_owned(), "aq"), ("NH3".to_owned(), "aq")],
            vec![(salt_f.to_owned(), "aq")],
            false,
            "Room temperature, aqueous, fume hood".to_owned(),
            "Temperatura camerei, apos, nișă".to_owned(),
            None,
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
    }
}

/// Section 5: Amphoteric oxides & hydroxides + strong alkali hydroxides -> aluminates,
/// zincates, plumbates, stannates, beryllates, chromites, gallates, antimonites, arsenites.
fn emit_amphoteric(e: &mut Emitter) {
    // 5a. Amphoteric hydroxides + strong aqueous alkali -> aqueous tetrahydroxo complexes.
    struct AmpHyd {
        slug: &'static str,
        formula: &'static str,
        en: &'static str,
        ro: &'static str,
        complex: &'static str,
        complex_charge: u8,
        en_suffix: &'static str,
        ro_prefix: &'static str,
        en_desc: &'static str,
        ro_desc: &'static str,
        sol_color_en: &'static str,
        sol_color_ro: &'static str,
    }

    const AMP_HYDR: &[AmpHyd] = &[
        AmpHyd {
            slug: "aloh3",
            formula: "Al(OH)3",
            en: "Aluminum hydroxide",
            ro: "Hidroxid de aluminiu",
            complex: "Al(OH)4",
            complex_charge: 1,
            en_suffix: "tetrahydroxoaluminate",
            ro_prefix: "tetrahidroxoaluminat de",
            en_desc: "White gelatinous Al(OH)3",
            ro_desc: "Al(OH)3 alb gelatinos",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpHyd {
            slug: "znoh2",
            formula: "Zn(OH)2",
            en: "Zinc hydroxide",
            ro: "Hidroxid de zinc",
            complex: "Zn(OH)4",
            complex_charge: 2,
            en_suffix: "tetrahydroxozincate",
            ro_prefix: "tetrahidroxozincat de",
            en_desc: "White gelatinous Zn(OH)2",
            ro_desc: "Zn(OH)2 alb gelatinos",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpHyd {
            slug: "pboh2",
            formula: "Pb(OH)2",
            en: "Lead(II) hydroxide",
            ro: "Hidroxid de plumb(II)",
            complex: "Pb(OH)4",
            complex_charge: 2,
            en_suffix: "tetrahydroxoplumbate(II)",
            ro_prefix: "tetrahidroxoplumbat(II) de",
            en_desc: "White amphoteric Pb(OH)2",
            ro_desc: "Pb(OH)2 alb amfoter",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpHyd {
            slug: "snoh2",
            formula: "Sn(OH)2",
            en: "Tin(II) hydroxide",
            ro: "Hidroxid de staniu(II)",
            complex: "Sn(OH)4",
            complex_charge: 2,
            en_suffix: "tetrahydroxostannate(II)",
            ro_prefix: "tetrahidroxostanat(II) de",
            en_desc: "White amphoteric Sn(OH)2",
            ro_desc: "Sn(OH)2 alb amfoter",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpHyd {
            slug: "beoh2",
            formula: "Be(OH)2",
            en: "Beryllium hydroxide",
            ro: "Hidroxid de beriliu",
            complex: "Be(OH)4",
            complex_charge: 2,
            en_suffix: "tetrahydroxoberyllate",
            ro_prefix: "tetrahidroxoberilat de",
            en_desc: "White gelatinous Be(OH)2",
            ro_desc: "Be(OH)2 alb gelatinos",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpHyd {
            slug: "croh3",
            formula: "Cr(OH)3",
            en: "Chromium(III) hydroxide",
            ro: "Hidroxid de crom(III)",
            complex: "Cr(OH)4",
            complex_charge: 1,
            en_suffix: "tetrahydroxochromate(III)",
            ro_prefix: "tetrahidroxocromat(III) de",
            en_desc: "Gray-green gelatinous Cr(OH)3",
            ro_desc: "Cr(OH)3 gelatinos gri-verzui",
            sol_color_en: "deep emerald-green",
            sol_color_ro: "verde-smarald intens",
        },
        AmpHyd {
            slug: "gaoh3",
            formula: "Ga(OH)3",
            en: "Gallium(III) hydroxide",
            ro: "Hidroxid de galiu(III)",
            complex: "Ga(OH)4",
            complex_charge: 1,
            en_suffix: "tetrahydroxogallate",
            ro_prefix: "tetrahidroxogalat de",
            en_desc: "White gelatinous Ga(OH)3",
            ro_desc: "Ga(OH)3 alb gelatinos",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
    ];

    for h in AMP_HYDR {
        for base in STRONG_ALKALI_BASES {
            let prod = build_bracket_ionic(
                base.cation,
                base.charge,
                false,
                h.complex,
                h.complex_charge,
                true,
            );
            let en_prod_name = format!("{} {}", base.en_cation, h.en_suffix);
            let ro_prod_name = format!("{} {}", h.ro_prefix, base.ro_cation);
            e.push(
                format!("gen_ab_amp_h_{}_{}", h.slug, base.slug),
                format!("{} + {} (amphoteric)", h.en, base.en),
                format!("{} + {} (amfoter)", h.ro, base.ro),
                vec![
                    (h.formula.to_owned(), "s"),
                    (base.formula.to_owned(), base.phase),
                ],
                vec![(prod.clone(), "aq")],
                false,
                "Room temperature, excess strong aqueous alkali".to_owned(),
                "Temperatura camerei, exces de bază alcalină apoasă tare".to_owned(),
                None,
                format!(
                    "{} dissolves in excess {} yielding a clear {} {prod}(aq) ({en_prod_name}) solution.",
                    h.en_desc, base.formula, h.sol_color_en
                ),
                format!(
                    "{} se dizolvă în exces de {} formând o soluție limpede {} de {prod}(aq) ({ro_prod_name}).",
                    h.ro_desc, base.formula, h.sol_color_ro
                ),
            );
        }
    }

    // 5b. Amphoteric oxides + hot aqueous strong alkali + H2O -> aqueous hydroxo-metallates.
    struct AmpOxAq {
        slug: &'static str,
        formula: &'static str,
        en: &'static str,
        ro: &'static str,
        complex: &'static str,
        complex_charge: u8,
        en_suffix: &'static str,
        ro_prefix: &'static str,
        sol_color_en: &'static str,
        sol_color_ro: &'static str,
    }

    const AMP_OX_AQ: &[AmpOxAq] = &[
        AmpOxAq {
            slug: "al2o3",
            formula: "Al2O3",
            en: "Aluminum oxide",
            ro: "Oxid de aluminiu",
            complex: "Al(OH)4",
            complex_charge: 1,
            en_suffix: "tetrahydroxoaluminate",
            ro_prefix: "tetrahidroxoaluminat de",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpOxAq {
            slug: "zno",
            formula: "ZnO",
            en: "Zinc oxide",
            ro: "Oxid de zinc",
            complex: "Zn(OH)4",
            complex_charge: 2,
            en_suffix: "tetrahydroxozincate",
            ro_prefix: "tetrahidroxozincat de",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpOxAq {
            slug: "pbo",
            formula: "PbO",
            en: "Lead(II) oxide",
            ro: "Oxid de plumb(II)",
            complex: "Pb(OH)4",
            complex_charge: 2,
            en_suffix: "tetrahydroxoplumbate(II)",
            ro_prefix: "tetrahidroxoplumbat(II) de",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpOxAq {
            slug: "sno",
            formula: "SnO",
            en: "Tin(II) oxide",
            ro: "Oxid de staniu(II)",
            complex: "Sn(OH)4",
            complex_charge: 2,
            en_suffix: "tetrahydroxostannate(II)",
            ro_prefix: "tetrahidroxostanat(II) de",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpOxAq {
            slug: "sno2",
            formula: "SnO2",
            en: "Tin(IV) oxide",
            ro: "Oxid de staniu(IV)",
            complex: "Sn(OH)6",
            complex_charge: 2,
            en_suffix: "hexahydroxostannate(IV)",
            ro_prefix: "hexahidroxostanat(IV) de",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpOxAq {
            slug: "beo",
            formula: "BeO",
            en: "Beryllium oxide",
            ro: "Oxid de beriliu",
            complex: "Be(OH)4",
            complex_charge: 2,
            en_suffix: "tetrahydroxoberyllate",
            ro_prefix: "tetrahidroxoberilat de",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
        AmpOxAq {
            slug: "cr2o3",
            formula: "Cr2O3",
            en: "Chromium(III) oxide",
            ro: "Oxid de crom(III)",
            complex: "Cr(OH)4",
            complex_charge: 1,
            en_suffix: "tetrahydroxochromate(III)",
            ro_prefix: "tetrahidroxocromat(III) de",
            sol_color_en: "deep emerald-green",
            sol_color_ro: "verde-smarald intens",
        },
        AmpOxAq {
            slug: "ga2o3",
            formula: "Ga2O3",
            en: "Gallium(III) oxide",
            ro: "Oxid de galiu(III)",
            complex: "Ga(OH)4",
            complex_charge: 1,
            en_suffix: "tetrahydroxogallate",
            ro_prefix: "tetrahidroxogalat de",
            sol_color_en: "colorless",
            sol_color_ro: "incoloră",
        },
    ];

    for ox in AMP_OX_AQ {
        for base in STRONG_ALKALI_BASES {
            let prod = build_bracket_ionic(
                base.cation,
                base.charge,
                false,
                ox.complex,
                ox.complex_charge,
                true,
            );
            let en_prod_name = format!("{} {}", base.en_cation, ox.en_suffix);
            let ro_prod_name = format!("{} {}", ox.ro_prefix, base.ro_cation);
            e.push(
                format!("gen_ab_amp_oaq_{}_{}", ox.slug, base.slug),
                format!("{} + {} (aqueous complex)", ox.en, base.en),
                format!("{} + {} (complex apos)", ox.ro, base.ro),
                vec![
                    (ox.formula.to_owned(), "s"),
                    (base.formula.to_owned(), base.phase),
                    ("H2O".to_owned(), "l"),
                ],
                vec![(prod.clone(), "aq")],
                false,
                "Hot concentrated aqueous alkali".to_owned(),
                "Soluție alcalină concentrată la cald".to_owned(),
                None,
                format!(
                    "Amphoteric {} digests in hot aqueous {} forming a clear {} {prod}(aq) ({en_prod_name}) solution.",
                    ox.formula, base.formula, ox.sol_color_en
                ),
                format!(
                    "Oxidul amfoter {} se dizolvă în {} apos concentrat la cald formând o soluție limpede {} de {prod}(aq) ({ro_prod_name}).",
                    ox.formula, base.formula, ox.sol_color_ro
                ),
            );
        }
    }

    // 5c. Amphoteric oxides + fused/hot alkali hydroxides -> anhydrous oxo-metallates + H2O.
    struct AmpOxFuse {
        slug: &'static str,
        formula: &'static str,
        en: &'static str,
        ro: &'static str,
        anion: &'static str,
        anion_charge: u8,
        en_suffix: &'static str,
        ro_prefix: &'static str,
        aq_alkali: bool,
    }

    const AMP_OX_FUSE: &[AmpOxFuse] = &[
        AmpOxFuse {
            slug: "al2o3",
            formula: "Al2O3",
            en: "Aluminum oxide",
            ro: "Oxid de aluminiu",
            anion: "AlO2",
            anion_charge: 1,
            en_suffix: "aluminate",
            ro_prefix: "aluminat de",
            aq_alkali: false,
        },
        AmpOxFuse {
            slug: "zno",
            formula: "ZnO",
            en: "Zinc oxide",
            ro: "Oxid de zinc",
            anion: "ZnO2",
            anion_charge: 2,
            en_suffix: "zincate",
            ro_prefix: "zincat de",
            aq_alkali: false,
        },
        AmpOxFuse {
            slug: "pbo",
            formula: "PbO",
            en: "Lead(II) oxide",
            ro: "Oxid de plumb(II)",
            anion: "PbO2",
            anion_charge: 2,
            en_suffix: "plumbate(II)",
            ro_prefix: "plumbat(II) de",
            aq_alkali: false,
        },
        AmpOxFuse {
            slug: "sno",
            formula: "SnO",
            en: "Tin(II) oxide",
            ro: "Oxid de staniu(II)",
            anion: "SnO2",
            anion_charge: 2,
            en_suffix: "stannate(II)",
            ro_prefix: "stanat(II) de",
            aq_alkali: false,
        },
        AmpOxFuse {
            slug: "sno2",
            formula: "SnO2",
            en: "Tin(IV) oxide",
            ro: "Oxid de staniu(IV)",
            anion: "SnO3",
            anion_charge: 2,
            en_suffix: "stannate(IV)",
            ro_prefix: "stanat(IV) de",
            aq_alkali: false,
        },
        AmpOxFuse {
            slug: "beo",
            formula: "BeO",
            en: "Beryllium oxide",
            ro: "Oxid de beriliu",
            anion: "BeO2",
            anion_charge: 2,
            en_suffix: "beryllate",
            ro_prefix: "berilat de",
            aq_alkali: false,
        },
        AmpOxFuse {
            slug: "cr2o3",
            formula: "Cr2O3",
            en: "Chromium(III) oxide",
            ro: "Oxid de crom(III)",
            anion: "CrO2",
            anion_charge: 1,
            en_suffix: "chromite",
            ro_prefix: "cromit de",
            aq_alkali: false,
        },
        AmpOxFuse {
            slug: "ga2o3",
            formula: "Ga2O3",
            en: "Gallium(III) oxide",
            ro: "Oxid de galiu(III)",
            anion: "GaO2",
            anion_charge: 1,
            en_suffix: "gallate",
            ro_prefix: "galat de",
            aq_alkali: false,
        },
        AmpOxFuse {
            slug: "sb2o3",
            formula: "Sb2O3",
            en: "Antimony(III) oxide",
            ro: "Trioxid de antimoniu",
            anion: "SbO2",
            anion_charge: 1,
            en_suffix: "antimonite",
            ro_prefix: "antimonit de",
            aq_alkali: true,
        },
        AmpOxFuse {
            slug: "as2o3",
            formula: "As2O3",
            en: "Arsenic(III) oxide",
            ro: "Trioxid de arsen",
            anion: "AsO2",
            anion_charge: 1,
            en_suffix: "meta-arsenite",
            ro_prefix: "metaarsenit de",
            aq_alkali: true,
        },
        AmpOxFuse {
            slug: "geo2",
            formula: "GeO2",
            en: "Germanium dioxide",
            ro: "Dioxid de germaniu",
            anion: "GeO3",
            anion_charge: 2,
            en_suffix: "germanate",
            ro_prefix: "germanat de",
            aq_alkali: true,
        },
        AmpOxFuse {
            slug: "teo2",
            formula: "TeO2",
            en: "Tellurium dioxide",
            ro: "Dioxid de telur",
            anion: "TeO3",
            anion_charge: 2,
            en_suffix: "tellurite",
            ro_prefix: "telurit de",
            aq_alkali: true,
        },
    ];

    for ox in AMP_OX_FUSE {
        for base in STRONG_ALKALI_BASES {
            let prod = ionic_formula(base.cation, base.charge, ox.anion, ox.anion_charge);
            let en_prod_name = format!("{} {}", base.en_cation, ox.en_suffix);
            let ro_prod_name = format!("{} {}", ox.ro_prefix, base.ro_cation);
            let (base_ph, prod_ph, h2o_ph, cond_en, cond_ro, obs_en, obs_ro) = if ox.aq_alkali {
                let p_ph = if base.charge == 1 { "aq" } else { "s" };
                (
                    base.phase,
                    p_ph,
                    "l",
                    "Warm aqueous strong alkali".to_owned(),
                    "Soluție alcalină tare la cald".to_owned(),
                    format!(
                        "Amphoteric {} dissolves in warm {} forming {prod}({p_ph}) ({en_prod_name}).",
                        ox.formula, base.formula
                    ),
                    format!(
                        "Oxidul amfoter {} se dizolvă în {} cald formând {prod}({p_ph}) ({ro_prod_name}).",
                        ox.formula, base.formula
                    ),
                )
            } else {
                (
                    "s",
                    "s",
                    "g",
                    "Alkali fusion (400–600 °C)".to_owned(),
                    "Topire alcalină (400–600 °C)".to_owned(),
                    format!(
                        "Fusion of amphoteric {} with molten {} forms solid {prod} ({en_prod_name}) and steam.",
                        ox.formula, base.formula
                    ),
                    format!(
                        "Topirea oxidului amfoter {} cu {} topit formează {prod} solid ({ro_prod_name}) și vapori de apă.",
                        ox.formula, base.formula
                    ),
                )
            };
            e.push(
                format!("gen_ab_amp_ox_{}_{}", ox.slug, base.slug),
                format!("{} + {} ({en_prod_name})", ox.en, base.en),
                format!("{} + {} ({ro_prod_name})", ox.ro, base.ro),
                vec![
                    (ox.formula.to_owned(), "s"),
                    (base.formula.to_owned(), base_ph),
                ],
                vec![(prod, prod_ph), ("H2O".to_owned(), h2o_ph)],
                false,
                cond_en,
                cond_ro,
                None,
                obs_en,
                obs_ro,
            );
        }
    }
}

/// Section 6: Acidic salts + strong bases -> normal salts + H2O(l),
/// plus stepwise partial neutralizations of polyprotic acids & special oxyacids (H2SO3, HNO2, HClO, H3PO3, H3PO2).
fn emit_acidic_salts_and_stepwise(e: &mut Emitter) {
    // 6a. Same-cation acidic salt + strong base -> normal or intermediate salt + H2O(l).
    struct SameCationAcidSalt {
        slug: &'static str,
        salt_f: &'static str,
        salt_ph: &'static str,
        salt_en: &'static str,
        salt_ro: &'static str,
        base_f: &'static str,
        base_ph: &'static str,
        base_en: &'static str,
        base_ro: &'static str,
        prod_f: &'static str,
        prod_ph: &'static str,
        prod_en: &'static str,
        prod_ro: &'static str,
    }

    const SAME_CATION_ACID_SALTS: &[SameCationAcidSalt] = &[
        // Bisulfates
        SameCationAcidSalt { slug: "nahso4_naoh", salt_f: "NaHSO4", salt_ph: "aq", salt_en: "Sodium bisulfate", salt_ro: "Bisulfat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2SO4", prod_ph: "aq", prod_en: "sodium sulfate", prod_ro: "sulfat de sodiu" },
        SameCationAcidSalt { slug: "khso4_koh", salt_f: "KHSO4", salt_ph: "aq", salt_en: "Potassium bisulfate", salt_ro: "Bisulfat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2SO4", prod_ph: "aq", prod_en: "potassium sulfate", prod_ro: "sulfat de potasiu" },
        SameCationAcidSalt { slug: "lihso4_lioh", salt_f: "LiHSO4", salt_ph: "aq", salt_en: "Lithium bisulfate", salt_ro: "Bisulfat de litiu", base_f: "LiOH", base_ph: "aq", base_en: "Lithium hydroxide", base_ro: "Hidroxid de litiu", prod_f: "Li2SO4", prod_ph: "aq", prod_en: "lithium sulfate", prod_ro: "sulfat de litiu" },
        SameCationAcidSalt { slug: "rbhso4_rboh", salt_f: "RbHSO4", salt_ph: "aq", salt_en: "Rubidium bisulfate", salt_ro: "Bisulfat de rubidiu", base_f: "RbOH", base_ph: "aq", base_en: "Rubidium hydroxide", base_ro: "Hidroxid de rubidiu", prod_f: "Rb2SO4", prod_ph: "aq", prod_en: "rubidium sulfate", prod_ro: "sulfat de rubidiu" },
        SameCationAcidSalt { slug: "cshso4_csoh", salt_f: "CsHSO4", salt_ph: "aq", salt_en: "Cesium bisulfate", salt_ro: "Bisulfat de cesiu", base_f: "CsOH", base_ph: "aq", base_en: "Cesium hydroxide", base_ro: "Hidroxid de cesiu", prod_f: "Cs2SO4", prod_ph: "aq", prod_en: "cesium sulfate", prod_ro: "sulfat de cesiu" },
        // Dihydrogen & hydrogen phosphates (alkali)
        SameCationAcidSalt { slug: "nah2po4_naoh_1", salt_f: "NaH2PO4", salt_ph: "aq", salt_en: "Sodium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide (1:1)", base_ro: "Hidroxid de sodiu (1:1)", prod_f: "Na2HPO4", prod_ph: "aq", prod_en: "disodium hydrogen phosphate", prod_ro: "hidrogenofosfat disodic" },
        SameCationAcidSalt { slug: "nah2po4_naoh_2", salt_f: "NaH2PO4", salt_ph: "aq", salt_en: "Sodium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide (complete)", base_ro: "Hidroxid de sodiu (complet)", prod_f: "Na3PO4", prod_ph: "aq", prod_en: "trisodium phosphate", prod_ro: "fosfat trisodic" },
        SameCationAcidSalt { slug: "na2hpo4_naoh", salt_f: "Na2HPO4", salt_ph: "aq", salt_en: "Disodium hydrogen phosphate", salt_ro: "Hidrogenofosfat disodic", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na3PO4", prod_ph: "aq", prod_en: "trisodium phosphate", prod_ro: "fosfat trisodic" },
        SameCationAcidSalt { slug: "kh2po4_koh_1", salt_f: "KH2PO4", salt_ph: "aq", salt_en: "Potassium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide (1:1)", base_ro: "Hidroxid de potasiu (1:1)", prod_f: "K2HPO4", prod_ph: "aq", prod_en: "dipotassium hydrogen phosphate", prod_ro: "hidrogenofosfat dipotasic" },
        SameCationAcidSalt { slug: "kh2po4_koh_2", salt_f: "KH2PO4", salt_ph: "aq", salt_en: "Potassium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide (complete)", base_ro: "Hidroxid de potasiu (complet)", prod_f: "K3PO4", prod_ph: "aq", prod_en: "tripotassium phosphate", prod_ro: "fosfat tripotasic" },
        SameCationAcidSalt { slug: "k2hpo4_koh", salt_f: "K2HPO4", salt_ph: "aq", salt_en: "Dipotassium hydrogen phosphate", salt_ro: "Hidrogenofosfat dipotasic", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K3PO4", prod_ph: "aq", prod_en: "tripotassium phosphate", prod_ro: "fosfat tripotasic" },
        SameCationAcidSalt { slug: "lih2po4_lioh_1", salt_f: "LiH2PO4", salt_ph: "aq", salt_en: "Lithium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de litiu", base_f: "LiOH", base_ph: "aq", base_en: "Lithium hydroxide (1:1)", base_ro: "Hidroxid de litiu (1:1)", prod_f: "Li2HPO4", prod_ph: "aq", prod_en: "dilithium hydrogen phosphate", prod_ro: "hidrogenofosfat de dilitiu" },
        SameCationAcidSalt { slug: "lih2po4_lioh_2", salt_f: "LiH2PO4", salt_ph: "aq", salt_en: "Lithium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de litiu", base_f: "LiOH", base_ph: "aq", base_en: "Lithium hydroxide (complete)", base_ro: "Hidroxid de litiu (complet)", prod_f: "Li3PO4", prod_ph: "s", prod_en: "trilithium phosphate", prod_ro: "fosfat de trilitiu" },
        SameCationAcidSalt { slug: "li2hpo4_lioh", salt_f: "Li2HPO4", salt_ph: "aq", salt_en: "Dilithium hydrogen phosphate", salt_ro: "Hidrogenofosfat de dilitiu", base_f: "LiOH", base_ph: "aq", base_en: "Lithium hydroxide", base_ro: "Hidroxid de litiu", prod_f: "Li3PO4", prod_ph: "s", prod_en: "trilithium phosphate", prod_ro: "fosfat de trilitiu" },
        SameCationAcidSalt { slug: "rbh2po4_rboh_1", salt_f: "RbH2PO4", salt_ph: "aq", salt_en: "Rubidium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de rubidiu", base_f: "RbOH", base_ph: "aq", base_en: "Rubidium hydroxide (1:1)", base_ro: "Hidroxid de rubidiu (1:1)", prod_f: "Rb2HPO4", prod_ph: "aq", prod_en: "dirubidium hydrogen phosphate", prod_ro: "hidrogenofosfat de dirubidiu" },
        SameCationAcidSalt { slug: "rb2hpo4_rboh", salt_f: "Rb2HPO4", salt_ph: "aq", salt_en: "Dirubidium hydrogen phosphate", salt_ro: "Hidrogenofosfat de dirubidiu", base_f: "RbOH", base_ph: "aq", base_en: "Rubidium hydroxide", base_ro: "Hidroxid de rubidiu", prod_f: "Rb3PO4", prod_ph: "aq", prod_en: "trirubidium phosphate", prod_ro: "fosfat de trirubidiu" },
        SameCationAcidSalt { slug: "csh2po4_csoh_1", salt_f: "CsH2PO4", salt_ph: "aq", salt_en: "Cesium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de cesiu", base_f: "CsOH", base_ph: "aq", base_en: "Cesium hydroxide (1:1)", base_ro: "Hidroxid de cesiu (1:1)", prod_f: "Cs2HPO4", prod_ph: "aq", prod_en: "dicesium hydrogen phosphate", prod_ro: "hidrogenofosfat de dicesiu" },
        SameCationAcidSalt { slug: "cs2hpo4_csoh", salt_f: "Cs2HPO4", salt_ph: "aq", salt_en: "Dicesium hydrogen phosphate", salt_ro: "Hidrogenofosfat de dicesiu", base_f: "CsOH", base_ph: "aq", base_en: "Cesium hydroxide", base_ro: "Hidroxid de cesiu", prod_f: "Cs3PO4", prod_ph: "aq", prod_en: "tricesium phosphate", prod_ro: "fosfat de tricesiu" },
        // Alkaline-earth acid phosphates
        SameCationAcidSalt { slug: "cah2po4_2_caoh2_1", salt_f: "Ca(H2PO4)2", salt_ph: "aq", salt_en: "Monocalcium phosphate", salt_ro: "Dihidrogenofosfat de calciu", base_f: "Ca(OH)2", base_ph: "aq", base_en: "Calcium hydroxide (1:1)", base_ro: "Hidroxid de calciu (1:1)", prod_f: "CaHPO4", prod_ph: "s", prod_en: "dicalcium phosphate", prod_ro: "hidrogenofosfat de calciu" },
        SameCationAcidSalt { slug: "cah2po4_2_caoh2_2", salt_f: "Ca(H2PO4)2", salt_ph: "aq", salt_en: "Monocalcium phosphate", salt_ro: "Dihidrogenofosfat de calciu", base_f: "Ca(OH)2", base_ph: "aq", base_en: "Calcium hydroxide (complete)", base_ro: "Hidroxid de calciu (complet)", prod_f: "Ca3(PO4)2", prod_ph: "s", prod_en: "tricalcium phosphate", prod_ro: "fosfat tricalcic" },
        SameCationAcidSalt { slug: "cahpo4_caoh2", salt_f: "CaHPO4", salt_ph: "s", salt_en: "Dicalcium phosphate", salt_ro: "Hidrogenofosfat de calciu", base_f: "Ca(OH)2", base_ph: "aq", base_en: "Calcium hydroxide", base_ro: "Hidroxid de calciu", prod_f: "Ca3(PO4)2", prod_ph: "s", prod_en: "tricalcium phosphate", prod_ro: "fosfat tricalcic" },
        SameCationAcidSalt { slug: "mgh2po4_2_mgoh2", salt_f: "Mg(H2PO4)2", salt_ph: "aq", salt_en: "Magnesium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de magneziu", base_f: "Mg(OH)2", base_ph: "s", base_en: "Magnesium hydroxide", base_ro: "Hidroxid de magneziu", prod_f: "Mg3(PO4)2", prod_ph: "s", prod_en: "trimagnesium phosphate", prod_ro: "fosfat de magneziu" },
        SameCationAcidSalt { slug: "mghpo4_mgoh2", salt_f: "MgHPO4", salt_ph: "s", salt_en: "Magnesium hydrogen phosphate", salt_ro: "Hidrogenofosfat de magneziu", base_f: "Mg(OH)2", base_ph: "s", base_en: "Magnesium hydroxide", base_ro: "Hidroxid de magneziu", prod_f: "Mg3(PO4)2", prod_ph: "s", prod_en: "trimagnesium phosphate", prod_ro: "fosfat de magneziu" },
        SameCationAcidSalt { slug: "bah2po4_2_baoh2", salt_f: "Ba(H2PO4)2", salt_ph: "aq", salt_en: "Barium dihydrogen phosphate", salt_ro: "Dihidrogenofosfat de bariu", base_f: "Ba(OH)2", base_ph: "aq", base_en: "Barium hydroxide", base_ro: "Hidroxid de bariu", prod_f: "Ba3(PO4)2", prod_ph: "s", prod_en: "barium phosphate", prod_ro: "fosfat de bariu" },
        SameCationAcidSalt { slug: "bahpo4_baoh2", salt_f: "BaHPO4", salt_ph: "s", salt_en: "Barium hydrogen phosphate", salt_ro: "Hidrogenofosfat de bariu", base_f: "Ba(OH)2", base_ph: "aq", base_en: "Barium hydroxide", base_ro: "Hidroxid de bariu", prod_f: "Ba3(PO4)2", prod_ph: "s", prod_en: "barium phosphate", prod_ro: "fosfat de bariu" },
        SameCationAcidSalt { slug: "srhpo4_sroh2", salt_f: "SrHPO4", salt_ph: "s", salt_en: "Strontium hydrogen phosphate", salt_ro: "Hidrogenofosfat de stronțiu", base_f: "Sr(OH)2", base_ph: "aq", base_en: "Strontium hydroxide", base_ro: "Hidroxid de stronțiu", prod_f: "Sr3(PO4)2", prod_ph: "s", prod_en: "strontium phosphate", prod_ro: "fosfat de stronțiu" },
        // Bicarbonates (including Clark's lime water-softening)
        SameCationAcidSalt { slug: "nahco3_naoh", salt_f: "NaHCO3", salt_ph: "aq", salt_en: "Sodium bicarbonate", salt_ro: "Bicarbonat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2CO3", prod_ph: "aq", prod_en: "sodium carbonate", prod_ro: "carbonat de sodiu" },
        SameCationAcidSalt { slug: "khco3_koh", salt_f: "KHCO3", salt_ph: "aq", salt_en: "Potassium bicarbonate", salt_ro: "Bicarbonat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2CO3", prod_ph: "aq", prod_en: "potassium carbonate", prod_ro: "carbonat de potasiu" },
        SameCationAcidSalt { slug: "lihco3_lioh", salt_f: "LiHCO3", salt_ph: "aq", salt_en: "Lithium bicarbonate", salt_ro: "Bicarbonat de litiu", base_f: "LiOH", base_ph: "aq", base_en: "Lithium hydroxide", base_ro: "Hidroxid de litiu", prod_f: "Li2CO3", prod_ph: "s", prod_en: "lithium carbonate", prod_ro: "carbonat de litiu" },
        SameCationAcidSalt { slug: "rbhco3_rboh", salt_f: "RbHCO3", salt_ph: "aq", salt_en: "Rubidium bicarbonate", salt_ro: "Bicarbonat de rubidiu", base_f: "RbOH", base_ph: "aq", base_en: "Rubidium hydroxide", base_ro: "Hidroxid de rubidiu", prod_f: "Rb2CO3", prod_ph: "aq", prod_en: "rubidium carbonate", prod_ro: "carbonat de rubidiu" },
        SameCationAcidSalt { slug: "cshco3_csoh", salt_f: "CsHCO3", salt_ph: "aq", salt_en: "Cesium bicarbonate", salt_ro: "Bicarbonat de cesiu", base_f: "CsOH", base_ph: "aq", base_en: "Cesium hydroxide", base_ro: "Hidroxid de cesiu", prod_f: "Cs2CO3", prod_ph: "aq", prod_en: "cesium carbonate", prod_ro: "carbonat de cesiu" },
        SameCationAcidSalt { slug: "cahco3_2_caoh2", salt_f: "Ca(HCO3)2", salt_ph: "aq", salt_en: "Calcium bicarbonate", salt_ro: "Bicarbonat de calciu", base_f: "Ca(OH)2", base_ph: "aq", base_en: "Calcium hydroxide (lime softening)", base_ro: "Hidroxid de calciu (dedurizare cu var)", prod_f: "CaCO3", prod_ph: "s", prod_en: "calcium carbonate", prod_ro: "carbonat de calciu" },
        SameCationAcidSalt { slug: "mghco3_2_mgoh2", salt_f: "Mg(HCO3)2", salt_ph: "aq", salt_en: "Magnesium bicarbonate", salt_ro: "Bicarbonat de magneziu", base_f: "Mg(OH)2", base_ph: "s", base_en: "Magnesium hydroxide", base_ro: "Hidroxid de magneziu", prod_f: "MgCO3", prod_ph: "s", prod_en: "magnesium carbonate", prod_ro: "carbonat de magneziu" },
        SameCationAcidSalt { slug: "srhco3_2_sroh2", salt_f: "Sr(HCO3)2", salt_ph: "aq", salt_en: "Strontium bicarbonate", salt_ro: "Bicarbonat de stronțiu", base_f: "Sr(OH)2", base_ph: "aq", base_en: "Strontium hydroxide", base_ro: "Hidroxid de stronțiu", prod_f: "SrCO3", prod_ph: "s", prod_en: "strontium carbonate", prod_ro: "carbonat de stronțiu" },
        SameCationAcidSalt { slug: "bahco3_2_baoh2", salt_f: "Ba(HCO3)2", salt_ph: "aq", salt_en: "Barium bicarbonate", salt_ro: "Bicarbonat de bariu", base_f: "Ba(OH)2", base_ph: "aq", base_en: "Barium hydroxide", base_ro: "Hidroxid de bariu", prod_f: "BaCO3", prod_ph: "s", prod_en: "barium carbonate", prod_ro: "carbonat de bariu" },
        // Bisulfites, hydrosulfides, hydrogen phosphites, hydrogen arsenates
        SameCationAcidSalt { slug: "nahso3_naoh", salt_f: "NaHSO3", salt_ph: "aq", salt_en: "Sodium bisulfite", salt_ro: "Bisulfit de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2SO3", prod_ph: "aq", prod_en: "sodium sulfite", prod_ro: "sulfit de sodiu" },
        SameCationAcidSalt { slug: "khso3_koh", salt_f: "KHSO3", salt_ph: "aq", salt_en: "Potassium bisulfite", salt_ro: "Bisulfit de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2SO3", prod_ph: "aq", prod_en: "potassium sulfite", prod_ro: "sulfit de potasiu" },
        SameCationAcidSalt { slug: "cahso3_2_caoh2", salt_f: "Ca(HSO3)2", salt_ph: "aq", salt_en: "Calcium bisulfite", salt_ro: "Bisulfit de calciu", base_f: "Ca(OH)2", base_ph: "aq", base_en: "Calcium hydroxide", base_ro: "Hidroxid de calciu", prod_f: "CaSO3", prod_ph: "s", prod_en: "calcium sulfite", prod_ro: "sulfit de calciu" },
        SameCationAcidSalt { slug: "nahs_naoh", salt_f: "NaHS", salt_ph: "aq", salt_en: "Sodium hydrosulfide", salt_ro: "Hidrogenosulfură de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2S", prod_ph: "aq", prod_en: "sodium sulfide", prod_ro: "sulfură de sodiu" },
        SameCationAcidSalt { slug: "khs_koh", salt_f: "KHS", salt_ph: "aq", salt_en: "Potassium hydrosulfide", salt_ro: "Hidrogenosulfură de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2S", prod_ph: "aq", prod_en: "potassium sulfide", prod_ro: "sulfură de potasiu" },
        SameCationAcidSalt { slug: "nah2po3_naoh", salt_f: "NaH2PO3", salt_ph: "aq", salt_en: "Sodium dihydrogen phosphite", salt_ro: "Dihidrogenofosfit de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2HPO3", prod_ph: "aq", prod_en: "disodium hydrogen phosphite", prod_ro: "hidrogenofosfit disodic" },
        SameCationAcidSalt { slug: "kh2po3_koh", salt_f: "KH2PO3", salt_ph: "aq", salt_en: "Potassium dihydrogen phosphite", salt_ro: "Dihidrogenofosfit de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2HPO3", prod_ph: "aq", prod_en: "dipotassium hydrogen phosphite", prod_ro: "hidrogenofosfit dipotasic" },
        SameCationAcidSalt { slug: "nah2aso4_naoh", salt_f: "NaH2AsO4", salt_ph: "aq", salt_en: "Sodium dihydrogen arsenate", salt_ro: "Dihidrogenoarseniat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2HAsO4", prod_ph: "aq", prod_en: "disodium hydrogen arsenate", prod_ro: "hidrogenoarseniat disodic" },
        SameCationAcidSalt { slug: "na2haso4_naoh", salt_f: "Na2HAsO4", salt_ph: "aq", salt_en: "Disodium hydrogen arsenate", salt_ro: "Hidrogenoarseniat disodic", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na3AsO4", prod_ph: "aq", prod_en: "trisodium arsenate", prod_ro: "arseniat trisodic" },
        SameCationAcidSalt { slug: "kh2aso4_koh", salt_f: "KH2AsO4", salt_ph: "aq", salt_en: "Potassium dihydrogen arsenate", salt_ro: "Dihidrogenoarseniat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2HAsO4", prod_ph: "aq", prod_en: "dipotassium hydrogen arsenate", prod_ro: "hidrogenoarseniat dipotasic" },
        SameCationAcidSalt { slug: "k2haso4_koh", salt_f: "K2HAsO4", salt_ph: "aq", salt_en: "Dipotassium hydrogen arsenate", salt_ro: "Hidrogenoarseniat dipotasic", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K3AsO4", prod_ph: "aq", prod_en: "tripotassium arsenate", prod_ro: "arseniat tripotasic" },
        // Acidic organic salts (bitartrates / Rochelle salt, bioxalates, citrates, malates)
        SameCationAcidSalt { slug: "khc4h4o6_naoh_rochelle", salt_f: "KHC4H4O6", salt_ph: "s", salt_en: "Potassium bitartrate (cream of tartar)", salt_ro: "Bitartrat de potasiu (cremă de tartar)", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide (Rochelle salt)", base_ro: "Hidroxid de sodiu (sare Seignette)", prod_f: "KNaC4H4O6", prod_ph: "aq", prod_en: "potassium sodium tartrate", prod_ro: "tartrat dublu de sodiu și potasiu" },
        SameCationAcidSalt { slug: "khc4h4o6_koh", salt_f: "KHC4H4O6", salt_ph: "s", salt_en: "Potassium bitartrate", salt_ro: "Bitartrat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2C4H4O6", prod_ph: "aq", prod_en: "dipotassium tartrate", prod_ro: "tartrat de potasiu" },
        SameCationAcidSalt { slug: "nahc4h4o6_naoh", salt_f: "NaHC4H4O6", salt_ph: "aq", salt_en: "Sodium bitartrate", salt_ro: "Bitartrat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2C4H4O6", prod_ph: "aq", prod_en: "disodium tartrate", prod_ro: "tartrat de sodiu" },
        SameCationAcidSalt { slug: "nahc4h4o6_koh", salt_f: "NaHC4H4O6", salt_ph: "aq", salt_en: "Sodium bitartrate", salt_ro: "Bitartrat de sodiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "KNaC4H4O6", prod_ph: "aq", prod_en: "potassium sodium tartrate", prod_ro: "tartrat dublu de sodiu și potasiu" },
        SameCationAcidSalt { slug: "nahc2o4_naoh", salt_f: "NaHC2O4", salt_ph: "aq", salt_en: "Sodium bioxalate", salt_ro: "Hidrogenooxalat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2C2O4", prod_ph: "aq", prod_en: "sodium oxalate", prod_ro: "oxalat de sodiu" },
        SameCationAcidSalt { slug: "khc2o4_koh", salt_f: "KHC2O4", salt_ph: "aq", salt_en: "Potassium bioxalate", salt_ro: "Hidrogenooxalat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2C2O4", prod_ph: "aq", prod_en: "potassium oxalate", prod_ro: "oxalat de potasiu" },
        SameCationAcidSalt { slug: "nah2c6h5o7_naoh_1", salt_f: "NaH2C6H5O7", salt_ph: "aq", salt_en: "Monosodium citrate", salt_ro: "Dihidrogenocitrat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide (1:1)", base_ro: "Hidroxid de sodiu (1:1)", prod_f: "Na2HC6H5O7", prod_ph: "aq", prod_en: "disodium hydrogen citrate", prod_ro: "hidrogenocitrat disodic" },
        SameCationAcidSalt { slug: "nah2c6h5o7_naoh_2", salt_f: "NaH2C6H5O7", salt_ph: "aq", salt_en: "Monosodium citrate", salt_ro: "Dihidrogenocitrat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide (complete)", base_ro: "Hidroxid de sodiu (complet)", prod_f: "Na3C6H5O7", prod_ph: "aq", prod_en: "trisodium citrate", prod_ro: "citrat trisodic" },
        SameCationAcidSalt { slug: "na2hc6h5o7_naoh", salt_f: "Na2HC6H5O7", salt_ph: "aq", salt_en: "Disodium hydrogen citrate", salt_ro: "Hidrogenocitrat disodic", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na3C6H5O7", prod_ph: "aq", prod_en: "trisodium citrate", prod_ro: "citrat trisodic" },
        SameCationAcidSalt { slug: "kh2c6h5o7_koh_1", salt_f: "KH2C6H5O7", salt_ph: "aq", salt_en: "Monopotassium citrate", salt_ro: "Dihidrogenocitrat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide (1:1)", base_ro: "Hidroxid de potasiu (1:1)", prod_f: "K2HC6H5O7", prod_ph: "aq", prod_en: "dipotassium hydrogen citrate", prod_ro: "hidrogenocitrat dipotasic" },
        SameCationAcidSalt { slug: "kh2c6h5o7_koh_2", salt_f: "KH2C6H5O7", salt_ph: "aq", salt_en: "Monopotassium citrate", salt_ro: "Dihidrogenocitrat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide (complete)", base_ro: "Hidroxid de potasiu (complet)", prod_f: "K3C6H5O7", prod_ph: "aq", prod_en: "tripotassium citrate", prod_ro: "citrat tripotasic" },
        SameCationAcidSalt { slug: "k2hc6h5o7_koh", salt_f: "K2HC6H5O7", salt_ph: "aq", salt_en: "Dipotassium hydrogen citrate", salt_ro: "Hidrogenocitrat dipotasic", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K3C6H5O7", prod_ph: "aq", prod_en: "tripotassium citrate", prod_ro: "citrat tripotasic" },
        SameCationAcidSalt { slug: "nahc4h4o5_naoh", salt_f: "NaHC4H4O5", salt_ph: "aq", salt_en: "Sodium hydrogen malate", salt_ro: "Hidrogenomalat de sodiu", base_f: "NaOH", base_ph: "aq", base_en: "Sodium hydroxide", base_ro: "Hidroxid de sodiu", prod_f: "Na2C4H4O5", prod_ph: "aq", prod_en: "disodium malate", prod_ro: "malat de sodiu" },
        SameCationAcidSalt { slug: "khc4h4o5_koh", salt_f: "KHC4H4O5", salt_ph: "aq", salt_en: "Potassium hydrogen malate", salt_ro: "Hidrogenomalat de potasiu", base_f: "KOH", base_ph: "aq", base_en: "Potassium hydroxide", base_ro: "Hidroxid de potasiu", prod_f: "K2C4H4O5", prod_ph: "aq", prod_en: "dipotassium malate", prod_ro: "malat de potasiu" },
    ];

    for r in SAME_CATION_ACID_SALTS {
        let (obs_en, obs_ro) = if r.prod_ph == "s" {
            (
                format!(
                    "Neutralization of {} by {} precipitates white {}(s) ({}).",
                    r.salt_f, r.base_f, r.prod_f, r.prod_en
                ),
                format!(
                    "Neutralizarea {} cu {} formează precipitatul alb de {}(s) ({}).",
                    r.salt_f, r.base_f, r.prod_f, r.prod_ro
                ),
            )
        } else {
            (
                format!(
                    "Exothermic deprotonation of {} by {} yields clear colorless {}(aq) ({}).",
                    r.salt_f, r.base_f, r.prod_f, r.prod_en
                ),
                format!(
                    "Deprotonarea exotermă a {} cu {} produce o soluție limpede incoloră de {}(aq) ({}).",
                    r.salt_f, r.base_f, r.prod_f, r.prod_ro
                ),
            )
        };
        e.push(
            format!("gen_ab_as_{}", r.slug),
            format!("{} + {}", r.salt_en, r.base_en),
            format!("{} + {}", r.salt_ro, r.base_ro),
            vec![
                (r.salt_f.to_owned(), r.salt_ph),
                (r.base_f.to_owned(), r.base_ph),
            ],
            vec![
                (r.prod_f.to_owned(), r.prod_ph),
                ("H2O".to_owned(), "l"),
            ],
            false,
            "Room temperature, aqueous".to_owned(),
            "Temperatura camerei, apos".to_owned(),
            None,
            obs_en,
            obs_ro,
        );
    }

    // 6b. Cross-cation acidic salts (NaHSO4, KHSO4, NaH2PO4, Na2HPO4, KH2PO4, K2HPO4, NaHCO3, KHCO3)
    //     + different strong bases (LiOH, NaOH, KOH, Ca(OH)2, Sr(OH)2, Ba(OH)2) -> normal salts + H2O(l).
    struct CrossAcidSalt {
        slug: &'static str,
        formula: &'static str,
        cation: &'static str,
        anion: &'static str,
        anion_charge: u8,
        en: &'static str,
        ro: &'static str,
        own_norm: &'static str,
    }

    const CROSS_ACID_SALTS: &[CrossAcidSalt] = &[
        CrossAcidSalt { slug: "nahso4", formula: "NaHSO4", cation: "Na", anion: "SO4", anion_charge: 2, en: "Sodium bisulfate", ro: "Bisulfat de sodiu", own_norm: "Na2SO4" },
        CrossAcidSalt { slug: "khso4", formula: "KHSO4", cation: "K", anion: "SO4", anion_charge: 2, en: "Potassium bisulfate", ro: "Bisulfat de potasiu", own_norm: "K2SO4" },
        CrossAcidSalt { slug: "nah2po4", formula: "NaH2PO4", cation: "Na", anion: "PO4", anion_charge: 3, en: "Sodium dihydrogen phosphate", ro: "Dihidrogenofosfat de sodiu", own_norm: "Na3PO4" },
        CrossAcidSalt { slug: "na2hpo4", formula: "Na2HPO4", cation: "Na", anion: "PO4", anion_charge: 3, en: "Disodium hydrogen phosphate", ro: "Hidrogenofosfat disodic", own_norm: "Na3PO4" },
        CrossAcidSalt { slug: "kh2po4", formula: "KH2PO4", cation: "K", anion: "PO4", anion_charge: 3, en: "Potassium dihydrogen phosphate", ro: "Dihidrogenofosfat de potasiu", own_norm: "K3PO4" },
        CrossAcidSalt { slug: "k2hpo4", formula: "K2HPO4", cation: "K", anion: "PO4", anion_charge: 3, en: "Dipotassium hydrogen phosphate", ro: "Hidrogenofosfat dipotasic", own_norm: "K3PO4" },
        CrossAcidSalt { slug: "nahco3", formula: "NaHCO3", cation: "Na", anion: "CO3", anion_charge: 2, en: "Sodium bicarbonate", ro: "Bicarbonat de sodiu", own_norm: "Na2CO3" },
        CrossAcidSalt { slug: "khco3", formula: "KHCO3", cation: "K", anion: "CO3", anion_charge: 2, en: "Potassium bicarbonate", ro: "Bicarbonat de potasiu", own_norm: "K2CO3" },
        CrossAcidSalt { slug: "nahso3", formula: "NaHSO3", cation: "Na", anion: "SO3", anion_charge: 2, en: "Sodium bisulfite", ro: "Bisulfit de sodiu", own_norm: "Na2SO3" },
        CrossAcidSalt { slug: "khso3", formula: "KHSO3", cation: "K", anion: "SO3", anion_charge: 2, en: "Potassium bisulfite", ro: "Bisulfit de potasiu", own_norm: "K2SO3" },
    ];

    let cross_bases: &[&HydroxideSpec] = &[
        &HYDROXIDES[0], // LiOH
        &HYDROXIDES[1], // NaOH
        &HYDROXIDES[2], // KOH
        &HYDROXIDES[6], // Ca(OH)2
        &HYDROXIDES[7], // Sr(OH)2
        &HYDROXIDES[8], // Ba(OH)2
    ];

    for asalt in CROSS_ACID_SALTS {
        for base in cross_bases {
            if base.cation == asalt.cation {
                continue;
            }
            let other_norm = ionic_formula(base.cation, base.charge, asalt.anion, asalt.anion_charge);
            let other_ph = salt_phase(base.cation, asalt.anion);
            let (obs_en, obs_ro) = if other_ph == "s" {
                (
                    format!(
                        "Neutralization of {} by {} yields {}(aq) and precipitates white {other_norm}(s).",
                        asalt.formula, base.formula, asalt.own_norm
                    ),
                    format!(
                        "Neutralizarea {} cu {} produce {}(aq) și precipitatul alb de {other_norm}(s).",
                        asalt.formula, base.formula, asalt.own_norm
                    ),
                )
            } else {
                (
                    format!(
                        "Exothermic neutralization of {} by {} yields clear aqueous {} and {other_norm}.",
                        asalt.formula, base.formula, asalt.own_norm
                    ),
                    format!(
                        "Neutralizarea exotermă a {} cu {} produce soluție limpede de {} și {other_norm}.",
                        asalt.formula, base.formula, asalt.own_norm
                    ),
                )
            };
            e.push(
                format!("gen_ab_asx_{}_{}", asalt.slug, base.slug),
                format!("{} + {}", asalt.en, base.en),
                format!("{} + {}", asalt.ro, base.ro),
                vec![
                    (asalt.formula.to_owned(), "aq"),
                    (base.formula.to_owned(), base.phase),
                ],
                vec![
                    (asalt.own_norm.to_owned(), "aq"),
                    (other_norm, other_ph),
                    ("H2O".to_owned(), "l"),
                ],
                false,
                "Room temperature, aqueous".to_owned(),
                "Temperatura camerei, apos".to_owned(),
                None,
                obs_en,
                obs_ro,
            );
        }
    }

    // 6c. Stepwise partial neutralizations of polyprotic acids -> acidic salts + H2O(l).
    struct StepwiseAcid {
        slug: &'static str,
        acid_f: &'static str,
        acid_en: &'static str,
        acid_ro: &'static str,
        step_label_en: &'static str,
        step_label_ro: &'static str,
        anion: &'static str,
        anion_charge: u8,
        en_suffix: &'static str,
        ro_prefix: &'static str,
        allow_divalent: bool,
    }

    const STEPWISE_ACIDS: &[StepwiseAcid] = &[
        StepwiseAcid { slug: "h2so4_bi", acid_f: "H2SO4", acid_en: "Sulfuric acid", acid_ro: "Acid sulfuric", step_label_en: "to bisulfate", step_label_ro: "la bisulfat", anion: "HSO4", anion_charge: 1, en_suffix: "bisulfate", ro_prefix: "bisulfat de", allow_divalent: false },
        StepwiseAcid { slug: "h3po4_1", acid_f: "H3PO4", acid_en: "Phosphoric acid", acid_ro: "Acid fosforic", step_label_en: "to dihydrogen phosphate", step_label_ro: "la dihidrogenofosfat", anion: "H2PO4", anion_charge: 1, en_suffix: "dihydrogen phosphate", ro_prefix: "dihidrogenofosfat de", allow_divalent: true },
        StepwiseAcid { slug: "h3po4_2", acid_f: "H3PO4", acid_en: "Phosphoric acid", acid_ro: "Acid fosforic", step_label_en: "to hydrogen phosphate", step_label_ro: "la hidrogenofosfat", anion: "HPO4", anion_charge: 2, en_suffix: "hydrogen phosphate", ro_prefix: "hidrogenofosfat de", allow_divalent: true },
        StepwiseAcid { slug: "h2c2o4_1", acid_f: "H2C2O4", acid_en: "Oxalic acid", acid_ro: "Acid oxalic", step_label_en: "to bioxalate", step_label_ro: "la bioxalat", anion: "HC2O4", anion_charge: 1, en_suffix: "hydrogen oxalate", ro_prefix: "hidrogenooxalat de", allow_divalent: false },
        StepwiseAcid { slug: "c4h6o6_1", acid_f: "C4H6O6", acid_en: "Tartaric acid", acid_ro: "Acid tartric", step_label_en: "to bitartrate", step_label_ro: "la bitartrat", anion: "HC4H4O6", anion_charge: 1, en_suffix: "bitartrate", ro_prefix: "bitartrat de", allow_divalent: false },
        StepwiseAcid { slug: "c6h8o7_1", acid_f: "C6H8O7", acid_en: "Citric acid", acid_ro: "Acid citric", step_label_en: "to dihydrogen citrate", step_label_ro: "la dihidrogenocitrat", anion: "H2C6H5O7", anion_charge: 1, en_suffix: "dihydrogen citrate", ro_prefix: "dihidrogenocitrat de", allow_divalent: false },
        StepwiseAcid { slug: "c6h8o7_2", acid_f: "C6H8O7", acid_en: "Citric acid", acid_ro: "Acid citric", step_label_en: "to hydrogen citrate", step_label_ro: "la hidrogenocitrat", anion: "HC6H5O7", anion_charge: 2, en_suffix: "hydrogen citrate", ro_prefix: "hidrogenocitrat de", allow_divalent: false },
        StepwiseAcid { slug: "h2so3_1", acid_f: "H2SO3", acid_en: "Sulfurous acid", acid_ro: "Acid sulfuros", step_label_en: "to bisulfite", step_label_ro: "la bisulfit", anion: "HSO3", anion_charge: 1, en_suffix: "bisulfite", ro_prefix: "bisulfit de", allow_divalent: true },
        StepwiseAcid { slug: "h2so3_2", acid_f: "H2SO3", acid_en: "Sulfurous acid", acid_ro: "Acid sulfuros", step_label_en: "complete", step_label_ro: "completă", anion: "SO3", anion_charge: 2, en_suffix: "sulfite", ro_prefix: "sulfit de", allow_divalent: true },
        StepwiseAcid { slug: "h3po3_1", acid_f: "H3PO3", acid_en: "Phosphorous acid", acid_ro: "Acid fosforos", step_label_en: "to dihydrogen phosphite", step_label_ro: "la dihidrogenofosfit", anion: "H2PO3", anion_charge: 1, en_suffix: "dihydrogen phosphite", ro_prefix: "dihidrogenofosfit de", allow_divalent: false },
        StepwiseAcid { slug: "h3po3_2", acid_f: "H3PO3", acid_en: "Phosphorous acid", acid_ro: "Acid fosforos", step_label_en: "complete diprotic", step_label_ro: "diprotică completă", anion: "HPO3", anion_charge: 2, en_suffix: "hydrogen phosphite", ro_prefix: "hidrogenofosfit de", allow_divalent: true },
        StepwiseAcid { slug: "h3po2_1", acid_f: "H3PO2", acid_en: "Hypophosphorous acid", acid_ro: "Acid hipofosforos", step_label_en: "monoprotic", step_label_ro: "monoprotică", anion: "H2PO2", anion_charge: 1, en_suffix: "hypophosphite", ro_prefix: "hipofosfit de", allow_divalent: true },
        StepwiseAcid { slug: "hno2_1", acid_f: "HNO2", acid_en: "Nitrous acid", acid_ro: "Acid azotos", step_label_en: "neutralization", step_label_ro: "neutralizare", anion: "NO2", anion_charge: 1, en_suffix: "nitrite", ro_prefix: "azotit de", allow_divalent: true },
        StepwiseAcid { slug: "hclo_1", acid_f: "HClO", acid_en: "Hypochlorous acid", acid_ro: "Acid hipocloros", step_label_en: "neutralization", step_label_ro: "neutralizare", anion: "ClO", anion_charge: 1, en_suffix: "hypochlorite", ro_prefix: "hipoclorit de", allow_divalent: true },
    ];

    let g12_bases: Vec<&HydroxideSpec> = HYDROXIDES.iter().filter(|b| b.group12).collect();
    for st in STEPWISE_ACIDS {
        for base in &g12_bases {
            if base.charge > 1 && !st.allow_divalent {
                continue;
            }
            if base.slug == "mgoh2" && matches!(st.slug, "hno2_1" | "hclo_1") {
                continue;
            }
            let prod = ionic_formula(base.cation, base.charge, st.anion, st.anion_charge);
            let prod_ph = match (st.anion, base.cation) {
                ("HPO4", "Mg" | "Ca" | "Sr" | "Ba") => "s",
                ("SO3" | "HPO3", "Mg" | "Ca" | "Sr" | "Ba") => "s",
                ("HC4H4O6", "K" | "Rb" | "Cs") => "s",
                _ => "aq",
            };
            let en_prod_name = format!("{} {}", base.en_cation, st.en_suffix);
            let ro_prod_name = format!("{} {}", st.ro_prefix, base.ro_cation);
            let (obs_en, obs_ro) = if prod_ph == "s" {
                (
                    format!(
                        "Controlled neutralization of {} with {} precipitates white {prod}(s) ({en_prod_name}).",
                        st.acid_f, base.formula
                    ),
                    format!(
                        "Neutralizarea controlată a {} cu {} formează precipitatul alb de {prod}(s) ({ro_prod_name}).",
                        st.acid_f, base.formula
                    ),
                )
            } else {
                (
                    format!(
                        "Stoichiometric neutralization of {} with {} yields clear {prod}(aq) ({en_prod_name}).",
                        st.acid_f, base.formula
                    ),
                    format!(
                        "Neutralizarea stoechiometrică a {} cu {} produce o soluție limpede de {prod}(aq) ({ro_prod_name}).",
                        st.acid_f, base.formula
                    ),
                )
            };

            e.push(
                format!("gen_ab_step_{}_{}", st.slug, base.slug),
                format!("{} + {} ({})", st.acid_en, base.en, st.step_label_en),
                format!("{} + {} ({})", st.acid_ro, base.ro, st.step_label_ro),
                vec![
                    (st.acid_f.to_owned(), "aq"),
                    (base.formula.to_owned(), base.phase),
                ],
                vec![(prod, prod_ph), ("H2O".to_owned(), "l")],
                false,
                "Room temperature, stoichiometric aqueous".to_owned(),
                "Temperatura camerei, apos stoechiometric".to_owned(),
                None,
                obs_en,
                obs_ro,
            );
        }
    }
}

pub fn generate() -> Vec<GenReaction> {
    let mut e = Emitter::new();
    emit_acids_x_hydroxides(&mut e);
    emit_acids_x_oxides(&mut e);
    emit_anhydrides_x_hydroxides(&mut e);
    emit_acids_x_amines(&mut e);
    emit_amphoteric(&mut e);
    emit_acidic_salts_and_stepwise(&mut e);
    e.out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acid_base_batch_valid() {
        let items = generate();
        crate::rxn_gen::assert_valid_batch("acid_base", &items, 1000);
        assert!(
            items.iter().all(|g| g.category == ReactionCategory::AcidBase),
            "all acid-base entries must use ReactionCategory::AcidBase"
        );
        assert!(
            items.iter().all(|g| g.id.starts_with("gen_ab_")),
            "all acid-base IDs must start with gen_ab_"
        );
        // Ensure no CO2 gas evolution reactions appear here.
        for g in &items {
            assert!(
                !g.products.iter().any(|(f, ph)| f == "CO2" && *ph == "g"),
                "unexpected CO2 gas evolution in acid-base generator: {}",
                g.id
            );
        }
        // Verify authentic Romanian diacritics (comma-below ș/ț, no Turkish cedilla ş/ţ).
        let has_ro_diacritics = items.iter().any(|g| {
            g.ro_name.contains('ă')
                || g.ro_conditions.contains('ș')
                || g.ro_observations.contains('ț')
                || g.ro_observations.contains('î')
                || g.ro_observations.contains('â')
        });
        assert!(has_ro_diacritics, "Romanian strings must include proper diacritics");
        for g in &items {
            for s in [&g.ro_name, &g.ro_conditions, &g.ro_observations] {
                assert!(
                    !s.contains('ş') && !s.contains('ţ') && !s.contains('Ş') && !s.contains('Ţ'),
                    "cedilla character found in Romanian text for '{}': {s}",
                    g.id
                );
            }
        }

        let curated_sigs: HashSet<_> = crate::reactions::REACTIONS
            .iter()
            .map(|r| crate::rxn_gen::eq_signature(r.reactants, r.products))
            .collect();
        let net_new = items
            .iter()
            .filter(|g| !curated_sigs.contains(&eq_signature_owned(&g.reactants, &g.products)))
            .count();
        let n_oh = items.iter().filter(|g| g.id.starts_with("gen_ab_oh_")).count();
        let n_ox = items.iter().filter(|g| g.id.starts_with("gen_ab_ox_")).count();
        let n_anh = items.iter().filter(|g| g.id.starts_with("gen_ab_anh_")).count();
        let n_am = items.iter().filter(|g| g.id.starts_with("gen_ab_am_")).count();
        let n_amp = items.iter().filter(|g| g.id.starts_with("gen_ab_amp_")).count();
        let n_as = items
            .iter()
            .filter(|g| {
                g.id.starts_with("gen_ab_as_")
                    || g.id.starts_with("gen_ab_asx_")
                    || g.id.starts_with("gen_ab_step_")
            })
            .count();
        eprintln!(
            "acid_base total={} (net_new_vs_curated={}) | oh={} ox={} anh={} am={} amp={} as_step={}",
            items.len(),
            net_new,
            n_oh,
            n_ox,
            n_anh,
            n_am,
            n_amp,
            n_as
        );
        assert!(
            net_new >= 1000,
            "expected >= 1000 net new reactions beyond curated REACTIONS, got {net_new}"
        );
    }
}
