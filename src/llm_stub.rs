//! No-op LLM stub compiled when desktop builds disable the `ai` Cargo feature.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use crate::i18n::Lang;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiBackend {
    #[default]
    Local,
    Server,
}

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

#[derive(Default)]
pub struct LlmManager {
    cache: PathBuf,
}

impl LlmManager {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cache_dir(&self) -> &Path {
        &self.cache
    }
    pub fn display_model(&self) -> &str {
        ""
    }
    pub fn backend(&self) -> AiBackend {
        AiBackend::Local
    }
    pub fn set_backend(&mut self, _backend: AiBackend, _repaint: &eframe::egui::Context) {}
    pub fn set_server_url(&mut self, _url: String) {}
    pub fn server_quota(&self) -> Option<(usize, usize)> {
        None
    }
    pub fn ensure_probed(&mut self, _repaint: &eframe::egui::Context) {}
    pub fn set_custom_gguf(&mut self, _path: String) {}
    pub fn is_model_available(&self) -> bool {
        false
    }
    pub fn is_busy(&self) -> bool {
        false
    }
    pub fn is_loaded(&self) -> bool {
        false
    }
    pub fn phase(&self) -> &LlmPhase {
        &LlmPhase::NotDownloaded
    }
    pub fn output(&self) -> &str {
        ""
    }
    pub fn cached_bytes(&self) -> u64 {
        0
    }
    pub fn start_download(&mut self, _repaint: eframe::egui::Context) {}
    pub fn explain(&mut self, _input: ReactionPromptInput, _repaint: eframe::egui::Context) {}
    pub fn cancel(&mut self) {}
    pub fn clear_output(&mut self) {}
    pub fn unload(&mut self) {}
    pub fn delete_cached_model(&mut self) -> Result<(), String> {
        Ok(())
    }
    pub fn poll(&mut self) {}
}
