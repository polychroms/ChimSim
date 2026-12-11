use std::sync::OnceLock;

use crate::engine::{canonical_formula, parse_formula};
use crate::i18n;
use crate::substances_core;
use crate::substances_salts;
use crate::substances_solutions;
use crate::types::{Phase, Substance, SubstanceCategory};

static CATALOG: OnceLock<Vec<Substance>> = OnceLock::new();

pub fn all() -> &'static [Substance] {
    CATALOG.get_or_init(|| {
        let mut items = Vec::with_capacity(820);
        items.extend(substances_core::build());
        items.extend(substances_salts::build());
        items.extend(substances_solutions::build());
        for s in &mut items {
            if let Ok(parsed) = parse_formula(s.formula) {
                s.molar_mass = parsed.molar_mass;
                s.canonical = parsed.canonical;
            } else {
                s.canonical = canonical_formula(s.formula);
            }
            let (ro_name, ro_aliases) = i18n::substance_ro_raw(s.id)
                .map(|(n, a, _)| (n, a))
                .unwrap_or(("", ""));
            s.search_blob = i18n::fold_diacritics(&format!(
                "{} {} {} {} {} {} {}",
                s.id,
                s.name,
                s.aliases,
                ro_name,
                ro_aliases,
                s.formula,
                s.canonical
            ));
        }
        items
    })
}

pub fn by_id(id: &str) -> Option<&'static Substance> {
    all().iter().find(|s| s.id == id)
}

/// Prefer a pure/non-stock reference entry when matching by formula for thermodynamic lookup.
pub fn best_by_formula(formula: &str, preferred_phase: Option<Phase>) -> Option<&'static Substance> {
    let target = canonical_formula(formula);
    if target.is_empty() {
        return None;
    }
    let mut best: Option<(&'static Substance, i32)> = None;
    for s in all() {
        if s.canonical != target {
            continue;
        }
        let mut score = 0;
        if s.molarity.is_none() {
            score += 40;
        }
        if !matches!(
            s.category,
            SubstanceCategory::Solution | SubstanceCategory::Buffer | SubstanceCategory::Indicator
        ) {
            score += 30;
        }
        if let Some(p) = preferred_phase {
            if s.phase == p {
                score += 25;
            }
        }
        if s.dhf_kj_mol.is_some() {
            score += 10;
        }
        if s.s_j_mol_k.is_some() {
            score += 5;
        }
        if s.density.is_some() {
            score += 3;
        }
        if best.is_none_or(|(_, bs)| score > bs) {
            best = Some((s, score));
        }
    }
    best.map(|(s, _)| s)
}

pub fn filter_indices(
    query: &str,
    category: Option<SubstanceCategory>,
    phase: Option<Phase>,
) -> Vec<usize> {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(i18n::fold_diacritics)
        .collect();
    all()
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            if let Some(cat) = category {
                if s.category != cat {
                    return false;
                }
            }
            if let Some(ph) = phase {
                if s.phase != ph {
                    return false;
                }
            }
            tokens.iter().all(|tok| s.search_blob.contains(tok.as_str()))
        })
        .map(|(i, _)| i)
        .collect()
}
