//! Programmatic Single-Displacement reaction generator (850+ unique, chemically authentic presets).
//!
//! Covers five authentic single-displacement domains with full English and Romanian metadata:
//! 1. Active metals (strictly above H2) + non-oxidizing mineral & organic acids -> salt + H2(g)
//! 2. Metal + aqueous metal salt displacement obeying the electrochemical activity series
//! 3. Halogen displacement (F2 > Cl2 > Br2 > I2) across alkali, alkaline-earth, NH4+, HX, and metal halides
//! 4. Active metals + cold/warm water -> hydroxide + H2(g) and metals/metalloids + steam -> oxide + H2(g)
//! 5. Metallothermic (Ca, Mg, Al, Na, K), carbothermic (C), and hydrogen (H2) oxide & halide reductions

use std::collections::HashSet;

use crate::types::ReactionCategory;

use super::{eq_signature_owned, ionic_formula, GenReaction};

/// Accumulator that guarantees both unique IDs and unique canonical equation signatures.
struct Emitter {
    out: Vec<GenReaction>,
    seen_ids: HashSet<String>,
    seen_sigs: HashSet<(Vec<String>, Vec<String>)>,
}

impl Emitter {
    fn new(cap: usize) -> Self {
        Self {
            out: Vec::with_capacity(cap),
            seen_ids: HashSet::with_capacity(cap),
            seen_sigs: HashSet::with_capacity(cap),
        }
    }

    fn push(&mut self, rxn: GenReaction) {
        if rxn.id.is_empty() || self.seen_ids.contains(&rxn.id) {
            return;
        }
        let sig = eq_signature_owned(&rxn.reactants, &rxn.products);
        if !self.seen_sigs.insert(sig) {
            return;
        }
        self.seen_ids.insert(rxn.id.clone());
        self.out.push(rxn);
    }

    fn into_vec(self) -> Vec<GenReaction> {
        self.out
    }
}

/// Builds a salt formula matching ChimSim conventions:
/// carboxylates use `RCOOM` / `(RCOO)nM`, all other salts use [`ionic_formula`].
fn salt_formula(
    metal: &str,
    m_charge: u8,
    anion: &str,
    a_charge: u8,
    is_carboxylate: bool,
) -> String {
    if is_carboxylate && a_charge == 1 {
        if m_charge == 1 {
            format!("{anion}{metal}")
        } else {
            format!("({anion}){m_charge}{metal}")
        }
    } else {
        ionic_formula(metal, m_charge, anion, a_charge)
    }
}

/// Generates the full single-displacement batch (deduplicated by `eq_signature_owned`).
pub fn generate() -> Vec<GenReaction> {
    let mut em = Emitter::new(1400);
    gen_metal_acid(&mut em);
    gen_metal_salt(&mut em);
    gen_halogen_displace(&mut em);
    gen_water_steam(&mut em);
    gen_oxide_reductions(&mut em);
    gen_halide_reductions(&mut em);
    em.into_vec()
}

// ============================================================================
// 1. ACTIVE METALS + NON-OXIDIZING ACIDS -> METAL SALT + H2(g)
// ============================================================================

#[derive(Clone, Copy)]
enum AcidMetalKind {
    Alkali,
    AlkalineEarth,
    Aluminum,
    TitaniumHot,
    ActiveMedium,
    CrBlueInert,
    CrGreenWarm,
    SlowWarm,
}

struct AcidMetal {
    id: &'static str,
    symbol: &'static str,
    charge: u8,
    en_elem: &'static str,
    ro_elem: &'static str,
    en_ion: &'static str,
    ro_ion: &'static str,
    aq_color_en: &'static str,
    aq_color_ro: &'static str,
    kind: AcidMetalKind,
}

struct AcidSpec {
    id: &'static str,
    formula: &'static str,
    anion: &'static str,
    a_charge: u8,
    is_carboxylate: bool,
    en_acid: &'static str,
    ro_acid: &'static str,
    en_anion: &'static str,
    ro_anion: &'static str,
    strong: bool,
}

const ACID_METALS: &[AcidMetal] = &[
    AcidMetal { id: "li", symbol: "Li", charge: 1, en_elem: "Lithium", ro_elem: "Litiu", en_ion: "Lithium", ro_ion: "litiu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::Alkali },
    AcidMetal { id: "na", symbol: "Na", charge: 1, en_elem: "Sodium", ro_elem: "Sodiu", en_ion: "Sodium", ro_ion: "sodiu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::Alkali },
    AcidMetal { id: "k", symbol: "K", charge: 1, en_elem: "Potassium", ro_elem: "Potasiu", en_ion: "Potassium", ro_ion: "potasiu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::Alkali },
    AcidMetal { id: "rb", symbol: "Rb", charge: 1, en_elem: "Rubidium", ro_elem: "Rubidiu", en_ion: "Rubidium", ro_ion: "rubidiu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::Alkali },
    AcidMetal { id: "cs", symbol: "Cs", charge: 1, en_elem: "Cesium", ro_elem: "Cesiu", en_ion: "Cesium", ro_ion: "cesiu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::Alkali },
    AcidMetal { id: "be", symbol: "Be", charge: 2, en_elem: "Beryllium", ro_elem: "Beriliu", en_ion: "Beryllium", ro_ion: "beriliu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::ActiveMedium },
    AcidMetal { id: "mg", symbol: "Mg", charge: 2, en_elem: "Magnesium", ro_elem: "Magneziu", en_ion: "Magnesium", ro_ion: "magneziu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::AlkalineEarth },
    AcidMetal { id: "ca", symbol: "Ca", charge: 2, en_elem: "Calcium", ro_elem: "Calciu", en_ion: "Calcium", ro_ion: "calciu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::AlkalineEarth },
    AcidMetal { id: "sr", symbol: "Sr", charge: 2, en_elem: "Strontium", ro_elem: "Stronțiu", en_ion: "Strontium", ro_ion: "stronțiu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::AlkalineEarth },
    AcidMetal { id: "ba", symbol: "Ba", charge: 2, en_elem: "Barium", ro_elem: "Bariu", en_ion: "Barium", ro_ion: "bariu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::AlkalineEarth },
    AcidMetal { id: "al", symbol: "Al", charge: 3, en_elem: "Aluminum", ro_elem: "Aluminiu", en_ion: "Aluminum", ro_ion: "aluminiu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::Aluminum },
    AcidMetal { id: "ti", symbol: "Ti", charge: 3, en_elem: "Titanium", ro_elem: "Titan", en_ion: "Titanium(III)", ro_ion: "titan(III)", aq_color_en: "violet", aq_color_ro: "violetă", kind: AcidMetalKind::TitaniumHot },
    AcidMetal { id: "mn", symbol: "Mn", charge: 2, en_elem: "Manganese", ro_elem: "Mangan", en_ion: "Manganese(II)", ro_ion: "mangan(II)", aq_color_en: "very pale pink", aq_color_ro: "roz foarte pal", kind: AcidMetalKind::ActiveMedium },
    AcidMetal { id: "zn", symbol: "Zn", charge: 2, en_elem: "Zinc", ro_elem: "Zinc", en_ion: "Zinc", ro_ion: "zinc", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::ActiveMedium },
    AcidMetal { id: "cr2", symbol: "Cr", charge: 2, en_elem: "Chromium", ro_elem: "Crom", en_ion: "Chromium(II)", ro_ion: "crom(II)", aq_color_en: "sky-blue", aq_color_ro: "albastru-cer", kind: AcidMetalKind::CrBlueInert },
    AcidMetal { id: "cr3", symbol: "Cr", charge: 3, en_elem: "Chromium", ro_elem: "Crom", en_ion: "Chromium(III)", ro_ion: "crom(III)", aq_color_en: "green-violet", aq_color_ro: "verde-violet", kind: AcidMetalKind::CrGreenWarm },
    AcidMetal { id: "fe", symbol: "Fe", charge: 2, en_elem: "Iron", ro_elem: "Fier", en_ion: "Iron(II)", ro_ion: "fier(II)", aq_color_en: "pale green", aq_color_ro: "verde pal", kind: AcidMetalKind::ActiveMedium },
    AcidMetal { id: "cd", symbol: "Cd", charge: 2, en_elem: "Cadmium", ro_elem: "Cadmiu", en_ion: "Cadmium", ro_ion: "cadmiu", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::SlowWarm },
    AcidMetal { id: "co", symbol: "Co", charge: 2, en_elem: "Cobalt", ro_elem: "Cobalt", en_ion: "Cobalt(II)", ro_ion: "cobalt(II)", aq_color_en: "rose-pink", aq_color_ro: "roz-roșiatică", kind: AcidMetalKind::SlowWarm },
    AcidMetal { id: "ni", symbol: "Ni", charge: 2, en_elem: "Nickel", ro_elem: "Nichel", en_ion: "Nickel(II)", ro_ion: "nichel(II)", aq_color_en: "emerald-green", aq_color_ro: "verde-smarald", kind: AcidMetalKind::SlowWarm },
    AcidMetal { id: "sn", symbol: "Sn", charge: 2, en_elem: "Tin", ro_elem: "Staniu", en_ion: "Tin(II)", ro_ion: "staniu(II)", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::SlowWarm },
    AcidMetal { id: "pb", symbol: "Pb", charge: 2, en_elem: "Lead", ro_elem: "Plumb", en_ion: "Lead(II)", ro_ion: "plumb(II)", aq_color_en: "colorless", aq_color_ro: "incoloră", kind: AcidMetalKind::SlowWarm },
];

const NON_OX_ACIDS: &[AcidSpec] = &[
    AcidSpec { id: "hcl", formula: "HCl", anion: "Cl", a_charge: 1, is_carboxylate: false, en_acid: "Hydrochloric acid", ro_acid: "Acid clorhidric", en_anion: "chloride", ro_anion: "Clorură", strong: true },
    AcidSpec { id: "hbr", formula: "HBr", anion: "Br", a_charge: 1, is_carboxylate: false, en_acid: "Hydrobromic acid", ro_acid: "Acid bromhidric", en_anion: "bromide", ro_anion: "Bromură", strong: true },
    AcidSpec { id: "hi", formula: "HI", anion: "I", a_charge: 1, is_carboxylate: false, en_acid: "Hydroiodic acid", ro_acid: "Acid iodhidric", en_anion: "iodide", ro_anion: "Iodură", strong: true },
    AcidSpec { id: "h2so4", formula: "H2SO4", anion: "SO4", a_charge: 2, is_carboxylate: false, en_acid: "Dilute sulfuric acid", ro_acid: "Acid sulfuric diluat", en_anion: "sulfate", ro_anion: "Sulfat", strong: true },
    AcidSpec { id: "h3po4", formula: "H3PO4", anion: "PO4", a_charge: 3, is_carboxylate: false, en_acid: "Phosphoric acid", ro_acid: "Acid fosforic", en_anion: "phosphate", ro_anion: "Fosfat", strong: false },
    AcidSpec { id: "hclo4", formula: "HClO4", anion: "ClO4", a_charge: 1, is_carboxylate: false, en_acid: "Dilute perchloric acid", ro_acid: "Acid percloric diluat", en_anion: "perchlorate", ro_anion: "Perclorat", strong: true },
    AcidSpec { id: "hcooh", formula: "HCOOH", anion: "HCOO", a_charge: 1, is_carboxylate: true, en_acid: "Formic acid", ro_acid: "Acid formic", en_anion: "formate", ro_anion: "Formiat", strong: false },
    AcidSpec { id: "ch3cooh", formula: "CH3COOH", anion: "CH3COO", a_charge: 1, is_carboxylate: true, en_acid: "Acetic acid", ro_acid: "Acid acetic", en_anion: "acetate", ro_anion: "Acetat", strong: false },
    AcidSpec { id: "c2h5cooh", formula: "C2H5COOH", anion: "C2H5COO", a_charge: 1, is_carboxylate: true, en_acid: "Propionic acid", ro_acid: "Acid propionic", en_anion: "propionate", ro_anion: "Propionat", strong: false },
    AcidSpec { id: "h2c2o4", formula: "H2C2O4", anion: "C2O4", a_charge: 2, is_carboxylate: false, en_acid: "Oxalic acid", ro_acid: "Acid oxalic", en_anion: "oxalate", ro_anion: "Oxalat", strong: false },
    AcidSpec { id: "c6h8o7", formula: "C6H8O7", anion: "C6H5O7", a_charge: 3, is_carboxylate: false, en_acid: "Citric acid", ro_acid: "Acid citric", en_anion: "citrate", ro_anion: "Citrat", strong: false },
    AcidSpec { id: "c3h6o3", formula: "C3H6O3", anion: "C3H5O3", a_charge: 1, is_carboxylate: false, en_acid: "Lactic acid", ro_acid: "Acid lactic", en_anion: "lactate", ro_anion: "Lactat", strong: false },
    AcidSpec { id: "cf3cooh", formula: "CF3COOH", anion: "CF3COO", a_charge: 1, is_carboxylate: true, en_acid: "Trifluoroacetic acid", ro_acid: "Acid trifluoroacetic", en_anion: "trifluoroacetate", ro_anion: "Trifluoroacetat", strong: true },
    AcidSpec { id: "ch3so3h", formula: "CH3SO3H", anion: "CH3SO3", a_charge: 1, is_carboxylate: false, en_acid: "Methanesulfonic acid", ro_acid: "Acid metansulfonic", en_anion: "methanesulfonate", ro_anion: "Metansulfonat", strong: true },
];

fn skip_metal_acid(metal_id: &str, acid_id: &str) -> bool {
    match metal_id {
        "be" => matches!(acid_id, "h3po4" | "c2h5cooh"),
        // Ca, Sr, Ba passivate rapidly under insoluble sulfate/phosphate/oxalate/citrate layers.
        "ca" | "sr" | "ba" => matches!(acid_id, "h2so4" | "h3po4" | "h2c2o4" | "c6h8o7"),
        // Al is passivated by dilute acetic/propionic acids and insoluble phosphate/oxalate/citrate films.
        "al" => matches!(acid_id, "h3po4" | "ch3cooh" | "c2h5cooh" | "h2c2o4" | "c6h8o7"),
        // Ti requires hot strong or strongly complexing non-oxidizing acids to breach TiO2.
        "ti" => !matches!(
            acid_id,
            "hcl" | "hbr" | "hi" | "h2so4" | "hclo4" | "ch3so3h" | "h2c2o4" | "hcooh"
        ),
        // Oxygen-free Cr(II) generation works cleanly in non-precipitating mineral/carboxylic acids.
        "cr2" => !matches!(
            acid_id,
            "hcl" | "hbr" | "hi" | "h2so4" | "hclo4" | "ch3so3h" | "hcooh" | "ch3cooh" | "cf3cooh"
        ),
        "cr3" => acid_id == "h3po4",
        "cd" | "co" => matches!(acid_id, "h3po4" | "h2c2o4" | "c6h8o7"),
        "ni" => matches!(acid_id, "h3po4" | "h2c2o4" | "c6h8o7" | "c2h5cooh"),
        "sn" => matches!(acid_id, "h3po4" | "h2c2o4" | "c2h5cooh" | "c6h8o7"),
        // Pb is famously passivated by insoluble PbCl2, PbBr2, PbI2, PbSO4, Pb3(PO4)2, PbC2O4, citrate.
        "pb" => matches!(
            acid_id,
            "hcl" | "hbr" | "hi" | "h2so4" | "h3po4" | "h2c2o4" | "c6h8o7"
        ),
        _ => false,
    }
}

fn acid_salt_phase(metal_id: &str, acid_id: &str) -> &'static str {
    match (metal_id, acid_id) {
        ("li", "h3po4") => "s",
        ("k" | "rb" | "cs", "hclo4") => "s",
        ("mg", "h3po4" | "h2c2o4") => "s",
        ("ti", "h2c2o4") => "s",
        ("mn" | "zn" | "fe", "h3po4" | "h2c2o4" | "c6h8o7") => "s",
        _ => "aq",
    }
}

fn gen_metal_acid(em: &mut Emitter) {
    for m in ACID_METALS {
        for a in NON_OX_ACIDS {
            if skip_metal_acid(m.id, a.id) {
                continue;
            }
            let salt = salt_formula(m.symbol, m.charge, a.anion, a.a_charge, a.is_carboxylate);
            let salt_ph = acid_salt_phase(m.id, a.id);

            let (name, ro_name) = match m.id {
                "cr2" => (
                    format!("{} + {} (to Cr(II))", m.en_elem, a.en_acid),
                    format!("{} + {} (la Cr(II))", m.ro_elem, a.ro_acid),
                ),
                "cr3" => (
                    format!("{} + {} (to Cr(III))", m.en_elem, a.en_acid),
                    format!("{} + {} (la Cr(III))", m.ro_elem, a.ro_acid),
                ),
                _ => (
                    format!("{} + {}", m.en_elem, a.en_acid),
                    format!("{} + {}", m.ro_elem, a.ro_acid),
                ),
            };

            let (conditions, ro_conditions) = match (m.kind, a.strong) {
                (AcidMetalKind::Alkali, _) => (
                    "Room temperature, dilute acid (violent/hazardous)".to_owned(),
                    "Temperatura camerei, acid diluat (reacție violentă/periculoasă)".to_owned(),
                ),
                (AcidMetalKind::AlkalineEarth, true) => (
                    "Room temperature, dilute acid".to_owned(),
                    "Temperatura camerei, acid diluat".to_owned(),
                ),
                (AcidMetalKind::AlkalineEarth, false) => (
                    "Room temperature to warm, aqueous acid".to_owned(),
                    "Temperatura camerei până la cald, acid apos".to_owned(),
                ),
                (AcidMetalKind::Aluminum, true) => (
                    "Room temperature to warm (brief induction across Al2O3 film)".to_owned(),
                    "Temperatura camerei până la cald (scurtă inducție peste pelicula de Al2O3)"
                        .to_owned(),
                ),
                (AcidMetalKind::Aluminum, false) => (
                    "Warm aqueous acid (breaks passive Al2O3 layer)".to_owned(),
                    "Acid apos cald (străpunge stratul pasiv de Al2O3)".to_owned(),
                ),
                (AcidMetalKind::TitaniumHot, _) => (
                    "Hot concentrated acid (80-100 C, breaches passive TiO2 film)".to_owned(),
                    "Acid concentrat fierbinte (80-100 °C, înlătură pelicula pasivă de TiO2)"
                        .to_owned(),
                ),
                (AcidMetalKind::CrBlueInert, _) => (
                    "Warm dilute acid under inert N2/Ar atmosphere (oxygen-free)".to_owned(),
                    "Acid diluat cald în atmosferă inertă de N2/Ar (fără oxigen)".to_owned(),
                ),
                (AcidMetalKind::CrGreenWarm, _) => (
                    "Warm aqueous acid (air-exposed)".to_owned(),
                    "Acid apos cald (în contact cu aerul)".to_owned(),
                ),
                (AcidMetalKind::ActiveMedium, true) => (
                    "Room temperature, dilute acid".to_owned(),
                    "Temperatura camerei, acid diluat".to_owned(),
                ),
                (AcidMetalKind::ActiveMedium, false) => (
                    "Warm aqueous acid".to_owned(),
                    "Acid apos cald".to_owned(),
                ),
                (AcidMetalKind::SlowWarm, true) => (
                    "Warm dilute acid".to_owned(),
                    "Acid diluat cald".to_owned(),
                ),
                (AcidMetalKind::SlowWarm, false) => (
                    "Warm to hot aqueous acid, slow".to_owned(),
                    "Acid apos cald spre fierbinte, reacție lentă".to_owned(),
                ),
            };

            let salt_en_name = format!("{} {}", m.en_ion, a.en_anion);
            let salt_ro_name = format!("{} de {}", a.ro_anion.to_ascii_lowercase(), m.ro_ion);

            let (observations, ro_observations) = if salt_ph == "s" {
                match m.kind {
                    AcidMetalKind::Alkali => (
                        format!(
                            "Violent exothermic H2 effervescence; sparingly soluble {salt} ({salt_en_name}) crystallizes as a white solid."
                        ),
                        format!(
                            "Efervescență exotermă violentă de H2; cristalizează {salt_ro_name} greu solubil ({salt}) sub formă de solid alb."
                        ),
                    ),
                    _ => (
                        format!(
                            "Steady H2 bubbles evolve as {metal} reacts, precipitating sparingly soluble {salt} ({salt_en_name}).",
                            metal = m.en_elem.to_ascii_lowercase()
                        ),
                        format!(
                            "Se degajă bule constante de H2 pe măsură ce reacționează {metal}, precipitând {salt_ro_name} ({salt}) greu solubil.",
                            metal = m.ro_elem.to_ascii_lowercase()
                        ),
                    ),
                }
            } else {
                match m.kind {
                    AcidMetalKind::Alkali => (
                        format!(
                            "Violent, strongly exothermic H2 release with ignition risk, leaving a {col} {salt}(aq) solution.",
                            col = m.aq_color_en
                        ),
                        format!(
                            "Degajare violentă și puternic exotermă de H2 cu risc de aprindere, rezultând o soluție {col} de {salt}(aq).",
                            col = m.aq_color_ro
                        ),
                    ),
                    AcidMetalKind::AlkalineEarth => (
                        format!(
                            "Brisk exothermic bubbling of H2 gas dissolves {metal} into a {col} {salt}(aq) solution.",
                            metal = m.en_elem.to_ascii_lowercase(),
                            col = m.aq_color_en
                        ),
                        format!(
                            "Barbotare exotermă vioaie de H2 gazos dizolvă {metal} într-o soluție {col} de {salt}(aq).",
                            metal = m.ro_elem.to_ascii_lowercase(),
                            col = m.aq_color_ro
                        ),
                    ),
                    AcidMetalKind::Aluminum => (
                        format!(
                            "After brief induction, vigorous warm H2 evolution dissolves aluminum into clear {salt}(aq)."
                        ),
                        format!(
                            "După o scurtă inducție, degajarea viguroasă și caldă de H2 dizolvă aluminiul în {salt}(aq) limpede."
                        ),
                    ),
                    AcidMetalKind::TitaniumHot => (
                        format!(
                            "Hot acid breaches the passive film, evolving H2 bubbles and forming a {col} {salt}(aq) solution.",
                            col = m.aq_color_en
                        ),
                        format!(
                            "Acidul fierbinte străpunge stratul pasiv, degajând bule de H2 și formând o soluție {col} de {salt}(aq).",
                            col = m.aq_color_ro
                        ),
                    ),
                    AcidMetalKind::CrBlueInert => (
                        format!(
                            "Steady H2 stream dissolves chromium to an air-sensitive {col} {salt}(aq) solution.",
                            col = m.aq_color_en
                        ),
                        format!(
                            "Flux constant de H2 dizolvă cromul într-o soluție {col} de {salt}(aq), sensibilă la aer.",
                            col = m.aq_color_ro
                        ),
                    ),
                    AcidMetalKind::CrGreenWarm => (
                        format!(
                            "Warm acid releases H2 gas and dissolves chromium into a {col} {salt}(aq) solution.",
                            col = m.aq_color_en
                        ),
                        format!(
                            "Acidul cald eliberează H2 gazos și dizolvă cromul într-o soluție {col} de {salt}(aq).",
                            col = m.aq_color_ro
                        ),
                    ),
                    AcidMetalKind::ActiveMedium => (
                        format!(
                            "Steady stream of H2 gas evolves as {metal} dissolves to give a {col} {salt}(aq) solution.",
                            metal = m.en_elem.to_ascii_lowercase(),
                            col = m.aq_color_en
                        ),
                        format!(
                            "Flux constant de H2 gazos se degajă pe măsură ce {metal} se dizolvă formând o soluție {col} de {salt}(aq).",
                            metal = m.ro_elem.to_ascii_lowercase(),
                            col = m.aq_color_ro
                        ),
                    ),
                    AcidMetalKind::SlowWarm => (
                        format!(
                            "Slow, gentle H2 bubbling dissolves {metal} upon warming, forming a {col} {salt}(aq) solution.",
                            metal = m.en_elem.to_ascii_lowercase(),
                            col = m.aq_color_en
                        ),
                        format!(
                            "Barbotare lentă și blândă de H2 dizolvă {metal} la încălzire, formând o soluție {col} de {salt}(aq).",
                            metal = m.ro_elem.to_ascii_lowercase(),
                            col = m.aq_color_ro
                        ),
                    ),
                }
            };

            em.push(GenReaction {
                id: format!("gen_sd_acid_{}_{}", m.id, a.id),
                name,
                ro_name,
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    (m.symbol.to_owned(), "s"),
                    (a.formula.to_owned(), "aq"),
                ],
                products: vec![(salt, salt_ph), ("H2".to_owned(), "g")],
                reversible: false,
                conditions,
                ro_conditions,
                dh_kj_mol: None,
                observations,
                ro_observations,
            });
        }
    }
}

// ============================================================================
// 2. METAL + AQUEOUS METAL SALT DISPLACEMENT
//    Mg > Al > Mn > Zn > Cr > Fe > Cd > Co > Ni > Sn > Pb > Cu > Hg > Ag > Pt > Au
// ============================================================================

struct SeriesMetal {
    id: &'static str,
    symbol: &'static str,
    charge: u8,
    elem_phase: &'static str,
    en_elem: &'static str,
    ro_elem: &'static str,
    en_ion: &'static str,
    ro_ion: &'static str,
    aq_color_en: &'static str,
    aq_color_ro: &'static str,
    deposit_en: &'static str,
    deposit_ro: &'static str,
    deposit_ro_plural: bool,
}

struct DonorAnion {
    id: &'static str,
    formula: &'static str,
    charge: u8,
    is_carboxylate: bool,
    en_name: &'static str,
    ro_name: &'static str,
}

const SERIES_METALS: &[SeriesMetal] = &[
    SeriesMetal { id: "mg", symbol: "Mg", charge: 2, elem_phase: "s", en_elem: "Magnesium", ro_elem: "Magneziu", en_ion: "Magnesium", ro_ion: "magneziu", aq_color_en: "colorless", aq_color_ro: "incoloră", deposit_en: "gray metallic magnesium", deposit_ro: "magneziu metalic cenușiu", deposit_ro_plural: false },
    SeriesMetal { id: "al", symbol: "Al", charge: 3, elem_phase: "s", en_elem: "Aluminum", ro_elem: "Aluminiu", en_ion: "Aluminum", ro_ion: "aluminiu", aq_color_en: "colorless", aq_color_ro: "incoloră", deposit_en: "dull gray metallic aluminum", deposit_ro: "aluminiu metalic cenușiu mat", deposit_ro_plural: false },
    SeriesMetal { id: "mn", symbol: "Mn", charge: 2, elem_phase: "s", en_elem: "Manganese", ro_elem: "Mangan", en_ion: "Manganese(II)", ro_ion: "mangan(II)", aq_color_en: "very pale pink", aq_color_ro: "roz foarte pal", deposit_en: "fine gray metallic manganese", deposit_ro: "mangan metalic fin cenușiu", deposit_ro_plural: false },
    SeriesMetal { id: "zn", symbol: "Zn", charge: 2, elem_phase: "s", en_elem: "Zinc", ro_elem: "Zinc", en_ion: "Zinc", ro_ion: "zinc", aq_color_en: "colorless", aq_color_ro: "incoloră", deposit_en: "spongy dull-gray metallic zinc", deposit_ro: "zinc metalic spongios cenușiu mat", deposit_ro_plural: false },
    SeriesMetal { id: "cr", symbol: "Cr", charge: 3, elem_phase: "s", en_elem: "Chromium", ro_elem: "Crom", en_ion: "Chromium(III)", ro_ion: "crom(III)", aq_color_en: "green-violet", aq_color_ro: "verde-violet", deposit_en: "dull gray metallic chromium", deposit_ro: "crom metalic cenușiu mat", deposit_ro_plural: false },
    SeriesMetal { id: "fe", symbol: "Fe", charge: 2, elem_phase: "s", en_elem: "Iron", ro_elem: "Fier", en_ion: "Iron(II)", ro_ion: "fier(II)", aq_color_en: "pale green", aq_color_ro: "verde pal", deposit_en: "fine dark-gray metallic iron", deposit_ro: "fier metalic fin cenușiu-închis", deposit_ro_plural: false },
    SeriesMetal { id: "cd", symbol: "Cd", charge: 2, elem_phase: "s", en_elem: "Cadmium", ro_elem: "Cadmiu", en_ion: "Cadmium", ro_ion: "cadmiu", aq_color_en: "colorless", aq_color_ro: "incoloră", deposit_en: "spongy silvery-gray cadmium", deposit_ro: "cadmiu spongios cenușiu-argintiu", deposit_ro_plural: false },
    SeriesMetal { id: "co", symbol: "Co", charge: 2, elem_phase: "s", en_elem: "Cobalt", ro_elem: "Cobalt", en_ion: "Cobalt(II)", ro_ion: "cobalt(II)", aq_color_en: "rose-pink", aq_color_ro: "roz-roșiatică", deposit_en: "fine dark-gray metallic cobalt", deposit_ro: "cobalt metalic fin cenușiu-închis", deposit_ro_plural: false },
    SeriesMetal { id: "ni", symbol: "Ni", charge: 2, elem_phase: "s", en_elem: "Nickel", ro_elem: "Nichel", en_ion: "Nickel(II)", ro_ion: "nichel(II)", aq_color_en: "emerald-green", aq_color_ro: "verde-smarald", deposit_en: "fine gray metallic nickel", deposit_ro: "nichel metalic fin cenușiu", deposit_ro_plural: false },
    SeriesMetal { id: "sn", symbol: "Sn", charge: 2, elem_phase: "s", en_elem: "Tin", ro_elem: "Staniu", en_ion: "Tin(II)", ro_ion: "staniu(II)", aq_color_en: "colorless", aq_color_ro: "incoloră", deposit_en: "bright silvery-gray tin needles", deposit_ro: "ace cenușiu-argintii de staniu metalic", deposit_ro_plural: true },
    SeriesMetal { id: "pb", symbol: "Pb", charge: 2, elem_phase: "s", en_elem: "Lead", ro_elem: "Plumb", en_ion: "Lead(II)", ro_ion: "plumb(II)", aq_color_en: "colorless", aq_color_ro: "incoloră", deposit_en: "fern-like gray metallic lead dendrites", deposit_ro: "dendrite cenușii de plumb metalic", deposit_ro_plural: true },
    SeriesMetal { id: "cu", symbol: "Cu", charge: 2, elem_phase: "s", en_elem: "Copper", ro_elem: "Cupru", en_ion: "Copper(II)", ro_ion: "cupru(II)", aq_color_en: "blue", aq_color_ro: "albastră", deposit_en: "reddish-brown metallic copper", deposit_ro: "cupru metalic roșu-brun", deposit_ro_plural: false },
    SeriesMetal { id: "hg", symbol: "Hg", charge: 2, elem_phase: "l", en_elem: "Mercury", ro_elem: "Mercur", en_ion: "Mercury(II)", ro_ion: "mercur(II)", aq_color_en: "colorless", aq_color_ro: "incoloră", deposit_en: "silvery liquid mercury droplets", deposit_ro: "picături argintii de mercur lichid", deposit_ro_plural: true },
    SeriesMetal { id: "ag", symbol: "Ag", charge: 1, elem_phase: "s", en_elem: "Silver", ro_elem: "Argint", en_ion: "Silver", ro_ion: "argint", aq_color_en: "colorless", aq_color_ro: "incoloră", deposit_en: "glittering silvery crystals of Ag", deposit_ro: "cristale argintii strălucitoare de Ag", deposit_ro_plural: true },
    SeriesMetal { id: "pt", symbol: "Pt", charge: 4, elem_phase: "s", en_elem: "Platinum", ro_elem: "Platină", en_ion: "Platinum(IV)", ro_ion: "platină(IV)", aq_color_en: "orange-brown", aq_color_ro: "portocaliu-brună", deposit_en: "fine black metallic platinum (platinum black)", deposit_ro: "platină metalică fină neagră (negru de platină)", deposit_ro_plural: false },
    SeriesMetal { id: "au", symbol: "Au", charge: 3, elem_phase: "s", en_elem: "Gold", ro_elem: "Aur", en_ion: "Gold(III)", ro_ion: "aur(III)", aq_color_en: "yellow-orange", aq_color_ro: "galben-portocalie", deposit_en: "fine dark-brown to golden metallic gold", deposit_ro: "aur metalic fin brun-auriu", deposit_ro_plural: false },
];

const DONOR_ANIONS: &[DonorAnion] = &[
    DonorAnion { id: "no3", formula: "NO3", charge: 1, is_carboxylate: false, en_name: "nitrate", ro_name: "Azotat" },
    DonorAnion { id: "cl", formula: "Cl", charge: 1, is_carboxylate: false, en_name: "chloride", ro_name: "Clorură" },
    DonorAnion { id: "so4", formula: "SO4", charge: 2, is_carboxylate: false, en_name: "sulfate", ro_name: "Sulfat" },
    DonorAnion { id: "br", formula: "Br", charge: 1, is_carboxylate: false, en_name: "bromide", ro_name: "Bromură" },
    DonorAnion { id: "oac", formula: "CH3COO", charge: 1, is_carboxylate: true, en_name: "acetate", ro_name: "Acetat" },
    DonorAnion { id: "clo4", formula: "ClO4", charge: 1, is_carboxylate: false, en_name: "perchlorate", ro_name: "Perclorat" },
];

/// Filters out insoluble salts and hydrolytically/redox-unstable aqueous donor/product salts.
fn metal_allows_donor_anion(metal_id: &str, anion_id: &str) -> bool {
    match metal_id {
        "al" => anion_id != "oac",
        "sn" => matches!(anion_id, "cl" | "so4" | "br" | "clo4"),
        "pb" => matches!(anion_id, "no3" | "oac" | "clo4"),
        "hg" => matches!(anion_id, "no3" | "cl" | "oac" | "clo4"),
        "ag" => matches!(anion_id, "no3" | "clo4"),
        "pt" => anion_id == "cl",
        "au" => matches!(anion_id, "cl" | "br"),
        _ => true,
    }
}

fn gen_metal_salt(em: &mut Emitter) {
    for (i, m1) in SERIES_METALS.iter().enumerate() {
        // Noble Pt and Au do not act as displacing metals M1 in this series.
        if matches!(m1.id, "pt" | "au") {
            continue;
        }
        for (j, m2) in SERIES_METALS.iter().enumerate() {
            if i >= j {
                continue;
            }
            // E°(Hg2+/Hg) = +0.85 V > E°(Ag+/Ag) = +0.80 V, so Hg does not displace Ag+ to Hg2+.
            if m1.id == "hg" && m2.id == "ag" {
                continue;
            }
            for an in DONOR_ANIONS {
                if !metal_allows_donor_anion(m1.id, an.id) || !metal_allows_donor_anion(m2.id, an.id) {
                    continue;
                }
                let donor_salt = salt_formula(m2.symbol, m2.charge, an.formula, an.charge, an.is_carboxylate);
                let prod_salt = salt_formula(m1.symbol, m1.charge, an.formula, an.charge, an.is_carboxylate);

                let (conditions, ro_conditions) = if m1.id == "al" && !matches!(an.id, "cl" | "br") {
                    (
                        "Warm aqueous, trace Cl- activator (breaks Al2O3 film)".to_owned(),
                        "Apos cald, urme de activator Cl- (înlătură pelicula de Al2O3)".to_owned(),
                    )
                } else if m1.id == "cr" {
                    (
                        "Warm aqueous, freshly activated Cr surface".to_owned(),
                        "Apos cald, suprafață de Cr proaspăt activată".to_owned(),
                    )
                } else if m1.id == "sn" || m2.id == "sn" || m2.id == "hg" {
                    (
                        "Room temperature, mildly acidified aqueous solution".to_owned(),
                        "Temperatura camerei, soluție apoasă slab acidulată".to_owned(),
                    )
                } else if j - i >= 5 {
                    (
                        "Room temperature, aqueous (exothermic)".to_owned(),
                        "Temperatura camerei, apos (exotermă)".to_owned(),
                    )
                } else if j - i == 1 {
                    (
                        "Room temperature to warm, aqueous (slow)".to_owned(),
                        "Temperatura camerei până la cald, apos (lentă)".to_owned(),
                    )
                } else {
                    (
                        "Room temperature, aqueous".to_owned(),
                        "Temperatura camerei, apos".to_owned(),
                    )
                };

                let donor_color_en = if m2.id == "cu" && matches!(an.id, "cl" | "br") {
                    "blue-green"
                } else if m2.id == "au" && an.id == "br" {
                    "dark red"
                } else {
                    m2.aq_color_en
                };
                let donor_color_ro = if m2.id == "cu" && matches!(an.id, "cl" | "br") {
                    "albastru-verzuie"
                } else if m2.id == "au" && an.id == "br" {
                    "roșu-închisă"
                } else {
                    m2.aq_color_ro
                };

                let observations = if donor_color_en == m1.aq_color_en {
                    format!(
                        "{dep} plates onto {m1l} as {m1l} dissolves to form {col} {prod_salt}(aq).",
                        dep = cap_first(m2.deposit_en),
                        m1l = m1.en_elem.to_ascii_lowercase(),
                        col = m1.aq_color_en,
                    )
                } else {
                    format!(
                        "{dep} deposits on {m1l} while the {dcol} {donor_salt}(aq) shifts to {pcol} {prod_salt}(aq).",
                        dep = cap_first(m2.deposit_en),
                        m1l = m1.en_elem.to_ascii_lowercase(),
                        dcol = donor_color_en,
                        pcol = m1.aq_color_en,
                    )
                };

                let ro_verb = if m2.deposit_ro_plural { "Se depun" } else { "Se depune" };
                let ro_observations = if donor_color_ro == m1.aq_color_ro {
                    format!(
                        "{ro_verb} {dep} pe {m1l}, iar {m1l} se dizolvă formând o soluție {col} de {prod_salt}(aq).",
                        dep = m2.deposit_ro,
                        m1l = m1.ro_elem.to_ascii_lowercase(),
                        col = m1.aq_color_ro,
                    )
                } else {
                    format!(
                        "{ro_verb} {dep} pe {m1l}, în timp ce soluția {dcol} de {donor_salt}(aq) trece în soluție {pcol} de {prod_salt}(aq).",
                        dep = m2.deposit_ro,
                        m1l = m1.ro_elem.to_ascii_lowercase(),
                        dcol = donor_color_ro,
                        pcol = m1.aq_color_ro,
                    )
                };

                em.push(GenReaction {
                    id: format!("gen_sd_metal_{}_{}_{}", m1.id, m2.id, an.id),
                    name: format!("{} + {} {}", m1.en_elem, m2.en_ion, an.en_name),
                    ro_name: format!("{} + {} de {}", m1.ro_elem, an.ro_name, m2.ro_ion),
                    category: ReactionCategory::SingleDisplacement,
                    reactants: vec![
                        (m1.symbol.to_owned(), m1.elem_phase),
                        (donor_salt, "aq"),
                    ],
                    products: vec![
                        (prod_salt, "aq"),
                        (m2.symbol.to_owned(), m2.elem_phase),
                    ],
                    reversible: false,
                    conditions,
                    ro_conditions,
                    dh_kj_mol: None,
                    observations,
                    ro_observations,
                });
            }
        }
    }
}

fn cap_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

// ============================================================================
// 3. HALOGEN DISPLACEMENT (F2 > Cl2 > Br2 > I2)
// ============================================================================

struct Halogen {
    id: &'static str,
    mol: &'static str,
    anion: &'static str,
    en_elem: &'static str,
    ro_elem: &'static str,
    ro_elem_art: &'static str,
    en_halide: &'static str,
    ro_halide: &'static str,
    anhy_phase: &'static str,
    color_en: &'static str,
    color_ro: &'static str,
}

const HALOGENS: &[Halogen] = &[
    Halogen { id: "f", mol: "F2", anion: "F", en_elem: "Fluorine", ro_elem: "Fluor", ro_elem_art: "Fluorul", en_halide: "fluoride", ro_halide: "Fluorură", anhy_phase: "g", color_en: "pale yellow F2 gas", color_ro: "gaz galben pal de F2" },
    Halogen { id: "cl", mol: "Cl2", anion: "Cl", en_elem: "Chlorine", ro_elem: "Clor", ro_elem_art: "Clorul", en_halide: "chloride", ro_halide: "Clorură", anhy_phase: "g", color_en: "pale yellow-green Cl2 gas", color_ro: "gaz galben-verzui de Cl2" },
    Halogen { id: "br", mol: "Br2", anion: "Br", en_elem: "Bromine", ro_elem: "Brom", ro_elem_art: "Bromul", en_halide: "bromide", ro_halide: "Bromură", anhy_phase: "l", color_en: "orange-brown Br2", color_ro: "Br2 portocaliu-brun" },
    Halogen { id: "i", mol: "I2", anion: "I", en_elem: "Iodine", ro_elem: "Iod", ro_elem_art: "Iodul", en_halide: "iodide", ro_halide: "Iodură", anhy_phase: "s", color_en: "brown/violet I2", color_ro: "I2 brun-violet" },
];

#[derive(Clone, Copy)]
enum HalideCationMode {
    /// F2 anhydrous (g+s -> s+g/s); Cl2/Br2 aqueous (aq+aq -> aq+aq).
    StandardAq,
    /// Only Cl2/Br2 aqueous (F2 would oxidize the cation).
    AqClBrOnly,
    /// All 6 pairs anhydrous solid-gas (e.g. hydrolyzing Be halides).
    AnhydrousAll,
}

struct HalideCation {
    id: &'static str,
    symbol: &'static str,
    charge: u8,
    en_ion: &'static str,
    ro_ion: &'static str,
    mode: HalideCationMode,
}

const HALIDE_CATIONS: &[HalideCation] = &[
    // Alkali metals
    HalideCation { id: "li", symbol: "Li", charge: 1, en_ion: "Lithium", ro_ion: "litiu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "na", symbol: "Na", charge: 1, en_ion: "Sodium", ro_ion: "sodiu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "k", symbol: "K", charge: 1, en_ion: "Potassium", ro_ion: "potasiu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "rb", symbol: "Rb", charge: 1, en_ion: "Rubidium", ro_ion: "rubidiu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "cs", symbol: "Cs", charge: 1, en_ion: "Cesium", ro_ion: "cesiu", mode: HalideCationMode::StandardAq },
    // Alkaline-earth metals
    HalideCation { id: "be", symbol: "Be", charge: 2, en_ion: "Beryllium", ro_ion: "beriliu", mode: HalideCationMode::AnhydrousAll },
    HalideCation { id: "mg", symbol: "Mg", charge: 2, en_ion: "Magnesium", ro_ion: "magneziu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "ca", symbol: "Ca", charge: 2, en_ion: "Calcium", ro_ion: "calciu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "sr", symbol: "Sr", charge: 2, en_ion: "Strontium", ro_ion: "stronțiu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "ba", symbol: "Ba", charge: 2, en_ion: "Barium", ro_ion: "bariu", mode: HalideCationMode::StandardAq },
    // Ammonium (Cl2/Br2 cold stoichiometric aqueous; F2 excluded)
    HalideCation { id: "nh4", symbol: "NH4", charge: 1, en_ion: "Ammonium", ro_ion: "amoniu", mode: HalideCationMode::AqClBrOnly },
    // Redox-inert transition, post-transition, and rare-earth cations
    HalideCation { id: "al", symbol: "Al", charge: 3, en_ion: "Aluminum", ro_ion: "aluminiu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "zn", symbol: "Zn", charge: 2, en_ion: "Zinc", ro_ion: "zinc", mode: HalideCationMode::StandardAq },
    HalideCation { id: "cd", symbol: "Cd", charge: 2, en_ion: "Cadmium", ro_ion: "cadmiu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "ni", symbol: "Ni", charge: 2, en_ion: "Nickel(II)", ro_ion: "nichel(II)", mode: HalideCationMode::StandardAq },
    HalideCation { id: "co", symbol: "Co", charge: 2, en_ion: "Cobalt(II)", ro_ion: "cobalt(II)", mode: HalideCationMode::AqClBrOnly },
    HalideCation { id: "mn", symbol: "Mn", charge: 2, en_ion: "Manganese(II)", ro_ion: "mangan(II)", mode: HalideCationMode::AqClBrOnly },
    HalideCation { id: "sc", symbol: "Sc", charge: 3, en_ion: "Scandium", ro_ion: "scandiu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "y", symbol: "Y", charge: 3, en_ion: "Yttrium", ro_ion: "ytriu", mode: HalideCationMode::StandardAq },
    HalideCation { id: "la", symbol: "La", charge: 3, en_ion: "Lanthanum", ro_ion: "lantan", mode: HalideCationMode::StandardAq },
    HalideCation { id: "ce", symbol: "Ce", charge: 3, en_ion: "Cerium(III)", ro_ion: "ceriu(III)", mode: HalideCationMode::AqClBrOnly },
    HalideCation { id: "nd", symbol: "Nd", charge: 3, en_ion: "Neodymium(III)", ro_ion: "neodim(III)", mode: HalideCationMode::StandardAq },
    HalideCation { id: "gd", symbol: "Gd", charge: 3, en_ion: "Gadolinium(III)", ro_ion: "gadoliniu(III)", mode: HalideCationMode::StandardAq },
    HalideCation { id: "ga", symbol: "Ga", charge: 3, en_ion: "Gallium(III)", ro_ion: "galiu(III)", mode: HalideCationMode::StandardAq },
    HalideCation { id: "in", symbol: "In", charge: 3, en_ion: "Indium(III)", ro_ion: "indiu(III)", mode: HalideCationMode::StandardAq },
];

struct CustomHalogenRxn {
    id: &'static str,
    x_idx: usize,
    y_idx: usize,
    x_ph: &'static str,
    y_ph: &'static str,
    reactant_halide: &'static str,
    reactant_ph: &'static str,
    product_halide: &'static str,
    product_ph: &'static str,
    en_sub: &'static str,
    ro_sub: &'static str,
    cond_en: &'static str,
    cond_ro: &'static str,
}

const CUSTOM_HALOGEN_RXNS: &[CustomHalogenRxn] = &[
    // Hydrogen halides
    CustomHalogenRxn { id: "f2_hcl", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "HCl", reactant_ph: "g", product_halide: "HF", product_ph: "g", en_sub: "Hydrogen chloride", ro_sub: "Clorură de hidrogen", cond_en: "Room temperature, anhydrous gas phase", cond_ro: "Temperatura camerei, fază gazoasă anhidră" },
    CustomHalogenRxn { id: "f2_hbr", x_idx: 0, y_idx: 2, x_ph: "g", y_ph: "g", reactant_halide: "HBr", reactant_ph: "g", product_halide: "HF", product_ph: "g", en_sub: "Hydrogen bromide", ro_sub: "Bromură de hidrogen", cond_en: "Room temperature, anhydrous gas phase", cond_ro: "Temperatura camerei, fază gazoasă anhidră" },
    CustomHalogenRxn { id: "f2_hi", x_idx: 0, y_idx: 3, x_ph: "g", y_ph: "s", reactant_halide: "HI", reactant_ph: "g", product_halide: "HF", product_ph: "g", en_sub: "Hydrogen iodide", ro_sub: "Iodură de hidrogen", cond_en: "Room temperature, stoichiometric anhydrous", cond_ro: "Temperatura camerei, stoichiometric anhidru" },
    CustomHalogenRxn { id: "cl2_hbr", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "aq", reactant_halide: "HBr", reactant_ph: "aq", product_halide: "HCl", product_ph: "aq", en_sub: "Hydrobromic acid", ro_sub: "Acid bromhidric", cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos" },
    CustomHalogenRxn { id: "cl2_hi", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "aq", reactant_halide: "HI", reactant_ph: "aq", product_halide: "HCl", product_ph: "aq", en_sub: "Hydroiodic acid", ro_sub: "Acid iodhidric", cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos" },
    CustomHalogenRxn { id: "br2_hi", x_idx: 2, y_idx: 3, x_ph: "aq", y_ph: "aq", reactant_halide: "HI", reactant_ph: "aq", product_halide: "HBr", product_ph: "aq", en_sub: "Hydroiodic acid", ro_sub: "Acid iodhidric", cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos" },
    // Cu(II), Fe(III), Cr(III) (strictly excluding unstable CuI2/FeI3 and Fe2+ oxidation)
    CustomHalogenRxn { id: "cl2_cubr2", x_idx: 1, y_idx: 2, x_ph: "aq", y_ph: "aq", reactant_halide: "CuBr2", reactant_ph: "aq", product_halide: "CuCl2", product_ph: "aq", en_sub: "Copper(II) bromide", ro_sub: "Bromură de cupru(II)", cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos" },
    CustomHalogenRxn { id: "f2_cucl2", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "CuCl2", reactant_ph: "s", product_halide: "CuF2", product_ph: "s", en_sub: "Copper(II) chloride", ro_sub: "Clorură de cupru(II)", cond_en: "200-300 C, anhydrous", cond_ro: "200-300 °C, anhidru" },
    CustomHalogenRxn { id: "f2_cubr2", x_idx: 0, y_idx: 2, x_ph: "g", y_ph: "g", reactant_halide: "CuBr2", reactant_ph: "s", product_halide: "CuF2", product_ph: "s", en_sub: "Copper(II) bromide", ro_sub: "Bromură de cupru(II)", cond_en: "150-250 C, anhydrous", cond_ro: "150-250 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_febr3", x_idx: 1, y_idx: 2, x_ph: "aq", y_ph: "aq", reactant_halide: "FeBr3", reactant_ph: "aq", product_halide: "FeCl3", product_ph: "aq", en_sub: "Iron(III) bromide", ro_sub: "Bromură de fier(III)", cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos" },
    CustomHalogenRxn { id: "f2_fecl3", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "FeCl3", reactant_ph: "s", product_halide: "FeF3", product_ph: "s", en_sub: "Iron(III) chloride", ro_sub: "Clorură de fier(III)", cond_en: "200-300 C, anhydrous", cond_ro: "200-300 °C, anhidru" },
    CustomHalogenRxn { id: "f2_febr3", x_idx: 0, y_idx: 2, x_ph: "g", y_ph: "g", reactant_halide: "FeBr3", reactant_ph: "s", product_halide: "FeF3", product_ph: "s", en_sub: "Iron(III) bromide", ro_sub: "Bromură de fier(III)", cond_en: "150-250 C, anhydrous", cond_ro: "150-250 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_crbr3", x_idx: 1, y_idx: 2, x_ph: "aq", y_ph: "aq", reactant_halide: "CrBr3", reactant_ph: "aq", product_halide: "CrCl3", product_ph: "aq", en_sub: "Chromium(III) bromide", ro_sub: "Bromură de crom(III)", cond_en: "Warm aqueous", cond_ro: "Apos cald" },
    // Hg(II), Ag(I), Pb(II), Bi(III)
    CustomHalogenRxn { id: "f2_hgcl2", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "HgCl2", reactant_ph: "s", product_halide: "HgF2", product_ph: "s", en_sub: "Mercury(II) chloride", ro_sub: "Clorură de mercur(II)", cond_en: "200-300 C, anhydrous", cond_ro: "200-300 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_hgbr2", x_idx: 1, y_idx: 2, x_ph: "aq", y_ph: "aq", reactant_halide: "HgBr2", reactant_ph: "s", product_halide: "HgCl2", product_ph: "aq", en_sub: "Mercury(II) bromide", ro_sub: "Bromură de mercur(II)", cond_en: "Warm aqueous suspension", cond_ro: "Suspensie apoasă caldă" },
    CustomHalogenRxn { id: "cl2_hgi2", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "s", reactant_halide: "HgI2", reactant_ph: "s", product_halide: "HgCl2", product_ph: "s", en_sub: "Mercury(II) iodide", ro_sub: "Iodură de mercur(II)", cond_en: "150-250 C, anhydrous", cond_ro: "150-250 °C, anhidru" },
    CustomHalogenRxn { id: "br2_hgi2", x_idx: 2, y_idx: 3, x_ph: "aq", y_ph: "s", reactant_halide: "HgI2", reactant_ph: "s", product_halide: "HgBr2", product_ph: "s", en_sub: "Mercury(II) iodide", ro_sub: "Iodură de mercur(II)", cond_en: "Warm aqueous suspension", cond_ro: "Suspensie apoasă caldă" },
    CustomHalogenRxn { id: "cl2_agbr", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "g", reactant_halide: "AgBr", reactant_ph: "s", product_halide: "AgCl", product_ph: "s", en_sub: "Silver bromide", ro_sub: "Bromură de argint", cond_en: "300-450 C, dry Cl2 stream", cond_ro: "300-450 °C, flux de Cl2 uscat" },
    CustomHalogenRxn { id: "cl2_agi", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "g", reactant_halide: "AgI", reactant_ph: "s", product_halide: "AgCl", product_ph: "s", en_sub: "Silver iodide", ro_sub: "Iodură de argint", cond_en: "300-450 C, dry Cl2 stream", cond_ro: "300-450 °C, flux de Cl2 uscat" },
    CustomHalogenRxn { id: "br2_agi", x_idx: 2, y_idx: 3, x_ph: "g", y_ph: "g", reactant_halide: "AgI", reactant_ph: "s", product_halide: "AgBr", product_ph: "s", en_sub: "Silver iodide", ro_sub: "Iodură de argint", cond_en: "300-450 C, dry Br2 vapor", cond_ro: "300-450 °C, vapori uscați de Br2" },
    CustomHalogenRxn { id: "cl2_pbbr2", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "g", reactant_halide: "PbBr2", reactant_ph: "s", product_halide: "PbCl2", product_ph: "s", en_sub: "Lead(II) bromide", ro_sub: "Bromură de plumb(II)", cond_en: "250-350 C, dry Cl2 stream", cond_ro: "250-350 °C, flux de Cl2 uscat" },
    CustomHalogenRxn { id: "cl2_pbi2", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "g", reactant_halide: "PbI2", reactant_ph: "s", product_halide: "PbCl2", product_ph: "s", en_sub: "Lead(II) iodide", ro_sub: "Iodură de plumb(II)", cond_en: "250-350 C, dry Cl2 stream", cond_ro: "250-350 °C, flux de Cl2 uscat" },
    CustomHalogenRxn { id: "br2_pbi2", x_idx: 2, y_idx: 3, x_ph: "g", y_ph: "g", reactant_halide: "PbI2", reactant_ph: "s", product_halide: "PbBr2", product_ph: "s", en_sub: "Lead(II) iodide", ro_sub: "Iodură de plumb(II)", cond_en: "250-350 C, dry Br2 vapor", cond_ro: "250-350 °C, vapori uscați de Br2" },
    CustomHalogenRxn { id: "cl2_bibr3", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "g", reactant_halide: "BiBr3", reactant_ph: "s", product_halide: "BiCl3", product_ph: "s", en_sub: "Bismuth(III) bromide", ro_sub: "Bromură de bismut(III)", cond_en: "200-300 C, anhydrous", cond_ro: "200-300 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_bii3", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "s", reactant_halide: "BiI3", reactant_ph: "s", product_halide: "BiCl3", product_ph: "s", en_sub: "Bismuth(III) iodide", ro_sub: "Iodură de bismut(III)", cond_en: "200-300 C, anhydrous", cond_ro: "200-300 °C, anhidru" },
    CustomHalogenRxn { id: "br2_bii3", x_idx: 2, y_idx: 3, x_ph: "g", y_ph: "s", reactant_halide: "BiI3", reactant_ph: "s", product_halide: "BiBr3", product_ph: "s", en_sub: "Bismuth(III) iodide", ro_sub: "Iodură de bismut(III)", cond_en: "200-300 C, anhydrous", cond_ro: "200-300 °C, anhidru" },
    // Tetravalent anhydrous halides: Ti(IV), Zr(IV), Sn(IV), Ge(IV), Si(IV)
    CustomHalogenRxn { id: "f2_ticl4", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "TiCl4", reactant_ph: "l", product_halide: "TiF4", product_ph: "s", en_sub: "Titanium(IV) chloride", ro_sub: "Tetraclorură de titan", cond_en: "100-200 C, anhydrous", cond_ro: "100-200 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_tibr4", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "l", reactant_halide: "TiBr4", reactant_ph: "s", product_halide: "TiCl4", product_ph: "l", en_sub: "Titanium(IV) bromide", ro_sub: "Tetrabromură de titan", cond_en: "100-180 C, anhydrous", cond_ro: "100-180 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_tii4", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "s", reactant_halide: "TiI4", reactant_ph: "s", product_halide: "TiCl4", product_ph: "l", en_sub: "Titanium(IV) iodide", ro_sub: "Tetraiodură de titan", cond_en: "100-180 C, anhydrous", cond_ro: "100-180 °C, anhidru" },
    CustomHalogenRxn { id: "br2_tii4", x_idx: 2, y_idx: 3, x_ph: "l", y_ph: "s", reactant_halide: "TiI4", reactant_ph: "s", product_halide: "TiBr4", product_ph: "s", en_sub: "Titanium(IV) iodide", ro_sub: "Tetraiodură de titan", cond_en: "100-160 C, anhydrous", cond_ro: "100-160 °C, anhidru" },
    CustomHalogenRxn { id: "f2_zrcl4", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "ZrCl4", reactant_ph: "s", product_halide: "ZrF4", product_ph: "s", en_sub: "Zirconium(IV) chloride", ro_sub: "Tetraclorură de zirconiu", cond_en: "200-350 C, anhydrous", cond_ro: "200-350 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_zrbr4", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "g", reactant_halide: "ZrBr4", reactant_ph: "s", product_halide: "ZrCl4", product_ph: "s", en_sub: "Zirconium(IV) bromide", ro_sub: "Tetrabromură de zirconiu", cond_en: "250-350 C, anhydrous", cond_ro: "250-350 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_zri4", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "g", reactant_halide: "ZrI4", reactant_ph: "s", product_halide: "ZrCl4", product_ph: "s", en_sub: "Zirconium(IV) iodide", ro_sub: "Tetraiodură de zirconiu", cond_en: "250-350 C, anhydrous", cond_ro: "250-350 °C, anhidru" },
    CustomHalogenRxn { id: "br2_zri4", x_idx: 2, y_idx: 3, x_ph: "g", y_ph: "g", reactant_halide: "ZrI4", reactant_ph: "s", product_halide: "ZrBr4", product_ph: "s", en_sub: "Zirconium(IV) iodide", ro_sub: "Tetraiodură de zirconiu", cond_en: "250-350 C, anhydrous", cond_ro: "250-350 °C, anhidru" },
    CustomHalogenRxn { id: "f2_sncl4", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "SnCl4", reactant_ph: "l", product_halide: "SnF4", product_ph: "s", en_sub: "Tin(IV) chloride", ro_sub: "Tetraclorură de staniu", cond_en: "Room temp to 100 C, anhydrous", cond_ro: "Temp. camerei la 100 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_snbr4", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "l", reactant_halide: "SnBr4", reactant_ph: "s", product_halide: "SnCl4", product_ph: "l", en_sub: "Tin(IV) bromide", ro_sub: "Tetrabromură de staniu", cond_en: "Room temp to 80 C, anhydrous", cond_ro: "Temp. camerei la 80 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_sni4", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "s", reactant_halide: "SnI4", reactant_ph: "s", product_halide: "SnCl4", product_ph: "l", en_sub: "Tin(IV) iodide", ro_sub: "Tetraiodură de staniu", cond_en: "Warm anhydrous", cond_ro: "Cald, anhidru" },
    CustomHalogenRxn { id: "br2_sni4", x_idx: 2, y_idx: 3, x_ph: "l", y_ph: "s", reactant_halide: "SnI4", reactant_ph: "s", product_halide: "SnBr4", product_ph: "s", en_sub: "Tin(IV) iodide", ro_sub: "Tetraiodură de staniu", cond_en: "Warm anhydrous", cond_ro: "Cald, anhidru" },
    CustomHalogenRxn { id: "f2_gecl4", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "GeCl4", reactant_ph: "l", product_halide: "GeF4", product_ph: "g", en_sub: "Germanium(IV) chloride", ro_sub: "Tetraclorură de germaniu", cond_en: "100-200 C, anhydrous", cond_ro: "100-200 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_gebr4", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "l", reactant_halide: "GeBr4", reactant_ph: "l", product_halide: "GeCl4", product_ph: "l", en_sub: "Germanium(IV) bromide", ro_sub: "Tetrabromură de germaniu", cond_en: "Warm anhydrous", cond_ro: "Cald, anhidru" },
    CustomHalogenRxn { id: "cl2_gei4", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "s", reactant_halide: "GeI4", reactant_ph: "s", product_halide: "GeCl4", product_ph: "l", en_sub: "Germanium(IV) iodide", ro_sub: "Tetraiodură de germaniu", cond_en: "100-200 C, anhydrous", cond_ro: "100-200 °C, anhidru" },
    CustomHalogenRxn { id: "br2_gei4", x_idx: 2, y_idx: 3, x_ph: "l", y_ph: "s", reactant_halide: "GeI4", reactant_ph: "s", product_halide: "GeBr4", product_ph: "l", en_sub: "Germanium(IV) iodide", ro_sub: "Tetraiodură de germaniu", cond_en: "100-180 C, anhydrous", cond_ro: "100-180 °C, anhidru" },
    CustomHalogenRxn { id: "f2_sicl4", x_idx: 0, y_idx: 1, x_ph: "g", y_ph: "g", reactant_halide: "SiCl4", reactant_ph: "l", product_halide: "SiF4", product_ph: "g", en_sub: "Silicon tetrachloride", ro_sub: "Tetraclorură de siliciu", cond_en: "Room temp to 100 C, anhydrous", cond_ro: "Temp. camerei la 100 °C, anhidru" },
    CustomHalogenRxn { id: "f2_sibr4", x_idx: 0, y_idx: 2, x_ph: "g", y_ph: "g", reactant_halide: "SiBr4", reactant_ph: "l", product_halide: "SiF4", product_ph: "g", en_sub: "Silicon tetrabromide", ro_sub: "Tetrabromură de siliciu", cond_en: "Room temp to 100 C, anhydrous", cond_ro: "Temp. camerei la 100 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_sibr4", x_idx: 1, y_idx: 2, x_ph: "g", y_ph: "l", reactant_halide: "SiBr4", reactant_ph: "l", product_halide: "SiCl4", product_ph: "l", en_sub: "Silicon tetrabromide", ro_sub: "Tetrabromură de siliciu", cond_en: "100-200 C, anhydrous", cond_ro: "100-200 °C, anhidru" },
    CustomHalogenRxn { id: "cl2_sii4", x_idx: 1, y_idx: 3, x_ph: "g", y_ph: "s", reactant_halide: "SiI4", reactant_ph: "s", product_halide: "SiCl4", product_ph: "l", en_sub: "Silicon tetraiodide", ro_sub: "Tetraiodură de siliciu", cond_en: "150-250 C, anhydrous", cond_ro: "150-250 °C, anhidru" },
    CustomHalogenRxn { id: "br2_sii4", x_idx: 2, y_idx: 3, x_ph: "l", y_ph: "s", reactant_halide: "SiI4", reactant_ph: "s", product_halide: "SiBr4", product_ph: "l", en_sub: "Silicon tetraiodide", ro_sub: "Tetraiodură de siliciu", cond_en: "150-250 C, anhydrous", cond_ro: "150-250 °C, anhidru" },
];

fn gen_halogen_displace(em: &mut Emitter) {
    for c in HALIDE_CATIONS {
        for (xi, x) in HALOGENS.iter().enumerate() {
            for (yi, y) in HALOGENS.iter().enumerate() {
                if xi >= yi {
                    continue;
                }
                if matches!(c.mode, HalideCationMode::AqClBrOnly) && xi == 0 {
                    continue;
                }
                let r_hal = ionic_formula(c.symbol, c.charge, y.anion, 1);
                let p_hal = ionic_formula(c.symbol, c.charge, x.anion, 1);

                let anhydrous = xi == 0 || matches!(c.mode, HalideCationMode::AnhydrousAll);
                let (x_ph, r_ph, p_ph, y_ph, conditions, ro_conditions) = if anhydrous {
                    let yp = if yi == 2 { "g" } else { y.anhy_phase };
                    let (ce, cr) = if xi == 0 && yi == 3 {
                        (
                            "Room temperature, stoichiometric anhydrous F2".to_owned(),
                            "Temperatura camerei, F2 anhidru în raport stoichiometric".to_owned(),
                        )
                    } else if xi == 0 {
                        (
                            "Room temperature, anhydrous".to_owned(),
                            "Temperatura camerei, anhidru".to_owned(),
                        )
                    } else {
                        (
                            "200-350 C, anhydrous gas-solid".to_owned(),
                            "200-350 °C, anhidru gaz-solid".to_owned(),
                        )
                    };
                    ("g", "s", "s", yp, ce, cr)
                } else if c.id == "nh4" && xi == 1 {
                    (
                        "aq",
                        "aq",
                        "aq",
                        "aq",
                        "Cold dilute aqueous, stoichiometric Cl2".to_owned(),
                        "Apos rece și diluat, Cl2 în raport stoichiometric".to_owned(),
                    )
                } else {
                    (
                        "aq",
                        "aq",
                        "aq",
                        "aq",
                        "Room temperature, aqueous".to_owned(),
                        "Temperatura camerei, apos".to_owned(),
                    )
                };

                let (observations, ro_observations) = if anhydrous {
                    (
                        format!(
                            "Exothermic halogen displacement liberates {} from solid {r_hal}, forming {p_hal}(s).",
                            y.color_en
                        ),
                        format!(
                            "Substituția exotermă a halogenului eliberează {} din {r_hal} solid, formând {p_hal}(s).",
                            y.color_ro
                        ),
                    )
                } else if yi == 2 {
                    (
                        format!(
                            "Aqueous {r_hal} turns warm yellow-orange as {} is displaced and {p_hal}(aq) forms.",
                            y.color_en
                        ),
                        format!(
                            "Soluția apoasă de {r_hal} devine galben-portocalie pe măsură ce este dezlocuit {} și se formează {p_hal}(aq).",
                            y.color_ro
                        ),
                    )
                } else {
                    (
                        format!(
                            "Aqueous {r_hal} darkens to amber-brown as {} is displaced (turns deep blue with starch), forming {p_hal}(aq).",
                            y.color_en
                        ),
                        format!(
                            "Soluția apoasă de {r_hal} se închide la brun-chihlimbar prin eliberarea de {} (albăstrește amidonul), formând {p_hal}(aq).",
                            y.color_ro
                        ),
                    )
                };

                em.push(GenReaction {
                    id: format!("gen_sd_hal_{}_{}_{}", x.id, c.id, y.id),
                    name: format!("{} + {} {}", x.en_elem, c.en_ion, y.en_halide),
                    ro_name: format!("{} + {} de {}", x.ro_elem, y.ro_halide, c.ro_ion),
                    category: ReactionCategory::SingleDisplacement,
                    reactants: vec![(x.mol.to_owned(), x_ph), (r_hal, r_ph)],
                    products: vec![(p_hal, p_ph), (y.mol.to_owned(), y_ph)],
                    reversible: false,
                    conditions,
                    ro_conditions,
                    dh_kj_mol: None,
                    observations,
                    ro_observations,
                });
            }
        }
    }

    for r in CUSTOM_HALOGEN_RXNS {
        let x = &HALOGENS[r.x_idx];
        let y = &HALOGENS[r.y_idx];
        em.push(GenReaction {
            id: format!("gen_sd_hal_{}", r.id),
            name: format!("{} + {}", x.en_elem, r.en_sub),
            ro_name: format!("{} + {}", x.ro_elem, r.ro_sub),
            category: ReactionCategory::SingleDisplacement,
            reactants: vec![
                (x.mol.to_owned(), r.x_ph),
                (r.reactant_halide.to_owned(), r.reactant_ph),
            ],
            products: vec![
                (r.product_halide.to_owned(), r.product_ph),
                (y.mol.to_owned(), r.y_ph),
            ],
            reversible: false,
            conditions: r.cond_en.to_owned(),
            ro_conditions: r.cond_ro.to_owned(),
            dh_kj_mol: None,
            observations: format!(
                "{} displaces {} from {}, yielding {}({}).",
                x.en_elem, y.color_en, r.reactant_halide, r.product_halide, r.product_ph
            ),
            ro_observations: format!(
                "{} dezlocuiește {} din {}, rezultând {}({}).",
                x.ro_elem_art, y.color_ro, r.reactant_halide, r.product_halide, r.product_ph
            ),
        });
    }
}

// ============================================================================
// 4. ACTIVE METALS + COLD/WARM WATER & STEAM -> HYDROXIDE/OXIDE + H2(g)
// ============================================================================

struct WaterRxn {
    id: &'static str,
    elem: &'static str,
    elem_ph: &'static str,
    h2o_ph: &'static str,
    prod: &'static str,
    prod_ph: &'static str,
    reversible: bool,
    en_name: &'static str,
    ro_name: &'static str,
    cond_en: &'static str,
    cond_ro: &'static str,
    dh: Option<f64>,
    obs_en: &'static str,
    obs_ro: &'static str,
}

const WATER_AND_STEAM_RXNS: &[WaterRxn] = &[
    // Cold & warm liquid water -> hydroxide + H2(g)
    WaterRxn { id: "water_li", elem: "Li", elem_ph: "s", h2o_ph: "l", prod: "LiOH", prod_ph: "aq", reversible: false, en_name: "Lithium + Cold water", ro_name: "Litiu + Apă rece", cond_en: "Room temperature, liquid water", cond_ro: "Temperatura camerei, apă lichidă", dh: Some(-445.0), obs_en: "Lithium floats and fizzes briskly with H2 gas, forming strongly alkaline LiOH(aq).", obs_ro: "Litiul plutește și sfârâie vioi cu degajare de H2, formând LiOH(aq) puternic alcalin." },
    WaterRxn { id: "water_na", elem: "Na", elem_ph: "s", h2o_ph: "l", prod: "NaOH", prod_ph: "aq", reversible: false, en_name: "Sodium + Cold water", ro_name: "Sodiu + Apă rece", cond_en: "Room temperature, violent", cond_ro: "Temperatura camerei, violentă", dh: Some(-368.6), obs_en: "Sodium melts into a silvery darting sphere; H2 evolves violently and may ignite yellow.", obs_ro: "Sodiul se topește într-o sferă argintie agilă; H2 se degajă violent și se poate aprinde galben." },
    WaterRxn { id: "water_k", elem: "K", elem_ph: "s", h2o_ph: "l", prod: "KOH", prod_ph: "aq", reversible: false, en_name: "Potassium + Cold water", ro_name: "Potasiu + Apă rece", cond_en: "Room temperature, very violent", cond_ro: "Temperatura camerei, foarte violentă", dh: Some(-393.1), obs_en: "Immediate self-ignition of evolved H2 with a lilac-violet flame; caustic KOH(aq) forms.", obs_ro: "Autoaprindere imediată a H2 degajat cu flacără liliachie-violetă; se formează KOH(aq) caustic." },
    WaterRxn { id: "water_rb", elem: "Rb", elem_ph: "s", h2o_ph: "l", prod: "RbOH", prod_ph: "aq", reversible: false, en_name: "Rubidium + Cold water", ro_name: "Rubidiu + Apă rece", cond_en: "Room temperature, explosive", cond_ro: "Temperatura camerei, explozivă", dh: None, obs_en: "Rubidium sinks and reacts explosively with red-violet sparks and rapid H2 ignition.", obs_ro: "Rubidiul se scufundă și reacționează exploziv cu scântei roșu-violete și aprinderea H2." },
    WaterRxn { id: "water_cs", elem: "Cs", elem_ph: "s", h2o_ph: "l", prod: "CsOH", prod_ph: "aq", reversible: false, en_name: "Cesium + Cold water", ro_name: "Cesiu + Apă rece", cond_en: "Room temperature, violently explosive", cond_ro: "Temperatura camerei, violent explozivă", dh: None, obs_en: "Instantaneous shockwave detonation upon water contact, yielding strongly caustic CsOH(aq).", obs_ro: "Detonație instantanee la contactul cu apa, formând CsOH(aq) extrem de caustic." },
    WaterRxn { id: "water_ca", elem: "Ca", elem_ph: "s", h2o_ph: "l", prod: "Ca(OH)2", prod_ph: "aq", reversible: false, en_name: "Calcium + Cold water", ro_name: "Calciu + Apă rece", cond_en: "Room temperature, liquid water", cond_ro: "Temperatura camerei, apă lichidă", dh: Some(-431.2), obs_en: "Calcium sinks and bobs on brisk H2 streams; water turns cloudy with sparingly soluble Ca(OH)2.", obs_ro: "Calciul se scufundă și oscilează pe bule vioaie de H2; apa devine ușor tulbure de Ca(OH)2." },
    WaterRxn { id: "water_sr", elem: "Sr", elem_ph: "s", h2o_ph: "l", prod: "Sr(OH)2", prod_ph: "aq", reversible: false, en_name: "Strontium + Cold water", ro_name: "Stronțiu + Apă rece", cond_en: "Room temperature, vigorous", cond_ro: "Temperatura camerei, viguroasă", dh: None, obs_en: "Strontium sinks and evolves H2 rapidly, leaving a warm alkaline Sr(OH)2(aq) solution.", obs_ro: "Stronțiul se scufundă și degajă rapid H2, lăsând o soluție caldă și alcalină de Sr(OH)2(aq)." },
    WaterRxn { id: "water_ba", elem: "Ba", elem_ph: "s", h2o_ph: "l", prod: "Ba(OH)2", prod_ph: "aq", reversible: false, en_name: "Barium + Cold water", ro_name: "Bariu + Apă rece", cond_en: "Room temperature, very vigorous", cond_ro: "Temperatura camerei, foarte viguroasă", dh: None, obs_en: "Vigorous exothermic H2 effervescence dissolves barium into clear alkaline Ba(OH)2(aq).", obs_ro: "Efervescență exotermă viguroasă de H2 dizolvă bariul în soluție alcalină limpede de Ba(OH)2(aq)." },
    WaterRxn { id: "water_ra", elem: "Ra", elem_ph: "s", h2o_ph: "l", prod: "Ra(OH)2", prod_ph: "aq", reversible: false, en_name: "Radium + Cold water", ro_name: "Radiu + Apă rece", cond_en: "Room temperature, radioactive hazard", cond_ro: "Temperatura camerei, pericol radioactiv", dh: None, obs_en: "Reacts even more vigorously than barium with brisk H2 release and alkaline Ra(OH)2(aq).", obs_ro: "Reacționează chiar mai viguros decât bariul cu degajare rapidă de H2 și Ra(OH)2(aq) alcalin." },
    WaterRxn { id: "water_mg_hot", elem: "Mg", elem_ph: "s", h2o_ph: "l", prod: "Mg(OH)2", prod_ph: "s", reversible: false, en_name: "Magnesium + Hot water", ro_name: "Magneziu + Apă fierbinte", cond_en: "Boiling liquid water (80-100 C)", cond_ro: "Apă lichidă la fierbere (80-100 °C)", dh: None, obs_en: "Fine H2 bubbles stream from cleaned Mg ribbon while a white Mg(OH)2(s) film coats the surface.", obs_ro: "Bule fine de H2 se degajă de pe panglica curată de Mg, iar pe suprafață apare o peliculă albă de Mg(OH)2(s)." },
    WaterRxn { id: "water_al_act", elem: "Al", elem_ph: "s", h2o_ph: "l", prod: "Al(OH)3", prod_ph: "s", reversible: false, en_name: "Activated aluminum + Warm water", ro_name: "Aluminiu activat + Apă caldă", cond_en: "Warm water, Hg/Ga-activated Al (oxide film removed)", cond_ro: "Apă caldă, Al activat cu Hg/Ga (fără strat de oxid)", dh: None, obs_en: "Rapid H2 bubbling erupts from depassivated aluminum, leaving fluffy white Al(OH)3(s).", obs_ro: "Barbotare rapidă de H2 din aluminiul depasivat, formând precipitat alb pufos de Al(OH)3(s)." },
    WaterRxn { id: "water_mn_hot", elem: "Mn", elem_ph: "s", h2o_ph: "l", prod: "Mn(OH)2", prod_ph: "s", reversible: false, en_name: "Manganese + Boiling water", ro_name: "Mangan + Apă la fierbere", cond_en: "Boiling water, finely divided Mn, slow", cond_ro: "Apă la fierbere, Mn fin divizat, lentă", dh: None, obs_en: "Slow steady evolution of H2 bubbles yields off-white Mn(OH)2(s) that darkens in air.", obs_ro: "Degajare lentă și constantă de bule de H2 ce produce Mn(OH)2(s) alb-gălbui, sensibil la aer." },
    WaterRxn { id: "water_la", elem: "La", elem_ph: "s", h2o_ph: "l", prod: "La(OH)3", prod_ph: "s", reversible: false, en_name: "Lanthanum + Warm water", ro_name: "Lantan + Apă caldă", cond_en: "Cold to warm liquid water", cond_ro: "Apă lichidă rece până la caldă", dh: None, obs_en: "Steady H2 effervescence converts silvery lanthanum into a white gelatinous La(OH)3(s) suspension.", obs_ro: "Efervescența constantă de H2 transformă lantanul argintiu într-o suspensie albă gelatinoasă de La(OH)3(s)." },
    WaterRxn { id: "water_ce", elem: "Ce", elem_ph: "s", h2o_ph: "l", prod: "Ce(OH)3", prod_ph: "s", reversible: false, en_name: "Cerium + Warm water", ro_name: "Ceriu + Apă caldă", cond_en: "Warm liquid water", cond_ro: "Apă lichidă caldă", dh: None, obs_en: "Cerium reacts steadily with hot water releasing H2 and white Ce(OH)3(s).", obs_ro: "Ceriul reacționează constant cu apa caldă degajând H2 și precipitat alb de Ce(OH)3(s)." },
    WaterRxn { id: "water_pr", elem: "Pr", elem_ph: "s", h2o_ph: "l", prod: "Pr(OH)3", prod_ph: "s", reversible: false, en_name: "Praseodymium + Warm water", ro_name: "Praseodim + Apă caldă", cond_en: "Warm liquid water", cond_ro: "Apă lichidă caldă", dh: None, obs_en: "Brisk H2 bubbles form a pale green Pr(OH)3(s) precipitate.", obs_ro: "Bule vioaie de H2 formează un precipitat verde pal de Pr(OH)3(s)." },
    WaterRxn { id: "water_nd", elem: "Nd", elem_ph: "s", h2o_ph: "l", prod: "Nd(OH)3", prod_ph: "s", reversible: false, en_name: "Neodymium + Warm water", ro_name: "Neodim + Apă caldă", cond_en: "Warm liquid water", cond_ro: "Apă lichidă caldă", dh: None, obs_en: "Neodymium bubbles steadily in hot water releasing H2 and pale violet-pink Nd(OH)3(s).", obs_ro: "Neodimul barbotează constant în apă caldă degajând H2 și Nd(OH)3(s) roz-violet pal." },
    WaterRxn { id: "water_sm", elem: "Sm", elem_ph: "s", h2o_ph: "l", prod: "Sm(OH)3", prod_ph: "s", reversible: false, en_name: "Samarium + Warm water", ro_name: "Samariu + Apă caldă", cond_en: "Warm liquid water", cond_ro: "Apă lichidă caldă", dh: None, obs_en: "Steady H2 evolution produces pale yellow Sm(OH)3(s) precipitate.", obs_ro: "Degajarea constantă de H2 produce un precipitat galben pal de Sm(OH)3(s)." },
    WaterRxn { id: "water_gd", elem: "Gd", elem_ph: "s", h2o_ph: "l", prod: "Gd(OH)3", prod_ph: "s", reversible: false, en_name: "Gadolinium + Warm water", ro_name: "Gadoliniu + Apă caldă", cond_en: "Warm liquid water", cond_ro: "Apă lichidă caldă", dh: None, obs_en: "Slow steady H2 bubbling coats gadolinium with white Gd(OH)3(s).", obs_ro: "Barbotarea lentă și constantă de H2 acoperă gadoliniul cu Gd(OH)3(s) alb." },
    WaterRxn { id: "water_y", elem: "Y", elem_ph: "s", h2o_ph: "l", prod: "Y(OH)3", prod_ph: "s", reversible: false, en_name: "Yttrium + Hot water", ro_name: "Ytriu + Apă fierbinte", cond_en: "Hot liquid water (70-100 C)", cond_ro: "Apă lichidă fierbinte (70-100 °C)", dh: None, obs_en: "Hot water oxidizes yttrium turnings with H2 evolution and white gelatinous Y(OH)3(s).", obs_ro: "Apa fierbinte oxidează șpanul de ytriu cu degajare de H2 și Y(OH)3(s) alb gelatinos." },

    // High-temperature steam -> oxide + H2(g)
    WaterRxn { id: "steam_mg", elem: "Mg", elem_ph: "s", h2o_ph: "g", prod: "MgO", prod_ph: "s", reversible: false, en_name: "Magnesium + Steam", ro_name: "Magneziu + Vapori de apă", cond_en: "Red heat (>400 C), steam flow", cond_ro: "Incandescență la roșu (>400 °C), flux de abur", dh: Some(-359.8), obs_en: "Heated Mg ribbon burns blindingly white in steam, yielding white MgO ash and flammable H2(g).", obs_ro: "Panglica de Mg încălzită arde alb strălucitor în abur, formând cenușă albă de MgO și H2(g) inflamabil." },
    WaterRxn { id: "steam_be", elem: "Be", elem_ph: "s", h2o_ph: "g", prod: "BeO", prod_ph: "s", reversible: false, en_name: "Beryllium + Steam", ro_name: "Beriliu + Vapori de apă", cond_en: "High-temperature steam (>700 C)", cond_ro: "Vapori de apă la temperatură înaltă (>700 °C)", dh: None, obs_en: "Heated beryllium reacts with steam forming refractory white BeO(s) and H2(g).", obs_ro: "Beriliul încălzit reacționează cu aburul formând BeO(s) alb refractar și H2(g)." },
    WaterRxn { id: "steam_al", elem: "Al", elem_ph: "s", h2o_ph: "g", prod: "Al2O3", prod_ph: "s", reversible: false, en_name: "Aluminum + Steam", ro_name: "Aluminiu + Vapori de apă", cond_en: "High-temperature steam (>600 C), Al powder", cond_ro: "Vapori de apă la temperatură înaltă (>600 °C), pulbere de Al", dh: None, obs_en: "Exothermic steam oxidation converts powdered aluminum into white alumina (Al2O3) and H2(g).", obs_ro: "Oxidarea exotermă cu abur transformă pulberea de aluminiu în alumină albă (Al2O3) și H2(g)." },
    WaterRxn { id: "steam_zn", elem: "Zn", elem_ph: "s", h2o_ph: "g", prod: "ZnO", prod_ph: "s", reversible: false, en_name: "Zinc + Steam", ro_name: "Zinc + Vapori de apă", cond_en: "Red heat (500-800 C), steam", cond_ro: "Incandescență la roșu (500-800 °C), abur", dh: None, obs_en: "Hot zinc yields H2(g) and ZnO powder that glows yellow while hot and turns white on cooling.", obs_ro: "Zincul fierbinte produce H2(g) și pulbere de ZnO galbenă la cald, care devine albă la răcire." },
    WaterRxn { id: "steam_fe_fe3o4", elem: "Fe", elem_ph: "s", h2o_ph: "g", prod: "Fe3O4", prod_ph: "s", reversible: true, en_name: "Iron + Steam (to magnetite Fe3O4)", ro_name: "Fier + Vapori de apă (la magnetită Fe3O4)", cond_en: "Red heat (500-570 C), steam flow", cond_ro: "Incandescență la roșu (500-570 °C), flux de abur", dh: None, obs_en: "Red-hot iron filings turn black magnetic Fe3O4 while releasing steady H2(g).", obs_ro: "Pilitura de fier încinsă la roșu devine magnetită neagră Fe3O4 cu degajare constantă de H2(g)." },
    WaterRxn { id: "steam_fe_feo", elem: "Fe", elem_ph: "s", h2o_ph: "g", prod: "FeO", prod_ph: "s", reversible: true, en_name: "Iron + Steam (high-T to wüstite FeO)", ro_name: "Fier + Vapori de apă (temp. înaltă, la wüstit FeO)", cond_en: "High temperature (>600 C), steam equilibrium", cond_ro: "Temperatură înaltă (>600 °C), echilibru cu abur", dh: None, obs_en: "Above 570 C iron equilibrates with steam to form black wüstite (FeO) and H2(g).", obs_ro: "Peste 570 °C fierul intră în echilibru cu aburul formând wüstit negru (FeO) și H2(g)." },
    WaterRxn { id: "steam_mn", elem: "Mn", elem_ph: "s", h2o_ph: "g", prod: "MnO", prod_ph: "s", reversible: false, en_name: "Manganese + Steam", ro_name: "Mangan + Vapori de apă", cond_en: "Red heat (500-800 C), steam", cond_ro: "Incandescență la roșu (500-800 °C), abur", dh: None, obs_en: "Heated manganese oxidizes in steam to olive-green MnO(s) with steady H2(g) output.", obs_ro: "Manganul încălzit se oxidează în abur la MnO(s) verde-măsliniu cu degajare constantă de H2(g)." },
    WaterRxn { id: "steam_cr", elem: "Cr", elem_ph: "s", h2o_ph: "g", prod: "Cr2O3", prod_ph: "s", reversible: false, en_name: "Chromium + Steam", ro_name: "Crom + Vapori de apă", cond_en: "High-temperature steam (>800 C)", cond_ro: "Vapori de apă la temperatură înaltă (>800 °C)", dh: None, obs_en: "Red-hot chromium forms a refractory dark-green Cr2O3(s) scale and evolves H2(g).", obs_ro: "Cromul încins formează un strat refractar verde-închis de Cr2O3(s) și degajă H2(g)." },
    WaterRxn { id: "steam_ti", elem: "Ti", elem_ph: "s", h2o_ph: "g", prod: "TiO2", prod_ph: "s", reversible: false, en_name: "Titanium + Steam", ro_name: "Titan + Vapori de apă", cond_en: "High-temperature steam (>700 C)", cond_ro: "Vapori de apă la temperatură înaltă (>700 °C)", dh: None, obs_en: "Hot titanium oxidizes rapidly in steam to white TiO2(s) while generating H2(g).", obs_ro: "Titanul fierbinte se oxidează rapid în abur la TiO2(s) alb cu generare de H2(g)." },
    WaterRxn { id: "steam_zr", elem: "Zr", elem_ph: "s", h2o_ph: "g", prod: "ZrO2", prod_ph: "s", reversible: false, en_name: "Zirconium + Steam (Zircaloy oxidation)", ro_name: "Zirconiu + Vapori de apă (oxidarea Zircaloy)", cond_en: "High-temperature steam (>900 C, strongly exothermic)", cond_ro: "Vapori de apă la temperatură înaltă (>900 °C, puternic exotermă)", dh: None, obs_en: "Strongly exothermic steam oxidation converts Zr into white zirconia (ZrO2) with rapid H2(g) release.", obs_ro: "Oxidarea puternic exotermă cu abur transformă Zr în zirconie albă (ZrO2) cu degajare rapidă de H2(g)." },
    WaterRxn { id: "steam_hf", elem: "Hf", elem_ph: "s", h2o_ph: "g", prod: "HfO2", prod_ph: "s", reversible: false, en_name: "Hafnium + Steam", ro_name: "Hafniu + Vapori de apă", cond_en: "High-temperature steam (>900 C)", cond_ro: "Vapori de apă la temperatură înaltă (>900 °C)", dh: None, obs_en: "Hot hafnium reacts with steam to form dense white HfO2(s) and H2(g).", obs_ro: "Hafniul fierbinte reacționează cu aburul formând HfO2(s) alb dens și H2(g)." },
    WaterRxn { id: "steam_si", elem: "Si", elem_ph: "s", h2o_ph: "g", prod: "SiO2", prod_ph: "s", reversible: false, en_name: "Silicon + Steam (wet thermal oxidation)", ro_name: "Siliciu + Vapori de apă (oxidare termică umedă)", cond_en: "800-1100 C, steam furnace", cond_ro: "800-1100 °C, cuptor cu abur", dh: None, obs_en: "Grows a glassy SiO2 insulating film on silicon wafers while releasing H2(g).", obs_ro: "Formează o peliculă sticloasă izolatoare de SiO2 pe plachetele de siliciu cu eliberare de H2(g)." },
    WaterRxn { id: "steam_c", elem: "C", elem_ph: "s", h2o_ph: "g", prod: "CO", prod_ph: "g", reversible: true, en_name: "Carbon + Steam (water-gas reaction)", ro_name: "Carbon + Vapori de apă (reacția gazului de apă)", cond_en: "900-1100 C, incandescent coke", cond_ro: "900-1100 °C, cocs incandescent", dh: Some(131.3), obs_en: "Strongly endothermic gasification of glowing coke yields combustible syngas (CO + H2).", obs_ro: "Gazeificarea puternic endotermă a cocsului incandescent produce gaz de sinteză combustibil (CO + H2)." },
    WaterRxn { id: "steam_b", elem: "B", elem_ph: "s", h2o_ph: "g", prod: "B2O3", prod_ph: "s", reversible: false, en_name: "Boron + Steam", ro_name: "Bor + Vapori de apă", cond_en: "Red heat (>700 C), steam", cond_ro: "Incandescență la roșu (>700 °C), abur", dh: None, obs_en: "Incandescent boron reacts with steam to form glassy B2O3 and H2(g).", obs_ro: "Borul incandescent reacționează cu aburul formând B2O3 sticlos și H2(g)." },
    WaterRxn { id: "steam_co", elem: "Co", elem_ph: "s", h2o_ph: "g", prod: "CoO", prod_ph: "s", reversible: true, en_name: "Cobalt + Steam", ro_name: "Cobalt + Vapori de apă", cond_en: "High temperature (>800 C), steam", cond_ro: "Temperatură înaltă (>800 °C), abur", dh: None, obs_en: "Red-hot cobalt partially oxidizes in steam to olive-gray CoO(s) and H2(g).", obs_ro: "Cobaltul încins se oxidează parțial în abur la CoO(s) gri-măsliniu și H2(g)." },
    WaterRxn { id: "steam_ni", elem: "Ni", elem_ph: "s", h2o_ph: "g", prod: "NiO", prod_ph: "s", reversible: true, en_name: "Nickel + Steam", ro_name: "Nichel + Vapori de apă", cond_en: "White heat (>900 C), steam", cond_ro: "Incandescență albă (>900 °C), abur", dh: None, obs_en: "At white heat nickel slowly equilibrates with steam to form green-gray NiO(s) and H2(g).", obs_ro: "La temperaturi foarte înalte nichelul intră lent în echilibru cu aburul formând NiO(s) gri-verzui și H2(g)." },
    WaterRxn { id: "steam_sn", elem: "Sn", elem_ph: "s", h2o_ph: "g", prod: "SnO2", prod_ph: "s", reversible: false, en_name: "Tin + Steam", ro_name: "Staniu + Vapori de apă", cond_en: "Red heat (600-800 C), steam", cond_ro: "Incandescență la roșu (600-800 °C), abur", dh: None, obs_en: "Molten hot tin reacts with steam producing white cassiterite SnO2(s) and H2(g).", obs_ro: "Staniul fierbinte topit reacționează cu aburul producând casiterit alb SnO2(s) și H2(g)." },
    WaterRxn { id: "steam_cd", elem: "Cd", elem_ph: "s", h2o_ph: "g", prod: "CdO", prod_ph: "s", reversible: false, en_name: "Cadmium + Steam", ro_name: "Cadmiu + Vapori de apă", cond_en: "Red heat (500-700 C), steam", cond_ro: "Incandescență la roșu (500-700 °C), abur", dh: None, obs_en: "Hot cadmium reacts with steam forming brown CdO(s) and H2(g).", obs_ro: "Cadmiul fierbinte reacționează cu aburul formând CdO(s) brun și H2(g)." },
    WaterRxn { id: "steam_v", elem: "V", elem_ph: "s", h2o_ph: "g", prod: "V2O3", prod_ph: "s", reversible: false, en_name: "Vanadium + Steam", ro_name: "Vanadiu + Vapori de apă", cond_en: "High-temperature steam (>700 C)", cond_ro: "Vapori de apă la temperatură înaltă (>700 °C)", dh: None, obs_en: "Hot vanadium oxidizes in steam to black V2O3(s) with H2(g) liberation.", obs_ro: "Vanadiul fierbinte se oxidează în abur la V2O3(s) negru cu degajare de H2(g)." },
    WaterRxn { id: "steam_nb", elem: "Nb", elem_ph: "s", h2o_ph: "g", prod: "Nb2O5", prod_ph: "s", reversible: false, en_name: "Niobium + Steam", ro_name: "Niobiu + Vapori de apă", cond_en: "High-temperature steam (>800 C)", cond_ro: "Vapori de apă la temperatură înaltă (>800 °C)", dh: None, obs_en: "High-temperature steam converts niobium to white Nb2O5(s) and H2(g).", obs_ro: "Aburul la temperatură înaltă transformă niobiul în Nb2O5(s) alb și H2(g)." },
    WaterRxn { id: "steam_ta", elem: "Ta", elem_ph: "s", h2o_ph: "g", prod: "Ta2O5", prod_ph: "s", reversible: false, en_name: "Tantalum + Steam", ro_name: "Tantal + Vapori de apă", cond_en: "High-temperature steam (>900 C)", cond_ro: "Vapori de apă la temperatură înaltă (>900 °C)", dh: None, obs_en: "Glowing tantalum oxidizes slowly in steam to white Ta2O5(s) and H2(g).", obs_ro: "Tantalul incandescent se oxidează lent în abur la Ta2O5(s) alb și H2(g)." },
    WaterRxn { id: "steam_w", elem: "W", elem_ph: "s", h2o_ph: "g", prod: "WO2", prod_ph: "s", reversible: true, en_name: "Tungsten + Steam (water-cycle equilibrium)", ro_name: "Wolfram + Vapori de apă (echilibru de ciclu cu apă)", cond_en: "700-1000 C, steam", cond_ro: "700-1000 °C, abur", dh: None, obs_en: "Hot tungsten oxidizes reversibly in trace steam to brown WO2(s) and H2(g).", obs_ro: "Wolframul fierbinte se oxidează reversibil în urme de abur la WO2(s) brun și H2(g)." },
    WaterRxn { id: "steam_mo", elem: "Mo", elem_ph: "s", h2o_ph: "g", prod: "MoO2", prod_ph: "s", reversible: true, en_name: "Molybdenum + Steam", ro_name: "Molibden + Vapori de apă", cond_en: "700-950 C, steam", cond_ro: "700-950 °C, abur", dh: None, obs_en: "Heated molybdenum forms dark violet-brown MoO2(s) and H2(g) in steam.", obs_ro: "Molibdenul încălzit formează MoO2(s) brun-violet închis și H2(g) în abur." },
    WaterRxn { id: "steam_ge", elem: "Ge", elem_ph: "s", h2o_ph: "g", prod: "GeO2", prod_ph: "s", reversible: false, en_name: "Germanium + Steam", ro_name: "Germaniu + Vapori de apă", cond_en: "700-900 C, steam", cond_ro: "700-900 °C, abur", dh: None, obs_en: "Hot germanium reacts with steam yielding white GeO2(s) and H2(g).", obs_ro: "Germaniul fierbinte reacționează cu aburul producând GeO2(s) alb și H2(g)." },
    WaterRxn { id: "steam_ga", elem: "Ga", elem_ph: "l", h2o_ph: "g", prod: "Ga2O3", prod_ph: "s", reversible: false, en_name: "Gallium + High-temperature steam", ro_name: "Galiu + Vapori de apă la temperatură înaltă", cond_en: "600-900 C, steam", cond_ro: "600-900 °C, abur", dh: None, obs_en: "Liquid gallium at high temperature oxidizes in steam to white Ga2O3(s) and H2(g).", obs_ro: "Galiul lichid la temperatură înaltă se oxidează în abur la Ga2O3(s) alb și H2(g)." },
    WaterRxn { id: "steam_in", elem: "In", elem_ph: "l", h2o_ph: "g", prod: "In2O3", prod_ph: "s", reversible: false, en_name: "Indium + High-temperature steam", ro_name: "Indiu + Vapori de apă la temperatură înaltă", cond_en: "600-900 C, steam", cond_ro: "600-900 °C, abur", dh: None, obs_en: "Molten indium reacts with hot steam forming pale yellow In2O3(s) and H2(g).", obs_ro: "Indiul topit reacționează cu aburul fierbinte formând In2O3(s) galben pal și H2(g)." },
    WaterRxn { id: "steam_sc", elem: "Sc", elem_ph: "s", h2o_ph: "g", prod: "Sc2O3", prod_ph: "s", reversible: false, en_name: "Scandium + Steam", ro_name: "Scandiu + Vapori de apă", cond_en: "500-800 C, steam", cond_ro: "500-800 °C, abur", dh: None, obs_en: "Hot scandium reacts vigorously with steam yielding white Sc2O3(s) and H2(g).", obs_ro: "Scandiul fierbinte reacționează viguros cu aburul formând Sc2O3(s) alb și H2(g)." },
    WaterRxn { id: "steam_u", elem: "U", elem_ph: "s", h2o_ph: "g", prod: "UO2", prod_ph: "s", reversible: false, en_name: "Uranium + Steam", ro_name: "Uraniu + Vapori de apă", cond_en: "200-400 C, steam", cond_ro: "200-400 °C, abur", dh: None, obs_en: "Uranium metal corrodes rapidly in steam producing dark brown-black UO2(s) powder and H2(g).", obs_ro: "Uraniul metalic se corodează rapid în abur producând pulbere brun-neagră de UO2(s) și H2(g)." },
    WaterRxn { id: "steam_th", elem: "Th", elem_ph: "s", h2o_ph: "g", prod: "ThO2", prod_ph: "s", reversible: false, en_name: "Thorium + Steam", ro_name: "Toriu + Vapori de apă", cond_en: "300-600 C, steam", cond_ro: "300-600 °C, abur", dh: None, obs_en: "Heated thorium reacts with steam forming white refractory thoria (ThO2) and H2(g).", obs_ro: "Toriul încălzit reacționează cu aburul formând torie albă refractară (ThO2) și H2(g)." },
];

fn gen_water_steam(em: &mut Emitter) {
    for r in WATER_AND_STEAM_RXNS {
        em.push(GenReaction {
            id: format!("gen_sd_{}", r.id),
            name: r.en_name.to_owned(),
            ro_name: r.ro_name.to_owned(),
            category: ReactionCategory::SingleDisplacement,
            reactants: vec![
                (r.elem.to_owned(), r.elem_ph),
                ("H2O".to_owned(), r.h2o_ph),
            ],
            products: vec![
                (r.prod.to_owned(), r.prod_ph),
                ("H2".to_owned(), "g"),
            ],
            reversible: r.reversible,
            conditions: r.cond_en.to_owned(),
            ro_conditions: r.cond_ro.to_owned(),
            dh_kj_mol: r.dh,
            observations: r.obs_en.to_owned(),
            ro_observations: r.obs_ro.to_owned(),
        });
    }
}

// ============================================================================
// 5A. METALLOTHERMIC, CARBOTHERMIC & HYDROGEN REDUCTIONS OF OXIDES
// ============================================================================

#[derive(Clone, Copy)]
enum CarbonMode {
    None,
    /// Moderate-temperature carbothermic smelting forming CO2(g).
    ToCo2,
    /// High-temperature carbothermic smelting forming CO(g).
    ToCo,
}

struct OxideTarget {
    id: &'static str,
    formula: &'static str,
    phase: &'static str,
    metal: &'static str,
    metal_ph: &'static str,
    en_oxide: &'static str,
    ro_oxide: &'static str,
    en_metal: &'static str,
    ro_metal: &'static str,
    by_ca: bool,
    by_mg: bool,
    by_al: bool,
    by_na: bool,
    by_c: CarbonMode,
    by_h2: bool,
}

const OXIDE_TARGETS: &[OxideTarget] = &[
    // Iron oxides
    OxideTarget { id: "fe2o3", formula: "Fe2O3", phase: "s", metal: "Fe", metal_ph: "s", en_oxide: "Iron(III) oxide (hematite)", ro_oxide: "Oxid de fier(III) (hematită)", en_metal: "iron", ro_metal: "fier", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "fe3o4", formula: "Fe3O4", phase: "s", metal: "Fe", metal_ph: "s", en_oxide: "Iron(II,III) oxide (magnetite)", ro_oxide: "Oxid de fier(II,III) (magnetită)", en_metal: "iron", ro_metal: "fier", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "feo", formula: "FeO", phase: "s", metal: "Fe", metal_ph: "s", en_oxide: "Iron(II) oxide (wüstite)", ro_oxide: "Oxid de fier(II) (wüstit)", en_metal: "iron", ro_metal: "fier", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    // Copper, silver, mercury oxides
    OxideTarget { id: "cuo", formula: "CuO", phase: "s", metal: "Cu", metal_ph: "s", en_oxide: "Copper(II) oxide", ro_oxide: "Oxid de cupru(II)", en_metal: "copper", ro_metal: "cupru", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "cu2o", formula: "Cu2O", phase: "s", metal: "Cu", metal_ph: "s", en_oxide: "Copper(I) oxide", ro_oxide: "Oxid de cupru(I)", en_metal: "copper", ro_metal: "cupru", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "ag2o", formula: "Ag2O", phase: "s", metal: "Ag", metal_ph: "s", en_oxide: "Silver oxide", ro_oxide: "Oxid de argint", en_metal: "silver", ro_metal: "argint", by_ca: false, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "hgo", formula: "HgO", phase: "s", metal: "Hg", metal_ph: "l", en_oxide: "Mercury(II) oxide", ro_oxide: "Oxid de mercur(II)", en_metal: "liquid mercury", ro_metal: "mercur lichid", by_ca: false, by_mg: true, by_al: false, by_na: true, by_c: CarbonMode::ToCo2, by_h2: true },
    // Zinc, cadmium, tin, lead, bismuth, antimony, arsenic oxides
    OxideTarget { id: "zno", formula: "ZnO", phase: "s", metal: "Zn", metal_ph: "s", en_oxide: "Zinc oxide", ro_oxide: "Oxid de zinc", en_metal: "zinc", ro_metal: "zinc", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: false },
    OxideTarget { id: "cdo", formula: "CdO", phase: "s", metal: "Cd", metal_ph: "s", en_oxide: "Cadmium oxide", ro_oxide: "Oxid de cadmiu", en_metal: "cadmium", ro_metal: "cadmiu", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "sno2", formula: "SnO2", phase: "s", metal: "Sn", metal_ph: "s", en_oxide: "Tin(IV) oxide (cassiterite)", ro_oxide: "Dioxid de staniu (casiterit)", en_metal: "tin", ro_metal: "staniu", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "sno", formula: "SnO", phase: "s", metal: "Sn", metal_ph: "s", en_oxide: "Tin(II) oxide", ro_oxide: "Oxid de staniu(II)", en_metal: "tin", ro_metal: "staniu", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "pbo", formula: "PbO", phase: "s", metal: "Pb", metal_ph: "s", en_oxide: "Lead(II) oxide (litharge)", ro_oxide: "Oxid de plumb(II) (litargă)", en_metal: "lead", ro_metal: "plumb", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "pb3o4", formula: "Pb3O4", phase: "s", metal: "Pb", metal_ph: "s", en_oxide: "Lead(II,IV) oxide (red lead)", ro_oxide: "Tetraoxid de triplumb (miniu de plumb)", en_metal: "lead", ro_metal: "plumb", by_ca: false, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "pbo2", formula: "PbO2", phase: "s", metal: "Pb", metal_ph: "s", en_oxide: "Lead(IV) oxide", ro_oxide: "Dioxid de plumb", en_metal: "lead", ro_metal: "plumb", by_ca: false, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "bi2o3", formula: "Bi2O3", phase: "s", metal: "Bi", metal_ph: "s", en_oxide: "Bismuth(III) oxide", ro_oxide: "Trioxid de bismut", en_metal: "bismuth", ro_metal: "bismut", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "sb2o3", formula: "Sb2O3", phase: "s", metal: "Sb", metal_ph: "s", en_oxide: "Antimony(III) oxide", ro_oxide: "Trioxid de stibiu", en_metal: "antimony", ro_metal: "stibiu", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "as2o3", formula: "As2O3", phase: "s", metal: "As", metal_ph: "s", en_oxide: "Arsenic(III) oxide", ro_oxide: "Trioxid de arsen", en_metal: "arsenic", ro_metal: "arsen", by_ca: false, by_mg: true, by_al: false, by_na: false, by_c: CarbonMode::ToCo, by_h2: true },
    // Nickel, cobalt, chromium, manganese oxides
    OxideTarget { id: "nio", formula: "NiO", phase: "s", metal: "Ni", metal_ph: "s", en_oxide: "Nickel(II) oxide", ro_oxide: "Oxid de nichel(II)", en_metal: "nickel", ro_metal: "nichel", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "coo", formula: "CoO", phase: "s", metal: "Co", metal_ph: "s", en_oxide: "Cobalt(II) oxide", ro_oxide: "Oxid de cobalt(II)", en_metal: "cobalt", ro_metal: "cobalt", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "co3o4", formula: "Co3O4", phase: "s", metal: "Co", metal_ph: "s", en_oxide: "Cobalt(II,III) oxide", ro_oxide: "Oxid de cobalt(II,III)", en_metal: "cobalt", ro_metal: "cobalt", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "cr2o3", formula: "Cr2O3", phase: "s", metal: "Cr", metal_ph: "s", en_oxide: "Chromium(III) oxide", ro_oxide: "Oxid de crom(III)", en_metal: "chromium", ro_metal: "crom", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: false },
    OxideTarget { id: "mno2", formula: "MnO2", phase: "s", metal: "Mn", metal_ph: "s", en_oxide: "Manganese(IV) oxide (pyrolusite)", ro_oxide: "Dioxid de mangan (piroluzită)", en_metal: "manganese", ro_metal: "mangan", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: false },
    OxideTarget { id: "mn3o4", formula: "Mn3O4", phase: "s", metal: "Mn", metal_ph: "s", en_oxide: "Manganese(II,III) oxide (hausmannite)", ro_oxide: "Oxid de mangan(II,III) (hausmannit)", en_metal: "manganese", ro_metal: "mangan", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: false },
    OxideTarget { id: "mn2o3", formula: "Mn2O3", phase: "s", metal: "Mn", metal_ph: "s", en_oxide: "Manganese(III) oxide", ro_oxide: "Oxid de mangan(III)", en_metal: "manganese", ro_metal: "mangan", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: false },
    OxideTarget { id: "mno", formula: "MnO", phase: "s", metal: "Mn", metal_ph: "s", en_oxide: "Manganese(II) oxide", ro_oxide: "Oxid de mangan(II)", en_metal: "manganese", ro_metal: "mangan", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: false },
    // Refractory & early transition oxides (V, Nb, Ta, W, Mo, Re, Ti, Zr)
    OxideTarget { id: "v2o5", formula: "V2O5", phase: "s", metal: "V", metal_ph: "s", en_oxide: "Vanadium(V) oxide", ro_oxide: "Pentaoxid de vanadiu", en_metal: "vanadium", ro_metal: "vanadiu", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "v2o3", formula: "V2O3", phase: "s", metal: "V", metal_ph: "s", en_oxide: "Vanadium(III) oxide", ro_oxide: "Trioxid de vanadiu", en_metal: "vanadium", ro_metal: "vanadiu", by_ca: true, by_mg: true, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "nb2o5", formula: "Nb2O5", phase: "s", metal: "Nb", metal_ph: "s", en_oxide: "Niobium(V) oxide", ro_oxide: "Pentaoxid de niobiu", en_metal: "niobium", ro_metal: "niobiu", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "ta2o5", formula: "Ta2O5", phase: "s", metal: "Ta", metal_ph: "s", en_oxide: "Tantalum(V) oxide", ro_oxide: "Pentaoxid de tantal", en_metal: "tantalum", ro_metal: "tantal", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "wo3", formula: "WO3", phase: "s", metal: "W", metal_ph: "s", en_oxide: "Tungsten(VI) oxide", ro_oxide: "Trioxid de wolfram", en_metal: "tungsten", ro_metal: "wolfram", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "wo2", formula: "WO2", phase: "s", metal: "W", metal_ph: "s", en_oxide: "Tungsten(IV) oxide", ro_oxide: "Dioxid de wolfram", en_metal: "tungsten", ro_metal: "wolfram", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "moo3", formula: "MoO3", phase: "s", metal: "Mo", metal_ph: "s", en_oxide: "Molybdenum(VI) oxide", ro_oxide: "Trioxid de molibden", en_metal: "molybdenum", ro_metal: "molibden", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "moo2", formula: "MoO2", phase: "s", metal: "Mo", metal_ph: "s", en_oxide: "Molybdenum(IV) oxide", ro_oxide: "Dioxid de molibden", en_metal: "molybdenum", ro_metal: "molibden", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "re2o7", formula: "Re2O7", phase: "s", metal: "Re", metal_ph: "s", en_oxide: "Rhenium(VII) oxide", ro_oxide: "Heptaoxid de reniu", en_metal: "rhenium", ro_metal: "reniu", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: true },
    OxideTarget { id: "reo2", formula: "ReO2", phase: "s", metal: "Re", metal_ph: "s", en_oxide: "Rhenium(IV) oxide", ro_oxide: "Dioxid de reniu", en_metal: "rhenium", ro_metal: "reniu", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: true },
    OxideTarget { id: "tio2", formula: "TiO2", phase: "s", metal: "Ti", metal_ph: "s", en_oxide: "Titanium(IV) oxide (rutile)", ro_oxide: "Dioxid de titan (rutil)", en_metal: "titanium", ro_metal: "titan", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "zro2", formula: "ZrO2", phase: "s", metal: "Zr", metal_ph: "s", en_oxide: "Zirconium(IV) oxide (zirconia)", ro_oxide: "Dioxid de zirconiu (zirconie)", en_metal: "zirconium", ro_metal: "zirconiu", by_ca: true, by_mg: true, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: false },
    // Metalloids, main-group, actinides, and noble-metal oxides
    OxideTarget { id: "sio2", formula: "SiO2", phase: "s", metal: "Si", metal_ph: "s", en_oxide: "Silicon dioxide (quartz)", ro_oxide: "Dioxid de siliciu (cuarț)", en_metal: "silicon", ro_metal: "siliciu", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: false },
    OxideTarget { id: "b2o3", formula: "B2O3", phase: "s", metal: "B", metal_ph: "s", en_oxide: "Boron trioxide", ro_oxide: "Trioxid de bor", en_metal: "boron", ro_metal: "bor", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "geo2", formula: "GeO2", phase: "s", metal: "Ge", metal_ph: "s", en_oxide: "Germanium(IV) oxide", ro_oxide: "Dioxid de germaniu", en_metal: "germanium", ro_metal: "germaniu", by_ca: true, by_mg: true, by_al: true, by_na: true, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "in2o3", formula: "In2O3", phase: "s", metal: "In", metal_ph: "s", en_oxide: "Indium(III) oxide", ro_oxide: "Trioxid de indiu", en_metal: "indium", ro_metal: "indiu", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "tl2o3", formula: "Tl2O3", phase: "s", metal: "Tl", metal_ph: "s", en_oxide: "Thallium(III) oxide", ro_oxide: "Trioxid de taliu", en_metal: "thallium", ro_metal: "taliu", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::ToCo2, by_h2: true },
    OxideTarget { id: "pdo", formula: "PdO", phase: "s", metal: "Pd", metal_ph: "s", en_oxide: "Palladium(II) oxide", ro_oxide: "Oxid de paladiu(II)", en_metal: "palladium", ro_metal: "paladiu", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: true },
    OxideTarget { id: "pto2", formula: "PtO2", phase: "s", metal: "Pt", metal_ph: "s", en_oxide: "Platinum(IV) oxide (Adams catalyst)", ro_oxide: "Dioxid de platină (catalizator Adams)", en_metal: "platinum black", ro_metal: "negru de platină", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: true },
    OxideTarget { id: "rh2o3", formula: "Rh2O3", phase: "s", metal: "Rh", metal_ph: "s", en_oxide: "Rhodium(III) oxide", ro_oxide: "Trioxid de rodiu", en_metal: "rhodium", ro_metal: "rodiu", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: true },
    OxideTarget { id: "ruo2", formula: "RuO2", phase: "s", metal: "Ru", metal_ph: "s", en_oxide: "Ruthenium(IV) oxide", ro_oxide: "Dioxid de ruteniu", en_metal: "ruthenium", ro_metal: "ruteniu", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: true },
    OxideTarget { id: "iro2", formula: "IrO2", phase: "s", metal: "Ir", metal_ph: "s", en_oxide: "Iridium(IV) oxide", ro_oxide: "Dioxid de iridiu", en_metal: "iridium", ro_metal: "iridiu", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: true },
    OxideTarget { id: "seo2", formula: "SeO2", phase: "s", metal: "Se", metal_ph: "s", en_oxide: "Selenium dioxide", ro_oxide: "Dioxid de seleniu", en_metal: "selenium", ro_metal: "seleniu", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: true },
    OxideTarget { id: "teo2", formula: "TeO2", phase: "s", metal: "Te", metal_ph: "s", en_oxide: "Tellurium dioxide", ro_oxide: "Dioxid de telur", en_metal: "tellurium", ro_metal: "telur", by_ca: false, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::ToCo, by_h2: true },
    OxideTarget { id: "uo2", formula: "UO2", phase: "s", metal: "U", metal_ph: "s", en_oxide: "Uranium(IV) oxide", ro_oxide: "Dioxid de uraniu", en_metal: "uranium", ro_metal: "uraniu", by_ca: true, by_mg: true, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "u3o8", formula: "U3O8", phase: "s", metal: "U", metal_ph: "s", en_oxide: "Triuranium octoxide", ro_oxide: "Octoxid de triuraniu", en_metal: "uranium", ro_metal: "uraniu", by_ca: true, by_mg: true, by_al: true, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "tho2", formula: "ThO2", phase: "s", metal: "Th", metal_ph: "s", en_oxide: "Thorium dioxide (thoria)", ro_oxide: "Dioxid de toriu (torie)", en_metal: "thorium", ro_metal: "toriu", by_ca: true, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: false },
    OxideTarget { id: "p4o10", formula: "P4O10", phase: "s", metal: "P4", metal_ph: "g", en_oxide: "Tetraphosphorus decoxide", ro_oxide: "Pentaoxid de fosfor (P4O10)", en_metal: "white phosphorus vapor", ro_metal: "vapori de fosfor alb", by_ca: false, by_mg: false, by_al: false, by_na: false, by_c: CarbonMode::ToCo, by_h2: false },
    OxideTarget { id: "co2", formula: "CO2", phase: "g", metal: "C", metal_ph: "s", en_oxide: "Carbon dioxide", ro_oxide: "Dioxid de carbon", en_metal: "sooty black carbon", ro_metal: "carbon negru (funingine)", by_ca: true, by_mg: true, by_al: false, by_na: false, by_c: CarbonMode::None, by_h2: false },
];

fn gen_oxide_reductions(em: &mut Emitter) {
    for t in OXIDE_TARGETS {
        if t.by_al {
            let dh = if t.id == "fe2o3" { Some(-851.5) } else { None };
            em.push(GenReaction {
                id: format!("gen_sd_red_al_{}", t.id),
                name: format!("Aluminothermic reduction of {} (thermite)", t.en_oxide),
                ro_name: format!("Aluminiu + {} (reducere aluminotermică / termit)", t.ro_oxide),
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("Al".to_owned(), "s"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    ("Al2O3".to_owned(), "s"),
                ],
                reversible: false,
                conditions: "High-temperature ignition fuse (~1000-1600 C), exothermic".to_owned(),
                ro_conditions: "Inițiere la temperatură înaltă (~1000-1600 °C), exotermă".to_owned(),
                dh_kj_mol: dh,
                observations: format!(
                    "Intense incandescent thermite wave reduces {} to elemental {} beneath white Al2O3 slag.",
                    t.formula, t.en_metal
                ),
                ro_observations: format!(
                    "Valul incandescent de termit reduce {} la {} elementar sub o zgură albă de Al2O3.",
                    t.formula, t.ro_metal
                ),
            });
        }

        if t.by_mg {
            let (cond_en, cond_ro, obs_en, obs_ro) = if t.id == "co2" {
                (
                    "Ignited Mg ribbon in dry ice / CO2 atmosphere".to_owned(),
                    "Panglică de Mg aprinsă în gheață carbonică / atmosferă de CO2".to_owned(),
                    "Magnesium burns brilliantly inside CO2, leaving white MgO ash speckled with black carbon.".to_owned(),
                    "Magneziul arde strălucitor în CO2, lăsând cenușă albă de MgO presărată cu carbon negru.".to_owned(),
                )
            } else {
                (
                    "High-temperature ignition (700-1000 C), inert Ar atmosphere".to_owned(),
                    "Inițiere la temperatură înaltă (700-1000 °C), atmosferă inertă de Ar".to_owned(),
                    format!(
                        "Strongly exothermic magnesiothermic reaction reduces {} to {} and white MgO(s).",
                        t.formula, t.en_metal
                    ),
                    format!(
                        "Reacția magneziotermică puternic exotermă reduce {} la {} și MgO(s) alb.",
                        t.formula, t.ro_metal
                    ),
                )
            };
            em.push(GenReaction {
                id: format!("gen_sd_red_mg_{}", t.id),
                name: format!("Magnesiothermic reduction of {}", t.en_oxide),
                ro_name: format!("Magneziu + {} (reducere magneziotermică)", t.ro_oxide),
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("Mg".to_owned(), "s"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    ("MgO".to_owned(), "s"),
                ],
                reversible: false,
                conditions: cond_en,
                ro_conditions: cond_ro,
                dh_kj_mol: None,
                observations: obs_en,
                ro_observations: obs_ro,
            });
        }

        if t.by_ca {
            em.push(GenReaction {
                id: format!("gen_sd_red_ca_{}", t.id),
                name: format!("Calciothermic reduction of {}", t.en_oxide),
                ro_name: format!("Calciu + {} (reducere calciotermică)", t.ro_oxide),
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("Ca".to_owned(), "s"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    ("CaO".to_owned(), "s"),
                ],
                reversible: false,
                conditions: "900-1100 C, sealed crucible under inert Ar".to_owned(),
                ro_conditions: "900-1100 °C, creuzet etanș sub atmosferă inertă de Ar".to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Exothermic calcium reduction converts {} into elemental {} and white CaO(s) slag.",
                    t.formula, t.en_metal
                ),
                ro_observations: format!(
                    "Reducerea exotermă cu calciu transformă {} în {} și zgură albă de CaO(s).",
                    t.formula, t.ro_metal
                ),
            });
        }

        if t.by_na {
            em.push(GenReaction {
                id: format!("gen_sd_red_na_{}", t.id),
                name: format!("Sodiothermic reduction of {}", t.en_oxide),
                ro_name: format!("Sodiu + {} (reducere sodiotermică)", t.ro_oxide),
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("Na".to_owned(), "l"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    ("Na2O".to_owned(), "s"),
                ],
                reversible: false,
                conditions: "300-600 C, molten Na under inert Ar".to_owned(),
                ro_conditions: "300-600 °C, Na topit în atmosferă inertă de Ar".to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Molten sodium reduces {} exothermically to elemental {} and white Na2O(s).",
                    t.formula, t.en_metal
                ),
                ro_observations: format!(
                    "Sodiul topit reduce exoterm {} la {} elementar și Na2O(s) alb.",
                    t.formula, t.ro_metal
                ),
            });
        }

        match t.by_c {
            CarbonMode::None => {}
            CarbonMode::ToCo2 => {
                em.push(GenReaction {
                    id: format!("gen_sd_red_c_{}", t.id),
                    name: format!("Carbothermic smelting of {} (to CO2)", t.en_oxide),
                    ro_name: format!("Carbon + {} (reducere carbotermică la CO2)", t.ro_oxide),
                    category: ReactionCategory::SingleDisplacement,
                    reactants: vec![
                        ("C".to_owned(), "s"),
                        (t.formula.to_owned(), t.phase),
                    ],
                    products: vec![
                        (t.metal.to_owned(), t.metal_ph),
                        ("CO2".to_owned(), "g"),
                    ],
                    reversible: false,
                    conditions: "500-850 C, crucible smelting with charcoal/coke".to_owned(),
                    ro_conditions: "500-850 °C, reducere în creuzet cu cărbune/cocs".to_owned(),
                    dh_kj_mol: None,
                    observations: format!(
                        "Glowing charcoal reduces {} to elemental {} while evolving CO2(g).",
                        t.formula, t.en_metal
                    ),
                    ro_observations: format!(
                        "Cărbunele incandescent reduce {} la {} elementar cu degajare de CO2(g).",
                        t.formula, t.ro_metal
                    ),
                });
            }
            CarbonMode::ToCo => {
                let (cond_en, cond_ro) = if matches!(t.id, "sio2" | "p4o10") {
                    (
                        "1400-2000 C, submerged electric arc furnace".to_owned(),
                        "1400-2000 °C, cuptor cu arc electric".to_owned(),
                    )
                } else {
                    (
                        "900-1400 C, high-temperature furnace with coke".to_owned(),
                        "900-1400 °C, cuptor la temperatură înaltă cu cocs".to_owned(),
                    )
                };
                em.push(GenReaction {
                    id: format!("gen_sd_red_c_{}", t.id),
                    name: format!("Carbothermic reduction of {} (to CO)", t.en_oxide),
                    ro_name: format!("Carbon + {} (reducere carbotermică la CO)", t.ro_oxide),
                    category: ReactionCategory::SingleDisplacement,
                    reactants: vec![
                        ("C".to_owned(), "s"),
                        (t.formula.to_owned(), t.phase),
                    ],
                    products: vec![
                        (t.metal.to_owned(), t.metal_ph),
                        ("CO".to_owned(), "g"),
                    ],
                    reversible: false,
                    conditions: cond_en,
                    ro_conditions: cond_ro,
                    dh_kj_mol: None,
                    observations: format!(
                        "Endothermic high-temperature coke smelting reduces {} to {} with toxic CO(g) off-gas.",
                        t.formula, t.en_metal
                    ),
                    ro_observations: format!(
                        "Reducerea endotermă cu cocs la temperatură înaltă transformă {} în {} cu degajare de CO(g) toxic.",
                        t.formula, t.ro_metal
                    ),
                });
            }
        }

        if t.by_h2 {
            let mild = matches!(
                t.id,
                "ag2o" | "hgo" | "pdo" | "pto2" | "rh2o3" | "ruo2" | "iro2" | "cuo" | "cu2o"
            );
            let rev = matches!(t.id, "fe2o3" | "fe3o4" | "feo" | "wo3" | "wo2" | "moo3" | "moo2");
            let (cond_en, cond_ro) = if mild {
                (
                    "100-350 C, dry H2 gas flow".to_owned(),
                    "100-350 °C, flux de H2 gazos uscat".to_owned(),
                )
            } else {
                (
                    "500-900 C, flowing H2 reduction furnace".to_owned(),
                    "500-900 °C, cuptor de reducere în flux de H2".to_owned(),
                )
            };
            em.push(GenReaction {
                id: format!("gen_sd_red_h2_{}", t.id),
                name: format!("Hydrogen reduction of {}", t.en_oxide),
                ro_name: format!("Hidrogen + {} (reducere cu H2)", t.ro_oxide),
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("H2".to_owned(), "g"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    ("H2O".to_owned(), "g"),
                ],
                reversible: rev,
                conditions: cond_en,
                ro_conditions: cond_ro,
                dh_kj_mol: None,
                observations: format!(
                    "Dry H2 reduces heated {} cleanly to pure {} while water vapor condenses downstream.",
                    t.formula, t.en_metal
                ),
                ro_observations: format!(
                    "H2 uscat reduce curat {} încălzit la {} pur, iar vaporii de apă condensează în aval.",
                    t.formula, t.ro_metal
                ),
            });
        }
    }
}

// ============================================================================
// 5B. METALLOTHERMIC & HYDROGEN REDUCTIONS OF METAL/METALLOID HALIDES
//     (Kroll Mg, Hunter/Deville Na, Wöhler/Berzelius K, Ames Ca, Al, H2 CVD)
// ============================================================================

#[derive(Clone, Copy)]
enum HalKind {
    F,
    Cl,
    Br,
}

impl HalKind {
    fn anion(self) -> &'static str {
        match self {
            Self::F => "F",
            Self::Cl => "Cl",
            Self::Br => "Br",
        }
    }
    fn h_acid(self) -> &'static str {
        match self {
            Self::F => "HF",
            Self::Cl => "HCl",
            Self::Br => "HBr",
        }
    }
}

struct HalideTarget {
    id: &'static str,
    formula: &'static str,
    phase: &'static str,
    hal: HalKind,
    metal: &'static str,
    metal_ph: &'static str,
    en_halide: &'static str,
    ro_halide: &'static str,
    en_metal: &'static str,
    ro_metal: &'static str,
    by_ca: bool,
    by_mg: bool,
    by_na: bool,
    by_k: bool,
    by_al: bool,
    by_h2: bool,
    h2_rev: bool,
}

// Note: Mg/Al chloride pairs already present in Domain 2 (M1 + M2Cln(aq)) have by_mg/by_al = false
// here so every entry adds a genuinely distinct reaction signature.
const HALIDE_TARGETS: &[HalideTarget] = &[
    // Fluorides (Ames, beryllium, refractory WF6/MoF6/ReF6 CVD, rare earths)
    HalideTarget { id: "bef2", formula: "BeF2", phase: "s", hal: HalKind::F, metal: "Be", metal_ph: "s", en_halide: "Beryllium fluoride", ro_halide: "Fluorură de beriliu", en_metal: "beryllium", ro_metal: "beriliu", by_ca: true, by_mg: true, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "alf3", formula: "AlF3", phase: "s", hal: HalKind::F, metal: "Al", metal_ph: "s", en_halide: "Aluminum fluoride", ro_halide: "Fluorură de aluminiu", en_metal: "aluminum", ro_metal: "aluminiu", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "sif4", formula: "SiF4", phase: "g", hal: HalKind::F, metal: "Si", metal_ph: "s", en_halide: "Silicon tetrafluoride", ro_halide: "Tetrafluorură de siliciu", en_metal: "silicon", ro_metal: "siliciu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "bf3", formula: "BF3", phase: "g", hal: HalKind::F, metal: "B", metal_ph: "s", en_halide: "Boron trifluoride", ro_halide: "Trifluorură de bor", en_metal: "boron", ro_metal: "bor", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "wf6", formula: "WF6", phase: "g", hal: HalKind::F, metal: "W", metal_ph: "s", en_halide: "Tungsten hexafluoride", ro_halide: "Hexafluorură de wolfram", en_metal: "tungsten film", ro_metal: "strat de wolfram", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "mof6", formula: "MoF6", phase: "g", hal: HalKind::F, metal: "Mo", metal_ph: "s", en_halide: "Molybdenum hexafluoride", ro_halide: "Hexafluorură de molibden", en_metal: "molybdenum", ro_metal: "molibden", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "ref6", formula: "ReF6", phase: "g", hal: HalKind::F, metal: "Re", metal_ph: "s", en_halide: "Rhenium hexafluoride", ro_halide: "Hexafluorură de reniu", en_metal: "rhenium", ro_metal: "reniu", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "taf5", formula: "TaF5", phase: "s", hal: HalKind::F, metal: "Ta", metal_ph: "s", en_halide: "Tantalum(V) fluoride", ro_halide: "Pentafluorură de tantal", en_metal: "tantalum", ro_metal: "tantal", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "nbf5", formula: "NbF5", phase: "s", hal: HalKind::F, metal: "Nb", metal_ph: "s", en_halide: "Niobium(V) fluoride", ro_halide: "Pentafluorură de niobiu", en_metal: "niobium", ro_metal: "niobiu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "uf4", formula: "UF4", phase: "s", hal: HalKind::F, metal: "U", metal_ph: "s", en_halide: "Uranium(IV) fluoride (green salt)", ro_halide: "Tetrafluorură de uraniu", en_metal: "uranium", ro_metal: "uraniu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "thf4", formula: "ThF4", phase: "s", hal: HalKind::F, metal: "Th", metal_ph: "s", en_halide: "Thorium(IV) fluoride", ro_halide: "Tetrafluorură de toriu", en_metal: "thorium", ro_metal: "toriu", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "laf3", formula: "LaF3", phase: "s", hal: HalKind::F, metal: "La", metal_ph: "s", en_halide: "Lanthanum(III) fluoride", ro_halide: "Fluorură de lantan", en_metal: "lanthanum", ro_metal: "lantan", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "cef3", formula: "CeF3", phase: "s", hal: HalKind::F, metal: "Ce", metal_ph: "s", en_halide: "Cerium(III) fluoride", ro_halide: "Fluorură de ceriu(III)", en_metal: "cerium", ro_metal: "ceriu", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "prf3", formula: "PrF3", phase: "s", hal: HalKind::F, metal: "Pr", metal_ph: "s", en_halide: "Praseodymium(III) fluoride", ro_halide: "Fluorură de praseodim", en_metal: "praseodymium", ro_metal: "praseodim", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "ndf3", formula: "NdF3", phase: "s", hal: HalKind::F, metal: "Nd", metal_ph: "s", en_halide: "Neodymium(III) fluoride", ro_halide: "Fluorură de neodim", en_metal: "neodymium", ro_metal: "neodim", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "smf3", formula: "SmF3", phase: "s", hal: HalKind::F, metal: "Sm", metal_ph: "s", en_halide: "Samarium(III) fluoride", ro_halide: "Fluorură de samariu", en_metal: "samarium", ro_metal: "samariu", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "gdf3", formula: "GdF3", phase: "s", hal: HalKind::F, metal: "Gd", metal_ph: "s", en_halide: "Gadolinium(III) fluoride", ro_halide: "Fluorură de gadoliniu", en_metal: "gadolinium", ro_metal: "gadoliniu", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "yf3", formula: "YF3", phase: "s", hal: HalKind::F, metal: "Y", metal_ph: "s", en_halide: "Yttrium(III) fluoride", ro_halide: "Fluorură de ytriu", en_metal: "yttrium", ro_metal: "ytriu", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "scf3", formula: "ScF3", phase: "s", hal: HalKind::F, metal: "Sc", metal_ph: "s", en_halide: "Scandium(III) fluoride", ro_halide: "Fluorură de scandiu", en_metal: "scandium", ro_metal: "scandiu", by_ca: true, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: false, h2_rev: false },

    // Chlorides (Kroll Ti/Zr/Hf, Hunter Na, Deville/Wöhler Al/Be, CVD Si/Ge/B/W/Mo/Ta/Nb, transition/precious halides)
    HalideTarget { id: "ticl4", formula: "TiCl4", phase: "g", hal: HalKind::Cl, metal: "Ti", metal_ph: "s", en_halide: "Titanium(IV) chloride", ro_halide: "Tetraclorură de titan", en_metal: "titanium sponge", ro_metal: "burete de titan", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "zrcl4", formula: "ZrCl4", phase: "s", hal: HalKind::Cl, metal: "Zr", metal_ph: "s", en_halide: "Zirconium(IV) chloride", ro_halide: "Tetraclorură de zirconiu", en_metal: "zirconium sponge", ro_metal: "burete de zirconiu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "hfcl4", formula: "HfCl4", phase: "s", hal: HalKind::Cl, metal: "Hf", metal_ph: "s", en_halide: "Hafnium(IV) chloride", ro_halide: "Tetraclorură de hafniu", en_metal: "hafnium sponge", ro_metal: "burete de hafniu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "becl2", formula: "BeCl2", phase: "s", hal: HalKind::Cl, metal: "Be", metal_ph: "s", en_halide: "Beryllium chloride", ro_halide: "Clorură de beriliu", en_metal: "beryllium", ro_metal: "beriliu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "alcl3", formula: "AlCl3", phase: "s", hal: HalKind::Cl, metal: "Al", metal_ph: "s", en_halide: "Aluminum chloride", ro_halide: "Clorură de aluminiu", en_metal: "aluminum", ro_metal: "aluminiu", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "sicl4", formula: "SiCl4", phase: "g", hal: HalKind::Cl, metal: "Si", metal_ph: "s", en_halide: "Silicon tetrachloride", ro_halide: "Tetraclorură de siliciu", en_metal: "ultrapure silicon", ro_metal: "siliciu ultrapur", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "gecl4", formula: "GeCl4", phase: "g", hal: HalKind::Cl, metal: "Ge", metal_ph: "s", en_halide: "Germanium(IV) chloride", ro_halide: "Tetraclorură de germaniu", en_metal: "germanium", ro_metal: "germaniu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "bcl3", formula: "BCl3", phase: "g", hal: HalKind::Cl, metal: "B", metal_ph: "s", en_halide: "Boron trichloride", ro_halide: "Triclorură de bor", en_metal: "crystalline boron", ro_metal: "bor cristalin", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "vcl3", formula: "VCl3", phase: "s", hal: HalKind::Cl, metal: "V", metal_ph: "s", en_halide: "Vanadium(III) chloride", ro_halide: "Triclorură de vanadiu", en_metal: "vanadium", ro_metal: "vanadiu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: false, h2_rev: false },
    HalideTarget { id: "vcl4", formula: "VCl4", phase: "l", hal: HalKind::Cl, metal: "V", metal_ph: "s", en_halide: "Vanadium(IV) chloride", ro_halide: "Tetraclorură de vanadiu", en_metal: "vanadium", ro_metal: "vanadiu", by_ca: true, by_mg: true, by_na: true, by_k: false, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "nbcl5", formula: "NbCl5", phase: "s", hal: HalKind::Cl, metal: "Nb", metal_ph: "s", en_halide: "Niobium(V) chloride", ro_halide: "Pentaclorură de niobiu", en_metal: "niobium", ro_metal: "niobiu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: true },
    HalideTarget { id: "tacl5", formula: "TaCl5", phase: "s", hal: HalKind::Cl, metal: "Ta", metal_ph: "s", en_halide: "Tantalum(V) chloride", ro_halide: "Pentaclorură de tantal", en_metal: "tantalum", ro_metal: "tantal", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: true },
    HalideTarget { id: "wcl6", formula: "WCl6", phase: "s", hal: HalKind::Cl, metal: "W", metal_ph: "s", en_halide: "Tungsten(VI) chloride", ro_halide: "Hexaclorură de wolfram", en_metal: "tungsten", ro_metal: "wolfram", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: false },
    HalideTarget { id: "mocl5", formula: "MoCl5", phase: "s", hal: HalKind::Cl, metal: "Mo", metal_ph: "s", en_halide: "Molybdenum(V) chloride", ro_halide: "Pentaclorură de molibden", en_metal: "molybdenum", ro_metal: "molibden", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: false },
    HalideTarget { id: "crcl3", formula: "CrCl3", phase: "s", hal: HalKind::Cl, metal: "Cr", metal_ph: "s", en_halide: "Chromium(III) chloride", ro_halide: "Clorură de crom(III)", en_metal: "chromium", ro_metal: "crom", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "mncl2", formula: "MnCl2", phase: "s", hal: HalKind::Cl, metal: "Mn", metal_ph: "s", en_halide: "Manganese(II) chloride", ro_halide: "Clorură de mangan(II)", en_metal: "manganese", ro_metal: "mangan", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "fecl3", formula: "FeCl3", phase: "s", hal: HalKind::Cl, metal: "Fe", metal_ph: "s", en_halide: "Iron(III) chloride", ro_halide: "Clorură de fier(III)", en_metal: "iron", ro_metal: "fier", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: true },
    HalideTarget { id: "fecl2", formula: "FeCl2", phase: "s", hal: HalKind::Cl, metal: "Fe", metal_ph: "s", en_halide: "Iron(II) chloride", ro_halide: "Clorură de fier(II)", en_metal: "iron powder", ro_metal: "pulbere de fier", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "cocl2", formula: "CoCl2", phase: "s", hal: HalKind::Cl, metal: "Co", metal_ph: "s", en_halide: "Cobalt(II) chloride", ro_halide: "Clorură de cobalt(II)", en_metal: "cobalt", ro_metal: "cobalt", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "nicl2", formula: "NiCl2", phase: "s", hal: HalKind::Cl, metal: "Ni", metal_ph: "s", en_halide: "Nickel(II) chloride", ro_halide: "Clorură de nichel(II)", en_metal: "nickel", ro_metal: "nichel", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "cucl2", formula: "CuCl2", phase: "s", hal: HalKind::Cl, metal: "Cu", metal_ph: "s", en_halide: "Copper(II) chloride", ro_halide: "Clorură de cupru(II)", en_metal: "copper", ro_metal: "cupru", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "cucl", formula: "CuCl", phase: "s", hal: HalKind::Cl, metal: "Cu", metal_ph: "s", en_halide: "Copper(I) chloride", ro_halide: "Clorură de cupru(I)", en_metal: "copper", ro_metal: "cupru", by_ca: false, by_mg: true, by_na: true, by_k: false, by_al: true, by_h2: true, h2_rev: false },
    HalideTarget { id: "zncl2", formula: "ZnCl2", phase: "s", hal: HalKind::Cl, metal: "Zn", metal_ph: "s", en_halide: "Zinc chloride", ro_halide: "Clorură de zinc", en_metal: "zinc", ro_metal: "zinc", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "cdcl2", formula: "CdCl2", phase: "s", hal: HalKind::Cl, metal: "Cd", metal_ph: "s", en_halide: "Cadmium chloride", ro_halide: "Clorură de cadmiu", en_metal: "cadmium", ro_metal: "cadmiu", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "sncl4", formula: "SnCl4", phase: "l", hal: HalKind::Cl, metal: "Sn", metal_ph: "s", en_halide: "Tin(IV) chloride", ro_halide: "Tetraclorură de staniu", en_metal: "tin", ro_metal: "staniu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: false },
    HalideTarget { id: "sncl2", formula: "SnCl2", phase: "s", hal: HalKind::Cl, metal: "Sn", metal_ph: "s", en_halide: "Tin(II) chloride", ro_halide: "Clorură de staniu(II)", en_metal: "tin", ro_metal: "staniu", by_ca: false, by_mg: false, by_na: true, by_k: false, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "pbcl2", formula: "PbCl2", phase: "s", hal: HalKind::Cl, metal: "Pb", metal_ph: "s", en_halide: "Lead(II) chloride", ro_halide: "Clorură de plumb(II)", en_metal: "lead", ro_metal: "plumb", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: true },
    HalideTarget { id: "bicl3", formula: "BiCl3", phase: "s", hal: HalKind::Cl, metal: "Bi", metal_ph: "s", en_halide: "Bismuth(III) chloride", ro_halide: "Clorură de bismut(III)", en_metal: "bismuth", ro_metal: "bismut", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: false },
    HalideTarget { id: "sbcl3", formula: "SbCl3", phase: "s", hal: HalKind::Cl, metal: "Sb", metal_ph: "s", en_halide: "Antimony(III) chloride", ro_halide: "Triclorură de stibiu", en_metal: "antimony", ro_metal: "stibiu", by_ca: false, by_mg: true, by_na: true, by_k: true, by_al: true, by_h2: true, h2_rev: false },
    HalideTarget { id: "ascl3", formula: "AsCl3", phase: "l", hal: HalKind::Cl, metal: "As", metal_ph: "s", en_halide: "Arsenic(III) chloride", ro_halide: "Triclorură de arsen", en_metal: "arsenic", ro_metal: "arsen", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "agcl", formula: "AgCl", phase: "s", hal: HalKind::Cl, metal: "Ag", metal_ph: "s", en_halide: "Silver chloride", ro_halide: "Clorură de argint", en_metal: "silver", ro_metal: "argint", by_ca: false, by_mg: true, by_na: true, by_k: false, by_al: true, by_h2: true, h2_rev: false },
    HalideTarget { id: "hgcl2", formula: "HgCl2", phase: "s", hal: HalKind::Cl, metal: "Hg", metal_ph: "l", en_halide: "Mercury(II) chloride", ro_halide: "Clorură de mercur(II)", en_metal: "liquid mercury", ro_metal: "mercur lichid", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "pdcl2", formula: "PdCl2", phase: "s", hal: HalKind::Cl, metal: "Pd", metal_ph: "s", en_halide: "Palladium(II) chloride", ro_halide: "Clorură de paladiu(II)", en_metal: "palladium black", ro_metal: "negru de paladiu", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "ptcl4", formula: "PtCl4", phase: "s", hal: HalKind::Cl, metal: "Pt", metal_ph: "s", en_halide: "Platinum(IV) chloride", ro_halide: "Clorură de platină(IV)", en_metal: "platinum black", ro_metal: "negru de platină", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "aucl3", formula: "AuCl3", phase: "s", hal: HalKind::Cl, metal: "Au", metal_ph: "s", en_halide: "Gold(III) chloride", ro_halide: "Clorură de aur(III)", en_metal: "gold", ro_metal: "aur", by_ca: false, by_mg: false, by_na: true, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "ucl4", formula: "UCl4", phase: "s", hal: HalKind::Cl, metal: "U", metal_ph: "s", en_halide: "Uranium(IV) chloride", ro_halide: "Tetraclorură de uraniu", en_metal: "uranium", ro_metal: "uraniu", by_ca: true, by_mg: true, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "thcl4", formula: "ThCl4", phase: "s", hal: HalKind::Cl, metal: "Th", metal_ph: "s", en_halide: "Thorium(IV) chloride", ro_halide: "Tetraclorură de toriu", en_metal: "thorium", ro_metal: "toriu", by_ca: true, by_mg: false, by_na: true, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "lacl3", formula: "LaCl3", phase: "s", hal: HalKind::Cl, metal: "La", metal_ph: "s", en_halide: "Lanthanum(III) chloride", ro_halide: "Clorură de lantan", en_metal: "lanthanum", ro_metal: "lantan", by_ca: true, by_mg: false, by_na: false, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "cecl3", formula: "CeCl3", phase: "s", hal: HalKind::Cl, metal: "Ce", metal_ph: "s", en_halide: "Cerium(III) chloride", ro_halide: "Clorură de ceriu(III)", en_metal: "cerium", ro_metal: "ceriu", by_ca: true, by_mg: false, by_na: false, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "ndcl3", formula: "NdCl3", phase: "s", hal: HalKind::Cl, metal: "Nd", metal_ph: "s", en_halide: "Neodymium(III) chloride", ro_halide: "Clorură de neodim", en_metal: "neodymium", ro_metal: "neodim", by_ca: true, by_mg: false, by_na: false, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "ycl3", formula: "YCl3", phase: "s", hal: HalKind::Cl, metal: "Y", metal_ph: "s", en_halide: "Yttrium(III) chloride", ro_halide: "Clorură de ytriu", en_metal: "yttrium", ro_metal: "ytriu", by_ca: true, by_mg: false, by_na: false, by_k: true, by_al: false, by_h2: false, h2_rev: false },
    HalideTarget { id: "sccl3", formula: "ScCl3", phase: "s", hal: HalKind::Cl, metal: "Sc", metal_ph: "s", en_halide: "Scandium(III) chloride", ro_halide: "Clorură de scandiu", en_metal: "scandium", ro_metal: "scandiu", by_ca: true, by_mg: false, by_na: false, by_k: true, by_al: false, by_h2: false, h2_rev: false },

    // Bromides (high-temperature hydrogen CVD / reductions)
    HalideTarget { id: "bbr3", formula: "BBr3", phase: "g", hal: HalKind::Br, metal: "B", metal_ph: "s", en_halide: "Boron tribromide", ro_halide: "Tribromură de bor", en_metal: "boron fibers", ro_metal: "fibre de bor", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "sibr4", formula: "SiBr4", phase: "g", hal: HalKind::Br, metal: "Si", metal_ph: "s", en_halide: "Silicon tetrabromide", ro_halide: "Tetrabromură de siliciu", en_metal: "silicon", ro_metal: "siliciu", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "gebr4", formula: "GeBr4", phase: "g", hal: HalKind::Br, metal: "Ge", metal_ph: "s", en_halide: "Germanium(IV) bromide", ro_halide: "Tetrabromură de germaniu", en_metal: "germanium", ro_metal: "germaniu", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "agbr", formula: "AgBr", phase: "s", hal: HalKind::Br, metal: "Ag", metal_ph: "s", en_halide: "Silver bromide", ro_halide: "Bromură de argint", en_metal: "silver", ro_metal: "argint", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "cubr2", formula: "CuBr2", phase: "s", hal: HalKind::Br, metal: "Cu", metal_ph: "s", en_halide: "Copper(II) bromide", ro_halide: "Bromură de cupru(II)", en_metal: "copper", ro_metal: "cupru", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: false },
    HalideTarget { id: "nibr2", formula: "NiBr2", phase: "s", hal: HalKind::Br, metal: "Ni", metal_ph: "s", en_halide: "Nickel(II) bromide", ro_halide: "Bromură de nichel(II)", en_metal: "nickel", ro_metal: "nichel", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "cobr2", formula: "CoBr2", phase: "s", hal: HalKind::Br, metal: "Co", metal_ph: "s", en_halide: "Cobalt(II) bromide", ro_halide: "Bromură de cobalt(II)", en_metal: "cobalt", ro_metal: "cobalt", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: true },
    HalideTarget { id: "febr2", formula: "FeBr2", phase: "s", hal: HalKind::Br, metal: "Fe", metal_ph: "s", en_halide: "Iron(II) bromide", ro_halide: "Bromură de fier(II)", en_metal: "iron", ro_metal: "fier", by_ca: false, by_mg: false, by_na: false, by_k: false, by_al: false, by_h2: true, h2_rev: true },
];

fn gen_halide_reductions(em: &mut Emitter) {
    for t in HALIDE_TARGETS {
        let an = t.hal.anion();

        if t.by_mg {
            let slag = ionic_formula("Mg", 2, an, 1);
            let kroll = matches!(t.id, "ticl4" | "zrcl4" | "hfcl4");
            let (name, ro_name) = if kroll {
                (
                    format!("Kroll magnesiothermic reduction of {}", t.en_halide),
                    format!("Magneziu + {} (procedeul Kroll)", t.ro_halide),
                )
            } else {
                (
                    format!("Magnesiothermic reduction of {}", t.en_halide),
                    format!("Magneziu + {} (reducere magneziotermică)", t.ro_halide),
                )
            };
            em.push(GenReaction {
                id: format!("gen_sd_red_mg_{}", t.id),
                name,
                ro_name,
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("Mg".to_owned(), "l"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    (slag.clone(), "l"),
                ],
                reversible: false,
                conditions: "750-900 C, molten Mg under inert Ar".to_owned(),
                ro_conditions: "750-900 °C, Mg topit în atmosferă inertă de Ar".to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Exothermic reduction yields elemental {} and molten {slag} byproduct.",
                    t.en_metal
                ),
                ro_observations: format!(
                    "Reducerea exotermă produce {} și produs secundar {slag} topit.",
                    t.ro_metal
                ),
            });
        }

        if t.by_ca {
            let slag = ionic_formula("Ca", 2, an, 1);
            let ames = matches!(t.id, "uf4" | "thf4");
            let (name, ro_name) = if ames {
                (
                    format!("Ames calciothermic reduction of {}", t.en_halide),
                    format!("Calciu + {} (procedeul Ames)", t.ro_halide),
                )
            } else {
                (
                    format!("Calciothermic reduction of {}", t.en_halide),
                    format!("Calciu + {} (reducere calciotermică)", t.ro_halide),
                )
            };
            em.push(GenReaction {
                id: format!("gen_sd_red_ca_{}", t.id),
                name,
                ro_name,
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("Ca".to_owned(), "s"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    (slag.clone(), "s"),
                ],
                reversible: false,
                conditions: "850-1500 C, sealed crucible under inert Ar".to_owned(),
                ro_conditions: "850-1500 °C, creuzet etanș sub atmosferă inertă de Ar".to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Exothermic calcium reduction produces high-purity {} and dense {slag}(s) slag.",
                    t.en_metal
                ),
                ro_observations: format!(
                    "Reducerea exotermă cu calciu produce {} de puritate ridicată și zgură densă de {slag}(s).",
                    t.ro_metal
                ),
            });
        }

        if t.by_na {
            let slag = ionic_formula("Na", 1, an, 1);
            let (name, ro_name) = match t.id {
                "ticl4" => (
                    format!("Hunter process: Sodium reduction of {}", t.en_halide),
                    format!("Sodiu + {} (procedeul Hunter)", t.ro_halide),
                ),
                "alcl3" => (
                    format!("Deville process: Sodium reduction of {}", t.en_halide),
                    format!("Sodiu + {} (procedeul Deville)", t.ro_halide),
                ),
                _ => (
                    format!("Sodiothermic reduction of {}", t.en_halide),
                    format!("Sodiu + {} (reducere sodiotermică)", t.ro_halide),
                ),
            };
            em.push(GenReaction {
                id: format!("gen_sd_red_na_{}", t.id),
                name,
                ro_name,
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("Na".to_owned(), "l"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    (slag.clone(), "s"),
                ],
                reversible: false,
                conditions: "400-850 C, molten Na under inert Ar".to_owned(),
                ro_conditions: "400-850 °C, Na topit în atmosferă inertă de Ar".to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Molten sodium reduces {} exothermically to pure {} embedded in soluble {slag}(s).",
                    t.formula, t.en_metal
                ),
                ro_observations: format!(
                    "Sodiul topit reduce exoterm {} la {} într-o matrice solubilă de {slag}(s).",
                    t.formula, t.ro_metal
                ),
            });
        }

        if t.by_k {
            let slag = ionic_formula("K", 1, an, 1);
            let (name, ro_name) = match t.id {
                "alcl3" | "becl2" => (
                    format!("Wöhler reduction of {} with potassium", t.en_halide),
                    format!("Potasiu + {} (reducerea Wöhler)", t.ro_halide),
                ),
                "sif4" => (
                    format!("Berzelius reduction of {} with potassium", t.en_halide),
                    format!("Potasiu + {} (reducerea Berzelius)", t.ro_halide),
                ),
                _ => (
                    format!("Potassium reduction of {}", t.en_halide),
                    format!("Potasiu + {} (reducere cu potasiu)", t.ro_halide),
                ),
            };
            em.push(GenReaction {
                id: format!("gen_sd_red_k_{}", t.id),
                name,
                ro_name,
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("K".to_owned(), "l"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    (slag.clone(), "s"),
                ],
                reversible: false,
                conditions: "300-700 C, molten K under inert Ar".to_owned(),
                ro_conditions: "300-700 °C, K topit în atmosferă inertă de Ar".to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Vigorous exothermic reduction by molten potassium liberates {} and crystalline {slag}(s).",
                    t.en_metal
                ),
                ro_observations: format!(
                    "Reducerea exotermă viguroasă cu potasiu topit eliberează {} și {slag}(s) cristalin.",
                    t.ro_metal
                ),
            });
        }

        if t.by_al {
            let slag = ionic_formula("Al", 3, an, 1);
            em.push(GenReaction {
                id: format!("gen_sd_red_al_{}", t.id),
                name: format!("Aluminothermic reduction of {}", t.en_halide),
                ro_name: format!("Aluminiu + {} (reducere aluminotermică)", t.ro_halide),
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("Al".to_owned(), "s"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    (slag.clone(), "s"),
                ],
                reversible: false,
                conditions: "300-700 C, anhydrous inert atmosphere".to_owned(),
                ro_conditions: "300-700 °C, atmosferă inertă anhidră".to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Exothermic halide reduction yields elemental {} while volatile {slag} sublimes away.",
                    t.en_metal
                ),
                ro_observations: format!(
                    "Reducerea exotermă a halogenurii produce {} în timp ce {slag} volatil sublimează.",
                    t.ro_metal
                ),
            });
        }

        if t.by_h2 {
            let hx = t.hal.h_acid();
            let mild = matches!(t.id, "pdcl2" | "ptcl4" | "aucl3" | "hgcl2" | "cucl2" | "cucl");
            let cvd = matches!(
                t.id,
                "sicl4" | "gecl4" | "bcl3" | "wf6" | "mof6" | "ref6" | "wcl6" | "mocl5" | "tacl5" | "nbcl5" | "bbr3" | "sibr4" | "gebr4"
            );
            let (cond_en, cond_ro) = if mild {
                (
                    "100-400 C, dry H2 gas stream".to_owned(),
                    "100-400 °C, flux de H2 gazos uscat".to_owned(),
                )
            } else if cvd {
                (
                    "400-1150 C, gas-phase CVD in excess H2".to_owned(),
                    "400-1150 °C, depunere chimică din vapori (CVD) în exces de H2".to_owned(),
                )
            } else {
                (
                    "450-750 C, flowing H2 sweeps away hydrogen halide".to_owned(),
                    "450-750 °C, fluxul de H2 antrenează hidracidul gazos".to_owned(),
                )
            };
            em.push(GenReaction {
                id: format!("gen_sd_red_h2_{}", t.id),
                name: format!("Hydrogen reduction of {}", t.en_halide),
                ro_name: format!("Hidrogen + {} (reducere cu H2)", t.ro_halide),
                category: ReactionCategory::SingleDisplacement,
                reactants: vec![
                    ("H2".to_owned(), "g"),
                    (t.formula.to_owned(), t.phase),
                ],
                products: vec![
                    (t.metal.to_owned(), t.metal_ph),
                    (hx.to_owned(), "g"),
                ],
                reversible: t.h2_rev,
                conditions: cond_en,
                ro_conditions: cond_ro,
                dh_kj_mol: None,
                observations: format!(
                    "Flowing H2 reduces {} to pure {} while acidic {hx}(g) fumes vent to a scrubber.",
                    t.formula, t.en_metal
                ),
                ro_observations: format!(
                    "Fluxul de H2 reduce {} la {} în timp ce vaporii acizi de {hx}(g) sunt evacuați spre neutralizare.",
                    t.formula, t.ro_metal
                ),
            });
        }
    }

    // Classic industrial distillation displacements of heavy alkali chlorides
    em.push(GenReaction {
        id: "gen_sd_red_na_kcl".to_owned(),
        name: "Sodium + Molten potassium chloride (industrial K distillation)".to_owned(),
        ro_name: "Sodiu + Clorură de potasiu topită (distilare industrială a K)".to_owned(),
        category: ReactionCategory::SingleDisplacement,
        reactants: vec![("Na".to_owned(), "l"), ("KCl".to_owned(), "l")],
        products: vec![("NaCl".to_owned(), "l"), ("K".to_owned(), "g")],
        reversible: true,
        conditions: "850 C, fractional distillation removes volatile K(g)".to_owned(),
        ro_conditions: "850 °C, distilarea fracționată extrage K(g) volatil".to_owned(),
        dh_kj_mol: None,
        observations: "Le Chatelier-driven exchange distills pure potassium vapor from molten KCl.".to_owned(),
        ro_observations: "Schimbul deplasat conform principiului Le Chatelier distilă vapori de potasiu pur din KCl topit.".to_owned(),
    });
    em.push(GenReaction {
        id: "gen_sd_red_ca_rbcl".to_owned(),
        name: "Calcium + Molten rubidium chloride (vacuum distillation)".to_owned(),
        ro_name: "Calciu + Clorură de rubidiu topită (distilare în vid)".to_owned(),
        category: ReactionCategory::SingleDisplacement,
        reactants: vec![("Ca".to_owned(), "s"), ("RbCl".to_owned(), "l")],
        products: vec![("CaCl2".to_owned(), "l"), ("Rb".to_owned(), "g")],
        reversible: false,
        conditions: "700-800 C, vacuum retort".to_owned(),
        ro_conditions: "700-800 °C, retortă în vid".to_owned(),
        dh_kj_mol: None,
        observations: "Volatile silvery rubidium metal distills over and condenses under vacuum.".to_owned(),
        ro_observations: "Rubidiul metalic argintiu volatil distilă și condensează sub vid.".to_owned(),
    });
    em.push(GenReaction {
        id: "gen_sd_red_ca_cscl".to_owned(),
        name: "Calcium + Molten cesium chloride (vacuum distillation)".to_owned(),
        ro_name: "Calciu + Clorură de cesiu topită (distilare în vid)".to_owned(),
        category: ReactionCategory::SingleDisplacement,
        reactants: vec![("Ca".to_owned(), "s"), ("CsCl".to_owned(), "l")],
        products: vec![("CaCl2".to_owned(), "l"), ("Cs".to_owned(), "g")],
        reversible: false,
        conditions: "700-800 C, vacuum retort".to_owned(),
        ro_conditions: "700-800 °C, retortă în vid".to_owned(),
        dh_kj_mol: None,
        observations: "Pale-golden liquid cesium distills cleanly under vacuum leaving molten CaCl2.".to_owned(),
        ro_observations: "Cesiul lichid auriu-pal distilă curat în vid lăsând CaCl2 topit.".to_owned(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displace_batch_is_valid_and_complete() {
        let items = generate();
        crate::rxn_gen::assert_valid_batch("displace", &items, 850);

        let mut c_acid = 0usize;
        let mut c_metal = 0usize;
        let mut c_hal = 0usize;
        let mut c_water = 0usize;
        let mut c_red = 0usize;
        for g in &items {
            assert!(
                g.id.starts_with("gen_sd_"),
                "unexpected id prefix: {}",
                g.id
            );
            assert_eq!(g.category, ReactionCategory::SingleDisplacement);
            if g.id.starts_with("gen_sd_acid_") {
                c_acid += 1;
                let metal = g.reactants[0].0.as_str();
                assert!(
                    !matches!(metal, "Cu" | "Ag" | "Au" | "Pt" | "Hg"),
                    "coinage/noble metal must never displace H2 from non-oxidizing acid: {}",
                    g.id
                );
            } else if g.id.starts_with("gen_sd_metal_") {
                c_metal += 1;
                let metal = g.reactants[0].0.as_str();
                assert!(
                    !matches!(metal, "Li" | "Na" | "K" | "Rb" | "Cs" | "Ca" | "Sr" | "Ba"),
                    "alkali/heavy alkaline-earth metal must not appear in aqueous salt displacement: {}",
                    g.id
                );
            } else if g.id.starts_with("gen_sd_hal_") {
                c_hal += 1;
            } else if g.id.starts_with("gen_sd_water_") || g.id.starts_with("gen_sd_steam_") {
                c_water += 1;
            } else if g.id.starts_with("gen_sd_red_") {
                c_red += 1;
            }
        }

        let curated: HashSet<(Vec<String>, Vec<String>)> = crate::reactions::REACTIONS
            .iter()
            .map(|r| crate::rxn_gen::eq_signature(r.reactants, r.products))
            .collect();
        let net_new = items
            .iter()
            .filter(|g| !curated.contains(&eq_signature_owned(&g.reactants, &g.products)))
            .count();

        eprintln!(
            "displace summary: total={} (net_new_beyond_curated={}) | acid={} metal={} hal={} water_steam={} red={}",
            items.len(),
            net_new,
            c_acid,
            c_metal,
            c_hal,
            c_water,
            c_red
        );
        assert!(
            net_new >= 850,
            "expected at least 850 net-new reactions beyond curated REACTIONS, got {net_new}"
        );
    }
}
