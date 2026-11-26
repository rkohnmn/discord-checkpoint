<div align="center">

<img src="assets/icons/personas/persona-broadcast-director.svg" alt="Discord Checkpoint Emblem" width="84" height="84" />

# Discord Data Summarizer VCV2 — Discord Checkpoint

**Turn multi-gigabyte Discord Data Packages into an interactive 8-chapter recap, sortable activity workbench, and shareable 1080×1350 PNG poster — running 100% locally in Rust or directly in your browser.**

[![Rust Edition](https://img.shields.io/badge/Rust-2021_Edition-orange?style=flat-square&logo=rust)](Cargo.toml)
[![Live Demo](https://img.shields.io/badge/Live_Demo-GitHub_Pages-5865F2?style=flat-square&logo=githubpages&logoColor=white)](https://rkohnmn.github.io/discord-checkpoint/)
[![HTML App](https://img.shields.io/badge/HTML_App-Zero_Dependencies-5865F2?style=flat-square&logo=discord&logoColor=white)](index.html)
[![Privacy](https://img.shields.io/badge/Privacy-100%25_Offline_%26_Local-23A55A?style=flat-square)](#privacy--anonymization)
[![Themes](https://img.shields.io/badge/Themes-Dark_%7C_Onyx_%7C_Nitro-959EFF?style=flat-square)](#visual-showcase)
[![Playwright](https://img.shields.io/badge/Screenshots-Playwright_%402x_HiDPI-2EAD33?style=flat-square&logo=playwright&logoColor=white)](#development--verification)
[![License: MIT](https://img.shields.io/badge/License-MIT-F0B232?style=flat-square)](LICENSE)

[Live Web App](https://rkohnmn.github.io/discord-checkpoint/) · [Quick Start](#quick-start) · [Visual Showcase](#visual-showcase) · [Story Chapters & Archetypes](#8-chapter-story-deck--archetypes) · [Rust Architecture](#architecture--telemetry-pipeline) · [Repository Map](#repository-structure) · [Verification](#development--verification)

<br />

<img src="assets/screenshots/hero-story-era.png" alt="Discord Checkpoint — Chapter 01 Your Discord Era in Dark Theme" width="100%" />

<sub><em>Sample Recap View — Chapter 01 (Your Discord Era) running cleanly in a standalone browser shell with true-zero SVG year bars, Story Deck navigation, and contextual Checkpoint Bot highlights.</em></sub>

</div>

---

## Why This Project Exists

Discord's official **Data Package** contains years of voice call durations, screen-share bitrates, stream viewing sessions, and message metadata inside multi-gigabyte `Activity/analytics/events-*.json` NDJSON logs filled with raw Snowflake IDs.

**Discord Data Summarizer VCV2** turns that raw export into a private, visual year-in-review through two tightly synced paths:

| Mode | Best For | Requirements | Output |
| :--- | :--- | :--- | :--- |
| **Zero-Install Browser App** ([`index.html`](index.html) / [`discord_wrapped.html`](discord_wrapped.html)) | Quick recaps, standard packages, experimenting with the built-in sample archive | Any modern desktop or mobile browser | Interactive Story Deck, Activity Explorer, JSON export, & **1080×1350 PNG Poster** |
| **Streaming Rust CLI** ([`src/main.rs`](src/main.rs)) | Massive multi-gigabyte `events-*.json` archives | Rust toolchain (`cargo`) | ANSI terminal report, [`discord_wrapped_data.json`](src/exporter.rs), & pre-loaded `my_discord_wrapped.html` |

---

## Visual Showcase

Every screenshot below was captured directly against the live app using **headless Chromium via Playwright (`device_scale_factor=2`)**.

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="assets/screenshots/chapter-top-hangouts-sprint.png">
        <img src="assets/screenshots/chapter-top-hangouts-sprint.png" alt="Top Hangouts Yearly Race SVG line chart with edge-aware hover tooltip" width="100%" />
      </a>
      <p align="center">
        <strong>Top Hangouts — Yearly Race &amp; Smart Hover Tooltips</strong><br />
        <sub>Multi-series spline chart with de-collided end-of-line labels, distinct markers, and edge-aware left/right tooltip flipping.</sub>
      </p>
    </td>
    <td width="50%" valign="top">
      <a href="assets/screenshots/chapter-persona-nitro.png">
        <img src="assets/screenshots/chapter-persona-nitro.png" alt="Checkpoint Persona card in Nitro theme with spectrum gauges" width="100%" />
      </a>
      <p align="center">
        <strong>Checkpoint Persona — Nitro Theme</strong><br />
        <sub>Dynamic archetype classification derived from voice, realm, Go-Live host/viewer, and media-to-text ratios.</sub>
      </p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="assets/screenshots/chapter-share-poster.png">
        <img src="assets/screenshots/chapter-share-poster.png" alt="Share Poster Studio generating a 1080x1350 Retina PNG card in Onyx theme" width="100%" />
      </a>
      <p align="center">
        <strong>Share Poster Studio (1080×1350 PNG) — Onyx Theme</strong><br />
        <sub>Live HiDPI <code>&lt;canvas&gt;</code> generator with custom handle, 3 card palettes, and auto-fitted typography for single-year or lifetime sharing.</sub>
      </p>
    </td>
    <td width="50%" valign="top">
      <a href="assets/screenshots/activity-explorer.png">
        <img src="assets/screenshots/activity-explorer.png" alt="Activity Explorer workbench with leaderboard bars, realm splits, and YoY small multiples" width="100%" />
      </a>
      <p align="center">
        <strong>Activity Explorer — Full Telemetry Workbench</strong><br />
        <sub>Searchable channel leaderboard, realm distribution bars, mic presence breakdown, YoY SVG small multiples, and sortable full ledger.</sub>
      </p>
    </td>
  </tr>
</table>

<table>
  <tr>
    <td width="70%" valign="top">
      <a href="assets/screenshots/import-data-modal.png">
        <img src="assets/screenshots/import-data-modal.png" alt="Local import modal with folder picker, JSON loader, and CLI text parser" width="100%" />
      </a>
      <p align="center">
        <strong>3-Way Local Import Modal — Zero Uploads</strong><br />
        <sub>Drop your unzipped Discord Data Package folder, import <code>discord_wrapped_data.json</code>, or paste terminal output from the Rust/legacy C# CLI.</sub>
      </p>
    </td>
    <td width="30%" align="center" valign="top">
      <a href="assets/screenshots/mobile-responsive.png">
        <img src="assets/screenshots/mobile-responsive.png" alt="Mobile responsive view at 390px width with compact header and collapsible options" width="180" />
      </a>
      <p align="center">
        <strong>Responsive Mobile Layout (390px)</strong><br />
        <sub>Two-row compact header with collapsible Options drawer, chapter pills, and stacked KPI/ledger cards.</sub>
      </p>
    </td>
  </tr>
</table>

---

## 8-Chapter Story Deck & Archetypes

Both `index.html` and `discord_wrapped.html` guide you through an interactive **8-chapter presentation** (`ArrowLeft` / `ArrowRight` / `Space`, optional **Auto-Play**, and year-by-year filtering via the top selector or clickable chart bars):

| # | Slug | Title | What It Explores |
| :-: | :--- | :--- | :--- |
| `01` | `#your-discord-era` | **Your Discord Era** | Lifetime or scoped voice hours, messages sent, real-world time comparisons, and clickable yearly voice bars |
| `02` | `#voice-lounge` | **The Voice Lounge** | Connected call count, average call length, and active speaking vs. muted vs. deafened mic breakdown |
| `03` | `#top-hangouts` | **Top Hangouts** | Ranked top servers, Group DMs, and DMs across voice hours, messages, and multi-year sprint curves |
| `04` | `#realm-split` | **The Realm Split** | Share of voice, messages, and Go-Live hours across Servers, Group DMs, and Direct Messages |
| `05` | `#go-live-studio` | **Go-Live Studio** | Streams hosted, average FPS, derived stream bitrate (Mbps), data transferred, and streams watched |
| `06` | `#chat-cadence` | **Chat Cadence** | Word counts, average words/message, attachments, embeds, and interactive spoiler-tag previews |
| `07` | `#checkpoint-persona` | **Checkpoint Persona** | Behavioral classification across 6 archetypes with 4 midpoint spectrum gauges & trait previewing |
| `08` | `#share-poster` | **Share Poster Studio** | Custom `@handle`, 3 card palettes (`Blurple Slate`, `Discord Ash`, `Voice Emerald`), PNG & text recap export |

### The 6 Behavioral Archetype Crests

<div align="center">
<table>
  <tr>
    <td align="center" width="16.6%">
      <img src="assets/icons/personas/persona-broadcast-director.svg" alt="Broadcast Director" width="56" height="56" /><br />
      <sub><strong>Broadcast Director</strong><br /><code>VDBM</code></sub>
    </td>
    <td align="center" width="16.6%">
      <img src="assets/icons/personas/persona-voice-anchor.svg" alt="Voice Anchor" width="56" height="56" /><br />
      <sub><strong>Voice Anchor</strong><br /><code>VDBP</code></sub>
    </td>
    <td align="center" width="16.6%">
      <img src="assets/icons/personas/persona-group-copilot.svg" alt="Group Co-Pilot" width="56" height="56" /><br />
      <sub><strong>Group Co-Pilot</strong><br /><code>VDWM</code></sub>
    </td>
    <td align="center" width="16.6%">
      <img src="assets/icons/personas/persona-stage-commander.svg" alt="Stage Commander" width="56" height="56" /><br />
      <sub><strong>Stage Commander</strong><br /><code>VSBM</code></sub>
    </td>
    <td align="center" width="16.6%">
      <img src="assets/icons/personas/persona-vault-curator.svg" alt="Vault Curator" width="56" height="56" /><br />
      <sub><strong>Vault Curator</strong><br /><code>TDBM</code></sub>
    </td>
    <td align="center" width="16.6%">
      <img src="assets/icons/personas/persona-chronicle-architect.svg" alt="Chronicle Architect" width="56" height="56" /><br />
      <sub><strong>Chronicle Architect</strong><br /><code>TSBM</code></sub>
    </td>
  </tr>
</table>
</div>

---

## Quick Start

### Option A — Instant Browser Mode (Zero Compilation)

1. Open the **[live GitHub Pages app](https://rkohnmn.github.io/discord-checkpoint/)** (100% client-side — nothing leaves your browser), or open [`index.html`](index.html) / [`discord_wrapped.html`](discord_wrapped.html) locally in Chrome, Edge, Firefox, or Safari.
2. Explore the built-in multi-year sample archive immediately, or click **Load Your Data** (`Drop Discord Folder →`) to analyze your own archive cleanly offline via any of three tabs:
   - **Discord Folder (Easiest)**: Select or drag-and-drop your unzipped Discord package folder (reads `Activity/analytics/events-*.json`, `messages/index.json`, and `Servers/index.json`).
   - **Upload Wrapped JSON**: Load a `discord_wrapped_data.json` generated by the Rust CLI.
   - **Paste CLI Text Log**: Paste raw console output from the Rust CLI or legacy C# tool.

<details>
<summary><strong>How to request your Discord Data Package</strong></summary>

1. Open **Discord** and go to **User Settings → Privacy & Safety**.
2. Scroll to **Request all of my Data** and click **Request Data** (Discord typically emails a download link within a few days).
3. Download and extract the `.zip` archive — look for the folder containing `messages/index.json`, `Servers/index.json`, and `Activity/analytics/events-*.json`.

</details>

### Option B — Streaming Rust CLI (`cargo run`)

For multi-gigabyte `events-*.json` files, run the native release binary directly:

```bash
# Analyze an unzipped Discord Data Package
cargo run --release -- "/path/to/unzipped/discord_package"

# Or launch interactively without arguments to enter the path at the prompt
cargo run --release
```

#### CLI Flags (`src/main.rs`)

| Flag | Alias | Effect |
| :--- | :---: | :--- |
| `--anonymize` | `-a` | Masks personal guild/channel names & Snowflake IDs (`do_anonymize_guids = true`) |
| `--cutoff-year <YYYY>` | — | Ignores telemetry events whose timestamp year is strictly prior to `<YYYY>` |

When finished, the CLI:
1. Prints the full ANSI-colored breakdown across Lifetime Global, Servers, Groupchats, Users (DMs), Other, Top 10 Channels, and per-year Top 3 rankings (`src/exporter.rs`).
2. Writes `discord_wrapped_data.json` into your package folder.
3. Injects that compact JSON payload into `index.html` / `discord_wrapped.html` (replacing `"dataset: buildDemoDataset(),"`) to emit a self-contained `my_discord_wrapped.html` and launches it in your default browser.

---

## Privacy & Anonymization

- **Zero Backend, Zero Network Uploads**: Both the Rust binary and the browser parser run entirely on your machine. No Discord tokens are requested and no analytics leaves your device.
- **Screenshot-Safe Toggle (`Hide Names`)**: Click **Hide Names: Off → On** in the top bar at any time to replace every server name, group chat title, and DM handle with safe labels (`Channel #...` / `DM #...`) across slides, tooltips, the Activity Explorer, and PNG exports.

---

## Architecture & Telemetry Pipeline

```mermaid
flowchart LR
    PKG["Unzipped Discord Package (events-*.json + index.json)"] --> CLI["Rust CLI (src/analyzer.rs - 128 KB BufReader)"]
    PKG --> WEB["Browser Parser (index.html / discord_wrapped.html)"]
    CLI --> JSON["discord_wrapped_data.json (WrappedExportPayload)"]
    CLI --> INJECT["Template Injection (replaces demo dataset marker)"]
    JSON --> WEB
    INJECT --> STANDALONE["Standalone my_discord_wrapped.html"]
    WEB --> DECK["8-Chapter Story Deck + 1080x1350 PNG Poster + Activity Explorer"]
```

### Engineering Highlights in the Rust Rewrite

- **Streaming NDJSON Engine (`src/analyzer.rs`)**: Reads `Activity/analytics/events-*.json` line-by-line with `BufReader::with_capacity(128 * 1024, file)`, keeping memory low even on multi-gigabyte analytics logs while tracking `voice_disconnect`, `video_stream_ended`, and `send_message` events.
- **Bug Fixes Over Legacy C# VCV2**:
  - Uses explicit pattern matching (`2 | 5 | 10 | 11 | 12 | 13 | 15`) in [`resolve_message_channel_type`](src/analyzer.rs#L236-L252) instead of the original C# bitwise OR trap (`10 | 11 | 12 | 13 | 2 | 5`, which evaluated to `15`).
  - Correctly verifies file paths (`is_file()`) and supports both `Servers/index.json` and lowercase `servers/index.json` when resolving guild names.
  - Accepts both numeric integers and string-quoted Snowflake IDs via custom `serde` deserializers ([`deserialize_opt_i64`](src/models.rs#L5-L29) and [`deserialize_i64_default`](src/models.rs#L31-L36)).
- **Dual-Template Parity & Export Contract (`src/exporter.rs`)**: `index.html` and `discord_wrapped.html` stay byte-for-byte identical, preserving `"dataset: buildDemoDataset(),"` once in client state initialization so `export_wrapped_files` cleanly injects real user telemetry into `my_discord_wrapped.html`.

---

## Repository Structure

```text
discord_wrapped_rust_vcv2/
├── Cargo.toml                         # Rust manifest (v2.1.0, Edition 2021 · serde + serde_json)
├── Cargo.lock                         # Pinned Rust dependency lockfile for reproducible builds
├── LICENSE                            # MIT License
├── README.md                          # Project overview, showcase gallery, & architecture guide
├── index.html                         # Self-contained Discord Checkpoint web app (primary HTML entry)
├── discord_wrapped.html               # Byte-for-byte HTML template mirror injected by Rust exporter
├── .gitignore                         # Ignores /target, OS metadata, & user-generated wrapped exports
├── src/
│   ├── main.rs                        # CLI flag parser (--anonymize/-a, --cutoff-year) & prompt
│   ├── models.rs                      # Telemetry event structs, ChannelData, WrappedExportPayload, Snowflake serde
│   ├── formatting.rs                  # Duration, bits-to-bytes, timestamp year, & anonymizer helpers
│   ├── analyzer.rs                    # 128 KB streaming NDJSON processor & channel/guild index resolver
│   └── exporter.rs                    # ANSI terminal report printer, JSON writer, & HTML injector
├── tests/
│   └── integration_test.rs            # End-to-end NDJSON + JSON export integration test
└── assets/
    ├── icons/                         # Custom inline-matched SVG icon system (40 SVGs across 6 sets)
    │   ├── equivalents/               # Films, flights, semesters comparison icons
    │   ├── personas/                  # Archetype crests (used in Story Chapter 07 & README)
    │   ├── ranks/                     # #1 crown, #2 diamond, #3 shield badges
    │   ├── status/                    # Realm type & voice mic state icons
    │   ├── traits/                    # Discord behavioral trait badges
    │   └── ui/                        # 8 Story Chapter sidebar icons
    └── screenshots/                   # Playwright @2x HiDPI UI & responsive screenshots
```

---

## Development & Verification

- **Rust Tests & Release Build**: Run `cargo test` for end-to-end NDJSON pipeline verification ([`tests/integration_test.rs`](tests/integration_test.rs)) or `cargo build --release` for the optimized native binary.
- **Frontend Verification (Playwright)**: The UI and responsive breakpoints in [`index.html`](index.html) / [`discord_wrapped.html`](discord_wrapped.html) were rendered and verified across desktop (`1440px`) and mobile (`390px`) viewports using headless Chromium via Playwright (`CONSOLE_ERRORS=0`, `device_scale_factor=2`).
