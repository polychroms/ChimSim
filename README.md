# <img src="logo.svg" width="40" align="absmiddle" alt="ChimSim logo" /> ChimSim

A pure-Rust 2D flat scientific chemistry equation and experiment calculator powered by `eframe`/`egui` (`v0.9.0`).

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

## Features

- **Custom Widgets Sidebar**: personalize the Calculator's left sidebar with your own auto-saved **Data Tables** (key/value/unit), **Lab Notes**, **Quick Reagents** (`+R`/`+P`), **Checklists**, and **Pinned Reactions** (`Pin Rxn` & `Load into Calculator`), persisted locally on Desktop and in `localStorage` on Web.

- **Exact Equation Balancer**: checked-rational balancer supporting molecular formulas, standard equations, ionic equations, and redox reactions.
- **Two Calculation Modes**: switch seamlessly between **Mix Reactants** and **Custom Equation** workflows.
- **Quantitative Analysis**: limiting reagent detection, full stoichiometry tables, ideal gas law calculations, Hess's law `ΔH°` and `ΔG°`, plus estimated aqueous `ΔT` and `pH`.
- **2D Scientific Plots**: flat 2D stoichiometry bar chart and reaction energy profile.
- **Interactive Periodic Table**: all 118 elements with 9 heatmap modes and a dockable compact element picker.
- **Curated & Generated Reference Data**: 1,220 built-in substances and stock solutions alongside **10,868 uniquely balanced reaction presets** across all 14 reaction categories (full `EN` / `RO`).
- **PostgreSQL Community Library & Custom Reactions**: bottom status bar on desktop downloads **+11,000 extra solutions, buffers, hydrates, salts, and community reactions** on demand (auto-loaded on startup in the Web build); both Library and Reactions tables support compact ascending/descending column sorting, and publishing custom substances or reactions requires account sign-in (shared **50 / 24h** per-account limit).
- **Utility Calculators**:
  - Molar Mass & elemental composition bar
  - Solution Prep
  - `C1·V1 = C2·V2` Dilution
  - Empirical / Molecular Formula
- **Localization & Themes**: full English / Romanian (`EN` / `RO`) toggle and Dark / Light themes.
- **Optional Local / Server AI Assistant (EN / RO)**:
  - **Desktop (`-ai` builds only)**: toggle between **Local** (unlimited offline **ChimSim Qwen2.5-0.5B EN/RO** `Q4_K_M`, ~379 MB from `physim.polychroms.dev` via **Vulkan** / **Metal** / NPU with CPU fallback) or **Server (10 / 24h)** (runs directly on ChimSim's GPU server with no local download).
  - **Web**: uses ChimSim's hosted GPU (`chimsim-qwen2.5-0.5b-ro-q8_0.gguf`) with a PostgreSQL-enforced **5 explanations / 24h** limit.

## Download & Install

Prebuilt packages for **`v0.9.0`** (and checksums) are available on the [GitHub Releases](https://github.com/polychroms/ChimSim/releases/latest) page. Every package ships in two variants: `-ai` (includes GPU-accelerated `llama.cpp`) and `-no-ai` (lightweight pure-Rust calculator without AI tools or Vulkan/C++ runtime dependencies).

| Platform | Architecture | Format | Artifacts (`v0.9.0`) |
| --- | --- | --- | --- |
| Linux (universal) | `x86_64` | AppImage | `ChimSim-v0.9.0-linux-x86_64-{ai,no-ai}.AppImage` |
| Linux (universal) | `aarch64` | AppImage | `ChimSim-v0.9.0-linux-aarch64-{ai,no-ai}.AppImage` |
| Debian / Ubuntu / Mint / Pop!_OS | `x86_64` (`amd64`) | `.deb` | `chimsim_0.9.0_amd64-{ai,no-ai}.deb` |
| Debian / Ubuntu / Mint / Pop!_OS | `aarch64` (`arm64`) | `.deb` | `chimsim_0.9.0_arm64-{ai,no-ai}.deb` |
| Fedora / RHEL / openSUSE | `x86_64` | `.rpm` | `chimsim-0.9.0-1.x86_64-{ai,no-ai}.rpm` |
| Fedora / RHEL / openSUSE | `aarch64` | `.rpm` | `chimsim-0.9.0-1.aarch64-{ai,no-ai}.rpm` |
| Arch / CachyOS / Manjaro / EndeavourOS | `x86_64` | `.pkg.tar.zst` | `chimsim-0.9.0-1-x86_64-{ai,no-ai}.pkg.tar.zst` |
| Arch / CachyOS / Manjaro / EndeavourOS | `aarch64` | `.pkg.tar.zst` | `chimsim-0.9.0-1-aarch64-{ai,no-ai}.pkg.tar.zst` |
| Linux (generic archive) | `x86_64` | `.tar.gz` | `ChimSim-v0.9.0-linux-x86_64-{ai,no-ai}.tar.gz` |
| Linux (generic archive) | `aarch64` | `.tar.gz` | `ChimSim-v0.9.0-linux-aarch64-{ai,no-ai}.tar.gz` |
| Windows | `x86_64` | Installer (`.exe`) | `ChimSim-v0.9.0-windows-x86_64-{ai,no-ai}-setup.exe` |
| Windows | `x86_64` | Portable (`.zip`) | `ChimSim-v0.9.0-windows-x86_64-{ai,no-ai}.zip` |
| macOS (Apple Silicon) | `arm64` | `.dmg` | `ChimSim-v0.9.0-macos-arm64-{ai,no-ai}.dmg` |
| macOS (Intel) | `x86_64` | `.dmg` | `ChimSim-v0.9.0-macos-x86_64-{ai,no-ai}.dmg` |
| All platforms | — | SHA-256 checksums | `SHA256SUMS.txt` |

### Platform Notes

- **Linux `.AppImage`**:
  ```bash
  chmod +x ChimSim-v0.9.0-linux-x86_64-ai.AppImage
  ./ChimSim-v0.9.0-linux-x86_64-ai.AppImage
  ```
  If AppImageLauncher intercepts startup on your system, launch with:
  ```bash
  APPIMAGELAUNCHER_DISABLE=1 ./ChimSim-v0.9.0-linux-x86_64-ai.AppImage
  ```
- **Debian / Ubuntu**: `sudo apt install ./chimsim_0.9.0_amd64-ai.deb`
- **Fedora / RHEL**: `sudo dnf install ./chimsim-0.9.0-1.x86_64-ai.rpm` (openSUSE: `sudo zypper install ./chimsim-0.9.0-1.x86_64-ai.rpm`)
- **Arch Linux**: `sudo pacman -U ./chimsim-0.9.0-1-x86_64-ai.pkg.tar.zst`
- **Linux `.tar.gz`**: extract the archive and run `./install.sh` inside the extracted folder to install into `~/.local`.
- **Windows**: run `ChimSim-v0.9.0-windows-x86_64-ai-setup.exe` to install for all users with Start Menu entries, or extract `ChimSim-v0.9.0-windows-x86_64-ai.zip` and launch `chimsim.exe`.
- **macOS**: open the `.dmg` for your architecture and drag `ChimSim.app` into `Applications`. Because releases are ad-hoc signed rather than Apple-notarized, macOS Gatekeeper may block the first launch; clear the quarantine attribute after copying:
  ```bash
  xattr -cr /Applications/ChimSim.app
  ```
- **Verify Downloads**:
  ```bash
  sha256sum -c SHA256SUMS.txt --ignore-missing
  ```

## Build from Source

Requires a current stable Rust toolchain (`rustup`).

On Debian/Ubuntu Linux, install the native windowing and graphics development headers first:

```bash
sudo apt-get update && sudo apt-get install -y --no-install-recommends \
  pkg-config cmake g++ libclang-dev libvulkan-dev glslc spirv-headers \
  libx11-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libgl1-mesa-dev libwayland-dev \
  libfontconfig1-dev
```

Clone and run or test:

```bash
git clone https://github.com/polychroms/ChimSim.git
cd ChimSim
cargo run --release
```

Run the test suite across all targets:

```bash
cargo test --all-targets
```

## Web / Container (GHCR)

A WebAssembly build of the same `egui` app (served via `nginx:1.27-alpine`, multi-arch `linux/amd64` and `linux/arm64`) is published to GitHub Container Registry:

```bash
docker run -d --name chimsim --restart unless-stopped -p 8091:80 ghcr.io/polychroms/chimsim:latest
```

Then open `http://localhost:8091`. To enable AI reaction descriptions in the web app backed by a local OpenAI-compatible GPU server (e.g. LocalAI or Ollama), pass `AI_UPSTREAM` and `AI_MODEL`:

```bash
docker run -d --name chimsim-web --restart unless-stopped \
  --network localai_default -p 8091:80 \
  -e AI_UPSTREAM=http://localai:8080 \
  -e AI_MODEL=chimsim-qwen2.5-0.5b-ro-q8_0.gguf \
  ghcr.io/polychroms/chimsim:latest
```

To deploy the full stack with the **PostgreSQL** community library (`+11,000` seeded solutions & substances plus user-created entries via [`server/`](server/app.py)), run Docker Compose:

```bash
docker compose up -d --build
```

Desktop builds default to `https://chimsim.polychroms.dev` and can point to any self-hosted server URL from the bottom bar (`DB`) or via `CHIMSIM_SERVER_URL`.

## License

ChimSim is released under the [MIT License](LICENSE). The optional **Qwen2.5-0.5B-Instruct** model downloaded at runtime is distributed separately under the Apache-2.0 License, and `assets/noto-chem.ttf` is a subset of Noto Sans licensed under the SIL Open Font License 1.1.
