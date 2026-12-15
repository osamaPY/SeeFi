# Language Stack & Minimal-Dependency Architecture

> **Epistemic Status & Scope**
> - **Document class:** Systems architecture and programming-language stack evaluation (design-stage only).
> - **Implementation status:** No Rust crates, CLI commands, SDR ingest pipelines, CSI baselines, or UI windows exist yet in this repository. All code snippets in this document are architectural blueprints, not shipped code.
> - **Verification discipline:** Ecosystem release facts, crate dependency graphs, and `hackrf_sweep` wire formats cited below reflect verified upstream documentation as of 2025–2026. Memory-bandwidth, frame-copy latency, lines-of-code (LOC), and transitive crate ranges without a pinned `Cargo.lock` are explicitly labeled as **analytical estimates** rather than host benchmarks.
> - **Grounded in:** [README.md](../../README.md), [docs/research.md](../research.md), [docs/how-wifi-sensing-works.md](../how-wifi-sensing-works.md), and [docs/visual-direction.md](../visual-direction.md).

---

## Executive Summary

**Verdict: Yes — build SeeFi in Pure Rust (Edition 2024), structured strictly as a zero-dependency core (`seefi-core`) and zero-dependency CLI (`seefi-cli`) first, with an isolated, feature-gated native viewer (`seefi-ui`) deferred until Issue #3.**

Rust is not chosen here out of hype or default habit. It is chosen because **SeeFi's hardest engineering risk is not raw FLOPs — it is epistemic drift**: silently letting synthetic data impersonate live radio captures, printing uncalibrated receiver power as `dBm`, smoothing over dropped USB transfers as quiet spectrum, or collapsing a CSI abstention into `"Room Empty"`. Among systems languages with zero runtime/GC overhead, Rust is uniquely capable of encoding those invariants in **zero-cost algebraic types and newtypes** so dishonest states fail to compile rather than slipping into a screenshot.

At the same time, **naïve Rust is not minimal-dependency**. Pulling in `clap` (with `derive`), `serde` (with `derive`), `tokio`, `eframe`/`iced`, and `wgpu` on Day 1 drags in 350–500+ transitive crates, proc-macro host compilers (`syn`/`quote`), multi-shader translators (`naga`), and 45+ second clean builds — violating SeeFi's lean instrument philosophy. Keeping Rust genuinely minimal requires explicit architectural discipline:

1. **Zero external dependencies in `seefi-core` and `seefi-cli`** (pure Rust `std`), covering Issue #2 synthetic generation, `hackrf_sweep` CSV/binary replay parsing, gap/clip detection, deterministic receipt hashing, Issue #1 CSI change-detection baselines, and even **headless bit-exact PNG/PPM/SVG visual acceptance stills**.
2. **Process-isolated hardware adapters** (`std::process::Command` pipes over `hackrf_sweep` and framed serial/pipe CSI bridges) — zero `libusb`, `libhackrf`, or C-SDK FFI inside the core workspace.
3. **Staged native UI (`seefi-ui`)**: start Issue #3 with **Path 3A (`winit` + `softbuffer` + embedded bitmap font or `fontdue`)**, reusing the exact CPU pixel rasterizer already proven in `seefi-cli` for bit-exact live/headless parity, and escalate to a minimal GPU fragment-shader ring texture (**Path 3B**) *only* if measured p99 redraw tail latency on the target host proves CPU blitting insufficient.

---

## 1. Requirements Profile Derived from SeeFi's Core Constraints

Every language and dependency decision must trace back to concrete constraints already established in the repository's research and visual specifications:

| Constraint | Source in Repo | Architectural Implication |
|---|---|---|
| **Deterministic offline DSP & replay core** | [README.md](../../README.md), [research.md](../research.md) | Core logic must run without radio hardware, GPUs, network, or nondeterministic OS state; bit-identical fixtures and receipts across runs and platforms. |
| **Zero runtime / VM / GC jitter** | [visual-direction.md](../visual-direction.md) | Bounded p99 redraw tail latency under sustained replay and live sweep cadence; no garbage-collection stop-the-world stalls, Electron/Chromium multi-hundred-MB RAM footprints, or interpreter startup lag. |
| **Safe parsing of malformed hardware & replay streams** | [research.md](../research.md) | USB disconnects, truncated `hackrf_sweep` rows, non-monotonic timestamps, `NaN`/`Inf` floats, and noisy serial CSI frames must produce typed diagnostics and gap records — never buffer overflows, panics, or silent drops. |
| **Compile-time epistemic separation** | [research.md](../research.md), [how-wifi-sensing-works.md](../how-wifi-sensing-works.md), [visual-direction.md](../visual-direction.md) | `Synthetic` vs. `Replay` vs. `Live`; `Uncalibrated` vs. `Calibrated` power; `Measured` vs. `Clipped` vs. `Gap`; and `ChangeDetected` vs. `NoChangeDetected` vs. `Abstain` must be structurally unmixable. |
| **Linux-first, clean portable replay** | [research.md](../research.md) | Live SDR/CSI qualification targets Linux first (Wayland & X11); offline replay, CLI verification, and desktop inspection should build cleanly on macOS and Windows with no platform-specific build ceremony. |
| **Sharp HiDPI waterfall + trace from $800\times600$ to 4K** | [visual-direction.md](../visual-direction.md) | Integer and fractional HiDPI scaling, crisp tabular numerals, perceptual luminance ramp + monochrome/high-contrast mode, hairline linked cursor, explicit blank gap bands, zero invented interpolation. |
| **Same core for CLI, headless stills, and desktop** | [research.md](../research.md), [visual-direction.md](../visual-direction.md) | Acceptance requires before/after stills, compact/high-contrast stills, and a non-visual textual summary generated from the *exact same* sample pipeline. |
| **Minimal dependency tree & zero cloud/telemetry** | [README.md](../../README.md), [research.md](../research.md), [visual-direction.md](../visual-direction.md) | Auditable dependency graph, fast clean compiles, zero telemetry/network crates, zero recurring costs, zero Python environment rot. |

Notice what is **not** on this list:
- No web browser / SaaS multi-tenant runtime.
- No rich general-purpose form/document layout engine (SeeFi has **one signature instrument screen** with a waterfall, aligned frequency trace, hairline cursor readout, live/freeze button, and compact status strip — not a 40-pane IDE).
- No GPU-accelerated 3D scene graph or ML inference runtime in the spectrum core (Issue #1 explicitly freezes a simple statistical signal-change baseline before any model is even considered).

---

## 2. Head-to-Head Language Stack Evaluation

### 2.1 Comparative Architectural Matrix

| Criterion | 1. Pure Rust (0-Dep Core + Minimal Native UI) | 2. C11 / C23 + SDL3 or Sokol | 3. Zig (0.14–0.17) | 4. C++20/23 (`SDR++` / `inspectrum` lineage) | 5. Hybrid (Rust Core + Python/R Analysis) |
|---|---|---|---|---|---|
| **Memory safety on untrusted streams** | **Compile-time guaranteed** (`#![forbid(unsafe_code)]` in core/CLI) | Manual (UB / buffer overrun surface on CSV/binary parsers) | Runtime checks in `Debug`/`ReleaseSafe`; no borrow checker | Manual / smart-pointer discipline; large UB surface | Core safe in Rust; analysis scripts dynamic |
| **Compile-time epistemic invariants** | **Best-in-class** (newtypes + algebraic `enum` + exhaustive `match`) | Poor (untagged `union`, weak `typedef`, optional switch warnings) | Strong (tagged unions + exhaustive `switch`, weaker zero-cost newtype ergonomics) | Moderate (`std::variant`/`std::visit` verbose; implicit conversions persist) | Strong in core; lost once exported to untyped DataFrames |
| **Deterministic zero-GC latency** | **Yes** | **Yes** | **Yes** | **Yes** | Core yes; Python strictly excluded from hot path |
| **Core dependency count** | **0 external crates** (`std` only) | **0** (libc only) | **0** (`std` only) | 0–3 (often pulls FFTW / Eigen / fmt in practice) | Core 0; Python adds interpreter + NumPy/SciPy/venv rot |
| **Native UI minimal-dep story** | Good if disciplined (`winit`+`softbuffer` ~40–80 transitive OS crates, est.); easy to bloat via `wgpu`/`egui` | **Excellent** (SDL3 3.2.0 or single-header Sokol; note Sokol Linux = X11/XWayland) | Thin (Mach ecosystem or C bindings to SDL3/ImGui/Raylib) | Proven (Dear ImGui+GLFW or Qt6) but heavyweight C++/build deps | Inherits Rust UI story |
| **Cross-platform build ergonomics** | **Excellent** (`cargo test` / `cargo build` anywhere) | Friction across MSVC/Clang/GCC, pkg-config, CMake/Meson | **Excellent** (`zig build` + built-in cross-compiler) | Heavy (CMake, vcpkg/Conan/system libs, ABI drift) | Split toolchain (Cargo + `uv`/venv/conda) |
| **Language & stdlib stability (2025–2026)** | **Rock-solid** (Edition 2024 stabilized in `rustc 1.85`, Feb 2025) | **Rock-solid** (C23 / ISO 9899:2024 published Oct 2024) | **Pre-1.0 churn** (breaking std/I/O/async/build shifts across 0.14–0.17) | Mature standard, fragmented compiler/library adoption | Rust stable; Python packaging/ABI churn |
| **Hardware adapter boundary** | Subprocess pipes (`hackrf_sweep`) = 0 FFI; clean C ABI if ever needed | Direct C `libhackrf` / POSIX `ioctl` native | Strong C interop (`translate-c` replacing `@cImport` in 0.17) | Direct C/C++ SDR libs (`libhackrf`, `SoapySDR`, `VOLK`) | Same as Pure Rust |
| **Clean compile speed** | **Fast for 0-dep core** (<2 s est.); slow (30–60+ s) *if* `wgpu`/`syn` enter | **Instant** (<1–3 s for core + Sokol) | **Very fast** (self-hosted x86_64 backend) | Slow with heavy templates / Qt / ImGui | Fast core; runtime setup overhead for Python |

---

### 2.2 Deep Critique of Each Candidate Stack

#### Stack 1: Pure Rust (Zero-Dep Core + Feature-Gated Minimal Native UI) — **Recommended**
- **Why it excels:**
  - **Algebraic honesty at zero cost:** Rust's `enum` payloads, single-field `#[repr(transparent)]` newtypes, `Result` error propagation, and exhaustive `match` turn SeeFi's scientific integrity rules into compiler errors (Section 3).
  - **Unified zero-ceremony toolchain:** `cargo test`, `cargo clippy`, `cargo fmt`, workspace separation, and built-in unit/integration/benchmark harnesses work identically on Linux, macOS, and Windows with no CMake, pkg-config, or system-package drift for offline replay.
  - **`#![forbid(unsafe_code)]` parser hygiene:** Ingesting arbitrary `hackrf_sweep` CSV lines, packed binary sweep records, or flaky serial CSI bytes cannot trigger heap corruption or out-of-bounds reads.
  - **Edition 2024 maturity:** Rust stabilized Edition 2024 in `rustc 1.85.0` (February 2025) with mature toolchain stability well through 2026 (`rustc 1.100.x`).
- **Honest weaknesses you must actively manage:**
  - **Accidental dependency explosion:** Rust's ecosystem normalizes deep crate trees. Adding `clap` (with `derive`), `serde` (with `derive`), `eframe`, or `iced` pulls in `syn`/`quote`/`proc-macro2`, `wgpu`/`naga`, and 300–500+ transitive crates. Clean builds jump from ~2 seconds to 45–60+ seconds.
  - **OS windowing crates are never "1 crate":** Even the leanest idiomatic Rust windowing stack (`winit` + `softbuffer`) expands on Linux into dozens of transitive crates (`wayland-client`, `wayland-backend`, `x11rb`, `rustix`, `calloop`, `raw-window-handle`, etc.) because Rust replaces dynamic linking to system C windowing libraries with pure-Rust protocol implementations.
  - **GUI ecosystem churn:** Unlike Qt or Win32, Rust has no single settled, decade-old native widget toolkit; major crates (`winit`, `wgpu`, `iced`, `egui`) still ship breaking minor-version upgrades annually. Keeping `seefi-ui` thin and isolated behind a narrow `seefi-core` API insulates the entire scientific engine from GUI churn.

#### Stack 2: C11 / C23 + Minimal Platform Layer (SDL3 or Sokol)
- **Why it's tempting:**
  - **Unmatched minimalism and compile speed:** C23 (`ISO/IEC 9899:2024`, formally published October 31, 2024) brings `nullptr`, `constexpr`, `typeof`, and `_BitInt(N)` while keeping C's tiny compiler footprint. Paired with Andre Weissflog's single-header **Sokol** (`sokol_app.h` + `sokol_gfx.h`) or **SDL3** (`3.2.0` stable released January 21, 2025, featuring native Wayland priority, crisp HiDPI/colorspace handling, and a modern built-in GPU API), you get instant compiles and tiny binaries.
  - Direct zero-bridge access to `libhackrf` and Linux `termios`/`ioctl` headers.
- **Why it loses for SeeFi:**
  - **No type-enforced epistemic boundaries:** C's `typedef float dbfs_t; typedef float dbm_t;` are interchangeable aliases, not distinct types; C unions are untagged; `switch` exhaustiveness is a compiler warning flag rather than a semantic invariant. A rushed UI edit can silently render an `UncalibratedDbfs` value with a `"dBm"` label or forget to handle `Abstain`.
  - **Memory-safety liability on untrusted inputs:** Parsing variable-length CSV lines, length-prefixed binary `hackrf_sweep -B` streams, and corrupted ESP32 CSI frames in C invites subtle off-by-one, integer-overflow, or use-after-free bugs — exactly the class of failure Rust eliminates statically.
  - **Subtle Linux & cross-platform friction:** Upstream `sokol_app.h` still uses X11 (running via XWayland on Wayland desktops, with native Wayland long tracked outside mainline in PR #425), risking fractional-scaling blur on modern Linux HiDPI displays. SDL3 solves Wayland cleanly, but building and bundling SDL3 cleanly across Linux, macOS, and Windows introduces CMake/linker configuration overhead that `seefi-core` doesn't need.

#### Stack 3: Zig (0.14–0.17 Series)
- **Why it's compelling:**
  - Explicit allocators (zero hidden heap allocations), first-class `comptime` SIMD vectors, tagged unions with exhaustive `switch`, built-in cross-compilation (`zig cc`), and fast self-hosted codegen. On epistemic tagged unions, Zig is the closest runner-up to Rust.
- **Why it loses for SeeFi right now:**
  - **Pre-1.0 ecosystem churn:** Across 2025–2026 alone, Zig shipped major breaking changes across `0.14` (March 2025 stdlib renames), `0.15` (August 2025 I/O model overhaul), `0.16` (April 2026 async/coroutine rewrite), and `0.17` (late 2026 build-system overhaul and deprecation of `@cImport` in favor of external `translate-c`). For a long-lived local-first lab instrument that you want to open 18 months later and run `test` without rewriting I/O plumbing, pre-1.0 churn is an unforced maintenance tax.
  - **No compile-time borrow checker:** Zig relies on runtime safety checks (`Debug`/`ReleaseSafe`), which catch many bugs dynamically but do not statically prevent aliasing/use-after-free bugs in concurrent capture/UI ring buffers.
  - **Thin desktop GUI & accessibility story:** Native Zig GUI frameworks (e.g., Mach-based libraries) are still maturing; most real Zig desktop apps wrap C libraries (`SDL3`, `Dear ImGui`, `Raylib`), losing pure-language coherence.

#### Stack 4: C++20/23 (`SDR++` / `inspectrum` Lineage)
- **Why it's the incumbent in SDR:**
  - Proven real-world RF tools live here: **inspectrum** (C++ + Qt 5/6 + FFTW + `liquid-dsp`) excels at offline I/Q inspection; **SDR++** (C++ + Dear ImGui + GLFW + OpenGL + FFTW + VOLK) excels at live wideband multi-hardware SDR reception.
- **Why it is oversized for SeeFi:**
  - **Heavy dependency and build-system gravity:** Qt6, FFTW (GPLv2+ licensing implications if distributed), VOLK, `liquid-dsp`, CMake, and platform package managers create a heavy toolchain footprint completely disproportionate to SeeFi's focused scope (aggregate sweep waterfall + bounded replay + simple statistical CSI tests).
  - **Inherited C++ complexity & UB surface:** High cognitive load to maintain memory safety across multithreaded ingest/render queues, without Rust's clean algebraic data modeling or single-command hermetic builds.

#### Stack 5: Hybrid (Rust Core + Optional Python/R Scripts) vs. Pure Rust End-to-End
- **Where Python must NEVER sit:**
  - Never in the core DSP/replay library, live pipe reader, or interactive waterfall viewer. Python introduces GIL contention, GC pauses, 30–100+ MB interpreter/NumPy/Qt/Matplotlib deployment weight, virtualenv/conda rot, and dynamic typing that erodes epistemic guarantees.
- **The sharp architectural question for Issue #1 (CSI Motion Evaluation):**
  - Should Issue #1's offline held-out session/day statistical evaluation live in Python (NumPy/SciPy) or inside `seefi-cli`?
  - **Recommendation: Put the frozen Issue #1 baseline AND evaluator inside `seefi-core` + `seefi-cli` (Pure Rust), and export standard CSV/JSONL receipts so *any* external tool can audit them.**
  - Why? Because `docs/research.md` requires *"Freeze a simple signal-change baseline, keep complete runs/days together when splitting train and test, and report false alarms per hour, miss rate, latency and unknown rate."* Computing rolling variance, CUSUM, top-eigenvalue correlation ratios, session-grouped holdout splits, and exact ROC/latency/abstention tables takes **<500 lines of deterministic, zero-dep Rust**. Putting that inside `seefi-cli` guarantees:
    1. **Zero Python dependency** to reproduce every number in the repository (`cargo run -- csi-eval ...`).
    2. **Zero training/evaluation skew** — the exact same Rust baseline code that runs offline evaluation runs live if a qualified link is ever tested.
    3. **Full interoperability without lock-in** — because `seefi-cli` emits clean RFC-4180 CSV and JSONL receipts, a researcher can inspect or plot them in Python, R, Julia, DuckDB, or `gnuplot` ad hoc without polluting the repo's dependency tree.

---

## 3. Type-Driven Epistemic Honesty: Why Rust Uniquely Fits SeeFi

SeeFi's core promise ([docs/research.md](../research.md), [docs/how-wifi-sensing-works.md](../how-wifi-sensing-works.md), [docs/visual-direction.md](../visual-direction.md)) is **scientific honesty made structural**. Below are three concrete Rust 2024 type patterns that turn SeeFi's ethical and physical boundaries into compile-time proofs at **zero runtime memory or CPU cost**.

### 3.1 Physical Units & Uncalibrated vs. Calibrated Power

`docs/visual-direction.md` states: *"A tuned unitless/dBFS-like level is not absolute dBm unless calibrated and documented."* In C or Python, both are bare `float`s — nothing stops a formatter from appending `" dBm"` to raw `hackrf_sweep` output. In Rust, distinct `#[repr(transparent)]` newtypes compile down to identical `u64`/`f32` machine registers while making unit confusion a hard compile error:

```rust
/// Exact integer frequency in Hertz (avoids cumulative f32/f64 bin-edge drift).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct Hz(pub u64);

/// Monotonic timestamp in nanoseconds from session start or steady clock.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct MonotonicNs(pub u64);

/// Relative receiver power (e.g., HackRF uncalibrated sweep bin level).
/// Intentionally has NO conversion to `CalibratedDbm` without a `CalibrationRecord`.
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(transparent)]
pub struct UncalibratedDbfs(f32);

impl UncalibratedDbfs {
    /// Rejects NaN and +/-Inf at the parser boundary.
    pub fn new(raw: f32) -> Option<Self> {
        raw.is_finite().then_some(Self(raw))
    }
    pub fn as_f32(self) -> f32 { self.0 }
}

/// Power tied to a documented, hash-addressed bench calibration reference.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CalibratedDbm {
    value: f32,
    calibration_id: CalibrationId,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PowerLevel {
    /// Must be displayed as "dB (uncalibrated)" or "dBFS-rel", never "dBm".
    Uncalibrated(UncalibratedDbfs),
    /// Only constructible via a documented calibration transform.
    Calibrated(CalibratedDbm),
}
```

### 3.2 Provenance, Sample Validity, and Explicit Time Gaps

`docs/visual-direction.md` requires: *"Clearly label Synthetic, Replay, and Live using words... A true blank band with labeled time shows a missing acquisition window; it does not mean the radio was quiet... Show what was resampled or clipped."*

Furthermore, upstream `hackrf_sweep` has an important operational quirk verified in `hackrf_sweep.c`: CSV output carries per-transfer (or `-n` per-sweep) wall-clock timestamps, whereas binary `-B` output **omits timestamps entirely**. Encoding `TimestampProvenance` directly in the type system guarantees we never silently treat host pipe arrival jitter as a hardware-disciplined clock:

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceKind {
    Synthetic {
        fixture_id: &'static str,
        seed: u64,
    },
    Replay {
        input_sha256: [u8; 32],
        original_format: ReplayFormat,
    },
    Live {
        adapter: LiveAdapterKind,
        /// Visible hardware/session identifier; never implies calibrated truth.
        device_label: String,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TimestampProvenance {
    /// Embedded by the recording or vendor tool (e.g., `hackrf_sweep` CSV).
    SourceEmbedded,
    /// Synthesized on host pipe receipt (e.g., `hackrf_sweep -B`); clock jitter possible.
    HostArrival { clock_uncertain: bool },
    /// Deterministic synthetic fixture clock.
    FixtureSynthetic,
}

/// Every frequency bin distinguishes measured energy from ADC clipping and missing data.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum BinSample {
    Measured(PowerLevel),
    /// Saturation/clipping must be rendered distinctly and reported in summaries.
    Clipped(PowerLevel),
    /// Missing bin (e.g., partial sweep or corrupted parse); NEVER coerced to -120 dB.
    Missing,
}

/// Timeline rows explicitly separate valid sweeps from acquisition gaps.
#[derive(Clone, Debug, PartialEq)]
pub enum TimelineEntry {
    Sweep(SweepRow),
    Gap {
        start: MonotonicNs,
        end: MonotonicNs,
        reason: GapReason,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GapReason {
    DeliberateFixtureGap,
    NonMonotonicTimestamp,
    AcquisitionTimeout,
    IngestBackpressureDrop { dropped_records: u32 },
    DeviceDisconnected,
    GainOrConfigChanged,
}
```

Because `TimelineEntry` is an `enum`, **every renderer** (CPU waterfall blitter, SVG exporter, ANSI terminal preview, and non-visual textual summary) **must exhaustively handle `TimelineEntry::Gap`** — it is syntactically impossible to accidentally interpolate across a dropped capture window.

### 3.3 Issue #1 CSI Motion Verdicts: Unrepresentable Overclaiming

`docs/how-wifi-sensing-works.md` establishes strict boundaries for Issue #1: *"For the first UI there are only two distinct displays: spectrum, and change detected / no change detected / unavailable for a qualified local link... Stillness must not be labelled empty."*

```rust
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum MotionVerdict {
    /// Statistically significant link-change excursion relative to frozen baseline.
    ChangeDetected {
        statistic: f64,
        threshold: f64,
        detection_latency_ms: u32,
    },
    /// Within baseline envelope. Domain invariant: NEVER rendered as "Empty".
    NoChangeDetected {
        statistic: f64,
        threshold: f64,
    },
    /// Measurement cannot support a defensible binary call; never collapsed to NoChangeDetected.
    Abstain(AbstainReason),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AbstainReason {
    LinkNotQualified,
    PacketLossExceeded,
    TimestampJitterExceeded,
    OffSessionInterferenceUnbounded,
    HardwareGainOrRateChanged,
    InsufficientBaselineWindow,
}
```

Every downstream consumer — CLI evaluator, JSONL receipt writer, and any future UI strip — must `match verdict` across all three variants. You cannot compute a "false alarm rate" without explicitly seeing `Abstain` and reporting abstention rate alongside miss rate and false alarms per hour.

### 3.4 How This Compares Across Candidate Languages

- **C11/C23:** `typedef` creates transparent aliases rather than distinct types (`dbfs_t` and `dbm_t` silently interconvert); unions are untagged and unchecked; `switch` exhaustiveness is a compiler warning rather than a language invariant.
- **C++20/23:** Strong wrapper classes and `std::variant`/`std::visit` can approximate these patterns, but with substantially higher boilerplate, implicit-conversion pitfalls, and no static lifetime/aliasing safety on shared ingest buffers.
- **Zig:** Tagged unions (`union(enum)`) and exhaustive `switch` match Rust closely on sum-type ergonomics, making Zig the closest runner-up on epistemic modeling — but Zig currently lacks Rust's 1.0 stability guarantee and compile-time borrow-checked memory safety.

---

## 4. The Minimal-Dependency Rust Blueprint (Practical Dependency Audit)

### 4.1 Workspace Architecture & Isolation Boundary

```mermaid
flowchart TD
    subgraph Workspace["RoomWave / SeeFi Cargo Workspace"]
        Core["seefi-core (0 external deps, forbid unsafe)\nUnits, Provenance, Synthetic Fixtures,\nHackRF Parser, Gap Detector, CSI Baselines,\nRGBA Rasterizer, Stored-PNG/PPM/SVG, SHA-256"]
        CLI["seefi-cli (0 external deps, forbid unsafe)\nstd::env::args_os Parser, Textual Summaries,\nANSI Preview, Headless Visual Stills,\nReceipt Emitter, CSI Holdout Evaluator"]
        UI["seefi-ui (Deferred to Issue #3, opt-in)\nPath 3A: winit + softbuffer + bitmap/fontdue\n(Escalation gate -> Path 3B GPU only if measured)"]
    end

    subgraph ExternalProcesses["Optional Process-Isolated Adapters (Zero FFI in Core)"]
        HackRF["hackrf_sweep subprocess\n(Receive-only CSV / -B stdout pipe)"]
        ESP["ESP32 CSI Bridge\n(Framed serial / stdin pipe)"]
    end

    CLI --> Core
    UI --> Core
    HackRF -. "std::process::Command stdout pipe" .-> CLI
    HackRF -. "std::process::Command stdout pipe" .-> UI
    ESP -. "Bounded framed pipe" .-> CLI
```

The workspace splits cleanly so anyone cloning the repo to run offline replay, verification tests, or Issue #1 statistical benchmarks builds **only** `seefi-core` + `seefi-cli` with **zero crates downloaded from crates.io**.

---

### 4.2 Layer 1: `seefi-core` (Target: **0 External Dependencies** on Day 1)

A common misconception is that zero-dependency Rust means reinventing huge libraries poorly. For SeeFi's actual Issue #2 and Issue #1 scope, every required primitive is compact, self-contained, and *easier to audit in pure Rust than to maintain across transitive crates*:

| Subsystem in `seefi-core` | What It Does | Zero-Dep Implementation | Analytical LOC Est. |
|---|---|---|---|
| **Epistemic Domain Model** | `Hz`, `MonotonicNs`, `PowerLevel`, `SourceKind`, `BinSample`, `TimelineEntry`, `MotionVerdict` | Pure `std` types & validated constructors | ~250 LOC |
| **Deterministic Fixture Generator** | Single canonical Issue #2 synthetic fixture (steady narrowband tone, known hop, nearby bursts, weak signal near noise floor, deliberate gap, seeded Gaussian noise) | PCG64 or Xoshiro256++ PRNG + Box-Muller transform | ~220 LOC |
| **`hackrf_sweep` Parser** | Ingests CSV (`date, time, hz_low, hz_high, hz_bin_width, num_samples, dB...`) and `-B` binary (`u32 len, u64 lo, u64 hi, f32[]`), stitches interleaved quarter-FFT sub-records, detects non-monotonic timestamps & gaps | Zero-copy byte/slice parsing (`std::io::BufRead`) | ~350 LOC |
| **Waterfall & Trace Framebuffer Rasterizer** | Perceptual navy→teal→ivory/amber LUT + monochrome high-contrast LUT, ring-buffer row layout, hairline cursor, gap-band hatching/blanking, aligned top frequency trace, embedded crisp 8×16 / 16×32 tabular glyph blitter | Pure `u32` (`0x00RRGGBB`) pixel canvas shared identically by CLI stills and Path 3A live UI | ~450 LOC |
| **Headless Still & Vector Exporters** | Standards-compliant **stored-DEFLATE PNG** (PNG signature + `IHDR` + uncompressed `BTYPE=00` zlib/DEFLATE `IDAT` + `IEND` + IEEE CRC-32 + Adler-32), **PPM (`P6`)**, and crisp **SVG** trace plots | Pure `std::io::Write` (~100 LOC PNG, ~15 LOC PPM, ~80 LOC SVG) | ~200 LOC |
| **Deterministic Receipt & Hashing** | FIPS 180-4 SHA-256 fixture/input fingerprinting + canonical escaped JSONL/CSV receipt emitter (no `serde`/`syn` proc-macro tree) | Pure Rust byte formatter + SHA-256 | ~220 LOC |
| **Issue #1 CSI Baselines** | Welford streaming variance, rolling variance ratio, two-sided Page CUSUM, small-matrix Jacobi symmetric eigensolver for top-eigenvalue subcarrier correlation, whole-session/day holdout splitter | Pure Rust `f64` math (no BLAS/LAPACK needed for $N \le 64$ subcarriers) | ~350 LOC |
| **Optional Small-N FFT (if ever needed)** | Iterative radix-2 Cooley-Tukey FFT + Hann window for synthetic I/Q tests | Pure Rust `f32`/`f64` complex ops | ~120 LOC |

**Total analytical estimate for `seefi-core`:** ~2,000–2,200 LOC of `#![forbid(unsafe_code)]`, **0 external crates**, clean build in **~1–2 seconds** (analytical estimate on modern desktop hardware), and zero crates.io supply-chain exposure.

> **When to add `rustfft`?**
> `seefi-core` does **not** need an external FFT crate for `hackrf_sweep` replay (because `hackrf_sweep` already outputs power-spectral-density bins) or for Issue #1 CSI baselines. If a future phase ingests raw wideband HackRF I/Q samples at 20 MS/s in real time, add **one feature-gated crate**: `rustfft` (v6.4.x; optionally `realfft` v3.5.x for real-only signals) behind `--features simd-fft`. Verified upstream direct dependencies of `rustfft` are small, pure-Rust, proc-macro-free crates (`num-complex`, `num-traits`, `num-integer`, `strength_reduce`, `transpose`, `primal-check`), with automatic AVX/SSE/NEON SIMD dispatch.

---

### 4.3 Layer 2: `seefi-cli` (Target: **0 External Dependencies**)

Why avoid `clap` in `seefi-cli`?
Verified upstream dependency analysis shows that `clap` with its idiomatic `features = ["derive"]` pulls in `clap_derive` → `syn` (often with `"full"` features), `quote`, and `proc-macro2`. Because procedural macros compile as host artifacts on the critical path before crate compilation begins, they dominate clean compile time and expand the dependency tree by dozens of crates just to parse 5–6 subcommands. Even `clap`'s non-derive builder API still pulls multiple helper crates (`clap_builder`, `clap_lex`, `anstyle`, etc.).

For SeeFi's focused CLI surface (`synth`, `replay`, `inspect`, `render`, `bench`, and later `csi-eval`), a clean hand-rolled `std::env::args_os` parser is **~150 LOC**, compiles instantaneously, gives total control over `--help` copy and exit codes, and stays at **0 external dependencies**.

What `seefi-cli` delivers immediately in Issue #2 (before writing a single line of desktop windowing code):
1. **Deterministic synthetic fixture generation & CSV/JSONL receipt emission.**
2. **Bounded `hackrf_sweep` CSV and `-B` replay validation** (verifying known peak detection, non-monotonic timestamp rejection/gap marking, clipping detection, and disconnect handling).
3. **Headless visual acceptance artifacts** straight from `seefi-core`'s rasterizer: hero view PNG, paused hop/gap readout PNG, compact $800\times600$ PNG, high-contrast monochrome PNG, SVG trace, and the **matched non-visual textual summary** from the exact same sample buffer.
4. **ANSI/Unicode half-block (`▀`/`▄`) 24-bit color terminal waterfall preview** (~80 LOC of ANSI escape sequences to `stdout`) for headless Linux/SSH bench diagnostics with zero `crossterm`/`ratatui` dependencies.

---

### 4.4 Layer 3: `seefi-ui` (Deferred to Issue #3 — Minimal Native Rendering Comparison)

`docs/visual-direction.md` sets the bar clearly:
> *"Start with the simplest native rendering approach that fits one dependency-light Rust core. No new rendering library, model, radio hardware purchase, startup screen, or broad desktop framework commitment without proving why existing primitives aren't enough."*

SeeFi's signature screen is architecturally **a scientific raster instrument, not a form app**:
- 85%+ of the viewport is a scrolling 2D waterfall + aligned 1D frequency trace.
- Overlay geometry is tiny and crisp: hairline frequency/time cursor, axis ticks, tabular numeric readout, compact status strip (`Synthetic | Replay | Live`, units, scale bounds, gap count), and one clear `Live / Freeze` (`Space`) toggle.

Below is an honest comparison of the **three viable minimal Rust native UI paths** for Issue #3.

#### Comparative Table: Rust Native UI Paths (2025–2026 Ecosystem Reality)

| Dimension | Path 3A: Pure CPU Framebuffer (`winit` + `softbuffer` + bitmap/fontdue) | Path 3B-1: Minimal OpenGL (`winit` + `glutin` + `glow`) | Path 3B-2: Modern GPU (`winit` + `wgpu`) | Path 3C-1: `egui` / `eframe` (`glow` or `wgpu`) | Path 3C-2: `iced` (`wgpu` + `cosmic-text`) | Path 3C-3: `sdl3` (`sdl3-sys` / `sdl3` C lib) |
|---|---|---|---|---|---|---|
| **Transitive Rust crate footprint** | **Lowest idiomatic cross-platform Rust** (~40–80 crates on Linux for Wayland/X11, fewer on Win32; *analytical est.*) | Medium (~80–150 crates; adds `glutin`, `glutin-winit`, `glow`, EGL/GLX/WGL; *analytical est.*) | Heavy (~250–400+ crates; pulls `naga` shader compiler + Vulkan/Metal/DX12 backends) | Heavy (~300–500+ with `wgpu`; leaner with `glow`, still ~150–250+ est.) | Very heavy (~350–500+ crates; `wgpu` + `cosmic-text` + widget stack) | Tiny Rust crate count (~5–15), **but links large C library (`libSDL3`)** |
| **Clean release compile time** *(analytical/ecosystem ranges)* | **Fast** (~6–15 s) | Moderate (~12–25 s) | Slow (**30–60+ s**) | Moderate–Slow (20–60+ s) | Slow (**35–60+ s**) | Fast if system `libSDL3` installed; slow + needs CMake if built from source |
| **Stripped + LTO binary size** *(verified ecosystem ranges / est.)* | **~1.5–3 MB** *(est.)* | ~2–4 MB *(est.)* | ~6–10 MB *(est.)* | **~8–11 MB** *(verified range)* | **~9–12 MB** *(verified range)* | ~1–2 MB dyn-linked (+ system `libSDL3`), ~4–6 MB static *(est.)* |
| **Live/Headless bit-exact parity** | **100% bit-exact** (exact same `seefi-core` CPU blitter) | No (GPU driver/MSAA/driver variance) | No (backend-specific GPU rasterization) | No | No | No |
| **GPU/driver failure surface** | **Zero** (works over headless VM, old ThinkPads, Wayland/X11 without Vulkan/GL) | OpenGL 3.3 / GLES3; **deprecated on macOS**, Wayland EGL quirks | Best GPU portability (Vulkan/Metal/DX12), driver complexity remains | Inherits `glow` or `wgpu` | Inherits `wgpu` | Mature (SDL 3.2.0 native Wayland + GPU API + 2D fallback) |
| **4K 120 Hz + live scale scrubbing** | **Weak point** (CPU re-map + 33 MB SHM upload can spike p99) | **Effortless** (<0.3 ms LUT fragment shader) | **Effortless** (<0.3 ms LUT fragment shader) | Good (via custom GPU texture callback) | Good (via `Shader` widget) | **Effortless** (SDL3 GPU API) |
| **HiDPI & Linux Wayland** | **Strong** (`winit` 0.30/0.31 native fractional Wayland + `softbuffer` 0.4) | Good (with Wayland EGL care) | Strong (`winit`) | Strong (`winit` via `eframe`) | Strong (`winit`) | **Strong** (SDL 3.2 prioritizes native Wayland & HiDPI) |
| **Accessibility (AT-SPI / UIA / NSAccessibility)** | **Manual** (requires adding `accesskit_winit` or `accesskit_xplat` + CLI text summaries) | Manual (`accesskit_winit`) | Manual (`accesskit_winit`) | **Built-in** (`AccessKit` integration) | Partial / evolving | Manual |

*(Note on `minifb` and `pixels` and `macroquad`: **`minifb` v0.29** bundles its own legacy windowing backend and has documented Wayland/HiDPI fractional scaling and mouse-offset quirks, making `winit` + `softbuffer` strictly better for Linux-first HiDPI work. **`pixels`** looks minimal by API but pulls in **`wgpu`** underneath, paying full `wgpu` compile/dependency cost while still giving you only a CPU-uploaded pixel buffer — worst of both worlds. **`macroquad`** keeps binaries small (~2–4 MB stripped+LTO) via direct OpenGL, but targets games rather than crisp desktop HiDPI instruments and lacks Wayland/accessibility desktop polish.)*

---

#### Deep Dive: Quantifying Path 3A (`winit` + `softbuffer`) CPU Framebuffer Performance

Can a pure-CPU framebuffer really drive a razor-sharp 60 Hz waterfall without breaking a sweat? Let's do the exact **analytical memory-bandwidth calculation** (explicitly analytical estimates, to be verified on the target host in Issue #3):

`softbuffer` presents a flat `&mut [u32]` (`0x00RRGGBB`, **4 bytes/pixel**). To avoid shifting megabytes of history every time a new sweep row arrives, `seefi-core` maintains a **pre-mapped pixel ring buffer** of `H` rows × `W` columns alongside the backing `f32`/`BinSample` ring buffer:
- **On new sweep row arrival:** Map **1 single row** (`W` bins) through a 256-entry precomputed `[u32; 256]` palette LUT (`~2,560` lookups $\approx 5\text{ }\mu\text{s}$), write it into `ring[head]`, decrement `head = (head + H - 1) % H` (so newest always sits at the top!).
- **On frame present:** Copy `ring[head..H]` then `ring[0..head]` into `softbuffer` using **two contiguous `copy_from_slice` (`memcpy`) calls**, then overlay the aligned frequency trace, hairline cursor, and text directly onto the slice.

| Viewport (Physical Pixels) | Framebuffer Size (`u32`, 4 B/px) | 60 Hz Sustained Scroll Traffic | Analytical `memcpy` Time (@ 20 GB/s eff.) | Verdict for Path 3A (CPU Blitter) |
|---|---|---|---|---|
| **Compact $800 \times 600$ (1× DPI)** | `1.92 MB` (`1.83 MiB`) | `115.2 MB/s` | **~0.10 ms** | **Trivial** — fits entirely inside L2/L3 cache; <1% of 16.67 ms budget. |
| **FHD $1920 \times 1080$ (1× DPI)** | `8.29 MB` (`7.91 MiB`) | `497.7 MB/s` | **~0.41 ms** | **Very comfortable** — ample headroom for compositor upload + trace/text overlay. |
| **QHD $2560 \times 1440$ (e.g., $1280\times720$ @ 2× HiDPI)** | `14.75 MB` (`14.06 MiB`) | `884.7 MB/s` | **~0.74 ms** (+ ~1–3 ms SHM compositor upload) | **Comfortable at 60 Hz** during normal streaming; watch interactive `min_dB`/`max_dB` scrubbing. |
| **4K UHD $3840 \times 2160$ @ 60 Hz** | `33.18 MB` (`31.64 MiB`) | `1.99 GB/s` | **~1.66 ms** (+ ~3–8 ms SHM upload) | **Borderline** — normal streaming workable, but dragging dynamic-range sliders remaps 8.3M `f32` bins per frame (~4–10 ms single-threaded). |
| **4K UHD $3840 \times 2160$ @ 120 Hz** | `33.18 MB` (`31.64 MiB`) | `3.98 GB/s` | **~1.66 ms** out of 8.33 ms budget | **Trigger for Path 3B (GPU shader)** — SHM upload + LUT remapping will breach 8.33 ms p99 tail latency. |

**Font Rendering Tradeoff inside Path 3A:**
- **Option A — Embedded Pre-Baked Tabular Coverage Atlas (0 extra crates):** Pre-render an open-licensed monospace/tabular instrument font (e.g., Inter/JetBrains Mono/IBM Plex Mono tabular ASCII subset + `±µΔ°`) at discrete HiDPI scales (1×, 1.5×, 2×) into a compact ~40 KB Rust `const` coverage table. Zero font-parsing crates, identical glyph pixels in `seefi-cli` stills and `seefi-ui`.
- **Option B — `fontdue` (v0.9, 1 required dep `ttf-parser`):** Pure-Rust, `no_std`+`alloc`, blazingly fast glyph rasterizer with arbitrary fractional scale factors (`1.25×`, `1.5×`, `1.75×`, `2.0×`) and zero `harfbuzz`/`freetype`/C dependencies (keep its `parallel` feature disabled so `rayon`/`hashbrown` are not pulled in).
- **Recommendation:** Start `seefi-core` headless stills with **Option A** (0 deps); allow **Option B (`fontdue`, default-features-off)** behind a feature flag in `seefi-ui` if fractional HiDPI typography on Linux Wayland or Windows 125%/150% displays looks noticeably sharper.

#### Staged Graduation Policy (From 0-Dep CLI to Measured GPU Only If Proven)

1. **Stage 1 (Issue #2 — Now):** Ship **0-dep `seefi-core` + 0-dep `seefi-cli`**. Prove the exact visual grammar (`docs/visual-direction.md`) via headless bit-exact PNG/PPM/SVG acceptance stills and matched non-visual textual summaries.
2. **Stage 2 (Issue #3 — First Desktop Window):** Build `seefi-ui` on **Path 3A (`winit` + `softbuffer`)**, directly presenting `seefi-core`'s framebuffer. Wire keyboard shortcuts (`Space` freeze, arrow/drag cursor, `G` grayscale toggle, scale lock) and ship the exact same non-visual summary stream.
3. **Stage 3 (Measured Escalation Gate — Never Speculative):** Run the acceptance latency harness mandated by [docs/visual-direction.md](../visual-direction.md) (`first meaningful frame`, `p99 redraw tail latency under sustained replay`, and `zoom/scale-scrub responsiveness` on the named host).
   - If Path 3A clears **p99 < 16.6 ms** at 60 Hz on the target HiDPI host (and interactive scrubbing feels instantaneous), **stop there** — bank the simplicity, zero GPU driver bugs, and bit-exact CI screenshot regression testing forever.
   - If measured p99 breaches budget on 4K / 120 Hz or continuous scale-scrubbing, swap *only* the backend inside `seefi-ui` to **Path 3B** (upload 1 single `f32` row per sweep into a circular GPU texture and apply `min_dB`/`max_dB`/palette LUT in a 25-line fragment shader via `glow` or `wgpu`). Because `seefi-core` owns all data, gap tracking, cursor math, and state transitions, the swap is localized exclusively to `seefi-ui`.

---

## 5. Hardware Adapter Strategy: Zero FFI Bloat & Fault Isolation

[docs/research.md](../research.md) sets an explicit hardware boundary:
> *"If live ingest is later qualified, prefer the existing vendor output as an optional input over a USB binding or new firmware. No transmit path, packet content decoding, or live storage by default."*

Rust's standard library makes this architecture extraordinarily clean via **process-isolated pipes (`std::process::Command` with `Stdio::piped()`)**:

### 5.1 Receive-Only `hackrf_sweep` Subprocess Adapter

Instead of linking `libusb-1.0` + `libhackrf` + `bindgen` (which drags `clang`/LLVM headers into builds and lets a USB driver crash take down the viewer), SeeFi invokes the vendor-installed `hackrf_sweep` binary as an isolated child process:

- **Why subprocess isolation beats FFI:**
  1. **Zero C/USB dependencies in Cargo** — offline builds require zero system libraries (`libusb-dev`, `libhackrf-dev`).
  2. **Compile-time receive-only guarantee** — SeeFi never links transmit functions (`hackrf_start_tx`); it only consumes read-only spectral aggregates from `stdout`.
  3. **Fault containment** — if USB is yanked or `hackrf_sweep` aborts, `stdout` hits `EOF` and `child.try_wait()` returns an exit status. `seefi-core` cleanly emits `TimelineEntry::Gap { reason: GapReason::DeviceDisconnected, .. }` and transitions the UI status strip to **Unavailable** without crashing or losing the frozen buffer.
  4. **Exact replay symmetry** — `hackrf_sweep` stdout and a saved local bench capture file implement the exact same `std::io::BufRead` trait! Live ingest and offline replay run through the **exact same parser**.

- **Critical `hackrf_sweep` wire-format nuances handled in `seefi-core`:**
  - **CSV mode** (`date, time, hz_low, hz_high, hz_bin_width, num_samples, dB, dB, ...`): human-auditable and includes timestamps. Pass `-n` (supported since HackRF release `2024.02.1`) when available to keep one consistent timestamp across sub-blocks of a single sweep; when absent, handle mid-sweep timestamp progression honestly rather than dropping rows.
  - **Binary mode (`-B`)**: writes length-prefixed records (`u32 record_length`, `u64 hz_low`, `u64 hz_high`, `f32[num_fft_bins / 4]`), emitting two interleaved quarter-FFT sub-records per 20 MHz tuning step (`[f, f + 5 MHz]` and `[f + 10 MHz, f + 15 MHz]`) to discard the LO DC spike and filter roll-off edges. Crucially, **`-B` omits timestamps** — so our parser explicitly tags those rows `TimestampProvenance::HostArrival { clock_uncertain: true }` and records arrival time on the reader thread.
  - **Explicit backpressure accounting:** The reader thread feeds the core/UI through a bounded `std::sync::mpsc::sync_channel`. If the consumer ever falls behind, the reader drops whole sweep records *loudly* and sends a `GapReason::IngestBackpressureDrop { dropped_records }` marker — never silently stalling USB reads into unbounded RAM growth and never pretending no sweep was lost.

### 5.2 Issue #1 ESP32 CSI Adapter Boundary

For the separate Issue #1 motion experiment, keep the exact same separation:
- `seefi-core` parses a minimal, versioned **newline-delimited or COBS-framed CSI record stream** (`timestamp_us`, `seq`, `rssi`, `channel`, `subcarrier_i_q[]`, `gain_flags`) from any `BufRead`.
- Live capture reads either from a stdin pipe (e.g., `espressif/esp-csi` serial monitor / `stty` + `/dev/ttyUSB0`) or a tiny, isolated Linux-only `seefi-serial` helper binary/crate — keeping serial OS ioctls completely out of `seefi-core` and `seefi-cli`.

---

## 6. Supply-Chain & Dependency Governance Rules

Minimal dependencies don't happen by good intentions; they happen by **mechanical gates enforced in CI and `Cargo.toml`**.

### 6.1 Concrete Dependency Budget Table

| Workspace Member / Feature | Direct External Crates Budget | Transitive Crate Ceiling (Linux `x86_64`) | Proc-Macros Allowed? | `unsafe` Policy |
|---|---|---|---|---|
| **`seefi-core` (default)** | **0** | **0** | **Never** | `#![forbid(unsafe_code)]` |
| **`seefi-cli` (default)** | **0** | **0** | **Never** | `#![forbid(unsafe_code)]` |
| `seefi-core` (`--features simd-fft`, future optional) | **1** (`rustfft`) | $\le 10$ | Never | Upstream audited only |
| `seefi-core` (`--features png-compress`, optional) | **1** (`png`) | $\le 15$ | Never | Upstream audited only |
| **`seefi-ui` (Issue #3, Path 3A: `winit` + `softbuffer`)** | **2–3** (`winit`, `softbuffer`, optional `fontdue`) | **$\le 95$** *(verify exact count on first `Cargo.lock` and lock ceiling)* | Only if strictly required by OS windowing crate | Isolated to `softbuffer` / `winit` boundary |
| `seefi-ui` (`--features accesskit`, optional) | +2 (`accesskit`, `accesskit_winit`/`accesskit_xplat`) | Documented delta on adoption | Audited only | Upstream audited only |
| `seefi-ui` (Path 3B GPU escalation — *only if Path 3A fails measured latency gate*) | +`glow`/`glutin` or `wgpu` | Explicitly justified by benchmark report | Audited only | Upstream audited only |

### 6.2 Hard Governance Rules

1. **Commit `Cargo.lock` from Commit #1:** Every workspace build and CI check runs with `--locked` so transitive graphs never drift silently.
2. **Zero Proc-Macro Policy in Core & CLI:** Ban `syn`, `quote`, `proc-macro2`, `serde`, `clap`, `tokio`, `reqwest`, and `hyper` from `seefi-core` and `seefi-cli`. Every core/CLI crate must be pure, readable Rust with zero networking capability.
3. **CI Dependency Ceiling Gate:** Run `cargo tree -p seefi-core --edges normal` and `cargo tree -p seefi-cli --edges normal` in CI and assert **0 external crates**. For `seefi-ui`, record the exact `cargo tree --prefix none | sort -u | wc -l` count per target triple and fail PRs that bump the ceiling without a written ADR.
4. **Explicit Cargo Release Profile:** Configure workspace `Cargo.toml` with `edition = "2024"`, pinned `rust-version` (MSRV $\ge$ `1.85`), and a tuned release profile (`lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`) while keeping fast dev incremental builds (`opt-level = 1` or `2` only on DSP hot loops if ever needed).
5. **No Silent Feature Creep:** Any new external dependency must pass a 3-question gate: *(a) Can this be written cleanly and safely in <250 LOC of `std` Rust? (b) Does it introduce C toolchains, proc-macros, or network crates? (c) What exact measured bottleneck or platform defect does it solve?*

---

## 7. Final Recommendation & High-Leverage Decisions Needed

### The Recommended Stack in One Sentence

> **Pure Rust (Edition 2024): build `seefi-core` (0 deps) and `seefi-cli` (0 deps) first to deliver Issue #2's synthetic fixture, `hackrf_sweep` replay, headless visual acceptance stills, and Issue #1's reproducible CSI evaluation; then add a thin `seefi-ui` on `winit` + `softbuffer` for Issue #3, keeping hardware behind zero-FFI subprocess pipes and escalating to a GPU shader only if measured host p99 latency demands it.**

### 3 High-Leverage Stack Questions Before Writing Code

1. **Primary daily-driver & target OS:** Will you primarily develop and test the first desktop viewer on **Linux (Wayland or X11)**, **Windows**, or **macOS**? *(Offline `seefi-core`/`seefi-cli` are identical everywhere, but knowing your primary desktop host tells us which display backend — Wayland fractional HiDPI vs. Win32 vs. Cocoa — to verify first in Issue #3 and how to wrap optional `hackrf_sweep` subprocess tests.)*
2. **Strict 0-dep purism vs. 2–3 surgical pure-Rust crates:** For `seefi-core` and `seefi-cli`, do you want **strictly 0 external crates** (hand-rolled arg parser, stored-DEFLATE PNG/PPM/SVG, embedded tabular bitmap font, pure-Rust stats), or are you happy allowing **2–3 small, audited, proc-macro-free crates** when they polish output (specifically `fontdue` for arbitrary fractional-DPI typography, `png` for smaller compressed stills, and later `rustfft` if raw I/Q is ever added)?
3. **Custom instrument canvas vs. turnkey toolkit for Issue #3:** When we reach the desktop viewer (Issue #3), do you prefer building a **minimal custom instrument canvas** (`winit` + `softbuffer` — ~1,000–1,500 LOC of tailored UI code, tiny deps, zero GPU bugs, and bit-exact headless/live parity) or trading a larger dependency tree for **`egui`/`eframe`** (on `glow`) to get faster widget controls and out-of-the-box `AccessKit` screen-reader support?
