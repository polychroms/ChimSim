//! Pure-Rust print-ready A4 PDF 1.4 chemistry experiment report generator.
//!
//! Works identically across native Desktop (Linux, Windows, macOS, both `-ai` and `-no-ai`)
//! and WebAssembly (`wasm32`) with zero external PDF crates:
//! - Crisp A4 layout (`595.28 × 841.89 pt`), ink-friendly white paper & slate typography
//! - True lowered subscripts, raised ionic charges, and vector reaction arrows (`→` / `⇌`)
//! - KPI energetics strip, full stoichiometry & mass-conservation table, vector charts
//!   (Stoichiometry bar chart + cubic Bézier Reaction Energy Coordinate profile),
//!   reagent safety/hazard table, optional AI explanation, and Lab Widgets summary
//! - Automatic multi-page pagination with running headers and `Page X / N` footers.

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::engine::{BalancedEquation, BalancedTerm, ExperimentResult, SpeciesStatus};
use crate::i18n::Lang;
use crate::substances;
use crate::types::{Phase, ReactionCategory};
use crate::ui_widgets::{CustomWidget, WidgetKind};

const PAGE_W: f64 = 595.28; // A4 width in pt (210 mm)
const PAGE_H: f64 = 841.89; // A4 height in pt (297 mm)
const MARGIN_X: f64 = 40.0;
const CONTENT_W: f64 = PAGE_W - 2.0 * MARGIN_X;
const TOP_Y: f64 = PAGE_H - 40.0;
const FLOOR_Y: f64 = 54.0;

// Print-ready light-paper color palette (RGB 0..1)
type Rgb = (f64, f64, f64);
const C_INK: Rgb = (0.059, 0.090, 0.165); // #0F172A
const C_MUTED: Rgb = (0.278, 0.333, 0.412); // #475569
const C_LIGHT_TXT: Rgb = (0.392, 0.455, 0.545); // #64748B
const C_BORDER: Rgb = (0.796, 0.835, 0.882); // #CBD5E1
const C_RULE: Rgb = (0.886, 0.910, 0.941); // #E2E8F0
const C_PANEL: Rgb = (0.973, 0.980, 0.988); // #F8FAFC
const C_EQ_BG: Rgb = (0.941, 0.961, 0.996); // #F0F5FE
const C_THEAD: Rgb = (0.118, 0.161, 0.231); // #1E293B
const C_WHITE: Rgb = (1.0, 1.0, 1.0);
const C_BLUE: Rgb = (0.114, 0.306, 0.847); // #1D4ED8
const C_TEAL: Rgb = (0.059, 0.463, 0.431); // #0F766E
const C_GREEN: Rgb = (0.082, 0.502, 0.239); // #15803D
const C_GREEN_BG: Rgb = (0.941, 0.992, 0.957);
const C_AMBER: Rgb = (0.706, 0.325, 0.035); // #B45309
const C_AMBER_BG: Rgb = (1.0, 0.984, 0.922);
const C_EXO: Rgb = (0.761, 0.255, 0.047); // #C2410C
const C_ENDO: Rgb = (0.012, 0.412, 0.631); // #0369A1
const C_SLATE_BAR: Rgb = (0.392, 0.455, 0.545);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Font {
    Regular, // /F1 Helvetica
    Bold,    // /F2 Helvetica-Bold
    Italic,  // /F3 Helvetica-Oblique
    Mono,    // /F4 Courier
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

#[derive(Debug, Clone)]
pub struct ReportOptions {
    pub title: String,
    pub author: String,
    pub extra_notes: String,
    pub include_stoich: bool,
    pub include_energetics: bool,
    pub include_diagrams: bool,
    pub include_hazards: bool,
    pub include_ai: bool,
    pub include_widgets: bool,
    pub chart_in_grams: bool,
}

impl Default for ReportOptions {
    fn default() -> Self {
        Self {
            title: String::new(),
            author: String::new(),
            extra_notes: String::new(),
            include_stoich: true,
            include_energetics: true,
            include_diagrams: true,
            include_hazards: true,
            include_ai: true,
            include_widgets: true,
            chart_in_grams: false,
        }
    }
}

pub struct ReportInput<'a> {
    pub balanced: &'a BalancedEquation,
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
    // Howard Hinnant's civil-from-days algorithm (proleptic Gregorian).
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
// Text encoding (WinAnsi) & accurate Helvetica/Courier glyph metrics
// ---------------------------------------------------------------------------

/// Normalize Unicode prose/chemistry symbols to WinAnsi-safe text for PDF Type1 fonts.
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

/// Encode string as a pure-ASCII PDF literal string `(...)` with WinAnsi octal escapes.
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
                // Break ultra-long unspaced tokens cleanly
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
// Chemical formula tokenizer (mirrors ui_style::formula_job for PDF typography)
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
// Low-level multi-page PDF 1.4 canvas builder
// ---------------------------------------------------------------------------

struct PdfCanvas {
    pages: Vec<String>,
    cur: String,
    y: f64,
    running_title: String,
    lang: Lang,
}

impl PdfCanvas {
    fn new(running_title: String, lang: Lang) -> Self {
        Self {
            pages: Vec::new(),
            cur: String::with_capacity(8192),
            y: TOP_Y,
            running_title,
            lang,
        }
    }

    fn ensure_space(&mut self, needed_h: f64) {
        if self.y - needed_h < FLOOR_Y {
            self.new_page();
        }
    }

    fn new_page(&mut self) {
        let finished = std::mem::replace(&mut self.cur, String::with_capacity(8192));
        self.pages.push(finished);
        self.y = TOP_Y;
        // Subtle continuation header
        let hdr = format!(
            "{}  ·  {}",
            self.lang.pick("ChimSim Experiment Report", "Raport Experiment ChimSim"),
            truncate_to_width(&self.running_title, Font::Regular, 8.5, CONTENT_W - 150.0)
        );
        self.text(MARGIN_X, self.y, &hdr, Font::Regular, 8.5, C_LIGHT_TXT);
        self.hline(MARGIN_X, MARGIN_X + CONTENT_W, self.y - 5.0, 0.5, C_RULE);
        self.y -= 20.0;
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
        let _ = writeln!(
            self.cur,
            "{:.2} w {:.3} {:.3} {:.3} rg {:.3} {:.3} {:.3} RG {:.2} {:.2} {:.2} {:.2} re B",
            lw, fill.0, fill.1, fill.2, stroke.0, stroke.1, stroke.2, x, y, w, h
        );
    }

    fn hline(&mut self, x1: f64, x2: f64, y: f64, lw: f64, color: Rgb) {
        let _ = writeln!(
            self.cur,
            "{:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S",
            lw, color.0, color.1, color.2, x1, y, x2, y
        );
    }

    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, lw: f64, color: Rgb) {
        let _ = writeln!(
            self.cur,
            "{:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S",
            lw, color.0, color.1, color.2, x1, y1, x2, y2
        );
    }

    fn dashed_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, lw: f64, color: Rgb) {
        let _ = writeln!(
            self.cur,
            "q [3 2] 0 d {:.2} w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S Q",
            lw, color.0, color.1, color.2, x1, y1, x2, y2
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

    /// Draw a crisp vector `Δ` triangle inline and return new X cursor.
    fn draw_delta_glyph(&mut self, x: f64, baseline_y: f64, size: f64, color: Rgb) -> f64 {
        let w = size * 0.62;
        let h = size * 0.68;
        let lw = (size * 0.09).max(0.65);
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

    /// Draw a formatted chemical formula with lowered subscripts & raised charges, returning final X.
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
                self.text(x, y - size * 0.04, &tag, Font::Italic, ps, C_MUTED);
                x += measure_text(&tag, Font::Italic, ps);
            }
        }
        x
    }

    /// Draw vector reaction arrow (`→` or reversible `⇌`) and return new X.
    fn draw_reaction_arrow(&mut self, x: f64, baseline_y: f64, size: f64, reversible: bool) -> f64 {
        let pad = 6.0;
        let len = size * 1.45;
        let x0 = x + pad;
        let x1 = x0 + len;
        let mid_y = baseline_y + size * 0.30;
        if reversible {
            let y_top = mid_y + 1.8;
            let y_bot = mid_y - 1.8;
            self.line(x0, y_top, x1, y_top, 1.0, C_BLUE);
            self.line(x1, y_top, x1 - 4.2, y_top + 2.8, 1.0, C_BLUE);
            self.line(x0, y_bot, x1, y_bot, 1.0, C_TEAL);
            self.line(x0, y_bot, x0 + 4.2, y_bot - 2.8, 1.0, C_TEAL);
        } else {
            self.line(x0, mid_y, x1 - 3.5, mid_y, 1.25, C_BLUE);
            let _ = writeln!(
                self.cur,
                "{:.3} {:.3} {:.3} rg {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l h f",
                C_BLUE.0,
                C_BLUE.1,
                C_BLUE.2,
                x1,
                mid_y,
                x1 - 5.2,
                mid_y + 2.9,
                x1 - 5.2,
                mid_y - 2.9
            );
        }
        x1 + pad
    }

    /// Draw a clean vector ChimSim hexagonal flask mini-logo.
    fn draw_emblem(&mut self, x: f64, y: f64, size: f64) {
        let cx = x + size * 0.5;
        let cy = y + size * 0.5;
        let r = size * 0.48;
        // Rounded dark badge background
        self.fill_stroke_rect(x, y, size, size, C_THEAD, 0.8, C_BLUE);
        // Flat-top hexagon outline
        let mut pts = Vec::with_capacity(6);
        for k in 0..6 {
            let ang = (k as f64) * std::f64::consts::FRAC_PI_3;
            pts.push((cx + r * 0.80 * ang.cos(), cy + r * 0.80 * ang.sin()));
        }
        let _ = write!(
            self.cur,
            "q 1.35 w 1 j {:.3} {:.3} {:.3} RG {:.2} {:.2} m ",
            0.231, 0.620, 1.0, pts[0].0, pts[0].1
        );
        for &(px, py) in &pts[1..] {
            let _ = write!(self.cur, "{:.2} {:.2} l ", px, py);
        }
        let _ = writeln!(self.cur, "h S Q");
        // Erlenmeyer flask liquid triangle + outline
        let neck_w = size * 0.14;
        let base_w = size * 0.44;
        let y_top = cy + size * 0.24;
        let y_neck = cy + size * 0.05;
        let y_bot = cy - size * 0.24;
        let y_liq = cy - size * 0.06;
        // Liquid fill
        let _ = writeln!(
            self.cur,
            "{:.3} {:.3} {:.3} rg {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l h f",
            0.212,
            0.698,
            0.788,
            cx - base_w * 0.34,
            y_liq,
            cx + base_w * 0.34,
            y_liq,
            cx + base_w * 0.46,
            y_bot + 1.0,
            cx - base_w * 0.46,
            y_bot + 1.0
        );
        // Flask outline
        let _ = writeln!(
            self.cur,
            "q 1.1 w 1 J 1 j 0.93 0.96 0.99 RG {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l {:.2} {:.2} l S Q",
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

    fn section_heading(&mut self, number: u32, title: &str) {
        self.ensure_space(34.0);
        self.y -= 6.0;
        let label = format!("{number}. {}", title.to_uppercase());
        self.fill_rect(MARGIN_X, self.y - 2.0, 3.0, 11.5, C_BLUE);
        self.text(MARGIN_X + 7.5, self.y, &label, Font::Bold, 9.6, C_INK);
        self.hline(MARGIN_X, MARGIN_X + CONTENT_W, self.y - 5.5, 0.6, C_BORDER);
        self.y -= 17.0;
    }

    fn finish(mut self, title: &str, author: &str) -> Vec<u8> {
        self.pages.push(self.cur);
        let total = self.pages.len();
        let footer_left = format!(
            "ChimSim v{}  ·  https://chimsim.polychroms.dev",
            env!("CARGO_PKG_VERSION")
        );
        for (idx, page) in self.pages.iter_mut().enumerate() {
            let page_label = match self.lang {
                Lang::En => format!("Page {} / {}", idx + 1, total),
                Lang::Ro => format!("Pagina {} / {}", idx + 1, total),
            };
            let _ = writeln!(
                page,
                "0.50 w {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l S",
                C_RULE.0,
                C_RULE.1,
                C_RULE.2,
                MARGIN_X,
                38.0,
                MARGIN_X + CONTENT_W,
                38.0
            );
            let _ = writeln!(
                page,
                "BT /F1 8.00 Tf {:.3} {:.3} {:.3} rg 1 0 0 1 {:.2} {:.2} Tm {} Tj ET",
                C_LIGHT_TXT.0,
                C_LIGHT_TXT.1,
                C_LIGHT_TXT.2,
                MARGIN_X,
                26.0,
                pdf_literal(&footer_left)
            );
            let pw = measure_text(&page_label, Font::Regular, 8.0);
            let _ = writeln!(
                page,
                "BT /F1 8.00 Tf {:.3} {:.3} {:.3} rg 1 0 0 1 {:.2} {:.2} Tm {} Tj ET",
                C_LIGHT_TXT.0,
                C_LIGHT_TXT.1,
                C_LIGHT_TXT.2,
                MARGIN_X + CONTENT_W - pw,
                26.0,
                pdf_literal(&page_label)
            );
        }
        assemble_pdf(&self.pages, title, author)
    }
}

/// Assemble raw PDF 1.4 bytes with exact xref offsets and lengths.
fn assemble_pdf(pages: &[String], title: &str, author: &str) -> Vec<u8> {
    use std::io::Write as _;

    let mut buf: Vec<u8> = Vec::with_capacity(16_384);
    buf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let n_pages = pages.len();
    // Object layout:
    // 1 = Catalog, 2 = Pages, 3..=7 = Fonts (/F1../F5), 8 = Info
    // For page i in 0..n_pages:
    //   content stream = 9 + 2*i
    //   page dict      = 10 + 2*i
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
    let _ = writeln!(
        buf,
        "<< /Size {} /Root 1 0 R /Info 8 0 R >>",
        total_objs + 1
    );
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
    let title = if !input.opts.title.trim().is_empty() {
        input.opts.title.trim().to_owned()
    } else if let Some(rname) = input.reaction_name {
        rname.to_owned()
    } else {
        lang.pick("Chemistry Experiment Report", "Raport Experiment Chimic")
            .to_owned()
    };

    let mut pdf = PdfCanvas::new(title.clone(), lang);
    let mut section_no = 0u32;

    // -----------------------------------------------------------------------
    // Report Masthead
    // -----------------------------------------------------------------------
    let logo_size = 34.0;
    pdf.draw_emblem(MARGIN_X, pdf.y - logo_size + 4.0, logo_size);

    let title_x = MARGIN_X + logo_size + 11.0;
    let max_title_w = CONTENT_W - logo_size - 155.0;
    let title_lines = wrap_text(&title, Font::Bold, 14.5, max_title_w);
    let ty = pdf.y - 8.0;
    for (i, line) in title_lines.iter().take(2).enumerate() {
        pdf.text(title_x, ty - (i as f64) * 16.5, line, Font::Bold, 14.5, C_INK);
    }
    let subtitle_y = ty - (title_lines.len().min(2) as f64) * 16.5 + 3.0;
    pdf.text(
        title_x,
        subtitle_y,
        lang.pick(
            "CHIMSIM LABORATORY & STOICHIOMETRY REPORT",
            "RAPORT DE LABORATOR SI STOECHIOMETRIE CHIMSIM",
        ),
        Font::Bold,
        7.8,
        C_BLUE,
    );

    // Right metadata block (date + author)
    let ts = timestamp_display();
    let right_x = MARGIN_X + CONTENT_W;
    pdf.text_right(
        right_x,
        pdf.y - 6.0,
        &format!("{}: {ts}", lang.pick("Date", "Data")),
        Font::Regular,
        8.3,
        C_MUTED,
    );
    if !input.opts.author.trim().is_empty() {
        let auth = truncate_to_width(
            &format!(
                "{}: {}",
                lang.pick("Prepared by", "Intocmit de"),
                input.opts.author.trim()
            ),
            Font::Regular,
            8.3,
            150.0,
        );
        pdf.text_right(right_x, pdf.y - 18.0, &auth, Font::Regular, 8.3, C_INK);
    } else {
        pdf.text_right(
            right_x,
            pdf.y - 18.0,
            &format!("ChimSim v{}", env!("CARGO_PKG_VERSION")),
            Font::Regular,
            8.3,
            C_LIGHT_TXT,
        );
    }

    let rule_y = (subtitle_y - 10.0).min(pdf.y - logo_size - 4.0);
    pdf.hline(MARGIN_X, right_x, rule_y, 1.2, C_BLUE);
    pdf.y = rule_y - 14.0;

    // -----------------------------------------------------------------------
    // Section 1: Balanced Chemical Equation & Experimental Conditions
    // -----------------------------------------------------------------------
    section_no += 1;
    pdf.section_heading(
        section_no,
        lang.pick("Balanced Chemical Equation", "Ecuatia Chimica Egalata"),
    );
    draw_equation_box(&mut pdf, input);

    // -----------------------------------------------------------------------
    // Section 2: Experimental Readouts & Energetics (KPI Grid)
    // -----------------------------------------------------------------------
    if input.opts.include_energetics {
        if let Some(res) = input.experiment {
            section_no += 1;
            pdf.section_heading(
                section_no,
                lang.pick(
                    "Experimental Readouts & Energetics",
                    "Rezultate Experimentale si Energetica",
                ),
            );
            draw_kpi_grid(&mut pdf, res, input.temp_c, input.pressure_atm, lang);
            if !res.warnings.is_empty() {
                draw_warnings_box(&mut pdf, &res.warnings, lang);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Section 3: Stoichiometry & Mass Balance Table
    // -----------------------------------------------------------------------
    if input.opts.include_stoich {
        if let Some(res) = input.experiment {
            section_no += 1;
            pdf.section_heading(
                section_no,
                lang.pick(
                    "Stoichiometry & Mass Balance",
                    "Stoechiometrie si Bilant de Masa",
                ),
            );
            draw_stoich_table(&mut pdf, res, lang);
        }
    }

    // -----------------------------------------------------------------------
    // Section 4: Vector Diagrams (Stoichiometry + Energy Profile)
    // -----------------------------------------------------------------------
    if input.opts.include_diagrams {
        if let Some(res) = input.experiment {
            section_no += 1;
            pdf.section_heading(
                section_no,
                lang.pick("Reaction Diagrams", "Diagrame de Reactie"),
            );
            draw_diagrams_pair(&mut pdf, res, input.opts.chart_in_grams, lang);
        }
    }

    // -----------------------------------------------------------------------
    // Section 5: Reagent Properties & Hazard / Safety Summary
    // -----------------------------------------------------------------------
    if input.opts.include_hazards {
        section_no += 1;
        pdf.section_heading(
            section_no,
            lang.pick(
                "Reagent Properties & Safety Summary",
                "Proprietatile Reactivilor si Siguranta",
            ),
        );
        draw_hazards_table(&mut pdf, input.balanced, lang);
    }

    // -----------------------------------------------------------------------
    // Section 6: AI Reaction Explanation (if available)
    // -----------------------------------------------------------------------
    if input.opts.include_ai {
        if let Some(ai_text) = input.ai_explanation.map(str::trim).filter(|s| !s.is_empty()) {
            section_no += 1;
            pdf.section_heading(
                section_no,
                lang.pick("AI Reaction Explanation", "Explicatie AI a Reactiei"),
            );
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

    // -----------------------------------------------------------------------
    // Section 7: Lab Notes & Custom Widgets
    // -----------------------------------------------------------------------
    let extra = input.opts.extra_notes.trim();
    let has_widgets = input.opts.include_widgets && has_printable_widgets(input.widgets);
    if !extra.is_empty() || has_widgets {
        section_no += 1;
        pdf.section_heading(
            section_no,
            lang.pick("Lab Notes & Recorded Data", "Notite de Laborator si Date"),
        );
        if !extra.is_empty() {
            draw_prose_box(&mut pdf, extra, None);
        }
        if has_widgets {
            draw_widgets_summary(&mut pdf, input.widgets, lang);
        }
    }

    pdf.finish(&title, &input.opts.author)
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
    for (i, t) in terms.iter().enumerate() {
        if i > 0 {
            pdf.text(x, y, " + ", Font::Regular, size, C_MUTED);
            x += measure_text(" + ", Font::Regular, size);
        }
        if t.coeff != 1 {
            let cs = format!("{} ", t.coeff);
            pdf.text(x, y, &cs, Font::Bold, size, C_BLUE);
            x += measure_text(&cs, Font::Bold, size);
        }
        x = pdf.draw_formula(x, y, &t.formula, Some(t.phase), Font::Bold, size, C_INK);
    }
    x
}

fn draw_equation_box(pdf: &mut PdfCanvas, input: &ReportInput<'_>) {
    let eq = input.balanced;
    let lang = input.lang;
    let inner_w = CONTENT_W - 24.0;

    // Pick font size so most equations fit on one line; wrap cleanly onto 2 lines if huge
    let mut eq_size = 13.0;
    let arrow_w = eq_size * 1.45 + 12.0;
    let r_w = measure_side(&eq.reactants, eq_size);
    let p_w = measure_side(&eq.products, eq_size);
    let mut two_lines = false;
    if r_w + arrow_w + p_w > inner_w {
        eq_size = 11.0;
        let r2 = measure_side(&eq.reactants, eq_size);
        let p2 = measure_side(&eq.products, eq_size);
        if r2 + (eq_size * 1.45 + 12.0) + p2 > inner_w {
            two_lines = true;
            if r2.max(p2 + 28.0) > inner_w {
                eq_size = 9.6;
            }
        }
    }

    let cond_line = format!(
        "{}: {:.1} °C   ·   {}: {:.2} atm   ·   {}: {:.1}%",
        lang.pick("Temperature", "Temperatura"),
        input.temp_c,
        lang.pick("Pressure", "Presiune"),
        input.pressure_atm,
        lang.pick("Yield", "Randament"),
        input.yield_pct
    );

    let mut meta_lines: Vec<(String, Rgb)> = Vec::new();
    if let Some(cat) = input.reaction_category {
        let mut s = format!("{}: {}", lang.pick("Category", "Categorie"), lang.reaction_cat(cat));
        if let Some(c) = input.reaction_conditions.filter(|c| !c.trim().is_empty()) {
            let _ = write!(s, "   ·   {}: {}", lang.pick("Conditions", "Conditii"), c.trim());
        }
        for l in wrap_text(&s, Font::Regular, 8.6, inner_w) {
            meta_lines.push((l, C_MUTED));
        }
    }
    if let Some(obs) = input.reaction_observations.filter(|o| !o.trim().is_empty()) {
        let s = format!("{}: {}", lang.pick("Observations", "Observatii"), obs.trim());
        for l in wrap_text(&s, Font::Italic, 8.6, inner_w) {
            meta_lines.push((l, C_INK));
        }
    }
    if eq.nullity > 1 {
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
            meta_lines.push((l, C_AMBER));
        }
    }

    let eq_h = if two_lines { 36.0 } else { 20.0 };
    let box_h = 16.0 + eq_h + 15.0 + (meta_lines.len() as f64) * 11.8 + 6.0;
    pdf.ensure_space(box_h + 10.0);

    let box_bottom = pdf.y - box_h;
    pdf.fill_stroke_rect(MARGIN_X, box_bottom, CONTENT_W, box_h, C_EQ_BG, 0.7, C_BORDER);
    pdf.fill_rect(MARGIN_X, box_bottom, 3.5, box_h, C_BLUE);

    let mut cy = pdf.y - 20.0;
    let x0 = MARGIN_X + 13.0;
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

    cy -= 16.5;
    pdf.text(x0, cy, &cond_line, Font::Mono, 8.2, C_MUTED);
    for (line, col) in meta_lines {
        cy -= 11.8;
        pdf.text(x0, cy, &line, Font::Regular, 8.5, col);
    }

    pdf.y = box_bottom - 10.0;
}

fn draw_kpi_grid(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    temp_c: f64,
    pressure_atm: f64,
    lang: Lang,
) {
    struct Kpi {
        delta_prefix: bool,
        label: String,
        value: String,
        sub: String,
        accent: Rgb,
    }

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

    let xi_sub = if (res.yield_pct - 100.0).abs() > 0.05 {
        format!("{} {:.4} mol", lang.pick("theor.", "teor."), res.extent_mol)
    } else {
        "mol rxn".to_owned()
    };

    let (dh_val, dh_sub, dh_col) = match res.dh_kj_mol {
        Some(dh) => (
            format!("{dh:+.2} kJ/mol"),
            lang.thermo_source(res.thermo_source).to_owned(),
            if dh < -0.05 {
                C_EXO
            } else if dh > 0.05 {
                C_ENDO
            } else {
                C_MUTED
            },
        ),
        None => (
            "—".to_owned(),
            lang.pick("Unavailable", "Indisponibil").to_owned(),
            C_MUTED,
        ),
    };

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
            if q < -1e-4 {
                C_EXO
            } else if q > 1e-4 {
                C_ENDO
            } else {
                C_MUTED
            },
        ),
        None => ("—".to_owned(), "—".to_owned(), C_MUTED),
    };

    let gas_val = if res.total_gas_produced_l > 1e-6 {
        format!("{:.3} L", res.total_gas_produced_l)
    } else {
        "0.00 L".to_owned()
    };
    let gas_sub = format!("{temp_c:.1} °C / {pressure_atm:.2} atm");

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

    let mut cards = vec![
        Kpi {
            delta_prefix: false,
            label: lang.pick("LIMITING REAGENT", "REACTANT LIMITANT").to_owned(),
            value: lim_val,
            sub: lim_sub,
            accent: C_BLUE,
        },
        Kpi {
            delta_prefix: false,
            label: lang.pick("EXTENT xi (MOL)", "AVANSARE xi (MOL)").to_owned(),
            value: format!("{:.4}", res.actual_extent_mol),
            sub: xi_sub,
            accent: C_INK,
        },
        Kpi {
            delta_prefix: true,
            label: "H° (kJ/mol)".to_owned(),
            value: dh_val,
            sub: dh_sub,
            accent: dh_col,
        },
        Kpi {
            delta_prefix: false,
            label: lang.pick("TOTAL HEAT q", "CALDURA TOTALA q").to_owned(),
            value: q_val,
            sub: q_sub,
            accent: q_col,
        },
        Kpi {
            delta_prefix: false,
            label: lang.pick("GAS EVOLVED", "GAZ DEGAJAT").to_owned(),
            value: gas_val,
            sub: gas_sub,
            accent: C_TEAL,
        },
        Kpi {
            delta_prefix: true,
            label: lang.pick("T / EST. FINAL pH", "T / pH FINAL EST.").to_owned(),
            value: aq_val,
            sub: aq_sub,
            accent: C_INK,
        },
    ];

    if let Some(dg) = res.dg_kj_mol {
        cards.push(Kpi {
            delta_prefix: true,
            label: "G° (kJ/mol)".to_owned(),
            value: format!("{dg:+.2} kJ/mol"),
            sub: if dg < -0.1 {
                lang.pick("Spontaneous", "Spontana").to_owned()
            } else if dg > 0.1 {
                lang.pick("Non-spontaneous", "Nespontana").to_owned()
            } else {
                lang.pick("Equilibrium", "Echilibru").to_owned()
            },
            accent: if dg < -0.1 { C_GREEN } else { C_MUTED },
        });
    }
    if let Some(ds) = res.ds_j_mol_k {
        cards.push(Kpi {
            delta_prefix: true,
            label: "S° (J/(mol·K))".to_owned(),
            value: format!("{ds:+.1} J/(mol·K)"),
            sub: lang.pick("Entropy change", "Variatie entropie").to_owned(),
            accent: C_MUTED,
        });
    }

    let cols = 3usize;
    let gap = 7.0;
    let card_w = (CONTENT_W - gap * (cols as f64 - 1.0)) / cols as f64;
    let card_h = 44.0;
    let rows_count = cards.len().div_ceil(cols);
    let total_h = rows_count as f64 * (card_h + gap) - gap;
    pdf.ensure_space(total_h + 8.0);

    for (i, card) in cards.iter().enumerate() {
        let r = i / cols;
        let c = i % cols;
        let x = MARGIN_X + c as f64 * (card_w + gap);
        let top = pdf.y - r as f64 * (card_h + gap);
        let bot = top - card_h;
        pdf.fill_stroke_rect(x, bot, card_w, card_h, C_PANEL, 0.55, C_BORDER);
        pdf.fill_rect(x, top - 2.2, card_w, 2.2, card.accent);

        let lx = x + 7.0;
        let ly = top - 12.0;
        if card.delta_prefix {
            let nx = pdf.draw_delta_glyph(lx, ly, 7.2, C_MUTED);
            pdf.text(nx, ly, &card.label, Font::Bold, 7.2, C_MUTED);
        } else {
            pdf.text(lx, ly, &card.label, Font::Bold, 7.2, C_MUTED);
        }

        let val_fit = truncate_to_width(&card.value, Font::Bold, 10.6, card_w - 14.0);
        pdf.text(lx, top - 25.5, &val_fit, Font::Bold, 10.6, card.accent);

        let sub_fit = truncate_to_width(&card.sub, Font::Regular, 7.6, card_w - 14.0);
        pdf.text(lx, bot + 5.5, &sub_fit, Font::Regular, 7.6, C_LIGHT_TXT);
    }

    pdf.y -= total_h + 10.0;
}

fn draw_warnings_box(pdf: &mut PdfCanvas, warnings: &[String], lang: Lang) {
    let mut wrapped = Vec::new();
    for w in warnings {
        let msg = format!("• {}", lang.engine_msg(w));
        wrapped.extend(wrap_text(&msg, Font::Regular, 8.2, CONTENT_W - 22.0));
    }
    let h = 14.0 + wrapped.len() as f64 * 10.8 + 5.0;
    pdf.ensure_space(h + 8.0);
    let bot = pdf.y - h;
    pdf.fill_stroke_rect(MARGIN_X, bot, CONTENT_W, h, C_AMBER_BG, 0.6, C_AMBER);
    pdf.text(
        MARGIN_X + 8.0,
        pdf.y - 11.0,
        lang.pick("NOTES & WARNINGS", "NOTE SI AVERTIZARI"),
        Font::Bold,
        7.8,
        C_AMBER,
    );
    let mut cy = pdf.y - 22.0;
    for l in wrapped {
        pdf.text(MARGIN_X + 8.0, cy, &l, Font::Regular, 8.2, C_INK);
        cy -= 10.8;
    }
    pdf.y = bot - 8.0;
}

fn draw_stoich_table(pdf: &mut PdfCanvas, res: &ExperimentResult, lang: Lang) {
    // Column widths summing strictly to CONTENT_W (515.28 pt)
    const COLS: [(f64, bool); 10] = [
        (24.0, false), // Side
        (78.0, false), // Species
        (26.0, true),  // Coeff
        (48.0, true),  // M (g/mol)
        (52.0, true),  // Init mol
        (48.0, true),  // Init g
        (54.0, true),  // Delta mol
        (52.0, true),  // Final mol
        (48.0, true),  // Final g
        (85.28, false), // Vol / Status
    ];
    let headers = [
        lang.pick("Side", "Rol"),
        lang.pick("Species", "Specie"),
        lang.pick("Coef", "Coef"),
        "M (g/mol)",
        lang.pick("Init mol", "Init mol"),
        lang.pick("Init g", "Init g"),
        lang.pick("d(mol)", "d(mol)"),
        lang.pick("Fin mol", "Fin mol"),
        lang.pick("Fin g", "Fin g"),
        lang.pick("Status / Vol", "Stare / Vol"),
    ];

    let header_h = 18.0;
    let row_h = 16.5;

    let draw_header = |pdf: &mut PdfCanvas| {
        let bot = pdf.y - header_h;
        pdf.fill_rect(MARGIN_X, bot, CONTENT_W, header_h, C_THEAD);
        let mut x = MARGIN_X;
        for (i, &(w, right)) in COLS.iter().enumerate() {
            let ty = bot + 5.6;
            if right {
                pdf.text_right(x + w - 4.0, ty, headers[i], Font::Bold, 7.6, C_WHITE);
            } else {
                pdf.text(x + 4.0, ty, headers[i], Font::Bold, 7.6, C_WHITE);
            }
            x += w;
        }
        pdf.y = bot;
    };

    pdf.ensure_space(header_h + row_h * 2.0 + 22.0);
    draw_header(pdf);

    for (idx, row) in res.rows.iter().enumerate() {
        if pdf.y - row_h < FLOOR_Y + 20.0 {
            pdf.new_page();
            draw_header(pdf);
        }
        let bot = pdf.y - row_h;
        if idx % 2 == 1 {
            pdf.fill_rect(MARGIN_X, bot, CONTENT_W, row_h, C_PANEL);
        }
        pdf.hline(MARGIN_X, MARGIN_X + CONTENT_W, bot, 0.35, C_RULE);

        let mut x = MARGIN_X;
        let ty = bot + 4.8;

        // 0: Side badge
        let (side_lbl, side_col) = if row.is_product {
            ("P", C_GREEN)
        } else {
            ("R", C_BLUE)
        };
        pdf.text(x + 6.0, ty, side_lbl, Font::Bold, 8.2, side_col);
        x += COLS[0].0;

        // 1: Species formula + phase
        let f_size = if measure_formula(&row.formula, Some(row.phase), Font::Bold, 8.3) > COLS[1].0 - 6.0 {
            7.2
        } else {
            8.3
        };
        pdf.draw_formula(x + 3.0, ty, &row.formula, Some(row.phase), Font::Bold, f_size, C_INK);
        x += COLS[1].0;

        // 2: Coeff
        pdf.text_right(x + COLS[2].0 - 4.0, ty, &row.coeff.to_string(), Font::MonoBold, 8.0, C_INK);
        x += COLS[2].0;

        // 3: Molar mass
        pdf.text_right(x + COLS[3].0 - 4.0, ty, &format!("{:.2}", row.molar_mass), Font::Mono, 7.8, C_MUTED);
        x += COLS[3].0;

        // 4: Init mol
        pdf.text_right(x + COLS[4].0 - 4.0, ty, &format!("{:.4}", row.initial_mol), Font::Mono, 7.8, C_INK);
        x += COLS[4].0;

        // 5: Init g
        pdf.text_right(x + COLS[5].0 - 4.0, ty, &format!("{:.3}", row.initial_g), Font::Mono, 7.8, C_INK);
        x += COLS[5].0;

        // 6: Delta mol
        let d_col = if row.delta_mol < -1e-9 {
            C_EXO
        } else if row.delta_mol > 1e-9 {
            C_GREEN
        } else {
            C_MUTED
        };
        pdf.text_right(x + COLS[6].0 - 4.0, ty, &format!("{:+.4}", row.delta_mol), Font::Mono, 7.8, d_col);
        x += COLS[6].0;

        // 7: Final mol
        pdf.text_right(x + COLS[7].0 - 4.0, ty, &format!("{:.4}", row.final_mol), Font::Mono, 7.8, C_INK);
        x += COLS[7].0;

        // 8: Final g
        pdf.text_right(x + COLS[8].0 - 4.0, ty, &format!("{:.3}", row.final_g), Font::Mono, 7.8, C_INK);
        x += COLS[8].0;

        // 9: Status + optional volume
        let st_col = match row.status {
            SpeciesStatus::Limiting => C_BLUE,
            SpeciesStatus::Excess => C_AMBER,
            SpeciesStatus::Product => C_GREEN,
            SpeciesStatus::Stoichiometric => C_TEAL,
            SpeciesStatus::MissingInput => C_EXO,
        };
        let mut status_txt = lang.species_status(row.status).to_owned();
        if let Some(v_l) = row.final_volume_l {
            if v_l >= 0.05 {
                let _ = write!(status_txt, " ({:.2}L)", v_l);
            } else if v_l > 1e-5 {
                let _ = write!(status_txt, " ({:.1}mL)", v_l * 1000.0);
            }
        }
        let fit = truncate_to_width(&status_txt, Font::Bold, 7.4, COLS[9].0 - 6.0);
        pdf.text(x + 4.0, ty, &fit, Font::Bold, 7.4, st_col);

        pdf.y = bot;
    }

    // Mass conservation footer bar
    let mass_in: f64 = res.rows.iter().filter(|r| !r.is_product).map(|r| r.initial_g).sum();
    let mass_out: f64 = res.rows.iter().map(|r| r.final_g).sum();
    let conserved = mass_in > 0.0 && (mass_out - mass_in).abs() <= (mass_in * 1e-3).max(0.01);
    let foot_h = 18.0;
    let bot = pdf.y - foot_h;
    pdf.fill_stroke_rect(
        MARGIN_X,
        bot,
        CONTENT_W,
        foot_h,
        if conserved { C_GREEN_BG } else { C_PANEL },
        0.5,
        C_BORDER,
    );
    let summary = match lang {
        Lang::En => format!(
            "Mass in: {mass_in:.2} g   |   Mass out: {mass_out:.2} g   (Yield: {:.1}%)",
            res.yield_pct
        ),
        Lang::Ro => format!(
            "Masa intrata: {mass_in:.2} g   |   Masa iesita: {mass_out:.2} g   (Randament: {:.1}%)",
            res.yield_pct
        ),
    };
    pdf.text(MARGIN_X + 6.0, bot + 5.5, &summary, Font::Mono, 8.0, C_INK);
    if conserved {
        pdf.text_right(
            MARGIN_X + CONTENT_W - 6.0,
            bot + 5.5,
            lang.pick("MASS CONSERVED", "MASA CONSERVATA"),
            Font::Bold,
            7.8,
            C_GREEN,
        );
    }
    pdf.y = bot - 10.0;
}

fn draw_diagrams_pair(
    pdf: &mut PdfCanvas,
    res: &ExperimentResult,
    in_grams: bool,
    lang: Lang,
) {
    let gap = 10.0;
    let box_w = (CONTENT_W - gap) * 0.5;
    let box_h = 148.0;
    pdf.ensure_space(box_h + 10.0);

    let top = pdf.y;
    let bot = top - box_h;

    // Left: Stoichiometry bar chart
    draw_stoich_bar_chart(pdf, MARGIN_X, bot, box_w, box_h, res, in_grams, lang);
    // Right: Reaction energy profile
    draw_energy_profile_chart(pdf, MARGIN_X + box_w + gap, bot, box_w, box_h, res, lang);

    pdf.y = bot - 10.0;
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
    pdf.fill_stroke_rect(x, y, w, h, C_WHITE, 0.6, C_BORDER);
    let unit = if in_grams { "g" } else { "mol" };
    let title = format!(
        "{} ({unit})",
        lang.pick("STOICHIOMETRY COMPARISON", "COMPARATIE STOECHIOMETRICA")
    );
    pdf.text(x + 8.0, y + h - 13.0, &title, Font::Bold, 7.6, C_INK);

    // Legend
    let ly = y + h - 23.0;
    let items = [
        (C_SLATE_BAR, lang.pick("Init", "Init.")),
        (C_AMBER, "Final R"),
        (C_GREEN, "Final P"),
    ];
    let mut lx = x + 8.0;
    for (col, lbl) in items {
        pdf.fill_rect(lx, ly + 0.5, 6.0, 6.0, col);
        pdf.text(lx + 8.5, ly + 0.5, lbl, Font::Regular, 7.0, C_MUTED);
        lx += 16.0 + measure_text(lbl, Font::Regular, 7.0);
    }

    let plot_x0 = x + 32.0;
    let plot_x1 = x + w - 10.0;
    let plot_y0 = y + 24.0;
    let plot_y1 = y + h - 32.0;
    let plot_w = plot_x1 - plot_x0;
    let plot_h = plot_y1 - plot_y0;

    let max_val = res
        .rows
        .iter()
        .map(|r| {
            let (a, b) = if in_grams {
                (r.initial_g, r.final_g)
            } else {
                (r.initial_mol, r.final_mol)
            };
            a.max(b)
        })
        .fold(0.0_f64, f64::max);

    if max_val <= 1e-12 || res.rows.is_empty() {
        pdf.text_center(
            x + w * 0.5,
            y + h * 0.48,
            lang.pick("No reactant amounts entered", "Nu au fost introduse cantitati"),
            Font::Italic,
            8.0,
            C_LIGHT_TXT,
        );
        return;
    }

    let nice_max = nice_ceil(max_val);
    // Horizontal gridlines & Y labels
    for step in 0..=4 {
        let frac = step as f64 / 4.0;
        let gy = plot_y0 + frac * plot_h;
        pdf.hline(plot_x0, plot_x1, gy, 0.35, C_RULE);
        let tick_val = nice_max * frac;
        let lbl = if nice_max >= 10.0 {
            format!("{tick_val:.0}")
        } else if nice_max >= 1.0 {
            format!("{tick_val:.1}")
        } else {
            format!("{tick_val:.2}")
        };
        pdf.text_right(plot_x0 - 3.5, gy - 2.2, &lbl, Font::Mono, 6.5, C_LIGHT_TXT);
    }
    // Axes
    pdf.line(plot_x0, plot_y0, plot_x0, plot_y1, 0.65, C_MUTED);
    pdf.line(plot_x0, plot_y0, plot_x1, plot_y0, 0.65, C_MUTED);

    let n = res.rows.len().min(8);
    let slot_w = plot_w / n as f64;
    let bar_w = (slot_w * 0.30).clamp(4.0, 14.0);

    for (i, row) in res.rows.iter().take(n).enumerate() {
        let cx = plot_x0 + (i as f64 + 0.5) * slot_w;
        let (init_v, fin_v) = if in_grams {
            (row.initial_g, row.final_g)
        } else {
            (row.initial_mol, row.final_mol)
        };
        if !row.is_product {
            let h1 = (init_v / nice_max).clamp(0.0, 1.0) * plot_h;
            let h2 = (fin_v / nice_max).clamp(0.0, 1.0) * plot_h;
            if h1 > 0.3 {
                pdf.fill_rect(cx - bar_w - 0.8, plot_y0, bar_w, h1, C_SLATE_BAR);
            }
            if h2 > 0.3 {
                pdf.fill_rect(cx + 0.8, plot_y0, bar_w, h2, C_AMBER);
            }
        } else {
            let h2 = (fin_v / nice_max).clamp(0.0, 1.0) * plot_h;
            if h2 > 0.3 {
                pdf.fill_rect(cx - bar_w * 0.5, plot_y0, bar_w, h2, C_GREEN);
            }
        }
        let short_f = truncate_to_width(&row.formula, Font::Bold, 6.6, slot_w - 2.0);
        pdf.text_center(cx, plot_y0 - 11.0, &short_f, Font::Bold, 6.6, C_INK);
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
    pdf.fill_stroke_rect(x, y, w, h, C_WHITE, 0.6, C_BORDER);
    pdf.text(
        x + 8.0,
        y + h - 13.0,
        lang.pick("REACTION ENERGY COORDINATE", "DIAGRAMA ENERGETICA"),
        Font::Bold,
        7.6,
        C_INK,
    );

    let Some(dh) = res.dh_kj_mol else {
        pdf.text_center(
            x + w * 0.5,
            y + h * 0.48,
            lang.pick("Enthalpy data unavailable", "Date entalpie indisponibile"),
            Font::Italic,
            8.0,
            C_LIGHT_TXT,
        );
        return;
    };

    let (tag, col) = if dh < -0.05 {
        (lang.pick("EXOTHERMIC", "EXOTERMA"), C_EXO)
    } else if dh > 0.05 {
        (lang.pick("ENDOTHERMIC", "ENDOTERMA"), C_ENDO)
    } else {
        (lang.pick("ATHERMAL", "ATERMA"), C_MUTED)
    };
    pdf.text_right(x + w - 8.0, y + h - 13.0, tag, Font::Bold, 7.2, col);

    let x0 = x + 22.0;
    let x1 = x + w - 12.0;
    let y0 = y + 22.0;
    let y1 = y + h - 26.0;
    let pw = x1 - x0;
    let ph = y1 - y0;

    // Axes
    pdf.line(x0, y0, x0, y1, 0.65, C_MUTED);
    pdf.line(x0, y0, x1, y0, 0.65, C_MUTED);
    pdf.text(x0 - 10.0, y1 - 6.0, "H", Font::Bold, 7.5, C_MUTED);
    pdf.text_center(
        x0 + pw * 0.5,
        y0 - 12.0,
        lang.pick("Reaction coordinate ->", "Coordonata de reactie ->"),
        Font::Regular,
        7.0,
        C_LIGHT_TXT,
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

    // Dashed reactant reference across plot
    pdf.dashed_line(rx_end, y_r, px_start, y_r, 0.45, C_BORDER);

    // Smooth cubic Bezier energy curve
    let _ = writeln!(
        pdf.cur,
        "q 1.75 w 1 J {:.3} {:.3} {:.3} RG {:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} l S Q",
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

    // Reactants / Products labels
    pdf.text(
        x0 + 9.0,
        y_r - 10.5,
        lang.pick("Reactants", "Reactanti"),
        Font::Bold,
        7.2,
        C_INK,
    );
    pdf.text_right(
        x1 - 7.0,
        y_p - 10.5,
        lang.pick("Products", "Produsi"),
        Font::Bold,
        7.2,
        C_INK,
    );
    pdf.text_center(peak_x, y_peak + 3.5, "Ea", Font::Italic, 7.2, C_MUTED);

    // Vertical Delta H arrow
    if (y_r - y_p).abs() > 4.0 {
        let ax = x0 + pw * 0.67;
        pdf.line(ax, y_r, ax, y_p, 1.0, col);
        let dir = if y_p < y_r { 1.0 } else { -1.0 };
        pdf.line(ax, y_p, ax - 2.6, y_p + 4.0 * dir, 1.0, col);
        pdf.line(ax, y_p, ax + 2.6, y_p + 4.0 * dir, 1.0, col);

        let mid_y = (y_r + y_p) * 0.5;
        let dx = pdf.draw_delta_glyph(ax + 5.0, mid_y + 1.5, 7.4, col);
        pdf.text(dx, mid_y + 1.5, &format!("H° = {dh:+.1} kJ/mol"), Font::Bold, 7.4, col);
        if let Some(q) = res.total_heat_kj {
            pdf.text(ax + 5.0, mid_y - 8.5, &format!("q = {q:+.2} kJ"), Font::Mono, 7.0, C_MUTED);
        }
    }
}

fn draw_hazards_table(pdf: &mut PdfCanvas, eq: &BalancedEquation, lang: Lang) {
    let mut seen = HashSet::new();
    let mut species: Vec<(&str, Phase, f64)> = Vec::new();
    for t in eq.reactants.iter().chain(eq.products.iter()) {
        if seen.insert(t.canonical.clone()) {
            species.push((&t.formula, t.phase, t.molar_mass));
        }
    }

    const COLS: [f64; 5] = [66.0, 128.0, 52.0, 96.0, 173.28]; // sum = 515.28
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
        pdf.fill_rect(MARGIN_X, bot, CONTENT_W, hdr_h, C_THEAD);
        let mut x = MARGIN_X;
        for (i, &w) in COLS.iter().enumerate() {
            if i == 2 {
                pdf.text_right(x + w - 4.0, bot + 5.2, headers[i], Font::Bold, 7.5, C_WHITE);
            } else {
                pdf.text(x + 4.0, bot + 5.2, headers[i], Font::Bold, 7.5, C_WHITE);
            }
            x += w;
        }
        pdf.y = bot;
    };

    pdf.ensure_space(hdr_h + 36.0);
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
                lang.pick("Verify SDS before handling", "Verifica FDS inainte de utilizare")
                    .to_owned(),
            )
        };

        let haz_lines = wrap_text(&hazard_txt, Font::Regular, 7.5, COLS[4] - 8.0);
        let name_lines = wrap_text(&name, Font::Regular, 7.8, COLS[1] - 8.0);
        let ab_lines = wrap_text(&ab_sol, Font::Regular, 7.4, COLS[3] - 8.0);
        let max_lines = haz_lines.len().max(name_lines.len()).max(ab_lines.len()).min(3);
        let row_h = (max_lines as f64 * 10.2 + 7.0).max(16.5);

        if pdf.y - row_h < FLOOR_Y {
            pdf.new_page();
            draw_hdr(pdf);
        }
        let bot = pdf.y - row_h;
        if idx % 2 == 1 {
            pdf.fill_rect(MARGIN_X, bot, CONTENT_W, row_h, C_PANEL);
        }
        pdf.hline(MARGIN_X, MARGIN_X + CONTENT_W, bot, 0.35, C_RULE);

        let top_text_y = pdf.y - 11.2;
        let mut x = MARGIN_X;

        let fsize = if measure_formula(formula, Some(phase), Font::Bold, 8.2) > COLS[0] - 6.0 {
            7.0
        } else {
            8.2
        };
        pdf.draw_formula(x + 4.0, top_text_y, formula, Some(phase), Font::Bold, fsize, C_INK);
        x += COLS[0];

        for (li, l) in name_lines.iter().take(3).enumerate() {
            pdf.text(x + 4.0, top_text_y - li as f64 * 10.2, l, Font::Regular, 7.8, C_INK);
        }
        x += COLS[1];

        pdf.text_right(x + COLS[2] - 4.0, top_text_y, &format!("{mm:.2}"), Font::Mono, 7.6, C_MUTED);
        x += COLS[2];

        for (li, l) in ab_lines.iter().take(3).enumerate() {
            pdf.text(x + 4.0, top_text_y - li as f64 * 10.2, l, Font::Regular, 7.4, C_MUTED);
        }
        x += COLS[3];

        let haz_col = if sub.is_some_and(|s| !s.hazards.trim().is_empty()) {
            C_AMBER
        } else {
            C_MUTED
        };
        for (li, l) in haz_lines.iter().take(3).enumerate() {
            pdf.text(x + 4.0, top_text_y - li as f64 * 10.2, l, Font::Regular, 7.5, haz_col);
        }

        pdf.y = bot;
    }

    pdf.y -= 10.0;
}

fn draw_prose_box(pdf: &mut PdfCanvas, text: &str, footnote: Option<&str>) {
    let lines = wrap_text(text, Font::Regular, 8.8, CONTENT_W - 20.0);
    let line_h = 12.2;

    // Emit chunked across pages if text is very long
    let mut idx = 0usize;
    while idx < lines.len() {
        let avail = (pdf.y - FLOOR_Y - 26.0).max(36.0);
        let fit = ((avail / line_h).floor() as usize).max(2);
        let end = (idx + fit).min(lines.len());
        let is_last = end == lines.len();
        let foot_extra = if is_last && footnote.is_some() { 14.0 } else { 0.0 };
        let chunk_h = 10.0 + (end - idx) as f64 * line_h + foot_extra + 6.0;

        if pdf.y - chunk_h < FLOOR_Y {
            pdf.new_page();
            continue;
        }
        let bot = pdf.y - chunk_h;
        pdf.fill_stroke_rect(MARGIN_X, bot, CONTENT_W, chunk_h, C_PANEL, 0.5, C_BORDER);
        let mut cy = pdf.y - 14.0;
        for line in &lines[idx..end] {
            if !line.is_empty() {
                pdf.text(MARGIN_X + 10.0, cy, line, Font::Regular, 8.8, C_INK);
            }
            cy -= line_h;
        }
        if is_last {
            if let Some(fn_txt) = footnote {
                pdf.text(MARGIN_X + 10.0, bot + 6.0, fn_txt, Font::Italic, 7.3, C_LIGHT_TXT);
            }
        }
        pdf.y = bot - 8.0;
        idx = end;
    }
}

fn has_printable_widgets(widgets: &[CustomWidget]) -> bool {
    widgets.iter().any(|w| match &w.kind {
        WidgetKind::DataTable { rows } => !rows.is_empty(),
        WidgetKind::Notes { text } => !text.trim().is_empty(),
        WidgetKind::Checklist { items } => !items.is_empty(),
        WidgetKind::PinnedRxn { equation, .. } => !equation.trim().is_empty(),
        WidgetKind::Reagents { .. } => false,
    })
}

fn draw_widgets_summary(pdf: &mut PdfCanvas, widgets: &[CustomWidget], lang: Lang) {
    for w in widgets {
        match &w.kind {
            WidgetKind::DataTable { rows } if !rows.is_empty() => {
                let block_h = 16.0 + rows.len() as f64 * 14.0 + 6.0;
                pdf.ensure_space(block_h.min(120.0));
                pdf.text(MARGIN_X, pdf.y - 10.0, &w.title, Font::Bold, 8.8, C_BLUE);
                pdf.y -= 15.0;
                for (i, row) in rows.iter().enumerate() {
                    pdf.ensure_space(15.0);
                    let bot = pdf.y - 14.0;
                    if i % 2 == 1 {
                        pdf.fill_rect(MARGIN_X, bot, CONTENT_W, 14.0, C_PANEL);
                    }
                    pdf.hline(MARGIN_X, MARGIN_X + CONTENT_W, bot, 0.3, C_RULE);
                    pdf.text(MARGIN_X + 6.0, bot + 3.8, &row.key, Font::Regular, 8.2, C_MUTED);
                    let val_u = if row.unit.trim().is_empty() {
                        row.value.clone()
                    } else {
                        format!("{} {}", row.value, row.unit)
                    };
                    pdf.text_right(
                        MARGIN_X + CONTENT_W - 6.0,
                        bot + 3.8,
                        &val_u,
                        Font::MonoBold,
                        8.2,
                        C_INK,
                    );
                    pdf.y = bot;
                }
                pdf.y -= 8.0;
            }
            WidgetKind::Notes { text } if !text.trim().is_empty() => {
                pdf.ensure_space(36.0);
                pdf.text(MARGIN_X, pdf.y - 9.0, &w.title, Font::Bold, 8.8, C_BLUE);
                pdf.y -= 14.0;
                draw_prose_box(pdf, text.trim(), None);
            }
            WidgetKind::Checklist { items } if !items.is_empty() => {
                pdf.ensure_space(28.0);
                pdf.text(MARGIN_X, pdf.y - 9.0, &w.title, Font::Bold, 8.8, C_BLUE);
                pdf.y -= 15.0;
                for item in items {
                    pdf.ensure_space(13.0);
                    let mark = if item.done { "[x]" } else { "[ ]" };
                    let col = if item.done { C_GREEN } else { C_INK };
                    let line = format!("{mark} {}", item.text);
                    pdf.text(MARGIN_X + 6.0, pdf.y - 9.0, &line, Font::Regular, 8.3, col);
                    pdf.y -= 12.5;
                }
                pdf.y -= 6.0;
            }
            WidgetKind::PinnedRxn {
                equation,
                note,
                temp_c,
                pressure_atm,
                yield_pct,
                ..
            } if !equation.trim().is_empty() => {
                pdf.ensure_space(34.0);
                let mut desc = format!("{}: {}", w.title, equation.trim());
                if let (Some(t), Some(p), Some(y)) = (temp_c, pressure_atm, yield_pct) {
                    let _ = write!(desc, " ({t:.1} °C, {p:.2} atm, {y:.0}%)");
                }
                if !note.trim().is_empty() {
                    let _ = write!(
                        desc,
                        " — {}: {}",
                        lang.pick("Note", "Nota"),
                        note.trim()
                    );
                }
                for l in wrap_text(&desc, Font::Regular, 8.2, CONTENT_W - 8.0) {
                    pdf.ensure_space(12.0);
                    pdf.text(MARGIN_X + 4.0, pdf.y - 9.0, &l, Font::Regular, 8.2, C_MUTED);
                    pdf.y -= 11.5;
                }
                pdf.y -= 4.0;
            }
            _ => {}
        }
    }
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
// Platform export: Desktop filesystem + OS viewer / Web Blob auto-download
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
    // shortcut: keep tiny ~15 KB blob URL alive until tab closes so Safari/Firefox never abort async download before read.
    Ok(safe_name)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{self, ExperimentRequest, QuantityUnit, ReactantInput};
    use crate::ui_widgets::{CheckItem, DataRow, WidgetAccent};

    fn sample_experiment() -> (BalancedEquation, ExperimentResult) {
        let eq = engine::balance_equation_str("2 HCl(aq) + CaCO3(s) -> CaCl2(aq) + H2O(l) + CO2(g)")
            .expect("balance");
        let req = ExperimentRequest {
            balanced: eq.clone(),
            inputs: vec![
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
            ],
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            fallback_dh_kj_mol: Some(-15.2),
        };
        let res = engine::calculate_experiment(&req);
        (eq, res)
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

        // Verify every object entry in xref points to exact `<id> 0 obj\n`
        let xref_str = std::str::from_utf8(&bytes[xref_off..])
            .expect("xref + trailer must be pure ASCII");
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
    fn generates_valid_en_and_ro_pdfs_with_exact_xref() {
        let (eq, res) = sample_experiment();
        let opts = ReportOptions {
            title: "Calcium Carbonate + Hydrochloric Acid".to_owned(),
            author: "Lab Group A".to_owned(),
            extra_notes: "Observed brisk CO2 effervescence (25 °C).".to_owned(),
            ..ReportOptions::default()
        };
        for lang in [Lang::En, Lang::Ro] {
            let pdf = build_pdf(&ReportInput {
                balanced: &eq,
                experiment: Some(&res),
                reaction_name: Some("Calcium carbonate + Hydrochloric acid"),
                reaction_category: Some(ReactionCategory::GasEvolution),
                reaction_conditions: Some("Room temperature, 1 atm"),
                reaction_observations: Some("Marble/chalk fizzes briskly evolving CO2."),
                temp_c: 25.0,
                pressure_atm: 1.0,
                yield_pct: 100.0,
                ai_explanation: Some(
                    "Reacția dintre acid clorhidric și carbonat de calciu degajă CO2 și căldură (ΔH° = -15.2 kJ/mol).",
                ),
                widgets: &[],
                lang,
                opts: &opts,
            });
            assert!(pdf.len() > 3000, "PDF unexpectedly small: {}", pdf.len());
            assert_valid_pdf_structure(&pdf);
            if let Ok(dir) = std::env::var("CHIMSIM_DUMP_PDF_DIR") {
                let p = std::path::Path::new(&dir).join(format!("sample_{}.pdf", lang.code().to_lowercase()));
                std::fs::write(p, &pdf).expect("write sample pdf");
            }
        }
    }

    #[test]
    fn paginates_long_reports_cleanly_across_multiple_pages() {
        let (eq, res) = sample_experiment();
        let long_ai = "Stoichiometric analysis confirms calcium carbonate is limiting while excess aqueous HCl remains after complete gas evolution. ".repeat(45);
        let widgets = vec![
            CustomWidget {
                id: 1,
                title: "Measured Lab Data".to_owned(),
                accent: WidgetAccent::Blue,
                collapsed: false,
                kind: WidgetKind::DataTable {
                    rows: (1..=12)
                        .map(|i| DataRow {
                            key: format!("Trial #{i} mass"),
                            value: format!("{:.2}", 5.90 + i as f64 * 0.02),
                            unit: "g".to_owned(),
                        })
                        .collect(),
                },
            },
            CustomWidget {
                id: 2,
                title: "Safety Checklist".to_owned(),
                accent: WidgetAccent::Green,
                collapsed: false,
                kind: WidgetKind::Checklist {
                    items: vec![
                        CheckItem { text: "Wear safety goggles & gloves".to_owned(), done: true },
                        CheckItem { text: "Run inside fume hood".to_owned(), done: true },
                    ],
                },
            },
        ];
        let opts = ReportOptions::default();
        let pdf = build_pdf(&ReportInput {
            balanced: &eq,
            experiment: Some(&res),
            reaction_name: Some("Multi-page Chemistry Report"),
            reaction_category: Some(ReactionCategory::GasEvolution),
            reaction_conditions: Some("25 °C, 1 atm"),
            reaction_observations: Some("Vigorous fizzing."),
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            ai_explanation: Some(&long_ai),
            widgets: &widgets,
            lang: Lang::En,
            opts: &opts,
        });
        assert_valid_pdf_structure(&pdf);
        let txt = String::from_utf8_lossy(&pdf);
        assert!(txt.contains("/Count 2") || txt.contains("/Count 3"), "expected multi-page PDF");
        assert!(txt.contains("Page 2 / "), "missing page 2 footer");
    }

    #[test]
    fn sanitizes_filenames_against_traversal_and_special_chars() {
        assert_eq!(sanitize_filename("../../evil/path:name*.pdf"), "evil-path-name.pdf");
        assert_eq!(sanitize_filename("Reacție HCl + CaCO3"), "Reactie-HCl-CaCO3.pdf");
        assert_eq!(sanitize_filename("   "), "ChimSim-Report.pdf");
        assert_eq!(civil_from_days(0), (1970, 1, 1));
    }
}
