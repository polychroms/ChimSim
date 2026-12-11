//! Programmatic reaction generator for Gas Evolution, Redox, Hydrolysis,
//! Complexation, and Ionic / Electrochemical Half-Reactions.

use std::collections::HashSet;

use crate::types::ReactionCategory::{
    self, Complexation, GasEvolution, Hydrolysis, Ionic, Redox,
};

use super::{eq_signature_owned, ionic_formula, GenReaction};

struct Builder {
    out: Vec<GenReaction>,
    seen: HashSet<(Vec<String>, Vec<String>)>,
    gas_n: usize,
    rdx_n: usize,
    hyd_n: usize,
    cpx_n: usize,
    ion_n: usize,
}

impl Builder {
    fn new() -> Self {
        Self {
            out: Vec::with_capacity(1600),
            seen: HashSet::with_capacity(1600),
            gas_n: 0,
            rdx_n: 0,
            hyd_n: 0,
            cpx_n: 0,
            ion_n: 0,
        }
    }

    fn next_id(&mut self, cat: ReactionCategory) -> String {
        match cat {
            GasEvolution => {
                self.gas_n += 1;
                format!("gen_rdx_gas_{:04}", self.gas_n)
            }
            Redox => {
                self.rdx_n += 1;
                format!("gen_rdx_rdx_{:04}", self.rdx_n)
            }
            Hydrolysis => {
                self.hyd_n += 1;
                format!("gen_rdx_hyd_{:04}", self.hyd_n)
            }
            Complexation => {
                self.cpx_n += 1;
                format!("gen_rdx_cpx_{:04}", self.cpx_n)
            }
            Ionic => {
                self.ion_n += 1;
                format!("gen_rdx_ion_{:04}", self.ion_n)
            }
            _ => {
                self.rdx_n += 1;
                format!("gen_rdx_misc_{:04}", self.rdx_n)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        category: ReactionCategory,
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
        let sig = eq_signature_owned(&reactants, &products);
        if !self.seen.insert(sig) {
            return;
        }
        let id = self.next_id(category);
        self.out.push(GenReaction {
            id,
            name,
            ro_name,
            category,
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

    #[allow(clippy::too_many_arguments)]
    fn push_static(
        &mut self,
        category: ReactionCategory,
        name: &str,
        ro_name: &str,
        reactants: &[(&str, &'static str)],
        products: &[(&str, &'static str)],
        reversible: bool,
        conditions: &str,
        ro_conditions: &str,
        observations: &str,
        ro_observations: &str,
    ) {
        self.push(
            category,
            name.to_owned(),
            ro_name.to_owned(),
            reactants.iter().map(|&(f, p)| (f.to_owned(), p)).collect(),
            products.iter().map(|&(f, p)| (f.to_owned(), p)).collect(),
            reversible,
            conditions.to_owned(),
            ro_conditions.to_owned(),
            None,
            observations.to_owned(),
            ro_observations.to_owned(),
        );
    }
}

fn salt_formula(cation: &str, c_charge: u8, anion: &str, a_charge: u8) -> String {
    if matches!(anion, "CH3COO" | "HCOO" | "C2H5COO") && c_charge == 1 {
        format!("{anion}{cation}")
    } else {
        ionic_formula(cation, c_charge, anion, a_charge)
    }
}

fn salt_phase(cation: &str, anion: &str) -> &'static str {
    match anion {
        "Cl" | "Br" | "I" => {
            if matches!(cation, "Ag" | "Pb" | "Hg2" | "Tl") {
                "s"
            } else {
                "aq"
            }
        }
        "F" => {
            if matches!(cation, "Na" | "K" | "Rb" | "Cs" | "NH4" | "Ag" | "Be") {
                "aq"
            } else {
                "s"
            }
        }
        "SO4" => {
            if matches!(cation, "Ca" | "Sr" | "Ba" | "Pb" | "Ag" | "Hg2" | "Ra") {
                "s"
            } else {
                "aq"
            }
        }
        "PO4" => {
            if matches!(cation, "Na" | "K" | "Rb" | "Cs" | "NH4") {
                "aq"
            } else {
                "s"
            }
        }
        "CO3" => {
            if matches!(cation, "Na" | "K" | "Rb" | "Cs" | "NH4") {
                "aq"
            } else {
                "s"
            }
        }
        "C2O4" => {
            if matches!(cation, "Na" | "K" | "Li" | "Rb" | "Cs" | "NH4") {
                "aq"
            } else {
                "s"
            }
        }
        _ => "aq",
    }
}

fn en_salt_name(metal_en: &str, anion_en: &str) -> String {
    format!("{metal_en} {anion_en}")
}

fn ro_salt_name(metal_ro: &str, anion_ro: &str) -> String {
    format!("{anion_ro} de {metal_ro}")
}

// ============================================================================
// 1. GAS EVOLUTION
// ============================================================================

struct AcidSpec {
    formula: &'static str,
    phase: &'static str,
    en: &'static str,
    ro: &'static str,
    anion: &'static str,
    a_charge: u8,
    salt_en: &'static str,
    salt_ro: &'static str,
    oxidizing: bool,
    strong_for_sulfite: bool,
}

const GAS_ACIDS: &[AcidSpec] = &[
    AcidSpec {
        formula: "HCl",
        phase: "aq",
        en: "Hydrochloric acid",
        ro: "Acid clorhidric",
        anion: "Cl",
        a_charge: 1,
        salt_en: "chloride",
        salt_ro: "clorură",
        oxidizing: false,
        strong_for_sulfite: true,
    },
    AcidSpec {
        formula: "HBr",
        phase: "aq",
        en: "Hydrobromic acid",
        ro: "Acid bromhidric",
        anion: "Br",
        a_charge: 1,
        salt_en: "bromide",
        salt_ro: "bromură",
        oxidizing: false,
        strong_for_sulfite: true,
    },
    AcidSpec {
        formula: "HI",
        phase: "aq",
        en: "Hydroiodic acid",
        ro: "Acid iodhidric",
        anion: "I",
        a_charge: 1,
        salt_en: "iodide",
        salt_ro: "iodură",
        oxidizing: false,
        strong_for_sulfite: false, // HI can reduce SO2 to S/I2
    },
    AcidSpec {
        formula: "HNO3",
        phase: "aq",
        en: "Nitric acid",
        ro: "Acid azotic",
        anion: "NO3",
        a_charge: 1,
        salt_en: "nitrate",
        salt_ro: "azotat",
        oxidizing: true,
        strong_for_sulfite: false,
    },
    AcidSpec {
        formula: "H2SO4",
        phase: "aq",
        en: "Sulfuric acid",
        ro: "Acid sulfuric",
        anion: "SO4",
        a_charge: 2,
        salt_en: "sulfate",
        salt_ro: "sulfat",
        oxidizing: false,
        strong_for_sulfite: true,
    },
    AcidSpec {
        formula: "HClO4",
        phase: "aq",
        en: "Perchloric acid",
        ro: "Acid percloric",
        anion: "ClO4",
        a_charge: 1,
        salt_en: "perchlorate",
        salt_ro: "perclorat",
        oxidizing: false,
        strong_for_sulfite: true,
    },
    AcidSpec {
        formula: "H3PO4",
        phase: "aq",
        en: "Phosphoric acid",
        ro: "Acid fosforic",
        anion: "PO4",
        a_charge: 3,
        salt_en: "phosphate",
        salt_ro: "fosfat",
        oxidizing: false,
        strong_for_sulfite: true,
    },
    AcidSpec {
        formula: "CH3COOH",
        phase: "aq",
        en: "Acetic acid",
        ro: "Acid acetic",
        anion: "CH3COO",
        a_charge: 1,
        salt_en: "acetate",
        salt_ro: "acetat",
        oxidizing: false,
        strong_for_sulfite: false,
    },
    AcidSpec {
        formula: "HCOOH",
        phase: "aq",
        en: "Formic acid",
        ro: "Acid formic",
        anion: "HCOO",
        a_charge: 1,
        salt_en: "formate",
        salt_ro: "formiat",
        oxidizing: false,
        strong_for_sulfite: false,
    },
    AcidSpec {
        formula: "HF",
        phase: "aq",
        en: "Hydrofluoric acid",
        ro: "Acid fluorhidric",
        anion: "F",
        a_charge: 1,
        salt_en: "fluoride",
        salt_ro: "fluorură",
        oxidizing: false,
        strong_for_sulfite: false,
    },
];

struct CationSpec {
    sym: &'static str,
    charge: u8,
    en: &'static str,
    ro: &'static str,
}

fn gen_gas_evolution(b: &mut Builder) {
    // 1A. Metal carbonates x acids -> Salt + H2O(l) + CO2(g)
    let carbonates: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Li", charge: 1, en: "Lithium", ro: "litiu" }, "s"),
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "s"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "s"),
        (CationSpec { sym: "Rb", charge: 1, en: "Rubidium", ro: "rubidiu" }, "s"),
        (CationSpec { sym: "Cs", charge: 1, en: "Cesium", ro: "cesiu" }, "s"),
        (CationSpec { sym: "NH4", charge: 1, en: "Ammonium", ro: "amoniu" }, "s"),
        (CationSpec { sym: "Be", charge: 2, en: "Beryllium", ro: "beriliu" }, "s"),
        (CationSpec { sym: "Mg", charge: 2, en: "Magnesium", ro: "magneziu" }, "s"),
        (CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" }, "s"),
        (CationSpec { sym: "Sr", charge: 2, en: "Strontium", ro: "stronțiu" }, "s"),
        (CationSpec { sym: "Ba", charge: 2, en: "Barium", ro: "bariu" }, "s"),
        (CationSpec { sym: "Mn", charge: 2, en: "Manganese(II)", ro: "mangan(II)" }, "s"),
        (CationSpec { sym: "Fe", charge: 2, en: "Iron(II)", ro: "fier(II)" }, "s"),
        (CationSpec { sym: "Co", charge: 2, en: "Cobalt(II)", ro: "cobalt(II)" }, "s"),
        (CationSpec { sym: "Ni", charge: 2, en: "Nickel(II)", ro: "nichel(II)" }, "s"),
        (CationSpec { sym: "Cu", charge: 2, en: "Copper(II)", ro: "cupru(II)" }, "s"),
        (CationSpec { sym: "Zn", charge: 2, en: "Zinc", ro: "zinc" }, "s"),
        (CationSpec { sym: "Cd", charge: 2, en: "Cadmium", ro: "cadmiu" }, "s"),
        (CationSpec { sym: "Pb", charge: 2, en: "Lead(II)", ro: "plumb(II)" }, "s"),
        (CationSpec { sym: "Ag", charge: 1, en: "Silver", ro: "argint" }, "s"),
    ];

    for (cat, carb_ph) in carbonates {
        let carb_f = ionic_formula(cat.sym, cat.charge, "CO3", 2);
        for acid in GAS_ACIDS {
            // Skip chemically problematic pairs (redox side-reaction or passivating coating)
            if cat.sym == "Cu" && acid.anion == "I" {
                continue; // Cu2+ oxidizes I- to CuI + I2
            }
            if cat.sym == "Fe" && acid.oxidizing {
                continue; // HNO3 oxidizes Fe(II) to Fe(III)
            }
            if matches!(cat.sym, "Ba" | "Sr" | "Pb") && acid.anion == "SO4" {
                continue; // Insoluble sulfate crust passivates carbonate
            }
            if cat.sym == "Ag" && matches!(acid.anion, "Cl" | "Br" | "I" | "SO4") {
                continue; // Insoluble silver halide/sulfate coats Ag2CO3
            }
            if cat.sym == "Pb" && matches!(acid.anion, "Cl" | "Br" | "I" | "PO4") {
                continue;
            }
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            let en_name = format!("{} carbonate + {}", cat.en, acid.en);
            let ro_name = format!("Carbonat de {} + {}", cat.ro, acid.ro);
            let (cond, ro_cond) = if acid.anion == "F" {
                (
                    "Room temperature, PTFE vessel, fume hood",
                    "Temperatura camerei, vas PTFE, nișă",
                )
            } else {
                ("Room temperature, aqueous", "Temperatura camerei, apos")
            };
            let obs = if s_ph == "s" {
                format!(
                    "Brisk CO2 effervescence; sparingly soluble {} ({}) separates.",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                )
            } else {
                format!(
                    "Vigorous colorless CO2 bubbling leaves clear {} ({}) solution.",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                )
            };
            let ro_obs = if s_ph == "s" {
                format!(
                    "Efervescență vioaie de CO2; se separă precipitat greu solubil de {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                )
            } else {
                format!(
                    "Barbotare viguroasă de CO2 incolor; rămâne soluție limpede de {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                )
            };
            b.push(
                GasEvolution,
                en_name,
                ro_name,
                vec![(carb_f.clone(), *carb_ph), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f, s_ph), ("H2O".to_owned(), "l"), ("CO2".to_owned(), "g")],
                false,
                cond.to_owned(),
                ro_cond.to_owned(),
                None,
                obs,
                ro_obs,
            );
        }
    }

    // 1B. Metal bicarbonates x acids -> Salt + H2O(l) + CO2(g)
    let bicarbonates: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Li", charge: 1, en: "Lithium", ro: "litiu" }, "aq"),
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "s"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "s"),
        (CationSpec { sym: "Rb", charge: 1, en: "Rubidium", ro: "rubidiu" }, "s"),
        (CationSpec { sym: "Cs", charge: 1, en: "Cesium", ro: "cesiu" }, "s"),
        (CationSpec { sym: "NH4", charge: 1, en: "Ammonium", ro: "amoniu" }, "s"),
        (CationSpec { sym: "Mg", charge: 2, en: "Magnesium", ro: "magneziu" }, "aq"),
        (CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" }, "aq"),
        (CationSpec { sym: "Ba", charge: 2, en: "Barium", ro: "bariu" }, "aq"),
    ];

    let extra_org_acids: &[AcidSpec] = &[
        AcidSpec {
            formula: "C2H5COOH",
            phase: "aq",
            en: "Propionic acid",
            ro: "Acid propionic",
            anion: "C2H5COO",
            a_charge: 1,
            salt_en: "propionate",
            salt_ro: "propionat",
            oxidizing: false,
            strong_for_sulfite: false,
        },
        AcidSpec {
            formula: "H2C2O4",
            phase: "aq",
            en: "Oxalic acid",
            ro: "Acid oxalic",
            anion: "C2O4",
            a_charge: 2,
            salt_en: "oxalate",
            salt_ro: "oxalat",
            oxidizing: false,
            strong_for_sulfite: false,
        },
    ];

    for (cat, bic_ph) in bicarbonates {
        let bic_f = ionic_formula(cat.sym, cat.charge, "HCO3", 1);
        for acid in GAS_ACIDS.iter().chain(extra_org_acids.iter()) {
            if cat.sym == "Ba" && acid.anion == "SO4" {
                // Ba(HCO3)2(aq) + H2SO4(aq) -> BaSO4(s) + 2 H2O + 2 CO2 works cleanly in solution!
            }
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            let en_name = format!("{} bicarbonate + {}", cat.en, acid.en);
            let ro_name = format!("Bicarbonat de {} + {}", cat.ro, acid.ro);
            let (cond, ro_cond) = if acid.anion == "F" {
                (
                    "Room temperature, PTFE vessel, fume hood",
                    "Temperatura camerei, vas PTFE, nișă",
                )
            } else {
                ("Room temperature, aqueous", "Temperatura camerei, apos")
            };
            let obs = if s_ph == "s" {
                format!(
                    "Rapid foaming CO2 release with precipitation of white {} ({}).",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                )
            } else {
                format!(
                    "Immediate brisk CO2 effervescence with slight cooling; clear {} ({}) forms.",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                )
            };
            let ro_obs = if s_ph == "s" {
                format!(
                    "Degajare rapidă cu spumare de CO2 și precipitat alb de {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                )
            } else {
                format!(
                    "Efervescență imediată de CO2 cu ușoară răcire; se formează {} ({}) limpede.",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                )
            };
            b.push(
                GasEvolution,
                en_name,
                ro_name,
                vec![(bic_f.clone(), *bic_ph), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f, s_ph), ("H2O".to_owned(), "l"), ("CO2".to_owned(), "g")],
                false,
                cond.to_owned(),
                ro_cond.to_owned(),
                None,
                obs,
                ro_obs,
            );
        }
    }

    // 1B2. Basic carbonate minerals & dolomite x acids
    let basic_carbonates: &[(&str, &str, &str, &[(&str, &str)], &[(&str, &str)], &str, &str)] = &[
        (
            "Malachite + Hydrochloric acid",
            "Malachit + Acid clorhidric",
            "Room temperature, dilute acid",
            &[("Cu2(OH)2CO3", "s"), ("HCl", "aq")],
            &[("CuCl2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Green malachite dissolves with brisk CO2 fizz into emerald-green CuCl2(aq).",
            "Malachitul verde se dizolvă cu efervescență de CO2 în soluție verde-smarald de CuCl2.",
        ),
        (
            "Malachite + Nitric acid",
            "Malachit + Acid azotic",
            "Room temperature, dilute acid",
            &[("Cu2(OH)2CO3", "s"), ("HNO3", "aq")],
            &[("Cu(NO3)2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Green basic copper carbonate effervesces CO2 leaving bright blue Cu(NO3)2(aq).",
            "Carbonatul bazic verde de cupru face efervescență de CO2 dând Cu(NO3)2(aq) albastru.",
        ),
        (
            "Malachite + Sulfuric acid",
            "Malachit + Acid sulfuric",
            "Room temperature, dilute acid",
            &[("Cu2(OH)2CO3", "s"), ("H2SO4", "aq")],
            &[("CuSO4", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Green malachite yields brisk CO2 bubbles and vivid sky-blue CuSO4(aq).",
            "Malachitul verde degajă bule vioaie de CO2 și formează soluție albastru-cer de CuSO4.",
        ),
        (
            "Malachite + Acetic acid",
            "Malachit + Acid acetic",
            "Warm aqueous acetic acid",
            &[("Cu2(OH)2CO3", "s"), ("CH3COOH", "aq")],
            &[("Cu(CH3COO)2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Malachite dissolves with CO2 bubbling to deep blue-green copper(II) acetate.",
            "Malachitul se dizolvă cu barbotare de CO2 în acetat de cupru(II) albastru-verzui intens.",
        ),
        (
            "Azurite + Hydrochloric acid",
            "Azurit + Acid clorhidric",
            "Room temperature, dilute acid",
            &[("Cu3(OH)2(CO3)2", "s"), ("HCl", "aq")],
            &[("CuCl2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Deep azure mineral fizzes strongly releasing CO2 and green-blue CuCl2(aq).",
            "Mineralul albastru-azur face efervescență intensă de CO2 formând CuCl2(aq) verde-albastru.",
        ),
        (
            "Azurite + Sulfuric acid",
            "Azurit + Acid sulfuric",
            "Room temperature, dilute acid",
            &[("Cu3(OH)2(CO3)2", "s"), ("H2SO4", "aq")],
            &[("CuSO4", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Blue azurite dissolves rapidly with CO2 evolution into clear CuSO4(aq).",
            "Azuritul albastru se dizolvă rapid cu degajare de CO2 în soluție limpede de CuSO4.",
        ),
        (
            "Azurite + Nitric acid",
            "Azurit + Acid azotic",
            "Room temperature, dilute acid",
            &[("Cu3(OH)2(CO3)2", "s"), ("HNO3", "aq")],
            &[("Cu(NO3)2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Rapid CO2 fizzing clears azurite into royal-blue Cu(NO3)2(aq).",
            "Efervescența rapidă de CO2 dizolvă azuritul în soluție albastru regal de Cu(NO3)2.",
        ),
        (
            "Basic lead(II) carbonate (white lead) + Nitric acid",
            "Carbonat bazic de plumb(II) (alb de plumb) + Acid azotic",
            "Room temperature, dilute HNO3",
            &[("Pb3(OH)2(CO3)2", "s"), ("HNO3", "aq")],
            &[("Pb(NO3)2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Dense white pigment effervesces CO2 leaving clear toxic Pb(NO3)2(aq).",
            "Pigmentul alb dens face efervescență de CO2 dând soluție limpede toxică de Pb(NO3)2.",
        ),
        (
            "Basic lead(II) carbonate + Acetic acid",
            "Carbonat bazic de plumb(II) + Acid acetic",
            "Warm dilute acetic acid",
            &[("Pb3(OH)2(CO3)2", "s"), ("CH3COOH", "aq")],
            &[("Pb(CH3COO)2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "White solid dissolves with CO2 bubbling forming soluble lead(II) acetate.",
            "Solidul alb se dizolvă cu barbotare de CO2 formând acetat de plumb(II) solubil.",
        ),
        (
            "Dolomite + Hydrochloric acid",
            "Dolomit + Acid clorhidric",
            "Warm dilute HCl",
            &[("MgCa(CO3)2", "s"), ("HCl", "aq")],
            &[("MgCl2", "aq"), ("CaCl2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Dolomite rock reacts slower than calcite when cold, fizzing briskly on warming.",
            "Roca de dolomit reacționează mai lent decât calcitul la rece, dar face efervescență vioaie la cald.",
        ),
        (
            "Dolomite + Nitric acid",
            "Dolomit + Acid azotic",
            "Warm dilute HNO3",
            &[("MgCa(CO3)2", "s"), ("HNO3", "aq")],
            &[("Mg(NO3)2", "aq"), ("Ca(NO3)2", "aq"), ("H2O", "l"), ("CO2", "g")],
            "Carbonate rock dissolves smoothly with steady CO2 evolution.",
            "Roca carbonatică se dizolvă uniform cu degajare constantă de CO2.",
        ),
    ];
    for &(en, ro, cond, r, p, obs, ro_obs) in basic_carbonates {
        let ro_cond = match cond {
            "Room temperature, dilute acid" => "Temperatura camerei, acid diluat",
            "Warm aqueous acetic acid" => "Acid acetic apos cald",
            "Room temperature, dilute HNO3" => "Temperatura camerei, HNO3 diluat",
            "Warm dilute acetic acid" => "Acid acetic diluat cald",
            "Warm dilute HCl" => "HCl diluat cald",
            _ => "HNO3 diluat cald",
        };
        b.push_static(GasEvolution, en, ro, r, p, false, cond, ro_cond, obs, ro_obs);
    }

    // 1C. Metal sulfites, bisulfites & metabisulfites x non-oxidizing strong acids -> SO2(g)
    let sulfites: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Li", charge: 1, en: "Lithium", ro: "litiu" }, "s"),
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "s"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "s"),
        (CationSpec { sym: "NH4", charge: 1, en: "Ammonium", ro: "amoniu" }, "s"),
        (CationSpec { sym: "Mg", charge: 2, en: "Magnesium", ro: "magneziu" }, "s"),
        (CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" }, "s"),
        (CationSpec { sym: "Sr", charge: 2, en: "Strontium", ro: "stronțiu" }, "s"),
        (CationSpec { sym: "Ba", charge: 2, en: "Barium", ro: "bariu" }, "s"),
        (CationSpec { sym: "Zn", charge: 2, en: "Zinc", ro: "zinc" }, "s"),
        (CationSpec { sym: "Mn", charge: 2, en: "Manganese(II)", ro: "mangan(II)" }, "s"),
    ];

    for (cat, ph) in sulfites {
        let f = ionic_formula(cat.sym, cat.charge, "SO3", 2);
        for acid in GAS_ACIDS.iter().filter(|a| a.strong_for_sulfite) {
            if matches!(cat.sym, "Ba" | "Sr") && acid.anion == "SO4" {
                continue;
            }
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            b.push(
                GasEvolution,
                format!("{} sulfite + {}", cat.en, acid.en),
                format!("Sulfit de {} + {}", cat.ro, acid.ro),
                vec![(f.clone(), *ph), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f.clone(), s_ph), ("H2O".to_owned(), "l"), ("SO2".to_owned(), "g")],
                false,
                "Room temperature to gentle warming, fume hood".to_owned(),
                "Temp. camerei la încălzire ușoară, nișă".to_owned(),
                None,
                format!(
                    "Pungent choking SO2 gas evolves (burnt-match odor); {} ({}) remains.",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                ),
                format!(
                    "Se degajă SO2 gazos înțepător și sufocant (miros de chibrit ars); rămâne {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                ),
            );
        }
    }

    let bisulfites: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "aq"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "aq"),
        (CationSpec { sym: "NH4", charge: 1, en: "Ammonium", ro: "amoniu" }, "aq"),
        (CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" }, "aq"),
        (CationSpec { sym: "Mg", charge: 2, en: "Magnesium", ro: "magneziu" }, "aq"),
    ];

    for (cat, ph) in bisulfites {
        let f = ionic_formula(cat.sym, cat.charge, "HSO3", 1);
        for acid in GAS_ACIDS.iter().filter(|a| a.strong_for_sulfite) {
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            b.push(
                GasEvolution,
                format!("{} bisulfite + {}", cat.en, acid.en),
                format!("Bisulfit de {} + {}", cat.ro, acid.ro),
                vec![(f.clone(), *ph), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f.clone(), s_ph), ("H2O".to_owned(), "l"), ("SO2".to_owned(), "g")],
                false,
                "Room temperature, fume hood".to_owned(),
                "Temperatura camerei, nișă".to_owned(),
                None,
                format!(
                    "Sharp colorless SO2 gas bubbles out vigorously leaving {} ({}).",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                ),
                format!(
                    "SO2 gazos incolor și înțepător barbotează viguros lăsând {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                ),
            );
        }
    }

    // Metabisulfites (pyrosulfites) x strong acids -> SO2(g)
    let metabisulfites: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "s"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "s"),
    ];
    for (cat, ph) in metabisulfites {
        let f = ionic_formula(cat.sym, cat.charge, "S2O5", 2);
        for acid in GAS_ACIDS.iter().filter(|a| a.strong_for_sulfite) {
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            b.push(
                GasEvolution,
                format!("{} metabisulfite + {}", cat.en, acid.en),
                format!("Metabisulfit de {} + {}", cat.ro, acid.ro),
                vec![(f.clone(), *ph), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f.clone(), s_ph), ("H2O".to_owned(), "l"), ("SO2".to_owned(), "g")],
                false,
                "Room temperature, fume hood".to_owned(),
                "Temperatura camerei, nișă".to_owned(),
                None,
                format!(
                    "Copious pungent SO2 gas evolves (2 mol SO2 per mol metabisulfite); {} ({}) forms.",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                ),
                format!(
                    "Se degajă abundent SO2 gazos înțepător (2 mol SO2 per mol metabisulfit); rezultă {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                ),
            );
        }
    }

    // Thiosulfates x strong acids -> Salt + S(s) + SO2(g) + H2O(l) (sulfur clock)
    let thiosulfates: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "aq"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "aq"),
        (CationSpec { sym: "NH4", charge: 1, en: "Ammonium", ro: "amoniu" }, "aq"),
        (CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" }, "aq"),
        (CationSpec { sym: "Mg", charge: 2, en: "Magnesium", ro: "magneziu" }, "aq"),
    ];
    for (cat, ph) in thiosulfates {
        let f = ionic_formula(cat.sym, cat.charge, "S2O3", 2);
        for acid in GAS_ACIDS
            .iter()
            .filter(|a| matches!(a.anion, "Cl" | "Br" | "ClO4" | "PO4"))
        {
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            b.push(
                GasEvolution,
                format!("{} thiosulfate + {} (sulfur clock)", cat.en, acid.en),
                format!("Tiosulfat de {} + {} (ceasul cu sulf)", cat.ro, acid.ro),
                vec![(f.clone(), *ph), (acid.formula.to_owned(), acid.phase)],
                vec![
                    (salt_f, s_ph),
                    ("S".to_owned(), "s"),
                    ("SO2".to_owned(), "g"),
                    ("H2O".to_owned(), "l"),
                ],
                false,
                "Room temperature, fume hood".to_owned(),
                "Temperatura camerei, nișă".to_owned(),
                None,
                "Clear liquid turns opaque pale yellow as colloidal sulfur precipitates and pungent SO2 evolves.".to_owned(),
                "Lichidul limpede devine galben pal opac prin precipitarea sulfului coloidal și degajarea de SO2 înțepător.".to_owned(),
            );
        }
    }

    // 1D. Metal sulfides & hydrosulfides x non-oxidizing acids -> Salt + H2S(g)
    let reactive_sulfides: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Li", charge: 1, en: "Lithium", ro: "litiu" }, "s"),
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "aq"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "aq"),
        (CationSpec { sym: "NH4", charge: 1, en: "Ammonium", ro: "amoniu" }, "aq"),
        (CationSpec { sym: "Mg", charge: 2, en: "Magnesium", ro: "magneziu" }, "s"),
        (CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" }, "s"),
        (CationSpec { sym: "Sr", charge: 2, en: "Strontium", ro: "stronțiu" }, "s"),
        (CationSpec { sym: "Ba", charge: 2, en: "Barium", ro: "bariu" }, "s"),
    ];
    for (cat, ph) in reactive_sulfides {
        let f = ionic_formula(cat.sym, cat.charge, "S", 2);
        for acid in GAS_ACIDS.iter().filter(|a| !a.oxidizing && a.anion != "F") {
            if matches!(cat.sym, "Ba" | "Sr") && acid.anion == "SO4" {
                continue;
            }
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            b.push(
                GasEvolution,
                format!("{} sulfide + {}", cat.en, acid.en),
                format!("Sulfură de {} + {}", cat.ro, acid.ro),
                vec![(f.clone(), *ph), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f.clone(), s_ph), ("H2S".to_owned(), "g")],
                false,
                "Room temperature, fume hood (toxic H2S)".to_owned(),
                "Temperatura camerei, nișă (H2S toxic)".to_owned(),
                None,
                format!(
                    "Immediate bubbling of toxic rotten-egg H2S gas; {} ({}) forms.",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                ),
                format!(
                    "Barbotare imediată de H2S gazos toxic cu miros de ouă stricate; se formează {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                ),
            );
        }
    }

    let hydrosulfides: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "aq"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "aq"),
        (CationSpec { sym: "NH4", charge: 1, en: "Ammonium", ro: "amoniu" }, "aq"),
        (CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" }, "aq"),
    ];
    for (cat, ph) in hydrosulfides {
        let f = ionic_formula(cat.sym, cat.charge, "HS", 1);
        for acid in GAS_ACIDS
            .iter()
            .filter(|a| matches!(a.anion, "Cl" | "Br" | "SO4" | "ClO4" | "CH3COO" | "HCOO"))
        {
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            b.push(
                GasEvolution,
                format!("{} hydrosulfide + {}", cat.en, acid.en),
                format!("Hidrogenosulfură de {} + {}", cat.ro, acid.ro),
                vec![(f.clone(), *ph), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f.clone(), s_ph), ("H2S".to_owned(), "g")],
                false,
                "Room temperature, fume hood".to_owned(),
                "Temperatura camerei, nișă".to_owned(),
                None,
                format!(
                    "Brisk evolution of flammable toxic H2S gas leaving {} ({}).",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                ),
                format!(
                    "Degajare vioaie de H2S gazos toxic și inflamabil, lăsând {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                ),
            );
        }
    }

    // Acid-soluble transition/post-transition metal sulfides x strong non-oxidizing acids
    let metal_sulfides: &[(CationSpec, &'static str, &'static str)] = &[
        (
            CationSpec { sym: "Fe", charge: 2, en: "Iron(II)", ro: "fier(II)" },
            "Dark gray-black FeS dissolves to pale green solution releasing H2S.",
            "FeS cenușiu-negru se dizolvă într-o soluție verde pal degajând H2S.",
        ),
        (
            CationSpec { sym: "Mn", charge: 2, en: "Manganese(II)", ro: "mangan(II)" },
            "Flesh-pink MnS dissolves readily emitting colorless toxic H2S gas.",
            "MnS roz-pal se dizolvă ușor eliberând H2S gazos incolor și toxic.",
        ),
        (
            CationSpec { sym: "Zn", charge: 2, en: "Zinc", ro: "zinc" },
            "White ZnS dissolves steadily with vigorous H2S gas evolution.",
            "ZnS alb se dizolvă constant cu degajare viguroasă de H2S gazos.",
        ),
        (
            CationSpec { sym: "Cd", charge: 2, en: "Cadmium", ro: "cadmiu" },
            "Yellow CdS dissolves in warm concentrated acid evolving toxic H2S.",
            "CdS galben se dizolvă în acid concentrat cald degajând H2S toxic.",
        ),
        (
            CationSpec { sym: "Sn", charge: 2, en: "Tin(II)", ro: "staniu(II)" },
            "Dark brown SnS dissolves in warm strong acid liberating H2S gas.",
            "SnS brun închis se dizolvă în acid tare cald eliberând H2S gazos.",
        ),
        (
            CationSpec { sym: "Sb", charge: 3, en: "Antimony(III)", ro: "stibiu(III)" },
            "Orange-red stibnite dissolves in warm conc. acid evolving H2S.",
            "Stibina roșu-portocalie se dizolvă în acid conc. cald degajând H2S.",
        ),
    ];
    for (cat, obs, ro_obs) in metal_sulfides {
        let f = ionic_formula(cat.sym, cat.charge, "S", 2);
        for acid in GAS_ACIDS
            .iter()
            .filter(|a| matches!(a.anion, "Cl" | "Br" | "SO4" | "ClO4"))
        {
            if cat.sym == "Sb" && !matches!(acid.anion, "Cl" | "Br") {
                continue;
            }
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            let (cond, ro_cond) = if matches!(cat.sym, "Cd" | "Sn" | "Sb") {
                ("Warm conc. acid, fume hood", "Acid conc. cald, nișă")
            } else {
                ("Room temperature, fume hood", "Temperatura camerei, nișă")
            };
            b.push(
                GasEvolution,
                format!("{} sulfide + {}", cat.en, acid.en),
                format!("Sulfură de {} + {}", cat.ro, acid.ro),
                vec![(f.clone(), "s"), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f, s_ph), ("H2S".to_owned(), "g")],
                false,
                cond.to_owned(),
                ro_cond.to_owned(),
                None,
                (*obs).to_owned(),
                (*ro_obs).to_owned(),
            );
        }
    }

    // 1E. Metal cyanides x acids -> Salt + HCN(g) (strictly fume hood!)
    let cyanides: &[(CationSpec, &'static str)] = &[
        (CationSpec { sym: "Li", charge: 1, en: "Lithium", ro: "litiu" }, "aq"),
        (CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" }, "aq"),
        (CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" }, "aq"),
        (CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" }, "s"),
        (CationSpec { sym: "Ba", charge: 2, en: "Barium", ro: "bariu" }, "aq"),
        (CationSpec { sym: "Mg", charge: 2, en: "Magnesium", ro: "magneziu" }, "aq"),
        (CationSpec { sym: "Zn", charge: 2, en: "Zinc", ro: "zinc" }, "s"),
    ];
    for (cat, ph) in cyanides {
        let f = ionic_formula(cat.sym, cat.charge, "CN", 1);
        for acid in GAS_ACIDS
            .iter()
            .filter(|a| matches!(a.anion, "Cl" | "Br" | "SO4" | "ClO4" | "CH3COO" | "HCOO"))
        {
            let salt_f = salt_formula(cat.sym, cat.charge, acid.anion, acid.a_charge);
            let s_ph = salt_phase(cat.sym, acid.anion);
            b.push(
                GasEvolution,
                format!("{} cyanide + {} (HCN hazard)", cat.en, acid.en),
                format!("Cianură de {} + {} (pericol HCN)", cat.ro, acid.ro),
                vec![(f.clone(), *ph), (acid.formula.to_owned(), acid.phase)],
                vec![(salt_f.clone(), s_ph), ("HCN".to_owned(), "g")],
                false,
                "Room temperature, sealed fume hood (lethal HCN gas)".to_owned(),
                "Temperatura camerei, nișă etanșă (HCN gazos letal)".to_owned(),
                None,
                format!(
                    "Hazardous release of volatile lethal HCN gas (bitter-almond odor); {} ({}) forms.",
                    en_salt_name(cat.en, acid.salt_en),
                    salt_f
                ),
                format!(
                    "Degajare extrem de periculoasă de HCN gazos volatil și letal (miros de migdale amare); rezultă {} ({}).",
                    ro_salt_name(cat.ro, acid.salt_ro),
                    salt_f
                ),
            );
        }
    }

    // 1F. Ammonium salts x strong bases -> Salt + NH3(g) + H2O(l)
    struct Nh4Salt {
        formula: &'static str,
        phase: &'static str,
        en: &'static str,
        ro: &'static str,
        anion: &'static str,
        a_charge: u8,
        salt_en: &'static str,
        salt_ro: &'static str,
    }
    let nh4_salts: &[Nh4Salt] = &[
        Nh4Salt { formula: "NH4Cl", phase: "aq", en: "Ammonium chloride", ro: "Clorură de amoniu", anion: "Cl", a_charge: 1, salt_en: "chloride", salt_ro: "clorură" },
        Nh4Salt { formula: "NH4Br", phase: "aq", en: "Ammonium bromide", ro: "Bromură de amoniu", anion: "Br", a_charge: 1, salt_en: "bromide", salt_ro: "bromură" },
        Nh4Salt { formula: "NH4I", phase: "aq", en: "Ammonium iodide", ro: "Iodură de amoniu", anion: "I", a_charge: 1, salt_en: "iodide", salt_ro: "iodură" },
        Nh4Salt { formula: "NH4F", phase: "aq", en: "Ammonium fluoride", ro: "Fluorură de amoniu", anion: "F", a_charge: 1, salt_en: "fluoride", salt_ro: "fluorură" },
        Nh4Salt { formula: "NH4NO3", phase: "aq", en: "Ammonium nitrate", ro: "Azotat de amoniu", anion: "NO3", a_charge: 1, salt_en: "nitrate", salt_ro: "azotat" },
        Nh4Salt { formula: "NH4ClO4", phase: "aq", en: "Ammonium perchlorate", ro: "Perclorat de amoniu", anion: "ClO4", a_charge: 1, salt_en: "perchlorate", salt_ro: "perclorat" },
        Nh4Salt { formula: "(NH4)2SO4", phase: "aq", en: "Ammonium sulfate", ro: "Sulfat de amoniu", anion: "SO4", a_charge: 2, salt_en: "sulfate", salt_ro: "sulfat" },
        Nh4Salt { formula: "(NH4)2CO3", phase: "aq", en: "Ammonium carbonate", ro: "Carbonat de amoniu", anion: "CO3", a_charge: 2, salt_en: "carbonate", salt_ro: "carbonat" },
        Nh4Salt { formula: "NH4HCO3", phase: "aq", en: "Ammonium bicarbonate", ro: "Bicarbonat de amoniu", anion: "CO3", a_charge: 2, salt_en: "carbonate", salt_ro: "carbonat" },
        Nh4Salt { formula: "(NH4)3PO4", phase: "aq", en: "Ammonium phosphate", ro: "Fosfat de amoniu", anion: "PO4", a_charge: 3, salt_en: "phosphate", salt_ro: "fosfat" },
        Nh4Salt { formula: "CH3COONH4", phase: "aq", en: "Ammonium acetate", ro: "Acetat de amoniu", anion: "CH3COO", a_charge: 1, salt_en: "acetate", salt_ro: "acetat" },
        Nh4Salt { formula: "HCOONH4", phase: "aq", en: "Ammonium formate", ro: "Formiat de amoniu", anion: "HCOO", a_charge: 1, salt_en: "formate", salt_ro: "formiat" },
        Nh4Salt { formula: "(NH4)2C2O4", phase: "aq", en: "Ammonium oxalate", ro: "Oxalat de amoniu", anion: "C2O4", a_charge: 2, salt_en: "oxalate", salt_ro: "oxalat" },
        Nh4Salt { formula: "NH4SCN", phase: "aq", en: "Ammonium thiocyanate", ro: "Tiocianat de amoniu", anion: "SCN", a_charge: 1, salt_en: "thiocyanate", salt_ro: "tiocianat" },
    ];

    let strong_bases: &[CationSpec] = &[
        CationSpec { sym: "Li", charge: 1, en: "Lithium", ro: "litiu" },
        CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" },
        CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" },
        CationSpec { sym: "Rb", charge: 1, en: "Rubidium", ro: "rubidiu" },
        CationSpec { sym: "Cs", charge: 1, en: "Cesium", ro: "cesiu" },
        CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" },
        CationSpec { sym: "Sr", charge: 2, en: "Strontium", ro: "stronțiu" },
        CationSpec { sym: "Ba", charge: 2, en: "Barium", ro: "bariu" },
    ];

    for salt in nh4_salts {
        for base in strong_bases {
            let base_f = ionic_formula(base.sym, base.charge, "OH", 1);
            let prod_f = salt_formula(base.sym, base.charge, salt.anion, salt.a_charge);
            let p_ph = salt_phase(base.sym, salt.anion);
            let base_ph = if base.sym == "Ca" { "s" } else { "aq" };
            let obs = if p_ph == "s" {
                format!(
                    "Pungent NH3 gas evolves (turns damp red litmus blue) while white {} ({}) precipitates.",
                    en_salt_name(base.en, salt.salt_en),
                    prod_f
                )
            } else {
                format!(
                    "Sharp alkaline NH3 gas evolves (white fumes with HCl vapor); clear {} ({}) forms.",
                    en_salt_name(base.en, salt.salt_en),
                    prod_f
                )
            };
            let ro_obs = if p_ph == "s" {
                format!(
                    "Se degajă NH3 gazos înțepător (albăstrește turnesolul roșu umed) și se separă precipitat alb de {} ({}).",
                    ro_salt_name(base.ro, salt.salt_ro),
                    prod_f
                )
            } else {
                format!(
                    "Se degajă NH3 gazos alcalin înțepător (fum alb cu vaporii de HCl); rămâne {} ({}) limpede.",
                    ro_salt_name(base.ro, salt.salt_ro),
                    prod_f
                )
            };
            b.push(
                GasEvolution,
                format!("{} + {} hydroxide", salt.en, base.en),
                format!("{} + Hidroxid de {}", salt.ro, base.ro),
                vec![(salt.formula.to_owned(), salt.phase), (base_f, base_ph)],
                vec![(prod_f, p_ph), ("NH3".to_owned(), "g"), ("H2O".to_owned(), "l")],
                false,
                "Gentle warming, fume hood".to_owned(),
                "Încălzire ușoară, nișă".to_owned(),
                None,
                obs,
                ro_obs,
            );
        }
    }

    // 1G. Additional classic gas evolutions (nitrites, azides, fluorides, formates, oxalates)
    let misc_gas: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        (
            "Sodium nitrite + Hydrochloric acid (NO/NO2 evolution)",
            "Azotit de sodiu + Acid clorhidric (degajare NO/NO2)",
            &[("NaNO2", "aq"), ("HCl", "aq")],
            &[("NaCl", "aq"), ("NO", "g"), ("NO2", "g"), ("H2O", "l")],
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Unstable HNO2 immediately decomposes evolving brown-red NO2 and colorless NO gases.",
            "Acidul azotos instabil se descompune imediat degajând NO2 brun-roșcat și NO incolor.",
        ),
        (
            "Potassium nitrite + Sulfuric acid (NO/NO2 evolution)",
            "Azotit de potasiu + Acid sulfuric (degajare NO/NO2)",
            &[("KNO2", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("NO", "g"), ("NO2", "g"), ("H2O", "l")],
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Pale blue aqueous HNO2 decomposes briskly into toxic brown nitrogen oxides.",
            "HNO2 apos albastru pal se descompune rapid în oxizi de azot bruni toxici.",
        ),
        (
            "Sodium nitrite + Sulfuric acid (NO/NO2 evolution)",
            "Azotit de sodiu + Acid sulfuric (degajare NO/NO2)",
            &[("NaNO2", "aq"), ("H2SO4", "aq")],
            &[("Na2SO4", "aq"), ("NO", "g"), ("NO2", "g"), ("H2O", "l")],
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Brisk bubbling of brown NO2 and NO gases from acidified nitrite solution.",
            "Barbotare vioaie de NO2 brun și NO gazos din soluția acidulată de azotit.",
        ),
        (
            "Sodium azide + Hydrochloric acid (hydrazoic acid)",
            "Azidă de sodiu + Acid clorhidric (acid hidrazoic)",
            &[("NaN3", "aq"), ("HCl", "aq")],
            &[("NaCl", "aq"), ("HN3", "g")],
            "Cold dilute acid, blast shield & fume hood",
            "Acid diluat rece, ecran de protecție și nișă",
            "Releases volatile, highly toxic and shock-sensitive hydrazoic acid vapor.",
            "Eliberează vapori volatili, extrem de toxici și sensibili la șoc de acid hidrazoic.",
        ),
        (
            "Potassium azide + Sulfuric acid",
            "Azidă de potasiu + Acid sulfuric",
            &[("KN3", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("HN3", "g")],
            "Cold dilute acid, fume hood",
            "Acid diluat rece, nișă",
            "Generates volatile pungent HN3 vapor in strongly acidic medium.",
            "Generează vapori volatili înțepători de HN3 în mediu puternic acid.",
        ),
        (
            "Sodium fluoride + Conc. sulfuric acid (HF evolution)",
            "Fluorură de sodiu + Acid sulfuric conc. (degajare HF)",
            &[("NaF", "s"), ("H2SO4", "l")],
            &[("Na2SO4", "s"), ("HF", "g")],
            "150-200 C, PTFE/lead apparatus, fume hood",
            "150-200 C, aparatură PTFE/plumb, nișă",
            "Evolves highly corrosive fuming HF gas that etches silica glass.",
            "Degajă HF gazos fumegant extrem de coroziv care atacă sticla.",
        ),
        (
            "Potassium fluoride + Conc. sulfuric acid",
            "Fluorură de potasiu + Acid sulfuric conc.",
            &[("KF", "s"), ("H2SO4", "l")],
            &[("K2SO4", "s"), ("HF", "g")],
            "150-200 C, PTFE apparatus, fume hood",
            "150-200 C, aparatură PTFE, nișă",
            "Corrosive colorless HF gas streams off leaving dry potassium sulfate.",
            "HF gazos incolor și coroziv se degajă lăsând sulfat de potasiu uscat.",
        ),
        (
            "Magnesium fluoride + Conc. sulfuric acid",
            "Fluorură de magneziu + Acid sulfuric conc.",
            &[("MgF2", "s"), ("H2SO4", "l")],
            &[("MgSO4", "s"), ("HF", "g")],
            "200 C, fume hood",
            "200 C, nișă",
            "White MgF2 reacts smoothly with hot conc. H2SO4 releasing HF gas.",
            "MgF2 alb reacționează uniform cu H2SO4 conc. fierbinte degajând HF gazos.",
        ),
        (
            "Barium fluoride + Conc. sulfuric acid",
            "Fluorură de bariu + Acid sulfuric conc.",
            &[("BaF2", "s"), ("H2SO4", "l")],
            &[("BaSO4", "s"), ("HF", "g")],
            "200 C, fume hood",
            "200 C, nișă",
            "Dense white BaSO4 forms while pungent corrosive HF gas escapes.",
            "Se formează BaSO4 alb dens în timp ce se degajă HF gazos coroziv.",
        ),
        (
            "Sodium formate + Conc. sulfuric acid (CO generator)",
            "Formiat de sodiu + Acid sulfuric conc. (generator CO)",
            &[("HCOONa", "s"), ("H2SO4", "l")],
            &[("Na2SO4", "s"), ("CO", "g"), ("H2O", "l")],
            "60-80 C, fume hood (toxic CO)",
            "60-80 C, nișă (CO toxic)",
            "Dehydration yields steady colorless odorless carbon monoxide gas.",
            "Deshidratarea produce un flux constant de monoxid de carbon incolor și inodor.",
        ),
        (
            "Potassium formate + Conc. sulfuric acid",
            "Formiat de potasiu + Acid sulfuric conc.",
            &[("HCOOK", "s"), ("H2SO4", "l")],
            &[("K2SO4", "s"), ("CO", "g"), ("H2O", "l")],
            "60-80 C, fume hood",
            "60-80 C, nișă",
            "Clean laboratory dehydration liberating flammable toxic CO gas.",
            "Deshidratare curată de laborator cu degajare de CO gazos toxic și inflamabil.",
        ),
        (
            "Sodium oxalate + Conc. sulfuric acid (CO + CO2)",
            "Oxalat de sodiu + Acid sulfuric conc. (CO + CO2)",
            &[("Na2C2O4", "s"), ("H2SO4", "l")],
            &[("Na2SO4", "s"), ("CO", "g"), ("CO2", "g"), ("H2O", "l")],
            "100-140 C, fume hood",
            "100-140 C, nișă",
            "Evolves an equimolar stream of CO and CO2; CO2 can be scrubbed with KOH.",
            "Degajă un flux echimolar de CO și CO2; CO2 poate fi reținut cu KOH.",
        ),
        (
            "Potassium oxalate + Conc. sulfuric acid (CO + CO2)",
            "Oxalat de potasiu + Acid sulfuric conc. (CO + CO2)",
            &[("K2C2O4", "s"), ("H2SO4", "l")],
            &[("K2SO4", "s"), ("CO", "g"), ("CO2", "g"), ("H2O", "l")],
            "100-140 C, fume hood",
            "100-140 C, nișă",
            "Hot conc. H2SO4 dehydrates oxalate cleanly into CO and CO2 gases.",
            "H2SO4 conc. fierbinte deshidratează curat oxalatul în gazele CO și CO2.",
        ),
        (
            "Potassium chloride + Conc. sulfuric acid (HCl evolution)",
            "Clorură de potasiu + Acid sulfuric conc. (degajare HCl)",
            &[("KCl", "s"), ("H2SO4", "l")],
            &[("KHSO4", "s"), ("HCl", "g")],
            "Gentle heating, fume hood",
            "Încălzire ușoară, nișă",
            "Dense white acidic fumes of HCl gas stream from solid KCl.",
            "Vapori albi denși acizi de HCl gazos se degajă din KCl solid.",
        ),
        (
            "Calcium chloride + Conc. sulfuric acid",
            "Clorură de calciu + Acid sulfuric conc.",
            &[("CaCl2", "s"), ("H2SO4", "l")],
            &[("CaSO4", "s"), ("HCl", "g")],
            "Warming, fume hood",
            "Încălzire, nișă",
            "Dry CaCl2 evolves vigorous steamy HCl gas leaving anhydrous CaSO4.",
            "CaCl2 uscat degajă viguros HCl gazos fumegant lăsând CaSO4 anhidru.",
        ),
        (
            "Sodium nitrate + Conc. sulfuric acid (HNO3 vapor)",
            "Azotat de sodiu + Acid sulfuric conc. (vapori HNO3)",
            &[("NaNO3", "s"), ("H2SO4", "l")],
            &[("NaHSO4", "s"), ("HNO3", "g")],
            "120-150 C, all-glass retort",
            "120-150 C, retortă integral din sticlă",
            "Distills fuming nitric acid vapor from Chile saltpeter.",
            "Distilă vapori de acid azotic fumans din salpetrul de Chile.",
        ),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in misc_gas {
        b.push_static(GasEvolution, en, ro, r, p, false, cond, ro_cond, obs, ro_obs);
    }
}

// ============================================================================
// 2. REDOX
// ============================================================================

fn gen_redox(b: &mut Builder) {
    // 2A. Acidified, neutral & alkaline KMnO4 / NaMnO4 oxidations
    let permanganates: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("KMnO4", "Potassium", "potasiu", "K2SO4", "KCl", "KClO4"),
        ("NaMnO4", "Sodium", "sodiu", "Na2SO4", "NaCl", "NaClO4"),
    ];
    for &(pm, m_en, m_ro, mso4, mcl, mclo4) in permanganates {
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Iron(II) sulfate (acidic)"),
            &format!("Permanganat de {m_ro} + Sulfat de fier(II) (acid)"),
            &[(pm, "aq"), ("FeSO4", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("Fe2(SO4)3", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified with H2SO4",
            "Temp. camerei, acidulat cu H2SO4",
            "Intense violet permanganate decolorizes rapidly to faint pink-yellow ferric solution.",
            "Permanganatul violet intens se decolorează rapid la o soluție ferică slab gălbuie.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Tin(II) sulfate (acidic)"),
            &format!("Permanganat de {m_ro} + Sulfat de staniu(II) (acid)"),
            &[(pm, "aq"), ("SnSO4", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("Sn(SO4)2", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified with H2SO4",
            "Temp. camerei, acidulat cu H2SO4",
            "Purple MnO4- fades instantly as Sn(II) oxidizes cleanly to Sn(IV).",
            "MnO4- violet dispare instantaneu pe măsură ce Sn(II) se oxidează curat la Sn(IV).",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Oxalic acid (acidic)"),
            &format!("Permanganat de {m_ro} + Acid oxalic (acid)"),
            &[(pm, "aq"), ("H2C2O4", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("CO2", "g"), ("H2O", "l")],
            false,
            "~60 C, acidified with H2SO4",
            "~60 C, acidulat cu H2SO4",
            "Autocatalytic by Mn2+: violet liquid clears with steady CO2 effervescence.",
            "Autocatalitică prin Mn2+: lichidul violet se limpezește cu efervescență constantă de CO2.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Formic acid (acidic)"),
            &format!("Permanganat de {m_ro} + Acid formic (acid)"),
            &[(pm, "aq"), ("HCOOH", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("CO2", "g"), ("H2O", "l")],
            false,
            "Warm acidified aqueous solution",
            "Soluție apoasă acidulată caldă",
            "Purple permanganate oxidizes formic acid completely to CO2 gas.",
            "Permanganatul violet oxidează complet acidul formic la CO2 gazos.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Hydroiodic acid"),
            &format!("Permanganat de {m_ro} + Acid iodhidric"),
            &[(pm, "aq"), ("HI", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("I2", "s"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Violet color shifts immediately to dark brown iodine suspension.",
            "Culoarea violetă virează imediat într-o suspensie brun închis de iod.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Hydrobromic acid (acidic)"),
            &format!("Permanganat de {m_ro} + Acid bromhidric (acid)"),
            &[(pm, "aq"), ("HBr", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("Br2", "aq"), ("H2O", "l")],
            false,
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Violet permanganate turns amber-orange as liquid bromine is liberated.",
            "Permanganatul violet devine portocaliu-chihlimbar pe măsură ce se eliberează brom.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Conc. hydrochloric acid"),
            &format!("Permanganat de {m_ro} + Acid clorhidric conc."),
            &[(pm, "s"), ("HCl", "aq")],
            &[(mcl, "aq"), ("MnCl2", "aq"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Dark violet salt reacts briskly liberating toxic yellow-green Cl2 gas.",
            "Sarea violet închis reacționează vioi degajând Cl2 gazos toxic galben-verzui.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Sulfur dioxide"),
            &format!("Permanganat de {m_ro} + Dioxid de sulf"),
            &[(pm, "aq"), ("SO2", "g"), ("H2O", "l")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("H2SO4", "aq")],
            false,
            "Room temperature, gas bubbling",
            "Temperatura camerei, barbotare gaz",
            "Classic SO2 test: purple permanganate turns completely colorless.",
            "Test clasic pentru SO2: permanganatul violet se decolorează complet.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Hydrogen sulfide (HClO4-acidified)"),
            &format!("Permanganat de {m_ro} + Hidrogen sulfurat (acidulat cu HClO4)"),
            &[(pm, "aq"), ("H2S", "g"), ("HClO4", "aq")],
            &[(mclo4, "aq"), ("Mn(ClO4)2", "aq"), ("S", "s"), ("H2O", "l")],
            false,
            "Room temp, HClO4-acidified aqueous, hood",
            "Temp. camerei, apos acidulat cu HClO4, nișă",
            "Purple solution decolorizes while precipitating milky yellow elemental sulfur.",
            "Soluția violetă se decolorează depunând sulf elementar galben lăptos.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Nitrous acid"),
            &format!("Permanganat de {m_ro} + Acid azotos"),
            &[(pm, "aq"), ("HNO2", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("HNO3", "aq"), ("H2O", "l")],
            false,
            "Warm acidified aqueous",
            "Apos acidulat cald",
            "Permanganate rapidly oxidizes nitrous acid to nitric acid with decolorization.",
            "Permanganatul oxidează rapid acidul azotos la acid azotic cu decolorare.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Ethanol (acidic oxidation)"),
            &format!("Permanganat de {m_ro} + Etanol (oxidare acidă)"),
            &[(pm, "aq"), ("C2H5OH", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("CH3COOH", "aq"), ("H2O", "l")],
            false,
            "Warm acidified aqueous",
            "Apos acidulat cald",
            "Purple solution clears as ethanol oxidizes to vinegar-scented acetic acid.",
            "Soluția violetă se decolorează pe măsură ce etanolul se oxidează la acid acetic.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Acetaldehyde (acidic)"),
            &format!("Permanganat de {m_ro} + Acetaldehidă (acid)"),
            &[(pm, "aq"), ("CH3CHO", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("CH3COOH", "aq"), ("H2O", "l")],
            false,
            "Room temp to warm, acidified",
            "Temp. camerei la cald, acidulat",
            "Rapid decolorization of permanganate oxidizing aldehyde to acetic acid.",
            "Decolorare rapidă a permanganatului ce oxidează aldehida la acid acetic.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Formaldehyde (acidic)"),
            &format!("Permanganat de {m_ro} + Formaldehidă (acid)"),
            &[(pm, "aq"), ("HCHO", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("CO2", "g"), ("H2O", "l")],
            false,
            "Warm acidified aqueous, hood",
            "Apos acidulat cald, nișă",
            "Vigorous decolorization oxidizing formaldehyde all the way to CO2.",
            "Decolorare viguroasă oxidând formaldehida complet până la CO2.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} permanganate + Methanol (complete oxidation)"),
            &format!("Permanganat de {m_ro} + Metanol (oxidare completă)"),
            &[(pm, "aq"), ("CH3OH", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("MnSO4", "aq"), ("CO2", "g"), ("H2O", "l")],
            false,
            "Reflux, acidified aqueous",
            "Reflux, apos acidulat",
            "Purple color fades releasing CO2 bubbles as methanol mineralizes completely.",
            "Culoarea violetă dispare cu bule de CO2 la mineralizarea completă a metanolului.",
        );
    }

    // Specific KMnO4 acid / neutral / alkaline classic reactions
    let kmno4_extra: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        (
            "Potassium permanganate + Potassium iodide (acidic)",
            "Permanganat de potasiu + Iodură de potasiu (acid)",
            &[("KMnO4", "aq"), ("KI", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("MnSO4", "aq"), ("I2", "s"), ("H2O", "l")],
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Violet liquid turns dark brown as iodide oxidizes quantitatively to iodine.",
            "Lichidul violet devine brun închis prin oxidarea cantitativă a iodurii la iod.",
        ),
        (
            "Potassium permanganate + Potassium bromide (acidic)",
            "Permanganat de potasiu + Bromură de potasiu (acid)",
            &[("KMnO4", "aq"), ("KBr", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("MnSO4", "aq"), ("Br2", "aq"), ("H2O", "l")],
            "Warm acidified aqueous, hood",
            "Apos acidulat cald, nișă",
            "Purple shifts to reddish-orange aqueous bromine with pungent vapors.",
            "Violetul trece în brom apos roșu-portocaliu cu vapori înțepători.",
        ),
        (
            "Potassium permanganate + Potassium sulfite (acidic)",
            "Permanganat de potasiu + Sulfit de potasiu (acid)",
            &[("KMnO4", "aq"), ("K2SO3", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("MnSO4", "aq"), ("H2O", "l")],
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Instant decolorization as sulfite oxidizes cleanly to sulfate.",
            "Decolorare instantanee pe măsură ce sulfitul se oxidează curat la sulfat.",
        ),
        (
            "Potassium permanganate + Potassium nitrite (acidic)",
            "Permanganat de potasiu + Azotit de potasiu (acid)",
            &[("KMnO4", "aq"), ("KNO2", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("MnSO4", "aq"), ("KNO3", "aq"), ("H2O", "l")],
            "~40 C, acidified aqueous",
            "~40 C, apos acidulat",
            "Permanganate oxidizes nitrite to nitrate, decolorizing sharply at endpoint.",
            "Permanganatul oxidează azotitul la azotat, decolorându-se net la echivalență.",
        ),
        (
            "Potassium permanganate + Potassium oxalate (acidic)",
            "Permanganat de potasiu + Oxalat de potasiu (acid)",
            &[("KMnO4", "aq"), ("K2C2O4", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("MnSO4", "aq"), ("CO2", "g"), ("H2O", "l")],
            "~60 C, acidified aqueous",
            "~60 C, apos acidulat",
            "Violet drops clear with CO2 bubbling in standard permanganometric titration.",
            "Picăturile violete se decolorează cu bule de CO2 în titrarea permanganometrică.",
        ),
        (
            "Potassium permanganate + Potassium ferrocyanide (acidic)",
            "Permanganat de potasiu + Ferocianură de potasiu (acid)",
            &[("KMnO4", "aq"), ("K4[Fe(CN)6]", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("MnSO4", "aq"), ("K3[Fe(CN)6]", "aq"), ("H2O", "l")],
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Pale yellow ferrocyanide shifts to deep yellow-orange ferricyanide.",
            "Ferocianura galben pal trece în fericianură galben-portocalie intensă.",
        ),
        (
            "Potassium permanganate + Arsenic trioxide (standardization)",
            "Permanganat de potasiu + Trioxid de arsen (etalonare)",
            &[("KMnO4", "aq"), ("As2O3", "s"), ("H2SO4", "aq"), ("H2O", "l")],
            &[("K2SO4", "aq"), ("MnSO4", "aq"), ("H3AsO4", "aq")],
            "~50 C, trace KI catalyst, fume hood",
            "~50 C, urme catalizator KI, nișă",
            "Primary-standard redox titration decolorizing permanganate cleanly.",
            "Titrare redox etalon primar ce decolorează curat permanganatul.",
        ),
        (
            "Potassium permanganate + Sodium arsenite (acidic)",
            "Permanganat de potasiu + Arsenit de sodiu (acid)",
            &[("KMnO4", "aq"), ("Na3AsO3", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("MnSO4", "aq"), ("Na3AsO4", "aq"), ("H2O", "l")],
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Purple MnO4- rapidly oxidizes As(III) to As(V) with decolorization.",
            "MnO4- violet oxidează rapid As(III) la As(V) cu decolorare.",
        ),
        (
            "Potassium permanganate + Manganese(II) sulfate (Guyard reaction)",
            "Permanganat de potasiu + Sulfat de mangan(II) (reacția Guyard)",
            &[("KMnO4", "aq"), ("MnSO4", "aq"), ("H2O", "l")],
            &[("MnO2", "s"), ("K2SO4", "aq"), ("H2SO4", "aq")],
            "~80 C, neutral aqueous",
            "~80 C, apos neutru",
            "Comproportionation of Mn(+7) and Mn(+2) precipitates dark brown MnO2.",
            "Comproporționarea Mn(+7) cu Mn(+2) precipită MnO2 brun închis.",
        ),
        (
            "Potassium permanganate + Potassium iodide (neutral -> I2)",
            "Permanganat de potasiu + Iodură de potasiu (neutru -> I2)",
            &[("KMnO4", "aq"), ("KI", "aq"), ("H2O", "l")],
            &[("MnO2", "s"), ("I2", "s"), ("KOH", "aq")],
            "Room temperature, neutral aqueous",
            "Temperatura camerei, apos neutru",
            "Forms dark brown MnO2 precipitate, liberated I2, and alkaline solution.",
            "Formează precipitat brun închis de MnO2, iod eliberat și soluție alcalină.",
        ),
        (
            "Potassium permanganate + Potassium iodide (alkaline -> iodate)",
            "Permanganat de potasiu + Iodură de potasiu (alcalin -> iodat)",
            &[("KMnO4", "aq"), ("KI", "aq"), ("H2O", "l")],
            &[("MnO2", "s"), ("KIO3", "aq"), ("KOH", "aq")],
            "Warm weakly alkaline aqueous",
            "Apos slab alcalin cald",
            "Purple fades completely depositing dark brown MnO2 while forming KIO3.",
            "Violetul dispare complet depunând MnO2 brun închis și formând KIO3.",
        ),
        (
            "Potassium permanganate + Sodium sulfite (neutral -> MnO2)",
            "Permanganat de potasiu + Sulfit de sodiu (neutru -> MnO2)",
            &[("KMnO4", "aq"), ("Na2SO3", "aq"), ("H2O", "l")],
            &[("MnO2", "s"), ("Na2SO4", "aq"), ("KOH", "aq")],
            "Room temperature, neutral aqueous",
            "Temperatura camerei, apos neutru",
            "Purple color yields a cloudy dark-brown MnO2 suspension.",
            "Culoarea violetă lasă o suspensie tulbure brun închis de MnO2.",
        ),
        (
            "Potassium permanganate + Sodium sulfite (strongly alkaline -> manganate)",
            "Permanganat de potasiu + Sulfit de sodiu (puternic alcalin -> manganat)",
            &[("KMnO4", "aq"), ("Na2SO3", "aq"), ("KOH", "aq")],
            &[("K2MnO4", "aq"), ("Na2SO4", "aq"), ("H2O", "l")],
            "Room temp, conc. KOH (>2 M)",
            "Temp. camerei, KOH conc. (>2 M)",
            "Dramatic color shift from purple MnO4- to vivid emerald-green MnO4^2-.",
            "Viraj spectaculos de la MnO4- violet la MnO4^2- verde-smarald intens.",
        ),
        (
            "Potassium permanganate + Sodium nitrite (strongly alkaline -> manganate)",
            "Permanganat de potasiu + Azotit de sodiu (puternic alcalin -> manganat)",
            &[("KMnO4", "aq"), ("NaNO2", "aq"), ("KOH", "aq")],
            &[("K2MnO4", "aq"), ("NaNO3", "aq"), ("H2O", "l")],
            "Room temp, conc. KOH",
            "Temp. camerei, KOH conc.",
            "Purple permanganate reduces selectively by one electron to green K2MnO4.",
            "Permanganatul violet se reduce selectiv cu un electron la K2MnO4 verde.",
        ),
        (
            "Potassium permanganate + Sodium nitrite (neutral -> MnO2)",
            "Permanganat de potasiu + Azotit de sodiu (neutru -> MnO2)",
            &[("KMnO4", "aq"), ("NaNO2", "aq"), ("H2O", "l")],
            &[("MnO2", "s"), ("NaNO3", "aq"), ("KOH", "aq")],
            "Warm neutral aqueous",
            "Apos neutru cald",
            "Deposits flocculent brown MnO2 while oxidizing nitrite to nitrate.",
            "Depune MnO2 brun floculent oxidând azotitul la azotat.",
        ),
        (
            "Potassium permanganate + Ethene (Baeyer unsaturation test)",
            "Permanganat de potasiu + Etenă (testul Baeyer de nesaturare)",
            &[("KMnO4", "aq"), ("C2H4", "g"), ("H2O", "l")],
            &[("MnO2", "s"), ("C2H4(OH)2", "aq"), ("KOH", "aq")],
            "Cold dilute neutral KMnO4",
            "KMnO4 neutru diluat rece",
            "Classic Baeyer test: purple vanishes and brown MnO2 precipitates as glycol forms.",
            "Testul clasic Baeyer: violetul dispare și precipită MnO2 brun formând etilenglicol.",
        ),
        (
            "Potassium permanganate + Propene (Baeyer test)",
            "Permanganat de potasiu + Propenă (testul Baeyer)",
            &[("KMnO4", "aq"), ("C3H6", "g"), ("H2O", "l")],
            &[("MnO2", "s"), ("C3H6(OH)2", "aq"), ("KOH", "aq")],
            "Cold dilute neutral KMnO4",
            "KMnO4 neutru diluat rece",
            "Rapid decolorization with brown MnO2 confirms the alkene double bond.",
            "Decolorarea rapidă cu MnO2 brun confirmă legătura dublă alchenică.",
        ),
        (
            "Potassium permanganate + Sodium thiosulfate (neutral)",
            "Permanganat de potasiu + Tiosulfat de sodiu (neutru)",
            &[("KMnO4", "aq"), ("Na2S2O3", "aq"), ("H2O", "l")],
            &[("MnO2", "s"), ("Na2SO4", "aq"), ("K2SO4", "aq"), ("KOH", "aq")],
            "Room temperature, neutral aqueous",
            "Temperatura camerei, apos neutru",
            "Thiosulfate reduces purple permanganate completely to dark brown MnO2.",
            "Tiosulfatul reduce complet permanganatul violet la MnO2 brun închis.",
        ),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in kmno4_extra {
        b.push_static(Redox, en, ro, r, p, false, cond, ro_cond, obs, ro_obs);
    }

    // 2B. Acidified Dichromates (K2Cr2O7, Na2Cr2O7, (NH4)2Cr2O7) + reductants
    let dichromates: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("K2Cr2O7", "Potassium", "potasiu", "K2SO4", "KCl", "KClO4"),
        ("Na2Cr2O7", "Sodium", "sodiu", "Na2SO4", "NaCl", "NaClO4"),
        ("(NH4)2Cr2O7", "Ammonium", "amoniu", "(NH4)2SO4", "NH4Cl", "NH4ClO4"),
    ];
    for &(dc, m_en, m_ro, mso4, mcl, mclo4) in dichromates {
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Iron(II) sulfate (acidic)"),
            &format!("Dicromat de {m_ro} + Sulfat de fier(II) (acid)"),
            &[(dc, "aq"), ("FeSO4", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("Fe2(SO4)3", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified with H2SO4",
            "Temp. camerei, acidulat cu H2SO4",
            "Bright orange dichromate reduces cleanly to deep green Cr(III) solution.",
            "Dicromatul portocaliu viu se reduce curat la o soluție verde închis de Cr(III).",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Tin(II) sulfate (acidic)"),
            &format!("Dicromat de {m_ro} + Sulfat de staniu(II) (acid)"),
            &[(dc, "aq"), ("SnSO4", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("Sn(SO4)2", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Orange solution turns deep emerald-green as Sn(II) oxidizes to Sn(IV).",
            "Soluția portocalie devine verde-smarald intens pe măsură ce Sn(II) trece în Sn(IV).",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Sulfur dioxide (acidic)"),
            &format!("Dicromat de {m_ro} + Dioxid de sulf (acid)"),
            &[(dc, "aq"), ("SO2", "g"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("H2O", "l")],
            false,
            "Room temperature, gas test",
            "Temperatura camerei, test gazos",
            "Classic SO2 test: orange dichromate paper turns vivid green.",
            "Test clasic pentru SO2: hârtia portocalie cu dicromat devine verde intens.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Hydrogen sulfide (HClO4-acidified)"),
            &format!("Dicromat de {m_ro} + Hidrogen sulfurat (acidulat cu HClO4)"),
            &[(dc, "aq"), ("H2S", "g"), ("HClO4", "aq")],
            &[(mclo4, "aq"), ("Cr(ClO4)3", "aq"), ("S", "s"), ("H2O", "l")],
            false,
            "Room temp, HClO4-acidified aqueous, hood",
            "Temp. camerei, apos acidulat cu HClO4, nișă",
            "Orange liquid turns turbid green with suspended pale yellow sulfur.",
            "Lichidul portocaliu devine verde tulbure cu sulf galben pal în suspensie.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Hydroiodic acid"),
            &format!("Dicromat de {m_ro} + Acid iodhidric"),
            &[(dc, "aq"), ("HI", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("I2", "s"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Orange shifts rapidly to dark brown-green as iodine is liberated.",
            "Portocaliul virează rapid în brun-verde închis pe măsură ce se eliberează iod.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Hydrobromic acid (acidic)"),
            &format!("Dicromat de {m_ro} + Acid bromhidric (acid)"),
            &[(dc, "aq"), ("HBr", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("Br2", "aq"), ("H2O", "l")],
            false,
            "Warm acidified aqueous, hood",
            "Apos acidulat cald, nișă",
            "Liberates reddish-brown bromine while forming green Cr(III).",
            "Eliberează brom roșu-brun în timp ce se formează Cr(III) verde.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Conc. hydrochloric acid"),
            &format!("Dicromat de {m_ro} + Acid clorhidric conc."),
            &[(dc, "s"), ("HCl", "aq")],
            &[(mcl, "aq"), ("CrCl3", "aq"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Warm conc. HCl, fume hood",
            "HCl conc. cald, nișă",
            "Orange crystals form dark green CrCl3(aq) and yellow-green Cl2 gas.",
            "Cristalele portocalii formează CrCl3(aq) verde închis și Cl2 gazos galben-verzui.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Oxalic acid (acidic)"),
            &format!("Dicromat de {m_ro} + Acid oxalic (acid)"),
            &[(dc, "aq"), ("H2C2O4", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("CO2", "g"), ("H2O", "l")],
            false,
            "Warm acidified aqueous",
            "Apos acidulat cald",
            "Orange dichromate fades to green while evolving steady CO2 bubbles.",
            "Dicromatul portocaliu trece în verde cu degajare constantă de bule de CO2.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Ethanol to acetaldehyde"),
            &format!("Dicromat de {m_ro} + Etanol la acetaldehidă"),
            &[(dc, "aq"), ("C2H5OH", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("CH3CHO", "g"), ("H2O", "l")],
            false,
            "Distillation (~50 C), acidified",
            "Distilare (~50 C), acidulat",
            "Orange turns green as volatile green-apple-scented acetaldehyde distills.",
            "Portocaliul devine verde pe măsură ce distilă acetaldehida cu aromă de măr verde.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Ethanol to acetic acid (breathalyzer)"),
            &format!("Dicromat de {m_ro} + Etanol la acid acetic (etilotest)"),
            &[(dc, "aq"), ("C2H5OH", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("CH3COOH", "aq"), ("H2O", "l")],
            false,
            "Reflux, excess acidified dichromate",
            "Reflux, exces de dicromat acidulat",
            "Classic breathalyzer color change: orange Cr(VI) turns deep green Cr(III).",
            "Virajul clasic al etilotestului: Cr(VI) portocaliu devine Cr(III) verde închis.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + 2-Propanol to acetone"),
            &format!("Dicromat de {m_ro} + 2-Propanol la acetonă"),
            &[(dc, "aq"), ("CH3CH(OH)CH3", "aq"), ("H2SO4", "aq")],
            &[(mso4, "aq"), ("Cr2(SO4)3", "aq"), ("CH3COCH3", "aq"), ("H2O", "l")],
            false,
            "Warm acidified aqueous",
            "Apos acidulat cald",
            "Secondary alcohol oxidizes cleanly to acetone as orange turns green.",
            "Alcoolul secundar se oxidează curat la acetonă, iar portocaliul devine verde.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Iron(II) chloride in HCl"),
            &format!("Dicromat de {m_ro} + Clorură de fier(II) în HCl"),
            &[(dc, "aq"), ("FeCl2", "aq"), ("HCl", "aq")],
            &[(mcl, "aq"), ("CrCl3", "aq"), ("FeCl3", "aq"), ("H2O", "l")],
            false,
            "Room temp, dilute HCl",
            "Temp. camerei, HCl diluat",
            "Orange dichromate converts rapidly to dark yellow-green CrCl3/FeCl3 mix.",
            "Dicromatul portocaliu trece rapid într-un amestec verde-gălbui închis de CrCl3/FeCl3.",
        );
        b.push_static(
            Redox,
            &format!("{m_en} dichromate + Tin(II) chloride in HCl"),
            &format!("Dicromat de {m_ro} + Clorură de staniu(II) în HCl"),
            &[(dc, "aq"), ("SnCl2", "aq"), ("HCl", "aq")],
            &[(mcl, "aq"), ("CrCl3", "aq"), ("SnCl4", "aq"), ("H2O", "l")],
            false,
            "Room temp, dilute HCl",
            "Temp. camerei, HCl diluat",
            "Sharp orange-to-emerald transition oxidizing SnCl2 to SnCl4.",
            "Tranziție netă portocaliu-smarald prin oxidarea SnCl2 la SnCl4.",
        );
    }

    // Additional K2Cr2O7 specific reactions
    let k2cr2o7_extra: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        (
            "Potassium dichromate + Potassium iodide (acidic)",
            "Dicromat de potasiu + Iodură de potasiu (acid)",
            &[("K2Cr2O7", "aq"), ("KI", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("Cr2(SO4)3", "aq"), ("I2", "s"), ("H2O", "l")],
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Orange turns dark brown-green due to liberated iodine and Cr(III).",
            "Portocaliul devine brun-verde închis datorită iodului eliberat și Cr(III).",
        ),
        (
            "Potassium dichromate + Potassium sulfite (acidic)",
            "Dicromat de potasiu + Sulfit de potasiu (acid)",
            &[("K2Cr2O7", "aq"), ("K2SO3", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("Cr2(SO4)3", "aq"), ("H2O", "l")],
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Instant orange-to-green reduction of Cr(VI) by aqueous sulfite.",
            "Reducere instantanee portocaliu-verde a Cr(VI) cu sulfit apos.",
        ),
        (
            "Potassium dichromate + Potassium nitrite (acidic)",
            "Dicromat de potasiu + Azotit de potasiu (acid)",
            &[("K2Cr2O7", "aq"), ("KNO2", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("Cr2(SO4)3", "aq"), ("KNO3", "aq"), ("H2O", "l")],
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Dichromate oxidizes nitrite cleanly to nitrate turning green.",
            "Dicromatul oxidează curat azotitul la azotat virând în verde.",
        ),
        (
            "Potassium dichromate + Potassium ferrocyanide (acidic)",
            "Dicromat de potasiu + Ferocianură de potasiu (acid)",
            &[("K2Cr2O7", "aq"), ("K4[Fe(CN)6]", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("Cr2(SO4)3", "aq"), ("K3[Fe(CN)6]", "aq"), ("H2O", "l")],
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Oxidizes Fe(II) cyano complex to Fe(III) while turning olive-green.",
            "Oxidează complexul ciano de Fe(II) la Fe(III) virând în verde-măsliniu.",
        ),
        (
            "Potassium dichromate + Methanol to formic acid",
            "Dicromat de potasiu + Metanol la acid formic",
            &[("K2Cr2O7", "aq"), ("CH3OH", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("Cr2(SO4)3", "aq"), ("HCOOH", "aq"), ("H2O", "l")],
            "Warm acidified aqueous",
            "Apos acidulat cald",
            "Orange dichromate oxidizes methanol smoothly to formic acid.",
            "Dicromatul portocaliu oxidează lin metanolul la acid formic.",
        ),
        (
            "Potassium dichromate + 1-Propanol to propionic acid",
            "Dicromat de potasiu + 1-Propanol la acid propionic",
            &[("K2Cr2O7", "aq"), ("C3H7OH", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("Cr2(SO4)3", "aq"), ("C2H5COOH", "aq"), ("H2O", "l")],
            "Reflux, acidified aqueous",
            "Reflux, apos acidulat",
            "Primary alcohol oxidizes to propionic acid as orange shifts to green.",
            "Alcoolul primar se oxidează la acid propionic, portocaliul virând în verde.",
        ),
        (
            "Potassium dichromate + Hydrogen peroxide (blue CrO5 test)",
            "Dicromat de potasiu + Apă oxigenată (testul CrO5 albastru)",
            &[("K2Cr2O7", "aq"), ("H2O2", "aq"), ("H2SO4", "aq")],
            &[("CrO5", "aq"), ("K2SO4", "aq"), ("H2O", "l")],
            "Cold aqueous with diethyl ether layer",
            "Apos rece cu strat de eter dietilic",
            "Transient intense sapphire-blue chromium(VI) peroxide forms (stabilized in ether).",
            "Se formează peroxidul de crom(VI) albastru-safir intens, stabilizat în stratul eteric.",
        ),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in k2cr2o7_extra {
        b.push_static(Redox, en, ro, r, p, false, cond, ro_cond, obs, ro_obs);
    }

    // 2C. Conc. & Dilute HNO3 + Aqua Regia with Metals, Nonmetals & Compounds
    let hno3_conc_metals: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("Hg", "Mercury", "Mercur", "Hg(NO3)2", "Liquid mercury dissolves vigorously giving colorless Hg(NO3)2 and brown NO2.", "Mercurul lichid se dizolvă viguros dând Hg(NO3)2 incolor și NO2 brun."),
        ("Pb", "Lead", "Plumb", "Pb(NO3)2", "Lead reacts steadily yielding clear Pb(NO3)2(aq) and brown NO2 fumes.", "Plumbul reacționează constant dând Pb(NO3)2(aq) limpede și vapori bruni de NO2."),
        ("Bi", "Bismuth", "Bismut", "Bi(NO3)3", "Crystalline bismuth dissolves rapidly emitting dense reddish-brown NO2.", "Bismutul cristalin se dizolvă rapid emițând NO2 roșu-brun dens."),
        ("Zn", "Zinc", "Zinc", "Zn(NO3)2", "Zinc dissolves furiously with billowing brown NO2 gas and strong heat.", "Zincul se dizolvă violent cu nori de NO2 gazos brun și degajare mare de căldură."),
        ("Mg", "Magnesium", "Magneziu", "Mg(NO3)2", "Magnesium reacts violently evolving thick brown NO2 fumes.", "Magneziul reacționează violent degajând vapori denși bruni de NO2."),
        ("Ca", "Calcium", "Calciu", "Ca(NO3)2", "Calcium dissolves vigorously liberating brown NO2 vapor.", "Calciul se dizolvă viguros eliberând vapori bruni de NO2."),
        ("Cd", "Cadmium", "Cadmiu", "Cd(NO3)2", "Cadmium dissolves smoothly into clear Cd(NO3)2(aq) with NO2 evolution.", "Cadmiul se dizolvă uniform în Cd(NO3)2(aq) limpede cu degajare de NO2."),
        ("Co", "Cobalt", "Cobalt", "Co(NO3)2", "Cobalt dissolves in hot conc. HNO3 forming pink-red solution and NO2.", "Cobaltul se dizolvă în HNO3 conc. cald formând soluție roz-roșie și NO2."),
        ("Ni", "Nickel", "Nichel", "Ni(NO3)2", "Nickel dissolves on warming yielding emerald-green Ni(NO3)2(aq) and NO2.", "Nichelul se dizolvă la cald dând Ni(NO3)2(aq) verde-smarald și NO2."),
        ("Mn", "Manganese", "Mangan", "Mn(NO3)2", "Manganese reacts rapidly emitting dense NO2 and pale pink Mn(NO3)2.", "Manganul reacționează rapid emițând NO2 dens și Mn(NO3)2 roz pal."),
        ("Fe", "Iron", "Fier", "Fe(NO3)3", "Hot conc. HNO3 overcomes passivation, forming amber Fe(NO3)3 and NO2.", "HNO3 conc. fierbinte depășește pasivarea, formând Fe(NO3)3 chihlimbar și NO2."),
        ("Tl", "Thallium", "Taliu", "TlNO3", "Soft thallium dissolves readily with brown NO2 evolution.", "Taliul moale se dizolvă ușor cu degajare de NO2 brun."),
        ("U", "Uranium", "Uraniu", "UO2(NO3)2", "Uranium metal dissolves vigorously into bright yellow-green uranyl nitrate.", "Uraniul metalic se dizolvă viguros în azotat de uranil galben-verzui viu."),
    ];
    for &(sym, en, ro, prod, obs, ro_obs) in hno3_conc_metals {
        b.push_static(
            Redox,
            &format!("{en} + Conc. nitric acid"),
            &format!("{ro} + Acid azotic conc."),
            &[(sym, "s"), ("HNO3", "aq")],
            &[(prod, "aq"), ("NO2", "g"), ("H2O", "l")],
            false,
            "Conc. HNO3 (~15 M), fume hood",
            "HNO3 conc. (~15 M), nișă",
            obs,
            ro_obs,
        );
    }

    let hno3_dil_metals: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("Ag", "Silver", "Argint", "AgNO3", "Silver dissolves on warming evolving colorless NO (turns brown in air).", "Argintul se dizolvă la cald degajând NO incolor (se brunifică în aer)."),
        ("Hg", "Mercury (cold dil. -> Hg(I))", "Mercur (dil. rece -> Hg(I))", "Hg2(NO3)2", "Excess mercury in cold dilute HNO3 yields mercurous nitrate and NO gas.", "Excesul de mercur în HNO3 diluat rece produce azotat de mercur(I) și NO."),
        ("Pb", "Lead", "Plumb", "Pb(NO3)2", "Lead dissolves slowly on warming emitting colorless NO bubbles.", "Plumbul se dizolvă lent la cald degajând bule incolore de NO."),
        ("Bi", "Bismuth", "Bismut", "Bi(NO3)3", "Bismuth dissolves cleanly into acidic Bi(NO3)3(aq) evolving NO.", "Bismutul se dizolvă curat în Bi(NO3)3(aq) acid degajând NO."),
        ("Zn", "Zinc", "Zinc", "Zn(NO3)2", "Zinc dissolves briskly in moderate HNO3 evolving colorless NO.", "Zincul se dizolvă vioi în HNO3 moderat degajând NO incolor."),
        ("Fe", "Iron", "Fier", "Fe(NO3)3", "Iron dissolves vigorously into yellow-brown Fe(NO3)3(aq) and NO.", "Fierul se dizolvă viguros în Fe(NO3)3(aq) galben-brun și NO."),
        ("Mg", "Magnesium", "Magneziu", "Mg(NO3)2", "Magnesium reacts energetically evolving NO gas.", "Magneziul reacționează energic degajând NO gazos."),
        ("Cd", "Cadmium", "Cadmiu", "Cd(NO3)2", "Cadmium dissolves smoothly forming clear Cd(NO3)2(aq) and NO.", "Cadmiul se dizolvă uniform formând Cd(NO3)2(aq) limpede și NO."),
        ("Co", "Cobalt", "Cobalt", "Co(NO3)2", "Cobalt dissolves to pink Co(NO3)2(aq) while evolving NO.", "Cobaltul se dizolvă dând Co(NO3)2(aq) roz și degajând NO."),
        ("Ni", "Nickel", "Nichel", "Ni(NO3)2", "Nickel dissolves into green Ni(NO3)2(aq) with NO evolution.", "Nichelul se dizolvă în Ni(NO3)2(aq) verde cu degajare de NO."),
        ("Mn", "Manganese", "Mangan", "Mn(NO3)2", "Manganese reacts rapidly forming pale pink Mn(NO3)2(aq) and NO.", "Manganul reacționează rapid formând Mn(NO3)2(aq) roz pal și NO."),
    ];
    for &(sym, en, ro, prod, obs, ro_obs) in hno3_dil_metals {
        b.push_static(
            Redox,
            &format!("{en} + Dilute nitric acid"),
            &format!("{ro} + Acid azotic diluat"),
            &[(sym, "s"), ("HNO3", "aq")],
            &[(prod, "aq"), ("NO", "g"), ("H2O", "l")],
            false,
            "Dilute HNO3 (~4-6 M), warm, fume hood",
            "HNO3 diluat (~4-6 M), cald, nișă",
            obs,
            ro_obs,
        );
    }

    let hno3_special: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        (
            "Tin + Conc. nitric acid (metastannic acid)",
            "Staniu + Acid azotic conc. (acid metastanic)",
            &[("Sn", "s"), ("HNO3", "aq")],
            &[("H2SnO3", "s"), ("NO2", "g"), ("H2O", "l")],
            "Conc. HNO3, fume hood",
            "HNO3 conc., nișă",
            "Vigorous brown NO2 fumes leave an insoluble white powder of metastannic acid.",
            "Vapori viguroși bruni de NO2 lasă o pulbere albă insolubilă de acid metastanic.",
        ),
        (
            "Antimony + Conc. nitric acid",
            "Stibiu + Acid azotic conc.",
            &[("Sb", "s"), ("HNO3", "aq")],
            &[("Sb2O5", "s"), ("NO2", "g"), ("H2O", "l")],
            "Hot conc. HNO3, fume hood",
            "HNO3 conc. fierbinte, nișă",
            "Antimony oxidizes to insoluble white Sb2O5 with billowing brown NO2.",
            "Stibiul se oxidează la Sb2O5 alb insolubil cu degajare abundentă de NO2 brun.",
        ),
        (
            "Zinc + Very dilute nitric acid (to NH4NO3)",
            "Zinc + Acid azotic foarte diluat (la NH4NO3)",
            &[("Zn", "s"), ("HNO3", "aq")],
            &[("Zn(NO3)2", "aq"), ("NH4NO3", "aq"), ("H2O", "l")],
            "Cold very dilute HNO3 (<1 M)",
            "HNO3 foarte diluat rece (<1 M)",
            "Zinc dissolves almost without gas bubbles as nitrate reduces all the way to NH4+.",
            "Zincul se dizolvă aproape fără bule de gaz, azotatul reducându-se până la NH4+.",
        ),
        (
            "Zinc + Dilute nitric acid (to N2)",
            "Zinc + Acid azotic diluat (la N2)",
            &[("Zn", "s"), ("HNO3", "aq")],
            &[("Zn(NO3)2", "aq"), ("N2", "g"), ("H2O", "l")],
            "Dilute HNO3 (~2-3 M)",
            "HNO3 diluat (~2-3 M)",
            "Active zinc reduces nitric acid partly to inert nitrogen gas.",
            "Zincul activ reduce acidul azotic parțial la azot gazos inert.",
        ),
        (
            "Magnesium + Very dilute nitric acid (to NH4NO3)",
            "Magneziu + Acid azotic foarte diluat (la NH4NO3)",
            &[("Mg", "s"), ("HNO3", "aq")],
            &[("Mg(NO3)2", "aq"), ("NH4NO3", "aq"), ("H2O", "l")],
            "Cold very dilute HNO3 (<1 M)",
            "HNO3 foarte diluat rece (<1 M)",
            "Exothermic dissolution reducing nitrate deep down to ammonium ion.",
            "Dizolvare exotermă ce reduce azotatul profund până la ion amoniu.",
        ),
        (
            "Magnesium + Dilute nitric acid (to N2O)",
            "Magneziu + Acid azotic diluat (la N2O)",
            &[("Mg", "s"), ("HNO3", "aq")],
            &[("Mg(NO3)2", "aq"), ("N2O", "g"), ("H2O", "l")],
            "Cold dilute HNO3 (~2 M)",
            "HNO3 diluat rece (~2 M)",
            "Vigorous dissolution releasing colorless nitrous oxide gas.",
            "Dizolvare viguroasă cu eliberare de protoxid de azot incolor.",
        ),
        (
            "Iron + Very dilute nitric acid (to NH4NO3)",
            "Fier + Acid azotic foarte diluat (la NH4NO3)",
            &[("Fe", "s"), ("HNO3", "aq")],
            &[("Fe(NO3)2", "aq"), ("NH4NO3", "aq"), ("H2O", "l")],
            "Cold very dilute HNO3 (<1 M)",
            "HNO3 foarte diluat rece (<1 M)",
            "Iron dissolves smoothly into pale green Fe(NO3)2 and ammonium nitrate.",
            "Fierul se dizolvă lin în Fe(NO3)2 verde pal și azotat de amoniu.",
        ),
        (
            "Tin + Very dilute nitric acid (to NH4NO3)",
            "Staniu + Acid azotic foarte diluat (la NH4NO3)",
            &[("Sn", "s"), ("HNO3", "aq")],
            &[("Sn(NO3)2", "aq"), ("NH4NO3", "aq"), ("H2O", "l")],
            "Cold very dilute HNO3",
            "HNO3 foarte diluat rece",
            "Tin dissolves slowly without gas evolution forming Sn(II) and NH4+.",
            "Staniul se dizolvă lent fără degajare de gaz formând Sn(II) și NH4+.",
        ),
        (
            "Sulfur + Hot conc. nitric acid",
            "Sulf + Acid azotic conc. fierbinte",
            &[("S", "s"), ("HNO3", "aq")],
            &[("H2SO4", "aq"), ("NO2", "g"), ("H2O", "l")],
            "Boiling conc. HNO3, fume hood",
            "HNO3 conc. la fierbere, nișă",
            "Yellow sulfur oxidizes completely to sulfuric acid with heavy brown NO2.",
            "Sulful galben se oxidează complet la acid sulfuric cu NO2 brun abundent.",
        ),
        (
            "White phosphorus + Conc. nitric acid",
            "Fosfor alb + Acid azotic conc.",
            &[("P4", "s"), ("HNO3", "aq")],
            &[("H3PO4", "aq"), ("NO2", "g"), ("H2O", "l")],
            "Warm conc. HNO3, fume hood",
            "HNO3 conc. cald, nișă",
            "Vigorous oxidation yielding syrupy H3PO4 and clouds of brown NO2.",
            "Oxidare viguroasă ce produce H3PO4 siropos și nori de NO2 brun.",
        ),
        (
            "White phosphorus + Dilute nitric acid",
            "Fosfor alb + Acid azotic diluat",
            &[("P4", "s"), ("HNO3", "aq"), ("H2O", "l")],
            &[("H3PO4", "aq"), ("NO", "g")],
            "Warm dilute HNO3 (~30%), fume hood",
            "HNO3 diluat (~30%) cald, nișă",
            "Smooth oxidation of phosphorus to phosphoric acid evolving colorless NO.",
            "Oxidare lină a fosforului la acid fosforic cu degajare de NO incolor.",
        ),
        (
            "Iodine + Conc. nitric acid (iodic acid synthesis)",
            "Iod + Acid azotic conc. (sinteza acidului iodic)",
            &[("I2", "s"), ("HNO3", "aq")],
            &[("HIO3", "aq"), ("NO2", "g"), ("H2O", "l")],
            "Boiling fuming HNO3, fume hood",
            "HNO3 fumans la fierbere, nișă",
            "Dark violet I2 oxidizes to colorless crystalline HIO3 with brown NO2.",
            "Iodul violet închis se oxidează la HIO3 cristalin incolor cu NO2 brun.",
        ),
        (
            "Boron + Hot conc. nitric acid",
            "Bor + Acid azotic conc. fierbinte",
            &[("B", "s"), ("HNO3", "aq")],
            &[("H3BO3", "aq"), ("NO2", "g")],
            "Boiling conc. HNO3, fume hood",
            "HNO3 conc. la fierbere, nișă",
            "Amorphous boron oxidizes to boric acid evolving brown NO2 fumes.",
            "Borul amorf se oxidează la acid boric degajând vapori bruni de NO2.",
        ),
        (
            "Arsenic + Conc. nitric acid",
            "Arsen + Acid azotic conc.",
            &[("As", "s"), ("HNO3", "aq")],
            &[("H3AsO4", "aq"), ("NO2", "g"), ("H2O", "l")],
            "Hot conc. HNO3, fume hood",
            "HNO3 conc. fierbinte, nișă",
            "Gray arsenic dissolves vigorously to arsenic acid with dense brown NO2.",
            "Arsenul cenușiu se dizolvă viguros la acid arsenic cu NO2 brun dens.",
        ),
        (
            "Selenium + Conc. nitric acid",
            "Seleniu + Acid azotic conc.",
            &[("Se", "s"), ("HNO3", "aq")],
            &[("H2SeO3", "aq"), ("NO2", "g"), ("H2O", "l")],
            "Warm conc. HNO3, fume hood",
            "HNO3 conc. cald, nișă",
            "Selenium oxidizes smoothly to selenious acid evolving brown NO2.",
            "Seleniul se oxidează lin la acid selenios degajând NO2 brun.",
        ),
        (
            "Germanium + Hot conc. nitric acid",
            "Germaniu + Acid azotic conc. fierbinte",
            &[("Ge", "s"), ("HNO3", "aq")],
            &[("GeO2", "s"), ("NO2", "g"), ("H2O", "l")],
            "Hot conc. HNO3, fume hood",
            "HNO3 conc. fierbinte, nișă",
            "Germanium converts to insoluble white GeO2 powder and brown NO2.",
            "Germaniul trece în pulbere albă insolubilă de GeO2 și NO2 brun.",
        ),
        (
            "Copper(II) sulfide + Dilute nitric acid",
            "Sulfură de cupru(II) + Acid azotic diluat",
            &[("CuS", "s"), ("HNO3", "aq")],
            &[("Cu(NO3)2", "aq"), ("S", "s"), ("NO", "g"), ("H2O", "l")],
            "Warm dilute HNO3, fume hood",
            "HNO3 diluat cald, nișă",
            "Black CuS dissolves into blue solution leaving floating yellow sulfur.",
            "CuS negru se dizolvă în soluție albastră lăsând sulf galben plutitor.",
        ),
        (
            "Lead(II) sulfide + Conc. nitric acid",
            "Sulfură de plumb(II) + Acid azotic conc.",
            &[("PbS", "s"), ("HNO3", "aq")],
            &[("PbSO4", "s"), ("NO2", "g"), ("H2O", "l")],
            "Warm conc. HNO3, fume hood",
            "HNO3 conc. cald, nișă",
            "Black galena oxidizes into white PbSO4 precipitate and brown NO2.",
            "Galena neagră se oxidează în precipitat alb de PbSO4 și NO2 brun.",
        ),
        (
            "Silver sulfide + Dilute nitric acid",
            "Sulfură de argint + Acid azotic diluat",
            &[("Ag2S", "s"), ("HNO3", "aq")],
            &[("AgNO3", "aq"), ("S", "s"), ("NO", "g"), ("H2O", "l")],
            "Warm dilute HNO3, fume hood",
            "HNO3 diluat cald, nișă",
            "Black tarnish Ag2S dissolves cleanly leaving pale yellow sulfur.",
            "Ag2S negru se dizolvă curat lăsând sulf galben pal.",
        ),
        (
            "Pyrite + Conc. nitric acid",
            "Pirită + Acid azotic conc.",
            &[("FeS2", "s"), ("HNO3", "aq")],
            &[("Fe(NO3)3", "aq"), ("H2SO4", "aq"), ("NO2", "g"), ("H2O", "l")],
            "Hot conc. HNO3, fume hood",
            "HNO3 conc. fierbinte, nișă",
            "Brassy pyrite oxidizes vigorously to amber ferric solution and heavy NO2.",
            "Pirita galben-arămie se oxidează viguros la soluție ferică chihlimbar și NO2 dens.",
        ),
        (
            "Hydrogen sulfide + Dilute nitric acid",
            "Hidrogen sulfurat + Acid azotic diluat",
            &[("H2S", "g"), ("HNO3", "aq")],
            &[("S", "s"), ("NO", "g"), ("H2O", "l")],
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "H2S reduces dilute HNO3 depositing cloudy yellow sulfur.",
            "H2S reduce HNO3 diluat depunând sulf galben tulbure.",
        ),
        (
            "Hydrogen sulfide + Conc. nitric acid",
            "Hidrogen sulfurat + Acid azotic conc.",
            &[("H2S", "g"), ("HNO3", "aq")],
            &[("H2SO4", "aq"), ("NO2", "g"), ("H2O", "l")],
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Conc. HNO3 oxidizes H2S completely to H2SO4 with brown NO2 fumes.",
            "HNO3 conc. oxidează complet H2S la H2SO4 cu vapori bruni de NO2.",
        ),
        (
            "Iron(II) sulfate + Nitric acid (brown-ring redox step)",
            "Sulfat de fier(II) + Acid azotic (etapa redox a inelului brun)",
            &[("FeSO4", "aq"), ("HNO3", "aq"), ("H2SO4", "aq")],
            &[("Fe2(SO4)3", "aq"), ("NO", "g"), ("H2O", "l")],
            "Cold acidified solution, fume hood",
            "Soluție acidulată rece, nișă",
            "Generates NO gas which binds excess Fe2+ to form the brown ring complex.",
            "Generează NO gazos care se coordinează la excesul de Fe2+ formând inelul brun.",
        ),
        (
            "Sulfur dioxide + Conc. nitric acid",
            "Dioxid de sulf + Acid azotic conc.",
            &[("SO2", "g"), ("HNO3", "aq")],
            &[("H2SO4", "aq"), ("NO2", "g")],
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "SO2 reduces fuming HNO3 rapidly producing brown NO2 and sulfuric acid.",
            "SO2 reduce rapid HNO3 fumans producând NO2 brun și acid sulfuric.",
        ),
        (
            "Gold dissolution in aqua regia (to NO)",
            "Dizolvarea aurului în apă regală (la NO)",
            &[("Au", "s"), ("HNO3", "aq"), ("HCl", "aq")],
            &[("H[AuCl4]", "aq"), ("NO", "g"), ("H2O", "l")],
            "Warm 1:3 HNO3:HCl, fume hood",
            "Amestec cald 1:3 HNO3:HCl, nișă",
            "Inert gold dissolves completely into bright yellow chloroauric acid.",
            "Aurul inert se dizolvă complet în acid cloroauric galben strălucitor.",
        ),
        (
            "Gold dissolution in conc. aqua regia (to NO2)",
            "Dizolvarea aurului în apă regală conc. (la NO2)",
            &[("Au", "s"), ("HNO3", "aq"), ("HCl", "aq")],
            &[("H[AuCl4]", "aq"), ("NO2", "g"), ("H2O", "l")],
            "Freshly mixed conc. aqua regia, fume hood",
            "Apă regală conc. proaspătă, nișă",
            "Gold leaf dissolves rapidly with orange-brown fumes forming yellow H[AuCl4].",
            "Foița de aur se dizolvă rapid cu vapori brun-portocalii dând H[AuCl4] galben.",
        ),
        (
            "Platinum dissolution in aqua regia",
            "Dizolvarea platinei în apă regală",
            &[("Pt", "s"), ("HNO3", "aq"), ("HCl", "aq")],
            &[("H2[PtCl6]", "aq"), ("NO", "g"), ("H2O", "l")],
            "Hot conc. aqua regia, fume hood",
            "Apă regală conc. fierbinte, nișă",
            "Platinum dissolves slowly yielding orange-red hexachloroplatinic acid.",
            "Platina se dizolvă lent producând acid hexacloroplatinic roșu-portocaliu.",
        ),
        (
            "Mercury(II) sulfide (cinnabar) in aqua regia",
            "Sulfură de mercur(II) (cinabru) în apă regală",
            &[("HgS", "s"), ("HNO3", "aq"), ("HCl", "aq")],
            &[("HgCl2", "aq"), ("S", "s"), ("NO", "g"), ("H2O", "l")],
            "Hot aqua regia, fume hood",
            "Apă regală fierbinte, nișă",
            "Highly insoluble HgS dissolves via combined oxidation and Cl- complexation.",
            "HgS extrem de insolubil se dizolvă prin oxidare și complexare cu Cl-.",
        ),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in hno3_special {
        b.push_static(Redox, en, ro, r, p, false, cond, ro_cond, obs, ro_obs);
    }

    // 2D. Hot Concentrated H2SO4 with Metals, Nonmetals, Halides & Lower Oxides
    let h2so4_hot: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str)] = &[
        (
            "Silver + Hot conc. sulfuric acid",
            "Argint + Acid sulfuric conc. fierbinte",
            &[("Ag", "s"), ("H2SO4", "l")],
            &[("Ag2SO4", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Silver dissolves in boiling H2SO4 evolving sharp pungent SO2 gas.",
            "Argintul se dizolvă în H2SO4 la fierbere degajând SO2 gazos înțepător.",
        ),
        (
            "Mercury + Hot conc. sulfuric acid",
            "Mercur + Acid sulfuric conc. fierbinte",
            &[("Hg", "l"), ("H2SO4", "l")],
            &[("HgSO4", "s"), ("SO2", "g"), ("H2O", "l")],
            "Hot H2SO4 oxidizes mercury to white HgSO4 while releasing SO2.",
            "H2SO4 fierbinte oxidează mercurul la HgSO4 alb eliberând SO2.",
        ),
        (
            "Zinc + Hot conc. sulfuric acid (to SO2)",
            "Zinc + Acid sulfuric conc. fierbinte (la SO2)",
            &[("Zn", "s"), ("H2SO4", "l")],
            &[("ZnSO4", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Hot concentrated H2SO4 is reduced by zinc evolving choking SO2.",
            "H2SO4 concentrat fierbinte este redus de zinc cu degajare de SO2 sufocant.",
        ),
        (
            "Zinc + Hot conc. sulfuric acid (to H2S)",
            "Zinc + Acid sulfuric conc. fierbinte (la H2S)",
            &[("Zn", "s"), ("H2SO4", "l")],
            &[("ZnSO4", "aq"), ("H2S", "g"), ("H2O", "l")],
            "Strong reductant zinc reduces conc. H2SO4 all the way to H2S.",
            "Zincul, reducător puternic, reduce H2SO4 conc. până la H2S.",
        ),
        (
            "Zinc + Hot conc. sulfuric acid (to S)",
            "Zinc + Acid sulfuric conc. fierbinte (la S)",
            &[("Zn", "s"), ("H2SO4", "l")],
            &[("ZnSO4", "aq"), ("S", "s"), ("H2O", "l")],
            "Intermediate reduction precipitates cloudy yellow elemental sulfur.",
            "Reducerea intermediară precipită sulf elementar galben tulbure.",
        ),
        (
            "Iron + Hot conc. sulfuric acid",
            "Fier + Acid sulfuric conc. fierbinte",
            &[("Fe", "s"), ("H2SO4", "l")],
            &[("Fe2(SO4)3", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Hot acid overcomes cold passivation, oxidizing Fe to Fe(III) and SO2.",
            "Acidul fierbinte depășește pasivarea la rece, oxidând Fe la Fe(III) și SO2.",
        ),
        (
            "Aluminum + Hot conc. sulfuric acid",
            "Aluminiu + Acid sulfuric conc. fierbinte",
            &[("Al", "s"), ("H2SO4", "l")],
            &[("Al2(SO4)3", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Aluminum reacts vigorously when heated releasing choking SO2 gas.",
            "Aluminiul reacționează viguros la încălzire eliberând SO2 gazos sufocant.",
        ),
        (
            "Magnesium + Hot conc. sulfuric acid (to H2S)",
            "Magneziu + Acid sulfuric conc. fierbinte (la H2S)",
            &[("Mg", "s"), ("H2SO4", "l")],
            &[("MgSO4", "aq"), ("H2S", "g"), ("H2O", "l")],
            "Electropositive magnesium reduces hot conc. H2SO4 deeply to H2S.",
            "Magneziul electropozitiv reduce profund H2SO4 conc. fierbinte la H2S.",
        ),
        (
            "Tin + Hot conc. sulfuric acid",
            "Staniu + Acid sulfuric conc. fierbinte",
            &[("Sn", "s"), ("H2SO4", "l")],
            &[("Sn(SO4)2", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Tin oxidizes to stannic sulfate while evolving pungent SO2 gas.",
            "Staniul se oxidează la sulfat de staniu(IV) degajând SO2 gazos înțepător.",
        ),
        (
            "Nickel + Hot conc. sulfuric acid",
            "Nichel + Acid sulfuric conc. fierbinte",
            &[("Ni", "s"), ("H2SO4", "l")],
            &[("NiSO4", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Slow dissolution yielding emerald-green NiSO4 and SO2 gas.",
            "Dizolvare lentă producând NiSO4 verde-smarald și SO2 gazos.",
        ),
        (
            "Cobalt + Hot conc. sulfuric acid",
            "Cobalt + Acid sulfuric conc. fierbinte",
            &[("Co", "s"), ("H2SO4", "l")],
            &[("CoSO4", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Produces pink CoSO4 and pungent SO2 gas on heating.",
            "Produce CoSO4 roz și SO2 gazos înțepător la încălzire.",
        ),
        (
            "Antimony + Hot conc. sulfuric acid",
            "Stibiu + Acid sulfuric conc. fierbinte",
            &[("Sb", "s"), ("H2SO4", "l")],
            &[("Sb2(SO4)3", "s"), ("SO2", "g"), ("H2O", "l")],
            "Antimony oxidizes smoothly to antimony(III) sulfate and SO2.",
            "Stibiul se oxidează lin la sulfat de stibiu(III) și SO2.",
        ),
        (
            "Bismuth + Hot conc. sulfuric acid",
            "Bismut + Acid sulfuric conc. fierbinte",
            &[("Bi", "s"), ("H2SO4", "l")],
            &[("Bi2(SO4)3", "s"), ("SO2", "g"), ("H2O", "l")],
            "Bismuth forms white Bi2(SO4)3 accompanied by SO2 evolution.",
            "Bismutul formează Bi2(SO4)3 alb însoțit de degajare de SO2.",
        ),
        (
            "Sulfur + Hot conc. sulfuric acid (comproportionation)",
            "Sulf + Acid sulfuric conc. fierbinte (comproporționare)",
            &[("S", "s"), ("H2SO4", "l")],
            &[("SO2", "g"), ("H2O", "l")],
            "Molten sulfur comproportionates with boiling H2SO4 solely to SO2 and steam.",
            "Sulful topit comproporționează cu H2SO4 la fierbere exclusiv în SO2 și vapori de apă.",
        ),
        (
            "White phosphorus + Hot conc. sulfuric acid",
            "Fosfor alb + Acid sulfuric conc. fierbinte",
            &[("P4", "s"), ("H2SO4", "l")],
            &[("H3PO4", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Phosphorus oxidizes vigorously to H3PO4 releasing abundant SO2.",
            "Fosforul se oxidează viguros la H3PO4 degajând SO2 din abundență.",
        ),
        (
            "Hydrogen bromide + Conc. sulfuric acid",
            "Acid bromhidric + Acid sulfuric conc.",
            &[("HBr", "g"), ("H2SO4", "l")],
            &[("Br2", "g"), ("SO2", "g"), ("H2O", "l")],
            "Explains why HBr cannot be dried with H2SO4: red-brown Br2 fumes appear.",
            "Explică de ce HBr nu poate fi uscat cu H2SO4: apar vapori roșu-bruni de Br2.",
        ),
        (
            "Potassium bromide + Conc. sulfuric acid",
            "Bromură de potasiu + Acid sulfuric conc.",
            &[("KBr", "s"), ("H2SO4", "l")],
            &[("K2SO4", "s"), ("Br2", "g"), ("SO2", "g"), ("H2O", "l")],
            "Reddish-brown bromine vapor and pungent SO2 evolve immediately.",
            "Se degajă imediat vapori roșu-bruni de brom și SO2 înțepător.",
        ),
        (
            "Sodium bromide + Conc. sulfuric acid",
            "Bromură de sodiu + Acid sulfuric conc.",
            &[("NaBr", "s"), ("H2SO4", "l")],
            &[("Na2SO4", "s"), ("Br2", "g"), ("SO2", "g"), ("H2O", "l")],
            "Brown-orange Br2 vapor fills the flask along with choking SO2.",
            "Vaporii brun-portocalii de Br2 umplu balonul împreună cu SO2 sufocant.",
        ),
        (
            "Hydrogen iodide + Conc. sulfuric acid (to H2S)",
            "Acid iodhidric + Acid sulfuric conc. (la H2S)",
            &[("HI", "g"), ("H2SO4", "l")],
            &[("I2", "s"), ("H2S", "g"), ("H2O", "l")],
            "Strong reductant HI reduces conc. H2SO4 to H2S with dense violet I2 vapor.",
            "Reducătorul puternic HI reduce H2SO4 conc. la H2S cu vapori denși violeți de I2.",
        ),
        (
            "Potassium iodide + Conc. sulfuric acid (to H2S)",
            "Iodură de potasiu + Acid sulfuric conc. (la H2S)",
            &[("KI", "s"), ("H2SO4", "l")],
            &[("K2SO4", "s"), ("I2", "s"), ("H2S", "g"), ("H2O", "l")],
            "Violet iodine clouds and rotten-egg H2S evolve vigorously.",
            "Nori violeți de iod și H2S cu miros de ouă stricate se degajă viguros.",
        ),
        (
            "Sodium iodide + Conc. sulfuric acid (to H2S)",
            "Iodură de sodiu + Acid sulfuric conc. (la H2S)",
            &[("NaI", "s"), ("H2SO4", "l")],
            &[("Na2SO4", "s"), ("I2", "s"), ("H2S", "g"), ("H2O", "l")],
            "Immediate purple iodine sublimation and pungent H2S evolution.",
            "Sublimare imediată de iod violet și degajare înțepătoare de H2S.",
        ),
        (
            "Hydrogen sulfide + Excess hot conc. sulfuric acid (to SO2)",
            "Hidrogen sulfurat + Exces acid sulfuric conc. fierbinte (la SO2)",
            &[("H2S", "g"), ("H2SO4", "l")],
            &[("SO2", "g"), ("H2O", "l")],
            "Hot excess conc. H2SO4 oxidizes H2S all the way to choking SO2 gas.",
            "Excesul de H2SO4 conc. fierbinte oxidează H2S complet la SO2 gazos sufocant.",
        ),
        (
            "Hydrogen sulfide + Conc. sulfuric acid (to elemental sulfur)",
            "Hidrogen sulfurat + Acid sulfuric conc. (la sulf elementar)",
            &[("H2S", "g"), ("H2SO4", "l")],
            &[("S", "s"), ("H2O", "l")],
            "Comproportionation deposits pale yellow sulfur (cannot dry H2S with H2SO4).",
            "Comproporționarea depune sulf galben pal (H2S nu poate fi uscat cu H2SO4).",
        ),
        (
            "Iron(II) oxide + Hot conc. sulfuric acid",
            "Oxid de fier(II) + Acid sulfuric conc. fierbinte",
            &[("FeO", "s"), ("H2SO4", "l")],
            &[("Fe2(SO4)3", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Black FeO oxidizes completely to ferric sulfate liberating SO2.",
            "FeO negru se oxidează complet la sulfat feric eliberând SO2.",
        ),
        (
            "Copper(I) oxide + Hot conc. sulfuric acid",
            "Oxid de cupru(I) + Acid sulfuric conc. fierbinte",
            &[("Cu2O", "s"), ("H2SO4", "l")],
            &[("CuSO4", "aq"), ("SO2", "g"), ("H2O", "l")],
            "Red Cu2O oxidizes into blue CuSO4(aq) with SO2 evolution.",
            "Cu2O roșu se oxidează în CuSO4(aq) albastru cu degajare de SO2.",
        ),
        (
            "Magnetite + Hot conc. sulfuric acid",
            "Magnetită + Acid sulfuric conc. fierbinte",
            &[("Fe3O4", "s"), ("H2SO4", "l")],
            &[("Fe2(SO4)3", "aq"), ("SO2", "g"), ("H2O", "l")],
            "The Fe(II) fraction of magnetite reduces hot H2SO4 evolving SO2.",
            "Fracția de Fe(II) din magnetită reduce H2SO4 fierbinte degajând SO2.",
        ),
    ];
    for &(en, ro, r, p, obs, ro_obs) in h2so4_hot {
        b.push_static(
            Redox,
            en,
            ro,
            r,
            p,
            false,
            "Hot conc. H2SO4 (~150-220 C), fume hood",
            "H2SO4 conc. fierbinte (~150-220 C), nișă",
            obs,
            ro_obs,
        );
    }

    // 2E. Halogen & Nonmetal Disproportionations in Cold/Hot Bases & Water
    let alk_bases: &[CationSpec] = &[
        CationSpec { sym: "Li", charge: 1, en: "Lithium", ro: "litiu" },
        CationSpec { sym: "Na", charge: 1, en: "Sodium", ro: "sodiu" },
        CationSpec { sym: "K", charge: 1, en: "Potassium", ro: "potasiu" },
        CationSpec { sym: "Rb", charge: 1, en: "Rubidium", ro: "rubidiu" },
        CationSpec { sym: "Cs", charge: 1, en: "Cesium", ro: "cesiu" },
        CationSpec { sym: "Ca", charge: 2, en: "Calcium", ro: "calciu" },
        CationSpec { sym: "Sr", charge: 2, en: "Strontium", ro: "stronțiu" },
        CationSpec { sym: "Ba", charge: 2, en: "Barium", ro: "bariu" },
    ];

    for base in alk_bases {
        let base_f = ionic_formula(base.sym, base.charge, "OH", 1);
        let base_ph = if base.sym == "Ca" { "s" } else { "aq" };
        // Cold Cl2 -> hypochlorite + chloride
        b.push(
            Redox,
            format!("Chlorine + Cold {} hydroxide (hypochlorite)", base.en),
            format!("Clor + Hidroxid de {} rece (hipoclorit)", base.ro),
            vec![("Cl2".to_owned(), "g"), (base_f.clone(), base_ph)],
            vec![
                (ionic_formula(base.sym, base.charge, "Cl", 1), "aq"),
                (ionic_formula(base.sym, base.charge, "ClO", 1), "aq"),
                ("H2O".to_owned(), "l"),
            ],
            false,
            "0-20 C, cold dilute base, fume hood".to_owned(),
            "0-20 C, bază diluată rece, nișă".to_owned(),
            None,
            "Yellow-green Cl2 disproportionates (0 -> -1, +1) giving pale bleach solution.".to_owned(),
            "Cl2 galben-verzui disproporționează (0 -> -1, +1) dând soluție de hipoclorit (înălbitor).".to_owned(),
        );
        // Hot Cl2 -> chlorate + chloride
        b.push(
            Redox,
            format!("Chlorine + Hot {} hydroxide (chlorate)", base.en),
            format!("Clor + Hidroxid de {} fierbinte (clorat)", base.ro),
            vec![("Cl2".to_owned(), "g"), (base_f.clone(), base_ph)],
            vec![
                (ionic_formula(base.sym, base.charge, "Cl", 1), "aq"),
                (ionic_formula(base.sym, base.charge, "ClO3", 1), "aq"),
                ("H2O".to_owned(), "l"),
            ],
            false,
            "70-90 C, hot conc. base, fume hood".to_owned(),
            "70-90 C, bază conc. fierbinte, nișă".to_owned(),
            None,
            "Disproportionation (0 -> -1, +5) forms chloride and strong chlorate oxidizer.".to_owned(),
            "Disproporționare (0 -> -1, +5) cu formare de clorură și clorat oxidant puternic.".to_owned(),
        );
        // Cold Br2 -> hypobromite + bromide
        if matches!(base.sym, "Li" | "Na" | "K" | "Ca" | "Ba") {
            b.push(
                Redox,
                format!("Bromine + Cold {} hydroxide (hypobromite)", base.en),
                format!("Brom + Hidroxid de {} rece (hipobromit)", base.ro),
                vec![("Br2".to_owned(), "l"), (base_f.clone(), base_ph)],
                vec![
                    (ionic_formula(base.sym, base.charge, "Br", 1), "aq"),
                    (ionic_formula(base.sym, base.charge, "BrO", 1), "aq"),
                    ("H2O".to_owned(), "l"),
                ],
                false,
                "0-10 C, cold dilute base, fume hood".to_owned(),
                "0-10 C, bază diluată rece, nișă".to_owned(),
                None,
                "Red-brown bromine decolorizes rapidly into pale yellow hypobromite solution.".to_owned(),
                "Bromul roșu-brun se decolorează rapid într-o soluție galben pal de hipobromit.".to_owned(),
            );
            // Hot Br2 -> bromate + bromide
            b.push(
                Redox,
                format!("Bromine + Hot {} hydroxide (bromate)", base.en),
                format!("Brom + Hidroxid de {} fierbinte (bromat)", base.ro),
                vec![("Br2".to_owned(), "l"), (base_f.clone(), base_ph)],
                vec![
                    (ionic_formula(base.sym, base.charge, "Br", 1), "aq"),
                    (ionic_formula(base.sym, base.charge, "BrO3", 1), "aq"),
                    ("H2O".to_owned(), "l"),
                ],
                false,
                "60-80 C, conc. base, fume hood".to_owned(),
                "60-80 C, bază conc., nișă".to_owned(),
                None,
                "Dark bromine clears completely as bromide and bromate salts form.".to_owned(),
                "Bromul închis la culoare se limpezește complet formând bromură și bromat.".to_owned(),
            );
            // I2 -> iodate + iodide
            b.push(
                Redox,
                format!("Iodine + {} hydroxide (iodate disproportionation)", base.en),
                format!("Iod + Hidroxid de {} (disproporționare la iodat)", base.ro),
                vec![("I2".to_owned(), "s"), (base_f.clone(), base_ph)],
                vec![
                    (ionic_formula(base.sym, base.charge, "I", 1), "aq"),
                    (ionic_formula(base.sym, base.charge, "IO3", 1), "aq"),
                    ("H2O".to_owned(), "l"),
                ],
                false,
                "Room temp to warm, aqueous base".to_owned(),
                "Temp. camerei la cald, bază apoasă".to_owned(),
                None,
                "Dark solid iodine dissolves cleanly into a colorless iodide/iodate solution.".to_owned(),
                "Iodul solid închis se dizolvă curat într-o soluție incoloră de iodură și iodat.".to_owned(),
            );
        }
    }

    let disprop_extra: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], bool, &str, &str, &str, &str)] = &[
        (
            "Chlorine disproportionation in water (chlorine water)",
            "Disproporționarea clorului în apă (apă de clor)",
            &[("Cl2", "g"), ("H2O", "l")],
            &[("HCl", "aq"), ("HClO", "aq")],
            true,
            "Room temperature, aqueous, hood",
            "Temperatura camerei, apos, nișă",
            "Pale yellow-green acidic oxidizing water used for disinfection.",
            "Apă acidă oxidantă galben-verzuie pal folosită pentru dezinfecție.",
        ),
        (
            "Bromine disproportionation in water",
            "Disproporționarea bromului în apă",
            &[("Br2", "l"), ("H2O", "l")],
            &[("HBr", "aq"), ("HBrO", "aq")],
            true,
            "Room temperature, aqueous, hood",
            "Temperatura camerei, apos, nișă",
            "Orange bromine water forms a slight equilibrium with HBr and HBrO.",
            "Apa de brom portocalie formează un echilibru parțial cu HBr și HBrO.",
        ),
        (
            "Fluorine + Water (vigorous oxidation to O2)",
            "Fluor + Apă (oxidare violentă la O2)",
            &[("F2", "g"), ("H2O", "l")],
            &[("HF", "aq"), ("O2", "g")],
            false,
            "Room temperature, violent, specialist hood",
            "Temperatura camerei, violentă, nișă specială",
            "Fluorine violently oxidizes water itself, liberating oxygen and HF.",
            "Fluorul oxidează violent chiar apa, eliberând oxigen și HF.",
        ),
        (
            "Fluorine + Dilute NaOH (oxygen difluoride prep)",
            "Fluor + NaOH diluat (prepararea difluorurii de oxigen)",
            &[("F2", "g"), ("NaOH", "aq")],
            &[("NaF", "aq"), ("OF2", "g"), ("H2O", "l")],
            false,
            "Room temp, dilute 2% NaOH, specialist hood",
            "Temp. camerei, NaOH diluat 2%, nișă specială",
            "Generates toxic pale yellow oxygen difluoride gas (O in +2 state).",
            "Generează difluorură de oxigen gazoasă galben pal toxică (O în starea +2).",
        ),
        (
            "White phosphorus + Sodium hydroxide (phosphine synthesis)",
            "Fosfor alb + Hidroxid de sodiu (sinteza fosfinei)",
            &[("P4", "s"), ("NaOH", "aq"), ("H2O", "l")],
            &[("PH3", "g"), ("NaH2PO2", "aq")],
            false,
            "Warm inert atmosphere, fume hood",
            "Încălzire în atmosferă inertă, nișă",
            "Disproportionation evolves toxic pyrophoric phosphine gas (smoke rings in air).",
            "Disproporționarea degajă fosfină gazoasă toxică piroforică (inele de fum în aer).",
        ),
        (
            "White phosphorus + Potassium hydroxide",
            "Fosfor alb + Hidroxid de potasiu",
            &[("P4", "s"), ("KOH", "aq"), ("H2O", "l")],
            &[("PH3", "g"), ("KH2PO2", "aq")],
            false,
            "Warm inert atmosphere, fume hood",
            "Încălzire în atmosferă inertă, nișă",
            "White phosphorus disproportionates to PH3 gas and potassium hypophosphite.",
            "Fosforul alb disproporționează în PH3 gazos și hipofosfit de potasiu.",
        ),
        (
            "White phosphorus + Barium hydroxide",
            "Fosfor alb + Hidroxid de bariu",
            &[("P4", "s"), ("Ba(OH)2", "aq"), ("H2O", "l")],
            &[("PH3", "g"), ("Ba(H2PO2)2", "aq")],
            false,
            "Warm inert atmosphere, fume hood",
            "Încălzire în atmosferă inertă, nișă",
            "Classic route to barium hypophosphite and phosphine gas.",
            "Rută clasică spre hipofosfit de bariu și fosfină gazoasă.",
        ),
        (
            "Sulfur disproportionation in hot NaOH",
            "Disproporționarea sulfului în NaOH fierbinte",
            &[("S", "s"), ("NaOH", "aq")],
            &[("Na2S", "aq"), ("Na2SO3", "aq"), ("H2O", "l")],
            false,
            "Boiling conc. NaOH",
            "NaOH conc. la fierbere",
            "Yellow sulfur dissolves on boiling to form an amber sulfide/sulfite liquor.",
            "Sulful galben se dizolvă la fierbere formând o soluție chihlimbarie sulfură/sulfit.",
        ),
        (
            "Sulfur disproportionation in hot KOH",
            "Disproporționarea sulfului în KOH fierbinte",
            &[("S", "s"), ("KOH", "aq")],
            &[("K2S", "aq"), ("K2SO3", "aq"), ("H2O", "l")],
            false,
            "Boiling conc. KOH",
            "KOH conc. la fierbere",
            "Elemental sulfur disproportionates (-2 and +4) in hot caustic potash.",
            "Sulful elementar disproporționează (-2 și +4) în potasă caustică fierbinte.",
        ),
        (
            "Nitrogen dioxide + Sodium hydroxide (scrubbing)",
            "Dioxid de azot + Hidroxid de sodiu (epurare)",
            &[("NO2", "g"), ("NaOH", "aq")],
            &[("NaNO2", "aq"), ("NaNO3", "aq"), ("H2O", "l")],
            false,
            "Room temperature, alkaline scrubber",
            "Temperatura camerei, scruber alcalin",
            "Brown NO2 gas is absorbed completely forming equimolar nitrite and nitrate.",
            "NO2 gazos brun este absorbit complet formând azotit și azotat echimolari.",
        ),
        (
            "Nitrogen dioxide + Potassium hydroxide",
            "Dioxid de azot + Hidroxid de potasiu",
            &[("NO2", "g"), ("KOH", "aq")],
            &[("KNO2", "aq"), ("KNO3", "aq"), ("H2O", "l")],
            false,
            "Room temperature, alkaline scrubber",
            "Temperatura camerei, scruber alcalin",
            "Brown fumes decolorize into clear aqueous KNO2 and KNO3.",
            "Vaporii bruni se decolorează în soluție limpede de KNO2 și KNO3.",
        ),
        (
            "Nitrogen dioxide + Calcium hydroxide",
            "Dioxid de azot + Hidroxid de calciu",
            &[("NO2", "g"), ("Ca(OH)2", "aq")],
            &[("Ca(NO2)2", "aq"), ("Ca(NO3)2", "aq"), ("H2O", "l")],
            false,
            "Room temperature, aqueous lime",
            "Temperatura camerei, lapte de var",
            "Disproportionation of N(+4) into N(+3) nitrite and N(+5) nitrate.",
            "Disproporționarea N(+4) în azotit N(+3) și azotat N(+5).",
        ),
        (
            "Chlorine dioxide + Sodium hydroxide",
            "Dioxid de clor + Hidroxid de sodiu",
            &[("ClO2", "g"), ("NaOH", "aq")],
            &[("NaClO2", "aq"), ("NaClO3", "aq"), ("H2O", "l")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Yellow-green ClO2 gas disproportionates cleanly to chlorite and chlorate.",
            "ClO2 gazos galben-verzui disproporționează curat în clorit și clorat.",
        ),
        (
            "Chlorine dioxide + Potassium hydroxide",
            "Dioxid de clor + Hidroxid de potasiu",
            &[("ClO2", "g"), ("KOH", "aq")],
            &[("KClO2", "aq"), ("KClO3", "aq"), ("H2O", "l")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Alkaline absorption yields equimolar potassium chlorite and chlorate.",
            "Absorbția alcalină produce clorit și clorat de potasiu echimolari.",
        ),
    ];
    for &(en, ro, r, p, rev, cond, ro_cond, obs, ro_obs) in disprop_extra {
        b.push_static(Redox, en, ro, r, p, rev, cond, ro_cond, obs, ro_obs);
    }

    // 2F. H2O2, I2, FeCl3/Fe2(SO4)3, MnO2/PbO2, KClO3/NaClO/KBrO3/KIO3, K2S2O8, Ce(IV), K2MnO4
    let diverse_redox: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], bool, &str, &str, &str, &str)] = &[
        // H2O2 oxidations & reductions (all nullity = 1)
        (
            "Hydrogen peroxide + Iron(II) sulfate (acidic)",
            "Apă oxigenată + Sulfat de fier(II) (acid)",
            &[("H2O2", "aq"), ("FeSO4", "aq"), ("H2SO4", "aq")],
            &[("Fe2(SO4)3", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Pale green Fe(II) turns rapidly yellow-amber as Fe(III) forms.",
            "Fe(II) verde pal virează rapid în galben-chihlimbar pe măsură ce se formează Fe(III).",
        ),
        (
            "Hydrogen peroxide + Iron(II) chloride (acidic)",
            "Apă oxigenată + Clorură de fier(II) (acid)",
            &[("H2O2", "aq"), ("FeCl2", "aq"), ("HCl", "aq")],
            &[("FeCl3", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Clean oxidation turning faint green liquid into golden-yellow FeCl3(aq).",
            "Oxidare curată ce transformă lichidul verde pal în FeCl3(aq) galben-auriu.",
        ),
        (
            "Hydrogen peroxide + Tin(II) chloride (acidic)",
            "Apă oxigenată + Clorură de staniu(II) (acid)",
            &[("H2O2", "aq"), ("SnCl2", "aq"), ("HCl", "aq")],
            &[("SnCl4", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Exothermic colorless oxidation converting Sn(II) cleanly to Sn(IV).",
            "Oxidare exotermă incoloră ce convertește curat Sn(II) în Sn(IV).",
        ),
        (
            "Hydrogen peroxide + Potassium iodide (acidic)",
            "Apă oxigenată + Iodură de potasiu (acid)",
            &[("H2O2", "aq"), ("KI", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("I2", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Colorless solution rapidly turns deep amber-brown (blue-black with starch).",
            "Soluția incoloră devine rapid brun-chihlimbar intens (albastru-negru cu amidon).",
        ),
        (
            "Hydrogen peroxide + Sodium iodide (acidic)",
            "Apă oxigenată + Iodură de sodiu (acid)",
            &[("H2O2", "aq"), ("NaI", "aq"), ("H2SO4", "aq")],
            &[("Na2SO4", "aq"), ("I2", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Iodide oxidizes cleanly to brown aqueous iodine.",
            "Iodura se oxidează curat la iod apos brun.",
        ),
        (
            "Hydrogen peroxide + Hydroiodic acid",
            "Apă oxigenată + Acid iodhidric",
            &[("H2O2", "aq"), ("HI", "aq")],
            &[("I2", "s"), ("H2O", "l")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Immediate precipitation of dark violet-brown iodine crystals.",
            "Precipitare imediată de cristale brun-violete închise de iod.",
        ),
        (
            "Hydrogen peroxide + Sodium sulfite",
            "Apă oxigenată + Sulfit de sodiu",
            &[("H2O2", "aq"), ("Na2SO3", "aq")],
            &[("Na2SO4", "aq"), ("H2O", "l")],
            false,
            "Room temperature, exothermic",
            "Temperatura camerei, exotermă",
            "Rapid clean oxidation of sulfite to sulfate leaving clear solution.",
            "Oxidare rapidă și curată a sulfitului la sulfat, lăsând soluție limpede.",
        ),
        (
            "Hydrogen peroxide + Potassium sulfite",
            "Apă oxigenată + Sulfit de potasiu",
            &[("H2O2", "aq"), ("K2SO3", "aq")],
            &[("K2SO4", "aq"), ("H2O", "l")],
            false,
            "Room temperature, exothermic",
            "Temperatura camerei, exotermă",
            "Exothermic single-phase oxidation producing clear K2SO4(aq).",
            "Oxidare exotermă monofazică ce produce K2SO4(aq) limpede.",
        ),
        (
            "Hydrogen peroxide + Sulfur dioxide (flue scrubbing)",
            "Apă oxigenată + Dioxid de sulf (epurare gaze)",
            &[("H2O2", "aq"), ("SO2", "g")],
            &[("H2SO4", "aq")],
            false,
            "Room temperature, scrubber",
            "Temperatura camerei, scruber",
            "Quantitative absorption converting choking SO2 directly into H2SO4.",
            "Absorbție cantitativă ce transformă SO2 sufocant direct în H2SO4.",
        ),
        (
            "Hydrogen peroxide + Hydrogen sulfide",
            "Apă oxigenată + Hidrogen sulfurat",
            &[("H2O2", "aq"), ("H2S", "g")],
            &[("S", "s"), ("H2O", "l")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Rotten-egg odor vanishes as milky yellow elemental sulfur precipitates.",
            "Mirosul de ouă stricate dispare pe măsură ce precipită sulf galben lăptos.",
        ),
        (
            "Hydrogen peroxide + Lead(II) sulfide (painting restoration)",
            "Apă oxigenată + Sulfură de plumb(II) (restaurare picturi)",
            &[("H2O2", "aq"), ("PbS", "s")],
            &[("PbSO4", "s"), ("H2O", "l")],
            false,
            "Room temperature, dilute H2O2",
            "Temperatura camerei, H2O2 diluat",
            "Blackened PbS turns back to bright white PbSO4 — classic art restoration.",
            "PbS înnegrit redevine alb strălucitor ca PbSO4 — metodă clasică de restaurare.",
        ),
        (
            "Hydrogen peroxide + Sodium nitrite",
            "Apă oxigenată + Azotit de sodiu",
            &[("H2O2", "aq"), ("NaNO2", "aq")],
            &[("NaNO3", "aq"), ("H2O", "l")],
            false,
            "Weakly acidic aqueous",
            "Apos slab acid",
            "Smooth oxidation converting nitrite cleanly to nitrate.",
            "Oxidare lină ce transformă curat azotitul în azotat.",
        ),
        (
            "Hydrogen peroxide + Chromium(III) hydroxide (alkaline)",
            "Apă oxigenată + Hidroxid de crom(III) (alcalin)",
            &[("Cr(OH)3", "s"), ("NaOH", "aq"), ("H2O2", "aq")],
            &[("Na2CrO4", "aq"), ("H2O", "l")],
            false,
            "Warm alkaline aqueous",
            "Apos alcalin cald",
            "Gray-green Cr(OH)3 dissolves into bright lemon-yellow chromate solution.",
            "Cr(OH)3 verde-cenușiu se dizolvă într-o soluție galben-lămâie viu de cromat.",
        ),
        (
            "Hydrogen peroxide + Chromium(III) hydroxide in KOH",
            "Apă oxigenată + Hidroxid de crom(III) în KOH",
            &[("Cr(OH)3", "s"), ("KOH", "aq"), ("H2O2", "aq")],
            &[("K2CrO4", "aq"), ("H2O", "l")],
            false,
            "Warm alkaline aqueous",
            "Apos alcalin cald",
            "Clean alkaline oxidation of Cr(III) yielding yellow K2CrO4(aq).",
            "Oxidare alcalină curată a Cr(III) producând K2CrO4(aq) galben.",
        ),
        (
            "Hydrogen peroxide + Iron(II) hydroxide",
            "Apă oxigenată + Hidroxid de fier(II)",
            &[("Fe(OH)2", "s"), ("H2O2", "aq")],
            &[("Fe(OH)3", "s")],
            false,
            "Room temperature, aqueous suspension",
            "Temperatura camerei, suspensie apoasă",
            "Dirty pale green Fe(OH)2 rapidly turns rust-brown Fe(OH)3.",
            "Fe(OH)2 verde pal murdar devine rapid Fe(OH)3 brun-ruginiu.",
        ),
        (
            "Hydrogen peroxide + Manganese(II) hydroxide",
            "Apă oxigenată + Hidroxid de mangan(II)",
            &[("Mn(OH)2", "s"), ("H2O2", "aq")],
            &[("MnO2", "s"), ("H2O", "l")],
            false,
            "Room temperature, aqueous suspension",
            "Temperatura camerei, suspensie apoasă",
            "Off-white Mn(OH)2 darkens immediately to brown-black MnO2.",
            "Mn(OH)2 alb-gălbui se înnegrește imediat la MnO2 brun-negru.",
        ),
        (
            "Hydrogen peroxide + Potassium ferrocyanide (acidic)",
            "Apă oxigenată + Ferocianură de potasiu (acid)",
            &[("K4[Fe(CN)6]", "aq"), ("H2O2", "aq"), ("H2SO4", "aq")],
            &[("K3[Fe(CN)6]", "aq"), ("K2SO4", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous",
            "Temp. camerei, apos acidulat",
            "Pale yellow ferrocyanide deepens to orange-red ferricyanide.",
            "Ferocianura galben pal se intensifică la fericianură roșu-portocalie.",
        ),
        (
            "Hydrogen peroxide + Sodium cyanide (cyanide detoxification)",
            "Apă oxigenată + Cianură de sodiu (detoxifiere cianură)",
            &[("NaCN", "aq"), ("H2O2", "aq")],
            &[("NaOCN", "aq"), ("H2O", "l")],
            false,
            "Room temp, Cu2+ catalyst, fume hood",
            "Temp. camerei, catalizator Cu2+, nișă",
            "Industrial effluent treatment oxidizing toxic CN- to benign cyanate OCN-.",
            "Tratare industrială ce oxidează CN- toxic la cianat OCN- mult mai puțin toxic.",
        ),
        (
            "Hydrogen peroxide + Chlorine (H2O2 as reductant)",
            "Apă oxigenată + Clor (H2O2 ca reducător)",
            &[("Cl2", "g"), ("H2O2", "aq")],
            &[("HCl", "aq"), ("O2", "g")],
            false,
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Chlorine oxidizes H2O2 vigorously liberating oxygen (singlet O2 red chemiluminescence in base).",
            "Clorul oxidează viguros H2O2 degajând oxigen gazos.",
        ),
        (
            "Hydrogen peroxide + Bromine (H2O2 as reductant)",
            "Apă oxigenată + Brom (H2O2 ca reducător)",
            &[("Br2", "aq"), ("H2O2", "aq")],
            &[("HBr", "aq"), ("O2", "g")],
            false,
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Orange bromine water decolorizes while brisk oxygen bubbles evolve.",
            "Apa de brom portocalie se decolorează în timp ce se degajă bule vioaie de oxigen.",
        ),
        (
            "Hydrogen peroxide + Sodium arsenite",
            "Apă oxigenată + Arsenit de sodiu",
            &[("Na3AsO3", "aq"), ("H2O2", "aq")],
            &[("Na3AsO4", "aq"), ("H2O", "l")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Quantitative oxidation of As(III) to As(V) in aqueous solution.",
            "Oxidare cantitativă a As(III) la As(V) în soluție apoasă.",
        ),
        // I2 redox
        (
            "Iodine + Potassium thiosulfate (iodometry)",
            "Iod + Tiosulfat de potasiu (iodometrie)",
            &[("I2", "aq"), ("K2S2O3", "aq")],
            &[("KI", "aq"), ("K2S4O6", "aq")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Amber iodine solution turns sharply colorless at equivalence.",
            "Soluția chihlimbarie de iod devine brusc incoloră la echivalență.",
        ),
        (
            "Iodine + Sulfur dioxide + Water (Bunsen reaction)",
            "Iod + Dioxid de sulf + Apă (reacția Bunsen)",
            &[("I2", "s"), ("SO2", "g"), ("H2O", "l")],
            &[("H2SO4", "aq"), ("HI", "aq")],
            false,
            "20-120 C, S-I thermochemical H2 cycle",
            "20-120 C, ciclul termochimic S-I pentru H2",
            "Brown iodine decolorizes cleanly forming sulfuric and hydroiodic acids.",
            "Iodul brun se decolorează curat formând acizii sulfuric și iodhidric.",
        ),
        (
            "Iodine + Hydrogen sulfide",
            "Iod + Hidrogen sulfurat",
            &[("I2", "aq"), ("H2S", "g")],
            &[("HI", "aq"), ("S", "s")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Classic HI synthesis: brown iodine decolorizes while yellow sulfur settles.",
            "Sinteză clasică de HI: iodul brun se decolorează și se depune sulf galben.",
        ),
        (
            "Iodine + Sodium sulfite + Water",
            "Iod + Sulfit de sodiu + Apă",
            &[("I2", "aq"), ("Na2SO3", "aq"), ("H2O", "l")],
            &[("Na2SO4", "aq"), ("HI", "aq")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Brown iodine color vanishes rapidly as sulfite oxidizes to sulfate.",
            "Culoarea brună a iodului dispare rapid prin oxidarea sulfitului la sulfat.",
        ),
        (
            "Iodine + Chlorine + Water (iodic acid prep)",
            "Iod + Clor + Apă (prepararea acidului iodic)",
            &[("I2", "s"), ("Cl2", "g"), ("H2O", "l")],
            &[("HIO3", "aq"), ("HCl", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Excess chlorine oxidizes iodine suspension completely to clear HIO3(aq).",
            "Excesul de clor oxidează complet suspensia de iod la HIO3(aq) limpede.",
        ),
        (
            "Iodine + Ascorbic acid (Vitamin C titration)",
            "Iod + Acid ascorbic (titrarea vitaminei C)",
            &[("I2", "aq"), ("C6H8O6", "aq")],
            &[("C6H6O6", "aq"), ("HI", "aq")],
            false,
            "Room temp, starch indicator",
            "Temp. camerei, indicator amidon",
            "Amber iodine is instantly reduced until a persistent blue-black endpoint appears.",
            "Iodul chihlimbar este redus instantaneu până la apariția punctului final albastru-negru.",
        ),
        (
            "Iodine + Hydrazine (volumetric redox)",
            "Iod + Hidrazină (redox volumetric)",
            &[("I2", "aq"), ("N2H4", "aq")],
            &[("N2", "g"), ("HI", "aq")],
            false,
            "Room temp, weakly buffered aqueous",
            "Temp. camerei, apos slab tamponat",
            "Brown iodine clears briskly with steady bubbles of inert N2 gas.",
            "Iodul brun se decolorează rapid cu degajare constantă de bule de N2 inert.",
        ),
        (
            "Iodine + Tin(II) chloride in HCl",
            "Iod + Clorură de staniu(II) în HCl",
            &[("I2", "aq"), ("SnCl2", "aq"), ("HCl", "aq")],
            &[("SnCl4", "aq"), ("HI", "aq")],
            false,
            "Room temperature, acidic aqueous",
            "Temperatura camerei, apos acid",
            "Iodine decolorizes cleanly as Sn(II) oxidizes to Sn(IV).",
            "Iodul se decolorează curat pe măsură ce Sn(II) se oxidează la Sn(IV).",
        ),
        // FeCl3 / Fe2(SO4)3 redox
        (
            "Iron(III) chloride + Copper (PCB etching)",
            "Clorură de fier(III) + Cupru (corodare cablaje PCB)",
            &[("FeCl3", "aq"), ("Cu", "s")],
            &[("FeCl2", "aq"), ("CuCl2", "aq")],
            false,
            "30-50 C, aqueous etchant bath",
            "30-50 C, baie apoasă de corodare",
            "Amber FeCl3 smoothly etches copper foil into a dark olive-green bath.",
            "FeCl3 chihlimbar corodează uniform folia de cupru transformând baia în verde-măsliniu închis.",
        ),
        (
            "Iron(III) chloride + Iron (comproportionation)",
            "Clorură de fier(III) + Fier (comproporționare)",
            &[("FeCl3", "aq"), ("Fe", "s")],
            &[("FeCl2", "aq")],
            false,
            "Warm slightly acidic solution",
            "Soluție slab acidă caldă",
            "Yellow-brown ferric solution shifts gradually to pale green FeCl2(aq).",
            "Soluția ferică galben-brună trece treptat în FeCl2(aq) verde pal.",
        ),
        (
            "Iron(III) chloride + Tin(II) chloride",
            "Clorură de fier(III) + Clorură de staniu(II)",
            &[("FeCl3", "aq"), ("SnCl2", "aq")],
            &[("FeCl2", "aq"), ("SnCl4", "aq")],
            false,
            "Warm HCl-acidified aqueous",
            "Apos cald acidulat cu HCl",
            "Golden-yellow FeCl3 decolorizes to nearly colorless pale green FeCl2.",
            "FeCl3 galben-auriu se decolorează la FeCl2 verde pal aproape incolor.",
        ),
        (
            "Iron(III) chloride + Sodium iodide",
            "Clorură de fier(III) + Iodură de sodiu",
            &[("FeCl3", "aq"), ("NaI", "aq")],
            &[("FeCl2", "aq"), ("NaCl", "aq"), ("I2", "aq")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Yellow ferric solution darkens immediately to rich red-brown iodine.",
            "Soluția ferică galbenă se închide imediat la roșu-brun intens din cauza iodului.",
        ),
        (
            "Iron(III) chloride + Hydrogen sulfide",
            "Clorură de fier(III) + Hidrogen sulfurat",
            &[("FeCl3", "aq"), ("H2S", "g")],
            &[("FeCl2", "aq"), ("HCl", "aq"), ("S", "s")],
            false,
            "Room temp, acidic aqueous, hood",
            "Temp. camerei, apos acid, nișă",
            "Amber solution turns pale green and cloudy with precipitated yellow sulfur.",
            "Soluția chihlimbarie devine verde pal și tulbure cu sulf galben precipitat.",
        ),
        (
            "Iron(III) chloride + Sulfur dioxide + Water",
            "Clorură de fier(III) + Dioxid de sulf + Apă",
            &[("FeCl3", "aq"), ("SO2", "g"), ("H2O", "l")],
            &[("FeCl2", "aq"), ("H2SO4", "aq"), ("HCl", "aq")],
            false,
            "Warm aqueous, gas bubbling",
            "Apos cald, barbotare gaz",
            "Yellow Fe(III) reduces smoothly to pale green Fe(II) solution.",
            "Fe(III) galben se reduce lin la soluție verde pal de Fe(II).",
        ),
        (
            "Iron(III) sulfate + Potassium iodide",
            "Sulfat de fier(III) + Iodură de potasiu",
            &[("Fe2(SO4)3", "aq"), ("KI", "aq")],
            &[("FeSO4", "aq"), ("K2SO4", "aq"), ("I2", "aq")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Turns dark amber-brown as Fe(III) oxidizes iodide to iodine.",
            "Devine brun-chihlimbar închis pe măsură ce Fe(III) oxidează iodura la iod.",
        ),
        (
            "Iron(III) sulfate + Copper",
            "Sulfat de fier(III) + Cupru",
            &[("Fe2(SO4)3", "aq"), ("Cu", "s")],
            &[("FeSO4", "aq"), ("CuSO4", "aq")],
            false,
            "Warm acidic aqueous",
            "Apos acid cald",
            "Hydrometallurgical copper leaching shifts amber liquid to blue-green.",
            "Leșierea hidrometalurgică a cuprului schimbă lichidul chihlimbar în albastru-verzui.",
        ),
        (
            "Iron(III) sulfate + Iron (comproportionation)",
            "Sulfat de fier(III) + Fier (comproporționare)",
            &[("Fe2(SO4)3", "aq"), ("Fe", "s")],
            &[("FeSO4", "aq")],
            false,
            "Warm acidic aqueous",
            "Apos acid cald",
            "Converts yellow ferric sulfate cleanly into pale green ferrous sulfate.",
            "Convertește sulfatul feric galben curat în sulfat feros verde pal.",
        ),
        (
            "Iron(III) sulfate + Sulfur dioxide + Water",
            "Sulfat de fier(III) + Dioxid de sulf + Apă",
            &[("Fe2(SO4)3", "aq"), ("SO2", "g"), ("H2O", "l")],
            &[("FeSO4", "aq"), ("H2SO4", "aq")],
            false,
            "Room temp to warm, aqueous",
            "Temp. camerei la cald, apos",
            "Yellow solution lightens to faint green FeSO4 while acidifying.",
            "Soluția galbenă se deschide la FeSO4 verde pal acidulându-se.",
        ),
        // MnO2 & PbO2 redox
        (
            "Manganese dioxide + Hydrobromic acid",
            "Dioxid de mangan + Acid bromhidric",
            &[("MnO2", "s"), ("HBr", "aq")],
            &[("MnBr2", "aq"), ("Br2", "l"), ("H2O", "l")],
            false,
            "Warm conc. HBr, fume hood",
            "HBr conc. cald, nișă",
            "Black MnO2 dissolves liberating heavy red-brown bromine vapors.",
            "MnO2 negru se dizolvă eliberând vapori grei roșu-bruni de brom.",
        ),
        (
            "Manganese dioxide + NaCl + Sulfuric acid (Cl2 prep)",
            "Dioxid de mangan + NaCl + Acid sulfuric (prep. Cl2)",
            &[("MnO2", "s"), ("NaCl", "s"), ("H2SO4", "aq")],
            &[("MnSO4", "aq"), ("Na2SO4", "aq"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Gentle heating, fume hood",
            "Încălzire ușoară, nișă",
            "Classic laboratory chlorine generator releasing yellow-green Cl2 gas.",
            "Generator clasic de laborator pentru clor gazos galben-verzui.",
        ),
        (
            "Manganese dioxide + KBr + Sulfuric acid (Br2 prep)",
            "Dioxid de mangan + KBr + Acid sulfuric (prep. Br2)",
            &[("MnO2", "s"), ("KBr", "s"), ("H2SO4", "aq")],
            &[("MnSO4", "aq"), ("K2SO4", "aq"), ("Br2", "g"), ("H2O", "l")],
            false,
            "Gentle heating, all-glass retort, hood",
            "Încălzire ușoară, retortă sticlă, nișă",
            "Distills dense dark reddish-brown bromine vapor.",
            "Distilă vapori denși roșu-bruni închiși de brom.",
        ),
        (
            "Manganese dioxide + KI + Sulfuric acid (I2 prep)",
            "Dioxid de mangan + KI + Acid sulfuric (prep. I2)",
            &[("MnO2", "s"), ("KI", "s"), ("H2SO4", "aq")],
            &[("MnSO4", "aq"), ("K2SO4", "aq"), ("I2", "s"), ("H2O", "l")],
            false,
            "Gentle heating, fume hood",
            "Încălzire ușoară, nișă",
            "Sublimes dazzling violet iodine vapor condensing to metallic-gray crystals.",
            "Sublimează vapori violeți intens de iod ce condensează în cristale cenușiu-metalice.",
        ),
        (
            "Manganese dioxide + Oxalic acid + Sulfuric acid",
            "Dioxid de mangan + Acid oxalic + Acid sulfuric",
            &[("MnO2", "s"), ("H2C2O4", "aq"), ("H2SO4", "aq")],
            &[("MnSO4", "aq"), ("CO2", "g"), ("H2O", "l")],
            false,
            "60-80 C, analytical assay of pyrolusite",
            "60-80 C, dozarea analitică a piroluzitei",
            "Black MnO2 powder dissolves completely with brisk CO2 effervescence.",
            "Pulberea neagră de MnO2 se dizolvă complet cu efervescență vioaie de CO2.",
        ),
        (
            "Manganese dioxide + Iron(II) sulfate (acidic)",
            "Dioxid de mangan + Sulfat de fier(II) (acid)",
            &[("MnO2", "s"), ("FeSO4", "aq"), ("H2SO4", "aq")],
            &[("MnSO4", "aq"), ("Fe2(SO4)3", "aq"), ("H2O", "l")],
            false,
            "Warm acidified aqueous",
            "Apos acidulat cald",
            "Black MnO2 disappears into clear amber ferric/manganous solution.",
            "MnO2 negru dispare într-o soluție limpede chihlimbarie ferică/manganoasă.",
        ),
        (
            "Manganese dioxide + Sulfur dioxide",
            "Dioxid de mangan + Dioxid de sulf",
            &[("MnO2", "s"), ("SO2", "g")],
            &[("MnSO4", "s")],
            false,
            "Aqueous slurry or 300 C dry scrubbing",
            "Suspensie apoasă sau epurare uscată la 300 C",
            "Black MnO2 absorbs SO2 cleanly forming soluble pale pink MnSO4.",
            "MnO2 negru absoarbe curat SO2 formând MnSO4 roz pal solubil.",
        ),
        (
            "Manganese dioxide + KOH + O2 (manganate fusion)",
            "Dioxid de mangan + KOH + O2 (topire la manganat)",
            &[("MnO2", "s"), ("KOH", "s"), ("O2", "g")],
            &[("K2MnO4", "s"), ("H2O", "g")],
            false,
            "350-400 C, industrial KMnO4 stage 1",
            "350-400 C, etapa 1 industrială KMnO4",
            "Alkaline oxidative roast turns black pyrolusite into dark green K2MnO4.",
            "Prăjirea oxidativă alcalină transformă piroluzita neagră în K2MnO4 verde închis.",
        ),
        (
            "Manganese dioxide + KOH + KClO3 (manganate prep)",
            "Dioxid de mangan + KOH + KClO3 (prep. manganat)",
            &[("MnO2", "s"), ("KOH", "s"), ("KClO3", "s")],
            &[("K2MnO4", "s"), ("KCl", "s"), ("H2O", "g")],
            false,
            "Fusion ~300 C, crucible",
            "Topire ~300 C, creuzet",
            "Molten mixture turns deep emerald-green on dissolving in water.",
            "Amestecul topit dă o soluție verde-smarald profund la dizolvare în apă.",
        ),
        (
            "Lead(IV) oxide + Conc. hydrochloric acid",
            "Oxid de plumb(IV) + Acid clorhidric conc.",
            &[("PbO2", "s"), ("HCl", "aq")],
            &[("PbCl2", "s"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Room temp to warm, fume hood",
            "Temp. camerei la cald, nișă",
            "Chocolate-brown PbO2 oxidizes HCl to yellow-green Cl2 leaving white PbCl2.",
            "PbO2 brun-ciocolatiu oxidează HCl la Cl2 galben-verzui lăsând PbCl2 alb.",
        ),
        (
            "Lead-acid battery overall discharge/charge",
            "Acumulatorul cu plumb (descărcare/încărcare globală)",
            &[("Pb", "s"), ("PbO2", "s"), ("H2SO4", "aq")],
            &[("PbSO4", "s"), ("H2O", "l")],
            true,
            "Room temp, ~2.04 V per cell",
            "Temp. camerei, ~2.04 V per celulă",
            "Electrolyte density drops on discharge as white PbSO4 coats both plates.",
            "Densitatea electrolitului scade la descărcare pe măsură ce PbSO4 acoperă plăcile.",
        ),
        (
            "Red lead (Pb3O4) + Conc. hydrochloric acid",
            "Miniu de plumb (Pb3O4) + Acid clorhidric conc.",
            &[("Pb3O4", "s"), ("HCl", "aq")],
            &[("PbCl2", "s"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Warm conc. HCl, fume hood",
            "HCl conc. cald, nișă",
            "Bright orange-red minium evolves Cl2 gas leaving white PbCl2 needles.",
            "Miniul roșu-portocaliu degajă Cl2 gazos lăsând ace albe de PbCl2.",
        ),
        (
            "Lead(IV) oxide + Manganese(II) sulfate (Crum Mn test)",
            "Oxid de plumb(IV) + Sulfat de mangan(II) (testul Crum)",
            &[("PbO2", "s"), ("MnSO4", "aq"), ("HNO3", "aq")],
            &[("HMnO4", "aq"), ("PbSO4", "s"), ("Pb(NO3)2", "aq"), ("H2O", "l")],
            false,
            "Boiling conc. HNO3, analytical test",
            "HNO3 conc. la fierbere, test analitic",
            "Supernatant turns unmistakable magenta-purple confirming trace Mn2+.",
            "Supernatantul devine violet-magenta inconfundabil confirmând urme de Mn2+.",
        ),
        // KClO3, NaClO, KBrO3, KIO3, Ca(ClO)2, NaClO2 redox
        (
            "Potassium chlorate + Conc. hydrochloric acid",
            "Clorat de potasiu + Acid clorhidric conc.",
            &[("KClO3", "s"), ("HCl", "aq")],
            &[("KCl", "aq"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Immediate brisk release of dense yellow-green chlorine gas.",
            "Degajare imediată și vioaie de clor gazos galben-verzui dens.",
        ),
        (
            "Sodium chlorate + Conc. hydrochloric acid",
            "Clorat de sodiu + Acid clorhidric conc.",
            &[("NaClO3", "s"), ("HCl", "aq")],
            &[("NaCl", "aq"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Rapid exothermic evolution of choking chlorine gas.",
            "Degajare exotermă rapidă de clor gazos sufocant.",
        ),
        (
            "Potassium chlorate + Potassium iodide (acidic)",
            "Clorat de potasiu + Iodură de potasiu (acid)",
            &[("KClO3", "aq"), ("KI", "aq"), ("H2SO4", "aq")],
            &[("KCl", "aq"), ("K2SO4", "aq"), ("I2", "s"), ("H2O", "l")],
            false,
            "Warm acidified aqueous",
            "Apos acidulat cald",
            "Liberates dark brown iodine from acidified iodide.",
            "Eliberează iod brun închis din iodura acidulată.",
        ),
        (
            "Potassium chlorate + Iron(II) sulfate (acidic)",
            "Clorat de potasiu + Sulfat de fier(II) (acid)",
            &[("KClO3", "aq"), ("FeSO4", "aq"), ("H2SO4", "aq")],
            &[("KCl", "aq"), ("Fe2(SO4)3", "aq"), ("H2O", "l")],
            false,
            "Warm acidified aqueous",
            "Apos acidulat cald",
            "Six-electron chlorate oxidation turns green Fe(II) deep amber-yellow.",
            "Oxidarea cu șase electroni de către clorat virează Fe(II) verde în chihlimbar.",
        ),
        (
            "Potassium chlorate + Sucrose (screaming gummy bear)",
            "Clorat de potasiu + Zaharoză (ursulețul țipător)",
            &[("KClO3", "l"), ("C12H22O11", "s")],
            &[("KCl", "s"), ("CO2", "g"), ("H2O", "g")],
            false,
            "Molten KClO3 (~400 C), blast shield & hood",
            "KClO3 topit (~400 C), ecran și nișă",
            "Roaring lilac-violet flame and dense steam plume from violent sugar oxidation.",
            "Flacără liliachie-violetă zgomotoasă și nor dens de abur din oxidarea violentă a zahărului.",
        ),
        (
            "Potassium chlorate + Sulfur (pyrotechnic redox)",
            "Clorat de potasiu + Sulf (redox pirotehnic)",
            &[("KClO3", "s"), ("S", "s")],
            &[("KCl", "s"), ("SO2", "g")],
            false,
            "Friction/ignition (extremely sensitive)",
            "Frecare/aprindere (extrem de sensibil)",
            "Intense bright flash releasing choking SO2 smoke.",
            "Flash intens strălucitor ce eliberează fum sufocant de SO2.",
        ),
        (
            "Potassium chlorate + Carbon",
            "Clorat de potasiu + Carbon",
            &[("KClO3", "s"), ("C", "s")],
            &[("KCl", "s"), ("CO2", "g")],
            false,
            "Ignition, fume hood",
            "Aprindere, nișă",
            "Deflagrates fiercely with lilac potassium flame.",
            "Deflagrează violent cu flacără liliachie caracteristică potasiului.",
        ),
        (
            "Potassium bromate + Potassium bromide (acidic comproportionation)",
            "Bromat de potasiu + Bromură de potasiu (comproporționare acidă)",
            &[("KBrO3", "aq"), ("KBr", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("Br2", "aq"), ("H2O", "l")],
            false,
            "Room temp, acidified aqueous, hood",
            "Temp. camerei, apos acidulat, nișă",
            "Colorless mixture snaps instantaneously to deep orange-brown bromine.",
            "Amestecul incolor devine instantaneu brom portocaliu-brun intens.",
        ),
        (
            "Potassium iodate + Potassium iodide (acidic comproportionation)",
            "Iodat de potasiu + Iodură de potasiu (comproporționare acidă)",
            &[("KIO3", "aq"), ("KI", "aq"), ("H2SO4", "aq")],
            &[("K2SO4", "aq"), ("I2", "s"), ("H2O", "l")],
            false,
            "Room temp, analytical iodometry",
            "Temp. camerei, iodometrie analitică",
            "Standard quantitative I2 release turning dark amber immediately.",
            "Eliberare cantitativă standard de I2, virând imediat în brun-chihlimbar închis.",
        ),
        (
            "Potassium iodate + Sodium bisulfite (Landolt iodine clock step 1)",
            "Iodat de potasiu + Bisulfit de sodiu (ceasul cu iod Landolt)",
            &[("KIO3", "aq"), ("NaHSO3", "aq")],
            &[("KI", "aq"), ("NaHSO4", "aq")],
            false,
            "Room temp, aqueous clock reaction",
            "Temp. camerei, reacție ceas apoasă",
            "Rate-determining induction step before sudden blue-black starch flash.",
            "Etapa determinantă de inducție înaintea virajului brusc albastru-negru cu amidon.",
        ),
        (
            "Sodium hypochlorite + Potassium iodide (alkaline)",
            "Hipoclorit de sodiu + Iodură de potasiu",
            &[("NaClO", "aq"), ("KI", "aq"), ("H2O", "l")],
            &[("NaCl", "aq"), ("I2", "aq"), ("KOH", "aq")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Bleach rapidly oxidizes iodide producing dark brown iodine.",
            "Hipocloritul oxidează rapid iodura producând iod brun închis.",
        ),
        (
            "Sodium hypochlorite + Sodium sulfite (dechlorination)",
            "Hipoclorit de sodiu + Sulfit de sodiu (declorinare)",
            &[("NaClO", "aq"), ("Na2SO3", "aq")],
            &[("NaCl", "aq"), ("Na2SO4", "aq")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Bleach odor vanishes immediately as hypochlorite reduces cleanly to NaCl.",
            "Mirosul de clor dispare imediat prin reducerea curată a hipocloritului la NaCl.",
        ),
        (
            "Sodium hypochlorite + Sodium nitrite",
            "Hipoclorit de sodiu + Azotit de sodiu",
            &[("NaClO", "aq"), ("NaNO2", "aq")],
            &[("NaCl", "aq"), ("NaNO3", "aq")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Clean exothermic oxidation of nitrite to nitrate.",
            "Oxidare exotermă curată a azotitului la azotat.",
        ),
        (
            "Sodium hypochlorite + Ammonia (chloramine hazard)",
            "Hipoclorit de sodiu + Amoniac (pericol cloramină)",
            &[("NaClO", "aq"), ("NH3", "aq")],
            &[("NH2Cl", "g"), ("NaOH", "aq")],
            false,
            "Room temp (NEVER mix bleach & ammonia)",
            "Temp. camerei (NU amestecați clor cu amoniac)",
            "Hazardous formation of toxic irritating monochloramine vapor.",
            "Formare periculoasă de vapori toxici și iritanți de monocloramină.",
        ),
        (
            "Sodium hypochlorite + Ammonia (Raschig hydrazine synthesis)",
            "Hipoclorit de sodiu + Amoniac (sinteza Raschig a hidrazinei)",
            &[("NaClO", "aq"), ("NH3", "aq")],
            &[("N2H4", "aq"), ("NaCl", "aq"), ("H2O", "l")],
            false,
            "130 C, excess NH3, gelatin inhibitor",
            "130 C, exces de NH3, inhibitor gelatină",
            "Industrial synthesis yielding aqueous hydrazine via chloramine intermediate.",
            "Sinteză industrială ce produce hidrazină apoasă prin intermediar cloramină.",
        ),
        (
            "Calcium hypochlorite + Hydrochloric acid",
            "Hipoclorit de calciu + Acid clorhidric",
            &[("Ca(ClO)2", "s"), ("HCl", "aq")],
            &[("CaCl2", "aq"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Pool-shock powder fizzes violently releasing dense yellow-green Cl2.",
            "Pulberea de hipoclorit face efervescență violentă degajând Cl2 galben-verzui dens.",
        ),
        (
            "Potassium hypochlorite + Hydrochloric acid",
            "Hipoclorit de potasiu + Acid clorhidric",
            &[("KClO", "aq"), ("HCl", "aq")],
            &[("KCl", "aq"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Immediate hazardous evolution of choking chlorine gas.",
            "Degajare imediată periculoasă de clor gazos sufocant.",
        ),
        (
            "Sodium chlorite + Chlorine (ClO2 pulp bleaching)",
            "Clorit de sodiu + Clor (generare ClO2)",
            &[("NaClO2", "aq"), ("Cl2", "g")],
            &[("NaCl", "aq"), ("ClO2", "g")],
            false,
            "Room temp, industrial generator, hood",
            "Temp. camerei, generator industrial, nișă",
            "Produces bright yellow-green chlorine dioxide gas cleanly.",
            "Produce curat dioxid de clor gazos galben-verzui aprins.",
        ),
        // Persulfate, Cerium(IV), Bismuthate, Manganate, Chlorine, Halogens, Nitrogen oxides, Superoxides
        (
            "Potassium persulfate + Potassium iodide (persulfate clock)",
            "Persulfat de potasiu + Iodură de potasiu (ceas cu persulfat)",
            &[("K2S2O8", "aq"), ("KI", "aq")],
            &[("K2SO4", "aq"), ("I2", "aq")],
            false,
            "Room temp, classic kinetics experiment",
            "Temp. camerei, experiment clasic de cinetică",
            "Gradual amber darkening from liberated iodine (blue-black with starch).",
            "Întunecare treptată la chihlimbar din cauza iodului eliberat (albastru-negru cu amidon).",
        ),
        (
            "Sodium persulfate + Potassium iodide",
            "Persulfat de sodiu + Iodură de potasiu",
            &[("Na2S2O8", "aq"), ("KI", "aq")],
            &[("Na2SO4", "aq"), ("K2SO4", "aq"), ("I2", "aq")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Colorless reagents develop steady amber-brown iodine coloration.",
            "Reactivii incolori dezvoltă o colorație brun-chihlimbarie constantă de iod.",
        ),
        (
            "Ammonium persulfate + Iron(II) sulfate",
            "Persulfat de amoniu + Sulfat de fier(II)",
            &[("(NH4)2S2O8", "aq"), ("FeSO4", "aq")],
            &[("(NH4)2SO4", "aq"), ("Fe2(SO4)3", "aq")],
            false,
            "Room temperature, acidic aqueous",
            "Temperatura camerei, apos acid",
            "Pale green Fe(II) oxidizes rapidly to golden Fe(III).",
            "Fe(II) verde pal se oxidează rapid la Fe(III) auriu.",
        ),
        (
            "Potassium persulfate + Manganese(II) sulfate (to HMnO4)",
            "Persulfat de potasiu + Sulfat de mangan(II) (la HMnO4)",
            &[("K2S2O8", "aq"), ("MnSO4", "aq"), ("H2O", "l")],
            &[("K2SO4", "aq"), ("HMnO4", "aq"), ("H2SO4", "aq")],
            false,
            "Warm, AgNO3 catalyst",
            "Cald, catalizator AgNO3",
            "Colorless Mn(II) turns intense violet permanganate in Ag+-catalyzed oxidation.",
            "Mn(II) incolor devine permanganat violet intens prin oxidare catalizată cu Ag+.",
        ),
        (
            "Cerium(IV) sulfate + Iron(II) sulfate (cerimetry)",
            "Sulfat de ceriu(IV) + Sulfat de fier(II) (cerimetrie)",
            &[("Ce(SO4)2", "aq"), ("FeSO4", "aq")],
            &[("Ce2(SO4)3", "aq"), ("Fe2(SO4)3", "aq")],
            false,
            "Room temp, H2SO4 medium, ferroin indicator",
            "Temp. camerei, mediu H2SO4, indicator feroină",
            "Clean single-electron oxidation shifting orange Ce(IV) to colorless Ce(III).",
            "Oxidare curată cu un electron trecând Ce(IV) portocaliu în Ce(III) incolor.",
        ),
        (
            "Cerium(IV) sulfate + Oxalic acid",
            "Sulfat de ceriu(IV) + Acid oxalic",
            &[("Ce(SO4)2", "aq"), ("H2C2O4", "aq")],
            &[("Ce2(SO4)3", "aq"), ("CO2", "g"), ("H2SO4", "aq")],
            false,
            "~50 C, acidic aqueous",
            "~50 C, apos acid",
            "Yellow-orange Ce(IV) decolorizes evolving clean CO2 bubbles.",
            "Ce(IV) galben-portocaliu se decolorează degajând bule curate de CO2.",
        ),
        (
            "Sodium bismuthate + Manganese(II) sulfate (Mn2+ test)",
            "Bismutat de sodiu + Sulfat de mangan(II) (test Mn2+)",
            &[("NaBiO3", "s"), ("MnSO4", "aq"), ("H2SO4", "aq")],
            &[("Na2SO4", "aq"), ("Bi2(SO4)3", "aq"), ("HMnO4", "aq"), ("H2O", "l")],
            false,
            "Cold dilute acid, qualitative test",
            "Acid diluat rece, test calitativ",
            "Instant vivid purple permanganate even in cold solution.",
            "Apare instantaneu permanganat violet aprins chiar și la rece.",
        ),
        (
            "Potassium manganate + Chlorine (KMnO4 stage 2)",
            "Manganat de potasiu + Clor (etapa 2 KMnO4)",
            &[("K2MnO4", "aq"), ("Cl2", "g")],
            &[("KMnO4", "aq"), ("KCl", "aq")],
            false,
            "Room temp, fume hood",
            "Temp. camerei, nișă",
            "Deep green K2MnO4 solution transforms into rich royal-purple KMnO4.",
            "Soluția verde închis de K2MnO4 se transformă în KMnO4 violet regal intens.",
        ),
        (
            "Potassium manganate + Carbon dioxide (disproportionation)",
            "Manganat de potasiu + Dioxid de carbon (disproporționare)",
            &[("K2MnO4", "aq"), ("CO2", "g")],
            &[("KMnO4", "aq"), ("MnO2", "s"), ("K2CO3", "aq")],
            false,
            "Room temp, CO2 bubbling",
            "Temp. camerei, barbotare CO2",
            "Green manganate turns purple while precipitating brown MnO2.",
            "Manganatul verde devine violet precipitând simultan MnO2 brun.",
        ),
        (
            "Potassium manganate + Sulfuric acid (acid disproportionation)",
            "Manganat de potasiu + Acid sulfuric (disproporționare acidă)",
            &[("K2MnO4", "aq"), ("H2SO4", "aq")],
            &[("KMnO4", "aq"), ("MnO2", "s"), ("K2SO4", "aq"), ("H2O", "l")],
            false,
            "Room temp, dilute acid",
            "Temp. camerei, acid diluat",
            "Neutralizing alkali instantly shifts green Mn(VI) into purple Mn(VII) + brown MnO2.",
            "Acidularea transformă instantaneu Mn(VI) verde în Mn(VII) violet și MnO2 brun.",
        ),
        (
            "Hydrazine + Dinitrogen tetroxide (hypergolic propellant)",
            "Hidrazină + Tetraoxid de diazot (propulsant hipergol)",
            &[("N2H4", "l"), ("N2O4", "l")],
            &[("N2", "g"), ("H2O", "g")],
            false,
            "Ambient contact — spontaneous hypergolic ignition",
            "Contact ambiental — autoaprindere hipergolică spontană",
            "Ignites instantaneously on contact without spark; used in spacecraft thrusters.",
            "Se aprinde instantaneu la contact fără scânteie; folosit la motoare spațiale.",
        ),
        (
            "Hydrazine + Hydrogen peroxide (rocket bipropellant)",
            "Hidrazină + Peroxid de hidrogen (bipropulsant rachetă)",
            &[("N2H4", "l"), ("H2O2", "l")],
            &[("N2", "g"), ("H2O", "g")],
            false,
            "Contact with Cu/catalyst — energetic",
            "Contact cu catalizator Cu — energică",
            "Violent exothermic expansion producing superheated steam and nitrogen.",
            "Expansiune exotermă violentă producând abur supraîncălzit și azot.",
        ),
        (
            "Ammonia + Chlorine (leak-test smoke)",
            "Amoniac + Clor (test de scurgeri cu fum alb)",
            &[("NH3", "g"), ("Cl2", "g")],
            &[("N2", "g"), ("NH4Cl", "s")],
            false,
            "Room temperature, excess NH3",
            "Temperatura camerei, exces NH3",
            "Immediate dense white NH4Cl cloud reveals even trace chlorine leaks.",
            "Nor dens alb imediat de NH4Cl ce indică chiar și urme de scurgeri de clor.",
        ),
        (
            "Ammonia + Nitric oxide (SCR DeNOx catalysis)",
            "Amoniac + Monoxid de azot (reducere catalitică SCR)",
            &[("NH3", "g"), ("NO", "g")],
            &[("N2", "g"), ("H2O", "g")],
            false,
            "300-400 C, V2O5/TiO2 catalyst",
            "300-400 C, catalizator V2O5/TiO2",
            "Abates toxic exhaust NO cleanly to harmless N2 and water vapor.",
            "Reduce curat NO toxic din gazele de ardere la N2 inofensiv și vapori de apă.",
        ),
        (
            "Ammonia + Nitrogen dioxide (SCR DeNOx)",
            "Amoniac + Dioxid de azot (reducere catalitică SCR)",
            &[("NH3", "g"), ("NO2", "g")],
            &[("N2", "g"), ("H2O", "g")],
            false,
            "250-350 C, zeolite/V2O5 catalyst",
            "250-350 C, catalizator zeolit/V2O5",
            "Brown NO2 clears completely into harmless nitrogen and steam.",
            "NO2 brun dispare complet transformându-se în azot inofensiv și abur.",
        ),
        (
            "Nitric oxide + Carbon monoxide (three-way catalytic converter)",
            "Monoxid de azot + Monoxid de carbon (catalizator auto)",
            &[("NO", "g"), ("CO", "g")],
            &[("N2", "g"), ("CO2", "g")],
            false,
            "350-500 C, Pt-Pd-Rh monolith",
            "350-500 C, monolit Pt-Pd-Rh",
            "Simultaneously detoxifies two automotive exhaust pollutants.",
            "Detoxifiază simultan doi poluanți majori din gazele de eșapament.",
        ),
        (
            "Nitrogen dioxide + Sulfur dioxide (lead-chamber process)",
            "Dioxid de azot + Dioxid de sulf (procedeul camerelor de plumb)",
            &[("NO2", "g"), ("SO2", "g")],
            &[("NO", "g"), ("SO3", "g")],
            false,
            "50-100 C, gas phase",
            "50-100 C, fază gazoasă",
            "Brown NO2 oxidizes SO2 to SO3 while fading to colorless NO.",
            "NO2 brun oxidează SO2 la SO3 decolorându-se la NO incolor.",
        ),
        (
            "Hydrogen sulfide + Chlorine (to sulfur)",
            "Hidrogen sulfurat + Clor (la sulf)",
            &[("H2S", "g"), ("Cl2", "g")],
            &[("S", "s"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Yellow sulfur film coats vessel walls while acidic HCl fumes form.",
            "Peliculă galbenă de sulf acoperă pereții vasului formând vapori acizi de HCl.",
        ),
        (
            "Hydrogen sulfide + Excess chlorine water (to H2SO4)",
            "Hidrogen sulfurat + Exces apă de clor (la H2SO4)",
            &[("H2S", "g"), ("Cl2", "aq"), ("H2O", "l")],
            &[("H2SO4", "aq"), ("HCl", "aq")],
            false,
            "Room temp, excess Cl2(aq), hood",
            "Temp. camerei, exces Cl2(aq), nișă",
            "Excess chlorine oxidizes H2S all the way to clear strongly acidic H2SO4.",
            "Excesul de clor oxidează H2S complet până la H2SO4 limpede puternic acid.",
        ),
        (
            "Sulfur dioxide + Chlorine + Water",
            "Dioxid de sulf + Clor + Apă",
            &[("SO2", "g"), ("Cl2", "g"), ("H2O", "l")],
            &[("H2SO4", "aq"), ("HCl", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Yellow-green chlorine water decolorizes completely forming strong acids.",
            "Apa de clor galben-verzuie se decolorează complet formând acizi tari.",
        ),
        (
            "Sulfur dioxide + Bromine + Water",
            "Dioxid de sulf + Brom + Apă",
            &[("SO2", "g"), ("Br2", "aq"), ("H2O", "l")],
            &[("H2SO4", "aq"), ("HBr", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Orange bromine water turns instantly colorless as SO2 reduces Br2.",
            "Apa de brom portocalie devine instantaneu incoloră la barbotarea cu SO2.",
        ),
        (
            "Iron(II) chloride + Chlorine",
            "Clorură de fier(II) + Clor",
            &[("FeCl2", "aq"), ("Cl2", "g")],
            &[("FeCl3", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Pale green FeCl2 turns rich golden-yellow FeCl3 immediately.",
            "FeCl2 verde pal virează imediat în FeCl3 galben-auriu intens.",
        ),
        (
            "Tin(II) chloride + Chlorine",
            "Clorură de staniu(II) + Clor",
            &[("SnCl2", "aq"), ("Cl2", "g")],
            &[("SnCl4", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Exothermic oxidation of Sn(II) to fuming Sn(IV) chloride.",
            "Oxidare exotermă a Sn(II) la clorură de staniu(IV).",
        ),
        (
            "Mercury(II) chloride + Tin(II) chloride (calomel test)",
            "Clorură de mercur(II) + Clorură de staniu(II) (testul calomelului)",
            &[("HgCl2", "aq"), ("SnCl2", "aq")],
            &[("Hg2Cl2", "s"), ("SnCl4", "aq")],
            false,
            "Room temperature, dilute HCl",
            "Temperatura camerei, HCl diluat",
            "Silky white precipitate of calomel (Hg2Cl2) confirms Sn(II) or Hg(II).",
            "Precipitat alb mătăsos de calomel (Hg2Cl2) ce confirmă Sn(II) sau Hg(II).",
        ),
        (
            "Calomel + Excess tin(II) chloride (to metallic Hg)",
            "Calomel + Exces clorură de staniu(II) (la Hg metalic)",
            &[("Hg2Cl2", "s"), ("SnCl2", "aq")],
            &[("Hg", "l"), ("SnCl4", "aq")],
            false,
            "Room temperature, excess SnCl2",
            "Temperatura camerei, exces SnCl2",
            "White Hg2Cl2 darkens sharply to finely divided gray-black liquid mercury.",
            "Hg2Cl2 alb se înnegrește brusc la mercur metalic lichid gri-negru fin divizat.",
        ),
        (
            "Copper(II) chloride + Copper (comproportionation)",
            "Clorură de cupru(II) + Cupru (comproporționare)",
            &[("CuCl2", "aq"), ("Cu", "s")],
            &[("CuCl", "s")],
            false,
            "Reflux in HCl, then pour into water",
            "Reflux în HCl, apoi turnare în apă",
            "Green Cu(II) reduces to dark chloro-Cu(I) which precipitates snow-white CuCl.",
            "Cu(II) verde se reduce la complex Cu(I) care precipită CuCl alb ca zăpada la diluare.",
        ),
        (
            "Vanadium(V) oxide + Conc. hydrochloric acid",
            "Oxid de vanadiu(V) + Acid clorhidric conc.",
            &[("V2O5", "s"), ("HCl", "aq")],
            &[("VOCl2", "aq"), ("Cl2", "g"), ("H2O", "l")],
            false,
            "Warm conc. HCl, fume hood",
            "HCl conc. cald, nișă",
            "Orange V2O5 dissolves into vivid sky-blue vanadyl(IV) solution evolving Cl2.",
            "V2O5 portocaliu se dizolvă într-o soluție albastru-cer de vanadil(IV) degajând Cl2.",
        ),
        (
            "Potassium superoxide + Water (O2 release)",
            "Superoxid de potasiu + Apă (degajare O2)",
            &[("KO2", "s"), ("H2O", "l")],
            &[("KOH", "aq"), ("O2", "g")],
            false,
            "Room temperature, vigorous",
            "Temperatura camerei, viguroasă",
            "Yellow KO2 effervesces furiously releasing breathable O2 and caustic KOH.",
            "KO2 galben face efervescență violentă eliberând O2 respirabil și KOH caustic.",
        ),
        (
            "Lithium peroxide + Carbon dioxide (spacecraft O2 regenerator)",
            "Peroxid de litiu + Dioxid de carbon (regenerator O2 spațial)",
            &[("Li2O2", "s"), ("CO2", "g")],
            &[("Li2CO3", "s"), ("O2", "g")],
            false,
            "Room temp, trace humidity",
            "Temp. camerei, urme umiditate",
            "Lightweight CO2 scrubber releasing oxygen gas for closed life-support systems.",
            "Absorbant ușor de CO2 cu eliberare de oxigen pentru sisteme de susținere a vieții.",
        ),
        (
            "Potassium peroxide + Carbon dioxide",
            "Peroxid de potasiu + Dioxid de carbon",
            &[("K2O2", "s"), ("CO2", "g")],
            &[("K2CO3", "s"), ("O2", "g")],
            false,
            "Room temp, trace moisture",
            "Temp. camerei, urme umiditate",
            "Absorbs carbon dioxide while evolving clean oxygen gas.",
            "Absoarbe dioxidul de carbon eliberând oxigen gazos curat.",
        ),
        (
            "Sodium peroxide + Chromium(III) oxide (alkaline fusion)",
            "Peroxid de sodiu + Oxid de crom(III) (topire alcalină)",
            &[("Na2O2", "s"), ("Cr2O3", "s")],
            &[("Na2CrO4", "s"), ("Na2O", "s")],
            false,
            "400-500 C, nickel crucible",
            "400-500 C, creuzet de nichel",
            "Refractory dark-green Cr2O3 oxidizes into water-soluble bright yellow chromate.",
            "Cr2O3 verde închis refractar se oxidează la cromat galben intens solubil în apă.",
        ),
        (
            "Copper(I) sulfide + Copper(I) oxide (blister copper)",
            "Sulfură de cupru(I) + Oxid de cupru(I) (cupru brut)",
            &[("Cu2S", "l"), ("Cu2O", "l")],
            &[("Cu", "l"), ("SO2", "g")],
            false,
            "1150-1250 C, Peirce-Smith converter",
            "1150-1250 C, convertizor Peirce-Smith",
            "Self-reduction yields molten blister copper and vigorous SO2 exhaust.",
            "Autoreducerea produce cupru brut topit și degajare intensă de SO2.",
        ),
        (
            "Lead(II) sulfide + Lead(II) oxide (lead smelting)",
            "Sulfură de plumb(II) + Oxid de plumb(II) (metalurgia plumbului)",
            &[("PbS", "s"), ("PbO", "s")],
            &[("Pb", "l"), ("SO2", "g")],
            false,
            "800-950 C, furnace",
            "800-950 C, cuptor",
            "Roast-reduction yields pools of dense molten lead and SO2 gas.",
            "Prăjirea-reducere produce băi de plumb topit dens și SO2 gazos.",
        ),
        (
            "Lead(II) sulfide + Lead(II) sulfate",
            "Sulfură de plumb(II) + Sulfat de plumb(II)",
            &[("PbS", "s"), ("PbSO4", "s")],
            &[("Pb", "l"), ("SO2", "g")],
            false,
            "900-1000 C, furnace",
            "900-1000 C, cuptor",
            "Classic sinter-smelting comproportionation giving metallic lead and SO2.",
            "Comproporționare clasică de topire dând plumb metalic și SO2.",
        ),
        (
            "Cinnabar roasting (mercury extraction)",
            "Prăjirea cinabrului (extracția mercurului)",
            &[("HgS", "s"), ("O2", "g")],
            &[("Hg", "g"), ("SO2", "g")],
            false,
            "500-600 C, rotary retort, condenser",
            "500-600 C, retortă rotativă, condensator",
            "Red HgS roasts directly to mercury vapor (condensing silvery) and SO2.",
            "HgS roșu se prăjește direct în vapori de mercur (condens argintiu) și SO2.",
        ),
        (
            "Phosphate rock reduction (white phosphorus furnace)",
            "Reducerea fosforitei (cuptor de fosfor alb)",
            &[("Ca3(PO4)2", "s"), ("SiO2", "s"), ("C", "s")],
            &[("CaSiO3", "l"), ("P4", "g"), ("CO", "g")],
            false,
            "1400-1500 C, electric arc furnace",
            "1400-1500 C, cuptor cu arc electric",
            "Distills waxy white P4 vapor under water while slagging calcium silicate.",
            "Distilă vapori de P4 alb ceros sub apă, formând zgură de silicat de calciu.",
        ),
    ];
    for &(en, ro, r, p, rev, cond, ro_cond, obs, ro_obs) in diverse_redox {
        b.push_static(Redox, en, ro, r, p, rev, cond, ro_cond, obs, ro_obs);
    }

    // 2G. CO, H2, C, Al & Mg Metal-Oxide & Halide Reductions
    let co_reductions: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("Fe2O3", "Fe3O4", "Hematite to magnetite by CO (blast furnace stage 1)", "Reducerea hematitei la magnetită cu CO (furnal, etapa 1)", "400-500 C, upper blast furnace", "Red hematite darkens to magnetic black Fe3O4 releasing CO2."),
        ("Fe3O4", "FeO", "Magnetite to wustite by CO (blast furnace stage 2)", "Reducerea magnetitei la wustită cu CO (furnal, etapa 2)", "600-750 C, mid blast furnace", "Black magnetite reduces to non-magnetic gray-black wustite."),
        ("FeO", "Fe", "Wustite to iron by CO (blast furnace stage 3)", "Reducerea wustitei la fier cu CO (furnal, etapa 3)", "800-1000 C, lower blast furnace", "Final reduction yields porous metallic sponge iron and CO2."),
        ("Fe3O4", "Fe", "Magnetite complete reduction by CO", "Reducerea completă a magnetitei cu CO", "700-1000 C, CO stream", "Black magnetite reduces completely to gray metallic iron."),
        ("CuO", "Cu", "Copper(II) oxide reduction by CO", "Reducerea oxidului de cupru(II) cu CO", "250-350 C, CO flow tube", "Black CuO glows and turns bright salmon-pink metallic copper."),
        ("Cu2O", "Cu", "Copper(I) oxide reduction by CO", "Reducerea oxidului de cupru(I) cu CO", "250-350 C, CO flow tube", "Brick-red Cu2O converts cleanly to shiny metallic copper and CO2."),
        ("PbO", "Pb", "Lead(II) oxide reduction by CO", "Reducerea oxidului de plumb(II) cu CO", "400-500 C, CO stream", "Yellow litharge reduces to shiny silvery droplets of molten lead."),
        ("Pb3O4", "Pb", "Red lead reduction by CO", "Reducerea miniului de plumb cu CO", "400-550 C, CO stream", "Orange-red Pb3O4 yields molten metallic lead and CO2."),
        ("PbO2", "Pb", "Lead(IV) oxide reduction by CO", "Reducerea oxidului de plumb(IV) cu CO", "350-450 C, CO stream", "Dark brown PbO2 reduces exothermically to metallic lead."),
        ("ZnO", "Zn", "Zinc oxide reduction by CO", "Reducerea oxidului de zinc cu CO", "950-1100 C, retort", "White ZnO reduces to zinc vapor which condenses to silvery metal."),
        ("NiO", "Ni", "Nickel(II) oxide reduction by CO", "Reducerea oxidului de nichel(II) cu CO", "400-600 C, CO stream", "Greenish-black NiO yields dark gray pyrophoric nickel powder."),
        ("CoO", "Co", "Cobalt(II) oxide reduction by CO", "Reducerea oxidului de cobalt(II) cu CO", "400-600 C, CO stream", "Olive-gray CoO reduces cleanly to ferromagnetic cobalt powder."),
        ("SnO2", "Sn", "Cassiterite (SnO2) reduction by CO", "Reducerea casiteritei (SnO2) cu CO", "700-900 C, furnace", "White SnO2 reduces to bright silvery molten tin and CO2."),
        ("MnO2", "MnO", "Manganese dioxide partial reduction by CO", "Reducerea parțială a dioxidului de mangan cu CO", "300-450 C, CO stream", "Black MnO2 reduces to green manganese(II) oxide releasing CO2."),
        ("WO3", "W", "Tungsten(VI) oxide reduction by CO", "Reducerea oxidului de wolfram(VI) cu CO", "800-1000 C, tube furnace", "Yellow WO3 reduces progressively through blue oxides to gray tungsten."),
        ("MoO3", "Mo", "Molybdenum(VI) oxide reduction by CO", "Reducerea oxidului de molibden(VI) cu CO", "700-950 C, tube furnace", "Pale yellow MoO3 converts to gray metallic molybdenum powder."),
        ("Bi2O3", "Bi", "Bismuth(III) oxide reduction by CO", "Reducerea oxidului de bismut(III) cu CO", "400-550 C, CO stream", "Yellow Bi2O3 melts into bright iridescent molten bismuth."),
        ("Sb2O3", "Sb", "Antimony(III) oxide reduction by CO", "Reducerea oxidului de stibiu(III) cu CO", "500-650 C, CO stream", "White Sb2O3 reduces to brittle silvery-white antimony metal."),
        ("CdO", "Cd", "Cadmium oxide reduction by CO", "Reducerea oxidului de cadmiu cu CO", "500-700 C, fume hood", "Brown CdO reduces to silvery cadmium vapor/metal and CO2."),
        ("Ag2O", "Ag", "Silver(I) oxide reduction by CO", "Reducerea oxidului de argint(I) cu CO", "100-150 C, mild CO stream", "Brown Ag2O reduces effortlessly even at mild temperatures to silver."),
        ("HgO", "Hg", "Mercury(II) oxide reduction by CO", "Reducerea oxidului de mercur(II) cu CO", "150-250 C, fume hood", "Red HgO yields silvery mercury droplets and CO2."),
        ("V2O5", "V2O3", "Vanadium(V) oxide reduction to V2O3 by CO", "Reducerea oxidului de vanadiu(V) la V2O3 cu CO", "600-700 C, CO stream", "Orange V2O5 reduces to black vanadium(III) oxide."),
    ];
    for &(ox, red, en, ro, cond, obs) in co_reductions {
        let mut ro_cond = cond
            .replace("upper blast furnace", "zona superioară furnal")
            .replace("mid blast furnace", "zona medie furnal")
            .replace("lower blast furnace", "zona inferioară furnal")
            .replace("mild CO stream", "flux blând CO")
            .replace("CO stream", "flux CO")
            .replace("CO flow tube", "tub cu flux CO")
            .replace("tube furnace", "cuptor tubular")
            .replace("furnace", "cuptor")
            .replace("retort", "retortă")
            .replace("fume hood", "nișă");
        if !ro_cond.contains("nișă") {
            ro_cond.push_str(", nișă");
        }
        let ro_obs = format!(
            "Oxidul {ox} se reduce cu monoxid de carbon la {red}, cu degajare de CO2 gazos."
        );
        b.push_static(
            Redox,
            en,
            ro,
            &[(ox, "s"), ("CO", "g")],
            &[(red, "s"), ("CO2", "g")],
            false,
            cond,
            &ro_cond,
            obs,
            &ro_obs,
        );
    }

    let h2_reductions: &[(&str, &str, &str, &str, &str)] = &[
        ("Fe2O3", "Fe", "Hematite reduction by hydrogen (green steel)", "Reducerea hematitei cu hidrogen (oțel verde)", "600-850 C, H2 flow"),
        ("FeO", "Fe", "Iron(II) oxide reduction by hydrogen", "Reducerea oxidului de fier(II) cu hidrogen", "500-700 C, H2 flow"),
        ("Cu2O", "Cu", "Copper(I) oxide reduction by hydrogen", "Reducerea oxidului de cupru(I) cu hidrogen", "200-300 C, H2 flow"),
        ("PbO", "Pb", "Lead(II) oxide reduction by hydrogen", "Reducerea oxidului de plumb(II) cu hidrogen", "350-450 C, H2 flow"),
        ("NiO", "Ni", "Nickel(II) oxide reduction by hydrogen", "Reducerea oxidului de nichel(II) cu hidrogen", "300-450 C, H2 flow"),
        ("CoO", "Co", "Cobalt(II) oxide reduction by hydrogen", "Reducerea oxidului de cobalt(II) cu hidrogen", "350-500 C, H2 flow"),
        ("SnO2", "Sn", "Tin(IV) oxide reduction by hydrogen", "Reducerea oxidului de staniu(IV) cu hidrogen", "600-750 C, H2 flow"),
        ("WO3", "W", "Tungsten(VI) oxide reduction by H2 (filament tungsten)", "Reducerea WO3 cu hidrogen (wolfram pentru filamente)", "750-900 C, dry H2"),
        ("MoO3", "Mo", "Molybdenum(VI) oxide reduction by hydrogen", "Reducerea oxidului de molibden(VI) cu hidrogen", "600-1000 C, dry H2"),
        ("Bi2O3", "Bi", "Bismuth(III) oxide reduction by hydrogen", "Reducerea oxidului de bismut(III) cu hidrogen", "300-450 C, H2 flow"),
        ("Sb2O3", "Sb", "Antimony(III) oxide reduction by hydrogen", "Reducerea oxidului de stibiu(III) cu hidrogen", "450-550 C, H2 flow"),
        ("GeO2", "Ge", "Germanium(IV) oxide reduction by H2 (semiconductor Ge)", "Reducerea GeO2 cu hidrogen (germaniu semiconductor)", "600-650 C, ultrapure H2"),
        ("Re2O7", "Re", "Rhenium(VII) oxide reduction by hydrogen", "Reducerea oxidului de reniu(VII) cu hidrogen", "500-700 C, H2 flow"),
        ("Ag2O", "Ag", "Silver(I) oxide reduction by hydrogen", "Reducerea oxidului de argint(I) cu hidrogen", "100-150 C, H2 flow"),
        ("In2O3", "In", "Indium(III) oxide reduction by hydrogen", "Reducerea oxidului de indiu(III) cu hidrogen", "400-550 C, H2 flow"),
        ("MnO2", "MnO", "Manganese dioxide reduction to MnO by hydrogen", "Reducerea dioxidului de mangan la MnO cu hidrogen", "300-400 C, H2 flow"),
    ];
    for &(ox, red, en, ro, cond) in h2_reductions {
        let ro_cond = cond
            .replace("H2 flow", "flux H2")
            .replace("dry H2", "H2 uscat")
            .replace("ultrapure H2", "H2 ultrapur");
        b.push_static(
            Redox,
            en,
            ro,
            &[(ox, "s"), ("H2", "g")],
            &[(red, "s"), ("H2O", "g")],
            false,
            cond,
            &ro_cond,
            &format!("Heated {ox} reduces cleanly in H2 stream to {red}; steam condenses on cool outlet."),
            &format!("{ox} încălzit se reduce curat în flux de H2 la {red}; vaporii de apă condensează la ieșire."),
        );
    }

    // Aluminothermic, magnesiothermic, sodiothermic & carbothermic reductions
    let metallothermic: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        (
            "Chromium thermite (Goldschmidt process)",
            "Termit cu crom (procedeul Goldschmidt)",
            &[("Al", "s"), ("Cr2O3", "s")],
            &[("Cr", "s"), ("Al2O3", "s")],
            "Mg/BaO2 ignition (~1400 C)",
            "Inițiere Mg/BaO2 (~1400 C)",
            "Dazzling white reaction yielding carbon-free metallic chromium ingot.",
            "Reacție albă orbitoare ce produce lingou de crom metalic fără carbon.",
        ),
        (
            "Manganese dioxide thermite",
            "Termit cu dioxid de mangan",
            &[("Al", "s"), ("MnO2", "s")],
            &[("Mn", "s"), ("Al2O3", "s")],
            "Mg ribbon fuse (violent!)",
            "Fitil de magneziu (violentă!)",
            "Extremely vigorous incandescent reaction yielding molten manganese.",
            "Reacție incandescentă extrem de viguroasă ce produce mangan topit.",
        ),
        (
            "Copper(II) oxide thermite",
            "Termit cu oxid de cupru(II)",
            &[("Al", "s"), ("CuO", "s")],
            &[("Cu", "s"), ("Al2O3", "s")],
            "Ignition (explosively rapid!)",
            "Aprindere (extrem de rapidă!)",
            "Blinding flash producing molten glowing copper droplets and alumina.",
            "Flash orbitor ce produce picături incandescente de cupru topit și alumină.",
        ),
        (
            "Magnetite thermite (Fe3O4 + Al)",
            "Termit cu magnetită (Fe3O4 + Al)",
            &[("Al", "s"), ("Fe3O4", "s")],
            &[("Fe", "s"), ("Al2O3", "s")],
            "Mg fuse (~1600 C)",
            "Fitil de Mg (~1600 C)",
            "Classic black-powder rail-welding thermite yielding white-hot molten iron.",
            "Termit clasic cu magnetită pentru sudura șinelor, producând fier topit.",
        ),
        (
            "Vanadium(V) oxide aluminothermic reduction",
            "Reducere aluminotermică a oxidului de vanadiu(V)",
            &[("Al", "s"), ("V2O5", "s")],
            &[("V", "s"), ("Al2O3", "s")],
            "Electric/Mg ignition, Ar atmosphere",
            "Inițiere electrică/Mg, atmosferă de Ar",
            "Exothermic flash yielding ductile metallic vanadium.",
            "Reacție exotermă rapidă ce produce vanadiu metalic.",
        ),
        (
            "Tungsten(VI) oxide aluminothermic reduction",
            "Reducere aluminotermică a oxidului de wolfram(VI)",
            &[("Al", "s"), ("WO3", "s")],
            &[("W", "s"), ("Al2O3", "s")],
            "High-temp ignition",
            "Inițiere la temperatură înaltă",
            "Intense white-hot glow reducing yellow WO3 to tungsten metal.",
            "Incandescență albă intensă reducând WO3 galben la wolfram metalic.",
        ),
        (
            "Molybdenum(VI) oxide aluminothermic reduction",
            "Reducere aluminotermică a oxidului de molibden(VI)",
            &[("Al", "s"), ("MoO3", "s")],
            &[("Mo", "s"), ("Al2O3", "s")],
            "Mg fuse ignition",
            "Inițiere cu fitil Mg",
            "Brisk exothermic aluminothermic flash giving gray molybdenum.",
            "Flash aluminotermic exoterm rapid ce dă molibden cenușiu.",
        ),
        (
            "Silica reduction by magnesium (amorphous silicon)",
            "Reducerea silicei cu magneziu (siliciu amorf)",
            &[("Mg", "s"), ("SiO2", "s")],
            &[("Si", "s"), ("MgO", "s")],
            "~650 C, Bunsen flame",
            "~650 C, flacără Bunsen",
            "Exothermic red glow converts sand into dark brown silicon and white MgO.",
            "Incandescență roșie exotermă ce transformă nisipul în siliciu brun și MgO alb.",
        ),
        (
            "Boric oxide reduction by magnesium (Moissan boron)",
            "Reducerea oxidului boric cu magneziu (bor Moissan)",
            &[("Mg", "s"), ("B2O3", "s")],
            &[("B", "s"), ("MgO", "s")],
            "~800 C, crucible",
            "~800 C, creuzet",
            "Intense glow produces amorphous brown elemental boron.",
            "Incandescența intensă produce bor elementar amorf brun.",
        ),
        (
            "Magnesium burning in carbon dioxide (dry ice)",
            "Arderea magneziului în dioxid de carbon (gheață carbonică)",
            &[("Mg", "s"), ("CO2", "g")],
            &[("C", "s"), ("MgO", "s")],
            "Ignited Mg inside CO2/dry ice",
            "Mg aprins în CO2/gheață carbonică",
            "Dazzling white light inside dry ice leaves white MgO mixed with black carbon soot.",
            "Lumină albă orbitoare în gheața carbonică, lăsând MgO alb și funingine neagră de carbon.",
        ),
        (
            "Zirconium Kroll process (ZrCl4 + Mg)",
            "Procedeul Kroll pentru zirconiu (ZrCl4 + Mg)",
            &[("ZrCl4", "g"), ("Mg", "l")],
            &[("Zr", "s"), ("MgCl2", "l")],
            "800-850 C, inert Ar atmosphere",
            "800-850 C, atmosferă inertă de Ar",
            "Produces nuclear-grade metallic zirconium sponge.",
            "Produce burete metalic de zirconiu de puritate nucleară.",
        ),
        (
            "Hunter process (titanium via Na reduction)",
            "Procedeul Hunter (titan prin reducere cu Na)",
            &[("TiCl4", "g"), ("Na", "l")],
            &[("Ti", "s"), ("NaCl", "l")],
            "700-800 C, inert Ar",
            "700-800 C, Ar inert",
            "Exothermic sodium reduction yielding high-purity titanium sponge.",
            "Reducere exotermă cu sodiu ce produce burete de titan de puritate ridicată.",
        ),
        (
            "Ames process (uranium tetrafluoride + Mg)",
            "Procedeul Ames (tetrafluorură de uraniu + Mg)",
            &[("UF4", "s"), ("Mg", "s")],
            &[("U", "s"), ("MgF2", "s")],
            "~600 C sealed bomb",
            "~600 C, bombă etanșă",
            "Metallothermic reduction separating dense metallic uranium regulus.",
            "Reducere metalotermică ce separă un regul dens de uraniu metalic.",
        ),
        (
            "Cassiterite smelting with carbon (tin production)",
            "Reducerea casiteritei cu carbon (metalurgia staniului)",
            &[("SnO2", "s"), ("C", "s")],
            &[("Sn", "l"), ("CO", "g")],
            "1100-1300 C, reverberatory furnace",
            "1100-1300 C, cuptor cu reverberație",
            "Classic carbothermic smelting yielding shiny pools of molten tin.",
            "Topire carbotermică clasică producând băi lucioase de staniu topit.",
        ),
        (
            "Lead(II) oxide carbothermic reduction",
            "Reducerea carbotermică a oxidului de plumb(II)",
            &[("PbO", "s"), ("C", "s")],
            &[("Pb", "l"), ("CO2", "g")],
            "600-800 C, crucible",
            "600-800 C, creuzet",
            "Yellow litharge and charcoal glow yielding dense silver beads of lead.",
            "Litarga galbenă și cărbunele produc granule dense argintii de plumb.",
        ),
        (
            "Barite reduction with carbon (black ash)",
            "Reducerea baritinei cu carbon (cenușă neagră)",
            &[("BaSO4", "s"), ("C", "s")],
            &[("BaS", "s"), ("CO", "g")],
            "1000-1200 C, rotary kiln",
            "1000-1200 C, cuptor rotativ",
            "Converts inert BaSO4 into water-reactive soluble barium sulfide.",
            "Convertește BaSO4 inert în sulfură de bariu reactivă cu apa.",
        ),
        (
            "Sodium sulfate reduction with carbon (Leblanc step 2)",
            "Reducerea sulfatului de sodiu cu carbon (Leblanc, etapa 2)",
            &[("Na2SO4", "s"), ("C", "s")],
            &[("Na2S", "s"), ("CO", "g")],
            "900-1000 C, furnace",
            "900-1000 C, cuptor",
            "High-temperature coke reduction producing crude sodium sulfide.",
            "Reducere cu cocs la temperatură înaltă producând sulfură de sodiu brută.",
        ),
        (
            "Nickel(II) oxide carbothermic reduction",
            "Reducerea carbotermică a oxidului de nichel(II)",
            &[("NiO", "s"), ("C", "s")],
            &[("Ni", "s"), ("CO", "g")],
            "1000-1200 C, furnace",
            "1000-1200 C, cuptor",
            "Green NiO reduces to metallic nickel while evolving CO gas.",
            "NiO verde se reduce la nichel metalic cu degajare de CO gazos.",
        ),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in metallothermic {
        b.push_static(Redox, en, ro, r, p, false, cond, ro_cond, obs, ro_obs);
    }
}

// ============================================================================
// 3. HYDROLYSIS
// ============================================================================

fn gen_hydrolysis(b: &mut Builder) {
    // 3A. Covalent halides, oxyhalides & interhalogens
    let halides: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], bool, &str, &str, &str, &str)] = &[
        (
            "Phosphorus tribromide hydrolysis",
            "Hidroliza tribromurii de fosfor",
            &[("PBr3", "l"), ("H2O", "l")],
            &[("H3PO3", "aq"), ("HBr", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Reacts violently with hissing and dense white acidic HBr fumes.",
            "Reacționează violent cu sfârâit și nori denși albi acizi de HBr.",
        ),
        (
            "Phosphorus triiodide hydrolysis",
            "Hidroliza triiodurii de fosfor",
            &[("PI3", "s"), ("H2O", "l")],
            &[("H3PO3", "aq"), ("HI", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Dark red PI3 hydrolyzes briskly forming clear phosphorous and hydroiodic acids.",
            "PI3 roșu închis hidrolizează rapid formând acizii fosforos și iodhidric.",
        ),
        (
            "Phosphorus trifluoride hydrolysis",
            "Hidroliza trifluorurii de fosfor",
            &[("PF3", "g"), ("H2O", "l")],
            &[("H3PO3", "aq"), ("HF", "aq")],
            false,
            "Warm water, PTFE vessel, hood",
            "Apă caldă, vas PTFE, nișă",
            "Hydrolyzes more slowly than PCl3 yielding phosphorous and hydrofluoric acids.",
            "Hidrolizează mai lent decât PCl3 dând acizii fosforos și fluorhidric.",
        ),
        (
            "Phosphorus pentabromide hydrolysis",
            "Hidroliza pentabromurii de fosfor",
            &[("PBr5", "s"), ("H2O", "l")],
            &[("H3PO4", "aq"), ("HBr", "g")],
            false,
            "Room temperature, excess water, hood",
            "Temperatura camerei, exces de apă, nișă",
            "Yellow PBr5 reacts violently emitting heavy steamy HBr mist.",
            "PBr5 galben reacționează violent degajând ceață densă acidă de HBr.",
        ),
        (
            "Phosphorus pentafluoride hydrolysis",
            "Hidroliza pentafluorurii de fosfor",
            &[("PF5", "g"), ("H2O", "l")],
            &[("H3PO4", "aq"), ("HF", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Fumes immediately in moist air generating phosphoric and corrosive HF acids.",
            "Fumegă imediat în aer umed generând acid fosforic și HF coroziv.",
        ),
        (
            "Phosphorus pentachloride partial hydrolysis (to POCl3)",
            "Hidroliza parțială a pentaclorurii de fosfor (la POCl3)",
            &[("PCl5", "s"), ("H2O", "l")],
            &[("POCl3", "l"), ("HCl", "g")],
            false,
            "Limited moisture (1:1), fume hood",
            "Umiditate limitată (1:1), nișă",
            "Solid PCl5 liquefies into fuming phosphoryl chloride with HCl evolution.",
            "PCl5 solid se lichefiază în oxiclorură de fosfor fumegantă cu degajare de HCl.",
        ),
        (
            "Phosphoryl chloride (POCl3) hydrolysis",
            "Hidroliza oxiclorurii de fosfor (POCl3)",
            &[("POCl3", "l"), ("H2O", "l")],
            &[("H3PO4", "aq"), ("HCl", "g")],
            false,
            "Room temperature, fume hood (violent)",
            "Temperatura camerei, nișă (violentă)",
            "Dense fuming liquid reacts exothermically producing H3PO4 and choking HCl mist.",
            "Lichidul dens fumegant reacționează exoterm dând H3PO4 și ceață sufocantă de HCl.",
        ),
        (
            "Phosphoryl bromide (POBr3) hydrolysis",
            "Hidroliza oxibromurii de fosfor (POBr3)",
            &[("POBr3", "s"), ("H2O", "l")],
            &[("H3PO4", "aq"), ("HBr", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Hydrolyzes vigorously evolving heat and acidic HBr fumes.",
            "Hidrolizează viguros cu degajare de căldură și vapori acizi de HBr.",
        ),
        (
            "Thionyl bromide (SOBr2) hydrolysis",
            "Hidroliza bromurii de tionil (SOBr2)",
            &[("SOBr2", "l"), ("H2O", "l")],
            &[("SO2", "g"), ("HBr", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Orange liquid hydrolyzes violently releasing choking SO2 and HBr fumes.",
            "Lichidul portocaliu hidrolizează violent degajând SO2 sufocant și vapori de HBr.",
        ),
        (
            "Thionyl fluoride (SOF2) hydrolysis",
            "Hidroliza fluorurii de tionil (SOF2)",
            &[("SOF2", "g"), ("H2O", "l")],
            &[("SO2", "g"), ("HF", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Colorless gas hydrolyzes steadily into SO2 and corrosive HF.",
            "Gazul incolor hidrolizează constant în SO2 și HF coroziv.",
        ),
        (
            "Sulfuryl chloride (SO2Cl2) hydrolysis",
            "Hidroliza clorurii de sulfuril (SO2Cl2)",
            &[("SO2Cl2", "l"), ("H2O", "l")],
            &[("H2SO4", "aq"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Fuming liquid reacts strongly yielding hot sulfuric acid and HCl gas.",
            "Lichidul fumegant reacționează energic dând acid sulfuric fierbinte și HCl gazos.",
        ),
        (
            "Sulfuryl fluoride (SO2F2) hydrolysis",
            "Hidroliza fluorurii de sulfuril (SO2F2)",
            &[("SO2F2", "g"), ("H2O", "l")],
            &[("H2SO4", "aq"), ("HF", "aq")],
            false,
            "Hot water / slow at 25 C",
            "Apă fierbinte / lentă la 25 C",
            "Kinetically inert at room temp; hydrolyzes on heating to H2SO4 and HF.",
            "Inert cinetic la temperatura camerei; hidrolizează la cald în H2SO4 și HF.",
        ),
        (
            "Sulfur tetrafluoride (SF4) complete hydrolysis",
            "Hidroliza completă a tetrafluorurii de sulf (SF4)",
            &[("SF4", "g"), ("H2O", "l")],
            &[("SO2", "g"), ("HF", "aq")],
            false,
            "Room temperature, violent, specialist hood",
            "Temperatura camerei, violentă, nișă specială",
            "Instant violent moisture hydrolysis generating toxic SO2 and corrosive HF.",
            "Hidroliză instantanee violentă cu umiditatea generând SO2 toxic și HF coroziv.",
        ),
        (
            "Sulfur tetrafluoride partial hydrolysis (to SOF2)",
            "Hidroliza parțială a tetrafluorurii de sulf (la SOF2)",
            &[("SF4", "g"), ("H2O", "l")],
            &[("SOF2", "g"), ("HF", "g")],
            false,
            "Controlled 1:1 moisture, specialist hood",
            "Umiditate controlată 1:1, nișă specială",
            "First hydrolysis step forming thionyl fluoride and HF.",
            "Prima treaptă de hidroliză formând fluorură de tionil și HF.",
        ),
        (
            "Disulfur dichloride (S2Cl2) hydrolysis",
            "Hidroliza diclorurii de disulf (S2Cl2)",
            &[("S2Cl2", "l"), ("H2O", "l")],
            &[("S", "s"), ("SO2", "g"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Amber liquid fumes heavily depositing yellow sulfur while emitting SO2 and HCl.",
            "Lichidul chihlimbar fumegă intens depunând sulf galben și degajând SO2 și HCl.",
        ),
        (
            "Sulfur dichloride (SCl2) hydrolysis",
            "Hidroliza diclorurii de sulf (SCl2)",
            &[("SCl2", "l"), ("H2O", "l")],
            &[("S", "s"), ("SO2", "g"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Cherry-red SCl2 reacts violently throwing sulfur turbidity and acidic gases.",
            "SCl2 roșu-cireșiu reacționează violent cu tulbureală de sulf și gaze acide.",
        ),
        (
            "Chlorosulfonic acid (HSO3Cl) hydrolysis",
            "Hidroliza acidului clorosulfonic (HSO3Cl)",
            &[("HSO3Cl", "l"), ("H2O", "l")],
            &[("H2SO4", "aq"), ("HCl", "g")],
            false,
            "Room temp, violent (add dropwise to ice)",
            "Temp. camerei, violentă (picurat pe gheață)",
            "Explosively exothermic hydrolysis emitting thick white HCl smoke.",
            "Hidroliză exotermă violentă cu degajare de fum alb dens de HCl.",
        ),
        (
            "Fluorosulfonic acid (HSO3F) hydrolysis",
            "Hidroliza acidului fluorosulfonic (HSO3F)",
            &[("HSO3F", "l"), ("H2O", "l")],
            &[("H2SO4", "aq"), ("HF", "aq")],
            false,
            "Room temp, PTFE vessel, hood",
            "Temp. camerei, vas PTFE, nișă",
            "Superacid hydrolyzes strongly into sulfuric and hydrofluoric acids.",
            "Superacidul hidrolizează energic în acizii sulfuric și fluorhidric.",
        ),
        (
            "Selenium tetrachloride hydrolysis",
            "Hidroliza tetraclorurii de seleniu",
            &[("SeCl4", "s"), ("H2O", "l")],
            &[("H2SeO3", "aq"), ("HCl", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Pale yellow SeCl4 dissolves rapidly forming selenious and hydrochloric acids.",
            "SeCl4 galben pal se dizolvă rapid formând acizii selenios și clorhidric.",
        ),
        (
            "Tellurium tetrachloride hydrolysis",
            "Hidroliza tetraclorurii de telur",
            &[("TeCl4", "s"), ("H2O", "l")],
            &[("TeO2", "s"), ("HCl", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "White TeCl4 hydrolyzes precipitating white TeO2 in acidic HCl.",
            "TeCl4 alb hidrolizează precipitând TeO2 alb în mediu acid de HCl.",
        ),
        (
            "Tellurium hexafluoride hydrolysis",
            "Hidroliza hexafluorurii de telur",
            &[("TeF6", "g"), ("H2O", "l")],
            &[("H6TeO6", "aq"), ("HF", "aq")],
            false,
            "Room temperature, slow (unlike SF6)",
            "Temperatura camerei, lentă (spre deosebire de SF6)",
            "Larger Te center permits water attack, forming orthotelluric acid.",
            "Atomul mai mare de Te permite atacul apei, formând acid ortoteluric.",
        ),
        (
            "Silicon tetrachloride hydrolysis (to orthosilicic acid)",
            "Hidroliza tetraclorurii de siliciu (la acid ortosilicic)",
            &[("SiCl4", "l"), ("H2O", "l")],
            &[("H4SiO4", "s"), ("HCl", "g")],
            false,
            "Cold water, fume hood",
            "Apă rece, nișă",
            "Fumes intensely forming gelatinous white silicic acid and HCl.",
            "Fumegă intens formând acid silicic alb gelatinos și HCl.",
        ),
        (
            "Silicon tetrabromide hydrolysis",
            "Hidroliza tetrabromurii de siliciu",
            &[("SiBr4", "l"), ("H2O", "l")],
            &[("SiO2", "s"), ("HBr", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Colorless fuming liquid forms dense white silica aerosol and HBr fumes.",
            "Lichidul incolor fumegant formează aerosol dens alb de silice și vapori de HBr.",
        ),
        (
            "Silicon tetraiodide hydrolysis",
            "Hidroliza tetraiodurii de siliciu",
            &[("SiI4", "s"), ("H2O", "l")],
            &[("SiO2", "s"), ("HI", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Hydrolyzes rapidly depositing white hydrated silica and aqueous HI.",
            "Hidrolizează rapid depunând silice albă și soluție apoasă de HI.",
        ),
        (
            "Silicon tetrafluoride hydrolysis (to H2SiF6)",
            "Hidroliza tetrafluorurii de siliciu (la H2SiF6)",
            &[("SiF4", "g"), ("H2O", "l")],
            &[("SiO2", "s"), ("H2SiF6", "aq")],
            false,
            "Room temperature, aqueous, hood",
            "Temperatura camerei, apos, nișă",
            "Classic textbook reaction: deposits gelatinous silica in fluorosilicic acid.",
            "Reacție clasică: depune silice gelatinoasă în soluție de acid hexafluorosilicic.",
        ),
        (
            "Trichlorosilane (SiHCl3) hydrolysis",
            "Hidroliza triclorosilanului (SiHCl3)",
            &[("SiHCl3", "l"), ("H2O", "l")],
            &[("H2SiO3", "s"), ("HCl", "g"), ("H2", "g")],
            false,
            "Room temperature, fume hood (flammable)",
            "Temperatura camerei, nișă (inflamabil)",
            "Hydrolyzes vigorously releasing HCl fumes, flammable H2, and white silica gel.",
            "Hidrolizează viguros eliberând vapori de HCl, H2 inflamabil și gel alb de silice.",
        ),
        (
            "Germanium tetrachloride hydrolysis",
            "Hidroliza tetraclorurii de germaniu",
            &[("GeCl4", "l"), ("H2O", "l")],
            &[("GeO2", "s"), ("HCl", "aq")],
            true,
            "Room temperature, reversible in conc. HCl",
            "Temperatura camerei, reversibilă în HCl conc.",
            "Deposits white GeO2 powder (key purification step for optical fiber GeO2).",
            "Depune pulbere albă de GeO2 (etapă cheie de purificare pentru fibre optice).",
        ),
        (
            "Tin(IV) chloride hydrolysis (to SnO2)",
            "Hidroliza clorurii de staniu(IV) (la SnO2)",
            &[("SnCl4", "l"), ("H2O", "l")],
            &[("SnO2", "s"), ("HCl", "g")],
            false,
            "Moist air or excess water, hood",
            "Aer umed sau exces de apă, nișă",
            "Fumes intensely in air forming dense white tin(IV) oxide smoke.",
            "Fumegă intens în aer formând fum alb dens de oxid de staniu(IV).",
        ),
        (
            "Tin(IV) chloride hydrolysis (to Sn(OH)4)",
            "Hidroliza clorurii de staniu(IV) (la Sn(OH)4)",
            &[("SnCl4", "l"), ("H2O", "l")],
            &[("Sn(OH)4", "s"), ("HCl", "aq")],
            false,
            "Dilute aqueous solution",
            "Soluție apoasă diluată",
            "Forms voluminous white gelatinous stannic hydroxide in acidic water.",
            "Formează hidroxid stanic alb gelatinos voluminos în apă acidă.",
        ),
        (
            "Tin(II) chloride partial hydrolysis (basic chloride)",
            "Hidroliza parțială a clorurii de staniu(II)",
            &[("SnCl2", "aq"), ("H2O", "l")],
            &[("Sn(OH)Cl", "s"), ("HCl", "aq")],
            true,
            "Neutral water (prevented by adding HCl)",
            "Apă neutră (prevenită prin adaos de HCl)",
            "Clear SnCl2 solution turns milky white with basic tin(II) chloride.",
            "Soluția limpede de SnCl2 devine alb-lăptoasă prin formarea clorurii bazice.",
        ),
        (
            "Titanium tetrabromide hydrolysis",
            "Hidroliza tetrabromurii de titan",
            &[("TiBr4", "s"), ("H2O", "l")],
            &[("TiO2", "s"), ("HBr", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Amber crystals react violently producing opaque white TiO2 and HBr fumes.",
            "Cristalele chihlimbarii reacționează violent dând TiO2 alb opac și vapori de HBr.",
        ),
        (
            "Zirconium tetrachloride partial hydrolysis (to ZrOCl2)",
            "Hidroliza parțială a tetraclorurii de zirconiu (la ZrOCl2)",
            &[("ZrCl4", "s"), ("H2O", "l")],
            &[("ZrOCl2", "aq"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Fumes strongly dissolving into clear zirconyl chloride solution.",
            "Fumegă intens dizolvându-se într-o soluție limpede de clorură de zirconil.",
        ),
        (
            "Zirconium tetrachloride complete hydrolysis",
            "Hidroliza completă a tetraclorurii de zirconiu",
            &[("ZrCl4", "s"), ("H2O", "l")],
            &[("ZrO2", "s"), ("HCl", "g")],
            false,
            "Boiling water / steam, hood",
            "Apă la fierbere / abur, nișă",
            "Yields refractory white zirconia powder and acidic HCl vapor.",
            "Produce pulbere albă refractară de dioxid de zirconiu și vapori de HCl.",
        ),
        (
            "Hafnium tetrachloride hydrolysis (to HfOCl2)",
            "Hidroliza tetraclorurii de hafniu (la HfOCl2)",
            &[("HfCl4", "s"), ("H2O", "l")],
            &[("HfOCl2", "aq"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Hydrolyzes vigorously yielding hafnyl chloride and white HCl mist.",
            "Hidrolizează viguros dând clorură de hafnil și ceață albă de HCl.",
        ),
        (
            "Boron trichloride hydrolysis",
            "Hidroliza triclorurii de bor",
            &[("BCl3", "g"), ("H2O", "l")],
            &[("H3BO3", "aq"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Violent fuming hydrolysis yielding boric acid and dense HCl vapor.",
            "Hidroliză fumegantă violentă producând acid boric și vapori denși de HCl.",
        ),
        (
            "Boron tribromide hydrolysis",
            "Hidroliza tribromurii de bor",
            &[("BBr3", "l"), ("H2O", "l")],
            &[("H3BO3", "aq"), ("HBr", "g")],
            false,
            "Room temperature, violent, hood",
            "Temperatura camerei, violentă, nișă",
            "Reacts explosively with water producing white H3BO3 and choking HBr fumes.",
            "Reacționează violent cu apa dând H3BO3 alb și vapori sufocanți de HBr.",
        ),
        (
            "Boron triiodide hydrolysis",
            "Hidroliza triiodurii de bor",
            &[("BI3", "s"), ("H2O", "l")],
            &[("H3BO3", "aq"), ("HI", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Hydrolyzes fiercely with sharp hissing forming boric and hydroiodic acids.",
            "Hidrolizează violent cu sfârâit formând acizii boric și iodhidric.",
        ),
        (
            "Boron trifluoride hydrolysis (to HBF4)",
            "Hidroliza trifluorurii de bor (la HBF4)",
            &[("BF3", "g"), ("H2O", "l")],
            &[("H3BO3", "aq"), ("HBF4", "aq")],
            false,
            "Room temperature, aqueous, hood",
            "Temperatura camerei, apos, nișă",
            "Partial hydrolysis traps fluoride as strong fluoroboric acid HBF4.",
            "Hidroliza parțială captează fluorura ca acid tetrafluoroboric tare HBF4.",
        ),
        (
            "Anhydrous aluminum chloride hydrolysis",
            "Hidroliza clorurii de aluminiu anhidre",
            &[("AlCl3", "s"), ("H2O", "l")],
            &[("Al(OH)3", "s"), ("HCl", "g")],
            false,
            "Moist air / hot water, fume hood",
            "Aer umed / apă fierbinte, nișă",
            "Hisses violently releasing thick white acidic HCl fumes and Al(OH)3.",
            "Sfârâie violent degajând vapori albi denși de HCl și Al(OH)3.",
        ),
        (
            "Aluminum bromide hydrolysis",
            "Hidroliza bromurii de aluminiu",
            &[("AlBr3", "s"), ("H2O", "l")],
            &[("Al(OH)3", "s"), ("HBr", "g")],
            false,
            "Room temperature, violent, hood",
            "Temperatura camerei, violentă, nișă",
            "Vigorous exothermic reaction with thick HBr vapor and white floc.",
            "Reacție exotermă viguroasă cu vapori denși de HBr și flocoane albe.",
        ),
        (
            "Aluminum iodide hydrolysis",
            "Hidroliza iodurii de aluminiu",
            &[("AlI3", "s"), ("H2O", "l")],
            &[("Al(OH)3", "s"), ("HI", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Reacts violently with water releasing heat, HI acid, and Al(OH)3.",
            "Reacționează violent cu apa eliberând căldură, acid HI și Al(OH)3.",
        ),
        (
            "Gallium(III) chloride hydrolysis",
            "Hidroliza clorurii de galiu(III)",
            &[("GaCl3", "s"), ("H2O", "l")],
            &[("Ga(OH)3", "s"), ("HCl", "aq")],
            false,
            "Warm water, fume hood",
            "Apă caldă, nișă",
            "Deliquescent GaCl3 fumes strongly precipitating white gelatinous Ga(OH)3.",
            "GaCl3 delicvescent fumegă intens precipitând Ga(OH)3 alb gelatinos.",
        ),
        (
            "Nitrogen trichloride (NCl3) hydrolysis",
            "Hidroliza triclorurii de azot (NCl3)",
            &[("NCl3", "l"), ("H2O", "l")],
            &[("NH3", "aq"), ("HClO", "aq")],
            false,
            "Warm water (extremely explosive oil!)",
            "Apă caldă (ulei extrem de exploziv!)",
            "Reverse polarity N(-3)-Cl(+1) yields ammonia and hypochlorous acid (contrast PCl3!).",
            "Polaritatea inversă N(-3)-Cl(+1) produce amoniac și acid hipocloros (contrast cu PCl3!).",
        ),
        (
            "Arsenic trichloride hydrolysis",
            "Hidroliza triclorurii de arsen",
            &[("AsCl3", "l"), ("H2O", "l")],
            &[("H3AsO3", "aq"), ("HCl", "aq")],
            true,
            "Room temperature, toxic, fume hood",
            "Temperatura camerei, toxic, nișă",
            "Oily liquid fumes in moist air yielding arsenious acid and HCl.",
            "Lichidul uleios fumegă în aer umed producând acid arsenios și HCl.",
        ),
        (
            "Arsenic tribromide hydrolysis",
            "Hidroliza tribromurii de arsen",
            &[("AsBr3", "s"), ("H2O", "l")],
            &[("H3AsO3", "aq"), ("HBr", "aq")],
            true,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Hydrolyzes rapidly into clear acidic H3AsO3 and HBr.",
            "Hidrolizează rapid în soluție acidă limpede de H3AsO3 și HBr.",
        ),
        (
            "Antimony trichloride hydrolysis (antimony oxychloride)",
            "Hidroliza triclorurii de stibiu (oxiclorură de stibiu)",
            &[("SbCl3", "s"), ("H2O", "l")],
            &[("SbOCl", "s"), ("HCl", "aq")],
            true,
            "Room temperature, aqueous (reverses in excess HCl)",
            "Temperatura camerei, apos (reversibilă în exces HCl)",
            "Butter of antimony immediately yields dense milky-white SbOCl precipitate.",
            "Untul de antimoniu formează imediat un precipitat dens alb-lăptos de SbOCl.",
        ),
        (
            "Antimony pentachloride hydrolysis",
            "Hidroliza pentaclorurii de stibiu",
            &[("SbCl5", "l"), ("H2O", "l")],
            &[("Sb2O5", "s"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Fuming yellow liquid reacts violently throwing off white Sb2O5 and HCl mist.",
            "Lichidul galben fumegant reacționează violent formând Sb2O5 alb și ceață de HCl.",
        ),
        (
            "Bismuth trichloride hydrolysis (bismuth oxychloride)",
            "Hidroliza triclorurii de bismut (oxiclorură de bismut)",
            &[("BiCl3", "s"), ("H2O", "l")],
            &[("BiOCl", "s"), ("HCl", "aq")],
            true,
            "Room temperature (classic Le Chatelier demo)",
            "Temperatura camerei (demo clasic Le Chatelier)",
            "Instant pearlescent white BiOCl precipitate; clears on adding conc. HCl.",
            "Precipitat alb-sidefiu instantaneu de BiOCl; se limpezește la adaos de HCl conc.",
        ),
        (
            "Bismuth tribromide hydrolysis (BiOBr)",
            "Hidroliza tribromurii de bismut (BiOBr)",
            &[("BiBr3", "s"), ("H2O", "l")],
            &[("BiOBr", "s"), ("HBr", "aq")],
            true,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Yellow BiBr3 precipitates silky white bismuth oxybromide on dilution.",
            "BiBr3 galben precipită oxibromură de bismut albă mătăsoasă la diluare.",
        ),
        (
            "Bismuth(III) nitrate hydrolysis (bismuth subnitrate)",
            "Hidroliza azotatului de bismut(III) (subazotat de bismut)",
            &[("Bi(NO3)3", "s"), ("H2O", "l")],
            &[("BiONO3", "s"), ("HNO3", "aq")],
            true,
            "Neutral water dilution",
            "Diluare în apă neutră",
            "Forms dense white pearlescent BiONO3 suspension.",
            "Formează o suspensie albă sidefie densă de BiONO3.",
        ),
        (
            "Phosgene (COCl2) hydrolysis",
            "Hidroliza fosgenului (COCl2)",
            &[("COCl2", "g"), ("H2O", "l")],
            &[("CO2", "g"), ("HCl", "aq")],
            false,
            "Room temperature, sealed fume hood (highly toxic)",
            "Temperatura camerei, nișă etanșă (extrem de toxic)",
            "Carbonyl dichloride hydrolyzes cleanly to CO2 and hydrochloric acid.",
            "Diclorura de carbonil hidrolizează curat în CO2 și acid clorhidric.",
        ),
        (
            "Carbonyl fluoride (COF2) hydrolysis",
            "Hidroliza fluorurii de carbonil (COF2)",
            &[("COF2", "g"), ("H2O", "l")],
            &[("CO2", "g"), ("HF", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Rapid complete hydrolysis yielding CO2 gas and aqueous HF.",
            "Hidroliză rapidă completă producând CO2 gazos și HF apos.",
        ),
        (
            "Chromyl chloride (CrO2Cl2) hydrolysis",
            "Hidroliza clorurii de cromil (CrO2Cl2)",
            &[("CrO2Cl2", "l"), ("H2O", "l")],
            &[("H2CrO4", "aq"), ("HCl", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Blood-red fuming liquid hisses into bright orange-yellow chromic acid.",
            "Lichidul fumegant roșu-sângeriu sfârâie transformându-se în acid cromic portocaliu.",
        ),
        (
            "Vanadyl trichloride (VOCl3) hydrolysis",
            "Hidroliza oxitriclorurii de vanadiu (VOCl3)",
            &[("VOCl3", "l"), ("H2O", "l")],
            &[("V2O5", "s"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Yellow fuming VOCl3 reacts violently precipitating orange V2O5 and HCl fumes.",
            "VOCl3 galben fumegant reacționează violent precipitând V2O5 portocaliu și HCl.",
        ),
        (
            "Nitrosyl chloride (NOCl) hydrolysis",
            "Hidroliza clorurii de nitrozil (NOCl)",
            &[("NOCl", "g"), ("H2O", "l")],
            &[("HNO2", "aq"), ("HCl", "aq")],
            false,
            "Cold water, fume hood",
            "Apă rece, nișă",
            "Orange-yellow gas dissolves rapidly into pale blue acidic HNO2/HCl.",
            "Gazul galben-portocaliu se dizolvă rapid în soluție acidă albastru pal de HNO2/HCl.",
        ),
        (
            "Nitryl chloride (NO2Cl) hydrolysis",
            "Hidroliza clorurii de nitril (NO2Cl)",
            &[("NO2Cl", "g"), ("H2O", "l")],
            &[("HNO3", "aq"), ("HCl", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Hydrolyzes briskly into a strongly acidic nitric-hydrochloric mixture.",
            "Hidrolizează rapid într-un amestec puternic acid azotic-clorhidric.",
        ),
        (
            "Xenon difluoride (XeF2) hydrolysis",
            "Hidroliza difluorurii de xenon (XeF2)",
            &[("XeF2", "s"), ("H2O", "l")],
            &[("Xe", "g"), ("HF", "aq"), ("O2", "g")],
            false,
            "Room temp (faster in alkali), PTFE vessel",
            "Temp. camerei (mai rapidă în baze), vas PTFE",
            "Noble-gas fluoride slowly bubbles off xenon and oxygen leaving aqueous HF.",
            "Fluorura de gaz nobil degajă lent bule de xenon și oxigen lăsând HF apos.",
        ),
        (
            "Xenon hexafluoride partial hydrolysis (to XeOF4)",
            "Hidroliza parțială a hexafluorurii de xenon (la XeOF4)",
            &[("XeF6", "s"), ("H2O", "l")],
            &[("XeOF4", "l"), ("HF", "g")],
            false,
            "Controlled 1:1 moisture, specialist PTFE",
            "Umiditate controlată 1:1, aparatură PTFE",
            "Colorless solid yields volatile clear liquid xenon oxytetrafluoride.",
            "Solidul incolor produce oxitetrafluorură de xenon lichidă volatilă.",
        ),
        (
            "Xenon hexafluoride complete hydrolysis (to XeO3)",
            "Hidroliza completă a hexafluorurii de xenon (la XeO3)",
            &[("XeF6", "s"), ("H2O", "l")],
            &[("XeO3", "aq"), ("HF", "aq")],
            false,
            "Excess water (dry XeO3 is dangerously explosive!)",
            "Exces de apă (XeO3 uscat este periculos de exploziv!)",
            "Yields clear aqueous xenic acid/XeO3 solution and HF.",
            "Produce soluție apoasă limpede de XeO3 și HF.",
        ),
        (
            "Iodine pentafluoride (IF5) hydrolysis",
            "Hidroliza pentafluorurii de iod (IF5)",
            &[("IF5", "l"), ("H2O", "l")],
            &[("HIO3", "aq"), ("HF", "aq")],
            false,
            "Room temperature, vigorous, hood",
            "Temperatura camerei, viguroasă, nișă",
            "Colorless interhalogen reacts violently producing iodic and hydrofluoric acids.",
            "Interhalogenul incolor reacționează violent producând acizii iodic și fluorhidric.",
        ),
        (
            "Iodine heptafluoride (IF7) hydrolysis",
            "Hidroliza heptafluorurii de iod (IF7)",
            &[("IF7", "g"), ("H2O", "l")],
            &[("H5IO6", "aq"), ("HF", "aq")],
            false,
            "Room temperature, specialist hood",
            "Temperatura camerei, nișă specială",
            "Hydrolyzes completely to orthoperiodic acid and HF.",
            "Hidrolizează complet la acid ortoperiodic și HF.",
        ),
        (
            "Bromine trifluoride (BrF3) hydrolysis",
            "Hidroliza trifluorurii de brom (BrF3)",
            &[("BrF3", "l"), ("H2O", "l")],
            &[("HBrO3", "aq"), ("Br2", "l"), ("HF", "aq")],
            false,
            "Explosive on contact — specialist PTFE hood",
            "Explozivă la contact — nișă PTFE specială",
            "Violent disproportionating hydrolysis releasing red bromine, HBrO3, and HF.",
            "Hidroliză violentă cu disproporționare eliberând brom roșu, HBrO3 și HF.",
        ),
        (
            "Bromine pentafluoride (BrF5) hydrolysis",
            "Hidroliza pentafluorurii de brom (BrF5)",
            &[("BrF5", "l"), ("H2O", "l")],
            &[("HBrO3", "aq"), ("HF", "aq")],
            false,
            "Violent, specialist hood",
            "Violentă, nișă specială",
            "Reacts explosively with water forming bromic and hydrofluoric acids.",
            "Reacționează exploziv cu apa formând acizii bromic și fluorhidric.",
        ),
        (
            "Chlorine trifluoride (ClF3) hydrolysis",
            "Hidroliza trifluorurii de clor (ClF3)",
            &[("ClF3", "g"), ("H2O", "l")],
            &[("HClO2", "aq"), ("HF", "aq")],
            false,
            "Violent hypergolic contact — specialist hood",
            "Contact hipergolic violent — nișă specială",
            "Hyper-reactive fluorinator reacts violently with water giving HClO2 and HF.",
            "Agent fluorurant hiperreactiv ce reacționează violent cu apa dând HClO2 și HF.",
        ),
        (
            "Iodine monochloride (ICl) hydrolysis",
            "Hidroliza monoclorurii de iod (ICl)",
            &[("ICl", "l"), ("H2O", "l")],
            &[("HIO3", "aq"), ("I2", "s"), ("HCl", "aq")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Dark red-brown ICl hydrolyzes and disproportionates precipitating iodine.",
            "ICl roșu-brun închis hidrolizează și disproporționează precipitând iod.",
        ),
        (
            "Tungsten hexachloride (WCl6) hydrolysis",
            "Hidroliza hexaclorurii de wolfram (WCl6)",
            &[("WCl6", "s"), ("H2O", "l")],
            &[("WO3", "s"), ("HCl", "g")],
            false,
            "Warm water, fume hood",
            "Apă caldă, nișă",
            "Blue-black WCl6 fumes releasing HCl and bright yellow WO3 powder.",
            "WCl6 albastru-negru fumegă degajând HCl și pulbere galben intens de WO3.",
        ),
        (
            "Tungsten hexafluoride (WF6) hydrolysis",
            "Hidroliza hexafluorurii de wolfram (WF6)",
            &[("WF6", "g"), ("H2O", "l")],
            &[("WO3", "s"), ("HF", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Ultra-dense WF6 gas hydrolyzes instantly into yellow WO3 smoke and HF.",
            "Gazul ultradens WF6 hidrolizează instantaneu în fum galben de WO3 și HF.",
        ),
        (
            "Uranium hexafluoride (UF6) hydrolysis",
            "Hidroliza hexafluorurii de uraniu (UF6)",
            &[("UF6", "g"), ("H2O", "l")],
            &[("UO2F2", "s"), ("HF", "g")],
            false,
            "Moist air, sealed nuclear containment",
            "Aer umed, incintă nucleară etanșă",
            "Volatile UF6 reacts immediately forming toxic yellow-white UO2F2 cloud and HF.",
            "UF6 volatil reacționează imediat formând nor toxic alb-gălbui de UO2F2 și HF.",
        ),
        (
            "Niobium(V) chloride hydrolysis",
            "Hidroliza clorurii de niobiu(V)",
            &[("NbCl5", "s"), ("H2O", "l")],
            &[("Nb2O5", "s"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Yellow NbCl5 fumes vigorously depositing white niobium pentoxide.",
            "NbCl5 galben fumegă viguros depunând pentaoxid de niobiu alb.",
        ),
        (
            "Tantalum(V) chloride hydrolysis",
            "Hidroliza clorurii de tantal(V)",
            &[("TaCl5", "s"), ("H2O", "l")],
            &[("Ta2O5", "s"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "White TaCl5 hydrolyzes exothermically leaving refractory Ta2O5 and HCl.",
            "TaCl5 alb hidrolizează exoterm lăsând Ta2O5 refractar și HCl.",
        ),
        (
            "Vanadium(IV) chloride hydrolysis",
            "Hidroliza clorurii de vanadiu(IV)",
            &[("VCl4", "l"), ("H2O", "l")],
            &[("VOCl2", "aq"), ("HCl", "g")],
            false,
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Dark reddish-brown liquid turns instantly vivid sky-blue vanadyl chloride.",
            "Lichidul brun-roșcat închis virează instantaneu în clorură de vanadil albastru-cer.",
        ),
    ];
    for &(en, ro, r, p, rev, cond, ro_cond, obs, ro_obs) in halides {
        b.push_static(Hydrolysis, en, ro, r, p, rev, cond, ro_cond, obs, ro_obs);
    }

    // 3B. Carbides, Nitrides, Phosphides, Arsenides & Silicides hydrolysis
    let carb_nit_phos: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        // Acetylides -> C2H2
        ("Sodium acetylide hydrolysis", "Hidroliza acetilurii de sodiu", &[("Na2C2", "s"), ("H2O", "l")], &[("NaOH", "aq"), ("C2H2", "g")], "Room temperature, violent", "Temperatura camerei, violentă", "Violent fizzing releases flammable acetylene gas and caustic NaOH.", "Efervescență violentă ce degajă acetilenă inflamabilă și NaOH caustic."),
        ("Potassium acetylide hydrolysis", "Hidroliza acetilurii de potasiu", &[("K2C2", "s"), ("H2O", "l")], &[("KOH", "aq"), ("C2H2", "g")], "Room temperature, violent", "Temperatura camerei, violentă", "Fierce exothermic hydrolysis liberating C2H2 gas.", "Hidroliză exotermă violentă cu degajare de C2H2 gazos."),
        ("Lithium carbide hydrolysis", "Hidroliza carburii de litiu", &[("Li2C2", "s"), ("H2O", "l")], &[("LiOH", "aq"), ("C2H2", "g")], "Room temperature, vigorous", "Temperatura camerei, viguroasă", "Brisk bubbling yields pure acetylene and alkaline LiOH.", "Barbotare vioaie ce produce acetilenă pură și LiOH alcalin."),
        ("Barium carbide hydrolysis", "Hidroliza carburii de bariu", &[("BaC2", "s"), ("H2O", "l")], &[("Ba(OH)2", "aq"), ("C2H2", "g")], "Room temperature, exothermic", "Temperatura camerei, exotermă", "Gray solid fizzes briskly releasing flammable acetylene.", "Solidul cenușiu face efervescență vioaie degajând acetilenă inflamabilă."),
        ("Strontium carbide hydrolysis", "Hidroliza carburii de stronțiu", &[("SrC2", "s"), ("H2O", "l")], &[("Sr(OH)2", "s"), ("C2H2", "g")], "Room temperature, exothermic", "Temperatura camerei, exotermă", "Vigorous evolution of C2H2 gas leaving cloudy Sr(OH)2.", "Degajare viguroasă de C2H2 gazos lăsând Sr(OH)2 tulbure."),
        // Methanide & allylide
        ("Beryllium carbide hydrolysis (methane)", "Hidroliza carburii de beriliu (metan)", &[("Be2C", "s"), ("H2O", "l")], &[("Be(OH)2", "s"), ("CH4", "g")], "Warm water, toxic Be dust", "Apă caldă, pulbere toxică de Be", "Brick-red Be2C hydrolyzes steadily evolving pure methane gas.", "Be2C roșu-cărămiziu hidrolizează constant degajând metan gazos pur."),
        ("Magnesium sesquicarbide hydrolysis (propyne)", "Hidroliza sesquicarburii de magneziu (propină)", &[("Mg2C3", "s"), ("H2O", "l")], &[("Mg(OH)2", "s"), ("C3H4", "g")], "Room temperature, exothermic", "Temperatura camerei, exotermă", "Unique C3^4- carbide cleanly generates flammable propyne gas.", "Carbura unică cu ion C3^4- generează curat propină gazoasă inflamabilă."),
        // Nitrides -> NH3
        ("Lithium nitride hydrolysis", "Hidroliza azoturii de litiu", &[("Li3N", "s"), ("H2O", "l")], &[("LiOH", "aq"), ("NH3", "g")], "Room temperature, violent", "Temperatura camerei, violentă", "Ruby-red Li3N hisses violently releasing pungent NH3 gas.", "Li3N roșu-rubiniu sfârâie violent degajând NH3 gazos înțepător."),
        ("Sodium nitride hydrolysis", "Hidroliza azoturii de sodiu", &[("Na3N", "s"), ("H2O", "l")], &[("NaOH", "aq"), ("NH3", "g")], "Room temperature, very violent", "Temperatura camerei, foarte violentă", "Instant intense reaction releasing ammonia gas and caustic NaOH.", "Reacție instantanee intensă eliberând amoniac gazos și NaOH caustic."),
        ("Calcium nitride hydrolysis", "Hidroliza azoturii de calciu", &[("Ca3N2", "s"), ("H2O", "l")], &[("Ca(OH)2", "s"), ("NH3", "g")], "Room temperature, vigorous", "Temperatura camerei, viguroasă", "Red-brown solid reacts rapidly evolving ammonia and white lime.", "Solidul brun-roșcat reacționează rapid degajând amoniac și var stins alb."),
        ("Strontium nitride hydrolysis", "Hidroliza azoturii de stronțiu", &[("Sr3N2", "s"), ("H2O", "l")], &[("Sr(OH)2", "s"), ("NH3", "g")], "Room temperature, exothermic", "Temperatura camerei, exotermă", "Reacts briskly liberating alkaline NH3 gas.", "Reacționează vioi eliberând NH3 gazos alcalin."),
        ("Barium nitride hydrolysis", "Hidroliza azoturii de bariu", &[("Ba3N2", "s"), ("H2O", "l")], &[("Ba(OH)2", "aq"), ("NH3", "g")], "Room temperature, exothermic", "Temperatura camerei, exotermă", "Rapid release of sharp ammonia odor leaving basic Ba(OH)2.", "Degajare rapidă de amoniac cu miros înțepător lăsând Ba(OH)2 bazic."),
        ("Beryllium nitride hydrolysis", "Hidroliza azoturii de beriliu", &[("Be3N2", "s"), ("H2O", "l")], &[("Be(OH)2", "s"), ("NH3", "g")], "Hot water / steam", "Apă fierbinte / abur", "White Be3N2 hydrolyzes slowly in hot water evolving NH3.", "Be3N2 alb hidrolizează lent în apă fierbinte degajând NH3."),
        ("Aluminum nitride hydrolysis", "Hidroliza azoturii de aluminiu", &[("AlN", "s"), ("H2O", "l")], &[("Al(OH)3", "s"), ("NH3", "g")], "Warm water / moist air", "Apă caldă / aer umed", "Ceramic AlN powder slowly develops strong ammonia odor and white Al(OH)3.", "Pulberea ceramică de AlN dezvoltă lent miros puternic de amoniac și Al(OH)3 alb."),
        ("Zinc nitride hydrolysis", "Hidroliza azoturii de zinc", &[("Zn3N2", "s"), ("H2O", "l")], &[("Zn(OH)2", "s"), ("NH3", "g")], "Room temperature, vigorous", "Temperatura camerei, viguroasă", "Gray Zn3N2 reacts exothermically giving white Zn(OH)2 and NH3.", "Zn3N2 cenușiu reacționează exoterm dând Zn(OH)2 alb și NH3."),
        ("Boron nitride steam hydrolysis", "Hidroliza cu abur a azoturii de bor", &[("BN", "s"), ("H2O", "g")], &[("H3BO3", "s"), ("NH3", "g")], "Superheated steam (>400 C)", "Abur supraîncălzit (>400 C)", "Inert white BN finally hydrolyzes in superheated steam to boric acid and NH3.", "BN alb inert hidrolizează în abur supraîncălzit la acid boric și NH3."),
        ("Silicon nitride steam hydrolysis", "Hidroliza cu abur a azoturii de siliciu", &[("Si3N4", "s"), ("H2O", "g")], &[("SiO2", "s"), ("NH3", "g")], "High-temp steam (>800 C)", "Abur la temperatură înaltă (>800 C)", "Refractory ceramic oxidizes slowly in high-temp steam evolving NH3.", "Ceramica refractară reacționează lent în abur fierbinte degajând NH3."),
        // Phosphides -> PH3
        ("Calcium phosphide hydrolysis (Holmes marine flare)", "Hidroliza fosfurii de calciu (semnal marin Holmes)", &[("Ca3P2", "s"), ("H2O", "l")], &[("Ca(OH)2", "s"), ("PH3", "g")], "Room temp, fume hood (spontaneously ignites in air)", "Temp. camerei, nișă (autoaprindere în aer)", "Red-brown lumps evolve garlic-smelling toxic PH3 gas (ignites via trace P2H4).", "Bulgării brun-roșcați degajă PH3 toxic cu miros de usturoi (se autoaprinde în aer)."),
        ("Magnesium phosphide hydrolysis", "Hidroliza fosfurii de magneziu", &[("Mg3P2", "s"), ("H2O", "l")], &[("Mg(OH)2", "s"), ("PH3", "g")], "Room temp, moist air, hood", "Temp. camerei, aer umed, nișă", "Fumigant solid reacts rapidly with moisture releasing toxic PH3.", "Solidul fumigant reacționează rapid cu umiditatea eliberând PH3 toxic."),
        ("Aluminum phosphide hydrolysis (grain fumigant)", "Hidroliza fosfurii de aluminiu (fumigant cereale)", &[("AlP", "s"), ("H2O", "l")], &[("Al(OH)3", "s"), ("PH3", "g")], "Moist air, sealed hood (lethal PH3)", "Aer umed, nișă etanșă (PH3 letal)", "Dark gray tablets slowly release lethal flammable phosphine gas.", "Tabletele gri închis eliberează lent fosfină gazoasă letală și inflamabilă."),
        ("Zinc phosphide hydrolysis", "Hidroliza fosfurii de zinc", &[("Zn3P2", "s"), ("H2O", "l")], &[("Zn(OH)2", "s"), ("PH3", "g")], "Warm moist air / trace acid, hood", "Aer umed cald / urme acid, nișă", "Dark gray solid liberates toxic phosphine gas on contact with moisture.", "Solidul gri închis eliberează fosfină gazoasă toxică la contactul cu umiditatea."),
        ("Sodium phosphide hydrolysis", "Hidroliza fosfurii de sodiu", &[("Na3P", "s"), ("H2O", "l")], &[("NaOH", "aq"), ("PH3", "g")], "Room temperature, violent, hood", "Temperatura camerei, violentă, nișă", "Violent reaction evolving flammable toxic PH3 and caustic NaOH.", "Reacție violentă cu degajare de PH3 toxic inflamabil și NaOH caustic."),
        ("Potassium phosphide hydrolysis", "Hidroliza fosfurii de potasiu", &[("K3P", "s"), ("H2O", "l")], &[("KOH", "aq"), ("PH3", "g")], "Room temperature, violent, hood", "Temperatura camerei, violentă, nișă", "Reacts fiercely releasing toxic phosphine gas.", "Reacționează violent eliberând fosfină gazoasă toxică."),
        // Arsenides -> AsH3
        ("Calcium arsenide hydrolysis (arsine)", "Hidroliza arseniurii de calciu (arsină)", &[("Ca3As2", "s"), ("H2O", "l")], &[("Ca(OH)2", "s"), ("AsH3", "g")], "Room temp, sealed hood (lethal AsH3)", "Temp. camerei, nișă etanșă (AsH3 letală)", "Liberates intensely toxic garlic-scented arsine gas.", "Eliberează arsină gazoasă extrem de toxică cu miros de usturoi."),
        ("Sodium arsenide hydrolysis", "Hidroliza arseniurii de sodiu", &[("Na3As", "s"), ("H2O", "l")], &[("NaOH", "aq"), ("AsH3", "g")], "Room temp, sealed hood", "Temp. camerei, nișă etanșă", "Vigorous hydrolysis generating lethal AsH3 gas.", "Hidroliză viguroasă generând AsH3 gazos letal."),
        ("Aluminum arsenide hydrolysis", "Hidroliza arseniurii de aluminiu", &[("AlAs", "s"), ("H2O", "l")], &[("Al(OH)3", "s"), ("AsH3", "g")], "Moist air, sealed hood", "Aer umed, nișă etanșă", "Semiconductor AlAs degrades in moist air evolving toxic arsine.", "Semiconductorul AlAs se degradează în aer umed degajând arsină toxică."),
        // Silicides & Germanides -> SiH4 / GeH4
        ("Magnesium silicide hydrolysis (silane)", "Hidroliza siliciurii de magneziu (silan)", &[("Mg2Si", "s"), ("H2O", "l")], &[("Mg(OH)2", "s"), ("SiH4", "g")], "Warm water, inert gas, hood", "Apă caldă, gaz inert, nișă", "Blue-gray Mg2Si releases pyrophoric SiH4 bubbles that pop in air.", "Mg2Si albastru-cenușiu eliberează bule piroforice de SiH4 ce pocnesc în aer."),
        ("Magnesium silicide acidolysis (silane prep)", "Acidoliza siliciurii de magneziu (prep. silan)", &[("Mg2Si", "s"), ("HCl", "aq")], &[("MgCl2", "aq"), ("SiH4", "g")], "Room temp, dilute HCl, fume hood", "Temp. camerei, HCl diluat, nișă", "Each rising silane bubble spontaneously flashes with a white SiO2 puff in air.", "Fiecare bulă de silan se aprinde spontan în aer cu un mic nor alb de SiO2."),
        ("Calcium silicide hydrolysis", "Hidroliza siliciurii de calciu", &[("Ca2Si", "s"), ("H2O", "l")], &[("Ca(OH)2", "s"), ("SiH4", "g")], "Room temperature, fume hood", "Temperatura camerei, nișă", "Evolves spontaneously flammable silane gas leaving white lime.", "Degajă silan gazos auto-inflamabil lăsând var stins alb."),
        ("Magnesium germanide acidolysis (germane prep)", "Acidoliza germaniurii de magneziu (prep. german)", &[("Mg2Ge", "s"), ("HCl", "aq")], &[("MgCl2", "aq"), ("GeH4", "g")], "Room temp, dilute HCl, hood", "Temp. camerei, HCl diluat, nișă", "Generates flammable toxic germane gas for semiconductor vapor deposition.", "Generează german gazos toxic și inflamabil utilizat în depuneri semiconductoare."),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in carb_nit_phos {
        b.push_static(Hydrolysis, en, ro, r, p, false, cond, ro_cond, obs, ro_obs);
    }

    // 3C. Hydrides, Hydrolyzable Sulfides/Selenides, Alkoxides, Amides & Organic Hydrolyses
    let hyd_misc: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], bool, &str, &str, &str, &str)] = &[
        // Hydrides
        ("Lithium hydride hydrolysis (portable H2)", "Hidroliza hidrurii de litiu (sursă portabilă H2)", &[("LiH", "s"), ("H2O", "l")], &[("LiOH", "aq"), ("H2", "g")], false, "Room temperature, vigorous", "Temperatura camerei, viguroasă", "Lightest metal hydride releases huge H2 volume per gram.", "Cea mai ușoară hidrură metalică eliberează un volum uriaș de H2 per gram."),
        ("Potassium hydride hydrolysis", "Hidroliza hidrurii de potasiu", &[("KH", "s"), ("H2O", "l")], &[("KOH", "aq"), ("H2", "g")], false, "Room temp, extremely violent (ignites)", "Temp. camerei, extrem de violentă (se aprinde)", "Violent exothermic reaction immediately igniting evolved H2.", "Reacție exotermă violentă ce aprinde imediat hidrogenul degajat."),
        ("Rubidium hydride hydrolysis", "Hidroliza hidrurii de rubidiu", &[("RbH", "s"), ("H2O", "l")], &[("RbOH", "aq"), ("H2", "g")], false, "Room temp, violently pyrophoric", "Temp. camerei, violent piroforică", "Instant ignition with fierce H2 evolution and caustic RbOH.", "Aprindere instantanee cu degajare violentă de H2 și RbOH caustic."),
        ("Cesium hydride hydrolysis", "Hidroliza hidrurii de cesiu", &[("CsH", "s"), ("H2O", "l")], &[("CsOH", "aq"), ("H2", "g")], false, "Room temp, explosive contact", "Temp. camerei, contact exploziv", "Extremely violent hydrogen release forming super-basic CsOH.", "Degajare extrem de violentă de hidrogen formând CsOH superbazic."),
        ("Magnesium hydride hydrolysis (H2 storage)", "Hidroliza hidrurii de magneziu (stocare H2)", &[("MgH2", "s"), ("H2O", "l")], &[("Mg(OH)2", "s"), ("H2", "g")], false, "Room temp to warm", "Temp. camerei la cald", "High-capacity H2 generator leaving milky white Mg(OH)2.", "Generator de H2 de mare capacitate ce lasă Mg(OH)2 alb lăptos."),
        ("Strontium hydride hydrolysis", "Hidroliza hidrurii de stronțiu", &[("SrH2", "s"), ("H2O", "l")], &[("Sr(OH)2", "s"), ("H2", "g")], false, "Room temperature, vigorous", "Temperatura camerei, viguroasă", "Brisk H2 bubbling producing alkaline Sr(OH)2 suspension.", "Barbotare vioaie de H2 producând suspensie alcalină de Sr(OH)2."),
        ("Barium hydride hydrolysis", "Hidroliza hidrurii de bariu", &[("BaH2", "s"), ("H2O", "l")], &[("Ba(OH)2", "aq"), ("H2", "g")], false, "Room temperature, vigorous", "Temperatura camerei, viguroasă", "Rapid evolution of pure H2 gas leaving clear Ba(OH)2(aq).", "Degajare rapidă de H2 pur lăsând Ba(OH)2(aq) limpede."),
        ("Aluminum hydride (alane) hydrolysis", "Hidroliza hidrurii de aluminiu (alan)", &[("AlH3", "s"), ("H2O", "l")], &[("Al(OH)3", "s"), ("H2", "g")], false, "Room temperature, vigorous", "Temperatura camerei, viguroasă", "White polymeric AlH3 reacts rapidly evolving 3 mol H2 per mol.", "AlH3 alb polimeric reacționează rapid degajând 3 mol H2 per mol."),
        ("Diborane (B2H6) hydrolysis", "Hidroliza diboranului (B2H6)", &[("B2H6", "g"), ("H2O", "l")], &[("H3BO3", "aq"), ("H2", "g")], false, "Room temperature, instant, hood", "Temperatura camerei, instantanee, nișă", "Pyrophoric borane reacts instantaneously releasing 6 mol H2 and boric acid.", "Boranul piroforic reacționează instantaneu eliberând 6 mol H2 și acid boric."),
        ("Silane (SiH4) alkaline hydrolysis", "Hidroliza alcalină a silanului (SiH4)", &[("SiH4", "g"), ("H2O", "l")], &[("SiO2", "s"), ("H2", "g")], false, "Trace OH- catalyst, hood", "Urme catalizator OH-, nișă", "Unlike methane, SiH4 hydrolyzes cleanly yielding silica and 4 mol H2.", "Spre deosebire de metan, SiH4 hidrolizează curat dând silice și 4 mol H2."),
        ("Lithium aluminum hydride (LiAlH4) hydrolysis", "Hidroliza hidrurii de litiu și aluminiu (LiAlH4)", &[("LiAlH4", "s"), ("H2O", "l")], &[("LiOH", "aq"), ("Al(OH)3", "s"), ("H2", "g")], false, "Room temp, violent (quench carefully!)", "Temp. camerei, violentă (stingere cu grijă!)", "Reacts fiercely evolving 4 mol H2 and white gelatinous Al(OH)3.", "Reacționează violent degajând 4 mol H2 și Al(OH)3 alb gelatinos."),
        ("Sodium aluminum hydride (NaAlH4) hydrolysis", "Hidroliza hidrurii de sodiu și aluminiu (NaAlH4)", &[("NaAlH4", "s"), ("H2O", "l")], &[("NaOH", "aq"), ("Al(OH)3", "s"), ("H2", "g")], false, "Room temperature, violent", "Temperatura camerei, violentă", "Vigorous hydrogen release leaving caustic aluminate/hydroxide slurry.", "Degajare viguroasă de hidrogen lăsând suspensie caustică de hidroxid."),
        ("Lithium borohydride (LiBH4) hydrolysis", "Hidroliza borohidrurii de litiu (LiBH4)", &[("LiBH4", "s"), ("H2O", "l")], &[("LiBO2", "aq"), ("H2", "g")], false, "Room temperature, exothermic", "Temperatura camerei, exotermă", "Brisk high-gravimetric-density H2 release into aqueous metaborate.", "Degajare vioaie de H2 cu densitate gravimetrică ridicată în metaborat apos."),
        ("Potassium borohydride (KBH4) hydrolysis", "Hidroliza borohidrurii de potasiu (KBH4)", &[("KBH4", "s"), ("H2O", "l")], &[("KBO2", "aq"), ("H2", "g")], false, "Acid/Co catalyst, room temp", "Catalizator acid/Co, temp. camerei", "Controlled steady H2 stream suitable for portable fuel cells.", "Flux constant controlat de H2 potrivit pentru pile de combustie portabile."),
        // Hydrolyzable sulfides & selenides
        ("Chromium(III) sulfide hydrolysis", "Hidroliza sulfurii de crom(III)", &[("Cr2S3", "s"), ("H2O", "l")], &[("Cr(OH)3", "s"), ("H2S", "g")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Complete irreversible hydrolysis explains why Cr2S3 cannot precipitate from water.", "Hidroliza ireversibilă completă explică de ce Cr2S3 nu poate precipita din apă."),
        ("Iron(III) sulfide hydrolysis", "Hidroliza sulfurii de fier(III)", &[("Fe2S3", "s"), ("H2O", "l")], &[("Fe(OH)3", "s"), ("H2S", "g")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Unstable sulfide hydrolyzes immediately to rust-brown Fe(OH)3 and H2S.", "Sulfura instabilă hidrolizează imediat în Fe(OH)3 brun-ruginiu și H2S."),
        ("Magnesium sulfide hydrolysis", "Hidroliza sulfurii de magneziu", &[("MgS", "s"), ("H2O", "l")], &[("Mg(OH)2", "s"), ("H2S", "g")], false, "Moist air / water, fume hood", "Aer umed / apă, nișă", "Decomposes briskly releasing rotten-egg H2S and milky Mg(OH)2.", "Se descompune vioi eliberând H2S cu miros de ouă stricate și Mg(OH)2 lăptos."),
        ("Silicon disulfide hydrolysis", "Hidroliza disulfurii de siliciu", &[("SiS2", "s"), ("H2O", "l")], &[("SiO2", "s"), ("H2S", "g")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Fibrous SiS2 hydrolyzes immediately evolving toxic H2S and white silica.", "SiS2 fibros hidrolizează imediat degajând H2S toxic și silice albă."),
        ("Boron trisulfide hydrolysis", "Hidroliza trisulfurii de bor", &[("B2S3", "s"), ("H2O", "l")], &[("H3BO3", "aq"), ("H2S", "g")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Reacts violently releasing strong H2S odor and boric acid.", "Reacționează violent eliberând miros intens de H2S și acid boric."),
        ("Tetraphosphorus decasulfide (P4S10) hydrolysis", "Hidroliza decasulfurii de tetrafosfor (P4S10)", &[("P4S10", "s"), ("H2O", "l")], &[("H3PO4", "aq"), ("H2S", "g")], false, "Warm water, fume hood", "Apă caldă, nișă", "Pale yellow P4S10 liberates copious toxic H2S and phosphoric acid.", "P4S10 galben pal eliberează H2S toxic din abundență și acid fosforic."),
        ("Carbon disulfide catalytic hydrolysis", "Hidroliza catalitică a sulfurii de carbon", &[("CS2", "g"), ("H2O", "g")], &[("CO2", "g"), ("H2S", "g")], false, "250-350 C, Al2O3/TiO2 Claus catalyst", "250-350 C, catalizator Claus Al2O3/TiO2", "Industrial Claus tail-gas hydrolysis converting CS2 to H2S.", "Hidroliză industrială din procedeul Claus convertind CS2 în H2S."),
        ("Carbonyl sulfide (COS) hydrolysis", "Hidroliza sulfurii de carbonil (COS)", &[("COS", "g"), ("H2O", "g")], &[("CO2", "g"), ("H2S", "g")], false, "200-300 C, Al2O3 catalyst", "200-300 C, catalizator Al2O3", "Catalytic hydrolysis used in syngas purification.", "Hidroliză catalitică utilizată la purificarea gazului de sinteză."),
        ("Aluminum selenide hydrolysis (H2Se prep)", "Hidroliza seleniurii de aluminiu (prep. H2Se)", &[("Al2Se3", "s"), ("H2O", "l")], &[("Al(OH)3", "s"), ("H2Se", "g")], false, "Room temp, sealed fume hood (very toxic H2Se)", "Temp. camerei, nișă etanșă (H2Se foarte toxic)", "Generates intensely foul-smelling toxic hydrogen selenide gas.", "Generează seleniură de hidrogen gazoasă extrem de toxică și urât mirositoare."),
        // Metal alkoxides
        ("Sodium methoxide hydrolysis", "Hidroliza metoxidului de sodiu", &[("CH3ONa", "s"), ("H2O", "l")], &[("NaOH", "aq"), ("CH3OH", "aq")], false, "Room temperature, exothermic", "Temperatura camerei, exotermă", "White solid dissolves rapidly regenerating methanol and caustic NaOH.", "Solidul alb se dizolvă rapid regenerând metanol și NaOH caustic."),
        ("Potassium methoxide hydrolysis", "Hidroliza metoxidului de potasiu", &[("CH3OK", "s"), ("H2O", "l")], &[("KOH", "aq"), ("CH3OH", "aq")], false, "Room temperature, exothermic", "Temperatura camerei, exotermă", "Strong alkoxide base protonates quantitatively on water contact.", "Baza alcoxid tare se protonează cantitativ la contactul cu apa."),
        ("Sodium ethoxide hydrolysis", "Hidroliza etoxidului de sodiu", &[("C2H5ONa", "s"), ("H2O", "l")], &[("NaOH", "aq"), ("C2H5OH", "aq")], false, "Room temperature, exothermic", "Temperatura camerei, exotermă", "Hydrolyzes immediately into aqueous ethanol and strongly alkaline NaOH.", "Hidrolizează imediat în etanol apos și NaOH puternic alcalin."),
        ("Potassium ethoxide hydrolysis", "Hidroliza etoxidului de potasiu", &[("C2H5OK", "s"), ("H2O", "l")], &[("KOH", "aq"), ("C2H5OH", "aq")], false, "Room temperature, exothermic", "Temperatura camerei, exotermă", "Complete irreversible alkoxide hydrolysis releasing noticeable heat.", "Hidroliză completă ireversibilă a alcoxidului cu degajare vizibilă de căldură."),
        ("Aluminum ethoxide hydrolysis", "Hidroliza etoxidului de aluminiu", &[("Al(OC2H5)3", "s"), ("H2O", "l")], &[("Al(OH)3", "s"), ("C2H5OH", "aq")], false, "Room temperature, aqueous", "Temperatura camerei, apos", "Sol-gel precursor hydrolyzes yielding pure white Al(OH)3 gel and ethanol.", "Precursorul sol-gel hidrolizează dând gel alb pur de Al(OH)3 și etanol."),
        ("Titanium(IV) isopropoxide hydrolysis (sol-gel TiO2)", "Hidroliza izopropoxidului de titan(IV) (sol-gel TiO2)", &[("Ti(OC3H7)4", "l"), ("H2O", "l")], &[("TiO2", "s"), ("C3H7OH", "l")], false, "Room temperature, sol-gel synthesis", "Temperatura camerei, sinteză sol-gel", "Clear liquid turns instantly milky white with nanoparticulate TiO2.", "Lichidul limpede devine instantaneu alb-lăptos cu nanoparticule de TiO2."),
        ("Tetraethyl orthosilicate (TEOS) hydrolysis (sol-gel SiO2)", "Hidroliza ortosilicatului de tetraetil (TEOS, sol-gel)", &[("Si(OC2H5)4", "l"), ("H2O", "l")], &[("SiO2", "s"), ("C2H5OH", "l")], false, "Room temp, NH3 or HCl catalyst (Stober)", "Temp. camerei, cat. NH3 sau HCl (Stober)", "Forms translucent silica aerogel/monodisperse nanospheres in ethanol.", "Formează aerogel translucid de silice sau nanosfere monodisperse în etanol."),
        ("Tetramethyl orthosilicate (TMOS) hydrolysis", "Hidroliza ortosilicatului de tetrametil (TMOS)", &[("Si(OCH3)4", "l"), ("H2O", "l")], &[("SiO2", "s"), ("CH3OH", "l")], false, "Room temp, acid/base catalyst", "Temp. camerei, catalizator acid/bază", "Fast sol-gel hydrolysis forming monolithic silica gel.", "Hidroliză sol-gel rapidă formând gel monolitic de silice."),
        ("Trimethyl borate hydrolysis", "Hidroliza boratului de trimetil", &[("B(OCH3)3", "l"), ("H2O", "l")], &[("H3BO3", "aq"), ("CH3OH", "aq")], false, "Room temperature, exothermic", "Temperatura camerei, exotermă", "Clear volatile ester hydrolyzes instantly yielding boric acid and methanol.", "Esterul volatil limpede hidrolizează instantaneu dând acid boric și metanol."),
        // Metal amides, imides, cyanamide & organic acyl/anhydride/amide/nitrile hydrolyses
        ("Sodium amide (sodamide) hydrolysis", "Hidroliza amidei de sodiu (sodamidă)", &[("NaNH2", "s"), ("H2O", "l")], &[("NaOH", "aq"), ("NH3", "g")], false, "Room temperature, violent", "Temperatura camerei, violentă", "Superbase reacts fiercely releasing pungent NH3 gas and hot NaOH.", "Superbaza reacționează violent degajând NH3 înțepător și NaOH fierbinte."),
        ("Potassium amide hydrolysis", "Hidroliza amidei de potasiu", &[("KNH2", "s"), ("H2O", "l")], &[("KOH", "aq"), ("NH3", "g")], false, "Room temperature, violent", "Temperatura camerei, violentă", "Explosive moisture hydrolysis liberating ammonia gas.", "Hidroliză violentă la contactul cu apa cu degajare de amoniac gazos."),
        ("Lithium amide hydrolysis", "Hidroliza amidei de litiu", &[("LiNH2", "s"), ("H2O", "l")], &[("LiOH", "aq"), ("NH3", "g")], false, "Room temperature, vigorous", "Temperatura camerei, viguroasă", "White powder fizzes briskly yielding NH3 gas and LiOH(aq).", "Pulberea albă face efervescență vioaie dând NH3 gazos și LiOH(aq)."),
        ("Lithium imide hydrolysis", "Hidroliza imidei de litiu", &[("Li2NH", "s"), ("H2O", "l")], &[("LiOH", "aq"), ("NH3", "g")], false, "Room temperature, vigorous", "Temperatura camerei, viguroasă", "Hydrolyzes cleanly liberating pungent ammonia gas.", "Hidrolizează curat eliberând amoniac gazos înțepător."),
        ("Calcium cyanamide hydrolysis (fertilizer release)", "Hidroliza cianamidei de calciu (îngrășământ)", &[("CaCN2", "s"), ("H2O", "l")], &[("CaCO3", "s"), ("NH3", "g")], false, "Warm water / soil moisture", "Apă caldă / umiditatea solului", "Slow-release nitrogen fertilizer liberating ammonia and chalk.", "Îngrășământ cu azot cu eliberare lentă degajând amoniac și carbonat de calciu."),
        ("Acetyl chloride hydrolysis", "Hidroliza clorurii de acetil", &[("CH3COCl", "l"), ("H2O", "l")], &[("CH3COOH", "aq"), ("HCl", "g")], false, "Room temperature, vigorous, hood", "Temperatura camerei, viguroasă, nișă", "Fumes intensely with vinegar odor and dense white HCl mist.", "Fumegă intens cu miros de oțet și ceață densă albă de HCl."),
        ("Propionyl chloride hydrolysis", "Hidroliza clorurii de propionil", &[("C2H5COCl", "l"), ("H2O", "l")], &[("C2H5COOH", "aq"), ("HCl", "g")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Vigorous exothermic hydrolysis generating propionic acid and HCl fumes.", "Hidroliză exotermă viguroasă generând acid propionic și vapori de HCl."),
        ("Benzoyl chloride hydrolysis", "Hidroliza clorurii de benzoil", &[("C6H5COCl", "l"), ("H2O", "l")], &[("C6H5COOH", "s"), ("HCl", "aq")], false, "Warm water, fume hood", "Apă caldă, nișă", "Slower aromatic acyl hydrolysis precipitating white benzoic acid needles.", "Hidroliză mai lentă a clorurii aromatice precipitând ace albe de acid benzoic."),
        ("Acetic anhydride hydrolysis", "Hidroliza anhidridei acetice", &[("(CH3CO)2O", "l"), ("H2O", "l")], &[("CH3COOH", "aq")], false, "Warm water, exothermic", "Apă caldă, exotermă", "Two layers merge into a warm clear vinegar-scented acetic acid solution.", "Cele două straturi se omogenizează într-o soluție caldă limpede de acid acetic."),
        ("Propionic anhydride hydrolysis", "Hidroliza anhidridei propionice", &[("(C2H5CO)2O", "l"), ("H2O", "l")], &[("C2H5COOH", "aq")], false, "Warm water", "Apă caldă", "Smooth exothermic hydrolysis yielding aqueous propionic acid.", "Hidroliză exotermă lină producând acid propionic apos."),
        ("Acetamide hydrolysis", "Hidroliza acetamidei", &[("CH3CONH2", "aq"), ("H2O", "l")], &[("CH3COOH", "aq"), ("NH3", "g")], false, "Reflux, acid/base or enzymatic catalyst", "Reflux, catalizator acid/bază sau enzimatic", "Amide bond cleaves cleanly into acetic acid and ammonia.", "Legătura amidică se scindează curat în acid acetic și amoniac."),
        ("Formamide hydrolysis", "Hidroliza formamidei", &[("HCONH2", "l"), ("H2O", "l")], &[("HCOOH", "aq"), ("NH3", "g")], false, "Reflux, catalyzed", "Reflux, catalizată", "Hydrolyzes smoothly to formic acid and ammonia.", "Hidrolizează uniform în acid formic și amoniac."),
        ("Urea enzymatic hydrolysis (urease)", "Hidroliza enzimatică a ureei (urează)", &[("CO(NH2)2", "aq"), ("H2O", "l")], &[("CO2", "g"), ("NH3", "g")], false, "25-40 C, urease enzyme (or 150 C)", "25-40 C, enzimă urează (sau 150 C)", "Neutral urea solution turns strongly alkaline as NH3 and CO2 evolve.", "Soluția neutră de uree devine puternic alcalină cu degajare de NH3 și CO2."),
        ("Acetonitrile hydration to acetamide", "Hidratarea acetonitrilului la acetamidă", &[("CH3CN", "l"), ("H2O", "l")], &[("CH3CONH2", "aq")], false, "Warm aqueous, acid/nitrile hydratase", "Apos cald, acid/nitril-hidratază", "Partial nitrile hydrolysis stops cleanly at crystalline acetamide.", "Hidroliza parțială a nitrilului se oprește curat la acetamidă cristalină."),
        ("Acetonitrile complete hydrolysis", "Hidroliza completă a acetonitrilului", &[("CH3CN", "l"), ("H2O", "l")], &[("CH3COOH", "aq"), ("NH3", "g")], false, "Reflux, strong acid/base catalyst", "Reflux, catalizator acid/bază tare", "Full nitrile hydrolysis yielding acetic acid and ammonia.", "Hidroliza completă a nitrilului dând acid acetic și amoniac."),
        ("Sucrose inversion (acid/invertase hydrolysis)", "Inversia zaharozei (hidroliză acidă/invertază)", &[("C12H22O11", "aq"), ("H2O", "l")], &[("C6H12O6", "aq")], false, "Warm dilute acid or invertase enzyme", "Acid diluat cald sau enzimă invertază", "Optical rotation flips from +66.5 deg to -20 deg forming sweet invert sugar.", "Rotația optică se inversează de la +66.5 la -20 grade formând zahăr invertit."),
    ];
    for &(en, ro, r, p, rev, cond, ro_cond, obs, ro_obs) in hyd_misc {
        b.push_static(Hydrolysis, en, ro, r, p, rev, cond, ro_cond, obs, ro_obs);
    }

    // 3D. Ionic Salt Hydrolysis Equilibria (anions & cations)
    let anion_hyd: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
        ("CO3^2-", "HCO3^-", "Carbonate ion", "ionului carbonat", "pKb ~ 3.67", "Solution turns markedly alkaline (pH ~11.6 for 0.1 M Na2CO3).", "Soluția devine net alcalină (pH ~11.6 pentru Na2CO3 0.1 M)."),
        ("HCO3^-", "H2CO3", "Bicarbonate ion", "ionului bicarbonat", "pKb ~ 7.65", "Yields mildly alkaline solution (pH ~8.3 for baking soda).", "Produce o soluție slab alcalină (pH ~8.3 pentru bicarbonat)."),
        ("CH3COO^-", "CH3COOH", "Acetate ion", "ionului acetat", "pKb ~ 9.24", "Slightly basic solution (pH ~8.9 for 0.1 M NaOAc); faint vinegar trace.", "Soluție slab bazică (pH ~8.9 pentru CH3COONa 0.1 M)."),
        ("HCOO^-", "HCOOH", "Formate ion", "ionului formiat", "pKb ~ 10.25", "Weakly alkaline salt solution (pH ~8.4 for 0.1 M HCOONa).", "Soluție de sare slab alcalină (pH ~8.4 pentru HCOONa 0.1 M)."),
        ("C2H5COO^-", "C2H5COOH", "Propionate ion", "ionului propionat", "pKb ~ 9.13", "Turns phenolphthalein faint pink (pH ~8.9).", "Colorează fenolftaleina în roz pal (pH ~8.9)."),
        ("C6H5COO^-", "C6H5COOH", "Benzoate ion", "ionului benzoat", "pKb ~ 9.80", "Weakly alkaline preservative solution (pH ~8.6).", "Soluție slab alcalină de conservant (pH ~8.6)."),
        ("CN^-", "HCN", "Cyanide ion", "ionului cianură", "pKb ~ 4.79", "Strongly alkaline (pH ~11.1); trace bitter-almond HCN vapor above liquid.", "Puternic alcalină (pH ~11.1); urme de vapori HCN deasupra lichidului."),
        ("F^-", "HF", "Fluoride ion", "ionului fluorură", "pKb ~ 10.83", "Mildly basic aqueous solution (pH ~8.1 for 0.1 M NaF).", "Soluție apoasă slab bazică (pH ~8.1 pentru NaF 0.1 M)."),
        ("NO2^-", "HNO2", "Nitrite ion", "ionului azotit", "pKb ~ 10.65", "Weakly alkaline nitrite salt solution (pH ~8.2).", "Soluție slab alcalină de azotit (pH ~8.2)."),
        ("ClO^-", "HClO", "Hypochlorite ion", "ionului hipoclorit", "pKb ~ 6.46", "Alkaline bleach solution (pH ~10.3) with active HClO equilibrium.", "Soluție alcalină de hipoclorit (pH ~10.3) în echilibru cu HClO activ."),
        ("BrO^-", "HBrO", "Hypobromite ion", "ionului hipobromit", "pKb ~ 5.35", "Moderately alkaline solution (pH ~10.8).", "Soluție moderat alcalină (pH ~10.8)."),
        ("S^2-", "HS^-", "Sulfide ion (step 1)", "ionului sulfură (treapta 1)", "pKb ~ -5 (nearly complete)", "Virtually 100% hydrolyzed in water to strongly caustic HS-/OH-.", "Hidrolizat aproape 100% în apă în HS-/OH- puternic caustic."),
        ("HS^-", "H2S", "Hydrosulfide ion (step 2)", "ionului hidrogenosulfură (treapta 2)", "pKb ~ 7.0", "Alkaline solution with detectable rotten-egg H2S vapor.", "Soluție alcalină cu miros perceptibil de H2S."),
        ("SO3^2-", "HSO3^-", "Sulfite ion", "ionului sulfit", "pKb ~ 6.8", "Clearly alkaline solution (pH ~10.1 for 0.1 M Na2SO3).", "Soluție net alcalină (pH ~10.1 pentru Na2SO3 0.1 M)."),
        ("PO4^3-", "HPO4^2-", "Phosphate ion (step 1)", "ionului fosfat (treapta 1)", "pKb ~ 1.68", "Strongly alkaline TSP cleaning solution (pH ~12.6).", "Soluție de curățare puternic alcalină (pH ~12.6)."),
        ("HPO4^2-", "H2PO4^-", "Hydrogen phosphate ion (step 2)", "ionului hidrogenofosfat (treapta 2)", "pKb ~ 6.79", "Moderately basic buffer solution (pH ~9.5).", "Soluție tampon moderat bazică (pH ~9.5)."),
        ("C2O4^2-", "HC2O4^-", "Oxalate ion", "ionului oxalat", "pKb ~ 9.73", "Slightly basic clear solution (pH ~8.6).", "Soluție limpede slab bazică (pH ~8.6)."),
        ("SiO3^2-", "HSiO3^-", "Silicate ion (water glass)", "ionului silicat (sticlă solubilă)", "pKb ~ 1.0", "Strongly alkaline viscous water-glass solution (pH ~12.5).", "Soluție vâscoasă puternic alcalină de sticlă solubilă (pH ~12.5)."),
        ("OCN^-", "HOCN", "Cyanate ion", "ionului cianat", "pKb ~ 10.5", "Weakly alkaline clear aqueous solution.", "Soluție apoasă limpede slab alcalină."),
        ("N3^-", "HN3", "Azide ion", "ionului azidă", "pKb ~ 9.28", "Mildly basic solution (pH ~8.9 for 0.1 M NaN3).", "Soluție slab bazică (pH ~8.9 pentru NaN3 0.1 M)."),
        ("C6H5O^-", "C6H5OH", "Phenoxide ion", "ionului fenoxid", "pKb ~ 4.0", "Strongly alkaline solution (pH ~11.5) smelling faintly of phenol.", "Soluție puternic alcalină (pH ~11.5) cu ușor miros de fenol."),
        ("BO2^-", "HBO2", "Metaborate ion", "ionului metaborat", "pKb ~ 4.76", "Alkaline borate solution (pH ~11.1).", "Soluție alcalină de borat (pH ~11.1)."),
    ];
    for &(ion, conj, en, ro, pkb, obs, ro_obs) in anion_hyd {
        b.push_static(
            Hydrolysis,
            &format!("Anion hydrolysis: {en}"),
            &format!("Hidroliza {ro}"),
            &[(ion, "aq"), ("H2O", "l")],
            &[(conj, "aq"), ("OH^-", "aq")],
            true,
            &format!("Room temp, aqueous equilibrium ({pkb})"),
            &format!("Temp. camerei, echilibru apos ({pkb})"),
            obs,
            ro_obs,
        );
    }

    let cation_hyd: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
        ("NH4^+", "NH3", "Ammonium ion", "ionului amoniu", "pKa = 9.25", "Mildly acidic solution (pH ~5.1 for 0.1 M NH4Cl).", "Soluție slab acidă (pH ~5.1 pentru NH4Cl 0.1 M)."),
        ("CH3NH3^+", "CH3NH2", "Methylammonium ion", "ionului metilamoniu", "pKa = 10.64", "Very weakly acidic clear solution (pH ~5.8).", "Soluție limpede foarte slab acidă (pH ~5.8)."),
        ("N2H5^+", "N2H4", "Hydrazinium ion", "ionului hidraziniu", "pKa = 8.10", "Slightly acidic solution (pH ~4.6).", "Soluție ușor acidă (pH ~4.6)."),
        ("C5H5NH^+", "C5H5N", "Pyridinium ion", "ionului piridiniu", "pKa = 5.23", "Noticeably acidic solution (pH ~3.1 for 0.1 M).", "Soluție vizibil acidă (pH ~3.1 pentru 0.1 M)."),
        ("[Al(H2O)6]^3+", "[Al(H2O)5(OH)]^2+", "Hexaaquaaluminum(III) ion", "ionului hexaaquaaluminiu(III)", "pKa = 4.97", "High charge density Al3+ yields distinctly acidic solution (pH ~3.0).", "Densitatea mare de sarcină a Al3+ dă o soluție net acidă (pH ~3.0)."),
        ("[Fe(H2O)6]^3+", "[Fe(H2O)5(OH)]^2+", "Hexaaquairon(III) ion", "ionului hexaaquafier(III)", "pKa = 2.19", "Strong cation hydrolysis turns pale violet Fe3+ yellow-amber (pH ~1.7).", "Hidroliza puternică virează Fe3+ din violet pal în galben-chihlimbar (pH ~1.7)."),
        ("[Cr(H2O)6]^3+", "[Cr(H2O)5(OH)]^2+", "Hexaaquachromium(III) ion", "ionului hexaaquacrom(III)", "pKa = 4.00", "Blue-violet Cr3+ solution is distinctly acidic (pH ~2.5).", "Soluția albastru-violet de Cr3+ este net acidă (pH ~2.5)."),
        ("[Cu(H2O)6]^2+", "[Cu(H2O)5(OH)]^+", "Hexaaquacopper(II) ion", "ionului hexaaquacupru(II)", "pKa = 7.95", "Sky-blue CuSO4(aq) tests mildly acidic (pH ~4.5).", "Soluția albastru-cer de CuSO4 este slab acidă (pH ~4.5)."),
        ("[Zn(H2O)6]^2+", "[Zn(H2O)5(OH)]^+", "Hexaaquazinc(II) ion", "ionului hexaaquazinc(II)", "pKa = 8.96", "Colorless zinc salt solutions are slightly acidic (pH ~5.0).", "Soluțiile incolore de săruri de zinc sunt ușor acide (pH ~5.0)."),
        ("[Fe(H2O)6]^2+", "[Fe(H2O)5(OH)]^+", "Hexaaquairon(II) ion", "ionului hexaaquafier(II)", "pKa = 9.50", "Pale green FeSO4(aq) is weakly acidic (pH ~5.2).", "Soluția verde pal de FeSO4 este slab acidă (pH ~5.2)."),
        ("[Be(H2O)4]^2+", "[Be(H2O)3(OH)]^+", "Tetraaquaberyllium(II) ion", "ionului tetraaquaberiliu(II)", "pKa = 5.40", "Small polarizing Be2+ produces strongly acidic solution (pH ~3.2).", "Ionul mic și polarizant Be2+ produce o soluție pronunțat acidă (pH ~3.2)."),
        ("[Ni(H2O)6]^2+", "[Ni(H2O)5(OH)]^+", "Hexaaquanickel(II) ion", "ionului hexaaquanichel(II)", "pKa = 9.86", "Emerald-green Ni2+ solution is mildly acidic.", "Soluția verde-smarald de Ni2+ este ușor acidă."),
        ("[Co(H2O)6]^2+", "[Co(H2O)5(OH)]^+", "Hexaaquacobalt(II) ion", "ionului hexaaquacobalt(II)", "pKa = 9.65", "Rose-pink Co2+ solution shows slight acidity.", "Soluția roz de Co2+ prezintă aciditate ușoară."),
        ("[Bi(H2O)6]^3+", "[Bi(H2O)5(OH)]^2+", "Hexaaquabismuth(III) ion", "ionului hexaaquabismut(III)", "pKa = 1.58", "Very acidic cation hydrolysis easily precipitating basic salts.", "Hidroliză cationică foarte acidă ce precipită ușor săruri bazice."),
    ];
    for &(ion, conj, en, ro, pka, obs, ro_obs) in cation_hyd {
        b.push_static(
            Hydrolysis,
            &format!("Cation hydrolysis: {en}"),
            &format!("Hidroliza {ro}"),
            &[(ion, "aq"), ("H2O", "l")],
            &[(conj, "aq"), ("H3O^+", "aq")],
            true,
            &format!("Room temp, aqueous equilibrium ({pka})"),
            &format!("Temp. camerei, echilibru apos ({pka})"),
            obs,
            ro_obs,
        );
    }

    // 3E. Mutual (double) salt hydrolysis (irreversible gas + hydroxide precipitate)
    let double_hyd: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str)] = &[
        (
            "Aluminum chloride + Sodium carbonate (mutual hydrolysis)",
            "Clorură de aluminiu + Carbonat de sodiu (hidroliză reciprocă)",
            &[("AlCl3", "aq"), ("Na2CO3", "aq"), ("H2O", "l")],
            &[("Al(OH)3", "s"), ("CO2", "g"), ("NaCl", "aq")],
            "Instant vigorous CO2 fizz and voluminous white gelatinous Al(OH)3 (no Al2(CO3)3 forms).",
            "Efervescență viguroasă de CO2 și Al(OH)3 alb gelatinos voluminos (nu se formează Al2(CO3)3).",
        ),
        (
            "Aluminum chloride + Sodium bicarbonate (mutual hydrolysis)",
            "Clorură de aluminiu + Bicarbonat de sodiu (hidroliză reciprocă)",
            &[("AlCl3", "aq"), ("NaHCO3", "aq")],
            &[("Al(OH)3", "s"), ("CO2", "g"), ("NaCl", "aq")],
            "Rapid foaming CO2 release trapped in fluffy white Al(OH)3.",
            "Degajare rapidă cu spumare de CO2 prinsă în precipitat alb pufos de Al(OH)3.",
        ),
        (
            "Aluminum sulfate + Sodium bicarbonate (foam extinguisher)",
            "Sulfat de aluminiu + Bicarbonat de sodiu (stingător cu spumă)",
            &[("Al2(SO4)3", "aq"), ("NaHCO3", "aq")],
            &[("Al(OH)3", "s"), ("CO2", "g"), ("Na2SO4", "aq")],
            "Classic chemical foam fire-extinguisher reaction generating thick CO2/Al(OH)3 blanket.",
            "Reacția clasică a stingătorului cu spumă chimică generând strat dens de CO2 și Al(OH)3.",
        ),
        (
            "Aluminum sulfate + Sodium carbonate (mutual hydrolysis)",
            "Sulfat de aluminiu + Carbonat de sodiu (hidroliză reciprocă)",
            &[("Al2(SO4)3", "aq"), ("Na2CO3", "aq"), ("H2O", "l")],
            &[("Al(OH)3", "s"), ("CO2", "g"), ("Na2SO4", "aq")],
            "Brisk CO2 evolution and dense white flocculent Al(OH)3.",
            "Degajare vioaie de CO2 și precipitat alb floculent de Al(OH)3.",
        ),
        (
            "Aluminum chloride + Sodium sulfide (mutual hydrolysis)",
            "Clorură de aluminiu + Sulfură de sodiu (hidroliză reciprocă)",
            &[("AlCl3", "aq"), ("Na2S", "aq"), ("H2O", "l")],
            &[("Al(OH)3", "s"), ("H2S", "g"), ("NaCl", "aq")],
            "Precipitates white Al(OH)3 while liberating toxic H2S gas (Al2S3 cannot form in water).",
            "Precipită Al(OH)3 alb degajând H2S toxic (Al2S3 nu se poate forma în apă).",
        ),
        (
            "Aluminum sulfate + Sodium sulfide (mutual hydrolysis)",
            "Sulfat de aluminiu + Sulfură de sodiu (hidroliză reciprocă)",
            &[("Al2(SO4)3", "aq"), ("Na2S", "aq"), ("H2O", "l")],
            &[("Al(OH)3", "s"), ("H2S", "g"), ("Na2SO4", "aq")],
            "Complete double hydrolysis giving white hydroxide floc and H2S bubbles.",
            "Hidroliză dublă completă dând flocoane albe de hidroxid și bule de H2S.",
        ),
        (
            "Iron(III) chloride + Sodium carbonate (mutual hydrolysis)",
            "Clorură de fier(III) + Carbonat de sodiu (hidroliză reciprocă)",
            &[("FeCl3", "aq"), ("Na2CO3", "aq"), ("H2O", "l")],
            &[("Fe(OH)3", "s"), ("CO2", "g"), ("NaCl", "aq")],
            "Rust-brown Fe(OH)3 precipitates instantly with brisk CO2 effervescence.",
            "Precipită imediat Fe(OH)3 brun-ruginiu cu efervescență vioaie de CO2.",
        ),
        (
            "Iron(III) chloride + Sodium bicarbonate (mutual hydrolysis)",
            "Clorură de fier(III) + Bicarbonat de sodiu (hidroliză reciprocă)",
            &[("FeCl3", "aq"), ("NaHCO3", "aq")],
            &[("Fe(OH)3", "s"), ("CO2", "g"), ("NaCl", "aq")],
            "Foaming brown ferric hydroxide suspension evolves colorless CO2.",
            "Suspensie spumoasă brună de hidroxid feric cu degajare de CO2 incolor.",
        ),
        (
            "Iron(III) sulfate + Sodium carbonate (mutual hydrolysis)",
            "Sulfat de fier(III) + Carbonat de sodiu (hidroliză reciprocă)",
            &[("Fe2(SO4)3", "aq"), ("Na2CO3", "aq"), ("H2O", "l")],
            &[("Fe(OH)3", "s"), ("CO2", "g"), ("Na2SO4", "aq")],
            "Double hydrolysis yields reddish-brown Fe(OH)3 gel and CO2.",
            "Hidroliza dublă produce gel brun-roșcat de Fe(OH)3 și CO2.",
        ),
        (
            "Chromium(III) chloride + Sodium carbonate (mutual hydrolysis)",
            "Clorură de crom(III) + Carbonat de sodiu (hidroliză reciprocă)",
            &[("CrCl3", "aq"), ("Na2CO3", "aq"), ("H2O", "l")],
            &[("Cr(OH)3", "s"), ("CO2", "g"), ("NaCl", "aq")],
            "Gray-green gelatinous Cr(OH)3 precipitates with vigorous CO2 bubbling.",
            "Precipită Cr(OH)3 verde-cenușiu gelatinos cu barbotare viguroasă de CO2.",
        ),
        (
            "Chromium(III) chloride + Sodium sulfide (mutual hydrolysis)",
            "Clorură de crom(III) + Sulfură de sodiu (hidroliză reciprocă)",
            &[("CrCl3", "aq"), ("Na2S", "aq"), ("H2O", "l")],
            &[("Cr(OH)3", "s"), ("H2S", "g"), ("NaCl", "aq")],
            "Forms gray-green Cr(OH)3 and pungent H2S gas instead of Cr2S3.",
            "Formează Cr(OH)3 verde-cenușiu și H2S gazos înțepător în locul Cr2S3.",
        ),
        (
            "Chromium(III) sulfate + Sodium carbonate (mutual hydrolysis)",
            "Sulfat de crom(III) + Carbonat de sodiu (hidroliză reciprocă)",
            &[("Cr2(SO4)3", "aq"), ("Na2CO3", "aq"), ("H2O", "l")],
            &[("Cr(OH)3", "s"), ("CO2", "g"), ("Na2SO4", "aq")],
            "Mutual hydrolysis evolves CO2 while depositing green Cr(OH)3.",
            "Hidroliza reciprocă degajă CO2 depunând Cr(OH)3 verde.",
        ),
    ];
    for &(en, ro, r, p, obs, ro_obs) in double_hyd {
        b.push_static(
            Hydrolysis,
            en,
            ro,
            r,
            p,
            false,
            "Room temperature, aqueous (fume hood for H2S)",
            "Temperatura camerei, apos (nișă pentru H2S)",
            obs,
            ro_obs,
        );
    }
}

// ============================================================================
// 4. COMPLEXATION
// ============================================================================

fn gen_complexation(b: &mut Builder) {
    // 4A. Ionic coordination complex formations M^n+ + k L <=> [MLk]^q
    let ionic_cpx: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], bool, &str, &str, &str, &str)] = &[
        // Ammine complexes
        ("Tetraamminecopper(II) complex formation", "Formarea complexului tetraaminocupru(II)", &[("Cu^2+", "aq"), ("NH3", "aq")], &[("[Cu(NH3)4]^2+", "aq")], true, "Excess NH3(aq), room temp", "Exces NH3(aq), temp. camerei", "Pale sky-blue shifts dramatically to intense deep royal blue.", "Albastrul-cer pal virează spectaculos în albastru regal profund."),
        ("Diamminesilver(I) complex formation", "Formarea complexului diaminoargint(I)", &[("Ag^+", "aq"), ("NH3", "aq")], &[("[Ag(NH3)2]^+", "aq")], true, "Aqueous NH3, room temp", "NH3 apos, temp. camerei", "Linear colorless coordination complex (log Kf = 7.2).", "Complex liniar incolor foarte stabil (log Kf = 7.2)."),
        ("Tetraamminezinc(II) complex formation", "Formarea complexului tetraaminozinc(II)", &[("Zn^2+", "aq"), ("NH3", "aq")], &[("[Zn(NH3)4]^2+", "aq")], true, "Excess NH3(aq), room temp", "Exces NH3(aq), temp. camerei", "Colorless tetrahedral ammine complex (log Kf = 9.5).", "Complex tetraedric incolor (log Kf = 9.5)."),
        ("Tetraamminecadmium(II) complex formation", "Formarea complexului tetraaminocadmiu(II)", &[("Cd^2+", "aq"), ("NH3", "aq")], &[("[Cd(NH3)4]^2+", "aq")], true, "Excess NH3(aq), room temp", "Exces NH3(aq), temp. camerei", "Clear colorless ammine complex (log Kf = 7.1).", "Complex amoniacal limpede incolor (log Kf = 7.1)."),
        ("Hexaamminenickel(II) complex formation", "Formarea complexului hexaaminonichel(II)", &[("Ni^2+", "aq"), ("NH3", "aq")], &[("[Ni(NH3)6]^2+", "aq")], true, "Excess NH3(aq), room temp", "Exces NH3(aq), temp. camerei", "Emerald-green Ni2+ turns vivid violet-blue octahedral complex.", "Ni2+ verde-smarald virează în complex octaedric albastru-violet viu."),
        ("Hexaamminecobalt(II) complex formation", "Formarea complexului hexaaminocobalt(II)", &[("Co^2+", "aq"), ("NH3", "aq")], &[("[Co(NH3)6]^2+", "aq")], true, "Excess NH3(aq), air-free", "Exces NH3(aq), fără aer", "Rose-pink Co2+ turns straw-yellow (readily air-oxidized to brown-red Co(III)).", "Co2+ roz trece în galben-pai (se oxidează ușor în aer la Co(III))."),
        ("Hexaamminecobalt(III) complex formation", "Formarea complexului hexaaminocobalt(III)", &[("Co^3+", "aq"), ("NH3", "aq")], &[("[Co(NH3)6]^3+", "aq")], true, "Aqueous NH3, room temp", "NH3 apos, temp. camerei", "Classic Werner orange-yellow low-spin d6 inert complex (log Kf ~ 35).", "Complex clasic Werner galben-portocaliu inert cu spin jos (log Kf ~ 35)."),
        ("Hexaamminechromium(III) complex formation", "Formarea complexului hexaaminocrom(III)", &[("Cr^3+", "aq"), ("NH3", "aq")], &[("[Cr(NH3)6]^3+", "aq")], true, "Liquid NH3 / catalytic amide", "NH3 lichid / catalizator amidă", "Forms bright yellow octahedral Cr(III) ammine ion.", "Formează ionul octaedric galben strălucitor de Cr(III)."),
        ("Tetraammineplatinum(II) complex formation", "Formarea complexului tetraaminoplatină(II)", &[("Pt^2+", "aq"), ("NH3", "aq")], &[("[Pt(NH3)4]^2+", "aq")], true, "Warm excess NH3(aq)", "Exces NH3(aq) cald", "Square-planar colorless Pt(II) coordination cation.", "Cation coordinativ plan-pătratic incolor de Pt(II)."),
        ("Tetraamminepalladium(II) complex formation", "Formarea complexului tetraaminopaladiu(II)", &[("Pd^2+", "aq"), ("NH3", "aq")], &[("[Pd(NH3)4]^2+", "aq")], true, "Excess NH3(aq), room temp", "Exces NH3(aq), temp. camerei", "Amber Pd(II) decolorizes into stable square-planar ammine.", "Pd(II) chihlimbar se decolorează formând complex plan-pătratic stabil."),
        ("Tetraamminemercury(II) complex formation", "Formarea complexului tetraaminomercur(II)", &[("Hg^2+", "aq"), ("NH3", "aq")], &[("[Hg(NH3)4]^2+", "aq")], true, "Conc. NH3/NH4+ buffer", "Tampon NH3/NH4+ conc.", "Very stable colorless Hg(II) ammine complex (log Kf = 19.3).", "Complex amoniacal incolor foarte stabil al Hg(II) (log Kf = 19.3)."),
        ("Diamminecopper(I) complex formation", "Formarea complexului diaminocupru(I)", &[("Cu^+", "aq"), ("NH3", "aq")], &[("[Cu(NH3)2]^+", "aq")], true, "Anaerobic aqueous NH3", "NH3 apos anaerob", "Colorless linear complex that rapidly absorbs O2 turning blue.", "Complex liniar incolor ce absoarbe rapid O2 devenind albastru."),
        // Cyano complexes
        ("Hexacyanoferrate(II) (ferrocyanide) formation", "Formarea hexacianoferatului(II) (ferocianură)", &[("Fe^2+", "aq"), ("CN^-", "aq")], &[("[Fe(CN)6]^4-", "aq")], true, "Excess CN-, air-free, hood", "Exces CN-, fără aer, nișă", "Ultra-stable lemon-yellow low-spin complex (log Kf = 35).", "Complex cu spin jos galben-lămâie ultrastabil (log Kf = 35)."),
        ("Hexacyanoferrate(III) (ferricyanide) formation", "Formarea hexacianoferatului(III) (fericianură)", &[("Fe^3+", "aq"), ("CN^-", "aq")], &[("[Fe(CN)6]^3-", "aq")], true, "Excess CN-, hood", "Exces CN-, nișă", "Rich orange-red octahedral cyano complex (log Kf = 42).", "Complex ciano octaedric roșu-portocaliu intens (log Kf = 42)."),
        ("Dicyanoargentate(I) complex formation", "Formarea dicianoargentatului(I)", &[("Ag^+", "aq"), ("CN^-", "aq")], &[("[Ag(CN)2]^-", "aq")], true, "Excess CN-, electroplating bath, hood", "Exces CN-, baie galvanizare, nișă", "Exceptionally stable colorless linear complex (log Kf = 20.5).", "Complex liniar incolor excepțional de stabil (log Kf = 20.5)."),
        ("Dicyanoaurate(I) complex formation", "Formarea dicianoauratului(I)", &[("Au^+", "aq"), ("CN^-", "aq")], &[("[Au(CN)2]^-", "aq")], true, "Alkaline CN-, gold leaching, hood", "CN- alcalin, leșiere aur, nișă", "Ultra-high stability (log Kf = 38.3) enables gold extraction.", "Stabilitate excepțională (log Kf = 38.3) ce permite extracția aurului."),
        ("Tetracyanoaurate(III) complex formation", "Formarea tetracianoauratului(III)", &[("Au^3+", "aq"), ("CN^-", "aq")], &[("[Au(CN)4]^-", "aq")], true, "Aqueous CN-, hood", "CN- apos, nișă", "Colorless square-planar Au(III) cyano anion.", "Anion ciano plan-pătratic incolor de Au(III)."),
        ("Tetracyanocuprate(I) complex formation", "Formarea tetracianocupratului(I)", &[("Cu^+", "aq"), ("CN^-", "aq")], &[("[Cu(CN)4]^3-", "aq")], true, "Excess CN-, hood", "Exces CN-, nișă", "Colorless tetrahedral complex so stable it prevents Cu2S precipitation.", "Complex tetraedric incolor atât de stabil încât împiedică precipitarea Cu2S."),
        ("Tetracyanozincate(II) complex formation", "Formarea tetracianozincatului(II)", &[("Zn^2+", "aq"), ("CN^-", "aq")], &[("[Zn(CN)4]^2-", "aq")], true, "Excess CN-, hood", "Exces CN-, nișă", "Colorless tetrahedral complex used in bright zinc plating.", "Complex tetraedric incolor folosit în zincarea galvanică."),
        ("Tetracyanocadmate(II) complex formation", "Formarea tetracianocadmatului(II)", &[("Cd^2+", "aq"), ("CN^-", "aq")], &[("[Cd(CN)4]^2-", "aq")], true, "Excess CN-, hood", "Exces CN-, nișă", "Colorless complex (log Kf = 18.8) still weak enough to precipitate CdS.", "Complex incolor (log Kf = 18.8) ce permite separarea Cd de Cu cu H2S."),
        ("Tetracyanomercurate(II) complex formation", "Formarea tetracianomercuratului(II)", &[("Hg^2+", "aq"), ("CN^-", "aq")], &[("[Hg(CN)4]^2-", "aq")], true, "Excess CN-, hood", "Exces CN-, nișă", "Ultra-stable colorless mercury cyano complex (log Kf = 41.5).", "Complex ciano incolor ultrastabil al mercurului (log Kf = 41.5)."),
        ("Tetracyanonickelate(II) complex formation", "Formarea tetracianonichelatului(II)", &[("Ni^2+", "aq"), ("CN^-", "aq")], &[("[Ni(CN)4]^2-", "aq")], true, "Excess CN-, hood", "Exces CN-, nișă", "Green Ni2+ shifts to diamagnetic bright yellow square-planar complex.", "Ni2+ verde virează în complex plan-pătratic diamagnetic galben viu."),
        ("Hexacyanocobaltate(III) complex formation", "Formarea hexacianocobaltatului(III)", &[("Co^3+", "aq"), ("CN^-", "aq")], &[("[Co(CN)6]^3-", "aq")], true, "Excess CN-, hood", "Exces CN-, nișă", "Pale yellow exceptionally stable low-spin complex (log Kf ~ 64).", "Complex galben pal cu spin jos excepțional de stabil (log Kf ~ 64)."),
        ("Hexacyanochromate(III) complex formation", "Formarea hexacianocromatului(III)", &[("Cr^3+", "aq"), ("CN^-", "aq")], &[("[Cr(CN)6]^3-", "aq")], true, "Warm excess CN-, hood", "Exces CN- cald, nișă", "Pale yellow octahedral chromium(III) cyano anion.", "Anion ciano octaedric galben pal de crom(III)."),
        ("Tetracyanoplatinate(II) complex formation", "Formarea tetracianoplatinatului(II)", &[("Pt^2+", "aq"), ("CN^-", "aq")], &[("[Pt(CN)4]^2-", "aq")], true, "Aqueous CN-, hood", "CN- apos, nișă", "Square-planar complex famous for fluorescent solid-state salts.", "Complex plan-pătratic renumit pentru sărurile sale fluorescente."),
        // Hydroxo complexes
        ("Tetrahydroxoaluminate(III) formation", "Formarea tetrahidroxoaluminatului(III)", &[("Al^3+", "aq"), ("OH^-", "aq")], &[("[Al(OH)4]^-", "aq")], true, "Excess strong base (pH > 12)", "Exces bază tare (pH > 12)", "Clear colorless aluminate ion (key species in the Bayer process).", "Ion aluminat limpede incolor (specie cheie în procedeul Bayer)."),
        ("Tetrahydroxozincate(II) formation", "Formarea tetrahidroxozincatului(II)", &[("Zn^2+", "aq"), ("OH^-", "aq")], &[("[Zn(OH)4]^2-", "aq")], true, "Excess strong base (pH > 13)", "Exces bază tare (pH > 13)", "Clear colorless amphoteric zincate ion (log Kf = 15.5).", "Ion zincat amfoter limpede incolor (log Kf = 15.5)."),
        ("Tetrahydroxoplumbate(II) formation", "Formarea tetrahidroxoplumbatului(II)", &[("Pb^2+", "aq"), ("OH^-", "aq")], &[("[Pb(OH)4]^2-", "aq")], true, "Excess conc. NaOH/KOH", "Exces NaOH/KOH conc.", "Clear colorless plumbite ion formed by amphoteric Pb(II).", "Ion plumbit limpede incolor format de Pb(II) amfoter."),
        ("Tetrahydroxostannate(II) (stannite) formation", "Formarea tetrahidroxostanatului(II) (stanit)", &[("Sn^2+", "aq"), ("OH^-", "aq")], &[("[Sn(OH)4]^2-", "aq")], true, "Excess strong alkali", "Exces bază tare", "Colorless powerful alkaline reductant used in Bi(III) tests.", "Reducător alcalin puternic incolor folosit în testul pentru Bi(III)."),
        ("Hexahydroxostannate(IV) formation", "Formarea hexahidroxostanatului(IV)", &[("Sn^4+", "aq"), ("OH^-", "aq")], &[("[Sn(OH)6]^2-", "aq")], true, "Excess strong alkali", "Exces bază tare", "Clear colorless octahedral stannate(IV) anion.", "Anion stanat(IV) octaedric limpede incolor."),
        ("Tetrahydroxochromate(III) (chromite) formation", "Formarea tetrahidroxocromatului(III) (cromit)", &[("Cr^3+", "aq"), ("OH^-", "aq")], &[("[Cr(OH)4]^-", "aq")], true, "Excess strong alkali", "Exces bază tare", "Gray-green Cr(OH)3 clears into vivid emerald-green chromite solution.", "Cr(OH)3 verde-cenușiu trece într-o soluție verde-smarald viu de cromit."),
        ("Tetrahydroxoberyllate(II) formation", "Formarea tetrahidroxoberilatului(II)", &[("Be^2+", "aq"), ("OH^-", "aq")], &[("[Be(OH)4]^2-", "aq")], true, "Excess strong alkali", "Exces bază tare", "Amphoteric beryllium forms clear colorless beryllate ion.", "Beriliul amfoter formează ion berilat limpede incolor."),
        ("Tetrahydroxogallate(III) formation", "Formarea tetrahidroxogalatului(III)", &[("Ga^3+", "aq"), ("OH^-", "aq")], &[("[Ga(OH)4]^-", "aq")], true, "Excess strong alkali", "Exces bază tare", "Clear colorless amphoteric gallate(III) ion.", "Ion galat(III) amfoter limpede incolor."),
        ("Tetrahydroxocuprate(II) formation", "Formarea tetrahidroxocupratului(II)", &[("Cu^2+", "aq"), ("OH^-", "aq")], &[("[Cu(OH)4]^2-", "aq")], true, "Hot conc. NaOH (>5 M)", "NaOH conc. fierbinte (>5 M)", "Deep royal-blue cuprate(II) solution in very concentrated alkali.", "Soluție albastru regal profund de cuprat(II) în bază foarte concentrată."),
        // Halido & polyhalide complexes
        ("Tetrachlorocuprate(II) formation", "Formarea tetraclorocupratului(II)", &[("Cu^2+", "aq"), ("Cl^-", "aq")], &[("[CuCl4]^2-", "aq")], true, "Conc. HCl or saturated NaCl", "HCl conc. sau NaCl saturat", "Sky-blue Cu2+ turns vivid chartreuse yellow-green.", "Cu2+ albastru-cer virează în verde-gălbui aprins."),
        ("Tetrabromocuprate(II) formation", "Formarea tetrabromocupratului(II)", &[("Cu^2+", "aq"), ("Br^-", "aq")], &[("[CuBr4]^2-", "aq")], true, "Conc. HBr / LiBr", "HBr / LiBr conc.", "Blue solution darkens intensely to deep burgundy-brown.", "Soluția albastră se închide intens la brun-vișiniu profund."),
        ("Tetrachlorocobaltate(II) formation", "Formarea tetraclorocobaltatului(II)", &[("Co^2+", "aq"), ("Cl^-", "aq")], &[("[CoCl4]^2-", "aq")], true, "Conc. HCl or heating", "HCl conc. sau încălzire", "Rose-pink octahedral Co(II) turns intense cobalt-blue tetrahedral ion.", "Co(II) octaedric roz virează în ion tetraedric albastru-cobalt intens."),
        ("Tetrachloroferrate(III) formation", "Formarea tetracloroferatului(III)", &[("Fe^3+", "aq"), ("Cl^-", "aq")], &[("[FeCl4]^-", "aq")], true, "Conc. HCl, room temp", "HCl conc., temp. camerei", "Forms bright canary-yellow tetrahedral chloro complex.", "Formează complex cloro tetraedric galben-canar strălucitor."),
        ("Hexafluoroferrate(III) masking complex", "Formarea complexului de mascare hexafluoroferat(III)", &[("Fe^3+", "aq"), ("F^-", "aq")], &[("[FeF6]^3-", "aq")], true, "Excess F-(aq), room temp", "Exces F-(aq), temp. camerei", "Yellow/blood-red Fe(III) solutions turn completely colorless (log Kf = 16).", "Soluțiile galbene/roșii de Fe(III) devin complet incolore (log Kf = 16)."),
        ("Hexafluoroaluminate(III) (cryolite ion) formation", "Formarea hexafluoroaluminatului(III) (ion criolit)", &[("Al^3+", "aq"), ("F^-", "aq")], &[("[AlF6]^3-", "aq")], true, "Excess F-(aq), room temp", "Exces F-(aq), temp. camerei", "Exceptionally stable colorless fluoro complex (log Kf = 20).", "Complex fluoro incolor excepțional de stabil (log Kf = 20)."),
        ("Tetraiodomercurate(II) (Nessler ion) formation", "Formarea tetraiodomercuratului(II) (ion Nessler)", &[("Hg^2+", "aq"), ("I^-", "aq")], &[("[HgI4]^2-", "aq")], true, "Excess KI(aq), room temp", "Exces KI(aq), temp. camerei", "Ultra-stable colorless-to-pale-yellow Nessler ion (log Kf = 29.8).", "Ion Nessler incolor spre galben pal ultrastabil (log Kf = 29.8)."),
        ("Tetrachloromercurate(II) formation", "Formarea tetracloromercuratului(II)", &[("Hg^2+", "aq"), ("Cl^-", "aq")], &[("[HgCl4]^2-", "aq")], true, "Excess Cl-(aq), room temp", "Exces Cl-(aq), temp. camerei", "Clear colorless chloro complex (log Kf = 15.1).", "Complex cloro limpede incolor (log Kf = 15.1)."),
        ("Tetrabromomercurate(II) formation", "Formarea tetrabromomercuratului(II)", &[("Hg^2+", "aq"), ("Br^-", "aq")], &[("[HgBr4]^2-", "aq")], true, "Excess Br-(aq), room temp", "Exces Br-(aq), temp. camerei", "Stable colorless tetrahedral Hg(II) bromo complex (log Kf = 21.0).", "Complex bromo tetraedric incolor stabil al Hg(II) (log Kf = 21.0)."),
        ("Tetrachloroaurate(III) formation", "Formarea tetracloroauratului(III)", &[("Au^3+", "aq"), ("Cl^-", "aq")], &[("[AuCl4]^-", "aq")], true, "Acidic Cl-(aq), room temp", "Cl-(aq) acid, temp. camerei", "Bright golden-yellow square-planar gold(III) complex.", "Complex plan-pătratic galben-auriu strălucitor de aur(III)."),
        ("Tetrabromoaurate(III) formation", "Formarea tetrabromoauratului(III)", &[("Au^3+", "aq"), ("Br^-", "aq")], &[("[AuBr4]^-", "aq")], true, "Acidic Br-(aq), room temp", "Br-(aq) acid, temp. camerei", "Deep blood-red square-planar gold(III) bromo complex.", "Complex bromo plan-pătratic roșu-sângeriu intens de aur(III)."),
        ("Hexachloroplatinate(IV) formation", "Formarea hexacloroplatinatului(IV)", &[("Pt^4+", "aq"), ("Cl^-", "aq")], &[("[PtCl6]^2-", "aq")], true, "Conc. HCl, room temp", "HCl conc., temp. camerei", "Orange-red inert octahedral Pt(IV) chloro anion.", "Anion cloro octaedric inert roșu-portocaliu de Pt(IV)."),
        ("Tetrachloroplatinate(II) formation", "Formarea tetracloroplatinatului(II)", &[("Pt^2+", "aq"), ("Cl^-", "aq")], &[("[PtCl4]^2-", "aq")], true, "Acidic Cl-(aq), room temp", "Cl-(aq) acid, temp. camerei", "Reddish-brown square-planar Pt(II) precursor to cisplatin.", "Complex plan-pătratic brun-roșcat de Pt(II), precursor al cisplatinei."),
        ("Tetrachloropalladate(II) formation", "Formarea tetracloropaladatului(II)", &[("Pd^2+", "aq"), ("Cl^-", "aq")], &[("[PdCl4]^2-", "aq")], true, "Acidic Cl-(aq), room temp", "Cl-(aq) acid, temp. camerei", "Rich reddish-brown square-planar Wacker catalyst complex.", "Complex plan-pătratic brun-roșcat intens (catalizator Wacker)."),
        ("Hexachlorostannate(IV) formation", "Formarea hexaclorostanatului(IV)", &[("Sn^4+", "aq"), ("Cl^-", "aq")], &[("[SnCl6]^2-", "aq")], true, "Conc. HCl, room temp", "HCl conc., temp. camerei", "Colorless octahedral Sn(IV) chloro complex suppressing hydrolysis.", "Complex cloro octaedric incolor de Sn(IV) ce suprimă hidroliza."),
        ("Hexafluorosilicate(IV) formation", "Formarea hexafluorosilicatului(IV)", &[("SiF4", "g"), ("F^-", "aq")], &[("[SiF6]^2-", "aq")], true, "Aqueous HF/F-, PTFE vessel", "HF/F- apos, vas PTFE", "Clear colorless octahedral fluorosilicate anion.", "Anion fluorosilicat octaedric limpede incolor."),
        ("Tetrafluoroborate formation", "Formarea tetrafluoroboratului", &[("BF3", "g"), ("F^-", "aq")], &[("[BF4]^-", "aq")], true, "Aqueous F-, room temp", "F- apos, temp. camerei", "Weakly coordinating tetrahedral anion used in ionic liquids.", "Anion tetraedric slab coordinant folosit în lichide ionice."),
        ("Hexafluorophosphate formation", "Formarea hexafluorofosfatului", &[("PF5", "g"), ("F^-", "aq")], &[("[PF6]^-", "aq")], true, "Anhydrous HF/F-", "HF/F- anhidru", "Key non-coordinating electrolyte anion in Li-ion batteries.", "Anion electrolit necoordinant cheie în bateriile Li-ion."),
        ("Tetraiodobismuthate(III) formation", "Formarea tetraiodobismutatului(III)", &[("Bi^3+", "aq"), ("I^-", "aq")], &[("[BiI4]^-", "aq")], true, "Excess KI, dilute HNO3", "Exces KI, HNO3 diluat", "Black BiI3 dissolves into striking bright orange-red solution.", "BiI3 negru se dizolvă într-o soluție roșu-portocalie intensă."),
        ("Tetraiodocadmate(II) formation", "Formarea tetraiodocadmatului(II)", &[("Cd^2+", "aq"), ("I^-", "aq")], &[("[CdI4]^2-", "aq")], true, "Excess KI, room temp", "Exces KI, temp. camerei", "Clear colorless tetrahedral complex (log Kf = 6.1).", "Complex tetraedric limpede incolor (log Kf = 6.1)."),
        ("Tetrachlorozincate(II) formation", "Formarea tetraclorozincatului(II)", &[("Zn^2+", "aq"), ("Cl^-", "aq")], &[("[ZnCl4]^2-", "aq")], true, "Conc. HCl/LiCl", "HCl/LiCl conc.", "Colorless tetrahedral chloro complex in concentrated chloride.", "Complex cloro tetraedric incolor în clorură concentrată."),
        ("Triiodide ion formation (Lugol solution)", "Formarea ionului triiodură (soluție Lugol)", &[("I2", "s"), ("I^-", "aq")], &[("I3^-", "aq")], true, "Room temperature, aqueous", "Temperatura camerei, apos", "Insoluble dark I2 dissolves readily into deep amber-brown Lugol solution.", "Iodul solid insolubil se dizolvă ușor în soluție Lugol brun-chihlimbar intens."),
        ("Tribromide ion formation", "Formarea ionului tribromură", &[("Br2", "l"), ("Br^-", "aq")], &[("Br3^-", "aq")], true, "Room temperature, aqueous", "Temperatura camerei, apos", "Increases bromine solubility giving intense red-orange liquid.", "Crește solubilitatea bromului dând lichid roșu-portocaliu intens."),
        ("Dichloroiodate(I) formation", "Formarea dicloroiodatului(I)", &[("ICl", "l"), ("Cl^-", "aq")], &[("[ICl2]^-", "aq")], true, "Conc. HCl, room temp", "HCl conc., temp. camerei", "Linear yellow polyhalide complex ion.", "Ion complex polihalogenură liniar galben."),
        // Thiocyanato, Thiosulfato, Oxalato, Nitrito, Sulfito, Carbonato, Aqua
        ("Monothiocyanatoiron(III) blood-red complex", "Formarea complexului roșu-sângeriu tiocianatofier(III)", &[("Fe^3+", "aq"), ("SCN^-", "aq")], &[("[Fe(SCN)]^2+", "aq")], true, "Room temp, weakly acidic", "Temp. camerei, slab acid", "Ultra-sensitive analytical test turning unmistakable deep blood-red.", "Test analitic ultrasensibil ce virează în roșu-sângeriu intens inconfundabil."),
        ("Dithiocyanatoiron(III) complex formation", "Formarea complexului ditiocianatofier(III)", &[("Fe^3+", "aq"), ("SCN^-", "aq")], &[("[Fe(SCN)2]^+", "aq")], true, "Higher SCN- concentration", "Concentrație mai mare de SCN-", "Deep crimson-red complex ion.", "Ion complex roșu-carmin profund."),
        ("Hexathiocyanatoferrate(III) complex formation", "Formarea hexatiocianatoferatului(III)", &[("Fe^3+", "aq"), ("SCN^-", "aq")], &[("[Fe(SCN)6]^3-", "aq")], true, "Large excess SCN-(aq)", "Exces mare de SCN-(aq)", "Intensely opaque blood-red octahedral complex.", "Complex octaedric roșu-sângeriu intens opac."),
        ("Tetrathiocyanatocobaltate(II) (Vogel blue test)", "Formarea tetratiocianatocobaltatului(II) (testul Vogel)", &[("Co^2+", "aq"), ("SCN^-", "aq")], &[("[Co(SCN)4]^2-", "aq")], true, "Excess SCN-, acetone/amyl alcohol layer", "Exces SCN-, strat acetonă/alcool amilic", "Pink Co2+ shifts to brilliant sapphire-blue (extracts into organic layer).", "Co2+ roz virează în albastru-safir strălucitor (extractibil în strat organic)."),
        ("Tetrathiocyanatomercurate(II) formation", "Formarea tetratiocianatomercuratului(II)", &[("Hg^2+", "aq"), ("SCN^-", "aq")], &[("[Hg(SCN)4]^2-", "aq")], true, "Excess SCN-(aq)", "Exces SCN-(aq)", "Colorless complex (log Kf = 21.2) used to precipitate Co[Hg(SCN)4].", "Complex incolor (log Kf = 21.2) folosit la precipitarea Co[Hg(SCN)4]."),
        ("Dithiosulfatoargentate(I) (photo fixer ion)", "Formarea ditiosulfatoargentatului(I) (ion fixator foto)", &[("Ag^+", "aq"), ("S2O3^2-", "aq")], &[("[Ag(S2O3)2]^3-", "aq")], true, "Aqueous Na2S2O3, room temp", "Na2S2O3 apos, temp. camerei", "Highly stable colorless linear complex (log Kf = 13.5).", "Complex liniar incolor foarte stabil (log Kf = 13.5)."),
        ("Dithiosulfatoaurate(I) (cyanide-free gold leach)", "Formarea ditiosulfatoauratului(I) (leșiere fără cianură)", &[("Au^+", "aq"), ("S2O3^2-", "aq")], &[("[Au(S2O3)2]^3-", "aq")], true, "Ammoniacal thiosulfate bath", "Baie amoniacală de tiosulfat", "Eco-friendly non-cyanide gold complex (log Kf = 26).", "Complex ecologic de aur fără cianură (log Kf = 26)."),
        ("Trioxalatoferrate(III) (ferrioxalate actinometer)", "Formarea trioxalatoferatului(III) (actinometru ferioxalat)", &[("Fe^3+", "aq"), ("C2O4^2-", "aq")], &[("[Fe(C2O4)3]^3-", "aq")], true, "Room temp, protect from bright light", "Temp. camerei, ferit de lumină puternică", "Forms bright emerald-green photosensitive complex (log Kf = 20.2).", "Formează complex fotosensibil verde-smarald viu (log Kf = 20.2)."),
        ("Trioxalatochromate(III) formation", "Formarea trioxalatocromatului(III)", &[("Cr^3+", "aq"), ("C2O4^2-", "aq")], &[("[Cr(C2O4)3]^3-", "aq")], true, "Warm aqueous oxalate", "Oxalat apos cald", "Deep dichroic violet-blue/green octahedral chelate.", "Chelat octaedric dicroic albastru-violet/verde intens."),
        ("Trioxalatoaluminate(III) formation", "Formarea trioxalatoaluminatului(III)", &[("Al^3+", "aq"), ("C2O4^2-", "aq")], &[("[Al(C2O4)3]^3-", "aq")], true, "Aqueous oxalate, room temp", "Oxalat apos, temp. camerei", "Colorless tris-chelate masking aluminum ions (log Kf = 16.3).", "Tris-chelat incolor ce maschează ionii de aluminiu (log Kf = 16.3)."),
        ("Dioxalatocuprate(II) formation", "Formarea dioxalatocupratului(II)", &[("Cu^2+", "aq"), ("C2O4^2-", "aq")], &[("[Cu(C2O4)2]^2-", "aq")], true, "Excess aqueous oxalate", "Exces de oxalat apos", "Pale blue CuC2O4 clears into deep turquoise-blue chelate.", "CuC2O4 albastru pal se dizolvă în chelat albastru-turcoaz intens."),
        ("Hexanitrocobaltate(III) formation", "Formarea hexanitrocobaltatului(III)", &[("Co^3+", "aq"), ("NO2^-", "aq")], &[("[Co(NO2)6]^3-", "aq")], true, "Weakly acidic nitrite", "Azotit slab acid", "Yellow-orange anion used to precipitate yellow K3[Co(NO2)6].", "Anion galben-portocaliu folosit la precipitarea K3[Co(NO2)6] galben."),
        ("Disulfitoargentate(I) formation", "Formarea disulfitoargentatului(I)", &[("Ag^+", "aq"), ("SO3^2-", "aq")], &[("[Ag(SO3)2]^3-", "aq")], true, "Excess aqueous sulfite", "Exces de sulfit apos", "Clear colorless sulfito complex (log Kf = 8.7).", "Complex sulfit limpede incolor (log Kf = 8.7)."),
        ("Uranyl tricarbonate complex formation", "Formarea complexului tricarbonatouranil", &[("UO2^2+", "aq"), ("CO3^2-", "aq")], &[("[UO2(CO3)3]^4-", "aq")], true, "Alkaline carbonate leaching", "Leșiere alcalină cu carbonat", "Bright yellow-green fluorescent complex enabling carbonate uranium leaching.", "Complex galben-verzui fluorescent ce permite leșierea carbonatică a uraniului."),
        ("Hexaaquacopper(II) hydration complex", "Formarea complexului hexaaquacupru(II)", &[("Cu^2+", "aq"), ("H2O", "l")], &[("[Cu(H2O)6]^2+", "aq")], true, "Room temperature, aqueous", "Temperatura camerei, apos", "Jahn-Teller distorted octahedral complex giving sky-blue copper salts.", "Complex octaedric distorsionat Jahn-Teller ce dă albastrul-cer al sărurilor de cupru."),
        ("Hexaaquacobalt(II) hydration complex", "Formarea complexului hexaaquacobalt(II)", &[("Co^2+", "aq"), ("H2O", "l")], &[("[Co(H2O)6]^2+", "aq")], true, "Room temperature, aqueous", "Temperatura camerei, apos", "Characteristic rose-pink octahedral aqueous cobalt(II) ion.", "Ion octaedric apos de cobalt(II) de culoare roz-trandafiriu caracteristică."),
        ("Hexaaquanickel(II) hydration complex", "Formarea complexului hexaaquanichel(II)", &[("Ni^2+", "aq"), ("H2O", "l")], &[("[Ni(H2O)6]^2+", "aq")], true, "Room temperature, aqueous", "Temperatura camerei, apos", "Bright emerald-green octahedral aqua ion.", "Ion acva octaedric verde-smarald strălucitor."),
        ("Hexaaquachromium(III) hydration complex", "Formarea complexului hexaaquacrom(III)", &[("Cr^3+", "aq"), ("H2O", "l")], &[("[Cr(H2O)6]^3+", "aq")], true, "Room temperature, aqueous", "Temperatura camerei, apos", "Violet-purple octahedral d3 chromium(III) aqua ion.", "Ion acva octaedric violet-purpuriu de crom(III)."),
        ("Hexaaquatitanium(III) hydration complex", "Formarea complexului hexaaquatitan(III)", &[("Ti^3+", "aq"), ("H2O", "l")], &[("[Ti(H2O)6]^3+", "aq")], true, "Air-free acidic aqueous", "Apos acid fără aer", "Classic d1 crystal-field showcase with vivid purple-violet color.", "Exemplu clasic d1 din teoria câmpului cristalin, de culoare violet aprins."),
        ("Hexaaquavanadium(III) hydration complex", "Formarea complexului hexaaquavanadiu(III)", &[("V^3+", "aq"), ("H2O", "l")], &[("[V(H2O)6]^3+", "aq")], true, "Air-free acidic aqueous", "Apos acid fără aer", "Rich blue-green vanadium(III) octahedral aqua ion.", "Ion acva octaedric verde-albăstrui intens de vanadiu(III)."),
    ];
    for &(en, ro, r, p, rev, cond, ro_cond, obs, ro_obs) in ionic_cpx {
        b.push_static(Complexation, en, ro, r, p, rev, cond, ro_cond, obs, ro_obs);
    }

    // 4B. Ligand-exchange equilibria
    let ligand_exch: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        (
            "Ligand exchange: [Cu(H2O)6]^2+ + NH3",
            "Schimb de liganzi: [Cu(H2O)6]^2+ + NH3",
            &[("[Cu(H2O)6]^2+", "aq"), ("NH3", "aq")],
            &[("[Cu(NH3)4(H2O)2]^2+", "aq"), ("H2O", "l")],
            "Excess NH3(aq), room temp",
            "Exces NH3(aq), temp. camerei",
            "Pale blue aqua ion converts to intense sapphire-blue tetraamminediaqua ion.",
            "Ionul acva albastru pal trece în ionul albastru-safir intens tetraaminodiacva.",
        ),
        (
            "Ligand exchange: [Cu(H2O)6]^2+ + Cl-",
            "Schimb de liganzi: [Cu(H2O)6]^2+ + Cl-",
            &[("[Cu(H2O)6]^2+", "aq"), ("Cl^-", "aq")],
            &[("[CuCl4]^2-", "aq"), ("H2O", "l")],
            "Conc. HCl, room temp",
            "HCl conc., temp. camerei",
            "Octahedral blue ion shifts to tetrahedral yellow-green tetrachlorocuprate.",
            "Ionul octaedric albastru trece în tetraclorocuprat tetraedric verde-gălbui.",
        ),
        (
            "Thermochromic equilibrium: [Co(H2O)6]^2+ + Cl-",
            "Echilibru termocrom: [Co(H2O)6]^2+ + Cl-",
            &[("[Co(H2O)6]^2+", "aq"), ("Cl^-", "aq")],
            &[("[CoCl4]^2-", "aq"), ("H2O", "l")],
            "Warming shifts right (blue); cooling shifts left (pink)",
            "Încălzirea deplasează spre dreapta (albastru); răcirea spre stânga (roz)",
            "Classic endothermic Le Chatelier color flip between pink and royal blue.",
            "Viraj clasic endoterm Le Chatelier între roz și albastru regal.",
        ),
        (
            "Ligand exchange: [Co(H2O)6]^2+ + SCN-",
            "Schimb de liganzi: [Co(H2O)6]^2+ + SCN-",
            &[("[Co(H2O)6]^2+", "aq"), ("SCN^-", "aq")],
            &[("[Co(SCN)4]^2-", "aq"), ("H2O", "l")],
            "Excess SCN-, room temp",
            "Exces SCN-, temp. camerei",
            "Pink aqua cobalt shifts sharply to electric cobalt-blue thiocyanato complex.",
            "Cobaltul acva roz virează net în complexul tiocianato albastru-cobalt electric.",
        ),
        (
            "Ligand exchange: [Ni(H2O)6]^2+ + NH3",
            "Schimb de liganzi: [Ni(H2O)6]^2+ + NH3",
            &[("[Ni(H2O)6]^2+", "aq"), ("NH3", "aq")],
            &[("[Ni(NH3)6]^2+", "aq"), ("H2O", "l")],
            "Excess NH3(aq), room temp",
            "Exces NH3(aq), temp. camerei",
            "Emerald-green shifts smoothly to deep blue-violet as stronger-field NH3 binds.",
            "Verde-smarald virează lin în albastru-violet profund la coordinarea NH3.",
        ),
        (
            "Ligand exchange: [Ni(H2O)6]^2+ + CN-",
            "Schimb de liganzi: [Ni(H2O)6]^2+ + CN-",
            &[("[Ni(H2O)6]^2+", "aq"), ("CN^-", "aq")],
            &[("[Ni(CN)4]^2-", "aq"), ("H2O", "l")],
            "Excess CN-, fume hood",
            "Exces CN-, nișă",
            "Green octahedral aqua ion transforms into bright yellow square-planar ion.",
            "Ionul acva octaedric verde se transformă în ion plan-pătratic galben viu.",
        ),
        (
            "Ligand exchange: [Fe(H2O)6]^3+ + SCN-",
            "Schimb de liganzi: [Fe(H2O)6]^3+ + SCN-",
            &[("[Fe(H2O)6]^3+", "aq"), ("SCN^-", "aq")],
            &[("[Fe(H2O)5(SCN)]^2+", "aq"), ("H2O", "l")],
            "Room temperature, acidic aqueous",
            "Temperatura camerei, apos acid",
            "Pale yellow solution turns dramatic blood-red instantaneously.",
            "Soluția galben pal devine instantaneu roșu-sângeriu dramatic.",
        ),
        (
            "Fluoride masking of [Fe(H2O)5(SCN)]^2+",
            "Mascarea cu fluorură a complexului [Fe(H2O)5(SCN)]^2+",
            &[("[Fe(H2O)5(SCN)]^2+", "aq"), ("F^-", "aq")],
            &[("[FeF6]^3-", "aq"), ("SCN^-", "aq"), ("H2O", "l")],
            "Add NaF(aq), room temp",
            "Adaos de NaF(aq), temp. camerei",
            "Blood-red iron thiocyanate bleaches completely colorless as [FeF6]3- wins.",
            "Tiocianatul de fier roșu-sângeriu se decolorează complet prin formarea [FeF6]3-.",
        ),
        (
            "Brown-ring complex formation: [Fe(H2O)6]^2+ + NO",
            "Formarea complexului inelului brun: [Fe(H2O)6]^2+ + NO",
            &[("[Fe(H2O)6]^2+", "aq"), ("NO", "g")],
            &[("[Fe(H2O)5(NO)]^2+", "aq"), ("H2O", "l")],
            "Cold layer interface, nitrate test",
            "Interfață rece de straturi, test azotați",
            "Forms the unmistakable dark chocolate-brown ring at the H2SO4/FeSO4 boundary.",
            "Formează inelul inconfundabil brun-ciocolatiu închis la limita straturilor.",
        ),
        (
            "Ligand exchange: [Fe(H2O)6]^3+ + C2O4^2-",
            "Schimb de liganzi: [Fe(H2O)6]^3+ + C2O4^2-",
            &[("[Fe(H2O)6]^3+", "aq"), ("C2O4^2-", "aq")],
            &[("[Fe(C2O4)3]^3-", "aq"), ("H2O", "l")],
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Chelate effect drives quantitative formation of bright green ferrioxalate.",
            "Efectul de chelatare conduce la formarea cantitativă a ferioxalatului verde viu.",
        ),
        (
            "Ligand exchange: [Fe(H2O)6]^2+ + CN-",
            "Schimb de liganzi: [Fe(H2O)6]^2+ + CN-",
            &[("[Fe(H2O)6]^2+", "aq"), ("CN^-", "aq")],
            &[("[Fe(CN)6]^4-", "aq"), ("H2O", "l")],
            "Excess CN-, fume hood",
            "Exces CN-, nișă",
            "Pale green high-spin Fe(II) converts to stable yellow low-spin ferrocyanide.",
            "Fe(II) verde pal cu spin înalt trece în ferocianură galbenă cu spin jos.",
        ),
        (
            "Ligand exchange: [Ag(NH3)2]^+ + S2O3^2-",
            "Schimb de liganzi: [Ag(NH3)2]^+ + S2O3^2-",
            &[("[Ag(NH3)2]^+", "aq"), ("S2O3^2-", "aq")],
            &[("[Ag(S2O3)2]^3-", "aq"), ("NH3", "aq")],
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Stronger thiosulfate ligand cleanly displaces ammonia from silver(I).",
            "Ligandul tiosulfat mai puternic înlocuiește curat amoniacul de la argint(I).",
        ),
        (
            "Ligand exchange: [Ag(NH3)2]^+ + CN-",
            "Schimb de liganzi: [Ag(NH3)2]^+ + CN-",
            &[("[Ag(NH3)2]^+", "aq"), ("CN^-", "aq")],
            &[("[Ag(CN)2]^-", "aq"), ("NH3", "aq")],
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Cyanide quantitatively displaces NH3 (Kf jumps by 13 orders of magnitude).",
            "Cianura înlocuiește cantitativ NH3 (Kf crește cu 13 ordine de mărime).",
        ),
        (
            "Ligand exchange: [Ni(NH3)6]^2+ + CN-",
            "Schimb de liganzi: [Ni(NH3)6]^2+ + CN-",
            &[("[Ni(NH3)6]^2+", "aq"), ("CN^-", "aq")],
            &[("[Ni(CN)4]^2-", "aq"), ("NH3", "aq")],
            "Room temperature, fume hood",
            "Temperatura camerei, nișă",
            "Violet-blue octahedral ammine turns yellow square-planar cyano complex.",
            "Complexul octaedric albastru-violet devine complex ciano plan-pătratic galben.",
        ),
        (
            "Ligand exchange: [HgCl4]^2- + I-",
            "Schimb de liganzi: [HgCl4]^2- + I-",
            &[("[HgCl4]^2-", "aq"), ("I^-", "aq")],
            &[("[HgI4]^2-", "aq"), ("Cl^-", "aq")],
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Soft Hg2+ strongly prefers soft I- over harder Cl- (HSAB principle).",
            "Ionul moale Hg2+ preferă puternic I- moale față de Cl- (principiul HSAB).",
        ),
        (
            "Ligand exchange: [PtCl4]^2- + NH3",
            "Schimb de liganzi: [PtCl4]^2- + NH3",
            &[("[PtCl4]^2-", "aq"), ("NH3", "aq")],
            &[("[Pt(NH3)4]^2+", "aq"), ("Cl^-", "aq")],
            "Warm excess aqueous NH3",
            "Exces de NH3 apos cald",
            "Reddish [PtCl4]2- clears completely to colorless [Pt(NH3)4]2+.",
            "[PtCl4]2- roșcat se decolorează complet la [Pt(NH3)4]2+ incolor.",
        ),
        (
            "Ligand exchange: [Al(H2O)6]^3+ + F-",
            "Schimb de liganzi: [Al(H2O)6]^3+ + F-",
            &[("[Al(H2O)6]^3+", "aq"), ("F^-", "aq")],
            &[("[AlF6]^3-", "aq"), ("H2O", "l")],
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            "Hard Al3+ binds hard F- tightly displacing all six aqua ligands.",
            "Ionul dur Al3+ leagă strâns F- dur deplasând toți cei șase liganzi acva.",
        ),
        (
            "Ligand exchange: [Zn(H2O)6]^2+ + NH3",
            "Schimb de liganzi: [Zn(H2O)6]^2+ + NH3",
            &[("[Zn(H2O)6]^2+", "aq"), ("NH3", "aq")],
            &[("[Zn(NH3)4]^2+", "aq"), ("H2O", "l")],
            "Excess NH3(aq), room temp",
            "Exces NH3(aq), temp. camerei",
            "Six-coordinate aqua zinc rearranges into tetrahedral tetraamminezinc(II).",
            "Zincul hexacoordinat acva trece în tetraaminozinc(II) tetraedric.",
        ),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in ligand_exch {
        b.push_static(Complexation, en, ro, r, p, true, cond, ro_cond, obs, ro_obs);
    }

    // 4C. Ligand-assisted precipitate dissolutions (ionic)
    let precip_dissolve: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        ("Silver chloride dissolution in aqueous NH3 (ionic)", "Dizolvarea clorurii de argint în NH3 apos (ionic)", &[("AgCl", "s"), ("NH3", "aq")], &[("[Ag(NH3)2]^+", "aq"), ("Cl^-", "aq")], "Dilute NH3(aq), room temp", "NH3(aq) diluat, temp. camerei", "Curdy white AgCl dissolves rapidly; distinguishes AgCl from AgBr/AgI.", "AgCl alb brânzos se dizolvă rapid; distinge AgCl de AgBr/AgI."),
        ("Silver bromide dissolution in conc. NH3 (ionic)", "Dizolvarea bromurii de argint în NH3 conc. (ionic)", &[("AgBr", "s"), ("NH3", "aq")], &[("[Ag(NH3)2]^+", "aq"), ("Br^-", "aq")], "Conc. NH3(aq), room temp", "NH3(aq) conc., temp. camerei", "Pale cream AgBr dissolves slowly in concentrated ammonia.", "AgBr crem pal se dizolvă lent în amoniac concentrat."),
        ("Silver chloride dissolution in thiosulfate (ionic)", "Dizolvarea clorurii de argint în tiosulfat (ionic)", &[("AgCl", "s"), ("S2O3^2-", "aq")], &[("[Ag(S2O3)2]^3-", "aq"), ("Cl^-", "aq")], "Aqueous S2O3^2-, room temp", "S2O3^2- apos, temp. camerei", "White AgCl clears immediately into stable dithiosulfatoargentate(I).", "AgCl alb se limpezește imediat în ditiosulfatoargentat(I) stabil."),
        ("Silver bromide dissolution in thiosulfate (photo fixer, ionic)", "Dizolvarea bromurii de argint în tiosulfat (fixator foto, ionic)", &[("AgBr", "s"), ("S2O3^2-", "aq")], &[("[Ag(S2O3)2]^3-", "aq"), ("Br^-", "aq")], "Photo fixer bath, room temp", "Baie de fixare foto, temp. camerei", "Cream AgBr clears completely leaving fixed photographic image.", "AgBr crem se dizolvă complet fixând imaginea fotografică."),
        ("Silver iodide dissolution in cyanide (ionic)", "Dizolvarea iodurii de argint în cianură (ionic)", &[("AgI", "s"), ("CN^-", "aq")], &[("[Ag(CN)2]^-", "aq"), ("I^-", "aq")], "Aqueous CN-, fume hood", "CN- apos, nișă", "Even extremely insoluble yellow AgI (Ksp 8.5e-17) clears in cyanide.", "Chiar și AgI galben extrem de insolubil (Ksp 8.5e-17) se dizolvă în cianură."),
        ("Silver chloride dissolution in cyanide (ionic)", "Dizolvarea clorurii de argint în cianură (ionic)", &[("AgCl", "s"), ("CN^-", "aq")], &[("[Ag(CN)2]^-", "aq"), ("Cl^-", "aq")], "Aqueous CN-, fume hood", "CN- apos, nișă", "Instant dissolution of white AgCl into clear dicyanoargentate.", "Dizolvare instantanee a AgCl alb în dicianoargentat limpede."),
        ("Silver bromide dissolution in cyanide (ionic)", "Dizolvarea bromurii de argint în cianură (ionic)", &[("AgBr", "s"), ("CN^-", "aq")], &[("[Ag(CN)2]^-", "aq"), ("Br^-", "aq")], "Aqueous CN-, fume hood", "CN- apos, nișă", "Cream AgBr dissolves immediately into colorless solution.", "AgBr crem se dizolvă imediat într-o soluție incoloră."),
        ("Silver chloride dissolution in conc. Cl- (ionic)", "Dizolvarea clorurii de argint în Cl- conc. (ionic)", &[("AgCl", "s"), ("Cl^-", "aq")], &[("[AgCl2]^-", "aq")], "Conc. HCl / saturated NaCl", "HCl conc. / NaCl saturat", "Large excess chloride redissolves AgCl partially via [AgCl2]-.", "Excesul mare de clorură redizolvă parțial AgCl formând [AgCl2]-."),
        ("Silver oxide dissolution in NH3 (Tollens, ionic)", "Dizolvarea oxidului de argint în NH3 (Tollens, ionic)", &[("Ag2O", "s"), ("NH3", "aq"), ("H2O", "l")], &[("[Ag(NH3)2]^+", "aq"), ("OH^-", "aq")], "Dropwise NH3(aq), room temp", "NH3(aq) în picături, temp. camerei", "Brown Ag2O precipitate clears to alkaline Tollens mirror reagent.", "Precipitatul brun de Ag2O se limpezește dând reactivul Tollens alcalin."),
        ("Silver carbonate dissolution in NH3 (ionic)", "Dizolvarea carbonatului de argint în NH3 (ionic)", &[("Ag2CO3", "s"), ("NH3", "aq")], &[("[Ag(NH3)2]^+", "aq"), ("CO3^2-", "aq")], "Dilute NH3(aq), room temp", "NH3(aq) diluat, temp. camerei", "Pale yellow Ag2CO3 dissolves cleanly into colorless ammine solution.", "Ag2CO3 galben pal se dizolvă curat în soluție amoniacală incoloră."),
        ("Silver chromate dissolution in NH3 (ionic)", "Dizolvarea cromatului de argint în NH3 (ionic)", &[("Ag2CrO4", "s"), ("NH3", "aq")], &[("[Ag(NH3)2]^+", "aq"), ("CrO4^2-", "aq")], "Dilute NH3(aq), room temp", "NH3(aq) diluat, temp. camerei", "Brick-red Ag2CrO4 precipitate dissolves giving bright yellow CrO4^2- liquid.", "Precipitatul roșu-cărămiziu de Ag2CrO4 se dizolvă dând lichid galben de CrO4^2-."),
        ("Silver phosphate dissolution in NH3 (ionic)", "Dizolvarea fosfatului de argint în NH3 (ionic)", &[("Ag3PO4", "s"), ("NH3", "aq")], &[("[Ag(NH3)2]^+", "aq"), ("PO4^3-", "aq")], "Dilute NH3(aq), room temp", "NH3(aq) diluat, temp. camerei", "Canary-yellow Ag3PO4 dissolves rapidly into clear solution.", "Ag3PO4 galben-canar se dizolvă rapid într-o soluție limpede."),
        ("Silver cyanide dissolution in excess CN- (ionic)", "Dizolvarea cianurii de argint în exces CN- (ionic)", &[("AgCN", "s"), ("CN^-", "aq")], &[("[Ag(CN)2]^-", "aq")], "Excess CN-, fume hood", "Exces CN-, nișă", "White AgCN precipitate clears completely into soluble plating complex.", "Precipitatul alb de AgCN se limpezește complet în complex solubil."),
        ("Copper(II) hydroxide dissolution in NH3 (ionic)", "Dizolvarea hidroxidului de cupru(II) în NH3 (ionic)", &[("Cu(OH)2", "s"), ("NH3", "aq")], &[("[Cu(NH3)4]^2+", "aq"), ("OH^-", "aq")], "Excess NH3(aq), room temp", "Exces NH3(aq), temp. camerei", "Sky-blue gel dissolves instantly into deep sapphire Schweizer reagent.", "Gelul albastru-cer se dizolvă instantaneu în reactiv Schweizer albastru-safir."),
        ("Zinc hydroxide dissolution in NH3 (ionic)", "Dizolvarea hidroxidului de zinc în NH3 (ionic)", &[("Zn(OH)2", "s"), ("NH3", "aq")], &[("[Zn(NH3)4]^2+", "aq"), ("OH^-", "aq")], "Excess NH3(aq), room temp", "Exces NH3(aq), temp. camerei", "White Zn(OH)2 clears completely (unlike Al(OH)3, enabling separation).", "Zn(OH)2 alb se limpezește complet (spre deosebire de Al(OH)3)."),
        ("Cadmium hydroxide dissolution in NH3 (ionic)", "Dizolvarea hidroxidului de cadmiu în NH3 (ionic)", &[("Cd(OH)2", "s"), ("NH3", "aq")], &[("[Cd(NH3)4]^2+", "aq"), ("OH^-", "aq")], "Excess NH3(aq), room temp", "Exces NH3(aq), temp. camerei", "White Cd(OH)2 dissolves smoothly into clear tetraamminecadmium(II).", "Cd(OH)2 alb se dizolvă uniform în tetraaminocadmiu(II) limpede."),
        ("Nickel(II) hydroxide dissolution in NH3 (ionic)", "Dizolvarea hidroxidului de nichel(II) în NH3 (ionic)", &[("Ni(OH)2", "s"), ("NH3", "aq")], &[("[Ni(NH3)6]^2+", "aq"), ("OH^-", "aq")], "Excess conc. NH3(aq)", "Exces NH3(aq) conc.", "Apple-green Ni(OH)2 clears into deep violet-blue solution.", "Ni(OH)2 verde-măr se dizolvă într-o soluție albastru-violet profund."),
        ("Aluminum hydroxide amphoteric dissolution (ionic)", "Dizolvarea amfoteră a hidroxidului de aluminiu (ionic)", &[("Al(OH)3", "s"), ("OH^-", "aq")], &[("[Al(OH)4]^-", "aq")], "Excess strong alkali", "Exces bază tare", "Gelatinous white Al(OH)3 dissolves cleanly into colorless aluminate.", "Al(OH)3 alb gelatinos se dizolvă curat în aluminat incolor."),
        ("Zinc hydroxide amphoteric dissolution (ionic)", "Dizolvarea amfoteră a hidroxidului de zinc (ionic)", &[("Zn(OH)2", "s"), ("OH^-", "aq")], &[("[Zn(OH)4]^2-", "aq")], "Excess strong alkali", "Exces bază tare", "White gelatinous Zn(OH)2 clears completely to colorless zincate.", "Zn(OH)2 alb gelatinos se limpezește complet la zincat incolor."),
        ("Chromium(III) hydroxide amphoteric dissolution (ionic)", "Dizolvarea amfoteră a hidroxidului de crom(III) (ionic)", &[("Cr(OH)3", "s"), ("OH^-", "aq")], &[("[Cr(OH)4]^-", "aq")], "Excess strong alkali", "Exces bază tare", "Gray-green gel dissolves into clear emerald-green chromite(III).", "Gelul verde-cenușiu se dizolvă în cromit(III) verde-smarald limpede."),
        ("Lead(II) hydroxide amphoteric dissolution (ionic)", "Dizolvarea amfoteră a hidroxidului de plumb(II) (ionic)", &[("Pb(OH)2", "s"), ("OH^-", "aq")], &[("[Pb(OH)4]^2-", "aq")], "Excess strong alkali", "Exces bază tare", "White Pb(OH)2 dissolves smoothly forming clear plumbite(II).", "Pb(OH)2 alb se dizolvă uniform formând plumbit(II) limpede."),
        ("Tin(II) hydroxide amphoteric dissolution (ionic)", "Dizolvarea amfoteră a hidroxidului de staniu(II) (ionic)", &[("Sn(OH)2", "s"), ("OH^-", "aq")], &[("[Sn(OH)4]^2-", "aq")], "Excess strong alkali", "Exces bază tare", "White Sn(OH)2 clears rapidly into reducing stannite solution.", "Sn(OH)2 alb se limpezește rapid în soluție reducătoare de stanit."),
        ("Beryllium hydroxide amphoteric dissolution (ionic)", "Dizolvarea amfoteră a hidroxidului de beriliu (ionic)", &[("Be(OH)2", "s"), ("OH^-", "aq")], &[("[Be(OH)4]^2-", "aq")], "Excess strong alkali", "Exces bază tare", "White gel dissolves forming clear colorless beryllate.", "Gelul alb se dizolvă formând berilat limpede incolor."),
        ("Gallium(III) hydroxide amphoteric dissolution (ionic)", "Dizolvarea amfoteră a hidroxidului de galiu(III) (ionic)", &[("Ga(OH)3", "s"), ("OH^-", "aq")], &[("[Ga(OH)4]^-", "aq")], "Excess strong alkali", "Exces bază tare", "White Ga(OH)3 dissolves cleanly like aluminum hydroxide.", "Ga(OH)3 alb se dizolvă curat asemănător hidroxidului de aluminiu."),
        ("Aluminum hydroxide dissolution in fluoride (ionic)", "Dizolvarea hidroxidului de aluminiu în fluorură (ionic)", &[("Al(OH)3", "s"), ("F^-", "aq")], &[("[AlF6]^3-", "aq"), ("OH^-", "aq")], "Conc. KF/NaF(aq), room temp", "KF/NaF(aq) conc., temp. camerei", "White Al(OH)3 clears into strongly alkaline hexafluoroaluminate.", "Al(OH)3 alb se dizolvă formând hexafluoroaluminat puternic alcalin."),
        ("Iron(III) hydroxide dissolution in oxalate (rust removal)", "Dizolvarea hidroxidului de fier(III) în oxalat (îndepărtare rugină)", &[("Fe(OH)3", "s"), ("C2O4^2-", "aq")], &[("[Fe(C2O4)3]^3-", "aq"), ("OH^-", "aq")], "Warm aqueous oxalate", "Oxalat apos cald", "Rust-brown Fe(OH)3 dissolves into bright green ferrioxalate.", "Fe(OH)3 brun-ruginiu se dizolvă în ferioxalat verde strălucitor."),
        ("Mercury(II) iodide dissolution in excess iodide (ionic)", "Dizolvarea iodurii de mercur(II) în exces de iodură (ionic)", &[("HgI2", "s"), ("I^-", "aq")], &[("[HgI4]^2-", "aq")], "Excess KI(aq), room temp", "Exces KI(aq), temp. camerei", "Vivid scarlet HgI2 dissolves instantly into pale-yellow Nessler ion.", "HgI2 roșu-stacojiu viu se dizolvă instantaneu în ion Nessler galben pal."),
        ("Lead(II) chloride dissolution in conc. chloride (ionic)", "Dizolvarea clorurii de plumb(II) în clorură conc. (ionic)", &[("PbCl2", "s"), ("Cl^-", "aq")], &[("[PbCl4]^2-", "aq")], "Conc. HCl or brine", "HCl conc. sau saramură", "White PbCl2 dissolves back into clear solution via chloro complexation.", "PbCl2 alb se redizolvă în soluție limpede prin complexare cloro."),
        ("Lead(II) iodide dissolution in excess iodide (ionic)", "Dizolvarea iodurii de plumb(II) în exces de iodură (ionic)", &[("PbI2", "s"), ("I^-", "aq")], &[("[PbI4]^2-", "aq")], "Conc. KI(aq), room temp", "KI(aq) conc., temp. camerei", "Bright golden PbI2 flakes clear into colorless tetraiodoplumbate(II).", "Lamelele aurii de PbI2 se dizolvă în tetraiodoplumbat(II) incolor."),
        ("Bismuth(III) iodide dissolution in excess iodide (ionic)", "Dizolvarea iodurii de bismut(III) în exces de iodură (ionic)", &[("BiI3", "s"), ("I^-", "aq")], &[("[BiI4]^-", "aq")], "Excess KI(aq), room temp", "Exces KI(aq), temp. camerei", "Black BiI3 dissolves cleanly yielding striking bright orange-red liquid.", "BiI3 negru se dizolvă curat dând lichid roșu-portocaliu aprins."),
        ("Copper(I) chloride dissolution in conc. HCl (ionic)", "Dizolvarea clorurii de cupru(I) în HCl conc. (ionic)", &[("CuCl", "s"), ("Cl^-", "aq")], &[("[CuCl2]^-", "aq")], "Conc. HCl, air-free", "HCl conc., fără aer", "White CuCl dissolves into clear linear [CuCl2]- (absorbs CO gas).", "CuCl alb se dizolvă în [CuCl2]- liniar limpede (absoarbe CO gazos)."),
        ("Nickel(II) cyanide dissolution in excess CN- (ionic)", "Dizolvarea cianurii de nichel(II) în exces CN- (ionic)", &[("Ni(CN)2", "s"), ("CN^-", "aq")], &[("[Ni(CN)4]^2-", "aq")], "Excess CN-, hood", "Exces CN-, nișă", "Apple-green Ni(CN)2 precipitate clears into bright yellow complex.", "Precipitatul verde-măr de Ni(CN)2 se limpezește în complex galben viu."),
        ("Zinc cyanide dissolution in excess CN- (ionic)", "Dizolvarea cianurii de zinc în exces CN- (ionic)", &[("Zn(CN)2", "s"), ("CN^-", "aq")], &[("[Zn(CN)4]^2-", "aq")], "Excess CN-, hood", "Exces CN-, nișă", "White Zn(CN)2 clears smoothly into plating complex.", "Zn(CN)2 alb se dizolvă uniform în complexul de galvanizare."),
        ("Mercury(II) sulfide dissolution in sulfide (thio complex)", "Dizolvarea sulfurii de mercur(II) în sulfură (tiocomplex)", &[("HgS", "s"), ("S^2-", "aq")], &[("[HgS2]^2-", "aq")], "Alkaline Na2S(aq), warm", "Na2S(aq) alcalin, cald", "Black HgS dissolves into soluble colorless thiomercurate(II).", "HgS negru se dizolvă în tiomercurat(II) incolor solubil."),
        ("Tin(IV) sulfide dissolution in sulfide (thiostannate)", "Dizolvarea sulfurii de staniu(IV) în sulfură (tiostanat)", &[("SnS2", "s"), ("S^2-", "aq")], &[("[SnS3]^2-", "aq")], "Aqueous Na2S/(NH4)2S", "Na2S/(NH4)2S apos", "Golden mosaic SnS2 dissolves cleanly into soluble thiostannate(IV).", "SnS2 auriu se dizolvă curat în tiostanat(IV) solubil."),
        ("Arsenic(III) sulfide dissolution in sulfide (thioarsenite)", "Dizolvarea sulfurii de arsen(III) în sulfură (tioarsenit)", &[("As2S3", "s"), ("S^2-", "aq")], &[("[AsS3]^3-", "aq")], "Aqueous Na2S/(NH4)2S", "Na2S/(NH4)2S apos", "Bright yellow orpiment clears completely in qualitative Group II analysis.", "Auripigmentul galben viu se dizolvă complet în analiza calitativă grupa II."),
        ("Antimony(III) sulfide dissolution in sulfide (thioantimonite)", "Dizolvarea sulfurii de stibiu(III) în sulfură (tioantimonit)", &[("Sb2S3", "s"), ("S^2-", "aq")], &[("[SbS3]^3-", "aq")], "Aqueous Na2S/(NH4)2S", "Na2S/(NH4)2S apos", "Orange-red Sb2S3 dissolves cleanly into soluble thioantimonite(III).", "Sb2S3 roșu-portocaliu se dizolvă curat în tioantimonit(III) solubil."),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in precip_dissolve {
        b.push_static(Complexation, en, ro, r, p, true, cond, ro_cond, obs, ro_obs);
    }

    // 4D. Molecular coordination salt, carbonyl & hydrometallurgical syntheses
    let mol_cpx: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], bool, &str, &str, &str, &str)] = &[
        ("Sodium tetrahydroxoaluminate synthesis", "Sinteza tetrahidroxoaluminatului de sodiu", &[("Al(OH)3", "s"), ("NaOH", "aq")], &[("Na[Al(OH)4]", "aq")], false, "Excess aqueous NaOH, room temp", "Exces NaOH apos, temp. camerei", "White gelatinous Al(OH)3 clears cleanly into aqueous aluminate.", "Al(OH)3 alb gelatinos se limpezește curat în aluminat apos."),
        ("Potassium tetrahydroxoaluminate synthesis", "Sinteza tetrahidroxoaluminatului de potasiu", &[("Al(OH)3", "s"), ("KOH", "aq")], &[("K[Al(OH)4]", "aq")], false, "Excess aqueous KOH, room temp", "Exces KOH apos, temp. camerei", "Amphoteric Al(OH)3 dissolves completely into clear K[Al(OH)4].", "Al(OH)3 amfoter se dizolvă complet în K[Al(OH)4] limpede."),
        ("Potassium tetrahydroxozincate synthesis", "Sinteza tetrahidroxozincatului de potasiu", &[("Zn(OH)2", "s"), ("KOH", "aq")], &[("K2[Zn(OH)4]", "aq")], false, "Excess aqueous KOH, room temp", "Exces KOH apos, temp. camerei", "White Zn(OH)2 disappears into clear colorless zincate solution.", "Zn(OH)2 alb dispare în soluție limpede incoloră de zincat."),
        ("Sodium tetrahydroxoplumbate(II) synthesis", "Sinteza tetrahidroxoplumbatului(II) de sodiu", &[("Pb(OH)2", "s"), ("NaOH", "aq")], &[("Na2[Pb(OH)4]", "aq")], false, "Excess aqueous NaOH", "Exces NaOH apos", "White Pb(OH)2 dissolves smoothly into clear sodium plumbite.", "Pb(OH)2 alb se dizolvă uniform în plumbit de sodiu limpede."),
        ("Sodium tetrahydroxochromate(III) synthesis", "Sinteza tetrahidroxocromatului(III) de sodiu", &[("Cr(OH)3", "s"), ("NaOH", "aq")], &[("Na[Cr(OH)4]", "aq")], false, "Excess aqueous NaOH", "Exces NaOH apos", "Gray-green Cr(OH)3 clears into vivid emerald-green chromite.", "Cr(OH)3 verde-cenușiu trece în cromit verde-smarald viu."),
        ("Sodium tetrahydroxoberyllate synthesis", "Sinteza tetrahidroxoberilatului de sodiu", &[("Be(OH)2", "s"), ("NaOH", "aq")], &[("Na2[Be(OH)4]", "aq")], false, "Excess aqueous NaOH", "Exces NaOH apos", "Amphoteric Be(OH)2 clears into colorless beryllate(II).", "Be(OH)2 amfoter se limpezește în berilat(II) incolor."),
        ("Nessler's reagent preparation (K2[HgI4])", "Prepararea reactivului Nessler (K2[HgI4])", &[("HgI2", "s"), ("KI", "aq")], &[("K2[HgI4]", "aq")], false, "Room temperature, aqueous", "Temperatura camerei, apos", "Scarlet HgI2 dissolves into pale yellow reagent for trace NH3 detection.", "HgI2 roșu-stacojiu se dizolvă în reactivul galben pal pentru detecția urmelor de NH3."),
        ("Tetraamminecopper(II) chloride synthesis", "Sinteza clorurii de tetraaminocupru(II)", &[("CuCl2", "aq"), ("NH3", "aq")], &[("[Cu(NH3)4]Cl2", "aq")], true, "Excess aqueous NH3", "Exces NH3 apos", "Blue-green CuCl2 shifts to brilliant deep sapphire-blue.", "CuCl2 albastru-verzui virează în albastru-safir intens strălucitor."),
        ("Tetraamminecopper(II) nitrate synthesis", "Sinteza azotatului de tetraaminocupru(II)", &[("Cu(NO3)2", "aq"), ("NH3", "aq")], &[("[Cu(NH3)4](NO3)2", "aq")], true, "Excess aqueous NH3", "Exces NH3 apos", "Sky-blue copper nitrate shifts immediately to royal blue.", "Azotatul de cupru albastru-cer virează imediat în albastru regal."),
        ("Hexaamminenickel(II) sulfate synthesis", "Sinteza sulfatului de hexaaminonichel(II)", &[("NiSO4", "aq"), ("NH3", "aq")], &[("[Ni(NH3)6]SO4", "aq")], true, "Excess aqueous NH3", "Exces NH3 apos", "Green NiSO4 transforms smoothly into deep violet-blue complex.", "NiSO4 verde se transformă lin în complex albastru-violet profund."),
        ("Hexaamminenickel(II) chloride synthesis", "Sinteza clorurii de hexaaminonichel(II)", &[("NiCl2", "aq"), ("NH3", "aq")], &[("[Ni(NH3)6]Cl2", "s")], true, "Conc. NH3(aq) + ethanol", "NH3(aq) conc. + etanol", "Precipitates sparkling lilac-blue octahedral crystals.", "Precipită cristale octaedrice strălucitoare albastru-liliachii."),
        ("Tetraamminezinc(II) sulfate synthesis", "Sinteza sulfatului de tetraaminozinc(II)", &[("ZnSO4", "aq"), ("NH3", "aq")], &[("[Zn(NH3)4]SO4", "aq")], true, "Excess aqueous NH3", "Exces NH3 apos", "Initial white Zn(OH)2 redissolves cleanly into colorless complex.", "Zn(OH)2 alb inițial se redizolvă curat în complex incolor."),
        ("Diamminesilver(I) nitrate synthesis", "Sinteza azotatului de diaminoargint(I)", &[("AgNO3", "aq"), ("NH3", "aq")], &[("[Ag(NH3)2]NO3", "aq")], true, "Aqueous NH3, room temp", "NH3 apos, temp. camerei", "Forms clear colorless diamminesilver(I) nitrate solution.", "Formează soluție limpede incoloră de azotat de diaminoargint(I)."),
        ("Potassium dicyanoargentate from AgCl + KCN", "Dicianoargentat de potasiu din AgCl + KCN", &[("AgCl", "s"), ("KCN", "aq")], &[("K[Ag(CN)2]", "aq"), ("KCl", "aq")], false, "Room temp, fume hood", "Temp. camerei, nișă", "White AgCl clears instantly into silver electroplating electrolyte.", "AgCl alb se dizolvă instantaneu în electrolitul de argintare galvanică."),
        ("Potassium ferrocyanide synthesis (FeSO4 + KCN)", "Sinteza ferocianurii de potasiu (FeSO4 + KCN)", &[("FeSO4", "aq"), ("KCN", "aq")], &[("K4[Fe(CN)6]", "aq"), ("K2SO4", "aq")], false, "Warm air-free aqueous, hood", "Apos cald fără aer, nișă", "Yields lemon-yellow crystalline yellow prussiate of potash.", "Produce prusiat galben de potasiu cristalin galben-lămâie."),
        ("Potassium tetracyanonickelate(II) synthesis", "Sinteza tetracianonichelatului(II) de potasiu", &[("NiCl2", "aq"), ("KCN", "aq")], &[("K2[Ni(CN)4]", "aq"), ("KCl", "aq")], false, "Excess KCN, fume hood", "Exces KCN, nișă", "Emerald NiCl2 shifts cleanly into bright yellow square-planar salt.", "NiCl2 smarald virează curat în sare plan-pătratică galben strălucitor."),
        ("Synthetic cryolite (Na3[AlF6]) formation", "Sinteza criolitului (Na3[AlF6])", &[("AlF3", "s"), ("NaF", "s")], &[("Na3[AlF6]", "s")], false, "Fusion / aqueous HF route", "Topire / rută apoasă HF", "White cryolite flux essential for Hall-Heroult aluminum smelting.", "Flux alb de criolit esențial în electroliza aluminiului Hall-Heroult."),
        ("Sodium hexafluorosilicate synthesis", "Sinteza hexafluorosilicatului de sodiu", &[("SiF4", "g"), ("NaF", "aq")], &[("Na2[SiF6]", "s")], false, "Room temperature, PTFE vessel", "Temperatura camerei, vas PTFE", "Precipitates white microcrystalline sodium fluorosilicate.", "Precipită fluorosilicat de sodiu alb microcristalin."),
        ("Potassium tetrafluoroborate synthesis", "Sinteza tetrafluoroboratului de potasiu", &[("BF3", "g"), ("KF", "aq")], &[("K[BF4]", "s")], false, "Room temperature, aqueous", "Temperatura camerei, apos", "Sparingly soluble white K[BF4] precipitates from aqueous fluoride.", "Precipită K[BF4] alb greu solubil din soluția apoasă de fluorură."),
        ("MacArthur-Forrest gold cyanidation", "Cianurarea aurului (procedeul MacArthur-Forrest)", &[("Au", "s"), ("KCN", "aq"), ("O2", "g"), ("H2O", "l")], &[("K[Au(CN)2]", "aq"), ("KOH", "aq")], false, "Aerated dilute alkaline KCN, hood", "KCN alcalin diluat aerat, nișă", "Inert metallic gold dissolves slowly into clear cyanide leach liquor.", "Aurul metalic inert se dizolvă lent în soluție limpede de cianură."),
        ("Silver cyanidation leaching", "Leșierea argintului cu cianură", &[("Ag", "s"), ("NaCN", "aq"), ("O2", "g"), ("H2O", "l")], &[("Na[Ag(CN)2]", "aq"), ("NaOH", "aq")], false, "Aerated alkaline NaCN, hood", "NaCN alcalin aerat, nișă", "Dissolves native silver from low-grade ores into clear Na[Ag(CN)2].", "Dizolvă argintul nativ din minereuri sărace în Na[Ag(CN)2] limpede."),
        ("Hatchett's brown (copper(II) ferrocyanide)", "Brun Hatchett (ferocianură de cupru(II))", &[("CuSO4", "aq"), ("K4[Fe(CN)6]", "aq")], &[("Cu2[Fe(CN)6]", "s"), ("K2SO4", "aq")], false, "Room temperature, aqueous", "Temperatura camerei, apos", "Instant chocolate-red-brown gelatinous precipitate (classic osmotic membrane).", "Precipitat gelatinos brun-ciocolatiu instantaneu (membrană osmotică clasică)."),
        ("Turnbull's blue (FeSO4 + K3[Fe(CN)6])", "Albastru Turnbull (FeSO4 + K3[Fe(CN)6])", &[("FeSO4", "aq"), ("K3[Fe(CN)6]", "aq")], &[("Fe3[Fe(CN)6]2", "s"), ("K2SO4", "aq")], false, "Room temperature, aqueous", "Temperatura camerei, apos", "Sensitive test for Fe(II) producing intense dark royal-blue pigment.", "Test sensibil pentru Fe(II) producând pigment albastru regal profund."),
        ("Potassium hexanitrocobaltate(III) (Fischer's salt)", "Hexanitrocobaltat(III) de potasiu (sarea Fischer)", &[("CoCl2", "aq"), ("KNO2", "aq"), ("CH3COOH", "aq")], &[("K3[Co(NO2)6]", "s"), ("KCl", "aq"), ("CH3COOK", "aq"), ("NO", "g"), ("H2O", "l")], false, "Warm acetic acid medium, hood", "Mediu acid acetic cald, nișă", "Brilliant aureolin-yellow precipitate used as pigment and K+/Co2+ test.", "Precipitat galben-aureolin strălucitor folosit ca pigment și test pentru K+/Co2+."),
        ("Cisplatin synthesis (K2[PtCl4] + NH3)", "Sinteza cisplatinei (K2[PtCl4] + NH3)", &[("K2[PtCl4]", "aq"), ("NH3", "aq")], &[("[Pt(NH3)2Cl2]", "s"), ("KCl", "aq")], false, "Room temp, controlled stoichiometry", "Temp. camerei, stoechiometrie controlată", "Trans-effect yields bright yellow cis-diamminedichloroplatinum(II) needles.", "Efectul trans produce ace galben strălucitor de cis-diaminodicloroplatină(II)."),
        ("Chromium hexacarbonyl synthesis", "Sinteza hexacarbonilului de crom", &[("Cr", "s"), ("CO", "g")], &[("[Cr(CO)6]", "s")], true, "High-pressure CO, reductive carbonylation", "CO la presiune înaltă, carbonilare reductivă", "18-electron volatile white crystalline metal carbonyl.", "Carbonil metalic cristalin alb volatil cu 18 electroni."),
        ("Molybdenum hexacarbonyl synthesis", "Sinteza hexacarbonilului de molibden", &[("Mo", "s"), ("CO", "g")], &[("[Mo(CO)6]", "s")], true, "200 C, 200 atm CO", "200 C, 200 atm CO", "Sublimable white 18-electron octahedral carbonyl complex.", "Complex carbonilic octaedric alb sublimabil cu 18 electroni."),
        ("Tungsten hexacarbonyl synthesis", "Sinteza hexacarbonilului de wolfram", &[("W", "s"), ("CO", "g")], &[("[W(CO)6]", "s")], true, "High-pressure CO carbonylation", "Carbonilare cu CO la presiune înaltă", "Air-stable white crystalline 18-electron zero-valent tungsten complex.", "Complex cristalin alb stabil în aer cu 18 electroni al wolframului(0)."),
        ("Dicobalt octacarbonyl synthesis", "Sinteza octacarbonilului de dicobalt", &[("Co", "s"), ("CO", "g")], &[("[Co2(CO)8]", "s")], true, "150 C, 250 atm CO (hydroformylation cat.)", "150 C, 250 atm CO (cat. hidroformilare)", "Orange-brown bridged carbonyl catalyst for the oxo process.", "Catalizator carbonilic brun-portocaliu pentru sinteza oxo."),
        ("Dimanganese decacarbonyl synthesis", "Sinteza decacarbonilului de dimangan", &[("Mn", "s"), ("CO", "g")], &[("[Mn2(CO)10]", "s")], true, "High-pressure CO, reductive route", "CO la presiune înaltă, rută reductivă", "Golden-yellow metal-metal bonded 18-electron carbonyl dimer.", "Dimer carbonilic galben-auriu cu legătură metal-metal și 18 electroni."),
    ];
    for &(en, ro, r, p, rev, cond, ro_cond, obs, ro_obs) in mol_cpx {
        b.push_static(Complexation, en, ro, r, p, rev, cond, ro_cond, obs, ro_obs);
    }
}

// ============================================================================
// 5. IONIC & ELECTROCHEMICAL HALF-REACTIONS
// ============================================================================

fn gen_ionic(b: &mut Builder) {
    // 5A. Net ionic precipitations (all genuinely insoluble/sparingly soluble salts)
    let net_ppts: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
        // Halides
        ("Ag^+", "Br^-", "AgBr", "Silver bromide", "bromurii de argint", "Creamy pale-yellow AgBr precipitate (Ksp = 5.4e-13).", "Precipitat galben-crem pal de AgBr (Ksp = 5.4e-13)."),
        ("Ag^+", "I^-", "AgI", "Silver iodide", "iodurii de argint", "Pale yellow curdy AgI precipitate (Ksp = 8.5e-17).", "Precipitat brânzos galben pal de AgI (Ksp = 8.5e-17)."),
        ("Pb^2+", "Cl^-", "PbCl2", "Lead(II) chloride", "clorurii de plumb(II)", "White crystalline PbCl2 needles (dissolves in boiling water).", "Ace cristaline albe de PbCl2 (solubile în apă la fierbere)."),
        ("Pb^2+", "Br^-", "PbBr2", "Lead(II) bromide", "bromurii de plumb(II)", "White silky PbBr2 precipitate forms in cold solution.", "Precipitat alb mătăsos de PbBr2 la rece."),
        ("Pb^2+", "F^-", "PbF2", "Lead(II) fluoride", "fluorurii de plumb(II)", "Dense white PbF2 precipitate settles rapidly.", "Precipitat alb dens de PbF2 ce sedimentează rapid."),
        ("Hg2^2+", "Cl^-", "Hg2Cl2", "Mercury(I) chloride (calomel)", "clorurii de mercur(I) (calomel)", "Dense white calomel precipitate (turns black with NH3).", "Precipitat alb dens de calomel (se înnegrește cu NH3)."),
        ("Hg2^2+", "Br^-", "Hg2Br2", "Mercury(I) bromide", "bromurii de mercur(I)", "White-cream mercurous bromide precipitate (Ksp = 6.4e-23).", "Precipitat alb-crem de bromură mercuroasă (Ksp = 6.4e-23)."),
        ("Hg2^2+", "I^-", "Hg2I2", "Mercury(I) iodide", "iodurii de mercur(I)", "Greenish-yellow mercurous iodide precipitate (Ksp = 5.2e-29).", "Precipitat galben-verzui de iodură mercuroasă (Ksp = 5.2e-29)."),
        ("Cu^+", "Cl^-", "CuCl", "Copper(I) chloride", "clorurii de cupru(I)", "White CuCl solid precipitates (slowly turns green in moist air).", "Precipită CuCl alb solid (înverzește lent în aer umed)."),
        ("Cu^+", "Br^-", "CuBr", "Copper(I) bromide", "bromurii de cupru(I)", "Pale greenish-white CuBr precipitate (Ksp = 6.3e-9).", "Precipitat alb-verzui pal de CuBr (Ksp = 6.3e-9)."),
        ("Cu^+", "I^-", "CuI", "Copper(I) iodide", "iodurii de cupru(I)", "Off-white dense CuI precipitate (Ksp = 1.3e-12).", "Precipitat alb-gălbui dens de CuI (Ksp = 1.3e-12)."),
        ("Tl^+", "Cl^-", "TlCl", "Thallium(I) chloride", "clorurii de taliu(I)", "White curdy TlCl precipitate similar to AgCl.", "Precipitat alb brânzos de TlCl asemănător AgCl."),
        ("Tl^+", "Br^-", "TlBr", "Thallium(I) bromide", "bromurii de taliu(I)", "Pale yellow TlBr precipitate.", "Precipitat galben pal de TlBr."),
        ("Tl^+", "I^-", "TlI", "Thallium(I) iodide", "iodurii de taliu(I)", "Vivid yellow TlI precipitate (Ksp = 5.5e-8).", "Precipitat galben viu de TlI (Ksp = 5.5e-8)."),
        ("Hg^2+", "I^-", "HgI2", "Mercury(II) iodide", "iodurii de mercur(II)", "Brilliant scarlet-red HgI2 precipitate (dissolves in excess I-).", "Precipitat roșu-stacojiu strălucitor de HgI2 (solubil în exces I-)."),
        ("Bi^3+", "I^-", "BiI3", "Bismuth(III) iodide", "iodurii de bismut(III)", "Jet-black BiI3 precipitate (dissolves in excess KI to orange).", "Precipitat negru intens de BiI3 (solubil în exces KI în portocaliu)."),
        // Fluorides
        ("Ca^2+", "F^-", "CaF2", "Calcium fluoride (fluorite)", "fluorurii de calciu (fluorină)", "Translucent gelatinous white CaF2 precipitate (Ksp = 3.5e-11).", "Precipitat alb gelatinos translucid de CaF2 (Ksp = 3.5e-11)."),
        ("Sr^2+", "F^-", "SrF2", "Strontium fluoride", "fluorurii de stronțiu", "White crystalline SrF2 precipitate (Ksp = 4.3e-9).", "Precipitat alb cristalin de SrF2 (Ksp = 4.3e-9)."),
        ("Ba^2+", "F^-", "BaF2", "Barium fluoride", "fluorurii de bariu", "Fine white BaF2 precipitate (Ksp = 1.8e-7).", "Precipitat alb fin de BaF2 (Ksp = 1.8e-7)."),
        ("Mg^2+", "F^-", "MgF2", "Magnesium fluoride", "fluorurii de magneziu", "White colloidal MgF2 precipitate (Ksp = 5.2e-11).", "Precipitat alb coloidal de MgF2 (Ksp = 5.2e-11)."),
        ("Li^+", "F^-", "LiF", "Lithium fluoride", "fluorurii de litiu", "Sparingly soluble white LiF precipitate (unlike NaF/KF).", "Precipitat alb greu solubil de LiF (spre deosebire de NaF/KF)."),
        ("La^3+", "F^-", "LaF3", "Lanthanum(III) fluoride", "fluorurii de lantan(III)", "Insoluble white LaF3 (basis of fluoride ion-selective electrodes).", "LaF3 alb insolubil (baza electrozilor ion-selectivi pentru fluorură)."),
        // Sulfates
        ("Ca^2+", "SO4^2-", "CaSO4", "Calcium sulfate (gypsum)", "sulfatului de calciu (gips)", "White needle-like CaSO4 precipitates from concentrated solutions.", "Precipită cristale aciculare albe de CaSO4 din soluții concentrate."),
        ("Sr^2+", "SO4^2-", "SrSO4", "Strontium sulfate (celestine)", "sulfatului de stronțiu (celestină)", "Fine white SrSO4 precipitate forms gradually (Ksp = 3.4e-7).", "Precipitat alb fin de SrSO4 ce apare treptat (Ksp = 3.4e-7)."),
        ("Pb^2+", "SO4^2-", "PbSO4", "Lead(II) sulfate (anglesite)", "sulfatului de plumb(II) (anglezit)", "Heavy white PbSO4 precipitate (Ksp = 2.5e-8).", "Precipitat alb greu de PbSO4 (Ksp = 2.5e-8)."),
        ("Ra^2+", "SO4^2-", "RaSO4", "Radium sulfate", "sulfatului de radiu", "Ultra-insoluble white RaSO4 (Ksp = 3.7e-11, most insoluble alkaline-earth sulfate).", "RaSO4 alb ultrainsolubil (Ksp = 3.7e-11)."),
        ("Ag^+", "SO4^2-", "Ag2SO4", "Silver sulfate", "sulfatului de argint", "Sparingly soluble white crystalline Ag2SO4 separates.", "Se separă Ag2SO4 alb cristalin greu solubil."),
        ("Hg2^2+", "SO4^2-", "Hg2SO4", "Mercury(I) sulfate", "sulfatului de mercur(I)", "White mercurous sulfate precipitates (Ksp = 6.5e-7).", "Precipită sulfat mercuros alb (Ksp = 6.5e-7)."),
        // Carbonates
        ("Mg^2+", "CO3^2-", "MgCO3", "Magnesium carbonate", "carbonatului de magneziu", "White chalky MgCO3 precipitate (Ksp = 6.8e-6).", "Precipitat alb cretos de MgCO3 (Ksp = 6.8e-6)."),
        ("Sr^2+", "CO3^2-", "SrCO3", "Strontium carbonate", "carbonatului de stronțiu", "Dense white SrCO3 precipitate (Ksp = 5.6e-10).", "Precipitat alb dens de SrCO3 (Ksp = 5.6e-10)."),
        ("Ba^2+", "CO3^2-", "BaCO3", "Barium carbonate", "carbonatului de bariu", "Heavy white BaCO3 precipitate (Ksp = 2.6e-9).", "Precipitat alb greu de BaCO3 (Ksp = 2.6e-9)."),
        ("Mn^2+", "CO3^2-", "MnCO3", "Manganese(II) carbonate", "carbonatului de mangan(II)", "Pale rose-pink MnCO3 precipitate (Ksp = 2.2e-11).", "Precipitat roz-pal de MnCO3 (Ksp = 2.2e-11)."),
        ("Fe^2+", "CO3^2-", "FeCO3", "Iron(II) carbonate (siderite)", "carbonatului de fier(II) (siderit)", "Off-white FeCO3 precipitate that slowly browns in air.", "Precipitat alb-gălbui de FeCO3 care se brunifică lent în aer."),
        ("Co^2+", "CO3^2-", "CoCO3", "Cobalt(II) carbonate", "carbonatului de cobalt(II)", "Pale violet-pink CoCO3 precipitate (Ksp = 1.0e-10).", "Precipitat roz-violet pal de CoCO3 (Ksp = 1.0e-10)."),
        ("Ni^2+", "CO3^2-", "NiCO3", "Nickel(II) carbonate", "carbonatului de nichel(II)", "Pale apple-green NiCO3 precipitate.", "Precipitat verde-măr pal de NiCO3."),
        ("Cu^2+", "CO3^2-", "CuCO3", "Copper(II) carbonate", "carbonatului de cupru(II)", "Turquoise-green copper carbonate precipitate.", "Precipitat verde-turcoaz de carbonat de cupru(II)."),
        ("Zn^2+", "CO3^2-", "ZnCO3", "Zinc carbonate (smithsonite)", "carbonatului de zinc (smithsonit)", "Fluffy white ZnCO3 precipitate (Ksp = 1.5e-10).", "Precipitat alb pufos de ZnCO3 (Ksp = 1.5e-10)."),
        ("Cd^2+", "CO3^2-", "CdCO3", "Cadmium carbonate", "carbonatului de cadmiu", "White dense CdCO3 precipitate (Ksp = 1.0e-12).", "Precipitat alb dens de CdCO3 (Ksp = 1.0e-12)."),
        ("Pb^2+", "CO3^2-", "PbCO3", "Lead(II) carbonate (cerussite)", "carbonatului de plumb(II) (ceruzit)", "Heavy white PbCO3 precipitate (Ksp = 7.4e-14).", "Precipitat alb greu de PbCO3 (Ksp = 7.4e-14)."),
        ("Ag^+", "CO3^2-", "Ag2CO3", "Silver carbonate", "carbonatului de argint", "Pale yellow Ag2CO3 precipitate (Ksp = 8.5e-12).", "Precipitat galben pal de Ag2CO3 (Ksp = 8.5e-12)."),
        ("Li^+", "CO3^2-", "Li2CO3", "Lithium carbonate", "carbonatului de litiu", "White Li2CO3 precipitates from warm concentrated solution (retrograde solubility).", "Precipită Li2CO3 alb din soluție concentrată caldă (solubilitate retrogradă)."),
        // Hydroxides
        ("Mg^2+", "OH^-", "Mg(OH)2", "Magnesium hydroxide", "hidroxidului de magneziu", "Milky white Mg(OH)2 precipitate (Ksp = 5.6e-12).", "Precipitat alb-lăptos de Mg(OH)2 (Ksp = 5.6e-12)."),
        ("Ca^2+", "OH^-", "Ca(OH)2", "Calcium hydroxide", "hidroxidului de calciu", "White Ca(OH)2 precipitates from concentrated Ca2+ and OH-.", "Precipită Ca(OH)2 alb din soluții concentrate de Ca2+ și OH-."),
        ("Mn^2+", "OH^-", "Mn(OH)2", "Manganese(II) hydroxide", "hidroxidului de mangan(II)", "White/faint-pink gel that rapidly darkens brown by air oxidation.", "Gel alb/roz pal ce se brunifică rapid la contactul cu aerul."),
        ("Fe^2+", "OH^-", "Fe(OH)2", "Iron(II) hydroxide", "hidroxidului de fier(II)", "Dirty pale-green gel oxidizing on top to rust-brown.", "Gel verde pal murdar ce se oxidează la suprafață în brun-ruginiu."),
        ("Co^2+", "OH^-", "Co(OH)2", "Cobalt(II) hydroxide", "hidroxidului de cobalt(II)", "Blue basic salt converting rapidly to rose-pink Co(OH)2.", "Sare bazică albastră ce trece rapid în Co(OH)2 roz."),
        ("Ni^2+", "OH^-", "Ni(OH)2", "Nickel(II) hydroxide", "hidroxidului de nichel(II)", "Bright apple-green flocculent Ni(OH)2 precipitate.", "Precipitat floculent verde-măr strălucitor de Ni(OH)2."),
        ("Zn^2+", "OH^-", "Zn(OH)2", "Zinc hydroxide", "hidroxidului de zinc", "White gelatinous Zn(OH)2 (amphoteric; redissolves in excess OH-).", "Zn(OH)2 alb gelatinos (amfoter; se redizolvă în exces de OH-)."),
        ("Cd^2+", "OH^-", "Cd(OH)2", "Cadmium hydroxide", "hidroxidului de cadmiu", "White Cd(OH)2 precipitate (insoluble in excess NaOH).", "Precipitat alb de Cd(OH)2 (insolubil în exces de NaOH)."),
        ("Pb^2+", "OH^-", "Pb(OH)2", "Lead(II) hydroxide", "hidroxidului de plumb(II)", "White amphoteric Pb(OH)2 precipitate.", "Precipitat alb amfoter de Pb(OH)2."),
        ("Al^3+", "OH^-", "Al(OH)3", "Aluminum hydroxide", "hidroxidului de aluminiu", "Translucent white gelatinous Al(OH)3 floc (Ksp = 3e-34).", "Flocoane albe gelatinoase translucide de Al(OH)3 (Ksp = 3e-34)."),
        ("Cr^3+", "OH^-", "Cr(OH)3", "Chromium(III) hydroxide", "hidroxidului de crom(III)", "Gray-green gelatinous amphoteric Cr(OH)3 precipitate.", "Precipitat gelatinos verde-cenușiu amfoter de Cr(OH)3."),
        ("Be^2+", "OH^-", "Be(OH)2", "Beryllium hydroxide", "hidroxidului de beriliu", "White gelatinous Be(OH)2 precipitate (Ksp = 7e-22).", "Precipitat alb gelatinos de Be(OH)2 (Ksp = 7e-22)."),
        ("Sn^2+", "OH^-", "Sn(OH)2", "Tin(II) hydroxide", "hidroxidului de staniu(II)", "White amphoteric Sn(OH)2 precipitate.", "Precipitat alb amfoter de Sn(OH)2."),
        ("Bi^3+", "OH^-", "Bi(OH)3", "Bismuth(III) hydroxide", "hidroxidului de bismut(III)", "Heavy white Bi(OH)3 precipitate (turns black with stannite).", "Precipitat alb greu de Bi(OH)3 (se înnegrește cu stanit)."),
        ("Ga^3+", "OH^-", "Ga(OH)3", "Gallium(III) hydroxide", "hidroxidului de galiu(III)", "White gelatinous Ga(OH)3 (Ksp = 7e-36).", "Precipitat alb gelatinos de Ga(OH)3 (Ksp = 7e-36)."),
        ("La^3+", "OH^-", "La(OH)3", "Lanthanum(III) hydroxide", "hidroxidului de lantan(III)", "White gelatinous rare-earth hydroxide precipitate.", "Precipitat alb gelatinos de hidroxid de pământ rar."),
        ("Ce^3+", "OH^-", "Ce(OH)3", "Cerium(III) hydroxide", "hidroxidului de ceriu(III)", "White gel slowly yellowing in air to Ce(OH)4.", "Gel alb ce îngălbenește lent în aer trecând în Ce(OH)4."),
        ("Zr^4+", "OH^-", "Zr(OH)4", "Zirconium(IV) hydroxide", "hidroxidului de zirconiu(IV)", "Voluminous white gelatinous hydrous zirconia.", "Precipitat alb gelatinos voluminos de zirconie hidratată."),
        // Sulfides
        ("Mn^2+", "S^2-", "MnS", "Manganese(II) sulfide", "sulfurii de mangan(II)", "Distinctive salmon/flesh-pink MnS precipitate (Ksp = 3e-14).", "Precipitat caracteristic roz-somon de MnS (Ksp = 3e-14)."),
        ("Fe^2+", "S^2-", "FeS", "Iron(II) sulfide", "sulfurii de fier(II)", "Immediate jet-black FeS precipitate (Ksp = 8e-19).", "Precipitat negru intens imediat de FeS (Ksp = 8e-19)."),
        ("Co^2+", "S^2-", "CoS", "Cobalt(II) sulfide", "sulfurii de cobalt(II)", "Dense black CoS precipitate (ages into acid-insoluble form).", "Precipitat negru dens de CoS."),
        ("Ni^2+", "S^2-", "NiS", "Nickel(II) sulfide", "sulfurii de nichel(II)", "Black NiS precipitate from alkaline sulfide.", "Precipitat negru de NiS din sulfură alcalină."),
        ("Cu^2+", "S^2-", "CuS", "Copper(II) sulfide", "sulfurii de cupru(II)", "Ultra-insoluble black-indigo CuS (Ksp = 6e-37).", "CuS negru-indigo ultrainsolubil (Ksp = 6e-37)."),
        ("Cu^+", "S^2-", "Cu2S", "Copper(I) sulfide (chalcocite)", "sulfurii de cupru(I) (calcozină)", "Black copper(I) sulfide precipitate (Ksp = 2.5e-48).", "Precipitat negru de sulfură de cupru(I) (Ksp = 2.5e-48)."),
        ("Zn^2+", "S^2-", "ZnS", "Zinc sulfide", "sulfurii de zinc", "Only common white transition-metal sulfide (Ksp = 2e-25).", "Singura sulfură metalică uzuală de culoare albă (Ksp = 2e-25)."),
        ("Cd^2+", "S^2-", "CdS", "Cadmium sulfide (cadmium yellow)", "sulfurii de cadmiu (galben de cadmiu)", "Vivid lemon/orange-yellow CdS pigment (Ksp = 1e-27).", "Pigment galben-lămâie/portocaliu viu de CdS (Ksp = 1e-27)."),
        ("Hg^2+", "S^2-", "HgS", "Mercury(II) sulfide", "sulfurii de mercur(II)", "Most insoluble common sulfide: jet-black HgS (Ksp = 2e-53).", "Cea mai insolubilă sulfură uzuală: HgS negru intens (Ksp = 2e-53)."),
        ("Pb^2+", "S^2-", "PbS", "Lead(II) sulfide (galena)", "sulfurii de plumb(II) (galenă)", "Immediate brownish-black PbS precipitate (Ksp = 3e-28).", "Precipitat brun-negru imediat de PbS (Ksp = 3e-28)."),
        ("Ag^+", "S^2-", "Ag2S", "Silver sulfide (tarnish)", "sulfurii de argint", "Ultra-insoluble black Ag2S (Ksp = 6e-51).", "Ag2S negru ultrainsolubil (Ksp = 6e-51)."),
        ("Sn^2+", "S^2-", "SnS", "Tin(II) sulfide", "sulfurii de staniu(II)", "Dark chocolate-brown SnS precipitate (Ksp = 1e-26).", "Precipitat brun-ciocolatiu închis de SnS (Ksp = 1e-26)."),
        ("Sn^4+", "S^2-", "SnS2", "Tin(IV) sulfide (mosaic gold)", "sulfurii de staniu(IV)", "Bright yellow SnS2 precipitate.", "Precipitat galben strălucitor de SnS2."),
        ("Bi^3+", "S^2-", "Bi2S3", "Bismuth(III) sulfide", "sulfurii de bismut(III)", "Dark brown-black Bi2S3 precipitate (Ksp = 1e-97).", "Precipitat brun-negru închis de Bi2S3 (Ksp = 1e-97)."),
        ("Sb^3+", "S^2-", "Sb2S3", "Antimony(III) sulfide", "sulfurii de stibiu(III)", "Striking vivid orange-red Sb2S3 precipitate.", "Precipitat roșu-portocaliu aprins de Sb2S3."),
        ("Tl^+", "S^2-", "Tl2S", "Thallium(I) sulfide", "sulfurii de taliu(I)", "Black Tl2S precipitate (Ksp = 6e-22).", "Precipitat negru de Tl2S (Ksp = 6e-22)."),
        ("As^3+", "S^2-", "As2S3", "Arsenic(III) sulfide (orpiment)", "sulfurii de arsen(III) (auripigment)", "Bright canary-yellow As2S3 precipitate.", "Precipitat galben-canar strălucitor de As2S3."),
        // Phosphates
        ("Ca^2+", "PO4^3-", "Ca3(PO4)2", "Calcium phosphate", "fosfatului de calciu", "White gelatinous Ca3(PO4)2 precipitate (Ksp = 2.1e-33).", "Precipitat alb gelatinos de Ca3(PO4)2 (Ksp = 2.1e-33)."),
        ("Mg^2+", "PO4^3-", "Mg3(PO4)2", "Magnesium phosphate", "fosfatului de magneziu", "White Mg3(PO4)2 precipitate (Ksp = 1.0e-24).", "Precipitat alb de Mg3(PO4)2 (Ksp = 1.0e-24)."),
        ("Ba^2+", "PO4^3-", "Ba3(PO4)2", "Barium phosphate", "fosfatului de bariu", "Dense white Ba3(PO4)2 precipitate (Ksp = 3.4e-23).", "Precipitat alb dens de Ba3(PO4)2 (Ksp = 3.4e-23)."),
        ("Sr^2+", "PO4^3-", "Sr3(PO4)2", "Strontium phosphate", "fosfatului de stronțiu", "White Sr3(PO4)2 precipitate.", "Precipitat alb de Sr3(PO4)2."),
        ("Ag^+", "PO4^3-", "Ag3PO4", "Silver phosphate", "fosfatului de argint", "Vivid canary-yellow Ag3PO4 precipitate (Ksp = 8.9e-17).", "Precipitat galben-canar viu de Ag3PO4 (Ksp = 8.9e-17)."),
        ("Pb^2+", "PO4^3-", "Pb3(PO4)2", "Lead(II) phosphate", "fosfatului de plumb(II)", "Ultra-insoluble white Pb3(PO4)2 (Ksp = 3e-44).", "Pb3(PO4)2 alb ultrainsolubil (Ksp = 3e-44)."),
        ("Zn^2+", "PO4^3-", "Zn3(PO4)2", "Zinc phosphate", "fosfatului de zinc", "White Zn3(PO4)2 precipitate (used in dental cement & anti-corrosion).", "Precipitat alb de Zn3(PO4)2 (ciment dentar și protecție anticorozivă)."),
        ("Cu^2+", "PO4^3-", "Cu3(PO4)2", "Copper(II) phosphate", "fosfatului de cupru(II)", "Pale blue-green Cu3(PO4)2 precipitate (Ksp = 1.4e-37).", "Precipitat albastru-verzui pal de Cu3(PO4)2 (Ksp = 1.4e-37)."),
        ("Fe^3+", "PO4^3-", "FePO4", "Iron(III) phosphate", "fosfatului de fier(III)", "Yellowish-white FePO4 precipitate (Ksp = 1.3e-22).", "Precipitat alb-gălbui de FePO4 (Ksp = 1.3e-22)."),
        ("Al^3+", "PO4^3-", "AlPO4", "Aluminum phosphate", "fosfatului de aluminiu", "White gelatinous AlPO4 precipitate (Ksp = 9.8e-21).", "Precipitat alb gelatinos de AlPO4 (Ksp = 9.8e-21)."),
        ("Mn^2+", "PO4^3-", "Mn3(PO4)2", "Manganese(II) phosphate", "fosfatului de mangan(II)", "Pale pink-white Mn3(PO4)2 precipitate.", "Precipitat alb-roz pal de Mn3(PO4)2."),
        ("Ni^2+", "PO4^3-", "Ni3(PO4)2", "Nickel(II) phosphate", "fosfatului de nichel(II)", "Apple-green Ni3(PO4)2 precipitate (Ksp = 4.7e-32).", "Precipitat verde-măr de Ni3(PO4)2 (Ksp = 4.7e-32)."),
        ("Co^2+", "PO4^3-", "Co3(PO4)2", "Cobalt(II) phosphate (cobalt violet)", "fosfatului de cobalt(II) (violet de cobalt)", "Striking violet-pink Co3(PO4)2 pigment (Ksp = 2e-35).", "Pigment roz-violet intens de Co3(PO4)2 (Ksp = 2e-35)."),
        ("Li^+", "PO4^3-", "Li3PO4", "Lithium phosphate", "fosfatului de litiu", "White Li3PO4 precipitate (diagnostic test for Li+).", "Precipitat alb de Li3PO4 (test diagnostic pentru Li+)."),
        ("Bi^3+", "PO4^3-", "BiPO4", "Bismuth(III) phosphate", "fosfatului de bismut(III)", "Dense white acid-insoluble BiPO4 precipitate.", "Precipitat alb dens de BiPO4 insolubil în acizi diluați."),
        // Chromates
        ("Ba^2+", "CrO4^2-", "BaCrO4", "Barium chromate", "cromatului de bariu", "Pale lemon-yellow BaCrO4 precipitate (Ksp = 1.2e-10).", "Precipitat galben-lămâie pal de BaCrO4 (Ksp = 1.2e-10)."),
        ("Sr^2+", "CrO4^2-", "SrCrO4", "Strontium chromate", "cromatului de stronțiu", "Yellow SrCrO4 precipitates from concentrated neutral solution.", "Precipită SrCrO4 galben din soluție neutră concentrată."),
        ("Pb^2+", "CrO4^2-", "PbCrO4", "Lead(II) chromate (chrome yellow)", "cromatului de plumb(II) (galben de crom)", "Intense vivid chrome-yellow PbCrO4 pigment (Ksp = 2.8e-13).", "Pigment galben de crom intens de PbCrO4 (Ksp = 2.8e-13)."),
        ("Ag^+", "CrO4^2-", "Ag2CrO4", "Silver chromate (Mohr indicator)", "cromatului de argint (indicator Mohr)", "Rich brick-red Ag2CrO4 precipitate signaling titration endpoint.", "Precipitat roșu-cărămiziu de Ag2CrO4 ce indică finalul titrării Mohr."),
        ("Hg2^2+", "CrO4^2-", "Hg2CrO4", "Mercury(I) chromate", "cromatului de mercur(I)", "Brick-red crystalline Hg2CrO4 precipitate (Ksp = 2.0e-9).", "Precipitat cristalin roșu-cărămiziu de Hg2CrO4 (Ksp = 2.0e-9)."),
        ("Zn^2+", "CrO4^2-", "ZnCrO4", "Zinc chromate (zinc yellow)", "cromatului de zinc (galben de zinc)", "Bright yellow corrosion-inhibiting ZnCrO4 precipitate.", "Precipitat galben strălucitor anticoroziv de ZnCrO4."),
        // Oxalates
        ("Ca^2+", "C2O4^2-", "CaC2O4", "Calcium oxalate", "oxalatului de calciu", "Fine white crystalline CaC2O4 (Ksp = 2.3e-9, classic gravimetric Ca test).", "Precipitat alb cristalin fin de CaC2O4 (Ksp = 2.3e-9, test gravimetric Ca)."),
        ("Ba^2+", "C2O4^2-", "BaC2O4", "Barium oxalate", "oxalatului de bariu", "White crystalline BaC2O4 precipitate.", "Precipitat alb cristalin de BaC2O4."),
        ("Sr^2+", "C2O4^2-", "SrC2O4", "Strontium oxalate", "oxalatului de stronțiu", "White SrC2O4 precipitate (Ksp = 5e-8).", "Precipitat alb de SrC2O4 (Ksp = 5e-8)."),
        ("Pb^2+", "C2O4^2-", "PbC2O4", "Lead(II) oxalate", "oxalatului de plumb(II)", "Heavy white PbC2O4 precipitate (Ksp = 8.5e-10).", "Precipitat alb greu de PbC2O4 (Ksp = 8.5e-10)."),
        ("Ag^+", "C2O4^2-", "Ag2C2O4", "Silver oxalate", "oxalatului de argint", "White Ag2C2O4 precipitate (Ksp = 5.4e-12).", "Precipitat alb de Ag2C2O4 (Ksp = 5.4e-12)."),
        ("Zn^2+", "C2O4^2-", "ZnC2O4", "Zinc oxalate", "oxalatului de zinc", "White crystalline ZnC2O4 precipitate (Ksp = 1.4e-9).", "Precipitat alb cristalin de ZnC2O4 (Ksp = 1.4e-9)."),
        ("Cu^2+", "C2O4^2-", "CuC2O4", "Copper(II) oxalate", "oxalatului de cupru(II)", "Pale turquoise-blue CuC2O4 precipitate (Ksp = 4.4e-10).", "Precipitat albastru-turcoaz pal de CuC2O4 (Ksp = 4.4e-10)."),
        ("Fe^2+", "C2O4^2-", "FeC2O4", "Iron(II) oxalate", "oxalatului de fier(II)", "Bright canary-yellow FeC2O4 precipitate.", "Precipitat galben-canar strălucitor de FeC2O4."),
        ("La^3+", "C2O4^2-", "La2(C2O4)3", "Lanthanum(III) oxalate", "oxalatului de lantan(III)", "White crystalline lanthanide oxalate (classic rare-earth separation).", "Oxalat alb cristalin de lantanidă (separare clasică a pământurilor rare)."),
        // Sulfites, iodates, thiocyanates, cyanides, arsenates, ferrocyanides, perchlorate
        ("Ca^2+", "SO3^2-", "CaSO3", "Calcium sulfite", "sulfitului de calciu", "White CaSO3 precipitate (flue-gas desulfurization product).", "Precipitat alb de CaSO3 (produs de desulfurare a gazelor de ardere)."),
        ("Ba^2+", "SO3^2-", "BaSO3", "Barium sulfite", "sulfitului de bariu", "White BaSO3 precipitate (dissolves in HCl unlike BaSO4).", "Precipitat alb de BaSO3 (solubil în HCl spre deosebire de BaSO4)."),
        ("Ba^2+", "IO3^-", "Ba(IO3)2", "Barium iodate", "iodatului de bariu", "White crystalline Ba(IO3)2 precipitate (Ksp = 4e-9).", "Precipitat alb cristalin de Ba(IO3)2 (Ksp = 4e-9)."),
        ("Pb^2+", "IO3^-", "Pb(IO3)2", "Lead(II) iodate", "iodatului de plumb(II)", "Heavy white Pb(IO3)2 precipitate (Ksp = 3.7e-13).", "Precipitat alb greu de Pb(IO3)2 (Ksp = 3.7e-13)."),
        ("Ag^+", "IO3^-", "AgIO3", "Silver iodate", "iodatului de argint", "White AgIO3 precipitate (Ksp = 3.2e-8).", "Precipitat alb de AgIO3 (Ksp = 3.2e-8)."),
        ("Ag^+", "SCN^-", "AgSCN", "Silver thiocyanate (Volhard titration)", "tiocianatului de argint (titrare Volhard)", "White curdy AgSCN precipitate (Ksp = 1.0e-12).", "Precipitat alb brânzos de AgSCN (Ksp = 1.0e-12)."),
        ("Cu^+", "SCN^-", "CuSCN", "Copper(I) thiocyanate", "tiocianatului de cupru(I)", "White CuSCN precipitate (Ksp = 1.8e-13).", "Precipitat alb de CuSCN (Ksp = 1.8e-13)."),
        ("Ag^+", "CN^-", "AgCN", "Silver cyanide", "cianurii de argint", "White curdy AgCN precipitate (Ksp = 6e-17).", "Precipitat alb brânzos de AgCN (Ksp = 6e-17)."),
        ("Zn^2+", "CN^-", "Zn(CN)2", "Zinc cyanide", "cianurii de zinc", "White Zn(CN)2 precipitate (Ksp = 8e-12).", "Precipitat alb de Zn(CN)2 (Ksp = 8e-12)."),
        ("Ni^2+", "CN^-", "Ni(CN)2", "Nickel(II) cyanide", "cianurii de nichel(II)", "Pale apple-green Ni(CN)2 precipitate.", "Precipitat verde-măr pal de Ni(CN)2."),
        ("Ag^+", "N3^-", "AgN3", "Silver azide", "azidei de argint", "White sensitive AgN3 precipitate (Ksp = 2.8e-9).", "Precipitat alb sensibil de AgN3 (Ksp = 2.8e-9)."),
        ("Pb^2+", "N3^-", "Pb(N3)2", "Lead(II) azide", "azidei de plumb(II)", "White crystalline primary-explosive Pb(N3)2.", "Cristale albe de azidă de plumb(II) (exploziv primar)."),
        ("Ag^+", "AsO4^3-", "Ag3AsO4", "Silver arsenate", "arseniatului de argint", "Characteristic chocolate-brown Ag3AsO4 (distinguishes AsO4^3- from PO4^3-).", "Precipitat brun-ciocolatiu caracteristic de Ag3AsO4 (distinge AsO4^3- de PO4^3-)."),
        ("Ag^+", "AsO3^3-", "Ag3AsO3", "Silver arsenite", "arsenitului de argint", "Canary-yellow Ag3AsO3 precipitate.", "Precipitat galben-canar de Ag3AsO3."),
        ("Ba^2+", "[SiF6]^2-", "Ba[SiF6]", "Barium hexafluorosilicate", "hexafluorosilicatului de bariu", "White crystalline Ba[SiF6] (separates Ba2+ from Sr2+).", "Precipitat alb cristalin de Ba[SiF6] (separă Ba2+ de Sr2+)."),
        ("K^+", "ClO4^-", "KClO4", "Potassium perchlorate", "percloratului de potasiu", "Sparingly soluble white crystalline KClO4 separates on cooling.", "Se separă KClO4 alb cristalin greu solubil la răcire."),
        ("K^+", "[PtCl6]^2-", "K2[PtCl6]", "Potassium hexachloroplatinate(IV)", "hexacloroplatinatului(IV) de potasiu", "Bright yellow octahedral crystals — classic gravimetric K+ test.", "Cristale octaedrice galben viu — test gravimetric clasic pentru K+."),
        ("Fe^3+", "[Fe(CN)6]^4-", "Fe4[Fe(CN)6]3", "Prussian blue (net ionic)", "albastrului de Prusia (ionic redus)", "Instant intensely deep Prussian-blue pigment precipitate.", "Precipitat instantaneu al pigmentului albastru de Prusia intens închis."),
        ("Cu^2+", "[Fe(CN)6]^4-", "Cu2[Fe(CN)6]", "Copper(II) ferrocyanide (net ionic)", "ferocianurii de cupru(II) (ionic redus)", "Immediate chocolate-brown gelatinous Cu2[Fe(CN)6].", "Precipitat gelatinos brun-ciocolatiu imediat de Cu2[Fe(CN)6]."),
    ];
    for &(cat, an, prod, en, ro, obs, ro_obs) in net_ppts {
        b.push_static(
            Ionic,
            &format!("Net ionic precipitation: {en}"),
            &format!("Reacție ionică redusă: precipitarea {ro}"),
            &[(cat, "aq"), (an, "aq")],
            &[(prod, "s")],
            false,
            "Room temperature, aqueous",
            "Temperatura camerei, apos",
            obs,
            ro_obs,
        );
    }

    // Multi-ion struvite precipitation
    b.push_static(
        Ionic,
        "Net ionic precipitation: Struvite (Mg2+ gravimetric test)",
        "Reacție ionică redusă: precipitarea struvitei (test gravimetric Mg2+)",
        &[("Mg^2+", "aq"), ("NH4^+", "aq"), ("PO4^3-", "aq")],
        &[("MgNH4PO4", "s")],
        false,
        "Room temperature, ammoniacal buffer",
        "Temperatura camerei, tampon amoniacal",
        "White crystalline MgNH4PO4 precipitates specifically confirming Mg2+.",
        "Precipită MgNH4PO4 alb cristalin confirmând specific ionul Mg2+.",
    );

    // 5B. Net ionic redox, acid-base, chromate-dichromate & gas-evolution equations
    let net_ionic_rxns: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], bool, &str, &str, &str, &str)] = &[
        // Permanganate net ionic
        ("Net ionic: Permanganate + Iodide (acidic)", "Reacție ionică redusă: Permanganat + Iodură (acid)", &[("MnO4^-", "aq"), ("I^-", "aq"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("I2", "s"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Violet MnO4- turns dark brown from liberated iodine.", "MnO4- violet devine brun închis din cauza iodului eliberat."),
        ("Net ionic: Permanganate + Bromide (acidic)", "Reacție ionică redusă: Permanganat + Bromură (acid)", &[("MnO4^-", "aq"), ("Br^-", "aq"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("Br2", "aq"), ("H2O", "l")], false, "Warm acidic aqueous, hood", "Apos acid cald, nișă", "Purple permanganate turns reddish-orange aqueous bromine.", "Permanganatul violet devine brom apos roșu-portocaliu."),
        ("Net ionic: Permanganate + Chloride (acidic)", "Reacție ionică redusă: Permanganat + Clorură (acid)", &[("MnO4^-", "aq"), ("Cl^-", "aq"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("Cl2", "g"), ("H2O", "l")], false, "Conc. HCl, fume hood", "HCl conc., nișă", "Purple fades briskly releasing yellow-green chlorine gas.", "Violetul dispare rapid eliberând clor gazos galben-verzui."),
        ("Net ionic: Permanganate + Sulfite (acidic)", "Reacție ionică redusă: Permanganat + Sulfit (acid)", &[("MnO4^-", "aq"), ("SO3^2-", "aq"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("SO4^2-", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Instant decolorization of violet permanganate.", "Decolorare instantanee a permanganatului violet."),
        ("Net ionic: Permanganate + Bisulfite (acidic)", "Reacție ionică redusă: Permanganat + Bisulfit (acid)", &[("MnO4^-", "aq"), ("HSO3^-", "aq"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("SO4^2-", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Purple liquid clears cleanly to colorless Mn2+/SO4^2-.", "Lichidul violet se limpezește curat la Mn2+/SO4^2- incolor."),
        ("Net ionic: Permanganate + Sulfur dioxide", "Reacție ionică redusă: Permanganat + Dioxid de sulf", &[("MnO4^-", "aq"), ("SO2", "g"), ("H2O", "l")], &[("Mn^2+", "aq"), ("SO4^2-", "aq"), ("H^+", "aq")], false, "Room temp, gas bubbling", "Temp. camerei, barbotare gaz", "Violet solution decolorizes while pH drops.", "Soluția violetă se decolorează în timp ce pH-ul scade."),
        ("Net ionic: Permanganate + Nitrite (acidic)", "Reacție ionică redusă: Permanganat + Azotit (acid)", &[("MnO4^-", "aq"), ("NO2^-", "aq"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("NO3^-", "aq"), ("H2O", "l")], false, "Warm acidic aqueous", "Apos acid cald", "Purple drops vanish as nitrite oxidizes cleanly to nitrate.", "Picăturile violete dispar prin oxidarea curată a azotitului la azotat."),
        ("Net ionic: Permanganate + Tin(II) (acidic)", "Reacție ionică redusă: Permanganat + Staniu(II) (acid)", &[("MnO4^-", "aq"), ("Sn^2+", "aq"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("Sn^4+", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Rapid decolorization oxidizing Sn2+ to Sn4+.", "Decolorare rapidă oxidând Sn2+ la Sn4+."),
        ("Net ionic: Permanganate + Hydrogen sulfide (acidic)", "Reacție ionică redusă: Permanganat + Hidrogen sulfurat (acid)", &[("MnO4^-", "aq"), ("H2S", "g"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("S", "s"), ("H2O", "l")], false, "Room temp, acidic aqueous, hood", "Temp. camerei, apos acid, nișă", "Purple clears with cloudy pale yellow sulfur precipitation.", "Violetul se decolorează cu precipitare tulbure de sulf galben pal."),
        ("Net ionic: Permanganate + Ferrocyanide (acidic)", "Reacție ionică redusă: Permanganat + Ferocianură (acid)", &[("MnO4^-", "aq"), ("[Fe(CN)6]^4-", "aq"), ("H^+", "aq")], &[("Mn^2+", "aq"), ("[Fe(CN)6]^3-", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Clean 5:1 oxidation to orange-yellow ferricyanide.", "Oxidare curată 5:1 la fericianură galben-portocalie."),
        ("Net ionic: Permanganate + Mn2+ (Guyard)", "Reacție ionică redusă: Permanganat + Mn2+ (Guyard)", &[("MnO4^-", "aq"), ("Mn^2+", "aq"), ("H2O", "l")], &[("MnO2", "s"), ("H^+", "aq")], false, "Warm neutral aqueous", "Apos neutru cald", "Comproportionation precipitates dark brown MnO2.", "Comproporționarea precipită MnO2 brun închis."),
        ("Net ionic: Permanganate + Iodide (basic -> IO3-)", "Reacție ionică redusă: Permanganat + Iodură (bazic -> IO3-)", &[("MnO4^-", "aq"), ("I^-", "aq"), ("H2O", "l")], &[("MnO2", "s"), ("IO3^-", "aq"), ("OH^-", "aq")], false, "Warm alkaline aqueous", "Apos alcalin cald", "Purple turns into dark brown MnO2 suspension and colorless iodate.", "Violetul trece în suspensie brună de MnO2 și iodat incolor."),
        ("Net ionic: Permanganate + Sulfite (basic -> MnO2)", "Reacție ionică redusă: Permanganat + Sulfit (bazic -> MnO2)", &[("MnO4^-", "aq"), ("SO3^2-", "aq"), ("H2O", "l")], &[("MnO2", "s"), ("SO4^2-", "aq"), ("OH^-", "aq")], false, "Room temp, neutral/basic", "Temp. camerei, neutru/bazic", "Violet clears while depositing dark brown MnO2.", "Violetul dispare depunând MnO2 brun închis."),
        ("Net ionic: Permanganate + Cyanide (basic)", "Reacție ionică redusă: Permanganat + Cianură (bazic)", &[("MnO4^-", "aq"), ("CN^-", "aq"), ("H2O", "l")], &[("MnO2", "s"), ("OCN^-", "aq"), ("OH^-", "aq")], false, "Alkaline aqueous, hood", "Apos alcalin, nișă", "Oxidizes toxic CN- to benign OCN- while precipitating MnO2.", "Oxidează CN- toxic la OCN- precipitând MnO2."),
        ("Net ionic: Permanganate + Sulfite (conc. OH- -> MnO4^2-)", "Reacție ionică redusă: Permanganat + Sulfit (OH- conc. -> MnO4^2-)", &[("MnO4^-", "aq"), ("SO3^2-", "aq"), ("OH^-", "aq")], &[("MnO4^2-", "aq"), ("SO4^2-", "aq"), ("H2O", "l")], false, "Strongly alkaline (>2 M OH-)", "Puternic alcalin (>2 M OH-)", "Instant dramatic color flip from purple MnO4- to emerald-green MnO4^2-.", "Viraj instantaneu spectaculos de la MnO4- violet la MnO4^2- verde-smarald."),
        // Dichromate net ionic
        ("Net ionic: Dichromate + Oxalate (acidic)", "Reacție ionică redusă: Dicromat + Oxalat (acid)", &[("Cr2O7^2-", "aq"), ("C2O4^2-", "aq"), ("H^+", "aq")], &[("Cr^3+", "aq"), ("CO2", "g"), ("H2O", "l")], false, "Warm acidic aqueous", "Apos acid cald", "Orange dichromate turns green while evolving CO2 bubbles.", "Dicromatul portocaliu devine verde degajând bule de CO2."),
        ("Net ionic: Dichromate + Tin(II) (acidic)", "Reacție ionică redusă: Dicromat + Staniu(II) (acid)", &[("Cr2O7^2-", "aq"), ("Sn^2+", "aq"), ("H^+", "aq")], &[("Cr^3+", "aq"), ("Sn^4+", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Bright orange snaps to emerald-green Cr3+.", "Portocaliul viu trece net în Cr3+ verde-smarald."),
        ("Net ionic: Dichromate + Chloride (acidic)", "Reacție ionică redusă: Dicromat + Clorură (acid)", &[("Cr2O7^2-", "aq"), ("Cl^-", "aq"), ("H^+", "aq")], &[("Cr^3+", "aq"), ("Cl2", "g"), ("H2O", "l")], false, "Warm conc. HCl, hood", "HCl conc. cald, nișă", "Orange shifts to dark green releasing yellow-green Cl2.", "Portocaliul trece în verde închis degajând Cl2 galben-verzui."),
        ("Net ionic: Dichromate + Sulfite (acidic)", "Reacție ionică redusă: Dicromat + Sulfit (acid)", &[("Cr2O7^2-", "aq"), ("SO3^2-", "aq"), ("H^+", "aq")], &[("Cr^3+", "aq"), ("SO4^2-", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Immediate orange-to-green reduction.", "Reducere imediată de la portocaliu la verde."),
        ("Net ionic: Dichromate + Sulfur dioxide (acidic)", "Reacție ionică redusă: Dicromat + Dioxid de sulf (acid)", &[("Cr2O7^2-", "aq"), ("SO2", "g"), ("H^+", "aq")], &[("Cr^3+", "aq"), ("SO4^2-", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Orange dichromate turns green confirming SO2 gas.", "Dicromatul portocaliu devine verde confirmând SO2 gazos."),
        ("Net ionic: Dichromate + Nitrite (acidic)", "Reacție ionică redusă: Dicromat + Azotit (acid)", &[("Cr2O7^2-", "aq"), ("NO2^-", "aq"), ("H^+", "aq")], &[("Cr^3+", "aq"), ("NO3^-", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Orange Cr(VI) reduces smoothly to green Cr(III).", "Cr(VI) portocaliu se reduce lin la Cr(III) verde."),
        ("Net ionic: Dichromate + Ethanol (breathalyzer)", "Reacție ionică redusă: Dicromat + Etanol (etilotest)", &[("Cr2O7^2-", "aq"), ("C2H5OH", "aq"), ("H^+", "aq")], &[("Cr^3+", "aq"), ("CH3COOH", "aq"), ("H2O", "l")], false, "Warm acidic aqueous", "Apos acid cald", "Orange-to-green color change proportional to ethanol concentration.", "Schimbare portocaliu-verde proporțională cu concentrația de etanol."),
        ("Net ionic: Dichromate + Hydrogen sulfide", "Reacție ionică redusă: Dicromat + Hidrogen sulfurat", &[("Cr2O7^2-", "aq"), ("H2S", "g"), ("H^+", "aq")], &[("Cr^3+", "aq"), ("S", "s"), ("H2O", "l")], false, "Room temp, acidic aqueous, hood", "Temp. camerei, apos acid, nișă", "Turns green and milky with precipitated yellow sulfur.", "Devine verde și lăptos cu sulf galben precipitat."),
        // Chromate <-> Dichromate & Acid-Base / Gas net ionic
        ("Chromate to dichromate equilibrium (acidification)", "Echilibru cromat-dicromat (acidulare)", &[("CrO4^2-", "aq"), ("H^+", "aq")], &[("Cr2O7^2-", "aq"), ("H2O", "l")], true, "Acidify with H2SO4/HNO3", "Acidulare cu H2SO4/HNO3", "Bright lemon-yellow chromate instantly flips to deep orange dichromate.", "Cromatul galben-lămâie virează instantaneu în dicromat portocaliu intens."),
        ("Dichromate to chromate equilibrium (alkalinization)", "Echilibru dicromat-cromat (alcalinizare)", &[("Cr2O7^2-", "aq"), ("OH^-", "aq")], &[("CrO4^2-", "aq"), ("H2O", "l")], true, "Add NaOH/KOH(aq)", "Adaos de NaOH/KOH(aq)", "Deep orange dichromate snaps back to bright yellow chromate.", "Dicromatul portocaliu revine instantaneu la cromat galben strălucitor."),
        ("Net ionic: Iron(III) + Iodide", "Reacție ionică redusă: Fier(III) + Iodură", &[("Fe^3+", "aq"), ("I^-", "aq")], &[("Fe^2+", "aq"), ("I2", "aq")], false, "Room temp, aqueous (E0 = +0.23 V)", "Temp. camerei, apos (E0 = +0.23 V)", "Pale yellow solution deepens to amber-brown iodine.", "Soluția galben pal se intensifică la iod brun-chihlimbar."),
        ("Net ionic: Iron(III) + Tin(II)", "Reacție ionică redusă: Fier(III) + Staniu(II)", &[("Fe^3+", "aq"), ("Sn^2+", "aq")], &[("Fe^2+", "aq"), ("Sn^4+", "aq")], false, "Room temp, acidic (E0 = +0.62 V)", "Temp. camerei, acid (E0 = +0.62 V)", "Yellow Fe3+ bleaches to nearly colorless Fe2+.", "Fe3+ galben se decolorează la Fe2+ aproape incolor."),
        ("Net ionic: Iron(III) + Copper (etching)", "Reacție ionică redusă: Fier(III) + Cupru (corodare)", &[("Fe^3+", "aq"), ("Cu", "s")], &[("Fe^2+", "aq"), ("Cu^2+", "aq")], false, "Room temp, aqueous (E0 = +0.43 V)", "Temp. camerei, apos (E0 = +0.43 V)", "Copper dissolves turning yellow ferric solution green-blue.", "Cuprul se dizolvă virând soluția ferică galbenă în verde-albastru."),
        ("Net ionic: Copper(II) + Iodide", "Reacție ionică redusă: Cupru(II) + Iodură", &[("Cu^2+", "aq"), ("I^-", "aq")], &[("CuI", "s"), ("I2", "s")], false, "Room temp, aqueous", "Temp. camerei, apos", "Blue Cu2+ forms murky brown mix of white CuI and dark I2.", "Cu2+ albastru formează amestec brun tulbure de CuI alb și I2 închis."),
        ("Net ionic: Silver + Conc. nitrate (to NO2)", "Reacție ionică redusă: Argint + Azotat conc. (la NO2)", &[("Ag", "s"), ("NO3^-", "aq"), ("H^+", "aq")], &[("Ag^+", "aq"), ("NO2", "g"), ("H2O", "l")], false, "Conc. HNO3, fume hood", "HNO3 conc., nișă", "Silver dissolves cleanly evolving brown NO2 fumes.", "Argintul se dizolvă curat degajând vapori bruni de NO2."),
        ("Net ionic: Silver + Dilute nitrate (to NO)", "Reacție ionică redusă: Argint + Azotat diluat (la NO)", &[("Ag", "s"), ("NO3^-", "aq"), ("H^+", "aq")], &[("Ag^+", "aq"), ("NO", "g"), ("H2O", "l")], false, "Warm dilute HNO3, hood", "HNO3 diluat cald, nișă", "Silver dissolves releasing colorless NO bubbles.", "Argintul se dizolvă degajând bule incolore de NO."),
        ("Net ionic: Zinc + Nitrate in strong alkali (Devarda test)", "Reacție ionică redusă: Zinc + Azotat în bază tare (test Devarda)", &[("Zn", "s"), ("NO3^-", "aq"), ("OH^-", "aq"), ("H2O", "l")], &[("[Zn(OH)4]^2-", "aq"), ("NH3", "g")], false, "Warm conc. NaOH, fume hood", "NaOH conc. cald, nișă", "Classic nitrate test evolving pungent NH3 gas turning red litmus blue.", "Test clasic pentru azotați ce degajă NH3 înțepător albăstrind turnesolul roșu."),
        ("Net ionic: Aluminum + Nitrate in strong alkali (Devarda)", "Reacție ionică redusă: Aluminiu + Azotat în bază tare", &[("Al", "s"), ("NO3^-", "aq"), ("OH^-", "aq"), ("H2O", "l")], &[("[Al(OH)4]^-", "aq"), ("NH3", "g")], false, "Warm conc. NaOH, fume hood", "NaOH conc. cald, nișă", "Quantitative alkaline nitrate reduction liberating NH3.", "Reducere alcalină cantitativă a azotatului cu degajare de NH3."),
        ("Net ionic: Chlorate + Iodide (acidic)", "Reacție ionică redusă: Clorat + Iodură (acid)", &[("ClO3^-", "aq"), ("I^-", "aq"), ("H^+", "aq")], &[("Cl^-", "aq"), ("I2", "s"), ("H2O", "l")], false, "Warm acidic aqueous", "Apos acid cald", "Six-electron oxidation liberating abundant brown iodine.", "Oxidare cu șase electroni eliberând iod brun din abundență."),
        ("Net ionic: Bromate + Bromide (acidic)", "Reacție ionică redusă: Bromat + Bromură (acid)", &[("BrO3^-", "aq"), ("Br^-", "aq"), ("H^+", "aq")], &[("Br2", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous, hood", "Temp. camerei, apos acid, nișă", "Instant snap from colorless to orange-red bromine.", "Viraj instantaneu din incolor în brom roșu-portocaliu."),
        ("Net ionic: Iodate + Iodide (acidic)", "Reacție ionică redusă: Iodat + Iodură (acid)", &[("IO3^-", "aq"), ("I^-", "aq"), ("H^+", "aq")], &[("I2", "s"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Quantitative comproportionation releasing dark iodine.", "Comproporționare cantitativă eliberând iod închis."),
        ("Net ionic: Iodate + Bisulfite (iodine clock)", "Reacție ionică redusă: Iodat + Bisulfit (ceas cu iod)", &[("IO3^-", "aq"), ("HSO3^-", "aq")], &[("I^-", "aq"), ("SO4^2-", "aq"), ("H^+", "aq")], false, "Room temp, Landolt clock", "Temp. camerei, ceasul Landolt", "Slow induction step generating iodide prior to sudden starch flash.", "Etapa lentă de inducție generând iodură înaintea virajului cu amidon."),
        ("Net ionic: Hypochlorite + Chloride (bleach + acid)", "Reacție ionică redusă: Hipoclorit + Clorură (clor + acid)", &[("ClO^-", "aq"), ("Cl^-", "aq"), ("H^+", "aq")], &[("Cl2", "g"), ("H2O", "l")], false, "Room temp, hazard (fume hood)", "Temp. camerei, pericol (nișă)", "Immediate hazardous evolution of yellow-green chlorine gas.", "Degajare periculoasă imediată de clor gazos galben-verzui."),
        ("Net ionic: Chlorine cold alkali disproportionation", "Reacție ionică redusă: Disproporționare Cl2 în bază rece", &[("Cl2", "g"), ("OH^-", "aq")], &[("Cl^-", "aq"), ("ClO^-", "aq"), ("H2O", "l")], false, "0-20 C, dilute OH-", "0-20 C, OH- diluat", "Forms active hypochlorite bleach anion cleanly.", "Formează curat anionul hipoclorit activ."),
        ("Net ionic: Chlorine hot alkali disproportionation", "Reacție ionică redusă: Disproporționare Cl2 în bază fierbinte", &[("Cl2", "g"), ("OH^-", "aq")], &[("Cl^-", "aq"), ("ClO3^-", "aq"), ("H2O", "l")], false, "70-80 C, conc. OH-", "70-80 C, OH- conc.", "Produces 5:1 chloride-to-chlorate ratio.", "Produce clorură și clorat în raport 5:1."),
        ("Net ionic: Bromine hot alkali disproportionation", "Reacție ionică redusă: Disproporționare Br2 în bază fierbinte", &[("Br2", "l"), ("OH^-", "aq")], &[("Br^-", "aq"), ("BrO3^-", "aq"), ("H2O", "l")], false, "60-80 C, conc. OH-", "60-80 C, OH- conc.", "Orange bromine clears into colorless bromide and bromate.", "Bromul portocaliu se limpezește în bromură și bromat incolore."),
        ("Net ionic: Iodine alkali disproportionation", "Reacție ionică redusă: Disproporționare I2 în bază", &[("I2", "s"), ("OH^-", "aq")], &[("I^-", "aq"), ("IO3^-", "aq"), ("H2O", "l")], false, "Room temp, aqueous OH-", "Temp. camerei, OH- apos", "Dark iodine dissolves completely to colorless iodide/iodate.", "Iodul închis se dizolvă complet în iodură și iodat incolore."),
        ("Net ionic: H2O2 + Iron(II) (acidic)", "Reacție ionică redusă: H2O2 + Fier(II) (acid)", &[("H2O2", "aq"), ("Fe^2+", "aq"), ("H^+", "aq")], &[("Fe^3+", "aq"), ("H2O", "l")], false, "Room temp, acidic (Fenton chemistry)", "Temp. camerei, acid (chimia Fenton)", "Rapid shift from pale green Fe2+ to golden Fe3+.", "Trecere rapidă de la Fe2+ verde pal la Fe3+ auriu."),
        ("Net ionic: H2O2 + Iodide (acidic)", "Reacție ionică redusă: H2O2 + Iodură (acid)", &[("H2O2", "aq"), ("I^-", "aq"), ("H^+", "aq")], &[("I2", "aq"), ("H2O", "l")], false, "Room temp, acidic aqueous", "Temp. camerei, apos acid", "Clear solution turns deep amber-brown as I2 forms.", "Soluția limpede devine brun-chihlimbar intens prin formarea I2."),
        ("Net ionic: H2O2 + Chromite to chromate", "Reacție ionică redusă: H2O2 + Cromit la cromat", &[("H2O2", "aq"), ("[Cr(OH)4]^-", "aq"), ("OH^-", "aq")], &[("CrO4^2-", "aq"), ("H2O", "l")], false, "Warm alkaline aqueous", "Apos alcalin cald", "Emerald-green Cr(III) brightens sharply to lemon-yellow CrO4^2-.", "Cr(III) verde-smarald virează net în CrO4^2- galben-lămâie."),
        ("Net ionic: Persulfate + Iodide", "Reacție ionică redusă: Persulfat + Iodură", &[("S2O8^2-", "aq"), ("I^-", "aq")], &[("SO4^2-", "aq"), ("I2", "aq")], false, "Room temp, kinetics clock", "Temp. camerei, ceas cinetic", "Colorless mixture gradually darkens brown from I2.", "Amestecul incolor se închide treptat la brun datorită I2."),
        ("Net ionic: Persulfate + Mn2+ to permanganate", "Reacție ionică redusă: Persulfat + Mn2+ la permanganat", &[("S2O8^2-", "aq"), ("Mn^2+", "aq"), ("H2O", "l")], &[("SO4^2-", "aq"), ("MnO4^-", "aq"), ("H^+", "aq")], false, "Warm, Ag+ catalyst", "Cald, catalizator Ag+", "Colorless Mn2+ blooms into brilliant violet permanganate.", "Mn2+ incolor virează într-un permanganat violet strălucitor."),
        ("Net ionic: Cerium(IV) + Iron(II)", "Reacție ionică redusă: Ceriu(IV) + Fier(II)", &[("Ce^4+", "aq"), ("Fe^2+", "aq")], &[("Ce^3+", "aq"), ("Fe^3+", "aq")], false, "Room temp, acidic (E0 = +0.95 V)", "Temp. camerei, acid (E0 = +0.95 V)", "Fast single-electron stoichiometric titration reaction.", "Reacție rapidă de titrare stoechiometrică cu un electron."),
        ("Net ionic: Zinc + Copper(II) (Daniell cell)", "Reacție ionică redusă: Zinc + Cupru(II) (pila Daniell)", &[("Zn", "s"), ("Cu^2+", "aq")], &[("Zn^2+", "aq"), ("Cu", "s")], false, "Room temp, E0 = +1.10 V", "Temp. camerei, E0 = +1.10 V", "Red-brown Cu deposits while blue Cu2+ fades colorless.", "Se depune Cu roșu-brun în timp ce Cu2+ albastru se decolorează."),
        ("Net ionic: Copper + Silver(I)", "Reacție ionică redusă: Cupru + Argint(I)", &[("Cu", "s"), ("Ag^+", "aq")], &[("Cu^2+", "aq"), ("Ag", "s")], false, "Room temp, E0 = +0.46 V", "Temp. camerei, E0 = +0.46 V", "Lustrous silver needles grow as colorless liquid turns blue.", "Cresc ace lucioase de argint iar lichidul incolor devine albastru."),
        ("Net ionic: Iron + Copper(II)", "Reacție ionică redusă: Fier + Cupru(II)", &[("Fe", "s"), ("Cu^2+", "aq")], &[("Fe^2+", "aq"), ("Cu", "s")], false, "Room temp, E0 = +0.78 V", "Temp. camerei, E0 = +0.78 V", "Copper plates onto iron as blue shifts to pale green.", "Cuprul se depune pe fier, iar albastrul trece în verde pal."),
        ("Net ionic: Aluminum + Alkaline water (H2 generation)", "Reacție ionică redusă: Aluminiu + Apă alcalină (generare H2)", &[("Al", "s"), ("OH^-", "aq"), ("H2O", "l")], &[("[Al(OH)4]^-", "aq"), ("H2", "g")], false, "Room temp to warm, strong base", "Temp. camerei la cald, bază tare", "Vigorous exothermic H2 bubbling dissolves aluminum foil completely.", "Barbotare exotermă viguroasă de H2 dizolvând complet folia de aluminiu."),
        ("Net ionic: Zinc + Alkaline water (H2 generation)", "Reacție ionică redusă: Zinc + Apă alcalină (generare H2)", &[("Zn", "s"), ("OH^-", "aq"), ("H2O", "l")], &[("[Zn(OH)4]^2-", "aq"), ("H2", "g")], false, "Warm strong NaOH/KOH", "NaOH/KOH tare cald", "Zinc dissolves with steady H2 bubbles into clear zincate.", "Zincul se dizolvă cu bule constante de H2 în zincat limpede."),
        ("Net ionic: Silicon + Alkaline water (H2 generation)", "Reacție ionică redusă: Siliciu + Apă alcalină (generare H2)", &[("Si", "s"), ("OH^-", "aq"), ("H2O", "l")], &[("SiO3^2-", "aq"), ("H2", "g")], false, "Warm conc. NaOH", "NaOH conc. cald", "Silicon etches briskly releasing 2 mol H2 per mol Si.", "Siliciul se atacă vioi degajând 2 mol H2 per mol Si."),
        ("Net ionic: Chlorine + Bromide", "Reacție ionică redusă: Clor + Bromură", &[("Cl2", "aq"), ("Br^-", "aq")], &[("Cl^-", "aq"), ("Br2", "aq")], false, "Room temp, E0 = +0.29 V", "Temp. camerei, E0 = +0.29 V", "Colorless liquid turns warm orange-brown from free bromine.", "Lichidul incolor devine portocaliu-brun datorită bromului liber."),
        ("Net ionic: Chlorine + Iodide", "Reacție ionică redusă: Clor + Iodură", &[("Cl2", "aq"), ("I^-", "aq")], &[("Cl^-", "aq"), ("I2", "aq")], false, "Room temp, E0 = +0.82 V", "Temp. camerei, E0 = +0.82 V", "Immediate darkening to amber-brown aqueous iodine.", "Întunecare imediată la iod apos brun-chihlimbar."),
        ("Net ionic: Bromine + Iodide", "Reacție ionică redusă: Brom + Iodură", &[("Br2", "aq"), ("I^-", "aq")], &[("Br^-", "aq"), ("I2", "aq")], false, "Room temp, E0 = +0.53 V", "Temp. camerei, E0 = +0.53 V", "Orange bromine shifts to darker brown iodine.", "Bromul portocaliu trece în iod brun mai închis."),
        ("Net ionic: Sulfite + Acid (SO2 evolution)", "Reacție ionică redusă: Sulfit + Acid (degajare SO2)", &[("SO3^2-", "aq"), ("H^+", "aq")], &[("SO2", "g"), ("H2O", "l")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Sharp burnt-match SO2 gas bubbles out immediately.", "SO2 gazos înțepător cu miros de chibrit ars barbotează imediat."),
        ("Net ionic: Bisulfite + Acid (SO2 evolution)", "Reacție ionică redusă: Bisulfit + Acid (degajare SO2)", &[("HSO3^-", "aq"), ("H^+", "aq")], &[("SO2", "g"), ("H2O", "l")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Brisk colorless SO2 gas evolution.", "Degajare vioaie de SO2 gazos incolor."),
        ("Net ionic: Sulfide + Acid (H2S evolution)", "Reacție ionică redusă: Sulfură + Acid (degajare H2S)", &[("S^2-", "aq"), ("H^+", "aq")], &[("H2S", "g")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Immediate bubbling of toxic rotten-egg H2S gas.", "Barbotare imediată de H2S gazos toxic cu miros de ouă stricate."),
        ("Net ionic: Hydrosulfide + Acid (H2S evolution)", "Reacție ionică redusă: Hidrogenosulfură + Acid (degajare H2S)", &[("HS^-", "aq"), ("H^+", "aq")], &[("H2S", "g")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Rapid release of toxic flammable H2S gas.", "Eliberare rapidă de H2S gazos toxic și inflamabil."),
        ("Net ionic: Cyanide + Acid (HCN evolution)", "Reacție ionică redusă: Cianură + Acid (degajare HCN)", &[("CN^-", "aq"), ("H^+", "aq")], &[("HCN", "g")], false, "Room temp, sealed hood (lethal)", "Temp. camerei, nișă etanșă (letal)", "Immediate hazardous release of lethal HCN gas.", "Degajare periculoasă imediată de HCN gazos letal."),
        ("Net ionic: Thiosulfate + Acid (sulfur clock)", "Reacție ionică redusă: Tiosulfat + Acid (ceasul cu sulf)", &[("S2O3^2-", "aq"), ("H^+", "aq")], &[("S", "s"), ("SO2", "g"), ("H2O", "l")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Turns milky yellow with colloidal S while emitting SO2.", "Devine galben lăptos cu sulf coloidal degajând SO2."),
        ("Net ionic: Limestone dissolution in acid", "Reacție ionică redusă: Dizolvarea calcarului în acid", &[("CaCO3", "s"), ("H^+", "aq")], &[("Ca^2+", "aq"), ("H2O", "l"), ("CO2", "g")], false, "Room temperature, aqueous", "Temperatura camerei, apos", "Marble fizzes briskly dissolving into clear Ca2+(aq).", "Marmura face efervescență vioaie dizolvându-se în Ca2+(aq) limpede."),
        ("Net ionic: Iron(II) sulfide dissolution in acid", "Reacție ionică redusă: Dizolvarea FeS în acid", &[("FeS", "s"), ("H^+", "aq")], &[("Fe^2+", "aq"), ("H2S", "g")], false, "Room temperature, fume hood", "Temperatura camerei, nișă", "Black FeS dissolves to pale green Fe2+ liberating H2S.", "FeS negru se dizolvă în Fe2+ verde pal eliberând H2S."),
    ];
    for &(en, ro, r, p, rev, cond, ro_cond, obs, ro_obs) in net_ionic_rxns {
        b.push_static(Ionic, en, ro, r, p, rev, cond, ro_cond, obs, ro_obs);
    }

    // 5C. Standard Electrochemical Reduction & Oxidation Half-Reactions with e^-
    let half_reactions: &[(&str, &str, &[(&str, &'static str)], &[(&str, &'static str)], &str, &str, &str, &str)] = &[
        // Reductions (Ox + n e^- <=> Red)
        ("Half-reaction: Fluorine reduction", "Semireacție: reducerea fluorului", &[("F2", "g"), ("e^-", "aq")], &[("F^-", "aq")], "Aqueous, E0 = +2.87 V vs SHE", "Apos, E0 = +2.87 V vs SHE", "Strongest elemental chemical oxidizing half-cell.", "Cea mai puternică semicelulă elementară oxidantă."),
        ("Half-reaction: Peroxodisulfate reduction", "Semireacție: reducerea peroxodisulfatului", &[("S2O8^2-", "aq"), ("e^-", "aq")], &[("SO4^2-", "aq")], "Aqueous, E0 = +2.01 V vs SHE", "Apos, E0 = +2.01 V vs SHE", "Powerful two-electron persulfate oxidant half-cell.", "Semicelulă oxidantă puternică de persulfat cu 2 electroni."),
        ("Half-reaction: Cobalt(III) reduction", "Semireacție: reducerea cobaltului(III)", &[("Co^3+", "aq"), ("e^-", "aq")], &[("Co^2+", "aq")], "Acidic aqueous, E0 = +1.92 V vs SHE", "Apos acid, E0 = +1.92 V vs SHE", "Uncomplexed Co3+ is strong enough to oxidize water to O2.", "Co3+ necomplexat este destul de puternic încât să oxideze apa la O2."),
        ("Half-reaction: Hydrogen peroxide reduction (acidic)", "Semireacție: reducerea apei oxigenate (acid)", &[("H2O2", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("H2O", "l")], "Acidic aqueous, E0 = +1.78 V vs SHE", "Apos acid, E0 = +1.78 V vs SHE", "Strong clean oxidizing half-cell yielding only water.", "Semicelulă oxidantă puternică și curată, producând doar apă."),
        ("Half-reaction: Cerium(IV) reduction", "Semireacție: reducerea ceriului(IV)", &[("Ce^4+", "aq"), ("e^-", "aq")], &[("Ce^3+", "aq")], "Acidic aqueous, E0 = +1.72 V vs SHE", "Apos acid, E0 = +1.72 V vs SHE", "Clean single-electron reduction used in cerimetric titrations.", "Reducere curată cu un electron folosită în cerimetrie."),
        ("Half-reaction: Permanganate reduction to MnO2 (acidic)", "Semireacție: reducerea permanganatului la MnO2 (acid)", &[("MnO4^-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("MnO2", "s"), ("H2O", "l")], "Acidic aqueous, E0 = +1.70 V vs SHE", "Apos acid, E0 = +1.70 V vs SHE", "Three-electron permanganate half-cell precipitating brown MnO2.", "Semicelulă de permanganat cu 3 electroni precipitând MnO2 brun."),
        ("Half-reaction: Lead(IV) oxide cathode (lead-acid battery)", "Semireacție: catodul PbO2 (acumulator cu plumb)", &[("PbO2", "s"), ("SO4^2-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("PbSO4", "s"), ("H2O", "l")], "H2SO4 battery, E0 = +1.69 V vs SHE", "Acumulator H2SO4, E0 = +1.69 V vs SHE", "Positive plate discharge half-reaction in automotive batteries.", "Semireacția de descărcare a plăcii pozitive din bateriile auto."),
        ("Half-reaction: Gold(I) reduction", "Semireacție: reducerea aurului(I)", &[("Au^+", "aq"), ("e^-", "aq")], &[("Au", "s")], "Aqueous, E0 = +1.69 V vs SHE", "Apos, E0 = +1.69 V vs SHE", "Noble-metal single-electron reduction to metallic gold.", "Reducere cu un electron la aur metalic."),
        ("Half-reaction: Gold(III) reduction", "Semireacție: reducerea aurului(III)", &[("Au^3+", "aq"), ("e^-", "aq")], &[("Au", "s")], "Aqueous, E0 = +1.50 V vs SHE", "Apos, E0 = +1.50 V vs SHE", "Three-electron noble-metal reduction to lustrous gold.", "Reducere cu 3 electroni a metalului nobil la aur lucios."),
        ("Half-reaction: Hypochlorous acid reduction", "Semireacție: reducerea acidului hipocloros", &[("HClO", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("Cl^-", "aq"), ("H2O", "l")], "Acidic aqueous, E0 = +1.48 V vs SHE", "Apos acid, E0 = +1.48 V vs SHE", "Active disinfectant reduction half-cell of chlorinated water.", "Semicelula activă dezinfectantă a apei clorurate."),
        ("Half-reaction: Bromate reduction to bromine", "Semireacție: reducerea bromatului la brom", &[("BrO3^-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("Br2", "l"), ("H2O", "l")], "Acidic aqueous, E0 = +1.48 V vs SHE", "Apos acid, E0 = +1.48 V vs SHE", "Five-electron per Br reduction driving Belousov-Zhabotinsky oscillators.", "Reducere cu 5 electroni per Br activă în oscilatorul Belousov-Jabotinski."),
        ("Half-reaction: Lead(IV) oxide reduction to Pb2+", "Semireacție: reducerea PbO2 la Pb2+", &[("PbO2", "s"), ("H^+", "aq"), ("e^-", "aq")], &[("Pb^2+", "aq"), ("H2O", "l")], "Acidic aqueous, E0 = +1.46 V vs SHE", "Apos acid, E0 = +1.46 V vs SHE", "Strong oxidizing cathode dissolving brown PbO2 in acid.", "Catod oxidant puternic ce dizolvă PbO2 brun în mediu acid."),
        ("Half-reaction: Chlorate reduction to chloride", "Semireacție: reducerea cloratului la clorură", &[("ClO3^-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("Cl^-", "aq"), ("H2O", "l")], "Acidic aqueous, E0 = +1.45 V vs SHE", "Apos acid, E0 = +1.45 V vs SHE", "Six-electron reduction of chlorate in acidic solution.", "Reducere cu 6 electroni a cloratului în soluție acidă."),
        ("Half-reaction: Chlorine reduction", "Semireacție: reducerea clorului", &[("Cl2", "g"), ("e^-", "aq")], &[("Cl^-", "aq")], "Aqueous, E0 = +1.36 V vs SHE", "Apos, E0 = +1.36 V vs SHE", "Standard halogen reduction half-cell to chloride.", "Semicelulă standard de reducere a clorului la clorură."),
        ("Half-reaction: Oxygen reduction (acidic fuel-cell ORR)", "Semireacție: reducerea oxigenului (catod pilă PEM)", &[("O2", "g"), ("H^+", "aq"), ("e^-", "aq")], &[("H2O", "l")], "Acidic aqueous, E0 = +1.23 V vs SHE", "Apos acid, E0 = +1.23 V vs SHE", "Four-electron cathodic oxygen reduction reaction in PEM fuel cells.", "Reacția catodică de reducere cu 4 electroni a oxigenului în pilele PEM."),
        ("Half-reaction: Manganese dioxide reduction (acidic)", "Semireacție: reducerea dioxidului de mangan (acid)", &[("MnO2", "s"), ("H^+", "aq"), ("e^-", "aq")], &[("Mn^2+", "aq"), ("H2O", "l")], "Acidic aqueous, E0 = +1.23 V vs SHE", "Apos acid, E0 = +1.23 V vs SHE", "Dissolves dark brown MnO2 to pale pink Mn2+.", "Dizolvă MnO2 brun închis în Mn2+ roz pal."),
        ("Half-reaction: Iodate reduction to iodine", "Semireacție: reducerea iodatului la iod", &[("IO3^-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("I2", "s"), ("H2O", "l")], "Acidic aqueous, E0 = +1.20 V vs SHE", "Apos acid, E0 = +1.20 V vs SHE", "Ten-electron cathodic half-cell precipitating dark I2.", "Semicelulă catodică cu 10 electroni precipitând I2 închis."),
        ("Half-reaction: Platinum(II) reduction", "Semireacție: reducerea platinei(II)", &[("Pt^2+", "aq"), ("e^-", "aq")], &[("Pt", "s")], "Aqueous, E0 = +1.18 V vs SHE", "Apos, E0 = +1.18 V vs SHE", "Noble platinum electroplating reduction half-cell.", "Semicelulă de reducere pentru platinare galvanică."),
        ("Half-reaction: Bromine reduction", "Semireacție: reducerea bromului", &[("Br2", "l"), ("e^-", "aq")], &[("Br^-", "aq")], "Aqueous, E0 = +1.07 V vs SHE", "Apos, E0 = +1.07 V vs SHE", "Red-brown bromine reduces cleanly to colorless bromide.", "Bromul roșu-brun se reduce curat la bromură incoloră."),
        ("Half-reaction: Tetrachloroaurate(III) reduction", "Semireacție: reducerea tetracloroauratului(III)", &[("[AuCl4]^-", "aq"), ("e^-", "aq")], &[("Au", "s"), ("Cl^-", "aq")], "Acidic Cl-, E0 = +1.00 V vs SHE", "Cl- acid, E0 = +1.00 V vs SHE", "Chloride complexation lowers Au potential by 0.50 V (enables aqua regia).", "Complexarea cu Cl- scade potențialul Au cu 0.50 V (explică apa regală)."),
        ("Half-reaction: Vanadium(V) to V(IV) (vanadium flow battery)", "Semireacție: vanadiu(V) la V(IV) (baterie cu flux)", &[("VO2^+", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("VO^2+", "aq"), ("H2O", "l")], "Acidic VRFB cathode, E0 = +1.00 V vs SHE", "Catod VRFB acid, E0 = +1.00 V vs SHE", "Bright yellow VO2^+ (V(V)) reduces to vivid sky-blue VO^2+ (V(IV)) in grid batteries.", "VO2^+ galben viu (V(V)) se reduce la VO^2+ albastru-cer (V(IV)) în bateriile de rețea."),
        ("Half-reaction: Nitrate reduction to NO (dilute HNO3)", "Semireacție: reducerea azotatului la NO (HNO3 diluat)", &[("NO3^-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("NO", "g"), ("H2O", "l")], "Acidic aqueous, E0 = +0.96 V vs SHE", "Apos acid, E0 = +0.96 V vs SHE", "Three-electron reduction explaining dissolution of Cu and Ag.", "Reducere cu 3 electroni ce explică dizolvarea Cu și Ag."),
        ("Half-reaction: Palladium(II) reduction", "Semireacție: reducerea paladiului(II)", &[("Pd^2+", "aq"), ("e^-", "aq")], &[("Pd", "s")], "Aqueous, E0 = +0.95 V vs SHE", "Apos, E0 = +0.95 V vs SHE", "Noble-metal reduction depositing lustrous palladium.", "Reducere a metalului nobil depunând paladiu lucios."),
        ("Half-reaction: Hypochlorite reduction (basic)", "Semireacție: reducerea hipocloritului (bazic)", &[("ClO^-", "aq"), ("H2O", "l"), ("e^-", "aq")], &[("Cl^-", "aq"), ("OH^-", "aq")], "Alkaline aqueous, E0 = +0.89 V vs SHE", "Apos alcalin, E0 = +0.89 V vs SHE", "Alkaline bleach oxidation half-cell.", "Semicelulă oxidantă alcalină a hipocloritului."),
        ("Half-reaction: Nitrate reduction to ammonium", "Semireacție: reducerea azotatului la amoniu", &[("NO3^-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("NH4^+", "aq"), ("H2O", "l")], "Very dilute acid, E0 = +0.88 V vs SHE", "Acid foarte diluat, E0 = +0.88 V vs SHE", "Eight-electron deep reduction achieved by Zn/Mg.", "Reducere profundă cu 8 electroni realizată de Zn/Mg."),
        ("Half-reaction: Mercury(II) reduction", "Semireacție: reducerea mercurului(II)", &[("Hg^2+", "aq"), ("e^-", "aq")], &[("Hg", "l")], "Aqueous, E0 = +0.85 V vs SHE", "Apos, E0 = +0.85 V vs SHE", "Two-electron reduction yielding liquid metallic mercury.", "Reducere cu 2 electroni producând mercur metalic lichid."),
        ("Half-reaction: Silver(I) reduction", "Semireacție: reducerea argintului(I)", &[("Ag^+", "aq"), ("e^-", "aq")], &[("Ag", "s")], "Aqueous, E0 = +0.80 V vs SHE", "Apos, E0 = +0.80 V vs SHE", "Deposits bright metallic silver mirror/crystals at cathode.", "Depune oglindă sau cristale strălucitoare de argint la catod."),
        ("Half-reaction: Mercury(I) reduction", "Semireacție: reducerea mercurului(I)", &[("Hg2^2+", "aq"), ("e^-", "aq")], &[("Hg", "l")], "Aqueous, E0 = +0.80 V vs SHE", "Apos, E0 = +0.80 V vs SHE", "Dimeric mercurous cation reduces cleanly to liquid Hg.", "Cationul mercuros dimeric se reduce curat la Hg lichid."),
        ("Half-reaction: Nitrate reduction to NO2 (conc. HNO3)", "Semireacție: reducerea azotatului la NO2 (HNO3 conc.)", &[("NO3^-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("NO2", "g"), ("H2O", "l")], "Conc. acid, E0 = +0.80 V vs SHE", "Acid conc., E0 = +0.80 V vs SHE", "One-electron reduction producing dense brown NO2 fumes.", "Reducere cu un electron producând vapori denși bruni de NO2."),
        ("Half-reaction: Iron(III) reduction to iron(II)", "Semireacție: reducerea fierului(III) la fier(II)", &[("Fe^3+", "aq"), ("e^-", "aq")], &[("Fe^2+", "aq")], "Aqueous, E0 = +0.77 V vs SHE", "Apos, E0 = +0.77 V vs SHE", "Fast outer-sphere redox couple shifting amber to pale green.", "Cuplu redox rapid ce virează chihlimbarul în verde pal."),
        ("Half-reaction: Permanganate reduction (alkaline -> MnO2)", "Semireacție: reducerea permanganatului (alcalin -> MnO2)", &[("MnO4^-", "aq"), ("H2O", "l"), ("e^-", "aq")], &[("MnO2", "s"), ("OH^-", "aq")], "Neutral/basic, E0 = +0.60 V vs SHE", "Neutru/bazic, E0 = +0.60 V vs SHE", "Three-electron alkaline reduction precipitating dark brown MnO2.", "Reducere alcalină cu 3 electroni precipitând MnO2 brun închis."),
        ("Half-reaction: Permanganate to manganate (conc. OH-)", "Semireacție: permanganat la manganat (OH- conc.)", &[("MnO4^-", "aq"), ("e^-", "aq")], &[("MnO4^2-", "aq")], "Strongly alkaline, E0 = +0.56 V vs SHE", "Puternic alcalin, E0 = +0.56 V vs SHE", "Single-electron reduction turning purple solution emerald green.", "Reducere cu un electron virând soluția violetă în verde-smarald."),
        ("Half-reaction: Iodine reduction", "Semireacție: reducerea iodului", &[("I2", "s"), ("e^-", "aq")], &[("I^-", "aq")], "Aqueous, E0 = +0.54 V vs SHE", "Apos, E0 = +0.54 V vs SHE", "Brown iodine reduces to colorless iodide ion.", "Iodul brun se reduce la ion iodură incolor."),
        ("Half-reaction: Triiodide reduction", "Semireacție: reducerea triiodurii", &[("I3^-", "aq"), ("e^-", "aq")], &[("I^-", "aq")], "Aqueous, E0 = +0.54 V vs SHE", "Apos, E0 = +0.54 V vs SHE", "Aqueous Lugol triiodide cathodic reduction half-cell.", "Semicelulă catodică de reducere a triiodurii apoase."),
        ("Half-reaction: Copper(I) reduction", "Semireacție: reducerea cuprului(I)", &[("Cu^+", "aq"), ("e^-", "aq")], &[("Cu", "s")], "Aqueous, E0 = +0.52 V vs SHE", "Apos, E0 = +0.52 V vs SHE", "Higher potential than Cu2+/Cu+ causes aqueous Cu+ disproportionation.", "Potențialul mai mare decât Cu2+/Cu+ determină disproporționarea Cu+."),
        ("Half-reaction: Oxygen reduction (alkaline ORR)", "Semireacție: reducerea oxigenului (alcalin ORR)", &[("O2", "g"), ("H2O", "l"), ("e^-", "aq")], &[("OH^-", "aq")], "Alkaline aqueous, E0 = +0.40 V vs SHE", "Apos alcalin, E0 = +0.40 V vs SHE", "Cathode of alkaline fuel cells, zinc-air batteries, and rusting.", "Catodul pilelor alcaline, bateriilor zinc-aer și al ruginirii."),
        ("Half-reaction: Ferricyanide reduction", "Semireacție: reducerea fericianurii", &[("[Fe(CN)6]^3-", "aq"), ("e^-", "aq")], &[("[Fe(CN)6]^4-", "aq")], "Aqueous, E0 = +0.36 V vs SHE", "Apos, E0 = +0.36 V vs SHE", "Textbook reversible cyclic-voltammetry benchmark couple.", "Cuplu reversibil etalon clasic în voltametria ciclică."),
        ("Half-reaction: Copper(II) reduction (Daniell cathode)", "Semireacție: reducerea cuprului(II) (catod Daniell)", &[("Cu^2+", "aq"), ("e^-", "aq")], &[("Cu", "s")], "Aqueous, E0 = +0.34 V vs SHE", "Apos, E0 = +0.34 V vs SHE", "Plates bright salmon-pink metallic copper from blue Cu2+.", "Depune cupru metalic roz-somon din soluția albastră de Cu2+."),
        ("Half-reaction: Vanadium(IV) to V(III)", "Semireacție: vanadiu(IV) la V(III)", &[("VO^2+", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("V^3+", "aq"), ("H2O", "l")], "Acidic aqueous, E0 = +0.34 V vs SHE", "Apos acid, E0 = +0.34 V vs SHE", "Blue vanadyl ion reduces to emerald-green V(III).", "Ionul vanadil albastru se reduce la V(III) verde-smarald."),
        ("Half-reaction: Silver(I) oxide watch battery cathode", "Semireacție: catodul Ag2O (baterie ceas)", &[("Ag2O", "s"), ("H2O", "l"), ("e^-", "aq")], &[("Ag", "s"), ("OH^-", "aq")], "Alkaline cell, E0 = +0.34 V vs SHE", "Celulă alcalină, E0 = +0.34 V vs SHE", "Flat discharge voltage cathode of silver-oxide button cells.", "Catodul cu tensiune constantă al bateriilor buton cu oxid de argint."),
        ("Half-reaction: Saturated Calomel Electrode (SCE)", "Semireacție: electrodul saturat de calomel (ESC)", &[("Hg2Cl2", "s"), ("e^-", "aq")], &[("Hg", "l"), ("Cl^-", "aq")], "KCl(aq), E0 = +0.27 V vs SHE", "KCl(aq), E0 = +0.27 V vs SHE", "Classic ultra-stable reference electrode in electrochemistry.", "Electrod de referință clasic ultrastabil în electrochimie."),
        ("Half-reaction: Silver/Silver chloride reference electrode", "Semireacție: electrodul de referință Ag/AgCl", &[("AgCl", "s"), ("e^-", "aq")], &[("Ag", "s"), ("Cl^-", "aq")], "KCl(aq), E0 = +0.22 V vs SHE", "KCl(aq), E0 = +0.22 V vs SHE", "Standard modern mercury-free reference electrode for pH meters.", "Electrod de referință modern fără mercur pentru pH-metre."),
        ("Half-reaction: Sulfate reduction to SO2 (conc. H2SO4)", "Semireacție: reducerea sulfatului la SO2", &[("SO4^2-", "aq"), ("H^+", "aq"), ("e^-", "aq")], &[("SO2", "g"), ("H2O", "l")], "Hot conc. acid, E0 = +0.17 V vs SHE", "Acid conc. fierbinte, E0 = +0.17 V vs SHE", "Explains oxidizing power of hot concentrated sulfuric acid.", "Explică puterea oxidantă a acidului sulfuric concentrat fierbinte."),
        ("Half-reaction: Copper(II) to copper(I)", "Semireacție: cupru(II) la cupru(I)", &[("Cu^2+", "aq"), ("e^-", "aq")], &[("Cu^+", "aq")], "Aqueous, E0 = +0.15 V vs SHE", "Apos, E0 = +0.15 V vs SHE", "Single-electron reduction stabilized by Cl- or I- ligands.", "Reducere cu un electron stabilizată de liganzi Cl- sau I-."),
        ("Half-reaction: Tin(IV) reduction to tin(II)", "Semireacție: reducerea staniului(IV) la staniu(II)", &[("Sn^4+", "aq"), ("e^-", "aq")], &[("Sn^2+", "aq")], "Acidic aqueous, E0 = +0.15 V vs SHE", "Apos acid, E0 = +0.15 V vs SHE", "Two-electron soluble tin redox couple.", "Cuplu redox solubil cu 2 electroni al staniului."),
        ("Half-reaction: Tetrathionate reduction to thiosulfate", "Semireacție: reducerea tetrationatului la tiosulfat", &[("S4O6^2-", "aq"), ("e^-", "aq")], &[("S2O3^2-", "aq")], "Aqueous, E0 = +0.08 V vs SHE", "Apos, E0 = +0.08 V vs SHE", "Partner half-cell of iodometric thiosulfate titrations.", "Semicelulă parteneră în titrările iodometrice cu tiosulfat."),
        ("Half-reaction: Standard Hydrogen Electrode (SHE)", "Semireacție: electrodul normal de hidrogen (ENH/SHE)", &[("H^+", "aq"), ("e^-", "aq")], &[("H2", "g")], "1 M H+, 1 atm H2, E0 = 0.00 V (exact)", "1 M H+, 1 atm H2, E0 = 0.00 V (exact)", "Universal zero-volt reference point of all electrode potentials.", "Referința universală de zero volți a tuturor potențialelor standard."),
        ("Half-reaction: Lead(II) reduction", "Semireacție: reducerea plumbului(II)", &[("Pb^2+", "aq"), ("e^-", "aq")], &[("Pb", "s")], "Aqueous, E0 = -0.13 V vs SHE", "Apos, E0 = -0.13 V vs SHE", "Deposits feathery metallic gray lead dendrites.", "Depune dendrite metalice cenușii de plumb."),
        ("Half-reaction: Tin(II) reduction", "Semireacție: reducerea staniului(II)", &[("Sn^2+", "aq"), ("e^-", "aq")], &[("Sn", "s")], "Aqueous, E0 = -0.14 V vs SHE", "Apos, E0 = -0.14 V vs SHE", "Grows sparkling silvery tin needles (tin-hedgehog demo).", "Formează ace argintii strălucitoare de staniu."),
        ("Half-reaction: Nickel(II) reduction", "Semireacție: reducerea nichelului(II)", &[("Ni^2+", "aq"), ("e^-", "aq")], &[("Ni", "s")], "Aqueous, E0 = -0.26 V vs SHE", "Apos, E0 = -0.26 V vs SHE", "Deposits bright corrosion-resistant nickel electroplate.", "Depune strat lucios anticoroziv de nichel electrolitic."),
        ("Half-reaction: Vanadium(III) to V(II) (flow battery anode)", "Semireacție: vanadiu(III) la V(II) (anod baterie flux)", &[("V^3+", "aq"), ("e^-", "aq")], &[("V^2+", "aq")], "Acidic VRFB anode, E0 = -0.26 V vs SHE", "Anod VRFB acid, E0 = -0.26 V vs SHE", "Green V(III) reduces cleanly to lilac-violet V(II).", "V(III) verde se reduce curat la V(II) liliachiu-violet."),
        ("Half-reaction: Cobalt(II) reduction", "Semireacție: reducerea cobaltului(II)", &[("Co^2+", "aq"), ("e^-", "aq")], &[("Co", "s")], "Aqueous, E0 = -0.28 V vs SHE", "Apos, E0 = -0.28 V vs SHE", "Electrochemical reduction of pink Co2+ to cobalt metal.", "Reducere electrochimică a Co2+ roz la cobalt metalic."),
        ("Half-reaction: Lead(II) sulfate anode (lead-acid battery)", "Semireacție: anodul PbSO4 (acumulator cu plumb)", &[("PbSO4", "s"), ("e^-", "aq")], &[("Pb", "s"), ("SO4^2-", "aq")], "H2SO4 battery, E0 = -0.36 V vs SHE", "Acumulator H2SO4, E0 = -0.36 V vs SHE", "Negative plate half-cell of rechargeable lead-acid cells.", "Semicelula plăcii negative a acumulatoarelor cu plumb."),
        ("Half-reaction: Cadmium(II) reduction", "Semireacție: reducerea cadmiului(II)", &[("Cd^2+", "aq"), ("e^-", "aq")], &[("Cd", "s")], "Aqueous, E0 = -0.40 V vs SHE", "Apos, E0 = -0.40 V vs SHE", "Deposits soft blue-white cadmium metal.", "Depune cadmiu metalic moale alb-albăstrui."),
        ("Half-reaction: Chromium(III) to chromium(II)", "Semireacție: crom(III) la crom(II)", &[("Cr^3+", "aq"), ("e^-", "aq")], &[("Cr^2+", "aq")], "Acidic air-free, E0 = -0.41 V vs SHE", "Acid fără aer, E0 = -0.41 V vs SHE", "Produces sky-blue air-sensitive Cr2+ strong reductant.", "Produce Cr2+ albastru-cer reducător puternic sensibil la aer."),
        ("Half-reaction: Iron(II) reduction to iron", "Semireacție: reducerea fierului(II) la fier", &[("Fe^2+", "aq"), ("e^-", "aq")], &[("Fe", "s")], "Aqueous, E0 = -0.44 V vs SHE", "Apos, E0 = -0.44 V vs SHE", "Governs iron corrosion thermodynamics vs O2/H2O.", "Guvernează termodinamica coroziunii fierului față de O2/H2O."),
        ("Half-reaction: Chromium(III) reduction to metal", "Semireacție: reducerea cromului(III) la metal", &[("Cr^3+", "aq"), ("e^-", "aq")], &[("Cr", "s")], "Aqueous, E0 = -0.74 V vs SHE", "Apos, E0 = -0.74 V vs SHE", "Basis of decorative trivalent chrome electroplating.", "Baza cromării galvanice decorative cu crom trivalent."),
        ("Half-reaction: Zinc(II) reduction", "Semireacție: reducerea zincului(II)", &[("Zn^2+", "aq"), ("e^-", "aq")], &[("Zn", "s")], "Aqueous, E0 = -0.76 V vs SHE", "Apos, E0 = -0.76 V vs SHE", "Negative couple of the classic 1.10 V Daniell galvanic cell.", "Cuplul negativ al celulei galvanice clasice Daniell de 1.10 V."),
        ("Half-reaction: Water reduction (alkaline HER)", "Semireacție: reducerea apei (degajare alcalină H2)", &[("H2O", "l"), ("e^-", "aq")], &[("H2", "g"), ("OH^-", "aq")], "Alkaline aqueous, E0 = -0.83 V vs SHE", "Apos alcalin, E0 = -0.83 V vs SHE", "Cathodic hydrogen evolution in chlor-alkali and alkaline electrolyzers.", "Degajarea catodică de H2 în electroliza clor-alcalină."),
        ("Half-reaction: Manganese(II) reduction", "Semireacție: reducerea manganului(II)", &[("Mn^2+", "aq"), ("e^-", "aq")], &[("Mn", "s")], "Aqueous, E0 = -1.18 V vs SHE", "Apos, E0 = -1.18 V vs SHE", "Electrowinning of high-purity electrolytic manganese metal.", "Electroextracția manganului metalic electrolitic de înaltă puritate."),
        ("Half-reaction: Zincate reduction (alkaline battery)", "Semireacție: reducerea zincatului (baterie alcalină)", &[("[Zn(OH)4]^2-", "aq"), ("e^-", "aq")], &[("Zn", "s"), ("OH^-", "aq")], "Alkaline cell, E0 = -1.20 V vs SHE", "Celulă alcalină, E0 = -1.20 V vs SHE", "Anode redox couple of disposable alkaline AA/AAA cells.", "Cuplul redox anodic al bateriilor alcaline AA/AAA."),
        ("Half-reaction: Aluminum(III) reduction", "Semireacție: reducerea aluminiului(III)", &[("Al^3+", "aq"), ("e^-", "aq")], &[("Al", "s")], "Standard ref., E0 = -1.66 V vs SHE", "Ref. standard, E0 = -1.66 V vs SHE", "Too negative for water; requires molten cryolite electrolysis.", "Prea negativ pentru apă; necesită electroliza criolitului topit."),
        ("Half-reaction: Magnesium(II) reduction", "Semireacție: reducerea magneziului(II)", &[("Mg^2+", "aq"), ("e^-", "aq")], &[("Mg", "s")], "Standard ref., E0 = -2.37 V vs SHE", "Ref. standard, E0 = -2.37 V vs SHE", "Highly reactive metal used as marine sacrificial anodes.", "Metal foarte reactiv folosit ca anozi de sacrificiu marini."),
        ("Half-reaction: Sodium(I) reduction", "Semireacție: reducerea sodiului(I)", &[("Na^+", "aq"), ("e^-", "aq")], &[("Na", "s")], "Standard ref., E0 = -2.71 V vs SHE", "Ref. standard, E0 = -2.71 V vs SHE", "Strongly reducing alkali metal (molten Downs-cell electrowinning).", "Metal alcalin puternic reducător (electroliză în celulă Downs)."),
        ("Half-reaction: Calcium(II) reduction", "Semireacție: reducerea calciului(II)", &[("Ca^2+", "aq"), ("e^-", "aq")], &[("Ca", "s")], "Standard ref., E0 = -2.87 V vs SHE", "Ref. standard, E0 = -2.87 V vs SHE", "Alkaline-earth reduction requiring molten CaCl2.", "Reducere alcalino-pământoasă ce necesită CaCl2 topit."),
        ("Half-reaction: Barium(II) reduction", "Semireacție: reducerea bariului(II)", &[("Ba^2+", "aq"), ("e^-", "aq")], &[("Ba", "s")], "Standard ref., E0 = -2.91 V vs SHE", "Ref. standard, E0 = -2.91 V vs SHE", "Very negative reduction potential of heavy alkaline earth.", "Potențial de reducere foarte negativ al metalului alcalino-pământos."),
        ("Half-reaction: Potassium(I) reduction", "Semireacție: reducerea potasiului(I)", &[("K^+", "aq"), ("e^-", "aq")], &[("K", "s")], "Standard ref., E0 = -2.93 V vs SHE", "Ref. standard, E0 = -2.93 V vs SHE", "Among the most electropositive metals in the periodic table.", "Printre cele mai electropozitive metale din tabelul periodic."),
        ("Half-reaction: Lithium(I) reduction (lowest E0)", "Semireacție: reducerea litiului(I) (cel mai jos E0)", &[("Li^+", "aq"), ("e^-", "aq")], &[("Li", "s")], "Standard ref., E0 = -3.04 V vs SHE", "Ref. standard, E0 = -3.04 V vs SHE", "Most negative standard potential (high hydration enthalpy of Li+).", "Cel mai negativ potențial standard (entalpie mare de hidratare a Li+)."),
        ("Half-reaction: Alkaline MnO2 battery cathode", "Semireacție: catodul MnO2 al bateriei alcaline", &[("MnO2", "s"), ("H2O", "l"), ("e^-", "aq")], &[("MnOOH", "s"), ("OH^-", "aq")], "Alkaline AA cell, E0 = +0.20 V vs SHE", "Baterie alcalină AA, E0 = +0.20 V vs SHE", "Proton-electron insertion cathode of everyday alkaline batteries.", "Catodul cu inserție proton-electron al bateriilor alcaline uzuale."),
        ("Half-reaction: NiOOH cathode (NiMH / NiCd discharge)", "Semireacție: catodul NiOOH (descărcare NiMH / NiCd)", &[("NiOOH", "s"), ("H2O", "l"), ("e^-", "aq")], &[("Ni(OH)2", "s"), ("OH^-", "aq")], "Alkaline KOH cell, E0 = +0.49 V vs SHE", "Celulă KOH alcalină, E0 = +0.49 V vs SHE", "Rechargeable nickel-oxyhydroxide positive electrode.", "Electrod pozitiv reîncărcabil cu oxihidroxid de nichel."),
        ("Half-reaction: Diamminesilver(I) reduction", "Semireacție: reducerea ionului diaminoargint(I)", &[("[Ag(NH3)2]^+", "aq"), ("e^-", "aq")], &[("Ag", "s"), ("NH3", "aq")], "Ammoniacal Tollens, E0 = +0.37 V vs SHE", "Tollens amoniacal, E0 = +0.37 V vs SHE", "Ammonia shifts Ag+ potential down by 0.43 V enabling smooth mirror plating.", "Amoniacul coboară potențialul Ag+ cu 0.43 V permițând oglinda de argint."),
        ("Half-reaction: Dicyanoargentate(I) reduction", "Semireacție: reducerea dicianoargentatului(I)", &[("[Ag(CN)2]^-", "aq"), ("e^-", "aq")], &[("Ag", "s"), ("CN^-", "aq")], "Cyanide plating, E0 = -0.31 V vs SHE", "Argintare cu cianură, E0 = -0.31 V vs SHE", "Tight CN- binding produces mirror-bright fine-grained silver plating.", "Legarea strânsă cu CN- produce o argintare fină, lucioasă ca oglinda."),
        // Oxidations (Red <=> Ox + n e^-)
        ("Half-reaction: Hydrogen oxidation (PEM fuel-cell anode)", "Semireacție: oxidarea hidrogenului (anod pilă PEM)", &[("H2", "g")], &[("H^+", "aq"), ("e^-", "aq")], "Acidic PEM anode, E0 = 0.00 V vs SHE", "Anod PEM acid, E0 = 0.00 V vs SHE", "Clean zero-emission fuel-cell anodic oxidation.", "Oxidare anodică curată fără emisii în pilele de combustie."),
        ("Half-reaction: Hydrogen oxidation (alkaline fuel-cell anode)", "Semireacție: oxidarea hidrogenului (anod pilă alcalină)", &[("H2", "g"), ("OH^-", "aq")], &[("H2O", "l"), ("e^-", "aq")], "Alkaline AFC anode, E0(ox) = +0.83 V", "Anod AFC alcalin, E0(ox) = +0.83 V", "Apollo spacecraft fuel-cell anode producing drinkable water.", "Anodul pilelor spațiale Apollo producând apă potabilă."),
        ("Half-reaction: Water oxidation (acidic OER anode)", "Semireacție: oxidarea apei (anod electroliză acidă OER)", &[("H2O", "l")], &[("O2", "g"), ("H^+", "aq"), ("e^-", "aq")], "Acidic electrolyzer, E0(ox) = -1.23 V", "Electrolizor acid, E0(ox) = -1.23 V", "Four-electron oxygen evolution anode of green-H2 PEM electrolyzers.", "Anodul cu degajare de oxigen cu 4 electroni în electrolizoarele PEM."),
        ("Half-reaction: Hydroxide oxidation (alkaline OER anode)", "Semireacție: oxidarea hidroxidului (anod OER alcalin)", &[("OH^-", "aq")], &[("O2", "g"), ("H2O", "l"), ("e^-", "aq")], "Alkaline electrolyzer, E0(ox) = -0.40 V", "Electrolizor alcalin, E0(ox) = -0.40 V", "Oxygen evolution reaction on Ni/Fe catalysts in alkaline water splitting.", "Degajarea de oxigen pe catalizatori Ni/Fe în electroliza alcalină."),
        ("Half-reaction: Oxalate anodic oxidation", "Semireacție: oxidarea anodică a oxalatului", &[("C2O4^2-", "aq")], &[("CO2", "g"), ("e^-", "aq")], "Aqueous, E0(ox) = +0.49 V vs SHE", "Apos, E0(ox) = +0.49 V vs SHE", "Two-electron clean oxidation evolving CO2 gas.", "Oxidare curată cu 2 electroni degajând CO2 gazos."),
        ("Half-reaction: Oxalic acid oxidation", "Semireacție: oxidarea acidului oxalic", &[("H2C2O4", "aq")], &[("CO2", "g"), ("H^+", "aq"), ("e^-", "aq")], "Acidic aqueous, E0(ox) = +0.49 V vs SHE", "Apos acid, E0(ox) = +0.49 V vs SHE", "Reducing half-cell of permanganate-oxalate standardization.", "Semicelula reducătoare din etalonarea permanganatului cu acid oxalic."),
        ("Half-reaction: Thiosulfate oxidation to tetrathionate", "Semireacție: oxidarea tiosulfatului la tetrationat", &[("S2O3^2-", "aq")], &[("S4O6^2-", "aq"), ("e^-", "aq")], "Aqueous, E0(ox) = -0.08 V vs SHE", "Apos, E0(ox) = -0.08 V vs SHE", "Forms an S-S dimer bond in standard iodometry.", "Formează o legătură S-S dimerică în iodometria standard."),
        ("Half-reaction: Sulfite oxidation (acidic)", "Semireacție: oxidarea sulfitului (acid)", &[("SO3^2-", "aq"), ("H2O", "l")], &[("SO4^2-", "aq"), ("H^+", "aq"), ("e^-", "aq")], "Acidic aqueous, E0(ox) = -0.17 V vs SHE", "Apos acid, E0(ox) = -0.17 V vs SHE", "Two-electron oxidation of S(+4) to S(+6).", "Oxidare cu 2 electroni a S(+4) la S(+6)."),
        ("Half-reaction: Sulfite oxidation (alkaline)", "Semireacție: oxidarea sulfitului (alcalin)", &[("SO3^2-", "aq"), ("OH^-", "aq")], &[("SO4^2-", "aq"), ("H2O", "l"), ("e^-", "aq")], "Alkaline aqueous, E0(ox) = +0.93 V vs SHE", "Apos alcalin, E0(ox) = +0.93 V vs SHE", "Sulfite is a much stronger reductant in alkaline solution.", "Sulfitul este un reducător mult mai puternic în soluție alcalină."),
        ("Half-reaction: Nitrite oxidation to nitrate", "Semireacție: oxidarea azotitului la azotat", &[("NO2^-", "aq"), ("H2O", "l")], &[("NO3^-", "aq"), ("H^+", "aq"), ("e^-", "aq")], "Acidic aqueous, E0(ox) = -0.94 V vs SHE", "Apos acid, E0(ox) = -0.94 V vs SHE", "Two-electron oxidation converting N(+3) to N(+5).", "Oxidare cu 2 electroni convertind N(+3) în N(+5)."),
        ("Half-reaction: Hydrogen peroxide oxidation (as reductant)", "Semireacție: oxidarea apei oxigenate (ca reducător)", &[("H2O2", "aq")], &[("O2", "g"), ("H^+", "aq"), ("e^-", "aq")], "Acidic aqueous, E0(ox) = -0.68 V vs SHE", "Apos acid, E0(ox) = -0.68 V vs SHE", "Explains why H2O2 reduces strong oxidants like MnO4- and Cl2.", "Explică de ce H2O2 reduce oxidanți puternici precum MnO4- și Cl2."),
        ("Half-reaction: Chloride anodic oxidation (chlor-alkali)", "Semireacție: oxidarea anodică a clorurii (clor-alcalin)", &[("Cl^-", "aq")], &[("Cl2", "g"), ("e^-", "aq")], "Brine electrolysis, E0(ox) = -1.36 V", "Electroliza saramurii, E0(ox) = -1.36 V", "Industrial anode reaction generating chlorine gas on DSA electrodes.", "Reacție anodică industrială generând clor gazos pe electrozi DSA."),
        ("Half-reaction: Iodide oxidation to iodine", "Semireacție: oxidarea iodurii la iod", &[("I^-", "aq")], &[("I2", "s"), ("e^-", "aq")], "Aqueous, E0(ox) = -0.54 V vs SHE", "Apos, E0(ox) = -0.54 V vs SHE", "Turns colorless iodide brown around the positive electrode.", "Colorează iodura incoloră în brun în jurul electrodului pozitiv."),
        ("Half-reaction: Zinc anodic oxidation (Daniell / sacrificial)", "Semireacție: oxidarea anodică a zincului (Daniell / sacrificiu)", &[("Zn", "s")], &[("Zn^2+", "aq"), ("e^-", "aq")], "Aqueous, E0(ox) = +0.76 V vs SHE", "Apos, E0(ox) = +0.76 V vs SHE", "Sacrificial corrosion anode protecting galvanized steel.", "Anod de sacrificiu ce protejează oțelul galvanizat contra coroziunii."),
        ("Half-reaction: Copper anodic oxidation (electrorefining)", "Semireacție: oxidarea anodică a cuprului (electrorafinare)", &[("Cu", "s")], &[("Cu^2+", "aq"), ("e^-", "aq")], "Acidic CuSO4, E0(ox) = -0.34 V vs SHE", "CuSO4 acid, E0(ox) = -0.34 V vs SHE", "Impure blister copper dissolves selectively leaving noble anode slime.", "Cuprul brut impur se dizolvă selectiv lăsând nămol anodic cu metale nobile."),
        ("Half-reaction: Iron anodic oxidation (rust initiation)", "Semireacție: oxidarea anodică a fierului (inițiere ruginire)", &[("Fe", "s")], &[("Fe^2+", "aq"), ("e^-", "aq")], "Moist steel, E0(ox) = +0.44 V vs SHE", "Oțel umed, E0(ox) = +0.44 V vs SHE", "Primary anodic pitting dissolution step of steel corrosion.", "Etapa anodică primară de coroziune a oțelului."),
        ("Half-reaction: Aluminum anodic oxidation (Al-air anode)", "Semireacție: oxidarea anodică a aluminiului (anod Al-aer)", &[("Al", "s")], &[("Al^3+", "aq"), ("e^-", "aq")], "Standard ref., E0(ox) = +1.66 V vs SHE", "Ref. standard, E0(ox) = +1.66 V vs SHE", "High energy-density three-electron metallic anode.", "Anod metalic cu 3 electroni și densitate energetică mare."),
        ("Half-reaction: Magnesium anodic oxidation", "Semireacție: oxidarea anodică a magneziului", &[("Mg", "s")], &[("Mg^2+", "aq"), ("e^-", "aq")], "Aqueous, E0(ox) = +2.37 V vs SHE", "Apos, E0(ox) = +2.37 V vs SHE", "Powerful cathodic-protection sacrificial anode for pipelines.", "Anod de sacrificiu puternic pentru protecția catodică a conductelor."),
        ("Half-reaction: Lithium anodic oxidation (Li battery)", "Semireacție: oxidarea anodică a litiului (baterie Li)", &[("Li", "s")], &[("Li^+", "aq"), ("e^-", "aq")], "Non-aqueous battery, E0(ox) = +3.04 V", "Baterie neapoasă, E0(ox) = +3.04 V", "Highest specific capacity metallic anode in battery chemistry.", "Anodul metalic cu cea mai mare capacitate specifică din electrochimie."),
        ("Half-reaction: Tin(II) oxidation to tin(IV)", "Semireacție: oxidarea staniului(II) la staniu(IV)", &[("Sn^2+", "aq")], &[("Sn^4+", "aq"), ("e^-", "aq")], "Acidic aqueous, E0(ox) = -0.15 V vs SHE", "Apos acid, E0(ox) = -0.15 V vs SHE", "Classic two-electron reducing agent in qualitative analysis.", "Agent reducător clasic cu 2 electroni în analiza calitativă."),
        ("Half-reaction: Methanol oxidation (DMFC fuel-cell anode)", "Semireacție: oxidarea metanolului (anod pilă DMFC)", &[("CH3OH", "aq"), ("H2O", "l")], &[("CO2", "g"), ("H^+", "aq"), ("e^-", "aq")], "Pt-Ru anode, E0(ox) = -0.02 V vs SHE", "Anod Pt-Ru, E0(ox) = -0.02 V vs SHE", "Six-electron anodic oxidation powering direct-methanol fuel cells.", "Oxidare anodică cu 6 electroni din pilele de combustie cu metanol."),
        ("Half-reaction: Formic acid oxidation (DFAFC anode)", "Semireacție: oxidarea acidului formic (anod pilă DFAFC)", &[("HCOOH", "aq")], &[("CO2", "g"), ("H^+", "aq"), ("e^-", "aq")], "Pd anode, E0(ox) = +0.20 V vs SHE", "Anod Pd, E0(ox) = +0.20 V vs SHE", "Direct two-electron oxidation cleanly generating CO2 and current.", "Oxidare directă cu 2 electroni generând curat CO2 și curent electric."),
        ("Half-reaction: Ethanol oxidation (fuel-cell breathalyzer)", "Semireacție: oxidarea etanolului (etilotest electrochimic)", &[("C2H5OH", "aq"), ("H2O", "l")], &[("CH3COOH", "aq"), ("H^+", "aq"), ("e^-", "aq")], "Pt breathalyzer sensor, room temp", "Senzor etilotest Pt, temp. camerei", "Four-electron oxidation generating current proportional to breath ethanol.", "Oxidare cu 4 electroni producând curent proporțional cu alcoolemia."),
        ("Half-reaction: Hydrazine oxidation (alkaline fuel cell)", "Semireacție: oxidarea hidrazinei (pilă alcalină)", &[("N2H4", "aq"), ("OH^-", "aq")], &[("N2", "g"), ("H2O", "l"), ("e^-", "aq")], "Alkaline anode, E0(ox) = +1.16 V vs SHE", "Anod alcalin, E0(ox) = +1.16 V vs SHE", "Carbon-free high-voltage fuel cell emitting only N2 and water.", "Pilă de combustie fără carbon ce emite doar N2 și apă."),
        ("Half-reaction: Lead anode (lead-acid discharge)", "Semireacție: anodul de plumb (descărcare acumulator)", &[("Pb", "s"), ("SO4^2-", "aq")], &[("PbSO4", "s"), ("e^-", "aq")], "H2SO4 battery, E0(ox) = +0.36 V vs SHE", "Acumulator H2SO4, E0(ox) = +0.36 V vs SHE", "Spongy lead negative plate oxidizes to insoluble PbSO4.", "Placa negativă de plumb spongios se oxidează la PbSO4 insolubil."),
        ("Half-reaction: Cadmium anode (NiCd battery)", "Semireacție: anodul de cadmiu (acumulator NiCd)", &[("Cd", "s"), ("OH^-", "aq")], &[("Cd(OH)2", "s"), ("e^-", "aq")], "Alkaline KOH cell, E0(ox) = +0.81 V", "Celulă KOH alcalină, E0(ox) = +0.81 V", "Reversible negative electrode of classic nickel-cadmium cells.", "Electrod negativ reversibil al acumulatoarelor clasice nichel-cadmiu."),
        ("Half-reaction: Zinc alkaline anode (to ZnO)", "Semireacție: anodul alcalin de zinc (la ZnO)", &[("Zn", "s"), ("OH^-", "aq")], &[("ZnO", "s"), ("H2O", "l"), ("e^-", "aq")], "Alkaline / Zn-air cell, E0(ox) = +1.26 V", "Celulă alcalină / Zn-aer, E0(ox) = +1.26 V", "High-voltage alkaline oxidation powering hearing-aid zinc-air cells.", "Oxidare alcalină de tensiune mare în bateriile zinc-aer."),
        ("Half-reaction: Hydrogen sulfide anodic oxidation", "Semireacție: oxidarea anodică a H2S", &[("H2S", "g")], &[("S", "s"), ("H^+", "aq"), ("e^-", "aq")], "Acidic aqueous, E0(ox) = -0.14 V vs SHE", "Apos acid, E0(ox) = -0.14 V vs SHE", "Deposits elemental sulfur film on anode while releasing protons.", "Depune film de sulf elementar pe anod eliberând protoni."),
    ];
    for &(en, ro, r, p, cond, ro_cond, obs, ro_obs) in half_reactions {
        b.push_static(Ionic, en, ro, r, p, true, cond, ro_cond, obs, ro_obs);
    }
}

pub fn generate() -> Vec<GenReaction> {
    let mut b = Builder::new();
    gen_gas_evolution(&mut b);
    gen_redox(&mut b);
    gen_hydrolysis(&mut b);
    gen_complexation(&mut b);
    gen_ionic(&mut b);
    b.out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn redox_coord_batch_is_valid() {
        let items = generate();
        crate::rxn_gen::assert_valid_batch("redox_coord", &items, 1000);

        let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
        for g in &items {
            assert!(
                g.id.starts_with("gen_rdx_"),
                "unexpected id prefix: {}",
                g.id
            );
            for field in [&g.ro_name, &g.ro_conditions, &g.ro_observations] {
                assert!(
                    !field.contains('ş') && !field.contains('ţ') && !field.contains('Ş') && !field.contains('Ţ'),
                    "found cedilla diacritic in '{}': {}",
                    g.id,
                    field
                );
            }
            *counts.entry(g.category.label()).or_insert(0) += 1;
        }
        let curated_sigs: HashSet<(Vec<String>, Vec<String>)> = crate::reactions::REACTIONS
            .iter()
            .map(|r| crate::rxn_gen::eq_signature(r.reactants, r.products))
            .collect();
        let net_new_vs_curated = items
            .iter()
            .filter(|g| !curated_sigs.contains(&eq_signature_owned(&g.reactants, &g.products)))
            .count();
        eprintln!(
            "redox_coord total unique: {} (net-new vs curated REACTIONS: {}) — breakdown: {:?}",
            items.len(),
            net_new_vs_curated,
            counts
        );
        assert!(net_new_vs_curated >= 1000);
        assert!(counts.get("Gas Evolution").copied().unwrap_or(0) >= 350);
        assert!(counts.get("Redox").copied().unwrap_or(0) >= 250);
        assert!(counts.get("Hydrolysis").copied().unwrap_or(0) >= 150);
        assert!(counts.get("Complexation").copied().unwrap_or(0) >= 120);
        assert!(counts.get("Ionic / Half").copied().unwrap_or(0) >= 150);
    }
}
