//! Programmatic generator for combustion and organic chemistry reaction presets.
//!
//! Emits chemically authentic reactions with full English and Romanian (`ă â î ș ț`)
//! metadata across [`ReactionCategory::Combustion`] and [`ReactionCategory::Organic`].
//! Deduplicates internally by canonical `(reactants, products)` signature and ID.

use std::collections::HashSet;

use crate::types::ReactionCategory::{self, Combustion, Organic};

use super::{eq_signature_owned, GenReaction};

struct Builder {
    out: Vec<GenReaction>,
    seen_ids: HashSet<String>,
    seen_sigs: HashSet<(Vec<String>, Vec<String>)>,
}

impl Builder {
    fn new(cap: usize) -> Self {
        Self {
            out: Vec::with_capacity(cap),
            seen_ids: HashSet::with_capacity(cap),
            seen_sigs: HashSet::with_capacity(cap),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        id_suffix: &str,
        name: impl Into<String>,
        ro_name: impl Into<String>,
        category: ReactionCategory,
        reactants: Vec<(String, &'static str)>,
        products: Vec<(String, &'static str)>,
        reversible: bool,
        conditions: impl Into<String>,
        ro_conditions: impl Into<String>,
        dh_kj_mol: Option<f64>,
        observations: impl Into<String>,
        ro_observations: impl Into<String>,
    ) {
        let id = format!("gen_org_{id_suffix}");
        if self.seen_ids.contains(&id) {
            return;
        }
        let sig = eq_signature_owned(&reactants, &products);
        if !self.seen_sigs.insert(sig) {
            return;
        }
        self.seen_ids.insert(id.clone());
        self.out.push(GenReaction {
            id,
            name: name.into(),
            ro_name: ro_name.into(),
            category,
            reactants,
            products,
            reversible,
            conditions: conditions.into(),
            ro_conditions: ro_conditions.into(),
            dh_kj_mol,
            observations: observations.into(),
            ro_observations: ro_observations.into(),
        });
    }

    fn finish(self) -> Vec<GenReaction> {
        self.out
    }
}

fn sp(formula: impl Into<String>, phase: &'static str) -> (String, &'static str) {
    (formula.into(), phase)
}

#[derive(Clone, Copy)]
struct FuelEntry {
    slug: &'static str,
    formula: &'static str,
    phase: &'static str,
    en: &'static str,
    ro_gen: &'static str,
    has_h: bool,
    has_n: bool,
    has_s: bool,
    cond_en: &'static str,
    cond_ro: &'static str,
    obs_en: &'static str,
    obs_ro: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn fuel(
    slug: &'static str,
    formula: &'static str,
    phase: &'static str,
    en: &'static str,
    ro_gen: &'static str,
    has_h: bool,
    has_n: bool,
    has_s: bool,
    cond_en: &'static str,
    cond_ro: &'static str,
    obs_en: &'static str,
    obs_ro: &'static str,
) -> FuelEntry {
    FuelEntry {
        slug,
        formula,
        phase,
        en,
        ro_gen,
        has_h,
        has_n,
        has_s,
        cond_en,
        cond_ro,
        obs_en,
        obs_ro,
    }
}

fn add_cho_combustion(b: &mut Builder, f: &FuelEntry) {
    let mut products = vec![sp("CO2", "g")];
    if f.has_h {
        products.push(sp("H2O", "l"));
    }
    if f.has_n {
        products.push(sp("N2", "g"));
    }
    if f.has_s {
        products.push(sp("SO2", "g"));
    }
    b.push(
        &format!("cmb_{}", f.slug),
        format!("Complete combustion of {}", f.en),
        format!("Arderea completă a {}", f.ro_gen),
        Combustion,
        vec![sp(f.formula, f.phase), sp("O2", "g")],
        products,
        false,
        f.cond_en.to_owned(),
        f.cond_ro.to_owned(),
        None,
        f.obs_en.to_owned(),
        f.obs_ro.to_owned(),
    );
}

fn add_incomplete_co_combustion(
    b: &mut Builder,
    slug: &str,
    formula: &str,
    phase: &'static str,
    en: &str,
    ro_gen: &str,
) {
    b.push(
        &format!("inc_co_{slug}"),
        format!("Incomplete combustion of {en} (to CO)"),
        format!("Arderea incompletă a {ro_gen} (la CO)"),
        Combustion,
        vec![sp(formula, phase), sp("O2", "g")],
        vec![sp("CO", "g"), sp("H2O", "l")],
        false,
        "Ignition, limited O2 supply, fume hood",
        "Aprindere, aport limitat de O2, nișă",
        None,
        format!("Luminous yellow oxygen-starved flame from {en} generating toxic CO gas."),
        "Flacără galbenă luminoasă săracă în oxigen, generând gaz toxic CO.",
    );
}

fn add_soot_combustion(
    b: &mut Builder,
    slug: &str,
    formula: &str,
    phase: &'static str,
    en: &str,
    ro_gen: &str,
) {
    b.push(
        &format!("inc_soot_{slug}"),
        format!("Soot-forming incomplete combustion of {en}"),
        format!("Arderea incompletă cu funingine a {ro_gen}"),
        Combustion,
        vec![sp(formula, phase), sp("O2", "g")],
        vec![sp("C", "s"), sp("H2O", "l")],
        false,
        "Ignition, severely oxygen-deficient air",
        "Aprindere, aer sever deficitar în oxigen",
        None,
        format!("Smoky orange flame of {en} depositing black elemental carbon soot."),
        format!("Flacără portocalie fumegândă a {ro_gen}, depunând funingine neagră de carbon."),
    );
}

// ============================================================================
// SECTION 1: COMBUSTION (COMPLETE, INCOMPLETE, BIOMOLECULES, PROPELLANTS, HYDRIDES)
// ============================================================================

fn gen_combustion_hydrocarbons(b: &mut Builder) {
    // Alkanes C1–C24 (complete + C1–C20 incomplete to CO)
    const ALKANES: &[(usize, &str, &str, &str, &str)] = &[
        (1, "ch4", "methane", "metanului", "g"),
        (2, "c2h6", "ethane", "etanului", "g"),
        (3, "c3h8", "propane", "propanului", "g"),
        (4, "c4h10", "butane", "butanului", "g"),
        (5, "c5h12", "pentane", "pentanului", "l"),
        (6, "c6h14", "hexane", "hexanului", "l"),
        (7, "c7h16", "heptane", "heptanului", "l"),
        (8, "c8h18", "octane", "octanului", "l"),
        (9, "c9h20", "nonane", "nonanului", "l"),
        (10, "c10h22", "decane", "decanului", "l"),
        (11, "c11h24", "undecane", "undecanului", "l"),
        (12, "c12h26", "dodecane", "dodecanului", "l"),
        (13, "c13h28", "tridecane", "tridecanului", "l"),
        (14, "c14h30", "tetradecane", "tetradecanului", "l"),
        (15, "c15h32", "pentadecane", "pentadecanului", "l"),
        (16, "c16h34", "hexadecane (cetane)", "hexadecanului (cetanului)", "l"),
        (17, "c17h36", "heptadecane", "heptadecanului", "l"),
        (18, "c18h38", "octadecane", "octadecanului", "s"),
        (19, "c19h40", "nonadecane", "nonadecanului", "s"),
        (20, "c20h42", "icosane", "eicosanului", "s"),
        (21, "c21h44", "henicosane", "heneicosanului", "s"),
        (22, "c22h46", "docosane", "docosanului", "s"),
        (23, "c23h48", "tricosane", "tricosanului", "s"),
        (24, "c24h50", "tetracosane (paraffin wax)", "tetracosanului (cerii de parafină)", "s"),
    ];

    for &(n, slug, en, ro_gen, phase) in ALKANES {
        let formula = if n == 1 {
            "CH4".to_owned()
        } else {
            format!("C{n}H{}", 2 * n + 2)
        };
        let (cond_en, cond_ro, obs_en, obs_ro) = if n <= 4 {
            (
                "Ignition, excess O2",
                "Aprindere, exces de O2",
                "Clean hot blue flame releasing CO2, water, and intense thermal energy.",
                "Flacără albastră curată și fierbinte, eliberând CO2, apă și căldură intensă.",
            )
        } else if n <= 17 {
            (
                "Ignition of vapor/wick, excess O2",
                "Aprindere a vaporilor/fitilului, exces de O2",
                "Luminous exothermic hydrocarbon flame yielding CO2 and condensed water.",
                "Flacără luminoasă exotermă de hidrocarbură ce produce CO2 și apă condensată.",
            )
        } else {
            (
                "Melted waxy fuel, wick ignition, excess O2",
                "Combustibil ceros topit, aprindere pe fitil, exces de O2",
                "Steady luminous candle-like paraffin flame with strong heat output.",
                "Flacără luminoasă constantă de tip lumânare de parafină cu degajare mare de căldură.",
            )
        };
        b.push(
            &format!("cmb_alkane_{slug}"),
            format!("Complete combustion of {en}"),
            format!("Arderea completă a {ro_gen}"),
            Combustion,
            vec![sp(formula.clone(), phase), sp("O2", "g")],
            vec![sp("CO2", "g"), sp("H2O", "l")],
            false,
            cond_en.to_owned(),
            cond_ro.to_owned(),
            None,
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
        if n <= 20 {
            add_incomplete_co_combustion(b, &format!("alkane_{slug}"), &formula, phase, en, ro_gen);
        }
    }

    // Branched alkanes & cycloalkanes (distinct condensed formulas)
    const SPECIAL_ALKANES: &[FuelEntry] = &[
        fuel(
            "isobutane", "(CH3)3CH", "g", "isobutane (2-methylpropane)", "izobutanului (2-metilpropanului)",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Clean blue torch flame characteristic of liquefied gas fuels.",
            "Flacără albastră curată de arzător, caracteristică gazelor petroliere lichefiate.",
        ),
        fuel(
            "isopentane", "(CH3)2CHCH2CH3", "l", "isopentane (2-methylbutane)", "izopentanului (2-metilbutanului)",
            true, false, false,
            "Low flash point, ignition, excess O2", "Punct de aprindere scăzut, aprindere, exces de O2",
            "Highly volatile branched alkane ignites swiftly with bright warm flame.",
            "Alcanul ramificat foarte volatil se aprinde rapid cu o flacără caldă strălucitoare.",
        ),
        fuel(
            "neopentane", "(CH3)4C", "g", "neopentane (2,2-dimethylpropane)", "neopentanului (2,2-dimetilpropanului)",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Symmetrical gaseous alkane burns cleanly with a bright blue-yellow flame.",
            "Alcanul gazos simetric arde curat cu o flacără strălucitoare albastru-galbenă.",
        ),
        fuel(
            "isooctane", "(CH3)3CCH2CH(CH3)2", "l", "isooctane (2,2,4-trimethylpentane)", "izooctanului (2,2,4-trimetilpentanului)",
            true, false, false,
            "Ignition, excess O2 (100-octane reference)", "Aprindere, exces de O2 (etalon cifra octanică 100)",
            "Smooth anti-knock combustion releasing high specific energy and CO2/H2O.",
            "Ardere uniformă fără detonație, eliberând energie specifică ridicată și CO2/H2O.",
        ),
        fuel(
            "cyclopropane", "(CH2)3", "g", "cyclopropane", "ciclopropanului",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Highly exothermic combustion enhanced by 3-membered ring strain release.",
            "Ardere puternic exotermă amplificată de eliberarea tensiunii ciclului de 3 atomi.",
        ),
        fuel(
            "cyclobutane", "(CH2)4", "g", "cyclobutane", "ciclobutanului",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Strained four-membered ring burns briskly with a bright luminous flame.",
            "Ciclul tensionat de patru atomi arde energic cu o flacără luminoasă strălucitoare.",
        ),
        fuel(
            "cyclopentane", "(CH2)5", "l", "cyclopentane", "ciclopentanului",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Volatile cycloalkane burns rapidly with bright yellow-tipped flame.",
            "Cicloalcanul volatil arde rapid cu o flacără strălucitoare cu vârf galben.",
        ),
        fuel(
            "cyclohexane", "(CH2)6", "l", "cyclohexane", "ciclohexanului",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Strain-free cyclic hydrocarbon burns smoothly with luminous yellow flame.",
            "Hidrocarbura ciclică fără tensiune arde uniform cu flacără galbenă luminoasă.",
        ),
        fuel(
            "cycloheptane", "(CH2)7", "l", "cycloheptane", "cicloheptanului",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Exothermic liquid cycloalkane combustion forming CO2 and water.",
            "Ardere exotermă a cicloalcanului lichid cu formare de CO2 și apă.",
        ),
        fuel(
            "cyclooctane", "(CH2)8", "l", "cyclooctane", "ciclooctanului",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Combusts vigorously with a bright luminous flame in excess oxygen.",
            "Arde viguros cu o flacără luminoasă strălucitoare în exces de oxigen.",
        ),
    ];
    for f in SPECIAL_ALKANES {
        add_cho_combustion(b, f);
    }

    // Alkenes C2–C20 (complete + C2–C16 incomplete to CO)
    const ALKENES: &[(usize, &str, &str, &str, &str)] = &[
        (2, "c2h4", "ethene (ethylene)", "etenei (etilenei)", "g"),
        (3, "c3h6", "propene (propylene)", "propenei (propilenei)", "g"),
        (4, "c4h8", "1-butene", "1-butenei", "g"),
        (5, "c5h10", "1-pentene", "1-pentenei", "l"),
        (6, "c6h12", "1-hexene", "1-hexenei", "l"),
        (7, "c7h14", "1-heptene", "1-heptenei", "l"),
        (8, "c8h16", "1-octene", "1-octenei", "l"),
        (9, "c9h18", "1-nonene", "1-nonenei", "l"),
        (10, "c10h20", "1-decene", "1-decenei", "l"),
        (11, "c11h22", "1-undecene", "1-undecenei", "l"),
        (12, "c12h24", "1-dodecene", "1-dodecenei", "l"),
        (13, "c13h26", "1-tridecene", "1-tridecenei", "l"),
        (14, "c14h28", "1-tetradecene", "1-tetradecenei", "l"),
        (15, "c15h30", "1-pentadecene", "1-pentadecenei", "l"),
        (16, "c16h32", "1-hexadecene", "1-hexadecenei", "l"),
        (17, "c17h34", "1-heptadecene", "1-heptadecenei", "l"),
        (18, "c18h36", "1-octadecene", "1-octadecenei", "l"),
        (19, "c19h38", "1-nonadecene", "1-nonadecenei", "l"),
        (20, "c20h40", "1-icosene", "1-eicosenei", "s"),
    ];

    for &(n, slug, en, ro_gen, phase) in ALKENES {
        let formula = format!("C{n}H{}", 2 * n);
        b.push(
            &format!("cmb_alkene_{slug}"),
            format!("Complete combustion of {en}"),
            format!("Arderea completă a {ro_gen}"),
            Combustion,
            vec![sp(formula.clone(), phase), sp("O2", "g")],
            vec![sp("CO2", "g"), sp("H2O", "l")],
            false,
            "Ignition, excess O2".to_owned(),
            "Aprindere, exces de O2".to_owned(),
            None,
            "Bright yellow luminous flame typical of unsaturated alkenes with elevated C:H ratio.".to_owned(),
            "Flacără galbenă luminoasă strălucitoare, tipică alchenelor nesaturate cu raport C:H ridicat.".to_owned(),
        );
        if n <= 16 {
            add_incomplete_co_combustion(b, &format!("alkene_{slug}"), &formula, phase, en, ro_gen);
        }
    }

    // Dienes & branched alkenes
    const DIENES: &[FuelEntry] = &[
        fuel(
            "isobutene", "(CH3)2CCH2", "g", "isobutene (2-methylpropene)", "izobutenei (2-metilpropenei)",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Branched C4 alkene burns rapidly with a bright luminous yellow flame.",
            "Alchena C4 ramificată arde rapid cu o flacără galbenă luminoasă strălucitoare.",
        ),
        fuel(
            "butadiene_1_3", "CH2CHCHCH2", "g", "1,3-butadiene", "1,3-butadienei",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Conjugated diene burns fiercely with a bright yellow flame prone to soot if lean.",
            "Diena conjugată arde intens cu o flacără galbenă strălucitoare, predispusă la funingine.",
        ),
        fuel(
            "isoprene", "CH2C(CH3)CHCH2", "l", "isoprene (2-methyl-1,3-butadiene)", "izoprenului (2-metil-1,3-butadienei)",
            true, false, false,
            "Low flash point, ignition, excess O2", "Punct de aprindere scăzut, aprindere, exces de O2",
            "Volatile terpene building block flashes rapidly into a bright luminous flame.",
            "Monomerul terpenic volatil se aprinde instantaneu într-o flacără luminoasă strălucitoare.",
        ),
        fuel(
            "cyclopentadiene", "C5H6", "l", "1,3-cyclopentadiene", "1,3-ciclopentadienei",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Energetic cyclic diene burns with an intensely luminous yellow-orange flame.",
            "Diena ciclică energică arde cu o flacără galben-portocalie intens luminoasă.",
        ),
        fuel(
            "cyclohexadiene", "C6H8", "l", "1,3-cyclohexadiene", "1,3-ciclohexadienei",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Cyclic diene combusts vigorously with bright yellow soot-prone flame in air.",
            "Diena ciclică arde viguros cu o flacără galbenă strălucitoare, fumegândă în aer.",
        ),
    ];
    for f in DIENES {
        add_cho_combustion(b, f);
    }

    // Alkynes C2–C16 (complete + C2–C12 incomplete to CO)
    const ALKYNES: &[(usize, &str, &str, &str, &str)] = &[
        (2, "c2h2", "ethyne (acetylene)", "etinei (acetilenei)", "g"),
        (3, "c3h4", "propyne (methylacetylene)", "propinei (metilacetilenei)", "g"),
        (4, "c4h6", "1-butyne", "1-butinei", "g"),
        (5, "c5h8", "1-pentyne", "1-pentinei", "l"),
        (6, "c6h10", "1-hexyne", "1-hexinei", "l"),
        (7, "c7h12", "1-heptyne", "1-heptinei", "l"),
        (8, "c8h14", "1-octyne", "1-octinei", "l"),
        (9, "c9h16", "1-nonyne", "1-noninei", "l"),
        (10, "c10h18", "1-decyne", "1-decinei", "l"),
        (11, "c11h20", "1-undecyne", "1-undecinei", "l"),
        (12, "c12h22", "1-dodecyne", "1-dodecinei", "l"),
        (13, "c13h24", "1-tridecyne", "1-tridecinei", "l"),
        (14, "c14h26", "1-tetradecyne", "1-tetradecinei", "l"),
        (15, "c15h28", "1-pentadecyne", "1-pentadecinei", "l"),
        (16, "c16h30", "1-hexadecyne", "1-hexadecinei", "l"),
    ];

    for &(n, slug, en, ro_gen, phase) in ALKYNES {
        let formula = format!("C{n}H{}", 2 * n - 2);
        b.push(
            &format!("cmb_alkyne_{slug}"),
            format!("Complete combustion of {en}"),
            format!("Arderea completă a {ro_gen}"),
            Combustion,
            vec![sp(formula.clone(), phase), sp("O2", "g")],
            vec![sp("CO2", "g"), sp("H2O", "l")],
            false,
            "Ignition, excess pure O2".to_owned(),
            "Aprindere, exces de O2 pur".to_owned(),
            None,
            "Exceptionally hot dazzling flame from triple-bond energy release; sooty if oxygen-lean.".to_owned(),
            "Flacără extrem de fierbinte și orbitoare datorită energiei triplei legături; fumegă la lipsă de O2.".to_owned(),
        );
        if n <= 12 {
            add_incomplete_co_combustion(b, &format!("alkyne_{slug}"), &formula, phase, en, ro_gen);
        }
    }

    // Soot-forming (C + H2O) incomplete combustion of classic smoky fuels
    const SOOT_FUELS: &[(&str, &str, &str, &str, &str)] = &[
        ("ch4", "CH4", "g", "methane", "metanului"),
        ("c2h6", "C2H6", "g", "ethane", "etanului"),
        ("c3h8", "C3H8", "g", "propane", "propanului"),
        ("c4h10", "C4H10", "g", "butane", "butanului"),
        ("c8h18", "C8H18", "l", "octane", "octanului"),
        ("c2h4", "C2H4", "g", "ethene", "etenei"),
        ("c3h6", "C3H6", "g", "propene", "propenei"),
        ("c2h2", "C2H2", "g", "acetylene", "acetilenei"),
        ("c6h6", "C6H6", "l", "benzene", "benzenului"),
        ("c7h8", "C7H8", "l", "toluene", "toluenului"),
        ("c10h8", "C10H8", "s", "naphthalene", "naftalinei"),
        ("c2h5oh", "C2H5OH", "l", "ethanol", "etanolului"),
    ];
    for &(slug, formula, phase, en, ro_gen) in SOOT_FUELS {
        add_soot_combustion(b, slug, formula, phase, en, ro_gen);
    }
}

fn gen_combustion_oxygenates(b: &mut Builder) {
    // Primary alcohols C1–C16 (complete + C1–C12 incomplete to CO)
    const ALCOHOLS: &[(usize, &str, &str, &str, &str)] = &[
        (1, "ch3oh", "methanol", "metanolului", "l"),
        (2, "c2h5oh", "ethanol", "etanolului", "l"),
        (3, "c3h7oh", "1-propanol", "1-propanolului", "l"),
        (4, "c4h9oh", "1-butanol", "1-butanolului", "l"),
        (5, "c5h11oh", "1-pentanol (amyl alcohol)", "1-pentanolului (alcoolului amilic)", "l"),
        (6, "c6h13oh", "1-hexanol", "1-hexanolului", "l"),
        (7, "c7h15oh", "1-heptanol", "1-heptanolului", "l"),
        (8, "c8h17oh", "1-octanol", "1-octanolului", "l"),
        (9, "c9h19oh", "1-nonanol", "1-nonanolului", "l"),
        (10, "c10h21oh", "1-decanol", "1-decanolului", "l"),
        (11, "c11h23oh", "1-undecanol", "1-undecanolului", "l"),
        (12, "c12h25oh", "1-dodecanol (lauryl alcohol)", "1-dodecanolului (alcoolului laurilic)", "s"),
        (13, "c13h27oh", "1-tridecanol", "1-tridecanolului", "s"),
        (14, "c14h29oh", "1-tetradecanol (myristyl alcohol)", "1-tetradecanolului (alcoolului miristilic)", "s"),
        (15, "c15h31oh", "1-pentadecanol", "1-pentadecanolului", "s"),
        (16, "c16h33oh", "1-hexadecanol (cetyl alcohol)", "1-hexadecanolului (alcoolului cetilic)", "s"),
    ];

    for &(n, slug, en, ro_gen, phase) in ALCOHOLS {
        let formula = if n == 1 {
            "CH3OH".to_owned()
        } else {
            format!("C{n}H{}OH", 2 * n + 1)
        };
        let (obs_en, obs_ro) = if n <= 3 {
            (
                "Clean pale blue soot-free flame releasing CO2, water, and brisk heat.",
                "Flacără albastru pal curată, fără funingine, eliberând CO2, apă și căldură.",
            )
        } else if n <= 11 {
            (
                "Steady bright blue-yellow flame typical of higher liquid fatty alcohols.",
                "Flacără constantă strălucitoare albastru-galbenă, tipică alcoolilor grași lichizi.",
            )
        } else {
            (
                "Waxy solid fatty alcohol melts and burns with a warm luminous flame.",
                "Alcoolul gras solid ceros se topește și arde cu o flacără caldă luminoasă.",
            )
        };
        b.push(
            &format!("cmb_alc_{slug}"),
            format!("Complete combustion of {en}"),
            format!("Arderea completă a {ro_gen}"),
            Combustion,
            vec![sp(formula.clone(), phase), sp("O2", "g")],
            vec![sp("CO2", "g"), sp("H2O", "l")],
            false,
            "Ignition, excess O2".to_owned(),
            "Aprindere, exces de O2".to_owned(),
            None,
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
        if n <= 12 {
            add_incomplete_co_combustion(b, &format!("alc_{slug}"), &formula, phase, en, ro_gen);
        }
    }

    // Secondary, tertiary, unsaturated, cyclic alcohols & diols/polyols
    const OTHER_ALCOHOLS: &[FuelEntry] = &[
        fuel(
            "isopropanol", "(CH3)2CHOH", "l", "isopropanol (2-propanol)", "izopropanolului (2-propanolului)",
            true, false, false,
            "Ignition in air/O2", "Aprindere în aer/O2",
            "Burns crisply with a clean blue-to-pale-yellow flame and minimal soot.",
            "Arde curat cu o flacără albastră spre galben pal și funingine minimă.",
        ),
        fuel(
            "sec_butanol", "CH3CH(OH)C2H5", "l", "2-butanol (sec-butanol)", "2-butanolului (sec-butanolului)",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Volatile secondary alcohol burns with a bright blue-yellow flame.",
            "Alcoolul secundar volatil arde cu o flacără strălucitoare albastru-galbenă.",
        ),
        fuel(
            "isobutanol", "(CH3)2CHCH2OH", "l", "isobutanol (2-methylpropan-1-ol)", "izobutanolului (2-metilpropan-1-olului)",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Biofuel alcohol burns cleanly with high energy density and low soot.",
            "Alcoolul biocombustibil arde curat cu densitate energetică ridicată și puțină funingine.",
        ),
        fuel(
            "tert_butanol", "(CH3)3COH", "l", "tert-butanol (2-methylpropan-2-ol)", "tert-butanolului (2-metilpropan-2-olului)",
            true, false, false,
            "Warm above 26 C, ignition, excess O2", "Încălzit peste 26 C, aprindere, exces de O2",
            "Compact tertiary alcohol burns rapidly with a clean luminous flame.",
            "Alcoolul terțiar compact arde rapid cu o flacără luminoasă curată.",
        ),
        fuel(
            "isoamyl_alc", "(CH3)2CHCH2CH2OH", "l", "isoamyl alcohol (3-methylbutan-1-ol)", "alcoolului izoamilic (3-metilbutan-1-olului)",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Fusel-oil alcohol burns with a warm bright yellow-blue flame.",
            "Alcoolul de fuzel arde cu o flacără caldă strălucitoare galben-albastră.",
        ),
        fuel(
            "allyl_alc", "CH2CHCH2OH", "l", "allyl alcohol (prop-2-en-1-ol)", "alcoolului alilic (prop-2-en-1-olului)",
            true, false, false,
            "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă",
            "Unsaturated alcohol burns brightly with a slightly luminous yellow flame.",
            "Alcoolul nesaturat arde puternic cu o flacără galbenă ușor luminoasă.",
        ),
        fuel(
            "propargyl_alc", "HCCCH2OH", "l", "propargyl alcohol (prop-2-yn-1-ol)", "alcoolului propargilic (prop-2-in-1-olului)",
            true, false, false,
            "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă",
            "Acetylenic alcohol burns vigorously with a hot luminous flame.",
            "Alcoolul acetilenic arde viguros cu o flacără fierbinte luminoasă.",
        ),
        fuel(
            "cyclopentanol", "C5H9OH", "l", "cyclopentanol", "ciclopentanolului",
            true, false, false,
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Cyclic alcohol burns smoothly with a steady yellow-orange flame.",
            "Alcoolul ciclic arde uniform cu o flacără constantă galben-portocalie.",
        ),
        fuel(
            "cyclohexanol", "C6H11OH", "l", "cyclohexanol", "ciclohexanolului",
            true, false, false,
            "Warm above 25 C, ignition, excess O2", "Încălzit peste 25 C, aprindere, exces de O2",
            "Viscous camphor-scented cyclic alcohol burns with a bright warm flame.",
            "Alcoolul ciclic vâscos cu miros de camfor arde cu o flacără caldă strălucitoare.",
        ),
        fuel(
            "benzyl_alc", "C6H5CH2OH", "l", "benzyl alcohol", "alcoolului benzilic",
            true, false, false,
            "Elevated temperature, excess O2", "Temperatură ridicată, exces de O2",
            "Aromatic alcohol burns with an energetic yellow flame in excess oxygen.",
            "Alcoolul aromatic arde cu o flacără galbenă energică în exces de oxigen.",
        ),
        fuel(
            "menthol", "C10H20O", "s", "menthol", "mentolului",
            true, false, false,
            "Melted solid, ignition, excess O2", "Solid topit, aprindere, exces de O2",
            "Melts to a clear mint-scented liquid and burns with a bright luminous flame.",
            "Se topește într-un lichid limpede cu miros de mentă și arde cu flacără luminoasă.",
        ),
        // Diols & polyols
        fuel(
            "ethylene_glycol", "C2H6O2", "l", "ethylene glycol (ethane-1,2-diol)", "etilenglicolului (etan-1,2-diolului)",
            true, false, false,
            "Heated above 111 C flash point, excess O2", "Încălzit peste punctul de aprindere (111 C), exces de O2",
            "Viscous antifreeze diol burns cleanly with a pale blue-yellow flame.",
            "Diolul vâscos de antigel arde curat cu o flacără albastru-galbenă pal.",
        ),
        fuel(
            "propylene_glycol", "C3H8O2", "l", "propylene glycol (propane-1,2-diol)", "propilenglicolului (propan-1,2-diolului)",
            true, false, false,
            "Heated above 99 C, excess O2", "Încălzit peste 99 C, exces de O2",
            "Combusts smoothly once heated, forming CO2 and condensed water.",
            "Arde uniform după încălzire, formând CO2 și apă condensată.",
        ),
        fuel(
            "propanediol_1_3", "HO(CH2)3OH", "l", "1,3-propanediol", "1,3-propandiolului",
            true, false, false,
            "Heated, ignition, excess O2", "Încălzire, aprindere, exces de O2",
            "Clean combustion of symmetrical diol yielding CO2 and water.",
            "Ardere curată a diolului simetric, producând CO2 și apă.",
        ),
        fuel(
            "butanediol_1_4", "C4H10O2", "l", "1,4-butanediol", "1,4-butandiolului",
            true, false, false,
            "Heated, ignition, excess O2", "Încălzire, aprindere, exces de O2",
            "Burns steadily with a pale yellow-blue flame once ignited.",
            "Arde constant cu o flacără galben-albastră pal după aprindere.",
        ),
        fuel(
            "pentanediol_1_5", "C5H12O2", "l", "1,5-pentanediol", "1,5-pentandiolului",
            true, false, false,
            "Heated, ignition, excess O2", "Încălzire, aprindere, exces de O2",
            "Viscous diol undergoes complete exothermic oxidation to CO2 and water.",
            "Diolul vâscos suferă oxidare completă exotermă la CO2 și apă.",
        ),
        fuel(
            "hexanediol_1_6", "C6H14O2", "s", "1,6-hexanediol", "1,6-hexandiolului",
            true, false, false,
            "Melted above 42 C, excess O2", "Topit peste 42 C, exces de O2",
            "Waxy crystalline diol melts and burns cleanly in excess oxygen.",
            "Diolul cristalin ceros se topește și arde curat în exces de oxigen.",
        ),
        fuel(
            "diethylene_glycol", "HOCH2CH2OCH2CH2OH", "l", "diethylene glycol", "dietilenglicolului",
            true, false, false,
            "Heated above 143 C, excess O2", "Încălzit peste 143 C, exces de O2",
            "High-boiling ether-diol burns cleanly with moderate heat output.",
            "Eter-diolul cu punct de fierbere ridicat arde curat cu degajare moderată de căldură.",
        ),
        fuel(
            "glycerol", "C3H8O3", "l", "glycerol (propane-1,2,3-triol)", "glicerolului (glicerinei)",
            true, false, false,
            "High temperature / bomb calorimeter, excess O2", "Temperatură înaltă / bombă calorimetrică, exces de O2",
            "Viscous triol oxidizes cleanly to CO2 and water in oxygen-rich combustion.",
            "Triolul vâscos se oxidează curat la CO2 și apă în ardere bogată în oxigen.",
        ),
        fuel(
            "erythritol", "C4H10O4", "s", "meso-erythritol", "mezo-eritritolului",
            true, false, false,
            "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2",
            "Crystalline C4 sugar alcohol burns completely releasing heat, CO2, and water.",
            "Alcoolul zaharic cristalin C4 arde complet eliberând căldură, CO2 și apă.",
        ),
        fuel(
            "pentaerythritol", "C(CH2OH)4", "s", "pentaerythritol", "pentaeritritolului",
            true, false, false,
            "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2",
            "Tetraol precursor to PETN oxidizes completely to CO2 and water.",
            "Tetraolul precursor al PETN se oxidează complet la CO2 și apă.",
        ),
        fuel(
            "xylitol", "C5H12O5", "s", "xylitol", "xilitolului",
            true, false, false,
            "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2",
            "Pentitol sweetener burns cleanly in pressurized oxygen.",
            "Îndulcitorul pentitol arde curat în oxigen sub presiune.",
        ),
        fuel(
            "sorbitol", "C6H14O6", "s", "D-sorbitol (glucitol)", "D-sorbitolului (glucitolului)",
            true, false, false,
            "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2",
            "Hexitol sugar alcohol undergoes complete exothermic oxidation.",
            "Alcoolul zaharic hexitol suferă oxidare exotermă completă.",
        ),
    ];
    for f in OTHER_ALCOHOLS {
        add_cho_combustion(b, f);
    }

    // Aldehydes (C1–C12 + unsaturated, dialdehydes, aromatic)
    const ALDEHYDES: &[FuelEntry] = &[
        fuel("hcho", "HCHO", "g", "formaldehyde (methanal)", "formaldehidei (metanalului)", true, false, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Pungent gas burns with a clean pale blue flame yielding CO2 and water.", "Gazul înțepător arde cu o flacără albastru pal curată, formând CO2 și apă."),
        fuel("ch3cho", "CH3CHO", "l", "acetaldehyde (ethanal)", "acetaldehidei (etanalului)", true, false, false, "Low flash point (-39 C), excess O2", "Punct de aprindere scăzut (-39 C), exces de O2", "Extremely volatile aldehyde ignites instantly into a luminous blue-yellow flame.", "Aldehida extrem de volatilă se aprinde instantaneu într-o flacără albastru-galbenă."),
        fuel("c2h5cho", "C2H5CHO", "l", "propanal (propionaldehyde)", "propanalului (propionaldehidei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Volatile C3 aldehyde burns briskly with a bright warm flame.", "Aldehida C3 volatilă arde energic cu o flacără caldă strălucitoare."),
        fuel("c3h7cho", "C3H7CHO", "l", "butanal (butyraldehyde)", "butanalului (butiraldehidei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Pungent liquid aldehyde burns cleanly with a luminous yellow-blue flame.", "Aldehida lichidă înțepătoare arde curat cu flacără luminoasă galben-albastră."),
        fuel("c4h9cho", "C4H9CHO", "l", "pentanal (valeraldehyde)", "pentanalului (valeraldehidei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Flammable C5 aldehyde oxidizes exothermically to CO2 and water.", "Aldehida C5 inflamabilă se oxidează exoterm la CO2 și apă."),
        fuel("c5h11cho", "C5H11CHO", "l", "hexanal (caproaldehyde)", "hexanalului (caproaldehidei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Grassy-scented C6 aldehyde burns smoothly with a luminous flame.", "Aldehida C6 cu miros de iarbă arde uniform cu flacără luminoasă."),
        fuel("c6h13cho", "C6H13CHO", "l", "heptanal", "heptanalului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Oily liquid aldehyde combusts cleanly in excess oxygen.", "Aldehida lichidă uleioasă arde curat în exces de oxigen."),
        fuel("c7h15cho", "C7H15CHO", "l", "octanal", "octanalului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Citrus-scented C8 aldehyde burns with a bright warm hydrocarbon-like flame.", "Aldehida C8 cu aromă de citrice arde cu o flacără caldă strălucitoare."),
        fuel("c8h17cho", "C8H17CHO", "l", "nonanal", "nonanalului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Fatty C9 aldehyde undergoes complete combustion to CO2 and water.", "Aldehida grasă C9 suferă ardere completă la CO2 și apă."),
        fuel("c9h19cho", "C9H19CHO", "l", "decanal", "decanalului", true, false, false, "Heated, ignition, excess O2", "Încălzire, aprindere, exces de O2", "High-boiling C10 fragrance aldehyde burns with a luminous flame.", "Aldehida parfumată C10 cu punct de fierbere ridicat arde cu flacără luminoasă."),
        fuel("c10h21cho", "C10H21CHO", "l", "undecanal", "undecanalului", true, false, false, "Heated, ignition, excess O2", "Încălzire, aprindere, exces de O2", "Long-chain aldehyde burns smoothly with strong exothermic heat release.", "Aldehida cu catenă lungă arde uniform cu degajare exotermă puternică."),
        fuel("c11h23cho", "C11H23CHO", "s", "dodecanal (lauraldehyde)", "dodecanalului (lauraldehidei)", true, false, false, "Melted solid, ignition, excess O2", "Solid topit, aprindere, exces de O2", "Waxy C12 aldehyde melts and burns with a bright candle-like flame.", "Aldehida cerată C12 se topește și arde cu o flacără luminoasă."),
        fuel("acrolein", "CH2CHCHO", "l", "acrolein (propenal)", "acroleinei (propenalului)", true, false, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Acrid volatile unsaturated aldehyde ignites readily with a bright yellow flame.", "Aldehida nesaturată acră și volatilă se aprinde ușor cu flacără galbenă."),
        fuel("crotonaldehyde", "CH3CHCHCHO", "l", "crotonaldehyde (but-2-enal)", "crotonaldehidei (but-2-enalului)", true, false, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Conjugated enal burns briskly with a luminous exothermic flame.", "Enalul conjugat arde energic cu o flacără luminoasă exotermă."),
        fuel("glyoxal", "(CHO)2", "l", "glyoxal (ethanedial)", "glioxalului (etandialului)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Simplest dialdehyde oxidizes completely to CO2 and water.", "Cea mai simplă dialdehidă se oxidează complet la CO2 și apă."),
        fuel("glutaraldehyde", "OHC(CH2)3CHO", "l", "glutaraldehyde (pentanedial)", "glutaraldehidei (pentandialului)", true, false, false, "Heated, excess O2", "Încălzire, exces de O2", "C5 dialdehyde burns completely in oxygen-rich atmosphere.", "Dialdehida C5 arde complet într-o atmosferă bogată în oxigen."),
        fuel("benzaldehyde", "C6H5CHO", "l", "benzaldehyde", "benzaldehidei", true, false, false, "Heated above 63 C, excess O2", "Încălzită peste 63 C, exces de O2", "Almond-scented aromatic aldehyde burns with a bright yellow flame.", "Aldehida aromatică cu miros de migdale arde cu o flacără galbenă strălucitoare."),
        fuel("cinnamaldehyde", "C6H5CHCHCHO", "l", "cinnamaldehyde", "cinamaldehidei", true, false, false, "Heated, excess O2", "Încălzire, exces de O2", "Cinnamon-scented conjugated aromatic aldehyde burns with a smoky yellow flame in air.", "Aldehida aromatică cu miros de scorțișoară arde cu flacără galbenă."),
        fuel("furfural", "C4H3OCHO", "l", "furfural (furan-2-carbaldehyde)", "furfuralului (furan-2-carbaldehidei)", true, false, false, "Heated above 60 C, excess O2", "Încălzit peste 60 C, exces de O2", "Biomass-derived heterocyclic aldehyde oxidizes exothermically to CO2 and water.", "Aldehida heterociclică derivată din biomasă se oxidează exoterm la CO2 și apă."),
        fuel("salicylaldehyde", "HOC6H4CHO", "l", "salicylaldehyde", "salicilaldehidei", true, false, false, "Heated, excess O2", "Încălzire, exces de O2", "Phenolic aromatic aldehyde burns completely in excess oxygen.", "Aldehida aromatică fenolică arde complet în exces de oxigen."),
        fuel("vanillin", "C8H8O3", "s", "vanillin", "vanilinei", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Vanilla-scented crystalline solid oxidizes completely releasing CO2 and water.", "Solidul cristalin cu aromă de vanilie se oxidează complet la CO2 și apă."),
    ];
    for f in ALDEHYDES {
        add_cho_combustion(b, f);
    }

    // Ketones
    const KETONES: &[FuelEntry] = &[
        fuel("acetone", "CH3COCH3", "l", "acetone (propanone)", "acetonei (propanonei)", true, false, false, "Ignition in air/O2", "Aprindere în aer/O2", "Highly flammable ketone flashes instantly into a bright blue-yellow flame.", "Cetona foarte inflamabilă se aprinde instantaneu într-o flacără albastru-galbenă."),
        fuel("mek", "CH3COC2H5", "l", "butanone (methyl ethyl ketone, MEK)", "butanonei (metil-etil-cetonei, MEK)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Volatile industrial solvent ketone burns briskly with bright warm flame.", "Cetona solvent industrial volatil arde energic cu flacără caldă strălucitoare."),
        fuel("pentanone_3", "C2H5COC2H5", "l", "3-pentanone (diethyl ketone)", "3-pentanonei (dietil-cetonei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Symmetrical C5 ketone burns cleanly with a bright yellow-blue flame.", "Cetona C5 simetrică arde curat cu flacără strălucitoare galben-albastră."),
        fuel("pentanone_2", "CH3COC3H7", "l", "2-pentanone (methyl propyl ketone)", "2-pentanonei (metil-propil-cetonei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Volatile C5 methyl ketone burns rapidly releasing CO2 and water.", "Metil-cetona C5 volatilă arde rapid eliberând CO2 și apă."),
        fuel("hexanone_2", "CH3COC4H9", "l", "2-hexanone", "2-hexanonei", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Liquid C6 ketone combusts smoothly with a bright luminous flame.", "Cetona lichidă C6 arde uniform cu flacără luminoasă strălucitoare."),
        fuel("mibk", "CH3COCH2CH(CH3)2", "l", "methyl isobutyl ketone (MIBK)", "metil-izobutil-cetonei (MIBK)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Branched ketone solvent burns briskly with a luminous exothermic flame.", "Cetona solvent ramificată arde energic cu o flacără luminoasă exotermă."),
        fuel("heptanone_2", "CH3COC5H11", "l", "2-heptanone", "2-heptanonei", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Fruity C7 ketone burns steadily with a bright yellow flame.", "Cetona C7 cu miros fructat arde constant cu flacără galbenă strălucitoare."),
        fuel("octanone_2", "CH3COC6H13", "l", "2-octanone", "2-octanonei", true, false, false, "Heated, ignition, excess O2", "Încălzire, aprindere, exces de O2", "C8 liquid ketone oxidizes cleanly to CO2 and water in excess oxygen.", "Cetona lichidă C8 se oxidează curat la CO2 și apă în exces de oxigen."),
        fuel("cyclopentanone", "C5H8O", "l", "cyclopentanone", "ciclopentanonei", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Minty cyclic C5 ketone burns rapidly with a bright luminous flame.", "Cetona ciclică C5 cu miros mentolat arde rapid cu flacără luminoasă."),
        fuel("cyclohexanone", "C6H10O", "l", "cyclohexanone", "ciclohexanonei", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Nylon-precursor cyclic ketone burns smoothly with warm yellow flame.", "Cetona ciclică precursor al nailonului arde uniform cu flacără galbenă caldă."),
        fuel("cycloheptanone", "C7H12O", "l", "cycloheptanone", "cicloheptanonei", true, false, false, "Heated, ignition, excess O2", "Încălzire, aprindere, exces de O2", "Seven-membered cyclic ketone burns completely in excess oxygen.", "Cetona ciclică cu șapte atomi arde complet în exces de oxigen."),
        fuel("acetophenone", "C6H5COCH3", "l", "acetophenone", "acetofenonei", true, false, false, "Heated above 77 C, excess O2", "Încălzită peste 77 C, exces de O2", "Aromatic ketone burns with an energetic luminous yellow flame.", "Cetona aromatică arde cu o flacără galbenă luminoasă energică."),
        fuel("benzophenone", "(C6H5)2CO", "s", "benzophenone", "benzofenonei", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline diaryl ketone undergoes complete combustion in excess oxygen.", "Diaril-cetona cristalină suferă ardere completă în exces de oxigen."),
        fuel("diacetyl", "CH3COCOCH3", "l", "diacetyl (butane-2,3-dione)", "diacetilului (butan-2,3-dionei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Yellow butter-scented vicinal diketone ignites readily with blue-yellow flame.", "Dicetona vicinală galbenă cu aromă de unt se aprinde ușor cu flacără albastru-galbenă."),
        fuel("acetylacetone", "CH3COCH2COCH3", "l", "acetylacetone (pentane-2,4-dione)", "acetilacetonei (pentan-2,4-dionei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Beta-diketone chelating solvent burns cleanly in excess oxygen.", "Beta-dicetona solvent chelator arde curat în exces de oxigen."),
        fuel("camphor", "C10H16O", "s", "camphor", "camforului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Subliming waxy terpene ketone burns readily with a bright smoky flame in air.", "Cetona terpenică cerată sublimabilă arde ușor cu flacără luminoasă."),
        fuel("benzoquinone", "C6H4O2", "s", "1,4-benzoquinone", "1,4-benzochinonei", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Yellow pungent quinone crystals oxidize completely to CO2 and water.", "Cristalele galbene înțepătoare de chinonă se oxidează complet la CO2 și apă."),
    ];
    for f in KETONES {
        add_cho_combustion(b, f);
    }

    // Ethers
    const ETHERS: &[FuelEntry] = &[
        fuel("dme", "(CH3)2O", "g", "dimethyl ether (DME)", "dimetil-eterului (DME)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Clean-burning diesel-substitute gas produces a soot-free blue flame.", "Gazul combustibil curat produce o flacără albastră fără funingine."),
        fuel("eme", "CH3OC2H5", "g", "ethyl methyl ether", "etil-metil-eterului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Volatile asymmetric ether burns briskly with a bright blue-yellow flame.", "Eterul asimetric volatil arde energic cu o flacără albastru-galbenă."),
        fuel("diethyl_ether", "(C2H5)2O", "l", "diethyl ether", "dietil-eterului", true, false, false, "Low flash point (-45 C), excess O2", "Punct de aprindere scăzut (-45 C), exces de O2", "Heavy flammable vapor flashes instantaneously into a hot bright flame.", "Vaporii grei inflamabili se aprind instantaneu într-o flacără fierbinte strălucitoare."),
        fuel("dipropyl_ether", "(C3H7)2O", "l", "dipropyl ether", "dipropil-eterului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Flammable liquid ether burns rapidly with a luminous yellow flame.", "Eterul lichid inflamabil arde rapid cu o flacără galbenă luminoasă."),
        fuel("diisopropyl_ether", "((CH3)2CH)2O", "l", "diisopropyl ether", "diizopropil-eterului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Branched ether flashes rapidly producing an energetic luminous flame.", "Eterul ramificat se aprinde rapid producând o flacără luminoasă energică."),
        fuel("dibutyl_ether", "(C4H9)2O", "l", "dibutyl ether", "dibutil-eterului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "C8 ether burns steadily with high calorific release and bright flame.", "Eterul C8 arde constant cu degajare calorică mare și flacără strălucitoare."),
        fuel("mtbe", "CH3OC(CH3)3", "l", "methyl tert-butyl ether (MTBE)", "metil-tert-butil-eterului (MTBE)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Fuel oxygenate burns cleanly with reduced soot and high octane stability.", "Oxigenatul de benzină arde curat cu funingine redusă și ardere stabilă."),
        fuel("etbe", "C2H5OC(CH3)3", "l", "ethyl tert-butyl ether (ETBE)", "etil-tert-butil-eterului (ETBE)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Bioethanol-derived ether oxygenate burns cleanly with bright flame.", "Eterul oxigenat derivat din bioetanol arde curat cu flacără strălucitoare."),
        fuel("tame", "CH3OC(CH3)2C2H5", "l", "tert-amyl methyl ether (TAME)", "tert-amil-metil-eterului (TAME)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Oxygenated gasoline blendstock burns smoothly releasing CO2 and water.", "Aditivul oxigenat pentru benzină arde uniform eliberând CO2 și apă."),
        fuel("glyme", "CH3OCH2CH2OCH3", "l", "1,2-dimethoxyethane (glyme)", "1,2-dimetoxietanului (glimei)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Volatile diether solvent burns briskly with a clean pale yellow-blue flame.", "Solventul dieter volatil arde energic cu flacără curată galben-albastră pal."),
        fuel("diglyme", "CH3O(CH2CH2O)2CH3", "l", "diglyme", "diglimei", true, false, false, "Heated above 57 C, excess O2", "Încălzită peste 57 C, exces de O2", "High-boiling polyether solvent undergoes clean complete combustion.", "Solventul polieter cu punct de fierbere ridicat suferă ardere completă curată."),
        fuel("anisole", "C6H5OCH3", "l", "anisole (methoxybenzene)", "anisolului (metoxibenzenului)", true, false, false, "Heated above 52 C, excess O2", "Încălzit peste 52 C, exces de O2", "Anise-scented aromatic ether burns with a bright yellow exothermic flame.", "Eterul aromatic cu miros de anason arde cu o flacără galbenă exotermă."),
        fuel("phenetole", "C6H5OC2H5", "l", "phenetole (ethoxybenzene)", "fenetolului (etoxibenzenului)", true, false, false, "Heated above 63 C, excess O2", "Încălzit peste 63 C, exces de O2", "Aromatic ether combusts energetically yielding CO2 and condensed water.", "Eterul aromatic arde energic formând CO2 și apă condensată."),
        fuel("diphenyl_ether", "(C6H5)2O", "s", "diphenyl ether", "difenil-eterului", true, false, false, "Melted / bomb calorimeter, excess O2", "Topit / bombă calorimetrică, exces de O2", "Geranium-scented diaryl ether burns with intense heat in excess oxygen.", "Diaril-eterul cu aromă de mușcată arde cu căldură intensă în exces de oxigen."),
    ];
    for f in ETHERS {
        add_cho_combustion(b, f);
    }

    // Esters, lactones & anhydrides
    const ESTERS: &[FuelEntry] = &[
        fuel("methyl_formate", "HCOOCH3", "l", "methyl formate", "formiatului de metil", true, false, false, "Low flash point (-19 C), excess O2", "Punct de aprindere scăzut (-19 C), exces de O2", "Highly volatile ester burns cleanly with a pale blue flame.", "Esterul foarte volatil arde curat cu o flacără albastru pal."),
        fuel("ethyl_formate", "HCOOC2H5", "l", "ethyl formate", "formiatului de etil", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Rum-scented volatile ester burns crisply with a clean blue-yellow flame.", "Esterul volatil cu aromă de rom arde curat cu flacără albastru-galbenă."),
        fuel("methyl_acetate", "CH3COOCH3", "l", "methyl acetate", "acetatului de metil", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Volatile fruity ester burns cleanly releasing CO2 and water.", "Esterul fructat volatil arde curat eliberând CO2 și apă."),
        fuel("ethyl_acetate", "CH3COOC2H5", "l", "ethyl acetate", "acetatului de etil", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Pear-scented solvent flashes into a bright blue-yellow flame.", "Solventul cu aromă de pere se aprinde într-o flacără albastru-galbenă."),
        fuel("propyl_acetate", "CH3COOC3H7", "l", "propyl acetate", "acetatului de propil", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Flammable C5 ester burns smoothly with a luminous warm flame.", "Esterul inflamabil C5 arde uniform cu o flacără caldă luminoasă."),
        fuel("butyl_acetate", "CH3COOC4H9", "l", "butyl acetate", "acetatului de butil", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Lacquer solvent ester combusts with a bright yellow-blue flame.", "Esterul solvent de lac arde cu o flacără strălucitoare galben-albastră."),
        fuel("isoamyl_acetate", "CH3COOCH2CH2CH(CH3)2", "l", "isoamyl acetate (banana oil)", "acetatului de izoamil (uleiului de banane)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Banana-scented ester burns steadily with a warm luminous flame.", "Esterul cu aromă de banane arde constant cu o flacără caldă luminoasă."),
        fuel("octyl_acetate", "CH3COOC8H17", "l", "octyl acetate", "acetatului de octil", true, false, false, "Heated above 86 C, excess O2", "Încălzit peste 86 C, exces de O2", "Orange-scented C10 ester burns with a bright luminous exothermic flame.", "Esterul C10 cu aromă de portocală arde cu flacără luminoasă exotermă."),
        fuel("ethyl_propionate", "C2H5COOC2H5", "l", "ethyl propionate", "propionatului de etil", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Pineapple-scented ester burns smoothly releasing CO2 and water.", "Esterul cu aromă de ananas arde uniform eliberând CO2 și apă."),
        fuel("ethyl_butyrate", "C3H7COOC2H5", "l", "ethyl butyrate", "butiratului de etil", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Fruity ester combusts cleanly with a bright yellow-tipped flame.", "Esterul fructat arde curat cu o flacără strălucitoare cu vârf galben."),
        fuel("methyl_benzoate", "C6H5COOCH3", "l", "methyl benzoate", "benzoatului de metil", true, false, false, "Heated above 83 C, excess O2", "Încălzit peste 83 C, exces de O2", "Aromatic ester burns vigorously with a yellow flame in excess oxygen.", "Esterul aromatic arde viguros cu o flacără galbenă în exces de oxigen."),
        fuel("ethyl_benzoate", "C6H5COOC2H5", "l", "ethyl benzoate", "benzoatului de etil", true, false, false, "Heated above 88 C, excess O2", "Încălzit peste 88 C, exces de O2", "Fragrant aromatic ester undergoes complete exothermic combustion.", "Esterul aromatic parfumat suferă ardere completă exotermă."),
        fuel("methyl_salicylate", "HOC6H4COOCH3", "l", "methyl salicylate (oil of wintergreen)", "salicilatului de metil", true, false, false, "Heated above 96 C, excess O2", "Încălzit peste 96 C, exces de O2", "Wintergreen-scented phenolic ester oxidizes completely to CO2 and water.", "Esterul fenolic cu miros de salcie de iarnă se oxidează complet la CO2 și apă."),
        fuel("methyl_methacrylate", "C5H8O2", "l", "methyl methacrylate (MMA)", "metacrilatului de metil (MMA)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Acrylic monomer burns rapidly with a bright luminous exothermic flame.", "Monomerul acrilic arde rapid cu o flacără luminoasă exotermă."),
        fuel("vinyl_acetate", "CH3COOCHCH2", "l", "vinyl acetate", "acetatului de vinil", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Unsaturated monomer ester flashes readily into a bright yellow flame.", "Esterul monomer nesaturat se aprinde ușor într-o flacără galbenă strălucitoare."),
        fuel("diethyl_oxalate", "(COOC2H5)2", "l", "diethyl oxalate", "oxalatului de dietil", true, false, false, "Heated above 76 C, excess O2", "Încălzit peste 76 C, exces de O2", "Diester undergoes clean combustion releasing CO2 and condensed water.", "Diesterul suferă ardere curată eliberând CO2 și apă condensată."),
        fuel("diethyl_malonate", "CH2(COOC2H5)2", "l", "diethyl malonate", "malonatului de dietil", true, false, false, "Heated above 93 C, excess O2", "Încălzit peste 93 C, exces de O2", "Apple-scented diester burns steadily in excess oxygen.", "Diesterul cu miros de mere arde constant în exces de oxigen."),
        fuel("ethyl_acetoacetate", "CH3COCH2COOC2H5", "l", "ethyl acetoacetate", "acetoacetatului de etil", true, false, false, "Heated above 70 C, excess O2", "Încălzit peste 70 C, exces de O2", "Beta-keto ester burns cleanly yielding CO2 and water.", "Beta-cetoesterul arde curat producând CO2 și apă."),
        fuel("methyl_palmitate", "C15H31COOCH3", "s", "methyl palmitate (biodiesel FAME)", "palmitatului de metil (biodiesel FAME)", true, false, false, "Ignition / diesel injector, excess O2", "Aprindere / injector diesel, exces de O2", "Saturated biodiesel fatty acid methyl ester burns cleanly with high cetane energy.", "Esterul metilic al acidului palmitic (biodiesel) arde curat cu energie ridicată."),
        fuel("methyl_stearate", "C17H35COOCH3", "s", "methyl stearate (biodiesel FAME)", "stearatului de metil (biodiesel FAME)", true, false, false, "Melted / diesel combustion, excess O2", "Topit / ardere diesel, exces de O2", "Long-chain C18 biodiesel ester releases large heat of combustion.", "Esterul biodiesel cu catenă lungă C18 eliberează o căldură mare de ardere."),
        fuel("methyl_oleate", "C17H33COOCH3", "l", "methyl oleate (biodiesel FAME)", "oleatului de metil (biodiesel FAME)", true, false, false, "Diesel spray / ignition, excess O2", "Pulverizare diesel / aprindere, exces de O2", "Primary liquid biodiesel component burns smoothly with low particulate emission.", "Componentul lichid principal al biodieselului arde uniform cu emisii reduse."),
        fuel("tripalmitin", "C3H5(OOCC15H31)3", "s", "tripalmitin (palm oil triglyceride)", "tripalmitinei (trigliceridei din ulei de palmier)", true, false, false, "Bomb calorimeter / metabolic oxidation, excess O2", "Bombă calorimetrică / oxidare metabolică, exces de O2", "Dense lipid triglyceride releases exceptionally high energy (~39 kJ/g).", "Triglicerida lipidică densă eliberează o energie excepțional de ridicată (~39 kJ/g)."),
        fuel("tristearin", "C3H5(OOCC17H35)3", "s", "tristearin (tallow triglyceride)", "tristearinei (trigliceridei din seu)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Saturated C57 fat undergoes strongly exothermic complete oxidation.", "Grăsimea saturată C57 suferă oxidare completă puternic exotermă."),
        fuel("triolein", "C3H5(OOCC17H33)3", "l", "triolein (olive oil triglyceride)", "trioleinei (trigliceridei din ulei de măsline)", true, false, false, "Wick / bomb calorimeter, excess O2", "Fitil / bombă calorimetrică, exces de O2", "Liquid vegetable oil triglyceride burns with a bright warm lamp flame.", "Triglicerida lichidă din ulei vegetal arde cu o flacără caldă luminoasă."),
        fuel("gbl", "C4H6O2", "l", "gamma-butyrolactone (GBL)", "gama-butirolactonei (GBL)", true, false, false, "Heated above 98 C, excess O2", "Încălzită peste 98 C, exces de O2", "Cyclic five-membered lactone oxidizes cleanly to CO2 and water.", "Lactona ciclică cu cinci atomi se oxidează curat la CO2 și apă."),
        fuel("caprolactone", "C6H10O2", "l", "epsilon-caprolactone", "epsilon-caprolactonei", true, false, false, "Heated above 109 C, excess O2", "Încălzită peste 109 C, exces de O2", "Seven-membered cyclic lactone undergoes complete exothermic combustion.", "Lactona ciclică cu șapte atomi suferă ardere completă exotermă."),
        fuel("acetic_anhydride", "(CH3CO)2O", "l", "acetic anhydride", "anhidridei acetice", true, false, false, "Heated above 49 C, excess O2", "Încălzită peste 49 C, exces de O2", "Pungent acid anhydride burns cleanly yielding CO2 and water.", "Anhidrida acidă înțepătoare arde curat formând CO2 și apă."),
    ];
    for f in ESTERS {
        add_cho_combustion(b, f);
    }

    // Incomplete combustion to CO for key oxygenates & aromatics
    const INC_OXY_AROM: &[(&str, &str, &str, &str, &str)] = &[
        ("c6h6", "C6H6", "l", "benzene", "benzenului"),
        ("c7h8", "C7H8", "l", "toluene", "toluenului"),
        ("c8h10", "C8H10", "l", "p-xylene", "p-xilenului"),
        ("c10h8", "C10H8", "s", "naphthalene", "naftalinei"),
        ("c6h5oh", "C6H5OH", "s", "phenol", "fenolului"),
        ("acetone", "CH3COCH3", "l", "acetone", "acetonei"),
        ("diethyl_ether", "(C2H5)2O", "l", "diethyl ether", "dietil-eterului"),
        ("dme", "(CH3)2O", "g", "dimethyl ether", "dimetil-eterului"),
        ("thf", "C4H8O", "l", "tetrahydrofuran", "tetrahidrofuranului"),
        ("mtbe", "CH3OC(CH3)3", "l", "MTBE", "MTBE-ului"),
        ("glucose", "C6H12O6", "s", "D-glucose", "D-glucozei"),
        ("glycerol", "C3H8O3", "l", "glycerol", "glicerolului"),
        ("isopropanol", "(CH3)2CHOH", "l", "isopropanol", "izopropanolului"),
        ("isooctane", "(CH3)3CCH2CH(CH3)2", "l", "isooctane", "izooctanului"),
    ];
    for &(slug, formula, phase, en, ro_gen) in INC_OXY_AROM {
        add_incomplete_co_combustion(b, slug, formula, phase, en, ro_gen);
    }
}

fn gen_combustion_acids_sugars_aromatics(b: &mut Builder) {
    // Saturated monocarboxylic acids C1–C20
    const SAT_ACIDS: &[(&str, &str, &str, &str, &str)] = &[
        ("formic", "HCOOH", "l", "formic acid (methanoic acid)", "acidului formic (metanoic)"),
        ("acetic", "CH3COOH", "l", "acetic acid (ethanoic acid)", "acidului acetic (etanoic)"),
        ("propionic", "C2H5COOH", "l", "propionic acid (propanoic acid)", "acidului propionic (propanoic)"),
        ("butyric", "C3H7COOH", "l", "butyric acid (butanoic acid)", "acidului butiric (butanoic)"),
        ("valeric", "C4H9COOH", "l", "valeric acid (pentanoic acid)", "acidului valeric (pentanoic)"),
        ("hexanoic", "C5H11COOH", "l", "hexanoic acid (caproic acid)", "acidului hexanoic (caproic)"),
        ("heptanoic", "C6H13COOH", "l", "heptanoic acid (enanthic acid)", "acidului heptanoic (enantic)"),
        ("octanoic", "C7H15COOH", "l", "octanoic acid (caprylic acid)", "acidului octanoic (caprilic)"),
        ("nonanoic", "C8H17COOH", "l", "nonanoic acid (pelargonic acid)", "acidului nonanoic (pelargonic)"),
        ("decanoic", "C9H19COOH", "s", "decanoic acid (capric acid)", "acidului decanoic (capric)"),
        ("undecanoic", "C10H21COOH", "s", "undecanoic acid", "acidului undecanoic"),
        ("lauric", "C11H23COOH", "s", "lauric acid (dodecanoic acid)", "acidului lauric (dodecanoic)"),
        ("tridecanoic", "C12H25COOH", "s", "tridecanoic acid", "acidului tridecanoic"),
        ("myristic", "C13H27COOH", "s", "myristic acid (tetradecanoic acid)", "acidului miristic (tetradecanoic)"),
        ("pentadecanoic", "C14H29COOH", "s", "pentadecanoic acid", "acidului pentadecanoic"),
        ("palmitic", "C15H31COOH", "s", "palmitic acid (hexadecanoic acid)", "acidului palmitic (hexadecanoic)"),
        ("margaric", "C16H33COOH", "s", "margaric acid (heptadecanoic acid)", "acidului margaric (heptadecanoic)"),
        ("stearic", "C17H35COOH", "s", "stearic acid (octadecanoic acid)", "acidului stearic (octadecanoic)"),
        ("nonadecanoic", "C18H37COOH", "s", "nonadecanoic acid", "acidului nonadecanoic"),
        ("arachidic", "C19H39COOH", "s", "arachidic acid (icosanoic acid)", "acidului arahidic (eicosanoic)"),
    ];
    for &(slug, formula, phase, en, ro_gen) in SAT_ACIDS {
        b.push(
            &format!("cmb_acid_{slug}"),
            format!("Complete combustion of {en}"),
            format!("Arderea completă a {ro_gen}"),
            Combustion,
            vec![sp(formula, phase), sp("O2", "g")],
            vec![sp("CO2", "g"), sp("H2O", "l")],
            false,
            "Bomb calorimeter / elevated temperature, excess O2".to_owned(),
            "Bombă calorimetrică / temperatură ridicată, exces de O2".to_owned(),
            None,
            "Complete exothermic oxidation of the carboxylic acid to CO2 and liquid water.".to_owned(),
            "Oxidare completă exotermă a acidului carboxilic la CO2 și apă lichidă.".to_owned(),
        );
    }

    // Dicarboxylic, unsaturated fatty, hydroxy, keto & aromatic acids
    const SPECIAL_ACIDS: &[FuelEntry] = &[
        // Dicarboxylic C2–C10
        fuel("oxalic", "H2C2O4", "s", "oxalic acid (ethanedioic acid)", "acidului oxalic (etandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Highly oxidized diacid yields mostly CO2 with modest heat release.", "Diacidul puternic oxidat produce preponderent CO2 cu degajare moderată de căldură."),
        fuel("malonic", "CH2(COOH)2", "s", "malonic acid (propanedioic acid)", "acidului malonic (propandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline C3 dicarboxylic acid oxidizes completely to CO2 and water.", "Acidul dicarboxilic cristalin C3 se oxidează complet la CO2 și apă."),
        fuel("succinic", "(CH2COOH)2", "s", "succinic acid (butanedioic acid)", "acidului succinic (butandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Krebs-cycle dicarboxylic acid undergoes complete exothermic oxidation.", "Acidul dicarboxilic din ciclul Krebs suferă oxidare completă exotermă."),
        fuel("glutaric", "HOOC(CH2)3COOH", "s", "glutaric acid (pentanedioic acid)", "acidului glutaric (pentandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "C5 dicarboxylic acid burns cleanly in pressurized oxygen.", "Acidul dicarboxilic C5 arde curat în oxigen sub presiune."),
        fuel("adipic", "HOOC(CH2)4COOH", "s", "adipic acid (hexanedioic acid)", "acidului adipic (hexandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Nylon-6,6 monomer diacid oxidizes completely to CO2 and water.", "Diacidul monomer al nailonului 6,6 se oxidează complet la CO2 și apă."),
        fuel("pimelic", "HOOC(CH2)5COOH", "s", "pimelic acid (heptanedioic acid)", "acidului pimelic (heptandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "C7 diacid undergoes complete exothermic oxidation in excess oxygen.", "Diacidul C7 suferă oxidare completă exotermă în exces de oxigen."),
        fuel("suberic", "HOOC(CH2)6COOH", "s", "suberic acid (octanedioic acid)", "acidului suberic (octandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "C8 dicarboxylic acid combusts completely yielding CO2 and water.", "Acidul dicarboxilic C8 arde complet producând CO2 și apă."),
        fuel("azelaic", "HOOC(CH2)7COOH", "s", "azelaic acid (nonanedioic acid)", "acidului azelaic (nonandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "C9 diacid oxidizes exothermically in oxygen-rich calorimetry.", "Diacidul C9 se oxidează exoterm în calorimetrie bogată în oxigen."),
        fuel("sebacic", "HOOC(CH2)8COOH", "s", "sebacic acid (decanedioic acid)", "acidului sebacic (decandioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "C10 castor-oil diacid burns completely to CO2 and water.", "Diacidul C10 din ulei de ricin arde complet la CO2 și apă."),
        // Unsaturated & fatty acids
        fuel("acrylic", "C2H3COOH", "l", "acrylic acid (propenoic acid)", "acidului acrilic (propenoic)", true, false, false, "Heated above 54 C, excess O2", "Încălzit peste 54 C, exces de O2", "Pungent unsaturated acid burns completely yielding CO2 and water.", "Acidul nesaturat înțepător arde complet producând CO2 și apă."),
        fuel("methacrylic", "CH2C(CH3)COOH", "l", "methacrylic acid", "acidului metacrilic", true, false, false, "Heated, excess O2", "Încălzire, exces de O2", "Acrylic monomer acid oxidizes completely in excess oxygen.", "Acidul monomer acrilic se oxidează complet în exces de oxigen."),
        fuel("crotonic", "CH3CHCHCOOH", "s", "crotonic acid (but-2-enoic acid)", "acidului crotonic (but-2-enoic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline unsaturated C4 acid burns completely to CO2 and water.", "Acidul nesaturat cristalin C4 arde complet la CO2 și apă."),
        fuel("fumaric", "HOOCCHCHCOOH", "s", "fumaric acid (trans-butenedioic acid)", "acidului fumaric (trans-butendioic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Subliming Krebs-cycle diacid oxidizes cleanly in pressurized oxygen.", "Diacidul sublimabil din ciclul Krebs se oxidează curat în oxigen."),
        fuel("sorbic", "C5H7COOH", "s", "sorbic acid (hexa-2,4-dienoic acid)", "acidului sorbic (hexa-2,4-dienoic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Food-preservative conjugated dienoic acid burns completely in O2.", "Acidul dienoic conjugat conservant alimentar arde complet în O2."),
        fuel("cinnamic", "C6H5CHCHCOOH", "s", "trans-cinnamic acid", "acidului trans-cinamic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Aromatic unsaturated acid oxidizes completely with high heat release.", "Acidul aromatic nesaturat se oxidează complet cu degajare mare de căldură."),
        fuel("palmitoleic", "C15H29COOH", "l", "palmitoleic acid (omega-7 C16:1)", "acidului palmitoleic (omega-7 C16:1)", true, false, false, "Bomb calorimeter / metabolic, excess O2", "Bombă calorimetrică / metabolic, exces de O2", "Monounsaturated C16 fatty acid releases intense combustion heat.", "Acidul gras mononesaturat C16 eliberează o căldură intensă de ardere."),
        fuel("oleic", "C17H33COOH", "l", "oleic acid (omega-9 C18:1)", "acidului oleic (omega-9 C18:1)", true, false, false, "Heated / bomb calorimeter, excess O2", "Încălzire / bombă calorimetrică, exces de O2", "Principal olive-oil fatty acid burns with high energy density.", "Principalul acid gras din uleiul de măsline arde cu densitate energetică ridicată."),
        fuel("linoleic", "C17H31COOH", "l", "linoleic acid (omega-6 C18:2)", "acidului linoleic (omega-6 C18:2)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Essential polyunsaturated fatty acid undergoes vigorous complete oxidation.", "Acidul gras esențial polinesaturat suferă oxidare completă viguroasă."),
        fuel("linolenic", "C17H29COOH", "l", "alpha-linolenic acid (omega-3 C18:3)", "acidului alfa-linolenic (omega-3 C18:3)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Flaxseed omega-3 fatty acid burns completely releasing high energy.", "Acidul gras omega-3 din ulei de in arde complet eliberând energie ridicată."),
        fuel("ricinoleic", "C17H32(OH)COOH", "l", "ricinoleic acid (castor-oil fatty acid)", "acidului ricinoleic (din ulei de ricin)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Hydroxy-unsaturated C18 fatty acid oxidizes completely to CO2 and water.", "Hidroxiacidul gras nesaturat C18 se oxidează complet la CO2 și apă."),
        fuel("arachidonic", "C19H31COOH", "l", "arachidonic acid (omega-6 C20:4)", "acidului arahidonic (omega-6 C20:4)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Polyunsaturated C20 eicosanoid precursor burns exothermically to CO2 and H2O.", "Acidul polinesaturat C20 precursor al eicosanoizilor arde exoterm la CO2 și H2O."),
        fuel("epa_acid", "C19H29COOH", "l", "eicosapentaenoic acid (EPA, C20:5)", "acidului eicosapentaenoic (EPA, C20:5)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Marine omega-3 fatty acid oxidizes completely in excess oxygen.", "Acidul gras marin omega-3 se oxidează complet în exces de oxigen."),
        fuel("dha_acid", "C21H31COOH", "l", "docosahexaenoic acid (DHA, C22:6)", "acidului docosahexaenoic (DHA, C22:6)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Long-chain omega-3 fatty acid burns completely with high calorific value.", "Acidul gras omega-3 cu catenă lungă arde complet cu putere calorică mare."),
        fuel("erucic", "C21H41COOH", "s", "erucic acid (omega-9 C22:1)", "acidului erucic (omega-9 C22:1)", true, false, false, "Melted / bomb calorimeter, excess O2", "Topit / bombă calorimetrică, exces de O2", "C22 rapeseed fatty acid melts and burns completely in excess oxygen.", "Acidul gras C22 din rapiță se topește și arde complet în exces de oxigen."),
        // Hydroxy, keto, polycarboxylic & aromatic acids
        fuel("glycolic", "HOCH2COOH", "s", "glycolic acid", "acidului glicolic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Smallest alpha-hydroxy acid oxidizes completely to CO2 and water.", "Cel mai mic alfa-hidroxiacid se oxidează complet la CO2 și apă."),
        fuel("lactic", "CH3CH(OH)COOH", "l", "lactic acid", "acidului lactic", true, false, false, "Bomb calorimeter / aerobic metabolism", "Bombă calorimetrică / metabolism aerob", "Complete oxidation mirrors aerobic cellular clearance of lactate.", "Oxidarea completă reflectă metabolizarea aerobă a lactatului."),
        fuel("pyruvic", "CH3COCOOH", "l", "pyruvic acid", "acidului piruvic", true, false, false, "Bomb calorimeter / cellular respiration", "Bombă calorimetrică / respirație celulară", "Central glycolysis alpha-keto acid oxidizes completely to CO2 and water.", "Alfa-cetoacidul central al glicolizei se oxidează complet la CO2 și apă."),
        fuel("malic", "HOOCCH(OH)CH2COOH", "s", "L-malic acid", "acidului L-malic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Apple hydroxy-diacid oxidizes cleanly in pressurized oxygen.", "Hidroxi-diacidul din mere se oxidează curat în oxigen sub presiune."),
        fuel("tartaric", "HOOC(CHOH)2COOH", "s", "L-tartaric acid", "acidului L-tartric", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Grape dihydroxy-diacid undergoes clean complete combustion.", "Dihidroxi-diacidul din struguri suferă ardere completă curată."),
        fuel("citric", "C6H8O7", "s", "citric acid", "acidului citric", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline triprotic citrus acid oxidizes completely to CO2 and water.", "Acidul triprotic cristalin din citrice se oxidează complet la CO2 și apă."),
        fuel("ascorbic", "C6H8O6", "s", "L-ascorbic acid (vitamin C)", "acidului L-ascorbic (vitaminei C)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Antioxidant lactone-enediol burns completely in oxygen bomb calorimetry.", "Antioxidantul lactonic arde complet în calorimetria cu bombă de oxigen."),
        fuel("benzoic", "C6H5COOH", "s", "benzoic acid (calorimetry standard)", "acidului benzoic (etalon calorimetric)", true, false, false, "Bomb calorimeter (primary standard), excess O2", "Bombă calorimetrică (etalon primar), exces de O2", "Primary calibration standard for bomb calorimeters (-26.43 kJ/g).", "Etalon primar de calibrare pentru bombe calorimetrice (-26,43 kJ/g)."),
        fuel("salicylic", "HOC6H4COOH", "s", "salicylic acid", "acidului salicilic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Needle-like phenolic acid oxidizes completely to CO2 and water.", "Acidul fenolic acicular se oxidează complet la CO2 și apă."),
        fuel("aspirin", "C9H8O4", "s", "acetylsalicylic acid (aspirin)", "acidului acetilsalicilic (aspirinei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Analgesic ester-acid burns completely releasing CO2 and water.", "Ester-acidul analgezic arde complet eliberând CO2 și apă."),
        fuel("terephthalic", "C6H4(COOH)2", "s", "terephthalic acid", "acidului tereftalic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "PET-polymer aromatic diacid oxidizes completely in excess oxygen.", "Diacidul aromatic pentru PET se oxidează complet în exces de oxigen."),
        fuel("trimesic", "C6H3(COOH)3", "s", "trimesic acid (benzene-1,3,5-tricarboxylic acid)", "acidului trimezic (benzen-1,3,5-tricarboxilic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Symmetrical aromatic triacid undergoes complete combustion in O2.", "Triacidul aromatic simetric suferă ardere completă în O2."),
        fuel("phenylacetic", "C6H5CH2COOH", "s", "phenylacetic acid", "acidului fenilacetic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Honey-scented aromatic carboxylic acid burns cleanly in excess O2.", "Acidul carboxilic aromatic cu miros de miere arde curat în exces de O2."),
        fuel("mandelic", "C6H5CH(OH)COOH", "s", "mandelic acid", "acidului mandelic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Aromatic alpha-hydroxy acid oxidizes completely to CO2 and water.", "Alfa-hidroxiacidul aromatic se oxidează complet la CO2 și apă."),
        fuel("p_toluic", "CH3C6H4COOH", "s", "p-toluic acid", "acidului p-toluic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Methylated benzoic acid burns completely with high heat release.", "Acidul benzoic metilat arde complet cu degajare mare de căldură."),
        fuel("naphthoic", "C10H7COOH", "s", "1-naphthoic acid", "acidului 1-naftoic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Bicyclic aromatic carboxylic acid oxidizes completely in oxygen.", "Acidul carboxilic aromatic biciclic se oxidează complet în oxigen."),
        fuel("gallic", "C6H2(OH)3COOH", "s", "gallic acid (3,4,5-trihydroxybenzoic acid)", "acidului galic (3,4,5-trihidroxibenzoic)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Tannin polyphenolic acid burns completely to CO2 and water.", "Acidul polifenolic din taninuri arde complet la CO2 și apă."),
        fuel("niacin", "C5H4NCOOH", "s", "niacin (nicotinic acid, vitamin B3)", "niacinei (acidului nicotinic, vitaminei B3)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Pyridine carboxylic acid oxidizes completely to CO2, water, and N2.", "Acidul piridincarboxilic se oxidează complet la CO2, apă și N2."),
        fuel("ibuprofen", "C13H18O2", "s", "ibuprofen", "ibuprofenului", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Arylpropionic NSAID melts and oxidizes completely in excess oxygen.", "Antiinflamatorul arilpropionic se topește și se oxidează complet în O2."),
        fuel("naproxen", "C14H14O3", "s", "naproxen", "naproxenului", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Naphthalene-derived analgesic burns completely to CO2 and water.", "Analgezicul derivat din naftalină arde complet la CO2 și apă."),
    ];
    for f in SPECIAL_ACIDS {
        add_cho_combustion(b, f);
    }

    // Sugars & carbohydrates (distinct formulas — no C6H12O6 duplicates)
    const CARBOHYDRATES: &[FuelEntry] = &[
        fuel("glycolaldehyde", "HOCH2CHO", "s", "glycolaldehyde (diose)", "glicolaldehidei (diozei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Simplest sugar-related hydroxyaldehyde oxidizes completely to CO2 and H2O.", "Cea mai simplă hidroxialdehidă de tip zahăr se oxidează complet la CO2 și H2O."),
        fuel("glyceraldehyde", "HOCH2CH(OH)CHO", "s", "D-glyceraldehyde (aldotriose)", "D-gliceraldehidei (aldotriozei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Reference chiral triose sugar burns cleanly to CO2 and water.", "Trioza chirală de referință arde curat la CO2 și apă."),
        fuel("erythrose", "C4H8O4", "s", "D-erythrose (aldotetrose)", "D-eritrozei (aldotetrozei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "C4 monosaccharide oxidizes completely releasing CO2 and water.", "Monozaharida C4 se oxidează complet eliberând CO2 și apă."),
        fuel("ribose", "C5H10O5", "s", "D-ribose (RNA aldopentose)", "D-ribozei (aldopentozei din ARN)", true, false, false, "Bomb calorimeter / metabolic, excess O2", "Bombă calorimetrică / metabolic, exces de O2", "RNA backbone pentose sugar oxidizes exothermically to CO2 and H2O.", "Pentoza din structura ARN se oxidează exoterm la CO2 și H2O."),
        fuel("deoxyribose", "C5H10O4", "s", "2-deoxy-D-ribose (DNA sugar)", "2-deoxi-D-ribozei (zaharului din ADN)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Deoxypentose DNA backbone sugar burns completely in excess oxygen.", "Deoxipentoza din structura ADN arde complet în exces de oxigen."),
        fuel("glucose", "C6H12O6", "s", "D-glucose (cellular respiration)", "D-glucozei (respirație celulară)", true, false, false, "Combustion or enzymatic at 37 C, excess O2", "Ardere sau enzimatic la 37 C, exces de O2", "Benchmark carbohydrate oxidation releasing 2803 kJ/mol of energy.", "Oxidarea etalon a carbohidraților, eliberând 2803 kJ/mol energie."),
        fuel("rhamnose", "C6H12O5", "s", "L-rhamnose (deoxyhexose)", "L-ramnozei (deoxihexozei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Plant 6-deoxyhexose burns completely with slightly higher energy than glucose.", "6-Deoxihexoza vegetală arde complet cu energie ușor mai mare decât glucoza."),
        fuel("sedoheptulose", "C7H14O7", "s", "D-sedoheptulose (ketoheptose)", "D-sedoheptulozei (cetoheptozei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Seven-carbon pentose-phosphate-pathway sugar oxidizes completely.", "Zaharul cu șapte atomi de carbon din calea pentozo-fosfaților se oxidează complet."),
        fuel("sucrose", "C12H22O11", "s", "sucrose (table sugar)", "zaharozei (zahărului de masă)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Disaccharide undergoes intense exothermic oxidation to CO2 and water.", "Dizaharida suferă oxidare exotermă intensă la CO2 și apă."),
        fuel("raffinose", "C18H32O16", "s", "raffinose (trisaccharide)", "rafinozei (trizaharidei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Bean trisaccharide oxidizes completely in pressurized oxygen.", "Trizaharida din leguminoase se oxidează complet în oxigen sub presiune."),
        fuel("stachyose", "C24H42O21", "s", "stachyose (tetrasaccharide)", "stahiozei (tetrazaharidei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Plant tetrasaccharide burns cleanly to CO2 and water.", "Tetrazaharida vegetală arde curat la CO2 și apă."),
        fuel("cellulose_unit", "C6H10O5", "s", "cellulose / starch anhydroglucose unit", "unității anhidroglucozice de celuloză / amidon", true, false, false, "Ignition in dry air/O2 (~300 C)", "Aprindere în aer uscat/O2 (~300 C)", "Wood/paper polysaccharide unit burns steadily with bright orange flame.", "Unitatea polizaharidică a lemnului/hârtiei arde constant cu flacără portocalie."),
        fuel("gluconic_acid", "C6H12O7", "s", "D-gluconic acid", "acidului D-gluconic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Aldonic acid derived from glucose oxidizes completely to CO2 and H2O.", "Acidul aldonic derivat din glucoză se oxidează complet la CO2 și H2O."),
        fuel("glucuronic_acid", "C6H10O7", "s", "D-glucuronic acid", "acidului D-glucuronic", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Uronic sugar acid burns cleanly in oxygen bomb calorimetry.", "Acidul uronic arde curat în calorimetria cu bombă de oxigen."),
        fuel("glucosamine", "C6H13NO5", "s", "D-glucosamine (amino sugar)", "D-glucozaminei (aminozaharului)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Chitin-derived amino sugar oxidizes completely to CO2, water, and N2.", "Aminozaharul derivat din chitină se oxidează complet la CO2, apă și N2."),
        fuel("glcnac", "C8H15NO6", "s", "N-acetyl-D-glucosamine", "N-acetil-D-glucozaminei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Peptidoglycan/chitin monomer burns completely yielding CO2, H2O, and N2.", "Monomerul chitinei și peptidoglicanului arde complet la CO2, H2O și N2."),
    ];
    for f in CARBOHYDRATES {
        add_cho_combustion(b, f);
    }

    // Aromatics, PAHs, terpenes & O/N/S heterocycles
    const AROMATICS_PAHS_HETEROS: &[FuelEntry] = &[
        // Monocyclic aromatics
        fuel("benzene", "C6H6", "l", "benzene", "benzenului", true, false, false, "Ignition, excess pure O2", "Aprindere, exces de O2 pur", "Intense aromatic flame; produces heavy black soot without excess oxygen.", "Flacără aromatică intensă; produce funingine neagră densă fără exces de O2."),
        fuel("toluene", "C7H8", "l", "toluene (methylbenzene)", "toluenului (metilbenzenului)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Energetic aromatic solvent burns with a bright yellow smoky flame in air.", "Solventul aromatic energic arde cu flacără galbenă fumegândă în aer."),
        fuel("p_xylene", "C8H10", "l", "p-xylene (1,4-dimethylbenzene)", "p-xilenului (1,4-dimetilbenzenului)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Dimethylbenzene burns brightly with heavy luminous yellow flame.", "Dimetilbenzenul arde puternic cu flacără galbenă luminoasă."),
        fuel("ethylbenzene", "C6H5C2H5", "l", "ethylbenzene", "etilbenzenului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Styrene precursor burns vigorously with an energetic luminous flame.", "Precursorul stirenului arde viguros cu o flacără luminoasă energică."),
        fuel("styrene", "C6H5CHCH2", "l", "styrene (vinylbenzene)", "stirenului (vinilbenzenului)", true, false, false, "Ignition, excess pure O2", "Aprindere, exces de O2 pur", "Unsaturated aromatic monomer produces a fiercely bright soot-prone flame.", "Monomerul aromatic nesaturat produce o flacără intensă predispusă la funingine."),
        fuel("phenylacetylene", "C6H5CCH", "l", "phenylacetylene", "fenilacetilenei", true, false, false, "Ignition, excess pure O2", "Aprindere, exces de O2 pur", "Very high C:H alkyne-aromatic burns intensely hot in pure oxygen.", "Aromaticul acetilenic cu raport C:H foarte mare arde extrem de fierbinte în O2 pur."),
        fuel("cumene", "C9H12", "l", "cumene (isopropylbenzene)", "cumenului (izopropilbenzenului)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Aromatic hydrocarbon burns steadily with a bright yellow flame.", "Hidrocarbura aromatică arde constant cu o flacără galbenă strălucitoare."),
        fuel("mesitylene", "C6H3(CH3)3", "l", "mesitylene (1,3,5-trimethylbenzene)", "mesitilenului (1,3,5-trimetilbenzenului)", true, false, false, "Heated above 44 C, excess O2", "Încălzit peste 44 C, exces de O2", "Symmetrical trimethylbenzene oxidizes completely in excess oxygen.", "Trimetilbenzenul simetric se oxidează complet în exces de oxigen."),
        fuel("p_cymene", "C10H14", "l", "p-cymene", "p-cimenului", true, false, false, "Heated above 47 C, excess O2", "Încălzit peste 47 C, exces de O2", "Thyme-oil aromatic monoterpene burns with a bright luminous flame.", "Monoterpena aromatică din ulei de cimbru arde cu flacără luminoasă."),
        fuel("hexamethylbenzene", "C6(CH3)6", "s", "hexamethylbenzene", "hexametilbenzenului", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Permethylated benzene crystals oxidize completely with high energy output.", "Cristalele de benzen permetilat se oxidează complet cu degajare mare de energie."),
        fuel("phenol", "C6H5OH", "s", "phenol (hydroxybenzene)", "fenolului (hidroxibenzenului)", true, false, false, "Heated above 79 C / calorimeter, excess O2", "Încălzit peste 79 C / calorimetru, exces de O2", "Crystalline aromatic alcohol burns completely in oxygen-rich conditions.", "Alcoolul aromatic cristalin arde complet în condiții bogate în oxigen."),
        fuel("hydroquinone", "C6H4(OH)2", "s", "hydroquinone (benzene-1,4-diol)", "hidrochinonei (benzen-1,4-diolului)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Benzenediol photographic reductant oxidizes completely to CO2 and water.", "Benzendiolul reducător fotografic se oxidează complet la CO2 și apă."),
        fuel("pyrogallol", "C6H3(OH)3", "s", "pyrogallol (benzene-1,2,3-triol)", "pirogalolului (benzen-1,2,3-triolului)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Trihydroxybenzene undergoes complete exothermic combustion in O2.", "Trihidroxibenzenul suferă ardere completă exotermă în O2."),
        fuel("p_cresol", "CH3C6H4OH", "s", "p-cresol (4-methylphenol)", "p-crezolului (4-metilfenolului)", true, false, false, "Heated above 86 C, excess O2", "Încălzit peste 86 C, exces de O2", "Phenolic coal-tar constituent oxidizes completely in excess oxygen.", "Componentul fenolic al gudronului de cărbune se oxidează complet în exces de O2."),
        fuel("thymol", "C10H13OH", "s", "thymol", "timolului", true, false, false, "Melted / bomb calorimeter, excess O2", "Topit / bombă calorimetrică, exces de O2", "Thyme-scented phenolic monoterpene burns cleanly in excess oxygen.", "Monoterpena fenolică cu aromă de cimbru arde curat în exces de oxigen."),
        fuel("eugenol", "C10H12O2", "l", "eugenol (clove oil)", "eugenolului (uleiului de cuișoare)", true, false, false, "Heated / bomb calorimeter, excess O2", "Încălzit / bombă calorimetrică, exces de O2", "Clove-scented allyl-guaiacol burns with a warm bright flame in O2.", "Alil-guaiacolul cu aromă de cuișoare arde cu flacără caldă strălucitoare în O2."),
        fuel("anethole", "C10H12O", "l", "trans-anethole", "trans-anetolului", true, false, false, "Heated above 90 C, excess O2", "Încălzit peste 90 C, exces de O2", "Sweet anise-flavored phenylpropene oxidizes completely to CO2 and water.", "Fenilpropena dulce cu aromă de anason se oxidează complet la CO2 și apă."),
        // PAHs, polycyclics & terpenes
        fuel("indene", "C9H8", "l", "indene", "indenului", true, false, false, "Ignition, excess pure O2", "Aprindere, exces de O2 pur", "Bicyclic unsaturated aromatic burns with a very luminous smoky flame in air.", "Aromaticul biciclic nesaturat arde cu o flacără foarte luminoasă."),
        fuel("indane", "C9H10", "l", "indane", "indanului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Bicyclic aromatic hydrocarbon combusts vigorously releasing CO2 and H2O.", "Hidrocarbura aromatică biciclică arde viguros eliberând CO2 și H2O."),
        fuel("naphthalene", "C10H8", "s", "naphthalene", "naftalinei", true, false, false, "Melted / calorimeter, excess pure O2", "Topită / calorimetru, exces de O2 pur", "Subliming two-ring PAH burns with intense smoky orange flame unless O2-rich.", "HAP biciclică sublimabilă arde cu flacără portocalie fumegândă fără exces de O2."),
        fuel("tetralin", "C10H12", "l", "tetralin (1,2,3,4-tetrahydronaphthalene)", "tetralinei (1,2,3,4-tetrahidronaftalinei)", true, false, false, "Heated above 77 C, excess O2", "Încălzită peste 77 C, exces de O2", "Partially hydrogenated naphthalene burns brightly in excess oxygen.", "Naftalina parțial hidrogenată arde strălucitor în exces de oxigen."),
        fuel("decalin", "C10H18", "l", "decalin (decahydronaphthalene)", "decalinei (decahidronaftalinei)", true, false, false, "Heated above 58 C, excess O2", "Încălzită peste 58 C, exces de O2", "High-energy bicyclic jet-fuel component burns cleanly with high density.", "Componentul biciclic de combustibil de aviație arde curat cu energie ridicată."),
        fuel("methylnaphthalene_1", "C11H10", "l", "1-methylnaphthalene", "1-metilnaftalinei", true, false, false, "Heated / calorimeter, excess O2", "Încălzită / calorimetru, exces de O2", "Zero-cetane reference aromatic burns energetically in excess oxygen.", "Hidrocarbura aromatică etalon cifră cetanică zero arde energic în exces de O2."),
        fuel("acenaphthylene", "C12H8", "s", "acenaphthylene", "acenaftilenei", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Yellow tricyclic PAH oxidizes completely in pressurized oxygen.", "HAP triciclică galbenă se oxidează complet în oxigen sub presiune."),
        fuel("biphenyl", "C12H10", "s", "biphenyl", "bifenilului", true, false, false, "Melted / calorimeter, excess pure O2", "Topit / calorimetru, exces de O2 pur", "Two-ring aromatic solid burns completely releasing intense thermal energy.", "Solidul aromatic cu două inele arde complet cu degajare intensă de căldură."),
        fuel("fluorene", "C13H10", "s", "fluorene", "fluorenului", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Fluorescent tricyclic PAH oxidizes completely to CO2 and water.", "HAP triciclică fluorescentă se oxidează complet la CO2 și apă."),
        fuel("diphenylmethane", "C13H12", "s", "diphenylmethane", "difenilmetanului", true, false, false, "Melted / calorimeter, excess O2", "Topit / calorimetru, exces de O2", "Low-melting aromatic solid burns completely in excess oxygen.", "Solidul aromatic cu punct de topire scăzut arde complet în exces de oxigen."),
        fuel("anthracene", "C14H10", "s", "anthracene", "antracenului", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Linear three-ring PAH oxidizes completely with high enthalpy release.", "HAP liniară cu trei inele se oxidează complet cu entalpie mare de ardere."),
        fuel("stilbene", "C14H12", "s", "trans-stilbene", "trans-stilbenului", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Diarylethene crystals oxidize completely to CO2 and water.", "Cristalele de diariletenă se oxidează complet la CO2 și apă."),
        fuel("bibenzyl", "C14H14", "s", "bibenzyl (1,2-diphenylethane)", "bibenzilului (1,2-difeniletanului)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline C14 diarylethane burns completely in oxygen bomb.", "Diariletanul cristalin C14 arde complet în bomba de oxigen."),
        fuel("pyrene", "C16H10", "s", "pyrene", "pirenului", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Four-ring peri-fused PAH undergoes complete high-energy oxidation.", "HAP cu patru inele condensate suferă oxidare completă de înaltă energie."),
        fuel("chrysene", "C18H12", "s", "chrysene", "crisenului", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Tetracyclic coal-tar PAH oxidizes completely in pure oxygen.", "HAP tetraciclică din gudron de huilă se oxidează complet în oxigen pur."),
        fuel("terphenyl", "C18H14", "s", "p-terphenyl", "p-terfenilului", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Three-phenyl-ring scintillator solid burns completely in pressurized O2.", "Solidul scintilator cu trei inele fenil arde complet în O2 sub presiune."),
        fuel("benzopyrene", "C20H12", "s", "benzo[a]pyrene", "benzo[a]pirenului", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Five-ring PAH oxidizes completely to CO2 and water under high O2 pressure.", "HAP cu cinci inele se oxidează complet la CO2 și apă la presiune mare de O2."),
        fuel("coronene", "C24H12", "s", "coronene", "coronenului", true, false, false, "Bomb calorimeter, excess pure O2", "Bombă calorimetrică, exces de O2 pur", "Symmetric seven-ring superbenzene PAH burns completely in pure oxygen.", "HAP simetrică cu șapte inele arde complet în oxigen pur."),
        fuel("limonene", "C10H16", "l", "D-limonene (citrus terpene)", "D-limonenului (terpenei din citrice)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Orange-peel monoterpene flashes into a bright luminous yellow flame.", "Monoterpena din coaja de portocală se aprinde cu flacără galbenă luminoasă."),
        fuel("caryophyllene", "C15H24", "l", "beta-caryophyllene (sesquiterpene)", "beta-cariofilenului (sescviterpenei)", true, false, false, "Heated / calorimeter, excess O2", "Încălzit / calorimetru, exces de O2", "Spicy clove/pepper sesquiterpene burns vigorously with high heat output.", "Sescviterpena din cuișoare/piper arde viguros cu degajare mare de căldură."),
        fuel("squalene", "C30H50", "l", "squalene (triterpene)", "scualenului (triterpenei)", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Polyunsaturated C30 triterpene undergoes strongly exothermic combustion.", "Triterpena polinesaturată C30 suferă ardere puternic exotermă."),
        fuel("beta_carotene", "C40H56", "s", "beta-carotene", "beta-carotenului", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Deep orange conjugated C40 carotenoid pigment burns completely in O2.", "Pigmentul carotenoid portocaliu C40 arde complet în O2."),
        fuel("cholesterol", "C27H46O", "s", "cholesterol", "colesterolului", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Waxy C27 sterol lipid releases large combustion enthalpy.", "Sterolul lipidic ceros C27 eliberează o entalpie mare de ardere."),
        fuel("fullerene_c60", "C60", "s", "buckminsterfullerene (C60)", "buckminsterfulerenei (C60)", false, false, false, "High temperature (~600 C), pure O2", "Temperatură înaltă (~600 C), O2 pur", "Soccer-ball carbon cage glows bright red oxidizing solely to CO2 gas.", "Cușca sferică de carbon devine incandescentă oxidându-se exclusiv la CO2."),
        // O-heterocycles
        fuel("ethylene_oxide", "C2H4O", "g", "ethylene oxide (oxirane)", "oxidului de etilenă (oxiranului)", true, false, false, "Ignition, excess O2, explosion shield", "Aprindere, exces de O2, ecran de protecție", "Strained 3-membered epoxide burns explosively with huge ring-strain heat.", "Epoxidul tensionat cu 3 atomi arde exploziv eliberând energia de tensiune."),
        fuel("propylene_oxide", "C3H6O", "l", "propylene oxide (methyloxirane)", "oxidului de propilenă (metiloxiranului)", true, false, false, "Low flash point (-37 C), excess O2", "Punct de aprindere scăzut (-37 C), exces de O2", "Volatile epoxide ignites instantaneously with a bright hot flame.", "Epoxidul volatil se aprinde instantaneu cu o flacără fierbinte strălucitoare."),
        fuel("furan", "C4H4O", "l", "furan", "furanului", true, false, false, "Low flash point (-36 C), excess O2", "Punct de aprindere scăzut (-36 C), exces de O2", "Aromatic 5-membered O-heterocycle burns rapidly with bright yellow flame.", "Heterociclul aromatic cu oxigen arde rapid cu flacără galbenă strălucitoare."),
        fuel("thf", "C4H8O", "l", "tetrahydrofuran (THF)", "tetrahidrofuranului (THF)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Cyclic ether solvent flashes cleanly into a bright warm blue-yellow flame.", "Solventul eteric ciclic se aprinde curat într-o flacără albastru-galbenă."),
        fuel("dioxane", "C4H8O2", "l", "1,4-dioxane", "1,4-dioxanului", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Cyclic diether burns smoothly with a pale luminous blue-yellow flame.", "Dieterul ciclic arde uniform cu o flacără luminoasă albastru-galbenă pal."),
        fuel("thp", "C5H10O", "l", "tetrahydropyran (oxane)", "tetrahidropiranului (oxanului)", true, false, false, "Ignition, excess O2", "Aprindere, exces de O2", "Six-membered cyclic ether burns briskly yielding CO2 and water.", "Eterul ciclic cu șase atomi arde energic formând CO2 și apă."),
        fuel("benzofuran", "C8H6O", "l", "benzofuran", "benzofuranului", true, false, false, "Heated above 56 C, excess O2", "Încălzit peste 56 C, exces de O2", "Fused aromatic O-heterocycle burns brightly with elevated C:H luminosity.", "Heterociclul aromatic condensat cu oxigen arde intens luminos."),
        fuel("coumarin", "C9H6O2", "s", "coumarin", "cumarinei", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Sweet hay-scented benzopyrone crystals burn completely to CO2 and H2O.", "Cristalele de benzopironă cu miros de fân proaspăt ard complet la CO2 și H2O."),
        fuel("dibenzofuran", "C12H8O", "s", "dibenzofuran", "dibenzofuranului", true, false, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Tricyclic aromatic ether solid oxidizes completely in pure oxygen.", "Eterul aromatic triciclic solid se oxidează complet în oxigen pur."),
        // N-heterocycles & alkaloids/nucleobases
        fuel("pyrrole", "C4H5N", "l", "pyrrole", "pirolului", true, true, false, "Ignition, excess O2", "Aprindere, exces de O2", "Aromatic 5-membered N-heterocycle burns completely to CO2, H2O, and N2.", "Heterociclul aromatic cu azot arde complet la CO2, H2O și N2."),
        fuel("pyrrolidine", "C4H9N", "l", "pyrrolidine", "pirolidinei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Volatile cyclic secondary amine burns rapidly yielding CO2, H2O, and N2.", "Amina ciclică secundară volatilă arde rapid formând CO2, H2O și N2."),
        fuel("pyridine", "C5H5N", "l", "pyridine", "piridinei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Aromatic nitrogen heterocycle burns with a bright yellow flame and N2 release.", "Heterociclul aromatic cu azot arde cu flacără galbenă și degajare de N2."),
        fuel("piperidine", "C5H11N", "l", "piperidine", "piperidinei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Saturated six-membered cyclic amine burns cleanly to CO2, water, and N2.", "Amina ciclică saturată arde curat la CO2, apă și N2."),
        fuel("pyrazine", "C4H4N2", "s", "pyrazine", "pirazinei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Aromatic 1,4-diazine solid oxidizes completely yielding CO2, H2O, and N2.", "Diazina aromatică solidă se oxidează complet dând CO2, H2O și N2."),
        fuel("imidazole", "C3H4N2", "s", "imidazole", "imidazolului", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Histidine ring heterocycle undergoes complete oxidation to CO2, H2O, and N2.", "Heterociclul imidazolic al histidinei se oxidează complet la CO2, H2O și N2."),
        fuel("indole", "C8H7N", "s", "indole", "indolului", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Bicyclic tryptophan core oxidizes completely yielding CO2, H2O, and N2.", "Nucleul biciclic al triptofanului se oxidează complet la CO2, H2O și N2."),
        fuel("quinoline", "C9H7N", "l", "quinoline", "chinolinei", true, true, false, "Heated / bomb calorimeter, excess O2", "Încălzită / bombă calorimetrică, exces de O2", "Benzopyridine liquid burns completely releasing CO2, H2O, and N2.", "Benzopiridina lichidă arde complet eliberând CO2, H2O și N2."),
        fuel("carbazole", "C12H9N", "s", "carbazole", "carbazolului", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Tricyclic nitrogen heterocycle burns completely in excess oxygen.", "Heterociclul triciclic cu azot arde complet în exces de oxigen."),
        fuel("acridine", "C13H9N", "s", "acridine", "acridinei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Aromatic tricyclic N-heterocycle oxidizes to CO2, water, and N2.", "Heterociclul aromatic triciclic se oxidează la CO2, apă și N2."),
        fuel("morpholine", "C4H9NO", "l", "morpholine", "morfolinei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Cyclic amine-ether burns cleanly forming CO2, water, and nitrogen gas.", "Amina-eter ciclică arde curat formând CO2, apă și azot gazos."),
        fuel("nmp", "C5H9NO", "l", "N-methyl-2-pyrrolidone (NMP)", "N-metil-2-pirolidonei (NMP)", true, true, false, "Heated above 91 C, excess O2", "Încălzită peste 91 C, exces de O2", "High-boiling lactam solvent oxidizes completely to CO2, H2O, and N2.", "Solventul lactamic cu punct de fierbere mare se oxidează la CO2, H2O și N2."),
        fuel("caffeine", "C8H10N4O2", "s", "caffeine", "cofeinei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Xanthine alkaloid needles oxidize completely to CO2, H2O, and N2.", "Cristalele aciculare de cofeină se oxidează complet la CO2, H2O și N2."),
        fuel("theobromine", "C7H8N4O2", "s", "theobromine", "teobrominei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Cacao xanthine alkaloid burns completely yielding CO2, H2O, and N2.", "Alcaloidul xantinic din cacao arde complet la CO2, H2O și N2."),
        fuel("nicotine", "C10H14N2", "l", "nicotine", "nicotinei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Pyridine-pyrrolidine alkaloid oxidizes completely to CO2, H2O, and N2.", "Alcaloidul piridin-pirolidinic se oxidează complet la CO2, H2O și N2."),
        fuel("adenine", "C5H5N5", "s", "adenine (DNA/RNA nucleobase)", "adeninei (bazei azotate ADN/ARN)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Purine nucleobase oxidizes completely to CO2, H2O, and substantial N2.", "Baza purinică se oxidează complet la CO2, H2O și cantitate mare de N2."),
        fuel("guanine", "C5H5N5O", "s", "guanine (DNA/RNA nucleobase)", "guaninei (bazei azotate ADN/ARN)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Oxygenated purine nucleobase burns completely to CO2, H2O, and N2.", "Baza purinică oxigenată arde complet la CO2, H2O și N2."),
        fuel("cytosine", "C4H5N3O", "s", "cytosine (DNA/RNA nucleobase)", "citozinei (bazei azotate ADN/ARN)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Pyrimidine nucleobase undergoes complete oxidation to CO2, H2O, and N2.", "Baza pirimidinică suferă oxidare completă la CO2, H2O și N2."),
        fuel("thymine", "C5H6N2O2", "s", "thymine (DNA nucleobase)", "timinei (bazei azotate ADN)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Methylated pyrimidine DNA base burns cleanly to CO2, H2O, and N2.", "Baza pirimidinică metilată din ADN arde curat la CO2, H2O și N2."),
        fuel("uracil", "C4H4N2O2", "s", "uracil (RNA nucleobase)", "uracilului (bazei azotate ARN)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "RNA pyrimidine nucleobase oxidizes completely to CO2, H2O, and N2.", "Baza pirimidinică din ARN se oxidează complet la CO2, H2O și N2."),
        fuel("uric_acid", "C5H4N4O3", "s", "uric acid", "acidului uric", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Purine catabolite solid burns completely yielding CO2, H2O, and N2.", "Catabolitul purinic solid arde complet formând CO2, H2O și N2."),
        fuel("melamine", "C3H6N6", "s", "melamine", "melaminei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Nitrogen-rich triazine solid yields large N2 volume upon complete oxidation.", "Triazina solidă bogată în azot eliberează volum mare de N2 la oxidare."),
        fuel("hexamine", "C6H12N4", "s", "hexamethylenetetramine (hexamine fuel tablet)", "hexametilentetraminei (pastilei de combustibil urotropină)", true, true, false, "Ignition in air/O2 (camp stove tablet)", "Aprindere în aer/O2 (pastilă combustibil solid)", "Burns cleanly without melting or smoke, forming a steady blue-yellow flame.", "Arde curat fără topire și fără fum, cu flacără constantă albastru-galbenă."),
        // S-heterocycles
        fuel("thiophene", "C4H4S", "l", "thiophene", "tiofenului", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Aromatic sulfur heterocycle burns brightly emitting pungent SO2 gas.", "Heterociclul aromatic cu sulf arde intens degajând gaz înțepător SO2."),
        fuel("tht", "C4H8S", "l", "tetrahydrothiophene (natural-gas odorant)", "tetrahidrotiofenului (odorizantului de gaz)", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Pungent cyclic thioether oxidizes completely to CO2, water, and SO2.", "Tioeterul ciclic înțepător se oxidează complet la CO2, apă și SO2."),
        fuel("benzothiophene", "C8H6S", "s", "benzothiophene", "benzotiofenului", true, false, true, "Bomb calorimeter, excess O2, fume hood", "Bombă calorimetrică, exces de O2, nișă", "Bicyclic sulfur aromatic burns to CO2, H2O, and choking SO2.", "Aromaticul biciclic cu sulf arde la CO2, H2O și SO2 sufocant."),
        fuel("dibenzothiophene", "C12H8S", "s", "dibenzothiophene", "dibenzotiofenului", true, false, true, "Bomb calorimeter, excess O2, fume hood", "Bombă calorimetrică, exces de O2, nișă", "Refractory petroleum sulfur heterocycle oxidizes to CO2, H2O, and SO2.", "Heterociclul cu sulf din petrol se oxidează complet la CO2, H2O și SO2."),
        fuel("thiazole", "C3H3NS", "l", "thiazole", "tiazolului", true, true, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "N,S-heterocycle burns completely producing CO2, H2O, N2, and SO2.", "Heterociclul cu N și S arde complet formând CO2, H2O, N2 și SO2."),
    ];
    for f in AROMATICS_PAHS_HETEROS {
        add_cho_combustion(b, f);
    }
}

fn gen_combustion_amino_nitrogen_sulfur_propellants(b: &mut Builder) {
    // All 20 proteinogenic amino acids (-> CO2 + H2O + N2, plus SO2 for Cys/Met)
    // Note: Isoleucine uses distinct condensed formula C2H5CH(CH3)CH(NH2)COOH so it does not collide with Leucine C6H13NO2.
    const AMINO_ACIDS: &[(&str, &str, &str, &str, bool)] = &[
        ("gly", "C2H5NO2", "glycine (Gly)", "glicinei (Gly)", false),
        ("ala", "C3H7NO2", "L-alanine (Ala)", "L-alaninei (Ala)", false),
        ("val", "C5H11NO2", "L-valine (Val)", "L-valinei (Val)", false),
        ("leu", "C6H13NO2", "L-leucine (Leu)", "L-leucinei (Leu)", false),
        ("ile", "C2H5CH(CH3)CH(NH2)COOH", "L-isoleucine (Ile)", "L-izoleucinei (Ile)", false),
        ("pro", "C5H9NO2", "L-proline (Pro)", "L-prolinei (Pro)", false),
        ("phe", "C9H11NO2", "L-phenylalanine (Phe)", "L-fenilalaninei (Phe)", false),
        ("trp", "C11H12N2O2", "L-tryptophan (Trp)", "L-triptofanului (Trp)", false),
        ("met", "C5H11NO2S", "L-methionine (Met)", "L-metioninei (Met)", true),
        ("ser", "C3H7NO3", "L-serine (Ser)", "L-serinei (Ser)", false),
        ("thr", "C4H9NO3", "L-threonine (Thr)", "L-treoninei (Thr)", false),
        ("cys", "C3H7NO2S", "L-cysteine (Cys)", "L-cisteinei (Cys)", true),
        ("tyr", "C9H11NO3", "L-tyrosine (Tyr)", "L-tirozinei (Tyr)", false),
        ("asn", "C4H8N2O3", "L-asparagine (Asn)", "L-asparaginei (Asn)", false),
        ("gln", "C5H10N2O3", "L-glutamine (Gln)", "L-glutaminei (Gln)", false),
        ("asp", "C4H7NO4", "L-aspartic acid (Asp)", "acidului L-aspartic (Asp)", false),
        ("glu", "C5H9NO4", "L-glutamic acid (Glu)", "acidului L-glutamic (Glu)", false),
        ("lys", "C6H14N2O2", "L-lysine (Lys)", "L-lizinei (Lys)", false),
        ("arg", "C6H14N4O2", "L-arginine (Arg)", "L-argininei (Arg)", false),
        ("his", "C6H9N3O2", "L-histidine (His)", "L-histidinei (His)", false),
        // Notable non-proteinogenic amino biomolecules
        ("gaba", "H2N(CH2)3COOH", "GABA (gamma-aminobutyric acid)", "GABA (acidului gama-aminobutiric)", false),
        ("beta_ala", "H2NCH2CH2COOH", "beta-alanine", "beta-alaninei", false),
        ("creatine", "C4H9N3O2", "creatine", "creatinei", false),
        ("taurine", "C2H7NO3S", "taurine", "taurinei", true),
        ("glutathione", "C10H17N3O6S", "glutathione (GSH)", "glutationului (GSH)", true),
    ];

    for &(slug, formula, en, ro_gen, has_s) in AMINO_ACIDS {
        let mut products = vec![sp("CO2", "g"), sp("H2O", "l"), sp("N2", "g")];
        let (obs_en, obs_ro) = if has_s {
            products.push(sp("SO2", "g"));
            (
                "Sulfur-containing amino acid undergoes complete bomb-calorimetric oxidation to CO2, H2O, N2, and pungent SO2.",
                "Aminoacidul cu sulf suferă oxidare completă în bombă calorimetrică la CO2, H2O, N2 și SO2 înțepător.",
            )
        } else {
            (
                "Crystalline zwitterionic amino acid undergoes complete exothermic oxidation yielding CO2, water, and N2 gas.",
                "Aminoacidul cristalin amfionic suferă oxidare completă exotermă producând CO2, apă și N2 gazos.",
            )
        };
        b.push(
            &format!("cmb_aa_{slug}"),
            format!("Complete combustion of {en}"),
            format!("Arderea completă a {ro_gen}"),
            Combustion,
            vec![sp(formula, "s"), sp("O2", "g")],
            products,
            false,
            "Bomb calorimeter, excess O2".to_owned(),
            "Bombă calorimetrică, exces de O2".to_owned(),
            None,
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
    }

    // Amines, amides, nitriles, thiols, nitroalkanes & nitroaromatics
    const NITROGEN_SULFUR_FUELS: &[FuelEntry] = &[
        // Primary, secondary, tertiary, diamines, aromatic amines, amides
        fuel("methylamine", "CH3NH2", "g", "methylamine", "metilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Flammable fishy-smelling gas burns with a pale yellow-blue flame forming N2.", "Gazul inflamabil cu miros de pește arde cu flacără galben-albastră formând N2."),
        fuel("ethylamine", "C2H5NH2", "g", "ethylamine", "etilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Volatile primary amine ignites readily yielding CO2, water, and N2.", "Amina primară volatilă se aprinde ușor dând CO2, apă și N2."),
        fuel("propylamine", "C3H7NH2", "l", "1-propylamine", "1-propilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Low-boiling liquid amine burns briskly with bright flame.", "Amina lichidă volatilă arde energic cu flacără strălucitoare."),
        fuel("butylamine", "C4H9NH2", "l", "1-butylamine", "1-butilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Flammable primary amine oxidizes cleanly to CO2, H2O, and N2.", "Amina primară inflamabilă se oxidează curat la CO2, H2O și N2."),
        fuel("pentylamine", "C5H11NH2", "l", "1-pentylamine", "1-pentilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Liquid C5 amine burns steadily with warm luminous flame.", "Amina lichidă C5 arde constant cu flacără caldă luminoasă."),
        fuel("hexylamine", "C6H13NH2", "l", "1-hexylamine", "1-hexilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "C6 primary amine undergoes complete combustion releasing CO2, H2O, and N2.", "Amina primară C6 suferă ardere completă eliberând CO2, H2O și N2."),
        fuel("octylamine", "C8H17NH2", "l", "1-octylamine", "1-octilaminei", true, true, false, "Heated above 62 C, excess O2", "Încălzită peste 62 C, exces de O2", "Long-chain C8 amine burns brightly yielding CO2, water, and N2.", "Amina cu catenă lungă C8 arde intens formând CO2, apă și N2."),
        fuel("decylamine", "C10H21NH2", "l", "1-decylamine", "1-decilaminei", true, true, false, "Heated above 85 C, excess O2", "Încălzită peste 85 C, exces de O2", "Fatty C10 primary amine oxidizes completely in excess oxygen.", "Amina grasă primară C10 se oxidează complet în exces de oxigen."),
        fuel("dimethylamine", "(CH3)2NH", "g", "dimethylamine", "dimetilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Secondary amine gas burns cleanly with bright flame to CO2, H2O, and N2.", "Amina secundară gazoasă arde curat cu flacără strălucitoare la CO2, H2O și N2."),
        fuel("trimethylamine", "(CH3)3N", "g", "trimethylamine", "trimetilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Tertiary amine gas ignites rapidly releasing CO2, water, and N2.", "Amina terțiară gazoasă se aprinde rapid eliberând CO2, apă și N2."),
        fuel("diethylamine", "(C2H5)2NH", "l", "diethylamine", "dietilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Volatile liquid secondary amine burns briskly with yellow-blue flame.", "Amina secundară lichidă volatilă arde energic cu flacără galben-albastră."),
        fuel("triethylamine", "(C2H5)3N", "l", "triethylamine", "trietilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Common organic base liquid flashes readily into bright exothermic flame.", "Baza organică lichidă se aprinde ușor într-o flacără exotermă strălucitoare."),
        fuel("dibutylamine", "(C4H9)2NH", "l", "dibutylamine", "dibutilaminei", true, true, false, "Heated above 41 C, excess O2", "Încălzită peste 41 C, exces de O2", "Secondary C8 amine combusts vigorously releasing CO2, H2O, and N2.", "Amina secundară C8 arde viguros eliberând CO2, H2O și N2."),
        fuel("tributylamine", "(C4H9)3N", "l", "tributylamine", "tributilaminei", true, true, false, "Heated above 86 C, excess O2", "Încălzită peste 86 C, exces de O2", "High-boiling tertiary amine burns with large exothermic heat release.", "Amina terțiară cu punct de fierbere ridicat arde cu degajare mare de căldură."),
        fuel("ethylenediamine", "H2NCH2CH2NH2", "l", "ethylenediamine", "etilendiaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Chelating diamine burns smoothly forming CO2, water, and nitrogen.", "Diamina chelatoare arde uniform formând CO2, apă și azot."),
        fuel("putrescine", "H2N(CH2)4NH2", "s", "putrescine (1,4-diaminobutane)", "putrescinei (1,4-diaminobutanului)", true, true, false, "Melted / calorimeter, excess O2", "Topită / calorimetru, exces de O2", "Biogenic C4 diamine oxidizes completely to CO2, H2O, and N2.", "Diamina biogenă C4 se oxidează complet la CO2, H2O și N2."),
        fuel("cadaverine", "H2N(CH2)5NH2", "l", "cadaverine (1,5-diaminopentane)", "cadaverinei (1,5-diaminopentanului)", true, true, false, "Heated / calorimeter, excess O2", "Încălzită / calorimetru, exces de O2", "Biogenic C5 diamine undergoes complete oxidation to CO2, H2O, and N2.", "Diamina biogenă C5 suferă oxidare completă la CO2, H2O și N2."),
        fuel("hmda", "H2N(CH2)6NH2", "s", "hexamethylenediamine", "hexametilendiaminei", true, true, false, "Melted above 41 C, excess O2", "Topită peste 41 C, exces de O2", "Nylon-6,6 diamine monomer burns completely yielding CO2, H2O, and N2.", "Diamina monomer al nailonului 6,6 arde complet la CO2, H2O și N2."),
        fuel("aniline", "C6H5NH2", "l", "aniline (phenylamine)", "anilinei (fenilaminei)", true, true, false, "Heated above 70 C, excess O2, fume hood", "Încălzită peste 70 C, exces de O2, nișă", "Aromatic amine burns with a bright smoky yellow flame unless O2-rich.", "Amina aromatică arde cu flacără galbenă intensă în exces de oxigen."),
        fuel("p_toluidine", "CH3C6H4NH2", "s", "p-toluidine", "p-toluidinei", true, true, false, "Melted / calorimeter, excess O2", "Topită / calorimetru, exces de O2", "Crystalline aromatic amine oxidizes completely to CO2, H2O, and N2.", "Amina aromatică cristalină se oxidează complet la CO2, H2O și N2."),
        fuel("diphenylamine", "(C6H5)2NH", "s", "diphenylamine", "difenilaminei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Propellant stabilizer solid burns completely in pressurized oxygen.", "Solidul stabilizator de propelant arde complet în oxigen sub presiune."),
        fuel("benzylamine", "C6H5CH2NH2", "l", "benzylamine", "benzilaminei", true, true, false, "Heated above 60 C, excess O2", "Încălzită peste 60 C, exces de O2", "Aromatic-aliphatic amine oxidizes completely to CO2, water, and N2.", "Amina benzilică se oxidează complet la CO2, apă și N2."),
        fuel("cyclohexylamine", "C6H11NH2", "l", "cyclohexylamine", "ciclohexilaminei", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Alicyclic primary amine burns briskly yielding CO2, H2O, and N2.", "Amina primară aliciclică arde energic formând CO2, H2O și N2."),
        fuel("ethanolamine", "HOCH2CH2NH2", "l", "ethanolamine (MEA)", "etanolaminei (MEA)", true, true, false, "Heated above 85 C, excess O2", "Încălzită peste 85 C, exces de O2", "Viscous amino alcohol oxidizes cleanly to CO2, water, and N2.", "Aminoalcoolul vâscos se oxidează curat la CO2, apă și N2."),
        fuel("triethanolamine", "(HOCH2CH2)3N", "l", "triethanolamine", "trietanolaminei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Tertiary amino triol burns completely yielding CO2, H2O, and N2.", "Aminotriolul terțiar arde complet formând CO2, H2O și N2."),
        fuel("tris_base", "C4H11NO3", "s", "Tris (tromethamine)", "Tris-ului (trometaminei)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline biochemistry buffer base oxidizes cleanly in pressurized O2.", "Baza tampon cristalină de biochimie se oxidează curat în O2 sub presiune."),
        fuel("urea", "CO(NH2)2", "s", "urea (carbamide)", "ureei (carbamidei)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline nitrogen fertilizer oxidizes cleanly to CO2, H2O, and N2.", "Îngrășământul cristalin cu azot se oxidează curat la CO2, H2O și N2."),
        fuel("thiourea", "CS(NH2)2", "s", "thiourea", "tioureei", true, true, true, "Bomb calorimeter, excess O2, fume hood", "Bombă calorimetrică, exces de O2, nișă", "Sulfur analog of urea oxidizes completely to CO2, H2O, N2, and SO2.", "Analogul cu sulf al ureei se oxidează complet la CO2, H2O, N2 și SO2."),
        fuel("formamide", "HCONH2", "l", "formamide", "formamidei", true, true, false, "Heated / calorimeter, excess O2", "Încălzită / calorimetru, exces de O2", "Simplest amide oxidizes completely yielding CO2, H2O, and N2.", "Cea mai simplă amidă se oxidează complet formând CO2, H2O și N2."),
        fuel("acetamide", "CH3CONH2", "s", "acetamide", "acetamidei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline C2 amide burns cleanly to CO2, liquid water, and N2.", "Amida cristalină C2 arde curat la CO2, apă lichidă și N2."),
        fuel("dmf", "HCON(CH3)2", "l", "N,N-dimethylformamide (DMF)", "N,N-dimetilformamidei (DMF)", true, true, false, "Heated above 58 C, excess O2, fume hood", "Încălzită peste 58 C, exces de O2, nișă", "Polar aprotic amide solvent oxidizes completely to CO2, H2O, and N2.", "Solventul amidic polar aprotic se oxidează complet la CO2, H2O și N2."),
        fuel("dmac", "CH3CON(CH3)2", "l", "N,N-dimethylacetamide (DMAc)", "N,N-dimetilacetamidei (DMAc)", true, true, false, "Heated above 63 C, excess O2, fume hood", "Încălzită peste 63 C, exces de O2, nișă", "High-boiling amide solvent burns cleanly releasing CO2, H2O, and N2.", "Solventul amidic cu punct de fierbere mare arde curat la CO2, H2O și N2."),
        fuel("acetaminophen", "C8H9NO2", "s", "acetaminophen (paracetamol)", "paracetamolului (acetaminofenului)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Analgesic amide-phenol solid burns completely to CO2, H2O, and N2.", "Solidul analgezic amidă-fenol arde complet la CO2, H2O și N2."),
        fuel("guanidine", "CH5N3", "s", "guanidine", "guanidinei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Nitrogen-rich strong organic base yields abundant N2 upon combustion.", "Baza organică tare bogată în azot eliberează N2 abundent la ardere."),
        // Nitriles
        fuel("hcn", "HCN", "g", "hydrogen cyanide", "acidului cianhidric (cianurii de hidrogen)", true, true, false, "Ignition, excess O2, specialized fume hood", "Aprindere, exces de O2, nișă specializată", "Burns with a violet-tinged hot flame forming CO2, water, and N2.", "Arde cu o flacără fierbinte cu tentă violetă formând CO2, apă și N2."),
        fuel("ch3cn", "CH3CN", "l", "acetonitrile (ethanenitrile)", "acetonitrilului (etannitrilului)", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Polar aprotic nitrile burns with a clean pale blue-yellow flame.", "Nitrilul polar aprotic arde cu o flacără curată albastru-galbenă."),
        fuel("c2h5cn", "C2H5CN", "l", "propionitrile", "propionitrilului", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Flammable C3 nitrile oxidizes completely to CO2, water, and N2.", "Nitrilul C3 inflamabil se oxidează complet la CO2, apă și N2."),
        fuel("c3h7cn", "C3H7CN", "l", "butyronitrile", "butironitrilului", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Volatile C4 nitrile burns steadily releasing CO2, H2O, and N2.", "Nitrilul volatil C4 arde constant eliberând CO2, H2O și N2."),
        fuel("isobutyronitrile", "(CH3)2CHCN", "l", "isobutyronitrile", "izobutironitrilului", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Branched C4 nitrile ignites readily forming CO2, H2O, and N2.", "Nitrilul ramificat C4 se aprinde ușor formând CO2, H2O și N2."),
        fuel("c4h9cn", "C4H9CN", "l", "valeronitrile (pentanenitrile)", "valeronitrilului (pentannitrilului)", true, true, false, "Heated above 40 C, excess O2, fume hood", "Încălzit peste 40 C, exces de O2, nișă", "Liquid C5 nitrile combusts cleanly in excess oxygen.", "Nitrilul lichid C5 arde curat în exces de oxigen."),
        fuel("c5h11cn", "C5H11CN", "l", "hexanenitrile", "hexannitrilului", true, true, false, "Heated above 43 C, excess O2, fume hood", "Încălzit peste 43 C, exces de O2, nișă", "C6 aliphatic nitrile burns steadily yielding CO2, H2O, and N2.", "Nitrilul alifatic C6 arde constant producând CO2, H2O și N2."),
        fuel("c7h15cn", "C7H15CN", "l", "octanenitrile", "octannitrilului", true, true, false, "Heated above 73 C, excess O2", "Încălzit peste 73 C, exces de O2", "C8 liquid nitrile oxidizes completely releasing CO2, H2O, and N2.", "Nitrilul lichid C8 se oxidează complet eliberând CO2, H2O și N2."),
        fuel("acrylonitrile", "C2H3CN", "l", "acrylonitrile (vinyl cyanide)", "acrilonitrilului (cianurii de vinil)", true, true, false, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Unsaturated nitrile monomer flashes readily into a bright yellow flame.", "Monomerul nitrilic nesaturat se aprinde ușor cu flacără galbenă strălucitoare."),
        fuel("benzonitrile", "C6H5CN", "l", "benzonitrile", "benzonitrilului", true, true, false, "Heated above 75 C, excess O2, fume hood", "Încălzit peste 75 C, exces de O2, nișă", "Aromatic nitrile burns with a luminous flame forming CO2, H2O, and N2.", "Nitrilul aromatic arde cu flacără luminoasă formând CO2, H2O și N2."),
        fuel("phenylacetonitrile", "C6H5CH2CN", "l", "phenylacetonitrile (benzyl cyanide)", "fenilacetonitrilului (cianurii de benzil)", true, true, false, "Heated / calorimeter, excess O2", "Încălzit / calorimetru, exces de O2", "Aromatic-aliphatic nitrile oxidizes completely to CO2, H2O, and N2.", "Nitrilul benzilic se oxidează complet la CO2, H2O și N2."),
        fuel("malononitrile", "NCCH2CN", "s", "malononitrile", "malononitrilului", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline C3 dinitrile burns completely yielding CO2, H2O, and N2.", "Dinitrilul cristalin C3 arde complet producând CO2, H2O și N2."),
        fuel("adiponitrile", "NC(CH2)4CN", "l", "adiponitrile", "adiponitrilului", true, true, false, "Heated / calorimeter, excess O2", "Încălzit / calorimetru, exces de O2", "Nylon-6,6 dinitrile intermediate burns completely in excess oxygen.", "Dinitrilul intermediar al nailonului 6,6 arde complet în exces de oxigen."),
        // Thiols & organosulfur
        fuel("ch3sh", "CH3SH", "g", "methanethiol (methyl mercaptan)", "metantiolului (metilmercaptanului)", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Foul natural-gas odorant burns with pale blue flame emitting choking SO2.", "Odorizantul de gaz arde cu flacără albastru pal degajând SO2 sufocant."),
        fuel("c2h5sh", "C2H5SH", "l", "ethanethiol (ethyl mercaptan)", "etantiolului (etilmercaptanului)", true, false, true, "Low flash point (-48 C), excess O2, fume hood", "Punct de aprindere scăzut (-48 C), exces de O2, nișă", "Extremely pungent LPG odorant flashes readily yielding CO2, H2O, and SO2.", "Odorizantul GPL extrem de înțepător se aprinde ușor dând CO2, H2O și SO2."),
        fuel("c3h7sh", "C3H7SH", "l", "1-propanethiol", "1-propantiolului", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Volatile C3 thiol burns briskly producing pungent sulfur dioxide fumes.", "Tiolul volatil C3 arde energic producând vapori înțepători de SO2."),
        fuel("c4h9sh", "C4H9SH", "l", "1-butanethiol", "1-butantiolului", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Skunk-odor C4 thiol oxidizes completely to CO2, water, and SO2.", "Tiolul C4 se oxidează complet la CO2, apă și SO2."),
        fuel("tert_butanethiol", "(CH3)3CSH", "l", "tert-butanethiol (TBM)", "tert-butantiolului (TBM)", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Primary natural-gas odorant burns cleanly to CO2, H2O, and SO2.", "Odorizantul principal al gazului natural arde complet la CO2, H2O și SO2."),
        fuel("c5h11sh", "C5H11SH", "l", "1-pentanethiol", "1-pentantiolului", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Liquid C5 thiol burns with bright yellow-blue flame and SO2 odor.", "Tiolul lichid C5 arde cu flacără galben-albastră și miros de SO2."),
        fuel("c6h13sh", "C6H13SH", "l", "1-hexanethiol", "1-hexantiolului", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "C6 alkanethiol oxidizes completely yielding CO2, water, and SO2.", "Alcantiolul C6 se oxidează complet formând CO2, apă și SO2."),
        fuel("c8h17sh", "C8H17SH", "l", "1-octanethiol", "1-octantiolului", true, false, true, "Heated above 68 C, excess O2, fume hood", "Încălzit peste 68 C, exces de O2, nișă", "Long-chain C8 thiol burns steadily producing CO2, H2O, and SO2.", "Tiolul cu catenă lungă C8 arde constant formând CO2, H2O și SO2."),
        fuel("thiophenol", "C6H5SH", "l", "thiophenol (benzenethiol)", "tiofenolului (benzentiolului)", true, false, true, "Heated above 50 C, excess O2, fume hood", "Încălzit peste 50 C, exces de O2, nișă", "Aromatic thiol burns with bright smoky flame and sharp SO2 gas.", "Tiolul aromatic arde cu flacără luminoasă și gaz înțepător SO2."),
        fuel("dms", "(CH3)2S", "l", "dimethyl sulfide (DMS)", "dimetilsulfurii (DMS)", true, false, true, "Low flash point (-37 C), excess O2, fume hood", "Punct de aprindere scăzut (-37 C), exces de O2, nișă", "Volatile marine thioether burns rapidly with blue flame and SO2.", "Tioeterul marin volatil arde rapid cu flacără albastră și SO2."),
        fuel("des", "(C2H5)2S", "l", "diethyl sulfide", "dietilsulfurii", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Flammable C4 thioether oxidizes completely to CO2, H2O, and SO2.", "Tioeterul inflamabil C4 se oxidează complet la CO2, H2O și SO2."),
        fuel("dmds", "CH3SSCH3", "l", "dimethyl disulfide (DMDS)", "dimetildisulfurii (DMDS)", true, false, true, "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă", "Garlic-odor disulfide liquid burns with blue flame emitting dense SO2.", "Disulfura lichidă cu miros de usturoi arde cu flacără albastră și SO2."),
        fuel("dmso", "(CH3)2SO", "l", "dimethyl sulfoxide (DMSO)", "dimetilsulfoxidului (DMSO)", true, false, true, "Heated above 89 C, excess O2, fume hood", "Încălzit peste 89 C, exces de O2, nișă", "Polar aprotic sulfoxide burns with pale blue flame releasing SO2.", "Sulfoxidul polar aprotic arde cu flacără albastru pal eliberând SO2."),
        fuel("dmso2", "(CH3)2SO2", "s", "dimethyl sulfone (MSM)", "dimetilsulfonei (MSM)", true, false, true, "Bomb calorimeter, excess O2, fume hood", "Bombă calorimetrică, exces de O2, nișă", "Crystalline sulfone oxidizes completely to CO2, liquid water, and SO2.", "Sulfona cristalină se oxidează complet la CO2, apă lichidă și SO2."),
        fuel("msoh", "CH3SO3H", "l", "methanesulfonic acid", "acidului metansulfonic", true, false, true, "Bomb calorimeter, excess O2, fume hood", "Bombă calorimetrică, exces de O2, nișă", "Strong organic sulfonic acid oxidizes completely yielding CO2, H2O, and SO2.", "Acidul sulfonic organic tare se oxidează complet la CO2, H2O și SO2."),
        // Nitroalkanes & nitroaromatics
        fuel("nitromethane", "CH3NO2", "l", "nitromethane (top-fuel monopropellant)", "nitrometanului (combustibilului de curse)", true, true, false, "Ignition, air/O2 (low O2 demand)", "Aprindere, aer/O2 (necesar redus de O2)", "Oxygen-bearing nitroalkane burns fiercely with pale yellow racing flame.", "Nitroalcanul cu oxigen intern arde intens cu flacără galben pal."),
        fuel("nitroethane", "CH3CH2NO2", "l", "nitroethane", "nitroetanului", true, true, false, "Ignition, excess O2", "Aprindere, exces de O2", "Energetic C2 nitroalkane burns briskly forming CO2, H2O, and N2.", "Nitroalcanul C2 energic arde viguros formând CO2, H2O și N2."),
        fuel("nitropropane_1", "CH3(CH2)2NO2", "l", "1-nitropropane", "1-nitropropanului", true, true, false, "Ignition, excess O2", "Aprindere, exces de O2", "C3 nitroalkane solvent oxidizes exothermically to CO2, H2O, and N2.", "Solventul nitroalcan C3 se oxidează exoterm la CO2, H2O și N2."),
        fuel("nitropropane_2", "(CH3)2CHNO2", "l", "2-nitropropane", "2-nitropropanului", true, true, false, "Ignition, excess O2", "Aprindere, exces de O2", "Secondary C3 nitroalkane burns vigorously yielding CO2, water, and N2.", "Nitroalcanul secundar C3 arde viguros formând CO2, apă și N2."),
        fuel("nitrobutane_1", "CH3(CH2)3NO2", "l", "1-nitrobutane", "1-nitrobutanului", true, true, false, "Heated above 47 C, excess O2", "Încălzit peste 47 C, exces de O2", "C4 nitroalkane burns steadily with strong exothermic release.", "Nitroalcanul C4 arde constant cu degajare exotermă puternică."),
        fuel("nitrobenzene", "C6H5NO2", "l", "nitrobenzene", "nitrobenzenului", true, true, false, "Heated above 88 C / calorimeter, excess O2", "Încălzit peste 88 C / calorimetru, exces de O2", "Dense almond-scented nitroaromatic oxidizes completely in excess O2.", "Nitroaromaticul dens cu miros de migdale se oxidează complet în exces de O2."),
        fuel("dinitrobenzene", "C6H4(NO2)2", "s", "1,3-dinitrobenzene", "1,3-dinitrobenzenului", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Energetic yellow nitroaromatic solid burns rapidly yielding CO2, H2O, and N2.", "Solidul nitroaromatic galben arde rapid formând CO2, H2O și N2."),
        fuel("nitrotoluene", "CH3C6H4NO2", "s", "4-nitrotoluene", "4-nitrotoluenului", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Crystalline mononitrotoluene burns completely to CO2, H2O, and N2.", "Mononitrotoluenul cristalin arde complet la CO2, H2O și N2."),
        fuel("tnt", "C7H5N3O6", "s", "2,4,6-trinitrotoluene (TNT)", "2,4,6-trinitrotoluenului (TNT)", true, true, false, "Bomb calorimeter / afterburning, excess O2", "Bombă calorimetrică / post-ardere, exces de O2", "Oxygen-deficient energetic nitroaromatic releases massive heat on complete oxidation.", "Nitroaromaticul energetic deficitar în oxigen eliberează căldură uriașă la oxidare completă."),
        fuel("picric_acid", "C6H2(NO2)3OH", "s", "picric acid (2,4,6-trinitrophenol)", "acidului picric (2,4,6-trinitrofenolului)", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Bright yellow energetic trinitrophenol oxidizes completely to CO2, H2O, and N2.", "Trinitrofenolul galben intens se oxidează complet la CO2, H2O și N2."),
        fuel("nitronaphthalene", "C10H7NO2", "s", "1-nitronaphthalene", "1-nitronaftalinei", true, true, false, "Bomb calorimeter, excess O2", "Bombă calorimetrică, exces de O2", "Pale yellow bicyclic nitroaromatic burns completely in pressurized O2.", "Nitroaromaticul biciclic galben pal arde complet în O2 sub presiune."),
    ];
    for f in NITROGEN_SULFUR_FUELS {
        add_cho_combustion(b, f);
    }

    // Organic & aerospace propellants + hypergolic/oxidizer reactions
    b.push(
        "cmb_prop_mmh_o2",
        "Complete combustion of monomethylhydrazine (MMH)",
        "Arderea completă a monometilhidrazinei (MMH)",
        Combustion,
        vec![sp("CH3NHNH2", "l"), sp("O2", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Ignition, excess O2 (rocket propellant)",
        "Aprindere, exces de O2 (combustibil de rachetă)",
        None,
        "Hypergolic-grade hydrazine derivative burns fiercely with bright white-orange exhaust.".to_owned(),
        "Derivatul de hidrazină de rachetă arde violent cu jet luminos alb-portocaliu.".to_owned(),
    );
    b.push(
        "cmb_prop_mmh_n2o4",
        "Hypergolic combustion of MMH + dinitrogen tetroxide (Space Shuttle OMS)",
        "Arderea hipergolică a MMH cu tetraoxid de diazot (Space Shuttle OMS)",
        Combustion,
        vec![sp("CH3NHNH2", "l"), sp("N2O4", "l")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Spontaneous hypergolic contact, no igniter required",
        "Contact hipergolic spontan, fără aprinzător",
        None,
        "Ignites spontaneously within milliseconds on contact, generating high-thrust hot gases.".to_owned(),
        "Se aprinde spontan în milisecunde la contact, generând gaze fierbinți de propulsie.".to_owned(),
    );
    b.push(
        "cmb_prop_udmh_o2",
        "Complete combustion of UDMH (unsymmetrical dimethylhydrazine)",
        "Arderea completă a UDMH (dimetilhidrazinei asimetrice)",
        Combustion,
        vec![sp("(CH3)2NNH2", "l"), sp("O2", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Ignition, excess O2 (rocket fuel)",
        "Aprindere, exces de O2 (combustibil de rachetă)",
        None,
        "Storable liquid rocket fuel burns explosively releasing hot CO2, steam, and N2.".to_owned(),
        "Combustibilul lichid stocabil de rachetă arde exploziv eliberând CO2, abur și N2.".to_owned(),
    );
    b.push(
        "cmb_prop_udmh_n2o4",
        "Hypergolic combustion of UDMH + dinitrogen tetroxide",
        "Arderea hipergolică a UDMH cu tetraoxid de diazot",
        Combustion,
        vec![sp("(CH3)2NNH2", "l"), sp("N2O4", "l")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Spontaneous hypergolic contact (orbital launch vehicles)",
        "Contact hipergolic spontan (vehicule de lansare orbitală)",
        None,
        "Instantaneous hypergolic ignition powering heavy-lift rocket engines.".to_owned(),
        "Aprindere hipergolică instantanee utilizată în motoare de rachetă de mare putere.".to_owned(),
    );
    b.push(
        "cmb_prop_n2h4_n2o4",
        "Hypergolic combustion of hydrazine + dinitrogen tetroxide",
        "Arderea hipergolică a hidrazinei cu tetraoxid de diazot",
        Combustion,
        vec![sp("N2H4", "l"), sp("N2O4", "l")],
        vec![sp("N2", "g"), sp("H2O", "g")],
        false,
        "Spontaneous hypergolic contact, space thruster",
        "Contact hipergolic spontan, propulsor spațial",
        None,
        "Clean carbon-free hypergolic ignition yielding superheated steam and nitrogen.".to_owned(),
        "Aprindere hipergolică curată, fără carbon, producând abur supraîncălzit și azot.".to_owned(),
    );
    b.push(
        "cmb_prop_n2h4_h2o2",
        "Bipropellant combustion of hydrazine + hydrogen peroxide",
        "Arderea bipropelant a hidrazinei cu peroxid de hidrogen",
        Combustion,
        vec![sp("N2H4", "l"), sp("H2O2", "l")],
        vec![sp("N2", "g"), sp("H2O", "g")],
        false,
        "Catalytic/hypergolic mixing (high-test peroxide)",
        "Amestecare catalitică/hipergolică (peroxid concentrat)",
        None,
        "Vigorous exothermic bipropellant reaction producing pure N2 and superheated steam.".to_owned(),
        "Reacție bipropelant viguroasă și exotermă, producând N2 pur și abur supraîncălzit.".to_owned(),
    );
    b.push(
        "cmb_prop_rdx_o2",
        "Complete combustion of RDX (cyclotrimethylenetrinitramine)",
        "Arderea completă a RDX (ciclotrimetilentrinitraminei)",
        Combustion,
        vec![sp("C3H6N6O6", "s"), sp("O2", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Bomb calorimeter, excess O2",
        "Bombă calorimetrică, exces de O2",
        None,
        "Nitramine energetic crystal releases immense heat and gas volume on oxidation.".to_owned(),
        "Cristalul energetic nitraminic eliberează căldură uriașă și volum mare de gaze.".to_owned(),
    );
    b.push(
        "cmb_prop_hmx_o2",
        "Complete combustion of HMX (octogen)",
        "Arderea completă a HMX (octogenului)",
        Combustion,
        vec![sp("C4H8N8O8", "s"), sp("O2", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Bomb calorimeter, excess O2",
        "Bombă calorimetrică, exces de O2",
        None,
        "Eight-membered nitramine ring oxidizes completely to CO2, steam, and N2.".to_owned(),
        "Inelul nitraminic cu opt atomi se oxidează complet la CO2, abur și N2.".to_owned(),
    );
    b.push(
        "cmb_prop_petn_o2",
        "Complete combustion of PETN (pentaerythritol tetranitrate)",
        "Arderea completă a PETN (tetranitratului de pentaeritritol)",
        Combustion,
        vec![sp("C5H8N4O12", "s"), sp("O2", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Bomb calorimeter, minimal external O2",
        "Bombă calorimetrică, aport minim de O2 extern",
        None,
        "Nearly oxygen-balanced nitrate ester requires only 1 mol O2 per mol PETN.".to_owned(),
        "Esterul nitric aproape echilibrat în oxigen necesită doar 1 mol O2 per mol PETN.".to_owned(),
    );
    b.push(
        "cmb_prop_nitroglycerin",
        "Exothermic self-oxidizing detonation of nitroglycerin",
        "Detonarea autooxidantă exotermă a nitroglicerinei",
        Combustion,
        vec![sp("C3H5(NO3)3", "l")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g"), sp("O2", "g")],
        false,
        "Shock or thermal initiation (oxygen-positive nitrate ester)",
        "Inițiere prin șoc sau termică (ester nitric cu exces de oxigen)",
        None,
        "Oxygen-positive liquid converts instantaneously into 29 mol hot gases per 4 mol liquid.".to_owned(),
        "Lichidul cu exces intern de oxigen se transformă instantaneu în 29 moli gaze fierbinți per 4 moli.".to_owned(),
    );
    b.push(
        "cmb_prop_ch4_n2o",
        "Combustion of methane with nitrous oxide",
        "Arderea metanului cu protoxid de azot",
        Combustion,
        vec![sp("CH4", "g"), sp("N2O", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Ignition, N2O oxidizer",
        "Aprindere, oxidant N2O",
        None,
        "Hot luminous flame enhanced by endothermic decomposition enthalpy of N2O.".to_owned(),
        "Flacără fierbinte luminoasă amplificată de entalpia de descompunere a N2O.".to_owned(),
    );
    b.push(
        "cmb_prop_c2h2_n2o",
        "Acetylene–nitrous oxide flame (AAS spectroscopy)",
        "Flacăra acetilenă–protoxid de azot (spectroscopie AAS)",
        Combustion,
        vec![sp("C2H2", "g"), sp("N2O", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Slot burner (~2900 C), atomic absorption spectroscopy",
        "Arzător cu fantă (~2900 C), spectroscopie de absorbție atomică",
        None,
        "Intensely hot rose-red inner-cone flame capable of atomizing refractory oxides.".to_owned(),
        "Flacără extrem de fierbinte cu con interior roșu-roz, capabilă să atomizeze oxizi refractari.".to_owned(),
    );
    b.push(
        "cmb_prop_c3h8_n2o",
        "Combustion of propane with nitrous oxide",
        "Arderea propanului cu protoxid de azot",
        Combustion,
        vec![sp("C3H8", "g"), sp("N2O", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Ignition, hybrid/bipropellant burner",
        "Aprindere, arzător hibrid/bipropelant",
        None,
        "Vigorous high-temperature combustion releasing CO2, steam, and nitrogen.".to_owned(),
        "Ardere viguroasă la temperatură înaltă eliberând CO2, abur și azot.".to_owned(),
    );
    b.push(
        "cmb_prop_c2h5oh_n2o",
        "Combustion of ethanol with nitrous oxide",
        "Arderea etanolului cu protoxid de azot",
        Combustion,
        vec![sp("C2H5OH", "l"), sp("N2O", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Ignition, amateur/experimental rocket thruster",
        "Aprindere, motor experimental de rachetă",
        None,
        "Clean high-energy combustion forming bright blue-white exhaust plume.".to_owned(),
        "Ardere curată de înaltă energie formând un jet luminos albastru-alb.".to_owned(),
    );
    b.push(
        "cmb_prop_c12h26_n2o",
        "Combustion of kerosene surrogate (dodecane) with N2O",
        "Arderea modelului de kerosen (dodecan) cu N2O",
        Combustion,
        vec![sp("C12H26", "l"), sp("N2O", "g")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "High-pressure combustion chamber",
        "Cameră de ardere de înaltă presiune",
        None,
        "High-energy bipropellant combustion producing roaring incandescent exhaust.".to_owned(),
        "Ardere bipropelant de mare energie cu jet incandescent zgomotos.".to_owned(),
    );
    b.push(
        "cmb_prop_aniline_hno3",
        "Hypergolic ignition of aniline + fuming nitric acid (RFNA)",
        "Aprinderea hipergolică a anilinei cu acid azotic fumans",
        Combustion,
        vec![sp("C6H5NH2", "l"), sp("HNO3", "l")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Spontaneous hypergolic contact (early liquid rockets)",
        "Contact hipergolic spontan (rachete lichide istorice)",
        None,
        "Violent spontaneous ignition releasing billowing hot gases and bright orange flame.".to_owned(),
        "Aprindere spontană violentă cu degajare de gaze fierbinți și flacără portocalie intensă.".to_owned(),
    );
    b.push(
        "cmb_prop_furfuryl_hno3",
        "Hypergolic ignition of furfuryl alcohol + nitric acid",
        "Aprinderea hipergolică a alcoolului furfurilic cu acid azotic",
        Combustion,
        vec![sp("C4H3OCH2OH", "l"), sp("HNO3", "l")],
        vec![sp("CO2", "g"), sp("H2O", "g"), sp("N2", "g")],
        false,
        "Spontaneous hypergolic contact",
        "Contact hipergolic spontan",
        None,
        "Classic laboratory hypergolic pair bursting instantly into bright flame.".to_owned(),
        "Pereche hipergolică clasică ce izbucnește instantaneu într-o flacără puternică.".to_owned(),
    );

    // Inorganic fuels & covalent hydrides (H2, CO, NH3, N2H4, H2S, CS2, PH3, SiH4, B2H6, C2N2, COS, AsH3, GeH4, etc.)
    const INORGANIC_FUELS: &[(&str, &str, &str, &[(&str, &str)], &str, &str, &str, &str, &str, &str)] = &[
        (
            "h2", "H2", "g", &[("H2O", "l")],
            "Hydrogen combustion (oxyhydrogen)", "Arderea hidrogenului (gaz detonant)",
            "Ignition or Pt catalyst", "Aprindere sau catalizator Pt",
            "Nearly invisible hot flame with characteristic sharp pop in detonating mix.",
            "Flacără fierbinte aproape invizibilă, cu pocnet caracteristic în amestec detonant.",
        ),
        (
            "co", "CO", "g", &[("CO2", "g")],
            "Carbon monoxide combustion", "Arderea monoxidului de carbon",
            "Ignition (~610 C), excess O2", "Aprindere (~610 C), exces de O2",
            "Burns with a distinctive serene sky-blue soot-free flame.",
            "Arde cu o flacără distinctă albastru-cer curată, fără funingine.",
        ),
        (
            "nh3_n2", "NH3", "g", &[("N2", "g"), ("H2O", "g")],
            "Ammonia combustion in pure oxygen", "Arderea amoniacului în oxigen pur",
            "Pure O2 stream, ignition", "Flux de O2 pur, aprindere",
            "Steady pale greenish-yellow flame yielding harmless nitrogen and steam.",
            "Flacără constantă verde-gălbui pal formând azot inofensiv și vapori de apă.",
        ),
        (
            "nh3_no", "NH3", "g", &[("NO", "g"), ("H2O", "g")],
            "Catalytic ammonia oxidation (Ostwald step 1)", "Oxidarea catalitică a amoniacului (Ostwald, etapa 1)",
            "850 C, Pt-Rh gauze catalyst", "850 C, catalizator sită Pt-Rh",
            "Catalyst gauze glows bright orange-red from strongly exothermic NO formation.",
            "Sita catalitică devine incandescentă roșu-portocaliu datorită formării exoterme de NO.",
        ),
        (
            "n2h4_o2", "N2H4", "l", &[("N2", "g"), ("H2O", "g")],
            "Hydrazine combustion in oxygen", "Arderea hidrazinei în oxigen",
            "Ignition, rocket propellant", "Aprindere, combustibil de rachetă",
            "Fierce high-energy clean combustion yielding solely nitrogen and steam.",
            "Ardere energică și curată ce produce exclusiv azot și vapori de apă.",
        ),
        (
            "nh2oh_o2", "NH2OH", "s", &[("N2", "g"), ("H2O", "l")],
            "Hydroxylamine combustion", "Arderea hidroxilaminei",
            "Ignition, excess O2", "Aprindere, exces de O2",
            "Energetic oxidation yielding nitrogen gas and water.",
            "Oxidare energică ce produce azot gazos și apă.",
        ),
        (
            "h2s_so2", "H2S", "g", &[("SO2", "g"), ("H2O", "g")],
            "Complete combustion of hydrogen sulfide", "Arderea completă a hidrogenului sulfurat",
            "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă",
            "Pale blue flame producing sharp choking sulfur dioxide gas.",
            "Flacără albastru pal ce produce dioxid de sulf înțepător și sufocant.",
        ),
        (
            "h2s_claus", "H2S", "g", &[("S", "s"), ("H2O", "g")],
            "Incomplete combustion of H2S (Claus sulfur recovery)", "Arderea incompletă a H2S (recuperarea sulfului Claus)",
            "Limited O2, 200-350 C, Al2O3 catalyst", "O2 limitat, 200-350 C, catalizator Al2O3",
            "Pale blue flame deposits bright yellow elemental sulfur on cool walls.",
            "Flacăra albastru pal depune sulf elementar galben intens pe pereții reci.",
        ),
        (
            "cs2", "CS2", "l", &[("CO2", "g"), ("SO2", "g")],
            "Carbon disulfide combustion", "Arderea sulfurii de carbon",
            "Low autoignition (~90 C), fume hood", "Autoaprindere joasă (~90 C), nișă",
            "Bright luminescent blue flame emitting dense pungent SO2 fumes.",
            "Flacără albastră luminescentă strălucitoare ce degajă SO2 dens și înțepător.",
        ),
        (
            "cos", "COS", "g", &[("CO2", "g"), ("SO2", "g")],
            "Carbonyl sulfide combustion", "Arderea sulfurii de carbonil",
            "Ignition, excess O2, fume hood", "Aprindere, exces de O2, nișă",
            "Flammable volcanic/industrial gas burns with pale blue flame yielding CO2 and SO2.",
            "Gazul inflamabil arde cu flacără albastru pal producând CO2 și SO2.",
        ),
        (
            "ph3", "PH3", "g", &[("P4O10", "s"), ("H2O", "g")],
            "Phosphine combustion", "Arderea fosfinei",
            "Spontaneous/ignition in air/O2, fume hood", "Autoaprindere/aprindere în aer/O2, nișă",
            "Ignites vividly with bright white flash and billowing white P4O10 smoke rings.",
            "Se aprinde cu fulger alb strălucitor și nori denși de fum alb de P4O10.",
        ),
        (
            "sih4", "SiH4", "g", &[("SiO2", "s"), ("H2O", "g")],
            "Silane pyrophoric combustion", "Arderea piroforică a silanului",
            "Spontaneous on contact with air/O2", "Spontană la contactul cu aerul/O2",
            "Pyrophoric gas bursts spontaneously into bright flame leaving fine white silica dust.",
            "Gazul piroforic izbucnește spontan în flacără lăsând pulbere fină albă de silice.",
        ),
        (
            "si2h6", "Si2H6", "g", &[("SiO2", "s"), ("H2O", "g")],
            "Disilane pyrophoric combustion", "Arderea piroforică a disilanului",
            "Spontaneous on contact with air/O2", "Spontană la contactul cu aerul/O2",
            "Even more pyrophoric than silane; flashes violently into white SiO2 smoke.",
            "Mai piroforic decât silanul; se aprinde violent cu fum alb dens de SiO2.",
        ),
        (
            "b2h6", "B2H6", "g", &[("B2O3", "s"), ("H2O", "g")],
            "Diborane combustion", "Arderea diboranului",
            "Pyrophoric in moist air / ignition", "Piroforic în aer umed / aprindere",
            "Intensely exothermic emerald-green flame releasing white boric oxide fume.",
            "Flacără verde-smarald puternic exotermă ce degajă fum alb de oxid boric.",
        ),
        (
            "b5h9", "B5H9", "l", &[("B2O3", "s"), ("H2O", "g")],
            "Pentaborane(9) combustion (borane jet fuel)", "Arderea pentaboranului(9)",
            "Pyrophoric in air, extreme heat release", "Piroforic în aer, degajare termică extremă",
            "Blinding green flame with massive gravimetric energy density and B2O3 smoke.",
            "Flacără verde orbitoare cu densitate energetică uriașă și fum alb de B2O3.",
        ),
        (
            "b10h14", "B10H14", "s", &[("B2O3", "s"), ("H2O", "g")],
            "Decaborane(14) combustion", "Arderea decaboranului(14)",
            "Heated above 100 C in O2", "Încălzit peste 100 C în O2",
            "Subliming borane cage burns with vivid green flame depositing glassy B2O3.",
            "Boranul sublimabil arde cu flacără verde intensă depunând B2O3 sticlos.",
        ),
        (
            "c2n2", "C2N2", "g", &[("CO2", "g"), ("N2", "g")],
            "Cyanogen combustion (hottest chemical flame)", "Arderea cianogenului (cea mai fierbinte flacără chimică)",
            "Ignition in pure O2 (~4525 C)", "Aprindere în O2 pur (~4525 C)",
            "Dazzling violet-bordered incandescent flame reaching over 4500 C.",
            "Flacără incandescentă orbitoare cu margini violete atingând peste 4500 C.",
        ),
        (
            "ash3", "AsH3", "g", &[("As2O3", "s"), ("H2O", "g")],
            "Arsine combustion (Marsh test flame)", "Arderea arsinei (flacăra testului Marsh)",
            "Ignition in air/O2, strict fume hood", "Aprindere în aer/O2, nișă strictă",
            "Livid pale blue-white flame emitting dense white As2O3 smoke.",
            "Flacără lividă albastru-albă ce degajă fum alb dens de As2O3.",
        ),
        (
            "geh4", "GeH4", "g", &[("GeO2", "s"), ("H2O", "g")],
            "Germane combustion", "Arderea germanului (hidrurii de germaniu)",
            "Pyrophoric/ignition in O2, fume hood", "Piroforic/aprindere în O2, nișă",
            "Flammable semiconductor hydride burns cleanly yielding white GeO2 dust.",
            "Hidrura de germaniu arde curat producând pulbere albă de GeO2.",
        ),
        (
            "sbh3", "SbH3", "g", &[("Sb2O3", "s"), ("H2O", "g")],
            "Stibine combustion", "Arderea stibinei (hidrurii de stibiu)",
            "Ignition in O2, strict fume hood", "Aprindere în O2, nișă strictă",
            "Unstable hydride burns with pale green-blue flame giving white Sb2O3 smoke.",
            "Hidrura instabilă arde cu flacără verde-albăstruie dând fum alb de Sb2O3.",
        ),
        (
            "h2se", "H2Se", "g", &[("SeO2", "s"), ("H2O", "g")],
            "Hydrogen selenide combustion", "Arderea hidrogenului seleniat",
            "Ignition, excess O2, strict fume hood", "Aprindere, exces de O2, nișă strictă",
            "Burns with a bright blue flame depositing white acicular SeO2 crystals.",
            "Arde cu flacără albastră strălucitoare depunând cristale albe de SeO2.",
        ),
        (
            "h2te", "H2Te", "g", &[("TeO2", "s"), ("H2O", "g")],
            "Hydrogen telluride combustion", "Arderea hidrogenului telurat",
            "Ignition, excess O2, strict fume hood", "Aprindere, exces de O2, nișă strictă",
            "Unstable pungent gas burns with pale blue flame yielding white TeO2.",
            "Gazul instabil și înțepător arde cu flacără albastră formând TeO2 alb.",
        ),
        (
            "c_co2", "C", "s", &[("CO2", "g")],
            "Complete combustion of carbon (graphite/charcoal)", "Arderea completă a carbonului (grafit/cărbune)",
            "Red heat (>700 C), excess O2", "Incandescență (>700 C), exces de O2",
            "Glows bright orange-white without flame, oxidizing completely to CO2.",
            "Devine incandescent portocaliu-alb fără flacără, oxidându-se complet la CO2.",
        ),
        (
            "c_co", "C", "s", &[("CO", "g")],
            "Incomplete combustion of carbon (producer gas)", "Arderea incompletă a carbonului (gaz de generator)",
            "High temperature (>900 C), limited O2", "Temperatură înaltă (>900 C), O2 limitat",
            "Glowing coke bed with restricted oxygen produces flammable CO gas.",
            "Patul incandescent de cocs cu oxigen limitat produce gaz inflamabil CO.",
        ),
        (
            "c3o2", "C3O2", "g", &[("CO2", "g")],
            "Carbon suboxide combustion", "Arderea suboxidului de carbon",
            "Ignition in O2, fume hood", "Aprindere în O2, nișă",
            "Pungent linear oxide burns with a bright blue smoky flame yielding CO2.",
            "Oxidul liniar înțepător arde cu flacără albastră luminoasă formând CO2.",
        ),
        (
            "p4_o2", "P4", "s", &[("P4O10", "s")],
            "White phosphorus combustion", "Arderea fosforului alb",
            "Spontaneous in air above 30 C", "Spontană în aer peste 30 C",
            "Dazzling yellow-white flame generating thick billowing white P4O10 clouds.",
            "Flacără galben-albă orbitoare generând nori denși de fum alb de P4O10.",
        ),
        (
            "s8_o2", "S8", "s", &[("SO2", "g")],
            "Octasulfur combustion", "Arderea octasulfului (sulfului elementar)",
            "Ignition (~250 C) in air/O2, fume hood", "Aprindere (~250 C) în aer/O2, nișă",
            "Melts to amber liquid burning with ethereal electric-blue flame and choking SO2.",
            "Se topește într-un lichid chihlimbariu arzând cu flacără albastru-electric și SO2.",
        ),
    ];

    for &(slug, formula, phase, prods, en, ro, cond_en, cond_ro, obs_en, obs_ro) in INORGANIC_FUELS {
        b.push(
            &format!("cmb_inorg_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Combustion,
            vec![sp(formula, phase), sp("O2", "g")],
            prods.iter().map(|&(f, p)| sp(f, p)).collect(),
            false,
            cond_en.to_owned(),
            cond_ro.to_owned(),
            None,
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
    }

    // Inorganic fuels with N2O oxidizer
    b.push(
        "cmb_inorg_h2_n2o",
        "Hydrogen combustion with nitrous oxide",
        "Arderea hidrogenului cu protoxid de azot",
        Combustion,
        vec![sp("H2", "g"), sp("N2O", "g")],
        vec![sp("N2", "g"), sp("H2O", "g")],
        false,
        "Ignition (hotter than H2/air)",
        "Aprindere (mai fierbinte decât H2/aer)",
        None,
        "Sharp detonation or bright roaring flame yielding pure nitrogen and steam.".to_owned(),
        "Detonație energică sau flacără zgomotoasă producând azot pur și abur.".to_owned(),
    );
    b.push(
        "cmb_inorg_co_n2o",
        "Carbon monoxide combustion with nitrous oxide",
        "Arderea monoxidului de carbon cu protoxid de azot",
        Combustion,
        vec![sp("CO", "g"), sp("N2O", "g")],
        vec![sp("CO2", "g"), sp("N2", "g")],
        false,
        "Ignition or catalyst",
        "Aprindere sau catalizator",
        None,
        "Clean gas-phase redox combustion yielding CO2 and harmless N2.".to_owned(),
        "Ardere curată în fază gazoasă ce formează CO2 și N2 inofensiv.".to_owned(),
    );
    b.push(
        "cmb_inorg_nh3_n2o",
        "Ammonia combustion with nitrous oxide",
        "Arderea amoniacului cu protoxid de azot",
        Combustion,
        vec![sp("NH3", "g"), sp("N2O", "g")],
        vec![sp("N2", "g"), sp("H2O", "g")],
        false,
        "Ignition / green monopropellant blend",
        "Aprindere / amestec propelant ecologic",
        None,
        "Carbon-free green-propellant combustion releasing nitrogen and hot steam.".to_owned(),
        "Ardere ecologică fără carbon ce eliberează azot și abur fierbinte.".to_owned(),
    );
}

// ============================================================================
// SECTION 2: ORGANIC TRANSFORMATIONS
// ============================================================================

#[derive(Clone, Copy)]
struct AcidSpec {
    slug: &'static str,
    formula: &'static str,
    acyl_coo: &'static str,
    phase: &'static str,
    en_acid: &'static str,
    ro_acid: &'static str,
    en_ate: &'static str,
    ro_ate: &'static str,
}

#[derive(Clone, Copy)]
struct AlcoholSpec {
    slug: &'static str,
    formula: &'static str,
    alkyl: &'static str,
    phase: &'static str,
    en_alc: &'static str,
    ro_alc: &'static str,
    en_yl: &'static str,
    ro_yl: &'static str,
}

fn gen_esterification_and_saponification(b: &mut Builder) {
    const ACIDS: &[AcidSpec] = &[
        AcidSpec { slug: "form", formula: "HCOOH", acyl_coo: "HCOO", phase: "l", en_acid: "Formic acid", ro_acid: "acid formic", en_ate: "formate", ro_ate: "formiat" },
        AcidSpec { slug: "acet", formula: "CH3COOH", acyl_coo: "CH3COO", phase: "l", en_acid: "Acetic acid", ro_acid: "acid acetic", en_ate: "acetate", ro_ate: "acetat" },
        AcidSpec { slug: "prop", formula: "C2H5COOH", acyl_coo: "C2H5COO", phase: "l", en_acid: "Propionic acid", ro_acid: "acid propionic", en_ate: "propionate", ro_ate: "propionat" },
        AcidSpec { slug: "but", formula: "C3H7COOH", acyl_coo: "C3H7COO", phase: "l", en_acid: "Butyric acid", ro_acid: "acid butiric", en_ate: "butyrate", ro_ate: "butirat" },
        AcidSpec { slug: "val", formula: "C4H9COOH", acyl_coo: "C4H9COO", phase: "l", en_acid: "Valeric acid", ro_acid: "acid valeric", en_ate: "valerate", ro_ate: "valerat" },
        AcidSpec { slug: "hex", formula: "C5H11COOH", acyl_coo: "C5H11COO", phase: "l", en_acid: "Hexanoic acid", ro_acid: "acid hexanoic", en_ate: "hexanoate", ro_ate: "hexanoat" },
        AcidSpec { slug: "oct", formula: "C7H15COOH", acyl_coo: "C7H15COO", phase: "l", en_acid: "Octanoic acid", ro_acid: "acid octanoic", en_ate: "octanoate", ro_ate: "octanoat" },
        AcidSpec { slug: "dec", formula: "C9H19COOH", acyl_coo: "C9H19COO", phase: "s", en_acid: "Decanoic acid", ro_acid: "acid decanoic", en_ate: "decanoate", ro_ate: "decanoat" },
        AcidSpec { slug: "laur", formula: "C11H23COOH", acyl_coo: "C11H23COO", phase: "s", en_acid: "Lauric acid", ro_acid: "acid lauric", en_ate: "laurate", ro_ate: "laurat" },
        AcidSpec { slug: "benz", formula: "C6H5COOH", acyl_coo: "C6H5COO", phase: "s", en_acid: "Benzoic acid", ro_acid: "acid benzoic", en_ate: "benzoate", ro_ate: "benzoat" },
        AcidSpec { slug: "sal", formula: "HOC6H4COOH", acyl_coo: "HOC6H4COO", phase: "s", en_acid: "Salicylic acid", ro_acid: "acid salicilic", en_ate: "salicylate", ro_ate: "salicilat" },
        AcidSpec { slug: "acr", formula: "C2H3COOH", acyl_coo: "C2H3COO", phase: "l", en_acid: "Acrylic acid", ro_acid: "acid acrilic", en_ate: "acrylate", ro_ate: "acrilat" },
    ];

    const ALCOHOLS: &[AlcoholSpec] = &[
        AlcoholSpec { slug: "me", formula: "CH3OH", alkyl: "CH3", phase: "l", en_alc: "methanol", ro_alc: "metanol", en_yl: "methyl", ro_yl: "metil" },
        AlcoholSpec { slug: "et", formula: "C2H5OH", alkyl: "C2H5", phase: "l", en_alc: "ethanol", ro_alc: "etanol", en_yl: "ethyl", ro_yl: "etil" },
        AlcoholSpec { slug: "pr", formula: "C3H7OH", alkyl: "C3H7", phase: "l", en_alc: "1-propanol", ro_alc: "1-propanol", en_yl: "propyl", ro_yl: "propil" },
        AlcoholSpec { slug: "ipr", formula: "(CH3)2CHOH", alkyl: "CH(CH3)2", phase: "l", en_alc: "isopropanol", ro_alc: "izopropanol", en_yl: "isopropyl", ro_yl: "izopropil" },
        AlcoholSpec { slug: "bu", formula: "C4H9OH", alkyl: "C4H9", phase: "l", en_alc: "1-butanol", ro_alc: "1-butanol", en_yl: "butyl", ro_yl: "butil" },
        AlcoholSpec { slug: "ibu", formula: "(CH3)2CHCH2OH", alkyl: "CH2CH(CH3)2", phase: "l", en_alc: "isobutanol", ro_alc: "izobutanol", en_yl: "isobutyl", ro_yl: "izobutil" },
        AlcoholSpec { slug: "pe", formula: "C5H11OH", alkyl: "C5H11", phase: "l", en_alc: "1-pentanol", ro_alc: "1-pentanol", en_yl: "pentyl", ro_yl: "pentil" },
        AlcoholSpec { slug: "iam", formula: "(CH3)2CHCH2CH2OH", alkyl: "CH2CH2CH(CH3)2", phase: "l", en_alc: "isoamyl alcohol", ro_alc: "alcool izoamilic", en_yl: "isoamyl", ro_yl: "izoamil" },
        AlcoholSpec { slug: "hx", formula: "C6H13OH", alkyl: "C6H13", phase: "l", en_alc: "1-hexanol", ro_alc: "1-hexanol", en_yl: "hexyl", ro_yl: "hexil" },
        AlcoholSpec { slug: "oc", formula: "C8H17OH", alkyl: "C8H17", phase: "l", en_alc: "1-octanol", ro_alc: "1-octanol", en_yl: "octyl", ro_yl: "octil" },
        AlcoholSpec { slug: "bn", formula: "C6H5CH2OH", alkyl: "CH2C6H5", phase: "l", en_alc: "benzyl alcohol", ro_alc: "alcool benzilic", en_yl: "benzyl", ro_yl: "benzil" },
        AlcoholSpec { slug: "cy", formula: "C6H11OH", alkyl: "C6H11", phase: "l", en_alc: "cyclohexanol", ro_alc: "ciclohexanol", en_yl: "cyclohexyl", ro_yl: "ciclohexil" },
    ];

    // 1. Fischer esterifications (12 acids x 12 alcohols minus lauric+cyclohexanol degenerate ratio = 143)
    for acid in ACIDS {
        for alc in ALCOHOLS {
            // C12H24O2 = 2 * C6H12O produces rank-2 stoichiometry (nullity = 2); skip.
            if acid.slug == "laur" && alc.slug == "cy" {
                continue;
            }
            let ester = format!("{}{}", acid.acyl_coo, alc.alkyl);
            let ester_en = format!("{} {}", alc.en_yl, acid.en_ate);
            let ester_ro = format!("{} de {}", acid.ro_ate, alc.ro_yl);
            b.push(
                &format!("fischer_{}_{}", acid.slug, alc.slug),
                format!("Fischer esterification: {} + {} ({ester_en})", acid.en_acid, alc.en_alc),
                format!("Esterificare Fischer: {} + {} ({ester_ro})", acid.ro_acid, alc.ro_alc),
                Organic,
                vec![sp(acid.formula, acid.phase), sp(alc.formula, alc.phase)],
                vec![sp(ester, "l"), sp("H2O", "l")],
                true,
                "Reflux, catalytic conc. H2SO4 (Dean-Stark water removal)".to_owned(),
                "Reflux, catalizator H2SO4 conc. (eliminarea apei)".to_owned(),
                None,
                format!("Equilibrium condensation forms fragrant {ester_en} ester layer as water separates."),
                format!("Condensarea la echilibru formează un strat parfumat de {ester_ro} pe măsură ce apa se separă."),
            );
        }
    }

    // Fatty acid Fischer esterifications (biodiesel FAME/FAEE) & diacid diesterifications
    const FATTY_ESTERS: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
        ("myrist", "C13H27COOH", "C13H27COO", "s", "Myristic acid", "acid miristic", "miristat"),
        ("palm", "C15H31COOH", "C15H31COO", "s", "Palmitic acid", "acid palmitic", "palmitat"),
        ("stear", "C17H35COOH", "C17H35COO", "s", "Stearic acid", "acid stearic", "stearat"),
        ("ole", "C17H33COOH", "C17H33COO", "l", "Oleic acid", "acid oleic", "oleat"),
        ("linol", "C17H31COOH", "C17H31COO", "l", "Linoleic acid", "acid linoleic", "linoleat"),
    ];
    for &(fslug, fform, facyl, fph, fen, fro, fro_ate) in FATTY_ESTERS {
        let en_ate = match fslug {
            "myrist" => "myristate",
            "palm" => "palmitate",
            "stear" => "stearate",
            "ole" => "oleate",
            _ => "linoleate",
        };
        for alc in &ALCOHOLS[0..3] {
            let ester = format!("{facyl}{}", alc.alkyl);
            let est_ph = if (fslug == "palm" || fslug == "stear") && alc.slug == "me" { "s" } else { "l" };
            b.push(
                &format!("fischer_fat_{fslug}_{}", alc.slug),
                format!("Fatty-acid esterification: {fen} + {} ({} {en_ate})", alc.en_alc, alc.en_yl),
                format!("Esterificarea acidului gras: {fro} + {} ({fro_ate} de {})", alc.ro_alc, alc.ro_yl),
                Organic,
                vec![sp(fform, fph), sp(alc.formula, alc.phase)],
                vec![sp(ester.clone(), est_ph), sp("H2O", "l")],
                true,
                "65-80 C reflux, H2SO4 catalyst (biodiesel esterification)".to_owned(),
                "Reflux 65-80 C, catalizator H2SO4 (esterificare biodiesel)".to_owned(),
                None,
                format!("Produces oily {} {en_ate} biofuel/emollient ester and water.", alc.en_yl),
                format!("Produce esterul uleios {fro_ate} de {} (biodiesel/emolient) și apă.", alc.ro_yl),
            );
            // Also saponification of methyl/ethyl fatty esters with NaOH & KOH
            if alc.slug == "me" || alc.slug == "et" {
                for &(bslug, base, metal, m_en, m_ro) in &[
                    ("naoh", "NaOH", "Na", "sodium", "sodiu"),
                    ("koh", "KOH", "K", "potassium", "potasiu"),
                ] {
                    let salt = format!("{facyl}{metal}");
                    b.push(
                        &format!("sapon_fat_{fslug}_{}_{bslug}", alc.slug),
                        format!("Saponification of {} {en_ate} with {base}", alc.en_yl),
                        format!("Saponificarea {fro_ate}ului de {} cu {base}", alc.ro_yl),
                        Organic,
                        vec![sp(ester.clone(), est_ph), sp(base, "aq")],
                        vec![sp(salt, "aq"), sp(alc.formula, "aq")],
                        false,
                        format!("Reflux in aqueous-ethanolic {base}"),
                        format!("Reflux în soluție apoasă-etanolică de {base}"),
                        None,
                        format!("Irreversible alkaline hydrolysis yields soapy {m_en} {en_ate} and {}.", alc.en_alc),
                        format!("Hidroliza alcalină ireversibilă produce săpun de {fro_ate} de {m_ro} și {}.", alc.ro_alc),
                    );
                }
            }
        }
    }

    // Dicarboxylic acid diesterifications (oxalic, malonic, succinic, adipic, terephthalic)
    const DIACID_DIESTERS: &[(&str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("ox_me", "H2C2O4", "CH3OH", "(COOCH3)2", "Dimethyl oxalate from oxalic acid + methanol", "Diesterificare: acid oxalic + metanol (oxalat de dimetil)", "s", "s"),
        ("ox_et", "H2C2O4", "C2H5OH", "(COOC2H5)2", "Diethyl oxalate from oxalic acid + ethanol", "Diesterificare: acid oxalic + etanol (oxalat de dietil)", "s", "l"),
        ("mal_me", "CH2(COOH)2", "CH3OH", "CH2(COOCH3)2", "Dimethyl malonate from malonic acid + methanol", "Diesterificare: acid malonic + metanol (malonat de dimetil)", "s", "l"),
        ("mal_et", "CH2(COOH)2", "C2H5OH", "CH2(COOC2H5)2", "Diethyl malonate from malonic acid + ethanol", "Diesterificare: acid malonic + etanol (malonat de dietil)", "s", "l"),
        ("succ_me", "(CH2COOH)2", "CH3OH", "(CH2COOCH3)2", "Dimethyl succinate from succinic acid + methanol", "Diesterificare: acid succinic + metanol (succinat de dimetil)", "s", "l"),
        ("succ_et", "(CH2COOH)2", "C2H5OH", "(CH2COOC2H5)2", "Diethyl succinate from succinic acid + ethanol", "Diesterificare: acid succinic + etanol (succinat de dietil)", "s", "l"),
        ("adip_me", "HOOC(CH2)4COOH", "CH3OH", "CH3OOC(CH2)4COOCH3", "Dimethyl adipate from adipic acid + methanol", "Diesterificare: acid adipic + metanol (adipat de dimetil)", "s", "l"),
        ("adip_et", "HOOC(CH2)4COOH", "C2H5OH", "C2H5OOC(CH2)4COOC2H5", "Diethyl adipate from adipic acid + ethanol", "Diesterificare: acid adipic + etanol (adipat de dietil)", "s", "l"),
        ("tereph_me", "C6H4(COOH)2", "CH3OH", "C6H4(COOCH3)2", "Dimethyl terephthalate (DMT) from terephthalic acid + methanol", "Diesterificare: acid tereftalic + metanol (tereftalat de dimetil)", "s", "s"),
        ("tereph_et", "C6H4(COOH)2", "C2H5OH", "C6H4(COOC2H5)2", "Diethyl terephthalate from terephthalic acid + ethanol", "Diesterificare: acid tereftalic + etanol (tereftalat de dietil)", "s", "s"),
    ];
    for &(slug, acid, alc, diester, en, ro, a_ph, d_ph) in DIACID_DIESTERS {
        b.push(
            &format!("diester_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(acid, a_ph), sp(alc, "l")],
            vec![sp(diester, d_ph), sp("H2O", "l")],
            true,
            "Reflux, conc. H2SO4 catalyst, excess alcohol".to_owned(),
            "Reflux, catalizator H2SO4 conc., exces de alcool".to_owned(),
            None,
            "Both carboxyl groups condense reversibly to form a high-boiling diester and water.".to_owned(),
            "Ambele grupări carboxil condensează reversibil formând un diester și apă.".to_owned(),
        );
    }

    // 2. Alkaline saponification (RCOOR' + NaOH/KOH -> RCOONa/K + R'OH)
    // 9 acids x 6 alcohols x 2 bases = 108 reactions
    const SAPON_ACID_IDXS: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 9, 10];
    const SAPON_ALC_IDXS: &[usize] = &[0, 1, 2, 4, 6, 10];
    for &ai in SAPON_ACID_IDXS {
        let acid = &ACIDS[ai];
        for &li in SAPON_ALC_IDXS {
            let alc = &ALCOHOLS[li];
            let ester = format!("{}{}", acid.acyl_coo, alc.alkyl);
            let ester_en = format!("{} {}", alc.en_yl, acid.en_ate);
            let ester_ro_gen = format!("{}ului de {}", acid.ro_ate, alc.ro_yl);
            for &(bslug, base, metal, m_en, m_ro) in &[
                ("naoh", "NaOH", "Na", "sodium", "sodiu"),
                ("koh", "KOH", "K", "potassium", "potasiu"),
            ] {
                let salt = format!("{}{metal}", acid.acyl_coo);
                b.push(
                    &format!("sapon_{}_{}_{bslug}", acid.slug, alc.slug),
                    format!("Alkaline saponification of {ester_en} with {base}"),
                    format!("Saponificarea alcalină a {ester_ro_gen} cu {base}"),
                    Organic,
                    vec![sp(ester.clone(), "l"), sp(base, "aq")],
                    vec![sp(salt, "aq"), sp(alc.formula, "aq")],
                    false,
                    format!("Reflux, aqueous {base}"),
                    format!("Reflux, soluție apoasă de {base}"),
                    None,
                    format!("Immiscible ester layer vanishes as water-soluble {m_en} {} and {} form irreversibly.", acid.en_ate, alc.en_alc),
                    format!("Stratul nemiscibil de ester dispare pe măsură ce se formează ireversibil {} de {m_ro} solubil și {}.", acid.ro_ate, alc.ro_alc),
                );
            }
        }
    }

    // Triglyceride saponifications (classic soap making: hard NaOH soap & soft KOH soap)
    const TRIGLYCERIDES: &[(&str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("tributyrin", "C3H5(OOCC3H7)3", "C3H7COO", "l", "tributyrin", "tributirinei", "butyrate", "butirat"),
        ("trilaurin", "C3H5(OOCC11H23)3", "C11H23COO", "s", "trilaurin (coconut fat)", "trilaurinei (grăsimii de cocos)", "laurate", "laurat"),
        ("trimyristin", "C3H5(OOCC13H27)3", "C13H27COO", "s", "trimyristin (nutmeg fat)", "trimiristinei (grăsimii de nucșoară)", "myristate", "miristat"),
        ("tripalmitin", "C3H5(OOCC15H31)3", "C15H31COO", "s", "tripalmitin (palm fat)", "tripalmitinei (grăsimii de palmier)", "palmitate", "palmitat"),
        ("tristearin", "C3H5(OOCC17H35)3", "C17H35COO", "s", "tristearin (tallow fat)", "tristearinei (seului)", "stearate", "stearat"),
        ("triolein", "C3H5(OOCC17H33)3", "C17H33COO", "l", "triolein (olive oil)", "trioleinei (uleiului de măsline)", "oleate", "oleat"),
    ];
    for &(slug, trig, acyl, ph, en, ro_gen, en_ate, ro_ate) in TRIGLYCERIDES {
        for &(bslug, base, metal, soap_en, soap_ro) in &[
            ("naoh", "NaOH", "Na", "hard sodium soap", "săpun tare de sodiu"),
            ("koh", "KOH", "K", "soft potassium soap", "săpun moale de potasiu"),
        ] {
            b.push(
                &format!("soap_{slug}_{bslug}"),
                format!("Soap-making saponification of {en} with {base}"),
                format!("Saponificarea {ro_gen} cu {base} ({soap_ro})"),
                Organic,
                vec![sp(trig, ph), sp(base, "aq")],
                vec![sp(format!("{acyl}{metal}"), "aq"), sp("C3H8O3", "aq")],
                false,
                format!("Boiling aqueous {base}, vigorous stirring"),
                format!("Fierbere cu {base} apos, agitare viguroasă"),
                None,
                format!("Fat emulsifies and saponifies completely into foaming {soap_en} ({en_ate}) and glycerol."),
                format!("Grăsimea emulsionează și se saponifică complet în {soap_ro} spumant ({ro_ate}) și glicerol."),
            );
        }
        // Biodiesel transesterification with methanol & ethanol
        for &(tslug, alc, alkyl, alc_en, alc_ro, yl_en, yl_ro) in &[
            ("meoh", "CH3OH", "CH3", "methanol", "metanol", "methyl", "metil"),
            ("etoh", "C2H5OH", "C2H5", "ethanol", "etanol", "ethyl", "etil"),
        ] {
            b.push(
                &format!("transester_{slug}_{tslug}"),
                format!("Biodiesel transesterification of {en} with {alc_en}"),
                format!("Transesterificarea biodiesel a {ro_gen} cu {alc_ro}"),
                Organic,
                vec![sp(trig, ph), sp(alc, "l")],
                vec![sp(format!("{acyl}{alkyl}"), "l"), sp("C3H8O3", "l")],
                true,
                "60 C, catalytic NaOCH3 / NaOH, anhydrous alcohol".to_owned(),
                "60 C, catalizator NaOCH3 / NaOH, alcool anhidru".to_owned(),
                None,
                format!("Separates into upper {yl_en} {en_ate} biodiesel layer and dense lower glycerol layer."),
                format!("Se separă în stratul superior de biodiesel ({ro_ate} de {yl_ro}) și stratul inferior dens de glicerol."),
            );
        }
    }

    // Classic acid-catalyzed ester hydrolyses (including aspirin & triglycerides)
    const HYDROLYSES: &[(&str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("et_acet", "CH3COOC2H5", "l", "CH3COOH", "C2H5OH", "Acid-catalyzed hydrolysis of ethyl acetate", "Hidroliza acidă a acetatului de etil", "Fruity ester layer slowly dissolves yielding acetic acid and ethanol at equilibrium."),
        ("me_acet", "CH3COOCH3", "l", "CH3COOH", "CH3OH", "Acid-catalyzed hydrolysis of methyl acetate", "Hidroliza acidă a acetatului de metil", "Reversible cleavage of methyl acetate into acetic acid and methanol."),
        ("bu_acet", "CH3COOC4H9", "l", "CH3COOH", "C4H9OH", "Acid-catalyzed hydrolysis of butyl acetate", "Hidroliza acidă a acetatului de butil", "Refluxing with dilute acid cleaves butyl acetate to acetic acid and 1-butanol."),
        ("me_benz", "C6H5COOCH3", "l", "C6H5COOH", "CH3OH", "Acid-catalyzed hydrolysis of methyl benzoate", "Hidroliza acidă a benzoatului de metil", "White crystalline benzoic acid precipitates on cooling after hydrolysis."),
        ("me_sal", "HOC6H4COOCH3", "l", "HOC6H4COOH", "CH3OH", "Acid-catalyzed hydrolysis of methyl salicylate", "Hidroliza acidă a salicilatului de metil", "Wintergreen odor fades as salicylic acid needles crystallize on cooling."),
        ("et_benz", "C6H5COOC2H5", "l", "C6H5COOH", "C2H5OH", "Acid-catalyzed hydrolysis of ethyl benzoate", "Hidroliza acidă a benzoatului de etil", "White crystalline benzoic acid precipitates on cooling after hydrolysis."),
        ("et_but", "C3H7COOC2H5", "l", "C3H7COOH", "C2H5OH", "Acid-catalyzed hydrolysis of ethyl butyrate", "Hidroliza acidă a butiratului de etil", "Sweet pineapple ester scent shifts to sharp butyric odor upon cleavage."),
    ];
    for &(slug, ester, eph, acid, alc, en, ro, obs_en) in HYDROLYSES {
        let a_ph = if acid == "C6H5COOH" || acid == "HOC6H4COOH" { "s" } else { "aq" };
        let obs_ro = match slug {
            "me_benz" | "et_benz" => "La răcire după hidroliză precipită cristale albe de acid benzoic.",
            "me_sal" => "Mirosul de salcie de iarnă dispare iar la răcire cristalizează ace de acid salicilic.",
            "et_but" => "Aroma dulce de ananas a esterului este înlocuită de mirosul înțepător al acidului butiric.",
            _ => "Esterul se scindează reversibil în acid carboxilic și alcool în prezența catalizatorului acid.",
        };
        b.push(
            &format!("est_hyd_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(ester, eph), sp("H2O", "l")],
            vec![sp(acid, a_ph), sp(alc, "aq")],
            true,
            "Reflux, excess H2O, catalytic H2SO4 or HCl".to_owned(),
            "Reflux, exces de H2O, catalizator H2SO4 sau HCl".to_owned(),
            None,
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
    }
}

fn gen_hydrogenation(b: &mut Builder) {
    // 1. Alkenes -> Alkanes (C2–C18)
    const ALK_HYD: &[(usize, &str, &str, &str, &str, &str, &str, &str)] = &[
        (2, "c2h4", "ethene", "etenei", "ethane", "etan", "g", "g"),
        (3, "c3h6", "propene", "propenei", "propane", "propan", "g", "g"),
        (4, "c4h8", "1-butene", "1-butenei", "butane", "butan", "g", "g"),
        (5, "c5h10", "1-pentene", "1-pentenei", "pentane", "pentan", "l", "l"),
        (6, "c6h12", "1-hexene", "1-hexenei", "hexane", "hexan", "l", "l"),
        (7, "c7h14", "1-heptene", "1-heptenei", "heptane", "heptan", "l", "l"),
        (8, "c8h16", "1-octene", "1-octenei", "octane", "octan", "l", "l"),
        (9, "c9h18", "1-nonene", "1-nonenei", "nonane", "nonan", "l", "l"),
        (10, "c10h20", "1-decene", "1-decenei", "decane", "decan", "l", "l"),
        (11, "c11h22", "1-undecene", "1-undecenei", "undecane", "undecan", "l", "l"),
        (12, "c12h24", "1-dodecene", "1-dodecenei", "dodecane", "dodecan", "l", "l"),
        (13, "c13h26", "1-tridecene", "1-tridecenei", "tridecane", "tridecan", "l", "l"),
        (14, "c14h28", "1-tetradecene", "1-tetradecenei", "tetradecane", "tetradecan", "l", "l"),
        (15, "c15h30", "1-pentadecene", "1-pentadecenei", "pentadecane", "pentadecan", "l", "l"),
        (16, "c16h32", "1-hexadecene", "1-hexadecenei", "hexadecane", "hexadecan", "l", "l"),
        (17, "c17h34", "1-heptadecene", "1-heptadecenei", "heptadecane", "heptadecan", "l", "l"),
        (18, "c18h36", "1-octadecene", "1-octadecenei", "octadecane", "octadecan", "l", "s"),
    ];
    for &(n, slug, en, ro_gen, prod_en, prod_ro, ph1, ph2) in ALK_HYD {
        let alkene = format!("C{n}H{}", 2 * n);
        let alkane = format!("C{n}H{}", 2 * n + 2);
        b.push(
            &format!("hyd_alkene_{slug}"),
            format!("Catalytic hydrogenation of {en} to {prod_en}"),
            format!("Hidrogenarea catalitică a {ro_gen} la {prod_ro}"),
            Organic,
            vec![sp(alkene, ph1), sp("H2", "g")],
            vec![sp(alkane, ph2)],
            false,
            "25-150 C, Pd/C or Raney Ni catalyst".to_owned(),
            "25-150 C, catalizator Pd/C sau Ni Raney".to_owned(),
            None,
            format!("Exothermic syn-addition of H2 saturates {en} cleanly to {prod_en}."),
            format!("Adiția sin exotermă a H2 saturează curat dubla legătură a {ro_gen}, formând {prod_ro}."),
        );
    }

    // Special unsaturated hydrocarbons & fatty acids hydrogenation
    const SPECIAL_UNSAT_HYD: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("isobutene", "(CH3)2CCH2", "g", "(CH3)3CH", "g", "Hydrogenation of isobutene to isobutane", "Hidrogenarea izobutenei la izobutan", "25-120 C, Pd/C or Ni catalyst", "25-120 C, catalizator Pd/C sau Ni"),
        ("butadiene", "CH2CHCHCH2", "g", "C4H10", "g", "Complete hydrogenation of 1,3-butadiene to butane", "Hidrogenarea completă a 1,3-butadienei la butan", "100-150 C, Pd/C or Ni catalyst", "100-150 C, catalizator Pd/C sau Ni"),
        ("isoprene", "CH2C(CH3)CHCH2", "l", "(CH3)2CHCH2CH3", "l", "Complete hydrogenation of isoprene to isopentane", "Hidrogenarea completă a izoprenului la izopentan", "25-100 C, Pd/C catalyst", "25-100 C, catalizator Pd/C"),
        ("cyclopentadiene", "C5H6", "l", "(CH2)5", "l", "Complete hydrogenation of cyclopentadiene to cyclopentane", "Hidrogenarea completă a ciclopentadienei la ciclopentan", "25-80 C, Pd/C catalyst", "25-80 C, catalizator Pd/C"),
        ("cyclohexadiene", "C6H8", "l", "(CH2)6", "l", "Complete hydrogenation of 1,3-cyclohexadiene to cyclohexane", "Hidrogenarea completă a 1,3-ciclohexadienei la ciclohexan", "25-80 C, Pd/C catalyst", "25-80 C, catalizator Pd/C"),
        ("styrene", "C6H5CHCH2", "l", "C6H5C2H5", "l", "Selective hydrogenation of styrene to ethylbenzene", "Hidrogenarea selectivă a stirenului la etilbenzen", "25 C, 1 atm H2, Pd/C catalyst", "25 C, 1 atm H2, catalizator Pd/C"),
        ("limonene", "C10H16", "l", "C10H20", "l", "Complete hydrogenation of limonene to p-menthane", "Hidrogenarea completă a limonenului la p-mentan", "50-100 C, PtO2 or Pd/C catalyst", "50-100 C, catalizator PtO2 sau Pd/C"),
        ("squalene", "C30H50", "l", "C30H62", "l", "Complete hydrogenation of squalene to squalane", "Hidrogenarea completă a scualenului la scualan", "150 C, 10 atm H2, Ni/Pd catalyst", "150 C, 10 atm H2, catalizator Ni/Pd"),
        ("acrylic", "C2H3COOH", "l", "C2H5COOH", "l", "Hydrogenation of acrylic acid to propionic acid", "Hidrogenarea acidului acrilic la acid propionic", "25-60 C, Pd/C catalyst", "25-60 C, catalizator Pd/C"),
        ("crotonic", "CH3CHCHCOOH", "s", "C3H7COOH", "l", "Hydrogenation of crotonic acid to butyric acid", "Hidrogenarea acidului crotonic la acid butiric", "25-60 C, Pd/C catalyst", "25-60 C, catalizator Pd/C"),
        ("fumaric", "HOOCCHCHCOOH", "s", "(CH2COOH)2", "s", "Hydrogenation of fumaric acid to succinic acid", "Hidrogenarea acidului fumaric la acid succinic", "25-80 C, Pd/C in EtOH/H2O", "25-80 C, Pd/C în EtOH/H2O"),
        ("cinnamic", "C6H5CHCHCOOH", "s", "C6H5CH2CH2COOH", "s", "Hydrogenation of cinnamic acid to hydrocinnamic acid", "Hidrogenarea acidului cinamic la acid hidrocinamic", "25 C, 1 atm H2, Pd/C", "25 C, 1 atm H2, Pd/C"),
        ("oleic", "C17H33COOH", "l", "C17H35COOH", "s", "Hydrogenation of oleic acid to stearic acid", "Hidrogenarea acidului oleic la acid stearic", "150-180 C, Ni catalyst (fat hardening)", "150-180 C, catalizator Ni (solidificarea grăsimilor)"),
        ("linoleic", "C17H31COOH", "l", "C17H35COOH", "s", "Complete hydrogenation of linoleic acid to stearic acid", "Hidrogenarea completă a acidului linoleic la acid stearic", "160-200 C, Ni catalyst", "160-200 C, catalizator Ni"),
        ("linolenic", "C17H29COOH", "l", "C17H35COOH", "s", "Complete hydrogenation of alpha-linolenic acid to stearic acid", "Hidrogenarea completă a acidului alfa-linolenic la acid stearic", "160-200 C, Ni catalyst", "160-200 C, catalizator Ni"),
        ("triolein", "C3H5(OOCC17H33)3", "l", "C3H5(OOCC17H35)3", "s", "Hardening of liquid triolein to solid tristearin (margarine chemistry)", "Hidrogenarea trioleinei lichide la tristearină solidă (margarinizare)", "160-200 C, 2-5 atm H2, Ni catalyst", "160-200 C, 2-5 atm H2, catalizator Ni"),
        ("allyl_alc", "CH2CHCH2OH", "l", "C3H7OH", "l", "Hydrogenation of allyl alcohol to 1-propanol", "Hidrogenarea alcoolului alilic la 1-propanol", "25-50 C, Pd/C catalyst", "25-50 C, catalizator Pd/C"),
        ("acrolein_sat", "CH2CHCHO", "l", "C2H5CHO", "l", "Selective C=C hydrogenation of acrolein to propanal", "Hidrogenarea selectivă C=C a acroleinei la propanal", "25-50 C, Pd/C catalyst", "25-50 C, catalizator Pd/C"),
    ];
    for &(slug, sub, ph1, prod, ph2, en, ro, c_en, c_ro) in SPECIAL_UNSAT_HYD {
        b.push(
            &format!("hyd_sp_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp("H2", "g")],
            vec![sp(prod, ph2)],
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            "Exothermic catalytic uptake of H2 saturates double bond(s) cleanly.".to_owned(),
            "Absorbția catalitică exotermă a H2 saturează curat legătura/legăturile duble.".to_owned(),
        );
    }

    // 2. Alkynes -> Alkenes (Lindlar partial) and -> Alkanes (complete) for C2–C12 + phenylacetylene
    const ALKYNE_HYD: &[(usize, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        (2, "c2h2", "ethyne (acetylene)", "etinei (acetilenei)", "ethene", "etenă", "ethane", "etan", "g"),
        (3, "c3h4", "propyne", "propinei", "propene", "propenă", "propane", "propan", "g"),
        (4, "c4h6", "1-butyne", "1-butinei", "1-butene", "1-butenă", "butane", "butan", "g"),
        (5, "c5h8", "1-pentyne", "1-pentinei", "1-pentene", "1-pentenă", "pentane", "pentan", "l"),
        (6, "c6h10", "1-hexyne", "1-hexinei", "1-hexene", "1-hexenă", "hexane", "hexan", "l"),
        (7, "c7h12", "1-heptyne", "1-heptinei", "1-heptene", "1-heptenă", "heptane", "heptan", "l"),
        (8, "c8h14", "1-octyne", "1-octinei", "1-octene", "1-octenă", "octane", "octan", "l"),
        (9, "c9h16", "1-nonyne", "1-noninei", "1-nonene", "1-nonenă", "nonane", "nonan", "l"),
        (10, "c10h18", "1-decyne", "1-decinei", "1-decene", "1-decenă", "decane", "decan", "l"),
        (11, "c11h20", "1-undecyne", "1-undecinei", "1-undecene", "1-undecenă", "undecane", "undecan", "l"),
        (12, "c12h22", "1-dodecyne", "1-dodecinei", "1-dodecene", "1-dodecenă", "dodecane", "dodecan", "l"),
    ];
    for &(n, slug, en, ro_gen, ene_en, ene_ro, ane_en, ane_ro, ph) in ALKYNE_HYD {
        let yne = format!("C{n}H{}", 2 * n - 2);
        let ene = format!("C{n}H{}", 2 * n);
        let ane = format!("C{n}H{}", 2 * n + 2);
        b.push(
            &format!("hyd_yne_part_{slug}"),
            format!("Partial hydrogenation (Lindlar) of {en} to {ene_en}"),
            format!("Hidrogenarea parțială (Lindlar) a {ro_gen} la {ene_ro}"),
            Organic,
            vec![sp(yne.clone(), ph), sp("H2", "g")],
            vec![sp(ene, ph)],
            false,
            "25 C, 1 atm H2, Lindlar Pd/CaCO3-Pb catalyst".to_owned(),
            "25 C, 1 atm H2, catalizator Lindlar Pd/CaCO3-Pb".to_owned(),
            None,
            format!("Poisoned Pd catalyst selectively halts reduction of {en} at the alkene {ene_en}."),
            format!("Catalizatorul Pd otrăvit oprește selectiv reducerea {ro_gen} la alchena {ene_ro}."),
        );
        b.push(
            &format!("hyd_yne_full_{slug}"),
            format!("Complete hydrogenation of {en} to {ane_en}"),
            format!("Hidrogenarea completă a {ro_gen} la {ane_ro}"),
            Organic,
            vec![sp(yne, ph), sp("H2", "g")],
            vec![sp(ane, ph)],
            false,
            "25-120 C, excess H2, Pd/C or Pt catalyst".to_owned(),
            "25-120 C, exces de H2, catalizator Pd/C sau Pt".to_owned(),
            None,
            format!("Strongly exothermic uptake of 2 equivalents H2 saturates {en} fully to {ane_en}."),
            format!("Absorbția puternic exotermă a 2 echivalenți H2 saturează complet tripla legătură a {ro_gen}, formând {ane_ro}."),
        );
    }
    b.push(
        "hyd_yne_part_phcch",
        "Partial hydrogenation (Lindlar) of phenylacetylene to styrene".to_owned(),
        "Hidrogenarea parțială (Lindlar) a fenilacetilenei la stiren".to_owned(),
        Organic,
        vec![sp("C6H5CCH", "l"), sp("H2", "g")],
        vec![sp("C6H5CHCH2", "l")],
        false,
        "25 C, 1 atm H2, Lindlar catalyst".to_owned(),
        "25 C, 1 atm H2, catalizator Lindlar".to_owned(),
        None,
        "Selective triple-bond reduction yields vinylbenzene (styrene).".to_owned(),
        "Reducerea selectivă a triplei legături produce vinilbenzen (stiren).".to_owned(),
    );
    b.push(
        "hyd_yne_full_phcch",
        "Complete hydrogenation of phenylacetylene to ethylbenzene".to_owned(),
        "Hidrogenarea completă a fenilacetilenei la etilbenzen".to_owned(),
        Organic,
        vec![sp("C6H5CCH", "l"), sp("H2", "g")],
        vec![sp("C6H5C2H5", "l")],
        false,
        "25 C, Pd/C catalyst, excess H2".to_owned(),
        "25 C, catalizator Pd/C, exces de H2".to_owned(),
        None,
        "Saturates the alkyne side chain cleanly while leaving the aromatic ring intact.".to_owned(),
        "Saturează curat catena alchinică păstrând intact nucleul aromatic.".to_owned(),
    );

    // 3. Aldehydes -> Primary alcohols & sugars -> sugar alcohols
    const ALD_HYD: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("hcho", "HCHO", "g", "CH3OH", "l", "formaldehyde", "formaldehidei", "methanol", "metanol"),
        ("ch3cho", "CH3CHO", "l", "C2H5OH", "l", "acetaldehyde", "acetaldehidei", "ethanol", "etanol"),
        ("c2h5cho", "C2H5CHO", "l", "C3H7OH", "l", "propanal", "propanalului", "1-propanol", "1-propanol"),
        ("c3h7cho", "C3H7CHO", "l", "C4H9OH", "l", "butanal", "butanalului", "1-butanol", "1-butanol"),
        ("c4h9cho", "C4H9CHO", "l", "C5H11OH", "l", "pentanal", "pentanalului", "1-pentanol", "1-pentanol"),
        ("c5h11cho", "C5H11CHO", "l", "C6H13OH", "l", "hexanal", "hexanalului", "1-hexanol", "1-hexanol"),
        ("c6h13cho", "C6H13CHO", "l", "C7H15OH", "l", "heptanal", "heptanalului", "1-heptanol", "1-heptanol"),
        ("c7h15cho", "C7H15CHO", "l", "C8H17OH", "l", "octanal", "octanalului", "1-octanol", "1-octanol"),
        ("c8h17cho", "C8H17CHO", "l", "C9H19OH", "l", "nonanal", "nonanalului", "1-nonanol", "1-nonanol"),
        ("c9h19cho", "C9H19CHO", "l", "C10H21OH", "l", "decanal", "decanalului", "1-decanol", "1-decanol"),
        ("c10h21cho", "C10H21CHO", "l", "C11H23OH", "l", "undecanal", "undecanalului", "1-undecanol", "1-undecanol"),
        ("c11h23cho", "C11H23CHO", "s", "C12H25OH", "s", "dodecanal", "dodecanalului", "1-dodecanol", "1-dodecanol"),
        ("benzald", "C6H5CHO", "l", "C6H5CH2OH", "l", "benzaldehyde", "benzaldehidei", "benzyl alcohol", "alcool benzilic"),
        ("furfural", "C4H3OCHO", "l", "C4H3OCH2OH", "l", "furfural", "furfuralului", "furfuryl alcohol", "alcool furfurilic"),
        ("glucose", "C6H12O6", "aq", "C6H14O6", "aq", "D-glucose", "D-glucozei", "D-sorbitol", "D-sorbitol"),
        ("xylose", "C5H10O5", "aq", "C5H12O5", "aq", "D-xylose", "D-xilozei", "xylitol", "xilitol"),
    ];
    for &(slug, ald, ph1, alc, ph2, en, ro_gen, p_en, p_ro) in ALD_HYD {
        b.push(
            &format!("hyd_ald_{slug}"),
            format!("Catalytic hydrogenation of {en} to {p_en}"),
            format!("Hidrogenarea catalitică a {ro_gen} la {p_ro}"),
            Organic,
            vec![sp(ald, ph1), sp("H2", "g")],
            vec![sp(alc, ph2)],
            false,
            "80-150 C, 10-40 atm H2, Raney Ni or Ru/C catalyst".to_owned(),
            "80-150 C, 10-40 atm H2, catalizator Ni Raney sau Ru/C".to_owned(),
            None,
            format!("Clean carbonyl reduction converts {en} smoothly into {p_en}."),
            format!("Reducerea curată a grupării carbonil a {ro_gen} formează {p_ro}."),
        );
    }

    // 4. Ketones -> Secondary alcohols
    const KET_HYD: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("acetone", "CH3COCH3", "l", "(CH3)2CHOH", "l", "acetone", "acetonei", "isopropanol", "izopropanol"),
        ("mek", "CH3COC2H5", "l", "CH3CH(OH)C2H5", "l", "butanone (MEK)", "butanonei (MEK)", "2-butanol", "2-butanol"),
        ("pentanone_3", "C2H5COC2H5", "l", "(C2H5)2CHOH", "l", "3-pentanone", "3-pentanonei", "3-pentanol", "3-pentanol"),
        ("pentanone_2", "CH3COC3H7", "l", "CH3CH(OH)C3H7", "l", "2-pentanone", "2-pentanonei", "2-pentanol", "2-pentanol"),
        ("hexanone_2", "CH3COC4H9", "l", "CH3CH(OH)C4H9", "l", "2-hexanone", "2-hexanonei", "2-hexanol", "2-hexanol"),
        ("heptanone_2", "CH3COC5H11", "l", "CH3CH(OH)C5H11", "l", "2-heptanone", "2-heptanonei", "2-heptanol", "2-heptanol"),
        ("octanone_2", "CH3COC6H13", "l", "CH3CH(OH)C6H13", "l", "2-octanone", "2-octanonei", "2-octanol", "2-octanol"),
        ("cyclopentanone", "C5H8O", "l", "C5H9OH", "l", "cyclopentanone", "ciclopentanonei", "cyclopentanol", "ciclopentanol"),
        ("cyclohexanone", "C6H10O", "l", "C6H11OH", "l", "cyclohexanone", "ciclohexanonei", "cyclohexanol", "ciclohexanol"),
        ("cycloheptanone", "C7H12O", "l", "C7H13OH", "l", "cycloheptanone", "cicloheptanonei", "cycloheptanol", "cicloheptanol"),
        ("acetophenone", "C6H5COCH3", "l", "C6H5CH(OH)CH3", "l", "acetophenone", "acetofenonei", "1-phenylethanol", "1-feniletanol"),
        ("benzophenone", "(C6H5)2CO", "s", "(C6H5)2CHOH", "s", "benzophenone", "benzofenonei", "benzhydrol", "benzhidrol"),
        ("benzoquinone", "C6H4O2", "s", "C6H4(OH)2", "s", "1,4-benzoquinone", "1,4-benzochinonei", "hydroquinone", "hidrochinonă"),
    ];
    for &(slug, ket, ph1, alc, ph2, en, ro_gen, p_en, p_ro) in KET_HYD {
        b.push(
            &format!("hyd_ket_{slug}"),
            format!("Catalytic hydrogenation of {en} to {p_en}"),
            format!("Hidrogenarea catalitică a {ro_gen} la {p_ro}"),
            Organic,
            vec![sp(ket, ph1), sp("H2", "g")],
            vec![sp(alc, ph2)],
            false,
            "60-140 C, 10-30 atm H2, Raney Ni or Ru/C catalyst".to_owned(),
            "60-140 C, 10-30 atm H2, catalizator Ni Raney sau Ru/C".to_owned(),
            None,
            format!("Catalytic H2 addition across the C=O bond yields secondary alcohol {p_en}."),
            format!("Adiția catalitică a H2 la legătura C=O formează alcoolul secundar {p_ro}."),
        );
    }

    // 5. Aromatics, heterocycles & nitro compounds hydrogenation
    const AROM_HYD: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str, bool)] = &[
        ("benzene", "C6H6", "l", "C6H12", "l", "Benzene hydrogenation to cyclohexane", "Hidrogenarea benzenului la ciclohexan", "150-200 C, 20-30 atm H2, Ni/Pt catalyst", "150-200 C, 20-30 atm H2, catalizator Ni/Pt", false),
        ("toluene", "C7H8", "l", "C7H14", "l", "Toluene hydrogenation to methylcyclohexane", "Hidrogenarea toluenului la metilciclohexan", "150-200 C, 25 atm H2, Ni/Pt catalyst", "150-200 C, 25 atm H2, catalizator Ni/Pt", false),
        ("phenol", "C6H5OH", "s", "C6H11OH", "l", "Phenol hydrogenation to cyclohexanol", "Hidrogenarea fenolului la ciclohexanol", "140-170 C, 15 atm H2, Ni or Pd catalyst", "140-170 C, 15 atm H2, catalizator Ni sau Pd", false),
        ("aniline", "C6H5NH2", "l", "C6H11NH2", "l", "Aniline hydrogenation to cyclohexylamine", "Hidrogenarea anilinei la ciclohexilamină", "150-200 C, 30 atm H2, Ru/C or Rh catalyst", "150-200 C, 30 atm H2, catalizator Ru/C sau Rh", false),
        ("benzoic", "C6H5COOH", "s", "C6H11COOH", "s", "Benzoic acid hydrogenation to cyclohexanecarboxylic acid", "Hidrogenarea acidului benzoic la acid ciclohexancarboxilic", "140 C, 30 atm H2, Pd/C or Rh catalyst", "140 C, 30 atm H2, catalizator Pd/C sau Rh", false),
        ("naphthalene_tetralin", "C10H8", "s", "C10H12", "l", "Partial hydrogenation of naphthalene to tetralin", "Hidrogenarea parțială a naftalinei la tetralină", "150-200 C, 30 atm H2, Ni catalyst", "150-200 C, 30 atm H2, catalizator Ni", false),
        ("naphthalene_decalin", "C10H8", "s", "C10H18", "l", "Complete hydrogenation of naphthalene to decalin", "Hidrogenarea completă a naftalinei la decalină", "200-250 C, 50 atm H2, Ni/Pt catalyst", "200-250 C, 50 atm H2, catalizator Ni/Pt", false),
        ("tetralin_decalin", "C10H12", "l", "C10H18", "l", "Hydrogenation of tetralin to decalin", "Hidrogenarea tetralinei la decalină", "180-220 C, 40 atm H2, Pt or Ni catalyst", "180-220 C, 40 atm H2, catalizator Pt sau Ni", false),
        ("pyridine", "C5H5N", "l", "C5H11N", "l", "Pyridine hydrogenation to piperidine", "Hidrogenarea piridinei la piperidină", "150-200 C, 20 atm H2, Ru/C or PtO2 catalyst", "150-200 C, 20 atm H2, catalizator Ru/C sau PtO2", false),
        ("pyrrole", "C4H5N", "l", "C4H9N", "l", "Pyrrole hydrogenation to pyrrolidine", "Hidrogenarea pirolului la pirolidină", "150-200 C, 30 atm H2, Rh/Al2O3 catalyst", "150-200 C, 30 atm H2, catalizator Rh/Al2O3", false),
        ("furan", "C4H4O", "l", "C4H8O", "l", "Furan hydrogenation to tetrahydrofuran (THF)", "Hidrogenarea furanului la tetrahidrofuran (THF)", "80-120 C, 10 atm H2, Raney Ni or Pd catalyst", "80-120 C, 10 atm H2, catalizator Ni Raney sau Pd", false),
        ("thiophene", "C4H4S", "l", "C4H8S", "l", "Thiophene hydrogenation to tetrahydrothiophene", "Hidrogenarea tiofenului la tetrahidrotiofen", "150 C, 40 atm H2, MoS2/Pd sulfide catalyst", "150 C, 40 atm H2, catalizator MoS2/sulfură de Pd", false),
        ("nitrobenzene", "C6H5NO2", "l", "C6H5NH2", "l", "Catalytic hydrogenation of nitrobenzene to aniline", "Hidrogenarea catalitică a nitrobenzenului la anilină", "150-250 C, Pd/C or Cu/SiO2 catalyst", "150-250 C, catalizator Pd/C sau Cu/SiO2", true),
        ("nitrotoluene", "CH3C6H4NO2", "s", "CH3C6H4NH2", "s", "Catalytic hydrogenation of 4-nitrotoluene to p-toluidine", "Hidrogenarea catalitică a 4-nitrotoluenului la p-toluidină", "80-120 C, Pd/C or Raney Ni catalyst", "80-120 C, catalizator Pd/C sau Ni Raney", true),
        ("nitromethane", "CH3NO2", "l", "CH3NH2", "g", "Catalytic hydrogenation of nitromethane to methylamine", "Hidrogenarea catalitică a nitrometanului la metilamină", "50-100 C, Raney Ni or Pd/C catalyst", "50-100 C, catalizator Ni Raney sau Pd/C", true),
        ("nitroethane", "CH3CH2NO2", "l", "C2H5NH2", "g", "Catalytic hydrogenation of nitroethane to ethylamine", "Hidrogenarea catalitică a nitroetanului la etilamină", "50-100 C, Raney Ni or Pd/C catalyst", "50-100 C, catalizator Ni Raney sau Pd/C", true),
        ("nitropropane", "CH3(CH2)2NO2", "l", "C3H7NH2", "l", "Catalytic hydrogenation of 1-nitropropane to 1-propylamine", "Hidrogenarea catalitică a 1-nitropropanului la 1-propilamină", "60-120 C, Raney Ni catalyst", "60-120 C, catalizator Ni Raney", true),
    ];
    for &(slug, sub, ph1, prod, ph2, en, ro, c_en, c_ro, makes_water) in AROM_HYD {
        let mut prods = vec![sp(prod, ph2)];
        let (obs_en, obs_ro) = if makes_water {
            prods.push(sp("H2O", "l"));
            (
                "Strongly exothermic nitro-group reduction forms the primary amine and water cleanly.",
                "Reducerea puternic exotermă a grupării nitro formează curat amina primară și apă.",
            )
        } else {
            (
                "High-pressure catalytic saturation overcomes aromatic resonance energy smoothly.",
                "Saturarea catalitică la presiune ridicată depășește energia de rezonanță aromatică.",
            )
        };
        b.push(
            &format!("hyd_arom_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp("H2", "g")],
            prods,
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
    }

    // 6. Nitriles -> Primary amines
    const NITRILE_HYD: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("hcn", "HCN", "g", "CH3NH2", "g", "hydrogen cyanide", "acidului cianhidric", "methylamine", "metilamină"),
        ("ch3cn", "CH3CN", "l", "C2H5NH2", "g", "acetonitrile", "acetonitrilului", "ethylamine", "etilamină"),
        ("c2h5cn", "C2H5CN", "l", "C3H7NH2", "l", "propionitrile", "propionitrilului", "1-propylamine", "1-propilamină"),
        ("c3h7cn", "C3H7CN", "l", "C4H9NH2", "l", "butyronitrile", "butironitrilului", "1-butylamine", "1-butilamină"),
        ("c4h9cn", "C4H9CN", "l", "C5H11NH2", "l", "valeronitrile", "valeronitrilului", "1-pentylamine", "1-pentilamină"),
        ("c5h11cn", "C5H11CN", "l", "C6H13NH2", "l", "hexanenitrile", "hexannitrilului", "1-hexylamine", "1-hexilamină"),
        ("c7h15cn", "C7H15CN", "l", "C8H17NH2", "l", "octanenitrile", "octannitrilului", "1-octylamine", "1-octilamină"),
        ("acrylonit", "C2H3CN", "l", "C3H7NH2", "l", "acrylonitrile", "acrilonitrilului", "1-propylamine", "1-propilamină"),
        ("benzonit", "C6H5CN", "l", "C6H5CH2NH2", "l", "benzonitrile", "benzonitrilului", "benzylamine", "benzilamină"),
        ("malononit", "NCCH2CN", "s", "H2N(CH2)3NH2", "l", "malononitrile", "malononitrilului", "1,3-diaminopropane", "1,3-diaminopropan"),
        ("adiponit", "NC(CH2)4CN", "l", "H2N(CH2)6NH2", "s", "adiponitrile (Nylon 6,6 route)", "adiponitrilului (ruta nailon 6,6)", "hexamethylenediamine", "hexametilendiamină"),
    ];
    for &(slug, nit, ph1, am, ph2, en, ro_gen, p_en, p_ro) in NITRILE_HYD {
        b.push(
            &format!("hyd_nit_{slug}"),
            format!("Catalytic hydrogenation of {en} to {p_en}"),
            format!("Hidrogenarea catalitică a {ro_gen} la {p_ro}"),
            Organic,
            vec![sp(nit, ph1), sp("H2", "g")],
            vec![sp(am, ph2)],
            false,
            "80-130 C, 30-50 atm H2, Raney Ni/Co catalyst (with NH3 suppressor)".to_owned(),
            "80-130 C, 30-50 atm H2, catalizator Ni/Co Raney (cu NH3)".to_owned(),
            None,
            format!("Complete reduction of the C≡N triple bond produces primary amine {p_en}."),
            format!("Reducerea completă a triplei legături C≡N produce amina primară {p_ro}."),
        );
    }
}

fn gen_halogenation_hydrohalogenation_eas(b: &mut Builder) {
    // 1. Alkene halogen addition (Cl2, Br2 for C2–C12; reversible I2 for C2–C8)
    const ALKENES_HAL: &[(usize, &str, &str, &str, &str)] = &[
        (2, "c2h4", "ethene", "etenei", "g"),
        (3, "c3h6", "propene", "propenei", "g"),
        (4, "c4h8", "1-butene", "1-butenei", "g"),
        (5, "c5h10", "1-pentene", "1-pentenei", "l"),
        (6, "c6h12", "1-hexene", "1-hexenei", "l"),
        (7, "c7h14", "1-heptene", "1-heptenei", "l"),
        (8, "c8h16", "1-octene", "1-octenei", "l"),
        (9, "c9h18", "1-nonene", "1-nonenei", "l"),
        (10, "c10h20", "1-decene", "1-decenei", "l"),
        (11, "c11h22", "1-undecene", "1-undecenei", "l"),
        (12, "c12h24", "1-dodecene", "1-dodecenei", "l"),
    ];
    for &(n, slug, en, ro_gen, ph) in ALKENES_HAL {
        let alkene = format!("C{n}H{}", 2 * n);
        let h = 2 * n;
        // Cl2
        b.push(
            &format!("add_cl2_{slug}"),
            format!("Chlorination (anti-addition) of {en}"),
            format!("Clorurarea (adiție) a {ro_gen}"),
            Organic,
            vec![sp(alkene.clone(), ph), sp("Cl2", "g")],
            vec![sp(format!("C{n}H{h}Cl2"), "l")],
            false,
            "0-25 C, inert solvent (CH2Cl2 / CCl4), dark".to_owned(),
            "0-25 C, solvent inert (CH2Cl2 / CCl4), întuneric".to_owned(),
            None,
            format!("Green-yellow Cl2 decolorizes smoothly across the C=C bond of {en} giving vicinal dichloride."),
            format!("Cl2 galben-verzui se decolorează la dubla legătură a {ro_gen} formând diclorura vicinală."),
        );
        // Br2
        b.push(
            &format!("add_br2_{slug}"),
            format!("Bromination (unsaturation test) of {en}"),
            format!("Bromurarea (test de nesaturare) a {ro_gen}"),
            Organic,
            vec![sp(alkene.clone(), ph), sp("Br2", "l")],
            vec![sp(format!("C{n}H{h}Br2"), "l")],
            false,
            "Room temperature, dark, inert solvent".to_owned(),
            "Temperatura camerei, întuneric, solvent inert".to_owned(),
            None,
            format!("Orange-red bromine decolorizes rapidly upon anti-addition to {en}."),
            format!("Bromul roșu-portocaliu se decolorează rapid prin adiție anti la dubla legătură a {ro_gen}."),
        );
        // I2 (reversible for C2–C8)
        if n <= 8 {
            b.push(
                &format!("add_i2_{slug}"),
                format!("Reversible iodination of {en}"),
                format!("Iodurarea reversibilă a {ro_gen}"),
                Organic,
                vec![sp(alkene.clone(), ph), sp("I2", "s")],
                vec![sp(format!("C{n}H{h}I2"), "l")],
                true,
                "Room temperature, inert solvent (equilibrium favors dissociation)".to_owned(),
                "Temperatura camerei, solvent inert (echilibru reversibil)".to_owned(),
                None,
                format!("Weak C-I bonds make vicinal diiodide addition to {en} readily reversible."),
                format!("Legăturile slabe C-I fac adiția de iod la dubla legătură a {ro_gen} ușor reversibilă."),
            );
        }
        // Hydrohalogenation HCl, HBr, HI (C2–C10)
        if n <= 10 {
            let h1 = 2 * n + 1;
            for &(hslug, hx, hx_en, hx_ro, prod_ph) in &[
                ("hcl", "HCl", "hydrochlorination", "Hidroclorurarea", if n == 2 { "g" } else { "l" }),
                ("hbr", "HBr", "hydrobromination", "Hidrobromurarea", "l"),
                ("hi", "HI", "hydroiodination", "Hidroiodurarea", "l"),
            ] {
                b.push(
                    &format!("add_{hslug}_{slug}"),
                    format!("Markovnikov {hx_en} of {en} with {hx}"),
                    format!("{hx_ro} Markovnikov a {ro_gen} cu {hx}"),
                    Organic,
                    vec![sp(alkene.clone(), ph), sp(hx, "g")],
                    vec![sp(format!("C{n}H{h1}{}", &hx[1..]), prod_ph)],
                    false,
                    format!("0-25 C, anhydrous {hx} gas"),
                    format!("0-25 C, {hx} gazos anhidru"),
                    None,
                    format!("Electrophilic addition of {hx} follows Markovnikov's rule yielding the haloalkane."),
                    format!("Adiția electrofilă a {hx} respectă regula lui Markovnikov formând derivatul halogenat."),
                );
            }
        }
    }

    // Special alkene/fatty halogen additions (styrene, 1,3-butadiene, oleic acid iodine number)
    const SPECIAL_HAL_ADDS: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("styrene_cl2", "C6H5CHCH2", "l", "Cl2", "g", "C6H5CHClCH2Cl", "l", "Chlorination of styrene", "Clorurarea stirenului"),
        ("styrene_br2", "C6H5CHCH2", "l", "Br2", "l", "C6H5CHBrCH2Br", "s", "Bromination of styrene", "Bromurarea stirenului"),
        ("styrene_hcl", "C6H5CHCH2", "l", "HCl", "g", "C6H5CHClCH3", "l", "Markovnikov hydrochlorination of styrene", "Hidroclorurarea Markovnikov a stirenului"),
        ("styrene_hbr", "C6H5CHCH2", "l", "HBr", "g", "C6H5CHBrCH3", "l", "Markovnikov hydrobromination of styrene", "Hidrobromurarea Markovnikov a stirenului"),
        ("styrene_hi", "C6H5CHCH2", "l", "HI", "g", "C6H5CHICH3", "l", "Markovnikov hydroiodination of styrene", "Hidroiodurarea Markovnikov a stirenului"),
        ("butad_br2", "CH2CHCHCH2", "g", "Br2", "l", "C4H6Br2", "l", "1,4-Bromine addition to 1,3-butadiene", "Adiția 1,4 de brom la 1,3-butadienă"),
        ("butad_br4", "CH2CHCHCH2", "g", "Br2", "l", "C4H6Br4", "s", "Exhaustive bromination of 1,3-butadiene", "Bromurarea totală a 1,3-butadienei"),
        ("butad_cl2", "CH2CHCHCH2", "g", "Cl2", "g", "C4H6Cl2", "l", "Chlorination of 1,3-butadiene", "Clorurarea 1,3-butadienei"),
        ("oleic_br2", "C17H33COOH", "l", "Br2", "l", "C17H33Br2COOH", "l", "Bromine unsaturation test on oleic acid", "Bromurarea acidului oleic (test de nesaturare)"),
        ("oleic_i2", "C17H33COOH", "l", "I2", "s", "C17H33I2COOH", "l", "Iodine addition to oleic acid (iodine value)", "Adiția de iod la acidul oleic (indice de iod)"),
    ];
    for &(slug, sub, ph1, rgt, ph2, prod, ph3, en, ro) in SPECIAL_HAL_ADDS {
        b.push(
            &format!("add_sp_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp(rgt, ph2)],
            vec![sp(prod, ph3)],
            false,
            "Room temperature, inert solvent".to_owned(),
            "Temperatura camerei, solvent inert".to_owned(),
            None,
            "Electrophilic addition rapidly saturates the alkene pi bond without side-chain substitution.".to_owned(),
            "Adiția electrofilă saturează rapid legătura pi a alchenei fără substituție.".to_owned(),
        );
    }

    // 2. Alkyne halogenation & hydrohalogenation (C2–C8)
    const ALKYNES_HAL: &[(usize, &str, &str, &str, &str)] = &[
        (2, "c2h2", "ethyne (acetylene)", "etinei (acetilenei)", "g"),
        (3, "c3h4", "propyne", "propinei", "g"),
        (4, "c4h6", "1-butyne", "1-butinei", "g"),
        (5, "c5h8", "1-pentyne", "1-pentinei", "l"),
        (6, "c6h10", "1-hexyne", "1-hexinei", "l"),
        (7, "c7h12", "1-heptyne", "1-heptinei", "l"),
        (8, "c8h14", "1-octyne", "1-octinei", "l"),
    ];
    for &(n, slug, en, ro_gen, ph) in ALKYNES_HAL {
        let yne = format!("C{n}H{}", 2 * n - 2);
        let h_y = 2 * n - 2;
        for &(xslug, x2, x2_ph, x, x_en, x_ro) in &[
            ("cl", "Cl2", "g", "Cl", "chlorination", "Clorurarea"),
            ("br", "Br2", "l", "Br", "bromination", "Bromurarea"),
        ] {
            b.push(
                &format!("yne_{xslug}2_{slug}"),
                format!("Partial {x_en} (1 eq {x2}) of {en}"),
                format!("{x_ro} parțială (1 echiv. {x2}) a {ro_gen}"),
                Organic,
                vec![sp(yne.clone(), ph), sp(x2, x2_ph)],
                vec![sp(format!("C{n}H{h_y}{x}2"), "l")],
                false,
                "0-20 C, inert solvent, controlled 1:1 stoichiometry".to_owned(),
                "0-20 C, solvent inert, raport molar controlat 1:1".to_owned(),
                None,
                format!("Anti-addition of 1 equivalent {x2} converts {en} into a trans-dihaloalkene."),
                format!("Adiția anti a 1 echivalent {x2} la tripla legătură a {ro_gen} formează o trans-dihaloalchenă."),
            );
            b.push(
                &format!("yne_{xslug}4_{slug}"),
                format!("Exhaustive {x_en} (2 eq {x2}) of {en}"),
                format!("{x_ro} totală (2 echiv. {x2}) a {ro_gen}"),
                Organic,
                vec![sp(yne.clone(), ph), sp(x2, x2_ph)],
                vec![sp(format!("C{n}H{h_y}{x}4"), "l")],
                false,
                format!("Room temperature, excess {x2}, inert solvent"),
                format!("Temperatura camerei, exces de {x2}, solvent inert"),
                None,
                format!("Exhaustive halogen addition saturates the triple bond of {en} into a dense tetrahaloalkane."),
                format!("Adiția totală de halogen saturează tripla legătură a {ro_gen} la tetrahaloalcan dens."),
            );
        }
        // Hydrohalogenation of C2–C6 alkynes (1 eq -> vinyl halide, 2 eq -> gem-dihalide)
        if n <= 6 {
            for &(hxslug, hx, x, en_h, ro_h) in &[
                ("hcl", "HCl", "Cl", "hydrochlorination", "Hidroclorurarea"),
                ("hbr", "HBr", "Br", "hydrobromination", "Hidrobromurarea"),
            ] {
                let v_ph = if n == 2 { "g" } else { "l" };
                b.push(
                    &format!("yne_1{hxslug}_{slug}"),
                    format!("Monoaddition {en_h} of {en} with {hx}"),
                    format!("{ro_h} parțială (1 echiv. {hx}) a {ro_gen}"),
                    Organic,
                    vec![sp(yne.clone(), ph), sp(hx, "g")],
                    vec![sp(format!("C{n}H{}{x}", 2 * n - 1), v_ph)],
                    false,
                    if n == 2 && hx == "HCl" {
                        "120-180 C, HgCl2/C catalyst (vinyl chloride process)".to_owned()
                    } else {
                        format!("0-25 C, 1 equivalent {hx}")
                    },
                    if n == 2 && hx == "HCl" {
                        "120-180 C, catalizator HgCl2/C (sinteza clorurii de vinil)".to_owned()
                    } else {
                        format!("0-25 C, 1 echivalent {hx}")
                    },
                    None,
                    format!("Electrophilic addition of 1 eq {hx} across {en} produces a haloalkene."),
                    format!("Adiția electrofilă a 1 echiv. {hx} la tripla legătură a {ro_gen} formează o haloalchenă."),
                );
                b.push(
                    &format!("yne_2{hxslug}_{slug}"),
                    format!("Exhaustive {en_h} (2 eq {hx}) of {en}"),
                    format!("{ro_h} totală (2 echiv. {hx}) a {ro_gen}"),
                    Organic,
                    vec![sp(yne.clone(), ph), sp(hx, "g")],
                    vec![sp(format!("C{n}H{}{x}2", 2 * n), "l")],
                    false,
                    format!("Room temperature, excess {hx}"),
                    format!("Temperatura camerei, exces de {hx}"),
                    None,
                    format!("Double Markovnikov addition of {hx} converts {en} into a geminal dihaloalkane."),
                    format!("Dubla adiție Markovnikov a {hx} la tripla legătură a {ro_gen} formează un dihaloalcan geminal."),
                );
            }
        }
    }

    // 3. Alkane free-radical halogenation (Cl2, Br2 for C1–C10 + sequential methane Cl/Br + benzylic toluene)
    const ALKANES_RAD: &[(usize, &str, &str, &str, &str)] = &[
        (1, "ch4", "methane", "metanului", "g"),
        (2, "c2h6", "ethane", "etanului", "g"),
        (3, "c3h8", "propane", "propanului", "g"),
        (4, "c4h10", "butane", "butanului", "g"),
        (5, "c5h12", "pentane", "pentanului", "l"),
        (6, "c6h14", "hexane", "hexanului", "l"),
        (7, "c7h16", "heptane", "heptanului", "l"),
        (8, "c8h18", "octane", "octanului", "l"),
        (9, "c9h20", "nonane", "nonanului", "l"),
        (10, "c10h22", "decane", "decanului", "l"),
    ];
    for &(n, slug, en, ro_gen, ph) in ALKANES_RAD {
        let alk = if n == 1 { "CH4".to_owned() } else { format!("C{n}H{}", 2 * n + 2) };
        let rad = if n == 1 { "CH3".to_owned() } else { format!("C{n}H{}", 2 * n + 1) };
        let cl_ph = if n <= 2 { "g" } else { "l" };
        let br_ph = if n == 1 { "g" } else { "l" };
        b.push(
            &format!("rad_cl_{slug}"),
            format!("Free-radical chlorination of {en}"),
            format!("Clorurarea radicalică a {ro_gen}"),
            Organic,
            vec![sp(alk.clone(), ph), sp("Cl2", "g")],
            vec![sp(format!("{rad}Cl"), cl_ph), sp("HCl", "g")],
            false,
            "UV light (hν) or 300-400 C".to_owned(),
            "Lumină UV (hν) sau 300-400 C".to_owned(),
            None,
            format!("Green-yellow Cl2 fades under UV irradiation while steamy acidic HCl fumes evolve from {en}."),
            format!("Culoarea galben-verzuie a Cl2 dispare la lumină UV degajând vapori acizi de HCl."),
        );
        b.push(
            &format!("rad_br_{slug}"),
            format!("Free-radical bromination of {en}"),
            format!("Bromurarea radicalică a {ro_gen}"),
            Organic,
            vec![sp(alk, ph), sp("Br2", "l")],
            vec![sp(format!("{rad}Br"), br_ph), sp("HBr", "g")],
            false,
            "UV light or heat (selective for secondary/tertiary C-H)".to_owned(),
            "Lumină UV sau încălzire (selectivă pentru C-H secundar/terțiar)".to_owned(),
            None,
            format!("Orange-red bromine decolorizes slowly under UV light liberating acidic HBr fumes."),
            format!("Bromul roșu-portocaliu se decolorează lent sub lumină UV degajând vapori acizi de HBr."),
        );
    }

    // Sequential methane polychlorination/polybromination & benzylic halogenation of toluene
    const SEQ_RAD: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("ch3cl_cl2", "CH3Cl", "g", "Cl2", "g", "CH2Cl2", "l", "HCl", "Free-radical chlorination of chloromethane to dichloromethane", "Clorurarea radicalică a clorometanului la diclorometan"),
        ("ch2cl2_cl2", "CH2Cl2", "l", "Cl2", "g", "CHCl3", "l", "HCl", "Free-radical chlorination of dichloromethane to chloroform", "Clorurarea radicalică a diclorometanului la cloroform"),
        ("chcl3_cl2", "CHCl3", "l", "Cl2", "g", "CCl4", "l", "HCl", "Free-radical chlorination of chloroform to carbon tetrachloride", "Clorurarea radicalică a cloroformului la tetraclorură de carbon"),
        ("ch3br_br2", "CH3Br", "g", "Br2", "l", "CH2Br2", "l", "HBr", "Free-radical bromination of bromomethane to dibromomethane", "Bromurarea radicalică a bromometanului la dibromometan"),
        ("ch2br2_br2", "CH2Br2", "l", "Br2", "l", "CHBr3", "l", "HBr", "Free-radical bromination of dibromomethane to bromoform", "Bromurarea radicalică a dibromometanului la bromoform"),
        ("chbr3_br2", "CHBr3", "l", "Br2", "l", "CBr4", "s", "HBr", "Free-radical bromination of bromoform to carbon tetrabromide", "Bromurarea radicalică a bromoformului la tetrabromură de carbon"),
        ("tol_bn_cl", "C7H8", "l", "Cl2", "g", "C6H5CH2Cl", "l", "HCl", "Benzylic free-radical chlorination of toluene (to benzyl chloride)", "Clorurarea radicalică benzilică a toluenului (clorură de benzil)"),
        ("tol_bn_br", "C7H8", "l", "Br2", "l", "C6H5CH2Br", "l", "HBr", "Benzylic free-radical bromination of toluene (to benzyl bromide)", "Bromurarea radicalică benzilică a toluenului (bromură de benzil)"),
    ];
    for &(slug, sub, ph1, x2, ph2, prod, ph3, hx, en, ro) in SEQ_RAD {
        b.push(
            &format!("rad_seq_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp(x2, ph2)],
            vec![sp(prod, ph3), sp(hx, "g")],
            false,
            "UV irradiation or thermal radical initiation, fume hood".to_owned(),
            "Iradiere UV sau inițiere radicalică termică, nișă".to_owned(),
            None,
            format!("Radical chain substitution decolorizes {x2} and evolves acidic {hx} gas."),
            format!("Substituția radicalică în lanț decolorează {x2} și degajă {hx} gazos acid."),
        );
    }

    // 4. Alcohol -> Alkyl halide substitutions (ROH + HX, ROH + SOCl2, 3 ROH + PBr3)
    const ALC_SUB: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("me", "CH3OH", "CH3", "methanol", "metanolului", "g"),
        ("et", "C2H5OH", "C2H5", "ethanol", "etanolului", "g"),
        ("pr", "C3H7OH", "C3H7", "1-propanol", "1-propanolului", "l"),
        ("bu", "C4H9OH", "C4H9", "1-butanol", "1-butanolului", "l"),
        ("pe", "C5H11OH", "C5H11", "1-pentanol", "1-pentanolului", "l"),
        ("hx", "C6H13OH", "C6H13", "1-hexanol", "1-hexanolului", "l"),
        ("hp", "C7H15OH", "C7H15", "1-heptanol", "1-heptanolului", "l"),
        ("oc", "C8H17OH", "C8H17", "1-octanol", "1-octanolului", "l"),
    ];
    for &(slug, alc, r, en, ro_gen, cl_ph) in ALC_SUB {
        for &(hslug, hx, x, x_ph) in &[
            ("hcl", "HCl", "Cl", cl_ph),
            ("hbr", "HBr", "Br", if slug == "me" { "g" } else { "l" }),
            ("hi", "HI", "I", "l"),
        ] {
            b.push(
                &format!("alc_hx_{slug}_{hslug}"),
                format!("Nucleophilic substitution of {en} with {hx}"),
                format!("Substituția nucleofilă a {ro_gen} cu {hx}"),
                Organic,
                vec![sp(alc, "l"), sp(hx, "aq")],
                vec![sp(format!("{r}{x}"), x_ph), sp("H2O", "l")],
                false,
                if hx == "HCl" {
                    "Reflux, conc. HCl + ZnCl2 (Lucas reagent)".to_owned()
                } else {
                    format!("Reflux, conc. aqueous {hx}")
                },
                if hx == "HCl" {
                    "Reflux, HCl conc. + ZnCl2 (reactiv Lucas)".to_owned()
                } else {
                    format!("Reflux, {hx} apos concentrat")
                },
                None,
                format!("Hydroxyl group is replaced by {x} forming a denser immiscible haloalkane layer."),
                format!("Gruparea hidroxil este înlocuită cu {x}, separându-se un strat nemiscibil de haloalcan."),
            );
        }
        if matches!(slug, "me" | "et" | "pr" | "bu" | "pe" | "hx") {
            b.push(
                &format!("alc_socl2_{slug}"),
                format!("Chlorination of {en} with thionyl chloride (Darzens)"),
                format!("Clorurarea {ro_gen} cu clorură de tionil (Darzens)"),
                Organic,
                vec![sp(alc, "l"), sp("SOCl2", "l")],
                vec![sp(format!("{r}Cl"), cl_ph), sp("SO2", "g"), sp("HCl", "g")],
                false,
                "Warming, catalytic pyridine, anhydrous, fume hood".to_owned(),
                "Încălzire, piridină catalitică, mediu anhidru, nișă".to_owned(),
                None,
                "Cleanly converts alcohol to alkyl chloride as SO2 and HCl escape as gases.".to_owned(),
                "Transformă curat alcoolul în clorură de alchil, SO2 și HCl degajându-se ca gaze.".to_owned(),
            );
            b.push(
                &format!("alc_pbr3_{slug}"),
                format!("Bromination of {en} with phosphorus tribromide"),
                format!("Bromurarea {ro_gen} cu tribromură de fosfor"),
                Organic,
                vec![sp(alc, "l"), sp("PBr3", "l")],
                vec![sp(format!("{r}Br"), if slug == "me" { "g" } else { "l" }), sp("H3PO3", "s")],
                false,
                "0-25 C, anhydrous ether, fume hood".to_owned(),
                "0-25 C, eter anhidru, nișă".to_owned(),
                None,
                "Mild SN2 bromination yields pure alkyl bromide and phosphorous acid without rearrangement.".to_owned(),
                "Bromurarea SN2 blândă produce bromură de alchil pură și acid fosforos fără transpoziții.".to_owned(),
            );
        }
    }
    // Rapid SN1 Lucas reactions of tert-butanol & benzyl alcohol
    for &(slug, alc, r, en, ro_gen) in &[
        ("tbu", "(CH3)3COH", "(CH3)3C", "tert-butanol", "tert-butanolului"),
        ("bn", "C6H5CH2OH", "C6H5CH2", "benzyl alcohol", "alcoolului benzilic"),
    ] {
        for &(hslug, hx, x) in &[("hcl", "HCl", "Cl"), ("hbr", "HBr", "Br")] {
            b.push(
                &format!("alc_sn1_{slug}_{hslug}"),
                format!("Rapid SN1 substitution of {en} with {hx}"),
                format!("Substituția SN1 rapidă a {ro_gen} cu {hx}"),
                Organic,
                vec![sp(alc, "l"), sp(hx, "aq")],
                vec![sp(format!("{r}{x}"), "l"), sp("H2O", "l")],
                false,
                format!("Room temperature, conc. {hx} (instant Lucas turbidity)"),
                format!("Temperatura camerei, {hx} conc. (tulburare Lucas instantanee)"),
                None,
                "Immediate cloudiness appears within seconds as insoluble organic halide separates.".to_owned(),
                "Apare instantaneu opalescență pe măsură ce se separă derivatul halogenat insolubil.".to_owned(),
            );
        }
    }

    // 5. Electrophilic Aromatic Substitution: Nitration, Sulfonation, Halogenation, Friedel-Crafts
    const EAS_NITRATION: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("benzene", "C6H6", "l", "C6H5NO2", "l", "Nitration of benzene to nitrobenzene", "Nitrarea benzenului la nitrobenzen", "50-55 C, conc. HNO3 / conc. H2SO4", "50-55 C, amestec sulfonitric (HNO3/H2SO4 conc.)"),
        ("toluene", "C7H8", "l", "CH3C6H4NO2", "s", "Mononitration of toluene to 4-nitrotoluene", "Mononitrarea toluenului la 4-nitrotoluen", "20-30 C, conc. HNO3 / H2SO4", "20-30 C, amestec sulfonitric"),
        ("toluene_tnt", "C7H8", "l", "C7H5N3O6", "s", "Exhaustive nitration of toluene to TNT", "Nitrarea totală a toluenului la TNT", "90-110 C, fuming HNO3 / oleum", "90-110 C, HNO3 fumans / oleum"),
        ("chlorobenzene", "C6H5Cl", "l", "ClC6H4NO2", "s", "Nitration of chlorobenzene to 4-chloronitrobenzene", "Nitrarea clorobenzenului la 4-cloronitrobenzen", "40-60 C, conc. HNO3 / H2SO4", "40-60 C, amestec sulfonitric"),
        ("bromobenzene", "C6H5Br", "l", "BrC6H4NO2", "s", "Nitration of bromobenzene to 4-bromonitrobenzene", "Nitrarea bromobenzenului la 4-bromonitrobenzen", "40-60 C, conc. HNO3 / H2SO4", "40-60 C, amestec sulfonitric"),
        ("nitrobenzene", "C6H5NO2", "l", "C6H4(NO2)2", "s", "meta-Nitration of nitrobenzene to 1,3-dinitrobenzene", "Nitrarea meta a nitrobenzenului la 1,3-dinitrobenzen", "90-100 C, fuming HNO3 / conc. H2SO4", "90-100 C, HNO3 fumans / H2SO4 conc."),
        ("phenol_mono", "C6H5OH", "s", "HOC6H4NO2", "s", "Mild nitration of phenol to nitrophenol", "Nitrarea blândă a fenolului la nitrofenol", "20 C, dilute aqueous HNO3", "20 C, HNO3 apos diluat"),
        ("phenol_picric", "C6H5OH", "s", "C6H2(NO2)3OH", "s", "Exhaustive nitration of phenol to picric acid", "Nitrarea totală a fenolului la acid picric", "60-90 C, conc. HNO3 / H2SO4", "60-90 C, HNO3 conc. / H2SO4"),
        ("anisole", "C6H5OCH3", "l", "CH3OC6H4NO2", "s", "Nitration of anisole to 4-nitroanisole", "Nitrarea anisolului la 4-nitroanisol", "10-25 C, HNO3 / H2SO4", "10-25 C, HNO3 / H2SO4"),
        ("benzoic", "C6H5COOH", "s", "O2NC6H4COOH", "s", "meta-Nitration of benzoic acid to 3-nitrobenzoic acid", "Nitrarea meta a acidului benzoic la acid 3-nitrobenzoic", "60-80 C, conc. HNO3 / H2SO4", "60-80 C, amestec sulfonitric"),
        ("benzaldehyde", "C6H5CHO", "l", "O2NC6H4CHO", "s", "meta-Nitration of benzaldehyde to 3-nitrobenzaldehyde", "Nitrarea meta a benzaldehidei la 3-nitrobenzaldehidă", "5-15 C, fuming HNO3 / conc. H2SO4", "5-15 C, HNO3 fumans / H2SO4 conc."),
        ("acetophenone", "C6H5COCH3", "l", "O2NC6H4COCH3", "s", "meta-Nitration of acetophenone to 3-nitroacetophenone", "Nitrarea meta a acetofenonei la 3-nitroacetofenonă", "0-10 C, conc. HNO3 / H2SO4", "0-10 C, amestec sulfonitric"),
        ("me_benzoate", "C6H5COOCH3", "l", "O2NC6H4COOCH3", "s", "meta-Nitration of methyl benzoate to methyl 3-nitrobenzoate", "Nitrarea meta a benzoatului de metil", "0-15 C, conc. HNO3 / H2SO4", "0-15 C, amestec sulfonitric"),
        ("naphthalene", "C10H8", "s", "C10H7NO2", "s", "alpha-Nitration of naphthalene to 1-nitronaphthalene", "Alfa-nitrarea naftalinei la 1-nitronaftalină", "50-60 C, conc. HNO3 / H2SO4", "50-60 C, amestec sulfonitric"),
    ];
    for &(slug, sub, ph1, prod, ph2, en, ro, c_en, c_ro) in EAS_NITRATION {
        b.push(
            &format!("eas_nit_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp("HNO3", "l")],
            vec![sp(prod, ph2), sp("H2O", "l")],
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            "Electrophilic nitronium (NO2+) attack produces yellow nitroaromatic oil or crystals.".to_owned(),
            "Atacul electrofil al ionului nitroniu (NO2+) produce ulei sau cristale galbene nitroaromatice.".to_owned(),
        );
    }

    const EAS_SULFONATION: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("benzene", "C6H6", "l", "C6H5SO3H", "Sulfonation of benzene to benzenesulfonic acid", "Sulfonarea benzenului la acid benzensulfonic"),
        ("toluene", "C7H8", "l", "CH3C6H4SO3H", "Sulfonation of toluene to p-toluenesulfonic acid (TsOH)", "Sulfonarea toluenului la acid p-toluensulfonic (TsOH)"),
        ("chlorobenzene", "C6H5Cl", "l", "ClC6H4SO3H", "Sulfonation of chlorobenzene to 4-chlorobenzenesulfonic acid", "Sulfonarea clorobenzenului la acid 4-clorobenzensulfonic"),
        ("phenol", "C6H5OH", "s", "HOC6H4SO3H", "Sulfonation of phenol to 4-phenolsulfonic acid", "Sulfonarea fenolului la acid 4-fenolsulfonic"),
        ("anisole", "C6H5OCH3", "l", "CH3OC6H4SO3H", "Sulfonation of anisole to 4-methoxybenzenesulfonic acid", "Sulfonarea anisolului la acid 4-metoxibenzensulfonic"),
        ("aniline", "C6H5NH2", "l", "H2NC6H4SO3H", "Sulfonation of aniline to sulfanilic acid (baking process)", "Sulfonarea anilinei la acid sulfanilic"),
        ("naphthalene", "C10H8", "s", "C10H7SO3H", "Sulfonation of naphthalene to naphthalenesulfonic acid", "Sulfonarea naftalinei la acid naftalinsulfonic"),
        ("nitrobenzene", "C6H5NO2", "l", "O2NC6H4SO3H", "meta-Sulfonation of nitrobenzene", "Sulfonarea meta a nitrobenzenului"),
        ("benzoic", "C6H5COOH", "s", "HO3SC6H4COOH", "meta-Sulfonation of benzoic acid", "Sulfonarea meta a acidului benzoic"),
    ];
    for &(slug, sub, ph1, prod, en, ro) in EAS_SULFONATION {
        b.push(
            &format!("eas_sulf_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp("H2SO4", "l")],
            vec![sp(prod, "s"), sp("H2O", "l")],
            true,
            "80-160 C, concentrated H2SO4 or fuming oleum".to_owned(),
            "80-160 C, H2SO4 concentrat sau oleum".to_owned(),
            None,
            "Reversible electrophilic sulfonation converts hydrophobic arene into water-soluble sulfonic acid.".to_owned(),
            "Sulfonarea electrofilă reversibilă transformă arena hidrofobă într-un acid sulfonic solubil în apă.".to_owned(),
        );
    }

    const EAS_HAL: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("benz_cl", "C6H6", "l", "Cl2", "g", "C6H5Cl", "l", "HCl", "Electrophilic chlorination of benzene", "Clorurarea electrofilă a benzenului", "Warm, FeCl3 or AlCl3 catalyst"),
        ("benz_br", "C6H6", "l", "Br2", "l", "C6H5Br", "l", "HBr", "Electrophilic bromination of benzene", "Bromurarea electrofilă a benzenului", "Warm, FeBr3 Lewis-acid catalyst"),
        ("tol_cl", "C7H8", "l", "Cl2", "g", "CH3C6H4Cl", "l", "HCl", "Ring chlorination of toluene (to chlorotoluene)", "Clorurarea la nucleu a toluenului (clorotoluen)", "25-40 C, FeCl3 catalyst, dark"),
        ("tol_br", "C7H8", "l", "Br2", "l", "CH3C6H4Br", "l", "HBr", "Ring bromination of toluene (to 4-bromotoluene)", "Bromurarea la nucleu a toluenului (4-bromotoluen)", "25-40 C, FeBr3 catalyst, dark"),
        ("clbenz_cl", "C6H5Cl", "l", "Cl2", "g", "C6H4Cl2", "s", "HCl", "Chlorination of chlorobenzene to 1,4-dichlorobenzene", "Clorurarea clorobenzenului la 1,4-diclorobenzen", "50-70 C, FeCl3 catalyst"),
        ("clbenz_br", "C6H5Cl", "l", "Br2", "l", "ClC6H4Br", "s", "HBr", "Bromination of chlorobenzene to 1-bromo-4-chlorobenzene", "Bromurarea clorobenzenului la 1-bromo-4-clorobenzen", "50-70 C, FeBr3 catalyst"),
        ("phenol_br1", "C6H5OH", "s", "Br2", "l", "HOC6H4Br", "s", "HBr", "Monobromination of phenol to 4-bromophenol", "Monobromurarea fenolului la 4-bromofenol", "0 C, Br2 in CS2/CH2Cl2 (no catalyst)"),
        ("phenol_br3", "C6H5OH", "aq", "Br2", "aq", "C6H2Br3OH", "s", "HBr", "Tribromination of phenol (bromine water test)", "Tribromurarea fenolului (testul cu apă de brom)", "Room temperature, aqueous Br2 (no catalyst)"),
        ("aniline_br3", "C6H5NH2", "aq", "Br2", "aq", "C6H2Br3NH2", "s", "HBr", "Tribromination of aniline (bromine water test)", "Tribromurarea anilinei (testul cu apă de brom)", "Room temperature, aqueous Br2 (no catalyst)"),
        ("anisole_br", "C6H5OCH3", "l", "Br2", "l", "CH3OC6H4Br", "l", "HBr", "Bromination of anisole to 4-bromoanisole", "Bromurarea anisolului la 4-bromoanisol", "0-25 C, Br2 in AcOH (no Lewis acid needed)"),
        ("anisole_cl", "C6H5OCH3", "l", "Cl2", "g", "CH3OC6H4Cl", "l", "HCl", "Chlorination of anisole to 4-chloroanisole", "Clorurarea anisolului la 4-cloroanisol", "20-30 C, Cl2 in AcOH"),
        ("nitrob_br", "C6H5NO2", "l", "Br2", "l", "O2NC6H4Br", "s", "HBr", "meta-Bromination of nitrobenzene to 3-bromonitrobenzene", "Bromurarea meta a nitrobenzenului", "135-145 C, FeBr3 catalyst (deactivated ring)"),
        ("benzoic_br", "C6H5COOH", "s", "Br2", "l", "BrC6H4COOH", "s", "HBr", "meta-Bromination of benzoic acid to 3-bromobenzoic acid", "Bromurarea meta a acidului benzoic", "100 C, FeBr3 catalyst"),
        ("naph_br", "C10H8", "s", "Br2", "l", "C10H7Br", "l", "HBr", "alpha-Bromination of naphthalene to 1-bromonaphthalene", "Alfa-bromurarea naftalinei la 1-bromonaftalină", "50-70 C, CCl4 (rapid without catalyst)"),
        ("naph_cl", "C10H8", "s", "Cl2", "g", "C10H7Cl", "l", "HCl", "alpha-Chlorination of naphthalene to 1-chloronaphthalene", "Alfa-clorurarea naftalinei la 1-cloronaftalină", "60-80 C, FeCl3 catalyst"),
        ("thiophene_br", "C4H4S", "l", "Br2", "l", "C4H3BrS", "l", "HBr", "2-Bromination of thiophene", "2-Bromurarea tiofenului", "0-20 C, Br2 in AcOH (electron-rich heterocycle)"),
        ("furan_br", "C4H4O", "l", "Br2", "l", "C4H3BrO", "l", "HBr", "2-Bromination of furan", "2-Bromurarea furanului", "-10 C, Br2/DMF (very reactive heterocycle)"),
    ];
    for &(slug, sub, ph1, x2, ph2, prod, ph3, hx, en, ro, c_en) in EAS_HAL {
        let c_ro = match slug {
            "phenol_br3" | "aniline_br3" => "Temperatura camerei, apă de brom (fără catalizator)",
            "benz_cl" | "clbenz_cl" | "naph_cl" => "Încălzire, catalizator acid Lewis FeCl3",
            "benz_br" | "clbenz_br" | "nitrob_br" | "benzoic_br" => "Încălzire, catalizator acid Lewis FeBr3",
            _ => "Temperatură moderată, substituție electrofilă aromatică",
        };
        let (obs_en, obs_ro) = if slug == "phenol_br3" || slug == "aniline_br3" {
            (
                "Orange bromine water decolorizes instantly precipitating dense white tribromo-aromatic crystals.",
                "Apa de brom portocalie se decolorează instantaneu, precipitând cristale albe dense tribromurate.",
            )
        } else {
            (
                "Halogen color fades as ring substitution proceeds with evolution of acidic hydrogen halide gas.",
                "Culoarea halogenului dispare pe măsură ce substituția la nucleu degajă hidracid gazos.",
            )
        };
        b.push(
            &format!("eas_hal_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp(x2, ph2)],
            vec![sp(prod, ph3), sp(hx, "g")],
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
    }

    // Friedel-Crafts Alkylation & Acylation
    const FC_RXNS: &[(&str, &str, &str, &str, &str, &str, &str, Option<&str>, &str, &str)] = &[
        ("alk_me", "C6H6", "l", "CH3Cl", "g", "C7H8", "l", Some("HCl"), "Friedel-Crafts methylation of benzene (to toluene)", "Alchilare Friedel-Crafts: benzen + clorometan (toluen)"),
        ("alk_et", "C6H6", "l", "C2H5Cl", "g", "C6H5C2H5", "l", Some("HCl"), "Friedel-Crafts ethylation of benzene (to ethylbenzene)", "Alchilare Friedel-Crafts: benzen + cloroetan (etilbenzen)"),
        ("alk_ipr", "C6H6", "l", "C3H7Cl", "l", "C9H12", "l", Some("HCl"), "Friedel-Crafts isopropylation of benzene (to cumene)", "Alchilare Friedel-Crafts: benzen + cloropropan (cumen)"),
        ("alk_tbu", "C6H6", "l", "(CH3)3CCl", "l", "C6H5C(CH3)3", "l", Some("HCl"), "Friedel-Crafts tert-butylation of benzene", "Alchilare Friedel-Crafts: benzen + clorură de tert-butil"),
        ("alk_c2h4", "C6H6", "l", "C2H4", "g", "C6H5C2H5", "l", None, "Industrial alkylation of benzene with ethene (ethylbenzene)", "Alchilarea industrială a benzenului cu etenă (etilbenzen)"),
        ("alk_c3h6", "C6H6", "l", "C3H6", "g", "C9H12", "l", None, "Industrial alkylation of benzene with propene (cumene process)", "Alchilarea industrială a benzenului cu propenă (procedeul cumen)"),
        ("acyl_benz_ac", "C6H6", "l", "CH3COCl", "l", "C6H5COCH3", "l", Some("HCl"), "Friedel-Crafts acetylation of benzene (acetophenone)", "Acilare Friedel-Crafts: benzen + clorură de acetil (acetofenonă)"),
        ("acyl_benz_pr", "C6H6", "l", "C2H5COCl", "l", "C6H5COC2H5", "l", Some("HCl"), "Friedel-Crafts propionylation of benzene (propiophenone)", "Acilare Friedel-Crafts: benzen + clorură de propionil (propiofenonă)"),
        ("acyl_benz_bz", "C6H6", "l", "C6H5COCl", "l", "(C6H5)2CO", "s", Some("HCl"), "Friedel-Crafts benzoylation of benzene (benzophenone)", "Acilare Friedel-Crafts: benzen + clorură de benzoil (benzofenonă)"),
        ("acyl_tol_ac", "C7H8", "l", "CH3COCl", "l", "CH3C6H4COCH3", "l", Some("HCl"), "Friedel-Crafts acetylation of toluene (4-methylacetophenone)", "Acilare Friedel-Crafts a toluenului (4-metilacetofenonă)"),
        ("acyl_anis_ac", "C6H5OCH3", "l", "CH3COCl", "l", "CH3OC6H4COCH3", "s", Some("HCl"), "Friedel-Crafts acetylation of anisole (4-methoxyacetophenone)", "Acilare Friedel-Crafts a anisolului (4-metoxiacetofenonă)"),
        ("acyl_clb_ac", "C6H5Cl", "l", "CH3COCl", "l", "ClC6H4COCH3", "l", Some("HCl"), "Friedel-Crafts acetylation of chlorobenzene", "Acilare Friedel-Crafts a clorobenzenului"),
        ("acyl_naph_ac", "C10H8", "s", "CH3COCl", "l", "C10H7COCH3", "l", Some("HCl"), "Friedel-Crafts acetylation of naphthalene", "Acilare Friedel-Crafts a naftalinei"),
    ];
    for &(slug, sub, ph1, rgt, ph2, prod, ph3, byproduct, en, ro) in FC_RXNS {
        let mut prods = vec![sp(prod, ph3)];
        let (c_en, c_ro, o_en, o_ro) = if let Some(hcl) = byproduct {
            prods.push(sp(hcl, "g"));
            (
                "0-60 C, anhydrous AlCl3 catalyst, dry solvent, fume hood",
                "0-60 C, catalizator AlCl3 anhidru, solvent uscat, nișă",
                "Electrophilic substitution evolves steamy HCl fumes and yields clean alkylated/acylated arene after quench.",
                "Substituția electrofilă degajă vapori de HCl și formează arena alchilată/acilată curată.",
            )
        } else {
            (
                "160-250 C, acidic zeolite / H3PO4 catalyst",
                "160-250 C, catalizator zeolit acid / H3PO4",
                "100% atom-economical industrial Friedel-Crafts addition of alkene to benzene.",
                "Adiție Friedel-Crafts industrială cu economie atomică 100% a alchenei la benzen.",
            )
        };
        b.push(
            &format!("fc_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp(rgt, ph2)],
            prods,
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            o_en.to_owned(),
            o_ro.to_owned(),
        );
    }
}

fn gen_hydration_dehydration_ethers_acyl_oxidations(b: &mut Builder) {
    // 1. Alkene, alkyne (Kucherov), epoxide & nitrile hydrations
    const HYDRATIONS: &[(&str, &str, &str, &str, &str, bool, &str, &str, &str, &str)] = &[
        ("c2h4", "C2H4", "g", "C2H5OH", "g", true, "Ethene hydration to ethanol (industrial)", "Hidratarea etenei la etanol (industrial)", "300 C, 65 atm, H3PO4 on SiO2", "300 C, 65 atm, H3PO4 pe SiO2"),
        ("c3h6", "C3H6", "g", "(CH3)2CHOH", "l", true, "Markovnikov hydration of propene to isopropanol", "Hidratarea Markovnikov a propenei la izopropanol", "180-250 C, H3PO4/WO3 catalyst", "180-250 C, catalizator H3PO4/WO3"),
        ("c4h8", "C4H8", "g", "CH3CH(OH)C2H5", "l", true, "Markovnikov hydration of 1-butene to 2-butanol", "Hidratarea Markovnikov a 1-butenei la 2-butanol", "100-150 C, aqueous H2SO4 catalyst", "100-150 C, catalizator H2SO4 apos"),
        ("isobutene", "(CH3)2CCH2", "g", "(CH3)3COH", "l", true, "Acid-catalyzed hydration of isobutene to tert-butanol", "Hidratarea acidă a izobutenei la tert-butanol", "40-60 C, dilute H2SO4 / ion-exchange resin", "40-60 C, H2SO4 diluat / rășină schimbătoare"),
        ("c5h10", "C5H10", "l", "CH3CH(OH)C3H7", "l", true, "Markovnikov hydration of 1-pentene to 2-pentanol", "Hidratarea Markovnikov a 1-pentenei la 2-pentanol", "Acidic aqueous catalyst, warming", "Catalizator acid apos, încălzire"),
        ("c6h12", "C6H12", "l", "CH3CH(OH)C4H9", "l", true, "Markovnikov hydration of 1-hexene to 2-hexanol", "Hidratarea Markovnikov a 1-hexenei la 2-hexanol", "Acidic aqueous catalyst, warming", "Catalizator acid apos, încălzire"),
        ("c7h14", "C7H14", "l", "CH3CH(OH)C5H11", "l", true, "Markovnikov hydration of 1-heptene to 2-heptanol", "Hidratarea Markovnikov a 1-heptenei la 2-heptanol", "Acidic aqueous catalyst, warming", "Catalizator acid apos, încălzire"),
        ("c8h16", "C8H16", "l", "CH3CH(OH)C6H13", "l", true, "Markovnikov hydration of 1-octene to 2-octanol", "Hidratarea Markovnikov a 1-octenei la 2-octanol", "Acidic aqueous catalyst, warming", "Catalizator acid apos, încălzire"),
        ("styrene", "C6H5CHCH2", "l", "C6H5CH(OH)CH3", "l", true, "Markovnikov hydration of styrene to 1-phenylethanol", "Hidratarea Markovnikov a stirenului la 1-feniletanol", "Aqueous H2SO4 catalyst, mild warming", "Catalizator H2SO4 apos, încălzire ușoară"),
        ("c2h2_kuch", "C2H2", "g", "CH3CHO", "l", false, "Kucherov hydration of acetylene to acetaldehyde", "Hidratarea Kucerov a acetilenei la acetaldehidă", "70-85 C, aqueous H2SO4 / HgSO4 catalyst", "70-85 C, catalizator H2SO4 / HgSO4 apos"),
        ("c3h4_kuch", "C3H4", "g", "CH3COCH3", "l", false, "Kucherov hydration of propyne to acetone", "Hidratarea Kucerov a propinei la acetonă", "60-80 C, aqueous H2SO4 / HgSO4 catalyst", "60-80 C, catalizator H2SO4 / HgSO4 apos"),
        ("c4h6_kuch", "C4H6", "g", "CH3COC2H5", "l", false, "Kucherov hydration of 1-butyne to butanone (MEK)", "Hidratarea Kucerov a 1-butinei la butanonă (MEK)", "60-80 C, aqueous H2SO4 / HgSO4 catalyst", "60-80 C, catalizator H2SO4 / HgSO4 apos"),
        ("c5h8_kuch", "C5H8", "l", "CH3COC3H7", "l", false, "Kucherov hydration of 1-pentyne to 2-pentanone", "Hidratarea Kucerov a 1-pentinei la 2-pentanonă", "60-80 C, aqueous H2SO4 / HgSO4 catalyst", "60-80 C, catalizator H2SO4 / HgSO4 apos"),
        ("c6h10_kuch", "C6H10", "l", "CH3COC4H9", "l", false, "Kucherov hydration of 1-hexyne to 2-hexanone", "Hidratarea Kucerov a 1-hexinei la 2-hexanonă", "60-80 C, aqueous H2SO4 / HgSO4 catalyst", "60-80 C, catalizator H2SO4 / HgSO4 apos"),
        ("phcch_kuch", "C6H5CCH", "l", "C6H5COCH3", "l", false, "Kucherov hydration of phenylacetylene to acetophenone", "Hidratarea Kucerov a fenilacetilenei la acetofenonă", "60-80 C, aqueous H2SO4 / HgSO4 catalyst", "60-80 C, catalizator H2SO4 / HgSO4 apos"),
        ("eo_eg", "C2H4O", "g", "C2H6O2", "l", false, "Hydration of ethylene oxide to ethylene glycol", "Hidratarea oxidului de etilenă la etilenglicol", "150-200 C, 15 atm (or dilute acid at 60 C)", "150-200 C, 15 atm (sau acid diluat la 60 C)"),
        ("po_pg", "C3H6O", "l", "C3H8O2", "l", false, "Hydration of propylene oxide to propylene glycol", "Hidratarea oxidului de propilenă la propilenglicol", "120-180 C, excess H2O, pressurized", "120-180 C, exces de H2O, sub presiune"),
        ("ch3cn_am", "CH3CN", "l", "CH3CONH2", "s", false, "Partial hydration of acetonitrile to acetamide", "Hidratarea parțială a acetonitrilului la acetamidă", "80 C, H2SO4 or Cu/nitrile hydratase", "80 C, H2SO4 sau catalizator Cu/nitril-hidratază"),
        ("c2h5cn_am", "C2H5CN", "l", "C2H5CONH2", "s", false, "Partial hydration of propionitrile to propionamide", "Hidratarea parțială a propionitrilului la propionamidă", "80 C, catalytic acid or Cu", "80 C, catalizator acid sau Cu"),
        ("acr_am", "C2H3CN", "l", "C2H3CONH2", "s", false, "Catalytic hydration of acrylonitrile to acrylamide", "Hidratarea catalitică a acrilonitrilului la acrilamidă", "70-100 C, Raney Cu or nitrile hydratase", "70-100 C, Cu Raney sau nitril-hidratază"),
        ("phcn_am", "C6H5CN", "l", "C6H5CONH2", "s", false, "Partial hydration of benzonitrile to benzamide", "Hidratarea parțială a benzonitrilului la benzamidă", "80 C, alkaline H2O2 or MnO2 catalyst", "80 C, H2O2 alcalin sau catalizator MnO2"),
    ];
    for &(slug, sub, ph1, prod, ph2, rev, en, ro, c_en, c_ro) in HYDRATIONS {
        let w_ph = if slug == "c2h4" { "g" } else { "l" };
        b.push(
            &format!("hydr_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp("H2O", w_ph)],
            vec![sp(prod, ph2)],
            rev,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            "Water adds cleanly across the unsaturated bond or strained ring yielding the oxygenated product.".to_owned(),
            "Apa se adiționează curat la legătura nesaturată sau ciclul tensionat formând produsul oxigenat.".to_owned(),
        );
    }

    // Complete nitrile hydrolysis to carboxylic acid + NH3
    for &(slug, nit, acid, ph_a, en, ro) in &[
        ("ch3cn", "CH3CN", "CH3COOH", "l", "Complete hydrolysis of acetonitrile to acetic acid", "Hidroliza completă a acetonitrilului la acid acetic"),
        ("c2h5cn", "C2H5CN", "C2H5COOH", "l", "Complete hydrolysis of propionitrile to propionic acid", "Hidroliza completă a propionitrilului la acid propionic"),
        ("c3h7cn", "C3H7CN", "C3H7COOH", "l", "Complete hydrolysis of butyronitrile to butyric acid", "Hidroliza completă a butironitrilului la acid butiric"),
        ("phcn", "C6H5CN", "C6H5COOH", "s", "Complete hydrolysis of benzonitrile to benzoic acid", "Hidroliza completă a benzonitrilului la acid benzoic"),
        ("hcn", "HCN", "HCOOH", "l", "Complete hydrolysis of hydrogen cyanide to formic acid", "Hidroliza completă a acidului cianhidric la acid formic"),
    ] {
        b.push(
            &format!("nit_hyd_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(nit, if slug == "hcn" { "g" } else { "l" }), sp("H2O", "l")],
            vec![sp(acid, ph_a), sp("NH3", "g")],
            false,
            "Reflux, aqueous acid or base catalyst (stoichiometric hydrolysis)".to_owned(),
            "Reflux, catalizator acid sau bazic apos (hidroliză stoechiometrică)".to_owned(),
            None,
            "Exhaustive hydrolysis cleaves the C≡N triple bond into the carboxylic acid and ammonia.".to_owned(),
            "Hidroliza completă scindează tripla legătură C≡N în acid carboxilic și amoniac.".to_owned(),
        );
    }

    // 2. Alcohol intramolecular dehydration to alkenes (C2–C12 primary + secondary/tertiary/cyclic)
    const DEHYD_ALKENE: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("c2h5oh", "C2H5OH", "l", "C2H4", "g", "ethanol", "etanolului", "ethene", "etenă"),
        ("c3h7oh", "C3H7OH", "l", "C3H6", "g", "1-propanol", "1-propanolului", "propene", "propenă"),
        ("ipr_oh", "(CH3)2CHOH", "l", "C3H6", "g", "isopropanol", "izopropanolului", "propene", "propenă"),
        ("c4h9oh", "C4H9OH", "l", "C4H8", "g", "1-butanol", "1-butanolului", "1-butene", "1-butenă"),
        ("sbu_oh", "CH3CH(OH)C2H5", "l", "C4H8", "g", "2-butanol", "2-butanolului", "butene", "butenă"),
        ("tbu_oh", "(CH3)3COH", "l", "(CH3)2CCH2", "g", "tert-butanol", "tert-butanolului", "isobutene", "izobutenă"),
        ("c5h11oh", "C5H11OH", "l", "C5H10", "l", "1-pentanol", "1-pentanolului", "1-pentene", "1-pentenă"),
        ("c6h13oh", "C6H13OH", "l", "C6H12", "l", "1-hexanol", "1-hexanolului", "1-hexene", "1-hexenă"),
        ("c7h15oh", "C7H15OH", "l", "C7H14", "l", "1-heptanol", "1-heptanolului", "1-heptene", "1-heptenă"),
        ("c8h17oh", "C8H17OH", "l", "C8H16", "l", "1-octanol", "1-octanolului", "1-octene", "1-octenă"),
        ("c9h19oh", "C9H19OH", "l", "C9H18", "l", "1-nonanol", "1-nonanolului", "1-nonene", "1-nonenă"),
        ("c10h21oh", "C10H21OH", "l", "C10H20", "l", "1-decanol", "1-decanolului", "1-decene", "1-decenă"),
        ("c11h23oh", "C11H23OH", "l", "C11H22", "l", "1-undecanol", "1-undecanolului", "1-undecene", "1-undecenă"),
        ("c12h25oh", "C12H25OH", "s", "C12H24", "l", "1-dodecanol", "1-dodecanolului", "1-dodecene", "1-dodecenă"),
        ("cyp_oh", "C5H9OH", "l", "C5H8", "l", "cyclopentanol", "ciclopentanolului", "cyclopentene", "ciclopentenă"),
        ("cyh_oh", "C6H11OH", "l", "C6H10", "l", "cyclohexanol", "ciclohexanolului", "cyclohexene", "ciclohexenă"),
    ];
    for &(slug, alc, ph1, ene, ph2, en, ro_gen, p_en, p_ro) in DEHYD_ALKENE {
        let (c_en, c_ro) = if slug == "tbu_oh" {
            ("60-85 C, dilute H2SO4 or H3PO4 (facile E1 elimination)", "60-85 C, H2SO4 sau H3PO4 diluat (eliminare E1 ușoară)")
        } else {
            ("170-350 C, conc. H2SO4, H3PO4, or Al2O3 catalyst", "170-350 C, catalizator H2SO4 conc., H3PO4 sau Al2O3")
        };
        b.push(
            &format!("dehyd_ene_{slug}"),
            format!("Intramolecular dehydration of {en} to {p_en}"),
            format!("Deshidratarea intramoleculară a {ro_gen} la {p_ro}"),
            Organic,
            vec![sp(alc, ph1)],
            vec![sp(ene, ph2), sp("H2O", "g")],
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            format!("Endothermic beta-elimination removes water and distills off unsaturated {p_en}."),
            format!("Beta-eliminarea endotermă îndepărtează apa și eliberează alchena nesaturată {p_ro}."),
        );
    }

    // 3. Alcohol intermolecular dehydration to ethers + cyclodehydration + Williamson ether synthesis
    const DEHYD_ETHER: &[(&str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("me", "CH3OH", "(CH3)2O", "g", "methanol", "metanolului", "dimethyl ether", "dimetil-eter"),
        ("et", "C2H5OH", "(C2H5)2O", "l", "ethanol", "etanolului", "diethyl ether", "dietil-eter"),
        ("pr", "C3H7OH", "(C3H7)2O", "l", "1-propanol", "1-propanolului", "dipropyl ether", "dipropil-eter"),
        ("ipr", "(CH3)2CHOH", "((CH3)2CH)2O", "l", "isopropanol", "izopropanolului", "diisopropyl ether", "diizopropil-eter"),
        ("bu", "C4H9OH", "(C4H9)2O", "l", "1-butanol", "1-butanolului", "dibutyl ether", "dibutil-eter"),
        ("pe", "C5H11OH", "(C5H11)2O", "l", "1-pentanol", "1-pentanolului", "dipentyl ether", "dipentil-eter"),
        ("hx", "C6H13OH", "(C6H13)2O", "l", "1-hexanol", "1-hexanolului", "dihexyl ether", "dihexil-eter"),
        ("oc", "C8H17OH", "(C8H17)2O", "l", "1-octanol", "1-octanolului", "dioctyl ether", "dioctil-eter"),
        ("bn", "C6H5CH2OH", "(C6H5CH2)2O", "l", "benzyl alcohol", "alcoolului benzilic", "dibenzyl ether", "dibenzil-eter"),
        ("bd14", "C4H10O2", "C4H8O", "l", "1,4-butanediol", "1,4-butandiolului", "tetrahydrofuran (THF)", "tetrahidrofuran (THF)"),
        ("pd15", "C5H12O2", "C5H10O", "l", "1,5-pentanediol", "1,5-pentandiolului", "tetrahydropyran (THP)", "tetrahidropiran (THP)"),
    ];
    for &(slug, alc, eth, ph2, en, ro_gen, p_en, p_ro) in DEHYD_ETHER {
        b.push(
            &format!("dehyd_eth_{slug}"),
            format!("Dehydration of {en} to {p_en}"),
            format!("Deshidratarea {ro_gen} la {p_ro}"),
            Organic,
            vec![sp(alc, "l")],
            vec![sp(eth, ph2), sp("H2O", "l")],
            false,
            "130-145 C, conc. H2SO4 or gamma-Al2O3 catalyst".to_owned(),
            "130-145 C, catalizator H2SO4 conc. sau gama-Al2O3".to_owned(),
            None,
            format!("Controlled lower-temperature condensation yields volatile {p_en} and water."),
            format!("Condensarea la temperatură moderată produce eterul volatil {p_ro} și apă."),
        );
    }

    // Williamson ether synthesis
    const WILLIAMSON: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("meona_etbr", "CH3ONa", "C2H5Br", "l", "CH3OC2H5", "g", "NaBr", "Williamson synthesis of ethyl methyl ether", "Sinteza Williamson a etil-metil-eterului"),
        ("etona_mei", "C2H5ONa", "CH3I", "l", "CH3OC2H5", "g", "NaI", "Williamson synthesis of ethyl methyl ether (from ethoxide + MeI)", "Sinteza Williamson a etil-metil-eterului (etoxid + MeI)"),
        ("etona_etbr", "C2H5ONa", "C2H5Br", "l", "(C2H5)2O", "l", "NaBr", "Williamson synthesis of diethyl ether", "Sinteza Williamson a dietil-eterului"),
        ("etona_prbr", "C2H5ONa", "C3H7Br", "l", "C2H5OC3H7", "l", "NaBr", "Williamson synthesis of ethyl propyl ether", "Sinteza Williamson a etil-propil-eterului"),
        ("etona_bubr", "C2H5ONa", "C4H9Br", "l", "C2H5OC4H9", "l", "NaBr", "Williamson synthesis of butyl ethyl ether", "Sinteza Williamson a butil-etil-eterului"),
        ("phona_mei", "C6H5ONa", "CH3I", "l", "C6H5OCH3", "l", "NaI", "Williamson synthesis of anisole (methoxybenzene)", "Sinteza Williamson a anisolului (metoxibenzenului)"),
        ("phona_etbr", "C6H5ONa", "C2H5Br", "l", "C6H5OC2H5", "l", "NaBr", "Williamson synthesis of phenetole (ethoxybenzene)", "Sinteza Williamson a fenetolului (etoxibenzenului)"),
        ("tbuok_mei", "(CH3)3COK", "CH3I", "l", "CH3OC(CH3)3", "l", "KI", "Williamson synthesis of MTBE (from potassium tert-butoxide)", "Sinteza Williamson a MTBE (din tert-butoxid de potasiu)"),
    ];
    for &(slug, alkox, rx, rx_ph, eth, eth_ph, salt, en, ro) in WILLIAMSON {
        b.push(
            &format!("will_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(alkox, "s"), sp(rx, rx_ph)],
            vec![sp(eth, eth_ph), sp(salt, "s")],
            false,
            "Reflux in anhydrous alcohol/THF (SN2 displacement)".to_owned(),
            "Reflux în alcool anhidru/THF (substituție SN2)".to_owned(),
            None,
            format!("Clean SN2 alkoxide attack precipitates white {salt} leaving the pure ether in solution."),
            format!("Atacul SN2 al alcoxidului precipită {salt} alb lăsând eterul pur în soluție."),
        );
    }

    // 4. Acyl chloride formation (RCOOH + SOCl2 and PCl5), then ester & amide syntheses
    const ACYL_SPECS: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("ac", "CH3COOH", "CH3CO", "l", "acetic acid", "acidului acetic", "acetyl", "acetil", "acetate"),
        ("pr", "C2H5COOH", "C2H5CO", "l", "propionic acid", "acidului propionic", "propionyl", "propionil", "propionate"),
        ("bu", "C3H7COOH", "C3H7CO", "l", "butyric acid", "acidului butiric", "butyryl", "butiril", "butyrate"),
        ("va", "C4H9COOH", "C4H9CO", "l", "valeric acid", "acidului valeric", "valeryl", "valeril", "valerate"),
        ("hx", "C5H11COOH", "C5H11CO", "l", "hexanoic acid", "acidului hexanoic", "hexanoyl", "hexanoil", "hexanoate"),
        ("oc", "C7H15COOH", "C7H15CO", "l", "octanoic acid", "acidului octanoic", "octanoyl", "octanoil", "octanoate"),
        ("dc", "C9H19COOH", "C9H19CO", "s", "decanoic acid", "acidului decanoic", "decanoyl", "decanoil", "decanoate"),
        ("la", "C11H23COOH", "C11H23CO", "s", "lauric acid", "acidului lauric", "lauroyl", "lauroil", "laurate"),
        ("pa", "C15H31COOH", "C15H31CO", "s", "palmitic acid", "acidului palmitic", "palmitoyl", "palmitoil", "palmitate"),
        ("st", "C17H35COOH", "C17H35CO", "s", "stearic acid", "acidului stearic", "stearoyl", "stearoil", "stearate"),
        ("bz", "C6H5COOH", "C6H5CO", "s", "benzoic acid", "acidului benzoic", "benzoyl", "benzoil", "benzoate"),
        ("ar", "C2H3COOH", "C2H3CO", "l", "acrylic acid", "acidului acrilic", "acryloyl", "acriloil", "acrylate"),
        ("pa2", "C6H5CH2COOH", "C6H5CH2CO", "s", "phenylacetic acid", "acidului fenilacetic", "phenylacetyl", "fenilacetil", "phenylacetate"),
        ("tl", "CH3C6H4COOH", "CH3C6H4CO", "s", "p-toluic acid", "acidului p-toluic", "p-toluoyl", "p-toluoil", "p-toluate"),
    ];
    for &(slug, acid, rco, a_ph, en_a, ro_a, en_yl, ro_yl, _) in ACYL_SPECS {
        b.push(
            &format!("socl2_{slug}"),
            format!("Acyl chloride synthesis: {en_a} + SOCl2 ({en_yl} chloride)"),
            format!("Clorurarea {ro_a} cu SOCl2 (clorură de {ro_yl})"),
            Organic,
            vec![sp(acid, a_ph), sp("SOCl2", "l")],
            vec![sp(format!("{rco}Cl"), "l"), sp("SO2", "g"), sp("HCl", "g")],
            false,
            "Reflux, catalytic DMF, anhydrous, fume hood".to_owned(),
            "Reflux, DMF catalitic, mediu anhidru, nișă".to_owned(),
            None,
            format!("Vigorous gas evolution of SO2 and HCl leaves pure fuming {en_yl} chloride."),
            format!("Degajare viguroasă de SO2 și HCl lăsând clorură de {ro_yl} pură și fumegândă."),
        );
        if matches!(slug, "ac" | "pr" | "bu" | "va" | "hx" | "bz") {
            b.push(
                &format!("pcl5_{slug}"),
                format!("Acyl chloride synthesis: {en_a} + PCl5 ({en_yl} chloride)"),
                format!("Sinteza clorurii de {ro_yl} cu PCl5"),
                Organic,
                vec![sp(acid, a_ph), sp("PCl5", "s")],
                vec![sp(format!("{rco}Cl"), "l"), sp("POCl3", "l"), sp("HCl", "g")],
                false,
                "Gentle warming, anhydrous, fume hood".to_owned(),
                "Încălzire ușoară, mediu anhidru, nișă".to_owned(),
                None,
                format!("Solid PCl5 liquefies with sharp HCl fumes yielding {en_yl} chloride and POCl3."),
                format!("PCl5 solid se lichefiază cu vapori acizi de HCl formând clorură de {ro_yl} și POCl3."),
            );
        }
    }

    // Acyl chloride + Alcohol -> Ester + HCl (6 acyl chlorides x 6 alcohols = 36)
    const ACYL_CORE: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("ac", "CH3CO", "acetyl", "acetil", "acetate", "acetat"),
        ("pr", "C2H5CO", "propionyl", "propionil", "propionate", "propionat"),
        ("bu", "C3H7CO", "butyryl", "butiril", "butyrate", "butirat"),
        ("va", "C4H9CO", "valeryl", "valeril", "valerate", "valerat"),
        ("hx", "C5H11CO", "hexanoyl", "hexanoil", "hexanoate", "hexanoat"),
        ("bz", "C6H5CO", "benzoyl", "benzoil", "benzoate", "benzoat"),
    ];
    const ACYL_ALCS: &[(&str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("me", "CH3OH", "CH3", "l", "methanol", "metanol", "methyl", "metil"),
        ("et", "C2H5OH", "C2H5", "l", "ethanol", "etanol", "ethyl", "etil"),
        ("pr", "C3H7OH", "C3H7", "l", "1-propanol", "1-propanol", "propyl", "propil"),
        ("bu", "C4H9OH", "C4H9", "l", "1-butanol", "1-butanol", "butyl", "butil"),
        ("ph", "C6H5OH", "C6H5", "s", "phenol", "fenol", "phenyl", "fenil"),
        ("bn", "C6H5CH2OH", "CH2C6H5", "l", "benzyl alcohol", "alcool benzilic", "benzyl", "benzil"),
    ];
    for &(aslug, rco, a_en, a_ro, ate_en, ate_ro) in ACYL_CORE {
        for &(lslug, alc, r, l_ph, alc_en, alc_ro, yl_en, yl_ro) in ACYL_ALCS {
            b.push(
                &format!("acest_{aslug}_{lslug}"),
                format!("Ester synthesis: {a_en} chloride + {alc_en} ({yl_en} {ate_en})"),
                format!("Sinteza esterului: clorură de {a_ro} + {alc_ro} ({ate_ro} de {yl_ro})"),
                Organic,
                vec![sp(format!("{rco}Cl"), "l"), sp(alc, l_ph)],
                vec![sp(format!("{rco}O{r}"), "l"), sp("HCl", "g")],
                false,
                "0-25 C, pyridine or Et3N scavenger, anhydrous, fume hood".to_owned(),
                "0-25 C, piridină sau Et3N, mediu anhidru, nișă".to_owned(),
                None,
                format!("Rapid irreversible acylation forms fragrant {yl_en} {ate_en} and HCl fumes."),
                format!("Acilarea rapidă ireversibilă formează {ate_ro} de {yl_ro} parfumat și vapori de HCl."),
            );
        }
    }

    // Acyl chloride + Ammonia/Amines -> Amide + HCl (6 acyl chlorides x 6 amines = 36)
    const ACYL_AMINES: &[(&str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("nh3", "NH3", "g", "NH2", "ammonia", "amoniac", "primary amide", "amidă primară"),
        ("me", "CH3NH2", "g", "NHCH3", "methylamine", "metilamină", "N-methyl amide", "N-metilamidă"),
        ("et", "C2H5NH2", "g", "NHC2H5", "ethylamine", "etilamină", "N-ethyl amide", "N-etilamidă"),
        ("dme", "(CH3)2NH", "g", "N(CH3)2", "dimethylamine", "dimetilamină", "N,N-dimethyl amide", "N,N-dimetilamidă"),
        ("det", "(C2H5)2NH", "l", "N(C2H5)2", "diethylamine", "dietilamină", "N,N-diethyl amide", "N,N-dietilamidă"),
        ("ph", "C6H5NH2", "l", "NHC6H5", "aniline", "anilină", "anilide", "anilidă"),
    ];
    for &(aslug, rco, a_en, a_ro, _, _) in ACYL_CORE {
        for &(nslug, am, am_ph, nr, am_en, am_ro, kind_en, kind_ro) in ACYL_AMINES {
            let prod_ph = if nslug == "nh3" || nslug == "ph" || aslug == "bz" { "s" } else { "l" };
            b.push(
                &format!("acam_{aslug}_{nslug}"),
                format!("Amide synthesis (Schotten-Baumann): {a_en} chloride + {am_en}"),
                format!("Sinteza amidei (Schotten-Baumann): clorură de {a_ro} + {am_ro}"),
                Organic,
                vec![sp(format!("{rco}Cl"), "l"), sp(am, am_ph)],
                vec![sp(format!("{rco}{nr}"), prod_ph), sp("HCl", "g")],
                false,
                "0-20 C, base scavenger (Schotten-Baumann), fume hood".to_owned(),
                "0-20 C, bază acceptoare de acid (Schotten-Baumann), nișă".to_owned(),
                None,
                format!("Vigorous exothermic acylation yields the {kind_en} cleanly."),
                format!("Acilarea exotermă viguroasă formează curat produsul ({kind_ro})."),
            );
        }
    }

    // Acetic anhydride acetylations (acetaminophen, acetanilide, esters) + aspirin via acetyl chloride
    b.push(
        "accl_aspirin",
        "Aspirin synthesis (salicylic acid + acetyl chloride)",
        "Sinteza aspirinei (acid salicilic + clorură de acetil)",
        Organic,
        vec![sp("HOC6H4COOH", "s"), sp("CH3COCl", "l")],
        vec![sp("C9H8O4", "s"), sp("HCl", "g")],
        false,
        "25-50 C, catalytic pyridine, dry solvent, fume hood",
        "25-50 C, piridină catalitică, solvent uscat, nișă",
        None,
        "Exothermic phenolic acetylation evolves HCl gas and crystallizes pure white acetylsalicylic acid.",
        "Acetilarea fenolică exotermă degajă HCl gazos și cristalizează acid acetilsalicilic alb pur.",
    );
    const ANHYDRIDE_ACET: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("paracetamol", "HOC6H4NH2", "s", "C8H9NO2", "s", "Paracetamol synthesis (4-aminophenol + acetic anhydride)", "Sinteza paracetamolului (4-aminofenol + anhidridă acetică)", "50-60 C, aqueous/acetic medium", "50-60 C, mediu apos/acetic"),
        ("acetanilide", "C6H5NH2", "l", "CH3CONHC6H5", "s", "Acetanilide synthesis (aniline + acetic anhydride)", "Sinteza acetanilidei (anilină + anhidridă acetică)", "Room temp to 60 C, rapid crystallization", "Temp. camerei până la 60 C, cristalizare rapidă"),
        ("ph_acet", "C6H5OH", "s", "CH3COOC6H5", "l", "Acetylation of phenol with acetic anhydride", "Acetilarea fenolului cu anhidridă acetică", "Warm, aqueous NaOH or pyridine catalyst", "Cald, NaOH apos sau catalizator piridină"),
        ("me_acet", "CH3OH", "l", "CH3COOCH3", "l", "Acetylation of methanol with acetic anhydride", "Acetilarea metanolului cu anhidridă acetică", "Gentle warming, catalytic acid", "Încălzire ușoară, catalizator acid"),
        ("et_acet", "C2H5OH", "l", "CH3COOC2H5", "l", "Acetylation of ethanol with acetic anhydride", "Acetilarea etanolului cu anhidridă acetică", "Gentle warming, catalytic acid", "Încălzire ușoară, catalizator acid"),
        ("bu_acet", "C4H9OH", "l", "CH3COOC4H9", "l", "Acetylation of 1-butanol with acetic anhydride", "Acetilarea 1-butanolului cu anhidridă acetică", "Warming, catalytic pyridine or H2SO4", "Încălzire, catalizator piridină sau H2SO4"),
        ("bn_acet", "C6H5CH2OH", "l", "CH3COOCH2C6H5", "l", "Acetylation of benzyl alcohol (jasmine ester)", "Acetilarea alcoolului benzilic (acetat de benzil)", "Warming, catalytic pyridine", "Încălzire, catalizator piridină"),
    ];
    for &(slug, sub, ph1, prod, ph2, en, ro, c_en, c_ro) in ANHYDRIDE_ACET {
        b.push(
            &format!("ac2o_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp("(CH3CO)2O", "l")],
            vec![sp(prod, ph2), sp("CH3COOH", "l")],
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            "Clean exothermic acetylation produces high-purity ester or amide plus acetic acid byproduct.".to_owned(),
            "Acetilarea exotermă curată produce esterul sau amida de puritate ridicată și acid acetic.".to_owned(),
        );
    }

    // 5. Alcohol & Aldehyde Oxidations (CuO, O2, H2O2, Ag2O Tollens, Cu(OH)2 Fehling)
    const PRIM_ALC_OX: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("me", "CH3OH", "HCHO", "g", "HCOOH", "methanol", "metanolului", "formaldehyde", "formaldehidă", "formic acid"),
        ("et", "C2H5OH", "CH3CHO", "l", "CH3COOH", "ethanol", "etanolului", "acetaldehyde", "acetaldehidă", "acetic acid"),
        ("pr", "C3H7OH", "C2H5CHO", "l", "C2H5COOH", "1-propanol", "1-propanolului", "propanal", "propanal", "propionic acid"),
        ("bu", "C4H9OH", "C3H7CHO", "l", "C3H7COOH", "1-butanol", "1-butanolului", "butanal", "butanal", "butyric acid"),
        ("pe", "C5H11OH", "C4H9CHO", "l", "C4H9COOH", "1-pentanol", "1-pentanolului", "pentanal", "pentanal", "valeric acid"),
        ("hx", "C6H13OH", "C5H11CHO", "l", "C5H11COOH", "1-hexanol", "1-hexanolului", "hexanal", "hexanal", "hexanoic acid"),
        ("hp", "C7H15OH", "C6H13CHO", "l", "C6H13COOH", "1-heptanol", "1-heptanolului", "heptanal", "heptanal", "heptanoic acid"),
        ("oc", "C8H17OH", "C7H15CHO", "l", "C7H15COOH", "1-octanol", "1-octanolului", "octanal", "octanal", "octanoic acid"),
        ("bn", "C6H5CH2OH", "C6H5CHO", "l", "C6H5COOH", "benzyl alcohol", "alcoolului benzilic", "benzaldehyde", "benzaldehidă", "benzoic acid"),
    ];
    for &(slug, alc, ald, ald_ph, acid, en, ro_gen, ald_en, ald_ro, ac_en) in PRIM_ALC_OX {
        let ac_ph = if slug == "bn" { "s" } else { "l" };
        let ac_ro = match slug {
            "me" => "acid formic",
            "et" => "acid acetic",
            "pr" => "acid propionic",
            "bu" => "acid butiric",
            "pe" => "acid valeric",
            "hx" => "acid hexanoic",
            "hp" => "acid heptanoic",
            "oc" => "acid octanoic",
            _ => "acid benzoic",
        };
        let ald_ro_gen = match slug {
            "me" => "formaldehidei",
            "et" => "acetaldehidei",
            "bn" => "benzaldehidei",
            _ => match slug {
                "pr" => "propanalului",
                "bu" => "butanalului",
                "pe" => "pentanalului",
                "hx" => "hexanalului",
                "hp" => "heptanalului",
                _ => "octanalului",
            },
        };
        // Primary alcohol + CuO -> Aldehyde + Cu + H2O (classic copper spiral test)
        b.push(
            &format!("ox_cuo_{slug}"),
            format!("Oxidation of {en} with hot CuO (to {ald_en})"),
            format!("Oxidarea {ro_gen} cu CuO fierbinte (la {ald_ro})"),
            Organic,
            vec![sp(alc, "l"), sp("CuO", "s")],
            vec![sp(ald, ald_ph), sp("Cu", "s"), sp("H2O", "g")],
            false,
            "250-300 C, red-hot black CuO wire/powder".to_owned(),
            "250-300 C, sârmă/pulbere de CuO negru incandescent".to_owned(),
            None,
            format!("Black CuO turns shiny salmon-pink metallic Cu as pungent {ald_en} vapor forms."),
            format!("CuO negru devine cupru metalic roz-roșiatic lucios pe măsură ce se formează vapori de {ald_ro}."),
        );
        // Primary alcohol catalytic partial oxidation with O2 -> Aldehyde + H2O (for key C1–C4, Bn)
        if matches!(slug, "me" | "et" | "pr" | "bu" | "bn") {
            b.push(
                &format!("ox_o2_ald_{slug}"),
                format!("Catalytic partial oxidation of {en} to {ald_en}"),
                format!("Oxidarea catalitică parțială a {ro_gen} la {ald_ro}"),
                Organic,
                vec![sp(alc, "l"), sp("O2", "g")],
                vec![sp(ald, ald_ph), sp("H2O", "g")],
                false,
                "300-600 C, Ag or Fe-Mo oxide catalyst (Formox-type)".to_owned(),
                "300-600 C, catalizator Ag sau oxid Fe-Mo".to_owned(),
                None,
                format!("Selective vapor-phase oxidation converts {en} into {ald_en} without over-combustion."),
                format!("Oxidarea selectivă în fază de vapori a {ro_gen} produce {ald_ro} fără ardere completă."),
            );
        }
        // Primary alcohol oxidation with O2 -> Carboxylic acid + H2O (e.g. vinegar)
        if matches!(slug, "me" | "et" | "pr" | "bu" | "pe" | "hx" | "bn") {
            b.push(
                &format!("ox_o2_ac_{slug}"),
                format!("Aerobic oxidation of {en} to {ac_en}"),
                format!("Oxidarea aerobă a {ro_gen} la {ac_ro}"),
                Organic,
                vec![sp(alc, "l"), sp("O2", "g")],
                vec![sp(acid, ac_ph), sp("H2O", "l")],
                false,
                if slug == "et" {
                    "25-35 C, Acetobacter (vinegar fermentation) or Pt catalyst".to_owned()
                } else {
                    "50-100 C, Pt/C or Au-Pd aerobic oxidation catalyst".to_owned()
                },
                if slug == "et" {
                    "25-35 C, Acetobacter (fermentație acetică) sau catalizator Pt".to_owned()
                } else {
                    "50-100 C, catalizator de oxidare aerobă Pt/C sau Au-Pd".to_owned()
                },
                None,
                format!("Complete selective oxidation yields sharp-smelling {ac_en} and water."),
                format!("Oxidarea selectivă completă produce {ac_ro} și apă."),
            );
        }
        // Aldehyde + O2 -> Carboxylic acid (autoxidation / catalytic)
        b.push(
            &format!("ox_ald_o2_{slug}"),
            format!("Oxidation of {ald_en} with O2 to {ac_en}"),
            format!("Oxidarea {ald_ro_gen} cu O2 la {ac_ro}"),
            Organic,
            vec![sp(ald, ald_ph), sp("O2", "g")],
            vec![sp(acid, ac_ph)],
            false,
            "25-80 C, air/O2 (Mn/Co catalyst or radical autoxidation)".to_owned(),
            "25-80 C, aer/O2 (catalizator Mn/Co sau autooxidare radicalică)".to_owned(),
            None,
            format!("100% atom-economical oxygenation converts {ald_en} into {ac_en}."),
            format!("Oxigenarea cu economie atomică 100% a {ald_ro_gen} produce {ac_ro}."),
        );
        // Aldehyde + H2O2 -> Carboxylic acid + H2O (C1–C6, Bn)
        if matches!(slug, "me" | "et" | "pr" | "bu" | "pe" | "hx" | "bn") {
            b.push(
                &format!("ox_ald_h2o2_{slug}"),
                format!("Oxidation of {ald_en} with H2O2 to {ac_en}"),
                format!("Oxidarea {ald_ro_gen} cu H2O2 la {ac_ro}"),
                Organic,
                vec![sp(ald, ald_ph), sp("H2O2", "aq")],
                vec![sp(acid, ac_ph), sp("H2O", "l")],
                false,
                "40-70 C, aqueous H2O2, catalytic SeO2 or Na2WO4".to_owned(),
                "40-70 C, H2O2 apos, catalizator SeO2 sau Na2WO4".to_owned(),
                None,
                format!("Clean green peroxide oxidation converts {ald_en} into {ac_en} with water as sole byproduct."),
                format!("Oxidarea ecologică cu peroxid a {ald_ro_gen} produce {ac_ro}, având doar apa ca produs secundar."),
            );
        }
        // Aldehyde + Ag2O -> Carboxylic acid + 2 Ag (Tollens silver mirror)
        if matches!(slug, "me" | "et" | "pr" | "bu" | "pe" | "hx" | "bn") {
            b.push(
                &format!("ox_tollens_{slug}"),
                format!("Tollens oxidation of {ald_en} with Ag2O (silver mirror)"),
                format!("Oxidarea Tollens a {ald_ro_gen} cu Ag2O (oglinda de argint)"),
                Organic,
                vec![sp(ald, ald_ph), sp("Ag2O", "s")],
                vec![sp(acid, ac_ph), sp("Ag", "s")],
                false,
                "40-60 C, ammoniacal Ag2O (Tollens reagent)".to_owned(),
                "40-60 C, Ag2O amoniacal (reactiv Tollens)".to_owned(),
                None,
                format!("Brilliant reflective metallic silver mirror coats the glass wall as {ald_en} oxidizes to {ac_en}."),
                format!("O oglindă strălucitoare de argint metalic acoperă pereții eprubetei în urma oxidării {ald_ro_gen}."),
            );
        }
        // Aldehyde + 2 Cu(OH)2 -> Carboxylic acid + Cu2O + 2 H2O (Fehling / Benedict)
        if matches!(slug, "me" | "et" | "pr" | "bu" | "pe" | "bn") {
            b.push(
                &format!("ox_fehling_{slug}"),
                format!("Fehling/Benedict oxidation of {ald_en} with Cu(OH)2"),
                format!("Oxidarea Fehling/Benedict a {ald_ro_gen} cu Cu(OH)2"),
                Organic,
                vec![sp(ald, ald_ph), sp("Cu(OH)2", "s")],
                vec![sp(acid, ac_ph), sp("Cu2O", "s"), sp("H2O", "l")],
                false,
                "70-90 C water bath, alkaline Cu(II) reagent".to_owned(),
                "Baie de apă 70-90 C, reactiv alcalin Cu(II)".to_owned(),
                None,
                format!("Deep blue Cu(II) suspension yields a dense brick-red Cu2O precipitate as {ald_en} oxidizes."),
                format!("Suspensia albastră de Cu(II) formează un precipitat dens roșu-cărămiziu de Cu2O."),
            );
        }
    }

    // Secondary alcohols + CuO -> Ketone + Cu + H2O, plus glucose Tollens/Fehling & H2O2 epoxidations/sulfoxidations
    const SEC_ALC_CUO: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("ipr", "(CH3)2CHOH", "CH3COCH3", "isopropanol", "izopropanolului", "acetone / acetonă"),
        ("sbu", "CH3CH(OH)C2H5", "CH3COC2H5", "2-butanol", "2-butanolului", "butanone / butanonă"),
        ("p3", "(C2H5)2CHOH", "C2H5COC2H5", "3-pentanol", "3-pentanolului", "3-pentanone / 3-pentanonă"),
        ("cyp", "C5H9OH", "C5H8O", "cyclopentanol", "ciclopentanolului", "cyclopentanone / ciclopentanonă"),
        ("cyh", "C6H11OH", "C6H10O", "cyclohexanol", "ciclohexanolului", "cyclohexanone / ciclohexanonă"),
        ("phe", "C6H5CH(OH)CH3", "C6H5COCH3", "1-phenylethanol", "1-feniletanolului", "acetophenone / acetofenonă"),
    ];
    for &(slug, alc, ket, en, ro_gen, ket_names) in SEC_ALC_CUO {
        let (k_en, k_ro) = ket_names.split_once(" / ").unwrap();
        b.push(
            &format!("ox_cuo_sec_{slug}"),
            format!("Oxidation of {en} with hot CuO (to {k_en})"),
            format!("Oxidarea {ro_gen} cu CuO fierbinte (la {k_ro})"),
            Organic,
            vec![sp(alc, "l"), sp("CuO", "s")],
            vec![sp(ket, "l"), sp("Cu", "s"), sp("H2O", "g")],
            false,
            "250-300 C, hot black CuO".to_owned(),
            "250-300 C, CuO negru fierbinte".to_owned(),
            None,
            format!("Black CuO reduces to reddish metallic copper while secondary alcohol {en} forms {k_en}."),
            format!("CuO negru se reduce la cupru metalic roșiatic, iar alcoolul secundar formează {k_ro}."),
        );
    }

    // Special oxidations: glucose Tollens/Fehling, acrolein -> acrylic acid, H2O2 alcohol/sulfide/epoxidation
    b.push(
        "ox_tollens_glucose",
        "Tollens silver-mirror oxidation of D-glucose".to_owned(),
        "Oxidarea Tollens a D-glucozei (oglinda de argint)".to_owned(),
        Organic,
        vec![sp("C6H12O6", "aq"), sp("Ag2O", "s")],
        vec![sp("C6H12O7", "aq"), sp("Ag", "s")],
        false,
        "50-60 C, ammoniacal silver oxide (Tollens reagent)".to_owned(),
        "50-60 C, oxid de argint amoniacal (reactiv Tollens)".to_owned(),
        None,
        "Reducing sugar D-glucose deposits a gleaming metallic silver mirror yielding D-gluconic acid.".to_owned(),
        "Zaharul reducător D-glucoză depune o oglindă strălucitoare de argint formând acid D-gluconic.".to_owned(),
    );
    b.push(
        "ox_fehling_glucose",
        "Fehling/Benedict oxidation of D-glucose (reducing sugar test)".to_owned(),
        "Oxidarea Fehling/Benedict a D-glucozei (test zahăr reducător)".to_owned(),
        Organic,
        vec![sp("C6H12O6", "aq"), sp("Cu(OH)2", "s")],
        vec![sp("C6H12O7", "aq"), sp("Cu2O", "s"), sp("H2O", "l")],
        false,
        "80-95 C water bath, alkaline Cu(II) solution".to_owned(),
        "Baie de apă 80-95 C, soluție alcalină de Cu(II)".to_owned(),
        None,
        "Clear royal-blue reagent turns green, yellow, and finally brick-red Cu2O precipitate.".to_owned(),
        "Reactivul albastru intens trece prin verde și galben, precipitând Cu2O roșu-cărămiziu.".to_owned(),
    );
    b.push(
        "ox_acrolein_o2",
        "Catalytic oxidation of acrolein to acrylic acid".to_owned(),
        "Oxidarea catalitică a acroleinei la acid acrilic".to_owned(),
        Organic,
        vec![sp("CH2CHCHO", "g"), sp("O2", "g")],
        vec![sp("C2H3COOH", "g")],
        false,
        "260-300 C, Mo-V mixed-oxide catalyst".to_owned(),
        "260-300 C, catalizator de oxizi micști Mo-V".to_owned(),
        None,
        "Industrial second stage of propene-to-acrylic-acid synthesis with 100% atom economy.".to_owned(),
        "Etapa industrială de sinteză a acidului acrilic cu economie atomică 100%.".to_owned(),
    );
    for &(slug, sub, ph1, prod, ph2, en, ro, c_en, c_ro) in &[
        ("meoh_h2o2", "CH3OH", "l", "HCHO", "g", "Peroxide oxidation of methanol to formaldehyde", "Oxidarea metanolului cu H2O2 la formaldehidă", "60 C, catalytic Fe/TS-1", "60 C, catalizator Fe/TS-1"),
        ("etoh_h2o2", "C2H5OH", "l", "CH3CHO", "l", "Peroxide oxidation of ethanol to acetaldehyde", "Oxidarea etanolului cu H2O2 la acetaldehidă", "60 C, catalytic Fe/TS-1", "60 C, catalizator Fe/TS-1"),
        ("ipr_h2o2", "(CH3)2CHOH", "l", "CH3COCH3", "l", "Peroxide oxidation of isopropanol to acetone", "Oxidarea izopropanolului cu H2O2 la acetonă", "60-80 C, Na2WO4 or TS-1 catalyst", "60-80 C, catalizator Na2WO4 sau TS-1"),
        ("bn_h2o2", "C6H5CH2OH", "l", "C6H5CHO", "l", "Peroxide oxidation of benzyl alcohol to benzaldehyde", "Oxidarea alcoolului benzilic cu H2O2 la benzaldehidă", "70-90 C, catalytic Na2WO4", "70-90 C, catalizator Na2WO4"),
        ("dms_dmso", "(CH3)2S", "l", "(CH3)2SO", "l", "Selective H2O2 oxidation of dimethyl sulfide to DMSO", "Oxidarea selectivă cu H2O2 a dimetilsulfurii la DMSO", "25-40 C, 1 eq aqueous H2O2", "25-40 C, 1 echiv. H2O2 apos"),
        ("dmso_dmso2", "(CH3)2SO", "l", "(CH3)2SO2", "s", "Oxidation of DMSO with H2O2 to dimethyl sulfone (MSM)", "Oxidarea DMSO cu H2O2 la dimetilsulfonă (MSM)", "60-80 C, excess aqueous H2O2", "60-80 C, exces de H2O2 apos"),
        ("c2h4_epox", "C2H4", "g", "C2H4O", "g", "Epoxidation of ethene with hydrogen peroxide", "Epoxidarea etenei cu peroxid de hidrogen", "50 C, TS-1 titanium silicalite catalyst", "50 C, catalizator silicalit de titan TS-1"),
        ("c3h6_hppo", "C3H6", "g", "C3H6O", "l", "HPPO epoxidation of propene to propylene oxide", "Epoxidarea HPPO a propenei la oxid de propilenă", "40-60 C, TS-1 catalyst in methanol", "40-60 C, catalizator TS-1 în metanol"),
    ] {
        b.push(
            &format!("ox_h2o2_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1), sp("H2O2", "aq")],
            vec![sp(prod, ph2), sp("H2O", "l")],
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            "Green hydrogen-peroxide oxidation yields the oxidized organic product with water as sole byproduct.".to_owned(),
            "Oxidarea ecologică cu peroxid de hidrogen formează produsul oxidat având doar apa ca produs secundar.".to_owned(),
        );
    }
    b.push(
        "ox_o2_ipr_acet",
        "Catalytic oxidative dehydrogenation of isopropanol to acetone".to_owned(),
        "Dehidrogenarea oxidativă catalitică a izopropanolului la acetonă".to_owned(),
        Organic,
        vec![sp("(CH3)2CHOH", "l"), sp("O2", "g")],
        vec![sp("CH3COCH3", "l"), sp("H2O", "g")],
        false,
        "350-450 C, Ag or Cu gauze catalyst".to_owned(),
        "350-450 C, catalizator sită Ag sau Cu".to_owned(),
        None,
        "Exothermic catalytic vapor-phase oxidation smoothly yields pure acetone and steam.".to_owned(),
        "Oxidarea catalitică exotermă în fază de vapori produce acetonă pură și abur.".to_owned(),
    );
    b.push(
        "ox_o2_tol_benz",
        "Catalytic air oxidation of toluene to benzoic acid".to_owned(),
        "Oxidarea catalitică cu aer a toluenului la acid benzoic".to_owned(),
        Organic,
        vec![sp("C7H8", "l"), sp("O2", "g")],
        vec![sp("C6H5COOH", "s"), sp("H2O", "l")],
        false,
        "150-165 C, 10 atm, Co/Mn naphthenate catalyst".to_owned(),
        "150-165 C, 10 atm, catalizator naftenat de Co/Mn".to_owned(),
        None,
        "Industrial benzylic oxidation converts liquid toluene into crystalline benzoic acid.".to_owned(),
        "Oxidarea benzilică industrială transformă toluenul lichid în acid benzoic cristalin.".to_owned(),
    );
    b.push(
        "ox_o2_pxyl_pta",
        "Amoco oxidation of p-xylene to terephthalic acid (PET monomer)".to_owned(),
        "Oxidarea Amoco a p-xilenului la acid tereftalic (monomer PET)".to_owned(),
        Organic,
        vec![sp("C8H10", "l"), sp("O2", "g")],
        vec![sp("C6H4(COOH)2", "s"), sp("H2O", "l")],
        false,
        "190-210 C, 15-30 atm, Co/Mn/Br catalyst in AcOH".to_owned(),
        "190-210 C, 15-30 atm, catalizator Co/Mn/Br în AcOH".to_owned(),
        None,
        "White insoluble terephthalic acid precipitates directly as both methyl groups oxidize.".to_owned(),
        "Acidul tereftalic alb insolubil precipită direct pe măsură ce ambele grupări metil se oxidează.".to_owned(),
    );
    b.push(
        "ox_o2_cyh_one",
        "Catalytic air oxidation of cyclohexane to cyclohexanone".to_owned(),
        "Oxidarea catalitică cu aer a ciclohexanului la ciclohexanonă".to_owned(),
        Organic,
        vec![sp("(CH2)6", "l"), sp("O2", "g")],
        vec![sp("C6H10O", "l"), sp("H2O", "l")],
        false,
        "140-160 C, 10 atm, Co catalyst (KA oil process)".to_owned(),
        "140-160 C, 10 atm, catalizator Co (procedeul ulei KA)".to_owned(),
        None,
        "Industrial Nylon-6/6,6 feedstock oxidation converts cyclohexane into cyclohexanone.".to_owned(),
        "Oxidarea industrială pentru nailon transformă ciclohexanul în ciclohexanonă.".to_owned(),
    );
}

fn gen_fermentation_cracking_reforming_industrial_classics(b: &mut Builder) {
    // 1. Fermentations & carbohydrate biotransformations
    const FERM: &[(&str, &[(&str, &str)], &[(&str, &str)], &str, &str, &str, &str, &str, &str)] = &[
        (
            "alc_glucose", &[("C6H12O6", "aq")], &[("C2H5OH", "aq"), ("CO2", "g")],
            "Alcoholic fermentation of D-glucose", "Fermentația alcoolică a D-glucozei",
            "25-35 C, Saccharomyces cerevisiae yeast, anaerobic", "25-35 C, drojdie Saccharomyces cerevisiae, anaerob",
            "Steady CO2 effervescence builds ethanol concentration and fruity fermentation aroma.",
            "Efervescență constantă de CO2, acumulare de etanol și aromă fructată de fermentație.",
        ),
        (
            "alc_sucrose", &[("C12H22O11", "aq"), ("H2O", "l")], &[("C2H5OH", "aq"), ("CO2", "g")],
            "Alcoholic fermentation of sucrose (cane/beet sugar)", "Fermentația alcoolică a zaharozei",
            "25-35 C, yeast invertase + zymase, anaerobic", "25-35 C, invertază și zimază de drojdie, anaerob",
            "Yeast hydrolyzes sucrose and ferments it vigorously with brisk CO2 bubbling.",
            "Drojdia hidrolizează zaharoza și o fermentează viguros cu barbotare intensă de CO2.",
        ),
        (
            "lactic_glucose", &[("C6H12O6", "aq")], &[("CH3CH(OH)COOH", "aq")],
            "Homolactic fermentation of D-glucose", "Fermentația homolactică a D-glucozei",
            "30-42 C, Lactobacillus bacteria, anaerobic", "30-42 C, bacterii Lactobacillus, anaerob",
            "Gas-free anaerobic conversion acidifies milk/broth sharply as lactic acid builds up.",
            "Conversie anaerobă fără degajare de gaz care acidifică puternic mediul cu acid lactic.",
        ),
        (
            "butyric_glucose", &[("C6H12O6", "aq")], &[("C3H7COOH", "aq"), ("CO2", "g"), ("H2", "g")],
            "Butyric acid fermentation of D-glucose", "Fermentația butirică a D-glucozei",
            "35-37 C, Clostridium butyricum, strictly anaerobic", "35-37 C, Clostridium butyricum, strict anaerob",
            "Evolves CO2 and flammable H2 gas while imparting a sharp rancid-butter odor.",
            "Degajă gaze CO2 și H2 inflamabil, dezvoltând un miros pătrunzător de unt rânced.",
        ),
        (
            "biogas_glucose", &[("C6H12O6", "aq")], &[("CH4", "g"), ("CO2", "g")],
            "Methanogenic anaerobic digestion of glucose (biogas)", "Digestia anaerobă metanogenă a glucozei (biogaz)",
            "35-55 C, methanogenic consortium, anaerobic digester", "35-55 C, consorțiu metanogen, digestor anaerob",
            "Produces flammable 50:50 CH4/CO2 biogas mixture continuously.",
            "Produce continuu biogaz inflamabil în raport 50:50 CH4/CO2.",
        ),
        (
            "biogas_acetate", &[("CH3COOH", "aq")], &[("CH4", "g"), ("CO2", "g")],
            "Acetoclastic methanogenesis of acetic acid", "Metanogeneza acetoclastică a acidului acetic",
            "35-37 C, Methanosarcina / Methanosaeta archaea", "35-37 C, arhee Methanosarcina / Methanosaeta",
            "Microbial cleavage of acetate releases equal volumes of methane and CO2.",
            "Scindarea microbiană a acetatului eliberează volume egale de metan și CO2.",
        ),
        (
            "sucrose_inv", &[("C12H22O11", "aq"), ("H2O", "l")], &[("C6H12O6", "aq")],
            "Enzymatic / acid inversion of sucrose to monosaccharides", "Inversia enzimatică / acidă a zaharozei",
            "40-60 C, invertase or dilute HCl/citric acid", "40-60 C, invertază sau HCl/acid citric diluat",
            "Optical rotation flips from positive to negative as sweeter invert sugar forms.",
            "Rotația optică își schimbă semnul pe măsură ce se formează zahărul invertit mai dulce.",
        ),
        (
            "cellulose_hyd", &[("C6H10O5", "s"), ("H2O", "l")], &[("C6H12O6", "aq")],
            "Saccharification (hydrolysis) of cellulose/starch to glucose", "Zaharificarea (hidroliza) celulozei/amidonului la glucoză",
            "50 C cellulase/amylase or 120 C dilute H2SO4", "50 C celulază/amilază sau 120 C H2SO4 diluat",
            "Insoluble polysaccharide breaks down into sweet fermentable D-glucose solution.",
            "Polizaharida insolubilă se scindează într-o soluție dulce fermentescibilă de D-glucoză.",
        ),
        (
            "citric_ferm", &[("C6H12O6", "aq"), ("O2", "g")], &[("C6H8O7", "aq"), ("H2O", "l")],
            "Aerobic citric acid fermentation (Aspergillus niger)", "Fermentația aerobă citrică (Aspergillus niger)",
            "28-32 C, aerated fermenter, Aspergillus niger", "28-32 C, fermentator aerat, Aspergillus niger",
            "Industrial bioprocess yields high-titer sour citric acid broth.",
            "Bioprocesul industrial acumulează acid citric acru în concentrație ridicată.",
        ),
        (
            "gluconic_ferm", &[("C6H12O6", "aq"), ("O2", "g")], &[("C6H12O7", "aq")],
            "Aerobic gluconic acid fermentation (glucose oxidase)", "Fermentația aerobă gluconică (glucozoxidază)",
            "30 C, aerated culture, Aspergillus niger / Gluconobacter", "30 C, cultură aerată, Aspergillus niger / Gluconobacter",
            "Mild enzymatic oxidation selectively oxidizes C1 aldehyde to D-gluconic acid.",
            "Oxidarea enzimatică blândă transformă selectiv glucoza în acid D-gluconic.",
        ),
    ];
    for &(slug, r, p, en, ro, c_en, c_ro, o_en, o_ro) in FERM {
        b.push(
            &format!("ferm_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            r.iter().map(|&(f, ph)| sp(f, ph)).collect(),
            p.iter().map(|&(f, ph)| sp(f, ph)).collect(),
            false,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            o_en.to_owned(),
            o_ro.to_owned(),
        );
    }

    // 2. Thermal & Catalytic Cracking + Catalytic Dehydrogenation / Reforming
    const CRACKING: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("c3_c1_c2", "C3H8", "g", "CH4", "g", "C2H4", "g", "Thermal cracking of propane to methane + ethene", "Cracarea termică a propanului la metan și etenă"),
        ("c4_c1_c3", "C4H10", "g", "CH4", "g", "C3H6", "g", "Thermal cracking of butane to methane + propene", "Cracarea termică a butanului la metan și propenă"),
        ("c4_c2_c2", "C4H10", "g", "C2H6", "g", "C2H4", "g", "Thermal cracking of butane to ethane + ethene", "Cracarea termică a butanului la etan și etenă"),
        ("c5_c2_c3", "C5H12", "l", "C2H6", "g", "C3H6", "g", "Thermal cracking of pentane to ethane + propene", "Cracarea termică a pentanului la etan și propenă"),
        ("c5_c3_c2", "C5H12", "l", "C3H8", "g", "C2H4", "g", "Thermal cracking of pentane to propane + ethene", "Cracarea termică a pentanului la propan și etenă"),
        ("c6_c3_c3", "C6H14", "l", "C3H8", "g", "C3H6", "g", "Thermal cracking of hexane to propane + propene", "Cracarea termică a hexanului la propan și propenă"),
        ("c6_c4_c2", "C6H14", "l", "C4H10", "g", "C2H4", "g", "Thermal cracking of hexane to butane + ethene", "Cracarea termică a hexanului la butan și etenă"),
        ("c7_c4_c3", "C7H16", "l", "C4H10", "g", "C3H6", "g", "Catalytic cracking of heptane to butane + propene", "Cracarea catalitică a heptanului la butan și propenă"),
        ("c8_c4_c4", "C8H18", "l", "C4H10", "g", "C4H8", "g", "Catalytic cracking of octane to butane + 1-butene", "Cracarea catalitică a octanului la butan și 1-butenă"),
        ("c8_c6_c2", "C8H18", "l", "C6H14", "l", "C2H4", "g", "Thermal cracking of octane to hexane + ethene", "Cracarea termică a octanului la hexan și etenă"),
        ("c10_c6_c4", "C10H22", "l", "C6H14", "l", "C4H8", "g", "Catalytic cracking of decane to hexane + 1-butene", "Cracarea catalitică a decanului la hexan și 1-butenă"),
        ("c10_c8_c2", "C10H22", "l", "C8H18", "l", "C2H4", "g", "Thermal cracking of decane to octane + ethene", "Cracarea termică a decanului la octan și etenă"),
        ("c12_c8_c4", "C12H26", "l", "C8H18", "l", "C4H8", "g", "FCC catalytic cracking of dodecane to octane + butene", "Cracarea catalitică FCC a dodecanului la octan și butenă"),
        ("c14_c8_c6", "C14H30", "l", "C8H18", "l", "C6H12", "l", "Catalytic cracking of tetradecane to octane + 1-hexene", "Cracarea catalitică a tetradecanului la octan și 1-hexenă"),
        ("c16_c8_c8", "C16H34", "l", "C8H18", "l", "C8H16", "l", "Catalytic cracking of hexadecane to octane + 1-octene", "Cracarea catalitică a hexadecanului la octan și 1-octenă"),
    ];
    for &(slug, feed, ph0, p1, ph1, p2, ph2, en, ro) in CRACKING {
        b.push(
            &format!("crack_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(feed, ph0)],
            vec![sp(p1, ph1), sp(p2, ph2)],
            false,
            "500-800 C, zeolite (FCC) or steam-cracking furnace".to_owned(),
            "500-800 C, catalizator zeolit (FCC) sau cuptor de cracare".to_owned(),
            None,
            "Endothermic C-C bond cleavage upgrades heavier hydrocarbon into valuable alkane + alkene feedstocks.".to_owned(),
            "Scindarea endotermă a legăturilor C-C transformă hidrocarbura grea în alcan și alchenă.".to_owned(),
        );
    }

    const DEHYD_H2: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("c2h6", "C2H6", "g", "C2H4", "g", "Steam cracking dehydrogenation of ethane to ethene", "Dehidrogenarea etanului la etenă (cracare cu abur)", "800-850 C, steam diluent, 0.2 s residence", "800-850 C, diluare cu abur, timp scurt"),
        ("c3h8", "C3H8", "g", "C3H6", "g", "Propane dehydrogenation (PDH) to propene", "Dehidrogenarea propanului (PDH) la propenă", "550-650 C, Pt-Sn/Al2O3 or Cr2O3/Al2O3 catalyst", "550-650 C, catalizator Pt-Sn/Al2O3 sau Cr2O3/Al2O3"),
        ("c4h10", "C4H10", "g", "C4H8", "g", "Catalytic dehydrogenation of butane to 1-butene", "Dehidrogenarea catalitică a butanului la 1-butenă", "580-620 C, Cr2O3/Al2O3 (Catofin process)", "580-620 C, Cr2O3/Al2O3 (procedeul Catofin)"),
        ("isobut", "(CH3)3CH", "g", "(CH3)2CCH2", "g", "Isobutane dehydrogenation to isobutene", "Dehidrogenarea izobutanului la izobutenă", "580-620 C, Pt/Al2O3 or Cr2O3 catalyst", "580-620 C, catalizator Pt/Al2O3 sau Cr2O3"),
        ("butene_bd", "C4H8", "g", "CH2CHCHCH2", "g", "Dehydrogenation of 1-butene to 1,3-butadiene", "Dehidrogenarea 1-butenei la 1,3-butadienă", "600-650 C, Fe2O3-K2O catalyst with steam", "600-650 C, catalizator Fe2O3-K2O cu abur"),
        ("eb_styr", "C6H5C2H5", "l", "C6H5CHCH2", "l", "Dehydrogenation of ethylbenzene to styrene", "Dehidrogenarea etilbenzenului la stiren", "600-650 C, Fe2O3/K2O/Cr2O3 catalyst with steam", "600-650 C, catalizator Fe2O3/K2O/Cr2O3 cu abur"),
        ("cyh_benz", "(CH2)6", "l", "C6H6", "l", "Catalytic aromatization of cyclohexane to benzene", "Aromatizarea catalitică a ciclohexanului la benzen", "300-450 C, Pt/Al2O3 reforming catalyst", "300-450 C, catalizator de reformare Pt/Al2O3"),
        ("hex_benz", "C6H14", "l", "C6H6", "l", "Dehydrocyclization of n-hexane to benzene (catalytic reforming)", "Dehidrociclizarea n-hexanului la benzen (reformare catalitică)", "500 C, Pt-Re/Al2O3 catalyst", "500 C, catalizator Pt-Re/Al2O3"),
        ("hep_tol", "C7H16", "l", "C7H8", "l", "Dehydrocyclization of n-heptane to toluene (octane upgrading)", "Dehidrociclizarea n-heptanului la toluen (reformare)", "500 C, Pt-Re/Al2O3 catalyst", "500 C, catalizator Pt-Re/Al2O3"),
        ("oct_xyl", "C8H18", "l", "C8H10", "l", "Dehydrocyclization of n-octane to p-xylene", "Dehidrociclizarea n-octanului la p-xilen", "500 C, Pt-Re/Al2O3 catalyst", "500 C, catalizator Pt-Re/Al2O3"),
        ("c2h4_c2h2", "C2H4", "g", "C2H2", "g", "High-temperature pyrolysis of ethene to acetylene", "Piroliza la temperatură înaltă a etenei la acetilenă", ">1200 C, rapid quench", ">1200 C, răcire bruscă"),
        ("ch4_c2h2", "CH4", "g", "C2H2", "g", "Methane arc pyrolysis to acetylene (Huls process)", "Piroliza metanului în arc electric la acetilenă (Huls)", "1500 C electric arc, millisecond water quench", "1500 C arc electric, răcire rapidă în milisecunde"),
        ("meoh_hcho", "CH3OH", "g", "HCHO", "g", "Catalytic dehydrogenation of methanol to formaldehyde", "Dehidrogenarea catalitică a metanolului la formaldehidă", "600-650 C, Ag crystal bed", "600-650 C, pat catalitic de cristale de Ag"),
        ("etoh_ald", "C2H5OH", "g", "CH3CHO", "g", "Catalytic dehydrogenation of ethanol to acetaldehyde", "Dehidrogenarea catalitică a etanolului la acetaldehidă", "260-300 C, Cu-Cr catalyst", "260-300 C, catalizator Cu-Cr"),
        ("ipr_acet", "(CH3)2CHOH", "g", "CH3COCH3", "g", "Catalytic dehydrogenation of isopropanol to acetone", "Dehidrogenarea catalitică a izopropanolului la acetonă", "300-400 C, Cu or ZnO catalyst", "300-400 C, catalizator Cu sau ZnO"),
    ];
    for &(slug, sub, ph1, prod, ph2, en, ro, c_en, c_ro) in DEHYD_H2 {
        b.push(
            &format!("dehyd_h2_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(sub, ph1)],
            vec![sp(prod, ph2), sp("H2", "g")],
            true,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            "Endothermic catalytic dehydrogenation yields unsaturated or aromatic product plus pure H2 gas.".to_owned(),
            "Dehidrogenarea catalitică endotermă formează produs nesaturat sau aromatic și H2 gazos pur.".to_owned(),
        );
    }

    // 3. Steam Reforming, Dry Reforming, Syngas / Methanol / Sabatier / Fischer-Tropsch / Oxo
    const STEAM_REF_ALK: &[(usize, &str, &str, &str, &str)] = &[
        (1, "ch4", "methane", "metanului", "g"),
        (2, "c2h6", "ethane", "etanului", "g"),
        (3, "c3h8", "propane", "propanului", "g"),
        (4, "c4h10", "butane", "butanului", "g"),
        (5, "c5h12", "pentane", "pentanului", "l"),
        (6, "c6h14", "hexane", "hexanului", "l"),
        (7, "c7h16", "heptane", "heptanului", "l"),
        (8, "c8h18", "octane", "octanului", "l"),
    ];
    for &(n, slug, en, ro_gen, ph) in STEAM_REF_ALK {
        let alk = if n == 1 { "CH4".to_owned() } else { format!("C{n}H{}", 2 * n + 2) };
        b.push(
            &format!("sref_co_{slug}"),
            format!("Steam reforming of {en} to syngas (CO + H2)"),
            format!("Reformarea cu abur a {ro_gen} la gaz de sinteză (CO + H2)"),
            Organic,
            vec![sp(alk.clone(), ph), sp("H2O", "g")],
            vec![sp("CO", "g"), sp("H2", "g")],
            true,
            "750-900 C, 15-30 atm, Ni/Al2O3 catalyst".to_owned(),
            "750-900 C, 15-30 atm, catalizator Ni/Al2O3".to_owned(),
            None,
            format!("Strongly endothermic reforming of {en} with steam yields hydrogen-rich synthesis gas."),
            format!("Reformarea puternic endotermă a {ro_gen} cu abur produce gaz de sinteză bogat în hidrogen."),
        );
        if n <= 4 {
            b.push(
                &format!("sref_co2_{slug}"),
                format!("Complete steam reforming of {en} to CO2 + H2"),
                format!("Reformarea completă cu abur a {ro_gen} la CO2 + H2"),
                Organic,
                vec![sp(alk, ph), sp("H2O", "g")],
                vec![sp("CO2", "g"), sp("H2", "g")],
                true,
                "700-850 C + water-gas shift stage, Ni / Cu-ZnO catalysts".to_owned(),
                "700-850 C + conversie WGS, catalizatori Ni / Cu-ZnO".to_owned(),
                None,
                format!("Integrated steam reforming + shift maximizes H2 output from {en}."),
                format!("Reformarea integrată cu abur a {ro_gen} maximizează producția de H2."),
            );
        }
    }

    // Alcohol/oxygenate steam reforming, dry reforming, Sabatier, methanol synthesis, DME, Wacker, Oxo, etc.
    const SYNGAS_IND: &[(&str, &[(&str, &str)], &[(&str, &str)], bool, &str, &str, &str, &str, &str, &str)] = &[
        ("sref_meoh_co2", &[("CH3OH", "g"), ("H2O", "g")], &[("CO2", "g"), ("H2", "g")], true, "Methanol steam reforming (fuel-cell H2)", "Reformarea cu abur a metanolului (H2 pentru pile de combustie)", "220-300 C, Cu/ZnO/Al2O3 catalyst", "220-300 C, catalizator Cu/ZnO/Al2O3", "Mild-temperature endothermic reforming supplies compact on-board H2.", "Reformarea endotermă la temperatură moderată furnizează H2 compact."),
        ("meoh_crack", &[("CH3OH", "g")], &[("CO", "g"), ("H2", "g")], true, "Catalytic decomposition of methanol to syngas", "Descompunerea catalitică a metanolului la gaz de sinteză", "250-350 C, Cu/ZnO or Pd catalyst", "250-350 C, catalizator Cu/ZnO sau Pd", "Endothermic methanol cracking yields stoichiometric 1:2 CO/H2 syngas.", "Cracarea endotermă a metanolului produce gaz de sinteză 1:2 CO/H2."),
        ("sref_etoh_co", &[("C2H5OH", "g"), ("H2O", "g")], &[("CO", "g"), ("H2", "g")], true, "Bioethanol steam reforming to syngas", "Reformarea cu abur a bioetanolului la gaz de sinteză", "600-750 C, Ni or Rh/CeO2 catalyst", "600-750 C, catalizator Ni sau Rh/CeO2", "Renewable ethanol reforms endothermically into CO and H2 syngas.", "Etanolul regenerabil se reformează endoterm în gaz de sinteză CO și H2."),
        ("sref_etoh_co2", &[("C2H5OH", "g"), ("H2O", "g")], &[("CO2", "g"), ("H2", "g")], true, "Complete bioethanol steam reforming to H2 + CO2", "Reformarea completă cu abur a bioetanolului la H2 + CO2", "500-700 C, Co/ZnO or Rh catalyst", "500-700 C, catalizator Co/ZnO sau Rh", "Produces 6 mol renewable H2 per mol bioethanol.", "Produce 6 moli H2 regenerabil per mol de bioetanol."),
        ("sref_dme_co2", &[("(CH3)2O", "g"), ("H2O", "g")], &[("CO2", "g"), ("H2", "g")], true, "Dimethyl ether steam reforming", "Reformarea cu abur a dimetil-eterului", "300-400 C, Cu/ZnO + gamma-Al2O3", "300-400 C, catalizator Cu/ZnO + gama-Al2O3", "Clean catalytic reforming generates 6 mol H2 per mol DME.", "Reformarea catalitică curată generează 6 moli H2 per mol DME."),
        ("sref_glyc_co2", &[("C3H8O3", "l"), ("H2O", "g")], &[("CO2", "g"), ("H2", "g")], true, "Glycerol steam reforming (biodiesel byproduct to H2)", "Reformarea cu abur a glicerolului (la H2)", "500-650 C, Ni/Al2O3 or Pt/C catalyst", "500-650 C, catalizator Ni/Al2O3 sau Pt/C", "Upgrades waste biodiesel glycerol into 7 mol H2 per mol glycerol.", "Valorifică glicerolul secundar de biodiesel în 7 moli H2 per mol."),
        ("dref_ch4", &[("CH4", "g"), ("CO2", "g")], &[("CO", "g"), ("H2", "g")], true, "Dry reforming of methane (CO2 reforming)", "Reformarea uscată a metanului cu CO2", "800-950 C, Ni-Rh/MgAl2O4 catalyst", "800-950 C, catalizator Ni-Rh/MgAl2O4", "Consumes two greenhouse gases (CH4 + CO2) to produce 1:1 syngas.", "Consumă două gaze cu efect de seră (CH4 + CO2) producând gaz de sinteză 1:1."),
        ("dref_c2h6", &[("C2H6", "g"), ("CO2", "g")], &[("CO", "g"), ("H2", "g")], true, "Dry reforming of ethane with CO2", "Reformarea uscată a etanului cu CO2", "750-900 C, Ni/CeO2 catalyst", "750-900 C, catalizator Ni/CeO2", "Endothermic CO2 reforming converts ethane into CO-rich syngas.", "Reformarea endotermă cu CO2 transformă etanul în gaz de sinteză bogat în CO."),
        ("dref_c3h8", &[("C3H8", "g"), ("CO2", "g")], &[("CO", "g"), ("H2", "g")], true, "Dry reforming of propane with CO2", "Reformarea uscată a propanului cu CO2", "700-850 C, Ni/Al2O3 catalyst", "700-850 C, catalizator Ni/Al2O3", "High-temperature catalytic reforming yields CO and H2 synthesis gas.", "Reformarea catalitică la temperatură înaltă produce CO și H2."),
        ("sabatier_co2", &[("CO2", "g"), ("H2", "g")], &[("CH4", "g"), ("H2O", "g")], true, "Sabatier CO2 methanation (power-to-gas / ISS)", "Metanarea Sabatier a CO2 (power-to-gas / ISS)", "300-400 C, Ni or Ru/Al2O3 catalyst", "300-400 C, catalizator Ni sau Ru/Al2O3", "Strongly exothermic reduction recycles CO2 into synthetic natural gas and water.", "Reducerea puternic exotermă reciclează CO2 în metan sintetic și apă."),
        ("methanation_co", &[("CO", "g"), ("H2", "g")], &[("CH4", "g"), ("H2O", "g")], true, "CO methanation (synthetic natural gas)", "Metanarea CO (gaz natural sintetic)", "300-350 C, 20 atm, Ni/Al2O3 catalyst", "300-350 C, 20 atm, catalizator Ni/Al2O3", "Exothermic gas contraction converts syngas into pipeline-grade methane.", "Contracția gazoasă exotermă transformă gazul de sinteză în metan."),
        ("meoh_co", &[("CO", "g"), ("H2", "g")], &[("CH3OH", "g")], true, "Methanol synthesis from syngas", "Sinteza metanolului din gaz de sinteză", "250 C, 50-100 atm, Cu/ZnO/Al2O3 catalyst", "250 C, 50-100 atm, catalizator Cu/ZnO/Al2O3", "Exothermic high-pressure gas contraction (3 -> 1 mol) produces methanol vapor.", "Contracția gazoasă exotermă la presiune înaltă (3 -> 1 mol) produce metanol."),
        ("meoh_co2", &[("CO2", "g"), ("H2", "g")], &[("CH3OH", "g"), ("H2O", "g")], true, "Direct CO2 hydrogenation to e-methanol (CCU)", "Hidrogenarea directă a CO2 la e-metanol", "220-260 C, 50-80 atm, Cu/ZnO/Al2O3 or In2O3", "220-260 C, 50-80 atm, Cu/ZnO/Al2O3 sau In2O3", "Carbon-capture catalytic synthesis converts captured CO2 + green H2 into methanol.", "Sinteza catalitică valorifică CO2 captat și H2 verde în metanol."),
        ("dme_co", &[("CO", "g"), ("H2", "g")], &[("(CH3)2O", "g"), ("H2O", "g")], true, "Direct dimethyl ether synthesis from syngas", "Sinteza directă a dimetil-eterului din gaz de sinteză", "250-280 C, 50 atm, Cu/ZnO + HZSM-5 bifunctional", "250-280 C, 50 atm, catalizator bifuncțional Cu/ZnO + HZSM-5", "One-pot syngas conversion yields clean diesel-grade DME fuel and steam.", "Conversia directă a gazului de sinteză produce combustibil DME curat și abur."),
        ("dme_co2", &[("CO2", "g"), ("H2", "g")], &[("(CH3)2O", "g"), ("H2O", "g")], true, "Direct CO2 hydrogenation to dimethyl ether", "Hidrogenarea directă a CO2 la dimetil-eter", "240-270 C, 50 atm, Cu/ZnO/ZrO2 + zeolite", "240-270 C, 50 atm, Cu/ZnO/ZrO2 + zeolit", "Coupled methanol synthesis and dehydration directly yields DME from CO2.", "Sinteza cuplată cu deshidratarea produce direct DME din CO2 și H2."),
        ("monsanto", &[("CH3OH", "l"), ("CO", "g")], &[("CH3COOH", "l")], false, "Methanol carbonylation to acetic acid (Monsanto/Cativa)", "Carbonilarea metanolului la acid acetic (Monsanto/Cativa)", "180 C, 30-40 atm, Rh/Ir + HI catalyst", "180 C, 30-40 atm, catalizator Rh/Ir + HI", "100% atom-economical industrial synthesis of glacial acetic acid.", "Sinteză industrială cu economie atomică 100% a acidului acetic glacial."),
        ("eastman_ac2o", &[("CH3COOCH3", "l"), ("CO", "g")], &[("(CH3CO)2O", "l")], false, "Methyl acetate carbonylation (Tennessee Eastman acetic anhydride)", "Carbonilarea acetatului de metil (anhidridă acetică Eastman)", "190 C, 50 atm, Rh/LiI catalyst", "190 C, 50 atm, catalizator Rh/LiI", "Coal-syngas route produces pure acetic anhydride with zero byproducts.", "Ruta industrială produce anhidridă acetică pură fără produși secundari."),
        ("me_formate_co", &[("CH3OH", "l"), ("CO", "g")], &[("HCOOCH3", "l")], true, "Base-catalyzed methanol carbonylation to methyl formate", "Carbonilarea metanolului la formiat de metil", "80 C, 40 atm, catalytic NaOCH3", "80 C, 40 atm, catalizator NaOCH3", "Industrial precursor step to formic acid with 100% atom economy.", "Etapă industrială precursor pentru acid formic cu economie atomică 100%."),
        ("wacker_c2h4", &[("C2H4", "g"), ("O2", "g")], &[("CH3CHO", "l")], false, "Wacker oxidation of ethene to acetaldehyde", "Oxidarea Wacker a etenei la acetaldehidă", "100-130 C, 3-10 atm, aqueous PdCl2/CuCl2", "100-130 C, 3-10 atm, catalizator PdCl2/CuCl2 apos", "Homogeneous Pd(II)/Cu(II) redox cycle selectively oxidizes ethene to acetaldehyde.", "Ciclul redox omogen Pd(II)/Cu(II) oxidează selectiv etena la acetaldehidă."),
        ("wacker_c3h6", &[("C3H6", "g"), ("O2", "g")], &[("CH3COCH3", "l")], false, "Wacker-Hoechst oxidation of propene to acetone", "Oxidarea Wacker-Hoechst a propenei la acetonă", "110-120 C, 10 atm, aqueous PdCl2/CuCl2", "110-120 C, 10 atm, catalizator PdCl2/CuCl2 apos", "Selective Markovnikov catalytic oxidation converts propene directly into acetone.", "Oxidarea catalitică Markovnikov transformă direct propena în acetonă."),
        ("epox_c2h4_o2", &[("C2H4", "g"), ("O2", "g")], &[("C2H4O", "g")], false, "Direct catalytic epoxidation of ethene to ethylene oxide", "Epoxidarea catalitică directă a etenei la oxid de etilenă", "250 C, 15 atm, Ag/Al2O3 catalyst", "250 C, 15 atm, catalizator Ag/Al2O3", "Selective silver-catalyzed oxygenation forms strained oxirane ring.", "Oxigenarea selectivă pe argint formează ciclul tensionat de oxiran."),
        ("sohio_acr", &[("C3H6", "g"), ("NH3", "g"), ("O2", "g")], &[("C2H3CN", "l"), ("H2O", "g")], false, "SOHIO ammoxidation of propene to acrylonitrile", "Amoxidarea SOHIO a propenei la acrilonitril", "400-450 C, Bi2O3-MoO3 catalyst", "400-450 C, catalizator Bi2O3-MoO3", "Single-step industrial ammoxidation supplies worldwide acrylonitrile monomer.", "Amoxidarea industrială într-o singură etapă produce monomerul acrilonitril."),
        ("andrussow_hcn", &[("CH4", "g"), ("NH3", "g"), ("O2", "g")], &[("HCN", "g"), ("H2O", "g")], false, "Andrussow oxidation of methane + ammonia to HCN", "Procedeul Andrussow de sinteză a HCN din metan și amoniac", "1100 C, Pt-Rh gauze catalyst, strict containment", "1100 C, sită Pt-Rh, incintă etanșă", "Glowing Pt-Rh gauze catalyzes rapid exothermic synthesis of hydrogen cyanide.", "Sita incandescentă de Pt-Rh catalizează sinteza exotermă rapidă de HCN."),
        ("mtbe_syn", &[("(CH3)2CCH2", "g"), ("CH3OH", "l")], &[("CH3OC(CH3)3", "l")], true, "Industrial synthesis of MTBE (isobutene + methanol)", "Sinteza industrială a MTBE (izobutenă + metanol)", "50-80 C, acidic ion-exchange resin", "50-80 C, rășină schimbătoare de ioni acidă", "Clean electrophilic methanol addition produces high-octane MTBE ether.", "Adiția electrofilă curată a metanolului formează eterul MTBE."),
        ("etbe_syn", &[("(CH3)2CCH2", "g"), ("C2H5OH", "l")], &[("C2H5OC(CH3)3", "l")], true, "Industrial synthesis of ETBE (isobutene + bioethanol)", "Sinteza industrială a ETBE (izobutenă + bioetanol)", "50-80 C, Amberlyst acid resin", "50-80 C, rășină acidă Amberlyst", "Bio-based fuel ether forms cleanly by addition of ethanol to isobutene.", "Eterul bio-combustibil se formează curat prin adiția etanolului la izobutenă."),
        ("cumene_ox", &[("C9H12", "l"), ("O2", "g")], &[("C9H12O2", "l")], false, "Cumene autoxidation to cumene hydroperoxide (Hock step 1)", "Autooxidarea cumenului la hidroperoxid de cumen (Hock 1)", "100-120 C, air sparging, radical initiator", "100-120 C, barbotare aer, inițiator radicalic", "Selective tertiary benzylic oxygenation forms cumene hydroperoxide.", "Oxigenarea selectivă la poziția benzilică terțiară formează hidroperoxidul."),
        ("hock_cleave", &[("C9H12O2", "l")], &[("C6H5OH", "s"), ("CH3COCH3", "l")], false, "Hock cleavage of cumene hydroperoxide to phenol + acetone", "Scindarea Hock a hidroperoxidului de cumen la fenol și acetonă", "60-80 C, dilute H2SO4 catalyst", "60-80 C, catalizator H2SO4 diluat", "Exothermic acid-catalyzed rearrangement simultaneously yields phenol and acetone.", "Transpoziția acidă exotermă produce simultan fenol și acetonă."),
        ("urea_bm", &[("NH3", "g"), ("CO2", "g")], &[("CO(NH2)2", "s"), ("H2O", "l")], true, "Bosch-Meiser industrial urea synthesis", "Sinteza industrială a ureei (Bosch-Meiser)", "180-200 C, 150-200 atm", "180-200 C, 150-200 atm", "High-pressure dehydration of ammonium carbamate yields white crystalline urea.", "Deshidratarea la presiune înaltă formează uree albă cristalină."),
        ("melamine_urea", &[("CO(NH2)2", "s")], &[("C3H6N6", "s"), ("NH3", "g"), ("CO2", "g")], false, "Melamine synthesis from urea pyrolysis", "Sinteza melaminei prin piroliza ureei", "380-400 C, Al2O3 catalyst", "380-400 C, catalizator Al2O3", "Endothermic cyclocondensation converts urea into melamine crystals, NH3, and CO2.", "Ciclocondensarea endotermă transformă ureea în cristale de melamină, NH3 și CO2."),
        ("wohler_urea", &[("NH4OCN", "aq")], &[("CO(NH2)2", "s")], false, "Wohler synthesis of urea (ammonium cyanate isomerization)", "Sinteza Wohler a ureei (izomerizarea cianatului de amoniu)", "60-100 C, gentle evaporation of aqueous solution", "60-100 C, evaporare blândă a soluției apoase", "Historic 1828 transformation converts inorganic salt into organic urea crystals.", "Transformarea istorică din 1828 convertește o sare anorganică în uree organică."),
    ];
    for &(slug, r, p, rev, en, ro, c_en, c_ro, o_en, o_ro) in SYNGAS_IND {
        b.push(
            &format!("ind_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            r.iter().map(|&(f, ph)| sp(f, ph)).collect(),
            p.iter().map(|&(f, ph)| sp(f, ph)).collect(),
            rev,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            o_en.to_owned(),
            o_ro.to_owned(),
        );
    }

    // Fischer-Tropsch synthesis (alkanes C2–C8 & alkenes C2–C6 from CO + H2)
    const FT_ALK: &[(usize, &str, &str, &str, &str)] = &[
        (2, "c2h6", "ethane", "etan", "g"),
        (3, "c3h8", "propane", "propan", "g"),
        (4, "c4h10", "butane", "butan", "g"),
        (5, "c5h12", "pentane", "pentan", "l"),
        (6, "c6h14", "hexane", "hexan", "l"),
        (7, "c7h16", "heptane", "heptan", "l"),
        (8, "c8h18", "octane", "octan", "l"),
    ];
    for &(n, slug, en, ro, ph) in FT_ALK {
        b.push(
            &format!("ft_ane_{slug}"),
            format!("Fischer-Tropsch synthesis of {en} from syngas"),
            format!("Sinteza Fischer-Tropsch a {ro}ului din gaz de sinteză"),
            Organic,
            vec![sp("CO", "g"), sp("H2", "g")],
            vec![sp(format!("C{n}H{}", 2 * n + 2), ph), sp("H2O", "g")],
            false,
            "200-250 C, 20-30 atm, Co or Fe catalyst".to_owned(),
            "200-250 C, 20-30 atm, catalizator Co sau Fe".to_owned(),
            None,
            format!("Exothermic chain-growth hydrogenation of CO produces sulfur-free synthetic {en} and steam."),
            format!("Hidrogenarea exotermă cu creștere de catenă a CO produce {ro} sintetic fără sulf și abur."),
        );
    }
    const FT_ENE: &[(usize, &str, &str, &str, &str)] = &[
        (2, "c2h4", "ethene", "etenei", "g"),
        (3, "c3h6", "propene", "propenei", "g"),
        (4, "c4h8", "1-butene", "1-butenei", "g"),
        (5, "c5h10", "1-pentene", "1-pentenei", "l"),
        (6, "c6h12", "1-hexene", "1-hexenei", "l"),
    ];
    for &(n, slug, en, ro_gen, ph) in FT_ENE {
        b.push(
            &format!("ft_ene_{slug}"),
            format!("Fischer-Tropsch olefin synthesis of {en} from syngas"),
            format!("Sinteza Fischer-Tropsch a {ro_gen} din gaz de sinteză"),
            Organic,
            vec![sp("CO", "g"), sp("H2", "g")],
            vec![sp(format!("C{n}H{}", 2 * n), ph), sp("H2O", "g")],
            false,
            "300-350 C, 20 atm, K-promoted Fe catalyst (HTFT)".to_owned(),
            "300-350 C, 20 atm, catalizator Fe promovat cu K (HTFT)".to_owned(),
            None,
            format!("High-temperature Fischer-Tropsch over promoted iron yields alpha-olefin {en} and water."),
            format!("Procedeul Fischer-Tropsch la temperatură înaltă pe fier produce alfa-olefina și apă."),
        );
    }

    // Hydroformylation (Oxo process: alkene + CO + H2 -> aldehyde) for C2–C8
    const OXO: &[(usize, &str, &str, &str, &str, &str, &str, &str)] = &[
        (2, "c2h4", "C2H5CHO", "ethene", "etenei", "propanal", "propanal", "g"),
        (3, "c3h6", "C3H7CHO", "propene", "propenei", "butanal", "butanal", "g"),
        (4, "c4h8", "C4H9CHO", "1-butene", "1-butenei", "pentanal", "pentanal", "g"),
        (5, "c5h10", "C5H11CHO", "1-pentene", "1-pentenei", "hexanal", "hexanal", "l"),
        (6, "c6h12", "C6H13CHO", "1-hexene", "1-hexenei", "heptanal", "heptanal", "l"),
        (7, "c7h14", "C7H15CHO", "1-heptene", "1-heptenei", "octanal", "octanal", "l"),
        (8, "c8h16", "C8H17CHO", "1-octene", "1-octenei", "nonanal", "nonanal", "l"),
    ];
    for &(n, slug, ald, en, ro_gen, p_en, p_ro, ph) in OXO {
        b.push(
            &format!("oxo_{slug}"),
            format!("Hydroformylation (Oxo process) of {en} to {p_en}"),
            format!("Hidroformilarea (procedeul Oxo) a {ro_gen} la {p_ro}"),
            Organic,
            vec![sp(format!("C{n}H{}", 2 * n), ph), sp("CO", "g"), sp("H2", "g")],
            vec![sp(ald, "l")],
            false,
            "80-120 C, 10-30 atm CO/H2, Rh-PPh3 catalyst".to_owned(),
            "80-120 C, 10-30 atm CO/H2, catalizator Rh-PPh3".to_owned(),
            None,
            format!("100% atom-economical catalytic addition of H and CHO extends {en} by one carbon into {p_en}."),
            format!("Adiția catalitică cu economie atomică 100% extinde catena {ro_gen} cu un carbon la {p_ro}."),
        );
    }

    // Classic Organic Reactions: Aldol, Diels-Alder, Oximes/Imines, Decarboxylation, Anhydrides, Cannizzaro, Oligomerization, E2, SN2, Wurtz
    const CLASSICS: &[(&str, &[(&str, &str)], &[(&str, &str)], bool, &str, &str, &str, &str, &str, &str)] = &[
        // Aldol condensations
        ("aldol_acetald", &[("CH3CHO", "l")], &[("CH3CHCHCHO", "l"), ("H2O", "l")], false, "Aldol condensation of acetaldehyde to crotonaldehyde", "Condensarea aldolică a acetaldehidei la crotonaldehidă", "Warm, dilute aqueous NaOH", "Cald, NaOH apos diluat", "Self-condensation and dehydration yield conjugated alpha,beta-unsaturated crotonaldehyde.", "Autocondensarea și deshidratarea formează crotonaldehida conjugată nesaturată."),
        ("aldol_propanal", &[("C2H5CHO", "l")], &[("C2H5CHC(CH3)CHO", "l"), ("H2O", "l")], false, "Aldol condensation of propanal to 2-methyl-2-pentenal", "Condensarea aldolică a propanalului la 2-metil-2-pentenal", "Warm, aqueous NaOH catalyst", "Cald, catalizator NaOH apos", "Base-catalyzed condensation eliminates water to yield branched C6 enal.", "Condensarea bazică elimină apă formând enalul ramificat C6."),
        ("aldol_acetone", &[("CH3COCH3", "l")], &[("(CH3)2CCHCOCH3", "l"), ("H2O", "l")], false, "Aldol condensation of acetone to mesityl oxide", "Condensarea aldolică a acetonei la oxid de mesitil", "Reflux, Ba(OH)2 then acid dehydration", "Reflux, Ba(OH)2 apoi deshidratare acidă", "Dehydration of diacetone alcohol produces peppermint-scented mesityl oxide.", "Deshidratarea alcoolului diacetonic produce oxidul de mesitil."),
        ("claisen_cinnam", &[("C6H5CHO", "l"), ("CH3CHO", "l")], &[("C6H5CHCHCHO", "l"), ("H2O", "l")], false, "Claisen-Schmidt condensation: benzaldehyde + acetaldehyde (cinnamaldehyde)", "Condensare Claisen-Schmidt: benzaldehidă + acetaldehidă (cinamaldehidă)", "20-40 C, aqueous NaOH/EtOH", "20-40 C, NaOH apos/EtOH", "Crossed aldol yields pale yellow oil with unmistakable cinnamon aroma.", "Condensarea încrucișată formează un ulei galben pal cu aromă de scorțișoară."),
        ("claisen_bza", &[("C6H5CHO", "l"), ("CH3COCH3", "l")], &[("C6H5CHCHCOCH3", "s"), ("H2O", "l")], false, "Claisen-Schmidt condensation: benzaldehyde + acetone (benzylideneacetone)", "Condensare Claisen-Schmidt: benzaldehidă + acetonă (benzilidenacetonă)", "25 C, aqueous NaOH/EtOH", "25 C, NaOH apos/EtOH", "Pale yellow crystalline enone precipitates cleanly upon cooling.", "Enona cristalină galben pal precipită curat la răcire."),
        ("claisen_chalcone", &[("C6H5CHO", "l"), ("C6H5COCH3", "l")], &[("C6H5CHCHCOC6H5", "s"), ("H2O", "l")], false, "Claisen-Schmidt synthesis of chalcone", "Sinteza Claisen-Schmidt a calconei", "20-30 C, aqueous NaOH in ethanol", "20-30 C, NaOH apos în etanol", "Bright pale-yellow chalcone crystals precipitate rapidly from solution.", "Cristale galben pal strălucitoare de calconă precipită rapid din soluție."),
        // Diels-Alder cycloadditions
        ("da_bd_c2h4", &[("CH2CHCHCH2", "g"), ("C2H4", "g")], &[("C6H10", "l")], false, "Diels-Alder cycloaddition: 1,3-butadiene + ethene (cyclohexene)", "Cicloadiție Diels-Alder: 1,3-butadienă + etenă (ciclohexenă)", "200 C, 100 atm (concerted [4+2])", "200 C, 100 atm (cicloadiție concertată [4+2])", "Archetypal pericyclic [4+2] ring-forming cycloaddition with 100% atom economy.", "Cicloadiție periciclică arhetipală [4+2] cu economie atomică 100%."),
        ("da_bd_acr", &[("CH2CHCHCH2", "g"), ("CH2CHCHO", "l")], &[("C7H10O", "l")], false, "Diels-Alder: 1,3-butadiene + acrolein", "Cicloadiție Diels-Alder: 1,3-butadienă + acroleină", "100 C, concerted [4+2] cycloaddition", "100 C, cicloadiție concertată [4+2]", "Electron-poor dienophile accelerates cleanly to 3-cyclohexenecarbaldehyde.", "Dienofilul sărac în electroni accelerează formarea 3-ciclohexencarbaldehidei."),
        ("da_bd_acn", &[("CH2CHCHCH2", "g"), ("C2H3CN", "l")], &[("C7H9N", "l")], false, "Diels-Alder: 1,3-butadiene + acrylonitrile", "Cicloadiție Diels-Alder: 1,3-butadienă + acrilonitril", "120 C, concerted [4+2] cycloaddition", "120 C, cicloadiție concertată [4+2]", "Yields 4-cyanocyclohexene smoothly in a single concerted step.", "Formează 4-cianociclohexenă curat într-o singură etapă concertată."),
        ("da_bd_ma", &[("CH2CHCHCH2", "g"), ("C4H2O3", "s")], &[("C8H8O3", "s")], false, "Diels-Alder: 1,3-butadiene + maleic anhydride", "Cicloadiție Diels-Alder: 1,3-butadienă + anhidridă maleică", "60-100 C, toluene/benzene solvent", "60-100 C, solvent toluen/benzen", "Crystalline cis-1,2,3,6-tetrahydrophthalic anhydride separates cleanly.", "Cristalizează curat anhidrida cis-1,2,3,6-tetrahidroftalică."),
        ("da_cpd_ma", &[("C5H6", "l"), ("C4H2O3", "s")], &[("C9H8O3", "s")], false, "Diels-Alder: cyclopentadiene + maleic anhydride (endic anhydride)", "Cicloadiție Diels-Alder: ciclopentadienă + anhidridă maleică", "0-25 C, ethyl acetate/hexane (rapid endo adduct)", "0-25 C, acetat de etil/hexan (aduct endo rapid)", "Exothermic reaction rapidly precipitates white crystalline endo-norbornene anhydride.", "Reacția exotermă precipită rapid cristale albe de anhidridă endo-norbornenică."),
        ("da_cpd_dimer", &[("C5H6", "l")], &[("C10H12", "s")], true, "Diels-Alder dimerization of cyclopentadiene to dicyclopentadiene", "Dimerizarea Diels-Alder a ciclopentadienei la diciclopentadienă", "Room temperature (cracks back at 170 C)", "Temperatura camerei (retro-Diels-Alder la 170 C)", "Liquid monomer spontaneously solidifies into camphor-scented waxy dimer on standing.", "Monomerul lichid se solidifică spontan în dimerul ceros cu miros de camfor."),
        ("da_fur_ma", &[("C4H4O", "l"), ("C4H2O3", "s")], &[("C8H6O4", "s")], true, "Diels-Alder: furan + maleic anhydride (reversible exo adduct)", "Cicloadiție Diels-Alder: furan + anhidridă maleică (aduct exo reversibil)", "25 C, ether (thermodynamic exo selectivity)", "25 C, eter (selectivitate termodinamică exo)", "White oxanorbornene crystals precipitate cleanly from cool solution.", "Cristale albe de oxanorbornenă precipită curat din soluția rece."),
        // Oximes, imines & hydrazones
        ("oxime_acet", &[("CH3COCH3", "l"), ("NH2OH", "aq")], &[("(CH3)2CNOH", "s"), ("H2O", "l")], false, "Oxime formation: acetone + hydroxylamine (acetoxime)", "Formarea oximei: acetonă + hidroxilamină (acetoximă)", "pH 4-5, mild warming", "pH 4-5, încălzire ușoară", "Colorless volatile acetoxime needles crystallize on cooling.", "Cristalizează la răcire ace incolore de acetoximă."),
        ("oxime_cyh", &[("C6H10O", "l"), ("NH2OH", "aq")], &[("C6H10NOH", "s"), ("H2O", "l")], false, "Cyclohexanone oxime synthesis (Nylon-6 caprolactam precursor)", "Sinteza oximei ciclohexanonei (precursor caprolactamă nailon-6)", "60-80 C, pH 4-6", "60-80 C, pH 4-6", "White crystalline oxime separates quantitatively for Beckmann rearrangement.", "Oxima cristalină albă se separă cantitativ pentru transpoziția Beckmann."),
        ("oxime_benz", &[("C6H5CHO", "l"), ("NH2OH", "aq")], &[("C6H5CHNOH", "s"), ("H2O", "l")], false, "Benzaldoxime formation (benzaldehyde + hydroxylamine)", "Sinteza benzaldoximei (benzaldehidă + hidroxilamină)", "pH 4-5, aqueous ethanol", "pH 4-5, etanol apos", "Condensation cleanly yields crystalline benzaldoxime and water.", "Condensarea formează curat benzaldoximă cristalină și apă."),
        ("imine_schiff", &[("C6H5CHO", "l"), ("C6H5NH2", "l")], &[("C6H5CHNC6H5", "s"), ("H2O", "l")], true, "Schiff-base imine synthesis (benzaldehyde + aniline)", "Sinteza bazei Schiff (benzaldehidă + anilină)", "Room temp to 60 C, ethanol", "Temp. camerei până la 60 C, etanol", "Yellowish crystalline N-benzylideneaniline separates as water droplets form.", "N-benzilidenanilina cristalină gălbuie se separă odată cu picăturile de apă."),
        ("hydraz_benz", &[("C6H5CHO", "l"), ("C6H5NHNH2", "l")], &[("C6H5CHNNHC6H5", "s"), ("H2O", "l")], false, "Phenylhydrazone derivative of benzaldehyde", "Formarea fenilhidrazonei benzaldehidei", "Warm ethanol, catalytic AcOH", "Etanol cald, catalizator AcOH", "Sharp-melting crystalline hydrazone precipitates for qualitative aldehyde ID.", "Precipită hidrazona cristalină cu punct de topire precis pentru identificare."),
        // Decarboxylations & cyclic anhydride dehydrations
        ("decarb_mal", &[("CH2(COOH)2", "s")], &[("CH3COOH", "l"), ("CO2", "g")], false, "Thermal decarboxylation of malonic acid to acetic acid", "Decarboxilarea termică a acidului malonic la acid acetic", "140-160 C (beta-dicarboxylic cyclic transition state)", "140-160 C (stare de tranziție ciclică)", "Melts with vigorous CO2 foaming leaving pungent liquid acetic acid.", "Se topește cu spumare viguroasă de CO2 lăsând acid acetic lichid înțepător."),
        ("decarb_benz", &[("C6H5COOH", "s")], &[("C6H6", "l"), ("CO2", "g")], false, "Catalytic decarboxylation of benzoic acid to benzene", "Decarboxilarea catalitică a acidului benzoic la benzen", "250-350 C, Cu catalyst", "250-350 C, catalizator Cu", "Eliminates CO2 gas yielding volatile benzene vapor.", "Elimină CO2 gazos producând vapori volatili de benzen."),
        ("sodalime_ac", &[("CH3COONa", "s"), ("NaOH", "s")], &[("CH4", "g"), ("Na2CO3", "s")], false, "Dumas soda-lime decarboxylation of sodium acetate (to methane)", "Decarboxilarea Dumas a acetatului de sodiu (sinteză metan)", "300-400 C, anhydrous NaOH/CaO fusion", "300-400 C, topire cu calce sodată (NaOH/CaO)", "Classic laboratory methane generation leaving white sodium carbonate ash.", "Generare clasică de metan în laborator lăsând cenușă albă de Na2CO3."),
        ("sodalime_pr", &[("C2H5COONa", "s"), ("NaOH", "s")], &[("C2H6", "g"), ("Na2CO3", "s")], false, "Soda-lime decarboxylation of sodium propionate (to ethane)", "Decarboxilarea cu calce sodată a propionatului de sodiu (etan)", "300-400 C, anhydrous NaOH/CaO", "300-400 C, calce sodată anhidră", "Evolves flammable ethane gas while converting carboxylate to Na2CO3.", "Degajă etan gazos inflamabil transformând carboxilatul în Na2CO3."),
        ("sodalime_bu", &[("C3H7COONa", "s"), ("NaOH", "s")], &[("C3H8", "g"), ("Na2CO3", "s")], false, "Soda-lime decarboxylation of sodium butyrate (to propane)", "Decarboxilarea cu calce sodată a butiratului de sodiu (propan)", "300-400 C, anhydrous NaOH/CaO", "300-400 C, calce sodată anhidră", "Thermal decarboxylation generates clean propane gas and Na2CO3 residue.", "Decarboxilarea termică generează propan gazos și reziduu de Na2CO3."),
        ("sodalime_bz", &[("C6H5COONa", "s"), ("NaOH", "s")], &[("C6H6", "l"), ("Na2CO3", "s")], false, "Soda-lime decarboxylation of sodium benzoate (to benzene)", "Decarboxilarea cu calce sodată a benzoatului de sodiu (benzen)", "350 C, dry NaOH/CaO distillation", "350 C, distilare uscată cu calce sodată", "Historic Mitscherlich route distills clear aromatic benzene droplets.", "Ruta istorică Mitscherlich distilă picături limpezi de benzen aromatic."),
        ("anhyd_phth", &[("C6H4(COOH)2", "s")], &[("C8H4O3", "s"), ("H2O", "g")], false, "Thermal dehydration of phthalic acid to phthalic anhydride", "Deshidratarea termică a acidului ftalic la anhidridă ftalică", "210-230 C, sublimation", "210-230 C, sublimare", "Eliminates steam and sublimes into long glistening white phthalic anhydride needles.", "Elimină abur și sublimează în ace lungi albe strălucitoare de anhidridă ftalică."),
        ("anhyd_mal", &[("HOOCCHCHCOOH", "s")], &[("C4H2O3", "s"), ("H2O", "g")], false, "Thermal dehydration of maleic acid to maleic anhydride", "Deshidratarea termică a acidului maleic la anhidridă maleică", "140-160 C, vacuum/distillation", "140-160 C, distilare sub vid", "Cyclodehydration yields pungent white crystalline maleic anhydride.", "Ciclodeshidratarea produce anhidridă maleică albă cristalină și înțepătoare."),
        ("anhyd_succ", &[("(CH2COOH)2", "s")], &[("C4H4O3", "s"), ("H2O", "g")], false, "Thermal dehydration of succinic acid to succinic anhydride", "Deshidratarea termică a acidului succinic la anhidridă succinică", "200-235 C (or with Ac2O/SOCl2)", "200-235 C (sau cu Ac2O/SOCl2)", "Five-membered cyclic anhydride crystallizes cleanly as water escapes.", "Anhidrida ciclică cu cinci atomi cristalizează curat pe măsură ce apa se elimină."),
        // Cannizzaro disproportionations
        ("cann_hcho_na", &[("HCHO", "aq"), ("NaOH", "aq")], &[("HCOONa", "aq"), ("CH3OH", "aq")], false, "Cannizzaro disproportionation of formaldehyde with NaOH", "Reacția Cannizzaro a formaldehidei cu NaOH", "50-60 C, conc. aqueous NaOH", "50-60 C, NaOH apos concentrat", "Non-enolizable aldehyde disproportionates into sodium formate and methanol.", "Aldehida fără H alfa disproporționează în formiat de sodiu și metanol."),
        ("cann_hcho_k", &[("HCHO", "aq"), ("KOH", "aq")], &[("HCOOK", "aq"), ("CH3OH", "aq")], false, "Cannizzaro disproportionation of formaldehyde with KOH", "Reacția Cannizzaro a formaldehidei cu KOH", "50-60 C, conc. aqueous KOH", "50-60 C, KOH apos concentrat", "Concentrated potash drives self-redox yielding potassium formate and methanol.", "Hidroxidul de potasiu concentrat generează formiat de potasiu și metanol."),
        ("cann_benz_na", &[("C6H5CHO", "l"), ("NaOH", "aq")], &[("C6H5COONa", "aq"), ("C6H5CH2OH", "l")], false, "Cannizzaro disproportionation of benzaldehyde with NaOH", "Reacția Cannizzaro a benzaldehidei cu NaOH", "60-80 C, conc. aqueous NaOH", "60-80 C, NaOH apos concentrat", "Thick white emulsion forms yielding water-soluble sodium benzoate and benzyl alcohol.", "Se formează o emulsie albă dând benzoat de sodiu solubil și alcool benzilic."),
        ("cann_benz_k", &[("C6H5CHO", "l"), ("KOH", "aq")], &[("C6H5COOK", "aq"), ("C6H5CH2OH", "l")], false, "Cannizzaro disproportionation of benzaldehyde with KOH", "Reacția Cannizzaro a benzaldehidei cu KOH", "60-80 C, conc. aqueous KOH", "60-80 C, KOH apos concentrat", "Classic redox disproportionation yields potassium benzoate and benzyl alcohol.", "Disproporționarea redox clasică produce benzoat de potasiu și alcool benzilic."),
        ("cann_furf_na", &[("C4H3OCHO", "l"), ("NaOH", "aq")], &[("C4H3OCOONa", "aq"), ("C4H3OCH2OH", "l")], false, "Cannizzaro disproportionation of furfural with NaOH", "Reacția Cannizzaro a furfuralului cu NaOH", "20-40 C, conc. aqueous NaOH", "20-40 C, NaOH apos concentrat", "Biomass aldehyde disproportionates cleanly to sodium furoate and furfuryl alcohol.", "Aldehida din biomasă disproporționează curat în furoat de sodiu și alcool furfurilic."),
        // Oligomerizations & cyclotrimerizations
        ("olig_c2h2_benz", &[("C2H2", "g")], &[("C6H6", "l")], false, "Berthelot-Reppe cyclotrimerization of acetylene to benzene", "Ciclotrimerizarea Berthelot-Reppe a acetilenei la benzen", "400-500 C red-hot tube or Ni(CO)2(PPh3)2 catalyst", "Tub incandescent 400-500 C sau catalizator Ni(0)", "Exothermic [2+2+2] trimerization condenses gaseous acetylene into aromatic liquid benzene.", "Trimerizarea exotermă [2+2+2] condensează acetilena gazoasă în benzen lichid."),
        ("olig_c3h4_mes", &[("C3H4", "g")], &[("C6H3(CH3)3", "l")], false, "Cyclotrimerization of propyne to mesitylene", "Ciclotrimerizarea propinei la mesitilen", "Catalytic Co2(CO)8 / Ni(0) or hot H2SO4", "Catalizator Co2(CO)8 / Ni(0) sau H2SO4 cald", "Three propyne molecules cyclize into symmetrical 1,3,5-trimethylbenzene.", "Trei molecule de propină se ciclizează în 1,3,5-trimetilbenzen simetric."),
        ("olig_c2h4_c4", &[("C2H4", "g")], &[("C4H8", "g")], false, "Catalytic dimerization of ethene to 1-butene (Alphabutol)", "Dimerizarea catalitică a etenei la 1-butenă (Alphabutol)", "50-60 C, 20 atm, Ti(OBu)4/AlEt3 catalyst", "50-60 C, 20 atm, catalizator Ti(OBu)4/AlEt3", "Selective homogeneous dimerization yields high-purity LLDPE comonomer 1-butene.", "Dimerizarea omogenă selectivă produce comonomerul 1-butenă de puritate înaltă."),
        ("olig_c2h4_c6", &[("C2H4", "g")], &[("C6H12", "l")], false, "Selective trimerization of ethene to 1-hexene", "Trimerizarea selectivă a etenei la 1-hexenă", "80-115 C, 40 atm, Cr-pyrrole/PNP catalyst", "80-115 C, 40 atm, catalizator Cr-pirol/PNP", "Metallacycle catalysis converts ethene gas cleanly into liquid 1-hexene.", "Cataliza prin metalaciclu transformă etena gazoasă în 1-hexenă lichidă."),
        ("olig_c2h4_c8", &[("C2H4", "g")], &[("C8H16", "l")], false, "Selective tetramerization of ethene to 1-octene", "Tetramerizarea selectivă a etenei la 1-octenă", "60-90 C, 45 atm, Cr-PNP/MAO catalyst", "60-90 C, 45 atm, catalizator Cr-PNP/MAO", "Selective catalytic tetramerization produces 1-octene comonomer cleanly.", "Tetramerizarea catalitică selectivă produce curat 1-octenă."),
        ("olig_hcho_triox", &[("HCHO", "g")], &[("(CH2O)3", "s")], true, "Acid-catalyzed trimerization of formaldehyde to 1,3,5-trioxane", "Trimerizarea acidă a formaldehidei la 1,3,5-trioxan", "60-100 C, conc. H2SO4 catalyst", "60-100 C, catalizator H2SO4 conc.", "Cyclic white crystalline solid fuel trimer sublimes cleanly from formalin.", "Trimerul ciclic solid alb (combustibil solid) cristalizează curat din formol."),
        ("olig_ald_para", &[("CH3CHO", "l")], &[("(CH3CHO)3", "l")], true, "Acid-catalyzed trimerization of acetaldehyde to paraldehyde", "Trimerizarea acidă a acetaldehidei la paraldehidă", "0-25 C, trace conc. H2SO4", "0-25 C, urme de H2SO4 conc.", "Exothermic cyclotrimerization forms pleasant-smelling high-boiling cyclic triether.", "Ciclotrimerizarea exotermă formează trieterul ciclic cu punct de fierbere ridicat."),
    ];
    for &(slug, r, p, rev, en, ro, c_en, c_ro, o_en, o_ro) in CLASSICS {
        b.push(
            &format!("cls_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            r.iter().map(|&(f, ph)| sp(f, ph)).collect(),
            p.iter().map(|&(f, ph)| sp(f, ph)).collect(),
            rev,
            c_en.to_owned(),
            c_ro.to_owned(),
            None,
            o_en.to_owned(),
            o_ro.to_owned(),
        );
    }

    // E2 Dehydrohalogenation of haloalkanes (RX + KOH -> alkene + KX + H2O)
    const E2_SPECS: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
        ("c2", "C2H5", "C2H4", "g", "ethyl", "etil", "ethene / etenă"),
        ("c3", "C3H7", "C3H6", "g", "propyl", "propil", "propene / propenă"),
        ("c4", "C4H9", "C4H8", "g", "butyl", "butil", "1-butene / 1-butenă"),
        ("c5", "C5H11", "C5H10", "l", "pentyl", "pentil", "1-pentene / 1-pentenă"),
        ("c6", "C6H13", "C6H12", "l", "hexyl", "hexil", "1-hexene / 1-hexenă"),
    ];
    for &(slug, r, ene, ene_ph, r_en, r_ro, ene_names) in E2_SPECS {
        let (e_en, e_ro) = ene_names.split_once(" / ").unwrap();
        for &(xslug, x, x_en, x_ro, rx_ph) in &[
            ("cl", "Cl", "chloride", "clorurii", if slug == "c2" { "g" } else { "l" }),
            ("br", "Br", "bromide", "bromurii", "l"),
        ] {
            b.push(
                &format!("e2_{slug}_{xslug}"),
                format!("E2 dehydrohalogenation of {r_en} {x_en} with alcoholic KOH"),
                format!("Eliminare E2 (dehidrohalogenare) a {x_ro} de {r_ro} cu KOH alcoolic"),
                Organic,
                vec![sp(format!("{r}{x}"), rx_ph), sp("KOH", "aq")],
                vec![sp(ene, ene_ph), sp(format!("K{x}"), "s"), sp("H2O", "l")],
                false,
                "Reflux, concentrated ethanolic KOH".to_owned(),
                "Reflux, soluție alcoolică concentrată de KOH".to_owned(),
                None,
                format!("Concerted anti-periplanar E2 elimination precipitates white K{x} and liberates {e_en}."),
                format!("Eliminarea concertată E2 precipită K{x} alb și eliberează {e_ro}."),
            );
        }
    }

    // SN2 Syntheses (Kolbe nitrile, aqueous hydrolysis, thiol synthesis, Wurtz coupling)
    const SN2_SUBS: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
        ("mei", "CH3I", "CH3", "I", "l", "iodomethane", "iodometanului"),
        ("etbr", "C2H5Br", "C2H5", "Br", "l", "bromoethane", "bromoetanului"),
        ("prbr", "C3H7Br", "C3H7", "Br", "l", "1-bromopropane", "1-bromopropanului"),
        ("bubr", "C4H9Br", "C4H9", "Br", "l", "1-bromobutane", "1-bromobutanului"),
        ("pebr", "C5H11Br", "C5H11", "Br", "l", "1-bromopentane", "1-bromopentanului"),
        ("bncl", "C6H5CH2Cl", "C6H5CH2", "Cl", "l", "benzyl chloride", "clorurii de benzil"),
    ];
    for &(slug, rx, r, x, rx_ph, en, ro_gen) in SN2_SUBS {
        // Kolbe nitrile synthesis: RX + NaCN -> RCN + NaX
        b.push(
            &format!("sn2_cn_{slug}"),
            format!("Kolbe nitrile synthesis (SN2): {en} + NaCN"),
            format!("Sinteza Kolbe a nitrilului (SN2): reacția {ro_gen} cu NaCN"),
            Organic,
            vec![sp(rx, rx_ph), sp("NaCN", "aq")],
            vec![sp(format!("{r}CN"), "l"), sp(format!("Na{x}"), "aq")],
            false,
            "60-80 C, DMSO/DMF or aqueous ethanol, strict fume hood".to_owned(),
            "60-80 C, DMSO/DMF sau etanol apos, nișă strictă".to_owned(),
            None,
            format!("Clean SN2 carbon-chain extension by one carbon forms the nitrile and dissolved Na{x}."),
            format!("Extinderea SN2 a catenei cu un atom de carbon formează nitrilul și Na{x} dizolvat."),
        );
        // SN2 hydrolysis to alcohol: RX + NaOH -> ROH + NaX
        b.push(
            &format!("sn2_oh_{slug}"),
            format!("Nucleophilic hydrolysis of {en} with aqueous NaOH"),
            format!("Hidroliza nucleofilă a {ro_gen} cu NaOH apos"),
            Organic,
            vec![sp(rx, rx_ph), sp("NaOH", "aq")],
            vec![sp(format!("{r}OH"), "l"), sp(format!("Na{x}"), "aq")],
            false,
            "Reflux, dilute aqueous NaOH".to_owned(),
            "Reflux, NaOH apos diluat".to_owned(),
            None,
            format!("Hydroxide ion displaces {x}- cleanly converting {en} into the primary alcohol."),
            format!("Ionul hidroxid substituie {x}- transformând curat derivatul halogenat în alcool primar."),
        );
        // SN2 thiol synthesis: RX + NaSH -> RSH + NaX (for C1–C4)
        if matches!(slug, "mei" | "etbr" | "prbr" | "bubr") {
            let sh_ph = if slug == "mei" { "g" } else { "l" };
            b.push(
                &format!("sn2_sh_{slug}"),
                format!("Thiol synthesis (SN2): {en} + NaSH"),
                format!("Sinteza tiolului (SN2): reacția {ro_gen} cu NaSH"),
                Organic,
                vec![sp(rx, rx_ph), sp("NaSH", "aq")],
                vec![sp(format!("{r}SH"), sh_ph), sp(format!("Na{x}"), "aq")],
                false,
                "Reflux, ethanolic NaSH, fume hood".to_owned(),
                "Reflux, NaSH etanolic, nișă".to_owned(),
                None,
                "Strongly pungent mercaptan (thiol) forms smoothly via nucleophilic hydrosulfide attack.".to_owned(),
                "Se formează tiolul (mercaptanul) cu miros intens prin atac nucleofil al ionului hidrosulfură.".to_owned(),
            );
        }
    }

    // Wurtz & Wurtz-Fittig reductive couplings (2 RX + 2 Na -> R-R + 2 NaX)
    const WURTZ: &[(&str, &str, &str, &str, &str, &str, &str, &str)] = &[
        ("me", "CH3Cl", "g", "C2H6", "g", "NaCl", "Wurtz coupling of chloromethane to ethane", "Cuplarea Wurtz a clorometanului la etan"),
        ("et", "C2H5Br", "l", "C4H10", "g", "NaBr", "Wurtz coupling of bromoethane to butane", "Cuplarea Wurtz a bromoetanului la butan"),
        ("pr", "C3H7Br", "l", "C6H14", "l", "NaBr", "Wurtz coupling of 1-bromopropane to hexane", "Cuplarea Wurtz a 1-bromopropanului la hexan"),
        ("bu", "C4H9Br", "l", "C8H18", "l", "NaBr", "Wurtz coupling of 1-bromobutane to octane", "Cuplarea Wurtz a 1-bromobutanului la octan"),
        ("ph", "C6H5Br", "l", "C12H10", "s", "NaBr", "Fittig coupling of bromobenzene to biphenyl", "Cuplarea Fittig a bromobenzenului la bifenil"),
    ];
    for &(slug, rx, ph1, prod, ph2, salt, en, ro) in WURTZ {
        b.push(
            &format!("wurtz_{slug}"),
            en.to_owned(),
            ro.to_owned(),
            Organic,
            vec![sp(rx, ph1), sp("Na", "s")],
            vec![sp(prod, ph2), sp(salt, "s")],
            false,
            "Dry diethyl ether, metallic sodium wire, inert atmosphere".to_owned(),
            "Eter dietilic anhidru, sodiu metalic, atmosferă inertă".to_owned(),
            None,
            format!("Shiny metallic sodium reacts exothermically depositing white {salt} and symmetrical coupled product."),
            format!("Sodiul metalic reacționează exoterm depunând {salt} alb și produsul de cuplare simetric."),
        );
    }
}

/// Generates the full combustion & organic chemistry reaction catalog slice.
pub fn generate() -> Vec<GenReaction> {
    let mut b = Builder::new(1500);
    gen_combustion_hydrocarbons(&mut b);
    gen_combustion_oxygenates(&mut b);
    gen_combustion_acids_sugars_aromatics(&mut b);
    gen_combustion_amino_nitrogen_sulfur_propellants(&mut b);
    gen_esterification_and_saponification(&mut b);
    gen_hydrogenation(&mut b);
    gen_halogenation_hydrohalogenation_eas(&mut b);
    gen_hydration_dehydration_ethers_acyl_oxidations(&mut b);
    gen_fermentation_cracking_reforming_industrial_classics(&mut b);
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_combust_org_batch() {
        let items = generate();
        crate::rxn_gen::assert_valid_batch("combust_org", &items, 900);

        let combust_cnt = items.iter().filter(|r| r.category == Combustion).count();
        let org_cnt = items.iter().filter(|r| r.category == Organic).count();
        let curated: HashSet<_> = crate::reactions::REACTIONS
            .iter()
            .map(|r| crate::rxn_gen::eq_signature(r.reactants, r.products))
            .collect();
        let net_new = items
            .iter()
            .filter(|r| !curated.contains(&eq_signature_owned(&r.reactants, &r.products)))
            .count();
        println!(
            "combust_org: total={} (Combustion={}, Organic={}, net_new_vs_curated={})",
            items.len(),
            combust_cnt,
            org_cnt,
            net_new
        );
        assert!(combust_cnt >= 350, "expected >= 350 combustion reactions, got {combust_cnt}");
        assert!(org_cnt >= 550, "expected >= 550 organic reactions, got {org_cnt}");

        let id_set: HashSet<&str> = items.iter().map(|r| r.id.as_str()).collect();
        for aa in [
            "gly", "ala", "val", "leu", "ile", "pro", "phe", "trp", "met", "ser",
            "thr", "cys", "tyr", "asn", "gln", "asp", "glu", "lys", "arg", "his",
        ] {
            let key = format!("gen_org_cmb_aa_{aa}");
            assert!(id_set.contains(key.as_str()), "missing amino acid {key}");
        }
        for inorg in [
            "h2", "co", "nh3_n2", "nh3_no", "n2h4_o2", "h2s_so2", "cs2", "ph3",
            "sih4", "b2h6", "c2n2", "cos", "ash3", "geh4",
        ] {
            let key = format!("gen_org_cmb_inorg_{inorg}");
            assert!(id_set.contains(key.as_str()), "missing inorganic fuel {key}");
        }
        assert_eq!(
            items.iter().filter(|r| r.id.starts_with("gen_org_cmb_alkane_")).count(),
            24,
            "expected all C1-C24 alkanes"
        );
        assert_eq!(
            items.iter().filter(|r| r.id.starts_with("gen_org_cmb_alkene_")).count(),
            19,
            "expected all C2-C20 alkenes"
        );
        assert_eq!(
            items.iter().filter(|r| r.id.starts_with("gen_org_cmb_alkyne_")).count(),
            15,
            "expected all C2-C16 alkynes"
        );
        assert_eq!(
            items.iter().filter(|r| r.id.starts_with("gen_org_cmb_alc_")).count(),
            16,
            "expected all C1-C16 primary alcohols"
        );

        for r in &items {
            assert!(
                r.id.starts_with("gen_org_"),
                "id '{}' must start with gen_org_",
                r.id
            );
            for field in [&r.ro_name, &r.ro_conditions, &r.ro_observations] {
                assert!(
                    !field.contains('\u{015F}') && !field.contains('\u{0163}'),
                    "cedilla diacritic found in '{}': {field}",
                    r.id
                );
            }
        }
    }
}
