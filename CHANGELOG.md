# Changelog

All notable changes to **ChimSim** are documented in this file.

## [v0.9.1] - 2026-12-12
### Fixed
- **Web AI Quota Hint (`src/app.rs`)**: fixed Web (`wasm32`) builds displaying Desktop's `10 explanations / 24h · Switch to Local` hint below the AI panel while the header badge accurately showed `0/5 left (24h)`. Web now consistently shows the hosted GPU `5 explanations / 24h per IP` guidance and directs users to ChimSim Desktop (`-ai`) for unlimited local inference.

## [v0.9.0] - 2026-12-12
### Added
- **Desktop Local / Server AI Selector (`-ai` builds only)**: added a `Local` vs `Server (10/d)` toggle inside the Calculator AI card (`src/llm.rs`, `src/app.rs`) — `-no-ai` packages remain completely free of AI dependencies and UI.
  - **Local**: unlimited offline inference using `chimsim-qwen2.5-0.5b-ro-q4_k_m.gguf` or any custom `.gguf` file on Vulkan / Metal / NPU / CPU.
  - **Server (`10 / 24h`)**: runs directly against `https://chimsim.polychroms.dev/api/ai/desktop/chat` (`chimsim-qwen2.5-0.5b-ro-q8_0.gguf` on RTX 4060 Ti) without downloading local model weights, showing live remaining quota (`N/10 left (24h)`).
- **Web AI Rate Limit (`5 / 24h`)**: enforced a **5 explanations / 24h per IP** quota on Web (`src/llm_wasm.rs`) backed by PostgreSQL without exposing the Local/Server toggle.
- **PostgreSQL `ai_usage` Enforcement (`server/app.py`, `web/docker-entrypoint-ai.sh`, `docker-compose.yml`)**: added `GET /api/ai/quota?scope=web|desktop`, `POST /api/ai/web/chat`, and `POST /api/ai/desktop/chat` with `pg_advisory_xact_lock` concurrency protection, Cloudflare/proxy IP resolution (`CF-Connecting-IP`, `X-Real-IP`, `X-Forwarded-For`), automatic quota refund if upstream inference fails, and clean `HTTP 429` feedback.

## [v0.8.1] - 2026-12-12
### Fixed
- **AI Token Budget**: increased completion limit from `280` to `420` tokens in both desktop (`src/llm.rs`) and web (`src/llm_wasm.rs`) so 4–5 sentence Romanian explanations complete without mid-sentence truncation.

## [v0.8.0] - 2026-12-12
### Added
- **ChimSim Fine-Tuned EN/RO 0.5B Model**: switched desktop downloadable weights to `https://physim.polychroms.dev/webdav/chimsim-qwen2.5-0.5b-ro-q4_k_m.gguf` (~379 MB) and hosted web (`LocalAI` + `chimsim-web` startup pre-warm) to `chimsim-qwen2.5-0.5b-ro-q8_0.gguf` running permanently on GPU.
- **Romanian AI Re-enabled**: removed all `Lang::En`-only UI panel, trigger, and language-toggle guards (`src/app.rs`) and aligned Web Romanian prompts (`src/llm_wasm.rs`) with the fine-tuned template.

## [v0.7.0] - 2026-12-12
### Added
- **Calculator Custom Widgets Sidebar (`src/ui_widgets.rs`)**: replaced the duplicate left Library rail with a customizable, auto-saved widget deck (`widgets_sidebar` in Desktop JSON / `localStorage` on Web).
  - Supports **Data Table** (key / value / unit), **Lab Notes**, **Quick Reagents** (`+R` / `+P` buttons + inline molarity parser), **Checklists** (progress badge + strike-through), and **Pinned Reactions** (`Pin Rxn` snapshot + one-click `Load into Calculator` restoring `T`, `P`, and `Yield`).
  - Vector collapse triangles, `Edit`/`Done` toggle, 6 accent colors, `↑`/`↓` reordering, and full `EN`/`RO` localization.

## [v0.6.0] - 2026-12-11
### Added
- **Compact Sortable Reactions Table (`src/app.rs`)**: redesigned the Reactions tab to match the Library's compact virtualized `28px` row layout with clickable ascending/descending sorting (`Equation`, `Name`, `Category`, `Conditions`, `ΔH°`), `DB (N)` filter, and right-side detail inspector.
- **User-Generated Reaction Presets (`server/app.py`, `src/community.rs`, `src/reactions.rs`, `src/engine.rs`)**: added `user_reactions` PostgreSQL table, exact server-side rational stoichiometry validation (`nullity == 1`), `GET/POST /api/reactions`, dynamic indexed reaction catalog, and `+ New Reaction` modal sharing the authenticated `50 / 24h` quota.

## [v0.5.1] - 2026-12-11
### Changed
- **Default Server URL**: switched native builds from local Tailscale hostname to public HTTPS `https://chimsim.polychroms.dev`.

## [v0.5.0] - 2026-12-11
### Added
- **10,868 Uniquely Balanced EN/RO Reactions (`src/rxn_gen*.rs`)**: expanded the reaction catalog across all 14 reaction categories with inverted reactant match indexing (`src/engine.rs`) and lazy per-row balancing.

## [v0.4.0] - 2026-12-11
### Added
- **Sortable Library Columns (`src/ui_library.rs`)**: clickable ascending/descending/reset column sorting across all 8 Library columns.
- **Account Sign-in & Anti-Flood Quota (`server/app.py`, `src/community.rs`)**: `scrypt` authentication (`/api/auth/*`), `50 / 24h` custom creation cap per account, and `5 / 24h` registration limit per IP.

## [v0.3.3] - 2026-12-11
### Added
- **PostgreSQL Community Substances Backend (`server/`)**: seeded `+11,396` solutions, buffers, hydrates, salts, and compounds with bottom-bar on-demand Desktop sync and automatic Web startup sync.
