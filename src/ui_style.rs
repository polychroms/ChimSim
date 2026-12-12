use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Margin, Pos2, Rect, Response, RichText, Sense, Shadow, Stroke, StrokeKind, TextFormat,
    Ui, Vec2, Visuals,
};
use egui::text::LayoutJob;

use crate::elements::{self, ElementCategory};
use crate::engine::ElementFraction;
use crate::i18n::Lang;
use crate::types::{Phase, SubstanceCategory};

#[derive(Debug, Clone)]
pub enum PickerAction {
    AddReactant {
        formula: String,
        label: String,
        substance_id: Option<String>,
        phase: Phase,
        molarity: Option<f64>,
    },
    AddProduct {
        formula: String,
        phase: Phase,
    },
    SendToPrep {
        formula: String,
        molarity: Option<f64>,
    },
    SendToAnalyzer {
        formula: String,
    },
    FilterReactions {
        formula: String,
    },
    InsertSymbol(String),
    LoadCustomEquation {
        equation: String,
        temp_c: Option<f64>,
        pressure_atm: Option<f64>,
        yield_pct: Option<f64>,
    },
    OpenCommunity,
    OpenCreator,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub panel: Color32,
    pub panel_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub exo: Color32,
    pub endo: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub danger: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            dark: true,
            bg: Color32::from_rgb(0x11, 0x14, 0x18),
            panel: Color32::from_rgb(0x17, 0x1c, 0x22),
            panel_alt: Color32::from_rgb(0x1f, 0x26, 0x2f),
            border: Color32::from_rgb(0x2c, 0x35, 0x40),
            text: Color32::from_rgb(0xe6, 0xed, 0xf3),
            muted: Color32::from_rgb(0x8b, 0x98, 0xa8),
            accent: Color32::from_rgb(0x3b, 0x9e, 0xff),
            accent_soft: Color32::from_rgb(0x1b, 0x31, 0x49),
            exo: Color32::from_rgb(0xe8, 0x6a, 0x42),
            endo: Color32::from_rgb(0x3b, 0xa4, 0xe8),
            ok: Color32::from_rgb(0x3f, 0xb9, 0x50),
            warn: Color32::from_rgb(0xd9, 0x9b, 0x26),
            danger: Color32::from_rgb(0xf0, 0x5a, 0x5a),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            bg: Color32::from_rgb(0xf3, 0xf5, 0xf8),
            panel: Color32::from_rgb(0xff, 0xff, 0xff),
            panel_alt: Color32::from_rgb(0xe9, 0xed, 0xf2),
            border: Color32::from_rgb(0xcd, 0xd5, 0xdf),
            text: Color32::from_rgb(0x15, 0x1b, 0x23),
            muted: Color32::from_rgb(0x52, 0x60, 0x71),
            accent: Color32::from_rgb(0x16, 0x68, 0xdc),
            accent_soft: Color32::from_rgb(0xdc, 0xea, 0xfc),
            exo: Color32::from_rgb(0xc8, 0x4a, 0x22),
            endo: Color32::from_rgb(0x14, 0x72, 0xb5),
            ok: Color32::from_rgb(0x1a, 0x7f, 0x37),
            warn: Color32::from_rgb(0x9a, 0x67, 0x00),
            danger: Color32::from_rgb(0xcf, 0x22, 0x2e),
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        let mut v = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        let r3 = CornerRadius::same(3);
        let hover_bg = blend(self.panel_alt, self.accent, if self.dark { 0.16 } else { 0.12 });
        let border_stroke = Stroke::new(1.0_f32, self.border);
        let accent_stroke = Stroke::new(1.0_f32, self.accent);
        let text_stroke = Stroke::new(1.0_f32, self.text);

        v.dark_mode = self.dark;
        v.override_text_color = Some(self.text);
        v.panel_fill = self.bg;
        v.window_fill = self.panel;
        v.window_stroke = border_stroke;
        v.window_corner_radius = CornerRadius::same(4);
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;
        v.menu_corner_radius = r3;
        v.extreme_bg_color = if self.dark {
            Color32::from_rgb(0x0d, 0x10, 0x14)
        } else {
            self.panel
        };
        v.faint_bg_color = self.panel_alt;
        v.code_bg_color = self.panel_alt;
        v.hyperlink_color = self.accent;
        v.warn_fg_color = self.warn;
        v.error_fg_color = self.danger;
        v.selection.bg_fill = self.accent_soft;
        v.selection.stroke = accent_stroke;
        v.striped = false;

        v.widgets.noninteractive.bg_fill = self.panel;
        v.widgets.noninteractive.weak_bg_fill = self.panel;
        v.widgets.noninteractive.bg_stroke = border_stroke;
        v.widgets.noninteractive.fg_stroke = text_stroke;
        v.widgets.noninteractive.corner_radius = r3;
        v.widgets.noninteractive.expansion = 0.0;

        v.widgets.inactive.bg_fill = self.panel_alt;
        v.widgets.inactive.weak_bg_fill = self.panel_alt;
        v.widgets.inactive.bg_stroke = border_stroke;
        v.widgets.inactive.fg_stroke = text_stroke;
        v.widgets.inactive.corner_radius = r3;
        v.widgets.inactive.expansion = 0.0;

        v.widgets.hovered.bg_fill = hover_bg;
        v.widgets.hovered.weak_bg_fill = hover_bg;
        v.widgets.hovered.bg_stroke = accent_stroke;
        v.widgets.hovered.fg_stroke = text_stroke;
        v.widgets.hovered.corner_radius = r3;
        v.widgets.hovered.expansion = 0.0;

        v.widgets.active.bg_fill = self.accent_soft;
        v.widgets.active.weak_bg_fill = self.accent_soft;
        v.widgets.active.bg_stroke = accent_stroke;
        v.widgets.active.fg_stroke = text_stroke;
        v.widgets.active.corner_radius = r3;
        v.widgets.active.expansion = 0.0;

        v.widgets.open.bg_fill = self.panel_alt;
        v.widgets.open.weak_bg_fill = self.panel_alt;
        v.widgets.open.bg_stroke = accent_stroke;
        v.widgets.open.fg_stroke = text_stroke;
        v.widgets.open.corner_radius = r3;
        v.widgets.open.expansion = 0.0;

        style.visuals = v;
        style.spacing.item_spacing = Vec2::new(6.0, 5.0);
        style.spacing.button_padding = Vec2::new(8.0, 3.5);
        style.spacing.interact_size.y = 24.0;
        style.spacing.window_margin = Margin::same(10);
        style.spacing.combo_height = 280.0;
        style.spacing.scroll.bar_width = 8.0;
        ctx.set_style(style);
    }

    pub fn element_color(&self, cat: ElementCategory) -> Color32 {
        if self.dark {
            match cat {
                ElementCategory::AlkaliMetal => Color32::from_rgb(0xd9, 0x5f, 0x52),
                ElementCategory::AlkalineEarth => Color32::from_rgb(0xd9, 0x8f, 0x36),
                ElementCategory::TransitionMetal => Color32::from_rgb(0x4b, 0x8d, 0xc8),
                ElementCategory::PostTransition => Color32::from_rgb(0x49, 0xa8, 0x9a),
                ElementCategory::Metalloid => Color32::from_rgb(0x7c, 0xb3, 0x42),
                ElementCategory::ReactiveNonmetal => Color32::from_rgb(0x3f, 0xb9, 0x6b),
                ElementCategory::Halogen => Color32::from_rgb(0x36, 0xb2, 0xc9),
                ElementCategory::NobleGas => Color32::from_rgb(0x8e, 0x75, 0xd6),
                ElementCategory::Lanthanide => Color32::from_rgb(0xc4, 0x6d, 0xa8),
                ElementCategory::Actinide => Color32::from_rgb(0xb8, 0x7c, 0x56),
            }
        } else {
            match cat {
                ElementCategory::AlkaliMetal => Color32::from_rgb(0xc2, 0x3b, 0x2e),
                ElementCategory::AlkalineEarth => Color32::from_rgb(0xbd, 0x6d, 0x11),
                ElementCategory::TransitionMetal => Color32::from_rgb(0x28, 0x66, 0xa3),
                ElementCategory::PostTransition => Color32::from_rgb(0x1f, 0x7d, 0x70),
                ElementCategory::Metalloid => Color32::from_rgb(0x52, 0x85, 0x1e),
                ElementCategory::ReactiveNonmetal => Color32::from_rgb(0x1e, 0x85, 0x45),
                ElementCategory::Halogen => Color32::from_rgb(0x11, 0x7f, 0x96),
                ElementCategory::NobleGas => Color32::from_rgb(0x64, 0x4a, 0xb0),
                ElementCategory::Lanthanide => Color32::from_rgb(0x9e, 0x42, 0x82),
                ElementCategory::Actinide => Color32::from_rgb(0x8f, 0x55, 0x32),
            }
        }
    }

    pub fn category_color(&self, cat: SubstanceCategory) -> Color32 {
        if self.dark {
            match cat {
                SubstanceCategory::Allotrope => Color32::from_rgb(0x7d, 0x96, 0xb0),
                SubstanceCategory::Acid => Color32::from_rgb(0xe5, 0x63, 0x53),
                SubstanceCategory::Base => Color32::from_rgb(0x3b, 0x9e, 0xff),
                SubstanceCategory::Oxide => Color32::from_rgb(0xd9, 0x8c, 0x3b),
                SubstanceCategory::Salt => Color32::from_rgb(0x45, 0xad, 0x9d),
                SubstanceCategory::Hydrate => Color32::from_rgb(0x38, 0xb6, 0xcf),
                SubstanceCategory::Organic => Color32::from_rgb(0x57, 0xb8, 0x64),
                SubstanceCategory::Solution => Color32::from_rgb(0x5a, 0x8d, 0xe8),
                SubstanceCategory::Buffer => Color32::from_rgb(0x8a, 0x78, 0xd8),
                SubstanceCategory::Indicator => Color32::from_rgb(0xd1, 0x69, 0xab),
                SubstanceCategory::Ion => Color32::from_rgb(0xcf, 0xad, 0x3c),
                SubstanceCategory::Complex => Color32::from_rgb(0xb5, 0x82, 0x5c),
            }
        } else {
            match cat {
                SubstanceCategory::Allotrope => Color32::from_rgb(0x4f, 0x65, 0x7d),
                SubstanceCategory::Acid => Color32::from_rgb(0xc2, 0x36, 0x27),
                SubstanceCategory::Base => Color32::from_rgb(0x16, 0x68, 0xdc),
                SubstanceCategory::Oxide => Color32::from_rgb(0xb5, 0x65, 0x14),
                SubstanceCategory::Salt => Color32::from_rgb(0x1a, 0x7d, 0x6e),
                SubstanceCategory::Hydrate => Color32::from_rgb(0x0f, 0x7e, 0x96),
                SubstanceCategory::Organic => Color32::from_rgb(0x23, 0x80, 0x34),
                SubstanceCategory::Solution => Color32::from_rgb(0x2d, 0x5e, 0xb8),
                SubstanceCategory::Buffer => Color32::from_rgb(0x5f, 0x4b, 0xad),
                SubstanceCategory::Indicator => Color32::from_rgb(0xa3, 0x39, 0x7d),
                SubstanceCategory::Ion => Color32::from_rgb(0x94, 0x73, 0x0a),
                SubstanceCategory::Complex => Color32::from_rgb(0x87, 0x56, 0x33),
            }
        }
    }
}

pub fn install_fonts(ctx: &egui::Context) {
    // Embedded subsets of Noto Sans & Noto Sans Math (SIL OFL 1.1) for Latin, Romanian diacritics, Greek, and reaction arrows.
    const EMBEDDED_FONT: &[u8] = include_bytes!("../assets/noto-chem.ttf");
    const EMBEDDED_ARROWS: &[u8] = include_bytes!("../assets/noto-arrows.ttf");

    let mut defs = FontDefinitions::default();
    for (key, bytes) in [("noto_chem", EMBEDDED_FONT), ("noto_arrows", EMBEDDED_ARROWS)] {
        defs.font_data
            .insert(key.to_owned(), Arc::new(FontData::from_static(bytes)));
        defs.families
            .entry(FontFamily::Proportional)
            .or_default()
            .push(key.to_owned());
        defs.families
            .entry(FontFamily::Monospace)
            .or_default()
            .push(key.to_owned());
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        const SANS_CANDIDATES: &[&str] = &[
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/Library/Fonts/Arial.ttf",
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "C:\\Windows\\Fonts\\arial.ttf",
        ];
        const MATH_CANDIDATES: &[&str] = &[
            "/usr/share/fonts/noto/NotoSansMath-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSansMath-Regular.ttf",
            "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf",
            "C:\\Windows\\Fonts\\seguisym.ttf",
        ];

        for (key, list) in [
            ("unicode_fallback", SANS_CANDIDATES),
            ("math_fallback", MATH_CANDIDATES),
        ] {
            for path in list {
                if let Ok(bytes) = std::fs::read(path) {
                    defs.font_data
                        .insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
                    defs.families
                        .entry(FontFamily::Proportional)
                        .or_default()
                        .push(key.to_owned());
                    defs.families
                        .entry(FontFamily::Monospace)
                        .or_default()
                        .push(key.to_owned());
                    break;
                }
            }
        }
    }

    ctx.set_fonts(defs);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScriptKind {
    Base,
    Sub,
    Sup,
}

fn push_script(
    job: &mut LayoutJob,
    buf: &mut String,
    active: &mut ScriptKind,
    kind: ScriptKind,
    ch: char,
    size: f32,
    color: Color32,
) {
    if !buf.is_empty() && *active != kind {
        flush_script(job, buf, *active, size, color);
    }
    *active = kind;
    buf.push(ch);
}

fn flush_script(job: &mut LayoutJob, buf: &mut String, kind: ScriptKind, size: f32, color: Color32) {
    if buf.is_empty() {
        return;
    }
    let fmt = match kind {
        ScriptKind::Base => TextFormat {
            font_id: FontId::proportional(size),
            color,
            valign: Align::Center,
            ..Default::default()
        },
        ScriptKind::Sub => TextFormat {
            font_id: FontId::proportional((size * 0.72).max(7.0)),
            color,
            valign: Align::BOTTOM,
            ..Default::default()
        },
        ScriptKind::Sup => TextFormat {
            font_id: FontId::proportional((size * 0.72).max(7.0)),
            color,
            valign: Align::TOP,
            ..Default::default()
        },
    };
    job.append(buf, 0.0, fmt);
    buf.clear();
}

fn remainder_is_trailing_charge(rest: &[char]) -> bool {
    let mut i = 0;
    while i < rest.len() && matches!(rest[i], '+' | '-' | '\u{2212}') {
        i += 1;
    }
    let tail = &rest[i..];
    if tail.is_empty() || tail[0].is_whitespace() {
        return true;
    }
    // Allow trailing phase suffix such as (aq), (s), (l), (g).
    if tail[0] == '(' {
        let s: String = tail.iter().collect();
        return matches!(s.as_str(), "(aq)" | "(s)" | "(l)" | "(g)" | "(?)");
    }
    false
}

fn decode_unicode_sub(ch: char) -> Option<char> {
    match ch {
        '\u{2080}'..='\u{2089}' => Some((b'0' + (ch as u32 - 0x2080) as u8) as char),
        _ => None,
    }
}

fn decode_unicode_sup(ch: char) -> Option<char> {
    match ch {
        '\u{2070}' => Some('0'),
        '\u{00B9}' => Some('1'),
        '\u{00B2}' => Some('2'),
        '\u{00B3}' => Some('3'),
        '\u{2074}'..='\u{2079}' => Some((b'0' + (ch as u32 - 0x2070) as u8) as char),
        '\u{207A}' => Some('+'),
        '\u{207B}' => Some('-'),
        _ => None,
    }
}

pub fn formula_job(formula: &str, size: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let chars: Vec<char> = formula.chars().collect();
    let mut buf = String::with_capacity(formula.len());
    let mut active = ScriptKind::Base;
    let mut prev_allows_sub = false;
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '^' {
            i += 1;
            if i < chars.len() && chars[i] == '{' {
                i += 1;
                while i < chars.len() && chars[i] != '}' {
                    let c = if chars[i] == '\u{2212}' { '-' } else { chars[i] };
                    push_script(&mut job, &mut buf, &mut active, ScriptKind::Sup, c, size, color);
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
                    push_script(&mut job, &mut buf, &mut active, ScriptKind::Sup, c, size, color);
                    i += 1;
                }
            }
            prev_allows_sub = false;
            continue;
        }

        if let Some(d) = decode_unicode_sub(ch) {
            push_script(&mut job, &mut buf, &mut active, ScriptKind::Sub, d, size, color);
            prev_allows_sub = true;
            i += 1;
            continue;
        }

        if let Some(s) = decode_unicode_sup(ch) {
            push_script(&mut job, &mut buf, &mut active, ScriptKind::Sup, s, size, color);
            prev_allows_sub = false;
            i += 1;
            continue;
        }

        if matches!(ch, '.' | '\u{00B7}' | '*') {
            push_script(
                &mut job,
                &mut buf,
                &mut active,
                ScriptKind::Base,
                '\u{00B7}',
                size,
                color,
            );
            prev_allows_sub = false;
            i += 1;
            continue;
        }

        if ch.is_ascii_digit() {
            let kind = if prev_allows_sub {
                ScriptKind::Sub
            } else {
                ScriptKind::Base
            };
            push_script(&mut job, &mut buf, &mut active, kind, ch, size, color);
            i += 1;
            continue;
        }

        if matches!(ch, '+' | '-' | '\u{2212}')
            && prev_allows_sub
            && remainder_is_trailing_charge(&chars[i..])
        {
            let c = if ch == '\u{2212}' { '-' } else { ch };
            push_script(&mut job, &mut buf, &mut active, ScriptKind::Sup, c, size, color);
            i += 1;
            continue;
        }

        push_script(&mut job, &mut buf, &mut active, ScriptKind::Base, ch, size, color);
        prev_allows_sub = ch.is_alphabetic() || matches!(ch, ')' | ']' | '}');
        i += 1;
    }

    flush_script(&mut job, &mut buf, active, size, color);
    job
}

fn mass_segment_color(symbol: &str, index: usize, prev: Option<Color32>, pal: &Palette) -> Color32 {
    let dark_swatches = [
        Color32::from_rgb(0x4b, 0x8d, 0xc8),
        Color32::from_rgb(0xd9, 0x64, 0x52),
        Color32::from_rgb(0x45, 0xad, 0x8c),
        Color32::from_rgb(0xd4, 0x9b, 0x35),
        Color32::from_rgb(0x8e, 0x75, 0xd6),
        Color32::from_rgb(0xc4, 0x6d, 0xa8),
        Color32::from_rgb(0x39, 0xb0, 0xc7),
        Color32::from_rgb(0x80, 0xb3, 0x47),
    ];
    let light_swatches = [
        Color32::from_rgb(0x28, 0x6a, 0xab),
        Color32::from_rgb(0xc2, 0x42, 0x30),
        Color32::from_rgb(0x1f, 0x82, 0x66),
        Color32::from_rgb(0xb8, 0x79, 0x14),
        Color32::from_rgb(0x66, 0x4d, 0xb0),
        Color32::from_rgb(0x9e, 0x44, 0x82),
        Color32::from_rgb(0x13, 0x7f, 0x96),
        Color32::from_rgb(0x52, 0x85, 0x20),
    ];
    let swatches = if pal.dark {
        &dark_swatches
    } else {
        &light_swatches
    };

    let candidate = match symbol {
        "C" => {
            if pal.dark {
                Color32::from_rgb(0x63, 0x73, 0x84)
            } else {
                Color32::from_rgb(0x42, 0x4f, 0x5c)
            }
        }
        "H" => swatches[6],
        "O" => swatches[1],
        "N" => swatches[0],
        "S" => swatches[3],
        "P" => {
            if pal.dark {
                Color32::from_rgb(0xd9, 0x7c, 0x38)
            } else {
                Color32::from_rgb(0xb8, 0x5c, 0x18)
            }
        }
        "Cl" | "F" => swatches[2],
        _ => elements::by_symbol(symbol)
            .map(|el| pal.element_color(el.category))
            .unwrap_or(swatches[index % swatches.len()]),
    };

    if prev == Some(candidate) {
        for offset in 0..swatches.len() {
            let alt = swatches[(index + offset) % swatches.len()];
            if prev != Some(alt) {
                return alt;
            }
        }
    }
    candidate
}

pub fn draw_mass_bar(ui: &mut Ui, fractions: &[ElementFraction], pal: &Palette, height: f32, lang: Lang) {
    if fractions.is_empty() {
        ui.label(
            RichText::new(lang.pick(
                "No elemental composition data",
                "Fără date de compoziție elementală",
            ))
            .size(11.0)
            .color(pal.muted),
        );
        return;
    }

    let total: f64 = fractions.iter().map(|f| f.percent.max(0.0)).sum();
    if total <= 0.0 {
        ui.label(
            RichText::new(lang.pick(
                "Mass composition unavailable",
                "Compoziția masică este indisponibilă",
            ))
            .size(11.0)
            .color(pal.muted),
        );
        return;
    }

    let bar_w = ui.available_width().max(60.0);
    let bar_h = height.max(14.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(bar_w, bar_h), Sense::hover());
    let radius = CornerRadius::same(2);
    let painter = ui.painter();

    painter.rect_filled(rect, radius, pal.panel_alt);

    let mut colors = Vec::with_capacity(fractions.len());
    let mut prev = None;
    for (idx, frac) in fractions.iter().enumerate() {
        let c = mass_segment_color(&frac.symbol, idx, prev, pal);
        colors.push(c);
        prev = Some(c);
    }

    let hover_x = response.hover_pos().map(|p| p.x);
    let mut hovered_idx = None;
    let mut cursor_x = rect.left();

    for (idx, (frac, &fill)) in fractions.iter().zip(colors.iter()).enumerate() {
        let seg_w = if idx + 1 == fractions.len() {
            (rect.right() - cursor_x).max(0.0)
        } else {
            ((frac.percent.max(0.0) / total) as f32) * rect.width()
        };
        let seg_rect = Rect::from_min_max(
            Pos2::new(cursor_x, rect.top()),
            Pos2::new((cursor_x + seg_w).min(rect.right()), rect.bottom()),
        );
        cursor_x = seg_rect.right();

        if seg_rect.width() <= 0.25 {
            continue;
        }

        let seg_radius = CornerRadius {
            nw: if idx == 0 { 2 } else { 0 },
            sw: if idx == 0 { 2 } else { 0 },
            ne: if idx + 1 == fractions.len() { 2 } else { 0 },
            se: if idx + 1 == fractions.len() { 2 } else { 0 },
        };
        painter.rect_filled(seg_rect, seg_radius, fill);

        if idx > 0 && seg_rect.width() > 2.0 {
            painter.line_segment(
                [seg_rect.left_top(), seg_rect.left_bottom()],
                Stroke::new(1.0_f32, pal.bg),
            );
        }

        if let Some(hx) = hover_x {
            if hx >= seg_rect.left() && hx <= seg_rect.right() {
                hovered_idx = Some((idx, seg_rect));
            }
        }

        if seg_rect.width() >= 32.0 {
            let label = if seg_rect.width() >= 68.0 && bar_h >= 18.0 {
                format!("{} {:.0}%", frac.symbol, frac.percent)
            } else {
                frac.symbol.clone()
            };
            let fg = contrast_text(fill);
            painter.with_clip_rect(seg_rect.shrink(1.0)).text(
                seg_rect.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional((bar_h * 0.56).clamp(9.5, 11.5)),
                fg,
            );
        }
    }

    painter.rect_stroke(rect, radius, Stroke::new(1.0_f32, pal.border), StrokeKind::Inside);

    if let Some((idx, seg_rect)) = hovered_idx {
        let fg = contrast_text(colors[idx]);
        painter.rect_stroke(
            seg_rect,
            CornerRadius::ZERO,
            Stroke::new(1.5_f32, fg),
            StrokeKind::Inside,
        );
        let frac = &fractions[idx];
        let swatch = colors[idx];
        response.on_hover_ui_at_pointer(|ui| {
            ui.horizontal(|ui| {
                paint_swatch(ui, swatch, 9.0, pal.border);
                let name = lang.element_name_by_symbol(&frac.symbol, &frac.name);
                ui.label(RichText::new(format!("{} - {name}", frac.symbol)).strong().size(12.0));
            });
            ui.label(
                RichText::new(format!(
                    "{}: {}   {}: {:.3} g/mol   {}: {:.2}%",
                    lang.pick("Count", "Nr."),
                    frac.count,
                    lang.pick("Mass", "Masă"),
                    frac.mass,
                    lang.pick("Share", "Procent"),
                    frac.percent
                ))
                .monospace()
                .size(11.0)
                .color(pal.muted),
            );
        });
    }

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(9.0, 3.0);
        for (frac, &fill) in fractions.iter().zip(colors.iter()) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.5;
                paint_swatch(ui, fill, 8.0, pal.border);
                ui.label(RichText::new(&frac.symbol).size(11.0).strong().color(pal.text));
                ui.label(
                    RichText::new(format!("{:.1}%", frac.percent))
                        .monospace()
                        .size(10.5)
                        .color(pal.muted),
                );
            });
        }
    });
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    let stroke_color = blend(bg, fg, 0.28);
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, stroke_color))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(fg));
        });
}

pub(crate) fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    let r = (a.r() as f32 * inv + b.r() as f32 * t).round() as u8;
    let g = (a.g() as f32 * inv + b.g() as f32 * t).round() as u8;
    let bl = (a.b() as f32 * inv + b.b() as f32 * t).round() as u8;
    Color32::from_rgb(r, g, bl)
}

pub(crate) fn contrast_text(bg: Color32) -> Color32 {
    let lum = 0.2126 * bg.r() as f32 + 0.7152 * bg.g() as f32 + 0.0722 * bg.b() as f32;
    if lum >= 142.0 {
        Color32::from_rgb(0x11, 0x14, 0x18)
    } else {
        Color32::from_rgb(0xf5, 0xf7, 0xfa)
    }
}

pub(crate) fn paint_swatch(ui: &mut Ui, fill: Color32, size: f32, border: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(1), fill);
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(1), Stroke::new(1.0_f32, blend(fill, border, 0.4)), StrokeKind::Inside);
}

pub(crate) fn filter_chip(
    ui: &mut Ui,
    label: &str,
    swatch: Option<Color32>,
    active: bool,
    pal: &Palette,
) -> Response {
    let font = FontId::proportional(11.0);
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER));
    let pad_x = 7.0;
    let swatch_w = if swatch.is_some() { 11.0 } else { 0.0 };
    let size = Vec2::new((galley.size().x + pad_x * 2.0 + swatch_w).ceil(), 21.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

    let fill = if active {
        swatch
            .map(|c| blend(pal.panel, c, if pal.dark { 0.34 } else { 0.20 }))
            .unwrap_or(pal.accent_soft)
    } else if resp.hovered() {
        blend(pal.panel_alt, swatch.unwrap_or(pal.accent), 0.14)
    } else {
        pal.panel_alt
    };

    let stroke_color = if active || resp.hovered() {
        swatch.unwrap_or(pal.accent)
    } else {
        pal.border
    };

    let painter = ui.painter();
    let radius = CornerRadius::same(2);
    painter.rect_filled(rect, radius, fill);
    painter.rect_stroke(rect, radius, Stroke::new(1.0_f32, stroke_color), StrokeKind::Inside);

    if let Some(c) = swatch {
        let sq = Rect::from_center_size(Pos2::new(rect.left() + pad_x + 3.0, rect.center().y), Vec2::splat(7.0));
        painter.rect_filled(sq, CornerRadius::same(1), c);
    }

    let text_pos = Pos2::new(
        rect.left() + pad_x + swatch_w,
        rect.center().y - galley.size().y * 0.5,
    );
    let final_fg = if active || resp.hovered() {
        pal.text
    } else {
        pal.muted
    };
    painter.galley(text_pos, galley, final_fg);
    resp
}

pub(crate) fn mini_action_button(
    ui: &mut Ui,
    rect: Rect,
    text: &str,
    accent: Option<Color32>,
    pal: &Palette,
) -> Response {
    let id = ui.id().with(("mini_btn", text, rect.left().round() as i32, rect.top().round() as i32));
    let resp = ui.interact(rect, id, Sense::click());
    let hovered = resp.hovered();
    let (fill, border, fg) = match accent {
        Some(ac) => {
            let base = blend(pal.panel_alt, ac, if pal.dark { 0.22 } else { 0.12 });
            let hov = blend(pal.panel_alt, ac, if pal.dark { 0.38 } else { 0.24 });
            (
                if hovered { hov } else { base },
                if hovered { ac } else { blend(pal.border, ac, 0.55) },
                if pal.dark { blend(ac, pal.text, 0.35) } else { ac },
            )
        }
        None => (
            if hovered {
                blend(pal.panel_alt, pal.accent, 0.16)
            } else {
                pal.panel_alt
            },
            if hovered { pal.accent } else { pal.border },
            if hovered { pal.text } else { pal.muted },
        ),
    };
    let painter = ui.painter();
    let radius = CornerRadius::same(2);
    painter.rect_filled(rect, radius, fill);
    painter.rect_stroke(rect, radius, Stroke::new(1.0_f32, border), StrokeKind::Inside);
    painter.text(rect.center(), Align2::CENTER_CENTER, text, FontId::monospace(10.0), fg);
    resp
}

/// Vector top-bar mark mirroring `logo.svg` in normalized 256x256 space.
pub fn draw_logo_mark(painter: &egui::Painter, rect: Rect) {
    let s = rect.width().min(rect.height()) / 256.0;
    let origin = rect.center() - Vec2::splat(128.0 * s);
    let p = |x: f32, y: f32| Pos2::new(origin.x + x * s, origin.y + y * s);
    let bg = Color32::from_rgb(0x13, 0x1b, 0x25);
    let r = CornerRadius::same((54.0 * s).round().max(4.0) as u8);
    painter.rect_filled(rect, r, bg);
    painter.rect_stroke(
        rect,
        r,
        Stroke::new((3.0 * s).max(1.0), Color32::from_rgb(0x32, 0x45, 0x5c)),
        StrokeKind::Inside,
    );

    let hex_pts = [
        p(88.0, 51.0),
        p(81.0, 51.0),
        p(34.0, 132.4),
        p(81.0, 213.8),
        p(175.0, 213.8),
        p(222.0, 132.4),
        p(175.0, 51.0),
        p(168.0, 51.0),
    ];
    let blue = Color32::from_rgb(0x3b, 0x9e, 0xff);
    let cyan = Color32::from_rgb(0x36, 0xb2, 0xc9);
    let green = Color32::from_rgb(0x3f, 0xb9, 0x6b);
    let hex_w = (12.0 * s).max(1.25);
    for (i, seg) in hex_pts.windows(2).enumerate() {
        let t = i as f32 / (hex_pts.len() - 2) as f32;
        let col = if t < 0.5 {
            blend(blue, cyan, t * 2.0)
        } else {
            blend(cyan, green, (t - 0.5) * 2.0)
        };
        painter.line_segment([seg[0], seg[1]], Stroke::new(hex_w, col));
    }
    for (pt, col) in [
        (p(34.0, 132.4), blue),
        (p(222.0, 132.4), cyan),
        (p(81.0, 213.8), cyan),
        (p(175.0, 213.8), green),
    ] {
        painter.circle(pt, (7.0 * s).max(1.0), bg, Stroke::new((4.5 * s).max(0.8), col));
    }

    let liquid_l = vec![p(98.0, 131.0), p(128.0, 134.0), p(128.0, 169.0), p(81.0, 169.0)];
    let liquid_r = vec![p(128.0, 134.0), p(158.0, 133.0), p(175.0, 169.0), p(128.0, 169.0)];
    painter.add(egui::Shape::convex_polygon(liquid_l, blend(blue, cyan, 0.35), Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(liquid_r, blend(cyan, green, 0.55), Stroke::NONE));
    painter.circle_filled(p(122.0, 117.0), (5.0 * s).max(0.8), Color32::from_rgb(0x5f, 0xd1, 0xf6));
    painter.circle_filled(p(134.0, 100.0), (3.8 * s).max(0.6), green);

    let flask = vec![
        p(114.5, 45.0),
        p(114.5, 102.0),
        p(80.0, 162.0),
        p(88.0, 172.0),
        p(168.0, 172.0),
        p(176.0, 162.0),
        p(141.5, 102.0),
        p(141.5, 45.0),
    ];
    let white = Color32::from_rgb(0xed, 0xf4, 0xfc);
    painter.add(egui::Shape::line(flask, Stroke::new((10.0 * s).max(1.1), white)));
    painter.line_segment(
        [p(105.0, 44.0), p(151.0, 44.0)],
        Stroke::new((10.0 * s).max(1.1), white),
    );
    painter.line_segment(
        [p(104.0, 190.0), p(152.0, 190.0)],
        Stroke::new((5.5 * s).max(0.8), blue),
    );
    painter.line_segment(
        [p(104.0, 197.0), p(152.0, 197.0)],
        Stroke::new((5.5 * s).max(0.8), green),
    );
}
