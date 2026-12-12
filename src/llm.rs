//! Optional local in-process LLM backend powered by ChimSim's fine-tuned Qwen2.5-0.5B
//! EN/RO model (Q4_K_M GGUF) via `llama.cpp` (`llama-cpp-2`): prefers dedicated NPU/accelerator
//! devices exposed by `ggml`, then discrete GPU, then integrated GPU (Vulkan on Linux/Windows,
//! Metal on macOS), with automatic CPU fallback.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TryRecvError};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::sampling::LlamaSampler;
use llama_cpp_2::{list_llama_ggml_backend_devices, LlamaBackendDevice, LlamaBackendDeviceType};
use serde::{Deserialize, Serialize};

use crate::community::DEFAULT_NATIVE_SERVER_URL;
use crate::i18n::Lang;

pub const MODEL_LABEL: &str = "ChimSim Qwen2.5-0.5B EN/RO (Q4_K_M, ~379 MB)";
pub const MODEL_FILENAME: &str = "chimsim-qwen2.5-0.5b-ro-q4_k_m.gguf";
pub const TOKENIZER_FILENAME: &str = "qwen2.5-0.5b-tokenizer.json";
pub const MODEL_URL: &str = "https://physim.polychroms.dev/webdav/chimsim-qwen2.5-0.5b-ro-q4_k_m.gguf";
pub const MODEL_APPROX_BYTES: u64 = 397_807_584;

const DEFAULT_DISPLAY_MODEL: &str = "ChimSim Qwen2.5-0.5B EN/RO (Q4_K_M)";
const MIN_VALID_FILE_BYTES: u64 = 1024;
const DOWNLOAD_CHUNK_BYTES: usize = 64 * 1024;
const PROGRESS_EMIT_STEP_BYTES: u64 = 256 * 1024;
const HTTP_TIMEOUT_SECS: u64 = 30;
const MAX_REDIRECTS: u32 = 10;

const MAX_TOKENS: usize = 420;
const MAX_CTX_TOKENS: usize = 2048;
const BATCH_TOKENS: usize = 512;
const ALL_GPU_LAYERS: u32 = 999;
const TEMPERATURE: f32 = 0.25;
const TOP_P: f32 = 0.85;
const REPEAT_PENALTY: f32 = 1.12;
const REPEAT_LAST_N: i32 = 64;

static BACKEND: OnceLock<Result<LlamaBackend, String>> = OnceLock::new();

fn llama_backend() -> Result<&'static LlamaBackend, String> {
    BACKEND
        .get_or_init(|| {
            let mut backend = LlamaBackend::init()
                .map_err(|err| format!("Failed to initialize llama.cpp backend: {err}"))?;
            backend.void_logs();
            Ok(backend)
        })
        .as_ref()
        .map_err(Clone::clone)
}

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

enum WorkerCmd {
    Download {
        job_id: u64,
        repaint: eframe::egui::Context,
    },
    Explain {
        job_id: u64,
        custom_gguf: String,
        input: ReactionPromptInput,
        repaint: eframe::egui::Context,
    },
    ExplainServer {
        job_id: u64,
        server_url: String,
        input: ReactionPromptInput,
        repaint: eframe::egui::Context,
    },
    ProbeQuota {
        server_url: String,
        repaint: eframe::egui::Context,
    },
    Unload {
        ack: Option<SyncSender<()>>,
    },
}

enum WorkerEvent {
    Phase {
        job_id: u64,
        phase: LlmPhase,
    },
    Loaded {
        job_id: u64,
        loaded: bool,
        gguf_path: PathBuf,
        device_label: String,
    },
    Quota {
        used: usize,
        limit: usize,
        model: Option<String>,
    },
    Unloaded {
        min_job_id: u64,
    },
    Delta {
        job_id: u64,
        text: String,
        tokens: usize,
    },
    Finished {
        job_id: u64,
    },
    Error {
        job_id: u64,
        message: String,
    },
}

struct LoadedModel {
    model: LlamaModel,
    gguf_path: PathBuf,
    device_label: String,
}

struct RemoveOnDrop {
    path: Option<PathBuf>,
}

impl RemoveOnDrop {
    fn new(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    fn disarm(&mut self) {
        self.path = None;
    }
}

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = fs::remove_file(path);
        }
    }
}

enum TaskOutcome {
    Completed,
    Cancelled,
}

pub struct LlmManager {
    cache_dir: PathBuf,
    custom_gguf: String,
    backend: AiBackend,
    server_url: String,
    server_model: Option<String>,
    server_quota: Option<(usize, usize)>,
    quota_probed: bool,
    model_label: String,
    phase: LlmPhase,
    output: String,
    loaded: bool,
    loaded_path: Option<PathBuf>,
    active_job: u64,
    cancel: Arc<AtomicBool>,
    tx: Option<Sender<WorkerCmd>>,
    rx: Option<Receiver<WorkerEvent>>,
}

impl Default for LlmManager {
    fn default() -> Self {
        Self::new()
    }
}

impl LlmManager {
    pub fn new() -> Self {
        let cache_dir = resolve_cache_dir();
        let initial_phase = if has_default_files(&cache_dir) {
            LlmPhase::Ready
        } else {
            LlmPhase::NotDownloaded
        };
        let server_url = std::env::var("CHIMSIM_SERVER_URL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_NATIVE_SERVER_URL.to_owned());
        Self {
            cache_dir,
            custom_gguf: String::new(),
            backend: AiBackend::Local,
            server_url,
            server_model: None,
            server_quota: None,
            quota_probed: false,
            model_label: DEFAULT_DISPLAY_MODEL.to_string(),
            phase: initial_phase,
            output: String::new(),
            loaded: false,
            loaded_path: None,
            active_job: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            tx: None,
            rx: None,
        }
    }

    /// Default directory: `$XDG_CACHE_HOME/chimsim/models` (or `$HOME/.cache/chimsim/models`),
    /// `~/Library/Caches/chimsim/models` on macOS, `%LOCALAPPDATA%\chimsim\models` on Windows.
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn display_model(&self) -> &str {
        match self.backend {
            AiBackend::Local => &self.model_label,
            AiBackend::Server => self
                .server_model
                .as_deref()
                .unwrap_or("chimsim-qwen2.5-0.5b-ro-q8_0.gguf (Server GPU)"),
        }
    }

    pub fn backend(&self) -> AiBackend {
        self.backend
    }

    pub fn set_backend(&mut self, backend: AiBackend, repaint: &eframe::egui::Context) {
        if self.backend == backend || self.is_busy() {
            return;
        }
        self.backend = backend;
        self.phase = self.idle_phase();
        if backend == AiBackend::Server && !self.quota_probed {
            self.quota_probed = true;
            let _ = self.send_cmd(WorkerCmd::ProbeQuota {
                server_url: self.server_url.clone(),
                repaint: repaint.clone(),
            });
        }
    }

    pub fn set_server_url(&mut self, url: String) {
        let trimmed = url.trim().trim_end_matches('/').to_owned();
        if !trimmed.is_empty() && trimmed != self.server_url {
            self.server_url = trimmed;
            self.quota_probed = false;
            self.server_quota = None;
        }
    }

    pub fn server_quota(&self) -> Option<(usize, usize)> {
        self.server_quota
    }

    pub fn ensure_probed(&mut self, repaint: &eframe::egui::Context) {
        if self.backend == AiBackend::Server && !self.quota_probed && !self.is_busy() {
            self.quota_probed = true;
            let _ = self.send_cmd(WorkerCmd::ProbeQuota {
                server_url: self.server_url.clone(),
                repaint: repaint.clone(),
            });
        }
    }

    pub fn default_model_path(&self) -> PathBuf {
        self.cache_dir.join(MODEL_FILENAME)
    }

    pub fn default_tokenizer_path(&self) -> PathBuf {
        self.cache_dir.join(TOKENIZER_FILENAME)
    }

    /// Optional user override path to a local Qwen2.5-0.5B GGUF file (empty = default cache path).
    pub fn custom_gguf(&self) -> &str {
        &self.custom_gguf
    }

    pub fn set_custom_gguf(&mut self, path: String) {
        self.custom_gguf = path;
        if !self.is_busy() {
            self.phase = self.idle_phase();
        }
    }

    pub fn is_model_available(&self) -> bool {
        if self.backend == AiBackend::Server {
            return true;
        }
        let trimmed = self.custom_gguf.trim();
        if trimmed.is_empty() {
            has_default_files(&self.cache_dir)
        } else {
            is_valid_cached_file(Path::new(trimmed))
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.phase,
            LlmPhase::Downloading { .. } | LlmPhase::Loading | LlmPhase::Generating { .. }
        )
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    pub fn phase(&self) -> &LlmPhase {
        &self.phase
    }

    pub fn output(&self) -> &str {
        &self.output
    }

    /// Total cached disk bytes of default model + tokenizer (if present).
    pub fn cached_bytes(&self) -> u64 {
        file_len_if_regular(&self.default_model_path())
            + file_len_if_regular(&self.default_tokenizer_path())
    }

    /// Download model GGUF into cache dir without generating (background thread, cancellable).
    pub fn start_download(&mut self, repaint: eframe::egui::Context) {
        self.poll();
        if self.is_busy() {
            return;
        }

        if is_valid_cached_file(&self.default_model_path()) {
            self.phase = LlmPhase::Ready;
            repaint.request_repaint();
            return;
        }

        self.cancel.store(false, Ordering::SeqCst);
        self.active_job = self.active_job.wrapping_add(1);
        let job_id = self.active_job;

        self.phase = LlmPhase::Downloading {
            file: MODEL_FILENAME.to_string(),
            downloaded: 0,
            total: MODEL_APPROX_BYTES,
        };
        repaint.request_repaint();

        if let Err(err) = self.send_cmd(WorkerCmd::Download { job_id, repaint }) {
            self.phase = LlmPhase::Error(err);
        }
    }

    /// Download (if needed and using default path), load (cached on the accelerator/RAM across calls),
    /// or send to ChimSim's GPU server when `AiBackend::Server` is selected.
    pub fn explain(&mut self, input: ReactionPromptInput, repaint: eframe::egui::Context) {
        self.poll();
        if self.is_busy() {
            return;
        }

        if self.backend == AiBackend::Server {
            self.cancel.store(false, Ordering::SeqCst);
            self.output.clear();
            self.active_job = self.active_job.wrapping_add(1);
            let job_id = self.active_job;
            self.phase = LlmPhase::Generating { tokens: 0 };
            repaint.request_repaint();

            let cmd = WorkerCmd::ExplainServer {
                job_id,
                server_url: self.server_url.clone(),
                input,
                repaint,
            };
            if let Err(err) = self.send_cmd(cmd) {
                self.phase = LlmPhase::Error(err);
            }
            return;
        }

        let (gguf_path, allow_download_gguf) =
            match resolve_target_path(&self.cache_dir, &self.custom_gguf) {
                Ok(resolved) => resolved,
                Err(msg) => {
                    self.phase = LlmPhase::Error(msg);
                    repaint.request_repaint();
                    return;
                }
            };

        let need_gguf = allow_download_gguf && !is_valid_cached_file(&gguf_path);

        self.cancel.store(false, Ordering::SeqCst);
        self.output.clear();
        self.active_job = self.active_job.wrapping_add(1);
        let job_id = self.active_job;

        self.phase = if need_gguf {
            LlmPhase::Downloading {
                file: MODEL_FILENAME.to_string(),
                downloaded: 0,
                total: MODEL_APPROX_BYTES,
            }
        } else if self.loaded && self.loaded_path.as_ref().is_some_and(|g| g == &gguf_path) {
            LlmPhase::Generating { tokens: 0 }
        } else {
            LlmPhase::Loading
        };
        repaint.request_repaint();

        let cmd = WorkerCmd::Explain {
            job_id,
            custom_gguf: self.custom_gguf.clone(),
            input,
            repaint,
        };
        if let Err(err) = self.send_cmd(cmd) {
            self.phase = LlmPhase::Error(err);
        }
    }

    /// Cancel active download or stop current token generation promptly.
    pub fn cancel(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    /// Clear streamed output text.
    pub fn clear_output(&mut self) {
        self.output.clear();
    }

    /// Drop the loaded model weights from GPU/RAM (keeps files on disk).
    pub fn unload(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.loaded = false;
        self.loaded_path = None;
        self.model_label = DEFAULT_DISPLAY_MODEL.to_string();
        if let Some(tx) = &self.tx {
            let _ = tx.send(WorkerCmd::Unload { ack: None });
        }
    }

    /// Unload weights from RAM and remove the cached default model & tokenizer files from disk.
    pub fn delete_cached_model(&mut self) -> Result<(), String> {
        self.poll();
        if self.is_busy() {
            return Err(
                "Cannot delete cached model while a download or generation is active; cancel first."
                    .to_string(),
            );
        }

        if let Some(tx) = &self.tx {
            let (ack_tx, ack_rx) = mpsc::sync_channel(1);
            if tx.send(WorkerCmd::Unload { ack: Some(ack_tx) }).is_ok() {
                let _ = ack_rx.recv();
            }
        }
        self.loaded = false;
        self.loaded_path = None;
        self.model_label = DEFAULT_DISPLAY_MODEL.to_string();

        let model_path = self.default_model_path();
        let tok_path = self.default_tokenizer_path();
        for path in [
            part_path(&model_path),
            model_path,
            part_path(&tok_path),
            tok_path,
        ] {
            remove_if_exists(&path)?;
        }

        self.phase = self.idle_phase();
        Ok(())
    }

    /// Drain queued worker thread events (non-blocking); call once per egui frame when AI panel is visible or busy.
    pub fn poll(&mut self) {
        let mut disconnected = false;
        let mut pending = Vec::new();
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(ev) => pending.push(ev),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }

        for ev in pending {
            match ev {
                WorkerEvent::Phase { job_id, phase } => {
                    if job_id == self.active_job {
                        self.phase = phase;
                    }
                }
                WorkerEvent::Loaded {
                    job_id,
                    loaded,
                    gguf_path,
                    device_label,
                } => {
                    self.loaded = loaded;
                    self.loaded_path = if loaded { Some(gguf_path) } else { None };
                    self.model_label = if loaded {
                        format!("ChimSim Qwen2.5-0.5B EN/RO ({device_label})")
                    } else {
                        DEFAULT_DISPLAY_MODEL.to_string()
                    };
                    if job_id != self.active_job && !self.is_busy() {
                        self.phase = self.idle_phase();
                    }
                }
                WorkerEvent::Quota { used, limit, model } => {
                    if limit > 0 {
                        self.server_quota = Some((used, limit));
                    }
                    if let Some(m) = model.filter(|s| !s.trim().is_empty()) {
                        self.server_model = Some(format!("{m} (Server GPU)"));
                    }
                }
                WorkerEvent::Unloaded { min_job_id } => {
                    if self.active_job <= min_job_id {
                        self.loaded = false;
                        self.loaded_path = None;
                        self.model_label = DEFAULT_DISPLAY_MODEL.to_string();
                    }
                }
                WorkerEvent::Delta {
                    job_id,
                    text,
                    tokens,
                } => {
                    if job_id == self.active_job {
                        self.output.push_str(&text);
                        self.phase = LlmPhase::Generating { tokens };
                    }
                }
                WorkerEvent::Finished { job_id } => {
                    if job_id == self.active_job {
                        self.phase = self.idle_phase();
                    }
                }
                WorkerEvent::Error { job_id, message } => {
                    if job_id == self.active_job {
                        self.phase = LlmPhase::Error(message);
                    }
                }
            }
        }

        if disconnected {
            self.tx = None;
            self.rx = None;
            self.loaded = false;
            self.loaded_path = None;
            self.model_label = DEFAULT_DISPLAY_MODEL.to_string();
            if self.is_busy() {
                self.phase =
                    LlmPhase::Error("Local LLM worker thread stopped unexpectedly.".to_string());
            }
        }
    }

    fn idle_phase(&self) -> LlmPhase {
        if self.is_model_available() {
            LlmPhase::Ready
        } else {
            LlmPhase::NotDownloaded
        }
    }

    fn send_cmd(&mut self, cmd: WorkerCmd) -> Result<(), String> {
        self.ensure_worker()?;
        let first_err = match &self.tx {
            Some(tx) => tx.send(cmd),
            None => return Err("Failed to initialize local LLM worker thread.".to_string()),
        };
        if let Err(mpsc::SendError(cmd)) = first_err {
            self.tx = None;
            self.rx = None;
            self.loaded = false;
            self.loaded_path = None;
            self.model_label = DEFAULT_DISPLAY_MODEL.to_string();
            self.ensure_worker()?;
            self.tx
                .as_ref()
                .ok_or_else(|| "Failed to restart local LLM worker thread.".to_string())?
                .send(cmd)
                .map_err(|_| "Local LLM worker thread is unavailable.".to_string())
        } else {
            Ok(())
        }
    }

    fn ensure_worker(&mut self) -> Result<(), String> {
        if self.tx.is_some() {
            return Ok(());
        }
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        let cache_dir = self.cache_dir.clone();
        let cancel = Arc::clone(&self.cancel);
        thread::Builder::new()
            .name("chimsim-llm".to_string())
            .spawn(move || worker_loop(cache_dir, cancel, cmd_rx, ev_tx))
            .map_err(|err| format!("Failed to spawn local LLM worker thread: {err}"))?;
        self.tx = Some(cmd_tx);
        self.rx = Some(ev_rx);
        Ok(())
    }
}

fn worker_loop(
    cache_dir: PathBuf,
    cancel: Arc<AtomicBool>,
    cmd_rx: Receiver<WorkerCmd>,
    ev_tx: Sender<WorkerEvent>,
) {
    let mut loaded: Option<LoadedModel> = None;
    let mut last_job_id: u64 = 0;

    while let Ok(cmd) = cmd_rx.recv() {
        match cmd {
            WorkerCmd::Download { job_id, repaint } => {
                last_job_id = job_id;
                let res = ensure_default_downloads(&cache_dir, job_id, &cancel, &ev_tx, &repaint);
                emit_outcome(job_id, res, &ev_tx, &repaint);
            }
            WorkerCmd::Explain {
                job_id,
                custom_gguf,
                input,
                repaint,
            } => {
                last_job_id = job_id;
                let res = run_explain(
                    &cache_dir,
                    &custom_gguf,
                    &input,
                    job_id,
                    &cancel,
                    &mut loaded,
                    &ev_tx,
                    &repaint,
                );
                emit_outcome(job_id, res, &ev_tx, &repaint);
            }
            WorkerCmd::ExplainServer {
                job_id,
                server_url,
                input,
                repaint,
            } => {
                last_job_id = job_id;
                let res = run_server_explain(&server_url, &input, job_id, &cancel, &ev_tx, &repaint);
                emit_outcome(job_id, res, &ev_tx, &repaint);
            }
            WorkerCmd::ProbeQuota {
                server_url,
                repaint,
            } => {
                if let Some((used, limit, model)) = run_probe_quota(&server_url) {
                    emit_event(&ev_tx, &repaint, WorkerEvent::Quota { used, limit, model });
                }
            }
            WorkerCmd::Unload { ack } => {
                loaded = None;
                let _ = ev_tx.send(WorkerEvent::Unloaded {
                    min_job_id: last_job_id,
                });
                if let Some(ack) = ack {
                    let _ = ack.send(());
                }
            }
        }
    }
}

fn emit_event(ev_tx: &Sender<WorkerEvent>, repaint: &eframe::egui::Context, event: WorkerEvent) {
    let _ = ev_tx.send(event);
    repaint.request_repaint();
}

fn emit_outcome(
    job_id: u64,
    result: Result<TaskOutcome, String>,
    ev_tx: &Sender<WorkerEvent>,
    repaint: &eframe::egui::Context,
) {
    let event = match result {
        Ok(TaskOutcome::Completed | TaskOutcome::Cancelled) => WorkerEvent::Finished { job_id },
        Err(message) => WorkerEvent::Error { job_id, message },
    };
    emit_event(ev_tx, repaint, event);
}

#[derive(Serialize)]
struct ServerChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct ServerChatRequest<'a> {
    messages: [ServerChatMessage<'a>; 2],
    max_tokens: u32,
    temperature: f32,
    top_p: f32,
    stream: bool,
}

#[derive(Deserialize)]
struct ServerQuotaPayload {
    #[serde(default)]
    used: usize,
    #[serde(default)]
    limit: usize,
    #[serde(default)]
    model: String,
}

#[derive(Deserialize)]
struct ServerChatChoiceMsg {
    #[serde(default)]
    content: String,
}

#[derive(Deserialize)]
struct ServerChatChoice {
    message: ServerChatChoiceMsg,
}

#[derive(Deserialize)]
struct ServerChatResponse {
    #[serde(default)]
    choices: Vec<ServerChatChoice>,
    #[serde(default)]
    model: String,
    #[serde(default)]
    quota: Option<ServerQuotaPayload>,
}

fn build_server_agent(timeout_secs: u64) -> ureq::Agent {
    let timeout = Some(Duration::from_secs(timeout_secs));
    ureq::Agent::config_builder()
        .max_redirects(5)
        .timeout_resolve(timeout)
        .timeout_connect(timeout)
        .timeout_send_request(timeout)
        .timeout_recv_response(timeout)
        .timeout_per_read(timeout)
        .http_status_as_error(false)
        .user_agent(concat!("ChimSim/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn server_endpoint(server_url: &str, path: &str) -> Result<String, String> {
    let base = server_url.trim().trim_end_matches('/');
    if !base.starts_with("http://") && !base.starts_with("https://") {
        return Err(format!("Invalid server URL '{base}'."));
    }
    Ok(format!("{base}{path}"))
}

fn run_probe_quota(server_url: &str) -> Option<(usize, usize, Option<String>)> {
    let url = server_endpoint(server_url, "/api/ai/quota?scope=desktop").ok()?;
    let mut resp = build_server_agent(10).get(&url).call().ok()?;
    let body = resp.body_mut().read_to_string().ok()?;
    let q: ServerQuotaPayload = serde_json::from_str(&body).ok()?;
    if q.limit == 0 {
        return None;
    }
    let model = (!q.model.trim().is_empty()).then(|| q.model.trim().to_owned());
    Some((q.used, q.limit, model))
}

fn run_server_explain(
    server_url: &str,
    input: &ReactionPromptInput,
    job_id: u64,
    cancel: &AtomicBool,
    ev_tx: &Sender<WorkerEvent>,
    repaint: &eframe::egui::Context,
) -> Result<TaskOutcome, String> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(TaskOutcome::Cancelled);
    }
    let url = server_endpoint(server_url, "/api/ai/desktop/chat")?;
    let (system, user) = build_messages(input);
    let req_body = serde_json::to_string(&ServerChatRequest {
        messages: [
            ServerChatMessage { role: "system", content: system },
            ServerChatMessage { role: "user", content: &user },
        ],
        max_tokens: MAX_TOKENS as u32,
        temperature: TEMPERATURE,
        top_p: TOP_P,
        stream: false,
    })
    .map_err(|e| e.to_string())?;

    let mut resp = build_server_agent(180)
        .post(&url)
        .header("Content-Type", "application/json")
        .send(req_body)
        .map_err(|err| format!("Server AI request failed: {err}"))?;

    if cancel.load(Ordering::Relaxed) {
        return Ok(TaskOutcome::Cancelled);
    }

    let status = resp.status().as_u16();
    let body = resp
        .body_mut()
        .read_to_string()
        .map_err(|err| format!("Failed to read server AI response: {err}"))?;

    if status >= 400 {
        let detail = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v.get("detail").and_then(|d| d.as_str()).map(str::to_owned))
            .unwrap_or_else(|| format!("Server AI HTTP {status}: {}", body.trim()));
        if status == 429 {
            emit_event(
                ev_tx,
                repaint,
                WorkerEvent::Quota {
                    used: 10,
                    limit: 10,
                    model: None,
                },
            );
        }
        return Err(detail);
    }

    let parsed: ServerChatResponse =
        serde_json::from_str(&body).map_err(|err| format!("Invalid server AI JSON: {err}"))?;
    if let Some(q) = parsed.quota.filter(|q| q.limit > 0) {
        let m = (!q.model.trim().is_empty())
            .then(|| q.model)
            .or_else(|| (!parsed.model.trim().is_empty()).then_some(parsed.model.clone()));
        emit_event(
            ev_tx,
            repaint,
            WorkerEvent::Quota {
                used: q.used,
                limit: q.limit,
                model: m,
            },
        );
    }
    let text = parsed
        .choices
        .into_iter()
        .next()
        .map(|c| c.message.content.trim().to_owned())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Server AI returned an empty explanation.".to_owned())?;
    let tok_est = text.split_whitespace().count().max(1);
    emit_event(
        ev_tx,
        repaint,
        WorkerEvent::Delta {
            job_id,
            text,
            tokens: tok_est,
        },
    );
    Ok(TaskOutcome::Completed)
}

fn ensure_default_downloads(
    cache_dir: &Path,
    job_id: u64,
    cancel: &AtomicBool,
    ev_tx: &Sender<WorkerEvent>,
    repaint: &eframe::egui::Context,
) -> Result<TaskOutcome, String> {
    let model_dest = cache_dir.join(MODEL_FILENAME);
    if !is_valid_cached_file(&model_dest) {
        return download_file(
            MODEL_URL,
            &model_dest,
            MODEL_FILENAME,
            MODEL_APPROX_BYTES,
            job_id,
            cancel,
            ev_tx,
            repaint,
        );
    }
    Ok(TaskOutcome::Completed)
}

#[allow(clippy::too_many_arguments)]
fn run_explain(
    cache_dir: &Path,
    custom_gguf: &str,
    input: &ReactionPromptInput,
    job_id: u64,
    cancel: &AtomicBool,
    loaded: &mut Option<LoadedModel>,
    ev_tx: &Sender<WorkerEvent>,
    repaint: &eframe::egui::Context,
) -> Result<TaskOutcome, String> {
    let (gguf_path, allow_download_gguf) = resolve_target_path(cache_dir, custom_gguf)?;

    if allow_download_gguf && !is_valid_cached_file(&gguf_path) {
        if let TaskOutcome::Cancelled = download_file(
            MODEL_URL,
            &gguf_path,
            MODEL_FILENAME,
            MODEL_APPROX_BYTES,
            job_id,
            cancel,
            ev_tx,
            repaint,
        )? {
            return Ok(TaskOutcome::Cancelled);
        }
    }

    if cancel.load(Ordering::Relaxed) {
        return Ok(TaskOutcome::Cancelled);
    }

    let needs_reload = loaded
        .as_ref()
        .is_none_or(|active| active.gguf_path != gguf_path);

    if needs_reload {
        *loaded = None;
        emit_event(
            ev_tx,
            repaint,
            WorkerEvent::Phase {
                job_id,
                phase: LlmPhase::Loading,
            },
        );
        let state = load_model(&gguf_path)?;
        let device_label = state.device_label.clone();
        *loaded = Some(state);
        emit_event(
            ev_tx,
            repaint,
            WorkerEvent::Loaded {
                job_id,
                loaded: true,
                gguf_path,
                device_label,
            },
        );
    }

    if cancel.load(Ordering::Relaxed) {
        return Ok(TaskOutcome::Cancelled);
    }

    let active = loaded
        .as_ref()
        .ok_or_else(|| "Model weights were not loaded.".to_string())?;
    generate_explanation(active, input, job_id, cancel, ev_tx, repaint)
}

fn is_software_device(description: &str) -> bool {
    let lower = description.to_ascii_lowercase();
    lower.contains("llvmpipe")
        || lower.contains("lavapipe")
        || lower.contains("swiftshader")
        || lower.contains("microsoft basic render")
}

fn device_priority(dev: &LlamaBackendDevice) -> Option<u8> {
    if is_software_device(&dev.description) {
        return None;
    }
    match dev.device_type {
        LlamaBackendDeviceType::Accelerator => Some(3),
        LlamaBackendDeviceType::Gpu => Some(2),
        LlamaBackendDeviceType::IntegratedGpu => Some(1),
        LlamaBackendDeviceType::Cpu | LlamaBackendDeviceType::Unknown => None,
    }
}

fn pick_compute_device(devices: &[LlamaBackendDevice]) -> Option<&LlamaBackendDevice> {
    devices
        .iter()
        .filter_map(|dev| Some((device_priority(dev)?, dev.memory_total, dev)))
        .max_by_key(|(prio, mem, _)| (*prio, *mem))
        .map(|(_, _, dev)| dev)
}

fn format_device_label(dev: Option<&LlamaBackendDevice>) -> String {
    let Some(dev) = dev else {
        return "CPU".to_string();
    };
    let raw = if dev.description.trim().is_empty() {
        dev.name.trim()
    } else {
        dev.description.trim()
    };
    let clean = raw
        .split_once(" (")
        .map(|(head, _)| head.trim())
        .filter(|head| !head.is_empty())
        .unwrap_or(raw);
    let prefix = match dev.device_type {
        LlamaBackendDeviceType::Accelerator => "NPU",
        _ => dev.backend.trim(),
    };
    if prefix.is_empty() {
        clean.to_string()
    } else {
        format!("{prefix}: {clean}")
    }
}

fn load_model(gguf_path: &Path) -> Result<LoadedModel, String> {
    let backend = llama_backend()?;
    let devices = list_llama_ggml_backend_devices();
    let preferred = pick_compute_device(&devices);

    if let Some(dev) = preferred {
        if let Ok(params) = LlamaModelParams::default()
            .with_n_gpu_layers(ALL_GPU_LAYERS)
            .with_devices(&[dev.index])
        {
            if let Ok(model) = LlamaModel::load_from_file(backend, gguf_path, &params) {
                return Ok(LoadedModel {
                    model,
                    gguf_path: gguf_path.to_path_buf(),
                    device_label: format_device_label(Some(dev)),
                });
            }
        }
    }

    let cpu_params = LlamaModelParams::default().with_n_gpu_layers(0);
    let model = LlamaModel::load_from_file(backend, gguf_path, &cpu_params).map_err(|err| {
        format!(
            "Failed to load GGUF model '{}': {err}",
            gguf_path.display()
        )
    })?;
    let device_label = if preferred.is_some() {
        "CPU (fallback)".to_string()
    } else {
        "CPU".to_string()
    };
    Ok(LoadedModel {
        model,
        gguf_path: gguf_path.to_path_buf(),
        device_label,
    })
}

fn generate_explanation(
    active: &LoadedModel,
    input: &ReactionPromptInput,
    job_id: u64,
    cancel: &AtomicBool,
    ev_tx: &Sender<WorkerEvent>,
    repaint: &eframe::egui::Context,
) -> Result<TaskOutcome, String> {
    emit_event(
        ev_tx,
        repaint,
        WorkerEvent::Phase {
            job_id,
            phase: LlmPhase::Generating { tokens: 0 },
        },
    );

    let backend = llama_backend()?;
    let vocab = active.model.vocab();
    let prompt = build_prompt(input);
    let prompt_tokens = vocab.tokenize(prompt.as_bytes(), false, true);
    if prompt_tokens.is_empty() {
        return Err("Prompt produced zero tokens.".to_string());
    }

    let needed_ctx = prompt_tokens.len().saturating_add(MAX_TOKENS).saturating_add(64);
    let n_ctx = needed_ctx.clamp(1024, MAX_CTX_TOKENS);
    if prompt_tokens.len() >= n_ctx {
        return Err(format!(
            "Prompt is too long ({} tokens, max {}).",
            prompt_tokens.len(),
            n_ctx - 1
        ));
    }

    let threads = thread::available_parallelism()
        .map(|n| n.get().clamp(1, 8) as i32)
        .unwrap_or(4);
    let ctx_params = LlamaContextParams::default()
        .with_n_ctx(NonZeroU32::new(n_ctx as u32))
        .with_n_batch(BATCH_TOKENS as u32)
        .with_n_threads(threads)
        .with_n_threads_batch(threads);
    let mut ctx = active
        .model
        .new_context(backend, ctx_params)
        .map_err(|err| format!("Failed to create inference context: {err}"))?;

    let mut batch = LlamaBatch::new(BATCH_TOKENS, 1);
    let total_prompt = prompt_tokens.len();
    let mut pos: i32 = 0;
    let mut last_logits_idx: i32 = 0;
    for chunk in prompt_tokens.chunks(BATCH_TOKENS) {
        if cancel.load(Ordering::Relaxed) {
            return Ok(TaskOutcome::Cancelled);
        }
        batch.clear();
        for (i, &tok) in chunk.iter().enumerate() {
            let is_last = (pos as usize) + 1 == total_prompt;
            batch
                .add(tok, pos, &[0], is_last)
                .map_err(|err| format!("Failed to enqueue prompt token: {err}"))?;
            if is_last {
                last_logits_idx = i as i32;
            }
            pos += 1;
        }
        ctx.decode(&mut batch)
            .map_err(|err| format!("Model prefill failed: {err}"))?;
    }

    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_nanos() & u128::from(u32::MAX)) as u32)
        .unwrap_or(42);
    let mut sampler = LlamaSampler::chain_simple([
        LlamaSampler::penalties(vocab.n_tokens(), REPEAT_LAST_N, REPEAT_PENALTY, 0.0, 0.0),
        LlamaSampler::top_p(TOP_P, 1),
        LlamaSampler::temp(TEMPERATURE),
        LlamaSampler::dist(seed),
    ]);

    let mut raw_bytes: Vec<u8> = Vec::new();
    let mut emitted = String::new();
    for step in 0..MAX_TOKENS {
        if cancel.load(Ordering::Relaxed) {
            return Ok(TaskOutcome::Cancelled);
        }

        let next_token = sampler.sample(&ctx, last_logits_idx);
        if vocab.is_eog(next_token) {
            break;
        }

        raw_bytes.extend_from_slice(&vocab.token_to_piece(next_token, false, None));
        let token_count = step + 1;
        let decoded = String::from_utf8_lossy(&raw_bytes);
        let stable = decoded.trim_start().trim_end_matches('\u{FFFD}');
        if let Some(delta) = stable.strip_prefix(&emitted) {
            if !delta.is_empty() {
                let delta_owned = delta.to_string();
                emitted.push_str(delta);
                emit_event(
                    ev_tx,
                    repaint,
                    WorkerEvent::Delta {
                        job_id,
                        text: delta_owned,
                        tokens: token_count,
                    },
                );
            } else {
                emit_event(
                    ev_tx,
                    repaint,
                    WorkerEvent::Phase {
                        job_id,
                        phase: LlmPhase::Generating {
                            tokens: token_count,
                        },
                    },
                );
            }
        } else {
            emit_event(
                ev_tx,
                repaint,
                WorkerEvent::Phase {
                    job_id,
                    phase: LlmPhase::Generating {
                        tokens: token_count,
                    },
                },
            );
        }

        if token_count == MAX_TOKENS || cancel.load(Ordering::Relaxed) {
            break;
        }

        batch.clear();
        batch
            .add(next_token, pos, &[0], true)
            .map_err(|err| format!("Failed to enqueue decode token: {err}"))?;
        ctx.decode(&mut batch)
            .map_err(|err| format!("Model decode step failed: {err}"))?;
        last_logits_idx = 0;
        pos += 1;
    }

    if cancel.load(Ordering::Relaxed) {
        Ok(TaskOutcome::Cancelled)
    } else {
        Ok(TaskOutcome::Completed)
    }
}

#[allow(clippy::too_many_arguments)]
fn download_file(
    url: &str,
    dest: &Path,
    display_name: &str,
    fallback_total: u64,
    job_id: u64,
    cancel: &AtomicBool,
    ev_tx: &Sender<WorkerEvent>,
    repaint: &eframe::egui::Context,
) -> Result<TaskOutcome, String> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(TaskOutcome::Cancelled);
    }

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            format!(
                "Failed to create cache directory '{}': {err}",
                parent.display()
            )
        })?;
    }

    let timeout = Some(Duration::from_secs(HTTP_TIMEOUT_SECS));
    let config = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(MAX_REDIRECTS)
        .timeout_resolve(timeout)
        .timeout_connect(timeout)
        .timeout_send_request(timeout)
        .timeout_recv_response(timeout)
        .timeout_per_read(timeout)
        .user_agent(concat!("ChimSim/", env!("CARGO_PKG_VERSION")))
        .build();
    let agent: ureq::Agent = config.into();

    let mut response = agent
        .get(url)
        .call()
        .map_err(|err| format!("Download failed for {display_name}: {err}"))?;

    let is_identity = response
        .headers()
        .get("content-encoding")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("identity"))
        .unwrap_or(true);
    let expected_len = if is_identity {
        response.body().content_length()
    } else {
        None
    };
    let progress_total = expected_len.unwrap_or(fallback_total);

    if let Some(len) = expected_len {
        if len <= MIN_VALID_FILE_BYTES {
            return Err(format!(
                "Unexpectedly small download for {display_name} ({len} bytes)."
            ));
        }
    }

    let tmp_path = part_path(dest);
    let mut guard = RemoveOnDrop::new(tmp_path.clone());
    let file = File::create(&tmp_path).map_err(|err| {
        format!(
            "Failed to create temporary file '{}': {err}",
            tmp_path.display()
        )
    })?;
    let mut writer = BufWriter::new(file);
    let mut reader = response.body_mut().as_reader();
    let mut buf = vec![0u8; DOWNLOAD_CHUNK_BYTES];
    let mut downloaded: u64 = 0;
    let mut last_reported: u64 = 0;

    emit_event(
        ev_tx,
        repaint,
        WorkerEvent::Phase {
            job_id,
            phase: LlmPhase::Downloading {
                file: display_name.to_string(),
                downloaded: 0,
                total: progress_total,
            },
        },
    );

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(TaskOutcome::Cancelled);
        }

        let read_bytes = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(TaskOutcome::Cancelled);
                }
                return Err(format!("Network error while reading {display_name}: {err}"));
            }
        };

        writer
            .write_all(&buf[..read_bytes])
            .map_err(|err| format!("Failed writing {display_name} to disk: {err}"))?;
        downloaded = downloaded.saturating_add(read_bytes as u64);

        if downloaded.saturating_sub(last_reported) >= PROGRESS_EMIT_STEP_BYTES {
            last_reported = downloaded;
            emit_event(
                ev_tx,
                repaint,
                WorkerEvent::Phase {
                    job_id,
                    phase: LlmPhase::Downloading {
                        file: display_name.to_string(),
                        downloaded,
                        total: progress_total.max(downloaded),
                    },
                },
            );
        }
    }

    writer
        .flush()
        .map_err(|err| format!("Failed flushing {display_name} to disk: {err}"))?;
    drop(writer);

    if let Some(expected) = expected_len {
        if downloaded != expected {
            return Err(format!(
                "Incomplete download for {display_name}: got {downloaded} of {expected} bytes."
            ));
        }
    }
    if downloaded <= MIN_VALID_FILE_BYTES {
        return Err(format!(
            "Downloaded file {display_name} is unexpectedly small ({downloaded} bytes)."
        ));
    }

    emit_event(
        ev_tx,
        repaint,
        WorkerEvent::Phase {
            job_id,
            phase: LlmPhase::Downloading {
                file: display_name.to_string(),
                downloaded,
                total: expected_len.unwrap_or(downloaded),
            },
        },
    );

    remove_if_exists(dest)?;
    fs::rename(&tmp_path, dest).map_err(|err| {
        format!(
            "Failed moving downloaded file into '{}': {err}",
            dest.display()
        )
    })?;
    guard.disarm();

    Ok(TaskOutcome::Completed)
}

pub(crate) fn build_prompt(input: &ReactionPromptInput) -> String {
    let (system, user) = build_messages(input);
    format!(
        "<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n"
    )
}

fn build_messages(input: &ReactionPromptInput) -> (&'static str, String) {
    let system = match input.lang {
        Lang::En => concat!(
            "You are a concise, accurate chemistry tutor inside ChimSim. ",
            "Write 3 to 5 sentences in plain English explaining the reaction ",
            "(no markdown headings, bold markup, or bullet lists). ",
            "Cover the reaction type or mechanism, what happens physically or observably, ",
            "and interpret the limiting/excess reagents, heat flow (strictly matching the sign of ΔH°), ",
            "and spontaneity from the supplied calculated data without inventing numbers or contradicting ΔH°."
        ),
        Lang::Ro => concat!(
            "Ești un profesor de chimie concis și precis din ChimSim. ",
            "Scrie 3 până la 5 propoziții în limba română naturală, cu diacritice corecte (ă, â, î, ș, ț), ",
            "care explică reacția în text simplu (fără titluri markdown, marcaje bold sau liste cu puncte). ",
            "Prezintă tipul sau mecanismul reacției, ce se observă fizic sau chimic ",
            "și interpretează reactantul limitant/în exces, schimbul termic (strict conform semnului ΔH°) ",
            "și spontaneitatea pe baza datelor calculate furnizate, fără a inventa valori sau a contrazice ΔH°."
        ),
    };

    let mut user = String::new();
    match input.lang {
        Lang::En => {
            user.push_str(&format!("Balanced equation: {}\n", input.equation));
            if let Some(name) = non_empty(input.reaction_name.as_deref()) {
                user.push_str(&format!("Reaction name: {name}\n"));
            }
            if let Some(cat) = non_empty(input.category.as_deref()) {
                user.push_str(&format!("Category: {cat}\n"));
            }
            if let Some(cond) = non_empty(input.conditions.as_deref()) {
                user.push_str(&format!("Reaction conditions: {cond}\n"));
            }
            if let Some(obs) = non_empty(input.curated_observation.as_deref()) {
                user.push_str(&format!("Observed behavior: {obs}\n"));
            }
            user.push_str(&format!(
                "Operating state: {:.1} °C, {:.2} atm, yield {:.1}%\n",
                input.temp_c, input.pressure_atm, input.yield_pct
            ));
            if !input.limiting.is_empty() {
                user.push_str(&format!(
                    "Limiting reagent(s): {}\n",
                    input.limiting.join(", ")
                ));
            }
            if !input.excess.is_empty() {
                user.push_str(&format!("Excess reagent(s): {}\n", input.excess.join(", ")));
            }
            if !input.products_summary.is_empty() {
                user.push_str(&format!("Products: {}\n", input.products_summary.join(", ")));
            }
            if let Some(dh) = input.dh_kj_mol {
                let kind = thermal_label(dh, Lang::En);
                user.push_str(&format!("ΔH°: {dh:+.2} kJ/mol ({kind})\n"));
            }
            if let Some(q) = input.total_heat_kj {
                let dir = if q < 0.0 {
                    "released"
                } else if q > 0.0 {
                    "absorbed"
                } else {
                    "neutral"
                };
                user.push_str(&format!("Total heat change: {q:+.2} kJ ({dir})\n"));
            }
            if let Some(dg) = input.dg_kj_mol {
                let kind = spontaneity_label(dg, Lang::En);
                user.push_str(&format!("ΔG°: {dg:+.2} kJ/mol ({kind})\n"));
            }
            if input.gas_produced_l > 0.0 {
                user.push_str(&format!("Gas produced: {:.3} L\n", input.gas_produced_l));
            }
            if let Some(dt) = input.est_delta_temp_c {
                user.push_str(&format!("Estimated temperature change ΔT: {dt:+.2} °C\n"));
            }
            if let Some(ph) = input.est_final_ph {
                user.push_str(&format!("Estimated final pH: {ph:.2}\n"));
            }
            user.push_str("Explain this reaction clearly in 3-5 plain-text sentences.");
        }
        Lang::Ro => {
            user.push_str(&format!("Ecuația echilibrată: {}\n", input.equation));
            if let Some(name) = non_empty(input.reaction_name.as_deref()) {
                user.push_str(&format!("Denumirea reacției: {name}\n"));
            }
            if let Some(cat) = non_empty(input.category.as_deref()) {
                user.push_str(&format!("Categorie: {cat}\n"));
            }
            if let Some(cond) = non_empty(input.conditions.as_deref()) {
                user.push_str(&format!("Condiții de reacție: {cond}\n"));
            }
            if let Some(obs) = non_empty(input.curated_observation.as_deref()) {
                user.push_str(&format!("Observații: {obs}\n"));
            }
            user.push_str(&format!(
                "Parametri: {:.1} °C, {:.2} atm, randament {:.1}%\n",
                input.temp_c, input.pressure_atm, input.yield_pct
            ));
            if !input.limiting.is_empty() {
                user.push_str(&format!(
                    "Reactant limitant: {}\n",
                    input.limiting.join(", ")
                ));
            }
            if !input.excess.is_empty() {
                user.push_str(&format!("Reactant în exces: {}\n", input.excess.join(", ")));
            }
            if !input.products_summary.is_empty() {
                user.push_str(&format!("Produși: {}\n", input.products_summary.join(", ")));
            }
            if let Some(dh) = input.dh_kj_mol {
                let kind = thermal_label(dh, Lang::Ro);
                user.push_str(&format!("ΔH°: {dh:+.2} kJ/mol ({kind})\n"));
            }
            if let Some(q) = input.total_heat_kj {
                let dir = if q < 0.0 {
                    "eliberată"
                } else if q > 0.0 {
                    "absorbită"
                } else {
                    "neutră"
                };
                user.push_str(&format!("Căldură totală schimbată: {q:+.2} kJ ({dir})\n"));
            }
            if let Some(dg) = input.dg_kj_mol {
                let kind = spontaneity_label(dg, Lang::Ro);
                user.push_str(&format!("ΔG°: {dg:+.2} kJ/mol ({kind})\n"));
            }
            if input.gas_produced_l > 0.0 {
                user.push_str(&format!("Gaz degajat: {:.3} L\n", input.gas_produced_l));
            }
            if let Some(dt) = input.est_delta_temp_c {
                user.push_str(&format!("Variație estimată de temperatură ΔT: {dt:+.2} °C\n"));
            }
            if let Some(ph) = input.est_final_ph {
                user.push_str(&format!("pH final estimat: {ph:.2}\n"));
            }
            user.push_str("Explică clar această reacție în limba română, în 3-5 propoziții de text simplu.");
        }
    }

    (system, user)
}

fn thermal_label(dh: f64, lang: Lang) -> &'static str {
    if dh < 0.0 {
        lang.pick("exothermic", "exotermă")
    } else if dh > 0.0 {
        lang.pick("endothermic", "endotermă")
    } else {
        lang.pick("thermoneutral", "termoneutră")
    }
}

fn spontaneity_label(dg: f64, lang: Lang) -> &'static str {
    if dg < 0.0 {
        lang.pick("spontaneous at standard state", "spontană în stare standard")
    } else if dg > 0.0 {
        lang.pick(
            "non-spontaneous at standard state",
            "nespontană în stare standard",
        )
    } else {
        lang.pick("at equilibrium", "la echilibru")
    }
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|s| !s.is_empty())
}

fn resolve_target_path(cache_dir: &Path, custom_gguf: &str) -> Result<(PathBuf, bool), String> {
    let trimmed = custom_gguf.trim();
    if trimmed.is_empty() {
        return Ok((cache_dir.join(MODEL_FILENAME), true));
    }

    let gguf_path = PathBuf::from(trimmed);
    let meta = fs::metadata(&gguf_path)
        .map_err(|err| format!("Custom GGUF file not found ('{}'): {err}", gguf_path.display()))?;
    if !meta.is_file() || meta.len() <= MIN_VALID_FILE_BYTES {
        return Err(format!(
            "Custom GGUF path is not a valid model file: '{}'",
            gguf_path.display()
        ));
    }

    Ok((gguf_path, false))
}

fn resolve_cache_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = env_non_empty("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Caches")
                .join("chimsim")
                .join("models");
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(local) = env_non_empty("LOCALAPPDATA") {
            return PathBuf::from(local).join("chimsim").join("models");
        }
        if let Some(profile) = env_non_empty("USERPROFILE") {
            return PathBuf::from(profile)
                .join("AppData")
                .join("Local")
                .join("chimsim")
                .join("models");
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = env_non_empty("XDG_CACHE_HOME") {
            return PathBuf::from(xdg).join("chimsim").join("models");
        }
        if let Some(home) = env_non_empty("HOME") {
            return PathBuf::from(home)
                .join(".cache")
                .join("chimsim")
                .join("models");
        }
    }

    PathBuf::from(".chimsim").join("models")
}

fn env_non_empty(key: &str) -> Option<OsString> {
    std::env::var_os(key).filter(|v| !v.is_empty())
}

fn part_path(dest: &Path) -> PathBuf {
    let mut raw = dest.as_os_str().to_os_string();
    raw.push(".part");
    PathBuf::from(raw)
}

fn file_len_if_regular(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .unwrap_or(0)
}

fn is_valid_cached_file(path: &Path) -> bool {
    file_len_if_regular(path) > MIN_VALID_FILE_BYTES
}

fn has_default_files(cache_dir: &Path) -> bool {
    is_valid_cached_file(&cache_dir.join(MODEL_FILENAME))
}

fn remove_if_exists(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!("Failed to remove '{}': {err}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_input(lang: Lang) -> ReactionPromptInput {
        ReactionPromptInput {
            equation: "HCl + NaOH -> NaCl + H2O".to_string(),
            reaction_name: Some("Strong acid-base neutralization".to_string()),
            category: Some("Neutralization".to_string()),
            conditions: Some("Aqueous solution, room temperature".to_string()),
            curated_observation: Some("Clear colorless solution warms noticeably.".to_string()),
            temp_c: 25.0,
            pressure_atm: 1.0,
            yield_pct: 100.0,
            limiting: vec!["HCl (0.50 mol)".to_string()],
            excess: vec!["NaOH (0.20 mol left)".to_string()],
            products_summary: vec!["NaCl (0.50 mol)".to_string(), "H2O (0.50 mol)".to_string()],
            dh_kj_mol: Some(-57.32),
            total_heat_kj: Some(-28.66),
            dg_kj_mol: Some(-79.90),
            gas_produced_l: 0.0,
            est_delta_temp_c: Some(6.85),
            est_final_ph: Some(13.30),
            lang,
        }
    }

    #[test]
    fn build_prompt_english_contains_chatml_and_grounded_fields() {
        let prompt = build_prompt(&sample_input(Lang::En));
        assert!(prompt.starts_with("<|im_start|>system\n"));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
        assert!(prompt.contains("plain English"));
        assert!(prompt.contains("HCl + NaOH -> NaCl + H2O"));
        assert!(prompt.contains("ΔH°: -57.32 kJ/mol (exothermic)"));
        assert!(prompt.contains("Limiting reagent(s): HCl (0.50 mol)"));
    }

    #[test]
    fn build_prompt_romanian_contains_chatml_and_grounded_fields() {
        let prompt = build_prompt(&sample_input(Lang::Ro));
        assert!(prompt.starts_with("<|im_start|>system\n"));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
        assert!(prompt.contains("limba română"));
        assert!(prompt.contains("HCl + NaOH -> NaCl + H2O"));
        assert!(prompt.contains("ΔH°: -57.32 kJ/mol (exotermă)"));
        assert!(prompt.contains("Reactant limitant: HCl (0.50 mol)"));
    }

    #[test]
    fn manager_starts_idle_with_clean_cache_paths() {
        let mgr = LlmManager::new();
        assert!(!mgr.is_busy());
        assert!(!mgr.is_loaded());
        assert!(mgr.output().is_empty());
        assert!(mgr.custom_gguf().is_empty());
        assert!(mgr.tx.is_none());
        assert!(mgr.cache_dir().ends_with(Path::new("chimsim/models")));
        assert_eq!(
            mgr.default_model_path().file_name().and_then(|s| s.to_str()),
            Some(MODEL_FILENAME)
        );
        assert_eq!(
            mgr.default_tokenizer_path()
                .file_name()
                .and_then(|s| s.to_str()),
            Some(TOKENIZER_FILENAME)
        );
        let expected_phase = if mgr.is_model_available() {
            LlmPhase::Ready
        } else {
            LlmPhase::NotDownloaded
        };
        assert_eq!(mgr.phase(), &expected_phase);
    }

    #[test]
    fn pick_compute_device_ranks_accelerator_then_gpu_then_igpu_skipping_software() {
        let mk = |index, device_type, backend: &str, description: &str, memory_total| {
            LlamaBackendDevice {
                index,
                name: format!("{backend}{index}"),
                description: description.to_string(),
                backend: backend.to_string(),
                memory_total,
                memory_free: memory_total,
                device_type,
            }
        };
        let sw_only = vec![
            mk(0, LlamaBackendDeviceType::Cpu, "CPU", "x86_64", 32),
            mk(1, LlamaBackendDeviceType::IntegratedGpu, "Vulkan", "llvmpipe (LLVM 19)", 32),
        ];
        assert!(pick_compute_device(&sw_only).is_none());

        let igpu = vec![
            sw_only[0].clone(),
            mk(1, LlamaBackendDeviceType::IntegratedGpu, "Vulkan", "AMD Radeon 890M Graphics (RADV STRIX1)", 16),
        ];
        let picked = pick_compute_device(&igpu).unwrap();
        assert_eq!(picked.index, 1);
        assert_eq!(format_device_label(Some(picked)), "Vulkan: AMD Radeon 890M Graphics");

        let with_dgpu = vec![
            igpu[1].clone(),
            mk(2, LlamaBackendDeviceType::Gpu, "Vulkan", "NVIDIA GeForce RTX 4060 Ti", 16),
        ];
        assert_eq!(pick_compute_device(&with_dgpu).unwrap().index, 2);

        let with_npu = vec![
            with_dgpu[1].clone(),
            mk(3, LlamaBackendDeviceType::Accelerator, "OpenVINO", "Intel AI Boost", 8),
        ];
        let npu = pick_compute_device(&with_npu).unwrap();
        assert_eq!(npu.index, 3);
        assert_eq!(format_device_label(Some(npu)), "NPU: Intel AI Boost");
    }

    #[test]
    fn server_backend_switches_cleanly_and_skips_local_download() {
        let mut mgr = LlmManager::new();
        assert_eq!(mgr.backend(), AiBackend::Local);
        let ctx = eframe::egui::Context::default();
        mgr.set_server_url("https://chimsim.polychroms.dev/".to_owned());
        mgr.set_backend(AiBackend::Server, &ctx);
        assert_eq!(mgr.backend(), AiBackend::Server);
        assert!(mgr.is_model_available());
        assert_eq!(mgr.phase(), &LlmPhase::Ready);
        assert!(mgr.display_model().contains("Server"));
    }

    #[test]
    #[ignore = "requires locally cached Qwen2.5-0.5B GGUF model"]
    fn live_cached_model_generates_on_preferred_device() {
        let mgr = LlmManager::new();
        let loaded = load_model(&mgr.default_model_path()).expect("load cached gguf");
        eprintln!("LOADED DEVICE: {}", loaded.device_label);
        let cancel = AtomicBool::new(false);
        let (tx, rx) = mpsc::channel();
        let ctx = eframe::egui::Context::default();
        let t0 = std::time::Instant::now();
        let outcome = generate_explanation(&loaded, &sample_input(Lang::En), 1, &cancel, &tx, &ctx)
            .expect("generate explanation");
        assert!(matches!(outcome, TaskOutcome::Completed));
        let mut out = String::new();
        let mut tokens = 0usize;
        for ev in rx.try_iter() {
            if let WorkerEvent::Delta { text, tokens: n, .. } = ev {
                out.push_str(&text);
                tokens = n;
            }
        }
        eprintln!("GENERATED {tokens} tokens in {:.2?} ({:.1} tok/s): {out}", t0.elapsed(), tokens as f64 / t0.elapsed().as_secs_f64());
        assert!(!out.trim().is_empty());
    }
}
