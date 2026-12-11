//! Optional local in-process LLM backend powered by Qwen2.5-0.5B-Instruct (Q4_K_M GGUF)
//! running purely on CPU via `candle-core`, `candle-transformers`, `tokenizers`, and `ureq`.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TryRecvError};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use candle_core::quantized::gguf_file;
use candle_core::{DType, Device, Tensor};
use candle_transformers::generation::LogitsProcessor;
use candle_transformers::models::quantized_qwen2::ModelWeights;
use candle_transformers::utils::apply_repeat_penalty;
use tokenizers::Tokenizer;

use crate::i18n::Lang;

pub const MODEL_LABEL: &str = "Qwen2.5-0.5B-Instruct (Q4_K_M, ~469 MB)";
pub const MODEL_FILENAME: &str = "qwen2.5-0.5b-instruct-q4_k_m.gguf";
pub const TOKENIZER_FILENAME: &str = "qwen2.5-0.5b-tokenizer.json";
pub const MODEL_URL: &str = "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/qwen2.5-0.5b-instruct-q4_k_m.gguf";
pub const TOKENIZER_URL: &str =
    "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct/resolve/main/tokenizer.json";
pub const MODEL_APPROX_BYTES: u64 = 491_400_032;

const TOKENIZER_APPROX_BYTES: u64 = 7_030_000;
const MIN_VALID_FILE_BYTES: u64 = 1024;
const DOWNLOAD_CHUNK_BYTES: usize = 64 * 1024;
const PROGRESS_EMIT_STEP_BYTES: u64 = 256 * 1024;
const HTTP_TIMEOUT_SECS: u64 = 30;
const MAX_REDIRECTS: u32 = 10;

const MAX_TOKENS: usize = 220;
const TEMPERATURE: f64 = 0.25;
const TOP_P: f64 = 0.85;
const REPEAT_PENALTY: f32 = 1.12;
const REPEAT_LAST_N: usize = 64;
const QWEN_IM_END_TOKEN: u32 = 151_645;
const QWEN_ENDOFTEXT_TOKEN: u32 = 151_643;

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
        tokenizer_path: PathBuf,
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
    model: ModelWeights,
    tokenizer: Tokenizer,
    gguf_path: PathBuf,
    tokenizer_path: PathBuf,
    eos_tokens: HashSet<u32>,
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
    phase: LlmPhase,
    output: String,
    loaded: bool,
    loaded_paths: Option<(PathBuf, PathBuf)>,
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
        Self {
            cache_dir,
            custom_gguf: String::new(),
            phase: initial_phase,
            output: String::new(),
            loaded: false,
            loaded_paths: None,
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
        "Qwen2.5-0.5B-Instruct (Q4_K_M)"
    }

    pub fn ensure_probed(&mut self, _repaint: &eframe::egui::Context) {}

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

    /// Download model + tokenizer into cache dir without generating (background thread, cancellable).
    pub fn start_download(&mut self, repaint: eframe::egui::Context) {
        self.poll();
        if self.is_busy() {
            return;
        }

        let model_ready = is_valid_cached_file(&self.default_model_path());
        let tok_ready = is_valid_cached_file(&self.default_tokenizer_path());
        if model_ready && tok_ready {
            self.phase = LlmPhase::Ready;
            repaint.request_repaint();
            return;
        }

        self.cancel.store(false, Ordering::SeqCst);
        self.active_job = self.active_job.wrapping_add(1);
        let job_id = self.active_job;

        self.phase = if !model_ready {
            LlmPhase::Downloading {
                file: MODEL_FILENAME.to_string(),
                downloaded: 0,
                total: MODEL_APPROX_BYTES,
            }
        } else {
            LlmPhase::Downloading {
                file: TOKENIZER_FILENAME.to_string(),
                downloaded: 0,
                total: TOKENIZER_APPROX_BYTES,
            }
        };
        repaint.request_repaint();

        if let Err(err) = self.send_cmd(WorkerCmd::Download { job_id, repaint }) {
            self.phase = LlmPhase::Error(err);
        }
    }

    /// Download (if needed and using default path), load (keeping cached in worker thread RAM across calls),
    /// and stream a crisp 3-5 sentence explanation grounded in `input`.
    pub fn explain(&mut self, input: ReactionPromptInput, repaint: eframe::egui::Context) {
        self.poll();
        if self.is_busy() {
            return;
        }

        let (gguf_path, tok_path, allow_download_gguf) =
            match resolve_target_paths(&self.cache_dir, &self.custom_gguf) {
                Ok(resolved) => resolved,
                Err(msg) => {
                    self.phase = LlmPhase::Error(msg);
                    repaint.request_repaint();
                    return;
                }
            };

        let need_gguf = allow_download_gguf && !is_valid_cached_file(&gguf_path);
        let need_tok = !is_valid_cached_file(&tok_path);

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
        } else if need_tok {
            LlmPhase::Downloading {
                file: TOKENIZER_FILENAME.to_string(),
                downloaded: 0,
                total: TOKENIZER_APPROX_BYTES,
            }
        } else if self.loaded
            && self
                .loaded_paths
                .as_ref()
                .is_some_and(|(g, t)| g == &gguf_path && t == &tok_path)
        {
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

    /// Drop the loaded model weights from RAM (keeps files on disk).
    pub fn unload(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.loaded = false;
        self.loaded_paths = None;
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
        self.loaded_paths = None;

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
                    tokenizer_path,
                } => {
                    self.loaded = loaded;
                    self.loaded_paths = if loaded {
                        Some((gguf_path, tokenizer_path))
                    } else {
                        None
                    };
                    if job_id != self.active_job && !self.is_busy() {
                        self.phase = self.idle_phase();
                    }
                }
                WorkerEvent::Unloaded { min_job_id } => {
                    if self.active_job <= min_job_id {
                        self.loaded = false;
                        self.loaded_paths = None;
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
            self.loaded_paths = None;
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
            self.loaded_paths = None;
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

fn ensure_default_downloads(
    cache_dir: &Path,
    job_id: u64,
    cancel: &AtomicBool,
    ev_tx: &Sender<WorkerEvent>,
    repaint: &eframe::egui::Context,
) -> Result<TaskOutcome, String> {
    let model_dest = cache_dir.join(MODEL_FILENAME);
    if !is_valid_cached_file(&model_dest) {
        if let TaskOutcome::Cancelled = download_file(
            MODEL_URL,
            &model_dest,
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

    let tok_dest = cache_dir.join(TOKENIZER_FILENAME);
    if !is_valid_cached_file(&tok_dest) {
        return download_file(
            TOKENIZER_URL,
            &tok_dest,
            TOKENIZER_FILENAME,
            TOKENIZER_APPROX_BYTES,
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
    let (gguf_path, tok_path, allow_download_gguf) = resolve_target_paths(cache_dir, custom_gguf)?;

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

    if !is_valid_cached_file(&tok_path) {
        if let TaskOutcome::Cancelled = download_file(
            TOKENIZER_URL,
            &tok_path,
            TOKENIZER_FILENAME,
            TOKENIZER_APPROX_BYTES,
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

    let needs_reload = match loaded.as_ref() {
        Some(active) => active.gguf_path != gguf_path || active.tokenizer_path != tok_path,
        None => true,
    };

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
        let state = load_model(&gguf_path, &tok_path)?;
        *loaded = Some(state);
        emit_event(
            ev_tx,
            repaint,
            WorkerEvent::Loaded {
                job_id,
                loaded: true,
                gguf_path,
                tokenizer_path: tok_path,
            },
        );
    }

    if cancel.load(Ordering::Relaxed) {
        return Ok(TaskOutcome::Cancelled);
    }

    let active = loaded
        .as_mut()
        .ok_or_else(|| "Model weights were not loaded.".to_string())?;
    let outcome = generate_explanation(active, input, job_id, cancel, ev_tx, repaint);
    active.model.clear_kv_cache();
    outcome
}

fn load_model(gguf_path: &Path, tokenizer_path: &Path) -> Result<LoadedModel, String> {
    let file = File::open(gguf_path)
        .map_err(|err| format!("Failed to open GGUF file '{}': {err}", gguf_path.display()))?;
    let mut reader = BufReader::new(file);
    let content = gguf_file::Content::read(&mut reader)
        .map_err(|err| format!("Invalid GGUF header in '{}': {err}", gguf_path.display()))?;

    let mut eos_tokens = HashSet::from([QWEN_IM_END_TOKEN, QWEN_ENDOFTEXT_TOKEN]);
    if let Some(id) = content
        .metadata
        .get("tokenizer.ggml.eos_token_id")
        .and_then(|v| v.to_u32().ok())
    {
        eos_tokens.insert(id);
    }

    let model = ModelWeights::from_gguf(content, &mut reader, &Device::Cpu)
        .map_err(|err| format!("Failed to load Qwen2 weights: {err}"))?;

    let tokenizer = Tokenizer::from_file(tokenizer_path).map_err(|err| {
        format!(
            "Failed to load tokenizer '{}': {err}",
            tokenizer_path.display()
        )
    })?;
    for tok in ["<|im_end|>", "<|endoftext|>"] {
        if let Some(id) = tokenizer.token_to_id(tok) {
            eos_tokens.insert(id);
        }
    }

    Ok(LoadedModel {
        model,
        tokenizer,
        gguf_path: gguf_path.to_path_buf(),
        tokenizer_path: tokenizer_path.to_path_buf(),
        eos_tokens,
    })
}

fn generate_explanation(
    active: &mut LoadedModel,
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

    let prompt = build_prompt(input);
    let encoding = active
        .tokenizer
        .encode(prompt, true)
        .map_err(|err| format!("Failed to tokenize prompt: {err}"))?;
    let prompt_tokens = encoding.get_ids();
    if prompt_tokens.is_empty() {
        return Err("Prompt produced zero tokens.".to_string());
    }

    active.model.clear_kv_cache();

    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(42);
    let mut logits_processor = LogitsProcessor::new(seed, Some(TEMPERATURE), Some(TOP_P));

    let prefill = Tensor::new(prompt_tokens, &Device::Cpu)
        .and_then(|t| t.unsqueeze(0))
        .map_err(|err| format!("Failed to create prompt tensor: {err}"))?;
    let mut logits = active
        .model
        .forward(&prefill, 0)
        .map_err(|err| format!("Model prefill failed: {err}"))?;

    let mut index_pos = prompt_tokens.len();
    let mut generated_tokens: Vec<u32> = Vec::with_capacity(MAX_TOKENS);
    let mut emitted = String::new();

    for step in 0..MAX_TOKENS {
        if cancel.load(Ordering::Relaxed) {
            return Ok(TaskOutcome::Cancelled);
        }

        let step_logits = logits
            .squeeze(0)
            .and_then(|t| t.to_dtype(DType::F32))
            .map_err(|err| format!("Failed to extract token logits: {err}"))?;
        let step_logits = if generated_tokens.is_empty() {
            step_logits
        } else {
            let start = generated_tokens.len().saturating_sub(REPEAT_LAST_N);
            apply_repeat_penalty(&step_logits, REPEAT_PENALTY, &generated_tokens[start..])
                .map_err(|err| format!("Failed to apply repeat penalty: {err}"))?
        };

        let next_token = logits_processor
            .sample(&step_logits)
            .map_err(|err| format!("Token sampling failed: {err}"))?;
        if active.eos_tokens.contains(&next_token) {
            break;
        }

        generated_tokens.push(next_token);
        let decoded = active
            .tokenizer
            .decode(&generated_tokens, true)
            .map_err(|err| format!("Failed to decode generated tokens: {err}"))?;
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
                        tokens: generated_tokens.len(),
                    },
                );
            } else {
                emit_event(
                    ev_tx,
                    repaint,
                    WorkerEvent::Phase {
                        job_id,
                        phase: LlmPhase::Generating {
                            tokens: generated_tokens.len(),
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
                        tokens: generated_tokens.len(),
                    },
                },
            );
        }

        if step + 1 == MAX_TOKENS || cancel.load(Ordering::Relaxed) {
            break;
        }

        let next_input = Tensor::new(&[next_token], &Device::Cpu)
            .and_then(|t| t.unsqueeze(0))
            .map_err(|err| format!("Failed to create token tensor: {err}"))?;
        logits = active
            .model
            .forward(&next_input, index_pos)
            .map_err(|err| format!("Model decode step failed: {err}"))?;
        index_pos += 1;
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

    format!(
        "<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n"
    )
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

fn resolve_target_paths(cache_dir: &Path, custom_gguf: &str) -> Result<(PathBuf, PathBuf, bool), String> {
    let trimmed = custom_gguf.trim();
    if trimmed.is_empty() {
        return Ok((
            cache_dir.join(MODEL_FILENAME),
            cache_dir.join(TOKENIZER_FILENAME),
            true,
        ));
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

    let sibling_tok = gguf_path.parent().map(|dir| dir.join("tokenizer.json"));
    let tok_path = match sibling_tok {
        Some(path) if is_valid_cached_file(&path) => path,
        _ => cache_dir.join(TOKENIZER_FILENAME),
    };

    Ok((gguf_path, tok_path, false))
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
        && is_valid_cached_file(&cache_dir.join(TOKENIZER_FILENAME))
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
}
