use eframe::egui::{
    self, Align2, Button, Color32, ComboBox, CornerRadius, FontId, Frame, Grid, Margin, Pos2, Rect,
    RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::elements::{self, Element, ElementCategory};
use crate::i18n::{self, Lang};
use crate::types::Phase;
use crate::ui_style::{badge, blend, contrast_text, filter_chip, paint_swatch, Palette, PickerAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeatmapMode {
    Category,
    Electronegativity,
    AtomicMass,
    MeltingPoint,
    BoilingPoint,
    Density,
    Ionization,
    AtomicRadius,
    PhaseAtTemp,
}

impl HeatmapMode {
    pub const ALL: &'static [HeatmapMode] = &[
        Self::Category,
        Self::Electronegativity,
        Self::AtomicMass,
        Self::MeltingPoint,
        Self::BoilingPoint,
        Self::Density,
        Self::Ionization,
        Self::AtomicRadius,
        Self::PhaseAtTemp,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::Category => lang.pick("Category", "Categorie"),
            Self::Electronegativity => lang.pick("Electronegativity", "Electronegativitate"),
            Self::AtomicMass => lang.pick("Atomic mass", "Masă atomică"),
            Self::MeltingPoint => lang.pick("Melting point", "Punct de topire"),
            Self::BoilingPoint => lang.pick("Boiling point", "Punct de fierbere"),
            Self::Density => lang.pick("Density (log)", "Densitate (log)"),
            Self::Ionization => lang.pick("1st Ionization", "Ionizare I"),
            Self::AtomicRadius => lang.pick("Atomic radius", "Rază atomică"),
            Self::PhaseAtTemp => lang.pick("Phase at T", "Stare la T"),
        }
    }

    fn unit(self) -> &'static str {
        match self {
            Self::Category | Self::Electronegativity | Self::PhaseAtTemp => "",
            Self::AtomicMass => "u",
            Self::MeltingPoint | Self::BoilingPoint => "°C",
            Self::Density => "g/cm³",
            Self::Ionization => "kJ/mol",
            Self::AtomicRadius => "pm",
        }
    }

    fn raw_value(self, el: &Element) -> Option<f64> {
        match self {
            Self::Category | Self::PhaseAtTemp => None,
            Self::Electronegativity => el.electronegativity,
            Self::AtomicMass => Some(el.atomic_mass),
            Self::MeltingPoint => el.melting_k.map(|k| k - 273.15),
            Self::BoilingPoint => el.boiling_k.map(|k| k - 273.15),
            Self::Density => el.density.filter(|d| *d > 0.0),
            Self::Ionization => el.ionization_kj,
            Self::AtomicRadius => el.atomic_radius_pm.map(|r| r as f64),
        }
    }

    fn is_log(self) -> bool {
        matches!(self, Self::Density)
    }

    fn scale_value(self, v: f64) -> f64 {
        if self.is_log() {
            v.max(1e-5).log10()
        } else {
            v
        }
    }

    fn range(self) -> Option<(f64, f64)> {
        let mut min_v = f64::INFINITY;
        let mut max_v = f64::NEG_INFINITY;
        for el in &elements::ELEMENTS {
            if let Some(v) = self.raw_value(el) {
                min_v = min_v.min(v);
                max_v = max_v.max(v);
            }
        }
        if min_v.is_finite() && max_v.is_finite() && max_v > min_v {
            Some((min_v, max_v))
        } else {
            None
        }
    }

    fn format_tile(self, el: &Element, temp_k: f64) -> String {
        match self {
            Self::Category | Self::AtomicMass => format_compact_mass(el.atomic_mass),
            Self::Electronegativity => el
                .electronegativity
                .map(|v| format!("{v:.2}"))
                .unwrap_or_else(|| "—".to_owned()),
            Self::MeltingPoint => el
                .melting_k
                .map(|k| format!("{:.0}°", k - 273.15))
                .unwrap_or_else(|| "—".to_owned()),
            Self::BoilingPoint => el
                .boiling_k
                .map(|k| format!("{:.0}°", k - 273.15))
                .unwrap_or_else(|| "—".to_owned()),
            Self::Density => el
                .density
                .map(|d| {
                    if d < 0.01 {
                        format!("{d:.4}")
                    } else if d < 1.0 {
                        format!("{d:.2}")
                    } else {
                        format!("{d:.1}")
                    }
                })
                .unwrap_or_else(|| "—".to_owned()),
            Self::Ionization => el
                .ionization_kj
                .map(|v| format!("{v:.0}"))
                .unwrap_or_else(|| "—".to_owned()),
            Self::AtomicRadius => el
                .atomic_radius_pm
                .map(|r| format!("{r}"))
                .unwrap_or_else(|| "—".to_owned()),
            Self::PhaseAtTemp => elements::phase_at(el, temp_k).code().to_owned(),
        }
    }

    fn format_bound(self, v: f64) -> String {
        match self {
            Self::Electronegativity => format!("{v:.2}"),
            Self::Density => {
                if v < 0.01 {
                    format!("{v:.4}")
                } else {
                    format!("{v:.1}")
                }
            }
            Self::AtomicMass | Self::MeltingPoint | Self::BoilingPoint | Self::Ionization | Self::AtomicRadius => {
                format!("{v:.0}")
            }
            Self::Category | Self::PhaseAtTemp => String::new(),
        }
    }
}

pub struct PTableState {
    pub selected_z: u8,
    pub use_standard_form: bool,
    pub heatmap: HeatmapMode,
    pub filter_cat: Option<ElementCategory>,
    pub search: String,
    hovered_compact_z: Option<u8>,
}

impl Default for PTableState {
    fn default() -> Self {
        Self {
            selected_z: 6,
            use_standard_form: true,
            heatmap: HeatmapMode::Category,
            filter_cat: None,
            search: String::new(),
            hovered_compact_z: None,
        }
    }
}

impl PTableState {
    pub fn show_full(&mut self, ui: &mut Ui, pal: &Palette, temp_c: f64, lang: Lang) -> Option<PickerAction> {
        let mut action = None;
        let temp_k = temp_c + 273.15;

        ScrollArea::vertical()
            .id_salt("ptable_full_vscroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Toolbar row
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);

                    ui.add(
                        TextEdit::singleline(&mut self.search)
                            .hint_text(lang.pick("Search symbol, name, or Z...", "Caută simbol, nume sau Z..."))
                            .desired_width(195.0),
                    );
                    if !self.search.is_empty()
                        && ui
                            .small_button("×")
                            .on_hover_text(lang.pick("Clear search", "Șterge căutarea"))
                            .clicked()
                    {
                        self.search.clear();
                    }

                    ui.label(RichText::new(lang.pick("Heatmap:", "Hartă:")).size(11.5).color(pal.muted));
                    ComboBox::from_id_salt("ptable_heatmap_combo")
                        .width(150.0)
                        .selected_text(self.heatmap.label(lang))
                        .show_ui(ui, |ui| {
                            for &mode in HeatmapMode::ALL {
                                ui.selectable_value(&mut self.heatmap, mode, mode.label(lang));
                            }
                        });

                    if let Some((min_v, max_v)) = self.heatmap.range() {
                        draw_heatmap_legend(ui, self.heatmap, min_v, max_v, pal);
                    } else if self.heatmap == HeatmapMode::PhaseAtTemp {
                        draw_phase_legend(ui, temp_c, pal, lang);
                    }

                    ui.checkbox(
                        &mut self.use_standard_form,
                        lang.pick("Standard form (H2, O2, Cl2...)", "Formă standard (H2, O2, Cl2...)"),
                    );
                });

                ui.add_space(4.0);

                // Category filter chips
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    if filter_chip(ui, lang.pick("All", "Toate"), None, self.filter_cat.is_none(), pal).clicked() {
                        self.filter_cat = None;
                    }
                    for &cat in ElementCategory::ALL {
                        let active = self.filter_cat == Some(cat);
                        if filter_chip(
                            ui,
                            lang.element_cat_short(cat),
                            Some(pal.element_color(cat)),
                            active,
                            pal,
                        )
                        .on_hover_text(lang.element_cat(cat))
                        .clicked()
                        {
                            self.filter_cat = if active { None } else { Some(cat) };
                        }
                    }
                });

                ui.add_space(6.0);

                // Periodic table grid
                let avail_w = ui.available_width();
                let avail_h = ui.available_height();
                let range = self.heatmap.range();
                let query = i18n::fold_diacritics(self.search.trim());

                if avail_w < 660.0 {
                    ScrollArea::horizontal()
                        .id_salt("ptable_full_hscroll")
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            if let Some(a) = self.draw_full_grid(ui, pal, temp_c, temp_k, 660.0, avail_h, range, &query, lang) {
                                action = Some(a);
                            }
                        });
                } else if let Some(a) = self.draw_full_grid(ui, pal, temp_c, temp_k, avail_w, avail_h, range, &query, lang) {
                    action = Some(a);
                }

                ui.add_space(8.0);

                // Selected element detail card
                if let Some(el) = elements::by_number(self.selected_z) {
                    if let Some(a) = self.draw_detail_card(ui, el, pal, temp_c, temp_k, lang) {
                        action = Some(a);
                    }
                }
            });

        action
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_full_grid(
        &mut self,
        ui: &mut Ui,
        pal: &Palette,
        temp_c: f64,
        temp_k: f64,
        avail_w: f32,
        avail_h: f32,
        range: Option<(f64, f64)>,
        query: &str,
        lang: Lang,
    ) -> Option<PickerAction> {
        let mut action = None;
        let gap = 3.0_f32;
        let f_gap = 10.0_f32;
        let label_col = 20.0_f32;
        let header_row = 14.0_f32;

        let inner_w = (avail_w - label_col).max(612.0);
        let cell_w = ((inner_w - gap * 17.0) / 18.0).clamp(34.0, 74.0);
        let max_h_for_fold = ((avail_h - 196.0 - header_row - f_gap - gap * 7.0) / 9.0).clamp(42.0, 66.0);
        let cell_h = (cell_w * 1.06).clamp(38.0, max_h_for_fold);

        let grid_w = label_col + cell_w * 18.0 + gap * 17.0;
        let grid_h = header_row + cell_h * 9.0 + gap * 7.0 + f_gap;
        let offset_x = ((avail_w - grid_w) * 0.5).max(0.0);

        let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w.max(grid_w), grid_h), Sense::hover());
        let origin = Pos2::new(outer_rect.left() + offset_x, outer_rect.top());

        // Group headers 1..18
        for g in 0..18usize {
            let cx = origin.x + label_col + g as f32 * (cell_w + gap) + cell_w * 0.5;
            ui.painter().text(
                Pos2::new(cx, origin.y + header_row * 0.5),
                Align2::CENTER_CENTER,
                format!("{}", g + 1),
                FontId::monospace(9.5),
                pal.muted,
            );
        }

        // Period headers 1..7 + f-block labels
        for p in 0..7usize {
            let cy = origin.y + header_row + p as f32 * (cell_h + gap) + cell_h * 0.5;
            ui.painter().text(
                Pos2::new(origin.x + label_col * 0.45, cy),
                Align2::CENTER_CENTER,
                format!("{}", p + 1),
                FontId::monospace(9.5),
                pal.muted,
            );
        }
        for (idx, tag) in [(0usize, "La"), (1usize, "Ac")] {
            let cy = origin.y + header_row + (7 + idx) as f32 * (cell_h + gap) + f_gap + cell_h * 0.5;
            ui.painter().text(
                Pos2::new(origin.x + label_col * 0.45, cy),
                Align2::CENTER_CENTER,
                tag,
                FontId::monospace(9.0),
                pal.muted,
            );
        }

        let cell_rect = |col: usize, row: usize, is_f: bool| -> Rect {
            let x = origin.x + label_col + col as f32 * (cell_w + gap);
            let y = origin.y + header_row + row as f32 * (cell_h + gap) + if is_f { f_gap } else { 0.0 };
            Rect::from_min_size(Pos2::new(x, y), Vec2::new(cell_w, cell_h))
        };

        // Reference marker cells for Lanthanides (57-71) and Actinides (89-103)
        for (row, code, span, cat, first_z) in [
            (5usize, "57-71", "La-Lu", ElementCategory::Lanthanide, 57u8),
            (6usize, "89-103", "Ac-Lr", ElementCategory::Actinide, 89u8),
        ] {
            let rect = cell_rect(2, row, false);
            let resp = ui.interact(rect, ui.id().with(("pt_ref", row)), Sense::click());
            let active = self.filter_cat == Some(cat);
            let cat_col = pal.element_color(cat);
            let fill = if active {
                blend(pal.panel, cat_col, if pal.dark { 0.30 } else { 0.18 })
            } else {
                pal.panel
            };
            let border = if active || resp.hovered() {
                cat_col
            } else {
                pal.border
            };
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(2), fill);
            p.rect_stroke(
                rect,
                CornerRadius::same(2),
                Stroke::new(if active || resp.hovered() { 1.5_f32 } else { 1.0_f32 }, border),
                StrokeKind::Inside,
            );
            p.text(
                Pos2::new(rect.center().x, rect.center().y - if cell_h >= 46.0 { 6.0 } else { 0.0 }),
                Align2::CENTER_CENTER,
                code,
                FontId::monospace((cell_w * 0.17).clamp(7.5, 9.5)),
                pal.muted,
            );
            if cell_h >= 46.0 {
                p.text(
                    Pos2::new(rect.center().x, rect.center().y + 7.5),
                    Align2::CENTER_CENTER,
                    span,
                    FontId::proportional(8.5),
                    cat_col,
                );
            }
            if resp.clicked() {
                self.filter_cat = if active { None } else { Some(cat) };
                if !active {
                    self.selected_z = first_z;
                }
            }
            resp.on_hover_text(format!(
                "{} {}",
                lang.pick("Click to highlight", "Click pentru evidențiere"),
                lang.element_cat(cat)
            ));
        }

        // All 118 element tiles
        let show_name = cell_w >= 48.0 && cell_h >= 48.0;
        let radius = CornerRadius::same(2);

        for el in &elements::ELEMENTS {
            let Some((col, row, is_f)) = grid_slot(el) else {
                continue;
            };
            let rect = cell_rect(col, row, is_f);
            let resp = ui.interact(rect, ui.id().with(("pt_full_el", el.number)), Sense::click());

            let matches = element_matches(el, self.filter_cat, query);
            let is_selected = el.number == self.selected_z;
            let hovered = resp.hovered();

            let (fill, top_bar, base_border, fg_primary, fg_secondary) =
                tile_colors(el, self.heatmap, range, temp_k, matches, pal);

            let p = ui.painter();
            p.rect_filled(rect, radius, fill);
            if let Some(bar_col) = top_bar {
                let bar = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 2.5));
                p.rect_filled(
                    bar,
                    CornerRadius {
                        nw: 2,
                        ne: 2,
                        sw: 0,
                        se: 0,
                    },
                    bar_col,
                );
            }

            let stroke = if is_selected {
                Stroke::new(2.0_f32, pal.accent)
            } else if hovered {
                Stroke::new(2.0_f32, pal.text)
            } else {
                Stroke::new(1.0_f32, base_border)
            };
            p.rect_stroke(rect, radius, stroke, StrokeKind::Inside);

            let clip = p.with_clip_rect(rect.shrink(1.5));
            // Atomic number top-left
            clip.text(
                Pos2::new(rect.left() + 3.5, rect.top() + 3.5),
                Align2::LEFT_TOP,
                el.number.to_string(),
                FontId::monospace((cell_h * 0.165).clamp(7.5, 9.5)),
                fg_secondary,
            );

            // Symbol
            let sym_y = if show_name {
                rect.top() + cell_h * 0.43
            } else {
                rect.top() + cell_h * 0.49
            };
            let sym_size = (cell_w * 0.25).min(cell_h * 0.30).clamp(11.0, 17.5);
            clip.text(
                Pos2::new(rect.center().x, sym_y),
                Align2::CENTER_CENTER,
                el.symbol,
                FontId::proportional(sym_size),
                fg_primary,
            );

            // Truncated name
            let el_name = lang.element_name(el);
            if show_name {
                let max_chars = ((cell_w - 6.0) / 5.1).floor().max(4.0) as usize;
                let short_name = truncate_ellipsis(el_name, max_chars);
                clip.text(
                    Pos2::new(rect.center().x, rect.top() + cell_h * 0.69),
                    Align2::CENTER_CENTER,
                    short_name,
                    FontId::proportional(8.3),
                    fg_secondary,
                );
            }

            // Bottom value (mass or active heatmap metric)
            let metric = self.heatmap.format_tile(el, temp_k);
            clip.text(
                Pos2::new(rect.center().x, rect.bottom() - 3.0),
                Align2::CENTER_BOTTOM,
                metric,
                FontId::monospace((cell_h * 0.148).clamp(7.0, 8.6)),
                fg_secondary,
            );

            if resp.double_clicked() {
                self.selected_z = el.number;
                action = Some(make_add_reactant(el, self.use_standard_form, temp_k, lang));
            } else if resp.clicked() {
                self.selected_z = el.number;
            }

            let use_std = self.use_standard_form;
            resp.on_hover_ui(|ui| {
                let cat_col = pal.element_color(el.category);
                let phase = elements::phase_at(el, temp_k);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} {}", el.number, el.symbol))
                            .strong()
                            .size(13.5)
                            .color(pal.text),
                    );
                    ui.label(RichText::new(el_name).size(12.5).color(pal.text));
                    badge(
                        ui,
                        lang.element_cat_short(el.category),
                        cat_col,
                        blend(pal.panel, cat_col, if pal.dark { 0.22 } else { 0.13 }),
                    );
                });
                let en = el
                    .electronegativity
                    .map(|v| format!("{v:.2}"))
                    .unwrap_or_else(|| "—".to_owned());
                ui.label(
                    RichText::new(format!(
                        "{}: {:.4} g/mol  ·  {} ({:.0} °C): {}  ·  EN: {}",
                        lang.pick("Mass", "Masă"),
                        el.atomic_mass,
                        lang.pick("Phase", "Stare"),
                        temp_c,
                        lang.phase(phase),
                        en
                    ))
                    .monospace()
                    .size(11.0)
                    .color(pal.muted),
                );
                let formula = chosen_formula(el, use_std);
                let hint = match lang {
                    Lang::En => format!("Double-click to add {formula} as reactant"),
                    Lang::Ro => format!("Dublu-click pentru a adăuga {formula} ca reactant"),
                };
                ui.label(RichText::new(hint).size(10.5).color(pal.accent));
            });
        }

        action
    }

    fn draw_detail_card(
        &self,
        ui: &mut Ui,
        el: &Element,
        pal: &Palette,
        temp_c: f64,
        temp_k: f64,
        lang: Lang,
    ) -> Option<PickerAction> {
        let mut action = None;
        let el_name = lang.element_name(el);
        let cat_col = pal.element_color(el.category);
        let phase = elements::phase_at(el, temp_k);
        let std_formula = elements::standard_formula(el);
        let is_diatomic = std_formula != el.symbol;
        let active_formula = chosen_formula(el, self.use_standard_form);
        let wide = ui.available_width() >= 860.0;

        Frame::new()
            .fill(pal.panel)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .corner_radius(CornerRadius::same(3))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;

                    // Large specimen square tile
                    let (tile_rect, _) = ui.allocate_exact_size(Vec2::new(98.0, 108.0), Sense::hover());
                    let p = ui.painter();
                    let tile_fill = blend(pal.panel_alt, cat_col, if pal.dark { 0.24 } else { 0.14 });
                    p.rect_filled(tile_rect, CornerRadius::same(3), tile_fill);
                    p.rect_filled(
                        Rect::from_min_size(tile_rect.min, Vec2::new(tile_rect.width(), 4.0)),
                        CornerRadius {
                            nw: 3,
                            ne: 3,
                            sw: 0,
                            se: 0,
                        },
                        cat_col,
                    );
                    p.rect_stroke(
                        tile_rect,
                        CornerRadius::same(3),
                        Stroke::new(1.0_f32, blend(pal.border, cat_col, 0.55)),
                        StrokeKind::Inside,
                    );
                    p.text(
                        Pos2::new(tile_rect.left() + 7.0, tile_rect.top() + 9.0),
                        Align2::LEFT_TOP,
                        el.number.to_string(),
                        FontId::monospace(11.5),
                        pal.muted,
                    );
                    p.text(
                        Pos2::new(tile_rect.right() - 7.0, tile_rect.top() + 9.0),
                        Align2::RIGHT_TOP,
                        format!("{}-{}", el.block, lang.pick("blk", "bloc")),
                        FontId::monospace(9.5),
                        cat_col,
                    );
                    p.text(
                        Pos2::new(tile_rect.center().x, tile_rect.top() + 48.0),
                        Align2::CENTER_CENTER,
                        el.symbol,
                        FontId::proportional(32.0),
                        pal.text,
                    );
                    p.with_clip_rect(tile_rect.shrink(4.0)).text(
                        Pos2::new(tile_rect.center().x, tile_rect.top() + 76.0),
                        Align2::CENTER_CENTER,
                        truncate_ellipsis(el_name, 13),
                        FontId::proportional(10.5),
                        pal.text,
                    );
                    p.text(
                        Pos2::new(tile_rect.center().x, tile_rect.bottom() - 8.0),
                        Align2::CENTER_BOTTOM,
                        format!("{:.4}", el.atomic_mass),
                        FontId::monospace(10.0),
                        pal.muted,
                    );

                    // Properties & actions
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            ui.label(RichText::new(el_name).size(16.5).strong().color(pal.text));
                            badge(
                                ui,
                                lang.element_cat(el.category),
                                cat_col,
                                blend(pal.panel, cat_col, if pal.dark { 0.22 } else { 0.13 }),
                            );
                            badge(ui, lang.phase(phase), pal.text, pal.panel_alt);
                            if is_diatomic {
                                badge(ui, &format!("Diatomic: {std_formula}"), pal.accent, pal.accent_soft);
                            }

                            ui.add_space(6.0);

                            let add_r = Button::new(
                                RichText::new(format!("+ Reactant ({active_formula})"))
                                    .size(11.5)
                                    .strong()
                                    .color(pal.text),
                            )
                            .fill(pal.accent_soft)
                            .stroke(Stroke::new(1.0_f32, pal.accent));
                            if ui.add(add_r).clicked() {
                                action = Some(make_add_reactant(el, self.use_standard_form, temp_k, lang));
                            }

                            if ui
                                .button(format!("+ {} ({active_formula})", lang.pick("Product", "Produs")))
                                .clicked()
                            {
                                action = Some(PickerAction::AddProduct {
                                    formula: active_formula.to_owned(),
                                    phase,
                                });
                            }

                            if is_diatomic
                                && self.use_standard_form
                                && ui.button(format!("+ Monatomic ({})", el.symbol)).clicked()
                            {
                                action = Some(PickerAction::AddReactant {
                                    formula: el.symbol.to_owned(),
                                    label: el_name.to_owned(),
                                    substance_id: None,
                                    phase,
                                    molarity: None,
                                });
                            }

                            if ui.button(lang.pick("Find Reactions", "Caută reacții")).clicked() {
                                action = Some(PickerAction::FilterReactions {
                                    formula: active_formula.to_owned(),
                                });
                            }
                        });

                        ui.add_space(5.0);

                        let phase_lbl = format!("{} ({temp_c:.0} °C)", lang.pick("Phase", "Stare"));
                        let phase_val = format!("{} ({})", lang.phase(phase), phase.code());
                        let en_val = el
                            .electronegativity
                            .map(|v| format!("{v:.2} (Pauling)"))
                            .unwrap_or_else(|| "—".to_owned());
                        let mp_val = el
                            .melting_k
                            .map(|k| format!("{:.1} °C ({:.1} K)", k - 273.15, k))
                            .unwrap_or_else(|| "—".to_owned());
                        let bp_val = el
                            .boiling_k
                            .map(|k| format!("{:.1} °C ({:.1} K)", k - 273.15, k))
                            .unwrap_or_else(|| "—".to_owned());
                        let dens_val = el
                            .density
                            .map(format_density)
                            .unwrap_or_else(|| "—".to_owned());
                        let ion_val = el
                            .ionization_kj
                            .map(|v| format!("{v:.1} kJ/mol"))
                            .unwrap_or_else(|| "—".to_owned());
                        let rad_val = el
                            .atomic_radius_pm
                            .map(|r| format!("{r} pm"))
                            .unwrap_or_else(|| "—".to_owned());
                        let pos_val = match (lang, el.group) {
                            (Lang::En, Some(g)) => format!("Group {g}, Period {} ({}-block)", el.period, el.block),
                            (Lang::En, None) => format!("Period {} ({}-block)", el.period, el.block),
                            (Lang::Ro, Some(g)) => format!("Grupa {g}, Perioada {} (bloc {})", el.period, el.block),
                            (Lang::Ro, None) => format!("Perioada {} (bloc {})", el.period, el.block),
                        };
                        let mass_val = format!("{:.4} g/mol", el.atomic_mass);
                        let ox_val = if el.oxidation_states.is_empty() {
                            "—"
                        } else {
                            el.oxidation_states
                        };

                        let pairs: [(&str, &str, bool); 12] = [
                            (&phase_lbl, &phase_val, false),
                            (lang.pick("Electronegativity", "Electronegativitate"), &en_val, true),
                            (lang.pick("Melting point", "Punct de topire"), &mp_val, true),
                            (lang.pick("Electron config", "Config. electronică"), el.electron_config, true),
                            (lang.pick("1st Ionization", "Ionizare I"), &ion_val, true),
                            (lang.pick("Boiling point", "Punct de fierbere"), &bp_val, true),
                            (lang.pick("Oxidation states", "Stări de oxidare"), ox_val, true),
                            (lang.pick("Atomic radius", "Rază atomică"), &rad_val, true),
                            (lang.pick("Density", "Densitate"), &dens_val, true),
                            (lang.pick("Atomic mass", "Masă atomică"), &mass_val, true),
                            (lang.pick("Position", "Poziție"), &pos_val, false),
                            (lang.pick("Discovery", "Descoperire"), lang.discovery(el.discovery), false),
                        ];

                        let cols_per_row = if wide { 3 } else { 2 };
                        Grid::new("ptable_detail_grid")
                            .num_columns(cols_per_row * 2)
                            .spacing(Vec2::new(10.0, 3.0))
                            .show(ui, |ui| {
                                for (i, (k, v, mono)) in pairs.iter().enumerate() {
                                    ui.label(RichText::new(*k).size(11.0).color(pal.muted));
                                    let mut rt = RichText::new(*v).size(11.0).color(pal.text);
                                    if *mono {
                                        rt = rt.monospace();
                                    }
                                    ui.label(rt);
                                    if (i + 1) % cols_per_row == 0 {
                                        ui.end_row();
                                    }
                                }
                            });

                        let summary = lang.element_summary(el);
                        if !summary.is_empty() {
                            ui.add_space(4.0);
                            ui.label(RichText::new(summary).size(11.2).color(pal.muted));
                        }
                    });
                });
            });

        action
    }

    pub fn show_compact(&mut self, ui: &mut Ui, pal: &Palette, temp_c: f64, lang: Lang) -> Option<PickerAction> {
        let mut action = None;
        let temp_k = temp_c + 273.15;
        let preview_z = self.hovered_compact_z.unwrap_or(self.selected_z);

        // Compact header strip
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if let Some(el) = elements::by_number(preview_z) {
                let phase = elements::phase_at(el, temp_k);
                let cat_col = pal.element_color(el.category);
                paint_swatch(ui, cat_col, 9.0, pal.border);
                ui.label(
                    RichText::new(format!("{} {}", el.number, el.symbol))
                        .monospace()
                        .strong()
                        .size(12.0)
                        .color(pal.text),
                );
                ui.label(
                    RichText::new(format!(
                        "·  {}  ·  {:.3} g/mol  ·  {}",
                        lang.element_name(el),
                        el.atomic_mass,
                        lang.phase(phase)
                    ))
                    .size(11.5)
                    .color(pal.text),
                );
            }
            ui.label(
                RichText::new(lang.pick(
                    "·  Click: +Reactant  |  Right-click / Shift: +Product",
                    "·  Click: +Reactant  |  Click dreapta / Shift: +Produs",
                ))
                .size(10.5)
                .color(pal.muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(
                    &mut self.use_standard_form,
                    lang.pick("Standard form (O2)", "Formă standard (O2)"),
                );
            });
        });

        ui.add_space(3.0);

        let avail_w = ui.available_width().max(480.0);
        let avail_h = (ui.available_height() - 2.0).max(162.0);
        let gap = 2.0_f32;
        let f_gap = 5.0_f32;
        let cell_w = ((avail_w - gap * 17.0) / 18.0).clamp(24.0, 68.0);
        let cell_h = ((avail_h - gap * 7.0 - f_gap) / 9.0).clamp(16.0, 26.0);
        let grid_w = cell_w * 18.0 + gap * 17.0;
        let grid_h = cell_h * 9.0 + gap * 7.0 + f_gap;
        let offset_x = ((avail_w - grid_w) * 0.5).max(0.0);

        let (outer, _) = ui.allocate_exact_size(Vec2::new(avail_w.max(grid_w), grid_h), Sense::hover());
        let origin = Pos2::new(outer.left() + offset_x, outer.top());

        let cell_rect = |col: usize, row: usize, is_f: bool| -> Rect {
            let x = origin.x + col as f32 * (cell_w + gap);
            let y = origin.y + row as f32 * (cell_h + gap) + if is_f { f_gap } else { 0.0 };
            Rect::from_min_size(Pos2::new(x, y), Vec2::new(cell_w, cell_h))
        };

        for (row, text) in [(5usize, "57-71"), (6usize, "89-103")] {
            let rect = cell_rect(2, row, false);
            ui.painter().rect_filled(rect, CornerRadius::same(2), pal.panel);
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0_f32, pal.border), StrokeKind::Inside);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                text,
                FontId::monospace(7.5),
                pal.muted,
            );
        }

        let mut next_hover = None;
        let show_z = cell_w >= 36.0 && cell_h >= 17.0;
        let radius = CornerRadius::same(2);

        for el in &elements::ELEMENTS {
            let Some((col, row, is_f)) = grid_slot(el) else {
                continue;
            };
            let rect = cell_rect(col, row, is_f);
            let resp = ui.interact(rect, ui.id().with(("pt_compact_el", el.number)), Sense::click());
            let hovered = resp.hovered();
            if hovered {
                next_hover = Some(el.number);
            }

            let cat_col = pal.element_color(el.category);
            let fill = blend(
                pal.panel,
                cat_col,
                if hovered {
                    if pal.dark { 0.42 } else { 0.28 }
                } else if pal.dark {
                    0.22
                } else {
                    0.14
                },
            );
            let border = if hovered {
                pal.text
            } else {
                blend(pal.border, cat_col, 0.42)
            };

            let p = ui.painter();
            p.rect_filled(rect, radius, fill);
            p.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(rect.width(), 2.0)),
                CornerRadius {
                    nw: 2,
                    ne: 2,
                    sw: 0,
                    se: 0,
                },
                cat_col,
            );
            p.rect_stroke(
                rect,
                radius,
                Stroke::new(if hovered { 1.5_f32 } else { 1.0_f32 }, border),
                StrokeKind::Inside,
            );

            let clip = p.with_clip_rect(rect.shrink(1.0));
            if show_z {
                clip.text(
                    Pos2::new(rect.left() + 2.5, rect.top() + 2.2),
                    Align2::LEFT_TOP,
                    el.number.to_string(),
                    FontId::monospace(7.2),
                    pal.muted,
                );
            }
            let sym_x = if show_z && cell_w < 46.0 {
                rect.center().x + 4.5
            } else {
                rect.center().x
            };
            clip.text(
                Pos2::new(sym_x, rect.center().y + 1.0),
                Align2::CENTER_CENTER,
                el.symbol,
                FontId::proportional((cell_h * 0.54).clamp(9.5, 12.0)),
                pal.text,
            );

            if resp.clicked() {
                self.selected_z = el.number;
                let shift = ui.input(|i| i.modifiers.shift);
                action = Some(if shift {
                    PickerAction::AddProduct {
                        formula: chosen_formula(el, self.use_standard_form).to_owned(),
                        phase: elements::phase_at(el, temp_k),
                    }
                } else {
                    make_add_reactant(el, self.use_standard_form, temp_k, lang)
                });
            } else if resp.secondary_clicked() {
                self.selected_z = el.number;
                action = Some(PickerAction::AddProduct {
                    formula: chosen_formula(el, self.use_standard_form).to_owned(),
                    phase: elements::phase_at(el, temp_k),
                });
            }
        }

        self.hovered_compact_z = next_hover;
        action
    }
}

fn grid_slot(el: &Element) -> Option<(usize, usize, bool)> {
    if let Some(g) = el.group {
        if (1..=18).contains(&g) && (1..=7).contains(&el.period) {
            return Some(((g - 1) as usize, (el.period - 1) as usize, false));
        }
    }
    if (57..=71).contains(&el.number) {
        return Some((2 + (el.number - 57) as usize, 7, true));
    }
    if (89..=103).contains(&el.number) {
        return Some((2 + (el.number - 89) as usize, 8, true));
    }
    None
}

fn element_matches(el: &Element, filter_cat: Option<ElementCategory>, query: &str) -> bool {
    if let Some(cat) = filter_cat {
        if el.category != cat {
            return false;
        }
    }
    if query.is_empty() {
        return true;
    }
    let ro_folded = i18n::element_name_ro(el.number)
        .map(i18n::fold_diacritics)
        .unwrap_or_default();
    el.symbol.to_ascii_lowercase().contains(query)
        || el.name.to_ascii_lowercase().contains(query)
        || ro_folded.contains(query)
        || el.number.to_string() == query
}

fn heatmap_color(t: f32, dark: bool) -> Color32 {
    let stops = if dark {
        [
            Color32::from_rgb(0x1b, 0x3b, 0x5c),
            Color32::from_rgb(0x1f, 0x6f, 0x8b),
            Color32::from_rgb(0x3f, 0xa3, 0x76),
            Color32::from_rgb(0xd4, 0xa3, 0x38),
            Color32::from_rgb(0xd9, 0x5d, 0x39),
        ]
    } else {
        [
            Color32::from_rgb(0xd6, 0xe7, 0xf5),
            Color32::from_rgb(0x7c, 0xb8, 0xd6),
            Color32::from_rgb(0x52, 0xad, 0x89),
            Color32::from_rgb(0xe0, 0xb0, 0x43),
            Color32::from_rgb(0xc9, 0x51, 0x2c),
        ]
    };
    let t = t.clamp(0.0, 1.0);
    let scaled = t * (stops.len() - 1) as f32;
    let idx = (scaled.floor() as usize).min(stops.len() - 2);
    blend(stops[idx], stops[idx + 1], scaled - idx as f32)
}

fn phase_color(phase: Phase, pal: &Palette) -> Color32 {
    if pal.dark {
        match phase {
            Phase::Solid => Color32::from_rgb(0x3a, 0x61, 0x86),
            Phase::Liquid => Color32::from_rgb(0x28, 0x8c, 0xa6),
            Phase::Gas => Color32::from_rgb(0xb8, 0x6c, 0x38),
            Phase::Aqueous => pal.accent,
            Phase::Unknown => pal.panel_alt,
        }
    } else {
        match phase {
            Phase::Solid => Color32::from_rgb(0x9e, 0xbc, 0xd8),
            Phase::Liquid => Color32::from_rgb(0x63, 0xb8, 0xce),
            Phase::Gas => Color32::from_rgb(0xe3, 0xa0, 0x6b),
            Phase::Aqueous => pal.accent_soft,
            Phase::Unknown => pal.panel_alt,
        }
    }
}

fn tile_colors(
    el: &Element,
    mode: HeatmapMode,
    range: Option<(f64, f64)>,
    temp_k: f64,
    matches: bool,
    pal: &Palette,
) -> (Color32, Option<Color32>, Color32, Color32, Color32) {
    let (fill, top_bar, border, fg1, fg2) = match mode {
        HeatmapMode::Category => {
            let cat = pal.element_color(el.category);
            let f = blend(pal.panel, cat, if pal.dark { 0.24 } else { 0.14 });
            let b = blend(pal.border, cat, 0.46);
            (f, Some(cat), b, pal.text, pal.muted)
        }
        HeatmapMode::PhaseAtTemp => {
            let f = phase_color(elements::phase_at(el, temp_k), pal);
            let fg = contrast_text(f);
            (f, None, blend(f, pal.border, 0.45), fg, blend(fg, f, 0.22))
        }
        _ => match (mode.raw_value(el), range) {
            (Some(v), Some((lo, hi))) => {
                let s_lo = mode.scale_value(lo);
                let s_hi = mode.scale_value(hi);
                let t = if (s_hi - s_lo).abs() > 1e-12 {
                    ((mode.scale_value(v) - s_lo) / (s_hi - s_lo)) as f32
                } else {
                    0.5
                };
                let f = heatmap_color(t, pal.dark);
                let fg = contrast_text(f);
                (f, None, blend(f, pal.border, 0.35), fg, blend(fg, f, 0.20))
            }
            _ => (pal.panel, None, pal.border, pal.muted, blend(pal.muted, pal.panel, 0.35)),
        },
    };

    if matches {
        (fill, top_bar, border, fg1, fg2)
    } else {
        let dim_fill = blend(pal.bg, fill, 0.20);
        let dim_bar = top_bar.map(|c| blend(pal.bg, c, 0.22));
        let dim_border = blend(pal.bg, pal.border, 0.45);
        let dim_fg1 = blend(pal.bg, pal.muted, 0.40);
        let dim_fg2 = blend(pal.bg, pal.muted, 0.28);
        (dim_fill, dim_bar, dim_border, dim_fg1, dim_fg2)
    }
}

fn draw_heatmap_legend(ui: &mut Ui, mode: HeatmapMode, min_v: f64, max_v: f64, pal: &Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.label(
            RichText::new(mode.format_bound(min_v))
                .monospace()
                .size(10.5)
                .color(pal.muted),
        );
        let steps = 24usize;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(120.0, 11.0), Sense::hover());
        let step_w = rect.width() / steps as f32;
        for i in 0..steps {
            let t = i as f32 / (steps - 1) as f32;
            let seg = Rect::from_min_max(
                Pos2::new(rect.left() + i as f32 * step_w, rect.top()),
                Pos2::new((rect.left() + (i + 1) as f32 * step_w).min(rect.right()), rect.bottom()),
            );
            ui.painter().rect_filled(seg, CornerRadius::ZERO, heatmap_color(t, pal.dark));
        }
        ui.painter()
            .rect_stroke(rect, CornerRadius::same(1), Stroke::new(1.0_f32, pal.border), StrokeKind::Inside);
        let unit = mode.unit();
        let hi_txt = if unit.is_empty() {
            mode.format_bound(max_v)
        } else {
            format!("{} {unit}", mode.format_bound(max_v))
        };
        ui.label(RichText::new(hi_txt).monospace().size(10.5).color(pal.muted));
    });
}

fn draw_phase_legend(ui: &mut Ui, temp_c: f64, pal: &Palette, lang: Lang) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for phase in [Phase::Solid, Phase::Liquid, Phase::Gas] {
            paint_swatch(ui, phase_color(phase, pal), 9.0, pal.border);
            ui.label(RichText::new(lang.phase(phase)).size(10.5).color(pal.muted));
        }
        ui.label(
            RichText::new(format!("{} {temp_c:.0} °C", lang.pick("at", "la")))
                .monospace()
                .size(10.5)
                .color(pal.text),
        );
    });
}

fn chosen_formula(el: &Element, use_standard_form: bool) -> &'static str {
    if use_standard_form {
        elements::standard_formula(el)
    } else {
        el.symbol
    }
}

fn make_add_reactant(el: &Element, use_standard_form: bool, temp_k: f64, lang: Lang) -> PickerAction {
    let formula = chosen_formula(el, use_standard_form);
    let name = lang.element_name(el);
    let label = if formula != el.symbol {
        format!("{name} ({formula})")
    } else {
        name.to_owned()
    };
    PickerAction::AddReactant {
        formula: formula.to_owned(),
        label,
        substance_id: None,
        phase: elements::phase_at(el, temp_k),
        molarity: None,
    }
}

fn format_compact_mass(mass: f64) -> String {
    if mass >= 100.0 {
        format!("{mass:.1}")
    } else if mass >= 10.0 {
        format!("{mass:.2}")
    } else {
        format!("{mass:.3}")
    }
}

fn format_density(d: f64) -> String {
    if d < 0.01 {
        format!("{d:.5} g/cm³")
    } else if d < 1.0 {
        format!("{d:.3} g/cm³")
    } else {
        format!("{d:.2} g/cm³")
    }
}

fn truncate_ellipsis(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_owned()
    } else if max_chars <= 1 {
        s.chars().take(max_chars).collect()
    } else {
        let mut out: String = s.chars().take(max_chars - 1).collect();
        out.push('.');
        out
    }
}
