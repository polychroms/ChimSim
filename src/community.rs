//! Shared community PostgreSQL substance/solution client and local cache.
//! Desktop downloads on demand (`ureq`, works in both `-ai` and `-no-ai` builds) and caches
//! locally; WebAssembly automatically fetches `./api/substances` on startup.

use std::path::Path;

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::substances;
use crate::types::{AcidBase, Phase, Solubility, Substance, SubstanceCategory};

pub const DEFAULT_NATIVE_SERVER_URL: &str = match option_env!("CHIMSIM_SERVER_URL") {
    Some(v) => v,
    None => "http://nasulica.cockatoo-cat.ts.net:8091",
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommunityStatus {
    Idle,
    Syncing,
    Publishing,
    Error(String),
}

#[derive(Debug, Clone)]
pub enum CommunityNotice {
    Synced { loaded: usize },
    Created { id: String, name: String },
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireSubstance {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: String,
    pub formula: String,
    pub category: String,
    pub phase: String,
    #[serde(default)]
    pub molarity: Option<f64>,
    #[serde(default)]
    pub density: Option<f64>,
    #[serde(default)]
    pub dhf_kj_mol: Option<f64>,
    #[serde(default)]
    pub s_j_mol_k: Option<f64>,
    #[serde(default)]
    pub acid_base: String,
    #[serde(default)]
    pub acid_base_val: Option<f64>,
    #[serde(default)]
    pub solubility: String,
    #[serde(default)]
    pub melting_c: Option<f64>,
    #[serde(default)]
    pub boiling_c: Option<f64>,
    #[serde(default)]
    pub hazards: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub is_user: bool,
}

#[derive(Debug, Deserialize)]
pub struct CatalogListResponse {
    #[serde(default)]
    pub total: usize,
    #[serde(default)]
    pub seed_count: usize,
    #[serde(default)]
    pub user_count: usize,
    #[serde(default)]
    pub items: Vec<WireSubstance>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateSubstancePayload {
    pub name: String,
    pub formula: String,
    pub aliases: String,
    pub category: String,
    pub phase: String,
    pub molarity: Option<f64>,
    pub density: Option<f64>,
    pub dhf_kj_mol: Option<f64>,
    pub s_j_mol_k: Option<f64>,
    pub acid_base: String,
    pub acid_base_val: Option<f64>,
    pub solubility: String,
    pub melting_c: Option<f64>,
    pub boiling_c: Option<f64>,
    pub hazards: String,
    pub notes: String,
    pub author: String,
}

impl WireSubstance {
    pub fn into_substance(self) -> Option<Substance> {
        if self.id.trim().is_empty() || self.name.trim().is_empty() || self.formula.trim().is_empty() {
            return None;
        }
        let notes = if self.is_user && !self.author.trim().is_empty() && !self.notes.contains(&self.author) {
            if self.notes.trim().is_empty() {
                format!("Created by {}", self.author.trim())
            } else {
                format!("{} — Created by {}", self.notes.trim(), self.author.trim())
            }
        } else {
            self.notes
        };
        Some(Substance::custom(
            self.id,
            self.name,
            self.aliases,
            self.formula,
            SubstanceCategory::from_wire(&self.category),
            Phase::from_code(&self.phase),
            self.molarity.filter(|v| v.is_finite() && *v > 0.0),
            self.density.filter(|v| v.is_finite() && *v > 0.0),
            self.dhf_kj_mol.filter(|v| v.is_finite()),
            self.s_j_mol_k.filter(|v| v.is_finite() && *v >= 0.0),
            AcidBase::from_wire(&self.acid_base, self.acid_base_val),
            Solubility::from_wire(&self.solubility),
            self.melting_c.filter(|v| v.is_finite()),
            self.boiling_c.filter(|v| v.is_finite()),
            self.hazards,
            notes,
        ))
    }
}

fn convert_wire_batch(items: Vec<WireSubstance>) -> Vec<Substance> {
    items.into_iter().filter_map(WireSubstance::into_substance).collect()
}

pub fn endpoint_url(server_url: &str, path: &str) -> Result<String, String> {
    let trimmed = server_url.trim().trim_end_matches('/');
    #[cfg(target_arch = "wasm32")]
    {
        if trimmed.is_empty() {
            return Ok(format!(".{path}"));
        }
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            return Ok(format!("{trimmed}{path}"));
        }
        Err("Server URL must start with http:// or https://".to_owned())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            Ok(format!("{trimmed}{path}"))
        } else {
            Err("Server URL must start with http:// or https://".to_owned())
        }
    }
}

// ---------------------------------------------------------------------------
// Native implementation (`ureq` background worker + JSON disk cache)
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;
    use std::ffi::OsString;
    use std::fs::{self, File};
    use std::io::BufWriter;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver, TryRecvError};
    use std::thread;
    use std::time::Duration;

    enum Ev {
        Synced {
            items: Vec<WireSubstance>,
            total: usize,
            user_count: usize,
        },
        Created {
            item: WireSubstance,
        },
        Error(String),
    }

    pub struct CommunityManager {
        pub server_url: String,
        cache_path: PathBuf,
        status: CommunityStatus,
        server_total: Option<usize>,
        server_user_count: Option<usize>,
        rx: Option<Receiver<Ev>>,
        notice_queue: Vec<CommunityNotice>,
    }

    impl Default for CommunityManager {
        fn default() -> Self {
            Self::new()
        }
    }

    impl CommunityManager {
        pub fn new() -> Self {
            let server_url = std::env::var("CHIMSIM_SERVER_URL")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_NATIVE_SERVER_URL.to_owned());
            let cache_path = resolve_cache_file();
            if let Some(cached) = load_cache_file(&cache_path) {
                let converted = convert_wire_batch(cached);
                substances::replace_community(converted);
            }
            Self {
                server_url,
                cache_path,
                status: CommunityStatus::Idle,
                server_total: None,
                server_user_count: None,
                rx: None,
                notice_queue: Vec::new(),
            }
        }

        pub fn ensure_started(&mut self, _ctx: &egui::Context) {}

        pub fn status(&self) -> &CommunityStatus {
            &self.status
        }

        pub fn is_busy(&self) -> bool {
            matches!(self.status, CommunityStatus::Syncing | CommunityStatus::Publishing)
        }

        pub fn cache_path(&self) -> Option<&Path> {
            Some(&self.cache_path)
        }

        pub fn server_counts(&self) -> (Option<usize>, Option<usize>) {
            (self.server_total, self.server_user_count)
        }

        pub fn sync_catalog(&mut self, ctx: &egui::Context) {
            if self.is_busy() {
                return;
            }
            let url = match endpoint_url(&self.server_url, "/api/substances?limit=25000") {
                Ok(u) => u,
                Err(msg) => {
                    self.status = CommunityStatus::Error(msg.clone());
                    self.notice_queue.push(CommunityNotice::Error(msg));
                    return;
                }
            };
            self.status = CommunityStatus::Syncing;
            let (tx, rx) = mpsc::channel();
            self.rx = Some(rx);
            let cache_path = self.cache_path.clone();
            let repaint = ctx.clone();
            thread::Builder::new()
                .name("chimsim-db-sync".to_owned())
                .spawn(move || {
                    let res = fetch_all(&url);
                    match res {
                        Ok(resp) => {
                            let _ = save_cache_file(&cache_path, &resp.items);
                            let _ = tx.send(Ev::Synced {
                                items: resp.items,
                                total: resp.total,
                                user_count: resp.user_count,
                            });
                        }
                        Err(err) => {
                            let _ = tx.send(Ev::Error(err));
                        }
                    }
                    repaint.request_repaint();
                })
                .ok();
        }

        pub fn create_substance(&mut self, payload: CreateSubstancePayload, ctx: &egui::Context) {
            if self.is_busy() {
                return;
            }
            let url = match endpoint_url(&self.server_url, "/api/substances") {
                Ok(u) => u,
                Err(msg) => {
                    self.status = CommunityStatus::Error(msg.clone());
                    self.notice_queue.push(CommunityNotice::Error(msg));
                    return;
                }
            };
            self.status = CommunityStatus::Publishing;
            let (tx, rx) = mpsc::channel();
            self.rx = Some(rx);
            let cache_path = self.cache_path.clone();
            let repaint = ctx.clone();
            thread::Builder::new()
                .name("chimsim-db-post".to_owned())
                .spawn(move || {
                    match post_substance(&url, &payload) {
                        Ok(item) => {
                            let _ = append_cache_file(&cache_path, &item);
                            let _ = tx.send(Ev::Created { item });
                        }
                        Err(err) => {
                            let _ = tx.send(Ev::Error(err));
                        }
                    }
                    repaint.request_repaint();
                })
                .ok();
        }

        pub fn clear_local(&mut self) {
            substances::clear_community();
            let _ = fs::remove_file(&self.cache_path);
            self.server_total = None;
            self.server_user_count = None;
            if !self.is_busy() {
                self.status = CommunityStatus::Idle;
            }
        }

        pub fn poll(&mut self) -> Vec<CommunityNotice> {
            let mut disconnected = false;
            let mut evs = Vec::new();
            if let Some(rx) = &self.rx {
                loop {
                    match rx.try_recv() {
                        Ok(ev) => evs.push(ev),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }
            }
            if disconnected {
                self.rx = None;
            }
            for ev in evs {
                self.rx = None;
                match ev {
                    Ev::Synced {
                        items,
                        total,
                        user_count,
                    } => {
                        let converted = convert_wire_batch(items);
                        let loaded = substances::replace_community(converted);
                        self.server_total = Some(total);
                        self.server_user_count = Some(user_count);
                        self.status = CommunityStatus::Idle;
                        self.notice_queue.push(CommunityNotice::Synced { loaded });
                    }
                    Ev::Created { item } => {
                        let id = item.id.clone();
                        let name = item.name.clone();
                        if let Some(sub) = item.into_substance() {
                            substances::upsert_community(sub);
                            if let Some(t) = self.server_total.as_mut() {
                                *t += 1;
                            }
                            if let Some(u) = self.server_user_count.as_mut() {
                                *u += 1;
                            }
                        }
                        self.status = CommunityStatus::Idle;
                        self.notice_queue.push(CommunityNotice::Created { id, name });
                    }
                    Ev::Error(msg) => {
                        self.status = CommunityStatus::Error(msg.clone());
                        self.notice_queue.push(CommunityNotice::Error(msg));
                    }
                }
            }
            std::mem::take(&mut self.notice_queue)
        }
    }

    fn http_agent() -> ureq::Agent {
        let timeout = Some(Duration::from_secs(45));
        ureq::Agent::config_builder()
            .https_only(false)
            .timeout_resolve(Duration::from_secs(10).into())
            .timeout_connect(Duration::from_secs(10).into())
            .timeout_send_request(timeout)
            .timeout_recv_response(timeout)
            .timeout_per_read(timeout)
            .http_status_as_error(false)
            .user_agent(concat!("ChimSim/", env!("CARGO_PKG_VERSION")))
            .build()
            .into()
    }

    fn fetch_all(url: &str) -> Result<CatalogListResponse, String> {
        let mut resp = http_agent()
            .get(url)
            .call()
            .map_err(|e| format!("Failed connecting to substance server: {e}"))?;
        let status = resp.status().as_u16();
        let text = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("Failed reading server response: {e}"))?;
        if status >= 400 {
            return Err(format!("Server HTTP {status}: {}", text.trim()));
        }
        serde_json::from_str(&text).map_err(|e| format!("Invalid substance JSON from server: {e}"))
    }

    fn post_substance(url: &str, payload: &CreateSubstancePayload) -> Result<WireSubstance, String> {
        let body = serde_json::to_string(payload)
            .map_err(|e| format!("Failed encoding substance JSON: {e}"))?;
        let mut resp = http_agent()
            .post(url)
            .header("Content-Type", "application/json")
            .send(body)
            .map_err(|e| format!("Failed submitting substance to server: {e}"))?;
        let status = resp.status().as_u16();
        let text = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("Failed reading server response: {e}"))?;
        if status >= 400 {
            return Err(extract_error(&text, status));
        }
        serde_json::from_str(&text).map_err(|e| format!("Invalid created substance JSON: {e}"))
    }

    fn extract_error(body: &str, status: u16) -> String {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
            if let Some(d) = v.get("detail").or_else(|| v.get("error")).and_then(|x| x.as_str()) {
                return format!("HTTP {status}: {d}");
            }
        }
        format!("HTTP {status}: {}", body.trim())
    }

    fn env_non_empty(key: &str) -> Option<OsString> {
        std::env::var_os(key).filter(|v| !v.is_empty())
    }

    fn resolve_cache_file() -> PathBuf {
        let dir = {
            #[cfg(target_os = "macos")]
            {
                env_non_empty("HOME")
                    .map(|h| PathBuf::from(h).join("Library/Caches/chimsim"))
                    .unwrap_or_else(|| PathBuf::from(".chimsim"))
            }
            #[cfg(target_os = "windows")]
            {
                env_non_empty("LOCALAPPDATA")
                    .or_else(|| env_non_empty("USERPROFILE").map(|p| PathBuf::from(p).join("AppData/Local").into()))
                    .map(|p| PathBuf::from(p).join("chimsim"))
                    .unwrap_or_else(|| PathBuf::from(".chimsim"))
            }
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            {
                env_non_empty("XDG_CACHE_HOME")
                    .map(|x| PathBuf::from(x).join("chimsim"))
                    .or_else(|| env_non_empty("HOME").map(|h| PathBuf::from(h).join(".cache/chimsim")))
                    .unwrap_or_else(|| PathBuf::from(".chimsim"))
            }
        };
        dir.join("community_substances.json")
    }

    fn load_cache_file(path: &Path) -> Option<Vec<WireSubstance>> {
        let data = fs::read_to_string(path).ok()?;
        serde_json::from_str(&data).ok()
    }

    fn save_cache_file(path: &Path, items: &[WireSubstance]) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("json.part");
        {
            let file = File::create(&tmp).map_err(|e| e.to_string())?;
            let writer = BufWriter::new(file);
            serde_json::to_writer(writer, items).map_err(|e| e.to_string())?;
        }
        fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    fn append_cache_file(path: &Path, item: &WireSubstance) -> Result<(), String> {
        let mut items = load_cache_file(path).unwrap_or_default();
        items.retain(|existing| existing.id != item.id);
        items.insert(0, item.clone());
        save_cache_file(path, &items)
    }
}

// ---------------------------------------------------------------------------
// WebAssembly implementation (auto-fetches same-origin PostgreSQL proxy)
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    use wasm_bindgen::JsCast as _;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_futures::JsFuture;

    struct Shared {
        started: bool,
        status: CommunityStatus,
        server_total: Option<usize>,
        server_user_count: Option<usize>,
        notices: Vec<CommunityNotice>,
    }

    pub struct CommunityManager {
        pub server_url: String,
        shared: Rc<RefCell<Shared>>,
        status_snap: CommunityStatus,
        server_total_snap: Option<usize>,
        server_user_snap: Option<usize>,
    }

    impl Default for CommunityManager {
        fn default() -> Self {
            Self::new()
        }
    }

    impl CommunityManager {
        pub fn new() -> Self {
            Self {
                server_url: String::new(),
                shared: Rc::new(RefCell::new(Shared {
                    started: false,
                    status: CommunityStatus::Idle,
                    server_total: None,
                    server_user_count: None,
                    notices: Vec::new(),
                })),
                status_snap: CommunityStatus::Idle,
                server_total_snap: None,
                server_user_snap: None,
            }
        }

        pub fn ensure_started(&mut self, ctx: &egui::Context) {
            {
                let mut st = self.shared.borrow_mut();
                if st.started {
                    return;
                }
                st.started = true;
            }
            self.sync_catalog(ctx);
        }

        pub fn status(&self) -> &CommunityStatus {
            &self.status_snap
        }

        pub fn is_busy(&self) -> bool {
            matches!(
                self.status_snap,
                CommunityStatus::Syncing | CommunityStatus::Publishing
            )
        }

        pub fn cache_path(&self) -> Option<&Path> {
            None
        }

        pub fn server_counts(&self) -> (Option<usize>, Option<usize>) {
            (self.server_total_snap, self.server_user_snap)
        }

        pub fn sync_catalog(&mut self, ctx: &egui::Context) {
            if self.is_busy() {
                return;
            }
            let url = match endpoint_url(&self.server_url, "/api/substances?limit=25000") {
                Ok(u) => u,
                Err(e) => {
                    self.shared.borrow_mut().status = CommunityStatus::Error(e.clone());
                    self.shared.borrow_mut().notices.push(CommunityNotice::Error(e));
                    return;
                }
            };
            self.shared.borrow_mut().status = CommunityStatus::Syncing;
            self.status_snap = CommunityStatus::Syncing;
            let shared = Rc::clone(&self.shared);
            let repaint = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let res = fetch_catalog_wasm(&url).await;
                {
                    let mut st = shared.borrow_mut();
                    match res {
                        Ok(resp) => {
                            let converted = convert_wire_batch(resp.items);
                            let loaded = substances::replace_community(converted);
                            st.server_total = Some(resp.total);
                            st.server_user_count = Some(resp.user_count);
                            st.status = CommunityStatus::Idle;
                            st.notices.push(CommunityNotice::Synced { loaded });
                        }
                        Err(err) => {
                            st.status = CommunityStatus::Error(err.clone());
                            st.notices.push(CommunityNotice::Error(err));
                        }
                    }
                }
                repaint.request_repaint();
            });
        }

        pub fn create_substance(&mut self, payload: CreateSubstancePayload, ctx: &egui::Context) {
            if self.is_busy() {
                return;
            }
            let url = match endpoint_url(&self.server_url, "/api/substances") {
                Ok(u) => u,
                Err(e) => {
                    self.shared.borrow_mut().status = CommunityStatus::Error(e.clone());
                    self.shared.borrow_mut().notices.push(CommunityNotice::Error(e));
                    return;
                }
            };
            self.shared.borrow_mut().status = CommunityStatus::Publishing;
            self.status_snap = CommunityStatus::Publishing;
            let shared = Rc::clone(&self.shared);
            let repaint = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let res = post_substance_wasm(&url, &payload).await;
                {
                    let mut st = shared.borrow_mut();
                    match res {
                        Ok(item) => {
                            let id = item.id.clone();
                            let name = item.name.clone();
                            if let Some(sub) = item.into_substance() {
                                substances::upsert_community(sub);
                                if let Some(t) = st.server_total.as_mut() {
                                    *t += 1;
                                }
                                if let Some(u) = st.server_user_count.as_mut() {
                                    *u += 1;
                                }
                            }
                            st.status = CommunityStatus::Idle;
                            st.notices.push(CommunityNotice::Created { id, name });
                        }
                        Err(err) => {
                            st.status = CommunityStatus::Error(err.clone());
                            st.notices.push(CommunityNotice::Error(err));
                        }
                    }
                }
                repaint.request_repaint();
            });
        }

        pub fn clear_local(&mut self) {}

        pub fn poll(&mut self) -> Vec<CommunityNotice> {
            let mut st = self.shared.borrow_mut();
            self.status_snap = st.status.clone();
            self.server_total_snap = st.server_total;
            self.server_user_snap = st.server_user_count;
            std::mem::take(&mut st.notices)
        }
    }

    async fn fetch_catalog_wasm(url: &str) -> Result<CatalogListResponse, String> {
        let window = web_sys::window().ok_or_else(|| "No browser window".to_owned())?;
        let resp_val = JsFuture::from(window.fetch_with_str(url))
            .await
            .map_err(js_err)?;
        let resp: web_sys::Response = resp_val.dyn_into().map_err(js_err)?;
        let status = resp.status();
        let text_val = JsFuture::from(resp.text().map_err(js_err)?)
            .await
            .map_err(js_err)?;
        let text = text_val.as_string().unwrap_or_default();
        if !resp.ok() {
            return Err(format!("HTTP {status}: {}", text.trim()));
        }
        serde_json::from_str(&text).map_err(|e| format!("Invalid substance JSON: {e}"))
    }

    async fn post_substance_wasm(
        url: &str,
        payload: &CreateSubstancePayload,
    ) -> Result<WireSubstance, String> {
        let body = serde_json::to_string(payload).map_err(|e| e.to_string())?;
        let opts = web_sys::RequestInit::new();
        opts.set_method("POST");
        opts.set_mode(web_sys::RequestMode::SameOrigin);
        opts.set_body(&JsValue::from_str(&body));
        let headers = web_sys::Headers::new().map_err(js_err)?;
        headers.set("Content-Type", "application/json").map_err(js_err)?;
        opts.set_headers(&headers);

        let req = web_sys::Request::new_with_str_and_init(url, &opts).map_err(js_err)?;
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
            return Err(format!("HTTP {status}: {}", text.trim()));
        }
        serde_json::from_str(&text).map_err(|e| format!("Invalid created substance JSON: {e}"))
    }

    fn js_err(v: JsValue) -> String {
        v.as_string()
            .or_else(|| js_sys::JSON::stringify(&v).ok().and_then(|s| s.as_string()))
            .unwrap_or_else(|| "Network request failed".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_substance_roundtrip_and_catalog_upsert() {
        let before = substances::all().len();
        let sample = WireSubstance {
            id: "test_custom_citrate_01".to_owned(),
            name: "0.25 M Sodium Citrate Buffer".to_owned(),
            aliases: "Citrate pH 6.0".to_owned(),
            formula: "Na3C6H5O7".to_owned(),
            category: "Buffer".to_owned(),
            phase: "aq".to_owned(),
            molarity: Some(0.25),
            density: Some(1.01),
            dhf_kj_mol: Some(-3080.0),
            s_j_mol_k: None,
            acid_base: "Buffer".to_owned(),
            acid_base_val: Some(6.0),
            solubility: "Soluble".to_owned(),
            melting_c: None,
            boiling_c: Some(100.5),
            hazards: String::new(),
            notes: "Test custom buffer".to_owned(),
            author: "Lab A".to_owned(),
            is_user: true,
        };
        let sub = sample.into_substance().expect("valid wire substance");
        assert!(sub.is_community);
        assert!(sub.notes.contains("Created by Lab A"));
        assert!(matches!(sub.acid_base, AcidBase::Buffer(ph) if (ph - 6.0).abs() < 1e-6));

        let loaded = substances::replace_community(vec![sub]);
        assert_eq!(loaded, 1);
        assert_eq!(substances::community_count(), 1);
        assert_eq!(substances::all().len(), before + 1);
        assert!(substances::by_id("test_custom_citrate_01").is_some());

        substances::clear_community();
        assert_eq!(substances::community_count(), 0);
        assert!(substances::by_id("test_custom_citrate_01").is_none());
    }

    #[test]
    fn endpoint_url_joins_cleanly() {
        let u = endpoint_url("http://nasulica.cockatoo-cat.ts.net:8091/", "/api/substances")
            .expect("valid url");
        assert_eq!(u, "http://nasulica.cockatoo-cat.ts.net:8091/api/substances");
        assert!(endpoint_url("ftp://bad.host", "/api/substances").is_err());
    }
}

pub use imp::CommunityManager;
