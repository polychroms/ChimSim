//! Pure-Rust stoichiometry, exact equation balancing, reaction matching,
//! thermodynamics, ideal gas law, aqueous pH/ΔT estimation, dilution,
//! solution preparation, and empirical/molecular formula solver (std only).

use std::collections::{BTreeMap, BTreeSet};

use crate::elements;
use crate::reactions;
use crate::substances;
use crate::types::{AcidBase, Phase, ReactionDef, Solubility, Substance};

const R_ATM: f64 = 0.082057366;
const ELECTRON_MOLAR_MASS: f64 = 0.00054858;
const WATER_SPECIFIC_HEAT_J_G_K: f64 = 4.184;

#[derive(Debug, Clone)]
pub struct ElementFraction {
    pub symbol: String,
    pub name: String,
    pub count: u32,
    pub mass: f64,
    pub percent: f64,
}

#[derive(Debug, Clone)]
pub struct ParsedFormula {
    pub raw: String,
    pub canonical: String,
    pub phase: Option<Phase>,
    pub atoms: BTreeMap<String, u32>,
    pub charge: i32,
    pub molar_mass: f64,
    pub fractions: Vec<ElementFraction>,
}

#[derive(Debug, Clone)]
pub struct TermSpec {
    pub formula: String,
    pub canonical: String,
    pub phase: Option<Phase>,
    pub hint_coeff: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct ParsedEquation {
    pub reactants: Vec<TermSpec>,
    pub products: Vec<TermSpec>,
    pub reversible: bool,
}

#[derive(Debug, Clone)]
pub struct BalancedTerm {
    pub formula: String,
    pub canonical: String,
    pub phase: Phase,
    pub coeff: u64,
    pub molar_mass: f64,
    pub charge: i32,
}

#[derive(Debug, Clone)]
pub struct BalancedEquation {
    pub reactants: Vec<BalancedTerm>,
    pub products: Vec<BalancedTerm>,
    pub reversible: bool,
    pub nullity: usize,
    pub note: Option<String>,
}

impl BalancedEquation {
    pub fn format_plain(&self, include_states: bool) -> String {
        let fmt_side = |terms: &[BalancedTerm]| -> String {
            terms
                .iter()
                .map(|t| {
                    let mut s = String::new();
                    if t.coeff != 1 {
                        s.push_str(&t.coeff.to_string());
                        s.push(' ');
                    }
                    s.push_str(&t.formula);
                    if include_states && t.phase != Phase::Unknown {
                        s.push('(');
                        s.push_str(t.phase.code());
                        s.push(')');
                    }
                    s
                })
                .collect::<Vec<_>>()
                .join(" + ")
        };
        let arrow = if self.reversible { " ⇌ " } else { " → " };
        format!("{}{}{}", fmt_side(&self.reactants), arrow, fmt_side(&self.products))
    }
}

#[derive(Debug, Clone)]
pub struct ReactionMatch {
    pub reaction: &'static ReactionDef,
    pub balanced: BalancedEquation,
    pub spectators: Vec<String>,
    pub missing: Vec<String>,
    pub hydrated_note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ReactionMatches {
    pub exact: Vec<ReactionMatch>,
    pub subset: Vec<ReactionMatch>,
    pub suggestions: Vec<ReactionMatch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityUnit {
    Grams,
    Moles,
    Milliliters,
    Liters,
}

impl QuantityUnit {
    pub const ALL: &'static [QuantityUnit] = &[
        Self::Grams,
        Self::Moles,
        Self::Milliliters,
        Self::Liters,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Grams => "g",
            Self::Moles => "mol",
            Self::Milliliters => "mL",
            Self::Liters => "L",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReactantInput {
    pub formula: String,
    pub label: String,
    pub substance_id: Option<String>,
    pub phase: Phase,
    pub amount: f64,
    pub unit: QuantityUnit,
    pub molarity: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct ExperimentRequest {
    pub balanced: BalancedEquation,
    pub inputs: Vec<ReactantInput>,
    pub temp_c: f64,
    pub pressure_atm: f64,
    pub yield_pct: f64,
    pub fallback_dh_kj_mol: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermoSource {
    HessLaw,
    CuratedReaction,
    Unavailable,
}

impl ThermoSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::HessLaw => "Hess's Law",
            Self::CuratedReaction => "Curated ref.",
            Self::Unavailable => "Unavailable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeciesStatus {
    Limiting,
    Stoichiometric,
    Excess,
    Product,
    MissingInput,
}

impl SpeciesStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Limiting => "Limiting",
            Self::Stoichiometric => "Stoichiometric",
            Self::Excess => "Excess",
            Self::Product => "Product",
            Self::MissingInput => "Missing",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SpeciesResult {
    pub formula: String,
    pub label: String,
    pub is_product: bool,
    pub phase: Phase,
    pub coeff: u64,
    pub molar_mass: f64,
    pub initial_mol: f64,
    pub initial_g: f64,
    pub delta_mol: f64,
    pub delta_g: f64,
    pub final_mol: f64,
    pub final_g: f64,
    pub theoretical_mol: f64,
    pub theoretical_g: f64,
    pub final_volume_l: Option<f64>,
    pub status: SpeciesStatus,
}

#[derive(Debug, Clone)]
pub struct ExperimentResult {
    pub balanced: BalancedEquation,
    pub rows: Vec<SpeciesResult>,
    pub limiting_formulas: Vec<String>,
    pub extent_mol: f64,
    pub actual_extent_mol: f64,
    pub yield_pct: f64,
    pub dh_kj_mol: Option<f64>,
    pub thermo_source: ThermoSource,
    pub ds_j_mol_k: Option<f64>,
    pub dg_kj_mol: Option<f64>,
    pub total_heat_kj: Option<f64>,
    pub total_gas_produced_l: f64,
    pub aqueous_volume_l: f64,
    pub est_delta_temp_c: Option<f64>,
    pub est_final_ph: Option<f64>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DilutionResult {
    pub c1: f64,
    pub v1_ml: f64,
    pub c2: f64,
    pub v2_ml: f64,
    pub solvent_to_add_ml: f64,
    pub solved_field: &'static str,
}

#[derive(Debug, Clone)]
pub struct SolutionPrepResult {
    pub formula: String,
    pub molar_mass: f64,
    pub moles_needed: f64,
    pub mass_g: f64,
    pub target_molarity: f64,
    pub target_volume_ml: f64,
}

#[derive(Debug, Clone)]
pub struct EmpiricalResult {
    pub empirical_formula: String,
    pub empirical_mass: f64,
    pub ratios: Vec<(String, f64, u32)>,
    pub molecular_formula: Option<String>,
    pub multiplier: Option<u32>,
}

// ---------------------------------------------------------------------------
// Formula normalization & parsing
// ---------------------------------------------------------------------------

fn split_trailing_phase(input: &str) -> (&str, Option<Phase>) {
    let trimmed = input.trim();
    const TAGS: &[(&str, Phase)] = &[
        ("(aq)", Phase::Aqueous),
        ("(AQ)", Phase::Aqueous),
        ("(Aq)", Phase::Aqueous),
        ("(s)", Phase::Solid),
        ("(l)", Phase::Liquid),
        ("(L)", Phase::Liquid),
        ("(g)", Phase::Gas),
        ("(G)", Phase::Gas),
    ];
    for &(tag, phase) in TAGS {
        if let Some(rest) = trimmed.strip_suffix(tag) {
            let head = rest.trim_end();
            if !head.is_empty() {
                return (head, Some(phase));
            }
        }
    }
    (trimmed, None)
}

fn starts_with_phase_tag(s: &str) -> bool {
    const TAGS: &[&str] = &["(aq)", "(AQ)", "(Aq)", "(s)", "(l)", "(L)", "(g)", "(G)"];
    for &tag in TAGS {
        if let Some(after) = s.strip_prefix(tag) {
            if after.is_empty()
                || after.starts_with(char::is_whitespace)
                || after.starts_with('+')
            {
                return true;
            }
        }
    }
    false
}

fn subscript_to_ascii(ch: char) -> Option<char> {
    match ch {
        '₀' => Some('0'),
        '₁' => Some('1'),
        '₂' => Some('2'),
        '₃' => Some('3'),
        '₄' => Some('4'),
        '₅' => Some('5'),
        '₆' => Some('6'),
        '₇' => Some('7'),
        '₈' => Some('8'),
        '₉' => Some('9'),
        _ => None,
    }
}

fn superscript_to_ascii(ch: char) -> Option<char> {
    match ch {
        '⁰' => Some('0'),
        '¹' => Some('1'),
        '²' => Some('2'),
        '³' => Some('3'),
        '⁴' => Some('4'),
        '⁵' => Some('5'),
        '⁶' => Some('6'),
        '⁷' => Some('7'),
        '⁸' => Some('8'),
        '⁹' => Some('9'),
        '⁺' => Some('+'),
        '⁻' => Some('-'),
        _ => None,
    }
}

fn normalize_charge_tail(raw_tail: &str) -> Option<String> {
    let inner = raw_tail
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(raw_tail);
    if inner == "+" {
        return Some("+".to_owned());
    }
    if inner == "-" {
        return Some("-".to_owned());
    }
    let (digits, sign) = if let Some(d) = inner.strip_suffix('+') {
        (d, '+')
    } else if let Some(d) = inner.strip_suffix('-') {
        (d, '-')
    } else if let Some(d) = inner.strip_prefix('+') {
        (d, '+')
    } else if let Some(d) = inner.strip_prefix('-') {
        (d, '-')
    } else {
        return None;
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        return None;
    }
    if trimmed == "1" {
        Some(sign.to_string())
    } else {
        Some(format!("{trimmed}{sign}"))
    }
}

/// Normalizes a chemical formula string to canonical ASCII representation while
/// preserving structural grouping (e.g. `CH3COOH`, `CuSO4.5H2O`, `Fe^2+`, `e^-`).
pub fn canonical_formula(input: &str) -> String {
    let (without_phase, _) = split_trailing_phase(input);
    let mut out = String::with_capacity(without_phase.len());
    let mut in_super = false;

    for ch in without_phase.chars() {
        if ch.is_whitespace() {
            continue;
        }
        if let Some(sup) = superscript_to_ascii(ch) {
            if !in_super && !out.ends_with('^') {
                out.push('^');
            }
            in_super = true;
            out.push(sup);
            continue;
        }
        in_super = false;
        if let Some(sub) = subscript_to_ascii(ch) {
            out.push(sub);
        } else if matches!(ch, '·' | '•' | '∙' | '⋅' | '*') {
            out.push('.');
        } else if matches!(ch, '−' | '–') {
            out.push('-');
        } else {
            out.push(ch);
        }
    }

    if let Some(idx) = out.rfind('^') {
        let prefix = &out[..idx];
        let tail = &out[idx + 1..];
        if let Some(norm) = normalize_charge_tail(tail) {
            out = format!("{prefix}^{norm}");
        }
    } else if out.len() >= 2 && (out.ends_with('+') || out.ends_with('-')) {
        let sign = out.as_bytes()[out.len() - 1] as char;
        let prev = out.as_bytes()[out.len() - 2];
        if prev.is_ascii_alphanumeric() || prev == b')' || prev == b']' {
            out.pop();
            out.push('^');
            out.push(sign);
        }
    }

    if out == "e-" {
        return "e^-".to_owned();
    }
    out
}

/// Strips a trailing `.H2O` or `.<n>H2O` hydrate suffix from a formula.
pub fn strip_hydrate(input: &str) -> String {
    let canon = canonical_formula(input);
    if let Some((prefix, suffix)) = canon.rsplit_once('.') {
        if !prefix.is_empty() && is_hydrate_water_segment(suffix) {
            return prefix.to_owned();
        }
    }
    canon
}

fn is_hydrate_water_segment(segment: &str) -> bool {
    let Some(coeff) = segment.strip_suffix("H2O") else {
        return false;
    };
    coeff.is_empty() || coeff.bytes().all(|b| b.is_ascii_digit())
}

fn parse_charge_suffix(tail: &str) -> Result<i32, String> {
    if tail == "+" {
        return Ok(1);
    }
    if tail == "-" {
        return Ok(-1);
    }
    let (digits, sign) = if let Some(d) = tail.strip_suffix('+') {
        (d, 1i32)
    } else if let Some(d) = tail.strip_suffix('-') {
        (d, -1i32)
    } else {
        return Err(format!("Invalid ion charge suffix '^{tail}'."));
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("Invalid ion charge suffix '^{tail}'."));
    }
    let mag: i32 = digits
        .parse()
        .map_err(|_| format!("Ion charge magnitude overflow in '^{tail}'."))?;
    if mag == 0 {
        return Err("Ion charge magnitude must be greater than zero.".to_owned());
    }
    mag.checked_mul(sign)
        .ok_or_else(|| format!("Ion charge overflow in '^{tail}'."))
}

struct FormulaParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> FormulaParser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn read_optional_count(&mut self) -> Result<Option<u32>, String> {
        let start = self.pos;
        let mut value: u32 = 0;
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            let digit = u32::from(self.bytes[self.pos] - b'0');
            value = value
                .checked_mul(10)
                .and_then(|v| v.checked_add(digit))
                .ok_or_else(|| "Atom count overflow in formula.".to_owned())?;
            self.pos += 1;
        }
        if self.pos == start {
            Ok(None)
        } else if value == 0 {
            Err("Stoichiometric counts and multipliers must be greater than zero.".to_owned())
        } else {
            Ok(Some(value))
        }
    }

    fn parse_group(&mut self, closing: Option<u8>) -> Result<BTreeMap<String, u32>, String> {
        let mut counts = BTreeMap::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            match b {
                b'(' | b'[' => {
                    let expected = if b == b'(' { b')' } else { b']' };
                    self.pos += 1;
                    let inner = self.parse_group(Some(expected))?;
                    if inner.is_empty() {
                        return Err(format!("Empty bracket group '{}{}'.", b as char, expected as char));
                    }
                    let mult = self.read_optional_count()?.unwrap_or(1);
                    merge_atoms(&mut counts, &inner, mult)?;
                }
                b')' | b']' => {
                    if closing == Some(b) {
                        self.pos += 1;
                        return Ok(counts);
                    }
                    return Err(format!("Unmatched closing bracket '{}'.", b as char));
                }
                b'A'..=b'Z' => {
                    let start = self.pos;
                    self.pos += 1;
                    if self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_lowercase() {
                        self.pos += 1;
                    }
                    let sym = std::str::from_utf8(&self.bytes[start..self.pos])
                        .map_err(|_| "Invalid UTF-8 in formula.".to_owned())?;
                    if elements::by_symbol(sym).is_none() {
                        return Err(format!("Unknown element symbol '{sym}'."));
                    }
                    let count = self.read_optional_count()?.unwrap_or(1);
                    add_atom(&mut counts, sym, count)?;
                }
                b'0'..=b'9' => {
                    return Err("Unexpected digit not following an element or closing bracket.".to_owned());
                }
                b'a'..=b'z' => {
                    return Err(format!(
                        "Unexpected lowercase letter '{}' — element symbols must start with an uppercase letter.",
                        b as char
                    ));
                }
                _ => {
                    return Err(format!("Unexpected character '{}' in formula.", b as char));
                }
            }
        }
        if let Some(expected) = closing {
            return Err(format!("Unclosed bracket; expected '{}'.", expected as char));
        }
        Ok(counts)
    }
}

fn add_atom(target: &mut BTreeMap<String, u32>, sym: &str, count: u32) -> Result<(), String> {
    let entry = target.entry(sym.to_owned()).or_insert(0);
    *entry = entry
        .checked_add(count)
        .ok_or_else(|| format!("Atom count overflow for element '{sym}'."))?;
    Ok(())
}

fn merge_atoms(
    target: &mut BTreeMap<String, u32>,
    src: &BTreeMap<String, u32>,
    mult: u32,
) -> Result<(), String> {
    for (sym, &count) in src {
        let scaled = count
            .checked_mul(mult)
            .ok_or_else(|| format!("Atom count overflow for element '{sym}'."))?;
        add_atom(target, sym, scaled)?;
    }
    Ok(())
}

pub fn parse_formula(input: &str) -> Result<ParsedFormula, String> {
    let raw = input.to_owned();
    let (without_phase, phase) = split_trailing_phase(input);
    let canonical = canonical_formula(without_phase);
    if canonical.is_empty() {
        return Err("Formula cannot be empty.".to_owned());
    }
    if canonical == "e^-" {
        return Ok(ParsedFormula {
            raw,
            canonical,
            phase,
            atoms: BTreeMap::new(),
            charge: -1,
            molar_mass: ELECTRON_MOLAR_MASS,
            fractions: Vec::new(),
        });
    }

    if let Some(ch) = canonical.chars().find(|c| !c.is_ascii()) {
        return Err(format!("Unexpected character '{ch}' in formula '{input}'."));
    }

    let (body, charge) = if let Some((left, right)) = canonical.split_once('^') {
        if right.contains('^') {
            return Err("Formula may contain at most one '^' charge specifier.".to_owned());
        }
        if left.is_empty() {
            return Err("Missing chemical formula before charge specifier.".to_owned());
        }
        (left, parse_charge_suffix(right)?)
    } else {
        if canonical.ends_with("++") || canonical.ends_with("--") {
            return Err("Use caret notation for multi-charge ions (e.g. Fe^2+, SO4^2-).".to_owned());
        }
        (canonical.as_str(), 0)
    };

    let mut atoms = BTreeMap::new();
    for component in body.split('.') {
        if component.is_empty() {
            return Err("Empty hydrate or salt component around '.'.".to_owned());
        }
        let mut parser = FormulaParser::new(component);
        let leading_mult = parser.read_optional_count()?.unwrap_or(1);
        let comp_atoms = parser.parse_group(None)?;
        if comp_atoms.is_empty() {
            return Err(format!("Missing element symbols in component '{component}'."));
        }
        merge_atoms(&mut atoms, &comp_atoms, leading_mult)?;
    }

    let mut molar_mass = 0.0_f64;
    let mut raw_parts = Vec::with_capacity(atoms.len());
    for (sym, &count) in &atoms {
        let el = elements::by_symbol(sym)
            .ok_or_else(|| format!("Unknown element symbol '{sym}'."))?;
        let mass = el.atomic_mass * f64::from(count);
        molar_mass += mass;
        raw_parts.push((sym.clone(), el.name.to_owned(), count, mass));
    }

    let mut fractions: Vec<ElementFraction> = raw_parts
        .into_iter()
        .map(|(symbol, name, count, mass)| ElementFraction {
            symbol,
            name,
            count,
            mass,
            percent: if molar_mass > 0.0 {
                (mass / molar_mass) * 100.0
            } else {
                0.0
            },
        })
        .collect();
    fractions.sort_by(|a, b| {
        b.percent
            .total_cmp(&a.percent)
            .then_with(|| a.symbol.cmp(&b.symbol))
    });

    Ok(ParsedFormula {
        raw,
        canonical,
        phase,
        atoms,
        charge,
        molar_mass,
        fractions,
    })
}

// ---------------------------------------------------------------------------
// Equation parsing
// ---------------------------------------------------------------------------

fn find_arrow(input: &str) -> Result<(usize, usize, bool), String> {
    const ARROWS: &[(&str, bool)] = &[
        ("<=>", true),
        ("<->", true),
        ("⇌", true),
        ("-->", false),
        ("->", false),
        ("=>", false),
        ("→", false),
        ("=", false),
    ];

    let mut found: Option<(usize, usize, bool)> = None;
    let mut idx = 0;
    while idx < input.len() {
        let slice = &input[idx..];
        let matched = ARROWS.iter().find(|&&(tok, _)| slice.starts_with(tok));
        if let Some(&(tok, reversible)) = matched {
            if found.is_some() {
                return Err("Equation must contain exactly one reaction arrow.".to_owned());
            }
            found = Some((idx, idx + tok.len(), reversible));
            idx += tok.len();
        } else {
            let ch_len = slice.chars().next().map_or(1, char::len_utf8);
            idx += ch_len;
        }
    }

    found.ok_or_else(|| "Missing reaction arrow (use ->, =>, =, or <=>).".to_owned())
}

fn is_preceded_by_caret_charge(buf: &str) -> bool {
    let bytes = buf.as_bytes();
    let mut i = bytes.len();
    while i > 0 && bytes[i - 1].is_ascii_digit() {
        i -= 1;
    }
    i > 0 && bytes[i - 1] == b'^'
}

fn split_equation_side(side: &str) -> Result<Vec<&str>, String> {
    let trimmed = side.trim();
    if trimmed.is_empty() {
        return Err("Both sides of the reaction equation must contain at least one species.".to_owned());
    }

    let mut terms = Vec::new();
    let mut start = 0;
    let mut brace_depth: usize = 0;

    for (idx, ch) in trimmed.char_indices() {
        match ch {
            '{' => brace_depth += 1,
            '}' => brace_depth = brace_depth.saturating_sub(1),
            '+' if brace_depth == 0 => {
                let buf = &trimmed[start..idx];
                let rest = &trimmed[idx + 1..];
                let attached = !buf.is_empty() && !buf.ends_with(char::is_whitespace);
                if attached {
                    let rest_trim = rest.trim_start();
                    if is_preceded_by_caret_charge(buf)
                        || rest_trim.is_empty()
                        || rest_trim.starts_with('+')
                        || starts_with_phase_tag(rest_trim)
                    {
                        continue;
                    }
                }
                let piece = buf.trim();
                if piece.is_empty() {
                    return Err("Empty species next to '+' separator.".to_owned());
                }
                terms.push(piece);
                start = idx + 1;
            }
            _ => {}
        }
    }

    let last = trimmed[start..].trim();
    if last.is_empty() {
        return Err("Trailing '+' with missing species.".to_owned());
    }
    terms.push(last);
    Ok(terms)
}

fn parse_term_spec(raw_term: &str) -> Result<TermSpec, String> {
    let term = raw_term.trim();
    if term.is_empty() {
        return Err("Empty reaction species.".to_owned());
    }

    let digit_len = term.bytes().take_while(u8::is_ascii_digit).count();
    let (hint_coeff, body_with_phase) = if digit_len > 0 {
        let after = &term[digit_len..];
        let starts_electron = after == "e-"
            || after.starts_with("e^-")
            || after.starts_with("e⁻");
        let starts_formula = after.starts_with(char::is_whitespace)
            || after
                .as_bytes()
                .first()
                .is_some_and(|b| b.is_ascii_uppercase() || *b == b'(' || *b == b'[')
            || starts_electron;
        if starts_formula {
            let coeff: u64 = term[..digit_len]
                .parse()
                .map_err(|_| format!("Leading coefficient overflow in '{term}'."))?;
            if coeff == 0 {
                return Err(format!("Leading coefficient must be positive in '{term}'."));
            }
            let rest = after.trim_start();
            if rest.is_empty() {
                return Err(format!("Missing chemical formula after coefficient '{coeff}'."));
            }
            (Some(coeff), rest)
        } else {
            (None, term)
        }
    } else {
        (None, term)
    };

    let (formula_no_phase, phase) = split_trailing_phase(body_with_phase);
    let formula = formula_no_phase.trim().to_owned();
    let canonical = canonical_formula(&formula);
    if canonical.is_empty() {
        return Err(format!("Missing chemical formula in term '{term}'."));
    }

    Ok(TermSpec {
        formula,
        canonical,
        phase,
        hint_coeff,
    })
}

pub fn parse_equation(input: &str) -> Result<ParsedEquation, String> {
    let (arrow_start, arrow_end, reversible) = find_arrow(input)?;
    let left_raw = &input[..arrow_start];
    let right_raw = &input[arrow_end..];

    let reactants = split_equation_side(left_raw)?
        .into_iter()
        .map(parse_term_spec)
        .collect::<Result<Vec<_>, _>>()?;
    let products = split_equation_side(right_raw)?
        .into_iter()
        .map(parse_term_spec)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(ParsedEquation {
        reactants,
        products,
        reversible,
    })
}

// ---------------------------------------------------------------------------
// Exact checked i128 rational arithmetic & RREF equation balancer
// ---------------------------------------------------------------------------

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn lcm_u128(a: u128, b: u128) -> Result<u128, String> {
    if a == 0 || b == 0 {
        return Ok(0);
    }
    let g = gcd_u128(a, b);
    (a / g)
        .checked_mul(b)
        .ok_or_else(|| "Integer overflow while scaling stoichiometric denominators.".to_owned())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Ratio {
    num: i128,
    den: i128,
}

impl Ratio {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };

    fn from_i128(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    fn new(num: i128, den: i128) -> Result<Self, String> {
        if den == 0 {
            return Err("Division by zero in stoichiometry solver.".to_owned());
        }
        if num == 0 {
            return Ok(Self::ZERO);
        }
        let neg = (num < 0) ^ (den < 0);
        let a = num.unsigned_abs();
        let b = den.unsigned_abs();
        let g = gcd_u128(a, b);
        let rn = a / g;
        let rd = b / g;
        let den_i = i128::try_from(rd)
            .map_err(|_| "Integer overflow while normalizing rational denominator.".to_owned())?;
        let num_i = if neg {
            if rn == (i128::MAX as u128) + 1 {
                i128::MIN
            } else {
                -i128::try_from(rn)
                    .map_err(|_| "Integer overflow while normalizing rational numerator.".to_owned())?
            }
        } else {
            i128::try_from(rn)
                .map_err(|_| "Integer overflow while normalizing rational numerator.".to_owned())?
        };
        Ok(Self {
            num: num_i,
            den: den_i,
        })
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    fn neg(self) -> Result<Self, String> {
        let num = self
            .num
            .checked_neg()
            .ok_or_else(|| "Integer overflow while negating stoichiometry entry.".to_owned())?;
        Ok(Self { num, den: self.den })
    }

    fn add(self, rhs: Self) -> Result<Self, String> {
        if self.is_zero() {
            return Ok(rhs);
        }
        if rhs.is_zero() {
            return Ok(self);
        }
        let g = gcd_u128(self.den as u128, rhs.den as u128) as i128;
        let l_scale = rhs.den / g;
        let r_scale = self.den / g;
        let left = self
            .num
            .checked_mul(l_scale)
            .ok_or_else(|| "Integer overflow during stoichiometry row reduction.".to_owned())?;
        let right = rhs
            .num
            .checked_mul(r_scale)
            .ok_or_else(|| "Integer overflow during stoichiometry row reduction.".to_owned())?;
        let num = left
            .checked_add(right)
            .ok_or_else(|| "Integer overflow during stoichiometry row reduction.".to_owned())?;
        let den = (self.den / g)
            .checked_mul(rhs.den)
            .ok_or_else(|| "Integer overflow during stoichiometry row reduction.".to_owned())?;
        Self::new(num, den)
    }

    fn sub(self, rhs: Self) -> Result<Self, String> {
        self.add(rhs.neg()?)
    }

    fn mul(self, rhs: Self) -> Result<Self, String> {
        if self.is_zero() || rhs.is_zero() {
            return Ok(Self::ZERO);
        }
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den as u128) as i128;
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den as u128) as i128;
        let num = (self.num / g1)
            .checked_mul(rhs.num / g2)
            .ok_or_else(|| "Integer overflow during stoichiometry multiplication.".to_owned())?;
        let den = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or_else(|| "Integer overflow during stoichiometry multiplication.".to_owned())?;
        Self::new(num, den)
    }

    fn div(self, rhs: Self) -> Result<Self, String> {
        if rhs.is_zero() {
            return Err("Division by zero during stoichiometry row reduction.".to_owned());
        }
        let inv = Self::new(rhs.den, rhs.num)?;
        self.mul(inv)
    }

    fn complexity(self) -> u128 {
        self.num.unsigned_abs().saturating_add(self.den as u128)
    }
}

fn infer_default_phase(canonical: &str) -> Phase {
    if canonical == "e^-" {
        return Phase::Unknown;
    }
    if let Some(sub) = substances::best_by_formula(canonical, None) {
        if sub.phase != Phase::Unknown {
            return sub.phase;
        }
    }
    if let Some(el) = elements::by_symbol(canonical) {
        return el.phase_stp;
    }
    match canonical {
        "H2" | "N2" | "O2" | "F2" | "Cl2" => Phase::Gas,
        "Br2" => Phase::Liquid,
        "I2" => Phase::Solid,
        _ => Phase::Unknown,
    }
}

fn reduce_positive_vector(raw: &[i128]) -> Result<Option<(Vec<u64>, u128)>, String> {
    if raw.iter().any(|&v| v <= 0) {
        return Ok(None);
    }
    let mut g = 0u128;
    for &v in raw {
        g = gcd_u128(g, v as u128);
    }
    if g == 0 {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(raw.len());
    let mut sum = 0u128;
    for &v in raw {
        let reduced = (v as u128) / g;
        let coeff = u64::try_from(reduced)
            .map_err(|_| "Balanced stoichiometric coefficient exceeds u64 range.".to_owned())?;
        out.push(coeff);
        sum = sum.saturating_add(reduced);
    }
    Ok(Some((out, sum)))
}

fn combine_basis(basis: &[Vec<i128>], weights: &[i128]) -> Result<Option<Vec<i128>>, String> {
    let cols = basis[0].len();
    let mut acc = vec![0i128; cols];
    for (vec, &w) in basis.iter().zip(weights.iter()) {
        if w == 0 {
            continue;
        }
        for (slot, &entry) in acc.iter_mut().zip(vec.iter()) {
            let Some(prod) = entry.checked_mul(w) else {
                return Ok(None);
            };
            let Some(next) = slot.checked_add(prod) else {
                return Ok(None);
            };
            *slot = next;
        }
    }
    Ok(Some(acc))
}

fn search_positive_combination(basis: &[Vec<i128>]) -> Result<Option<Vec<u64>>, String> {
    let dim = basis.len();
    let mut best: Option<(Vec<u64>, u128)> = None;

    let mut consider = |weights: &[i128]| -> Result<(), String> {
        if let Some(vec) = combine_basis(basis, weights)? {
            if let Some(cand) = reduce_positive_vector(&vec)? {
                if best.as_ref().is_none_or(|(_, bs)| cand.1 < *bs) {
                    best = Some(cand);
                }
            }
            if let Some(neg_vec) = vec.iter().map(|v| v.checked_neg()).collect::<Option<Vec<_>>>() {
                if let Some(cand) = reduce_positive_vector(&neg_vec)? {
                    if best.as_ref().is_none_or(|(_, bs)| cand.1 < *bs) {
                        best = Some(cand);
                    }
                }
            }
        }
        Ok(())
    };

    let all_ones = vec![1i128; dim];
    consider(&all_ones)?;

    let bound: i128 = match dim {
        2 => 24,
        3 => 6,
        4 => 3,
        _ => 0,
    };

    if bound > 0 {
        fn recurse(
            idx: usize,
            dim: usize,
            bound: i128,
            weights: &mut Vec<i128>,
            consider: &mut impl FnMut(&[i128]) -> Result<(), String>,
        ) -> Result<(), String> {
            if idx == dim {
                if weights.iter().any(|&w| w != 0) {
                    consider(weights)?;
                }
                return Ok(());
            }
            let lo = if idx == 0 { 0 } else { -bound };
            for w in lo..=bound {
                weights.push(w);
                recurse(idx + 1, dim, bound, weights, consider)?;
                weights.pop();
            }
            Ok(())
        }
        let mut weights = Vec::with_capacity(dim);
        recurse(0, dim, bound, &mut weights, &mut consider)?;
    } else if dim <= 10 {
        let total = 1usize << (dim - 1);
        let mut weights = vec![1i128; dim];
        for mask in 0..total {
            for (bit, slot) in weights.iter_mut().enumerate().skip(1) {
                *slot = if (mask >> (bit - 1)) & 1 == 0 { 1 } else { -1 };
            }
            consider(&weights)?;
        }
    }

    Ok(best.map(|(v, _)| v))
}

fn describe_one_sided_elements(
    left: &BTreeSet<String>,
    right: &BTreeSet<String>,
) -> Option<String> {
    let only_left: Vec<&str> = left.difference(right).map(String::as_str).collect();
    let only_right: Vec<&str> = right.difference(left).map(String::as_str).collect();
    let mut parts = Vec::new();
    if !only_left.is_empty() {
        parts.push(format!("only on reactant side: {}", only_left.join(", ")));
    }
    if !only_right.is_empty() {
        parts.push(format!("only on product side: {}", only_right.join(", ")));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("; "))
    }
}

struct PreparedTerm {
    parsed: ParsedFormula,
    phase: Phase,
}

fn prepare_side(side: &[(&str, &str)], side_label: &str) -> Result<Vec<PreparedTerm>, String> {
    if side.is_empty() {
        return Err(format!("Equation requires at least one {side_label}."));
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(side.len());
    for &(raw_formula, phase_code) in side {
        let parsed = parse_formula(raw_formula)
            .map_err(|e| format!("Invalid {side_label} '{raw_formula}': {e}"))?;
        if !seen.insert(parsed.canonical.clone()) {
            return Err(format!(
                "Duplicate {side_label} '{}' on the same side of the equation.",
                parsed.canonical
            ));
        }
        let phase = if !phase_code.trim().is_empty() {
            Phase::from_code(phase_code)
        } else if let Some(inline_phase) = parsed.phase {
            inline_phase
        } else {
            infer_default_phase(&parsed.canonical)
        };
        out.push(PreparedTerm { parsed, phase });
    }
    Ok(out)
}

pub fn balance_species(
    reactants: &[(&str, &str)],
    products: &[(&str, &str)],
    reversible: bool,
) -> Result<BalancedEquation, String> {
    let left_terms = prepare_side(reactants, "reactant")?;
    let right_terms = prepare_side(products, "product")?;
    let n_left = left_terms.len();
    let n_right = right_terms.len();
    let cols = n_left + n_right;

    let mut left_elems = BTreeSet::new();
    let mut right_elems = BTreeSet::new();
    for t in &left_terms {
        left_elems.extend(t.parsed.atoms.keys().cloned());
    }
    for t in &right_terms {
        right_elems.extend(t.parsed.atoms.keys().cloned());
    }
    let all_elems: Vec<String> = left_elems.union(&right_elems).cloned().collect();
    let has_charge = left_terms
        .iter()
        .chain(right_terms.iter())
        .any(|t| t.parsed.charge != 0);

    let rows = all_elems.len() + usize::from(has_charge);
    let mut matrix = vec![vec![Ratio::ZERO; cols]; rows];

    for (r, elem) in all_elems.iter().enumerate() {
        for (c, term) in left_terms.iter().enumerate() {
            if let Some(&cnt) = term.parsed.atoms.get(elem) {
                matrix[r][c] = Ratio::from_i128(i128::from(cnt));
            }
        }
        for (c, term) in right_terms.iter().enumerate() {
            if let Some(&cnt) = term.parsed.atoms.get(elem) {
                matrix[r][n_left + c] = Ratio::from_i128(-i128::from(cnt));
            }
        }
    }
    if has_charge {
        let r = all_elems.len();
        for (c, term) in left_terms.iter().enumerate() {
            matrix[r][c] = Ratio::from_i128(i128::from(term.parsed.charge));
        }
        for (c, term) in right_terms.iter().enumerate() {
            matrix[r][n_left + c] = Ratio::from_i128(-i128::from(term.parsed.charge));
        }
    }

    // Exact Reduced Row Echelon Form (Gauss-Jordan elimination).
    let mut pivot_cols = Vec::new();
    let mut pivot_row = 0;
    for col in 0..cols {
        if pivot_row >= rows {
            break;
        }
        let best_row = (pivot_row..rows)
            .filter(|&r| !matrix[r][col].is_zero())
            .min_by_key(|&r| matrix[r][col].complexity());
        let Some(chosen) = best_row else {
            continue;
        };
        if chosen != pivot_row {
            matrix.swap(chosen, pivot_row);
        }
        let pivot = matrix[pivot_row][col];
        for c in col..cols {
            matrix[pivot_row][c] = matrix[pivot_row][c].div(pivot)?;
        }
        for r in 0..rows {
            if r == pivot_row || matrix[r][col].is_zero() {
                continue;
            }
            let factor = matrix[r][col];
            matrix[r][col] = Ratio::ZERO;
            for c in (col + 1)..cols {
                let prod = factor.mul(matrix[pivot_row][c])?;
                matrix[r][c] = matrix[r][c].sub(prod)?;
            }
        }
        pivot_cols.push(col);
        pivot_row += 1;
    }

    let free_cols: Vec<usize> = (0..cols).filter(|c| !pivot_cols.contains(c)).collect();
    let nullity = free_cols.len();
    let one_sided_hint = describe_one_sided_elements(&left_elems, &right_elems);

    if nullity == 0 {
        return match one_sided_hint {
            Some(detail) => Err(format!("Cannot balance equation — elements {detail}.")),
            None => Err("Cannot balance equation — no non-zero stoichiometric solution exists (check formulas and charges).".to_owned()),
        };
    }

    // Extract primitive integer nullspace basis vectors.
    let mut basis = Vec::with_capacity(nullity);
    for &fc in &free_cols {
        let mut rat_vec = vec![Ratio::ZERO; cols];
        rat_vec[fc] = Ratio::ONE;
        for (row_idx, &pc) in pivot_cols.iter().enumerate() {
            rat_vec[pc] = matrix[row_idx][fc].neg()?;
        }
        let mut scale = 1u128;
        for &val in &rat_vec {
            scale = lcm_u128(scale, val.den as u128)?;
        }
        let mut int_vec = Vec::with_capacity(cols);
        let mut g = 0u128;
        for &val in &rat_vec {
            let mult = i128::try_from(scale / (val.den as u128))
                .map_err(|_| "Integer overflow while constructing nullspace basis.".to_owned())?;
            let scaled = val
                .num
                .checked_mul(mult)
                .ok_or_else(|| "Integer overflow while constructing nullspace basis.".to_owned())?;
            g = gcd_u128(g, scaled.unsigned_abs());
            int_vec.push(scaled);
        }
        if g > 1 {
            let gi = i128::try_from(g)
                .map_err(|_| "Integer overflow while simplifying basis vector.".to_owned())?;
            for v in &mut int_vec {
                *v /= gi;
            }
        }
        basis.push(int_vec);
    }

    let all_names: Vec<&str> = left_terms
        .iter()
        .chain(right_terms.iter())
        .map(|t| t.parsed.canonical.as_str())
        .collect();

    let (coeffs, note) = if nullity == 1 {
        let mut vec = basis.pop().unwrap();
        if vec.iter().find(|&&v| v != 0).is_some_and(|&first| first < 0) {
            for v in &mut vec {
                *v = v
                    .checked_neg()
                    .ok_or_else(|| "Integer overflow while orienting balance vector.".to_owned())?;
            }
        }
        let zeros: Vec<&str> = vec
            .iter()
            .enumerate()
            .filter(|(_, &v)| v == 0)
            .map(|(i, _)| all_names[i])
            .collect();
        let negs: Vec<&str> = vec
            .iter()
            .enumerate()
            .filter(|(_, &v)| v < 0)
            .map(|(i, _)| all_names[i])
            .collect();
        if !zeros.is_empty() || !negs.is_empty() {
            let mut msg = String::from("Cannot balance with all positive coefficients");
            if !zeros.is_empty() {
                msg.push_str(&format!("; cannot participate: {}", zeros.join(", ")));
            }
            if !negs.is_empty() {
                msg.push_str(&format!("; wrong side of arrow: {}", negs.join(", ")));
            }
            if let Some(detail) = one_sided_hint {
                msg.push_str(&format!(" ({detail})"));
            }
            msg.push('.');
            return Err(msg);
        }
        let (reduced, _) = reduce_positive_vector(&vec)?
            .ok_or_else(|| "Failed to extract positive coefficients.".to_owned())?;
        (reduced, None)
    } else {
        let Some(found) = search_positive_combination(&basis)? else {
            let suffix = one_sided_hint
                .map(|d| format!(" ({d})"))
                .unwrap_or_default();
            return Err(format!(
                "Equation has {nullity} independent degrees of freedom, and no strictly positive integer balance was found{suffix}."
            ));
        };
        (
            found,
            Some(format!(
                "Multiple independent balanced stoichiometries exist (degrees of freedom: {nullity}); showing one valid solution."
            )),
        )
    };

    // Independent invariant verification of atom and charge conservation.
    let mut left_check: BTreeMap<&str, u128> = BTreeMap::new();
    let mut right_check: BTreeMap<&str, u128> = BTreeMap::new();
    let mut left_charge: i128 = 0;
    let mut right_charge: i128 = 0;

    for (i, term) in left_terms.iter().enumerate() {
        let c = coeffs[i];
        if c == 0 {
            return Err("Internal verification failed: zero reactant coefficient.".to_owned());
        }
        for (sym, &cnt) in &term.parsed.atoms {
            let add = u128::from(c)
                .checked_mul(u128::from(cnt))
                .ok_or_else(|| "Overflow during atom balance check.".to_owned())?;
            let slot = left_check.entry(sym.as_str()).or_insert(0);
            *slot = slot
                .checked_add(add)
                .ok_or_else(|| "Overflow during atom balance check.".to_owned())?;
        }
        let dq = i128::from(c)
            .checked_mul(i128::from(term.parsed.charge))
            .ok_or_else(|| "Overflow during charge balance check.".to_owned())?;
        left_charge = left_charge
            .checked_add(dq)
            .ok_or_else(|| "Overflow during charge balance check.".to_owned())?;
    }
    for (i, term) in right_terms.iter().enumerate() {
        let c = coeffs[n_left + i];
        if c == 0 {
            return Err("Internal verification failed: zero product coefficient.".to_owned());
        }
        for (sym, &cnt) in &term.parsed.atoms {
            let add = u128::from(c)
                .checked_mul(u128::from(cnt))
                .ok_or_else(|| "Overflow during atom balance check.".to_owned())?;
            let slot = right_check.entry(sym.as_str()).or_insert(0);
            *slot = slot
                .checked_add(add)
                .ok_or_else(|| "Overflow during atom balance check.".to_owned())?;
        }
        let dq = i128::from(c)
            .checked_mul(i128::from(term.parsed.charge))
            .ok_or_else(|| "Overflow during charge balance check.".to_owned())?;
        right_charge = right_charge
            .checked_add(dq)
            .ok_or_else(|| "Overflow during charge balance check.".to_owned())?;
    }
    if left_check != right_check || left_charge != right_charge {
        return Err("Internal stoichiometry verification failed (conservation mismatch).".to_owned());
    }

    let build_terms = |terms: Vec<PreparedTerm>, offset: usize| -> Vec<BalancedTerm> {
        terms
            .into_iter()
            .enumerate()
            .map(|(i, t)| BalancedTerm {
                formula: t.parsed.canonical.clone(),
                canonical: t.parsed.canonical,
                phase: t.phase,
                coeff: coeffs[offset + i],
                molar_mass: t.parsed.molar_mass,
                charge: t.parsed.charge,
            })
            .collect()
    };

    Ok(BalancedEquation {
        reactants: build_terms(left_terms, 0),
        products: build_terms(right_terms, n_left),
        reversible,
        nullity,
        note,
    })
}

pub fn balance_equation_str(input: &str) -> Result<BalancedEquation, String> {
    let parsed = parse_equation(input)?;
    let reacts: Vec<(&str, &str)> = parsed
        .reactants
        .iter()
        .map(|t| (t.canonical.as_str(), t.phase.map_or("", Phase::code)))
        .collect();
    let prods: Vec<(&str, &str)> = parsed
        .products
        .iter()
        .map(|t| (t.canonical.as_str(), t.phase.map_or("", Phase::code)))
        .collect();
    balance_species(&reacts, &prods, parsed.reversible)
}

// ---------------------------------------------------------------------------
// Curated reaction matching
// ---------------------------------------------------------------------------

fn build_hydrate_note(
    r_exact: &BTreeSet<String>,
    r_stripped: &BTreeSet<String>,
    hydrated_inputs: &BTreeMap<String, String>,
) -> Option<String> {
    let notes: Vec<String> = r_stripped
        .iter()
        .filter_map(|base| {
            let orig = hydrated_inputs.get(base)?;
            if r_exact.contains(orig) {
                None
            } else {
                Some(format!("{orig} matched as anhydrous {base}"))
            }
        })
        .collect();
    if notes.is_empty() {
        None
    } else {
        Some(notes.join("; "))
    }
}

struct IndexedRxn {
    r_exact: BTreeSet<String>,
    r_stripped: BTreeSet<String>,
    stripped_to_rxn: BTreeMap<String, String>,
    aq_count: usize,
}

struct MatchIndex {
    rxns: std::sync::Arc<Vec<&'static ReactionDef>>,
    entries: Vec<IndexedRxn>,
    by_stripped: std::collections::HashMap<String, Vec<usize>>,
}

static MATCH_INDEX: std::sync::OnceLock<std::sync::RwLock<(u64, std::sync::Arc<MatchIndex>)>> =
    std::sync::OnceLock::new();

fn build_match_index() -> std::sync::Arc<MatchIndex> {
    let rxns = reactions::all();
    let mut entries = Vec::with_capacity(rxns.len());
    let mut by_stripped: std::collections::HashMap<String, Vec<usize>> =
        std::collections::HashMap::with_capacity(2048);

    for (idx, &rxn) in rxns.iter().enumerate() {
        let mut r_exact = BTreeSet::new();
        let mut r_stripped = BTreeSet::new();
        let mut stripped_to_rxn = BTreeMap::new();
        let mut aq_count = 0usize;

        for &(formula, phase_code) in rxn.reactants {
            let canon = canonical_formula(formula);
            let stripped = strip_hydrate(&canon);
            stripped_to_rxn
                .entry(stripped.clone())
                .or_insert_with(|| canon.clone());
            r_exact.insert(canon);
            r_stripped.insert(stripped);
            if Phase::from_code(phase_code) == Phase::Aqueous {
                aq_count += 1;
            }
        }
        for f in &r_stripped {
            by_stripped.entry(f.clone()).or_default().push(idx);
        }
        entries.push(IndexedRxn {
            r_exact,
            r_stripped,
            stripped_to_rxn,
            aq_count,
        });
    }
    std::sync::Arc::new(MatchIndex {
        rxns,
        entries,
        by_stripped,
    })
}

fn match_index() -> std::sync::Arc<MatchIndex> {
    let ver = reactions::version();
    let lock = MATCH_INDEX.get_or_init(|| std::sync::RwLock::new((ver, build_match_index())));
    {
        let guard = lock.read().unwrap();
        if guard.0 == ver {
            return std::sync::Arc::clone(&guard.1);
        }
    }
    let mut guard = lock.write().unwrap();
    if guard.0 != ver {
        guard.0 = ver;
        guard.1 = build_match_index();
    }
    std::sync::Arc::clone(&guard.1)
}

pub fn match_reactions(reactant_formulas: &[String]) -> ReactionMatches {
    let mut user_exact = BTreeSet::new();
    let mut user_stripped = BTreeSet::new();
    let mut hydrated_inputs = BTreeMap::new();

    for raw in reactant_formulas {
        let canon = canonical_formula(raw);
        if canon.is_empty() {
            continue;
        }
        let stripped = strip_hydrate(&canon);
        if stripped != canon {
            hydrated_inputs
                .entry(stripped.clone())
                .or_insert_with(|| canon.clone());
        }
        user_exact.insert(canon);
        user_stripped.insert(stripped);
    }

    if user_exact.is_empty() {
        return ReactionMatches {
            exact: Vec::new(),
            subset: Vec::new(),
            suggestions: Vec::new(),
        };
    }

    let mut user_no_h2o = user_stripped.clone();
    let has_water = user_no_h2o.remove("H2O");

    let mindex = match_index();
    let rxns = &mindex.rxns;
    let mut seen = vec![false; rxns.len()];
    let mut candidates = Vec::new();
    for f in &user_stripped {
        if let Some(list) = mindex.by_stripped.get(f) {
            for &idx in list {
                if !seen[idx] {
                    seen[idx] = true;
                    candidates.push(idx);
                }
            }
        }
    }

    let mut exact = Vec::new();
    let mut subset = Vec::new();
    // Sort suggestion candidates before calling balance_species to keep matching <1ms at 5,000+ presets.
    let mut sug_cands: Vec<(usize, usize, usize, usize)> = Vec::new();

    for idx in candidates {
        let rxn = rxns[idx];
        let ir = &mindex.entries[idx];
        if ir.r_stripped.is_empty() {
            continue;
        }

        if ir.r_exact == user_exact {
            if let Ok(balanced) = balance_species(rxn.reactants, rxn.products, rxn.reversible) {
                exact.push(ReactionMatch {
                    reaction: rxn,
                    balanced,
                    spectators: Vec::new(),
                    missing: Vec::new(),
                    hydrated_note: None,
                });
            }
            continue;
        }

        if ir.r_stripped == user_stripped {
            if let Ok(balanced) = balance_species(rxn.reactants, rxn.products, rxn.reversible) {
                exact.push(ReactionMatch {
                    reaction: rxn,
                    balanced,
                    spectators: Vec::new(),
                    missing: Vec::new(),
                    hydrated_note: build_hydrate_note(&ir.r_exact, &ir.r_stripped, &hydrated_inputs),
                });
            }
            continue;
        }

        if has_water
            && ir.aq_count >= 2
            && !ir.r_stripped.contains("H2O")
            && ir.r_stripped == user_no_h2o
        {
            if let Ok(balanced) = balance_species(rxn.reactants, rxn.products, rxn.reversible) {
                exact.push(ReactionMatch {
                    reaction: rxn,
                    balanced,
                    spectators: vec!["H2O".to_owned()],
                    missing: Vec::new(),
                    hydrated_note: build_hydrate_note(&ir.r_exact, &ir.r_stripped, &hydrated_inputs),
                });
            }
            continue;
        }

        if ir.r_exact.is_subset(&user_exact) && ir.r_exact.len() < user_exact.len() {
            if let Ok(balanced) = balance_species(rxn.reactants, rxn.products, rxn.reversible) {
                let spectators = user_exact.difference(&ir.r_exact).cloned().collect();
                subset.push(ReactionMatch {
                    reaction: rxn,
                    balanced,
                    spectators,
                    missing: Vec::new(),
                    hydrated_note: None,
                });
            }
            continue;
        }

        if ir.r_stripped.is_subset(&user_stripped) && ir.r_stripped.len() < user_stripped.len() {
            if let Ok(balanced) = balance_species(rxn.reactants, rxn.products, rxn.reversible) {
                let spectators = user_stripped
                    .difference(&ir.r_stripped)
                    .map(|s| hydrated_inputs.get(s).cloned().unwrap_or_else(|| s.clone()))
                    .collect();
                subset.push(ReactionMatch {
                    reaction: rxn,
                    balanced,
                    spectators,
                    missing: Vec::new(),
                    hydrated_note: build_hydrate_note(&ir.r_exact, &ir.r_stripped, &hydrated_inputs),
                });
            }
            continue;
        }

        let overlap = user_stripped.intersection(&ir.r_stripped).count();
        let miss_len = ir.r_stripped.len().saturating_sub(overlap);
        let qualifies = overlap > 0
            && miss_len > 0
            && (user_stripped.is_subset(&ir.r_stripped)
                || (user_stripped.len() >= 2
                    && overlap >= user_stripped.len() - 1
                    && miss_len <= 2));
        if qualifies {
            let spec_len = user_stripped.len().saturating_sub(overlap);
            sug_cands.push((miss_len, overlap, spec_len, idx));
        }
    }

    exact.sort_by(|a, b| {
        a.hydrated_note
            .is_some()
            .cmp(&b.hydrated_note.is_some())
            .then_with(|| a.spectators.len().cmp(&b.spectators.len()))
            .then_with(|| a.reaction.name.cmp(b.reaction.name))
    });

    subset.sort_by(|a, b| {
        b.balanced
            .reactants
            .len()
            .cmp(&a.balanced.reactants.len())
            .then_with(|| a.spectators.len().cmp(&b.spectators.len()))
            .then_with(|| a.hydrated_note.is_some().cmp(&b.hydrated_note.is_some()))
            .then_with(|| a.reaction.name.cmp(b.reaction.name))
    });
    subset.truncate(30);

    sug_cands.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.cmp(&b.2))
            .then_with(|| rxns[a.3].name.cmp(rxns[b.3].name))
    });
    let mut suggestions = Vec::with_capacity(20);
    for (_, _, _, idx) in sug_cands.into_iter().take(24) {
        let rxn = rxns[idx];
        let ir = &mindex.entries[idx];
        if let Ok(balanced) = balance_species(rxn.reactants, rxn.products, rxn.reversible) {
            let missing: Vec<String> = ir
                .r_stripped
                .difference(&user_stripped)
                .map(|s| ir.stripped_to_rxn.get(s).cloned().unwrap_or_else(|| s.clone()))
                .collect();
            let spectators = user_stripped
                .difference(&ir.r_stripped)
                .map(|s| hydrated_inputs.get(s).cloned().unwrap_or_else(|| s.clone()))
                .collect();
            suggestions.push(ReactionMatch {
                reaction: rxn,
                balanced,
                spectators,
                missing,
                hydrated_note: build_hydrate_note(&ir.r_exact, &ir.r_stripped, &hydrated_inputs),
            });
            if suggestions.len() >= 20 {
                break;
            }
        }
    }

    ReactionMatches {
        exact,
        subset,
        suggestions,
    }
}

// ---------------------------------------------------------------------------
// Stoichiometry, gas law, Hess's law thermodynamics, and aqueous pH/ΔT
// ---------------------------------------------------------------------------

fn lookup_exact_phase_thermo(canonical: &str, phase: Phase) -> Option<Substance> {
    substances::best_thermo_by_formula(canonical, phase)
}

fn is_reference_element(canonical: &str, phase: Phase) -> bool {
    elements::ELEMENTS.iter().any(|el| {
        elements::standard_formula(el) == canonical
            && (phase == Phase::Unknown || phase == elements::phase_at(el, 298.15))
    })
}

fn lookup_thermo(term: &BalancedTerm) -> (Option<f64>, Option<f64>) {
    if term.canonical == "e^-" {
        return (None, None);
    }
    let primary = substances::best_by_formula(&term.canonical, Some(term.phase));
    let chosen = match primary {
        Some(s) if term.phase == Phase::Unknown || s.phase == term.phase => Some(s),
        Some(_) => lookup_exact_phase_thermo(&term.canonical, term.phase),
        None => None,
    };

    let mut dhf = chosen.as_ref().and_then(|s| s.dhf_kj_mol);
    let s_val = chosen.and_then(|s| s.s_j_mol_k);
    if dhf.is_none() && is_reference_element(&term.canonical, term.phase) {
        dhf = Some(0.0);
    }
    (dhf, s_val)
}

fn lookup_condensed_density(
    canonical: &str,
    sub_id: Option<&str>,
    phase: Phase,
) -> Option<f64> {
    if !matches!(phase, Phase::Solid | Phase::Liquid | Phase::Unknown) {
        return None;
    }
    if let Some(sub) = sub_id.and_then(substances::by_id) {
        if let Some(d) = sub.density.filter(|d| d.is_finite() && *d > 0.0) {
            if phase == Phase::Unknown || sub.phase == phase {
                return Some(d);
            }
        }
    }
    let sub = substances::best_by_formula(canonical, (phase != Phase::Unknown).then_some(phase))?;
    if phase != Phase::Unknown && sub.phase != phase {
        return None;
    }
    sub.density.filter(|d| d.is_finite() && *d > 0.0)
}

fn species_final_volume_l(
    term: &BalancedTerm,
    sub_id: Option<&str>,
    final_mol: f64,
    final_g: f64,
    temp_k: f64,
    p_atm: f64,
) -> Option<f64> {
    match term.phase {
        Phase::Gas => Some(final_mol * R_ATM * temp_k / p_atm),
        Phase::Liquid | Phase::Solid => {
            let density = lookup_condensed_density(&term.canonical, sub_id, term.phase)?;
            Some((final_g / density) / 1000.0)
        }
        Phase::Aqueous | Phase::Unknown => None,
    }
}

fn effective_acid_base(canonical: &str, sub_id: Option<&str>, phase: Phase) -> AcidBase {
    let sub = sub_id
        .and_then(substances::by_id)
        .or_else(|| substances::best_by_formula(canonical, Some(phase)));
    if let Some(s) = sub {
        if phase == Phase::Solid && s.solubility == Solubility::Insoluble {
            return AcidBase::Neutral;
        }
        if !matches!(s.acid_base, AcidBase::Neutral) {
            return s.acid_base;
        }
    }
    match canonical {
        "H^+" | "H3O^+" => AcidBase::StrongAcid(1),
        "OH^-" => AcidBase::StrongBase(1),
        _ => AcidBase::Neutral,
    }
}

fn estimate_aqueous_ph(
    rows: &[SpeciesResult],
    row_sub_ids: &[Option<String>],
    row_canonicals: &[String],
    aqueous_volume_l: f64,
    buffer_phs: &[f64],
) -> Option<f64> {
    if !(aqueous_volume_l.is_finite() && aqueous_volume_l > 0.0) {
        return None;
    }

    let mut h_strong = 0.0_f64;
    let mut oh_strong = 0.0_f64;
    let mut max_weak_h = 0.0_f64;
    let mut max_weak_oh = 0.0_f64;

    for (idx, row) in rows.iter().enumerate() {
        if row.final_mol <= 0.0 {
            continue;
        }
        if matches!(row.phase, Phase::Gas) {
            continue;
        }
        let ab = effective_acid_base(&row_canonicals[idx], row_sub_ids[idx].as_deref(), row.phase);
        let conc = row.final_mol / aqueous_volume_l;
        match ab {
            AcidBase::StrongAcid(n) => h_strong += f64::from(n) * row.final_mol,
            AcidBase::StrongBase(n) => oh_strong += f64::from(n) * row.final_mol,
            AcidBase::WeakAcid(pka) if conc > 1e-7 => {
                let ka = 10.0_f64.powf(-pka);
                let h = 0.5 * (-ka + (ka * ka + 4.0 * ka * conc).sqrt());
                if h > max_weak_h {
                    max_weak_h = h;
                }
            }
            AcidBase::WeakBase(pkb) if conc > 1e-7 => {
                let kb = 10.0_f64.powf(-pkb);
                let oh = 0.5 * (-kb + (kb * kb + 4.0 * kb * conc).sqrt());
                if oh > max_weak_oh {
                    max_weak_oh = oh;
                }
            }
            _ => {}
        }
    }

    let net_c = (h_strong - oh_strong) / aqueous_volume_l;
    if !buffer_phs.is_empty() && net_c.abs() <= 0.1 {
        let avg = buffer_phs.iter().sum::<f64>() / (buffer_phs.len() as f64);
        return Some(avg.clamp(0.0, 14.0));
    }

    let ph = if net_c > 1e-6 {
        -net_c.log10()
    } else if net_c < -1e-6 {
        14.0 + (-net_c).log10()
    } else if max_weak_h > 1e-7 && max_weak_h >= max_weak_oh {
        -max_weak_h.log10()
    } else if max_weak_oh > 1e-7 {
        14.0 + max_weak_oh.log10()
    } else {
        7.0
    };
    Some(ph.clamp(0.0, 14.0))
}

pub fn calculate_experiment(req: &ExperimentRequest) -> ExperimentResult {
    let temp_c = if req.temp_c.is_finite() { req.temp_c } else { 25.0 };
    let temp_k = (temp_c + 273.15).max(1.0);
    let p_atm = if req.pressure_atm.is_finite() {
        req.pressure_atm
    } else {
        1.0
    }
    .max(1e-4);
    let yield_pct = if req.yield_pct.is_finite() {
        req.yield_pct
    } else {
        100.0
    }
    .clamp(0.0, 100.0);
    let yield_frac = yield_pct / 100.0;

    let n_react = req.balanced.reactants.len();
    let mut initial_mol = vec![0.0_f64; n_react];
    let mut labels: Vec<Option<String>> = vec![None; n_react];
    let mut react_sub_ids: Vec<Option<String>> = vec![None; n_react];
    let mut aqueous_volume_l = 0.0_f64;
    let mut buffer_phs = Vec::new();
    let mut warnings = Vec::new();

    for input in &req.inputs {
        let input_canon = canonical_formula(&input.formula);
        if input_canon.is_empty() {
            continue;
        }
        let input_stripped = strip_hydrate(&input_canon);
        let matched_idx = req
            .balanced
            .reactants
            .iter()
            .position(|t| t.canonical == input_canon)
            .or_else(|| {
                req.balanced
                    .reactants
                    .iter()
                    .position(|t| strip_hydrate(&t.canonical) == input_stripped)
            });

        let by_id_sub = input.substance_id.as_deref().and_then(substances::by_id);
        if !input.amount.is_finite() || input.amount < 0.0 {
            warnings.push(format!("Invalid amount for {}; enter a non-negative number.", input.formula));
            continue;
        }

        if let Some(sub) = by_id_sub
            .as_ref()
            .cloned()
            .or_else(|| substances::best_by_formula(&input_canon, Some(input.phase)))
        {
            if let AcidBase::Buffer(ph) = sub.acid_base {
                if input.amount > 0.0 {
                    buffer_phs.push(ph);
                }
            }
        }

        let Some(idx) = matched_idx else {
            if input.amount > 0.0
                && matches!(input.unit, QuantityUnit::Milliliters | QuantityUnit::Liters)
            {
                let vol_l = if input.unit == QuantityUnit::Milliliters {
                    input.amount / 1000.0
                } else {
                    input.amount
                };
                let is_aq = input.phase == Phase::Aqueous
                    || input.molarity.is_some_and(|m| m.is_finite() && m > 0.0)
                    || (input_canon == "H2O" && input.phase == Phase::Liquid);
                if is_aq {
                    aqueous_volume_l += vol_l;
                }
            }
            continue;
        };

        let term = &req.balanced.reactants[idx];
        if labels[idx].is_none() && !input.label.trim().is_empty() {
            labels[idx] = Some(input.label.clone());
        }
        if react_sub_ids[idx].is_none() && input.substance_id.is_some() {
            react_sub_ids[idx] = input.substance_id.clone();
        }

        if input.amount == 0.0 {
            continue;
        }

        let input_molar_mass = if input_canon != term.canonical {
            match parse_formula(&input_canon) {
                Ok(parsed) if parsed.molar_mass > 0.0 => {
                    if matches!(input.unit, QuantityUnit::Grams) {
                        warnings.push(format!(
                            "Converted {input_canon} using hydrated molar mass ({:.2} g/mol) for {}.",
                            parsed.molar_mass, term.canonical
                        ));
                    }
                    parsed.molar_mass
                }
                _ => term.molar_mass,
            }
        } else {
            term.molar_mass
        };

        let eff_phase = if input.phase != Phase::Unknown {
            input.phase
        } else {
            term.phase
        };

        let moles = match input.unit {
            QuantityUnit::Grams => {
                if input_molar_mass > 0.0 {
                    input.amount / input_molar_mass
                } else {
                    warnings.push(format!("Zero molar mass for {}; enter mol instead.", term.canonical));
                    0.0
                }
            }
            QuantityUnit::Moles => input.amount,
            QuantityUnit::Milliliters | QuantityUnit::Liters => {
                let vol_l = if input.unit == QuantityUnit::Milliliters {
                    input.amount / 1000.0
                } else {
                    input.amount
                };
                if let Some(m) = input.molarity {
                    if !m.is_finite() || m <= 0.0 {
                        warnings.push(format!("Molarity for {} must be positive.", term.canonical));
                        continue;
                    }
                }
                let eff_molarity = input
                    .molarity
                    .filter(|m| m.is_finite() && *m > 0.0)
                    .or_else(|| by_id_sub.and_then(|s| s.molarity).filter(|m| *m > 0.0));
                if let Some(m) = eff_molarity {
                    aqueous_volume_l += vol_l;
                    m * vol_l
                } else if eff_phase == Phase::Gas {
                    p_atm * vol_l / (R_ATM * temp_k)
                } else if let Some(density) =
                    lookup_condensed_density(&input_canon, input.substance_id.as_deref(), eff_phase)
                {
                    if input_canon == "H2O" && eff_phase == Phase::Liquid {
                        aqueous_volume_l += vol_l;
                    }
                    if input_molar_mass > 0.0 {
                        (vol_l * 1000.0 * density) / input_molar_mass
                    } else {
                        warnings.push(format!("Zero molar mass for {}; enter mol instead.", term.canonical));
                        0.0
                    }
                } else {
                    warnings.push(format!(
                        "No molarity or density for {}; enter g or mol",
                        term.canonical
                    ));
                    0.0
                }
            }
        };

        initial_mol[idx] += moles;
    }

    let all_present = n_react > 0 && initial_mol.iter().all(|&m| m > 0.0);
    let mut limiting_formulas = Vec::new();
    let (extent_mol, statuses) = if all_present {
        let ratios: Vec<f64> = req
            .balanced
            .reactants
            .iter()
            .enumerate()
            .map(|(i, t)| initial_mol[i] / (t.coeff as f64))
            .collect();
        let min_ratio = ratios.iter().copied().fold(f64::INFINITY, f64::min);
        let tol = min_ratio.max(1e-15) * 1e-5;
        let tied: Vec<bool> = ratios.iter().map(|&r| (r - min_ratio).abs() <= tol).collect();
        let all_tied = n_react > 1 && tied.iter().all(|&t| t);
        let statuses: Vec<SpeciesStatus> = tied
            .into_iter()
            .enumerate()
            .map(|(i, is_lim)| {
                if is_lim {
                    limiting_formulas.push(req.balanced.reactants[i].canonical.clone());
                    if all_tied {
                        SpeciesStatus::Stoichiometric
                    } else {
                        SpeciesStatus::Limiting
                    }
                } else {
                    SpeciesStatus::Excess
                }
            })
            .collect();
        (min_ratio, statuses)
    } else {
        let statuses = initial_mol
            .iter()
            .map(|&m| {
                if m > 0.0 {
                    SpeciesStatus::Excess
                } else {
                    SpeciesStatus::MissingInput
                }
            })
            .collect();
        (0.0, statuses)
    };

    let actual_extent_mol = extent_mol * yield_frac;
    let total_rows = n_react + req.balanced.products.len();
    let mut rows = Vec::with_capacity(total_rows);
    let mut row_sub_ids = Vec::with_capacity(total_rows);
    let mut row_canonicals = Vec::with_capacity(total_rows);

    for (i, term) in req.balanced.reactants.iter().enumerate() {
        let coeff_f = term.coeff as f64;
        let init_m = initial_mol[i];
        let init_g = init_m * term.molar_mass;
        let theo_m = extent_mol * coeff_f;
        let theo_g = theo_m * term.molar_mass;
        let consumed = actual_extent_mol * coeff_f;
        let raw_final = (init_m - consumed).max(0.0);
        let final_m = if raw_final <= init_m * 1e-12 {
            0.0
        } else {
            raw_final
        };
        let final_g = final_m * term.molar_mass;
        let final_volume_l = species_final_volume_l(
            term,
            react_sub_ids[i].as_deref(),
            final_m,
            final_g,
            temp_k,
            p_atm,
        );
        rows.push(SpeciesResult {
            formula: term.formula.clone(),
            label: labels[i].clone().unwrap_or_else(|| term.formula.clone()),
            is_product: false,
            phase: term.phase,
            coeff: term.coeff,
            molar_mass: term.molar_mass,
            initial_mol: init_m,
            initial_g: init_g,
            delta_mol: -consumed,
            delta_g: -consumed * term.molar_mass,
            final_mol: final_m,
            final_g,
            theoretical_mol: theo_m,
            theoretical_g: theo_g,
            final_volume_l,
            status: statuses[i],
        });
        row_sub_ids.push(react_sub_ids[i].clone());
        row_canonicals.push(term.canonical.clone());
    }

    let mut total_gas_produced_l = 0.0_f64;
    for term in &req.balanced.products {
        let coeff_f = term.coeff as f64;
        let theo_m = extent_mol * coeff_f;
        let theo_g = theo_m * term.molar_mass;
        let produced_m = actual_extent_mol * coeff_f;
        let produced_g = produced_m * term.molar_mass;
        let final_volume_l =
            species_final_volume_l(term, None, produced_m, produced_g, temp_k, p_atm);
        if term.phase == Phase::Gas {
            total_gas_produced_l += produced_m * R_ATM * temp_k / p_atm;
        }
        rows.push(SpeciesResult {
            formula: term.formula.clone(),
            label: term.formula.clone(),
            is_product: true,
            phase: term.phase,
            coeff: term.coeff,
            molar_mass: term.molar_mass,
            initial_mol: 0.0,
            initial_g: 0.0,
            delta_mol: produced_m,
            delta_g: produced_g,
            final_mol: produced_m,
            final_g: produced_g,
            theoretical_mol: theo_m,
            theoretical_g: theo_g,
            final_volume_l,
            status: SpeciesStatus::Product,
        });
        row_sub_ids.push(None);
        row_canonicals.push(term.canonical.clone());
    }

    // Hess's law thermodynamics.
    let mut dh_sum = 0.0_f64;
    let mut dh_complete =
        !req.balanced.reactants.is_empty() && !req.balanced.products.is_empty();
    let mut ds_sum = 0.0_f64;
    let mut ds_complete = dh_complete;

    for term in &req.balanced.reactants {
        let (dhf, s_val) = lookup_thermo(term);
        let coeff_f = term.coeff as f64;
        match dhf {
            Some(v) => dh_sum -= coeff_f * v,
            None => dh_complete = false,
        }
        match s_val {
            Some(v) => ds_sum -= coeff_f * v,
            None => ds_complete = false,
        }
    }
    for term in &req.balanced.products {
        let (dhf, s_val) = lookup_thermo(term);
        let coeff_f = term.coeff as f64;
        match dhf {
            Some(v) => dh_sum += coeff_f * v,
            None => dh_complete = false,
        }
        match s_val {
            Some(v) => ds_sum += coeff_f * v,
            None => ds_complete = false,
        }
    }

    let (dh_kj_mol, thermo_source) = if dh_complete {
        (Some(dh_sum), ThermoSource::HessLaw)
    } else if let Some(fallback) = req.fallback_dh_kj_mol.filter(|v| v.is_finite()) {
        (Some(fallback), ThermoSource::CuratedReaction)
    } else {
        (None, ThermoSource::Unavailable)
    };
    let ds_j_mol_k = ds_complete.then_some(ds_sum);
    let dg_kj_mol = match (dh_kj_mol, ds_j_mol_k) {
        (Some(dh), Some(ds)) => Some(dh - temp_k * ds / 1000.0),
        _ => None,
    };
    let total_heat_kj = dh_kj_mol.map(|dh| dh * actual_extent_mol);
    let est_delta_temp_c = if aqueous_volume_l > 0.0 {
        total_heat_kj.map(|q_kj| {
            let dt = (-q_kj * 1000.0) / (aqueous_volume_l * 1000.0 * WATER_SPECIFIC_HEAT_J_G_K);
            if dt == 0.0 { 0.0 } else { dt }
        })
    } else {
        None
    };
    let est_final_ph = estimate_aqueous_ph(
        &rows,
        &row_sub_ids,
        &row_canonicals,
        aqueous_volume_l,
        &buffer_phs,
    );

    ExperimentResult {
        balanced: req.balanced.clone(),
        rows,
        limiting_formulas,
        extent_mol,
        actual_extent_mol,
        yield_pct,
        dh_kj_mol,
        thermo_source,
        ds_j_mol_k,
        dg_kj_mol,
        total_heat_kj,
        total_gas_produced_l,
        aqueous_volume_l,
        est_delta_temp_c,
        est_final_ph,
        warnings,
    }
}

// ---------------------------------------------------------------------------
// Lab helper calculators: dilution, solution prep, empirical formula
// ---------------------------------------------------------------------------

fn validate_positive(value: f64, name: &str) -> Result<f64, String> {
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("{name} must be a finite number greater than zero."));
    }
    Ok(value)
}

pub fn solve_dilution(
    c1: Option<f64>,
    v1_ml: Option<f64>,
    c2: Option<f64>,
    v2_ml: Option<f64>,
) -> Result<DilutionResult, String> {
    if let Some(v) = c1 {
        validate_positive(v, "C1")?;
    }
    if let Some(v) = v1_ml {
        validate_positive(v, "V1")?;
    }
    if let Some(v) = c2 {
        validate_positive(v, "C2")?;
    }
    if let Some(v) = v2_ml {
        validate_positive(v, "V2")?;
    }

    let (c1, v1_ml, c2, v2_ml, solved_field) = match (c1, v1_ml, c2, v2_ml) {
        (None, Some(v1), Some(c2), Some(v2)) => (validate_positive(c2 * v2 / v1, "C1")?, v1, c2, v2, "C1"),
        (Some(c1), None, Some(c2), Some(v2)) => (c1, validate_positive(c2 * v2 / c1, "V1")?, c2, v2, "V1"),
        (Some(c1), Some(v1), None, Some(v2)) => (c1, v1, validate_positive(c1 * v1 / v2, "C2")?, v2, "C2"),
        (Some(c1), Some(v1), Some(c2), None) => (c1, v1, c2, validate_positive(c1 * v1 / c2, "V2")?, "V2"),
        _ => return Err("Leave exactly one of C1, V1, C2, or V2 blank to solve.".to_owned()),
    };

    Ok(DilutionResult {
        c1,
        v1_ml,
        c2,
        v2_ml,
        solvent_to_add_ml: v2_ml - v1_ml,
        solved_field,
    })
}

pub fn calc_solution_prep(
    formula: &str,
    target_molarity: f64,
    target_volume_ml: f64,
) -> Result<SolutionPrepResult, String> {
    let target_molarity = validate_positive(target_molarity, "Target molarity")?;
    let target_volume_ml = validate_positive(target_volume_ml, "Target volume")?;
    let parsed = parse_formula(formula)?;
    validate_positive(parsed.molar_mass, "Molar mass")?;
    let moles_needed = target_molarity * (target_volume_ml / 1000.0);
    let mass_g = moles_needed * parsed.molar_mass;
    validate_positive(mass_g, "Required mass")?;
    Ok(SolutionPrepResult {
        formula: parsed.canonical,
        molar_mass: parsed.molar_mass,
        moles_needed,
        mass_g,
        target_molarity,
        target_volume_ml,
    })
}

fn hill_order_keys(symbols: &[&'static str]) -> Vec<&'static str> {
    let has_carbon = symbols.contains(&"C");
    let mut keys = symbols.to_vec();
    keys.sort_by(|a, b| {
        if has_carbon {
            let rank = |s: &str| match s {
                "C" => 0,
                "H" => 1,
                _ => 2,
            };
            rank(a).cmp(&rank(b)).then_with(|| a.cmp(b))
        } else {
            a.cmp(b)
        }
    });
    keys
}

fn format_hill_formula(counts: &[(&str, u32)]) -> String {
    let mut s = String::new();
    for &(sym, count) in counts {
        s.push_str(sym);
        if count != 1 {
            s.push_str(&count.to_string());
        }
    }
    s
}

pub fn calc_empirical_formula(
    entries: &[(String, f64)],
    molar_mass_hint: Option<f64>,
) -> Result<EmpiricalResult, String> {
    if entries.is_empty() {
        return Err("Provide at least one element and mass/percentage.".to_owned());
    }
    let mut moles_map: BTreeMap<&'static str, f64> = BTreeMap::new();
    for (raw_sym, mass) in entries {
        let sym = raw_sym.trim();
        let el = elements::by_symbol(sym)
            .ok_or_else(|| format!("Unknown element symbol '{sym}'."))?;
        let m = validate_positive(*mass, &format!("Amount for {sym}"))?;
        *moles_map.entry(el.symbol).or_insert(0.0) += m / el.atomic_mass;
    }

    let min_mol = moles_map
        .values()
        .copied()
        .fold(f64::INFINITY, f64::min);
    if !(min_mol.is_finite() && min_mol > 0.0) {
        return Err("Element mole amounts must be positive.".to_owned());
    }

    let raw_keys: Vec<&'static str> = moles_map.keys().copied().collect();
    let ordered = hill_order_keys(&raw_keys);
    let raw_ratios: Vec<(&'static str, f64)> = ordered
        .iter()
        .map(|&sym| (sym, moles_map[sym] / min_mol))
        .collect();

    let mut chosen_counts: Vec<u32> = Vec::new();
    let mut best_err = f64::INFINITY;
    for mult in 1u32..=12 {
        let mut candidate = Vec::with_capacity(raw_ratios.len());
        let mut max_err = 0.0_f64;
        for &(_, raw) in &raw_ratios {
            let scaled = raw * f64::from(mult);
            if !scaled.is_finite() || scaled > f64::from(u32::MAX / 2) {
                return Err("Element ratio is too extreme to express as a small integer formula.".to_owned());
            }
            let rounded = scaled.round().max(1.0) as u32;
            let err = (scaled - f64::from(rounded)).abs();
            if err > max_err {
                max_err = err;
            }
            candidate.push(rounded);
        }
        if max_err <= 0.08 {
            chosen_counts = candidate;
            break;
        }
        if max_err < best_err {
            best_err = max_err;
            chosen_counts = candidate;
        }
    }

    let mut g = 0u128;
    for &c in &chosen_counts {
        g = gcd_u128(g, u128::from(c));
    }
    if g > 1 {
        let g32 = g as u32;
        for c in &mut chosen_counts {
            *c /= g32;
        }
    }

    let pairs: Vec<(&str, u32)> = raw_ratios
        .iter()
        .zip(chosen_counts.iter())
        .map(|(&(sym, _), &cnt)| (sym, cnt))
        .collect();
    let empirical_formula = format_hill_formula(&pairs);
    let empirical_mass: f64 = pairs
        .iter()
        .map(|&(sym, cnt)| elements::by_symbol(sym).unwrap().atomic_mass * f64::from(cnt))
        .sum();
    let ratios = raw_ratios
        .iter()
        .zip(chosen_counts.iter())
        .map(|(&(sym, raw), &cnt)| (sym.to_owned(), raw, cnt))
        .collect();

    let (molecular_formula, multiplier) = if let Some(hint) = molar_mass_hint {
        let hint = validate_positive(hint, "Molar mass hint")?;
        let ratio = hint / empirical_mass;
        if ratio < 0.5 {
            return Err(format!(
                "Molar mass hint ({hint:.2} g/mol) is smaller than empirical mass ({empirical_mass:.2} g/mol)."
            ));
        }
        let rounded = ratio.round();
        if !rounded.is_finite() || rounded > f64::from(u32::MAX) {
            return Err("Molecular formula multiplier overflow.".to_owned());
        }
        let mult = rounded as u32;
        let scaled_pairs: Vec<(&str, u32)> = pairs
            .iter()
            .map(|&(sym, cnt)| {
                cnt.checked_mul(mult)
                    .map(|v| (sym, v))
                    .ok_or_else(|| format!("Subscript overflow scaling '{sym}' by {mult}."))
            })
            .collect::<Result<Vec<_>, _>>()?;
        (Some(format_hill_formula(&scaled_pairs)), Some(mult))
    } else {
        (None, None)
    };

    Ok(EmpiricalResult {
        empirical_formula,
        empirical_mass,
        ratios,
        molecular_formula,
        multiplier,
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_and_hydrate_normalization() {
        assert_eq!(canonical_formula("  CuSO₄·5H₂O(s) "), "CuSO4.5H2O");
        assert_eq!(canonical_formula("CuSO4 • 5 H2O"), "CuSO4.5H2O");
        assert_eq!(canonical_formula("Fe²⁺(aq)"), "Fe^2+");
        assert_eq!(canonical_formula("Cr₂O₇^{2-}(aq)"), "Cr2O7^2-");
        assert_eq!(canonical_formula("Fe^+2"), "Fe^2+");
        assert_eq!(canonical_formula("SO4^-2"), "SO4^2-");
        assert_eq!(canonical_formula("Na^1+"), "Na^+");
        assert_eq!(canonical_formula("Cl^1-"), "Cl^-");
        assert_eq!(canonical_formula("e-"), "e^-");
        assert_eq!(canonical_formula("e⁻"), "e^-");
        assert_eq!(canonical_formula("CH3COOH(aq)"), "CH3COOH");
        assert_eq!(strip_hydrate("CuSO4.5H2O"), "CuSO4");
        assert_eq!(strip_hydrate("CaSO4·2H2O(s)"), "CaSO4");
        assert_eq!(strip_hydrate("Na2CO3.H2O"), "Na2CO3");
        assert_eq!(strip_hydrate("NaCl"), "NaCl");
    }

    #[test]
    fn parse_formula_valid_and_invalid() {
        let hyd = parse_formula("K4[Fe(CN)6]·3H2O(s)").unwrap();
        assert_eq!(hyd.phase, Some(Phase::Solid));
        assert_eq!(hyd.charge, 0);
        assert_eq!(hyd.atoms["K"], 4);
        assert_eq!(hyd.atoms["Fe"], 1);
        assert_eq!(hyd.atoms["C"], 6);
        assert_eq!(hyd.atoms["N"], 6);
        assert_eq!(hyd.atoms["H"], 6);
        assert_eq!(hyd.atoms["O"], 3);
        assert!((hyd.molar_mass - 422.39).abs() < 0.2);
        let pct_sum: f64 = hyd.fractions.iter().map(|f| f.percent).sum();
        assert!((pct_sum - 100.0).abs() < 1e-6);

        let nh4 = parse_formula("NH4+").unwrap();
        assert_eq!(nh4.atoms["N"], 1);
        assert_eq!(nh4.atoms["H"], 4);
        assert_eq!(nh4.charge, 1);

        let oh = parse_formula("OH-").unwrap();
        assert_eq!(oh.atoms["O"], 1);
        assert_eq!(oh.atoms["H"], 1);
        assert_eq!(oh.charge, -1);

        let cr = parse_formula("Cr₂O₇²⁻(aq)").unwrap();
        assert_eq!(cr.atoms["Cr"], 2);
        assert_eq!(cr.atoms["O"], 7);
        assert_eq!(cr.charge, -2);
        assert_eq!(cr.phase, Some(Phase::Aqueous));

        let e = parse_formula("e^-").unwrap();
        assert!(e.atoms.is_empty());
        assert_eq!(e.charge, -1);
        assert!((e.molar_mass - 0.00054858).abs() < 1e-10);

        // Invalid inputs
        assert!(parse_formula("").is_err());
        assert!(parse_formula("   ").is_err());
        assert!(parse_formula("Xx2O3").is_err());
        assert!(parse_formula("H0O").is_err());
        assert!(parse_formula("CuSO4.0H2O").is_err());
        assert!(parse_formula("Ca(OH2").is_err());
        assert!(parse_formula("CaOH)2").is_err());
        assert!(parse_formula("Ca[OH)2").is_err());
        assert!(parse_formula("Ca()2").is_err());
        assert!(parse_formula("H99999999999999999").is_err());
        assert!(parse_formula("(H1000000)1000000").is_err());
        assert!(parse_formula("Fe++").is_err());
    }

    #[test]
    fn parse_equation_arrows_and_ions() {
        let eq1 = parse_equation("Ag+ + Cl- -> AgCl").unwrap();
        assert!(!eq1.reversible);
        assert_eq!(eq1.reactants.len(), 2);
        assert_eq!(eq1.reactants[0].canonical, "Ag^+");
        assert_eq!(eq1.reactants[1].canonical, "Cl^-");
        assert_eq!(eq1.products[0].canonical, "AgCl");

        let eq2 = parse_equation("Fe^2+ + MnO4^- + H^+ -> Fe^3+ + Mn^2+ + H2O").unwrap();
        assert_eq!(eq2.reactants.len(), 3);
        assert_eq!(eq2.products.len(), 3);

        let eq3 = parse_equation("Fe^2+ -> Fe^3+ + e^-").unwrap();
        assert_eq!(eq3.products[1].canonical, "e^-");

        let eq4 = parse_equation("H2+O2->H2O").unwrap();
        assert_eq!(eq4.reactants.len(), 2);
        assert_eq!(eq4.reactants[0].canonical, "H2");
        assert_eq!(eq4.reactants[1].canonical, "O2");

        let eq5 = parse_equation("2H2 + O2 = 2H2O").unwrap();
        assert_eq!(eq5.reactants[0].hint_coeff, Some(2));
        assert_eq!(eq5.products[0].hint_coeff, Some(2));

        let eq6 = parse_equation("N2 + 3 H2 <=> 2 NH3").unwrap();
        assert!(eq6.reversible);
        assert_eq!(eq6.reactants[1].hint_coeff, Some(3));

        assert!(parse_equation("N2 + H2 ⇌ NH3").unwrap().reversible);
        assert!(parse_equation("N2 + H2 <-> NH3").unwrap().reversible);
        assert!(!parse_equation("C + O2 => CO2").unwrap().reversible);
        assert!(!parse_equation("C + O2 --> CO2").unwrap().reversible);
        assert!(!parse_equation("C + O2 → CO2").unwrap().reversible);
        assert!(parse_equation("Ag+(aq) + Cl-(aq) -> AgCl(s)").is_ok());

        assert!(parse_equation("H2 + O2").is_err());
        assert!(parse_equation("H2 -> O2 -> H2O").is_err());
        assert!(parse_equation("H2 + + O2 -> H2O").is_err());
    }

    #[test]
    fn balance_combustion_redox_half_and_edge_cases() {
        let comb = balance_equation_str("C3H8 + O2 -> CO2 + H2O").unwrap();
        let rc: Vec<u64> = comb.reactants.iter().map(|t| t.coeff).collect();
        let pc: Vec<u64> = comb.products.iter().map(|t| t.coeff).collect();
        assert_eq!(rc, vec![1, 5]);
        assert_eq!(pc, vec![3, 4]);
        assert_eq!(comb.nullity, 1);

        let redox1 = balance_equation_str("MnO4^- + Fe^2+ + H^+ -> Mn^2+ + Fe^3+ + H2O").unwrap();
        assert_eq!(
            redox1.reactants.iter().map(|t| t.coeff).collect::<Vec<_>>(),
            vec![1, 5, 8]
        );
        assert_eq!(
            redox1.products.iter().map(|t| t.coeff).collect::<Vec<_>>(),
            vec![1, 5, 4]
        );
        assert_eq!(redox1.nullity, 1);

        let redox2 = balance_equation_str("Cr2O7^2- + I^- + H^+ -> Cr^3+ + I2 + H2O").unwrap();
        assert_eq!(
            redox2.reactants.iter().map(|t| t.coeff).collect::<Vec<_>>(),
            vec![1, 6, 14]
        );
        assert_eq!(
            redox2.products.iter().map(|t| t.coeff).collect::<Vec<_>>(),
            vec![2, 3, 7]
        );

        let half = balance_equation_str("MnO4^- + H^+ + e^- -> Mn^2+ + H2O").unwrap();
        assert_eq!(
            half.reactants.iter().map(|t| t.coeff).collect::<Vec<_>>(),
            vec![1, 8, 5]
        );
        assert_eq!(
            half.products.iter().map(|t| t.coeff).collect::<Vec<_>>(),
            vec![1, 4]
        );

        let ox = balance_equation_str("Fe^2+ -> Fe^3+ + e^-").unwrap();
        assert_eq!(ox.format_plain(false), "Fe^2+ → Fe^3+ + e^-");

        assert!(balance_equation_str("H2 + N2 -> H2O").is_err());
        assert!(balance_equation_str("H2 + O2 -> H2O + Fe").is_err());
        assert!(balance_equation_str("H2 + H2 -> H2").is_err());

        let under = balance_equation_str(
            "KMnO4 + H2O2 + H2SO4 -> K2SO4 + MnSO4 + O2 + H2O",
        )
        .unwrap();
        assert_eq!(under.nullity, 2);
        assert!(under.note.is_some());
        assert!(under.reactants.iter().all(|t| t.coeff > 0));
        assert!(under.products.iter().all(|t| t.coeff > 0));
    }

    #[test]
    fn experiment_and_helper_calculators() {
        let eq = balance_equation_str("2 H2(g) + O2(g) -> 2 H2O(l)").unwrap();
        let res = calculate_experiment(&ExperimentRequest {
            balanced: eq,
            inputs: vec![
                ReactantInput {
                    formula: "H2".to_owned(),
                    label: "Hydrogen".to_owned(),
                    substance_id: None,
                    phase: Phase::Gas,
                    amount: 4.0,
                    unit: QuantityUnit::Moles,
                    molarity: None,
                },
                ReactantInput {
                    formula: "O2".to_owned(),
                    label: "Oxygen".to_owned(),
                    substance_id: None,
                    phase: Phase::Gas,
                    amount: 3.0,
                    unit: QuantityUnit::Moles,
                    molarity: None,
                },
            ],
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 80.0,
            fallback_dh_kj_mol: None,
        });
        assert_eq!(res.limiting_formulas, vec!["H2"]);
        assert_eq!(res.rows[0].status, SpeciesStatus::Limiting);
        assert_eq!(res.rows[1].status, SpeciesStatus::Excess);
        assert!((res.extent_mol - 2.0).abs() < 1e-9);
        assert!((res.actual_extent_mol - 1.6).abs() < 1e-9);
        assert!((res.rows[0].final_mol - 0.8).abs() < 1e-9);
        assert!((res.rows[1].final_mol - 1.4).abs() < 1e-9);
        assert!((res.rows[2].theoretical_mol - 4.0).abs() < 1e-9);
        assert!((res.rows[2].final_mol - 3.2).abs() < 1e-9);
        let expected_o2_vol = 1.4 * R_ATM * 298.15;
        assert!((res.rows[1].final_volume_l.unwrap() - expected_o2_vol).abs() < 1e-4);
        assert_eq!(res.thermo_source, ThermoSource::HessLaw);
        assert!((res.dh_kj_mol.unwrap() - (-571.66)).abs() < 2.0);

        let dil = solve_dilution(Some(2.0), None, Some(0.5), Some(200.0)).unwrap();
        assert_eq!(dil.solved_field, "V1");
        assert!((dil.v1_ml - 50.0).abs() < 1e-9);
        assert!((dil.solvent_to_add_ml - 150.0).abs() < 1e-9);
        assert!(solve_dilution(Some(2.0), Some(50.0), Some(0.5), Some(200.0)).is_err());

        let prep = calc_solution_prep("NaCl", 1.0, 500.0).unwrap();
        assert!((prep.moles_needed - 0.5).abs() < 1e-9);
        assert!((prep.mass_g - 29.22).abs() < 0.05);

        let emp = calc_empirical_formula(
            &[
                ("C".to_owned(), 40.0),
                ("H".to_owned(), 6.71),
                ("O".to_owned(), 53.29),
            ],
            Some(180.16),
        )
        .unwrap();
        assert_eq!(emp.empirical_formula, "CH2O");
        assert_eq!(emp.multiplier, Some(6));
        assert_eq!(emp.molecular_formula.as_deref(), Some("C6H12O6"));
    }

    #[test]
    fn all_118_elements_valid() {
        assert_eq!(elements::ELEMENTS.len(), 118);
        let mut symbols = BTreeSet::new();
        let mut coords = BTreeSet::new();
        for (idx, el) in elements::ELEMENTS.iter().enumerate() {
            let expected_z = (idx + 1) as u8;
            assert_eq!(el.number, expected_z, "Non-contiguous atomic number at index {idx}");
            assert!(
                symbols.insert(el.symbol),
                "Duplicate element symbol '{}'",
                el.symbol
            );
            assert!(
                el.atomic_mass.is_finite() && el.atomic_mass > 0.0,
                "Invalid atomic mass for '{}': {}",
                el.symbol,
                el.atomic_mass
            );
            assert!(
                (1..=7).contains(&el.period),
                "Invalid period for '{}': {}",
                el.symbol,
                el.period
            );
            if let Some(group) = el.group {
                assert!(
                    (1..=18).contains(&group),
                    "Invalid group for '{}': {group}",
                    el.symbol
                );
                assert!(
                    coords.insert((el.period, group)),
                    "Duplicate periodic coordinate ({}, {group}) for '{}'",
                    el.period,
                    el.symbol
                );
            }
        }
    }

    #[test]
    fn all_substances_valid() {
        let catalog = substances::all();
        assert!(
            catalog.len() >= 650,
            "Expected at least 650 substances, found {}",
            catalog.len()
        );
        let mut ids = BTreeSet::new();
        let mut failures = Vec::new();
        for s in catalog.iter() {
            if !ids.insert(s.id.as_ref()) {
                failures.push(format!("duplicate id '{}'", s.id));
            }
            match parse_formula(&s.formula) {
                Ok(parsed) => {
                    if !(parsed.molar_mass.is_finite() && parsed.molar_mass > 0.0) {
                        failures.push(format!(
                            "id '{}' formula '{}' non-positive molar mass {}",
                            s.id, s.formula, parsed.molar_mass
                        ));
                    }
                }
                Err(err) => {
                    failures.push(format!("id '{}' formula '{}': {err}", s.id, s.formula));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "Substance catalog failures ({}):\n{}",
            failures.len(),
            failures.join("\n")
        );
    }

    #[test]
    fn all_reactions_uniquely_balance() {
        let rxns = reactions::all();
        assert!(
            rxns.len() >= 5000,
            "Expected at least 5000 reactions, found {}",
            rxns.len()
        );
        let mut ids = BTreeSet::new();
        let mut failures = Vec::new();
        for &rxn in rxns.iter() {
            if !ids.insert(rxn.id) {
                failures.push(format!("duplicate reaction id '{}'", rxn.id));
            }
            match balance_species(rxn.reactants, rxn.products, rxn.reversible) {
                Ok(eq) => {
                    if eq.nullity != 1 {
                        failures.push(format!(
                            "reaction '{}' ({}) is not uniquely balanced: nullity = {} ({})",
                            rxn.id,
                            rxn.name,
                            eq.nullity,
                            eq.format_plain(false)
                        ));
                    }
                    if eq.reactants.iter().chain(eq.products.iter()).any(|t| t.coeff == 0) {
                        failures.push(format!(
                            "reaction '{}' ({}) produced zero coefficient",
                            rxn.id, rxn.name
                        ));
                    }
                }
                Err(err) => {
                    failures.push(format!("reaction '{}' ({}): {err}", rxn.id, rxn.name));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "Reaction catalog failures ({}):\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
}
