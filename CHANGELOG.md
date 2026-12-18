# Changelog

All notable changes to **ChimSim** are documented in this file.

## [v0.12.0] - 2026-12-18
### Added
- **PDF Ink-Saving Mode (`src/report_pdf.rs`, `src/app.rs`)**: added a dedicated eco-print mode across Standard and Advanced PDF export options (`ReportOptions::ink_saving`) and an **Ink Saver (Eco)** preset.
  - Replaces solid dark table/card headers (`thead`), tinted callout/card panels (`panel`, `eq_bg`, `green_bg`, `amber_bg`), and zebra row shading with crisp paper-white interiors and clean border/rule outlines (`draw_table_header_bg`, `draw_zebra_row_bg`).
  - Converts the ChimSim vector masthead emblem, stoichiometry bar charts, and elemental stacked bars to hollow white-fill outlined vectors with dark header/label ink (`thead_fg`), uses lighter hairline rules (`0.78x`), and lowers body text density to readable eco-charcoal (`#333333`) to minimize printer ink/toner consumption.
  - Exposed in Standard Mode (`Ink-saving mode`), Advanced Mode presets (`Ink Saver (Eco)`), and searchable Group 1 option `57 / 57` (EN & RO).

## [v0.11.2] - 2026-12-17
### Fixed
- **PDF Modal Window Overflow in Advanced Mode (`src/app.rs`)**: fixed the `Print-Ready Chemistry Report (PDF)` window stretching edge-to-edge across the entire screen and clipping left controls when selecting `Everything (Max Detail)` or scrolling options. Fixed by bounding the modal width strictly (`500 px` Standard / `620 px` Advanced clamped to `screen_rect()`), constraining `ScrollArea` / `TextEdit` widths explicitly, using `horizontal_wrapped` for step selectors, and adding `.constrain_to(screen.shrink(12.0))`.

## [v0.11.1] - 2026-12-17
### Fixed
- **Active PDF Preset Highlight (`src/app.rs`, `src/report_pdf.rs`)**: fixed the `Everything (Max Detail)` button staying permanently highlighted even after choosing `Standard`, `B&W Laser Crisp`, or `Minimal (1 pg)`; active highlighting now dynamically tracks the selected preset profile via `ReportOptions::same_profile`.
- **Advanced Options Counter**: corrected the footer total count to `56` (`Showing X / 56 precision options`).

## [v0.11.0] - 2026-12-17
### Added
- **Higher-Contrast Print Palette & Searchable Advanced PDF Report Mode (`src/report_pdf.rs`, `src/app.rs`)**:
  - **Higher Print Contrast**: upgraded default PDF inks (`#000000` black body ink, crisp charcoal secondary ink, darker visible rules/borders, deeper `#101A2A` headers, richer chart colors with bar outlines), plus an **Ultra-High Contrast Monochrome / B&W Laser** mode and **Full Table Grid Borders** toggle.
  - **Advanced Mode with Live Search Bar (`49` precision options)**: added a **Standard | Advanced (Search & Fine Control)** switcher, real-time bilingual **EN / RO option search bar**, instant presets (**Standard**, **Everything / Max Detail**, **B&W Laser Crisp**, **Minimal 1-page**), live page estimate badge, and a configurable **1–100 Page Hard Cap** (`MAX_REPORT_PAGES = 100`).
  - **Granular Analytical & Reference Sections (up to 100 pages per single experiment)**:
    - *Equation & Audits*: species full names, LHS/RHS ionic charge verification, molar equivalence ratio matrix (`mol col / mol row`).
    - *Thermodynamics & Phase Chemistry*: heat unit conversions (`kJ`, `J`, `kcal`, `Wh`, `BTU`), equilibrium `K_eq` note, theoretical-vs-actual yield diff, element-by-element Atom & Mass Conservation audit, ideal gas breakdown (`V(T,P)`, `V_STP`, partial pressure `kPa`, mole fraction, density `g/L`), aqueous molarity speciation.
    - *Parametric Multi-Page Sensitivity Sweeps*: configurable `10–500`-step tables for **Yield Sensitivity (`1%–100%`)**, **Isobaric Temperature (`0–250 °C` with `ΔG(T)`)**, **Isothermal Pressure (`0.25–10 atm`)**, **Equivalence / Titration Curve (`0.1x–2.0x` via engine recalculation)**, and **Batch Scale-Up (`0.1x–100x`)**.
    - *Visual & Reference Dossiers*: dual mol + g stoichiometry charts, elemental mass % stacked composition diagram, yield curve plot, per-species elemental % breakdown, full **IUPAC Element Dossiers**, deep **Substance Reference Sheets**, per-reagent **SDS Safety Cards**, up to **1,500 Related Catalog Reactions**, individual Lab Widget toggles, and instructor verification/signature block.

## [v0.10.0] - 2026-12-17
### Added
- **Print-Ready Chemistry Reports (PDF) — Desktop & Web (`src/report_pdf.rs`, `src/app.rs`)**: added a pure-Rust A4 PDF 1.4 report generator compiled across Linux, Windows, macOS (`-ai` & `-no-ai`), and WebAssembly (`wasm32`) with zero extra external dependencies.
  - **One-click `PDF Report` / `Raport PDF` button** beside `AI Explain` & `Copy` in the Calculator equation card (Shift+click for instant export, or click to configure Title, Author/Lab, Filename, sections, and optional conclusions).
  - **Publication-grade A4 print layout**: crisp white-paper typography, vector ChimSim emblem, true lowered subscripts & raised ionic charges (`CaCO₃`, `Fe³⁺`), vector reaction arrows (`→` / `⇌`), KPI energetics strip (`ΔH°`, `ΔG°`, `ΔS°`, `q`, `V_gas`, `ΔT`, `pH`), full stoichiometry & mass-conservation balance table, side-by-side vector **Stoichiometry Bar Chart** + cubic Bézier **Reaction Energy Coordinate** diagram, auto-populated **Reagent Properties & Hazard Summary**, optional **AI Explanation**, and **Lab Widgets** summary with automatic multi-page pagination (`Page X / N`).
  - **Seamless Export**: Desktop saves automatically to `~/Downloads` (configurable) and can auto-open in the system PDF viewer; Web triggers an instant browser Blob download (`application/pdf`). Full `EN` / `RO` localization.
- **Website Homepage & `/app` Route (`web/index.html`, `web/app.html`, `nginx.conf`)**: added a dark scientific homepage at `/` with direct links to GitHub, Desktop Releases, and the WebApp at `/app` (with root-relative `/api/...` endpoints in `src/llm_wasm.rs` and `src/community.rs`).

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
