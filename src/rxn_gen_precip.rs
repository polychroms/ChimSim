//! Programmatic generator for aqueous precipitation, double-precipitate, and
//! classic solid-salt metathesis / double-displacement reactions (EN + RO).

use std::collections::HashSet;

use crate::types::ReactionCategory;

use super::{eq_signature_owned, ionic_formula, GenReaction};

// ---------------------------------------------------------------------------
// Ion descriptors
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Metal {
    Ag,
    Pb,
    Hg2,
    Hg,
    Ba,
    Sr,
    Ca,
    Mg,
    Cu,
    Zn,
    Cd,
    Fe2,
    Fe3,
    Mn,
    Co,
    Ni,
    Al,
    Cr,
    La,
    Ce,
    Tl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Alkali {
    Na,
    K,
    Nh4,
    Li,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Anion {
    No3,
    ClO4,
    Ac,
    F,
    Cl,
    Br,
    I,
    Oh,
    Co3,
    S,
    So4,
    Po4,
    CrO4,
    C2O4,
    So3,
    IO3,
    Scn,
    SiO3,
    Wo4,
    MoO4,
}

#[derive(Clone, Copy)]
struct CationInfo {
    tag: &'static str,
    sym: &'static str,
    charge: u8,
    en: &'static str,
    ro: &'static str,
}

#[derive(Clone, Copy)]
struct AnionInfo {
    tag: &'static str,
    sym: &'static str,
    charge: u8,
    en: &'static str,
    ro: &'static str,
}

#[derive(Clone, Copy)]
struct PrecipSpec {
    en_color: &'static str,
    ro_color: &'static str,
    en_cond: &'static str,
    ro_cond: &'static str,
    en_note: &'static str,
    ro_note: &'static str,
}

impl Metal {
    const ALL: &'static [Metal] = &[
        Self::Ag,
        Self::Pb,
        Self::Hg2,
        Self::Hg,
        Self::Ba,
        Self::Sr,
        Self::Ca,
        Self::Mg,
        Self::Cu,
        Self::Zn,
        Self::Cd,
        Self::Fe2,
        Self::Fe3,
        Self::Mn,
        Self::Co,
        Self::Ni,
        Self::Al,
        Self::Cr,
        Self::La,
        Self::Ce,
        Self::Tl,
    ];

    fn info(self) -> CationInfo {
        match self {
            Self::Ag => CationInfo { tag: "ag", sym: "Ag", charge: 1, en: "silver", ro: "argint" },
            Self::Pb => CationInfo { tag: "pb", sym: "Pb", charge: 2, en: "lead(II)", ro: "plumb(II)" },
            Self::Hg2 => CationInfo { tag: "hg1", sym: "Hg2", charge: 2, en: "mercury(I)", ro: "mercur(I)" },
            Self::Hg => CationInfo { tag: "hg2", sym: "Hg", charge: 2, en: "mercury(II)", ro: "mercur(II)" },
            Self::Ba => CationInfo { tag: "ba", sym: "Ba", charge: 2, en: "barium", ro: "bariu" },
            Self::Sr => CationInfo { tag: "sr", sym: "Sr", charge: 2, en: "strontium", ro: "stronțiu" },
            Self::Ca => CationInfo { tag: "ca", sym: "Ca", charge: 2, en: "calcium", ro: "calciu" },
            Self::Mg => CationInfo { tag: "mg", sym: "Mg", charge: 2, en: "magnesium", ro: "magneziu" },
            Self::Cu => CationInfo { tag: "cu", sym: "Cu", charge: 2, en: "copper(II)", ro: "cupru(II)" },
            Self::Zn => CationInfo { tag: "zn", sym: "Zn", charge: 2, en: "zinc", ro: "zinc" },
            Self::Cd => CationInfo { tag: "cd", sym: "Cd", charge: 2, en: "cadmium", ro: "cadmiu" },
            Self::Fe2 => CationInfo { tag: "fe2", sym: "Fe", charge: 2, en: "iron(II)", ro: "fier(II)" },
            Self::Fe3 => CationInfo { tag: "fe3", sym: "Fe", charge: 3, en: "iron(III)", ro: "fier(III)" },
            Self::Mn => CationInfo { tag: "mn", sym: "Mn", charge: 2, en: "manganese(II)", ro: "mangan(II)" },
            Self::Co => CationInfo { tag: "co", sym: "Co", charge: 2, en: "cobalt(II)", ro: "cobalt(II)" },
            Self::Ni => CationInfo { tag: "ni", sym: "Ni", charge: 2, en: "nickel(II)", ro: "nichel(II)" },
            Self::Al => CationInfo { tag: "al", sym: "Al", charge: 3, en: "aluminum", ro: "aluminiu" },
            Self::Cr => CationInfo { tag: "cr", sym: "Cr", charge: 3, en: "chromium(III)", ro: "crom(III)" },
            Self::La => CationInfo { tag: "la", sym: "La", charge: 3, en: "lanthanum(III)", ro: "lantan(III)" },
            Self::Ce => CationInfo { tag: "ce", sym: "Ce", charge: 3, en: "cerium(III)", ro: "ceriu(III)" },
            Self::Tl => CationInfo { tag: "tl", sym: "Tl", charge: 1, en: "thallium(I)", ro: "taliu(I)" },
        }
    }

    /// Genuinely water-soluble aqueous donor anions for each metal cation.
    fn soluble_donors(self) -> &'static [Anion] {
        use Anion::*;
        match self {
            Self::Ag => &[No3, ClO4, F],
            Self::Pb => &[No3, Ac, ClO4],
            Self::Hg2 => &[No3, ClO4],
            Self::Hg => &[No3, Cl, Ac, ClO4],
            Self::Ba => &[Cl, No3, Ac, ClO4],
            Self::Sr => &[Cl, No3, Ac, ClO4],
            Self::Ca => &[Cl, No3, Ac, ClO4],
            Self::Mg => &[Cl, So4, No3, Ac],
            Self::Cu => &[So4, Cl, No3, Ac],
            Self::Zn => &[So4, Cl, No3, Ac],
            Self::Cd => &[So4, Cl, No3, Ac],
            Self::Fe2 => &[So4, Cl, ClO4],
            Self::Fe3 => &[Cl, No3, So4, ClO4],
            Self::Mn => &[So4, Cl, No3, Ac],
            Self::Co => &[Cl, So4, No3, Ac],
            Self::Ni => &[Cl, So4, No3, Ac],
            Self::Al => &[Cl, So4, No3, ClO4],
            Self::Cr => &[Cl, So4, No3, ClO4],
            Self::La => &[Cl, No3, ClO4],
            Self::Ce => &[Cl, No3, ClO4],
            Self::Tl => &[No3, So4, ClO4],
        }
    }
}

impl Alkali {
    fn info(self) -> CationInfo {
        match self {
            Self::Na => CationInfo { tag: "na", sym: "Na", charge: 1, en: "sodium", ro: "sodiu" },
            Self::K => CationInfo { tag: "k", sym: "K", charge: 1, en: "potassium", ro: "potasiu" },
            Self::Nh4 => CationInfo { tag: "nh4", sym: "NH4", charge: 1, en: "ammonium", ro: "amoniu" },
            Self::Li => CationInfo { tag: "li", sym: "Li", charge: 1, en: "lithium", ro: "litiu" },
        }
    }
}

impl Anion {
    const PRECIPITATING: &'static [Anion] = &[
        Self::F,
        Self::Cl,
        Self::Br,
        Self::I,
        Self::Oh,
        Self::Co3,
        Self::S,
        Self::So4,
        Self::Po4,
        Self::CrO4,
        Self::C2O4,
        Self::So3,
        Self::IO3,
        Self::Scn,
        Self::SiO3,
        Self::Wo4,
        Self::MoO4,
    ];

    fn info(self) -> AnionInfo {
        match self {
            Self::No3 => AnionInfo { tag: "no3", sym: "NO3", charge: 1, en: "nitrate", ro: "azotat" },
            Self::ClO4 => AnionInfo { tag: "clo4", sym: "ClO4", charge: 1, en: "perchlorate", ro: "perclorat" },
            Self::Ac => AnionInfo { tag: "ac", sym: "CH3COO", charge: 1, en: "acetate", ro: "acetat" },
            Self::F => AnionInfo { tag: "f", sym: "F", charge: 1, en: "fluoride", ro: "fluorură" },
            Self::Cl => AnionInfo { tag: "cl", sym: "Cl", charge: 1, en: "chloride", ro: "clorură" },
            Self::Br => AnionInfo { tag: "br", sym: "Br", charge: 1, en: "bromide", ro: "bromură" },
            Self::I => AnionInfo { tag: "i", sym: "I", charge: 1, en: "iodide", ro: "iodură" },
            Self::Oh => AnionInfo { tag: "oh", sym: "OH", charge: 1, en: "hydroxide", ro: "hidroxid" },
            Self::Co3 => AnionInfo { tag: "co3", sym: "CO3", charge: 2, en: "carbonate", ro: "carbonat" },
            Self::S => AnionInfo { tag: "s", sym: "S", charge: 2, en: "sulfide", ro: "sulfură" },
            Self::So4 => AnionInfo { tag: "so4", sym: "SO4", charge: 2, en: "sulfate", ro: "sulfat" },
            Self::Po4 => AnionInfo { tag: "po4", sym: "PO4", charge: 3, en: "phosphate", ro: "fosfat" },
            Self::CrO4 => AnionInfo { tag: "cro4", sym: "CrO4", charge: 2, en: "chromate", ro: "cromat" },
            Self::C2O4 => AnionInfo { tag: "c2o4", sym: "C2O4", charge: 2, en: "oxalate", ro: "oxalat" },
            Self::So3 => AnionInfo { tag: "so3", sym: "SO3", charge: 2, en: "sulfite", ro: "sulfit" },
            Self::IO3 => AnionInfo { tag: "io3", sym: "IO3", charge: 1, en: "iodate", ro: "iodat" },
            Self::Scn => AnionInfo { tag: "scn", sym: "SCN", charge: 1, en: "thiocyanate", ro: "tiocianat" },
            Self::SiO3 => AnionInfo { tag: "sio3", sym: "SiO3", charge: 2, en: "silicate", ro: "silicat" },
            Self::Wo4 => AnionInfo { tag: "wo4", sym: "WO4", charge: 2, en: "tungstate", ro: "wolframat" },
            Self::MoO4 => AnionInfo { tag: "moo4", sym: "MoO4", charge: 2, en: "molybdate", ro: "molibdat" },
        }
    }

    /// Genuinely water-soluble, stable alkali/ammonium aqueous donors for each precipitating anion.
    fn soluble_alkali_donors(self) -> &'static [Alkali] {
        use Alkali::*;
        match self {
            Self::F => &[Na, K, Nh4],                  // LiF is sparingly soluble
            Self::Cl | Self::Br | Self::I => &[Na, K, Nh4, Li],
            Self::Oh => &[Na, K, Li],                  // NH4OH is NH3(aq) + H2O (complexing/gas)
            Self::Co3 => &[Na, K, Nh4],                // Li2CO3 is sparingly soluble
            Self::S => &[Na, K, Nh4],
            Self::So4 => &[Na, K, Nh4, Li],
            Self::Po4 => &[Na, K],                     // Li3PO4 insoluble; (NH4)3PO4 unstable
            Self::CrO4 => &[Na, K, Nh4],
            Self::C2O4 => &[Na, K, Nh4],
            Self::So3 => &[Na, K],
            Self::IO3 => &[Na, K],
            Self::Scn => &[Na, K, Nh4],
            Self::SiO3 => &[Na, K],                    // (NH4)2SiO3 unstable; Li2SiO3 insoluble
            Self::Wo4 => &[Na, K],
            Self::MoO4 => &[Na, K],
            Self::No3 | Self::ClO4 | Self::Ac => &[],
        }
    }
}

/// Strict water solubility check for the alkali/ammonium byproduct salt.
fn is_byproduct_soluble(alkali: Alkali, anion: Anion) -> bool {
    use Alkali::*;
    use Anion::*;
    match (alkali, anion) {
        (K, ClO4) => false,                         // KClO4 sparingly soluble (15 g/L, 7.5 g/L at 0 C)
        (Li, F | Co3 | Po4 | SiO3) => false,        // LiF, Li2CO3, Li3PO4, Li2SiO3 sparingly soluble/insoluble
        (Nh4, Oh | Po4 | SiO3 | Wo4 | MoO4 | IO3) => false,
        _ => true,
    }
}

// ---------------------------------------------------------------------------
// Formula & bilingual name helpers
// ---------------------------------------------------------------------------

/// Formats an ionic salt formula matching ChimSim's catalog conventions
/// (e.g. `CH3COONa`, `(CH3COO)2Pb`, `BaSO4`, `Ca3(PO4)2`, `Hg2Cl2`).
fn salt_formula(c: CationInfo, a: AnionInfo) -> String {
    if a.sym == "CH3COO" {
        if c.charge == 1 {
            format!("CH3COO{}", c.sym)
        } else {
            format!("(CH3COO){}{}", c.charge, c.sym)
        }
    } else {
        ionic_formula(c.sym, c.charge, a.sym, a.charge)
    }
}

fn salt_name_en(c: CationInfo, a: AnionInfo) -> String {
    format!("{} {}", c.en, a.en)
}

fn salt_name_ro(c: CationInfo, a: AnionInfo) -> String {
    format!("{} de {}", a.ro, c.ro)
}

fn cap_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out = String::with_capacity(s.len() + 2);
            for ch in first.to_uppercase() {
                out.push(ch);
            }
            out.push_str(chars.as_str());
            out
        }
    }
}

// ---------------------------------------------------------------------------
// Verified aqueous precipitate truth table (Ksp, stability, redox-safe, colors)
// ---------------------------------------------------------------------------

const COND_RT_EN: &str = "Room temperature, aqueous";
const COND_RT_RO: &str = "Temperatura camerei, apos";
const COND_COLD_EN: &str = "Cold aqueous solution";
const COND_COLD_RO: &str = "Soluție apoasă rece";
const COND_CONC_EN: &str = "Concentrated aqueous solutions";
const COND_CONC_RO: &str = "Soluții apoase concentrate";
const COND_NEUT_EN: &str = "Neutral aqueous solution";
const COND_NEUT_RO: &str = "Soluție apoasă neutră";
const COND_NEUT_ALK_EN: &str = "Neutral or mildly alkaline aqueous";
const COND_NEUT_ALK_RO: &str = "Apos neutru sau slab alcalin";
const COND_STOICH_BASE_EN: &str = "Stoichiometric base, room temperature";
const COND_STOICH_BASE_RO: &str = "Bază stoechiometrică, temperatura camerei";
const COND_STOICH_EN: &str = "Stoichiometric reagent, room temperature";
const COND_STOICH_RO: &str = "Reactiv stoechiometric, temperatura camerei";

const fn ppt(
    en_color: &'static str,
    ro_color: &'static str,
    en_cond: &'static str,
    ro_cond: &'static str,
    en_note: &'static str,
    ro_note: &'static str,
) -> Option<PrecipSpec> {
    Some(PrecipSpec {
        en_color,
        ro_color,
        en_cond,
        ro_cond,
        en_note,
        ro_note,
    })
}

/// Returns `Some(PrecipSpec)` ONLY when `(metal, anion)` forms a genuinely insoluble
/// or sparingly soluble solid precipitate directly from aqueous solution without
/// redox side-reactions or complete mutual hydrolysis to gas.
fn precip_spec(metal: Metal, anion: Anion) -> Option<PrecipSpec> {
    use Anion::*;
    use Metal::*;

    match (metal, anion) {
        // ---- FLUORIDES (F-) ----
        (Mg, F) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (Ca, F) => ppt(
            "white gelatinous-to-crystalline",
            "alb gelatinos spre cristalin",
            COND_RT_EN,
            COND_RT_RO,
            "synthetic fluorite",
            "fluorină sintetică",
        ),
        (Sr, F) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (Ba, F) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (Pb, F) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (La, F) => ppt(
            "white gelatinous",
            "alb gelatinos",
            COND_RT_EN,
            COND_RT_RO,
            "extremely insoluble lanthanide fluoride",
            "fluorură de lantanidă extrem de insolubilă",
        ),
        (Ce, F) => ppt(
            "white gelatinous",
            "alb gelatinos",
            COND_RT_EN,
            COND_RT_RO,
            "extremely insoluble lanthanide fluoride",
            "fluorură de lantanidă extrem de insolubilă",
        ),

        // ---- CHLORIDES (Cl-) ----
        (Ag, Cl) => ppt(
            "curdy white",
            "alb brânzos",
            COND_RT_EN,
            COND_RT_RO,
            "darkens on UV exposure",
            "se închide la expunerea la lumină UV",
        ),
        (Pb, Cl) => ppt(
            "white crystalline",
            "alb cristalin",
            COND_COLD_EN,
            COND_COLD_RO,
            "redissolves in boiling water",
            "se redizolvă în apă la fierbere",
        ),
        (Hg2, Cl) => ppt(
            "dense white",
            "alb dens",
            COND_RT_EN,
            COND_RT_RO,
            "calomel precipitate",
            "precipitat de calomel",
        ),
        (Tl, Cl) => ppt("white crystalline", "alb cristalin", COND_COLD_EN, COND_COLD_RO, "", ""),

        // ---- BROMIDES (Br-) ----
        (Ag, Br) => ppt(
            "pale cream-yellow",
            "crem-gălbui pal",
            COND_RT_EN,
            COND_RT_RO,
            "photosensitive silver halide",
            "halogenură de argint fotosensibilă",
        ),
        (Pb, Br) => ppt(
            "white crystalline",
            "alb cristalin",
            COND_COLD_EN,
            COND_COLD_RO,
            "sparingly soluble in cold water",
            "greu solubil în apă rece",
        ),
        (Hg2, Br) => ppt("white-to-cream", "alb spre crem", COND_RT_EN, COND_RT_RO, "", ""),
        (Tl, Br) => ppt("pale yellow crystalline", "galben pal cristalin", COND_RT_EN, COND_RT_RO, "", ""),

        // ---- IODIDES (I-) ----
        // Excluded: Cu2+ + I- (redox -> CuI + I2), Fe3+ + I- (redox -> Fe2+ + I2)
        (Ag, I) => ppt(
            "canary-yellow",
            "galben-canar",
            COND_RT_EN,
            COND_RT_RO,
            "insoluble in aqueous ammonia",
            "insolubil în amoniac apos",
        ),
        (Pb, I) => ppt(
            "bright golden-yellow",
            "galben-auriu strălucitor",
            COND_RT_EN,
            COND_RT_RO,
            "forms glittering hexagonal spangles on cooling",
            "formează paiete hexagonale strălucitoare la răcire",
        ),
        (Hg, I) => ppt(
            "brilliant scarlet-red",
            "roșu-stacojiu strălucitor",
            COND_STOICH_EN,
            COND_STOICH_RO,
            "dissolves in excess iodide as [HgI4]^2-",
            "se dizolvă în exces de iodură ca [HgI4]^2-",
        ),
        (Hg2, I) => ppt("yellow-green", "galben-verzui", COND_RT_EN, COND_RT_RO, "", ""),
        (Tl, I) => ppt("bright yellow", "galben viu", COND_RT_EN, COND_RT_RO, "", ""),

        // ---- HYDROXIDES (OH-) ----
        // Excluded here: Ag+ (dehydrates to Ag2O + H2O, emitted separately),
        // Hg2+ (dehydrates to HgO + H2O, emitted separately), Hg2^2+ (disproportionates),
        // Ba2+/Sr2+/Tl+ (soluble hydroxides).
        (Mg, Oh) => ppt("milky white", "alb-lăptos", COND_RT_EN, COND_RT_RO, "", ""),
        (Ca, Oh) => ppt("white", "alb", COND_CONC_EN, COND_CONC_RO, "sparingly soluble slaked lime", "var stins puțin solubil"),
        (Cu, Oh) => ppt("sky-blue gelatinous", "albastru-cer gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Zn, Oh) => ppt(
            "white gelatinous",
            "alb gelatinos",
            COND_STOICH_BASE_EN,
            COND_STOICH_BASE_RO,
            "amphoteric; dissolves in excess strong base",
            "amfoter; se dizolvă în exces de bază tare",
        ),
        (Cd, Oh) => ppt("white flocculent", "alb floculent", COND_RT_EN, COND_RT_RO, "", ""),
        (Fe2, Oh) => ppt(
            "pale dirty-green",
            "verde pal murdar",
            COND_RT_EN,
            COND_RT_RO,
            "gradually oxidizes brown in air",
            "se oxidează treptat la brun în aer",
        ),
        (Fe3, Oh) => ppt("reddish-brown gelatinous", "brun-roșcat gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Mn, Oh) => ppt(
            "off-white to pale-pink",
            "alb-roz pal",
            COND_RT_EN,
            COND_RT_RO,
            "rapidly darkens brown in air",
            "se închide rapid la brun în aer",
        ),
        (Co, Oh) => ppt("blue-to-rose-pink", "albastru spre roz", COND_RT_EN, COND_RT_RO, "", ""),
        (Ni, Oh) => ppt("apple-green flocculent", "verde-măr floculent", COND_RT_EN, COND_RT_RO, "", ""),
        (Al, Oh) => ppt(
            "translucent white gelatinous",
            "alb gelatinos translucid",
            COND_STOICH_BASE_EN,
            COND_STOICH_BASE_RO,
            "amphoteric; redissolves in excess hydroxide",
            "amfoter; se redizolvă în exces de hidroxid",
        ),
        (Cr, Oh) => ppt(
            "gray-green gelatinous",
            "verde-cenușiu gelatinos",
            COND_STOICH_BASE_EN,
            COND_STOICH_BASE_RO,
            "amphoteric; dissolves in excess strong base",
            "amfoter; se dizolvă în exces de bază tare",
        ),
        (Pb, Oh) => ppt(
            "white gelatinous",
            "alb gelatinos",
            COND_STOICH_BASE_EN,
            COND_STOICH_BASE_RO,
            "amphoteric; dissolves in excess hydroxide",
            "amfoter; se dizolvă în exces de hidroxid",
        ),
        (La, Oh) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Ce, Oh) => ppt(
            "white gelatinous",
            "alb gelatinos",
            COND_RT_EN,
            COND_RT_RO,
            "slowly yellows upon air oxidation",
            "se îngălbenește lent prin oxidare în aer",
        ),

        // ---- CARBONATES (CO3^2-) ----
        // Excluded: Al3+, Fe3+, Cr3+ (mutual hydrolysis to M(OH)3 + CO2), Hg2+ (basic salt), Tl+ (soluble).
        (Mg, Co3) => ppt("white", "alb", COND_COLD_EN, COND_COLD_RO, "", ""),
        (Ca, Co3) => ppt("chalky white", "alb cretos", COND_RT_EN, COND_RT_RO, "", ""),
        (Sr, Co3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ba, Co3) => ppt("heavy white", "alb greu", COND_RT_EN, COND_RT_RO, "", ""),
        (Ag, Co3) => ppt("pale yellow-white", "alb-gălbui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Pb, Co3) => ppt("dense white", "alb dens", COND_RT_EN, COND_RT_RO, "", ""),
        (Hg2, Co3) => ppt("pale yellow-white", "alb-gălbui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Cu, Co3) => ppt("turquoise-green", "verde-turcoaz", COND_COLD_EN, COND_COLD_RO, "", ""),
        (Zn, Co3) => ppt("white", "alb", COND_COLD_EN, COND_COLD_RO, "", ""),
        (Cd, Co3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Fe2, Co3) => ppt(
            "pale gray-green",
            "cenușiu-verzui pal",
            COND_COLD_EN,
            COND_COLD_RO,
            "siderite-type solid; oxidizes in air",
            "solid tip siderit; se oxidează în aer",
        ),
        (Mn, Co3) => ppt("pale rose-pink", "roz pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Co, Co3) => ppt("rose-violet", "roz-violet", COND_RT_EN, COND_RT_RO, "", ""),
        (Ni, Co3) => ppt("pale apple-green", "verde-măr pal", COND_COLD_EN, COND_COLD_RO, "", ""),
        (La, Co3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ce, Co3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),

        // ---- SULFIDES (S^2-) ----
        // Excluded: Mg/Ca/Sr/Ba/Al/Cr/La/Ce (hydrolyze), Fe3+ (redox), Hg2^2+ (disproportionates).
        (Ag, S) => ppt(
            "jet-black",
            "negru intens",
            COND_RT_EN,
            COND_RT_RO,
            "extremely insoluble sulfide",
            "sulfură extrem de insolubilă",
        ),
        (Pb, S) => ppt("dense black", "negru dens", COND_RT_EN, COND_RT_RO, "", ""),
        (Hg, S) => ppt(
            "jet-black",
            "negru intens",
            COND_RT_EN,
            COND_RT_RO,
            "extremely insoluble mercury(II) sulfide",
            "sulfură de mercur(II) extrem de insolubilă",
        ),
        (Cu, S) => ppt("dense brown-black", "brun-negru dens", COND_RT_EN, COND_RT_RO, "", ""),
        (Zn, S) => ppt(
            "white",
            "alb",
            COND_NEUT_ALK_EN,
            COND_NEUT_ALK_RO,
            "distinctive white transition-metal sulfide",
            "sulfură metalică albă caracteristică",
        ),
        (Cd, S) => ppt("vivid yellow-orange", "galben-portocaliu viu", COND_RT_EN, COND_RT_RO, "", ""),
        (Fe2, S) => ppt("black", "negru", COND_NEUT_ALK_EN, COND_NEUT_ALK_RO, "", ""),
        (Mn, S) => ppt(
            "salmon-pink",
            "roz-somon",
            COND_NEUT_ALK_EN,
            COND_NEUT_ALK_RO,
            "browns gradually in air",
            "se brunifică treptat în aer",
        ),
        (Co, S) => ppt("black", "negru", COND_NEUT_ALK_EN, COND_NEUT_ALK_RO, "", ""),
        (Ni, S) => ppt("black", "negru", COND_NEUT_ALK_EN, COND_NEUT_ALK_RO, "", ""),
        (Tl, S) => ppt("brown-black", "brun-negru", COND_NEUT_ALK_EN, COND_NEUT_ALK_RO, "", ""),

        // ---- SULFATES (SO4^2-) ----
        (Ba, So4) => ppt(
            "dense opaque white",
            "alb dens opac",
            COND_RT_EN,
            COND_RT_RO,
            "insoluble in strong acids",
            "insolubil în acizi tari",
        ),
        (Sr, So4) => ppt("fine white", "alb fin", COND_RT_EN, COND_RT_RO, "", ""),
        (Ca, So4) => ppt(
            "white crystalline",
            "alb cristalin",
            COND_CONC_EN,
            COND_CONC_RO,
            "sparingly soluble gypsum-type salt",
            "sare puțin solubilă de tip gips",
        ),
        (Pb, So4) => ppt("heavy white powdery", "alb greu pulverulent", COND_RT_EN, COND_RT_RO, "", ""),
        (Hg2, So4) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (Ag, So4) => ppt(
            "white crystalline",
            "alb cristalin",
            COND_CONC_EN,
            COND_CONC_RO,
            "sparingly soluble silver sulfate",
            "sulfat de argint puțin solubil",
        ),

        // ---- PHOSPHATES (PO4^3-) ----
        (Mg, Po4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ca, Po4) => ppt("white flocculent", "alb floculent", COND_RT_EN, COND_RT_RO, "", ""),
        (Sr, Po4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ba, Po4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ag, Po4) => ppt(
            "bright yellow",
            "galben viu",
            COND_NEUT_EN,
            COND_NEUT_RO,
            "soluble in dilute HNO3 and NH3",
            "solubil în HNO3 diluat și în NH3",
        ),
        (Pb, Po4) => ppt("dense white", "alb dens", COND_RT_EN, COND_RT_RO, "", ""),
        (Cu, Po4) => ppt("pale blue-green", "albastru-verzui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Zn, Po4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Cd, Po4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Fe2, Po4) => ppt(
            "pale blue-white",
            "alb-albăstrui pal",
            COND_RT_EN,
            COND_RT_RO,
            "vivianite-type solid; darkens blue in air",
            "solid tip vivianit; se albăstrește în aer",
        ),
        (Fe3, Po4) => ppt("pale yellow-brown", "galben-brun pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Mn, Po4) => ppt("pale pink-white", "alb-roz pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Co, Po4) => ppt("violet-purple", "violet-purpuriu", COND_RT_EN, COND_RT_RO, "", ""),
        (Ni, Po4) => ppt("pale apple-green", "verde-măr pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Al, Po4) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Cr, Po4) => ppt("pale violet-green", "verde-violet pal", COND_RT_EN, COND_RT_RO, "", ""),
        (La, Po4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ce, Po4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),

        // ---- CHROMATES (CrO4^2-) ----
        // Excluded: Mg/Ca (soluble), Fe2+ (redox), Al/Cr/Fe3+ (hydrolysis/basic salts).
        (Ba, CrO4) => ppt("pale lemon-yellow", "galben-lămâie pal", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Sr, CrO4) => ppt("pale yellow", "galben pal", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Ag, CrO4) => ppt(
            "brick-red",
            "roșu-cărămiziu",
            COND_NEUT_EN,
            COND_NEUT_RO,
            "characteristic Mohr titration endpoint color",
            "culoare caracteristică punctului de echivalență Mohr",
        ),
        (Pb, CrO4) => ppt(
            "vivid chrome-yellow",
            "galben de crom viu",
            COND_RT_EN,
            COND_RT_RO,
            "classic opaque yellow pigment",
            "pigment galben opac clasic",
        ),
        (Hg2, CrO4) => ppt("brick-red", "roșu-cărămiziu", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Hg, CrO4) => ppt("orange-red", "roșu-portocaliu", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Cu, CrO4) => ppt("reddish-brown", "brun-roșcat", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Zn, CrO4) => ppt("lemon-yellow", "galben-lămâie", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Cd, CrO4) => ppt("bright yellow", "galben viu", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Tl, CrO4) => ppt("bright yellow", "galben viu", COND_NEUT_EN, COND_NEUT_RO, "", ""),

        // ---- OXALATES (C2O4^2-) ----
        // Excluded: Fe3+/Al3+/Cr3+ (form soluble oxalato-complexes), Hg2+ (photoreduction).
        (Ca, C2O4) => ppt(
            "fine white",
            "alb fin",
            COND_NEUT_ALK_EN,
            COND_NEUT_ALK_RO,
            "classic gravimetric calcium test",
            "test gravimetric clasic pentru calciu",
        ),
        (Sr, C2O4) => ppt("white", "alb", COND_NEUT_ALK_EN, COND_NEUT_ALK_RO, "", ""),
        (Ba, C2O4) => ppt("white", "alb", COND_NEUT_ALK_EN, COND_NEUT_ALK_RO, "", ""),
        (Mg, C2O4) => ppt("white", "alb", COND_CONC_EN, COND_CONC_RO, "", ""),
        (Ag, C2O4) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (Pb, C2O4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Hg2, C2O4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Cu, C2O4) => ppt("pale blue-white", "alb-albăstrui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Zn, C2O4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Cd, C2O4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Fe2, C2O4) => ppt("yellow", "galben", COND_RT_EN, COND_RT_RO, "", ""),
        (Mn, C2O4) => ppt("pale pink-white", "alb-roz pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Co, C2O4) => ppt("pale rose-pink", "roz pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Ni, C2O4) => ppt("pale green", "verde pal", COND_RT_EN, COND_RT_RO, "", ""),
        (La, C2O4) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (Ce, C2O4) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),

        // ---- SULFITES (SO3^2-) ----
        // Excluded: Fe3+/Cu2+/Hg2+/Hg2^2+ (redox), Al3+/Cr3+ (hydrolysis), Mg2+ (moderately soluble).
        (Ca, So3) => ppt("white", "alb", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Sr, So3) => ppt("white", "alb", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Ba, So3) => ppt(
            "white",
            "alb",
            COND_NEUT_EN,
            COND_NEUT_RO,
            "dissolves in dilute HCl unlike BaSO4",
            "se dizolvă în HCl diluat, spre deosebire de BaSO4",
        ),
        (Ag, So3) => ppt(
            "white",
            "alb",
            COND_STOICH_EN,
            COND_STOICH_RO,
            "dissolves in excess sulfite as [Ag(SO3)2]^3-",
            "se dizolvă în exces de sulfit ca [Ag(SO3)2]^3-",
        ),
        (Pb, So3) => ppt("white", "alb", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Zn, So3) => ppt("white", "alb", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Cd, So3) => ppt("white", "alb", COND_NEUT_EN, COND_NEUT_RO, "", ""),
        (Mn, So3) => ppt("pale pink-white", "alb-roz pal", COND_NEUT_EN, COND_NEUT_RO, "", ""),

        // ---- IODATES (IO3-) ----
        // Excluded: Fe2+ (redox), Mg2+ (soluble).
        (Ag, IO3) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (Pb, IO3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ba, IO3) => ppt("white crystalline", "alb cristalin", COND_RT_EN, COND_RT_RO, "", ""),
        (Sr, IO3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ca, IO3) => ppt("white crystalline", "alb cristalin", COND_CONC_EN, COND_CONC_RO, "", ""),
        (Hg2, IO3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Hg, IO3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Cu, IO3) => ppt("pale blue-green", "albastru-verzui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Zn, IO3) => ppt("white", "alb", COND_CONC_EN, COND_CONC_RO, "", ""),
        (Cd, IO3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (La, IO3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ce, IO3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Tl, IO3) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),

        // ---- THIOCYANATES (SCN-) ----
        // Excluded: Fe3+ (soluble blood-red complex), Cu2+ (unstable).
        (Ag, Scn) => ppt(
            "curdy white",
            "alb brânzos",
            COND_RT_EN,
            COND_RT_RO,
            "basis of Volhard silver titration",
            "baza titrării Volhard pentru argint",
        ),
        (Hg2, Scn) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Hg, Scn) => ppt(
            "white crystalline",
            "alb cristalin",
            COND_STOICH_EN,
            COND_STOICH_RO,
            "redissolves in excess thiocyanate",
            "se redizolvă în exces de tiocianat",
        ),
        (Pb, Scn) => ppt("white crystalline", "alb cristalin", COND_COLD_EN, COND_COLD_RO, "", ""),
        (Tl, Scn) => ppt("white crystalline", "alb cristalin", COND_COLD_EN, COND_COLD_RO, "", ""),

        // ---- SILICATES (SiO3^2-) — chemical garden & mineral metasilicates ----
        (Ca, SiO3) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Mg, SiO3) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Sr, SiO3) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Ba, SiO3) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Cu, SiO3) => ppt(
            "blue-green gelatinous",
            "albastru-verzui gelatinos",
            COND_RT_EN,
            COND_RT_RO,
            "classic chemical-garden silicate",
            "silicat clasic de grădină chimică",
        ),
        (Co, SiO3) => ppt(
            "deep violet-blue gelatinous",
            "albastru-violet intens gelatinos",
            COND_RT_EN,
            COND_RT_RO,
            "classic chemical-garden silicate",
            "silicat clasic de grădină chimică",
        ),
        (Ni, SiO3) => ppt(
            "apple-green gelatinous",
            "verde-măr gelatinos",
            COND_RT_EN,
            COND_RT_RO,
            "classic chemical-garden silicate",
            "silicat clasic de grădină chimică",
        ),
        (Mn, SiO3) => ppt("pale pink-tan gelatinous", "roz-bej pal gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Fe2, SiO3) => ppt("dark green gelatinous", "verde-închis gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Fe3, SiO3) => ppt(
            "reddish-brown gelatinous",
            "brun-roșcat gelatinos",
            COND_RT_EN,
            COND_RT_RO,
            "classic chemical-garden silicate",
            "silicat clasic de grădină chimică",
        ),
        (Zn, SiO3) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Cd, SiO3) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Pb, SiO3) => ppt("dense white", "alb dens", COND_RT_EN, COND_RT_RO, "", ""),
        (Ag, SiO3) => ppt("pale yellow-white", "alb-gălbui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Al, SiO3) => ppt("white gelatinous", "alb gelatinos", COND_RT_EN, COND_RT_RO, "", ""),
        (Cr, SiO3) => ppt("dark green gelatinous", "verde-închis gelatinos", COND_RT_EN, COND_RT_RO, "", ""),

        // ---- TUNGSTATES (WO4^2-) ----
        (Ca, Wo4) => ppt(
            "dense white",
            "alb dens",
            COND_RT_EN,
            COND_RT_RO,
            "synthetic scheelite; UV-fluorescent",
            "scheelit sintetic; fluorescent în UV",
        ),
        (Mg, Wo4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Sr, Wo4) => ppt("dense white", "alb dens", COND_RT_EN, COND_RT_RO, "", ""),
        (Ba, Wo4) => ppt("dense white", "alb dens", COND_RT_EN, COND_RT_RO, "", ""),
        (Pb, Wo4) => ppt("dense white", "alb dens", COND_RT_EN, COND_RT_RO, "synthetic stolzite", "stolzit sintetic"),
        (Ag, Wo4) => ppt("pale yellow-white", "alb-gălbui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Hg2, Wo4) => ppt("yellow", "galben", COND_RT_EN, COND_RT_RO, "", ""),
        (Cu, Wo4) => ppt("pale yellow-green", "galben-verzui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Zn, Wo4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Cd, Wo4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Mn, Wo4) => ppt("pale pink-brown", "roz-brun pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Fe2, Wo4) => ppt("dark brown-black", "brun-negru", COND_RT_EN, COND_RT_RO, "", ""),
        (Co, Wo4) => ppt("blue-green", "albastru-verzui", COND_RT_EN, COND_RT_RO, "", ""),
        (Ni, Wo4) => ppt("pale yellow-green", "galben-verzui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (La, Wo4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ce, Wo4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),

        // ---- MOLYBDATES (MoO4^2-) ----
        // Excluded: MgMoO4 (soluble), Fe2+ (redox).
        (Ca, MoO4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "synthetic powellite", "powellit sintetic"),
        (Sr, MoO4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ba, MoO4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Pb, MoO4) => ppt(
            "pale yellow-white",
            "alb-gălbui pal",
            COND_RT_EN,
            COND_RT_RO,
            "synthetic wulfenite",
            "wulfenit sintetic",
        ),
        (Ag, MoO4) => ppt("pale yellow-white", "alb-gălbui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Hg2, MoO4) => ppt("pale yellow", "galben pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Cu, MoO4) => ppt("pale yellow-green", "galben-verzui pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Zn, MoO4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Cd, MoO4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Mn, MoO4) => ppt("pale yellow-pink", "galben-roz pal", COND_RT_EN, COND_RT_RO, "", ""),
        (Co, MoO4) => ppt("violet-pink", "roz-violet", COND_RT_EN, COND_RT_RO, "", ""),
        (Ni, MoO4) => ppt("pale green", "verde pal", COND_RT_EN, COND_RT_RO, "", ""),
        (La, MoO4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),
        (Ce, MoO4) => ppt("white", "alb", COND_RT_EN, COND_RT_RO, "", ""),

        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Deduplicating emitter
// ---------------------------------------------------------------------------

struct Emitter {
    out: Vec<GenReaction>,
    seen_sigs: HashSet<(Vec<String>, Vec<String>)>,
    seen_ids: HashSet<String>,
}

impl Emitter {
    fn new() -> Self {
        Self {
            out: Vec::with_capacity(2000),
            seen_sigs: HashSet::with_capacity(2000),
            seen_ids: HashSet::with_capacity(2000),
        }
    }

    fn push(&mut self, rxn: GenReaction) {
        let sig = eq_signature_owned(&rxn.reactants, &rxn.products);
        if sig.0 == sig.1 {
            return;
        }
        if !self.seen_ids.insert(rxn.id.clone()) {
            return;
        }
        if !self.seen_sigs.insert(sig) {
            return;
        }
        self.out.push(rxn);
    }
}

// ---------------------------------------------------------------------------
// Section 1A: Standard soluble metal salt + soluble alkali/ammonium salt -> ppt(s) + byproduct(aq)
// ---------------------------------------------------------------------------

fn emit_standard_precipitations(em: &mut Emitter) {
    for &metal in Metal::ALL {
        let mi = metal.info();
        for &ppt_anion in Anion::PRECIPITATING {
            let Some(spec) = precip_spec(metal, ppt_anion) else {
                continue;
            };
            let pai = ppt_anion.info();
            let ppt_f = salt_formula(mi, pai);
            let ppt_en = salt_name_en(mi, pai);
            let ppt_ro = salt_name_ro(mi, pai);

            for &donor_anion in metal.soluble_donors() {
                if donor_anion == ppt_anion {
                    continue;
                }
                // Molecular covalent HgCl2(aq) precipitates HgI2/HgS/Hg(SCN)2 cleanly,
                // while HgCrO4 and Hg(IO3)2 require ionic Hg(NO3)2 / Hg(ClO4)2 / acetate.
                if metal == Metal::Hg
                    && donor_anion == Anion::Cl
                    && matches!(ppt_anion, Anion::CrO4 | Anion::IO3)
                {
                    continue;
                }
                let dai = donor_anion.info();
                let r1_f = salt_formula(mi, dai);
                let r1_en = salt_name_en(mi, dai);
                let r1_ro = salt_name_ro(mi, dai);

                for &alkali in ppt_anion.soluble_alkali_donors() {
                    if !is_byproduct_soluble(alkali, donor_anion) {
                        continue;
                    }
                    let ai = alkali.info();
                    let r2_f = salt_formula(ai, pai);
                    let r2_en = salt_name_en(ai, pai);
                    let r2_ro = salt_name_ro(ai, pai);

                    let byp_f = salt_formula(ai, dai);
                    let byp_en = salt_name_en(ai, dai);
                    let byp_ro = salt_name_ro(ai, dai);

                    let id = format!("gen_ppt_{}_{}_{}_{}", mi.tag, dai.tag, ai.tag, pai.tag);
                    let name = format!(
                        "{} + {} ({} precipitation)",
                        cap_first(&r1_en),
                        cap_first(&r2_en),
                        ppt_f
                    );
                    let ro_name = format!(
                        "{} + {} (precipitare {})",
                        cap_first(&r1_ro),
                        cap_first(&r2_ro),
                        ppt_f
                    );

                    let observations = if spec.en_note.is_empty() {
                        format!(
                            "A {} precipitate of {} ({}) forms; aqueous {} ({}) remains in solution.",
                            spec.en_color, ppt_en, ppt_f, byp_en, byp_f
                        )
                    } else {
                        format!(
                            "A {} precipitate of {} ({}) forms ({}); aqueous {} ({}) remains in solution.",
                            spec.en_color, ppt_en, ppt_f, spec.en_note, byp_en, byp_f
                        )
                    };

                    let ro_observations = if spec.ro_note.is_empty() {
                        format!(
                            "Se formează un precipitat {} de {} ({}); în soluție apoasă rămâne {} ({}).",
                            spec.ro_color, ppt_ro, ppt_f, byp_ro, byp_f
                        )
                    } else {
                        format!(
                            "Se formează un precipitat {} de {} ({}, {}); în soluție apoasă rămâne {} ({}).",
                            spec.ro_color, ppt_ro, ppt_f, spec.ro_note, byp_ro, byp_f
                        )
                    };

                    em.push(GenReaction {
                        id,
                        name,
                        ro_name,
                        category: ReactionCategory::Precipitation,
                        reactants: vec![(r1_f.clone(), "aq"), (r2_f, "aq")],
                        products: vec![(ppt_f.clone(), "s"), (byp_f, "aq")],
                        reversible: false,
                        conditions: spec.en_cond.to_owned(),
                        ro_conditions: spec.ro_cond.to_owned(),
                        dh_kj_mol: None,
                        observations,
                        ro_observations,
                    });
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Section 1B: Authentic oxide-forming (Ag2O, HgO), alkali-salt (Li3PO4, LiF,
//             Li2CO3, KClO4), and soluble alkaline-earth hydroxide precipitations
// ---------------------------------------------------------------------------

fn emit_special_single_precipitations(em: &mut Emitter) {
    use Alkali::*;
    use Anion::*;

    // 1. Silver(I) oxide & Mercury(II) oxide precipitations (AgOH and Hg(OH)2 dehydrate immediately)
    let oxide_cases: &[(&str, Metal, &str, &str, &str, &str, &str)] = &[
        (
            "ag2o",
            Metal::Ag,
            "Ag2O",
            "silver(I) oxide",
            "oxid de argint",
            "dark brown",
            "brun-închis",
        ),
        (
            "hgo",
            Metal::Hg,
            "HgO",
            "mercury(II) oxide",
            "oxid de mercur(II)",
            "bright yellow",
            "galben viu",
        ),
    ];

    for &(ox_tag, metal, ox_f, ox_en, ox_ro, en_col, ro_col) in oxide_cases {
        let mi = metal.info();
        for &donor_anion in metal.soluble_donors() {
            let dai = donor_anion.info();
            let r1_f = salt_formula(mi, dai);
            let r1_en = salt_name_en(mi, dai);
            let r1_ro = salt_name_ro(mi, dai);

            for &alkali in &[Na, K, Li] {
                if !is_byproduct_soluble(alkali, donor_anion) {
                    continue;
                }
                let ai = alkali.info();
                let ohi = Oh.info();
                let r2_f = salt_formula(ai, ohi);
                let r2_en = salt_name_en(ai, ohi);
                let r2_ro = salt_name_ro(ai, ohi);
                let byp_f = salt_formula(ai, dai);
                let byp_en = salt_name_en(ai, dai);
                let byp_ro = salt_name_ro(ai, dai);

                em.push(GenReaction {
                    id: format!("gen_ppt_ox_{}_{}_{}_{}", ox_tag, dai.tag, ai.tag, ohi.tag),
                    name: format!(
                        "{} + {} ({} precipitation)",
                        cap_first(&r1_en),
                        cap_first(&r2_en),
                        ox_f
                    ),
                    ro_name: format!(
                        "{} + {} (precipitare {})",
                        cap_first(&r1_ro),
                        cap_first(&r2_ro),
                        ox_f
                    ),
                    category: ReactionCategory::Precipitation,
                    reactants: vec![(r1_f.clone(), "aq"), (r2_f, "aq")],
                    products: vec![(ox_f.to_owned(), "s"), (byp_f.clone(), "aq"), ("H2O".to_owned(), "l")],
                    reversible: false,
                    conditions: COND_RT_EN.to_owned(),
                    ro_conditions: COND_RT_RO.to_owned(),
                    dh_kj_mol: None,
                    observations: format!(
                        "Hydroxide intermediate dehydrates immediately to a {} precipitate of {} ({}); aqueous {} ({}) remains.",
                        en_col, ox_en, ox_f, byp_en, byp_f
                    ),
                    ro_observations: format!(
                        "Hidroxidul intermediar se deshidratează imediat într-un precipitat {} de {} ({}); în soluție rămâne {} ({}).",
                        ro_col, ox_ro, ox_f, byp_ro, byp_f
                    ),
                });
            }
        }
    }

    // 2. Classic sparingly soluble alkali-metal salt precipitations: Li3PO4, LiF, Li2CO3, KClO4
    let li_donors = &[Cl, No3, So4, ClO4, Ac];
    let li_targets: &[(Anion, &[Alkali], &str, &str, &str, &str)] = &[
        (
            Po4,
            &[Na, K],
            "white crystalline",
            "alb cristalin",
            "Warm aqueous solution",
            "Soluție apoasă caldă",
        ),
        (
            F,
            &[Na, K, Nh4],
            "white crystalline",
            "alb cristalin",
            COND_CONC_EN,
            COND_CONC_RO,
        ),
        (
            Co3,
            &[Na, K],
            "white crystalline",
            "alb cristalin",
            "Hot concentrated aqueous solutions",
            "Soluții apoase concentrate fierbinți",
        ),
    ];

    let li_info = Li.info();
    for &(ppt_an, donors, en_col, ro_col, en_cond, ro_cond) in li_targets {
        let pai = ppt_an.info();
        let ppt_f = salt_formula(li_info, pai);
        let ppt_en = salt_name_en(li_info, pai);
        let ppt_ro = salt_name_ro(li_info, pai);
        for &d_an in li_donors {
            let dai = d_an.info();
            let r1_f = salt_formula(li_info, dai);
            let r1_en = salt_name_en(li_info, dai);
            let r1_ro = salt_name_ro(li_info, dai);
            for &alk in donors {
                if !is_byproduct_soluble(alk, d_an) {
                    continue;
                }
                let ai = alk.info();
                let r2_f = salt_formula(ai, pai);
                let r2_en = salt_name_en(ai, pai);
                let r2_ro = salt_name_ro(ai, pai);
                let byp_f = salt_formula(ai, dai);
                let byp_en = salt_name_en(ai, dai);
                let byp_ro = salt_name_ro(ai, dai);

                em.push(GenReaction {
                    id: format!("gen_ppt_alk_li_{}_{}_{}", dai.tag, ai.tag, pai.tag),
                    name: format!(
                        "{} + {} ({} precipitation)",
                        cap_first(&r1_en),
                        cap_first(&r2_en),
                        ppt_f
                    ),
                    ro_name: format!(
                        "{} + {} (precipitare {})",
                        cap_first(&r1_ro),
                        cap_first(&r2_ro),
                        ppt_f
                    ),
                    category: ReactionCategory::Precipitation,
                    reactants: vec![(r1_f.clone(), "aq"), (r2_f, "aq")],
                    products: vec![(ppt_f.clone(), "s"), (byp_f.clone(), "aq")],
                    reversible: false,
                    conditions: en_cond.to_owned(),
                    ro_conditions: ro_cond.to_owned(),
                    dh_kj_mol: None,
                    observations: format!(
                        "Sparingly soluble {} precipitate of {} ({}) crystallizes out; aqueous {} ({}) remains.",
                        en_col, ppt_en, ppt_f, byp_en, byp_f
                    ),
                    ro_observations: format!(
                        "Cristalizează un precipitat {} greu solubil de {} ({}); în soluție apoasă rămâne {} ({}).",
                        ro_col, ppt_ro, ppt_f, byp_ro, byp_f
                    ),
                });
            }
        }
    }

    // KClO4 precipitation (analytical perchlorate test for K+ in cold concentrated solution)
    let k_info = K.info();
    let clo4_i = ClO4.info();
    let kclo4_f = salt_formula(k_info, clo4_i);
    for &k_an in &[Cl, No3, So4, Br] {
        let kai = k_an.info();
        let r1_f = salt_formula(k_info, kai);
        let r1_en = salt_name_en(k_info, kai);
        let r1_ro = salt_name_ro(k_info, kai);
        for &src_alk in &[Na, Li, Nh4] {
            if !is_byproduct_soluble(src_alk, k_an) {
                continue;
            }
            let si = src_alk.info();
            let r2_f = salt_formula(si, clo4_i);
            let r2_en = salt_name_en(si, clo4_i);
            let r2_ro = salt_name_ro(si, clo4_i);
            let byp_f = salt_formula(si, kai);
            let byp_en = salt_name_en(si, kai);
            let byp_ro = salt_name_ro(si, kai);

            em.push(GenReaction {
                id: format!("gen_ppt_alk_k_{}_{}_clo4", kai.tag, si.tag),
                name: format!(
                    "{} + {} ({} precipitation)",
                    cap_first(&r1_en),
                    cap_first(&r2_en),
                    kclo4_f
                ),
                ro_name: format!(
                    "{} + {} (precipitare {})",
                    cap_first(&r1_ro),
                    cap_first(&r2_ro),
                    kclo4_f
                ),
                category: ReactionCategory::Precipitation,
                reactants: vec![(r1_f.clone(), "aq"), (r2_f, "aq")],
                products: vec![(kclo4_f.clone(), "s"), (byp_f.clone(), "aq")],
                reversible: false,
                conditions: "Cold concentrated aqueous solutions".to_owned(),
                ro_conditions: "Soluții apoase concentrate reci".to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "White crystalline potassium perchlorate ({}) precipitates on chilling; aqueous {} ({}) remains.",
                    kclo4_f, byp_en, byp_f
                ),
                ro_observations: format!(
                    "La răcire precipită perclorat de potasiu ({}) alb cristalin; în soluție apoasă rămâne {} ({}).",
                    kclo4_f, byp_ro, byp_f
                ),
            });
        }
    }

    // 3. Soluble Ba(OH)2(aq) / Sr(OH)2(aq) + alkali salts -> insoluble Ba/Sr salt(s) + MOH(aq)
    //    (classic synthesis of carbonate-free NaOH, KOH, LiOH; strictly NO NH4+ salts!)
    for &earth in &[Metal::Ba, Metal::Sr] {
        let ei = earth.info();
        let ohi = Oh.info();
        let r1_f = salt_formula(ei, ohi);
        let r1_en = salt_name_en(ei, ohi);
        let r1_ro = salt_name_ro(ei, ohi);

        for &an in &[So4, Co3, CrO4, C2O4, Po4, F, SiO3, Wo4, MoO4] {
            let Some(spec) = precip_spec(earth, an) else {
                continue;
            };
            let ai = an.info();
            let ppt_f = salt_formula(ei, ai);
            let ppt_en = salt_name_en(ei, ai);
            let ppt_ro = salt_name_ro(ei, ai);

            let alkalis: &[Alkali] = if an == So4 { &[Na, K, Li] } else { &[Na, K] };
            for &alk in alkalis {
                let ki = alk.info();
                let r2_f = salt_formula(ki, ai);
                let r2_en = salt_name_en(ki, ai);
                let r2_ro = salt_name_ro(ki, ai);
                let byp_f = salt_formula(ki, ohi);
                let byp_en = salt_name_en(ki, ohi);
                let byp_ro = salt_name_ro(ki, ohi);

                em.push(GenReaction {
                    id: format!("gen_ppt_caust_{}_{}_{}", ei.tag, ki.tag, ai.tag),
                    name: format!(
                        "{} + {} ({} precipitation)",
                        cap_first(&r1_en),
                        cap_first(&r2_en),
                        ppt_f
                    ),
                    ro_name: format!(
                        "{} + {} (precipitare {})",
                        cap_first(&r1_ro),
                        cap_first(&r2_ro),
                        ppt_f
                    ),
                    category: ReactionCategory::Precipitation,
                    reactants: vec![(r1_f.clone(), "aq"), (r2_f, "aq")],
                    products: vec![(ppt_f.clone(), "s"), (byp_f.clone(), "aq")],
                    reversible: false,
                    conditions: COND_RT_EN.to_owned(),
                    ro_conditions: COND_RT_RO.to_owned(),
                    dh_kj_mol: None,
                    observations: format!(
                        "A {} precipitate of {} ({}) settles out, leaving clear alkaline {} ({}) in solution.",
                        spec.en_color, ppt_en, ppt_f, byp_en, byp_f
                    ),
                    ro_observations: format!(
                        "Se depune un precipitat {} de {} ({}), lăsând în soluție {} ({}) alcalin limpede.",
                        spec.ro_color, ppt_ro, ppt_f, byp_ro, byp_f
                    ),
                });
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Section 2: Double-precipitate reactions (both products precipitate as solids!)
// ---------------------------------------------------------------------------

fn emit_double_precipitations(em: &mut Emitter) {
    use Anion::*;
    use Metal::*;

    // 2A. Alkaline-earth hydroxides Ba(OH)2 / Sr(OH)2 / Ca(OH)2 (aq) + soluble metal sulfates (aq)
    //     -> M_earthSO4(s) + M(OH)n(s) (includes Bordeaux mixture Ca(OH)2 + CuSO4!)
    let sol_sulfate_metals = &[Cu, Mg, Zn, Cd, Fe2, Fe3, Mn, Co, Ni, Al, Cr];
    for &earth in &[Ba, Sr, Ca] {
        let ei = earth.info();
        let r1_f = salt_formula(ei, Oh.info());
        let r1_en = salt_name_en(ei, Oh.info());
        let r1_ro = salt_name_ro(ei, Oh.info());
        let p1_f = salt_formula(ei, So4.info());
        let p1_en = salt_name_en(ei, So4.info());
        let p1_ro = salt_name_ro(ei, So4.info());
        let p1_spec = precip_spec(earth, So4).unwrap();

        for &m in sol_sulfate_metals {
            let mi = m.info();
            let r2_f = salt_formula(mi, So4.info());
            let r2_en = salt_name_en(mi, So4.info());
            let r2_ro = salt_name_ro(mi, So4.info());
            let p2_f = salt_formula(mi, Oh.info());
            let p2_en = salt_name_en(mi, Oh.info());
            let p2_ro = salt_name_ro(mi, Oh.info());
            let p2_spec = precip_spec(m, Oh).unwrap();

            let (en_cond, ro_cond) = if earth == Ca {
                (
                    "Concentrated aqueous solution / limewater slurry",
                    "Soluție apoasă concentrată / suspensie de apă de var",
                )
            } else {
                (COND_RT_EN, COND_RT_RO)
            };

            let extra_en = if earth == Ca && m == Cu {
                " (Bordeaux mixture fungicide reaction)"
            } else {
                ""
            };
            let extra_ro = if earth == Ca && m == Cu {
                " (reacția zemei bordeleze)"
            } else {
                ""
            };

            em.push(GenReaction {
                id: format!("gen_ppt_dbl_{}oh2_{}so4", ei.tag, mi.tag),
                name: format!(
                    "{} + {} (double precipitation: {} + {})",
                    cap_first(&r1_en),
                    cap_first(&r2_en),
                    p1_f,
                    p2_f
                ),
                ro_name: format!(
                    "{} + {} (dublă precipitare: {} + {})",
                    cap_first(&r1_ro),
                    cap_first(&r2_ro),
                    p1_f,
                    p2_f
                ),
                category: ReactionCategory::Precipitation,
                reactants: vec![(r1_f.clone(), "aq"), (r2_f, "aq")],
                products: vec![(p1_f.clone(), "s"), (p2_f.clone(), "s")],
                reversible: false,
                conditions: en_cond.to_owned(),
                ro_conditions: ro_cond.to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Double precipitation{}: {} {} ({}) and {} {} ({}) co-precipitate as conductivity drops sharply.",
                    extra_en, p1_spec.en_color, p1_en, p1_f, p2_spec.en_color, p2_en, p2_f
                ),
                ro_observations: format!(
                    "Dublă precipitare{}: coprecipită {} ({}, {}) și {} ({}, {}), iar conductivitatea scade brusc.",
                    extra_ro, p1_ro, p1_f, p1_spec.ro_color, p2_ro, p2_f, p2_spec.ro_color
                ),
            });
        }
    }

    // 2B. AgF(aq) (highly soluble, ~1800 g/L) + soluble alkaline-earth / lanthanide halides (aq)
    //     -> AgX(s) + MF_n(s)
    let agi = Ag.info();
    let agf_f = salt_formula(agi, F.info());
    let agf_en = salt_name_en(agi, F.info());
    let agf_ro = salt_name_ro(agi, F.info());

    let agf_partners: &[(Metal, &[Anion])] = &[
        (Mg, &[Cl, Br, I]),
        (Ca, &[Cl, Br, I]),
        (Sr, &[Cl, Br, I]),
        (Ba, &[Cl, Br, I]),
        (La, &[Cl]),
        (Ce, &[Cl]),
    ];

    for &(m, halides) in agf_partners {
        let mi = m.info();
        let mf_f = salt_formula(mi, F.info());
        let mf_en = salt_name_en(mi, F.info());
        let mf_ro = salt_name_ro(mi, F.info());
        let mf_spec = precip_spec(m, F).unwrap();

        for &hal in halides {
            let hi = hal.info();
            let mx_f = salt_formula(mi, hi);
            let mx_en = salt_name_en(mi, hi);
            let mx_ro = salt_name_ro(mi, hi);
            let agx_f = salt_formula(agi, hi);
            let agx_en = salt_name_en(agi, hi);
            let agx_ro = salt_name_ro(agi, hi);
            let agx_spec = precip_spec(Ag, hal).unwrap();

            em.push(GenReaction {
                id: format!("gen_ppt_dbl_agf_{}_{}", mi.tag, hi.tag),
                name: format!(
                    "{} + {} (double precipitation: {} + {})",
                    cap_first(&agf_en),
                    cap_first(&mx_en),
                    agx_f,
                    mf_f
                ),
                ro_name: format!(
                    "{} + {} (dublă precipitare: {} + {})",
                    cap_first(&agf_ro),
                    cap_first(&mx_ro),
                    agx_f,
                    mf_f
                ),
                category: ReactionCategory::Precipitation,
                reactants: vec![(agf_f.clone(), "aq"), (mx_f, "aq")],
                products: vec![(agx_f.clone(), "s"), (mf_f.clone(), "s")],
                reversible: false,
                conditions: COND_RT_EN.to_owned(),
                ro_conditions: COND_RT_RO.to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Double precipitation: {} {} ({}) and {} {} ({}) precipitate simultaneously, leaving nearly pure water.",
                    agx_spec.en_color, agx_en, agx_f, mf_spec.en_color, mf_en, mf_f
                ),
                ro_observations: format!(
                    "Dublă precipitare: se formează simultan precipitat {} de {} ({}) și precipitat {} de {} ({}), lăsând apă aproape pură.",
                    agx_spec.ro_color, agx_ro, agx_f, mf_spec.ro_color, mf_ro, mf_f
                ),
            });
        }
    }

    // 2C. BaS(aq) + soluble transition-metal sulfates -> BaSO4(s) + MS(s)
    //     (Lithopone BaSO4 + ZnS, Cadmopone BaSO4 + CdS, and CuS/FeS/MnS/CoS/NiS)
    let bai = Ba.info();
    let bas_f = salt_formula(bai, S.info());
    let bas_en = salt_name_en(bai, S.info());
    let bas_ro = salt_name_ro(bai, S.info());
    let baso4_f = salt_formula(bai, So4.info());

    for &m in &[Zn, Cd, Cu, Fe2, Mn, Co, Ni] {
        let mi = m.info();
        let mso4_f = salt_formula(mi, So4.info());
        let mso4_en = salt_name_en(mi, So4.info());
        let mso4_ro = salt_name_ro(mi, So4.info());
        let ms_f = salt_formula(mi, S.info());
        let ms_en = salt_name_en(mi, S.info());
        let ms_ro = salt_name_ro(mi, S.info());
        let ms_spec = precip_spec(m, S).unwrap();

        let (pigment_en, pigment_ro) = match m {
            Zn => (" (Lithopone white pigment synthesis)", " (sinteza pigmentului alb litopon)"),
            Cd => (" (Cadmopone yellow pigment synthesis)", " (sinteza pigmentului galben cadmopon)"),
            _ => ("", ""),
        };

        em.push(GenReaction {
            id: format!("gen_ppt_dbl_bas_{}so4", mi.tag),
            name: format!(
                "{} + {} (double precipitation: {} + {})",
                cap_first(&bas_en),
                cap_first(&mso4_en),
                baso4_f,
                ms_f
            ),
            ro_name: format!(
                "{} + {} (dublă precipitare: {} + {})",
                cap_first(&bas_ro),
                cap_first(&mso4_ro),
                baso4_f,
                ms_f
            ),
            category: ReactionCategory::Precipitation,
            reactants: vec![(bas_f.clone(), "aq"), (mso4_f, "aq")],
            products: vec![(baso4_f.clone(), "s"), (ms_f.clone(), "s")],
            reversible: false,
            conditions: "Warm aqueous solutions".to_owned(),
            ro_conditions: "Soluții apoase calde".to_owned(),
            dh_kj_mol: None,
            observations: format!(
                "Double precipitation{}: dense white barium sulfate ({}) co-precipitates with {} {} ({}).",
                pigment_en, baso4_f, ms_spec.en_color, ms_en, ms_f
            ),
            ro_observations: format!(
                "Dublă precipitare{}: precipitatul alb dens de sulfat de bariu ({}) coprecipită cu precipitatul {} de {} ({}).",
                pigment_ro, baso4_f, ms_spec.ro_color, ms_ro, ms_f
            ),
        });
    }

    // 2D. Tl2SO4(aq) (49 g/L) + soluble Ba/Sr halides (aq) -> BaSO4/SrSO4(s) + TlX(s)
    let tli = Tl.info();
    let tl2so4_f = salt_formula(tli, So4.info());
    let tl2so4_en = salt_name_en(tli, So4.info());
    let tl2so4_ro = salt_name_ro(tli, So4.info());

    for &earth in &[Ba, Sr] {
        let ei = earth.info();
        let eso4_f = salt_formula(ei, So4.info());
        let eso4_en = salt_name_en(ei, So4.info());
        let eso4_ro = salt_name_ro(ei, So4.info());

        for &hal in &[Cl, Br, I] {
            let hi = hal.info();
            let ex_f = salt_formula(ei, hi);
            let ex_en = salt_name_en(ei, hi);
            let ex_ro = salt_name_ro(ei, hi);
            let tlx_f = salt_formula(tli, hi);
            let tlx_en = salt_name_en(tli, hi);
            let tlx_ro = salt_name_ro(tli, hi);
            let tlx_spec = precip_spec(Tl, hal).unwrap();

            em.push(GenReaction {
                id: format!("gen_ppt_dbl_tl2so4_{}_{}", ei.tag, hi.tag),
                name: format!(
                    "{} + {} (double precipitation: {} + {})",
                    cap_first(&tl2so4_en),
                    cap_first(&ex_en),
                    eso4_f,
                    tlx_f
                ),
                ro_name: format!(
                    "{} + {} (dublă precipitare: {} + {})",
                    cap_first(&tl2so4_ro),
                    cap_first(&ex_ro),
                    eso4_f,
                    tlx_f
                ),
                category: ReactionCategory::Precipitation,
                reactants: vec![(tl2so4_f.clone(), "aq"), (ex_f, "aq")],
                products: vec![(eso4_f.clone(), "s"), (tlx_f.clone(), "s")],
                reversible: false,
                conditions: COND_COLD_EN.to_owned(),
                ro_conditions: COND_COLD_RO.to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Double precipitation: white {} ({}) and {} {} ({}) precipitate together.",
                    eso4_en, eso4_f, tlx_spec.en_color, tlx_en, tlx_f
                ),
                ro_observations: format!(
                    "Dublă precipitare: se formează simultan precipitat alb de {} ({}) și precipitat {} de {} ({}).",
                    eso4_ro, eso4_f, tlx_spec.ro_color, tlx_ro, tlx_f
                ),
            });
        }
    }

    // 2E. Alkaline-earth hydroxides (aq) + AgF(aq) -> MF2(s) + Ag2O(s) + H2O(l)
    for &earth in &[Ba, Sr, Ca] {
        let ei = earth.info();
        let r1_f = salt_formula(ei, Oh.info());
        let r1_en = salt_name_en(ei, Oh.info());
        let r1_ro = salt_name_ro(ei, Oh.info());
        let mf2_f = salt_formula(ei, F.info());
        let mf2_en = salt_name_en(ei, F.info());
        let mf2_ro = salt_name_ro(ei, F.info());

        em.push(GenReaction {
            id: format!("gen_ppt_dbl_{}oh2_agf", ei.tag),
            name: format!(
                "{} + {} (double precipitation: {} + Ag2O)",
                cap_first(&r1_en),
                cap_first(&agf_en),
                mf2_f
            ),
            ro_name: format!(
                "{} + {} (dublă precipitare: {} + Ag2O)",
                cap_first(&r1_ro),
                cap_first(&agf_ro),
                mf2_f
            ),
            category: ReactionCategory::Precipitation,
            reactants: vec![(r1_f, "aq"), (agf_f.clone(), "aq")],
            products: vec![(mf2_f.clone(), "s"), ("Ag2O".to_owned(), "s"), ("H2O".to_owned(), "l")],
            reversible: false,
            conditions: COND_RT_EN.to_owned(),
            ro_conditions: COND_RT_RO.to_owned(),
            dh_kj_mol: None,
            observations: format!(
                "Double precipitation: white {} ({}) and dark brown silver(I) oxide (Ag2O) co-precipitate.",
                mf2_en, mf2_f
            ),
            ro_observations: format!(
                "Dublă precipitare: coprecipită un precipitat alb de {} ({}) și un precipitat brun-închis de oxid de argint (Ag2O).",
                mf2_ro, mf2_f
            ),
        });
    }

    // 2F. Cold concentrated metal perchlorates + potassium salts -> insoluble metal salt(s) + KClO4(s)
    let k_perchlorate_pairs: &[(Metal, Anion)] = &[
        (Ba, So4),
        (Sr, So4),
        (Pb, So4),
        (Pb, CrO4),
        (Ag, Cl),
        (Ag, Br),
        (Ag, I),
    ];
    let ki = Alkali::K.info();
    let kclo4_f = salt_formula(ki, ClO4.info());
    for &(m, an) in k_perchlorate_pairs {
        let mi = m.info();
        let ai = an.info();
        let r1_f = salt_formula(mi, ClO4.info());
        let r1_en = salt_name_en(mi, ClO4.info());
        let r1_ro = salt_name_ro(mi, ClO4.info());
        let r2_f = salt_formula(ki, ai);
        let r2_en = salt_name_en(ki, ai);
        let r2_ro = salt_name_ro(ki, ai);
        let p1_f = salt_formula(mi, ai);
        let p1_en = salt_name_en(mi, ai);
        let p1_ro = salt_name_ro(mi, ai);
        let p1_spec = precip_spec(m, an).unwrap();

        em.push(GenReaction {
            id: format!("gen_ppt_dbl_{}clo4_k{}", mi.tag, ai.tag),
            name: format!(
                "{} + {} (double precipitation: {} + {})",
                cap_first(&r1_en),
                cap_first(&r2_en),
                p1_f,
                kclo4_f
            ),
            ro_name: format!(
                "{} + {} (dublă precipitare: {} + {})",
                cap_first(&r1_ro),
                cap_first(&r2_ro),
                p1_f,
                kclo4_f
            ),
            category: ReactionCategory::Precipitation,
            reactants: vec![(r1_f, "aq"), (r2_f, "aq")],
            products: vec![(p1_f.clone(), "s"), (kclo4_f.clone(), "s")],
            reversible: false,
            conditions: "Cold concentrated aqueous solutions".to_owned(),
            ro_conditions: "Soluții apoase concentrate reci".to_owned(),
            dh_kj_mol: None,
            observations: format!(
                "Double precipitation on chilling: {} {} ({}) and white crystalline potassium perchlorate ({}) precipitate together.",
                p1_spec.en_color, p1_en, p1_f, kclo4_f
            ),
            ro_observations: format!(
                "Dublă precipitare la răcire: se formează simultan precipitat {} de {} ({}) și precipitat alb cristalin de perclorat de potasiu ({}).",
                p1_spec.ro_color, p1_ro, p1_f, kclo4_f
            ),
        });
    }
}

// ---------------------------------------------------------------------------
// Section 3: Classic solid-salt metathesis / precipitate conversions
//            (ReactionCategory::DoubleDisplacement) — all strictly downhill in Ksp
//            (or documented boiling concentrated carbonate equilibrium for BaSO4).
// ---------------------------------------------------------------------------

struct AnionSwap {
    metal: Metal,
    from_an: Anion,
    to_an: Anion,
    alkalis: &'static [Alkali],
    reversible: bool,
    en_cond: &'static str,
    ro_cond: &'static str,
    en_note: &'static str,
    ro_note: &'static str,
}

struct CationSwap {
    from_metal: Metal,
    to_metal: Metal,
    solid_an: Anion,
    sol_ans: &'static [Anion],
    en_cond: &'static str,
    ro_cond: &'static str,
}

fn emit_metathesis_conversions(em: &mut Emitter) {
    use Alkali::*;
    use Anion::*;
    use Metal::*;

    const NA_K: &[Alkali] = &[Na, K];
    const NA_K_NH4: &[Alkali] = &[Na, K, Nh4];
    const BOIL_EN: &str = "Boiling concentrated aqueous solution";
    const BOIL_RO: &str = "Soluție apoasă concentrată la fierbere";
    const WARM_EN: &str = "Warm aqueous suspension, stirring";
    const WARM_RO: &str = "Suspensie apoasă caldă, cu agitare";
    const STIR_EN: &str = "Room temperature, aqueous suspension";
    const STIR_RO: &str = "Temperatura camerei, suspensie apoasă";

    let anion_swaps: &[AnionSwap] = &[
        // ---- Silver salt Ksp ladder: Ag2SO4 > AgIO3 > Ag2CO3 > Ag2CrO4 > Ag3PO4 > AgCl > AgSCN > AgBr > AgI > Ag2S ----
        AnionSwap { metal: Ag, from_an: Cl, to_an: Br, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white AgCl converts to cream AgBr", ro_note: "AgCl alb trece în AgBr crem" },
        AnionSwap { metal: Ag, from_an: Cl, to_an: I, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white AgCl rapidly turns canary-yellow AgI", ro_note: "AgCl alb trece rapid în AgI galben-canar" },
        AnionSwap { metal: Ag, from_an: Cl, to_an: Scn, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "AgSCN has lower Ksp than AgCl", ro_note: "AgSCN are Ksp mai mic decât AgCl" },
        AnionSwap { metal: Ag, from_an: Cl, to_an: S, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white AgCl blackens immediately to Ag2S", ro_note: "AgCl alb se înnegrește imediat trecând în Ag2S" },
        AnionSwap { metal: Ag, from_an: Br, to_an: I, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "cream AgBr shifts to canary-yellow AgI", ro_note: "AgBr crem virează la AgI galben-canar" },
        AnionSwap { metal: Ag, from_an: Br, to_an: S, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "cream AgBr blackens to ultra-insoluble Ag2S", ro_note: "AgBr crem se înnegrește trecând în Ag2S foarte insolubil" },
        AnionSwap { metal: Ag, from_an: I, to_an: S, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "yellow AgI blackens to Ag2S (Ksp 6e-51)", ro_note: "AgI galben se înnegrește trecând în Ag2S (Ksp 6e-51)" },
        AnionSwap { metal: Ag, from_an: Scn, to_an: I, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white AgSCN converts to yellow AgI", ro_note: "AgSCN alb trece în AgI galben" },
        AnionSwap { metal: Ag, from_an: Scn, to_an: S, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white AgSCN blackens to Ag2S", ro_note: "AgSCN alb se înnegrește la Ag2S" },
        AnionSwap { metal: Ag, from_an: Co3, to_an: Cl, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "pale yellow Ag2CO3 converts to curdy white AgCl", ro_note: "Ag2CO3 alb-gălbui trece în AgCl alb brânzos" },
        AnionSwap { metal: Ag, from_an: Co3, to_an: Br, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Ag2CO3 converts cleanly to cream AgBr", ro_note: "Ag2CO3 trece curat în AgBr crem" },
        AnionSwap { metal: Ag, from_an: Co3, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Ag2CO3 converts rapidly to yellow AgI", ro_note: "Ag2CO3 trece rapid în AgI galben" },
        AnionSwap { metal: Ag, from_an: Co3, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "pale yellow Ag2CO3 turns brick-red Ag2CrO4", ro_note: "Ag2CO3 alb-gălbui devine Ag2CrO4 roșu-cărămiziu" },
        AnionSwap { metal: Ag, from_an: Co3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Ag2CO3 turns jet-black Ag2S", ro_note: "Ag2CO3 trece în Ag2S negru intens" },
        AnionSwap { metal: Ag, from_an: CrO4, to_an: Cl, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "brick-red Ag2CrO4 bleaches to white AgCl", ro_note: "Ag2CrO4 roșu-cărămiziu se decolorează în AgCl alb" },
        AnionSwap { metal: Ag, from_an: CrO4, to_an: Br, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "brick-red Ag2CrO4 converts to cream AgBr", ro_note: "Ag2CrO4 roșu-cărămiziu trece în AgBr crem" },
        AnionSwap { metal: Ag, from_an: CrO4, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "brick-red Ag2CrO4 turns canary-yellow AgI", ro_note: "Ag2CrO4 roșu-cărămiziu devine AgI galben-canar" },
        AnionSwap { metal: Ag, from_an: CrO4, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "brick-red Ag2CrO4 blackens to Ag2S", ro_note: "Ag2CrO4 roșu-cărămiziu se înnegrește la Ag2S" },
        AnionSwap { metal: Ag, from_an: Po4, to_an: Cl, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "yellow Ag3PO4 converts to white AgCl", ro_note: "Ag3PO4 galben trece în AgCl alb" },
        AnionSwap { metal: Ag, from_an: Po4, to_an: Br, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "yellow Ag3PO4 converts to cream AgBr", ro_note: "Ag3PO4 galben trece în AgBr crem" },
        AnionSwap { metal: Ag, from_an: Po4, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "yellow Ag3PO4 converts to AgI", ro_note: "Ag3PO4 galben trece în AgI" },
        AnionSwap { metal: Ag, from_an: Po4, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "yellow Ag3PO4 blackens to Ag2S", ro_note: "Ag3PO4 galben se înnegrește la Ag2S" },
        AnionSwap { metal: Ag, from_an: So4, to_an: Cl, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "sparingly soluble Ag2SO4 converts to AgCl", ro_note: "Ag2SO4 puțin solubil trece în AgCl" },
        AnionSwap { metal: Ag, from_an: So4, to_an: Br, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Ag2SO4 converts to pale cream AgBr", ro_note: "Ag2SO4 trece în AgBr crem pal" },
        AnionSwap { metal: Ag, from_an: So4, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Ag2SO4 converts rapidly to yellow AgI", ro_note: "Ag2SO4 trece rapid în AgI galben" },
        AnionSwap { metal: Ag, from_an: So4, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Ag2SO4 converts to pale yellow Ag2CO3", ro_note: "Ag2SO4 trece în Ag2CO3 alb-gălbui" },
        AnionSwap { metal: Ag, from_an: So4, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white Ag2SO4 turns brick-red Ag2CrO4", ro_note: "Ag2SO4 alb devine Ag2CrO4 roșu-cărămiziu" },
        AnionSwap { metal: Ag, from_an: So4, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Ag2SO4 turns jet-black Ag2S", ro_note: "Ag2SO4 devine Ag2S negru intens" },
        AnionSwap { metal: Ag, from_an: IO3, to_an: Cl, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "AgIO3 converts to less soluble AgCl", ro_note: "AgIO3 trece în AgCl mai greu solubil" },
        AnionSwap { metal: Ag, from_an: IO3, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white AgIO3 turns yellow AgI", ro_note: "AgIO3 alb devine AgI galben" },
        AnionSwap { metal: Ag, from_an: IO3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white AgIO3 blackens to Ag2S", ro_note: "AgIO3 alb se înnegrește la Ag2S" },

        // ---- Lead(II) salt Ksp ladder: PbCl2 > PbBr2 > PbI2 > PbSO4 > PbC2O4 > PbCrO4 > PbCO3 > Pb3(PO4)2 > PbS ----
        AnionSwap { metal: Pb, from_an: Cl, to_an: I, alkalis: NA_K_NH4, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "white PbCl2 converts to bright yellow PbI2", ro_note: "PbCl2 alb trece în PbI2 galben strălucitor" },
        AnionSwap { metal: Pb, from_an: Cl, to_an: So4, alkalis: NA_K_NH4, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "PbCl2 converts to much less soluble PbSO4", ro_note: "PbCl2 trece în PbSO4 mult mai puțin solubil" },
        AnionSwap { metal: Pb, from_an: Cl, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "white PbCl2 turns vivid chrome-yellow PbCrO4", ro_note: "PbCl2 alb devine PbCrO4 galben de crom viu" },
        AnionSwap { metal: Pb, from_an: Cl, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "PbCl2 converts to dense white PbCO3", ro_note: "PbCl2 trece în PbCO3 alb dens" },
        AnionSwap { metal: Pb, from_an: Cl, to_an: C2O4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "PbCl2 converts to insoluble white PbC2O4", ro_note: "PbCl2 trece în PbC2O4 alb insolubil" },
        AnionSwap { metal: Pb, from_an: Cl, to_an: Po4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "PbCl2 converts to extremely insoluble Pb3(PO4)2", ro_note: "PbCl2 trece în Pb3(PO4)2 extrem de insolubil" },
        AnionSwap { metal: Pb, from_an: Cl, to_an: S, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white PbCl2 blackens rapidly to PbS", ro_note: "PbCl2 alb se înnegrește rapid trecând în PbS" },
        AnionSwap { metal: Pb, from_an: Br, to_an: I, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "white PbBr2 converts to bright yellow PbI2", ro_note: "PbBr2 alb trece în PbI2 galben viu" },
        AnionSwap { metal: Pb, from_an: Br, to_an: So4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "PbBr2 converts to white PbSO4", ro_note: "PbBr2 trece în PbSO4 alb" },
        AnionSwap { metal: Pb, from_an: Br, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "white PbBr2 turns chrome-yellow PbCrO4", ro_note: "PbBr2 alb devine PbCrO4 galben de crom" },
        AnionSwap { metal: Pb, from_an: Br, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "PbBr2 converts to PbCO3", ro_note: "PbBr2 trece în PbCO3" },
        AnionSwap { metal: Pb, from_an: Br, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white PbBr2 blackens to PbS", ro_note: "PbBr2 alb se înnegrește la PbS" },
        AnionSwap { metal: Pb, from_an: I, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "yellow PbI2 converts to white PbCO3", ro_note: "PbI2 galben trece în PbCO3 alb" },
        AnionSwap { metal: Pb, from_an: I, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "PbI2 converts to less soluble PbCrO4", ro_note: "PbI2 trece în PbCrO4 mai greu solubil" },
        AnionSwap { metal: Pb, from_an: I, to_an: S, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "yellow PbI2 blackens rapidly to PbS", ro_note: "PbI2 galben se înnegrește rapid la PbS" },
        AnionSwap { metal: Pb, from_an: So4, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "classic battery-paste desulfurization of PbSO4 to PbCO3", ro_note: "desulfurarea clasică a PbSO4 din acumulatori la PbCO3" },
        AnionSwap { metal: Pb, from_an: So4, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "white PbSO4 turns vivid chrome-yellow PbCrO4", ro_note: "PbSO4 alb devine PbCrO4 galben de crom viu" },
        AnionSwap { metal: Pb, from_an: So4, to_an: Po4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "PbSO4 converts to ultra-insoluble Pb3(PO4)2", ro_note: "PbSO4 trece în Pb3(PO4)2 extrem de insolubil" },
        AnionSwap { metal: Pb, from_an: So4, to_an: S, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white PbSO4 blackens to dense PbS", ro_note: "PbSO4 alb se înnegrește trecând în PbS dens" },
        AnionSwap { metal: Pb, from_an: Co3, to_an: S, alkalis: NA_K_NH4, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "classic blackening of white-lead carbonate to PbS", ro_note: "înnegrirea clasică a carbonatului alb de plumb la PbS" },
        AnionSwap { metal: Pb, from_an: CrO4, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "chrome-yellow PbCrO4 blackens to PbS", ro_note: "PbCrO4 galben de crom se înnegrește la PbS" },

        // ---- Alkaline-earth mineral & industrial metathesis (BaCO3, BaSO4, SrSO4, CaSO4, Ca(OH)2, MgCO3) ----
        AnionSwap { metal: Ca, from_an: So4, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "gypsum converts cleanly to less soluble chalky white CaCO3", ro_note: "gipsul trece curat în CaCO3 alb cretos mai greu solubil" },
        AnionSwap { metal: Ca, from_an: So4, to_an: Co3, alkalis: &[Nh4], reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "classic industrial Merseburg gypsum-to-ammonium-sulfate process", ro_note: "procedeul industrial clasic Merseburg de obținere a (NH4)2SO4 din gips" },
        AnionSwap { metal: Ca, from_an: So4, to_an: C2O4, alkalis: NA_K_NH4, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "CaSO4 converts cleanly to less soluble CaC2O4", ro_note: "CaSO4 trece curat în CaC2O4 mai greu solubil" },
        AnionSwap { metal: Ca, from_an: So4, to_an: F, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "gypsum converts to insoluble fluorite CaF2", ro_note: "gipsul trece în fluorină insolubilă CaF2" },
        AnionSwap { metal: Ca, from_an: So4, to_an: Po4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "CaSO4 converts to insoluble Ca3(PO4)2", ro_note: "CaSO4 trece în Ca3(PO4)2 insolubil" },
        AnionSwap { metal: Ca, from_an: Co3, to_an: C2O4, alkalis: NA_K, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "excess oxalate drives CaCO3 to CaC2O4", ro_note: "excesul de oxalat transformă CaCO3 în CaC2O4" },
        AnionSwap { metal: Ca, from_an: Co3, to_an: F, alkalis: NA_K, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "concentrated fluoride converts CaCO3 to CaF2", ro_note: "fluorura concentrată transformă CaCO3 în CaF2" },
        AnionSwap { metal: Ca, from_an: Co3, to_an: Po4, alkalis: NA_K, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "CaCO3 converts to insoluble calcium phosphate", ro_note: "CaCO3 trece în fosfat de calciu insolubil" },
        AnionSwap { metal: Ca, from_an: Oh, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "classic Gossage / Kraft lime-soda caustification", ro_note: "caustificare clasică var-sodă (procedeul Gossage / Kraft)" },
        AnionSwap { metal: Ca, from_an: Oh, to_an: F, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "slaked lime converts to insoluble CaF2 leaving caustic alkali", ro_note: "varul stins trece în CaF2 insolubil, lăsând hidroxid alcalin" },
        AnionSwap { metal: Ca, from_an: Oh, to_an: C2O4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "slaked lime precipitates CaC2O4 releasing caustic alkali", ro_note: "varul stins precipită CaC2O4 eliberând hidroxid alcalin" },
        AnionSwap { metal: Ca, from_an: Oh, to_an: Po4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "slaked lime precipitates Ca3(PO4)2 releasing caustic alkali", ro_note: "varul stins precipită Ca3(PO4)2 eliberând hidroxid alcalin" },
        AnionSwap { metal: Sr, from_an: So4, to_an: Co3, alkalis: NA_K_NH4, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "industrial celestite-to-strontianite carbonate conversion", ro_note: "conversia industrială a celestinei la carbonat de stronțiu" },
        AnionSwap { metal: Sr, from_an: So4, to_an: C2O4, alkalis: NA_K, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "SrSO4 converts to less soluble SrC2O4", ro_note: "SrSO4 trece în SrC2O4 mai greu solubil" },
        AnionSwap { metal: Sr, from_an: So4, to_an: Po4, alkalis: NA_K, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "SrSO4 converts to insoluble Sr3(PO4)2", ro_note: "SrSO4 trece în Sr3(PO4)2 insolubil" },
        AnionSwap { metal: Sr, from_an: So4, to_an: F, alkalis: NA_K, reversible: false, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "concentrated fluoride converts SrSO4 to SrF2", ro_note: "fluorura concentrată transformă SrSO4 în SrF2" },
        AnionSwap { metal: Sr, from_an: CrO4, to_an: So4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "pale yellow SrCrO4 converts to white SrSO4", ro_note: "SrCrO4 galben pal trece în SrSO4 alb" },
        AnionSwap { metal: Sr, from_an: CrO4, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "pale yellow SrCrO4 converts to white SrCO3", ro_note: "SrCrO4 galben pal trece în SrCO3 alb" },
        AnionSwap { metal: Sr, from_an: CrO4, to_an: C2O4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "pale yellow SrCrO4 converts to white SrC2O4", ro_note: "SrCrO4 galben pal trece în SrC2O4 alb" },
        AnionSwap { metal: Ba, from_an: Co3, to_an: So4, alkalis: NA_K_NH4, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "BaCO3 converts cleanly to less soluble BaSO4", ro_note: "BaCO3 trece curat în BaSO4 mai puțin solubil" },
        AnionSwap { metal: Ba, from_an: Co3, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "white BaCO3 turns pale lemon-yellow BaCrO4", ro_note: "BaCO3 alb devine BaCrO4 galben-lămâie pal" },
        AnionSwap { metal: Ba, from_an: So4, to_an: Co3, alkalis: NA_K, reversible: true, en_cond: BOIL_EN, ro_cond: BOIL_RO, en_note: "analytical barite transposition driven by large excess boiling carbonate", ro_note: "transpoziția analitică a baritinei cu exces mare de carbonat la fierbere" },
        AnionSwap { metal: Ba, from_an: F, to_an: So4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "BaF2 converts to much less soluble BaSO4", ro_note: "BaF2 trece în BaSO4 mult mai puțin solubil" },
        AnionSwap { metal: Ba, from_an: F, to_an: Co3, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "BaF2 converts to insoluble BaCO3", ro_note: "BaF2 trece în BaCO3 insolubil" },
        AnionSwap { metal: Ba, from_an: F, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "white BaF2 turns pale yellow BaCrO4", ro_note: "BaF2 alb devine BaCrO4 galben pal" },
        AnionSwap { metal: Mg, from_an: Co3, to_an: Oh, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "MgCO3 converts to far less soluble Mg(OH)2", ro_note: "MgCO3 trece în Mg(OH)2 mult mai puțin solubil" },
        AnionSwap { metal: Mg, from_an: Co3, to_an: F, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "MgCO3 converts to insoluble MgF2", ro_note: "MgCO3 trece în MgF2 insolubil" },
        AnionSwap { metal: Mg, from_an: Co3, to_an: Po4, alkalis: NA_K, reversible: false, en_cond: WARM_EN, ro_cond: WARM_RO, en_note: "MgCO3 converts to insoluble Mg3(PO4)2", ro_note: "MgCO3 trece în Mg3(PO4)2 insolubil" },

        // ---- Transition-metal hydroxide / carbonate / oxalate -> sulfide or hydroxide ----
        AnionSwap { metal: Cu, from_an: Oh, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "sky-blue Cu(OH)2 blackens rapidly to CuS", ro_note: "Cu(OH)2 albastru-cer se înnegrește rapid la CuS" },
        AnionSwap { metal: Zn, from_an: Oh, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "gelatinous Zn(OH)2 converts to denser white ZnS", ro_note: "Zn(OH)2 gelatinos trece în ZnS alb mai dens" },
        AnionSwap { metal: Cd, from_an: Oh, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white Cd(OH)2 turns vivid yellow-orange CdS", ro_note: "Cd(OH)2 alb devine CdS galben-portocaliu viu" },
        AnionSwap { metal: Ni, from_an: Oh, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "apple-green Ni(OH)2 blackens to NiS", ro_note: "Ni(OH)2 verde-măr se înnegrește la NiS" },
        AnionSwap { metal: Co, from_an: Oh, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "pink-blue Co(OH)2 blackens to CoS", ro_note: "Co(OH)2 roz-albastru se înnegrește la CoS" },
        AnionSwap { metal: Fe2, from_an: Oh, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "pale green Fe(OH)2 blackens to FeS", ro_note: "Fe(OH)2 verde pal se înnegrește la FeS" },
        AnionSwap { metal: Pb, from_an: Oh, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white Pb(OH)2 blackens immediately to PbS", ro_note: "Pb(OH)2 alb se înnegrește imediat la PbS" },
        AnionSwap { metal: Cu, from_an: Co3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "turquoise CuCO3 blackens rapidly to CuS", ro_note: "CuCO3 turcoaz se înnegrește rapid la CuS" },
        AnionSwap { metal: Zn, from_an: Co3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "ZnCO3 converts to far less soluble ZnS", ro_note: "ZnCO3 trece în ZnS mult mai puțin solubil" },
        AnionSwap { metal: Cd, from_an: Co3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white CdCO3 turns bright yellow-orange CdS", ro_note: "CdCO3 alb devine CdS galben-portocaliu viu" },
        AnionSwap { metal: Co, from_an: Co3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "rose-violet CoCO3 blackens to CoS", ro_note: "CoCO3 roz-violet se înnegrește la CoS" },
        AnionSwap { metal: Ni, from_an: Co3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "pale green NiCO3 blackens to NiS", ro_note: "NiCO3 verde pal se înnegrește la NiS" },
        AnionSwap { metal: Mn, from_an: Co3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "pale pink MnCO3 shifts to salmon-pink MnS", ro_note: "MnCO3 roz pal trece în MnS roz-somon" },
        AnionSwap { metal: Fe2, from_an: Co3, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "gray-green FeCO3 blackens to FeS", ro_note: "FeCO3 cenușiu-verzui se înnegrește la FeS" },
        AnionSwap { metal: Cu, from_an: Co3, to_an: Oh, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "turquoise CuCO3 converts to sky-blue Cu(OH)2", ro_note: "CuCO3 turcoaz trece în Cu(OH)2 albastru-cer" },
        AnionSwap { metal: Ni, from_an: Co3, to_an: Oh, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "NiCO3 converts to flocculent apple-green Ni(OH)2", ro_note: "NiCO3 trece în Ni(OH)2 verde-măr floculent" },
        AnionSwap { metal: Co, from_an: Co3, to_an: Oh, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "CoCO3 converts to less soluble Co(OH)2", ro_note: "CoCO3 trece în Co(OH)2 mai puțin solubil" },
        AnionSwap { metal: Cd, from_an: Co3, to_an: Oh, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "CdCO3 converts to flocculent white Cd(OH)2", ro_note: "CdCO3 trece în Cd(OH)2 alb floculent" },
        AnionSwap { metal: Fe2, from_an: Co3, to_an: Oh, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "FeCO3 converts to pale dirty-green Fe(OH)2", ro_note: "FeCO3 trece în Fe(OH)2 verde pal murdar" },
        AnionSwap { metal: Cu, from_an: C2O4, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "pale blue CuC2O4 blackens to CuS", ro_note: "CuC2O4 albastru pal se înnegrește la CuS" },
        AnionSwap { metal: Cd, from_an: C2O4, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white CdC2O4 turns yellow-orange CdS", ro_note: "CdC2O4 alb devine CdS galben-portocaliu" },
        AnionSwap { metal: Zn, from_an: C2O4, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "ZnC2O4 converts to far less soluble ZnS", ro_note: "ZnC2O4 trece în ZnS mult mai puțin solubil" },

        // ---- Mercury(I/II) and Thallium(I) salt conversions ----
        AnionSwap { metal: Hg2, from_an: Cl, to_an: Br, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white calomel Hg2Cl2 converts to Hg2Br2", ro_note: "calomelul Hg2Cl2 alb trece în Hg2Br2" },
        AnionSwap { metal: Hg2, from_an: Cl, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white Hg2Cl2 shifts to yellow-green Hg2I2", ro_note: "Hg2Cl2 alb virează la Hg2I2 galben-verzui" },
        AnionSwap { metal: Hg2, from_an: Br, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Hg2Br2 converts to less soluble Hg2I2", ro_note: "Hg2Br2 trece în Hg2I2 mai puțin solubil" },
        AnionSwap { metal: Hg2, from_an: So4, to_an: Cl, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Hg2SO4 converts cleanly to calomel Hg2Cl2", ro_note: "Hg2SO4 trece curat în calomel Hg2Cl2" },
        AnionSwap { metal: Hg2, from_an: So4, to_an: Br, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Hg2SO4 converts to Hg2Br2", ro_note: "Hg2SO4 trece în Hg2Br2" },
        AnionSwap { metal: Hg2, from_an: So4, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "Hg2SO4 converts to yellow-green Hg2I2", ro_note: "Hg2SO4 trece în Hg2I2 galben-verzui" },
        AnionSwap { metal: Hg, from_an: I, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "scarlet HgI2 blackens immediately to HgS", ro_note: "HgI2 stacojiu se înnegrește imediat la HgS" },
        AnionSwap { metal: Hg, from_an: Scn, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white Hg(SCN)2 turns scarlet-red HgI2", ro_note: "Hg(SCN)2 alb devine HgI2 roșu-stacojiu" },
        AnionSwap { metal: Hg, from_an: Scn, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white Hg(SCN)2 blackens to HgS", ro_note: "Hg(SCN)2 alb se înnegrește la HgS" },
        AnionSwap { metal: Tl, from_an: Cl, to_an: Br, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white TlCl converts to pale yellow TlBr", ro_note: "TlCl alb trece în TlBr galben pal" },
        AnionSwap { metal: Tl, from_an: Cl, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white TlCl converts to bright yellow TlI", ro_note: "TlCl alb trece în TlI galben viu" },
        AnionSwap { metal: Tl, from_an: Cl, to_an: CrO4, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white TlCl turns bright yellow Tl2CrO4", ro_note: "TlCl alb devine Tl2CrO4 galben viu" },
        AnionSwap { metal: Tl, from_an: Cl, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "white TlCl turns brown-black Tl2S", ro_note: "TlCl alb devine Tl2S brun-negru" },
        AnionSwap { metal: Tl, from_an: Br, to_an: I, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "pale yellow TlBr converts to bright yellow TlI", ro_note: "TlBr galben pal trece în TlI galben viu" },
        AnionSwap { metal: Tl, from_an: Br, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "TlBr turns brown-black Tl2S", ro_note: "TlBr devine Tl2S brun-negru" },
        AnionSwap { metal: Tl, from_an: I, to_an: S, alkalis: NA_K, reversible: false, en_cond: STIR_EN, ro_cond: STIR_RO, en_note: "yellow TlI turns brown-black Tl2S", ro_note: "TlI galben devine Tl2S brun-negru" },
    ];

    for sw in anion_swaps {
        let mi = sw.metal.info();
        let fai = sw.from_an.info();
        let tai = sw.to_an.info();
        let s1_f = salt_formula(mi, fai);
        let s1_en = salt_name_en(mi, fai);
        let s1_ro = salt_name_ro(mi, fai);
        let p1_f = salt_formula(mi, tai);
        let p1_en = salt_name_en(mi, tai);
        let p1_ro = salt_name_ro(mi, tai);

        for &alk in sw.alkalis {
            if !is_byproduct_soluble(alk, sw.from_an) {
                continue;
            }
            let ai = alk.info();
            let r2_f = salt_formula(ai, tai);
            let r2_en = salt_name_en(ai, tai);
            let r2_ro = salt_name_ro(ai, tai);
            let byp_f = salt_formula(ai, fai);
            let byp_en = salt_name_en(ai, fai);
            let byp_ro = salt_name_ro(ai, fai);

            em.push(GenReaction {
                id: format!("gen_ppt_dd_{}{}_{}{}", mi.tag, fai.tag, ai.tag, tai.tag),
                name: format!(
                    "{} + {} ({} → {} conversion)",
                    cap_first(&s1_en),
                    cap_first(&r2_en),
                    s1_f,
                    p1_f
                ),
                ro_name: format!(
                    "{} + {} (conversie {} → {})",
                    cap_first(&s1_ro),
                    cap_first(&r2_ro),
                    s1_f,
                    p1_f
                ),
                category: ReactionCategory::DoubleDisplacement,
                reactants: vec![(s1_f.clone(), "s"), (r2_f, "aq")],
                products: vec![(p1_f.clone(), "s"), (byp_f.clone(), "aq")],
                reversible: sw.reversible,
                conditions: sw.en_cond.to_owned(),
                ro_conditions: sw.ro_cond.to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Solid-salt metathesis: {}; {} ({}) forms as aqueous {} ({}) enters solution.",
                    sw.en_note, p1_en, p1_f, byp_en, byp_f
                ),
                ro_observations: format!(
                    "Metateză sare solidă: {}; se formează {} ({}), iar în soluție trece {} ({}).",
                    sw.ro_note, p1_ro, p1_f, byp_ro, byp_f
                ),
            });
        }
    }

    // ---- Cation-exchange solid conversions (strictly downhill in Ksp) ----
    let cation_swaps: &[CationSwap] = &[
        // Sulfides: MnS > FeS > ZnS > CdS > PbS > CuS > Ag2S > HgS
        CationSwap { from_metal: Mn, to_metal: Fe2, solid_an: S, sol_ans: &[So4, Cl], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Mn, to_metal: Zn, solid_an: S, sol_ans: &[So4, Cl], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Mn, to_metal: Cd, solid_an: S, sol_ans: &[So4, Cl], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Mn, to_metal: Cu, solid_an: S, sol_ans: &[So4, Cl], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Mn, to_metal: Pb, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Mn, to_metal: Ag, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Fe2, to_metal: Cd, solid_an: S, sol_ans: &[So4, Cl], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Fe2, to_metal: Cu, solid_an: S, sol_ans: &[So4, Cl], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Fe2, to_metal: Pb, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Fe2, to_metal: Ag, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Fe2, to_metal: Hg, solid_an: S, sol_ans: &[Cl], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Zn, to_metal: Cd, solid_an: S, sol_ans: &[So4, Cl, No3], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Zn, to_metal: Cu, solid_an: S, sol_ans: &[So4, Cl, No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Zn, to_metal: Pb, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Zn, to_metal: Ag, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Zn, to_metal: Hg, solid_an: S, sol_ans: &[Cl, No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Cd, to_metal: Cu, solid_an: S, sol_ans: &[So4, Cl, No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Cd, to_metal: Ag, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Cd, to_metal: Hg, solid_an: S, sol_ans: &[Cl, No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Pb, to_metal: Cu, solid_an: S, sol_ans: &[No3], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Pb, to_metal: Ag, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },
        CationSwap { from_metal: Pb, to_metal: Hg, solid_an: S, sol_ans: &[No3], en_cond: STIR_EN, ro_cond: STIR_RO },

        // Halides: PbX2 -> AgX (soluble Pb(NO3)2 byproduct)
        CationSwap { from_metal: Pb, to_metal: Ag, solid_an: Cl, sol_ans: &[No3], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Pb, to_metal: Ag, solid_an: Br, sol_ans: &[No3], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Pb, to_metal: Ag, solid_an: I, sol_ans: &[No3], en_cond: WARM_EN, ro_cond: WARM_RO },

        // Sulfates: CaSO4 / SrSO4 -> BaSO4 (soluble Ca/Sr halide/nitrate byproduct)
        CationSwap { from_metal: Ca, to_metal: Ba, solid_an: So4, sol_ans: &[Cl, No3], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Sr, to_metal: Ba, solid_an: So4, sol_ans: &[Cl, No3], en_cond: WARM_EN, ro_cond: WARM_RO },

        // Carbonates & oxalates: CaCO3 -> PbCO3 / CdCO3 / ZnCO3 / MnCO3 / CoCO3; CaC2O4 -> PbC2O4
        CationSwap { from_metal: Ca, to_metal: Pb, solid_an: Co3, sol_ans: &[No3], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Ca, to_metal: Cd, solid_an: Co3, sol_ans: &[No3, Cl], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Ca, to_metal: Zn, solid_an: Co3, sol_ans: &[No3, Cl], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Ca, to_metal: Mn, solid_an: Co3, sol_ans: &[No3, Cl], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Ca, to_metal: Co, solid_an: Co3, sol_ans: &[No3, Cl], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Ca, to_metal: Pb, solid_an: C2O4, sol_ans: &[No3], en_cond: WARM_EN, ro_cond: WARM_RO },

        // Hydroxides: Mg(OH)2 (Ksp 5.6e-12) -> much less soluble transition-metal/Al/Cr hydroxides
        CationSwap { from_metal: Mg, to_metal: Cu, solid_an: Oh, sol_ans: &[So4, Cl, No3], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Mg, to_metal: Zn, solid_an: Oh, sol_ans: &[So4, Cl], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Mg, to_metal: Ni, solid_an: Oh, sol_ans: &[So4, Cl], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Mg, to_metal: Co, solid_an: Oh, sol_ans: &[So4, Cl], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Mg, to_metal: Fe2, solid_an: Oh, sol_ans: &[So4, Cl], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Mg, to_metal: Fe3, solid_an: Oh, sol_ans: &[Cl, No3], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Mg, to_metal: Al, solid_an: Oh, sol_ans: &[Cl, So4], en_cond: WARM_EN, ro_cond: WARM_RO },
        CationSwap { from_metal: Mg, to_metal: Cr, solid_an: Oh, sol_ans: &[Cl, So4], en_cond: WARM_EN, ro_cond: WARM_RO },
    ];

    for cs in cation_swaps {
        let m1 = cs.from_metal.info();
        let m2 = cs.to_metal.info();
        let sai = cs.solid_an.info();
        let s1_f = salt_formula(m1, sai);
        let s1_en = salt_name_en(m1, sai);
        let s1_ro = salt_name_ro(m1, sai);
        let p1_f = salt_formula(m2, sai);
        let p1_en = salt_name_en(m2, sai);
        let p1_ro = salt_name_ro(m2, sai);
        let p1_spec = precip_spec(cs.to_metal, cs.solid_an).unwrap();

        for &sol_an in cs.sol_ans {
            let lai = sol_an.info();
            let r2_f = salt_formula(m2, lai);
            let r2_en = salt_name_en(m2, lai);
            let r2_ro = salt_name_ro(m2, lai);
            let byp_f = salt_formula(m1, lai);
            let byp_en = salt_name_en(m1, lai);
            let byp_ro = salt_name_ro(m1, lai);

            em.push(GenReaction {
                id: format!("gen_ppt_dd_cx_{}{}_{}{}", m1.tag, sai.tag, m2.tag, lai.tag),
                name: format!(
                    "{} + {} ({} → {} exchange)",
                    cap_first(&s1_en),
                    cap_first(&r2_en),
                    s1_f,
                    p1_f
                ),
                ro_name: format!(
                    "{} + {} (schimb {} → {})",
                    cap_first(&s1_ro),
                    cap_first(&r2_ro),
                    s1_f,
                    p1_f
                ),
                category: ReactionCategory::DoubleDisplacement,
                reactants: vec![(s1_f.clone(), "s"), (r2_f, "aq")],
                products: vec![(p1_f.clone(), "s"), (byp_f.clone(), "aq")],
                reversible: false,
                conditions: cs.en_cond.to_owned(),
                ro_conditions: cs.ro_cond.to_owned(),
                dh_kj_mol: None,
                observations: format!(
                    "Cation-exchange metathesis: {} ({}) converts into less soluble {} {} ({}), releasing aqueous {} ({}).",
                    s1_en, s1_f, p1_spec.en_color, p1_en, p1_f, byp_en, byp_f
                ),
                ro_observations: format!(
                    "Metateză cu schimb de cationi: {} ({}) trece în precipitatul {} de {} ({}) mai greu solubil, eliberând {} ({}) în soluție.",
                    s1_ro, s1_f, p1_spec.ro_color, p1_ro, p1_f, byp_ro, byp_f
                ),
            });
        }
    }
}

/// Generates chemically authentic aqueous precipitation, double-precipitate,
/// and solid-salt metathesis / double-displacement reactions (EN + RO).
pub fn generate() -> Vec<GenReaction> {
    let mut em = Emitter::new();
    emit_standard_precipitations(&mut em);
    emit_special_single_precipitations(&mut em);
    emit_double_precipitations(&mut em);
    emit_metathesis_conversions(&mut em);
    em.out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn precip_batch_is_valid_and_authentic() {
        let items = generate();
        crate::rxn_gen::assert_valid_batch("precip", &items, 1100);

        let mut ppt_count = 0usize;
        let mut dd_count = 0usize;
        for g in &items {
            assert!(
                g.id.starts_with("gen_ppt_"),
                "unexpected id prefix: {}",
                g.id
            );
            match g.category {
                ReactionCategory::Precipitation => ppt_count += 1,
                ReactionCategory::DoubleDisplacement => dd_count += 1,
                other => panic!("unexpected category {other:?} for {}", g.id),
            }
            for (f, ph) in g.reactants.iter().chain(g.products.iter()) {
                assert_ne!(
                    *ph, "g",
                    "gas phase not allowed in precip/metathesis: {} ({})",
                    g.id, f
                );
            }
            // Ensure proper Romanian comma-below diacritics (no cedilla typos)
            for s in [&g.ro_name, &g.ro_conditions, &g.ro_observations] {
                assert!(
                    !s.contains('ş') && !s.contains('ţ') && !s.contains('Ş') && !s.contains('Ţ'),
                    "cedilla diacritic found in '{}': {}",
                    g.id,
                    s
                );
            }
        }
        assert!(ppt_count >= 1000, "expected >=1000 Precipitation, got {ppt_count}");
        assert!(dd_count >= 150, "expected >=150 DoubleDisplacement, got {dd_count}");

        // Check net-new count against curated REACTIONS
        let curated_sigs: HashSet<_> = crate::reactions::REACTIONS
            .iter()
            .map(|r| crate::rxn_gen::eq_signature(r.reactants, r.products))
            .collect();
        let net_new = items
            .iter()
            .filter(|g| !curated_sigs.contains(&eq_signature_owned(&g.reactants, &g.products)))
            .count();
        assert!(
            net_new >= 1100,
            "expected >=1100 net-new reactions after curated dedup, got {net_new}"
        );
        eprintln!(
            "rxn_gen_precip: total={} (Precipitation={}, DoubleDisplacement={}, net_new_vs_curated={})",
            items.len(),
            ppt_count,
            dd_count,
            net_new
        );
    }
}
