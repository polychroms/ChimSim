# <img src="logo.svg" width="40" align="absmiddle" alt="ChimSim logo" /> ChimSim

A pure-Rust 2D flat scientific chemistry equation and experiment calculator powered by `eframe`/`egui` (`v0.3.0`).

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

## Features

- **Exact Equation Balancer**: checked-rational balancer supporting molecular formulas, standard equations, ionic equations, and redox reactions.
- **Two Calculation Modes**: switch seamlessly between **Mix Reactants** and **Custom Equation** workflows.
- **Quantitative Analysis**: limiting reagent detection, full stoichiometry tables, ideal gas law calculations, Hess's law `ΔH°` and `ΔG°`, plus estimated aqueous `ΔT` and `pH`.
- **2D Scientific Plots**: flat 2D stoichiometry bar chart and reaction energy profile.
- **Interactive Periodic Table**: all 118 elements with 9 heatmap modes and a dockable compact element picker.
- **Curated Reference Data**: 1,220 substances and stock solutions alongside 330 uniquely balanced curated reactions.
- **Utility Calculators**:
  - Molar Mass & elemental composition bar
  - Solution Prep
  - `C1·V1 = C2·V2` Dilution
  - Empirical / Molecular Formula
- **Localization & Themes**: full English / Romanian (`EN` / `RO`) toggle and Dark / Light themes.
- **Optional Local AI Assistant**: runs **Qwen2.5-0.5B-Instruct** (`Q4_K_M`, ~469 MB, Apache-2.0) in-process — downloaded on demand from Hugging Face and cached locally with no Python or Ollama required. Also supports loading custom offline `.gguf` models.

## Download & Install

Prebuilt packages for **`v0.3.0`** (and checksums) are available on the [GitHub Releases](https://github.com/polychroms/ChimSim/releases/latest) page.

| Platform | Architecture | Format | Artifact (`v0.3.0`) |
| --- | --- | --- | --- |
| Linux (universal) | `x86_64` | AppImage | `ChimSim-v0.3.0-linux-x86_64.AppImage` |
| Linux (universal) | `aarch64` | AppImage | `ChimSim-v0.3.0-linux-aarch64.AppImage` |
| Debian / Ubuntu / Mint / Pop!_OS | `x86_64` (`amd64`) | `.deb` | `chimsim_0.3.0_amd64.deb` |
| Debian / Ubuntu / Mint / Pop!_OS | `aarch64` (`arm64`) | `.deb` | `chimsim_0.3.0_arm64.deb` |
| Fedora / RHEL / openSUSE | `x86_64` | `.rpm` | `chimsim-0.3.0-1.x86_64.rpm` |
| Fedora / RHEL / openSUSE | `aarch64` | `.rpm` | `chimsim-0.3.0-1.aarch64.rpm` |
| Arch / CachyOS / Manjaro / EndeavourOS | `x86_64` | `.pkg.tar.zst` | `chimsim-0.3.0-1-x86_64.pkg.tar.zst` |
| Arch / CachyOS / Manjaro / EndeavourOS | `aarch64` | `.pkg.tar.zst` | `chimsim-0.3.0-1-aarch64.pkg.tar.zst` |
| Linux (generic archive) | `x86_64` | `.tar.gz` | `ChimSim-v0.3.0-linux-x86_64.tar.gz` |
| Linux (generic archive) | `aarch64` | `.tar.gz` | `ChimSim-v0.3.0-linux-aarch64.tar.gz` |
| Windows | `x86_64` | Installer (`.exe`) | `ChimSim-v0.3.0-windows-x86_64-setup.exe` |
| Windows | `x86_64` | Portable (`.zip`) | `ChimSim-v0.3.0-windows-x86_64.zip` |
| macOS (Apple Silicon) | `arm64` | `.dmg` | `ChimSim-v0.3.0-macos-arm64.dmg` |
| macOS (Intel) | `x86_64` | `.dmg` | `ChimSim-v0.3.0-macos-x86_64.dmg` |
| All platforms | — | SHA-256 checksums | `SHA256SUMS.txt` |

### Platform Notes

- **Linux `.AppImage`**:
  ```bash
  chmod +x ChimSim-v0.3.0-linux-x86_64.AppImage
  ./ChimSim-v0.3.0-linux-x86_64.AppImage
  ```
  If AppImageLauncher intercepts startup on your system, launch with:
  ```bash
  APPIMAGELAUNCHER_DISABLE=1 ./ChimSim-v0.3.0-linux-x86_64.AppImage
  ```
- **Debian / Ubuntu**: `sudo apt install ./chimsim_0.3.0_amd64.deb`
- **Fedora / RHEL**: `sudo dnf install ./chimsim-0.3.0-1.x86_64.rpm` (openSUSE: `sudo zypper install ./chimsim-0.3.0-1.x86_64.rpm`)
- **Arch Linux**: `sudo pacman -U ./chimsim-0.3.0-1-x86_64.pkg.tar.zst`
- **Linux `.tar.gz`**: extract the archive and run `./install.sh` inside the extracted folder to install into `~/.local`.
- **Windows**: run `ChimSim-v0.3.0-windows-x86_64-setup.exe` to install for all users with Start Menu entries, or extract `ChimSim-v0.3.0-windows-x86_64.zip` and launch `chimsim.exe`.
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
  pkg-config libx11-dev libxcb-render0-dev libxcb-shape0-dev \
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
  -e AI_MODEL=qwen2.5-0.5b-instruct-q4_k_m.gguf \
  ghcr.io/polychroms/chimsim:latest
```

## License

ChimSim is released under the [MIT License](LICENSE). The optional **Qwen2.5-0.5B-Instruct** model downloaded at runtime is distributed separately under the Apache-2.0 License, and `assets/noto-chem.ttf` is a subset of Noto Sans licensed under the SIL Open Font License 1.1.
