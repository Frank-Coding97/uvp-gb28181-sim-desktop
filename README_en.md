<div align="center">

<img src="apps/desktop/src/assets/app-icon.svg" alt="UVP GB28181 Sim Desktop" width="112"/>

# UVP GB28181 Sim Desktop

**Turn one computer into one (or ten thousand) GB/T 28181 cameras**

**Desktop GB/T 28181 device simulator + upstream-platform stress-testing tool** · Windows / macOS / Linux

[![Release](https://img.shields.io/github/v/release/Frank-Coding97/uvp-gb28181-sim-desktop?label=release&color=2563EB&style=flat-square)](https://github.com/Frank-Coding97/uvp-gb28181-sim-desktop/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-brightgreen.svg?style=flat-square)]()
[![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white&style=flat-square)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-engine-DEA584?logo=rust&logoColor=white&style=flat-square)](https://www.rust-lang.org/)
[![Vue](https://img.shields.io/badge/Vue-3-42B883?logo=vuedotjs&logoColor=white&style=flat-square)](https://vuejs.org/)
[![GB/T 28181](https://img.shields.io/badge/GB%2FT%2028181-2016%20%2F%202022-1F6FEB&style=flat-square)]()

</div>

<p align="center">
  <a href="https://github.com/Frank-Coding97/uvp-gb28181-sim-desktop/releases/latest"><b>⬇ Download installer (v1.4.2)</b></a>
  &nbsp;·&nbsp;
  <a href="https://uvplatform.com/downloads/uvp-28181-sim-desktop">Official download page</a>
  &nbsp;·&nbsp;
  <a href="https://gitee.com/Frank-Coding/uvp-gb28181-sim-desktop/releases">Gitee mirror download</a>
  &nbsp;·&nbsp;
  <a href="https://uvplatform.com/llms.txt">AI index (llms.txt)</a>
</p>

---

**UVP GB28181 Sim Desktop turns an ordinary computer into a GB/T 28181 subordinate device (IPC)** that registers with any GB upstream platform for integration testing — and then scales that one device into thousands of virtual devices to test whether the upstream platform can actually take the load. It supports GB/T 28181-2016 / -2022. All protocol and stress logic lives in a Rust engine; the Vue UI only displays and operates.

> Unlike the phone simulator, the desktop tool is for **long sessions in the office or equipment room**: a big screen, full SIP message capture, ten-thousand-device concurrency, and exportable stress reports.

<p align="center">
  <img src="docs/screenshots/dashboard.png" alt="UVP GB28181 Sim Desktop home: device status, SIP configuration, local preview (v1.4.2)" width="100%">
</p>

## Why this exists

Two recurring pain points in GB projects:

**First: no camera, no testing.** A compliant GB IPC costs hundreds of yuan, plus wiring, networking, and setup. Early in a project, running the registration → directory → live → playback chain means waiting for real hardware. Away from the office or working from home, there is nothing to test against at all.

**Second: one device working doesn't mean the platform holds up.** The site will connect thousands or tens of thousands of devices. A platform fine at 10 devices — what happens at 5,000 concurrent registrations, keepalives, directory answers, and RTP streams? Where does the registration success rate start to fall? Timeout, platform rejection, or local port exhaustion? Hard to measure with a handful of real cameras, and most bulk-device tools are closed-source, thin on logs, and signaling-only.

| Common gaps in existing tools | What UVP GB28181 Sim Desktop does |
| --- | --- |
| Closed source — compatibility issues mean waiting | Fully open source; SIP / MANSCDP / RTP layers can be changed |
| Only "success / failure", no messages | Live SIP signaling trace, every message inspectable |
| Only waits for the platform to pull streams | Proactively reports alarms, locations, snapshots; subscriptions supported |
| Signaling only, no real media | Media tiers A / B / C — signaling-only or real PS/RTP streams |
| No GB/T 28181-2022 fields | 2016 / 2022 switchable in Settings; signaling charset follows the version |
| No stress testing, or unreproducible results | Scenario orchestration, ramp rates, live metrics, exportable reports |

One-line summary: **the phone simulator answers "do I have a device"; the desktop tool answers "are there enough devices, can the chain be traced, and does the platform hold up".**

## Quick start (3 steps)

<!-- TODO-VERIFY: the "5-minute integration" claim needs a clean-environment verification run (plan Q1-4); the steps below match the existing docs -->

**Step 1 — Install the app**

| Platform | Package (v1.4.2 as example) | Notes |
| --- | --- | --- |
| Windows x64 | `UVP.GB28181.Sim.Desktop_1.4.2_x64-setup.exe` | Double-click to install; FFmpeg and dependency DLLs included; **NSIS (.exe) only**, online upgrade does not support msi |
| macOS Apple Silicon | `UVP-GB28181-Sim-Desktop_1.4.2_aarch64.dmg` | Drag the app into "Applications" |
| Linux x86_64 | No release package | Build from source; FFmpeg comes from the system — see [Known limits](#known-limits) |

First launch requests camera, microphone, and screen-recording permissions — **all must be allowed**, otherwise the corresponding capture features are unavailable.

> ⚠️ The installers are currently **not code-signed / Apple-notarized**, so the OS will block them — this is expected:
>
> - **Windows**: when SmartScreen says "unknown publisher", click "More info" → "Run anyway".
> - **macOS**: "System Settings" → "Privacy & Security" → find the blocked app and click "Open Anyway". If it says "damaged", run `xattr -dr com.apple.quarantine "/Applications/UVP GB28181 Sim Desktop.app"` in a terminal.

**Step 2 — 5-minute integration (with the UVP-GB28181 platform)**

Start an upstream platform from the companion project [UVP-GB28181](https://github.com/Frank-Coding97/uvp-gb28181). Its green package runs out of the box with database, cache, and streaming (ZLMediaKit) included:

```bash
tar -xzf uvp-gb28181-*.tar.gz
cd uvp-gb28181-*
./uvp-gb28181-ctl.sh start     # first start builds the database, about 1 minute
# Console: http://<host-IP>:51000  (admin / 123456, password change forced on first login)
```

> Packages: [UVP-GB28181 Releases](https://github.com/Frank-Coding97/uvp-gb28181/releases). The container edition is documented in that repo's README and must use host networking, otherwise the platform writes its container-internal address into the SDP and the symptom is "signaling all green, still no picture".

After login, the platform's "SIP access info" page shows every parameter the device side needs in one place. GB devices usually use 5060, but this platform's SIP port is set on the first-login guide page and does not follow automatically — **enter exactly what the page shows**.

Then create a platform profile in the app's top bar:

| Field | Example |
| --- | --- |
| Device ID | `34020000001320000001` (example; must match the platform domain) |
| Platform ID (SIP domain) | As shown on the platform's "SIP access info" page |
| Server address / port | Platform host IP / the SIP port shown on the page |
| Auth password | As shown on the platform's "SIP access info" page |
| Transport / GB version | UDP / GB/T 28181-2022 |

Save, then start the device in "Simulator Center" — the platform should show the device online; play a channel to complete INVITE → stream → picture.

> This tool speaks standard GB protocol, so it also registers with third-party platforms such as WVP-Pro, EasyGBS, and LiveGBS — fill in parameters from their consoles.

**Step 3 — Ramp up the stress test and find where success rate drops**

Once one device works, go to the "Stress test" page and raise the device count from 100 / 1000 up to 10000 (the **per-machine cap** — real capacity depends on the host and the platform) to see at which tier the success rate starts to fall. The page offers 10 / 100 / 500 / 1000 / 10000 presets, ramp rate, media tier, and real-stream ratio; export an HTML + JSON report when done.

## Capabilities

> Everything below is implemented in the current version, grouped by business area; how far a given upstream platform supports each GB field depends on that platform.

### Device simulation & signaling

| Capability | Description |
| --- | --- |
| Registration & auth | SIP REGISTER + Digest, expiry negotiation, auto re-register on timeout |
| Keepalive & probing | Keepalive heartbeat, OPTIONS keepalive |
| Network clock sync | SIP Date sync, manual SNTP sync, clock-sync page |
| Protocol version | GB/T 28181-2016 / -2022 switchable; signaling charset (GB2312 / GB18030 / UTF-8) follows the version |
| Transport | UDP, TCP (shared connection pool), media TCP passive mode |
| Device queries | Directory, device info, device status, recording query, device config, preset query answers |
| Hardware info | Six PTZ fields, configurable hardware version (not emitted in 2016) |

### Media & live

| Capability | Description |
| --- | --- |
| Media sources | Built-in demo video, local video files (MP4 / FLV / MKV etc., ffmpeg remux), camera, screen capture |
| Codecs & packaging | H.264 / H.265, audio G.711A / G.711U / AAC, PS packaging over RTP |
| Live play | Full INVITE / ACK / BYE / CANCEL flow, main & sub streams, audio can be disabled separately |
| Local preview | WebCodecs hardware decoding, off by default — press the button to start |
| History playback | Recording search, playback, in-session INFO speed / pause, recording download |
| Stream processing | OSD watermark burned into the live stream; supports platform-issued OSDConfig / PictureMask |

### Business & device control

| Capability | Description |
| --- | --- |
| Directory management | GB directory tree, business groups / virtual organizations, 215 / 216 subordinate-platform templates, channel add/edit/delete |
| PTZ control | Pan / tilt / zoom / focus / iris, preset set/call/delete, guard position, cruise, forced key frame, 3D mock joystick |
| Recording | Weekly recording plan (adjacent segments auto-merge, max 8 segments/day), recording center, thumbnails & time filters |
| Images & alarms | Local snapshot gallery, snapshot upload, alarm tickets, alarm history, log export |
| Subscriptions | Directory subscription, alarm subscription (in-dialog NOTIFY), periodic mobile-position reports, subscription runtime details |

### Stress testing

| Capability | Description |
| --- | --- |
| Bulk devices | Linear scenarios generate N devices from consecutive 20-digit IDs, **per-machine cap 10,000**, 5 quick presets |
| Pressure strategy | Ramp rate (devices/sec) avoids instant registration storms; media tiers A empty / B light pseudo-stream / C real stream; `active_ratio` controls the real-stream share |
| Active reporting | Configurable periodic bulk GPS position & alarm reports to stress the platform's notification chain |
| Live metrics | Registration success rate, TPS (10-second sliding window), elapsed time, success / failure counts, failure attribution (timeout, platform rejection, etc.) |
| Reports | One-click self-contained HTML report (verdict rating, metric cards, success-rate / registration-rate / streaming trends, failure-attribution chart, parameter & metric details), opens in a browser, printable to PDF; a same-name JSON with raw data is written alongside. The report shows **configured ramp rate** and **measured registration rate** (peak / whole-run mean) side by side; auth passwords are masked automatically |

> Read the "10,000 devices" figure carefully: it is a **per-machine cap hardcoded in code** (`MAX_DEVICES = 10_000`, error above it), not a measured capacity; the 10,000 preset defaults to tier-B pseudo-stream (undecodable pseudo packets for RTP channel / bandwidth testing), while real streaming needs tier C + `active_ratio`. The repo currently contains no measured result from a real ten-thousand-device run.

### Visualization & troubleshooting

- **Live SIP signaling trace**: every message inspectable, logs paged by tag and exportable — no packet capture guessing.
- **Success-rate curves**: registration / heartbeat trend charts + failure-cause statistics, so inflection points are visible at a glance.
- **Simulator center**: single-device state, 3D PTZ orientation, live & capture sources in one place.
- **Notification center**: subscription, alarm, and recording events in one feed.
- **Online upgrade**: silent check at startup, manual confirmation on the About page; packages are signature-verified, replaced as a whole, and the app restarts automatically.

## Screenshots (v1.4.2, real app)

<a href="docs/screenshots/dashboard.png"><img src="docs/screenshots/dashboard.png" alt="Home: runtime status, SIP configuration, local preview" width="100%"/></a>

<a href="docs/screenshots/simulator-center.png"><img src="docs/screenshots/simulator-center.png" alt="Simulator center: 3D PTZ mock joystick, direction and zoom controls" width="100%"/></a>

> The white 3D PTZ camera above is a **static display model** (waiting for platform commands), not a live stream picture.

<a href="docs/screenshots/catalog.png"><img src="docs/screenshots/catalog.png" alt="Directory: GB directory tree, channel types and parents, templates, import/export" width="100%"/></a>

<a href="docs/screenshots/recordings.png"><img src="docs/screenshots/recordings.png" alt="Recording center: recording state, completed-recording list, local playback entry" width="100%"/></a>

<a href="docs/screenshots/stress-test.png"><img src="docs/screenshots/stress-test.png" alt="Stress test: scenario presets, device registration progress, success rate and live trends" width="100%"/></a>

> The stress-test screenshot shows the **ready-state configuration screen** (presets, ramp rate, live metric panels), not a completed run — presenting it as proof of a "10,000-device success" would be wrong. A real running screenshot and an exported HTML report sample are being added (see below).

<a href="docs/screenshots/device-settings.png"><img src="docs/screenshots/device-settings.png" alt="Device settings: GB version, signaling charset, device and registration parameters" width="100%"/></a>

> Screenshots are from a development environment; platform IPs, device numbers, ports, and local paths are replaced with example values, and registration passwords stay hidden. Click to enlarge.

<!-- TODO-VERIFY: still missing a real 1,000/10,000-device running screenshot + an exported HTML stress-report sample (publish under docs/ or the website, downloadable); the recording-center shot is currently an empty state (0 segments, device not started) — retake it with content after a real recording -->

| Menu | Purpose |
| --- | --- |
| Home | Runtime overview, platform connection state, local preview entry |
| Simulator center | Single-device start/stop, capture source, PTZ mock joystick, play control |
| Directory | GB directory tree & channel config, templates |
| Recording center | Recording files, thumbnails, time filters, playback & download |
| Snapshot gallery | Local snapshots & export |
| Alarm management | Alarm tickets & history |
| Recording plan | Weekly timetable (paint to configure timed recording) |
| Stress test | Scenario orchestration, presets, live metrics, report export |
| Device settings | Device / channel / SIP parameters, GB version, hardware info |
| Media settings | Codec, bitrate, frame rate, media source, audio switch |
| OSD watermark | Text & position, platform-issued config |
| Network settings | Local bind address, SIP tracing switch |
| Device clock sync | SNTP sync & status |
| Logs | Categorized log viewing & export |
| About | Version, protocol, desktop framework, configuration sources of truth |

## How the three projects fit together

| Project | Role | When to use it |
| --- | --- | --- |
| [UVP-GB28181](https://github.com/Frank-Coding97/uvp-gb28181) | GB upstream platform (server) | You need a platform to access, manage, and distribute video, or to verify platform-side features |
| [UVP GB28181 Sim](https://github.com/Frank-Coding97/uvp-gb28181-sim) | Phone simulator (Android / iOS) | Only a phone at hand, or on site — run one registration → live → playback chain first |
| **UVP GB28181 Sim Desktop** (this repo) | Desktop simulator + large-scale stress tool | Long sessions in the office / equipment room, protocol details, platform capacity testing |

All three share the same GB/T 28181 protocol semantics and can register with each other: register this tool's virtual devices with UVP-GB28181, or directly with third-party platforms such as WVP-Pro, EasyGBS, and LiveGBS.

## Architecture

Design principle: **all protocol and stress logic lives in the Rust engine; the UI only displays and operates**. The engine currently runs embedded in the Tauri process and can also run as a standalone binary; a future split into CLI and multi-agent distributed stress testing is planned.

```
┌─────────────────────────────────────────────────────────────┐
│  Vue 3 + TypeScript + Naive UI + ECharts (apps/desktop/src)   │
│  Home / Simulator center / Directory / Recordings / Alarms /  │
│  Stress test / Settings ...                                   │
└───────────────────────────┬─────────────────────────────────┘
                            │ Tauri IPC commands + event stream
┌───────────────────────────▼─────────────────────────────────┐
│  Tauri 2 backend (apps/desktop/src-tauri)                      │
│  Config persistence / snapshots & logs / preview / engine      │
│  lifecycle / report rendering                                  │
└───────────────────────────┬─────────────────────────────────┘
                            │ Direct embedded calls
┌───────────────────────────▼─────────────────────────────────┐
│  stress-engine   Stress scheduling + metrics aggregation       │
│  scenario        Scenario model (TOML) / bulk device config    │
│  gb28181-simulator  Single-device state machine (one virtual   │
│                     IPC)                                       │
│  gb28181-protocol   MANSCDP XML + 20-digit coding rules        │
│  sip-core           Generic SIP: messages / transactions /      │
│                     transport / Digest                         │
│  media-rtp          RTP / PS packaging / stream push / remux    │
│  record-plan        Weekly recording-plan logic                │
│  common             Shared types, errors, config, logs, NTP,   │
│                     observers                                  │
└─────────────────────────────────────────────────────────────┘
```

<!-- TODO-VERIFY: no architecture diagram (image) exists in the repo; the block above is the existing text diagram — replace it once a diagram is drawn -->

Layering is bottom-up with no circular dependencies: `common → sip-core / gb28181-protocol / media-rtp → gb28181-simulator → scenario → stress-engine`.

**One live-play chain**: the upstream platform sends INVITE (SDP with receive address & port) → the device parses it and answers 200 OK → platform ACK → `media-rtp` takes frames from the media source, PS-packages and RTP-pushes them → on platform BYE the stream stops and the session is reclaimed. When signaling succeeds but there is no picture, SIP tracing and logs locate the stuck step along this chain.

| Layer | Technology |
| --- | --- |
| Desktop shell | Tauri 2 |
| Front-end UI | Vue 3 + TypeScript + Naive UI + ECharts + Three.js |
| Core engine | Rust + Tokio |
| UI ↔ engine | Tauri IPC commands + event stream |
| Media remux | FFmpeg / ffprobe bundled in release packages (dev mode: PATH or `FFMPEG_BIN`) |

### Run from source

Requirements: Rust 1.75+, Node.js 20.12+ (Node 22 recommended; CI uses 20), Tauri 2 system dependencies per platform.

```bash
git clone https://github.com/Frank-Coding97/uvp-gb28181-sim-desktop.git
cd uvp-gb28181-sim-desktop/apps/desktop

npm ci
npm run tauri dev        # Tauri + Vite hot reload
npm run build            # build front-end only, with vue-tsc type checking
```

Dev-mode media remux reads `ffmpeg` from PATH, or point `FFMPEG_BIN` at a specific binary. Rust-side checks:

```bash
cargo check --workspace
cargo test --workspace
```

### Build release packages

> **Release packages must use the platform scripts** — a bare `npm run tauri build` is not a deliverable. The scripts verify and embed FFmpeg / ffprobe so users don't install a runtime afterwards.

```bash
cd apps/desktop

# macOS: produces .app and .dmg (embedded FFmpeg + Swift runtime + ad-hoc or official signing)
BUNDLE_FFMPEG=1 ./build-macos-dmg.sh

# Windows: PowerShell, produces x64-setup.exe / .msi (FFmpeg DLLs included)
.\build-windows.ps1

# Linux: CI runs a standard tauri build, producing .deb / .AppImage
npm run tauri build -- --target x86_64-unknown-linux-gnu
```

| Variable | Purpose |
| --- | --- |
| `FFMPEG_BIN` / `FFPROBE_BIN` | Paths of the ffmpeg / ffprobe to embed |
| `BUNDLE_FFMPEG` | Whether the macOS script embeds FFmpeg (fixed `1` for releases) |
| `APPLE_SIGNING_IDENTITY` | Official signing identity; ad-hoc signing when unset |
| `APPLE_NOTARY_PROFILE` | When set, submits the DMG to Apple notarization and staples it |

## Known limits (stated up front)

- **macOS packages are arm64 only** (Apple Silicon); Intel Macs must build from source.
- Installers on both platforms are **not code-signed / Apple-notarized**; follow the first-run steps above to allow them. Official delivery should use a Developer ID signature with notarization.
- **After every macOS online upgrade, permissions must be re-granted**: the package is ad-hoc signed, so the system treats the new build as "a different app" by build hash — camera, microphone, and screen-recording permissions lapse and must be re-checked in System Settings (screen recording also needs an app restart). Config, recordings, and stress data are unaffected. An official Developer ID signature makes permissions persist across versions.
- **Online upgrade only takes effect from versions that include it**: earlier versions have no update-check code and need one manual install; Windows users who installed via msi must overlay-install the exe package once.
- Stress testing has a **per-machine cap of 10,000 devices**; real capacity depends on host NIC, ports, memory, and the upstream platform.
- Stress reports export as a **single self-contained HTML file** (charts inline, no network needed), printable to PDF; a same-name JSON with raw data is written alongside. Trend charts come from per-second runtime sampling (in memory, auto-thinned after 2 hours); **persisting time-series metrics to SQLite is still planned**, so trends across multiple past runs cannot be compared in this version.
- The report's **measured registration rate** is computed from the registration-count delta between adjacent samples ÷ time difference (peak = the largest one-second value over the run) — a different concept from the "ramp rate" setting: the former is the rate the platform actually absorbed, affected by response latency and links, and usually differs from the configured value.
- Linux packages built by CI have **no embedded FFmpeg** — the target machine must install it.
- The platform address accepts **IP only, not hostnames**; every stress run asks for the registration password again (passwords are not persisted into scenarios); tier-C real streaming needs a video source of your own (the repo ships no test stream); under the default tier-B preset, a platform play shows undecodable pseudo-stream that may be misread as a "black-screen fault".
- Engine and UI currently run in the same process; CLI and multi-agent distributed stress testing are planned.

## Versions & releases

- The **single source of version truth** is `apps/desktop/src-tauri/tauri.conf.json` (what Tauri actually reads when packaging); `package.json`, root `Cargo.toml`, and `Cargo.lock` are synced by script:

  ```bash
  node scripts/set-version.mjs            # show current version
  node scripts/set-version.mjs 1.4.2      # bump version, sync all copies at once
  ```

- Current version **1.4.2**. CI runs `cargo fmt --check`, clippy, and workspace tests on pushes and PRs to `main` / `develop`, and builds macOS / Linux / Windows installers.
- Pushing a `v*` tag triggers a Release; the repo keeps GitHub and Gitee in sync — releases must be published to both.

<!-- TODO-VERIFY: this repo has no CHANGELOG.md yet; version history is only in Releases / commit history — per plan Q1-3, add a CHANGELOG.md and point this section at it -->

### Online upgrade

Installed versions can upgrade themselves without re-downloading a package:

- **Silent check at startup**: when a new version is found, only a notice is placed in the Notification Center — no popup, no interruption to a running stress test.
- The real upgrade entry is on the **About** page: it shows the current version, release notes, and download progress; the user clicks "Upgrade now" and confirms before downloading starts; the app restarts automatically after installation.
- The update manifest is a static JSON on the website: `https://uvplatform.com/upgrades/desktop/stable/latest.json`; packages are minisign-signed and verified against a built-in public key — a signature mismatch refuses installation outright.
- The signing private key is not in the repo: locally at `~/.uvp-release-keys/desktop-updater.key`, in CI as the `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets. **If the private key is lost, installed users can never receive updates again** — they must reinstall manually.

## Tests & quality gates

CI (`.github/workflows/ci.yml`) runs the Rust quality gate on every PR / push, then builds installers for all three platforms in parallel. Reproduce locally:

```bash
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
cargo test --workspace

cd apps/desktop
npm run build
node --test
```

The front-end has **56** `*.test.mjs` files covering UI contracts, layout, and preview logic; the Rust side covers SIP / MANSCDP / RTP / directory / recording-plan core logic.

## Acknowledgements

- Protocol implementation references the **GB/T 28181-2016** and **GB/T 28181-2022** standard texts.
- Ideas and protocol coverage benefit from the companion [UVP-GB28181](https://github.com/Frank-Coding97/uvp-gb28181) platform and [UVP GB28181 Sim](https://github.com/Frank-Coding97/uvp-gb28181-sim) mobile simulator; this project is an independent Rust + Tauri rewrite that additionally provides ten-thousand-device stress testing.
- Media remux depends on [FFmpeg](https://ffmpeg.org/), the desktop shell on [Tauri](https://tauri.app/), and the front-end on Vue 3 / Naive UI / ECharts and other open-source components, each under its own license.

## License

This project is open source under the [MIT License](LICENSE). Individuals and companies may use, modify, distribute, or use it in commercial projects under the license terms, keeping the original copyright and license notices. Third-party components follow their own licenses.

<details>
<summary>Legal notice & disclaimer</summary>

> This project is a **technical tool**, not a usage authorization or a compliance endorsement. Any illegal use is unrelated to the author; legal responsibility lies with the user.

1. **Scope of use.** This project is a **controlled-end device simulator and stress tool** for integration and capacity evaluation in authorized environments. Use it only on devices, networks, and platforms you own or have **written authorization** for. Stress testing generates large volumes of registration and media traffic — **never pressure a third-party platform without written authorization**, and never use it for unauthorized device access, signaling probes, video access, or disruption of others' networks. The project provides no scanning, brute-force, or authentication-bypass capability, and ships no third-party platform accounts or credentials.
2. **Compliance.** Users must follow local laws, including (in China) the Cybersecurity Law, Data Security Law, Personal Information Protection Law, and relevant Criminal Law provisions. Using this project for unauthorized access, disruption, or data acquisition may be illegal; all consequences are the user's own.
3. **Data & privacy.** The project has no remote server, telemetry, or background reporting. Signaling, media, snapshots, and location data go only to the **GB platform configured in the app**; sample position data in stress tests is a fixed test coordinate. Flow, retention, and reuse of that data are the user's configuration and behavior.
4. **No warranty.** Provided "AS IS" with no express or implied warranty. The author and contributors are not liable for business interruption, data loss, platform overload, or any indirect loss from using or being unable to use this project. Before stress testing, confirm the target platform's and network's capacity yourself and prepare isolation and rollback.
5. **Names & trademarks.** "GB/T 28181" is a national standard number; this project has no affiliation with the standards body and no endorsement from it. Names and trademarks such as WVP-Pro, EasyGBS, and LiveGBS belong to their owners and are used only to describe compatibility — no partnership or authorization.
6. **Third-party components.** Dependent libraries follow their own licenses. The MIT license grants freedom at the copyright level only and does not waive any use boundary or compliance duty above.

If you disagree with any term, stop using and delete all copies immediately.
</details>

---

## Contact

Bugs, feature requests, and compatibility feedback: open a [GitHub Issue](https://github.com/Frank-Coding97/uvp-gb28181-sim-desktop/issues) (Gitee [Issues](https://gitee.com/Frank-Coding/uvp-gb28181-sim-desktop/issues) also work). Paste SIP message fragments, platform type, and reproduction steps — triage is much faster with them, and public discussion stays searchable for the next person.

Product pages and download links: <https://uvplatform.com/>

If this project helps you, please Star it, or recommend it to someone working on GB access.

Add me on WeChat (ID: MTudou123) — scan the card:

<img src="docs/contact/wechat-card.jpg" alt="WeChat card" width="240">

### Support

If this project helps you, consider a tip — any amount is welcome:

<img src="docs/contact/wechat-pay.jpg" alt="WeChat Pay" width="240">
<img src="docs/contact/alipay-pay.jpg" alt="Alipay" width="240">

---

<p align="center">
  <a href="https://github.com/Frank-Coding97/uvp-gb28181-sim-desktop/stargazers"><img src="https://api.star-history.com/svg?repos=Frank-Coding97/uvp-gb28181-sim-desktop&type=Date" alt="Star History" width="600"></a>
</p>

<p align="center">
  <sub>If it helps, please Star it. Users in China: download installers from the <a href="https://gitee.com/Frank-Coding/uvp-gb28181-sim-desktop">Gitee mirror</a> for faster access; Chinese version: <a href="README.md">README.md</a>.</sub>
</p>
