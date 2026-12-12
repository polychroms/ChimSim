//! Shared community PostgreSQL substance/solution client, auth sessions, and local cache.
//! Desktop downloads on demand (`ureq`, works in both `-ai` and `-no-ai` builds) and caches
//! locally; WebAssembly automatically fetches `/api/substances` on startup.

use std::path::Path;

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::reactions::{self, CommunityReactionInput};
use crate::substances;
use crate::types::{AcidBase, Phase, ReactionCategory, Solubility, Substance, SubstanceCategory};

pub const DEFAULT_NATIVE_SERVER_URL: &str = match option_env!("CHIMSIM_SERVER_URL") {
    Some(v) => v,
    None => "https://chimsim.polychroms.dev",
};

pub const DEFAULT_DAILY_LIMIT: usize = 50;

fn default_daily_limit() -> usize {
    DEFAULT_DAILY_LIMIT
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSession {
    pub token: String,
    pub username: String,
    #[serde(default)]
    pub daily_used: usize,
    #[serde(default = "default_daily_limit")]
    pub daily_limit: usize,
}

impl AuthSession {
    pub fn daily_remaining(&self) -> usize {
        self.daily_limit.saturating_sub(self.daily_used)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommunityStatus {
    Idle,
    Syncing,
    Authenticating,
    Publishing,
    Error(String),
}

#[derive(Debug, Clone)]
pub enum CommunityNotice {
    Synced { loaded: usize, reactions: usize },
    SignedIn { username: String },
    SignedOut,
    Created { id: String, name: String },
    ReactionCreated { id: String, name: String },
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

#[derive(Debug, Deserialize)]
struct CreateSubstanceResponse {
    #[serde(flatten)]
    item: WireSubstance,
    #[serde(default)]
    daily_used: Option<usize>,
    #[serde(default)]
    daily_limit: Option<usize>,
}

#[derive(Debug, Serialize)]
struct AuthCredentials<'a> {
    username: &'a str,
    password: &'a str,
}

#[derive(Debug, Deserialize)]
struct AuthResponse {
    token: String,
    username: String,
    #[serde(default)]
    daily_used: usize,
    #[serde(default = "default_daily_limit")]
    daily_limit: usize,
}

#[derive(Debug, Deserialize)]
struct MeResponse {
    username: String,
    #[serde(default)]
    daily_used: usize,
    #[serde(default = "default_daily_limit")]
    daily_limit: usize,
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

#[derive(Debug, Clone, Serialize)]
pub struct CreateReactionSpecies {
    pub formula: String,
    pub phase: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateReactionPayload {
    pub name: String,
    pub category: String,
    pub reactants: Vec<CreateReactionSpecies>,
    pub products: Vec<CreateReactionSpecies>,
    pub reversible: bool,
    pub conditions: String,
    pub dh_kj_mol: Option<f64>,
    pub observations: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireReaction {
    pub id: String,
    pub name: String,
    pub category: String,
    pub reactants: Vec<[String; 2]>,
    pub products: Vec<[String; 2]>,
    #[serde(default)]
    pub reversible: bool,
    #[serde(default)]
    pub conditions: String,
    #[serde(default)]
    pub dh_kj_mol: Option<f64>,
    #[serde(default)]
    pub observations: String,
    #[serde(default)]
    pub author: String,
}

#[derive(Debug, Deserialize)]
struct ReactionListResponse {
    #[serde(default)]
    items: Vec<WireReaction>,
}

#[derive(Debug, Deserialize)]
struct CreateReactionResponse {
    #[serde(flatten)]
    item: WireReaction,
    #[serde(default)]
    daily_used: Option<usize>,
    #[serde(default)]
    daily_limit: Option<usize>,
}

impl WireReaction {
    pub fn into_community_input(self) -> Option<CommunityReactionInput> {
        if self.id.trim().is_empty()
            || self.name.trim().is_empty()
            || self.reactants.is_empty()
            || self.products.is_empty()
        {
            return None;
        }
        Some(CommunityReactionInput {
            id: self.id,
            name: self.name,
            category: ReactionCategory::from_wire(&self.category),
            reactants: self.reactants.into_iter().map(|[f, p]| (f, p)).collect(),
            products: self.products.into_iter().map(|[f, p]| (f, p)).collect(),
            reversible: self.reversible,
            conditions: self.conditions,
            dh_kj_mol: self.dh_kj_mol.filter(|v| v.is_finite()),
            observations: self.observations,
            author: self.author,
        })
    }
}

fn convert_wire_reactions(items: Vec<WireReaction>) -> Vec<CommunityReactionInput> {
    items
        .into_iter()
        .filter_map(WireReaction::into_community_input)
        .collect()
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

fn extract_api_error(body: &str, status: u16) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(d) = v.get("detail").or_else(|| v.get("error")).and_then(|x| x.as_str()) {
            return d.to_owned();
        }
        if let Some(arr) = v.get("detail").and_then(|x| x.as_array()) {
            if let Some(msg) = arr.first().and_then(|x| x.get("msg")).and_then(|x| x.as_str()) {
                return msg.to_owned();
            }
        }
    }
    let trimmed = body.trim();
    if trimmed.is_empty() {
        format!("HTTP {status}")
    } else {
        format!("HTTP {status}: {trimmed}")
    }
}

pub fn endpoint_url(server_url: &str, path: &str) -> Result<String, String> {
    let trimmed = server_url.trim().trim_end_matches('/');
    #[cfg(target_arch = "wasm32")]
    {
        if trimmed.is_empty() {
            return Ok(if path.starts_with('/') {
                path.to_owned()
            } else {
                format!("/{path}")
            });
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
    use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
    use std::thread;
    use std::time::Duration;

    enum Ev {
        Synced {
            items: Vec<WireSubstance>,
            reactions: Vec<WireReaction>,
            total: usize,
            user_count: usize,
        },
        Authed(AuthSession),
        Refreshed(AuthSession),
        SessionInvalid,
        Created {
            item: WireSubstance,
            daily_used: Option<usize>,
            daily_limit: Option<usize>,
        },
        ReactionCreated {
            item: WireReaction,
            daily_used: Option<usize>,
            daily_limit: Option<usize>,
        },
        Unauthorized(String),
        Error(String),
    }

    pub struct CommunityManager {
        pub server_url: String,
        cache_path: PathBuf,
        rxn_cache_path: PathBuf,
        auth_path: PathBuf,
        auth: Option<AuthSession>,
        status: CommunityStatus,
        server_total: Option<usize>,
        server_user_count: Option<usize>,
        tx: Sender<Ev>,
        rx: Receiver<Ev>,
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
            let dir = resolve_cache_dir();
            let cache_path = dir.join("community_substances.json");
            let rxn_cache_path = dir.join("community_reactions.json");
            let auth_path = dir.join("community_auth.json");
            if let Some(cached) = load_cache_file(&cache_path) {
                let converted = convert_wire_batch(cached);
                substances::replace_community(converted);
            }
            if let Some(cached_rxns) = load_json_file::<Vec<WireReaction>>(&rxn_cache_path) {
                reactions::replace_community(convert_wire_reactions(cached_rxns));
            }
            let auth = load_auth_file(&auth_path);
            let (tx, rx) = mpsc::channel();
            Self {
                server_url,
                cache_path,
                rxn_cache_path,
                auth_path,
                auth,
                status: CommunityStatus::Idle,
                server_total: None,
                server_user_count: None,
                tx,
                rx,
                notice_queue: Vec::new(),
            }
        }

        pub fn ensure_started(&mut self, _ctx: &egui::Context) {}

        pub fn auth(&self) -> Option<&AuthSession> {
            self.auth.as_ref()
        }

        pub fn status(&self) -> &CommunityStatus {
            &self.status
        }

        pub fn is_busy(&self) -> bool {
            matches!(
                self.status,
                CommunityStatus::Syncing | CommunityStatus::Authenticating | CommunityStatus::Publishing
            )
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
            let rxn_url = endpoint_url(&self.server_url, "/api/reactions?limit=5000").ok();
            self.status = CommunityStatus::Syncing;
            let tx = self.tx.clone();
            let cache_path = self.cache_path.clone();
            let rxn_cache_path = self.rxn_cache_path.clone();
            let repaint = ctx.clone();
            thread::Builder::new()
                .name("chimsim-db-sync".to_owned())
                .spawn(move || {
                    match fetch_all(&url) {
                        Ok(resp) => {
                            let _ = save_cache_file(&cache_path, &resp.items);
                            let rxn_items = rxn_url
                                .as_deref()
                                .and_then(|u| fetch_reactions(u).ok())
                                .map(|r| {
                                    let _ = save_json_file(&rxn_cache_path, &r.items);
                                    r.items
                                })
                                .unwrap_or_default();
                            let _ = tx.send(Ev::Synced {
                                items: resp.items,
                                reactions: rxn_items,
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

        pub fn register(&mut self, username: String, password: String, ctx: &egui::Context) {
            self.submit_auth("/api/auth/register", username, password, ctx);
        }

        pub fn login(&mut self, username: String, password: String, ctx: &egui::Context) {
            self.submit_auth("/api/auth/login", username, password, ctx);
        }

        fn submit_auth(
            &mut self,
            path: &str,
            username: String,
            password: String,
            ctx: &egui::Context,
        ) {
            if self.is_busy() {
                return;
            }
            let url = match endpoint_url(&self.server_url, path) {
                Ok(u) => u,
                Err(msg) => {
                    self.status = CommunityStatus::Error(msg.clone());
                    self.notice_queue.push(CommunityNotice::Error(msg));
                    return;
                }
            };
            self.status = CommunityStatus::Authenticating;
            let tx = self.tx.clone();
            let auth_path = self.auth_path.clone();
            let repaint = ctx.clone();
            thread::Builder::new()
                .name("chimsim-db-auth".to_owned())
                .spawn(move || {
                    match post_auth(&url, username.trim(), &password) {
                        Ok(session) => {
                            let _ = save_auth_file(&auth_path, &session);
                            let _ = tx.send(Ev::Authed(session));
                        }
                        Err(err) => {
                            let _ = tx.send(Ev::Error(err));
                        }
                    }
                    repaint.request_repaint();
                })
                .ok();
        }

        pub fn refresh_auth(&mut self, ctx: &egui::Context) {
            let Some(session) = self.auth.clone() else {
                return;
            };
            let Ok(url) = endpoint_url(&self.server_url, "/api/auth/me") else {
                return;
            };
            let tx = self.tx.clone();
            let auth_path = self.auth_path.clone();
            let repaint = ctx.clone();
            thread::Builder::new()
                .name("chimsim-db-me".to_owned())
                .spawn(move || {
                    match fetch_me(&url, &session.token) {
                        Ok(me) => {
                            let updated = AuthSession {
                                token: session.token,
                                username: me.username,
                                daily_used: me.daily_used,
                                daily_limit: me.daily_limit,
                            };
                            let _ = save_auth_file(&auth_path, &updated);
                            let _ = tx.send(Ev::Refreshed(updated));
                        }
                        Err(MeErr::Unauthorized) => {
                            let _ = fs::remove_file(&auth_path);
                            let _ = tx.send(Ev::SessionInvalid);
                        }
                        Err(MeErr::Network) => {}
                    }
                    repaint.request_repaint();
                })
                .ok();
        }

        pub fn logout(&mut self, ctx: &egui::Context) {
            let prev = self.auth.take();
            let _ = fs::remove_file(&self.auth_path);
            if !self.is_busy() {
                self.status = CommunityStatus::Idle;
            }
            self.notice_queue.push(CommunityNotice::SignedOut);
            if let (Some(sess), Ok(url)) = (prev, endpoint_url(&self.server_url, "/api/auth/logout")) {
                let repaint = ctx.clone();
                thread::Builder::new()
                    .name("chimsim-db-logout".to_owned())
                    .spawn(move || {
                        let _ = http_agent()
                            .post(&url)
                            .header("Authorization", &format!("Bearer {}", sess.token))
                            .send_empty();
                        repaint.request_repaint();
                    })
                    .ok();
            }
        }

        pub fn create_substance(&mut self, payload: CreateSubstancePayload, ctx: &egui::Context) {
            if self.is_busy() {
                return;
            }
            let Some(token) = self.auth.as_ref().map(|a| a.token.clone()) else {
                let msg = "Sign in required to publish custom substances.".to_owned();
                self.status = CommunityStatus::Error(msg.clone());
                self.notice_queue.push(CommunityNotice::Error(msg));
                return;
            };
            let url = match endpoint_url(&self.server_url, "/api/substances") {
                Ok(u) => u,
                Err(msg) => {
                    self.status = CommunityStatus::Error(msg.clone());
                    self.notice_queue.push(CommunityNotice::Error(msg));
                    return;
                }
            };
            self.status = CommunityStatus::Publishing;
            let tx = self.tx.clone();
            let cache_path = self.cache_path.clone();
            let auth_path = self.auth_path.clone();
            let repaint = ctx.clone();
            thread::Builder::new()
                .name("chimsim-db-post".to_owned())
                .spawn(move || {
                    match post_substance(&url, &payload, &token) {
                        Ok(resp) => {
                            let _ = append_cache_file(&cache_path, &resp.item);
                            let _ = tx.send(Ev::Created {
                                item: resp.item,
                                daily_used: resp.daily_used,
                                daily_limit: resp.daily_limit,
                            });
                        }
                        Err(PostErr::Unauthorized(msg)) => {
                            let _ = fs::remove_file(&auth_path);
                            let _ = tx.send(Ev::Unauthorized(msg));
                        }
                        Err(PostErr::Other(err)) => {
                            let _ = tx.send(Ev::Error(err));
                        }
                    }
                    repaint.request_repaint();
                })
                .ok();
        }

        pub fn create_reaction(&mut self, payload: CreateReactionPayload, ctx: &egui::Context) {
            if self.is_busy() {
                return;
            }
            let Some(token) = self.auth.as_ref().map(|a| a.token.clone()) else {
                let msg = "Sign in required to publish custom reactions.".to_owned();
                self.status = CommunityStatus::Error(msg.clone());
                self.notice_queue.push(CommunityNotice::Error(msg));
                return;
            };
            let url = match endpoint_url(&self.server_url, "/api/reactions") {
                Ok(u) => u,
                Err(msg) => {
                    self.status = CommunityStatus::Error(msg.clone());
                    self.notice_queue.push(CommunityNotice::Error(msg));
                    return;
                }
            };
            self.status = CommunityStatus::Publishing;
            let tx = self.tx.clone();
            let rxn_cache_path = self.rxn_cache_path.clone();
            let auth_path = self.auth_path.clone();
            let repaint = ctx.clone();
            thread::Builder::new()
                .name("chimsim-db-post-rxn".to_owned())
                .spawn(move || {
                    match post_reaction(&url, &payload, &token) {
                        Ok(resp) => {
                            let _ = append_rxn_cache(&rxn_cache_path, &resp.item);
                            let _ = tx.send(Ev::ReactionCreated {
                                item: resp.item,
                                daily_used: resp.daily_used,
                                daily_limit: resp.daily_limit,
                            });
                        }
                        Err(PostErr::Unauthorized(msg)) => {
                            let _ = fs::remove_file(&auth_path);
                            let _ = tx.send(Ev::Unauthorized(msg));
                        }
                        Err(PostErr::Other(err)) => {
                            let _ = tx.send(Ev::Error(err));
                        }
                    }
                    repaint.request_repaint();
                })
                .ok();
        }

        pub fn clear_local(&mut self) {
            substances::clear_community();
            reactions::clear_community();
            let _ = fs::remove_file(&self.cache_path);
            let _ = fs::remove_file(&self.rxn_cache_path);
            self.server_total = None;
            self.server_user_count = None;
            if !self.is_busy() {
                self.status = CommunityStatus::Idle;
            }
        }

        pub fn poll(&mut self) -> Vec<CommunityNotice> {
            loop {
                match self.rx.try_recv() {
                    Ok(ev) => match ev {
                        Ev::Synced {
                            items,
                            reactions: rxn_items,
                            total,
                            user_count,
                        } => {
                            let converted = convert_wire_batch(items);
                            let loaded = substances::replace_community(converted);
                            let rxn_loaded =
                                reactions::replace_community(convert_wire_reactions(rxn_items));
                            self.server_total = Some(total);
                            self.server_user_count = Some(user_count);
                            self.status = CommunityStatus::Idle;
                            self.notice_queue.push(CommunityNotice::Synced {
                                loaded,
                                reactions: rxn_loaded,
                            });
                        }
                        Ev::Authed(session) => {
                            let username = session.username.clone();
                            self.auth = Some(session);
                            self.status = CommunityStatus::Idle;
                            self.notice_queue.push(CommunityNotice::SignedIn { username });
                        }
                        Ev::Refreshed(session) => {
                            self.auth = Some(session);
                        }
                        Ev::SessionInvalid => {
                            self.auth = None;
                        }
                        Ev::Created {
                            item,
                            daily_used,
                            daily_limit,
                        } => {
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
                            if let Some(auth) = self.auth.as_mut() {
                                auth.daily_used = daily_used.unwrap_or(auth.daily_used + 1);
                                if let Some(lim) = daily_limit {
                                    auth.daily_limit = lim;
                                }
                                let _ = save_auth_file(&self.auth_path, auth);
                            }
                            self.status = CommunityStatus::Idle;
                            self.notice_queue.push(CommunityNotice::Created { id, name });
                        }
                        Ev::ReactionCreated {
                            item,
                            daily_used,
                            daily_limit,
                        } => {
                            let id = item.id.clone();
                            let name = item.name.clone();
                            if let Some(inp) = item.into_community_input() {
                                reactions::upsert_community(inp);
                            }
                            if let Some(auth) = self.auth.as_mut() {
                                auth.daily_used = daily_used.unwrap_or(auth.daily_used + 1);
                                if let Some(lim) = daily_limit {
                                    auth.daily_limit = lim;
                                }
                                let _ = save_auth_file(&self.auth_path, auth);
                            }
                            self.status = CommunityStatus::Idle;
                            self.notice_queue
                                .push(CommunityNotice::ReactionCreated { id, name });
                        }
                        Ev::Unauthorized(msg) => {
                            self.auth = None;
                            self.status = CommunityStatus::Error(msg.clone());
                            self.notice_queue.push(CommunityNotice::Error(msg));
                        }
                        Ev::Error(msg) => {
                            self.status = CommunityStatus::Error(msg.clone());
                            self.notice_queue.push(CommunityNotice::Error(msg));
                        }
                    },
                    Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
                }
            }
            std::mem::take(&mut self.notice_queue)
        }
    }

    enum PostErr {
        Unauthorized(String),
        Other(String),
    }

    enum MeErr {
        Unauthorized,
        Network,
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
            return Err(extract_api_error(&text, status));
        }
        serde_json::from_str(&text).map_err(|e| format!("Invalid substance JSON from server: {e}"))
    }

    fn fetch_reactions(url: &str) -> Result<ReactionListResponse, String> {
        let mut resp = http_agent()
            .get(url)
            .call()
            .map_err(|e| format!("Failed fetching reactions: {e}"))?;
        let status = resp.status().as_u16();
        let text = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("Failed reading reactions response: {e}"))?;
        if status >= 400 {
            return Err(extract_api_error(&text, status));
        }
        serde_json::from_str(&text).map_err(|e| format!("Invalid reaction JSON: {e}"))
    }

    fn post_reaction(
        url: &str,
        payload: &CreateReactionPayload,
        token: &str,
    ) -> Result<CreateReactionResponse, PostErr> {
        let body = serde_json::to_string(payload)
            .map_err(|e| PostErr::Other(format!("Failed encoding reaction JSON: {e}")))?;
        let mut resp = http_agent()
            .post(url)
            .header("Content-Type", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send(body)
            .map_err(|e| PostErr::Other(format!("Failed submitting reaction to server: {e}")))?;
        let status = resp.status().as_u16();
        let text = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| PostErr::Other(format!("Failed reading server response: {e}")))?;
        if status == 401 {
            return Err(PostErr::Unauthorized(extract_api_error(&text, status)));
        }
        if status >= 400 {
            return Err(PostErr::Other(extract_api_error(&text, status)));
        }
        serde_json::from_str(&text)
            .map_err(|e| PostErr::Other(format!("Invalid created reaction JSON: {e}")))
    }

    fn post_auth(url: &str, username: &str, password: &str) -> Result<AuthSession, String> {
        let body = serde_json::to_string(&AuthCredentials { username, password })
            .map_err(|e| format!("Failed encoding credentials: {e}"))?;
        let mut resp = http_agent()
            .post(url)
            .header("Content-Type", "application/json")
            .send(body)
            .map_err(|e| format!("Failed connecting to auth server: {e}"))?;
        let status = resp.status().as_u16();
        let text = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("Failed reading auth response: {e}"))?;
        if status >= 400 {
            return Err(extract_api_error(&text, status));
        }
        let parsed: AuthResponse =
            serde_json::from_str(&text).map_err(|e| format!("Invalid auth response: {e}"))?;
        Ok(AuthSession {
            token: parsed.token,
            username: parsed.username,
            daily_used: parsed.daily_used,
            daily_limit: parsed.daily_limit,
        })
    }

    fn fetch_me(url: &str, token: &str) -> Result<MeResponse, MeErr> {
        let mut resp = http_agent()
            .get(url)
            .header("Authorization", &format!("Bearer {token}"))
            .call()
            .map_err(|_| MeErr::Network)?;
        let status = resp.status().as_u16();
        if status == 401 {
            return Err(MeErr::Unauthorized);
        }
        if status >= 400 {
            return Err(MeErr::Network);
        }
        let text = resp.body_mut().read_to_string().map_err(|_| MeErr::Network)?;
        serde_json::from_str(&text).map_err(|_| MeErr::Network)
    }

    fn post_substance(
        url: &str,
        payload: &CreateSubstancePayload,
        token: &str,
    ) -> Result<CreateSubstanceResponse, PostErr> {
        let body = serde_json::to_string(payload)
            .map_err(|e| PostErr::Other(format!("Failed encoding substance JSON: {e}")))?;
        let mut resp = http_agent()
            .post(url)
            .header("Content-Type", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send(body)
            .map_err(|e| PostErr::Other(format!("Failed submitting substance to server: {e}")))?;
        let status = resp.status().as_u16();
        let text = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| PostErr::Other(format!("Failed reading server response: {e}")))?;
        if status == 401 {
            return Err(PostErr::Unauthorized(extract_api_error(&text, status)));
        }
        if status >= 400 {
            return Err(PostErr::Other(extract_api_error(&text, status)));
        }
        serde_json::from_str(&text)
            .map_err(|e| PostErr::Other(format!("Invalid created substance JSON: {e}")))
    }

    fn env_non_empty(key: &str) -> Option<OsString> {
        std::env::var_os(key).filter(|v| !v.is_empty())
    }

    fn resolve_cache_dir() -> PathBuf {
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
    }

    fn load_json_file<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
        let data = fs::read_to_string(path).ok()?;
        serde_json::from_str(&data).ok()
    }

    fn save_json_file<T: Serialize + ?Sized>(path: &Path, items: &T) -> Result<(), String> {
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

    fn load_cache_file(path: &Path) -> Option<Vec<WireSubstance>> {
        load_json_file(path)
    }

    fn save_cache_file(path: &Path, items: &[WireSubstance]) -> Result<(), String> {
        save_json_file(path, items)
    }

    fn append_cache_file(path: &Path, item: &WireSubstance) -> Result<(), String> {
        let mut items = load_cache_file(path).unwrap_or_default();
        items.retain(|existing| existing.id != item.id);
        items.insert(0, item.clone());
        save_cache_file(path, &items)
    }

    fn append_rxn_cache(path: &Path, item: &WireReaction) -> Result<(), String> {
        let mut items = load_json_file::<Vec<WireReaction>>(path).unwrap_or_default();
        items.retain(|existing| existing.id != item.id);
        items.insert(0, item.clone());
        save_json_file(path, &items)
    }

    fn load_auth_file(path: &Path) -> Option<AuthSession> {
        let data = fs::read_to_string(path).ok()?;
        let sess: AuthSession = serde_json::from_str(&data).ok()?;
        if sess.token.trim().is_empty() || sess.username.trim().is_empty() {
            return None;
        }
        Some(sess)
    }

    fn save_auth_file(path: &Path, session: &AuthSession) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("auth.part");
        {
            let file = File::create(&tmp).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
            }
            let writer = BufWriter::new(file);
            serde_json::to_writer(writer, session).map_err(|e| e.to_string())?;
        }
        fs::rename(&tmp, path).map_err(|e| e.to_string())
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

    const AUTH_STORAGE_KEY: &str = "chimsim_auth_v1";

    struct Shared {
        started: bool,
        auth: Option<AuthSession>,
        status: CommunityStatus,
        server_total: Option<usize>,
        server_user_count: Option<usize>,
        notices: Vec<CommunityNotice>,
    }

    pub struct CommunityManager {
        pub server_url: String,
        shared: Rc<RefCell<Shared>>,
        auth_snap: Option<AuthSession>,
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
            let auth = load_auth_storage();
            Self {
                server_url: String::new(),
                shared: Rc::new(RefCell::new(Shared {
                    started: false,
                    auth: auth.clone(),
                    status: CommunityStatus::Idle,
                    server_total: None,
                    server_user_count: None,
                    notices: Vec::new(),
                })),
                auth_snap: auth,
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
            self.refresh_auth(ctx);
        }

        pub fn auth(&self) -> Option<&AuthSession> {
            self.auth_snap.as_ref()
        }

        pub fn status(&self) -> &CommunityStatus {
            &self.status_snap
        }

        pub fn is_busy(&self) -> bool {
            matches!(
                self.status_snap,
                CommunityStatus::Syncing | CommunityStatus::Authenticating | CommunityStatus::Publishing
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
            let rxn_url = endpoint_url(&self.server_url, "/api/reactions?limit=5000").ok();
            self.shared.borrow_mut().status = CommunityStatus::Syncing;
            self.status_snap = CommunityStatus::Syncing;
            let shared = Rc::clone(&self.shared);
            let repaint = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let res = fetch_catalog_wasm(&url).await;
                let rxn_items = match rxn_url {
                    Some(ref u) => fetch_reactions_wasm(u).await.map(|r| r.items).unwrap_or_default(),
                    None => Vec::new(),
                };
                {
                    let mut st = shared.borrow_mut();
                    match res {
                        Ok(resp) => {
                            let converted = convert_wire_batch(resp.items);
                            let loaded = substances::replace_community(converted);
                            let rxn_loaded =
                                reactions::replace_community(convert_wire_reactions(rxn_items));
                            st.server_total = Some(resp.total);
                            st.server_user_count = Some(resp.user_count);
                            st.status = CommunityStatus::Idle;
                            st.notices.push(CommunityNotice::Synced {
                                loaded,
                                reactions: rxn_loaded,
                            });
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

        pub fn register(&mut self, username: String, password: String, ctx: &egui::Context) {
            self.submit_auth("/api/auth/register", username, password, ctx);
        }

        pub fn login(&mut self, username: String, password: String, ctx: &egui::Context) {
            self.submit_auth("/api/auth/login", username, password, ctx);
        }

        fn submit_auth(
            &mut self,
            path: &str,
            username: String,
            password: String,
            ctx: &egui::Context,
        ) {
            if self.is_busy() {
                return;
            }
            let url = match endpoint_url(&self.server_url, path) {
                Ok(u) => u,
                Err(e) => {
                    self.shared.borrow_mut().status = CommunityStatus::Error(e.clone());
                    self.shared.borrow_mut().notices.push(CommunityNotice::Error(e));
                    return;
                }
            };
            self.shared.borrow_mut().status = CommunityStatus::Authenticating;
            self.status_snap = CommunityStatus::Authenticating;
            let shared = Rc::clone(&self.shared);
            let repaint = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let res = post_auth_wasm(&url, username.trim(), &password).await;
                {
                    let mut st = shared.borrow_mut();
                    match res {
                        Ok(session) => {
                            save_auth_storage(&session);
                            let uname = session.username.clone();
                            st.auth = Some(session);
                            st.status = CommunityStatus::Idle;
                            st.notices.push(CommunityNotice::SignedIn { username: uname });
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

        pub fn refresh_auth(&mut self, ctx: &egui::Context) {
            let Some(session) = self.shared.borrow().auth.clone() else {
                return;
            };
            let Ok(url) = endpoint_url(&self.server_url, "/api/auth/me") else {
                return;
            };
            let shared = Rc::clone(&self.shared);
            let repaint = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match fetch_me_wasm(&url, &session.token).await {
                    Ok(me) => {
                        let updated = AuthSession {
                            token: session.token,
                            username: me.username,
                            daily_used: me.daily_used,
                            daily_limit: me.daily_limit,
                        };
                        save_auth_storage(&updated);
                        shared.borrow_mut().auth = Some(updated);
                    }
                    Err(true) => {
                        clear_auth_storage();
                        shared.borrow_mut().auth = None;
                    }
                    Err(false) => {}
                }
                repaint.request_repaint();
            });
        }

        pub fn logout(&mut self, ctx: &egui::Context) {
            let prev = self.shared.borrow_mut().auth.take();
            self.auth_snap = None;
            clear_auth_storage();
            if !self.is_busy() {
                self.shared.borrow_mut().status = CommunityStatus::Idle;
                self.status_snap = CommunityStatus::Idle;
            }
            self.shared.borrow_mut().notices.push(CommunityNotice::SignedOut);
            if let (Some(sess), Ok(url)) = (prev, endpoint_url(&self.server_url, "/api/auth/logout")) {
                let repaint = ctx.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = post_logout_wasm(&url, &sess.token).await;
                    repaint.request_repaint();
                });
            }
        }

        pub fn create_substance(&mut self, payload: CreateSubstancePayload, ctx: &egui::Context) {
            if self.is_busy() {
                return;
            }
            let Some(token) = self.shared.borrow().auth.as_ref().map(|a| a.token.clone()) else {
                let msg = "Sign in required to publish custom substances.".to_owned();
                self.shared.borrow_mut().status = CommunityStatus::Error(msg.clone());
                self.shared.borrow_mut().notices.push(CommunityNotice::Error(msg));
                return;
            };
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
                let res = post_substance_wasm(&url, &payload, &token).await;
                {
                    let mut st = shared.borrow_mut();
                    match res {
                        Ok(resp) => {
                            let id = resp.item.id.clone();
                            let name = resp.item.name.clone();
                            if let Some(sub) = resp.item.into_substance() {
                                substances::upsert_community(sub);
                                if let Some(t) = st.server_total.as_mut() {
                                    *t += 1;
                                }
                                if let Some(u) = st.server_user_count.as_mut() {
                                    *u += 1;
                                }
                            }
                            if let Some(auth) = st.auth.as_mut() {
                                auth.daily_used = resp.daily_used.unwrap_or(auth.daily_used + 1);
                                if let Some(lim) = resp.daily_limit {
                                    auth.daily_limit = lim;
                                }
                                save_auth_storage(auth);
                            }
                            st.status = CommunityStatus::Idle;
                            st.notices.push(CommunityNotice::Created { id, name });
                        }
                        Err((is_unauth, err)) => {
                            if is_unauth {
                                clear_auth_storage();
                                st.auth = None;
                            }
                            st.status = CommunityStatus::Error(err.clone());
                            st.notices.push(CommunityNotice::Error(err));
                        }
                    }
                }
                repaint.request_repaint();
            });
        }

        pub fn create_reaction(&mut self, payload: CreateReactionPayload, ctx: &egui::Context) {
            if self.is_busy() {
                return;
            }
            let Some(token) = self.shared.borrow().auth.as_ref().map(|a| a.token.clone()) else {
                let msg = "Sign in required to publish custom reactions.".to_owned();
                self.shared.borrow_mut().status = CommunityStatus::Error(msg.clone());
                self.shared.borrow_mut().notices.push(CommunityNotice::Error(msg));
                return;
            };
            let url = match endpoint_url(&self.server_url, "/api/reactions") {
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
                let res = post_reaction_wasm(&url, &payload, &token).await;
                {
                    let mut st = shared.borrow_mut();
                    match res {
                        Ok(resp) => {
                            let id = resp.item.id.clone();
                            let name = resp.item.name.clone();
                            if let Some(inp) = resp.item.into_community_input() {
                                reactions::upsert_community(inp);
                            }
                            if let Some(auth) = st.auth.as_mut() {
                                auth.daily_used = resp.daily_used.unwrap_or(auth.daily_used + 1);
                                if let Some(lim) = resp.daily_limit {
                                    auth.daily_limit = lim;
                                }
                                save_auth_storage(auth);
                            }
                            st.status = CommunityStatus::Idle;
                            st.notices
                                .push(CommunityNotice::ReactionCreated { id, name });
                        }
                        Err((is_unauth, err)) => {
                            if is_unauth {
                                clear_auth_storage();
                                st.auth = None;
                            }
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
            self.auth_snap = st.auth.clone();
            self.status_snap = st.status.clone();
            self.server_total_snap = st.server_total;
            self.server_user_snap = st.server_user_count;
            std::mem::take(&mut st.notices)
        }
    }

    fn load_auth_storage() -> Option<AuthSession> {
        let storage = web_sys::window()?.local_storage().ok()??;
        let raw = storage.get_item(AUTH_STORAGE_KEY).ok()??;
        let sess: AuthSession = serde_json::from_str(&raw).ok()?;
        if sess.token.trim().is_empty() || sess.username.trim().is_empty() {
            return None;
        }
        Some(sess)
    }

    fn save_auth_storage(session: &AuthSession) {
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
            if let Ok(raw) = serde_json::to_string(session) {
                let _ = storage.set_item(AUTH_STORAGE_KEY, &raw);
            }
        }
    }

    fn clear_auth_storage() {
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok()).flatten() {
            let _ = storage.remove_item(AUTH_STORAGE_KEY);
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
            return Err(extract_api_error(&text, status));
        }
        serde_json::from_str(&text).map_err(|e| format!("Invalid substance JSON: {e}"))
    }

    async fn fetch_reactions_wasm(url: &str) -> Result<ReactionListResponse, String> {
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
            return Err(extract_api_error(&text, status));
        }
        serde_json::from_str(&text).map_err(|e| format!("Invalid reaction JSON: {e}"))
    }

    async fn post_reaction_wasm(
        url: &str,
        payload: &CreateReactionPayload,
        token: &str,
    ) -> Result<CreateReactionResponse, (bool, String)> {
        let body = serde_json::to_string(payload).map_err(|e| (false, e.to_string()))?;
        let opts = web_sys::RequestInit::new();
        opts.set_method("POST");
        opts.set_mode(web_sys::RequestMode::SameOrigin);
        opts.set_body(&JsValue::from_str(&body));
        let headers = web_sys::Headers::new().map_err(|e| (false, js_err(e)))?;
        headers
            .set("Content-Type", "application/json")
            .map_err(|e| (false, js_err(e)))?;
        headers
            .set("Authorization", &format!("Bearer {token}"))
            .map_err(|e| (false, js_err(e)))?;
        opts.set_headers(&headers);

        let req = web_sys::Request::new_with_str_and_init(url, &opts).map_err(|e| (false, js_err(e)))?;
        let window = web_sys::window().ok_or_else(|| (false, "No browser window".to_owned()))?;
        let resp_val = JsFuture::from(window.fetch_with_request(&req))
            .await
            .map_err(|e| (false, js_err(e)))?;
        let resp: web_sys::Response = resp_val.dyn_into().map_err(|e| (false, js_err(e)))?;
        let status = resp.status();
        let text_val = JsFuture::from(resp.text().map_err(|e| (false, js_err(e)))?)
            .await
            .map_err(|e| (false, js_err(e)))?;
        let text = text_val.as_string().unwrap_or_default();
        if !resp.ok() {
            return Err((status == 401, extract_api_error(&text, status)));
        }
        serde_json::from_str(&text)
            .map_err(|e| (false, format!("Invalid created reaction JSON: {e}")))
    }

    async fn post_auth_wasm(
        url: &str,
        username: &str,
        password: &str,
    ) -> Result<AuthSession, String> {
        let body = serde_json::to_string(&AuthCredentials { username, password })
            .map_err(|e| e.to_string())?;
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
            return Err(extract_api_error(&text, status));
        }
        let parsed: AuthResponse =
            serde_json::from_str(&text).map_err(|e| format!("Invalid auth JSON: {e}"))?;
        Ok(AuthSession {
            token: parsed.token,
            username: parsed.username,
            daily_used: parsed.daily_used,
            daily_limit: parsed.daily_limit,
        })
    }

    async fn fetch_me_wasm(url: &str, token: &str) -> Result<MeResponse, bool> {
        let opts = web_sys::RequestInit::new();
        opts.set_method("GET");
        opts.set_mode(web_sys::RequestMode::SameOrigin);
        let headers = web_sys::Headers::new().map_err(|_| false)?;
        headers
            .set("Authorization", &format!("Bearer {token}"))
            .map_err(|_| false)?;
        opts.set_headers(&headers);

        let req = web_sys::Request::new_with_str_and_init(url, &opts).map_err(|_| false)?;
        let window = web_sys::window().ok_or(false)?;
        let resp_val = JsFuture::from(window.fetch_with_request(&req))
            .await
            .map_err(|_| false)?;
        let resp: web_sys::Response = resp_val.dyn_into().map_err(|_| false)?;
        if resp.status() == 401 {
            return Err(true);
        }
        if !resp.ok() {
            return Err(false);
        }
        let text_val = JsFuture::from(resp.text().map_err(|_| false)?)
            .await
            .map_err(|_| false)?;
        let text = text_val.as_string().unwrap_or_default();
        serde_json::from_str(&text).map_err(|_| false)
    }

    async fn post_logout_wasm(url: &str, token: &str) -> Result<(), String> {
        let opts = web_sys::RequestInit::new();
        opts.set_method("POST");
        opts.set_mode(web_sys::RequestMode::SameOrigin);
        let headers = web_sys::Headers::new().map_err(js_err)?;
        headers
            .set("Authorization", &format!("Bearer {token}"))
            .map_err(js_err)?;
        opts.set_headers(&headers);
        let req = web_sys::Request::new_with_str_and_init(url, &opts).map_err(js_err)?;
        let window = web_sys::window().ok_or_else(|| "No browser window".to_owned())?;
        let _ = JsFuture::from(window.fetch_with_request(&req)).await;
        Ok(())
    }

    async fn post_substance_wasm(
        url: &str,
        payload: &CreateSubstancePayload,
        token: &str,
    ) -> Result<CreateSubstanceResponse, (bool, String)> {
        let body = serde_json::to_string(payload).map_err(|e| (false, e.to_string()))?;
        let opts = web_sys::RequestInit::new();
        opts.set_method("POST");
        opts.set_mode(web_sys::RequestMode::SameOrigin);
        opts.set_body(&JsValue::from_str(&body));
        let headers = web_sys::Headers::new().map_err(|e| (false, js_err(e)))?;
        headers
            .set("Content-Type", "application/json")
            .map_err(|e| (false, js_err(e)))?;
        headers
            .set("Authorization", &format!("Bearer {token}"))
            .map_err(|e| (false, js_err(e)))?;
        opts.set_headers(&headers);

        let req = web_sys::Request::new_with_str_and_init(url, &opts).map_err(|e| (false, js_err(e)))?;
        let window = web_sys::window().ok_or_else(|| (false, "No browser window".to_owned()))?;
        let resp_val = JsFuture::from(window.fetch_with_request(&req))
            .await
            .map_err(|e| (false, js_err(e)))?;
        let resp: web_sys::Response = resp_val.dyn_into().map_err(|e| (false, js_err(e)))?;
        let status = resp.status();
        let text_val = JsFuture::from(resp.text().map_err(|e| (false, js_err(e)))?)
            .await
            .map_err(|e| (false, js_err(e)))?;
        let text = text_val.as_string().unwrap_or_default();
        if !resp.ok() {
            return Err((status == 401, extract_api_error(&text, status)));
        }
        serde_json::from_str(&text)
            .map_err(|e| (false, format!("Invalid created substance JSON: {e}")))
    }

    fn js_err(v: JsValue) -> String {
        v.as_string()
            .or_else(|| js_sys::JSON::stringify(&v).ok().and_then(|s| s.as_string()))
            .unwrap_or_else(|| "Network request failed".to_owned())
    }
}

pub use imp::CommunityManager;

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
    fn endpoint_url_and_error_extraction() {
        let u = endpoint_url("https://chimsim.polychroms.dev/", "/api/auth/login")
            .expect("valid url");
        assert_eq!(u, "https://chimsim.polychroms.dev/api/auth/login");
        assert!(endpoint_url("ftp://bad.host", "/api/substances").is_err());

        assert_eq!(
            extract_api_error(r#"{"detail":"Daily limit reached (50/50)."}"#, 429),
            "Daily limit reached (50/50)."
        );
        let sess = AuthSession {
            token: "tok".to_owned(),
            username: "chem".to_owned(),
            daily_used: 48,
            daily_limit: 50,
        };
        assert_eq!(sess.daily_remaining(), 2);
    }

    #[test]
    fn wire_reaction_roundtrip_and_catalog_upsert() {
        let before = reactions::all().len();
        let sample = WireReaction {
            id: "urxn_test_bao2_h2so4".to_owned(),
            name: "Barium peroxide + Dilute sulfuric acid".to_owned(),
            category: "DoubleDisplacement".to_owned(),
            reactants: vec![
                ["BaO2".to_owned(), "s".to_owned()],
                ["H2SO4".to_owned(), "aq".to_owned()],
            ],
            products: vec![
                ["BaSO4".to_owned(), "s".to_owned()],
                ["H2O2".to_owned(), "aq".to_owned()],
            ],
            reversible: false,
            conditions: "0 °C, dilute aqueous".to_owned(),
            dh_kj_mol: Some(-95.0),
            observations: "White BaSO4 precipitates leaving H2O2 solution.".to_owned(),
            author: "chem".to_owned(),
        };
        let inp = sample.into_community_input().expect("valid wire reaction");
        reactions::upsert_community(inp);
        assert_eq!(reactions::community_count(), 1);
        assert_eq!(reactions::all().len(), before + 1);
        let found = reactions::by_id("urxn_test_bao2_h2so4").expect("found by id");
        assert!(found.is_community);
        assert_eq!(found.author, "chem");

        reactions::clear_community();
        assert_eq!(reactions::community_count(), 0);
        assert!(reactions::by_id("urxn_test_bao2_h2so4").is_none());
    }
}
