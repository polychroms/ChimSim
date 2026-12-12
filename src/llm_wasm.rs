//! Browser LLM client calling ChimSim's same-origin nginx proxy (`./api/ai/status` and
//! `./api/ai/chat`) backed by an optional OpenAI-compatible GPU server (e.g. LocalAI / Ollama).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast as _;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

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

#[derive(Deserialize)]
struct StatusResponse {
    enabled: bool,
    #[serde(default)]
    model: String,
    #[serde(default)]
    web_daily_limit: Option<usize>,
}

#[derive(Deserialize)]
struct QuotaResponse {
    #[serde(default)]
    used: usize,
    #[serde(default)]
    limit: usize,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: [ChatMessage<'a>; 2],
    max_tokens: u32,
    temperature: f32,
    top_p: f32,
    stream: bool,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    #[serde(default)]
    choices: Vec<ChatChoice>,
    #[serde(default)]
    error: Option<serde_json::Value>,
    #[serde(default)]
    quota: Option<QuotaResponse>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
}

#[derive(Deserialize)]
struct ChatChoiceMessage {
    #[serde(default)]
    content: String,
}

struct Shared {
    probed: bool,
    probing: bool,
    enabled: bool,
    model: String,
    phase: LlmPhase,
    output: String,
    job_id: u64,
    abort: Option<web_sys::AbortController>,
    quota: Option<(usize, usize)>,
}

pub struct LlmManager {
    cache: PathBuf,
    shared: Rc<RefCell<Shared>>,
    phase_snap: LlmPhase,
    output_snap: String,
    model_snap: String,
    enabled_snap: bool,
    probing_snap: bool,
    quota_snap: Option<(usize, usize)>,
}

impl LlmManager {
    pub fn new() -> Self {
        Self {
            cache: PathBuf::new(),
            shared: Rc::new(RefCell::new(Shared {
                probed: false,
                probing: false,
                enabled: false,
                model: "ChimSim Qwen2.5-0.5B".to_owned(),
                phase: LlmPhase::NotDownloaded,
                output: String::new(),
                job_id: 0,
                abort: None,
                quota: None,
            })),
            phase_snap: LlmPhase::NotDownloaded,
            output_snap: String::new(),
            model_snap: "ChimSim Qwen2.5-0.5B".to_owned(),
            enabled_snap: false,
            probing_snap: false,
            quota_snap: None,
        }
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache
    }

    pub fn display_model(&self) -> &str {
        &self.model_snap
    }

    pub fn backend(&self) -> AiBackend {
        AiBackend::Server
    }

    pub fn set_backend(&mut self, _backend: AiBackend, _repaint: &eframe::egui::Context) {}

    pub fn set_server_url(&mut self, _url: String) {}

    pub fn server_quota(&self) -> Option<(usize, usize)> {
        self.quota_snap
    }

    pub fn set_custom_gguf(&mut self, _path: String) {}

    pub fn is_model_available(&self) -> bool {
        self.enabled_snap
    }

    pub fn is_busy(&self) -> bool {
        self.probing_snap || matches!(self.phase_snap, LlmPhase::Loading | LlmPhase::Generating { .. })
    }

    pub fn is_loaded(&self) -> bool {
        self.enabled_snap
    }

    pub fn phase(&self) -> &LlmPhase {
        &self.phase_snap
    }

    pub fn output(&self) -> &str {
        &self.output_snap
    }

    pub fn cached_bytes(&self) -> u64 {
        0
    }

    pub fn start_download(&mut self, repaint: eframe::egui::Context) {
        self.ensure_probed(&repaint);
    }

    pub fn ensure_probed(&mut self, repaint: &eframe::egui::Context) {
        {
            let mut st = self.shared.borrow_mut();
            if st.probed || st.probing {
                return;
            }
            st.probing = true;
            st.phase = LlmPhase::Loading;
        }
        let shared = Rc::clone(&self.shared);
        let ctx = repaint.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let res = fetch_status().await;
            let quota_res = fetch_web_quota().await;
            {
                let mut st = shared.borrow_mut();
                st.probing = false;
                st.probed = true;
                match res {
                    Ok(info) if info.enabled && !info.model.trim().is_empty() => {
                        st.enabled = true;
                        st.model = format!("{} (GPU)", info.model.trim());
                        if let Some(lim) = info.web_daily_limit.filter(|&l| l > 0) {
                            st.quota.get_or_insert((0, lim));
                        }
                        if !matches!(st.phase, LlmPhase::Generating { .. }) {
                            st.phase = LlmPhase::Ready;
                        }
                    }
                    _ => {
                        st.enabled = false;
                        st.phase = LlmPhase::NotDownloaded;
                    }
                }
                if let Ok(q) = quota_res {
                    if q.limit > 0 {
                        st.quota = Some((q.used, q.limit));
                    }
                }
            }
            ctx.request_repaint();
        });
        self.poll();
    }

    pub fn explain(&mut self, input: ReactionPromptInput, repaint: eframe::egui::Context) {
        let (job_id, signal, already_enabled, raw_model) = {
            let mut st = self.shared.borrow_mut();
            if let Some(prev) = st.abort.take() {
                prev.abort();
            }
            st.job_id = st.job_id.wrapping_add(1);
            st.output.clear();
            st.phase = LlmPhase::Generating { tokens: 0 };
            let ctrl = web_sys::AbortController::new().ok();
            let sig = ctrl.as_ref().map(|c| c.signal());
            st.abort = ctrl;
            let clean = st.model.strip_suffix(" (GPU)").unwrap_or(&st.model).to_owned();
            (st.job_id, sig, st.probed && st.enabled, clean)
        };

        let shared = Rc::clone(&self.shared);
        wasm_bindgen_futures::spawn_local(async move {
            let model = if already_enabled && !raw_model.is_empty() {
                raw_model
            } else {
                match fetch_status().await {
                    Ok(info) if info.enabled && !info.model.trim().is_empty() => {
                        let m = info.model.trim().to_owned();
                        let mut st = shared.borrow_mut();
                        st.probed = true;
                        st.probing = false;
                        st.enabled = true;
                        st.model = format!("{m} (GPU)");
                        m
                    }
                    _ => {
                        let mut st = shared.borrow_mut();
                        if st.job_id == job_id {
                            st.probed = true;
                            st.probing = false;
                            st.enabled = false;
                            st.abort = None;
                            st.phase = LlmPhase::NotDownloaded;
                        }
                        repaint.request_repaint();
                        return;
                    }
                }
            };

            let result = fetch_completion(&model, &input, signal.as_ref()).await;
            {
                let mut st = shared.borrow_mut();
                if st.job_id == job_id {
                    st.abort = None;
                    match result {
                        Ok((text, quota)) => {
                            st.output = text;
                            st.phase = LlmPhase::Ready;
                            if let Some(q) = quota.filter(|q| q.limit > 0) {
                                st.quota = Some((q.used, q.limit));
                            }
                        }
                        Err(err) => {
                            if err.starts_with("429:") {
                                let lim = st.quota.map(|(_, l)| l).unwrap_or(5);
                                st.quota = Some((lim, lim));
                            }
                            st.phase = LlmPhase::Error(err.trim_start_matches("429:").trim().to_owned());
                        }
                    }
                }
            }
            repaint.request_repaint();
        });
        self.poll();
    }

    pub fn cancel(&mut self) {
        let mut st = self.shared.borrow_mut();
        st.job_id = st.job_id.wrapping_add(1);
        if let Some(ctrl) = st.abort.take() {
            ctrl.abort();
        }
        st.phase = if st.enabled {
            LlmPhase::Ready
        } else {
            LlmPhase::NotDownloaded
        };
        drop(st);
        self.poll();
    }

    pub fn clear_output(&mut self) {
        self.shared.borrow_mut().output.clear();
        self.output_snap.clear();
    }

    pub fn unload(&mut self) {}

    pub fn delete_cached_model(&mut self) -> Result<(), String> {
        Ok(())
    }

    pub fn poll(&mut self) {
        let st = self.shared.borrow();
        self.phase_snap = st.phase.clone();
        if self.output_snap != st.output {
            self.output_snap.clone_from(&st.output);
        }
        if self.model_snap != st.model {
            self.model_snap.clone_from(&st.model);
        }
        self.enabled_snap = st.enabled;
        self.probing_snap = st.probing;
        self.quota_snap = st.quota;
    }
}

impl Default for LlmManager {
    fn default() -> Self {
        Self::new()
    }
}

async fn fetch_status() -> Result<StatusResponse, String> {
    let window = web_sys::window().ok_or_else(|| "No browser window".to_owned())?;
    let resp_val = JsFuture::from(window.fetch_with_str("./api/ai/status"))
        .await
        .map_err(js_err)?;
    let resp: web_sys::Response = resp_val.dyn_into().map_err(js_err)?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let text_val = JsFuture::from(resp.text().map_err(js_err)?)
        .await
        .map_err(js_err)?;
    let text = text_val.as_string().unwrap_or_default();
    serde_json::from_str(&text).map_err(|e| format!("Invalid AI status JSON: {e}"))
}

async fn fetch_web_quota() -> Result<QuotaResponse, String> {
    let window = web_sys::window().ok_or_else(|| "No browser window".to_owned())?;
    let resp_val = JsFuture::from(window.fetch_with_str("./api/ai/quota?scope=web"))
        .await
        .map_err(js_err)?;
    let resp: web_sys::Response = resp_val.dyn_into().map_err(js_err)?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let text_val = JsFuture::from(resp.text().map_err(js_err)?)
        .await
        .map_err(js_err)?;
    let text = text_val.as_string().unwrap_or_default();
    serde_json::from_str(&text).map_err(|e| format!("Invalid AI quota JSON: {e}"))
}

async fn fetch_completion(
    model: &str,
    input: &ReactionPromptInput,
    signal: Option<&web_sys::AbortSignal>,
) -> Result<(String, Option<QuotaResponse>), String> {
    let (system_msg, user_msg) = build_messages(input);
    let payload = ChatRequest {
        model,
        messages: [
            ChatMessage { role: "system", content: system_msg },
            ChatMessage { role: "user", content: &user_msg },
        ],
        max_tokens: 420,
        temperature: 0.25,
        top_p: 0.85,
        stream: false,
    };
    let body = serde_json::to_string(&payload).map_err(|e| e.to_string())?;

    let opts = web_sys::RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(web_sys::RequestMode::SameOrigin);
    opts.set_body(&JsValue::from_str(&body));
    if let Some(sig) = signal {
        opts.set_signal(Some(sig));
    }
    let headers = web_sys::Headers::new().map_err(js_err)?;
    headers.set("Content-Type", "application/json").map_err(js_err)?;
    opts.set_headers(&headers);

    let req = web_sys::Request::new_with_str_and_init("./api/ai/chat", &opts).map_err(js_err)?;
    let window = web_sys::window().ok_or_else(|| "No browser window".to_owned())?;
    let resp_val = JsFuture::from(window.fetch_with_request(&req))
        .await
        .map_err(js_err)?;
    let resp: web_sys::Response = resp_val.dyn_into().map_err(js_err)?;
    let status = resp.status();
    let text_val = JsFuture::from(resp.text().map_err(js_err)?)
        .await
        .map_err(js_err)?;
    let text = text_val.as_string().unwrap_or_default();
    if !resp.ok() {
        let detail = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v.get("detail").and_then(|d| d.as_str()).map(str::to_owned))
            .unwrap_or_else(|| format!("AI server HTTP {status}: {}", text.trim()));
        if status == 429 {
            return Err(format!("429:{detail}"));
        }
        return Err(detail);
    }
    let parsed: ChatResponse =
        serde_json::from_str(&text).map_err(|e| format!("Invalid AI response JSON: {e}"))?;
    if let Some(err) = parsed.error {
        return Err(format!("AI server error: {err}"));
    }
    let content = parsed
        .choices
        .into_iter()
        .next()
        .map(|c| c.message.content.trim().to_owned())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "AI server returned an empty response.".to_owned())?;
    Ok((content, parsed.quota))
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
    let mut lines = Vec::new();
    match input.lang {
        Lang::En => {
            lines.push(format!("Balanced equation: {}", input.equation));
            if let Some(name) = input.reaction_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                lines.push(format!("Reaction name: {name}"));
            }
            if let Some(cat) = input.category.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                lines.push(format!("Category: {cat}"));
            }
            if let Some(cond) = input.conditions.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                lines.push(format!("Reaction conditions: {cond}"));
            }
            if let Some(obs) = input.curated_observation.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                lines.push(format!("Observed behavior: {obs}"));
            }
            lines.push(format!(
                "Operating state: {:.1} °C, {:.2} atm, yield {:.1}%",
                input.temp_c, input.pressure_atm, input.yield_pct
            ));
            if !input.limiting.is_empty() {
                lines.push(format!("Limiting reagent(s): {}", input.limiting.join(", ")));
            }
            if !input.excess.is_empty() {
                lines.push(format!("Excess reagent(s): {}", input.excess.join(", ")));
            }
            if !input.products_summary.is_empty() {
                lines.push(format!("Products: {}", input.products_summary.join(", ")));
            }
            if let Some(dh) = input.dh_kj_mol {
                let kind = if dh < 0.0 { "exothermic" } else if dh > 0.0 { "endothermic" } else { "thermoneutral" };
                lines.push(format!("ΔH°: {dh:+.2} kJ/mol ({kind})"));
            }
            if let Some(q) = input.total_heat_kj {
                let dir = if q < 0.0 { "released" } else if q > 0.0 { "absorbed" } else { "neutral" };
                lines.push(format!("Total heat change: {q:+.2} kJ ({dir})"));
            }
            if let Some(dg) = input.dg_kj_mol {
                let kind = if dg < 0.0 {
                    "spontaneous at standard state"
                } else if dg > 0.0 {
                    "non-spontaneous at standard state"
                } else {
                    "at equilibrium"
                };
                lines.push(format!("ΔG°: {dg:+.2} kJ/mol ({kind})"));
            }
            if input.gas_produced_l > 0.0 {
                lines.push(format!("Gas produced: {:.3} L", input.gas_produced_l));
            }
            if let Some(dt) = input.est_delta_temp_c {
                lines.push(format!("Estimated temperature change ΔT: {dt:+.2} °C"));
            }
            if let Some(ph) = input.est_final_ph {
                lines.push(format!("Estimated final pH: {ph:.2}"));
            }
            lines.push("Explain this reaction clearly in 3-5 plain-text sentences.".to_owned());
        }
        Lang::Ro => {
            lines.push(format!("Ecuația echilibrată: {}", input.equation));
            if let Some(name) = input.reaction_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                lines.push(format!("Denumirea reacției: {name}"));
            }
            if let Some(cat) = input.category.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                lines.push(format!("Categorie: {cat}"));
            }
            if let Some(cond) = input.conditions.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                lines.push(format!("Condiții de reacție: {cond}"));
            }
            if let Some(obs) = input.curated_observation.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                lines.push(format!("Observații: {obs}"));
            }
            lines.push(format!(
                "Parametri: {:.1} °C, {:.2} atm, randament {:.1}%",
                input.temp_c, input.pressure_atm, input.yield_pct
            ));
            if !input.limiting.is_empty() {
                lines.push(format!("Reactant limitant: {}", input.limiting.join(", ")));
            }
            if !input.excess.is_empty() {
                lines.push(format!("Reactant în exces: {}", input.excess.join(", ")));
            }
            if !input.products_summary.is_empty() {
                lines.push(format!("Produși: {}", input.products_summary.join(", ")));
            }
            if let Some(dh) = input.dh_kj_mol {
                let kind = if dh < 0.0 { "exotermă" } else if dh > 0.0 { "endotermă" } else { "termoneutră" };
                lines.push(format!("ΔH°: {dh:+.2} kJ/mol ({kind})"));
            }
            if let Some(q) = input.total_heat_kj {
                let dir = if q < 0.0 { "eliberată" } else if q > 0.0 { "absorbită" } else { "neutră" };
                lines.push(format!("Căldură totală schimbată: {q:+.2} kJ ({dir})"));
            }
            if let Some(dg) = input.dg_kj_mol {
                let kind = if dg < 0.0 {
                    "spontană în stare standard"
                } else if dg > 0.0 {
                    "nespontană în stare standard"
                } else {
                    "la echilibru"
                };
                lines.push(format!("ΔG°: {dg:+.2} kJ/mol ({kind})"));
            }
            if input.gas_produced_l > 0.0 {
                lines.push(format!("Gaz degajat: {:.3} L", input.gas_produced_l));
            }
            if let Some(dt) = input.est_delta_temp_c {
                lines.push(format!("Variație estimată de temperatură ΔT: {dt:+.2} °C"));
            }
            if let Some(ph) = input.est_final_ph {
                lines.push(format!("pH final estimat: {ph:.2}"));
            }
            lines.push("Explică clar această reacție în limba română, în 3-5 propoziții de text simplu.".to_owned());
        }
    }
    (system, lines.join("\n"))
}

fn js_err(v: JsValue) -> String {
    v.as_string()
        .or_else(|| js_sys::JSON::stringify(&v).ok().and_then(|s| s.as_string()))
        .unwrap_or_else(|| "Network request failed".to_owned())
}
