<div align="center">

<img src="docs/images/banner.png" alt="LineageAtlas — Interactive Family Trees of World History" width="100%" />

<br />

# LineageAtlas

**Explore the royal dynasties, empires, and mythological pantheons of world history — natively in Rust & GPUI with Windows 11 Mica.**

[![Release v1.0.0](https://img.shields.io/github/v/release/arianuri/LineageAtlas?style=flat-square&color=0078D4&label=release)](https://github.com/arianuri/LineageAtlas/releases/latest)
[![Website](https://img.shields.io/badge/website-arianuri.github.io-0078D4?style=flat-square&logo=githubpages&logoColor=white)](https://arianuri.github.io/LineageAtlas/)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20(x64)-0078D4?style=flat-square&logo=windows11&logoColor=white)](https://github.com/arianuri/LineageAtlas/releases/latest)
[![Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI%200.3-DE5C28?style=flat-square&logo=rust&logoColor=white)](https://github.com/zed-industries/gpui)
[![Data](https://img.shields.io/badge/live%20data-Wikidata%20SPARQL-339966?style=flat-square&logo=wikidata&logoColor=white)](https://www.wikidata.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)

[**Visit Website**](https://arianuri.github.io/LineageAtlas/) · [**Download Installer (.exe)**](https://github.com/arianuri/LineageAtlas/releases/latest) · [**Portable Edition**](https://github.com/arianuri/LineageAtlas/releases/latest) · [**Screenshots**](#-screenshots) · [**Build from Source**](#-building-from-source)

</div>

---

## ✨ Overview

**LineageAtlas** is a fast, native Windows desktop atlas for exploring **famous family trees in world history**. Built with **Rust** and **Zed Industries' standalone [GPUI](https://github.com/zed-industries/gpui)** (`DirectX 11` + `DirectWrite`), it uses genuine **Windows 11 DWM Mica**, `Segoe Fluent Icons`, `Segoe UI Variable`, and per-monitor DPI scaling for a calm, native desktop experience.

Browse **15 curated dynasties & pantheons (244 figures, 10 cross-house bridges)** completely offline — or use the built-in **Discover** page to query **Wikidata** live and install new royal houses and noble lineages with a single click.

---

## 📸 Screenshots

| Home — Dark Mica (125% Display Scale) | Interactive Family Tree — Mughal Empire |
| :---: | :---: |
| ![LineageAtlas Home Dark Mica](docs/images/home-dark.png) | ![Mughal Empire Family Tree](docs/images/tree-mughal-dark.png) |

| Live Internet Discovery — Wikidata | Connected World & Cross-House Path Finder |
| :---: | :---: |
| ![Discover Lineages Live from Wikidata](docs/images/discover-wikidata.png) | ![Connected World and Relationship Path Finder](docs/images/connected-world.png) |

| Home — Light Mica | House of Tudor — Light Mica |
| :---: | :---: |
| ![LineageAtlas Home Light Mica](docs/images/home-light.png) | ![House of Tudor Light Mica](docs/images/tree-tudor-light.png) |

---

## 🚀 Key Features

- **Native Windows 11 Fluent Mica UI** — True `DWMWA_SYSTEMBACKDROP_TYPE` Mica translucency, borderless draggable titlebar (`HTCAPTION`) with Windows 11 Snap Layouts support, `Segoe Fluent Icons`, dark & light modes, and automatic per-monitor DPI scaling (`100%`–`200%`).
- **Live Internet Discovery (Wikidata)** — Browse famous world dynasties ranked by Wikipedia sitelinks, filter by region (`Europe`, `Asia`, `Middle East`, `Ancient`, `Africa`, `Americas`), search any house by keyword, detect locally installed dynasties automatically, and click **Install tree** to generate and save a full family tree with zero API key.
- **Smooth GPU Family Tree Canvas** — Hardware-accelerated pan & cursor-anchored wheel zoom, momentum coasting, viewport-culled pure-quad orthogonal connectors, double-click fit/center, and a clickable minimap.
- **Connected World Mode** — View all dynasties side by side linked by **10 curated cross-house historical bridges** (marriages, dynastic descents, and crown successions).
- **BFS Relationship Path Finder** — Find the shortest kinship connection between any two figures, including multi-house paths (e.g., *Queen Victoria → Princess Alice → Alexandra Feodorovna → Nicholas II*).
- **Chronological Y-Axis & Timeline Scrubber** — Switch between hierarchical tree layout and BCE/CE chronological era bands. Scrub through history or hit Play (`1×` / `3×` / `8×`) to see who was alive and reigning in any year.
- **Biographical Dossier Drawer** — Click any figure to inspect their biography, dates, reign, key historical events, quotes, royal seat, legacy, and clickable family links that smoothly fly the camera.
- **Instant Spotlight Search (`Ctrl+K`)** — Ranked fuzzy search across all people, dynasties, epithets, titles, and events.
- **Export to SVG & High-Res PNG** — Save crisp vector SVGs or rasterized PNGs (`1×` / `2×` / `3×`) via `resvg`.
- **Add Custom Dynasties (`Ctrl+N`)** — Generate live from Wikidata or start from an offline editable starter template saved to `%AppData%\LineageAtlas\CustomDynasties\*.json`.

---

## 🏛️ Curated Dynasties & Pantheons

All 15 embedded lineages work 100% offline:

| Region / Group | Dynasties & Pantheons |
| :--- | :--- |
| **Europe** | House of Habsburg (27) · House of Tudor (17) · House of Bourbon (18) · House of Romanov (18) · British Monarchy (19) |
| **Asia** | Mughal Empire (15) · Ming Dynasty (15) · Tokugawa Shogunate (13) |
| **Ancient** | Julio-Claudian Dynasty (16) · Ptolemaic Dynasty (13) · Achaemenid Empire (10) |
| **Power & Empires** | House of Medici (15) · House of Osman / Ottoman (13) |
| **Mythology** | Greek Olympians (20) · Norse Aesir & Vanir (15) |

Plus **unlimited custom lineages** discovered live from Wikidata or created offline.

---

## 📥 Installation (Windows 11 x64)

Download from the [**latest GitHub Release**](https://github.com/arianuri/LineageAtlas/releases/latest):

1. **Recommended:** Run **`LineageAtlas-Setup-1.0.0.exe`** (7.1 MB)
   - Installs per-user to `%LocalAppData%\Programs\LineageAtlas` (no administrator prompt required)
   - Adds Start Menu shortcut, optional Desktop icon, and clean uninstaller
2. **Portable:** Run **`LineageAtlas-Portable-1.0.0.exe`** (20.1 MB) directly with no installation

> **Note:** On first launch, Windows SmartScreen may show *"Unknown publisher"* because the installer is not EV code-signed. Click **More info → Run anyway**.

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+K` | Open Spotlight Search |
| `Ctrl+N` | Add / Generate New Dynasty |
| `F` | Fit entire tree to view |
| `T` | Toggle Timeline scrubber |
| `Space` | Play / pause Timeline (or Fit view) |
| `+` / `-` | Zoom in / out |
| `Arrow Keys` | Pan canvas |
| `Esc` | Close modal / clear active path |

---

## 🏗️ Project Structure

```text
LineageAtlas/
├── assets/
│   ├── data/
│   │   ├── houses/                 # 15 curated dynasty JSON files (embedded via include_str!)
│   │   └── cross_house_bridges.json
│   └── lineage-atlas.ico           # Windows application icon
├── docs/images/                    # Banner graphic & verified app screenshots
├── installer/
│   └── LineageAtlas.iss            # Inno Setup 6 installer script
└── src/
    ├── main.rs                     # Entry point, DPI-aware window sizing, Mica backdrop, tests
    ├── core/                       # Pure Rust engine (zero UI dependencies)
    │   ├── models.rs               # Data structures & indexed AtlasDataset
    │   ├── loader.rs               # Embedded + custom JSON loader & validator
    │   ├── layout.rs               # Hierarchical barycenter, chronological Y-axis & world packing
    │   ├── pathfinder.rs           # BFS shortest path & kinship title engine
    │   ├── timeline.rs             # BCE/CE presence evaluation
    │   ├── search.rs               # Ranked fuzzy search
    │   ├── generator.rs            # Live Wikidata discovery (SPARQL + wbsearchentities)
    │   ├── svg_export.rs           # SVG generator & resvg PNG rasterizer
    │   └── visual_profiles.rs      # Cultural metadata & auto-detection for generated houses
    └── ui/
        ├── app_shell.rs            # GPUI shell, Mica pages, canvas renderer, modals
        └── theme.rs                # Dark & Light Windows 11 Mica palettes
```

---

## 🛠️ Building from Source

### Prerequisites
- [Rust](https://rustup.rs/) (stable MSVC toolchain, edition 2024)
- Visual Studio 2022 Build Tools with **Desktop development with C++** and Windows 11 SDK
- CMake
- *(Optional)* [Inno Setup 6](https://jrsoftware.org/isinfo.php) to compile the `.exe` installer

### Build & Test

```powershell
# Run unit tests (data integrity, zero-overlap layouts, pathfinding, BCE/CE timeline, SVG/PNG export)
cargo test --release

# Build optimized native executable
cargo build --release

# Package Windows installer (outputs dist/LineageAtlas-Setup-1.0.0.exe)
iscc installer\LineageAtlas.iss
```

### Optional Launch Flags

```powershell
lineage-atlas.exe --discover                    # Open directly on Discover
lineage-atlas.exe --dynasty mughal --theme light # Open Mughal Empire in Light mode
lineage-atlas.exe --world --path                # Open Connected World with Path Finder demo
lineage-atlas.exe --dynasty julio-claudian --chrono
```

---

## 🤝 Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on adding curated dynasties or submitting pull requests.

## 📄 License

Released under the [MIT License](LICENSE). Built with [GPUI](https://github.com/zed-industries/gpui) and live open data from [Wikidata](https://www.wikidata.org/).
