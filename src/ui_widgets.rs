//! User-customizable widget sidebar for personal chemistry data, lab notes,
//! pinned reagents, checklists, and saved reactions.

use std::collections::HashMap;

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, TextEdit, TextFormat, Ui, Vec2,
};
use egui::text::TextWrapping;
use serde::{Deserialize, Serialize};

use crate::engine;
use crate::i18n::Lang;
use crate::types::Phase;
use crate::ui_style::{badge, blend, formula_job, mini_action_button, Palette, PickerAction};

const MAX_WIDGETS: usize = 40;
const MAX_ROWS_PER_WIDGET: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WidgetAccent {
    Blue,
    Green,
    Amber,
    Coral,
    Purple,
    Teal,
}

impl WidgetAccent {
    pub fn next(self) -> Self {
        match self {
            Self::Blue => Self::Green,
            Self::Green => Self::Amber,
            Self::Amber => Self::Coral,
            Self::Coral => Self::Purple,
            Self::Purple => Self::Teal,
            Self::Teal => Self::Blue,
        }
    }

    pub fn color(self, pal: &Palette) -> Color32 {
        match self {
            Self::Blue => pal.accent,
            Self::Green => pal.ok,
            Self::Amber => pal.warn,
            Self::Coral => pal.exo,
            Self::Purple => {
                if pal.dark {
                    Color32::from_rgb(0xa3, 0x71, 0xf7)
                } else {
                    Color32::from_rgb(0x82, 0x50, 0xdf)
                }
            }
            Self::Teal => {
                if pal.dark {
                    Color32::from_rgb(0x39, 0xc5, 0xcf)
                } else {
                    Color32::from_rgb(0x0d, 0x8a, 0x94)
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataRow {
    pub key: String,
    pub value: String,
    #[serde(default)]
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReagentEntry {
    pub formula: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub phase: String,
    #[serde(default)]
    pub molarity: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckItem {
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum WidgetKind {
    DataTable {
        rows: Vec<DataRow>,
    },
    Notes {
        text: String,
    },
    Reagents {
        items: Vec<ReagentEntry>,
    },
    Checklist {
        items: Vec<CheckItem>,
    },
    PinnedRxn {
        equation: String,
        #[serde(default)]
        note: String,
        #[serde(default)]
        temp_c: Option<f64>,
        #[serde(default)]
        pressure_atm: Option<f64>,
        #[serde(default)]
        yield_pct: Option<f64>,
        #[serde(default)]
        dh_kj_mol: Option<f64>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomWidget {
    pub id: u64,
    pub title: String,
    pub accent: WidgetAccent,
    #[serde(default)]
    pub collapsed: bool,
    pub kind: WidgetKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedBoard {
    next_id: u64,
    widgets: Vec<CustomWidget>,
}

/// Snapshot of the currently active Calculator reaction for one-click pinning.
#[derive(Debug, Clone)]
pub struct ActiveReactionSnapshot {
    pub title: String,
    pub equation: String,
    pub temp_c: f64,
    pub pressure_atm: f64,
    pub yield_pct: f64,
    pub dh_kj_mol: Option<f64>,
}

#[derive(Default)]
struct DraftInputs {
    data_key: String,
    data_val: String,
    data_unit: String,
    reagent_spec: String,
    reagent_molarity: String,
    reagent_label: String,
    check_text: String,
}

pub struct WidgetBoardState {
    next_id: u64,
    widgets: Vec<CustomWidget>,
    show_add_bar: bool,
    editing_id: Option<u64>,
    drafts: HashMap<u64, DraftInputs>,
}

impl Default for WidgetBoardState {
    fn default() -> Self {
        Self::starter()
    }
}

impl WidgetBoardState {
    pub fn load_or_default() -> Self {
        if let Some(board) = storage::load() {
            return Self::from_persisted(board);
        }
        Self::starter()
    }

    pub fn widgets(&self) -> &[CustomWidget] {
        &self.widgets
    }

    fn from_persisted(board: PersistedBoard) -> Self {
        let max_id = board.widgets.iter().map(|w| w.id).max().unwrap_or(0);
        Self {
            next_id: board.next_id.max(max_id + 1),
            widgets: board.widgets,
            show_add_bar: false,
            editing_id: None,
            drafts: HashMap::new(),
        }
    }

    fn starter() -> Self {
        Self {
            next_id: 4,
            widgets: vec![
                CustomWidget {
                    id: 1,
                    title: "Lab Data".to_owned(),
                    accent: WidgetAccent::Blue,
                    collapsed: false,
                    kind: WidgetKind::DataTable {
                        rows: vec![
                            DataRow {
                                key: "Sample mass".to_owned(),
                                value: "6.00".to_owned(),
                                unit: "g".to_owned(),
                            },
                            DataRow {
                                key: "Target pH".to_owned(),
                                value: "7.0".to_owned(),
                                unit: String::new(),
                            },
                        ],
                    },
                },
                CustomWidget {
                    id: 2,
                    title: "My Reagents".to_owned(),
                    accent: WidgetAccent::Teal,
                    collapsed: false,
                    kind: WidgetKind::Reagents {
                        items: vec![
                            ReagentEntry {
                                formula: "HCl".to_owned(),
                                label: "Hydrochloric acid".to_owned(),
                                phase: "aq".to_owned(),
                                molarity: Some(2.0),
                            },
                            ReagentEntry {
                                formula: "NaOH".to_owned(),
                                label: "Sodium hydroxide".to_owned(),
                                phase: "aq".to_owned(),
                                molarity: Some(1.0),
                            },
                            ReagentEntry {
                                formula: "H2SO4".to_owned(),
                                label: "Sulfuric acid".to_owned(),
                                phase: "aq".to_owned(),
                                molarity: Some(1.0),
                            },
                            ReagentEntry {
                                formula: "AgNO3".to_owned(),
                                label: "Silver nitrate".to_owned(),
                                phase: "aq".to_owned(),
                                molarity: Some(0.1),
                            },
                        ],
                    },
                },
                CustomWidget {
                    id: 3,
                    title: "Lab Notes".to_owned(),
                    accent: WidgetAccent::Amber,
                    collapsed: false,
                    kind: WidgetKind::Notes {
                        text: String::new(),
                    },
                },
            ],
            show_add_bar: false,
            editing_id: None,
            drafts: HashMap::new(),
        }
    }

    fn save(&self) {
        let board = PersistedBoard {
            next_id: self.next_id,
            widgets: self.widgets.clone(),
        };
        storage::save(&board);
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    pub fn add_widget(&mut self, title: String, accent: WidgetAccent, kind: WidgetKind) -> Option<u64> {
        if self.widgets.len() >= MAX_WIDGETS {
            return None;
        }
        let id = self.alloc_id();
        self.widgets.push(CustomWidget {
            id,
            title,
            accent,
            collapsed: false,
            kind,
        });
        self.save();
        Some(id)
    }

    pub fn pin_active(&mut self, snap: &ActiveReactionSnapshot) -> Option<u64> {
        let title = if snap.title.trim().is_empty() {
            "Pinned Reaction".to_owned()
        } else {
            snap.title.clone()
        };
        self.add_widget(
            title,
            WidgetAccent::Purple,
            WidgetKind::PinnedRxn {
                equation: snap.equation.clone(),
                note: String::new(),
                temp_c: Some(snap.temp_c),
                pressure_atm: Some(snap.pressure_atm),
                yield_pct: Some(snap.yield_pct),
                dh_kj_mol: snap.dh_kj_mol,
            },
        )
    }

    pub fn move_up(&mut self, idx: usize) -> bool {
        if idx == 0 || idx >= self.widgets.len() {
            return false;
        }
        self.widgets.swap(idx - 1, idx);
        self.save();
        true
    }

    pub fn move_down(&mut self, idx: usize) -> bool {
        if idx + 1 >= self.widgets.len() {
            return false;
        }
        self.widgets.swap(idx, idx + 1);
        self.save();
        true
    }

    pub fn remove_at(&mut self, idx: usize) -> bool {
        if idx >= self.widgets.len() {
            return false;
        }
        let removed = self.widgets.remove(idx);
        if self.editing_id == Some(removed.id) {
            self.editing_id = None;
        }
        self.drafts.remove(&removed.id);
        self.save();
        true
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        pal: &Palette,
        lang: Lang,
        active_rxn: Option<&ActiveReactionSnapshot>,
    ) -> Option<PickerAction> {
        let mut action: Option<PickerAction> = None;
        let mut dirty = false;

        // Top header: title + count + quick Pin + Add toggle
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(lang.pick("Widgets", "Widgeturi"))
                    .strong()
                    .size(13.0)
                    .color(pal.text),
            );
            ui.label(
                RichText::new(format!("({})", self.widgets.len()))
                    .monospace()
                    .size(10.5)
                    .color(pal.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let add_btn = egui::Button::new(
                    RichText::new(if self.show_add_bar {
                        lang.pick("Close", "Închide")
                    } else {
                        lang.pick("+ Add", "+ Adaugă")
                    })
                    .size(11.0)
                    .color(if self.show_add_bar { pal.accent } else { pal.text }),
                )
                .fill(if self.show_add_bar {
                    pal.accent_soft
                } else {
                    pal.panel_alt
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if self.show_add_bar { pal.accent } else { pal.border },
                ))
                .corner_radius(CornerRadius::same(3))
                .min_size(Vec2::new(50.0, 21.0));
                if ui
                    .add(add_btn)
                    .on_hover_text(lang.pick(
                        "Add a custom data widget to this sidebar",
                        "Adaugă un widget personalizat în acest panou",
                    ))
                    .clicked()
                {
                    self.show_add_bar = !self.show_add_bar;
                }

                if let Some(snap) = active_rxn {
                    let pin_btn = egui::Button::new(
                        RichText::new(lang.pick("Pin Rxn", "Fixează"))
                            .size(10.5)
                            .color(pal.text),
                    )
                    .fill(pal.panel_alt)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .corner_radius(CornerRadius::same(3))
                    .min_size(Vec2::new(46.0, 21.0));
                    if ui
                        .add_enabled(self.widgets.len() < MAX_WIDGETS, pin_btn)
                        .on_hover_text(lang.pick(
                            "Pin the current reaction & conditions as a widget",
                            "Fixează reacția curentă și condițiile ca widget",
                        ))
                        .clicked()
                    {
                        self.pin_active(snap);
                    }
                }
            });
        });

        // Expandable "+ Add Widget" palette
        if self.show_add_bar {
            ui.add_space(4.0);
            Frame {
                fill: pal.panel_alt,
                stroke: Stroke::new(1.0_f32, pal.border),
                corner_radius: CornerRadius::same(3),
                inner_margin: Margin::symmetric(6, 5),
                ..Default::default()
            }
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(lang.pick("NEW CUSTOM WIDGET", "WIDGET PERSONALIZAT NOU"))
                        .size(9.5)
                        .strong()
                        .color(pal.muted),
                );
                ui.add_space(3.0);
                let can_add = self.widgets.len() < MAX_WIDGETS;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    if add_type_chip(
                        ui,
                        pal,
                        WidgetAccent::Blue.color(pal),
                        lang.pick("+ Data Table", "+ Tabel date"),
                        can_add,
                    ) {
                        if let Some(id) = self.add_widget(
                            lang.pick("Custom Data", "Date proprii").to_owned(),
                            WidgetAccent::Blue,
                            WidgetKind::DataTable { rows: Vec::new() },
                        ) {
                            self.editing_id = Some(id);
                            self.show_add_bar = false;
                        }
                    }
                    if add_type_chip(
                        ui,
                        pal,
                        WidgetAccent::Amber.color(pal),
                        lang.pick("+ Notes", "+ Notițe"),
                        can_add,
                    ) {
                        if let Some(id) = self.add_widget(
                            lang.pick("Lab Notes", "Notițe laborator").to_owned(),
                            WidgetAccent::Amber,
                            WidgetKind::Notes { text: String::new() },
                        ) {
                            self.editing_id = Some(id);
                            self.show_add_bar = false;
                        }
                    }
                    if add_type_chip(
                        ui,
                        pal,
                        WidgetAccent::Teal.color(pal),
                        lang.pick("+ Reagents", "+ Reactivi"),
                        can_add,
                    ) {
                        if let Some(id) = self.add_widget(
                            lang.pick("Quick Reagents", "Reactivi rapizi").to_owned(),
                            WidgetAccent::Teal,
                            WidgetKind::Reagents { items: Vec::new() },
                        ) {
                            self.editing_id = Some(id);
                            self.show_add_bar = false;
                        }
                    }
                    if add_type_chip(
                        ui,
                        pal,
                        WidgetAccent::Green.color(pal),
                        lang.pick("+ Checklist", "+ Listă pași"),
                        can_add,
                    ) {
                        if let Some(id) = self.add_widget(
                            lang.pick("Procedure", "Procedură").to_owned(),
                            WidgetAccent::Green,
                            WidgetKind::Checklist { items: Vec::new() },
                        ) {
                            self.editing_id = Some(id);
                            self.show_add_bar = false;
                        }
                    }
                    if add_type_chip(
                        ui,
                        pal,
                        WidgetAccent::Purple.color(pal),
                        lang.pick("+ Reaction", "+ Reacție"),
                        can_add,
                    ) {
                        let eq = active_rxn.map(|s| s.equation.clone()).unwrap_or_default();
                        if let Some(id) = self.add_widget(
                            lang.pick("Saved Reaction", "Reacție salvată").to_owned(),
                            WidgetAccent::Purple,
                            WidgetKind::PinnedRxn {
                                equation: eq,
                                note: String::new(),
                                temp_c: active_rxn.map(|s| s.temp_c),
                                pressure_atm: active_rxn.map(|s| s.pressure_atm),
                                yield_pct: active_rxn.map(|s| s.yield_pct),
                                dh_kj_mol: active_rxn.and_then(|s| s.dh_kj_mol),
                            },
                        ) {
                            self.editing_id = Some(id);
                            self.show_add_bar = false;
                        }
                    }
                });
                if !can_add {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(lang.pick(
                            "Widget limit reached (40).",
                            "Limita de widgeturi atinsă (40).",
                        ))
                        .size(10.0)
                        .color(pal.warn),
                    );
                }
            });
        }

        ui.add_space(4.0);
        ui.separator();

        if self.widgets.is_empty() {
            ui.add_space(18.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(lang.pick("No custom widgets yet.", "Niciun widget personalizat încă."))
                        .size(11.5)
                        .color(pal.muted),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(lang.pick(
                        "Click '+ Add' above to add tables, notes, reagents, checklists, or pinned reactions.",
                        "Apasă '+ Adaugă' pentru tabele, notițe, reactivi, liste sau reacții fixate.",
                    ))
                    .size(10.5)
                    .color(pal.muted),
                );
                ui.add_space(8.0);
                if ui
                    .small_button(lang.pick("Restore starter widgets", "Restaurează widgeturile inițiale"))
                    .clicked()
                {
                    *self = Self::starter();
                    self.save();
                }
            });
            return None;
        }

        let mut move_up_idx: Option<usize> = None;
        let mut move_down_idx: Option<usize> = None;
        let mut remove_idx: Option<usize> = None;
        let count = self.widgets.len();

        let panel_w = ui.available_width();
        ScrollArea::vertical()
            .id_salt("custom_widgets_scroll")
            .max_width(panel_w)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                // Reserve card margin (16px) + subtle scrollbar clearance (8px) so nothing clips.
                let card_inner_w = (panel_w - 24.0).max(150.0);
                for idx in 0..count {
                    let wid = self.widgets[idx].id;
                    let is_editing = self.editing_id == Some(wid);
                    let accent_col = self.widgets[idx].accent.color(pal);

                    let card_resp = Frame {
                        fill: pal.bg,
                        stroke: Stroke::new(
                            1.0_f32,
                            if is_editing { accent_col } else { pal.border },
                        ),
                        corner_radius: CornerRadius::same(3),
                        inner_margin: Margin {
                            left: 9,
                            right: 7,
                            top: 6,
                            bottom: 6,
                        },
                        ..Default::default()
                    }
                    .show(ui, |ui| {
                        ui.set_width(card_inner_w);
                        ui.set_max_width(card_inner_w);
                        let w = &mut self.widgets[idx];

                        // Widget header bar
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            if collapse_triangle_btn(ui, w.collapsed, pal.muted)
                                .on_hover_text(lang.pick("Collapse / expand", "Restrânge / extinde"))
                                .clicked()
                            {
                                w.collapsed = !w.collapsed;
                                dirty = true;
                            }

                            if is_editing {
                                let title_w = (ui.available_width() - 108.0).max(52.0);
                                if ui
                                    .add_sized(
                                        [title_w, 20.0],
                                        TextEdit::singleline(&mut w.title)
                                            .font(FontId::proportional(11.5)),
                                    )
                                    .changed()
                                {
                                    dirty = true;
                                }
                            } else {
                                let title_text = if w.title.trim().is_empty() {
                                    lang.pick("Untitled", "Fără titlu")
                                } else {
                                    w.title.as_str()
                                };
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(title_text).strong().size(11.8).color(pal.text),
                                    )
                                    .truncate(),
                                );
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                if tiny_icon_btn(ui, "×", pal.danger)
                                    .on_hover_text(lang.pick("Delete widget", "Șterge widget"))
                                    .clicked()
                                {
                                    remove_idx = Some(idx);
                                }
                                if idx + 1 < count
                                    && tiny_icon_btn(ui, "↓", pal.muted)
                                        .on_hover_text(lang.pick("Move down", "Mută jos"))
                                        .clicked()
                                {
                                    move_down_idx = Some(idx);
                                }
                                if idx > 0
                                    && tiny_icon_btn(ui, "↑", pal.muted)
                                        .on_hover_text(lang.pick("Move up", "Mută sus"))
                                        .clicked()
                                {
                                    move_up_idx = Some(idx);
                                }
                                if is_editing {
                                    let (dot_rect, dot_resp) =
                                        ui.allocate_exact_size(Vec2::new(14.0, 16.0), Sense::click());
                                    ui.painter().circle_filled(dot_rect.center(), 4.5, accent_col);
                                    ui.painter().circle_stroke(
                                        dot_rect.center(),
                                        4.5,
                                        Stroke::new(1.0_f32, pal.border),
                                    );
                                    if dot_resp
                                        .on_hover_text(lang.pick("Cycle accent color", "Schimbă culoarea"))
                                        .clicked()
                                    {
                                        w.accent = w.accent.next();
                                        dirty = true;
                                    }
                                }
                                let edit_lbl = if is_editing {
                                    lang.pick("Done", "OK")
                                } else {
                                    lang.pick("Edit", "Ed.")
                                };
                                let edit_col = if is_editing { pal.ok } else { pal.muted };
                                if tiny_icon_btn(ui, edit_lbl, edit_col)
                                    .on_hover_text(if is_editing {
                                        lang.pick("Done editing", "Termină editarea")
                                    } else {
                                        lang.pick("Edit widget", "Editează widget")
                                    })
                                    .clicked()
                                {
                                    self.editing_id = if is_editing { None } else { Some(wid) };
                                }
                            });
                        });

                        if !w.collapsed {
                            ui.add_space(4.0);
                            let draft = self.drafts.entry(wid).or_default();
                            let (changed, act) =
                                draw_widget_body(ui, w, draft, is_editing, pal, lang);
                            if changed {
                                dirty = true;
                            }
                            if act.is_some() {
                                action = act;
                            }
                        }
                    });

                    // Left colored accent stripe
                    let r = card_resp.response.rect;
                    ui.painter().rect_filled(
                        Rect::from_min_size(r.min, Vec2::new(3.0, r.height())),
                        CornerRadius {
                            nw: 3,
                            sw: 3,
                            ne: 0,
                            se: 0,
                        },
                        accent_col,
                    );
                }
            });

        if let Some(i) = remove_idx {
            self.remove_at(i);
            dirty = false;
        } else if let Some(i) = move_up_idx {
            self.move_up(i);
            dirty = false;
        } else if let Some(i) = move_down_idx {
            self.move_down(i);
            dirty = false;
        }

        if dirty {
            self.save();
        }

        action
    }
}

fn add_type_chip(ui: &mut Ui, pal: &Palette, dot_col: Color32, label: &str, enabled: bool) -> bool {
    let btn = egui::Button::new(RichText::new(label).size(10.5).color(pal.text))
        .fill(pal.panel)
        .stroke(Stroke::new(1.0_f32, blend(pal.border, dot_col, 0.55)))
        .corner_radius(CornerRadius::same(3))
        .min_size(Vec2::new(0.0, 21.0));
    ui.add_enabled(enabled, btn).clicked()
}

fn collapse_triangle_btn(ui: &mut Ui, collapsed: bool, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(14.0, 16.0), Sense::click());
    let c = rect.center();
    let pts = if collapsed {
        vec![
            Pos2::new(c.x - 2.5, c.y - 4.0),
            Pos2::new(c.x + 3.5, c.y),
            Pos2::new(c.x - 2.5, c.y + 4.0),
        ]
    } else {
        vec![
            Pos2::new(c.x - 4.0, c.y - 2.5),
            Pos2::new(c.x + 4.0, c.y - 2.5),
            Pos2::new(c.x, c.y + 3.5),
        ]
    };
    let fill = if resp.hovered() {
        blend(color, Color32::WHITE, 0.35)
    } else {
        color
    };
    ui.painter()
        .add(egui::Shape::convex_polygon(pts, fill, Stroke::NONE));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn tiny_icon_btn(ui: &mut Ui, text: &str, color: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(10.5).color(color))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(2))
            .min_size(Vec2::new(15.0, 17.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn draw_widget_body(
    ui: &mut Ui,
    widget: &mut CustomWidget,
    draft: &mut DraftInputs,
    editing: bool,
    pal: &Palette,
    lang: Lang,
) -> (bool, Option<PickerAction>) {
    let wid = widget.id;
    let mut dirty = false;
    let mut action: Option<PickerAction> = None;

    match &mut widget.kind {
        WidgetKind::DataTable { rows } => {
            let mut del_row: Option<usize> = None;
            if rows.is_empty() {
                ui.label(
                    RichText::new(lang.pick("No entries yet — add below.", "Nicio intrare — adaugă mai jos."))
                        .size(10.2)
                        .color(pal.muted),
                );
            } else {
                for (i, row) in rows.iter_mut().enumerate() {
                    if editing {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            let avail = (ui.available_width() - 29.0).max(110.0);
                            let kw = (avail * 0.44).floor();
                            let vw = (avail * 0.34).floor();
                            let uw = (avail - kw - vw).max(26.0);
                            if ui
                                .add_sized(
                                    [kw, 20.0],
                                    TextEdit::singleline(&mut row.key)
                                        .id_salt(("dt_k", wid, i))
                                        .font(FontId::proportional(10.8)),
                                )
                                .changed()
                            {
                                dirty = true;
                            }
                            if ui
                                .add_sized(
                                    [vw, 20.0],
                                    TextEdit::singleline(&mut row.value)
                                        .id_salt(("dt_v", wid, i))
                                        .font(FontId::monospace(10.5)),
                                )
                                .changed()
                            {
                                dirty = true;
                            }
                            if ui
                                .add_sized(
                                    [uw, 20.0],
                                    TextEdit::singleline(&mut row.unit)
                                        .id_salt(("dt_u", wid, i))
                                        .hint_text(lang.pick("unit", "u."))
                                        .font(FontId::monospace(10.2)),
                                )
                                .changed()
                            {
                                dirty = true;
                            }
                            if ui
                                .add_sized([20.0, 20.0], egui::Button::new("×"))
                                .clicked()
                            {
                                del_row = Some(i);
                            }
                        });
                    } else {
                        let bg = if i % 2 == 0 {
                            pal.panel
                        } else {
                            blend(pal.panel, pal.panel_alt, 0.55)
                        };
                        Frame {
                            fill: bg,
                            stroke: Stroke::NONE,
                            corner_radius: CornerRadius::same(2),
                            inner_margin: Margin::symmetric(5, 2),
                            ..Default::default()
                        }
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&row.key).size(10.8).color(pal.muted),
                                    )
                                    .truncate(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    if !row.unit.trim().is_empty() {
                                        ui.label(
                                            RichText::new(row.unit.trim())
                                                .monospace()
                                                .size(10.0)
                                                .color(pal.muted),
                                        );
                                    }
                                    ui.label(
                                        RichText::new(&row.value)
                                            .monospace()
                                            .strong()
                                            .size(11.0)
                                            .color(pal.text),
                                    );
                                });
                            });
                        });
                    }
                }
            }
            if let Some(i) = del_row {
                rows.remove(i);
                dirty = true;
            }

            if rows.len() < MAX_ROWS_PER_WIDGET {
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    // 3 inputs + 1 button (20px) + 3 gaps (9px) = avail + 29px
                    let avail = (ui.available_width() - 29.0).max(110.0);
                    let kw = (avail * 0.44).floor();
                    let vw = (avail * 0.34).floor();
                    let uw = (avail - kw - vw).max(26.0);
                    let r1 = ui.add_sized(
                        [kw, 20.0],
                        TextEdit::singleline(&mut draft.data_key)
                            .id_salt(("dt_ak", wid))
                            .hint_text(lang.pick("Label", "Nume"))
                            .font(FontId::proportional(10.5)),
                    );
                    let r2 = ui.add_sized(
                        [vw, 20.0],
                        TextEdit::singleline(&mut draft.data_val)
                            .id_salt(("dt_av", wid))
                            .hint_text(lang.pick("Value", "Val."))
                            .font(FontId::monospace(10.5)),
                    );
                    let r3 = ui.add_sized(
                        [uw, 20.0],
                        TextEdit::singleline(&mut draft.data_unit)
                            .id_salt(("dt_au", wid))
                            .hint_text(lang.pick("Unit", "U.M."))
                            .font(FontId::monospace(10.2)),
                    );
                    let submit_enter = (r1.lost_focus() || r2.lost_focus() || r3.lost_focus())
                        && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let can_add = !draft.data_key.trim().is_empty() && !draft.data_val.trim().is_empty();
                    if ui
                        .add_enabled(can_add, egui::Button::new("+").min_size(Vec2::new(20.0, 20.0)))
                        .clicked()
                        || (submit_enter && can_add)
                    {
                        rows.push(DataRow {
                            key: draft.data_key.trim().to_owned(),
                            value: draft.data_val.trim().to_owned(),
                            unit: draft.data_unit.trim().to_owned(),
                        });
                        draft.data_key.clear();
                        draft.data_val.clear();
                        draft.data_unit.clear();
                        dirty = true;
                    }
                });
            }
        }

        WidgetKind::Notes { text } => {
            let resp = ui.add_sized(
                [ui.available_width(), 58.0],
                TextEdit::multiline(text)
                    .id_salt(("w_notes", wid))
                    .font(FontId::proportional(11.0))
                    .hint_text(lang.pick(
                        "Write observations, custom constants, steps...",
                        "Scrie observații, constante, pași...",
                    )),
            );
            if resp.changed() {
                dirty = true;
            }
        }

        WidgetKind::Reagents { items } => {
            let mut del_item: Option<usize> = None;
            if items.is_empty() {
                ui.label(
                    RichText::new(lang.pick(
                        "Add formulas below (e.g. CuSO4(aq) or Fe(s)).",
                        "Adaugă formule mai jos (ex. CuSO4(aq) sau Fe(s)).",
                    ))
                    .size(10.2)
                    .color(pal.muted),
                );
            } else {
                let row_w = ui.available_width().max(150.0);
                for (i, item) in items.iter().enumerate() {
                    let row_h = if item.label.trim().is_empty() { 26.0 } else { 36.0 };
                    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::hover());
                    let bg = if i % 2 == 0 {
                        pal.panel
                    } else {
                        blend(pal.panel, pal.panel_alt, 0.5)
                    };
                    ui.painter().rect_filled(row_rect, CornerRadius::same(2), bg);

                    let btn_w = 22.0;
                    let btn_h = 19.0;
                    let gap = 3.0;
                    let mut right_edge = row_rect.right() - 3.0;

                    if editing {
                        let del_rect = Rect::from_center_size(
                            Pos2::new(right_edge - 9.0, row_rect.center().y),
                            Vec2::new(18.0, btn_h),
                        );
                        if mini_action_button(ui, del_rect, "×", Some(pal.danger), pal).clicked() {
                            del_item = Some(i);
                        }
                        right_edge = del_rect.left() - gap;
                    }

                    let p_rect = Rect::from_center_size(
                        Pos2::new(right_edge - btn_w * 0.5, row_rect.center().y),
                        Vec2::new(btn_w, btn_h),
                    );
                    let r_rect = Rect::from_center_size(
                        Pos2::new(p_rect.left() - gap - btn_w * 0.5, row_rect.center().y),
                        Vec2::new(btn_w, btn_h),
                    );

                    let text_left = row_rect.left() + 5.0;
                    let text_w = (r_rect.left() - text_left - 4.0).max(20.0);
                    let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                        Pos2::new(text_left, row_rect.top() + 1.0),
                        Pos2::new(r_rect.left() - 2.0, row_rect.bottom() - 1.0),
                    ));

                    let mut top_job = formula_job(&item.formula, 11.6, pal.text);
                    if let Some(m) = item.molarity {
                        top_job.append(
                            &format!("  {m:.2} M"),
                            0.0,
                            TextFormat {
                                font_id: FontId::monospace(9.5),
                                color: pal.accent,
                                valign: Align::Center,
                                ..Default::default()
                            },
                        );
                    }
                    let ph = Phase::from_code(&item.phase);
                    if ph != Phase::Unknown {
                        top_job.append(
                            &format!(" ({})", ph.code()),
                            0.0,
                            TextFormat {
                                font_id: FontId::monospace(9.2),
                                color: pal.muted,
                                valign: Align::Center,
                                ..Default::default()
                            },
                        );
                    }
                    top_job.wrap = TextWrapping::truncate_at_width(text_w);
                    let galley = ui.fonts(|f| f.layout_job(top_job));
                    let top_y = if item.label.trim().is_empty() {
                        row_rect.center().y - galley.size().y * 0.5
                    } else {
                        row_rect.top() + 3.0
                    };
                    clip.galley(Pos2::new(text_left, top_y), galley, pal.text);

                    if !item.label.trim().is_empty() {
                        let mut lbl_job = egui::text::LayoutJob::single_section(
                            item.label.clone(),
                            TextFormat {
                                font_id: FontId::proportional(9.8),
                                color: pal.muted,
                                ..Default::default()
                            },
                        );
                        lbl_job.wrap = TextWrapping::truncate_at_width(text_w);
                        let lg = ui.fonts(|f| f.layout_job(lbl_job));
                        clip.galley(Pos2::new(text_left, row_rect.top() + 19.0), lg, pal.muted);
                    }

                    if mini_action_button(ui, r_rect, "+R", Some(pal.accent), pal)
                        .on_hover_text(lang.pick("Add as reactant", "Adaugă ca reactant"))
                        .clicked()
                    {
                        action = Some(PickerAction::AddReactant {
                            formula: item.formula.clone(),
                            label: if item.label.trim().is_empty() {
                                item.formula.clone()
                            } else {
                                item.label.clone()
                            },
                            substance_id: None,
                            phase: ph,
                            molarity: item.molarity,
                        });
                    }
                    if mini_action_button(ui, p_rect, "+P", None, pal)
                        .on_hover_text(lang.pick("Add as product", "Adaugă ca produs"))
                        .clicked()
                    {
                        action = Some(PickerAction::AddProduct {
                            formula: item.formula.clone(),
                            phase: ph,
                        });
                    }
                }
            }

            if let Some(i) = del_item {
                items.remove(i);
                dirty = true;
            }

            if items.len() < MAX_ROWS_PER_WIDGET {
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    // 3 inputs + 1 button (20px) + 3 gaps (9px) = avail + 29px
                    let avail = (ui.available_width() - 29.0).max(110.0);
                    let fw = (avail * 0.48).floor();
                    let mw = (avail * 0.20).floor();
                    let lw = (avail - fw - mw).max(28.0);
                    let r1 = ui.add_sized(
                        [fw, 20.0],
                        TextEdit::singleline(&mut draft.reagent_spec)
                            .id_salt(("rg_f", wid))
                            .hint_text("CuSO4(aq)")
                            .font(FontId::monospace(10.5)),
                    );
                    let r2 = ui.add_sized(
                        [mw, 20.0],
                        TextEdit::singleline(&mut draft.reagent_molarity)
                            .id_salt(("rg_m", wid))
                            .hint_text("M")
                            .font(FontId::monospace(10.2)),
                    );
                    let r3 = ui.add_sized(
                        [lw, 20.0],
                        TextEdit::singleline(&mut draft.reagent_label)
                            .id_salt(("rg_l", wid))
                            .hint_text(lang.pick("Note", "Notă"))
                            .font(FontId::proportional(10.2)),
                    );
                    let enter = (r1.lost_focus() || r2.lost_focus() || r3.lost_focus())
                        && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let parsed = parse_reagent_spec(
                        &draft.reagent_spec,
                        &draft.reagent_molarity,
                        &draft.reagent_label,
                    );
                    let ok = parsed.is_some();
                    if ui
                        .add_enabled(ok, egui::Button::new("+").min_size(Vec2::new(20.0, 20.0)))
                        .clicked()
                        || (enter && ok)
                    {
                        if let Some(entry) = parsed {
                            items.push(entry);
                            draft.reagent_spec.clear();
                            draft.reagent_molarity.clear();
                            draft.reagent_label.clear();
                            dirty = true;
                        }
                    }
                });
            }
        }

        WidgetKind::Checklist { items } => {
            let done_cnt = items.iter().filter(|c| c.done).count();
            if !items.is_empty() {
                ui.horizontal(|ui| {
                    badge(
                        ui,
                        &format!("{done_cnt} / {}", items.len()),
                        if done_cnt == items.len() { pal.ok } else { pal.muted },
                        pal.panel_alt,
                    );
                });
                ui.add_space(2.0);
            }
            let mut del_idx: Option<usize> = None;
            for (i, item) in items.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui.checkbox(&mut item.done, "").changed() {
                        dirty = true;
                    }
                    if editing {
                        let w = (ui.available_width() - 26.0).max(70.0);
                        if ui
                            .add_sized(
                                [w, 20.0],
                                TextEdit::singleline(&mut item.text)
                                    .id_salt(("ck_t", wid, i))
                                    .font(FontId::proportional(10.8)),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        if ui.add_sized([20.0, 20.0], egui::Button::new("×")).clicked() {
                            del_idx = Some(i);
                        }
                    } else {
                        let mut rt = RichText::new(&item.text)
                            .size(11.0)
                            .color(if item.done { pal.muted } else { pal.text });
                        if item.done {
                            rt = rt.strikethrough();
                        }
                        ui.label(rt);
                    }
                });
            }
            if let Some(i) = del_idx {
                items.remove(i);
                dirty = true;
            }
            if items.len() < MAX_ROWS_PER_WIDGET {
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    let w = (ui.available_width() - 23.0).max(80.0);
                    let resp = ui.add_sized(
                        [w, 20.0],
                        TextEdit::singleline(&mut draft.check_text)
                            .id_salt(("ck_add", wid))
                            .hint_text(lang.pick("Add step...", "Adaugă pas..."))
                            .font(FontId::proportional(10.5)),
                    );
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let ok = !draft.check_text.trim().is_empty();
                    if ui
                        .add_enabled(ok, egui::Button::new("+").min_size(Vec2::new(20.0, 20.0)))
                        .clicked()
                        || (enter && ok)
                    {
                        items.push(CheckItem {
                            text: draft.check_text.trim().to_owned(),
                            done: false,
                        });
                        draft.check_text.clear();
                        dirty = true;
                    }
                });
            }
        }

        WidgetKind::PinnedRxn {
            equation,
            note,
            temp_c,
            pressure_atm,
            yield_pct,
            dh_kj_mol,
        } => {
            if editing {
                ui.label(
                    RichText::new(lang.pick("Equation", "Ecuație"))
                        .size(9.8)
                        .color(pal.muted),
                );
                if ui
                    .add_sized(
                        [ui.available_width(), 20.0],
                        TextEdit::singleline(equation)
                            .id_salt(("pr_eq", wid))
                            .hint_text("2 H2(g) + O2(g) -> 2 H2O(l)")
                            .font(FontId::monospace(10.5)),
                    )
                    .changed()
                {
                    dirty = true;
                }
                ui.add_space(2.0);
                ui.label(
                    RichText::new(lang.pick("Note", "Notă"))
                        .size(9.8)
                        .color(pal.muted),
                );
                if ui
                    .add_sized(
                        [ui.available_width(), 20.0],
                        TextEdit::singleline(note)
                            .id_salt(("pr_nt", wid))
                            .hint_text(lang.pick("Optional note...", "Notă opțională..."))
                            .font(FontId::proportional(10.5)),
                    )
                    .changed()
                {
                    dirty = true;
                }
            } else {
                Frame {
                    fill: pal.panel,
                    stroke: Stroke::new(1.0_f32, pal.border),
                    corner_radius: CornerRadius::same(2),
                    inner_margin: Margin::symmetric(6, 4),
                    ..Default::default()
                }
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let eq_disp = if equation.trim().is_empty() {
                        lang.pick("(empty equation — click Edit)", "(ecuație goală — click Ed.)")
                    } else {
                        equation.as_str()
                    };
                    ui.label(RichText::new(eq_disp).monospace().size(10.8).color(pal.text));
                });

                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                    if let Some(t) = temp_c {
                        badge(ui, &format!("{t:.1} °C"), pal.muted, pal.panel_alt);
                    }
                    if let Some(p) = pressure_atm {
                        badge(ui, &format!("{p:.2} atm"), pal.muted, pal.panel_alt);
                    }
                    if let Some(y) = yield_pct {
                        if (*y - 100.0).abs() > 0.05 {
                            badge(ui, &format!("{y:.0}%"), pal.muted, pal.panel_alt);
                        }
                    }
                    if let Some(dh) = dh_kj_mol {
                        let col = if *dh < -0.05 { pal.exo } else { pal.endo };
                        badge(
                            ui,
                            &format!("ΔH° {dh:+.1} kJ"),
                            col,
                            blend(pal.panel, col, 0.14),
                        );
                    }
                });

                if !note.trim().is_empty() {
                    ui.add_space(2.0);
                    ui.label(RichText::new(note.trim()).size(10.4).color(pal.muted));
                }

                if !equation.trim().is_empty() {
                    ui.add_space(4.0);
                    let load_btn = egui::Button::new(
                        RichText::new(lang.pick("Load into Calculator", "Încarcă în Calculator"))
                            .size(10.6)
                            .color(pal.accent),
                    )
                    .fill(pal.accent_soft)
                    .stroke(Stroke::new(1.0_f32, pal.accent))
                    .corner_radius(CornerRadius::same(3))
                    .min_size(Vec2::new(ui.available_width(), 22.0));
                    if ui.add(load_btn).clicked() {
                        action = Some(PickerAction::LoadCustomEquation {
                            equation: equation.trim().to_owned(),
                            temp_c: *temp_c,
                            pressure_atm: *pressure_atm,
                            yield_pct: *yield_pct,
                        });
                    }
                }
            }
        }
    }

    (dirty, action)
}

/// Parses a compact user reagent input like `"CuSO4(aq)"`, `"2.0 M HCl(aq)"`,
/// or `"Fe(s)"` into a validated `ReagentEntry`.
pub fn parse_reagent_spec(
    raw_spec: &str,
    raw_molarity: &str,
    raw_label: &str,
) -> Option<ReagentEntry> {
    let mut spec = raw_spec.trim();
    if spec.is_empty() {
        return None;
    }

    // Optional inline leading molarity like "2.0 M HCl(aq)" or "0.5M NaOH"
    let mut molarity = raw_molarity
        .trim()
        .trim_end_matches(['M', 'm'])
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|m| m.is_finite() && *m > 0.0 && *m <= 50.0);

    if molarity.is_none() {
        let mut parts = spec.splitn(2, char::is_whitespace);
        if let (Some(first), Some(rest)) = (parts.next(), parts.next()) {
            let rest_trim = rest.trim();
            if let Some(num_str) = first.strip_suffix('M').or_else(|| first.strip_suffix('m')) {
                if let Ok(m) = num_str.parse::<f64>() {
                    if m.is_finite() && m > 0.0 && m <= 50.0 && !rest_trim.is_empty() {
                        molarity = Some(m);
                        spec = rest_trim;
                    }
                }
            } else if let Ok(m) = first.parse::<f64>() {
                if let Some(after_m) = rest_trim
                    .strip_prefix("M ")
                    .or_else(|| rest_trim.strip_prefix("m "))
                {
                    if m.is_finite() && m > 0.0 && m <= 50.0 && !after_m.trim().is_empty() {
                        molarity = Some(m);
                        spec = after_m.trim();
                    }
                }
            }
        }
    }

    let parsed = engine::parse_formula(spec).ok()?;
    let phase = parsed
        .phase
        .unwrap_or_else(|| if molarity.is_some() { Phase::Aqueous } else { Phase::Unknown });

    Some(ReagentEntry {
        formula: parsed.canonical,
        label: raw_label.trim().to_owned(),
        phase: phase.code().to_owned(),
        molarity,
    })
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::ffi::OsString;
    use std::fs;
    use std::path::PathBuf;

    use super::PersistedBoard;

    fn env_non_empty(key: &str) -> Option<OsString> {
        std::env::var_os(key).filter(|v| !v.is_empty())
    }

    fn widgets_path() -> PathBuf {
        #[cfg(target_os = "macos")]
        let base = env_non_empty("HOME")
            .map(|h| PathBuf::from(h).join("Library/Application Support/chimsim"))
            .unwrap_or_else(|| PathBuf::from(".chimsim"));
        #[cfg(target_os = "windows")]
        let base = env_non_empty("APPDATA")
            .or_else(|| env_non_empty("LOCALAPPDATA"))
            .map(|p| PathBuf::from(p).join("chimsim"))
            .unwrap_or_else(|| PathBuf::from(".chimsim"));
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let base = env_non_empty("XDG_DATA_HOME")
            .map(|x| PathBuf::from(x).join("chimsim"))
            .or_else(|| env_non_empty("HOME").map(|h| PathBuf::from(h).join(".local/share/chimsim")))
            .unwrap_or_else(|| PathBuf::from(".chimsim"));

        base.join("custom_widgets.json")
    }

    pub(super) fn load() -> Option<PersistedBoard> {
        let raw = fs::read_to_string(widgets_path()).ok()?;
        serde_json::from_str(&raw).ok()
    }

    pub(super) fn save(board: &PersistedBoard) {
        #[cfg(test)]
        {
            let _ = board;
            return;
        }
        #[cfg(not(test))]
        {
            use std::fs::File;
            use std::io::BufWriter;

            let path = widgets_path();
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let tmp = path.with_extension("json.part");
            let ok = File::create(&tmp)
                .and_then(|f| {
                    let w = BufWriter::new(f);
                    serde_json::to_writer(w, board)
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
                })
                .is_ok();
            if ok {
                let _ = fs::rename(&tmp, &path);
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    use super::PersistedBoard;

    const STORAGE_KEY: &str = "chimsim_custom_widgets_v1";

    pub(super) fn load() -> Option<PersistedBoard> {
        let st = web_sys::window()?.local_storage().ok()??;
        let raw = st.get_item(STORAGE_KEY).ok()??;
        serde_json::from_str(&raw).ok()
    }

    pub(super) fn save(board: &PersistedBoard) {
        if let Some(st) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
            if let Ok(raw) = serde_json::to_string(board) {
                let _ = st.set_item(STORAGE_KEY, &raw);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_board_roundtrips_all_five_widget_kinds() {
        let board = PersistedBoard {
            next_id: 10,
            widgets: vec![
                CustomWidget {
                    id: 1,
                    title: "Constants".to_owned(),
                    accent: WidgetAccent::Blue,
                    collapsed: false,
                    kind: WidgetKind::DataTable {
                        rows: vec![DataRow {
                            key: "Ksp(AgCl)".to_owned(),
                            value: "1.8e-10".to_owned(),
                            unit: String::new(),
                        }],
                    },
                },
                CustomWidget {
                    id: 2,
                    title: "Notes".to_owned(),
                    accent: WidgetAccent::Amber,
                    collapsed: true,
                    kind: WidgetKind::Notes {
                        text: "Titrate slowly".to_owned(),
                    },
                },
                CustomWidget {
                    id: 3,
                    title: "Shelf".to_owned(),
                    accent: WidgetAccent::Teal,
                    collapsed: false,
                    kind: WidgetKind::Reagents {
                        items: vec![ReagentEntry {
                            formula: "NaOH".to_owned(),
                            label: "Titrant".to_owned(),
                            phase: "aq".to_owned(),
                            molarity: Some(0.5),
                        }],
                    },
                },
                CustomWidget {
                    id: 4,
                    title: "Steps".to_owned(),
                    accent: WidgetAccent::Green,
                    collapsed: false,
                    kind: WidgetKind::Checklist {
                        items: vec![CheckItem {
                            text: "Rinse burette".to_owned(),
                            done: true,
                        }],
                    },
                },
                CustomWidget {
                    id: 5,
                    title: "Pin".to_owned(),
                    accent: WidgetAccent::Purple,
                    collapsed: false,
                    kind: WidgetKind::PinnedRxn {
                        equation: "2 H2(g) + O2(g) -> 2 H2O(l)".to_owned(),
                        note: "Exothermic".to_owned(),
                        temp_c: Some(25.0),
                        pressure_atm: Some(1.0),
                        yield_pct: Some(95.0),
                        dh_kj_mol: Some(-571.6),
                    },
                },
            ],
        };

        let json = serde_json::to_string(&board).expect("serialize");
        let back: PersistedBoard = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.widgets, board.widgets);
        assert!(serde_json::from_str::<PersistedBoard>("{not json").is_err());
    }

    #[test]
    fn parse_reagent_spec_handles_inline_molarity_and_phases() {
        let a = parse_reagent_spec("2.0 M HCl(aq)", "", "Acid").expect("parse");
        assert_eq!(a.formula, "HCl");
        assert_eq!(a.phase, "aq");
        assert_eq!(a.molarity, Some(2.0));
        assert_eq!(a.label, "Acid");

        let b = parse_reagent_spec("CuSO4(aq)", "0.25", "").expect("parse");
        assert_eq!(b.formula, "CuSO4");
        assert_eq!(b.phase, "aq");
        assert_eq!(b.molarity, Some(0.25));

        let c = parse_reagent_spec("Fe(s)", "", "").expect("parse");
        assert_eq!(c.formula, "Fe");
        assert_eq!(c.phase, "s");
        assert_eq!(c.molarity, None);

        assert!(parse_reagent_spec("", "", "").is_none());
        assert!(parse_reagent_spec("not_a_formula!!!", "", "").is_none());
    }

    #[test]
    fn reorder_and_pin_active_behave_cleanly() {
        let mut st = WidgetBoardState::starter();
        let initial_len = st.widgets.len();
        assert!(!st.move_up(0));
        assert!(st.move_down(0));
        assert_eq!(st.widgets[0].id, 2);
        assert_eq!(st.widgets[1].id, 1);

        let snap = ActiveReactionSnapshot {
            title: "Test Rxn".to_owned(),
            equation: "HCl(aq) + NaOH(aq) -> NaCl(aq) + H2O(l)".to_owned(),
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            dh_kj_mol: Some(-55.8),
        };
        let pid = st.pin_active(&snap).expect("pin");
        assert_eq!(st.widgets.len(), initial_len + 1);
        assert_eq!(st.widgets.last().unwrap().id, pid);
    }
}
