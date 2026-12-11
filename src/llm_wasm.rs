//! Stub LLM manager for `wasm32` targets where in-process 0.5B GGUF CPU inference is unavailable.

use std::path::{Path, PathBuf};

use crate::i18n::Lang;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ReactionPromptInput {
    pub equation: String,
    pub reaction_name: Option<String>,
    pub category: Option<String>,
    pub conditions: Option<String>,
    pub curated_observation: Option<String>,
    pub temp_c: f64,
    pub pressure_atm: f64,
    pub yield_pct: f64,
    pub limiting: Vec<String>,
    pub excess: Vec<String>,
    pub products_summary: Vec<String>,
    pub dh_kj_mol: Option<f64>,
    pub total_heat_kj: Option<f64>,
    pub dg_kj_mol: Option<f64>,
    pub gas_produced_l: f64,
    pub est_delta_temp_c: Option<f64>,
    pub est_final_ph: Option<f64>,
    pub lang: Lang,
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum LlmPhase {
    NotDownloaded,
    Ready,
    Downloading {
        file: String,
        downloaded: u64,
        total: u64,
    },
    Loading,
    Generating {
        tokens: usize,
    },
    Error(String),
}

pub struct LlmManager {
    cache: PathBuf,
    phase: LlmPhase,
}

impl LlmManager {
    pub fn new() -> Self {
        Self {
            cache: PathBuf::new(),
            phase: LlmPhase::NotDownloaded,
        }
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache
    }

    pub fn set_custom_gguf(&mut self, _path: String) {}
    pub fn is_model_available(&self) -> bool { false }
    pub fn is_busy(&self) -> bool { false }
    pub fn is_loaded(&self) -> bool { false }
    pub fn phase(&self) -> &LlmPhase { &self.phase }
    pub fn output(&self) -> &str { "" }
    pub fn cached_bytes(&self) -> u64 { 0 }
    pub fn start_download(&mut self, _repaint: eframe::egui::Context) {}
    pub fn explain(&mut self, _input: ReactionPromptInput, _repaint: eframe::egui::Context) {}
    pub fn cancel(&mut self) {}
    pub fn clear_output(&mut self) {}
    pub fn unload(&mut self) {}
    pub fn delete_cached_model(&mut self) -> Result<(), String> { Ok(()) }
    pub fn poll(&mut self) {}
}

impl Default for LlmManager {
    fn default() -> Self {
        Self::new()
    }
}
