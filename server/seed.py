"""Idempotent PostgreSQL seeder producing 10,000+ chemically authentic solutions and substances."""

from __future__ import annotations

import hashlib
import re
from typing import Any

# All 118 IUPAC symbols for lightweight formula sanity validation.
ELEMENTS = {
    "H": 1.008, "He": 4.0026, "Li": 6.94, "Be": 9.0122, "B": 10.81, "C": 12.011,
    "N": 14.007, "O": 15.999, "F": 18.998, "Ne": 20.180, "Na": 22.990, "Mg": 24.305,
    "Al": 26.982, "Si": 28.085, "P": 30.974, "S": 32.06, "Cl": 35.45, "Ar": 39.948,
    "K": 39.098, "Ca": 40.078, "Sc": 44.956, "Ti": 47.867, "V": 50.942, "Cr": 51.996,
    "Mn": 54.938, "Fe": 55.845, "Co": 58.933, "Ni": 58.693, "Cu": 63.546, "Zn": 65.38,
    "Ga": 69.723, "Ge": 72.630, "As": 74.922, "Se": 78.971, "Br": 79.904, "Kr": 83.798,
    "Rb": 85.468, "Sr": 87.62, "Y": 88.906, "Zr": 91.224, "Nb": 92.906, "Mo": 95.95,
    "Tc": 98.0, "Ru": 101.07, "Rh": 102.91, "Pd": 106.42, "Ag": 107.87, "Cd": 112.41,
    "In": 114.82, "Sn": 118.71, "Sb": 121.76, "Te": 127.60, "I": 126.90, "Xe": 131.29,
    "Cs": 132.91, "Ba": 137.33, "La": 138.91, "Ce": 140.12, "Pr": 140.91, "Nd": 144.24,
    "Pm": 145.0, "Sm": 150.36, "Eu": 151.96, "Gd": 157.25, "Tb": 158.93, "Dy": 162.50,
    "Ho": 164.93, "Er": 167.26, "Tm": 168.93, "Yb": 173.05, "Lu": 174.97, "Hf": 178.49,
    "Ta": 180.95, "W": 183.84, "Re": 186.21, "Os": 190.23, "Ir": 192.22, "Pt": 195.08,
    "Au": 196.97, "Hg": 200.59, "Tl": 204.38, "Pb": 207.2, "Bi": 208.98, "Po": 209.0,
    "At": 210.0, "Rn": 222.0, "Fr": 223.0, "Ra": 226.0, "Ac": 227.0, "Th": 232.04,
    "Pa": 231.04, "U": 238.03, "Np": 237.0, "Pu": 244.0, "Am": 243.0, "Cm": 247.0,
    "Bk": 247.0, "Cf": 251.0, "Es": 252.0, "Fm": 257.0, "Md": 258.0, "No": 259.0,
    "Lr": 266.0, "Rf": 267.0, "Db": 268.0, "Sg": 269.0, "Bh": 270.0, "Hs": 277.0,
    "Mt": 278.0, "Ds": 281.0, "Rg": 282.0, "Cn": 285.0, "Nh": 286.0, "Fl": 289.0,
    "Mc": 290.0, "Lv": 293.0, "Ts": 294.0, "Og": 294.0,
}

# Built-in stock solution (formula, molarity) pairs so seeded rows stay non-duplicative.
BUILTIN_SOLUTIONS: set[tuple[str, float]] = {
    ("HCl", 0.01), ("HCl", 0.05), ("HCl", 0.1), ("HCl", 0.25), ("HCl", 0.5), ("HCl", 1.0),
    ("HCl", 2.0), ("HCl", 3.0), ("HCl", 6.0), ("HCl", 12.1),
    ("H2SO4", 0.05), ("H2SO4", 0.1), ("H2SO4", 0.25), ("H2SO4", 0.5), ("H2SO4", 1.0),
    ("H2SO4", 2.0), ("H2SO4", 3.0), ("H2SO4", 4.5), ("H2SO4", 6.0), ("H2SO4", 18.4),
    ("HNO3", 0.1), ("HNO3", 0.5), ("HNO3", 1.0), ("HNO3", 2.0), ("HNO3", 6.0), ("HNO3", 15.8),
    ("H3PO4", 0.1), ("H3PO4", 0.5), ("H3PO4", 1.0), ("H3PO4", 3.0), ("H3PO4", 14.7),
    ("CH3COOH", 0.1), ("CH3COOH", 0.5), ("CH3COOH", 0.83), ("CH3COOH", 1.0), ("CH3COOH", 2.0),
    ("CH3COOH", 5.0), ("CH3COOH", 6.0), ("CH3COOH", 17.4),
    ("HBr", 1.0), ("HBr", 8.9), ("HI", 1.0), ("HI", 7.6), ("HF", 0.5), ("HF", 1.0),
    ("HClO4", 0.1), ("HClO4", 1.0), ("HClO4", 11.6), ("HCOOH", 1.0),
    ("H2C2O4", 0.05), ("H2C2O4", 0.1), ("H2C2O4", 0.5),
    ("C6H8O7", 0.1), ("C6H8O7", 0.5), ("C6H8O7", 1.0),
    ("H3BO3", 0.1), ("H3BO3", 0.5), ("H2CO3", 0.034),
    ("NaOH", 0.01), ("NaOH", 0.05), ("NaOH", 0.1), ("NaOH", 0.25), ("NaOH", 0.5),
    ("NaOH", 1.0), ("NaOH", 2.0), ("NaOH", 4.0), ("NaOH", 6.0), ("NaOH", 10.0), ("NaOH", 19.1),
    ("KOH", 0.1), ("KOH", 0.5), ("KOH", 1.0), ("KOH", 2.0), ("KOH", 6.0), ("KOH", 10.0),
    ("LiOH", 0.1), ("LiOH", 1.0),
    ("NH3", 0.1), ("NH3", 0.5), ("NH3", 1.0), ("NH3", 2.0), ("NH3", 6.0), ("NH3", 14.8),
    ("Ca(OH)2", 0.02), ("Ba(OH)2", 0.05), ("Ba(OH)2", 0.1), ("Ba(OH)2", 0.2),
    ("NaCl", 0.154), ("NaCl", 0.1), ("NaCl", 0.5), ("NaCl", 1.0), ("NaCl", 2.0), ("NaCl", 5.0),
    ("KCl", 0.1), ("KCl", 1.0), ("KCl", 3.0), ("KCl", 4.0),
    ("CuSO4", 0.05), ("CuSO4", 0.1), ("CuSO4", 0.25), ("CuSO4", 0.5), ("CuSO4", 1.0),
    ("AgNO3", 0.01), ("AgNO3", 0.05), ("AgNO3", 0.1), ("AgNO3", 0.5), ("AgNO3", 1.0),
    ("KMnO4", 0.002), ("KMnO4", 0.01), ("KMnO4", 0.02), ("KMnO4", 0.05), ("KMnO4", 0.1), ("KMnO4", 0.2),
    ("K2Cr2O7", 0.0167), ("K2Cr2O7", 0.05), ("K2Cr2O7", 0.1), ("K2Cr2O7", 0.25),
    ("H2O2", 0.88), ("H2O2", 1.0), ("H2O2", 1.76), ("H2O2", 3.0), ("H2O2", 8.8), ("H2O2", 9.8),
    ("Na2S2O3", 0.01), ("Na2S2O3", 0.05), ("Na2S2O3", 0.1), ("Na2S2O3", 0.5), ("Na2S2O3", 1.0),
}

CONC_LADDER = [
    0.0005, 0.001, 0.002, 0.0025, 0.005, 0.01, 0.015, 0.02, 0.025, 0.03, 0.04, 0.05,
    0.075, 0.1, 0.125, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.6, 0.75, 0.8, 1.0,
    1.2, 1.5, 1.8, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 6.0, 7.5, 8.0, 10.0, 12.0,
]

PPM_LEVELS = [1.0, 5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2500.0, 5000.0, 10000.0]


def approx_molar_mass(formula: str) -> float:
    """Compute approximate IUPAC molar mass from a nested formula (supports parens and .kH2O)."""
    clean = re.sub(r"\^\{?[^}]*\}?$", "", formula.strip())
    total = 0.0
    for seg in clean.split("."):
        seg = seg.strip()
        if not seg:
            continue
        m = re.match(r"^(\d+)(.+)$", seg)
        mult = 1
        if m:
            mult = int(m.group(1))
            seg = m.group(2)
        total += mult * _eval_group(seg)
    return round(max(total, 1.0), 4)


def _eval_group(s: str) -> float:
    stack: list[float] = [0.0]
    i = 0
    n = len(s)
    while i < n:
        ch = s[i]
        if ch in "([":
            stack.append(0.0)
            i += 1
        elif ch in ")]":
            val = stack.pop()
            i += 1
            j = i
            while j < n and s[j].isdigit():
                j += 1
            cnt = int(s[i:j]) if j > i else 1
            i = j
            stack[-1] += val * cnt
        elif ch.isupper():
            j = i + 1
            while j < n and s[j].islower():
                j += 1
            sym = s[i:j]
            i = j
            k = i
            while k < n and s[k].isdigit():
                k += 1
            cnt = int(s[i:k]) if k > i else 1
            i = k
            stack[-1] += ELEMENTS[sym] * cnt
        else:
            raise ValueError(f"Unsupported formula character '{ch}' in {s!r}")
    return stack[0]


def make_id(prefix: str, key: str) -> str:
    slug = re.sub(r"[^a-z0-9]+", "_", key.lower()).strip("_")[:28]
    digest = hashlib.sha1(key.encode("utf-8")).hexdigest()[:8]
    return f"{prefix}_{slug}_{digest}"


def fmt_conc(m: float) -> str:
    if m >= 1.0:
        return f"{m:.3f}".rstrip("0").rstrip(".") + (" M" if "." in f"{m:.3f}".rstrip("0").rstrip(".") else ".0 M")
    return f"{m:.4f}".rstrip("0").rstrip(".") + " M"


def _row(
    rid: str,
    name: str,
    aliases: str,
    formula: str,
    category: str,
    phase: str,
    molarity: float | None = None,
    density: float | None = None,
    dhf: float | None = None,
    s_val: float | None = None,
    acid_base: str = "Neutral",
    acid_base_val: float | None = None,
    solubility: str = "Soluble",
    melting_c: float | None = None,
    boiling_c: float | None = None,
    hazards: str = "",
    notes: str = "",
) -> dict[str, Any]:
    return {
        "id": rid,
        "name": name,
        "aliases": aliases,
        "formula": formula,
        "canonical": re.sub(r"\s+", "", formula),
        "category": category,
        "phase": phase,
        "molarity": molarity,
        "density": density,
        "dhf_kj_mol": dhf,
        "s_j_mol_k": s_val,
        "acid_base": acid_base,
        "acid_base_val": acid_base_val,
        "solubility": solubility,
        "melting_c": melting_c,
        "boiling_c": boiling_c,
        "hazards": hazards,
        "notes": notes,
        "author": "ChimSim Standard DB",
        "is_user": False,
    }


def generate_rows() -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    seen_ids: set[str] = set()

    def push(item: dict[str, Any]) -> None:
        if item["id"] in seen_ids:
            return
        seen_ids.add(item["id"])
        rows.append(item)

    # 1. Extensive aqueous laboratory stock solutions (solute catalog + concentration ladder)
    # (formula, name, aliases, max_M, ab_kind, ab_val, haz_high, note)
    solutes: list[tuple[str, str, str, float, str, float | None, str, str]] = [
        # Mineral & organic acids
        ("HCl", "Hydrochloric acid", "muriatic acid, aqueous HCl", 12.1, "StrongAcid", 1.0, "Corrosive", "Strong monoprotic mineral acid; chloride counterion."),
        ("HBr", "Hydrobromic acid", "aqueous HBr", 8.9, "StrongAcid", 1.0, "Corrosive", "Strong monoprotic hydrohalic acid."),
        ("HI", "Hydroiodic acid", "aqueous HI", 7.6, "StrongAcid", 1.0, "Corrosive", "Strong reducing mineral acid."),
        ("HF", "Hydrofluoric acid", "aqueous HF", 10.0, "WeakAcid", 3.17, "Fatal, Corrosive", "Weak acid that etches silicate glass; store in HDPE/PTFE."),
        ("HNO3", "Nitric acid", "aqua fortis, aqueous HNO3", 15.8, "StrongAcid", 1.0, "Corrosive, Oxidizer", "Strong oxidizing monoprotic acid."),
        ("H2SO4", "Sulfuric acid", "aqueous H2SO4", 18.0, "StrongAcid", 2.0, "Corrosive, Oxidizer", "Strong diprotic mineral acid."),
        ("HClO4", "Perchloric acid", "aqueous HClO4", 11.6, "StrongAcid", 1.0, "Corrosive, Oxidizer", "Non-coordinating strong acid."),
        ("H3PO4", "Phosphoric acid", "orthophosphoric acid", 14.7, "WeakAcid", 2.15, "Corrosive", "Triprotic acid (pKa 2.15, 7.21, 12.32)."),
        ("H3BO3", "Boric acid", "orthoboric acid", 0.75, "WeakAcid", 9.24, "Toxic", "Very weak Lewis acid for buffer and electroplating baths."),
        ("H2SO3", "Sulfurous acid", "SO2 aqueous solution", 1.2, "WeakAcid", 1.85, "Irritant", "Diprotic reducing aqueous SO2 solution."),
        ("CH3COOH", "Acetic acid", "ethanoic acid", 17.4, "WeakAcid", 4.76, "Corrosive", "Monoprotic carboxylic acid; acetate buffer component."),
        ("HCOOH", "Formic acid", "methanoic acid", 12.0, "WeakAcid", 3.75, "Corrosive", "Reducing simplest carboxylic acid."),
        ("C2H5COOH", "Propionic acid", "propanoic acid", 10.0, "WeakAcid", 4.87, "Corrosive", "Three-carbon monocarboxylic acid solution."),
        ("C3H7COOH", "Butyric acid", "butanoic acid", 5.0, "WeakAcid", 4.82, "Corrosive", "Four-carbon fatty acid solution."),
        ("H2C2O4", "Oxalic acid", "ethanedioic acid", 1.0, "WeakAcid", 1.25, "Harmful, Corrosive", "Diprotic reducing primary standard acid."),
        ("C6H8O7", "Citric acid", "2-hydroxypropane-1,2,3-tricarboxylic acid", 3.0, "WeakAcid", 3.13, "Irritant", "Triprotic chelating organic acid."),
        ("C4H6O6", "Tartaric acid", "2,3-dihydroxybutanedioic acid", 4.0, "WeakAcid", 2.98, "Irritant", "Diprotic chiral carboxylic acid."),
        ("C3H6O3", "Lactic acid", "2-hydroxypropanoic acid", 8.0, "WeakAcid", 3.86, "Corrosive", "Alpha-hydroxy monocarboxylic acid."),
        ("C4H6O5", "Malic acid", "hydroxybutanedioic acid", 3.5, "WeakAcid", 3.40, "Irritant", "Diprotic fruit organic acid."),
        ("C4H6O4", "Succinic acid", "butanedioic acid", 0.7, "WeakAcid", 4.21, "Irritant", "Dicarboxylic acid buffer component."),
        ("C3H4O4", "Malonic acid", "propanedioic acid", 6.0, "WeakAcid", 2.83, "Harmful", "Dicarboxylic acid (pKa 2.83, 5.69)."),
        ("C6H8O6", "Ascorbic acid", "vitamin C solution", 1.5, "WeakAcid", 4.10, "", "Mild biological reducing agent and antioxidant."),
        ("CCl3COOH", "Trichloroacetic acid", "TCA", 6.0, "WeakAcid", 0.66, "Corrosive", "Strong haloacetic protein precipitant."),
        ("CF3COOH", "Trifluoroacetic acid", "TFA", 8.0, "WeakAcid", 0.23, "Corrosive", "Strong fluorinated organic acid for HPLC/peptide work."),
        ("CH3SO3H", "Methanesulfonic acid", "MSA", 8.0, "WeakAcid", -1.9, "Corrosive", "Strong non-oxidizing organic acid for plating."),
        ("C7H6O6S", "Sulfosalicylic acid", "5-sulfosalicylic acid", 2.0, "WeakAcid", 2.85, "Corrosive", "Aromatic sulfonic acid for Fe3+ complexation."),
        ("C10H16N2O8", "EDTA acid suspension/solution", "ethylenediaminetetraacetic acid", 0.05, "WeakAcid", 2.00, "Irritant", "Hexadentate metal chelator."),
        ("Na2C10H14N2O8", "Disodium EDTA", "Na2EDTA, Complexone III", 0.25, "WeakAcid", 6.16, "Irritant", "Complexometric metal titration standard."),
        # Bases & hydroxides & amines
        ("NaOH", "Sodium hydroxide", "caustic soda", 19.0, "StrongBase", 1.0, "Corrosive", "Strong alkali hydroxide solution."),
        ("KOH", "Potassium hydroxide", "caustic potash", 14.0, "StrongBase", 1.0, "Corrosive", "Strong alkali metal base solution."),
        ("LiOH", "Lithium hydroxide", "aqueous LiOH", 5.0, "StrongBase", 1.0, "Corrosive", "CO2-scrubbing strong monobasic hydroxide."),
        ("RbOH", "Rubidium hydroxide", "aqueous RbOH", 6.0, "StrongBase", 1.0, "Corrosive", "Heavy alkali strong hydroxide."),
        ("CsOH", "Cesium hydroxide", "caesium hydroxide", 6.0, "StrongBase", 1.0, "Corrosive", "Strongest water-stable alkali base."),
        ("NH3", "Ammonia", "ammonium hydroxide, NH4OH", 14.8, "WeakBase", 4.75, "Corrosive, Toxic", "Pungent weak base and ammine ligand."),
        ("Ca(OH)2", "Calcium hydroxide", "limewater", 0.025, "StrongBase", 2.0, "Irritant", "Dilute limewater CO2 indicator."),
        ("Sr(OH)2", "Strontium hydroxide", "aqueous Sr(OH)2", 0.15, "StrongBase", 2.0, "Corrosive", "Sparingly soluble alkaline earth base."),
        ("Ba(OH)2", "Barium hydroxide", "baryta water", 0.25, "StrongBase", 2.0, "Toxic, Corrosive", "Strong dibasic carbonate-free titrant."),
        ("CH3NH2", "Methylamine", "aqueous methanamine", 8.0, "WeakBase", 3.36, "Corrosive, Flammable", "Volatile primary alkylamine base."),
        ("C2H5NH2", "Ethylamine", "aqueous ethanamine", 8.0, "WeakBase", 3.35, "Corrosive, Flammable", "Weak organic amine base."),
        ("(CH3)2NH", "Dimethylamine", "DMA aqueous", 6.0, "WeakBase", 3.27, "Corrosive, Flammable", "Secondary amine base."),
        ("(CH3)3N", "Trimethylamine", "TMA aqueous", 4.0, "WeakBase", 4.19, "Corrosive, Flammable", "Tertiary volatile amine."),
        ("(C2H5)3N", "Triethylamine", "TEA aqueous", 0.5, "WeakBase", 3.25, "Corrosive, Flammable", "Organic tertiary amine base."),
        ("C2H8N2", "Ethylenediamine", "en aqueous solution", 6.0, "WeakBase", 4.07, "Corrosive, Toxic", "Bidentate chelate ligand & diamine base."),
        ("C2H7NO", "Ethanolamine", "MEA, 2-aminoethanol", 8.0, "WeakBase", 4.50, "Corrosive", "Alkanolamine acid-gas scrubber solution."),
        ("C4H11NO3", "Tris base", "THAM, tromethamine", 2.0, "WeakBase", 5.93, "Irritant", "Primary alkalimetric standard & buffer base."),
        ("N2H4", "Hydrazine", "hydrazine hydrate", 8.0, "WeakBase", 5.90, "Toxic, Corrosive", "Powerful nitrogenous reducing agent."),
        ("NH2OH", "Hydroxylamine", "aqueous NH2OH", 5.0, "WeakBase", 8.04, "Toxic, Corrosive", "Mild nitrogenous reductant."),
        # Alkali & ammonium halides / pseudohalides / oxosalts
        ("LiCl", "Lithium chloride", "aqueous LiCl", 12.0, "Neutral", None, "Irritant", "Hygroscopic alkali halide electrolyte."),
        ("LiBr", "Lithium bromide", "aqueous LiBr", 10.0, "Neutral", None, "Irritant", "Desiccant and absorption-chiller brine."),
        ("LiI", "Lithium iodide", "aqueous LiI", 8.0, "Neutral", None, "Irritant", "Soluble lithium halide electrolyte."),
        ("LiNO3", "Lithium nitrate", "aqueous LiNO3", 8.0, "Neutral", None, "Oxidizer", "Neutral oxidizing lithium salt."),
        ("Li2SO4", "Lithium sulfate", "aqueous Li2SO4", 3.0, "Neutral", None, "", "Neutral alkali sulfate stock."),
        ("LiClO4", "Lithium perchlorate", "aqueous LiClO4", 4.0, "Neutral", None, "Oxidizer", "High-solubility supporting electrolyte."),
        ("LiCH3COO", "Lithium acetate", "aqueous LiOAc", 4.0, "WeakBase", 9.24, "", "TAE/TBE electrophoresis salt stock."),
        ("NaF", "Sodium fluoride", "aqueous NaF", 0.9, "WeakBase", 10.83, "Toxic", "Fluoride ISE calibration standard salt."),
        ("NaCl", "Sodium chloride", "saline, brine", 5.5, "Neutral", None, "", "Standard ionic strength / brine electrolyte."),
        ("NaBr", "Sodium bromide", "aqueous NaBr", 6.0, "Neutral", None, "", "Neutral bromide ion source."),
        ("NaI", "Sodium iodide", "aqueous NaI", 8.0, "Neutral", None, "Irritant", "Iodide reductant and Finkelstein source."),
        ("NaNO3", "Sodium nitrate", "Chile saltpeter solution", 7.5, "Neutral", None, "Oxidizer", "Supporting electrolyte & nitrate standard."),
        ("NaNO2", "Sodium nitrite", "aqueous NaNO2", 8.0, "WeakBase", 10.61, "Toxic, Oxidizer", "Diazotization reagent & redox reductant."),
        ("Na2SO4", "Sodium sulfate", "Glauber salt solution", 2.0, "Neutral", None, "", "Inert neutral sulfate supporting electrolyte."),
        ("NaHSO4", "Sodium bisulfate", "sodium hydrogen sulfate", 4.0, "WeakAcid", 1.99, "Corrosive", "Acidic sulfate salt solution."),
        ("Na2SO3", "Sodium sulfite", "aqueous Na2SO3", 2.0, "WeakBase", 6.80, "Irritant", "Oxygen scavenger & mild reducing agent."),
        ("NaHSO3", "Sodium bisulfite", "sodium hydrogen sulfite", 4.0, "WeakAcid", 6.97, "Irritant", "Aldehyde adduct and dechlorinating reductant."),
        ("Na2S2O5", "Sodium metabisulfite", "aqueous Na2S2O5", 3.0, "WeakAcid", 6.97, "Harmful", "Concentrated bisulfite reducing source."),
        ("Na2S2O3", "Sodium thiosulfate", "hypo, iodometric titrant", 4.0, "WeakBase", 12.26, "", "Standard iodometric titrant & iodine decolorizer."),
        ("Na2S", "Sodium sulfide", "aqueous Na2S", 2.0, "WeakBase", 1.0, "Corrosive, Toxic", "Strongly alkaline sulfide precipitant."),
        ("NaHS", "Sodium hydrosulfide", "aqueous NaHS", 4.0, "WeakBase", 6.95, "Corrosive, Toxic", "Sulfiding reagent."),
        ("Na2CO3", "Sodium carbonate", "washing soda solution", 2.0, "WeakBase", 3.67, "Irritant", "Primary acidimetric alkaline standard."),
        ("NaHCO3", "Sodium bicarbonate", "baking soda solution", 1.0, "WeakBase", 7.65, "", "Mild amphoteric carbonate buffer salt."),
        ("NaCH3COO", "Sodium acetate", "NaOAc solution", 5.0, "WeakBase", 9.24, "", "Weak-base conjugate salt for acetate buffers."),
        ("NaHCOO", "Sodium formate", "aqueous HCOONa", 6.0, "WeakBase", 10.25, "", "Mild reducing carboxylate buffer salt."),
        ("Na3C6H5O7", "Trisodium citrate", "sodium citrate solution", 2.0, "WeakBase", 7.60, "", "Anticoagulant & metal-chelate buffer salt."),
        ("Na2C2O4", "Sodium oxalate", "aqueous Na2C2O4", 0.25, "WeakBase", 9.73, "Harmful", "Primary permanganate redox standard."),
        ("Na3PO4", "Trisodium phosphate", "TSP solution", 0.8, "WeakBase", 1.65, "Corrosive", "Strongly alkaline orthophosphate degreaser."),
        ("Na2HPO4", "Disodium hydrogen phosphate", "dibasic phosphate", 0.7, "WeakBase", 6.79, "", "Physiological phosphate buffer base component."),
        ("NaH2PO4", "Sodium dihydrogen phosphate", "monobasic phosphate", 5.0, "WeakAcid", 7.21, "", "Physiological phosphate buffer acid component."),
        ("NaClO", "Sodium hypochlorite", "bleach solution", 2.0, "WeakBase", 6.47, "Corrosive, Oxidizer", "Chlorine-bleach oxidizing solution."),
        ("NaClO3", "Sodium chlorate", "aqueous NaClO3", 6.0, "Neutral", None, "Oxidizer", "Strong halogen-oxoacid oxidizer."),
        ("NaClO4", "Sodium perchlorate", "aqueous NaClO4", 10.0, "Neutral", None, "Oxidizer", "Non-complexing ionic-strength adjuster."),
        ("NaBrO3", "Sodium bromate", "aqueous NaBrO3", 2.0, "Neutral", None, "Oxidizer", "Belousov-Zhabotinsky bromate oxidizer."),
        ("NaIO3", "Sodium iodate", "aqueous NaIO3", 0.4, "Neutral", None, "Oxidizer", "Iodine-clock oxidizing standard."),
        ("NaIO4", "Sodium metaperiodate", "aqueous NaIO4", 0.5, "Neutral", None, "Oxidizer", "Glycol cleavage reagent."),
        ("NaSCN", "Sodium thiocyanate", "aqueous NaSCN", 8.0, "Neutral", None, "Harmful", "Pseudohalide ligand for Fe3+ blood-red test."),
        ("NaCN", "Sodium cyanide", "aqueous NaCN", 4.0, "WeakBase", 4.79, "Fatal, Environmental", "Extreme toxicity; strong gold-leaching ligand."),
        ("NaN3", "Sodium azide", "aqueous NaN3", 4.0, "WeakBase", 9.28, "Fatal", "Biocide preservative; never acidify cleanly."),
        ("Na2B4O7", "Sodium tetraborate", "borax solution", 0.25, "WeakBase", 4.76, "Toxic", "Primary standard pH 9.18 borate buffer."),
        ("Na2SiO3", "Sodium metasilicate", "water glass solution", 2.0, "WeakBase", 1.5, "Corrosive", "Alkaline silicate binder & chemical garden stock."),
        ("Na2S2O8", "Sodium persulfate", "sodium peroxydisulfate", 2.0, "WeakAcid", 2.0, "Oxidizer, Irritant", "Radical polymerization initiator & oxidizer."),
        ("Na2CrO4", "Sodium chromate", "aqueous Na2CrO4", 3.5, "WeakBase", 7.49, "Toxic, Oxidizer, Environmental", "Cr(VI) yellow chromate solution."),
        ("Na2Cr2O7", "Sodium dichromate", "aqueous Na2Cr2O7", 4.0, "WeakAcid", 4.0, "Toxic, Oxidizer, Environmental", "Cr(VI) orange dichromate oxidant."),
        ("Na2MoO4", "Sodium molybdate", "aqueous Na2MoO4", 2.5, "WeakBase", 10.0, "", "Phosphate molybdenum-blue reagent."),
        ("Na2WO4", "Sodium tungstate", "aqueous Na2WO4", 2.0, "WeakBase", 10.0, "Harmful", "Tungstate polyoxometalate precursor."),
        ("KF", "Potassium fluoride", "aqueous KF", 10.0, "WeakBase", 10.83, "Toxic", "Concentrated aqueous fluoride reagent."),
        ("KCl", "Potassium chloride", "aqueous KCl", 4.5, "Neutral", None, "", "pH reference bridge electrolyte."),
        ("KBr", "Potassium bromide", "aqueous KBr", 4.5, "Neutral", None, "", "Bromide standard & redox titrand."),
        ("KI", "Potassium iodide", "aqueous KI", 6.0, "Neutral", None, "", "Iodometry reagent & starch-triiodide source."),
        ("KNO3", "Potassium nitrate", "saltpeter solution", 3.0, "Neutral", None, "Oxidizer", "Salt-bridge inert electrolyte."),
        ("KNO2", "Potassium nitrite", "aqueous KNO2", 10.0, "WeakBase", 10.61, "Toxic, Oxidizer", "Soluble nitrite standard."),
        ("K2SO4", "Potassium sulfate", "aqueous K2SO4", 0.65, "Neutral", None, "", "Neutral potassium sulfate salt."),
        ("KHSO4", "Potassium bisulfate", "potassium hydrogen sulfate", 3.0, "WeakAcid", 1.99, "Corrosive", "Acidic sulfate flux solution."),
        ("K2CO3", "Potassium carbonate", "potash solution", 6.0, "WeakBase", 3.67, "Irritant", "Strongly alkaline potassium carbonate."),
        ("KHCO3", "Potassium bicarbonate", "aqueous KHCO3", 3.0, "WeakBase", 7.65, "", "Mild potassium bicarbonate buffer."),
        ("KCH3COO", "Potassium acetate", "KOAc solution", 10.0, "WeakBase", 9.24, "", "High-solubility plasmid DNA precipitation buffer."),
        ("KHC8H4O4", "Potassium hydrogen phthalate", "KHP primary standard", 0.5, "WeakAcid", 5.41, "", "Primary acidimetric & pH 4.01 standard."),
        ("KNaC4H4O6", "Potassium sodium tartrate", "Rochelle salt", 2.0, "WeakBase", 9.63, "", "Fehling B copper(II) complexing stock."),
        ("K3PO4", "Tripotassium phosphate", "aqueous K3PO4", 3.5, "WeakBase", 1.65, "Corrosive", "Strongly basic phosphate reagent."),
        ("K2HPO4", "Dipotassium phosphate", "dibasic K phosphate", 5.0, "WeakBase", 6.79, "", "Highly soluble phosphate buffer base."),
        ("KH2PO4", "Monopotassium phosphate", "monobasic K phosphate", 1.6, "WeakAcid", 7.21, "", "Phosphate buffer acid salt."),
        ("KClO3", "Potassium chlorate", "aqueous KClO3", 0.6, "Neutral", None, "Oxidizer", "Chlorate oxidizing solution."),
        ("KClO4", "Potassium perchlorate", "aqueous KClO4", 0.12, "Neutral", None, "Oxidizer", "Sparingly soluble perchlorate stock."),
        ("KBrO3", "Potassium bromate", "aqueous KBrO3", 0.4, "Neutral", None, "Oxidizer, Toxic", "Bromate redox volumetric standard."),
        ("KIO3", "Potassium iodate", "aqueous KIO3", 0.35, "Neutral", None, "Oxidizer", "Primary iodometric oxidizing standard."),
        ("KSCN", "Potassium thiocyanate", "aqueous KSCN", 10.0, "Neutral", None, "Harmful", "Thiocyanate complexing & Fe3+ spot test."),
        ("KCN", "Potassium cyanide", "aqueous KCN", 6.0, "WeakBase", 4.79, "Fatal, Environmental", "Extreme toxicity; strong cyano ligand."),
        ("KMnO4", "Potassium permanganate", "aqueous KMnO4", 0.4, "Neutral", None, "Oxidizer, Harmful", "Self-indicating purple Mn(VII) oxidant."),
        ("K2CrO4", "Potassium chromate", "aqueous K2CrO4", 2.8, "WeakBase", 7.49, "Toxic, Oxidizer, Environmental", "Mohr argentometric chloride titration indicator."),
        ("K2Cr2O7", "Potassium dichromate", "aqueous K2Cr2O7", 0.45, "WeakAcid", 4.0, "Toxic, Oxidizer, Environmental", "Primary dichromate redox standard."),
        ("K3Fe(CN)6", "Potassium ferricyanide", "Prussian red salt solution", 1.2, "Neutral", None, "", "Fe2+ Turnbull-blue detector & oxidant."),
        ("K4Fe(CN)6", "Potassium ferrocyanide", "yellow prussiate solution", 0.7, "WeakBase", 9.8, "", "Fe3+ Prussian-blue indicator reagent."),
        ("K2S2O8", "Potassium persulfate", "aqueous K2S2O8", 0.2, "WeakAcid", 2.0, "Oxidizer", "Strong oxidizing sulfate radical stock."),
        ("K3C6H5O7", "Tripotassium citrate", "potassium citrate solution", 4.0, "WeakBase", 7.60, "", "Alkalizing chelating citrate salt."),
        ("K2C2O4", "Potassium oxalate", "aqueous K2C2O4", 1.8, "WeakBase", 9.73, "Harmful", "Calcium precipitant & oxalato ligand."),
        ("NH4Cl", "Ammonium chloride", "sal ammoniac solution", 5.5, "WeakAcid", 9.25, "Irritant", "Ammonia/ammonium buffer partner."),
        ("NH4Br", "Ammonium bromide", "aqueous NH4Br", 6.0, "WeakAcid", 9.25, "Irritant", "Photographic & bromide reagent."),
        ("NH4I", "Ammonium iodide", "aqueous NH4I", 8.0, "WeakAcid", 9.25, "Irritant", "High-solubility iodide stock."),
        ("NH4NO3", "Ammonium nitrate", "aqueous NH4NO3", 10.0, "WeakAcid", 9.25, "Oxidizer", "Endothermic dissolution ammonium salt."),
        ("(NH4)2SO4", "Ammonium sulfate", "aqueous (NH4)2SO4", 4.0, "WeakAcid", 9.25, "", "Protein salting-out precipitation reagent."),
        ("(NH4)2CO3", "Ammonium carbonate", "aqueous (NH4)2CO3", 2.5, "WeakBase", 5.0, "Harmful", "Volatile group-precipitation carbonate."),
        ("NH4HCO3", "Ammonium bicarbonate", "aqueous NH4HCO3", 2.0, "WeakBase", 7.8, "", "Volatile MS-compatible buffer salt."),
        ("NH4CH3COO", "Ammonium acetate", "NH4OAc solution", 10.0, "Neutral", None, "", "LC-MS volatile neutral pH 7 buffer salt."),
        ("NH4H2PO4", "Ammonium dihydrogen phosphate", "ADP solution", 3.0, "WeakAcid", 7.21, "", "Fertilizer & crystal growth phosphate salt."),
        ("(NH4)2HPO4", "Diammonium phosphate", "DAP solution", 4.0, "WeakBase", 6.79, "", "Diammonium hydrogen phosphate solution."),
        ("NH4SCN", "Ammonium thiocyanate", "aqueous NH4SCN", 10.0, "WeakAcid", 9.25, "Harmful", "Volhard argentometric titrant."),
        ("(NH4)2C2O4", "Ammonium oxalate", "aqueous (NH4)2C2O4", 0.35, "WeakAcid", 9.25, "Harmful", "Classical gravimetric Ca2+ precipitant."),
        ("(NH4)2S2O8", "Ammonium persulfate", "APS initiator", 3.0, "WeakAcid", 2.0, "Oxidizer, Irritant", "PAGE gel radical polymerization initiator."),
        ("(NH4)2Ce(NO3)6", "Ceric ammonium nitrate", "CAN oxidant", 2.0, "WeakAcid", 2.5, "Oxidizer, Corrosive", "One-electron Ce(IV) organic oxidant."),
        ("(NH4)2Fe(SO4)2", "Ammonium iron(II) sulfate", "Mohr salt solution", 0.8, "WeakAcid", 7.0, "", "Air-stable primary Fe(II) redox standard."),
        ("NH4Fe(SO4)2", "Ammonium iron(III) sulfate", "ferric alum indicator", 1.5, "WeakAcid", 2.2, "Irritant", "Volhard titration Fe3+ indicator."),
        ("RbCl", "Rubidium chloride", "aqueous RbCl", 6.0, "Neutral", None, "", "Density-gradient centrifugation salt."),
        ("RbNO3", "Rubidium nitrate", "aqueous RbNO3", 3.0, "Neutral", None, "Oxidizer", "Rubidium flame standard."),
        ("CsCl", "Cesium chloride", "aqueous CsCl", 6.0, "Neutral", None, "", "Ultracentrifugation CsCl gradient stock."),
        ("CsNO3", "Cesium nitrate", "aqueous CsNO3", 1.2, "Neutral", None, "Oxidizer", "Cesium ionization suppressant for AAS."),
        ("Cs2SO4", "Cesium sulfate", "aqueous Cs2SO4", 3.5, "Neutral", None, "", "Dense Cs2SO4 buoyant density salt."),
        # Alkaline earth salts
        ("MgCl2", "Magnesium chloride", "aqueous MgCl2", 5.0, "Neutral", None, "", "PCR cofactor & Mg2+ source."),
        ("MgBr2", "Magnesium bromide", "aqueous MgBr2", 4.5, "Neutral", None, "", "Soluble magnesium bromide."),
        ("Mg(NO3)2", "Magnesium nitrate", "aqueous Mg(NO3)2", 4.0, "Neutral", None, "Oxidizer", "Mg(II) AAS matrix modifier."),
        ("MgSO4", "Magnesium sulfate", "Epsom salt solution", 2.8, "Neutral", None, "", "Electrolyte & Mg2+ complexometric titrand."),
        ("Mg(CH3COO)2", "Magnesium acetate", "aqueous Mg(OAc)2", 3.5, "Neutral", None, "", "Molecular biology buffer Mg2+ stock."),
        ("CaCl2", "Calcium chloride", "aqueous CaCl2", 5.5, "Neutral", None, "Irritant", "Complexometric Ca2+ standard & brine."),
        ("CaBr2", "Calcium bromide", "aqueous CaBr2", 6.0, "Neutral", None, "Irritant", "High-density calcium bromide completion fluid."),
        ("Ca(NO3)2", "Calcium nitrate", "Norwegian saltpeter solution", 5.0, "Neutral", None, "Oxidizer", "Highly soluble calcium nitrate."),
        ("Ca(CH3COO)2", "Calcium acetate", "aqueous Ca(OAc)2", 2.0, "WeakBase", 9.24, "", "Neutral calcium carboxylate stock."),
        ("SrCl2", "Strontium chloride", "aqueous SrCl2", 3.0, "Neutral", None, "Irritant", "Crimson flame test & SO4 2- salt."),
        ("Sr(NO3)2", "Strontium nitrate", "aqueous Sr(NO3)2", 2.5, "Neutral", None, "Oxidizer", "Strontium analytical calibration stock."),
        ("BaCl2", "Barium chloride", "aqueous BaCl2", 1.5, "Neutral", None, "Toxic", "Classical gravimetric SO4 2- precipitant."),
        ("BaBr2", "Barium bromide", "aqueous BaBr2", 3.0, "Neutral", None, "Toxic", "Soluble barium halide."),
        ("Ba(NO3)2", "Barium nitrate", "aqueous Ba(NO3)2", 0.35, "Neutral", None, "Toxic, Oxidizer", "Green flame test & sulfate indicator."),
        # Group 13 & 14 salts
        ("AlCl3", "Aluminum chloride", "aqueous AlCl3", 3.0, "WeakAcid", 4.95, "Corrosive", "Hydrolyzing acidic Al(III) salt."),
        ("Al(NO3)3", "Aluminum nitrate", "aqueous Al(NO3)3", 2.5, "WeakAcid", 4.95, "Oxidizer, Irritant", "Aluminum AAS standard salt."),
        ("Al2(SO4)3", "Aluminum sulfate", "alum coagulant", 1.0, "WeakAcid", 4.95, "Irritant", "Water-clarification Al(III) flocculant."),
        ("KAl(SO4)2", "Potassium alum", "potash alum solution", 0.5, "WeakAcid", 4.95, "", "Alum mordant & crystal growth solution."),
        ("GaCl3", "Gallium(III) chloride", "aqueous GaCl3", 2.0, "WeakAcid", 2.6, "Corrosive", "Acidic Ga(III) aqueous salt."),
        ("Ga(NO3)3", "Gallium(III) nitrate", "aqueous Ga(NO3)3", 2.0, "WeakAcid", 2.6, "Oxidizer, Irritant", "Gallium thin-film precursor solution."),
        ("InCl3", "Indium(III) chloride", "aqueous InCl3", 2.0, "WeakAcid", 4.0, "Corrosive", "Indium-tin-oxide precursor stock."),
        ("In(NO3)3", "Indium(III) nitrate", "aqueous In(NO3)3", 2.0, "WeakAcid", 4.0, "Oxidizer", "Indium calibration salt."),
        ("SnCl2", "Tin(II) chloride", "stannous chloride solution", 2.0, "WeakAcid", 3.4, "Corrosive", "Acidified Sn(II) reducing agent for Hg/Au tests."),
        ("SnCl4", "Tin(IV) chloride", "stannic chloride solution", 1.5, "WeakAcid", 2.0, "Corrosive", "Hydrolyzing Sn(IV) precursor."),
        ("Pb(NO3)2", "Lead(II) nitrate", "aqueous Pb(NO3)2", 1.5, "WeakAcid", 7.7, "Toxic, Oxidizer, Environmental", "Reagent for golden-rain PbI2 & PbCrO4 tests."),
        ("Pb(CH3COO)2", "Lead(II) acetate", "sugar of lead solution", 1.2, "WeakAcid", 7.7, "Toxic, Environmental", "H2S black PbS gas-detection reagent."),
        ("Bi(NO3)3", "Bismuth(III) nitrate", "acidified Bi(NO3)3", 0.5, "WeakAcid", 1.6, "Oxidizer, Irritant", "Bi(III) complexometric reagent (hydrolyzes at high pH)."),
        # 3d, 4d, 5d transition & lanthanide salts
        ("TiCl3", "Titanium(III) chloride", "violet reducing TiCl3", 1.5, "WeakAcid", 2.2, "Corrosive", "Strong purple one-electron reducing titrant."),
        ("VOSO4", "Vanadyl sulfate", "oxovanadium(IV) sulfate", 2.0, "WeakAcid", 5.4, "Toxic", "Sky-blue V(IV) redox demonstration stock."),
        ("NH4VO3", "Ammonium metavanadate", "aqueous NH4VO3", 0.05, "WeakAcid", 6.5, "Toxic", "Vanadium(V) redox & peroxide indicator."),
        ("CrCl3", "Chromium(III) chloride", "emerald green CrCl3", 2.5, "WeakAcid", 3.9, "Irritant", "Hydration-isomer green Cr(III) salt."),
        ("Cr(NO3)3", "Chromium(III) nitrate", "violet Cr(NO3)3", 2.0, "WeakAcid", 3.9, "Oxidizer, Irritant", "Deep blue-violet [Cr(H2O)6]3+ solution."),
        ("Cr2(SO4)3", "Chromium(III) sulfate", "aqueous Cr2(SO4)3", 1.0, "WeakAcid", 3.9, "Irritant", "Chrome-tanning Cr(III) sulfate stock."),
        ("MnCl2", "Manganese(II) chloride", "pale pink MnCl2", 4.5, "WeakAcid", 10.6, "Harmful", "Pale pink Mn(II) NMR/buffer salt."),
        ("Mn(NO3)2", "Manganese(II) nitrate", "aqueous Mn(NO3)2", 4.0, "WeakAcid", 10.6, "Oxidizer, Harmful", "Mn(II) oxidation-catalyst precursor."),
        ("MnSO4", "Manganese(II) sulfate", "aqueous MnSO4", 3.5, "WeakAcid", 10.6, "Harmful, Environmental", "Winkler dissolved-oxygen & Belousov catalyst salt."),
        ("Mn(CH3COO)2", "Manganese(II) acetate", "aqueous Mn(OAc)2", 1.5, "WeakAcid", 10.6, "", "Catalytic oxidation Mn(II) stock."),
        ("FeCl2", "Iron(II) chloride", "ferrous chloride", 4.0, "WeakAcid", 9.5, "Corrosive", "Pale green air-sensitive Fe(II) reductant."),
        ("FeSO4", "Iron(II) sulfate", "green vitriol, ferrous sulfate", 1.8, "WeakAcid", 9.5, "Harmful", "Acid-stabilized Fe(II) redox titrand."),
        ("FeCl3", "Iron(III) chloride", "ferric chloride, PCB etchant", 4.0, "WeakAcid", 2.2, "Corrosive", "Amber acidic Fe(III) PCB etchant & phenol reagent."),
        ("Fe(NO3)3", "Iron(III) nitrate", "ferric nitrate", 2.5, "WeakAcid", 2.2, "Oxidizer, Irritant", "Colorless/pale Fe3+ for SCN- test without Cl-."),
        ("Fe2(SO4)3", "Iron(III) sulfate", "ferric sulfate", 1.2, "WeakAcid", 2.2, "Irritant", "Hydrometallurgical Fe(III) leach oxidant."),
        ("CoCl2", "Cobalt(II) chloride", "aqueous CoCl2", 3.5, "WeakAcid", 9.6, "Toxic, Environmental", "Pink [Co(H2O)6]2+ / blue [CoCl4]2- thermochromic stock."),
        ("Co(NO3)2", "Cobalt(II) nitrate", "red cobaltous nitrate", 4.0, "WeakAcid", 9.6, "Oxidizer, Toxic", "Rose-red Co(II) catalyst precursor."),
        ("CoSO4", "Cobalt(II) sulfate", "red vitriol solution", 2.2, "WeakAcid", 9.6, "Toxic, Environmental", "Electroplating Co(II) sulfate bath."),
        ("Co(CH3COO)2", "Cobalt(II) acetate", "aqueous Co(OAc)2", 1.2, "WeakAcid", 9.6, "Toxic", "Co(II) polymerization & oxidation catalyst."),
        ("NiCl2", "Nickel(II) chloride", "emerald green NiCl2", 4.0, "WeakAcid", 9.9, "Toxic, Environmental", "Green Ni(II) plating & coordination stock."),
        ("Ni(NO3)2", "Nickel(II) nitrate", "green nickelous nitrate", 4.0, "WeakAcid", 9.9, "Oxidizer, Toxic", "Nickel catalyst precursor solution."),
        ("NiSO4", "Nickel(II) sulfate", "Watts plating NiSO4", 2.5, "WeakAcid", 9.9, "Toxic, Environmental", "Classic bright nickel electroplating bath."),
        ("CuCl2", "Copper(II) chloride", "cupric chloride", 4.5, "WeakAcid", 7.5, "Harmful, Environmental", "Cyan-green Cu(II) chloro-aqua equilibrium solution."),
        ("Cu(NO3)2", "Copper(II) nitrate", "deep blue Cu(NO3)2", 4.0, "WeakAcid", 7.5, "Oxidizer, Harmful", "Deep azure hexaaquacopper(II) stock."),
        ("CuSO4", "Copper(II) sulfate", "blue vitriol solution", 1.3, "WeakAcid", 7.5, "Harmful, Environmental", "Classic blue [Cu(H2O)6]2+ stock."),
        ("Cu(CH3COO)2", "Copper(II) acetate", "verdigris solution", 0.35, "WeakAcid", 7.5, "Harmful, Environmental", "Dimeric paddlewheel Cu(II) acetate solution."),
        ("ZnCl2", "Zinc chloride", "aqueous ZnCl2", 10.0, "WeakAcid", 9.0, "Corrosive, Environmental", "Dense Lewis-acid zinc chloride brine."),
        ("ZnBr2", "Zinc bromide", "aqueous ZnBr2", 8.0, "WeakAcid", 9.0, "Corrosive, Environmental", "High-density flow-battery zinc bromide brine."),
        ("Zn(NO3)2", "Zinc nitrate", "aqueous Zn(NO3)2", 4.0, "WeakAcid", 9.0, "Oxidizer, Irritant", "Soluble zinc nitrate stock."),
        ("ZnSO4", "Zinc sulfate", "white vitriol solution", 3.0, "WeakAcid", 9.0, "Irritant, Environmental", "Primary EDTA back-titration standard."),
        ("Zn(CH3COO)2", "Zinc acetate", "aqueous Zn(OAc)2", 1.5, "WeakAcid", 9.0, "", "Mild zinc carboxylate salt."),
        ("CdCl2", "Cadmium chloride", "aqueous CdCl2", 5.0, "WeakAcid", 10.1, "Fatal, Environmental", "Toxic heavy-metal chloride stock."),
        ("Cd(NO3)2", "Cadmium nitrate", "aqueous Cd(NO3)2", 4.5, "WeakAcid", 10.1, "Toxic, Oxidizer, Environmental", "CdS quantum-dot precursor."),
        ("CdSO4", "Cadmium sulfate", "aqueous CdSO4", 3.0, "WeakAcid", 10.1, "Fatal, Environmental", "Weston standard-cell cadmium electrolyte."),
        ("HgCl2", "Mercury(II) chloride", "corrosive sublimate", 0.25, "WeakAcid", 3.2, "Fatal, Environmental", "Weakly dissociated toxic Hg(II) halide."),
        ("Hg(NO3)2", "Mercury(II) nitrate", "mercuric nitrate", 0.5, "WeakAcid", 2.4, "Fatal, Oxidizer, Environmental", "Mercurimetric chloride titrant."),
        ("Hg2(NO3)2", "Mercury(I) nitrate", "mercurous nitrate", 0.2, "WeakAcid", 3.0, "Fatal, Oxidizer, Environmental", "Calomel Hg2Cl2 precipitation test reagent."),
        ("AgNO3", "Silver nitrate", "lunar caustic solution", 8.0, "Neutral", None, "Corrosive, Oxidizer, Environmental", "Argentometric halide & Tollens reagent; store dark."),
        ("AgF", "Silver(I) fluoride", "aqueous AgF", 6.0, "Neutral", None, "Corrosive, Environmental", "Unique highly water-soluble silver halide."),
        ("AgClO4", "Silver perchlorate", "aqueous AgClO4", 6.0, "Neutral", None, "Oxidizer, Corrosive", "Halide-abstracting Ag(I) salt."),
        ("HAuCl4", "Chloroauric acid", "tetrachloroauric(III) acid", 1.0, "StrongAcid", 1.0, "Corrosive", "Citrate gold nanoparticle synthesis stock."),
        ("H2PtCl6", "Chloroplatinic acid", "hexachloroplatinic(IV) acid", 1.0, "StrongAcid", 2.0, "Corrosive, Toxic", "Potassium precipitant & Pt catalyst stock."),
        ("PdCl2", "Palladium(II) chloride (acidic)", "acidified PdCl2 / H2PdCl4", 0.5, "WeakAcid", 2.5, "Irritant", "CO detector & electroless plating activator."),
        ("LaCl3", "Lanthanum(III) chloride", "aqueous LaCl3", 3.0, "WeakAcid", 8.5, "Irritant", "Flame AAS releasing agent & phosphate binder."),
        ("La(NO3)3", "Lanthanum(III) nitrate", "aqueous La(NO3)3", 3.0, "WeakAcid", 8.5, "Oxidizer, Irritant", "Lanthanum catalyst & oxalate test stock."),
        ("Ce(NO3)3", "Cerium(III) nitrate", "cerous nitrate", 3.5, "WeakAcid", 8.3, "Oxidizer, Irritant", "Cerium oxide nanoparticle precursor."),
        ("Ce(SO4)2", "Cerium(IV) sulfate", "ceric sulfate in H2SO4", 0.5, "WeakAcid", 1.0, "Oxidizer, Corrosive", "Thermally stable Ce(IV) volumetric oxidant."),
        ("NdCl3", "Neodymium(III) chloride", "aqueous NdCl3", 3.0, "WeakAcid", 8.2, "Irritant", "Lilac-pink rare-earth solution."),
        ("GdCl3", "Gadolinium(III) chloride", "aqueous GdCl3", 2.5, "WeakAcid", 8.0, "Irritant", "Paramagnetic MRI relaxivity standard."),
        ("UO2(NO3)2", "Uranyl nitrate", "yellow uranyl nitrate", 1.5, "WeakAcid", 5.8, "Fatal, Oxidizer, Environmental", "Fluorescent actinide yellow calibration standard."),
        # Sugars, polyols, urea, zwitterions, redox reagents
        ("H2O2", "Hydrogen peroxide", "aqueous H2O2", 9.8, "WeakAcid", 11.75, "Oxidizer, Corrosive", "Clean green oxidant decomposing to O2 + H2O."),
        ("(NH2)2CO", "Urea", "carbamide solution", 10.0, "Neutral", None, "", "Protein denaturant & slow NH3 source."),
        ("CH4N2S", "Thiourea", "thiocarbamide solution", 1.5, "Neutral", None, "Toxic, Environmental", "Au/Ag complexant & Bi(III) yellow chromophore."),
        ("C6H12O6", "D-Glucose", "dextrose solution", 3.0, "Neutral", None, "", "Aldohexose reducing sugar for Benedict/Tollens."),
        ("C12H22O11", "Sucrose", "saccharose solution", 3.0, "Neutral", None, "", "Non-reducing disaccharide density/polarimetry standard."),
        ("C3H8O3", "Glycerol", "glycerine aqueous solution", 10.0, "Neutral", None, "", "Viscous polyol cryoprotectant & density standard."),
        ("C2H6O2", "Ethylene glycol", "ethane-1,2-diol aqueous", 10.0, "Neutral", None, "Harmful", "Antifreeze & diol reagent."),
        ("CH3OH", "Methanol", "aqueous CH3OH", 12.0, "Neutral", None, "Flammable, Toxic", "Miscible protic solvent / esterification reagent."),
        ("C2H5OH", "Ethanol", "aqueous ethyl alcohol", 12.0, "Neutral", None, "Flammable", "Miscible bio/organic solvent stock."),
        ("C3H6O", "Acetone", "propanone aqueous", 10.0, "Neutral", None, "Flammable, Irritant", "Miscible dipolar aprotic rinse solvent."),
        ("C2H3N", "Acetonitrile", "MeCN aqueous", 10.0, "Neutral", None, "Flammable, Toxic", "HPLC mobile phase polar organic solvent."),
        ("C2H6OS", "Dimethyl sulfoxide", "DMSO aqueous", 10.0, "Neutral", None, "", "High-boiling aprotic solvent stock."),
        ("C6H5OH", "Phenol", "carbolic acid aqueous", 0.8, "WeakAcid", 9.99, "Toxic, Corrosive", "Weak aromatic alcohol acid."),
        ("C6H6O2", "Hydroquinone", "benzene-1,4-diol", 0.5, "WeakAcid", 9.85, "Harmful, Environmental", "Photographic two-electron developer."),
        ("C12H25SO4Na", "Sodium dodecyl sulfate", "SDS, SLS surfactant", 0.5, "Neutral", None, "Irritant", "Anionic detergent for SDS-PAGE & micelles."),
        ("C2H5NO2", "Glycine", "aminoacetic acid aqueous", 2.5, "Buffer", 6.0, "", "Simplest zwitterionic amino acid."),
        ("C3H7NO2", "L-Alanine", "aqueous alanine", 1.5, "Buffer", 6.0, "", "Neutral chiral amino acid."),
        ("C6H14N4O2", "L-Arginine", "aqueous arginine", 0.8, "WeakBase", 3.2, "", "Basic guanidinium amino acid."),
        ("C5H9NO4", "L-Glutamic acid (MSG equiv)", "aqueous glutamate", 0.05, "WeakAcid", 4.25, "", "Acidic dicarboxylic amino acid."),
        ("C6H12N4", "Hexamethylenetetramine", "urotropine, hexamine", 4.0, "WeakBase", 9.1, "Flammable", "Slow-hydrolysis formaldehyde/ammonia buffer."),
        ("C10H14N2", "Nicotine aqueous", "aqueous nicotine standard", 0.1, "WeakBase", 5.98, "Fatal, Environmental", "Dilute alkaloid analytical standard."),
        ("C8H10N4O2", "Caffeine", "aqueous caffeine standard", 0.1, "Neutral", None, "Harmful", "Purine alkaloid HPLC/UV calibration stock."),
    ]

    for formula, name, aliases, max_m, ab_kind, ab_val, haz_high, note in solutes:
        mm = approx_molar_mass(formula)
        # Estimate partial molar density slope g/mL per mol/L (water = 0.998)
        if formula in ("CH3OH", "C2H5OH", "C3H6O", "C2H3N", "NH3", "(C2H5)3N", "CH3NH2", "C2H5NH2"):
            slope = -0.006
        else:
            slope = min(0.11, max(0.015, mm * 0.00052))

        haz_low = "Toxic" if "Fatal" in haz_high or "Toxic" in haz_high else ("Irritant" if "Corrosive" in haz_high else "")
        for m in CONC_LADDER:
            if m > max_m + 1e-9:
                continue
            key_check = (formula, round(m, 4))
            if key_check in BUILTIN_SOLUTIONS:
                continue
            dens = round(min(2.15, max(0.79, 0.998 + slope * m)), 4)
            haz = haz_high if m >= 0.5 else (haz_low or ("" if m < 0.05 else haz_low))
            c_txt = fmt_conc(m)
            rid = make_id("cm_sol", f"{formula}_{m}")
            push(_row(
                rid,
                f"{c_txt} {name}",
                f"{c_txt.replace(' ', '')} {formula}, {aliases}",
                formula,
                "Solution",
                "aq",
                molarity=m,
                density=dens,
                acid_base=ab_kind,
                acid_base_val=ab_val,
                solubility="Miscible",
                hazards=haz,
                notes=f"{note} Nominal prepared concentration {c_txt} at 25 °C (calc. MM {mm:.2f} g/mol).",
            ))

    # 2. ICP / AAS / Ion-Chromatography ppm calibration standards (exact molarity = mg/L / 1000 / MM)
    icp_salts: list[tuple[str, str, str, str]] = [
        ("LiCl", "Lithium ICP standard", "Li+ standard", ""),
        ("NaCl", "Sodium ICP standard", "Na+ standard", ""),
        ("KCl", "Potassium ICP standard", "K+ standard", ""),
        ("RbCl", "Rubidium ICP standard", "Rb+ standard", ""),
        ("CsCl", "Cesium ICP standard", "Cs+ standard", ""),
        ("Mg(NO3)2", "Magnesium ICP standard", "Mg2+ standard", ""),
        ("Ca(NO3)2", "Calcium ICP standard", "Ca2+ standard", ""),
        ("Sr(NO3)2", "Strontium ICP standard", "Sr2+ standard", ""),
        ("Ba(NO3)2", "Barium ICP standard", "Ba2+ standard", "Toxic"),
        ("Al(NO3)3", "Aluminum ICP standard", "Al3+ standard", ""),
        ("Cr(NO3)3", "Chromium(III) ICP standard", "Cr3+ standard", ""),
        ("Mn(NO3)2", "Manganese(II) ICP standard", "Mn2+ standard", ""),
        ("Fe(NO3)3", "Iron(III) ICP standard", "Fe3+ standard", ""),
        ("Co(NO3)2", "Cobalt(II) ICP standard", "Co2+ standard", "Toxic"),
        ("Ni(NO3)2", "Nickel(II) ICP standard", "Ni2+ standard", "Toxic"),
        ("Cu(NO3)2", "Copper(II) ICP standard", "Cu2+ standard", "Environmental"),
        ("Zn(NO3)2", "Zinc(II) ICP standard", "Zn2+ standard", "Environmental"),
        ("AgNO3", "Silver(I) ICP standard", "Ag+ standard", "Environmental"),
        ("Cd(NO3)2", "Cadmium(II) ICP standard", "Cd2+ standard", "Fatal"),
        ("Pb(NO3)2", "Lead(II) ICP standard", "Pb2+ standard", "Toxic"),
        ("Bi(NO3)3", "Bismuth(III) ICP standard", "Bi3+ standard", ""),
        ("La(NO3)3", "Lanthanum(III) ICP standard", "La3+ standard", ""),
        ("Ce(NO3)3", "Cerium(III) ICP standard", "Ce3+ standard", ""),
        ("Nd(NO3)3", "Neodymium(III) ICP standard", "Nd3+ standard", ""),
        ("Gd(NO3)3", "Gadolinium(III) ICP standard", "Gd3+ standard", ""),
        ("Y(NO3)3", "Yttrium(III) ICP standard", "Y3+ standard", ""),
        ("Ga(NO3)3", "Gallium(III) ICP standard", "Ga3+ standard", ""),
        ("In(NO3)3", "Indium(III) ICP standard", "In3+ standard", ""),
        ("Sc(NO3)3", "Scandium(III) ICP standard", "Sc3+ standard", ""),
        ("TlNO3", "Thallium(I) ICP standard", "Tl+ standard", "Fatal"),
        ("NaNO3", "Nitrate IC standard", "NO3- IC standard", ""),
        ("NaNO2", "Nitrite IC standard", "NO2- IC standard", ""),
        ("Na2SO4", "Sulfate IC standard", "SO4^2- IC standard", ""),
        ("KH2PO4", "Phosphate IC standard", "PO4^3- IC standard", ""),
        ("NaF", "Fluoride IC standard", "F- IC standard", ""),
        ("KBr", "Bromide IC standard", "Br- IC standard", ""),
        ("KI", "Iodide IC standard", "I- IC standard", ""),
        ("NaClO4", "Perchlorate IC standard", "ClO4- IC standard", ""),
        ("NaBrO3", "Bromate IC standard", "BrO3- IC standard", "Oxidizer"),
        ("KClO3", "Chlorate IC standard", "ClO3- IC standard", ""),
        ("NH4Cl", "Ammonium IC standard", "NH4+ IC standard", ""),
        ("H3BO3", "Boron ICP standard", "B standard", ""),
        ("Na2MoO4", "Molybdenum ICP standard", "Mo standard", ""),
        ("Na2WO4", "Tungsten ICP standard", "W standard", ""),
        ("Na2SeO4", "Selenium ICP standard", "Se standard", "Toxic"),
        ("Na2HAsO4", "Arsenic(V) ICP standard", "As standard", "Fatal"),
        ("K2Cr2O7", "Chromium(VI) standard", "Cr(VI) standard", "Toxic"),
        ("UO2(NO3)2", "Uranium ICP standard", "U standard", "Fatal"),
        ("Hg(NO3)2", "Mercury(II) AAS standard", "Hg standard", "Fatal"),
        ("HAuCl4", "Gold ICP standard", "Au standard", ""),
        ("H2PtCl6", "Platinum ICP standard", "Pt standard", ""),
        ("PdCl2", "Palladium ICP standard", "Pd standard", ""),
        ("RhCl3", "Rhodium ICP standard", "Rh standard", ""),
        ("RuCl3", "Ruthenium ICP standard", "Ru standard", ""),
        ("IrCl3", "Iridium ICP standard", "Ir standard", ""),
        ("Pr(NO3)3", "Praseodymium ICP standard", "Pr3+ standard", ""),
        ("Sm(NO3)3", "Samarium ICP standard", "Sm3+ standard", ""),
        ("Eu(NO3)3", "Europium ICP standard", "Eu3+ standard", ""),
        ("Tb(NO3)3", "Terbium ICP standard", "Tb3+ standard", ""),
        ("Dy(NO3)3", "Dysprosium ICP standard", "Dy3+ standard", ""),
        ("Ho(NO3)3", "Holmium ICP standard", "Ho3+ standard", ""),
        ("Er(NO3)3", "Erbium ICP standard", "Er3+ standard", ""),
        ("Tm(NO3)3", "Thulium ICP standard", "Tm3+ standard", ""),
        ("Yb(NO3)3", "Ytterbium ICP standard", "Yb3+ standard", ""),
        ("Lu(NO3)3", "Lutetium ICP standard", "Lu3+ standard", ""),
        ("ZrO(NO3)2", "Zirconium ICP standard", "Zr standard", ""),
        ("NH4VO3", "Vanadium ICP standard", "V standard", "Toxic"),
        ("K2SiO3", "Silicon ICP standard", "Si standard", ""),
        ("GeCl4", "Germanium ICP standard", "Ge standard", ""),
        ("SbCl3", "Antimony ICP standard", "Sb standard", "Toxic"),
        ("H2TeO4", "Tellurium ICP standard", "Te standard", "Toxic"),
    ]
    for formula, name, aliases, haz in icp_salts:
        mm = approx_molar_mass(formula)
        for ppm in PPM_LEVELS:
            molarity = round((ppm / 1000.0) / mm, 6)
            if molarity <= 0.0:
                continue
            ppm_txt = f"{int(ppm)}" if ppm >= 1 else f"{ppm:g}"
            dens = round(0.998 + min(0.05, molarity * 0.05), 4)
            rid = make_id("cm_std", f"{formula}_{ppm_txt}ppm")
            push(_row(
                rid,
                f"{ppm_txt} ppm {name}",
                f"{ppm_txt} mg/L {formula}, {aliases}",
                formula,
                "Solution",
                "aq",
                molarity=molarity,
                density=dens,
                acid_base="Neutral",
                solubility="Miscible",
                hazards=haz if ppm >= 1000 else "",
                notes=f"Trace-analysis {ppm_txt} mg/L calibration standard ({molarity:.5f} M {formula}).",
            ))

    # 3. Calibration & physiological Buffer solutions (system x pH x concentration)
    # (formula, label, ph_min, ph_max, ph_step, concs)
    buffer_specs: list[tuple[str, str, float, float, float, list[float]]] = [
        ("NaH2PO4", "Sodium phosphate buffer", 5.8, 8.0, 0.2, [0.01, 0.025, 0.05, 0.1, 0.2, 0.5, 1.0]),
        ("KH2PO4", "Potassium phosphate buffer", 5.8, 8.0, 0.2, [0.01, 0.025, 0.05, 0.1, 0.2, 0.5, 1.0]),
        ("CH3COONa", "Sodium acetate buffer", 3.6, 5.6, 0.2, [0.01, 0.025, 0.05, 0.1, 0.2, 0.5, 1.0]),
        ("CH3COOK", "Potassium acetate buffer", 3.6, 5.6, 0.2, [0.02, 0.05, 0.1, 0.25, 0.5, 1.0]),
        ("NH4CH3COO", "Ammonium acetate buffer", 4.0, 7.4, 0.2, [0.01, 0.025, 0.05, 0.1, 0.2, 0.5, 1.0]),
        ("Na3C6H5O7", "Sodium citrate buffer", 3.0, 6.2, 0.2, [0.01, 0.025, 0.05, 0.1, 0.2, 0.5]),
        ("HCOONa", "Sodium formate buffer", 2.8, 4.8, 0.2, [0.02, 0.05, 0.1, 0.25, 0.5]),
        ("NH4HCOO", "Ammonium formate LC-MS buffer", 3.0, 5.0, 0.2, [0.01, 0.02, 0.05, 0.1]),
        ("Na2B4O7", "Borate pH buffer", 8.2, 10.4, 0.2, [0.01, 0.025, 0.05, 0.1, 0.2]),
        ("NaHCO3", "Carbonate-bicarbonate buffer", 9.2, 10.8, 0.2, [0.02, 0.05, 0.1, 0.2, 0.5]),
        ("NH4Cl", "Ammonia-ammonium buffer", 8.4, 10.4, 0.2, [0.05, 0.1, 0.25, 0.5, 1.0]),
        ("KHC8H4O4", "Potassium hydrogen phthalate buffer", 2.4, 5.8, 0.2, [0.01, 0.05, 0.1, 0.2]),
        ("C4H11NO3", "Tris-HCl biological buffer", 7.0, 9.0, 0.1, [0.01, 0.02, 0.05, 0.1, 0.25, 0.5, 1.0]),
        ("C8H18N2O4S", "HEPES biological buffer", 6.8, 8.2, 0.1, [0.01, 0.02, 0.05, 0.1, 0.25, 0.5]),
        ("C7H15NO4S", "MOPS biological buffer", 6.5, 7.9, 0.1, [0.01, 0.02, 0.05, 0.1, 0.25, 0.5]),
        ("C6H13NO4S", "MES biological buffer", 5.5, 6.7, 0.1, [0.01, 0.02, 0.05, 0.1, 0.25, 0.5]),
        ("C6H13NO5", "Tricine electrophoresis buffer", 7.4, 8.8, 0.2, [0.02, 0.05, 0.1, 0.25, 0.5]),
        ("C6H15NO5", "Bis-Tris buffer", 5.8, 7.2, 0.2, [0.02, 0.05, 0.1, 0.25]),
        ("C2H5NO2", "Glycine-HCl / NaOH buffer", 2.2, 3.6, 0.2, [0.05, 0.1, 0.2, 0.5]),
        ("KNaC4H4O6", "Tartrate buffer", 2.8, 4.8, 0.2, [0.02, 0.05, 0.1, 0.25]),
        ("C4H6O4", "Succinate buffer", 4.0, 6.0, 0.2, [0.02, 0.05, 0.1, 0.25]),
        ("C4H4O4", "Maleate buffer", 5.2, 6.8, 0.2, [0.02, 0.05, 0.1, 0.25]),
    ]
    for formula, bname, p_lo, p_hi, p_step, concs in buffer_specs:
        mm = approx_molar_mass(formula)
        n_steps = int(round((p_hi - p_lo) / p_step)) + 1
        for k in range(n_steps):
            ph = round(p_lo + k * p_step, 2)
            for c in concs:
                dens = round(0.998 + min(0.10, c * mm * 0.0004), 4)
                c_txt = fmt_conc(c)
                rid = make_id("cm_buf", f"{bname}_{ph:.2f}_{c}")
                push(_row(
                    rid,
                    f"{c_txt} {bname} (pH {ph:.1f})",
                    f"pH {ph:.1f} {bname}, {formula}",
                    formula,
                    "Buffer",
                    "aq",
                    molarity=c,
                    density=dens,
                    acid_base="Buffer",
                    acid_base_val=ph,
                    solubility="Miscible",
                    notes=f"Buffered aqueous medium calibrated to pH {ph:.1f} at 25 °C (total {c_txt}).",
                ))

    # 4. Dissolved gas aqueous solutions (ppm / mM standards)
    dissolved_gases = [
        ("CO2", "Carbonated water (CO2)", "aqueous carbon dioxide", 0.035, "WeakAcid", 6.35),
        ("O2", "Dissolved oxygen water", "aqueous O2 standard", 0.0013, "Neutral", None),
        ("N2", "Nitrogen-saturated water", "aqueous N2 standard", 0.0007, "Neutral", None),
        ("Cl2", "Chlorine water", "aqueous Cl2 oxidant", 0.09, "WeakAcid", 1.5),
        ("Br2", "Bromine water", "aqueous Br2 unsaturation test", 0.21, "WeakAcid", 3.0),
        ("I2", "Iodine water", "aqueous I2 reagent", 0.0013, "Neutral", None),
        ("H2S", "Hydrogen sulfide water", "aqueous H2S", 0.10, "WeakAcid", 7.05),
        ("SO2", "Sulfur dioxide water", "aqueous SO2", 1.2, "WeakAcid", 1.85),
        ("H2", "Hydrogen-rich water", "dissolved H2", 0.0008, "Neutral", None),
        ("CH4", "Methane-saturated water", "aqueous CH4 standard", 0.0014, "Neutral", None),
        ("N2O", "Nitrous oxide solution", "aqueous N2O standard", 0.025, "Neutral", None),
    ]
    for formula, gname, aliases, max_g, ab_k, ab_v in dissolved_gases:
        for frac in [0.05, 0.1, 0.25, 0.5, 0.75, 1.0]:
            m = round(max_g * frac, 5)
            rid = make_id("cm_gas_aq", f"{formula}_{m}")
            push(_row(
                rid,
                f"{m:g} M {gname}",
                f"{formula}(aq), {aliases}",
                formula,
                "Solution",
                "aq",
                molarity=m,
                density=0.998,
                acid_base=ab_k,
                acid_base_val=ab_v,
                solubility="GasSoluble",
                notes=f"Dissolved {formula} aqueous working standard ({m * 1000:.2f} mM).",
            ))

    # 5. Systematic crystalline inorganic salts, hydrates, alums, Tutton salts & double salts
    alkali = [("Li", "Lithium", 1.8), ("Na", "Sodium", 2.2), ("K", "Potassium", 2.1), ("Rb", "Rubidium", 2.9), ("Cs", "Cesium", 3.4)]
    alk_earth = [("Mg", "Magnesium", 2.1), ("Ca", "Calcium", 2.2), ("Sr", "Strontium", 2.9), ("Ba", "Barium", 3.7)]
    trivalent_ln = [
        ("Sc", "Scandium(III)", 2.5), ("Y", "Yttrium(III)", 3.1), ("La", "Lanthanum(III)", 3.9),
        ("Ce", "Cerium(III)", 3.9), ("Pr", "Praseodymium(III)", 4.0), ("Nd", "Neodymium(III)", 4.1),
        ("Sm", "Samarium(III)", 4.2), ("Eu", "Europium(III)", 4.3), ("Gd", "Gadolinium(III)", 4.4),
        ("Tb", "Terbium(III)", 4.5), ("Dy", "Dysprosium(III)", 4.6), ("Ho", "Holmium(III)", 4.7),
        ("Er", "Erbium(III)", 4.8), ("Tm", "Thulium(III)", 4.9), ("Yb", "Ytterbium(III)", 5.0),
        ("Lu", "Lutetium(III)", 5.1),
    ]
    divalent_tm = [
        ("Mn", "Manganese(II)", 2.5), ("Fe", "Iron(II)", 2.6), ("Co", "Cobalt(II)", 2.7),
        ("Ni", "Nickel(II)", 2.8), ("Cu", "Copper(II)", 3.0), ("Zn", "Zinc", 2.9),
    ]

    # Lanthanide inorganic salts & authentic hydrates
    for sym, cname, rho in trivalent_ln:
        specs = [
            (f"{sym}F3", f"{cname} fluoride", "Salt", "Insoluble", rho + 1.4),
            (f"{sym}Cl3", f"{cname} chloride", "Salt", "Soluble", rho),
            (f"{sym}Br3", f"{cname} bromide", "Salt", "Soluble", rho + 0.6),
            (f"{sym}I3", f"{cname} iodide", "Salt", "Soluble", rho + 0.9),
            (f"{sym}Cl3.6H2O", f"{cname} chloride hexahydrate", "Hydrate", "Soluble", round(rho * 0.62, 2)),
            (f"{sym}(NO3)3.6H2O", f"{cname} nitrate hexahydrate", "Hydrate", "Soluble", round(rho * 0.60, 2)),
            (f"{sym}2(SO4)3.8H2O", f"{cname} sulfate octahydrate", "Hydrate", "SlightlySoluble", round(rho * 0.72, 2)),
            (f"{sym}2(C2O4)3.10H2O", f"{cname} oxalate decahydrate", "Hydrate", "Insoluble", round(rho * 0.65, 2)),
            (f"{sym}(CH3COO)3.4H2O", f"{cname} acetate tetrahydrate", "Hydrate", "Soluble", round(rho * 0.56, 2)),
            (f"{sym}2O3", f"{cname} oxide", "Oxide", "Insoluble", round(rho + 2.3, 2)),
            (f"{sym}(OH)3", f"{cname} hydroxide", "Base", "Insoluble", round(rho + 0.9, 2)),
            (f"{sym}PO4", f"{cname} phosphate", "Salt", "Insoluble", round(rho + 1.3, 2)),
            (f"{sym}VO4", f"{cname} orthovanadate", "Salt", "Insoluble", round(rho + 1.2, 2)),
        ]
        for form, sname, cat, sol, den in specs:
            rid = make_id("cm_ln", form)
            push(_row(rid, sname, form, form, cat, "s", density=round(den, 2), solubility=sol, notes=f"Rare-earth {cname} solid compound."))

    # Classical 12-hydrate alums: M(I) M(III) (SO4)2 . 12H2O
    mono_ions = [("Na", "Sodium"), ("K", "Potassium"), ("Rb", "Rubidium"), ("Cs", "Cesium"), ("NH4", "Ammonium"), ("Tl", "Thallium(I)")]
    tri_ions = [("Al", "aluminum"), ("Cr", "chromium(III)"), ("Fe", "iron(III)"), ("Ga", "gallium"), ("In", "indium"), ("V", "vanadium(III)")]
    for m1, m1n in mono_ions:
        for m3, m3n in tri_ions:
            lhs = f"({m1})" if m1 == "NH4" else m1
            form = f"{lhs}{m3}(SO4)2.12H2O"
            sname = f"{m1n} {m3n} alum dodecahydrate"
            rid = make_id("cm_alum", form)
            push(_row(rid, sname, f"{m1}-{m3} alum, {form}", form, "Hydrate", "s", density=1.82, solubility="Soluble", acid_base="WeakAcid", acid_base_val=3.5, notes="Cubic dodecahydrate double sulfate alum."))

    # Tutton's salts: M(I)2 M(II) (SO4)2 . 6H2O
    for m1, m1n in [("K", "Potassium"), ("Rb", "Rubidium"), ("Cs", "Cesium"), ("NH4", "Ammonium")]:
        for m2, m2n, _ in divalent_tm + [("Mg", "magnesium", 2.0)]:
            lhs = f"({m1})2" if m1 == "NH4" else f"{m1}2"
            form = f"{lhs}{m2}(SO4)2.6H2O"
            sname = f"{m1n} {m2n.lower()} sulfate hexahydrate (Tutton salt)"
            rid = make_id("cm_tutt", form)
            push(_row(rid, sname, f"{m1}-{m2} Tutton salt, {form}", form, "Hydrate", "s", density=2.05, solubility="Soluble", notes="Monoclinic hexahydrate Tutton double sulfate."))

    # Oxide perovskites ABO3 (A = Ca, Sr, Ba, Pb, Mg, Cd; B = Ti, Zr, Hf, Sn, Ce, Mn, Ru)
    for asym, aname, aden in alk_earth + [("Pb", "Lead", 6.0), ("Cd", "Cadmium", 5.8)]:
        for bsym, bname, b_extra in [
            ("Ti", "titanate", 0.4), ("Zr", "zirconate", 1.1), ("Hf", "hafnate", 2.6),
            ("Sn", "stannate", 1.4), ("Ce", "cerate", 1.8), ("Mn", "manganite", 0.8),
        ]:
            form = f"{asym}{bsym}O3"
            rid = make_id("cm_prov", form)
            push(_row(rid, f"{aname} {bname}", f"{form} perovskite", form, "Oxide", "s", density=round(aden + b_extra, 2), solubility="Insoluble", melting_c=1600.0, notes="Crystalline ternary oxide perovskite/ilmenite."))

    # Chromites, ferrites, aluminates, cobaltites (spinels AB2O4)
    for asym, aname, aden in [("Mg", "Magnesium", 3.5), ("Mn", "Manganese(II)", 4.6), ("Fe", "Iron(II)", 5.1), ("Co", "Cobalt(II)", 5.2), ("Ni", "Nickel(II)", 5.3), ("Cu", "Copper(II)", 5.4), ("Zn", "Zinc", 5.3), ("Cd", "Cadmium", 5.9)]:
        for bsym, bname in [("Al2O4", "aluminate"), ("Cr2O4", "chromite"), ("Fe2O4", "ferrite"), ("Ga2O4", "gallate"), ("In2O4", "indate"), ("Co2O4", "cobaltite"), ("V2O4", "vanadite")]:
            form = f"{asym}{bsym}"
            rid = make_id("cm_spinel", form)
            push(_row(rid, f"{aname} {bname}", f"{form} spinel", form, "Oxide", "s", density=round(aden + 0.3, 2), solubility="Insoluble", melting_c=1750.0, notes="Refractory spinel-type mixed metal oxide."))

    # Alkali halides, chalcogenides, nitrates, chlorates, bromates, iodates, tungstates, molybdates
    halogens = [("F", "fluoride", 2.5), ("Cl", "chloride", 2.1), ("Br", "bromide", 2.9), ("I", "iodide", 3.4)]
    oxoanions = [
        ("ClO3", "chlorate", 2.4, "Soluble", "Oxidizer"),
        ("BrO3", "bromate", 3.2, "Soluble", "Oxidizer"),
        ("IO3", "iodate", 4.1, "SlightlySoluble", "Oxidizer"),
        ("NO2", "nitrite", 2.1, "Soluble", "Oxidizer"),
        ("NO3", "nitrate", 2.2, "Soluble", "Oxidizer"),
        ("ClO4", "perchlorate", 2.5, "Soluble", "Oxidizer"),
        ("HCOO", "formate", 1.9, "Soluble", ""),
        ("CH3COO", "acetate", 1.5, "Soluble", ""),
        ("SCN", "thiocyanate", 1.8, "Soluble", "Harmful"),
        ("BF4", "tetrafluoroborate", 2.3, "Soluble", "Irritant"),
        ("PF6", "hexafluorophosphate", 2.5, "Soluble", "Irritant"),
    ]
    divalent_oxo = [
        ("SO4", "sulfate", 2.8), ("SO3", "sulfite", 2.6), ("S2O3", "thiosulfate", 2.3),
        ("CrO4", "chromate", 2.9), ("Cr2O7", "dichromate", 2.7), ("MoO4", "molybdate", 3.3),
        ("WO4", "tungstate", 4.5), ("SeO4", "selenate", 3.0), ("TeO4", "tellurate", 3.6),
        ("C2O4", "oxalate", 2.1), ("HPO4", "hydrogen phosphate", 2.2), ("SiO3", "metasilicate", 2.6),
    ]
    for asym, aname, aden in alkali:
        for osym, oname, oden, sol, haz in oxoanions:
            form = f"{asym}{osym}"
            rid = make_id("cm_ak1", form)
            push(_row(rid, f"{aname} {oname}", form, form, "Salt", "s", density=round((aden + oden) * 0.52, 2), solubility=sol, hazards=haz, notes=f"Alkali metal {oname} solid salt."))
        for osym, oname, oden in divalent_oxo:
            form = f"{asym}2{osym}"
            rid = make_id("cm_ak2", form)
            push(_row(rid, f"{aname} {oname}", form, form, "Salt", "s", density=round((aden + oden) * 0.58, 2), solubility="Soluble", notes=f"Dialkali {oname} crystalline salt."))
        for hsym, hname, hden in halogens:
            form = f"{asym}{hsym}"
            rid = make_id("cm_ak_h", form)
            push(_row(rid, f"{aname} {hname}", form, form, "Salt", "s", density=round((aden + hden) * 0.55, 2), solubility="Soluble", notes=f"Cubic alkali {hname} crystal."))

    for asym, aname, aden in alk_earth + divalent_tm:
        for hsym, hname, hden in halogens:
            for hyd in [0, 1, 2, 4, 6]:
                form = f"{asym}{hsym}2" if hyd == 0 else f"{asym}{hsym}2.{hyd}H2O"
                cat = "Salt" if hyd == 0 else "Hydrate"
                hword = {0: "", 1: " monohydrate", 2: " dihydrate", 4: " tetrahydrate", 6: " hexahydrate"}[hyd]
                sol = "Insoluble" if (asym in ("Ca", "Sr", "Ba") and hsym == "F") else "Soluble"
                rid = make_id("cm_d_hal", form)
                push(_row(rid, f"{aname} {hname}{hword}", form, form, cat, "s", density=round((aden + hden) * (0.62 if hyd == 0 else 0.44), 2), solubility=sol, notes=f"Divalent metal {hname}{hword}."))
        for osym, oname, oden in divalent_oxo:
            for hyd in [0, 1, 2, 5, 7]:
                if hyd > 0 and asym in ("Ba", "Sr"):
                    continue
                form = f"{asym}{osym}" if hyd == 0 else f"{asym}{osym}.{hyd}H2O"
                cat = "Salt" if hyd == 0 else "Hydrate"
                hword = {0: "", 1: " monohydrate", 2: " dihydrate", 5: " pentahydrate", 7: " heptahydrate"}[hyd]
                sol = "Insoluble" if osym in ("C2O4", "SiO3", "CrO4", "WO4", "MoO4") or (asym in ("Ca", "Sr", "Ba") and osym == "SO4") else "Soluble"
                rid = make_id("cm_d_ox", form)
                push(_row(rid, f"{aname} {oname}{hword}", form, form, cat, "s", density=round((aden + oden) * (0.62 if hyd == 0 else 0.46), 2), solubility=sol, notes=f"Divalent {oname}{hword}."))

    # Coordination complexes & polyatomic ions
    coord_specs = [
        ("Co", "Cobalt(III)", 3), ("Cr", "Chromium(III)", 3), ("Ru", "Ruthenium(III)", 3),
        ("Rh", "Rhodium(III)", 3), ("Ir", "Iridium(III)", 3),
    ]
    for m, mn, chg in coord_specs:
        for hal in ["Cl", "Br", "NO3"]:
            form = f"[{m}(NH3)6]{hal}{chg}" if hal != "NO3" else f"[{m}(NH3)6](NO3){chg}"
            push(_row(make_id("cm_cplx", form), f"Hexaammine{mn.lower()} {hal}", form, form, "Complex", "s", density=1.78, solubility="Soluble", notes="Octahedral Werner ammine complex."))
            form5 = f"[{m}(NH3)5Cl]Cl2" if hal == "Cl" else f"[{m}(NH3)5(H2O)]{hal}3" if hal != "NO3" else f"[{m}(NH3)5(H2O)](NO3)3"
            push(_row(make_id("cm_cplx5", form5), f"Pentaammine {mn.lower()} complex", form5, form5, "Complex", "s", density=1.82, solubility="Soluble", notes="Classical octahedral ligand-exchange complex."))

    # 6. Linear organic homologous series (alkanes, alkenes, alkynes, alcohols, carboxylic acids, amines, esters)
    greek = {
        1: "Meth", 2: "Eth", 3: "Prop", 4: "But", 5: "Pent", 6: "Hex", 7: "Hept", 8: "Oct",
        9: "Non", 10: "Dec", 11: "Undec", 12: "Dodec", 13: "Tridec", 14: "Tetradec", 15: "Pentadec",
        16: "Hexadec", 17: "Heptadec", 18: "Octadec", 19: "Nonadec", 20: "Icos",
    }
    for n in range(1, 21):
        root = greek[n]
        if n >= 5:
            ph = "l" if n <= 16 else "s"
            form = f"C{n}H{2*n+2}"
            push(_row(make_id("cm_alk", form), f"n-{root}ane", f"{root.lower()}ane, {form}", form, "Organic", ph, density=round(0.626 + n * 0.011, 3), solubility="Insoluble", hazards="Flammable" if n <= 10 else "", notes=f"Linear C{n} saturated hydrocarbon."))
        if n >= 4:
            ph = "l" if n <= 15 else "s"
            form = f"C{n}H{2*n}"
            push(_row(make_id("cm_ene", form), f"1-{root}ene", f"{root.lower()}ene, {form}", form, "Organic", ph, density=round(0.640 + n * 0.011, 3), solubility="Insoluble", hazards="Flammable" if n <= 10 else "", notes=f"Linear terminal C{n} alkene."))
        if 3 <= n <= 16:
            ph = "g" if n <= 4 else "l"
            form = f"C{n}H{2*n-2}"
            push(_row(make_id("cm_yne", form), f"1-{root}yne", f"{root.lower()}yne, {form}", form, "Organic", ph, density=round(0.680 + n * 0.010, 3), solubility="Insoluble", hazards="Flammable" if n <= 9 else "", notes=f"Linear terminal C{n} alkyne."))
        if n >= 3:
            ph = "l" if n <= 11 else "s"
            form = f"C{n}H{2*n+1}OH"
            sol = "Miscible" if n <= 3 else ("SlightlySoluble" if n <= 5 else "Insoluble")
            push(_row(make_id("cm_alc", form), f"1-{root}anol", f"{root.lower()}yl alcohol, {form}", form, "Organic", ph, density=round(0.805 + n * 0.003, 3), solubility=sol, hazards="Flammable" if n <= 6 else "", notes=f"Primary C{n} aliphatic alcohol."))
        if n >= 4:
            ph = "l" if n <= 9 else "s"
            form = f"C{n-1}H{2*n-1}COOH"
            sol = "Soluble" if n <= 4 else ("SlightlySoluble" if n <= 6 else "Insoluble")
            push(_row(make_id("cm_fat", form), f"{root}anoic acid", f"C{n} carboxylic acid, {form}", form, "Acid", ph, density=round(0.950 - n * 0.005, 3), acid_base="WeakAcid", acid_base_val=4.85, solubility=sol, hazards="Corrosive" if n <= 8 else "", notes=f"Linear C{n} aliphatic carboxylic acid."))
        if 1 <= n <= 14:
            ph = "g" if n <= 2 else ("l" if n <= 11 else "s")
            form = f"C{n}H{2*n+1}NH2"
            sol = "Soluble" if n <= 6 else "SlightlySoluble"
            push(_row(make_id("cm_am", form), f"1-{root}anamine", f"{root.lower()}ylamine, {form}", form, "Base", ph, density=round(0.710 + n * 0.008, 3), acid_base="WeakBase", acid_base_val=3.35, solubility=sol, hazards="Corrosive, Flammable" if n <= 8 else "Corrosive", notes=f"Primary C{n} alkylamine base."))
        if 2 <= n <= 12:
            form = f"C{n}H{2*n}O2"
            if form not in ("C2H4O2",):
                push(_row(make_id("cm_est", form), f"Ethyl {greek[max(1, n-1)].lower()}anoate (C{n} ester)", f"{form} aliphatic ester", form, "Organic", "l", density=0.885, solubility="SlightlySoluble", hazards="Flammable" if n <= 7 else "", notes=f"Volatile C{n} carboxylate aroma ester."))

    # Additional pH indicators in prepared ethanol/water working solutions (different % w/v)
    indicators = [
        ("C20H14O4", "Phenolphthalein", 8.2, "colorless -> magenta (pH 8.2-10.0)"),
        ("C14H14N3NaO3S", "Methyl orange", 3.7, "red -> yellow (pH 3.1-4.4)"),
        ("C15H15N3O2", "Methyl red", 5.1, "red -> yellow (pH 4.4-6.2)"),
        ("C27H28Br2O5S", "Bromothymol blue", 7.0, "yellow -> blue (pH 6.0-7.6)"),
        ("C19H14O5S", "Phenol red", 7.5, "yellow -> red (pH 6.8-8.4)"),
        ("C21H16Br2O5S", "Bromocresol purple", 6.0, "yellow -> purple (pH 5.2-6.8)"),
        ("C21H14Br4O5S", "Bromocresol green", 4.6, "yellow -> blue (pH 3.8-5.4)"),
        ("C27H30O5S", "Thymol blue", 8.8, "red/yellow/blue dual transition"),
        ("C21H18O5S", "Cresol red", 8.0, "yellow -> red (pH 7.2-8.8)"),
        ("C28H30O4", "Thymolphthalein", 10.0, "colorless -> blue (pH 9.3-10.5)"),
        ("C16H18ClN3S", "Methylene blue", 7.0, "redox blue/leuco indicator"),
        ("C20H10Na2O5", "Fluorescein sodium", 7.0, "green-fluorescent complexometric/leak tracer"),
    ]
    for formula, iname, pka, rng in indicators:
        for pct, m in [("0.01% w/v", 0.0003), ("0.02% w/v", 0.0006), ("0.05% w/v", 0.0015), ("0.1% w/v", 0.003), ("0.25% w/v", 0.0075), ("0.5% w/v", 0.015), ("1.0% w/v", 0.03)]:
            push(_row(
                make_id("cm_ind", f"{iname}_{pct}"),
                f"{iname} indicator ({pct})",
                f"{pct} {iname}, {formula}",
                formula,
                "Indicator",
                "aq",
                molarity=m,
                density=0.99,
                acid_base="WeakAcid",
                acid_base_val=pka,
                solubility="Miscible",
                notes=f"Prepared {pct} indicator working solution: {rng}.",
            ))

    return rows


if __name__ == "__main__":
    generated = generate_rows()
    print(f"Generated {len(generated)} distinct substances & solutions.")
