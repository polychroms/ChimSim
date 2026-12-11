use std::cmp::Ordering;

use eframe::egui::{
    self, Align2, Button, ComboBox, CornerRadius, CursorIcon, FontId, Frame, Grid, Margin, Pos2,
    Rect, RichText, ScrollArea, Sense, SidePanel, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};
use egui::text::{LayoutJob, TextFormat, TextWrapping};

use crate::engine::parse_formula;
use crate::i18n::Lang;
use crate::substances;
use crate::types::{Phase, Substance, SubstanceCategory};
use crate::ui_style::{
    badge, blend, draw_mass_bar, filter_chip, formula_job, mini_action_button, Palette,
    PickerAction,
};

const PHASE_FILTERS: &[Phase] = &[Phase::Solid, Phase::Liquid, Phase::Gas, Phase::Aqueous];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SortCol {
    Formula,
    Name,
    Category,
    Phase,
    Molarity,
    MolarMass,
    Dhf,
    Solubility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SortDir {
    Asc,
    Desc,
}

type CacheKey = (
    String,
    Option<SubstanceCategory>,
    Option<Phase>,
    bool,
    u64,
    Option<(SortCol, SortDir)>,
    Lang,
);

pub struct LibraryState {
    pub search: String,
    pub category: Option<SubstanceCategory>,
    pub phase: Option<Phase>,
    pub community_only: bool,
    pub sort: Option<(SortCol, SortDir)>,
    pub selected_idx: Option<usize>,
    cached_indices: Vec<usize>,
    cache_key: CacheKey,
}

impl Default for LibraryState {
    fn default() -> Self {
        Self {
            search: String::new(),
            category: None,
            phase: None,
            community_only: false,
            sort: None,
            selected_idx: None,
            cached_indices: Vec::new(),
            cache_key: (String::new(), None, None, false, 0, None, Lang::En),
        }
    }
}

impl LibraryState {
    fn toggle_sort(&mut self, col: SortCol) {
        self.sort = match self.sort {
            Some((c, SortDir::Asc)) if c == col => Some((col, SortDir::Desc)),
            Some((c, SortDir::Desc)) if c == col => None,
            _ => Some((col, SortDir::Asc)),
        };
    }

    fn refresh_cache(&mut self, lang: Lang) {
        let ver = substances::version();
        if self.community_only && substances::community_count() == 0 {
            self.community_only = false;
        }
        if self.cache_key.4 == ver
            && self.cache_key.1 == self.category
            && self.cache_key.2 == self.phase
            && self.cache_key.3 == self.community_only
            && self.cache_key.5 == self.sort
            && self.cache_key.6 == lang
            && self.cache_key.0 == self.search
        {
            return;
        }
        self.cached_indices = substances::filter_indices_scoped(
            &self.search,
            self.category,
            self.phase,
            self.community_only,
        );
        if let Some((col, dir)) = self.sort {
            let all = substances::all();
            sort_indices(&mut self.cached_indices, &all, col, dir, lang);
        }
        self.cache_key = (
            self.search.clone(),
            self.category,
            self.phase,
            self.community_only,
            ver,
            self.sort,
            lang,
        );
    }

    pub fn select_by_id(&mut self, id: &str) {
        let all = substances::all();
        if let Some(idx) = all.iter().position(|s| s.id.as_ref() == id) {
            self.selected_idx = Some(idx);
        }
    }

    pub fn show_sidebar(&mut self, ui: &mut Ui, pal: &Palette, lang: Lang) -> Option<PickerAction> {
        self.refresh_cache(lang);
        let all = substances::all();
        let total = all.len();
        let count = self.cached_indices.len();
        let mut action = None;

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(lang.pick("Library", "Bibliotecă"))
                    .strong()
                    .size(13.0)
                    .color(pal.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if ui
                    .small_button("+")
                    .on_hover_text(lang.pick(
                        "Create custom solution / substance (PostgreSQL)",
                        "Creează soluție / substanță nouă (PostgreSQL)",
                    ))
                    .clicked()
                {
                    action = Some(PickerAction::OpenCreator);
                }
                ui.label(
                    RichText::new(format!("({count} / {total})"))
                        .monospace()
                        .size(10.5)
                        .color(pal.muted),
                );
            });
        });

        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let has_text = !self.search.is_empty();
            let w = (ui.available_width() - if has_text { 24.0 } else { 0.0 }).max(80.0);
            ui.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text(lang.pick("Search name, formula, alias...", "Caută nume, formulă, alias..."))
                    .desired_width(w),
            );
            if has_text
                && ui
                    .small_button("×")
                    .on_hover_text(lang.pick("Clear search", "Șterge căutarea"))
                    .clicked()
            {
                self.search.clear();
            }
        });

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let half = ((ui.available_width() - 4.0) * 0.5).max(76.0);
            let all_types = lang.pick("All types", "Toate tipurile");
            let cat_text = self.category.map(|c| lang.substance_cat(c)).unwrap_or(all_types);
            ComboBox::from_id_salt("lib_sidebar_cat")
                .width(half)
                .selected_text(cat_text)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.category, None, all_types);
                    for &cat in SubstanceCategory::ALL {
                        ui.selectable_value(&mut self.category, Some(cat), lang.substance_cat(cat));
                    }
                });

            let all_phases = lang.pick("All phases", "Toate stările");
            let phase_text = self.phase.map(|p| lang.phase(p)).unwrap_or(all_phases);
            ComboBox::from_id_salt("lib_sidebar_phase")
                .width(half)
                .selected_text(phase_text)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.phase, None, all_phases);
                    for &ph in PHASE_FILTERS {
                        ui.selectable_value(&mut self.phase, Some(ph), lang.phase(ph));
                    }
                });
        });

        ui.add_space(3.0);
        ui.separator();

        if count == 0 {
            ui.add_space(16.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(lang.pick("No matching substances", "Nicio substanță găsită"))
                        .size(11.5)
                        .color(pal.muted),
                );
                if ui.small_button(lang.pick("Reset filters", "Resetează filtrele")).clicked() {
                    self.search.clear();
                    self.category = None;
                    self.phase = None;
                }
            });
            return None;
        }

        let row_h = 40.0_f32;
        ui.spacing_mut().item_spacing.y = 2.0;
        ScrollArea::vertical()
            .id_salt("lib_sidebar_scroll")
            .auto_shrink([false, false])
            .show_rows(ui, row_h, count, |ui, range| {
                let row_w = ui.available_width().max(160.0);

                for vis_i in range {
                    let idx = self.cached_indices[vis_i];
                    let s = &all[idx];
                    let cat_col = pal.category_color(s.category);
                    let selected = self.selected_idx == Some(idx);

                    let (row_rect, _) =
                        ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::hover());

                    let btn_w = 24.0;
                    let btn_h = 20.0;
                    let btn_gap = 3.0;
                    let right_pad = 4.0;
                    let p_rect = Rect::from_center_size(
                        Pos2::new(row_rect.right() - right_pad - btn_w * 0.5, row_rect.center().y),
                        Vec2::new(btn_w, btn_h),
                    );
                    let r_rect = Rect::from_center_size(
                        Pos2::new(p_rect.left() - btn_gap - btn_w * 0.5, row_rect.center().y),
                        Vec2::new(btn_w, btn_h),
                    );
                    let body_rect = Rect::from_min_max(
                        row_rect.min,
                        Pos2::new((r_rect.left() - 4.0).max(row_rect.left() + 20.0), row_rect.bottom()),
                    );

                    let body_resp = ui.interact(body_rect, ui.id().with(("lib_side_row", idx)), Sense::click());
                    let hovered = body_resp.hovered();

                    let bg = if selected {
                        pal.accent_soft
                    } else if hovered {
                        blend(pal.panel, pal.accent, if pal.dark { 0.14 } else { 0.09 })
                    } else if vis_i % 2 == 0 {
                        pal.panel
                    } else {
                        blend(pal.panel, pal.panel_alt, 0.45)
                    };

                    let painter = ui.painter();
                    painter.rect_filled(row_rect, CornerRadius::same(2), bg);
                    painter.rect_filled(
                        Rect::from_min_size(row_rect.min, Vec2::new(3.0, row_rect.height())),
                        CornerRadius {
                            nw: 2,
                            sw: 2,
                            ne: 0,
                            se: 0,
                        },
                        cat_col,
                    );
                    painter.line_segment(
                        [
                            Pos2::new(row_rect.left(), row_rect.bottom()),
                            Pos2::new(row_rect.right(), row_rect.bottom()),
                        ],
                        Stroke::new(1.0_f32, blend(pal.bg, pal.border, 0.55)),
                    );

                    // Top line: formatted formula + optional molarity + phase code
                    let text_left = row_rect.left() + 8.0;
                    let text_w = (body_rect.right() - text_left - 2.0).max(20.0);
                    let clip = painter.with_clip_rect(Rect::from_min_max(
                        Pos2::new(text_left, row_rect.top() + 2.0),
                        Pos2::new(body_rect.right() - 2.0, row_rect.bottom() - 2.0),
                    ));

                    let mut top_job = formula_job(&s.formula, 12.2, pal.text);
                    if let Some(m) = s.molarity {
                        top_job.append(
                            &format!("  {}", fmt_molarity(m)),
                            0.0,
                            TextFormat {
                                font_id: FontId::monospace(9.8),
                                color: pal.accent,
                                valign: egui::Align::Center,
                                ..Default::default()
                            },
                        );
                    }
                    top_job.append(
                        &format!(" ({})", s.phase.code()),
                        0.0,
                        TextFormat {
                            font_id: FontId::monospace(9.5),
                            color: pal.muted,
                            valign: egui::Align::Center,
                            ..Default::default()
                        },
                    );
                    top_job.wrap = TextWrapping::truncate_at_width(text_w);
                    let top_galley = ui.fonts(|f| f.layout_job(top_job));
                    clip.galley(
                        Pos2::new(text_left, row_rect.top() + 3.5),
                        top_galley,
                        pal.text,
                    );

                    // Bottom line: truncated common name
                    let name_galley = truncated_text_galley(ui, lang.substance_name(s), 10.5, pal.muted, text_w, false);
                    clip.galley(
                        Pos2::new(text_left, row_rect.top() + 20.5),
                        name_galley,
                        pal.muted,
                    );

                    let r_resp = mini_action_button(ui, r_rect, "+R", Some(pal.accent), pal);
                    let p_resp = mini_action_button(ui, p_rect, "+P", None, pal);

                    if r_resp
                        .on_hover_text(lang.pick("Add as reactant", "Adaugă ca reactant"))
                        .clicked()
                        || body_resp.double_clicked()
                    {
                        self.selected_idx = Some(idx);
                        action = Some(make_add_reactant(s));
                    } else if p_resp
                        .on_hover_text(lang.pick("Add as product", "Adaugă ca produs"))
                        .clicked()
                    {
                        self.selected_idx = Some(idx);
                        action = Some(make_add_product(s));
                    } else if body_resp.clicked() {
                        self.selected_idx = Some(idx);
                    }

                    body_resp.on_hover_ui(|ui| substance_tooltip(ui, s, pal, lang));
                }
            });

        action
    }

    pub fn show_full(&mut self, ui: &mut Ui, pal: &Palette, lang: Lang) -> Option<PickerAction> {
        self.refresh_cache(lang);
        let all = substances::all();
        let total = all.len();
        let count = self.cached_indices.len();
        let mut action = None;

        if self.selected_idx.is_none_or(|i| i >= total) && !self.cached_indices.is_empty() {
            self.selected_idx = Some(self.cached_indices[0]);
        }

        // Top filter area
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
            ui.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text(lang.pick("Search name, formula, alias, ID...", "Caută nume, formulă, alias, ID..."))
                    .desired_width(280.0),
            );
            if !self.search.is_empty()
                && ui
                    .small_button("×")
                    .on_hover_text(lang.pick("Clear search", "Șterge căutarea"))
                    .clicked()
            {
                self.search.clear();
            }

            ui.add_space(6.0);
            ui.label(RichText::new(lang.pick("Phase:", "Stare:")).size(11.0).color(pal.muted));
            if filter_chip(ui, lang.pick("All", "Toate"), None, self.phase.is_none(), pal).clicked() {
                self.phase = None;
            }
            for &ph in PHASE_FILTERS {
                let active = self.phase == Some(ph);
                if filter_chip(ui, lang.phase(ph), None, active, pal).clicked() {
                    self.phase = if active { None } else { Some(ph) };
                }
            }

            if self.category.is_some()
                || self.phase.is_some()
                || self.community_only
                || self.sort.is_some()
                || !self.search.is_empty()
            {
                if ui.small_button(lang.pick("Reset", "Resetează")).clicked() {
                    self.search.clear();
                    self.category = None;
                    self.phase = None;
                    self.community_only = false;
                    self.sort = None;
                }
            }

            let comm_n = substances::community_count();
            if comm_n > 0 {
                let chip_lbl = format!("DB ({comm_n})");
                if filter_chip(ui, &chip_lbl, Some(pal.ok), self.community_only, pal).clicked() {
                    self.community_only = !self.community_only;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if ui
                    .small_button(lang.pick("+ New", "+ Nou"))
                    .on_hover_text(lang.pick(
                        "Create custom solution / substance (saved in PostgreSQL)",
                        "Creează soluție / substanță nouă (salvată în PostgreSQL)",
                    ))
                    .clicked()
                {
                    action = Some(PickerAction::OpenCreator);
                }
                if !cfg!(target_arch = "wasm32") {
                    let dl_lbl = if comm_n > 0 {
                        lang.pick("Sync DB", "Sincr. DB")
                    } else {
                        lang.pick("Download +10k", "Descarcă +10k")
                    };
                    if ui.small_button(dl_lbl).clicked() {
                        action = Some(PickerAction::OpenCommunity);
                    }
                }
                ui.label(
                    RichText::new(format!("{count} / {total} {}", lang.pick("entries", "intrări")))
                        .monospace()
                        .size(11.0)
                        .color(pal.muted),
                );
            });
        });

        ui.add_space(4.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            if filter_chip(ui, lang.pick("All", "Toate"), None, self.category.is_none(), pal).clicked() {
                self.category = None;
            }
            for &cat in SubstanceCategory::ALL {
                let active = self.category == Some(cat);
                if filter_chip(ui, lang.substance_cat(cat), Some(pal.category_color(cat)), active, pal).clicked() {
                    self.category = if active { None } else { Some(cat) };
                }
            }
        });

        ui.add_space(5.0);
        ui.separator();

        // Right detail inspector panel inside this tab
        let detail_w = if ui.available_width() >= 960.0 {
            312.0
        } else {
            270.0
        };
        let selected_sub = self.selected_idx.and_then(|i| all.get(i));

        SidePanel::right("lib_full_detail_panel")
            .resizable(true)
            .default_width(detail_w)
            .width_range(248.0..=380.0)
            .frame(
                Frame::new()
                    .fill(pal.panel)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(Margin::same(10)),
            )
            .show_inside(ui, |ui| {
                if let Some(s) = selected_sub {
                    if let Some(a) = draw_detail_panel(ui, s, pal, lang) {
                        action = Some(a);
                    }
                } else {
                    ui.vertical_centered(|ui| {
                        ui.add_space(24.0);
                        ui.label(
                            RichText::new(lang.pick(
                                "Select a substance to inspect",
                                "Selectează o substanță pentru detalii",
                            ))
                            .color(pal.muted),
                        );
                    });
                }
            });

        // Main virtual-scrolled table in remaining area
        egui::CentralPanel::default()
            .frame(Frame::NONE.inner_margin(Margin {
                left: 0,
                right: 6,
                top: 0,
                bottom: 0,
            }))
            .show_inside(ui, |ui| {
                if count == 0 {
                    ui.add_space(28.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(lang.pick(
                                "No substances match the active filters.",
                                "Nicio substanță nu corespunde filtrelor active.",
                            ))
                            .color(pal.muted),
                        );
                        if ui.button(lang.pick("Clear all filters", "Șterge toate filtrele")).clicked() {
                            self.search.clear();
                            self.category = None;
                            self.phase = None;
                        }
                    });
                    return;
                }

                let avail_w = ui.available_width();
                let table_w = (avail_w - 12.0).max(520.0);
                let cols = TableCols::compute(table_w);

                // Header bar (click any data column to sort ascending / descending)
                let header_h = 24.0;
                ui.spacing_mut().item_spacing.y = 0.0;
                let (h_rect, _) = ui.allocate_exact_size(Vec2::new(table_w, header_h), Sense::hover());
                ui.painter().rect_filled(h_rect, CornerRadius::same(2), pal.panel_alt);

                let h_font = FontId::proportional(10.5);
                let mut clicked_sort: Option<SortCol> = None;
                if draw_sortable_col_header(ui, h_rect, cols.formula, SortCol::Formula, self.sort, lang.pick("Formula", "Formulă"), Align2::LEFT_CENTER, h_font.clone(), pal, lang) {
                    clicked_sort = Some(SortCol::Formula);
                }
                if draw_sortable_col_header(ui, h_rect, cols.name, SortCol::Name, self.sort, lang.pick("Name & Aliases", "Nume și aliasuri"), Align2::LEFT_CENTER, h_font.clone(), pal, lang) {
                    clicked_sort = Some(SortCol::Name);
                }
                if draw_sortable_col_header(ui, h_rect, cols.category, SortCol::Category, self.sort, lang.pick("Category", "Categorie"), Align2::LEFT_CENTER, h_font.clone(), pal, lang) {
                    clicked_sort = Some(SortCol::Category);
                }
                if draw_sortable_col_header(ui, h_rect, cols.phase, SortCol::Phase, self.sort, lang.pick("Phase", "Stare"), Align2::CENTER_CENTER, h_font.clone(), pal, lang) {
                    clicked_sort = Some(SortCol::Phase);
                }
                if draw_sortable_col_header(ui, h_rect, cols.molarity, SortCol::Molarity, self.sort, "M (mol/L)", Align2::RIGHT_CENTER, h_font.clone(), pal, lang) {
                    clicked_sort = Some(SortCol::Molarity);
                }
                if draw_sortable_col_header(ui, h_rect, cols.molar_mass, SortCol::MolarMass, self.sort, lang.pick("Molar Mass", "Masă molară"), Align2::RIGHT_CENTER, h_font.clone(), pal, lang) {
                    clicked_sort = Some(SortCol::MolarMass);
                }
                if draw_sortable_col_header(ui, h_rect, cols.dhf, SortCol::Dhf, self.sort, "ΔHf° (kJ)", Align2::RIGHT_CENTER, h_font.clone(), pal, lang) {
                    clicked_sort = Some(SortCol::Dhf);
                }
                if let Some(sol) = cols.solubility {
                    if draw_sortable_col_header(ui, h_rect, sol, SortCol::Solubility, self.sort, lang.pick("Solubility", "Solubilitate"), Align2::LEFT_CENTER, h_font.clone(), pal, lang) {
                        clicked_sort = Some(SortCol::Solubility);
                    }
                }
                draw_col_header(ui.painter(), h_rect, cols.actions, lang.pick("Add", "Ad."), Align2::CENTER_CENTER, h_font, pal.muted);
                ui.painter().rect_stroke(h_rect, CornerRadius::same(2), Stroke::new(1.0_f32, pal.border), StrokeKind::Inside);

                if let Some(col) = clicked_sort {
                    self.toggle_sort(col);
                    self.refresh_cache(lang);
                }

                let row_h = 28.0_f32;
                ScrollArea::vertical()
                    .id_salt("lib_full_table_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, count, |ui, range| {

                    for vis_i in range {
                        let idx = self.cached_indices[vis_i];
                        let s = &all[idx];
                        let cat_col = pal.category_color(s.category);
                        let selected = self.selected_idx == Some(idx);

                        let (row_rect, _) =
                            ui.allocate_exact_size(Vec2::new(table_w, row_h), Sense::hover());

                        let act_left = row_rect.left() + cols.actions.0;
                        let r_rect = Rect::from_center_size(
                            Pos2::new(act_left + 16.0, row_rect.center().y),
                            Vec2::new(25.0, 20.0),
                        );
                        let p_rect = Rect::from_center_size(
                            Pos2::new(act_left + 44.0, row_rect.center().y),
                            Vec2::new(25.0, 20.0),
                        );
                        let body_rect = Rect::from_min_max(
                            row_rect.min,
                            Pos2::new((act_left - 2.0).max(row_rect.left() + 40.0), row_rect.bottom()),
                        );

                        let body_resp = ui.interact(body_rect, ui.id().with(("lib_side_row", idx)), Sense::click());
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
                                Rect::from_min_size(row_rect.min, Vec2::new(3.0, row_rect.height())),
                                CornerRadius::ZERO,
                                pal.accent,
                            );
                        }
                        p.line_segment(
                            [row_rect.left_bottom(), row_rect.right_bottom()],
                            Stroke::new(1.0_f32, blend(pal.bg, pal.border, 0.50)),
                        );

                        // Formula
                        {
                            let r = col_rect(row_rect, cols.formula);
                            let mut job = formula_job(&s.formula, 12.0, pal.text);
                            job.wrap = TextWrapping::truncate_at_width((r.width() - 8.0).max(12.0));
                            let g = ui.fonts(|f| f.layout_job(job));
                            p.with_clip_rect(r.shrink2(Vec2::new(3.0, 1.0))).galley(
                                Pos2::new(r.left() + 6.0, r.center().y - g.size().y * 0.5),
                                g,
                                pal.text,
                            );
                        }

                        // Name & Aliases
                        {
                            let r = col_rect(row_rect, cols.name);
                            let s_name = lang.substance_name(s);
                            let s_aliases = lang.substance_aliases(s);
                            let mut job = LayoutJob::default();
                            job.append(
                                s_name,
                                0.0,
                                TextFormat {
                                    font_id: FontId::proportional(11.5),
                                    color: pal.text,
                                    ..Default::default()
                                },
                            );
                            if !s_aliases.is_empty() {
                                job.append(
                                    &format!("  ·  {s_aliases}"),
                                    0.0,
                                    TextFormat {
                                        font_id: FontId::proportional(10.5),
                                        color: pal.muted,
                                        ..Default::default()
                                    },
                                );
                            }
                            job.wrap = TextWrapping::truncate_at_width((r.width() - 8.0).max(16.0));
                            let g = ui.fonts(|f| f.layout_job(job));
                            p.with_clip_rect(r.shrink2(Vec2::new(3.0, 1.0))).galley(
                                Pos2::new(r.left() + 4.0, r.center().y - g.size().y * 0.5),
                                g,
                                pal.text,
                            );
                        }

                        // Category pill
                        {
                            let r = col_rect(row_rect, cols.category);
                            let pill = Rect::from_center_size(
                                Pos2::new(r.left() + (r.width() - 8.0) * 0.5 + 4.0, r.center().y),
                                Vec2::new((r.width() - 10.0).min(78.0), 17.0),
                            );
                            let pill_bg = blend(pal.panel, cat_col, if pal.dark { 0.24 } else { 0.14 });
                            p.rect_filled(pill, CornerRadius::same(2), pill_bg);
                            p.rect_stroke(
                                pill,
                                CornerRadius::same(2),
                                Stroke::new(1.0_f32, blend(pill_bg, cat_col, 0.35)),
                                StrokeKind::Inside,
                            );
                            p.with_clip_rect(pill.shrink(1.0)).text(
                                pill.center(),
                                Align2::CENTER_CENTER,
                                lang.substance_cat(s.category),
                                FontId::proportional(9.8),
                                cat_col,
                            );
                        }

                        // Phase
                        {
                            let r = col_rect(row_rect, cols.phase);
                            p.text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                s.phase.code(),
                                FontId::monospace(10.5),
                                pal.muted,
                            );
                        }

                        // Molarity
                        {
                            let r = col_rect(row_rect, cols.molarity);
                            let txt = s.molarity.map(fmt_molarity).unwrap_or_else(|| "—".to_owned());
                            let col = if s.molarity.is_some() { pal.accent } else { pal.muted };
                            p.text(
                                Pos2::new(r.right() - 6.0, r.center().y),
                                Align2::RIGHT_CENTER,
                                txt,
                                FontId::monospace(10.8),
                                col,
                            );
                        }

                        // Molar mass
                        {
                            let r = col_rect(row_rect, cols.molar_mass);
                            p.text(
                                Pos2::new(r.right() - 6.0, r.center().y),
                                Align2::RIGHT_CENTER,
                                format!("{:.2}", s.molar_mass),
                                FontId::monospace(10.8),
                                pal.text,
                            );
                        }

                        // ΔHf°
                        {
                            let r = col_rect(row_rect, cols.dhf);
                            let txt = s
                                .dhf_kj_mol
                                .map(|d| format!("{d:+.1}"))
                                .unwrap_or_else(|| "—".to_owned());
                            p.text(
                                Pos2::new(r.right() - 6.0, r.center().y),
                                Align2::RIGHT_CENTER,
                                txt,
                                FontId::monospace(10.5),
                                pal.muted,
                            );
                        }

                        // Solubility
                        if let Some(sol) = cols.solubility {
                            let r = col_rect(row_rect, sol);
                            let g = truncated_text_galley(
                                ui,
                                lang.solubility(s.solubility),
                                10.5,
                                pal.muted,
                                (r.width() - 8.0).max(16.0),
                                false,
                            );
                            p.with_clip_rect(r.shrink2(Vec2::new(2.0, 1.0))).galley(
                                Pos2::new(r.left() + 4.0, r.center().y - g.size().y * 0.5),
                                g,
                                pal.muted,
                            );
                        }

                        // Actions
                        let r_resp = mini_action_button(ui, r_rect, "+R", Some(pal.accent), pal);
                        let p_resp = mini_action_button(ui, p_rect, "+P", None, pal);

                        if r_resp
                            .on_hover_text(lang.pick("Add as reactant", "Adaugă ca reactant"))
                            .clicked()
                            || body_resp.double_clicked()
                        {
                            self.selected_idx = Some(idx);
                            action = Some(make_add_reactant(s));
                        } else if p_resp
                            .on_hover_text(lang.pick("Add as product", "Adaugă ca produs"))
                            .clicked()
                        {
                            self.selected_idx = Some(idx);
                            action = Some(make_add_product(s));
                        } else if body_resp.clicked() {
                            self.selected_idx = Some(idx);
                        }

                        body_resp.on_hover_ui(|ui| substance_tooltip(ui, s, pal, lang));
                    }
                });
        });

        action
    }
}

struct TableCols {
    formula: (f32, f32),
    name: (f32, f32),
    category: (f32, f32),
    phase: (f32, f32),
    molarity: (f32, f32),
    molar_mass: (f32, f32),
    dhf: (f32, f32),
    solubility: Option<(f32, f32)>,
    actions: (f32, f32),
}

impl TableCols {
    fn compute(total_w: f32) -> Self {
        let show_sol = total_w >= 740.0;
        let formula_w = (total_w * 0.15).clamp(96.0, 158.0);
        let cat_w = 94.0;
        let phase_w = 50.0;
        let mol_w = 76.0;
        let mass_w = 84.0;
        let dhf_w = 78.0;
        let sol_w = if show_sol { 108.0 } else { 0.0 };
        let act_w = 60.0;
        let fixed = formula_w + cat_w + phase_w + mol_w + mass_w + dhf_w + sol_w + act_w;
        let name_w = (total_w - fixed).max(110.0);

        let mut x = 0.0;
        let mut next = |w: f32| {
            let span = (x, w);
            x += w;
            span
        };
        let formula = next(formula_w);
        let name = next(name_w);
        let category = next(cat_w);
        let phase = next(phase_w);
        let molarity = next(mol_w);
        let molar_mass = next(mass_w);
        let dhf = next(dhf_w);
        let solubility = if show_sol { Some(next(sol_w)) } else { None };
        let actions = next(act_w);
        Self {
            formula,
            name,
            category,
            phase,
            molarity,
            molar_mass,
            dhf,
            solubility,
            actions,
        }
    }
}

fn col_rect(row: Rect, span: (f32, f32)) -> Rect {
    Rect::from_min_max(
        Pos2::new(row.left() + span.0, row.top()),
        Pos2::new(row.left() + span.0 + span.1, row.bottom()),
    )
}

fn draw_col_header(
    painter: &egui::Painter,
    header_rect: Rect,
    span: (f32, f32),
    text: &str,
    align: Align2,
    font: FontId,
    color: egui::Color32,
) {
    let r = col_rect(header_rect, span);
    let pos = match align {
        Align2::LEFT_CENTER => Pos2::new(r.left() + 6.0, r.center().y),
        Align2::RIGHT_CENTER => Pos2::new(r.right() - 6.0, r.center().y),
        _ => r.center(),
    };
    painter
        .with_clip_rect(r.shrink(1.0))
        .text(pos, align, text, font, color);
}

#[allow(clippy::too_many_arguments)]
fn draw_sortable_col_header(
    ui: &mut Ui,
    header_rect: Rect,
    span: (f32, f32),
    col: SortCol,
    active_sort: Option<(SortCol, SortDir)>,
    text: &str,
    align: Align2,
    font: FontId,
    pal: &Palette,
    lang: Lang,
) -> bool {
    let r = col_rect(header_rect, span);
    let resp = ui
        .interact(r, ui.id().with(("lib_sort_hdr", col)), Sense::click())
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
            SortDir::Asc => vec![
                Pos2::new(cx, cy - 2.6),
                Pos2::new(cx + 3.2, cy + 2.4),
                Pos2::new(cx - 3.2, cy + 2.4),
            ],
            SortDir::Desc => vec![
                Pos2::new(cx - 3.2, cy - 2.4),
                Pos2::new(cx + 3.2, cy - 2.4),
                Pos2::new(cx, cy + 2.6),
            ],
        };
        painter.add(egui::Shape::convex_polygon(pts, pal.accent, Stroke::NONE));
    }

    let hint = match active_dir {
        Some(SortDir::Asc) => lang.pick(
            "Sorted ascending · click for descending",
            "Sortat crescător · click pentru descrescător",
        ),
        Some(SortDir::Desc) => lang.pick(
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

fn cmp_str_ci(a: &str, b: &str) -> Ordering {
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

fn cmp_opt_f64(a: Option<f64>, b: Option<f64>, dir: SortDir) -> Ordering {
    match (a, b) {
        (Some(x), Some(y)) => {
            let ord = x.total_cmp(&y);
            if dir == SortDir::Asc { ord } else { ord.reverse() }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn sort_indices(indices: &mut [usize], all: &[Substance], col: SortCol, dir: SortDir, lang: Lang) {
    indices.sort_by(|&ia, &ib| {
        let a = &all[ia];
        let b = &all[ib];
        let primary = match col {
            SortCol::Formula => {
                let ord = cmp_str_ci(&a.formula, &b.formula);
                if dir == SortDir::Asc { ord } else { ord.reverse() }
            }
            SortCol::Name => {
                let ord = cmp_str_ci(lang.substance_name(a), lang.substance_name(b));
                if dir == SortDir::Asc { ord } else { ord.reverse() }
            }
            SortCol::Category => {
                let ord = cmp_str_ci(lang.substance_cat(a.category), lang.substance_cat(b.category));
                if dir == SortDir::Asc { ord } else { ord.reverse() }
            }
            SortCol::Phase => {
                let ord = cmp_str_ci(lang.phase(a.phase), lang.phase(b.phase));
                if dir == SortDir::Asc { ord } else { ord.reverse() }
            }
            SortCol::Molarity => cmp_opt_f64(a.molarity, b.molarity, dir),
            SortCol::MolarMass => {
                let ord = a.molar_mass.total_cmp(&b.molar_mass);
                if dir == SortDir::Asc { ord } else { ord.reverse() }
            }
            SortCol::Dhf => cmp_opt_f64(a.dhf_kj_mol, b.dhf_kj_mol, dir),
            SortCol::Solubility => {
                let ord = cmp_str_ci(lang.solubility(a.solubility), lang.solubility(b.solubility));
                if dir == SortDir::Asc { ord } else { ord.reverse() }
            }
        };
        primary
            .then_with(|| cmp_str_ci(&a.canonical, &b.canonical))
            .then_with(|| a.id.cmp(&b.id))
    });
}

fn draw_detail_panel(ui: &mut Ui, s: &Substance, pal: &Palette, lang: Lang) -> Option<PickerAction> {
    let mut action = None;
    let cat_col = pal.category_color(s.category);

    ScrollArea::vertical()
        .id_salt("lib_detail_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let (bar, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width().max(40.0), 3.0), Sense::hover());
            ui.painter().rect_filled(bar, CornerRadius::same(1), cat_col);
            ui.add_space(6.0);

            let s_name = lang.substance_name(s);
            let s_aliases = lang.substance_aliases(s);
            let s_notes = lang.substance_notes(s);
            ui.label(formula_job(&s.formula, 20.0, pal.text));
            ui.label(RichText::new(s_name).strong().size(14.5).color(pal.text));
            if !s_aliases.is_empty() {
                ui.label(RichText::new(s_aliases).size(11.0).color(pal.muted));
            }

            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                badge(
                    ui,
                    lang.substance_cat(s.category),
                    cat_col,
                    blend(pal.panel, cat_col, if pal.dark { 0.22 } else { 0.13 }),
                );
                badge(
                    ui,
                    &format!("{} ({})", lang.phase(s.phase), s.phase.code()),
                    pal.text,
                    pal.panel_alt,
                );
                if let Some(m) = s.molarity {
                    badge(ui, &fmt_molarity(m), pal.accent, pal.accent_soft);
                }
                if s.is_community {
                    badge(
                        ui,
                        "DB",
                        pal.ok,
                        blend(pal.panel, pal.ok, if pal.dark { 0.22 } else { 0.13 }),
                    );
                }
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                let add_r = Button::new(
                    RichText::new(lang.pick("+ Add Reactant", "+ Adaugă reactant"))
                        .size(11.5)
                        .strong()
                        .color(pal.text),
                )
                .fill(pal.accent_soft)
                .stroke(Stroke::new(1.0_f32, pal.accent));
                if ui.add(add_r).clicked() {
                    action = Some(make_add_reactant(s));
                }
                if ui.button(lang.pick("+ Add Product", "+ Adaugă produs")).clicked() {
                    action = Some(make_add_product(s));
                }
            });
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                if ui.small_button(lang.pick("Solution Prep", "Prep. soluție")).clicked() {
                    action = Some(PickerAction::SendToPrep {
                        formula: s.formula.to_string(),
                        molarity: s.molarity,
                    });
                }
                if ui.small_button(lang.pick("Mass Analyzer", "Analizator masă")).clicked() {
                    action = Some(PickerAction::SendToAnalyzer {
                        formula: s.formula.to_string(),
                    });
                }
                if ui.small_button(lang.pick("Find Reactions", "Caută reacții")).clicked() {
                    action = Some(PickerAction::FilterReactions {
                        formula: s.formula.to_string(),
                    });
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.label(
                RichText::new(lang.pick("PROPERTIES", "PROPRIETĂȚI"))
                    .size(10.0)
                    .strong()
                    .color(pal.muted),
            );
            ui.add_space(3.0);

            Grid::new("lib_detail_props_grid")
                .num_columns(2)
                .striped(true)
                .spacing(Vec2::new(10.0, 4.0))
                .min_col_width(98.0)
                .show(ui, |ui| {
                    prop_row(ui, lang.pick("Molar mass", "Masă molară"), &format!("{:.4} g/mol", s.molar_mass), true, pal);
                    prop_row(ui, lang.pick("Phase", "Stare"), &format!("{} ({})", lang.phase(s.phase), s.phase.code()), false, pal);
                    if let Some(m) = s.molarity {
                        prop_row(ui, lang.pick("Concentration", "Concentrație"), &format!("{m:.4} mol/L"), true, pal);
                    }
                    let dens = s
                        .density
                        .map(|d| format!("{d:.4} g/cm³"))
                        .unwrap_or_else(|| "—".to_owned());
                    prop_row(ui, lang.pick("Density", "Densitate"), &dens, true, pal);

                    let dhf = s
                        .dhf_kj_mol
                        .map(|d| format!("{d:+.2} kJ/mol"))
                        .unwrap_or_else(|| "—".to_owned());
                    prop_row(ui, "ΔHf° (298 K)", &dhf, true, pal);

                    let ent = s
                        .s_j_mol_k
                        .map(|v| format!("{v:.2} J/(mol·K)"))
                        .unwrap_or_else(|| "—".to_owned());
                    prop_row(ui, "S° (298 K)", &ent, true, pal);

                    prop_row(ui, lang.pick("Acid / Base", "Acid / Bază"), &lang.acid_base(s.acid_base), false, pal);
                    prop_row(ui, lang.pick("Solubility", "Solubilitate"), lang.solubility(s.solubility), false, pal);

                    let mp = s
                        .melting_c
                        .map(|t| format!("{t:.1} °C"))
                        .unwrap_or_else(|| "—".to_owned());
                    prop_row(ui, lang.pick("Melting point", "Punct de topire"), &mp, true, pal);

                    let bp = s
                        .boiling_c
                        .map(|t| format!("{t:.1} °C"))
                        .unwrap_or_else(|| "—".to_owned());
                    prop_row(ui, lang.pick("Boiling point", "Punct de fierbere"), &bp, true, pal);

                    if !s.hazards.is_empty() {
                        ui.label(RichText::new(lang.pick("Hazards", "Pericole")).size(11.0).color(pal.muted));
                        ui.label(RichText::new(lang.hazards(&s.hazards)).size(11.0).strong().color(pal.warn));
                        ui.end_row();
                    }

                    prop_row(ui, lang.pick("Catalog ID", "ID catalog"), &s.id, true, pal);
                });

            ui.add_space(10.0);
            ui.separator();
            ui.label(
                RichText::new(lang.pick(
                    "ELEMENTAL MASS COMPOSITION",
                    "COMPOZIȚIE MASICĂ ELEMENTALĂ",
                ))
                .size(10.0)
                .strong()
                .color(pal.muted),
            );
            ui.add_space(4.0);

            match parse_formula(&s.formula) {
                Ok(parsed) => {
                    draw_mass_bar(ui, &parsed.fractions, pal, 20.0, lang);
                    if parsed.charge != 0 {
                        let sign = if parsed.charge > 0 { "+" } else { "-" };
                        let mag = parsed.charge.unsigned_abs();
                        let ch_txt = if mag == 1 {
                            sign.to_owned()
                        } else {
                            format!("{mag}{sign}")
                        };
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(format!(
                                "{}: {ch_txt}",
                                lang.pick("Formal ionic charge", "Sarcină ionică formală")
                            ))
                            .monospace()
                            .size(10.5)
                            .color(pal.muted),
                        );
                    }
                }
                Err(err) => {
                    ui.label(
                        RichText::new(format!(
                            "{}: {}",
                            lang.pick("Formula parse error", "Eroare la citirea formulei"),
                            lang.engine_msg(&err)
                        ))
                        .size(11.0)
                        .color(pal.danger),
                    );
                }
            }

            if !s_notes.is_empty() {
                ui.add_space(10.0);
                ui.separator();
                ui.label(
                    RichText::new(lang.pick("NOTES", "NOTE"))
                        .size(10.0)
                        .strong()
                        .color(pal.muted),
                );
                ui.add_space(3.0);
                ui.label(RichText::new(s_notes).size(11.2).color(pal.muted));
            }
        });

    action
}

fn prop_row(ui: &mut Ui, key: &str, value: &str, mono: bool, pal: &Palette) {
    ui.label(RichText::new(key).size(11.0).color(pal.muted));
    let mut rt = RichText::new(value).size(11.0).color(pal.text);
    if mono {
        rt = rt.monospace();
    }
    ui.label(rt);
    ui.end_row();
}

fn substance_tooltip(ui: &mut Ui, s: &Substance, pal: &Palette, lang: Lang) {
    let cat_col = pal.category_color(s.category);
    ui.set_max_width(320.0);
    let s_name = lang.substance_name(s);
    let s_aliases = lang.substance_aliases(s);
    let s_notes = lang.substance_notes(s);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(s_name).strong().size(12.0).color(pal.text));
        badge(
            ui,
            lang.substance_cat(s.category),
            cat_col,
            blend(pal.panel, cat_col, if pal.dark { 0.22 } else { 0.13 }),
        );
    });
    if !s_aliases.is_empty() {
        ui.label(
            RichText::new(format!("{}: {s_aliases}", lang.pick("Aliases", "Aliasuri")))
                .size(10.5)
                .color(pal.muted),
        );
    }
    let dhf = s
        .dhf_kj_mol
        .map(|d| format!("{d:+.1} kJ/mol"))
        .unwrap_or_else(|| "—".to_owned());
    ui.label(
        RichText::new(format!(
            "M: {:.3} g/mol  ·  {}  ·  ΔHf°: {}",
            s.molar_mass,
            lang.solubility(s.solubility),
            dhf
        ))
        .monospace()
        .size(10.5)
        .color(pal.muted),
    );
    if !s.hazards.is_empty() {
        ui.label(
            RichText::new(format!(
                "{}: {}",
                lang.pick("Hazards", "Pericole"),
                lang.hazards(&s.hazards)
            ))
            .size(10.5)
            .color(pal.warn),
        );
    }
    if !s_notes.is_empty() {
        ui.label(RichText::new(s_notes).size(10.5).color(pal.muted));
    }
}

fn truncated_text_galley(
    ui: &Ui,
    text: &str,
    size: f32,
    color: egui::Color32,
    max_width: f32,
    mono: bool,
) -> std::sync::Arc<egui::Galley> {
    let font_id = if mono {
        FontId::monospace(size)
    } else {
        FontId::proportional(size)
    };
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat {
            font_id,
            color,
            ..Default::default()
        },
    );
    job.wrap = TextWrapping::truncate_at_width(max_width.max(8.0));
    ui.fonts(|f| f.layout_job(job))
}

fn fmt_molarity(m: f64) -> String {
    if (m - m.round()).abs() < 1e-4 && m >= 1.0 {
        format!("{m:.1}M")
    } else if m >= 0.1 {
        format!("{m:.2}M")
    } else {
        format!("{m:.3}M")
    }
}

fn display_label(s: &Substance) -> String {
    match s.molarity {
        Some(m) if !s.name.contains(" M") && !s.name.ends_with('M') => {
            format!("{} ({})", s.name, fmt_molarity(m))
        }
        _ => s.name.to_string(),
    }
}

fn make_add_reactant(s: &Substance) -> PickerAction {
    PickerAction::AddReactant {
        formula: s.formula.to_string(),
        label: display_label(s),
        substance_id: Some(s.id.to_string()),
        phase: s.phase,
        molarity: s.molarity,
    }
}

fn make_add_product(s: &Substance) -> PickerAction {
    PickerAction::AddProduct {
        formula: s.formula.to_string(),
        phase: s.phase,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_columns_asc_desc_and_none_last() {
        let all = substances::all();
        let mut idx: Vec<usize> = (0..all.len()).collect();

        sort_indices(&mut idx, &all, SortCol::MolarMass, SortDir::Asc, Lang::En);
        assert!(all[idx[0]].molar_mass <= all[idx[idx.len() - 1]].molar_mass);
        sort_indices(&mut idx, &all, SortCol::MolarMass, SortDir::Desc, Lang::En);
        assert!(all[idx[0]].molar_mass >= all[idx[idx.len() - 1]].molar_mass);

        // Missing optional molarity values must stay at the end in both directions.
        for dir in [SortDir::Asc, SortDir::Desc] {
            sort_indices(&mut idx, &all, SortCol::Molarity, dir, Lang::En);
            let mut seen_none = false;
            for &i in &idx {
                if all[i].molarity.is_none() {
                    seen_none = true;
                } else {
                    assert!(!seen_none, "Some(molarity) appeared after None in {dir:?}");
                }
            }
        }

        // Category and Formula ascending vs descending invert primary order.
        sort_indices(&mut idx, &all, SortCol::Formula, SortDir::Asc, Lang::En);
        let first_f_asc = all[idx[0]].formula.to_string();
        sort_indices(&mut idx, &all, SortCol::Formula, SortDir::Desc, Lang::En);
        let first_f_desc = all[idx[0]].formula.to_string();
        assert_ne!(first_f_asc, first_f_desc);
    }
}
