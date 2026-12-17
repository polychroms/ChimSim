#!/usr/bin/env bash
set -euo pipefail

TAG="${1:?tag required (e.g. v0.9.1)}"
VERSION="${2:-${TAG#v}}"
OUT="${3:-notes.md}"

CHANGELOG_SECTION=""
if [ -f CHANGELOG.md ]; then
  CHANGELOG_SECTION="$(awk -v ver="${TAG}" '
    $0 ~ "^## \\[" ver "\\]" { found=1; print; next }
    found && /^## \[/ { exit }
    found { print }
  ' CHANGELOG.md)"
fi

COMMIT_LOG=""
if git rev-parse --git-dir >/dev/null 2>&1; then
  # Match previous git tag or previous "(vX.Y.Z)" release commit so workflow_dispatch releases stay scoped.
  ALL_TAGS="$(git tag --list 'v*' --sort=-v:refname)"
  PREV_REF="$(printf '%s\n' "${ALL_TAGS}" | awk -v cur="${TAG}" '$0 != cur { print; exit }')"
  if [ -z "${PREV_REF}" ] || [ "${PREV_REF}" = "v0.3.2" ]; then
    RECENT_LOGS="$(git log --no-merges --pretty=format:'%H %s' -n 60)"
    PREV_REL="$(printf '%s\n' "${RECENT_LOGS}" | awk -v cur="(${TAG})" 'index($0, "(v") && index($0, cur)==0 { print $1; exit }')"
    [ -n "${PREV_REL}" ] && PREV_REF="${PREV_REL}"
  fi
  if [ -n "${PREV_REF}" ] && git rev-parse -q --verify "${PREV_REF}^{commit}" >/dev/null 2>&1; then
    COMMIT_LOG="$(git log "${PREV_REF}..HEAD" --no-merges --pretty=format:'- `%h` %s' -n 25 || true)"
  else
    COMMIT_LOG="$(git log --no-merges --pretty=format:'- `%h` %s' -n 15 || true)"
  fi
fi

{
  echo "## ChimSim ${TAG}"
  echo ""
  echo "Pure-Rust 2D flat scientific chemistry equation and experiment calculator powered by \`eframe\`/\`egui\`."
  echo ""
  if [ -n "${CHANGELOG_SECTION}" ]; then
    echo "### What's Changed"
    printf '%s\n' "${CHANGELOG_SECTION}" | tail -n +2
    echo ""
  fi
  if [ -n "${COMMIT_LOG}" ]; then
    echo "### Commits"
    printf '%s\n\n' "${COMMIT_LOG}"
  fi
  cat <<EOF
### Highlights
- **Custom Widgets Sidebar (Calculator)**: auto-saved personal widget deck (**Data Tables**, **Lab Notes**, **Quick Reagents** with \`+R\`/\`+P\`, **Checklists**, and **Pinned Reactions**) persisted locally on Desktop and in \`localStorage\` on Web.
- **Exact Checked-Rational Balancer**: molecular, ionic, hydrate, and redox equations with limiting reagent, stoichiometry table, ideal gas law, Hess's law \`ΔH°\` / \`ΔG°\`, and estimated aqueous \`ΔT\` & \`pH\`.
- **10,868 Uniquely Balanced EN/RO Reactions & 1,220+ Built-in Substances (+11,396 PostgreSQL DB)**: compact sortable tables (\`Equation\`, \`Name\`, \`Category\`, \`Conditions\`, \`ΔH°\`), right-side inspector, and authenticated custom reactions/substances (\`50 / 24h\` shared quota via \`https://chimsim.polychroms.dev\`).
- **Interactive Periodic Table & Tools**: 118 elements with 9 heatmap modes, dockable picker, Molar Mass analyzer, Solution Prep, \`C1·V1 = C2·V2\` Dilution, and Empirical/Molecular Formula calculators.
- **Full Localization & Themes**: complete English / Romanian (\`EN\` / \`RO\`) UI + Dark / Light themes.

### Optional Local or Server AI Assistant
- **Desktop (\`-ai\` packages only)**: choose in the AI panel between **Local** (\`ChimSim Qwen2.5-0.5B EN/RO\` \`Q4_K_M\`, ~379 MB from \`physim.polychroms.dev\`, unlimited offline on Vulkan/Metal/NPU with CPU fallback) or **Server (10/day)** (hosted RTX 4060 Ti \`q8_0\`, no weight download, **10 explanations / 24h**). Full **English** and **Romanian** explanations enabled.
- **Web (\`https://chimsim.polychroms.dev\`)**: runs on the hosted GPU server with a PostgreSQL-enforced **5 explanations / 24h** limit.

### Assets (\`-ai\` with GPU-accelerated \`llama.cpp\`, \`-no-ai\` lightweight pure-Rust build)
- **Linux (\`x86_64\` / \`aarch64\`)**:
  - AppImage: \`ChimSim-${TAG}-linux-{x86_64,aarch64}-{ai,no-ai}.AppImage\`
  - Debian / Ubuntu / Mint / Pop!\_OS: \`chimsim_${VERSION}_{amd64,arm64}-{ai,no-ai}.deb\`
  - Fedora / RHEL / openSUSE: \`chimsim-${VERSION}-1.{x86_64,aarch64}-{ai,no-ai}.rpm\`
  - Arch / CachyOS / Manjaro / EndeavourOS: \`chimsim-${VERSION}-1-{x86_64,aarch64}-{ai,no-ai}.pkg.tar.zst\`
  - Generic tarball (with \`install.sh\`): \`ChimSim-${TAG}-linux-{x86_64,aarch64}-{ai,no-ai}.tar.gz\`
- **Windows (\`x86_64\`)**: \`ChimSim-${TAG}-windows-x86_64-{ai,no-ai}-setup.exe\`, \`ChimSim-${TAG}-windows-x86_64-{ai,no-ai}.zip\`
- **macOS**: \`ChimSim-${TAG}-macos-{arm64,x86_64}-{ai,no-ai}.dmg\`
- **Checksums**: \`SHA256SUMS.txt\`

### Notes
- If AppImageLauncher interferes on Linux, run with \`APPIMAGELAUNCHER_DISABLE=1\`.
- macOS builds are ad-hoc signed; after dragging \`ChimSim.app\` to \`/Applications\`, run \`xattr -cr /Applications/ChimSim.app\` if Gatekeeper blocks launch.
EOF
} > "${OUT}"
