use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock, RwLock};

use crate::engine::{canonical_formula, parse_formula};
use crate::i18n;
use crate::substances_core;
use crate::substances_salts;
use crate::substances_solutions;
use crate::types::{Phase, Substance, SubstanceCategory};

struct Catalog {
    items: Arc<Vec<Substance>>,
    by_id: HashMap<String, usize>,
    by_canonical: HashMap<String, Vec<usize>>,
    builtin_len: usize,
    version: u64,
}

static CATALOG: OnceLock<RwLock<Catalog>> = OnceLock::new();

pub(crate) fn prepare_substance(s: &mut Substance) {
    if let Ok(parsed) = parse_formula(&s.formula) {
        s.molar_mass = parsed.molar_mass;
        s.canonical = parsed.canonical;
    } else {
        s.canonical = canonical_formula(&s.formula);
    }
    let (ro_name, ro_aliases) = if s.is_community {
        ("", "")
    } else {
        i18n::substance_ro_raw(&s.id)
            .map(|(n, a, _)| (n, a))
            .unwrap_or(("", ""))
    };
    s.search_blob = i18n::fold_diacritics(&format!(
        "{} {} {} {} {} {} {}",
        s.id, s.name, s.aliases, ro_name, ro_aliases, s.formula, s.canonical
    ));
}

fn build_indices(items: &[Substance]) -> (HashMap<String, usize>, HashMap<String, Vec<usize>>) {
    let mut by_id = HashMap::with_capacity(items.len());
    let mut by_canonical: HashMap<String, Vec<usize>> = HashMap::with_capacity(items.len() / 2);
    for (idx, s) in items.iter().enumerate() {
        by_id.insert(s.id.to_string(), idx);
        if !s.canonical.is_empty() {
            by_canonical.entry(s.canonical.clone()).or_default().push(idx);
        }
    }
    (by_id, by_canonical)
}

fn catalog_lock() -> &'static RwLock<Catalog> {
    CATALOG.get_or_init(|| {
        let mut items = Vec::with_capacity(1280);
        items.extend(substances_core::build());
        items.extend(substances_salts::build());
        items.extend(substances_solutions::build());
        for s in &mut items {
            prepare_substance(s);
        }
        let builtin_len = items.len();
        let (by_id, by_canonical) = build_indices(&items);
        RwLock::new(Catalog {
            items: Arc::new(items),
            by_id,
            by_canonical,
            builtin_len,
            version: 1,
        })
    })
}

pub fn all() -> Arc<Vec<Substance>> {
    let guard = catalog_lock().read().expect("catalog poisoned");
    Arc::clone(&guard.items)
}

pub fn version() -> u64 {
    catalog_lock().read().expect("catalog poisoned").version
}

pub fn builtin_count() -> usize {
    catalog_lock().read().expect("catalog poisoned").builtin_len
}

pub fn community_count() -> usize {
    let guard = catalog_lock().read().expect("catalog poisoned");
    guard.items.len().saturating_sub(guard.builtin_len)
}

pub fn by_id(id: &str) -> Option<Substance> {
    let guard = catalog_lock().read().expect("catalog poisoned");
    let &idx = guard.by_id.get(id)?;
    guard.items.get(idx).cloned()
}

/// Prefer a pure/non-stock reference entry when matching by formula for thermodynamic lookup.
pub fn best_by_formula(formula: &str, preferred_phase: Option<Phase>) -> Option<Substance> {
    let target = canonical_formula(formula);
    if target.is_empty() {
        return None;
    }
    let guard = catalog_lock().read().expect("catalog poisoned");
    let indices = guard.by_canonical.get(&target)?;
    let mut best: Option<(&Substance, i32)> = None;
    for &idx in indices {
        let s = &guard.items[idx];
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
    best.map(|(s, _)| s.clone())
}

pub fn best_thermo_by_formula(canonical: &str, phase: Phase) -> Option<Substance> {
    if canonical.is_empty() {
        return None;
    }
    let guard = catalog_lock().read().expect("catalog poisoned");
    let indices = guard.by_canonical.get(canonical)?;
    let mut best: Option<(&Substance, i32)> = None;
    for &idx in indices {
        let s = &guard.items[idx];
        if s.phase != phase || s.dhf_kj_mol.is_none() {
            continue;
        }
        let mut score = 0;
        if s.molarity.is_none() {
            score += 40;
        }
        if s.s_j_mol_k.is_some() {
            score += 10;
        }
        if best.is_none_or(|(_, bs)| score > bs) {
            best = Some((s, score));
        }
    }
    best.map(|(s, _)| s.clone())
}

pub fn replace_community(mut entries: Vec<Substance>) -> usize {
    for s in &mut entries {
        s.is_community = true;
        prepare_substance(s);
    }
    let mut guard = catalog_lock().write().expect("catalog poisoned");
    let mut next = guard.items[..guard.builtin_len].to_vec();
    let mut seen: HashSet<String> = next.iter().map(|s| s.id.to_string()).collect();
    let mut added = 0usize;
    for s in entries {
        if s.id.is_empty() || !seen.insert(s.id.to_string()) {
            continue;
        }
        next.push(s);
        added += 1;
    }
    let (by_id, by_canonical) = build_indices(&next);
    guard.items = Arc::new(next);
    guard.by_id = by_id;
    guard.by_canonical = by_canonical;
    guard.version = guard.version.wrapping_add(1);
    added
}

pub fn upsert_community(mut entry: Substance) -> usize {
    entry.is_community = true;
    prepare_substance(&mut entry);
    let mut guard = catalog_lock().write().expect("catalog poisoned");
    let mut next = (*guard.items).clone();
    if let Some(&idx) = guard.by_id.get(entry.id.as_ref()) {
        if idx >= guard.builtin_len {
            next[idx] = entry;
        }
    } else {
        // Insert new user entries right at the start of the community slice so they are easy to spot.
        next.insert(guard.builtin_len, entry);
    }
    let (by_id, by_canonical) = build_indices(&next);
    guard.items = Arc::new(next);
    guard.by_id = by_id;
    guard.by_canonical = by_canonical;
    guard.version = guard.version.wrapping_add(1);
    guard.items.len().saturating_sub(guard.builtin_len)
}

pub fn clear_community() {
    let mut guard = catalog_lock().write().expect("catalog poisoned");
    if guard.items.len() == guard.builtin_len {
        return;
    }
    let next = guard.items[..guard.builtin_len].to_vec();
    let (by_id, by_canonical) = build_indices(&next);
    guard.items = Arc::new(next);
    guard.by_id = by_id;
    guard.by_canonical = by_canonical;
    guard.version = guard.version.wrapping_add(1);
}

pub fn filter_indices(
    query: &str,
    category: Option<SubstanceCategory>,
    phase: Option<Phase>,
) -> Vec<usize> {
    filter_indices_scoped(query, category, phase, false)
}

pub fn filter_indices_scoped(
    query: &str,
    category: Option<SubstanceCategory>,
    phase: Option<Phase>,
    community_only: bool,
) -> Vec<usize> {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(i18n::fold_diacritics)
        .collect();
    let guard = catalog_lock().read().expect("catalog poisoned");
    guard
        .items
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            if community_only && !s.is_community {
                return false;
            }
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
