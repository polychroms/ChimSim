use crate::types::{AcidBase, Phase, Solubility, Substance, SubstanceCategory};

use AcidBase as AB;
use Phase as P;
use Solubility as Sol;
use SubstanceCategory as Cat;

#[allow(clippy::too_many_arguments)]
fn entry(
    out: &mut Vec<Substance>,
    id: &'static str,
    name: &'static str,
    aliases: &'static str,
    formula: &'static str,
    category: Cat,
    phase: P,
    density: Option<f64>,
    dhf: Option<f64>,
    s: Option<f64>,
    acid_base: AB,
    solubility: Sol,
    mp: Option<f64>,
    bp: Option<f64>,
    hazards: &'static str,
    notes: &'static str,
) {
    out.push(Substance::def(
        id, name, aliases, formula, category, phase, None, density, dhf, s, acid_base, solubility,
        mp, bp, hazards, notes,
    ));
}

pub fn build() -> Vec<Substance> {
    let mut v = Vec::with_capacity(430);

    let mut salt = |id, name, aliases, formula, d, dhf, s, ab, sol, mp, bp, haz, notes| {
        entry(
            &mut v, id, name, aliases, formula, Cat::Salt, P::Solid, d, dhf, s, ab, sol, mp, bp,
            haz, notes,
        );
    };

    // --- Alkali metal & ammonium halides ---
    salt("salt_lif", "Lithium fluoride", "griceite", "LiF", Some(2.64), Some(-616.0), Some(35.7), AB::WeakBase(10.83), Sol::SlightlySoluble, Some(845.0), Some(1676.0), "Toxic, Irritant", "White UV-transparent crystal; low water solubility.");
    salt("salt_licl", "Lithium chloride", "", "LiCl", Some(2.07), Some(-408.6), Some(59.3), AB::Neutral, Sol::Soluble, Some(605.0), Some(1382.0), "Harmful, Irritant", "Deliquescent white salt; crimson flame test.");
    salt("salt_libr", "Lithium bromide", "", "LiBr", Some(3.46), Some(-351.2), Some(74.3), AB::Neutral, Sol::Soluble, Some(552.0), Some(1265.0), "Harmful, Irritant", "Strongly hygroscopic desiccant salt.");
    salt("salt_lii", "Lithium iodide", "", "LiI", Some(4.08), Some(-270.4), Some(86.8), AB::Neutral, Sol::Soluble, Some(469.0), Some(1171.0), "Irritant", "Yellows on air exposure due to iodine oxidation.");
    salt("salt_naf", "Sodium fluoride", "villiaumite", "NaF", Some(2.56), Some(-576.6), Some(51.1), AB::WeakBase(10.83), Sol::Soluble, Some(993.0), Some(1704.0), "Toxic, Irritant", "Source of fluoride ion; yields HF with strong acids.");
    salt("salt_nacl", "Sodium chloride", "table salt, halite, rock salt", "NaCl", Some(2.16), Some(-411.2), Some(72.1), AB::Neutral, Sol::Soluble, Some(801.0), Some(1465.0), "", "Cubic white crystal; bright yellow sodium flame.");
    salt("salt_nabr", "Sodium bromide", "sedoneural", "NaBr", Some(3.21), Some(-361.1), Some(86.8), AB::Neutral, Sol::Soluble, Some(747.0), Some(1390.0), "", "White crystalline bromide source.");
    salt("salt_nai", "Sodium iodide", "", "NaI", Some(3.67), Some(-287.8), Some(98.5), AB::Neutral, Sol::Soluble, Some(661.0), Some(1304.0), "Irritant, Environmental", "Deliquescent salt; used in Finkelstein reactions.");
    salt("salt_kf", "Potassium fluoride", "carobbiite", "KF", Some(2.48), Some(-567.3), Some(66.6), AB::WeakBase(10.83), Sol::Soluble, Some(858.0), Some(1502.0), "Toxic, Corrosive", "Hygroscopic fluorinating reagent; etches glass in acid.");
    salt("salt_kcl", "Potassium chloride", "sylvite, muriate of potash", "KCl", Some(1.98), Some(-436.5), Some(82.6), AB::Neutral, Sol::Soluble, Some(770.0), Some(1420.0), "", "White cubic crystal; lilac flame test.");
    salt("salt_kbr", "Potassium bromide", "", "KBr", Some(2.74), Some(-393.8), Some(95.9), AB::Neutral, Sol::Soluble, Some(734.0), Some(1435.0), "Irritant", "IR-transparent optical salt; bromide source.");
    salt("salt_ki", "Potassium iodide", "", "KI", Some(3.12), Some(-327.9), Some(106.3), AB::Neutral, Sol::Soluble, Some(681.0), Some(1330.0), "", "Dissolves I2 as triiodide; classic yellow PbI2 test.");
    salt("salt_rbf", "Rubidium fluoride", "", "RbF", Some(3.56), Some(-557.7), None, AB::WeakBase(10.83), Sol::Soluble, Some(795.0), Some(1410.0), "Toxic, Irritant", "Hygroscopic cubic alkali fluoride.");
    salt("salt_rbcl", "Rubidium chloride", "", "RbCl", Some(2.80), Some(-435.4), Some(95.9), AB::Neutral, Sol::Soluble, Some(718.0), Some(1390.0), "", "White crystalline salt; red-violet flame.");
    salt("salt_rbbr", "Rubidium bromide", "", "RbBr", Some(3.35), Some(-394.6), Some(110.0), AB::Neutral, Sol::Soluble, Some(693.0), Some(1340.0), "", "White rock-salt structure alkali bromide.");
    salt("salt_rbi", "Rubidium iodide", "", "RbI", Some(3.55), Some(-333.8), Some(118.4), AB::Neutral, Sol::Soluble, Some(647.0), Some(1300.0), "", "White hygroscopic alkali iodide.");
    salt("salt_csf", "Cesium fluoride", "caesium fluoride", "CsF", Some(4.64), Some(-553.5), Some(92.8), AB::WeakBase(10.83), Sol::Soluble, Some(682.0), Some(1251.0), "Toxic, Corrosive", "Very hygroscopic mild fluoride base for desilylation.");
    salt("salt_cscl", "Cesium chloride", "caesium chloride", "CsCl", Some(3.99), Some(-443.0), Some(101.2), AB::Neutral, Sol::Soluble, Some(645.0), Some(1297.0), "Harmful", "Dense salt for isopycnic centrifugation; blue-violet flame.");
    salt("salt_csbr", "Cesium bromide", "caesium bromide", "CsBr", Some(4.43), Some(-405.8), Some(113.1), AB::Neutral, Sol::Soluble, Some(636.0), Some(1300.0), "Harmful", "Used in far-infrared beamsplitters.");
    salt("salt_csi", "Cesium iodide", "caesium iodide", "CsI", Some(4.51), Some(-346.6), Some(123.1), AB::Neutral, Sol::Soluble, Some(626.0), Some(1280.0), "Harmful", "Dense scintillator crystal salt.");
    salt("salt_nh4f", "Ammonium fluoride", "", "NH4F", Some(1.01), Some(-464.0), Some(72.0), AB::WeakAcid(9.25), Sol::Soluble, Some(100.0), None, "Toxic, Corrosive", "Sublimes/decomposes on heating; etches silica glass.");
    salt("salt_nh4cl", "Ammonium chloride", "sal ammoniac", "NH4Cl", Some(1.53), Some(-314.4), Some(94.6), AB::WeakAcid(9.25), Sol::Soluble, None, Some(520.0), "Harmful, Irritant", "Sublimes reversibly near 338 degC into NH3 + HCl.");
    salt("salt_nh4br", "Ammonium bromide", "", "NH4Br", Some(2.43), Some(-270.8), Some(113.0), AB::WeakAcid(9.25), Sol::Soluble, None, None, "Irritant", "Sublimes near 452 degC; mildly acidic in water.");
    salt("salt_nh4i", "Ammonium iodide", "", "NH4I", Some(2.51), Some(-201.4), Some(117.0), AB::WeakAcid(9.25), Sol::Soluble, None, None, "Irritant", "Hygroscopic; turns yellow-brown in air.");

    // --- Alkaline-earth halides ---
    salt("salt_bef2", "Beryllium fluoride", "", "BeF2", Some(1.99), Some(-1026.8), Some(53.4), AB::Neutral, Sol::Soluble, Some(554.0), Some(1169.0), "Fatal, Carcinogen", "Glass-forming covalent fluoride; extremely toxic.");
    salt("salt_becl2", "Beryllium chloride", "", "BeCl2", Some(1.90), Some(-490.4), Some(82.7), AB::Neutral, Sol::ReactsWithWater, Some(399.0), Some(482.0), "Fatal, Carcinogen, Corrosive", "Polymeric chain solid; hydrolyzes in water.");
    salt("salt_bebr2", "Beryllium bromide", "", "BeBr2", Some(3.47), None, None, AB::Neutral, Sol::ReactsWithWater, Some(508.0), Some(521.0), "Fatal, Carcinogen, Corrosive", "Hygroscopic polymeric solid.");
    salt("salt_bei2", "Beryllium iodide", "", "BeI2", Some(4.32), None, None, AB::Neutral, Sol::ReactsWithWater, Some(480.0), Some(487.0), "Fatal, Carcinogen, Corrosive", "Reacts vigorously with water releasing HI.");
    salt("salt_mgf2", "Magnesium fluoride", "sellaite", "MgF2", Some(3.15), Some(-1124.2), Some(57.2), AB::Neutral, Sol::Insoluble, Some(1263.0), Some(2260.0), "Irritant", "Low-index anti-reflective optical coating salt.");
    salt("salt_mgcl2", "Magnesium chloride", "chloromagnesite", "MgCl2", Some(2.32), Some(-641.3), Some(89.6), AB::Neutral, Sol::Soluble, Some(714.0), Some(1412.0), "", "Hygroscopic white salt; source of Mg metal.");
    salt("salt_mgbr2", "Magnesium bromide", "", "MgBr2", Some(3.72), Some(-524.3), Some(117.2), AB::Neutral, Sol::Soluble, Some(711.0), Some(1250.0), "Irritant", "Deliquescent mild Lewis acid catalyst.");
    salt("salt_mgi2", "Magnesium iodide", "", "MgI2", Some(4.43), Some(-364.0), Some(129.7), AB::Neutral, Sol::Soluble, Some(637.0), None, "Irritant", "Hygroscopic solid; darkens in moist air.");
    salt("salt_caf2", "Calcium fluoride", "fluorspar, fluorite", "CaF2", Some(3.18), Some(-1228.0), Some(68.5), AB::Neutral, Sol::Insoluble, Some(1418.0), Some(2533.0), "", "Principal ore of fluorine; yields HF with H2SO4.");
    salt("salt_cacl2", "Calcium chloride", "road salt, ice melt", "CaCl2", Some(2.15), Some(-795.4), Some(108.4), AB::Neutral, Sol::Soluble, Some(775.0), Some(1935.0), "Irritant", "Deliquescent desiccant; dissolves strongly exothermically.");
    salt("salt_cabr2", "Calcium bromide", "", "CaBr2", Some(3.35), Some(-682.8), Some(130.0), AB::Neutral, Sol::Soluble, Some(730.0), Some(1935.0), "Irritant", "Dense hygroscopic drilling brine salt.");
    salt("salt_cai2", "Calcium iodide", "", "CaI2", Some(3.96), Some(-533.5), Some(142.0), AB::Neutral, Sol::Soluble, Some(779.0), Some(1100.0), "Irritant", "Deliquescent solid; absorbs CO2 and O2 slowly.");
    salt("salt_srf2", "Strontium fluoride", "strontiofluorite", "SrF2", Some(4.24), Some(-1216.3), Some(82.1), AB::Neutral, Sol::Insoluble, Some(1477.0), Some(2460.0), "Irritant", "Insoluble fluorite-type optical crystal.");
    salt("salt_srcl2", "Strontium chloride", "", "SrCl2", Some(3.05), Some(-828.9), Some(114.9), AB::Neutral, Sol::Soluble, Some(874.0), Some(1250.0), "Irritant", "Produces deep red pyrotechnic flame.");
    salt("salt_srbr2", "Strontium bromide", "", "SrBr2", Some(4.22), None, None, AB::Neutral, Sol::Soluble, Some(643.0), Some(2146.0), "Irritant", "Hygroscopic crystalline salt; red flame.");
    salt("salt_sri2", "Strontium iodide", "", "SrI2", Some(4.55), None, None, AB::Neutral, Sol::Soluble, Some(515.0), Some(1773.0), "Irritant", "Deliquescent salt; yellows on air exposure.");
    salt("salt_baf2", "Barium fluoride", "frankdicksonite", "BaF2", Some(4.89), Some(-1207.1), Some(96.4), AB::Neutral, Sol::SlightlySoluble, Some(1368.0), Some(2260.0), "Toxic", "IR/scintillator window crystal; soluble Ba toxicity.");
    salt("salt_bacl2", "Barium chloride", "", "BaCl2", Some(3.89), Some(-855.0), Some(123.7), AB::Neutral, Sol::Soluble, Some(962.0), Some(1560.0), "Toxic", "Classic sulfate test reagent; pale green flame.");
    salt("salt_babr2", "Barium bromide", "", "BaBr2", Some(4.78), None, None, AB::Neutral, Sol::Soluble, Some(857.0), Some(1835.0), "Toxic", "Soluble toxic barium salt.");
    salt("salt_bai2", "Barium iodide", "", "BaI2", Some(5.15), None, None, AB::Neutral, Sol::Soluble, Some(711.0), Some(2027.0), "Toxic", "Hygroscopic white orthorhombic salt.");

    // --- Main-group & transition-metal halides ---
    salt("salt_alf3", "Aluminum fluoride", "aluminium fluoride", "AlF3", Some(3.10), Some(-1510.4), Some(66.5), AB::Neutral, Sol::SlightlySoluble, None, None, "Irritant", "Sublimes near 1276 degC; lowers Hall-Heroult bath mp.");
    salt("salt_alcl3", "Aluminum chloride", "aluminium chloride", "AlCl3", Some(2.48), Some(-704.2), Some(109.3), AB::WeakAcid(5.00), Sol::ReactsWithWater, Some(192.0), None, "Corrosive", "Strong Lewis acid; fumes HCl in moist air.");
    salt("salt_albr3", "Aluminum bromide", "aluminium bromide", "AlBr3", Some(3.20), Some(-527.2), Some(180.2), AB::WeakAcid(5.00), Sol::ReactsWithWater, Some(97.5), Some(255.0), "Corrosive", "Dimeric Al2Br6 solid; strong Lewis acid.");
    salt("salt_ali3", "Aluminum iodide", "aluminium iodide", "AlI3", Some(3.98), Some(-313.8), Some(159.0), AB::WeakAcid(5.00), Sol::ReactsWithWater, Some(188.0), Some(382.0), "Corrosive", "Cleaves aryl ethers; hydrolyzes violently.");
    salt("salt_fef2", "Iron(II) fluoride", "ferrous fluoride", "FeF2", Some(4.09), None, None, AB::WeakAcid(9.50), Sol::SlightlySoluble, Some(970.0), Some(1837.0), "Toxic, Irritant", "White-pale green rutile-type solid.");
    salt("salt_fecl2", "Iron(II) chloride", "ferrous chloride, lawrencite", "FeCl2", Some(3.16), Some(-341.8), Some(118.0), AB::WeakAcid(9.50), Sol::Soluble, Some(677.0), Some(1023.0), "Harmful, Corrosive", "Pale green-off-white solid; reducing agent.");
    salt("salt_febr2", "Iron(II) bromide", "ferrous bromide", "FeBr2", Some(4.63), None, None, AB::WeakAcid(9.50), Sol::Soluble, Some(684.0), Some(934.0), "Corrosive, Irritant", "Yellow-brownish hygroscopic paramagnetic solid.");
    salt("salt_fei2", "Iron(II) iodide", "ferrous iodide", "FeI2", Some(5.32), None, None, AB::WeakAcid(9.50), Sol::Soluble, Some(587.0), Some(1093.0), "Irritant", "Dark red-violet layered solid.");
    salt("salt_fef3", "Iron(III) fluoride", "ferric fluoride", "FeF3", Some(3.87), None, None, AB::WeakAcid(2.20), Sol::SlightlySoluble, Some(1027.0), None, "Corrosive, Toxic", "Pale green-white solid; weakly soluble in water.");
    salt("salt_fecl3", "Iron(III) chloride", "ferric chloride, molysite", "FeCl3", Some(2.90), Some(-399.5), Some(142.3), AB::WeakAcid(2.20), Sol::Soluble, Some(306.0), Some(316.0), "Corrosive, Harmful", "Dark iridescent solid; PCB etchant and Lewis acid.");
    salt("salt_febr3", "Iron(III) bromide", "ferric bromide", "FeBr3", Some(4.50), None, None, AB::WeakAcid(2.20), Sol::Soluble, None, None, "Corrosive, Irritant", "Red-brown solid; aromatic bromination catalyst.");
    salt("salt_cucl", "Copper(I) chloride", "cuprous chloride, nantokite", "CuCl", Some(4.14), Some(-137.2), Some(86.2), AB::Neutral, Sol::SlightlySoluble, Some(423.0), Some(1490.0), "Harmful, Environmental", "White solid turning green in moist air; Sandmeyer catalyst.");
    salt("salt_cubr", "Copper(I) bromide", "cuprous bromide", "CuBr", Some(4.71), Some(-104.6), Some(96.1), AB::Neutral, Sol::Insoluble, Some(492.0), Some(1345.0), "Irritant, Environmental", "White diamagnetic solid used in organic couplings.");
    salt("salt_cui", "Copper(I) iodide", "cuprous iodide, marshite", "CuI", Some(5.67), Some(-67.8), Some(96.7), AB::Neutral, Sol::Insoluble, Some(606.0), Some(1290.0), "Harmful, Environmental", "White insoluble powder formed from Cu2+ and I-.");
    salt("salt_cuf2", "Copper(II) fluoride", "cupric fluoride", "CuF2", Some(4.23), None, None, AB::WeakAcid(7.70), Sol::SlightlySoluble, Some(836.0), Some(1676.0), "Toxic, Corrosive", "White anhydrous hygroscopic solid; blue dihydrate.");
    salt("salt_cucl2", "Copper(II) chloride", "cupric chloride, tolbachite", "CuCl2", Some(3.39), Some(-220.1), Some(108.1), AB::WeakAcid(7.70), Sol::Soluble, Some(498.0), None, "Harmful, Environmental", "Yellow-brown anhydrous solid; green-blue aqueous flame.");
    salt("salt_cubr2", "Copper(II) bromide", "cupric bromide", "CuBr2", Some(4.71), Some(-141.8), None, AB::WeakAcid(7.70), Sol::Soluble, Some(498.0), Some(900.0), "Corrosive, Environmental", "Dark grey-black solid; brominating agent.");
    salt("salt_znf2", "Zinc fluoride", "", "ZnF2", Some(4.95), Some(-764.4), Some(73.7), AB::WeakAcid(9.00), Sol::SlightlySoluble, Some(872.0), Some(1500.0), "Toxic, Irritant", "High-melting white rutile-type fluoride.");
    salt("salt_zncl2", "Zinc chloride", "butter of zinc", "ZnCl2", Some(2.91), Some(-415.1), Some(111.5), AB::WeakAcid(9.00), Sol::Soluble, Some(290.0), Some(732.0), "Corrosive, Environmental", "Deliquescent white salt; Lucas reagent component.");
    salt("salt_znbr2", "Zinc bromide", "", "ZnBr2", Some(4.20), Some(-328.7), Some(138.5), AB::WeakAcid(9.00), Sol::Soluble, Some(394.0), Some(697.0), "Corrosive, Environmental", "Hygroscopic Lewis acid; dense aqueous brine.");
    salt("salt_zni2", "Zinc iodide", "", "ZnI2", Some(4.74), Some(-208.0), Some(161.1), AB::WeakAcid(9.00), Sol::Soluble, Some(446.0), None, "Corrosive, Irritant", "Hygroscopic salt formed directly from Zn and I2.");
    salt("salt_agf", "Silver(I) fluoride", "silver fluoride", "AgF", Some(5.85), Some(-204.6), Some(83.7), AB::Neutral, Sol::Soluble, Some(435.0), Some(1150.0), "Corrosive, Environmental", "Uniquely water-soluble silver halide.");
    salt("salt_agcl", "Silver chloride", "chlorargyrite, horn silver", "AgCl", Some(5.56), Some(-127.0), Some(96.3), AB::Neutral, Sol::Insoluble, Some(455.0), Some(1547.0), "Environmental", "White curdy precipitate; darkens in UV light.");
    salt("salt_agbr", "Silver bromide", "bromyrite", "AgBr", Some(6.47), Some(-100.4), Some(107.1), AB::Neutral, Sol::Insoluble, Some(432.0), Some(1502.0), "Environmental", "Pale cream photosensitive precipitate.");
    salt("salt_agi", "Silver iodide", "iodargyrite", "AgI", Some(5.68), Some(-61.8), Some(115.5), AB::Neutral, Sol::Insoluble, Some(558.0), Some(1506.0), "Environmental", "Yellow insoluble precipitate; cloud-seeding agent.");
    salt("salt_pbf2", "Lead(II) fluoride", "fluorocronite", "PbF2", Some(8.44), Some(-664.0), Some(110.5), AB::Neutral, Sol::Insoluble, Some(830.0), Some(1293.0), "Toxic, Environmental", "Dense white solid used in low-melting glasses.");
    salt("salt_pbcl2", "Lead(II) chloride", "cotunnite", "PbCl2", Some(5.85), Some(-359.4), Some(136.0), AB::Neutral, Sol::SlightlySoluble, Some(501.0), Some(950.0), "Toxic, Environmental", "White precipitate; markedly more soluble in hot water.");
    salt("salt_pbbr2", "Lead(II) bromide", "", "PbBr2", Some(6.66), Some(-278.7), Some(161.5), AB::Neutral, Sol::SlightlySoluble, Some(371.0), Some(892.0), "Toxic, Environmental", "White powder sparingly soluble in cold water.");
    salt("salt_pbi2", "Lead(II) iodide", "", "PbI2", Some(6.16), Some(-175.5), Some(174.8), AB::Neutral, Sol::Insoluble, Some(402.0), Some(872.0), "Toxic, Environmental", "Bright golden-yellow plates; golden rain demo.");
    salt("salt_hg2cl2", "Mercury(I) chloride", "calomel, mercurous chloride", "Hg2Cl2", Some(7.15), Some(-265.4), Some(191.6), AB::Neutral, Sol::Insoluble, None, None, "Toxic, Environmental", "Dense white dimeric salt; reference electrode material.");
    salt("salt_hg2br2", "Mercury(I) bromide", "mercurous bromide, kuzminite", "Hg2Br2", Some(7.31), None, None, AB::Neutral, Sol::Insoluble, None, None, "Toxic, Environmental", "White solid sublimes near 393 degC; acousto-optic.");
    salt("salt_hg2i2", "Mercury(I) iodide", "mercurous iodide, moschelite", "Hg2I2", Some(7.70), None, None, AB::Neutral, Sol::Insoluble, None, None, "Fatal, Environmental", "Yellow photosensitive solid; disproportionates on heating.");
    salt("salt_hgf2", "Mercury(II) fluoride", "mercuric fluoride", "HgF2", Some(8.95), None, None, AB::Neutral, Sol::ReactsWithWater, Some(645.0), None, "Fatal, Corrosive, Environmental", "White fluorinating agent; hydrolyzes to HgO + HF.");
    salt("salt_hgcl2", "Mercury(II) chloride", "mercuric chloride, corrosive sublimate", "HgCl2", Some(5.43), Some(-224.3), Some(146.0), AB::Neutral, Sol::Soluble, Some(277.0), Some(304.0), "Fatal, Corrosive, Environmental", "Linear molecular crystal; highly toxic.");
    salt("salt_hgbr2", "Mercury(II) bromide", "mercuric bromide", "HgBr2", Some(6.05), Some(-170.7), Some(172.0), AB::Neutral, Sol::SlightlySoluble, Some(237.0), Some(322.0), "Fatal, Environmental", "White crystalline solid; mildly soluble in water.");
    salt("salt_hgi2", "Mercury(II) iodide", "mercuric iodide, coccinite", "HgI2", Some(6.36), Some(-105.4), Some(180.0), AB::Neutral, Sol::Insoluble, Some(259.0), Some(354.0), "Fatal, Environmental", "Scarlet-red precipitate; thermochromic yellow >127 degC.");
    salt("salt_snf2", "Tin(II) fluoride", "stannous fluoride", "SnF2", Some(4.57), None, None, AB::Neutral, Sol::Soluble, Some(213.0), Some(850.0), "Harmful, Irritant", "White toothpaste anticaries fluoride salt.");
    salt("salt_sncl2", "Tin(II) chloride", "stannous chloride", "SnCl2", Some(3.95), Some(-325.1), Some(130.0), AB::Neutral, Sol::Soluble, Some(247.0), Some(623.0), "Corrosive, Harmful", "Strong mild reducing agent; hydrolyzes unless acidified.");
    salt("salt_snbr2", "Tin(II) bromide", "stannous bromide", "SnBr2", Some(5.12), None, None, AB::Neutral, Sol::Soluble, Some(215.0), Some(639.0), "Corrosive, Irritant", "Pale yellow solid; reducing agent.");
    salt("salt_sni2", "Tin(II) iodide", "stannous iodide", "SnI2", Some(5.28), None, None, AB::Neutral, Sol::SlightlySoluble, Some(320.0), Some(714.0), "Irritant", "Red-orange crystalline solid.");
    salt("salt_snf4", "Tin(IV) fluoride", "stannic fluoride", "SnF4", Some(4.78), None, None, AB::Neutral, Sol::ReactsWithWater, None, None, "Corrosive, Toxic", "Polymeric white solid; sublimes at 705 degC.");
    salt("salt_snbr4", "Tin(IV) bromide", "stannic bromide", "SnBr4", Some(3.34), None, None, AB::Neutral, Sol::Soluble, Some(31.0), Some(205.0), "Corrosive", "Low-melting colorless molecular solid.");
    salt("salt_sni4", "Tin(IV) iodide", "stannic iodide", "SnI4", Some(4.46), None, None, AB::Neutral, Sol::ReactsWithWater, Some(143.0), Some(348.0), "Corrosive, Irritant", "Bright orange tetrahedral crystal; hydrolyzes in water.");
    salt("salt_nif2", "Nickel(II) fluoride", "", "NiF2", Some(4.72), None, None, AB::Neutral, Sol::SlightlySoluble, Some(1450.0), Some(1740.0), "Toxic, Carcinogen", "Yellow-green rutile-type solid.");
    salt("salt_nicl2", "Nickel(II) chloride", "", "NiCl2", Some(3.55), Some(-305.3), Some(97.7), AB::Neutral, Sol::Soluble, Some(1001.0), None, "Toxic, Carcinogen, Environmental", "Yellow-gold anhydrous solid; green aqueous ion.");
    salt("salt_nibr2", "Nickel(II) bromide", "", "NiBr2", Some(5.10), None, None, AB::Neutral, Sol::Soluble, Some(963.0), None, "Toxic, Carcinogen, Environmental", "Yellow-brown hygroscopic solid.");
    salt("salt_nii2", "Nickel(II) iodide", "", "NiI2", Some(5.83), None, None, AB::Neutral, Sol::Soluble, Some(797.0), None, "Toxic, Carcinogen, Environmental", "Black paramagnetic solid; dissolves blue-green.");
    salt("salt_cof2", "Cobalt(II) fluoride", "", "CoF2", Some(4.46), None, None, AB::Neutral, Sol::SlightlySoluble, Some(1127.0), Some(1400.0), "Toxic, Carcinogen", "Pink crystalline solid; fluorination precursor.");
    salt("salt_cocl2", "Cobalt(II) chloride", "", "CoCl2", Some(3.36), Some(-312.5), Some(109.2), AB::Neutral, Sol::Soluble, Some(735.0), Some(1049.0), "Toxic, Carcinogen, Environmental", "Sky-blue anhydrous humidity indicator; turns pink hydrated.");
    salt("salt_cobr2", "Cobalt(II) bromide", "", "CoBr2", Some(4.91), None, None, AB::Neutral, Sol::Soluble, Some(678.0), None, "Toxic, Corrosive", "Green anhydrous solid; forms red hexahydrate.");
    salt("salt_coi2", "Cobalt(II) iodide", "", "CoI2", Some(5.58), None, None, AB::Neutral, Sol::Soluble, Some(515.0), None, "Toxic, Irritant", "Black hexagonal solid; dissolves pink in water.");
    salt("salt_mnf2", "Manganese(II) fluoride", "", "MnF2", Some(3.98), None, None, AB::Neutral, Sol::SlightlySoluble, Some(856.0), Some(1820.0), "Harmful, Irritant", "Pale pink antiferromagnetic crystal.");
    salt("salt_mncl2", "Manganese(II) chloride", "scacchite", "MnCl2", Some(2.98), Some(-481.3), Some(118.2), AB::Neutral, Sol::Soluble, Some(650.0), Some(1225.0), "Harmful", "Pale pink layered paramagnetic salt.");
    salt("salt_mnbr2", "Manganese(II) bromide", "", "MnBr2", Some(4.39), None, None, AB::Neutral, Sol::Soluble, Some(698.0), Some(1027.0), "Harmful, Irritant", "Pale pink hygroscopic solid.");
    salt("salt_mni2", "Manganese(II) iodide", "", "MnI2", Some(5.01), None, None, AB::Neutral, Sol::Soluble, Some(638.0), None, "Harmful, Irritant", "Pink solid that darkens slowly in light.");
    salt("salt_crf3", "Chromium(III) fluoride", "chromic fluoride", "CrF3", Some(3.80), None, None, AB::WeakAcid(4.00), Sol::Insoluble, Some(1404.0), None, "Corrosive, Toxic", "Green high-melting crystalline solid.");
    salt("salt_crcl3", "Chromium(III) chloride", "chromic chloride", "CrCl3", Some(2.87), Some(-556.5), Some(123.0), AB::WeakAcid(4.00), Sol::SlightlySoluble, Some(1152.0), None, "Harmful, Irritant", "Violet flaky anhydrous solid; dissolves with Cr2+ trace.");
    salt("salt_crbr3", "Chromium(III) bromide", "chromic bromide", "CrBr3", Some(4.25), None, None, AB::WeakAcid(4.00), Sol::Insoluble, Some(1130.0), None, "Irritant", "Dark green-black ferromagnetic layered crystal.");
    salt("salt_cri3", "Chromium(III) iodide", "chromic iodide", "CrI3", Some(5.10), None, None, AB::WeakAcid(4.00), Sol::Insoluble, Some(868.0), None, "Irritant", "Black layered magnetic crystal.");
    salt("salt_cdf2", "Cadmium fluoride", "", "CdF2", Some(6.33), None, None, AB::Neutral, Sol::Soluble, Some(1110.0), Some(1748.0), "Fatal, Carcinogen, Environmental", "White fluorite-type wide-bandgap solid.");
    salt("salt_cdcl2", "Cadmium chloride", "", "CdCl2", Some(4.05), Some(-391.5), Some(115.3), AB::Neutral, Sol::Soluble, Some(568.0), Some(960.0), "Fatal, Carcinogen, Environmental", "Hygroscopic white layered ionic crystal.");
    salt("salt_cdbr2", "Cadmium bromide", "", "CdBr2", Some(5.19), None, None, AB::Neutral, Sol::Soluble, Some(568.0), Some(844.0), "Toxic, Carcinogen, Environmental", "Pale yellow-white pearlescent hygroscopic salt.");
    salt("salt_cdi2", "Cadmium iodide", "", "CdI2", Some(5.67), Some(-203.3), Some(161.1), AB::Neutral, Sol::Soluble, Some(387.0), Some(742.0), "Toxic, Carcinogen, Environmental", "Classic layered crystal structure prototype.");
    salt("salt_bif3", "Bismuth(III) fluoride", "gananite", "BiF3", Some(5.32), None, None, AB::Neutral, Sol::Insoluble, Some(649.0), Some(900.0), "Corrosive, Irritant", "Grey-white insoluble solid.");
    salt("salt_bicl3", "Bismuth(III) chloride", "butter of bismuth", "BiCl3", Some(4.75), Some(-379.1), Some(177.0), AB::Neutral, Sol::ReactsWithWater, Some(230.0), Some(447.0), "Corrosive, Irritant", "Hydrolyzes in water to white BiOCl precipitate.");
    salt("salt_bibr3", "Bismuth(III) bromide", "", "BiBr3", Some(5.72), None, None, AB::Neutral, Sol::ReactsWithWater, Some(219.0), Some(462.0), "Corrosive, Irritant", "Pale yellow hygroscopic Lewis acid.");
    salt("salt_bii3", "Bismuth(III) iodide", "", "BiI3", Some(5.78), None, None, AB::Neutral, Sol::Insoluble, Some(409.0), None, "Irritant", "Dark grey-black hexagonal solid.");
    salt("salt_sbf3", "Antimony(III) fluoride", "Swarts reagent", "SbF3", Some(4.38), None, None, AB::Neutral, Sol::Soluble, Some(292.0), Some(345.0), "Toxic, Corrosive, Environmental", "White mild fluorinating reagent.");
    salt("salt_sbcl3", "Antimony(III) chloride", "butter of antimony", "SbCl3", Some(3.14), Some(-382.2), Some(184.1), AB::Neutral, Sol::ReactsWithWater, Some(73.4), Some(220.0), "Corrosive, Environmental", "Soft deliquescent solid; hydrolyzes to SbOCl.");
    salt("salt_sbbr3", "Antimony(III) bromide", "", "SbBr3", Some(4.35), None, None, AB::Neutral, Sol::ReactsWithWater, Some(96.6), Some(288.0), "Corrosive, Harmful, Environmental", "Colorless hygroscopic pyramidal solid.");
    salt("salt_sbi3", "Antimony(III) iodide", "", "SbI3", Some(4.92), None, None, AB::Neutral, Sol::ReactsWithWater, Some(170.0), Some(401.0), "Harmful, Environmental", "Ruby-red trigonal crystal.");
    salt("salt_aucl3", "Gold(III) chloride", "auric chloride", "AuCl3", Some(4.70), Some(-117.6), Some(148.1), AB::Neutral, Sol::Soluble, Some(254.0), None, "Corrosive, Harmful", "Red hygroscopic dimer Au2Cl6; decomposes on heating.");
    salt("salt_ptcl4", "Platinum(IV) chloride", "platinic chloride", "PtCl4", Some(4.30), Some(-231.8), None, AB::Neutral, Sol::Soluble, Some(370.0), None, "Toxic, Corrosive", "Red-brown hygroscopic solid; forms H2[PtCl6] in HCl.");

    // --- Nitrates & nitrites ---
    salt("salt_lino3", "Lithium nitrate", "", "LiNO3", Some(2.38), Some(-483.1), Some(90.0), AB::Neutral, Sol::Soluble, Some(255.0), None, "Oxidizer, Irritant", "Deliquescent oxidizer; deep crimson pyrotechnic color.");
    salt("salt_nano3", "Sodium nitrate", "Chile saltpeter, nitratine", "NaNO3", Some(2.26), Some(-467.9), Some(116.5), AB::Neutral, Sol::Soluble, Some(308.0), None, "Oxidizer, Irritant", "Decomposes above 380 degC to NaNO2 + O2.");
    salt("salt_kno3", "Potassium nitrate", "saltpeter, niter", "KNO3", Some(2.11), Some(-494.6), Some(133.1), AB::Neutral, Sol::Soluble, Some(334.0), None, "Oxidizer", "Strong temperature-dependent solubility; salt bridge salt.");
    salt("salt_nh4no3", "Ammonium nitrate", "", "NH4NO3", Some(1.72), Some(-365.6), Some(151.1), AB::WeakAcid(9.25), Sol::Soluble, Some(170.0), None, "Oxidizer, Irritant", "Endothermic dissolution (cold packs); yields N2O on gentle heat.");
    salt("salt_mgno3_2", "Magnesium nitrate", "", "Mg(NO3)2", Some(2.30), Some(-790.7), Some(164.0), AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Irritant", "Very hygroscopic; dehydrating agent for HNO3.");
    salt("salt_cano3_2", "Calcium nitrate", "Norwegian saltpeter", "Ca(NO3)2", Some(2.50), Some(-938.2), Some(193.2), AB::Neutral, Sol::Soluble, Some(561.0), None, "Oxidizer, Harmful", "Hygroscopic nitrogen fertilizer and coagulant.");
    salt("salt_srno3_2", "Strontium nitrate", "", "Sr(NO3)2", Some(2.99), Some(-978.2), Some(194.6), AB::Neutral, Sol::Soluble, Some(570.0), None, "Oxidizer, Irritant", "Red-flare oxidizer.");
    salt("salt_bano3_2", "Barium nitrate", "nitrobarite", "Ba(NO3)2", Some(3.24), Some(-992.1), Some(213.8), AB::Neutral, Sol::Soluble, Some(592.0), None, "Oxidizer, Toxic", "Green-flame oxidizer; precipitates BaSO4.");
    salt("salt_alno3_3", "Aluminum nitrate", "aluminium nitrate", "Al(NO3)3", Some(1.72), None, None, AB::WeakAcid(5.00), Sol::Soluble, None, None, "Oxidizer, Irritant", "Normally handled as nonahydrate; acidic solution.");
    salt("salt_feno3_2", "Iron(II) nitrate", "ferrous nitrate", "Fe(NO3)2", None, None, None, AB::WeakAcid(9.50), Sol::Soluble, None, None, "Oxidizer, Irritant", "Pale green unstable salt; typically hexahydrate.");
    salt("salt_feno3_3", "Iron(III) nitrate", "ferric nitrate", "Fe(NO3)3", Some(1.68), None, None, AB::WeakAcid(2.20), Sol::Soluble, None, None, "Oxidizer, Corrosive", "Strong acidic hydrolysis; silver etching reagent.");
    salt("salt_cuno3_2", "Copper(II) nitrate", "cupric nitrate", "Cu(NO3)2", Some(3.05), Some(-302.9), None, AB::WeakAcid(7.70), Sol::Soluble, Some(256.0), None, "Oxidizer, Corrosive, Environmental", "Deep blue solid; thermally yields CuO + NO2 + O2.");
    salt("salt_znno3_2", "Zinc nitrate", "", "Zn(NO3)2", Some(2.07), Some(-483.7), None, AB::WeakAcid(9.00), Sol::Soluble, Some(110.0), None, "Oxidizer, Harmful, Environmental", "Deliquescent white oxidizing salt.");
    salt("salt_agno3", "Silver nitrate", "lunar caustic", "AgNO3", Some(4.35), Some(-124.4), Some(140.9), AB::Neutral, Sol::Soluble, Some(212.0), None, "Oxidizer, Corrosive, Environmental", "Key halide test & titration reagent; stains skin black.");
    salt("salt_pbno3_2", "Lead(II) nitrate", "", "Pb(NO3)2", Some(4.53), Some(-451.9), None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Toxic, Environmental", "Soluble lead salt; yields PbO + NO2 + O2 near 470 degC.");
    salt("salt_nino3_2", "Nickel(II) nitrate", "", "Ni(NO3)2", Some(2.05), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Toxic, Carcinogen", "Emerald-green soluble nickel salt.");
    salt("salt_cono3_2", "Cobalt(II) nitrate", "", "Co(NO3)2", Some(2.49), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Toxic, Carcinogen", "Red-pink soluble cobalt salt.");
    salt("salt_mnno3_2", "Manganese(II) nitrate", "", "Mn(NO3)2", Some(1.54), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Corrosive", "Pale pink hygroscopic MnO2 precursor.");
    salt("salt_crno3_3", "Chromium(III) nitrate", "chromic nitrate", "Cr(NO3)3", None, None, None, AB::WeakAcid(4.00), Sol::Soluble, None, None, "Oxidizer, Irritant", "Dark violet soluble salt; acidic in water.");
    salt("salt_cdno3_2", "Cadmium nitrate", "", "Cd(NO3)2", Some(3.60), None, None, AB::Neutral, Sol::Soluble, Some(350.0), None, "Oxidizer, Fatal, Carcinogen", "Deliquescent toxic cadmium source.");
    salt("salt_hg2no3_2", "Mercury(I) nitrate", "mercurous nitrate", "Hg2(NO3)2", Some(4.78), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Fatal, Environmental", "Colorless dimeric mercury(I) salt; keep slightly acidic.");
    salt("salt_hgno3_2", "Mercury(II) nitrate", "mercuric nitrate", "Hg(NO3)2", Some(4.30), None, None, AB::Neutral, Sol::Soluble, Some(79.0), None, "Oxidizer, Fatal, Environmental", "Very toxic soluble mercuric salt.");
    salt("salt_bino3_3", "Bismuth(III) nitrate", "", "Bi(NO3)3", Some(2.83), None, None, AB::Neutral, Sol::ReactsWithWater, None, None, "Oxidizer, Irritant", "Hydrolyzes in neutral water to bismuth subnitrate.");
    salt("salt_nano2", "Sodium nitrite", "", "NaNO2", Some(2.17), Some(-358.7), Some(103.8), AB::WeakBase(10.85), Sol::Soluble, Some(271.0), None, "Oxidizer, Toxic, Environmental", "White-yellowish powder; forms HNO2 and diazonium salts.");
    salt("salt_kno2", "Potassium nitrite", "", "KNO2", Some(1.92), Some(-369.8), Some(152.1), AB::WeakBase(10.85), Sol::Soluble, Some(440.0), None, "Oxidizer, Toxic, Environmental", "Deliquescent oxidizing nitrite salt.");
    salt("salt_nh4no2", "Ammonium nitrite", "", "NH4NO2", Some(1.69), Some(-256.5), None, AB::Neutral, Sol::Soluble, None, None, "Explosive, Oxidizer", "Unstable; decomposes readily into N2 + 2 H2O.");

    // --- Sulfates, bisulfates, sulfites, thiosulfates, peroxydisulfates ---
    salt("salt_li2so4", "Lithium sulfate", "", "Li2SO4", Some(2.22), Some(-1436.5), Some(115.1), AB::Neutral, Sol::Soluble, Some(859.0), Some(1377.0), "Harmful", "Exhibits retrograde aqueous solubility.");
    salt("salt_na2so4", "Sodium sulfate", "thenardite, salt cake", "Na2SO4", Some(2.66), Some(-1387.1), Some(149.6), AB::Neutral, Sol::Soluble, Some(884.0), Some(1429.0), "", "Common inert organic drying agent.");
    salt("salt_k2so4", "Potassium sulfate", "arcanite, sulfate of potash", "K2SO4", Some(2.66), Some(-1437.8), Some(175.6), AB::Neutral, Sol::Soluble, Some(1069.0), Some(1689.0), "", "Non-hygroscopic neutral potassium fertilizer.");
    salt("salt_nh4_2so4", "Ammonium sulfate", "mascagnite", "(NH4)2SO4", Some(1.77), Some(-1180.9), Some(220.1), AB::WeakAcid(9.25), Sol::Soluble, None, None, "", "Protein salting-out reagent and fertilizer.");
    salt("salt_nahso4", "Sodium bisulfate", "sodium hydrogen sulfate", "NaHSO4", Some(2.43), Some(-1125.5), Some(113.0), AB::WeakAcid(1.99), Sol::Soluble, Some(315.0), None, "Corrosive", "Dry granular acid salt; lowers pool pH.");
    salt("salt_khso4", "Potassium bisulfate", "potassium hydrogen sulfate, mercallite", "KHSO4", Some(2.32), Some(-1160.6), Some(138.1), AB::WeakAcid(1.99), Sol::Soluble, Some(197.0), None, "Corrosive", "Acidic flux salt converting oxides to sulfates.");
    salt("salt_mgso4", "Magnesium sulfate", "anhydrous Epsom salt", "MgSO4", Some(2.66), Some(-1284.9), Some(91.6), AB::Neutral, Sol::Soluble, Some(1124.0), None, "", "Fast, high-capacity neutral organic drying agent.");
    salt("salt_caso4", "Calcium sulfate", "anhydrite, Drierite", "CaSO4", Some(2.96), Some(-1434.5), Some(106.5), AB::Neutral, Sol::SlightlySoluble, Some(1460.0), None, "", "Sparingly soluble white salt; reusable desiccant.");
    salt("salt_srso4", "Strontium sulfate", "celestine, celestite", "SrSO4", Some(3.96), Some(-1453.2), Some(117.0), AB::Neutral, Sol::Insoluble, Some(1606.0), None, "", "Primary mineral ore of strontium.");
    salt("salt_baso4", "Barium sulfate", "barite, barytes", "BaSO4", Some(4.49), Some(-1473.2), Some(132.2), AB::Neutral, Sol::Insoluble, Some(1580.0), None, "", "Extremely insoluble white precipitate (Ksp ~ 1.1e-10).");
    salt("salt_al2so4_3", "Aluminum sulfate", "aluminium sulfate, alum cake", "Al2(SO4)3", Some(2.67), Some(-3440.8), Some(239.3), AB::WeakAcid(5.00), Sol::Soluble, None, None, "Corrosive", "Water-treatment flocculant; decomposes above 770 degC.");
    salt("salt_feso4", "Iron(II) sulfate", "ferrous sulfate", "FeSO4", Some(3.65), Some(-928.4), Some(107.5), AB::WeakAcid(9.50), Sol::Soluble, None, None, "Harmful, Irritant", "White anhydrous reducing salt; green in solution.");
    salt("salt_fe2so4_3", "Iron(III) sulfate", "ferric sulfate, mikasaite", "Fe2(SO4)3", Some(3.10), Some(-2581.5), None, AB::WeakAcid(2.20), Sol::Soluble, None, None, "Harmful, Irritant", "Grey-white coagulant; hydrolyzes strongly.");
    salt("salt_cuso4", "Copper(II) sulfate", "cupric sulfate, chalcocyanite", "CuSO4", Some(3.60), Some(-771.4), Some(109.2), AB::WeakAcid(7.70), Sol::Soluble, None, None, "Harmful, Environmental", "Off-white anhydrous solid; turns bright blue with water.");
    salt("salt_znso4", "Zinc sulfate", "zinkosite", "ZnSO4", Some(3.54), Some(-982.8), Some(110.5), AB::WeakAcid(9.00), Sol::Soluble, None, None, "Harmful, Corrosive, Environmental", "Colorless crystalline Daniell-cell electrolyte.");
    salt("salt_ag2so4", "Silver sulfate", "", "Ag2SO4", Some(5.45), Some(-715.9), Some(200.4), AB::Neutral, Sol::SlightlySoluble, Some(652.0), None, "Corrosive, Environmental", "Sparingly soluble white salt; COD digestion catalyst.");
    salt("salt_pbso4", "Lead(II) sulfate", "anglesite", "PbSO4", Some(6.29), Some(-920.0), Some(148.5), AB::Neutral, Sol::Insoluble, Some(1087.0), None, "Toxic, Environmental", "Dense white precipitate; lead-acid battery discharge product.");
    salt("salt_niso4", "Nickel(II) sulfate", "", "NiSO4", Some(3.68), Some(-872.9), Some(92.0), AB::Neutral, Sol::Soluble, None, None, "Toxic, Carcinogen, Environmental", "Yellow anhydrous salt; blue-green electroplating solutions.");
    salt("salt_coso4", "Cobalt(II) sulfate", "", "CoSO4", Some(3.71), Some(-888.3), Some(118.0), AB::Neutral, Sol::Soluble, Some(735.0), None, "Toxic, Carcinogen, Environmental", "Red-pink soluble electroplating and pigment salt.");
    salt("salt_mnso4", "Manganese(II) sulfate", "", "MnSO4", Some(3.25), Some(-1065.2), Some(112.1), AB::Neutral, Sol::Soluble, Some(710.0), None, "Harmful, Environmental", "Very pale pink soluble manganese(II) source.");
    salt("salt_cr2so4_3", "Chromium(III) sulfate", "chromic sulfate", "Cr2(SO4)3", Some(3.01), None, None, AB::WeakAcid(4.00), Sol::Soluble, None, None, "Irritant", "Violet-red tanning salt; green in heated solution.");
    salt("salt_cdso4", "Cadmium sulfate", "", "CdSO4", Some(4.69), Some(-933.3), Some(123.0), AB::Neutral, Sol::Soluble, Some(1000.0), None, "Fatal, Carcinogen, Environmental", "Weston standard cell electrolyte.");
    salt("salt_hgso4", "Mercury(II) sulfate", "mercuric sulfate", "HgSO4", Some(6.47), Some(-707.5), None, AB::Neutral, Sol::ReactsWithWater, None, None, "Fatal, Environmental", "Hydrolyzes to yellow basic sulfate in pure water.");
    salt("salt_na2so3", "Sodium sulfite", "", "Na2SO3", Some(2.63), Some(-1100.8), Some(145.9), AB::WeakBase(6.81), Sol::Soluble, None, None, "Irritant", "Mild reducing agent; evolves SO2 with acids.");
    salt("salt_nahso3", "Sodium bisulfite", "sodium hydrogen sulfite", "NaHSO3", Some(1.48), None, None, AB::WeakAcid(7.19), Sol::Soluble, None, None, "Harmful, Irritant", "Dechlorinating agent; aldehyde bisulfite adduct reagent.");
    salt("salt_na2s2o5", "Sodium metabisulfite", "sodium pyrosulfite", "Na2S2O5", Some(1.48), None, None, AB::WeakAcid(7.19), Sol::Soluble, None, None, "Harmful, Corrosive", "Forms bisulfite ions in water; releases SO2 with acid.");
    salt("salt_k2so3", "Potassium sulfite", "", "K2SO3", Some(2.35), None, None, AB::WeakBase(6.81), Sol::Soluble, None, None, "Irritant", "Soluble reducing agent and antioxidant.");
    salt("salt_k2s2o5", "Potassium metabisulfite", "Campden tablet salt", "K2S2O5", Some(2.34), None, None, AB::WeakAcid(7.19), Sol::Soluble, None, None, "Corrosive, Irritant", "Winemaking sulfite source; yields SO2 in acid.");
    salt("salt_caso3", "Calcium sulfite", "hannebachite", "CaSO3", Some(2.51), None, None, AB::WeakBase(6.81), Sol::Insoluble, None, None, "", "Flue-gas desulfurization product from CaO + SO2.");
    salt("salt_na2s2o3", "Sodium thiosulfate", "hypo", "Na2S2O3", Some(1.67), Some(-1123.0), Some(155.0), AB::Neutral, Sol::Soluble, None, None, "", "Iodometric titrant; yields S + SO2 in acid.");
    salt("salt_k2s2o3", "Potassium thiosulfate", "", "K2S2O3", Some(2.23), None, None, AB::Neutral, Sol::Soluble, None, None, "", "Soluble reducing thiosulfate salt.");
    salt("salt_nh4_2s2o3", "Ammonium thiosulfate", "rapid fixer", "(NH4)2S2O3", Some(1.68), None, None, AB::WeakAcid(9.25), Sol::Soluble, None, None, "", "Photographic fixer dissolving AgBr as complex.");
    salt("salt_na2s2o8", "Sodium persulfate", "sodium peroxydisulfate", "Na2S2O8", Some(2.40), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Harmful", "Strong radical initiator and copper etchant.");
    salt("salt_k2s2o8", "Potassium persulfate", "potassium peroxydisulfate", "K2S2O8", Some(2.48), Some(-1916.1), Some(278.7), AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Harmful", "Iodine-clock oxidizer and polymerization initiator.");
    salt("salt_nh4_2s2o8", "Ammonium persulfate", "ammonium peroxydisulfate, APS", "(NH4)2S2O8", Some(1.98), Some(-1648.1), None, AB::WeakAcid(9.25), Sol::Soluble, None, None, "Oxidizer, Harmful", "Very soluble strong oxidizer; PAGE gel initiator.");
    salt("salt_na2s2o4", "Sodium dithionite", "sodium hydrosulfite", "Na2S2O4", Some(2.38), Some(-1232.2), None, AB::Neutral, Sol::Soluble, None, None, "Self-heating, Harmful", "Strong reducing agent for vat dyes and O2 scrubbing.");

    // --- Carbonates & bicarbonates ---
    salt("salt_li2co3", "Lithium carbonate", "zabuyelite", "Li2CO3", Some(2.11), Some(-1216.0), Some(90.2), AB::WeakBase(3.67), Sol::SlightlySoluble, Some(723.0), None, "Harmful, Irritant", "Less soluble than Na2CO3; battery precursor.");
    salt("salt_na2co3", "Sodium carbonate", "washing soda, soda ash, natrite", "Na2CO3", Some(2.54), Some(-1130.7), Some(135.0), AB::WeakBase(3.67), Sol::Soluble, Some(851.0), None, "Irritant", "Alkaline primary acid-titration standard.");
    salt("salt_k2co3", "Potassium carbonate", "potash, pearl ash", "K2CO3", Some(2.43), Some(-1151.0), Some(155.5), AB::WeakBase(3.67), Sol::Soluble, Some(891.0), None, "Irritant", "Deliquescent mild alkaline drying agent and base.");
    salt("salt_rb2co3", "Rubidium carbonate", "", "Rb2CO3", Some(3.47), Some(-1136.0), Some(181.3), AB::WeakBase(3.67), Sol::Soluble, Some(837.0), None, "Irritant", "Hygroscopic white specialty-glass base.");
    salt("salt_cs2co3", "Cesium carbonate", "caesium carbonate", "Cs2CO3", Some(4.07), Some(-1139.7), Some(204.5), AB::WeakBase(3.67), Sol::Soluble, None, None, "Corrosive, Harmful", "Organic-soluble mild carbonate base.");
    salt("salt_nh4_2co3", "Ammonium carbonate", "baker's ammonia, smelling salts", "(NH4)2CO3", Some(1.50), None, None, AB::WeakBase(4.75), Sol::Soluble, None, None, "Harmful", "Decomposes near 58 degC to NH3, CO2, and H2O.");
    salt("salt_nahco3", "Sodium bicarbonate", "baking soda, sodium hydrogen carbonate, nahcolite", "NaHCO3", Some(2.20), Some(-950.8), Some(101.7), AB::Amphoteric, Sol::Soluble, None, None, "", "Mildly basic (pH ~8.3); evolves CO2 with acids or heat.");
    salt("salt_khco3", "Potassium bicarbonate", "potassium hydrogen carbonate, kalicinite", "KHCO3", Some(2.17), Some(-963.2), Some(115.5), AB::Amphoteric, Sol::Soluble, None, None, "", "Mild buffer and fire-extinguishing bicarbonate.");
    salt("salt_nh4hco3", "Ammonium bicarbonate", "hartshorn, ammonium hydrogen carbonate", "NH4HCO3", Some(1.59), Some(-849.4), Some(120.9), AB::Amphoteric, Sol::Soluble, None, None, "Harmful", "Volatile buffer salt; decomposes >41 degC with no residue.");
    salt("salt_mgco3", "Magnesium carbonate", "magnesite, climbing chalk", "MgCO3", Some(2.96), Some(-1095.8), Some(65.7), AB::WeakBase(3.67), Sol::Insoluble, None, None, "", "Decomposes on heating to MgO + CO2.");
    salt("salt_caco3", "Calcium carbonate", "limestone, chalk, marble, calcite", "CaCO3", Some(2.71), Some(-1207.6), Some(91.7), AB::WeakBase(3.67), Sol::Insoluble, None, None, "", "Calcines near 840 degC to CaO + CO2; fizzes in acids.");
    salt("salt_srco3", "Strontium carbonate", "strontianite", "SrCO3", Some(3.74), Some(-1220.1), Some(97.1), AB::WeakBase(3.67), Sol::Insoluble, None, None, "", "White insoluble powder; red fireworks colorant.");
    salt("salt_baco3", "Barium carbonate", "witherite", "BaCO3", Some(4.29), Some(-1213.0), Some(112.1), AB::WeakBase(3.67), Sol::Insoluble, None, None, "Harmful", "Insoluble in water, dissolves in acid (toxic Ba2+).");
    salt("salt_feco3", "Iron(II) carbonate", "siderite, ferrous carbonate", "FeCO3", Some(3.96), Some(-740.6), Some(92.9), AB::WeakBase(3.67), Sol::Insoluble, None, None, "", "Grey-brown mineral; oxidizes readily in wet air.");
    salt("salt_cuco3", "Copper(II) carbonate", "cupric carbonate", "CuCO3", Some(4.00), None, None, AB::WeakBase(3.67), Sol::Insoluble, None, None, "Harmful, Environmental", "Decomposes on heating to black CuO + CO2.");
    salt("salt_znco3", "Zinc carbonate", "smithsonite, calamine", "ZnCO3", Some(4.43), Some(-812.8), Some(82.4), AB::WeakBase(3.67), Sol::Insoluble, None, None, "Environmental", "White insoluble powder; decomposes to ZnO + CO2.");
    salt("salt_ag2co3", "Silver carbonate", "", "Ag2CO3", Some(6.08), Some(-505.8), Some(167.4), AB::WeakBase(3.67), Sol::Insoluble, None, None, "Irritant, Environmental", "Pale yellow light-sensitive precipitate.");
    salt("salt_pbco3", "Lead(II) carbonate", "cerussite", "PbCO3", Some(6.58), Some(-699.1), Some(131.0), AB::WeakBase(3.67), Sol::Insoluble, None, None, "Toxic, Environmental", "Dense white mineral; decomposes to PbO + CO2.");
    salt("salt_mnco3", "Manganese(II) carbonate", "rhodochrosite", "MnCO3", Some(3.70), Some(-894.1), Some(85.8), AB::WeakBase(3.67), Sol::Insoluble, None, None, "", "Pale pink insoluble mineral carbonate.");
    salt("salt_nico3", "Nickel(II) carbonate", "hellyerite", "NiCO3", Some(4.39), None, None, AB::WeakBase(3.67), Sol::Insoluble, None, None, "Toxic, Carcinogen, Environmental", "Pale green insoluble nickel salt.");
    salt("salt_coco3", "Cobalt(II) carbonate", "spherocobaltite", "CoCO3", Some(4.13), None, None, AB::WeakBase(3.67), Sol::Insoluble, None, None, "Toxic, Carcinogen, Environmental", "Red-violet paramagnetic carbonate precursor.");
    salt("salt_cdco3", "Cadmium carbonate", "otavite", "CdCO3", Some(5.02), Some(-750.6), Some(92.5), AB::WeakBase(3.67), Sol::Insoluble, None, None, "Toxic, Carcinogen, Environmental", "White trigonal mineral carbonate.");
    salt("salt_dolomite", "Calcium magnesium carbonate", "dolomite", "CaMg(CO3)2", Some(2.85), Some(-2324.5), Some(155.2), AB::WeakBase(3.67), Sol::Insoluble, None, None, "", "Double carbonate rock-forming mineral.");
    salt("salt_malachite", "Basic copper(II) carbonate", "malachite", "Cu2(OH)2CO3", Some(4.00), Some(-1051.4), Some(166.3), AB::WeakBase(3.67), Sol::Insoluble, None, None, "Harmful, Environmental", "Bright green patina mineral; yields CuO + CO2 + H2O.");

    // --- Phosphates & polyphosphates ---
    salt("salt_na3po4", "Trisodium phosphate", "TSP, sodium phosphate", "Na3PO4", Some(2.54), Some(-1917.4), Some(173.8), AB::WeakBase(1.68), Sol::Soluble, Some(1583.0), None, "Corrosive", "Strongly alkaline cleaning and buffering salt.");
    salt("salt_na2hpo4", "Disodium hydrogen phosphate", "sodium phosphate dibasic", "Na2HPO4", Some(1.70), Some(-1748.1), Some(150.5), AB::WeakBase(6.79), Sol::Soluble, None, None, "", "Weakly basic component of neutral phosphate buffers.");
    salt("salt_nah2po4", "Sodium dihydrogen phosphate", "sodium phosphate monobasic", "NaH2PO4", Some(2.36), Some(-1536.8), Some(127.5), AB::WeakAcid(7.21), Sol::Soluble, None, None, "", "Mildly acidic partner in pH 7 phosphate buffers.");
    salt("salt_k3po4", "Tripotassium phosphate", "potassium phosphate tribasic", "K3PO4", Some(2.56), None, None, AB::WeakBase(1.68), Sol::Soluble, Some(1380.0), None, "Corrosive", "Strong inorganic mild base for cross-couplings.");
    salt("salt_k2hpo4", "Dipotassium hydrogen phosphate", "potassium phosphate dibasic", "K2HPO4", Some(2.44), None, None, AB::WeakBase(6.79), Sol::Soluble, None, None, "", "Highly soluble phosphate buffer base.");
    salt("salt_kh2po4", "Potassium dihydrogen phosphate", "potassium phosphate monobasic, KDP", "KH2PO4", Some(2.34), Some(-1568.3), Some(134.9), AB::WeakAcid(7.21), Sol::Soluble, Some(253.0), None, "", "Primary pH buffer standard and nonlinear crystal.");
    salt("salt_nh4_3po4", "Ammonium phosphate", "triammonium phosphate", "(NH4)3PO4", Some(1.62), None, None, AB::Amphoteric, Sol::Soluble, Some(155.0), None, "Irritant", "Unstable; readily loses ammonia gas to form DAP.");
    salt("salt_nh4_2hpo4", "Diammonium phosphate", "DAP, diammonium hydrogen phosphate", "(NH4)2HPO4", Some(1.62), Some(-1566.9), None, AB::WeakBase(6.79), Sol::Soluble, None, None, "", "Common fertilizer and flame-retardant salt.");
    salt("salt_nh4h2po4", "Monoammonium phosphate", "MAP, ammonium dihydrogen phosphate", "NH4H2PO4", Some(1.80), Some(-1445.1), Some(151.9), AB::WeakAcid(7.21), Sol::Soluble, Some(190.0), None, "", "ABC dry-chemical extinguisher and crystal-growing salt.");
    salt("salt_ca3po4_2", "Calcium phosphate", "tricalcium phosphate, bone ash", "Ca3(PO4)2", Some(3.14), Some(-4120.8), Some(236.0), AB::WeakBase(1.68), Sol::Insoluble, Some(1670.0), None, "", "Phosphate rock component; yields H3PO4 with H2SO4.");
    salt("salt_cahpo4", "Dicalcium phosphate", "calcium hydrogen phosphate, monetite", "CaHPO4", Some(2.93), None, None, AB::Amphoteric, Sol::Insoluble, None, None, "", "Mineral supplement and polishing agent.");
    salt("salt_cah2po4_2", "Monocalcium phosphate", "calcium dihydrogen phosphate", "Ca(H2PO4)2", Some(2.22), None, None, AB::WeakAcid(7.21), Sol::SlightlySoluble, None, None, "Corrosive", "Acid leavening salt in double-acting baking powder.");
    salt("salt_mg3po4_2", "Magnesium phosphate", "trimagnesium phosphate", "Mg3(PO4)2", Some(2.20), None, None, AB::WeakBase(1.68), Sol::Insoluble, Some(1184.0), None, "", "White insoluble inorganic phosphate.");
    salt("salt_alpo4", "Aluminum phosphate", "berlinite", "AlPO4", Some(2.57), Some(-1733.8), Some(90.8), AB::Neutral, Sol::Insoluble, Some(1800.0), None, "", "Quartz-isostructural white insoluble solid.");
    salt("salt_fepo4", "Iron(III) phosphate", "ferric phosphate, heterosite", "FePO4", Some(2.87), Some(-1297.5), None, AB::Neutral, Sol::Insoluble, None, None, "", "Yellow-brown insoluble phosphate.");
    salt("salt_ag3po4", "Silver phosphate", "silver orthophosphate", "Ag3PO4", Some(6.37), None, None, AB::WeakBase(1.68), Sol::Insoluble, Some(849.0), None, "Environmental", "Bright yellow precipitate soluble in HNO3 and NH3.");
    salt("salt_zn3po4_2", "Zinc phosphate", "", "Zn3(PO4)2", Some(3.99), None, None, AB::Neutral, Sol::Insoluble, Some(900.0), None, "Environmental", "Anti-corrosion metal coating and dental cement.");
    salt("salt_pb3po4_2", "Lead(II) phosphate", "", "Pb3(PO4)2", Some(7.01), None, None, AB::Neutral, Sol::Insoluble, Some(1014.0), None, "Toxic, Environmental", "Extremely insoluble white lead salt.");
    salt("salt_na4p2o7", "Tetrasodium pyrophosphate", "sodium pyrophosphate, TSPP", "Na4P2O7", Some(2.53), None, None, AB::WeakBase(4.60), Sol::Soluble, Some(988.0), None, "Harmful, Corrosive", "Alkaline chelating and buffering diphosphate.");
    salt("salt_na5p3o10", "Sodium tripolyphosphate", "STPP, pentasodium triphosphate", "Na5P3O10", Some(2.52), None, None, AB::WeakBase(5.10), Sol::Soluble, Some(622.0), None, "", "Metal-ion sequestrant and water softener.");

    // --- Oxo-halogen, chromate, manganate, cyanide, thiocyanate, sulfide, azide, borate, silicate, oxalate ---
    salt("salt_naclo", "Sodium hypochlorite", "bleach salt", "NaClO", Some(1.11), None, None, AB::WeakBase(6.46), Sol::Soluble, None, None, "Oxidizer, Corrosive, Environmental", "Unstable anhydrous; normally supplied as aqueous bleach.");
    salt("salt_caclo_2", "Calcium hypochlorite", "bleaching powder, pool shock", "Ca(ClO)2", Some(2.35), None, None, AB::WeakBase(6.46), Sol::Soluble, None, None, "Oxidizer, Corrosive, Environmental", "Strong oxidizing chlorinating solid; smells of Cl2.");
    salt("salt_naclo2", "Sodium chlorite", "", "NaClO2", Some(2.47), None, None, AB::WeakBase(12.04), Sol::Soluble, None, None, "Oxidizer, Toxic, Corrosive", "Used to generate ClO2 gas on acidification.");
    salt("salt_naclo3", "Sodium chlorate", "", "NaClO3", Some(2.49), Some(-365.8), Some(123.4), AB::Neutral, Sol::Soluble, Some(248.0), None, "Oxidizer, Harmful, Environmental", "Strong oxidizer; releases O2 >300 degC.");
    salt("salt_kclo3", "Potassium chlorate", "Berthollet's salt", "KClO3", Some(2.34), Some(-397.7), Some(143.1), AB::Neutral, Sol::Soluble, Some(356.0), None, "Oxidizer, Harmful, Environmental", "Classic O2 lab source (catalyzed by MnO2).");
    salt("salt_naclo4", "Sodium perchlorate", "", "NaClO4", Some(2.50), Some(-383.3), Some(142.3), AB::Neutral, Sol::Soluble, Some(468.0), None, "Oxidizer, Harmful", "Very soluble non-coordinating electrolyte oxidizer.");
    salt("salt_kclo4", "Potassium perchlorate", "", "KClO4", Some(2.52), Some(-432.8), Some(151.0), AB::Neutral, Sol::SlightlySoluble, Some(610.0), None, "Oxidizer, Harmful", "Low-solubility pyrotechnic oxidizer.");
    salt("salt_nh4clo4", "Ammonium perchlorate", "AP", "NH4ClO4", Some(1.95), Some(-295.3), Some(186.2), AB::WeakAcid(9.25), Sol::Soluble, None, None, "Oxidizer, Explosive", "Solid rocket booster oxidizer.");
    salt("salt_kbro3", "Potassium bromate", "", "KBrO3", Some(3.27), Some(-360.2), Some(149.2), AB::Neutral, Sol::Soluble, Some(350.0), None, "Oxidizer, Toxic, Carcinogen", "Belousov-Zhabotinsky oscillating reaction oxidizer.");
    salt("salt_naio3", "Sodium iodate", "", "NaIO3", Some(4.28), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Harmful", "Oxidizing iodine source for clock reactions.");
    salt("salt_kio3", "Potassium iodate", "", "KIO3", Some(3.89), Some(-501.4), Some(151.5), AB::Neutral, Sol::Soluble, Some(560.0), None, "Oxidizer, Harmful", "Primary iodometric standard; iodine clock reagent.");
    salt("salt_naio4", "Sodium periodate", "sodium metaperiodate", "NaIO4", Some(3.86), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Corrosive, Environmental", "Cleaves vicinal diols cleanly to aldehydes/ketones.");
    salt("salt_kio4", "Potassium periodate", "potassium metaperiodate", "KIO4", Some(3.62), None, None, AB::Neutral, Sol::SlightlySoluble, Some(582.0), None, "Oxidizer, Corrosive, Environmental", "Sparingly soluble oxidizing agent.");
    salt("salt_na2cro4", "Sodium chromate", "", "Na2CrO4", Some(2.72), Some(-1342.2), Some(176.6), AB::WeakBase(7.50), Sol::Soluble, Some(792.0), None, "Oxidizer, Fatal, Carcinogen", "Bright yellow hygroscopic Cr(VI) salt.");
    salt("salt_k2cro4", "Potassium chromate", "tarapacaite", "K2CrO4", Some(2.73), Some(-1403.7), Some(200.1), AB::WeakBase(7.50), Sol::Soluble, Some(968.0), None, "Oxidizer, Toxic, Carcinogen", "Bright yellow Mohr chloride-titration indicator.");
    salt("salt_pbcro4", "Lead(II) chromate", "crocoite, chrome yellow", "PbCrO4", Some(6.12), None, None, AB::Neutral, Sol::Insoluble, Some(844.0), None, "Toxic, Carcinogen, Environmental", "Vivid yellow insoluble pigment precipitate.");
    salt("salt_ag2cro4", "Silver chromate", "", "Ag2CrO4", Some(5.63), Some(-731.7), Some(217.6), AB::Neutral, Sol::Insoluble, None, None, "Oxidizer, Carcinogen, Environmental", "Brick-red precipitate at Mohr titration endpoint.");
    salt("salt_bacro4", "Barium chromate", "hashemite, lemon yellow", "BaCrO4", Some(4.50), Some(-1446.0), Some(158.6), AB::Neutral, Sol::Insoluble, None, None, "Oxidizer, Toxic, Carcinogen", "Pale yellow insoluble barium precipitate.");
    salt("salt_na2cr2o7", "Sodium dichromate", "", "Na2Cr2O7", Some(2.52), Some(-1978.6), None, AB::Neutral, Sol::Soluble, Some(357.0), None, "Oxidizer, Fatal, Carcinogen", "Orange-red oxidizer; mildly acidic aqueous solution.");
    salt("salt_k2cr2o7", "Potassium dichromate", "lopezite", "K2Cr2O7", Some(2.68), Some(-2061.5), Some(291.2), AB::Neutral, Sol::Soluble, Some(398.0), None, "Oxidizer, Fatal, Carcinogen", "Orange primary redox standard; reduces to green Cr3+.");
    salt("salt_nh4_2cr2o7", "Ammonium dichromate", "Vesuvius fire", "(NH4)2Cr2O7", Some(2.15), Some(-1806.7), None, AB::WeakAcid(9.25), Sol::Soluble, None, None, "Oxidizer, Fatal, Carcinogen", "Classic chemical volcano -> Cr2O3 + N2 + 4 H2O.");
    salt("salt_kmno4", "Potassium permanganate", "Condy's crystals", "KMnO4", Some(2.70), Some(-837.2), Some(171.7), AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Corrosive, Environmental", "Deep purple crystals; strong self-indicating titrant.");
    salt("salt_namno4", "Sodium permanganate", "", "NaMnO4", Some(1.97), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Corrosive, Environmental", "Very soluble hygroscopic purple oxidizer.");
    salt("salt_k2mno4", "Potassium manganate", "", "K2MnO4", Some(2.78), None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Irritant", "Dark green Mn(VI) salt; disproportionates in acid.");
    salt("salt_nacn", "Sodium cyanide", "white cyanide", "NaCN", Some(1.60), Some(-87.5), Some(115.6), AB::WeakBase(4.79), Sol::Soluble, Some(564.0), Some(1496.0), "Fatal, Environmental", "Releases lethal HCN gas on contact with acids.");
    salt("salt_kcn", "Potassium cyanide", "", "KCN", Some(1.52), Some(-113.0), Some(128.5), AB::WeakBase(4.79), Sol::Soluble, Some(634.0), Some(1625.0), "Fatal, Environmental", "Strongly alkaline toxic cyanide salt.");
    salt("salt_cacn_2", "Calcium cyanide", "black cyanide", "Ca(CN)2", Some(1.85), None, None, AB::WeakBase(4.79), Sol::ReactsWithWater, None, None, "Fatal, Environmental", "Slowly releases HCN gas in moist air.");
    salt("salt_nascn", "Sodium thiocyanate", "", "NaSCN", Some(1.74), None, None, AB::Neutral, Sol::Soluble, Some(287.0), None, "Harmful, Environmental", "Deliquescent reagent forming blood-red Fe(III) complex.");
    salt("salt_kscn", "Potassium thiocyanate", "potassium rhodanide", "KSCN", Some(1.89), Some(-200.2), Some(124.3), AB::Neutral, Sol::Soluble, Some(173.0), None, "Harmful, Environmental", "Classic sensitive test for Fe3+ ions.");
    salt("salt_nh4scn", "Ammonium thiocyanate", "", "NH4SCN", Some(1.31), None, None, AB::WeakAcid(9.25), Sol::Soluble, Some(150.0), None, "Harmful, Environmental", "Strongly endothermic reaction with Ba(OH)2.8H2O.");
    salt("salt_fescn_3", "Iron(III) thiocyanate", "ferric thiocyanate", "Fe(SCN)3", None, None, None, AB::Neutral, Sol::Soluble, None, None, "Harmful", "Intense blood-red Fe(III)-thiocyanate species.");
    salt("salt_naocn", "Sodium cyanate", "", "NaOCN", Some(1.94), None, None, AB::WeakBase(10.54), Sol::Soluble, Some(550.0), None, "Harmful", "White cyanate salt; far less toxic than cyanide.");
    salt("salt_kocn", "Potassium cyanate", "", "KOCN", Some(2.06), None, None, AB::WeakBase(10.54), Sol::Soluble, Some(315.0), None, "Harmful", "Used in Wohler-type urea synthesis.");
    salt("salt_na2s", "Sodium sulfide", "", "Na2S", Some(1.86), Some(-364.8), Some(83.7), AB::WeakBase(1.10), Sol::Soluble, Some(1176.0), None, "Corrosive, Toxic, Environmental", "Strongly alkaline; evolves toxic H2S with acids.");
    salt("salt_k2s", "Potassium sulfide", "", "K2S", Some(1.74), Some(-380.7), Some(105.0), AB::WeakBase(1.10), Sol::Soluble, Some(840.0), None, "Flammable, Corrosive, Environmental", "Pyrophoric when finely divided; yields H2S in acid.");
    salt("salt_nh4_2s", "Ammonium sulfide", "stink bomb salt", "(NH4)2S", Some(1.00), None, None, AB::WeakBase(4.75), Sol::Soluble, None, None, "Flammable, Corrosive, Toxic", "Usually handled in yellow aqueous solution.");
    salt("salt_nahs", "Sodium hydrosulfide", "sodium bisulfide", "NaHS", Some(1.79), None, None, AB::WeakBase(6.95), Sol::Soluble, Some(350.0), None, "Flammable, Corrosive, Toxic", "Nucleophilic sulfur source; releases H2S in acid.");
    salt("salt_mgs", "Magnesium sulfide", "niningerite", "MgS", Some(2.68), Some(-346.0), Some(50.3), AB::WeakBase(1.10), Sol::ReactsWithWater, Some(2000.0), None, "Environmental", "Hydrolyzes in moist air releasing H2S.");
    salt("salt_cas", "Calcium sulfide", "oldhamite", "CaS", Some(2.59), Some(-482.4), Some(56.5), AB::WeakBase(1.10), Sol::ReactsWithWater, Some(2525.0), None, "Irritant, Environmental", "Slowly hydrolyzes to Ca(OH)2 and H2S.");
    salt("salt_bas", "Barium sulfide", "Bologna stone", "BaS", Some(4.25), Some(-460.0), Some(78.2), AB::WeakBase(1.10), Sol::ReactsWithWater, Some(2230.0), None, "Harmful, Environmental", "Key intermediate from barite reduction.");
    salt("salt_al2s3", "Aluminum sulfide", "aluminium sulfide", "Al2S3", Some(2.02), Some(-724.0), Some(116.9), AB::Neutral, Sol::ReactsWithWater, Some(1100.0), None, "Flammable, Irritant, Environmental", "Hydrolyzes immediately in moisture to Al(OH)3 + H2S.");
    salt("salt_fes", "Iron(II) sulfide", "troilite, ferrous sulfide", "FeS", Some(4.84), Some(-100.0), Some(60.3), AB::Neutral, Sol::Insoluble, Some(1194.0), None, "", "Dark grey solid; classic Kipp generator H2S source.");
    salt("salt_fes2", "Iron(II) disulfide", "pyrite, fool's gold", "FeS2", Some(5.01), Some(-178.2), Some(52.9), AB::Neutral, Sol::Insoluble, None, None, "", "Brassy metallic cubic mineral; roasted for SO2.");
    salt("salt_cus", "Copper(II) sulfide", "covellite, cupric sulfide", "CuS", Some(4.76), Some(-53.1), Some(66.5), AB::Neutral, Sol::Insoluble, None, None, "", "Extremely insoluble black precipitate.");
    salt("salt_cu2s", "Copper(I) sulfide", "chalcocite, cuprous sulfide", "Cu2S", Some(5.60), Some(-79.5), Some(120.9), AB::Neutral, Sol::Insoluble, Some(1130.0), None, "", "Dark grey-black primary copper ore mineral.");
    salt("salt_zns", "Zinc sulfide", "sphalerite, zinc blende, wurtzite", "ZnS", Some(4.09), Some(-206.0), Some(57.7), AB::Neutral, Sol::Insoluble, None, None, "", "White phosphor and principal zinc ore.");
    salt("salt_ag2s", "Silver sulfide", "acanthite, argentite, silver tarnish", "Ag2S", Some(7.23), Some(-32.6), Some(144.0), AB::Neutral, Sol::Insoluble, Some(836.0), None, "", "Dense black tarnish; virtually insoluble in water.");
    salt("salt_pbs", "Lead(II) sulfide", "galena", "PbS", Some(7.60), Some(-100.4), Some(91.2), AB::Neutral, Sol::Insoluble, Some(1118.0), None, "Toxic, Environmental", "Silvery-black cubic ore and IR semiconductor.");
    salt("salt_hgs", "Mercury(II) sulfide", "cinnabar, vermilion", "HgS", Some(8.10), Some(-58.2), Some(82.4), AB::Neutral, Sol::Insoluble, None, None, "Toxic, Environmental", "Red mineral ore of mercury; sublimes at 584 degC.");
    salt("salt_nis", "Nickel(II) sulfide", "millerite", "NiS", Some(5.50), Some(-82.0), Some(53.0), AB::Neutral, Sol::Insoluble, Some(797.0), None, "Carcinogen, Environmental", "Black insoluble qualitative-analysis precipitate.");
    salt("salt_cos", "Cobalt(II) sulfide", "jaipurite", "CoS", Some(5.45), Some(-82.8), None, AB::Neutral, Sol::Insoluble, Some(1182.0), None, "Carcinogen, Environmental", "Black precipitate formed in alkaline sulfide.");
    salt("salt_mns", "Manganese(II) sulfide", "alabandite", "MnS", Some(3.99), Some(-214.2), Some(78.2), AB::Neutral, Sol::Insoluble, Some(1610.0), None, "", "Flesh-pink precipitate turning brown in air.");
    salt("salt_cds", "Cadmium sulfide", "greenockite, cadmium yellow", "CdS", Some(4.83), Some(-161.9), Some(64.9), AB::Neutral, Sol::Insoluble, Some(1750.0), None, "Toxic, Carcinogen, Environmental", "Bright yellow pigment and photoconductor.");
    salt("salt_sb2s3", "Antimony(III) sulfide", "stibnite", "Sb2S3", Some(4.56), Some(-174.9), Some(182.0), AB::Neutral, Sol::Insoluble, Some(550.0), Some(1150.0), "Environmental", "Grey-black ore (orange amorphous precipitate).");
    salt("salt_bi2s3", "Bismuth(III) sulfide", "bismuthinite", "Bi2S3", Some(6.78), Some(-143.1), Some(200.4), AB::Neutral, Sol::Insoluble, Some(775.0), None, "", "Dark brown-black insoluble bismuth ore.");
    salt("salt_sns", "Tin(II) sulfide", "herzenbergite", "SnS", Some(5.22), Some(-100.0), Some(77.0), AB::Neutral, Sol::Insoluble, Some(882.0), Some(1210.0), "", "Dark brown insoluble layered semiconductor.");
    salt("salt_as2s3", "Arsenic(III) sulfide", "orpiment", "As2S3", Some(3.46), None, None, AB::Neutral, Sol::Insoluble, Some(310.0), Some(707.0), "Toxic, Environmental", "Golden-yellow insoluble semiconductor mineral.");
    salt("salt_nan3", "Sodium azide", "", "NaN3", Some(1.85), Some(21.7), Some(96.9), AB::WeakBase(9.28), Sol::Soluble, None, None, "Fatal, Environmental", "Decomposes rapidly near 300 degC into Na + N2 (airbags).");
    salt("salt_na2b4o7", "Sodium tetraborate", "anhydrous borax", "Na2B4O7", Some(2.37), Some(-3291.1), Some(189.5), AB::WeakBase(4.76), Sol::Soluble, Some(743.0), Some(1575.0), "Toxic, Irritant", "Mild alkaline buffer, glass flux, and bead-test salt.");
    salt("salt_nabo3", "Sodium perborate", "", "NaBO3", Some(1.73), None, None, AB::WeakBase(4.76), Sol::Soluble, None, None, "Oxidizer, Toxic, Corrosive", "Oxygen-bleach solid releasing H2O2 in water.");
    salt("salt_na2sio3", "Sodium metasilicate", "water glass, sodium silicate", "Na2SiO3", Some(2.61), Some(-1561.4), Some(113.8), AB::WeakBase(2.00), Sol::Soluble, Some(1088.0), None, "Corrosive", "Alkaline chemical-garden and adhesive salt.");
    salt("salt_casio3", "Calcium silicate", "wollastonite", "CaSiO3", Some(2.90), Some(-1634.9), Some(81.9), AB::Neutral, Sol::Insoluble, Some(1540.0), None, "", "Blast-furnace slag component and ceramic mineral.");
    salt("salt_mgsio3", "Magnesium silicate", "enstatite", "MgSiO3", Some(3.19), Some(-1549.0), Some(67.7), AB::Neutral, Sol::Insoluble, Some(1557.0), None, "", "Abundant pyroxene mantle silicate mineral.");
    salt("salt_na2moo4", "Sodium molybdate", "", "Na2MoO4", Some(3.78), None, None, AB::Neutral, Sol::Soluble, Some(687.0), None, "", "Corrosion inhibitor and phosphate reagent.");
    salt("salt_na2wo4", "Sodium tungstate", "", "Na2WO4", Some(4.18), None, None, AB::Neutral, Sol::Soluble, Some(698.0), None, "Harmful", "Dense soluble tungsten(VI) catalyst salt.");
    salt("salt_nh4vo3", "Ammonium metavanadate", "", "NH4VO3", Some(2.33), None, None, AB::Neutral, Sol::SlightlySoluble, None, None, "Toxic, Environmental", "Off-white precursor to V2O5 catalyst.");
    salt("salt_k2feo4", "Potassium ferrate", "", "K2FeO4", Some(2.70), None, None, AB::Neutral, Sol::ReactsWithWater, None, None, "Oxidizer, Irritant", "Dark purple Fe(VI) super-oxidant; yields O2 in acid.");
    salt("salt_na2c2o4", "Sodium oxalate", "natroxalate", "Na2C2O4", Some(2.34), Some(-1318.0), Some(145.6), AB::WeakBase(9.73), Sol::Soluble, None, None, "Harmful", "Primary redox standard for KMnO4 titration.");
    salt("salt_k2c2o4", "Potassium oxalate", "", "K2C2O4", Some(2.13), None, None, AB::WeakBase(9.73), Sol::Soluble, None, None, "Harmful", "Reducing agent and Ca2+ precipitant.");
    salt("salt_cac2o4", "Calcium oxalate", "whewellite base", "CaC2O4", Some(2.12), Some(-1360.6), None, AB::Neutral, Sol::Insoluble, None, None, "Harmful", "Very insoluble white precipitate; kidney stone mineral.");
    salt("salt_nh4_2c2o4", "Ammonium oxalate", "oxammite", "(NH4)2C2O4", Some(1.50), None, None, AB::Neutral, Sol::Soluble, None, None, "Harmful", "Analytical precipitant for calcium ions.");

    // --- Organic salts & aluminate ---
    salt("salt_hcoona", "Sodium formate", "", "HCOONa", Some(1.92), Some(-666.5), Some(103.8), AB::WeakBase(10.25), Sol::Soluble, Some(253.0), None, "", "Deliquescent de-icer and formate buffer salt.");
    salt("salt_hcook", "Potassium formate", "", "HCOOK", Some(1.91), None, None, AB::WeakBase(10.25), Sol::Soluble, Some(167.0), None, "", "Very soluble biodegradable runway de-icer.");
    salt("salt_ch3coona", "Sodium acetate", "hot ice salt, sodium ethanoate", "CH3COONa", Some(1.53), Some(-708.8), Some(123.0), AB::WeakBase(9.24), Sol::Soluble, Some(324.0), None, "", "Classic acetate buffer salt; supersaturates easily.");
    salt("salt_ch3cook", "Potassium acetate", "potassium ethanoate", "CH3COOK", Some(1.57), Some(-723.0), None, AB::WeakBase(9.24), Sol::Soluble, Some(292.0), None, "", "Deliquescent salt used in DNA precipitation.");
    salt("salt_ch3coonh4", "Ammonium acetate", "spirit of Mindererus", "CH3COONH4", Some(1.17), None, None, AB::Neutral, Sol::Soluble, Some(114.0), None, "", "Volatile neutral LC-MS buffer salt (pH ~7.0).");
    salt("salt_ch3coo_2ca", "Calcium acetate", "acetate of lime", "(CH3COO)2Ca", Some(1.50), None, None, AB::WeakBase(9.24), Sol::Soluble, None, None, "", "Forms flammable gel (Sterno) with ethanol.");
    salt("salt_ch3coo_2mg", "Magnesium acetate", "", "(CH3COO)2Mg", Some(1.50), None, None, AB::WeakBase(9.24), Sol::Soluble, None, None, "", "Deliquescent soluble Mg2+ organic salt.");
    salt("salt_ch3coo_2cu", "Copper(II) acetate", "cupric acetate", "(CH3COO)2Cu", Some(1.88), None, None, AB::Neutral, Sol::Soluble, None, None, "Harmful, Corrosive, Environmental", "Dark green paddlewheel dimer catalyst.");
    salt("salt_ch3coo_2zn", "Zinc acetate", "", "(CH3COO)2Zn", Some(1.84), None, None, AB::Neutral, Sol::Soluble, Some(237.0), None, "Harmful, Environmental", "Soluble zinc salt; ZnO sol-gel precursor.");
    salt("salt_ch3coo_2pb", "Lead(II) acetate", "sugar of lead", "(CH3COO)2Pb", Some(3.25), Some(-964.4), None, AB::Neutral, Sol::Soluble, Some(280.0), None, "Toxic, Environmental", "Soluble test paper salt turning black with H2S.");
    salt("salt_ch3cooag", "Silver acetate", "", "CH3COOAg", Some(3.26), None, None, AB::WeakBase(9.24), Sol::SlightlySoluble, None, None, "Irritant, Environmental", "White photosensitive halide-abstracting reagent.");
    salt("salt_c6h5coona", "Sodium benzoate", "E211", "C6H5COONa", Some(1.50), None, None, AB::WeakBase(9.80), Sol::Soluble, Some(410.0), None, "Irritant", "Food preservative; precipitates benzoic acid in HCl.");
    salt("salt_na3c6h5o7", "Trisodium citrate", "sodium citrate, sour salt, E331", "Na3C6H5O7", Some(1.70), None, None, AB::WeakBase(7.60), Sol::Soluble, None, None, "", "Anticoagulant, emulsifier, and Benedict's chelator.");
    salt("salt_rochelle", "Potassium sodium tartrate", "Rochelle salt, Seignette's salt", "KNaC4H4O6", Some(1.79), None, None, AB::WeakBase(9.63), Sol::Soluble, None, None, "", "Chelates Cu2+ in Fehling's B reagent; piezoelectric.");
    salt("salt_cream_tartar", "Potassium bitartrate", "cream of tartar, potassium hydrogen tartrate", "KHC4H4O6", Some(1.98), None, None, AB::WeakAcid(4.37), Sol::SlightlySoluble, None, None, "", "Acidic baking salt; saturated pH 3.56 buffer standard.");
    salt("salt_khp", "Potassium hydrogen phthalate", "KHP", "KHC8H4O4", Some(1.64), None, None, AB::WeakAcid(5.41), Sol::Soluble, Some(295.0), None, "", "Gold-standard primary acid for standardizing NaOH.");
    salt("salt_na2edta", "Disodium EDTA", "edetate disodium", "Na2C10H14N2O8", None, None, None, AB::WeakAcid(6.16), Sol::Soluble, None, None, "Harmful", "Hexadentate chelator for complexometric water hardness.");
    salt("salt_na_lactate", "Sodium lactate", "E325", "C3H5NaO3", Some(1.33), None, None, AB::WeakBase(10.14), Sol::Soluble, Some(161.0), None, "", "Hygroscopic humectant and Ringer's buffer salt.");
    salt("salt_na_ascorbate", "Sodium ascorbate", "E301, vitamin C sodium", "C6H7NaO6", Some(1.66), None, None, AB::WeakBase(9.83), Sol::Soluble, None, None, "", "Water-soluble antioxidant reducing salt.");
    salt("salt_msg", "Monosodium glutamate", "MSG, E621", "C5H8NNaO4", Some(1.62), None, None, AB::Neutral, Sol::Soluble, Some(232.0), None, "", "Crystalline sodium salt of L-glutamic acid; umami.");
    salt("salt_sds", "Sodium dodecyl sulfate", "SDS, sodium lauryl sulfate, SLS", "C12H25NaO4S", Some(1.01), None, None, AB::Neutral, Sol::Soluble, Some(206.0), None, "Flammable, Harmful, Irritant", "Anionic surfactant used in SDS-PAGE.");
    salt("salt_na_stearate", "Sodium stearate", "soap", "C18H35NaO2", Some(1.02), None, None, AB::WeakBase(9.10), Sol::Soluble, Some(245.0), None, "", "Classic fatty-acid sodium bar soap salt.");
    salt("salt_naalo2", "Sodium aluminate", "", "NaAlO2", Some(1.50), None, None, AB::StrongBase(1), Sol::Soluble, Some(1650.0), None, "Corrosive", "Strongly alkaline Bayer-process intermediate.");
    entry(&mut v, "salt_sncl4", "Tin(IV) chloride", "stannic chloride, fuming spirit of Libavius", "SnCl4", Cat::Salt, P::Liquid, Some(2.23), Some(-511.3), Some(258.6), AB::Neutral, Sol::ReactsWithWater, Some(-33.0), Some(114.0), "Corrosive, Toxic", "Colorless fuming liquid; covalent tetrahedral Lewis acid.");

    // --- Hydrates ---
    let mut hyd = |id, name, aliases, formula, d, dhf, s, ab, sol, mp, haz, notes| {
        entry(
            &mut v, id, name, aliases, formula, Cat::Hydrate, P::Solid, d, dhf, s, ab, sol, mp,
            None, haz, notes,
        );
    };

    hyd("hyd_cuso4_5h2o", "Copper(II) sulfate pentahydrate", "blue vitriol, bluestone, chalcanthite", "CuSO4.5H2O", Some(2.29), Some(-2279.7), Some(300.4), AB::WeakAcid(7.70), Sol::Soluble, Some(110.0), "Harmful, Environmental", "Bright triclinic blue crystals; dehydrates to white CuSO4.");
    hyd("hyd_feso4_7h2o", "Iron(II) sulfate heptahydrate", "green vitriol, copperas, melanterite", "FeSO4.7H2O", Some(1.90), Some(-3014.6), Some(409.2), AB::WeakAcid(9.50), Sol::Soluble, Some(64.0), "Harmful, Irritant", "Blue-green crystals; iron supplement and reducer.");
    hyd("hyd_mgso4_7h2o", "Magnesium sulfate heptahydrate", "Epsom salt, epsomite", "MgSO4.7H2O", Some(1.68), Some(-3388.7), Some(372.0), AB::Neutral, Sol::Soluble, Some(150.0), "", "Colorless orthorhombic needles; loses water stepwise.");
    hyd("hyd_na2co3_10h2o", "Sodium carbonate decahydrate", "washing soda, sal soda, natron", "Na2CO3.10H2O", Some(1.46), Some(-4081.3), Some(564.0), AB::WeakBase(3.67), Sol::Soluble, Some(32.5), "Irritant", "Efflorescent clear crystals losing water to air.");
    hyd("hyd_na2co3_h2o", "Sodium carbonate monohydrate", "thermonatrite", "Na2CO3.H2O", Some(2.25), Some(-1431.3), Some(168.1), AB::WeakBase(3.67), Sol::Soluble, Some(109.0), "Irritant", "Stable non-efflorescent carbonate hydrate.");
    hyd("hyd_na2so4_10h2o", "Sodium sulfate decahydrate", "Glauber's salt, mirabilite", "Na2SO4.10H2O", Some(1.46), Some(-4327.3), Some(592.0), AB::Neutral, Sol::Soluble, Some(32.4), "", "High-latent-heat phase-change crystal.");
    hyd("hyd_na2s2o3_5h2o", "Sodium thiosulfate pentahydrate", "photographer's hypo", "Na2S2O3.5H2O", Some(1.73), Some(-2607.9), None, AB::Neutral, Sol::Soluble, Some(48.3), "", "Translucent monoclinic prisms; supercools easily.");
    hyd("hyd_cacl2_2h2o", "Calcium chloride dihydrate", "sinjarite", "CaCl2.2H2O", Some(1.85), Some(-1402.9), None, AB::Neutral, Sol::Soluble, Some(176.0), "Irritant", "Hygroscopic white flakes; common lab Ca2+ salt.");
    hyd("hyd_cacl2_6h2o", "Calcium chloride hexahydrate", "antarcticite", "CaCl2.6H2O", Some(1.71), Some(-2607.9), None, AB::Neutral, Sol::Soluble, Some(29.9), "Irritant", "Dissolves endothermically; phase-change material.");
    hyd("hyd_mgcl2_6h2o", "Magnesium chloride hexahydrate", "bischofite, nigari", "MgCl2.6H2O", Some(1.57), Some(-2499.0), Some(366.1), AB::Neutral, Sol::Soluble, Some(117.0), "", "Deliquescent tofu coagulant; partially hydrolyzes on heat.");
    hyd("hyd_bacl2_2h2o", "Barium chloride dihydrate", "", "BaCl2.2H2O", Some(3.10), Some(-1460.1), Some(202.9), AB::Neutral, Sol::Soluble, Some(113.0), "Toxic", "Standard benchtop form of barium chloride.");
    hyd("hyd_srcl2_6h2o", "Strontium chloride hexahydrate", "", "SrCl2.6H2O", Some(1.93), None, None, AB::Neutral, Sol::Soluble, Some(115.0), "Irritant", "White needles; dehydrates near 61-115 degC.");
    hyd("hyd_caso4_2h2o", "Calcium sulfate dihydrate", "gypsum, alabaster, selenite", "CaSO4.2H2O", Some(2.32), Some(-2022.6), Some(194.1), AB::Neutral, Sol::SlightlySoluble, Some(128.0), "", "Drywall mineral; loses 1.5 H2O to plaster of Paris.");
    hyd("hyd_plaster_paris", "Calcium sulfate hemihydrate dimer", "plaster of Paris, bassanite", "(CaSO4)2.H2O", Some(2.70), Some(-3153.4), Some(261.0), AB::Neutral, Sol::SlightlySoluble, None, "", "Written as (CaSO4)2.H2O; sets exothermically to gypsum.");
    hyd("hyd_cocl2_6h2o", "Cobalt(II) chloride hexahydrate", "", "CoCl2.6H2O", Some(1.92), None, None, AB::Neutral, Sol::Soluble, Some(86.0), "Toxic, Carcinogen, Environmental", "Magenta-pink crystals; dehydrates to blue CoCl2.");
    hyd("hyd_nicl2_6h2o", "Nickel(II) chloride hexahydrate", "nickelbischofite", "NiCl2.6H2O", Some(1.92), None, None, AB::Neutral, Sol::Soluble, Some(140.0), "Toxic, Carcinogen, Environmental", "Bright emerald-green deliquescent crystals.");
    hyd("hyd_niso4_6h2o", "Nickel(II) sulfate hexahydrate", "retgersite", "NiSO4.6H2O", Some(2.07), None, None, AB::Neutral, Sol::Soluble, Some(53.3), "Toxic, Carcinogen, Environmental", "Blue-emerald tetragonal electroplating crystals.");
    hyd("hyd_cucl2_2h2o", "Copper(II) chloride dihydrate", "eriochalcite", "CuCl2.2H2O", Some(2.51), None, None, AB::WeakAcid(7.70), Sol::Soluble, Some(100.0), "Harmful, Environmental", "Vibrant blue-green orthorhombic needles.");
    hyd("hyd_fecl3_6h2o", "Iron(III) chloride hexahydrate", "ferric chloride hexahydrate", "FeCl3.6H2O", Some(1.82), None, None, AB::WeakAcid(2.20), Sol::Soluble, Some(37.0), "Corrosive, Harmful", "Yellow-ochre deliquescent lumps; acidic solution.");
    hyd("hyd_fecl2_4h2o", "Iron(II) chloride tetrahydrate", "ferrous chloride tetrahydrate", "FeCl2.4H2O", Some(1.93), None, None, AB::WeakAcid(9.50), Sol::Soluble, Some(105.0), "Harmful, Corrosive", "Pale blue-green monoclinic crystals.");
    hyd("hyd_alcl3_6h2o", "Aluminum chloride hexahydrate", "chloraluminite", "AlCl3.6H2O", Some(2.40), None, None, AB::WeakAcid(5.00), Sol::Soluble, Some(100.0), "Corrosive", "Colorless [Al(H2O)6]Cl3 salt; loses HCl on heating.");
    hyd("hyd_crcl3_6h2o", "Chromium(III) chloride hexahydrate", "", "CrCl3.6H2O", Some(1.76), None, None, AB::WeakAcid(4.00), Sol::Soluble, Some(83.0), "Harmful, Irritant", "Dark green hydration isomer [CrCl2(H2O)4]Cl.2H2O.");
    hyd("hyd_mncl2_4h2o", "Manganese(II) chloride tetrahydrate", "", "MnCl2.4H2O", Some(2.01), None, None, AB::Neutral, Sol::Soluble, Some(58.0), "Harmful", "Rose-pink standard laboratory manganese(II) salt.");
    hyd("hyd_mnso4_h2o", "Manganese(II) sulfate monohydrate", "szmikite", "MnSO4.H2O", Some(2.95), None, None, AB::Neutral, Sol::Soluble, None, "Harmful, Environmental", "Pale pink stable commercial sulfate form.");
    hyd("hyd_znso4_7h2o", "Zinc sulfate heptahydrate", "white vitriol, goslarite", "ZnSO4.7H2O", Some(1.97), Some(-3077.8), Some(388.7), AB::WeakAcid(9.00), Sol::Soluble, Some(100.0), "Harmful, Corrosive, Environmental", "Clear orthorhombic prisms; effloresces in dry air.");
    hyd("hyd_znno3_2_6h2o", "Zinc nitrate hexahydrate", "", "Zn(NO3)2.6H2O", Some(2.07), None, None, AB::WeakAcid(9.00), Sol::Soluble, Some(36.4), "Oxidizer, Harmful, Environmental", "Deliquescent low-melting crystalline solid.");
    hyd("hyd_cuno3_2_3h2o", "Copper(II) nitrate trihydrate", "", "Cu(NO3)2.3H2O", Some(2.32), None, None, AB::WeakAcid(7.70), Sol::Soluble, Some(114.5), "Oxidizer, Corrosive, Environmental", "Deep azure-blue deliquescent prisms.");
    hyd("hyd_mgno3_2_6h2o", "Magnesium nitrate hexahydrate", "nitromagnesite", "Mg(NO3)2.6H2O", Some(1.64), None, None, AB::Neutral, Sol::Soluble, Some(88.9), "Oxidizer, Irritant", "Common hydrated form of magnesium nitrate.");
    hyd("hyd_cano3_2_4h2o", "Calcium nitrate tetrahydrate", "nitrocalcite", "Ca(NO3)2.4H2O", Some(1.86), None, None, AB::Neutral, Sol::Soluble, Some(42.7), "Oxidizer, Harmful", "Colorless deliquescent granules.");
    hyd("hyd_al2so4_3_18h2o", "Aluminum sulfate octadecahydrate", "alunogen", "Al2(SO4)3.18H2O", Some(1.69), None, None, AB::WeakAcid(5.00), Sol::Soluble, Some(86.5), "Corrosive", "Common silky-white hydrated aluminum sulfate.");
    hyd("hyd_potash_alum", "Potassium alum", "alum, potassium aluminum sulfate dodecahydrate", "KAl(SO4)2.12H2O", Some(1.76), None, None, AB::WeakAcid(5.00), Sol::Soluble, Some(92.5), "", "Classic colorless octahedral double-salt crystals.");
    hyd("hyd_ammonium_alum", "Ammonium alum", "ammonium aluminum sulfate dodecahydrate", "NH4Al(SO4)2.12H2O", Some(1.65), None, None, AB::WeakAcid(5.00), Sol::Soluble, Some(93.5), "", "Colorless octahedral alum double salt.");
    hyd("hyd_ferric_alum", "Iron alum", "ferric ammonium sulfate dodecahydrate", "NH4Fe(SO4)2.12H2O", Some(1.71), None, None, AB::WeakAcid(2.20), Sol::Soluble, Some(39.0), "Irritant", "Pale violet octahedral indicator for Volhard titration.");
    hyd("hyd_mohrs_salt", "Mohr's salt", "ammonium iron(II) sulfate hexahydrate", "(NH4)2Fe(SO4)2.6H2O", Some(1.86), None, None, AB::WeakAcid(9.25), Sol::Soluble, Some(100.0), "Irritant", "Air-stable pale green Fe(II) primary redox standard.");
    hyd("hyd_borax", "Borax", "sodium tetraborate decahydrate, tincal", "Na2B4O7.10H2O", Some(1.73), Some(-6288.6), Some(586.2), AB::WeakBase(4.76), Sol::Soluble, Some(75.0), "Toxic, Irritant", "White monoclinic crystals; primary pH 9.18 standard.");
    hyd("hyd_na2hpo4_7h2o", "Disodium phosphate heptahydrate", "sodium phosphate dibasic heptahydrate", "Na2HPO4.7H2O", Some(1.68), None, None, AB::WeakBase(6.79), Sol::Soluble, Some(48.1), "", "Stable air-dried crystalline form for PBS prep.");
    hyd("hyd_na3po4_12h2o", "Trisodium phosphate dodecahydrate", "hydrated TSP", "Na3PO4.12H2O", Some(1.62), None, None, AB::WeakBase(1.68), Sol::Soluble, Some(73.5), "Corrosive", "Alkaline white crystalline heavy-duty degreaser.");
    hyd("hyd_ch3coona_3h2o", "Sodium acetate trihydrate", "hot ice crystals", "CH3COONa.3H2O", Some(1.45), Some(-1602.9), None, AB::WeakBase(9.24), Sol::Soluble, Some(58.0), "", "Melts in its own water of hydration; reusable hand warmers.");
    hyd("hyd_cu_acetate_h2o", "Copper(II) acetate monohydrate", "verdigris", "(CH3COO)2Cu.H2O", Some(1.88), None, None, AB::Neutral, Sol::Soluble, Some(115.0), "Harmful, Corrosive, Environmental", "Dark blue-green monoclinic crystals.");
    hyd("hyd_h2c2o4_2h2o", "Oxalic acid dihydrate", "wood bleach crystals", "H2C2O4.2H2O", Some(1.65), Some(-1422.0), None, AB::WeakAcid(1.25), Sol::Soluble, Some(101.5), "Harmful, Corrosive", "Primary standard for acid-base and KMnO4 titrations.");
    hyd("hyd_citric_h2o", "Citric acid monohydrate", "", "C6H8O7.H2O", Some(1.54), None, None, AB::WeakAcid(3.13), Sol::Soluble, Some(100.0), "Irritant", "Colorless sour prisms crystallized from cold water.");
    hyd("hyd_k4fecn6_3h2o", "Potassium ferrocyanide trihydrate", "yellow prussiate of potash", "K4[Fe(CN)6].3H2O", Some(1.85), Some(-1463.6), Some(599.7), AB::Neutral, Sol::Soluble, Some(70.0), "Environmental", "Lemon-yellow crystals; forms Prussian blue with Fe3+.");
    hyd("hyd_baoh2_8h2o", "Barium hydroxide octahydrate", "", "Ba(OH)2.8H2O", Some(2.18), Some(-3342.2), Some(427.0), AB::StrongBase(2), Sol::Soluble, Some(78.0), "Toxic, Corrosive", "Classic entropy-driven endothermic reaction with NH4SCN.");
    hyd("hyd_lioh_h2o", "Lithium hydroxide monohydrate", "", "LiOH.H2O", Some(1.51), Some(-788.3), Some(71.4), AB::StrongBase(1), Sol::Soluble, None, "Toxic, Corrosive", "Strong alkaline CO2 scrubber and grease precursor.");
    hyd("hyd_na2s_9h2o", "Sodium sulfide nonahydrate", "", "Na2S.9H2O", Some(1.43), None, None, AB::WeakBase(1.10), Sol::Soluble, Some(50.0), "Corrosive, Toxic, Environmental", "Deliquescent colorless crystals smelling of H2S.");

    // --- Coordination complexes, minerals & inorganic lab reagents ---
    let mut cpx = |id, name, aliases, formula, phase, d, dhf, s, ab, sol, mp, bp, haz, notes| {
        entry(
            &mut v, id, name, aliases, formula, Cat::Complex, phase, d, dhf, s, ab, sol, mp, bp,
            haz, notes,
        );
    };

    cpx("cpx_k4fecn6", "Potassium ferrocyanide", "potassium hexacyanoferrate(II)", "K4[Fe(CN)6]", P::Solid, Some(1.85), Some(-594.1), Some(418.8), AB::Neutral, Sol::Soluble, None, None, "Environmental", "Tightly bound Fe(II)-CN complex; Prussian blue test for Fe3+.");
    cpx("cpx_k3fecn6", "Potassium ferricyanide", "red prussiate of potash, hexacyanoferrate(III)", "K3[Fe(CN)6]", P::Solid, Some(1.89), Some(-249.8), Some(426.1), AB::Neutral, Sol::Soluble, Some(300.0), None, "Irritant", "Deep ruby crystals; cyanotype dye and Fe2+ test.");
    cpx("cpx_prussian_blue", "Prussian blue", "iron(III) hexacyanoferrate(II), Berlin blue", "Fe4[Fe(CN)6]3", P::Solid, Some(1.80), None, None, AB::Neutral, Sol::Insoluble, None, None, "", "Intense mixed-valence Fe(II)/Fe(III) blue pigment.");
    cpx("cpx_cunh3_4so4", "Tetraamminecopper(II) sulfate", "Schweizer-type salt", "[Cu(NH3)4]SO4", P::Solid, Some(1.81), None, None, AB::WeakBase(4.75), Sol::Soluble, None, None, "Harmful, Environmental", "Deep royal-blue complex formed by excess NH3 + CuSO4.");
    cpx("cpx_agnh3_2oh", "Diamminesilver(I) hydroxide", "Tollens' reagent active species", "[Ag(NH3)2]OH", P::Aqueous, None, None, None, AB::StrongBase(1), Sol::Miscible, None, None, "Corrosive, Oxidizer", "Silver-mirror aldehyde oxidant; do not store dry.");
    cpx("cpx_agnh3_2no3", "Diamminesilver(I) nitrate", "ammoniacal silver nitrate", "[Ag(NH3)2]NO3", P::Solid, None, None, None, AB::Neutral, Sol::Soluble, None, None, "Oxidizer, Corrosive", "Linear silver(I) ammine nitrate complex.");
    cpx("cpx_na3ags2o3_2", "Sodium dithiosulfatoargentate(I)", "spent fixer silver complex", "Na3[Ag(S2O3)2]", P::Solid, None, None, None, AB::Neutral, Sol::Soluble, None, None, "Environmental", "Soluble complex formed during photographic fixing.");
    cpx("cpx_nitroprusside", "Sodium nitroprusside", "sodium pentacyanonitrosylferrate(II)", "Na2[Fe(CN)5NO]", P::Solid, Some(1.72), None, None, AB::Neutral, Sol::Soluble, None, None, "Fatal", "Ruby-red reagent for sulfide (violet) and ketone tests.");
    cpx("cpx_k2ptcl4", "Potassium tetrachloroplatinate(II)", "", "K2[PtCl4]", P::Solid, Some(3.38), None, None, AB::Neutral, Sol::Soluble, None, None, "Toxic, Corrosive", "Red-brown square-planar precursor to cisplatin.");
    cpx("cpx_k2ptcl6", "Potassium hexachloroplatinate(IV)", "", "K2[PtCl6]", P::Solid, Some(3.50), None, None, AB::Neutral, Sol::SlightlySoluble, Some(250.0), None, "Toxic, Corrosive", "Yellow octahedral complex; low water solubility.");
    cpx("cpx_cisplatin", "Cisplatin", "diamminedichloroplatinum(II)", "[Pt(NH3)2Cl2]", P::Solid, Some(3.70), None, None, AB::Neutral, Sol::SlightlySoluble, Some(270.0), None, "Fatal, Carcinogen", "Yellow square-planar chemotherapy complex.");
    cpx("cpx_conh3_6cl3", "Hexaamminecobalt(III) chloride", "luteocobaltic chloride", "[Co(NH3)6]Cl3", P::Solid, Some(1.71), None, None, AB::Neutral, Sol::Soluble, Some(215.0), None, "Harmful, Carcinogen", "Orange-yellow classic Werner octahedral complex.");
    cpx("cpx_nico4", "Nickel tetracarbonyl", "tetracarbonylnickel(0)", "[Ni(CO)4]", P::Liquid, Some(1.32), Some(-633.0), Some(313.4), AB::Neutral, Sol::Insoluble, Some(-19.0), Some(42.2), "Fatal, Flammable, Carcinogen", "Volatile Mond-process refining intermediate.");
    cpx("cpx_feco5", "Iron pentacarbonyl", "pentacarbonyliron(0)", "[Fe(CO)5]", P::Liquid, Some(1.46), Some(-774.0), Some(338.1), AB::Neutral, Sol::Insoluble, Some(-20.0), Some(103.0), "Fatal, Flammable", "Straw-yellow trigonal-bipyramidal metal carbonyl.");
    cpx("cpx_haucl4", "Chloroauric acid", "tetrachloroauric(III) acid", "HAuCl4", P::Solid, Some(3.90), None, None, AB::StrongAcid(1), Sol::Soluble, Some(30.0), None, "Corrosive, Harmful", "Orange-yellow solid formed by Au in aqua regia.");
    cpx("cpx_h2ptcl6", "Chloroplatinic acid", "hexachloroplatinic(IV) acid", "H2PtCl6", P::Solid, Some(2.43), None, None, AB::StrongAcid(2), Sol::Soluble, Some(60.0), None, "Toxic, Corrosive", "Red-brown solid formed by Pt in aqua regia.");
    cpx("cpx_cryolite", "Cryolite", "sodium hexafluoroaluminate", "Na3AlF6", P::Solid, Some(2.97), Some(-3316.9), Some(238.5), AB::Neutral, Sol::SlightlySoluble, Some(1012.0), None, "Toxic, Environmental", "Molten solvent for alumina in Hall-Heroult smelting.");
    cpx("cpx_fluorite", "Fluorite (mineral)", "calcium fluoride mineral, fluorspar", "CaF2", P::Solid, Some(3.18), Some(-1228.0), Some(68.5), AB::Neutral, Sol::Insoluble, Some(1418.0), Some(2533.0), "", "Cubic fluorescent mineral; Mohs hardness 4 reference.");
    cpx("cpx_hydroxyapatite", "Hydroxyapatite", "hydroxylapatite, bone mineral", "Ca5(PO4)3OH", P::Solid, Some(3.16), None, None, AB::WeakBase(1.68), Sol::Insoluble, Some(1670.0), None, "", "Primary inorganic mineral of tooth enamel and bone.");
    cpx("cpx_fluorapatite", "Fluorapatite", "apatite", "Ca5(PO4)3F", P::Solid, Some(3.20), None, None, AB::Neutral, Sol::Insoluble, Some(1650.0), None, "", "Acid-resistant enamel mineral; Mohs hardness 5.");
    cpx("cpx_orthoclase", "Potassium feldspar", "orthoclase, microcline", "KAlSi3O8", P::Solid, Some(2.56), None, None, AB::Neutral, Sol::Insoluble, Some(1250.0), None, "", "Common tectosilicate mineral; Mohs hardness 6.");
    cpx("cpx_chalcopyrite", "Chalcopyrite", "copper pyrite", "CuFeS2", P::Solid, Some(4.19), None, None, AB::Neutral, Sol::Insoluble, Some(950.0), None, "", "Brass-yellow mineral; world's principal copper ore.");
    cpx("cpx_nabh4", "Sodium borohydride", "sodium tetrahydridoborate", "NaBH4", P::Solid, Some(1.07), Some(-188.6), Some(101.3), AB::WeakBase(4.00), Sol::ReactsWithWater, Some(400.0), None, "Flammable, Toxic, Corrosive", "Mild selective hydride reducer for aldehydes/ketones.");
    cpx("cpx_lialh4", "Lithium aluminum hydride", "LAH, lithium tetrahydridoaluminate", "LiAlH4", P::Solid, Some(0.92), Some(-116.3), Some(78.7), AB::StrongBase(1), Sol::ReactsWithWater, Some(150.0), None, "Flammable, Corrosive", "Powerful pyrophoric reducer; reacts violently with H2O.");
    cpx("cpx_nabh3cn", "Sodium cyanoborohydride", "", "NaBH3CN", P::Solid, Some(1.20), None, None, AB::Neutral, Sol::Soluble, Some(240.0), None, "Flammable, Toxic, Corrosive", "Acid-tolerant mild reducer for reductive amination.");
    cpx("cpx_b2h6", "Diborane", "diborane(6)", "B2H6", P::Gas, None, Some(36.4), Some(232.1), AB::Neutral, Sol::ReactsWithWater, Some(-165.0), Some(-92.5), "Flammable, Fatal", "Pyrophoric 3-center 2-electron bridged boron hydride.");
    cpx("cpx_bh3", "Borane", "trihydridoboron", "BH3", P::Gas, None, None, None, AB::Neutral, Sol::ReactsWithWater, None, None, "Flammable, Toxic", "Reactive Lewis-acid monomer; used as THF/DMS adduct.");
    cpx("cpx_nh3bh3", "Ammonia borane", "borazane", "NH3BH3", P::Solid, Some(0.78), None, None, AB::Neutral, Sol::Soluble, Some(104.0), None, "Flammable, Irritant", "Hydrogen-storage adduct isoelectronic with ethane.");
    cpx("cpx_sih4", "Silane", "monosilane, silicon tetrahydride", "SiH4", P::Gas, None, Some(34.3), Some(204.6), AB::Neutral, Sol::ReactsWithWater, Some(-185.0), Some(-111.9), "Flammable, Toxic", "Pyrophoric gas for semiconductor silicon CVD.");
    cpx("cpx_ph3", "Phosphine", "phosphane, phosphorus trihydride", "PH3", P::Gas, None, Some(5.4), Some(210.2), AB::Neutral, Sol::GasLow, Some(-132.8), Some(-87.7), "Flammable, Fatal, Environmental", "Toxic gas with garlic-fish odor; n-type dopant.");
    cpx("cpx_ash3", "Arsine", "arsane, arsenic trihydride", "AsH3", P::Gas, None, Some(66.4), Some(222.8), AB::Neutral, Sol::GasLow, Some(-116.0), Some(-62.5), "Flammable, Fatal, Environmental", "Extremely toxic gas formed in the Marsh arsenic test.");
    cpx("cpx_bf3", "Boron trifluoride", "", "BF3", P::Gas, None, Some(-1136.0), Some(254.4), AB::Neutral, Sol::ReactsWithWater, Some(-126.8), Some(-100.3), "Fatal, Corrosive", "Trigonal-planar pungent Lewis acid gas.");
    cpx("cpx_bcl3", "Boron trichloride", "", "BCl3", P::Gas, None, Some(-403.0), Some(290.1), AB::Neutral, Sol::ReactsWithWater, Some(-107.3), Some(12.6), "Fatal, Corrosive", "Low-boiling strong Lewis acid; fumes in moist air.");
    cpx("cpx_al2cl6", "Dialuminum hexachloride", "aluminum chloride dimer", "Al2Cl6", P::Solid, Some(2.48), None, None, AB::Neutral, Sol::ReactsWithWater, Some(192.4), None, "Corrosive", "Chloride-bridged dimer present in melt and vapor.");
    cpx("cpx_sicl4", "Silicon tetrachloride", "tetrachlorosilane", "SiCl4", P::Liquid, Some(1.48), Some(-687.0), Some(239.7), AB::Neutral, Sol::ReactsWithWater, Some(-68.7), Some(57.6), "Corrosive, Toxic", "Fumes dense SiO2 + HCl mist in humid air.");
    cpx("cpx_ticl4", "Titanium tetrachloride", "tickle, titanium(IV) chloride", "TiCl4", P::Liquid, Some(1.73), Some(-804.2), Some(252.3), AB::Neutral, Sol::ReactsWithWater, Some(-24.1), Some(136.4), "Corrosive, Fatal", "Ziegler-Natta catalyst and Kroll-process intermediate.");
    cpx("cpx_pcl3", "Phosphorus trichloride", "", "PCl3", P::Liquid, Some(1.57), Some(-319.7), Some(217.1), AB::Neutral, Sol::ReactsWithWater, Some(-93.6), Some(76.1), "Fatal, Corrosive", "Hydrolyzes vigorously to H3PO3 + 3 HCl.");
    cpx("cpx_pcl5", "Phosphorus pentachloride", "", "PCl5", P::Solid, Some(2.10), Some(-443.5), Some(166.5), AB::Neutral, Sol::ReactsWithWater, Some(160.5), None, "Fatal, Corrosive", "Chlorinating reagent; dissociates to PCl3 + Cl2.");
    cpx("cpx_pocl3", "Phosphoryl chloride", "phosphorus oxychloride", "POCl3", P::Liquid, Some(1.65), Some(-597.1), Some(222.5), AB::Neutral, Sol::ReactsWithWater, Some(1.2), Some(105.8), "Fatal, Corrosive", "Vilsmeier-Haack and amide dehydration reagent.");
    cpx("cpx_socl2", "Thionyl chloride", "", "SOCl2", P::Liquid, Some(1.64), Some(-245.6), None, AB::Neutral, Sol::ReactsWithWater, Some(-104.5), Some(74.6), "Fatal, Corrosive", "Converts RCOOH -> RCOCl releasing SO2 + HCl gas.");
    cpx("cpx_so2cl2", "Sulfuryl chloride", "", "SO2Cl2", P::Liquid, Some(1.67), Some(-394.1), None, AB::Neutral, Sol::ReactsWithWater, Some(-54.1), Some(69.4), "Fatal, Corrosive", "Liquid source of Cl2; reacts violently with water.");
    cpx("cpx_sf6", "Sulfur hexafluoride", "", "SF6", P::Gas, None, Some(-1220.5), Some(291.5), AB::Neutral, Sol::GasLow, Some(-50.8), Some(-63.8), "", "Dense inert octahedral dielectric gas; sublimes.");
    cpx("cpx_if7", "Iodine heptafluoride", "", "IF7", P::Gas, None, None, None, AB::Neutral, Sol::ReactsWithWater, Some(4.8), Some(4.8), "Oxidizer, Fatal, Corrosive", "Pentagonal-bipyramidal aggressive fluorinating gas.");
    cpx("cpx_xef2", "Xenon difluoride", "", "XeF2", P::Solid, Some(4.32), Some(-162.8), Some(115.1), AB::Neutral, Sol::ReactsWithWater, Some(128.6), None, "Oxidizer, Corrosive, Toxic", "Linear noble-gas fluoride; selective fluorinator.");
    cpx("cpx_xef4", "Xenon tetrafluoride", "", "XeF4", P::Solid, Some(4.04), Some(-261.5), None, AB::Neutral, Sol::ReactsWithWater, Some(117.1), None, "Oxidizer, Corrosive, Toxic", "First binary noble-gas compound; square planar.");
    cpx("cpx_xef6", "Xenon hexafluoride", "", "XeF6", P::Solid, Some(3.56), None, None, AB::Neutral, Sol::ReactsWithWater, Some(49.5), Some(75.6), "Oxidizer, Corrosive, Toxic", "Fluxional Xe(VI) fluoride; hydrolyzes to XeO3 + HF.");
    cpx("cpx_cac2", "Calcium carbide", "calcium acetylide", "CaC2", P::Solid, Some(2.22), Some(-59.8), Some(70.0), AB::Neutral, Sol::ReactsWithWater, Some(2160.0), None, "Flammable, Corrosive", "Reacts with water producing acetylene gas (C2H2).");
    cpx("cpx_al4c3", "Aluminum carbide", "aluminium carbide", "Al4C3", P::Solid, Some(2.36), Some(-208.8), Some(89.0), AB::Neutral, Sol::ReactsWithWater, Some(2100.0), None, "Flammable, Irritant", "Hydrolyzes in water producing methane gas (CH4).");
    cpx("cpx_sic", "Silicon carbide", "carborundum, moissanite", "SiC", P::Solid, Some(3.21), Some(-73.2), Some(16.5), AB::Neutral, Sol::Insoluble, None, None, "", "Ultra-hard covalent ceramic and power semiconductor.");
    cpx("cpx_wc", "Tungsten carbide", "widia", "WC", P::Solid, Some(15.63), Some(-40.0), Some(32.4), AB::Neutral, Sol::Insoluble, Some(2785.0), Some(6000.0), "", "Extremely dense, hard interstitial cutting-tool carbide.");
    cpx("cpx_tic", "Titanium carbide", "khamrabaevite", "TiC", P::Solid, Some(4.93), Some(-184.5), Some(24.2), AB::Neutral, Sol::Insoluble, Some(3160.0), Some(4820.0), "Flammable", "Refractory black metallic ceramic coating.");
    cpx("cpx_bn", "Boron nitride", "white graphite, h-BN", "BN", P::Solid, Some(2.10), Some(-254.4), Some(14.8), AB::Neutral, Sol::Insoluble, Some(2973.0), None, "", "Isoelectronic with carbon; electrically insulating lubricant.");
    cpx("cpx_si3n4", "Silicon nitride", "nierite", "Si3N4", P::Solid, Some(3.17), Some(-743.5), Some(101.3), AB::Neutral, Sol::Insoluble, Some(1900.0), None, "", "High-strength thermal-shock-resistant ceramic.");
    cpx("cpx_li3n", "Lithium nitride", "", "Li3N", P::Solid, Some(1.27), Some(-164.6), Some(62.6), AB::StrongBase(3), Sol::ReactsWithWater, Some(813.0), None, "Flammable, Corrosive", "Red-pink fast Li+ conductor; yields NH3 + LiOH in H2O.");
    cpx("cpx_mg3n2", "Magnesium nitride", "", "Mg3N2", P::Solid, Some(2.71), Some(-461.1), Some(87.9), AB::StrongBase(3), Sol::ReactsWithWater, None, None, "Flammable, Corrosive", "Green-yellow solid formed burning Mg in N2; gives NH3.");
    cpx("cpx_cocl2_phosgene", "Phosgene", "carbonyl dichloride", "COCl2", P::Gas, None, Some(-219.1), Some(283.5), AB::Neutral, Sol::ReactsWithWater, Some(-118.0), Some(8.3), "Fatal, Corrosive", "Extremely toxic polycarbonate precursor gas.");
    cpx("cpx_cscl2", "Thiophosgene", "thiocarbonyl dichloride", "CSCl2", P::Liquid, Some(1.50), None, None, AB::Neutral, Sol::ReactsWithWater, None, Some(73.5), "Fatal, Corrosive", "Red foul-smelling liquid forming isothiocyanates.");
    cpx("cpx_ncl3", "Nitrogen trichloride", "trichloramine", "NCl3", P::Liquid, Some(1.65), None, None, AB::Neutral, Sol::ReactsWithWater, Some(-40.0), Some(71.0), "Explosive, Oxidizer, Toxic", "Shock-sensitive yellow oily liquid.");
    cpx("cpx_brf3", "Bromine trifluoride", "", "BrF3", P::Liquid, Some(2.80), Some(-300.8), Some(178.2), AB::Neutral, Sol::ReactsWithWater, Some(8.8), Some(125.7), "Oxidizer, Fatal, Corrosive", "T-shaped interhalogen; explodes on contact with water.");
    cpx("cpx_clf3", "Chlorine trifluoride", "", "ClF3", P::Gas, None, Some(-163.2), Some(281.6), AB::Neutral, Sol::ReactsWithWater, Some(-76.3), Some(11.8), "Oxidizer, Fatal, Corrosive", "Hypergolic extreme fluorinating gas.");
    cpx("cpx_icl", "Iodine monochloride", "Wijs reagent solute", "ICl", P::Solid, Some(3.24), None, None, AB::Neutral, Sol::ReactsWithWater, Some(27.2), Some(97.4), "Corrosive, Oxidizer", "Red-brown low-melting electrophilic iodinating agent.");

    v
}
