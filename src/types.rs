/// Shared domain enums and records used across ChimSim databases, engine, and egui UI.

use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    Solid,
    Liquid,
    Gas,
    Aqueous,
    Unknown,
}

impl Phase {
    pub fn code(self) -> &'static str {
        match self {
            Self::Solid => "s",
            Self::Liquid => "l",
            Self::Gas => "g",
            Self::Aqueous => "aq",
            Self::Unknown => "?",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Solid => "Solid",
            Self::Liquid => "Liquid",
            Self::Gas => "Gas",
            Self::Aqueous => "Aqueous",
            Self::Unknown => "Unknown",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "s" | "solid" | "cr" => Self::Solid,
            "l" | "liquid" => Self::Liquid,
            "g" | "gas" => Self::Gas,
            "aq" | "aqueous" => Self::Aqueous,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubstanceCategory {
    Allotrope,
    Acid,
    Base,
    Oxide,
    Salt,
    Hydrate,
    Organic,
    Solution,
    Buffer,
    Indicator,
    Ion,
    Complex,
}

impl SubstanceCategory {
    pub const ALL: &'static [SubstanceCategory] = &[
        Self::Allotrope,
        Self::Acid,
        Self::Base,
        Self::Oxide,
        Self::Salt,
        Self::Hydrate,
        Self::Organic,
        Self::Solution,
        Self::Buffer,
        Self::Indicator,
        Self::Ion,
        Self::Complex,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Allotrope => "Elemental",
            Self::Acid => "Acids",
            Self::Base => "Bases",
            Self::Oxide => "Oxides",
            Self::Salt => "Salts",
            Self::Hydrate => "Hydrates",
            Self::Organic => "Organics",
            Self::Solution => "Solutions",
            Self::Buffer => "Buffers",
            Self::Indicator => "Indicators",
            Self::Ion => "Ions",
            Self::Complex => "Complexes",
        }
    }

    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Allotrope => "Allotrope",
            Self::Acid => "Acid",
            Self::Base => "Base",
            Self::Oxide => "Oxide",
            Self::Salt => "Salt",
            Self::Hydrate => "Hydrate",
            Self::Organic => "Organic",
            Self::Solution => "Solution",
            Self::Buffer => "Buffer",
            Self::Indicator => "Indicator",
            Self::Ion => "Ion",
            Self::Complex => "Complex",
        }
    }

    pub fn from_wire(s: &str) -> Self {
        match s.trim() {
            "Allotrope" => Self::Allotrope,
            "Acid" => Self::Acid,
            "Base" => Self::Base,
            "Oxide" => Self::Oxide,
            "Salt" => Self::Salt,
            "Hydrate" => Self::Hydrate,
            "Organic" => Self::Organic,
            "Solution" => Self::Solution,
            "Buffer" => Self::Buffer,
            "Indicator" => Self::Indicator,
            "Ion" => Self::Ion,
            "Complex" => Self::Complex,
            _ => Self::Solution,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Solubility {
    Soluble,
    SlightlySoluble,
    Insoluble,
    Miscible,
    ReactsWithWater,
    GasSoluble,
    GasLow,
    NotApplicable,
}

impl Solubility {
    pub const ALL: &'static [Solubility] = &[
        Self::Soluble,
        Self::SlightlySoluble,
        Self::Insoluble,
        Self::Miscible,
        Self::ReactsWithWater,
        Self::GasSoluble,
        Self::GasLow,
        Self::NotApplicable,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Soluble => "Soluble",
            Self::SlightlySoluble => "Slightly soluble",
            Self::Insoluble => "Insoluble",
            Self::Miscible => "Miscible",
            Self::ReactsWithWater => "Reacts w/ H2O",
            Self::GasSoluble => "Soluble gas",
            Self::GasLow => "Sparingly sol. gas",
            Self::NotApplicable => "—",
        }
    }

    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Soluble => "Soluble",
            Self::SlightlySoluble => "SlightlySoluble",
            Self::Insoluble => "Insoluble",
            Self::Miscible => "Miscible",
            Self::ReactsWithWater => "ReactsWithWater",
            Self::GasSoluble => "GasSoluble",
            Self::GasLow => "GasLow",
            Self::NotApplicable => "NotApplicable",
        }
    }

    pub fn from_wire(s: &str) -> Self {
        match s.trim() {
            "Soluble" => Self::Soluble,
            "SlightlySoluble" => Self::SlightlySoluble,
            "Insoluble" => Self::Insoluble,
            "Miscible" => Self::Miscible,
            "ReactsWithWater" => Self::ReactsWithWater,
            "GasSoluble" => Self::GasSoluble,
            "GasLow" => Self::GasLow,
            "NotApplicable" => Self::NotApplicable,
            _ => Self::Soluble,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AcidBase {
    Neutral,
    StrongAcid(u8),
    WeakAcid(f64),
    StrongBase(u8),
    WeakBase(f64),
    Amphoteric,
    Buffer(f64),
}

impl AcidBase {
    pub fn describe(self) -> String {
        match self {
            Self::Neutral => "Neutral".to_owned(),
            Self::StrongAcid(1) => "Strong monoprotic acid".to_owned(),
            Self::StrongAcid(n) => format!("Strong acid ({n} H+)"),
            Self::WeakAcid(pka) => format!("Weak acid (pKa {pka:.2})"),
            Self::StrongBase(1) => "Strong monobasic".to_owned(),
            Self::StrongBase(n) => format!("Strong base ({n} OH-)"),
            Self::WeakBase(pkb) => format!("Weak base (pKb {pkb:.2})"),
            Self::Amphoteric => "Amphoteric".to_owned(),
            Self::Buffer(ph) => format!("Buffer (pH ~{ph:.2})"),
        }
    }

    pub fn wire_parts(self) -> (&'static str, Option<f64>) {
        match self {
            Self::Neutral => ("Neutral", None),
            Self::StrongAcid(n) => ("StrongAcid", Some(f64::from(n))),
            Self::WeakAcid(v) => ("WeakAcid", Some(v)),
            Self::StrongBase(n) => ("StrongBase", Some(f64::from(n))),
            Self::WeakBase(v) => ("WeakBase", Some(v)),
            Self::Amphoteric => ("Amphoteric", None),
            Self::Buffer(v) => ("Buffer", Some(v)),
        }
    }

    pub fn from_wire(kind: &str, val: Option<f64>) -> Self {
        let v = val.filter(|x| x.is_finite());
        match kind.trim() {
            "StrongAcid" => Self::StrongAcid(v.map(|x| x.round().clamp(1.0, 6.0) as u8).unwrap_or(1)),
            "WeakAcid" => Self::WeakAcid(v.unwrap_or(4.76)),
            "StrongBase" => Self::StrongBase(v.map(|x| x.round().clamp(1.0, 6.0) as u8).unwrap_or(1)),
            "WeakBase" => Self::WeakBase(v.unwrap_or(4.75)),
            "Amphoteric" => Self::Amphoteric,
            "Buffer" => Self::Buffer(v.unwrap_or(7.0)),
            _ => Self::Neutral,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Substance {
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub aliases: Cow<'static, str>,
    pub formula: Cow<'static, str>,
    pub category: SubstanceCategory,
    pub phase: Phase,
    /// Concentration in mol/L for prepared aqueous solutions/buffers/indicators.
    pub molarity: Option<f64>,
    /// Density in g/cm^3 (g/mL) for condensed phases, or g/mL for aqueous stock solutions.
    pub density: Option<f64>,
    /// Standard enthalpy of formation ΔHf° (298.15 K) in kJ/mol when accurately known.
    pub dhf_kj_mol: Option<f64>,
    /// Standard molar entropy S° (298.15 K) in J/(mol·K) when accurately known.
    pub s_j_mol_k: Option<f64>,
    pub acid_base: AcidBase,
    pub solubility: Solubility,
    pub melting_c: Option<f64>,
    pub boiling_c: Option<f64>,
    /// Compact comma-separated hazard keywords (e.g. "Corrosive, Oxidizer" or "").
    pub hazards: Cow<'static, str>,
    pub notes: Cow<'static, str>,
    /// True for substances/solutions downloaded from the server or created by users.
    pub is_community: bool,
    /// Precomputed from `formula` using IUPAC element weights in `substances::all()`.
    pub molar_mass: f64,
    /// Precomputed normalized search string (lowercase id, name, aliases, formula).
    pub search_blob: String,
    /// Canonical stoichiometry formula string (without hydrate normalization).
    pub canonical: String,
}

impl Substance {
    #[allow(clippy::too_many_arguments)]
    pub fn def(
        id: &'static str,
        name: &'static str,
        aliases: &'static str,
        formula: &'static str,
        category: SubstanceCategory,
        phase: Phase,
        molarity: Option<f64>,
        density: Option<f64>,
        dhf_kj_mol: Option<f64>,
        s_j_mol_k: Option<f64>,
        acid_base: AcidBase,
        solubility: Solubility,
        melting_c: Option<f64>,
        boiling_c: Option<f64>,
        hazards: &'static str,
        notes: &'static str,
    ) -> Self {
        Self {
            id: Cow::Borrowed(id),
            name: Cow::Borrowed(name),
            aliases: Cow::Borrowed(aliases),
            formula: Cow::Borrowed(formula),
            category,
            phase,
            molarity,
            density,
            dhf_kj_mol,
            s_j_mol_k,
            acid_base,
            solubility,
            melting_c,
            boiling_c,
            hazards: Cow::Borrowed(hazards),
            notes: Cow::Borrowed(notes),
            is_community: false,
            molar_mass: 0.0,
            search_blob: String::new(),
            canonical: String::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn custom(
        id: String,
        name: String,
        aliases: String,
        formula: String,
        category: SubstanceCategory,
        phase: Phase,
        molarity: Option<f64>,
        density: Option<f64>,
        dhf_kj_mol: Option<f64>,
        s_j_mol_k: Option<f64>,
        acid_base: AcidBase,
        solubility: Solubility,
        melting_c: Option<f64>,
        boiling_c: Option<f64>,
        hazards: String,
        notes: String,
    ) -> Self {
        Self {
            id: Cow::Owned(id),
            name: Cow::Owned(name),
            aliases: Cow::Owned(aliases),
            formula: Cow::Owned(formula),
            category,
            phase,
            molarity,
            density,
            dhf_kj_mol,
            s_j_mol_k,
            acid_base,
            solubility,
            melting_c,
            boiling_c,
            hazards: Cow::Owned(hazards),
            notes: Cow::Owned(notes),
            is_community: true,
            molar_mass: 0.0,
            search_blob: String::new(),
            canonical: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReactionCategory {
    AcidBase,
    Precipitation,
    SingleDisplacement,
    DoubleDisplacement,
    Synthesis,
    Decomposition,
    Combustion,
    Redox,
    GasEvolution,
    Thermal,
    Hydrolysis,
    Complexation,
    Organic,
    Ionic,
}

impl ReactionCategory {
    pub const ALL: &'static [ReactionCategory] = &[
        Self::AcidBase,
        Self::Precipitation,
        Self::SingleDisplacement,
        Self::DoubleDisplacement,
        Self::Synthesis,
        Self::Decomposition,
        Self::Combustion,
        Self::Redox,
        Self::GasEvolution,
        Self::Thermal,
        Self::Hydrolysis,
        Self::Complexation,
        Self::Organic,
        Self::Ionic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AcidBase => "Acid-Base",
            Self::Precipitation => "Precipitation",
            Self::SingleDisplacement => "Single Displ.",
            Self::DoubleDisplacement => "Double Displ.",
            Self::Synthesis => "Synthesis",
            Self::Decomposition => "Decomposition",
            Self::Combustion => "Combustion",
            Self::Redox => "Redox",
            Self::GasEvolution => "Gas Evolution",
            Self::Thermal => "Thermal",
            Self::Hydrolysis => "Hydrolysis",
            Self::Complexation => "Complexation",
            Self::Organic => "Organic",
            Self::Ionic => "Ionic / Half",
        }
    }

    pub fn wire_name(self) -> &'static str {
        match self {
            Self::AcidBase => "AcidBase",
            Self::Precipitation => "Precipitation",
            Self::SingleDisplacement => "SingleDisplacement",
            Self::DoubleDisplacement => "DoubleDisplacement",
            Self::Synthesis => "Synthesis",
            Self::Decomposition => "Decomposition",
            Self::Combustion => "Combustion",
            Self::Redox => "Redox",
            Self::GasEvolution => "GasEvolution",
            Self::Thermal => "Thermal",
            Self::Hydrolysis => "Hydrolysis",
            Self::Complexation => "Complexation",
            Self::Organic => "Organic",
            Self::Ionic => "Ionic",
        }
    }

    pub fn from_wire(s: &str) -> Self {
        match s.trim() {
            "AcidBase" => Self::AcidBase,
            "Precipitation" => Self::Precipitation,
            "SingleDisplacement" => Self::SingleDisplacement,
            "DoubleDisplacement" => Self::DoubleDisplacement,
            "Synthesis" => Self::Synthesis,
            "Decomposition" => Self::Decomposition,
            "Combustion" => Self::Combustion,
            "Redox" => Self::Redox,
            "GasEvolution" => Self::GasEvolution,
            "Thermal" => Self::Thermal,
            "Hydrolysis" => Self::Hydrolysis,
            "Complexation" => Self::Complexation,
            "Organic" => Self::Organic,
            "Ionic" => Self::Ionic,
            _ => Self::AcidBase,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ReactionDef {
    pub id: &'static str,
    pub name: &'static str,
    pub category: ReactionCategory,
    pub reactants: &'static [(&'static str, &'static str)],
    pub products: &'static [(&'static str, &'static str)],
    pub reversible: bool,
    pub conditions: &'static str,
    /// Optional reference ΔH° (kJ per balanced mol reaction extent) used when ΔHf° is incomplete.
    pub dh_kj_mol: Option<f64>,
    pub observations: &'static str,
    pub is_community: bool,
    pub author: &'static str,
}
