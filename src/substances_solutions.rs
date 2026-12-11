use crate::types::{AcidBase, Phase, Solubility, Substance, SubstanceCategory};

use AcidBase as AB;
use Phase as P;
use Solubility as Sol;
use SubstanceCategory as Cat;

#[allow(clippy::too_many_arguments)]
fn sol_entry(
    out: &mut Vec<Substance>,
    id: &'static str,
    name: &'static str,
    aliases: &'static str,
    formula: &'static str,
    category: Cat,
    molarity: Option<f64>,
    density: Option<f64>,
    acid_base: AB,
    hazards: &'static str,
    notes: &'static str,
) {
    out.push(Substance::def(
        id,
        name,
        aliases,
        formula,
        category,
        P::Aqueous,
        molarity,
        density,
        None,
        None,
        acid_base,
        Sol::Miscible,
        None,
        None,
        hazards,
        notes,
    ));
}

pub fn build() -> Vec<Substance> {
    let mut v = Vec::with_capacity(310);

    let mut sol = |id, name, aliases, formula, m, d, ab, haz, notes| {
        sol_entry(
            &mut v,
            id,
            name,
            aliases,
            formula,
            Cat::Solution,
            Some(m),
            Some(d),
            ab,
            haz,
            notes,
        );
    };

    // --- Aqueous acid stock solutions ---
    sol("sol_hcl_0_01m", "0.01 M Hydrochloric acid", "dilute HCl, pH 2 acid", "HCl", 0.01, 1.000, AB::StrongAcid(1), "", "Nominal pH 2.00; trace acid-base titration.");
    sol("sol_hcl_0_05m", "0.05 M Hydrochloric acid", "dilute HCl", "HCl", 0.05, 1.001, AB::StrongAcid(1), "", "Nominal pH 1.30; dilute strong acid.");
    sol("sol_hcl_0_1m", "0.1 M Hydrochloric acid", "decimolar HCl", "HCl", 0.10, 1.002, AB::StrongAcid(1), "Irritant", "Nominal pH 1.00; standard titration acid.");
    sol("sol_hcl_0_25m", "0.25 M Hydrochloric acid", "HCl solution", "HCl", 0.25, 1.004, AB::StrongAcid(1), "Irritant", "Nominal pH 0.60; working bench acid.");
    sol("sol_hcl_0_5m", "0.5 M Hydrochloric acid", "HCl solution", "HCl", 0.50, 1.009, AB::StrongAcid(1), "Irritant", "Standard acidimetric reagent.");
    sol("sol_hcl_1m", "1.0 M Hydrochloric acid", "1M HCl, molar HCl", "HCl", 1.0, 1.017, AB::StrongAcid(1), "Corrosive", "Common benchtop strong monoprotic acid.");
    sol("sol_hcl_2m", "2.0 M Hydrochloric acid", "2M HCl", "HCl", 2.0, 1.034, AB::StrongAcid(1), "Corrosive", "Routine laboratory qualitative analysis acid.");
    sol("sol_hcl_3m", "3.0 M Hydrochloric acid", "3M HCl, ~10% HCl", "HCl", 3.0, 1.050, AB::StrongAcid(1), "Corrosive", "Approximately 10% w/w hydrochloric acid.");
    sol("sol_hcl_6m", "6.0 M Hydrochloric acid", "6M HCl, 1:1 HCl", "HCl", 6.0, 1.098, AB::StrongAcid(1), "Corrosive", "1:1 dilution of concentrated HCl (~20% w/w).");
    sol("sol_hcl_12_1m", "12.1 M Hydrochloric acid (conc.)", "concentrated HCl, 37% HCl, muriatic acid", "HCl", 12.1, 1.189, AB::StrongAcid(1), "Corrosive, Toxic", "Reagent-grade 37% w/w fuming acid; use in hood.");

    sol("sol_h2so4_0_05m", "0.05 M Sulfuric acid", "0.1 N H2SO4", "H2SO4", 0.05, 1.003, AB::StrongAcid(2), "Irritant", "0.1 N diprotic titration acid.");
    sol("sol_h2so4_0_1m", "0.1 M Sulfuric acid", "0.2 N H2SO4", "H2SO4", 0.10, 1.006, AB::StrongAcid(2), "Irritant", "Standard dilute sulfuric acid.");
    sol("sol_h2so4_0_25m", "0.25 M Sulfuric acid", "0.5 N H2SO4", "H2SO4", 0.25, 1.016, AB::StrongAcid(2), "Corrosive", "0.5 N working sulfuric acid.");
    sol("sol_h2so4_0_5m", "0.5 M Sulfuric acid", "1.0 N H2SO4", "H2SO4", 0.50, 1.032, AB::StrongAcid(2), "Corrosive", "1 N standard benchtop acid.");
    sol("sol_h2so4_1m", "1.0 M Sulfuric acid", "1M H2SO4, ~9% H2SO4", "H2SO4", 1.0, 1.063, AB::StrongAcid(2), "Corrosive", "Common acidifying medium for KMnO4 titrations.");
    sol("sol_h2so4_2m", "2.0 M Sulfuric acid", "2M H2SO4", "H2SO4", 2.0, 1.124, AB::StrongAcid(2), "Corrosive", "Benchtop diprotic acid (~17.5% w/w).");
    sol("sol_h2so4_3m", "3.0 M Sulfuric acid", "3M H2SO4, 6 N H2SO4", "H2SO4", 3.0, 1.182, AB::StrongAcid(2), "Corrosive", "Qualitative analysis stock (~25% w/w).");
    sol("sol_h2so4_4_5m", "4.5 M Sulfuric acid (battery acid)", "battery acid, ~35% H2SO4", "H2SO4", 4.5, 1.265, AB::StrongAcid(2), "Corrosive", "Approximate lead-acid automotive battery electrolyte.");
    sol("sol_h2so4_6m", "6.0 M Sulfuric acid", "6M H2SO4, 12 N H2SO4", "H2SO4", 6.0, 1.344, AB::StrongAcid(2), "Corrosive", "Always add acid slowly to cold water when diluting.");
    sol("sol_h2so4_18_4m", "18.4 M Sulfuric acid (conc.)", "concentrated H2SO4, 98% H2SO4, oil of vitriol", "H2SO4", 18.4, 1.836, AB::StrongAcid(2), "Corrosive, Oxidizer", "98% w/w viscous dehydrating acid; extreme exotherm in H2O.");

    sol("sol_hno3_0_1m", "0.1 M Nitric acid", "dilute HNO3", "HNO3", 0.10, 1.003, AB::StrongAcid(1), "Irritant", "Dilute strong acid for glassware trace-metal rinse.");
    sol("sol_hno3_0_5m", "0.5 M Nitric acid", "HNO3 solution", "HNO3", 0.50, 1.017, AB::StrongAcid(1), "Corrosive", "Acidifies samples for AgNO3 halide testing.");
    sol("sol_hno3_1m", "1.0 M Nitric acid", "1M HNO3", "HNO3", 1.0, 1.033, AB::StrongAcid(1), "Corrosive", "Benchtop oxidizing strong acid.");
    sol("sol_hno3_2m", "2.0 M Nitric acid", "2M HNO3", "HNO3", 2.0, 1.066, AB::StrongAcid(1), "Corrosive", "Routine inorganic dissolution acid (~12% w/w).");
    sol("sol_hno3_6m", "6.0 M Nitric acid", "6M HNO3", "HNO3", 6.0, 1.195, AB::StrongAcid(1), "Corrosive, Oxidizer", "Moderately concentrated oxidizing acid (~32% w/w).");
    sol("sol_hno3_15_8m", "15.8 M Nitric acid (conc.)", "concentrated HNO3, 70% HNO3, aqua fortis", "HNO3", 15.8, 1.413, AB::StrongAcid(1), "Corrosive, Oxidizer, Toxic", "Reagent-grade 70% w/w acid; dissolves Cu evolving NO2.");

    sol("sol_h3po4_0_1m", "0.1 M Phosphoric acid", "dilute H3PO4", "H3PO4", 0.10, 1.005, AB::WeakAcid(2.15), "Irritant", "Triprotic weak acid (pKa 2.15, 7.21, 12.32).");
    sol("sol_h3po4_0_5m", "0.5 M Phosphoric acid", "H3PO4 solution", "H3PO4", 0.50, 1.026, AB::WeakAcid(2.15), "Corrosive", "Buffer preparation stock acid.");
    sol("sol_h3po4_1m", "1.0 M Phosphoric acid", "1M H3PO4", "H3PO4", 1.0, 1.052, AB::WeakAcid(2.15), "Corrosive", "Common benchtop phosphoric acid.");
    sol("sol_h3po4_3m", "3.0 M Phosphoric acid", "3M H3PO4", "H3PO4", 3.0, 1.153, AB::WeakAcid(2.15), "Corrosive", "Approximately 25% w/w orthophosphoric acid.");
    sol("sol_h3po4_14_7m", "14.7 M Phosphoric acid (conc.)", "concentrated H3PO4, 85% H3PO4, syrupy phosphoric acid", "H3PO4", 14.7, 1.689, AB::WeakAcid(2.15), "Corrosive", "85% w/w dense viscous non-volatile acid.");

    sol("sol_ch3cooh_0_1m", "0.1 M Acetic acid", "dilute ethanoic acid", "CH3COOH", 0.10, 1.001, AB::WeakAcid(4.76), "", "Nominal pH ~2.88; classic weak-acid titrand.");
    sol("sol_ch3cooh_0_5m", "0.5 M Acetic acid", "ethanoic acid solution", "CH3COOH", 0.50, 1.004, AB::WeakAcid(4.76), "", "Approximately 3% w/v acetic acid.");
    sol("sol_ch3cooh_0_83m", "0.83 M Acetic acid (5% vinegar)", "household vinegar, white vinegar", "CH3COOH", 0.83, 1.007, AB::WeakAcid(4.76), "", "Standard 5% w/v culinary white vinegar; pH ~2.4.");
    sol("sol_ch3cooh_1m", "1.0 M Acetic acid", "1M CH3COOH", "CH3COOH", 1.0, 1.008, AB::WeakAcid(4.76), "Irritant", "Standard acetate buffer preparation acid.");
    sol("sol_ch3cooh_2m", "2.0 M Acetic acid", "2M CH3COOH", "CH3COOH", 2.0, 1.016, AB::WeakAcid(4.76), "Irritant", "Approximately 12% w/w acetic acid.");
    sol("sol_ch3cooh_5m", "5.0 M Acetic acid", "5M CH3COOH, 30% vinegar", "CH3COOH", 5.0, 1.038, AB::WeakAcid(4.76), "Corrosive", "Concentrated ~30% cleaning vinegar strength.");
    sol("sol_ch3cooh_6m", "6.0 M Acetic acid", "6M CH3COOH", "CH3COOH", 6.0, 1.045, AB::WeakAcid(4.76), "Corrosive", "Qualitative analysis stock (~35% w/w).");
    sol("sol_ch3cooh_17_4m", "17.4 M Acetic acid (glacial)", "glacial acetic acid, 99.7% CH3COOH", "CH3COOH", 17.4, 1.049, AB::WeakAcid(4.76), "Corrosive, Flammable", "Anhydrous-grade glacial acetic acid; mp 16.6 degC.");

    sol("sol_hbr_1m", "1.0 M Hydrobromic acid", "1M HBr", "HBr", 1.0, 1.057, AB::StrongAcid(1), "Corrosive", "Strong monoprotic mineral acid.");
    sol("sol_hbr_8_9m", "8.9 M Hydrobromic acid (conc.)", "48% HBr", "HBr", 8.9, 1.490, AB::StrongAcid(1), "Corrosive", "Constant-boiling 48% w/w azeotropic HBr.");
    sol("sol_hi_1m", "1.0 M Hydroiodic acid", "1M HI", "HI", 1.0, 1.092, AB::StrongAcid(1), "Corrosive", "Strong reducing hydrohalic acid.");
    sol("sol_hi_7_6m", "7.6 M Hydroiodic acid (conc.)", "57% HI", "HI", 7.6, 1.700, AB::StrongAcid(1), "Corrosive", "57% w/w azeotropic HI; darkens if unstabilized.");
    sol("sol_hf_0_5m", "0.5 M Hydrofluoric acid", "dilute HF", "HF", 0.50, 1.004, AB::WeakAcid(3.17), "Fatal, Corrosive", "Etches glass; extreme systemic Ca2+ burn hazard.");
    sol("sol_hf_1m", "1.0 M Hydrofluoric acid", "1M HF", "HF", 1.0, 1.007, AB::WeakAcid(3.17), "Fatal, Corrosive", "Store strictly in PTFE/HDPE bottles.");
    sol("sol_hclo4_0_1m", "0.1 M Perchloric acid", "dilute HClO4", "HClO4", 0.10, 1.006, AB::StrongAcid(1), "Irritant", "Very strong non-coordinating acid.");
    sol("sol_hclo4_1m", "1.0 M Perchloric acid", "1M HClO4", "HClO4", 1.0, 1.057, AB::StrongAcid(1), "Corrosive", "Strong acid with inert perchlorate counterion.");
    sol("sol_hclo4_11_6m", "11.6 M Perchloric acid (conc.)", "70% HClO4", "HClO4", 11.6, 1.664, AB::StrongAcid(1), "Oxidizer, Corrosive", "70% w/w strong oxidizer when hot; avoid organics.");
    sol("sol_hcooh_1m", "1.0 M Formic acid", "1M methanoic acid", "HCOOH", 1.0, 1.011, AB::WeakAcid(3.75), "Corrosive", "Simplest carboxylic acid solution.");
    sol("sol_h2c2o4_0_05m", "0.05 M Oxalic acid", "0.1 N oxalic acid", "H2C2O4", 0.05, 1.002, AB::WeakAcid(1.25), "Harmful", "Standard redox titrand for 0.02 M KMnO4.");
    sol("sol_h2c2o4_0_1m", "0.1 M Oxalic acid", "0.2 N oxalic acid", "H2C2O4", 0.10, 1.004, AB::WeakAcid(1.25), "Harmful", "Diprotic reducing organic acid (pKa 1.25, 4.27).");
    sol("sol_h2c2o4_0_5m", "0.5 M Oxalic acid", "0.5M H2C2O4", "H2C2O4", 0.50, 1.021, AB::WeakAcid(1.25), "Harmful, Corrosive", "Concentrated rust-stain and permanganate reducer.");
    sol("sol_citric_0_1m", "0.1 M Citric acid", "0.1M C6H8O7", "C6H8O7", 0.10, 1.007, AB::WeakAcid(3.13), "", "Triprotic acid buffer stock; pH ~2.1.");
    sol("sol_citric_0_5m", "0.5 M Citric acid", "0.5M C6H8O7", "C6H8O7", 0.50, 1.036, AB::WeakAcid(3.13), "Irritant", "Similar acidity to fresh lemon juice (~0.3-0.4 M).");
    sol("sol_citric_1m", "1.0 M Citric acid", "1M C6H8O7", "C6H8O7", 1.0, 1.073, AB::WeakAcid(3.13), "Irritant", "Stock buffer and gentle descaling acid.");
    sol("sol_h3bo3_0_1m", "0.1 M Boric acid", "dilute H3BO3", "H3BO3", 0.10, 1.002, AB::WeakAcid(9.24), "Toxic", "Very weak Lewis acid; pH ~5.1.");
    sol("sol_h3bo3_0_5m", "0.5 M Boric acid", "~3% boric acid", "H3BO3", 0.50, 1.011, AB::WeakAcid(9.24), "Toxic", "Near room-temperature saturation (~0.75 M at 20 degC).");
    sol("sol_h2co3_0_034m", "0.034 M Carbonic acid", "carbonated water, soda water, CO2(aq)", "H2CO3", 0.034, 1.001, AB::WeakAcid(6.35), "", "CO2-saturated water at 1 atm, 25 degC; pH ~3.9.");

    // --- Aqueous base stock solutions ---
    sol("sol_naoh_0_01m", "0.01 M Sodium hydroxide", "dilute NaOH, pH 12 base", "NaOH", 0.01, 1.000, AB::StrongBase(1), "", "Nominal pH 12.00; dilute strong base.");
    sol("sol_naoh_0_05m", "0.05 M Sodium hydroxide", "dilute NaOH", "NaOH", 0.05, 1.002, AB::StrongBase(1), "Irritant", "Nominal pH 12.70; weak-acid titrant.");
    sol("sol_naoh_0_1m", "0.1 M Sodium hydroxide", "decimolar NaOH", "NaOH", 0.10, 1.004, AB::StrongBase(1), "Irritant", "Nominal pH 13.00; standard alkalimetric titrant.");
    sol("sol_naoh_0_25m", "0.25 M Sodium hydroxide", "NaOH solution", "NaOH", 0.25, 1.011, AB::StrongBase(1), "Corrosive", "Nominal pH 13.40; routine titration base.");
    sol("sol_naoh_0_5m", "0.5 M Sodium hydroxide", "NaOH solution", "NaOH", 0.50, 1.022, AB::StrongBase(1), "Corrosive", "Working benchtop sodium hydroxide.");
    sol("sol_naoh_1m", "1.0 M Sodium hydroxide", "1M NaOH, ~4% caustic soda", "NaOH", 1.0, 1.043, AB::StrongBase(1), "Corrosive", "Standard molar strong base; absorbs atmospheric CO2.");
    sol("sol_naoh_2m", "2.0 M Sodium hydroxide", "2M NaOH, ~8% NaOH", "NaOH", 2.0, 1.083, AB::StrongBase(1), "Corrosive", "Cation hydroxide precipitation reagent.");
    sol("sol_naoh_4m", "4.0 M Sodium hydroxide", "4M NaOH, ~14% NaOH", "NaOH", 4.0, 1.156, AB::StrongBase(1), "Corrosive", "Strong alkaline wash and saponification stock.");
    sol("sol_naoh_6m", "6.0 M Sodium hydroxide", "6M NaOH, ~20% NaOH", "NaOH", 6.0, 1.219, AB::StrongBase(1), "Corrosive", "Concentrated benchtop alkali; wear splash goggles.");
    sol("sol_naoh_10m", "10.0 M Sodium hydroxide", "10M NaOH, ~30% NaOH", "NaOH", 10.0, 1.328, AB::StrongBase(1), "Corrosive", "Viscous strongly caustic stock solution.");
    sol("sol_naoh_19_1m", "19.1 M Sodium hydroxide (50% w/w)", "50% liquid caustic soda, carbonate-free NaOH", "NaOH", 19.1, 1.525, AB::StrongBase(1), "Corrosive", "Saturated 50% w/w stock; Na2CO3 precipitates out.");

    sol("sol_koh_0_1m", "0.1 M Potassium hydroxide", "dilute KOH", "KOH", 0.10, 1.005, AB::StrongBase(1), "Irritant", "Nominal pH 13.00; standard titration base.");
    sol("sol_koh_0_5m", "0.5 M Potassium hydroxide", "KOH solution", "KOH", 0.50, 1.025, AB::StrongBase(1), "Corrosive", "Working caustic potash solution.");
    sol("sol_koh_1m", "1.0 M Potassium hydroxide", "1M KOH", "KOH", 1.0, 1.050, AB::StrongBase(1), "Corrosive", "Benchtop strong base (~5.3% w/w).");
    sol("sol_koh_2m", "2.0 M Potassium hydroxide", "2M KOH", "KOH", 2.0, 1.096, AB::StrongBase(1), "Corrosive", "Approximately 10% w/w KOH.");
    sol("sol_koh_6m", "6.0 M Potassium hydroxide", "6M KOH", "KOH", 6.0, 1.268, AB::StrongBase(1), "Corrosive", "Alkaline cell electrolyte and CO2 absorber.");
    sol("sol_koh_10m", "10.0 M Potassium hydroxide", "10M KOH", "KOH", 10.0, 1.404, AB::StrongBase(1), "Corrosive", "Concentrated ~40% w/w caustic potash.");

    sol("sol_lioh_0_1m", "0.1 M Lithium hydroxide", "dilute LiOH", "LiOH", 0.10, 1.003, AB::StrongBase(1), "Corrosive", "Nominal pH 13.00; mild ester hydrolysis.");
    sol("sol_lioh_1m", "1.0 M Lithium hydroxide", "1M LiOH", "LiOH", 1.0, 1.026, AB::StrongBase(1), "Corrosive", "Common saponification stock base.");
    sol("sol_nh3_0_1m", "0.1 M Ammonia", "0.1M NH4OH, ammonium hydroxide", "NH3", 0.10, 0.999, AB::WeakBase(4.75), "Irritant", "Nominal pH ~11.13; classic weak base.");
    sol("sol_nh3_0_5m", "0.5 M Ammonia", "0.5M NH4OH", "NH3", 0.50, 0.996, AB::WeakBase(4.75), "Irritant", "Nominal pH ~11.48; pungent vapor.");
    sol("sol_nh3_1m", "1.0 M Ammonia", "1M NH4OH, household ammonia strength", "NH3", 1.0, 0.993, AB::WeakBase(4.75), "Corrosive", "Forms [Cu(NH3)4]2+ deep blue complex with Cu2+.");
    sol("sol_nh3_2m", "2.0 M Ammonia", "2M NH4OH", "NH3", 2.0, 0.985, AB::WeakBase(4.75), "Corrosive, Environmental", "Dissolves AgCl selectively from AgI.");
    sol("sol_nh3_6m", "6.0 M Ammonia", "6M NH4OH", "NH3", 6.0, 0.958, AB::WeakBase(4.75), "Corrosive, Environmental", "Benchtop qualitative analysis ammonia (~10% w/w).");
    sol("sol_nh3_14_8m", "14.8 M Ammonia (conc. 28%)", "concentrated ammonium hydroxide, 28% NH3", "NH3", 14.8, 0.898, AB::WeakBase(4.75), "Corrosive, Toxic, Environmental", "Reagent-grade 28-29% w/w aqueous ammonia; use in hood.");
    sol("sol_caoh2_0_02m", "0.02 M Calcium hydroxide (limewater)", "limewater, saturated Ca(OH)2", "Ca(OH)2", 0.02, 1.001, AB::StrongBase(2), "Irritant", "Saturated at 25 degC (pH ~12.4); turns milky with CO2.");
    sol("sol_baoh2_0_05m", "0.05 M Barium hydroxide", "baryta water", "Ba(OH)2", 0.05, 1.008, AB::StrongBase(2), "Toxic, Corrosive", "Nominal pH 13.00; strong dibasic carbonate-free base.");
    sol("sol_baoh2_0_1m", "0.1 M Barium hydroxide", "baryta water", "Ba(OH)2", 0.10, 1.017, AB::StrongBase(2), "Toxic, Corrosive", "CO2 absorption and conductometric titration base.");
    sol("sol_baoh2_0_2m", "0.2 M Barium hydroxide", "saturated baryta water", "Ba(OH)2", 0.20, 1.034, AB::StrongBase(2), "Toxic, Corrosive", "Near room-temperature saturation (~0.24 M at 25 degC).");

    // --- Carbonates & bicarbonates ---
    sol("sol_na2co3_0_05m", "0.05 M Sodium carbonate", "0.05M Na2CO3", "Na2CO3", 0.05, 1.005, AB::WeakBase(3.67), "", "Primary standard solution for HCl titration; pH ~11.5.");
    sol("sol_na2co3_0_1m", "0.1 M Sodium carbonate", "0.1M washing soda", "Na2CO3", 0.10, 1.010, AB::WeakBase(3.67), "Irritant", "Nominal pH ~11.6; precipitates CaCO3 and BaCO3.");
    sol("sol_na2co3_0_5m", "0.5 M Sodium carbonate", "0.5M Na2CO3", "Na2CO3", 0.50, 1.052, AB::WeakBase(3.67), "Irritant", "Mild alkaline organic workup wash (~5% w/w).");
    sol("sol_na2co3_1m", "1.0 M Sodium carbonate", "1M Na2CO3", "Na2CO3", 1.0, 1.102, AB::WeakBase(3.67), "Irritant", "Concentrated alkaline carbonate stock (~10% w/w).");
    sol("sol_k2co3_0_5m", "0.5 M Potassium carbonate", "0.5M K2CO3", "K2CO3", 0.50, 1.059, AB::WeakBase(3.67), "Irritant", "Mild aqueous alkaline wash.");
    sol("sol_k2co3_1m", "1.0 M Potassium carbonate", "1M K2CO3", "K2CO3", 1.0, 1.116, AB::WeakBase(3.67), "Irritant", "Concentrated potash reagent (~12.4% w/w).");
    sol("sol_nahco3_0_1m", "0.1 M Sodium bicarbonate", "0.1M baking soda", "NaHCO3", 0.10, 1.006, AB::Amphoteric, "", "Mildly basic pH ~8.3; neutralizes minor acid spills.");
    sol("sol_nahco3_0_5m", "0.5 M Sodium bicarbonate", "0.5M NaHCO3", "NaHCO3", 0.50, 1.028, AB::Amphoteric, "", "Gentle separatory-funnel acid-extraction wash.");
    sol("sol_nahco3_1m", "1.0 M Sodium bicarbonate", "saturated NaHCO3, sat. baking soda", "NaHCO3", 1.0, 1.056, AB::Amphoteric, "", "Near saturation at 20 degC (~1.14 M).");
    sol("sol_nh4_2co3_0_5m", "0.5 M Ammonium carbonate", "0.5M (NH4)2CO3", "(NH4)2CO3", 0.50, 1.018, AB::WeakBase(4.75), "Irritant", "Precipitates alkaline-earth group carbonates.");

    // --- Halides & saline ---
    sol("sol_nacl_0_1m", "0.1 M Sodium chloride", "0.1M NaCl", "NaCl", 0.10, 1.004, AB::Neutral, "", "Standard ionic-strength electrolyte.");
    sol("sol_nacl_0_154m", "0.154 M Sodium chloride (0.9% saline)", "physiological saline, normal saline, 0.9% NaCl", "NaCl", 0.154, 1.005, AB::Neutral, "", "Isotonic 0.9% w/v medical saline solution.");
    sol("sol_nacl_0_5m", "0.5 M Sodium chloride", "0.5M NaCl, seawater approx.", "NaCl", 0.50, 1.020, AB::Neutral, "", "Approximate ionic molarity of ocean water (~0.47-0.6 M).");
    sol("sol_nacl_1m", "1.0 M Sodium chloride", "1M NaCl", "NaCl", 1.0, 1.040, AB::Neutral, "", "Benchtop chloride ion source.");
    sol("sol_nacl_2m", "2.0 M Sodium chloride", "2M NaCl", "NaCl", 2.0, 1.078, AB::Neutral, "", "Concentrated saline solution (~10.8% w/w).");
    sol("sol_nacl_5_4m", "5.4 M Sodium chloride (saturated brine)", "brine, sat. NaCl", "NaCl", 5.4, 1.200, AB::Neutral, "", "Saturated ~26.4% w/w aqueous brine for drying organics.");
    sol("sol_kcl_0_1m", "0.1 M Potassium chloride", "0.1M KCl", "KCl", 0.10, 1.005, AB::Neutral, "", "Conductivity standard (~12.88 mS/cm at 25 degC).");
    sol("sol_kcl_1m", "1.0 M Potassium chloride", "1M KCl", "KCl", 1.0, 1.046, AB::Neutral, "", "Equitransferent salt-bridge electrolyte.");
    sol("sol_kcl_3m", "3.0 M Potassium chloride (electrode fill)", "3M KCl, pH probe storage", "KCl", 3.0, 1.132, AB::Neutral, "", "Standard Ag/AgCl reference electrode fill & storage.");
    sol("sol_kcl_3_5m", "3.5 M Potassium chloride", "3.5M KCl, electrode fill", "KCl", 3.5, 1.153, AB::Neutral, "", "High-ionic Ag/AgCl junction electrolyte.");
    sol("sol_kbr_0_1m", "0.1 M Potassium bromide", "0.1M KBr", "KBr", 0.10, 1.008, AB::Neutral, "", "Precipitates cream AgBr; oxidized by Cl2 water.");
    sol("sol_kbr_0_5m", "0.5 M Potassium bromide", "0.5M KBr", "KBr", 0.50, 1.041, AB::Neutral, "", "Benchtop halogen-displacement bromide reagent.");
    sol("sol_ki_0_05m", "0.05 M Potassium iodide", "0.05M KI", "KI", 0.05, 1.006, AB::Neutral, "", "Dilute iodine-clock iodide stock.");
    sol("sol_ki_0_1m", "0.1 M Potassium iodide", "0.1M KI", "KI", 0.10, 1.012, AB::Neutral, "", "Golden-rain PbI2 and starch-iodine reagent.");
    sol("sol_ki_0_5m", "0.5 M Potassium iodide", "0.5M KI", "KI", 0.50, 1.060, AB::Neutral, "", "Iodometry excess iodide reagent.");
    sol("sol_ki_1m", "1.0 M Potassium iodide", "1M KI", "KI", 1.0, 1.118, AB::Neutral, "", "Elephant-toothpaste H2O2 decomposition catalyst.");
    sol("sol_naf_0_1m", "0.1 M Sodium fluoride", "0.1M NaF", "NaF", 0.10, 1.004, AB::WeakBase(10.83), "Harmful", "Weakly basic fluoride stock; pH ~8.1.");
    sol("sol_nh4cl_0_1m", "0.1 M Ammonium chloride", "0.1M NH4Cl", "NH4Cl", 0.10, 1.002, AB::WeakAcid(9.25), "", "Nominal pH ~5.13; conjugate acid of NH3.");
    sol("sol_nh4cl_0_5m", "0.5 M Ammonium chloride", "0.5M NH4Cl", "NH4Cl", 0.50, 1.008, AB::WeakAcid(9.25), "", "Ammonia buffer preparation stock.");
    sol("sol_nh4cl_1m", "1.0 M Ammonium chloride", "1M NH4Cl", "NH4Cl", 1.0, 1.016, AB::WeakAcid(9.25), "Irritant", "Mildly acidic quench solution for Grignards.");
    sol("sol_nh4cl_2m", "2.0 M Ammonium chloride", "2M NH4Cl", "NH4Cl", 2.0, 1.031, AB::WeakAcid(9.25), "Irritant", "Qualitative analysis group-III buffer reagent.");
    sol("sol_cacl2_0_1m", "0.1 M Calcium chloride", "0.1M CaCl2", "CaCl2", 0.10, 1.009, AB::Neutral, "", "Tests for carbonate, oxalate, and phosphate ions.");
    sol("sol_cacl2_0_5m", "0.5 M Calcium chloride", "0.5M CaCl2", "CaCl2", 0.50, 1.044, AB::Neutral, "", "Calcium-ion precipitation stock.");
    sol("sol_cacl2_1m", "1.0 M Calcium chloride", "1M CaCl2", "CaCl2", 1.0, 1.087, AB::Neutral, "Irritant", "Concentrated benchtop Ca2+ stock.");
    sol("sol_cacl2_2m", "2.0 M Calcium chloride", "2M CaCl2", "CaCl2", 2.0, 1.168, AB::Neutral, "Irritant", "Alginate crosslinking and cold-bath stock.");
    sol("sol_mgcl2_0_1m", "0.1 M Magnesium chloride", "0.1M MgCl2", "MgCl2", 0.10, 1.008, AB::Neutral, "", "Enzyme cofactor stock solution.");
    sol("sol_mgcl2_0_5m", "0.5 M Magnesium chloride", "0.5M MgCl2", "MgCl2", 0.50, 1.038, AB::Neutral, "", "Magnesium-ion precipitation reagent.");
    sol("sol_mgcl2_1m", "1.0 M Magnesium chloride", "1M MgCl2", "MgCl2", 1.0, 1.074, AB::Neutral, "", "Standard molecular-biology Mg2+ stock.");
    sol("sol_bacl2_0_05m", "0.05 M Barium chloride", "0.05M BaCl2", "BaCl2", 0.05, 1.009, AB::Neutral, "Harmful", "Dilute sulfate-ion test reagent.");
    sol("sol_bacl2_0_1m", "0.1 M Barium chloride", "0.1M BaCl2", "BaCl2", 0.10, 1.018, AB::Neutral, "Harmful", "Classic white BaSO4 precipitation reagent.");
    sol("sol_bacl2_0_5m", "0.5 M Barium chloride", "0.5M BaCl2", "BaCl2", 0.50, 1.089, AB::Neutral, "Toxic", "Concentrated gravimetric sulfate precipitant.");
    sol("sol_fecl3_0_05m", "0.05 M Iron(III) chloride", "0.05M FeCl3", "FeCl3", 0.05, 1.007, AB::WeakAcid(2.20), "Irritant", "Pale yellow phenol & thiocyanate test reagent.");
    sol("sol_fecl3_0_1m", "0.1 M Iron(III) chloride", "0.1M ferric chloride", "FeCl3", 0.10, 1.014, AB::WeakAcid(2.20), "Irritant", "Amber-yellow acidic solution; red with SCN-.");
    sol("sol_fecl3_0_5m", "0.5 M Iron(III) chloride", "0.5M FeCl3", "FeCl3", 0.50, 1.066, AB::WeakAcid(2.20), "Corrosive", "Brown-orange mild oxidizing stock.");
    sol("sol_fecl3_1m", "1.0 M Iron(III) chloride", "1M FeCl3", "FeCl3", 1.0, 1.131, AB::WeakAcid(2.20), "Corrosive", "Concentrated ferric chloride etching stock.");
    sol("sol_fecl2_0_1m", "0.1 M Iron(II) chloride", "0.1M ferrous chloride", "FeCl2", 0.10, 1.011, AB::WeakAcid(9.50), "Irritant", "Pale green reducing solution; prepare fresh.");
    sol("sol_fecl2_0_5m", "0.5 M Iron(II) chloride", "0.5M FeCl2", "FeCl2", 0.50, 1.053, AB::WeakAcid(9.50), "Corrosive", "Stabilize with minor HCl and iron wire.");
    sol("sol_cucl2_0_1m", "0.1 M Copper(II) chloride", "0.1M CuCl2", "CuCl2", 0.10, 1.012, AB::WeakAcid(7.70), "Harmful, Environmental", "Light blue-cyan aqueous Cu2+ solution.");
    sol("sol_cucl2_0_5m", "0.5 M Copper(II) chloride", "0.5M CuCl2", "CuCl2", 0.50, 1.060, AB::WeakAcid(7.70), "Harmful, Environmental", "Blue-green chloro-aqua copper(II) stock.");
    sol("sol_cocl2_0_1m", "0.1 M Cobalt(II) chloride", "0.1M CoCl2", "CoCl2", 0.10, 1.012, AB::Neutral, "Toxic, Carcinogen", "Rose-pink [Co(H2O)6]2+ equilibrium demo stock.");
    sol("sol_cocl2_0_5m", "0.5 M Cobalt(II) chloride", "0.5M CoCl2", "CoCl2", 0.50, 1.058, AB::Neutral, "Toxic, Carcinogen", "Deep pink; turns blue on adding HCl or heating.");
    sol("sol_alcl3_0_1m", "0.1 M Aluminum chloride", "0.1M AlCl3", "AlCl3", 0.10, 1.012, AB::WeakAcid(5.00), "Irritant", "Colorless mildly acidic amphoteric Al(OH)3 source.");
    sol("sol_alcl3_0_5m", "0.5 M Aluminum chloride", "0.5M AlCl3", "AlCl3", 0.50, 1.057, AB::WeakAcid(5.00), "Corrosive", "Hydrolyzes to pH ~2.7.");
    sol("sol_zncl2_0_5m", "0.5 M Zinc chloride", "0.5M ZnCl2", "ZnCl2", 0.50, 1.059, AB::WeakAcid(9.00), "Corrosive, Environmental", "Colorless mildly acidic Zn2+ stock.");
    sol("sol_sncl2_0_1m", "0.1 M Tin(II) chloride", "0.1M stannous chloride", "SnCl2", 0.10, 1.014, AB::Neutral, "Corrosive", "Usually acidified with HCl to prevent Sn(OH)Cl ppt.");
    sol("sol_sncl2_0_5m", "0.5 M Tin(II) chloride", "0.5M SnCl2", "SnCl2", 0.50, 1.072, AB::Neutral, "Corrosive", "Strong aqueous reducing reagent (Fe3+ -> Fe2+).");
    sol("sol_hgcl2_0_1m", "0.1 M Mercury(II) chloride", "0.1M HgCl2", "HgCl2", 0.10, 1.023, AB::Neutral, "Fatal, Environmental", "Weak electrolyte molecular solution; extremely toxic.");
    sol("sol_srcl2_0_2m", "0.2 M Strontium chloride", "0.2M SrCl2", "SrCl2", 0.20, 1.027, AB::Neutral, "Irritant", "Crimson flame test and SrSO4 precipitation stock.");

    // --- Nitrates ---
    sol("sol_agno3_0_01m", "0.01 M Silver nitrate", "0.01M AgNO3", "AgNO3", 0.01, 1.001, AB::Neutral, "Environmental", "Dilute chloride titrant for drinking-water testing.");
    sol("sol_agno3_0_05m", "0.05 M Silver nitrate", "0.05M AgNO3", "AgNO3", 0.05, 1.007, AB::Neutral, "Irritant, Environmental", "Standard Mohr/Volhard argentometric titrant.");
    sol("sol_agno3_0_1m", "0.1 M Silver nitrate", "0.1M AgNO3", "AgNO3", 0.10, 1.014, AB::Neutral, "Corrosive, Environmental", "Store in amber bottle; precipitates AgCl/AgBr/AgI.");
    sol("sol_agno3_0_5m", "0.5 M Silver nitrate", "0.5M AgNO3", "AgNO3", 0.50, 1.069, AB::Neutral, "Corrosive, Oxidizer, Environmental", "Concentrated silver-tree copper displacement stock.");
    sol("sol_agno3_1m", "1.0 M Silver nitrate", "1M AgNO3", "AgNO3", 1.0, 1.137, AB::Neutral, "Corrosive, Oxidizer, Environmental", "Standard electrochemical cell Ag+/Ag half-cell.");
    sol("sol_pbno3_2_0_05m", "0.05 M Lead(II) nitrate", "0.05M Pb(NO3)2", "Pb(NO3)2", 0.05, 1.014, AB::Neutral, "Toxic, Environmental", "Dilute yellow PbI2 precipitation stock.");
    sol("sol_pbno3_2_0_1m", "0.1 M Lead(II) nitrate", "0.1M Pb(NO3)2", "Pb(NO3)2", 0.10, 1.028, AB::Neutral, "Toxic, Environmental", "Standard qualitative analysis Pb2+ reagent.");
    sol("sol_pbno3_2_0_5m", "0.5 M Lead(II) nitrate", "0.5M Pb(NO3)2", "Pb(NO3)2", 0.50, 1.137, AB::Neutral, "Toxic, Environmental", "Concentrated lead(II) stock; dispose as heavy metal.");
    sol("sol_nano3_0_5m", "0.5 M Sodium nitrate", "0.5M NaNO3", "NaNO3", 0.50, 1.028, AB::Neutral, "", "Inert supporting electrolyte solution.");
    sol("sol_nano3_1m", "1.0 M Sodium nitrate", "1M NaNO3", "NaNO3", 1.0, 1.055, AB::Neutral, "", "Non-precipitating salt-bridge electrolyte for Ag+.");
    sol("sol_kno3_0_1m", "0.1 M Potassium nitrate", "0.1M KNO3", "KNO3", 0.10, 1.006, AB::Neutral, "", "Dilute supporting electrolyte.");
    sol("sol_kno3_1m", "1.0 M Potassium nitrate (salt bridge)", "1M KNO3, salt bridge solution", "KNO3", 1.0, 1.061, AB::Neutral, "", "Classic galvanic-cell salt bridge; avoids AgCl ppt.");
    sol("sol_nh4no3_1m", "1.0 M Ammonium nitrate", "1M NH4NO3", "NH4NO3", 1.0, 1.032, AB::WeakAcid(9.25), "", "Mildly acidic ionic-strength buffer electrolyte.");
    sol("sol_cuno3_2_0_1m", "0.1 M Copper(II) nitrate", "0.1M Cu(NO3)2", "Cu(NO3)2", 0.10, 1.015, AB::WeakAcid(7.70), "Harmful, Environmental", "Pure sky-blue [Cu(H2O)6]2+ solution.");
    sol("sol_cuno3_2_0_5m", "0.5 M Copper(II) nitrate", "0.5M Cu(NO3)2", "Cu(NO3)2", 0.50, 1.076, AB::WeakAcid(7.70), "Harmful, Environmental", "Halide-free copper(II) source.");
    sol("sol_feno3_3_0_1m", "0.1 M Iron(III) nitrate", "0.1M Fe(NO3)3", "Fe(NO3)3", 0.10, 1.018, AB::WeakAcid(2.20), "Irritant", "Chloride-free Fe3+ stock for SCN- equilibrium lab.");
    sol("sol_feno3_3_0_5m", "0.5 M Iron(III) nitrate", "0.5M Fe(NO3)3", "Fe(NO3)3", 0.50, 1.091, AB::WeakAcid(2.20), "Corrosive", "Pale amber acidic Fe(III) nitrate stock.");
    sol("sol_znno3_2_0_5m", "0.5 M Zinc nitrate", "0.5M Zn(NO3)2", "Zn(NO3)2", 0.50, 1.076, AB::WeakAcid(9.00), "Harmful, Environmental", "Halide-free Zn2+ reagent.");
    sol("sol_cano3_2_0_5m", "0.5 M Calcium nitrate", "0.5M Ca(NO3)2", "Ca(NO3)2", 0.50, 1.060, AB::Neutral, "Irritant", "Halide-free Ca2+ reagent compatible with Ag+.");
    sol("sol_bano3_2_0_1m", "0.1 M Barium nitrate", "0.1M Ba(NO3)2", "Ba(NO3)2", 0.10, 1.021, AB::Neutral, "Harmful", "Halide-free sulfate test compatible with AgNO3.");
    sol("sol_nino3_2_0_1m", "0.1 M Nickel(II) nitrate", "0.1M Ni(NO3)2", "Ni(NO3)2", 0.10, 1.015, AB::Neutral, "Toxic, Carcinogen", "Bright green [Ni(H2O)6]2+ stock.");
    sol("sol_cono3_2_0_1m", "0.1 M Cobalt(II) nitrate", "0.1M Co(NO3)2", "Co(NO3)2", 0.10, 1.015, AB::Neutral, "Toxic, Carcinogen", "Pink halide-free Co2+ stock.");
    sol("sol_alno3_3_0_2m", "0.2 M Aluminum nitrate", "0.2M Al(NO3)3", "Al(NO3)3", 0.20, 1.033, AB::WeakAcid(5.00), "Irritant", "Colorless halide-free Al3+ stock.");

    // --- Sulfates, sulfites, thiosulfates, sulfides, persulfate ---
    sol("sol_cuso4_0_05m", "0.05 M Copper(II) sulfate", "0.05M CuSO4", "CuSO4", 0.05, 1.008, AB::WeakAcid(7.70), "Environmental", "Light blue Beer-Lambert spectrophotometry standard.");
    sol("sol_cuso4_0_1m", "0.1 M Copper(II) sulfate", "0.1M CuSO4", "CuSO4", 0.10, 1.016, AB::WeakAcid(7.70), "Harmful, Environmental", "Bright blue displacement & precipitation reagent.");
    sol("sol_cuso4_0_5m", "0.5 M Copper(II) sulfate", "0.5M CuSO4", "CuSO4", 0.50, 1.078, AB::WeakAcid(7.70), "Harmful, Environmental", "Medium-strength electroplating & demo solution.");
    sol("sol_cuso4_1m", "1.0 M Copper(II) sulfate", "1M CuSO4", "CuSO4", 1.0, 1.154, AB::WeakAcid(7.70), "Harmful, Environmental", "Standard Daniell-cell Cu2+/Cu half-cell.");
    sol("sol_feso4_0_1m", "0.1 M Iron(II) sulfate", "0.1M FeSO4", "FeSO4", 0.10, 1.015, AB::WeakAcid(9.50), "", "Pale green reducer for brown-ring nitrate test.");
    sol("sol_feso4_0_5m", "0.5 M Iron(II) sulfate", "0.5M FeSO4", "FeSO4", 0.50, 1.071, AB::WeakAcid(9.50), "Harmful", "Freshly acidified Fe2+ stock resists air oxidation.");
    sol("sol_znso4_0_1m", "0.1 M Zinc sulfate", "0.1M ZnSO4", "ZnSO4", 0.10, 1.016, AB::WeakAcid(9.00), "Environmental", "Colorless Zn2+ precipitation stock.");
    sol("sol_znso4_0_5m", "0.5 M Zinc sulfate", "0.5M ZnSO4", "ZnSO4", 0.50, 1.079, AB::WeakAcid(9.00), "Irritant, Environmental", "Benchtop zinc sulfate electrolyte.");
    sol("sol_znso4_1m", "1.0 M Zinc sulfate", "1M ZnSO4", "ZnSO4", 1.0, 1.157, AB::WeakAcid(9.00), "Irritant, Environmental", "Standard Daniell-cell Zn2+/Zn half-cell.");
    sol("sol_mgso4_0_1m", "0.1 M Magnesium sulfate", "0.1M Epsom salt", "MgSO4", 0.10, 1.012, AB::Neutral, "", "Neutral Mg2+ / SO4^2- reagent.");
    sol("sol_mgso4_0_5m", "0.5 M Magnesium sulfate", "0.5M MgSO4", "MgSO4", 0.50, 1.059, AB::Neutral, "", "Inert aqueous electrolysis electrolyte.");
    sol("sol_mgso4_1m", "1.0 M Magnesium sulfate", "1M MgSO4", "MgSO4", 1.0, 1.115, AB::Neutral, "", "Concentrated neutral magnesium sulfate.");
    sol("sol_niso4_0_1m", "0.1 M Nickel(II) sulfate", "0.1M NiSO4", "NiSO4", 0.10, 1.016, AB::Neutral, "Toxic, Carcinogen", "Green Ni2+ solution for Beer-Lambert & DMG test.");
    sol("sol_niso4_0_5m", "0.5 M Nickel(II) sulfate", "0.5M NiSO4", "NiSO4", 0.50, 1.078, AB::Neutral, "Toxic, Carcinogen", "Concentrated green nickel-plating stock.");
    sol("sol_mnso4_0_1m", "0.1 M Manganese(II) sulfate", "0.1M MnSO4", "MnSO4", 0.10, 1.015, AB::Neutral, "", "Nearly colorless Mn2+ redox autocatalyst.");
    sol("sol_mnso4_0_5m", "0.5 M Manganese(II) sulfate", "0.5M MnSO4", "MnSO4", 0.50, 1.072, AB::Neutral, "Harmful", "Faint pink solution; Winkler DO reagent.");
    sol("sol_na2so4_0_1m", "0.1 M Sodium sulfate", "0.1M Na2SO4", "Na2SO4", 0.10, 1.013, AB::Neutral, "", "Neutral water-electrolysis supporting electrolyte.");
    sol("sol_na2so4_0_5m", "0.5 M Sodium sulfate", "0.5M Na2SO4", "Na2SO4", 0.50, 1.062, AB::Neutral, "", "Benchtop sulfate source for BaSO4/PbSO4.");
    sol("sol_na2so4_1m", "1.0 M Sodium sulfate", "1M Na2SO4", "Na2SO4", 1.0, 1.120, AB::Neutral, "", "Concentrated inert electrolyte.");
    sol("sol_k2so4_0_5m", "0.5 M Potassium sulfate", "0.5M K2SO4", "K2SO4", 0.50, 1.067, AB::Neutral, "", "Near saturation at 20 degC (~0.64 M).");
    sol("sol_nh4_2so4_0_5m", "0.5 M Ammonium sulfate", "0.5M (NH4)2SO4", "(NH4)2SO4", 0.50, 1.038, AB::WeakAcid(9.25), "", "Mildly acidic sulfate stock.");
    sol("sol_nh4_2so4_1m", "1.0 M Ammonium sulfate", "1M (NH4)2SO4", "(NH4)2SO4", 1.0, 1.074, AB::WeakAcid(9.25), "", "Biochemistry buffer & precipitation stock.");
    sol("sol_al2so4_3_0_1m", "0.1 M Aluminum sulfate", "0.1M Al2(SO4)3", "Al2(SO4)3", 0.10, 1.033, AB::WeakAcid(5.00), "Irritant", "Water-clarification flocculation demo reagent.");
    sol("sol_al2so4_3_0_5m", "0.5 M Aluminum sulfate", "0.5M Al2(SO4)3", "Al2(SO4)3", 0.50, 1.158, AB::WeakAcid(5.00), "Corrosive", "Concentrated acidic aluminum sulfate.");
    sol("sol_na2so3_0_1m", "0.1 M Sodium sulfite", "0.1M Na2SO3", "Na2SO3", 0.10, 1.012, AB::WeakBase(6.81), "", "Mild oxygen scavenger; decolorizes I2/KMnO4.");
    sol("sol_na2so3_0_5m", "0.5 M Sodium sulfite", "0.5M Na2SO3", "Na2SO3", 0.50, 1.057, AB::WeakBase(6.81), "Irritant", "Releases SO2 gas when acidified.");
    sol("sol_nahso3_0_5m", "0.5 M Sodium bisulfite", "0.5M NaHSO3", "NaHSO3", 0.50, 1.039, AB::WeakAcid(7.19), "Irritant", "Quenches residual halogens and oxidizers.");
    sol("sol_na2s2o3_0_01m", "0.01 M Sodium thiosulfate", "0.01M Na2S2O3", "Na2S2O3", 0.01, 1.001, AB::Neutral, "", "Iodometric titrant and iodine-clock delay limiter.");
    sol("sol_na2s2o3_0_1m", "0.1 M Sodium thiosulfate", "0.1M Na2S2O3", "Na2S2O3", 0.10, 1.013, AB::Neutral, "", "Standard iodometric titrant; disappearing-cross lab.");
    sol("sol_na2s2o3_0_5m", "0.5 M Sodium thiosulfate", "0.5M Na2S2O3", "Na2S2O3", 0.50, 1.063, AB::Neutral, "", "Fast halogen-quenching wash solution.");
    sol("sol_na2s2o3_1m", "1.0 M Sodium thiosulfate", "1M Na2S2O3", "Na2S2O3", 1.0, 1.124, AB::Neutral, "", "Concentrated chlorine/iodine neutralizer.");
    sol("sol_na2s_0_1m", "0.1 M Sodium sulfide", "0.1M Na2S", "Na2S", 0.10, 1.008, AB::WeakBase(1.10), "Corrosive, Environmental", "Alkaline metal-sulfide precipitant; keep away from acid.");
    sol("sol_na2s_0_5m", "0.5 M Sodium sulfide", "0.5M Na2S", "Na2S", 0.50, 1.041, AB::WeakBase(1.10), "Corrosive, Toxic, Environmental", "Strong alkaline sulfide; evolves H2S on acidification.");
    sol("sol_na2s2o8_0_1m", "0.1 M Sodium persulfate", "0.1M Na2S2O8", "Na2S2O8", 0.10, 1.017, AB::Neutral, "Oxidizer, Irritant", "Strong oxidant for iodide-persulfate clock kinetics.");

    // --- Oxidizers, halogens & analytical reagents ---
    sol("sol_h2o2_0_88m", "0.88 M Hydrogen peroxide (3%)", "3% H2O2, antiseptic peroxide, 10-volume", "H2O2", 0.88, 1.010, AB::WeakAcid(11.65), "", "Household 3% w/w antiseptic peroxide.");
    sol("sol_h2o2_1_76m", "1.76 M Hydrogen peroxide (6%)", "6% H2O2, 20-volume", "H2O2", 1.76, 1.021, AB::WeakAcid(11.65), "Irritant", "6% w/w mild classroom redox & catalyst stock.");
    sol("sol_h2o2_3m", "3.0 M Hydrogen peroxide (10%)", "10% H2O2, 30-volume", "H2O2", 3.0, 1.035, AB::WeakAcid(11.65), "Corrosive", "Approximately 10% w/w oxidizing peroxide.");
    sol("sol_h2o2_5_9m", "5.9 M Hydrogen peroxide (20%)", "20% H2O2", "H2O2", 5.9, 1.071, AB::WeakAcid(11.65), "Oxidizer, Corrosive", "Strong laboratory peroxide; store vented and cool.");
    sol("sol_h2o2_9_8m", "9.8 M Hydrogen peroxide (30%)", "30% H2O2, perhydrol, 100-volume", "H2O2", 9.8, 1.111, AB::WeakAcid(11.65), "Oxidizer, Corrosive", "Reagent-grade 30% w/w H2O2; blanches skin instantly.");
    sol("sol_naclo_0_7m", "0.7 M Sodium hypochlorite (5.25% bleach)", "household bleach, liquid bleach", "NaClO", 0.70, 1.075, AB::WeakBase(6.46), "Corrosive, Environmental", "~5.25% w/w household chlorine bleach; never mix with acid.");
    sol("sol_naclo_1_5m", "1.5 M Sodium hypochlorite (~10% bleach)", "10% bleach, pool liquid chlorine", "NaClO", 1.5, 1.160, AB::WeakBase(6.46), "Corrosive, Oxidizer, Environmental", "Concentrated oxidizing bleach (~10% w/w active NaClO).");
    sol("sol_kmno4_0_01m", "0.01 M Potassium permanganate", "0.05 N KMnO4", "KMnO4", 0.01, 1.001, AB::Neutral, "Environmental", "Deep violet dilute redox titrant.");
    sol("sol_kmno4_0_02m", "0.02 M Potassium permanganate", "0.1 N KMnO4", "KMnO4", 0.02, 1.002, AB::Neutral, "Environmental", "0.1 N in acid (5 e- transfer); classic redox titrant.");
    sol("sol_kmno4_0_05m", "0.05 M Potassium permanganate", "0.05M KMnO4", "KMnO4", 0.05, 1.005, AB::Neutral, "Oxidizer, Environmental", "Opaque purple oxidizing stock; store dark.");
    sol("sol_kmno4_0_1m", "0.1 M Potassium permanganate", "0.1M KMnO4", "KMnO4", 0.10, 1.010, AB::Neutral, "Oxidizer, Irritant, Environmental", "Strong Baeyer alkene-test and redox oxidant.");
    sol("sol_k2cr2o7_0_02m", "0.02 M Potassium dichromate", "0.02M K2Cr2O7", "K2Cr2O7", 0.02, 1.004, AB::Neutral, "Toxic, Carcinogen, Environmental", "Orange solution (pH ~4); alcohol oxidation reagent.");
    sol("sol_k2cr2o7_0_1m", "0.1 M Potassium dichromate", "0.1M K2Cr2O7", "K2Cr2O7", 0.10, 1.020, AB::Neutral, "Oxidizer, Toxic, Carcinogen", "Acidic orange Cr(VI) oxidizer (6 e- to Cr3+).");
    sol("sol_k2cro4_0_1m", "0.1 M Potassium chromate", "0.1M K2CrO4", "K2CrO4", 0.10, 1.016, AB::WeakBase(7.50), "Toxic, Carcinogen, Environmental", "Bright yellow Mohr titration indicator & CrO4^2- stock.");
    sol("sol_k2cro4_0_5m", "0.5 M Potassium chromate", "0.5M K2CrO4", "K2CrO4", 0.50, 1.076, AB::WeakBase(7.50), "Toxic, Carcinogen, Environmental", "Precipitates yellow PbCrO4 / BaCrO4 and red Ag2CrO4.");
    sol("sol_kio3_0_05m", "0.05 M Potassium iodate", "0.05M KIO3", "KIO3", 0.05, 1.009, AB::Neutral, "", "Iodometric standard & Briggs-Rauscher stock.");
    sol("sol_kio3_0_1m", "0.1 M Potassium iodate", "0.1M KIO3", "KIO3", 0.10, 1.018, AB::Neutral, "Irritant", "Landolt iodine-clock oxidizing solution.");
    sol("sol_br2_0_2m", "0.2 M Bromine water", "aqueous bromine, Br2(aq)", "Br2", 0.20, 1.024, AB::Neutral, "Fatal, Corrosive, Environmental", "Orange-brown near-saturated Br2; decolorized by alkenes.");
    sol("sol_cl2_0_09m", "0.09 M Chlorine water", "aqueous chlorine, Cl2(aq)", "Cl2", 0.09, 1.003, AB::Neutral, "Toxic, Corrosive, Environmental", "Pale yellow-green saturated Cl2 at 20 degC; displaces Br-/I-.");
    sol("sol_i2_0_05m", "0.05 M Iodine solution", "aqueous iodine, Lugol's solute, 0.1 N I2", "I2", 0.05, 1.015, AB::Neutral, "Harmful, Environmental", "Amber brown (solubilized with KI); blue-black with starch.");
    sol("sol_kscn_0_05m", "0.05 M Potassium thiocyanate", "0.05M KSCN", "KSCN", 0.05, 1.002, AB::Neutral, "", "Dilute Fe3+ Le Chatelier equilibrium stock.");
    sol("sol_kscn_0_1m", "0.1 M Potassium thiocyanate", "0.1M KSCN", "KSCN", 0.10, 1.005, AB::Neutral, "", "Blood-red Fe(SCN)2+ test and Volhard titrant.");
    sol("sol_kscn_0_5m", "0.5 M Potassium thiocyanate", "0.5M KSCN", "KSCN", 0.50, 1.024, AB::Neutral, "Harmful", "Concentrated thiocyanate complexation reagent.");
    sol("sol_k4fecn6_0_05m", "0.05 M Potassium ferrocyanide", "0.05M K4[Fe(CN)6]", "K4[Fe(CN)6]", 0.05, 1.012, AB::Neutral, "", "Pale yellow; yields Prussian blue with Fe3+.");
    sol("sol_k4fecn6_0_1m", "0.1 M Potassium ferrocyanide", "0.1M K4[Fe(CN)6]", "K4[Fe(CN)6]", 0.10, 1.024, AB::Neutral, "", "Forms brown Cu2[Fe(CN)6] with Cu2+ and blue with Fe3+.");
    sol("sol_k3fecn6_0_05m", "0.05 M Potassium ferricyanide", "0.05M K3[Fe(CN)6]", "K3[Fe(CN)6]", 0.05, 1.009, AB::Neutral, "", "Yellow-amber; sensitive Prussian-blue test for Fe2+.");
    sol("sol_k3fecn6_0_1m", "0.1 M Potassium ferricyanide", "0.1M K3[Fe(CN)6]", "K3[Fe(CN)6]", 0.10, 1.018, AB::Neutral, "", "Mild one-electron oxidizing complex solution.");
    sol("sol_na3po4_0_1m", "0.1 M Trisodium phosphate", "0.1M Na3PO4", "Na3PO4", 0.10, 1.018, AB::WeakBase(1.68), "Irritant", "Alkaline (pH ~12.7) phosphate precipitant.");
    sol("sol_na3po4_0_5m", "0.5 M Trisodium phosphate", "0.5M Na3PO4", "Na3PO4", 0.50, 1.084, AB::WeakBase(1.68), "Corrosive", "Concentrated alkaline TSP solution.");
    sol("sol_na2hpo4_0_1m", "0.1 M Disodium hydrogen phosphate", "0.1M Na2HPO4", "Na2HPO4", 0.10, 1.014, AB::WeakBase(6.79), "", "Weakly basic (pH ~9.1) phosphate buffer stock.");
    sol("sol_na2hpo4_0_5m", "0.5 M Disodium hydrogen phosphate", "0.5M Na2HPO4", "Na2HPO4", 0.50, 1.067, AB::WeakBase(6.79), "", "Concentrated dibasic phosphate buffer stock.");
    sol("sol_ch3coona_0_1m", "0.1 M Sodium acetate", "0.1M CH3COONa", "CH3COONa", 0.10, 1.004, AB::WeakBase(9.24), "", "Mildly basic pH ~8.88; acetate buffer conjugate base.");
    sol("sol_ch3coona_0_5m", "0.5 M Sodium acetate", "0.5M CH3COONa", "CH3COONa", 0.50, 1.021, AB::WeakBase(9.24), "", "Common buffer preparation stock.");
    sol("sol_ch3coona_1m", "1.0 M Sodium acetate", "1M CH3COONa", "CH3COONa", 1.0, 1.041, AB::WeakBase(9.24), "", "Concentrated weak-base acetate stock.");
    sol("sol_pb_acetate_0_1m", "0.1 M Lead(II) acetate", "0.1M (CH3COO)2Pb", "(CH3COO)2Pb", 0.10, 1.025, AB::Neutral, "Toxic, Environmental", "Reagent for sulfide detection (black PbS).");
    sol("sol_na2c2o4_0_05m", "0.05 M Sodium oxalate", "0.05M Na2C2O4", "Na2C2O4", 0.05, 1.006, AB::WeakBase(9.73), "", "Primary redox standard stock for KMnO4.");
    sol("sol_na2c2o4_0_1m", "0.1 M Sodium oxalate", "0.1M Na2C2O4", "Na2C2O4", 0.10, 1.011, AB::WeakBase(9.73), "Harmful", "Precipitates insoluble white CaC2O4.");
    sol("sol_khp_0_1m", "0.1 M Potassium hydrogen phthalate", "0.1M KHP primary standard", "KHC8H4O4", 0.10, 1.010, AB::WeakAcid(5.41), "", "Primary acidimetric standard for NaOH calibration.");
    sol("sol_edta_0_01m", "0.01 M Disodium EDTA", "0.01M EDTA titrant", "Na2C10H14N2O8", 0.01, 1.002, AB::WeakAcid(6.16), "", "Standard complexometric water-hardness titrant.");
    sol("sol_edta_0_1m", "0.1 M Disodium EDTA", "0.1M EDTA stock", "Na2C10H14N2O8", 0.10, 1.019, AB::WeakAcid(6.16), "", "Concentrated metal-ion chelating titrant.");
    sol("sol_tollens_0_1m", "0.1 M Tollens' reagent", "ammoniacal silver nitrate, [Ag(NH3)2]OH", "[Ag(NH3)2]OH", 0.10, 1.010, AB::StrongBase(1), "Corrosive, Oxidizer", "Forms silver mirror with aldehydes; prepare fresh & quench.");
    sol("sol_ethanol_12m", "12.0 M Ethanol (70% v/v)", "70% ethanol, disinfectant alcohol", "C2H5OH", 12.0, 0.886, AB::Neutral, "Flammable", "70% v/v aqueous laboratory surface disinfectant.");
    sol("sol_ethanol_16_3m", "16.3 M Ethanol (95% v/v)", "95% ethanol, rectified spirit, azeotrope", "C2H5OH", 16.3, 0.812, AB::Neutral, "Flammable", "95.6% w/w ethanol-water constant-boiling azeotrope.");
    sol("sol_ipa_9_1m", "9.1 M Isopropanol (70% v/v)", "70% rubbing alcohol, IPA", "C3H8O", 9.1, 0.877, AB::Neutral, "Flammable, Irritant", "70% v/v aqueous 2-propanol rubbing alcohol.");
    sol("sol_glucose_0_1m", "0.1 M Glucose", "0.1M dextrose, 0.1M C6H12O6", "C6H12O6", 0.10, 1.007, AB::Neutral, "", "Reducing monosaccharide Benedict's/Tollens' control.");
    sol("sol_glucose_0_28m", "0.28 M Glucose (5% D5W)", "D5W, 5% dextrose", "C6H12O6", 0.28, 1.019, AB::Neutral, "", "Isotonic 5% w/v intravenous dextrose solution.");
    sol("sol_glucose_0_5m", "0.5 M Glucose", "0.5M dextrose", "C6H12O6", 0.50, 1.034, AB::Neutral, "", "Osmosis and blue-bottle demo reducing sugar stock.");
    sol("sol_glucose_1m", "1.0 M Glucose", "1M dextrose", "C6H12O6", 1.0, 1.068, AB::Neutral, "", "Concentrated aqueous D-glucose (~18% w/v).");
    sol("sol_sucrose_0_1m", "0.1 M Sucrose", "0.1M table sugar", "C12H22O11", 0.10, 1.013, AB::Neutral, "", "Non-reducing disaccharide osmolarity standard.");
    sol("sol_sucrose_0_5m", "0.5 M Sucrose", "0.5M sugar solution", "C12H22O11", 0.50, 1.064, AB::Neutral, "", "Dialysis-bag osmosis and polarimetry solution.");
    sol("sol_sucrose_1m", "1.0 M Sucrose", "1M sugar solution", "C12H22O11", 1.0, 1.127, AB::Neutral, "", "Dense ~34.2% w/v sucrose syrup stock.");
    sol("sol_urea_1m", "1.0 M Urea", "1M carbamide", "CO(NH2)2", 1.0, 1.016, AB::Neutral, "", "Neutral nonelectrolyte colligative-property stock.");
    sol("sol_urea_6m", "6.0 M Urea", "6M carbamide", "CO(NH2)2", 6.0, 1.092, AB::Neutral, "", "Chaotropic protein-denaturing biochemistry buffer.");
    sol("sol_urea_8m", "8.0 M Urea", "8M carbamide", "CO(NH2)2", 8.0, 1.120, AB::Neutral, "", "Strong denaturant for urea-PAGE electrophoresis.");
    sol("sol_crcl3_0_1m", "0.1 M Chromium(III) chloride", "0.1M CrCl3", "CrCl3", 0.10, 1.014, AB::WeakAcid(4.00), "Irritant", "Dark green-violet aqua-chloro Cr(III) stock.");
    sol("sol_nano2_0_5m", "0.5 M Sodium nitrite", "0.5M NaNO2", "NaNO2", 0.50, 1.022, AB::WeakBase(10.85), "Toxic, Environmental", "Generates HNO2 in situ on cold acidification.");

    // --- Buffers ---
    let mut buf = |id, name, aliases, formula, m, ph, notes| {
        sol_entry(
            &mut v,
            id,
            name,
            aliases,
            formula,
            Cat::Buffer,
            Some(m),
            Some(1.005),
            AB::Buffer(ph),
            "",
            notes,
        );
    };

    buf("buf_glycine_2_2", "Glycine-HCl buffer (pH 2.20)", "acidic glycine buffer", "C2H5NO2", 0.10, 2.20, "0.1 M glycine adjusted with HCl; pKa1 2.35.");
    buf("buf_citrate_3_0", "Citrate buffer (pH 3.00)", "sodium citrate buffer", "C6H8O7", 0.10, 3.00, "0.1 M citric acid / trisodium citrate; pKa1 3.13.");
    buf("buf_formate_3_75", "Formate buffer (pH 3.75)", "sodium formate buffer", "HCOOH", 0.10, 3.75, "Equimolar formic acid / sodium formate; pKa 3.75.");
    buf("buf_khp_4_01", "Phthalate pH 4.01 buffer standard", "KHP calibration buffer, red buffer", "KHC8H4O4", 0.05, 4.01, "NIST 0.05 m KHP primary pH meter calibration standard.");
    buf("buf_acetate_4_76", "Acetate buffer (pH 4.76)", "acetic acid-sodium acetate buffer", "CH3COOH", 0.10, 4.76, "Equimolar CH3COOH / CH3COONa; pKa 4.76.");
    buf("buf_mes_6_1", "MES buffer (pH 6.10)", "Good's buffer MES", "C6H13NO4S", 0.05, 6.10, "Zwitterionic morpholinoethanesulfonic acid; pKa 6.15.");
    buf("buf_phosphate_6_86", "Phosphate pH 6.86 buffer standard", "NIST neutral phosphate buffer", "KH2PO4", 0.025, 6.86, "NIST 0.025 m KH2PO4 + 0.025 m Na2HPO4 standard.");
    buf("buf_phosphate_7_00", "Phosphate pH 7.00 neutral standard", "pH 7 calibration buffer, yellow buffer", "KH2PO4", 0.05, 7.00, "Standard commercial pH 7.00 electrode calibration buffer.");
    buf("buf_pbs_7_40", "PBS 1x buffer (pH 7.40)", "phosphate-buffered saline", "Na2HPO4", 0.01, 7.40, "Primary buffer formula shown; 10 mM PO4, 137 mM NaCl, 2.7 mM KCl.");
    buf("buf_hepes_7_40", "HEPES buffer (pH 7.40)", "Good's buffer HEPES", "C8H18N2O4S", 0.025, 7.40, "Zwitterionic cell-culture buffer; pKa 7.48 at 25 degC.");
    buf("buf_tris_8_00", "Tris-HCl buffer (pH 8.00)", "Trizma buffer, THAM buffer", "C4H11NO3", 0.05, 8.00, "Molecular biology buffer; pKa 8.07 (temp-sensitive).");
    buf("buf_borate_9_18", "Borate pH 9.18 buffer standard", "NIST borax buffer", "Na2B4O7", 0.01, 9.18, "NIST 0.01 m Na2B4O7 primary calibration standard.");
    buf("buf_ammonia_9_25", "Ammonia-NH4Cl buffer (pH 9.25)", "ammonium buffer", "NH3", 0.10, 9.25, "Equimolar NH3 / NH4Cl; pKa(NH4+) 9.25.");
    buf("buf_carbonate_10_01", "Carbonate-bicarbonate pH 10.01 standard", "pH 10 calibration buffer, blue buffer", "Na2CO3", 0.025, 10.01, "0.025 m NaHCO3 + 0.025 m Na2CO3 standard; absorbs CO2.");
    buf("buf_caps_10_4", "CAPS buffer (pH 10.40)", "Good's buffer CAPS", "C9H19NO3S", 0.05, 10.40, "High-pH zwitterionic Western-blot buffer; pKa 10.40.");

    // --- Acid-base, complexometric, redox & starch indicators ---
    let mut ind = |id, name, aliases, formula, m, haz, notes| {
        sol_entry(
            &mut v,
            id,
            name,
            aliases,
            formula,
            Cat::Indicator,
            m,
            Some(1.000),
            AB::Neutral,
            haz,
            notes,
        );
    };

    ind("ind_thymol_blue", "Thymol blue indicator", "thymolsulfonephthalein", "C27H30O5S", Some(0.001), "", "Dual transition: pH 1.2-2.8 (red -> yellow); 8.0-9.6 (yellow -> blue).");
    ind("ind_methyl_violet", "Methyl violet 2B indicator", "", "C24H28ClN3", Some(0.001), "Harmful, Environmental", "pH 0.0-1.6 (yellow -> blue-violet); strong acid range.");
    ind("ind_methyl_yellow", "Methyl yellow indicator", "butter yellow", "C14H15N3", Some(0.002), "Toxic, Carcinogen", "pH 2.9-4.0 (red -> yellow); usually in dilute ethanol.");
    ind("ind_bromophenol_blue", "Bromophenol blue indicator", "BPB", "C19H10Br4O5S", Some(0.001), "", "pH 3.0-4.6 (yellow -> blue-violet); also gel tracking dye.");
    ind("ind_congo_red", "Congo red indicator", "", "C32H22N6Na2O6S2", Some(0.001), "Toxic, Carcinogen", "pH 3.0-5.0 (blue-violet -> red); diazo indicator.");
    ind("ind_methyl_orange", "Methyl orange indicator", "MO, helianthin", "C14H14N3NaO3S", Some(0.003), "Toxic", "pH 3.1-4.4 (red -> yellow); classic Na2CO3/HCl titration.");
    ind("ind_bromocresol_green", "Bromocresol green indicator", "BCG", "C21H14Br4O5S", Some(0.001), "", "pH 3.8-5.4 (yellow -> blue); Kjeldahl mixed indicator.");
    ind("ind_methyl_red", "Methyl red indicator", "MR", "C15H15N3O2", Some(0.002), "Irritant", "pH 4.4-6.2 (red -> yellow); strong acid vs weak base.");
    ind("ind_chlorophenol_red", "Chlorophenol red indicator", "CPR", "C19H12Cl2O5S", Some(0.001), "", "pH 4.8-6.4 (yellow -> violet-red).");
    ind("ind_litmus", "Litmus indicator (azolitmin)", "azolitmin solution", "C7H7NO4", None, "", "pH 4.5-8.3 (red -> blue); principal litmus dye monomer shown.");
    ind("ind_bromocresol_purple", "Bromocresol purple indicator", "BCP", "C21H16Br2O5S", Some(0.001), "", "pH 5.2-6.8 (yellow -> purple).");
    ind("ind_bromothymol_blue", "Bromothymol blue indicator", "BTB", "C27H28Br2O5S", Some(0.001), "", "pH 6.0-7.6 (yellow -> green -> blue); neutral CO2 test.");
    ind("ind_phenol_red", "Phenol red indicator", "phenolsulfonphthalein", "C19H14O5S", Some(0.001), "", "pH 6.8-8.2 (yellow -> red); pool & cell-media pH dye.");
    ind("ind_neutral_red", "Neutral red indicator", "toluylene red", "C15H17ClN4", Some(0.002), "", "pH 6.8-8.0 (red -> yellow-amber).");
    ind("ind_cresol_red", "Cresol red indicator", "o-cresolsulfonephthalein", "C21H18O5S", Some(0.001), "", "Dual transition: pH 0.2-1.8 (red -> yellow); 7.2-8.8 (yellow -> red).");
    ind("ind_phenolphthalein", "Phenolphthalein indicator", "phph", "C20H14O4", Some(0.015), "Carcinogen", "pH 8.2-10.0 (colorless -> magenta-pink); in aqueous ethanol.");
    ind("ind_thymolphthalein", "Thymolphthalein indicator", "", "C28H30O4", Some(0.002), "", "pH 9.3-10.5 (colorless -> blue); disappearing-ink dye.");
    ind("ind_alizarin_yellow_r", "Alizarin yellow R indicator", "", "C13H8N3NaO5", Some(0.003), "Irritant", "pH 10.1-12.0 (yellow -> orange-red); high-alkali range.");
    ind("ind_ebt", "Eriochrome Black T indicator", "EBT, Solochrome Black T", "C20H12N3NaO7S", Some(0.002), "Irritant, Environmental", "Complexometric EDTA indicator at pH 10: wine-red -> pure blue.");
    ind("ind_murexide", "Murexide indicator", "ammonium purpurate", "C8H8N6O6", Some(0.002), "", "Complexometric Ca2+ EDTA indicator at pH 12: pink -> purple.");
    ind("ind_ferroin", "Ferroin redox indicator", "tris(1,10-phenanthroline)iron(II) sulfate", "C36H24FeN6O4S", Some(0.025), "Irritant", "Redox E0 = +1.06 V (red Fe2+ -> pale blue Fe3+); BZ catalyst.");
    ind("ind_starch", "Starch indicator (1%)", "amylose indicator, soluble starch", "C6H10O5", None, "", "Amylose repeat unit shown; colorless -> deep blue-black with I3-.");

    v
}
