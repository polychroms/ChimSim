//! Programmatic synthesis, decomposition, calcination, dehydration & sulfide roasting catalog.
//!
//! Emits chemically authentic inorganic synthesis, ternary solid-state oxide-oxide, thermal
//! decomposition, hydrate dehydration, and metallurgical roasting presets with full English and
//! Romanian (`ă â î ș ț`) metadata.

use std::collections::HashSet;

use crate::reactions;
use crate::rxn_gen::{eq_signature, eq_signature_owned, ionic_formula, GenReaction};
use crate::types::ReactionCategory::{self, Decomposition, Synthesis, Thermal};

struct Emitter {
    items: Vec<GenReaction>,
    seen_eq: HashSet<(Vec<String>, Vec<String>)>,
    seen_id: HashSet<String>,
}

impl Emitter {
    fn new() -> Self {
        let mut seen_eq = HashSet::with_capacity(2048);
        for cur in reactions::REACTIONS {
            seen_eq.insert(eq_signature(cur.reactants, cur.products));
        }
        Self {
            items: Vec::with_capacity(1600),
            seen_eq,
            seen_id: HashSet::with_capacity(2048),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        slug: &str,
        name: String,
        ro_name: String,
        category: ReactionCategory,
        reactants: Vec<(String, &'static str)>,
        products: Vec<(String, &'static str)>,
        reversible: bool,
        conditions: String,
        ro_conditions: String,
        observations: String,
        ro_observations: String,
    ) {
        let sig = eq_signature_owned(&reactants, &products);
        if !self.seen_eq.insert(sig) {
            return;
        }
        let base_id = format!("gen_syn_{slug}");
        let mut id = base_id.clone();
        let mut suffix = 2usize;
        while !self.seen_id.insert(id.clone()) {
            id = format!("{base_id}_{suffix}");
            suffix += 1;
        }
        self.items.push(GenReaction {
            id,
            name,
            ro_name,
            category,
            reactants,
            products,
            reversible,
            conditions,
            ro_conditions,
            dh_kj_mol: None,
            observations,
            ro_observations,
        });
    }
}

fn s(formula: &str, phase: &'static str) -> (String, &'static str) {
    (formula.to_owned(), phase)
}

fn slugify(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if matches!(ch, '.' | '(' | ')' | '[' | ']' | '-' | '_' | ' ')
            && !out.ends_with('_')
            && !out.is_empty()
        {
            out.push('_');
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    out
}

pub fn generate() -> Vec<GenReaction> {
    let mut em = Emitter::new();

    // 1. Direct element-to-element synthesis
    emit_element_oxides(&mut em);
    emit_element_halides(&mut em);
    emit_element_chalcogenides(&mut em);
    emit_element_pnictides_hydrides_carbides(&mut em);

    // 2. Oxide hydration, anhydrides, ternary oxide-oxide salts & classic inorganic syntheses
    emit_oxide_hydrations(&mut em);
    emit_ternary_oxide_syntheses(&mut em);
    emit_classic_inorganic_syntheses(&mut em);

    // 3. Thermal decomposition, calcination, dehydration & sulfide roasting
    emit_carbonate_bicarbonate_decomps(&mut em);
    emit_hydroxide_oxoacid_dehydrations(&mut em);
    emit_nitrate_decomps(&mut em);
    emit_sulfate_sulfite_decomps(&mut em);
    emit_oxalate_decomps(&mut em);
    emit_oxyhalogen_peroxide_oxide_decomps(&mut em);
    emit_azide_hydride_halide_carbonyl_ammonium_decomps(&mut em);
    emit_hydrate_dehydrations(&mut em);
    emit_chalcogenide_roasting(&mut em);

    em.items
}

// ============================================================================
// 1. DIRECT ELEMENT-TO-ELEMENT SYNTHESIS
// ============================================================================

struct DirectSynthRow {
    elem: &'static str,
    elem_ph: &'static str,
    elem_en: &'static str,
    elem_ro: &'static str,
    prod: &'static str,
    prod_ph: &'static str,
    prod_en: &'static str,
    prod_ro: &'static str,
    cond_en: &'static str,
    cond_ro: &'static str,
    obs_en: &'static str,
    obs_ro: &'static str,
}

fn emit_element_oxides(em: &mut Emitter) {
    #[rustfmt::skip]
    const ROWS: &[DirectSynthRow] = &[
        DirectSynthRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "Li2O", prod_ph: "s", prod_en: "lithium oxide", prod_ro: "oxid de litiu", cond_en: "200-400 C, dry O2", cond_ro: "200-400 C, O2 uscat", obs_en: "Burns with a vivid crimson flame forming white crystalline Li2O.", obs_ro: "Arde cu flacără carmin intensă formând Li2O alb cristalin." },
        DirectSynthRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "Na2O2", prod_ph: "s", prod_en: "sodium peroxide", prod_ro: "peroxid de sodiu", cond_en: "130-200 C, excess dry O2", cond_ro: "130-200 C, exces de O2 uscat", obs_en: "Molten sodium burns bright yellow yielding pale-yellow Na2O2.", obs_ro: "Sodiul topit arde galben intens producând Na2O2 galben pal." },
        DirectSynthRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "Na2O", prod_ph: "s", prod_en: "sodium oxide", prod_ro: "oxid de sodiu", cond_en: "180 C, limited dry O2", cond_ro: "180 C, O2 uscat limitat", obs_en: "Controlled oxidation with limited oxygen yields white Na2O.", obs_ro: "Oxidarea controlată cu oxigen limitat produce Na2O alb." },
        DirectSynthRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "KO2", prod_ph: "s", prod_en: "potassium superoxide", prod_ro: "superoxid de potasiu", cond_en: "Warming in excess dry O2", cond_ro: "Încălzire în exces de O2 uscat", obs_en: "Burns with a lilac flame forming canary-yellow KO2 powder.", obs_ro: "Arde cu flacără liliachie formând pulbere galben-canar de KO2." },
        DirectSynthRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "K2O2", prod_ph: "s", prod_en: "potassium peroxide", prod_ro: "peroxid de potasiu", cond_en: "Controlled stoichiometric O2", cond_ro: "O2 stoechiometric controlat", obs_en: "Controlled oxidation of molten potassium gives yellow-white K2O2.", obs_ro: "Oxidarea controlată a potasiului topit dă K2O2 alb-gălbui." },
        DirectSynthRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "RbO2", prod_ph: "s", prod_en: "rubidium superoxide", prod_ro: "superoxid de rubidiu", cond_en: "Room temp, dry O2", cond_ro: "Temperatura camerei, O2 uscat", obs_en: "Ignites spontaneously in oxygen giving dark-orange RbO2.", obs_ro: "Se autoaprinde în oxigen formând RbO2 portocaliu închis." },
        DirectSynthRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "CsO2", prod_ph: "s", prod_en: "cesium superoxide", prod_ro: "superoxid de cesiu", cond_en: "Room temp, dry O2", cond_ro: "Temperatura camerei, O2 uscat", obs_en: "Pyrophoric reaction yielding yellow-orange CsO2 crystals.", obs_ro: "Reacție piroforică ce produce cristale galben-portocalii de CsO2." },
        DirectSynthRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "BeO", prod_ph: "s", prod_en: "beryllium oxide", prod_ro: "oxid de beriliu", cond_en: "600-800 C, O2", cond_ro: "600-800 C, O2", obs_en: "Powdered beryllium burns brilliantly leaving refractory white BeO.", obs_ro: "Pulberea de beriliu arde strălucitor lăsând BeO alb refractar." },
        DirectSynthRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaO", prod_ph: "s", prod_en: "calcium oxide", prod_ro: "oxid de calciu", cond_en: "Ignition in O2", cond_ro: "Aprindere în O2", obs_en: "Burns with a brick-red flame leaving white quicklime (CaO).", obs_ro: "Arde cu flacără roșu-cărămizie lăsând var nestins alb (CaO)." },
        DirectSynthRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrO", prod_ph: "s", prod_en: "strontium oxide", prod_ro: "oxid de stronțiu", cond_en: "Ignition in dry O2", cond_ro: "Aprindere în O2 uscat", obs_en: "Ignites with a bright carmine-red glow forming grayish-white SrO.", obs_ro: "Se aprinde cu strălucire roșu-carmin formând SrO alb-cenușiu." },
        DirectSynthRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaO", prod_ph: "s", prod_en: "barium oxide", prod_ro: "oxid de bariu", cond_en: "Ignition, stoichiometric O2", cond_ro: "Aprindere, O2 stoechiometric", obs_en: "Burns with a pale apple-green flame forming white BaO.", obs_ro: "Arde cu flacără verde-măr pal formând BaO alb." },
        DirectSynthRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaO2", prod_ph: "s", prod_en: "barium peroxide", prod_ro: "peroxid de bariu", cond_en: "500 C, excess O2", cond_ro: "500 C, exces de O2", obs_en: "Heated barium in excess oxygen produces grayish-white BaO2.", obs_ro: "Bariul încălzit în exces de oxigen produce BaO2 alb-cenușiu." },
        DirectSynthRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "Sc2O3", prod_ph: "s", prod_en: "scandium(III) oxide", prod_ro: "oxid de scandiu(III)", cond_en: "400-600 C, O2", cond_ro: "400-600 C, O2", obs_en: "Heated scandium oxidizes cleanly into white refractory Sc2O3.", obs_ro: "Scandiul încălzit se oxidează curat în Sc2O3 alb refractar." },
        DirectSynthRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "Y2O3", prod_ph: "s", prod_en: "yttrium(III) oxide", prod_ro: "oxid de ytriu(III)", cond_en: ">400 C, O2", cond_ro: ">400 C, O2", obs_en: "Turnings ignite incandescently leaving white yttria powder.", obs_ro: "Așchiile se aprind incandescent lăsând pulbere albă de ytriă." },
        DirectSynthRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "La2O3", prod_ph: "s", prod_en: "lanthanum(III) oxide", prod_ro: "oxid de lantan(III)", cond_en: "300-500 C, O2", cond_ro: "300-500 C, O2", obs_en: "Oxidizes readily into hygroscopic white lanthanum sesquioxide.", obs_ro: "Se oxidează ușor în sescvioxid alb higroscopic de lantan." },
        DirectSynthRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "CeO2", prod_ph: "s", prod_en: "cerium(IV) oxide", prod_ro: "dioxid de ceriu", cond_en: "150-300 C or spark, O2", cond_ro: "150-300 C sau scânteie, O2", obs_en: "Pyrophoric sparks oxidize cerium into pale-yellow ceria (CeO2).", obs_ro: "Scânteile piroforice oxidează ceriul în cerină galben pal (CeO2)." },
        DirectSynthRow { elem: "Pr", elem_ph: "s", elem_en: "Praseodymium", elem_ro: "Praseodim", prod: "Pr6O11", prod_ph: "s", prod_en: "praseodymium(III,IV) oxide", prod_ro: "oxid de praseodim(III,IV)", cond_en: "300-600 C, O2", cond_ro: "300-600 C, O2", obs_en: "Burns in oxygen yielding dark brown-black mixed-valence Pr6O11.", obs_ro: "Arde în oxigen producând Pr6O11 brun-negru cu valență mixtă." },
        DirectSynthRow { elem: "Nd", elem_ph: "s", elem_en: "Neodymium", elem_ro: "Neodim", prod: "Nd2O3", prod_ph: "s", prod_en: "neodymium(III) oxide", prod_ro: "oxid de neodim(III)", cond_en: "250-500 C, O2", cond_ro: "250-500 C, O2", obs_en: "Oxidizes exothermically forming light grayish-blue Nd2O3.", obs_ro: "Se oxidează exoterm formând Nd2O3 albastru-cenușiu deschis." },
        DirectSynthRow { elem: "Sm", elem_ph: "s", elem_en: "Samarium", elem_ro: "Samariu", prod: "Sm2O3", prod_ph: "s", prod_en: "samarium(III) oxide", prod_ro: "oxid de samariu(III)", cond_en: "200-500 C, O2", cond_ro: "200-500 C, O2", obs_en: "Ignites above 150 C yielding creamy-white Sm2O3.", obs_ro: "Se aprinde peste 150 C producând Sm2O3 alb-crem." },
        DirectSynthRow { elem: "Eu", elem_ph: "s", elem_en: "Europium", elem_ro: "Europiu", prod: "Eu2O3", prod_ph: "s", prod_en: "europium(III) oxide", prod_ro: "oxid de europiu(III)", cond_en: "150-350 C, O2", cond_ro: "150-350 C, O2", obs_en: "Reactive lanthanide burns rapidly giving pinkish-white Eu2O3.", obs_ro: "Lantanidul reactiv arde rapid dând Eu2O3 alb-rozaliu." },
        DirectSynthRow { elem: "Gd", elem_ph: "s", elem_en: "Gadolinium", elem_ro: "Gadoliniu", prod: "Gd2O3", prod_ph: "s", prod_en: "gadolinium(III) oxide", prod_ro: "oxid de gadoliniu(III)", cond_en: "400-600 C, O2", cond_ro: "400-600 C, O2", obs_en: "Oxidizes cleanly into dense white refractory Gd2O3.", obs_ro: "Se oxidează curat în Gd2O3 alb dens refractar." },
        DirectSynthRow { elem: "Tb", elem_ph: "s", elem_en: "Terbium", elem_ro: "Terbiu", prod: "Tb4O7", prod_ph: "s", prod_en: "terbium(III,IV) oxide", prod_ro: "oxid de terbiu(III,IV)", cond_en: "400-700 C, O2", cond_ro: "400-700 C, O2", obs_en: "Oxidation in oxygen yields dark-brown mixed-valence Tb4O7.", obs_ro: "Oxidarea în oxigen produce Tb4O7 brun închis cu valență mixtă." },
        DirectSynthRow { elem: "Dy", elem_ph: "s", elem_en: "Dysprosium", elem_ro: "Disprosiu", prod: "Dy2O3", prod_ph: "s", prod_en: "dysprosium(III) oxide", prod_ro: "oxid de disprosiu(III)", cond_en: "400-650 C, O2", cond_ro: "400-650 C, O2", obs_en: "Burns steadily leaving faintly yellowish-white Dy2O3.", obs_ro: "Arde constant lăsând Dy2O3 alb-gălbui pal." },
        DirectSynthRow { elem: "Ho", elem_ph: "s", elem_en: "Holmium", elem_ro: "Holmiu", prod: "Ho2O3", prod_ph: "s", prod_en: "holmium(III) oxide", prod_ro: "oxid de holmiu(III)", cond_en: "400-650 C, O2", cond_ro: "400-650 C, O2", obs_en: "Forms pale-yellow Ho2O3 that appears pink under fluorescent light.", obs_ro: "Formează Ho2O3 galben pal ce pare roz la lumină fluorescentă." },
        DirectSynthRow { elem: "Er", elem_ph: "s", elem_en: "Erbium", elem_ro: "Erbiu", prod: "Er2O3", prod_ph: "s", prod_en: "erbium(III) oxide", prod_ro: "oxid de erbiu(III)", cond_en: "450-700 C, O2", cond_ro: "450-700 C, O2", obs_en: "High-temperature oxidation produces rose-pink Er2O3 powder.", obs_ro: "Oxidarea la temperatură înaltă produce pulbere roz-trandafirie de Er2O3." },
        DirectSynthRow { elem: "Tm", elem_ph: "s", elem_en: "Thulium", elem_ro: "Tuliu", prod: "Tm2O3", prod_ph: "s", prod_en: "thulium(III) oxide", prod_ro: "oxid de tuliu(III)", cond_en: "400-650 C, O2", cond_ro: "400-650 C, O2", obs_en: "Burns in oxygen leaving pale greenish-white Tm2O3.", obs_ro: "Arde în oxigen lăsând Tm2O3 alb-verzui pal." },
        DirectSynthRow { elem: "Yb", elem_ph: "s", elem_en: "Ytterbium", elem_ro: "Yterbiu", prod: "Yb2O3", prod_ph: "s", prod_en: "ytterbium(III) oxide", prod_ro: "oxid de yterbiu(III)", cond_en: "400-650 C, O2", cond_ro: "400-650 C, O2", obs_en: "Oxidizes smoothly to pure white crystalline Yb2O3.", obs_ro: "Se oxidează lin în Yb2O3 alb pur cristalin." },
        DirectSynthRow { elem: "Lu", elem_ph: "s", elem_en: "Lutetium", elem_ro: "Lutețiu", prod: "Lu2O3", prod_ph: "s", prod_en: "lutetium(III) oxide", prod_ro: "oxid de lutețiu(III)", cond_en: "450-700 C, O2", cond_ro: "450-700 C, O2", obs_en: "Forms ultra-dense white ceramic lutetia (Lu2O3).", obs_ro: "Formează oxid de lutețiu (Lu2O3) ceramic alb ultradens." },
        DirectSynthRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "ThO2", prod_ph: "s", prod_en: "thorium(IV) oxide", prod_ro: "dioxid de toriu", cond_en: "350-600 C, O2", cond_ro: "350-600 C, O2", obs_en: "Burns with intense white incandescence yielding refractory ThO2.", obs_ro: "Arde cu incandescență albă intensă producând ThO2 refractar." },
        DirectSynthRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "U3O8", prod_ph: "s", prod_en: "triuranium octoxide", prod_ro: "octoxid de triuraniu", cond_en: "400-700 C, excess O2", cond_ro: "400-700 C, exces de O2", obs_en: "Finely divided uranium ignites forming olive-green to black U3O8.", obs_ro: "Uraniul fin divizat se aprinde formând U3O8 verde-măsliniu spre negru." },
        DirectSynthRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiO2", prod_ph: "s", prod_en: "titanium(IV) oxide", prod_ro: "dioxid de titan", cond_en: "600-1200 C, O2", cond_ro: "600-1200 C, O2", obs_en: "Burns with dazzling white sparks yielding brilliant white rutile TiO2.", obs_ro: "Arde cu scântei albe orbitoare producând TiO2 rutil alb strălucitor." },
        DirectSynthRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrO2", prod_ph: "s", prod_en: "zirconium(IV) oxide", prod_ro: "dioxid de zirconiu", cond_en: "500-900 C, O2", cond_ro: "500-900 C, O2", obs_en: "Powdered Zr burns intensely forming hard white ceramic zirconia.", obs_ro: "Pulberea de Zr arde intens formând zirconie ceramică albă dură." },
        DirectSynthRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfO2", prod_ph: "s", prod_en: "hafnium(IV) oxide", prod_ro: "dioxid de hafniu", cond_en: "550-900 C, O2", cond_ro: "550-900 C, O2", obs_en: "Finely divided hafnium ignites cleanly giving refractory white HfO2.", obs_ro: "Hafniul fin divizat se aprinde curat dând HfO2 alb refractar." },
        DirectSynthRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "V2O5", prod_ph: "s", prod_en: "vanadium(V) oxide", prod_ro: "pentoxid de vanadiu", cond_en: "600-700 C, excess O2", cond_ro: "600-700 C, exces de O2", obs_en: "Oxidizes exothermically into yellow-orange crystalline V2O5.", obs_ro: "Se oxidează exoterm în V2O5 cristalin galben-portocaliu." },
        DirectSynthRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "Nb2O5", prod_ph: "s", prod_en: "niobium(V) oxide", prod_ro: "pentoxid de niobiu", cond_en: "500-800 C, O2", cond_ro: "500-800 C, O2", obs_en: "Heated niobium oxidizes to dense white refractory Nb2O5.", obs_ro: "Niobiul încălzit se oxidează în Nb2O5 alb dens refractar." },
        DirectSynthRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "Ta2O5", prod_ph: "s", prod_en: "tantalum(V) oxide", prod_ro: "pentoxid de tantal", cond_en: "600-900 C, O2", cond_ro: "600-900 C, O2", obs_en: "Glows bright white in oxygen forming white high-k dielectric Ta2O5.", obs_ro: "Devine incandescent alb în oxigen formând Ta2O5 dielectric alb." },
        DirectSynthRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "Cr2O3", prod_ph: "s", prod_en: "chromium(III) oxide", prod_ro: "oxid de crom(III)", cond_en: "800-1100 C, O2", cond_ro: "800-1100 C, O2", obs_en: "Finely powdered chromium burns to olive-green Cr2O3 pigment.", obs_ro: "Cromul pulbere arde formând pigmentul Cr2O3 verde-măsliniu." },
        DirectSynthRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "MoO3", prod_ph: "s", prod_en: "molybdenum(VI) oxide", prod_ro: "trioxid de molibden", cond_en: "600-750 C, O2", cond_ro: "600-750 C, O2", obs_en: "Sublimes pale yellowish-white needles of MoO3 upon roasting.", obs_ro: "Sublimează ace alb-gălbui pal de MoO3 la încălzire în O2." },
        DirectSynthRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WO3", prod_ph: "s", prod_en: "tungsten(VI) oxide", prod_ro: "trioxid de wolfram", cond_en: "700-900 C, O2", cond_ro: "700-900 C, O2", obs_en: "Hot tungsten powder oxidizes into canary-yellow WO3.", obs_ro: "Pulberea fierbinte de wolfram se oxidează în WO3 galben-canar." },
        DirectSynthRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "Mn3O4", prod_ph: "s", prod_en: "manganese(II,III) oxide", prod_ro: "oxid de mangan(II,III)", cond_en: "800-1000 C, O2", cond_ro: "800-1000 C, O2", obs_en: "Manganese powder burns with bright sparks to brownish-black Mn3O4.", obs_ro: "Pulberea de mangan arde cu scântei dând Mn3O4 brun-negru." },
        DirectSynthRow { elem: "Re", elem_ph: "s", elem_en: "Rhenium", elem_ro: "Reniu", prod: "Re2O7", prod_ph: "s", prod_en: "rhenium(VII) oxide", prod_ro: "heptoxid de reniu", cond_en: "400-600 C, dry O2", cond_ro: "400-600 C, O2 uscat", obs_en: "Heated rhenium evolves volatile yellow vapor condensing as Re2O7.", obs_ro: "Reniul încălzit degajă vapori galbeni volatili ce condensează ca Re2O7." },
        DirectSynthRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeO", prod_ph: "s", prod_en: "iron(II) oxide (wustite)", prod_ro: "oxid de fier(II) (wüstită)", cond_en: ">600 C, low p(O2), rapid quench", cond_ro: ">600 C, p(O2) mică, călire rapidă", obs_en: "Controlled low-oxygen oxidation yields black non-magnetic FeO.", obs_ro: "Oxidarea controlată cu oxigen redus produce FeO negru nemagnetic." },
        DirectSynthRow { elem: "Ru", elem_ph: "s", elem_en: "Ruthenium", elem_ro: "Ruteniu", prod: "RuO2", prod_ph: "s", prod_en: "ruthenium(IV) oxide", prod_ro: "dioxid de ruteniu", cond_en: "800-1000 C, O2", cond_ro: "800-1000 C, O2", obs_en: "Ruthenium sponge oxidizes to blue-black conductive RuO2.", obs_ro: "Buretele de ruteniu se oxidează în RuO2 albastru-negru conductor." },
        DirectSynthRow { elem: "Os", elem_ph: "s", elem_en: "Osmium", elem_ro: "Osmiu", prod: "OsO4", prod_ph: "s", prod_en: "osmium(VIII) tetroxide", prod_ro: "tetroxid de osmiu", cond_en: "300-400 C, O2, fume hood", cond_ro: "300-400 C, O2, nișă", obs_en: "Osmium powder forms volatile pale-yellow pungent toxic OsO4.", obs_ro: "Pulberea de osmiu formează OsO4 galben pal volatil, înțepător și toxic." },
        DirectSynthRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "Co3O4", prod_ph: "s", prod_en: "cobalt(II,III) oxide", prod_ro: "oxid de cobalt(II,III)", cond_en: "500-800 C, air/O2", cond_ro: "500-800 C, aer/O2", obs_en: "Heated cobalt forms black spinel Co3O4 coating.", obs_ro: "Cobaltul încălzit formează un strat negru de spinel Co3O4." },
        DirectSynthRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoO", prod_ph: "s", prod_en: "cobalt(II) oxide", prod_ro: "oxid de cobalt(II)", cond_en: ">950 C, O2", cond_ro: ">950 C, O2", obs_en: "High-temperature oxidation yields olive-green CoO.", obs_ro: "Oxidarea la temperatură înaltă produce CoO verde-măsliniu." },
        DirectSynthRow { elem: "Rh", elem_ph: "s", elem_en: "Rhodium", elem_ro: "Rodiu", prod: "Rh2O3", prod_ph: "s", prod_en: "rhodium(III) oxide", prod_ro: "oxid de rodiu(III)", cond_en: "700-900 C, O2", cond_ro: "700-900 C, O2", obs_en: "Finely divided rhodium oxidizes slowly to dark-gray Rh2O3.", obs_ro: "Rodiul fin divizat se oxidează lent în Rh2O3 cenușiu închis." },
        DirectSynthRow { elem: "Ir", elem_ph: "s", elem_en: "Iridium", elem_ro: "Iridiu", prod: "IrO2", prod_ph: "s", prod_en: "iridium(IV) oxide", prod_ro: "dioxid de iridiu", cond_en: "800-1000 C, O2", cond_ro: "800-1000 C, O2", obs_en: "Iridium powder forms blue-black conductive IrO2 crystals.", obs_ro: "Pulberea de iridiu formează cristale albastru-negre conductoare de IrO2." },
        DirectSynthRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiO", prod_ph: "s", prod_en: "nickel(II) oxide", prod_ro: "oxid de nichel(II)", cond_en: "600-900 C, O2", cond_ro: "600-900 C, O2", obs_en: "Nickel powder oxidizes into greenish-gray crystalline NiO.", obs_ro: "Pulberea de nichel se oxidează în NiO cristalin gri-verzui." },
        DirectSynthRow { elem: "Pd", elem_ph: "s", elem_en: "Palladium", elem_ro: "Paladiu", prod: "PdO", prod_ph: "s", prod_en: "palladium(II) oxide", prod_ro: "oxid de paladiu(II)", cond_en: "600-750 C, O2", cond_ro: "600-750 C, O2", obs_en: "Palladium sponge develops a dark-black catalytic PdO layer.", obs_ro: "Buretele de paladiu formează un strat negru catalitic de PdO." },
        DirectSynthRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "Cu2O", prod_ph: "s", prod_en: "copper(I) oxide (cuprite)", prod_ro: "oxid de cupru(I) (cuprit)", cond_en: ">1025 C or limited O2", cond_ro: ">1025 C sau O2 limitat", obs_en: "Forms brick-red semiconductor cuprite (Cu2O) scale.", obs_ro: "Formează strat roșu-cărămiziu semiconductor de cuprit (Cu2O)." },
        DirectSynthRow { elem: "Zn", elem_ph: "s", elem_en: "Zinc", elem_ro: "Zinc", prod: "ZnO", prod_ph: "s", prod_en: "zinc oxide", prod_ro: "oxid de zinc", cond_en: "500-900 C, ignition in O2", cond_ro: "500-900 C, aprindere în O2", obs_en: "Burns with a bright blue-green flame throwing white ZnO floc (yellow when hot).", obs_ro: "Arde cu flacără albastru-verde strălucitoare aruncând fulgi albi de ZnO (galbeni la cald)." },
        DirectSynthRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "CdO", prod_ph: "s", prod_en: "cadmium oxide", prod_ro: "oxid de cadmiu", cond_en: "450-700 C, O2, fume hood", cond_ro: "450-700 C, O2, nișă", obs_en: "Burns with a reddish glow emitting brown toxic CdO fume.", obs_ro: "Arde cu strălucire roșiatică degajând fum brun toxic de CdO." },
        DirectSynthRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "HgO", prod_ph: "s", prod_en: "mercury(II) oxide (Lavoisier)", prod_ro: "oxid de mercur(II) (Lavoisier)", cond_en: "350 C, O2, prolonged heating", cond_ro: "350 C, O2, încălzire prelungită", obs_en: "Silvery liquid mercury slowly coats with red-orange HgO scales.", obs_ro: "Mercurul lichid argintiu se acoperă lent cu solzi roșu-portocalii de HgO." },
        DirectSynthRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "B2O3", prod_ph: "s", prod_en: "boron trioxide", prod_ro: "trioxid de bor", cond_en: "700-900 C, O2", cond_ro: "700-900 C, O2", obs_en: "Amorphous boron burns with a green flame forming glassy B2O3.", obs_ro: "Borul amorf arde cu flacără verde formând B2O3 sticlos." },
        DirectSynthRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "Ga2O3", prod_ph: "s", prod_en: "gallium(III) oxide", prod_ro: "oxid de galiu(III)", cond_en: "600-900 C, O2", cond_ro: "600-900 C, O2", obs_en: "Molten gallium oxidizes cleanly into white wide-bandgap Ga2O3.", obs_ro: "Galiul topit se oxidează curat în Ga2O3 alb semiconductor." },
        DirectSynthRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "In2O3", prod_ph: "s", prod_en: "indium(III) oxide", prod_ro: "oxid de indiu(III)", cond_en: "700-850 C, O2", cond_ro: "700-850 C, O2", obs_en: "Burns with a violet-blue flame yielding pale-yellow In2O3.", obs_ro: "Arde cu flacără albastru-violet producând In2O3 galben pal." },
        DirectSynthRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "Tl2O", prod_ph: "s", prod_en: "thallium(I) oxide", prod_ro: "oxid de taliu(I)", cond_en: "300-500 C, limited O2", cond_ro: "300-500 C, O2 limitat", obs_en: "Oxidizes readily forming black hygroscopic Tl2O.", obs_ro: "Se oxidează ușor formând Tl2O negru higroscopic." },
        DirectSynthRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "Tl2O3", prod_ph: "s", prod_en: "thallium(III) oxide", prod_ro: "oxid de taliu(III)", cond_en: "600-700 C, excess O2", cond_ro: "600-700 C, exces de O2", obs_en: "Burns with a vivid green flame giving dark-brown Tl2O3.", obs_ro: "Arde cu flacără verde intensă dând Tl2O3 brun închis." },
        DirectSynthRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "SiO2", prod_ph: "s", prod_en: "silicon dioxide (silica)", prod_ro: "dioxid de siliciu (silice)", cond_en: "900-1200 C, dry O2", cond_ro: "900-1200 C, O2 uscat", obs_en: "Thermal oxidation grows a transparent insulating SiO2 layer.", obs_ro: "Oxidarea termică formează un strat transparent izolator de SiO2." },
        DirectSynthRow { elem: "Ge", elem_ph: "s", elem_en: "Germanium", elem_ro: "Germaniu", prod: "GeO2", prod_ph: "s", prod_en: "germanium(IV) oxide", prod_ro: "dioxid de germaniu", cond_en: "600-800 C, O2", cond_ro: "600-800 C, O2", obs_en: "Germanium powder oxidizes smoothly into white GeO2.", obs_ro: "Pulberea de germaniu se oxidează lin în GeO2 alb." },
        DirectSynthRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnO2", prod_ph: "s", prod_en: "tin(IV) oxide (cassiterite)", prod_ro: "dioxid de staniu (casiterit)", cond_en: "600-900 C, O2", cond_ro: "600-900 C, O2", obs_en: "Molten tin burns with a pale-white flame leaving white SnO2.", obs_ro: "Staniul topit arde cu flacără alb-pală lăsând SnO2 alb." },
        DirectSynthRow { elem: "Pb", elem_ph: "s", elem_en: "Lead", elem_ro: "Plumb", prod: "PbO", prod_ph: "s", prod_en: "lead(II) oxide (litharge)", prod_ro: "oxid de plumb(II) (litargă)", cond_en: "600-800 C, air/O2", cond_ro: "600-800 C, aer/O2", obs_en: "Molten lead forms a yellow-orange crust of litharge (PbO).", obs_ro: "Plumbul topit formează o crustă galben-portocalie de litargă (PbO)." },
        DirectSynthRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "P4O6", prod_ph: "s", prod_en: "phosphorus(III) oxide", prod_ro: "trioxid de fosfor (P4O6)", cond_en: "45-50 C, limited dry O2", cond_ro: "45-50 C, O2 uscat limitat", obs_en: "Gentle oxygen-starved combustion yields waxy white volatile P4O6.", obs_ro: "Arderea blândă cu oxigen limitat dă P4O6 alb ceros volatil." },
        DirectSynthRow { elem: "As", elem_ph: "s", elem_en: "Arsenic", elem_ro: "Arsen", prod: "As2O3", prod_ph: "s", prod_en: "arsenic(III) oxide", prod_ro: "trioxid de arsen", cond_en: "300-450 C, O2, fume hood", cond_ro: "300-450 C, O2, nișă", obs_en: "Burns with a pale-blue flame emitting white toxic As2O3 smoke.", obs_ro: "Arde cu flacără albastru pal degajând fum alb toxic de As2O3." },
        DirectSynthRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "Sb2O3", prod_ph: "s", prod_en: "antimony(III) oxide", prod_ro: "trioxid de stibiu", cond_en: "500-700 C, O2", cond_ro: "500-700 C, O2", obs_en: "Molten antimony glows white forming dense white Sb2O3 fumes.", obs_ro: "Stibiul topit strălucește alb formând fum dens alb de Sb2O3." },
        DirectSynthRow { elem: "Bi", elem_ph: "s", elem_en: "Bismuth", elem_ro: "Bismut", prod: "Bi2O3", prod_ph: "s", prod_en: "bismuth(III) oxide", prod_ro: "oxid de bismut(III)", cond_en: "600-800 C, O2", cond_ro: "600-800 C, O2", obs_en: "Burns with a bluish flame yielding bright-yellow Bi2O3 powder.", obs_ro: "Arde cu flacără albăstruie producând pulbere galben intens de Bi2O3." },
        DirectSynthRow { elem: "Se", elem_ph: "s", elem_en: "Selenium", elem_ro: "Seleniu", prod: "SeO2", prod_ph: "s", prod_en: "selenium dioxide", prod_ro: "dioxid de seleniu", cond_en: "300-400 C, O2, fume hood", cond_ro: "300-400 C, O2, nișă", obs_en: "Burns with a vivid azure-blue flame depositing white SeO2 needles.", obs_ro: "Arde cu flacără albastru-azur intens depunând ace albe de SeO2." },
        DirectSynthRow { elem: "Te", elem_ph: "s", elem_en: "Tellurium", elem_ro: "Telur", prod: "TeO2", prod_ph: "s", prod_en: "tellurium dioxide", prod_ro: "dioxid de telur", cond_en: "450-600 C, O2", cond_ro: "450-600 C, O2", obs_en: "Burns with a greenish-blue flame leaving white crystalline TeO2.", obs_ro: "Arde cu flacără albastru-verzuie lăsând TeO2 alb cristalin." },
    ];

    for r in ROWS {
        em.push(
            &format!("el_o2_{}_{}", slugify(r.elem), slugify(r.prod)),
            format!("{} + Oxygen ({})", r.elem_en, r.prod_en),
            format!("{} + Oxigen ({})", r.elem_ro, r.prod_ro),
            Synthesis,
            vec![s(r.elem, r.elem_ph), s("O2", "g")],
            vec![s(r.prod, r.prod_ph)],
            false,
            r.cond_en.to_owned(),
            r.cond_ro.to_owned(),
            r.obs_en.to_owned(),
            r.obs_ro.to_owned(),
        );
    }
}

struct HalideRow {
    elem: &'static str,
    elem_ph: &'static str,
    elem_en: &'static str,
    elem_ro: &'static str,
    prod: &'static str,
    prod_ph: &'static str,
    prod_en: &'static str,
    prod_ro: &'static str,
    color_en: &'static str,
    color_ro: &'static str,
}

fn emit_halogen_batch(
    em: &mut Emitter,
    hal_sym: &'static str,
    hal_ph: &'static str,
    hal_en: &'static str,
    hal_ro: &'static str,
    slug_tag: &'static str,
    cond_en: &'static str,
    cond_ro: &'static str,
    verb_en: &'static str,
    verb_ro: &'static str,
    rows: &[HalideRow],
) {
    for r in rows {
        em.push(
            &format!("el_{}_{}_{}", slug_tag, slugify(r.elem), slugify(r.prod)),
            format!("{} + {} ({})", r.elem_en, hal_en, r.prod_en),
            format!("{} + {} ({})", r.elem_ro, hal_ro, r.prod_ro),
            Synthesis,
            vec![s(r.elem, r.elem_ph), s(hal_sym, hal_ph)],
            vec![s(r.prod, r.prod_ph)],
            false,
            cond_en.to_owned(),
            cond_ro.to_owned(),
            format!("{} {} {} ({}).", r.elem_en, verb_en, r.color_en, r.prod),
            format!("{} {} {} ({}).", r.elem_ro, verb_ro, r.color_ro, r.prod),
        );
    }
}

fn emit_element_halides(em: &mut Emitter) {
    // --- Fluorides (+ F2) ---
    #[rustfmt::skip]
    const FLUORIDES: &[HalideRow] = &[
        HalideRow { elem: "H2", elem_ph: "g", elem_en: "Hydrogen", elem_ro: "Hidrogen", prod: "HF", prod_ph: "g", prod_en: "hydrogen fluoride", prod_ro: "acid fluorhidric gazos", color_en: "colorless fuming gas", color_ro: "gaz incolor fumegând" },
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "LiF", prod_ph: "s", prod_en: "lithium fluoride", prod_ro: "fluorură de litiu", color_en: "white ionic salt", color_ro: "sare ionică albă" },
        HalideRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "NaF", prod_ph: "s", prod_en: "sodium fluoride", prod_ro: "fluorură de sodiu", color_en: "white crystalline salt", color_ro: "sare cristalină albă" },
        HalideRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "KF", prod_ph: "s", prod_en: "potassium fluoride", prod_ro: "fluorură de potasiu", color_en: "white deliquescent salt", color_ro: "sare albă delicvescentă" },
        HalideRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "RbF", prod_ph: "s", prod_en: "rubidium fluoride", prod_ro: "fluorură de rubidiu", color_en: "white crystalline solid", color_ro: "solid cristalin alb" },
        HalideRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "CsF", prod_ph: "s", prod_en: "cesium fluoride", prod_ro: "fluorură de cesiu", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "BeF2", prod_ph: "s", prod_en: "beryllium fluoride", prod_ro: "fluorură de beriliu", color_en: "glassy white solid", color_ro: "solid alb sticlos" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgF2", prod_ph: "s", prod_en: "magnesium fluoride", prod_ro: "fluorură de magneziu", color_en: "white optical crystal", color_ro: "cristal optic alb" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaF2", prod_ph: "s", prod_en: "calcium fluoride (fluorite)", prod_ro: "fluorură de calciu (fluorină)", color_en: "white insoluble fluorite", color_ro: "fluorină albă insolubilă" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrF2", prod_ph: "s", prod_en: "strontium fluoride", prod_ro: "fluorură de stronțiu", color_en: "white crystalline powder", color_ro: "pulbere cristalină albă" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaF2", prod_ph: "s", prod_en: "barium fluoride", prod_ro: "fluorură de bariu", color_en: "dense white solid", color_ro: "solid alb dens" },
        HalideRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "ScF3", prod_ph: "s", prod_en: "scandium(III) fluoride", prod_ro: "fluorură de scandiu(III)", color_en: "white ionic powder", color_ro: "pulbere ionică albă" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YF3", prod_ph: "s", prod_en: "yttrium(III) fluoride", prod_ro: "fluorură de ytriu(III)", color_en: "white refractory solid", color_ro: "solid alb refractar" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaF3", prod_ph: "s", prod_en: "lanthanum(III) fluoride", prod_ro: "fluorură de lantan(III)", color_en: "white insoluble solid", color_ro: "solid alb insolubil" },
        HalideRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "CeF4", prod_ph: "s", prod_en: "cerium(IV) fluoride", prod_ro: "tetrafluorură de ceriu", color_en: "white oxidizing solid", color_ro: "solid alb oxidant" },
        HalideRow { elem: "Nd", elem_ph: "s", elem_en: "Neodymium", elem_ro: "Neodim", prod: "NdF3", prod_ph: "s", prod_en: "neodymium(III) fluoride", prod_ro: "fluorură de neodim(III)", color_en: "pale-violet crystalline solid", color_ro: "solid cristalin violet pal" },
        HalideRow { elem: "Sm", elem_ph: "s", elem_en: "Samarium", elem_ro: "Samariu", prod: "SmF3", prod_ph: "s", prod_en: "samarium(III) fluoride", prod_ro: "fluorură de samariu(III)", color_en: "pale-yellow powder", color_ro: "pulbere galben pal" },
        HalideRow { elem: "Eu", elem_ph: "s", elem_en: "Europium", elem_ro: "Europiu", prod: "EuF3", prod_ph: "s", prod_en: "europium(III) fluoride", prod_ro: "fluorură de europiu(III)", color_en: "white luminescent powder", color_ro: "pulbere albă luminescentă" },
        HalideRow { elem: "Gd", elem_ph: "s", elem_en: "Gadolinium", elem_ro: "Gadoliniu", prod: "GdF3", prod_ph: "s", prod_en: "gadolinium(III) fluoride", prod_ro: "fluorură de gadoliniu(III)", color_en: "white crystalline solid", color_ro: "solid cristalin alb" },
        HalideRow { elem: "Yb", elem_ph: "s", elem_en: "Ytterbium", elem_ro: "Yterbiu", prod: "YbF3", prod_ph: "s", prod_en: "ytterbium(III) fluoride", prod_ro: "fluorură de yterbiu(III)", color_en: "white dense solid", color_ro: "solid alb dens" },
        HalideRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "ThF4", prod_ph: "s", prod_en: "thorium(IV) fluoride", prod_ro: "tetrafluorură de toriu", color_en: "white high-melting powder", color_ro: "pulbere albă greu fuzibilă" },
        HalideRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "UF6", prod_ph: "g", prod_en: "uranium(VI) fluoride", prod_ro: "hexafluorură de uraniu", color_en: "volatile white-vapor hexafluoride", color_ro: "hexafluorură volatilă cu vapori albi" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiF4", prod_ph: "s", prod_en: "titanium(IV) fluoride", prod_ro: "tetrafluorură de titan", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrF4", prod_ph: "s", prod_en: "zirconium(IV) fluoride", prod_ro: "tetrafluorură de zirconiu", color_en: "white sublimable solid", color_ro: "solid alb sublimabil" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfF4", prod_ph: "s", prod_en: "hafnium(IV) fluoride", prod_ro: "tetrafluorură de hafniu", color_en: "white crystalline powder", color_ro: "pulbere cristalină albă" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VF5", prod_ph: "l", prod_en: "vanadium(V) fluoride", prod_ro: "pentafluorură de vanadiu", color_en: "colorless volatile liquid", color_ro: "lichid incolor volatil" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbF5", prod_ph: "s", prod_en: "niobium(V) fluoride", prod_ro: "pentafluorură de niobiu", color_en: "colorless volatile crystals", color_ro: "cristale incolore volatile" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaF5", prod_ph: "s", prod_en: "tantalum(V) fluoride", prod_ro: "pentafluorură de tantal", color_en: "white volatile crystals", color_ro: "cristale albe volatile" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "CrF3", prod_ph: "s", prod_en: "chromium(III) fluoride", prod_ro: "fluorură de crom(III)", color_en: "bright-green crystalline solid", color_ro: "solid cristalin verde strălucitor" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "MoF6", prod_ph: "l", prod_en: "molybdenum(VI) fluoride", prod_ro: "hexafluorură de molibden", color_en: "colorless low-boiling liquid", color_ro: "lichid incolor foarte volatil" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WF6", prod_ph: "g", prod_en: "tungsten(VI) fluoride", prod_ro: "hexafluorură de wolfram", color_en: "ultra-dense colorless gas", color_ro: "gaz incolor ultradens" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "MnF3", prod_ph: "s", prod_en: "manganese(III) fluoride", prod_ro: "fluorură de mangan(III)", color_en: "purplish-pink oxidizing solid", color_ro: "solid oxidant roz-violaceu" },
        HalideRow { elem: "Re", elem_ph: "s", elem_en: "Rhenium", elem_ro: "Reniu", prod: "ReF6", prod_ph: "l", prod_en: "rhenium(VI) fluoride", prod_ro: "hexafluorură de reniu", color_en: "pale-yellow volatile liquid", color_ro: "lichid galben pal volatil" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeF3", prod_ph: "s", prod_en: "iron(III) fluoride", prod_ro: "fluorură de fier(III)", color_en: "pale-green crystalline solid", color_ro: "solid cristalin verde pal" },
        HalideRow { elem: "Ru", elem_ph: "s", elem_en: "Ruthenium", elem_ro: "Ruteniu", prod: "RuF5", prod_ph: "s", prod_en: "ruthenium(V) fluoride", prod_ro: "pentafluorură de ruteniu", color_en: "dark-green volatile solid", color_ro: "solid volatil verde închis" },
        HalideRow { elem: "Os", elem_ph: "s", elem_en: "Osmium", elem_ro: "Osmiu", prod: "OsF6", prod_ph: "l", prod_en: "osmium(VI) fluoride", prod_ro: "hexafluorură de osmiu", color_en: "yellow volatile solid/liquid", color_ro: "compus galben volatil" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoF3", prod_ph: "s", prod_en: "cobalt(III) fluoride", prod_ro: "fluorură de cobalt(III)", color_en: "light-brown fluorinating solid", color_ro: "solid brun deschis fluorurant" },
        HalideRow { elem: "Ir", elem_ph: "s", elem_en: "Iridium", elem_ro: "Iridiu", prod: "IrF6", prod_ph: "s", prod_en: "iridium(VI) fluoride", prod_ro: "hexafluorură de iridiu", color_en: "bright-yellow volatile solid", color_ro: "solid galben intens volatil" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiF2", prod_ph: "s", prod_en: "nickel(II) fluoride", prod_ro: "fluorură de nichel(II)", color_en: "yellowish-green passivating solid", color_ro: "solid galben-verzui pasivant" },
        HalideRow { elem: "Pt", elem_ph: "s", elem_en: "Platinum", elem_ro: "Platină", prod: "PtF6", prod_ph: "s", prod_en: "platinum(VI) fluoride", prod_ro: "hexafluorură de platină", color_en: "deep-red volatile super-oxidizer", color_ro: "superoxidant volatil roșu închis" },
        HalideRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "CuF2", prod_ph: "s", prod_en: "copper(II) fluoride", prod_ro: "fluorură de cupru(II)", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Ag", elem_ph: "s", elem_en: "Silver", elem_ro: "Argint", prod: "AgF2", prod_ph: "s", prod_en: "silver(II) fluoride", prod_ro: "difluorură de argint", color_en: "dark-brown paramagnetic solid", color_ro: "solid brun închis paramagnetic" },
        HalideRow { elem: "Au", elem_ph: "s", elem_en: "Gold", elem_ro: "Aur", prod: "AuF3", prod_ph: "s", prod_en: "gold(III) fluoride", prod_ro: "trifluorură de aur", color_en: "orange-yellow crystalline solid", color_ro: "solid cristalin galben-portocaliu" },
        HalideRow { elem: "Zn", elem_ph: "s", elem_en: "Zinc", elem_ro: "Zinc", prod: "ZnF2", prod_ph: "s", prod_en: "zinc fluoride", prod_ro: "fluorură de zinc", color_en: "white rutile-type solid", color_ro: "solid alb de tip rutil" },
        HalideRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "CdF2", prod_ph: "s", prod_en: "cadmium fluoride", prod_ro: "fluorură de cadmiu", color_en: "white cubic crystals", color_ro: "cristale cubice albe" },
        HalideRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "HgF2", prod_ph: "s", prod_en: "mercury(II) fluoride", prod_ro: "fluorură de mercur(II)", color_en: "white moisture-sensitive solid", color_ro: "solid alb sensibil la umiditate" },
        HalideRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "BF3", prod_ph: "g", prod_en: "boron trifluoride", prod_ro: "trifluorură de bor", color_en: "pungent colorless Lewis-acid gas", color_ro: "gaz incolor înțepător acid Lewis" },
        HalideRow { elem: "Al", elem_ph: "s", elem_en: "Aluminum", elem_ro: "Aluminiu", prod: "AlF3", prod_ph: "s", prod_en: "aluminum fluoride", prod_ro: "fluorură de aluminiu", color_en: "white high-melting ionic solid", color_ro: "solid ionic alb greu fuzibil" },
        HalideRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "GaF3", prod_ph: "s", prod_en: "gallium(III) fluoride", prod_ro: "fluorură de galiu(III)", color_en: "white refractory powder", color_ro: "pulbere albă refractară" },
        HalideRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "InF3", prod_ph: "s", prod_en: "indium(III) fluoride", prod_ro: "fluorură de indiu(III)", color_en: "white crystalline solid", color_ro: "solid cristalin alb" },
        HalideRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "TlF3", prod_ph: "s", prod_en: "thallium(III) fluoride", prod_ro: "trifluorură de taliu", color_en: "white moisture-sensitive powder", color_ro: "pulbere albă sensibilă la umiditate" },
        HalideRow { elem: "C", elem_ph: "s", elem_en: "Carbon", elem_ro: "Carbon", prod: "CF4", prod_ph: "g", prod_en: "carbon tetrafluoride", prod_ro: "tetrafluorură de carbon", color_en: "inert colorless gas", color_ro: "gaz incolor inert" },
        HalideRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "SiF4", prod_ph: "g", prod_en: "silicon tetrafluoride", prod_ro: "tetrafluorură de siliciu", color_en: "colorless fuming gas", color_ro: "gaz incolor fumegând" },
        HalideRow { elem: "Ge", elem_ph: "s", elem_en: "Germanium", elem_ro: "Germaniu", prod: "GeF4", prod_ph: "g", prod_en: "germanium(IV) fluoride", prod_ro: "tetrafluorură de germaniu", color_en: "colorless sharp-smelling gas", color_ro: "gaz incolor cu miros înțepător" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnF4", prod_ph: "s", prod_en: "tin(IV) fluoride", prod_ro: "tetrafluorură de staniu", color_en: "white polymeric solid", color_ro: "solid polimeric alb" },
        HalideRow { elem: "Pb", elem_ph: "s", elem_en: "Lead", elem_ro: "Plumb", prod: "PbF4", prod_ph: "s", prod_en: "lead(IV) fluoride", prod_ro: "tetrafluorură de plumb", color_en: "white oxidizing crystals", color_ro: "cristale albe oxidante" },
        HalideRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "PF5", prod_ph: "g", prod_en: "phosphorus pentafluoride", prod_ro: "pentafluorură de fosfor", color_en: "colorless fuming gas", color_ro: "gaz incolor fumegând" },
        HalideRow { elem: "As", elem_ph: "s", elem_en: "Arsenic", elem_ro: "Arsen", prod: "AsF5", prod_ph: "g", prod_en: "arsenic(V) fluoride", prod_ro: "pentafluorură de arsen", color_en: "colorless toxic Lewis-acid gas", color_ro: "gaz incolor toxic acid Lewis" },
        HalideRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "SbF5", prod_ph: "l", prod_en: "antimony(V) fluoride", prod_ro: "pentafluorură de stibiu", color_en: "viscous colorless superacid liquid", color_ro: "lichid vâscos incolor superacid" },
        HalideRow { elem: "Bi", elem_ph: "s", elem_en: "Bismuth", elem_ro: "Bismut", prod: "BiF5", prod_ph: "s", prod_en: "bismuth(V) fluoride", prod_ro: "pentafluorură de bismut", color_en: "white volatile oxidizing needles", color_ro: "ace albe volatile oxidante" },
        HalideRow { elem: "S", elem_ph: "s", elem_en: "Sulfur", elem_ro: "Sulf", prod: "SF6", prod_ph: "g", prod_en: "sulfur hexafluoride", prod_ro: "hexafluorură de sulf", color_en: "dense inert insulating gas", color_ro: "gaz izolator dens și inert" },
        HalideRow { elem: "Se", elem_ph: "s", elem_en: "Selenium", elem_ro: "Seleniu", prod: "SeF6", prod_ph: "g", prod_en: "selenium hexafluoride", prod_ro: "hexafluorură de seleniu", color_en: "colorless toxic gas", color_ro: "gaz incolor toxic" },
        HalideRow { elem: "Te", elem_ph: "s", elem_en: "Tellurium", elem_ro: "Telur", prod: "TeF6", prod_ph: "g", prod_en: "tellurium hexafluoride", prod_ro: "hexafluorură de telur", color_en: "colorless foul-smelling gas", color_ro: "gaz incolor cu miros neplăcut" },
        HalideRow { elem: "Cl2", elem_ph: "g", elem_en: "Chlorine", elem_ro: "Clor", prod: "ClF3", prod_ph: "g", prod_en: "chlorine trifluoride", prod_ro: "trifluorură de clor", color_en: "pale greenish-yellow hypergolic gas", color_ro: "gaz hipergolic galben-verzui pal" },
        HalideRow { elem: "Cl2", elem_ph: "g", elem_en: "Chlorine", elem_ro: "Clor", prod: "ClF", prod_ph: "g", prod_en: "chlorine monofluoride", prod_ro: "monofluorură de clor", color_en: "colorless reactive interhalogen gas", color_ro: "gaz interhalogenic incolor reactiv" },
        HalideRow { elem: "Br2", elem_ph: "l", elem_en: "Bromine", elem_ro: "Brom", prod: "BrF3", prod_ph: "l", prod_en: "bromine trifluoride", prod_ro: "trifluorură de brom", color_en: "straw-colored fuming liquid", color_ro: "lichid galben-pai fumegând" },
        HalideRow { elem: "Br2", elem_ph: "l", elem_en: "Bromine", elem_ro: "Brom", prod: "BrF5", prod_ph: "l", prod_en: "bromine pentafluoride", prod_ro: "pentafluorură de brom", color_en: "pale-yellow corrosive liquid", color_ro: "lichid coroziv galben pal" },
        HalideRow { elem: "I2", elem_ph: "s", elem_en: "Iodine", elem_ro: "Iod", prod: "IF5", prod_ph: "l", prod_en: "iodine pentafluoride", prod_ro: "pentafluorură de iod", color_en: "colorless dense fuming liquid", color_ro: "lichid incolor dens fumegând" },
        HalideRow { elem: "I2", elem_ph: "s", elem_en: "Iodine", elem_ro: "Iod", prod: "IF7", prod_ph: "g", prod_en: "iodine heptafluoride", prod_ro: "heptafluorură de iod", color_en: "colorless pungent pentagonal-bipyramidal gas", color_ro: "gaz incolor înțepător" },
        HalideRow { elem: "Xe", elem_ph: "g", elem_en: "Xenon", elem_ro: "Xenon", prod: "XeF2", prod_ph: "s", prod_en: "xenon difluoride", prod_ro: "difluorură de xenon", color_en: "colorless volatile noble-gas crystals", color_ro: "cristale incolore volatile de gaz nobil" },
        HalideRow { elem: "Xe", elem_ph: "g", elem_en: "Xenon", elem_ro: "Xenon", prod: "XeF4", prod_ph: "s", prod_en: "xenon tetrafluoride", prod_ro: "tetrafluorură de xenon", color_en: "colorless square-planar crystals", color_ro: "cristale incolore plan-pătrate" },
        HalideRow { elem: "Xe", elem_ph: "g", elem_en: "Xenon", elem_ro: "Xenon", prod: "XeF6", prod_ph: "s", prod_en: "xenon hexafluoride", prod_ro: "hexafluorură de xenon", color_en: "colorless reactive crystals", color_ro: "cristale incolore reactive" },
        HalideRow { elem: "Kr", elem_ph: "g", elem_en: "Krypton", elem_ro: "Kripton", prod: "KrF2", prod_ph: "s", prod_en: "krypton difluoride", prod_ro: "difluorură de kripton", color_en: "colorless low-temperature crystals", color_ro: "cristale incolore stabile la frig" },
    ];
    emit_halogen_batch(
        em,
        "F2",
        "g",
        "Fluorine",
        "Fluor",
        "f2",
        "Dry F2 gas, nickel/Monel reactor, controlled warming",
        "F2 gazos uscat, reactor din nichel/Monel, încălzire controlată",
        "fluorinates vigorously in F2 forming",
        "se fluorează viguros în F2 formând",
        FLUORIDES,
    );

    // --- Chlorides (+ Cl2) ---
    #[rustfmt::skip]
    const CHLORIDES: &[HalideRow] = &[
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "LiCl", prod_ph: "s", prod_en: "lithium chloride", prod_ro: "clorură de litiu", color_en: "white deliquescent salt", color_ro: "sare albă delicvescentă" },
        HalideRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "RbCl", prod_ph: "s", prod_en: "rubidium chloride", prod_ro: "clorură de rubidiu", color_en: "white cubic salt", color_ro: "sare cubică albă" },
        HalideRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "CsCl", prod_ph: "s", prod_en: "cesium chloride", prod_ro: "clorură de cesiu", color_en: "dense white crystals", color_ro: "cristale albe dense" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "BeCl2", prod_ph: "s", prod_en: "beryllium chloride", prod_ro: "clorură de beriliu", color_en: "white hygroscopic needles", color_ro: "ace albe higroscopice" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgCl2", prod_ph: "s", prod_en: "magnesium chloride", prod_ro: "clorură de magneziu", color_en: "white hygroscopic flakes", color_ro: "fulgi albi higroscopici" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaCl2", prod_ph: "s", prod_en: "calcium chloride", prod_ro: "clorură de calciu", color_en: "white desiccant salt", color_ro: "sare albă desicantă" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrCl2", prod_ph: "s", prod_en: "strontium chloride", prod_ro: "clorură de stronțiu", color_en: "white crystalline salt", color_ro: "sare cristalină albă" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaCl2", prod_ph: "s", prod_en: "barium chloride", prod_ro: "clorură de bariu", color_en: "dense white solid", color_ro: "solid alb dens" },
        HalideRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "ScCl3", prod_ph: "s", prod_en: "scandium(III) chloride", prod_ro: "clorură de scandiu(III)", color_en: "white deliquescent crystals", color_ro: "cristale albe delicvescente" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YCl3", prod_ph: "s", prod_en: "yttrium(III) chloride", prod_ro: "clorură de ytriu(III)", color_en: "white hygroscopic salt", color_ro: "sare albă higroscopică" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaCl3", prod_ph: "s", prod_en: "lanthanum(III) chloride", prod_ro: "clorură de lantan(III)", color_en: "white crystalline solid", color_ro: "solid cristalin alb" },
        HalideRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "CeCl3", prod_ph: "s", prod_en: "cerium(III) chloride", prod_ro: "clorură de ceriu(III)", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Pr", elem_ph: "s", elem_en: "Praseodymium", elem_ro: "Praseodim", prod: "PrCl3", prod_ph: "s", prod_en: "praseodymium(III) chloride", prod_ro: "clorură de praseodim(III)", color_en: "blue-green needles", color_ro: "ace albastru-verzui" },
        HalideRow { elem: "Nd", elem_ph: "s", elem_en: "Neodymium", elem_ro: "Neodim", prod: "NdCl3", prod_ph: "s", prod_en: "neodymium(III) chloride", prod_ro: "clorură de neodim(III)", color_en: "mauve crystalline solid", color_ro: "solid cristalin mov pal" },
        HalideRow { elem: "Sm", elem_ph: "s", elem_en: "Samarium", elem_ro: "Samariu", prod: "SmCl3", prod_ph: "s", prod_en: "samarium(III) chloride", prod_ro: "clorură de samariu(III)", color_en: "pale-yellow crystals", color_ro: "cristale galben pal" },
        HalideRow { elem: "Eu", elem_ph: "s", elem_en: "Europium", elem_ro: "Europiu", prod: "EuCl3", prod_ph: "s", prod_en: "europium(III) chloride", prod_ro: "clorură de europiu(III)", color_en: "yellow crystalline solid", color_ro: "solid cristalin galben" },
        HalideRow { elem: "Gd", elem_ph: "s", elem_en: "Gadolinium", elem_ro: "Gadoliniu", prod: "GdCl3", prod_ph: "s", prod_en: "gadolinium(III) chloride", prod_ro: "clorură de gadoliniu(III)", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Dy", elem_ph: "s", elem_en: "Dysprosium", elem_ro: "Disprosiu", prod: "DyCl3", prod_ph: "s", prod_en: "dysprosium(III) chloride", prod_ro: "clorură de disprosiu(III)", color_en: "white-yellow shiny solid", color_ro: "solid lucios alb-gălbui" },
        HalideRow { elem: "Er", elem_ph: "s", elem_en: "Erbium", elem_ro: "Erbiu", prod: "ErCl3", prod_ph: "s", prod_en: "erbium(III) chloride", prod_ro: "clorură de erbiu(III)", color_en: "violet crystalline solid", color_ro: "solid cristalin violet" },
        HalideRow { elem: "Yb", elem_ph: "s", elem_en: "Ytterbium", elem_ro: "Yterbiu", prod: "YbCl3", prod_ph: "s", prod_en: "ytterbium(III) chloride", prod_ro: "clorură de yterbiu(III)", color_en: "white crystalline salt", color_ro: "sare cristalină albă" },
        HalideRow { elem: "Lu", elem_ph: "s", elem_en: "Lutetium", elem_ro: "Lutețiu", prod: "LuCl3", prod_ph: "s", prod_en: "lutetium(III) chloride", prod_ro: "clorură de lutețiu(III)", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "ThCl4", prod_ph: "s", prod_en: "thorium(IV) chloride", prod_ro: "tetraclorură de toriu", color_en: "white sublimable needles", color_ro: "ace albe sublimabile" },
        HalideRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "UCl4", prod_ph: "s", prod_en: "uranium(IV) chloride", prod_ro: "tetraclorură de uraniu", color_en: "dark-green hygroscopic crystals", color_ro: "cristale higroscopice verde închis" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiCl4", prod_ph: "l", prod_en: "titanium(IV) chloride", prod_ro: "tetraclorură de titan", color_en: "colorless fuming liquid", color_ro: "lichid incolor fumegând" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrCl4", prod_ph: "s", prod_en: "zirconium(IV) chloride", prod_ro: "tetraclorură de zirconiu", color_en: "white volatile solid", color_ro: "solid alb volatil" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfCl4", prod_ph: "s", prod_en: "hafnium(IV) chloride", prod_ro: "tetraclorură de hafniu", color_en: "white sublimable solid", color_ro: "solid alb sublimabil" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VCl4", prod_ph: "l", prod_en: "vanadium(IV) chloride", prod_ro: "tetraclorură de vanadiu", color_en: "dark reddish-brown liquid", color_ro: "lichid brun-roșcat închis" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbCl5", prod_ph: "s", prod_en: "niobium(V) chloride", prod_ro: "pentaclorură de niobiu", color_en: "bright-yellow volatile crystals", color_ro: "cristale galben intens volatile" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaCl5", prod_ph: "s", prod_en: "tantalum(V) chloride", prod_ro: "pentaclorură de tantal", color_en: "white crystalline needles", color_ro: "ace cristaline albe" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "CrCl3", prod_ph: "s", prod_en: "chromium(III) chloride", prod_ro: "clorură de crom(III)", color_en: "shiny violet flaky crystals", color_ro: "lamele cristaline violete lucioase" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "MoCl5", prod_ph: "s", prod_en: "molybdenum(V) chloride", prod_ro: "pentaclorură de molibden", color_en: "black-green fuming crystals", color_ro: "cristale verde-negre fumegânde" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WCl6", prod_ph: "s", prod_en: "tungsten(VI) chloride", prod_ro: "hexaclorură de wolfram", color_en: "dark violet-blue crystals", color_ro: "cristale albastru-violet închis" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "MnCl2", prod_ph: "s", prod_en: "manganese(II) chloride", prod_ro: "clorură de mangan(II)", color_en: "pale-pink crystalline salt", color_ro: "sare cristalină roz pal" },
        HalideRow { elem: "Re", elem_ph: "s", elem_en: "Rhenium", elem_ro: "Reniu", prod: "ReCl5", prod_ph: "s", prod_en: "rhenium(V) chloride", prod_ro: "pentaclorură de reniu", color_en: "dark red-brown volatile solid", color_ro: "solid volatil brun-roșcat închis" },
        HalideRow { elem: "Ru", elem_ph: "s", elem_en: "Ruthenium", elem_ro: "Ruteniu", prod: "RuCl3", prod_ph: "s", prod_en: "ruthenium(III) chloride", prod_ro: "clorură de ruteniu(III)", color_en: "shiny black lamellar solid", color_ro: "solid lamelar negru lucios" },
        HalideRow { elem: "Os", elem_ph: "s", elem_en: "Osmium", elem_ro: "Osmiu", prod: "OsCl4", prod_ph: "s", prod_en: "osmium(IV) chloride", prod_ro: "tetraclorură de osmiu", color_en: "black-red volatile crystals", color_ro: "cristale roșu-negre volatile" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoCl2", prod_ph: "s", prod_en: "cobalt(II) chloride", prod_ro: "clorură de cobalt(II)", color_en: "sky-blue anhydrous flakes", color_ro: "fulgi anhidri albastru-cer" },
        HalideRow { elem: "Rh", elem_ph: "s", elem_en: "Rhodium", elem_ro: "Rodiu", prod: "RhCl3", prod_ph: "s", prod_en: "rhodium(III) chloride", prod_ro: "clorură de rodiu(III)", color_en: "reddish-brown powder", color_ro: "pulbere brun-roșcată" },
        HalideRow { elem: "Ir", elem_ph: "s", elem_en: "Iridium", elem_ro: "Iridiu", prod: "IrCl3", prod_ph: "s", prod_en: "iridium(III) chloride", prod_ro: "clorură de iridiu(III)", color_en: "dark olive-green crystals", color_ro: "cristale verde-măsliniu închis" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiCl2", prod_ph: "s", prod_en: "nickel(II) chloride", prod_ro: "clorură de nichel(II)", color_en: "golden-yellow anhydrous flakes", color_ro: "fulgi anhidri galben-aurii" },
        HalideRow { elem: "Pd", elem_ph: "s", elem_en: "Palladium", elem_ro: "Paladiu", prod: "PdCl2", prod_ph: "s", prod_en: "palladium(II) chloride", prod_ro: "clorură de paladiu(II)", color_en: "dark-red crystalline solid", color_ro: "solid cristalin roșu închis" },
        HalideRow { elem: "Pt", elem_ph: "s", elem_en: "Platinum", elem_ro: "Platină", prod: "PtCl4", prod_ph: "s", prod_en: "platinum(IV) chloride", prod_ro: "tetraclorură de platină", color_en: "red-brown hygroscopic solid", color_ro: "solid higroscopic brun-roșcat" },
        HalideRow { elem: "Ag", elem_ph: "s", elem_en: "Silver", elem_ro: "Argint", prod: "AgCl", prod_ph: "s", prod_en: "silver chloride", prod_ro: "clorură de argint", color_en: "white photosensitive crust", color_ro: "crustă albă fotosensibilă" },
        HalideRow { elem: "Au", elem_ph: "s", elem_en: "Gold", elem_ro: "Aur", prod: "AuCl3", prod_ph: "s", prod_en: "gold(III) chloride", prod_ro: "clorură de aur(III)", color_en: "ruby-red volatile crystals", color_ro: "cristale volatile roșu-rubiniu" },
        HalideRow { elem: "Zn", elem_ph: "s", elem_en: "Zinc", elem_ro: "Zinc", prod: "ZnCl2", prod_ph: "s", prod_en: "zinc chloride", prod_ro: "clorură de zinc", color_en: "white deliquescent solid", color_ro: "solid alb delicvescent" },
        HalideRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "CdCl2", prod_ph: "s", prod_en: "cadmium chloride", prod_ro: "clorură de cadmiu", color_en: "white pearlescent flakes", color_ro: "fulgi albi sidefii" },
        HalideRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "HgCl2", prod_ph: "s", prod_en: "mercury(II) chloride", prod_ro: "clorură de mercur(II)", color_en: "white sublimable needles", color_ro: "ace albe sublimabile" },
        HalideRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "BCl3", prod_ph: "g", prod_en: "boron trichloride", prod_ro: "triclorură de bor", color_en: "colorless fuming gas", color_ro: "gaz incolor fumegând" },
        HalideRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "GaCl3", prod_ph: "s", prod_en: "gallium(III) chloride", prod_ro: "clorură de galiu(III)", color_en: "colorless low-melting needles", color_ro: "ace incolore ușor fuzibile" },
        HalideRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "InCl3", prod_ph: "s", prod_en: "indium(III) chloride", prod_ro: "clorură de indiu(III)", color_en: "white flaky crystals", color_ro: "cristale albe lamelare" },
        HalideRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "TlCl3", prod_ph: "s", prod_en: "thallium(III) chloride", prod_ro: "triclorură de taliu", color_en: "white hygroscopic crystals", color_ro: "cristale albe higroscopice" },
        HalideRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "SiCl4", prod_ph: "l", prod_en: "silicon tetrachloride", prod_ro: "tetraclorură de siliciu", color_en: "colorless intensely fuming liquid", color_ro: "lichid incolor intens fumegând" },
        HalideRow { elem: "Ge", elem_ph: "s", elem_en: "Germanium", elem_ro: "Germaniu", prod: "GeCl4", prod_ph: "l", prod_en: "germanium(IV) chloride", prod_ro: "tetraclorură de germaniu", color_en: "colorless volatile liquid", color_ro: "lichid incolor volatil" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnCl4", prod_ph: "l", prod_en: "tin(IV) chloride", prod_ro: "tetraclorură de staniu", color_en: "colorless fuming liquid", color_ro: "lichid incolor fumegând" },
        HalideRow { elem: "Pb", elem_ph: "s", elem_en: "Lead", elem_ro: "Plumb", prod: "PbCl2", prod_ph: "s", prod_en: "lead(II) chloride", prod_ro: "clorură de plumb(II)", color_en: "white crystalline crust", color_ro: "crustă cristalină albă" },
        HalideRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "PCl3", prod_ph: "l", prod_en: "phosphorus trichloride", prod_ro: "triclorură de fosfor", color_en: "colorless fuming liquid", color_ro: "lichid incolor fumegând" },
        HalideRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "PCl5", prod_ph: "s", prod_en: "phosphorus pentachloride", prod_ro: "pentaclorură de fosfor", color_en: "pale-yellow fuming crystals", color_ro: "cristale galben pal fumegânde" },
        HalideRow { elem: "As", elem_ph: "s", elem_en: "Arsenic", elem_ro: "Arsen", prod: "AsCl3", prod_ph: "l", prod_en: "arsenic(III) chloride", prod_ro: "triclorură de arsen", color_en: "colorless oily toxic liquid", color_ro: "lichid uleios incolor toxic" },
        HalideRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "SbCl3", prod_ph: "s", prod_en: "antimony(III) chloride", prod_ro: "triclorură de stibiu", color_en: "soft colorless crystals (butter of antimony)", color_ro: "cristale incolore moi (unt de stibiu)" },
        HalideRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "SbCl5", prod_ph: "l", prod_en: "antimony(V) chloride", prod_ro: "pentaclorură de stibiu", color_en: "yellowish fuming liquid", color_ro: "lichid gălbui fumegând" },
        HalideRow { elem: "Bi", elem_ph: "s", elem_en: "Bismuth", elem_ro: "Bismut", prod: "BiCl3", prod_ph: "s", prod_en: "bismuth(III) chloride", prod_ro: "clorură de bismut(III)", color_en: "white deliquescent crystals", color_ro: "cristale albe delicvescente" },
        HalideRow { elem: "S", elem_ph: "s", elem_en: "Sulfur", elem_ro: "Sulf", prod: "S2Cl2", prod_ph: "l", prod_en: "disulfur dichloride", prod_ro: "diclorură de disulf", color_en: "amber-orange fuming liquid", color_ro: "lichid portocaliu-chihlimbar fumegând" },
        HalideRow { elem: "Se", elem_ph: "s", elem_en: "Selenium", elem_ro: "Seleniu", prod: "Se2Cl2", prod_ph: "l", prod_en: "diselenium dichloride", prod_ro: "diclorură de diseleniu", color_en: "dark reddish-brown liquid", color_ro: "lichid brun-roșcat închis" },
        HalideRow { elem: "Te", elem_ph: "s", elem_en: "Tellurium", elem_ro: "Telur", prod: "TeCl4", prod_ph: "s", prod_en: "tellurium(IV) chloride", prod_ro: "tetraclorură de telur", color_en: "pale-yellow hygroscopic crystals", color_ro: "cristale higroscopice galben pal" },
        HalideRow { elem: "I2", elem_ph: "s", elem_en: "Iodine", elem_ro: "Iod", prod: "ICl", prod_ph: "l", prod_en: "iodine monochloride", prod_ro: "monoclorură de iod", color_en: "dark red-brown liquid", color_ro: "lichid brun-roșcat închis" },
        HalideRow { elem: "I2", elem_ph: "s", elem_en: "Iodine", elem_ro: "Iod", prod: "ICl3", prod_ph: "s", prod_en: "iodine trichloride", prod_ro: "triclorură de iod", color_en: "bright-yellow pungent needles", color_ro: "ace galben intens înțepătoare" },
        HalideRow { elem: "Br2", elem_ph: "l", elem_en: "Bromine", elem_ro: "Brom", prod: "BrCl", prod_ph: "g", prod_en: "bromine monochloride", prod_ro: "monoclorură de brom", color_en: "yellowish-brown interhalogen gas", color_ro: "gaz interhalogenic galben-brun" },
    ];
    emit_halogen_batch(
        em,
        "Cl2",
        "g",
        "Chlorine",
        "Clor",
        "cl2",
        "Dry Cl2 stream, gentle to moderate heating, fume hood",
        "Flux de Cl2 uscat, încălzire ușoară până la moderată, nișă",
        "combines exothermically with dry chlorine yielding",
        "se combină exoterm cu clorul uscat producând",
        CHLORIDES,
    );

    // --- Bromides (+ Br2) ---
    #[rustfmt::skip]
    const BROMIDES: &[HalideRow] = &[
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "LiBr", prod_ph: "s", prod_en: "lithium bromide", prod_ro: "bromură de litiu", color_en: "white deliquescent salt", color_ro: "sare albă delicvescentă" },
        HalideRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "NaBr", prod_ph: "s", prod_en: "sodium bromide", prod_ro: "bromură de sodiu", color_en: "white crystalline salt", color_ro: "sare cristalină albă" },
        HalideRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "KBr", prod_ph: "s", prod_en: "potassium bromide", prod_ro: "bromură de potasiu", color_en: "white ionic salt", color_ro: "sare ionică albă" },
        HalideRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "RbBr", prod_ph: "s", prod_en: "rubidium bromide", prod_ro: "bromură de rubidiu", color_en: "white cubic crystals", color_ro: "cristale cubice albe" },
        HalideRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "CsBr", prod_ph: "s", prod_en: "cesium bromide", prod_ro: "bromură de cesiu", color_en: "dense white solid", color_ro: "solid alb dens" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "BeBr2", prod_ph: "s", prod_en: "beryllium bromide", prod_ro: "bromură de beriliu", color_en: "white hygroscopic needles", color_ro: "ace albe higroscopice" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgBr2", prod_ph: "s", prod_en: "magnesium bromide", prod_ro: "bromură de magneziu", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaBr2", prod_ph: "s", prod_en: "calcium bromide", prod_ro: "bromură de calciu", color_en: "white deliquescent powder", color_ro: "pulbere albă delicvescentă" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrBr2", prod_ph: "s", prod_en: "strontium bromide", prod_ro: "bromură de stronțiu", color_en: "white crystalline powder", color_ro: "pulbere cristalină albă" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaBr2", prod_ph: "s", prod_en: "barium bromide", prod_ro: "bromură de bariu", color_en: "white dense crystals", color_ro: "cristale albe dense" },
        HalideRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "ScBr3", prod_ph: "s", prod_en: "scandium(III) bromide", prod_ro: "bromură de scandiu(III)", color_en: "white hygroscopic powder", color_ro: "pulbere albă higroscopică" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YBr3", prod_ph: "s", prod_en: "yttrium(III) bromide", prod_ro: "bromură de ytriu(III)", color_en: "white crystalline solid", color_ro: "solid cristalin alb" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaBr3", prod_ph: "s", prod_en: "lanthanum(III) bromide", prod_ro: "bromură de lantan(III)", color_en: "white scintillator crystals", color_ro: "cristale albe scintilatoare" },
        HalideRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "CeBr3", prod_ph: "s", prod_en: "cerium(III) bromide", prod_ro: "bromură de ceriu(III)", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Nd", elem_ph: "s", elem_en: "Neodymium", elem_ro: "Neodim", prod: "NdBr3", prod_ph: "s", prod_en: "neodymium(III) bromide", prod_ro: "bromură de neodim(III)", color_en: "pale-green crystals", color_ro: "cristale verde pal" },
        HalideRow { elem: "Sm", elem_ph: "s", elem_en: "Samarium", elem_ro: "Samariu", prod: "SmBr3", prod_ph: "s", prod_en: "samarium(III) bromide", prod_ro: "bromură de samariu(III)", color_en: "yellow crystalline solid", color_ro: "solid cristalin galben" },
        HalideRow { elem: "Gd", elem_ph: "s", elem_en: "Gadolinium", elem_ro: "Gadoliniu", prod: "GdBr3", prod_ph: "s", prod_en: "gadolinium(III) bromide", prod_ro: "bromură de gadoliniu(III)", color_en: "white hygroscopic salt", color_ro: "sare albă higroscopică" },
        HalideRow { elem: "Yb", elem_ph: "s", elem_en: "Ytterbium", elem_ro: "Yterbiu", prod: "YbBr3", prod_ph: "s", prod_en: "ytterbium(III) bromide", prod_ro: "bromură de yterbiu(III)", color_en: "white crystalline powder", color_ro: "pulbere cristalină albă" },
        HalideRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "ThBr4", prod_ph: "s", prod_en: "thorium(IV) bromide", prod_ro: "tetrabromură de toriu", color_en: "white volatile crystals", color_ro: "cristale albe volatile" },
        HalideRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "UBr4", prod_ph: "s", prod_en: "uranium(IV) bromide", prod_ro: "tetrabromură de uraniu", color_en: "brown hygroscopic crystals", color_ro: "cristale brune higroscopice" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiBr4", prod_ph: "s", prod_en: "titanium(IV) bromide", prod_ro: "tetrabromură de titan", color_en: "amber-yellow fuming crystals", color_ro: "cristale galben-chihlimbar fumegânde" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrBr4", prod_ph: "s", prod_en: "zirconium(IV) bromide", prod_ro: "tetrabromură de zirconiu", color_en: "white volatile solid", color_ro: "solid alb volatil" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfBr4", prod_ph: "s", prod_en: "hafnium(IV) bromide", prod_ro: "tetrabromură de hafniu", color_en: "white sublimable solid", color_ro: "solid alb sublimabil" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VBr3", prod_ph: "s", prod_en: "vanadium(III) bromide", prod_ro: "tribromură de vanadiu", color_en: "gray-black polymeric solid", color_ro: "solid polimeric gri-negru" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbBr5", prod_ph: "s", prod_en: "niobium(V) bromide", prod_ro: "pentabromură de niobiu", color_en: "orange-red volatile solid", color_ro: "solid volatil roșu-portocaliu" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaBr5", prod_ph: "s", prod_en: "tantalum(V) bromide", prod_ro: "pentabromură de tantal", color_en: "yellow crystalline solid", color_ro: "solid cristalin galben" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "CrBr3", prod_ph: "s", prod_en: "chromium(III) bromide", prod_ro: "bromură de crom(III)", color_en: "dark green-black shiny flakes", color_ro: "fulgi lucioși verde-negru" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "MoBr3", prod_ph: "s", prod_en: "molybdenum(III) bromide", prod_ro: "tribromură de molibden", color_en: "dark-green fibrous needles", color_ro: "ace fibroase verde închis" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WBr5", prod_ph: "s", prod_en: "tungsten(V) bromide", prod_ro: "pentabromură de wolfram", color_en: "dark-brown crystalline needles", color_ro: "ace cristaline brun închis" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "MnBr2", prod_ph: "s", prod_en: "manganese(II) bromide", prod_ro: "bromură de mangan(II)", color_en: "rose-pink crystalline solid", color_ro: "solid cristalin roz" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeBr3", prod_ph: "s", prod_en: "iron(III) bromide", prod_ro: "bromură de fier(III)", color_en: "dark red-brown crystals", color_ro: "cristale brun-roșcat închis" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoBr2", prod_ph: "s", prod_en: "cobalt(II) bromide", prod_ro: "bromură de cobalt(II)", color_en: "bright-green hygroscopic crystals", color_ro: "cristale higroscopice verde aprins" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiBr2", prod_ph: "s", prod_en: "nickel(II) bromide", prod_ro: "bromură de nichel(II)", color_en: "yellow-brown flaky solid", color_ro: "solid lamelar galben-brun" },
        HalideRow { elem: "Pd", elem_ph: "s", elem_en: "Palladium", elem_ro: "Paladiu", prod: "PdBr2", prod_ph: "s", prod_en: "palladium(II) bromide", prod_ro: "bromură de paladiu(II)", color_en: "dark red-brown solid", color_ro: "solid brun-roșcat închis" },
        HalideRow { elem: "Pt", elem_ph: "s", elem_en: "Platinum", elem_ro: "Platină", prod: "PtBr4", prod_ph: "s", prod_en: "platinum(IV) bromide", prod_ro: "tetrabromură de platină", color_en: "dark-brown powder", color_ro: "pulbere brun închis" },
        HalideRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "CuBr2", prod_ph: "s", prod_en: "copper(II) bromide", prod_ro: "bromură de cupru(II)", color_en: "gray-black crystalline solid", color_ro: "solid cristalin gri-negru" },
        HalideRow { elem: "Ag", elem_ph: "s", elem_en: "Silver", elem_ro: "Argint", prod: "AgBr", prod_ph: "s", prod_en: "silver bromide", prod_ro: "bromură de argint", color_en: "pale-yellow light-sensitive solid", color_ro: "solid galben pal fotosensibil" },
        HalideRow { elem: "Au", elem_ph: "s", elem_en: "Gold", elem_ro: "Aur", prod: "AuBr3", prod_ph: "s", prod_en: "gold(III) bromide", prod_ro: "bromură de aur(III)", color_en: "dark red-brown crystals", color_ro: "cristale brun-roșcat închis" },
        HalideRow { elem: "Zn", elem_ph: "s", elem_en: "Zinc", elem_ro: "Zinc", prod: "ZnBr2", prod_ph: "s", prod_en: "zinc bromide", prod_ro: "bromură de zinc", color_en: "white hygroscopic crystals", color_ro: "cristale albe higroscopice" },
        HalideRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "CdBr2", prod_ph: "s", prod_en: "cadmium bromide", prod_ro: "bromură de cadmiu", color_en: "pale-yellow pearlescent solid", color_ro: "solid sidefiu galben pal" },
        HalideRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "HgBr2", prod_ph: "s", prod_en: "mercury(II) bromide", prod_ro: "bromură de mercur(II)", color_en: "white crystalline solid", color_ro: "solid cristalin alb" },
        HalideRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "BBr3", prod_ph: "l", prod_en: "boron tribromide", prod_ro: "tribromură de bor", color_en: "colorless fuming liquid", color_ro: "lichid incolor fumegând" },
        HalideRow { elem: "Al", elem_ph: "s", elem_en: "Aluminum", elem_ro: "Aluminiu", prod: "AlBr3", prod_ph: "s", prod_en: "aluminum bromide", prod_ro: "bromură de aluminiu", color_en: "white fuming crystals (brilliant flash)", color_ro: "cristale albe fumegânde (străfulgerare intensă)" },
        HalideRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "GaBr3", prod_ph: "s", prod_en: "gallium(III) bromide", prod_ro: "bromură de galiu(III)", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "InBr3", prod_ph: "s", prod_en: "indium(III) bromide", prod_ro: "bromură de indiu(III)", color_en: "pale-yellow flaky crystals", color_ro: "cristale lamelare galben pal" },
        HalideRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "TlBr", prod_ph: "s", prod_en: "thallium(I) bromide", prod_ro: "bromură de taliu(I)", color_en: "pale-yellow dense crystals", color_ro: "cristale dense galben pal" },
        HalideRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "SiBr4", prod_ph: "l", prod_en: "silicon tetrabromide", prod_ro: "tetrabromură de siliciu", color_en: "colorless fuming liquid", color_ro: "lichid incolor fumegând" },
        HalideRow { elem: "Ge", elem_ph: "s", elem_en: "Germanium", elem_ro: "Germaniu", prod: "GeBr4", prod_ph: "l", prod_en: "germanium(IV) bromide", prod_ro: "tetrabromură de germaniu", color_en: "colorless low-melting liquid", color_ro: "lichid incolor ușor fuzibil" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnBr4", prod_ph: "s", prod_en: "tin(IV) bromide", prod_ro: "tetrabromură de staniu", color_en: "white low-melting crystals", color_ro: "cristale albe cu punct de topire scăzut" },
        HalideRow { elem: "Pb", elem_ph: "s", elem_en: "Lead", elem_ro: "Plumb", prod: "PbBr2", prod_ph: "s", prod_en: "lead(II) bromide", prod_ro: "bromură de plumb(II)", color_en: "white sparingly soluble powder", color_ro: "pulbere albă puțin solubilă" },
        HalideRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "PBr3", prod_ph: "l", prod_en: "phosphorus tribromide", prod_ro: "tribromură de fosfor", color_en: "colorless fuming liquid", color_ro: "lichid incolor fumegând" },
        HalideRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "PBr5", prod_ph: "s", prod_en: "phosphorus pentabromide", prod_ro: "pentabromură de fosfor", color_en: "yellow volatile crystals", color_ro: "cristale galbene volatile" },
        HalideRow { elem: "As", elem_ph: "s", elem_en: "Arsenic", elem_ro: "Arsen", prod: "AsBr3", prod_ph: "s", prod_en: "arsenic(III) bromide", prod_ro: "tribromură de arsen", color_en: "pale-yellow deliquescent crystals", color_ro: "cristale galben pal delicvescente" },
        HalideRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "SbBr3", prod_ph: "s", prod_en: "antimony(III) bromide", prod_ro: "tribromură de stibiu", color_en: "colorless deliquescent needles", color_ro: "ace incolore delicvescente" },
        HalideRow { elem: "Bi", elem_ph: "s", elem_en: "Bismuth", elem_ro: "Bismut", prod: "BiBr3", prod_ph: "s", prod_en: "bismuth(III) bromide", prod_ro: "bromură de bismut(III)", color_en: "golden-yellow hygroscopic solid", color_ro: "solid higroscopic galben-auriu" },
        HalideRow { elem: "S", elem_ph: "s", elem_en: "Sulfur", elem_ro: "Sulf", prod: "S2Br2", prod_ph: "l", prod_en: "disulfur dibromide", prod_ro: "dibromură de disulf", color_en: "garnet-red fuming liquid", color_ro: "lichid roșu-granat fumegând" },
        HalideRow { elem: "Se", elem_ph: "s", elem_en: "Selenium", elem_ro: "Seleniu", prod: "Se2Br2", prod_ph: "l", prod_en: "diselenium dibromide", prod_ro: "dibromură de diseleniu", color_en: "dark crimson oily liquid", color_ro: "lichid uleios carmin închis" },
        HalideRow { elem: "Te", elem_ph: "s", elem_en: "Tellurium", elem_ro: "Telur", prod: "TeBr4", prod_ph: "s", prod_en: "tellurium(IV) bromide", prod_ro: "tetrabromură de telur", color_en: "orange-yellow hygroscopic solid", color_ro: "solid higroscopic galben-portocaliu" },
        HalideRow { elem: "I2", elem_ph: "s", elem_en: "Iodine", elem_ro: "Iod", prod: "IBr", prod_ph: "s", prod_en: "iodine monobromide", prod_ro: "monobromură de iod", color_en: "dark-red volatile crystals", color_ro: "cristale volatile roșu închis" },
    ];
    emit_halogen_batch(
        em,
        "Br2",
        "l",
        "Bromine",
        "Brom",
        "br2",
        "Liquid/vapor Br2, controlled heating, fume hood",
        "Br2 lichid/vapori, încălzire controlată, nișă",
        "reacts with bromine decolorizing red-brown fumes into",
        "reacționează cu bromul decolorând vaporii brun-roșcați în",
        BROMIDES,
    );

    // --- Iodides (+ I2) ---
    #[rustfmt::skip]
    const IODIDES: &[HalideRow] = &[
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "LiI", prod_ph: "s", prod_en: "lithium iodide", prod_ro: "iodură de litiu", color_en: "white hygroscopic salt", color_ro: "sare albă higroscopică" },
        HalideRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "NaI", prod_ph: "s", prod_en: "sodium iodide", prod_ro: "iodură de sodiu", color_en: "white cubic crystals", color_ro: "cristale cubice albe" },
        HalideRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "KI", prod_ph: "s", prod_en: "potassium iodide", prod_ro: "iodură de potasiu", color_en: "white crystalline salt", color_ro: "sare cristalină albă" },
        HalideRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "RbI", prod_ph: "s", prod_en: "rubidium iodide", prod_ro: "iodură de rubidiu", color_en: "white ionic crystals", color_ro: "cristale ionice albe" },
        HalideRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "CsI", prod_ph: "s", prod_en: "cesium iodide", prod_ro: "iodură de cesiu", color_en: "white dense scintillator solid", color_ro: "solid alb dens scintilator" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "BeI2", prod_ph: "s", prod_en: "beryllium iodide", prod_ro: "iodură de beriliu", color_en: "colorless hygroscopic needles", color_ro: "ace incolore higroscopice" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgI2", prod_ph: "s", prod_en: "magnesium iodide", prod_ro: "iodură de magneziu", color_en: "white flaky solid", color_ro: "solid alb lamelar" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaI2", prod_ph: "s", prod_en: "calcium iodide", prod_ro: "iodură de calciu", color_en: "white deliquescent solid", color_ro: "solid alb delicvescent" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrI2", prod_ph: "s", prod_en: "strontium iodide", prod_ro: "iodură de stronțiu", color_en: "white hygroscopic crystals", color_ro: "cristale albe higroscopice" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaI2", prod_ph: "s", prod_en: "barium iodide", prod_ro: "iodură de bariu", color_en: "white dense crystals", color_ro: "cristale albe dense" },
        HalideRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "ScI3", prod_ph: "s", prod_en: "scandium(III) iodide", prod_ro: "iodură de scandiu(III)", color_en: "yellowish powder", color_ro: "pulbere gălbuie" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YI3", prod_ph: "s", prod_en: "yttrium(III) iodide", prod_ro: "iodură de ytriu(III)", color_en: "white flaky solid", color_ro: "solid alb lamelar" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaI3", prod_ph: "s", prod_en: "lanthanum(III) iodide", prod_ro: "iodură de lantan(III)", color_en: "gray-white crystals", color_ro: "cristale alb-cenușii" },
        HalideRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "CeI3", prod_ph: "s", prod_en: "cerium(III) iodide", prod_ro: "iodură de ceriu(III)", color_en: "yellow hygroscopic solid", color_ro: "solid galben higroscopic" },
        HalideRow { elem: "Nd", elem_ph: "s", elem_en: "Neodymium", elem_ro: "Neodim", prod: "NdI3", prod_ph: "s", prod_en: "neodymium(III) iodide", prod_ro: "iodură de neodim(III)", color_en: "pale-green hygroscopic salt", color_ro: "sare higroscopică verde pal" },
        HalideRow { elem: "Gd", elem_ph: "s", elem_en: "Gadolinium", elem_ro: "Gadoliniu", prod: "GdI3", prod_ph: "s", prod_en: "gadolinium(III) iodide", prod_ro: "iodură de gadoliniu(III)", color_en: "yellow crystalline solid", color_ro: "solid cristalin galben" },
        HalideRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "ThI4", prod_ph: "s", prod_en: "thorium(IV) iodide", prod_ro: "tetraiodură de toriu", color_en: "yellow volatile crystals", color_ro: "cristale galbene volatile" },
        HalideRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "UI3", prod_ph: "s", prod_en: "uranium(III) iodide", prod_ro: "triiodură de uraniu", color_en: "black crystalline needles", color_ro: "ace cristaline negre" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiI4", prod_ph: "s", prod_en: "titanium(IV) iodide", prod_ro: "tetraiodură de titan", color_en: "red-brown volatile octahedra", color_ro: "octaedre volatile brun-roșcate" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrI4", prod_ph: "s", prod_en: "zirconium(IV) iodide", prod_ro: "tetraiodură de zirconiu", color_en: "orange-yellow volatile solid", color_ro: "solid volatil galben-portocaliu" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfI4", prod_ph: "s", prod_en: "hafnium(IV) iodide", prod_ro: "tetraiodură de hafniu", color_en: "yellow-orange sublimable solid", color_ro: "solid sublimabil galben-portocaliu" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VI3", prod_ph: "s", prod_en: "vanadium(III) iodide", prod_ro: "triiodură de vanadiu", color_en: "dark-brown hygroscopic plates", color_ro: "plăcuțe higroscopice brun închis" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbI5", prod_ph: "s", prod_en: "niobium(V) iodide", prod_ro: "pentaiodură de niobiu", color_en: "brass-colored metallic crystals", color_ro: "cristale lucioase de culoarea alamei" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaI5", prod_ph: "s", prod_en: "tantalum(V) iodide", prod_ro: "pentaiodură de tantal", color_en: "black shiny volatile plates", color_ro: "plăcuțe volatile negre lucioase" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "CrI2", prod_ph: "s", prod_en: "chromium(II) iodide", prod_ro: "iodură de crom(II)", color_en: "red-brown crystalline solid", color_ro: "solid cristalin brun-roșcat" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "MnI2", prod_ph: "s", prod_en: "manganese(II) iodide", prod_ro: "iodură de mangan(II)", color_en: "pink deliquescent flakes", color_ro: "fulgi roz delicvescenți" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeI2", prod_ph: "s", prod_en: "iron(II) iodide", prod_ro: "iodură de fier(II)", color_en: "red-violet hygroscopic flakes", color_ro: "fulgi higroscopici roșu-violet" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoI2", prod_ph: "s", prod_en: "cobalt(II) iodide", prod_ro: "iodură de cobalt(II)", color_en: "blue-black hexagonal plates", color_ro: "plăcuțe hexagonale albastru-negre" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiI2", prod_ph: "s", prod_en: "nickel(II) iodide", prod_ro: "iodură de nichel(II)", color_en: "black shiny deliquescent flakes", color_ro: "fulgi negri lucioși delicvescenți" },
        HalideRow { elem: "Pd", elem_ph: "s", elem_en: "Palladium", elem_ro: "Paladiu", prod: "PdI2", prod_ph: "s", prod_en: "palladium(II) iodide", prod_ro: "iodură de paladiu(II)", color_en: "black insoluble powder", color_ro: "pulbere neagră insolubilă" },
        HalideRow { elem: "Pt", elem_ph: "s", elem_en: "Platinum", elem_ro: "Platină", prod: "PtI2", prod_ph: "s", prod_en: "platinum(II) iodide", prod_ro: "iodură de platină(II)", color_en: "black crystalline powder", color_ro: "pulbere cristalină neagră" },
        HalideRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "CuI", prod_ph: "s", prod_en: "copper(I) iodide", prod_ro: "iodură de cupru(I)", color_en: "white to tan dense powder", color_ro: "pulbere densă albă spre crem" },
        HalideRow { elem: "Ag", elem_ph: "s", elem_en: "Silver", elem_ro: "Argint", prod: "AgI", prod_ph: "s", prod_en: "silver iodide", prod_ro: "iodură de argint", color_en: "bright-yellow photosensitive solid", color_ro: "solid galben intens fotosensibil" },
        HalideRow { elem: "Au", elem_ph: "s", elem_en: "Gold", elem_ro: "Aur", prod: "AuI", prod_ph: "s", prod_en: "gold(I) iodide", prod_ro: "iodură de aur(I)", color_en: "lemon-yellow crystalline powder", color_ro: "pulbere cristalină galben-lămâie" },
        HalideRow { elem: "Zn", elem_ph: "s", elem_en: "Zinc", elem_ro: "Zinc", prod: "ZnI2", prod_ph: "s", prod_en: "zinc iodide", prod_ro: "iodură de zinc", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "CdI2", prod_ph: "s", prod_en: "cadmium iodide", prod_ro: "iodură de cadmiu", color_en: "white pearlescent hexagonal flakes", color_ro: "fulgi hexagonali albi sidefii" },
        HalideRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "HgI2", prod_ph: "s", prod_en: "mercury(II) iodide", prod_ro: "iodură de mercur(II)", color_en: "brilliant scarlet-red crystals", color_ro: "cristale roșu-stacojiu strălucitor" },
        HalideRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "Hg2I2", prod_ph: "s", prod_en: "mercury(I) iodide", prod_ro: "iodură de mercur(I)", color_en: "yellowish-green powder", color_ro: "pulbere galben-verzuie" },
        HalideRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "BI3", prod_ph: "s", prod_en: "boron triiodide", prod_ro: "triiodură de bor", color_en: "colorless moisture-sensitive needles", color_ro: "ace incolore sensibile la umiditate" },
        HalideRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "GaI3", prod_ph: "s", prod_en: "gallium(III) iodide", prod_ro: "iodură de galiu(III)", color_en: "pale-yellow hygroscopic needles", color_ro: "ace higroscopice galben pal" },
        HalideRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "InI3", prod_ph: "s", prod_en: "indium(III) iodide", prod_ro: "iodură de indiu(III)", color_en: "yellow hygroscopic crystals", color_ro: "cristale galbene higroscopice" },
        HalideRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "TlI", prod_ph: "s", prod_en: "thallium(I) iodide", prod_ro: "iodură de taliu(I)", color_en: "yellow dense thermochromic solid", color_ro: "solid dens galben termocrom" },
        HalideRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "SiI4", prod_ph: "s", prod_en: "silicon tetraiodide", prod_ro: "tetraiodură de siliciu", color_en: "white fuming cubic crystals", color_ro: "cristale cubice albe fumegânde" },
        HalideRow { elem: "Ge", elem_ph: "s", elem_en: "Germanium", elem_ro: "Germaniu", prod: "GeI4", prod_ph: "s", prod_en: "germanium(IV) iodide", prod_ro: "tetraiodură de germaniu", color_en: "orange-red crystals", color_ro: "cristale roșu-portocalii" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnI4", prod_ph: "s", prod_en: "tin(IV) iodide", prod_ro: "tetraiodură de staniu", color_en: "bright-orange cubic crystals", color_ro: "cristale cubice portocaliu aprins" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnI2", prod_ph: "s", prod_en: "tin(II) iodide", prod_ro: "iodură de staniu(II)", color_en: "red-orange crystalline needles", color_ro: "ace cristaline roșu-portocalii" },
        HalideRow { elem: "Pb", elem_ph: "s", elem_en: "Lead", elem_ro: "Plumb", prod: "PbI2", prod_ph: "s", prod_en: "lead(II) iodide", prod_ro: "iodură de plumb(II)", color_en: "golden-yellow hexagonal plates", color_ro: "lamele hexagonale galben-aurii" },
        HalideRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "PI3", prod_ph: "s", prod_en: "phosphorus triiodide", prod_ro: "triiodură de fosfor", color_en: "dark-red volatile crystals", color_ro: "cristale volatile roșu închis" },
        HalideRow { elem: "As", elem_ph: "s", elem_en: "Arsenic", elem_ro: "Arsen", prod: "AsI3", prod_ph: "s", prod_en: "arsenic(III) iodide", prod_ro: "triiodură de arsen", color_en: "orange-red hexagonal crystals", color_ro: "cristale hexagonale roșu-portocalii" },
        HalideRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "SbI3", prod_ph: "s", prod_en: "antimony(III) iodide", prod_ro: "triiodură de stibiu", color_en: "ruby-red trigonal crystals", color_ro: "cristale trigonale roșu-rubiniu" },
        HalideRow { elem: "Bi", elem_ph: "s", elem_en: "Bismuth", elem_ro: "Bismut", prod: "BiI3", prod_ph: "s", prod_en: "bismuth(III) iodide", prod_ro: "iodură de bismut(III)", color_en: "gray-black shiny hexagonal plates", color_ro: "plăcuțe hexagonale gri-negre lucioase" },
        HalideRow { elem: "Te", elem_ph: "s", elem_en: "Tellurium", elem_ro: "Telur", prod: "TeI4", prod_ph: "s", prod_en: "tellurium(IV) iodide", prod_ro: "tetraiodură de telur", color_en: "iron-gray crystalline solid", color_ro: "solid cristalin cenușiu-fier" },
    ];
    emit_halogen_batch(
        em,
        "I2",
        "s",
        "Iodine",
        "Iod",
        "i2",
        "Gentle warming or sealed tube, dry inert atmosphere",
        "Încălzire moderată sau tub etanș, atmosferă inertă uscată",
        "combines with iodine vapor forming",
        "se combină cu vaporii de iod formând",
        IODIDES,
    );
}

fn emit_element_chalcogenides(em: &mut Emitter) {
    // --- Sulfides (+ S) ---
    #[rustfmt::skip]
    const SULFIDES: &[HalideRow] = &[
        HalideRow { elem: "H2", elem_ph: "g", elem_en: "Hydrogen", elem_ro: "Hidrogen", prod: "H2S", prod_ph: "g", prod_en: "hydrogen sulfide", prod_ro: "hidrogen sulfurat", color_en: "colorless foul-smelling toxic gas", color_ro: "gaz incolor toxic cu miros de ouă stricate" },
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "Li2S", prod_ph: "s", prod_en: "lithium sulfide", prod_ro: "sulfură de litiu", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "Na2S", prod_ph: "s", prod_en: "sodium sulfide", prod_ro: "sulfură de sodiu", color_en: "white to yellow-pink alkaline solid", color_ro: "solid alcalin alb spre galben-roz" },
        HalideRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "K2S", prod_ph: "s", prod_en: "potassium sulfide", prod_ro: "sulfură de potasiu", color_en: "colorless to yellowish deliquescent solid", color_ro: "solid delicvescent incolor spre gălbui" },
        HalideRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "Rb2S", prod_ph: "s", prod_en: "rubidium sulfide", prod_ro: "sulfură de rubidiu", color_en: "white reactive solid", color_ro: "solid alb reactiv" },
        HalideRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "Cs2S", prod_ph: "s", prod_en: "cesium sulfide", prod_ro: "sulfură de cesiu", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "BeS", prod_ph: "s", prod_en: "beryllium sulfide", prod_ro: "sulfură de beriliu", color_en: "white zincblende solid", color_ro: "solid alb cristalin" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgS", prod_ph: "s", prod_en: "magnesium sulfide", prod_ro: "sulfură de magneziu", color_en: "pale red-white moisture-sensitive solid", color_ro: "solid alb-roșiatic sensibil la umiditate" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaS", prod_ph: "s", prod_en: "calcium sulfide", prod_ro: "sulfură de calciu", color_en: "white phosphorescent solid", color_ro: "solid alb fosforescent" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrS", prod_ph: "s", prod_en: "strontium sulfide", prod_ro: "sulfură de stronțiu", color_en: "gray-white luminescent solid", color_ro: "solid alb-cenușiu luminescent" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaS", prod_ph: "s", prod_en: "barium sulfide", prod_ro: "sulfură de bariu", color_en: "grayish-white solid", color_ro: "solid alb-cenușiu" },
        HalideRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "Sc2S3", prod_ph: "s", prod_en: "scandium(III) sulfide", prod_ro: "sulfură de scandiu(III)", color_en: "yellow crystalline solid", color_ro: "solid cristalin galben" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "Y2S3", prod_ph: "s", prod_en: "yttrium(III) sulfide", prod_ro: "sulfură de ytriu(III)", color_en: "yellow refractory solid", color_ro: "solid galben refractar" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "La2S3", prod_ph: "s", prod_en: "lanthanum(III) sulfide", prod_ro: "sulfură de lantan(III)", color_en: "red-yellow ceramic powder", color_ro: "pulbere ceramică galben-roșiatică" },
        HalideRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "Ce2S3", prod_ph: "s", prod_en: "cerium(III) sulfide", prod_ro: "sulfură de ceriu(III)", color_en: "brilliant red-orange pigment solid", color_ro: "pigment solid roșu-portocaliu intens" },
        HalideRow { elem: "Nd", elem_ph: "s", elem_en: "Neodymium", elem_ro: "Neodim", prod: "Nd2S3", prod_ph: "s", prod_en: "neodymium(III) sulfide", prod_ro: "sulfură de neodim(III)", color_en: "olive-green refractory solid", color_ro: "solid refractar verde-măsliniu" },
        HalideRow { elem: "Eu", elem_ph: "s", elem_en: "Europium", elem_ro: "Europiu", prod: "EuS", prod_ph: "s", prod_en: "europium(II) sulfide", prod_ro: "sulfură de europiu(II)", color_en: "black ferromagnetic semiconductor", color_ro: "semiconductor feromagnetic negru" },
        HalideRow { elem: "Gd", elem_ph: "s", elem_en: "Gadolinium", elem_ro: "Gadoliniu", prod: "Gd2S3", prod_ph: "s", prod_en: "gadolinium(III) sulfide", prod_ro: "sulfură de gadoliniu(III)", color_en: "reddish-brown solid", color_ro: "solid brun-roșcat" },
        HalideRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "ThS2", prod_ph: "s", prod_en: "thorium(IV) sulfide", prod_ro: "disulfură de toriu", color_en: "dark violet-brown refractory solid", color_ro: "solid refractar brun-violet închis" },
        HalideRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "US2", prod_ph: "s", prod_en: "uranium(IV) sulfide", prod_ro: "disulfură de uraniu", color_en: "iron-gray crystalline solid", color_ro: "solid cristalin cenușiu-fier" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiS2", prod_ph: "s", prod_en: "titanium(IV) sulfide", prod_ro: "disulfură de titan", color_en: "golden-bronze layered crystals", color_ro: "cristale stratificate auriu-bronz" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrS2", prod_ph: "s", prod_en: "zirconium(IV) sulfide", prod_ro: "disulfură de zirconiu", color_en: "violet-brown layered crystals", color_ro: "cristale stratificate brun-violet" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfS2", prod_ph: "s", prod_en: "hafnium(IV) sulfide", prod_ro: "disulfură de hafniu", color_en: "purple-brown lamellar solid", color_ro: "solid lamelar brun-purpuriu" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "V2S3", prod_ph: "s", prod_en: "vanadium(III) sulfide", prod_ro: "sulfură de vanadiu(III)", color_en: "black crystalline powder", color_ro: "pulbere cristalină neagră" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbS2", prod_ph: "s", prod_en: "niobium(IV) sulfide", prod_ro: "disulfură de niobiu", color_en: "shiny black layered solid", color_ro: "solid stratificat negru lucios" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaS2", prod_ph: "s", prod_en: "tantalum(IV) sulfide", prod_ro: "disulfură de tantal", color_en: "black conductive layered flakes", color_ro: "fulgi stratificați negri conductori" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "Cr2S3", prod_ph: "s", prod_en: "chromium(III) sulfide", prod_ro: "sulfură de crom(III)", color_en: "brown-black insoluble powder", color_ro: "pulbere insolubilă brun-neagră" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "MoS2", prod_ph: "s", prod_en: "molybdenum(IV) sulfide (molybdenite)", prod_ro: "disulfură de molibden (molibdenit)", color_en: "silvery-black lubricating flakes", color_ro: "fulgi lubrifianți negru-argintii" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WS2", prod_ph: "s", prod_en: "tungsten(IV) sulfide", prod_ro: "disulfură de wolfram", color_en: "dark-gray dry-lubricant flakes", color_ro: "fulgi cenușiu închis lubrifianți" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "MnS", prod_ph: "s", prod_en: "manganese(II) sulfide", prod_ro: "sulfură de mangan(II)", color_en: "dark-green crystalline solid", color_ro: "solid cristalin verde închis" },
        HalideRow { elem: "Re", elem_ph: "s", elem_en: "Rhenium", elem_ro: "Reniu", prod: "ReS2", prod_ph: "s", prod_en: "rhenium(IV) sulfide", prod_ro: "disulfură de reniu", color_en: "black layered semiconductor", color_ro: "semiconductor stratificat negru" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeS2", prod_ph: "s", prod_en: "iron(II) disulfide (pyrite)", prod_ro: "disulfură de fier (pirită)", color_en: "brass-yellow metallic pyrite", color_ro: "pirită galben-arămie cu luciu metalic" },
        HalideRow { elem: "Ru", elem_ph: "s", elem_en: "Ruthenium", elem_ro: "Ruteniu", prod: "RuS2", prod_ph: "s", prod_en: "ruthenium(IV) sulfide", prod_ro: "disulfură de ruteniu", color_en: "dark-gray pyrite-type crystals", color_ro: "cristale cenușiu închis tip pirită" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoS", prod_ph: "s", prod_en: "cobalt(II) sulfide", prod_ro: "sulfură de cobalt(II)", color_en: "black bronze-tinted solid", color_ro: "solid negru cu luciu de bronz" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiS", prod_ph: "s", prod_en: "nickel(II) sulfide", prod_ro: "sulfură de nichel(II)", color_en: "black brassy crystals", color_ro: "cristale negre-arămii" },
        HalideRow { elem: "Pd", elem_ph: "s", elem_en: "Palladium", elem_ro: "Paladiu", prod: "PdS", prod_ph: "s", prod_en: "palladium(II) sulfide", prod_ro: "sulfură de paladiu(II)", color_en: "blue-black dense powder", color_ro: "pulbere densă albastru-neagră" },
        HalideRow { elem: "Pt", elem_ph: "s", elem_en: "Platinum", elem_ro: "Platină", prod: "PtS2", prod_ph: "s", prod_en: "platinum(IV) sulfide", prod_ro: "disulfură de platină", color_en: "dark-gray insoluble powder", color_ro: "pulbere insolubilă cenușiu închis" },
        HalideRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "Cu2S", prod_ph: "s", prod_en: "copper(I) sulfide (chalcocite)", prod_ro: "sulfură de cupru(I) (calcozină)", color_en: "dark bluish-gray chalcocite", color_ro: "calcozină gri-albăstruie închisă" },
        HalideRow { elem: "Ag", elem_ph: "s", elem_en: "Silver", elem_ro: "Argint", prod: "Ag2S", prod_ph: "s", prod_en: "silver sulfide (tarnish)", prod_ro: "sulfură de argint", color_en: "dense black matte solid", color_ro: "solid dens negru mat" },
        HalideRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "CdS", prod_ph: "s", prod_en: "cadmium sulfide", prod_ro: "sulfură de cadmiu", color_en: "vivid yellow-orange semiconductor", color_ro: "semiconductor galben-portocaliu viu" },
        HalideRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "HgS", prod_ph: "s", prod_en: "mercury(II) sulfide (cinnabar)", prod_ro: "sulfură de mercur(II) (cinabru)", color_en: "black metacinnabar / red cinnabar", color_ro: "cinabru roșu / metacinabru negru" },
        HalideRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "B2S3", prod_ph: "s", prod_en: "boron trisulfide", prod_ro: "trisulfură de bor", color_en: "white polymeric moisture-sensitive solid", color_ro: "solid alb polimeric sensibil la umiditate" },
        HalideRow { elem: "Al", elem_ph: "s", elem_en: "Aluminum", elem_ro: "Aluminiu", prod: "Al2S3", prod_ph: "s", prod_en: "aluminum sulfide", prod_ro: "sulfură de aluminiu", color_en: "grayish-yellow moisture-sensitive solid", color_ro: "solid galben-cenușiu sensibil la umiditate" },
        HalideRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "Ga2S3", prod_ph: "s", prod_en: "gallium(III) sulfide", prod_ro: "sulfură de galiu(III)", color_en: "yellow crystalline semiconductor", color_ro: "semiconductor cristalin galben" },
        HalideRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "In2S3", prod_ph: "s", prod_en: "indium(III) sulfide", prod_ro: "sulfură de indiu(III)", color_en: "orange-red semiconductor powder", color_ro: "pulbere semiconductoare roșu-portocalie" },
        HalideRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "Tl2S", prod_ph: "s", prod_en: "thallium(I) sulfide", prod_ro: "sulfură de taliu(I)", color_en: "blue-black photosensitive solid", color_ro: "solid fotosensibil albastru-negru" },
        HalideRow { elem: "C", elem_ph: "s", elem_en: "Carbon", elem_ro: "Carbon", prod: "CS2", prod_ph: "l", prod_en: "carbon disulfide", prod_ro: "disulfură de carbon", color_en: "volatile refractive flammable liquid", color_ro: "lichid volatil inflamabil foarte refringent" },
        HalideRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "SiS2", prod_ph: "s", prod_en: "silicon disulfide", prod_ro: "disulfură de siliciu", color_en: "white fibrous polymeric needles", color_ro: "ace fibroase albe polimerice" },
        HalideRow { elem: "Ge", elem_ph: "s", elem_en: "Germanium", elem_ro: "Germaniu", prod: "GeS2", prod_ph: "s", prod_en: "germanium(IV) sulfide", prod_ro: "disulfură de germaniu", color_en: "white crystalline solid", color_ro: "solid cristalin alb" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnS", prod_ph: "s", prod_en: "tin(II) sulfide", prod_ro: "sulfură de staniu(II)", color_en: "dark-gray layered crystals", color_ro: "cristale stratificate cenușiu închis" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnS2", prod_ph: "s", prod_en: "tin(IV) sulfide (mosaic gold)", prod_ro: "disulfură de staniu (aur mozaic)", color_en: "golden-bronze lustrous flakes", color_ro: "fulgi lucioși auriu-bronz" },
        HalideRow { elem: "Pb", elem_ph: "s", elem_en: "Lead", elem_ro: "Plumb", prod: "PbS", prod_ph: "s", prod_en: "lead(II) sulfide (galena)", prod_ro: "sulfură de plumb(II) (galenă)", color_en: "silvery-gray cubic galena", color_ro: "galenă cubică gri-argintie" },
        HalideRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "P4S10", prod_ph: "s", prod_en: "phosphorus pentasulfide", prod_ro: "pentasulfură de fosfor", color_en: "pale-yellow crystalline solid", color_ro: "solid cristalin galben pal" },
        HalideRow { elem: "P4", elem_ph: "s", elem_en: "White phosphorus", elem_ro: "Fosfor alb", prod: "P4S3", prod_ph: "s", prod_en: "tetraphosphorus trisulfide", prod_ro: "trisulfură de tetrafosfor", color_en: "yellow strike-anywhere match solid", color_ro: "solid galben utilizat în chibrituri" },
        HalideRow { elem: "As", elem_ph: "s", elem_en: "Arsenic", elem_ro: "Arsen", prod: "As2S3", prod_ph: "s", prod_en: "arsenic(III) sulfide (orpiment)", prod_ro: "trisulfură de arsen (orpiment)", color_en: "bright-yellow glassy solid", color_ro: "solid sticlos galben aprins" },
        HalideRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "Sb2S3", prod_ph: "s", prod_en: "antimony(III) sulfide (stibnite)", prod_ro: "trisulfură de stibiu (stibină)", color_en: "dark-gray metallic needles", color_ro: "ace cenușiu închis cu luciu metalic" },
        HalideRow { elem: "Bi", elem_ph: "s", elem_en: "Bismuth", elem_ro: "Bismut", prod: "Bi2S3", prod_ph: "s", prod_en: "bismuth(III) sulfide (bismuthinite)", prod_ro: "sulfură de bismut(III) (bismutinit)", color_en: "steel-gray crystalline solid", color_ro: "solid cristalin cenușiu-oțel" },
    ];
    emit_halogen_batch(
        em,
        "S",
        "s",
        "Sulfur",
        "Sulf",
        "s",
        "300-700 C, sealed quartz tube or inert atmosphere",
        "300-700 C, tub de cuarț etanș sau atmosferă inertă",
        "combines exothermically with sulfur yielding",
        "se combină exoterm cu sulful producând",
        SULFIDES,
    );

    // --- Selenides (+ Se) ---
    #[rustfmt::skip]
    const SELENIDES: &[HalideRow] = &[
        HalideRow { elem: "H2", elem_ph: "g", elem_en: "Hydrogen", elem_ro: "Hidrogen", prod: "H2Se", prod_ph: "g", prod_en: "hydrogen selenide", prod_ro: "hidrogen seleniat", color_en: "colorless extremely toxic gas", color_ro: "gaz incolor extrem de toxic" },
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "Li2Se", prod_ph: "s", prod_en: "lithium selenide", prod_ro: "seleniură de litiu", color_en: "white to pale-red cubic solid", color_ro: "solid cubic alb spre roșu pal" },
        HalideRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "Na2Se", prod_ph: "s", prod_en: "sodium selenide", prod_ro: "seleniură de sodiu", color_en: "white air-sensitive crystals", color_ro: "cristale albe sensibile la aer" },
        HalideRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "K2Se", prod_ph: "s", prod_en: "potassium selenide", prod_ro: "seleniură de potasiu", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "Rb2Se", prod_ph: "s", prod_en: "rubidium selenide", prod_ro: "seleniură de rubidiu", color_en: "white cubic crystals", color_ro: "cristale cubice albe" },
        HalideRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "Cs2Se", prod_ph: "s", prod_en: "cesium selenide", prod_ro: "seleniură de cesiu", color_en: "pale crystalline solid", color_ro: "solid cristalin deschis" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "BeSe", prod_ph: "s", prod_en: "beryllium selenide", prod_ro: "seleniură de beriliu", color_en: "gray-white semiconductor", color_ro: "semiconductor alb-cenușiu" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgSe", prod_ph: "s", prod_en: "magnesium selenide", prod_ro: "seleniură de magneziu", color_en: "light-gray crystalline solid", color_ro: "solid cristalin cenușiu deschis" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaSe", prod_ph: "s", prod_en: "calcium selenide", prod_ro: "seleniură de calciu", color_en: "white crystalline powder", color_ro: "pulbere cristalină albă" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrSe", prod_ph: "s", prod_en: "strontium selenide", prod_ro: "seleniură de stronțiu", color_en: "white cubic powder", color_ro: "pulbere cubică albă" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaSe", prod_ph: "s", prod_en: "barium selenide", prod_ro: "seleniură de bariu", color_en: "white moisture-sensitive solid", color_ro: "solid alb sensibil la umiditate" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "Y2Se3", prod_ph: "s", prod_en: "yttrium(III) selenide", prod_ro: "seleniură de ytriu(III)", color_en: "dark-brown refractory solid", color_ro: "solid refractar brun închis" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "La2Se3", prod_ph: "s", prod_en: "lanthanum(III) selenide", prod_ro: "seleniură de lantan(III)", color_en: "brick-red refractory solid", color_ro: "solid refractar roșu-cărămiziu" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiSe2", prod_ph: "s", prod_en: "titanium(IV) selenide", prod_ro: "diseleniură de titan", color_en: "dark bronze-violet layered flakes", color_ro: "fulgi stratificați bronz-violet" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrSe2", prod_ph: "s", prod_en: "zirconium(IV) selenide", prod_ro: "diseleniură de zirconiu", color_en: "dark-gray layered crystals", color_ro: "cristale stratificate cenușiu închis" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfSe2", prod_ph: "s", prod_en: "hafnium(IV) selenide", prod_ro: "diseleniură de hafniu", color_en: "dark-brown layered flakes", color_ro: "fulgi stratificați brun închis" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VSe2", prod_ph: "s", prod_en: "vanadium(IV) selenide", prod_ro: "diseleniură de vanadiu", color_en: "metallic gray layered solid", color_ro: "solid stratificat cenușiu metalic" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbSe2", prod_ph: "s", prod_en: "niobium(IV) selenide", prod_ro: "diseleniură de niobiu", color_en: "shiny black superconducting flakes", color_ro: "fulgi negri lucioși supraconductori" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaSe2", prod_ph: "s", prod_en: "tantalum(IV) selenide", prod_ro: "diseleniură de tantal", color_en: "black layered metallic solid", color_ro: "solid metalic stratificat negru" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "Cr2Se3", prod_ph: "s", prod_en: "chromium(III) selenide", prod_ro: "seleniură de crom(III)", color_en: "dark-gray magnetic crystals", color_ro: "cristale magnetice cenușiu închis" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "MoSe2", prod_ph: "s", prod_en: "molybdenum(IV) selenide", prod_ro: "diseleniură de molibden", color_en: "silvery-black 2D semiconductor", color_ro: "semiconductor 2D negru-argintiu" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WSe2", prod_ph: "s", prod_en: "tungsten(IV) selenide", prod_ro: "diseleniură de wolfram", color_en: "dark-gray layered semiconductor", color_ro: "semiconductor stratificat cenușiu închis" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "MnSe", prod_ph: "s", prod_en: "manganese(II) selenide", prod_ro: "seleniură de mangan(II)", color_en: "gray-black antiferromagnetic solid", color_ro: "solid antiferomagnetic gri-negru" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeSe", prod_ph: "s", prod_en: "iron(II) selenide", prod_ro: "seleniură de fier(II)", color_en: "black superconducting layered solid", color_ro: "solid stratificat negru supraconductor" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoSe", prod_ph: "s", prod_en: "cobalt(II) selenide", prod_ro: "seleniură de cobalt(II)", color_en: "gray-black metallic solid", color_ro: "solid metalic gri-negru" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiSe", prod_ph: "s", prod_en: "nickel(II) selenide", prod_ro: "seleniură de nichel(II)", color_en: "brassy-gray crystalline solid", color_ro: "solid cristalin gri-arămiu" },
        HalideRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "CuSe", prod_ph: "s", prod_en: "copper(II) selenide", prod_ro: "seleniură de cupru(II)", color_en: "blue-black crystalline solid", color_ro: "solid cristalin albastru-negru" },
        HalideRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "Cu2Se", prod_ph: "s", prod_en: "copper(I) selenide", prod_ro: "seleniură de cupru(I)", color_en: "dark-gray thermoelectric solid", color_ro: "solid termoelectric cenușiu închis" },
        HalideRow { elem: "Ag", elem_ph: "s", elem_en: "Silver", elem_ro: "Argint", prod: "Ag2Se", prod_ph: "s", prod_en: "silver selenide", prod_ro: "seleniură de argint", color_en: "gray-black superionic solid", color_ro: "solid superionic gri-negru" },
        HalideRow { elem: "Zn", elem_ph: "s", elem_en: "Zinc", elem_ro: "Zinc", prod: "ZnSe", prod_ph: "s", prod_en: "zinc selenide", prod_ro: "seleniură de zinc", color_en: "yellow IR-optical semiconductor", color_ro: "semiconductor galben optic IR" },
        HalideRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "CdSe", prod_ph: "s", prod_en: "cadmium selenide", prod_ro: "seleniură de cadmiu", color_en: "dark-red quantum-dot semiconductor", color_ro: "semiconductor roșu închis" },
        HalideRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "HgSe", prod_ph: "s", prod_en: "mercury(II) selenide", prod_ro: "seleniură de mercur(II)", color_en: "gray-black crystalline semimetal", color_ro: "semimetal cristalin gri-negru" },
        HalideRow { elem: "Al", elem_ph: "s", elem_en: "Aluminum", elem_ro: "Aluminiu", prod: "Al2Se3", prod_ph: "s", prod_en: "aluminum selenide", prod_ro: "seleniură de aluminiu", color_en: "yellow-brown moisture-sensitive solid", color_ro: "solid galben-brun sensibil la umiditate" },
        HalideRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "Ga2Se3", prod_ph: "s", prod_en: "gallium(III) selenide", prod_ro: "seleniură de galiu(III)", color_en: "reddish-black semiconductor", color_ro: "semiconductor negru-roșiatic" },
        HalideRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "In2Se3", prod_ph: "s", prod_en: "indium(III) selenide", prod_ro: "seleniură de indiu(III)", color_en: "black phase-change semiconductor", color_ro: "semiconductor negru cu schimbare de fază" },
        HalideRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "Tl2Se", prod_ph: "s", prod_en: "thallium(I) selenide", prod_ro: "seleniură de taliu(I)", color_en: "dark-gray brittle solid", color_ro: "solid casant cenușiu închis" },
        HalideRow { elem: "Ge", elem_ph: "s", elem_en: "Germanium", elem_ro: "Germaniu", prod: "GeSe", prod_ph: "s", prod_en: "germanium(II) selenide", prod_ro: "seleniură de germaniu(II)", color_en: "gray-brown layered crystals", color_ro: "cristale stratificate gri-brune" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnSe", prod_ph: "s", prod_en: "tin(II) selenide", prod_ro: "seleniură de staniu(II)", color_en: "dark-gray thermoelectric crystals", color_ro: "cristale termoelectrice cenușiu închis" },
        HalideRow { elem: "Pb", elem_ph: "s", elem_en: "Lead", elem_ro: "Plumb", prod: "PbSe", prod_ph: "s", prod_en: "lead(II) selenide", prod_ro: "seleniură de plumb(II)", color_en: "gray cubic IR-detector semiconductor", color_ro: "semiconductor cubic gri pentru senzori IR" },
        HalideRow { elem: "As", elem_ph: "s", elem_en: "Arsenic", elem_ro: "Arsen", prod: "As2Se3", prod_ph: "s", prod_en: "arsenic(III) selenide", prod_ro: "triseleniură de arsen", color_en: "dark-brown chalcogenide glass", color_ro: "sticlă calcogenică brun închis" },
        HalideRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "Sb2Se3", prod_ph: "s", prod_en: "antimony(III) selenide", prod_ro: "triseleniură de stibiu", color_en: "black metallic orthorhombic needles", color_ro: "ace ortorombice negre metalice" },
        HalideRow { elem: "Bi", elem_ph: "s", elem_en: "Bismuth", elem_ro: "Bismut", prod: "Bi2Se3", prod_ph: "s", prod_en: "bismuth(III) selenide", prod_ro: "seleniură de bismut(III)", color_en: "gray topological-insulator crystals", color_ro: "cristale gri de izolator topologic" },
    ];
    emit_halogen_batch(
        em,
        "Se",
        "s",
        "Selenium",
        "Seleniu",
        "se",
        "400-800 C, evacuated quartz ampoule",
        "400-800 C, fiolă de cuarț vidată",
        "fuses directly with selenium yielding",
        "se combină direct cu seleniul producând",
        SELENIDES,
    );

    // --- Tellurides (+ Te) ---
    #[rustfmt::skip]
    const TELLURIDES: &[HalideRow] = &[
        HalideRow { elem: "H2", elem_ph: "g", elem_en: "Hydrogen", elem_ro: "Hidrogen", prod: "H2Te", prod_ph: "g", prod_en: "hydrogen telluride", prod_ro: "hidrogen telurat", color_en: "colorless unstable toxic gas", color_ro: "gaz incolor instabil și toxic" },
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "Li2Te", prod_ph: "s", prod_en: "lithium telluride", prod_ro: "telurură de litiu", color_en: "white to gray cubic crystals", color_ro: "cristale cubice albe spre cenușii" },
        HalideRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "Na2Te", prod_ph: "s", prod_en: "sodium telluride", prod_ro: "telurură de sodiu", color_en: "white air-sensitive crystals", color_ro: "cristale albe sensibile la aer" },
        HalideRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "K2Te", prod_ph: "s", prod_en: "potassium telluride", prod_ro: "telurură de potasiu", color_en: "pale-yellow air-sensitive solid", color_ro: "solid galben pal sensibil la aer" },
        HalideRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "Rb2Te", prod_ph: "s", prod_en: "rubidium telluride", prod_ro: "telurură de rubidiu", color_en: "pale reactive cubic solid", color_ro: "solid cubic reactiv deschis" },
        HalideRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "Cs2Te", prod_ph: "s", prod_en: "cesium telluride", prod_ro: "telurură de cesiu", color_en: "UV photocathode crystalline solid", color_ro: "solid cristalin fotocatodic UV" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "BeTe", prod_ph: "s", prod_en: "beryllium telluride", prod_ro: "telurură de beriliu", color_en: "gray zincblende semiconductor", color_ro: "semiconductor cenușiu cristalin" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgTe", prod_ph: "s", prod_en: "magnesium telluride", prod_ro: "telurură de magneziu", color_en: "white hygroscopic solid", color_ro: "solid alb higroscopic" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaTe", prod_ph: "s", prod_en: "calcium telluride", prod_ro: "telurură de calciu", color_en: "white cubic crystals", color_ro: "cristale cubice albe" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrTe", prod_ph: "s", prod_en: "strontium telluride", prod_ro: "telurură de stronțiu", color_en: "white crystalline solid", color_ro: "solid cristalin alb" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaTe", prod_ph: "s", prod_en: "barium telluride", prod_ro: "telurură de bariu", color_en: "yellowish-white cubic solid", color_ro: "solid cubic alb-gălbui" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "La2Te3", prod_ph: "s", prod_en: "lanthanum(III) telluride", prod_ro: "telurură de lantan(III)", color_en: "dark-gray thermoelectric solid", color_ro: "solid termoelectric cenușiu închis" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiTe2", prod_ph: "s", prod_en: "titanium(IV) telluride", prod_ro: "ditelurură de titan", color_en: "silvery-gray layered flakes", color_ro: "fulgi stratificați gri-argintii" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrTe2", prod_ph: "s", prod_en: "zirconium(IV) telluride", prod_ro: "ditelurură de zirconiu", color_en: "metallic gray layered solid", color_ro: "solid stratificat cenușiu metalic" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfTe2", prod_ph: "s", prod_en: "hafnium(IV) telluride", prod_ro: "ditelurură de hafniu", color_en: "dark metallic lamellar crystals", color_ro: "cristale lamelare metalice închise" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbTe2", prod_ph: "s", prod_en: "niobium(IV) telluride", prod_ro: "ditelurură de niobiu", color_en: "silvery-black layered flakes", color_ro: "fulgi stratificați negru-argintii" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaTe2", prod_ph: "s", prod_en: "tantalum(IV) telluride", prod_ro: "ditelurură de tantal", color_en: "gray-black layered solid", color_ro: "solid stratificat gri-negru" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "MoTe2", prod_ph: "s", prod_en: "molybdenum(IV) telluride", prod_ro: "ditelurură de molibden", color_en: "gray metallic 2D crystals", color_ro: "cristale 2D cenușii metalice" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WTe2", prod_ph: "s", prod_en: "tungsten(IV) telluride", prod_ro: "ditelurură de wolfram", color_en: "gray semimetallic layered crystals", color_ro: "cristale stratificate semimetalice cenușii" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "MnTe", prod_ph: "s", prod_en: "manganese(II) telluride", prod_ro: "telurură de mangan(II)", color_en: "dark-gray magnetic semiconductor", color_ro: "semiconductor magnetic cenușiu închis" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeTe", prod_ph: "s", prod_en: "iron(II) telluride", prod_ro: "telurură de fier(II)", color_en: "metallic dark-gray layered solid", color_ro: "solid stratificat gri închis metalic" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoTe", prod_ph: "s", prod_en: "cobalt(II) telluride", prod_ro: "telurură de cobalt(II)", color_en: "gray metallic solid", color_ro: "solid metalic cenușiu" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiTe", prod_ph: "s", prod_en: "nickel(II) telluride", prod_ro: "telurură de nichel(II)", color_en: "gray metallic crystals", color_ro: "cristale metalice cenușii" },
        HalideRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "Cu2Te", prod_ph: "s", prod_en: "copper(I) telluride", prod_ro: "telurură de cupru(I)", color_en: "bluish-gray metallic solid", color_ro: "solid metalic gri-albăstrui" },
        HalideRow { elem: "Ag", elem_ph: "s", elem_en: "Silver", elem_ro: "Argint", prod: "Ag2Te", prod_ph: "s", prod_en: "silver telluride (hessite)", prod_ro: "telurură de argint (hesit)", color_en: "lead-gray malleable solid", color_ro: "solid maleabil cenușiu-plumb" },
        HalideRow { elem: "Zn", elem_ph: "s", elem_en: "Zinc", elem_ro: "Zinc", prod: "ZnTe", prod_ph: "s", prod_en: "zinc telluride", prod_ro: "telurură de zinc", color_en: "ruby-red optoelectronic crystal", color_ro: "cristal optoelectronic roșu-rubiniu" },
        HalideRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "CdTe", prod_ph: "s", prod_en: "cadmium telluride", prod_ro: "telurură de cadmiu", color_en: "black solar-cell semiconductor", color_ro: "semiconductor fotovoltaic negru" },
        HalideRow { elem: "Hg", elem_ph: "l", elem_en: "Mercury", elem_ro: "Mercur", prod: "HgTe", prod_ph: "s", prod_en: "mercury(II) telluride", prod_ro: "telurură de mercur(II)", color_en: "dark-gray zero-gap semimetal", color_ro: "semimetal cenușiu închis" },
        HalideRow { elem: "Al", elem_ph: "s", elem_en: "Aluminum", elem_ro: "Aluminiu", prod: "Al2Te3", prod_ph: "s", prod_en: "aluminum telluride", prod_ro: "telurură de aluminiu", color_en: "dark-gray moisture-sensitive solid", color_ro: "solid cenușiu închis sensibil la umiditate" },
        HalideRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "Ga2Te3", prod_ph: "s", prod_en: "gallium(III) telluride", prod_ro: "telurură de galiu(III)", color_en: "black brittle semiconductor", color_ro: "semiconductor negru casant" },
        HalideRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "In2Te3", prod_ph: "s", prod_en: "indium(III) telluride", prod_ro: "telurură de indiu(III)", color_en: "black crystalline solid", color_ro: "solid cristalin negru" },
        HalideRow { elem: "Tl", elem_ph: "s", elem_en: "Thallium", elem_ro: "Taliu", prod: "Tl2Te", prod_ph: "s", prod_en: "thallium(I) telluride", prod_ro: "telurură de taliu(I)", color_en: "dark metallic thermoelectric solid", color_ro: "solid termoelectric metalic închis" },
        HalideRow { elem: "Ge", elem_ph: "s", elem_en: "Germanium", elem_ro: "Germaniu", prod: "GeTe", prod_ph: "s", prod_en: "germanium(II) telluride", prod_ro: "telurură de germaniu(II)", color_en: "gray phase-change chalcogenide", color_ro: "calcogenură cenușie cu schimbare de fază" },
        HalideRow { elem: "Sn", elem_ph: "s", elem_en: "Tin", elem_ro: "Staniu", prod: "SnTe", prod_ph: "s", prod_en: "tin(II) telluride", prod_ro: "telurură de staniu(II)", color_en: "gray cubic semiconductor", color_ro: "semiconductor cubic cenușiu" },
        HalideRow { elem: "Pb", elem_ph: "s", elem_en: "Lead", elem_ro: "Plumb", prod: "PbTe", prod_ph: "s", prod_en: "lead(II) telluride", prod_ro: "telurură de plumb(II)", color_en: "silvery-gray thermoelectric solid", color_ro: "solid termoelectric gri-argintiu" },
        HalideRow { elem: "Sb", elem_ph: "s", elem_en: "Antimony", elem_ro: "Stibiu", prod: "Sb2Te3", prod_ph: "s", prod_en: "antimony(III) telluride", prod_ro: "tritelurură de stibiu", color_en: "gray layered thermoelectric solid", color_ro: "solid termoelectric stratificat cenușiu" },
        HalideRow { elem: "Bi", elem_ph: "s", elem_en: "Bismuth", elem_ro: "Bismut", prod: "Bi2Te3", prod_ph: "s", prod_en: "bismuth(III) telluride", prod_ro: "telurură de bismut(III)", color_en: "silvery-gray Peltier thermoelectric", color_ro: "material termoelectric Peltier gri-argintiu" },
    ];
    emit_halogen_batch(
        em,
        "Te",
        "s",
        "Tellurium",
        "Telur",
        "te",
        "500-900 C, evacuated sealed quartz tube",
        "500-900 C, tub de cuarț vidat și etanș",
        "alloys exothermically with tellurium yielding",
        "se combină exoterm cu telurul producând",
        TELLURIDES,
    );
}

fn emit_element_pnictides_hydrides_carbides(em: &mut Emitter) {
    // --- Nitrides (+ N2) ---
    #[rustfmt::skip]
    const NITRIDES: &[HalideRow] = &[
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "Li3N", prod_ph: "s", prod_en: "lithium nitride", prod_ro: "azotură de litiu", color_en: "ruby-red ionic nitride (unique among alkalis)", color_ro: "azotură ionică roșu-rubiniu (unică între metalele alcaline)" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "Be3N2", prod_ph: "s", prod_en: "beryllium nitride", prod_ro: "azotură de beriliu", color_en: "white refractory powder", color_ro: "pulbere albă refractară" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "Ca3N2", prod_ph: "s", prod_en: "calcium nitride", prod_ro: "azotură de calciu", color_en: "red-brown crystalline nitride", color_ro: "azotură cristalină brun-roșcată" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "Sr3N2", prod_ph: "s", prod_en: "strontium nitride", prod_ro: "azotură de stronțiu", color_en: "black air-sensitive solid", color_ro: "solid negru sensibil la aer" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "Ba3N2", prod_ph: "s", prod_en: "barium nitride", prod_ro: "azotură de bariu", color_en: "yellow-brown moisture-sensitive solid", color_ro: "solid galben-brun sensibil la umiditate" },
        HalideRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "BN", prod_ph: "s", prod_en: "boron nitride", prod_ro: "azotură de bor", color_en: "white lubricating ceramic (white graphite)", color_ro: "ceramică albă lubrifiantă (grafit alb)" },
        HalideRow { elem: "Al", elem_ph: "s", elem_en: "Aluminum", elem_ro: "Aluminiu", prod: "AlN", prod_ph: "s", prod_en: "aluminum nitride", prod_ro: "azotură de aluminiu", color_en: "white thermally conductive ceramic", color_ro: "ceramică albă cu conductivitate termică mare" },
        HalideRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "Si3N4", prod_ph: "s", prod_en: "silicon nitride", prod_ro: "azotură de siliciu", color_en: "gray ultra-tough structural ceramic", color_ro: "ceramică structurală cenușie ultrarezistentă" },
        HalideRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "ScN", prod_ph: "s", prod_en: "scandium nitride", prod_ro: "azotură de scandiu", color_en: "dark-blue refractory semiconductor", color_ro: "semiconductor refractar albastru închis" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YN", prod_ph: "s", prod_en: "yttrium nitride", prod_ro: "azotură de ytriu", color_en: "blue-violet moisture-sensitive solid", color_ro: "solid albastru-violet sensibil la umiditate" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaN", prod_ph: "s", prod_en: "lanthanum nitride", prod_ro: "azotură de lantan", color_en: "black rock-salt solid", color_ro: "solid negru cristalin" },
        HalideRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "CeN", prod_ph: "s", prod_en: "cerium nitride", prod_ro: "azotură de ceriu", color_en: "bronze-colored metallic nitride", color_ro: "azotură metalică de culoarea bronzului" },
        HalideRow { elem: "Nd", elem_ph: "s", elem_en: "Neodymium", elem_ro: "Neodim", prod: "NdN", prod_ph: "s", prod_en: "neodymium nitride", prod_ro: "azotură de neodim", color_en: "dark-gray cubic solid", color_ro: "solid cubic cenușiu închis" },
        HalideRow { elem: "Gd", elem_ph: "s", elem_en: "Gadolinium", elem_ro: "Gadoliniu", prod: "GdN", prod_ph: "s", prod_en: "gadolinium nitride", prod_ro: "azotură de gadoliniu", color_en: "black ferromagnetic solid", color_ro: "solid feromagnetic negru" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiN", prod_ph: "s", prod_en: "titanium nitride", prod_ro: "azotură de titan", color_en: "golden-yellow ultra-hard coating", color_ro: "strat ultradur galben-auriu" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrN", prod_ph: "s", prod_en: "zirconium nitride", prod_ro: "azotură de zirconiu", color_en: "pale-gold refractory ceramic", color_ro: "ceramică refractară auriu pal" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfN", prod_ph: "s", prod_en: "hafnium nitride", prod_ro: "azotură de hafniu", color_en: "yellow-brown ultra-refractory ceramic", color_ro: "ceramică ultrarefractară galben-brună" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VN", prod_ph: "s", prod_en: "vanadium nitride", prod_ro: "azotură de vanadiu", color_en: "gray-brown hard interstitial solid", color_ro: "solid interstițial dur gri-brun" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbN", prod_ph: "s", prod_en: "niobium nitride", prod_ro: "azotură de niobiu", color_en: "dark-gray superconducting ceramic", color_ro: "ceramică supraconductoare cenușiu închis" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaN", prod_ph: "s", prod_en: "tantalum nitride", prod_ro: "azotură de tantal", color_en: "dark-gray hard barrier ceramic", color_ro: "ceramică dură de barieră cenușiu închis" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "CrN", prod_ph: "s", prod_en: "chromium nitride", prod_ro: "azotură de crom", color_en: "black corrosion-resistant ceramic", color_ro: "ceramică neagră rezistentă la coroziune" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "Cr2N", prod_ph: "s", prod_en: "dichromium nitride", prod_ro: "azotură de dicrom", color_en: "gray hard metallic nitride", color_ro: "azotură metalică dură cenușie" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "Mo2N", prod_ph: "s", prod_en: "dimolybdenum nitride", prod_ro: "azotură de dimolibden", color_en: "dark-gray catalytic interstitial solid", color_ro: "solid interstițial catalitic cenușiu închis" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "Mn3N2", prod_ph: "s", prod_en: "manganese nitride", prod_ro: "azotură de mangan", color_en: "dark metallic powder", color_ro: "pulbere metalică închisă" },
        HalideRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "Th3N4", prod_ph: "s", prod_en: "thorium(IV) nitride", prod_ro: "azotură de toriu(IV)", color_en: "brown refractory ceramic", color_ro: "ceramică refractară brună" },
        HalideRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "UN", prod_ph: "s", prod_en: "uranium mononitride", prod_ro: "monoazotură de uraniu", color_en: "dark-gray dense nuclear ceramic", color_ro: "ceramică nucleară densă cenușiu închis" },
    ];
    emit_halogen_batch(
        em,
        "N2",
        "g",
        "Nitrogen",
        "Azot",
        "n2",
        "700-1400 C, dry N2 gas (Li reacts even at 25 C)",
        "700-1400 C, N2 gazos uscat (Li reacționează chiar la 25 C)",
        "fixes nitrogen directly forming",
        "fixează azotul direct formând",
        NITRIDES,
    );

    // --- Phosphides (+ P4) ---
    #[rustfmt::skip]
    const PHOSPHIDES: &[HalideRow] = &[
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "Li3P", prod_ph: "s", prod_en: "lithium phosphide", prod_ro: "fosfură de litiu", color_en: "red-brown ionic solid", color_ro: "solid ionic brun-roșcat" },
        HalideRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "Na3P", prod_ph: "s", prod_en: "sodium phosphide", prod_ro: "fosfură de sodiu", color_en: "black-red moisture-sensitive solid", color_ro: "solid roșu-negru sensibil la umiditate" },
        HalideRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "K3P", prod_ph: "s", prod_en: "potassium phosphide", prod_ro: "fosfură de potasiu", color_en: "dark-green reactive solid", color_ro: "solid reactiv verde închis" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "Mg3P2", prod_ph: "s", prod_en: "magnesium phosphide", prod_ro: "fosfură de magneziu", color_en: "yellow-green moisture-sensitive solid", color_ro: "solid galben-verzui sensibil la umiditate" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "Ca3P2", prod_ph: "s", prod_en: "calcium phosphide", prod_ro: "fosfură de calciu", color_en: "red-brown solid (marine flare reagent)", color_ro: "solid brun-roșcat (reactiv pentru semnale maritime)" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "Sr3P2", prod_ph: "s", prod_en: "strontium phosphide", prod_ro: "fosfură de stronțiu", color_en: "dark-brown reactive powder", color_ro: "pulbere reactivă brun închis" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "Ba3P2", prod_ph: "s", prod_en: "barium phosphide", prod_ro: "fosfură de bariu", color_en: "brown-black solid", color_ro: "solid brun-negru" },
        HalideRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "BP", prod_ph: "s", prod_en: "boron phosphide", prod_ro: "fosfură de bor", color_en: "red-brown hard refractory semiconductor", color_ro: "semiconductor refractar dur brun-roșcat" },
        HalideRow { elem: "Al", elem_ph: "s", elem_en: "Aluminum", elem_ro: "Aluminiu", prod: "AlP", prod_ph: "s", prod_en: "aluminum phosphide", prod_ro: "fosfură de aluminiu", color_en: "dark-gray to yellow-green solid", color_ro: "solid cenușiu închis spre galben-verzui" },
        HalideRow { elem: "Ga", elem_ph: "s", elem_en: "Gallium", elem_ro: "Galiu", prod: "GaP", prod_ph: "s", prod_en: "gallium phosphide", prod_ro: "fosfură de galiu", color_en: "amber-orange LED semiconductor", color_ro: "semiconductor LED portocaliu-chihlimbar" },
        HalideRow { elem: "In", elem_ph: "s", elem_en: "Indium", elem_ro: "Indiu", prod: "InP", prod_ph: "s", prod_en: "indium phosphide", prod_ro: "fosfură de indiu", color_en: "silvery-black high-speed semiconductor", color_ro: "semiconductor de mare viteză negru-argintiu" },
        HalideRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "ScP", prod_ph: "s", prod_en: "scandium phosphide", prod_ro: "fosfură de scandiu", color_en: "black refractory cubic solid", color_ro: "solid cubic refractar negru" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YP", prod_ph: "s", prod_en: "yttrium phosphide", prod_ro: "fosfură de ytriu", color_en: "dark-gray crystalline solid", color_ro: "solid cristalin cenușiu închis" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaP", prod_ph: "s", prod_en: "lanthanum phosphide", prod_ro: "fosfură de lantan", color_en: "black moisture-sensitive solid", color_ro: "solid negru sensibil la umiditate" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiP", prod_ph: "s", prod_en: "titanium phosphide", prod_ro: "fosfură de titan", color_en: "gray metallic refractory solid", color_ro: "solid refractar metalic cenușiu" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrP", prod_ph: "s", prod_en: "zirconium phosphide", prod_ro: "fosfură de zirconiu", color_en: "gray hard metallic solid", color_ro: "solid metalic dur cenușiu" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VP", prod_ph: "s", prod_en: "vanadium phosphide", prod_ro: "fosfură de vanadiu", color_en: "gray-black metallic powder", color_ro: "pulbere metalică gri-neagră" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "CrP", prod_ph: "s", prod_en: "chromium phosphide", prod_ro: "fosfură de crom", color_en: "gray-black refractory solid", color_ro: "solid refractar gri-negru" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "MnP", prod_ph: "s", prod_en: "manganese phosphide", prod_ro: "fosfură de mangan", color_en: "gray metallic magnetic solid", color_ro: "solid magnetic metalic cenușiu" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "Fe2P", prod_ph: "s", prod_en: "diiron phosphide", prod_ro: "fosfură de difier", color_en: "blue-gray metallic alloy solid", color_ro: "aliaj metalic solid gri-albăstrui" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "Co2P", prod_ph: "s", prod_en: "dicobalt phosphide", prod_ro: "fosfură de dicobalt", color_en: "gray catalytic needles", color_ro: "ace catalitice cenușii" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "Ni2P", prod_ph: "s", prod_en: "dinickel phosphide", prod_ro: "fosfură de dinichel", color_en: "gray hydrotreating catalyst solid", color_ro: "solid catalitic cenușiu" },
        HalideRow { elem: "Cu", elem_ph: "s", elem_en: "Copper", elem_ro: "Cupru", prod: "Cu3P", prod_ph: "s", prod_en: "copper(I) phosphide", prod_ro: "fosfură de cupru(I)", color_en: "brittle dark-gray metallic solid", color_ro: "solid metalic casant cenușiu închis" },
        HalideRow { elem: "Zn", elem_ph: "s", elem_en: "Zinc", elem_ro: "Zinc", prod: "Zn3P2", prod_ph: "s", prod_en: "zinc phosphide", prod_ro: "fosfură de zinc", color_en: "dark-gray crystalline semiconductor", color_ro: "semiconductor cristalin cenușiu închis" },
        HalideRow { elem: "Cd", elem_ph: "s", elem_en: "Cadmium", elem_ro: "Cadmiu", prod: "Cd3P2", prod_ph: "s", prod_en: "cadmium phosphide", prod_ro: "fosfură de cadmiu", color_en: "gray lustrous IR semiconductor", color_ro: "semiconductor IR cenușiu lucios" },
        HalideRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "SiP", prod_ph: "s", prod_en: "silicon monophosphide", prod_ro: "monofosfură de siliciu", color_en: "yellow-brown layered solid", color_ro: "solid stratificat galben-brun" },
    ];
    emit_halogen_batch(
        em,
        "P4",
        "s",
        "White phosphorus",
        "Fosfor alb",
        "p4",
        "500-900 C, evacuated quartz ampoule, inert atmosphere",
        "500-900 C, fiolă de cuarț vidată, atmosferă inertă",
        "reacts directly with phosphorus vapor yielding",
        "reacționează direct cu vaporii de fosfor producând",
        PHOSPHIDES,
    );

    // --- Hydrides (+ H2) ---
    #[rustfmt::skip]
    const HYDRIDES: &[HalideRow] = &[
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "LiH", prod_ph: "s", prod_en: "lithium hydride", prod_ro: "hidrură de litiu", color_en: "white ionic saline hydride", color_ro: "hidrură salină ionică albă" },
        HalideRow { elem: "Na", elem_ph: "s", elem_en: "Sodium", elem_ro: "Sodiu", prod: "NaH", prod_ph: "s", prod_en: "sodium hydride", prod_ro: "hidrură de sodiu", color_en: "silvery-white reactive hydride", color_ro: "hidrură reactivă alb-argintie" },
        HalideRow { elem: "K", elem_ph: "s", elem_en: "Potassium", elem_ro: "Potasiu", prod: "KH", prod_ph: "s", prod_en: "potassium hydride", prod_ro: "hidrură de potasiu", color_en: "white pyrophoric superbase hydride", color_ro: "hidrură albă piroforică superbazică" },
        HalideRow { elem: "Rb", elem_ph: "s", elem_en: "Rubidium", elem_ro: "Rubidiu", prod: "RbH", prod_ph: "s", prod_en: "rubidium hydride", prod_ro: "hidrură de rubidiu", color_en: "white crystalline saline hydride", color_ro: "hidrură salină albă cristalină" },
        HalideRow { elem: "Cs", elem_ph: "s", elem_en: "Cesium", elem_ro: "Cesiu", prod: "CsH", prod_ph: "s", prod_en: "cesium hydride", prod_ro: "hidrură de cesiu", color_en: "white ultra-reactive hydride", color_ro: "hidrură albă ultrareactivă" },
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgH2", prod_ph: "s", prod_en: "magnesium hydride", prod_ro: "hidrură de magneziu", color_en: "white hydrogen-storage powder", color_ro: "pulbere albă pentru stocarea hidrogenului" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaH2", prod_ph: "s", prod_en: "calcium hydride", prod_ro: "hidrură de calciu", color_en: "grayish-white desiccant granules", color_ro: "granule desicante alb-cenușii" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrH2", prod_ph: "s", prod_en: "strontium hydride", prod_ro: "hidrură de stronțiu", color_en: "white saline hydride powder", color_ro: "pulbere albă de hidrură salină" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaH2", prod_ph: "s", prod_en: "barium hydride", prod_ro: "hidrură de bariu", color_en: "gray moisture-sensitive solid", color_ro: "solid cenușiu sensibil la umiditate" },
        HalideRow { elem: "Sc", elem_ph: "s", elem_en: "Scandium", elem_ro: "Scandiu", prod: "ScH2", prod_ph: "s", prod_en: "scandium dihydride", prod_ro: "dihidrură de scandiu", color_en: "dark metallic interstitial hydride", color_ro: "hidrură interstițială metalică închisă" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YH2", prod_ph: "s", prod_en: "yttrium dihydride", prod_ro: "dihidrură de ytriu", color_en: "dark-blue metallic hydride", color_ro: "hidrură metalică albastru închis" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YH3", prod_ph: "s", prod_en: "yttrium trihydride", prod_ro: "trihidrură de ytriu", color_en: "translucent yellow-green insulator", color_ro: "izolator translucid galben-verzui" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaH2", prod_ph: "s", prod_en: "lanthanum dihydride", prod_ro: "dihidrură de lantan", color_en: "brittle bluish-black metallic solid", color_ro: "solid metalic casant albastru-negru" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaH3", prod_ph: "s", prod_en: "lanthanum trihydride", prod_ro: "trihidrură de lantan", color_en: "blue-black semiconducting hydride", color_ro: "hidrură semiconductoare albastru-neagră" },
        HalideRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "CeH2", prod_ph: "s", prod_en: "cerium dihydride", prod_ro: "dihidrură de ceriu", color_en: "black pyrophoric metallic hydride", color_ro: "hidrură metalică neagră piroforică" },
        HalideRow { elem: "Eu", elem_ph: "s", elem_en: "Europium", elem_ro: "Europiu", prod: "EuH2", prod_ph: "s", prod_en: "europium(II) hydride", prod_ro: "hidrură de europiu(II)", color_en: "dark-gray saline ferromagnetic hydride", color_ro: "hidrură salină feromagnetică cenușiu închis" },
        HalideRow { elem: "Yb", elem_ph: "s", elem_en: "Ytterbium", elem_ro: "Yterbiu", prod: "YbH2", prod_ph: "s", prod_en: "ytterbium(II) hydride", prod_ro: "hidrură de yterbiu(II)", color_en: "gray ionic orthorhombic hydride", color_ro: "hidrură ionică ortorombică cenușie" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiH2", prod_ph: "s", prod_en: "titanium dihydride", prod_ro: "dihidrură de titan", color_en: "dark-gray brittle metallic powder", color_ro: "pulbere metalică casantă cenușiu închis" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrH2", prod_ph: "s", prod_en: "zirconium dihydride", prod_ro: "dihidrură de zirconiu", color_en: "dark-gray neutron-moderator powder", color_ro: "pulbere cenușiu închis moderatoare de neutroni" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfH2", prod_ph: "s", prod_en: "hafnium dihydride", prod_ro: "dihidrură de hafniu", color_en: "gray-black interstitial hydride", color_ro: "hidrură interstițială gri-neagră" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VH", prod_ph: "s", prod_en: "vanadium hydride", prod_ro: "hidrură de vanadiu", color_en: "brittle gray interstitial solid", color_ro: "solid interstițial cenușiu casant" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbH", prod_ph: "s", prod_en: "niobium hydride", prod_ro: "hidrură de niobiu", color_en: "gray metallic hydride powder", color_ro: "pulbere metalică de hidrură cenușie" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaH", prod_ph: "s", prod_en: "tantalum hydride", prod_ro: "hidrură de tantal", color_en: "brittle dark-gray solid", color_ro: "solid casant cenușiu închis" },
        HalideRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "ThH2", prod_ph: "s", prod_en: "thorium dihydride", prod_ro: "dihidrură de toriu", color_en: "black pyrophoric powder", color_ro: "pulbere neagră piroforică" },
        HalideRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "UH3", prod_ph: "s", prod_en: "uranium(III) hydride", prod_ro: "trihidrură de uraniu", color_en: "brown-black pyrophoric powder", color_ro: "pulbere brun-neagră piroforică" },
    ];
    emit_halogen_batch(
        em,
        "H2",
        "g",
        "Hydrogen",
        "Hidrogen",
        "h2",
        "250-650 C, pressurized dry H2 gas",
        "250-650 C, H2 gazos uscat sub presiune",
        "absorbs hydrogen gas exothermically forming",
        "absoarbe hidrogenul gazos exoterm formând",
        HYDRIDES,
    );

    // --- Carbides (+ C) ---
    #[rustfmt::skip]
    const CARBIDES: &[HalideRow] = &[
        HalideRow { elem: "Li", elem_ph: "s", elem_en: "Lithium", elem_ro: "Litiu", prod: "Li2C2", prod_ph: "s", prod_en: "lithium acetylide", prod_ro: "acetilură de litiu", color_en: "white ionic carbide", color_ro: "carbură ionică albă" },
        HalideRow { elem: "Be", elem_ph: "s", elem_en: "Beryllium", elem_ro: "Beriliu", prod: "Be2C", prod_ph: "s", prod_en: "beryllium carbide", prod_ro: "carbură de beriliu", color_en: "brick-red hard methanide", color_ro: "metanură dură roșu-cărămizie" },
        HalideRow { elem: "Al", elem_ph: "s", elem_en: "Aluminum", elem_ro: "Aluminiu", prod: "Al4C3", prod_ph: "s", prod_en: "aluminum carbide", prod_ro: "carbură de aluminiu", color_en: "pale-yellow crystalline methanide", color_ro: "metanură cristalină galben pal" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaC2", prod_ph: "s", prod_en: "calcium carbide", prod_ro: "carbură de calciu (carbid)", color_en: "gray crystalline acetylide", color_ro: "acetilură cristalină cenușie" },
        HalideRow { elem: "Sr", elem_ph: "s", elem_en: "Strontium", elem_ro: "Stronțiu", prod: "SrC2", prod_ph: "s", prod_en: "strontium carbide", prod_ro: "carbură de stronțiu", color_en: "black reactive acetylide", color_ro: "acetilură reactivă neagră" },
        HalideRow { elem: "Ba", elem_ph: "s", elem_en: "Barium", elem_ro: "Bariu", prod: "BaC2", prod_ph: "s", prod_en: "barium carbide", prod_ro: "carbură de bariu", color_en: "gray crystalline acetylide", color_ro: "acetilură cristalină cenușie" },
        HalideRow { elem: "Y", elem_ph: "s", elem_en: "Yttrium", elem_ro: "Ytriu", prod: "YC2", prod_ph: "s", prod_en: "yttrium dicarbide", prod_ro: "dicarbură de ytriu", color_en: "yellowish metallic carbide", color_ro: "carbură metalică gălbuie" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaC2", prod_ph: "s", prod_en: "lanthanum dicarbide", prod_ro: "dicarbură de lantan", color_en: "golden-yellow reactive carbide", color_ro: "carbură reactivă galben-aurie" },
        HalideRow { elem: "Ce", elem_ph: "s", elem_en: "Cerium", elem_ro: "Ceriu", prod: "CeC2", prod_ph: "s", prod_en: "cerium dicarbide", prod_ro: "dicarbură de ceriu", color_en: "reddish-gold metallic carbide", color_ro: "carbură metalică auriu-roșiatică" },
        HalideRow { elem: "Th", elem_ph: "s", elem_en: "Thorium", elem_ro: "Toriu", prod: "ThC2", prod_ph: "s", prod_en: "thorium dicarbide", prod_ro: "dicarbură de toriu", color_en: "yellow high-temperature ceramic", color_ro: "ceramică galbenă de înaltă temperatură" },
        HalideRow { elem: "U", elem_ph: "s", elem_en: "Uranium", elem_ro: "Uraniu", prod: "UC2", prod_ph: "s", prod_en: "uranium dicarbide", prod_ro: "dicarbură de uraniu", color_en: "dark-gray nuclear fuel carbide", color_ro: "carbură nucleară cenușiu închis" },
        HalideRow { elem: "B", elem_ph: "s", elem_en: "Boron", elem_ro: "Bor", prod: "B4C", prod_ph: "s", prod_en: "boron carbide", prod_ro: "carbură de bor", color_en: "black ultra-hard armor ceramic", color_ro: "ceramică neagră ultradură de blindaj" },
        HalideRow { elem: "Si", elem_ph: "s", elem_en: "Silicon", elem_ro: "Siliciu", prod: "SiC", prod_ph: "s", prod_en: "silicon carbide (carborundum)", prod_ro: "carbură de siliciu (carborund)", color_en: "iridescent dark-green/black abrasive", color_ro: "abraziv irizat negru-verzui ultradur" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiC", prod_ph: "s", prod_en: "titanium carbide", prod_ro: "carbură de titan", color_en: "black ultra-hard cermet solid", color_ro: "solid ceramic-metalic negru ultradur" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrC", prod_ph: "s", prod_en: "zirconium carbide", prod_ro: "carbură de zirconiu", color_en: "gray ultra-refractory ceramic", color_ro: "ceramică ultrarefractară cenușie" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfC", prod_ph: "s", prod_en: "hafnium carbide", prod_ro: "carbură de hafniu", color_en: "gray extreme-melting ceramic (~3900 C)", color_ro: "ceramică cenușie extrem de refractară (~3900 C)" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VC", prod_ph: "s", prod_en: "vanadium carbide", prod_ro: "carbură de vanadiu", color_en: "black hard tool-steel carbide", color_ro: "carbură neagră dură pentru oțeluri" },
        HalideRow { elem: "Nb", elem_ph: "s", elem_en: "Niobium", elem_ro: "Niobiu", prod: "NbC", prod_ph: "s", prod_en: "niobium carbide", prod_ro: "carbură de niobiu", color_en: "lavender-gray hard refractory solid", color_ro: "solid refractar dur gri-lavandă" },
        HalideRow { elem: "Ta", elem_ph: "s", elem_en: "Tantalum", elem_ro: "Tantal", prod: "TaC", prod_ph: "s", prod_en: "tantalum carbide", prod_ro: "carbură de tantal", color_en: "golden-brown ultra-refractory carbide", color_ro: "carbură ultrarefractară brun-aurie" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "Cr3C2", prod_ph: "s", prod_en: "chromium carbide", prod_ro: "carbură de crom", color_en: "gray corrosion-resistant hard solid", color_ro: "solid dur cenușiu rezistent la coroziune" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "Mo2C", prod_ph: "s", prod_en: "dimolybdenum carbide", prod_ro: "carbură de dimolibden", color_en: "gray metallic refractory carbide", color_ro: "carbură refractară metalică cenușie" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WC", prod_ph: "s", prod_en: "tungsten carbide", prod_ro: "carbură de wolfram", color_en: "dense gray ultra-hard cutting ceramic", color_ro: "ceramică densă cenușie ultradură pentru scule" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "W2C", prod_ph: "s", prod_en: "ditungsten carbide", prod_ro: "carbură de diwolfram", color_en: "gray wear-resistant refractory solid", color_ro: "solid refractar cenușiu rezistent la uzură" },
        HalideRow { elem: "Mn", elem_ph: "s", elem_en: "Manganese", elem_ro: "Mangan", prod: "Mn3C", prod_ph: "s", prod_en: "manganese carbide", prod_ro: "carbură de mangan", color_en: "gray metallic orthorhombic solid", color_ro: "solid metalic ortorombic cenușiu" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "Fe3C", prod_ph: "s", prod_en: "iron carbide (cementite)", prod_ro: "carbură de fier (cementită)", color_en: "hard brittle steel-microstructure phase", color_ro: "fază dură casantă din microstructura oțelului" },
    ];
    emit_halogen_batch(
        em,
        "C",
        "s",
        "Carbon",
        "Carbon",
        "c",
        "1200-2000 C, electric furnace, inert/vacuum atmosphere",
        "1200-2000 C, cuptor electric, atmosferă inertă/vid",
        "sinters with graphite at high temperature yielding",
        "sinterizează cu grafitul la temperatură înaltă formând",
        CARBIDES,
    );

    // --- Silicides (+ Si) ---
    #[rustfmt::skip]
    const SILICIDES: &[HalideRow] = &[
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "Mg2Si", prod_ph: "s", prod_en: "magnesium silicide", prod_ro: "siliciură de magneziu", color_en: "slate-blue crystalline solid", color_ro: "solid cristalin albastru-ardezie" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaSi2", prod_ph: "s", prod_en: "calcium disilicide", prod_ro: "disiliciură de calciu", color_en: "gray-black layered solid", color_ro: "solid stratificat gri-negru" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiSi2", prod_ph: "s", prod_en: "titanium disilicide", prod_ro: "disiliciură de titan", color_en: "silvery-gray low-resistance contact solid", color_ro: "solid gri-argintiu cu rezistivitate mică" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrSi2", prod_ph: "s", prod_en: "zirconium disilicide", prod_ro: "disiliciură de zirconiu", color_en: "gray refractory intermetallic", color_ro: "compus intermetalic refractar cenușiu" },
        HalideRow { elem: "V", elem_ph: "s", elem_en: "Vanadium", elem_ro: "Vanadiu", prod: "VSi2", prod_ph: "s", prod_en: "vanadium disilicide", prod_ro: "disiliciură de vanadiu", color_en: "metallic gray prisms", color_ro: "prisme metalice cenușii" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "CrSi2", prod_ph: "s", prod_en: "chromium disilicide", prod_ro: "disiliciură de crom", color_en: "gray thermoelectric solid", color_ro: "solid termoelectric cenușiu" },
        HalideRow { elem: "Mo", elem_ph: "s", elem_en: "Molybdenum", elem_ro: "Molibden", prod: "MoSi2", prod_ph: "s", prod_en: "molybdenum disilicide", prod_ro: "disiliciură de molibden", color_en: "gray oxidation-resistant furnace ceramic", color_ro: "ceramică cenușie pentru elemente de încălzire" },
        HalideRow { elem: "W", elem_ph: "s", elem_en: "Tungsten", elem_ro: "Wolfram", prod: "WSi2", prod_ph: "s", prod_en: "tungsten disilicide", prod_ro: "disiliciură de wolfram", color_en: "blue-gray conductive refractory solid", color_ro: "solid refractar conductor gri-albăstrui" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeSi", prod_ph: "s", prod_en: "iron monosilicide", prod_ro: "monosiliciură de fier", color_en: "silvery-gray metallic ferrosilicon phase", color_ro: "fază metalică gri-argintie de ferosiliciu" },
        HalideRow { elem: "Co", elem_ph: "s", elem_en: "Cobalt", elem_ro: "Cobalt", prod: "CoSi2", prod_ph: "s", prod_en: "cobalt disilicide", prod_ro: "disiliciură de cobalt", color_en: "gray microelectronic contact solid", color_ro: "solid cenușiu pentru contacte microelectronice" },
        HalideRow { elem: "Ni", elem_ph: "s", elem_en: "Nickel", elem_ro: "Nichel", prod: "NiSi", prod_ph: "s", prod_en: "nickel monosilicide", prod_ro: "monosiliciură de nichel", color_en: "metallic gray CMOS contact phase", color_ro: "fază metalică cenușie pentru contacte CMOS" },
    ];
    emit_halogen_batch(
        em,
        "Si",
        "s",
        "Silicon",
        "Siliciu",
        "si",
        "900-1500 C, inert argon furnace",
        "900-1500 C, cuptor în atmosferă inertă de argon",
        "reacts with silicon at high temperature yielding",
        "reacționează cu siliciul la temperatură înaltă producând",
        SILICIDES,
    );

    // --- Borides (+ B) ---
    #[rustfmt::skip]
    const BORIDES: &[HalideRow] = &[
        HalideRow { elem: "Mg", elem_ph: "s", elem_en: "Magnesium", elem_ro: "Magneziu", prod: "MgB2", prod_ph: "s", prod_en: "magnesium diboride (39 K superconductor)", prod_ro: "diborură de magneziu (supraconductor la 39 K)", color_en: "dark-gray superconducting ceramic", color_ro: "ceramică supraconductoare cenușiu închis" },
        HalideRow { elem: "Ca", elem_ph: "s", elem_en: "Calcium", elem_ro: "Calciu", prod: "CaB6", prod_ph: "s", prod_en: "calcium hexaboride", prod_ro: "hexaborură de calciu", color_en: "black hard refractory solid", color_ro: "solid refractar dur negru" },
        HalideRow { elem: "La", elem_ph: "s", elem_en: "Lanthanum", elem_ro: "Lantan", prod: "LaB6", prod_ph: "s", prod_en: "lanthanum hexaboride", prod_ro: "hexaborură de lantan", color_en: "purple-violet thermionic emitter ceramic", color_ro: "ceramică violet-purpurie emițătoare de electroni" },
        HalideRow { elem: "Ti", elem_ph: "s", elem_en: "Titanium", elem_ro: "Titan", prod: "TiB2", prod_ph: "s", prod_en: "titanium diboride", prod_ro: "diborură de titan", color_en: "gray ultra-hard conductive ceramic", color_ro: "ceramică conductoare ultradură cenușie" },
        HalideRow { elem: "Zr", elem_ph: "s", elem_en: "Zirconium", elem_ro: "Zirconiu", prod: "ZrB2", prod_ph: "s", prod_en: "zirconium diboride", prod_ro: "diborură de zirconiu", color_en: "gray ultra-high-temperature ceramic", color_ro: "ceramică cenușie pentru temperaturi ultramari" },
        HalideRow { elem: "Hf", elem_ph: "s", elem_en: "Hafnium", elem_ro: "Hafniu", prod: "HfB2", prod_ph: "s", prod_en: "hafnium diboride", prod_ro: "diborură de hafniu", color_en: "gray hypersonic thermal-shield ceramic", color_ro: "ceramică cenușie refractară aerospațială" },
        HalideRow { elem: "Cr", elem_ph: "s", elem_en: "Chromium", elem_ro: "Crom", prod: "CrB2", prod_ph: "s", prod_en: "chromium diboride", prod_ro: "diborură de crom", color_en: "silvery-gray wear-resistant ceramic", color_ro: "ceramică gri-argintie rezistentă la uzură" },
        HalideRow { elem: "Fe", elem_ph: "s", elem_en: "Iron", elem_ro: "Fier", prod: "FeB", prod_ph: "s", prod_en: "iron monoboride", prod_ro: "monoborură de fier", color_en: "hard gray ferromagnetic ceramic", color_ro: "ceramică feromagnetică dură cenușie" },
    ];
    emit_halogen_batch(
        em,
        "B",
        "s",
        "Boron",
        "Bor",
        "b",
        "1000-1800 C, inert argon atmosphere",
        "1000-1800 C, atmosferă inertă de argon",
        "combines with boron at high temperature yielding",
        "se combină cu borul la temperatură înaltă producând",
        BORIDES,
    );
}

// ============================================================================
// 2. OXIDE HYDRATION, ANHYDRIDES, TERNARY OXIDE-OXIDE & CLASSIC SYNTHESES
// ============================================================================

struct OxideHydrationRow {
    oxide: &'static str,
    ox_ph: &'static str,
    ox_en: &'static str,
    ox_ro: &'static str,
    prod: &'static str,
    prod_ph: &'static str,
    prod_en: &'static str,
    prod_ro: &'static str,
    reversible: bool,
    cond_en: &'static str,
    cond_ro: &'static str,
    obs_en: &'static str,
    obs_ro: &'static str,
}

fn emit_oxide_hydrations(em: &mut Emitter) {
    #[rustfmt::skip]
    const ROWS: &[OxideHydrationRow] = &[
        // Basic oxides + H2O -> Hydroxides
        OxideHydrationRow { oxide: "Li2O", ox_ph: "s", ox_en: "Lithium oxide", ox_ro: "Oxid de litiu", prod: "LiOH", prod_ph: "aq", prod_en: "lithium hydroxide", prod_ro: "hidroxid de litiu", reversible: false, cond_en: "Room temperature, exothermic", cond_ro: "Temperatura camerei, exotermă", obs_en: "White Li2O dissolves exothermically forming strongly alkaline LiOH(aq).", obs_ro: "Li2O alb se dizolvă exoterm formând LiOH(aq) puternic alcalin." },
        OxideHydrationRow { oxide: "K2O", ox_ph: "s", ox_en: "Potassium oxide", ox_ro: "Oxid de potasiu", prod: "KOH", prod_ph: "aq", prod_en: "potassium hydroxide", prod_ro: "hidroxid de potasiu", reversible: false, cond_en: "Room temperature, violent", cond_ro: "Temperatura camerei, violentă", obs_en: "Reacts violently with water releasing intense heat and caustic KOH(aq).", obs_ro: "Reacționează violent cu apa degajând căldură intensă și KOH(aq) caustic." },
        OxideHydrationRow { oxide: "Rb2O", ox_ph: "s", ox_en: "Rubidium oxide", ox_ro: "Oxid de rubidiu", prod: "RbOH", prod_ph: "aq", prod_en: "rubidium hydroxide", prod_ro: "hidroxid de rubidiu", reversible: false, cond_en: "Room temperature, violent", cond_ro: "Temperatura camerei, violentă", obs_en: "Pale-yellow Rb2O hydrates explosively to strongly alkaline RbOH(aq).", obs_ro: "Rb2O galben pal se hidratează violent dând RbOH(aq) puternic alcalin." },
        OxideHydrationRow { oxide: "Cs2O", ox_ph: "s", ox_en: "Cesium oxide", ox_ro: "Oxid de cesiu", prod: "CsOH", prod_ph: "aq", prod_en: "cesium hydroxide", prod_ro: "hidroxid de cesiu", reversible: false, cond_en: "Room temperature, violent", cond_ro: "Temperatura camerei, violentă", obs_en: "Orange Cs2O hisses violently forming ultra-basic CsOH(aq).", obs_ro: "Cs2O portocaliu sfârâie violent formând CsOH(aq) ultrabazic." },
        OxideHydrationRow { oxide: "SrO", ox_ph: "s", ox_en: "Strontium oxide", ox_ro: "Oxid de stronțiu", prod: "Sr(OH)2", prod_ph: "aq", prod_en: "strontium hydroxide", prod_ro: "hidroxid de stronțiu", reversible: false, cond_en: "Room temperature, exothermic", cond_ro: "Temperatura camerei, exotermă", obs_en: "Slakes exothermically yielding alkaline aqueous strontium hydroxide.", obs_ro: "Se stinge exoterm producând hidroxid de stronțiu apos alcalin." },
        OxideHydrationRow { oxide: "BaO", ox_ph: "s", ox_en: "Barium oxide", ox_ro: "Oxid de bariu", prod: "Ba(OH)2", prod_ph: "aq", prod_en: "barium hydroxide (baryta water)", prod_ro: "hidroxid de bariu (apă de barită)", reversible: false, cond_en: "Room temperature, vigorous", cond_ro: "Temperatura camerei, viguroasă", obs_en: "Hisses strongly and heats up producing clear caustic baryta water.", obs_ro: "Sfârâie puternic și se încălzește producând apă de barită caustică." },
        OxideHydrationRow { oxide: "Tl2O", ox_ph: "s", ox_en: "Thallium(I) oxide", ox_ro: "Oxid de taliu(I)", prod: "TlOH", prod_ph: "aq", prod_en: "thallium(I) hydroxide", prod_ro: "hidroxid de taliu(I)", reversible: false, cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "Black Tl2O dissolves cleanly forming strongly basic pale-yellow TlOH(aq).", obs_ro: "Tl2O negru se dizolvă curat formând TlOH(aq) galben pal puternic bazic." },
        OxideHydrationRow { oxide: "La2O3", ox_ph: "s", ox_en: "Lanthanum(III) oxide", ox_ro: "Oxid de lantan(III)", prod: "La(OH)3", prod_ph: "s", prod_en: "lanthanum(III) hydroxide", prod_ro: "hidroxid de lantan(III)", reversible: false, cond_en: "Room temperature, exothermic", cond_ro: "Temperatura camerei, exotermă", obs_en: "Slakes much like quicklime, swelling into white alkaline La(OH)3.", obs_ro: "Se stinge asemănător varului nestins, formând La(OH)3 alb alcalin." },

        // Acidic oxides (anhydrides) + H2O -> Oxoacids
        OxideHydrationRow { oxide: "N2O3", ox_ph: "l", ox_en: "Dinitrogen trioxide", ox_ro: "Trioxid de diazot", prod: "HNO2", prod_ph: "aq", prod_en: "nitrous acid", prod_ro: "acid azotos", reversible: true, cond_en: "0-5 C, ice-cold water", cond_ro: "0-5 C, apă rece cu gheață", obs_en: "Blue liquid N2O3 dissolves in cold water giving pale-blue HNO2(aq).", obs_ro: "Lichidul albastru N2O3 se dizolvă în apă rece dând HNO2(aq) albastru pal." },
        OxideHydrationRow { oxide: "N2O5", ox_ph: "s", ox_en: "Dinitrogen pentoxide", ox_ro: "Pentoxid de diazot", prod: "HNO3", prod_ph: "aq", prod_en: "nitric acid", prod_ro: "acid azotic", reversible: false, cond_en: "Room temperature, exothermic", cond_ro: "Temperatura camerei, exotermă", obs_en: "Colorless N2O5 crystals dissolve exothermically yielding strong HNO3(aq).", obs_ro: "Cristalele incolore de N2O5 se dizolvă exoterm producând HNO3(aq) tare." },
        OxideHydrationRow { oxide: "P4O6", ox_ph: "s", ox_en: "Phosphorus(III) oxide", ox_ro: "Trioxid de fosfor (P4O6)", prod: "H3PO3", prod_ph: "aq", prod_en: "phosphorous acid", prod_ro: "acid fosforos", reversible: false, cond_en: "Cold water, stirring", cond_ro: "Apă rece, agitare", obs_en: "Slowly hydrates in cold water forming diprotic phosphorous acid.", obs_ro: "Se hidratează lent în apă rece formând acid fosforos diprotic." },
        OxideHydrationRow { oxide: "P4O10", ox_ph: "s", ox_en: "Phosphorus pentoxide", ox_ro: "Pentaoxid de fosfor", prod: "HPO3", prod_ph: "s", prod_en: "metaphosphoric acid", prod_ro: "acid metafosforic", reversible: false, cond_en: "Cold water, stoichiometric 1:2", cond_ro: "Apă rece, raport stoechiometric 1:2", obs_en: "Limited hydration of P4O10 produces glassy polymeric metaphosphoric acid.", obs_ro: "Hidratarea limitată a P4O10 produce acid metafosforic sticlos polimeric." },
        OxideHydrationRow { oxide: "Cl2O", ox_ph: "g", ox_en: "Dichlorine monoxide", ox_ro: "Monoxid de diclor", prod: "HClO", prod_ph: "aq", prod_en: "hypochlorous acid", prod_ro: "acid hipocloros", reversible: true, cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "Brownish-yellow Cl2O gas dissolves readily giving pale-yellow HClO(aq).", obs_ro: "Gazul galben-brun Cl2O se dizolvă ușor dând HClO(aq) galben pal." },
        OxideHydrationRow { oxide: "Cl2O7", ox_ph: "l", ox_en: "Dichlorine heptoxide", ox_ro: "Heptoxid de diclor", prod: "HClO4", prod_ph: "aq", prod_en: "perchloric acid", prod_ro: "acid percloric", reversible: false, cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "Oily colorless Cl2O7 hydrates cleanly into strong perchloric acid.", obs_ro: "Lichidul uleios incolor Cl2O7 se hidratează curat în acid percloric tare." },
        OxideHydrationRow { oxide: "Br2O", ox_ph: "s", ox_en: "Dibromine monoxide", ox_ro: "Monoxid de dibrom", prod: "HBrO", prod_ph: "aq", prod_en: "hypobromous acid", prod_ro: "acid hipobromos", reversible: true, cond_en: "0-10 C, cold water", cond_ro: "0-10 C, apă rece", obs_en: "Dark-brown Br2O dissolves in cold water giving yellow HBrO(aq).", obs_ro: "Br2O brun închis se dizolvă în apă rece formând HBrO(aq) galben." },
        OxideHydrationRow { oxide: "I2O5", ox_ph: "s", ox_en: "Diiodine pentoxide", ox_ro: "Pentoxid de diiod", prod: "HIO3", prod_ph: "aq", prod_en: "iodic acid", prod_ro: "acid iodic", reversible: true, cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "White crystalline I2O5 dissolves cleanly forming acidic HIO3(aq).", obs_ro: "I2O5 alb cristalin se dizolvă curat formând soluție acidă de HIO3(aq)." },
        OxideHydrationRow { oxide: "SeO2", ox_ph: "s", ox_en: "Selenium dioxide", ox_ro: "Dioxid de seleniu", prod: "H2SeO3", prod_ph: "aq", prod_en: "selenous acid", prod_ro: "acid selenios", reversible: true, cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "White SeO2 needles dissolve readily yielding clear colorless H2SeO3(aq).", obs_ro: "Acele albe de SeO2 se dizolvă ușor producând H2SeO3(aq) limpede incolor." },
        OxideHydrationRow { oxide: "SeO3", ox_ph: "s", ox_en: "Selenium trioxide", ox_ro: "Trioxid de seleniu", prod: "H2SeO4", prod_ph: "aq", prod_en: "selenic acid", prod_ro: "acid selenic", reversible: false, cond_en: "Room temperature, vigorous", cond_ro: "Temperatura camerei, viguroasă", obs_en: "Hygroscopic white SeO3 hydrates vigorously to strong selenic acid.", obs_ro: "SeO3 alb higroscopic se hidratează viguros în acid selenic tare." },
        OxideHydrationRow { oxide: "TeO3", ox_ph: "s", ox_en: "Tellurium trioxide", ox_ro: "Trioxid de telur", prod: "H6TeO6", prod_ph: "aq", prod_en: "orthotelluric acid", prod_ro: "acid ortoteluric", reversible: false, cond_en: "Hot water, prolonged reflux", cond_ro: "Apă fierbinte, reflux prelungit", obs_en: "Yellow-orange TeO3 hydrates slowly in hot water to octahedral H6TeO6.", obs_ro: "TeO3 galben-portocaliu se hidratează lent în apă fierbinte la H6TeO6." },
        OxideHydrationRow { oxide: "B2O3", ox_ph: "s", ox_en: "Boron trioxide", ox_ro: "Trioxid de bor", prod: "H3BO3", prod_ph: "aq", prod_en: "orthoboric acid", prod_ro: "acid ortoboric", reversible: true, cond_en: "Warm water, exothermic", cond_ro: "Apă caldă, exotermă", obs_en: "Glassy B2O3 hydrates exothermically producing weakly acidic H3BO3(aq).", obs_ro: "B2O3 sticlos se hidratează exoterm producând H3BO3(aq) slab acid." },
        OxideHydrationRow { oxide: "B2O3", ox_ph: "s", ox_en: "Boron trioxide", ox_ro: "Trioxid de bor", prod: "HBO2", prod_ph: "s", prod_en: "metaboric acid", prod_ro: "acid metaboric", reversible: true, cond_en: "100-130 C, controlled steam", cond_ro: "100-130 C, vapori de apă controlați", obs_en: "Partial hydration of glassy B2O3 yields white crystalline HBO2.", obs_ro: "Hidratarea parțială a B2O3 sticlos produce HBO2 alb cristalin." },
        OxideHydrationRow { oxide: "As2O3", ox_ph: "s", ox_en: "Arsenic(III) oxide", ox_ro: "Trioxid de arsen", prod: "H3AsO3", prod_ph: "aq", prod_en: "arsenous acid", prod_ro: "acid arsenios", reversible: true, cond_en: "Warm water, slow dissolution", cond_ro: "Apă caldă, dizolvare lentă", obs_en: "White As2O3 dissolves sparingly yielding weakly acidic H3AsO3(aq).", obs_ro: "As2O3 alb se dizolvă greu producând H3AsO3(aq) slab acid." },
        OxideHydrationRow { oxide: "As2O5", ox_ph: "s", ox_en: "Arsenic(V) oxide", ox_ro: "Pentaoxid de arsen", prod: "H3AsO4", prod_ph: "aq", prod_en: "arsenic acid", prod_ro: "acid arsenic", reversible: true, cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "Deliquescent white As2O5 dissolves readily forming acidic H3AsO4(aq).", obs_ro: "As2O5 alb delicvescent se dizolvă ușor formând H3AsO4(aq) acid." },
        OxideHydrationRow { oxide: "CrO3", ox_ph: "s", ox_en: "Chromium(VI) oxide", ox_ro: "Trioxid de crom", prod: "H2CrO4", prod_ph: "aq", prod_en: "chromic acid", prod_ro: "acid cromic", reversible: true, cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "Dark crimson CrO3 needles dissolve rapidly into orange-red chromic acid.", obs_ro: "Acele roșu-carmin de CrO3 se dizolvă rapid în acid cromic roșu-portocaliu." },
        OxideHydrationRow { oxide: "CrO3", ox_ph: "s", ox_en: "Chromium(VI) oxide", ox_ro: "Trioxid de crom", prod: "H2Cr2O7", prod_ph: "aq", prod_en: "dichromic acid", prod_ro: "acid dicromic", reversible: true, cond_en: "Concentrated aqueous solution", cond_ro: "Soluție apoasă concentrată", obs_en: "High CrO3 concentration favors deep orange-red dichromic acid.", obs_ro: "Concentrația mare de CrO3 favorizează acidul dicromic roșu-portocaliu intens." },
        OxideHydrationRow { oxide: "Mn2O7", ox_ph: "l", ox_en: "Manganese(VII) oxide", ox_ro: "Heptoxid de dimangan", prod: "HMnO4", prod_ph: "aq", prod_en: "permanganic acid", prod_ro: "acid permanganic", reversible: false, cond_en: "0 C, cold water (caution: explosive)", cond_ro: "0 C, apă rece (atenție: exploziv)", obs_en: "Dark green-red oil dissolves into deep purple strongly oxidizing HMnO4(aq).", obs_ro: "Uleiul roșu-verde închis se dizolvă în HMnO4(aq) violet intens puternic oxidant." },
        OxideHydrationRow { oxide: "Re2O7", ox_ph: "s", ox_en: "Rhenium(VII) oxide", ox_ro: "Heptoxid de reniu", prod: "HReO4", prod_ph: "aq", prod_en: "perrhenic acid", prod_ro: "acid perrenic", reversible: false, cond_en: "Room temperature, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "Yellow volatile Re2O7 dissolves cleanly yielding colorless strong HReO4(aq).", obs_ro: "Re2O7 galben volatil se dizolvă curat producând HReO4(aq) incolor tare." },
    ];

    for r in ROWS {
        em.push(
            &format!("hyd_ox_{}_{}", slugify(r.oxide), slugify(r.prod)),
            format!("{} + Water ({})", r.ox_en, r.prod_en),
            format!("{} + Apă ({})", r.ox_ro, r.prod_ro),
            Synthesis,
            vec![s(r.oxide, r.ox_ph), s("H2O", "l")],
            vec![s(r.prod, r.prod_ph)],
            r.reversible,
            r.cond_en.to_owned(),
            r.cond_ro.to_owned(),
            r.obs_en.to_owned(),
            r.obs_ro.to_owned(),
        );
    }
}

struct BasicOxide {
    formula: &'static str,
    cation: &'static str,
    charge: u8,
    en: &'static str,
    ro: &'static str,
    metal_en: &'static str,
    metal_ro: &'static str,
}

const BASIC_OXIDES: &[BasicOxide] = &[
    BasicOxide { formula: "Li2O", cation: "Li", charge: 1, en: "Lithium oxide", ro: "Oxid de litiu", metal_en: "lithium", metal_ro: "litiu" },
    BasicOxide { formula: "Na2O", cation: "Na", charge: 1, en: "Sodium oxide", ro: "Oxid de sodiu", metal_en: "sodium", metal_ro: "sodiu" },
    BasicOxide { formula: "K2O", cation: "K", charge: 1, en: "Potassium oxide", ro: "Oxid de potasiu", metal_en: "potassium", metal_ro: "potasiu" },
    BasicOxide { formula: "Rb2O", cation: "Rb", charge: 1, en: "Rubidium oxide", ro: "Oxid de rubidiu", metal_en: "rubidium", metal_ro: "rubidiu" },
    BasicOxide { formula: "Cs2O", cation: "Cs", charge: 1, en: "Cesium oxide", ro: "Oxid de cesiu", metal_en: "cesium", metal_ro: "cesiu" },
    BasicOxide { formula: "BeO", cation: "Be", charge: 2, en: "Beryllium oxide", ro: "Oxid de beriliu", metal_en: "beryllium", metal_ro: "beriliu" },
    BasicOxide { formula: "MgO", cation: "Mg", charge: 2, en: "Magnesium oxide", ro: "Oxid de magneziu", metal_en: "magnesium", metal_ro: "magneziu" },
    BasicOxide { formula: "CaO", cation: "Ca", charge: 2, en: "Calcium oxide", ro: "Oxid de calciu", metal_en: "calcium", metal_ro: "calciu" },
    BasicOxide { formula: "SrO", cation: "Sr", charge: 2, en: "Strontium oxide", ro: "Oxid de stronțiu", metal_en: "strontium", metal_ro: "stronțiu" },
    BasicOxide { formula: "BaO", cation: "Ba", charge: 2, en: "Barium oxide", ro: "Oxid de bariu", metal_en: "barium", metal_ro: "bariu" },
    BasicOxide { formula: "ZnO", cation: "Zn", charge: 2, en: "Zinc oxide", ro: "Oxid de zinc", metal_en: "zinc", metal_ro: "zinc" },
    BasicOxide { formula: "CdO", cation: "Cd", charge: 2, en: "Cadmium oxide", ro: "Oxid de cadmiu", metal_en: "cadmium", metal_ro: "cadmiu" },
    BasicOxide { formula: "MnO", cation: "Mn", charge: 2, en: "Manganese(II) oxide", ro: "Oxid de mangan(II)", metal_en: "manganese(II)", metal_ro: "mangan(II)" },
    BasicOxide { formula: "FeO", cation: "Fe", charge: 2, en: "Iron(II) oxide", ro: "Oxid de fier(II)", metal_en: "iron(II)", metal_ro: "fier(II)" },
    BasicOxide { formula: "CoO", cation: "Co", charge: 2, en: "Cobalt(II) oxide", ro: "Oxid de cobalt(II)", metal_en: "cobalt(II)", metal_ro: "cobalt(II)" },
    BasicOxide { formula: "NiO", cation: "Ni", charge: 2, en: "Nickel(II) oxide", ro: "Oxid de nichel(II)", metal_en: "nickel(II)", metal_ro: "nichel(II)" },
    BasicOxide { formula: "CuO", cation: "Cu", charge: 2, en: "Copper(II) oxide", ro: "Oxid de cupru(II)", metal_en: "copper(II)", metal_ro: "cupru(II)" },
    BasicOxide { formula: "PbO", cation: "Pb", charge: 2, en: "Lead(II) oxide", ro: "Oxid de plumb(II)", metal_en: "lead(II)", metal_ro: "plumb(II)" },
    BasicOxide { formula: "Al2O3", cation: "Al", charge: 3, en: "Aluminum oxide", ro: "Oxid de aluminiu", metal_en: "aluminum", metal_ro: "aluminiu" },
    BasicOxide { formula: "Cr2O3", cation: "Cr", charge: 3, en: "Chromium(III) oxide", ro: "Oxid de crom(III)", metal_en: "chromium(III)", metal_ro: "crom(III)" },
    BasicOxide { formula: "Fe2O3", cation: "Fe", charge: 3, en: "Iron(III) oxide", ro: "Oxid de fier(III)", metal_en: "iron(III)", metal_ro: "fier(III)" },
    BasicOxide { formula: "Bi2O3", cation: "Bi", charge: 3, en: "Bismuth(III) oxide", ro: "Oxid de bismut(III)", metal_en: "bismuth(III)", metal_ro: "bismut(III)" },
    BasicOxide { formula: "La2O3", cation: "La", charge: 3, en: "Lanthanum(III) oxide", ro: "Oxid de lantan(III)", metal_en: "lanthanum(III)", metal_ro: "lantan(III)" },
    BasicOxide { formula: "Y2O3", cation: "Y", charge: 3, en: "Yttrium(III) oxide", ro: "Oxid de ytriu(III)", metal_en: "yttrium(III)", metal_ro: "ytriu(III)" },
];

fn find_basic(formula: &str) -> &'static BasicOxide {
    BASIC_OXIDES
        .iter()
        .find(|b| b.formula == formula)
        .unwrap_or_else(|| panic!("missing basic oxide {formula}"))
}

fn emit_ternary_oxide_syntheses(em: &mut Emitter) {
    struct AcidOxideFamily {
        slug: &'static str,
        acid_ox: &'static str,
        acid_ph: &'static str,
        acid_en: &'static str,
        acid_ro: &'static str,
        anion: &'static str,
        anion_charge: u8,
        salt_en: &'static str,
        salt_ro: &'static str,
        reversible: bool,
        cond_en: &'static str,
        cond_ro: &'static str,
        obs_en_tail: &'static str,
        obs_ro_tail: &'static str,
        bases: &'static [&'static str],
    }

    const FAMILIES: &[AcidOxideFamily] = &[
        AcidOxideFamily {
            slug: "co2",
            acid_ox: "CO2",
            acid_ph: "g",
            acid_en: "Carbon dioxide",
            acid_ro: "Dioxid de carbon",
            anion: "CO3",
            anion_charge: 2,
            salt_en: "carbonate",
            salt_ro: "carbonat",
            reversible: true,
            cond_en: "200-600 C, CO2 atmosphere",
            cond_ro: "200-600 C, atmosferă de CO2",
            obs_en_tail: "absorbs CO2 exothermically forming crystalline carbonate",
            obs_ro_tail: "absoarbe CO2 exoterm formând carbonat cristalin",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "MgO", "SrO", "BaO", "ZnO", "CdO", "MnO", "FeO", "CoO", "NiO", "PbO"],
        },
        AcidOxideFamily {
            slug: "so2",
            acid_ox: "SO2",
            acid_ph: "g",
            acid_en: "Sulfur dioxide",
            acid_ro: "Dioxid de sulf",
            anion: "SO3",
            anion_charge: 2,
            salt_en: "sulfite",
            salt_ro: "sulfit",
            reversible: true,
            cond_en: "250-500 C, dry SO2 stream",
            cond_ro: "250-500 C, flux de SO2 uscat",
            obs_en_tail: "scrubs acidic SO2 gas forming solid sulfite",
            obs_ro_tail: "captează gazul acid SO2 formând sulfit solid",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "MnO", "PbO"],
        },
        AcidOxideFamily {
            slug: "so3",
            acid_ox: "SO3",
            acid_ph: "g",
            acid_en: "Sulfur trioxide",
            acid_ro: "Trioxid de sulf",
            anion: "SO4",
            anion_charge: 2,
            salt_en: "sulfate",
            salt_ro: "sulfat",
            reversible: false,
            cond_en: "300-600 C, SO3 vapor",
            cond_ro: "300-600 C, vapori de SO3",
            obs_en_tail: "combines exothermically with SO3 yielding anhydrous sulfate",
            obs_ro_tail: "se combină exoterm cu SO3 producând sulfat anhidru",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "BeO", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "MnO", "FeO", "CoO", "NiO", "CuO", "PbO", "Al2O3", "Cr2O3", "Fe2O3", "Bi2O3", "La2O3"],
        },
        AcidOxideFamily {
            slug: "sio2_meta",
            acid_ox: "SiO2",
            acid_ph: "s",
            acid_en: "Silicon dioxide",
            acid_ro: "Dioxid de siliciu",
            anion: "SiO3",
            anion_charge: 2,
            salt_en: "metasilicate",
            salt_ro: "metasilicat",
            reversible: false,
            cond_en: "900-1350 C, solid-state fusion / slag",
            cond_ro: "900-1350 C, topire în fază solidă / zgură",
            obs_en_tail: "fuses with silica forming refractory silicate slag or glass",
            obs_ro_tail: "se topește cu silicea formând zgură sau sticlă silicatică refractară",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "MnO", "FeO", "PbO"],
        },
        AcidOxideFamily {
            slug: "sio2_ortho",
            acid_ox: "SiO2",
            acid_ph: "s",
            acid_en: "Silicon dioxide",
            acid_ro: "Dioxid de siliciu",
            anion: "SiO4",
            anion_charge: 4,
            salt_en: "orthosilicate",
            salt_ro: "ortosilicat",
            reversible: false,
            cond_en: "1100-1500 C, ceramic sintering",
            cond_ro: "1100-1500 C, sinterizare ceramică",
            obs_en_tail: "sinters in 2:1 basic ratio yielding dense orthosilicate mineral",
            obs_ro_tail: "sinterizează în raport bazic 2:1 producând mineral ortosilicatic dens",
            bases: &["Li2O", "Na2O", "BeO", "MgO", "CaO", "SrO", "BaO", "ZnO", "MnO", "FeO", "CoO", "NiO", "PbO"],
        },
        AcidOxideFamily {
            slug: "p4o10_ortho",
            acid_ox: "P4O10",
            acid_ph: "s",
            acid_en: "Phosphorus pentoxide",
            acid_ro: "Pentaoxid de fosfor",
            anion: "PO4",
            anion_charge: 3,
            salt_en: "orthophosphate",
            salt_ro: "ortofosfat",
            reversible: false,
            cond_en: "600-1000 C, solid-state synthesis",
            cond_ro: "600-1000 C, sinteză în fază solidă",
            obs_en_tail: "reacts exothermically with P4O10 forming thermally stable orthophosphate",
            obs_ro_tail: "reacționează exoterm cu P4O10 formând ortofosfat stabil termic",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "BeO", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "MnO", "FeO", "CoO", "NiO", "CuO", "PbO", "Al2O3", "Cr2O3", "Fe2O3", "Bi2O3", "La2O3", "Y2O3"],
        },
        AcidOxideFamily {
            slug: "p4o10_meta",
            acid_ox: "P4O10",
            acid_ph: "s",
            acid_en: "Phosphorus pentoxide",
            acid_ro: "Pentaoxid de fosfor",
            anion: "PO3",
            anion_charge: 1,
            salt_en: "metaphosphate",
            salt_ro: "metafosfat",
            reversible: false,
            cond_en: "500-850 C, stoichiometric melt",
            cond_ro: "500-850 C, topitură stoechiometrică",
            obs_en_tail: "fuses with P4O10 forming glassy optical metaphosphate",
            obs_ro_tail: "se topește cu P4O10 formând metafosfat sticlos optic",
            bases: &["Li2O", "Na2O", "K2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "PbO"],
        },
        AcidOxideFamily {
            slug: "b2o3_meta",
            acid_ox: "B2O3",
            acid_ph: "s",
            acid_en: "Boron trioxide",
            acid_ro: "Trioxid de bor",
            anion: "BO2",
            anion_charge: 1,
            salt_en: "metaborate",
            salt_ro: "metaborat",
            reversible: false,
            cond_en: "750-1050 C, borate flux melt",
            cond_ro: "750-1050 C, topitură fondantă de borat",
            obs_en_tail: "dissolves in molten B2O3 forming crystalline metaborate",
            obs_ro_tail: "se dizolvă în B2O3 topit formând metaborat cristalin",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "MnO", "PbO"],
        },
        AcidOxideFamily {
            slug: "b2o3_ortho",
            acid_ox: "B2O3",
            acid_ph: "s",
            acid_en: "Boron trioxide",
            acid_ro: "Trioxid de bor",
            anion: "BO3",
            anion_charge: 3,
            salt_en: "orthoborate",
            salt_ro: "ortoborat",
            reversible: false,
            cond_en: "850-1200 C, solid-state sintering",
            cond_ro: "850-1200 C, sinterizare în fază solidă",
            obs_en_tail: "sinters with B2O3 yielding luminescent/ceramic orthoborate",
            obs_ro_tail: "sinterizează cu B2O3 producând ortoborat ceramic/luminescent",
            bases: &["Li2O", "Na2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "Al2O3", "Fe2O3", "La2O3", "Y2O3"],
        },
        AcidOxideFamily {
            slug: "b2o3_tetra",
            acid_ox: "B2O3",
            acid_ph: "s",
            acid_en: "Boron trioxide",
            acid_ro: "Trioxid de bor",
            anion: "B4O7",
            anion_charge: 2,
            salt_en: "tetraborate",
            salt_ro: "tetraborat",
            reversible: false,
            cond_en: "800-1000 C, excess B2O3 melt",
            cond_ro: "800-1000 C, topitură cu exces de B2O3",
            obs_en_tail: "fuses with excess B2O3 giving vitreous tetraborate flux",
            obs_ro_tail: "se topește cu exces de B2O3 dând fondant sticlos de tetraborat",
            bases: &["Li2O", "Na2O", "K2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "PbO"],
        },
        AcidOxideFamily {
            slug: "cro3",
            acid_ox: "CrO3",
            acid_ph: "s",
            acid_en: "Chromium(VI) oxide",
            acid_ro: "Trioxid de crom",
            anion: "CrO4",
            anion_charge: 2,
            salt_en: "chromate",
            salt_ro: "cromat",
            reversible: false,
            cond_en: "200-400 C, solid-state oxidation-free synthesis",
            cond_ro: "200-400 C, sinteză în fază solidă",
            obs_en_tail: "combines with red CrO3 yielding bright-yellow chromate salt",
            obs_ro_tail: "se combină cu CrO3 roșu producând cromat galben strălucitor",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "CuO", "PbO"],
        },
        AcidOxideFamily {
            slug: "tio2",
            acid_ox: "TiO2",
            acid_ph: "s",
            acid_en: "Titanium(IV) oxide",
            acid_ro: "Dioxid de titan",
            anion: "TiO3",
            anion_charge: 2,
            salt_en: "titanate",
            salt_ro: "titanat",
            reversible: false,
            cond_en: "1000-1350 C, ceramic calcination",
            cond_ro: "1000-1350 C, calcinare ceramică",
            obs_en_tail: "sinters with rutile TiO2 forming perovskite/ilmenite titanate",
            obs_ro_tail: "sinterizează cu rutil TiO2 formând titanat de tip perovskit/ilmenit",
            bases: &["Li2O", "Na2O", "K2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "MnO", "FeO", "CoO", "NiO", "PbO"],
        },
        AcidOxideFamily {
            slug: "v2o5_meta",
            acid_ox: "V2O5",
            acid_ph: "s",
            acid_en: "Vanadium(V) oxide",
            acid_ro: "Pentoxid de vanadiu",
            anion: "VO3",
            anion_charge: 1,
            salt_en: "metavanadate",
            salt_ro: "metavanadat",
            reversible: false,
            cond_en: "600-850 C, solid-state fusion",
            cond_ro: "600-850 C, topire în fază solidă",
            obs_en_tail: "fuses with orange V2O5 forming yellow-white metavanadate",
            obs_ro_tail: "se topește cu V2O5 portocaliu formând metavanadat alb-gălbui",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "PbO"],
        },
        AcidOxideFamily {
            slug: "v2o5_ortho",
            acid_ox: "V2O5",
            acid_ph: "s",
            acid_en: "Vanadium(V) oxide",
            acid_ro: "Pentoxid de vanadiu",
            anion: "VO4",
            anion_charge: 3,
            salt_en: "orthovanadate",
            salt_ro: "ortovanadat",
            reversible: false,
            cond_en: "750-1150 C, ceramic sintering",
            cond_ro: "750-1150 C, sinterizare ceramică",
            obs_en_tail: "sinters with V2O5 yielding optical/pigment orthovanadate",
            obs_ro_tail: "sinterizează cu V2O5 producând ortovanadat optic/pigment",
            bases: &["Li2O", "Na2O", "K2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "Al2O3", "Fe2O3", "Bi2O3", "La2O3", "Y2O3"],
        },
        AcidOxideFamily {
            slug: "moo3",
            acid_ox: "MoO3",
            acid_ph: "s",
            acid_en: "Molybdenum(VI) oxide",
            acid_ro: "Trioxid de molibden",
            anion: "MoO4",
            anion_charge: 2,
            salt_en: "molybdate",
            salt_ro: "molibdat",
            reversible: false,
            cond_en: "650-950 C, solid-state calcination",
            cond_ro: "650-950 C, calcinare în fază solidă",
            obs_en_tail: "reacts with MoO3 yielding scheelite-type crystalline molybdate",
            obs_ro_tail: "reacționează cu MoO3 producând molibdat cristalin tip scheelit",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "MnO", "FeO", "CoO", "NiO", "CuO", "PbO"],
        },
        AcidOxideFamily {
            slug: "wo3",
            acid_ox: "WO3",
            acid_ph: "s",
            acid_en: "Tungsten(VI) oxide",
            acid_ro: "Trioxid de wolfram",
            anion: "WO4",
            anion_charge: 2,
            salt_en: "tungstate",
            salt_ro: "wolframat",
            reversible: false,
            cond_en: "800-1150 C, ceramic sintering",
            cond_ro: "800-1150 C, sinterizare ceramică",
            obs_en_tail: "sinters with yellow WO3 forming dense luminescent tungstate",
            obs_ro_tail: "sinterizează cu WO3 galben formând wolframat dens luminescent",
            bases: &["Li2O", "Na2O", "K2O", "Rb2O", "Cs2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "CdO", "MnO", "FeO", "CoO", "NiO", "CuO", "PbO"],
        },
        AcidOxideFamily {
            slug: "zro2",
            acid_ox: "ZrO2",
            acid_ph: "s",
            acid_en: "Zirconium(IV) oxide",
            acid_ro: "Dioxid de zirconiu",
            anion: "ZrO3",
            anion_charge: 2,
            salt_en: "zirconate",
            salt_ro: "zirconat",
            reversible: false,
            cond_en: "1200-1500 C, refractory sintering",
            cond_ro: "1200-1500 C, sinterizare refractară",
            obs_en_tail: "combines with zirconia forming high-melting perovskite zirconate",
            obs_ro_tail: "se combină cu zirconia formând zirconat perovskitic refractar",
            bases: &["Li2O", "Na2O", "CaO", "SrO", "BaO", "PbO"],
        },
        AcidOxideFamily {
            slug: "sno2",
            acid_ox: "SnO2",
            acid_ph: "s",
            acid_en: "Tin(IV) oxide",
            acid_ro: "Dioxid de staniu",
            anion: "SnO3",
            anion_charge: 2,
            salt_en: "stannate",
            salt_ro: "stanat",
            reversible: false,
            cond_en: "1000-1300 C, solid-state calcination",
            cond_ro: "1000-1300 C, calcinare în fază solidă",
            obs_en_tail: "reacts with cassiterite SnO2 forming dielectric stannate",
            obs_ro_tail: "reacționează cu casiteritul SnO2 formând stanat dielectric",
            bases: &["Li2O", "Na2O", "K2O", "CaO", "SrO", "BaO", "CdO"],
        },
        AcidOxideFamily {
            slug: "geo2",
            acid_ox: "GeO2",
            acid_ph: "s",
            acid_en: "Germanium(IV) oxide",
            acid_ro: "Dioxid de germaniu",
            anion: "GeO3",
            anion_charge: 2,
            salt_en: "germanate",
            salt_ro: "germanat",
            reversible: false,
            cond_en: "900-1200 C, solid-state sintering",
            cond_ro: "900-1200 C, sinterizare în fază solidă",
            obs_en_tail: "sinters with GeO2 forming crystalline optical germanate",
            obs_ro_tail: "sinterizează cu GeO2 formând germanat optic cristalin",
            bases: &["Li2O", "Na2O", "K2O", "MgO", "CaO", "SrO", "BaO", "PbO"],
        },
        AcidOxideFamily {
            slug: "nb2o5",
            acid_ox: "Nb2O5",
            acid_ph: "s",
            acid_en: "Niobium(V) oxide",
            acid_ro: "Pentoxid de niobiu",
            anion: "NbO3",
            anion_charge: 1,
            salt_en: "niobate",
            salt_ro: "niobat",
            reversible: false,
            cond_en: "1000-1250 C, electro-ceramic sintering",
            cond_ro: "1000-1250 C, sinterizare electroceramică",
            obs_en_tail: "reacts with Nb2O5 yielding ferroelectric/electro-optic niobate",
            obs_ro_tail: "reacționează cu Nb2O5 producând niobat feroelectric/electro-optic",
            bases: &["Li2O", "Na2O", "K2O", "CaO", "SrO", "BaO", "PbO"],
        },
        AcidOxideFamily {
            slug: "ta2o5",
            acid_ox: "Ta2O5",
            acid_ph: "s",
            acid_en: "Tantalum(V) oxide",
            acid_ro: "Pentoxid de tantal",
            anion: "TaO3",
            anion_charge: 1,
            salt_en: "tantalate",
            salt_ro: "tantalat",
            reversible: false,
            cond_en: "1100-1350 C, ceramic sintering",
            cond_ro: "1100-1350 C, sinterizare ceramică",
            obs_en_tail: "sinters with Ta2O5 yielding piezoelectric tantalate",
            obs_ro_tail: "sinterizează cu Ta2O5 producând tantalat piezoelectric",
            bases: &["Li2O", "Na2O", "K2O", "SrO", "BaO"],
        },
        AcidOxideFamily {
            slug: "seo2",
            acid_ox: "SeO2",
            acid_ph: "s",
            acid_en: "Selenium dioxide",
            acid_ro: "Dioxid de seleniu",
            anion: "SeO3",
            anion_charge: 2,
            salt_en: "selenite",
            salt_ro: "selenit",
            reversible: false,
            cond_en: "250-450 C, sealed vessel",
            cond_ro: "250-450 C, vas etanș",
            obs_en_tail: "combines with SeO2 forming crystalline metal selenite",
            obs_ro_tail: "se combină cu SeO2 formând selenit metalic cristalin",
            bases: &["Li2O", "Na2O", "K2O", "MgO", "CaO", "SrO", "BaO", "ZnO", "PbO"],
        },
        AcidOxideFamily {
            slug: "teo2",
            acid_ox: "TeO2",
            acid_ph: "s",
            acid_en: "Tellurium dioxide",
            acid_ro: "Dioxid de telur",
            anion: "TeO3",
            anion_charge: 2,
            salt_en: "tellurite",
            salt_ro: "telurit",
            reversible: false,
            cond_en: "550-800 C, inert crucible",
            cond_ro: "550-800 C, creuzet în atmosferă inertă",
            obs_en_tail: "fuses with TeO2 producing high-index tellurite glass/salt",
            obs_ro_tail: "se topește cu TeO2 producând sticlă/sare de telurit",
            bases: &["Li2O", "Na2O", "K2O", "CaO", "BaO", "ZnO", "PbO"],
        },
    ];

    for fam in FAMILIES {
        for &base_f in fam.bases {
            let b = find_basic(base_f);
            let prod = ionic_formula(b.cation, b.charge, fam.anion, fam.anion_charge);
            em.push(
                &format!("ox_{}_{}", fam.slug, slugify(b.formula)),
                format!("{} + {} ({} {})", b.en, fam.acid_en, b.metal_en, fam.salt_en),
                format!("{} + {} ({} de {})", b.ro, fam.acid_ro, fam.salt_ro, b.metal_ro),
                Synthesis,
                vec![s(b.formula, "s"), s(fam.acid_ox, fam.acid_ph)],
                vec![s(&prod, "s")],
                fam.reversible,
                fam.cond_en.to_owned(),
                fam.cond_ro.to_owned(),
                format!("{} {} ({}).", b.en, fam.obs_en_tail, prod),
                format!("{} {} ({}).", b.ro, fam.obs_ro_tail, prod),
            );
        }
    }

    // Aluminates, Ferrites, Chromites, Spinels, Cement & Notable Ceramic Phases
    struct CeramicPair {
        r1: &'static str,
        r2: &'static str,
        prod: &'static str,
        name_en: &'static str,
        name_ro: &'static str,
        cond_en: &'static str,
        cond_ro: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const CERAMICS: &[CeramicPair] = &[
        // Aluminates & Spinels
        CeramicPair { r1: "Li2O", r2: "Al2O3", prod: "LiAlO2", name_en: "Lithium oxide + Alumina (lithium aluminate)", name_ro: "Oxid de litiu + Alumină (aluminat de litiu)", cond_en: "900-1100 C, solid-state sintering", cond_ro: "900-1100 C, sinterizare în fază solidă", obs_en: "Forms white ceramic LiAlO2 used in fuel cells and tritium breeders.", obs_ro: "Formează ceramică albă de LiAlO2 folosită în pile de combustie." },
        CeramicPair { r1: "Na2O", r2: "Al2O3", prod: "NaAlO2", name_en: "Sodium oxide + Alumina (sodium aluminate)", name_ro: "Oxid de sodiu + Alumină (aluminat de sodiu)", cond_en: "900-1100 C, dry fusion", cond_ro: "900-1100 C, topire uscată", obs_en: "Basic fusion produces white water-soluble sodium aluminate.", obs_ro: "Topirea bazică produce aluminat de sodiu alb solubil în apă." },
        CeramicPair { r1: "K2O", r2: "Al2O3", prod: "KAlO2", name_en: "Potassium oxide + Alumina (potassium aluminate)", name_ro: "Oxid de potasiu + Alumină (aluminat de potasiu)", cond_en: "950-1150 C, dry fusion", cond_ro: "950-1150 C, topire uscată", obs_en: "Yields white hygroscopic solid potassium aluminate.", obs_ro: "Produce aluminat de potasiu solid alb higroscopic." },
        CeramicPair { r1: "BeO", r2: "Al2O3", prod: "BeAl2O4", name_en: "Beryllium oxide + Alumina (chrysoberyl)", name_ro: "Oxid de beriliu + Alumină (crisoberil)", cond_en: "1400-1600 C, ceramic sintering", cond_ro: "1400-1600 C, sinterizare ceramică", obs_en: "Forms ultra-hard laser-host chrysoberyl (BeAl2O4) crystal.", obs_ro: "Formează cristal ultradur de crisoberil (BeAl2O4) gazdă laser." },
        CeramicPair { r1: "MgO", r2: "Al2O3", prod: "MgAl2O4", name_en: "Magnesium oxide + Alumina (magnesium spinel)", name_ro: "Oxid de magneziu + Alumină (spinel de magneziu)", cond_en: "1300-1600 C, refractory kiln", cond_ro: "1300-1600 C, cuptor refractar", obs_en: "Sinters into hard transparent refractory spinel MgAl2O4.", obs_ro: "Sinterizează în spinel refractar transparent și dur MgAl2O4." },
        CeramicPair { r1: "CaO", r2: "Al2O3", prod: "CaAl2O4", name_en: "Calcium oxide + Alumina (calcium aluminate cement)", name_ro: "Oxid de calciu + Alumină (ciment aluminos)", cond_en: "1300-1500 C, clinker kiln", cond_ro: "1300-1500 C, cuptor de clincher", obs_en: "Key hydraulic phase of rapid-hardening refractory aluminous cement.", obs_ro: "Fază hidraulică principală a cimentului aluminos refractar." },
        CeramicPair { r1: "SrO", r2: "Al2O3", prod: "SrAl2O4", name_en: "Strontium oxide + Alumina (strontium aluminate)", name_ro: "Oxid de stronțiu + Alumină (aluminat de stronțiu)", cond_en: "1200-1400 C, sintering", cond_ro: "1200-1400 C, sinterizare", obs_en: "Forms white host lattice for long-afterglow phosphors (SrAl2O4).", obs_ro: "Formează rețeaua gazdă albă pentru fosforii cu remanență lungă (SrAl2O4)." },
        CeramicPair { r1: "BaO", r2: "Al2O3", prod: "BaAl2O4", name_en: "Barium oxide + Alumina (barium aluminate)", name_ro: "Oxid de bariu + Alumină (aluminat de bariu)", cond_en: "1200-1400 C, sintering", cond_ro: "1200-1400 C, sinterizare", obs_en: "Yields refractory hexagonal white barium aluminate ceramic.", obs_ro: "Produce ceramică refractară albă hexagonală de aluminat de bariu." },
        CeramicPair { r1: "ZnO", r2: "Al2O3", prod: "ZnAl2O4", name_en: "Zinc oxide + Alumina (gahnite spinel)", name_ro: "Oxid de zinc + Alumină (spinel gahnit)", cond_en: "1100-1400 C, ceramic sintering", cond_ro: "1100-1400 C, sinterizare ceramică", obs_en: "Forms white catalytic zinc aluminate spinel (gahnite).", obs_ro: "Formează spinel catalitic alb de aluminat de zinc (gahnit)." },
        CeramicPair { r1: "MnO", r2: "Al2O3", prod: "MnAl2O4", name_en: "Manganese(II) oxide + Alumina (galaxite spinel)", name_ro: "Oxid de mangan(II) + Alumină (spinel galaxit)", cond_en: "1200-1400 C, inert atm", cond_ro: "1200-1400 C, atmosferă inertă", obs_en: "Sinters into reddish-brown manganese aluminate spinel.", obs_ro: "Sinterizează în spinel brun-roșcat de aluminat de mangan." },
        CeramicPair { r1: "FeO", r2: "Al2O3", prod: "FeAl2O4", name_en: "Iron(II) oxide + Alumina (hercynite spinel)", name_ro: "Oxid de fier(II) + Alumină (spinel hercinit)", cond_en: "1200-1450 C, inert atm", cond_ro: "1200-1450 C, atmosferă inertă", obs_en: "Forms dark green-black iron aluminate refractory spinel.", obs_ro: "Formează spinel refractar verde-negru de aluminat de fier." },
        CeramicPair { r1: "CoO", r2: "Al2O3", prod: "CoAl2O4", name_en: "Cobalt(II) oxide + Alumina (Thenard's cobalt blue)", name_ro: "Oxid de cobalt(II) + Alumină (albastru de cobalt Thenard)", cond_en: "1100-1300 C, ceramic kiln", cond_ro: "1100-1300 C, cuptor ceramic", obs_en: "Produces the brilliant heat-proof cobalt-blue spinel pigment.", obs_ro: "Produce pigmentul spinel albastru de cobalt strălucitor și termostabil." },
        CeramicPair { r1: "NiO", r2: "Al2O3", prod: "NiAl2O4", name_en: "Nickel(II) oxide + Alumina (nickel aluminate)", name_ro: "Oxid de nichel(II) + Alumină (aluminat de nichel)", cond_en: "1100-1350 C, calcination", cond_ro: "1100-1350 C, calcinare", obs_en: "Yields sky-blue catalytic nickel aluminate spinel.", obs_ro: "Produce spinel catalitic albastru-cer de aluminat de nichel." },
        CeramicPair { r1: "CuO", r2: "Al2O3", prod: "CuAl2O4", name_en: "Copper(II) oxide + Alumina (copper aluminate)", name_ro: "Oxid de cupru(II) + Alumină (aluminat de cupru)", cond_en: "950-1100 C, air sintering", cond_ro: "950-1100 C, sinterizare în aer", obs_en: "Forms reddish-brown copper aluminate spinel catalyst.", obs_ro: "Formează catalizator spinel brun-roșcat de aluminat de cupru." },
        CeramicPair { r1: "La2O3", r2: "Al2O3", prod: "LaAlO3", name_en: "Lanthanum(III) oxide + Alumina (lanthanum aluminate)", name_ro: "Oxid de lantan(III) + Alumină (aluminat de lantan)", cond_en: "1300-1500 C, sintering", cond_ro: "1300-1500 C, sinterizare", obs_en: "Produces perovskite LaAlO3 substrate for superconductor thin films.", obs_ro: "Produce substrat perovskitic LaAlO3 pentru filme supraconductoare." },
        // Ferrites & Magnets
        CeramicPair { r1: "Li2O", r2: "Fe2O3", prod: "LiFeO2", name_en: "Lithium oxide + Iron(III) oxide (lithium ferrite)", name_ro: "Oxid de litiu + Oxid de fier(III) (ferită de litiu)", cond_en: "800-1000 C, sintering", cond_ro: "800-1000 C, sinterizare", obs_en: "Forms dark reddish-brown cubic lithium ferrite.", obs_ro: "Formează ferită cubică de litiu brun-roșcat închis." },
        CeramicPair { r1: "Na2O", r2: "Fe2O3", prod: "NaFeO2", name_en: "Sodium oxide + Iron(III) oxide (sodium ferrite)", name_ro: "Oxid de sodiu + Oxid de fier(III) (ferită de sodiu)", cond_en: "800-1000 C, dry calcination", cond_ro: "800-1000 C, calcinare uscată", obs_en: "Yields brown layered NaFeO2 used in thermochemical water-splitting.", obs_ro: "Produce NaFeO2 stratificat brun folosit în cicluri termochimice." },
        CeramicPair { r1: "MgO", r2: "Fe2O3", prod: "MgFe2O4", name_en: "Magnesium oxide + Iron(III) oxide (magnesioferrite)", name_ro: "Oxid de magneziu + Oxid de fier(III) (magnezioferită)", cond_en: "1100-1300 C, sintering", cond_ro: "1100-1300 C, sinterizare", obs_en: "Forms dark-brown soft-magnetic magnesium ferrite spinel.", obs_ro: "Formează spinel brun închis moale-magnetic de ferită de magneziu." },
        CeramicPair { r1: "CaO", r2: "Fe2O3", prod: "CaFe2O4", name_en: "Calcium oxide + Iron(III) oxide (calcium ferrite)", name_ro: "Oxid de calciu + Oxid de fier(III) (ferită de calciu)", cond_en: "1050-1200 C, sinter plant", cond_ro: "1050-1200 C, aglomerare siderurgică", obs_en: "Forms dark-brown calcium ferrite binder in iron-ore sinter.", obs_ro: "Formează liant brun închis de ferită de calciu în aglomeratul feros." },
        CeramicPair { r1: "SrO", r2: "Fe2O3", prod: "SrFe12O19", name_en: "Strontium oxide + Iron(III) oxide (strontium hexaferrite magnet)", name_ro: "Oxid de stronțiu + Oxid de fier(III) (magnet hexaferită de stronțiu)", cond_en: "1150-1250 C, ceramic sintering", cond_ro: "1150-1250 C, sinterizare ceramică", obs_en: "Yields black hard-ferrite permanent magnet ceramic (SrFe12O19).", obs_ro: "Produce ceramică neagră de magnet permanent feritic dur (SrFe12O19)." },
        CeramicPair { r1: "BaO", r2: "Fe2O3", prod: "BaFe12O19", name_en: "Barium oxide + Iron(III) oxide (barium hexaferrite magnet)", name_ro: "Oxid de bariu + Oxid de fier(III) (magnet hexaferită de bariu)", cond_en: "1150-1250 C, ceramic sintering", cond_ro: "1150-1250 C, sinterizare ceramică", obs_en: "Produces black hexagonal permanent-magnet ceramic (BaFe12O19).", obs_ro: "Produce ceramică hexagonală neagră pentru magneți permanenți (BaFe12O19)." },
        CeramicPair { r1: "ZnO", r2: "Fe2O3", prod: "ZnFe2O4", name_en: "Zinc oxide + Iron(III) oxide (franklinite ferrite)", name_ro: "Oxid de zinc + Oxid de fier(III) (ferită franklinit)", cond_en: "1000-1200 C, sintering", cond_ro: "1000-1200 C, sinterizare", obs_en: "Forms reddish-brown normal-spinel zinc ferrite.", obs_ro: "Formează ferită de zinc spinel normal brun-roșcată." },
        CeramicPair { r1: "MnO", r2: "Fe2O3", prod: "MnFe2O4", name_en: "Manganese(II) oxide + Iron(III) oxide (jacobsite ferrite)", name_ro: "Oxid de mangan(II) + Oxid de fier(III) (ferită jacobsit)", cond_en: "1100-1300 C, inert atm", cond_ro: "1100-1300 C, atmosferă inertă", obs_en: "Yields black high-permeability transformer-core ferrite.", obs_ro: "Produce ferită neagră cu permeabilitate mare pentru miezuri magnetice." },
        CeramicPair { r1: "FeO", r2: "Fe2O3", prod: "Fe3O4", name_en: "Iron(II) oxide + Iron(III) oxide (magnetite synthesis)", name_ro: "Oxid de fier(II) + Oxid de fier(III) (sinteza magnetitei)", cond_en: "700-1000 C, inert atmosphere", cond_ro: "700-1000 C, atmosferă inertă", obs_en: "Wustite and hematite combine into strongly ferrimagnetic black Fe3O4.", obs_ro: "Wüstita și hematita se combină în Fe3O4 negru puternic ferimagnetic." },
        CeramicPair { r1: "CoO", r2: "Fe2O3", prod: "CoFe2O4", name_en: "Cobalt(II) oxide + Iron(III) oxide (cobalt ferrite)", name_ro: "Oxid de cobalt(II) + Oxid de fier(III) (ferită de cobalt)", cond_en: "1050-1250 C, sintering", cond_ro: "1050-1250 C, sinterizare", obs_en: "Forms black magnetically hard inverse-spinel cobalt ferrite.", obs_ro: "Formează ferită de cobalt neagră, spinel invers magnetic dur." },
        CeramicPair { r1: "NiO", r2: "Fe2O3", prod: "NiFe2O4", name_en: "Nickel(II) oxide + Iron(III) oxide (nickel ferrite)", name_ro: "Oxid de nichel(II) + Oxid de fier(III) (ferită de nichel)", cond_en: "1100-1300 C, sintering", cond_ro: "1100-1300 C, sinterizare", obs_en: "Yields dark-brown high-frequency microwave ferrite.", obs_ro: "Produce ferită brun închis pentru aplicații de microunde." },
        CeramicPair { r1: "CuO", r2: "Fe2O3", prod: "CuFe2O4", name_en: "Copper(II) oxide + Iron(III) oxide (copper ferrite)", name_ro: "Oxid de cupru(II) + Oxid de fier(III) (ferită de cupru)", cond_en: "950-1050 C, air calcination", cond_ro: "950-1050 C, calcinare în aer", obs_en: "Forms dark brown-black tetragonal spinel copper ferrite.", obs_ro: "Formează ferită de cupru tetragonală spinel brun-neagră." },
        CeramicPair { r1: "La2O3", r2: "Fe2O3", prod: "LaFeO3", name_en: "Lanthanum(III) oxide + Iron(III) oxide (lanthanum orthoferrite)", name_ro: "Oxid de lantan(III) + Oxid de fier(III) (ortoferită de lantan)", cond_en: "1100-1300 C, sintering", cond_ro: "1100-1300 C, sinterizare", obs_en: "Produces brown-black perovskite catalytic orthoferrite.", obs_ro: "Produce ortoferită perovskitică catalitică brun-neagră." },
        CeramicPair { r1: "Bi2O3", r2: "Fe2O3", prod: "BiFeO3", name_en: "Bismuth(III) oxide + Iron(III) oxide (bismuth ferrite)", name_ro: "Oxid de bismut(III) + Oxid de fier(III) (ferită de bismut)", cond_en: "800-850 C, ceramic sintering", cond_ro: "800-850 C, sinterizare ceramică", obs_en: "Forms rust-brown room-temperature multiferroic perovskite BiFeO3.", obs_ro: "Formează perovskit multiferoic brun-ruginiu BiFeO3." },
        // Chromites & Special Ceramics
        CeramicPair { r1: "MgO", r2: "Cr2O3", prod: "MgCr2O4", name_en: "Magnesium oxide + Chromium(III) oxide (magnesiochromite)", name_ro: "Oxid de magneziu + Oxid de crom(III) (magneziocromit)", cond_en: "1300-1500 C, refractory sintering", cond_ro: "1300-1500 C, sinterizare refractară", obs_en: "Forms gray-green refractory chrome-magnesia brick spinel.", obs_ro: "Formează spinel refractar gri-verzui pentru cărămizi cromo-magnezice." },
        CeramicPair { r1: "ZnO", r2: "Cr2O3", prod: "ZnCr2O4", name_en: "Zinc oxide + Chromium(III) oxide (zinc chromite)", name_ro: "Oxid de zinc + Oxid de crom(III) (cromit de zinc)", cond_en: "1000-1250 C, calcination", cond_ro: "1000-1250 C, calcinare", obs_en: "Yields olive-gray catalytic spinel zinc chromite.", obs_ro: "Produce spinel catalitic gri-măsliniu de cromit de zinc." },
        CeramicPair { r1: "FeO", r2: "Cr2O3", prod: "FeCr2O4", name_en: "Iron(II) oxide + Chromium(III) oxide (chromite spinel)", name_ro: "Oxid de fier(II) + Oxid de crom(III) (spinel cromit)", cond_en: "1200-1450 C, inert atmosphere", cond_ro: "1200-1450 C, atmosferă inertă", obs_en: "Synthesizes black refractory chromite mineral phase FeCr2O4.", obs_ro: "Sintetizează faza minerală refractară neagră de cromit FeCr2O4." },
        CeramicPair { r1: "CoO", r2: "Cr2O3", prod: "CoCr2O4", name_en: "Cobalt(II) oxide + Chromium(III) oxide (cobalt chromite)", name_ro: "Oxid de cobalt(II) + Oxid de crom(III) (cromit de cobalt)", cond_en: "1100-1300 C, sintering", cond_ro: "1100-1300 C, sinterizare", obs_en: "Forms vivid blue-green ceramic pigment CoCr2O4.", obs_ro: "Formează pigment ceramic albastru-verzui intens CoCr2O4." },
        CeramicPair { r1: "NiO", r2: "Cr2O3", prod: "NiCr2O4", name_en: "Nickel(II) oxide + Chromium(III) oxide (nickel chromite)", name_ro: "Oxid de nichel(II) + Oxid de crom(III) (cromit de nichel)", cond_en: "1100-1300 C, sintering", cond_ro: "1100-1300 C, sinterizare", obs_en: "Produces dark-green high-temperature protective spinel scale.", obs_ro: "Produce strat protector spinel verde închis de temperatură înaltă." },
        CeramicPair { r1: "CuO", r2: "Cr2O3", prod: "CuCr2O4", name_en: "Copper(II) oxide + Chromium(III) oxide (copper chromite catalyst)", name_ro: "Oxid de cupru(II) + Oxid de crom(III) (catalizator cromit de cupru)", cond_en: "850-1000 C, air calcination", cond_ro: "850-1000 C, calcinare în aer", obs_en: "Forms black Adkins hydrogenation catalyst spinel CuCr2O4.", obs_ro: "Formează spinel negru catalizator Adkins de hidrogenare CuCr2O4." },
        CeramicPair { r1: "La2O3", r2: "Cr2O3", prod: "LaCrO3", name_en: "Lanthanum(III) oxide + Chromium(III) oxide (lanthanum chromite)", name_ro: "Oxid de lantan(III) + Oxid de crom(III) (cromit de lantan)", cond_en: "1300-1500 C, sintering", cond_ro: "1300-1500 C, sinterizare", obs_en: "Forms dark-green conductive SOFC interconnect perovskite.", obs_ro: "Formează perovskit conductor verde închis pentru pile SOFC." },
        // Notable industrial silicates & zircon
        CeramicPair { r1: "CaO", r2: "SiO2", prod: "Ca3SiO5", name_en: "Calcium oxide + Silica (alite, Portland cement phase)", name_ro: "Oxid de calciu + Silice (alit, fază a cimentului Portland)", cond_en: "1450 C, rotary cement kiln", cond_ro: "1450 C, cuptor rotativ de ciment", obs_en: "High-lime clinkering forms tricalcium silicate (C3S), main cement strength phase.", obs_ro: "Clincherizarea cu exces de var formează silicat tricalcic (C3S), baza cimentului." },
        CeramicPair { r1: "ZrO2", r2: "SiO2", prod: "ZrSiO4", name_en: "Zirconium(IV) oxide + Silica (zircon synthesis)", name_ro: "Dioxid de zirconiu + Silice (sinteza zirconului)", cond_en: "1350-1550 C, ceramic kiln", cond_ro: "1350-1550 C, cuptor ceramic", obs_en: "Sinters into hard chemically inert white zircon ceramic ZrSiO4.", obs_ro: "Sinterizează în ceramică albă dură și inertă de zircon ZrSiO4." },
        CeramicPair { r1: "Al2O3", r2: "SiO2", prod: "Al2SiO5", name_en: "Alumina + Silica (sillimanite aluminosilicate)", name_ro: "Alumină + Silice (aluminosilicat silimanit)", cond_en: "1300-1500 C, refractory sintering", cond_ro: "1300-1500 C, sinterizare refractară", obs_en: "Forms white fibrous refractory aluminosilicate ceramic.", obs_ro: "Formează ceramică refractară fibroasă albă de aluminosilicat." },
        CeramicPair { r1: "Al2O3", r2: "SiO2", prod: "Al6Si2O13", name_en: "Alumina + Silica (mullite porcelain ceramic)", name_ro: "Alumină + Silice (mulit pentru porțelan)", cond_en: "1400-1650 C, porcelain kiln", cond_ro: "1400-1650 C, cuptor de porțelan", obs_en: "High-alumina firing grows interlocking white mullite needles.", obs_ro: "Arderea la temperatură înaltă formează ace albe împletite de mulit." },
    ];

    for c in CERAMICS {
        em.push(
            &format!("cer_{}_{}_{}", slugify(c.r1), slugify(c.r2), slugify(c.prod)),
            c.name_en.to_owned(),
            c.name_ro.to_owned(),
            Synthesis,
            vec![s(c.r1, "s"), s(c.r2, "s")],
            vec![s(c.prod, "s")],
            false,
            c.cond_en.to_owned(),
            c.cond_ro.to_owned(),
            c.obs_en.to_owned(),
            c.obs_ro.to_owned(),
        );
    }
}

fn emit_classic_inorganic_syntheses(em: &mut Emitter) {
    struct ClassicSynth {
        slug: &'static str,
        name_en: &'static str,
        name_ro: &'static str,
        r1: (&'static str, &'static str),
        r2: (&'static str, &'static str),
        prod: (&'static str, &'static str),
        rev: bool,
        cond_en: &'static str,
        cond_ro: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const ITEMS: &[ClassicSynth] = &[
        // Oxyhalides, gas-phase additions, oleum, chloro/fluorosulfonic acids
        ClassicSynth { slug: "phosgene", name_en: "Carbon monoxide + Chlorine (phosgene synthesis)", name_ro: "Monoxid de carbon + Clor (sinteza fosgenului)", r1: ("CO", "g"), r2: ("Cl2", "g"), prod: ("COCl2", "g"), rev: true, cond_en: "50-150 C, activated carbon catalyst", cond_ro: "50-150 C, catalizator cărbune activ", obs_en: "Yellow-green Cl2 fades into colorless toxic phosgene gas.", obs_ro: "Clorul galben-verzui se decolorează în fosgen gazos incolor și toxic." },
        ClassicSynth { slug: "cof2", name_en: "Carbon monoxide + Fluorine (carbonyl fluoride)", name_ro: "Monoxid de carbon + Fluor (fluorură de carbonil)", r1: ("CO", "g"), r2: ("F2", "g"), prod: ("COF2", "g"), rev: false, cond_en: "Controlled gas-phase mixing", cond_ro: "Amestecare controlată în fază gazoasă", obs_en: "Exothermic fluorination yielding colorless sharp-smelling COF2 gas.", obs_ro: "Fluorurare exotermă ce produce COF2 gazos incolor înțepător." },
        ClassicSynth { slug: "cos", name_en: "Carbon monoxide + Sulfur (carbonyl sulfide)", name_ro: "Monoxid de carbon + Sulf (sulfură de carbonil)", r1: ("CO", "g"), r2: ("S", "s"), prod: ("COS", "g"), rev: true, cond_en: "300-400 C, catalyst", cond_ro: "300-400 C, catalizator", obs_en: "Molten sulfur reacts with CO producing colorless flammable COS gas.", obs_ro: "Sulful topit reacționează cu CO producând COS gazos incolor inflamabil." },
        ClassicSynth { slug: "so2cl2", name_en: "Sulfur dioxide + Chlorine (sulfuryl chloride)", name_ro: "Dioxid de sulf + Clor (clorură de sulfuril)", r1: ("SO2", "g"), r2: ("Cl2", "g"), prod: ("SO2Cl2", "l"), rev: true, cond_en: "Room temp, activated carbon catalyst", cond_ro: "Temperatura camerei, catalizator cărbune activ", obs_en: "Gases condense into a colorless pungent fuming liquid (SO2Cl2).", obs_ro: "Gazele condensează într-un lichid incolor înțepător fumegând (SO2Cl2)." },
        ClassicSynth { slug: "so2f2", name_en: "Sulfur dioxide + Fluorine (sulfuryl fluoride)", name_ro: "Dioxid de sulf + Fluor (fluorură de sulfuril)", r1: ("SO2", "g"), r2: ("F2", "g"), prod: ("SO2F2", "g"), rev: false, cond_en: "Hot Pt catalyst, controlled flow", cond_ro: "Catalizator de Pt cald, flux controlat", obs_en: "Forms colorless odorless non-flammable SO2F2 gas.", obs_ro: "Formează SO2F2 gazos incolor, inodor și neinflamabil." },
        ClassicSynth { slug: "socl2_o2", name_en: "Thionyl chloride oxidation to sulfuryl chloride", name_ro: "Oxidarea clorurii de tionil la clorură de sulfuril", r1: ("SOCl2", "l"), r2: ("O2", "g"), prod: ("SO2Cl2", "l"), rev: false, cond_en: "Catalytic oxidation", cond_ro: "Oxidare catalitică", obs_en: "Oxygen inserts cleanly converting SOCl2 into dense fuming SO2Cl2.", obs_ro: "Oxigenul se inseră curat transformând SOCl2 în SO2Cl2 dens fumegând." },
        ClassicSynth { slug: "nocl", name_en: "Nitric oxide + Chlorine (nitrosyl chloride)", name_ro: "Monoxid de azot + Clor (clorură de nitrozil)", r1: ("NO", "g"), r2: ("Cl2", "g"), prod: ("NOCl", "g"), rev: true, cond_en: "Room temp to 50 C, catalyst", cond_ro: "Temp. camerei la 50 C, catalizator", obs_en: "Gas mixture shifts to deep orange-yellow corrosive NOCl gas.", obs_ro: "Amestecul gazos virează în NOCl gazos coroziv galben-portocaliu intens." },
        ClassicSynth { slug: "nobr", name_en: "Nitric oxide + Bromine (nitrosyl bromide)", name_ro: "Monoxid de azot + Brom (bromură de nitrozil)", r1: ("NO", "g"), r2: ("Br2", "l"), prod: ("NOBr", "g"), rev: true, cond_en: "0-20 C, cold reactor", cond_ro: "0-20 C, reactor rece", obs_en: "Forms dark reddish-brown thermally labile NOBr vapor.", obs_ro: "Formează vapori brun-roșcat închis de NOBr termolabil." },
        ClassicSynth { slug: "nof", name_en: "Nitric oxide + Fluorine (nitrosyl fluoride)", name_ro: "Monoxid de azot + Fluor (fluorură de nitrozil)", r1: ("NO", "g"), r2: ("F2", "g"), prod: ("NOF", "g"), rev: false, cond_en: "Room temp, nickel reactor", cond_ro: "Temp. camerei, reactor de nichel", obs_en: "Exothermic combination producing colorless strongly oxidizing NOF gas.", obs_ro: "Combinare exotermă ce produce NOF gazos incolor puternic oxidant." },
        ClassicSynth { slug: "no2f", name_en: "Nitrogen dioxide + Fluorine (nitryl fluoride)", name_ro: "Dioxid de azot + Fluor (fluorură de nitril)", r1: ("NO2", "g"), r2: ("F2", "g"), prod: ("NO2F", "g"), rev: false, cond_en: "Room temp, passivated nickel tube", cond_ro: "Temp. camerei, tub de nichel pasivat", obs_en: "Brown NO2 decolorizes completely into colorless oxidizing NO2F gas.", obs_ro: "NO2 brun se decolorează complet în NO2F gazos incolor oxidant." },
        ClassicSynth { slug: "pocl3", name_en: "Phosphorus trichloride + Oxygen (phosphoryl chloride)", name_ro: "Triclorură de fosfor + Oxigen (oxiclorură de fosfor)", r1: ("PCl3", "l"), r2: ("O2", "g"), prod: ("POCl3", "l"), rev: false, cond_en: "50-60 C, dry O2 bubbling", cond_ro: "50-60 C, barbotare de O2 uscat", obs_en: "Exothermic uptake of O2 yields colorless fuming liquid POCl3.", obs_ro: "Absorbția exotermă a O2 produce lichid incolor fumegând POCl3." },
        ClassicSynth { slug: "pscl3", name_en: "Phosphorus trichloride + Sulfur (thiophosphoryl chloride)", name_ro: "Triclorură de fosfor + Sulf (clorură de tiofosforil)", r1: ("PCl3", "l"), r2: ("S", "s"), prod: ("PSCl3", "l"), rev: false, cond_en: "130-160 C, AlCl3 catalyst", cond_ro: "130-160 C, catalizator AlCl3", obs_en: "Sulfur dissolves in hot PCl3 forming colorless pungent PSCl3 liquid.", obs_ro: "Sulful se dizolvă în PCl3 fierbinte formând lichid incolor înțepător PSCl3." },
        ClassicSynth { slug: "pobr3", name_en: "Phosphorus tribromide + Oxygen (phosphoryl bromide)", name_ro: "Tribromură de fosfor + Oxigen (oxibromură de fosfor)", r1: ("PBr3", "l"), r2: ("O2", "g"), prod: ("POBr3", "s"), rev: false, cond_en: "60-100 C, dry O2", cond_ro: "60-100 C, O2 uscat", obs_en: "Oxidation yields colorless to pale-orange crystalline POBr3.", obs_ro: "Oxidarea produce cristale incolore spre portocaliu pal de POBr3." },
        ClassicSynth { slug: "pof3", name_en: "Phosphorus trifluoride + Oxygen (phosphoryl fluoride)", name_ro: "Trifluorură de fosfor + Oxigen (oxifluorură de fosfor)", r1: ("PF3", "g"), r2: ("O2", "g"), prod: ("POF3", "g"), rev: false, cond_en: "Spark ignition, dry gases", cond_ro: "Aprindere cu scânteie, gaze uscate", obs_en: "Combines explosively yielding colorless fuming POF3 gas.", obs_ro: "Se combină exploziv producând POF3 gazos incolor fumegând." },
        ClassicSynth { slug: "oleum", name_en: "Sulfur trioxide + Sulfuric acid (oleum / pyrosulfuric acid)", name_ro: "Trioxid de sulf + Acid sulfuric (oleum / acid pirosulfuric)", r1: ("SO3", "g"), r2: ("H2SO4", "l"), prod: ("H2S2O7", "l"), rev: true, cond_en: "Room temp, Contact process absorber", cond_ro: "Temp. camerei, turn de absorbție Contact", obs_en: "SO3 dissolves smoothly in conc. H2SO4 yielding oily fuming oleum.", obs_ro: "SO3 se dizolvă lin în H2SO4 conc. producând oleum uleios fumegând." },
        ClassicSynth { slug: "hso3cl", name_en: "Sulfur trioxide + Hydrogen chloride (chlorosulfonic acid)", name_ro: "Trioxid de sulf + Acid clorhidric gazos (acid clorosulfonic)", r1: ("SO3", "g"), r2: ("HCl", "g"), prod: ("HSO3Cl", "l"), rev: false, cond_en: "Room temp, anhydrous reactor", cond_ro: "Temp. camerei, reactor anhidru", obs_en: "Exothermic addition condenses colorless intensely fuming HSO3Cl.", obs_ro: "Adiția exotermă condensează HSO3Cl incolor intens fumegând." },
        ClassicSynth { slug: "hso3f", name_en: "Sulfur trioxide + Hydrogen fluoride (fluorosulfonic acid)", name_ro: "Trioxid de sulf + Acid fluorhidric (acid fluorosulfonic)", r1: ("SO3", "g"), r2: ("HF", "l"), prod: ("HSO3F", "l"), rev: false, cond_en: "Low temp, passivated steel reactor", cond_ro: "Temp. scăzută, reactor din oțel pasivat", obs_en: "Yields colorless mobile liquid superacid HSO3F.", obs_ro: "Produce superacid lichid mobil incolor HSO3F." },
        ClassicSynth { slug: "sulfamic", name_en: "Ammonia + Sulfur trioxide (sulfamic acid)", name_ro: "Amoniac + Trioxid de sulf (acid sulfamic)", r1: ("NH3", "g"), r2: ("SO3", "g"), prod: ("H3NSO3", "s"), rev: false, cond_en: "Anhydrous gas-phase combination", cond_ro: "Combinare anhidră în fază gazoasă", obs_en: "Forms white crystalline zwitterionic sulfamic acid solid.", obs_ro: "Formează acid sulfamic solid alb cristalin zwitterionic." },
        ClassicSynth { slug: "carbamate", name_en: "Ammonia + Carbon dioxide (ammonium carbamate)", name_ro: "Amoniac + Dioxid de carbon (carbamat de amoniu)", r1: ("NH3", "g"), r2: ("CO2", "g"), prod: ("NH2COONH4", "s"), rev: true, cond_en: "Room temp to 60 C, dry gases", cond_ro: "Temp. camerei la 60 C, gaze uscate", obs_en: "Two colorless gases deposit white volatile ammonium carbamate crystals.", obs_ro: "Două gaze incolore depun cristale albe volatile de carbamat de amoniu." },
        ClassicSynth { slug: "n2o3_eq", name_en: "Nitric oxide + Nitrogen dioxide (dinitrogen trioxide)", name_ro: "Monoxid de azot + Dioxid de azot (trioxid de diazot)", r1: ("NO", "g"), r2: ("NO2", "g"), prod: ("N2O3", "l"), rev: true, cond_en: "Below -20 C, condensation", cond_ro: "Sub -20 C, condensare", obs_en: "Equimolar NO/NO2 condenses into an intense sapphire-blue liquid.", obs_ro: "Amestecul echimolar NO/NO2 condensează într-un lichid albastru-safir intens." },
        // Stepwise halide & interhalogen oxidations
        ClassicSynth { slug: "pcl3_cl2", name_en: "Phosphorus trichloride + Chlorine (PCl5)", name_ro: "Triclorură de fosfor + Clor (PCl5)", r1: ("PCl3", "l"), r2: ("Cl2", "g"), prod: ("PCl5", "s"), rev: true, cond_en: "Room temp, dry Cl2", cond_ro: "Temp. camerei, Cl2 uscat", obs_en: "Colorless PCl3 solidifies into pale-yellow fuming PCl5 crystals.", obs_ro: "PCl3 incolor se solidifică în cristale galben pal fumegânde de PCl5." },
        ClassicSynth { slug: "pbr3_br2", name_en: "Phosphorus tribromide + Bromine (PBr5)", name_ro: "Tribromură de fosfor + Brom (PBr5)", r1: ("PBr3", "l"), r2: ("Br2", "l"), prod: ("PBr5", "s"), rev: true, cond_en: "0-25 C, dry mixing", cond_ro: "0-25 C, amestecare uscată", obs_en: "Exothermic bromination produces yellow crystalline PBr5.", obs_ro: "Bromurarea exotermă produce PBr5 cristalin galben." },
        ClassicSynth { slug: "pf3_f2", name_en: "Phosphorus trifluoride + Fluorine (PF5)", name_ro: "Trifluorură de fosfor + Fluor (PF5)", r1: ("PF3", "g"), r2: ("F2", "g"), prod: ("PF5", "g"), rev: false, cond_en: "Controlled gas-phase fluorination", cond_ro: "Fluorurare controlată în fază gazoasă", obs_en: "Yields colorless fuming trigonal-bipyramidal PF5 gas.", obs_ro: "Produce PF5 gazos incolor fumegând." },
        ClassicSynth { slug: "sbcl3_cl2", name_en: "Antimony(III) chloride + Chlorine (SbCl5)", name_ro: "Triclorură de stibiu + Clor (SbCl5)", r1: ("SbCl3", "s"), r2: ("Cl2", "g"), prod: ("SbCl5", "l"), rev: true, cond_en: "Warm molten SbCl3, dry Cl2", cond_ro: "SbCl3 topit cald, Cl2 uscat", obs_en: "Molten SbCl3 absorbs Cl2 forming yellowish fuming liquid SbCl5.", obs_ro: "SbCl3 topit absoarbe Cl2 formând lichid gălbui fumegând SbCl5." },
        ClassicSynth { slug: "sbf3_f2", name_en: "Antimony(III) fluoride + Fluorine (SbF5)", name_ro: "Trifluorură de stibiu + Fluor (SbF5)", r1: ("SbF3", "s"), r2: ("F2", "g"), prod: ("SbF5", "l"), rev: false, cond_en: "300 C, dry F2", cond_ro: "300 C, F2 uscat", obs_en: "Produces viscous colorless Lewis-superacid liquid SbF5.", obs_ro: "Produce lichidul vâscos incolor superacid Lewis SbF5." },
        ClassicSynth { slug: "sf4_f2", name_en: "Sulfur tetrafluoride + Fluorine (SF6)", name_ro: "Tetrafluorură de sulf + Fluor (SF6)", r1: ("SF4", "g"), r2: ("F2", "g"), prod: ("SF6", "g"), rev: false, cond_en: "250-350 C, nickel reactor", cond_ro: "250-350 C, reactor de nichel", obs_en: "Reactive SF4 is fully fluorinated into dense inert SF6 gas.", obs_ro: "SF4 reactiv este fluorurat complet în SF6 gazos dens și inert." },
        ClassicSynth { slug: "s2cl2_cl2", name_en: "Disulfur dichloride + Chlorine (sulfur dichloride)", name_ro: "Diclorură de disulf + Clor (diclorură de sulf)", r1: ("S2Cl2", "l"), r2: ("Cl2", "g"), prod: ("SCl2", "l"), rev: true, cond_en: "Room temp, FeCl3 catalyst", cond_ro: "Temp. camerei, catalizator FeCl3", obs_en: "Amber S2Cl2 darkens into cherry-red fuming liquid SCl2.", obs_ro: "S2Cl2 chihlimbar se închide la lichid roșu-cireșiu fumegând SCl2." },
        ClassicSynth { slug: "secl2_cl2", name_en: "Selenium(II) chloride + Chlorine (SeCl4)", name_ro: "Diclorură de seleniu + Clor (SeCl4)", r1: ("SeCl2", "l"), r2: ("Cl2", "g"), prod: ("SeCl4", "s"), rev: true, cond_en: "Room temp, dry Cl2", cond_ro: "Temp. camerei, Cl2 uscat", obs_en: "Solidifies into pale-yellow moisture-sensitive SeCl4 crystals.", obs_ro: "Se solidifică în cristale galben pal sensibile la umiditate de SeCl4." },
        ClassicSynth { slug: "tecl2_cl2", name_en: "Tellurium(II) chloride + Chlorine (TeCl4)", name_ro: "Diclorură de telur + Clor (TeCl4)", r1: ("TeCl2", "s"), r2: ("Cl2", "g"), prod: ("TeCl4", "s"), rev: true, cond_en: "Gentle warming, dry Cl2", cond_ro: "Încălzire ușoară, Cl2 uscat", obs_en: "Black TeCl2 converts into pale-yellow crystalline TeCl4.", obs_ro: "TeCl2 negru se transformă în TeCl4 cristalin galben pal." },
        ClassicSynth { slug: "clf_f2", name_en: "Chlorine monofluoride + Fluorine (ClF3)", name_ro: "Monofluorură de clor + Fluor (ClF3)", r1: ("ClF", "g"), r2: ("F2", "g"), prod: ("ClF3", "g"), rev: true, cond_en: "250-300 C, nickel vessel", cond_ro: "250-300 C, vas de nichel", obs_en: "Produces pale greenish-yellow hypergolic fluorinating gas ClF3.", obs_ro: "Produce gazul fluorurant hipergolic galben-verzui pal ClF3." },
        ClassicSynth { slug: "brf3_f2", name_en: "Bromine trifluoride + Fluorine (BrF5)", name_ro: "Trifluorură de brom + Fluor (BrF5)", r1: ("BrF3", "l"), r2: ("F2", "g"), prod: ("BrF5", "l"), rev: true, cond_en: "200 C, excess F2", cond_ro: "200 C, exces de F2", obs_en: "Straw liquid oxidizes to colorless corrosive liquid BrF5.", obs_ro: "Lichidul galben-pai se oxidează la lichidul coroziv incolor BrF5." },
        ClassicSynth { slug: "if5_f2", name_en: "Iodine pentafluoride + Fluorine (IF7)", name_ro: "Pentafluorură de iod + Fluor (IF7)", r1: ("IF5", "l"), r2: ("F2", "g"), prod: ("IF7", "g"), rev: true, cond_en: "250-300 C, excess F2", cond_ro: "250-300 C, exces de F2", obs_en: "Produces volatile colorless pentagonal-bipyramidal IF7 gas.", obs_ro: "Produce IF7 gazos volatil incolor." },
        ClassicSynth { slug: "icl_cl2", name_en: "Iodine monochloride + Chlorine (ICl3)", name_ro: "Monoclorură de iod + Clor (ICl3)", r1: ("ICl", "l"), r2: ("Cl2", "g"), prod: ("ICl3", "s"), rev: true, cond_en: "Room temp, excess Cl2", cond_ro: "Temp. camerei, exces de Cl2", obs_en: "Red-brown liquid freezes into bright-yellow crystalline ICl3.", obs_ro: "Lichidul brun-roșcat cristalizează în ace galben intens de ICl3." },
        ClassicSynth { slug: "xef2_f2", name_en: "Xenon difluoride + Fluorine (XeF4)", name_ro: "Difluorură de xenon + Fluor (XeF4)", r1: ("XeF2", "s"), r2: ("F2", "g"), prod: ("XeF4", "s"), rev: true, cond_en: "400 C, 6 atm, nickel autoclave", cond_ro: "400 C, 6 atm, autoclavă de nichel", obs_en: "Further fluorination yields colorless volatile XeF4 crystals.", obs_ro: "Fluorurarea suplimentară produce cristale incolore volatile de XeF4." },
        ClassicSynth { slug: "xef4_f2", name_en: "Xenon tetrafluoride + Fluorine (XeF6)", name_ro: "Tetrafluorură de xenon + Fluor (XeF6)", r1: ("XeF4", "s"), r2: ("F2", "g"), prod: ("XeF6", "s"), rev: true, cond_en: "300 C, 50 atm, excess F2", cond_ro: "300 C, 50 atm, exces de F2", obs_en: "High-pressure fluorination gives colorless reactive XeF6 crystals.", obs_ro: "Fluorurarea la presiune înaltă dă cristale incolore reactive de XeF6." },
        ClassicSynth { slug: "sncl2_cl2", name_en: "Tin(II) chloride + Chlorine (SnCl4)", name_ro: "Clorură de staniu(II) + Clor (SnCl4)", r1: ("SnCl2", "s"), r2: ("Cl2", "g"), prod: ("SnCl4", "l"), rev: false, cond_en: "Room temp to warm, dry Cl2", cond_ro: "Temp. camerei la cald, Cl2 uscat", obs_en: "White solid SnCl2 liquefies exothermically into fuming SnCl4.", obs_ro: "Solidul alb SnCl2 se lichefiază exoterm în SnCl4 fumegând." },
        ClassicSynth { slug: "snbr2_br2", name_en: "Tin(II) bromide + Bromine (SnBr4)", name_ro: "Bromură de staniu(II) + Brom (SnBr4)", r1: ("SnBr2", "s"), r2: ("Br2", "l"), prod: ("SnBr4", "s"), rev: false, cond_en: "Gentle warming", cond_ro: "Încălzire ușoară", obs_en: "Yellow SnBr2 oxidizes rapidly into white low-melting SnBr4.", obs_ro: "SnBr2 galben se oxidează rapid în SnBr4 alb ușor fuzibil." },
        ClassicSynth { slug: "fecl2_cl2", name_en: "Iron(II) chloride + Chlorine (FeCl3)", name_ro: "Clorură de fier(II) + Clor (FeCl3)", r1: ("FeCl2", "s"), r2: ("Cl2", "g"), prod: ("FeCl3", "s"), rev: false, cond_en: "250-350 C, dry Cl2", cond_ro: "250-350 C, Cl2 uscat", obs_en: "Pale-green FeCl2 oxidizes to dark iridescent green-black FeCl3.", obs_ro: "FeCl2 verde pal se oxidează la FeCl3 irizat verde-negru închis." },
        ClassicSynth { slug: "febr2_br2", name_en: "Iron(II) bromide + Bromine (FeBr3)", name_ro: "Bromură de fier(II) + Brom (FeBr3)", r1: ("FeBr2", "s"), r2: ("Br2", "l"), prod: ("FeBr3", "s"), rev: false, cond_en: "150-200 C, Br2 vapor", cond_ro: "150-200 C, vapori de Br2", obs_en: "Yellowish FeBr2 converts into dark red-brown Lewis-acid FeBr3.", obs_ro: "FeBr2 gălbui se transformă în FeBr3 brun-roșcat acid Lewis." },
        ClassicSynth { slug: "cucl_cl2", name_en: "Copper(I) chloride + Chlorine (CuCl2)", name_ro: "Clorură de cupru(I) + Clor (CuCl2)", r1: ("CuCl", "s"), r2: ("Cl2", "g"), prod: ("CuCl2", "s"), rev: false, cond_en: "150-250 C, dry Cl2", cond_ro: "150-250 C, Cl2 uscat", obs_en: "White CuCl oxidizes cleanly to yellowish-brown anhydrous CuCl2.", obs_ro: "CuCl alb se oxidează curat în CuCl2 anhidru galben-brun." },
        ClassicSynth { slug: "cubr_br2", name_en: "Copper(I) bromide + Bromine (CuBr2)", name_ro: "Bromură de cupru(I) + Brom (CuBr2)", r1: ("CuBr", "s"), r2: ("Br2", "l"), prod: ("CuBr2", "s"), rev: false, cond_en: "Gentle warming, Br2", cond_ro: "Încălzire ușoară, Br2", obs_en: "Pale CuBr darkens into crystalline gray-black CuBr2.", obs_ro: "CuBr deschis se închide la CuBr2 cristalin gri-negru." },
        ClassicSynth { slug: "ticl3_cl2", name_en: "Titanium(III) chloride + Chlorine (TiCl4)", name_ro: "Clorură de titan(III) + Clor (TiCl4)", r1: ("TiCl3", "s"), r2: ("Cl2", "g"), prod: ("TiCl4", "l"), rev: false, cond_en: "200-300 C, dry Cl2", cond_ro: "200-300 C, Cl2 uscat", obs_en: "Violet TiCl3 oxidizes completely into colorless fuming TiCl4.", obs_ro: "TiCl3 violet se oxidează complet în TiCl4 incolor fumegând." },
        ClassicSynth { slug: "crcl2_cl2", name_en: "Chromium(II) chloride + Chlorine (CrCl3)", name_ro: "Clorură de crom(II) + Clor (CrCl3)", r1: ("CrCl2", "s"), r2: ("Cl2", "g"), prod: ("CrCl3", "s"), rev: false, cond_en: "300-400 C, dry Cl2", cond_ro: "300-400 C, Cl2 uscat", obs_en: "White CrCl2 converts into lustrous violet lamellar CrCl3.", obs_ro: "CrCl2 alb se transformă în CrCl3 lamelar violet lucios." },
        ClassicSynth { slug: "hg2cl2_cl2", name_en: "Mercury(I) chloride + Chlorine (HgCl2)", name_ro: "Clorură de mercur(I) + Clor (HgCl2)", r1: ("Hg2Cl2", "s"), r2: ("Cl2", "g"), prod: ("HgCl2", "s"), rev: false, cond_en: "Warming in dry Cl2", cond_ro: "Încălzire în Cl2 uscat", obs_en: "Insoluble calomel oxidizes into sublimable white corrosive sublimate.", obs_ro: "Calomelul insolubil se oxidează în sublimat coroziv alb sublimabil." },
        ClassicSynth { slug: "aucl_cl2", name_en: "Gold(I) chloride + Chlorine (AuCl3)", name_ro: "Clorură de aur(I) + Clor (AuCl3)", r1: ("AuCl", "s"), r2: ("Cl2", "g"), prod: ("AuCl3", "s"), rev: false, cond_en: "150-200 C, dry Cl2", cond_ro: "150-200 C, Cl2 uscat", obs_en: "Yellow AuCl oxidizes into ruby-red crystalline AuCl3.", obs_ro: "AuCl galben se oxidează în AuCl3 cristalin roșu-rubiniu." },
        ClassicSynth { slug: "ptcl2_cl2", name_en: "Platinum(II) chloride + Chlorine (PtCl4)", name_ro: "Clorură de platină(II) + Clor (PtCl4)", r1: ("PtCl2", "s"), r2: ("Cl2", "g"), prod: ("PtCl4", "s"), rev: false, cond_en: "250-300 C, dry Cl2", cond_ro: "250-300 C, Cl2 uscat", obs_en: "Olive-brown PtCl2 oxidizes to red-brown hygroscopic PtCl4.", obs_ro: "PtCl2 brun-măsliniu se oxidează la PtCl4 brun-roșcat higroscopic." },
        ClassicSynth { slug: "uf4_f2", name_en: "Uranium(IV) fluoride + Fluorine (UF6)", name_ro: "Tetrafluorură de uraniu + Fluor (UF6)", r1: ("UF4", "s"), r2: ("F2", "g"), prod: ("UF6", "g"), rev: false, cond_en: "350-450 C, fluorination tower", cond_ro: "350-450 C, turn de fluorurare", obs_en: "Green salt (UF4) volatilizes cleanly into gaseous UF6.", obs_ro: "Sarea verde (UF4) se volatilizează curat în UF6 gazos." },
        ClassicSynth { slug: "cof2_f2", name_en: "Cobalt(II) fluoride + Fluorine (CoF3)", name_ro: "Fluorură de cobalt(II) + Fluor (CoF3)", r1: ("CoF2", "s"), r2: ("F2", "g"), prod: ("CoF3", "s"), rev: false, cond_en: "250 C, dry F2", cond_ro: "250 C, F2 uscat", obs_en: "Pink CoF2 turns light-brown strongly fluorinating CoF3.", obs_ro: "CoF2 roz devine CoF3 brun deschis puternic fluorurant." },
        ClassicSynth { slug: "mnf2_f2", name_en: "Manganese(II) fluoride + Fluorine (MnF3)", name_ro: "Fluorură de mangan(II) + Fluor (MnF3)", r1: ("MnF2", "s"), r2: ("F2", "g"), prod: ("MnF3", "s"), rev: false, cond_en: "250 C, dry F2", cond_ro: "250 C, F2 uscat", obs_en: "Pale-pink MnF2 oxidizes into ruby-violet MnF3.", obs_ro: "MnF2 roz pal se oxidează în MnF3 violet-rubiniu." },
        ClassicSynth { slug: "cef3_f2", name_en: "Cerium(III) fluoride + Fluorine (CeF4)", name_ro: "Fluorură de ceriu(III) + Fluor (CeF4)", r1: ("CeF3", "s"), r2: ("F2", "g"), prod: ("CeF4", "s"), rev: false, cond_en: "400-500 C, dry F2", cond_ro: "400-500 C, F2 uscat", obs_en: "White CeF3 converts into oxidizing white crystalline CeF4.", obs_ro: "CeF3 alb se transformă în CeF4 cristalin alb oxidant." },
        // Stepwise lower-oxide & oxosalt oxidations
        ClassicSynth { slug: "feo_o2", name_en: "Iron(II) oxide oxidation to hematite", name_ro: "Oxidarea oxidului de fier(II) la hematită", r1: ("FeO", "s"), r2: ("O2", "g"), prod: ("Fe2O3", "s"), rev: false, cond_en: "300-600 C, air/O2", cond_ro: "300-600 C, aer/O2", obs_en: "Black wustite oxidizes exothermically into brick-red Fe2O3.", obs_ro: "Wüstita neagră se oxidează exoterm în Fe2O3 roșu-cărămiziu." },
        ClassicSynth { slug: "fe3o4_o2", name_en: "Magnetite oxidation to hematite", name_ro: "Oxidarea magnetitei la hematită", r1: ("Fe3O4", "s"), r2: ("O2", "g"), prod: ("Fe2O3", "s"), rev: false, cond_en: "400-700 C, air roasting", cond_ro: "400-700 C, prăjire în aer", obs_en: "Black magnetic Fe3O4 roasts into red non-magnetic hematite.", obs_ro: "Fe3O4 negru magnetic se prăjește în hematită roșie nemagnetică." },
        ClassicSynth { slug: "cu2o_o2", name_en: "Copper(I) oxide oxidation to copper(II) oxide", name_ro: "Oxidarea oxidului de cupru(I) la oxid de cupru(II)", r1: ("Cu2O", "s"), r2: ("O2", "g"), prod: ("CuO", "s"), rev: false, cond_en: "400-700 C, air/O2", cond_ro: "400-700 C, aer/O2", obs_en: "Red cuprite darkens completely into black tenorite (CuO).", obs_ro: "Cupritul roșu se înnegrește complet în tenorit negru (CuO)." },
        ClassicSynth { slug: "mno_o2_mn3o4", name_en: "Manganese(II) oxide oxidation to hausmannite", name_ro: "Oxidarea oxidului de mangan(II) la hausmanit", r1: ("MnO", "s"), r2: ("O2", "g"), prod: ("Mn3O4", "s"), rev: false, cond_en: "900-1000 C, air/O2", cond_ro: "900-1000 C, aer/O2", obs_en: "Olive-green MnO oxidizes into brownish-black spinel Mn3O4.", obs_ro: "MnO verde-măsliniu se oxidează în spinel brun-negru Mn3O4." },
        ClassicSynth { slug: "mno_o2_mn2o3", name_en: "Manganese(II) oxide oxidation to manganese(III) oxide", name_ro: "Oxidarea oxidului de mangan(II) la oxid de mangan(III)", r1: ("MnO", "s"), r2: ("O2", "g"), prod: ("Mn2O3", "s"), rev: false, cond_en: "550-750 C, air/O2", cond_ro: "550-750 C, aer/O2", obs_en: "Green MnO converts into black bixbyite Mn2O3 powder.", obs_ro: "MnO verde se transformă în pulbere neagră de Mn2O3." },
        ClassicSynth { slug: "coo_o2", name_en: "Cobalt(II) oxide oxidation to cobalt(II,III) oxide", name_ro: "Oxidarea oxidului de cobalt(II) la oxid de cobalt(II,III)", r1: ("CoO", "s"), r2: ("O2", "g"), prod: ("Co3O4", "s"), rev: true, cond_en: "500-750 C, air", cond_ro: "500-750 C, aer", obs_en: "Olive-green CoO takes up oxygen turning jet-black spinel Co3O4.", obs_ro: "CoO verde-măsliniu fixează oxigen devenind spinel negru Co3O4." },
        ClassicSynth { slug: "pbo_o2", name_en: "Lead(II) oxide oxidation to red lead (minium)", name_ro: "Oxidarea oxidului de plumb(II) la miniu de plumb", r1: ("PbO", "s"), r2: ("O2", "g"), prod: ("Pb3O4", "s"), rev: true, cond_en: "450-480 C, air roasting", cond_ro: "450-480 C, prăjire în aer", obs_en: "Yellow litharge transforms into bright orange-red minium pigment.", obs_ro: "Litarga galbenă se transformă în pigment roșu-portocaliu aprins (miniu)." },
        ClassicSynth { slug: "sno_o2", name_en: "Tin(II) oxide oxidation to tin(IV) oxide", name_ro: "Oxidarea oxidului de staniu(II) la dioxid de staniu", r1: ("SnO", "s"), r2: ("O2", "g"), prod: ("SnO2", "s"), rev: false, cond_en: "300-600 C, air", cond_ro: "300-600 C, aer", obs_en: "Blue-black SnO glows and oxidizes to white refractory SnO2.", obs_ro: "SnO albastru-negru devine incandescent și se oxidează în SnO2 alb." },
        ClassicSynth { slug: "ti2o3_o2", name_en: "Titanium(III) oxide oxidation to rutile TiO2", name_ro: "Oxidarea oxidului de titan(III) la rutil TiO2", r1: ("Ti2O3", "s"), r2: ("O2", "g"), prod: ("TiO2", "s"), rev: false, cond_en: "500-800 C, air/O2", cond_ro: "500-800 C, aer/O2", obs_en: "Dark-violet Ti2O3 oxidizes cleanly into brilliant white TiO2.", obs_ro: "Ti2O3 violet închis se oxidează curat în TiO2 alb strălucitor." },
        ClassicSynth { slug: "v2o3_o2", name_en: "Vanadium(III) oxide oxidation to vanadium(V) oxide", name_ro: "Oxidarea oxidului de vanadiu(III) la pentoxid de vanadiu", r1: ("V2O3", "s"), r2: ("O2", "g"), prod: ("V2O5", "s"), rev: false, cond_en: "400-600 C, air/O2", cond_ro: "400-600 C, aer/O2", obs_en: "Black V2O3 oxidizes exothermically into orange-yellow V2O5.", obs_ro: "V2O3 negru se oxidează exoterm în V2O5 galben-portocaliu." },
        ClassicSynth { slug: "vo2_o2", name_en: "Vanadium(IV) oxide oxidation to vanadium(V) oxide", name_ro: "Oxidarea dioxidului de vanadiu la pentoxid de vanadiu", r1: ("VO2", "s"), r2: ("O2", "g"), prod: ("V2O5", "s"), rev: false, cond_en: "450-650 C, air", cond_ro: "450-650 C, aer", obs_en: "Dark-blue VO2 turns into bright yellow-orange V2O5.", obs_ro: "VO2 albastru închis trece în V2O5 galben-portocaliu aprins." },
        ClassicSynth { slug: "moo2_o2", name_en: "Molybdenum(IV) oxide oxidation to MoO3", name_ro: "Oxidarea dioxidului de molibden la MoO3", r1: ("MoO2", "s"), r2: ("O2", "g"), prod: ("MoO3", "s"), rev: false, cond_en: "500-650 C, air", cond_ro: "500-650 C, aer", obs_en: "Violet-brown MoO2 oxidizes to pale-yellow volatile MoO3.", obs_ro: "MoO2 brun-violet se oxidează în MoO3 galben pal volatil." },
        ClassicSynth { slug: "wo2_o2", name_en: "Tungsten(IV) oxide oxidation to WO3", name_ro: "Oxidarea dioxidului de wolfram la WO3", r1: ("WO2", "s"), r2: ("O2", "g"), prod: ("WO3", "s"), rev: false, cond_en: "550-750 C, air", cond_ro: "550-750 C, aer", obs_en: "Bronze-brown WO2 oxidizes into canary-yellow WO3 powder.", obs_ro: "WO2 brun-bronz se oxidează în pulbere galben-canar de WO3." },
        ClassicSynth { slug: "ce2o3_o2", name_en: "Cerium(III) oxide oxidation to ceria (CeO2)", name_ro: "Oxidarea oxidului de ceriu(III) la dioxid de ceriu (CeO2)", r1: ("Ce2O3", "s"), r2: ("O2", "g"), prod: ("CeO2", "s"), rev: false, cond_en: "200-400 C, air (catalytic oxygen storage)", cond_ro: "200-400 C, aer (stocare catalitică de oxigen)", obs_en: "Gold-yellow Ce2O3 rapidly absorbs O2 turning pale-yellow CeO2.", obs_ro: "Ce2O3 galben-auriu absoarbe rapid O2 devenind CeO2 galben pal." },
        ClassicSynth { slug: "uo2_o2", name_en: "Uranium(IV) oxide oxidation to U3O8", name_ro: "Oxidarea dioxidului de uraniu la U3O8", r1: ("UO2", "s"), r2: ("O2", "g"), prod: ("U3O8", "s"), rev: false, cond_en: "400-600 C, air", cond_ro: "400-600 C, aer", obs_en: "Brown-black UO2 oxidizes with swelling into olive-black U3O8.", obs_ro: "UO2 brun-negru se oxidează cu umflare în U3O8 negru-măsliniu." },
        ClassicSynth { slug: "bao_o2", name_en: "Barium oxide oxidation to barium peroxide (Brin process)", name_ro: "Oxidarea oxidului de bariu la peroxid de bariu (procedeul Brin)", r1: ("BaO", "s"), r2: ("O2", "g"), prod: ("BaO2", "s"), rev: true, cond_en: "500-550 C, pressurized air", cond_ro: "500-550 C, aer sub presiune", obs_en: "Reversible oxygen capture forming grayish-white BaO2.", obs_ro: "Captare reversibilă de oxigen formând BaO2 alb-cenușiu." },
        ClassicSynth { slug: "na2o_o2", name_en: "Sodium oxide oxidation to sodium peroxide", name_ro: "Oxidarea oxidului de sodiu la peroxid de sodiu", r1: ("Na2O", "s"), r2: ("O2", "g"), prod: ("Na2O2", "s"), rev: false, cond_en: "250-350 C, dry O2", cond_ro: "250-350 C, O2 uscat", obs_en: "White Na2O absorbs oxygen converting to pale-yellow Na2O2.", obs_ro: "Na2O alb absoarbe oxigen transformându-se în Na2O2 galben pal." },
        ClassicSynth { slug: "na2so3_s", name_en: "Sodium sulfite + Sulfur (thiosulfate synthesis)", name_ro: "Sulfit de sodiu + Sulf (sinteza tiosulfatului)", r1: ("Na2SO3", "aq"), r2: ("S", "s"), prod: ("Na2S2O3", "aq"), rev: false, cond_en: "100 C, boiling aqueous suspension", cond_ro: "100 C, suspensie apoasă la fierbere", obs_en: "Yellow sulfur dissolves gradually yielding clear colorless Na2S2O3(aq).", obs_ro: "Sulful galben se dizolvă treptat producând Na2S2O3(aq) limpede incolor." },
        ClassicSynth { slug: "k2so3_s", name_en: "Potassium sulfite + Sulfur (potassium thiosulfate)", name_ro: "Sulfit de potasiu + Sulf (tiosulfat de potasiu)", r1: ("K2SO3", "aq"), r2: ("S", "s"), prod: ("K2S2O3", "aq"), rev: false, cond_en: "100 C, aqueous reflux", cond_ro: "100 C, reflux apos", obs_en: "Sulfur reacts with boiling sulfite solution forming K2S2O3(aq).", obs_ro: "Sulful reacționează cu soluția fierbinte de sulfit formând K2S2O3(aq)." },
        ClassicSynth { slug: "na2so3_o2", name_en: "Sodium sulfite air oxidation to sodium sulfate", name_ro: "Oxidarea sulfitului de sodiu la sulfat de sodiu", r1: ("Na2SO3", "aq"), r2: ("O2", "g"), prod: ("Na2SO4", "aq"), rev: false, cond_en: "Room temp, aerated water (oxygen scavenger)", cond_ro: "Temp. camerei, apă aerată (captator de O2)", obs_en: "Dissolved oxygen is cleanly scavenged oxidizing sulfite to sulfate.", obs_ro: "Oxigenul dizolvat este captat curat oxidând sulfitul la sulfat." },
        ClassicSynth { slug: "k2so3_o2", name_en: "Potassium sulfite oxidation to potassium sulfate", name_ro: "Oxidarea sulfitului de potasiu la sulfat de potasiu", r1: ("K2SO3", "aq"), r2: ("O2", "g"), prod: ("K2SO4", "aq"), rev: false, cond_en: "Room temp, aqueous air exposure", cond_ro: "Temp. camerei, expunere apoasă la aer", obs_en: "Slow clean oxidation of aqueous sulfite into neutral K2SO4(aq).", obs_ro: "Oxidare lentă și curată a sulfitului apos în K2SO4(aq) neutru." },
        ClassicSynth { slug: "caso3_o2", name_en: "Calcium sulfite forced oxidation to gypsum/anhydrite", name_ro: "Oxidarea forțată a sulfitului de calciu la sulfat de calciu", r1: ("CaSO3", "s"), r2: ("O2", "g"), prod: ("CaSO4", "s"), rev: false, cond_en: "50-70 C, aerated FGD scrubber slurry", cond_ro: "50-70 C, suspensie aerată de desulfurare", obs_en: "Flue-gas desulfurization sulfite oxidizes into white solid CaSO4.", obs_ro: "Sulfitul din desulfurare se oxidează în CaSO4 solid alb." },
        ClassicSynth { slug: "nacn_s", name_en: "Sodium cyanide + Sulfur (sodium thiocyanate)", name_ro: "Cianură de sodiu + Sulf (tiocianat de sodiu)", r1: ("NaCN", "s"), r2: ("S", "s"), prod: ("NaSCN", "s"), rev: false, cond_en: "150-200 C, fusion or boiling aq", cond_ro: "150-200 C, topire sau apos la fierbere", obs_en: "Sulfur inserts cleanly forming colorless crystalline NaSCN.", obs_ro: "Sulful se inseră curat formând NaSCN cristalin incolor." },
        ClassicSynth { slug: "kcn_s", name_en: "Potassium cyanide + Sulfur (potassium thiocyanate)", name_ro: "Cianură de potasiu + Sulf (tiocianat de potasiu)", r1: ("KCN", "s"), r2: ("S", "s"), prod: ("KSCN", "s"), rev: false, cond_en: "150-200 C, fusion", cond_ro: "150-200 C, topire", obs_en: "Sulfur fuses with KCN producing white deliquescent KSCN.", obs_ro: "Sulful se topește cu KCN producând KSCN alb delicvescent." },
        ClassicSynth { slug: "kcn_o2", name_en: "Potassium cyanide oxidation to potassium cyanate", name_ro: "Oxidarea cianurii de potasiu la cianat de potasiu", r1: ("KCN", "s"), r2: ("O2", "g"), prod: ("KOCN", "s"), rev: false, cond_en: "450-550 C, controlled air", cond_ro: "450-550 C, aer controlat", obs_en: "Molten KCN oxidizes cleanly to white crystalline KOCN.", obs_ro: "KCN topit se oxidează curat în KOCN alb cristalin." },
        // Fluoro/chloro-complex double salts, borohydrides, polyhalides, carbonyls, Lewis adducts
        ClassicSynth { slug: "libf4", name_en: "Lithium fluoride + Boron trifluoride (LiBF4)", name_ro: "Fluorură de litiu + Trifluorură de bor (LiBF4)", r1: ("LiF", "s"), r2: ("BF3", "g"), prod: ("LiBF4", "s"), rev: true, cond_en: "Room temp to 100 C, anhydrous", cond_ro: "Temp. camerei la 100 C, anhidru", obs_en: "BF3 gas is absorbed by LiF forming white battery-electrolyte LiBF4.", obs_ro: "BF3 gazos este absorbit de LiF formând electrolitul alb LiBF4." },
        ClassicSynth { slug: "nabf4", name_en: "Sodium fluoride + Boron trifluoride (NaBF4)", name_ro: "Fluorură de sodiu + Trifluorură de bor (NaBF4)", r1: ("NaF", "s"), r2: ("BF3", "g"), prod: ("NaBF4", "s"), rev: true, cond_en: "100-200 C, dry BF3", cond_ro: "100-200 C, BF3 uscat", obs_en: "Lewis acid-base addition produces white crystalline NaBF4.", obs_ro: "Adiția acid-bază Lewis produce NaBF4 alb cristalin." },
        ClassicSynth { slug: "kbf4", name_en: "Potassium fluoride + Boron trifluoride (KBF4)", name_ro: "Fluorură de potasiu + Trifluorură de bor (KBF4)", r1: ("KF", "s"), r2: ("BF3", "g"), prod: ("KBF4", "s"), rev: true, cond_en: "100-200 C, dry BF3", cond_ro: "100-200 C, BF3 uscat", obs_en: "Forms sparingly soluble white crystalline potassium tetrafluoroborate.", obs_ro: "Formează tetrafluoroborat de potasiu alb cristalin puțin solubil." },
        ClassicSynth { slug: "na2sif6", name_en: "Sodium fluoride + Silicon tetrafluoride (Na2SiF6)", name_ro: "Fluorură de sodiu + Tetrafluorură de siliciu (Na2SiF6)", r1: ("NaF", "s"), r2: ("SiF4", "g"), prod: ("Na2SiF6", "s"), rev: true, cond_en: "150-250 C, dry SiF4", cond_ro: "150-250 C, SiF4 uscat", obs_en: "Captures SiF4 gas forming white hexagonal sodium hexafluorosilicate.", obs_ro: "Captează SiF4 gazos formând hexafluorosilicat de sodiu alb hexagonal." },
        ClassicSynth { slug: "k2sif6", name_en: "Potassium fluoride + Silicon tetrafluoride (K2SiF6)", name_ro: "Fluorură de potasiu + Tetrafluorură de siliciu (K2SiF6)", r1: ("KF", "s"), r2: ("SiF4", "g"), prod: ("K2SiF6", "s"), rev: true, cond_en: "150-250 C, dry SiF4", cond_ro: "150-250 C, SiF4 uscat", obs_en: "Yields fine white crystalline potassium hexafluorosilicate.", obs_ro: "Produce hexafluorosilicat de potasiu alb cristalin fin." },
        ClassicSynth { slug: "cryolite", name_en: "Sodium fluoride + Aluminum fluoride (synthetic cryolite)", name_ro: "Fluorură de sodiu + Fluorură de aluminiu (criolit sintetic)", r1: ("NaF", "s"), r2: ("AlF3", "s"), prod: ("Na3AlF6", "s"), rev: false, cond_en: "900-1000 C, dry fusion", cond_ro: "900-1000 C, topire uscată", obs_en: "Forms colorless low-index cryolite flux for Hall-Heroult smelting.", obs_ro: "Formează criolit incolor, fondant pentru electroliza aluminei." },
        ClassicSynth { slug: "k3alf6", name_en: "Potassium fluoride + Aluminum fluoride (K3AlF6)", name_ro: "Fluorură de potasiu + Fluorură de aluminiu (K3AlF6)", r1: ("KF", "s"), r2: ("AlF3", "s"), prod: ("K3AlF6", "s"), rev: false, cond_en: "850-950 C, fusion", cond_ro: "850-950 C, topire", obs_en: "Produces white crystalline potassium cryolite flux.", obs_ro: "Produce fondant alb cristalin de criolit potasic." },
        ClassicSynth { slug: "lipf6", name_en: "Lithium fluoride + Phosphorus pentafluoride (LiPF6)", name_ro: "Fluorură de litiu + Pentafluorură de fosfor (LiPF6)", r1: ("LiF", "s"), r2: ("PF5", "g"), prod: ("LiPF6", "s"), rev: true, cond_en: "Anhydrous HF medium, -20 to 25 C", cond_ro: "Mediu HF anhidru, -20 la 25 C", obs_en: "Synthesizes white crystalline lithium-ion battery electrolyte LiPF6.", obs_ro: "Sintetizează electrolitul alb cristalin LiPF6 pentru baterii litiu-ion." },
        ClassicSynth { slug: "kpf6", name_en: "Potassium fluoride + Phosphorus pentafluoride (KPF6)", name_ro: "Fluorură de potasiu + Pentafluorură de fosfor (KPF6)", r1: ("KF", "s"), r2: ("PF5", "g"), prod: ("KPF6", "s"), rev: true, cond_en: "Dry PF5 gas addition", cond_ro: "Adiție de PF5 gazos uscat", obs_en: "Yields white non-coordinating salt potassium hexafluorophosphate.", obs_ro: "Produce sarea albă necoordinantă hexafluorofosfat de potasiu." },
        ClassicSynth { slug: "ksbf6", name_en: "Potassium fluoride + Antimony(V) fluoride (KSbF6)", name_ro: "Fluorură de potasiu + Pentafluorură de stibiu (KSbF6)", r1: ("KF", "s"), r2: ("SbF5", "l"), prod: ("KSbF6", "s"), rev: false, cond_en: "Anhydrous fluorination reactor", cond_ro: "Reactor anhidru de fluorurare", obs_en: "Forms white crystalline potassium hexafluoroantimonate.", obs_ro: "Formează hexafluoroantimoniat de potasiu alb cristalin." },
        ClassicSynth { slug: "naalcl4", name_en: "Sodium chloride + Aluminum chloride (NaAlCl4)", name_ro: "Clorură de sodiu + Clorură de aluminiu (NaAlCl4)", r1: ("NaCl", "s"), r2: ("AlCl3", "s"), prod: ("NaAlCl4", "s"), rev: false, cond_en: "160-200 C, anhydrous melt", cond_ro: "160-200 C, topitură anhidră", obs_en: "Forms low-melting colorless molten-salt chloroaluminate.", obs_ro: "Formează cloroaluminat incolor cu punct de topire scăzut." },
        ClassicSynth { slug: "kalcl4", name_en: "Potassium chloride + Aluminum chloride (KAlCl4)", name_ro: "Clorură de potasiu + Clorură de aluminiu (KAlCl4)", r1: ("KCl", "s"), r2: ("AlCl3", "s"), prod: ("KAlCl4", "s"), rev: false, cond_en: "250-300 C, anhydrous fusion", cond_ro: "250-300 C, topire anhidră", obs_en: "Yields white crystalline potassium tetrachloroaluminate.", obs_ro: "Produce tetracloroaluminat de potasiu alb cristalin." },
        ClassicSynth { slug: "k2ptcl6", name_en: "Potassium chloride + Platinum(IV) chloride (K2PtCl6)", name_ro: "Clorură de potasiu + Tetraclorură de platină (K2PtCl6)", r1: ("KCl", "aq"), r2: ("PtCl4", "aq"), prod: ("K2PtCl6", "s"), rev: false, cond_en: "Room temp, aqueous", cond_ro: "Temperatura camerei, apos", obs_en: "Precipitates bright-yellow octahedral potassium hexachloroplatinate.", obs_ro: "Precipită hexacloroplatinat de potasiu octaedric galben intens." },
        ClassicSynth { slug: "k2sncl6", name_en: "Potassium chloride + Tin(IV) chloride (K2SnCl6)", name_ro: "Clorură de potasiu + Tetraclorură de staniu (K2SnCl6)", r1: ("KCl", "aq"), r2: ("SnCl4", "l"), prod: ("K2SnCl6", "s"), rev: false, cond_en: "Acidic aqueous solution", cond_ro: "Soluție apoasă acidă", obs_en: "Deposits white cubic potassium hexachlorostannate crystals.", obs_ro: "Depune cristale cubice albe de hexaclorostanat de potasiu." },
        ClassicSynth { slug: "libh4", name_en: "Lithium hydride + Diborane (lithium borohydride)", name_ro: "Hidrură de litiu + Diboran (borohidrură de litiu)", r1: ("LiH", "s"), r2: ("B2H6", "g"), prod: ("LiBH4", "s"), rev: false, cond_en: "Diethyl ether, dry N2", cond_ro: "Eter dietilic, N2 uscat", obs_en: "Forms white hygroscopic reducing solid lithium borohydride.", obs_ro: "Formează solidul alb higroscopic reducător borohidrură de litiu." },
        ClassicSynth { slug: "nabh4", name_en: "Sodium hydride + Diborane (sodium borohydride)", name_ro: "Hidrură de sodiu + Diboran (borohidrură de sodiu)", r1: ("NaH", "s"), r2: ("B2H6", "g"), prod: ("NaBH4", "s"), rev: false, cond_en: "Dry diglyme, inert N2", cond_ro: "Diglim uscat, N2 inert", obs_en: "Yields white crystalline selective reducing agent NaBH4.", obs_ro: "Produce agentul reducător selectiv alb cristalin NaBH4." },
        ClassicSynth { slug: "ki3", name_en: "Potassium iodide + Iodine (potassium triiodide)", name_ro: "Iodură de potasiu + Iod (triiodură de potasiu)", r1: ("KI", "aq"), r2: ("I2", "s"), prod: ("KI3", "aq"), rev: true, cond_en: "Room temp, aqueous (Lugol's solution)", cond_ro: "Temp. camerei, apos (soluție Lugol)", obs_en: "Dark iodine dissolves rapidly in KI(aq) forming deep brown-red KI3.", obs_ro: "Iodul închis se dizolvă rapid în KI(aq) formând KI3 roșu-brun intens." },
        ClassicSynth { slug: "csi3", name_en: "Cesium iodide + Iodine (cesium triiodide)", name_ro: "Iodură de cesiu + Iod (triiodură de cesiu)", r1: ("CsI", "s"), r2: ("I2", "s"), prod: ("CsI3", "s"), rev: true, cond_en: "Warm aqueous crystallization", cond_ro: "Cristalizare apoasă caldă", obs_en: "Stabilizes dark metallic-black crystalline cesium triiodide.", obs_ro: "Stabilizează cristale negre metalice de triiodură de cesiu." },
        ClassicSynth { slug: "crco6", name_en: "Chromium + Carbon monoxide (chromium hexacarbonyl)", name_ro: "Crom + Monoxid de carbon (hexacarbonil de crom)", r1: ("Cr", "s"), r2: ("CO", "g"), prod: ("Cr(CO)6", "s"), rev: true, cond_en: "High CO pressure, reductive carbonylation", cond_ro: "Presiune înaltă de CO, carbonilare reductivă", obs_en: "Yields volatile colorless sublimable octahedral Cr(CO)6 crystals.", obs_ro: "Produce cristale octaedrice incolore volatile sublimabile de Cr(CO)6." },
        ClassicSynth { slug: "moco6", name_en: "Molybdenum + Carbon monoxide (molybdenum hexacarbonyl)", name_ro: "Molibden + Monoxid de carbon (hexacarbonil de molibden)", r1: ("Mo", "s"), r2: ("CO", "g"), prod: ("Mo(CO)6", "s"), rev: true, cond_en: "200 C, 200 atm CO", cond_ro: "200 C, 200 atm CO", obs_en: "Forms white volatile diamagnetic Mo(CO)6 crystals.", obs_ro: "Formează cristale albe volatile diamagnetice de Mo(CO)6." },
        ClassicSynth { slug: "wco6", name_en: "Tungsten + Carbon monoxide (tungsten hexacarbonyl)", name_ro: "Wolfram + Monoxid de carbon (hexacarbonil de wolfram)", r1: ("W", "s"), r2: ("CO", "g"), prod: ("W(CO)6", "s"), rev: true, cond_en: "200-250 C, high-pressure CO", cond_ro: "200-250 C, CO la presiune înaltă", obs_en: "Yields air-stable colorless sublimable W(CO)6 crystals.", obs_ro: "Produce cristale incolore sublimabile stabile în aer de W(CO)6." },
        ClassicSynth { slug: "co2co8", name_en: "Cobalt + Carbon monoxide (dicobalt octacarbonyl)", name_ro: "Cobalt + Monoxid de carbon (octacarbonil de dicobalt)", r1: ("Co", "s"), r2: ("CO", "g"), prod: ("Co2(CO)8", "s"), rev: true, cond_en: "150 C, 100-200 atm CO", cond_ro: "150 C, 100-200 atm CO", obs_en: "Forms orange-red crystalline hydroformylation catalyst Co2(CO)8.", obs_ro: "Formează catalizatorul cristalin roșu-portocaliu de hidroformilare Co2(CO)8." },
        ClassicSynth { slug: "bf3_nh3", name_en: "Boron trifluoride + Ammonia (Lewis acid-base adduct)", name_ro: "Trifluorură de bor + Amoniac (aduct acid-bază Lewis)", r1: ("BF3", "g"), r2: ("NH3", "g"), prod: ("BF3.NH3", "s"), rev: false, cond_en: "Room temp, anhydrous gas phase", cond_ro: "Temp. camerei, fază gazoasă anhidră", obs_en: "Two colorless gases instantaneously condense a white crystalline adduct.", obs_ro: "Două gaze incolore condensează instantaneu un aduct alb cristalin." },
        ClassicSynth { slug: "alcl3_nh3", name_en: "Aluminum chloride + Ammonia (Lewis adduct)", name_ro: "Clorură de aluminiu + Amoniac (aduct Lewis)", r1: ("AlCl3", "s"), r2: ("NH3", "g"), prod: ("AlCl3.NH3", "s"), rev: false, cond_en: "Room temp to 100 C, dry NH3", cond_ro: "Temp. camerei la 100 C, NH3 uscat", obs_en: "Exothermic coordination yields white crystalline AlCl3.NH3 adduct.", obs_ro: "Coordinarea exotermă produce aductul alb cristalin AlCl3.NH3." },
        ClassicSynth { slug: "ph3_hi", name_en: "Phosphine + Hydrogen iodide (phosphonium iodide)", name_ro: "Fosfină + Acid iodhidric gazos (iodură de fosfoniu)", r1: ("PH3", "g"), r2: ("HI", "g"), prod: ("PH4I", "s"), rev: true, cond_en: "Room temp, dry inert gas", cond_ro: "Temp. camerei, gaz inert uscat", obs_en: "Deposits dazzling colorless tetragonal crystals of phosphonium iodide.", obs_ro: "Depune cristale tetragonale incolore strălucitoare de iodură de fosfoniu." },
        ClassicSynth { slug: "ph3_hbr", name_en: "Phosphine + Hydrogen bromide (phosphonium bromide)", name_ro: "Fosfină + Acid bromhidric gazos (bromură de fosfoniu)", r1: ("PH3", "g"), r2: ("HBr", "g"), prod: ("PH4Br", "s"), rev: true, cond_en: "0-20 C, anhydrous gases", cond_ro: "0-20 C, gaze anhidre", obs_en: "Gas-phase proton transfer forms white sublimable PH4Br crystals.", obs_ro: "Transferul de proton în fază gazoasă formează cristale albe sublimabile PH4Br." },
    ];

    for it in ITEMS {
        em.push(
            &format!("cls_{}", it.slug),
            it.name_en.to_owned(),
            it.name_ro.to_owned(),
            Synthesis,
            vec![s(it.r1.0, it.r1.1), s(it.r2.0, it.r2.1)],
            vec![s(it.prod.0, it.prod.1)],
            it.rev,
            it.cond_en.to_owned(),
            it.cond_ro.to_owned(),
            it.obs_en.to_owned(),
            it.obs_ro.to_owned(),
        );
    }

    // Dimerization & notable single-reactant synthesis equilibria
    em.push(
        "cls_no2_n2o4",
        "Nitrogen dioxide dimerization to dinitrogen tetroxide".to_owned(),
        "Dimerizarea dioxidului de azot în tetroxid de diazot".to_owned(),
        Synthesis,
        vec![s("NO2", "g")],
        vec![s("N2O4", "g")],
        true,
        "Cooling below 21 C shifts equilibrium right".to_owned(),
        "Răcirea sub 21 C deplasează echilibrul spre dreapta".to_owned(),
        "Deep reddish-brown paramagnetic NO2 fades dramatically to colorless diamagnetic N2O4 upon cooling.".to_owned(),
        "NO2 brun-roșcat intens paramagnetic se decolorează vizibil la N2O4 incolor diamagnetic prin răcire.".to_owned(),
    );
    em.push(
        "cls_o2_o3",
        "Ozone synthesis from oxygen (silent electric discharge)".to_owned(),
        "Sinteza ozonului din oxigen (descărcare electrică silențioasă)".to_owned(),
        Synthesis,
        vec![s("O2", "g")],
        vec![s("O3", "g")],
        true,
        "High-voltage silent electric discharge or UV (<240 nm)".to_owned(),
        "Descărcare electrică silențioasă de înaltă tensiune sau UV (<240 nm)".to_owned(),
        "Endothermic conversion yields pale-blue sharp-smelling oxidizing ozone gas.".to_owned(),
        "Conversia endotermă produce ozon gazos albastru pal, oxidant și cu miros înțepător.".to_owned(),
    );
    em.push(
        "cls_frank_caro",
        "Frank-Caro calcium cyanamide synthesis (CaC2 + N2)".to_owned(),
        "Sinteza Frank-Caro a cianamidei de calciu (CaC2 + N2)".to_owned(),
        Synthesis,
        vec![s("CaC2", "s"), s("N2", "g")],
        vec![s("CaCN2", "s"), s("C", "s")],
        false,
        "1000-1100 C, electric furnace, N2 gas".to_owned(),
        "1000-1100 C, cuptor electric, N2 gazos".to_owned(),
        "Industrial nitrogen fixation producing dark-gray nitrolime (CaCN2 + graphite).".to_owned(),
        "Fixare industrială a azotului ce produce azotat-var gri închis (CaCN2 + grafit).".to_owned(),
    );
}

// ============================================================================
// 3. THERMAL DECOMPOSITION, CALCINATION, DEHYDRATION & SULFIDE ROASTING
// ============================================================================

fn emit_carbonate_bicarbonate_decomps(em: &mut Emitter) {
    struct CarbRow {
        formula: &'static str,
        oxide: &'static str,
        name_en: &'static str,
        name_ro_gen: &'static str,
        temp: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const CARBS: &[CarbRow] = &[
        CarbRow { formula: "Li2CO3", oxide: "Li2O", name_en: "Lithium carbonate", name_ro_gen: "carbonatului de litiu", temp: "730-1300 C, inert/vacuum", obs_en: "Unlike Na2CO3/K2CO3, molten Li2CO3 evolves CO2 leaving white Li2O.", obs_ro: "Spre deosebire de Na2CO3/K2CO3, Li2CO3 topit degajă CO2 lăsând Li2O alb." },
        CarbRow { formula: "BeCO3", oxide: "BeO", name_en: "Beryllium carbonate", name_ro_gen: "carbonatului de beriliu", temp: "100-200 C", obs_en: "Thermally fragile BeCO3 readily loses CO2 leaving white BeO.", obs_ro: "BeCO3 instabil termic pierde ușor CO2 lăsând BeO alb." },
        CarbRow { formula: "SrCO3", oxide: "SrO", name_en: "Strontium carbonate (strontianite)", name_ro_gen: "carbonatului de stronțiu (stronțianită)", temp: "1100-1250 C, kiln", obs_en: "White strontianite calcines endothermically into SrO and CO2.", obs_ro: "Stronțianita albă calcinează endoterm în SrO și CO2." },
        CarbRow { formula: "BaCO3", oxide: "BaO", name_en: "Barium carbonate (witherite)", name_ro_gen: "carbonatului de bariu (witherit)", temp: "1300-1450 C, kiln", obs_en: "Requires intense heat to expel CO2 and yield refractory BaO.", obs_ro: "Necesită temperatură foarte înaltă pentru a elimina CO2 și a da BaO refractar." },
        CarbRow { formula: "MnCO3", oxide: "MnO", name_en: "Manganese(II) carbonate (rhodochrosite)", name_ro_gen: "carbonatului de mangan(II) (rodocrozit)", temp: "350-500 C, inert N2", obs_en: "Pink rhodochrosite loses CO2 turning olive-green MnO in inert gas.", obs_ro: "Rodocrozitul roz pierde CO2 devenind MnO verde-măsliniu în gaz inert." },
        CarbRow { formula: "FeCO3", oxide: "FeO", name_en: "Iron(II) carbonate (siderite)", name_ro_gen: "carbonatului de fier(II) (siderită)", temp: "450-600 C, inert atmosphere", obs_en: "Tan siderite decomposes without air giving black wustite (FeO) and CO2.", obs_ro: "Siderita ocru se descompune fără aer dând wüstită neagră (FeO) și CO2." },
        CarbRow { formula: "CoCO3", oxide: "CoO", name_en: "Cobalt(II) carbonate", name_ro_gen: "carbonatului de cobalt(II)", temp: "300-450 C, inert N2", obs_en: "Pink-violet CoCO3 evolves CO2 leaving olive-gray CoO.", obs_ro: "CoCO3 roz-violet degajă CO2 lăsând CoO gri-măsliniu." },
        CarbRow { formula: "NiCO3", oxide: "NiO", name_en: "Nickel(II) carbonate", name_ro_gen: "carbonatului de nichel(II)", temp: "300-450 C", obs_en: "Light-green powder turns dark grayish-green NiO releasing CO2.", obs_ro: "Pulberea verde deschis devine NiO gri-verzui închis degajând CO2." },
        CarbRow { formula: "CdCO3", oxide: "CdO", name_en: "Cadmium carbonate (otavite)", name_ro_gen: "carbonatului de cadmiu", temp: "350-500 C, fume hood", obs_en: "White CdCO3 darkens sharply into cinnamon-brown CdO evolving CO2.", obs_ro: "CdCO3 alb se închide net la CdO brun-scorțișoară degajând CO2." },
        CarbRow { formula: "PbCO3", oxide: "PbO", name_en: "Lead(II) carbonate (cerussite)", name_ro_gen: "carbonatului de plumb(II) (ceruzită)", temp: "315-400 C", obs_en: "Heavy white cerussite turns yellow-orange litharge (PbO) releasing CO2.", obs_ro: "Ceruzita albă grea devine litargă galben-portocalie (PbO) cu degajare de CO2." },
        CarbRow { formula: "Ag2CO3", oxide: "Ag2O", name_en: "Silver carbonate (stage 1)", name_ro_gen: "carbonatului de argint (etapa 1)", temp: "210-220 C, gentle heating", obs_en: "Pale-yellow Ag2CO3 loses CO2 darkening to brown-black Ag2O.", obs_ro: "Ag2CO3 galben pal pierde CO2 închizându-se la Ag2O brun-negru." },
        CarbRow { formula: "La2(CO3)3", oxide: "La2O3", name_en: "Lanthanum(III) carbonate", name_ro_gen: "carbonatului de lantan(III)", temp: "700-900 C", obs_en: "White lanthanum carbonate calcines completely into La2O3 and CO2.", obs_ro: "Carbonatul alb de lantan se calcinează complet în La2O3 și CO2." },
        CarbRow { formula: "Nd2(CO3)3", oxide: "Nd2O3", name_en: "Neodymium(III) carbonate", name_ro_gen: "carbonatului de neodim(III)", temp: "650-850 C", obs_en: "Pale-lilac powder calcines into grayish-blue Nd2O3 releasing CO2.", obs_ro: "Pulberea liliachie pal se calcinează în Nd2O3 albastru-cenușiu degajând CO2." },
        CarbRow { formula: "Sm2(CO3)3", oxide: "Sm2O3", name_en: "Samarium(III) carbonate", name_ro_gen: "carbonatului de samariu(III)", temp: "650-850 C", obs_en: "Evolves CO2 cleanly yielding creamy-white Sm2O3.", obs_ro: "Degajă curat CO2 producând Sm2O3 alb-crem." },
        CarbRow { formula: "Eu2(CO3)3", oxide: "Eu2O3", name_en: "Europium(III) carbonate", name_ro_gen: "carbonatului de europiu(III)", temp: "650-850 C", obs_en: "Calcines smoothly into pinkish-white luminescent-grade Eu2O3.", obs_ro: "Se calcinează lin în Eu2O3 alb-rozaliu de puritate optică." },
        CarbRow { formula: "Gd2(CO3)3", oxide: "Gd2O3", name_en: "Gadolinium(III) carbonate", name_ro_gen: "carbonatului de gadoliniu(III)", temp: "650-850 C", obs_en: "White carbonate loses CO2 forming dense ceramic Gd2O3.", obs_ro: "Carbonatul alb pierde CO2 formând Gd2O3 ceramic dens." },
        CarbRow { formula: "Y2(CO3)3", oxide: "Y2O3", name_en: "Yttrium(III) carbonate", name_ro_gen: "carbonatului de ytriu(III)", temp: "650-850 C", obs_en: "Calcines endothermically into fine white yttria (Y2O3) powder.", obs_ro: "Se calcinează endoterm în pulbere albă fină de ytriă (Y2O3)." },
        CarbRow { formula: "Sc2(CO3)3", oxide: "Sc2O3", name_en: "Scandium(III) carbonate", name_ro_gen: "carbonatului de scandiu(III)", temp: "600-800 C", obs_en: "Decomposes cleanly evolving CO2 and leaving white Sc2O3.", obs_ro: "Se descompune curat degajând CO2 și lăsând Sc2O3 alb." },
    ];

    for c in CARBS {
        em.push(
            &format!("thm_carb_{}", slugify(c.formula)),
            format!("{} calcination", c.name_en),
            format!("Calcinarea {}", c.name_ro_gen),
            Thermal,
            vec![s(c.formula, "s")],
            vec![s(c.oxide, "s"), s("CO2", "g")],
            false,
            c.temp.to_owned(),
            c.temp
                .replace("inert/vacuum", "inert/vid")
                .replace("inert atmosphere", "atmosferă inertă")
                .replace("inert N2", "N2 inert")
                .replace("fume hood", "nișă")
                .replace("gentle heating", "încălzire blândă")
                .replace("kiln", "cuptor"),
            c.obs_en.to_owned(),
            c.obs_ro.to_owned(),
        );
    }

    // Complete Ag2CO3 thermal decomposition, double/basic mineral carbonates & oxidative carbonate roasting
    em.push(
        "thm_carb_ag2co3_full",
        "Silver carbonate complete thermal decomposition".to_owned(),
        "Descompunerea termică completă a carbonatului de argint".to_owned(),
        Thermal,
        vec![s("Ag2CO3", "s")],
        vec![s("Ag", "s"), s("CO2", "g"), s("O2", "g")],
        false,
        "350-450 C".to_owned(),
        "350-450 C".to_owned(),
        "Yellow Ag2CO3 decomposes completely into lustrous metallic silver, CO2, and O2.".to_owned(),
        "Ag2CO3 galben se descompune complet în argint metalic lucios, CO2 și O2.".to_owned(),
    );
    em.push(
        "thm_carb_dolomite",
        "Dolomite calcination (CaMg(CO3)2)".to_owned(),
        "Calcinarea dolomitei (CaMg(CO3)2)".to_owned(),
        Thermal,
        vec![s("CaMg(CO3)2", "s")],
        vec![s("CaO", "s"), s("MgO", "s"), s("CO2", "g")],
        false,
        "750-950 C, rotary kiln".to_owned(),
        "750-950 C, cuptor rotativ".to_owned(),
        "Double carbonate loses CO2 forming white dolime (CaO + MgO) refractory.".to_owned(),
        "Carbonatul dublu elimină CO2 formând dolomită calcinată albă (CaO + MgO).".to_owned(),
    );
    em.push(
        "thm_carb_malachite",
        "Malachite thermal decomposition (basic copper carbonate)".to_owned(),
        "Descompunerea termică a malachitului (carbonat bazic de cupru)".to_owned(),
        Thermal,
        vec![s("Cu2(OH)2CO3", "s")],
        vec![s("CuO", "s"), s("CO2", "g"), s("H2O", "g")],
        false,
        "290-380 C, Bunsen flame".to_owned(),
        "290-380 C, flacără Bunsen".to_owned(),
        "Emerald-green malachite turns jet-black CuO releasing steam and CO2.".to_owned(),
        "Malachitul verde-smarald se înnegrește la CuO degajând abur și CO2.".to_owned(),
    );
    em.push(
        "thm_carb_azurite",
        "Azurite thermal decomposition".to_owned(),
        "Descompunerea termică a azuritului".to_owned(),
        Thermal,
        vec![s("Cu3(OH)2(CO3)2", "s")],
        vec![s("CuO", "s"), s("CO2", "g"), s("H2O", "g")],
        false,
        "320-400 C".to_owned(),
        "320-400 C".to_owned(),
        "Deep azure-blue mineral darkens to black CuO with CO2 and water vapor.".to_owned(),
        "Mineralul albastru-azur intens se înnegrește la CuO cu degajare de CO2 și abur.".to_owned(),
    );
    em.push(
        "thm_carb_whitelead",
        "Hydrocerussite (white lead) calcination".to_owned(),
        "Calcinarea hidroceruzitei (alb de plumb)".to_owned(),
        Thermal,
        vec![s("Pb3(OH)2(CO3)2", "s")],
        vec![s("PbO", "s"), s("CO2", "g"), s("H2O", "g")],
        false,
        "300-420 C".to_owned(),
        "300-420 C".to_owned(),
        "White basic lead carbonate loses water and CO2 yielding yellow PbO.".to_owned(),
        "Carbonatul bazic alb de plumb pierde apă și CO2 producând PbO galben.".to_owned(),
    );
    em.push(
        "thm_carb_hydrozincite",
        "Hydrozincite thermal decomposition".to_owned(),
        "Descompunerea termică a hidrozincitului".to_owned(),
        Thermal,
        vec![s("Zn5(OH)6(CO3)2", "s")],
        vec![s("ZnO", "s"), s("CO2", "g"), s("H2O", "g")],
        false,
        "250-350 C".to_owned(),
        "250-350 C".to_owned(),
        "White basic zinc carbonate calcines into high-surface-area white ZnO.".to_owned(),
        "Carbonatul bazic alb de zinc calcinează în ZnO alb cu suprafață specifică mare.".to_owned(),
    );
    em.push(
        "thm_carb_hydromagnesite",
        "Hydromagnesite thermal decomposition".to_owned(),
        "Descompunerea termică a hidromagnezitului".to_owned(),
        Thermal,
        vec![s("Mg5(OH)2(CO3)4", "s")],
        vec![s("MgO", "s"), s("CO2", "g"), s("H2O", "g")],
        false,
        "350-550 C".to_owned(),
        "350-550 C".to_owned(),
        "Flame-retardant basic magnesium carbonate absorbs heat releasing steam and CO2.".to_owned(),
        "Carbonatul bazic ignifug de magneziu absoarbe căldură degajând abur și CO2.".to_owned(),
    );
    em.push(
        "thm_carb_siderite_air",
        "Siderite oxidative roasting in air (FeCO3 + O2)".to_owned(),
        "Prăjirea oxidativă a sideritei în aer (FeCO3 + O2)".to_owned(),
        Thermal,
        vec![s("FeCO3", "s"), s("O2", "g")],
        vec![s("Fe2O3", "s"), s("CO2", "g")],
        false,
        "550-750 C, air roasting".to_owned(),
        "550-750 C, prăjire în aer".to_owned(),
        "Iron carbonate ore roasts in air to porous brick-red hematite and CO2.".to_owned(),
        "Minereul de carbonat de fier se prăjește în aer în hematită poroasă roșie și CO2.".to_owned(),
    );
    em.push(
        "thm_carb_rhodochrosite_air",
        "Rhodochrosite oxidative roasting in air (MnCO3 + O2)".to_owned(),
        "Prăjirea oxidativă a rodocrozitului în aer (MnCO3 + O2)".to_owned(),
        Thermal,
        vec![s("MnCO3", "s"), s("O2", "g")],
        vec![s("Mn3O4", "s"), s("CO2", "g")],
        false,
        "700-900 C, air".to_owned(),
        "700-900 C, aer".to_owned(),
        "Pink MnCO3 roasts in air into brownish-black hausmannite (Mn3O4) and CO2.".to_owned(),
        "MnCO3 roz se prăjește în aer în hausmanit brun-negru (Mn3O4) și CO2.".to_owned(),
    );

    // Bicarbonates
    struct BicarbRow {
        formula: &'static str,
        ph: &'static str,
        carb: &'static str,
        name_en: &'static str,
        name_ro_gen: &'static str,
        cond_en: &'static str,
        cond_ro: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const BICARBS: &[BicarbRow] = &[
        BicarbRow { formula: "RbHCO3", ph: "s", carb: "Rb2CO3", name_en: "Rubidium bicarbonate", name_ro_gen: "bicarbonatului de rubidiu", cond_en: "175-220 C", cond_ro: "175-220 C", obs_en: "White crystals evolve steam and CO2 leaving hygroscopic Rb2CO3.", obs_ro: "Cristalele albe degajă abur și CO2 lăsând Rb2CO3 higroscopic." },
        BicarbRow { formula: "CsHCO3", ph: "s", carb: "Cs2CO3", name_en: "Cesium bicarbonate", name_ro_gen: "bicarbonatului de cesiu", cond_en: "175-220 C", cond_ro: "175-220 C", obs_en: "Cleanly loses water vapor and CO2 forming anhydrous Cs2CO3.", obs_ro: "Pierde curat vapori de apă și CO2 formând Cs2CO3 anhidru." },
        BicarbRow { formula: "Ca(HCO3)2", ph: "aq", carb: "CaCO3", name_en: "Calcium bicarbonate (temporary hardness / limescale)", name_ro_gen: "bicarbonatului de calciu (depunere de calcar)", cond_en: "60-100 C, boiling hard water", cond_ro: "60-100 C, fierberea apei dure", obs_en: "Boiling hard water expels CO2 and precipitates white CaCO3 scale.", obs_ro: "Fierberea apei dure elimină CO2 și precipită crustă albă de calcar CaCO3." },
        BicarbRow { formula: "Mg(HCO3)2", ph: "aq", carb: "MgCO3", name_en: "Magnesium bicarbonate (temporary water hardness)", name_ro_gen: "bicarbonatului de magneziu (duritate temporară)", cond_en: "70-100 C, boiling aqueous solution", cond_ro: "70-100 C, fierbere soluție apoasă", obs_en: "Heated solution clouds white as insoluble MgCO3 settles and CO2 escapes.", obs_ro: "Soluția încălzită se tulbură alb prin depunerea MgCO3 și degajarea CO2." },
        BicarbRow { formula: "Sr(HCO3)2", ph: "aq", carb: "SrCO3", name_en: "Strontium bicarbonate", name_ro_gen: "bicarbonatului de stronțiu", cond_en: "70-100 C, warming aqueous solution", cond_ro: "70-100 C, încălzire soluție apoasă", obs_en: "Evolving CO2 drives precipitation of white crystalline SrCO3.", obs_ro: "Degajarea CO2 determină precipitarea SrCO3 alb cristalin." },
        BicarbRow { formula: "Ba(HCO3)2", ph: "aq", carb: "BaCO3", name_en: "Barium bicarbonate", name_ro_gen: "bicarbonatului de bariu", cond_en: "70-100 C, boiling aqueous solution", cond_ro: "70-100 C, fierbere soluție apoasă", obs_en: "Heating precipitates heavy white BaCO3 while CO2 bubbles escape.", obs_ro: "Încălzirea precipită BaCO3 alb greu pe măsură ce se degajă bule de CO2." },
        BicarbRow { formula: "Fe(HCO3)2", ph: "aq", carb: "FeCO3", name_en: "Iron(II) bicarbonate", name_ro_gen: "bicarbonatului de fier(II)", cond_en: "60-90 C, deaerated water", cond_ro: "60-90 C, apă dezaerată", obs_en: "Loses dissolved CO2 depositing pale siderite (FeCO3) from spring water.", obs_ro: "Pierde CO2 dizolvat depunând siderită palidă (FeCO3) din ape minerale." },
        BicarbRow { formula: "Mn(HCO3)2", ph: "aq", carb: "MnCO3", name_en: "Manganese(II) bicarbonate", name_ro_gen: "bicarbonatului de mangan(II)", cond_en: "60-90 C, warming solution", cond_ro: "60-90 C, încălzirea soluției", obs_en: "Outgassing CO2 precipitates pale-pink MnCO3.", obs_ro: "Eliminarea CO2 precipită MnCO3 roz pal." },
    ];

    for b in BICARBS {
        let h2o_ph = if b.ph == "aq" { "l" } else { "g" };
        em.push(
            &format!("thm_bicarb_{}", slugify(b.formula)),
            format!("{} thermal decomposition", b.name_en),
            format!("Descompunerea termică a {}", b.name_ro_gen),
            Thermal,
            vec![s(b.formula, b.ph)],
            vec![s(b.carb, "s"), s("H2O", h2o_ph), s("CO2", "g")],
            false,
            b.cond_en.to_owned(),
            b.cond_ro.to_owned(),
            b.obs_en.to_owned(),
            b.obs_ro.to_owned(),
        );
    }

    em.push(
        "thm_bicarb_nh4hco3",
        "Ammonium bicarbonate thermal decomposition (baker's ammonia)".to_owned(),
        "Descompunerea termică a bicarbonatului de amoniu".to_owned(),
        Thermal,
        vec![s("NH4HCO3", "s")],
        vec![s("NH3", "g"), s("H2O", "g"), s("CO2", "g")],
        false,
        "40-65 C, gentle heating".to_owned(),
        "40-65 C, încălzire blândă".to_owned(),
        "White salt volatilizes completely leaving zero residue while evolving pungent NH3, steam, and CO2.".to_owned(),
        "Sarea albă se volatilizează complet fără reziduu, degajând NH3 înțepător, abur și CO2.".to_owned(),
    );
}

fn emit_hydroxide_oxoacid_dehydrations(em: &mut Emitter) {
    struct HydRow {
        formula: &'static str,
        oxide: &'static str,
        name_en: &'static str,
        name_ro_gen: &'static str,
        temp: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const HYDROXIDES: &[HydRow] = &[
        HydRow { formula: "LiOH", oxide: "Li2O", name_en: "Lithium hydroxide", name_ro_gen: "hidroxidului de litiu", temp: "470-800 C, dry inert stream", obs_en: "Unique among alkali hydroxides, LiOH dehydrates cleanly into white Li2O.", obs_ro: "Unic printre hidroxizii alcalini, LiOH se deshidratează curat în Li2O alb." },
        HydRow { formula: "Be(OH)2", oxide: "BeO", name_en: "Beryllium hydroxide", name_ro_gen: "hidroxidului de beriliu", temp: "350-500 C", obs_en: "White gelatinous hydroxide loses steam forming refractory BeO.", obs_ro: "Hidroxidul alb gelatinos elimină abur formând BeO refractar." },
        HydRow { formula: "Ca(OH)2", oxide: "CaO", name_en: "Calcium hydroxide (slaked lime)", name_ro_gen: "hidroxidului de calciu (var stins)", temp: "510-580 C", obs_en: "Reverses slaking, expelling steam to regenerate white quicklime (CaO).", obs_ro: "Inversează stingerea varului, eliminând abur și regenerând varul nestins (CaO)." },
        HydRow { formula: "Sr(OH)2", oxide: "SrO", name_en: "Strontium hydroxide", name_ro_gen: "hidroxidului de stronțiu", temp: "700-850 C", obs_en: "Dehydrates endothermically leaving white basic SrO.", obs_ro: "Se deshidratează endoterm lăsând SrO alb bazic." },
        HydRow { formula: "Ba(OH)2", oxide: "BaO", name_en: "Barium hydroxide", name_ro_gen: "hidroxidului de bariu", temp: "800-1000 C", obs_en: "Molten Ba(OH)2 loses water vapor at red heat giving refractory BaO.", obs_ro: "Ba(OH)2 topit elimină vapori de apă la incandescență dând BaO refractar." },
        HydRow { formula: "Mn(OH)2", oxide: "MnO", name_en: "Manganese(II) hydroxide", name_ro_gen: "hidroxidului de mangan(II)", temp: "200-350 C, inert N2", obs_en: "White-pink precipitate dehydrates in inert gas to olive-green MnO.", obs_ro: "Precipitatul alb-roz se deshidratează în gaz inert la MnO verde-măsliniu." },
        HydRow { formula: "Fe(OH)2", oxide: "FeO", name_en: "Iron(II) hydroxide", name_ro_gen: "hidroxidului de fier(II)", temp: "200-350 C, strictly oxygen-free", obs_en: "Pale-green gel dehydrates under N2 into black pyrophoric FeO.", obs_ro: "Gelul verde pal se deshidratează sub N2 în FeO negru piroforic." },
        HydRow { formula: "Co(OH)2", oxide: "CoO", name_en: "Cobalt(II) hydroxide", name_ro_gen: "hidroxidului de cobalt(II)", temp: "170-300 C, inert N2", obs_en: "Rose-pink hydroxide loses water forming olive-green CoO.", obs_ro: "Hidroxidul roz pierde apă formând CoO verde-măsliniu." },
        HydRow { formula: "Ni(OH)2", oxide: "NiO", name_en: "Nickel(II) hydroxide", name_ro_gen: "hidroxidului de nichel(II)", temp: "230-350 C", obs_en: "Apple-green powder converts cleanly to gray-green crystalline NiO.", obs_ro: "Pulberea verde-măr se transformă curat în NiO cristalin gri-verzui." },
        HydRow { formula: "Zn(OH)2", oxide: "ZnO", name_en: "Zinc hydroxide", name_ro_gen: "hidroxidului de zinc", temp: "125-200 C", obs_en: "White flocculent Zn(OH)2 dehydrates readily into fine ZnO powder.", obs_ro: "Zn(OH)2 alb floculent se deshidratează ușor în pulbere fină de ZnO." },
        HydRow { formula: "Cd(OH)2", oxide: "CdO", name_en: "Cadmium hydroxide", name_ro_gen: "hidroxidului de cadmiu", temp: "200-300 C", obs_en: "White Cd(OH)2 turns dark brown CdO while releasing water vapor.", obs_ro: "Cd(OH)2 alb devine CdO brun închis cu degajare de vapori de apă." },
        HydRow { formula: "Pb(OH)2", oxide: "PbO", name_en: "Lead(II) hydroxide", name_ro_gen: "hidroxidului de plumb(II)", temp: "145-250 C", obs_en: "White hydrated lead hydroxide loses water turning yellow litharge (PbO).", obs_ro: "Hidroxidul alb de plumb pierde apă devenind litargă galbenă (PbO)." },
        HydRow { formula: "Sn(OH)2", oxide: "SnO", name_en: "Tin(II) hydroxide", name_ro_gen: "hidroxidului de staniu(II)", temp: "120-200 C, inert N2", obs_en: "White precipitate dehydrates into blue-black crystalline SnO.", obs_ro: "Precipitatul alb se deshidratează în SnO cristalin albastru-negru." },
        HydRow { formula: "Cr(OH)3", oxide: "Cr2O3", name_en: "Chromium(III) hydroxide", name_ro_gen: "hidroxidului de crom(III)", temp: "350-550 C", obs_en: "Gray-green gel calcines into vibrant olive-green Cr2O3.", obs_ro: "Gelul gri-verzui calcinează în Cr2O3 verde-măsliniu intens." },
        HydRow { formula: "Ga(OH)3", oxide: "Ga2O3", name_en: "Gallium(III) hydroxide", name_ro_gen: "hidroxidului de galiu(III)", temp: "450-650 C", obs_en: "White gelatinous hydroxide loses steam forming beta-Ga2O3.", obs_ro: "Hidroxidul alb gelatinos elimină abur formând beta-Ga2O3." },
        HydRow { formula: "In(OH)3", oxide: "In2O3", name_en: "Indium(III) hydroxide", name_ro_gen: "hidroxidului de indiu(III)", temp: "300-500 C", obs_en: "White In(OH)3 turns pale-yellow semiconducting In2O3.", obs_ro: "In(OH)3 alb devine In2O3 semiconductor galben pal." },
        HydRow { formula: "Bi(OH)3", oxide: "Bi2O3", name_en: "Bismuth(III) hydroxide", name_ro_gen: "hidroxidului de bismut(III)", temp: "200-400 C", obs_en: "White precipitate dehydrates smoothly into yellow Bi2O3.", obs_ro: "Precipitatul alb se deshidratează lin în Bi2O3 galben." },
        HydRow { formula: "Sc(OH)3", oxide: "Sc2O3", name_en: "Scandium(III) hydroxide", name_ro_gen: "hidroxidului de scandiu(III)", temp: "450-650 C", obs_en: "Gelatinous white hydroxide calcines cleanly to white Sc2O3.", obs_ro: "Hidroxidul alb gelatinos calcinează curat în Sc2O3 alb." },
        HydRow { formula: "Y(OH)3", oxide: "Y2O3", name_en: "Yttrium(III) hydroxide", name_ro_gen: "hidroxidului de ytriu(III)", temp: "500-700 C", obs_en: "White hydroxide expels steam yielding nanocrystalline Y2O3.", obs_ro: "Hidroxidul alb elimină abur producând Y2O3 nanocristalin." },
        HydRow { formula: "La(OH)3", oxide: "La2O3", name_en: "Lanthanum(III) hydroxide", name_ro_gen: "hidroxidului de lantan(III)", temp: "500-750 C", obs_en: "Dehydrates stepwise via LaOOH into pure white La2O3.", obs_ro: "Se deshidratează în trepte prin LaOOH în La2O3 alb pur." },
        HydRow { formula: "Nd(OH)3", oxide: "Nd2O3", name_en: "Neodymium(III) hydroxide", name_ro_gen: "hidroxidului de neodim(III)", temp: "500-700 C", obs_en: "Pale-violet hydroxide calcines into light-blue Nd2O3.", obs_ro: "Hidroxidul violet pal calcinează în Nd2O3 albastru deschis." },
        HydRow { formula: "Sm(OH)3", oxide: "Sm2O3", name_en: "Samarium(III) hydroxide", name_ro_gen: "hidroxidului de samariu(III)", temp: "500-700 C", obs_en: "Loses water vapor leaving creamy-white Sm2O3.", obs_ro: "Elimină vapori de apă lăsând Sm2O3 alb-crem." },
        HydRow { formula: "Eu(OH)3", oxide: "Eu2O3", name_en: "Europium(III) hydroxide", name_ro_gen: "hidroxidului de europiu(III)", temp: "500-700 C", obs_en: "Calcines into pinkish-white Eu2O3 phosphor precursor.", obs_ro: "Calcinează în precursor alb-rozaliu de Eu2O3 pentru fosfori." },
        HydRow { formula: "Gd(OH)3", oxide: "Gd2O3", name_en: "Gadolinium(III) hydroxide", name_ro_gen: "hidroxidului de gadoliniu(III)", temp: "500-700 C", obs_en: "White hydroxide loses steam forming dense white Gd2O3.", obs_ro: "Hidroxidul alb pierde abur formând Gd2O3 alb dens." },
        HydRow { formula: "Er(OH)3", oxide: "Er2O3", name_en: "Erbium(III) hydroxide", name_ro_gen: "hidroxidului de erbiu(III)", temp: "500-700 C", obs_en: "Pink gel calcines cleanly into rose-pink Er2O3.", obs_ro: "Gelul roz calcinează curat în Er2O3 roz-trandafiriu." },
        HydRow { formula: "Yb(OH)3", oxide: "Yb2O3", name_en: "Ytterbium(III) hydroxide", name_ro_gen: "hidroxidului de yterbiu(III)", temp: "500-700 C", obs_en: "Dehydrates smoothly into pure white ceramic Yb2O3.", obs_ro: "Se deshidratează lin în Yb2O3 ceramic alb pur." },
        HydRow { formula: "Ti(OH)4", oxide: "TiO2", name_en: "Titanium(IV) hydroxide (orthotitanic acid)", name_ro_gen: "hidroxidului de titan(IV)", temp: "400-700 C", obs_en: "White hydrous titania gel calcines into crystalline TiO2 pigment.", obs_ro: "Gelul alb hidratat de titan calcinează în pigment cristalin TiO2." },
        HydRow { formula: "Zr(OH)4", oxide: "ZrO2", name_en: "Zirconium(IV) hydroxide", name_ro_gen: "hidroxidului de zirconiu(IV)", temp: "450-650 C", obs_en: "White gelatinous hydroxide glows briefly on crystallization into ZrO2.", obs_ro: "Hidroxidul alb gelatinos cristalizează exoterm în ZrO2." },
        HydRow { formula: "Hf(OH)4", oxide: "HfO2", name_en: "Hafnium(IV) hydroxide", name_ro_gen: "hidroxidului de hafniu(IV)", temp: "500-700 C", obs_en: "Dehydrates cleanly leaving dense white refractory HfO2.", obs_ro: "Se deshidratează curat lăsând HfO2 alb dens refractar." },
        HydRow { formula: "Sn(OH)4", oxide: "SnO2", name_en: "Tin(IV) hydroxide", name_ro_gen: "hidroxidului de staniu(IV)", temp: "400-600 C", obs_en: "White gelatinous stannic gel loses steam forming cassiterite SnO2.", obs_ro: "Gelul stanic alb gelatinos elimină abur formând casiterit SnO2." },
        HydRow { formula: "Ce(OH)4", oxide: "CeO2", name_en: "Cerium(IV) hydroxide", name_ro_gen: "hidroxidului de ceriu(IV)", temp: "350-550 C", obs_en: "Yellow-white precipitate dehydrates into pale-yellow ceria (CeO2).", obs_ro: "Precipitatul alb-gălbui se deshidratează în cerină galben pal (CeO2)." },
        HydRow { formula: "Th(OH)4", oxide: "ThO2", name_en: "Thorium(IV) hydroxide", name_ro_gen: "hidroxidului de toriu(IV)", temp: "500-700 C", obs_en: "White gel loses water forming ultra-refractory white ThO2.", obs_ro: "Gelul alb elimină apă formând ThO2 alb ultrarefractar." },
        // Oxyhydroxides
        HydRow { formula: "AlOOH", oxide: "Al2O3", name_en: "Boehmite / diaspore (AlOOH)", name_ro_gen: "oxihidroxidului de aluminiu (boehmit)", temp: "450-600 C", obs_en: "Dehydrates into high-surface-area gamma-alumina catalyst support.", obs_ro: "Se deshidratează în gamma-alumină cu suprafață specifică mare." },
        HydRow { formula: "FeOOH", oxide: "Fe2O3", name_en: "Goethite / rust (FeOOH)", name_ro_gen: "oxihidroxidului de fier(III) (goethit)", temp: "250-350 C", obs_en: "Ochre-yellow goethite loses steam shifting dramatically to red hematite.", obs_ro: "Goethitul galben-ocru pierde abur virând net în hematită roșie." },
        HydRow { formula: "MnOOH", oxide: "Mn2O3", name_en: "Manganite (MnOOH)", name_ro_gen: "oxihidroxidului de mangan(III) (manganit)", temp: "300-450 C", obs_en: "Dark-gray manganite crystals dehydrate into black Mn2O3.", obs_ro: "Cristalele gri închis de manganit se deshidratează în Mn2O3 negru." },
        HydRow { formula: "CrOOH", oxide: "Cr2O3", name_en: "Chromium(III) oxyhydroxide", name_ro_gen: "oxihidroxidului de crom(III)", temp: "400-550 C", obs_en: "Gray-blue CrOOH dehydrates into green refractory Cr2O3.", obs_ro: "CrOOH gri-albăstrui se deshidratează în Cr2O3 verde refractar." },
        HydRow { formula: "GaOOH", oxide: "Ga2O3", name_en: "Gallium(III) oxyhydroxide", name_ro_gen: "oxihidroxidului de galiu(III)", temp: "450-650 C", obs_en: "White orthorhombic GaOOH converts cleanly to crystalline Ga2O3.", obs_ro: "GaOOH alb ortorombic se transformă curat în Ga2O3 cristalin." },
        HydRow { formula: "LaOOH", oxide: "La2O3", name_en: "Lanthanum oxyhydroxide", name_ro_gen: "oxihidroxidului de lantan", temp: "550-750 C", obs_en: "Final dehydration stage yielding pure white La2O3.", obs_ro: "Etapa finală de deshidratare ce produce La2O3 alb pur." },
    ];

    for h in HYDROXIDES {
        em.push(
            &format!("thm_hyd_{}", slugify(h.formula)),
            format!("{} thermal dehydration", h.name_en),
            format!("Deshidratarea termică a {}", h.name_ro_gen),
            Thermal,
            vec![s(h.formula, "s")],
            vec![s(h.oxide, "s"), s("H2O", "g")],
            false,
            h.temp.to_owned(),
            h.temp
                .replace("dry inert stream", "flux inert uscat")
                .replace("strictly oxygen-free", "strict fără oxigen")
                .replace("inert N2", "N2 inert"),
            h.obs_en.to_owned(),
            h.obs_ro.to_owned(),
        );
    }

    // Oxoacid thermal dehydrations & decompositions
    struct AcidDecomp {
        slug: &'static str,
        acid: (&'static str, &'static str),
        prods: &'static [(&'static str, &'static str)],
        cat: ReactionCategory,
        rev: bool,
        name_en: &'static str,
        name_ro: &'static str,
        cond_en: &'static str,
        cond_ro: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const ACIDS: &[AcidDecomp] = &[
        AcidDecomp { slug: "h3bo3_hbo2", acid: ("H3BO3", "s"), prods: &[("HBO2", "s"), ("H2O", "g")], cat: Thermal, rev: true, name_en: "Boric acid partial dehydration (to metaboric acid)", name_ro: "Deshidratarea parțială a acidului boric (la acid metaboric)", cond_en: "100-170 C", cond_ro: "100-170 C", obs_en: "White pearly H3BO3 scales lose one water yielding white HBO2.", obs_ro: "Solzii albi sidefii de H3BO3 pierd o moleculă de apă dând HBO2 alb." },
        AcidDecomp { slug: "hbo2_b2o3", acid: ("HBO2", "s"), prods: &[("B2O3", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Metaboric acid dehydration (to boron trioxide)", name_ro: "Deshidratarea acidului metaboric (la trioxid de bor)", cond_en: "300-500 C", cond_ro: "300-500 C", obs_en: "Melts with bubbling steam into clear colorless glassy B2O3.", obs_ro: "Se topește cu degajare de abur într-un B2O3 sticlos limpede incolor." },
        AcidDecomp { slug: "h3bo3_b2o3", acid: ("H3BO3", "s"), prods: &[("B2O3", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Boric acid complete dehydration (to B2O3 glass)", name_ro: "Deshidratarea completă a acidului boric (la sticlă B2O3)", cond_en: "350-550 C", cond_ro: "350-550 C", obs_en: "Foams as steam escapes, fusing into transparent vitreous B2O3.", obs_ro: "Spumează pe măsură ce iese aburul, topindu-se în B2O3 vitros transparent." },
        AcidDecomp { slug: "h2sio3", acid: ("H2SiO3", "s"), prods: &[("SiO2", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Metasilicic acid dehydration (silica gel)", name_ro: "Deshidratarea acidului metasilicic (silicagel)", cond_en: "150-400 C", cond_ro: "150-400 C", obs_en: "Hydrous silica gel expels steam hardening into amorphous SiO2.", obs_ro: "Gelul hidratat de silice elimină abur întărindu-se în SiO2 amorf." },
        AcidDecomp { slug: "h4sio4", acid: ("H4SiO4", "s"), prods: &[("SiO2", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Orthosilicic acid dehydration", name_ro: "Deshidratarea acidului ortosilicic", cond_en: "150-350 C", cond_ro: "150-350 C", obs_en: "Condenses with loss of water vapor into white porous SiO2.", obs_ro: "Condensează cu pierdere de vapori de apă în SiO2 alb poros." },
        AcidDecomp { slug: "h2geo3", acid: ("H2GeO3", "s"), prods: &[("GeO2", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Germanic acid dehydration", name_ro: "Deshidratarea acidului germanic", cond_en: "200-350 C", cond_ro: "200-350 C", obs_en: "White hydrous germanic acid loses steam yielding crystalline GeO2.", obs_ro: "Acidul germanic alb pierde abur producând GeO2 cristalin." },
        AcidDecomp { slug: "h2sno3", acid: ("H2SnO3", "s"), prods: &[("SnO2", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Metastannic acid dehydration", name_ro: "Deshidratarea acidului metastanic", cond_en: "350-550 C", cond_ro: "350-550 C", obs_en: "White insoluble gel dehydrates cleanly to white cassiterite SnO2.", obs_ro: "Gelul alb insolubil se deshidratează curat în casiterit alb SnO2." },
        AcidDecomp { slug: "h2tio3", acid: ("H2TiO3", "s"), prods: &[("TiO2", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Metatitanic acid calcination", name_ro: "Calcinarea acidului metatitanic", cond_en: "450-800 C, sulfate TiO2 process", cond_ro: "450-800 C, procedeul sulfat TiO2", obs_en: "Calcines into brilliant white anatase/rutile TiO2 pigment.", obs_ro: "Se calcinează în pigment alb strălucitor TiO2 anataz/rutil." },
        AcidDecomp { slug: "h2moo4", acid: ("H2MoO4", "s"), prods: &[("MoO3", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Molybdic acid dehydration", name_ro: "Deshidratarea acidului molibdic", cond_en: "200-350 C", cond_ro: "200-350 C", obs_en: "White-yellow H2MoO4 loses steam yielding pale-yellow MoO3.", obs_ro: "H2MoO4 alb-gălbui elimină abur producând MoO3 galben pal." },
        AcidDecomp { slug: "h2wo4", acid: ("H2WO4", "s"), prods: &[("WO3", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Tungstic acid dehydration", name_ro: "Deshidratarea acidului wolframic", cond_en: "250-450 C", cond_ro: "250-450 C", obs_en: "Yellow H2WO4 dehydrates cleanly to vivid canary-yellow WO3.", obs_ro: "H2WO4 galben se deshidratează curat în WO3 galben-canar intens." },
        AcidDecomp { slug: "h3po4_pyro", acid: ("H3PO4", "l"), prods: &[("H4P2O7", "s"), ("H2O", "g")], cat: Thermal, rev: true, name_en: "Phosphoric acid condensation to pyrophosphoric acid", name_ro: "Condensarea acidului fosforic în acid pirofosforic", cond_en: "210-250 C", cond_ro: "210-250 C", obs_en: "Syrupy H3PO4 loses water vapor forming viscous/crystalline H4P2O7.", obs_ro: "H3PO4 siropos pierde vapori de apă formând H4P2O7 vâscos/cristalin." },
        AcidDecomp { slug: "h3po4_meta", acid: ("H3PO4", "l"), prods: &[("HPO3", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Phosphoric acid dehydration to metaphosphoric acid", name_ro: "Deshidratarea acidului fosforic la acid metafosforic", cond_en: "300-400 C", cond_ro: "300-400 C", obs_en: "Strong heating drives off water leaving glassy hygroscopic HPO3.", obs_ro: "Încălzirea puternică elimină apa lăsând HPO3 sticlos higroscopic." },
        AcidDecomp { slug: "hio3_i2o5", acid: ("HIO3", "s"), prods: &[("I2O5", "s"), ("H2O", "g")], cat: Thermal, rev: true, name_en: "Iodic acid dehydration to diiodine pentoxide", name_ro: "Deshidratarea acidului iodic la pentoxid de diiod", cond_en: "200-240 C, dry air", cond_ro: "200-240 C, aer uscat", obs_en: "Colorless HIO3 crystals dehydrate cleanly into white oxidizing I2O5.", obs_ro: "Cristalele incolore de HIO3 se deshidratează curat în I2O5 alb oxidant." },
        AcidDecomp { slug: "h2seo3", acid: ("H2SeO3", "s"), prods: &[("SeO2", "s"), ("H2O", "g")], cat: Thermal, rev: true, name_en: "Selenous acid dehydration", name_ro: "Deshidratarea acidului selenios", cond_en: "70-120 C, dry air", cond_ro: "70-120 C, aer uscat", obs_en: "Colorless crystals readily effloresce water leaving white SeO2.", obs_ro: "Cristalele incolore pierd ușor apă lăsând SeO2 alb." },
        AcidDecomp { slug: "h6teo6", acid: ("H6TeO6", "s"), prods: &[("TeO3", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Orthotelluric acid dehydration to TeO3", name_ro: "Deshidratarea acidului ortoteluric la TeO3", cond_en: "300-350 C", cond_ro: "300-350 C", obs_en: "White crystals dehydrate into bright yellow-orange TeO3 powder.", obs_ro: "Cristalele albe se deshidratează în pulbere galben-portocalie de TeO3." },
        AcidDecomp { slug: "h3aso4", acid: ("H3AsO4", "s"), prods: &[("As2O5", "s"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Arsenic acid dehydration to As2O5", name_ro: "Deshidratarea acidului arsenic la As2O5", cond_en: "200-300 C", cond_ro: "200-300 C", obs_en: "Eliminates water vapor forming white glassy/crystalline As2O5.", obs_ro: "Elimină vapori de apă formând As2O5 alb sticlos/cristalin." },
        AcidDecomp { slug: "h2co3", acid: ("H2CO3", "aq"), prods: &[("H2O", "l"), ("CO2", "g")], cat: Decomposition, rev: true, name_en: "Carbonic acid spontaneous decomposition", name_ro: "Descompunerea spontană a acidului carbonic", cond_en: "Room temperature, open vessel", cond_ro: "Temperatura camerei, vas deschis", obs_en: "Sparkling solution steadily fizzes colorless CO2 bubbles.", obs_ro: "Soluția carbogazoasă degajă constant bule fine incolore de CO2." },
        AcidDecomp { slug: "h2so3", acid: ("H2SO3", "aq"), prods: &[("H2O", "l"), ("SO2", "g")], cat: Decomposition, rev: true, name_en: "Sulfurous acid decomposition", name_ro: "Descompunerea acidului sulfuros", cond_en: "Gentle warming, fume hood", cond_ro: "Încălzire ușoară, nișă", obs_en: "Warming drives off choking pungent SO2 gas from aqueous solution.", obs_ro: "Încălzirea degajă SO2 gazos înțepător din soluția apoasă." },
        AcidDecomp { slug: "h2so4_thm", acid: ("H2SO4", "l"), prods: &[("SO3", "g"), ("H2O", "g")], cat: Thermal, rev: true, name_en: "Sulfuric acid thermal dissociation", name_ro: "Disocierea termică a acidului sulfuric", cond_en: "340-450 C", cond_ro: "340-450 C", obs_en: "Boiling conc. H2SO4 emits dense suffocating white clouds of SO3.", obs_ro: "Acidul sulfuric conc. la fierbere degajă nori albi sufocanți de SO3." },
        AcidDecomp { slug: "hno3_photo", acid: ("HNO3", "l"), prods: &[("NO2", "g"), ("O2", "g"), ("H2O", "l")], cat: Decomposition, rev: false, name_en: "Concentrated nitric acid photothermal decomposition", name_ro: "Descompunerea fototermică a acidului azotic concentrat", cond_en: "Sunlight or gentle heating", cond_ro: "Lumină solară sau încălzire ușoară", obs_en: "Colorless conc. HNO3 turns yellow-brown from dissolved NO2 and O2.", obs_ro: "HNO3 conc. incolor se îngălbenește-brunifică prin formarea NO2 și O2." },
        AcidDecomp { slug: "hno2_disp", acid: ("HNO2", "aq"), prods: &[("NO", "g"), ("NO2", "g"), ("H2O", "l")], cat: Decomposition, rev: false, name_en: "Nitrous acid thermal decomposition", name_ro: "Descompunerea termică a acidului azotos", cond_en: "25-50 C, warming aqueous HNO2", cond_ro: "25-50 C, încălzire HNO2 apos", obs_en: "Pale-blue solution decomposes liberating brown-tinted NO/NO2 fumes.", obs_ro: "Soluția albastru pal se descompune degajând vapori bruni de NO/NO2." },
        AcidDecomp { slug: "hclo_photo", acid: ("HClO", "aq"), prods: &[("HCl", "aq"), ("O2", "g")], cat: Decomposition, rev: false, name_en: "Hypochlorous acid photodecomposition", name_ro: "Fotodescompunerea acidului hipocloros", cond_en: "Sunlight / UV light, room temp", cond_ro: "Lumină solară / UV, temp. camerei", obs_en: "Chlorine water slowly evolves oxygen bubbles losing bleaching power.", obs_ro: "Apa de clor degajă lent bule de oxigen pierzând puterea decolorantă." },
        AcidDecomp { slug: "h2c2o4_thm", acid: ("H2C2O4", "s"), prods: &[("CO2", "g"), ("CO", "g"), ("H2O", "g")], cat: Thermal, rev: false, name_en: "Anhydrous oxalic acid thermal decomposition", name_ro: "Descompunerea termică a acidului oxalic anhidru", cond_en: "160-190 C, fume hood", cond_ro: "160-190 C, nișă", obs_en: "White crystals melt and split cleanly into CO2, toxic CO, and steam.", obs_ro: "Cristalele albe se topesc și se scindează curat în CO2, CO toxic și abur." },
        AcidDecomp { slug: "h3po3_disp", acid: ("H3PO3", "s"), prods: &[("H3PO4", "l"), ("PH3", "g")], cat: Thermal, rev: false, name_en: "Phosphorous acid thermal disproportionation", name_ro: "Disproporționarea termică a acidului fosforos", cond_en: "200-250 C, inert atmosphere", cond_ro: "200-250 C, atmosferă inertă", obs_en: "Molten H3PO3 disproportionates evolving flammable toxic phosphine (PH3).", obs_ro: "H3PO3 topit se disproporționează degajând fosfină (PH3) toxică inflamabilă." },
        AcidDecomp { slug: "h3po2_disp", acid: ("H3PO2", "s"), prods: &[("H3PO4", "l"), ("PH3", "g")], cat: Thermal, rev: false, name_en: "Hypophosphorous acid thermal disproportionation", name_ro: "Disproporționarea termică a acidului hipofosforos", cond_en: "130-160 C, inert atmosphere", cond_ro: "130-160 C, atmosferă inertă", obs_en: "Decomposes vigorously liberating phosphine gas and syrupy H3PO4.", obs_ro: "Se descompune viguros eliberând fosfină gazoasă și H3PO4 siropos." },
    ];

    for a in ACIDS {
        em.push(
            &format!("thm_acid_{}", a.slug),
            a.name_en.to_owned(),
            a.name_ro.to_owned(),
            a.cat,
            vec![s(a.acid.0, a.acid.1)],
            a.prods.iter().map(|&(f, p)| s(f, p)).collect(),
            a.rev,
            a.cond_en.to_owned(),
            a.cond_ro.to_owned(),
            a.obs_en.to_owned(),
            a.obs_ro.to_owned(),
        );
    }
}

fn emit_nitrate_decomps(em: &mut Emitter) {
    // Class 1: Heavy alkali nitrates -> Nitrite + O2
    for &(sym, en, ro_gen, temp) in &[
        ("K", "Potassium", "azotatului de potasiu", "400-550 C"),
        ("Rb", "Rubidium", "azotatului de rubidiu", "420-550 C"),
        ("Cs", "Cesium", "azotatului de cesiu", "450-600 C"),
    ] {
        let nit = format!("{sym}NO3");
        let nitrite = format!("{sym}NO2");
        em.push(
            &format!("thm_no3_alk_{}", sym.to_ascii_lowercase()),
            format!("{en} nitrate thermal decomposition"),
            format!("Descompunerea termică a {ro_gen}"),
            Thermal,
            vec![s(&nit, "s")],
            vec![s(&nitrite, "s"), s("O2", "g")],
            false,
            temp.to_owned(),
            temp.to_owned(),
            format!("Molten {nit} bubbles cleanly evolving pure O2 gas and leaving pale-yellow {nitrite}."),
            format!("{nit} topit barbotează curat degajând O2 gazos pur și lăsând {nitrite} galben pal."),
        );
    }

    // Class 2: Li, alkaline-earth, transition, post-transition, lanthanide, actinide -> Oxide + NO2 + O2
    struct OxNitrate {
        formula: &'static str,
        oxide: &'static str,
        en: &'static str,
        ro_gen: &'static str,
        temp: &'static str,
        color_en: &'static str,
        color_ro: &'static str,
    }

    #[rustfmt::skip]
    const OX_NITRATES: &[OxNitrate] = &[
        OxNitrate { formula: "LiNO3", oxide: "Li2O", en: "Lithium nitrate", ro_gen: "azotatului de litiu", temp: "600-700 C, fume hood", color_en: "white Li2O (diagonal behavior like Mg)", color_ro: "Li2O alb (comportare diagonală similară Mg)" },
        OxNitrate { formula: "Be(NO3)2", oxide: "BeO", en: "Beryllium nitrate", ro_gen: "azotatului de beriliu", temp: "150-250 C, fume hood", color_en: "white refractory BeO", color_ro: "BeO alb refractar" },
        OxNitrate { formula: "Mg(NO3)2", oxide: "MgO", en: "Magnesium nitrate", ro_gen: "azotatului de magneziu", temp: "330-450 C, fume hood", color_en: "white refractory MgO", color_ro: "MgO alb refractar" },
        OxNitrate { formula: "Ca(NO3)2", oxide: "CaO", en: "Calcium nitrate", ro_gen: "azotatului de calciu", temp: "500-600 C, fume hood", color_en: "white quicklime CaO", color_ro: "var nestins alb CaO" },
        OxNitrate { formula: "Sr(NO3)2", oxide: "SrO", en: "Strontium nitrate", ro_gen: "azotatului de stronțiu", temp: "570-650 C, fume hood", color_en: "white SrO powder", color_ro: "pulbere albă de SrO" },
        OxNitrate { formula: "Ba(NO3)2", oxide: "BaO", en: "Barium nitrate", ro_gen: "azotatului de bariu", temp: "590-700 C, fume hood", color_en: "white basic BaO", color_ro: "BaO alb bazic" },
        OxNitrate { formula: "Co(NO3)2", oxide: "Co3O4", en: "Cobalt(II) nitrate", ro_gen: "azotatului de cobalt(II)", temp: "200-350 C, fume hood", color_en: "black spinel Co3O4", color_ro: "spinel negru Co3O4" },
        OxNitrate { formula: "Ni(NO3)2", oxide: "NiO", en: "Nickel(II) nitrate", ro_gen: "azotatului de nichel(II)", temp: "300-400 C, fume hood", color_en: "greenish-gray NiO", color_ro: "NiO gri-verzui" },
        OxNitrate { formula: "Zn(NO3)2", oxide: "ZnO", en: "Zinc nitrate", ro_gen: "azotatului de zinc", temp: "300-400 C, fume hood", color_en: "white ZnO (yellow while hot)", color_ro: "ZnO alb (galben la cald)" },
        OxNitrate { formula: "Cd(NO3)2", oxide: "CdO", en: "Cadmium nitrate", ro_gen: "azotatului de cadmiu", temp: "350-450 C, fume hood", color_en: "brown crystalline CdO", color_ro: "CdO cristalin brun" },
        OxNitrate { formula: "Pd(NO3)2", oxide: "PdO", en: "Palladium(II) nitrate", ro_gen: "azotatului de paladiu(II)", temp: "250-400 C, fume hood", color_en: "black catalytic PdO", color_ro: "PdO negru catalitic" },
        OxNitrate { formula: "Al(NO3)3", oxide: "Al2O3", en: "Aluminum nitrate", ro_gen: "azotatului de aluminiu", temp: "150-300 C, fume hood", color_en: "white porous alumina Al2O3", color_ro: "alumină albă poroasă Al2O3" },
        OxNitrate { formula: "Cr(NO3)3", oxide: "Cr2O3", en: "Chromium(III) nitrate", ro_gen: "azotatului de crom(III)", temp: "250-400 C, fume hood", color_en: "dark-green Cr2O3", color_ro: "Cr2O3 verde închis" },
        OxNitrate { formula: "Fe(NO3)3", oxide: "Fe2O3", en: "Iron(III) nitrate", ro_gen: "azotatului de fier(III)", temp: "150-300 C, fume hood", color_en: "brick-red hematite Fe2O3", color_ro: "hematită roșu-cărămizie Fe2O3" },
        OxNitrate { formula: "Ga(NO3)3", oxide: "Ga2O3", en: "Gallium(III) nitrate", ro_gen: "azotatului de galiu(III)", temp: "200-350 C, fume hood", color_en: "white Ga2O3 powder", color_ro: "pulbere albă de Ga2O3" },
        OxNitrate { formula: "In(NO3)3", oxide: "In2O3", en: "Indium(III) nitrate", ro_gen: "azotatului de indiu(III)", temp: "250-400 C, fume hood", color_en: "pale-yellow In2O3", color_ro: "In2O3 galben pal" },
        OxNitrate { formula: "Bi(NO3)3", oxide: "Bi2O3", en: "Bismuth(III) nitrate", ro_gen: "azotatului de bismut(III)", temp: "300-500 C, fume hood", color_en: "bright-yellow Bi2O3", color_ro: "Bi2O3 galben aprins" },
        OxNitrate { formula: "Sc(NO3)3", oxide: "Sc2O3", en: "Scandium(III) nitrate", ro_gen: "azotatului de scandiu(III)", temp: "350-550 C, fume hood", color_en: "white Sc2O3 powder", color_ro: "pulbere albă de Sc2O3" },
        OxNitrate { formula: "Y(NO3)3", oxide: "Y2O3", en: "Yttrium(III) nitrate", ro_gen: "azotatului de ytriu(III)", temp: "450-650 C, fume hood", color_en: "white yttria Y2O3", color_ro: "ytriă albă Y2O3" },
        OxNitrate { formula: "La(NO3)3", oxide: "La2O3", en: "Lanthanum(III) nitrate", ro_gen: "azotatului de lantan(III)", temp: "500-750 C, fume hood", color_en: "white La2O3", color_ro: "La2O3 alb" },
        OxNitrate { formula: "Ce(NO3)3", oxide: "CeO2", en: "Cerium(III) nitrate", ro_gen: "azotatului de ceriu(III)", temp: "300-450 C, fume hood", color_en: "pale-yellow ceria CeO2", color_ro: "cerină galben pal CeO2" },
        OxNitrate { formula: "Nd(NO3)3", oxide: "Nd2O3", en: "Neodymium(III) nitrate", ro_gen: "azotatului de neodim(III)", temp: "450-700 C, fume hood", color_en: "light-blue Nd2O3", color_ro: "Nd2O3 albastru deschis" },
        OxNitrate { formula: "Sm(NO3)3", oxide: "Sm2O3", en: "Samarium(III) nitrate", ro_gen: "azotatului de samariu(III)", temp: "450-700 C, fume hood", color_en: "creamy-white Sm2O3", color_ro: "Sm2O3 alb-crem" },
        OxNitrate { formula: "Eu(NO3)3", oxide: "Eu2O3", en: "Europium(III) nitrate", ro_gen: "azotatului de europiu(III)", temp: "450-700 C, fume hood", color_en: "pinkish-white Eu2O3", color_ro: "Eu2O3 alb-rozaliu" },
        OxNitrate { formula: "Gd(NO3)3", oxide: "Gd2O3", en: "Gadolinium(III) nitrate", ro_gen: "azotatului de gadoliniu(III)", temp: "450-700 C, fume hood", color_en: "white ceramic Gd2O3", color_ro: "Gd2O3 ceramic alb" },
        OxNitrate { formula: "Dy(NO3)3", oxide: "Dy2O3", en: "Dysprosium(III) nitrate", ro_gen: "azotatului de disprosiu(III)", temp: "450-700 C, fume hood", color_en: "pale yellowish-white Dy2O3", color_ro: "Dy2O3 alb-gălbui pal" },
        OxNitrate { formula: "Er(NO3)3", oxide: "Er2O3", en: "Erbium(III) nitrate", ro_gen: "azotatului de erbiu(III)", temp: "450-700 C, fume hood", color_en: "rose-pink Er2O3", color_ro: "Er2O3 roz-trandafiriu" },
        OxNitrate { formula: "Yb(NO3)3", oxide: "Yb2O3", en: "Ytterbium(III) nitrate", ro_gen: "azotatului de yterbiu(III)", temp: "450-700 C, fume hood", color_en: "white Yb2O3", color_ro: "Yb2O3 alb" },
        OxNitrate { formula: "Th(NO3)4", oxide: "ThO2", en: "Thorium(IV) nitrate", ro_gen: "azotatului de toriu(IV)", temp: "400-550 C, fume hood", color_en: "incandescent white ThO2 ash", color_ro: "cenușă albă incandescentă de ThO2" },
        OxNitrate { formula: "Zr(NO3)4", oxide: "ZrO2", en: "Zirconium(IV) nitrate", ro_gen: "azotatului de zirconiu(IV)", temp: "250-450 C, fume hood", color_en: "white zirconia ZrO2", color_ro: "zirconie albă ZrO2" },
        OxNitrate { formula: "UO2(NO3)2", oxide: "UO3", en: "Uranyl nitrate", ro_gen: "azotatului de uranil", temp: "300-450 C, fume hood", color_en: "bright orange-yellow UO3", color_ro: "UO3 galben-portocaliu aprins" },
    ];

    for n in OX_NITRATES {
        em.push(
            &format!("thm_no3_ox_{}", slugify(n.formula)),
            format!("{} thermal decomposition", n.en),
            format!("Descompunerea termică a {}", n.ro_gen),
            Thermal,
            vec![s(n.formula, "s")],
            vec![s(n.oxide, "s"), s("NO2", "g"), s("O2", "g")],
            false,
            n.temp.to_owned(),
            n.temp.replace("fume hood", "nișă"),
            format!("Evolves dense reddish-brown NO2 and O2 leaving {}.", n.color_en),
            format!("Degajă NO2 dens brun-roșcat și O2 lăsând {}.", n.color_ro),
        );
    }

    // Special textbook case: Mn(NO3)2 -> MnO2 + 2 NO2 (no O2!)
    em.push(
        "thm_no3_mn_mno2",
        "Manganese(II) nitrate thermal decomposition (to MnO2)".to_owned(),
        "Descompunerea termică a azotatului de mangan(II) (la MnO2)".to_owned(),
        Thermal,
        vec![s("Mn(NO3)2", "s")],
        vec![s("MnO2", "s"), s("NO2", "g")],
        false,
        "180-220 C, fume hood".to_owned(),
        "180-220 C, nișă".to_owned(),
        "Pale-pink Mn(NO3)2 oxidizes internally to jet-black MnO2 while evolving brown NO2 gas.".to_owned(),
        "Mn(NO3)2 roz pal se oxidează intern în MnO2 negru intens degajând NO2 gazos brun.".to_owned(),
    );

    // Class 3: Noble/heavy metal nitrates -> Metal + NO2 + O2
    for &(formula, metal, m_ph, en, ro_gen, temp, obs_en, obs_ro) in &[
        (
            "AgNO3", "Ag", "s", "Silver nitrate", "azotatului de argint", "440-500 C, fume hood",
            "Melted AgNO3 evolves brown NO2 and O2 leaving shiny metallic silver.",
            "AgNO3 topit degajă NO2 brun și O2 lăsând argint metalic lucios.",
        ),
        (
            "Hg(NO3)2", "Hg", "l", "Mercury(II) nitrate", "azotatului de mercur(II)", "350-450 C, fume hood",
            "Decomposes completely into silvery liquid mercury droplets, brown NO2, and O2.",
            "Se descompune complet în picături argintii de mercur lichid, NO2 brun și O2.",
        ),
        (
            "Hg2(NO3)2", "Hg", "l", "Mercury(I) nitrate", "azotatului de mercur(I)", "350-450 C, fume hood",
            "White crystals release brown NO2 and O2 condensing shiny metallic Hg.",
            "Cristalele albe eliberează NO2 brun și O2 condensând mercur metalic lucios.",
        ),
        (
            "Pd(NO3)2", "Pd", "s", "Palladium(II) nitrate (high-temp to Pd)", "azotatului de paladiu(II) (la Pd metalic)", ">880 C, fume hood",
            "Above PdO dissociation temperature, yields fine metallic palladium sponge, NO2, and O2.",
            "Peste temperatura de disociere a PdO rezultă burete metalic de paladiu, NO2 și O2.",
        ),
    ] {
        em.push(
            &format!("thm_no3_met_{}_{}", slugify(formula), slugify(metal)),
            format!("{en} thermal decomposition"),
            format!("Descompunerea termică a {ro_gen}"),
            Thermal,
            vec![s(formula, "s")],
            vec![s(metal, m_ph), s("NO2", "g"), s("O2", "g")],
            false,
            temp.to_owned(),
            temp.replace("fume hood", "nișă"),
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
    }
}

fn emit_sulfate_sulfite_decomps(em: &mut Emitter) {
    // Sulfates -> Oxide + SO3
    for &(sulf, ox, en, ro_gen, temp) in &[
        ("BeSO4", "BeO", "Beryllium sulfate", "sulfatului de beriliu", "600-750 C"),
        ("MgSO4", "MgO", "Magnesium sulfate", "sulfatului de magneziu", "1100-1200 C"),
        ("CaSO4", "CaO", "Calcium sulfate (anhydrite)", "sulfatului de calciu (anhidrit)", "1200-1400 C"),
        ("SrSO4", "SrO", "Strontium sulfate (celestine)", "sulfatului de stronțiu", "1350-1500 C"),
        ("BaSO4", "BaO", "Barium sulfate (barite)", "sulfatului de bariu (baritină)", ">1550 C"),
        ("ZnSO4", "ZnO", "Zinc sulfate", "sulfatului de zinc", "740-900 C"),
        ("CdSO4", "CdO", "Cadmium sulfate", "sulfatului de cadmiu", "900-1050 C"),
        ("CuSO4", "CuO", "Copper(II) sulfate", "sulfatului de cupru(II)", "650-800 C"),
        ("NiSO4", "NiO", "Nickel(II) sulfate", "sulfatului de nichel(II)", "750-850 C"),
        ("CoSO4", "CoO", "Cobalt(II) sulfate", "sulfatului de cobalt(II)", "750-900 C"),
        ("MnSO4", "MnO", "Manganese(II) sulfate", "sulfatului de mangan(II)", "850-1000 C"),
        ("PbSO4", "PbO", "Lead(II) sulfate", "sulfatului de plumb(II)", "1000-1150 C"),
        ("Al2(SO4)3", "Al2O3", "Aluminum sulfate", "sulfatului de aluminiu", "770-900 C"),
        ("Cr2(SO4)3", "Cr2O3", "Chromium(III) sulfate", "sulfatului de crom(III)", "650-800 C"),
        ("Fe2(SO4)3", "Fe2O3", "Iron(III) sulfate", "sulfatului de fier(III)", "600-750 C"),
        ("Ga2(SO4)3", "Ga2O3", "Gallium(III) sulfate", "sulfatului de galiu(III)", "650-800 C"),
        ("In2(SO4)3", "In2O3", "Indium(III) sulfate", "sulfatului de indiu(III)", "650-800 C"),
        ("Bi2(SO4)3", "Bi2O3", "Bismuth(III) sulfate", "sulfatului de bismut(III)", "600-800 C"),
        ("Sc2(SO4)3", "Sc2O3", "Scandium(III) sulfate", "sulfatului de scandiu(III)", "750-900 C"),
        ("Y2(SO4)3", "Y2O3", "Yttrium(III) sulfate", "sulfatului de ytriu(III)", "850-1050 C"),
        ("La2(SO4)3", "La2O3", "Lanthanum(III) sulfate", "sulfatului de lantan(III)", "950-1150 C"),
        ("Nd2(SO4)3", "Nd2O3", "Neodymium(III) sulfate", "sulfatului de neodim(III)", "900-1100 C"),
        ("Gd2(SO4)3", "Gd2O3", "Gadolinium(III) sulfate", "sulfatului de gadoliniu(III)", "900-1100 C"),
        ("Ti(SO4)2", "TiO2", "Titanium(IV) sulfate", "sulfatului de titan(IV)", "500-700 C"),
        ("Zr(SO4)2", "ZrO2", "Zirconium(IV) sulfate", "sulfatului de zirconiu(IV)", "700-850 C"),
        ("Sn(SO4)2", "SnO2", "Tin(IV) sulfate", "sulfatului de staniu(IV)", "550-750 C"),
        ("Ce(SO4)2", "CeO2", "Cerium(IV) sulfate", "sulfatului de ceriu(IV)", "650-850 C"),
        ("Th(SO4)2", "ThO2", "Thorium(IV) sulfate", "sulfatului de toriu(IV)", "750-950 C"),
    ] {
        em.push(
            &format!("thm_so4_{}", slugify(sulf)),
            format!("{en} thermal decomposition"),
            format!("Descompunerea termică a {ro_gen}"),
            Thermal,
            vec![s(sulf, "s")],
            vec![s(ox, "s"), s("SO3", "g")],
            false,
            format!("{temp}, furnace, fume hood"),
            format!("{temp}, cuptor, nișă"),
            format!("Anhydrous {sulf} evolves choking white-fuming SO3 gas leaving solid {ox}."),
            format!("{sulf} anhidru degajă SO3 gazos sufocant cu fum alb lăsând {ox} solid."),
        );
    }

    // Special sulfate thermal decompositions
    em.push(
        "thm_so4_feso4_nordhausen",
        "Iron(II) sulfate thermal decomposition (Nordhausen vitriol)".to_owned(),
        "Descompunerea termică a sulfatului de fier(II) (vitriol de Nordhausen)".to_owned(),
        Thermal,
        vec![s("FeSO4", "s")],
        vec![s("Fe2O3", "s"), s("SO2", "g"), s("SO3", "g")],
        false,
        "650-750 C, retort, fume hood".to_owned(),
        "650-750 C, retortă, nișă".to_owned(),
        "Historic sulfuric-acid route: FeSO4 yields brick-red Fe2O3 (caput mortuum), SO2, and fuming SO3.".to_owned(),
        "Metodă istorică: FeSO4 produce Fe2O3 roșu-cărămiziu, SO2 și SO3 fumegând.".to_owned(),
    );
    em.push(
        "thm_so4_ag2so4",
        "Silver sulfate thermal decomposition".to_owned(),
        "Descompunerea termică a sulfatului de argint".to_owned(),
        Thermal,
        vec![s("Ag2SO4", "s")],
        vec![s("Ag", "s"), s("SO2", "g"), s("O2", "g")],
        false,
        "1085-1150 C, fume hood".to_owned(),
        "1085-1150 C, nișă".to_owned(),
        "High-temperature decomposition yields metallic silver, pungent SO2, and O2.".to_owned(),
        "Descompunerea la temperatură înaltă produce argint metalic, SO2 înțepător și O2.".to_owned(),
    );
    em.push(
        "thm_so4_hgso4",
        "Mercury(II) sulfate thermal decomposition".to_owned(),
        "Descompunerea termică a sulfatului de mercur(II)".to_owned(),
        Thermal,
        vec![s("HgSO4", "s")],
        vec![s("Hg", "l"), s("SO2", "g"), s("O2", "g")],
        false,
        "450-600 C, fume hood".to_owned(),
        "450-600 C, nișă".to_owned(),
        "White HgSO4 decomposes cleanly into metallic mercury vapor/droplets, SO2, and O2.".to_owned(),
        "HgSO4 alb se descompune curat în mercur metalic, SO2 și O2.".to_owned(),
    );

    // Bisulfates -> Pyrosulfates + H2O, and Pyrosulfates -> Sulfates + SO3
    for &(sym, en, ro_m) in &[
        ("Li", "Lithium", "litiu"),
        ("Na", "Sodium", "sodiu"),
        ("K", "Potassium", "potasiu"),
        ("Rb", "Rubidium", "rubidiu"),
        ("Cs", "Cesium", "cesiu"),
    ] {
        let hso4 = format!("{sym}HSO4");
        let s2o7 = format!("{sym}2S2O7");
        let so4 = format!("{sym}2SO4");
        em.push(
            &format!("thm_hso4_{}", sym.to_ascii_lowercase()),
            format!("{en} bisulfate dehydration to pyrosulfate"),
            format!("Deshidratarea bisulfatului de {ro_m} la pirosulfat"),
            Thermal,
            vec![s(&hso4, "s")],
            vec![s(&s2o7, "s"), s("H2O", "g")],
            false,
            "250-350 C, fusion".to_owned(),
            "250-350 C, topire".to_owned(),
            format!("Molten {hso4} loses steam condensing into strongly acidic flux {s2o7}."),
            format!("{hso4} topit elimină abur condensând în fondantul acid {s2o7}."),
        );
        if sym != "Li" {
            em.push(
                &format!("thm_s2o7_{}", sym.to_ascii_lowercase()),
                format!("{en} pyrosulfate thermal decomposition"),
                format!("Descompunerea termică a pirosulfatului de {ro_m}"),
                Thermal,
                vec![s(&s2o7, "s")],
                vec![s(&so4, "s"), s("SO3", "g")],
                false,
                "500-650 C, fume hood".to_owned(),
                "500-650 C, nișă".to_owned(),
                format!("Molten {s2o7} evolves dense white SO3 fumes leaving neutral {so4}."),
                format!("{s2o7} topit degajă fum alb dens de SO3 lăsând {so4} neutru."),
            );
        }
    }

    // Sulfites -> Oxide + SO2
    for &(so3, ox, en, ro_gen, temp) in &[
        ("MgSO3", "MgO", "Magnesium sulfite", "sulfitului de magneziu", "450-650 C"),
        ("CaSO3", "CaO", "Calcium sulfite", "sulfitului de calciu", "650-800 C"),
        ("SrSO3", "SrO", "Strontium sulfite", "sulfitului de stronțiu", "700-850 C"),
        ("BaSO3", "BaO", "Barium sulfite", "sulfitului de bariu", "750-900 C"),
        ("ZnSO3", "ZnO", "Zinc sulfite", "sulfitului de zinc", "250-400 C"),
        ("CdSO3", "CdO", "Cadmium sulfite", "sulfitului de cadmiu", "350-500 C"),
        ("CuSO3", "CuO", "Copper(II) sulfite", "sulfitului de cupru(II)", "200-350 C"),
        ("MnSO3", "MnO", "Manganese(II) sulfite", "sulfitului de mangan(II)", "400-550 C"),
        ("FeSO3", "FeO", "Iron(II) sulfite", "sulfitului de fier(II)", "350-500 C, inert N2"),
        ("CoSO3", "CoO", "Cobalt(II) sulfite", "sulfitului de cobalt(II)", "350-500 C, inert N2"),
        ("NiSO3", "NiO", "Nickel(II) sulfite", "sulfitului de nichel(II)", "350-500 C"),
        ("PbSO3", "PbO", "Lead(II) sulfite", "sulfitului de plumb(II)", "500-650 C"),
    ] {
        em.push(
            &format!("thm_so3_{}", slugify(so3)),
            format!("{en} calcination"),
            format!("Calcinarea {ro_gen}"),
            Thermal,
            vec![s(so3, "s")],
            vec![s(ox, "s"), s("SO2", "g")],
            false,
            format!("{temp}, fume hood"),
            format!("{temp}, nișă").replace("inert N2", "N2 inert"),
            format!("Solid {so3} evolves pungent SO2 gas leaving solid {ox}."),
            format!("{so3} solid degajă SO2 gazos înțepător lăsând {ox} solid."),
        );
    }

    // Alkali sulfite thermal disproportionation: 4 M2SO3 -> 3 M2SO4 + M2S
    for &(sym, en, ro_m) in &[
        ("Li", "Lithium", "litiu"),
        ("Na", "Sodium", "sodiu"),
        ("K", "Potassium", "potasiu"),
        ("Rb", "Rubidium", "rubidiu"),
        ("Cs", "Cesium", "cesiu"),
    ] {
        let sulfite = format!("{sym}2SO3");
        let sulfate = format!("{sym}2SO4");
        let sulfide = format!("{sym}2S");
        em.push(
            &format!("thm_so3_disp_{}", sym.to_ascii_lowercase()),
            format!("{en} sulfite thermal disproportionation"),
            format!("Disproporționarea termică a sulfitului de {ro_m}"),
            Thermal,
            vec![s(&sulfite, "s")],
            vec![s(&sulfate, "s"), s(&sulfide, "s")],
            false,
            "600-750 C, oxygen-free inert vessel".to_owned(),
            "600-750 C, vas inert fără oxigen".to_owned(),
            format!("Anhydrous {sulfite} disproportionates cleanly into {sulfate} and {sulfide} without gas loss."),
            format!("{sulfite} anhidru se disproporționează curat în {sulfate} și {sulfide} fără degajare de gaz."),
        );
    }

    // Bisulfite -> Metabisulfite & Metabisulfite -> Sulfite + SO2 & Thiosulfate disproportionation
    for &(sym, en, ro_m) in &[("Na", "Sodium", "sodiu"), ("K", "Potassium", "potasiu")] {
        let hso3 = format!("{sym}HSO3");
        let s2o5 = format!("{sym}2S2O5");
        let so3 = format!("{sym}2SO3");
        let s2o3 = format!("{sym}2S2O3");
        let so4 = format!("{sym}2SO4");
        let s5 = format!("{sym}2S5");
        em.push(
            &format!("thm_hso3_{}", sym.to_ascii_lowercase()),
            format!("{en} bisulfite dehydration to metabisulfite"),
            format!("Deshidratarea bisulfitului de {ro_m} la metabisulfit"),
            Thermal,
            vec![s(&hso3, "s")],
            vec![s(&s2o5, "s"), s("H2O", "g")],
            true,
            "100-150 C, dry stream".to_owned(),
            "100-150 C, flux uscat".to_owned(),
            format!("Loses water condensing into white crystalline {s2o5}."),
            format!("Pierde apă condensând în {s2o5} alb cristalin."),
        );
        em.push(
            &format!("thm_s2o5_{}", sym.to_ascii_lowercase()),
            format!("{en} metabisulfite thermal decomposition"),
            format!("Descompunerea termică a metabisulfitului de {ro_m}"),
            Thermal,
            vec![s(&s2o5, "s")],
            vec![s(&so3, "s"), s("SO2", "g")],
            false,
            "150-250 C, fume hood".to_owned(),
            "150-250 C, nișă".to_owned(),
            format!("Solid {s2o5} releases sharp SO2 gas leaving white {so3}."),
            format!("{s2o5} solid degajă SO2 gazos înțepător lăsând {so3} alb."),
        );
        em.push(
            &format!("thm_s2o3_disp_{}", sym.to_ascii_lowercase()),
            format!("{en} thiosulfate thermal disproportionation"),
            format!("Disproporționarea termică a tiosulfatului de {ro_m}"),
            Thermal,
            vec![s(&s2o3, "s")],
            vec![s(&so4, "s"), s(&s5, "s")],
            false,
            "300-400 C, inert atmosphere".to_owned(),
            "300-400 C, atmosferă inertă".to_owned(),
            format!("Anhydrous {s2o3} disproportionates into {so4} and yellow-orange polysulfide {s5}."),
            format!("{s2o3} anhidru se disproporționează în {so4} și polisulfura galben-portocalie {s5}."),
        );
    }
}

fn emit_oxalate_decomps(em: &mut Emitter) {
    // 1. Alkali & alkaline-earth oxalates -> Carbonate + CO
    for &(ox, carb, en, ro_gen, temp) in &[
        ("Li2C2O4", "Li2CO3", "Lithium oxalate", "oxalatului de litiu", "450-550 C"),
        ("Na2C2O4", "Na2CO3", "Sodium oxalate", "oxalatului de sodiu", "450-560 C"),
        ("K2C2O4", "K2CO3", "Potassium oxalate", "oxalatului de potasiu", "500-600 C"),
        ("Rb2C2O4", "Rb2CO3", "Rubidium oxalate", "oxalatului de rubidiu", "500-600 C"),
        ("Cs2C2O4", "Cs2CO3", "Cesium oxalate", "oxalatului de cesiu", "500-600 C"),
        ("MgC2O4", "MgCO3", "Magnesium oxalate", "oxalatului de magneziu", "400-480 C"),
        ("CaC2O4", "CaCO3", "Calcium oxalate (TGA standard)", "oxalatului de calciu (etalon ATG)", "420-520 C"),
        ("SrC2O4", "SrCO3", "Strontium oxalate", "oxalatului de stronțiu", "450-550 C"),
        ("BaC2O4", "BaCO3", "Barium oxalate", "oxalatului de bariu", "450-550 C"),
    ] {
        em.push(
            &format!("thm_oxal_c_{}", slugify(ox)),
            format!("{en} thermal decomposition (to carbonate)"),
            format!("Descompunerea termică a {ro_gen} (la carbonat)"),
            Thermal,
            vec![s(ox, "s")],
            vec![s(carb, "s"), s("CO", "g")],
            false,
            format!("{temp}, fume hood"),
            format!("{temp}, nișă"),
            format!("Crisp mass-loss step evolving toxic CO gas and leaving white {carb}."),
            format!("Etapă netă de pierdere de masă cu degajare de CO toxic, lăsând {carb} alb."),
        );
    }

    // 2. Oxide-forming oxalates -> Oxide + CO + CO2
    for &(ox, oxide, en, ro_gen, temp) in &[
        ("BeC2O4", "BeO", "Beryllium oxalate", "oxalatului de beriliu", "320-450 C"),
        ("FeC2O4", "FeO", "Iron(II) oxalate", "oxalatului de fier(II)", "350-450 C, inert N2"),
        ("MnC2O4", "MnO", "Manganese(II) oxalate", "oxalatului de mangan(II)", "350-450 C, inert N2"),
        ("ZnC2O4", "ZnO", "Zinc oxalate", "oxalatului de zinc", "350-450 C"),
        ("SnC2O4", "SnO", "Tin(II) oxalate", "oxalatului de staniu(II)", "330-420 C, inert N2"),
        ("PbC2O4", "PbO", "Lead(II) oxalate", "oxalatului de plumb(II)", "350-450 C"),
        ("Al2(C2O4)3", "Al2O3", "Aluminum oxalate", "oxalatului de aluminiu", "350-500 C"),
        ("Cr2(C2O4)3", "Cr2O3", "Chromium(III) oxalate", "oxalatului de crom(III)", "350-500 C"),
        ("Fe2(C2O4)3", "Fe2O3", "Iron(III) oxalate", "oxalatului de fier(III)", "300-450 C"),
        ("Sc2(C2O4)3", "Sc2O3", "Scandium(III) oxalate", "oxalatului de scandiu(III)", "450-650 C"),
        ("Y2(C2O4)3", "Y2O3", "Yttrium(III) oxalate", "oxalatului de ytriu(III)", "500-700 C"),
        ("La2(C2O4)3", "La2O3", "Lanthanum(III) oxalate", "oxalatului de lantan(III)", "550-750 C"),
        ("Nd2(C2O4)3", "Nd2O3", "Neodymium(III) oxalate", "oxalatului de neodim(III)", "550-750 C"),
        ("Sm2(C2O4)3", "Sm2O3", "Samarium(III) oxalate", "oxalatului de samariu(III)", "550-750 C"),
        ("Eu2(C2O4)3", "Eu2O3", "Europium(III) oxalate", "oxalatului de europiu(III)", "550-750 C"),
        ("Gd2(C2O4)3", "Gd2O3", "Gadolinium(III) oxalate", "oxalatului de gadoliniu(III)", "550-750 C"),
        ("Dy2(C2O4)3", "Dy2O3", "Dysprosium(III) oxalate", "oxalatului de disprosiu(III)", "550-750 C"),
        ("Yb2(C2O4)3", "Yb2O3", "Ytterbium(III) oxalate", "oxalatului de yterbiu(III)", "550-750 C"),
        ("Bi2(C2O4)3", "Bi2O3", "Bismuth(III) oxalate", "oxalatului de bismut(III)", "300-450 C"),
        ("Th(C2O4)2", "ThO2", "Thorium(IV) oxalate", "oxalatului de toriu(IV)", "400-600 C"),
        ("Zr(C2O4)2", "ZrO2", "Zirconium(IV) oxalate", "oxalatului de zirconiu(IV)", "400-600 C"),
    ] {
        em.push(
            &format!("thm_oxal_ox_{}", slugify(ox)),
            format!("{en} thermal decomposition (to oxide)"),
            format!("Descompunerea termică a {ro_gen} (la oxid)"),
            Thermal,
            vec![s(ox, "s")],
            vec![s(oxide, "s"), s("CO", "g"), s("CO2", "g")],
            false,
            format!("{temp}, fume hood"),
            format!("{temp}, nișă").replace("inert N2", "N2 inert"),
            format!("Decomposes cleanly releasing equimolar CO and CO2 while leaving fine {oxide} powder."),
            format!("Se descompune curat degajând CO și CO2 echimolar, lăsând pulbere fină de {oxide}."),
        );
    }

    // 3. Easily reduced metal oxalates -> Metal + 2 CO2 (inert atmosphere)
    for &(ox, met, m_ph, en, ro_gen, temp) in &[
        ("CuC2O4", "Cu", "s", "Copper(II) oxalate", "oxalatului de cupru(II)", "280-350 C, inert N2"),
        ("NiC2O4", "Ni", "s", "Nickel(II) oxalate", "oxalatului de nichel(II)", "330-420 C, inert N2"),
        ("CoC2O4", "Co", "s", "Cobalt(II) oxalate", "oxalatului de cobalt(II)", "350-430 C, inert N2"),
        ("CdC2O4", "Cd", "s", "Cadmium oxalate", "oxalatului de cadmiu", "350-420 C, inert N2"),
        ("HgC2O4", "Hg", "l", "Mercury(II) oxalate", "oxalatului de mercur(II)", "160-220 C, fume hood"),
        ("Ag2C2O4", "Ag", "s", "Silver oxalate", "oxalatului de argint", "140-180 C (caution: deflagrates)"),
        ("UO2C2O4", "UO2", "s", "Uranyl oxalate", "oxalatului de uranil", "350-450 C, inert N2"),
    ] {
        em.push(
            &format!("thm_oxal_met_{}", slugify(ox)),
            format!("{en} thermal decomposition"),
            format!("Descompunerea termică a {ro_gen}"),
            Decomposition,
            vec![s(ox, "s")],
            vec![s(met, m_ph), s("CO2", "g")],
            false,
            temp.to_owned(),
            temp.replace("inert N2", "N2 inert")
                .replace("fume hood", "nișă")
                .replace("caution: deflagrates", "atenție: deflagrează"),
            format!("Internal redox cleavage evolves pure CO2 leaving finely divided {met}."),
            format!("Scindarea redox internă degajă CO2 pur lăsând {met} fin divizat."),
        );
    }
}

fn emit_oxyhalogen_peroxide_oxide_decomps(em: &mut Emitter) {
    // Chlorates -> Chloride + O2 (KClO3 is curated)
    for &(sym, q, en, ro_m) in &[
        ("Li", 1, "Lithium", "litiu"),
        ("Na", 1, "Sodium", "sodiu"),
        ("Rb", 1, "Rubidium", "rubidiu"),
        ("Cs", 1, "Cesium", "cesiu"),
        ("Ag", 1, "Silver", "argint"),
        ("Mg", 2, "Magnesium", "magneziu"),
        ("Ca", 2, "Calcium", "calciu"),
        ("Sr", 2, "Strontium", "stronțiu"),
        ("Ba", 2, "Barium", "bariu"),
        ("Zn", 2, "Zinc", "zinc"),
        ("Cd", 2, "Cadmium", "cadmiu"),
        ("Pb", 2, "Lead(II)", "plumb(II)"),
    ] {
        let reactant = ionic_formula(sym, q, "ClO3", 1);
        let prod = ionic_formula(sym, q, "Cl", 1);
        em.push(
            &format!("thm_clo3_{}", slugify(&reactant)),
            format!("{en} chlorate thermal decomposition"),
            format!("Descompunerea termică a cloratului de {ro_m}"),
            Thermal,
            vec![s(&reactant, "s")],
            vec![s(&prod, "s"), s("O2", "g")],
            false,
            "300-450 C (lower with MnO2 catalyst)".to_owned(),
            "300-450 C (mai jos cu catalizator MnO2)".to_owned(),
            format!("Molten {reactant} effervesces pure oxygen gas leaving solid {prod}."),
            format!("{reactant} topit degajă efervescent oxigen gazos pur lăsând {prod} solid."),
        );
    }

    // Chlorate disproportionation: 4 MClO3 -> 3 MClO4 + MCl
    for &(sym, en, ro_m) in &[
        ("Na", "Sodium", "sodiu"),
        ("K", "Potassium", "potasiu"),
        ("Rb", "Rubidium", "rubidiu"),
        ("Cs", "Cesium", "cesiu"),
    ] {
        let clo3 = format!("{sym}ClO3");
        let clo4 = format!("{sym}ClO4");
        let cl = format!("{sym}Cl");
        em.push(
            &format!("thm_clo3_disp_{}", sym.to_ascii_lowercase()),
            format!("{en} chlorate thermal disproportionation to perchlorate"),
            format!("Disproporționarea termică a cloratului de {ro_m} la perclorat"),
            Thermal,
            vec![s(&clo3, "s")],
            vec![s(&clo4, "s"), s(&cl, "s")],
            false,
            "380-420 C, uncatalyzed gentle heating".to_owned(),
            "380-420 C, încălzire blândă necatalizată".to_owned(),
            format!("Without catalyst, {clo3} disproportionates cleanly into {clo4} and {cl}."),
            format!("Fără catalizator, {clo3} se disproporționează curat în {clo4} și {cl}."),
        );
    }

    // Perchlorates -> Chloride + O2
    for &(sym, q, en, ro_m) in &[
        ("Li", 1, "Lithium", "litiu"),
        ("Na", 1, "Sodium", "sodiu"),
        ("K", 1, "Potassium", "potasiu"),
        ("Rb", 1, "Rubidium", "rubidiu"),
        ("Cs", 1, "Cesium", "cesiu"),
        ("Ag", 1, "Silver", "argint"),
        ("Mg", 2, "Magnesium", "magneziu"),
        ("Ca", 2, "Calcium", "calciu"),
        ("Sr", 2, "Strontium", "stronțiu"),
        ("Ba", 2, "Barium", "bariu"),
    ] {
        let reactant = ionic_formula(sym, q, "ClO4", 1);
        let prod = ionic_formula(sym, q, "Cl", 1);
        em.push(
            &format!("thm_clo4_{}", slugify(&reactant)),
            format!("{en} perchlorate thermal decomposition"),
            format!("Descompunerea termică a percloratului de {ro_m}"),
            Thermal,
            vec![s(&reactant, "s")],
            vec![s(&prod, "s"), s("O2", "g")],
            false,
            "450-600 C".to_owned(),
            "450-600 C".to_owned(),
            format!("High-oxygen-density {reactant} liberates large volumes of O2 leaving {prod}."),
            format!("{reactant} bogat în oxigen eliberează volume mari de O2 lăsând {prod}."),
        );
    }

    // Ammonium perchlorate (solid rocket booster oxidizer)
    em.push(
        "dec_nh4clo4_rocket",
        "Ammonium perchlorate thermal decomposition (solid propellant)".to_owned(),
        "Descompunerea termică a percloratului de amoniu (propulsant solid)".to_owned(),
        Decomposition,
        vec![s("NH4ClO4", "s")],
        vec![s("N2", "g"), s("Cl2", "g"), s("O2", "g"), s("H2O", "g")],
        false,
        ">300 C, rapid exothermic decomposition".to_owned(),
        ">300 C, descompunere exotermă rapidă".to_owned(),
        "White crystalline oxidizer converts completely into hot expanding N2, Cl2, O2, and steam.".to_owned(),
        "Oxidantul alb cristalin se transformă complet în gaze fierbinți N2, Cl2, O2 și abur.".to_owned(),
    );

    // Bromates -> Bromide + O2 and Bromates -> Oxide + Br2 + O2
    for &(sym, q, en, ro_m) in &[
        ("Li", 1, "Lithium", "litiu"),
        ("Na", 1, "Sodium", "sodiu"),
        ("K", 1, "Potassium", "potasiu"),
        ("Rb", 1, "Rubidium", "rubidiu"),
        ("Cs", 1, "Cesium", "cesiu"),
        ("Ag", 1, "Silver", "argint"),
        ("Ca", 2, "Calcium", "calciu"),
        ("Sr", 2, "Strontium", "stronțiu"),
        ("Ba", 2, "Barium", "bariu"),
    ] {
        let reactant = ionic_formula(sym, q, "BrO3", 1);
        let prod = ionic_formula(sym, q, "Br", 1);
        em.push(
            &format!("thm_bro3_{}", slugify(&reactant)),
            format!("{en} bromate thermal decomposition"),
            format!("Descompunerea termică a bromatului de {ro_m}"),
            Thermal,
            vec![s(&reactant, "s")],
            vec![s(&prod, "s"), s("O2", "g")],
            false,
            "330-420 C".to_owned(),
            "330-420 C".to_owned(),
            format!("Exothermic release of oxygen gas leaves solid white {prod}."),
            format!("Eliberarea exotermă de oxigen gazos lasă {prod} solid alb."),
        );
    }
    for &(sym, en, ro_m) in &[
        ("Mg", "Magnesium", "magneziu"),
        ("Zn", "Zinc", "zinc"),
        ("Pb", "Lead(II)", "plumb(II)"),
    ] {
        let reactant = format!("{sym}(BrO3)2");
        let ox = format!("{sym}O");
        em.push(
            &format!("thm_bro3_ox_{}", sym.to_ascii_lowercase()),
            format!("{en} bromate thermal decomposition (to oxide)"),
            format!("Descompunerea termică a bromatului de {ro_m} (la oxid)"),
            Thermal,
            vec![s(&reactant, "s")],
            vec![s(&ox, "s"), s("Br2", "g"), s("O2", "g")],
            false,
            "250-380 C, fume hood".to_owned(),
            "250-380 C, nișă".to_owned(),
            format!("Evolves red-brown Br2 vapor and O2 leaving solid {ox}."),
            format!("Degajă vapori brun-roșcați de Br2 și O2 lăsând {ox} solid."),
        );
    }

    // Iodates & Periodates
    for &(sym, en, ro_m) in &[
        ("Na", "Sodium", "sodiu"),
        ("K", "Potassium", "potasiu"),
        ("Rb", "Rubidium", "rubidiu"),
        ("Cs", "Cesium", "cesiu"),
        ("Ag", "Silver", "argint"),
    ] {
        let io3 = format!("{sym}IO3");
        let iod = format!("{sym}I");
        em.push(
            &format!("thm_io3_{}", sym.to_ascii_lowercase()),
            format!("{en} iodate thermal decomposition"),
            format!("Descompunerea termică a iodatului de {ro_m}"),
            Thermal,
            vec![s(&io3, "s")],
            vec![s(&iod, "s"), s("O2", "g")],
            false,
            "500-600 C".to_owned(),
            "500-600 C".to_owned(),
            format!("High-temperature decomposition evolves O2 gas leaving {iod}."),
            format!("Descompunerea la temperatură înaltă degajă O2 gazos lăsând {iod}."),
        );
    }
    for &(sym, en, ro_m) in &[
        ("Mg", "Magnesium", "magneziu"),
        ("Zn", "Zinc", "zinc"),
        ("Cu", "Copper(II)", "cupru(II)"),
        ("Ni", "Nickel(II)", "nichel(II)"),
        ("Cd", "Cadmium", "cadmiu"),
        ("Pb", "Lead(II)", "plumb(II)"),
    ] {
        let io3 = format!("{sym}(IO3)2");
        let ox = format!("{sym}O");
        em.push(
            &format!("thm_io3_ox_{}", sym.to_ascii_lowercase()),
            format!("{en} iodate thermal decomposition (to oxide)"),
            format!("Descompunerea termică a iodatului de {ro_m} (la oxid)"),
            Thermal,
            vec![s(&io3, "s")],
            vec![s(&ox, "s"), s("I2", "g"), s("O2", "g")],
            false,
            "450-650 C, fume hood".to_owned(),
            "450-650 C, nișă".to_owned(),
            format!("Releases dense violet I2 vapor and O2 leaving solid {ox}."),
            format!("Eliberează vapori denși violeți de I2 și O2 lăsând {ox} solid."),
        );
    }
    em.push(
        "thm_io3_ba_rammelsberg",
        "Barium iodate thermal conversion to paraperiodate (Rammelsberg)".to_owned(),
        "Conversia termică a iodatului de bariu la paraperiodat (Rammelsberg)".to_owned(),
        Thermal,
        vec![s("Ba(IO3)2", "s")],
        vec![s("Ba5(IO6)2", "s"), s("I2", "g"), s("O2", "g")],
        false,
        "600-850 C, fume hood".to_owned(),
        "600-850 C, nișă".to_owned(),
        "Classic route to periodates: white Ba(IO3)2 releases violet I2 and O2 leaving Ba5(IO6)2.".to_owned(),
        "Rută clasică spre periodați: Ba(IO3)2 alb degajă I2 violet și O2 lăsând Ba5(IO6)2.".to_owned(),
    );
    for &(sym, en, ro_m) in &[
        ("Na", "Sodium", "sodiu"),
        ("K", "Potassium", "potasiu"),
        ("Rb", "Rubidium", "rubidiu"),
        ("Cs", "Cesium", "cesiu"),
    ] {
        let io4 = format!("{sym}IO4");
        let io3 = format!("{sym}IO3");
        em.push(
            &format!("thm_io4_{}", sym.to_ascii_lowercase()),
            format!("{en} metaperiodate thermal decomposition"),
            format!("Descompunerea termică a metaperiodatului de {ro_m}"),
            Thermal,
            vec![s(&io4, "s")],
            vec![s(&io3, "s"), s("O2", "g")],
            false,
            "280-330 C".to_owned(),
            "280-330 C".to_owned(),
            format!("Exothermically expels O2 leaving white crystalline {io3}."),
            format!("Elimină exoterm O2 lăsând {io3} alb cristalin."),
        );
    }

    // Chlorites & Hypochlorites
    for &(sym, en, ro_m) in &[("Na", "Sodium", "sodiu"), ("K", "Potassium", "potasiu")] {
        let clo2 = format!("{sym}ClO2");
        let clo3 = format!("{sym}ClO3");
        let clo = format!("{sym}ClO");
        let cl = format!("{sym}Cl");
        em.push(
            &format!("thm_clo2_disp_{}", sym.to_ascii_lowercase()),
            format!("{en} chlorite thermal disproportionation"),
            format!("Disproporționarea termică a cloritului de {ro_m}"),
            Thermal,
            vec![s(&clo2, "s")],
            vec![s(&clo3, "s"), s(&cl, "s")],
            false,
            "180-220 C".to_owned(),
            "180-220 C".to_owned(),
            format!("Exothermic disproportionation converts {clo2} into {clo3} and {cl}."),
            format!("Disproporționarea exotermă transformă {clo2} în {clo3} și {cl}."),
        );
        em.push(
            &format!("thm_clo_disp_{}", sym.to_ascii_lowercase()),
            format!("{en} hypochlorite thermal disproportionation"),
            format!("Disproporționarea termică a hipocloritului de {ro_m}"),
            Thermal,
            vec![s(&clo, "aq")],
            vec![s(&clo3, "aq"), s(&cl, "aq")],
            false,
            "70-90 C, warm aqueous solution".to_owned(),
            "70-90 C, soluție apoasă caldă".to_owned(),
            format!("Heated bleach disproportionates cleanly into chlorate {clo3} and chloride {cl}."),
            format!("Soluția încălzită de hipoclorit se disproporționează curat în clorat {clo3} și clorură {cl}."),
        );
    }
    em.push(
        "thm_caclo2_o2",
        "Calcium hypochlorite thermal decomposition".to_owned(),
        "Descompunerea termică a hipocloritului de calciu".to_owned(),
        Thermal,
        vec![s("Ca(ClO)2", "s")],
        vec![s("CaCl2", "s"), s("O2", "g")],
        false,
        "175-220 C, exothermic".to_owned(),
        "175-220 C, exotermă".to_owned(),
        "White bleaching powder releases oxygen gas exothermically leaving CaCl2.".to_owned(),
        "Pulberea albă de înălbire eliberează oxigen gazos exoterm lăsând CaCl2.".to_owned(),
    );

    // Peroxides & Superoxides -> Oxide/Peroxide + O2
    for &(perox, ox, en, ro_gen, temp) in &[
        ("Li2O2", "Li2O", "Lithium peroxide", "peroxidului de litiu", "300-350 C"),
        ("Na2O2", "Na2O", "Sodium peroxide", "peroxidului de sodiu", "460-650 C"),
        ("K2O2", "K2O", "Potassium peroxide", "peroxidului de potasiu", "500-650 C"),
        ("Rb2O2", "Rb2O", "Rubidium peroxide", "peroxidului de rubidiu", "500-650 C"),
        ("Cs2O2", "Cs2O", "Cesium peroxide", "peroxidului de cesiu", "500-650 C"),
        ("MgO2", "MgO", "Magnesium peroxide", "peroxidului de magneziu", "350-400 C"),
        ("CaO2", "CaO", "Calcium peroxide", "peroxidului de calciu", "350-400 C"),
        ("SrO2", "SrO", "Strontium peroxide", "peroxidului de stronțiu", "400-500 C"),
        ("BaO2", "BaO", "Barium peroxide (Brin O2 release)", "peroxidului de bariu (eliberare O2 Brin)", "700-800 C"),
        ("ZnO2", "ZnO", "Zinc peroxide", "peroxidului de zinc", "200-250 C"),
        ("CdO2", "CdO", "Cadmium peroxide", "peroxidului de cadmiu", "180-220 C"),
        ("NaO2", "Na2O2", "Sodium superoxide", "superoxidului de sodiu", "100-250 C"),
        ("KO2", "K2O2", "Potassium superoxide", "superoxidului de potasiu", "400-500 C"),
        ("RbO2", "Rb2O2", "Rubidium superoxide", "superoxidului de rubidiu", "400-500 C"),
        ("CsO2", "Cs2O2", "Cesium superoxide", "superoxidului de cesiu", "400-500 C"),
    ] {
        em.push(
            &format!("thm_perox_{}", slugify(perox)),
            format!("{en} thermal decomposition"),
            format!("Descompunerea termică a {ro_gen}"),
            Thermal,
            vec![s(perox, "s")],
            vec![s(ox, "s"), s("O2", "g")],
            perox == "BaO2",
            temp.to_owned(),
            temp.to_owned(),
            format!("Releases pure O2 gas smoothly converting {perox} into solid {ox}."),
            format!("Degajă lin O2 gazos pur transformând {perox} în {ox} solid."),
        );
    }

    // Persulfates & Permanganates
    for &(sym, en, ro_m) in &[
        ("Na", "Sodium", "sodiu"),
        ("K", "Potassium", "potasiu"),
        ("Rb", "Rubidium", "rubidiu"),
        ("Cs", "Cesium", "cesiu"),
        ("NH4", "Ammonium", "amoniu"),
    ] {
        let s2o8 = ionic_formula(sym, 1, "S2O8", 2);
        let s2o7 = ionic_formula(sym, 1, "S2O7", 2);
        em.push(
            &format!("thm_s2o8_{}", slugify(&s2o8)),
            format!("{en} peroxydisulfate (persulfate) thermal decomposition"),
            format!("Descompunerea termică a persulfatului de {ro_m}"),
            Thermal,
            vec![s(&s2o8, "s")],
            vec![s(&s2o7, "s"), s("O2", "g")],
            false,
            "120-200 C".to_owned(),
            "120-200 C".to_owned(),
            format!("Cleavage of the O-O peroxo bridge evolves O2 leaving {s2o7}."),
            format!("Scindarea punții peroxidice O-O degajă O2 lăsând {s2o7}."),
        );
    }
    for &(sym, en, ro_m) in &[
        ("Na", "Sodium", "sodiu"),
        ("Rb", "Rubidium", "rubidiu"),
        ("Cs", "Cesium", "cesiu"),
    ] {
        let pmn = format!("{sym}MnO4");
        let mn = format!("{sym}2MnO4");
        em.push(
            &format!("thm_mno4_{}", sym.to_ascii_lowercase()),
            format!("{en} permanganate thermal decomposition"),
            format!("Descompunerea termică a permanganatului de {ro_m}"),
            Thermal,
            vec![s(&pmn, "s")],
            vec![s(&mn, "s"), s("MnO2", "s"), s("O2", "g")],
            false,
            "170-260 C".to_owned(),
            "170-260 C".to_owned(),
            format!("Purple {pmn} crackles releasing pure O2 and dark green-black {mn}/MnO2."),
            format!("{pmn} violet trosnește degajând O2 pur și reziduu verde-negru de {mn}/MnO2."),
        );
    }
    em.push(
        "thm_mno4_ba",
        "Barium permanganate thermal decomposition".to_owned(),
        "Descompunerea termică a permanganatului de bariu".to_owned(),
        Thermal,
        vec![s("Ba(MnO4)2", "s")],
        vec![s("BaMnO4", "s"), s("MnO2", "s"), s("O2", "g")],
        false,
        "200-280 C".to_owned(),
        "200-280 C".to_owned(),
        "Dark violet crystals evolve O2 forming dark-green BaMnO4 and black MnO2.".to_owned(),
        "Cristalele violet închis degajă O2 formând BaMnO4 verde închis și MnO2 negru.".to_owned(),
    );

    // Higher metal & nonmetal oxide thermal O2 loss
    struct OxDecomp {
        react: (&'static str, &'static str),
        prod: (&'static str, &'static str),
        cat: ReactionCategory,
        rev: bool,
        name_en: &'static str,
        name_ro: &'static str,
        temp: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const OX_DECOMPS: &[OxDecomp] = &[
        OxDecomp { react: ("PbO2", "s"), prod: ("Pb3O4", "s"), cat: Thermal, rev: false, name_en: "Lead(IV) oxide partial thermal decomposition (to minium)", name_ro: "Descompunerea termică parțială a dioxidului de plumb (la miniu)", temp: "300-400 C", obs_en: "Dark-brown PbO2 releases O2 turning bright orange-red Pb3O4.", obs_ro: "PbO2 brun închis degajă O2 devenind Pb3O4 roșu-portocaliu aprins." },
        OxDecomp { react: ("Pb3O4", "s"), prod: ("PbO", "s"), cat: Thermal, rev: true, name_en: "Red lead (minium) thermal decomposition", name_ro: "Descompunerea termică a miniului de plumb", temp: "550-600 C", obs_en: "Orange-red Pb3O4 loses O2 converting to yellow litharge (PbO).", obs_ro: "Pb3O4 roșu-portocaliu pierde O2 trecând în litargă galbenă (PbO)." },
        OxDecomp { react: ("PbO2", "s"), prod: ("PbO", "s"), cat: Thermal, rev: false, name_en: "Lead(IV) oxide complete thermal decomposition", name_ro: "Descompunerea termică completă a dioxidului de plumb", temp: "600-650 C", obs_en: "Dark-brown PbO2 evolves O2 leaving yellow PbO.", obs_ro: "PbO2 brun închis degajă O2 lăsând PbO galben." },
        OxDecomp { react: ("MnO2", "s"), prod: ("Mn2O3", "s"), cat: Thermal, rev: false, name_en: "Manganese(IV) oxide thermal reduction (stage 1)", name_ro: "Descompunerea termică a dioxidului de mangan (etapa 1)", temp: "530-600 C", obs_en: "Black pyrolusite loses O2 converting into dark-brown Mn2O3.", obs_ro: "Piroluzita neagră pierde O2 trecând în Mn2O3 brun închis." },
        OxDecomp { react: ("Mn2O3", "s"), prod: ("Mn3O4", "s"), cat: Thermal, rev: false, name_en: "Manganese(III) oxide thermal reduction (to hausmannite)", name_ro: "Descompunerea termică a oxidului de mangan(III) (la hausmanit)", temp: "940-1000 C", obs_en: "Evolves oxygen gas transforming Mn2O3 into spinel Mn3O4.", obs_ro: "Degajă oxigen gazos transformând Mn2O3 în spinel Mn3O4." },
        OxDecomp { react: ("MnO2", "s"), prod: ("Mn3O4", "s"), cat: Thermal, rev: false, name_en: "Manganese(IV) oxide high-temp decomposition (to Mn3O4)", name_ro: "Descompunerea la temperatură înaltă a MnO2 (la Mn3O4)", temp: "950-1050 C", obs_en: "Black MnO2 expels O2 leaving reddish-black hausmannite Mn3O4.", obs_ro: "MnO2 negru elimină O2 lăsând hausmanit negru-roșiatic Mn3O4." },
        OxDecomp { react: ("CuO", "s"), prod: ("Cu2O", "s"), cat: Thermal, rev: true, name_en: "Copper(II) oxide high-temp thermal dissociation", name_ro: "Disocierea termică la temperatură înaltă a oxidului de cupru(II)", temp: "1026-1100 C", obs_en: "Black CuO loses O2 at white heat forming red cuprite (Cu2O).", obs_ro: "CuO negru pierde O2 la incandescență formând cuprit roșu (Cu2O)." },
        OxDecomp { react: ("CrO3", "s"), prod: ("Cr2O3", "s"), cat: Thermal, rev: false, name_en: "Chromium(VI) oxide thermal decomposition", name_ro: "Descompunerea termică a trioxidului de crom", temp: "250-420 C", obs_en: "Crimson CrO3 melts and loses oxygen yielding green refractory Cr2O3.", obs_ro: "CrO3 roșu-carmin se topește și pierde oxigen dând Cr2O3 verde refractar." },
        OxDecomp { react: ("Co3O4", "s"), prod: ("CoO", "s"), cat: Thermal, rev: true, name_en: "Cobalt(II,III) oxide thermal reduction", name_ro: "Descompunerea termică a oxidului de cobalt(II,III)", temp: "900-950 C", obs_en: "Black spinel Co3O4 releases O2 converting to olive-green CoO.", obs_ro: "Spinelul negru Co3O4 eliberează O2 trecând în CoO verde-măsliniu." },
        OxDecomp { react: ("Fe2O3", "s"), prod: ("Fe3O4", "s"), cat: Thermal, rev: true, name_en: "Hematite high-temperature thermal reduction (to magnetite)", name_ro: "Reducerea termică a hematitei la temperatură înaltă (la magnetită)", temp: "1390-1450 C", obs_en: "Red Fe2O3 loses oxygen at extreme temperature forming black magnetic Fe3O4.", obs_ro: "Fe2O3 roșu pierde oxigen la temperatură extremă formând Fe3O4 negru magnetic." },
        OxDecomp { react: ("UO3", "s"), prod: ("U3O8", "s"), cat: Thermal, rev: false, name_en: "Uranium(VI) oxide thermal decomposition", name_ro: "Descompunerea termică a trioxidului de uraniu", temp: "600-700 C", obs_en: "Orange-yellow UO3 loses O2 turning dark olive-green U3O8.", obs_ro: "UO3 galben-portocaliu pierde O2 devenind U3O8 verde-măsliniu închis." },
        OxDecomp { react: ("Tl2O3", "s"), prod: ("Tl2O", "s"), cat: Thermal, rev: false, name_en: "Thallium(III) oxide thermal decomposition", name_ro: "Descompunerea termică a oxidului de taliu(III)", temp: "700-800 C", obs_en: "Brown Tl2O3 loses O2 yielding black thallium(I) oxide.", obs_ro: "Tl2O3 brun pierde O2 producând oxid de taliu(I) negru." },
        OxDecomp { react: ("Sb2O5", "s"), prod: ("Sb2O4", "s"), cat: Thermal, rev: false, name_en: "Antimony(V) oxide thermal decomposition", name_ro: "Descompunerea termică a pentaoxidului de stibiu", temp: "700-900 C", obs_en: "Pale-yellow Sb2O5 evolves O2 yielding white mixed-valence Sb2O4.", obs_ro: "Sb2O5 galben pal degajă O2 producând Sb2O4 alb cu valență mixtă." },
        OxDecomp { react: ("As2O5", "s"), prod: ("As2O3", "s"), cat: Thermal, rev: false, name_en: "Arsenic(V) oxide thermal decomposition", name_ro: "Descompunerea termică a pentaoxidului de arsen", temp: "315-400 C, fume hood", obs_en: "White As2O5 releases oxygen subliming toxic white As2O3.", obs_ro: "As2O5 alb eliberează oxigen sublimând As2O3 alb toxic." },
        OxDecomp { react: ("PdO", "s"), prod: ("Pd", "s"), cat: Thermal, rev: true, name_en: "Palladium(II) oxide thermal decomposition", name_ro: "Descompunerea termică a oxidului de paladiu(II)", temp: "800-880 C", obs_en: "Black PdO dissociates cleanly into lustrous silvery Pd metal and O2.", obs_ro: "PdO negru disociază curat în paladiu metalic argintiu lucios și O2." },
        OxDecomp { react: ("PtO2", "s"), prod: ("Pt", "s"), cat: Thermal, rev: false, name_en: "Platinum(IV) oxide (Adams catalyst) decomposition", name_ro: "Descompunerea termică a dioxidului de platină", temp: "450-550 C", obs_en: "Dark-brown PtO2 releases O2 leaving finely divided metallic platinum.", obs_ro: "PtO2 brun închis degajă O2 lăsând platină metalică fin divizată." },
        OxDecomp { react: ("Au2O3", "s"), prod: ("Au", "s"), cat: Thermal, rev: false, name_en: "Gold(III) oxide thermal decomposition", name_ro: "Descompunerea termică a oxidului de aur(III)", temp: "160-290 C", obs_en: "Reddish-brown Au2O3 gently releases O2 leaving gleaming yellow gold.", obs_ro: "Au2O3 brun-roșcat eliberează blând O2 lăsând aur galben strălucitor." },
        OxDecomp { react: ("Rh2O3", "s"), prod: ("Rh", "s"), cat: Thermal, rev: false, name_en: "Rhodium(III) oxide thermal decomposition", name_ro: "Descompunerea termică a oxidului de rodiu(III)", temp: "1050-1150 C", obs_en: "Dark-gray Rh2O3 dissociates at high heat into metallic rhodium and O2.", obs_ro: "Rh2O3 gri închis disociază la temperatură înaltă în rodiu metalic și O2." },
        OxDecomp { react: ("IrO2", "s"), prod: ("Ir", "s"), cat: Thermal, rev: false, name_en: "Iridium(IV) oxide thermal decomposition", name_ro: "Descompunerea termică a dioxidului de iridiu", temp: "1100-1150 C", obs_en: "Blue-black IrO2 loses oxygen leaving refractory iridium metal.", obs_ro: "IrO2 albastru-negru pierde oxigen lăsând iridiu metalic refractar." },
        OxDecomp { react: ("SeO3", "s"), prod: ("SeO2", "s"), cat: Thermal, rev: false, name_en: "Selenium trioxide thermal decomposition", name_ro: "Descompunerea termică a trioxidului de seleniu", temp: "180-200 C", obs_en: "White SeO3 releases O2 leaving white crystalline SeO2 needles.", obs_ro: "SeO3 alb eliberează O2 lăsând ace albe cristaline de SeO2." },
        OxDecomp { react: ("I2O5", "s"), prod: ("I2", "g"), cat: Thermal, rev: false, name_en: "Diiodine pentoxide thermal decomposition", name_ro: "Descompunerea termică a pentoxidului de diiod", temp: "300-350 C, fume hood", obs_en: "White I2O5 abruptly decomposes into dense violet iodine vapor and O2.", obs_ro: "I2O5 alb se descompune brusc în vapori violeți denși de iod și O2." },
        OxDecomp { react: ("N2O5", "g"), prod: ("NO2", "g"), cat: Decomposition, rev: false, name_en: "Dinitrogen pentoxide first-order decomposition", name_ro: "Descompunerea de ordinul întâi a pentoxidului de diazot", temp: "25-60 C, classic kinetics", obs_en: "Colorless N2O5 gas turns progressively brown as NO2 and O2 form.", obs_ro: "N2O5 gazos incolor devine treptat brun pe măsură ce se formează NO2 și O2." },
        OxDecomp { react: ("NO2", "g"), prod: ("NO", "g"), cat: Decomposition, rev: true, name_en: "Nitrogen dioxide thermal dissociation", name_ro: "Disocierea termică a dioxidului de azot", temp: "150-620 C", obs_en: "Reddish-brown NO2 gas fades completely colorless above 620 C.", obs_ro: "NO2 gazos brun-roșcat se decolorează complet peste 620 C." },
        OxDecomp { react: ("N2O", "g"), prod: ("N2", "g"), cat: Decomposition, rev: false, name_en: "Nitrous oxide thermal decomposition", name_ro: "Descompunerea termică a protoxidului de azot", temp: "550-700 C (or Ru/Rh catalyst)", obs_en: "Exothermic cleavage releases N2 and O2 (relights glowing splint).", obs_ro: "Scindarea exotermă eliberează N2 și O2 (reaprinde așchia cu jar)." },
        OxDecomp { react: ("O3", "g"), prod: ("O2", "g"), cat: Decomposition, rev: false, name_en: "Ozone decomposition to dioxygen", name_ro: "Descompunerea ozonului în oxigen diatomic", temp: "25-250 C or MnO2/UV", obs_en: "Pale-blue sharp-smelling ozone decays exothermically into odorless O2.", obs_ro: "Ozonul albastru pal cu miros înțepător se descompune exoterm în O2 inodor." },
        OxDecomp { react: ("ClO2", "g"), prod: ("Cl2", "g"), cat: Decomposition, rev: false, name_en: "Chlorine dioxide explosive decomposition", name_ro: "Descompunerea explozivă a dioxidului de clor", temp: "Sunlight, spark, or >45 C", obs_en: "Yellow-green ClO2 gas decomposes sharply with a flash into Cl2 and O2.", obs_ro: "ClO2 gazos galben-verzui se descompune brusc cu străfulgerare în Cl2 și O2." },
        OxDecomp { react: ("Cl2O7", "l"), prod: ("Cl2", "g"), cat: Decomposition, rev: false, name_en: "Dichlorine heptoxide decomposition", name_ro: "Descompunerea heptoxidului de diclor", temp: ">80 C or shock", obs_en: "Colorless oil detonates into yellow-green Cl2 and O2.", obs_ro: "Lichidul uleios incolor detonează în Cl2 galben-verzui și O2." },
        OxDecomp { react: ("SO3", "g"), prod: ("SO2", "g"), cat: Thermal, rev: true, name_en: "Sulfur trioxide high-temperature dissociation", name_ro: "Disocierea la temperatură înaltă a trioxidului de sulf", temp: "700-950 C, catalyst", obs_en: "Endothermic splitting of SO3 into SO2 and O2 (solar-thermochemical step).", obs_ro: "Scindarea endotermă a SO3 în SO2 și O2 (etapă termochimică)." },
    ];

    for o in OX_DECOMPS {
        let mut prods = vec![s(o.prod.0, o.prod.1)];
        if o.prod.0 != "O2" {
            prods.push(s("O2", "g"));
        }
        em.push(
            &format!("thm_oxd_{}_{}", slugify(o.react.0), slugify(o.prod.0)),
            o.name_en.to_owned(),
            o.name_ro.to_owned(),
            o.cat,
            vec![s(o.react.0, o.react.1)],
            prods,
            o.rev,
            o.temp.to_owned(),
            o.temp.replace("fume hood", "nișă")
                .replace("classic kinetics", "cinetică clasică")
                .replace("or Ru/Rh catalyst", "sau catalizator Ru/Rh")
                .replace("or MnO2/UV", "sau MnO2/UV")
                .replace("Sunlight, spark, or >45 C", "Lumină solară, scânteie sau >45 C")
                .replace("or shock", "sau șoc mecanic")
                .replace("catalyst", "catalizator"),
            o.obs_en.to_owned(),
            o.obs_ro.to_owned(),
        );
    }
}

fn emit_azide_hydride_halide_carbonyl_ammonium_decomps(em: &mut Emitter) {
    // --- Azides ---
    em.push(
        "dec_az_lin3",
        "Lithium azide thermal decomposition (to lithium nitride)".to_owned(),
        "Descompunerea termică a azidei de litiu (la azotură de litiu)".to_owned(),
        Decomposition,
        vec![s("LiN3", "s")],
        vec![s("Li3N", "s"), s("N2", "g")],
        false,
        "240-300 C, vacuum".to_owned(),
        "240-300 C, vid".to_owned(),
        "Evolves pure nitrogen gas leaving dark-red crystalline Li3N.".to_owned(),
        "Degajă azot gazos pur lăsând Li3N cristalin roșu închis.".to_owned(),
    );
    for &(formula, met, m_ph, en, ro_gen, temp) in &[
        ("KN3", "K", "s", "Potassium azide", "azidei de potasiu", "355-380 C, vacuum"),
        ("RbN3", "Rb", "s", "Rubidium azide", "azidei de rubidiu", "360-400 C, vacuum"),
        ("CsN3", "Cs", "s", "Cesium azide", "azidei de cesiu", "390-420 C, vacuum"),
        ("AgN3", "Ag", "s", "Silver azide", "azidei de argint", "250-300 C (primary explosive)"),
        ("CuN3", "Cu", "s", "Copper(I) azide", "azidei de cupru(I)", "200-220 C (explosive)"),
        ("TlN3", "Tl", "s", "Thallium(I) azide", "azidei de taliu(I)", "330-370 C"),
        ("Ca(N3)2", "Ca", "s", "Calcium azide", "azidei de calciu", "140-160 C"),
        ("Sr(N3)2", "Sr", "s", "Strontium azide", "azidei de stronțiu", "140-170 C"),
        ("Ba(N3)2", "Ba", "s", "Barium azide", "azidei de bariu", "160-200 C (pure N2 source)"),
        ("Pb(N3)2", "Pb", "s", "Lead(II) azide (detonator)", "azidei de plumb(II) (detonator)", "315-350 C or impact"),
        ("Hg(N3)2", "Hg", "l", "Mercury(II) azide", "azidei de mercur(II)", "210-250 C (shock-sensitive)"),
        ("Cd(N3)2", "Cd", "s", "Cadmium azide", "azidei de cadmiu", "290-330 C"),
    ] {
        em.push(
            &format!("dec_az_{}", slugify(formula)),
            format!("{en} thermal decomposition"),
            format!("Descompunerea termică a {ro_gen}"),
            Decomposition,
            vec![s(formula, "s")],
            vec![s(met, m_ph), s("N2", "g")],
            false,
            temp.to_owned(),
            temp.replace("vacuum", "vid")
                .replace("primary explosive", "exploziv primar")
                .replace("explosive", "exploziv")
                .replace("pure N2 source", "sursă de N2 pur")
                .replace("or impact", "sau impact")
                .replace("shock-sensitive", "sensibil la șoc"),
            format!("Rapid decomposition releases ultra-pure N2 gas leaving metallic {met}."),
            format!("Descompunerea rapidă eliberează N2 gazos ultrapur lăsând {met} metalic."),
        );
    }

    // --- Hydrides (hydrogen storage & CVD precursors) ---
    for &(hyd, h_ph, prod, p_ph, en, ro_gen, rev, temp) in &[
        ("LiH", "s", "Li", "l", "Lithium hydride", "hidrurii de litiu", true, "700-900 C, vacuum"),
        ("NaH", "s", "Na", "l", "Sodium hydride", "hidrurii de sodiu", true, "425-500 C, vacuum"),
        ("KH", "s", "K", "l", "Potassium hydride", "hidrurii de potasiu", true, "400-450 C, vacuum"),
        ("RbH", "s", "Rb", "l", "Rubidium hydride", "hidrurii de rubidiu", true, "350-400 C, vacuum"),
        ("CsH", "s", "Cs", "l", "Cesium hydride", "hidrurii de cesiu", true, "350-400 C, vacuum"),
        ("BeH2", "s", "Be", "s", "Beryllium hydride", "hidrurii de beriliu", false, "250-350 C"),
        ("MgH2", "s", "Mg", "s", "Magnesium hydride (H2 storage)", "hidrurii de magneziu (stocare H2)", true, "300-350 C"),
        ("CaH2", "s", "Ca", "s", "Calcium hydride", "hidrurii de calciu", true, "850-1000 C, vacuum"),
        ("SrH2", "s", "Sr", "s", "Strontium hydride", "hidrurii de stronțiu", true, "850-1000 C, vacuum"),
        ("BaH2", "s", "Ba", "s", "Barium hydride", "hidrurii de bariu", true, "800-950 C, vacuum"),
        ("TiH2", "s", "Ti", "s", "Titanium dihydride", "dihidrurii de titan", true, "450-650 C, vacuum"),
        ("ZrH2", "s", "Zr", "s", "Zirconium dihydride", "dihidrurii de zirconiu", true, "650-850 C, vacuum"),
        ("HfH2", "s", "Hf", "s", "Hafnium dihydride", "dihidrurii de hafniu", true, "700-900 C, vacuum"),
        ("LaH2", "s", "La", "s", "Lanthanum dihydride", "dihidrurii de lantan", true, "800-1000 C, vacuum"),
        ("AlH3", "s", "Al", "s", "Aluminum hydride (alane)", "hidrurii de aluminiu (alan)", false, "100-180 C"),
        ("SiH4", "g", "Si", "s", "Silane pyrolysis (polysilicon CVD)", "pirolizei silanului (depunere Si)", false, "600-800 C, CVD reactor"),
        ("GeH4", "g", "Ge", "s", "Germane pyrolysis (Ge CVD)", "pirolizei germanului (depunere Ge)", false, "300-400 C, CVD reactor"),
        ("SnH4", "g", "Sn", "s", "Stannane decomposition", "stananului", false, "25-150 C"),
        ("B2H6", "g", "B", "s", "Diborane thermal decomposition", "diboranului", false, "300-700 C, inert atm"),
        ("PH3", "g", "P4", "s", "Phosphine thermal decomposition", "fosfinei", false, "450-600 C, inert atm"),
        ("AsH3", "g", "As", "s", "Arsine decomposition (Marsh test)", "arsinei (testul Marsh)", false, "250-350 C, glass tube"),
        ("SbH3", "g", "Sb", "s", "Stibine decomposition (Marsh test)", "stibinei (testul Marsh)", false, "150-200 C, glass tube"),
        ("H2S", "g", "S", "s", "Hydrogen sulfide thermal cracking", "hidrogenului sulfurat", true, "800-1100 C"),
        ("H2Se", "g", "Se", "s", "Hydrogen selenide thermal decomposition", "hidrogenului seleniat", false, "300-450 C"),
        ("H2Te", "g", "Te", "s", "Hydrogen telluride decomposition", "hidrogenului telurat", false, "0-50 C, light/warmth"),
    ] {
        em.push(
            &format!("dec_hyd_{}", slugify(hyd)),
            format!("{en} thermal dehydrogenation"),
            format!("Descompunerea termică a {ro_gen}"),
            Decomposition,
            vec![s(hyd, h_ph)],
            vec![s(prod, p_ph), s("H2", "g")],
            rev,
            temp.to_owned(),
            temp.replace("vacuum", "vid")
                .replace("CVD reactor", "reactor CVD")
                .replace("inert atm", "atmosferă inertă")
                .replace("glass tube", "tub de sticlă")
                .replace("light/warmth", "lumină/căldură"),
            format!("Releases clean hydrogen gas depositing elemental {prod}."),
            format!("Eliberează hidrogen gazos curat depunând {prod} elementar."),
        );
    }

    // Complex metal hydrides & hydrazine / hydrazoic acid
    em.push(
        "dec_hyd_libh4",
        "Lithium borohydride thermal dehydrogenation".to_owned(),
        "Dehidrogenarea termică a borohidrurii de litiu".to_owned(),
        Thermal,
        vec![s("LiBH4", "s")],
        vec![s("LiH", "s"), s("B", "s"), s("H2", "g")],
        true,
        "380-480 C, inert/vacuum".to_owned(),
        "380-480 C, inert/vid".to_owned(),
        "High-gravimetric H2 storage material releases 13.8 wt% H2 leaving LiH and amorphous boron.".to_owned(),
        "Material de stocare H2 ce eliberează 13.8% masic H2 lăsând LiH și bor amorf.".to_owned(),
    );
    em.push(
        "dec_hyd_nabh4",
        "Sodium borohydride thermal dehydrogenation".to_owned(),
        "Dehidrogenarea termică a borohidrurii de sodiu".to_owned(),
        Thermal,
        vec![s("NaBH4", "s")],
        vec![s("NaH", "s"), s("B", "s"), s("H2", "g")],
        false,
        "500-560 C, vacuum".to_owned(),
        "500-560 C, vid".to_owned(),
        "Decomposes above 500 C liberating H2 gas and leaving NaH plus boron.".to_owned(),
        "Se descompune peste 500 C eliberând H2 gazos și lăsând NaH și bor.".to_owned(),
    );
    em.push(
        "dec_hyd_lialh4_1",
        "Lithium aluminum hydride dehydrogenation (stage 1)".to_owned(),
        "Dehidrogenarea hidrurii de litiu și aluminiu (etapa 1)".to_owned(),
        Thermal,
        vec![s("LiAlH4", "s")],
        vec![s("Li3AlH6", "s"), s("Al", "s"), s("H2", "g")],
        false,
        "150-175 C".to_owned(),
        "150-175 C".to_owned(),
        "First dehydrogenation step evolves H2 forming hexahydride Li3AlH6 and Al metal.".to_owned(),
        "Prima etapă de dehidrogenare degajă H2 formând hexahidrura Li3AlH6 și Al metalic.".to_owned(),
    );
    em.push(
        "dec_hyd_lialh4_2",
        "Trilithium hexahydridoaluminate dehydrogenation (stage 2)".to_owned(),
        "Dehidrogenarea Li3AlH6 (etapa 2)".to_owned(),
        Thermal,
        vec![s("Li3AlH6", "s")],
        vec![s("LiH", "s"), s("Al", "s"), s("H2", "g")],
        false,
        "180-220 C".to_owned(),
        "180-220 C".to_owned(),
        "Second stage evolves additional H2 leaving solid LiH and Al powder.".to_owned(),
        "A doua etapă eliberează H2 suplimentar lăsând LiH solid și pulbere de Al.".to_owned(),
    );
    em.push(
        "dec_hyd_naalh4_1",
        "Sodium alanate dehydrogenation (stage 1, Ti-catalyzed)".to_owned(),
        "Dehidrogenarea alanatului de sodiu (etapa 1, cat. Ti)".to_owned(),
        Thermal,
        vec![s("NaAlH4", "s")],
        vec![s("Na3AlH6", "s"), s("Al", "s"), s("H2", "g")],
        true,
        "100-150 C, Ti-doped catalyst".to_owned(),
        "100-150 C, catalizator dopat cu Ti".to_owned(),
        "Reversible hydrogen-storage release converting NaAlH4 into Na3AlH6, Al, and H2.".to_owned(),
        "Eliberare reversibilă de H2 transformând NaAlH4 în Na3AlH6, Al și H2.".to_owned(),
    );
    em.push(
        "dec_hyd_naalh4_2",
        "Trisodium hexahydridoaluminate dehydrogenation (stage 2)".to_owned(),
        "Dehidrogenarea Na3AlH6 (etapa 2)".to_owned(),
        Thermal,
        vec![s("Na3AlH6", "s")],
        vec![s("NaH", "s"), s("Al", "s"), s("H2", "g")],
        true,
        "180-220 C, Ti-doped catalyst".to_owned(),
        "180-220 C, catalizator dopat cu Ti".to_owned(),
        "Completes reversible hydrogen release leaving NaH and metallic Al.".to_owned(),
        "Completează eliberarea reversibilă de hidrogen lăsând NaH și Al metalic.".to_owned(),
    );
    em.push(
        "dec_n2h4_h2",
        "Hydrazine catalytic decomposition (to N2 + H2)".to_owned(),
        "Descompunerea catalitică a hidrazinei (la N2 + H2)".to_owned(),
        Decomposition,
        vec![s("N2H4", "l")],
        vec![s("N2", "g"), s("H2", "g")],
        false,
        "Ir/Al2O3 catalyst, spacecraft thruster".to_owned(),
        "Catalizator Ir/Al2O3, propulsor spațial".to_owned(),
        "Hypergolic-like catalytic breakdown generates hot high-velocity N2/H2 thrust exhaust.".to_owned(),
        "Descompunerea catalitică generează jet fierbinte de mare viteză din N2 și H2.".to_owned(),
    );
    em.push(
        "dec_n2h4_nh3",
        "Hydrazine monopropellant decomposition (to NH3 + N2)".to_owned(),
        "Descompunerea monopropulsantă a hidrazinei (la NH3 + N2)".to_owned(),
        Decomposition,
        vec![s("N2H4", "l")],
        vec![s("NH3", "g"), s("N2", "g")],
        false,
        "Ir catalyst bed, 200-400 C".to_owned(),
        "Pat catalitic de Ir, 200-400 C".to_owned(),
        "Strongly exothermic monopropellant reaction yielding hot ammonia and nitrogen gas.".to_owned(),
        "Reacție monopropulsantă puternic exotermă ce produce amoniac și azot fierbinte.".to_owned(),
    );
    em.push(
        "dec_hn3",
        "Hydrazoic acid explosive decomposition".to_owned(),
        "Descompunerea explozivă a acidului azothidric".to_owned(),
        Decomposition,
        vec![s("HN3", "l")],
        vec![s("H2", "g"), s("N2", "g")],
        false,
        "Shock, spark, or warming".to_owned(),
        "Șoc, scânteie sau încălzire".to_owned(),
        "Violently endothermic compound detonates cleanly into H2 and N2 gases.".to_owned(),
        "Compusul puternic endoterm detonează curat în gazele H2 și N2.".to_owned(),
    );

    // --- Halide thermal decompositions, van Arkel-de Boer & photolysis ---
    struct HalDecomp {
        react: (&'static str, &'static str),
        p1: (&'static str, &'static str),
        hal: (&'static str, &'static str),
        rev: bool,
        name_en: &'static str,
        name_ro: &'static str,
        temp: &'static str,
    }

    #[rustfmt::skip]
    const HAL_DECOMPS: &[HalDecomp] = &[
        HalDecomp { react: ("CuCl2", "s"), p1: ("CuCl", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Copper(II) chloride thermal reduction", name_ro: "Reducerea termică a clorurii de cupru(II)", temp: "500-650 C" },
        HalDecomp { react: ("CuBr2", "s"), p1: ("CuBr", "s"), hal: ("Br2", "g"), rev: false, name_en: "Copper(II) bromide thermal reduction", name_ro: "Reducerea termică a bromurii de cupru(II)", temp: "250-350 C" },
        HalDecomp { react: ("FeCl3", "s"), p1: ("FeCl2", "s"), hal: ("Cl2", "g"), rev: true, name_en: "Iron(III) chloride thermal dissociation", name_ro: "Disocierea termică a clorurii de fier(III)", temp: "315-500 C" },
        HalDecomp { react: ("FeBr3", "s"), p1: ("FeBr2", "s"), hal: ("Br2", "g"), rev: true, name_en: "Iron(III) bromide thermal dissociation", name_ro: "Disocierea termică a bromurii de fier(III)", temp: "200-300 C" },
        HalDecomp { react: ("AuCl3", "s"), p1: ("AuCl", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Gold(III) chloride thermal decomposition (stage 1)", name_ro: "Descompunerea termică a clorurii de aur(III) (etapa 1)", temp: "160-200 C" },
        HalDecomp { react: ("AuCl", "s"), p1: ("Au", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Gold(I) chloride thermal decomposition", name_ro: "Descompunerea termică a clorurii de aur(I)", temp: "280-320 C" },
        HalDecomp { react: ("AuBr3", "s"), p1: ("AuBr", "s"), hal: ("Br2", "g"), rev: false, name_en: "Gold(III) bromide thermal decomposition", name_ro: "Descompunerea termică a bromurii de aur(III)", temp: "115-160 C" },
        HalDecomp { react: ("PtCl4", "s"), p1: ("PtCl2", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Platinum(IV) chloride thermal decomposition", name_ro: "Descompunerea termică a tetraclorurii de platină", temp: "370-420 C" },
        HalDecomp { react: ("PtCl2", "s"), p1: ("Pt", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Platinum(II) chloride thermal decomposition", name_ro: "Descompunerea termică a clorurii de platină(II)", temp: "580-650 C" },
        HalDecomp { react: ("PdCl2", "s"), p1: ("Pd", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Palladium(II) chloride thermal decomposition", name_ro: "Descompunerea termică a clorurii de paladiu(II)", temp: "680-750 C" },
        HalDecomp { react: ("SbCl5", "l"), p1: ("SbCl3", "s"), hal: ("Cl2", "g"), rev: true, name_en: "Antimony(V) chloride thermal dissociation", name_ro: "Disocierea termică a pentaclorurii de stibiu", temp: "140-200 C" },
        HalDecomp { react: ("PbCl4", "l"), p1: ("PbCl2", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Lead(IV) chloride explosive decomposition", name_ro: "Descompunerea tetraclorurii de plumb", temp: "50-105 C" },
        HalDecomp { react: ("TlCl3", "s"), p1: ("TlCl", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Thallium(III) chloride thermal reduction", name_ro: "Reducerea termică a triclorurii de taliu", temp: "40-100 C" },
        HalDecomp { react: ("TlBr3", "s"), p1: ("TlBr", "s"), hal: ("Br2", "g"), rev: false, name_en: "Thallium(III) bromide thermal reduction", name_ro: "Reducerea termică a tribromurii de taliu", temp: "30-60 C" },
        HalDecomp { react: ("MnF3", "s"), p1: ("MnF2", "s"), hal: ("F2", "g"), rev: false, name_en: "Manganese(III) fluoride thermal fluorine release", name_ro: "Eliberarea termică de fluor din fluorura de mangan(III)", temp: "600-700 C" },
        HalDecomp { react: ("CoF3", "s"), p1: ("CoF2", "s"), hal: ("F2", "g"), rev: false, name_en: "Cobalt(III) fluoride thermal fluorine release", name_ro: "Eliberarea termică de fluor din fluorura de cobalt(III)", temp: "550-650 C" },
        HalDecomp { react: ("AgF2", "s"), p1: ("AgF", "s"), hal: ("F2", "g"), rev: false, name_en: "Silver(II) fluoride thermal fluorine release", name_ro: "Descompunerea termică a difluorurii de argint", temp: "650-750 C" },
        HalDecomp { react: ("CeF4", "s"), p1: ("CeF3", "s"), hal: ("F2", "g"), rev: false, name_en: "Cerium(IV) fluoride thermal reduction", name_ro: "Reducerea termică a tetrafluorurii de ceriu", temp: "550-700 C" },
        HalDecomp { react: ("PBr5", "s"), p1: ("PBr3", "g"), hal: ("Br2", "g"), rev: true, name_en: "Phosphorus pentabromide thermal dissociation", name_ro: "Disocierea termică a pentabromurii de fosfor", temp: "100-150 C" },
        HalDecomp { react: ("ICl3", "s"), p1: ("ICl", "l"), hal: ("Cl2", "g"), rev: true, name_en: "Iodine trichloride thermal dissociation", name_ro: "Disocierea termică a triclorurii de iod", temp: "65-80 C" },
        HalDecomp { react: ("SeCl4", "s"), p1: ("SeCl2", "g"), hal: ("Cl2", "g"), rev: true, name_en: "Selenium(IV) chloride vapor dissociation", name_ro: "Disocierea în vapori a tetraclorurii de seleniu", temp: "190-250 C" },
        HalDecomp { react: ("TeCl4", "s"), p1: ("TeCl2", "g"), hal: ("Cl2", "g"), rev: true, name_en: "Tellurium(IV) chloride thermal dissociation", name_ro: "Disocierea termică a tetraclorurii de telur", temp: "450-550 C" },
        HalDecomp { react: ("MoCl5", "s"), p1: ("MoCl3", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Molybdenum(V) chloride thermal reduction", name_ro: "Reducerea termică a pentaclorurii de molibden", temp: "300-400 C" },
        HalDecomp { react: ("WCl6", "s"), p1: ("WCl4", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Tungsten(VI) chloride thermal dissociation", name_ro: "Disocierea termică a hexaclorurii de wolfram", temp: "400-500 C" },
        HalDecomp { react: ("VCl4", "l"), p1: ("VCl3", "s"), hal: ("Cl2", "g"), rev: false, name_en: "Vanadium(IV) chloride thermal disproportionation", name_ro: "Descompunerea termică a tetraclorurii de vanadiu", temp: "150-200 C" },
        HalDecomp { react: ("TiI4", "g"), p1: ("Ti", "s"), hal: ("I2", "g"), rev: true, name_en: "Titanium(IV) iodide van Arkel-de Boer decomposition", name_ro: "Descompunerea van Arkel-de Boer a tetraiodurii de titan", temp: "1200-1400 C, hot filament" },
        HalDecomp { react: ("ZrI4", "g"), p1: ("Zr", "s"), hal: ("I2", "g"), rev: true, name_en: "Zirconium(IV) iodide van Arkel-de Boer purification", name_ro: "Purificarea van Arkel-de Boer a zirconiului (ZrI4)", temp: "1300-1500 C, hot filament" },
        HalDecomp { react: ("HfI4", "g"), p1: ("Hf", "s"), hal: ("I2", "g"), rev: true, name_en: "Hafnium(IV) iodide van Arkel-de Boer purification", name_ro: "Purificarea van Arkel-de Boer a hafniului (HfI4)", temp: "1400-1600 C, hot filament" },
        HalDecomp { react: ("ThI4", "g"), p1: ("Th", "s"), hal: ("I2", "g"), rev: true, name_en: "Thorium(IV) iodide van Arkel-de Boer purification", name_ro: "Purificarea van Arkel-de Boer a toriului (ThI4)", temp: "1100-1300 C, hot filament" },
        HalDecomp { react: ("VI3", "g"), p1: ("V", "s"), hal: ("I2", "g"), rev: true, name_en: "Vanadium(III) iodide van Arkel-de Boer decomposition", name_ro: "Descompunerea van Arkel-de Boer a triiodurii de vanadiu", temp: "1100-1300 C, hot filament" },
        HalDecomp { react: ("CrI2", "g"), p1: ("Cr", "s"), hal: ("I2", "g"), rev: true, name_en: "Chromium(II) iodide van Arkel-de Boer purification", name_ro: "Purificarea van Arkel-de Boer a cromului (CrI2)", temp: "1000-1200 C, hot filament" },
        HalDecomp { react: ("AgI", "s"), p1: ("Ag", "s"), hal: ("I2", "g"), rev: false, name_en: "Silver iodide photolysis", name_ro: "Fotoliza iodurii de argint", temp: "UV / strong light" },
        HalDecomp { react: ("NI3", "s"), p1: ("N2", "g"), hal: ("I2", "g"), rev: false, name_en: "Nitrogen triiodide touch-powder detonation", name_ro: "Detonarea triiodurii de azot", temp: "Feather touch / mechanical shock" },
        HalDecomp { react: ("NCl3", "l"), p1: ("N2", "g"), hal: ("Cl2", "g"), rev: false, name_en: "Nitrogen trichloride explosive decomposition", name_ro: "Descompunerea explozivă a triclorurii de azot", temp: "Light, shock, or >60 C" },
        HalDecomp { react: ("XeF2", "s"), p1: ("Xe", "g"), hal: ("F2", "g"), rev: true, name_en: "Xenon difluoride thermal decomposition", name_ro: "Descompunerea termică a difluorurii de xenon", temp: "400-500 C" },
        HalDecomp { react: ("XeF4", "s"), p1: ("Xe", "g"), hal: ("F2", "g"), rev: true, name_en: "Xenon tetrafluoride thermal decomposition", name_ro: "Descompunerea termică a tetrafluorurii de xenon", temp: "450-550 C" },
        HalDecomp { react: ("XeF6", "s"), p1: ("Xe", "g"), hal: ("F2", "g"), rev: true, name_en: "Xenon hexafluoride thermal decomposition", name_ro: "Descompunerea termică a hexafluorurii de xenon", temp: "400-500 C" },
        HalDecomp { react: ("KrF2", "s"), p1: ("Kr", "g"), hal: ("F2", "g"), rev: false, name_en: "Krypton difluoride spontaneous decomposition", name_ro: "Descompunerea spontană a difluorurii de kripton", temp: "0-25 C (unstable above -30 C)" },
        HalDecomp { react: ("BrF5", "g"), p1: ("BrF3", "g"), hal: ("F2", "g"), rev: true, name_en: "Bromine pentafluoride thermal dissociation", name_ro: "Disocierea termică a pentafluorurii de brom", temp: "450-550 C" },
        HalDecomp { react: ("IF7", "g"), p1: ("IF5", "g"), hal: ("F2", "g"), rev: true, name_en: "Iodine heptafluoride thermal dissociation", name_ro: "Disocierea termică a heptafluorurii de iod", temp: "250-350 C" },
        HalDecomp { react: ("SO2Cl2", "g"), p1: ("SO2", "g"), hal: ("Cl2", "g"), rev: true, name_en: "Sulfuryl chloride thermal dissociation", name_ro: "Disocierea termică a clorurii de sulfuril", temp: "100-200 C" },
        HalDecomp { react: ("COCl2", "g"), p1: ("CO", "g"), hal: ("Cl2", "g"), rev: true, name_en: "Phosgene thermal dissociation", name_ro: "Disocierea termică a fosgenului", temp: "300-600 C" },
        HalDecomp { react: ("NOCl", "g"), p1: ("NO", "g"), hal: ("Cl2", "g"), rev: true, name_en: "Nitrosyl chloride thermal dissociation", name_ro: "Disocierea termică a clorurii de nitrozil", temp: "100-300 C" },
        HalDecomp { react: ("NOBr", "g"), p1: ("NO", "g"), hal: ("Br2", "g"), rev: true, name_en: "Nitrosyl bromide thermal dissociation", name_ro: "Disocierea termică a bromurii de nitrozil", temp: "25-80 C" },
    ];

    for h in HAL_DECOMPS {
        em.push(
            &format!("dec_hal_{}_{}", slugify(h.react.0), slugify(h.p1.0)),
            h.name_en.to_owned(),
            h.name_ro.to_owned(),
            Decomposition,
            vec![s(h.react.0, h.react.1)],
            vec![s(h.p1.0, h.p1.1), s(h.hal.0, h.hal.1)],
            h.rev,
            h.temp.to_owned(),
            h.temp
                .replace("hot filament", "filament incandescent")
                .replace("UV / strong light", "lumină UV / puternică")
                .replace("Feather touch / mechanical shock", "Atingere ușoară / șoc mecanic")
                .replace("Light, shock, or >60 C", "Lumină, șoc sau >60 C")
                .replace("unstable above -30 C", "instabil peste -30 C"),
            format!("Dissociates cleanly releasing {} and yielding {}.", h.hal.0, h.p1.0),
            format!("Disociază curat eliberând {} și producând {}.", h.hal.0, h.p1.0),
        );
    }

    // --- Metal carbonyl thermal decompositions (Mond & CVD) ---
    for &(carb, c_ph, met, en, ro_gen, temp) in &[
        ("Ni(CO)4", "g", "Ni", "Nickel tetracarbonyl (Mond refining)", "tetracarbonilului de nichel (procedeul Mond)", "230-250 C"),
        ("Fe(CO)5", "g", "Fe", "Iron pentacarbonyl (carbonyl iron)", "pentacarbonilului de fier (fier carbonilic)", "200-300 C"),
        ("Cr(CO)6", "g", "Cr", "Chromium hexacarbonyl CVD", "hexacarbonilului de crom", "250-400 C"),
        ("Mo(CO)6", "g", "Mo", "Molybdenum hexacarbonyl CVD", "hexacarbonilului de molibden", "250-400 C"),
        ("W(CO)6", "g", "W", "Tungsten hexacarbonyl CVD", "hexacarbonilului de wolfram", "300-450 C"),
        ("Co2(CO)8", "s", "Co", "Dicobalt octacarbonyl decomposition", "octacarbonilului de dicobalt", "150-250 C"),
        ("Mn2(CO)10", "s", "Mn", "Dimanganese decacarbonyl pyrolysis", "decacarbonilului de dimangan", "250-350 C"),
        ("Re2(CO)10", "s", "Re", "Dirhenium decacarbonyl pyrolysis", "decacarbonilului de direniu", "300-400 C"),
        ("Ru3(CO)12", "s", "Ru", "Triruthenium dodecacarbonyl pyrolysis", "dodecacarbonilului de triruteniu", "250-350 C"),
        ("Os3(CO)12", "s", "Os", "Triosmium dodecacarbonyl pyrolysis", "dodecacarbonilului de triosmiu", "300-400 C"),
        ("V(CO)6", "s", "V", "Vanadium hexacarbonyl decomposition", "hexacarbonilului de vanadiu", "70-150 C"),
    ] {
        em.push(
            &format!("dec_co_{}", slugify(carb)),
            format!("{en} thermal decomposition"),
            format!("Descompunerea termică a {ro_gen}"),
            Decomposition,
            vec![s(carb, c_ph)],
            vec![s(met, "s"), s("CO", "g")],
            carb == "Ni(CO)4",
            format!("{temp}, inert CVD chamber, fume hood"),
            format!("{temp}, cameră CVD inertă, nișă"),
            format!("Deposits ultra-pure metallic {met} mirror/powder while releasing CO gas."),
            format!("Depune oglindă/pulbere ultrapură de {met} metalic eliberând CO gazos."),
        );
    }

    // --- Ammonium salt thermal decompositions ---
    struct Nh4Decomp {
        slug: &'static str,
        salt: &'static str,
        prods: &'static [(&'static str, &'static str)],
        rev: bool,
        name_en: &'static str,
        name_ro: &'static str,
        temp: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const NH4_DECOMPS: &[Nh4Decomp] = &[
        Nh4Decomp { slug: "nh4cl", salt: "NH4Cl", prods: &[("NH3", "g"), ("HCl", "g")], rev: true, name_en: "Ammonium chloride thermal sublimation/dissociation", name_ro: "Disocierea termică (sublimarea) clorurii de amoniu", temp: "338-400 C", obs_en: "White salt vaporizes into NH3 and HCl gases that re-condense as white smoke on cool glass.", obs_ro: "Sarea albă se vaporizează în NH3 și HCl care recondensează ca fum alb pe sticla rece." },
        Nh4Decomp { slug: "nh4br", salt: "NH4Br", prods: &[("NH3", "g"), ("HBr", "g")], rev: true, name_en: "Ammonium bromide thermal dissociation", name_ro: "Disocierea termică a bromurii de amoniu", temp: "396-450 C", obs_en: "Sublimes reversibly into colorless NH3 and pungent HBr gases.", obs_ro: "Sublimează reversibil în NH3 incolor și HBr gazos înțepător." },
        Nh4Decomp { slug: "nh4i", salt: "NH4I", prods: &[("NH3", "g"), ("HI", "g")], rev: true, name_en: "Ammonium iodide thermal dissociation", name_ro: "Disocierea termică a iodurii de amoniu", temp: "405-450 C", obs_en: "Dissociates into NH3 and HI gases on heating in dry tube.", obs_ro: "Disociază în gazele NH3 și HI la încălzire în tub uscat." },
        Nh4Decomp { slug: "nh4f_hf", salt: "NH4F", prods: &[("NH3", "g"), ("HF", "g")], rev: true, name_en: "Ammonium fluoride complete thermal dissociation", name_ro: "Disocierea termică completă a fluorurii de amoniu", temp: "240-300 C", obs_en: "Sublimes into ammonia and corrosive hydrogen fluoride vapors.", obs_ro: "Sublimează în amoniac și vapori corozivi de acid fluorhidric." },
        Nh4Decomp { slug: "nh4f_bifluoride", salt: "NH4F", prods: &[("NH4HF2", "s"), ("NH3", "g")], rev: false, name_en: "Ammonium fluoride partial deammoniation (to bifluoride)", name_ro: "Deamonierea parțială a fluorurii de amoniu (la bifluorură)", temp: "100-150 C", obs_en: "Gentle heating expels NH3 leaving white crystalline ammonium bifluoride.", obs_ro: "Încălzirea ușoară elimină NH3 lăsând bifluorură de amoniu albă cristalină." },
        Nh4Decomp { slug: "nh4hs", salt: "NH4HS", prods: &[("NH3", "g"), ("H2S", "g")], rev: true, name_en: "Ammonium hydrosulfide dissociation (stink-bomb equilibrium)", name_ro: "Disocierea hidrosulfurii de amoniu", temp: "25-60 C, fume hood", obs_en: "White crystals evaporate rapidly into pungent NH3 and foul H2S gases.", obs_ro: "Cristalele albe se evaporă rapid în NH3 înțepător și H2S cu miros neplăcut." },
        Nh4Decomp { slug: "nh42s", salt: "(NH4)2S", prods: &[("NH3", "g"), ("H2S", "g")], rev: true, name_en: "Ammonium sulfide thermal decomposition", name_ro: "Descompunerea termică a sulfurii de amoniu", temp: "25-50 C, fume hood", obs_en: "Unstable yellow solid breaks down cleanly into NH3 and H2S gases.", obs_ro: "Solidul galben instabil se descompune curat în gazele NH3 și H2S." },
        Nh4Decomp { slug: "nh42co3", salt: "(NH4)2CO3", prods: &[("NH3", "g"), ("H2O", "g"), ("CO2", "g")], rev: false, name_en: "Ammonium carbonate thermal decomposition (smelling salts)", name_ro: "Descompunerea termică a carbonatului de amoniu", temp: "58-80 C", obs_en: "White lumps vanish completely into pungent NH3, steam, and CO2.", obs_ro: "Bulgării albi dispar complet degajând NH3 înțepător, abur și CO2." },
        Nh4Decomp { slug: "carbamate_dec", salt: "NH2COONH4", prods: &[("NH3", "g"), ("CO2", "g")], rev: true, name_en: "Ammonium carbamate thermal dissociation", name_ro: "Disocierea termică a carbamatului de amoniu", temp: "60-80 C", obs_en: "Volatilizes completely into 2:1 NH3 and CO2 without melting.", obs_ro: "Se volatilizează complet în NH3 și CO2 în raport 2:1 fără topire." },
        Nh4Decomp { slug: "nh42so4", salt: "(NH4)2SO4", prods: &[("NH4HSO4", "s"), ("NH3", "g")], rev: false, name_en: "Ammonium sulfate thermal deammoniation", name_ro: "Descompunerea termică a sulfatului de amoniu", temp: "235-300 C", obs_en: "White fertilizer salt evolves NH3 gas melting into acidic NH4HSO4.", obs_ro: "Sarea albă degajă NH3 gazos topindu-se în NH4HSO4 acid." },
        Nh4Decomp { slug: "nh42so3", salt: "(NH4)2SO3", prods: &[("NH3", "g"), ("H2O", "g"), ("SO2", "g")], rev: false, name_en: "Ammonium sulfite thermal decomposition", name_ro: "Descompunerea termică a sulfitului de amoniu", temp: "120-160 C, fume hood", obs_en: "Sublimes and decomposes completely into NH3, steam, and SO2.", obs_ro: "Sublimează și se descompune complet în NH3, abur și SO2." },
        Nh4Decomp { slug: "nh43po4", salt: "(NH4)3PO4", prods: &[("(NH4)2HPO4", "s"), ("NH3", "g")], rev: false, name_en: "Triammonium phosphate deammoniation (to DAP)", name_ro: "Deamonierea fosfatului de triamoniu (la DAP)", temp: "40-90 C", obs_en: "Readily loses one NH3 even in warm air leaving diammonium phosphate.", obs_ro: "Pierde ușor NH3 chiar în aer cald lăsând fosfat diamonic." },
        Nh4Decomp { slug: "nh42hpo4", salt: "(NH4)2HPO4", prods: &[("NH4H2PO4", "s"), ("NH3", "g")], rev: false, name_en: "Diammonium phosphate thermal deammoniation (to MAP)", name_ro: "Deamonierea fosfatului diamonic (la MAP)", temp: "155-200 C", obs_en: "Releases ammonia gas converting DAP into monoammonium phosphate.", obs_ro: "Eliberează amoniac gazos transformând DAP în fosfat monoamonic." },
        Nh4Decomp { slug: "nh4h2po4", salt: "NH4H2PO4", prods: &[("HPO3", "s"), ("NH3", "g"), ("H2O", "g")], rev: false, name_en: "Monoammonium phosphate thermal decomposition (ABC fire extinguisher)", name_ro: "Descompunerea termică a fosfatului monoamonic (stingător ABC)", temp: "210-300 C", obs_en: "Melts into a fire-smothering glassy HPO3 crust while evolving NH3 and steam.", obs_ro: "Se topește într-o crustă sticloasă ignifugă de HPO3 degajând NH3 și abur." },
        Nh4Decomp { slug: "nh42c2o4", salt: "(NH4)2C2O4", prods: &[("NH3", "g"), ("H2O", "g"), ("CO", "g"), ("CO2", "g")], rev: false, name_en: "Ammonium oxalate complete pyrolysis", name_ro: "Piroliza completă a oxalatului de amoniu", temp: "200-260 C, fume hood", obs_en: "Volatilizes completely into NH3, steam, CO, and CO2 leaving no ash.", obs_ro: "Se volatilizează complet în NH3, abur, CO și CO2 fără cenușă." },
        Nh4Decomp { slug: "nh42moo4", salt: "(NH4)2MoO4", prods: &[("MoO3", "s"), ("NH3", "g"), ("H2O", "g")], rev: false, name_en: "Ammonium molybdate calcination", name_ro: "Calcinarea molibdatului de amoniu", temp: "350-500 C", obs_en: "White crystals calcine cleanly into pure pale-yellow MoO3.", obs_ro: "Cristalele albe se calcinează curat în MoO3 pur galben pal." },
        Nh4Decomp { slug: "nh42wo4", salt: "(NH4)2WO4", prods: &[("WO3", "s"), ("NH3", "g"), ("H2O", "g")], rev: false, name_en: "Ammonium tungstate calcination", name_ro: "Calcinarea wolframatului de amoniu", temp: "400-550 C", obs_en: "Industrial route yielding vivid canary-yellow WO3, NH3, and steam.", obs_ro: "Rută industrială ce produce WO3 galben-canar intens, NH3 și abur." },
        Nh4Decomp { slug: "nh4vo3", salt: "NH4VO3", prods: &[("V2O5", "s"), ("NH3", "g"), ("H2O", "g")], rev: false, name_en: "Ammonium metavanadate calcination", name_ro: "Calcinarea metavanadatului de amoniu", temp: "350-500 C", obs_en: "White NH4VO3 transforms into vibrant orange-yellow V2O5 powder.", obs_ro: "NH4VO3 alb se transformă în pulbere galben-portocalie intensă de V2O5." },
        Nh4Decomp { slug: "nh42cro4", salt: "(NH4)2CrO4", prods: &[("Cr2O3", "s"), ("N2", "g"), ("NH3", "g"), ("H2O", "g")], rev: false, name_en: "Ammonium chromate thermal decomposition", name_ro: "Descompunerea termică a cromatului de amoniu", temp: "185-220 C, fume hood", obs_en: "Yellow needles decompose exothermically into fluffy green Cr2O3, N2, NH3, and steam.", obs_ro: "Acele galbene se descompun exoterm în Cr2O3 verde pufos, N2, NH3 și abur." },
        Nh4Decomp { slug: "nh42b4o7", salt: "(NH4)2B4O7", prods: &[("B2O3", "s"), ("NH3", "g"), ("H2O", "g")], rev: false, name_en: "Ammonium tetraborate calcination", name_ro: "Calcinarea tetraboratului de amoniu", temp: "400-600 C", obs_en: "Evolves NH3 and water vapor leaving clear glassy B2O3.", obs_ro: "Degajă NH3 și vapori de apă lăsând B2O3 sticlos limpede." },
        Nh4Decomp { slug: "nh42sif6", salt: "(NH4)2SiF6", prods: &[("NH3", "g"), ("HF", "g"), ("SiF4", "g")], rev: true, name_en: "Ammonium hexafluorosilicate thermal sublimation", name_ro: "Sublimarea termică a hexafluorosilicatului de amoniu", temp: "310-350 C, fume hood", obs_en: "White crystals vaporize completely into NH3, HF, and SiF4 gases.", obs_ro: "Cristalele albe se vaporizează complet în gazele NH3, HF și SiF4." },
        Nh4Decomp { slug: "nh4no3_det", salt: "NH4NO3", prods: &[("N2", "g"), ("O2", "g"), ("H2O", "g")], rev: false, name_en: "Ammonium nitrate high-temperature explosive decomposition", name_ro: "Descompunerea explozivă la temperatură înaltă a azotatului de amoniu", temp: ">300 C or detonation shock", obs_en: "Rapid exothermic detonation produces huge expanding volumes of N2, O2, and steam.", obs_ro: "Detonarea rapidă exotermă produce volume uriașe de N2, O2 și abur." },
    ];

    for a in NH4_DECOMPS {
        em.push(
            &format!("thm_nh4_{}", a.slug),
            a.name_en.to_owned(),
            a.name_ro.to_owned(),
            Thermal,
            vec![s(a.salt, "s")],
            a.prods.iter().map(|&(f, p)| s(f, p)).collect(),
            a.rev,
            a.temp.to_owned(),
            a.temp.replace("fume hood", "nișă")
                .replace("or detonation shock", "sau undă de detonare"),
            a.obs_en.to_owned(),
            a.obs_ro.to_owned(),
        );
    }

    // --- Molten salt & acid electrolyses ---
    for &(salt, s_ph, p1, p1_ph, p2, p2_ph, en, ro, cond_en, cond_ro) in &[
        ("MgCl2", "l", "Mg", "l", "Cl2", "g", "Molten magnesium chloride electrolysis", "Electroliza clorurii de magneziu topite", "720 C, DC current (Dow process)", "720 C, curent CC (procedeul Dow)"),
        ("CaCl2", "l", "Ca", "l", "Cl2", "g", "Molten calcium chloride electrolysis", "Electroliza clorurii de calciu topite", "800 C, DC electrolysis", "800 C, electroliză CC"),
        ("LiCl", "l", "Li", "l", "Cl2", "g", "Molten lithium chloride electrolysis", "Electroliza clorurii de litiu topite", "450 C (LiCl-KCl eutectic), DC", "450 C (eutectic LiCl-KCl), CC"),
        ("KCl", "l", "K", "l", "Cl2", "g", "Molten potassium chloride electrolysis", "Electroliza clorurii de potasiu topite", "780 C, DC current", "780 C, curent CC"),
        ("NaBr", "l", "Na", "l", "Br2", "g", "Molten sodium bromide electrolysis", "Electroliza bromurii de sodiu topite", "760 C, DC current", "760 C, curent CC"),
        ("PbBr2", "l", "Pb", "l", "Br2", "g", "Molten lead(II) bromide electrolysis", "Electroliza bromurii de plumb(II) topite", "400 C, graphite electrodes, DC", "400 C, electrozi de grafit, CC"),
        ("PbCl2", "l", "Pb", "l", "Cl2", "g", "Molten lead(II) chloride electrolysis", "Electroliza clorurii de plumb(II) topite", "520 C, graphite electrodes, DC", "520 C, electrozi de grafit, CC"),
        ("ZnCl2", "l", "Zn", "l", "Cl2", "g", "Molten zinc chloride electrolysis", "Electroliza clorurii de zinc topite", "350 C, graphite electrodes, DC", "350 C, electrozi de grafit, CC"),
        ("HF", "l", "H2", "g", "F2", "g", "Anhydrous hydrogen fluoride electrolysis (Moissan)", "Electroliza acidului fluorhidric anhidru (Moissan)", "80-100 C, KF.2HF melt, DC", "80-100 C, topitură KF.2HF, CC"),
        ("HCl", "aq", "H2", "g", "Cl2", "g", "Concentrated hydrochloric acid electrolysis", "Electroliza acidului clorhidric concentrat", "Room temp, carbon/Pt electrodes, DC", "Temp. camerei, electrozi C/Pt, CC"),
        ("HBr", "aq", "H2", "g", "Br2", "l", "Hydrobromic acid electrolysis", "Electroliza acidului bromhidric", "Room temp, graphite electrodes, DC", "Temp. camerei, electrozi de grafit, CC"),
    ] {
        em.push(
            &format!("dec_el_{}", slugify(salt)),
            en.to_owned(),
            ro.to_owned(),
            Decomposition,
            vec![s(salt, s_ph)],
            vec![s(p1, p1_ph), s(p2, p2_ph)],
            false,
            cond_en.to_owned(),
            cond_ro.to_owned(),
            format!("Direct current splits {salt} into {p1} at the cathode and {p2} at the anode."),
            format!("Curentul continuu scindează {salt} în {p1} la catod și {p2} la anod."),
        );
    }
}

fn emit_hydrate_dehydrations(em: &mut Emitter) {
    struct HydrateRow {
        hydrate: &'static str,
        product: &'static str,
        name_en: &'static str,
        name_ro: &'static str,
        temp: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const HYDRATES: &[HydrateRow] = &[
        // Sulfates & Alums (complete + real stepwise)
        HydrateRow { hydrate: "CuSO4.5H2O", product: "CuSO4.3H2O", name_en: "Copper(II) sulfate pentahydrate dehydration (stage 1 -> 3H2O)", name_ro: "Deshidratarea CuSO4.5H2O (etapa 1 -> trihidrat)", temp: "63-105 C", obs_en: "Royal-blue vitriol loses two waters turning pale-blue trihydrate.", obs_ro: "Piatra vânătă albastru regal pierde două molecule de apă dând trihidrat albastru pal." },
        HydrateRow { hydrate: "CuSO4.3H2O", product: "CuSO4.H2O", name_en: "Copper(II) sulfate trihydrate dehydration (stage 2 -> 1H2O)", name_ro: "Deshidratarea CuSO4.3H2O (etapa 2 -> monohidrat)", temp: "105-120 C", obs_en: "Pale-blue trihydrate loses two more waters forming bluish-white monohydrate.", obs_ro: "Trihidratul albastru pal pierde încă două ape formând monohidrat alb-albăstrui." },
        HydrateRow { hydrate: "CuSO4.H2O", product: "CuSO4", name_en: "Copper(II) sulfate monohydrate dehydration (final stage)", name_ro: "Deshidratarea CuSO4.H2O (etapa finală anhidră)", temp: "200-260 C", obs_en: "Removes the strongly coordinated final water leaving grayish-white CuSO4.", obs_ro: "Elimină ultima moleculă de apă coordinată lăsând CuSO4 alb-cenușiu." },
        HydrateRow { hydrate: "CaSO4.2H2O", product: "(CaSO4)2.H2O", name_en: "Gypsum calcination to plaster of Paris (hemihydrate)", name_ro: "Calcinarea gipsului la ipsos (semihidrat)", temp: "120-160 C", obs_en: "Crystalline gypsum loses 3/4 of its water forming fast-setting plaster of Paris.", obs_ro: "Gipsul cristalin pierde 3/4 din apă formând ipsosul cu priză rapidă." },
        HydrateRow { hydrate: "(CaSO4)2.H2O", product: "CaSO4", name_en: "Plaster of Paris dehydration to anhydrite", name_ro: "Deshidratarea ipsosului la anhidrit", temp: "180-250 C", obs_en: "Drives off remaining crystal water yielding dead-burned anhydrous CaSO4.", obs_ro: "Elimină apa de cristalizare rămasă producând CaSO4 anhidru." },
        HydrateRow { hydrate: "CaSO4.2H2O", product: "CaSO4", name_en: "Gypsum complete dehydration (to anhydrite)", name_ro: "Deshidratarea completă a gipsului (la anhidrit)", temp: "200-300 C", obs_en: "White selenite/gypsum loses all crystal water forming anhydrous CaSO4.", obs_ro: "Gipsul alb elimină toată apa de cristalizare formând CaSO4 anhidru." },
        HydrateRow { hydrate: "Na2SO4.10H2O", product: "Na2SO4", name_en: "Glauber's salt dehydration (Na2SO4.10H2O)", name_ro: "Deshidratarea sării Glauber (Na2SO4.10H2O)", temp: "32-120 C", obs_en: "Large clear crystals melt in their own crystal water and dry to white Na2SO4.", obs_ro: "Cristalele mari limpezi se topesc în propria apă și se usucă în Na2SO4 alb." },
        HydrateRow { hydrate: "Li2SO4.H2O", product: "Li2SO4", name_en: "Lithium sulfate monohydrate dehydration", name_ro: "Deshidratarea sulfatului de litiu monohidrat", temp: "130-180 C", obs_en: "Colorless monoclinic crystals lose steam leaving white anhydrous Li2SO4.", obs_ro: "Cristalele monoclinice incolore pierd abur lăsând Li2SO4 alb anhidru." },
        HydrateRow { hydrate: "MgSO4.7H2O", product: "MgSO4.H2O", name_en: "Epsom salt partial dehydration (to kieserite)", name_ro: "Deshidratarea parțială a sării Epsom (la kieserit)", temp: "100-150 C", obs_en: "Colorless MgSO4.7H2O loses six waters forming white monohydrate.", obs_ro: "MgSO4.7H2O incolor pierde șase ape formând monohidrat alb." },
        HydrateRow { hydrate: "MgSO4.H2O", product: "MgSO4", name_en: "Kieserite dehydration (MgSO4.H2O)", name_ro: "Deshidratarea kieseritului (MgSO4.H2O)", temp: "200-300 C", obs_en: "Expels final tightly bound water yielding drying agent MgSO4.", obs_ro: "Elimină ultima apă legată puternic producând agentul desicant MgSO4." },
        HydrateRow { hydrate: "MgSO4.7H2O", product: "MgSO4", name_en: "Epsom salt complete dehydration (MgSO4.7H2O)", name_ro: "Deshidratarea completă a sării Epsom (MgSO4.7H2O)", temp: "200-300 C", obs_en: "Clear bitter-salt prisms crumble into opaque white anhydrous MgSO4.", obs_ro: "Prismele limpezi de sare amară se sfărâmă în MgSO4 anhidru alb opac." },
        HydrateRow { hydrate: "FeSO4.7H2O", product: "FeSO4.H2O", name_en: "Green vitriol partial dehydration (to szomolnokite)", name_ro: "Deshidratarea parțială a calaicanului (la monohidrat)", temp: "90-140 C, inert atm", obs_en: "Pale-green FeSO4.7H2O loses six waters yielding whitish monohydrate.", obs_ro: "FeSO4.7H2O verde pal pierde șase ape dând monohidrat albicios." },
        HydrateRow { hydrate: "FeSO4.7H2O", product: "FeSO4", name_en: "Green vitriol complete dehydration (FeSO4.7H2O)", name_ro: "Deshidratarea completă a sulfatului de fier(II) heptahidrat", temp: "250-300 C, inert N2", obs_en: "Blue-green vitriol crystals dry into off-white anhydrous FeSO4.", obs_ro: "Cristalele verde-albăstrui de calaican se usucă în FeSO4 anhidru alb-gălbui." },
        HydrateRow { hydrate: "ZnSO4.7H2O", product: "ZnSO4.H2O", name_en: "White vitriol partial dehydration (to monohydrate)", name_ro: "Deshidratarea parțială a vitriolului alb (la monohidrat)", temp: "70-120 C", obs_en: "Clear ZnSO4.7H2O effloresces six waters forming white monohydrate.", obs_ro: "ZnSO4.7H2O limpede pierde șase ape formând monohidrat alb." },
        HydrateRow { hydrate: "ZnSO4.7H2O", product: "ZnSO4", name_en: "White vitriol complete dehydration (ZnSO4.7H2O)", name_ro: "Deshidratarea completă a sulfatului de zinc heptahidrat", temp: "240-300 C", obs_en: "Loses all seven waters leaving powdery white anhydrous ZnSO4.", obs_ro: "Elimină toate cele șapte ape lăsând pulbere albă de ZnSO4 anhidru." },
        HydrateRow { hydrate: "CoSO4.7H2O", product: "CoSO4.H2O", name_en: "Cobalt(II) sulfate heptahydrate partial dehydration", name_ro: "Deshidratarea parțială a sulfatului de cobalt(II) heptahidrat", temp: "100-140 C", obs_en: "Rose-red crystals lose six waters turning pale-pink monohydrate.", obs_ro: "Cristalele roșu-roz pierd șase ape devenind monohidrat roz pal." },
        HydrateRow { hydrate: "CoSO4.7H2O", product: "CoSO4", name_en: "Cobalt(II) sulfate heptahydrate complete dehydration", name_ro: "Deshidratarea completă a sulfatului de cobalt(II) heptahidrat", temp: "250-320 C", obs_en: "Red vitriol dehydrates completely into lavender-violet anhydrous CoSO4.", obs_ro: "Vitriolul roșu se deshidratează complet în CoSO4 anhidru violet-lavandă." },
        HydrateRow { hydrate: "NiSO4.6H2O", product: "NiSO4", name_en: "Nickel(II) sulfate hexahydrate dehydration", name_ro: "Deshidratarea sulfatului de nichel(II) hexahidrat", temp: "280-350 C", obs_en: "Emerald-green crystals lose water shifting to lemon-yellow anhydrous NiSO4.", obs_ro: "Cristalele verde-smarald pierd apă virând în NiSO4 anhidru galben-lămâie." },
        HydrateRow { hydrate: "MnSO4.4H2O", product: "MnSO4.H2O", name_en: "Manganese(II) sulfate tetrahydrate partial dehydration", name_ro: "Deshidratarea parțială a sulfatului de mangan(II) tetrahidrat", temp: "60-110 C", obs_en: "Pale-pink prisms lose three waters yielding powdery monohydrate.", obs_ro: "Prismele roz pal pierd trei ape dând monohidrat pulverulent." },
        HydrateRow { hydrate: "MnSO4.H2O", product: "MnSO4", name_en: "Manganese(II) sulfate monohydrate dehydration", name_ro: "Deshidratarea sulfatului de mangan(II) monohidrat", temp: "220-280 C", obs_en: "Drives off coordinated water leaving nearly white anhydrous MnSO4.", obs_ro: "Elimină apa coordinată lăsând MnSO4 anhidru aproape alb." },
        HydrateRow { hydrate: "BeSO4.4H2O", product: "BeSO4", name_en: "Beryllium sulfate tetrahydrate dehydration", name_ro: "Deshidratarea sulfatului de beriliu tetrahidrat", temp: "250-350 C", obs_en: "Colorless tetragonal crystals dehydrate cleanly to white BeSO4.", obs_ro: "Cristalele tetragonale incolore se deshidratează curat la BeSO4 alb." },
        HydrateRow { hydrate: "CdSO4.H2O", product: "CdSO4", name_en: "Cadmium sulfate monohydrate dehydration", name_ro: "Deshidratarea sulfatului de cadmiu monohidrat", temp: "110-160 C", obs_en: "White crystals lose steam cleanly yielding anhydrous CdSO4.", obs_ro: "Cristalele albe elimină curat abur producând CdSO4 anhidru." },
        HydrateRow { hydrate: "Al2(SO4)3.18H2O", product: "Al2(SO4)3", name_en: "Aluminum sulfate octadecahydrate dehydration", name_ro: "Deshidratarea sulfatului de aluminiu octadecahidrat", temp: "250-350 C", obs_en: "White silky crystals swell and dry into porous white anhydrous Al2(SO4)3.", obs_ro: "Cristalele albe mătăsoase se umflă și se usucă în Al2(SO4)3 anhidru poros." },
        HydrateRow { hydrate: "Cr2(SO4)3.18H2O", product: "Cr2(SO4)3", name_en: "Chromium(III) sulfate octadecahydrate dehydration", name_ro: "Deshidratarea sulfatului de crom(III) octadecahidrat", temp: "300-400 C", obs_en: "Violet hydrate shifts through green intermediates to peach-pink anhydrous Cr2(SO4)3.", obs_ro: "Hidratul violet trece prin intermediari verzi la Cr2(SO4)3 anhidru roz-piersică." },
        HydrateRow { hydrate: "Fe2(SO4)3.9H2O", product: "Fe2(SO4)3", name_en: "Iron(III) sulfate nonahydrate dehydration", name_ro: "Deshidratarea sulfatului de fier(III) nonahidrat", temp: "175-250 C", obs_en: "Yellowish-violet crystals dry into grayish-white anhydrous Fe2(SO4)3.", obs_ro: "Cristalele galben-violacee se usucă în Fe2(SO4)3 anhidru alb-cenușiu." },
        HydrateRow { hydrate: "KAl(SO4)2.12H2O", product: "KAl(SO4)2", name_en: "Potash alum dehydration (burnt alum)", name_ro: "Deshidratarea alaunului de potasiu (alaun ars)", temp: "180-250 C", obs_en: "Clear octahedral alum melts, froths steam, and swells into spongy white burnt alum.", obs_ro: "Alaunul octaedric limpede se topește, spumează abur și se umflă în alaun ars spongios." },
        HydrateRow { hydrate: "NH4Al(SO4)2.12H2O", product: "NH4Al(SO4)2", name_en: "Ammonium alum dehydration", name_ro: "Deshidratarea alaunului de amoniu", temp: "180-250 C", obs_en: "Colorless octahedra lose 12 waters forming light porous anhydrous ammonium alum.", obs_ro: "Octaedrele incolore pierd 12 ape formând alaun de amoniu anhidru poros." },
        HydrateRow { hydrate: "NaAl(SO4)2.12H2O", product: "NaAl(SO4)2", name_en: "Sodium alum dehydration", name_ro: "Deshidratarea alaunului de sodiu", temp: "150-220 C", obs_en: "Efflorescent alum crystals dry into white anhydrous sodium alum.", obs_ro: "Cristalele eflorescente se usucă în alaun de sodiu anhidru alb." },
        HydrateRow { hydrate: "KCr(SO4)2.12H2O", product: "KCr(SO4)2", name_en: "Chrome alum dehydration", name_ro: "Deshidratarea alaunului de crom", temp: "200-350 C", obs_en: "Deep ruby-violet octahedra lose water shifting dramatically to green-lilac powder.", obs_ro: "Octaedrele violet-rubiniu intens pierd apă virând în pulbere verde-liliachie." },
        HydrateRow { hydrate: "NH4Fe(SO4)2.12H2O", product: "NH4Fe(SO4)2", name_en: "Ferric ammonium alum dehydration", name_ro: "Deshidratarea alaunului feric de amoniu", temp: "150-230 C", obs_en: "Pale-amethyst octahedra melt and dehydrate to yellowish anhydrous double sulfate.", obs_ro: "Octaedrele ametist pal se topesc și se deshidratează în sulfat dublu anhidru gălbui." },
        HydrateRow { hydrate: "(NH4)2Fe(SO4)2.6H2O", product: "(NH4)2Fe(SO4)2", name_en: "Mohr's salt dehydration", name_ro: "Deshidratarea sării Mohr", temp: "110-180 C, inert N2", obs_en: "Pale blue-green crystals release six waters forming off-white anhydrous Mohr's salt.", obs_ro: "Cristalele verde-albăstrui pal elimină șase ape formând sare Mohr anhidră albicioasă." },
        HydrateRow { hydrate: "(NH4)2Ni(SO4)2.6H2O", product: "(NH4)2Ni(SO4)2", name_en: "Nickel ammonium sulfate hexahydrate dehydration", name_ro: "Deshidratarea sulfatului dublu de nichel și amoniu hexahidrat", temp: "150-220 C", obs_en: "Blue-green Tutton's salt loses six waters turning yellow-green.", obs_ro: "Sarea Tutton verde-albăstruie pierde șase ape devenind galben-verzuie." },
        // Halide hydrates (color-changing humidity indicators & desiccants)
        HydrateRow { hydrate: "CoCl2.6H2O", product: "CoCl2.2H2O", name_en: "Cobalt(II) chloride hexahydrate partial dehydration (pink -> violet)", name_ro: "Deshidratarea parțială a CoCl2.6H2O (roz -> violet)", temp: "50-85 C", obs_en: "Magenta-pink hexahydrate loses four waters turning rich purple-violet dihydrate.", obs_ro: "Hexahidratul roz-magenta pierde patru ape devenind dihidrat violet intens." },
        HydrateRow { hydrate: "CoCl2.2H2O", product: "CoCl2", name_en: "Cobalt(II) chloride dihydrate dehydration (violet -> blue)", name_ro: "Deshidratarea CoCl2.2H2O (violet -> albastru)", temp: "120-160 C", obs_en: "Purple dihydrate loses final two waters turning vivid sky-blue CoCl2.", obs_ro: "Dihidratul violet pierde ultimele două ape virând în CoCl2 albastru-cer intens." },
        HydrateRow { hydrate: "CoCl2.6H2O", product: "CoCl2", name_en: "Cobalt(II) chloride moisture-indicator dehydration", name_ro: "Deshidratarea indicatorului de umiditate CoCl2.6H2O", temp: "120-160 C", obs_en: "Classic hygrometer color shift: crimson-pink crystals turn intense sky blue.", obs_ro: "Viraj clasic de higrometru: cristalele roz-carmin devin albastru-cer intens." },
        HydrateRow { hydrate: "NiCl2.6H2O", product: "NiCl2", name_en: "Nickel(II) chloride hexahydrate dehydration", name_ro: "Deshidratarea clorurii de nichel(II) hexahidrat", temp: "140-200 C", obs_en: "Bright-green crystals dry dramatically into golden-yellow anhydrous NiCl2.", obs_ro: "Cristalele verde aprins se usucă spectaculos în NiCl2 anhidru galben-auriu." },
        HydrateRow { hydrate: "CuCl2.2H2O", product: "CuCl2", name_en: "Copper(II) chloride dihydrate dehydration", name_ro: "Deshidratarea clorurii de cupru(II) dihidrat", temp: "110-150 C", obs_en: "Turquoise blue-green needles shift cleanly to yellowish-brown anhydrous CuCl2.", obs_ro: "Acele turcoaz albastru-verzui virează curat în CuCl2 anhidru galben-brun." },
        HydrateRow { hydrate: "BaCl2.2H2O", product: "BaCl2", name_en: "Barium chloride dihydrate dehydration", name_ro: "Deshidratarea clorurii de bariu dihidrat", temp: "115-160 C", obs_en: "Textbook gravimetric moisture test: white plates lose two waters cleanly.", obs_ro: "Test gravimetric clasic: plăcuțele albe elimină curat două molecule de apă." },
        HydrateRow { hydrate: "BaBr2.2H2O", product: "BaBr2", name_en: "Barium bromide dihydrate dehydration", name_ro: "Deshidratarea bromurii de bariu dihidrat", temp: "120-160 C", obs_en: "Colorless monoclinic crystals dry into white anhydrous BaBr2.", obs_ro: "Cristalele monoclinice incolore se usucă în BaBr2 anhidru alb." },
        HydrateRow { hydrate: "CaCl2.6H2O", product: "CaCl2.2H2O", name_en: "Calcium chloride hexahydrate partial dehydration", name_ro: "Deshidratarea parțială a clorurii de calciu hexahidrat", temp: "50-120 C", obs_en: "Melts at 30 C and boils off four waters forming white dihydrate.", obs_ro: "Se topește la 30 C și elimină patru ape formând dihidrat alb." },
        HydrateRow { hydrate: "CaCl2.2H2O", product: "CaCl2", name_en: "Calcium chloride dihydrate dehydration (desiccant regeneration)", name_ro: "Deshidratarea CaCl2.2H2O (regenerarea desicantului)", temp: "200-260 C", obs_en: "Regenerates porous white hygroscopic anhydrous CaCl2 granules.", obs_ro: "Regenerează granulele poroase albe higroscopice de CaCl2 anhidru." },
        HydrateRow { hydrate: "CaCl2.6H2O", product: "CaCl2", name_en: "Calcium chloride hexahydrate complete dehydration", name_ro: "Deshidratarea completă a clorurii de calciu hexahidrat", temp: "200-260 C", obs_en: "Drives off all six waters restoring dry desiccant CaCl2.", obs_ro: "Elimină toate cele șase ape refăcând desicantul uscat CaCl2." },
        HydrateRow { hydrate: "SrCl2.6H2O", product: "SrCl2", name_en: "Strontium chloride hexahydrate dehydration", name_ro: "Deshidratarea clorurii de stronțiu hexahidrat", temp: "150-250 C", obs_en: "Colorless needles lose six waters forming white crystalline SrCl2.", obs_ro: "Acele incolore pierd șase ape formând SrCl2 alb cristalin." },
        HydrateRow { hydrate: "CaBr2.6H2O", product: "CaBr2", name_en: "Calcium bromide hexahydrate dehydration", name_ro: "Deshidratarea bromurii de calciu hexahidrat", temp: "180-240 C", obs_en: "Deliquescent hydrate dries cleanly into white anhydrous CaBr2.", obs_ro: "Hidratul delicvescent se usucă curat în CaBr2 anhidru alb." },
        HydrateRow { hydrate: "LiCl.H2O", product: "LiCl", name_en: "Lithium chloride monohydrate dehydration", name_ro: "Deshidratarea clorurii de litiu monohidrat", temp: "100-150 C", obs_en: "Loses crystal water giving strongly hygroscopic white LiCl.", obs_ro: "Pierde apa de cristalizare dând LiCl alb puternic higroscopic." },
        HydrateRow { hydrate: "LiBr.2H2O", product: "LiBr", name_en: "Lithium bromide dihydrate dehydration", name_ro: "Deshidratarea bromurii de litiu dihidrat", temp: "160-200 C", obs_en: "Dehydrates into white ultra-desiccant LiBr used in absorption chillers.", obs_ro: "Se deshidratează în LiBr alb ultradesicant pentru răcitoare cu absorbție." },
        HydrateRow { hydrate: "NaBr.2H2O", product: "NaBr", name_en: "Sodium bromide dihydrate dehydration", name_ro: "Deshidratarea bromurii de sodiu dihidrat", temp: "60-110 C", obs_en: "Colorless prisms lose two waters yielding cubic white NaBr.", obs_ro: "Prismele incolore pierd două ape producând NaBr cubic alb." },
        HydrateRow { hydrate: "NaI.2H2O", product: "NaI", name_en: "Sodium iodide dihydrate dehydration", name_ro: "Deshidratarea iodurii de sodiu dihidrat", temp: "70-120 C", obs_en: "Dehydrates smoothly leaving hygroscopic white NaI.", obs_ro: "Se deshidratează lin lăsând NaI alb higroscopic." },
        HydrateRow { hydrate: "MnCl2.4H2O", product: "MnCl2", name_en: "Manganese(II) chloride tetrahydrate dehydration", name_ro: "Deshidratarea clorurii de mangan(II) tetrahidrat", temp: "200-250 C, dry HCl/N2", obs_en: "Rose-pink crystals dehydrate into pale-pink flaky anhydrous MnCl2.", obs_ro: "Cristalele roz se deshidratează în fulgi roz pal de MnCl2 anhidru." },
        HydrateRow { hydrate: "FeCl2.4H2O", product: "FeCl2", name_en: "Iron(II) chloride tetrahydrate dehydration", name_ro: "Deshidratarea clorurii de fier(II) tetrahidrat", temp: "160-220 C, inert N2", obs_en: "Pale blue-green crystals dry under N2 into off-white flaky FeCl2.", obs_ro: "Cristalele verde-albăstrui pal se usucă sub N2 în fulgi albicioși de FeCl2." },
        HydrateRow { hydrate: "SnCl2.2H2O", product: "SnCl2", name_en: "Tin(II) chloride dihydrate dehydration", name_ro: "Deshidratarea clorurii de staniu(II) dihidrat", temp: "100-150 C, dry vacuum", obs_en: "Colorless crystals lose water yielding white waxy anhydrous SnCl2.", obs_ro: "Cristalele incolore pierd apă producând SnCl2 anhidru alb ceros." },
        HydrateRow { hydrate: "CdCl2.H2O", product: "CdCl2", name_en: "Cadmium chloride monohydrate dehydration", name_ro: "Deshidratarea clorurii de cadmiu monohidrat", temp: "110-160 C", obs_en: "White crystals lose steam cleanly leaving pearlescent CdCl2.", obs_ro: "Cristalele albe pierd curat abur lăsând CdCl2 sidefiu." },
        HydrateRow { hydrate: "MgCl2.6H2O", product: "MgCl2.2H2O", name_en: "Magnesium chloride hexahydrate gentle dehydration", name_ro: "Deshidratarea blândă a clorurii de magneziu hexahidrat", temp: "110-160 C", obs_en: "Gentle drying removes four waters before hydrolysis sets in.", obs_ro: "Uscarea blândă elimină patru ape înainte de declanșarea hidrolizei." },
        // Carbonates, borates, phosphates, thiosulfates, acetates, hydroxides, oxalates, chromates, nitrates
        HydrateRow { hydrate: "Na2CO3.10H2O", product: "Na2CO3.H2O", name_en: "Washing soda efflorescence (to monohydrate)", name_ro: "Eflorescența sodei de rufe (la monohidrat)", temp: "35-60 C, dry air", obs_en: "Clear washing-soda crystals spontaneously crumble to white monohydrate powder.", obs_ro: "Cristalele limpezi de sodă de rufe se sfărâmă spontan în pulbere albă monohidrat." },
        HydrateRow { hydrate: "Na2CO3.H2O", product: "Na2CO3", name_en: "Sodium carbonate monohydrate dehydration", name_ro: "Deshidratarea carbonatului de sodiu monohidrat", temp: "110-150 C", obs_en: "Drives off last crystal water forming dry white soda ash.", obs_ro: "Elimină ultima apă de cristalizare formând sodă calcinată albă uscată." },
        HydrateRow { hydrate: "Na2CO3.10H2O", product: "Na2CO3", name_en: "Washing soda complete dehydration (Na2CO3.10H2O)", name_ro: "Deshidratarea completă a sodei de rufe (Na2CO3.10H2O)", temp: "110-180 C", obs_en: "Transparent crystals lose ten waters turning into powdery white soda ash.", obs_ro: "Cristalele transparente pierd zece ape devenind sodă calcinată albă." },
        HydrateRow { hydrate: "K2CO3.2H2O", product: "K2CO3", name_en: "Potassium carbonate dihydrate dehydration", name_ro: "Deshidratarea carbonatului de potasiu dihidrat", temp: "130-180 C", obs_en: "White crystals dry cleanly into hygroscopic anhydrous potash.", obs_ro: "Cristalele albe se usucă curat în potasă anhidră higroscopică." },
        HydrateRow { hydrate: "Na2B4O7.10H2O", product: "Na2B4O7", name_en: "Borax dehydration (borax-bead preparation)", name_ro: "Deshidratarea boraxului (prepararea perlei de borax)", temp: "350-450 C", obs_en: "Borax puffs up dramatically losing ten waters before fusing to a clear glass bead.", obs_ro: "Boraxul se umflă spectaculos pierzând zece ape înainte de a se topi în perlă sticloasă." },
        HydrateRow { hydrate: "Na2B4O7.5H2O", product: "Na2B4O7", name_en: "Borax pentahydrate dehydration", name_ro: "Deshidratarea boraxului pentahidrat", temp: "300-400 C", obs_en: "White tincalconite dehydrates smoothly to anhydrous Na2B4O7.", obs_ro: "Tincalconitul alb se deshidratează lin în Na2B4O7 anhidru." },
        HydrateRow { hydrate: "Na2S2O3.5H2O", product: "Na2S2O3", name_en: "Sodium thiosulfate pentahydrate dehydration (hypo)", name_ro: "Deshidratarea tiosulfatului de sodiu pentahidrat", temp: "100-140 C", obs_en: "Large clear prisms melt at 48 C and dry into white anhydrous Na2S2O3.", obs_ro: "Prismele mari limpezi se topesc la 48 C și se usucă în Na2S2O3 anhidru alb." },
        HydrateRow { hydrate: "Na2SO3.7H2O", product: "Na2SO3", name_en: "Sodium sulfite heptahydrate dehydration", name_ro: "Deshidratarea sulfitului de sodiu heptahidrat", temp: "100-150 C, inert atm", obs_en: "Clear crystals effloresce seven waters forming white anhydrous Na2SO3.", obs_ro: "Cristalele limpezi pierd șapte ape formând Na2SO3 anhidru alb." },
        HydrateRow { hydrate: "Na2S.9H2O", product: "Na2S", name_en: "Sodium sulfide nonahydrate dehydration", name_ro: "Deshidratarea sulfurii de sodiu nonahidrat", temp: "150-300 C, vacuum/N2", obs_en: "Deliquescent clear cubes dry under inert gas into off-white Na2S.", obs_ro: "Cuburile limpezi delicvescente se usucă sub gaz inert în Na2S albicios." },
        HydrateRow { hydrate: "Na3PO4.12H2O", product: "Na3PO4", name_en: "Trisodium phosphate dodecahydrate dehydration", name_ro: "Deshidratarea fosfatului trisodic dodecahidrat", temp: "100-180 C", obs_en: "White crystals melt in crystal water and dry to anhydrous TSP.", obs_ro: "Cristalele albe se topesc în apa de cristalizare și se usucă în Na3PO4 anhidru." },
        HydrateRow { hydrate: "Na2HPO4.12H2O", product: "Na2HPO4", name_en: "Disodium phosphate dodecahydrate dehydration", name_ro: "Deshidratarea fosfatului disodic dodecahidrat", temp: "95-130 C", obs_en: "Efflorescent crystals lose twelve waters yielding anhydrous buffer salt.", obs_ro: "Cristalele eflorescente pierd douăsprezece ape dând sare tampon anhidră." },
        HydrateRow { hydrate: "NaH2PO4.2H2O", product: "NaH2PO4", name_en: "Monosodium phosphate dihydrate dehydration", name_ro: "Deshidratarea fosfatului monosodic dihidrat", temp: "100-130 C", obs_en: "Colorless crystals dehydrate cleanly before pyrophosphate condensation.", obs_ro: "Cristalele incolore se deshidratează curat înainte de condensarea la pirofosfat." },
        HydrateRow { hydrate: "CH3COONa.3H2O", product: "CH3COONa", name_en: "Sodium acetate trihydrate dehydration (hot-ice salt)", name_ro: "Deshidratarea acetatului de sodiu trihidrat (gheață fierbinte)", temp: "120-160 C", obs_en: "Clear crystals melt at 58 C and boil dry into white anhydrous CH3COONa.", obs_ro: "Cristalele limpezi se topesc la 58 C și se usucă prin fierbere în CH3COONa alb." },
        HydrateRow { hydrate: "Ba(OH)2.8H2O", product: "Ba(OH)2", name_en: "Barium hydroxide octahydrate dehydration", name_ro: "Deshidratarea hidroxidului de bariu octahidrat", temp: "100-180 C, CO2-free", obs_en: "Colorless crystals lose eight waters yielding white anhydrous Ba(OH)2.", obs_ro: "Cristalele incolore pierd opt ape producând Ba(OH)2 anhidru alb." },
        HydrateRow { hydrate: "Sr(OH)2.8H2O", product: "Sr(OH)2", name_en: "Strontium hydroxide octahydrate dehydration", name_ro: "Deshidratarea hidroxidului de stronțiu octahidrat", temp: "100-180 C, CO2-free", obs_en: "White crystals release eight waters cleanly leaving anhydrous Sr(OH)2.", obs_ro: "Cristalele albe elimină curat opt ape lăsând Sr(OH)2 anhidru." },
        HydrateRow { hydrate: "LiOH.H2O", product: "LiOH", name_en: "Lithium hydroxide monohydrate dehydration", name_ro: "Deshidratarea hidroxidului de litiu monohidrat", temp: "110-160 C, CO2-free", obs_en: "Produces white anhydrous LiOH used in spacecraft CO2 scrubbers.", obs_ro: "Produce LiOH anhidru alb utilizat în filtrele spațiale de CO2." },
        HydrateRow { hydrate: "Ca(NO3)2.4H2O", product: "Ca(NO3)2", name_en: "Calcium nitrate tetrahydrate dehydration", name_ro: "Deshidratarea azotatului de calciu tetrahidrat", temp: "130-180 C", obs_en: "Norwegian saltpeter melts and boils off four waters leaving dry Ca(NO3)2.", obs_ro: "Salpetrul de Norvegia se topește și elimină patru ape lăsând Ca(NO3)2 uscat." },
        HydrateRow { hydrate: "Sr(NO3)2.4H2O", product: "Sr(NO3)2", name_en: "Strontium nitrate tetrahydrate dehydration", name_ro: "Deshidratarea azotatului de stronțiu tetrahidrat", temp: "100-140 C", obs_en: "Colorless hydrate dries cleanly to pyrotechnic-grade anhydrous Sr(NO3)2.", obs_ro: "Hidratul incolor se usucă curat în Sr(NO3)2 anhidru." },
        HydrateRow { hydrate: "H2C2O4.2H2O", product: "H2C2O4", name_en: "Oxalic acid dihydrate dehydration", name_ro: "Deshidratarea acidului oxalic dihidrat", temp: "100-110 C, dry oven", obs_en: "Colorless prisms lose two waters smoothly yielding white anhydrous H2C2O4.", obs_ro: "Prismele incolore pierd lin două ape producând H2C2O4 anhidru alb." },
        HydrateRow { hydrate: "CaC2O4.H2O", product: "CaC2O4", name_en: "Calcium oxalate monohydrate dehydration (whewellite TGA)", name_ro: "Deshidratarea oxalatului de calciu monohidrat (etalon ATG)", temp: "140-220 C", obs_en: "First textbook TGA calibration step: crisp loss of one crystal water.", obs_ro: "Prima etapă etalon de analiză termogravimetrică: pierderea netă a unei ape." },
        HydrateRow { hydrate: "K4[Fe(CN)6].3H2O", product: "K4[Fe(CN)6]", name_en: "Potassium ferrocyanide trihydrate dehydration", name_ro: "Deshidratarea ferocianurii de potasiu trihidrat", temp: "100-120 C", obs_en: "Lemon-yellow crystals turn opaque white anhydrous powder on losing three waters.", obs_ro: "Cristalele galben-lămâie devin pulbere albă opacă anhidră la pierderea a trei ape." },
        HydrateRow { hydrate: "Na2SiO3.9H2O", product: "Na2SiO3", name_en: "Sodium metasilicate nonahydrate dehydration", name_ro: "Deshidratarea metasilicatului de sodiu nonahidrat", temp: "100-200 C", obs_en: "Translucent alkaline crystals dry into white anhydrous Na2SiO3.", obs_ro: "Cristalele translucide alcaline se usucă în Na2SiO3 anhidru alb." },
        HydrateRow { hydrate: "Na2WO4.2H2O", product: "Na2WO4", name_en: "Sodium tungstate dihydrate dehydration", name_ro: "Deshidratarea wolframatului de sodiu dihidrat", temp: "100-150 C", obs_en: "Lustrous white rhombic plates lose two waters cleanly.", obs_ro: "Plăcuțele rombice albe lucioase pierd curat două molecule de apă." },
        HydrateRow { hydrate: "Na2MoO4.2H2O", product: "Na2MoO4", name_en: "Sodium molybdate dihydrate dehydration", name_ro: "Deshidratarea molibdatului de sodiu dihidrat", temp: "100-150 C", obs_en: "White lustrous flakes dehydrate cleanly to anhydrous Na2MoO4.", obs_ro: "Fulgii albi lucioși se deshidratează curat la Na2MoO4 anhidru." },
        HydrateRow { hydrate: "Na2CrO4.4H2O", product: "Na2CrO4", name_en: "Sodium chromate tetrahydrate dehydration", name_ro: "Deshidratarea cromatului de sodiu tetrahidrat", temp: "100-140 C", obs_en: "Bright-yellow hygroscopic crystals dry into yellow anhydrous Na2CrO4.", obs_ro: "Cristalele galben aprins higroscopice se usucă în Na2CrO4 anhidru galben." },
        HydrateRow { hydrate: "Na2Cr2O7.2H2O", product: "Na2Cr2O7", name_en: "Sodium dichromate dihydrate dehydration", name_ro: "Deshidratarea dicromatului de sodiu dihidrat", temp: "100-130 C", obs_en: "Red-orange deliquescent needles dehydrate into deep-orange anhydrous salt.", obs_ro: "Acele roșu-portocalii delicvescente se deshidratează în sare anhidră portocaliu intens." },
        HydrateRow { hydrate: "LiClO4.3H2O", product: "LiClO4", name_en: "Lithium perchlorate trihydrate dehydration", name_ro: "Deshidratarea percloratului de litiu trihidrat", temp: "150-180 C, vacuum", obs_en: "Colorless hexagonal needles lose three waters yielding anhydrous LiClO4.", obs_ro: "Acele hexagonale incolore pierd trei ape producând LiClO4 anhidru." },
        HydrateRow { hydrate: "Mg(ClO4)2.6H2O", product: "Mg(ClO4)2", name_en: "Magnesium perchlorate hexahydrate dehydration (Anhydrone)", name_ro: "Deshidratarea percloratului de magneziu hexahidrat (Anhydrone)", temp: "220-250 C, vacuum", obs_en: "Regenerates ultra-powerful laboratory drying agent Anhydrone.", obs_ro: "Regenerează agentul desicant de laborator extrem de puternic Anhydrone." },
    ];

    for h in HYDRATES {
        em.push(
            &format!("thm_deh_{}_{}", slugify(h.hydrate), slugify(h.product)),
            h.name_en.to_owned(),
            h.name_ro.to_owned(),
            Thermal,
            vec![s(h.hydrate, "s")],
            vec![s(h.product, "s"), s("H2O", "g")],
            true,
            h.temp.to_owned(),
            h.temp
                .replace("inert atm", "atmosferă inertă")
                .replace("inert N2", "N2 inert")
                .replace("dry HCl/N2", "HCl/N2 uscat")
                .replace("dry vacuum", "vid uscat")
                .replace("dry air", "aer uscat")
                .replace("vacuum/N2", "vid/N2")
                .replace("CO2-free", "fără CO2")
                .replace("dry oven", "etuvă uscată")
                .replace("vacuum", "vid"),
            h.obs_en.to_owned(),
            h.obs_ro.to_owned(),
        );
    }

    // Authentic thermal hydrolysis of strongly polarizing chloride hexahydrates
    for &(hyd, ox, en, ro_gen, temp, obs_en, obs_ro) in &[
        (
            "MgCl2.6H2O", "MgO", "Magnesium chloride hexahydrate", "clorurii de magneziu hexahidrat", "300-500 C, fume hood",
            "Strong heating hydrolyzes MgCl2.6H2O into white MgO, acidic HCl fumes, and steam instead of anhydrous MgCl2.",
            "Încălzirea puternică hidrolizează MgCl2.6H2O în MgO alb, vapori acizi de HCl și abur în loc de MgCl2 anhidru.",
        ),
        (
            "AlCl3.6H2O", "Al2O3", "Aluminum chloride hexahydrate", "clorurii de aluminiu hexahidrat", "200-400 C, fume hood",
            "Cannot be dried thermally to AlCl3: evolves dense HCl fumes and steam leaving white Al2O3.",
            "Nu se poate usca termic la AlCl3: degajă fum dens de HCl și abur lăsând Al2O3 alb.",
        ),
        (
            "FeCl3.6H2O", "Fe2O3", "Iron(III) chloride hexahydrate", "clorurii de fier(III) hexahidrat", "200-400 C, fume hood",
            "Yellow-brown deliquescent lumps hydrolyze completely into red-brown Fe2O3, HCl gas, and steam.",
            "Bulgării galben-bruni delicvescenți hidrolizează complet în Fe2O3 roșu-brun, HCl gazos și abur.",
        ),
        (
            "CrCl3.6H2O", "Cr2O3", "Chromium(III) chloride hexahydrate", "clorurii de crom(III) hexahidrat", "300-500 C, fume hood",
            "Dark-green crystals undergo thermal hydrolysis releasing HCl and steam to leave olive-green Cr2O3.",
            "Cristalele verde închis suferă hidroliză termică eliberând HCl și abur, lăsând Cr2O3 verde-măsliniu.",
        ),
    ] {
        em.push(
            &format!("thm_hydrol_{}", slugify(hyd)),
            format!("{en} thermal hydrolysis"),
            format!("Hidroliza termică a {ro_gen}"),
            Thermal,
            vec![s(hyd, "s")],
            vec![s(ox, "s"), s("HCl", "g"), s("H2O", "g")],
            false,
            temp.to_owned(),
            temp.replace("fume hood", "nișă"),
            obs_en.to_owned(),
            obs_ro.to_owned(),
        );
    }
}

fn emit_chalcogenide_roasting(em: &mut Emitter) {
    struct RoastRow {
        ore: &'static str,
        prod: &'static str,
        prod_ph: &'static str,
        gas: &'static str,
        name_en: &'static str,
        name_ro: &'static str,
        temp: &'static str,
        obs_en: &'static str,
        obs_ro: &'static str,
    }

    #[rustfmt::skip]
    const ROASTS: &[RoastRow] = &[
        // Sulfide oxidative dead roasting (FeS2 is curated in reactions.rs)
        RoastRow { ore: "ZnS", prod: "ZnO", prod_ph: "s", gas: "SO2", name_en: "Sphalerite (ZnS) roasting", name_ro: "Prăjirea blendei (ZnS)", temp: "850-950 C, fluidized bed", obs_en: "Exothermic roasting converts ZnS concentrate into ZnO calcine and SO2 for H2SO4.", obs_ro: "Prăjirea exotermă transformă concentratul de ZnS în calcină ZnO și SO2." },
        RoastRow { ore: "PbS", prod: "PbO", prod_ph: "s", gas: "SO2", name_en: "Galena (PbS) oxidative roasting", name_ro: "Prăjirea oxidativă a galenei (PbS)", temp: "700-850 C, sinter machine", obs_en: "Silvery-gray galena roasts into yellow-orange PbO sinter evolving SO2.", obs_ro: "Galena gri-argintie se prăjește în aglomerat galben-portocaliu de PbO cu SO2." },
        RoastRow { ore: "CuS", prod: "CuO", prod_ph: "s", gas: "SO2", name_en: "Covellite (CuS) dead roasting", name_ro: "Prăjirea covelinei (CuS)", temp: "600-800 C", obs_en: "Indigo-black CuS oxidizes exothermically to black CuO and pungent SO2.", obs_ro: "CuS indigo-negru se oxidează exoterm în CuO negru și SO2 înțepător." },
        RoastRow { ore: "Cu2S", prod: "Cu2O", prod_ph: "s", gas: "SO2", name_en: "Chalcocite (Cu2S) partial roasting (to Cu2O)", name_ro: "Prăjirea parțială a calcozinei (Cu2S la Cu2O)", temp: "700-900 C, controlled air", obs_en: "Roasts copper(I) sulfide into red Cu2O and SO2 gas.", obs_ro: "Prăjește sulfura de cupru(I) în Cu2O roșu și SO2 gazos." },
        RoastRow { ore: "Cu2S", prod: "CuO", prod_ph: "s", gas: "SO2", name_en: "Chalcocite (Cu2S) dead roasting (to CuO)", name_ro: "Prăjirea completă a calcozinei (Cu2S la CuO)", temp: "750-950 C, excess air", obs_en: "Complete oxidation produces black CuO calcine and SO2.", obs_ro: "Oxidarea completă produce calcină neagră de CuO și SO2." },
        RoastRow { ore: "Cu2S", prod: "Cu", prod_ph: "l", gas: "SO2", name_en: "Chalcocite converting to blister copper (Peirce-Smith)", name_ro: "Convertizarea calcozinei în cupru brut (Peirce-Smith)", temp: "1200-1250 C, air blow", obs_en: "Air blown through molten white metal produces blister copper and SO2.", obs_ro: "Insuflarea aerului prin mata topită produce cupru brut și SO2." },
        RoastRow { ore: "FeS", prod: "Fe2O3", prod_ph: "s", gas: "SO2", name_en: "Pyrrhotite / troilite (FeS) roasting", name_ro: "Prăjirea pirotinei / sulfurii de fier(II) (FeS)", temp: "650-850 C, air", obs_en: "Dark FeS glows red-hot converting to brick-red hematite cinder and SO2.", obs_ro: "FeS închis devine incandescent trecând în cenușă roșie de hematită și SO2." },
        RoastRow { ore: "NiS", prod: "NiO", prod_ph: "s", gas: "SO2", name_en: "Millerite (NiS) roasting", name_ro: "Prăjirea sulfurii de nichel(II) (NiS)", temp: "850-1000 C, fluidized bed", obs_en: "Converts nickel sulfide matte into green-gray NiO and SO2.", obs_ro: "Transformă mata de sulfură de nichel în NiO gri-verzui și SO2." },
        RoastRow { ore: "Ni3S2", prod: "NiO", prod_ph: "s", gas: "SO2", name_en: "Heazlewoodite / nickel matte (Ni3S2) roasting", name_ro: "Prăjirea matei de nichel (Ni3S2)", temp: "900-1100 C, fluidized bed", obs_en: "Industrial roasting of Bessemer nickel matte to granular NiO and SO2.", obs_ro: "Prăjirea industrială a matei de nichel în NiO granular și SO2." },
        RoastRow { ore: "CoS", prod: "CoO", prod_ph: "s", gas: "SO2", name_en: "Cobalt(II) sulfide roasting", name_ro: "Prăjirea sulfurii de cobalt(II) (CoS)", temp: "850-1000 C", obs_en: "Black CoS roasts in air yielding olive-gray CoO and SO2.", obs_ro: "CoS negru se prăjește în aer producând CoO gri-măsliniu și SO2." },
        RoastRow { ore: "Co3S4", prod: "Co3O4", prod_ph: "s", gas: "SO2", name_en: "Linnaeite (Co3S4) roasting", name_ro: "Prăjirea linneitului (Co3S4)", temp: "650-800 C", obs_en: "Cobalt spinel sulfide oxidizes to black Co3O4 spinel and SO2.", obs_ro: "Sulfura spinelică de cobalt se oxidează în spinel negru Co3O4 și SO2." },
        RoastRow { ore: "MnS", prod: "MnO", prod_ph: "s", gas: "SO2", name_en: "Alabandite (MnS) roasting (to MnO)", name_ro: "Prăjirea sulfurii de mangan(II) (la MnO)", temp: "700-850 C, limited O2", obs_en: "Green MnS roasts to olive-green MnO releasing pungent SO2.", obs_ro: "MnS verde se prăjește în MnO verde-măsliniu degajând SO2 înțepător." },
        RoastRow { ore: "MnS", prod: "Mn3O4", prod_ph: "s", gas: "SO2", name_en: "Manganese(II) sulfide oxidative roasting (to Mn3O4)", name_ro: "Prăjirea oxidativă a MnS (la Mn3O4)", temp: "850-1000 C, excess air", obs_en: "Excess air oxidizes MnS into brownish-black Mn3O4 and SO2.", obs_ro: "Excesul de aer oxidează MnS în Mn3O4 brun-negru și SO2." },
        RoastRow { ore: "CdS", prod: "CdO", prod_ph: "s", gas: "SO2", name_en: "Greenockite (CdS) roasting", name_ro: "Prăjirea sulfurii de cadmiu (CdS)", temp: "650-800 C, fume hood", obs_en: "Yellow-orange CdS darkens into brown CdO while evolving SO2.", obs_ro: "CdS galben-portocaliu se închide la CdO brun degajând SO2." },
        RoastRow { ore: "HgS", prod: "Hg", prod_ph: "l", gas: "SO2", name_en: "Cinnabar (HgS) roasting (mercury extraction)", name_ro: "Prăjirea cinabrului (HgS — extracția mercurului)", temp: "600-700 C, condenser kiln", obs_en: "Scarlet cinnabar releases metallic mercury vapor (condensed to liquid Hg) and SO2.", obs_ro: "Cinabrul stacojiu degajă vapori de mercur (condensați în Hg lichid) și SO2." },
        RoastRow { ore: "Ag2S", prod: "Ag", prod_ph: "s", gas: "SO2", name_en: "Argentite (Ag2S) roasting", name_ro: "Prăjirea argentitului (Ag2S)", temp: "600-800 C, air", obs_en: "Black silver sulfide oxidizes directly to lustrous metallic Ag and SO2.", obs_ro: "Sulfura neagră de argint se oxidează direct în argint metalic lucios și SO2." },
        RoastRow { ore: "MoS2", prod: "MoO3", prod_ph: "s", gas: "SO2", name_en: "Molybdenite (MoS2) roasting", name_ro: "Prăjirea molibdenitului (MoS2)", temp: "550-650 C, hearth roaster", obs_en: "Silvery-black MoS2 roasts cleanly into pale-yellow technical MoO3 and SO2.", obs_ro: "MoS2 negru-argintiu se prăjește curat în MoO3 tehnic galben pal și SO2." },
        RoastRow { ore: "WS2", prod: "WO3", prod_ph: "s", gas: "SO2", name_en: "Tungstenite (WS2) roasting", name_ro: "Prăjirea disulfurii de wolfram (WS2)", temp: "650-800 C", obs_en: "Dark-gray WS2 converts exothermically into canary-yellow WO3 and SO2.", obs_ro: "WS2 cenușiu închis se transformă exoterm în WO3 galben-canar și SO2." },
        RoastRow { ore: "Sb2S3", prod: "Sb2O3", prod_ph: "s", gas: "SO2", name_en: "Stibnite (Sb2S3) roasting", name_ro: "Prăjirea stibinei (Sb2S3)", temp: "500-600 C", obs_en: "Gray metallic stibnite yields white volatile Sb2O3 fumes and SO2.", obs_ro: "Stibina cenușie metalică produce fum alb volatil de Sb2O3 și SO2." },
        RoastRow { ore: "Bi2S3", prod: "Bi2O3", prod_ph: "s", gas: "SO2", name_en: "Bismuthinite (Bi2S3) roasting", name_ro: "Prăjirea bismutinitului (Bi2S3)", temp: "550-700 C", obs_en: "Steel-gray Bi2S3 roasts cleanly into bright-yellow Bi2O3 and SO2.", obs_ro: "Bi2S3 cenușiu-oțel se prăjește curat în Bi2O3 galben aprins și SO2." },
        RoastRow { ore: "As2S3", prod: "As2O3", prod_ph: "s", gas: "SO2", name_en: "Orpiment (As2S3) roasting", name_ro: "Prăjirea orpimentului (As2S3)", temp: "400-550 C, fume hood", obs_en: "Yellow As2S3 oxidizes yielding white sublimed As2O3 and SO2.", obs_ro: "As2S3 galben se oxidează producând As2O3 alb sublimat și SO2." },
        RoastRow { ore: "As4S4", prod: "As2O3", prod_ph: "s", gas: "SO2", name_en: "Realgar (As4S4) roasting", name_ro: "Prăjirea realgarului (As4S4)", temp: "400-550 C, fume hood", obs_en: "Ruby-red realgar burns in air to white toxic As2O3 and SO2.", obs_ro: "Realgarul roșu-rubiniu arde în aer formând As2O3 alb toxic și SO2." },
        RoastRow { ore: "SnS", prod: "SnO2", prod_ph: "s", gas: "SO2", name_en: "Tin(II) sulfide roasting", name_ro: "Prăjirea sulfurii de staniu(II) (SnS)", temp: "600-800 C", obs_en: "Dark-gray SnS oxidizes completely into white SnO2 and SO2.", obs_ro: "SnS cenușiu închis se oxidează complet în SnO2 alb și SO2." },
        RoastRow { ore: "SnS2", prod: "SnO2", prod_ph: "s", gas: "SO2", name_en: "Tin(IV) sulfide roasting", name_ro: "Prăjirea disulfurii de staniu (SnS2)", temp: "600-750 C", obs_en: "Golden SnS2 roasts cleanly into white cassiterite SnO2 and SO2.", obs_ro: "SnS2 auriu se prăjește curat în casiterit alb SnO2 și SO2." },
        RoastRow { ore: "GeS2", prod: "GeO2", prod_ph: "s", gas: "SO2", name_en: "Germanium(IV) sulfide roasting", name_ro: "Prăjirea disulfurii de germaniu (GeS2)", temp: "550-700 C", obs_en: "White GeS2 oxidizes smoothly into white GeO2 and SO2.", obs_ro: "GeS2 alb se oxidează lin în GeO2 alb și SO2." },
        RoastRow { ore: "Ga2S3", prod: "Ga2O3", prod_ph: "s", gas: "SO2", name_en: "Gallium(III) sulfide roasting", name_ro: "Prăjirea sulfurii de galiu(III) (Ga2S3)", temp: "650-850 C", obs_en: "Yellow Ga2S3 roasts into white ceramic Ga2O3 releasing SO2.", obs_ro: "Ga2S3 galben se prăjește în Ga2O3 ceramic alb degajând SO2." },
        RoastRow { ore: "In2S3", prod: "In2O3", prod_ph: "s", gas: "SO2", name_en: "Indium(III) sulfide roasting", name_ro: "Prăjirea sulfurii de indiu(III) (In2S3)", temp: "600-750 C", obs_en: "Orange-red In2S3 oxidizes to pale-yellow In2O3 and SO2.", obs_ro: "In2S3 roșu-portocaliu se oxidează în In2O3 galben pal și SO2." },
        RoastRow { ore: "Tl2S", prod: "Tl2O", prod_ph: "s", gas: "SO2", name_en: "Thallium(I) sulfide roasting", name_ro: "Prăjirea sulfurii de taliu(I) (Tl2S)", temp: "450-600 C", obs_en: "Blue-black Tl2S oxidizes into black Tl2O evolving SO2.", obs_ro: "Tl2S albastru-negru se oxidează în Tl2O negru degajând SO2." },
        RoastRow { ore: "Cr2S3", prod: "Cr2O3", prod_ph: "s", gas: "SO2", name_en: "Chromium(III) sulfide roasting", name_ro: "Prăjirea sulfurii de crom(III) (Cr2S3)", temp: "600-800 C", obs_en: "Brown-black Cr2S3 converts into green Cr2O3 and SO2.", obs_ro: "Cr2S3 brun-negru se transformă în Cr2O3 verde și SO2." },
        RoastRow { ore: "V2S3", prod: "V2O5", prod_ph: "s", gas: "SO2", name_en: "Vanadium(III) sulfide roasting", name_ro: "Prăjirea sulfurii de vanadiu(III) (V2S3)", temp: "550-750 C", obs_en: "Black V2S3 oxidizes exothermically into orange V2O5 and SO2.", obs_ro: "V2S3 negru se oxidează exoterm în V2O5 portocaliu și SO2." },
        RoastRow { ore: "TiS2", prod: "TiO2", prod_ph: "s", gas: "SO2", name_en: "Titanium(IV) sulfide roasting", name_ro: "Prăjirea disulfurii de titan (TiS2)", temp: "500-700 C", obs_en: "Golden-bronze TiS2 burns cleanly to white TiO2 and SO2.", obs_ro: "TiS2 auriu-bronz arde curat în TiO2 alb și SO2." },
        RoastRow { ore: "ZrS2", prod: "ZrO2", prod_ph: "s", gas: "SO2", name_en: "Zirconium(IV) sulfide roasting", name_ro: "Prăjirea disulfurii de zirconiu (ZrS2)", temp: "600-800 C", obs_en: "Violet-brown ZrS2 oxidizes into white zirconia (ZrO2) and SO2.", obs_ro: "ZrS2 brun-violet se oxidează în zirconie albă (ZrO2) și SO2." },
        RoastRow { ore: "La2S3", prod: "La2O3", prod_ph: "s", gas: "SO2", name_en: "Lanthanum(III) sulfide roasting", name_ro: "Prăjirea sulfurii de lantan(III) (La2S3)", temp: "650-850 C", obs_en: "Yellow La2S3 converts into white La2O3 evolving SO2.", obs_ro: "La2S3 galben se transformă în La2O3 alb degajând SO2." },
        RoastRow { ore: "Ce2S3", prod: "CeO2", prod_ph: "s", gas: "SO2", name_en: "Cerium(III) sulfide oxidative roasting", name_ro: "Prăjirea oxidativă a sulfurii de ceriu(III) (Ce2S3)", temp: "600-800 C", obs_en: "Red Ce2S3 oxidizes completely into pale-yellow CeO2 and SO2.", obs_ro: "Ce2S3 roșu se oxidează complet în CeO2 galben pal și SO2." },
        // Selenide & telluride roasting
        RoastRow { ore: "ZnSe", prod: "ZnO", prod_ph: "s", gas: "SeO2", name_en: "Zinc selenide roasting", name_ro: "Prăjirea seleniurii de zinc (ZnSe)", temp: "600-750 C, fume hood", obs_en: "Yellow ZnSe roasts to white ZnO with subliming white SeO2 needles.", obs_ro: "ZnSe galben se prăjește în ZnO alb cu sublimare de ace albe de SeO2." },
        RoastRow { ore: "CdSe", prod: "CdO", prod_ph: "s", gas: "SeO2", name_en: "Cadmium selenide roasting", name_ro: "Prăjirea seleniurii de cadmiu (CdSe)", temp: "600-750 C, fume hood", obs_en: "Dark-red CdSe oxidizes into brown CdO and volatile SeO2.", obs_ro: "CdSe roșu închis se oxidează în CdO brun și SeO2 volatil." },
        RoastRow { ore: "PbSe", prod: "PbO", prod_ph: "s", gas: "SeO2", name_en: "Clausthalite (PbSe) roasting", name_ro: "Prăjirea seleniurii de plumb(II) (PbSe)", temp: "600-750 C, fume hood", obs_en: "Gray PbSe roasts yielding yellow PbO and volatile SeO2.", obs_ro: "PbSe cenușiu se prăjește producând PbO galben și SeO2 volatil." },
        RoastRow { ore: "CuSe", prod: "CuO", prod_ph: "s", gas: "SeO2", name_en: "Klockmannite (CuSe) roasting", name_ro: "Prăjirea seleniurii de cupru(II) (CuSe)", temp: "550-700 C, fume hood", obs_en: "Blue-black CuSe oxidizes into black CuO and white SeO2 vapor.", obs_ro: "CuSe albastru-negru se oxidează în CuO negru și vapori albi de SeO2." },
        RoastRow { ore: "Ag2Se", prod: "Ag", prod_ph: "s", gas: "SeO2", name_en: "Naumannite (Ag2Se) roasting (anode-slime recovery)", name_ro: "Prăjirea seleniurii de argint (Ag2Se — recuperare din nămol anodic)", temp: "600-750 C, fume hood", obs_en: "Oxidizes cleanly to metallic silver while volatile SeO2 sublimes for recovery.", obs_ro: "Se oxidează curat la argint metalic în timp ce SeO2 volatil sublimează." },
        RoastRow { ore: "HgSe", prod: "Hg", prod_ph: "l", gas: "SeO2", name_en: "Tiemannite (HgSe) roasting", name_ro: "Prăjirea seleniurii de mercur(II) (HgSe)", temp: "550-650 C, fume hood", obs_en: "Gray HgSe volatilizes cleanly into metallic Hg and SeO2.", obs_ro: "HgSe cenușiu se volatilizează curat în Hg metalic și SeO2." },
        RoastRow { ore: "ZnTe", prod: "ZnO", prod_ph: "s", gas: "TeO2", name_en: "Zinc telluride roasting", name_ro: "Prăjirea telururii de zinc (ZnTe)", temp: "650-800 C", obs_en: "Red ZnTe oxidizes into white ZnO and white crystalline TeO2.", obs_ro: "ZnTe roșu se oxidează în ZnO alb și TeO2 alb cristalin." },
        RoastRow { ore: "CdTe", prod: "CdO", prod_ph: "s", gas: "TeO2", name_en: "Cadmium telluride roasting", name_ro: "Prăjirea telururii de cadmiu (CdTe)", temp: "650-800 C, fume hood", obs_en: "Black CdTe converts into brown CdO and white TeO2.", obs_ro: "CdTe negru se transformă în CdO brun și TeO2 alb." },
        RoastRow { ore: "PbTe", prod: "PbO", prod_ph: "s", gas: "TeO2", name_en: "Altaite (PbTe) roasting", name_ro: "Prăjirea telururii de plumb(II) (PbTe)", temp: "650-800 C", obs_en: "Silvery PbTe oxidizes cleanly yielding yellow PbO and TeO2.", obs_ro: "PbTe argintiu se oxidează curat producând PbO galben și TeO2." },
        RoastRow { ore: "Bi2Te3", prod: "Bi2O3", prod_ph: "s", gas: "TeO2", name_en: "Bismuth(III) telluride roasting", name_ro: "Prăjirea telururii de bismut(III) (Bi2Te3)", temp: "600-750 C", obs_en: "Gray Bi2Te3 oxidizes into yellow Bi2O3 and white TeO2.", obs_ro: "Bi2Te3 cenușiu se oxidează în Bi2O3 galben și TeO2 alb." },
    ];

    for r in ROASTS {
        let gas_ph = if r.gas == "SO2" { "g" } else { "s" };
        em.push(
            &format!("thm_rst_{}_{}", slugify(r.ore), slugify(r.prod)),
            r.name_en.to_owned(),
            r.name_ro.to_owned(),
            Thermal,
            vec![s(r.ore, "s"), s("O2", "g")],
            vec![s(r.prod, r.prod_ph), s(r.gas, gas_ph)],
            false,
            r.temp.to_owned(),
            r.temp
                .replace("fluidized bed", "pat fluidizat")
                .replace("sinter machine", "mașină de aglomerare")
                .replace("controlled air", "aer controlat")
                .replace("excess air", "exces de aer")
                .replace("air blow", "insuflarea aerului")
                .replace("limited O2", "O2 limitat")
                .replace("fume hood", "nișă")
                .replace("condenser kiln", "cuptor cu condensator")
                .replace("hearth roaster", "cuptor de prăjire")
                .replace("air", "aer"),
            r.obs_en.to_owned(),
            r.obs_ro.to_owned(),
        );
    }

    // Complex sulfide ore roasting & roast-reaction smelting
    em.push(
        "thm_rst_chalcopyrite",
        "Chalcopyrite (CuFeS2) dead roasting".to_owned(),
        "Prăjirea completă a calcopiritei (CuFeS2)".to_owned(),
        Thermal,
        vec![s("CuFeS2", "s"), s("O2", "g")],
        vec![s("CuO", "s"), s("Fe2O3", "s"), s("SO2", "g")],
        false,
        "700-850 C, excess air, fluidized bed".to_owned(),
        "700-850 C, exces de aer, pat fluidizat".to_owned(),
        "Brass-yellow chalcopyrite roasts exothermically to mixed CuO/Fe2O3 calcine and SO2.".to_owned(),
        "Calcopirita galben-arămie se prăjește exoterm în calcină CuO/Fe2O3 și SO2.".to_owned(),
    );
    em.push(
        "thm_rst_arsenopyrite",
        "Arsenopyrite (FeAsS) oxidative roasting".to_owned(),
        "Prăjirea oxidativă a arsenopiritei (FeAsS)".to_owned(),
        Thermal,
        vec![s("FeAsS", "s"), s("O2", "g")],
        vec![s("Fe2O3", "s"), s("As2O3", "s"), s("SO2", "g")],
        false,
        "600-750 C, air, gas-scrubber kiln".to_owned(),
        "600-750 C, aer, cuptor cu captare gaze".to_owned(),
        "Silvery FeAsS roasts into porous hematite cinder while subliming As2O3 and SO2.".to_owned(),
        "FeAsS argintie se prăjește în cenușă poroasă de hematită cu sublimare de As2O3 și SO2.".to_owned(),
    );
    em.push(
        "thm_rst_cu2s_cu2o",
        "Copper auto-reduction / roast-reaction smelting (Cu2S + Cu2O)".to_owned(),
        "Autoreducerea cuprului la topire (Cu2S + Cu2O)".to_owned(),
        Thermal,
        vec![s("Cu2S", "l"), s("Cu2O", "s")],
        vec![s("Cu", "l"), s("SO2", "g")],
        false,
        "1150-1250 C, reverberatory converter".to_owned(),
        "1150-1250 C, convertizor metalurgic".to_owned(),
        "Sulfide and oxide self-reduce forming molten blister copper and bubbling SO2.".to_owned(),
        "Sulfura și oxidul se autoreduc formând cupru brut topit cu degajare de SO2.".to_owned(),
    );
    em.push(
        "thm_rst_pbs_pbo",
        "Lead roast-reaction smelting (PbS + PbO)".to_owned(),
        "Topirea prin autoreducere a plumbului (PbS + PbO)".to_owned(),
        Thermal,
        vec![s("PbS", "s"), s("PbO", "s")],
        vec![s("Pb", "l"), s("SO2", "g")],
        false,
        "900-1100 C, reverberatory furnace".to_owned(),
        "900-1100 C, cuptor cu reverberație".to_owned(),
        "Galena reduces roasted PbO directly into molten lead metal and SO2.".to_owned(),
        "Galena reduce direct PbO prăjit în plumb metalic topit și SO2.".to_owned(),
    );
    em.push(
        "thm_rst_pbs_pbso4",
        "Lead roast-reaction smelting (PbS + PbSO4)".to_owned(),
        "Autoreducerea galenei cu sulfat de plumb (PbS + PbSO4)".to_owned(),
        Thermal,
        vec![s("PbS", "s"), s("PbSO4", "s")],
        vec![s("Pb", "l"), s("SO2", "g")],
        false,
        "950-1100 C, smelting hearth".to_owned(),
        "950-1100 C, vatră de topire".to_owned(),
        "Unroasted galena reacts with lead sulfate yielding molten metallic lead and SO2.".to_owned(),
        "Galena neprăjită reacționează cu sulfatul de plumb dând plumb metalic topit și SO2.".to_owned(),
    );

    // Sulfating roasting (MS + 2 O2 -> MSO4)
    for &(sulf, sulfat, en, ro_gen, temp) in &[
        ("ZnS", "ZnSO4", "Zinc sulfide sulfating roast", "sulfurii de zinc", "600-680 C"),
        ("CuS", "CuSO4", "Copper(II) sulfide sulfating roast", "sulfurii de cupru(II)", "500-600 C"),
        ("PbS", "PbSO4", "Lead(II) sulfide sulfating roast", "sulfurii de plumb(II)", "550-650 C"),
        ("FeS", "FeSO4", "Iron(II) sulfide sulfating roast", "sulfurii de fier(II)", "450-550 C"),
        ("CoS", "CoSO4", "Cobalt(II) sulfide sulfating roast", "sulfurii de cobalt(II)", "600-700 C"),
        ("NiS", "NiSO4", "Nickel(II) sulfide sulfating roast", "sulfurii de nichel(II)", "600-700 C"),
        ("CdS", "CdSO4", "Cadmium sulfide sulfating roast", "sulfurii de cadmiu", "550-650 C"),
        ("MnS", "MnSO4", "Manganese(II) sulfide sulfating roast", "sulfurii de mangan(II)", "600-720 C"),
        ("CaS", "CaSO4", "Calcium sulfide oxidation to anhydrite", "sulfurii de calciu", "600-800 C"),
        ("SrS", "SrSO4", "Strontium sulfide oxidation to celestine", "sulfurii de stronțiu", "600-800 C"),
        ("BaS", "BaSO4", "Barium sulfide oxidation to barite", "sulfurii de bariu", "600-800 C"),
        ("Na2S", "Na2SO4", "Sodium sulfide oxidation to sodium sulfate", "sulfurii de sodiu", "400-600 C"),
        ("K2S", "K2SO4", "Potassium sulfide oxidation to potassium sulfate", "sulfurii de potasiu", "400-600 C"),
    ] {
        em.push(
            &format!("thm_sulfrst_{}", slugify(sulf)),
            en.to_owned(),
            format!("Prăjirea sulfatantă a {ro_gen}"),
            Thermal,
            vec![s(sulf, "s"), s("O2", "g")],
            vec![s(sulfat, "s")],
            false,
            format!("{temp}, controlled air/SO2 atmosphere"),
            format!("{temp}, atmosferă controlată de aer/SO2"),
            format!("Controlled low-temperature roasting oxidizes {sulf} directly into leachable {sulfat}."),
            format!("Prăjirea controlată la temperatură moderată oxidează {sulf} direct în {sulfat}."),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synth_decomp_batch_is_valid_and_rich() {
        let items = generate();
        crate::rxn_gen::assert_valid_batch("synth_decomp", &items, 950);

        let syn_count = items.iter().filter(|r| r.category == Synthesis).count();
        let dec_count = items.iter().filter(|r| r.category == Decomposition).count();
        let thm_count = items.iter().filter(|r| r.category == Thermal).count();

        let direct_el = items.iter().filter(|r| r.id.starts_with("gen_syn_el_")).count();
        let ox_hyd = items.iter().filter(|r| r.id.starts_with("gen_syn_hyd_ox_")).count();
        let ox_tern = items
            .iter()
            .filter(|r| r.id.starts_with("gen_syn_ox_") || r.id.starts_with("gen_syn_cer_"))
            .count();
        let classic = items.iter().filter(|r| r.id.starts_with("gen_syn_cls_")).count();
        let hydrates = items
            .iter()
            .filter(|r| r.id.starts_with("gen_syn_thm_deh_") || r.id.starts_with("gen_syn_thm_hydrol_"))
            .count();
        let roasting = items
            .iter()
            .filter(|r| r.id.starts_with("gen_syn_thm_rst_") || r.id.starts_with("gen_syn_thm_sulfrst_"))
            .count();
        let other_decomp_thm = items.len() - direct_el - ox_hyd - ox_tern - classic - hydrates - roasting;

        println!(
            "synth_decomp total={} (Synthesis={}, Decomposition={}, Thermal={}) | direct_el={}, ox_hyd={}, ternary_ox={}, classic_syn={}, decomp_calc={}, hydrates={}, roasting={}",
            items.len(),
            syn_count,
            dec_count,
            thm_count,
            direct_el,
            ox_hyd,
            ox_tern,
            classic,
            other_decomp_thm,
            hydrates,
            roasting
        );

        assert!(syn_count >= 500, "expected >=500 Synthesis, got {syn_count}");
        assert!(dec_count >= 80, "expected >=80 Decomposition, got {dec_count}");
        assert!(thm_count >= 250, "expected >=250 Thermal, got {thm_count}");
        assert_eq!(syn_count + dec_count + thm_count, items.len());
        assert!(
            items.iter().all(|r| r.id.starts_with("gen_syn_")),
            "all IDs must start with gen_syn_"
        );

        // Guard against cedilla diacritics and untranslated English condition fragments.
        const BAD_CEDILLAS: &[char] = &['ş', 'ţ', 'Ş', 'Ţ'];
        const EN_LEAKS: &[&str] = &[
            "fume hood",
            "vacuum",
            "kiln",
            "furnace",
            "gentle heating",
            "oxygen-free",
            "inert atmosphere",
            "hot filament",
            "caution:",
            "room temp",
            "catalyst",
        ];
        for r in &items {
            for txt in [&r.ro_name, &r.ro_conditions, &r.ro_observations] {
                assert!(
                    !txt.chars().any(|c| BAD_CEDILLAS.contains(&c)),
                    "cedilla diacritic in '{}': {txt}",
                    r.id
                );
            }
            let lc_cond = r.ro_conditions.to_ascii_lowercase();
            for leak in EN_LEAKS {
                assert!(
                    !lc_cond.contains(leak),
                    "untranslated English '{leak}' in ro_conditions for '{}': {}",
                    r.id,
                    r.ro_conditions
                );
            }
        }
        assert!(
            items
                .iter()
                .any(|r| r.ro_name.contains('ă') || r.ro_name.contains('ș') || r.ro_name.contains('ț')),
            "Romanian diacritics must be present"
        );
    }
}
