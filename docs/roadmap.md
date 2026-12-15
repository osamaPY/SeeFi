# SeeFi / RoomWave — Engineering Roadmap

> **Epistemic Status:** Planning and milestone specification (December 2026). No Rust code, SDR capture, hardware qualification, CSI sensing result, or desktop viewer exists yet. Every phase below is gated by falsifiable acceptance criteria grounded in the [Foundational Research Library](foundations/README.md) (`docs/foundations/01`–`10`), [Research Plan](research.md), [Visual Direction](visual-direction.md), and GitHub Issues `#1`–`#3`.

---

## 1. Locked Architectural Decisions (ADRs)

These five decisions fix the project's engineering envelope before writing line one of code:

| ID | Decision Area | Locked Choice | Governing Rationale |
|---|---|---|---|
| **ADR-1** | **Target OS & Qualification** | **Linux first** for live SDR/CSI hardware qualification; **Windows and macOS portable** for offline synthetic replay, CLI verification, and desktop viewer. | Isolates USB/serial/radio host qualification to one reproducible OS while keeping offline development, visual acceptance, and replay universally portable ([Foundations #10](foundations/10-language-stack-and-minimal-dependency-architecture.md)). |
| **ADR-2** | **Language & Minimal-Dep Stack** | **Pure Rust (Edition 2024)**. Strictly **0 external crates** in `seefi-core` and `seefi-cli` (`#![forbid(unsafe_code)]`, zero proc-macros, including deterministic headless PNG/SVG stills). Stage-1 desktop viewer (`seefi-ui`) on minimal **`winit` + `softbuffer`** CPU circular row-ring; escalate to a GPU ring-texture LUT shader (`glow`/`wgpu`) *only* if measured host `p99` tail latency fails acceptance targets. | Compile-time newtypes and exhaustive enums make dishonest units, silent gaps, and conflated verdicts unrepresentable; zero-dep core prevents Cargo crate bloat and yields bit-exact parity between headless CI stills and live UI ([Foundations #05](foundations/05-perceptual-visualization-and-rust-instrument.md), [#10](foundations/10-language-stack-and-minimal-dependency-architecture.md)). |
| **ADR-3** | **Canonical On-Disk Replay Format** | **SigMF-inspired paired aggregate format:** human-readable `.seefi-meta.json` receipt (with SHA-256 integrity hash, `SourceKind`, `CalibrationState`, gain/window metadata, and explicit `Gap` ledger) + compact versioned binary `.seefi-bin` frames, plus a hardened one-way **`hackrf_sweep` CSV importer**. | Gives `inspectrum`-style `mmap`/indexed replay ergonomics for large captures without bloating git diffs or pulling serialization macro trees, while preserving human-auditable receipts and zero raw-I/Q retention ([Foundations #02](foundations/02-sdr-spectral-estimation-and-hackrf.md), [#09](foundations/09-open-source-landscape-and-patterns.md)). |
| **ADR-4** | **Track Sequencing** | **Strictly sequential:** complete **Track 1 offline synthetic + CLI replay + signature desktop waterfall** (Issues `#2` & `#3`) before purchasing/qualifying live HackRF Pro hardware or beginning Track 2 (Wi-Fi CSI, Issue `#1`). | Prevents conflating spectrum visualization with motion sensing, earns every complexity jump empirically, and requires zero hardware spend to reach a genuinely useful, inspectable instrument ([Research Plan](research.md)). |
| **ADR-5** | **Track 2 CSI Hardware & Qualification Posture** | When Track 2 activates, begin with paired **ESP32-S3 or ESP32-C5** nodes over USB-UART (logged per-frame `agc_gain`/`fft_gain`, `ESPectre`-inspired frozen non-ML baselines + RMT/CUSUM comparison, calibrated vertical conducting cylinder fixture, explicit Fresnel blind-spot sweeps, and $\ge 3\text{ hr}$ qualified $\mathcal{H}_0$ exposure). | Avoids fragile out-of-tree Linux Wi-Fi kernel patches while testing real physical limits honestly; $\ge 3\text{ hr}$ zero-alarm exposure establishes $\text{FAR} \le 1.0/\text{hr}$ at 95% exact Garwood Poisson confidence ([Foundations #03](foundations/03-wifi-csi-hardware-and-impairments.md), [#04](foundations/04-statistical-detection-and-evaluation.md), [#07](foundations/07-electromagnetism-scattering-and-noise-physics.md), [#09](foundations/09-open-source-landscape-and-patterns.md)). |
| **ADR-6** | **Wave Delivery, Public-Repo $0 CI & Pure-Rust Tooling** | Execute all roadmap phases in discrete **waves**, landing each wave cleanly onto `main` with **100% green CI before starting the next wave**. Because `pueo-labs/roomwave` is a **public repository**, every GitHub Actions job uses **free GitHub-hosted standard runners** (`ubuntu-latest`, `windows-latest`, `macos-latest` — `$0` Actions cost and never exposing private self-hosted runners to public repos). All repository, doc, privacy, and zero-dep checks run inside **pure zero-dependency Rust (`seefi repo-check`)** — zero Python scripts anywhere in the repo or CI. | Prevents broken intermediate states, verifies portability on Linux/Windows/macOS at every milestone with `$0` CI cost and instant turnaround, keeps private org runners isolated from public forks, and eliminates external scripting runtimes ([Research Plan](research.md)). |

### Wave Schedule (Mapping Phases to `main`-Passing Waves)

| Wave | Roadmap Phase | Scope Landed to `main` | 3-OS Pure-Rust CI Verification ($0 Public Runners) |
|---|---|---|---|
| **Wave 0** | Docs & CI Bootstrap | `docs/foundations/01`–`10`, `docs/roadmap.md`, privacy `.gitignore`, initial CI | Doc links, LaTeX/fence balance, raw-RF privacy guard |
| **Wave 1** | Phase 0 | 0-dep Rust Edition 2024 workspace (`seefi-core`, `seefi-cli`), compile-time epistemic types, compile-fail doctests, pure-Rust `seefi repo-check` (zero Python) | `ubuntu-latest`, `windows-latest`, `macos-latest`: `cargo fmt --check`, `clippy -D warnings`, `cargo test --locked`, `seefi self-check`, `seefi repo-check` (`0` external crates) |
| **Wave 2** | Phase 1 (Issue `#2` offline) | `seefi_canonical_v1` / `seefi_faults_v1`, `.seefi-meta.json` + `.seefi-bin` format, hardened `hackrf_sweep` CSV importer, Oklab `seefi-radio-light` / `seefi-mono` headless PNG/SVG stills & CLI summary | 3-OS public runners: bit-exact golden PNG/SVG & summary parity, fault-suite assertions, still `0` external crates |
| **Wave 3** | Phase 2 (Issue `#3`) | `seefi-ui` (`winit` + `softbuffer`) signature waterfall instrument, `Space` freeze, Scale Lock, Monochrome, HiDPI/`800×600`, `p99` benchmark & 10-pt rubric | 3-OS build + Linux host benchmark & golden-frame diff + locked transitive crate ceiling |
| **Wave 4** | Phase 3 (Issue `#2` live) | Process-isolated `hackrf_sweep` receive-only adapter, backpressure/disconnect gap handling, Linux bench receipt | `ubuntu-latest` adapter mock/pipe tests + manual owned-hardware bench receipt |
| **Wave 5** | Phase 4 (Issue `#1` offline) | `CsiFrame` IR, synthetic Fresnel/AGC/gap/fan suite, 4 frozen non-ML baselines (B1–B4), whole-session Garwood/Clopper–Pearson evaluator | 3-OS public runners: synthetic blind-spot/confounder/abstention CI, still `0` external crates in core/CLI |
| **Wave 6** | Phase 5 (Issue `#1` bench) | Paired ESP32-S3/C5 USB-UART adapter, vertical cylinder lab bench protocol, spillover gate, multi-day holdout receipt (optional AX210/UI strip only if earned) | `ubuntu-latest` parser/protocol tests + signed multi-day bench receipt |

---

## 2. Phase-Gate Dependency Graph

```mermaid
flowchart TD
    P0["Phase 0: Zero-Dep Rust Workspace & Epistemic Types"]
    P1["Phase 1: Track 1 Core & CLI Replay (Issue #2 Offline)"]
    G1{"Gate G1: 0-Dep Core, Golden Stills & Fault Suite Pass"}
    P2["Phase 2: Signature Desktop Waterfall Instrument (Issue #3)"]
    G2{"Gate G2: 10-Pt Rubric, Readability & p99 Latency Pass"}
    P2GPU["Optional Escalation: Minimal GPU Ring-Texture LUT"]
    P3["Phase 3: Optional HackRF Pro Bench Ingest (Issue #2 Live, Linux)"]
    G3{"Gate G3: Honest Units, Disconnects & Zero Raw-IQ Leak"}
    P4["Phase 4: Track 2 Synthetic CSI & Frozen Baselines (Issue #1 Offline)"]
    G4{"Gate G4: Blind-Spot, Confounder & Abstention Checks Pass"}
    P5["Phase 5: Consented Lab ESP32-S3/C5 Qualification (Issue #1 Bench)"]
    G5{"Gate G5: Cross-Day Holdout, SRR Spillover & >=3 hr FAR Pass"}
    P5B["Optional Escalation: Intel AX210 + FeitCSI 2x2 MIMO CSI Ratio"]
    UI2["Separate Synchronized CSI Status Strip in seefi-ui"]

    P0 --> P1 --> G1 --> P2 --> G2
    G2 -. "Only if CPU p99 fails" .-> P2GPU -.-> G2
    G2 --> P3 --> G3 --> P4 --> G4 --> P5 --> G5
    G5 -. "Only if 1T1R Fresnel FNR fails" .-> P5B -.-> G5
    G5 --> UI2
```

---

## 3. Detailed Phase Breakdown

### Phase 0 — Zero-Dependency Rust Workspace & Compile-Time Epistemic Core

**Goal:** Establish a minimal, strictly audited Rust Edition 2024 workspace where dishonest states cannot compile.

- **Deliverables:**
  - Cargo workspace with `crates/seefi-core` and `crates/seefi-cli` (`crates/seefi-ui` is *not* added yet).
  - `#![forbid(unsafe_code)]` on both crates, zero proc-macros, `Cargo.lock` committed.
  - Core epistemic domain types ([Foundations #02](foundations/02-sdr-spectral-estimation-and-hackrf.md), [#10](foundations/10-language-stack-and-minimal-dependency-architecture.md)):
    - Physical & temporal newtypes: `Hz(u64)`, `MonotonicNs(u64)`, `WallTimeUtcNs(i64)`.
    - Non-interchangeable power & calibration types: `PowerUnit::{UncalibratedDbfsRel, CalibratedDbm}`, `CalibrationState::{Uncalibrated, Calibrated { id, valid_band_hz }}`.
    - Provenance & validity sum types: `SourceKind::{Synthetic, Replay, Live}`, `TimestampProvenance::{DeviceClock, HostArrival, SyntheticDeterministic}`, `BinSample::{Value(f32), Clipped(f32), Missing}`, `GapReason::{IntentionalFixture, DeviceDisconnect, Backpressure, NonMonotonicQuarantine, StalledStream}`, `TimelineEntry::{Sweep(SweepRow), Gap(AcquisitionGap)}`.
    - Explicit resampling disclosure: `DetectorMode::{PositivePeak, LinearRms}` (never dB-domain averaging, preventing the $-2.507\text{ dB}$ Rayleigh bias).
  - Cross-platform CI workflow (Linux, Windows, macOS): `cargo test --locked`, `cargo clippy -- -D warnings`, and an automated `cargo tree` assertion verifying **`0` external crates** in `seefi-core` and `seefi-cli`.
- **Exit Criteria (G0):** Green CI on all 3 OSes; compile-fail tests proving uncalibrated levels cannot be formatted as `dBm` and gaps cannot coerce to `0.0`.

---

### Phase 1 — Track 1 Offline Synthetic Fixture, Paired Replay Format & Headless CLI Proof (Issue `#2` Offline)

**Goal:** Prove the complete Track 1 data model, replay format, `hackrf_sweep` parser, perceptual colormap, and visual/textual fidelity entirely offline with zero external crates.

- **Deliverables:**
  1. **Deterministic Synthetic Fixture Generator (`seefi_canonical_v1` + `seefi_faults_v1`):**
     - Implemented with a self-contained PCG64 PRNG and exact Gamma / noncentral-$\chi^2_{2K}$ sweep bin statistics ([Foundations #02 §6](foundations/02-sdr-spectral-estimation-and-hackrf.md)).
     - `seefi_canonical_v1` embeds all five acceptance elements from [Visual Direction](visual-direction.md): known AWGN noise floor, steady narrowband CW tone, deterministic frequency hop $f_1 \to f_2$ at exact $t_{\text{hop}}$, nearby pulsed bursts, $+4.5\text{ dB}$ weak track (verified above JND in both color and monochrome at $60\text{ dB}$ span), and a deliberate acquisition blackout gap $[t_{\text{gap,start}}, t_{\text{gap,end}}]$.
     - `seefi_faults_v1` injects non-monotonic timestamps (`t_k < t_{k-1}`), clipped bins, and a gain-step discontinuity for automated fault-handling tests.
  2. **Paired Replay Container (`.seefi-meta.json` + `.seefi-bin`):**
     - Hand-rolled zero-dep JSON reader/writer for `.seefi-meta.json` (provenance, units, calibration state, gain config, gap ledger, SHA-256 digest of `.seefi-bin`, software/schema version).
     - Versioned little-endian binary `.seefi-bin` stream of sparse/dense sweep rows + explicit gap records (aggregate-only; zero raw I/Q fields exist in the schema).
  3. **Hardened One-Way `hackrf_sweep` CSV Importer:**
     - Parses vendor `hackrf_sweep` CSV into `.seefi-meta.json` + `.seefi-bin`, tagging `SourceKind::Replay` and `PowerUnit::UncalibratedDbfsRel`.
     - Explicitly defeats every upstream parser bug documented in [Foundations #02](foundations/02-sdr-spectral-estimation-and-hackrf.md) and [#09](foundations/09-open-source-landscape-and-patterns.md):
       - Reassembles non-monotonic interleaved $5\text{ MHz}$ quarter-bands (`#1428`) without splitting sweeps prematurely,
       - Reads `num_fft_bins / 4` bins per row rather than column-6 `num_fft_bins`,
       - Handles mid-sweep timestamp drift (`#1098`) and dropped bins (`#362`) as sparse `BinSample::Missing` / `AcquisitionGap` entries instead of crashing or zero-filling.
  4. **Single-Source `DisplaySnapshot`, Textual Summary & Headless Rasterizer:**
     - Verified Oklab arc-length `seefi-radio-light` LUT (`#050A13` → `#0C4D64`/`#2F6770` → `#DDB56F` → `#F9EBD1`) + strictly CIE-$Y$-matched `seefi-mono` LUT (`#0A0A0A` → `#EDEDED`), verified monotonic under 100% protanopia/deuteranopia/tritanopia ([Foundations #05 §1](foundations/05-perceptual-visualization-and-rust-instrument.md)).
     - M4 `[min, max]` 1D frequency trace builder + Positive-Peak / Linear-RMS 2D horizontal decimator + time-faithful waterfall rasterizer (inserting matte `#23272E` $45^\circ$-hatched labeled gap bands rather than compressing time).
     - Zero-dep stored-DEFLATE PNG & SVG emitter producing golden stills directly from `seefi-cli`, alongside a clean tabular textual summary (noise floor median/IQR, detected peaks, hop timestamp/frequencies, gap intervals, source/unit/calibration badges) and optional ANSI terminal preview.
- **Hard Exit Gate (G1):**
  - `seefi-cli verify` reproduces `seefi_canonical_v1` and `seefi_faults_v1` bit-identically across Linux, Windows, and macOS with **`0` external crates**.
  - Automated assertions confirm exact hop frequency/time recovery, weak-signal detection, gap boundary accuracy, non-monotonic timestamp quarantine, and `hackrf_sweep` fixture round-trip fidelity.
  - Headless stills (`hero`, `paused-hop-gap`, `800×600`, `high-contrast-mono`) + matched textual summary pass preliminary aesthetic/epistemic inspection.

---

### Phase 2 — Track 1 Signature Native Desktop Instrument (Issue `#3`)

**Goal:** Build one restrained, gorgeous, ultra-readable native desktop waterfall screen that earns its existence over CLI replay alone.

- **Deliverables:**
  - Add `crates/seefi-ui` built on **`winit` + `softbuffer`** (Path 3A), directly rendering `seefi-core`'s circular row-ring CPU framebuffer with zero duplicated DSP or colormap code. Lock and CI-enforce the exact transitive crate ceiling on the first `Cargo.lock` (target $\le 95$ transitive crates on Linux `x86_64`, zero proc-macros in core).
  - **One signature screen** ([Visual Direction](visual-direction.md), [Foundations #05](foundations/05-perceptual-visualization-and-rust-instrument.md), [#08](foundations/08-art-in-technology-and-instrument-design.md)):
    - Edge-to-edge scrolling waterfall (newest at top, oldest falling away, true time-axis spacing) occupying $\ge 75\%$ of viewport height at $800 \times 600$ (no sidebars).
    - Pixel-aligned 1D live frequency trace directly above the waterfall sharing one hairline crosshair cursor and compact tabular (`tnum`) readout (`freq`, `timestamp`, `level + unit`).
    - Decisive **`Space` Live / Freeze** toggle pinning the displayed time range on pause for side-by-side hop/gap inspection, plus **Scale Lock (`L`)**, **Monochrome (`M`)**, **Detector (`D`: Peak / RMS)**, **Zoom/Pan**, and keyboard help overlay (`?`, never cluttering the chart).
    - Compact status strip displaying plain-word provenance (**`SYNTHETIC`**, **`REPLAY`**, **`LIVE`**), explicit units (`dBFS (uncal)`), active detector + bins/px ratio, scale bounds, and gap/clip counters.
    - Crisp fractional HiDPI (`1.0x`, `1.25x`, `1.5x`, `2.0x`) pixel-snapping and full reduced-motion / paused-first operability.
  - **Measured Performance Harness:** Instrument and log on a named Linux host (plus Windows/macOS portability checks):
    - Time to First Meaningful Frame (TTFMF),
    - Sustained replay redraw latency distribution (`p50`, `p95`, `p99`, `p99.9`) at $800\times600$, $1920\times1080$, and native HiDPI,
    - Zoom/pan/scrub responsiveness,
    - Bit-exact visual diff comparing `seefi-ui` frozen frame against `seefi-cli`'s headless golden PNG on `seefi_canonical_v1`.
- **Explicit GPU Escalation Trigger:** Introduce a minimal GPU ring-texture LUT shader (`glow`/`glutin` or `wgpu`) *only* if measured CPU `softbuffer` redraw `p99` exceeds $16.6\text{ ms}$ (60 Hz budget) or paused scale-scrubbing feels sluggish on the named HiDPI host—documenting the exact measured tradeoff before expanding the dependency tree.
- **Hard Exit Gate (G2):**
  - Passes all **10 points of the Aesthetic & Epistemic Critique Rubric** ([Foundations #08 §6](foundations/08-art-in-technology-and-instrument-design.md)).
  - Blind reviewer test on `seefi_canonical_v1` stills + short capture: correctly identifies the frequency hop, distinguishes the $+4.5\text{ dB}$ weak signal from the blank gap band in both color and monochrome, and locates Freeze without instruction.
  - Tradeoffs and latency numbers documented honestly in the repo before approving Phase 3.

---

### Phase 3 — Track 1 Optional Receive-Only HackRF Pro Bench Qualification (Issue `#2` Hardware Scope)

**Goal:** Qualify live receive-only spectrum ingest on Linux without contaminating the dependency tree, firmware, or privacy boundaries.

- **Deliverables:**
  - Process-isolated live adapter (`std::process::Command`) wrapping stock vendor **`hackrf_sweep`** (no `libhackrf`/`libusb` FFI, no firmware flashing, strictly receive-only; leverage HackRF Pro's hardware TX-disable option when supported).
  - Bounded `std::sync::mpsc::sync_channel` reader thread with RAII child termination on exit/stop:
    - Never blocks or orphans `hackrf_sweep`,
    - Converts pipe stalls, USB disconnects, or backpressure drops into explicit `TimelineEntry::Gap` bands and `LIVE (DISCONNECTED / STALLED)` status—never smoothing over lost windows,
    - Logs gain configuration (`LNA`/`VGA`/amp) changes as explicit timeline markers,
    - Ephemeral live memory ring by default; explicit user-initiated recording writes **aggregate-only `.seefi-meta.json` + `.seefi-bin` receipts** (never raw I/Q, never third-party packet capture, never background capture).
  - **Bench Qualification Suite (Linux first, owned equipment):**
    - Known-frequency attenuated CW reference test (verifying frequency accuracy, RBW/scalloping, gain-step linearity, and reciprocal-mixing behavior per [Foundations #07 §5](foundations/07-electromagnetism-scattering-and-noise-physics.md)),
    - Intentional USB unplug/reconnect test (verifying visible gap band and clean recovery),
    - Documented Probability of Intercept (POI) caveat in UI/receipts explaining swept non-simultaneity.
- **Hard Exit Gate (G3):** Verified Linux bench receipt demonstrating known peak accuracy, visible gain-step and disconnect gaps, honest `dBFS (uncal)` labeling, and zero retained raw I/Q or background operation.

---

### Phase 4 — Track 2 Offline Synthetic CSI Pipeline & Frozen Statistical Baselines (Issue `#1` Offline)

**Goal:** Build and rigorously stress-test the entire Wi-Fi CSI statistical change-detection and evaluation harness offline—still at **0 external crates**—before touching CSI hardware.

- **Deliverables:**
  - Hardware-neutral `CsiFrame` IR in `seefi-core` (monotonic & wall timestamps, subcarrier complex/amplitude vector, explicit `agc_gain` / `fft_gain`, channel/BW/MCS metadata, link-provenance tags—strictly stripping any MAC addresses or packet payloads at the adapter boundary).
  - Exhaustive tri-state verdict type: `MotionVerdict::{ChangeDetected { score, baseline_id }, NoChangeDetected { score, baseline_id }, Abstain(AbstainReason)}` where `AbstainReason` enumerates `InsufficientPacketRate`, `LinkOutage`, `GainInstability`, `BaselineDriftUnqualified`, and `SpilloverUnqualified`.
  - **Synthetic CSI Impairment & Physics Generator** ([Foundations #01](foundations/01-rf-channel-physics-and-inverse-limits.md), [#03](foundations/03-wifi-csi-hardware-and-impairments.md), [#04](foundations/04-statistical-detection-and-evaluation.md)):
    - Simulates static + moving-target Fresnel phasors across 20 MHz 52/56-tone grids—explicitly including radial high-sensitivity paths *and* tangential / $\lambda/2$-extremum blind-spot geometries,
    - Injects discrete $1\text{--}3\text{ dB}$ AGC steps, PDD/SFO phase ramps, CSMA/CA packet-drop bursts, and periodic rotating-fan micro-Doppler harmonics.
  - **Four Frozen Transparent Non-ML Baselines (pure zero-dep Rust):**
    - **B1 (`ESPectre`-inspired):** Guard-excluded NBVI quiet-subcarrier selection + CV/$\ell_2$ amplitude normalization (rejecting broadband AGC steps) + spatial turbulence + Hampel MAD + Moving Variance Segmentation ([Foundations #09](foundations/09-open-source-landscape-and-patterns.md)).
    - **B2 (RMT Subspace Eigenvalue Ratio):** Leading-eigenvalue / mean-eigenvalue GLRT via pure-Rust Jacobi symmetric eigensolver grounded in Marchenko–Pastur / BBP / Tracy–Widom $F_1$/$F_2$ bounds ([Foundations #04](foundations/04-statistical-detection-and-evaluation.md), [#06](foundations/06-mathematics-time-frequency-and-inverse-theory.md)).
    - **B3 (Temporal Autocorrelation):** WiDetect mean-centered short-lag power ACF + subcarrier profile coherence-time drop.
    - **B4 (Sequential Change-Point):** Page CUSUM + bounded Windowed GLRT with freeze-on-alarm OS-CFAR thresholding and quiet-window drift self-checks (regularized Mahalanobis $D_M^2$ & two-sample KS / unbiased $\widehat{\text{MMD}}_u^2$) that automatically trip `Abstain(BaselineDriftUnqualified)` when the static scene shifts.
  - **Whole-Session Holdout Evaluator (`seefi-cli csi-eval`):**
    - Enforces session-level and day-level splits by construction (refuses frame-level random splits),
    - Computes event-level **FAR/hr with exact Garwood Poisson 95% CIs**, **stratified FNR with exact Clopper–Pearson Binomial 95% CIs**, **p50/p95 detection delay ($\widehat{\text{ARL}}_1$)**, and **cause-decomposed abstention rate $R_\varnothing$**.
- **Hard Exit Gate (G4):** All 4 frozen baselines pass synthetic regression tests: zero false alarms under injected AGC jumps and packet-rate dropouts (which cleanly trigger `Abstain`), honest documentation of simulated Fresnel blind-spot misses, and `0` external crates in `seefi-core`/`seefi-cli`.

---

### Phase 5 — Track 2 Consented Lab ESP32-S3 / ESP32-C5 Qualification (Issue `#1` Physical Bench)

**Goal:** Answer Issue `#1`'s single falsifiable scientific question in one controlled, authorized lab room—with complete readiness to report "unqualified" if physics or spillover defeats the link.

- **Hardware & Physical Fixture Setup (Linux Bench Host, Owned Hardware Only):**
  - **Radio Pair:** Paired **ESP32-S3** (2.4 GHz) or **ESP32-C5** (dual-band 2.4/5 GHz, escaping 2.4 GHz ISM interference) connected over USB-UART (process-isolated framed serial reader, zero kernel patches, zero OS driver lock-in).
  - **Strict Link Control:** Dedicated owned TX node sending fixed-channel, fixed-20 MHz-BW, fixed-MCS, fixed-TX-power, non-beamformed sounding frames at a steady deterministic rate **$\ge 200\text{ Hz}$** (clearing the 5 GHz Doppler Nyquist floor per [Foundations #03 §1](foundations/03-wifi-csi-hardware-and-impairments.md)). Log per-packet `agc_gain` and `fft_gain`, and run a controlled A/B comparison of unlocked software CV compensation vs. hardware `esp_csi_gain_ctrl` gain-lock.
  - **Calibrated Non-Human Mechanical Fixture** ([Foundations #07 §2](foundations/07-electromagnetism-scattering-and-noise-physics.md)):
    - Primary target: **vertical circular conducting cylinder** ($a = 5\text{--}7.5\text{ cm}$, $L = 40\text{--}50\text{ cm}$, smooth azimuthally isotropic bistatic RCS) mounted on a non-conductive linear rail/stage with programmable velocity ($0.05\text{--}0.80\text{ m/s}$) and hardware-synchronized ground-truth motion timestamps.
    - Low-DSR stress target: **$r = 10\text{ cm}$ conducting sphere** ($\sim -15\text{ dBsm}$).
- **Mandatory Experimental Protocol (Foreground-Only, Zero Background Daemons):**
  1. **Day 1 — Calibration & Freeze:** Record labeled quiet baseline, stationary-object control, mechanical fixture sweeps (both radial and deliberate tangential/Fresnel-extremum placements), and negative controls (desk/ceiling fan, ambient Wi-Fi traffic burst, induced packet drops). Tune and **permanently freeze** thresholds for B1–B4 into a signed Day-1 config receipt.
  2. **Spillover Boundary Gate (Hard Pass/Fail):** Run controlled motion outside the designated test zone (e.g., adjacent corridor/other side of interior drywall, which attenuates $<2\text{ dB}$). Compute Spillover Rejection Ratio ($\text{SRR}_{\text{dB}}$) and outside-zone FAR; **if external spillover cannot be reliably bounded, mark the room/link `Unqualified` and stop.**
  3. **Day 2+ — Blind Whole-Session Holdout ($\ge 3\text{ hr}$ cumulative qualified $\mathcal{H}_0$):** Evaluate the frozen Day-1 detectors with zero retuning across multiple sessions/days, accumulating $\ge 3\text{ hours}$ of qualified foreground $\mathcal{H}_0$ exposure (sufficient by exact Garwood Poisson bounds to certify $\text{FAR} \le 1.0/\text{hr}$ at 95% CI when 0 alarms occur; report exact CIs regardless of outcome).
  4. **Layout-Shift Positive Abstention Test:** Intentionally move a chair or shift an antenna by $\ge \lambda/2$ and verify the quiet-window drift check automatically trips `Abstain(BaselineDriftUnqualified)` rather than silently degrading.
- **Hard Exit Gate (G5) & Conditional Next Steps:**
  - **Publish Honest Qualification Receipt:** Report exact FAR/hr (with 95% Poisson CI), stratified FNR (including blind-spot geometry!), p50/p95 detection delay, abstention rate $R_\varnothing$, and spillover results. *An honest `Unqualified` result documenting exact physical failure modes counts as scientific success.*
  - **Optional Phase 5B (Earned Hardware Escalation):** *Only* if single-antenna 1T1R ESP32 passes spillover/FAR gates yet empirically fails FNR due to $\lambda/2$-periodic Fresnel amplitude blind spots, evaluate a **2×2 co-clocked Intel AX210 + FeitCSI** Linux bench link using inter-antenna complex **CSI Ratio** (canceling CFO, PLL phase, PDD, SFO, and shared AGC simultaneously).
  - **UI Integration (Only After G5 Pass):** Add a completely separate, text-first synchronized status strip to `seefi-ui` displaying **`Change Detected` / `No Change Detected` / `Unavailable`** plus active baseline, confidence/quality metric, and abstention reason—never overlaying room maps, outlines, or silhouettes onto the spectrum waterfall.

---

## 4. Permanent Non-Goals & Epistemic Kill-Switches

No milestone in this roadmap may cross these boundaries:

- **No camera/X-ray pretense:** Never infer or display "room is empty" from `NoChangeDetected`, never render body skeletons, silhouettes, identity tags, vital signs, or unmeasured floorplans.
- **No unconsented or through-neighbor-wall sensing:** All physical tests occur strictly inside an authorized lab space using non-human mechanical fixtures; no hidden or continuous background capture daemons; visible start/stop only.
- **No raw third-party packet/I/Q retention:** Never decode packet payloads, never store MAC addresses, never retain raw I/Q waveforms—persist only aggregate, SHA-256-hashed experiment receipts.
- **No premature ML or dependency sprawl:** No neural network may be introduced in Track 2 unless it beats the frozen non-ML baselines (B1–B4) on blind cross-day whole-session holdouts without inflating FAR or hiding abstention; no new external crate enters `seefi-core` or `seefi-cli` without amending ADR-2.

---

## 5. Issue & Monograph Traceability Matrix

| Phase | GitHub Issue | Governing Foundational Monographs | Key Verification Artifact |
|---|---|---|---|
| **Phase 0** | `#2`, `#3`, `#1` | [`10`](foundations/10-language-stack-and-minimal-dependency-architecture.md) | 0-dep workspace CI + compile-fail epistemic unit tests |
| **Phase 1** | `#2` (offline) | [`02`](foundations/02-sdr-spectral-estimation-and-hackrf.md), [`05`](foundations/05-perceptual-visualization-and-rust-instrument.md), [`06`](foundations/06-mathematics-time-frequency-and-inverse-theory.md), [`09`](foundations/09-open-source-landscape-and-patterns.md), [`10`](foundations/10-language-stack-and-minimal-dependency-architecture.md) | `seefi_canonical_v1` / `seefi_faults_v1` + headless PNG/SVG stills + CLI receipt |
| **Phase 2** | `#3` | [`05`](foundations/05-perceptual-visualization-and-rust-instrument.md), [`08`](foundations/08-art-in-technology-and-instrument-design.md), [`09`](foundations/09-open-source-landscape-and-patterns.md), [`10`](foundations/10-language-stack-and-minimal-dependency-architecture.md) | `seefi-ui` (`winit` + `softbuffer`) capture + stills + `p99` latency log + 10-pt rubric |
| **Phase 3** | `#2` (live) | [`02`](foundations/02-sdr-spectral-estimation-and-hackrf.md), [`07`](foundations/07-electromagnetism-scattering-and-noise-physics.md), [`09`](foundations/09-open-source-landscape-and-patterns.md), [`10`](foundations/10-language-stack-and-minimal-dependency-architecture.md) | Linux `hackrf_sweep` subprocess bench receipt + disconnect/CW test report |
| **Phase 4** | `#1` (offline) | [`01`](foundations/01-rf-channel-physics-and-inverse-limits.md), [`03`](foundations/03-wifi-csi-hardware-and-impairments.md), [`04`](foundations/04-statistical-detection-and-evaluation.md), [`06`](foundations/06-mathematics-time-frequency-and-inverse-theory.md), [`09`](foundations/09-open-source-landscape-and-patterns.md) | Synthetic CSI impairment suite + frozen B1–B4 whole-session evaluation report |
| **Phase 5** | `#1` (bench) | [`01`](foundations/01-rf-channel-physics-and-inverse-limits.md), [`03`](foundations/03-wifi-csi-hardware-and-impairments.md), [`04`](foundations/04-statistical-detection-and-evaluation.md), [`07`](foundations/07-electromagnetism-scattering-and-noise-physics.md), [`09`](foundations/09-open-source-landscape-and-patterns.md) | Multi-day ESP32-S3/C5 cylinder-fixture receipt (FAR CI, FNR, delay, $R_\varnothing$, SRR) |
