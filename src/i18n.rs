use std::collections::HashMap;
use std::sync::OnceLock;

use crate::elements::{self, Element, ElementCategory};
use crate::engine::{SpeciesStatus, ThermoSource};
use crate::llm::LlmPhase;
use crate::types::{AcidBase, Phase, ReactionCategory, ReactionDef, Solubility, Substance, SubstanceCategory};
use crate::{
    ro_elements, ro_reactions, ro_sub_core_a, ro_sub_core_b, ro_sub_salts_a, ro_sub_salts_b,
    ro_sub_solutions,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Ro,
}

type Triplet = (&'static str, &'static str, &'static str);

static SUB_RO: OnceLock<HashMap<&'static str, Triplet>> = OnceLock::new();
static RXN_RO: OnceLock<HashMap<&'static str, Triplet>> = OnceLock::new();

fn sub_ro_map() -> &'static HashMap<&'static str, Triplet> {
    SUB_RO.get_or_init(|| {
        let mut map = HashMap::with_capacity(1300);
        for slice in [
            ro_sub_core_a::ENTRIES,
            ro_sub_core_b::ENTRIES,
            ro_sub_salts_a::ENTRIES,
            ro_sub_salts_b::ENTRIES,
            ro_sub_solutions::ENTRIES,
        ] {
            for &(id, name, aliases, notes) in slice {
                map.insert(id, (name, aliases, notes));
            }
        }
        map
    })
}

fn rxn_ro_map() -> &'static HashMap<&'static str, Triplet> {
    RXN_RO.get_or_init(|| {
        let mut map = HashMap::with_capacity(360);
        for &(id, name, conditions, observations) in ro_reactions::ENTRIES {
            map.insert(id, (name, conditions, observations));
        }
        map
    })
}

pub fn substance_ro_raw(id: &str) -> Option<Triplet> {
    sub_ro_map().get(id).copied()
}

pub fn reaction_ro_raw(id: &str) -> Option<Triplet> {
    rxn_ro_map()
        .get(id)
        .copied()
        .or_else(|| crate::reactions::generated_ro_raw(id))
}

/// Official Romanian names ordered strictly by atomic number Z = 1..=118.
const ELEMENT_NAMES_RO: [&str; 118] = [
    "Hidrogen", "Heliu", "Litiu", "Beriliu", "Bor", "Carbon", "Azot", "Oxigen", "Fluor", "Neon",
    "Sodiu", "Magneziu", "Aluminiu", "Siliciu", "Fosfor", "Sulf", "Clor", "Argon", "Potasiu", "Calciu",
    "Scandiu", "Titan", "Vanadiu", "Crom", "Mangan", "Fier", "Cobalt", "Nichel", "Cupru", "Zinc",
    "Galiu", "Germaniu", "Arsen", "Seleniu", "Brom", "Kripton", "Rubidiu", "Stronțiu", "Ytriu", "Zirconiu",
    "Niobiu", "Molibden", "Technețiu", "Ruteniu", "Rodiu", "Paladiu", "Argint", "Cadmiu", "Indiu", "Staniu",
    "Stibiu", "Telur", "Iod", "Xenon", "Cesiu", "Bariu", "Lantan", "Ceriu", "Praseodim", "Neodim",
    "Promețiu", "Samariu", "Europiu", "Gadoliniu", "Terbiu", "Disprosiu", "Holmiu", "Erbiu", "Tuliu", "Yterbiu",
    "Lutețiu", "Hafniu", "Tantal", "Wolfram", "Reniu", "Osmiu", "Iridiu", "Platină", "Aur", "Mercur",
    "Taliu", "Plumb", "Bismut", "Poloniu", "Astatin", "Radon", "Franciu", "Radiu", "Actiniu", "Thoriu",
    "Protactiniu", "Uraniu", "Neptuniu", "Plutoniu", "Americiu", "Curiu", "Berkeliu", "Californiu", "Einsteiniu", "Fermiu",
    "Mendeleviu", "Nobeliu", "Lawrenciu", "Rutherfordiu", "Dubniu", "Seaborgiu", "Bohriu", "Hassiu", "Meitneriu", "Darmstadtiu",
    "Roentgeniu", "Coperniciu", "Nihoniu", "Fleroviu", "Moscoviu", "Livermoriu", "Tennessin", "Oganeson",
];

impl Lang {
    pub fn toggle(self) -> Self {
        match self {
            Self::En => Self::Ro,
            Self::Ro => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::Ro => "RO",
        }
    }

    #[inline]
    pub fn pick<'a>(self, en: &'a str, ro: &'a str) -> &'a str {
        match self {
            Self::En => en,
            Self::Ro => ro,
        }
    }

    pub fn phase(self, p: Phase) -> &'static str {
        match (self, p) {
            (Self::En, _) => p.label(),
            (Self::Ro, Phase::Solid) => "Solid",
            (Self::Ro, Phase::Liquid) => "Lichid",
            (Self::Ro, Phase::Gas) => "Gaz",
            (Self::Ro, Phase::Aqueous) => "Apos",
            (Self::Ro, Phase::Unknown) => "Necunoscut",
        }
    }

    pub fn element_cat(self, c: ElementCategory) -> &'static str {
        match (self, c) {
            (Self::En, _) => c.label(),
            (Self::Ro, ElementCategory::AlkaliMetal) => "Metale alcaline",
            (Self::Ro, ElementCategory::AlkalineEarth) => "Metale alcalino-pământoase",
            (Self::Ro, ElementCategory::TransitionMetal) => "Metale de tranziție",
            (Self::Ro, ElementCategory::PostTransition) => "Metale post-tranziție",
            (Self::Ro, ElementCategory::Metalloid) => "Metaloizi",
            (Self::Ro, ElementCategory::ReactiveNonmetal) => "Nemetale reactive",
            (Self::Ro, ElementCategory::Halogen) => "Halogeni",
            (Self::Ro, ElementCategory::NobleGas) => "Gaze nobile",
            (Self::Ro, ElementCategory::Lanthanide) => "Lantanide",
            (Self::Ro, ElementCategory::Actinide) => "Actinide",
        }
    }

    pub fn element_cat_short(self, c: ElementCategory) -> &'static str {
        match (self, c) {
            (Self::En, _) => c.short_label(),
            (Self::Ro, ElementCategory::AlkaliMetal) => "Alcaline",
            (Self::Ro, ElementCategory::AlkalineEarth) => "Alc.-păm.",
            (Self::Ro, ElementCategory::TransitionMetal) => "Tranziție",
            (Self::Ro, ElementCategory::PostTransition) => "Post-tranz.",
            (Self::Ro, ElementCategory::Metalloid) => "Metaloizi",
            (Self::Ro, ElementCategory::ReactiveNonmetal) => "Nemetale",
            (Self::Ro, ElementCategory::Halogen) => "Halogeni",
            (Self::Ro, ElementCategory::NobleGas) => "Gaze nobile",
            (Self::Ro, ElementCategory::Lanthanide) => "Lantanide",
            (Self::Ro, ElementCategory::Actinide) => "Actinide",
        }
    }

    pub fn substance_cat(self, c: SubstanceCategory) -> &'static str {
        match (self, c) {
            (Self::En, _) => c.label(),
            (Self::Ro, SubstanceCategory::Allotrope) => "Elementare",
            (Self::Ro, SubstanceCategory::Acid) => "Acizi",
            (Self::Ro, SubstanceCategory::Base) => "Baze",
            (Self::Ro, SubstanceCategory::Oxide) => "Oxizi",
            (Self::Ro, SubstanceCategory::Salt) => "Săruri",
            (Self::Ro, SubstanceCategory::Hydrate) => "Hidrați",
            (Self::Ro, SubstanceCategory::Organic) => "Organice",
            (Self::Ro, SubstanceCategory::Solution) => "Soluții",
            (Self::Ro, SubstanceCategory::Buffer) => "Tampoane",
            (Self::Ro, SubstanceCategory::Indicator) => "Indicatori",
            (Self::Ro, SubstanceCategory::Ion) => "Ioni",
            (Self::Ro, SubstanceCategory::Complex) => "Complecși",
        }
    }

    pub fn reaction_cat(self, c: ReactionCategory) -> &'static str {
        match (self, c) {
            (Self::En, _) => c.label(),
            (Self::Ro, ReactionCategory::AcidBase) => "Acid-bază",
            (Self::Ro, ReactionCategory::Precipitation) => "Precipitare",
            (Self::Ro, ReactionCategory::SingleDisplacement) => "Subst. simplă",
            (Self::Ro, ReactionCategory::DoubleDisplacement) => "Schimb dublu",
            (Self::Ro, ReactionCategory::Synthesis) => "Sinteză",
            (Self::Ro, ReactionCategory::Decomposition) => "Descompunere",
            (Self::Ro, ReactionCategory::Combustion) => "Ardere",
            (Self::Ro, ReactionCategory::Redox) => "Redox",
            (Self::Ro, ReactionCategory::GasEvolution) => "Degajare gaz",
            (Self::Ro, ReactionCategory::Thermal) => "Termică",
            (Self::Ro, ReactionCategory::Hydrolysis) => "Hidroliză",
            (Self::Ro, ReactionCategory::Complexation) => "Complexare",
            (Self::Ro, ReactionCategory::Organic) => "Organică",
            (Self::Ro, ReactionCategory::Ionic) => "Ionică / Semi",
        }
    }

    pub fn solubility(self, s: Solubility) -> &'static str {
        match (self, s) {
            (Self::En, _) => s.label(),
            (Self::Ro, Solubility::Soluble) => "Solubil",
            (Self::Ro, Solubility::SlightlySoluble) => "Puțin solubil",
            (Self::Ro, Solubility::Insoluble) => "Insolubil",
            (Self::Ro, Solubility::Miscible) => "Miscibil",
            (Self::Ro, Solubility::ReactsWithWater) => "Reacț. cu H2O",
            (Self::Ro, Solubility::GasSoluble) => "Gaz solubil",
            (Self::Ro, Solubility::GasLow) => "Gaz puțin sol.",
            (Self::Ro, Solubility::NotApplicable) => "—",
        }
    }

    pub fn acid_base(self, ab: AcidBase) -> String {
        match (self, ab) {
            (Self::En, _) => ab.describe(),
            (Self::Ro, AcidBase::Neutral) => "Neutru".to_owned(),
            (Self::Ro, AcidBase::StrongAcid(1)) => "Acid tare monoprotic".to_owned(),
            (Self::Ro, AcidBase::StrongAcid(n)) => format!("Acid tare ({n} H+)"),
            (Self::Ro, AcidBase::WeakAcid(pka)) => format!("Acid slab (pKa {pka:.2})"),
            (Self::Ro, AcidBase::StrongBase(1)) => "Bază tare monobazică".to_owned(),
            (Self::Ro, AcidBase::StrongBase(n)) => format!("Bază tare ({n} OH-)"),
            (Self::Ro, AcidBase::WeakBase(pkb)) => format!("Bază slabă (pKb {pkb:.2})"),
            (Self::Ro, AcidBase::Amphoteric) => "Amfoter".to_owned(),
            (Self::Ro, AcidBase::Buffer(ph)) => format!("Tampon (pH ~{ph:.2})"),
        }
    }

    pub fn thermo_source(self, t: ThermoSource) -> &'static str {
        match (self, t) {
            (Self::En, ThermoSource::HessLaw) => "Hess's law",
            (Self::En, ThermoSource::CuratedReaction) => "Ref value",
            (Self::En, ThermoSource::Unavailable) => "Unavailable",
            (Self::Ro, ThermoSource::HessLaw) => "Legea lui Hess",
            (Self::Ro, ThermoSource::CuratedReaction) => "Valoare ref.",
            (Self::Ro, ThermoSource::Unavailable) => "Indisponibil",
        }
    }

    pub fn species_status(self, s: SpeciesStatus) -> &'static str {
        match (self, s) {
            (Self::En, SpeciesStatus::Limiting) => "LIMITING",
            (Self::En, SpeciesStatus::Stoichiometric) => "STOICH",
            (Self::En, SpeciesStatus::Excess) => "EXCESS",
            (Self::En, SpeciesStatus::Product) => "PRODUCT",
            (Self::En, SpeciesStatus::MissingInput) => "MISSING",
            (Self::Ro, SpeciesStatus::Limiting) => "LIMITANT",
            (Self::Ro, SpeciesStatus::Stoichiometric) => "STOECH.",
            (Self::Ro, SpeciesStatus::Excess) => "EXCES",
            (Self::Ro, SpeciesStatus::Product) => "PRODUS",
            (Self::Ro, SpeciesStatus::MissingInput) => "LIPSĂ",
        }
    }

    pub fn element_name(self, el: &Element) -> &'static str {
        match self {
            Self::En => el.name,
            Self::Ro => element_name_ro(el.number).unwrap_or(el.name),
        }
    }

    pub fn element_summary(self, el: &Element) -> &'static str {
        match self {
            Self::En => el.summary,
            Self::Ro => el
                .number
                .checked_sub(1)
                .and_then(|i| ro_elements::SUMMARIES.get(i as usize).copied())
                .unwrap_or(el.summary),
        }
    }

    pub fn element_name_by_symbol<'a>(self, sym: &str, fallback: &'a str) -> &'a str {
        match self {
            Self::En => fallback,
            Self::Ro => elements::by_symbol(sym)
                .and_then(|el| element_name_ro(el.number))
                .unwrap_or(fallback),
        }
    }

    pub fn substance_name<'a>(self, s: &'a Substance) -> &'a str {
        match self {
            Self::En => &s.name,
            Self::Ro => {
                if s.is_community {
                    &s.name
                } else {
                    substance_ro_raw(&s.id).map(|t| t.0).unwrap_or(&s.name)
                }
            }
        }
    }

    pub fn substance_aliases<'a>(self, s: &'a Substance) -> &'a str {
        match self {
            Self::En => &s.aliases,
            Self::Ro => {
                if s.is_community {
                    &s.aliases
                } else {
                    substance_ro_raw(&s.id).map(|t| t.1).unwrap_or(&s.aliases)
                }
            }
        }
    }

    pub fn substance_notes<'a>(self, s: &'a Substance) -> &'a str {
        match self {
            Self::En => &s.notes,
            Self::Ro => {
                if s.is_community {
                    &s.notes
                } else {
                    substance_ro_raw(&s.id).map(|t| t.2).unwrap_or(&s.notes)
                }
            }
        }
    }

    pub fn reaction_name(self, r: &ReactionDef) -> &'static str {
        match self {
            Self::En => r.name,
            Self::Ro => reaction_ro_raw(r.id).map(|t| t.0).unwrap_or(r.name),
        }
    }

    pub fn reaction_conditions(self, r: &ReactionDef) -> &'static str {
        match self {
            Self::En => r.conditions,
            Self::Ro => reaction_ro_raw(r.id).map(|t| t.1).unwrap_or(r.conditions),
        }
    }

    pub fn reaction_observations(self, r: &ReactionDef) -> &'static str {
        match self {
            Self::En => r.observations,
            Self::Ro => reaction_ro_raw(r.id).map(|t| t.2).unwrap_or(r.observations),
        }
    }

    pub fn discovery<'a>(self, raw: &'a str) -> &'a str {
        match (self, raw) {
            (Self::Ro, "Ancient") => "Antichitate",
            (Self::Ro, "Prehistoric") => "Preistorie",
            _ => raw,
        }
    }

    pub fn hazards(self, raw: &str) -> String {
        if self == Self::En || raw.is_empty() {
            return raw.to_owned();
        }
        raw.split(',')
            .map(|tok| match tok.trim() {
                "Asphyxiant" => "Asfixiant",
                "Carcinogen" => "Cancerigen",
                "Combustible" => "Combustibil",
                "Corrosive" => "Coroziv",
                "Environmental" => "Pericol mediu",
                "Explosive" => "Exploziv",
                "Fatal" => "Letal",
                "Flammable" => "Inflamabil",
                "Harmful" => "Nociv",
                "Irritant" => "Iritant",
                "Oxidizer" => "Oxidant",
                "Ozone-depleting" => "Afectează ozonul",
                "Peroxide-former" => "Formează peroxizi",
                "Pyrophoric" => "Piroforic",
                "Radioactive" => "Radioactiv",
                "Reproductive toxin" => "Toxic reproductiv",
                "Self-heating" => "Autoîncălzire",
                "Sensitizer" => "Sensibilizant",
                "Toxic" => "Toxic",
                "Water-reactive" => "Reacț. cu apa",
                other => other,
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub fn llm_phase_text(self, phase: &LlmPhase) -> String {
        match (self, phase) {
            (Self::En, LlmPhase::NotDownloaded) => "Not downloaded".to_owned(),
            (Self::Ro, LlmPhase::NotDownloaded) => "Nedescărcat".to_owned(),
            (Self::En, LlmPhase::Ready) => "Ready".to_owned(),
            (Self::Ro, LlmPhase::Ready) => "Pregătit".to_owned(),
            (Self::En, LlmPhase::Downloading { downloaded, total, .. }) if *total > 0 => {
                let pct = (*downloaded as f64 / *total as f64 * 100.0).clamp(0.0, 100.0);
                format!("Downloading {pct:.0}%")
            }
            (Self::Ro, LlmPhase::Downloading { downloaded, total, .. }) if *total > 0 => {
                let pct = (*downloaded as f64 / *total as f64 * 100.0).clamp(0.0, 100.0);
                format!("Descărcare {pct:.0}%")
            }
            (Self::En, LlmPhase::Downloading { downloaded, .. }) => {
                format!("Downloading {:.1} MB", *downloaded as f64 / 1_048_576.0)
            }
            (Self::Ro, LlmPhase::Downloading { downloaded, .. }) => {
                format!("Descărcare {:.1} MB", *downloaded as f64 / 1_048_576.0)
            }
            (Self::En, LlmPhase::Loading) => "Loading model…".to_owned(),
            (Self::Ro, LlmPhase::Loading) => "Se încarcă modelul…".to_owned(),
            (Self::En, LlmPhase::Generating { tokens: 0 }) => "Generating…".to_owned(),
            (Self::Ro, LlmPhase::Generating { tokens: 0 }) => "Se generează…".to_owned(),
            (Self::En, LlmPhase::Generating { tokens }) => format!("Generating ({tokens} tok)"),
            (Self::Ro, LlmPhase::Generating { tokens }) => format!("Se generează ({tokens} tok)"),
            (Self::En, LlmPhase::Error(_)) => "Error".to_owned(),
            (Self::Ro, LlmPhase::Error(_)) => "Eroare".to_owned(),
        }
    }

    pub fn engine_msg(self, msg: &str) -> String {
        if self == Self::En {
            return msg.to_owned();
        }
        // Handle exact static diagnostics from `engine.rs`.
        let exact = match msg {
            "Ion charge magnitude must be greater than zero." => {
                Some("Valoarea sarcinii ionice trebuie să fie mai mare ca zero.")
            }
            "Stoichiometric counts and multipliers must be greater than zero." => {
                Some("Indicii și coeficienții stoechiometrici trebuie să fie mai mari ca zero.")
            }
            "Unexpected digit not following an element or closing bracket." => {
                Some("Cifră neașteptată care nu urmează după un element sau o paranteză închisă.")
            }
            "Formula cannot be empty." => Some("Formula nu poate fi goală."),
            "Formula may contain at most one '^' charge specifier." => {
                Some("Formula poate conține cel mult un separator de sarcină '^'.")
            }
            "Missing chemical formula before charge specifier." => {
                Some("Lipsește formula chimică înainte de sarcina ionică.")
            }
            "Use caret notation for multi-charge ions (e.g. Fe^2+, SO4^2-)." => {
                Some("Folosește notația cu '^' pentru ioni multivalenți (ex. Fe^2+, SO4^2-).")
            }
            "Empty hydrate or salt component around '.'." => {
                Some("Componentă de hidrat sau sare goală lângă '.'.")
            }
            "Equation must contain exactly one reaction arrow." => {
                Some("Ecuația trebuie să conțină exact o săgeată de reacție.")
            }
            "Both sides of the reaction equation must contain at least one species." => {
                Some("Ambele părți ale ecuației trebuie să conțină cel puțin o specie.")
            }
            "Empty species next to '+' separator." => Some("Specie goală lângă separatorul '+'."),
            "Trailing '+' with missing species." => Some("Semn '+' final fără specie."),
            "Empty reaction species." => Some("Specie de reacție goală."),
            "Division by zero in stoichiometry solver." => {
                Some("Împărțire la zero în rezolvarea stoechiometrică.")
            }
            "Division by zero during stoichiometry row reduction." => {
                Some("Împărțire la zero în timpul reducerii Gauss-Jordan.")
            }
            "Cannot balance equation — no non-zero stoichiometric solution exists (check formulas and charges)." => {
                Some("Ecuația nu poate fi egalată — nu există soluție stoechiometrică nenulă (verifică formulele și sarcinile).")
            }
            "Failed to extract positive coefficients." => {
                Some("Nu s-au putut extrage coeficienți pozitivi.")
            }
            "Internal verification failed: zero reactant coefficient." => {
                Some("Verificare internă eșuată: coeficient nul pentru reactant.")
            }
            "Internal verification failed: zero product coefficient." => {
                Some("Verificare internă eșuată: coeficient nul pentru produs.")
            }
            "Internal stoichiometry verification failed (conservation mismatch)." => {
                Some("Verificare internă eșuată (conservarea atomilor/sarcinii nu coincide).")
            }
            "Leave exactly one of C1, V1, C2, or V2 blank to solve." => {
                Some("Lasă exact unul dintre C1, V1, C2 sau V2 necompletat.")
            }
            "Provide at least one element and mass/percentage." => {
                Some("Introdu cel puțin un element și masa sau procentul.")
            }
            "Element mole amounts must be positive." => {
                Some("Cantitățile în moli ale elementelor trebuie să fie pozitive.")
            }
            "Element ratio is too extreme to express as a small integer formula." => {
                Some("Raportul elementelor este prea extrem pentru o formulă cu indici mici.")
            }
            "Molecular formula multiplier overflow." => {
                Some("Multiplicatorul formulei moleculare depășește limita.")
            }
            _ => None,
        };
        if let Some(t) = exact {
            return t.to_owned();
        }
        // Template diagnostics with interpolated formulas/values.
        if let Some(rest) = msg.strip_prefix("Invalid reactant '") {
            if let Some((f, e)) = rest.split_once("': ") {
                return format!("Reactant invalid '{f}': {}", self.engine_msg(e));
            }
        }
        if let Some(rest) = msg.strip_prefix("Invalid product '") {
            if let Some((f, e)) = rest.split_once("': ") {
                return format!("Produs invalid '{f}': {}", self.engine_msg(e));
            }
        }
        if let Some(inner) = msg.strip_prefix("Duplicate reactant '").and_then(|s| s.strip_suffix("' on the same side of the equation.")) {
            return format!("Reactant duplicat '{inner}' în aceeași parte a ecuației.");
        }
        if let Some(inner) = msg.strip_prefix("Duplicate product '").and_then(|s| s.strip_suffix("' on the same side of the equation.")) {
            return format!("Produs duplicat '{inner}' în aceeași parte a ecuației.");
        }
        if let Some(inner) = msg.strip_prefix("Unknown element symbol '").and_then(|s| s.strip_suffix("'.")) {
            return format!("Simbol de element necunoscut '{inner}'.");
        }
        if let Some(inner) = msg.strip_prefix("Invalid ion charge suffix '").and_then(|s| s.strip_suffix("'.")) {
            return format!("Sufix de sarcină ionică invalid '{inner}'.");
        }
        if let Some(inner) = msg.strip_prefix("Empty bracket group '").and_then(|s| s.strip_suffix("'.")) {
            return format!("Grup de paranteze gol '{inner}'.");
        }
        if let Some(inner) = msg.strip_prefix("Unmatched closing bracket '").and_then(|s| s.strip_suffix("'.")) {
            return format!("Paranteză închisă fără pereche '{inner}'.");
        }
        if let Some(inner) = msg.strip_prefix("Unclosed bracket; expected '").and_then(|s| s.strip_suffix("'.")) {
            return format!("Paranteză neînchisă; se aștepta '{inner}'.");
        }
        if let Some(inner) = msg.strip_prefix("Unexpected lowercase letter '").and_then(|s| s.strip_suffix("' — element symbols must start with an uppercase letter.")) {
            return format!("Literă mică neașteptată '{inner}' — simbolurile elementelor încep cu majusculă.");
        }
        if let Some(inner) = msg.strip_prefix("Unexpected character '").and_then(|s| s.strip_suffix("' in formula.")) {
            return format!("Caracter neașteptat '{inner}' în formulă.");
        }
        if let Some(inner) = msg.strip_prefix("Missing element symbols in component '").and_then(|s| s.strip_suffix("'.")) {
            return format!("Lipsesc simbolurile elementelor în componenta '{inner}'.");
        }
        if let Some(inner) = msg.strip_prefix("Cannot balance equation — elements ").and_then(|s| s.strip_suffix('.')) {
            return format!("Ecuația nu poate fi egalată — elemente {}.", translate_one_sided(inner));
        }
        if let Some(inner) = msg.strip_prefix("No molarity or density for ").and_then(|s| s.strip_suffix("; enter g or mol")) {
            return format!("Nu există molaritate sau densitate pentru {inner}; introdu g sau mol.");
        }
        if let Some(inner) = msg.strip_prefix("Invalid amount for ").and_then(|s| s.strip_suffix("; enter a non-negative number.")) {
            return format!("Cantitate invalidă pentru {inner}; introdu un număr nenegativ.");
        }
        if let Some(inner) = msg.strip_prefix("Zero molar mass for ").and_then(|s| s.strip_suffix("; enter mol instead.")) {
            return format!("Masă molară nulă pentru {inner}; introdu în mol.");
        }
        if let Some(inner) = msg.strip_prefix("Molarity for ").and_then(|s| s.strip_suffix(" must be positive.")) {
            return format!("Molaritatea pentru {inner} trebuie să fie pozitivă.");
        }
        if let Some(inner) = msg.strip_prefix("Converted ") {
            return format!("Convertit {}", inner.replace("using hydrated molar mass", "folosind masa molară a hidratului").replace(" for ", " pentru "));
        }
        if msg.contains(" matched as anhydrous ") {
            return msg.replace(" matched as anhydrous ", " asociat ca anhidru ");
        }
        if let Some(inner) = msg.strip_prefix("Multiple independent balanced stoichiometries exist (degrees of freedom: ").and_then(|s| s.strip_suffix("); showing one valid solution.")) {
            return format!("Există multiple egalări independente (grade de libertate: {inner}); se afișează o soluție validă.");
        }
        if let Some(inner) = msg.strip_suffix(" must be a finite number greater than zero.") {
            let name = match inner {
                "Target molarity" => "Molaritatea țintă",
                "Target volume" => "Volumul final",
                "Molar mass hint" => "Masa molară",
                other => other,
            };
            return format!("{name} trebuie să fie un număr finit mai mare ca zero.");
        }
        if let Some(rest) = msg.strip_prefix("Molar mass hint (") {
            return format!(
                "Masa molară ({}",
                rest.replace(") is smaller than empirical mass (", ") este mai mică decât masa empirică (")
            );
        }
        translate_one_sided(msg)
    }
}

fn translate_one_sided(s: &str) -> String {
    s.replace("only on reactant side:", "doar în partea reactanților:")
        .replace("only on product side:", "doar în partea produșilor:")
        .replace("Cannot balance equation", "Ecuația nu poate fi egalată")
        .replace("Equation requires at least one reactant.", "Ecuația necesită cel puțin un reactant.")
        .replace("Equation requires at least one product.", "Ecuația necesită cel puțin un produs.")
        .replace("Leading coefficient must be positive in", "Coeficientul inițial trebuie să fie pozitiv în")
        .replace("Missing chemical formula after coefficient", "Lipsește formula chimică după coeficientul")
        .replace("Missing chemical formula in term", "Lipsește formula chimică în termenul")
        .replace("Unexpected character", "Caracter neașteptat")
        .replace(" in formula ", " în formula ")
}

pub fn element_name_ro(z: u8) -> Option<&'static str> {
    z.checked_sub(1).and_then(|i| ELEMENT_NAMES_RO.get(i as usize).copied())
}

/// Lowercases text and folds Romanian diacritics so keyboard search works with or without accents.
pub fn fold_diacritics(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'ă' | 'â' => 'a',
            'î' => 'i',
            'ș' | 'ş' => 's',
            'ț' | 'ţ' => 't',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{reactions, substances};
    use std::collections::HashSet;

    #[test]
    fn romanian_element_names_and_summaries_complete() {
        let mut seen = HashSet::new();
        for el in &elements::ELEMENTS {
            let ro = element_name_ro(el.number).expect("missing Romanian element name");
            assert!(!ro.is_empty());
            assert!(seen.insert(ro), "duplicate Romanian name: {ro}");
            assert!(!Lang::Ro.element_summary(el).trim().is_empty());
        }
        assert_eq!(Lang::Ro.element_name(elements::by_symbol("Fe").unwrap()), "Fier");
        assert_eq!(Lang::Ro.element_name(elements::by_symbol("N").unwrap()), "Azot");
        assert_eq!(fold_diacritics("Stronțiu / Platină / Știință"), "strontiu / platina / stiinta");
    }

    #[test]
    fn romanian_substances_complete_and_exact() {
        let all = substances::all();
        let map = sub_ro_map();
        let mut total_entries = 0usize;
        for slice in [
            ro_sub_core_a::ENTRIES,
            ro_sub_core_b::ENTRIES,
            ro_sub_salts_a::ENTRIES,
            ro_sub_salts_b::ENTRIES,
            ro_sub_solutions::ENTRIES,
        ] {
            total_entries += slice.len();
        }
        let builtin: Vec<_> = all.iter().filter(|s| !s.is_community).collect();
        assert_eq!(total_entries, map.len(), "duplicate substance ID in ro_sub_*.rs");
        assert_eq!(map.len(), builtin.len(), "substance translation count mismatch");
        for s in builtin {
            let (name, _, _) = map
                .get(s.id.as_ref())
                .unwrap_or_else(|| panic!("missing Romanian translation for substance '{}'", s.id));
            assert!(!name.trim().is_empty(), "empty Romanian name for '{}'", s.id);
        }
    }

    #[test]
    fn romanian_reactions_complete_and_exact() {
        let map = rxn_ro_map();
        assert_eq!(ro_reactions::ENTRIES.len(), map.len(), "duplicate reaction ID in ro_reactions.rs");
        assert_eq!(map.len(), reactions::REACTIONS.len(), "curated reaction translation count mismatch");
        for r in reactions::all().iter().copied().filter(|r| !r.is_community) {
            let (name, cond, obs) = reaction_ro_raw(r.id)
                .unwrap_or_else(|| panic!("missing Romanian translation for reaction '{}'", r.id));
            assert!(!name.trim().is_empty(), "empty Romanian name for reaction '{}'", r.id);
            assert!(!cond.trim().is_empty(), "empty Romanian conditions for reaction '{}'", r.id);
            assert!(!obs.trim().is_empty(), "empty Romanian observations for reaction '{}'", r.id);
        }
    }

    #[test]
    fn romanian_hazards_and_engine_msgs_translate() {
        assert_eq!(Lang::Ro.hazards("Harmful, Environmental"), "Nociv, Pericol mediu");
        assert_eq!(Lang::En.hazards("Corrosive"), "Corrosive");
        assert_eq!(
            Lang::Ro.engine_msg("Unknown element symbol 'Xx'."),
            "Simbol de element necunoscut 'Xx'."
        );
        assert!(Lang::Ro.engine_msg("CuSO4.5H2O matched as anhydrous CuSO4").contains("anhidru"));
    }
}
