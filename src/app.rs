use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock, RwLock};

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Layout,
    Margin, Pos2, Rect, RichText, ScrollArea, Sense, SidePanel, Stroke, StrokeKind, TextFormat,
    Vec2,
};

use crate::elements;
use crate::engine::{
    self, BalancedEquation, DilutionResult, EmpiricalResult, ExperimentRequest, ExperimentResult,
    QuantityUnit, ReactantInput, ReactionMatch, ReactionMatches, SolutionPrepResult, SpeciesResult,
    SpeciesStatus,
};
use crate::i18n::{self, Lang};
use crate::llm::{AiBackend, LlmManager, LlmPhase, ReactionPromptInput};
use crate::reactions;
use crate::report_pdf::{self, ReportInput, ReportOptions};
use crate::substances;
use crate::types::{Phase, ReactionCategory, ReactionDef};
use crate::ui_library::LibraryState;
use crate::ui_ptable::PTableState;
use crate::ui_style::{
    badge, blend, draw_logo_mark, draw_mass_bar, filter_chip, formula_job, install_fonts, Palette,
    PickerAction,
};
use crate::ui_widgets::{ActiveReactionSnapshot, WidgetBoardState};

const AI_COMPILED: bool = cfg!(any(target_arch = "wasm32", feature = "ai"));
const R_ATM: f64 = 0.082_057_366;
const TOAST_TTL_SECS: f64 = 3.5;

const SHOWCASE_EXAMPLES: &[(&str, &str, &str)] = &[
    ("Thermite", "Termit", "Fe2O3(s) + Al(s) -> Fe(s) + Al2O3(s)"),
    (
        "Redox MnO4-",
        "Redox MnO4-",
        "MnO4^-(aq) + Fe^2+(aq) + H^+(aq) -> Mn^2+(aq) + Fe^3+(aq) + H2O(l)",
    ),
    (
        "Cr2O7^2- + I-",
        "Cr2O7^2- + I-",
        "Cr2O7^2-(aq) + I^-(aq) + H^+(aq) -> Cr^3+(aq) + I2(s) + H2O(l)",
    ),
    ("Propane", "Propan", "C3H8(g) + O2(g) -> CO2(g) + H2O(l)"),
    ("Haber", "Haber", "N2(g) + H2(g) <=> NH3(g)"),
    (
        "Golden Rain",
        "Ploaie de aur",
        "Pb(NO3)2(aq) + KI(aq) -> PbI2(s) + KNO3(aq)",
    ),
    (
        "Baking Soda",
        "Bicarbonat",
        "NaHCO3(s) + CH3COOH(aq) -> CH3COONa(aq) + H2O(l) + CO2(g)",
    ),
    (
        "Half-Rxn",
        "Semireacție",
        "MnO4^-(aq) + H^+(aq) + e^- -> Mn^2+(aq) + H2O(l)",
    ),
];

const ANALYZER_PRESETS: &[&str] = &[
    "H2SO4",
    "C6H12O6",
    "CuSO4.5H2O",
    "K4[Fe(CN)6].3H2O",
    "Ca5(PO4)3OH",
];

const SELECTABLE_PHASES: &[Phase] = &[Phase::Solid, Phase::Liquid, Phase::Gas, Phase::Aqueous];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Calculator,
    PeriodicTable,
    Library,
    Reactions,
    Tools,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CalcMode {
    MixReactants,
    CustomEquation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChartUnit {
    Moles,
    Grams,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DilutionField {
    C1,
    V1,
    C2,
    V2,
}

impl DilutionField {
    const ALL: &'static [Self] = &[Self::C1, Self::V1, Self::C2, Self::V2];

    fn label(self) -> &'static str {
        match self {
            Self::C1 => "C1 (M)",
            Self::V1 => "V1 (mL)",
            Self::C2 => "C2 (M)",
            Self::V2 => "V2 (mL)",
        }
    }

    fn short(self) -> &'static str {
        match self {
            Self::C1 => "C1",
            Self::V1 => "V1",
            Self::C2 => "C2",
            Self::V2 => "V2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum RxnSortCol {
    Equation,
    Name,
    Category,
    Conditions,
    Dh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum RxnSortDir {
    Asc,
    Desc,
}

type RxnFilterKey = (
    String,
    Option<ReactionCategory>,
    bool,
    Option<(RxnSortCol, RxnSortDir)>,
    Lang,
    u64,
);

struct CachedReaction {
    balanced: OnceLock<Option<BalancedEquation>>,
    plain_eq: String,
    search_blob: String,
    participant_canon: Vec<String>,
}

impl CachedReaction {
    fn balanced(&self, rxn: &ReactionDef) -> Option<&BalancedEquation> {
        self.balanced
            .get_or_init(|| engine::balance_species(rxn.reactants, rxn.products, rxn.reversible).ok())
            .as_ref()
    }
}

struct ReactionCacheSnap {
    rxns: Arc<Vec<&'static ReactionDef>>,
    entries: Vec<CachedReaction>,
}

static REACTION_CACHE: OnceLock<RwLock<(u64, Arc<ReactionCacheSnap>)>> = OnceLock::new();

fn build_reaction_cache() -> Arc<ReactionCacheSnap> {
    let rxns = reactions::all();
    let entries = rxns
        .iter()
        .map(|&rxn| {
            let (ro_name, ro_cond, ro_obs) = i18n::reaction_ro_raw(rxn.id).unwrap_or(("", "", ""));
            let plain_eq = format_def_plain(rxn);
            let mut blob = format!(
                "{} {} {} {} {} {} {} {} {} {}",
                rxn.id,
                rxn.name,
                rxn.category.label(),
                Lang::Ro.reaction_cat(rxn.category),
                rxn.conditions,
                rxn.observations,
                ro_name,
                ro_cond,
                ro_obs,
                rxn.author
            );
            let mut participant_canon =
                Vec::with_capacity(rxn.reactants.len() + rxn.products.len());
            for (f, _) in rxn.reactants.iter().chain(rxn.products.iter()) {
                let canon = engine::canonical_formula(f);
                blob.push(' ');
                blob.push_str(f);
                blob.push(' ');
                blob.push_str(&canon);
                participant_canon.push(canon.to_ascii_lowercase());
            }
            CachedReaction {
                balanced: OnceLock::new(),
                plain_eq,
                search_blob: i18n::fold_diacritics(&blob),
                participant_canon,
            }
        })
        .collect();
    Arc::new(ReactionCacheSnap { rxns, entries })
}

fn reaction_cache() -> Arc<ReactionCacheSnap> {
    let ver = reactions::version();
    let lock = REACTION_CACHE.get_or_init(|| RwLock::new((ver, build_reaction_cache())));
    {
        let guard = lock.read().unwrap();
        if guard.0 == ver {
            return Arc::clone(&guard.1);
        }
    }
    let mut guard = lock.write().unwrap();
    if guard.0 != ver {
        guard.0 = ver;
        guard.1 = build_reaction_cache();
    }
    Arc::clone(&guard.1)
}

pub struct ChimSimApp {
    tab: Tab,
    mode: CalcMode,
    lang: Lang,
    dark_mode: bool,
    applied_dark_mode: Option<bool>,
    show_widgets_sidebar: bool,
    show_ptable_drawer: bool,

    temp_c: f64,
    pressure_atm: f64,
    yield_pct: f64,

    inputs: Vec<ReactantInput>,
    remembered_inputs: HashMap<String, ReactantInput>,
    quick_reactant: String,
    custom_eq: String,
    custom_eq_edited: bool,

    matches: ReactionMatches,
    selected_reaction_id: Option<&'static str>,
    active_reaction: Option<&'static ReactionDef>,
    active_spectators: Vec<String>,
    active_hydrated_note: Option<String>,
    balanced: Option<BalancedEquation>,
    balance_error: Option<String>,
    experiment: Option<ExperimentResult>,
    chart_unit: ChartUnit,

    ptable: PTableState,
    library: LibraryState,
    widgets: WidgetBoardState,

    rxn_search: String,
    rxn_category: Option<ReactionCategory>,
    rxn_community_only: bool,
    rxn_sort: Option<(RxnSortCol, RxnSortDir)>,
    rxn_selected_idx: Option<usize>,
    rxn_filtered: Vec<usize>,
    rxn_filter_key: RxnFilterKey,
    rxn_filter_ready: bool,

    analyzer_formula: String,
    prep_formula: String,
    prep_molarity: f64,
    prep_volume_ml: f64,
    dil_unknown: DilutionField,
    dil_c1: f64,
    dil_v1: f64,
    dil_c2: f64,
    dil_v2: f64,
    emp_rows: Vec<(String, f64)>,
    emp_use_mm: bool,
    emp_mm_hint: f64,

    llm: LlmManager,
    show_ai_panel: bool,
    show_ai_settings: bool,
    custom_gguf_buf: String,

    community: crate::community::CommunityManager,
    show_community_win: bool,
    show_creator_win: bool,
    show_rxn_creator_win: bool,
    show_report_win: bool,
    report_opts: ReportOptions,
    report_search: String,
    report_filename: String,
    #[cfg(not(target_arch = "wasm32"))]
    report_dir: String,
    #[cfg(not(target_arch = "wasm32"))]
    report_open_after: bool,
    report_last_result: Option<Result<String, String>>,
    pending_community_sync: bool,
    pending_auth_refresh: bool,
    server_url_buf: String,
    auth_user_buf: String,
    auth_pass_buf: String,
    draft: SubstanceDraft,
    rxn_draft: ReactionDraft,

    now_secs: f64,
    toast: Option<(String, f64)>,
}

impl ChimSimApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let pal = Palette::dark();
        pal.apply(&cc.egui_ctx);

        let community = crate::community::CommunityManager::new();
        let server_url_buf = community.server_url.clone();

        let hcl_id = substances::all()
            .iter()
            .find(|s| {
                s.canonical == "HCl"
                    && s.phase == Phase::Aqueous
                    && s.molarity.is_some_and(|m| (m - 2.0).abs() < 0.05)
            })
            .map(|s| s.id.to_string());

        let caco3_id =
            substances::best_by_formula("CaCO3", Some(Phase::Solid)).map(|s| s.id.to_string());

        let inputs = vec![
            ReactantInput {
                formula: "HCl".to_owned(),
                label: "2.0 M Hydrochloric Acid".to_owned(),
                substance_id: hcl_id,
                phase: Phase::Aqueous,
                amount: 100.0,
                unit: QuantityUnit::Milliliters,
                molarity: Some(2.0),
            },
            ReactantInput {
                formula: "CaCO3".to_owned(),
                label: "Calcium Carbonate".to_owned(),
                substance_id: caco3_id,
                phase: Phase::Solid,
                amount: 6.0,
                unit: QuantityUnit::Grams,
                molarity: None,
            },
        ];

        let mut app = Self {
            tab: Tab::Calculator,
            mode: CalcMode::MixReactants,
            lang: Lang::En,
            dark_mode: true,
            applied_dark_mode: Some(true),
            show_widgets_sidebar: true,
            show_ptable_drawer: false,

            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,

            inputs,
            remembered_inputs: HashMap::new(),
            quick_reactant: String::new(),
            custom_eq: "2 HCl(aq) + CaCO3(s) -> CaCl2(aq) + H2O(l) + CO2(g)".to_owned(),
            custom_eq_edited: false,

            matches: ReactionMatches {
                exact: Vec::new(),
                subset: Vec::new(),
                suggestions: Vec::new(),
            },
            selected_reaction_id: None,
            active_reaction: None,
            active_spectators: Vec::new(),
            active_hydrated_note: None,
            balanced: None,
            balance_error: None,
            experiment: None,
            chart_unit: ChartUnit::Moles,

            ptable: PTableState::default(),
            library: LibraryState::default(),
            widgets: WidgetBoardState::load_or_default(),

            rxn_search: String::new(),
            rxn_category: None,
            rxn_community_only: false,
            rxn_sort: None,
            rxn_selected_idx: None,
            rxn_filtered: Vec::new(),
            rxn_filter_key: (String::new(), None, false, None, Lang::En, 0),
            rxn_filter_ready: false,

            analyzer_formula: "CuSO4.5H2O".to_owned(),
            prep_formula: "NaCl".to_owned(),
            prep_molarity: 1.0,
            prep_volume_ml: 250.0,
            dil_unknown: DilutionField::V1,
            dil_c1: 6.0,
            dil_v1: 50.0,
            dil_c2: 0.5,
            dil_v2: 250.0,
            emp_rows: vec![
                ("C".to_owned(), 40.0),
                ("H".to_owned(), 6.71),
                ("O".to_owned(), 53.29),
            ],
            emp_use_mm: true,
            emp_mm_hint: 180.16,

            llm: LlmManager::new(),
            show_ai_panel: false,
            show_ai_settings: false,
            custom_gguf_buf: String::new(),

            community,
            show_community_win: false,
            show_creator_win: false,
            show_rxn_creator_win: false,
            show_report_win: false,
            report_opts: ReportOptions::default(),
            report_search: String::new(),
            report_filename: String::new(),
            #[cfg(not(target_arch = "wasm32"))]
            report_dir: report_pdf::default_output_dir().to_string_lossy().into_owned(),
            #[cfg(not(target_arch = "wasm32"))]
            report_open_after: true,
            report_last_result: None,
            pending_community_sync: false,
            pending_auth_refresh: false,
            server_url_buf,
            auth_user_buf: String::new(),
            auth_pass_buf: String::new(),
            draft: SubstanceDraft::default(),
            rxn_draft: ReactionDraft::default(),

            now_secs: 0.0,
            toast: None,
        };

        for inp in &app.inputs {
            app.remembered_inputs
                .insert(engine::canonical_formula(&inp.formula), inp.clone());
        }
        app.recompute();
        app
    }

    fn palette(&self) -> Palette {
        if self.dark_mode {
            Palette::dark()
        } else {
            Palette::light()
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), self.now_secs));
    }

    fn remember_current_inputs(&mut self) {
        for inp in &self.inputs {
            let key = engine::canonical_formula(&inp.formula);
            if !key.is_empty() {
                self.remembered_inputs.insert(key, inp.clone());
            }
        }
    }

    fn recompute(&mut self) {
        self.remember_current_inputs();
        self.active_reaction = None;
        self.active_spectators.clear();
        self.active_hydrated_note = None;
        self.balanced = None;
        self.balance_error = None;
        self.experiment = None;

        match self.mode {
            CalcMode::MixReactants => {
                let formulas: Vec<String> = self.inputs.iter().map(|i| i.formula.clone()).collect();
                self.matches = engine::match_reactions(&formulas);

                let chosen: Option<ReactionMatch> = if let Some(sel_id) = self.selected_reaction_id
                {
                    self.matches
                        .exact
                        .iter()
                        .chain(self.matches.subset.iter())
                        .find(|m| m.reaction.id == sel_id)
                        .cloned()
                } else {
                    None
                }
                .or_else(|| self.matches.exact.first().cloned())
                .or_else(|| self.matches.subset.first().cloned());

                if let Some(m) = chosen {
                    self.selected_reaction_id = Some(m.reaction.id);
                    self.active_reaction = Some(m.reaction);
                    self.active_spectators = m.spectators;
                    self.active_hydrated_note = m.hydrated_note;
                    let fallback_dh = m.reaction.dh_kj_mol;
                    let eq = m.balanced;
                    let exp = engine::calculate_experiment(&ExperimentRequest {
                        balanced: eq.clone(),
                        inputs: self.inputs.clone(),
                        temp_c: self.temp_c,
                        pressure_atm: self.pressure_atm,
                        yield_pct: self.yield_pct,
                        fallback_dh_kj_mol: fallback_dh,
                    });
                    self.balanced = Some(eq);
                    self.experiment = Some(exp);
                } else {
                    self.selected_reaction_id = None;
                }
            }
            CalcMode::CustomEquation => {
                let trimmed = self.custom_eq.trim();
                if trimmed.is_empty() {
                    return;
                }
                match engine::balance_equation_str(trimmed) {
                    Ok(eq) => {
                        self.sync_inputs_from_equation(&eq);
                        let matched_def = find_matching_curated(&eq);
                        let fallback_dh = matched_def.and_then(|r| r.dh_kj_mol);
                        self.active_reaction = matched_def;
                        let exp = engine::calculate_experiment(&ExperimentRequest {
                            balanced: eq.clone(),
                            inputs: self.inputs.clone(),
                            temp_c: self.temp_c,
                            pressure_atm: self.pressure_atm,
                            yield_pct: self.yield_pct,
                            fallback_dh_kj_mol: fallback_dh,
                        });
                        self.balanced = Some(eq);
                        self.experiment = Some(exp);
                    }
                    Err(err) => {
                        self.balance_error = Some(err);
                    }
                }
            }
        }
    }

    fn sync_inputs_from_equation(&mut self, eq: &BalancedEquation) {
        let mut synced = Vec::with_capacity(eq.reactants.len());
        for term in &eq.reactants {
            let canon = engine::canonical_formula(&term.formula);
            if let Some(existing) = self.remembered_inputs.get(&canon) {
                let mut cloned = existing.clone();
                if term.phase != Phase::Unknown && cloned.phase == Phase::Unknown {
                    cloned.phase = term.phase;
                }
                synced.push(cloned);
            } else {
                let phase = if term.phase == Phase::Unknown {
                    infer_phase(&canon)
                } else {
                    term.phase
                };
                synced.push(default_reactant_input(&term.formula, None, None, phase, None));
            }
        }
        self.inputs = synced;
    }

    fn load_curated_reaction(&mut self, rxn: &'static ReactionDef) {
        self.inputs = rxn
            .reactants
            .iter()
            .map(|(formula, phase_code)| {
                let phase = if phase_code.is_empty() {
                    infer_phase(formula)
                } else {
                    Phase::from_code(phase_code)
                };
                default_reactant_input(formula, None, None, phase, None)
            })
            .collect();
        for inp in &self.inputs {
            self.remembered_inputs
                .insert(engine::canonical_formula(&inp.formula), inp.clone());
        }
        self.mode = CalcMode::MixReactants;
        self.selected_reaction_id = Some(rxn.id);
        self.tab = Tab::Calculator;
        self.recompute();

        if self.active_reaction.map(|r| r.id) != Some(rxn.id) {
            let eq_text = engine::balance_species(rxn.reactants, rxn.products, rxn.reversible)
                .map(|eq| eq.format_plain(true))
                .unwrap_or_else(|_| format_def_plain(rxn));
            self.custom_eq = eq_text;
            self.custom_eq_edited = true;
            self.mode = CalcMode::CustomEquation;
            self.recompute();
            self.active_reaction = Some(rxn);
        }
        self.set_toast(format!(
            "{} {}",
            self.lang.pick("Loaded", "Încărcat"),
            self.lang.reaction_name(rxn)
        ));
    }

    fn add_quick_reactant_text(&mut self) {
        let raw = self.quick_reactant.trim().to_owned();
        if raw.is_empty() {
            return;
        }
        match engine::parse_formula(&raw) {
            Ok(parsed) => {
                let phase = parsed.phase.unwrap_or_else(|| infer_phase(&parsed.canonical));
                let lookup = substances::best_by_formula(&parsed.canonical, Some(phase));
                let label = lookup
                    .as_ref()
                    .map(|s| s.name.to_string())
                    .unwrap_or_else(|| parsed.canonical.clone());
                let substance_id = lookup.map(|s| s.id.to_string());
                let molarity = if phase == Phase::Aqueous && !is_ionic(&parsed.canonical) {
                    Some(1.0)
                } else {
                    None
                };
                self.quick_reactant.clear();
                self.handle_picker_action(PickerAction::AddReactant {
                    formula: parsed.canonical,
                    label,
                    substance_id,
                    phase,
                    molarity,
                });
            }
            Err(err) => {
                self.set_toast(format!(
                    "{}: {}",
                    self.lang.pick("Invalid formula", "Formulă invalidă"),
                    self.lang.engine_msg(&err)
                ));
            }
        }
    }

    fn handle_picker_action(&mut self, action: PickerAction) {
        match action {
            PickerAction::AddReactant {
                formula,
                label,
                substance_id,
                phase,
                molarity,
            } => {
                let canon = engine::canonical_formula(&formula);
                if canon.is_empty() {
                    return;
                }
                match self.mode {
                    CalcMode::MixReactants => {
                        if let Some(existing) = self
                            .inputs
                            .iter_mut()
                            .find(|i| engine::canonical_formula(&i.formula) == canon)
                        {
                            let concentration_changed = molarity.is_some_and(|m| {
                                existing.molarity.is_none_or(|em| (em - m).abs() > 1e-6)
                            });
                            if concentration_changed || (existing.phase != phase && phase != Phase::Unknown) {
                                existing.label = label;
                                existing.substance_id = substance_id;
                                if phase != Phase::Unknown {
                                    existing.phase = phase;
                                }
                                if let Some(m) = molarity {
                                    existing.molarity = Some(m);
                                    if matches!(existing.unit, QuantityUnit::Grams) {
                                        existing.unit = QuantityUnit::Milliliters;
                                        existing.amount = 100.0;
                                    }
                                    let msg = match self.lang {
                                        Lang::En => format!("Updated {canon} to {m:.2} M"),
                                        Lang::Ro => format!("Actualizat {canon} la {m:.2} M"),
                                    };
                                    self.set_toast(msg);
                                } else {
                                    let phase_code = existing.phase.code();
                                    self.set_toast(format!(
                                        "{} {canon} ({phase_code})",
                                        self.lang.pick("Updated", "Actualizat")
                                    ));
                                }
                                self.recompute();
                            } else {
                                let msg = match self.lang {
                                    Lang::En => format!("{canon} is already in reactants"),
                                    Lang::Ro => format!("{canon} este deja în reactanți"),
                                };
                                self.set_toast(msg);
                            }
                        } else {
                            let resolved_phase = if phase == Phase::Unknown {
                                infer_phase(&canon)
                            } else {
                                phase
                            };
                            let item = default_reactant_input(
                                &canon,
                                Some(label),
                                substance_id,
                                resolved_phase,
                                molarity,
                            );
                            let note = match self.lang {
                                Lang::En => format!(
                                    "Added {} to reactants ({} {})",
                                    item.formula,
                                    format_compact(item.amount),
                                    item.unit.label()
                                ),
                                Lang::Ro => format!(
                                    "Adăugat {} la reactanți ({} {})",
                                    item.formula,
                                    format_compact(item.amount),
                                    item.unit.label()
                                ),
                            };
                            self.inputs.push(item);
                            self.recompute();
                            self.set_toast(note);
                        }
                    }
                    CalcMode::CustomEquation => {
                        let term = format_term_with_phase(&canon, phase);
                        if append_equation_term(&mut self.custom_eq, &term, false) {
                            self.custom_eq_edited = true;
                            self.recompute();
                            let msg = match self.lang {
                                Lang::En => format!("Added {canon} to reactants"),
                                Lang::Ro => format!("Adăugat {canon} la reactanți"),
                            };
                            self.set_toast(msg);
                        } else {
                            let msg = match self.lang {
                                Lang::En => format!("{canon} is already on the reactant side"),
                                Lang::Ro => format!("{canon} este deja în partea reactanților"),
                            };
                            self.set_toast(msg);
                        }
                    }
                }
            }
            PickerAction::AddProduct { formula, phase } => {
                let canon = engine::canonical_formula(&formula);
                if canon.is_empty() {
                    return;
                }
                if self.mode == CalcMode::MixReactants {
                    self.seed_custom_from_mix();
                    self.mode = CalcMode::CustomEquation;
                }
                let resolved_phase = if phase == Phase::Unknown {
                    infer_phase(&canon)
                } else {
                    phase
                };
                let term = format_term_with_phase(&canon, resolved_phase);
                if append_equation_term(&mut self.custom_eq, &term, true) {
                    self.custom_eq_edited = true;
                    self.recompute();
                    let msg = match self.lang {
                        Lang::En => format!("Added {canon} to products"),
                        Lang::Ro => format!("Adăugat {canon} la produși"),
                    };
                    self.set_toast(msg);
                } else {
                    let msg = match self.lang {
                        Lang::En => format!("{canon} is already on the product side"),
                        Lang::Ro => format!("{canon} este deja în partea produșilor"),
                    };
                    self.set_toast(msg);
                }
            }
            PickerAction::SendToPrep { formula, molarity } => {
                let canon = engine::canonical_formula(&formula);
                self.prep_formula = canon.clone();
                if let Some(m) = molarity.filter(|m| m.is_finite() && *m > 0.0) {
                    self.prep_molarity = m;
                }
                self.tab = Tab::Tools;
                let msg = match self.lang {
                    Lang::En => format!("Loaded {canon} in Solution Prep"),
                    Lang::Ro => format!("Încărcat {canon} în Preparare soluție"),
                };
                self.set_toast(msg);
            }
            PickerAction::SendToAnalyzer { formula } => {
                let canon = engine::canonical_formula(&formula);
                self.analyzer_formula = canon.clone();
                self.tab = Tab::Tools;
                let msg = match self.lang {
                    Lang::En => format!("Loaded {canon} in Molar Mass Analyzer"),
                    Lang::Ro => format!("Încărcat {canon} în Analizator masă molară"),
                };
                self.set_toast(msg);
            }
            PickerAction::FilterReactions { formula } => {
                let canon = engine::canonical_formula(&formula);
                self.rxn_search = canon.clone();
                self.rxn_category = None;
                self.rxn_filter_ready = false;
                self.tab = Tab::Reactions;
                let msg = match self.lang {
                    Lang::En => format!("Filtered reactions for {canon}"),
                    Lang::Ro => format!("Reacții filtrate pentru {canon}"),
                };
                self.set_toast(msg);
            }
            PickerAction::InsertSymbol(sym) => match self.mode {
                CalcMode::CustomEquation => {
                    self.custom_eq.push_str(&sym);
                    self.custom_eq_edited = true;
                    self.recompute();
                    self.set_toast(format!("{} {sym}", self.lang.pick("Inserted", "Inserat")));
                }
                CalcMode::MixReactants => {
                    self.quick_reactant.push_str(&sym);
                    self.set_toast(format!("{} {sym}", self.lang.pick("Inserted", "Inserat")));
                }
            },
            PickerAction::LoadCustomEquation {
                equation,
                temp_c,
                pressure_atm,
                yield_pct,
            } => {
                if let Some(t) = temp_c.filter(|v| v.is_finite()) {
                    self.temp_c = t.clamp(-273.0, 4000.0);
                }
                if let Some(p) = pressure_atm.filter(|v| v.is_finite() && *v > 0.0) {
                    self.pressure_atm = p.clamp(0.01, 500.0);
                }
                if let Some(y) = yield_pct.filter(|v| v.is_finite()) {
                    self.yield_pct = y.clamp(0.0, 100.0);
                }
                self.custom_eq = equation;
                self.custom_eq_edited = true;
                self.mode = CalcMode::CustomEquation;
                self.tab = Tab::Calculator;
                self.recompute();
                self.set_toast(
                    self.lang
                        .pick("Loaded pinned reaction", "Reacție fixată încărcată")
                        .to_owned(),
                );
            }
            PickerAction::OpenCommunity => {
                if !cfg!(target_arch = "wasm32")
                    && substances::community_count() == 0
                    && !self.community.is_busy()
                {
                    self.pending_community_sync = true;
                }
                self.pending_auth_refresh = true;
                self.show_community_win = true;
            }
            PickerAction::OpenCreator => {
                self.pending_auth_refresh = true;
                self.show_creator_win = true;
            }
        }
    }

    fn draw_auth_strip(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let lang = self.lang;
        let busy = self.community.is_busy();
        let auth = self.community.auth().cloned();

        egui::Frame {
            fill: pal.panel_alt,
            stroke: Stroke::new(1.0_f32, pal.border),
            corner_radius: CornerRadius::same(4),
            inner_margin: Margin::same(8),
            ..Default::default()
        }
        .show(ui, |ui| {
            if let Some(sess) = auth {
                let rem = sess.daily_remaining();
                let quota_col = if rem == 0 {
                    pal.danger
                } else if rem <= 10 {
                    pal.warn
                } else {
                    pal.muted
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                    ui.label(
                        RichText::new(format!(
                            "{} @{}",
                            lang.pick("Signed in:", "Conectat:"),
                            sess.username
                        ))
                        .strong()
                        .size(11.3)
                        .color(pal.ok),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{}: {}/{} ({} {})",
                            lang.pick("24h quota", "Limită 24h"),
                            sess.daily_used,
                            sess.daily_limit,
                            rem,
                            lang.pick("left", "rămase"),
                        ))
                        .size(11.1)
                        .family(FontFamily::Monospace)
                        .color(quota_col),
                    );
                    if ui
                        .add_enabled(
                            !busy,
                            flat_button(
                                lang.pick("Sign Out", "Deconectare"),
                                pal.muted,
                                pal.panel,
                                pal.border,
                            ),
                        )
                        .clicked()
                    {
                        self.community.logout(ctx);
                    }
                });
            } else {
                ui.label(
                    RichText::new(lang.pick(
                        "Sign in or create an account to add custom substances (limit: 50 / 24h per account).",
                        "Conectează-te sau creează un cont pentru a adăuga substanțe (limită: 50 / 24h per cont).",
                    ))
                    .size(11.1)
                    .color(pal.warn),
                );
                ui.add_space(4.0);
                let mut submit_login = false;
                let mut submit_register = false;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.auth_user_buf)
                            .hint_text(lang.pick("Username (3-32)", "Utilizator (3-32)"))
                            .desired_width(138.0),
                    );
                    let pw_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.auth_pass_buf)
                            .password(true)
                            .hint_text(lang.pick("Password (6+)", "Parolă (6+)"))
                            .desired_width(132.0),
                    );
                    let creds_ok = self.auth_user_buf.trim().len() >= 3
                        && self.auth_pass_buf.len() >= 6;
                    if pw_resp.lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        && creds_ok
                        && !busy
                    {
                        submit_login = true;
                    }
                    if ui
                        .add_enabled(
                            !busy && creds_ok,
                            flat_button(
                                lang.pick("Sign In", "Conectare"),
                                pal.text,
                                pal.accent_soft,
                                pal.accent,
                            ),
                        )
                        .clicked()
                    {
                        submit_login = true;
                    }
                    if ui
                        .add_enabled(
                            !busy && creds_ok,
                            flat_button(
                                lang.pick("Create Account", "Cont nou"),
                                pal.ok,
                                pal.panel,
                                pal.ok,
                            ),
                        )
                        .clicked()
                    {
                        submit_register = true;
                    }
                });
                if submit_login {
                    self.community.login(
                        self.auth_user_buf.trim().to_owned(),
                        self.auth_pass_buf.clone(),
                        ctx,
                    );
                } else if submit_register {
                    self.community.register(
                        self.auth_user_buf.trim().to_owned(),
                        self.auth_pass_buf.clone(),
                        ctx,
                    );
                }
            }
        });
    }

    fn prepare_report_defaults(&mut self, eq: &BalancedEquation) {
        let lang = self.lang;
        self.report_opts.title = self
            .active_reaction
            .map(|r| lang.reaction_name(r).to_owned())
            .unwrap_or_else(|| eq.format_plain(false));
        self.report_filename = report_pdf::default_filename(eq);
        self.report_opts.chart_in_grams = self.chart_unit == ChartUnit::Grams;
        self.report_last_result = None;
    }

    fn export_current_pdf_report(&mut self) {
        let lang = self.lang;
        let Some(eq) = self.balanced.as_ref() else {
            let msg = lang
                .pick(
                    "No balanced equation active to export.",
                    "Nicio ecuație egalată activă de exportat.",
                )
                .to_owned();
            self.report_last_result = Some(Err(msg.clone()));
            self.set_toast(msg);
            return;
        };

        let rxn_name = self.active_reaction.map(|r| lang.reaction_name(r));
        let rxn_cat = self.active_reaction.map(|r| r.category);
        let rxn_cond = self.active_reaction.map(|r| lang.reaction_conditions(r));
        let rxn_obs = self.active_reaction.map(|r| lang.reaction_observations(r));
        let ai_out = if AI_COMPILED {
            let out = self.llm.output().trim();
            if out.is_empty() { None } else { Some(out) }
        } else {
            None
        };

        let fname = if self.report_filename.trim().is_empty() {
            report_pdf::default_filename(eq)
        } else {
            report_pdf::sanitize_filename(&self.report_filename)
        };
        self.report_filename = fname.clone();

        let pdf_bytes = report_pdf::build_pdf(&ReportInput {
            balanced: eq,
            inputs: &self.inputs,
            experiment: self.experiment.as_ref(),
            reaction_name: rxn_name,
            reaction_category: rxn_cat,
            reaction_conditions: rxn_cond,
            reaction_observations: rxn_obs,
            temp_c: self.temp_c,
            pressure_atm: self.pressure_atm,
            yield_pct: self.yield_pct,
            ai_explanation: ai_out,
            widgets: self.widgets.widgets(),
            lang,
            opts: &self.report_opts,
        });

        #[cfg(target_arch = "wasm32")]
        {
            match report_pdf::trigger_browser_download(&pdf_bytes, &fname) {
                Ok(saved_name) => {
                    let kb = pdf_bytes.len() as f64 / 1024.0;
                    let msg = match lang {
                        Lang::En => format!("Downloaded {saved_name} ({kb:.1} KB)"),
                        Lang::Ro => format!("Descărcat {saved_name} ({kb:.1} KB)"),
                    };
                    self.report_last_result = Some(Ok(msg.clone()));
                    self.set_toast(msg);
                }
                Err(err) => {
                    self.report_last_result = Some(Err(err.clone()));
                    self.set_toast(err);
                }
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir = if self.report_dir.trim().is_empty() {
                report_pdf::default_output_dir()
            } else {
                std::path::PathBuf::from(self.report_dir.trim())
            };
            match report_pdf::save_pdf_file(&pdf_bytes, &dir, &fname, self.report_open_after) {
                Ok(path) => {
                    let kb = pdf_bytes.len() as f64 / 1024.0;
                    let p_str = path.to_string_lossy().into_owned();
                    let toast = match lang {
                        Lang::En => format!("Saved PDF report ({kb:.1} KB): {fname}"),
                        Lang::Ro => format!("Raport PDF salvat ({kb:.1} KB): {fname}"),
                    };
                    self.report_last_result = Some(Ok(p_str));
                    self.set_toast(toast);
                }
                Err(err) => {
                    self.report_last_result = Some(Err(err.clone()));
                    self.set_toast(err);
                }
            }
        }
    }

    fn draw_report_window(&mut self, ctx: &egui::Context, pal: &Palette) {
        let lang = self.lang;
        let mut open = self.show_report_win;
        let mut close_clicked = false;
        let mut do_export = false;
        #[cfg(not(target_arch = "wasm32"))]
        let mut copy_saved_path: Option<String> = None;
        let has_ai_text = AI_COMPILED && !self.llm.output().trim().is_empty();
        let has_exp = self.experiment.is_some();
        let n_species = self
            .balanced
            .as_ref()
            .map(|e| e.reactants.len() + e.products.len())
            .unwrap_or(2);
        let est_pages = report_pdf::estimate_pages(&self.report_opts, n_species, has_exp);
        let screen = ctx.screen_rect();
        let win_w = if self.report_opts.advanced_mode {
            620.0_f32
        } else {
            500.0_f32
        }
        .min((screen.width() - 32.0).max(340.0));
        let inner_w = (win_w - 20.0).max(320.0);
        let scroll_h = (screen.height() * 0.36).clamp(170.0, 260.0);

        egui::Window::new(lang.pick(
            "Print-Ready Chemistry Report (PDF)",
            "Raport Chimic Gata de Tipărit (PDF)",
        ))
        .id(egui::Id::new("pdf_report_window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .constrain_to(screen.shrink(12.0))
        .min_width(win_w)
        .max_width(win_w)
        .max_height((screen.height() - 28.0).max(300.0))
        .show(ctx, |ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            // Mode selector + live page estimate pill
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                for (adv, lbl) in [
                    (false, lang.pick("Standard", "Standard")),
                    (true, lang.pick("Advanced (Search & Fine Control)", "Avansat (Căutare și Detalii)")),
                ] {
                    let active = self.report_opts.advanced_mode == adv;
                    let btn = egui::Button::new(
                        RichText::new(lbl)
                            .size(11.6)
                            .strong()
                            .color(if active { Color32::WHITE } else { pal.text }),
                    )
                    .fill(if active { pal.accent } else { pal.panel_alt })
                    .stroke(Stroke::new(1.0_f32, if active { pal.accent } else { pal.border }))
                    .corner_radius(CornerRadius::same(3))
                    .min_size(Vec2::new(0.0, 24.0));
                    if ui.add(btn).clicked() {
                        self.report_opts.advanced_mode = adv;
                    }
                }

                ui.add_space(6.0);
                let max_p = self.report_opts.max_pages.clamp(1, report_pdf::MAX_REPORT_PAGES);
                let badge_txt = match lang {
                    Lang::En => format!("~{est_pages} pp (max {max_p} / {})", report_pdf::MAX_REPORT_PAGES),
                    Lang::Ro => format!("~{est_pages} pag. (max {max_p} / {})", report_pdf::MAX_REPORT_PAGES),
                };
                badge(
                    ui,
                    &badge_txt,
                    if est_pages >= max_p { pal.warn } else { pal.ok },
                    pal.panel_alt,
                );
            });
            ui.add_space(5.0);

            let field_w = (inner_w - 115.0).max(160.0);
            egui::Grid::new("pdf_report_fields_grid")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(lang.pick("Report Title", "Titlu raport"))
                            .size(11.2)
                            .color(pal.muted),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.report_opts.title)
                            .desired_width(field_w)
                            .hint_text(lang.pick("Chemistry Experiment Report", "Raport Experiment Chimic")),
                    );
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Author / Lab", "Autor / Lab."))
                            .size(11.2)
                            .color(pal.muted),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.report_opts.author)
                            .desired_width(field_w)
                            .hint_text(lang.pick("Optional (name, class, or lab group)", "Opțional (nume, clasă sau grupă)")),
                    );
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Filename", "Nume fișier"))
                            .size(11.2)
                            .color(pal.muted),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.report_filename)
                            .font(FontId::new(11.2, FontFamily::Monospace))
                            .desired_width(field_w)
                            .hint_text("ChimSim-Report.pdf"),
                    );
                    ui.end_row();

                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        ui.label(
                            RichText::new(lang.pick("Save Folder", "Folder salvare"))
                                .size(11.2)
                                .color(pal.muted),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.report_dir)
                                .font(FontId::new(11.0, FontFamily::Monospace))
                                .desired_width(field_w),
                        );
                        ui.end_row();
                    }
                });

            ui.add_space(6.0);

            if !self.report_opts.advanced_mode {
                egui::Frame {
                    fill: pal.panel_alt,
                    stroke: Stroke::new(1.0_f32, pal.border),
                    corner_radius: CornerRadius::same(4),
                    inner_margin: Margin::symmetric(10, 7),
                    ..Default::default()
                }
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(lang.pick("SECTIONS INCLUDED (HIGH-CONTRAST PRINT)", "SECȚIUNI INCLUSE (CONTRAST RIDICAT)"))
                            .size(10.0)
                            .strong()
                            .color(pal.muted),
                    );
                    ui.add_space(3.0);
                    ui.columns(2, |cols| {
                        cols[0].add_enabled(
                            has_exp,
                            egui::Checkbox::new(
                                &mut self.report_opts.include_energetics,
                                lang.pick("Energetics & KPI readouts", "Energetică și indicatori KPI"),
                            ),
                        );
                        cols[0].add_enabled(
                            has_exp,
                            egui::Checkbox::new(
                                &mut self.report_opts.include_stoich,
                                lang.pick("Stoichiometry & mass table", "Tabel stoechiometrie și masă"),
                            ),
                        );
                        cols[0].add_enabled(
                            has_exp,
                            egui::Checkbox::new(
                                &mut self.report_opts.include_diagrams,
                                lang.pick("Vector charts (bars + energy)", "Diagrame vectoriale (bare + energie)"),
                            ),
                        );

                        cols[1].checkbox(
                            &mut self.report_opts.include_hazards,
                            lang.pick("Reagent safety & hazards", "Siguranță și pericole reactivi"),
                        );
                        cols[1].add_enabled(
                            has_ai_text,
                            egui::Checkbox::new(
                                &mut self.report_opts.include_ai,
                                if has_ai_text {
                                    lang.pick("AI explanation", "Explicație AI")
                                } else {
                                    lang.pick("AI explanation (run AI first)", "Explicație AI (rulează AI întâi)")
                                },
                            ),
                        );
                        cols[1].checkbox(
                            &mut self.report_opts.include_widgets,
                            lang.pick("Lab notes & widget tables", "Notițe și widgeturi laborator"),
                        );
                    });

                    ui.add_space(5.0);
                    ui.checkbox(
                        &mut self.report_opts.ink_saving,
                        lang.pick(
                            "Ink-saving mode (eco print, hollow headers & no background fills)",
                            "Mod economie cerneală (tipărire eco, fără fundaluri colorate)",
                        ),
                    );

                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        ui.add_space(4.0);
                        ui.checkbox(
                            &mut self.report_open_after,
                            lang.pick(
                                "Open PDF automatically in system viewer after saving",
                                "Deschide automat PDF-ul după salvare",
                            ),
                        );
                    }
                });
            } else {
                // Presets + Max Page Cap + Search Bar
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    ui.label(RichText::new(lang.pick("Presets:", "Presetări:")).size(11.0).color(pal.muted));
                    let t = self.report_opts.title.clone();
                    let a = self.report_opts.author.clone();
                    let n = self.report_opts.extra_notes.clone();

                    let std_p = ReportOptions::preset_standard();
                    let max_p_def = ReportOptions::preset_exhaustive(String::new(), String::new(), String::new());
                    let bw_p = ReportOptions::preset_bw_print(String::new(), String::new(), String::new());
                    let eco_p = ReportOptions::preset_ink_saver(String::new(), String::new(), String::new());
                    let min_p = ReportOptions::preset_minimal(String::new(), String::new(), String::new());

                    let preset_btn = |ui: &mut egui::Ui, lbl: &str, active: bool| -> bool {
                        let btn = if active {
                            flat_button(lbl, pal.accent, pal.accent_soft, pal.accent)
                        } else {
                            flat_button(lbl, pal.text, pal.panel_alt, pal.border)
                        };
                        ui.add(btn).clicked()
                    };

                    if preset_btn(
                        ui,
                        lang.pick("Standard", "Standard"),
                        self.report_opts.same_profile(&std_p),
                    ) {
                        self.report_opts = ReportOptions {
                            title: t.clone(),
                            author: a.clone(),
                            extra_notes: n.clone(),
                            advanced_mode: true,
                            ..std_p
                        };
                    }
                    if preset_btn(
                        ui,
                        lang.pick("Everything (Max Detail)", "Totul (Detaliu Maxim)"),
                        self.report_opts.same_profile(&max_p_def),
                    ) {
                        self.report_opts = ReportOptions::preset_exhaustive(t.clone(), a.clone(), n.clone());
                    }
                    if preset_btn(
                        ui,
                        lang.pick("B&W Laser Crisp", "Alb-Negru Laser"),
                        self.report_opts.same_profile(&bw_p),
                    ) {
                        self.report_opts = ReportOptions::preset_bw_print(t.clone(), a.clone(), n.clone());
                    }
                    if preset_btn(
                        ui,
                        lang.pick("Ink Saver (Eco)", "Economie Cerneală"),
                        self.report_opts.same_profile(&eco_p),
                    ) {
                        self.report_opts = ReportOptions::preset_ink_saver(t.clone(), a.clone(), n.clone());
                    }
                    if preset_btn(
                        ui,
                        lang.pick("Minimal (1 pg)", "Minimal (1 pag.)"),
                        self.report_opts.same_profile(&min_p),
                    ) {
                        self.report_opts = ReportOptions::preset_minimal(t, a, n);
                    }

                    ui.separator();
                    ui.label(RichText::new(lang.pick("Max pages:", "Max pag.:")).size(11.0).color(pal.muted));
                    let mut mp = self.report_opts.max_pages.clamp(1, report_pdf::MAX_REPORT_PAGES);
                    if ui
                        .add(
                            egui::DragValue::new(&mut mp)
                                .range(1..=report_pdf::MAX_REPORT_PAGES)
                                .speed(1.0),
                        )
                        .changed()
                    {
                        self.report_opts.max_pages = mp;
                    }
                });

                ui.add_space(4.0);
                // Search Bar across all Advanced PDF options
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.report_search)
                            .desired_width((inner_w - 72.0).max(160.0))
                            .hint_text(lang.pick(
                                "Search options (e.g. ink, sweep, element, B&W, charge, gas, SDS, related)...",
                                "Caută opțiuni (ex. cerneală, element, alb-negru, sarcină, gaz, FDS)...",
                            )),
                    );
                    if ui
                        .add_enabled(
                            !self.report_search.is_empty(),
                            flat_button(lang.pick("Clear", "Golește"), pal.muted, pal.panel_alt, pal.border),
                        )
                        .clicked()
                    {
                        self.report_search.clear();
                    }
                });

                ui.add_space(4.0);
                let q_norm = i18n::fold_diacritics(self.report_search.trim()).to_lowercase();
                let matches_q = |en: &str, ro: &str, kw: &str| -> bool {
                    if q_norm.is_empty() {
                        return true;
                    }
                    let hay = format!("{} {} {}", en, ro, kw);
                    let hay_fold = i18n::fold_diacritics(&hay).to_lowercase();
                    q_norm.split_whitespace().all(|tok| hay_fold.contains(tok))
                };

                let mut matched_opts = 0usize;
                let total_opts = 57usize;
                let list_w = (inner_w - 28.0).max(260.0);

                egui::Frame {
                    fill: pal.panel_alt,
                    stroke: Stroke::new(1.0_f32, pal.border),
                    corner_radius: CornerRadius::same(4),
                    inner_margin: Margin::symmetric(8, 6),
                    ..Default::default()
                }
                .show(ui, |ui| {
                    ScrollArea::vertical()
                        .id_salt("pdf_adv_opts_scroll")
                        .max_height(scroll_h)
                        .auto_shrink([true, false])
                        .show(ui, |ui| {
                            ui.set_min_width(list_w);
                            ui.set_max_width(list_w);
                            let opts = &mut self.report_opts;

                            // Helper to draw searchable checkbox
                            let adv_chk = |ui: &mut egui::Ui,
                                           matched: &mut usize,
                                           flag: &mut bool,
                                           enabled: bool,
                                           en: &str,
                                           ro: &str,
                                           kw: &str| {
                                if matches_q(en, ro, kw) {
                                    *matched += 1;
                                    ui.add_enabled(enabled, egui::Checkbox::new(flag, lang.pick(en, ro)));
                                }
                            };

                            // Helper to draw searchable step selector without forcing window width expansion
                            let adv_steps = |ui: &mut egui::Ui,
                                             matched: &mut usize,
                                             val: &mut usize,
                                             choices: &[usize],
                                             enabled: bool,
                                             en: &str,
                                             ro: &str,
                                             kw: &str| {
                                if !matches_q(en, ro, kw) {
                                    return;
                                }
                                *matched += 1;
                                ui.add_enabled_ui(enabled, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                                        ui.label(RichText::new(lang.pick(en, ro)).size(11.2).color(pal.text));
                                        for &c in choices {
                                            let active = *val == c;
                                            let lbl = if c == 0 {
                                                lang.pick("Off", "Oprit").to_owned()
                                            } else {
                                                c.to_string()
                                            };
                                            let b = egui::Button::new(
                                                RichText::new(&lbl)
                                                    .size(10.5)
                                                    .color(if active { Color32::WHITE } else { pal.muted }),
                                            )
                                            .fill(if active { pal.accent } else { pal.panel })
                                            .stroke(Stroke::new(1.0_f32, if active { pal.accent } else { pal.border }))
                                            .corner_radius(CornerRadius::same(2))
                                            .min_size(Vec2::new(26.0, 18.0));
                                            if ui.add(b).clicked() {
                                                *val = c;
                                            }
                                        }
                                    });
                                });
                            };

                            let draw_grp = |ui: &mut egui::Ui, en: &str, ro: &str| {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(lang.pick(en, ro))
                                        .size(10.4)
                                        .strong()
                                        .color(pal.accent),
                                );
                            };

                            // Group 1: Contrast, Print Typography & Page Layout
                            if [
                                ("Ultra-High Contrast B&W Laser Monochrome", "Monocrom Alb-Negru Laser Contrast Maxim", "contrast monochrome bw laser print ink"),
                                ("Ink-Saving Eco Mode (hollow headers & charts, no background fills)", "Mod Economie Cerneală (antete și grafice contur, fără fundaluri)", "ink saving eco toner draft save contrast print fill"),
                                ("Full cell grid borders on all tables", "Borduri complete celule pe toate tabelele", "grid borders table lines"),
                                ("Compact dense margins (more rows per page)", "Margini compacte dense (mai multe rânduri/pagină)", "compact dense margins spacing"),
                                ("Large Print font scale (+16% readability)", "Font mare (+16% lizibilitate)", "large print font readability accessibility"),
                                ("Repeat T / P / timestamp on every page header", "Repetă T / P / data în antetul fiecărei pagini", "running header timestamp repeat"),
                                ("Add Verification & Signature sign-off block", "Bloc semnături și verificare laborator", "signature verification instructor lab"),
                            ].iter().any(|(e, r, k)| matches_q(e, r, k)) {
                                draw_grp(ui, "1. CONTRAST, PRINT TYPOGRAPHY & PAGE LAYOUT", "1. CONTRAST, TIPOGRAFIE ȘI PAGINARE");
                                adv_chk(ui, &mut matched_opts, &mut opts.monochrome_bw, true, "Ultra-High Contrast B&W Laser Monochrome", "Monocrom Alb-Negru Laser Contrast Maxim", "contrast monochrome bw laser print ink");
                                adv_chk(ui, &mut matched_opts, &mut opts.ink_saving, true, "Ink-Saving Eco Mode (hollow headers & charts, no background fills)", "Mod Economie Cerneală (antete și grafice contur, fără fundaluri)", "ink saving eco toner draft save contrast print fill");
                                adv_chk(ui, &mut matched_opts, &mut opts.table_grid_borders, true, "Full cell grid borders on all tables", "Borduri complete celule pe toate tabelele", "grid borders table lines");
                                adv_chk(ui, &mut matched_opts, &mut opts.compact_margins, true, "Compact dense margins (more rows per page)", "Margini compacte dense (mai multe rânduri/pagină)", "compact dense margins spacing");
                                adv_chk(ui, &mut matched_opts, &mut opts.large_print, true, "Large Print font scale (+16% readability)", "Font mare (+16% lizibilitate)", "large print font readability accessibility");
                                adv_chk(ui, &mut matched_opts, &mut opts.repeat_masthead_meta, true, "Repeat T / P / timestamp on every page header", "Repetă T / P / data în antetul fiecărei pagini", "running header timestamp repeat");
                                adv_chk(ui, &mut matched_opts, &mut opts.show_signature_block, true, "Add Verification & Signature sign-off block", "Bloc semnături și verificare laborator", "signature verification instructor lab");
                            }

                            // Group 2: Equation & Stoichiometric Identities
                            if [
                                ("Include Balanced Equation card", "Include cardul Ecuație Egalată", "equation balanced formula"),
                                ("Show Temperature, Pressure & Yield line", "Afișează linie Temperatură, Presiune și Randament", "temperature pressure yield conditions"),
                                ("Show Reaction Category, Catalog Conditions & Observations", "Afișează Categorie, Condiții și Observații", "category observations catalog"),
                                ("Show Underdetermined DOF / Nullspace math note", "Afișează notă matematică DOF / sistem nedeterminat", "dof nullspace math"),
                                ("List full chemical names under equation", "Listează numele complete ale speciilor sub ecuație", "species names chemicals formula"),
                                ("Charge Balance Verification (LHS vs RHS charge)", "Verificare Bilanț Sarcină Electrică (LHS vs RHS)", "charge ionic redox conservation"),
                                ("Molar Equivalence Ratio Matrix (mol col / mol row)", "Matrice Rapoarte de Echivalență Molară", "ratio matrix molar equivalence"),
                            ].iter().any(|(e, r, k)| matches_q(e, r, k)) {
                                draw_grp(ui, "2. BALANCED EQUATION, CHARGES & RATIO MATRIX", "2. ECUAȚIE EGALATĂ, SARCINI ȘI MATRICE RAPOARTE");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_equation_section, true, "Include Balanced Equation card", "Include cardul Ecuație Egalată", "equation balanced formula");
                                adv_chk(ui, &mut matched_opts, &mut opts.eq_show_conditions, opts.include_equation_section, "Show Temperature, Pressure & Yield line", "Afișează linie Temperatură, Presiune și Randament", "temperature pressure yield conditions");
                                adv_chk(ui, &mut matched_opts, &mut opts.eq_show_category_obs, opts.include_equation_section, "Show Reaction Category, Catalog Conditions & Observations", "Afișează Categorie, Condiții și Observații", "category observations catalog");
                                adv_chk(ui, &mut matched_opts, &mut opts.eq_show_dof_note, opts.include_equation_section, "Show Underdetermined DOF / Nullspace math note", "Afișează notă matematică DOF / sistem nedeterminat", "dof nullspace math");
                                adv_chk(ui, &mut matched_opts, &mut opts.eq_show_species_names, opts.include_equation_section, "List full chemical names under equation", "Listează numele complete ale speciilor sub ecuație", "species names chemicals formula");
                                adv_chk(ui, &mut matched_opts, &mut opts.eq_show_ionic_charges, opts.include_equation_section, "Charge Balance Verification (LHS vs RHS charge)", "Verificare Bilanț Sarcină Electrică (LHS vs RHS)", "charge ionic redox conservation");
                                adv_chk(ui, &mut matched_opts, &mut opts.eq_show_stoich_ratios, opts.include_equation_section, "Molar Equivalence Ratio Matrix (mol col / mol row)", "Matrice Rapoarte de Echivalență Molară", "ratio matrix molar equivalence");
                            }

                            // Group 3: Experimental KPIs & Thermodynamics
                            if [
                                ("Include Experimental KPIs & Energetics strip", "Include secțiunea KPI Energetică", "kpi energetics thermo"),
                                ("KPI: Limiting Reagent", "KPI: Reactant Limitant", "limiting reagent"),
                                ("KPI: Reaction Extent xi (mol)", "KPI: Avansare Reacție xi (mol)", "extent xi moles"),
                                ("KPI: Standard Enthalpy dH°", "KPI: Entalpie Standard dH°", "enthalpy dh thermo"),
                                ("KPI: Total Heat q (kJ)", "KPI: Căldură Totală q (kJ)", "heat q exothermic endothermic"),
                                ("KPI: Total Gas Evolved (L)", "KPI: Gaz Degajat Total (L)", "gas volume"),
                                ("KPI: Estimated Aqueous dT & Final pH", "KPI: Estimare dT și pH Final", "ph delta temperature aqueous"),
                                ("KPI: Gibbs dG°, Entropy dS° & Keq estimate", "KPI: Energie Gibbs dG°, Entropie dS° și Keq", "gibbs dg entropy ds keq equilibrium"),
                                ("Show Experimental Warnings box", "Afișează caseta de Avertizări Experimentale", "warnings alerts notes"),
                                ("Heat Energy Unit Conversion Strip (kJ, J, kcal, Wh, BTU)", "Conversii Unități Energie (kJ, J, kcal, Wh, BTU)", "conversions kcal joule btu wh"),
                            ].iter().any(|(e, r, k)| matches_q(e, r, k)) {
                                draw_grp(ui, "3. EXPERIMENTAL KPIs, THERMODYNAMICS & UNITS", "3. INDICATORI KPI, TERMODINAMICĂ ȘI UNITĂȚI");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_energetics, has_exp, "Include Experimental KPIs & Energetics strip", "Include secțiunea KPI Energetică", "kpi energetics thermo");
                                let en_kpi = has_exp && opts.include_energetics;
                                adv_chk(ui, &mut matched_opts, &mut opts.kpi_limiting, en_kpi, "KPI: Limiting Reagent", "KPI: Reactant Limitant", "limiting reagent");
                                adv_chk(ui, &mut matched_opts, &mut opts.kpi_extent, en_kpi, "KPI: Reaction Extent xi (mol)", "KPI: Avansare Reacție xi (mol)", "extent xi moles");
                                adv_chk(ui, &mut matched_opts, &mut opts.kpi_enthalpy, en_kpi, "KPI: Standard Enthalpy dH°", "KPI: Entalpie Standard dH°", "enthalpy dh thermo");
                                adv_chk(ui, &mut matched_opts, &mut opts.kpi_heat_q, en_kpi, "KPI: Total Heat q (kJ)", "KPI: Căldură Totală q (kJ)", "heat q exothermic endothermic");
                                adv_chk(ui, &mut matched_opts, &mut opts.kpi_gas_vol, en_kpi, "KPI: Total Gas Evolved (L)", "KPI: Gaz Degajat Total (L)", "gas volume");
                                adv_chk(ui, &mut matched_opts, &mut opts.kpi_aqueous_tp, en_kpi, "KPI: Estimated Aqueous dT & Final pH", "KPI: Estimare dT și pH Final", "ph delta temperature aqueous");
                                adv_chk(ui, &mut matched_opts, &mut opts.kpi_gibbs_entropy, en_kpi, "KPI: Gibbs dG°, Entropy dS° & Keq estimate", "KPI: Energie Gibbs dG°, Entropie dS° și Keq", "gibbs dg entropy ds keq equilibrium");
                                adv_chk(ui, &mut matched_opts, &mut opts.kpi_warnings, en_kpi, "Show Experimental Warnings box", "Afișează caseta de Avertizări Experimentale", "warnings alerts notes");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_heat_unit_conversions, en_kpi, "Heat Energy Unit Conversion Strip (kJ, J, kcal, Wh, BTU)", "Conversii Unități Energie (kJ, J, kcal, Wh, BTU)", "conversions kcal joule btu wh");
                            }

                            // Group 4: Stoichiometry, Atom & Phase Audits
                            if [
                                ("Include Main Stoichiometry & Mass Balance Table", "Include Tabel Principal Stoechiometrie și Masă", "stoichiometry table mass balance"),
                                ("Stoich Columns: Initial (mol, g)", "Coloane Stoech.: Inițial (mol, g)", "initial moles grams"),
                                ("Stoich Columns: Change d(mol)", "Coloane Stoech.: Variație d(mol)", "delta change reaction"),
                                ("Stoich Columns: Final (mol, g)", "Coloane Stoech.: Final (mol, g)", "final output moles grams"),
                                ("Mass Conservation Verification Footer", "Subsol Verificare Conservarea Masei", "conservation mass in out"),
                                ("Theoretical (100%) vs Actual Yield Comparison Table", "Tabel Comparativ Randament Teoretic (100%) vs Real", "theoretical actual yield loss"),
                                ("Element-by-Element Atom & Mass Conservation Audit", "Audit Conservare Atomică și de Masă pe Element", "atom audit conservation balance elements"),
                                ("Gas Phase Table: V(T,P), V_STP, Partial P (kPa), Mole Frac, Density", "Tabel Fază Gazoasă: V(T,P), V_CN, P Parțială, Densitate", "gas stp partial pressure density mole fraction"),
                                ("Aqueous Speciation & Init/Final Molarity [M] Table", "Speciație Apoasă și Molaritate Inițială/Finală [M]", "aqueous molarity concentration speciation"),
                            ].iter().any(|(e, r, k)| matches_q(e, r, k)) {
                                draw_grp(ui, "4. STOICHIOMETRY, ATOM AUDITS & PHASE ANALYSIS", "4. STOECHIOMETRIE, AUDIT ATOMIC ȘI FAZE");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_stoich, has_exp, "Include Main Stoichiometry & Mass Balance Table", "Include Tabel Principal Stoechiometrie și Masă", "stoichiometry table mass balance");
                                let en_st = has_exp && opts.include_stoich;
                                adv_chk(ui, &mut matched_opts, &mut opts.stoich_show_initial, en_st, "Stoich Columns: Initial (mol, g)", "Coloane Stoech.: Inițial (mol, g)", "initial moles grams");
                                adv_chk(ui, &mut matched_opts, &mut opts.stoich_show_delta, en_st, "Stoich Columns: Change d(mol)", "Coloane Stoech.: Variație d(mol)", "delta change reaction");
                                adv_chk(ui, &mut matched_opts, &mut opts.stoich_show_final, en_st, "Stoich Columns: Final (mol, g)", "Coloane Stoech.: Final (mol, g)", "final output moles grams");
                                adv_chk(ui, &mut matched_opts, &mut opts.stoich_show_mass_footer, en_st, "Mass Conservation Verification Footer", "Subsol Verificare Conservarea Masei", "conservation mass in out");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_stoich_theoretical_diff, has_exp, "Theoretical (100%) vs Actual Yield Comparison Table", "Tabel Comparativ Randament Teoretic (100%) vs Real", "theoretical actual yield loss");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_atom_balance_audit, true, "Element-by-Element Atom & Mass Conservation Audit", "Audit Conservare Atomică și de Masă pe Element", "atom audit conservation balance elements");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_gas_analysis, has_exp, "Gas Phase Table: V(T,P), V_STP, Partial P (kPa), Mole Frac, Density", "Tabel Fază Gazoasă: V(T,P), V_CN, P Parțială, Densitate", "gas stp partial pressure density mole fraction");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_solution_prep_notes, has_exp, "Aqueous Speciation & Init/Final Molarity [M] Table", "Speciație Apoasă și Molaritate Inițială/Finală [M]", "aqueous molarity concentration speciation");
                            }

                            // Group 5: Vector Diagrams
                            if [
                                ("Include Vector Diagrams section", "Include secțiunea Diagrame Vectoriale", "diagrams charts vector"),
                                ("Render BOTH Moles & Grams stoichiometry bar charts", "Include AMBELE grafice de bare (moli și grame)", "both moles grams bars chart"),
                                ("Plot primary bar chart in Grams (instead of Moles)", "Grafic principal în Grame (în loc de Moli)", "grams bars units chart"),
                                ("Reaction Energy Coordinate curve (Ea & dH°)", "Diagramă Energetică a Reacției (Ea și dH°)", "energy coordinate profile curve"),
                                ("Elemental Mass % Stacked Composition Chart per species", "Grafic Compoziție Procentuală Elementală per specie", "stacked elemental percent chart"),
                                ("Product Yield vs Reaction Yield % Curve", "Grafic Masă Produs vs Randament %", "yield curve plot response"),
                            ].iter().any(|(e, r, k)| matches_q(e, r, k)) {
                                draw_grp(ui, "5. VECTOR DIAGRAMS & PLOTS", "5. DIAGRAME VECTORIALE ȘI GRAFICE");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_diagrams, has_exp, "Include Vector Diagrams section", "Include secțiunea Diagrame Vectoriale", "diagrams charts vector");
                                let en_dg = has_exp && opts.include_diagrams;
                                adv_chk(ui, &mut matched_opts, &mut opts.diag_include_both_mol_and_g, en_dg, "Render BOTH Moles & Grams stoichiometry bar charts", "Include AMBELE grafice de bare (moli și grame)", "both moles grams bars chart");
                                adv_chk(ui, &mut matched_opts, &mut opts.chart_in_grams, en_dg && !opts.diag_include_both_mol_and_g, "Plot primary bar chart in Grams (instead of Moles)", "Grafic principal în Grame (în loc de Moli)", "grams bars units chart");
                                adv_chk(ui, &mut matched_opts, &mut opts.diag_energy_profile, en_dg, "Reaction Energy Coordinate curve (Ea & dH°)", "Diagramă Energetică a Reacției (Ea și dH°)", "energy coordinate profile curve");
                                adv_chk(ui, &mut matched_opts, &mut opts.diag_element_composition_bars, en_dg, "Elemental Mass % Stacked Composition Chart per species", "Grafic Compoziție Procentuală Elementală per specie", "stacked elemental percent chart");
                                adv_chk(ui, &mut matched_opts, &mut opts.diag_equivalence_curve, en_dg, "Product Yield vs Reaction Yield % Curve", "Grafic Masă Produs vs Randament %", "yield curve plot response");
                            }

                            // Group 6: Parametric Multi-Page Sweeps
                            if [
                                ("Yield Sensitivity Sweep (1%..100%) rows", "Analiză Sensibilitate Randament (1%..100%) rânduri", "sweep yield sensitivity multi page rows"),
                                ("Isobaric Temperature Sweep (0..250 °C) rows", "Analiză Izobară Temperatură (0..250 °C) rânduri", "sweep temperature isobaric kelvin gas rows"),
                                ("Isothermal Pressure Sweep (0.25..10 atm) rows", "Analiză Izotermă Presiune (0.25..10 atm) rânduri", "sweep pressure isothermal bar kpa rows"),
                                ("Equivalence / Titration Curve (0.1x..2.0x reactant) rows", "Curbă Echivalență / Titrare (0.1x..2.0x reactant) rânduri", "sweep titration equivalence limiting curve"),
                                ("Batch Scale-Up Schedule (0.1x..100x mass/heat) rows", "Scalare Șarjă (0.1x..100x masă/căldură) rânduri", "sweep scaleup reactor batch heat duty"),
                            ].iter().any(|(e, r, k)| matches_q(e, r, k)) {
                                draw_grp(ui, "6. PARAMETRIC SWEEPS & SENSITIVITY TABLES (MULTI-PAGE)", "6. ANALIZE PARAMETRICE ȘI TABELE MULTI-PAGINĂ");
                                adv_steps(ui, &mut matched_opts, &mut opts.sweep_yield_steps, &[0, 10, 50, 100, 250, 500], has_exp, "Yield Sensitivity Sweep (1%..100%) rows", "Analiză Sensibilitate Randament (1%..100%) rânduri", "sweep yield sensitivity multi page rows");
                                adv_steps(ui, &mut matched_opts, &mut opts.sweep_temp_steps, &[0, 10, 50, 100, 250, 500], has_exp, "Isobaric Temperature Sweep (0..250 °C) rows", "Analiză Izobară Temperatură (0..250 °C) rânduri", "sweep temperature isobaric kelvin gas rows");
                                adv_steps(ui, &mut matched_opts, &mut opts.sweep_pressure_steps, &[0, 10, 50, 100, 250, 500], has_exp, "Isothermal Pressure Sweep (0.25..10 atm) rows", "Analiză Izotermă Presiune (0.25..10 atm) rânduri", "sweep pressure isothermal bar kpa rows");
                                adv_steps(ui, &mut matched_opts, &mut opts.sweep_equiv_steps, &[0, 10, 50, 100, 250, 500], has_exp && !self.inputs.is_empty(), "Equivalence / Titration Curve (0.1x..2.0x reactant) rows", "Curbă Echivalență / Titrare (0.1x..2.0x reactant) rânduri", "sweep titration equivalence limiting curve");
                                adv_steps(ui, &mut matched_opts, &mut opts.sweep_scale_steps, &[0, 10, 25, 50, 100, 250], has_exp, "Batch Scale-Up Schedule (0.1x..100x mass/heat) rows", "Scalare Șarjă (0.1x..100x masă/căldură) rânduri", "sweep scaleup reactor batch heat duty");
                            }

                            // Group 7: Elements, Substances, Safety & Related Network
                            if [
                                ("Elemental Mass Breakdown tables per reactant/product", "Compoziție Masică Elementală per reactant/produs", "elemental composition mass percent breakdown"),
                                ("Full IUPAC Periodic Element Dossiers (Z, e-, EN, radii, IE1, summary)", "Fișe Tehnice IUPAC Elemente Participante", "iupac element dossier periodic electronegativity ionization discovery"),
                                ("Compact Reagent Safety & Hazards summary table", "Tabel Rezumat Proprietăți și Pericole Reactivi", "safety hazards summary table"),
                                ("Deep Substance Reference Sheets (dHf°, S°, mp/bp, pKa/pKb, aliases, notes)", "Fișe Detaliate Substanțe (dHf°, S°, mp/bp, pKa/pKb, note)", "substance dossier reference thermodynamic aliases"),
                                ("Individual Per-Reagent SDS Safety & Handling Cards", "Fișe Individuale de Siguranță și Manipulare FDS", "sds safety handling ppe cards"),
                                ("Related Catalog Reaction Pathways (shared participants)", "Reacții Înrudite din Catalog (participanți comuni)", "related reactions catalog network cross reference multi page"),
                            ].iter().any(|(e, r, k)| matches_q(e, r, k)) {
                                draw_grp(ui, "7. ELEMENTAL DOSSIERS, SUBSTANCE SHEETS & RELATED NETWORK", "7. FIȘE ELEMENTE, SUBSTANȚE, FDS ȘI REACȚII ÎNRUDITE");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_formula_element_breakdown, true, "Elemental Mass Breakdown tables per reactant/product", "Compoziție Masică Elementală per reactant/produs", "elemental composition mass percent breakdown");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_element_dossiers, true, "Full IUPAC Periodic Element Dossiers (Z, e-, EN, radii, IE1, summary)", "Fișe Tehnice IUPAC Elemente Participante", "iupac element dossier periodic electronegativity ionization discovery");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_hazards, true, "Compact Reagent Safety & Hazards summary table", "Tabel Rezumat Proprietăți și Pericole Reactivi", "safety hazards summary table");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_substance_dossiers, true, "Deep Substance Reference Sheets (dHf°, S°, mp/bp, pKa/pKb, aliases, notes)", "Fișe Detaliate Substanțe (dHf°, S°, mp/bp, pKa/pKb, note)", "substance dossier reference thermodynamic aliases");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_sds_safety_cards, true, "Individual Per-Reagent SDS Safety & Handling Cards", "Fișe Individuale de Siguranță și Manipulare FDS", "sds safety handling ppe cards");
                                adv_steps(ui, &mut matched_opts, &mut opts.related_reactions_limit, &[0, 25, 100, 500, 1500], true, "Related Catalog Reaction Pathways (shared participants)", "Reacții Înrudite din Catalog (participanți comuni)", "related reactions catalog network cross reference multi page");
                            }

                            // Group 8: AI & Lab Widgets
                            if [
                                ("Include AI Reaction Explanation box", "Include Explicația AI a Reacției", "ai explanation qwen llm"),
                                ("Include Lab Widgets section", "Include secțiunea Widgeturi Laborator", "widgets notebook sidebar"),
                                ("Widgets: Custom Data Tables", "Widgeturi: Tabele de Date", "widget data table rows"),
                                ("Widgets: Lab Notes", "Widgeturi: Notițe de Laborator", "widget notes text"),
                                ("Widgets: Safety / Procedure Checklists", "Widgeturi: Liste de Verificare", "widget checklists todo"),
                                ("Widgets: Quick Reagents Inventory Rack", "Widgeturi: Raft Reactivi Rapizi", "widget reagents inventory molarity"),
                                ("Widgets: Pinned Reactions List", "Widgeturi: Reacții Fixate", "widget pinned reactions"),
                            ].iter().any(|(e, r, k)| matches_q(e, r, k)) {
                                draw_grp(ui, "8. AI EXPLANATION & LAB WIDGETS", "8. EXPLICAȚIE AI ȘI WIDGETURI LABORATOR");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_ai, has_ai_text, "Include AI Reaction Explanation box", "Include Explicația AI a Reacției", "ai explanation qwen llm");
                                adv_chk(ui, &mut matched_opts, &mut opts.include_widgets, true, "Include Lab Widgets section", "Include secțiunea Widgeturi Laborator", "widgets notebook sidebar");
                                let en_w = opts.include_widgets;
                                adv_chk(ui, &mut matched_opts, &mut opts.widget_include_tables, en_w, "Widgets: Custom Data Tables", "Widgeturi: Tabele de Date", "widget data table rows");
                                adv_chk(ui, &mut matched_opts, &mut opts.widget_include_notes, en_w, "Widgets: Lab Notes", "Widgeturi: Notițe de Laborator", "widget notes text");
                                adv_chk(ui, &mut matched_opts, &mut opts.widget_include_checklists, en_w, "Widgets: Safety / Procedure Checklists", "Widgeturi: Liste de Verificare", "widget checklists todo");
                                adv_chk(ui, &mut matched_opts, &mut opts.widget_include_reagents, en_w, "Widgets: Quick Reagents Inventory Rack", "Widgeturi: Raft Reactivi Rapizi", "widget reagents inventory molarity");
                                adv_chk(ui, &mut matched_opts, &mut opts.widget_include_pinned, en_w, "Widgets: Pinned Reactions List", "Widgeturi: Reacții Fixate", "widget pinned reactions");
                            }

                            if matched_opts == 0 {
                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(lang.pick(
                                        "No report options match your search filter.",
                                        "Nicio opțiune de raport nu corespunde filtrului.",
                                    ))
                                    .size(11.5)
                                    .color(pal.muted),
                                );
                            }
                        });
                });

                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(match lang {
                            Lang::En => format!("Showing {matched_opts} / {total_opts} precision options"),
                            Lang::Ro => format!("Afișate {matched_opts} / {total_opts} opțiuni detaliate"),
                        })
                        .size(10.6)
                        .color(pal.muted),
                    );
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        ui.add_space(10.0);
                        ui.checkbox(
                            &mut self.report_open_after,
                            lang.pick("Open PDF after save", "Deschide PDF după salvare"),
                        );
                    }
                });
            }

            ui.add_space(5.0);
            ui.label(
                RichText::new(lang.pick(
                    "Additional Notes / Conclusions (optional)",
                    "Note suplimentare / Concluzii (opțional)",
                ))
                .size(11.0)
                .color(pal.muted),
            );
            ui.add(
                egui::TextEdit::multiline(&mut self.report_opts.extra_notes)
                    .desired_rows(2)
                    .desired_width(inner_w)
                    .hint_text(lang.pick(
                        "Procedure observations, error analysis, teacher remarks...",
                        "Observații experimentale, analiza erorilor, concluzii...",
                    )),
            );

            if let Some(res) = &self.report_last_result {
                ui.add_space(5.0);
                match res {
                    Ok(info) => {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(if cfg!(target_arch = "wasm32") {
                                    info.clone()
                                } else {
                                    format!("{}: {info}", lang.pick("Saved", "Salvat"))
                                })
                                .size(11.0)
                                .color(pal.ok),
                            );
                            #[cfg(not(target_arch = "wasm32"))]
                            if ui
                                .add(flat_button(
                                    lang.pick("Copy path", "Copiază calea"),
                                    pal.text,
                                    pal.panel_alt,
                                    pal.border,
                                ))
                                .clicked()
                            {
                                copy_saved_path = Some(info.clone());
                            }
                        });
                    }
                    Err(err) => {
                        ui.label(RichText::new(err).size(11.0).color(pal.danger));
                    }
                }
            }

            ui.add_space(7.0);
            ui.allocate_ui_with_layout(
                Vec2::new(inner_w, 30.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let primary_lbl = if cfg!(target_arch = "wasm32") {
                        lang.pick("Generate & Download PDF", "Generează și Descarcă PDF")
                    } else {
                        lang.pick("Generate & Save PDF", "Generează și Salvează PDF")
                    };
                    let gen_btn = egui::Button::new(
                        RichText::new(primary_lbl).size(12.2).strong().color(Color32::WHITE),
                    )
                    .fill(pal.ok)
                    .stroke(Stroke::new(1.0_f32, pal.ok))
                    .corner_radius(CornerRadius::same(4))
                    .min_size(Vec2::new(190.0, 28.0));

                    if ui.add_enabled(self.balanced.is_some(), gen_btn).clicked() {
                        do_export = true;
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(flat_button(
                                lang.pick("Close", "Închide"),
                                pal.muted,
                                pal.panel_alt,
                                pal.border,
                            ))
                            .clicked()
                        {
                            close_clicked = true;
                        }
                    });
                },
            );
        });

        self.show_report_win = open && !close_clicked;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(p) = copy_saved_path {
            ctx.copy_text(p);
            self.set_toast(lang.pick("Copied PDF path", "Calea PDF copiată"));
        }
        if do_export {
            self.export_current_pdf_report();
        }
    }

    fn draw_community_window(&mut self, ctx: &egui::Context, pal: &Palette) {
        let lang = self.lang;
        let mut open = self.show_community_win;
        let busy = self.community.is_busy();
        let builtin = substances::builtin_count();
        let db_count = substances::community_count();
        let (srv_total, srv_user) = self.community.server_counts();

        egui::Window::new(lang.pick(
            "PostgreSQL Solution & Substance Library",
            "Bibliotecă PostgreSQL Soluții și Substanțe",
        ))
        .id(egui::Id::new("community_db_window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(500.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(if cfg!(target_arch = "wasm32") {
                    lang.pick(
                        "Web edition automatically loads +10,000 community solutions & substances from PostgreSQL at startup.",
                        "Versiunea web încarcă automat +10.000 soluții și substanțe din PostgreSQL la pornire.",
                    )
                } else {
                    lang.pick(
                        "Download +10,000 extra aqueous solutions, buffers, hydrates, salts and custom user formulas from PostgreSQL (cached offline after first sync).",
                        "Descarcă +10.000 soluții apoase, soluții tampon, hidrați, săruri și formule personalizate din PostgreSQL (salvate local după prima sincronizare).",
                    )
                })
                .size(11.5)
                .color(pal.muted),
            );
            ui.add_space(6.0);

            egui::Frame {
                fill: pal.panel_alt,
                stroke: Stroke::new(1.0_f32, pal.border),
                corner_radius: CornerRadius::same(4),
                inner_margin: Margin::same(8),
                ..Default::default()
            }
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 4.0);
                    ui.label(
                        RichText::new(format!(
                            "{}: {builtin}",
                            lang.pick("Built-in", "Încorporate")
                        ))
                        .size(11.5)
                        .color(pal.text),
                    );
                    ui.label(
                        RichText::new(format!("PostgreSQL DB: +{db_count}"))
                            .size(11.5)
                            .color(if db_count > 0 { pal.ok } else { pal.muted }),
                    );
                    if let Some(total) = srv_total {
                        let user_n = srv_user.unwrap_or(0);
                        ui.label(
                            RichText::new(format!(
                                "{}: {total} ({user_n} {})",
                                lang.pick("Server", "Server"),
                                lang.pick("custom", "create")
                            ))
                            .size(11.5)
                            .color(pal.accent),
                        );
                    }
                });

                let status_line = match self.community.status() {
                    crate::community::CommunityStatus::Idle => (
                        lang.pick("Status: Ready", "Stare: Pregătit").to_owned(),
                        pal.muted,
                    ),
                    crate::community::CommunityStatus::Syncing => (
                        lang.pick(
                            "Status: Downloading catalog from PostgreSQL...",
                            "Stare: Se descarcă catalogul din PostgreSQL...",
                        )
                        .to_owned(),
                        pal.accent,
                    ),
                    crate::community::CommunityStatus::Authenticating => (
                        lang.pick(
                            "Status: Signing in...",
                            "Stare: Se autentifică...",
                        )
                        .to_owned(),
                        pal.accent,
                    ),
                    crate::community::CommunityStatus::Publishing => (
                        lang.pick(
                            "Status: Saving custom substance to PostgreSQL...",
                            "Stare: Se salvează substanța în PostgreSQL...",
                        )
                        .to_owned(),
                        pal.accent,
                    ),
                    crate::community::CommunityStatus::Error(err) => (err.clone(), pal.danger),
                };
                ui.add_space(3.0);
                ui.label(RichText::new(status_line.0).size(11.2).color(status_line.1));
            });

            ui.add_space(6.0);
            self.draw_auth_strip(ui, ctx, pal);

            if !cfg!(target_arch = "wasm32") {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(lang.pick("Server URL:", "URL Server:"))
                            .size(11.3)
                            .color(pal.muted),
                    );
                    let edit = ui.add(
                        egui::TextEdit::singleline(&mut self.server_url_buf)
                            .font(FontId::new(11.2, FontFamily::Monospace))
                            .desired_width((ui.available_width() - 95.0).max(180.0)),
                    );
                    if edit.changed() {
                        self.community.server_url = self.server_url_buf.trim().to_owned();
                    }
                    if ui
                        .add(flat_button(
                            lang.pick("Reset", "Implicit"),
                            pal.muted,
                            pal.panel_alt,
                            pal.border,
                        ))
                        .clicked()
                    {
                        self.server_url_buf =
                            crate::community::DEFAULT_NATIVE_SERVER_URL.to_owned();
                        self.community.server_url = self.server_url_buf.clone();
                    }
                });
                if let Some(cache) = self.community.cache_path() {
                    ui.label(
                        RichText::new(format!("Cache: {}", cache.display()))
                            .size(10.2)
                            .family(FontFamily::Monospace)
                            .color(pal.muted),
                    );
                }
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let dl_label = if db_count == 0 {
                    lang.pick("Download +10,000 Solutions", "Descarcă +10.000 Soluții")
                } else {
                    lang.pick("Sync from PostgreSQL", "Sincronizează PostgreSQL")
                };
                if ui
                    .add_enabled(
                        !busy,
                        flat_button(dl_label, pal.text, pal.accent_soft, pal.accent),
                    )
                    .clicked()
                {
                    self.community.sync_catalog(ctx);
                }

                if ui
                    .add(flat_button(
                        lang.pick("+ New Substance", "+ Substanță nouă"),
                        pal.ok,
                        pal.panel_alt,
                        pal.ok,
                    ))
                    .clicked()
                {
                    self.show_creator_win = true;
                }

                if ui
                    .add(flat_button(
                        lang.pick("+ New Reaction", "+ Reacție nouă"),
                        pal.accent,
                        pal.panel_alt,
                        pal.accent,
                    ))
                    .clicked()
                {
                    self.show_rxn_creator_win = true;
                }

                if !cfg!(target_arch = "wasm32") && db_count > 0 && !busy {
                    if ui
                        .add(flat_button(
                            lang.pick("Clear cache", "Șterge cache"),
                            pal.danger,
                            pal.panel_alt,
                            pal.border,
                        ))
                        .clicked()
                    {
                        self.community.clear_local();
                        self.recompute();
                    }
                }
            });
        });

        self.show_community_win = open;
    }

    fn draw_creator_window(&mut self, ctx: &egui::Context, pal: &Palette) {
        let lang = self.lang;
        let mut open = self.show_creator_win;
        let busy = self.community.is_busy();

        egui::Window::new(lang.pick(
            "Create Solution or Substance (PostgreSQL)",
            "Creează Soluție sau Substanță (PostgreSQL)",
        ))
        .id(egui::Id::new("community_creator_window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(520.0)
        .show(ctx, |ui| {
            self.draw_auth_strip(ui, ctx, pal);
            ui.add_space(6.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                ui.label(
                    RichText::new(lang.pick("Presets:", "Șabloane:"))
                        .size(11.3)
                        .color(pal.muted),
                );
                if ui
                    .add(flat_button(
                        lang.pick("1 M Aqueous Solution", "Soluție apoasă 1 M"),
                        pal.text,
                        pal.panel_alt,
                        pal.border,
                    ))
                    .clicked()
                {
                    self.draft.apply_preset_solution();
                }
                if ui
                    .add(flat_button(
                        lang.pick("Buffer Solution", "Soluție tampon"),
                        pal.text,
                        pal.panel_alt,
                        pal.border,
                    ))
                    .clicked()
                {
                    self.draft.apply_preset_buffer();
                }
                if ui
                    .add(flat_button(
                        lang.pick("Solid Salt / Hydrate", "Sare solidă / Hidrat"),
                        pal.text,
                        pal.panel_alt,
                        pal.border,
                    ))
                    .clicked()
                {
                    self.draft.apply_preset_solid();
                }
            });

            ui.separator();

            egui::Grid::new("creator_form_grid")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new(lang.pick("Name*", "Nume*")).size(11.5).color(pal.text));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.draft.name)
                            .hint_text(lang.pick(
                                "e.g. 0.50 M Citric Acid Buffer",
                                "ex. Soluție tampon Acid Citric 0.50 M",
                            ))
                            .desired_width(320.0),
                    );
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Formula*", "Formulă*"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.vertical(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.formula)
                                .font(FontId::new(12.0, FontFamily::Monospace))
                                .hint_text("H3C6H5O7, CuSO4.5H2O, Fe(CN)6^4-")
                                .desired_width(320.0),
                        );
                        if !self.draft.formula.trim().is_empty() {
                            match engine::parse_formula(self.draft.formula.trim()) {
                                Ok(parsed) => {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}: {} | M = {:.3} g/mol",
                                            lang.pick("Valid", "Validă"),
                                            parsed.canonical,
                                            parsed.molar_mass
                                        ))
                                        .size(10.8)
                                        .color(pal.ok),
                                    );
                                }
                                Err(err) => {
                                    ui.label(RichText::new(err).size(10.8).color(pal.danger));
                                }
                            }
                        }
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Category & Phase", "Categorie și stare"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("creator_cat_combo")
                            .selected_text(lang.substance_cat(self.draft.category))
                            .width(170.0)
                            .show_ui(ui, |ui| {
                                for &cat in crate::types::SubstanceCategory::ALL {
                                    ui.selectable_value(
                                        &mut self.draft.category,
                                        cat,
                                        lang.substance_cat(cat),
                                    );
                                }
                            });
                        egui::ComboBox::from_id_salt("creator_phase_combo")
                            .selected_text(lang.phase(self.draft.phase))
                            .width(135.0)
                            .show_ui(ui, |ui| {
                                for &ph in &[
                                    Phase::Aqueous,
                                    Phase::Solid,
                                    Phase::Liquid,
                                    Phase::Gas,
                                ] {
                                    ui.selectable_value(
                                        &mut self.draft.phase,
                                        ph,
                                        lang.phase(ph),
                                    );
                                }
                            });
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Molarity / Density", "Molaritate / Densitate"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.molarity)
                                .hint_text(lang.pick("mol/L (optional)", "mol/L (opț.)"))
                                .desired_width(145.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.density)
                                .hint_text(lang.pick("g/mL (optional)", "g/mL (opț.)"))
                                .desired_width(145.0),
                        );
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Acid / Base & Value", "Acid / Bază și val."))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.horizontal(|ui| {
                        let kinds = DRAFT_ACID_BASE_KINDS;
                        let sel_preview = crate::types::AcidBase::from_wire(
                            kinds[self.draft.acid_base_idx.min(kinds.len() - 1)].0,
                            parse_opt_f64(&self.draft.acid_base_val).ok().flatten(),
                        );
                        egui::ComboBox::from_id_salt("creator_ab_combo")
                            .selected_text(lang.acid_base(sel_preview))
                            .width(205.0)
                            .show_ui(ui, |ui| {
                                for (idx, (wire, _default_val)) in kinds.iter().enumerate() {
                                    let label = lang.acid_base(crate::types::AcidBase::from_wire(
                                        wire, None,
                                    ));
                                    if ui
                                        .selectable_value(&mut self.draft.acid_base_idx, idx, label)
                                        .clicked()
                                        && self.draft.acid_base_val.trim().is_empty()
                                    {
                                        if let Some(dv) = kinds[idx].1 {
                                            self.draft.acid_base_val = format!("{dv}");
                                        }
                                    }
                                }
                            });
                        let needs_val = !matches!(self.draft.acid_base_idx, 0 | 5);
                        if needs_val {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.draft.acid_base_val)
                                    .hint_text("pKa/pKb/pH/n")
                                    .desired_width(95.0),
                            );
                        }
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Solubility", "Solubilitate"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    egui::ComboBox::from_id_salt("creator_sol_combo")
                        .selected_text(lang.solubility(self.draft.solubility))
                        .width(205.0)
                        .show_ui(ui, |ui| {
                            for &sol in crate::types::Solubility::ALL {
                                ui.selectable_value(
                                    &mut self.draft.solubility,
                                    sol,
                                    lang.solubility(sol),
                                );
                            }
                        });
                    ui.end_row();

                    ui.label(
                        RichText::new("ΔH°f / S°")
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.dhf)
                                .hint_text("ΔH°f kJ/mol")
                                .desired_width(145.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.entropy)
                                .hint_text("S° J/(mol·K)")
                                .desired_width(145.0),
                        );
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("m.p. / b.p. (°C)", "t.t. / t.f. (°C)"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.melting)
                                .hint_text("m.p. °C")
                                .desired_width(145.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.boiling)
                                .hint_text("b.p. °C")
                                .desired_width(145.0),
                        );
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Aliases / Author", "Sinonime / Autor"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.aliases)
                                .hint_text(lang.pick("Aliases (optional)", "Sinonime (opț.)"))
                                .desired_width(185.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.author)
                                .hint_text(lang.pick("Author / Lab", "Autor / Lab"))
                                .desired_width(125.0),
                        );
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Hazards / Notes", "Pericole / Note"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.vertical(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.hazards)
                                .hint_text(lang.pick("Hazards (optional)", "Pericole (opț.)"))
                                .desired_width(320.0),
                        );
                        ui.add(
                            egui::TextEdit::multiline(&mut self.draft.notes)
                                .hint_text(lang.pick(
                                    "Preparation notes, pH range, applications...",
                                    "Note de preparare, domeniu pH, aplicații...",
                                ))
                                .desired_rows(2)
                                .desired_width(320.0),
                        );
                    });
                    ui.end_row();
                });

            ui.add_space(6.0);
            let parsed_ok = !self.draft.formula.trim().is_empty()
                && engine::parse_formula(self.draft.formula.trim()).is_ok();
            let validation = self.draft.build_payload(parsed_ok);
            let auth_opt = self.community.auth().cloned();
            let quota_full = auth_opt
                .as_ref()
                .is_some_and(|a| a.daily_used >= a.daily_limit);

            if auth_opt.is_none() {
                ui.label(
                    RichText::new(lang.pick(
                        "Sign in above before saving to PostgreSQL.",
                        "Conectează-te mai sus înainte de a salva în PostgreSQL.",
                    ))
                    .size(11.0)
                    .color(pal.warn),
                );
            } else if quota_full {
                if let Some(a) = &auth_opt {
                    ui.label(
                        RichText::new(format!(
                            "{} ({}/{}).",
                            lang.pick(
                                "24h limit reached for this account",
                                "Limita pe 24h a fost atinsă pentru acest cont",
                            ),
                            a.daily_used,
                            a.daily_limit
                        ))
                        .size(11.0)
                        .color(pal.danger),
                    );
                }
            } else if let Err(err) = &validation {
                ui.label(RichText::new(lang.pick(err.0, err.1)).size(11.0).color(pal.warn));
            }
            if let crate::community::CommunityStatus::Error(err) = self.community.status() {
                ui.label(RichText::new(err).size(11.0).color(pal.danger));
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let save_label = if matches!(
                    self.community.status(),
                    crate::community::CommunityStatus::Publishing
                ) {
                    lang.pick("Saving to PostgreSQL...", "Se salvează în PostgreSQL...")
                } else {
                    lang.pick("Save to PostgreSQL", "Salvează în PostgreSQL")
                };
                if ui
                    .add_enabled(
                        !busy && auth_opt.is_some() && !quota_full && validation.is_ok(),
                        flat_button(save_label, pal.text, pal.accent_soft, pal.accent),
                    )
                    .clicked()
                {
                    if let Ok(payload) = validation {
                        self.community.create_substance(payload, ctx);
                    }
                }
                if ui
                    .add(flat_button(
                        lang.pick("Clear form", "Resetează"),
                        pal.muted,
                        pal.panel_alt,
                        pal.border,
                    ))
                    .clicked()
                {
                    self.draft = SubstanceDraft::default();
                }
            });
        });

        self.show_creator_win = open;
    }

    fn draw_rxn_creator_window(&mut self, ctx: &egui::Context, pal: &Palette) {
        let lang = self.lang;
        let mut open = self.show_rxn_creator_win;
        let busy = self.community.is_busy();

        egui::Window::new(lang.pick(
            "Create Custom Reaction Preset (PostgreSQL)",
            "Creează Preset de Reacție (PostgreSQL)",
        ))
        .id(egui::Id::new("community_rxn_creator_window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(560.0)
        .show(ctx, |ui| {
            self.draw_auth_strip(ui, ctx, pal);
            ui.add_space(6.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                ui.label(
                    RichText::new(lang.pick("Examples:", "Exemple:"))
                        .size(11.3)
                        .color(pal.muted),
                );
                if ui
                    .add(flat_button(
                        lang.pick("Acid-Base", "Acid-Bază"),
                        pal.text,
                        pal.panel_alt,
                        pal.border,
                    ))
                    .clicked()
                {
                    self.rxn_draft.apply_example_acid_base();
                }
                if ui
                    .add(flat_button(
                        lang.pick("Precipitation", "Precipitare"),
                        pal.text,
                        pal.panel_alt,
                        pal.border,
                    ))
                    .clicked()
                {
                    self.rxn_draft.apply_example_precip();
                }
                if ui
                    .add(flat_button(
                        lang.pick("Redox", "Redox"),
                        pal.text,
                        pal.panel_alt,
                        pal.border,
                    ))
                    .clicked()
                {
                    self.rxn_draft.apply_example_redox();
                }
            });

            ui.separator();

            let eq_preview = self.rxn_draft.parse_and_balance();

            egui::Grid::new("rxn_creator_form_grid")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new(lang.pick("Name*", "Nume*")).size(11.5).color(pal.text));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.rxn_draft.name)
                            .hint_text(lang.pick(
                                "e.g. Barium peroxide + Dilute sulfuric acid",
                                "ex. Peroxid de bariu + Acid sulfuric diluat",
                            ))
                            .desired_width(360.0),
                    );
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Equation*", "Ecuație*"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.vertical(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.rxn_draft.equation)
                                .font(FontId::new(12.0, FontFamily::Monospace))
                                .hint_text("BaO2(s) + H2SO4(aq) -> BaSO4(s) + H2O2(aq)")
                                .desired_width(360.0),
                        );
                        if !self.rxn_draft.equation.trim().is_empty() {
                            match &eq_preview {
                                Ok((_, balanced)) => {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}: {}",
                                            lang.pick("Balanced", "Echilibrată"),
                                            balanced.format_plain(true)
                                        ))
                                        .size(10.8)
                                        .color(pal.ok),
                                    );
                                }
                                Err(err) => {
                                    ui.label(RichText::new(err).size(10.8).color(pal.danger));
                                }
                            }
                        }
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Category", "Categorie"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    egui::ComboBox::from_id_salt("rxn_creator_cat_combo")
                        .selected_text(lang.reaction_cat(self.rxn_draft.category))
                        .width(210.0)
                        .show_ui(ui, |ui| {
                            for &cat in ReactionCategory::ALL {
                                ui.selectable_value(
                                    &mut self.rxn_draft.category,
                                    cat,
                                    lang.reaction_cat(cat),
                                );
                            }
                        });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Conditions / ΔH°", "Condiții / ΔH°"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.rxn_draft.conditions)
                                .hint_text(lang.pick("e.g. 25 °C, aqueous", "ex. 25 °C, apos"))
                                .desired_width(230.0),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.rxn_draft.dh_kj_mol)
                                .hint_text("ΔH° kJ/mol")
                                .desired_width(120.0),
                        );
                    });
                    ui.end_row();

                    ui.label(
                        RichText::new(lang.pick("Observations", "Observații"))
                            .size(11.5)
                            .color(pal.text),
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut self.rxn_draft.observations)
                            .hint_text(lang.pick(
                                "Color changes, gas evolved, precipitate formed...",
                                "Schimbări de culoare, gaz degajat, precipitat format...",
                            ))
                            .desired_rows(2)
                            .desired_width(360.0),
                    );
                    ui.end_row();
                });

            ui.add_space(6.0);
            let validation = self.rxn_draft.build_payload(eq_preview.ok().map(|(p, _)| p));
            let auth_opt = self.community.auth().cloned();
            let quota_full = auth_opt
                .as_ref()
                .is_some_and(|a| a.daily_used >= a.daily_limit);

            if auth_opt.is_none() {
                ui.label(
                    RichText::new(lang.pick(
                        "Sign in above before saving a reaction to PostgreSQL.",
                        "Conectează-te mai sus înainte de a salva reacția în PostgreSQL.",
                    ))
                    .size(11.0)
                    .color(pal.warn),
                );
            } else if quota_full {
                if let Some(a) = &auth_opt {
                    ui.label(
                        RichText::new(format!(
                            "{} ({}/{}).",
                            lang.pick(
                                "24h limit reached for this account",
                                "Limita pe 24h a fost atinsă pentru acest cont",
                            ),
                            a.daily_used,
                            a.daily_limit
                        ))
                        .size(11.0)
                        .color(pal.danger),
                    );
                }
            } else if let Err(err) = &validation {
                ui.label(RichText::new(lang.pick(err.0, err.1)).size(11.0).color(pal.warn));
            }
            if let crate::community::CommunityStatus::Error(err) = self.community.status() {
                ui.label(RichText::new(err).size(11.0).color(pal.danger));
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let save_label = if matches!(
                    self.community.status(),
                    crate::community::CommunityStatus::Publishing
                ) {
                    lang.pick("Saving to PostgreSQL...", "Se salvează în PostgreSQL...")
                } else {
                    lang.pick("Save Reaction to PostgreSQL", "Salvează Reacția în PostgreSQL")
                };
                if ui
                    .add_enabled(
                        !busy && auth_opt.is_some() && !quota_full && validation.is_ok(),
                        flat_button(save_label, pal.text, pal.accent_soft, pal.accent),
                    )
                    .clicked()
                {
                    if let Ok(payload) = validation {
                        self.community.create_reaction(payload, ctx);
                    }
                }
                if ui
                    .add(flat_button(
                        lang.pick("Clear form", "Resetează"),
                        pal.muted,
                        pal.panel_alt,
                        pal.border,
                    ))
                    .clicked()
                {
                    self.rxn_draft = ReactionDraft::default();
                }
            });
        });

        self.show_rxn_creator_win = open;
    }

    fn seed_custom_from_mix(&mut self) {
        if let Some(eq) = &self.balanced {
            self.custom_eq = eq.format_plain(true);
        } else {
            let lhs: Vec<String> = self
                .inputs
                .iter()
                .map(|i| format_term_with_phase(&i.formula, i.phase))
                .collect();
            self.custom_eq = if lhs.is_empty() {
                String::new()
            } else {
                format!("{} -> ", lhs.join(" + "))
            };
        }
        self.custom_eq_edited = true;
    }

    fn add_prepared_solution(&mut self, prep: &SolutionPrepResult) {
        let canon = engine::canonical_formula(&prep.formula);
        let entry = ReactantInput {
            formula: canon.clone(),
            label: format!("{:.2} M {} (prep)", prep.target_molarity, canon),
            substance_id: None,
            phase: Phase::Aqueous,
            amount: prep.target_volume_ml,
            unit: QuantityUnit::Milliliters,
            molarity: Some(prep.target_molarity),
        };
        if let Some(slot) = self
            .inputs
            .iter_mut()
            .find(|i| engine::canonical_formula(&i.formula) == canon)
        {
            *slot = entry;
        } else {
            self.inputs.push(entry);
        }
        if self.mode == CalcMode::CustomEquation {
            let term = format_term_with_phase(&canon, Phase::Aqueous);
            append_equation_term(&mut self.custom_eq, &term, false);
        }
        self.tab = Tab::Calculator;
        self.recompute();
        let msg = match self.lang {
            Lang::En => format!(
                "Added {} mL of {:.2} M {} to Calculator",
                format_compact(prep.target_volume_ml),
                prep.target_molarity,
                canon
            ),
            Lang::Ro => format!(
                "Adăugat {} mL de {:.2} M {} în Calculator",
                format_compact(prep.target_volume_ml),
                prep.target_molarity,
                canon
            ),
        };
        self.set_toast(msg);
    }

    fn toggle_rxn_sort(&mut self, col: RxnSortCol) {
        self.rxn_sort = match self.rxn_sort {
            Some((c, RxnSortDir::Asc)) if c == col => Some((col, RxnSortDir::Desc)),
            Some((c, RxnSortDir::Desc)) if c == col => None,
            _ => Some((col, RxnSortDir::Asc)),
        };
        self.rxn_filter_ready = false;
    }

    fn ensure_rxn_filter(&mut self) {
        let ver = reactions::version();
        if self.rxn_community_only && reactions::community_count() == 0 {
            self.rxn_community_only = false;
        }
        let key: RxnFilterKey = (
            self.rxn_search.clone(),
            self.rxn_category,
            self.rxn_community_only,
            self.rxn_sort,
            self.lang,
            ver,
        );
        if self.rxn_filter_ready && self.rxn_filter_key == key {
            return;
        }
        let snap = reaction_cache();
        let trimmed = i18n::fold_diacritics(self.rxn_search.trim());
        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        let mut exact_hits = Vec::new();
        let mut other_hits = Vec::new();

        for (idx, &rxn) in snap.rxns.iter().enumerate() {
            if self.rxn_community_only && !rxn.is_community {
                continue;
            }
            if let Some(cat) = self.rxn_category {
                if rxn.category != cat {
                    continue;
                }
            }
            let entry = &snap.entries[idx];
            if tokens.iter().all(|tok| entry.search_blob.contains(tok)) {
                if tokens.len() == 1 && entry.participant_canon.iter().any(|p| p == tokens[0]) {
                    exact_hits.push(idx);
                } else {
                    other_hits.push(idx);
                }
            }
        }
        exact_hits.extend(other_hits);
        if let Some((col, dir)) = self.rxn_sort {
            sort_rxn_indices(&mut exact_hits, &snap, col, dir, self.lang);
        }
        self.rxn_filtered = exact_hits;
        self.rxn_filter_key = key;
        self.rxn_filter_ready = true;
    }

    fn draw_top_bar(&mut self, ctx: &egui::Context, pal: &Palette) {
        let sub_count = substances::all().len();
        let rxn_count = reactions::all().len();
        let mut cond_changed = false;

        let frame = Frame {
            fill: pal.panel,
            stroke: Stroke::NONE,
            inner_margin: Margin::symmetric(10, 6),
            ..Default::default()
        };

        let resp = egui::TopBottomPanel::top("top_bar")
            .exact_height(38.0)
            .frame(frame)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.horizontal_centered(|ui| {
                    let (emblem_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                    draw_logo_mark(ui.painter(), emblem_rect);

                    ui.label(
                        RichText::new("ChimSim")
                            .size(14.5)
                            .strong()
                            .color(pal.text),
                    );
                    badge(
                        ui,
                        self.lang.pick("2D CALC", "CALC 2D"),
                        pal.muted,
                        pal.panel_alt,
                    );

                    draw_vsep(ui, pal.border, 18.0);

                    let lang = self.lang;
                    let lib_label = format!("{} ({sub_count})", lang.pick("Library", "Bibliotecă"));
                    let rxn_label = format!("{} ({rxn_count})", lang.pick("Reactions", "Reacții"));
                    for (tab, label) in [
                        (Tab::Calculator, "Calculator"),
                        (Tab::PeriodicTable, lang.pick("Periodic Table", "Tabel periodic")),
                        (Tab::Library, lib_label.as_str()),
                        (Tab::Reactions, rxn_label.as_str()),
                        (Tab::Tools, lang.pick("Tools", "Unelte")),
                    ] {
                        let active = self.tab == tab;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(12.2)
                                .color(if active { pal.accent } else { pal.text }),
                        )
                        .fill(if active {
                            pal.accent_soft
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(if active {
                            Stroke::new(1.0_f32, pal.accent)
                        } else {
                            Stroke::NONE
                        })
                        .corner_radius(CornerRadius::same(3))
                        .min_size(Vec2::new(0.0, 24.0));
                        if ui.add(btn).clicked() {
                            self.tab = tab;
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;

                        let theme_label = if self.dark_mode {
                            lang.pick("Light", "Deschis")
                        } else {
                            lang.pick("Dark", "Închis")
                        };
                        let theme_btn = egui::Button::new(
                            RichText::new(theme_label).size(11.5).color(pal.text),
                        )
                        .fill(pal.panel_alt)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .corner_radius(CornerRadius::same(3))
                        .min_size(Vec2::new(46.0, 24.0));
                        if ui
                            .add(theme_btn)
                            .on_hover_text(lang.pick("Toggle Dark / Light theme", "Schimbă tema Închis / Deschis"))
                            .clicked()
                        {
                            self.dark_mode = !self.dark_mode;
                        }

                        let lang_btn = egui::Button::new(
                            RichText::new(lang.code()).size(11.2).strong().color(pal.text),
                        )
                        .fill(pal.panel_alt)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .corner_radius(CornerRadius::same(3))
                        .min_size(Vec2::new(32.0, 24.0));
                        if ui
                            .add(lang_btn)
                            .on_hover_text(lang.pick("Switch language to Romanian (RO)", "Schimbă limba în engleză (EN)"))
                            .clicked()
                        {
                            self.lang = self.lang.toggle();
                            if !self.llm.is_busy() && !self.llm.output().is_empty() {
                                self.llm.clear_output();
                            }
                            ctx.send_viewport_cmd(egui::ViewportCommand::Title(
                                self.lang
                                    .pick(
                                        "ChimSim - 2D Chemistry Equation Calculator",
                                        "ChimSim - Calculator 2D de ecuații chimice",
                                    )
                                    .to_owned(),
                            ));
                        }

                        if self.tab == Tab::Calculator {
                            let pt_btn = egui::Button::new(
                                RichText::new(lang.pick("P-Table", "Tabel P.")).size(11.5).color(
                                    if self.show_ptable_drawer {
                                        Color32::WHITE
                                    } else {
                                        pal.accent
                                    },
                                ),
                            )
                            .fill(if self.show_ptable_drawer {
                                pal.accent
                            } else {
                                pal.accent_soft
                            })
                            .stroke(Stroke::new(1.0_f32, pal.accent))
                            .corner_radius(CornerRadius::same(3))
                            .min_size(Vec2::new(56.0, 24.0));
                            if ui
                                .add(pt_btn)
                                .on_hover_text(lang.pick(
                                    "Show / hide bottom Periodic Table drawer",
                                    "Afișează / ascunde sertarul Tabel periodic",
                                ))
                                .clicked()
                            {
                                self.show_ptable_drawer = !self.show_ptable_drawer;
                            }

                            let widgets_btn = egui::Button::new(
                                RichText::new(lang.pick("Widgets", "Widgeturi"))
                                    .size(11.5)
                                    .color(if self.show_widgets_sidebar {
                                        pal.accent
                                    } else {
                                        pal.text
                                    }),
                            )
                            .fill(if self.show_widgets_sidebar {
                                pal.accent_soft
                            } else {
                                pal.panel_alt
                            })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if self.show_widgets_sidebar {
                                    pal.accent
                                } else {
                                    pal.border
                                },
                            ))
                            .corner_radius(CornerRadius::same(3))
                            .min_size(Vec2::new(56.0, 24.0));
                            if ui
                                .add(widgets_btn)
                                .on_hover_text(lang.pick(
                                    "Show / hide left Custom Widgets sidebar",
                                    "Afișează / ascunde panoul Widgeturi personalizate",
                                ))
                                .clicked()
                            {
                                self.show_widgets_sidebar = !self.show_widgets_sidebar;
                            }

                            draw_vsep(ui, pal.border, 18.0);
                        }

                        if ui
                            .add_sized(
                                [50.0, 22.0],
                                egui::DragValue::new(&mut self.yield_pct)
                                    .range(0.0..=100.0)
                                    .speed(0.5)
                                    .max_decimals(1)
                                    .suffix("%"),
                            )
                            .changed()
                        {
                            cond_changed = true;
                        }
                        ui.label(RichText::new(lang.pick("Yield:", "Rand.:")).size(11.2).color(pal.muted));

                        if ui
                            .add_sized(
                                [62.0, 22.0],
                                egui::DragValue::new(&mut self.pressure_atm)
                                    .range(0.05..=200.0)
                                    .speed(0.05)
                                    .max_decimals(2)
                                    .suffix(" atm"),
                            )
                            .changed()
                        {
                            cond_changed = true;
                        }
                        ui.label(RichText::new("P:").size(11.2).color(pal.muted));

                        if ui
                            .add_sized(
                                [64.0, 22.0],
                                egui::DragValue::new(&mut self.temp_c)
                                    .range(-200.0..=3000.0)
                                    .speed(0.5)
                                    .max_decimals(1)
                                    .suffix(" °C"),
                            )
                            .changed()
                        {
                            cond_changed = true;
                        }
                        ui.label(RichText::new("T:").size(11.2).color(pal.muted));
                    });
                });
            });

        // Bottom hairline divider
        let r = resp.response.rect;
        ctx.layer_painter(resp.response.layer_id).hline(
            r.x_range(),
            r.bottom() - 0.5,
            Stroke::new(1.0_f32, pal.border),
        );

        if cond_changed {
            self.recompute();
        }
    }

    fn draw_status_bar(&mut self, ctx: &egui::Context, pal: &Palette) {
        if let Some((_, created)) = &self.toast {
            let elapsed = (self.now_secs - *created).max(0.0);
            if elapsed >= TOAST_TTL_SECS {
                self.toast = None;
            } else {
                ctx.request_repaint_after_secs((TOAST_TTL_SECS - elapsed) as f32);
            }
        }

        let frame = Frame {
            fill: pal.panel,
            stroke: Stroke::NONE,
            inner_margin: Margin::symmetric(10, 2),
            ..Default::default()
        };

        let resp = egui::TopBottomPanel::bottom("status_bar")
            .exact_height(28.0)
            .frame(frame)
            .show(ctx, |ui| {
                let mut do_sync = false;
                let mut toggle_community = false;
                let mut toggle_creator = false;
                let mut toggle_rxn_creator = false;
                ui.horizontal_centered(|ui| {
                    let lang = self.lang;
                    let builtin = substances::builtin_count();
                    let db_count = substances::community_count();
                    let total_subs = builtin + db_count;
                    let summary = if db_count > 0 {
                        format!(
                            "{} {} · {total_subs} (+{db_count} DB) · {} {} · {:.1} °C",
                            elements::ELEMENTS.len(),
                            lang.pick("elem", "elem"),
                            reactions::all().len(),
                            lang.pick("rxn", "reacții"),
                            self.temp_c,
                        )
                    } else {
                        format!(
                            "{} {} · {total_subs} {} · {} {} · {:.1} °C",
                            elements::ELEMENTS.len(),
                            lang.pick("elem", "elem"),
                            lang.pick("subst", "subst"),
                            reactions::all().len(),
                            lang.pick("rxn", "reacții"),
                            self.temp_c,
                        )
                    };
                    ui.label(
                        RichText::new(summary)
                            .size(10.8)
                            .family(FontFamily::Monospace)
                            .color(pal.muted),
                    );
                    ui.separator();

                    let busy = self.community.is_busy();
                    let (_, user_count) = self.community.server_counts();

                    if busy {
                        let status_msg = match self.community.status() {
                            crate::community::CommunityStatus::Syncing => lang.pick(
                                "Downloading +10,000 solutions...",
                                "Se descarcă +10.000 soluții...",
                            ),
                            crate::community::CommunityStatus::Authenticating => lang.pick(
                                "Signing in...",
                                "Se autentifică...",
                            ),
                            crate::community::CommunityStatus::Publishing => lang.pick(
                                "Saving to PostgreSQL...",
                                "Se salvează în PostgreSQL...",
                            ),
                            _ => "",
                        };
                        ui.label(RichText::new(status_msg).size(10.9).color(pal.accent));
                    } else if cfg!(target_arch = "wasm32") {
                        if matches!(
                            self.community.status(),
                            crate::community::CommunityStatus::Error(_)
                        ) {
                            if ui
                                .add(flat_button(
                                    lang.pick("DB: Retry", "DB: Reîncearcă"),
                                    pal.warn,
                                    pal.panel_alt,
                                    pal.warn,
                                ))
                                .clicked()
                            {
                                do_sync = true;
                            }
                        } else {
                            let badge_txt = match user_count.filter(|u| *u > 0) {
                                Some(u) => format!("DB: {db_count} online (+{u} custom)"),
                                None => format!("DB: {db_count} online"),
                            };
                            if ui
                                .add(flat_button(
                                    &badge_txt,
                                    pal.ok,
                                    pal.panel_alt,
                                    pal.border,
                                ))
                                .clicked()
                            {
                                toggle_community = true;
                            }
                        }
                    } else if db_count == 0 {
                        if ui
                            .add(flat_button(
                                lang.pick(
                                    "+ Download +10,000 Solutions",
                                    "+ Descarcă +10.000 Soluții",
                                ),
                                pal.text,
                                pal.accent_soft,
                                pal.accent,
                            ))
                            .clicked()
                        {
                            do_sync = true;
                        }
                        if ui
                            .add(flat_button("DB", pal.muted, pal.panel_alt, pal.border))
                            .on_hover_text(lang.pick(
                                "PostgreSQL server settings",
                                "Setări server PostgreSQL",
                            ))
                            .clicked()
                        {
                            toggle_community = true;
                        }
                    } else {
                        let db_txt = match user_count.filter(|u| *u > 0) {
                            Some(u) => format!("DB: +{db_count} (+{u} custom)"),
                            None => format!("DB: +{db_count}"),
                        };
                        if ui
                            .add(flat_button(&db_txt, pal.ok, pal.panel_alt, pal.border))
                            .clicked()
                        {
                            toggle_community = true;
                        }
                        if ui
                            .add(flat_button(
                                lang.pick("Sync", "Sincr."),
                                pal.muted,
                                pal.panel_alt,
                                pal.border,
                            ))
                            .clicked()
                        {
                            do_sync = true;
                        }
                    }

                    if ui
                        .add(flat_button(
                            lang.pick("+ Substance", "+ Substanță"),
                            if self.show_creator_win { pal.accent } else { pal.text },
                            if self.show_creator_win { pal.accent_soft } else { pal.panel_alt },
                            if self.show_creator_win { pal.accent } else { pal.border },
                        ))
                        .on_hover_text(lang.pick(
                            "Create custom solution or substance (PostgreSQL)",
                            "Creează soluție sau substanță nouă (PostgreSQL)",
                        ))
                        .clicked()
                    {
                        toggle_creator = true;
                    }

                    if ui
                        .add(flat_button(
                            lang.pick("+ Reaction", "+ Reacție"),
                            if self.show_rxn_creator_win { pal.accent } else { pal.text },
                            if self.show_rxn_creator_win { pal.accent_soft } else { pal.panel_alt },
                            if self.show_rxn_creator_win { pal.accent } else { pal.border },
                        ))
                        .on_hover_text(lang.pick(
                            "Create custom reaction preset (PostgreSQL)",
                            "Creează preset de reacție nou (PostgreSQL)",
                        ))
                        .clicked()
                    {
                        toggle_rxn_creator = true;
                    }

                    if let Some((msg, _)) = &self.toast {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(msg).size(11.0).color(pal.accent));
                        });
                    }
                });
                if do_sync {
                    self.community.sync_catalog(ctx);
                }
                if toggle_community {
                    self.show_community_win = !self.show_community_win;
                    if self.show_community_win {
                        self.community.refresh_auth(ctx);
                    }
                }
                if toggle_creator {
                    self.show_creator_win = !self.show_creator_win;
                    if self.show_creator_win {
                        self.community.refresh_auth(ctx);
                    }
                }
                if toggle_rxn_creator {
                    self.show_rxn_creator_win = !self.show_rxn_creator_win;
                    if self.show_rxn_creator_win {
                        self.community.refresh_auth(ctx);
                    }
                }
            });

        let r = resp.response.rect;
        ctx.layer_painter(resp.response.layer_id).hline(
            r.x_range(),
            r.top() + 0.5,
            Stroke::new(1.0_f32, pal.border),
        );
    }

    fn draw_calculator(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        ScrollArea::vertical()
            .id_salt("calc_main_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;

                // 1. Mode & quick action bar
                self.draw_mode_header(ui, pal);

                // 2. Match / suggestion bar (Mix mode) or example chips (Custom mode)
                match self.mode {
                    CalcMode::MixReactants => self.draw_match_bar(ui, pal),
                    CalcMode::CustomEquation => self.draw_custom_equation_editor(ui, pal),
                }

                // 3. Balanced Equation Card (or error banner) + optional local 0.5B AI explanation (EN / RO)
                self.draw_equation_card(ui, ctx, pal);
                if AI_COMPILED
                    && (self.show_ai_panel || self.llm.is_busy() || !self.llm.output().is_empty())
                {
                    self.draw_ai_card(ui, ctx, pal);
                }

                // 4. Reactant Quantities Editor Card
                self.draw_reactants_card(ui, pal);

                // 5-8. Experiment readouts, warnings, stoichiometry table, and 2D diagrams
                if let Some(result) = self.experiment.clone() {
                    self.draw_kpi_strip(ui, pal, &result);
                    if !result.warnings.is_empty() {
                        draw_warnings_card(ui, pal, &result.warnings, self.lang);
                    }
                    self.draw_stoich_table_card(ui, pal, &result);
                    self.draw_diagrams_row(ui, pal, &result);
                }
            });
    }

    fn draw_mode_header(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let lang = self.lang;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (mode, label) in [
                (CalcMode::MixReactants, lang.pick("Mix Reactants", "Combină reactanți")),
                (CalcMode::CustomEquation, lang.pick("Custom Equation", "Ecuație liberă")),
            ] {
                let active = self.mode == mode;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .size(12.0)
                        .color(if active { Color32::WHITE } else { pal.text }),
                )
                .fill(if active { pal.accent } else { pal.panel })
                .stroke(Stroke::new(
                    1.0_f32,
                    if active { pal.accent } else { pal.border },
                ))
                .corner_radius(CornerRadius::same(3))
                .min_size(Vec2::new(0.0, 24.0));
                if ui.add(btn).clicked() && self.mode != mode {
                    if mode == CalcMode::CustomEquation && !self.custom_eq_edited {
                        self.seed_custom_from_mix();
                    }
                    self.mode = mode;
                    self.recompute();
                }
            }

            let clear_btn = flat_button(lang.pick("Clear", "Golește"), pal.muted, pal.panel, pal.border);
            if ui.add(clear_btn).clicked() {
                self.inputs.clear();
                self.selected_reaction_id = None;
                if self.mode == CalcMode::CustomEquation {
                    self.custom_eq.clear();
                    self.custom_eq_edited = true;
                }
                self.recompute();
                self.set_toast(lang.pick("Cleared workspace", "Spațiul de lucru a fost golit"));
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let drawer_label = if self.show_ptable_drawer {
                    lang.pick("Periodic Table Drawer [Hide]", "Sertar Tabel periodic [Ascunde]")
                } else {
                    lang.pick("Periodic Table Drawer [Show]", "Sertar Tabel periodic [Afișează]")
                };
                let pt_toggle = flat_button(
                    drawer_label,
                    pal.accent,
                    pal.accent_soft,
                    pal.accent,
                );
                if ui.add(pt_toggle).clicked() {
                    self.show_ptable_drawer = !self.show_ptable_drawer;
                }
            });
        });
    }

    fn draw_custom_equation_editor(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let lang = self.lang;
        let mut changed = false;
        card_frame(pal, Margin::symmetric(10, 7)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 5.0;

            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.custom_eq)
                    .font(FontId::new(15.0, FontFamily::Monospace))
                    .hint_text(lang.pick(
                        "e.g. MnO4^-(aq) + Fe^2+(aq) + H^+(aq) -> Mn^2+(aq) + Fe^3+(aq) + H2O(l)",
                        "ex. MnO4^-(aq) + Fe^2+(aq) + H^+(aq) -> Mn^2+(aq) + Fe^3+(aq) + H2O(l)",
                    ))
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(8, 5)),
            );
            if resp.changed() || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                self.custom_eq_edited = true;
                changed = true;
            }

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                ui.label(RichText::new(lang.pick("Examples:", "Exemple:")).size(11.0).color(pal.muted));
                for (name_en, name_ro, eq_str) in SHOWCASE_EXAMPLES {
                    let pill = egui::Button::new(
                        RichText::new(lang.pick(name_en, name_ro)).size(11.0).color(pal.text),
                    )
                    .fill(pal.panel_alt)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .corner_radius(CornerRadius::same(2))
                    .min_size(Vec2::new(0.0, 20.0));
                    if ui.add(pill).on_hover_text(*eq_str).clicked() {
                        self.custom_eq = (*eq_str).to_owned();
                        self.custom_eq_edited = true;
                        changed = true;
                    }
                }
            });
        });

        if changed {
            self.recompute();
        }
    }

    fn draw_match_bar(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let lang = self.lang;
        let mut pick_reaction_id: Option<&'static str> = None;
        let mut add_suggestion: Option<String> = None;
        let mut switch_to_custom = false;

        card_frame(pal, Margin::symmetric(10, 5)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);

                if self.inputs.is_empty() {
                    ui.label(
                        RichText::new(lang.pick(
                            "Select reactants from the Library sidebar, open the Periodic Table drawer, or enter a formula below.",
                            "Selectează reactanți din panoul Bibliotecă, deschide Tabelul periodic sau introdu o formulă mai jos.",
                        ))
                        .size(11.5)
                        .color(pal.muted),
                    );
                    return;
                }

                let has_exact = !self.matches.exact.is_empty();
                let has_subset = !self.matches.subset.is_empty();

                if has_exact {
                    ui.label(
                        RichText::new(if self.matches.exact.len() == 1 {
                            lang.pick("Match:", "Potrivire:")
                        } else {
                            lang.pick("Pathways:", "Căi:")
                        })
                        .size(11.2)
                        .strong()
                        .color(pal.muted),
                    );
                    let show_cond = self.matches.exact.len() > 1;
                    for m in &self.matches.exact {
                        let active = self.selected_reaction_id == Some(m.reaction.id);
                        let r_name = lang.reaction_name(m.reaction);
                        let r_cond = lang.reaction_conditions(m.reaction);
                        let chip_text = if show_cond && !r_cond.is_empty() {
                            format!("{r_name} ({r_cond})")
                        } else {
                            r_name.to_owned()
                        };
                        let btn = egui::Button::new(
                            RichText::new(chip_text)
                                .size(11.2)
                                .color(if active { pal.accent } else { pal.text }),
                        )
                        .fill(if active {
                            pal.accent_soft
                        } else {
                            pal.panel_alt
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if active { pal.accent } else { pal.border },
                        ))
                        .corner_radius(CornerRadius::same(2))
                        .min_size(Vec2::new(0.0, 20.0));
                        if ui
                            .add(btn)
                            .on_hover_text(m.balanced.format_plain(true))
                            .clicked()
                        {
                            pick_reaction_id = Some(m.reaction.id);
                        }
                    }
                }

                if has_subset {
                    let cap = if has_exact { 2 } else { 5 };
                    ui.label(RichText::new(lang.pick("Subset:", "Parțial:")).size(11.0).color(pal.muted));
                    for m in self.matches.subset.iter().take(cap) {
                        let active = self.selected_reaction_id == Some(m.reaction.id);
                        let btn = egui::Button::new(
                            RichText::new(lang.reaction_name(m.reaction))
                                .size(11.0)
                                .color(if active { pal.accent } else { pal.text }),
                        )
                        .fill(if active {
                            pal.accent_soft
                        } else {
                            pal.panel_alt
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if active { pal.accent } else { pal.border },
                        ))
                        .corner_radius(CornerRadius::same(2))
                        .min_size(Vec2::new(0.0, 20.0));
                        if ui
                            .add(btn)
                            .on_hover_text(m.balanced.format_plain(true))
                            .clicked()
                        {
                            pick_reaction_id = Some(m.reaction.id);
                        }
                    }
                }

                if !self.active_spectators.is_empty() {
                    let spec = format!(
                        "{}: {}",
                        lang.pick("Spectators", "Spectatori"),
                        self.active_spectators.join(", ")
                    );
                    badge(ui, &spec, pal.warn, soft_tint(pal.warn, pal.panel, 0.16));
                }

                if !has_exact && !has_subset {
                    ui.label(
                        RichText::new(lang.pick(
                            "No curated reaction matches this reactant set.",
                            "Nicio reacție din bază nu corespunde acestor reactanți.",
                        ))
                        .size(11.4)
                        .color(pal.muted),
                    );
                    let sw = flat_button(
                        lang.pick("Switch to Custom Equation", "Treci la Ecuație liberă"),
                        pal.accent,
                        pal.accent_soft,
                        pal.accent,
                    );
                    if ui.add(sw).clicked() {
                        switch_to_custom = true;
                    }
                }

                // Collect unique clickable "+ Formula" completion suggestions
                let mut seen = HashSet::new();
                let mut suggestions: Vec<(String, String)> = Vec::new();
                for m in &self.matches.suggestions {
                    if let Some(first_missing) = m.missing.first() {
                        let canon = engine::canonical_formula(first_missing);
                        if !canon.is_empty() && seen.insert(canon.clone()) {
                            let tip = format!(
                                "{}: {}",
                                lang.reaction_name(m.reaction),
                                m.balanced.format_plain(true)
                            );
                            suggestions.push((canon, tip));
                            if suggestions.len() >= 6 {
                                break;
                            }
                        }
                    }
                }

                if !suggestions.is_empty() {
                    if has_exact || has_subset {
                        draw_vsep(ui, pal.border, 15.0);
                    }
                    ui.label(RichText::new(lang.pick("Also reacts w/:", "Reacț. și cu:")).size(11.0).color(pal.muted));
                    for (formula, tip) in suggestions {
                        let pill = egui::Button::new(
                            RichText::new(format!("+ {formula}"))
                                .size(11.0)
                                .family(FontFamily::Monospace)
                                .color(pal.ok),
                        )
                        .fill(soft_tint(pal.ok, pal.panel, 0.12))
                        .stroke(Stroke::new(1.0_f32, soft_tint(pal.ok, pal.border, 0.55)))
                        .corner_radius(CornerRadius::same(2))
                        .min_size(Vec2::new(0.0, 20.0));
                        if ui.add(pill).on_hover_text(tip).clicked() {
                            add_suggestion = Some(formula);
                        }
                    }
                }
            });
        });

        if let Some(id) = pick_reaction_id {
            self.selected_reaction_id = Some(id);
            self.recompute();
        }
        if let Some(formula) = add_suggestion {
            let phase = infer_phase(&formula);
            let lookup = substances::best_by_formula(&formula, Some(phase));
            let label = lookup
                .as_ref()
                .map(|s| s.name.to_string())
                .unwrap_or_else(|| formula.clone());
            let molarity = if phase == Phase::Aqueous && !is_ionic(&formula) {
                Some(1.0)
            } else {
                None
            };
            self.handle_picker_action(PickerAction::AddReactant {
                formula,
                label,
                substance_id: lookup.map(|s| s.id.to_string()),
                phase,
                molarity,
            });
        }
        if switch_to_custom {
            self.seed_custom_from_mix();
            self.mode = CalcMode::CustomEquation;
            self.recompute();
        }
    }

    fn draw_equation_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let lang = self.lang;
        if let Some(err) = &self.balance_error {
            let err_frame = Frame {
                fill: soft_tint(pal.danger, pal.panel, 0.14),
                stroke: Stroke::new(1.0_f32, pal.danger),
                corner_radius: CornerRadius::same(3),
                inner_margin: Margin::symmetric(12, 8),
                ..Default::default()
            };
            err_frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    badge(
                        ui,
                        lang.pick("ERROR", "EROARE"),
                        Color32::WHITE,
                        pal.danger,
                    );
                    ui.label(RichText::new(lang.engine_msg(err)).size(12.2).color(pal.text));
                });
            });
            return;
        }

        let Some(eq) = self.balanced.clone() else {
            card_frame(pal, Margin::symmetric(12, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(lang.pick(
                        "No balanced equation active.",
                        "Nicio ecuație egalată activă.",
                    ))
                    .size(13.0)
                    .color(pal.muted),
                );
            });
            return;
        };

        card_frame(pal, Margin::symmetric(12, 7)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 3.0;

            let mut trigger_ai = false;
            let mut open_report = false;
            let mut quick_export_pdf = false;
            ui.horizontal(|ui| {
                let btn_reserve = 250.0;
                let max_eq_w = (ui.available_width() - btn_reserve).max(150.0);
                let mut job = equation_job(&eq, 20.5, pal, true);
                job.wrap.max_width = max_eq_w;
                ui.label(job);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let copy_btn = flat_button(lang.pick("Copy", "Copiază"), pal.text, pal.panel_alt, pal.border);
                    if ui
                        .add(copy_btn)
                        .on_hover_text(lang.pick("Copy plain balanced equation", "Copiază ecuația egalată"))
                        .clicked()
                    {
                        ctx.copy_text(eq.format_plain(true));
                        self.set_toast(lang.pick("Copied balanced equation", "Ecuație copiată"));
                    }

                    let pdf_btn = flat_button(
                        lang.pick("PDF Report", "Raport PDF"),
                        pal.ok,
                        soft_tint(pal.ok, pal.panel, 0.14),
                        pal.ok,
                    );
                    let pdf_resp = ui.add(pdf_btn).on_hover_text(lang.pick(
                        "Generate a print-ready A4 chemistry PDF report (Shift+click for instant export)",
                        "Generează un raport PDF chimic A4 gata de tipărit (Shift+click pentru export instant)",
                    ));
                    if pdf_resp.clicked() {
                        if ui.input(|i| i.modifiers.shift) {
                            quick_export_pdf = true;
                        } else {
                            open_report = true;
                        }
                    }

                    if AI_COMPILED {
                        let ai_label = if self.show_ai_panel {
                            "AI 0.5B"
                        } else {
                            lang.pick("AI Explain", "Explică AI")
                        };
                        let ai_btn = flat_button(ai_label, pal.accent, pal.accent_soft, pal.accent);
                        let ai_resp = ui.add(ai_btn).on_hover_text(lang.pick(
                            "Generate a reaction description with local ChimSim Qwen2.5-0.5B model",
                            "Generează o descriere a reacției cu modelul local ChimSim Qwen2.5-0.5B",
                        ));
                        if ai_resp.clicked() {
                            if self.show_ai_panel && !self.llm.is_busy() && self.llm.output().is_empty() {
                                self.show_ai_panel = false;
                            } else {
                                self.show_ai_panel = true;
                                if (cfg!(target_arch = "wasm32") || self.llm.is_model_available())
                                    && !self.llm.is_busy()
                                    && self.llm.output().is_empty()
                                {
                                    trigger_ai = true;
                                }
                            }
                        }
                    }
                });
            });
            if trigger_ai {
                self.trigger_ai_explain(ctx);
            }
            if open_report {
                self.prepare_report_defaults(&eq);
                self.show_report_win = true;
            }
            if quick_export_pdf {
                self.prepare_report_defaults(&eq);
                self.export_current_pdf_report();
            }

            if self.active_reaction.is_some()
                || eq.nullity > 1
                || eq.note.is_some()
                || self.active_hydrated_note.is_some()
            {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
                    if let Some(rxn) = self.active_reaction {
                        let cat_fg = reaction_category_color(rxn.category, pal);
                        badge(
                            ui,
                            lang.reaction_cat(rxn.category),
                            cat_fg,
                            soft_tint(cat_fg, pal.panel, 0.16),
                        );
                        let r_cond = lang.reaction_conditions(rxn);
                        let r_obs = lang.reaction_observations(rxn);
                        if !r_cond.is_empty() {
                            badge(ui, r_cond, pal.muted, pal.panel_alt);
                        }
                        if !r_obs.is_empty() {
                            ui.label(RichText::new(r_obs).size(11.3).color(pal.muted));
                        }
                    }
                    if eq.nullity > 1 {
                        let msg = eq
                            .note
                            .as_deref()
                            .map(|n| lang.engine_msg(n))
                            .unwrap_or_else(|| {
                                lang.pick(
                                    "Multiple independent balances exist (underdetermined); showing one valid integer solution.",
                                    "Există multiple egalări independente (sistem nedeterminat); se afișează o soluție întreagă validă.",
                                )
                                .to_owned()
                            });
                        badge(
                            ui,
                            &format!("DOF {}", eq.nullity),
                            pal.warn,
                            soft_tint(pal.warn, pal.panel, 0.18),
                        );
                        ui.label(RichText::new(msg).size(11.0).color(pal.warn));
                    }
                    if let Some(hnote) = &self.active_hydrated_note {
                        badge(ui, &lang.engine_msg(hnote), pal.accent, pal.accent_soft);
                    }
                });
            }
        });
    }

    fn trigger_ai_explain(&mut self, ctx: &egui::Context) {
        if !AI_COMPILED {
            return;
        }
        let Some(eq) = &self.balanced else {
            return;
        };
        let lang = self.lang;
        let rxn = self.active_reaction;
        let (limiting, excess, products_summary, dh, q, dg, gas_l, est_dt, est_ph) =
            if let Some(exp) = &self.experiment {
                let rem_word = lang.pick("left", "rămași");
                let excess: Vec<String> = exp
                    .rows
                    .iter()
                    .filter(|r| !r.is_product && r.status == SpeciesStatus::Excess)
                    .map(|r| format!("{} ({:.3} mol / {:.2} g {rem_word})", r.formula, r.final_mol, r.final_g))
                    .collect();
                let prods: Vec<String> = exp
                    .rows
                    .iter()
                    .filter(|r| r.is_product)
                    .map(|r| {
                        let base = format!("{} ({:.3} mol, {:.2} g)", r.formula, r.final_mol, r.final_g);
                        match r.final_volume_l {
                            Some(v) if r.phase == Phase::Gas => format!("{base}, {}", format_volume(v)),
                            _ => base,
                        }
                    })
                    .collect();
                (
                    exp.limiting_formulas.clone(),
                    excess,
                    prods,
                    exp.dh_kj_mol,
                    exp.total_heat_kj,
                    exp.dg_kj_mol,
                    exp.total_gas_produced_l,
                    exp.est_delta_temp_c,
                    exp.est_final_ph,
                )
            } else {
                (Vec::new(), Vec::new(), Vec::new(), None, None, None, 0.0, None, None)
            };

        let prompt_input = ReactionPromptInput {
            equation: eq.format_plain(true),
            reaction_name: rxn.map(|r| lang.reaction_name(r).to_owned()),
            category: rxn.map(|r| lang.reaction_cat(r.category).to_owned()),
            conditions: rxn
                .map(|r| lang.reaction_conditions(r))
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            curated_observation: rxn
                .map(|r| lang.reaction_observations(r))
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            temp_c: self.temp_c,
            pressure_atm: self.pressure_atm,
            yield_pct: self.yield_pct,
            limiting,
            excess,
            products_summary,
            dh_kj_mol: dh,
            total_heat_kj: q,
            dg_kj_mol: dg,
            gas_produced_l: gas_l,
            est_delta_temp_c: est_dt,
            est_final_ph: est_ph,
            lang,
        };
        self.llm.explain(prompt_input, ctx.clone());
    }

    fn draw_ai_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let lang = self.lang;
        let is_web = cfg!(target_arch = "wasm32");
        if is_web {
            self.llm.ensure_probed(ctx);
            if !self.llm.is_model_available()
                && !self.llm.is_busy()
                && !matches!(self.llm.phase(), LlmPhase::Error(_))
                && self.llm.output().is_empty()
            {
                card_frame(pal, Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(lang.pick("AI DESCRIPTION", "DESCRIERE AI"))
                                .size(10.6)
                                .strong()
                                .color(pal.muted),
                        );
                        ui.label(
                            RichText::new(lang.pick(
                                "No GPU AI backend configured (set AI_UPSTREAM), or run locally on CPU in desktop builds:",
                                "Niciun server AI configurat (setează AI_UPSTREAM), sau rulează local pe CPU în versiunea desktop:",
                            ))
                            .size(11.2)
                            .color(pal.muted),
                        );
                        ui.hyperlink_to(
                            lang.pick("Download Desktop Release", "Descarcă versiunea desktop"),
                            "https://github.com/polychroms/ChimSim/releases",
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                self.show_ai_panel = false;
                            }
                        });
                    });
                });
                return;
            }
        }
        let phase = self.llm.phase().clone();
        let backend = self.llm.backend();
        let quota = self.llm.server_quota();
        let busy = self.llm.is_busy();
        let available = self.llm.is_model_available();
        let loaded = self.llm.is_loaded();
        let has_output = !self.llm.output().is_empty();
        let has_eq = self.balanced.is_some();

        let mut do_explain = false;
        let mut do_download = false;
        let mut do_cancel = false;
        let mut do_clear = false;
        let mut do_unload = false;
        let mut do_delete = false;
        let mut do_copy = false;
        let mut do_close = false;
        let mut switch_backend: Option<AiBackend> = None;

        let badge_color = match &phase {
            LlmPhase::Ready => pal.ok,
            LlmPhase::Downloading { .. } | LlmPhase::Loading | LlmPhase::Generating { .. } => {
                pal.accent
            }
            LlmPhase::Error(_) => pal.danger,
            LlmPhase::NotDownloaded => pal.muted,
        };

        card_frame(pal, Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 5.0;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(
                    RichText::new(lang.pick("AI DESCRIPTION", "DESCRIERE AI"))
                        .size(10.6)
                        .strong()
                        .color(pal.muted),
                );
                ui.label(
                    RichText::new(self.llm.display_model())
                        .size(10.5)
                        .family(FontFamily::Monospace)
                        .color(pal.muted),
                );
                badge(
                    ui,
                    &lang.llm_phase_text(&phase),
                    badge_color,
                    soft_tint(badge_color, pal.panel, 0.16),
                );
                if is_web || backend == AiBackend::Server {
                    let (q_text, q_col) = match quota {
                        Some((used, limit)) => {
                            let rem = limit.saturating_sub(used);
                            let col = if rem == 0 {
                                pal.danger
                            } else if rem <= 1 {
                                pal.warn
                            } else {
                                pal.ok
                            };
                            (
                                match lang {
                                    Lang::En => format!("{rem}/{limit} left (24h)"),
                                    Lang::Ro => format!("{rem}/{limit} rămase (24h)"),
                                },
                                col,
                            )
                        }
                        None => (
                            if is_web {
                                lang.pick("5/day limit", "Limită 5/zi").to_owned()
                            } else {
                                lang.pick("10/day limit", "Limită 10/zi").to_owned()
                            },
                            pal.muted,
                        ),
                    };
                    badge(ui, &q_text, q_col, soft_tint(q_col, pal.panel, 0.14));
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let close_btn = egui::Button::new(RichText::new("×").size(12.0).color(pal.muted))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::new(20.0, 20.0));
                    if ui
                        .add(close_btn)
                        .on_hover_text(lang.pick("Hide AI panel", "Ascunde panoul AI"))
                        .clicked()
                    {
                        do_close = true;
                    }

                    if !is_web && backend == AiBackend::Local {
                        let cfg_btn = flat_button(
                            lang.pick("Model", "Model"),
                            if self.show_ai_settings { pal.accent } else { pal.muted },
                            if self.show_ai_settings { pal.accent_soft } else { pal.panel_alt },
                            if self.show_ai_settings { pal.accent } else { pal.border },
                        );
                        if ui.add(cfg_btn).clicked() {
                            self.show_ai_settings = !self.show_ai_settings;
                        }
                    }

                    if !is_web {
                        let srv_active = backend == AiBackend::Server;
                        let loc_active = backend == AiBackend::Local;
                        let srv_btn = flat_button(
                            lang.pick("Server (10/d)", "Server (10/zi)"),
                            if srv_active { pal.accent } else { pal.muted },
                            if srv_active { pal.accent_soft } else { pal.panel_alt },
                            if srv_active { pal.accent } else { pal.border },
                        );
                        if ui
                            .add_enabled(!busy, srv_btn)
                            .on_hover_text(lang.pick(
                                "Run on ChimSim GPU server (10 explanations / 24h limit)",
                                "Rulează pe serverul GPU ChimSim (limită 10 explicații / 24h)",
                            ))
                            .clicked()
                        {
                            switch_backend = Some(AiBackend::Server);
                        }
                        let loc_btn = flat_button(
                            lang.pick("Local", "Local"),
                            if loc_active { pal.accent } else { pal.muted },
                            if loc_active { pal.accent_soft } else { pal.panel_alt },
                            if loc_active { pal.accent } else { pal.border },
                        );
                        if ui
                            .add_enabled(!busy, loc_btn)
                            .on_hover_text(lang.pick(
                                "Run unlimited offline on local GPU / NPU / CPU",
                                "Rulează nelimitat offline pe GPU / NPU / CPU local",
                            ))
                            .clicked()
                        {
                            switch_backend = Some(AiBackend::Local);
                        }
                    }

                    if busy {
                        let stop_btn = flat_button(
                            lang.pick("Stop", "Oprește"),
                            pal.danger,
                            soft_tint(pal.danger, pal.panel, 0.14),
                            pal.danger,
                        );
                        if ui.add(stop_btn).clicked() {
                            do_cancel = true;
                        }
                    } else if has_eq {
                        let label = if !available {
                            lang.pick("Download & Explain (~379 MB)", "Descarcă și explică (~379 MB)")
                        } else if has_output {
                            lang.pick("Regenerate", "Regenerează")
                        } else {
                            lang.pick("Explain", "Explică")
                        };
                        let go_btn = egui::Button::new(
                            RichText::new(label).size(11.3).color(Color32::WHITE),
                        )
                        .fill(pal.accent)
                        .stroke(Stroke::new(1.0_f32, pal.accent))
                        .corner_radius(CornerRadius::same(3))
                        .min_size(Vec2::new(0.0, 22.0));
                        if ui.add(go_btn).clicked() {
                            do_explain = true;
                        }
                    }

                    if has_output && !busy {
                        if ui
                            .add(flat_button(lang.pick("Clear", "Golește"), pal.muted, pal.panel_alt, pal.border))
                            .clicked()
                        {
                            do_clear = true;
                        }
                        if ui
                            .add(flat_button(lang.pick("Copy", "Copiază"), pal.text, pal.panel_alt, pal.border))
                            .clicked()
                        {
                            do_copy = true;
                        }
                    }
                });
            });

            if let LlmPhase::Downloading { file, downloaded, total } = &phase {
                let dl_mb = *downloaded as f64 / 1_048_576.0;
                let (frac, text) = if *total > 0 {
                    let tot_mb = *total as f64 / 1_048_576.0;
                    (
                        (*downloaded as f32 / *total as f32).clamp(0.0, 1.0),
                        format!("{file}  ·  {dl_mb:.1} / {tot_mb:.1} MB"),
                    )
                } else {
                    (0.0, format!("{file}  ·  {dl_mb:.1} MB"))
                };
                ui.add(
                    egui::ProgressBar::new(frac)
                        .desired_height(15.0)
                        .text(RichText::new(text).size(10.4).family(FontFamily::Monospace)),
                );
            } else if let LlmPhase::Error(err) = &phase {
                ui.label(RichText::new(err).size(11.4).color(pal.danger));
            }

            if has_output {
                result_box(pal).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            RichText::new(self.llm.output()).size(12.0).color(pal.text),
                        )
                        .wrap()
                        .selectable(true),
                    );
                });
                let foot_note = if is_web || backend == AiBackend::Server {
                    lang.pick(
                        "Generated on ChimSim's GPU server (0.5B EN/RO) — verify chemistry details against the calculated values below.",
                        "Generat pe serverul GPU ChimSim (0.5B RO/EN) — verifică detaliile chimice față de valorile calculate mai jos.",
                    )
                } else {
                    lang.pick(
                        "Generated locally by a 0.5B model — verify chemistry details against the calculated values below.",
                        "Generat local de un model 0.5B — verifică detaliile chimice față de valorile calculate mai jos.",
                    )
                };
                ui.label(RichText::new(foot_note).size(10.0).color(pal.muted));
            } else if !busy && !matches!(phase, LlmPhase::Error(_)) {
                let prompt_hint = if is_web {
                    lang.pick(
                        "Hosted on ChimSim's GPU server (5 explanations / 24h per IP). For unlimited local GPU / CPU runs, use ChimSim Desktop (-ai).",
                        "Rulează pe serverul GPU ChimSim (limită 5 explicații / 24h per IP). Pentru rulare locală nelimitată pe GPU / CPU, folosește ChimSim Desktop (-ai).",
                    )
                } else if backend == AiBackend::Server {
                    lang.pick(
                        "Using ChimSim GPU server (10 explanations / 24h per IP). Switch to Local anytime for unlimited offline runs.",
                        "Rulează pe serverul GPU ChimSim (limită 10 explicații / 24h per IP). Poți comuta la Local oricând pentru rulare nelimitată offline.",
                    )
                } else if available {
                    lang.pick(
                        "Model is ready offline. Click Explain to generate a concise reaction description.",
                        "Modelul este disponibil offline. Apasă Explică pentru o descriere concisă a reacției.",
                    )
                } else {
                    lang.pick(
                        "Optional on-device ChimSim 0.5B EN/RO model (runs on GPU/accelerator via Vulkan or Metal with CPU fallback). Downloaded once from physim.polychroms.dev and cached — or switch to Server (10/day).",
                        "Model local opțional ChimSim 0.5B RO/EN (rulează pe GPU/accelerator via Vulkan sau Metal, cu rezervă pe CPU). Se descarcă de pe physim.polychroms.dev — sau comută la Server (10/zi).",
                    )
                };
                ui.label(RichText::new(prompt_hint).size(11.1).color(pal.muted));
            }

            if !is_web && backend == AiBackend::Local && self.show_ai_settings {
                ui.separator();
                let cached_mb = self.llm.cached_bytes() as f64 / 1_048_576.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    ui.label(
                        RichText::new(format!(
                            "Cache: {} ({cached_mb:.1} MB)",
                            self.llm.cache_dir().display()
                        ))
                        .size(10.4)
                        .family(FontFamily::Monospace)
                        .color(pal.muted),
                    );
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.label(
                        RichText::new(lang.pick("Custom GGUF:", "GGUF local:"))
                            .size(11.0)
                            .color(pal.muted),
                    );
                    let edit = ui.add(
                        egui::TextEdit::singleline(&mut self.custom_gguf_buf)
                            .font(FontId::new(11.0, FontFamily::Monospace))
                            .hint_text(lang.pick(
                                "Optional path to local Qwen2.5-0.5B .gguf file...",
                                "Cale opțională către fișierul local Qwen2.5-0.5B .gguf...",
                            ))
                            .desired_width((ui.available_width() - 280.0).max(160.0)),
                    );
                    if edit.changed() {
                        self.llm.set_custom_gguf(self.custom_gguf_buf.clone());
                    }
                    if !busy && !available && self.custom_gguf_buf.trim().is_empty() {
                        if ui
                            .add(flat_button(
                                lang.pick("Download only", "Doar descarcă"),
                                pal.text,
                                pal.panel_alt,
                                pal.border,
                            ))
                            .clicked()
                        {
                            do_download = true;
                        }
                    }
                    if loaded && !busy {
                        if ui
                            .add(flat_button(
                                lang.pick("Unload RAM", "Eliberează RAM"),
                                pal.text,
                                pal.panel_alt,
                                pal.border,
                            ))
                            .clicked()
                        {
                            do_unload = true;
                        }
                    }
                    if self.llm.cached_bytes() > 0 && !busy {
                        if ui
                            .add(flat_button(
                                lang.pick("Delete cache", "Șterge cache"),
                                pal.danger,
                                soft_tint(pal.danger, pal.panel, 0.12),
                                pal.danger,
                            ))
                            .clicked()
                        {
                            do_delete = true;
                        }
                    }
                });
            }
        });

        if let Some(target) = switch_backend {
            self.llm.set_backend(target, ctx);
        }
        if do_copy {
            ctx.copy_text(self.llm.output().to_owned());
            self.set_toast(lang.pick("Copied AI description", "Descriere AI copiată"));
        }
        if do_clear {
            self.llm.clear_output();
        }
        if do_cancel {
            self.llm.cancel();
        }
        if do_download {
            self.llm.start_download(ctx.clone());
        }
        if do_explain {
            self.trigger_ai_explain(ctx);
        }
        if do_unload {
            self.llm.unload();
            self.set_toast(lang.pick("Unloaded model from RAM", "Model eliberat din RAM"));
        }
        if do_delete {
            match self.llm.delete_cached_model() {
                Ok(()) => self.set_toast(lang.pick("Deleted cached model", "Modelul din cache a fost șters")),
                Err(e) => self.set_toast(e),
            }
        }
        if do_close {
            if !busy {
                self.llm.clear_output();
            }
            self.show_ai_panel = false;
        }
    }

    fn draw_reactants_card(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let lang = self.lang;
        let mut changed = false;
        let mut remove_idx: Option<usize> = None;
        let mut submit_quick = false;
        let allow_remove = self.mode == CalcMode::MixReactants;
        let exp_rows = self.experiment.as_ref().map(|e| e.rows.clone());

        card_frame(pal, Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(lang.pick("REACTANT QUANTITIES", "CANTITĂȚI REACTANȚI"))
                        .size(10.6)
                        .strong()
                        .color(pal.muted),
                );
                if self.mode == CalcMode::CustomEquation {
                    ui.label(
                        RichText::new(lang.pick(
                            "(synced to equation reactants)",
                            "(sincronizate cu reactanții ecuației)",
                        ))
                        .size(10.5)
                        .color(pal.muted),
                    );
                }
            });

            if !self.inputs.is_empty() {
                egui::Grid::new("reactant_inputs_grid")
                    .num_columns(8)
                    .striped(true)
                    .spacing(Vec2::new(10.0, 3.0))
                    .min_col_width(36.0)
                    .show(ui, |ui| {
                        for (hdr, right) in [
                            (lang.pick("Species", "Specie"), false),
                            (lang.pick("Phase", "Fază"), false),
                            (lang.pick("Amount", "Cantitate"), false),
                            (lang.pick("Unit", "Unit."), false),
                            (lang.pick("Molarity (M)", "Molaritate (M)"), false),
                            (lang.pick("Initial (mol)", "Inițial (mol)"), true),
                            (lang.pick("Status", "Statut"), false),
                            ("", false),
                        ] {
                            if right {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(RichText::new(hdr).size(10.8).strong().color(pal.muted));
                                });
                            } else {
                                ui.label(RichText::new(hdr).size(10.8).strong().color(pal.muted));
                            }
                        }
                        ui.end_row();

                        for (idx, inp) in self.inputs.iter_mut().enumerate() {
                            let canon = engine::canonical_formula(&inp.formula);
                            let matched_row = exp_rows.as_ref().and_then(|rows| {
                                find_reactant_row(rows, &canon)
                            });

                            // Species formula + concise name
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.label(formula_job(&inp.formula, 13.0, pal.text));
                                let shown_label = localized_reactant_label(inp, &canon, lang);
                                if !shown_label.is_empty()
                                    && !shown_label.eq_ignore_ascii_case(&inp.formula)
                                {
                                    ui.label(
                                        RichText::new(truncate_chars(&shown_label, 28))
                                            .size(11.0)
                                            .color(pal.muted),
                                    );
                                }
                            });

                            // Phase ComboBox
                            egui::ComboBox::from_id_salt(("phase_cb", idx))
                                .width(48.0)
                                .selected_text(inp.phase.code())
                                .show_ui(ui, |ui| {
                                    for &ph in SELECTABLE_PHASES {
                                        if ui
                                            .selectable_value(&mut inp.phase, ph, ph.code())
                                            .changed()
                                        {
                                            if ph != Phase::Aqueous {
                                                inp.molarity = None;
                                            } else if inp.molarity.is_none()
                                                && !is_ionic(&canon)
                                            {
                                                inp.molarity = Some(1.0);
                                            }
                                            changed = true;
                                        }
                                    }
                                });

                            // Adaptive DragValue for Amount
                            let speed = (inp.amount.abs() * 0.02).clamp(0.01, 5.0);
                            if ui
                                .add_sized(
                                    [78.0, 20.0],
                                    egui::DragValue::new(&mut inp.amount)
                                        .range(0.0..=1_000_000.0)
                                        .speed(speed)
                                        .max_decimals(4),
                                )
                                .changed()
                            {
                                changed = true;
                            }

                            // Unit ComboBox
                            egui::ComboBox::from_id_salt(("unit_cb", idx))
                                .width(50.0)
                                .selected_text(inp.unit.label())
                                .show_ui(ui, |ui| {
                                    for &u in QuantityUnit::ALL {
                                        if ui
                                            .selectable_value(&mut inp.unit, u, u.label())
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });

                            // Molarity control
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                if let Some(ref mut m) = inp.molarity {
                                    let m_speed = (m.abs() * 0.02).clamp(0.01, 0.5);
                                    if ui
                                        .add_sized(
                                            [66.0, 20.0],
                                            egui::DragValue::new(m)
                                                .range(0.0..=25.0)
                                                .speed(m_speed)
                                                .max_decimals(3)
                                                .suffix(" M"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    let clear_m = egui::Button::new(
                                        RichText::new("×").size(10.5).color(pal.muted),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE)
                                    .min_size(Vec2::new(16.0, 18.0));
                                    if ui
                                        .add(clear_m)
                                        .on_hover_text(lang.pick("Clear molarity", "Șterge molaritatea"))
                                        .clicked()
                                    {
                                        inp.molarity = None;
                                        changed = true;
                                    }
                                } else if inp.phase == Phase::Aqueous {
                                    let set_btn = egui::Button::new(
                                        RichText::new("+M").size(10.5).color(pal.accent),
                                    )
                                    .fill(pal.accent_soft)
                                    .stroke(Stroke::new(1.0_f32, pal.accent))
                                    .corner_radius(CornerRadius::same(2))
                                    .min_size(Vec2::new(34.0, 19.0));
                                    if ui
                                        .add(set_btn)
                                        .on_hover_text(lang.pick(
                                            "Set solution molarity (mol/L)",
                                            "Setează molaritatea soluției (mol/L)",
                                        ))
                                        .clicked()
                                    {
                                        inp.molarity = Some(1.0);
                                        inp.unit = QuantityUnit::Milliliters;
                                        changed = true;
                                    }
                                } else {
                                    let set_btn = egui::Button::new(
                                        RichText::new("+M").size(10.5).color(pal.muted),
                                    )
                                    .fill(pal.panel_alt)
                                    .stroke(Stroke::new(1.0_f32, pal.border))
                                    .corner_radius(CornerRadius::same(2))
                                    .min_size(Vec2::new(34.0, 19.0));
                                    if ui
                                        .add(set_btn)
                                        .on_hover_text(lang.pick(
                                            "Convert into an aqueous molar solution",
                                            "Convertește în soluție apoasă molară",
                                        ))
                                        .clicked()
                                    {
                                        inp.phase = Phase::Aqueous;
                                        inp.molarity = Some(1.0);
                                        inp.unit = QuantityUnit::Milliliters;
                                        changed = true;
                                    }
                                }
                            });

                            // Initial moles readout
                            let init_mol = matched_row
                                .map(|r| r.initial_mol)
                                .or_else(|| preview_moles(inp, self.temp_c, self.pressure_atm));
                            let mol_str = init_mol
                                .map(|m| format!("{m:.4}"))
                                .unwrap_or_else(|| "—".to_owned());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(mol_str)
                                        .size(11.6)
                                        .family(FontFamily::Monospace)
                                        .color(pal.text),
                                );
                            });

                            // Status badge
                            if let Some(row) = matched_row {
                                draw_status_badge(ui, row.status, pal, lang);
                            } else {
                                ui.label(RichText::new("—").size(11.0).color(pal.muted));
                            }

                            // Remove button
                            if allow_remove {
                                let rm = egui::Button::new(
                                    RichText::new("×").size(12.5).color(pal.muted),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE)
                                .min_size(Vec2::new(20.0, 19.0));
                                if ui
                                    .add(rm)
                                    .on_hover_text(lang.pick("Remove reactant", "Elimină reactant"))
                                    .clicked()
                                {
                                    remove_idx = Some(idx);
                                }
                            } else {
                                ui.label("");
                            }
                            ui.end_row();
                        }
                    });
            }

            // Quick add reactant footer row
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.quick_reactant)
                        .font(FontId::new(11.8, FontFamily::Monospace))
                        .hint_text(lang.pick(
                            "Add formula (e.g. NaOH, Fe, H2SO4)...",
                            "Adaugă formulă (ex. NaOH, Fe, H2SO4)...",
                        ))
                        .desired_width(275.0)
                        .margin(Margin::symmetric(6, 3)),
                );
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit_quick = true;
                }
                let add_btn = flat_button(lang.pick("Add", "Adaugă"), pal.text, pal.panel_alt, pal.border);
                if ui.add(add_btn).clicked() {
                    submit_quick = true;
                }
                let pt_btn = flat_button(
                    if self.show_ptable_drawer {
                        lang.pick("Hide P-Table", "Ascunde Tabel P.")
                    } else {
                        lang.pick("Toggle P-Table", "Tabel periodic")
                    },
                    pal.accent,
                    pal.accent_soft,
                    pal.accent,
                );
                if ui.add(pt_btn).clicked() {
                    self.show_ptable_drawer = !self.show_ptable_drawer;
                }
            });
        });

        if let Some(idx) = remove_idx {
            let removed = self.inputs.remove(idx);
            self.recompute();
            self.set_toast(format!("{} {}", lang.pick("Removed", "Eliminat"), removed.formula));
        } else if changed {
            self.recompute();
        }
        if submit_quick {
            self.add_quick_reactant_text();
        }
    }

    fn draw_kpi_strip(&self, ui: &mut egui::Ui, pal: &Palette, res: &ExperimentResult) {
        let lang = self.lang;
        let limiting_val = if res.limiting_formulas.is_empty() {
            "—".to_owned()
        } else {
            res.limiting_formulas.join(", ")
        };
        let limiting_sub = if res.limiting_formulas.len() > 1 {
            lang.pick("Stoichiometric tie", "Echivalență stoech.").to_owned()
        } else if res.limiting_formulas.is_empty() {
            lang.pick("Enter amounts", "Introdu cantități").to_owned()
        } else {
            res.rows
                .iter()
                .find(|r| !r.is_product && r.status == SpeciesStatus::Limiting)
                .map(|r| format!("{:.3} mol", r.initial_mol))
                .unwrap_or_default()
        };

        let xi_val = format!("{:.4}", res.actual_extent_mol);
        let xi_sub = if (res.yield_pct - 100.0).abs() > 0.05 {
            format!("{} {:.4} mol", lang.pick("theor.", "teor."), res.extent_mol)
        } else {
            "mol rxn".to_owned()
        };

        let (dh_val, dh_sub, dh_color) = match res.dh_kj_mol {
            Some(dh) => (
                format!("{dh:+.1} kJ/mol"),
                lang.thermo_source(res.thermo_source).to_owned(),
                thermo_color(dh, pal),
            ),
            None => (
                "—".to_owned(),
                lang.pick("Unavailable", "Indisponibil").to_owned(),
                pal.muted,
            ),
        };

        let (q_val, q_sub, q_color) = match res.total_heat_kj {
            Some(q) => {
                let tag = if q < -1e-4 {
                    lang.pick("EXOTHERMIC", "EXOTERMĂ")
                } else if q > 1e-4 {
                    lang.pick("ENDOTHERMIC", "ENDOTERMĂ")
                } else {
                    lang.pick("THERMONEUTRAL", "TERMONEUTRĂ")
                };
                (format!("{q:+.2} kJ"), tag.to_owned(), thermo_color(q, pal))
            }
            None => ("—".to_owned(), lang.pick("No ΔH°", "Fără ΔH°").to_owned(), pal.muted),
        };

        let mut cards: Vec<(&str, String, String, Color32)> = vec![
            (lang.pick("LIMITING REAGENT", "REACTANT LIMITANT"), limiting_val, limiting_sub, pal.accent),
            (lang.pick("EXTENT ξ (MOL)", "AVANSARE ξ (MOL)"), xi_val, xi_sub, pal.text),
            ("ΔH° (KJ/MOL)", dh_val, dh_sub, dh_color),
            (lang.pick("HEAT q (KJ)", "CĂLDURĂ q (KJ)"), q_val, q_sub, q_color),
        ];

        if let Some(dg) = res.dg_kj_mol {
            let spont = if dg < -0.1 {
                lang.pick("Spontaneous", "Spontană")
            } else if dg > 0.1 {
                lang.pick("Non-spontaneous", "Nespontană")
            } else {
                lang.pick("At equilibrium", "La echilibru")
            };
            cards.push((
                "ΔG° (KJ/MOL)",
                format!("{dg:+.1} kJ/mol"),
                spont.to_owned(),
                if dg < -0.1 { pal.ok } else { pal.text },
            ));
        }

        cards.push((
            lang.pick("GAS EVOLVED", "GAZ DEGAJAT"),
            format!("{:.2} L", res.total_gas_produced_l),
            format!("{:.0} °C / {:.2} atm", self.temp_c, self.pressure_atm),
            if res.total_gas_produced_l > 0.0 {
                pal.endo
            } else {
                pal.muted
            },
        ));

        if res.aqueous_volume_l > 0.0 {
            let dt_part = res
                .est_delta_temp_c
                .map(|dt| format!("{dt:+.1}°C"))
                .unwrap_or_else(|| "—".to_owned());
            let ph_part = res
                .est_final_ph
                .map(|ph| format!("pH {ph:.2}"))
                .unwrap_or_else(|| "pH —".to_owned());
            cards.push((
                "EST. ΔT / pH",
                format!("{dt_part} | {ph_part}"),
                format!("V(aq) {:.0} mL", res.aqueous_volume_l * 1000.0),
                pal.text,
            ));
        }

        let gap = 5.0;
        let avail_w = ui.available_width();
        let cols = if avail_w >= cards.len() as f32 * 116.0 {
            cards.len()
        } else {
            ((avail_w / 145.0).floor() as usize).clamp(2, 4)
        };
        let card_w = ((avail_w - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(110.0);

        for chunk in cards.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (title, value, sub, val_color) in chunk {
                    card_frame(pal, Margin::symmetric(8, 4)).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width((card_w - 18.0).max(80.0));
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new(*title)
                                    .size(9.3)
                                    .strong()
                                    .color(pal.muted),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(value)
                                        .size(12.2)
                                        .strong()
                                        .family(FontFamily::Monospace)
                                        .color(*val_color),
                                )
                                .truncate(),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(sub).size(9.8).color(pal.muted),
                                )
                                .truncate(),
                            );
                        });
                    });
                }
            });
        }
    }

    fn draw_stoich_table_card(&self, ui: &mut egui::Ui, pal: &Palette, res: &ExperimentResult) {
        let lang = self.lang;
        card_frame(pal, Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;

            ui.label(
                RichText::new(lang.pick(
                    "STOICHIOMETRY BALANCE TABLE",
                    "TABEL DE BILANȚ STOECHIOMETRIC",
                ))
                .size(10.6)
                .strong()
                .color(pal.muted),
            );

            ScrollArea::horizontal()
                .id_salt("stoich_table_hscroll")
                .show(ui, |ui| {
                    egui::Grid::new("stoich_balance_grid")
                        .num_columns(11)
                        .striped(true)
                        .spacing(Vec2::new(12.0, 3.0))
                        .min_col_width(34.0)
                        .show(ui, |ui| {
                            let headers = [
                                (lang.pick("Side", "Rol"), false),
                                (lang.pick("Formula", "Formulă"), false),
                                (lang.pick("Coeff", "Coef."), true),
                                ("M (g/mol)", true),
                                (lang.pick("Initial (mol)", "Inițial (mol)"), true),
                                (lang.pick("Initial (g)", "Inițial (g)"), true),
                                (lang.pick("Change (mol)", "Variație (mol)"), true),
                                ("Final (mol)", true),
                                ("Final (g)", true),
                                (lang.pick("Final Vol", "Vol. final"), true),
                                (lang.pick("Status", "Statut"), false),
                            ];
                            for (hdr, right) in headers {
                                if right {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(hdr)
                                                .size(10.6)
                                                .strong()
                                                .color(pal.muted),
                                        );
                                    });
                                } else {
                                    ui.label(
                                        RichText::new(hdr)
                                            .size(10.6)
                                            .strong()
                                            .color(pal.muted),
                                    );
                                }
                            }
                            ui.end_row();

                            for row in &res.rows {
                                let (side_txt, side_fg) = if row.is_product {
                                    ("P", pal.ok)
                                } else {
                                    ("R", pal.accent)
                                };
                                badge(
                                    ui,
                                    side_txt,
                                    side_fg,
                                    soft_tint(side_fg, pal.panel, 0.16),
                                );

                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    ui.label(formula_job(&row.formula, 12.2, pal.text));
                                    if row.phase != Phase::Unknown {
                                        ui.label(
                                            RichText::new(format!("({})", row.phase.code()))
                                                .size(10.0)
                                                .color(pal.muted),
                                        );
                                    }
                                });

                                mono_right(ui, &row.coeff.to_string(), pal.text);
                                mono_right(ui, &format!("{:.3}", row.molar_mass), pal.muted);
                                mono_right(ui, &format!("{:.4}", row.initial_mol), pal.text);
                                mono_right(ui, &format!("{:.3}", row.initial_g), pal.text);

                                let delta_color = if row.delta_mol < -1e-9 {
                                    pal.exo
                                } else if row.delta_mol > 1e-9 {
                                    pal.ok
                                } else {
                                    pal.muted
                                };
                                mono_right(ui, &format!("{:+.4}", row.delta_mol), delta_color);
                                mono_right(ui, &format!("{:.4}", row.final_mol), pal.text);
                                mono_right(ui, &format!("{:.3}", row.final_g), pal.text);
                                mono_right(
                                    ui,
                                    &format_volume_opt(row.final_volume_l),
                                    if row.phase == Phase::Gas && row.final_volume_l.is_some() {
                                        pal.endo
                                    } else {
                                        pal.muted
                                    },
                                );
                                draw_status_badge(ui, row.status, pal, lang);
                                ui.end_row();
                            }
                        });
                });

            let mass_in: f64 = res
                .rows
                .iter()
                .filter(|r| !r.is_product)
                .map(|r| r.initial_g)
                .sum();
            let mass_out: f64 = res.rows.iter().map(|r| r.final_g).sum();
            let diff = (mass_out - mass_in).abs();
            let balanced_ok = mass_in > 0.0 && diff <= (mass_in * 1e-3).max(0.01);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let note = match (lang, (res.yield_pct - 100.0).abs() <= 0.05) {
                    (Lang::En, true) => format!("Mass in: {mass_in:.2} g  |  Mass out: {mass_out:.2} g"),
                    (Lang::Ro, true) => format!("Masă intrată: {mass_in:.2} g  |  Masă ieșită: {mass_out:.2} g"),
                    (Lang::En, false) => format!(
                        "Mass in: {mass_in:.2} g  |  Mass out (unreacted + product, {:.1}% yield): {mass_out:.2} g",
                        res.yield_pct
                    ),
                    (Lang::Ro, false) => format!(
                        "Masă intrată: {mass_in:.2} g  |  Masă ieșită (nereacț. + produs, rand. {:.1}%): {mass_out:.2} g",
                        res.yield_pct
                    ),
                };
                ui.label(
                    RichText::new(note)
                        .size(10.8)
                        .family(FontFamily::Monospace)
                        .color(pal.muted),
                );
                if balanced_ok {
                    ui.label(
                        RichText::new(lang.pick("Conserved", "Conservată"))
                            .size(10.6)
                            .strong()
                            .color(pal.ok),
                    );
                }
            });
        });
    }

    fn draw_diagrams_row(&mut self, ui: &mut egui::Ui, pal: &Palette, res: &ExperimentResult) {
        let chart_h = 158.0;
        let lang = self.lang;
        if ui.available_width() >= 760.0 {
            ui.columns(2, |cols| {
                self.draw_stoich_chart_card(&mut cols[0], pal, res, chart_h);
                draw_energy_chart_card(&mut cols[1], pal, res, chart_h, lang);
            });
        } else {
            self.draw_stoich_chart_card(ui, pal, res, chart_h);
            draw_energy_chart_card(ui, pal, res, chart_h, lang);
        }
    }

    fn draw_stoich_chart_card(
        &mut self,
        ui: &mut egui::Ui,
        pal: &Palette,
        res: &ExperimentResult,
        chart_h: f32,
    ) {
        let init_color = if pal.dark {
            Color32::from_rgb(92, 114, 138)
        } else {
            Color32::from_rgb(138, 155, 174)
        };
        let excess_color = pal.warn;
        let prod_color = pal.ok;

        card_frame(pal, Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let lang = self.lang;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(lang.pick(
                        "STOICHIOMETRY COMPARISON",
                        "COMPARAȚIE STOECHIOMETRICĂ",
                    ))
                    .size(10.5)
                    .strong()
                    .color(pal.muted),
                );
                legend_dot(ui, init_color, lang.pick("Init", "Iniț."), pal.muted);
                legend_dot(ui, excess_color, "Final R", pal.muted);
                legend_dot(ui, prod_color, "Final P", pal.muted);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for (unit, label) in [(ChartUnit::Grams, "g"), (ChartUnit::Moles, "mol")] {
                        let active = self.chart_unit == unit;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(10.6)
                                .color(if active { Color32::WHITE } else { pal.muted }),
                        )
                        .fill(if active { pal.accent } else { pal.panel_alt })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if active { pal.accent } else { pal.border },
                        ))
                        .corner_radius(CornerRadius::same(2))
                        .min_size(Vec2::new(30.0, 18.0));
                        if ui.add(btn).clicked() {
                            self.chart_unit = unit;
                        }
                    }
                });
            });

            let avail_w = ui.available_width().max(180.0);
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(avail_w, chart_h), Sense::hover());
            let painter = ui.painter_at(rect);

            let plot = Rect::from_min_max(
                Pos2::new(rect.left() + 46.0, rect.top() + 14.0),
                Pos2::new(rect.right() - 10.0, rect.bottom() - 28.0),
            );
            if plot.width() <= 20.0 || plot.height() <= 20.0 || res.rows.is_empty() {
                return;
            }

            let get_vals = |r: &SpeciesResult| match self.chart_unit {
                ChartUnit::Moles => (r.initial_mol.max(0.0), r.final_mol.max(0.0)),
                ChartUnit::Grams => (r.initial_g.max(0.0), r.final_g.max(0.0)),
            };

            let raw_max = res
                .rows
                .iter()
                .map(get_vals)
                .fold(0.0_f64, |acc, (a, b)| acc.max(a).max(b));
            let y_max = nice_ceil(raw_max.max(1e-6));

            // 4 horizontal gridlines + baseline
            let grid_color = soft_tint(pal.border, pal.panel, 0.65);
            let tick_font = FontId::new(9.5, FontFamily::Monospace);
            for step in 0..=4 {
                let frac = step as f32 / 4.0;
                let y = plot.bottom() - frac * plot.height();
                let stroke = if step == 0 {
                    Stroke::new(1.0_f32, pal.border)
                } else {
                    Stroke::new(1.0_f32, grid_color)
                };
                painter.hline(plot.x_range(), y, stroke);
                let tick_val = y_max * (step as f64 / 4.0);
                painter.text(
                    Pos2::new(plot.left() - 6.0, y),
                    egui::Align2::RIGHT_CENTER,
                    format_compact(tick_val),
                    tick_font.clone(),
                    pal.muted,
                );
            }

            let n = res.rows.len();
            let col_w = plot.width() / n as f32;
            let bar_gap = (col_w * 0.08).clamp(2.0, 6.0);
            let bar_w = ((col_w * 0.68 - bar_gap) * 0.5).clamp(6.0, 28.0);
            let hover_pos = response.hover_pos();
            let mut hovered_row: Option<&SpeciesResult> = None;
            let top_cap = CornerRadius {
                nw: 2,
                ne: 2,
                sw: 0,
                se: 0,
            };
            let val_font = FontId::new(9.0, FontFamily::Monospace);

            for (i, row) in res.rows.iter().enumerate() {
                let col_left = plot.left() + i as f32 * col_w;
                let col_rect = Rect::from_min_max(
                    Pos2::new(col_left + 1.0, plot.top()),
                    Pos2::new(col_left + col_w - 1.0, plot.bottom()),
                );
                if hover_pos.is_some_and(|p| col_rect.contains(p)) {
                    hovered_row = Some(row);
                    let hi = if pal.dark {
                        Color32::from_white_alpha(10)
                    } else {
                        Color32::from_black_alpha(10)
                    };
                    painter.rect_filled(col_rect, CornerRadius::ZERO, hi);
                }

                let cx = col_left + col_w * 0.5;
                let (v_init, v_final) = get_vals(row);
                let h_init = ((v_init / y_max) as f32 * plot.height()).clamp(0.0, plot.height());
                let h_final = ((v_final / y_max) as f32 * plot.height()).clamp(0.0, plot.height());

                let r_init = Rect::from_min_max(
                    Pos2::new(cx - bar_gap * 0.5 - bar_w, plot.bottom() - h_init),
                    Pos2::new(cx - bar_gap * 0.5, plot.bottom()),
                );
                let r_final = Rect::from_min_max(
                    Pos2::new(cx + bar_gap * 0.5, plot.bottom() - h_final),
                    Pos2::new(cx + bar_gap * 0.5 + bar_w, plot.bottom()),
                );

                let f_color = if row.is_product {
                    prod_color
                } else {
                    excess_color
                };

                if h_init >= 1.0 {
                    painter.rect_filled(r_init, top_cap, init_color);
                    if bar_w >= 16.0 {
                        painter.text(
                            Pos2::new(r_init.center().x, r_init.top() - 2.0),
                            egui::Align2::CENTER_BOTTOM,
                            format_compact(v_init),
                            val_font.clone(),
                            pal.muted,
                        );
                    }
                }
                if h_final >= 1.0 {
                    painter.rect_filled(r_final, top_cap, f_color);
                    if bar_w >= 16.0 {
                        painter.text(
                            Pos2::new(r_final.center().x, r_final.top() - 2.0),
                            egui::Align2::CENTER_BOTTOM,
                            format_compact(v_final),
                            val_font.clone(),
                            pal.text,
                        );
                    }
                }

                // Subscripted chemical formula centered under the bar pair
                let max_chars = ((col_w / 6.2).floor() as usize).clamp(4, 14);
                let short_formula = truncate_chars(&row.formula, max_chars);
                let label_size = if n > 7 { 9.8 } else { 10.8 };
                let galley = ui.fonts(|f| f.layout_job(formula_job(&short_formula, label_size, pal.text)));
                let gx = cx - galley.size().x * 0.5;
                let gy = plot.bottom() + 6.0;
                painter.galley(Pos2::new(gx, gy), galley, pal.text);
            }

            if let Some(row) = hovered_row {
                response.on_hover_ui_at_pointer(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(formula_job(
                        &format!("{} ({})", row.formula, row.phase.code()),
                        12.5,
                        pal.text,
                    ));
                    ui.label(
                        RichText::new(format!(
                            "{} {:.4} mol ({:.3} g)",
                            lang.pick("Initial:", "Inițial: "),
                            row.initial_mol,
                            row.initial_g
                        ))
                        .size(11.0)
                        .family(FontFamily::Monospace),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} {:+.4} mol ({:+.3} g)",
                            lang.pick("Change: ", "Variație:"),
                            row.delta_mol,
                            row.delta_g
                        ))
                        .size(11.0)
                        .family(FontFamily::Monospace),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} {:.4} mol ({:.3} g)",
                            lang.pick("Final:  ", "Final:   "),
                            row.final_mol,
                            row.final_g
                        ))
                        .size(11.0)
                        .family(FontFamily::Monospace),
                    );
                    if let Some(vol) = row.final_volume_l {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                lang.pick("Volume: ", "Volum:   "),
                                format_volume(vol)
                            ))
                                .size(11.0)
                                .family(FontFamily::Monospace)
                                .color(pal.endo),
                        );
                    }
                });
            }
        });
    }

    fn draw_reactions_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let lang = self.lang;
        self.ensure_rxn_filter();
        let snap = reaction_cache();
        let total = snap.rxns.len();
        let matched = self.rxn_filtered.len();
        let mut to_load: Option<&'static ReactionDef> = None;

        if self.rxn_selected_idx.is_none_or(|i| i >= total) && !self.rxn_filtered.is_empty() {
            self.rxn_selected_idx = Some(self.rxn_filtered[0]);
        }

        // Top compact filter bar (mirrors Library layout)
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
            let search = ui.add(
                egui::TextEdit::singleline(&mut self.rxn_search)
                    .hint_text(lang.pick(
                        "Search name, formula, condition, observation...",
                        "Caută nume, formulă, condiție, observație...",
                    ))
                    .desired_width(280.0),
            );
            if search.changed() {
                self.rxn_filter_ready = false;
            }
            if !self.rxn_search.is_empty()
                && ui
                    .small_button("×")
                    .on_hover_text(lang.pick("Clear search", "Șterge căutarea"))
                    .clicked()
            {
                self.rxn_search.clear();
                self.rxn_filter_ready = false;
            }

            let comm_n = reactions::community_count();
            if comm_n > 0 {
                let chip_lbl = format!("DB ({comm_n})");
                if filter_chip(ui, &chip_lbl, Some(pal.ok), self.rxn_community_only, pal).clicked()
                {
                    self.rxn_community_only = !self.rxn_community_only;
                    self.rxn_filter_ready = false;
                }
            }

            if self.rxn_category.is_some()
                || self.rxn_community_only
                || self.rxn_sort.is_some()
                || !self.rxn_search.is_empty()
            {
                if ui.small_button(lang.pick("Reset", "Resetează")).clicked() {
                    self.rxn_search.clear();
                    self.rxn_category = None;
                    self.rxn_community_only = false;
                    self.rxn_sort = None;
                    self.rxn_filter_ready = false;
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if ui
                    .small_button(lang.pick("+ New Reaction", "+ Reacție nouă"))
                    .on_hover_text(lang.pick(
                        "Create custom reaction preset (saved in PostgreSQL)",
                        "Creează preset de reacție nou (salvat în PostgreSQL)",
                    ))
                    .clicked()
                {
                    self.show_rxn_creator_win = true;
                    self.community.refresh_auth(ctx);
                }
                if !cfg!(target_arch = "wasm32") {
                    if ui
                        .small_button(lang.pick("Sync DB", "Sincr. DB"))
                        .clicked()
                    {
                        self.community.sync_catalog(ctx);
                    }
                }
                ui.label(
                    RichText::new(format!(
                        "{matched} / {total} {}",
                        lang.pick("reactions", "reacții")
                    ))
                    .monospace()
                    .size(11.0)
                    .color(pal.muted),
                );
            });
        });

        ui.add_space(4.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            if filter_chip(
                ui,
                lang.pick("All", "Toate"),
                None,
                self.rxn_category.is_none(),
                pal,
            )
            .clicked()
            {
                self.rxn_category = None;
                self.rxn_filter_ready = false;
            }
            for &cat in ReactionCategory::ALL {
                let active = self.rxn_category == Some(cat);
                let fg = reaction_category_color(cat, pal);
                if filter_chip(ui, lang.reaction_cat(cat), Some(fg), active, pal).clicked() {
                    self.rxn_category = if active { None } else { Some(cat) };
                    self.rxn_filter_ready = false;
                }
            }
        });

        ui.add_space(5.0);
        ui.separator();
        ui.add_space(4.0);

        self.ensure_rxn_filter();
        let snap = reaction_cache();
        let matched = self.rxn_filtered.len();

        // Right detail inspector panel (matching Library detail panel)
        SidePanel::right("rxn_detail_panel")
            .resizable(true)
            .default_width(300.0)
            .width_range(240.0..=400.0)
            .frame(Frame {
                fill: pal.panel,
                stroke: Stroke::new(1.0_f32, pal.border),
                corner_radius: CornerRadius::same(3),
                inner_margin: Margin::same(10),
                ..Default::default()
            })
            .show_inside(ui, |ui| {
                if let Some(sel_idx) = self.rxn_selected_idx.filter(|&i| i < snap.rxns.len()) {
                    let rxn = snap.rxns[sel_idx];
                    let cached = &snap.entries[sel_idx];
                    let cat_fg = reaction_category_color(rxn.category, pal);

                    ScrollArea::vertical()
                        .id_salt("rxn_detail_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let (bar, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width().max(40.0), 3.0),
                                Sense::hover(),
                            );
                            ui.painter().rect_filled(bar, CornerRadius::same(1), cat_fg);
                            ui.add_space(6.0);

                            ui.label(
                                RichText::new(lang.reaction_name(rxn))
                                    .strong()
                                    .size(14.0)
                                    .color(pal.text),
                            );
                            ui.add_space(4.0);

                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                badge(
                                    ui,
                                    lang.reaction_cat(rxn.category),
                                    cat_fg,
                                    soft_tint(cat_fg, pal.panel, 0.16),
                                );
                                if rxn.reversible {
                                    badge(
                                        ui,
                                        lang.pick("Reversible", "Reversibilă"),
                                        pal.muted,
                                        pal.panel_alt,
                                    );
                                }
                                if rxn.is_community {
                                    let lbl = if rxn.author.is_empty() {
                                        "DB".to_owned()
                                    } else {
                                        format!("DB · @{}", rxn.author)
                                    };
                                    badge(
                                        ui,
                                        &lbl,
                                        pal.ok,
                                        soft_tint(pal.ok, pal.panel, 0.16),
                                    );
                                }
                                if let Some(dh) = rxn.dh_kj_mol {
                                    let c = thermo_color(dh, pal);
                                    badge(
                                        ui,
                                        &format!("ΔH° {dh:+.1} kJ/mol"),
                                        c,
                                        soft_tint(c, pal.panel, 0.16),
                                    );
                                }
                            });

                            ui.add_space(8.0);
                            egui::Frame {
                                fill: pal.panel_alt,
                                stroke: Stroke::new(1.0_f32, pal.border),
                                corner_radius: CornerRadius::same(3),
                                inner_margin: Margin::same(8),
                                ..Default::default()
                            }
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if let Some(eq) = cached.balanced(rxn) {
                                    ui.label(equation_job(eq, 13.0, pal, true));
                                } else {
                                    ui.label(
                                        RichText::new(&cached.plain_eq)
                                            .size(12.2)
                                            .family(FontFamily::Monospace)
                                            .color(pal.text),
                                    );
                                }
                            });

                            ui.add_space(8.0);
                            let r_cond = lang.reaction_conditions(rxn);
                            if !r_cond.is_empty() {
                                ui.label(
                                    RichText::new(lang.pick("Conditions", "Condiții"))
                                        .size(10.5)
                                        .strong()
                                        .color(pal.muted),
                                );
                                ui.label(RichText::new(r_cond).size(11.6).color(pal.text));
                                ui.add_space(6.0);
                            }

                            let r_obs = lang.reaction_observations(rxn);
                            if !r_obs.is_empty() {
                                ui.label(
                                    RichText::new(lang.pick("Observations", "Observații"))
                                        .size(10.5)
                                        .strong()
                                        .color(pal.muted),
                                );
                                ui.label(RichText::new(r_obs).size(11.5).color(pal.text));
                                ui.add_space(8.0);
                            }

                            let load_btn = egui::Button::new(
                                RichText::new(lang.pick(
                                    "Load into Calculator",
                                    "Încarcă în Calculator",
                                ))
                                .size(12.0)
                                .color(Color32::WHITE),
                            )
                            .fill(pal.accent)
                            .stroke(Stroke::new(1.0_f32, pal.accent))
                            .corner_radius(CornerRadius::same(3))
                            .min_size(Vec2::new(ui.available_width().max(120.0), 28.0));
                            if ui.add(load_btn).clicked() {
                                to_load = Some(rxn);
                            }
                        });
                } else {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new(lang.pick(
                                "Select a reaction to inspect",
                                "Selectează o reacție pentru detalii",
                            ))
                            .color(pal.muted),
                        );
                    });
                }
            });

        // Main compact virtualized sortable table
        egui::CentralPanel::default()
            .frame(Frame::NONE.inner_margin(Margin {
                left: 0,
                right: 6,
                top: 0,
                bottom: 0,
            }))
            .show_inside(ui, |ui| {
                if matched == 0 {
                    ui.add_space(28.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(lang.pick(
                                "No reactions match the active filters.",
                                "Nicio reacție nu corespunde filtrelor active.",
                            ))
                            .color(pal.muted),
                        );
                        if ui
                            .button(lang.pick("Clear all filters", "Șterge toate filtrele"))
                            .clicked()
                        {
                            self.rxn_search.clear();
                            self.rxn_category = None;
                            self.rxn_community_only = false;
                            self.rxn_sort = None;
                            self.rxn_filter_ready = false;
                        }
                    });
                    return;
                }

                let avail_w = ui.available_width();
                let table_w = (avail_w - 12.0).max(520.0);
                let cols = RxnTableCols::compute(table_w);

                // Sortable header bar
                let header_h = 24.0;
                ui.spacing_mut().item_spacing.y = 0.0;
                let (h_rect, _) =
                    ui.allocate_exact_size(Vec2::new(table_w, header_h), Sense::hover());
                ui.painter()
                    .rect_filled(h_rect, CornerRadius::same(2), pal.panel_alt);

                let h_font = FontId::proportional(10.5);
                let mut clicked_sort: Option<RxnSortCol> = None;
                if draw_rxn_sort_header(
                    ui,
                    h_rect,
                    cols.equation,
                    RxnSortCol::Equation,
                    self.rxn_sort,
                    lang.pick("Equation", "Ecuație"),
                    Align2::LEFT_CENTER,
                    h_font.clone(),
                    pal,
                    lang,
                ) {
                    clicked_sort = Some(RxnSortCol::Equation);
                }
                if draw_rxn_sort_header(
                    ui,
                    h_rect,
                    cols.name,
                    RxnSortCol::Name,
                    self.rxn_sort,
                    lang.pick("Name", "Nume"),
                    Align2::LEFT_CENTER,
                    h_font.clone(),
                    pal,
                    lang,
                ) {
                    clicked_sort = Some(RxnSortCol::Name);
                }
                if draw_rxn_sort_header(
                    ui,
                    h_rect,
                    cols.category,
                    RxnSortCol::Category,
                    self.rxn_sort,
                    lang.pick("Category", "Categorie"),
                    Align2::LEFT_CENTER,
                    h_font.clone(),
                    pal,
                    lang,
                ) {
                    clicked_sort = Some(RxnSortCol::Category);
                }
                if let Some(cond_span) = cols.conditions {
                    if draw_rxn_sort_header(
                        ui,
                        h_rect,
                        cond_span,
                        RxnSortCol::Conditions,
                        self.rxn_sort,
                        lang.pick("Conditions", "Condiții"),
                        Align2::LEFT_CENTER,
                        h_font.clone(),
                        pal,
                        lang,
                    ) {
                        clicked_sort = Some(RxnSortCol::Conditions);
                    }
                }
                if draw_rxn_sort_header(
                    ui,
                    h_rect,
                    cols.dh,
                    RxnSortCol::Dh,
                    self.rxn_sort,
                    "ΔH° (kJ)",
                    Align2::RIGHT_CENTER,
                    h_font.clone(),
                    pal,
                    lang,
                ) {
                    clicked_sort = Some(RxnSortCol::Dh);
                }
                {
                    let r = rxn_col_rect(h_rect, cols.action);
                    ui.painter().with_clip_rect(r.shrink(1.0)).text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        lang.pick("Load", "Înc."),
                        h_font,
                        pal.muted,
                    );
                }
                ui.painter().rect_stroke(
                    h_rect,
                    CornerRadius::same(2),
                    Stroke::new(1.0_f32, pal.border),
                    StrokeKind::Inside,
                );

                if let Some(col) = clicked_sort {
                    self.toggle_rxn_sort(col);
                    self.ensure_rxn_filter();
                }

                let row_h = 28.0_f32;
                ScrollArea::vertical()
                    .id_salt("reactions_browser_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, self.rxn_filtered.len(), |ui, range| {
                        for vis_i in range {
                            let rxn_idx = self.rxn_filtered[vis_i];
                            let rxn = snap.rxns[rxn_idx];
                            let cached = &snap.entries[rxn_idx];
                            let cat_fg = reaction_category_color(rxn.category, pal);
                            let selected = self.rxn_selected_idx == Some(rxn_idx);

                            let (row_rect, _) =
                                ui.allocate_exact_size(Vec2::new(table_w, row_h), Sense::hover());

                            let act_rect = rxn_col_rect(row_rect, cols.action);
                            let btn_rect = Rect::from_center_size(
                                act_rect.center(),
                                Vec2::new((act_rect.width() - 8.0).clamp(36.0, 48.0), 20.0),
                            );
                            let body_rect = Rect::from_min_max(
                                row_rect.min,
                                Pos2::new(
                                    (act_rect.left() - 2.0).max(row_rect.left() + 40.0),
                                    row_rect.bottom(),
                                ),
                            );

                            let body_resp = ui.interact(
                                body_rect,
                                ui.id().with(("rxn_tbl_row", rxn_idx)),
                                Sense::click(),
                            );
                            let hovered = body_resp.hovered();

                            let bg = if selected {
                                pal.accent_soft
                            } else if hovered {
                                blend(pal.panel, pal.accent, if pal.dark { 0.14 } else { 0.09 })
                            } else if vis_i % 2 == 0 {
                                pal.panel
                            } else {
                                blend(pal.panel, pal.panel_alt, 0.42)
                            };

                            let p = ui.painter();
                            p.rect_filled(row_rect, CornerRadius::ZERO, bg);
                            if selected {
                                p.rect_filled(
                                    Rect::from_min_size(
                                        row_rect.min,
                                        Vec2::new(3.0, row_rect.height()),
                                    ),
                                    CornerRadius::ZERO,
                                    pal.accent,
                                );
                            }
                            p.line_segment(
                                [row_rect.left_bottom(), row_rect.right_bottom()],
                                Stroke::new(1.0_f32, blend(pal.bg, pal.border, 0.50)),
                            );

                            // Equation column
                            {
                                let r = rxn_col_rect(row_rect, cols.equation);
                                let mut job = if let Some(eq) = cached.balanced(rxn) {
                                    equation_job(eq, 11.4, pal, false)
                                } else {
                                    let mut j = LayoutJob::default();
                                    j.append(
                                        &cached.plain_eq,
                                        0.0,
                                        TextFormat {
                                            font_id: FontId::monospace(11.0),
                                            color: pal.text,
                                            ..Default::default()
                                        },
                                    );
                                    j
                                };
                                job.wrap =
                                    TextWrapping::truncate_at_width((r.width() - 8.0).max(20.0));
                                let g = ui.fonts(|f| f.layout_job(job));
                                p.with_clip_rect(r.shrink2(Vec2::new(3.0, 1.0))).galley(
                                    Pos2::new(r.left() + 6.0, r.center().y - g.size().y * 0.5),
                                    g,
                                    pal.text,
                                );
                            }

                            // Name column (+ optional DB tag)
                            {
                                let r = rxn_col_rect(row_rect, cols.name);
                                let mut job = LayoutJob::default();
                                if rxn.is_community {
                                    job.append(
                                        "[DB] ",
                                        0.0,
                                        TextFormat {
                                            font_id: FontId::monospace(10.0),
                                            color: pal.ok,
                                            ..Default::default()
                                        },
                                    );
                                }
                                job.append(
                                    lang.reaction_name(rxn),
                                    0.0,
                                    TextFormat {
                                        font_id: FontId::proportional(11.3),
                                        color: pal.text,
                                        ..Default::default()
                                    },
                                );
                                job.wrap =
                                    TextWrapping::truncate_at_width((r.width() - 8.0).max(20.0));
                                let g = ui.fonts(|f| f.layout_job(job));
                                p.with_clip_rect(r.shrink2(Vec2::new(3.0, 1.0))).galley(
                                    Pos2::new(r.left() + 5.0, r.center().y - g.size().y * 0.5),
                                    g,
                                    pal.text,
                                );
                            }

                            // Category pill
                            {
                                let r = rxn_col_rect(row_rect, cols.category);
                                let pill = Rect::from_center_size(
                                    Pos2::new(r.left() + (r.width() - 6.0) * 0.5 + 3.0, r.center().y),
                                    Vec2::new((r.width() - 8.0).min(96.0), 17.0),
                                );
                                let pill_bg =
                                    blend(pal.panel, cat_fg, if pal.dark { 0.24 } else { 0.14 });
                                p.rect_filled(pill, CornerRadius::same(2), pill_bg);
                                p.rect_stroke(
                                    pill,
                                    CornerRadius::same(2),
                                    Stroke::new(1.0_f32, blend(pill_bg, cat_fg, 0.35)),
                                    StrokeKind::Inside,
                                );
                                p.with_clip_rect(pill.shrink(1.0)).text(
                                    pill.center(),
                                    Align2::CENTER_CENTER,
                                    lang.reaction_cat(rxn.category),
                                    FontId::proportional(9.8),
                                    cat_fg,
                                );
                            }

                            // Conditions
                            if let Some(cond_span) = cols.conditions {
                                let r = rxn_col_rect(row_rect, cond_span);
                                let mut job = LayoutJob::default();
                                job.append(
                                    lang.reaction_conditions(rxn),
                                    0.0,
                                    TextFormat {
                                        font_id: FontId::proportional(10.5),
                                        color: pal.muted,
                                        ..Default::default()
                                    },
                                );
                                job.wrap =
                                    TextWrapping::truncate_at_width((r.width() - 8.0).max(16.0));
                                let g = ui.fonts(|f| f.layout_job(job));
                                p.with_clip_rect(r.shrink2(Vec2::new(2.0, 1.0))).galley(
                                    Pos2::new(r.left() + 4.0, r.center().y - g.size().y * 0.5),
                                    g,
                                    pal.muted,
                                );
                            }

                            // ΔH°
                            {
                                let r = rxn_col_rect(row_rect, cols.dh);
                                let (txt, col) = match rxn.dh_kj_mol {
                                    Some(d) => (format!("{d:+.1}"), thermo_color(d, pal)),
                                    None => ("—".to_owned(), pal.muted),
                                };
                                p.text(
                                    Pos2::new(r.right() - 6.0, r.center().y),
                                    Align2::RIGHT_CENTER,
                                    txt,
                                    FontId::monospace(10.6),
                                    col,
                                );
                            }

                            // Compact Load button
                            let btn_resp = ui
                                .interact(
                                    btn_rect,
                                    ui.id().with(("rxn_tbl_load", rxn_idx)),
                                    Sense::click(),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand);
                            let btn_fill = if btn_resp.hovered() {
                                pal.accent
                            } else {
                                pal.accent_soft
                            };
                            let btn_fg = if btn_resp.hovered() {
                                Color32::WHITE
                            } else {
                                pal.accent
                            };
                            p.rect_filled(btn_rect, CornerRadius::same(2), btn_fill);
                            p.rect_stroke(
                                btn_rect,
                                CornerRadius::same(2),
                                Stroke::new(1.0_f32, pal.accent),
                                StrokeKind::Inside,
                            );
                            p.text(
                                btn_rect.center(),
                                Align2::CENTER_CENTER,
                                lang.pick("Load", "Înc."),
                                FontId::proportional(10.3),
                                btn_fg,
                            );

                            if btn_resp.clicked() || body_resp.double_clicked() {
                                self.rxn_selected_idx = Some(rxn_idx);
                                to_load = Some(rxn);
                            } else if body_resp.clicked() {
                                self.rxn_selected_idx = Some(rxn_idx);
                            }

                            body_resp.on_hover_ui(|ui| {
                                ui.set_max_width(420.0);
                                ui.label(
                                    RichText::new(lang.reaction_name(rxn))
                                        .strong()
                                        .size(11.8)
                                        .color(pal.text),
                                );
                                if let Some(eq) = cached.balanced(rxn) {
                                    ui.label(equation_job(eq, 11.8, pal, true));
                                }
                                let obs = lang.reaction_observations(rxn);
                                if !obs.is_empty() {
                                    ui.label(RichText::new(obs).size(10.8).color(pal.muted));
                                }
                            });
                        }
                    });
            });

        if let Some(rxn) = to_load {
            self.load_curated_reaction(rxn);
        }
    }

    fn draw_tools_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let mut add_prep: Option<SolutionPrepResult> = None;

        ScrollArea::vertical()
            .id_salt("tools_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;

                if ui.available_width() >= 840.0 {
                    ui.columns(2, |cols| {
                        self.draw_analyzer_card(&mut cols[0], pal);
                        add_prep = self.draw_solution_prep_card(&mut cols[1], pal);
                    });
                    ui.columns(2, |cols| {
                        self.draw_dilution_card(&mut cols[0], pal);
                        self.draw_empirical_card(&mut cols[1], pal);
                    });
                } else {
                    self.draw_analyzer_card(ui, pal);
                    add_prep = self.draw_solution_prep_card(ui, pal);
                    self.draw_dilution_card(ui, pal);
                    self.draw_empirical_card(ui, pal);
                }
            });

        if let Some(prep) = add_prep {
            self.add_prepared_solution(&prep);
        }
    }

    fn draw_analyzer_card(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let lang = self.lang;
        card_frame(pal, Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;

            ui.label(
                RichText::new(lang.pick(
                    "Molar Mass & Composition Analyzer",
                    "Analizator masă molară și compoziție",
                ))
                .size(13.8)
                .strong()
                .color(pal.text),
            );

            ui.add(
                egui::TextEdit::singleline(&mut self.analyzer_formula)
                    .font(FontId::new(14.0, FontFamily::Monospace))
                    .hint_text(lang.pick(
                        "Enter formula, e.g. CuSO4.5H2O",
                        "Introdu formula, ex. CuSO4.5H2O",
                    ))
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(7, 4)),
            );

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                for preset in ANALYZER_PRESETS {
                    let chip = egui::Button::new(
                        RichText::new(*preset)
                            .size(10.8)
                            .family(FontFamily::Monospace)
                            .color(pal.text),
                    )
                    .fill(pal.panel_alt)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .corner_radius(CornerRadius::same(2))
                    .min_size(Vec2::new(0.0, 20.0));
                    if ui.add(chip).clicked() {
                        self.analyzer_formula = (*preset).to_owned();
                    }
                }
            });

            match engine::parse_formula(self.analyzer_formula.trim()) {
                Ok(parsed) => {
                    ui.horizontal(|ui| {
                        ui.label(formula_job(&parsed.canonical, 20.0, pal.text));
                        if parsed.charge != 0 {
                            let ch = format_charge(parsed.charge);
                            badge(
                                ui,
                                &format!("{} {ch}", lang.pick("Charge", "Sarcină")),
                                pal.accent,
                                pal.accent_soft,
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new("g/mol").size(11.5).color(pal.muted),
                            );
                            ui.label(
                                RichText::new(format!("{:.4}", parsed.molar_mass))
                                    .size(20.0)
                                    .strong()
                                    .family(FontFamily::Monospace)
                                    .color(pal.accent),
                            );
                        });
                    });

                    if !parsed.fractions.is_empty() {
                        draw_mass_bar(ui, &parsed.fractions, pal, 22.0, lang);

                        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                            egui::Grid::new("analyzer_breakdown_grid")
                                .num_columns(6)
                                .striped(true)
                                .spacing(Vec2::new(18.0, 3.0))
                                .min_col_width(44.0)
                                .show(ui, |ui| {
                                    for (hdr, right) in [
                                        ("El", false),
                                        (lang.pick("Name", "Nume"), false),
                                        (lang.pick("Count", "Nr."), true),
                                        (lang.pick("Mass (g/mol)", "Masă (g/mol)"), true),
                                        (lang.pick("Mass %", "Masă %"), true),
                                    ] {
                                        if right {
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                ui.label(
                                                    RichText::new(hdr)
                                                        .size(10.8)
                                                        .strong()
                                                        .color(pal.muted),
                                                );
                                            });
                                        } else {
                                            ui.label(
                                                RichText::new(hdr)
                                                    .size(10.8)
                                                    .strong()
                                                    .color(pal.muted),
                                            );
                                        }
                                    }
                                    ui.label("");
                                    ui.end_row();
                                    for fr in &parsed.fractions {
                                        ui.label(
                                            RichText::new(&fr.symbol)
                                                .size(12.0)
                                                .strong()
                                                .color(pal.text),
                                        );
                                        let el_name = lang.element_name_by_symbol(&fr.symbol, &fr.name);
                                        ui.label(RichText::new(el_name).size(11.4).color(pal.muted));
                                        mono_right(ui, &fr.count.to_string(), pal.text);
                                        mono_right(ui, &format!("{:.4}", fr.mass), pal.text);
                                        mono_right(ui, &format!("{:.2}%", fr.percent), pal.accent);
                                        ui.label("");
                                        ui.end_row();
                                    }
                                });
                        });
                    }
                }
                Err(err) if !self.analyzer_formula.trim().is_empty() => {
                    ui.label(RichText::new(lang.engine_msg(&err)).size(11.5).color(pal.danger));
                }
                Err(_) => {}
            }
        });
    }

    fn draw_solution_prep_card(
        &mut self,
        ui: &mut egui::Ui,
        pal: &Palette,
    ) -> Option<SolutionPrepResult> {
        let lang = self.lang;
        let mut add_result = None;

        card_frame(pal, Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;

            ui.label(
                RichText::new(lang.pick("Solution Preparation", "Preparare soluție"))
                    .size(13.8)
                    .strong()
                    .color(pal.text),
            );

            egui::Grid::new("sol_prep_inputs")
                .num_columns(2)
                .spacing(Vec2::new(12.0, 6.0))
                .show(ui, |ui| {
                    ui.label(RichText::new(lang.pick("Solute formula", "Formula solutului")).size(11.6).color(pal.muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.prep_formula)
                            .font(FontId::new(13.0, FontFamily::Monospace))
                            .desired_width(180.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new(lang.pick("Target molarity", "Molaritate țintă")).size(11.6).color(pal.muted));
                    ui.add_sized(
                        [120.0, 22.0],
                        egui::DragValue::new(&mut self.prep_molarity)
                            .range(0.0001..=25.0)
                            .speed(0.02)
                            .max_decimals(4)
                            .suffix(" M"),
                    );
                    ui.end_row();

                    ui.label(RichText::new(lang.pick("Final volume", "Volum final")).size(11.6).color(pal.muted));
                    ui.add_sized(
                        [120.0, 22.0],
                        egui::DragValue::new(&mut self.prep_volume_ml)
                            .range(0.1..=100_000.0)
                            .speed(1.0)
                            .max_decimals(2)
                            .suffix(" mL"),
                    );
                    ui.end_row();
                });

            match engine::calc_solution_prep(
                self.prep_formula.trim(),
                self.prep_molarity,
                self.prep_volume_ml,
            ) {
                Ok(prep) => {
                    result_box(pal).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(lang.pick("Mass to weigh:", "Masă de cântărit:"))
                                    .size(12.0)
                                    .color(pal.muted),
                            );
                            ui.label(
                                RichText::new(format!("{:.4} g", prep.mass_g))
                                    .size(18.0)
                                    .strong()
                                    .family(FontFamily::Monospace)
                                    .color(pal.ok),
                            );
                        });
                        let detail = match lang {
                            Lang::En => format!(
                                "Moles needed: {:.5} mol   |   Molar mass: {:.4} g/mol",
                                prep.moles_needed, prep.molar_mass
                            ),
                            Lang::Ro => format!(
                                "Moli necesari: {:.5} mol   |   Masă molară: {:.4} g/mol",
                                prep.moles_needed, prep.molar_mass
                            ),
                        };
                        ui.label(
                            RichText::new(detail)
                                .size(11.2)
                                .family(FontFamily::Monospace)
                                .color(pal.text),
                        );
                        let step = match lang {
                            Lang::En => format!(
                                "Dissolve {:.3} g {} in distilled H2O, then dilute to {:.1} mL total volume.",
                                prep.mass_g, prep.formula, prep.target_volume_ml
                            ),
                            Lang::Ro => format!(
                                "Dizolvă {:.3} g {} în apă distilată, apoi adu la volumul total de {:.1} mL.",
                                prep.mass_g, prep.formula, prep.target_volume_ml
                            ),
                        };
                        ui.label(RichText::new(step).size(11.2).color(pal.muted));
                    });

                    ui.horizontal(|ui| {
                        let btn = egui::Button::new(
                            RichText::new(lang.pick("Add to Calculator", "Adaugă în Calculator"))
                                .size(12.0)
                                .color(Color32::WHITE),
                        )
                        .fill(pal.accent)
                        .stroke(Stroke::new(1.0_f32, pal.accent))
                        .corner_radius(CornerRadius::same(3))
                        .min_size(Vec2::new(138.0, 26.0));
                        if ui.add(btn).clicked() {
                            add_result = Some(prep);
                        }
                    });
                }
                Err(err) => {
                    ui.label(RichText::new(lang.engine_msg(&err)).size(11.5).color(pal.danger));
                }
            }
        });

        add_result
    }

    fn draw_dilution_card(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let lang = self.lang;
        card_frame(pal, Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;

            ui.label(
                RichText::new(format!(
                    "{}  (C1 · V1 = C2 · V2)",
                    lang.pick("Dilution Calculator", "Calculator de diluție")
                ))
                .size(13.8)
                .strong()
                .color(pal.text),
            );

            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(lang.pick("Solve for:", "Calculează:")).size(11.5).color(pal.muted));
                for &field in DilutionField::ALL {
                    ui.radio_value(&mut self.dil_unknown, field, field.short());
                }
            });

            let c1 = (self.dil_unknown != DilutionField::C1).then_some(self.dil_c1);
            let v1 = (self.dil_unknown != DilutionField::V1).then_some(self.dil_v1);
            let c2 = (self.dil_unknown != DilutionField::C2).then_some(self.dil_c2);
            let v2 = (self.dil_unknown != DilutionField::V2).then_some(self.dil_v2);
            let solved: Result<DilutionResult, String> = engine::solve_dilution(c1, v1, c2, v2);

            egui::Grid::new("dilution_inputs_grid")
                .num_columns(2)
                .spacing(Vec2::new(12.0, 6.0))
                .show(ui, |ui| {
                    let rows = [
                        (DilutionField::C1, &mut self.dil_c1, " M", 0.05),
                        (DilutionField::V1, &mut self.dil_v1, " mL", 1.0),
                        (DilutionField::C2, &mut self.dil_c2, " M", 0.02),
                        (DilutionField::V2, &mut self.dil_v2, " mL", 1.0),
                    ];
                    for (field, val, suffix, speed) in rows {
                        ui.label(RichText::new(field.label()).size(11.6).color(pal.muted));
                        if self.dil_unknown == field {
                            let solved_num = solved.as_ref().ok().map(|r| match field {
                                DilutionField::C1 => r.c1,
                                DilutionField::V1 => r.v1_ml,
                                DilutionField::C2 => r.c2,
                                DilutionField::V2 => r.v2_ml,
                            });
                            let txt = solved_num
                                .map(|n| format!("{n:.4}{suffix}"))
                                .unwrap_or_else(|| "—".to_owned());
                            ui.label(
                                RichText::new(txt)
                                    .size(13.5)
                                    .strong()
                                    .family(FontFamily::Monospace)
                                    .color(pal.accent),
                            );
                        } else {
                            ui.add_sized(
                                [120.0, 22.0],
                                egui::DragValue::new(val)
                                    .range(0.0001..=1_000_000.0)
                                    .speed(speed)
                                    .max_decimals(4)
                                    .suffix(suffix),
                            );
                        }
                        ui.end_row();
                    }
                });

            match solved {
                Ok(r) => {
                    result_box(pal).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let (val, unit) = match self.dil_unknown {
                            DilutionField::C1 => (r.c1, "M"),
                            DilutionField::V1 => (r.v1_ml, "mL"),
                            DilutionField::C2 => (r.c2, "M"),
                            DilutionField::V2 => (r.v2_ml, "mL"),
                        };
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} {}:",
                                    lang.pick("Solved", "Calculat"),
                                    self.dil_unknown.short()
                                ))
                                .size(12.0)
                                .color(pal.muted),
                            );
                            ui.label(
                                RichText::new(format!("{val:.4} {unit}"))
                                    .size(17.5)
                                    .strong()
                                    .family(FontFamily::Monospace)
                                    .color(pal.accent),
                            );
                        });
                        if r.v2_ml >= r.v1_ml {
                            let sol_txt = match lang {
                                Lang::En => format!(
                                    "Solvent (H2O) to add: {:.2} mL",
                                    r.solvent_to_add_ml.max(0.0)
                                ),
                                Lang::Ro => format!(
                                    "Solvent (H2O) de adăugat: {:.2} mL",
                                    r.solvent_to_add_ml.max(0.0)
                                ),
                            };
                            ui.label(
                                RichText::new(sol_txt)
                                    .size(11.4)
                                    .family(FontFamily::Monospace)
                                    .color(pal.ok),
                            );
                        } else {
                            let warn_txt = match lang {
                                Lang::En => format!(
                                    "Warning: V2 ({:.2} mL) < V1 ({:.2} mL) — target is more concentrated than stock; dilution cannot achieve this.",
                                    r.v2_ml, r.v1_ml
                                ),
                                Lang::Ro => format!(
                                    "Atenție: V2 ({:.2} mL) < V1 ({:.2} mL) — soluția țintă este mai concentrată decât stocul; nu se poate obține prin diluție.",
                                    r.v2_ml, r.v1_ml
                                ),
                            };
                            ui.label(RichText::new(warn_txt).size(11.2).color(pal.warn));
                        }
                    });
                }
                Err(err) => {
                    ui.label(RichText::new(lang.engine_msg(&err)).size(11.5).color(pal.danger));
                }
            }
        });
    }

    fn draw_empirical_card(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let lang = self.lang;
        let mut remove_idx: Option<usize> = None;

        card_frame(pal, Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;

            ui.label(
                RichText::new(lang.pick(
                    "Empirical & Molecular Formula Solver",
                    "Formulă empirică și moleculară",
                ))
                .size(13.8)
                .strong()
                .color(pal.text),
            );

            egui::Grid::new("empirical_inputs_grid")
                .num_columns(3)
                .spacing(Vec2::new(8.0, 4.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Element").size(10.8).strong().color(pal.muted));
                    ui.label(
                        RichText::new(lang.pick("Mass (g) or %", "Masă (g) sau %"))
                            .size(10.8)
                            .strong()
                            .color(pal.muted),
                    );
                    ui.label("");
                    ui.end_row();

                    let can_remove = self.emp_rows.len() > 1;
                    for (idx, (sym, val)) in self.emp_rows.iter_mut().enumerate() {
                        ui.add(
                            egui::TextEdit::singleline(sym)
                                .id_salt(("emp_sym", idx))
                                .font(FontId::new(12.4, FontFamily::Monospace))
                                .desired_width(64.0),
                        );
                        ui.add_sized(
                            [104.0, 21.0],
                            egui::DragValue::new(val)
                                .range(0.0..=100_000.0)
                                .speed(0.1)
                                .max_decimals(3),
                        );
                        if can_remove {
                            let rm = egui::Button::new(
                                RichText::new("×").size(12.0).color(pal.muted),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE);
                            if ui.add(rm).clicked() {
                                remove_idx = Some(idx);
                            }
                        } else {
                            ui.label("");
                        }
                        ui.end_row();
                    }
                });

            if let Some(idx) = remove_idx {
                self.emp_rows.remove(idx);
            }

            ui.horizontal(|ui| {
                if ui
                    .add(flat_button("+ Element", pal.text, pal.panel_alt, pal.border))
                    .clicked()
                {
                    self.emp_rows.push(("N".to_owned(), 10.0));
                }
                ui.checkbox(&mut self.emp_use_mm, lang.pick("Molar mass hint:", "Masă molară:"));
                if self.emp_use_mm {
                    ui.add_sized(
                        [98.0, 21.0],
                        egui::DragValue::new(&mut self.emp_mm_hint)
                            .range(1.0..=100_000.0)
                            .speed(0.5)
                            .max_decimals(2)
                            .suffix(" g/mol"),
                    );
                }
            });

            let clean_rows: Vec<(String, f64)> = self
                .emp_rows
                .iter()
                .filter(|(s, v)| !s.trim().is_empty() && *v > 0.0)
                .map(|(s, v)| (s.trim().to_owned(), *v))
                .collect();
            let hint = self.emp_use_mm.then_some(self.emp_mm_hint);
            let solved: Result<EmpiricalResult, String> =
                engine::calc_empirical_formula(&clean_rows, hint);

            match solved {
                Ok(emp) => {
                    result_box(pal).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(lang.pick("Empirical:", "Empirică:")).size(11.6).color(pal.muted));
                            ui.label(formula_job(&emp.empirical_formula, 17.5, pal.accent));
                            ui.label(
                                RichText::new(format!("({:.3} g/mol)", emp.empirical_mass))
                                    .size(11.0)
                                    .family(FontFamily::Monospace)
                                    .color(pal.muted),
                            );
                            if let Some(mol_f) = &emp.molecular_formula {
                                draw_vsep(ui, pal.border, 16.0);
                                ui.label(RichText::new(lang.pick("Molecular:", "Moleculară:")).size(11.6).color(pal.muted));
                                ui.label(formula_job(mol_f, 17.5, pal.ok));
                                if let Some(mult) = emp.multiplier {
                                    badge(
                                        ui,
                                        &format!("×{mult}"),
                                        pal.ok,
                                        soft_tint(pal.ok, pal.panel, 0.16),
                                    );
                                }
                            }
                        });

                        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                            egui::Grid::new("empirical_ratio_grid")
                                .num_columns(4)
                                .striped(true)
                                .spacing(Vec2::new(18.0, 2.0))
                                .min_col_width(44.0)
                                .show(ui, |ui| {
                                    for (hdr, right) in [
                                        ("El", false),
                                        (lang.pick("Raw ratio", "Raport brut"), true),
                                        (lang.pick("Integer", "Întreg"), true),
                                    ] {
                                        if right {
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                ui.label(
                                                    RichText::new(hdr)
                                                        .size(10.5)
                                                        .strong()
                                                        .color(pal.muted),
                                                );
                                            });
                                        } else {
                                            ui.label(
                                                RichText::new(hdr)
                                                    .size(10.5)
                                                    .strong()
                                                    .color(pal.muted),
                                            );
                                        }
                                    }
                                    ui.label("");
                                    ui.end_row();
                                    for (sym, raw, integer) in &emp.ratios {
                                        ui.label(RichText::new(sym).size(11.5).strong().color(pal.text));
                                        mono_right(ui, &format!("{raw:.3}"), pal.muted);
                                        mono_right(ui, &integer.to_string(), pal.text);
                                        ui.label("");
                                        ui.end_row();
                                    }
                                });
                        });
                    });
                }
                Err(err) => {
                    ui.label(RichText::new(lang.engine_msg(&err)).size(11.5).color(pal.danger));
                }
            }
        });
    }
}

impl eframe::App for ChimSimApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.now_secs = ctx.input(|i| i.time);
        self.llm.set_server_url(self.community.server_url.clone());
        self.llm.poll();
        self.community.ensure_started(ctx);
        if self.pending_community_sync {
            self.pending_community_sync = false;
            self.community.sync_catalog(ctx);
        }
        if self.pending_auth_refresh {
            self.pending_auth_refresh = false;
            self.community.refresh_auth(ctx);
        }
        for notice in self.community.poll() {
            match notice {
                crate::community::CommunityNotice::Synced { loaded, reactions: rxn_loaded } => {
                    self.rxn_filter_ready = false;
                    self.recompute();
                    let msg = match self.lang {
                        Lang::En if rxn_loaded > 0 => format!(
                            "Loaded {loaded} substances & {rxn_loaded} custom reactions from PostgreSQL"
                        ),
                        Lang::Ro if rxn_loaded > 0 => format!(
                            "Încărcate {loaded} substanțe și {rxn_loaded} reacții din PostgreSQL"
                        ),
                        Lang::En => {
                            format!("Loaded {loaded} community solutions & substances from PostgreSQL")
                        }
                        Lang::Ro => {
                            format!("Încărcate {loaded} soluții și substanțe din PostgreSQL")
                        }
                    };
                    self.set_toast(msg);
                }
                crate::community::CommunityNotice::SignedIn { username } => {
                    self.auth_pass_buf.clear();
                    let msg = match self.lang {
                        Lang::En => format!("Signed in as @{username}"),
                        Lang::Ro => format!("Conectat ca @{username}"),
                    };
                    self.set_toast(msg);
                }
                crate::community::CommunityNotice::SignedOut => {
                    self.set_toast(self.lang.pick("Signed out", "Deconectat"));
                }
                crate::community::CommunityNotice::Created { id, name } => {
                    self.show_creator_win = false;
                    self.library.select_by_id(&id);
                    self.tab = Tab::Library;
                    self.recompute();
                    let msg = match self.lang {
                        Lang::En => format!("Saved to PostgreSQL: {name}"),
                        Lang::Ro => format!("Salvat în PostgreSQL: {name}"),
                    };
                    self.set_toast(msg);
                }
                crate::community::CommunityNotice::ReactionCreated { id, name } => {
                    self.show_rxn_creator_win = false;
                    self.rxn_filter_ready = false;
                    let all_rxns = reactions::all();
                    if let Some(pos) = all_rxns.iter().position(|r| r.id == id) {
                        self.rxn_selected_idx = Some(pos);
                    }
                    self.tab = Tab::Reactions;
                    self.recompute();
                    let msg = match self.lang {
                        Lang::En => format!("Saved reaction to PostgreSQL: {name}"),
                        Lang::Ro => format!("Reacție salvată în PostgreSQL: {name}"),
                    };
                    self.set_toast(msg);
                }
                crate::community::CommunityNotice::Error(err) => {
                    self.set_toast(format!("DB: {err}"));
                }
            }
        }
        let pal = self.palette();
        if self.applied_dark_mode != Some(self.dark_mode)
            || ctx.style().visuals.panel_fill != pal.bg
            || ctx.style().visuals.dark_mode != self.dark_mode
        {
            ctx.set_theme(if self.dark_mode {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
            pal.apply(ctx);
            self.applied_dark_mode = Some(self.dark_mode);
        }

        self.draw_top_bar(ctx, &pal);
        self.draw_status_bar(ctx, &pal);

        let mut pending_action: Option<PickerAction> = None;

        if self.tab == Tab::Calculator && self.show_ptable_drawer {
            let drawer_frame = Frame {
                fill: pal.panel,
                stroke: Stroke::NONE,
                inner_margin: Margin::symmetric(10, 6),
                ..Default::default()
            };
            let resp = egui::TopBottomPanel::bottom("ptable_drawer")
                .default_height(252.0)
                .height_range(210.0..=350.0)
                .resizable(true)
                .frame(drawer_frame)
                .show(ctx, |ui| {
                    if let Some(act) = self.ptable.show_compact(ui, &pal, self.temp_c, self.lang) {
                        pending_action = Some(act);
                    }
                });
            let r = resp.response.rect;
            ctx.layer_painter(resp.response.layer_id).hline(
                r.x_range(),
                r.top() + 0.5,
                Stroke::new(1.0_f32, pal.border),
            );
        }

        if self.tab == Tab::Calculator && self.show_widgets_sidebar {
            let active_snapshot = self.balanced.as_ref().map(|bal| ActiveReactionSnapshot {
                title: self
                    .active_reaction
                    .map(|r| self.lang.reaction_name(r).to_owned())
                    .unwrap_or_else(|| self.lang.pick("Pinned Reaction", "Reacție fixată").to_owned()),
                equation: bal.format_plain(true),
                temp_c: self.temp_c,
                pressure_atm: self.pressure_atm,
                yield_pct: self.yield_pct,
                dh_kj_mol: self
                    .experiment
                    .as_ref()
                    .and_then(|e| e.dh_kj_mol)
                    .or_else(|| self.active_reaction.and_then(|r| r.dh_kj_mol)),
            });
            let side_frame = Frame {
                fill: pal.panel,
                stroke: Stroke::NONE,
                inner_margin: Margin::symmetric(8, 7),
                ..Default::default()
            };
            let resp = egui::SidePanel::left("widgets_sidebar")
                .default_width(292.0)
                .width_range(240.0..=420.0)
                .resizable(true)
                .frame(side_frame)
                .show(ctx, |ui| {
                    if let Some(act) =
                        self.widgets.show(ui, &pal, self.lang, active_snapshot.as_ref())
                    {
                        pending_action = Some(act);
                    }
                });
            let r = resp.response.rect;
            ctx.layer_painter(resp.response.layer_id).vline(
                r.right() - 0.5,
                r.y_range(),
                Stroke::new(1.0_f32, pal.border),
            );
        }

        let central_frame = Frame {
            fill: pal.bg,
            stroke: Stroke::NONE,
            inner_margin: Margin::symmetric(10, 8),
            ..Default::default()
        };
        egui::CentralPanel::default()
            .frame(central_frame)
            .show(ctx, |ui| match self.tab {
                Tab::Calculator => self.draw_calculator(ui, ctx, &pal),
                Tab::PeriodicTable => {
                    if let Some(act) = self.ptable.show_full(ui, &pal, self.temp_c, self.lang) {
                        pending_action = Some(act);
                    }
                }
                Tab::Library => {
                    if let Some(act) = self.library.show_full(ui, &pal, self.lang) {
                        pending_action = Some(act);
                    }
                }
                Tab::Reactions => self.draw_reactions_tab(ui, ctx, &pal),
                Tab::Tools => self.draw_tools_tab(ui, &pal),
            });

        if let Some(action) = pending_action {
            self.handle_picker_action(action);
        }

        if self.show_community_win {
            self.draw_community_window(ctx, &pal);
        }
        if self.show_creator_win {
            self.draw_creator_window(ctx, &pal);
        }
        if self.show_rxn_creator_win {
            self.draw_rxn_creator_window(ctx, &pal);
        }
        if self.show_report_win {
            self.draw_report_window(ctx, &pal);
        }
    }
}

fn draw_energy_chart_card(ui: &mut egui::Ui, pal: &Palette, res: &ExperimentResult, chart_h: f32, lang: Lang) {
    card_frame(pal, Margin::symmetric(10, 6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(lang.pick(
                    "REACTION ENERGY COORDINATE",
                    "DIAGRAMĂ ENERGETICĂ A REACȚIEI",
                ))
                .size(10.5)
                .strong()
                .color(pal.muted),
            );
            if let Some(dh) = res.dh_kj_mol {
                let (tag, col) = if dh < -0.05 {
                    (lang.pick("EXOTHERMIC", "EXOTERMĂ"), pal.exo)
                } else if dh > 0.05 {
                    (lang.pick("ENDOTHERMIC", "ENDOTERMĂ"), pal.endo)
                } else {
                    (lang.pick("ATHERMAL", "ATERMĂ"), pal.muted)
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    badge(ui, tag, col, soft_tint(col, pal.panel, 0.16));
                });
            }
        });

        let avail_w = ui.available_width().max(180.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, chart_h), Sense::hover());
        let painter = ui.painter_at(rect);

        let Some(dh) = res.dh_kj_mol else {
            let box_rect = rect.shrink(12.0);
            painter.rect_filled(box_rect, CornerRadius::same(2), pal.panel_alt);
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(2),
                Stroke::new(1.0_f32, pal.border),
                StrokeKind::Inside,
            );
            painter.text(
                box_rect.center(),
                egui::Align2::CENTER_CENTER,
                lang.pick(
                    "Thermodynamic ΔH° unavailable for one or more species",
                    "ΔH° termodinamic indisponibil pentru una sau mai multe specii",
                ),
                FontId::new(11.6, FontFamily::Proportional),
                pal.muted,
            );
            return;
        };

        let plot = Rect::from_min_max(
            Pos2::new(rect.left() + 30.0, rect.top() + 12.0),
            Pos2::new(rect.right() - 10.0, rect.bottom() - 24.0),
        );
        if plot.width() <= 40.0 || plot.height() <= 30.0 {
            return;
        }

        // L-shaped axes
        let axis_stroke = Stroke::new(1.0_f32, pal.border);
        painter.vline(plot.left(), plot.y_range(), axis_stroke);
        painter.hline(plot.x_range(), plot.bottom(), axis_stroke);
        painter.text(
            Pos2::new(plot.left() - 10.0, plot.top() + 8.0),
            egui::Align2::CENTER_CENTER,
            "H",
            FontId::new(10.8, FontFamily::Proportional),
            pal.muted,
        );
        painter.text(
            Pos2::new(plot.center().x, rect.bottom() - 8.0),
            egui::Align2::CENTER_CENTER,
            lang.pick("Reaction coordinate →", "Coordonată de reacție →"),
            FontId::new(10.2, FontFamily::Proportional),
            pal.muted,
        );

        let ux = |u: f32| plot.left() + u * plot.width();
        let (y_react, y_prod, y_peak) = if dh < -0.05 {
            (
                plot.top() + plot.height() * 0.42,
                plot.top() + plot.height() * 0.80,
                plot.top() + plot.height() * 0.14,
            )
        } else if dh > 0.05 {
            (
                plot.top() + plot.height() * 0.80,
                plot.top() + plot.height() * 0.42,
                plot.top() + plot.height() * 0.14,
            )
        } else {
            let mid = plot.top() + plot.height() * 0.64;
            (mid, mid, plot.top() + plot.height() * 0.22)
        };

        let curve_color = thermo_color(dh, pal);
        let guide_stroke = Stroke::new(1.0_f32, soft_tint(pal.muted, pal.panel, 0.55));

        // Dashed guide lines from reactant level & barrier peak
        draw_dashed_hline(&painter, ux(0.24), ux(0.88), y_react, 4.0, 3.5, guide_stroke);
        draw_dashed_hline(&painter, ux(0.14), ux(0.44), y_peak, 4.0, 3.5, guide_stroke);

        // Smooth Hermite 2D energy profile curve (zero slope at shelves and crest)
        let mut pts = Vec::with_capacity(56);
        pts.push(Pos2::new(ux(0.04), y_react));
        pts.push(Pos2::new(ux(0.24), y_react));
        let steps = 24;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let s = t * t * (3.0 - 2.0 * t);
            pts.push(Pos2::new(ux(0.24 + 0.20 * t), y_react + (y_peak - y_react) * s));
        }
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let s = t * t * (3.0 - 2.0 * t);
            pts.push(Pos2::new(ux(0.44 + 0.19 * t), y_peak + (y_prod - y_peak) * s));
        }
        pts.push(Pos2::new(ux(0.96), y_prod));
        painter.line(pts, Stroke::new(2.2_f32, curve_color));

        // Crisp flat horizontal shelf overlays
        let shelf_stroke = Stroke::new(2.6_f32, pal.text);
        painter.hline(ux(0.04)..=ux(0.24), y_react, shelf_stroke);
        painter.hline(ux(0.63)..=ux(0.96), y_prod, shelf_stroke);

        // Shelf captions positioned opposite the ΔH° gap so text never intersects arrows
        let cap_font = FontId::new(10.5, FontFamily::Proportional);
        let cap_react = lang.pick("Reactants", "Reactanți");
        let cap_prod = lang.pick("Products", "Produși");
        if dh < -0.05 {
            painter.text(
                Pos2::new(ux(0.05), y_react + 6.0),
                egui::Align2::LEFT_TOP,
                cap_react,
                cap_font.clone(),
                pal.text,
            );
            painter.text(
                Pos2::new(ux(0.80), y_prod + 6.0),
                egui::Align2::CENTER_TOP,
                cap_prod,
                cap_font,
                pal.text,
            );
        } else {
            painter.text(
                Pos2::new(ux(0.05), y_react + 6.0),
                egui::Align2::LEFT_TOP,
                cap_react,
                cap_font.clone(),
                pal.text,
            );
            painter.text(
                Pos2::new(ux(0.80), y_prod - 6.0),
                egui::Align2::CENTER_BOTTOM,
                cap_prod,
                cap_font,
                pal.text,
            );
        }

        // Qualitative activation energy arrow (Ea)
        let ea_x = ux(0.18);
        draw_vertical_arrow(&painter, ea_x, y_react, y_peak, pal.muted, false);
        painter.text(
            Pos2::new(ea_x + 5.0, (y_react + y_peak) * 0.5),
            egui::Align2::LEFT_CENTER,
            lang.pick("Ea (qual.)", "Ea (calit.)"),
            FontId::new(9.4, FontFamily::Proportional),
            pal.muted,
        );

        // Exact ΔH° arrow + inline readout (clamped so wide numbers never clip plot edge)
        let dh_font = FontId::new(10.0, FontFamily::Monospace);
        let q_font = FontId::new(9.8, FontFamily::Monospace);
        let dh_line = format!("ΔH° = {dh:+.1} kJ/mol");
        let q_line = res.total_heat_kj.map(|q| format!("q = {q:+.2} kJ"));
        let text_w = ui.fonts(|f| {
            let w1 = f.layout_no_wrap(dh_line.clone(), dh_font.clone(), curve_color).size().x;
            let w2 = q_line
                .as_ref()
                .map(|ql| f.layout_no_wrap(ql.clone(), q_font.clone(), pal.muted).size().x)
                .unwrap_or(0.0);
            w1.max(w2)
        });
        let dh_x = ux(0.67).min((plot.right() - text_w - 10.0).max(ux(0.58)));
        if (y_prod - y_react).abs() > 8.0 {
            draw_vertical_arrow(&painter, dh_x, y_react, y_prod, curve_color, false);
        }
        let mid_y = (y_react + y_prod) * 0.5;
        let label_x = dh_x + 7.0;
        if let Some(q_txt) = q_line {
            painter.text(
                Pos2::new(label_x, mid_y - 6.5),
                egui::Align2::LEFT_CENTER,
                dh_line,
                dh_font,
                curve_color,
            );
            painter.text(
                Pos2::new(label_x, mid_y + 6.5),
                egui::Align2::LEFT_CENTER,
                q_txt,
                q_font,
                pal.muted,
            );
        } else {
            painter.text(
                Pos2::new(label_x, mid_y),
                egui::Align2::LEFT_CENTER,
                dh_line,
                dh_font,
                curve_color,
            );
        }
    });
}

fn draw_warnings_card(ui: &mut egui::Ui, pal: &Palette, warnings: &[String], lang: Lang) {
    let frame = Frame {
        fill: soft_tint(pal.warn, pal.panel, 0.12),
        stroke: Stroke::new(1.0_f32, soft_tint(pal.warn, pal.border, 0.7)),
        corner_radius: CornerRadius::same(3),
        inner_margin: Margin::symmetric(10, 5),
        ..Default::default()
    };
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
            badge(ui, lang.pick("NOTE", "NOTĂ"), pal.warn, soft_tint(pal.warn, pal.panel, 0.2));
            let joined = warnings
                .iter()
                .map(|w| lang.engine_msg(w))
                .collect::<Vec<_>>()
                .join("  •  ");
            ui.label(RichText::new(joined).size(11.0).color(pal.text));
        });
    });
}

fn draw_dashed_hline(
    painter: &egui::Painter,
    x0: f32,
    x1: f32,
    y: f32,
    dash: f32,
    gap: f32,
    stroke: Stroke,
) {
    let mut x = x0.min(x1);
    let end = x0.max(x1);
    let step = (dash + gap).max(1.0);
    while x < end {
        let seg_end = (x + dash).min(end);
        painter.hline(x..=seg_end, y, stroke);
        x += step;
    }
}

fn draw_vertical_arrow(
    painter: &egui::Painter,
    x: f32,
    y_from: f32,
    y_to: f32,
    color: Color32,
    double_headed: bool,
) {
    let dir = if y_to >= y_from { 1.0 } else { -1.0 };
    let head = 6.0_f32.min((y_to - y_from).abs() * 0.4);
    let half_w = 3.5;
    let line_start = if double_headed {
        y_from + dir * head
    } else {
        y_from
    };
    let line_end = y_to - dir * head;
    painter.vline(x, line_start.min(line_end)..=line_start.max(line_end), Stroke::new(1.5_f32, color));

    let tip = Pos2::new(x, y_to);
    let left = Pos2::new(x - half_w, y_to - dir * head);
    let right = Pos2::new(x + half_w, y_to - dir * head);
    painter.add(egui::Shape::convex_polygon(
        vec![tip, left, right],
        color,
        Stroke::NONE,
    ));

    if double_headed {
        let tip0 = Pos2::new(x, y_from);
        let l0 = Pos2::new(x - half_w, y_from + dir * head);
        let r0 = Pos2::new(x + half_w, y_from + dir * head);
        painter.add(egui::Shape::convex_polygon(
            vec![tip0, l0, r0],
            color,
            Stroke::NONE,
        ));
    }
}

fn card_frame(pal: &Palette, margin: Margin) -> Frame {
    Frame {
        fill: pal.panel,
        stroke: Stroke::new(1.0_f32, pal.border),
        corner_radius: CornerRadius::same(3),
        inner_margin: margin,
        ..Default::default()
    }
}

fn result_box(pal: &Palette) -> Frame {
    Frame {
        fill: pal.panel_alt,
        stroke: Stroke::new(1.0_f32, pal.border),
        corner_radius: CornerRadius::same(3),
        inner_margin: Margin::symmetric(10, 8),
        ..Default::default()
    }
}

fn flat_button(label: &str, fg: Color32, fill: Color32, border: Color32) -> egui::Button<'_> {
    egui::Button::new(RichText::new(label).size(11.4).color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(3))
        .min_size(Vec2::new(0.0, 22.0))
}

fn draw_vsep(ui: &mut egui::Ui, color: Color32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(4.0, height), Sense::hover());
    ui.painter()
        .vline(rect.center().x, rect.y_range(), Stroke::new(1.0_f32, color));
}

fn legend_dot(ui: &mut egui::Ui, color: Color32, text: &str, text_color: Color32) {
    ui.add_space(6.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(1), color);
    ui.label(RichText::new(text).size(10.0).color(text_color));
}

fn mono_right(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.label(
            RichText::new(text)
                .size(11.3)
                .family(FontFamily::Monospace)
                .color(color),
        );
    });
}

fn draw_status_badge(ui: &mut egui::Ui, status: SpeciesStatus, pal: &Palette, lang: Lang) {
    let fg = match status {
        SpeciesStatus::Limiting => pal.accent,
        SpeciesStatus::Stoichiometric => pal.ok,
        SpeciesStatus::Excess => pal.warn,
        SpeciesStatus::Product => pal.ok,
        SpeciesStatus::MissingInput => pal.danger,
    };
    badge(ui, lang.species_status(status), fg, soft_tint(fg, pal.panel, 0.16));
}

fn equation_job(
    eq: &BalancedEquation,
    size: f32,
    pal: &Palette,
    include_states: bool,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    let plus_fmt = TextFormat {
        font_id: FontId::new(size * 0.88, FontFamily::Proportional),
        color: pal.muted,
        ..Default::default()
    };
    let coeff_fmt = TextFormat {
        font_id: FontId::new(size, FontFamily::Proportional),
        color: pal.accent,
        ..Default::default()
    };
    let state_fmt = TextFormat {
        font_id: FontId::new(size * 0.64, FontFamily::Proportional),
        color: pal.muted,
        valign: Align::BOTTOM,
        ..Default::default()
    };
    let arrow_fmt = TextFormat {
        font_id: FontId::new(size * 0.96, FontFamily::Proportional),
        color: pal.accent,
        ..Default::default()
    };

    for (side_idx, terms) in [&eq.reactants, &eq.products].iter().enumerate() {
        if side_idx == 1 {
            let arrow = if eq.reversible { "  ⇌  " } else { "  →  " };
            job.append(arrow, 0.0, arrow_fmt.clone());
        }
        for (i, term) in terms.iter().enumerate() {
            if i > 0 {
                job.append(" + ", 0.0, plus_fmt.clone());
            }
            if term.coeff > 1 {
                job.append(&format!("{} ", term.coeff), 0.0, coeff_fmt.clone());
            }
            append_layout_job(&mut job, formula_job(&term.formula, size, pal.text));
            if include_states && term.phase != Phase::Unknown {
                job.append(&format!("({})", term.phase.code()), 0.0, state_fmt.clone());
            }
        }
    }
    job
}

fn append_layout_job(dst: &mut LayoutJob, src: LayoutJob) {
    let base = dst.text.len();
    dst.text.push_str(&src.text);
    for mut sec in src.sections {
        sec.byte_range.start += base;
        sec.byte_range.end += base;
        dst.sections.push(sec);
    }
}

fn soft_tint(fg: Color32, bg: Color32, alpha: f32) -> Color32 {
    let a = alpha.clamp(0.0, 1.0);
    let mix = |f: u8, b: u8| -> u8 { ((f as f32) * a + (b as f32) * (1.0 - a)).round() as u8 };
    Color32::from_rgb(mix(fg.r(), bg.r()), mix(fg.g(), bg.g()), mix(fg.b(), bg.b()))
}

fn thermo_color(val: f64, pal: &Palette) -> Color32 {
    if val < -0.05 {
        pal.exo
    } else if val > 0.05 {
        pal.endo
    } else {
        pal.muted
    }
}

fn reaction_category_color(cat: ReactionCategory, pal: &Palette) -> Color32 {
    if pal.dark {
        match cat {
            ReactionCategory::AcidBase => Color32::from_rgb(86, 178, 255),
            ReactionCategory::Precipitation => Color32::from_rgb(232, 184, 72),
            ReactionCategory::SingleDisplacement => Color32::from_rgb(106, 204, 152),
            ReactionCategory::DoubleDisplacement => Color32::from_rgb(122, 194, 212),
            ReactionCategory::Synthesis => Color32::from_rgb(112, 206, 118),
            ReactionCategory::Decomposition => Color32::from_rgb(228, 138, 92),
            ReactionCategory::Combustion => Color32::from_rgb(240, 110, 76),
            ReactionCategory::Redox => Color32::from_rgb(190, 142, 242),
            ReactionCategory::GasEvolution => Color32::from_rgb(88, 202, 218),
            ReactionCategory::Thermal => Color32::from_rgb(236, 148, 84),
            ReactionCategory::Hydrolysis => Color32::from_rgb(104, 166, 238),
            ReactionCategory::Complexation => Color32::from_rgb(218, 128, 198),
            ReactionCategory::Organic => Color32::from_rgb(164, 202, 102),
            ReactionCategory::Ionic => Color32::from_rgb(154, 168, 240),
        }
    } else {
        match cat {
            ReactionCategory::AcidBase => Color32::from_rgb(20, 102, 204),
            ReactionCategory::Precipitation => Color32::from_rgb(166, 116, 12),
            ReactionCategory::SingleDisplacement => Color32::from_rgb(24, 128, 78),
            ReactionCategory::DoubleDisplacement => Color32::from_rgb(24, 118, 140),
            ReactionCategory::Synthesis => Color32::from_rgb(34, 132, 46),
            ReactionCategory::Decomposition => Color32::from_rgb(184, 84, 34),
            ReactionCategory::Combustion => Color32::from_rgb(198, 56, 28),
            ReactionCategory::Redox => Color32::from_rgb(118, 62, 184),
            ReactionCategory::GasEvolution => Color32::from_rgb(16, 126, 146),
            ReactionCategory::Thermal => Color32::from_rgb(182, 92, 22),
            ReactionCategory::Hydrolysis => Color32::from_rgb(32, 98, 184),
            ReactionCategory::Complexation => Color32::from_rgb(158, 52, 134),
            ReactionCategory::Organic => Color32::from_rgb(92, 128, 24),
            ReactionCategory::Ionic => Color32::from_rgb(70, 86, 176),
        }
    }
}

fn localized_reactant_label(inp: &ReactantInput, canon: &str, lang: Lang) -> String {
    if let Some(sub) = inp
        .substance_id
        .as_deref()
        .and_then(substances::by_id)
    {
        return lang.substance_name(&sub).to_owned();
    }
    if let Some(el) = elements::by_symbol(canon) {
        return lang.element_name(el).to_owned();
    }
    if let Some(sub) = substances::best_by_formula(canon, Some(inp.phase)) {
        if !inp.label.ends_with("(prep)") {
            return lang.substance_name(&sub).to_owned();
        }
    }
    if lang == Lang::Ro {
        if let Some(el) = elements::ELEMENTS
            .iter()
            .find(|e| elements::standard_formula(e) == canon)
        {
            return format!("{} ({canon})", lang.element_name(el));
        }
    }
    inp.label.clone()
}

fn is_ionic(canonical: &str) -> bool {
    canonical == "e^-" || canonical.contains('^') || canonical.ends_with('+') || canonical.ends_with('-')
}

fn infer_phase(formula: &str) -> Phase {
    let canon = engine::canonical_formula(formula);
    if is_ionic(&canon) {
        return Phase::Aqueous;
    }
    if let Some(sub) = substances::best_by_formula(&canon, None) {
        return sub.phase;
    }
    if let Some(el) = elements::by_symbol(&canon) {
        return el.phase_stp;
    }
    Phase::Unknown
}

fn default_reactant_input(
    formula: &str,
    label: Option<String>,
    substance_id: Option<String>,
    phase: Phase,
    molarity: Option<f64>,
) -> ReactantInput {
    let canon = engine::canonical_formula(formula);
    let lookup = substance_id
        .as_deref()
        .and_then(substances::by_id)
        .or_else(|| substances::best_by_formula(&canon, Some(phase)));

    let resolved_label = label.unwrap_or_else(|| {
        lookup
            .as_ref()
            .map(|s| s.name.to_string())
            .unwrap_or_else(|| canon.clone())
    });
    let resolved_id = substance_id.or_else(|| lookup.as_ref().map(|s| s.id.to_string()));

    if is_ionic(&canon) {
        return ReactantInput {
            formula: canon,
            label: resolved_label,
            substance_id: resolved_id,
            phase,
            amount: 1.0,
            unit: QuantityUnit::Moles,
            molarity: None,
        };
    }

    if let Some(m) = molarity {
        return ReactantInput {
            formula: canon,
            label: resolved_label,
            substance_id: resolved_id,
            phase: Phase::Aqueous,
            amount: 100.0,
            unit: QuantityUnit::Milliliters,
            molarity: Some(m),
        };
    }

    let (amount, unit, mol_opt) = match phase {
        Phase::Aqueous => (100.0, QuantityUnit::Milliliters, Some(1.0)),
        Phase::Solid => (5.0, QuantityUnit::Grams, None),
        Phase::Liquid => {
            if lookup.and_then(|s| s.density).is_some() {
                (50.0, QuantityUnit::Milliliters, None)
            } else {
                (50.0, QuantityUnit::Grams, None)
            }
        }
        Phase::Gas => (2.0, QuantityUnit::Liters, None),
        Phase::Unknown => (1.0, QuantityUnit::Moles, None),
    };

    ReactantInput {
        formula: canon,
        label: resolved_label,
        substance_id: resolved_id,
        phase,
        amount,
        unit,
        molarity: mol_opt,
    }
}

fn find_reactant_row<'a>(rows: &'a [SpeciesResult], canon: &str) -> Option<&'a SpeciesResult> {
    let stripped = engine::strip_hydrate(canon);
    rows.iter()
        .find(|r| !r.is_product && engine::canonical_formula(&r.formula) == canon)
        .or_else(|| {
            rows.iter().find(|r| {
                !r.is_product && engine::strip_hydrate(&engine::canonical_formula(&r.formula)) == stripped
            })
        })
}

fn find_matching_curated(eq: &BalancedEquation) -> Option<&'static ReactionDef> {
    let mut lhs: Vec<String> = eq
        .reactants
        .iter()
        .map(|t| engine::canonical_formula(&t.formula))
        .collect();
    let mut rhs: Vec<String> = eq
        .products
        .iter()
        .map(|t| engine::canonical_formula(&t.formula))
        .collect();
    lhs.sort();
    rhs.sort();

    reactions::all().iter().copied().find(|rxn| {
        if rxn.reactants.len() != lhs.len() || rxn.products.len() != rhs.len() {
            return false;
        }
        let mut r_lhs: Vec<String> = rxn
            .reactants
            .iter()
            .map(|(f, _)| engine::canonical_formula(f))
            .collect();
        let mut r_rhs: Vec<String> = rxn
            .products
            .iter()
            .map(|(f, _)| engine::canonical_formula(f))
            .collect();
        r_lhs.sort();
        r_rhs.sort();
        r_lhs == lhs && r_rhs == rhs
    })
}

fn preview_moles(inp: &ReactantInput, temp_c: f64, pressure_atm: f64) -> Option<f64> {
    if !inp.amount.is_finite() || inp.amount < 0.0 {
        return None;
    }
    let parsed = engine::parse_formula(&inp.formula).ok()?;
    match inp.unit {
        QuantityUnit::Moles => Some(inp.amount),
        QuantityUnit::Grams => (parsed.molar_mass > 0.0).then_some(inp.amount / parsed.molar_mass),
        QuantityUnit::Milliliters | QuantityUnit::Liters => {
            let vol_l = if inp.unit == QuantityUnit::Milliliters {
                inp.amount / 1000.0
            } else {
                inp.amount
            };
            let sub = inp
                .substance_id
                .as_deref()
                .and_then(substances::by_id)
                .or_else(|| substances::best_by_formula(&parsed.canonical, Some(inp.phase)));
            if let Some(m) = inp.molarity.or_else(|| sub.as_ref().and_then(|s| s.molarity)) {
                Some(m * vol_l)
            } else if inp.phase == Phase::Gas {
                let t_k = (temp_c + 273.15).max(1.0);
                let p = pressure_atm.max(1e-4);
                Some(p * vol_l / (R_ATM * t_k))
            } else if let Some(d) = sub.and_then(|s| s.density) {
                (parsed.molar_mass > 0.0).then_some((vol_l * 1000.0 * d) / parsed.molar_mass)
            } else {
                None
            }
        }
    }
}

fn format_term_with_phase(formula: &str, phase: Phase) -> String {
    if phase == Phase::Unknown {
        formula.to_owned()
    } else {
        format!("{formula}({})", phase.code())
    }
}

fn format_def_plain(rxn: &ReactionDef) -> String {
    let join_side = |items: &[(&str, &str)]| {
        items
            .iter()
            .map(|(f, p)| {
                if p.is_empty() {
                    (*f).to_owned()
                } else {
                    format!("{f}({p})")
                }
            })
            .collect::<Vec<_>>()
            .join(" + ")
    };
    let arrow = if rxn.reversible { " ⇌ " } else { " → " };
    format!("{}{arrow}{}", join_side(rxn.reactants), join_side(rxn.products))
}

fn find_arrow_span(eq: &str) -> Option<(usize, usize)> {
    for arrow in ["<=>", "<->", "-->", "->", "=>", "⇌", "→", "="] {
        if let Some(pos) = eq.find(arrow) {
            return Some((pos, pos + arrow.len()));
        }
    }
    None
}

fn append_equation_term(eq: &mut String, term: &str, to_products: bool) -> bool {
    let target_canon = engine::canonical_formula(term);
    if let Ok(parsed) = engine::parse_equation(eq) {
        let side = if to_products {
            &parsed.products
        } else {
            &parsed.reactants
        };
        if side.iter().any(|t| t.canonical == target_canon) {
            return false;
        }
    }

    if let Some((start, end)) = find_arrow_span(eq) {
        let lhs = eq[..start].trim();
        let arrow = eq[start..end].trim();
        let rhs = eq[end..].trim();
        if to_products {
            let new_rhs = if rhs.is_empty() {
                term.to_owned()
            } else {
                format!("{rhs} + {term}")
            };
            *eq = format!("{lhs} {arrow} {new_rhs}");
        } else {
            let new_lhs = if lhs.is_empty() {
                term.to_owned()
            } else {
                format!("{lhs} + {term}")
            };
            *eq = format!("{new_lhs} {arrow} {rhs}");
        }
    } else {
        let cur = eq.trim();
        if to_products {
            *eq = if cur.is_empty() {
                format!(" -> {term}")
            } else {
                format!("{cur} -> {term}")
            };
        } else if cur.is_empty() {
            *eq = term.to_owned();
        } else {
            *eq = format!("{cur} + {term}");
        }
    }
    true
}

fn format_volume(liters: f64) -> String {
    if liters < 0.001 && liters > 0.0 {
        format!("{:.3} mL", liters * 1000.0)
    } else if liters < 1.0 {
        format!("{:.1} mL", liters * 1000.0)
    } else {
        format!("{liters:.2} L")
    }
}

fn format_volume_opt(vol: Option<f64>) -> String {
    match vol {
        Some(v) if v.is_finite() => format_volume(v.max(0.0)),
        _ => "—".to_owned(),
    }
}

fn format_compact(v: f64) -> String {
    let a = v.abs();
    if a < 1e-9 {
        "0".to_owned()
    } else if a >= 1000.0 {
        format!("{v:.0}")
    } else if a >= 100.0 {
        format!("{v:.1}")
    } else if a >= 1.0 {
        trim_trailing_zeros(format!("{v:.2}"))
    } else if a >= 0.01 {
        trim_trailing_zeros(format!("{v:.3}"))
    } else {
        format!("{v:.2e}")
    }
}

fn trim_trailing_zeros(mut s: String) -> String {
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s
}

fn format_charge(charge: i32) -> String {
    match charge {
        1 => "+".to_owned(),
        -1 => "-".to_owned(),
        c if c > 1 => format!("{c}+"),
        c => format!("{}-", c.unsigned_abs()),
    }
}

fn nice_ceil(value: f64) -> f64 {
    if !value.is_finite() || value <= 0.0 {
        return 1.0;
    }
    let exp = value.log10().floor();
    let base = 10.0_f64.powf(exp);
    let frac = value / base;
    let nice = if frac <= 1.0 {
        1.0
    } else if frac <= 2.0 {
        2.0
    } else if frac <= 2.5 {
        2.5
    } else if frac <= 4.0 {
        4.0
    } else if frac <= 5.0 {
        5.0
    } else if frac <= 8.0 {
        8.0
    } else {
        10.0
    };
    nice * base
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut iter = s.chars();
    let collected: String = iter.by_ref().take(max_chars).collect();
    if iter.next().is_some() && max_chars > 1 {
        let prefix: String = collected.chars().take(max_chars - 1).collect();
        format!("{prefix}…")
    } else {
        collected
    }
}

const DRAFT_ACID_BASE_KINDS: [(&str, Option<f64>); 7] = [
    ("Neutral", None),
    ("StrongAcid", Some(1.0)),
    ("WeakAcid", Some(4.76)),
    ("StrongBase", Some(1.0)),
    ("WeakBase", Some(4.75)),
    ("Amphoteric", None),
    ("Buffer", Some(7.0)),
];

struct SubstanceDraft {
    name: String,
    formula: String,
    aliases: String,
    category: crate::types::SubstanceCategory,
    phase: Phase,
    molarity: String,
    density: String,
    dhf: String,
    entropy: String,
    acid_base_idx: usize,
    acid_base_val: String,
    solubility: crate::types::Solubility,
    melting: String,
    boiling: String,
    hazards: String,
    notes: String,
    author: String,
}

impl Default for SubstanceDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            formula: String::new(),
            aliases: String::new(),
            category: crate::types::SubstanceCategory::Solution,
            phase: Phase::Aqueous,
            molarity: "1.0".to_owned(),
            density: String::new(),
            dhf: String::new(),
            entropy: String::new(),
            acid_base_idx: 0,
            acid_base_val: String::new(),
            solubility: crate::types::Solubility::Soluble,
            melting: String::new(),
            boiling: String::new(),
            hazards: String::new(),
            notes: String::new(),
            author: String::new(),
        }
    }
}

impl SubstanceDraft {
    fn apply_preset_solution(&mut self) {
        self.category = crate::types::SubstanceCategory::Solution;
        self.phase = Phase::Aqueous;
        self.molarity = "1.0".to_owned();
        self.density = "1.04".to_owned();
        self.solubility = crate::types::Solubility::Soluble;
    }

    fn apply_preset_buffer(&mut self) {
        self.category = crate::types::SubstanceCategory::Buffer;
        self.phase = Phase::Aqueous;
        self.molarity = "0.5".to_owned();
        self.density = "1.02".to_owned();
        self.acid_base_idx = 6;
        self.acid_base_val = "7.00".to_owned();
        self.solubility = crate::types::Solubility::Soluble;
    }

    fn apply_preset_solid(&mut self) {
        self.category = crate::types::SubstanceCategory::Salt;
        self.phase = Phase::Solid;
        self.molarity.clear();
        self.acid_base_idx = 0;
        self.acid_base_val.clear();
        self.solubility = crate::types::Solubility::Soluble;
    }

    fn build_payload(
        &self,
        formula_valid: bool,
    ) -> Result<crate::community::CreateSubstancePayload, (&'static str, &'static str)> {
        let name = self.name.trim();
        let formula = self.formula.trim();
        if name.is_empty() {
            return Err(("Enter a name.", "Introdu un nume."));
        }
        if formula.is_empty() || !formula_valid {
            return Err(("Enter a valid chemical formula.", "Introdu o formulă chimică validă."));
        }
        let molarity = parse_opt_f64(&self.molarity)
            .map_err(|_| ("Molarity must be a valid number.", "Molaritatea trebuie să fie un număr."))?
            .filter(|v| *v > 0.0);
        if !self.molarity.trim().is_empty() && molarity.is_none() {
            return Err(("Molarity must be > 0.", "Molaritatea trebuie să fie > 0."));
        }
        let density = parse_opt_f64(&self.density)
            .map_err(|_| ("Density must be a valid number.", "Densitatea trebuie să fie un număr."))?
            .filter(|v| *v > 0.0);
        if !self.density.trim().is_empty() && density.is_none() {
            return Err(("Density must be > 0.", "Densitatea trebuie să fie > 0."));
        }
        let dhf_kj_mol = parse_opt_f64(&self.dhf)
            .map_err(|_| ("ΔH°f must be a valid number.", "ΔH°f trebuie să fie un număr."))?;
        let s_j_mol_k = parse_opt_f64(&self.entropy)
            .map_err(|_| ("S° must be ≥ 0.", "S° trebuie să fie ≥ 0."))?;
        if s_j_mol_k.is_some_and(|v| v < 0.0) {
            return Err(("S° must be ≥ 0.", "S° trebuie să fie ≥ 0."));
        }
        let melting_c = parse_opt_f64(&self.melting)
            .map_err(|_| ("m.p. must be a valid number.", "Punctul de topire invalid."))?;
        let boiling_c = parse_opt_f64(&self.boiling)
            .map_err(|_| ("b.p. must be a valid number.", "Punctul de fierbere invalid."))?;

        let kinds = DRAFT_ACID_BASE_KINDS;
        let kind = kinds[self.acid_base_idx.min(kinds.len() - 1)].0;
        let ab_val = if matches!(self.acid_base_idx, 0 | 5) {
            None
        } else {
            parse_opt_f64(&self.acid_base_val)
                .map_err(|_| ("Acid/base value invalid.", "Valoare acid/bază invalidă."))?
        };
        let ab = crate::types::AcidBase::from_wire(kind, ab_val);
        let (acid_base, acid_base_val) = ab.wire_parts();

        Ok(crate::community::CreateSubstancePayload {
            name: name.to_owned(),
            formula: formula.to_owned(),
            aliases: self.aliases.trim().to_owned(),
            category: self.category.wire_name().to_owned(),
            phase: self.phase.code().to_owned(),
            molarity,
            density,
            dhf_kj_mol,
            s_j_mol_k,
            acid_base: acid_base.to_owned(),
            acid_base_val,
            solubility: self.solubility.wire_name().to_owned(),
            melting_c,
            boiling_c,
            hazards: self.hazards.trim().to_owned(),
            notes: self.notes.trim().to_owned(),
            author: self.author.trim().to_owned(),
        })
    }
}

fn parse_opt_f64(raw: &str) -> Result<Option<f64>, ()> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let normalized = trimmed.replace(',', ".");
    match normalized.parse::<f64>() {
        Ok(v) if v.is_finite() => Ok(Some(v)),
        _ => Err(()),
    }
}

struct RxnTableCols {
    equation: (f32, f32),
    name: (f32, f32),
    category: (f32, f32),
    conditions: Option<(f32, f32)>,
    dh: (f32, f32),
    action: (f32, f32),
}

impl RxnTableCols {
    fn compute(total_w: f32) -> Self {
        let show_cond = total_w >= 780.0;
        let eq_w = (total_w * 0.34).clamp(180.0, 360.0);
        let cat_w = 104.0;
        let cond_w = if show_cond { 150.0 } else { 0.0 };
        let dh_w = 78.0;
        let act_w = 54.0;
        let name_w = (total_w - eq_w - cat_w - cond_w - dh_w - act_w).max(120.0);
        let mut x = 0.0;
        let mut next = |w: f32| {
            let span = (x, w);
            x += w;
            span
        };
        let equation = next(eq_w);
        let name = next(name_w);
        let category = next(cat_w);
        let conditions = if show_cond { Some(next(cond_w)) } else { None };
        let dh = next(dh_w);
        let action = next(act_w);
        Self {
            equation,
            name,
            category,
            conditions,
            dh,
            action,
        }
    }
}

fn rxn_col_rect(row: Rect, span: (f32, f32)) -> Rect {
    Rect::from_min_max(
        Pos2::new(row.left() + span.0, row.top()),
        Pos2::new(row.left() + span.0 + span.1, row.bottom()),
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_rxn_sort_header(
    ui: &mut egui::Ui,
    header_rect: Rect,
    span: (f32, f32),
    col: RxnSortCol,
    active_sort: Option<(RxnSortCol, RxnSortDir)>,
    text: &str,
    align: Align2,
    font: FontId,
    pal: &Palette,
    lang: Lang,
) -> bool {
    let r = rxn_col_rect(header_rect, span);
    let resp = ui
        .interact(r, ui.id().with(("rxn_sort_hdr", col)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let active_dir = active_sort.and_then(|(c, d)| (c == col).then_some(d));
    let hovered = resp.hovered();

    let painter = ui.painter();
    if active_dir.is_some() {
        let fill = blend(pal.panel_alt, pal.accent, if pal.dark { 0.22 } else { 0.14 });
        painter.rect_filled(r.shrink(1.0), CornerRadius::same(1), fill);
    } else if hovered {
        let fill = blend(pal.panel_alt, pal.accent, if pal.dark { 0.12 } else { 0.08 });
        painter.rect_filled(r.shrink(1.0), CornerRadius::same(1), fill);
    }

    let color = if active_dir.is_some() {
        pal.accent
    } else if hovered {
        pal.text
    } else {
        pal.muted
    };

    let tri_space = if active_dir.is_some() { 11.0 } else { 0.0 };
    let text_pos = match align {
        Align2::LEFT_CENTER => Pos2::new(r.left() + 6.0, r.center().y),
        Align2::RIGHT_CENTER => Pos2::new(r.right() - 6.0 - tri_space, r.center().y),
        _ => Pos2::new(r.center().x - tri_space * 0.5, r.center().y),
    };
    let galley = painter.layout_no_wrap(text.to_owned(), font, color);
    let text_rect = align.anchor_size(text_pos, galley.size());
    painter
        .with_clip_rect(r.shrink(1.0))
        .galley(text_rect.min, galley, color);

    if let Some(dir) = active_dir {
        let cx = match align {
            Align2::RIGHT_CENTER => r.right() - 9.0,
            _ => (text_rect.right() + 6.0).min(r.right() - 6.0),
        };
        let cy = r.center().y;
        let pts = match dir {
            RxnSortDir::Asc => vec![
                Pos2::new(cx, cy - 2.6),
                Pos2::new(cx + 3.2, cy + 2.4),
                Pos2::new(cx - 3.2, cy + 2.4),
            ],
            RxnSortDir::Desc => vec![
                Pos2::new(cx - 3.2, cy - 2.4),
                Pos2::new(cx + 3.2, cy - 2.4),
                Pos2::new(cx, cy + 2.6),
            ],
        };
        painter.add(egui::Shape::convex_polygon(pts, pal.accent, Stroke::NONE));
    }

    let hint = match active_dir {
        Some(RxnSortDir::Asc) => lang.pick(
            "Sorted ascending · click for descending",
            "Sortat crescător · click pentru descrescător",
        ),
        Some(RxnSortDir::Desc) => lang.pick(
            "Sorted descending · click to reset",
            "Sortat descrescător · click pentru resetare",
        ),
        None => lang.pick(
            "Click to sort ascending / descending",
            "Click pentru sortare crescătoare / descrescătoare",
        ),
    };
    resp.on_hover_text(hint).clicked()
}

fn cmp_rxn_str_ci(a: &str, b: &str) -> Ordering {
    let mut ai = a.chars().flat_map(|c| c.to_lowercase());
    let mut bi = b.chars().flat_map(|c| c.to_lowercase());
    loop {
        match (ai.next(), bi.next()) {
            (Some(x), Some(y)) => {
                let ord = x.cmp(&y);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        }
    }
}

fn sort_rxn_indices(
    indices: &mut [usize],
    snap: &ReactionCacheSnap,
    col: RxnSortCol,
    dir: RxnSortDir,
    lang: Lang,
) {
    indices.sort_by(|&ia, &ib| {
        let a = snap.rxns[ia];
        let b = snap.rxns[ib];
        let primary = match col {
            RxnSortCol::Equation => {
                let ord = cmp_rxn_str_ci(&snap.entries[ia].plain_eq, &snap.entries[ib].plain_eq);
                if dir == RxnSortDir::Asc { ord } else { ord.reverse() }
            }
            RxnSortCol::Name => {
                let ord = cmp_rxn_str_ci(lang.reaction_name(a), lang.reaction_name(b));
                if dir == RxnSortDir::Asc { ord } else { ord.reverse() }
            }
            RxnSortCol::Category => {
                let ord = cmp_rxn_str_ci(lang.reaction_cat(a.category), lang.reaction_cat(b.category));
                if dir == RxnSortDir::Asc { ord } else { ord.reverse() }
            }
            RxnSortCol::Conditions => {
                let ord = cmp_rxn_str_ci(lang.reaction_conditions(a), lang.reaction_conditions(b));
                if dir == RxnSortDir::Asc { ord } else { ord.reverse() }
            }
            RxnSortCol::Dh => match (a.dh_kj_mol, b.dh_kj_mol) {
                (Some(x), Some(y)) => {
                    let ord = x.total_cmp(&y);
                    if dir == RxnSortDir::Asc { ord } else { ord.reverse() }
                }
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            },
        };
        primary
            .then_with(|| cmp_rxn_str_ci(a.name, b.name))
            .then_with(|| a.id.cmp(b.id))
    });
}

struct ReactionDraft {
    name: String,
    equation: String,
    category: ReactionCategory,
    conditions: String,
    dh_kj_mol: String,
    observations: String,
}

impl Default for ReactionDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            equation: String::new(),
            category: ReactionCategory::AcidBase,
            conditions: String::new(),
            dh_kj_mol: String::new(),
            observations: String::new(),
        }
    }
}

impl ReactionDraft {
    fn apply_example_acid_base(&mut self) {
        self.name = "Oxalic acid + Potassium hydroxide".to_owned();
        self.equation = "H2C2O4(aq) + KOH(aq) -> K2C2O4(aq) + H2O(l)".to_owned();
        self.category = ReactionCategory::AcidBase;
        self.conditions = "Room temperature, aqueous".to_owned();
        self.dh_kj_mol = "-106.0".to_owned();
        self.observations = "Clear exothermic neutralization forming potassium oxalate.".to_owned();
    }

    fn apply_example_precip(&mut self) {
        self.name = "Barium peroxide + Dilute sulfuric acid".to_owned();
        self.equation = "BaO2(s) + H2SO4(aq) -> BaSO4(s) + H2O2(aq)".to_owned();
        self.category = ReactionCategory::Precipitation;
        self.conditions = "0 °C, dilute aqueous".to_owned();
        self.dh_kj_mol.clear();
        self.observations = "White BaSO4 precipitates leaving aqueous hydrogen peroxide.".to_owned();
    }

    fn apply_example_redox(&mut self) {
        self.name = "Iron(III) chloride + Potassium iodide".to_owned();
        self.equation = "FeCl3(aq) + KI(aq) -> FeCl2(aq) + KCl(aq) + I2(s)".to_owned();
        self.category = ReactionCategory::Redox;
        self.conditions = "Room temperature, aqueous".to_owned();
        self.dh_kj_mol.clear();
        self.observations = "Solution turns dark brown as iodine forms.".to_owned();
    }

    fn parse_and_balance(&self) -> Result<(engine::ParsedEquation, BalancedEquation), String> {
        let parsed = engine::parse_equation(self.equation.trim())?;
        if parsed.reactants.is_empty() || parsed.products.is_empty() {
            return Err("Enter reactants and products separated by -> or <=>.".to_owned());
        }
        let r_refs: Vec<(&str, &str)> = parsed
            .reactants
            .iter()
            .map(|t| (t.formula.as_str(), t.phase.unwrap_or(Phase::Unknown).code()))
            .collect();
        let p_refs: Vec<(&str, &str)> = parsed
            .products
            .iter()
            .map(|t| (t.formula.as_str(), t.phase.unwrap_or(Phase::Unknown).code()))
            .collect();
        let balanced = engine::balance_species(&r_refs, &p_refs, parsed.reversible)?;
        if balanced.nullity != 1 {
            return Err(format!(
                "Reaction is not uniquely balanced (nullity = {}).",
                balanced.nullity
            ));
        }
        Ok((parsed, balanced))
    }

    fn build_payload(
        &self,
        parsed: Option<engine::ParsedEquation>,
    ) -> Result<crate::community::CreateReactionPayload, (&'static str, &'static str)> {
        let name = self.name.trim();
        if name.len() < 2 {
            return Err(("Enter a reaction name (2+ chars).", "Introdu un nume de reacție (2+ caractere)."));
        }
        let Some(parsed) = parsed else {
            return Err((
                "Enter a valid uniquely balanced chemical equation.",
                "Introdu o ecuație chimică validă și unic echilibrată.",
            ));
        };
        let dh_kj_mol = parse_opt_f64(&self.dh_kj_mol)
            .map_err(|_| ("ΔH° must be a valid number.", "ΔH° trebuie să fie un număr."))?;

        Ok(crate::community::CreateReactionPayload {
            name: name.to_owned(),
            category: self.category.wire_name().to_owned(),
            reactants: parsed
                .reactants
                .into_iter()
                .map(|t| crate::community::CreateReactionSpecies {
                    formula: t.formula,
                    phase: t.phase.unwrap_or(Phase::Unknown).code().to_owned(),
                })
                .collect(),
            products: parsed
                .products
                .into_iter()
                .map(|t| crate::community::CreateReactionSpecies {
                    formula: t.formula,
                    phase: t.phase.unwrap_or(Phase::Unknown).code().to_owned(),
                })
                .collect(),
            reversible: parsed.reversible,
            conditions: self.conditions.trim().to_owned(),
            dh_kj_mol,
            observations: self.observations.trim().to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_reactions_asc_desc_and_none_last() {
        let snap = reaction_cache();
        let mut idx: Vec<usize> = (0..snap.rxns.len()).collect();

        sort_rxn_indices(&mut idx, &snap, RxnSortCol::Name, RxnSortDir::Asc, Lang::En);
        let first_asc = snap.rxns[idx[0]].name;
        sort_rxn_indices(&mut idx, &snap, RxnSortCol::Name, RxnSortDir::Desc, Lang::En);
        let first_desc = snap.rxns[idx[0]].name;
        assert_ne!(first_asc, first_desc);

        // Missing ΔH° stays at the end in both ascending and descending sort.
        for dir in [RxnSortDir::Asc, RxnSortDir::Desc] {
            sort_rxn_indices(&mut idx, &snap, RxnSortCol::Dh, dir, Lang::En);
            let mut seen_none = false;
            for &i in &idx {
                if snap.rxns[i].dh_kj_mol.is_none() {
                    seen_none = true;
                } else {
                    assert!(!seen_none, "Some(dh) appeared after None in {dir:?}");
                }
            }
        }
    }

    #[test]
    fn reaction_draft_balances_and_builds_payload() {
        let mut d = ReactionDraft::default();
        d.apply_example_precip();
        let (parsed, bal) = d.parse_and_balance().expect("example must balance");
        assert_eq!(bal.nullity, 1);
        let payload = d.build_payload(Some(parsed)).expect("payload valid");
        assert_eq!(payload.category, "Precipitation");
        assert_eq!(payload.reactants.len(), 2);
        assert_eq!(payload.products.len(), 2);
    }
}
