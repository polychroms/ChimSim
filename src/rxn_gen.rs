//! Programmatic reaction preset expansion engine (5,000+ chemically authentic reactions).
//!
//! Each domain module (`rxn_gen_*`) emits owned [`GenReaction`] values with both English and
//! Romanian metadata. [`build_catalog`] merges them after the hand-curated [`reactions::REACTIONS`],
//! deduplicating by both ID and canonical `(reactants, products)` sets, and interns each kept
//! entry once into a process-lifetime `OnceLock` singleton.

use std::collections::{HashMap, HashSet};

use crate::engine;
use crate::reactions;
use crate::types::{ReactionCategory, ReactionDef};

#[path = "rxn_gen_acid_base.rs"]
pub mod rxn_gen_acid_base;
#[path = "rxn_gen_combust_org.rs"]
pub mod rxn_gen_combust_org;
#[path = "rxn_gen_displace.rs"]
pub mod rxn_gen_displace;
#[path = "rxn_gen_precip.rs"]
pub mod rxn_gen_precip;
#[path = "rxn_gen_redox_coord.rs"]
pub mod rxn_gen_redox_coord;
#[path = "rxn_gen_synth_decomp.rs"]
pub mod rxn_gen_synth_decomp;

pub type RoTriplet = (&'static str, &'static str, &'static str);

/// Owned reaction specification emitted by a domain generator module.
#[derive(Debug, Clone)]
pub struct GenReaction {
    pub id: String,
    pub name: String,
    pub ro_name: String,
    pub category: ReactionCategory,
    pub reactants: Vec<(String, &'static str)>,
    pub products: Vec<(String, &'static str)>,
    pub reversible: bool,
    pub conditions: String,
    pub ro_conditions: String,
    pub dh_kj_mol: Option<f64>,
    pub observations: String,
    pub ro_observations: String,
}

/// Chemical formula helper: builds clean ionic compound formula from cation + anion with valences.
/// Wraps polyatomic ions in parentheses whenever their stoichiometric count > 1.
pub fn ionic_formula(cation: &str, c_charge: u8, anion: &str, a_charge: u8) -> String {
    let g = gcd_u8(c_charge, a_charge);
    let c_cnt = a_charge / g;
    let a_cnt = c_charge / g;
    let mut out = String::new();
    push_ion(&mut out, cation, c_cnt);
    push_ion(&mut out, anion, a_cnt);
    out
}

fn gcd_u8(mut a: u8, mut b: u8) -> u8 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

fn is_polyatomic(ion: &str) -> bool {
    let mut upper_count = 0usize;
    let mut has_digit = false;
    for ch in ion.chars() {
        if ch.is_ascii_uppercase() {
            upper_count += 1;
        } else if ch.is_ascii_digit() {
            has_digit = true;
        }
    }
    upper_count > 1 || has_digit
}

fn push_ion(out: &mut String, ion: &str, count: u8) {
    if count <= 1 {
        out.push_str(ion);
    } else if is_polyatomic(ion) {
        out.push('(');
        out.push_str(ion);
        out.push(')');
        out.push_str(&count.to_string());
    } else {
        out.push_str(ion);
        out.push_str(&count.to_string());
    }
}

/// Canonical deduplication signature `(sorted reactants, sorted products)`.
pub fn eq_signature(reactants: &[(&str, &str)], products: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
    let mut lhs: Vec<String> = reactants.iter().map(|(f, _)| engine::canonical_formula(f)).collect();
    let mut rhs: Vec<String> = products.iter().map(|(f, _)| engine::canonical_formula(f)).collect();
    lhs.sort();
    rhs.sort();
    (lhs, rhs)
}

pub fn eq_signature_owned(
    reactants: &[(String, &'static str)],
    products: &[(String, &'static str)],
) -> (Vec<String>, Vec<String>) {
    let mut lhs: Vec<String> = reactants.iter().map(|(f, _)| engine::canonical_formula(f)).collect();
    let mut rhs: Vec<String> = products.iter().map(|(f, _)| engine::canonical_formula(f)).collect();
    lhs.sort();
    rhs.sort();
    (lhs, rhs)
}

fn leak_str(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn leak_species(items: Vec<(String, &'static str)>) -> &'static [(&'static str, &'static str)] {
    let v: Vec<(&'static str, &'static str)> = items
        .into_iter()
        .map(|(f, ph)| (leak_str(f), ph))
        .collect();
    Box::leak(v.into_boxed_slice())
}

pub(crate) struct ReactionCatalog {
    pub all: Vec<ReactionDef>,
    pub by_id: HashMap<&'static str, usize>,
    pub generated_ro: HashMap<&'static str, RoTriplet>,
}

pub(crate) fn build_catalog() -> ReactionCatalog {
    let mut all: Vec<ReactionDef> = Vec::with_capacity(6400);
    let mut by_id: HashMap<&'static str, usize> = HashMap::with_capacity(6400);
    let mut generated_ro: HashMap<&'static str, RoTriplet> = HashMap::with_capacity(6000);
    let mut seen_eqs: HashSet<(Vec<String>, Vec<String>)> = HashSet::with_capacity(6400);

    for &cur in reactions::REACTIONS {
        let idx = all.len();
        by_id.insert(cur.id, idx);
        seen_eqs.insert(eq_signature(cur.reactants, cur.products));
        all.push(cur);
    }

    let batches: [Vec<GenReaction>; 6] = [
        rxn_gen_acid_base::generate(),
        rxn_gen_precip::generate(),
        rxn_gen_displace::generate(),
        rxn_gen_synth_decomp::generate(),
        rxn_gen_combust_org::generate(),
        rxn_gen_redox_coord::generate(),
    ];

    for batch in batches {
        for g in batch {
            if g.id.is_empty() || by_id.contains_key(g.id.as_str()) {
                continue;
            }
            let sig = eq_signature_owned(&g.reactants, &g.products);
            if !seen_eqs.insert(sig) {
                continue;
            }
            let id = leak_str(g.id);
            let def = ReactionDef {
                id,
                name: leak_str(g.name),
                category: g.category,
                reactants: leak_species(g.reactants),
                products: leak_species(g.products),
                reversible: g.reversible,
                conditions: leak_str(g.conditions),
                dh_kj_mol: g.dh_kj_mol,
                observations: leak_str(g.observations),
                is_community: false,
                author: "",
            };
            let ro = (
                leak_str(g.ro_name),
                leak_str(g.ro_conditions),
                leak_str(g.ro_observations),
            );
            let idx = all.len();
            by_id.insert(id, idx);
            generated_ro.insert(id, ro);
            all.push(def);
        }
    }

    ReactionCatalog {
        all,
        by_id,
        generated_ro,
    }
}

/// Shared unit-test verifier for every domain generator module.
#[cfg(test)]
pub fn assert_valid_batch(label: &str, items: &[GenReaction], min_unique: usize) {
    let mut ids = std::collections::BTreeSet::new();
    let mut sigs = HashSet::new();
    let mut failures = Vec::new();

    for g in items {
        if g.id.trim().is_empty() {
            failures.push("empty reaction id".to_owned());
            continue;
        }
        if !ids.insert(g.id.as_str()) {
            failures.push(format!("duplicate id '{}'", g.id));
        }
        if g.name.trim().is_empty() || g.ro_name.trim().is_empty() {
            failures.push(format!("empty EN/RO name for '{}'", g.id));
        }
        if g.conditions.trim().is_empty() || g.ro_conditions.trim().is_empty() {
            failures.push(format!("empty EN/RO conditions for '{}'", g.id));
        }
        if g.observations.trim().is_empty() || g.ro_observations.trim().is_empty() {
            failures.push(format!("empty EN/RO observations for '{}'", g.id));
        }
        let sig = eq_signature_owned(&g.reactants, &g.products);
        if !sigs.insert(sig) {
            failures.push(format!("duplicate equation for '{}'", g.id));
        }
        let r_refs: Vec<(&str, &str)> = g.reactants.iter().map(|(f, p)| (f.as_str(), *p)).collect();
        let p_refs: Vec<(&str, &str)> = g.products.iter().map(|(f, p)| (f.as_str(), *p)).collect();
        match engine::balance_species(&r_refs, &p_refs, g.reversible) {
            Ok(eq) => {
                if eq.nullity != 1 {
                    failures.push(format!(
                        "'{}' ({}) not uniquely balanced (nullity={}): {}",
                        g.id,
                        g.name,
                        eq.nullity,
                        eq.format_plain(false)
                    ));
                }
                if eq.reactants.iter().chain(eq.products.iter()).any(|t| t.coeff == 0) {
                    failures.push(format!("'{}' produced zero coefficient", g.id));
                }
            }
            Err(err) => {
                failures.push(format!("'{}' ({}) failed to balance: {err}", g.id, g.name));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{label}: {} validation failures (showing up to 20):\n{}",
        failures.len(),
        failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
    );
    assert!(
        sigs.len() >= min_unique,
        "{label}: expected at least {min_unique} unique reactions, got {}",
        sigs.len()
    );
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::{engine, reactions};

    #[test]
    fn full_deduplicated_catalog_exceeds_5000_and_matches_fast() {
        let all = reactions::all();
        assert!(
            all.len() >= 5000,
            "Expected >= 5000 total reactions, got {}",
            all.len()
        );
        let mut by_cat: BTreeMap<&'static str, usize> = BTreeMap::new();
        for &r in all.iter() {
            *by_cat.entry(r.category.label()).or_default() += 1;
        }
        println!("FULL DEDUPLICATED REACTION CATALOG: {} | {:?}", all.len(), by_cat);
        let m = engine::match_reactions(&["HCl".to_owned(), "CaCO3".to_owned()]);
        assert!(!m.exact.is_empty(), "HCl + CaCO3 must match");
    }
}
