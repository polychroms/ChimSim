//! Pure-Rust print-ready A4 PDF 1.4 chemistry experiment report generator.
//!
//! Works identically across native Desktop (Linux, Windows, macOS, both `-ai` and `-no-ai`)
//! and WebAssembly (`wasm32`) with zero extra external PDF dependencies:
//! - Crisp high-contrast print palette (#000000 primary ink, strong strokes) + optional B&W Laser & Ink-Saving modes
//! - Lowered chemical subscripts, raised ionic charges, and vector reaction arrows (`→` / `⇌`)
//! - Standard concise mode (1–2 pp) and searchable Advanced Mode with granular analytical controls
//!   (stoichiometry columns, atom/charge audits, ideal gas breakdowns, parametric sensitivity sweeps,
//!   4 vector charts, elemental compositions, full IUPAC element & substance dossiers, related reactions,
//!   individual SDS safety cards, AI summary, and Lab Widgets) up to `MAX_REPORT_PAGES` (100 pp).

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

use crate::elements;
use crate::engine::{
    self, BalancedEquation, BalancedTerm, ExperimentRequest, ExperimentResult, ReactantInput,
    SpeciesStatus,
};
use crate::i18n::Lang;
use crate::reactions;
use crate::substances;
use crate::types::{Phase, ReactionCategory};
use crate::ui_widgets::{CustomWidget, WidgetKind};

pub const MAX_REPORT_PAGES: usize = 100;

const PAGE_W: f64 = 595.28; // A4 width in pt (210 mm)
const PAGE_H: f64 = 841.89; // A4 height in pt (297 mm)
const FLOOR_Y: f64 = 56.0;
const R_ATM: f64 = 0.082_057_366;
const R_J_MOL_K: f64 = 8.314_462_618;

type Rgb = (f64, f64, f64);

#[derive(Debug, Clone, Copy)]
struct PdfPalette {
    ink: Rgb,
    muted: Rgb,
    light_txt: Rgb,
    border: Rgb,
    rule: Rgb,
    panel: Rgb,
    eq_bg: Rgb,
    thead: Rgb,
    thead_fg: Rgb,
    white: Rgb,
    blue: Rgb,
    teal: Rgb,
    green: Rgb,
    green_bg: Rgb,
    amber: Rgb,
    amber_bg: Rgb,
    exo: Rgb,
    endo: Rgb,
    bar_init: Rgb,
    bar_fin_r: Rgb,
    bar_fin_p: Rgb,
    stroke_scale: f64,
    monochrome_bw: bool,
    ink_saving: bool,
}

impl PdfPalette {
    /// Crisp high-contrast scientific color palette designed for paper and screen legibility.
    fn high_contrast() -> Self {
        Self {
            ink: (0.0, 0.0, 0.0),                // #000000 pure black ink
            muted: (0.125, 0.155, 0.205),        // #202734 dark charcoal
            light_txt: (0.215, 0.255, 0.315),    // #374151 crisp slate
            border: (0.345, 0.400, 0.475),       // #586679 visible rules
            rule: (0.580, 0.625, 0.685),         // #949FAF table gridlines
            panel: (0.955, 0.965, 0.980),        // #F4F6FA subtle tint
            eq_bg: (0.925, 0.949, 0.992),        // #ECF2FE
            thead: (0.065, 0.100, 0.165),        // #101A2A deep header bar
            thead_fg: (1.0, 1.0, 1.0),
            white: (1.0, 1.0, 1.0),
            blue: (0.000, 0.220, 0.630),         // #0038A1 deep cobalt
            teal: (0.025, 0.365, 0.335),         // #065D55 deep teal
            green: (0.035, 0.375, 0.155),        // #096028 forest green
            green_bg: (0.910, 0.978, 0.932),     // #E8F9EE
            amber: (0.540, 0.220, 0.000),        // #8A3800 deep ochre
            amber_bg: (0.995, 0.965, 0.875),     // #FEF6DF
            exo: (0.620, 0.110, 0.050),          // #9E1C0D crimson-rust
            endo: (0.000, 0.305, 0.490),         // #004E7D deep cyan
            bar_init: (0.160, 0.205, 0.275),     // #293446 dark slate bar
            bar_fin_r: (0.690, 0.320, 0.020),    // #B05205 rich amber bar
            bar_fin_p: (0.050, 0.450, 0.200),    // #0D7333 rich green bar
            stroke_scale: 1.25,
            monochrome_bw: false,
            ink_saving: false,
        }
    }

    /// Ultra-high-contrast B&W monochrome laser profile (#000000 ink & thick vector rules).
    fn monochrome_laser() -> Self {
        Self {
            ink: (0.0, 0.0, 0.0),
            muted: (0.06, 0.06, 0.06),
            light_txt: (0.14, 0.14, 0.14),
            border: (0.0, 0.0, 0.0),
            rule: (0.35, 0.35, 0.35),
            panel: (0.945, 0.945, 0.945),
            eq_bg: (0.96, 0.96, 0.96),
            thead: (0.0, 0.0, 0.0),
            thead_fg: (1.0, 1.0, 1.0),
            white: (1.0, 1.0, 1.0),
            blue: (0.0, 0.0, 0.0),
            teal: (0.08, 0.08, 0.08),
            green: (0.0, 0.0, 0.0),
            green_bg: (0.93, 0.93, 0.93),
            amber: (0.10, 0.10, 0.10),
            amber_bg: (0.93, 0.93, 0.93),
            exo: (0.0, 0.0, 0.0),
            endo: (0.15, 0.15, 0.15),
            bar_init: (0.12, 0.12, 0.12),
            bar_fin_r: (0.48, 0.48, 0.48),
            bar_fin_p: (0.74, 0.74, 0.74),
            stroke_scale: 1.55,
            monochrome_bw: true,
            ink_saving: false,
        }
    }

    fn for_options(opts: &ReportOptions) -> Self {
        let mut pal = if opts.monochrome_bw {
            Self::monochrome_laser()
        } else {
            Self::high_contrast()
        };
        if opts.ink_saving {
            // Eco-print: paper-white fills, outlined headers/bars, lighter rules & charcoal draft ink
            pal.ink_saving = true;
            pal.ink = (0.200, 0.200, 0.200);
            pal.muted = (0.340, 0.340, 0.340);
            pal.light_txt = (0.440, 0.440, 0.440);
            pal.border = (0.420, 0.420, 0.420);
            pal.rule = (0.640, 0.640, 0.640);
            pal.panel = (1.0, 1.0, 1.0);
            pal.eq_bg = (1.0, 1.0, 1.0);
            pal.thead = (1.0, 1.0, 1.0);
            pal.thead_fg = pal.ink;
            pal.green_bg = (1.0, 1.0, 1.0);
            pal.amber_bg = (1.0, 1.0, 1.0);
            pal.stroke_scale = 0.78;
        }
        pal
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Font {
    Regular,  // /F1 Helvetica
    Bold,     // /F2 Helvetica-Bold
    Italic,   // /F3 Helvetica-Oblique
    Mono,     // /F4 Courier
    MonoBold, // /F5 Courier-Bold
}

impl Font {
    fn tag(self) -> &'static str {
        match self {
            Self::Regular => "F1",
            Self::Bold => "F2",
            Self::Italic => "F3",
            Self::Mono => "F4",
            Self::MonoBold => "F5",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportOptions {
    // Identity & Custom Notes
    pub title: String,
    pub author: String,
    pub extra_notes: String,

    // Mode, Contrast, Density & Page Cap
    pub advanced_mode: bool,
    pub monochrome_bw: bool,
    pub ink_saving: bool,
    pub table_grid_borders: bool,
    pub compact_margins: bool,
    pub large_print: bool,
    pub repeat_masthead_meta: bool,
    pub show_signature_block: bool,
    pub max_pages: usize,

    // Section 1: Balanced Equation & Reaction Metadata
    pub include_equation_section: bool,
    pub eq_show_conditions: bool,
    pub eq_show_category_obs: bool,
    pub eq_show_dof_note: bool,
    pub eq_show_species_names: bool,
    pub eq_show_ionic_charges: bool,
    pub eq_show_stoich_ratios: bool,

    // Section 2: KPIs & Energetics
    pub include_energetics: bool,
    pub kpi_limiting: bool,
    pub kpi_extent: bool,
    pub kpi_enthalpy: bool,
    pub kpi_heat_q: bool,
    pub kpi_gas_vol: bool,
    pub kpi_aqueous_tp: bool,
    pub kpi_gibbs_entropy: bool,
    pub kpi_warnings: bool,
    pub include_heat_unit_conversions: bool,

    // Section 3: Stoichiometry, Conservation & Phase Audits
    pub include_stoich: bool,
    pub stoich_show_initial: bool,
    pub stoich_show_delta: bool,
    pub stoich_show_final: bool,
    pub stoich_show_mass_footer: bool,
    pub include_stoich_theoretical_diff: bool,
    pub include_atom_balance_audit: bool,
    pub include_gas_analysis: bool,
    pub include_solution_prep_notes: bool,

    // Section 4: Vector Diagrams
    pub include_diagrams: bool,
    pub chart_in_grams: bool,
    pub diag_include_both_mol_and_g: bool,
    pub diag_energy_profile: bool,
    pub diag_element_composition_bars: bool,
    pub diag_equivalence_curve: bool,

    // Section 5: Parametric Analytical Sweeps (0 = disabled, or step count)
    pub sweep_yield_steps: usize,
    pub sweep_temp_steps: usize,
    pub sweep_pressure_steps: usize,
    pub sweep_equiv_steps: usize,
    pub sweep_scale_steps: usize,

    // Section 6: Participant Elemental & IUPAC Dossiers
    pub include_formula_element_breakdown: bool,
    pub include_element_dossiers: bool,

    // Section 7: Substance Reference & Safety Sheets
    pub include_hazards: bool,
    pub include_substance_dossiers: bool,
    pub include_sds_safety_cards: bool,

    // Section 8: Related Reactions Network
    pub related_reactions_limit: usize,

    // Section 9: AI & Lab Widgets
    pub include_ai: bool,
    pub include_widgets: bool,
    pub widget_include_tables: bool,
    pub widget_include_notes: bool,
    pub widget_include_checklists: bool,
    pub widget_include_reagents: bool,
    pub widget_include_pinned: bool,
}

impl Default for ReportOptions {
    fn default() -> Self {
        Self::preset_standard()
    }
}

impl ReportOptions {
    pub fn preset_standard() -> Self {
        Self {
            title: String::new(),
            author: String::new(),
            extra_notes: String::new(),

            advanced_mode: false,
            monochrome_bw: false,
            ink_saving: false,
            table_grid_borders: false,
            compact_margins: false,
            large_print: false,
            repeat_masthead_meta: false,
            show_signature_block: false,
            max_pages: MAX_REPORT_PAGES,

            include_equation_section: true,
            eq_show_conditions: true,
            eq_show_category_obs: true,
            eq_show_dof_note: true,
            eq_show_species_names: false,
            eq_show_ionic_charges: false,
            eq_show_stoich_ratios: false,

            include_energetics: true,
            kpi_limiting: true,
            kpi_extent: true,
            kpi_enthalpy: true,
            kpi_heat_q: true,
            kpi_gas_vol: true,
            kpi_aqueous_tp: true,
            kpi_gibbs_entropy: true,
            kpi_warnings: true,
            include_heat_unit_conversions: false,

            include_stoich: true,
            stoich_show_initial: true,
            stoich_show_delta: true,
            stoich_show_final: true,
            stoich_show_mass_footer: true,
            include_stoich_theoretical_diff: false,
            include_atom_balance_audit: false,
            include_gas_analysis: false,
            include_solution_prep_notes: false,

            include_diagrams: true,
            chart_in_grams: false,
            diag_include_both_mol_and_g: false,
            diag_energy_profile: true,
            diag_element_composition_bars: false,
            diag_equivalence_curve: false,

            sweep_yield_steps: 0,
            sweep_temp_steps: 0,
            sweep_pressure_steps: 0,
            sweep_equiv_steps: 0,
            sweep_scale_steps: 0,

            include_formula_element_breakdown: false,
            include_element_dossiers: false,

            include_hazards: true,
            include_substance_dossiers: false,
            include_sds_safety_cards: false,

            related_reactions_limit: 0,

            include_ai: true,
            include_widgets: true,
            widget_include_tables: true,
            widget_include_notes: true,
            widget_include_checklists: true,
            widget_include_reagents: false,
            widget_include_pinned: true,
        }
    }

    pub fn preset_minimal(title: String, author: String, extra_notes: String) -> Self {
        Self {
            title,
            author,
            extra_notes,
            advanced_mode: true,
            max_pages: 1,
            include_energetics: false,
            include_diagrams: false,
            include_hazards: false,
            include_widgets: false,
            include_ai: false,
            ..Self::preset_standard()
        }
    }

    pub fn preset_bw_print(title: String, author: String, extra_notes: String) -> Self {
        Self {
            title,
            author,
            extra_notes,
            advanced_mode: true,
            monochrome_bw: true,
            table_grid_borders: true,
            eq_show_species_names: true,
            show_signature_block: true,
            ..Self::preset_standard()
        }
    }

    pub fn preset_ink_saver(title: String, author: String, extra_notes: String) -> Self {
        Self {
            title,
            author,
            extra_notes,
            advanced_mode: true,
            ink_saving: true,
            compact_margins: true,
            ..Self::preset_standard()
        }
    }

    pub fn preset_exhaustive(title: String, author: String, extra_notes: String) -> Self {
        Self {
            title,
            author,
            extra_notes,
            advanced_mode: true,
            monochrome_bw: false,
            ink_saving: false,
            table_grid_borders: true,
            compact_margins: true,
            large_print: false,
            repeat_masthead_meta: true,
            show_signature_block: true,
            max_pages: MAX_REPORT_PAGES,

            include_equation_section: true,
            eq_show_conditions: true,
            eq_show_category_obs: true,
            eq_show_dof_note: true,
            eq_show_species_names: true,
            eq_show_ionic_charges: true,
            eq_show_stoich_ratios: true,

            include_energetics: true,
            kpi_limiting: true,
            kpi_extent: true,
            kpi_enthalpy: true,
            kpi_heat_q: true,
            kpi_gas_vol: true,
            kpi_aqueous_tp: true,
            kpi_gibbs_entropy: true,
            kpi_warnings: true,
            include_heat_unit_conversions: true,

            include_stoich: true,
            stoich_show_initial: true,
            stoich_show_delta: true,
            stoich_show_final: true,
            stoich_show_mass_footer: true,
            include_stoich_theoretical_diff: true,
            include_atom_balance_audit: true,
            include_gas_analysis: true,
            include_solution_prep_notes: true,

            include_diagrams: true,
            chart_in_grams: false,
            diag_include_both_mol_and_g: true,
            diag_energy_profile: true,
            diag_element_composition_bars: true,
            diag_equivalence_curve: true,

            sweep_yield_steps: 250,
            sweep_temp_steps: 250,
            sweep_pressure_steps: 250,
            sweep_equiv_steps: 250,
            sweep_scale_steps: 100,

            include_formula_element_breakdown: true,
            include_element_dossiers: true,

            include_hazards: true,
            include_substance_dossiers: true,
            include_sds_safety_cards: true,

            related_reactions_limit: 1500,

            include_ai: true,
            include_widgets: true,
            widget_include_tables: true,
            widget_include_notes: true,
            widget_include_checklists: true,
            widget_include_reagents: true,
            widget_include_pinned: true,
        }
    }

    /// Compare two option sets ignoring document metadata (`title`/`author`/`extra_notes`)
    /// and UI mode flag so Advanced preset buttons accurately reflect active selection.
    pub fn same_profile(&self, preset: &Self) -> bool {
        let norm = |o: &Self| Self {
            title: String::new(),
            author: String::new(),
            extra_notes: String::new(),
            advanced_mode: false,
            ..o.clone()
        };
        norm(self) == norm(preset)
    }
}

pub struct ReportInput<'a> {
    pub balanced: &'a BalancedEquation,
    pub inputs: &'a [ReactantInput],
    pub experiment: Option<&'a ExperimentResult>,
    pub reaction_name: Option<&'a str>,
    pub reaction_category: Option<ReactionCategory>,
    pub reaction_conditions: Option<&'a str>,
    pub reaction_observations: Option<&'a str>,
    pub temp_c: f64,
    pub pressure_atm: f64,
    pub yield_pct: f64,
    pub ai_explanation: Option<&'a str>,
    pub widgets: &'a [CustomWidget],
    pub lang: Lang,
    pub opts: &'a ReportOptions,
}

/// Fast approximate page estimate for live UI preview (`1..=max_pages`).
pub fn estimate_pages(opts: &ReportOptions, n_species: usize, has_exp: bool) -> usize {
    let cap = opts.max_pages.clamp(1, MAX_REPORT_PAGES);
    let mut rows = 14.0_f64; // masthead + equation
    if opts.eq_show_species_names {
        rows += n_species as f64 + 1.0;
    }
    if opts.eq_show_ionic_charges {
        rows += 4.0;
    }
    if opts.eq_show_stoich_ratios {
        rows += (n_species as f64) * 1.5;
    }
    if has_exp && opts.include_energetics {
        rows += 10.0;
    }
    if has_exp && opts.include_heat_unit_conversions {
        rows += 8.0;
    }
    if has_exp && opts.include_stoich {
        rows += n_species as f64 + 4.0;
    }
    if has_exp && opts.include_stoich_theoretical_diff {
        rows += n_species as f64 + 4.0;
    }
    if opts.include_atom_balance_audit {
        rows += 8.0;
    }
    if has_exp && opts.include_gas_analysis {
        rows += 9.0;
    }
    if has_exp && opts.include_solution_prep_notes {
        rows += 8.0;
    }
    if has_exp && opts.include_diagrams {
        rows += if opts.diag_include_both_mol_and_g { 20.0 } else { 11.0 };
        if opts.diag_element_composition_bars {
            rows += 11.0;
        }
        if opts.diag_equivalence_curve {
            rows += 12.0;
        }
    }
    let sweep_rows = opts.sweep_yield_steps
        + opts.sweep_temp_steps
        + opts.sweep_pressure_steps
        + opts.sweep_equiv_steps
        + opts.sweep_scale_steps;
    rows += sweep_rows as f64 * 1.05;
    if opts.include_formula_element_breakdown {
        rows += n_species as f64 * 4.0;
    }
    if opts.include_element_dossiers {
        rows += n_species as f64 * 10.0;
    }
    if opts.include_hazards {
        rows += n_species as f64 * 2.0 + 3.0;
    }
    if opts.include_substance_dossiers {
        rows += n_species as f64 * 8.0;
    }
    if opts.include_sds_safety_cards {
        rows += n_species as f64 * 7.0;
    }
    rows += opts.related_reactions_limit as f64 * 2.3;
    if opts.include_ai {
        rows += 8.0;
    }
    if opts.include_widgets {
        rows += 10.0;
    }
    if opts.show_signature_block {
        rows += 6.0;
    }

    let density = if opts.compact_margins { 43.0 } else { 36.0 };
    let font_factor = if opts.large_print { 1.22 } else { 1.0 };
    let est = ((rows * font_factor) / density).ceil() as usize;
    est.clamp(1, cap)
}

// ---------------------------------------------------------------------------
// Timestamps & safe filenames (zero external date crates)
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
fn now_ymdhms() -> (i32, u32, u32, u32, u32, u32, &'static str) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400) as u32;
    let (y, m, d) = civil_from_days(days);
    (y, m, d, rem / 3600, (rem % 3600) / 60, rem % 60, "UTC")
}

#[cfg(target_arch = "wasm32")]
fn now_ymdhms() -> (i32, u32, u32, u32, u32, u32, &'static str) {
    let dt = js_sys::Date::new_0();
    (
        dt.get_full_year() as i32,
        dt.get_month() + 1,
        dt.get_date(),
        dt.get_hours(),
        dt.get_minutes(),
        dt.get_seconds(),
        "",
    )
}

#[cfg(any(not(target_arch = "wasm32"), test))]
fn civil_from_days(days_since_epoch: i64) -> (i32, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year as i32, m as u32, d as u32)
}

fn timestamp_display() -> String {
    let (y, mo, d, h, mi, _, tz) = now_ymdhms();
    if tz.is_empty() {
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}")
    } else {
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02} {tz}")
    }
}

fn timestamp_slug() -> String {
    let (y, mo, d, h, mi, s, _) = now_ymdhms();
    format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}")
}

/// Sanitize a user-editable filename so it cannot escape directories or break OS rules.
pub fn sanitize_filename(raw: &str) -> String {
    let trimmed = raw.trim();
    let stem = trimmed
        .strip_suffix(".pdf")
        .or_else(|| trimmed.strip_suffix(".PDF"))
        .unwrap_or(trimmed);
    let mut out = String::with_capacity(stem.len().min(72) + 4);
    let mut last_dash = false;
    for ch in stem.chars() {
        if out.len() >= 64 {
            break;
        }
        let mapped = match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '_' => Some(ch),
            'ă' | 'â' => Some('a'),
            'Ă' | 'Â' => Some('A'),
            'î' => Some('i'),
            'Î' => Some('I'),
            'ș' | 'ş' => Some('s'),
            'Ș' | 'Ş' => Some('S'),
            'ț' | 'ţ' => Some('t'),
            'Ț' | 'Ţ' => Some('T'),
            ' ' | '-' | '+' | '.' | ',' | '(' | ')' | '/' | '\\' | ':' => Some('-'),
            _ => None,
        };
        if let Some(c) = mapped {
            if c == '-' {
                if !out.is_empty() && !last_dash {
                    out.push('-');
                    last_dash = true;
                }
            } else {
                out.push(c);
                last_dash = false;
            }
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        out.push_str("ChimSim-Report");
    }
    out.push_str(".pdf");
    out
}

pub fn default_filename(eq: &BalancedEquation) -> String {
    let reactants: Vec<&str> = eq.reactants.iter().take(3).map(|t| t.formula.as_str()).collect();
    let base = if reactants.is_empty() {
        format!("ChimSim-Report-{}", timestamp_slug())
    } else {
        format!("ChimSim-{}-{}", reactants.join("-"), timestamp_slug())
    };
    sanitize_filename(&base)
}

// ---------------------------------------------------------------------------
// Text encoding (WinAnsi) & Helvetica/Courier glyph metrics
// ---------------------------------------------------------------------------

fn normalize_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\r' => {}
            '\t' => out.push_str("  "),
            'ă' => out.push('a'),
            'Ă' => out.push('A'),
            'ș' | 'ş' => out.push('s'),
            'Ș' | 'Ş' => out.push('S'),
            'ț' | 'ţ' => out.push('t'),
            'Ț' | 'Ţ' => out.push('T'),
            '→' | '⟶' => out.push_str("->"),
            '⇌' | '⇄' => out.push_str("<=>"),
            'Δ' => out.push_str("Delta "),
            'ξ' => out.push_str("xi"),
            '−' => out.push('-'),
            '≤' => out.push_str("<="),
            '≥' => out.push_str(">="),
            '≈' => out.push('~'),
            '≠' => out.push_str("!="),
            '∞' => out.push_str("inf"),
            '“' | '”' | '„' => out.push('"'),
            '‘' | '’' => out.push('\''),
            '₀'..='₉' => out.push((b'0' + (ch as u32 - '₀' as u32) as u8) as char),
            '⁰' => out.push('0'),
            '¹' => out.push('1'),
            '²' => out.push('2'),
            '³' => out.push('3'),
            '⁴'..='⁹' => out.push((b'4' + (ch as u32 - '⁴' as u32) as u8) as char),
            '⁺' => out.push('+'),
            '⁻' => out.push('-'),
            '…' => out.push_str("..."),
            '\u{00A0}' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn char_to_winansi(ch: char) -> u8 {
    match ch {
        '\x20'..='\x7E' => ch as u8,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '°' => 0xB0,
        '±' => 0xB1,
        '·' => 0xB7,
        '×' => 0xD7,
        'Â' => 0xC2,
        'Î' => 0xCE,
        'â' => 0xE2,
        'î' => 0xEE,
        'é' => 0xE9,
        'è' => 0xE8,
        'á' => 0xE1,
        'í' => 0xED,
        'ó' => 0xF3,
        'ú' => 0xFA,
        'ü' => 0xFC,
        'ö' => 0xF6,
        'ä' => 0xE4,
        'ß' => 0xDF,
        'µ' | 'μ' => 0xB5,
        _ => b'?',
    }
}

fn pdf_literal(s: &str) -> String {
    let norm = normalize_text(s);
    let mut out = String::with_capacity(norm.len() + 4);
    out.push('(');
    for ch in norm.chars() {
        let b = char_to_winansi(ch);
        match b {
            b'(' => out.push_str("\\("),
            b')' => out.push_str("\\)"),
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7E => out.push(b as char),
            _ => {
                let _ = write!(out, "\\{:03o}", b);
            }
        }
    }
    out.push(')');
    out
}

fn glyph_advance_em(ch: char, font: Font) -> f64 {
    if matches!(font, Font::Mono | Font::MonoBold) {
        return 0.60;
    }
    let base = match ch {
        ' ' | '!' | '\'' | ',' | '.' | ':' | ';' | '|' | 'i' | 'l' | 'I' | 'j' | '·' => 0.278,
        '(' | ')' | '[' | ']' | 'f' | 'r' | 't' | '-' | '/' => 0.333,
        '"' | '`' => 0.355,
        '*' | '°' => 0.389,
        's' | 'c' | 'k' | 'v' | 'x' | 'z' | 'J' => 0.500,
        'M' | 'm' | 'w' => 0.833,
        'W' | '%' | '@' | '—' => 0.944,
        'a'..='z' | '0'..='9' | '?' | '_' | 'â' | 'î' => 0.556,
        '+' | '=' | '<' | '>' | '~' | '±' | '×' | '–' => 0.584,
        'F' | 'L' | 'T' | 'Z' => 0.611,
        'A' | 'B' | 'E' | 'K' | 'P' | 'S' | 'V' | 'X' | 'Y' | 'Â' => 0.667,
        'C' | 'D' | 'H' | 'N' | 'R' | 'U' => 0.722,
        'G' | 'O' | 'Q' => 0.778,
        _ => 0.556,
    };
    if font == Font::Bold {
        base * 1.04
    } else {
        base
    }
}

fn measure_text(s: &str, font: Font, size: f64) -> f64 {
    let norm = normalize_text(s);
    norm.chars().map(|c| glyph_advance_em(c, font)).sum::<f64>() * size
}

fn wrap_text(s: &str, font: Font, size: f64, max_w: f64) -> Vec<String> {
    let norm = normalize_text(s);
    let mut lines = Vec::new();
    for para in norm.split('\n') {
        let p = para.trim();
        if p.is_empty() {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            continue;
        }
        let mut cur = String::new();
        for word in p.split_whitespace() {
            let candidate = if cur.is_empty() {
                word.to_owned()
            } else {
                format!("{cur} {word}")
            };
            if !cur.is_empty() && measure_text(&candidate, font, size) > max_w {
                lines.push(cur);
                if measure_text(word, font, size) > max_w {
                    let mut chunk = String::new();
                    for ch in word.chars() {
                        chunk.push(ch);
                        if measure_text(&chunk, font, size) > max_w && chunk.len() > 1 {
                            let last = chunk.pop().unwrap();
                            lines.push(std::mem::take(&mut chunk));
                            chunk.push(last);
                        }
                    }
                    cur = chunk;
                } else {
                    cur = word.to_owned();
                }
            } else {
                cur = candidate;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn truncate_to_width(s: &str, font: Font, size: f64, max_w: f64) -> String {
    let norm = normalize_text(s);
    if measure_text(&norm, font, size) <= max_w {
        return norm;
    }
    let ellipsis = "...";
    let ell_w = measure_text(ellipsis, font, size);
    let mut out = String::new();
    let mut w = 0.0;
    for ch in norm.chars() {
        let cw = glyph_advance_em(ch, font) * size;
        if w + cw + ell_w > max_w {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push_str(ellipsis);
    out
}

// ---------------------------------------------------------------------------
// Chemical formula tokenizer
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    Base,
    Sub,
    Sup,
}

fn tokenize_formula(formula: &str) -> Vec<(Script, String)> {
    let chars: Vec<char> = formula.chars().collect();
    let mut runs: Vec<(Script, String)> = Vec::new();
    let mut cur_kind = Script::Base;
    let mut buf = String::new();
    let mut prev_allows_sub = false;
    let mut i = 0;

    let push_ch = |runs: &mut Vec<(Script, String)>,
                   buf: &mut String,
                   active: &mut Script,
                   kind: Script,
                   ch: char| {
        if *active != kind && !buf.is_empty() {
            runs.push((*active, std::mem::take(buf)));
        }
        *active = kind;
        buf.push(ch);
    };

    while i < chars.len() {
        let ch = chars[i];
        if ch == '^' {
            i += 1;
            if i < chars.len() && chars[i] == '{' {
                i += 1;
                while i < chars.len() && chars[i] != '}' {
                    let c = if chars[i] == '\u{2212}' { '-' } else { chars[i] };
                    push_ch(&mut runs, &mut buf, &mut cur_kind, Script::Sup, c);
                    i += 1;
                }
                if i < chars.len() && chars[i] == '}' {
                    i += 1;
                }
            } else {
                while i < chars.len()
                    && (chars[i].is_ascii_digit() || matches!(chars[i], '+' | '-' | '\u{2212}'))
                {
                    let c = if chars[i] == '\u{2212}' { '-' } else { chars[i] };
                    push_ch(&mut runs, &mut buf, &mut cur_kind, Script::Sup, c);
                    i += 1;
                }
            }
            prev_allows_sub = false;
            continue;
        }
        if matches!(ch, '.' | '\u{00B7}' | '*') {
            push_ch(&mut runs, &mut buf, &mut cur_kind, Script::Base, '·');
            prev_allows_sub = false;
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() {
            let kind = if prev_allows_sub {
                Script::Sub
            } else {
                Script::Base
            };
            push_ch(&mut runs, &mut buf, &mut cur_kind, kind, ch);
            i += 1;
            continue;
        }
        if matches!(ch, '+' | '-' | '\u{2212}')
            && prev_allows_sub
            && chars[i..].iter().all(|&c| matches!(c, '+' | '-' | '\u{2212}'))
        {
            let c = if ch == '\u{2212}' { '-' } else { ch };
            push_ch(&mut runs, &mut buf, &mut cur_kind, Script::Sup, c);
            i += 1;
            continue;
        }
        push_ch(&mut runs, &mut buf, &mut cur_kind, Script::Base, ch);
        prev_allows_sub = ch.is_alphabetic() || matches!(ch, ')' | ']' | '}');
        i += 1;
    }
    if !buf.is_empty() {
        runs.push((cur_kind, buf));
    }
    runs
}

fn measure_formula(formula: &str, phase: Option<Phase>, font: Font, size: f64) -> f64 {
    let mut w = 0.0;
    for (script, seg) in tokenize_formula(formula) {
        let s = match script {
            Script::Base => size,
            Script::Sub | Script::Sup => size * 0.68,
        };
        w += measure_text(&seg, font, s);
    }
    if let Some(p) = phase {
        if p != Phase::Unknown {
            w += measure_text(&format!("({})", p.code()), Font::Italic, size * 0.78) + 1.0;
        }
    }
    w
}

// ---------------------------------------------------------------------------
// Low-level multi-page PDF 1.4 canvas with 100-page hard cap & high contrast
// ---------------------------------------------------------------------------

struct PdfCanvas {
    pages: Vec<String>,
    cur: String,
    y: f64,
    margin_x: f64,
    content_w: f64,
    top_y: f64,
    font_scale: f64,
    max_pages: usize,
    cap_hit: bool,
    pal: PdfPalette,
    running_title: String,
    running_sub: String,
    lang: Lang,
}

impl PdfCanvas {
    fn new(
        running_title: String,
        running_sub: String,
        lang: Lang,
        opts: &ReportOptions,
    ) -> Self {
        let margin_x = if opts.compact_margins { 28.0 } else { 38.0 };
        let top_y = if opts.compact_margins {
            PAGE_H - 30.0
        } else {
            PAGE_H - 38.0
        };
        let pal = PdfPalette::for_options(opts);
        Self {
            pages: Vec::new(),
            cur: String::with_capacity(8192),
            y: top_y,
            margin_x,
            content_w: PAGE_W - 2.0 * margin_x,
            top_y,
            font_scale: if opts.large_print { 1.16 } else { 1.0 },
            max_pages: opts.max_pages.clamp(1, MAX_REPORT_PAGES),
            cap_hit: false,
            pal,
            running_title,
            running_sub,
            lang,
        }
    }

    fn fs(&self, base: f64) -> f64 {
        base * self.font_scale
    }

    fn is_capped(&self) -> bool {
        self.cap_hit
    }

    /// Ensure `needed_h` vertical points remain on the current page.
    /// Returns `false` if the configured page cap (`<= 100`) has been reached.
    fn ensure_space(&mut self, needed_h: f64) -> bool {
        if self.cap_hit {
            return false;
        }
        if self.y - needed_h < FLOOR_Y {
            return self.new_page();
        }
        true
    }

    fn new_page(&mut self) -> bool {
        if self.pages.len() + 1 >= self.max_pages {
            self.cap_hit = true;
            return false;
        }
        let finished = std::mem::replace(&mut self.cur, String::with_capacity(8192));
        self.pages.push(finished);
        self.y = self.top_y;

        let hdr_left = format!(
            "{}  ·  {}",
            self.lang.pick("ChimSim Experiment Report", "Raport Experiment ChimSim"),
            truncate_to_width(&self.running_title, Font::Bold, 8.4, self.content_w * 0.58)
        );
        self.text(self.margin_x, self.y, &hdr_left, Font::Bold, 8.4, self.pal.muted);
        if !self.running_sub.is_empty() {
            let sub = truncate_to_width(&self.running_sub, Font::Regular, 8.0, self.content_w * 0.36);
            self.text_right(
                self.margin_x + self.content_w,
                self.y,
                &sub,
                Font::Regular,
                8.0,
                self.pal.light_txt,
            );
        }
        self.hline(
            self.margin_x,
            self.margin_x + self.content_w,
            self.y - 5.0,
            0.8 * self.pal.stroke_scale,
            self.pal.border,
        );
        self.y -= 19.0;
        true
    }

    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb) {
        let _ = writeln!(
            self.cur,
            "{:.3} {:.3} {:.3} rg {:.2} {:.2} {:.2} {:.2} re f",
            color.0, color.1, color.2, x, y, w, h
        );
    }

    fn fill_stroke_rect(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: Rgb,
        lw: f64,
        stroke: Rgb,
    ) {
        let sw = lw * self.pal.stroke_scale;
        let _ = writeln!(
            self.cur,
            "{:.2} w {:.3} {:.3} {:.3} rg {:.3} {:.3} {:.3} RG {:.2} {:.2} {:.2} {:.2} re B",
            sw, fill.0, fill.1, fill.2, stroke.0, stroke.1, stroke.2, x, y, w, h
        );
    }

    fn hline(&mut self, x1: f64, x2: f64, y: f64, lw: f64, color: Rgb) {
        let sw = lw * self.pal.stroke_scale;
        let _ = writeln!(
            self.cur,
            "{:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S",
            sw, color.0, color.1, color.2, x1, y, x2, y
        );
    }

    fn vline(&mut self, x: f64, y1: f64, y2: f64, lw: f64, color: Rgb) {
        let sw = lw * self.pal.stroke_scale;
        let _ = writeln!(
            self.cur,
            "{:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S",
            sw, color.0, color.1, color.2, x, y1, x, y2
        );
    }

    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, lw: f64, color: Rgb) {
        let sw = lw * self.pal.stroke_scale;
        let _ = writeln!(
            self.cur,
            "{:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S",
            sw, color.0, color.1, color.2, x1, y1, x2, y2
        );
    }

    fn dashed_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, lw: f64, color: Rgb) {
        let sw = lw * self.pal.stroke_scale;
        let _ = writeln!(
            self.cur,
            "q [3 2] 0 d {:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S Q",
            sw, color.0, color.1, color.2, x1, y1, x2, y2
        );
    }

    fn text(&mut self, x: f64, y: f64, s: &str, font: Font, size: f64, color: Rgb) {
        let _ = writeln!(
            self.cur,
            "BT /{} {:.2} Tf {:.3} {:.3} {:.3} rg 1 0 0 1 {:.2} {:.2} Tm {} Tj ET",
            font.tag(),
            size,
            color.0,
            color.1,
            color.2,
            x,
            y,
            pdf_literal(s)
        );
    }

    fn text_right(&mut self, right_x: f64, y: f64, s: &str, font: Font, size: f64, color: Rgb) {
        let w = measure_text(s, font, size);
        self.text(right_x - w, y, s, font, size, color);
    }

    fn text_center(&mut self, center_x: f64, y: f64, s: &str, font: Font, size: f64, color: Rgb) {
        let w = measure_text(s, font, size);
        self.text(center_x - w * 0.5, y, s, font, size, color);
    }

    fn draw_delta_glyph(&mut self, x: f64, baseline_y: f64, size: f64, color: Rgb) -> f64 {
        let w = size * 0.64;
        let h = size * 0.70;
        let lw = (size * 0.11).max(0.75);
        let _ = writeln!(
            self.cur,
            "q 1 j {:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l h S Q",
            lw,
            color.0,
            color.1,
            color.2,
            x,
            baseline_y + 0.4,
            x + w * 0.5,
            baseline_y + h,
            x + w,
            baseline_y + 0.4
        );
        x + w + size * 0.08
    }

    fn draw_formula(
        &mut self,
        mut x: f64,
        y: f64,
        formula: &str,
        phase: Option<Phase>,
        font: Font,
        size: f64,
        color: Rgb,
    ) -> f64 {
        for (script, seg) in tokenize_formula(formula) {
            let (s, dy) = match script {
                Script::Base => (size, 0.0),
                Script::Sub => (size * 0.68, -size * 0.22),
                Script::Sup => (size * 0.68, size * 0.34),
            };
            self.text(x, y + dy, &seg, font, s, color);
            x += measure_text(&seg, font, s);
        }
        if let Some(p) = phase {
            if p != Phase::Unknown {
                let tag = format!("({})", p.code());
                let ps = size * 0.78;
                x += 1.0;
                self.text(x, y - size * 0.04, &tag, Font::Italic, ps, self.pal.muted);
                x += measure_text(&tag, Font::Italic, ps);
            }
        }
        x
    }

    fn draw_reaction_arrow(&mut self, x: f64, baseline_y: f64, size: f64, reversible: bool) -> f64 {
        let pad = 6.0;
        let len = size * 1.45;
        let x0 = x + pad;
        let x1 = x0 + len;
        let mid_y = baseline_y + size * 0.30;
        if reversible {
            let y_top = mid_y + 1.8;
            let y_bot = mid_y - 1.8;
            self.line(x0, y_top, x1, y_top, 1.1, self.pal.blue);
            self.line(x1, y_top, x1 - 4.4, y_top + 2.9, 1.1, self.pal.blue);
            self.line(x0, y_bot, x1, y_bot, 1.1, self.pal.teal);
            self.line(x0, y_bot, x0 + 4.4, y_bot - 2.9, 1.1, self.pal.teal);
        } else {
            self.line(x0, mid_y, x1 - 3.5, mid_y, 1.35, self.pal.blue);
            let _ = writeln!(
                self.cur,
                "{:.3} {:.3} {:.3} rg {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l h f",
                self.pal.blue.0,
                self.pal.blue.1,
                self.pal.blue.2,
                x1,
                mid_y,
                x1 - 5.4,
                mid_y + 3.0,
                x1 - 5.4,
                mid_y - 3.0
            );
        }
        x1 + pad
    }

    fn draw_emblem(&mut self, x: f64, y: f64, size: f64) {
        let cx = x + size * 0.5;
        let cy = y + size * 0.5;
        let r = size * 0.48;
        if self.pal.ink_saving {
            self.fill_stroke_rect(x, y, size, size, self.pal.white, 0.9, self.pal.blue);
        } else {
            self.fill_stroke_rect(x, y, size, size, self.pal.thead, 1.0, self.pal.blue);
        }
        let mut pts = Vec::with_capacity(6);
        for k in 0..6 {
            let ang = (k as f64) * std::f64::consts::FRAC_PI_3;
            pts.push((cx + r * 0.80 * ang.cos(), cy + r * 0.80 * ang.sin()));
        }
        let hex_col = if self.pal.ink_saving {
            self.pal.blue
        } else if self.pal.monochrome_bw {
            (1.0, 1.0, 1.0)
        } else {
            (0.280, 0.680, 1.0)
        };
        let _ = write!(
            self.cur,
            "q 1.45 w 1 j {:.3} {:.3} {:.3} RG {:.2} {:.2} m ",
            hex_col.0, hex_col.1, hex_col.2, pts[0].0, pts[0].1
        );
        for &(px, py) in &pts[1..] {
            let _ = write!(self.cur, "{:.2} {:.2} l ", px, py);
        }
        let _ = writeln!(self.cur, "h S Q");

        let neck_w = size * 0.14;
        let base_w = size * 0.44;
        let y_top = cy + size * 0.24;
        let y_neck = cy + size * 0.05;
        let y_bot = cy - size * 0.24;
        let y_liq = cy - size * 0.06;
        if self.pal.ink_saving {
            // Outline-only liquid meniscus line to avoid solid polygon ink
            self.line(cx - base_w * 0.34, y_liq, cx + base_w * 0.34, y_liq, 1.0, self.pal.teal);
        } else {
            let liq_col = if self.pal.monochrome_bw {
                (0.70, 0.70, 0.70)
            } else {
                (0.250, 0.780, 0.860)
            };
            let _ = writeln!(
                self.cur,
                "{:.3} {:.3} {:.3} rg {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l h f",
                liq_col.0,
                liq_col.1,
                liq_col.2,
                cx - base_w * 0.34,
                y_liq,
                cx + base_w * 0.34,
                y_liq,
                cx + base_w * 0.46,
                y_bot + 1.0,
                cx - base_w * 0.46,
                y_bot + 1.0
            );
        }
        let flask_col = if self.pal.ink_saving { self.pal.ink } else { (1.0, 1.0, 1.0) };
        let _ = writeln!(
            self.cur,
            "q 1.2 w 1 J 1 j {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l S Q",
            flask_col.0,
            flask_col.1,
            flask_col.2,
            cx - neck_w * 0.5,
            y_top,
            cx - neck_w * 0.5,
            y_neck,
            cx - base_w * 0.5,
            y_bot,
            cx + base_w * 0.5,
            y_bot,
            cx + neck_w * 0.5,
            y_neck,
            cx + neck_w * 0.5,
            y_top
        );
    }

    fn draw_table_header_bg(&mut self, bot: f64, hdr_h: f64) {
        if self.pal.ink_saving {
            self.hline(self.margin_x, self.margin_x + self.content_w, bot + hdr_h, 0.85, self.pal.border);
            self.hline(self.margin_x, self.margin_x + self.content_w, bot, 0.95, self.pal.border);
        } else {
            self.fill_rect(self.margin_x, bot, self.content_w, hdr_h, self.pal.thead);
        }
    }

    fn draw_zebra_row_bg(&mut self, bot: f64, row_h: f64) {
        if !self.pal.ink_saving {
            self.fill_rect(self.margin_x, bot, self.content_w, row_h, self.pal.panel);
        }
    }

    fn section_heading(&mut self, number: &mut u32, title: &str) -> bool {
        if !self.ensure_space(34.0) {
            return false;
        }
        *number += 1;
        self.y -= 5.0;
        let label = format!("{number}. {}", title.to_uppercase());
        let bar_w = if self.pal.ink_saving { 1.6 } else { 4.0 };
        self.fill_rect(self.margin_x, self.y - 2.0, bar_w, 12.0, self.pal.blue);
        self.text(
            self.margin_x + 9.0,
            self.y,
            &label,
            Font::Bold,
            self.fs(9.8),
            self.pal.ink,
        );
        self.hline(
            self.margin_x,
            self.margin_x + self.content_w,
            self.y - 5.5,
            0.85,
            self.pal.border,
        );
        self.y -= 16.5;
        true
    }

    fn finish(mut self, title: &str, author: &str) -> Vec<u8> {
        if self.cap_hit {
            let notice = match self.lang {
                Lang::En => format!(
                    "Report capped at page {} / {} limit (adjust depth filters in Advanced PDF Mode).",
                    self.max_pages, MAX_REPORT_PAGES
                ),
                Lang::Ro => format!(
                    "Raport oprit la limita de {} / {} pagini (ajusteaza filtrele in Modul Avansat PDF).",
                    self.max_pages, MAX_REPORT_PAGES
                ),
            };
            self.fill_stroke_rect(
                self.margin_x,
                42.0,
                self.content_w,
                14.0,
                self.pal.amber_bg,
                0.7,
                self.pal.amber,
            );
            self.text_center(
                self.margin_x + self.content_w * 0.5,
                46.0,
                &notice,
                Font::Bold,
                7.6,
                self.pal.amber,
            );
        }

        self.pages.push(self.cur);
        let total = self.pages.len();
        let footer_left = format!(
            "ChimSim v{}  ·  https://chimsim.polychroms.dev",
            env!("CARGO_PKG_VERSION")
        );
        let margin_x = self.margin_x;
        let content_w = self.content_w;
        let pal = self.pal;
        let lang = self.lang;
        for (idx, page) in self.pages.iter_mut().enumerate() {
            let page_label = match lang {
                Lang::En => format!("Page {} / {}", idx + 1, total),
                Lang::Ro => format!("Pagina {} / {}", idx + 1, total),
            };
            let _ = writeln!(
                page,
                "{:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S",
                0.7 * pal.stroke_scale,
                pal.border.0,
                pal.border.1,
                pal.border.2,
                margin_x,
                37.0,
                margin_x + content_w,
                37.0
            );
            let _ = writeln!(
                page,
                "BT /F1 8.20 Tf {:.3} {:.3} {:.3} rg 1 0 0 1 {:.2} {:.2} Tm {} Tj ET",
                pal.muted.0,
                pal.muted.1,
                pal.muted.2,
                margin_x,
                25.0,
                pdf_literal(&footer_left)
            );
            let pw = measure_text(&page_label, Font::Bold, 8.2);
            let _ = writeln!(
                page,
                "BT /F2 8.20 Tf {:.3} {:.3} {:.3} rg 1 0 0 1 {:.2} {:.2} Tm {} Tj ET",
                pal.ink.0,
                pal.ink.1,
                pal.ink.2,
                margin_x + content_w - pw,
                25.0,
                pdf_literal(&page_label)
            );
        }
        assemble_pdf(&self.pages, title, author)
    }
}

fn assemble_pdf(pages: &[String], title: &str, author: &str) -> Vec<u8> {
    use std::io::Write as _;

    let mut buf: Vec<u8> = Vec::with_capacity(32_768);
    buf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let n_pages = pages.len();
    let total_objs = 8 + 2 * n_pages;
    let mut offsets: Vec<usize> = vec![0; total_objs + 1];

    let push_obj = |buf: &mut Vec<u8>, offsets: &mut [usize], id: usize, body: &[u8]| {
        offsets[id] = buf.len();
        let _ = write!(buf, "{id} 0 obj\n");
        buf.extend_from_slice(body);
        buf.extend_from_slice(b"\nendobj\n");
    };

    push_obj(&mut buf, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");

    let mut kids = String::new();
    for i in 0..n_pages {
        let _ = write!(kids, "{} 0 R ", 10 + 2 * i);
    }
    let pages_dict = format!("<< /Type /Pages /Kids [ {kids}] /Count {n_pages} >>");
    push_obj(&mut buf, &mut offsets, 2, pages_dict.as_bytes());

    let fonts = [
        (3, "Helvetica"),
        (4, "Helvetica-Bold"),
        (5, "Helvetica-Oblique"),
        (6, "Courier"),
        (7, "Courier-Bold"),
    ];
    for (id, base) in fonts {
        let f = format!(
            "<< /Type /Font /Subtype /Type1 /BaseFont /{base} /Encoding /WinAnsiEncoding >>"
        );
        push_obj(&mut buf, &mut offsets, id, f.as_bytes());
    }

    let info = format!(
        "<< /Title {} /Author {} /Creator {} /Producer (ChimSim PDF 1.4 Engine) >>",
        pdf_literal(title),
        pdf_literal(if author.trim().is_empty() { "ChimSim User" } else { author.trim() }),
        pdf_literal(&format!("ChimSim v{}", env!("CARGO_PKG_VERSION")))
    );
    push_obj(&mut buf, &mut offsets, 8, info.as_bytes());

    for (i, stream) in pages.iter().enumerate() {
        let stream_id = 9 + 2 * i;
        let page_id = 10 + 2 * i;
        let stream_bytes = stream.as_bytes();
        let mut s_obj = Vec::with_capacity(stream_bytes.len() + 64);
        let _ = write!(s_obj, "<< /Length {} >>\nstream\n", stream_bytes.len());
        s_obj.extend_from_slice(stream_bytes);
        s_obj.extend_from_slice(b"\nendstream");
        push_obj(&mut buf, &mut offsets, stream_id, &s_obj);

        let p_dict = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W:.2} {PAGE_H:.2}] \
             /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R /F4 6 0 R /F5 7 0 R >> >> \
             /Contents {stream_id} 0 R >>"
        );
        push_obj(&mut buf, &mut offsets, page_id, p_dict.as_bytes());
    }

    let xref_offset = buf.len();
    let _ = writeln!(buf, "xref");
    let _ = writeln!(buf, "0 {}", total_objs + 1);
    buf.extend_from_slice(b"0000000000 65535 f \n");
    for &off in offsets.iter().skip(1) {
        let _ = writeln!(buf, "{off:010} 00000 n ");
    }
    let _ = writeln!(buf, "trailer");
    let _ = writeln!(buf, "<< /Size {} /Root 1 0 R /Info 8 0 R >>", total_objs + 1);
    let _ = writeln!(buf, "startxref");
    let _ = writeln!(buf, "{xref_offset}");
    buf.extend_from_slice(b"%%EOF\n");
    buf
}

// ---------------------------------------------------------------------------
// High-level report composer
// ---------------------------------------------------------------------------

pub fn build_pdf(input: &ReportInput<'_>) -> Vec<u8> {
    let lang = input.lang;
    let opts = input.opts;
    let title = if !opts.title.trim().is_empty() {
        opts.title.trim().to_owned()
    } else if let Some(rname) = input.reaction_name {
        rname.to_owned()
    } else {
        lang.pick("Chemistry Experiment Report", "Raport Experiment Chimic")
            .to_owned()
    };

    let ts = timestamp_display();
    let sub_meta = if opts.repeat_masthead_meta {
        format!("{:.1} °C · {:.2} atm · {ts}", input.temp_c, input.pressure_atm)
    } else {
        String::new()
    };

    let mut pdf = PdfCanvas::new(title.clone(), sub_meta, lang, opts);
    let mut section_no = 0u32;

    // -----------------------------------------------------------------------
    // Report Masthead
    // -----------------------------------------------------------------------
    let logo_size = 36.0;
    pdf.draw_emblem(pdf.margin_x, pdf.y - logo_size + 4.0, logo_size);

    let title_x = pdf.margin_x + logo_size + 11.0;
    let max_title_w = pdf.content_w - logo_size - 155.0;
    let title_size = pdf.fs(14.5);
    let title_lines = wrap_text(&title, Font::Bold, title_size, max_title_w);
    let ty = pdf.y - 8.0;
    for (i, line) in title_lines.iter().take(2).enumerate() {
        pdf.text(
            title_x,
            ty - (i as f64) * (title_size + 2.0),
            line,
            Font::Bold,
            title_size,
            pdf.pal.ink,
        );
    }
    let subtitle_y = ty - (title_lines.len().min(2) as f64) * (title_size + 2.0) + 3.0;
    pdf.text(
        title_x,
        subtitle_y,
        lang.pick(
            "CHIMSIM LABORATORY & STOICHIOMETRY REPORT",
            "RAPORT DE LABORATOR SI STOECHIOMETRIE CHIMSIM",
        ),
        Font::Bold,
        8.0,
        pdf.pal.blue,
    );

    let right_x = pdf.margin_x + pdf.content_w;
    pdf.text_right(
        right_x,
        pdf.y - 6.0,
        &format!("{}: {ts}", lang.pick("Date", "Data")),
        Font::Regular,
        8.5,
        pdf.pal.muted,
    );
    if !opts.author.trim().is_empty() {
        let auth = truncate_to_width(
            &format!("{}: {}", lang.pick("Prepared by", "Intocmit de"), opts.author.trim()),
            Font::Bold,
            8.5,
            155.0,
        );
        pdf.text_right(right_x, pdf.y - 18.0, &auth, Font::Bold, 8.5, pdf.pal.ink);
    } else {
        pdf.text_right(
            right_x,
            pdf.y - 18.0,
            &format!("ChimSim v{}", env!("CARGO_PKG_VERSION")),
            Font::Regular,
            8.4,
            pdf.pal.light_txt,
        );
    }

    let rule_y = (subtitle_y - 10.0).min(pdf.y - logo_size - 4.0);
    pdf.hline(pdf.margin_x, right_x, rule_y, 1.3, pdf.pal.blue);
    pdf.y = rule_y - 12.0;

    // -----------------------------------------------------------------------
    // Section: Balanced Equation & Reaction Metadata
    // -----------------------------------------------------------------------
    if opts.include_equation_section && pdf.section_heading(&mut section_no, lang.pick("Balanced Chemical Equation", "Ecuatia Chimica Egalata")) {
        draw_equation_box(&mut pdf, input);
        if opts.eq_show_ionic_charges && !pdf.is_capped() {
            draw_charge_balance_note(&mut pdf, input.balanced, lang);
        }
        if opts.eq_show_stoich_ratios && !pdf.is_capped() {
            draw_stoich_ratio_matrix(&mut pdf, input.balanced, opts.table_grid_borders, lang);
        }
    }

    // -----------------------------------------------------------------------
    // Section: Experimental Readouts & Energetics
    // -----------------------------------------------------------------------
    if opts.include_energetics {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Experimental Readouts & Energetics", "Rezultate Experimentale si Energetica"),
                )
            {
                draw_kpi_grid(&mut pdf, res, input.temp_c, input.pressure_atm, lang, opts);
                if opts.kpi_warnings && !res.warnings.is_empty() && !pdf.is_capped() {
                    draw_warnings_box(&mut pdf, &res.warnings, lang);
                }
                if opts.include_heat_unit_conversions && !pdf.is_capped() {
                    draw_heat_unit_conversions(&mut pdf, res, opts.table_grid_borders, lang);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Section: Stoichiometry, Theoretical Diff, Atom Audit, Gas & Aqueous
    // -----------------------------------------------------------------------
    if opts.include_stoich {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Stoichiometry & Mass Balance", "Stoechiometrie si Bilant de Masa"),
                )
            {
                draw_stoich_table(&mut pdf, res, lang, opts);
                if opts.include_stoich_theoretical_diff && !pdf.is_capped() {
                    draw_theoretical_vs_actual_table(&mut pdf, res, opts.table_grid_borders, lang);
                }
            }
        }
    }

    if opts.include_atom_balance_audit && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("Atomic & Mass Conservation Verification", "Verificare Conservare Atomica si de Masa"),
        ) {
            draw_atom_conservation_table(&mut pdf, input.balanced, input.experiment, opts.table_grid_borders, lang);
        }
    }

    if opts.include_gas_analysis {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Gas Phase & Ideal Gas Analysis (PV = nRT)", "Analiza Faza Gazoasa si Legea Gazelor"),
                )
            {
                draw_gas_phase_table(
                    &mut pdf,
                    res,
                    input.temp_c,
                    input.pressure_atm,
                    opts.table_grid_borders,
                    lang,
                );
            }
        }
    }

    if opts.include_solution_prep_notes {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Aqueous Speciation & Solution Concentrations", "Speciatie Apoasa si Concentratii Solutie"),
                )
            {
                draw_aqueous_speciation_table(&mut pdf, res, opts.table_grid_borders, lang);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Section: Vector Diagrams
    // -----------------------------------------------------------------------
    if opts.include_diagrams {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Reaction Diagrams", "Diagrame de Reactie"),
                )
            {
                draw_diagrams_section(&mut pdf, res, opts, lang);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Parametric Analytical Sweeps (multi-page capable up to MAX_REPORT_PAGES)
    // -----------------------------------------------------------------------
    if opts.sweep_yield_steps > 0 {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Yield Sensitivity Sweep (1% – 100%)", "Analiza Sensibilitate Randament (1% – 100%)"),
                )
            {
                draw_yield_sweep_table(
                    &mut pdf,
                    res,
                    opts.sweep_yield_steps.clamp(2, 500),
                    opts.table_grid_borders,
                    lang,
                );
            }
        }
    }

    if opts.sweep_temp_steps > 0 {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Isobaric Temperature Sweep (0 °C – 250 °C)", "Analiza Izobara de Temperatura (0 °C – 250 °C)"),
                )
            {
                draw_temp_sweep_table(
                    &mut pdf,
                    res,
                    input.pressure_atm,
                    opts.sweep_temp_steps.clamp(2, 500),
                    opts.table_grid_borders,
                    lang,
                );
            }
        }
    }

    if opts.sweep_pressure_steps > 0 {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Isothermal Pressure Sweep (0.25 – 10.0 atm)", "Analiza Izoterma de Presiune (0.25 – 10.0 atm)"),
                )
            {
                draw_pressure_sweep_table(
                    &mut pdf,
                    res,
                    input.temp_c,
                    opts.sweep_pressure_steps.clamp(2, 500),
                    opts.table_grid_borders,
                    lang,
                );
            }
        }
    }

    if opts.sweep_equiv_steps > 0 && !input.inputs.is_empty() && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("Equivalence Ratio / Titration Curve (0.1x – 2.0x)", "Curba Echivalenta Stoechiometrica / Titrare (0.1x – 2.0x)"),
        ) {
            draw_equivalence_sweep_table(
                &mut pdf,
                input,
                opts.sweep_equiv_steps.clamp(2, 500),
                opts.table_grid_borders,
            );
        }
    }

    if opts.sweep_scale_steps > 0 {
        if let Some(res) = input.experiment {
            if !pdf.is_capped()
                && pdf.section_heading(
                    &mut section_no,
                    lang.pick("Batch Scale-Up Schedule (0.1x – 100x)", "Scalare Sarja Experimentala (0.1x – 100x)"),
                )
            {
                draw_scale_sweep_table(
                    &mut pdf,
                    res,
                    opts.sweep_scale_steps.clamp(2, 250),
                    opts.table_grid_borders,
                    lang,
                );
            }
        }
    }

    // -----------------------------------------------------------------------
    // Elemental Mass Breakdown & Full IUPAC Element Dossiers
    // -----------------------------------------------------------------------
    if opts.include_formula_element_breakdown && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("Elemental Mass Composition per Species", "Compozitie Masica Elementala per Specie"),
        ) {
            draw_formula_composition_tables(&mut pdf, input.balanced, opts.table_grid_borders, lang);
        }
    }

    if opts.include_element_dossiers && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("IUPAC Periodic Element Dossiers", "Fise Tehnice IUPAC Elemente Participante"),
        ) {
            draw_element_dossiers(&mut pdf, input.balanced, lang);
        }
    }

    // -----------------------------------------------------------------------
    // Substance Safety Summary, Deep Dossiers & SDS Cards
    // -----------------------------------------------------------------------
    if opts.include_hazards && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("Reagent Properties & Safety Summary", "Proprietatile Reactivilor si Siguranta"),
        ) {
            draw_hazards_table(&mut pdf, input.balanced, opts.table_grid_borders, lang);
        }
    }

    if opts.include_substance_dossiers && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("Deep Substance Reference Sheets", "Fise Detaliate Substante si Constante"),
        ) {
            draw_substance_dossiers(&mut pdf, input.balanced, lang);
        }
    }

    if opts.include_sds_safety_cards && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("Per-Reagent Handling & SDS Safety Cards", "Fise Individuale de Manipulare si Siguranta FDS"),
        ) {
            draw_sds_safety_cards(&mut pdf, input.balanced, lang);
        }
    }

    // -----------------------------------------------------------------------
    // Related Reaction Pathways from Built-in / Community Catalog
    // -----------------------------------------------------------------------
    if opts.related_reactions_limit > 0 && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("Related Reaction Pathways & Catalog Cross-Reference", "Retea de Reactii Inrudite din Catalog"),
        ) {
            draw_related_reactions(
                &mut pdf,
                input.balanced,
                opts.related_reactions_limit.min(2000),
                opts.table_grid_borders,
                lang,
            );
        }
    }

    // -----------------------------------------------------------------------
    // AI Explanation
    // -----------------------------------------------------------------------
    if opts.include_ai && !pdf.is_capped() {
        if let Some(ai_text) = input.ai_explanation.map(str::trim).filter(|s| !s.is_empty()) {
            if pdf.section_heading(
                &mut section_no,
                lang.pick("AI Reaction Explanation", "Explicatie AI a Reactiei"),
            ) {
                draw_prose_box(
                    &mut pdf,
                    ai_text,
                    Some(lang.pick(
                        "Generated by ChimSim Qwen2.5-0.5B EN/RO — verify details against the calculated values above.",
                        "Generat cu ChimSim Qwen2.5-0.5B EN/RO — verifica detaliile cu valorile calculate mai sus.",
                    )),
                );
            }
        }
    }

    // -----------------------------------------------------------------------
    // Lab Notes & Custom Widgets
    // -----------------------------------------------------------------------
    let extra = opts.extra_notes.trim();
    let has_widgets = opts.include_widgets && has_printable_widgets(input.widgets, opts);
    if (!extra.is_empty() || has_widgets) && !pdf.is_capped() {
        if pdf.section_heading(
            &mut section_no,
            lang.pick("Lab Notes & Recorded Data", "Notite de Laborator si Date"),
        ) {
            if !extra.is_empty() && !pdf.is_capped() {
                draw_prose_box(&mut pdf, extra, None);
            }
            if has_widgets && !pdf.is_capped() {
                draw_widgets_summary(&mut pdf, input.widgets, opts, lang);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Sign-off / Verification Block
    // -----------------------------------------------------------------------
    if opts.show_signature_block && !pdf.is_capped() {
        draw_signature_block(&mut pdf, lang);
    }

    pdf.finish(&title, &opts.author)
}

// ---------------------------------------------------------------------------
// Section drawers
// ---------------------------------------------------------------------------

fn measure_side(terms: &[BalancedTerm], size: f64) -> f64 {
    let plus_w = measure_text(" + ", Font::Regular, size);
    let mut w = 0.0;
    for (i, t) in terms.iter().enumerate() {
        if i > 0 {
            w += plus_w;
        }
        if t.coeff != 1 {
            w += measure_text(&format!("{} ", t.coeff), Font::Bold, size);
        }
        w += measure_formula(&t.formula, Some(t.phase), Font::Bold, size);
    }
    w
}

fn draw_side(pdf: &mut PdfCanvas, mut x: f64, y: f64, terms: &[BalancedTerm], size: f64) -> f64 {
    let blue = pdf.pal.blue;
    let ink = pdf.pal.ink;
    let muted = pdf.pal.muted;
    for (i, t) in terms.iter().enumerate() {
        if i > 0 {
            pdf.text(x, y, " + ", Font::Regular, size, muted);
            x += measure_text(" + ", Font::Regular, size);
        }
        if t.coeff != 1 {
            let cs = format!("{} ", t.coeff);
            pdf.text(x, y, &cs, Font::Bold, size, blue);
            x += measure_text(&cs, Font::Bold, size);
        }
        x = pdf.draw_formula(x, y, &t.formula, Some(t.phase), Font::Bold, size, ink);
    }
    x
}

fn draw_equation_box(pdf: &mut PdfCanvas, input: &ReportInput<'_>) {
    let eq = input.balanced;
    let lang = input.lang;
    let opts = input.opts;
    let inner_w = pdf.content_w - 24.0;

    let mut eq_size = pdf.fs(13.2);
    let arrow_w = eq_size * 1.45 + 12.0;
    let r_w = measure_side(&eq.reactants, eq_size);
    let p_w = measure_side(&eq.products, eq_size);
    let mut two_lines = false;
    if r_w + arrow_w + p_w > inner_w {
        eq_size = pdf.fs(11.0);
        let r2 = measure_side(&eq.reactants, eq_size);
        let p2 = measure_side(&eq.products, eq_size);
        if r2 + (eq_size * 1.45 + 12.0) + p2 > inner_w {
            two_lines = true;
            if r2.max(p2 + 28.0) > inner_w {
                eq_size = pdf.fs(9.6);
            }
        }
    }

    let mut meta_lines: Vec<(String, Font, Rgb)> = Vec::new();
    if opts.eq_show_conditions {
        let cond_line = format!(
            "{}: {:.1} °C   ·   {}: {:.2} atm   ·   {}: {:.1}%",
            lang.pick("Temperature", "Temperatura"),
            input.temp_c,
            lang.pick("Pressure", "Presiune"),
            input.pressure_atm,
            lang.pick("Yield", "Randament"),
            input.yield_pct
        );
        meta_lines.push((cond_line, Font::Mono, pdf.pal.muted));
    }
    if opts.eq_show_category_obs {
        if let Some(cat) = input.reaction_category {
            let mut s = format!("{}: {}", lang.pick("Category", "Categorie"), lang.reaction_cat(cat));
            if let Some(c) = input.reaction_conditions.filter(|c| !c.trim().is_empty()) {
                let _ = write!(s, "   ·   {}: {}", lang.pick("Conditions", "Conditii"), c.trim());
            }
            for l in wrap_text(&s, Font::Regular, 8.6, inner_w) {
                meta_lines.push((l, Font::Regular, pdf.pal.muted));
            }
        }
        if let Some(obs) = input.reaction_observations.filter(|o| !o.trim().is_empty()) {
            let s = format!("{}: {}", lang.pick("Observations", "Observatii"), obs.trim());
            for l in wrap_text(&s, Font::Italic, 8.6, inner_w) {
                meta_lines.push((l, Font::Italic, pdf.pal.ink));
            }
        }
    }
    if opts.eq_show_dof_note && eq.nullity > 1 {
        let note = eq
            .note
            .as_deref()
            .map(|n| lang.engine_msg(n))
            .unwrap_or_else(|| {
                lang.pick(
                    "Underdetermined balance (DOF > 1): displaying one valid integer solution.",
                    "Sistem nedeterminat (DOF > 1): se afiseaza o solutie intreaga valida.",
                )
                .to_owned()
            });
        for l in wrap_text(&note, Font::Italic, 8.2, inner_w) {
            meta_lines.push((l, Font::Italic, pdf.pal.amber));
        }
    }
    if opts.eq_show_species_names {
        let mut names_str = String::new();
        for (idx, t) in eq.reactants.iter().chain(eq.products.iter()).enumerate() {
            if idx > 0 {
                names_str.push_str("  |  ");
            }
            let sub_name = substances::best_by_formula(&t.formula, Some(t.phase))
                .or_else(|| substances::best_by_formula(&t.formula, None))
                .as_ref()
                .map(|s| lang.substance_name(s).to_owned())
                .unwrap_or_else(|| t.formula.clone());
            let role = if idx < eq.reactants.len() { "R" } else { "P" };
            let _ = write!(names_str, "[{role}] {} = {sub_name}", t.formula);
        }
        for l in wrap_text(&names_str, Font::Regular, 8.2, inner_w) {
            meta_lines.push((l, Font::Regular, pdf.pal.muted));
        }
    }

    let eq_h = if two_lines { 36.0 } else { 20.0 };
    let box_h = 15.0 + eq_h + (meta_lines.len() as f64) * 11.8 + 8.0;
    if !pdf.ensure_space(box_h + 8.0) {
        return;
    }

    let box_bottom = pdf.y - box_h;
    pdf.fill_stroke_rect(
        pdf.margin_x,
        box_bottom,
        pdf.content_w,
        box_h,
        pdf.pal.eq_bg,
        0.9,
        pdf.pal.border,
    );
    let accent_w = if pdf.pal.ink_saving { 1.6 } else { 4.2 };
    pdf.fill_rect(pdf.margin_x, box_bottom, accent_w, box_h, pdf.pal.blue);

    let mut cy = pdf.y - 20.0;
    let x0 = pdf.margin_x + 14.0;
    if two_lines {
        draw_side(pdf, x0, cy, &eq.reactants, eq_size);
        cy -= 17.5;
        let x_after = pdf.draw_reaction_arrow(x0 + 6.0, cy, eq_size, eq.reversible);
        draw_side(pdf, x_after, cy, &eq.products, eq_size);
    } else {
        let x_after_r = draw_side(pdf, x0, cy, &eq.reactants, eq_size);
        let x_after_a = pdf.draw_reaction_arrow(x_after_r, cy, eq_size, eq.reversible);
        draw_side(pdf, x_after_a, cy, &eq.products, eq_size);
    }

    for (line, font, col) in meta_lines {
        cy -= 11.8;
        pdf.text(x0, cy, &line, font, 8.4, col);
    }

    pdf.y = box_bottom - 9.0;
}

fn draw_charge_balance_note(pdf: &mut PdfCanvas, eq: &BalancedEquation, lang: Lang) {
    let lhs_q: i64 = eq.reactants.iter().map(|t| i64::from(t.charge) * t.coeff as i64).sum();
    let rhs_q: i64 = eq.products.iter().map(|t| i64::from(t.charge) * t.coeff as i64).sum();
    let lhs_desc: Vec<String> = eq
        .reactants
        .iter()
        .map(|t| format!("{}*({})", t.coeff, fmt_charge(t.charge)))
        .collect();
    let rhs_desc: Vec<String> = eq
        .products
        .iter()
        .map(|t| format!("{}*({})", t.coeff, fmt_charge(t.charge)))
        .collect();
    let line = format!(
        "{}:  [{}] = {lhs_q:+}  ==  [{}] = {rhs_q:+}   ({})",
        lang.pick("Charge Balance", "Bilant Sarcina"),
        lhs_desc.join(" + "),
        rhs_desc.join(" + "),
        if lhs_q == rhs_q {
            lang.pick("Verified Conserved", "Conservare Verificata")
        } else {
            lang.pick("Half-Reaction / Net Charge", "Semireactie / Sarcina Neta")
        }
    );
    let wrapped = wrap_text(&line, Font::Mono, 8.0, pdf.content_w - 16.0);
    let h = wrapped.len() as f64 * 11.0 + 10.0;
    if !pdf.ensure_space(h + 6.0) {
        return;
    }
    let bot = pdf.y - h;
    let ok = lhs_q == rhs_q;
    let bg = if ok { pdf.pal.green_bg } else { pdf.pal.panel };
    let border = if ok { pdf.pal.green } else { pdf.pal.border };
    pdf.fill_stroke_rect(pdf.margin_x, bot, pdf.content_w, h, bg, 0.7, border);
    let mut cy = pdf.y - 11.5;
    for l in wrapped {
        pdf.text(pdf.margin_x + 8.0, cy, &l, Font::Mono, 8.0, pdf.pal.ink);
        cy -= 11.0;
    }
    pdf.y = bot - 8.0;
}

fn fmt_charge(q: i32) -> String {
    if q == 0 {
        "0".to_owned()
    } else {
        format!("{q:+}")
    }
}

fn draw_stoich_ratio_matrix(pdf: &mut PdfCanvas, eq: &BalancedEquation, grid: bool, lang: Lang) {
    let all_terms: Vec<(&BalancedTerm, bool)> = eq
        .reactants
        .iter()
        .map(|t| (t, false))
        .chain(eq.products.iter().map(|t| (t, true)))
        .collect();
    if all_terms.is_empty() {
        return;
    }
    let n = all_terms.len().min(6);
    let col_first = 88.0;
    let col_other = (pdf.content_w - col_first) / n as f64;
    let row_h = 15.5;
    let total_h = (n as f64 + 1.0) * row_h + 18.0;
    if !pdf.ensure_space(total_h) {
        return;
    }
    pdf.text(
        pdf.margin_x,
        pdf.y - 9.0,
        lang.pick(
            "MOLAR EQUIVALENCE RATIO MATRIX (mol col / mol row)",
            "MATRICE RAPOARTE ECHIVALENTA MOLARA (mol col / mol rand)",
        ),
        Font::Bold,
        7.8,
        pdf.pal.muted,
    );
    pdf.y -= 13.0;

    let bot_hdr = pdf.y - row_h;
    pdf.draw_table_header_bg(bot_hdr, row_h);
    pdf.text(pdf.margin_x + 5.0, bot_hdr + 4.8, lang.pick("Base \\ Target", "Baza \\ Tinta"), Font::Bold, 7.5, pdf.pal.thead_fg);
    for (j, (t, _)) in all_terms.iter().take(n).enumerate() {
        let cx = pdf.margin_x + col_first + j as f64 * col_other + col_other * 0.5;
        let lbl = truncate_to_width(&format!("{} ({})", t.formula, t.coeff), Font::Bold, 7.5, col_other - 6.0);
        pdf.text_center(cx, bot_hdr + 4.8, &lbl, Font::Bold, 7.5, pdf.pal.thead_fg);
    }
    pdf.y = bot_hdr;

    for (i, (row_t, is_p)) in all_terms.iter().take(n).enumerate() {
        if !pdf.ensure_space(row_h) {
            return;
        }
        let bot = pdf.y - row_h;
        if i % 2 == 1 {
            pdf.draw_zebra_row_bg(bot, row_h);
        }
        pdf.hline(pdf.margin_x, pdf.margin_x + pdf.content_w, bot, 0.45, pdf.pal.rule);
        if grid {
            pdf.vline(pdf.margin_x, bot, pdf.y, 0.4, pdf.pal.rule);
            pdf.vline(pdf.margin_x + col_first, bot, pdf.y, 0.4, pdf.pal.rule);
            for j in 1..=n {
                pdf.vline(pdf.margin_x + col_first + j as f64 * col_other, bot, pdf.y, 0.4, pdf.pal.rule);
            }
        }
        let side = if *is_p { "P" } else { "R" };
        let r_lbl = truncate_to_width(&format!("[{side}] {}", row_t.formula), Font::Bold, 7.6, col_first - 8.0);
        pdf.text(pdf.margin_x + 5.0, bot + 4.8, &r_lbl, Font::Bold, 7.6, pdf.pal.ink);
        for (j, (col_t, _)) in all_terms.iter().take(n).enumerate() {
            let ratio = col_t.coeff as f64 / row_t.coeff.max(1) as f64;
            let cx = pdf.margin_x + col_first + j as f64 * col_other + col_other * 0.5;
            let txt = format!("{ratio:.3}");
            pdf.text_center(
                cx,
                bot + 4.8,
                &txt,
                if i == j { Font::MonoBold } else { Font::Mono },
                7.6,
                if i == j { pdf.pal.blue } else { pdf.pal.ink },
            );
        }
        pdf.y = bot;
    }
    pdf.y -= 8.0;
}

fn draw_kpi_grid(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    temp_c: f64,
    pressure_atm: f64,
    lang: Lang,
    opts: &ReportOptions,
) {
    struct Kpi {
        delta_prefix: bool,
        label: String,
        value: String,
        sub: String,
        accent: Rgb,
    }

    let mut cards = Vec::new();
    if opts.kpi_limiting {
        let lim_val = if res.limiting_formulas.is_empty() {
            "—".to_owned()
        } else {
            res.limiting_formulas.join(", ")
        };
        let lim_sub = if res.limiting_formulas.len() > 1 {
            lang.pick("Stoichiometric tie", "Echivalenta stoech.").to_owned()
        } else {
            res.rows
                .iter()
                .find(|r| !r.is_product && r.status == SpeciesStatus::Limiting)
                .map(|r| format!("{:.4} mol init", r.initial_mol))
                .unwrap_or_else(|| lang.pick("No quantities", "Fara cantitati").to_owned())
        };
        cards.push(Kpi {
            delta_prefix: false,
            label: lang.pick("LIMITING REAGENT", "REACTANT LIMITANT").to_owned(),
            value: lim_val,
            sub: lim_sub,
            accent: pdf.pal.blue,
        });
    }

    if opts.kpi_extent {
        let xi_sub = if (res.yield_pct - 100.0).abs() > 0.05 {
            format!("{} {:.4} mol", lang.pick("theor.", "teor."), res.extent_mol)
        } else {
            "mol rxn".to_owned()
        };
        cards.push(Kpi {
            delta_prefix: false,
            label: lang.pick("EXTENT xi (MOL)", "AVANSARE xi (MOL)").to_owned(),
            value: format!("{:.4}", res.actual_extent_mol),
            sub: xi_sub,
            accent: pdf.pal.ink,
        });
    }

    if opts.kpi_enthalpy {
        let (dh_val, dh_sub, dh_col) = match res.dh_kj_mol {
            Some(dh) => (
                format!("{dh:+.2} kJ/mol"),
                lang.thermo_source(res.thermo_source).to_owned(),
                if dh < -0.05 { pdf.pal.exo } else if dh > 0.05 { pdf.pal.endo } else { pdf.pal.muted },
            ),
            None => ("—".to_owned(), lang.pick("Unavailable", "Indisponibil").to_owned(), pdf.pal.muted),
        };
        cards.push(Kpi {
            delta_prefix: true,
            label: "H° (kJ/mol)".to_owned(),
            value: dh_val,
            sub: dh_sub,
            accent: dh_col,
        });
    }

    if opts.kpi_heat_q {
        let (q_val, q_sub, q_col) = match res.total_heat_kj {
            Some(q) => (
                format!("{q:+.2} kJ"),
                if q < -1e-4 {
                    lang.pick("Exothermic", "Exoterma").to_owned()
                } else if q > 1e-4 {
                    lang.pick("Endothermic", "Endoterma").to_owned()
                } else {
                    lang.pick("Thermoneutral", "Termoneutra").to_owned()
                },
                if q < -1e-4 { pdf.pal.exo } else if q > 1e-4 { pdf.pal.endo } else { pdf.pal.muted },
            ),
            None => ("—".to_owned(), "—".to_owned(), pdf.pal.muted),
        };
        cards.push(Kpi {
            delta_prefix: false,
            label: lang.pick("TOTAL HEAT q", "CALDURA TOTALA q").to_owned(),
            value: q_val,
            sub: q_sub,
            accent: q_col,
        });
    }

    if opts.kpi_gas_vol {
        let gas_val = if res.total_gas_produced_l > 1e-6 {
            format!("{:.3} L", res.total_gas_produced_l)
        } else {
            "0.00 L".to_owned()
        };
        cards.push(Kpi {
            delta_prefix: false,
            label: lang.pick("GAS EVOLVED", "GAZ DEGAJAT").to_owned(),
            value: gas_val,
            sub: format!("{temp_c:.1} °C / {pressure_atm:.2} atm"),
            accent: pdf.pal.teal,
        });
    }

    if opts.kpi_aqueous_tp {
        let aq_val = match (res.est_delta_temp_c, res.est_final_ph) {
            (Some(dt), Some(ph)) => format!("{dt:+.1} °C | pH {ph:.2}"),
            (Some(dt), None) => format!("{dt:+.1} °C"),
            (None, Some(ph)) => format!("pH {ph:.2}"),
            (None, None) => "—".to_owned(),
        };
        let aq_sub = if res.aqueous_volume_l > 1e-6 {
            format!("V(aq) {:.1} mL", res.aqueous_volume_l * 1000.0)
        } else {
            lang.pick("Non-aqueous", "Neapos").to_owned()
        };
        cards.push(Kpi {
            delta_prefix: true,
            label: lang.pick("T / EST. FINAL pH", "T / pH FINAL EST.").to_owned(),
            value: aq_val,
            sub: aq_sub,
            accent: pdf.pal.ink,
        });
    }

    if opts.kpi_gibbs_entropy {
        if let Some(dg) = res.dg_kj_mol {
            let temp_k = (temp_c + 273.15).max(1.0);
            let ln_k = -(dg * 1000.0) / (R_J_MOL_K * temp_k);
            let keq_txt = if ln_k.abs() < 40.0 {
                format!(
                    "{} (K ~ {:.2e})",
                    if dg < -0.1 {
                        lang.pick("Spontaneous", "Spontana")
                    } else if dg > 0.1 {
                        lang.pick("Non-spont.", "Nespontana")
                    } else {
                        lang.pick("Equilibrium", "Echilibru")
                    },
                    ln_k.exp()
                )
            } else if dg < -0.1 {
                lang.pick("Strongly spontaneous (K >> 1)", "Puternic spontana (K >> 1)").to_owned()
            } else {
                lang.pick("Non-spontaneous (K << 1)", "Nespontana (K << 1)").to_owned()
            };
            cards.push(Kpi {
                delta_prefix: true,
                label: "G° (kJ/mol)".to_owned(),
                value: format!("{dg:+.2} kJ/mol"),
                sub: keq_txt,
                accent: if dg < -0.1 { pdf.pal.green } else { pdf.pal.muted },
            });
        }
        if let Some(ds) = res.ds_j_mol_k {
            cards.push(Kpi {
                delta_prefix: true,
                label: "S° (J/(mol·K))".to_owned(),
                value: format!("{ds:+.1} J/(mol·K)"),
                sub: lang.pick("Entropy change", "Variatie entropie").to_owned(),
                accent: pdf.pal.muted,
            });
        }
    }

    if cards.is_empty() {
        return;
    }

    let cols = 3usize;
    let gap = 7.0;
    let card_w = (pdf.content_w - gap * (cols as f64 - 1.0)) / cols as f64;
    let card_h = 44.0;
    let rows_count = cards.len().div_ceil(cols);
    let total_h = rows_count as f64 * (card_h + gap) - gap;
    if !pdf.ensure_space(total_h + 6.0) {
        return;
    }

    for (i, card) in cards.iter().enumerate() {
        let r = i / cols;
        let c = i % cols;
        let x = pdf.margin_x + c as f64 * (card_w + gap);
        let top = pdf.y - r as f64 * (card_h + gap);
        let bot = top - card_h;
        pdf.fill_stroke_rect(x, bot, card_w, card_h, pdf.pal.panel, 0.75, pdf.pal.border);
        let stripe_h = if pdf.pal.ink_saving { 1.2 } else { 2.8 };
        pdf.fill_rect(x, top - stripe_h, card_w, stripe_h, card.accent);

        let lx = x + 7.0;
        let ly = top - 12.2;
        if card.delta_prefix {
            let nx = pdf.draw_delta_glyph(lx, ly, 7.2, pdf.pal.muted);
            pdf.text(nx, ly, &card.label, Font::Bold, 7.2, pdf.pal.muted);
        } else {
            pdf.text(lx, ly, &card.label, Font::Bold, 7.2, pdf.pal.muted);
        }

        let val_fit = truncate_to_width(&card.value, Font::Bold, 10.6, card_w - 14.0);
        pdf.text(lx, top - 26.0, &val_fit, Font::Bold, 10.6, card.accent);

        let sub_fit = truncate_to_width(&card.sub, Font::Regular, 7.6, card_w - 14.0);
        pdf.text(lx, bot + 5.5, &sub_fit, Font::Regular, 7.6, pdf.pal.light_txt);
    }

    pdf.y -= total_h + 9.0;
}

fn draw_heat_unit_conversions(pdf: &mut PdfCanvas, res: &ExperimentResult, grid: bool, lang: Lang) {
    let Some(q_kj) = res.total_heat_kj.or(res.dh_kj_mol) else {
        return;
    };
    let is_molar = res.total_heat_kj.is_none();
    let unit_suffix = if is_molar { "/mol" } else { "" };
    let q_j = q_kj * 1000.0;
    let q_kcal = q_kj / 4.184;
    let q_wh = q_kj / 3.6;
    let q_btu = q_kj * 0.947_817;

    let h = 42.0;
    if !pdf.ensure_space(h + 8.0) {
        return;
    }
    let bot = pdf.y - h;
    pdf.fill_stroke_rect(pdf.margin_x, bot, pdf.content_w, h, pdf.pal.panel, 0.7, pdf.pal.border);
    let title = if is_molar {
        lang.pick("MOLAR ENTHALPY UNIT CONVERSIONS", "CONVERSII UNITATI ENTALPIE MOLARA")
    } else {
        lang.pick("TOTAL REACTION HEAT UNIT CONVERSIONS", "CONVERSII UNITATI CALDURA DE REACTIE")
    };
    pdf.text(pdf.margin_x + 8.0, pdf.y - 11.5, title, Font::Bold, 7.6, pdf.pal.muted);

    let cells = [
        format!("{q_kj:+.3} kJ{unit_suffix}"),
        format!("{q_j:+.1} J{unit_suffix}"),
        format!("{q_kcal:+.3} kcal{unit_suffix}"),
        format!("{q_wh:+.4} Wh{unit_suffix}"),
        format!("{q_btu:+.3} BTU{unit_suffix}"),
    ];
    let cw = pdf.content_w / cells.len() as f64;
    if grid {
        pdf.hline(pdf.margin_x, pdf.margin_x + pdf.content_w, bot + 22.0, 0.4, pdf.pal.rule);
    }
    for (i, c) in cells.iter().enumerate() {
        let cx = pdf.margin_x + (i as f64 + 0.5) * cw;
        if grid && i > 0 {
            pdf.vline(pdf.margin_x + i as f64 * cw, bot, bot + 22.0, 0.4, pdf.pal.rule);
        }
        pdf.text_center(cx, bot + 8.0, c, Font::MonoBold, 8.2, pdf.pal.ink);
    }
    pdf.y = bot - 8.0;
}

fn draw_warnings_box(pdf: &mut PdfCanvas, warnings: &[String], lang: Lang) {
    let mut wrapped = Vec::new();
    for w in warnings {
        let msg = format!("• {}", lang.engine_msg(w));
        wrapped.extend(wrap_text(&msg, Font::Regular, 8.2, pdf.content_w - 22.0));
    }
    let h = 14.0 + wrapped.len() as f64 * 10.8 + 6.0;
    if !pdf.ensure_space(h + 8.0) {
        return;
    }
    let bot = pdf.y - h;
    pdf.fill_stroke_rect(
        pdf.margin_x,
        bot,
        pdf.content_w,
        h,
        pdf.pal.amber_bg,
        0.75,
        pdf.pal.amber,
    );
    pdf.text(
        pdf.margin_x + 8.0,
        pdf.y - 11.2,
        lang.pick("NOTES & WARNINGS", "NOTE SI AVERTIZARI"),
        Font::Bold,
        7.8,
        pdf.pal.amber,
    );
    let mut cy = pdf.y - 22.0;
    for l in wrapped {
        pdf.text(pdf.margin_x + 8.0, cy, &l, Font::Regular, 8.2, pdf.pal.ink);
        cy -= 10.8;
    }
    pdf.y = bot - 8.0;
}

fn draw_stoich_table(pdf: &mut PdfCanvas, res: &ExperimentResult, lang: Lang, opts: &ReportOptions) {
    let show_init = opts.stoich_show_initial;
    let show_delta = opts.stoich_show_delta;
    let show_final = opts.stoich_show_final;

    let mut widths: Vec<f64> = Vec::with_capacity(10);
    let mut headers: Vec<&str> = Vec::with_capacity(10);
    let mut aligns_right: Vec<bool> = Vec::with_capacity(10);

    widths.extend([24.0, 82.0, 26.0, 48.0]);
    headers.extend([lang.pick("Side", "Rol"), lang.pick("Species", "Specie"), lang.pick("Coef", "Coef"), "M (g/mol)"]);
    aligns_right.extend([false, false, true, true]);

    if show_init {
        widths.extend([50.0, 46.0]);
        headers.extend([lang.pick("Init mol", "Init mol"), lang.pick("Init g", "Init g")]);
        aligns_right.extend([true, true]);
    }
    if show_delta {
        widths.push(52.0);
        headers.push("d(mol)");
        aligns_right.push(true);
    }
    if show_final {
        widths.extend([50.0, 46.0]);
        headers.extend([lang.pick("Fin mol", "Fin mol"), lang.pick("Fin g", "Fin g")]);
        aligns_right.extend([true, true]);
    }
    let used_w: f64 = widths.iter().sum();
    let status_w = (pdf.content_w - used_w).max(66.0);
    widths.push(status_w);
    headers.push(lang.pick("Status / Vol", "Stare / Vol"));
    aligns_right.push(false);
    // Scale to match exact pdf.content_w
    let total_w: f64 = widths.iter().sum();
    let scale = pdf.content_w / total_w;
    for w in &mut widths {
        *w *= scale;
    }

    let header_h = 18.0;
    let row_h = 16.5;

    let draw_header = |pdf: &mut PdfCanvas| {
        let bot = pdf.y - header_h;
        pdf.draw_table_header_bg(bot, header_h);
        let mut x = pdf.margin_x;
        for (i, (&w, &right)) in widths.iter().zip(aligns_right.iter()).enumerate() {
            let ty = bot + 5.6;
            if right {
                pdf.text_right(x + w - 4.0, ty, headers[i], Font::Bold, 7.6, pdf.pal.thead_fg);
            } else {
                pdf.text(x + 4.0, ty, headers[i], Font::Bold, 7.6, pdf.pal.thead_fg);
            }
            x += w;
        }
        pdf.y = bot;
    };

    if !pdf.ensure_space(header_h + row_h * 2.0 + 18.0) {
        return;
    }
    draw_header(pdf);

    for (idx, row) in res.rows.iter().enumerate() {
        if pdf.y - row_h < FLOOR_Y + 20.0 {
            if !pdf.new_page() {
                return;
            }
            draw_header(pdf);
        }
        let bot = pdf.y - row_h;
        if idx % 2 == 1 {
            pdf.draw_zebra_row_bg(bot, row_h);
        }
        pdf.hline(pdf.margin_x, pdf.margin_x + pdf.content_w, bot, 0.45, pdf.pal.rule);
        if opts.table_grid_borders {
            let mut gx = pdf.margin_x;
            pdf.vline(gx, bot, pdf.y, 0.4, pdf.pal.rule);
            for &w in &widths {
                gx += w;
                pdf.vline(gx, bot, pdf.y, 0.4, pdf.pal.rule);
            }
        }

        let mut x = pdf.margin_x;
        let ty = bot + 4.8;
        let mut col_idx = 0usize;

        let (side_lbl, side_col) = if row.is_product { ("P", pdf.pal.green) } else { ("R", pdf.pal.blue) };
        pdf.text(x + 6.0, ty, side_lbl, Font::Bold, 8.3, side_col);
        x += widths[col_idx];
        col_idx += 1;

        let f_size = if measure_formula(&row.formula, Some(row.phase), Font::Bold, 8.3) > widths[col_idx] - 6.0 {
            7.2
        } else {
            8.3
        };
        let ink = pdf.pal.ink;
        pdf.draw_formula(x + 3.0, ty, &row.formula, Some(row.phase), Font::Bold, f_size, ink);
        x += widths[col_idx];
        col_idx += 1;

        pdf.text_right(x + widths[col_idx] - 4.0, ty, &row.coeff.to_string(), Font::MonoBold, 8.0, ink);
        x += widths[col_idx];
        col_idx += 1;

        let muted = pdf.pal.muted;
        pdf.text_right(x + widths[col_idx] - 4.0, ty, &format!("{:.2}", row.molar_mass), Font::Mono, 7.8, muted);
        x += widths[col_idx];
        col_idx += 1;

        if show_init {
            pdf.text_right(x + widths[col_idx] - 4.0, ty, &format!("{:.4}", row.initial_mol), Font::Mono, 7.8, ink);
            x += widths[col_idx];
            col_idx += 1;
            pdf.text_right(x + widths[col_idx] - 4.0, ty, &format!("{:.3}", row.initial_g), Font::Mono, 7.8, ink);
            x += widths[col_idx];
            col_idx += 1;
        }
        if show_delta {
            let d_col = if row.delta_mol < -1e-9 {
                pdf.pal.exo
            } else if row.delta_mol > 1e-9 {
                pdf.pal.green
            } else {
                pdf.pal.muted
            };
            pdf.text_right(x + widths[col_idx] - 4.0, ty, &format!("{:+.4}", row.delta_mol), Font::Mono, 7.8, d_col);
            x += widths[col_idx];
            col_idx += 1;
        }
        if show_final {
            pdf.text_right(x + widths[col_idx] - 4.0, ty, &format!("{:.4}", row.final_mol), Font::Mono, 7.8, ink);
            x += widths[col_idx];
            col_idx += 1;
            pdf.text_right(x + widths[col_idx] - 4.0, ty, &format!("{:.3}", row.final_g), Font::Mono, 7.8, ink);
            x += widths[col_idx];
            col_idx += 1;
        }

        let st_col = match row.status {
            SpeciesStatus::Limiting => pdf.pal.blue,
            SpeciesStatus::Excess => pdf.pal.amber,
            SpeciesStatus::Product => pdf.pal.green,
            SpeciesStatus::Stoichiometric => pdf.pal.teal,
            SpeciesStatus::MissingInput => pdf.pal.exo,
        };
        let mut status_txt = lang.species_status(row.status).to_owned();
        if let Some(v_l) = row.final_volume_l {
            if v_l >= 0.05 {
                let _ = write!(status_txt, " ({:.2}L)", v_l);
            } else if v_l > 1e-5 {
                let _ = write!(status_txt, " ({:.1}mL)", v_l * 1000.0);
            }
        }
        let fit = truncate_to_width(&status_txt, Font::Bold, 7.4, widths[col_idx] - 6.0);
        pdf.text(x + 4.0, ty, &fit, Font::Bold, 7.4, st_col);

        pdf.y = bot;
    }

    if opts.stoich_show_mass_footer && pdf.ensure_space(20.0) {
        let mass_in: f64 = res.rows.iter().filter(|r| !r.is_product).map(|r| r.initial_g).sum();
        let mass_out: f64 = res.rows.iter().map(|r| r.final_g).sum();
        let conserved = mass_in > 0.0 && (mass_out - mass_in).abs() <= (mass_in * 1e-3).max(0.01);
        let foot_h = 18.0;
        let bot = pdf.y - foot_h;
        let bg = if conserved { pdf.pal.green_bg } else { pdf.pal.panel };
        pdf.fill_stroke_rect(pdf.margin_x, bot, pdf.content_w, foot_h, bg, 0.7, pdf.pal.border);
        let summary = match lang {
            Lang::En => format!("Mass in: {mass_in:.2} g   |   Mass out: {mass_out:.2} g   (Yield: {:.1}%)", res.yield_pct),
            Lang::Ro => format!("Masa intrata: {mass_in:.2} g   |   Masa iesita: {mass_out:.2} g   (Randament: {:.1}%)", res.yield_pct),
        };
        pdf.text(pdf.margin_x + 6.0, bot + 5.5, &summary, Font::MonoBold, 8.0, pdf.pal.ink);
        if conserved {
            pdf.text_right(
                pdf.margin_x + pdf.content_w - 6.0,
                bot + 5.5,
                lang.pick("MASS CONSERVED", "MASA CONSERVATA"),
                Font::Bold,
                7.8,
                pdf.pal.green,
            );
        }
        pdf.y = bot - 9.0;
    } else {
        pdf.y -= 8.0;
    }
}

fn draw_theoretical_vs_actual_table(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    grid: bool,
    lang: Lang,
) {
    let cols = [96.0, 44.0, 92.0, 92.0, 92.0, pdf.content_w - 416.0];
    let hdrs = [
        lang.pick("Species (Theoretical vs Actual)", "Specie (Teoretic vs Real)"),
        lang.pick("Side", "Rol"),
        lang.pick("Theor. (100% mol)", "Teor. (100% mol)"),
        lang.pick("Actual Yield mol", "Real Rand. mol"),
        lang.pick("Actual Yield g", "Real Rand. g"),
        lang.pick("Unreacted / Loss g", "Nereactionat / Pierdere g"),
    ];
    draw_generic_table(
        pdf,
        &cols,
        &hdrs,
        &[false, false, true, true, true, true],
        grid,
        res.rows
            .iter()
            .map(|r| {
                let actual_mol = r.delta_mol.abs();
                let loss_g = (r.theoretical_g - actual_mol * r.molar_mass).max(0.0);
                vec![
                    format!("{} ({})", r.formula, r.phase.code()),
                    if r.is_product { "P" } else { "R" }.to_owned(),
                    format!("{:.4}", r.theoretical_mol),
                    format!("{:.4}", actual_mol),
                    format!("{:.3}", actual_mol * r.molar_mass),
                    format!("{:.3}", loss_g),
                ]
            })
            .collect(),
    );
}

fn draw_atom_conservation_table(
    pdf: &mut PdfCanvas,
    eq: &BalancedEquation,
    exp: Option<&ExperimentResult>,
    grid: bool,
    lang: Lang,
) {
    // Accumulate exact atom counts & molar masses per element across LHS and RHS
    let mut lhs_atoms: BTreeMap<String, u64> = BTreeMap::new();
    let mut rhs_atoms: BTreeMap<String, u64> = BTreeMap::new();
    for t in &eq.reactants {
        if let Ok(parsed) = engine::parse_formula(&t.formula) {
            for (sym, cnt) in parsed.atoms {
                *lhs_atoms.entry(sym).or_default() += u64::from(cnt) * t.coeff;
            }
        }
    }
    for t in &eq.products {
        if let Ok(parsed) = engine::parse_formula(&t.formula) {
            for (sym, cnt) in parsed.atoms {
                *rhs_atoms.entry(sym).or_default() += u64::from(cnt) * t.coeff;
            }
        }
    }
    let all_syms: Vec<String> = lhs_atoms
        .keys()
        .chain(rhs_atoms.keys())
        .cloned()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let mut syms = all_syms;
    syms.sort();

    let extent = exp.map(|e| e.actual_extent_mol).filter(|&x| x > 0.0).unwrap_or(1.0);
    let cols = [54.0, 108.0, 62.0, 62.0, 74.0, 74.0, pdf.content_w - 434.0];
    let hdrs = [
        lang.pick("Elem", "Elem"),
        lang.pick("Element Name", "Nume Element"),
        lang.pick("LHS Atoms", "Atomi Stanga"),
        lang.pick("RHS Atoms", "Atomi Dreapta"),
        lang.pick("LHS g/rxn", "g/rxn St."),
        lang.pick("RHS g/rxn", "g/rxn Dr."),
        lang.pick("Audit", "Audit"),
    ];
    let rows = syms
        .into_iter()
        .map(|sym| {
            let l = lhs_atoms.get(&sym).copied().unwrap_or(0);
            let r = rhs_atoms.get(&sym).copied().unwrap_or(0);
            let el = elements::by_symbol(&sym);
            let aw = el.map(|e| e.atomic_mass).unwrap_or(0.0);
            let name = el.map(|e| lang.element_name(e)).unwrap_or(&sym).to_owned();
            let lg = l as f64 * aw * extent;
            let rg = r as f64 * aw * extent;
            let status = if l == r {
                lang.pick("EXACT MATCH", "EGAL EXACT")
            } else {
                lang.pick("MISMATCH", "DIFERIT")
            };
            vec![
                sym,
                name,
                l.to_string(),
                r.to_string(),
                format!("{lg:.4}"),
                format!("{rg:.4}"),
                status.to_owned(),
            ]
        })
        .collect();

    draw_generic_table(
        pdf,
        &cols,
        &hdrs,
        &[false, false, true, true, true, true, false],
        grid,
        rows,
    );
}

fn draw_gas_phase_table(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    temp_c: f64,
    pressure_atm: f64,
    grid: bool,
    lang: Lang,
) {
    let temp_k = (temp_c + 273.15).max(1.0);
    let p_atm = pressure_atm.max(1e-4);
    let gases: Vec<_> = res
        .rows
        .iter()
        .filter(|r| r.phase == Phase::Gas && r.final_mol > 1e-8)
        .collect();
    if gases.is_empty() {
        draw_prose_box(
            pdf,
            lang.pick(
                "No final gas species evolved (n_gas = 0.0000 mol).",
                "Nicio specie gazoasa finala degajata (n_gaz = 0.0000 mol).",
            ),
            None,
        );
        return;
    }
    let total_gas_mol: f64 = gases.iter().map(|g| g.final_mol).sum();
    let cols = [72.0, 68.0, 70.0, 70.0, 66.0, 82.0, pdf.content_w - 428.0];
    let hdrs = [
        lang.pick("Gas Species", "Specie Gaz"),
        "n_final (mol)",
        lang.pick("V(T,P) (L)", "V(T,P) (L)"),
        "V_STP (L)",
        lang.pick("Mole Frac x", "Fractie x"),
        lang.pick("Partial P (kPa)", "P Part. (kPa)"),
        lang.pick("Density (g/L)", "Dens. (g/L)"),
    ];
    let rows = gases
        .into_iter()
        .map(|g| {
            let v_tp = g.final_mol * R_ATM * temp_k / p_atm;
            let v_stp = g.final_mol * R_ATM * 273.15 / 1.0;
            let x_i = if total_gas_mol > 0.0 { g.final_mol / total_gas_mol } else { 0.0 };
            let p_kpa = p_atm * x_i * 101.325;
            let rho = if v_tp > 1e-9 { g.final_g / v_tp } else { 0.0 };
            vec![
                format!("{}(g)", g.formula),
                format!("{:.4}", g.final_mol),
                format!("{v_tp:.3}"),
                format!("{v_stp:.3}"),
                format!("{x_i:.3}"),
                format!("{p_kpa:.2}"),
                format!("{rho:.3}"),
            ]
        })
        .collect();
    draw_generic_table(pdf, &cols, &hdrs, &[false, true, true, true, true, true, true], grid, rows);
}

fn draw_aqueous_speciation_table(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    grid: bool,
    lang: Lang,
) {
    let v_aq = res.aqueous_volume_l;
    if v_aq <= 1e-7 {
        draw_prose_box(
            pdf,
            lang.pick(
                "No aqueous solution volume recorded in reactants or products.",
                "Niciun volum de solutie apoasa inregistrat in reactanti sau produsi.",
            ),
            None,
        );
        return;
    }
    let cols = [88.0, 74.0, 74.0, 74.0, 74.0, pdf.content_w - 384.0];
    let hdrs = [
        lang.pick("Aqueous / Dissolved", "Specie Apoasa"),
        "Init mol",
        "Final mol",
        lang.pick("Init [M] (mol/L)", "Init [M]"),
        lang.pick("Final [M] (mol/L)", "Final [M]"),
        lang.pick("Notes (V_aq ml)", "Observatii"),
    ];
    let rows = res
        .rows
        .iter()
        .filter(|r| r.phase == Phase::Aqueous || r.initial_mol > 0.0 || r.final_mol > 0.0)
        .map(|r| {
            let init_m = if !r.is_product && v_aq > 0.0 && r.phase == Phase::Aqueous {
                format!("{:.4}", r.initial_mol / v_aq)
            } else {
                "—".to_owned()
            };
            let fin_m = if r.phase == Phase::Aqueous && v_aq > 0.0 {
                format!("{:.4}", r.final_mol / v_aq)
            } else {
                "—".to_owned()
            };
            vec![
                format!("{} ({})", r.formula, r.phase.code()),
                format!("{:.4}", r.initial_mol),
                format!("{:.4}", r.final_mol),
                init_m,
                fin_m,
                format!("V(aq) = {:.1} mL", v_aq * 1000.0),
            ]
        })
        .collect();
    draw_generic_table(pdf, &cols, &hdrs, &[false, true, true, true, true, false], grid, rows);
}

// ---------------------------------------------------------------------------
// Vector Diagrams
// ---------------------------------------------------------------------------

fn draw_diagrams_section(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    opts: &ReportOptions,
    lang: Lang,
) {
    let gap = 10.0;
    let box_w = (pdf.content_w - gap) * 0.5;
    let box_h = 148.0;

    if opts.diag_include_both_mol_and_g {
        if pdf.ensure_space(box_h + 10.0) {
            let bot = pdf.y - box_h;
            draw_stoich_bar_chart(pdf, pdf.margin_x, bot, box_w, box_h, res, false, lang);
            draw_stoich_bar_chart(pdf, pdf.margin_x + box_w + gap, bot, box_w, box_h, res, true, lang);
            pdf.y = bot - 10.0;
        }
        if opts.diag_energy_profile && pdf.ensure_space(box_h + 10.0) {
            let bot = pdf.y - box_h;
            draw_energy_profile_chart(pdf, pdf.margin_x, bot, pdf.content_w, box_h, res, lang);
            pdf.y = bot - 10.0;
        }
    } else if opts.diag_energy_profile {
        if pdf.ensure_space(box_h + 10.0) {
            let bot = pdf.y - box_h;
            draw_stoich_bar_chart(pdf, pdf.margin_x, bot, box_w, box_h, res, opts.chart_in_grams, lang);
            draw_energy_profile_chart(pdf, pdf.margin_x + box_w + gap, bot, box_w, box_h, res, lang);
            pdf.y = bot - 10.0;
        }
    } else if pdf.ensure_space(box_h + 10.0) {
        let bot = pdf.y - box_h;
        draw_stoich_bar_chart(pdf, pdf.margin_x, bot, pdf.content_w, box_h, res, opts.chart_in_grams, lang);
        pdf.y = bot - 10.0;
    }

    if opts.diag_element_composition_bars && !pdf.is_capped() {
        draw_element_composition_chart(pdf, res, lang);
    }
    if opts.diag_equivalence_curve && !pdf.is_capped() {
        draw_yield_response_curve(pdf, res, lang);
    }
}

fn draw_stoich_bar_chart(
    pdf: &mut PdfCanvas,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    res: &ExperimentResult,
    in_grams: bool,
    lang: Lang,
) {
    pdf.fill_stroke_rect(x, y, w, h, pdf.pal.white, 0.85, pdf.pal.border);
    let unit = if in_grams { "g" } else { "mol" };
    let title = format!("{} ({unit})", lang.pick("STOICHIOMETRY COMPARISON", "COMPARATIE STOECHIOMETRICA"));
    pdf.text(x + 8.0, y + h - 13.0, &title, Font::Bold, 7.6, pdf.pal.ink);

    let ly = y + h - 23.0;
    let items = [
        (pdf.pal.bar_init, lang.pick("Init", "Init.")),
        (pdf.pal.bar_fin_r, "Final R"),
        (pdf.pal.bar_fin_p, "Final P"),
    ];
    let mut lx = x + 8.0;
    for (col, lbl) in items {
        if pdf.pal.ink_saving {
            pdf.fill_stroke_rect(lx, ly + 0.5, 6.5, 6.5, pdf.pal.white, 1.0, col);
        } else {
            pdf.fill_rect(lx, ly + 0.5, 6.5, 6.5, col);
        }
        pdf.text(lx + 9.0, ly + 0.6, lbl, Font::Bold, 7.0, pdf.pal.muted);
        lx += 17.0 + measure_text(lbl, Font::Bold, 7.0);
    }

    let plot_x0 = x + 34.0;
    let plot_x1 = x + w - 10.0;
    let plot_y0 = y + 24.0;
    let plot_y1 = y + h - 32.0;
    let plot_w = plot_x1 - plot_x0;
    let plot_h = plot_y1 - plot_y0;

    let max_val = res
        .rows
        .iter()
        .map(|r| if in_grams { r.initial_g.max(r.final_g) } else { r.initial_mol.max(r.final_mol) })
        .fold(0.0_f64, f64::max);

    if max_val <= 1e-12 || res.rows.is_empty() {
        pdf.text_center(
            x + w * 0.5,
            y + h * 0.48,
            lang.pick("No reactant amounts entered", "Nu au fost introduse cantitati"),
            Font::Italic,
            8.0,
            pdf.pal.light_txt,
        );
        return;
    }

    let nice_max = nice_ceil(max_val);
    for step in 0..=4 {
        let frac = step as f64 / 4.0;
        let gy = plot_y0 + frac * plot_h;
        pdf.hline(plot_x0, plot_x1, gy, 0.45, pdf.pal.rule);
        let tick_val = nice_max * frac;
        let lbl = if nice_max >= 10.0 {
            format!("{tick_val:.0}")
        } else if nice_max >= 1.0 {
            format!("{tick_val:.1}")
        } else {
            format!("{tick_val:.2}")
        };
        pdf.text_right(plot_x0 - 3.5, gy - 2.2, &lbl, Font::MonoBold, 6.6, pdf.pal.muted);
    }
    pdf.line(plot_x0, plot_y0, plot_x0, plot_y1, 0.9, pdf.pal.ink);
    pdf.line(plot_x0, plot_y0, plot_x1, plot_y0, 0.9, pdf.pal.ink);

    let n = res.rows.len().min(8);
    let slot_w = plot_w / n as f64;
    let bar_w = (slot_w * 0.30).clamp(4.0, 15.0);

    let draw_bar = |pdf: &mut PdfCanvas, bx: f64, bh: f64, col: Rgb| {
        if bh <= 0.3 {
            return;
        }
        if pdf.pal.ink_saving {
            pdf.fill_stroke_rect(bx, plot_y0, bar_w, bh, pdf.pal.white, 1.15, col);
        } else {
            pdf.fill_stroke_rect(bx, plot_y0, bar_w, bh, col, 0.35, pdf.pal.ink);
        }
    };

    for (i, row) in res.rows.iter().take(n).enumerate() {
        let cx = plot_x0 + (i as f64 + 0.5) * slot_w;
        let (init_v, fin_v) = if in_grams { (row.initial_g, row.final_g) } else { (row.initial_mol, row.final_mol) };
        if !row.is_product {
            let h1 = (init_v / nice_max).clamp(0.0, 1.0) * plot_h;
            let h2 = (fin_v / nice_max).clamp(0.0, 1.0) * plot_h;
            draw_bar(pdf, cx - bar_w - 0.8, h1, pdf.pal.bar_init);
            draw_bar(pdf, cx + 0.8, h2, pdf.pal.bar_fin_r);
        } else {
            let h2 = (fin_v / nice_max).clamp(0.0, 1.0) * plot_h;
            draw_bar(pdf, cx - bar_w * 0.5, h2, pdf.pal.bar_fin_p);
        }
        let short_f = truncate_to_width(&row.formula, Font::Bold, 6.8, slot_w - 2.0);
        pdf.text_center(cx, plot_y0 - 11.0, &short_f, Font::Bold, 6.8, pdf.pal.ink);
    }
}

fn draw_energy_profile_chart(
    pdf: &mut PdfCanvas,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    res: &ExperimentResult,
    lang: Lang,
) {
    pdf.fill_stroke_rect(x, y, w, h, pdf.pal.white, 0.85, pdf.pal.border);
    pdf.text(
        x + 8.0,
        y + h - 13.0,
        lang.pick("REACTION ENERGY COORDINATE", "DIAGRAMA ENERGETICA"),
        Font::Bold,
        7.6,
        pdf.pal.ink,
    );

    let Some(dh) = res.dh_kj_mol else {
        pdf.text_center(
            x + w * 0.5,
            y + h * 0.48,
            lang.pick("Enthalpy data unavailable", "Date entalpie indisponibile"),
            Font::Italic,
            8.0,
            pdf.pal.light_txt,
        );
        return;
    };

    let (tag, col) = if dh < -0.05 {
        (lang.pick("EXOTHERMIC", "EXOTERMA"), pdf.pal.exo)
    } else if dh > 0.05 {
        (lang.pick("ENDOTHERMIC", "ENDOTERMA"), pdf.pal.endo)
    } else {
        (lang.pick("ATHERMAL", "ATERMA"), pdf.pal.muted)
    };
    pdf.text_right(x + w - 8.0, y + h - 13.0, tag, Font::Bold, 7.4, col);

    let x0 = x + 22.0;
    let x1 = x + w - 12.0;
    let y0 = y + 22.0;
    let y1 = y + h - 26.0;
    let pw = x1 - x0;
    let ph = y1 - y0;

    pdf.line(x0, y0, x0, y1, 0.9, pdf.pal.ink);
    pdf.line(x0, y0, x1, y0, 0.9, pdf.pal.ink);
    pdf.text(x0 - 11.0, y1 - 6.0, "H", Font::Bold, 7.8, pdf.pal.ink);
    pdf.text_center(
        x0 + pw * 0.5,
        y0 - 12.0,
        lang.pick("Reaction coordinate ->", "Coordonata de reactie ->"),
        Font::Regular,
        7.2,
        pdf.pal.muted,
    );

    let (y_r, y_p) = if dh < -0.05 {
        (y0 + ph * 0.62, y0 + ph * 0.24)
    } else if dh > 0.05 {
        (y0 + ph * 0.24, y0 + ph * 0.62)
    } else {
        (y0 + ph * 0.44, y0 + ph * 0.44)
    };
    let y_peak = y_r.max(y_p) + ph * 0.28;
    let rx_end = x0 + pw * 0.26;
    let px_start = x0 + pw * 0.72;
    let peak_x = x0 + pw * 0.49;

    pdf.dashed_line(rx_end, y_r, px_start, y_r, 0.6, pdf.pal.border);

    let _ = writeln!(
        pdf.cur,
        "q 2.0 w 1 J {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} l S Q",
        col.0,
        col.1,
        col.2,
        x0 + 8.0,
        y_r,
        rx_end,
        y_r,
        rx_end + pw * 0.11,
        y_r,
        peak_x - pw * 0.09,
        y_peak,
        peak_x,
        y_peak,
        peak_x + pw * 0.09,
        y_peak,
        px_start - pw * 0.11,
        y_p,
        px_start,
        y_p,
        x1 - 6.0,
        y_p
    );

    pdf.text(x0 + 9.0, y_r - 10.5, lang.pick("Reactants", "Reactanti"), Font::Bold, 7.4, pdf.pal.ink);
    pdf.text_right(x1 - 7.0, y_p - 10.5, lang.pick("Products", "Produsi"), Font::Bold, 7.4, pdf.pal.ink);
    pdf.text_center(peak_x, y_peak + 3.5, "Ea", Font::Bold, 7.4, pdf.pal.muted);

    if (y_r - y_p).abs() > 4.0 {
        let ax = x0 + pw * 0.67;
        pdf.line(ax, y_r, ax, y_p, 1.1, col);
        let dir = if y_p < y_r { 1.0 } else { -1.0 };
        pdf.line(ax, y_p, ax - 2.6, y_p + 4.0 * dir, 1.1, col);
        pdf.line(ax, y_p, ax + 2.6, y_p + 4.0 * dir, 1.1, col);
        let mid_y = (y_r + y_p) * 0.5;
        let dx = pdf.draw_delta_glyph(ax + 5.0, mid_y + 1.5, 7.4, col);
        pdf.text(dx, mid_y + 1.5, &format!("H° = {dh:+.1} kJ/mol"), Font::Bold, 7.5, col);
        if let Some(q) = res.total_heat_kj {
            pdf.text(ax + 5.0, mid_y - 8.5, &format!("q = {q:+.2} kJ"), Font::MonoBold, 7.2, pdf.pal.muted);
        }
    }
}

fn draw_element_composition_chart(pdf: &mut PdfCanvas, res: &ExperimentResult, lang: Lang) {
    let n = res.rows.len().min(6);
    if n == 0 {
        return;
    }
    let h = 28.0 + n as f64 * 17.5 + 8.0;
    if !pdf.ensure_space(h + 8.0) {
        return;
    }
    let bot = pdf.y - h;
    pdf.fill_stroke_rect(pdf.margin_x, bot, pdf.content_w, h, pdf.pal.white, 0.85, pdf.pal.border);
    pdf.text(
        pdf.margin_x + 8.0,
        pdf.y - 12.0,
        lang.pick("ELEMENTAL MASS % BREAKDOWN PER PARTICIPANT", "COMPOZITIE PROCENTUALA DE MASA PE ELEMENTE"),
        Font::Bold,
        7.8,
        pdf.pal.ink,
    );

    let bar_palette: &[Rgb] = if pdf.pal.monochrome_bw {
        &[(0.10, 0.10, 0.10), (0.35, 0.35, 0.35), (0.58, 0.58, 0.58), (0.78, 0.78, 0.78), (0.22, 0.22, 0.22)]
    } else {
        &[(0.04, 0.27, 0.65), (0.04, 0.45, 0.38), (0.68, 0.28, 0.04), (0.42, 0.15, 0.62), (0.15, 0.50, 0.18)]
    };

    let mut cy = pdf.y - 29.0;
    let bar_x = pdf.margin_x + 76.0;
    let bar_total_w = pdf.content_w - 86.0;

    for row in res.rows.iter().take(n) {
        pdf.text(
            pdf.margin_x + 8.0,
            cy + 2.5,
            &truncate_to_width(&row.formula, Font::Bold, 8.0, 64.0),
            Font::Bold,
            8.0,
            pdf.pal.ink,
        );
        if let Ok(parsed) = engine::parse_formula(&row.formula) {
            let mut sx = bar_x;
            for (ei, frac) in parsed.fractions.iter().enumerate() {
                let sw = (frac.percent / 100.0) * bar_total_w;
                if sw > 0.8 {
                    let col = bar_palette[ei % bar_palette.len()];
                    if pdf.pal.ink_saving {
                        pdf.fill_stroke_rect(sx, cy, sw, 11.5, pdf.pal.white, 0.9, col);
                    } else {
                        pdf.fill_stroke_rect(sx, cy, sw, 11.5, col, 0.4, pdf.pal.ink);
                    }
                    if sw > 28.0 {
                        let lbl = format!("{} {:.0}%", frac.symbol, frac.percent);
                        pdf.text_center(sx + sw * 0.5, cy + 3.0, &lbl, Font::Bold, 6.4, pdf.pal.thead_fg);
                    }
                }
                sx += sw;
            }
        }
        cy -= 17.5;
    }
    pdf.y = bot - 8.0;
}

fn draw_yield_response_curve(pdf: &mut PdfCanvas, res: &ExperimentResult, lang: Lang) {
    let h = 132.0;
    if !pdf.ensure_space(h + 8.0) {
        return;
    }
    let bot = pdf.y - h;
    pdf.fill_stroke_rect(pdf.margin_x, bot, pdf.content_w, h, pdf.pal.white, 0.85, pdf.pal.border);
    pdf.text(
        pdf.margin_x + 8.0,
        bot + h - 13.0,
        lang.pick("PRODUCT YIELD & HEAT OUTPUT VS REACTION YIELD %", "RANDAMENT PRODUSI SI CALDURA IN FUNCTIE DE RANDAMENT %"),
        Font::Bold,
        7.8,
        pdf.pal.ink,
    );

    let prod_mass_100: f64 = res
        .rows
        .iter()
        .filter(|r| r.is_product)
        .map(|r| r.theoretical_g)
        .sum();
    if prod_mass_100 <= 1e-9 {
        pdf.text_center(
            pdf.margin_x + pdf.content_w * 0.5,
            bot + h * 0.48,
            lang.pick("No product mass to plot", "Nicio masa de produs pentru grafic"),
            Font::Italic,
            8.0,
            pdf.pal.light_txt,
        );
        pdf.y = bot - 8.0;
        return;
    }

    let x0 = pdf.margin_x + 42.0;
    let x1 = pdf.margin_x + pdf.content_w - 22.0;
    let y0 = bot + 22.0;
    let y1 = bot + h - 24.0;
    let pw = x1 - x0;
    let ph = y1 - y0;

    let nice_m = nice_ceil(prod_mass_100);
    for s in 0..=4 {
        let f = s as f64 / 4.0;
        let gy = y0 + f * ph;
        pdf.hline(x0, x1, gy, 0.4, pdf.pal.rule);
        pdf.text_right(x0 - 4.0, gy - 2.2, &format!("{:.1}g", nice_m * f), Font::Mono, 6.6, pdf.pal.muted);
    }
    for pct in [0, 25, 50, 75, 100] {
        let tx = x0 + (pct as f64 / 100.0) * pw;
        pdf.text_center(tx, y0 - 11.0, &format!("{pct}%"), Font::Mono, 6.8, pdf.pal.muted);
    }
    pdf.line(x0, y0, x0, y1, 0.9, pdf.pal.ink);
    pdf.line(x0, y0, x1, y0, 0.9, pdf.pal.ink);

    // Line: 0% -> 100% theoretical product mass
    let y_top = y0 + (prod_mass_100 / nice_m).clamp(0.0, 1.0) * ph;
    pdf.line(x0, y0, x1, y_top, 1.5, pdf.pal.blue);
    // Marker at active experiment yield + cleanly placed header annotation
    let cur_f = (res.yield_pct / 100.0).clamp(0.0, 1.0);
    let mx = x0 + cur_f * pw;
    let my = y0 + cur_f * (y_top - y0);
    pdf.dashed_line(mx, y0, mx, my, 0.7, pdf.pal.exo);
    pdf.fill_stroke_rect(mx - 2.5, my - 2.5, 5.0, 5.0, pdf.pal.exo, 0.6, pdf.pal.ink);
    pdf.text_right(
        pdf.margin_x + pdf.content_w - 8.0,
        bot + h - 13.0,
        &format!("Active: {:.2} g ({:.0}%)", prod_mass_100 * cur_f, res.yield_pct),
        Font::Bold,
        7.5,
        pdf.pal.exo,
    );

    pdf.y = bot - 8.0;
}

// ---------------------------------------------------------------------------
// Parametric Analytical Sweeps (clean paginated tables, capped at MAX_REPORT_PAGES)
// ---------------------------------------------------------------------------

fn draw_yield_sweep_table(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    steps: usize,
    grid: bool,
    lang: Lang,
) {
    let total_p100: f64 = res.rows.iter().filter(|r| r.is_product).map(|r| r.theoretical_g).sum();
    let gas_p100 = if res.yield_pct > 1e-6 {
        res.total_gas_produced_l * (100.0 / res.yield_pct)
    } else {
        res.total_gas_produced_l
    };
    let heat_p100 = res.dh_kj_mol.map(|dh| dh * res.extent_mol);

    let cols = [60.0, 78.0, 92.0, 92.0, 92.0, pdf.content_w - 414.0];
    let hdrs = [
        lang.pick("Yield %", "Rand. %"),
        lang.pick("Extent xi", "Avans. xi"),
        lang.pick("Products (g)", "Produsi (g)"),
        lang.pick("Gas Evolved (L)", "Gaz (L)"),
        lang.pick("Heat q (kJ)", "Caldura q (kJ)"),
        lang.pick("Heat q (kcal)", "Caldura (kcal)"),
    ];
    let rows = (1..=steps)
        .map(|i| {
            let y_pct = (i as f64 / steps as f64) * 100.0;
            let f = y_pct / 100.0;
            let xi = res.extent_mol * f;
            let m = total_p100 * f;
            let g = gas_p100 * f;
            let (q_kj_s, q_kcal_s) = match heat_p100 {
                Some(q) => (format!("{:+.3}", q * f), format!("{:+.3}", (q * f) / 4.184)),
                None => ("—".to_owned(), "—".to_owned()),
            };
            vec![
                format!("{y_pct:.1}%"),
                format!("{xi:.4}"),
                format!("{m:.3}"),
                format!("{g:.3}"),
                q_kj_s,
                q_kcal_s,
            ]
        })
        .collect();
    draw_generic_table(pdf, &cols, &hdrs, &[true, true, true, true, true, true], grid, rows);
}

fn draw_temp_sweep_table(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    pressure_atm: f64,
    steps: usize,
    grid: bool,
    lang: Lang,
) {
    let gas_mol: f64 = res
        .rows
        .iter()
        .filter(|r| r.phase == Phase::Gas)
        .map(|r| r.final_mol)
        .sum();
    let gas_g: f64 = res
        .rows
        .iter()
        .filter(|r| r.phase == Phase::Gas)
        .map(|r| r.final_g)
        .sum();
    let p = pressure_atm.max(1e-4);

    let cols = [62.0, 68.0, 86.0, 86.0, 98.0, pdf.content_w - 400.0];
    let hdrs = [
        "T (°C)",
        "T (K)",
        lang.pick("Gas Vol (L)", "Vol Gaz (L)"),
        lang.pick("Gas rho (g/L)", "Dens. (g/L)"),
        lang.pick("Est dG(T) kJ/mol", "dG(T) kJ/mol"),
        lang.pick("Regime", "Regim"),
    ];
    let rows = (0..steps)
        .map(|i| {
            let t_c = (i as f64 / (steps - 1).max(1) as f64) * 250.0;
            let t_k = t_c + 273.15;
            let vol = gas_mol * R_ATM * t_k / p;
            let rho = if vol > 1e-9 { gas_g / vol } else { 0.0 };
            let (dg_txt, reg) = match (res.dh_kj_mol, res.ds_j_mol_k) {
                (Some(dh), Some(ds)) => {
                    let dg = dh - t_k * (ds / 1000.0);
                    let r = if dg < -0.1 {
                        lang.pick("Spontaneous", "Spontana")
                    } else if dg > 0.1 {
                        lang.pick("Non-spont.", "Nespontana")
                    } else {
                        lang.pick("Equilibrium", "Echilibru")
                    };
                    (format!("{dg:+.2}"), r.to_owned())
                }
                (Some(dh), None) => (format!("~{dh:+.1}"), lang.pick("Fixed dH° ref", "Ref dH° fixa").to_owned()),
                _ => ("—".to_owned(), "—".to_owned()),
            };
            vec![
                format!("{t_c:.1}"),
                format!("{t_k:.2}"),
                format!("{vol:.3}"),
                format!("{rho:.3}"),
                dg_txt,
                reg,
            ]
        })
        .collect();
    draw_generic_table(pdf, &cols, &hdrs, &[true, true, true, true, true, false], grid, rows);
}

fn draw_pressure_sweep_table(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    temp_c: f64,
    steps: usize,
    grid: bool,
    lang: Lang,
) {
    let gas_mol: f64 = res
        .rows
        .iter()
        .filter(|r| r.phase == Phase::Gas)
        .map(|r| r.final_mol)
        .sum();
    let gas_g: f64 = res
        .rows
        .iter()
        .filter(|r| r.phase == Phase::Gas)
        .map(|r| r.final_g)
        .sum();
    let t_k = (temp_c + 273.15).max(1.0);

    let cols = [68.0, 74.0, 72.0, 82.0, 92.0, pdf.content_w - 388.0];
    let hdrs = [
        "P (atm)",
        "P (kPa)",
        "P (bar)",
        "P (mmHg)",
        lang.pick("Gas Vol (L)", "Vol Gaz (L)"),
        lang.pick("Gas rho (g/L)", "Dens. (g/L)"),
    ];
    let rows = (0..steps)
        .map(|i| {
            let p_atm = 0.25 + (i as f64 / (steps - 1).max(1) as f64) * 9.75;
            let vol = gas_mol * R_ATM * t_k / p_atm;
            let rho = if vol > 1e-9 { gas_g / vol } else { 0.0 };
            vec![
                format!("{p_atm:.2}"),
                format!("{:.1}", p_atm * 101.325),
                format!("{:.2}", p_atm * 1.01325),
                format!("{:.0}", p_atm * 760.0),
                format!("{vol:.3}"),
                format!("{rho:.3}"),
            ]
        })
        .collect();
    draw_generic_table(pdf, &cols, &hdrs, &[true, true, true, true, true, true], grid, rows);
}

fn draw_equivalence_sweep_table(
    pdf: &mut PdfCanvas,
    input: &ReportInput<'_>,
    steps: usize,
    grid: bool,
) {
    let lang = input.lang;
    // Vary the primary / limiting reactant (index 0 or matched limiting species) from 0.1x to 2.0x
    let target_idx = input
        .experiment
        .and_then(|e| e.limiting_formulas.first())
        .and_then(|lf| input.inputs.iter().position(|inp| inp.formula == *lf))
        .unwrap_or(0);
    let target_name = input
        .inputs
        .get(target_idx)
        .map(|i| i.formula.as_str())
        .unwrap_or("R1");

    let cols = [60.0, 74.0, 82.0, 84.0, 74.0, pdf.content_w - 374.0];
    let hdrs = [
        lang.pick("Scale (x)", "Factor (x)"),
        &format!("{target_name} amt"),
        lang.pick("Limiting", "Limitant"),
        lang.pick("Extent xi", "Avans. xi"),
        lang.pick("Heat q (kJ)", "Caldura (kJ)"),
        lang.pick("Gas (L) / pH", "Gaz (L) / pH"),
    ];
    let mut rows = Vec::with_capacity(steps);
    for i in 0..steps {
        let mult = 0.1 + (i as f64 / (steps - 1).max(1) as f64) * 1.9;
        let mut cloned_inputs = input.inputs.to_vec();
        if let Some(inp) = cloned_inputs.get_mut(target_idx) {
            inp.amount *= mult;
        }
        let amt_str = cloned_inputs
            .get(target_idx)
            .map(|inp| format!("{:.2} {}", inp.amount, inp.unit.label()))
            .unwrap_or_default();
        let res = engine::calculate_experiment(&ExperimentRequest {
            balanced: input.balanced.clone(),
            inputs: cloned_inputs,
            temp_c: input.temp_c,
            pressure_atm: input.pressure_atm,
            yield_pct: input.yield_pct,
            fallback_dh_kj_mol: input.experiment.and_then(|e| e.dh_kj_mol),
        });
        let lim = if res.limiting_formulas.is_empty() {
            "—".to_owned()
        } else {
            res.limiting_formulas.join(",")
        };
        let q_s = res
            .total_heat_kj
            .map(|q| format!("{q:+.2}"))
            .unwrap_or_else(|| "—".to_owned());
        let gp = if let Some(ph) = res.est_final_ph {
            format!("{:.2}L | pH {:.2}", res.total_gas_produced_l, ph)
        } else {
            format!("{:.2} L", res.total_gas_produced_l)
        };
        rows.push(vec![
            format!("{mult:.2}x"),
            amt_str,
            lim,
            format!("{:.4}", res.actual_extent_mol),
            q_s,
            gp,
        ]);
    }
    draw_generic_table(pdf, &cols, &hdrs, &[true, true, false, true, true, false], grid, rows);
}

fn draw_scale_sweep_table(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    steps: usize,
    grid: bool,
    lang: Lang,
) {
    let mass_r: f64 = res.rows.iter().filter(|r| !r.is_product).map(|r| r.initial_g).sum();
    let mass_p: f64 = res.rows.iter().filter(|r| r.is_product).map(|r| r.final_g).sum();
    let cols = [68.0, 88.0, 88.0, 86.0, 92.0, pdf.content_w - 422.0];
    let hdrs = [
        lang.pick("Batch Scale", "Factor Scara"),
        lang.pick("Reactant In (g)", "Reactanti (g)"),
        lang.pick("Product Out (g)", "Produsi (g)"),
        lang.pick("Gas Load (L)", "Vol Gaz (L)"),
        lang.pick("Heat Duty (kJ)", "Sarcina (kJ)"),
        lang.pick("Heat Duty (kcal)", "Sarcina (kcal)"),
    ];
    let rows = (0..steps)
        .map(|i| {
            let log_scale = (i as f64 / (steps - 1).max(1) as f64) * 3.0 - 1.0; // 0.1x to 100x
            let f = 10_f64.powf(log_scale);
            let q_s = res
                .total_heat_kj
                .map(|q| format!("{:+.2}", q * f))
                .unwrap_or_else(|| "—".to_owned());
            let kcal_s = res
                .total_heat_kj
                .map(|q| format!("{:+.2}", (q * f) / 4.184))
                .unwrap_or_else(|| "—".to_owned());
            vec![
                format!("{f:.2}x"),
                format!("{:.2}", mass_r * f),
                format!("{:.2}", mass_p * f),
                format!("{:.2}", res.total_gas_produced_l * f),
                q_s,
                kcal_s,
            ]
        })
        .collect();
    draw_generic_table(pdf, &cols, &hdrs, &[true, true, true, true, true, true], grid, rows);
}

// ---------------------------------------------------------------------------
// Elemental Breakdown, Full IUPAC Element Dossiers & Substance Dossiers
// ---------------------------------------------------------------------------

fn draw_formula_composition_tables(
    pdf: &mut PdfCanvas,
    eq: &BalancedEquation,
    grid: bool,
    lang: Lang,
) {
    let mut seen = HashSet::new();
    for t in eq.reactants.iter().chain(eq.products.iter()) {
        if pdf.is_capped() {
            return;
        }
        if !seen.insert(t.canonical.clone()) {
            continue;
        }
        if let Ok(parsed) = engine::parse_formula(&t.formula) {
            if pdf.ensure_space(44.0) {
                pdf.text(
                    pdf.margin_x,
                    pdf.y - 10.0,
                    &format!("{} ({})  —  M = {:.4} g/mol", t.formula, t.phase.code(), parsed.molar_mass),
                    Font::Bold,
                    8.6,
                    pdf.pal.blue,
                );
                pdf.y -= 15.0;
                let cols = [54.0, 128.0, 72.0, 96.0, pdf.content_w - 350.0];
                let hdrs = [
                    lang.pick("Symbol", "Simbol"),
                    lang.pick("Element", "Element"),
                    lang.pick("Atoms", "Atomi"),
                    lang.pick("Mass Contrib. (g/mol)", "Masa (g/mol)"),
                    lang.pick("Mass %", "% Masa"),
                ];
                let rows = parsed
                    .fractions
                    .iter()
                    .map(|f| {
                        let nm = elements::by_symbol(&f.symbol)
                            .map(|e| lang.element_name(e))
                            .unwrap_or(&f.name);
                        vec![
                            f.symbol.clone(),
                            nm.to_owned(),
                            f.count.to_string(),
                            format!("{:.4}", f.mass),
                            format!("{:.2}%", f.percent),
                        ]
                    })
                    .collect();
                draw_generic_table(pdf, &cols, &hdrs, &[false, false, true, true, true], grid, rows);
            }
        }
    }
}

fn draw_element_dossiers(pdf: &mut PdfCanvas, eq: &BalancedEquation, lang: Lang) {
    let mut syms_set = HashSet::new();
    let mut el_nums = Vec::new();
    for t in eq.reactants.iter().chain(eq.products.iter()) {
        if let Ok(parsed) = engine::parse_formula(&t.formula) {
            for sym in parsed.atoms.keys() {
                if syms_set.insert(sym.clone()) {
                    if let Some(el) = elements::by_symbol(sym) {
                        el_nums.push(el.number);
                    }
                }
            }
        }
    }
    el_nums.sort_unstable();

    for z in el_nums {
        if pdf.is_capped() {
            return;
        }
        let Some(el) = elements::by_number(z) else { continue; };
        let summary_txt = lang.element_summary(el);
        let summary_lines = wrap_text(summary_txt, Font::Regular, 8.1, pdf.content_w - 16.0);
        let box_h = 68.0 + summary_lines.len().min(4) as f64 * 10.6;
        if !pdf.ensure_space(box_h + 8.0) {
            return;
        }

        let bot = pdf.y - box_h;
        pdf.fill_stroke_rect(pdf.margin_x, bot, pdf.content_w, box_h, pdf.pal.panel, 0.8, pdf.pal.border);
        if pdf.pal.ink_saving {
            pdf.hline(pdf.margin_x, pdf.margin_x + pdf.content_w, pdf.y - 19.0, 0.8, pdf.pal.border);
        } else {
            pdf.fill_rect(pdf.margin_x, pdf.y - 19.0, pdf.content_w, 19.0, pdf.pal.thead);
        }
        let head_l = format!(
            "Z = {}  |  {} — {}  ({})",
            el.number,
            el.symbol,
            lang.element_name(el),
            lang.element_cat(el.category)
        );
        pdf.text(pdf.margin_x + 8.0, pdf.y - 13.0, &head_l, Font::Bold, 8.6, pdf.pal.thead_fg);
        pdf.text_right(
            pdf.margin_x + pdf.content_w - 8.0,
            pdf.y - 13.0,
            &format!("{:.4} u  |  Block {}", el.atomic_mass, el.block),
            Font::MonoBold,
            8.0,
            pdf.pal.thead_fg,
        );

        let r1 = format!(
            "{}: G={}/P={}  |  e-: {}  |  EN: {}  |  r: {} pm  |  IE1: {} kJ/mol",
            lang.pick("Structure", "Structura"),
            el.group.map(|g| g.to_string()).unwrap_or_else(|| "f-block".to_owned()),
            el.period,
            el.electron_config,
            el.electronegativity.map(|v| format!("{v:.2}")).unwrap_or_else(|| "—".to_owned()),
            el.atomic_radius_pm.map(|v| v.to_string()).unwrap_or_else(|| "—".to_owned()),
            el.ionization_kj.map(|v| format!("{v:.1}")).unwrap_or_else(|| "—".to_owned()),
        );
        let r2 = format!(
            "{}: {}  |  mp: {} K  |  bp: {} K  |  rho: {} g/cm3  |  Ox: {}",
            lang.pick("STP", "CNTP"),
            lang.phase(el.phase_stp),
            el.melting_k.map(|v| format!("{v:.1}")).unwrap_or_else(|| "—".to_owned()),
            el.boiling_k.map(|v| format!("{v:.1}")).unwrap_or_else(|| "—".to_owned()),
            el.density.map(|v| format!("{v:.3}")).unwrap_or_else(|| "—".to_owned()),
            el.oxidation_states
        );
        let r3 = format!("{}: {}", lang.pick("Discovery", "Descoperire"), lang.discovery(el.discovery));

        let mut cy = pdf.y - 31.0;
        pdf.text(pdf.margin_x + 8.0, cy, &truncate_to_width(&r1, Font::Mono, 7.6, pdf.content_w - 16.0), Font::Mono, 7.6, pdf.pal.ink);
        cy -= 11.5;
        pdf.text(pdf.margin_x + 8.0, cy, &truncate_to_width(&r2, Font::Mono, 7.6, pdf.content_w - 16.0), Font::Mono, 7.6, pdf.pal.muted);
        cy -= 11.5;
        pdf.text(pdf.margin_x + 8.0, cy, &truncate_to_width(&r3, Font::Italic, 7.8, pdf.content_w - 16.0), Font::Italic, 7.8, pdf.pal.light_txt);
        cy -= 12.0;
        for l in summary_lines.iter().take(4) {
            pdf.text(pdf.margin_x + 8.0, cy, l, Font::Regular, 8.1, pdf.pal.ink);
            cy -= 10.6;
        }
        pdf.y = bot - 8.0;
    }
}

fn draw_hazards_table(pdf: &mut PdfCanvas, eq: &BalancedEquation, grid: bool, lang: Lang) {
    let mut seen = HashSet::new();
    let mut species: Vec<(&str, Phase, f64)> = Vec::new();
    for t in eq.reactants.iter().chain(eq.products.iter()) {
        if seen.insert(t.canonical.clone()) {
            species.push((&t.formula, t.phase, t.molar_mass));
        }
    }

    let cols = [66.0, 128.0, 52.0, 96.0, pdf.content_w - 342.0];
    let headers = [
        lang.pick("Formula", "Formula"),
        lang.pick("Substance", "Substanta"),
        "M (g/mol)",
        lang.pick("Acid/Base & Sol.", "Acid/Baza & Sol."),
        lang.pick("Hazards / Handling", "Pericole / Manipulare"),
    ];

    let hdr_h = 17.0;
    let draw_hdr = |pdf: &mut PdfCanvas| {
        let bot = pdf.y - hdr_h;
        pdf.draw_table_header_bg(bot, hdr_h);
        let mut x = pdf.margin_x;
        for (i, &w) in cols.iter().enumerate() {
            if i == 2 {
                pdf.text_right(x + w - 4.0, bot + 5.2, headers[i], Font::Bold, 7.5, pdf.pal.thead_fg);
            } else {
                pdf.text(x + 4.0, bot + 5.2, headers[i], Font::Bold, 7.5, pdf.pal.thead_fg);
            }
            x += w;
        }
        pdf.y = bot;
    };

    if !pdf.ensure_space(hdr_h + 36.0) {
        return;
    }
    draw_hdr(pdf);

    for (idx, &(formula, phase, mm)) in species.iter().enumerate() {
        let sub = substances::best_by_formula(formula, Some(phase))
            .or_else(|| substances::best_by_formula(formula, None));
        let (name, ab_sol, hazard_txt) = if let Some(ref s) = sub {
            let name = lang.substance_name(s).to_owned();
            let ab = lang.acid_base(s.acid_base);
            let sol = lang.solubility(s.solubility);
            let ab_sol = format!("{ab} · {sol}");
            let haz = if s.hazards.trim().is_empty() {
                lang.pick("Standard lab precautions", "Precautii standard de laborator").to_owned()
            } else {
                lang.hazards(&s.hazards)
            };
            (name, ab_sol, haz)
        } else {
            (
                formula.to_owned(),
                lang.phase(phase).to_owned(),
                lang.pick("Verify SDS before handling", "Verifica FDS inainte de utilizare").to_owned(),
            )
        };

        let haz_lines = wrap_text(&hazard_txt, Font::Regular, 7.6, cols[4] - 8.0);
        let name_lines = wrap_text(&name, Font::Regular, 7.8, cols[1] - 8.0);
        let ab_lines = wrap_text(&ab_sol, Font::Regular, 7.5, cols[3] - 8.0);
        let max_lines = haz_lines.len().max(name_lines.len()).max(ab_lines.len()).min(3);
        let row_h = (max_lines as f64 * 10.4 + 7.0).max(16.5);

        if pdf.y - row_h < FLOOR_Y {
            if !pdf.new_page() {
                return;
            }
            draw_hdr(pdf);
        }
        let bot = pdf.y - row_h;
        if idx % 2 == 1 {
            pdf.draw_zebra_row_bg(bot, row_h);
        }
        pdf.hline(pdf.margin_x, pdf.margin_x + pdf.content_w, bot, 0.45, pdf.pal.rule);
        if grid {
            let mut gx = pdf.margin_x;
            pdf.vline(gx, bot, pdf.y, 0.4, pdf.pal.rule);
            for &w in &cols {
                gx += w;
                pdf.vline(gx, bot, pdf.y, 0.4, pdf.pal.rule);
            }
        }

        let top_text_y = pdf.y - 11.2;
        let mut x = pdf.margin_x;
        let ink = pdf.pal.ink;
        let fsize = if measure_formula(formula, Some(phase), Font::Bold, 8.2) > cols[0] - 6.0 { 7.0 } else { 8.2 };
        pdf.draw_formula(x + 4.0, top_text_y, formula, Some(phase), Font::Bold, fsize, ink);
        x += cols[0];

        for (li, l) in name_lines.iter().take(3).enumerate() {
            pdf.text(x + 4.0, top_text_y - li as f64 * 10.4, l, Font::Regular, 7.8, ink);
        }
        x += cols[1];

        pdf.text_right(x + cols[2] - 4.0, top_text_y, &format!("{mm:.2}"), Font::Mono, 7.7, pdf.pal.muted);
        x += cols[2];

        for (li, l) in ab_lines.iter().take(3).enumerate() {
            pdf.text(x + 4.0, top_text_y - li as f64 * 10.4, l, Font::Regular, 7.5, pdf.pal.muted);
        }
        x += cols[3];

        let haz_col = if sub.is_some_and(|s| !s.hazards.trim().is_empty()) {
            pdf.pal.amber
        } else {
            pdf.pal.muted
        };
        for (li, l) in haz_lines.iter().take(3).enumerate() {
            pdf.text(x + 4.0, top_text_y - li as f64 * 10.4, l, Font::Bold, 7.6, haz_col);
        }

        pdf.y = bot;
    }
    pdf.y -= 9.0;
}

fn draw_substance_dossiers(pdf: &mut PdfCanvas, eq: &BalancedEquation, lang: Lang) {
    let mut seen = HashSet::new();
    for t in eq.reactants.iter().chain(eq.products.iter()) {
        if pdf.is_capped() {
            return;
        }
        if !seen.insert(t.canonical.clone()) {
            continue;
        }
        let Some(s) = substances::best_by_formula(&t.formula, Some(t.phase))
            .or_else(|| substances::best_by_formula(&t.formula, None))
        else {
            continue;
        };
        let notes = lang.substance_notes(&s);
        let note_lines = if notes.trim().is_empty() {
            Vec::new()
        } else {
            wrap_text(notes, Font::Regular, 8.0, pdf.content_w - 16.0)
        };
        let aliases = lang.substance_aliases(&s);
        let card_h = 62.0 + note_lines.len().min(4) as f64 * 10.4;
        if !pdf.ensure_space(card_h + 8.0) {
            return;
        }

        let bot = pdf.y - card_h;
        pdf.fill_stroke_rect(pdf.margin_x, bot, pdf.content_w, card_h, pdf.pal.panel, 0.8, pdf.pal.border);
        let stripe_w = if pdf.pal.ink_saving { 1.5 } else { 3.8 };
        pdf.fill_rect(pdf.margin_x, bot, stripe_w, card_h, pdf.pal.teal);

        let head = format!(
            "{} ({})  —  {}  [{}]",
            s.formula,
            s.phase.code(),
            lang.substance_name(&s),
            lang.substance_cat(s.category)
        );
        pdf.text(pdf.margin_x + 10.0, pdf.y - 13.0, &truncate_to_width(&head, Font::Bold, 9.0, pdf.content_w - 95.0), Font::Bold, 9.0, pdf.pal.ink);
        pdf.text_right(
            pdf.margin_x + pdf.content_w - 8.0,
            pdf.y - 13.0,
            &format!("M = {:.3} g/mol", s.molar_mass),
            Font::MonoBold,
            8.0,
            pdf.pal.blue,
        );

        let l1 = format!(
            "dHf°: {}  |  S°: {}  |  rho: {} g/mL  |  mp: {}  |  bp: {}",
            s.dhf_kj_mol.map(|v| format!("{v:+.2} kJ/mol")).unwrap_or_else(|| "—".to_owned()),
            s.s_j_mol_k.map(|v| format!("{v:.2} J/molK")).unwrap_or_else(|| "—".to_owned()),
            s.density.map(|v| format!("{v:.3}")).unwrap_or_else(|| "—".to_owned()),
            s.melting_c.map(|v| format!("{v:.1} °C")).unwrap_or_else(|| "—".to_owned()),
            s.boiling_c.map(|v| format!("{v:.1} °C")).unwrap_or_else(|| "—".to_owned()),
        );
        let l2 = format!(
            "{}: {}  |  {}: {}  |  {}: {}",
            lang.pick("Acid/Base", "Acid/Baza"),
            lang.acid_base(s.acid_base),
            lang.pick("Solubility", "Solubilitate"),
            lang.solubility(s.solubility),
            lang.pick("Aliases", "Sinonime"),
            if aliases.trim().is_empty() { "—" } else { aliases }
        );
        pdf.text(pdf.margin_x + 10.0, pdf.y - 26.5, &truncate_to_width(&l1, Font::Mono, 7.6, pdf.content_w - 18.0), Font::Mono, 7.6, pdf.pal.ink);
        pdf.text(pdf.margin_x + 10.0, pdf.y - 38.5, &truncate_to_width(&l2, Font::Regular, 7.8, pdf.content_w - 18.0), Font::Regular, 7.8, pdf.pal.muted);
        let haz_s = format!(
            "{}: {}",
            lang.pick("Hazards", "Pericole"),
            if s.hazards.trim().is_empty() { lang.pick("None listed", "Niciunul listat").to_owned() } else { lang.hazards(&s.hazards) }
        );
        pdf.text(
            pdf.margin_x + 10.0,
            pdf.y - 50.0,
            &truncate_to_width(&haz_s, Font::Bold, 7.8, pdf.content_w - 18.0),
            Font::Bold,
            7.8,
            if s.hazards.trim().is_empty() { pdf.pal.muted } else { pdf.pal.amber },
        );

        let mut cy = pdf.y - 61.5;
        for l in note_lines.iter().take(4) {
            pdf.text(pdf.margin_x + 10.0, cy, l, Font::Regular, 8.0, pdf.pal.ink);
            cy -= 10.4;
        }
        pdf.y = bot - 8.0;
    }
}

fn draw_sds_safety_cards(pdf: &mut PdfCanvas, eq: &BalancedEquation, lang: Lang) {
    let mut seen = HashSet::new();
    for t in eq.reactants.iter().chain(eq.products.iter()) {
        if pdf.is_capped() {
            return;
        }
        if !seen.insert(t.canonical.clone()) {
            continue;
        }
        let s = substances::best_by_formula(&t.formula, Some(t.phase))
            .or_else(|| substances::best_by_formula(&t.formula, None));
        let card_h = 54.0;
        if !pdf.ensure_space(card_h + 7.0) {
            return;
        }
        let bot = pdf.y - card_h;
        let has_haz = s.as_ref().is_some_and(|x| !x.hazards.trim().is_empty());
        pdf.fill_stroke_rect(
            pdf.margin_x,
            bot,
            pdf.content_w,
            card_h,
            if has_haz { pdf.pal.amber_bg } else { pdf.pal.panel },
            0.8,
            if has_haz { pdf.pal.amber } else { pdf.pal.border },
        );
        let title = format!(
            "SDS: {} ({}) — {}",
            t.formula,
            t.phase.code(),
            s.as_ref().map(|x| lang.substance_name(x).to_owned()).unwrap_or_else(|| t.formula.clone())
        );
        pdf.text(pdf.margin_x + 8.0, pdf.y - 12.5, &truncate_to_width(&title, Font::Bold, 8.5, pdf.content_w - 16.0), Font::Bold, 8.5, pdf.pal.ink);
        let haz = s
            .as_ref()
            .filter(|x| !x.hazards.trim().is_empty())
            .map(|x| lang.hazards(&x.hazards))
            .unwrap_or_else(|| lang.pick("Standard PPE (lab coat, safety goggles, gloves).", "EIP standard (halat, ochelari, manusi).").to_owned());
        pdf.text(
            pdf.margin_x + 8.0,
            pdf.y - 25.0,
            &truncate_to_width(&format!("{}: {haz}", lang.pick("Hazard Class", "Clasa Pericol")), Font::Bold, 8.0, pdf.content_w - 16.0),
            Font::Bold,
            8.0,
            if has_haz { pdf.pal.amber } else { pdf.pal.muted },
        );
        let handling = if let Some(ref sub) = s {
            format!(
                "{}: {}  |  mp/bp: {} / {}  |  {}",
                lang.pick("Acidity", "Aciditate"),
                lang.acid_base(sub.acid_base),
                sub.melting_c.map(|v| format!("{v:.0}°C")).unwrap_or_else(|| "—".to_owned()),
                sub.boiling_c.map(|v| format!("{v:.0}°C")).unwrap_or_else(|| "—".to_owned()),
                lang.pick("Dispose per local institutional chemical waste protocol.", "Eliminare conform protocolului local de deseuri chimice.")
            )
        } else {
            lang.pick("Consult institutional SDS sheet prior to preparation or scale-up.", "Consulta fisa FDS inainte de preparare.")
                .to_owned()
        };
        pdf.text(pdf.margin_x + 8.0, pdf.y - 37.5, &truncate_to_width(&handling, Font::Regular, 7.6, pdf.content_w - 16.0), Font::Regular, 7.6, pdf.pal.ink);
        pdf.y = bot - 7.0;
    }
}

fn draw_related_reactions(
    pdf: &mut PdfCanvas,
    eq: &BalancedEquation,
    limit: usize,
    grid: bool,
    lang: Lang,
) {
    let target_canons: HashSet<String> = eq
        .reactants
        .iter()
        .chain(eq.products.iter())
        .map(|t| t.canonical.clone())
        .collect();

    let mut matched = Vec::new();
    let catalog = reactions::all();
    for &rxn in catalog.iter() {
        let overlaps = rxn
            .reactants
            .iter()
            .chain(rxn.products.iter())
            .filter(|(f, _)| target_canons.contains(&engine::canonical_formula(f)))
            .count();
        if overlaps > 0 {
            matched.push((overlaps, rxn));
        }
    }
    matched.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(b.1.id)));
    matched.truncate(limit);

    if matched.is_empty() {
        draw_prose_box(
            pdf,
            lang.pick("No overlapping reactions found in catalog.", "Nicio reactie inrudita gasita in catalog."),
            None,
        );
        return;
    }

    let cols = [26.0, 178.0, 128.0, 68.0, 48.0, pdf.content_w - 448.0];
    let hdrs = [
        "#",
        lang.pick("Balanced Equation", "Ecuatie Egalata"),
        lang.pick("Reaction Name", "Denumire"),
        lang.pick("Category", "Categorie"),
        "dH° kJ",
        lang.pick("Conditions", "Conditii"),
    ];
    let right_align = [true, false, false, false, true, false];
    let hdr_h = 17.0;
    let row_h = 15.0;
    let draw_hdr = |pdf: &mut PdfCanvas| {
        let bot = pdf.y - hdr_h;
        pdf.draw_table_header_bg(bot, hdr_h);
        let mut x = pdf.margin_x;
        for (i, (&w, &right)) in cols.iter().zip(right_align.iter()).enumerate() {
            let h_fit = truncate_to_width(hdrs[i], Font::Bold, 7.4, w - 6.0);
            if right {
                pdf.text_right(x + w - 4.0, bot + 5.2, &h_fit, Font::Bold, 7.4, pdf.pal.thead_fg);
            } else {
                pdf.text(x + 4.0, bot + 5.2, &h_fit, Font::Bold, 7.4, pdf.pal.thead_fg);
            }
            x += w;
        }
        pdf.y = bot;
    };
    if !pdf.ensure_space(hdr_h + row_h + 6.0) {
        return;
    }
    draw_hdr(pdf);

    for (i, (_, rxn)) in matched.into_iter().enumerate() {
        if pdf.y - row_h < FLOOR_Y {
            if !pdf.new_page() {
                return;
            }
            draw_hdr(pdf);
        }
        let eq_str = engine::balance_species(rxn.reactants, rxn.products, rxn.reversible)
            .map(|b| b.format_plain(false))
            .unwrap_or_else(|_| rxn.id.to_owned());
        let dh = rxn.dh_kj_mol.map(|v| format!("{v:+.0}")).unwrap_or_else(|| "—".to_owned());
        let row = [
            (i + 1).to_string(),
            eq_str,
            lang.reaction_name(&rxn).to_owned(),
            lang.reaction_cat(rxn.category).to_owned(),
            dh,
            lang.reaction_conditions(&rxn).to_owned(),
        ];
        let bot = pdf.y - row_h;
        if i % 2 == 1 {
            pdf.draw_zebra_row_bg(bot, row_h);
        }
        pdf.hline(pdf.margin_x, pdf.margin_x + pdf.content_w, bot, 0.45, pdf.pal.rule);
        if grid {
            let mut gx = pdf.margin_x;
            pdf.vline(gx, bot, pdf.y, 0.4, pdf.pal.rule);
            for &w in &cols {
                gx += w;
                pdf.vline(gx, bot, pdf.y, 0.4, pdf.pal.rule);
            }
        }
        let mut x = pdf.margin_x;
        for (c_idx, (&w, &right)) in cols.iter().zip(right_align.iter()).enumerate() {
            let f = if right { Font::Mono } else { Font::Regular };
            let fit = truncate_to_width(&row[c_idx], f, 7.6, w - 7.0);
            if right {
                pdf.text_right(x + w - 4.0, bot + 4.5, &fit, f, 7.6, pdf.pal.ink);
            } else {
                pdf.text(x + 4.0, bot + 4.5, &fit, f, 7.6, pdf.pal.ink);
            }
            x += w;
        }
        pdf.y = bot;
    }
    pdf.y -= 9.0;
}

// ---------------------------------------------------------------------------
// Generic Multi-Page Table Helper (respects page cap & high-contrast grid)
// ---------------------------------------------------------------------------

fn draw_generic_table(
    pdf: &mut PdfCanvas,
    cols: &[f64],
    headers: &[&str],
    right_align: &[bool],
    grid: bool,
    rows: Vec<Vec<String>>,
) {
    let hdr_h = 17.0;
    let row_h = 15.0;

    let draw_hdr = |pdf: &mut PdfCanvas| {
        let bot = pdf.y - hdr_h;
        pdf.draw_table_header_bg(bot, hdr_h);
        let mut x = pdf.margin_x;
        for (i, (&w, &right)) in cols.iter().zip(right_align.iter()).enumerate() {
            let h_fit = truncate_to_width(headers[i], Font::Bold, 7.4, w - 6.0);
            if right {
                pdf.text_right(x + w - 4.0, bot + 5.2, &h_fit, Font::Bold, 7.4, pdf.pal.thead_fg);
            } else {
                pdf.text(x + 4.0, bot + 5.2, &h_fit, Font::Bold, 7.4, pdf.pal.thead_fg);
            }
            x += w;
        }
        pdf.y = bot;
    };

    if !pdf.ensure_space(hdr_h + row_h + 6.0) {
        return;
    }
    draw_hdr(pdf);

    for (r_idx, row) in rows.iter().enumerate() {
        if pdf.y - row_h < FLOOR_Y {
            if !pdf.new_page() {
                return;
            }
            draw_hdr(pdf);
        }
        let bot = pdf.y - row_h;
        if r_idx % 2 == 1 {
            pdf.draw_zebra_row_bg(bot, row_h);
        }
        pdf.hline(pdf.margin_x, pdf.margin_x + pdf.content_w, bot, 0.45, pdf.pal.rule);
        if grid {
            let mut gx = pdf.margin_x;
            pdf.vline(gx, bot, pdf.y, 0.4, pdf.pal.rule);
            for &w in cols {
                gx += w;
                pdf.vline(gx, bot, pdf.y, 0.4, pdf.pal.rule);
            }
        }

        let mut x = pdf.margin_x;
        for (c_idx, (&w, &right)) in cols.iter().zip(right_align.iter()).enumerate() {
            let cell = row.get(c_idx).map(String::as_str).unwrap_or("");
            let f = if right { Font::Mono } else { Font::Regular };
            let fit = truncate_to_width(cell, f, 7.6, w - 7.0);
            if right {
                pdf.text_right(x + w - 4.0, bot + 4.5, &fit, f, 7.6, pdf.pal.ink);
            } else {
                pdf.text(x + 4.0, bot + 4.5, &fit, f, 7.6, pdf.pal.ink);
            }
            x += w;
        }
        pdf.y = bot;
    }
    pdf.y -= 9.0;
}

fn draw_prose_box(pdf: &mut PdfCanvas, text: &str, footnote: Option<&str>) {
    let fsize = pdf.fs(8.8);
    let line_h = fsize + 3.4;
    let lines = wrap_text(text, Font::Regular, fsize, pdf.content_w - 20.0);

    let mut idx = 0usize;
    while idx < lines.len() {
        if pdf.is_capped() {
            return;
        }
        let avail = (pdf.y - FLOOR_Y - 26.0).max(36.0);
        let fit = ((avail / line_h).floor() as usize).max(2);
        let end = (idx + fit).min(lines.len());
        let is_last = end == lines.len();
        let foot_extra = if is_last && footnote.is_some() { 14.0 } else { 0.0 };
        let chunk_h = 10.0 + (end - idx) as f64 * line_h + foot_extra + 6.0;

        if pdf.y - chunk_h < FLOOR_Y {
            if !pdf.new_page() {
                return;
            }
            continue;
        }
        let bot = pdf.y - chunk_h;
        pdf.fill_stroke_rect(
            pdf.margin_x,
            bot,
            pdf.content_w,
            chunk_h,
            pdf.pal.panel,
            0.75,
            pdf.pal.border,
        );
        let mut cy = pdf.y - 14.0;
        let ink = pdf.pal.ink;
        for line in &lines[idx..end] {
            if !line.is_empty() {
                pdf.text(pdf.margin_x + 10.0, cy, line, Font::Regular, fsize, ink);
            }
            cy -= line_h;
        }
        if is_last {
            if let Some(fn_txt) = footnote {
                pdf.text(pdf.margin_x + 10.0, bot + 6.0, fn_txt, Font::Italic, 7.4, pdf.pal.light_txt);
            }
        }
        pdf.y = bot - 8.0;
        idx = end;
    }
}

fn has_printable_widgets(widgets: &[CustomWidget], opts: &ReportOptions) -> bool {
    widgets.iter().any(|w| match &w.kind {
        WidgetKind::DataTable { rows } => opts.widget_include_tables && !rows.is_empty(),
        WidgetKind::Notes { text } => opts.widget_include_notes && !text.trim().is_empty(),
        WidgetKind::Checklist { items } => opts.widget_include_checklists && !items.is_empty(),
        WidgetKind::Reagents { items } => opts.widget_include_reagents && !items.is_empty(),
        WidgetKind::PinnedRxn { equation, .. } => opts.widget_include_pinned && !equation.trim().is_empty(),
    })
}

fn draw_widgets_summary(
    pdf: &mut PdfCanvas,
    widgets: &[CustomWidget],
    opts: &ReportOptions,
    lang: Lang,
) {
    for w in widgets {
        if pdf.is_capped() {
            return;
        }
        match &w.kind {
            WidgetKind::DataTable { rows } if opts.widget_include_tables && !rows.is_empty() => {
                let block_h = 16.0 + rows.len().min(6) as f64 * 14.5 + 6.0;
                if !pdf.ensure_space(block_h) {
                    return;
                }
                pdf.text(pdf.margin_x, pdf.y - 10.0, &w.title, Font::Bold, 8.8, pdf.pal.blue);
                pdf.y -= 15.0;
                for (i, row) in rows.iter().enumerate() {
                    if !pdf.ensure_space(15.0) {
                        return;
                    }
                    let bot = pdf.y - 14.5;
                    if i % 2 == 1 {
                        pdf.draw_zebra_row_bg(bot, 14.5);
                    }
                    pdf.hline(pdf.margin_x, pdf.margin_x + pdf.content_w, bot, 0.45, pdf.pal.rule);
                    pdf.text(pdf.margin_x + 6.0, bot + 4.0, &row.key, Font::Regular, 8.2, pdf.pal.muted);
                    let val_u = if row.unit.trim().is_empty() {
                        row.value.clone()
                    } else {
                        format!("{} {}", row.value, row.unit)
                    };
                    pdf.text_right(
                        pdf.margin_x + pdf.content_w - 6.0,
                        bot + 4.0,
                        &val_u,
                        Font::MonoBold,
                        8.2,
                        pdf.pal.ink,
                    );
                    pdf.y = bot;
                }
                pdf.y -= 8.0;
            }
            WidgetKind::Notes { text } if opts.widget_include_notes && !text.trim().is_empty() => {
                if !pdf.ensure_space(36.0) {
                    return;
                }
                pdf.text(pdf.margin_x, pdf.y - 9.0, &w.title, Font::Bold, 8.8, pdf.pal.blue);
                pdf.y -= 14.0;
                draw_prose_box(pdf, text.trim(), None);
            }
            WidgetKind::Checklist { items } if opts.widget_include_checklists && !items.is_empty() => {
                if !pdf.ensure_space(28.0) {
                    return;
                }
                pdf.text(pdf.margin_x, pdf.y - 9.0, &w.title, Font::Bold, 8.8, pdf.pal.blue);
                pdf.y -= 15.0;
                for item in items {
                    if !pdf.ensure_space(13.0) {
                        return;
                    }
                    let mark = if item.done { "[x]" } else { "[ ]" };
                    let col = if item.done { pdf.pal.green } else { pdf.pal.ink };
                    pdf.text(pdf.margin_x + 6.0, pdf.y - 9.0, &format!("{mark} {}", item.text), Font::Regular, 8.3, col);
                    pdf.y -= 12.5;
                }
                pdf.y -= 6.0;
            }
            WidgetKind::Reagents { items } if opts.widget_include_reagents && !items.is_empty() => {
                if !pdf.ensure_space(32.0) {
                    return;
                }
                pdf.text(pdf.margin_x, pdf.y - 9.0, &w.title, Font::Bold, 8.8, pdf.pal.blue);
                pdf.y -= 14.0;
                let cols = [90.0, 62.0, 74.0, pdf.content_w - 226.0];
                let hdrs = [
                    lang.pick("Formula", "Formula"),
                    lang.pick("Phase", "Faza"),
                    "M (mol/L)",
                    lang.pick("Label / Notes", "Eticheta / Note"),
                ];
                let rows = items
                    .iter()
                    .map(|r| {
                        vec![
                            r.formula.clone(),
                            r.phase.clone(),
                            r.molarity.map(|m| format!("{m:.3}")).unwrap_or_else(|| "—".to_owned()),
                            r.label.clone(),
                        ]
                    })
                    .collect();
                draw_generic_table(pdf, &cols, &hdrs, &[false, false, true, false], opts.table_grid_borders, rows);
            }
            WidgetKind::PinnedRxn {
                equation,
                note,
                temp_c,
                pressure_atm,
                yield_pct,
                ..
            } if opts.widget_include_pinned && !equation.trim().is_empty() => {
                let mut desc = format!("{}: {}", w.title, equation.trim());
                if let (Some(t), Some(p), Some(y)) = (temp_c, pressure_atm, yield_pct) {
                    let _ = write!(desc, " ({t:.1} °C, {p:.2} atm, {y:.0}%)");
                }
                if !note.trim().is_empty() {
                    let _ = write!(desc, " — {}: {}", lang.pick("Note", "Nota"), note.trim());
                }
                for l in wrap_text(&desc, Font::Regular, 8.2, pdf.content_w - 8.0) {
                    if !pdf.ensure_space(13.0) {
                        return;
                    }
                    pdf.text(pdf.margin_x + 4.0, pdf.y - 9.0, &l, Font::Regular, 8.2, pdf.pal.muted);
                    pdf.y -= 11.5;
                }
                pdf.y -= 4.0;
            }
            _ => {}
        }
    }
}

fn draw_signature_block(pdf: &mut PdfCanvas, lang: Lang) {
    let h = 48.0;
    if !pdf.ensure_space(h + 10.0) {
        return;
    }
    let bot = pdf.y - h;
    pdf.fill_stroke_rect(pdf.margin_x, bot, pdf.content_w, h, pdf.pal.panel, 0.85, pdf.pal.border);
    let col_w = pdf.content_w / 3.0;
    for (i, lbl) in [
        lang.pick("Performed by / Student", "Efectuat de / Student"),
        lang.pick("Verified by / Instructor", "Verificat de / Profesor"),
        lang.pick("Date & Lab Bench", "Data si Masa de Lucru"),
    ]
    .iter()
    .enumerate()
    {
        let x0 = pdf.margin_x + i as f64 * col_w + 10.0;
        let x1 = pdf.margin_x + (i as f64 + 1.0) * col_w - 14.0;
        pdf.hline(x0, x1, bot + 22.0, 0.7, pdf.pal.ink);
        pdf.text(x0, bot + 9.0, lbl, Font::Bold, 7.6, pdf.pal.muted);
    }
    pdf.y = bot - 8.0;
}

fn nice_ceil(v: f64) -> f64 {
    if v <= 0.0 {
        return 1.0;
    }
    let exp = v.log10().floor();
    let mag = 10_f64.powf(exp);
    let frac = v / mag;
    let nice = if frac <= 1.0 {
        1.0
    } else if frac <= 2.0 {
        2.0
    } else if frac <= 2.5 {
        2.5
    } else if frac <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * mag
}

// ---------------------------------------------------------------------------
// Platform export: Desktop filesystem + OS viewer / Web Blob download
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
pub fn default_output_dir() -> std::path::PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from);
    if let Some(h) = home {
        let dl = h.join("Downloads");
        if dl.is_dir() {
            return dl;
        }
        let docs = h.join("Documents");
        if docs.is_dir() {
            return docs;
        }
        if h.is_dir() {
            return h;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_pdf_file(
    bytes: &[u8],
    dir: &std::path::Path,
    filename: &str,
    open_after: bool,
) -> Result<std::path::PathBuf, String> {
    let safe_name = sanitize_filename(filename);
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Could not create directory '{}': {e}", dir.display()))?;
    let path = dir.join(&safe_name);
    std::fs::write(&path, bytes)
        .map_err(|e| format!("Could not write PDF '{}': {e}", path.display()))?;
    if open_after {
        open_in_default_viewer(&path);
    }
    Ok(path)
}

#[cfg(not(target_arch = "wasm32"))]
fn open_in_default_viewer(path: &std::path::Path) {
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
}

#[cfg(target_arch = "wasm32")]
pub fn trigger_browser_download(bytes: &[u8], filename: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast as _;

    let safe_name = sanitize_filename(filename);
    let window = web_sys::window().ok_or_else(|| "No browser window".to_owned())?;
    let doc = window.document().ok_or_else(|| "No browser document".to_owned())?;

    let arr = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&arr.buffer());

    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type("application/pdf");
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag)
        .map_err(|e| format!("Blob creation failed: {e:?}"))?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|e| format!("Object URL failed: {e:?}"))?;

    let anchor: web_sys::HtmlAnchorElement = doc
        .create_element("a")
        .map_err(|e| format!("Element create failed: {e:?}"))?
        .dyn_into()
        .map_err(|_| "Could not cast anchor element".to_owned())?;
    anchor.set_href(&url);
    anchor.set_download(&safe_name);
    let html_el: &web_sys::HtmlElement = anchor.as_ref();
    html_el.set_attribute("style", "display:none").ok();

    if let Some(body) = doc.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    } else {
        anchor.click();
    }
    // shortcut: keep small blob URL alive until tab closes so Safari/Firefox never abort read before download finishes.
    Ok(safe_name)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::QuantityUnit;
    use crate::ui_widgets::{CheckItem, DataRow, ReagentEntry, WidgetAccent};

    fn sample_experiment() -> (BalancedEquation, Vec<ReactantInput>, ExperimentResult) {
        let eq = engine::balance_equation_str("2 HCl(aq) + CaCO3(s) -> CaCl2(aq) + H2O(l) + CO2(g)")
            .expect("balance");
        let inputs = vec![
            ReactantInput {
                formula: "HCl".to_owned(),
                label: "2.0 M HCl".to_owned(),
                substance_id: None,
                phase: Phase::Aqueous,
                amount: 100.0,
                unit: QuantityUnit::Milliliters,
                molarity: Some(2.0),
            },
            ReactantInput {
                formula: "CaCO3".to_owned(),
                label: "Calcium carbonate".to_owned(),
                substance_id: None,
                phase: Phase::Solid,
                amount: 6.0,
                unit: QuantityUnit::Grams,
                molarity: None,
            },
        ];
        let req = ExperimentRequest {
            balanced: eq.clone(),
            inputs: inputs.clone(),
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            fallback_dh_kj_mol: Some(-15.2),
        };
        let res = engine::calculate_experiment(&req);
        (eq, inputs, res)
    }

    fn parse_pdf_page_count(bytes: &[u8]) -> usize {
        let text = String::from_utf8_lossy(bytes);
        let idx = text.find("/Type /Pages /Kids [").expect("/Pages dict");
        let slice = &text[idx..];
        let c_idx = slice.find("/Count ").expect("/Count");
        slice[c_idx + 7..]
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap()
            .parse()
            .unwrap()
    }

    fn assert_valid_pdf_structure(bytes: &[u8]) {
        assert!(bytes.starts_with(b"%PDF-1.4\n"), "missing PDF header");
        assert!(bytes.ends_with(b"%%EOF\n"), "missing EOF marker");

        let text = String::from_utf8_lossy(bytes);
        let sx_pos = text.rfind("startxref\n").expect("startxref");
        let xref_off: usize = text[sx_pos + "startxref\n".len()..]
            .lines()
            .next()
            .expect("xref offset line")
            .trim()
            .parse()
            .expect("valid xref offset");
        assert!(
            bytes[xref_off..].starts_with(b"xref\n"),
            "startxref offset does not point at xref table"
        );

        let xref_str = std::str::from_utf8(&bytes[xref_off..]).expect("pure ASCII xref");
        let mut lines = xref_str.lines();
        assert_eq!(lines.next(), Some("xref"));
        let count_line = lines.next().expect("count line");
        let total: usize = count_line.split_whitespace().nth(1).unwrap().parse().unwrap();
        assert!(total >= 10);
        assert_eq!(lines.next(), Some("0000000000 65535 f "));
        for obj_id in 1..total {
            let entry = lines.next().expect("xref entry");
            let off: usize = entry[..10].parse().expect("offset int");
            let expected = format!("{obj_id} 0 obj\n");
            assert!(
                bytes[off..].starts_with(expected.as_bytes()),
                "obj {obj_id} offset {off} mismatch"
            );
        }
    }

    #[test]
    fn generates_high_contrast_en_and_ro_pdfs() {
        let (eq, inputs, res) = sample_experiment();
        let opts = ReportOptions {
            title: "Calcium Carbonate + Hydrochloric Acid".to_owned(),
            author: "Lab Group A".to_owned(),
            extra_notes: "Observed brisk CO2 effervescence (25 °C).".to_owned(),
            ..ReportOptions::default()
        };
        for lang in [Lang::En, Lang::Ro] {
            let pdf = build_pdf(&ReportInput {
                balanced: &eq,
                inputs: &inputs,
                experiment: Some(&res),
                reaction_name: Some("Calcium carbonate + Hydrochloric acid"),
                reaction_category: Some(ReactionCategory::GasEvolution),
                reaction_conditions: Some("Room temperature, 1 atm"),
                reaction_observations: Some("Marble/chalk fizzes briskly evolving CO2."),
                temp_c: 25.0,
                pressure_atm: 1.0,
                yield_pct: 100.0,
                ai_explanation: Some("Reactia degaja CO2 si caldura (Delta H = -15.2 kJ/mol)."),
                widgets: &[],
                lang,
                opts: &opts,
            });
            assert_valid_pdf_structure(&pdf);
            // High-contrast ink must emit 0.000 0.000 0.000 rg for primary black text
            assert!(String::from_utf8_lossy(&pdf).contains("0.000 0.000 0.000 rg"));
        }
    }

    #[test]
    fn advanced_exhaustive_mode_expands_massively_and_enforces_100_page_cap() {
        let (eq, inputs, res) = sample_experiment();
        let widgets = vec![
            CustomWidget {
                id: 1,
                title: "Measured Trials".to_owned(),
                accent: WidgetAccent::Blue,
                collapsed: false,
                kind: WidgetKind::DataTable {
                    rows: (1..=10)
                        .map(|i| DataRow {
                            key: format!("Trial #{i}"),
                            value: format!("{:.2}", 5.9 + i as f64 * 0.02),
                            unit: "g".to_owned(),
                        })
                        .collect(),
                },
            },
            CustomWidget {
                id: 2,
                title: "Reagent Rack".to_owned(),
                accent: WidgetAccent::Teal,
                collapsed: false,
                kind: WidgetKind::Reagents {
                    items: vec![ReagentEntry {
                        formula: "HCl".to_owned(),
                        label: "Standard HCl".to_owned(),
                        phase: "aq".to_owned(),
                        molarity: Some(2.0),
                    }],
                },
            },
            CustomWidget {
                id: 3,
                title: "Safety Checks".to_owned(),
                accent: WidgetAccent::Green,
                collapsed: false,
                kind: WidgetKind::Checklist {
                    items: vec![CheckItem { text: "Fume hood active".to_owned(), done: true }],
                },
            },
        ];

        // 1. Exhaustive dossier for 1 single experiment hits massive detail cleanly within 100-page cap
        let opts = ReportOptions::preset_exhaustive(
            "Exhaustive Stoichiometry Dossier".to_owned(),
            "Analytical Lab".to_owned(),
            "Complete parametric & reference dossier.".to_owned(),
        );
        let pdf = build_pdf(&ReportInput {
            balanced: &eq,
            inputs: &inputs,
            experiment: Some(&res),
            reaction_name: Some("Calcium carbonate + Hydrochloric acid"),
            reaction_category: Some(ReactionCategory::GasEvolution),
            reaction_conditions: Some("25 °C, 1 atm"),
            reaction_observations: Some("Vigorous effervescence."),
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            ai_explanation: Some("Calcium carbonate neutralizes HCl evolving CO2."),
            widgets: &widgets,
            lang: Lang::En,
            opts: &opts,
        });
        assert_valid_pdf_structure(&pdf);
        let pages = parse_pdf_page_count(&pdf);
        assert!(
            (25..=MAX_REPORT_PAGES).contains(&pages),
            "expected massive 25..=100 page dossier, got {pages}"
        );
        if let Ok(dir) = std::env::var("CHIMSIM_DUMP_PDF_DIR") {
            let p = std::path::Path::new(&dir).join("exhaustive_en.pdf");
            std::fs::write(p, &pdf).expect("write exhaustive pdf");
        }

        // 2. Explicit smaller page cap stops cleanly on requested page count
        let capped_opts = ReportOptions { max_pages: 3, ..opts };
        let capped_pdf = build_pdf(&ReportInput {
            balanced: &eq,
            inputs: &inputs,
            experiment: Some(&res),
            reaction_name: Some("Capped Report"),
            reaction_category: None,
            reaction_conditions: None,
            reaction_observations: None,
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            ai_explanation: None,
            widgets: &widgets,
            lang: Lang::En,
            opts: &capped_opts,
        });
        assert_valid_pdf_structure(&capped_pdf);
        assert_eq!(parse_pdf_page_count(&capped_pdf), 3);
        assert!(String::from_utf8_lossy(&capped_pdf).contains("Report capped at page 3 / 100"));
    }

    #[test]
    fn sanitizes_filenames_against_traversal_and_special_chars() {
        assert_eq!(sanitize_filename("../../evil/path:name*.pdf"), "evil-path-name.pdf");
        assert_eq!(sanitize_filename("Reacție HCl + CaCO3"), "Reactie-HCl-CaCO3.pdf");
        assert_eq!(sanitize_filename("   "), "ChimSim-Report.pdf");
        assert_eq!(civil_from_days(0), (1970, 1, 1));
    }

    #[test]
    fn preset_profile_matching_tracks_active_selection() {
        let std_p = ReportOptions::preset_standard();
        let max_p = ReportOptions::preset_exhaustive("A".into(), "B".into(), "C".into());
        let bw_p = ReportOptions::preset_bw_print("X".into(), "".into(), "".into());
        let eco_p = ReportOptions::preset_ink_saver("E".into(), "".into(), "".into());
        let min_p = ReportOptions::preset_minimal("".into(), "Y".into(), "".into());

        assert!(bw_p.same_profile(&ReportOptions::preset_bw_print(String::new(), String::new(), String::new())));
        assert!(eco_p.same_profile(&ReportOptions::preset_ink_saver(String::new(), String::new(), String::new())));
        assert!(!eco_p.same_profile(&std_p));
        assert!(!eco_p.same_profile(&bw_p));
        assert!(!bw_p.same_profile(&max_p));
        assert!(!min_p.same_profile(&std_p));
        assert!(max_p.same_profile(&ReportOptions::preset_exhaustive(String::new(), String::new(), String::new())));
    }

    #[test]
    fn ink_saving_mode_strips_solid_fills_and_uses_eco_ink() {
        let (eq, inputs, res) = sample_experiment();
        let normal_opts = ReportOptions::default();
        let mut eco_opts = ReportOptions::preset_ink_saver(
            "Ink Saver Report".to_owned(),
            "Eco Lab".to_owned(),
            String::new(),
        );
        eco_opts.diag_element_composition_bars = true;
        eco_opts.include_element_dossiers = true;
        eco_opts.eq_show_ionic_charges = true;

        let eco_pdf = build_pdf(&ReportInput {
            balanced: &eq,
            inputs: &inputs,
            experiment: Some(&res),
            reaction_name: Some("Calcium carbonate + Hydrochloric acid"),
            reaction_category: Some(ReactionCategory::GasEvolution),
            reaction_conditions: Some("25 °C, 1 atm"),
            reaction_observations: Some("Effervescence."),
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            ai_explanation: None,
            widgets: &[],
            lang: Lang::En,
            opts: &eco_opts,
        });
        assert_valid_pdf_structure(&eco_pdf);
        if let Ok(dir) = std::env::var("CHIMSIM_DUMP_PDF_DIR") {
            let p = std::path::Path::new(&dir).join("ink_saving_en.pdf");
            std::fs::write(p, &eco_pdf).expect("write eco pdf");
        }
        let text = String::from_utf8_lossy(&eco_pdf);
        // Must NOT paint dark header banners (#101A2A) or tinted backgrounds (#F4F6FA / #ECF2FE / #E8F9EE)
        assert!(!text.contains("0.065 0.100 0.165 rg"), "unexpected dark thead fill in ink-saving PDF");
        assert!(!text.contains("0.955 0.965 0.980 rg"), "unexpected panel gray fill in ink-saving PDF");
        assert!(!text.contains("0.925 0.949 0.992 rg"), "unexpected eq_bg tint in ink-saving PDF");
        assert!(!text.contains("0.910 0.978 0.932 rg"), "unexpected green_bg tint in ink-saving PDF");
        // Must NOT paint heavy pure black body ink when eco mode is active (vs default high-contrast)
        assert!(!text.contains("0.000 0.000 0.000 rg"), "unexpected pure black body ink in ink-saving PDF");
        assert!(text.contains("0.200 0.200 0.200 rg"), "missing eco charcoal ink in ink-saving PDF");

        // Verify default mode still keeps high-contrast fills intact
        let normal_pdf = build_pdf(&ReportInput {
            balanced: &eq,
            inputs: &inputs,
            experiment: Some(&res),
            reaction_name: Some("Normal"),
            reaction_category: None,
            reaction_conditions: None,
            reaction_observations: None,
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            ai_explanation: None,
            widgets: &[],
            lang: Lang::En,
            opts: &normal_opts,
        });
        assert!(String::from_utf8_lossy(&normal_pdf).contains("0.065 0.100 0.165 rg"));
    }
}
