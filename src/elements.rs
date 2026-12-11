//! Complete 118-element IUPAC periodic table reference database (Z = 1 through Z = 118).
//!
//! Conventions:
//! - Standard atomic weights follow IUPAC conventional values (longest-lived isotope mass number
//!   for radioactive elements without a stable terrestrial isotopic composition).
//! - Lanthanides (`Z = 57..=71`) sit at `period: 6, group: None`.
//! - Actinides (`Z = 89..=103`) sit at `period: 7, group: None`.
//! - All other 88 elements occupy unique `(period, group)` slots across periods `1..=7` and
//!   groups `1..=18`.
//! - All text fields use plain ASCII so fonts never render missing superscript/symbol glyphs.
//! - Unmeasured properties (notably bulk properties of superheavy elements) are left as `None`.

use crate::types::Phase;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementCategory {
    AlkaliMetal,
    AlkalineEarth,
    TransitionMetal,
    PostTransition,
    Metalloid,
    ReactiveNonmetal,
    Halogen,
    NobleGas,
    Lanthanide,
    Actinide,
}

impl ElementCategory {
    pub const ALL: &'static [ElementCategory] = &[
        Self::AlkaliMetal,
        Self::AlkalineEarth,
        Self::TransitionMetal,
        Self::PostTransition,
        Self::Metalloid,
        Self::ReactiveNonmetal,
        Self::Halogen,
        Self::NobleGas,
        Self::Lanthanide,
        Self::Actinide,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AlkaliMetal => "Alkali Metals",
            Self::AlkalineEarth => "Alkaline Earth Metals",
            Self::TransitionMetal => "Transition Metals",
            Self::PostTransition => "Post-Transition Metals",
            Self::Metalloid => "Metalloids",
            Self::ReactiveNonmetal => "Reactive Nonmetals",
            Self::Halogen => "Halogens",
            Self::NobleGas => "Noble Gases",
            Self::Lanthanide => "Lanthanides",
            Self::Actinide => "Actinides",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::AlkaliMetal => "Alkali",
            Self::AlkalineEarth => "Alk. Earth",
            Self::TransitionMetal => "Transition",
            Self::PostTransition => "Post-Trans.",
            Self::Metalloid => "Metalloid",
            Self::ReactiveNonmetal => "Nonmetal",
            Self::Halogen => "Halogen",
            Self::NobleGas => "Noble Gas",
            Self::Lanthanide => "Lanthanide",
            Self::Actinide => "Actinide",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Element {
    pub number: u8,
    pub symbol: &'static str,
    pub name: &'static str,
    pub atomic_mass: f64,
    pub group: Option<u8>,
    pub period: u8,
    pub block: char,
    pub category: ElementCategory,
    pub phase_stp: Phase,
    pub electron_config: &'static str,
    /// Pauling scale electronegativity (`None` where undefined or unmeasured).
    pub electronegativity: Option<f64>,
    /// Calculated atomic radius in pm (Clementi-Raimondi-Reinhardt; `None` where untabulated).
    pub atomic_radius_pm: Option<u16>,
    /// First molar ionization energy in kJ/mol (experimental; `None` where unmeasured).
    pub ionization_kj: Option<f64>,
    /// Normal melting point (or triple/sublimation reference when `>= boiling_k`) in K.
    pub melting_k: Option<f64>,
    /// Normal boiling (or 1 atm sublimation) point in K.
    pub boiling_k: Option<f64>,
    /// Density in g/cm^3 near STP (0 C / 1 atm for gases, ~298 K for solids and liquids).
    pub density: Option<f64>,
    pub oxidation_states: &'static str,
    pub discovery: &'static str,
    pub summary: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn el(
    number: u8,
    symbol: &'static str,
    name: &'static str,
    atomic_mass: f64,
    group: Option<u8>,
    period: u8,
    block: char,
    category: ElementCategory,
    phase_stp: Phase,
    electron_config: &'static str,
    electronegativity: Option<f64>,
    atomic_radius_pm: Option<u16>,
    ionization_kj: Option<f64>,
    melting_k: Option<f64>,
    boiling_k: Option<f64>,
    density: Option<f64>,
    oxidation_states: &'static str,
    discovery: &'static str,
    summary: &'static str,
) -> Element {
    Element {
        number,
        symbol,
        name,
        atomic_mass,
        group,
        period,
        block,
        category,
        phase_stp,
        electron_config,
        electronegativity,
        atomic_radius_pm,
        ionization_kj,
        melting_k,
        boiling_k,
        density,
        oxidation_states,
        discovery,
        summary,
    }
}

use ElementCategory::{
    Actinide as Ac, AlkaliMetal as Ak, AlkalineEarth as Ae, Halogen as Ha, Lanthanide as La,
    Metalloid as Mt, NobleGas as Ng, PostTransition as Pt, ReactiveNonmetal as Nm,
    TransitionMetal as Tm,
};
use Phase::{Gas as G, Liquid as L, Solid as S, Unknown as U};

/// All 118 chemical elements ordered strictly by atomic number `Z = 1..=118`.
pub const ELEMENTS: [Element; 118] = [
    // Period 1
    el(1, "H", "Hydrogen", 1.008, Some(1), 1, 's', Nm, G, "1s1", Some(2.20), Some(53), Some(1312.0), Some(13.99), Some(20.271), Some(0.00008988), "-1, +1", "1766, Henry Cavendish", "Lightest and most abundant cosmic element; forms diatomic H2 gas, water, and most organic compounds."),
    el(2, "He", "Helium", 4.002602, Some(18), 1, 's', Ng, G, "1s2", None, Some(31), Some(2372.3), None, Some(4.222), Some(0.0001786), "0", "1868, Janssen & Lockyer", "Inert monatomic noble gas with the lowest boiling point of any element; remains liquid to 0 K at 1 atm."),
    // Period 2
    el(3, "Li", "Lithium", 6.94, Some(1), 2, 's', Ak, S, "[He] 2s1", Some(0.98), Some(167), Some(520.2), Some(453.65), Some(1603.0), Some(0.534), "+1", "1817, Johan August Arfwedson", "Least dense solid element and soft alkali metal essential to rechargeable batteries and ceramics."),
    el(4, "Be", "Beryllium", 9.0121831, Some(2), 2, 's', Ae, S, "[He] 2s2", Some(1.57), Some(112), Some(899.5), Some(1560.0), Some(2742.0), Some(1.85), "+2", "1798, Louis Nicolas Vauquelin", "Stiff, lightweight alkaline earth metal transparent to X-rays; its dust and salts are highly toxic."),
    el(5, "B", "Boron", 10.81, Some(13), 2, 'p', Mt, S, "[He] 2s2 2p1", Some(2.04), Some(87), Some(800.6), Some(2349.0), Some(4200.0), Some(2.34), "+3", "1808, Gay-Lussac, Thenard & Davy", "Hard refractory metalloid forming borosilicate glass, strong covalent networks, and neutron absorbers."),
    el(6, "C", "Carbon", 12.011, Some(14), 2, 'p', Nm, S, "[He] 2s2 2p2", Some(2.55), Some(67), Some(1086.5), Some(3915.0), Some(3915.0), Some(2.267), "-4, -3, -2, -1, 0, +1, +2, +3, +4", "Ancient", "Tetravalent backbone of organic chemistry; graphite (reference form) sublimes near 3915 K at 1 atm."),
    el(7, "N", "Nitrogen", 14.007, Some(15), 2, 'p', Nm, G, "[He] 2s2 2p3", Some(3.04), Some(56), Some(1402.3), Some(63.15), Some(77.355), Some(0.0012506), "-3, -2, -1, +1, +2, +3, +4, +5", "1772, Daniel Rutherford", "Colorless diatomic gas making up 78% of dry air; triple-bonded N2 is fixed into ammonia and amino acids."),
    el(8, "O", "Oxygen", 15.999, Some(16), 2, 'p', Nm, G, "[He] 2s2 2p4", Some(3.44), Some(48), Some(1313.9), Some(54.36), Some(90.188), Some(0.001429), "-2, -1, +1, +2", "1774, Priestley & Scheele", "Strongly oxidizing reactive nonmetal essential to aerobic respiration, combustion, water, and silicate rocks."),
    el(9, "F", "Fluorine", 18.998403162, Some(17), 2, 'p', Ha, G, "[He] 2s2 2p5", Some(3.98), Some(42), Some(1681.0), Some(53.48), Some(85.03), Some(0.001696), "-1", "1886, Henri Moissan", "Most electronegative and reactive chemical element; pale yellow corrosive diatomic gas used in fluoropolymers."),
    el(10, "Ne", "Neon", 20.1797, Some(18), 2, 'p', Ng, G, "[He] 2s2 2p6", None, Some(38), Some(2080.7), Some(24.56), Some(27.104), Some(0.0009002), "0", "1898, Ramsay & Travers", "Chemically inert noble gas that emits vivid reddish-orange light in high-voltage discharge tubes."),
    // Period 3
    el(11, "Na", "Sodium", 22.98976928, Some(1), 3, 's', Ak, S, "[Ne] 3s1", Some(0.93), Some(190), Some(495.8), Some(370.944), Some(1156.09), Some(0.968), "-1, +1", "1807, Humphry Davy", "Soft silvery alkali metal that reacts vigorously with water to yield NaOH and H2 gas."),
    el(12, "Mg", "Magnesium", 24.305, Some(2), 3, 's', Ae, S, "[Ne] 3s2", Some(1.31), Some(145), Some(737.7), Some(923.0), Some(1363.0), Some(1.738), "+1, +2", "1755, Joseph Black", "Light structural alkaline earth metal that burns with a brilliant white flame; central ion in chlorophyll."),
    el(13, "Al", "Aluminium", 26.9815384, Some(13), 3, 'p', Pt, S, "[Ne] 3s2 3p1", Some(1.61), Some(118), Some(577.5), Some(933.47), Some(2743.0), Some(2.70), "+1, +3", "1825, Hans Christian Oersted", "Most abundant crustal metal; lightweight, amphoteric, and protected from corrosion by a thin Al2O3 film."),
    el(14, "Si", "Silicon", 28.085, Some(14), 3, 'p', Mt, S, "[Ne] 3s2 3p2", Some(1.90), Some(111), Some(786.5), Some(1687.0), Some(3538.0), Some(2.329), "-4, -3, -2, -1, +1, +2, +3, +4", "1824, Jons Jacob Berzelius", "Crystalline semiconductor metalloid underlying microelectronics, photovoltaics, quartz, and silicate minerals."),
    el(15, "P", "Phosphorus", 30.973761998, Some(15), 3, 'p', Nm, S, "[Ne] 3s2 3p3", Some(2.19), Some(98), Some(1011.8), Some(317.3), Some(553.7), Some(1.823), "-3, -2, -1, +1, +2, +3, +4, +5", "1669, Hennig Brand", "Multivalent nonmetal (white P4 properties listed) vital to DNA, ATP, membranes, and phosphate fertilizers."),
    el(16, "S", "Sulfur", 32.06, Some(16), 3, 'p', Nm, S, "[Ne] 3s2 3p4", Some(2.58), Some(88), Some(999.6), Some(388.36), Some(717.8), Some(2.07), "-2, -1, +1, +2, +3, +4, +5, +6", "Ancient", "Bright yellow crystalline nonmetal forming S8 rings; feedstock for sulfuric acid, vulcanization, and proteins."),
    el(17, "Cl", "Chlorine", 35.45, Some(17), 3, 'p', Ha, G, "[Ne] 3s2 3p5", Some(3.16), Some(79), Some(1251.2), Some(171.6), Some(239.11), Some(0.0032), "-1, +1, +3, +4, +5, +6, +7", "1774, Carl Wilhelm Scheele", "Yellow-green oxidizing halogen gas widely used for water disinfection, PVC production, and industrial salts."),
    el(18, "Ar", "Argon", 39.948, Some(18), 3, 'p', Ng, G, "[Ne] 3s2 3p6", None, Some(71), Some(1520.6), Some(83.81), Some(87.302), Some(0.001784), "0", "1894, Rayleigh & Ramsay", "Third most abundant gas in Earth's atmosphere (~0.93%); used as an inert blanket for welding and synthesis."),
    // Period 4
    el(19, "K", "Potassium", 39.0983, Some(1), 4, 's', Ak, S, "[Ar] 4s1", Some(0.82), Some(243), Some(418.8), Some(336.7), Some(1032.0), Some(0.862), "-1, +1", "1807, Humphry Davy", "Highly reactive soft alkali metal that ignites hydrogen on contact with water; crucial electrolyte in biology."),
    el(20, "Ca", "Calcium", 40.078, Some(2), 4, 's', Ae, S, "[Ar] 4s2", Some(1.00), Some(194), Some(589.8), Some(1115.0), Some(1757.0), Some(1.55), "+1, +2", "1808, Humphry Davy", "Reactive alkaline earth metal abundant in limestone, cement, bones, shells, and cellular signaling pathways."),
    el(21, "Sc", "Scandium", 44.955907, Some(3), 4, 'd', Tm, S, "[Ar] 3d1 4s2", Some(1.36), Some(184), Some(633.1), Some(1814.0), Some(3109.0), Some(2.985), "+1, +2, +3", "1879, Lars Fredrik Nilson", "Light silvery d-block metal used in high-strength aluminium-scandium aerospace alloys and halide lamps."),
    el(22, "Ti", "Titanium", 47.867, Some(4), 4, 'd', Tm, S, "[Ar] 3d2 4s2", Some(1.54), Some(176), Some(658.8), Some(1941.0), Some(3560.0), Some(4.506), "-2, -1, +1, +2, +3, +4", "1791, William Gregor", "Strong, low-density, corrosion-resistant transition metal used in implants, aircraft, and TiO2 white pigment."),
    el(23, "V", "Vanadium", 50.9415, Some(5), 4, 'd', Tm, S, "[Ar] 3d3 4s2", Some(1.63), Some(171), Some(650.9), Some(2183.0), Some(3680.0), Some(6.11), "-3, -1, +1, +2, +3, +4, +5", "1801, Andres Manuel del Rio", "Hard malleable metal that strengthens tool steels and displays vivid colors across +2 to +5 aqueous states."),
    el(24, "Cr", "Chromium", 51.9961, Some(6), 4, 'd', Tm, S, "[Ar] 3d5 4s1", Some(1.66), Some(166), Some(652.9), Some(2180.0), Some(2944.0), Some(7.19), "-4, -2, -1, +1, +2, +3, +4, +5, +6", "1797, Louis Nicolas Vauquelin", "Lustrous hard metal giving stainless steel its corrosion resistance; forms strongly colored oxides and salts."),
    el(25, "Mn", "Manganese", 54.938043, Some(7), 4, 'd', Tm, S, "[Ar] 3d5 4s2", Some(1.55), Some(161), Some(717.3), Some(1519.0), Some(2334.0), Some(7.21), "-3, -2, -1, +1, +2, +3, +4, +5, +6, +7", "1774, Johan Gottlieb Gahn", "Essential steelmaking deoxidizer and alloyant with rich redox chemistry from Mn2+ to permanganate MnO4-."),
    el(26, "Fe", "Iron", 55.845, Some(8), 4, 'd', Tm, S, "[Ar] 3d6 4s2", Some(1.83), Some(156), Some(762.5), Some(1811.0), Some(3134.0), Some(7.874), "-4, -2, -1, +1, +2, +3, +4, +5, +6, +7", "Ancient", "Ferromagnetic transition metal forming Earth's core, structural steels, catalysts, and oxygen-binding hemoglobin."),
    el(27, "Co", "Cobalt", 58.933194, Some(9), 4, 'd', Tm, S, "[Ar] 3d7 4s2", Some(1.88), Some(152), Some(760.4), Some(1768.0), Some(3200.0), Some(8.90), "-3, -1, +1, +2, +3, +4, +5", "1735, Georg Brandt", "Hard ferromagnetic metal used in superalloys, lithium-ion cathodes, blue glass pigments, and vitamin B12."),
    el(28, "Ni", "Nickel", 58.6934, Some(10), 4, 'd', Tm, S, "[Ar] 3d8 4s2", Some(1.91), Some(149), Some(737.1), Some(1728.0), Some(3003.0), Some(8.908), "-2, -1, +1, +2, +3, +4", "1751, Axel Fredrik Cronstedt", "Corrosion-resistant ferromagnetic metal central to stainless steels, superalloys, coins, and hydrogenation catalysis."),
    el(29, "Cu", "Copper", 63.546, Some(11), 4, 'd', Tm, S, "[Ar] 3d10 4s1", Some(1.90), Some(145), Some(745.5), Some(1357.77), Some(2835.0), Some(8.96), "-2, +1, +2, +3, +4", "Ancient", "Reddish ductile coinage metal with exceptional electrical and thermal conductivity; forms blue Cu2+(aq) ions."),
    el(30, "Zn", "Zinc", 65.38, Some(12), 4, 'd', Tm, S, "[Ar] 3d10 4s2", Some(1.65), Some(142), Some(906.4), Some(692.68), Some(1180.0), Some(7.14), "-2, +1, +2", "Ancient (isolated 1746, Marggraf)", "Bluish-white metal used to galvanize steel, cast brass alloys, build alkaline batteries, and power enzymes."),
    el(31, "Ga", "Gallium", 69.723, Some(13), 4, 'p', Pt, S, "[Ar] 3d10 4s2 4p1", Some(1.81), Some(136), Some(578.8), Some(302.9146), Some(2673.0), Some(5.91), "-5, -4, -2, -1, +1, +2, +3", "1875, Lecoq de Boisbaudran", "Low-melting silvery metal that liquefies just above room temperature (29.8 C); key to GaAs and GaN LEDs."),
    el(32, "Ge", "Germanium", 72.630, Some(14), 4, 'p', Mt, S, "[Ar] 3d10 4s2 4p2", Some(2.01), Some(125), Some(762.0), Some(1211.40), Some(3106.0), Some(5.323), "-4, -3, -2, -1, +1, +2, +3, +4", "1886, Clemens Winkler", "Grayish-white semiconductor metalloid used in fiber-optic cores, infrared lenses, and SiGe high-speed chips."),
    el(33, "As", "Arsenic", 74.921595, Some(15), 4, 'p', Mt, S, "[Ar] 3d10 4s2 4p3", Some(2.18), Some(114), Some(947.0), Some(1090.0), Some(887.0), Some(5.727), "-3, -2, -1, +1, +2, +3, +5", "Ancient (isolated ~1250, Albertus Magnus)", "Toxic metalloid used in GaAs semiconductors and lead alloys; gray As sublimes at 887 K under 1 atm."),
    el(34, "Se", "Selenium", 78.971, Some(16), 4, 'p', Nm, S, "[Ar] 3d10 4s2 4p4", Some(2.55), Some(103), Some(941.0), Some(494.0), Some(958.0), Some(4.81), "-2, -1, +1, +2, +4, +6", "1817, Berzelius & Gahn", "Photoconductive chalcogen nonmetal used in glass decolorizing, solar cells, and essential antioxidant enzymes."),
    el(35, "Br", "Bromine", 79.904, Some(17), 4, 'p', Ha, L, "[Ar] 3d10 4s2 4p5", Some(2.96), Some(94), Some(1139.9), Some(265.8), Some(332.0), Some(3.1028), "-1, +1, +3, +4, +5", "1826, Balard & Lowig", "Only nonmetallic element that is liquid at room temperature; dense fuming red-brown diatomic halogen."),
    el(36, "Kr", "Krypton", 83.798, Some(18), 4, 'p', Ng, G, "[Ar] 3d10 4s2 4p6", Some(3.00), Some(88), Some(1350.8), Some(115.78), Some(119.93), Some(0.003749), "0, +1, +2", "1898, Ramsay & Travers", "Trace noble gas used in high-intensity flash lamps, excimer lasers, and thermally insulating window panes."),
    // Period 5
    el(37, "Rb", "Rubidium", 85.4678, Some(1), 5, 's', Ak, S, "[Kr] 5s1", Some(0.82), Some(265), Some(403.0), Some(312.45), Some(961.0), Some(1.532), "-1, +1", "1861, Bunsen & Kirchhoff", "Very soft, pyrophoric alkali metal with deep red emission lines; widely used in atomic clocks and laser cooling."),
    el(38, "Sr", "Strontium", 87.62, Some(2), 5, 's', Ae, S, "[Kr] 5s2", Some(0.95), Some(219), Some(549.5), Some(1050.0), Some(1650.0), Some(2.64), "+1, +2", "1790, Crawford & Cruickshank", "Soft alkaline earth metal imparting a brilliant crimson flame to flares and fireworks; used in ferrite magnets."),
    el(39, "Y", "Yttrium", 88.905838, Some(3), 5, 'd', Tm, S, "[Kr] 4d1 5s2", Some(1.22), Some(212), Some(600.0), Some(1799.0), Some(3203.0), Some(4.472), "+1, +2, +3", "1794, Johan Gadolin", "Rare-earth transition metal used in YAG lasers, white LED phosphors, zirconia ceramics, and YBCO superconductors."),
    el(40, "Zr", "Zirconium", 91.224, Some(4), 5, 'd', Tm, S, "[Kr] 4d2 5s2", Some(1.33), Some(206), Some(640.1), Some(2128.0), Some(4650.0), Some(6.52), "-2, +1, +2, +3, +4", "1789, Martin Heinrich Klaproth", "Corrosion-resistant metal with very low neutron absorption, favored for nuclear fuel cladding and zirconia ceramics."),
    el(41, "Nb", "Niobium", 92.90637, Some(5), 5, 'd', Tm, S, "[Kr] 4d4 5s1", Some(1.60), Some(198), Some(652.1), Some(2750.0), Some(5017.0), Some(8.57), "-3, -1, +1, +2, +3, +4, +5", "1801, Charles Hatchett", "Ductile refractory metal used in superconducting MRI magnets (NbTi, Nb3Sn) and microalloyed structural steels."),
    el(42, "Mo", "Molybdenum", 95.95, Some(6), 5, 'd', Tm, S, "[Kr] 4d5 5s1", Some(2.16), Some(190), Some(684.3), Some(2896.0), Some(4912.0), Some(10.28), "-4, -2, -1, +1, +2, +3, +4, +5, +6", "1778, Carl Wilhelm Scheele", "High-melting transition metal strengthening heat-resistant steels and forming the active center of nitrogenase."),
    el(43, "Tc", "Technetium", 98.0, Some(7), 5, 'd', Tm, S, "[Kr] 4d5 5s2", Some(1.90), Some(183), Some(702.0), Some(2430.0), Some(4538.0), Some(11.0), "-3, -1, +1, +2, +3, +4, +5, +6, +7", "1937, Perrier & Segre", "Lightest element with no stable isotopes; metastable Tc-99m is the workhorse tracer of nuclear medicine imaging."),
    el(44, "Ru", "Ruthenium", 101.07, Some(8), 5, 'd', Tm, S, "[Kr] 4d7 5s1", Some(2.20), Some(178), Some(710.2), Some(2607.0), Some(4423.0), Some(12.45), "-4, -2, +1, +2, +3, +4, +5, +6, +7, +8", "1844, Karl Ernst Claus", "Hard platinum-group metal used in chip resistors, wear-resistant contacts, and olefin metathesis catalysts."),
    el(45, "Rh", "Rhodium", 102.90549, Some(9), 5, 'd', Tm, S, "[Kr] 4d8 5s1", Some(2.28), Some(173), Some(719.7), Some(2237.0), Some(3968.0), Some(12.41), "-3, -1, +1, +2, +3, +4, +5, +6", "1803, William Hyde Wollaston", "Rare, highly reflective noble metal prized for three-way automotive catalytic converters and organic catalysis."),
    el(46, "Pd", "Palladium", 106.42, Some(10), 5, 'd', Tm, S, "[Kr] 4d10", Some(2.20), Some(169), Some(804.4), Some(1828.05), Some(3236.0), Some(12.023), "0, +1, +2, +3, +4", "1803, William Hyde Wollaston", "Silvery platinum-group metal that absorbs hundreds of times its volume of H2; vital to cross-coupling catalysis."),
    el(47, "Ag", "Silver", 107.8682, Some(11), 5, 'd', Tm, S, "[Kr] 4d10 5s1", Some(1.93), Some(165), Some(731.0), Some(1234.93), Some(2435.0), Some(10.49), "-2, -1, +1, +2, +3", "Ancient", "Metal with the highest electrical conductivity, thermal conductivity, and visible reflectivity of any element."),
    el(48, "Cd", "Cadmium", 112.414, Some(12), 5, 'd', Tm, S, "[Kr] 4d10 5s2", Some(1.69), Some(161), Some(867.8), Some(594.22), Some(1040.0), Some(8.65), "-2, +1, +2", "1817, Stromeyer & Hermann", "Soft toxic bluish metal used in CdTe thin-film solar cells, neutron control rods, and specialty pigments."),
    el(49, "In", "Indium", 114.818, Some(13), 5, 'p', Pt, S, "[Kr] 4d10 5s2 5p1", Some(1.78), Some(156), Some(558.3), Some(429.7485), Some(2345.0), Some(7.31), "-5, -2, -1, +1, +2, +3", "1863, Reich & Richter", "Very soft, malleable post-transition metal essential to transparent conductive ITO coatings on touchscreens."),
    el(50, "Sn", "Tin", 118.710, Some(14), 5, 'p', Pt, S, "[Kr] 4d10 5s2 5p2", Some(1.96), Some(145), Some(708.6), Some(505.08), Some(2875.0), Some(7.265), "-4, -3, -2, -1, +1, +2, +3, +4", "Ancient", "Malleable silvery metal (white beta-Sn listed) used in lead-free electronics solder, bronze, and tinplate."),
    el(51, "Sb", "Antimony", 121.760, Some(15), 5, 'p', Mt, S, "[Kr] 4d10 5s2 5p3", Some(2.05), Some(133), Some(834.0), Some(903.78), Some(1908.0), Some(6.697), "-3, -2, -1, +1, +2, +3, +4, +5", "Ancient", "Lustrous brittle metalloid used in flame-retardant trioxide synergists, lead-acid battery grids, and diodes."),
    el(52, "Te", "Tellurium", 127.60, Some(16), 5, 'p', Mt, S, "[Kr] 4d10 5s2 5p4", Some(2.10), Some(123), Some(869.3), Some(722.66), Some(1261.0), Some(6.24), "-2, -1, +1, +2, +3, +4, +5, +6", "1782, Franz-Joseph Muller von Reichenstein", "Rare silvery-white semiconductor metalloid used in CdTe photovoltaics and Bi2Te3 thermoelectric coolers."),
    el(53, "I", "Iodine", 126.90447, Some(17), 5, 'p', Ha, S, "[Kr] 4d10 5s2 5p5", Some(2.66), Some(115), Some(1008.4), Some(386.85), Some(457.4), Some(4.933), "-1, +1, +3, +4, +5, +6, +7", "1811, Bernard Courtois", "Lustrous violet-black halogen solid releasing purple vapor when warmed; essential trace element for thyroid hormones."),
    el(54, "Xe", "Xenon", 131.293, Some(18), 5, 'p', Ng, G, "[Kr] 4d10 5s2 5p6", Some(2.60), Some(108), Some(1170.4), Some(161.40), Some(165.051), Some(0.005894), "0, +1, +2, +4, +6, +8", "1898, Ramsay & Travers", "Dense noble gas used in spacecraft ion thrusters, arc lamps, and anesthesia; forms stable fluorides and oxides."),
    // Period 6 (groups 1-2)
    el(55, "Cs", "Caesium", 132.90545196, Some(1), 6, 's', Ak, S, "[Xe] 6s1", Some(0.79), Some(298), Some(375.7), Some(301.7), Some(944.0), Some(1.93), "-1, +1", "1860, Bunsen & Kirchhoff", "Pale gold alkali metal melting at 28.5 C; its hyperfine transition defines the SI second."),
    el(56, "Ba", "Barium", 137.327, Some(2), 6, 's', Ae, S, "[Xe] 6s2", Some(0.89), Some(253), Some(502.9), Some(1000.0), Some(2118.0), Some(3.51), "+1, +2", "1808, Humphry Davy", "Dense reactive alkaline earth metal; insoluble BaSO4 serves as X-ray contrast media and drilling mud."),
    // Lanthanides (Z = 57..=71, period 6, group None)
    el(57, "La", "Lanthanum", 138.90547, None, 6, 'f', La, S, "[Xe] 5d1 6s2", Some(1.10), None, Some(538.1), Some(1193.0), Some(3737.0), Some(6.162), "+1, +2, +3", "1839, Carl Gustaf Mosander", "Ductile silvery lanthanide prototype used in high-refractive camera glass, cracking catalysts, and NiMH anodes."),
    el(58, "Ce", "Cerium", 140.116, None, 6, 'f', La, S, "[Xe] 4f1 5d1 6s2", Some(1.12), None, Some(534.4), Some(1068.0), Some(3716.0), Some(6.77), "+2, +3, +4", "1803, Berzelius, Hisinger & Klaproth", "Most abundant rare-earth element; sparks readily in ferrocerium flints and buffers oxygen in catalytic converters."),
    el(59, "Pr", "Praseodymium", 140.90766, None, 6, 'f', La, S, "[Xe] 4f3 6s2", Some(1.13), Some(247), Some(527.0), Some(1208.0), Some(3403.0), Some(6.77), "+2, +3, +4, +5", "1885, Carl Auer von Welsbach", "Soft lanthanide alloyed with magnesium in aircraft engines and used to tint glassblowers' protective yellow-green glass."),
    el(60, "Nd", "Neodymium", 144.242, None, 6, 'f', La, S, "[Xe] 4f4 6s2", Some(1.14), Some(206), Some(533.1), Some(1297.0), Some(3347.0), Some(7.01), "+2, +3, +4", "1885, Carl Auer von Welsbach", "Rare-earth metal powering the strongest commercial permanent magnets (Nd2Fe14B) and Nd:YAG solid-state lasers."),
    el(61, "Pm", "Promethium", 145.0, None, 6, 'f', La, S, "[Xe] 4f5 6s2", Some(1.13), Some(205), Some(540.0), Some(1315.0), Some(3273.0), Some(7.26), "+2, +3", "1945, Marinsky, Glendenin & Coryell", "Only radioactive lanthanide with no stable isotopes; beta-emitting Pm-147 powers niche luminous gauges and batteries."),
    el(62, "Sm", "Samarium", 150.36, None, 6, 'f', La, S, "[Xe] 4f6 6s2", Some(1.17), Some(238), Some(544.5), Some(1345.0), Some(2173.0), Some(7.52), "+1, +2, +3", "1879, Lecoq de Boisbaudran", "Moderately hard lanthanide forming high-temperature SmCo5 permanent magnets and strong thermal-neutron absorbers."),
    el(63, "Eu", "Europium", 151.964, None, 6, 'f', La, S, "[Xe] 4f7 6s2", Some(1.20), Some(231), Some(547.1), Some(1099.0), Some(1802.0), Some(5.244), "+2, +3", "1901, Eugene-Anatole Demarcay", "Most reactive and least dense lanthanide; emits sharp red (Eu3+) and blue (Eu2+) fluorescence in LEDs and anti-counterfeit inks."),
    el(64, "Gd", "Gadolinium", 157.25, None, 6, 'f', La, S, "[Xe] 4f7 5d1 6s2", Some(1.20), Some(233), Some(593.4), Some(1585.0), Some(3273.0), Some(7.90), "+1, +2, +3", "1880, Jean Charles Galissard de Marignac", "Strongly paramagnetic lanthanide with seven unpaired 4f electrons; chelated complexes serve as MRI contrast agents."),
    el(65, "Tb", "Terbium", 158.925354, None, 6, 'f', La, S, "[Xe] 4f9 6s2", Some(1.10), Some(225), Some(565.8), Some(1629.0), Some(3396.0), Some(8.23), "+1, +2, +3, +4", "1843, Carl Gustaf Mosander", "Silvery malleable rare-earth metal yielding bright green phosphors and magnetostrictive Terfenol-D actuators."),
    el(66, "Dy", "Dysprosium", 162.500, None, 6, 'f', La, S, "[Xe] 4f10 6s2", Some(1.22), Some(228), Some(573.0), Some(1680.0), Some(2840.0), Some(8.540), "+1, +2, +3, +4", "1886, Lecoq de Boisbaudran", "High-magnetic-susceptibility lanthanide added to Nd-Fe-B motors so they resist demagnetization at high temperature."),
    el(67, "Ho", "Holmium", 164.930329, None, 6, 'f', La, S, "[Xe] 4f11 6s2", Some(1.23), Some(226), Some(581.0), Some(1734.0), Some(2873.0), Some(8.79), "+2, +3", "1878, Delafontaine, Soret & Cleve", "Possesses the highest magnetic moment of any naturally occurring element; used in pole pieces and surgical lasers."),
    el(68, "Er", "Erbium", 167.259, None, 6, 'f', La, S, "[Xe] 4f12 6s2", Some(1.24), Some(226), Some(589.3), Some(1802.0), Some(3141.0), Some(9.066), "+2, +3", "1843, Carl Gustaf Mosander", "Silvery lanthanide whose Er3+ ions amplify 1550 nm optical pulses in long-haul undersea fiber-optic cables."),
    el(69, "Tm", "Thulium", 168.934219, None, 6, 'f', La, S, "[Xe] 4f13 6s2", Some(1.25), Some(222), Some(596.7), Some(1818.0), Some(2223.0), Some(9.32), "+2, +3", "1879, Per Teodor Cleve", "Least abundant stable rare-earth metal; used in portable X-ray sources (Tm-170) and high-efficiency fiber lasers."),
    el(70, "Yb", "Ytterbium", 173.045, None, 6, 'f', La, S, "[Xe] 4f14 6s2", Some(1.10), Some(222), Some(603.4), Some(1097.0), Some(1469.0), Some(6.90), "+1, +2, +3", "1878, Jean Charles Galissard de Marignac", "Soft closed-f-shell lanthanide employed in optical lattice atomic clocks, infrared fiber lasers, and stress gauges."),
    el(71, "Lu", "Lutetium", 174.9668, None, 6, 'd', La, S, "[Xe] 4f14 5d1 6s2", Some(1.27), Some(217), Some(523.5), Some(1925.0), Some(3675.0), Some(9.841), "+1, +2, +3", "1907, Urbain, von Welsbach & James", "Densest, hardest, and final member of the lanthanide series; used in PET scan scintillators and Lu-177 therapy."),
    // Period 6 (groups 4-18)
    el(72, "Hf", "Hafnium", 178.486, Some(4), 6, 'd', Tm, S, "[Xe] 4f14 5d2 6s2", Some(1.30), Some(208), Some(658.5), Some(2506.0), Some(4876.0), Some(13.31), "-2, +1, +2, +3, +4", "1923, Coster & de Hevesy", "Chemically similar to zirconium due to lanthanide contraction, but strongly absorbs neutrons; HfO2 insulates CMOS gates."),
    el(73, "Ta", "Tantalum", 180.94788, Some(5), 6, 'd', Tm, S, "[Xe] 4f14 5d3 6s2", Some(1.50), Some(200), Some(761.0), Some(3290.0), Some(5731.0), Some(16.69), "-3, -1, +1, +2, +3, +4, +5", "1802, Anders Gustaf Ekeberg", "Extremely acid-resistant refractory blue-gray metal used in compact electrolytic capacitors and surgical implants."),
    el(74, "W", "Tungsten", 183.84, Some(6), 6, 'd', Tm, S, "[Xe] 4f14 5d4 6s2", Some(2.36), Some(193), Some(770.0), Some(3695.0), Some(6203.0), Some(19.25), "-4, -2, -1, +1, +2, +3, +4, +5, +6", "1783, Juan Jose & Fausto Elhuyar", "Highest melting point of all pure metals; forms ultra-hard tungsten carbide cutting tools and X-ray targets."),
    el(75, "Re", "Rhenium", 186.207, Some(7), 6, 'd', Tm, S, "[Xe] 4f14 5d5 6s2", Some(1.90), Some(188), Some(760.0), Some(3459.0), Some(5869.0), Some(21.02), "-3, -1, +1, +2, +3, +4, +5, +6, +7", "1925, Noddack, Tacke & Berg", "One of Earth's rarest metals; ultra-dense refractory element vital to single-crystal jet turbine blades."),
    el(76, "Os", "Osmium", 190.23, Some(8), 6, 'd', Tm, S, "[Xe] 4f14 5d6 6s2", Some(2.20), Some(185), Some(840.0), Some(3306.0), Some(5285.0), Some(22.59), "-4, -2, -1, +1, +2, +3, +4, +5, +6, +7, +8", "1803, Smithson Tennant", "Densest naturally occurring element (22.59 g/cm3); hard blue-white metal whose tetroxide OsO4 is a volatile oxidant."),
    el(77, "Ir", "Iridium", 192.217, Some(9), 6, 'd', Tm, S, "[Xe] 4f14 5d7 6s2", Some(2.20), Some(180), Some(880.0), Some(2719.0), Some(4403.0), Some(22.56), "-3, -1, +1, +2, +3, +4, +5, +6, +7, +8, +9", "1803, Smithson Tennant", "Most corrosion-resistant metal known; enriched in the K-Pg asteroid impact clay layer and used in OLED emitters."),
    el(78, "Pt", "Platinum", 195.084, Some(10), 6, 'd', Tm, S, "[Xe] 4f14 5d9 6s1", Some(2.28), Some(177), Some(870.0), Some(2041.4), Some(4098.0), Some(21.45), "-3, -2, -1, +1, +2, +3, +4, +5, +6", "1735, Antonio de Ulloa", "Dense, unreactive noble metal indispensable to fuel-cell electrodes, catalytic converters, labware, and cisplatin."),
    el(79, "Au", "Gold", 196.966570, Some(11), 6, 'd', Tm, S, "[Xe] 4f14 5d10 6s1", Some(2.54), Some(174), Some(890.1), Some(1337.33), Some(3243.0), Some(19.30), "-3, -2, -1, +1, +2, +3, +5", "Ancient", "Relativistically yellow, extraordinarily malleable noble metal immune to air tarnishing; dissolves in aqua regia."),
    el(80, "Hg", "Mercury", 200.592, Some(12), 6, 'd', Tm, L, "[Xe] 4f14 5d10 6s2", Some(2.00), Some(171), Some(1007.1), Some(234.321), Some(629.88), Some(13.534), "-2, +1, +2", "Ancient", "Only metallic element liquid at standard temperature and pressure; dense toxic metal that forms alloys called amalgams."),
    el(81, "Tl", "Thallium", 204.38, Some(13), 6, 'p', Pt, S, "[Xe] 4f14 5d10 6s2 6p1", Some(1.62), Some(156), Some(589.4), Some(577.0), Some(1746.0), Some(11.85), "-5, -2, -1, +1, +2, +3", "1861, William Crookes", "Soft gray metal displaying a bright green spectral line; highly toxic because Tl+ mimics potassium ions in tissues."),
    el(82, "Pb", "Lead", 207.2, Some(14), 6, 'p', Pt, S, "[Xe] 4f14 5d10 6s2 6p2", Some(2.33), Some(154), Some(715.6), Some(600.61), Some(2022.0), Some(11.34), "-4, -2, -1, +1, +2, +3, +4", "Ancient", "Dense, malleable, neurotoxic post-transition metal used in lead-acid storage batteries and gamma/X-ray shielding."),
    el(83, "Bi", "Bismuth", 208.98040, Some(15), 6, 'p', Pt, S, "[Xe] 4f14 5d10 6s2 6p3", Some(2.02), Some(143), Some(703.0), Some(544.7), Some(1837.0), Some(9.78), "-3, -2, -1, +1, +2, +3, +4, +5", "Ancient (distinguished 1753, Geoffroy)", "Strongly diamagnetic low-toxicity heavy metal growing iridescent hopper crystals; virtually stable (t1/2 ~ 2e19 yr)."),
    el(84, "Po", "Polonium", 209.0, Some(16), 6, 'p', Pt, S, "[Xe] 4f14 5d10 6s2 6p4", Some(2.00), Some(135), Some(812.1), Some(527.0), Some(1235.0), Some(9.196), "-2, +2, +4, +5, +6", "1898, Marie & Pierre Curie", "Rare, intensely alpha-radioactive post-transition metal adopting a simple cubic crystal lattice at room temperature."),
    el(85, "At", "Astatine", 210.0, Some(17), 6, 'p', Ha, S, "[Xe] 4f14 5d10 6s2 6p5", Some(2.20), Some(127), Some(899.0), Some(575.0), None, None, "-1, +1, +3, +5, +7", "1940, Corson, MacKenzie & Segre", "Rarest naturally occurring element in Earth's crust; short-lived radioactive halogen whose bulk properties remain largely unmeasured."),
    el(86, "Rn", "Radon", 222.0, Some(18), 6, 'p', Ng, G, "[Xe] 4f14 5d10 6s2 6p6", None, Some(120), Some(1037.0), Some(202.0), Some(211.5), Some(0.00973), "0, +2, +6", "1900, Friedrich Ernst Dorn", "Dense, colorless, radioactive noble gas produced during natural uranium and thorium decay in rocks and soil."),
    // Period 7 (groups 1-2)
    el(87, "Fr", "Francium", 223.0, Some(1), 7, 's', Ak, S, "[Rn] 7s1", Some(0.70), None, Some(392.8), None, None, None, "+1", "1939, Marguerite Perey", "Extremely radioactive alkali metal (t1/2 = 22 min for Fr-223); bulk melting point (~300 K pred.) and density are unmeasured."),
    el(88, "Ra", "Radium", 226.0, Some(2), 7, 's', Ae, S, "[Rn] 7s2", Some(0.90), None, Some(509.3), Some(973.0), Some(2010.0), Some(5.5), "+2", "1898, Marie & Pierre Curie", "Silvery radioactive alkaline earth metal that darkens in air via nitride formation and exhibits faint radioluminescence."),
    // Actinides (Z = 89..=103, period 7, group None)
    el(89, "Ac", "Actinium", 227.0, None, 7, 'f', Ac, S, "[Rn] 6d1 7s2", Some(1.10), None, Some(499.0), Some(1323.0), Some(3471.0), Some(10.07), "+2, +3", "1899, Andre-Louis Debierne", "Soft silvery radioactive metal giving its name to the actinide series; glows pale blue in the dark in air."),
    el(90, "Th", "Thorium", 232.0377, None, 7, 'f', Ac, S, "[Rn] 6d2 7s2", Some(1.30), None, Some(587.0), Some(2023.0), Some(5061.0), Some(11.72), "+1, +2, +3, +4", "1829, Jons Jacob Berzelius", "Weakly radioactive primordial actinide more abundant than uranium; fertile material convertible to fissile U-233."),
    el(91, "Pa", "Protactinium", 231.03588, None, 7, 'f', Ac, S, "[Rn] 5f2 6d1 7s2", Some(1.50), None, Some(568.0), Some(1841.0), Some(4300.0), Some(15.37), "+2, +3, +4, +5", "1913, Fajans & Gohring", "Dense, toxic, silvery radioactive actinide found in trace amounts in uranium ores; superconducting below 1.4 K."),
    el(92, "U", "Uranium", 238.02891, None, 7, 'f', Ac, S, "[Rn] 5f3 6d1 7s2", Some(1.38), None, Some(597.6), Some(1405.3), Some(4404.0), Some(19.1), "+1, +2, +3, +4, +5, +6", "1789, Martin Heinrich Klaproth", "Heavy primordial radioactive actinide; fissile U-235 fuels nuclear power reactors and U-238 forms dense shielding."),
    el(93, "Np", "Neptunium", 237.0, None, 7, 'f', Ac, S, "[Rn] 5f4 6d1 7s2", Some(1.36), None, Some(604.5), Some(917.0), Some(4273.0), Some(20.45), "+2, +3, +4, +5, +6, +7", "1940, McMillan & Abelson", "First synthetic transuranium element; very dense ductile actinide spanning oxidation states +3 through +7 in water."),
    el(94, "Pu", "Plutonium", 244.0, None, 7, 'f', Ac, S, "[Rn] 5f6 7s2", Some(1.28), None, Some(584.7), Some(912.5), Some(3505.0), Some(19.816), "+1, +2, +3, +4, +5, +6, +7, +8", "1940, Seaborg, McMillan, Kennedy & Wahl", "Complex actinide exhibiting six solid allotropes at ambient pressure; Pu-238 powers deep-space radioisotope generators."),
    el(95, "Am", "Americium", 243.0, None, 7, 'f', Ac, S, "[Rn] 5f7 7s2", Some(1.30), None, Some(578.0), Some(1449.0), Some(2880.0), Some(12.0), "+2, +3, +4, +5, +6, +7", "1944, Seaborg, James, Morgan & Ghiorso", "Synthetic silvery transuranium actinide; tiny amounts of alpha-emitting Am-241 are used in ionization smoke detectors."),
    el(96, "Cm", "Curium", 247.0, None, 7, 'f', Ac, S, "[Rn] 5f7 6d1 7s2", Some(1.30), None, Some(581.0), Some(1613.0), Some(3383.0), Some(13.51), "+2, +3, +4, +5, +6", "1944, Seaborg, James & Ghiorso", "Hard radioactive actinide analogous to gadolinium; Cm-244 serves as an alpha source on Mars rover spectrometers."),
    el(97, "Bk", "Berkelium", 247.0, None, 7, 'f', Ac, S, "[Rn] 5f9 7s2", Some(1.30), None, Some(601.0), Some(1259.0), None, Some(14.78), "+2, +3, +4", "1949, Thompson, Ghiorso & Seaborg", "Soft radioactive synthetic actinide produced in nuclear reactors and used as a target to synthesize tennessine."),
    el(98, "Cf", "Californium", 251.0, None, 7, 'f', Ac, S, "[Rn] 5f10 7s2", Some(1.30), None, Some(608.0), Some(1173.0), None, Some(15.1), "+2, +3, +4", "1950, Thompson, Street, Ghiorso & Seaborg", "Synthetic actinide; Cf-252 undergoes spontaneous fission and acts as a compact, intense neutron source."),
    el(99, "Es", "Einsteinium", 252.0, None, 7, 'f', Ac, S, "[Rn] 5f11 7s2", Some(1.30), None, Some(619.0), Some(1133.0), None, Some(8.84), "+2, +3, +4", "1952, Ghiorso et al.", "Soft, glowing radioactive actinide first detected in thermonuclear test debris; heaviest element isolated in visible quantity."),
    el(100, "Fm", "Fermium", 257.0, None, 7, 'f', Ac, U, "[Rn] 5f12 7s2", Some(1.30), None, Some(627.0), None, None, None, "+2, +3", "1952, Ghiorso et al.", "Heaviest element produced by neutron bombardment of lighter targets; bulk physical properties remain unmeasured."),
    el(101, "Md", "Mendelevium", 258.0, None, 7, 'f', Ac, U, "[Rn] 5f13 7s2", Some(1.30), None, Some(635.0), None, None, None, "+2, +3", "1955, Ghiorso et al.", "Synthetic late actinide honoring Dmitri Mendeleev; displays unusually stable +2 state alongside +3 in tracer chemistry."),
    el(102, "No", "Nobelium", 259.0, None, 7, 'f', Ac, U, "[Rn] 5f14 7s2", Some(1.30), None, Some(642.0), None, None, None, "+2, +3", "1966, JINR Dubna", "Synthetic actinide whose closed 5f14 shell makes +2 its most stable oxidation state in aqueous solution."),
    el(103, "Lr", "Lawrencium", 266.0, None, 7, 'd', Ac, U, "[Rn] 5f14 7s2 7p1", Some(1.30), None, Some(478.6), None, None, None, "+3", "1961-1971, LBNL / JINR", "Final actinide; relativistic effects place its valence electron in 7p1 with a notably low measured ionization energy."),
    // Period 7 (groups 4-18, transactinides / superheavy elements)
    el(104, "Rf", "Rutherfordium", 267.0, Some(4), 7, 'd', Tm, U, "[Rn] 5f14 6d2 7s2", None, None, None, None, None, None, "+4", "1964-1969, JINR / LBNL", "First transactinide element; single-atom studies confirm group 4 behavior similar to zirconium and hafnium."),
    el(105, "Db", "Dubnium", 268.0, Some(5), 7, 'd', Tm, U, "[Rn] 5f14 6d3 7s2", None, None, None, None, None, None, "+5", "1968-1970, JINR / LBNL", "Synthetic superheavy group 5 element whose chemistry resembles niobium, tantalum, and slightly protactinium."),
    el(106, "Sg", "Seaborgium", 269.0, Some(6), 7, 'd', Tm, U, "[Rn] 5f14 6d4 7s2", None, None, None, None, None, None, "+6", "1974, LBNL Berkeley", "Synthetic superheavy group 6 element confirmed to form volatile hexacarbonyl Sg(CO)6 like Mo and W."),
    el(107, "Bh", "Bohrium", 270.0, Some(7), 7, 'd', Tm, U, "[Rn] 5f14 6d5 7s2", None, None, None, None, None, None, "+7", "1981, GSI Darmstadt", "Synthetic radioactive group 7 element named for Niels Bohr; forms volatile oxychloride BhO3Cl."),
    el(108, "Hs", "Hassium", 277.0, Some(8), 7, 'd', Tm, U, "[Rn] 5f14 6d6 7s2", None, None, None, None, None, None, "+8", "1984, GSI Darmstadt", "Synthetic superheavy group 8 element experimentally shown to form volatile tetroxide HsO4 like osmium."),
    el(109, "Mt", "Meitnerium", 278.0, Some(9), 7, 'd', Tm, U, "[Rn] 5f14 6d7 7s2", None, None, None, None, None, None, "+1, +3, +6 (pred.)", "1982, GSI Darmstadt", "Short-lived synthetic element honoring Lise Meitner; electron configuration and properties are predicted by theory."),
    el(110, "Ds", "Darmstadtium", 281.0, Some(10), 7, 'd', Tm, U, "[Rn] 5f14 6d8 7s2", None, None, None, None, None, None, "0, +2, +4, +6 (pred.)", "1994, GSI Darmstadt", "Extremely short-lived superheavy group 10 element; relativistic calculations predict a 6d8 7s2 ground state."),
    el(111, "Rg", "Roentgenium", 282.0, Some(11), 7, 'd', Tm, U, "[Rn] 5f14 6d9 7s2", None, None, None, None, None, None, "-1, +1, +3, +5 (pred.)", "1994, GSI Darmstadt", "Synthetic group 11 element named for Wilhelm Rontgen; strong relativistic stabilization of 7s is predicted."),
    el(112, "Cn", "Copernicium", 285.0, Some(12), 7, 'd', Tm, U, "[Rn] 5f14 6d10 7s2", None, None, None, None, None, None, "0, +2, +4 (pred.)", "1996, GSI Darmstadt", "Superheavy group 12 element exhibiting high volatility in gold-adsorption experiments, exceeding mercury."),
    el(113, "Nh", "Nihonium", 286.0, Some(13), 7, 'p', Pt, U, "[Rn] 5f14 6d10 7s2 7p1", None, None, None, None, None, None, "+1, +3 (pred.)", "2004, RIKEN Japan", "First element discovered in Asia; synthetic group 13 element whose bulk properties remain unmeasured."),
    el(114, "Fl", "Flerovium", 289.0, Some(14), 7, 'p', Pt, U, "[Rn] 5f14 6d10 7s2 7p2", None, None, None, None, None, None, "0, +2, +4 (pred.)", "1998, JINR / LLNL", "Superheavy group 14 element predicted to show relatively closed-shell 7p1/2 character and weak metallic bonding."),
    el(115, "Mc", "Moscovium", 290.0, Some(15), 7, 'p', Pt, U, "[Rn] 5f14 6d10 7s2 7p3", None, None, None, None, None, None, "+1, +3 (pred.)", "2003, JINR / LLNL", "Short-lived synthetic group 15 element predicted to favor the +1 and +3 oxidation states; bulk phase unmeasured."),
    el(116, "Lv", "Livermorium", 293.0, Some(16), 7, 'p', Pt, U, "[Rn] 5f14 6d10 7s2 7p4", None, None, None, None, None, None, "-2, +2, +4 (pred.)", "2000, JINR / LLNL", "Extremely radioactive synthetic group 16 element; only a small number of atoms have ever been detected."),
    el(117, "Ts", "Tennessine", 294.0, Some(17), 7, 'p', Ha, U, "[Rn] 5f14 6d10 7s2 7p5", None, None, None, None, None, None, "-1, +1, +3, +5 (pred.)", "2010, JINR / ORNL / Vanderbilt", "Second-heaviest known element, placed in group 17; strong spin-orbit coupling is predicted to reduce halogen reactivity."),
    el(118, "Og", "Oganesson", 294.0, Some(18), 7, 'p', Ng, U, "[Rn] 5f14 6d10 7s2 7p6", None, None, None, None, None, None, "0, +2, +4 (pred.)", "2002, JINR / LLNL", "Heaviest confirmed element (Z = 118); relativistic effects are predicted to make it far more polarizable than lighter noble gases."),
];

/// Direct O(1) lookup by atomic number (`1..=118`).
pub fn by_number(z: u8) -> Option<&'static Element> {
    if (1..=118).contains(&z) {
        Some(&ELEMENTS[(z - 1) as usize])
    } else {
        None
    }
}

/// Exact case-sensitive lookup by IUPAC chemical symbol (e.g. `"Fe"`, `"Na"`, `"Cl"`).
pub fn by_symbol(sym: &str) -> Option<&'static Element> {
    ELEMENTS.iter().find(|el| el.symbol == sym)
}

/// Returns an element's physical phase at `temp_k` (1 atm reference).
///
/// Handles sublimation entries where `melting_k >= boiling_k` (such as carbon and arsenic) as well
/// as partially or fully missing transition temperatures, falling back to `el.phase_stp`.
pub fn phase_at(el: &Element, temp_k: f64) -> Phase {
    if !temp_k.is_finite() || temp_k < 0.0 {
        return el.phase_stp;
    }
    match (el.melting_k, el.boiling_k) {
        (Some(mp), Some(bp)) if mp >= bp => {
            if temp_k >= bp {
                Phase::Gas
            } else {
                Phase::Solid
            }
        }
        (Some(mp), Some(bp)) => {
            if temp_k >= bp {
                Phase::Gas
            } else if temp_k >= mp {
                Phase::Liquid
            } else {
                Phase::Solid
            }
        }
        (Some(mp), None) => {
            if temp_k >= mp {
                Phase::Liquid
            } else {
                Phase::Solid
            }
        }
        (None, Some(bp)) => {
            if temp_k >= bp {
                Phase::Gas
            } else if matches!(el.phase_stp, Phase::Solid) {
                Phase::Solid
            } else {
                Phase::Liquid
            }
        }
        (None, None) => el.phase_stp,
    }
}

/// Returns the standard molecular formula for the 7 diatomic elements (`H2`, `N2`, `O2`, `F2`,
/// `Cl2`, `Br2`, `I2`), and the elemental symbol for all other elements.
pub fn standard_formula(el: &Element) -> &'static str {
    match el.symbol {
        "H" => "H2",
        "N" => "N2",
        "O" => "O2",
        "F" => "F2",
        "Cl" => "Cl2",
        "Br" => "Br2",
        "I" => "I2",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn count_electrons(config: &str) -> u16 {
        let mut total = 0u16;
        for token in config.split_whitespace() {
            if let Some(core) = token.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                total += match core {
                    "He" => 2,
                    "Ne" => 10,
                    "Ar" => 18,
                    "Kr" => 36,
                    "Xe" => 54,
                    "Rn" => 86,
                    other => panic!("unexpected noble gas core: {other}"),
                };
            } else {
                let bytes = token.as_bytes();
                assert!(bytes.len() >= 3, "malformed subshell: {token}");
                assert!(bytes[0].is_ascii_digit(), "missing shell in {token}");
                assert!(matches!(bytes[1], b's' | b'p' | b'd' | b'f'), "bad orbital in {token}");
                let occ: u16 = token[2..].parse().expect("valid electron occupancy");
                let cap = match bytes[1] {
                    b's' => 2,
                    b'p' => 6,
                    b'd' => 10,
                    b'f' => 14,
                    _ => unreachable!(),
                };
                assert!((1..=cap).contains(&occ), "occupancy out of range in {token}");
                total += occ;
            }
        }
        total
    }

    #[test]
    fn table_integrity_and_ascii() {
        assert_eq!(ELEMENTS.len(), 118);
        let mut symbols = HashSet::new();
        let mut names = HashSet::new();

        for (idx, item) in ELEMENTS.iter().enumerate() {
            let z = (idx + 1) as u8;
            assert_eq!(item.number, z);
            assert!(symbols.insert(item.symbol), "duplicate symbol {}", item.symbol);
            assert!(names.insert(item.name), "duplicate name {}", item.name);

            let sb = item.symbol.as_bytes();
            assert!((1..=2).contains(&sb.len()));
            assert!(sb[0].is_ascii_uppercase());
            if sb.len() == 2 {
                assert!(sb[1].is_ascii_lowercase());
            }

            assert!(item.atomic_mass.is_finite() && item.atomic_mass > 0.0);
            assert!(matches!(item.block, 's' | 'p' | 'd' | 'f'));

            for text in [
                item.symbol,
                item.name,
                item.electron_config,
                item.oxidation_states,
                item.discovery,
                item.summary,
            ] {
                assert!(!text.is_empty(), "empty text on Z={z}");
                assert!(text.is_ascii(), "non-ASCII text on Z={z}: {text}");
            }

            assert_eq!(
                count_electrons(item.electron_config),
                u16::from(z),
                "electron count mismatch for Z={z} ({}): {}",
                item.symbol,
                item.electron_config
            );

            for opt in [
                item.electronegativity,
                item.ionization_kj,
                item.melting_k,
                item.boiling_k,
                item.density,
            ] {
                if let Some(v) = opt {
                    assert!(v.is_finite() && v > 0.0, "invalid value {v} on Z={z}");
                }
            }
            if let Some(r) = item.atomic_radius_pm {
                assert!(r > 0, "zero radius on Z={z}");
            }
        }
    }

    #[test]
    fn iupac_grid_placement_and_categories() {
        let mut coords = HashSet::new();
        let mut period_main_counts = [0usize; 8];
        let mut lanth = 0usize;
        let mut actin = 0usize;

        for item in &ELEMENTS {
            match item.number {
                57..=71 => {
                    assert_eq!(item.period, 6);
                    assert_eq!(item.group, None);
                    assert_eq!(item.category, ElementCategory::Lanthanide);
                    lanth += 1;
                }
                89..=103 => {
                    assert_eq!(item.period, 7);
                    assert_eq!(item.group, None);
                    assert_eq!(item.category, ElementCategory::Actinide);
                    actin += 1;
                }
                z => {
                    assert!((1..=7).contains(&item.period));
                    let g = item.group.unwrap_or_else(|| panic!("missing group on Z={z}"));
                    assert!((1..=18).contains(&g));
                    assert!(
                        coords.insert((item.period, g)),
                        "duplicate grid slot ({}, {}) at Z={z}",
                        item.period,
                        g
                    );
                    period_main_counts[item.period as usize] += 1;
                }
            }
        }

        assert_eq!(lanth, 15);
        assert_eq!(actin, 15);
        assert_eq!(coords.len(), 88);
        assert_eq!(period_main_counts, [0, 2, 8, 8, 18, 18, 17, 17]);
        assert!(!coords.contains(&(6, 3)));
        assert!(!coords.contains(&(7, 3)));

        let anchors = [
            (1, "H", 1, Some(1)),
            (2, "He", 1, Some(18)),
            (3, "Li", 2, Some(1)),
            (5, "B", 2, Some(13)),
            (11, "Na", 3, Some(1)),
            (18, "Ar", 3, Some(18)),
            (21, "Sc", 4, Some(3)),
            (30, "Zn", 4, Some(12)),
            (39, "Y", 5, Some(3)),
            (54, "Xe", 5, Some(18)),
            (55, "Cs", 6, Some(1)),
            (56, "Ba", 6, Some(2)),
            (57, "La", 6, None),
            (71, "Lu", 6, None),
            (72, "Hf", 6, Some(4)),
            (79, "Au", 6, Some(11)),
            (80, "Hg", 6, Some(12)),
            (86, "Rn", 6, Some(18)),
            (87, "Fr", 7, Some(1)),
            (88, "Ra", 7, Some(2)),
            (89, "Ac", 7, None),
            (103, "Lr", 7, None),
            (104, "Rf", 7, Some(4)),
            (112, "Cn", 7, Some(12)),
            (113, "Nh", 7, Some(13)),
            (117, "Ts", 7, Some(17)),
            (118, "Og", 7, Some(18)),
        ];
        for (z, sym, period, group) in anchors {
            let item = by_number(z).unwrap();
            assert_eq!((item.symbol, item.period, item.group), (sym, period, group));
        }

        for sym in ["F", "Cl", "Br", "I", "At", "Ts"] {
            assert_eq!(by_symbol(sym).unwrap().category, ElementCategory::Halogen);
        }
        for sym in ["H", "C", "N", "O", "P", "S", "Se"] {
            assert_eq!(by_symbol(sym).unwrap().category, ElementCategory::ReactiveNonmetal);
        }
        for sym in ["B", "Si", "Ge", "As", "Sb", "Te"] {
            assert_eq!(by_symbol(sym).unwrap().category, ElementCategory::Metalloid);
        }

        let all_cats: HashSet<_> = ElementCategory::ALL.iter().copied().collect();
        assert_eq!(all_cats.len(), 10);
        for cat in ElementCategory::ALL {
            assert!(!cat.label().is_empty());
            assert!(!cat.short_label().is_empty());
            assert!(ELEMENTS.iter().any(|e| e.category == *cat));
        }
    }

    #[test]
    fn lookups_phases_and_standard_formulas() {
        assert!(by_number(0).is_none());
        assert!(by_number(119).is_none());
        assert!(by_number(255).is_none());
        assert!(by_symbol("").is_none());
        assert!(by_symbol("fe").is_none());
        assert!(by_symbol("Xx").is_none());

        for item in &ELEMENTS {
            assert_eq!(by_number(item.number).unwrap().symbol, item.symbol);
            assert_eq!(by_symbol(item.symbol).unwrap().number, item.number);
            assert_eq!(
                phase_at(item, 298.15),
                item.phase_stp,
                "STP phase mismatch for {}",
                item.symbol
            );
        }

        let he = by_symbol("He").unwrap();
        assert_eq!(phase_at(he, 2.0), Phase::Liquid);
        assert_eq!(phase_at(he, 10.0), Phase::Gas);

        let fe = by_symbol("Fe").unwrap();
        assert_eq!(phase_at(fe, 300.0), Phase::Solid);
        assert_eq!(phase_at(fe, 2000.0), Phase::Liquid);
        assert_eq!(phase_at(fe, 3500.0), Phase::Gas);
        assert_eq!(phase_at(fe, f64::NAN), Phase::Solid);
        assert_eq!(phase_at(fe, -5.0), Phase::Solid);

        let c = by_symbol("C").unwrap();
        assert_eq!(phase_at(c, 3900.0), Phase::Solid);
        assert_eq!(phase_at(c, 3915.0), Phase::Gas);

        let arsenic = by_symbol("As").unwrap();
        assert_eq!(phase_at(arsenic, 886.0), Phase::Solid);
        assert_eq!(phase_at(arsenic, 900.0), Phase::Gas);

        let cf = by_symbol("Cf").unwrap();
        assert_eq!(phase_at(cf, 1000.0), Phase::Solid);
        assert_eq!(phase_at(cf, 1200.0), Phase::Liquid);

        let og = by_symbol("Og").unwrap();
        assert_eq!(phase_at(og, 500.0), Phase::Unknown);

        let diatomics = [
            ("H", "H2"),
            ("N", "N2"),
            ("O", "O2"),
            ("F", "F2"),
            ("Cl", "Cl2"),
            ("Br", "Br2"),
            ("I", "I2"),
        ];
        for item in &ELEMENTS {
            let expected = diatomics
                .iter()
                .find_map(|(s, f)| (*s == item.symbol).then_some(*f))
                .unwrap_or(item.symbol);
            assert_eq!(standard_formula(item), expected);
        }
    }
}
