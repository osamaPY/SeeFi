# SeeFi

**Look, ma, no camera.** A local-first, pure-Rust 2D + 3D radio physics and Wi-Fi sensing workstation (`pueo-labs/SeeFi`, formerly `roomwave`).

![SeeFi canonical synthetic spectrum waterfall and aligned 1D trace](docs/assets/hero.png)

> *Deterministic offline **`SYNTHETIC`** acceptance fixture (`seefi_canonical_v1`: `1,024` bins @ `78.125 kHz` × `320` slots @ `50 ms`) rendered directly by zero-dependency `seefi-core` (anti-aliased SDF geometric typography, `seefi-radio-light` Oklab luminance ramp, derived `MAX-HOLD` whisper contour, calibrated right-margin colorbar with noise-floor caret, steady & hopping narrowband carriers, wideband OFDM-like bursts, `+5 dB` weak track, and an explicit matte hatched gap band). Synthetic fixtures are never evidence of a physical sensor.*

## Physically Honest 3D RF Visualization Modes (Pure Rust, Zero GPU Crates)

Press **`1`–`5`** in `seefi-ui` to switch live between the 2D Studio Spectrum and all four pure-Rust 3D radio physics engines (360° mouse-drag orbit, scroll zoom, live animation, zero camera training or fake human silhouettes):

| 3D Topographic Spectral Landscape (Key `2`) | 3D Through-Wall Radio Tomographic Imaging (Key `3`) |
|---|---|
| ![SeeFi 3D spectral terrain](docs/assets/terrain-3d.png) | ![SeeFi 3D through-wall RTI room heatmap](docs/assets/rti-through-wall-3d.png) |
| Peak-preserving `(Freq × Time × Power)` topography with carved unbridged gap canyons (works with **1 SDR** or offline replay). | Exact Wilson–Patwari Tikhonov-MAP Cholesky inverse solver across **12 ESP32 nodes / 66 links** (`0.110 m` through-wall accuracy, 90% uncertainty rings, top-down slice). |
| **3D Emitter Localization & MUSIC AoA (Key `4`)** | **3D Fresnel-Zone & Multipath EM Wavefield (Key `5`)** |
| ![SeeFi 3D emitter localization and MUSIC AoA](docs/assets/emitters-3d.png) | ![SeeFi 3D Fresnel-zone and multipath EM wavefield](docs/assets/fresnel-wavefield-3d.png) |
| 802.11mc FTM 3D multilateration (`0.156 m` accuracy) + **4-antenna complex Hermitian MUSIC AoA** (`0.68°` bearing error), exact 95% Fisher confidence ellipsoids & polar rose. | Exact `2.437 GHz` nested 3D Fresnel ellipsoids ($n=1, 2$), Method-of-Images wall/ceiling/floor specular bounces, and bistatic phase-sensitivity wave fringes. |

See [3D spatial & EM physics verification](docs/spatial-3d-verification.md) and [2D visual verification, monochrome/compact stills & benchmarks](docs/visual-verification.md).

## Quick install (1 command)

**macOS & Linux:**
```sh
curl -fsSL https://raw.githubusercontent.com/pueo-labs/SeeFi/main/scripts/install.sh | sh
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/pueo-labs/SeeFi/main/scripts/install.ps1 | iex
```

Launch the interactive 2D + 3D workstation or run the offline verification gates (zero hardware required; add `--live-hackrf` if `hackrf_sweep` is installed):
```sh
seefi doctor
seefi verify
seefi rti-verify
seefi localize-verify
seefi-ui                 # Keys 1-5 switch 2D/3D modes | Drag to orbit | Scroll to zoom
seefi-ui --mode rti      # Open directly in 3D Through-Wall RTI
```

## Two strictly separated tracks

- **Spectrum & 3D Spatial Visualization (Issues `#2` & `#3`):** see signal energy in 2D and 3D with recorded/synthetic input first, optional receive-only HackRF Pro / multi-node arrays later. Honest units (`dBFS (uncal)` unless calibrated), explicit acquisition gaps, explicit 90%/95% Fisher uncertainty regions, zero raw I/Q retention.
- **Motion (Issue `#1`):** separately test Wi-Fi channel measurements (CSI) on a consented owned lab link using transparent non-ML baselines and a calibrated mechanical fixture. Report uncertainty and abstention (`change detected` / `no change detected` / `unavailable`), never an X-ray view or a claim that a quiet room is empty.

## Documentation

- [3D spatial & EM physics verification](docs/spatial-3d-verification.md) — mathematical derivations, solver verification (`0.110 m` through-wall RTI, `0.156 m` FTM, `0.68°` MUSIC AoA), hardware requirements, and pure-CPU 3D redraw benchmarks.
- [2D visual verification, Gate G1 stills & desktop benchmarks](docs/visual-verification.md) — `1440×860` studio-metrology hero, paused hop/burst/gap, zoomed help overlay, `800×600`, high-contrast monochrome, matched textual summary, and `seefi-ui` `p99` redraw latency (`10.93 ms` @ `1440×860`, `13.11 ms` @ `1920×1080` on pure CPU).
- [Engineering roadmap & wave schedule](docs/roadmap.md) — locked ADRs, 0-external-crate core/CLI policy, and gated waves.
- [HackRF Pro Linux bench qualification runbook](docs/bench-hackrf-qualification.md) — receive-only process-isolated `hackrf_sweep` adapter & bench checklist (software adapter verified in 3-OS CI; physical hardware run pending owned equipment).
- [Track 2 offline CSI verification & Gate G4 baselines](docs/csi-offline-verification.md) — 4 frozen zero-dep non-ML baselines (`b1-espectre-mvs`, `b2-rmt-eigen`, `b3-widetect-acf`, `b4-cusum-glrt`), cross-day Garwood/Clopper–Pearson evaluation, spillover gate, and abstention verification on synthetic physics fixtures.
- [Consented lab ESP32-S3 / ESP32-C5 CSI bench runbook](docs/bench-csi-qualification.md) — MAC-scrubbing USB-UART streaming ingestor, calibrated vertical-cylinder fixture, multi-day holdout & spillover gate protocol (physical hardware bench run pending owned equipment).
- [Research and test plan](docs/research.md) · [How Wi-Fi sensing works](docs/how-wifi-sensing-works.md) · [Visual direction](docs/visual-direction.md).
- [PhD-level foundational library](docs/foundations/README.md) — **14 monographs (~8,400 lines)** covering RF propagation, SDR spectral estimation, Wi-Fi CSI/802.11bf, detection theory & privacy, perceptual color science, harmonic/inverse math, EM scattering, art in technology, open-source teardown, minimal-dependency Rust architecture, Radio Tomographic Imaging & inverse scattering, MUSIC/ESPRIT/SpotFi/FTM array processing, Wi-Fi holography & passive radar, and zero-dep safe-Rust 3D scientific rendering.

Pure-Rust, minimal-dependency architecture: **`0` external crates** in `seefi-core` + `seefi-cli`, and only **`winit` + `softbuffer`** in `seefi-ui` (`#![forbid(unsafe_code)]`, zero GPU crates, zero Python anywhere in the repo or CI — enforced automatically by `seefi repo-check`). No account, telemetry, background capture, sharing, or Electron.

**Status:** Waves 0–12 (`v0.2.0`) are implemented and CI-verified across Linux, macOS, and Windows (pure-Rust 2D studio-metrology waterfall + 4 interactive 3D RF physics modes, Tikhonov-MAP through-wall RTI solver, 3D FTM + complex Hermitian MUSIC AoA solver, exact Fresnel/Method-of-Images EM engine, receive-only `hackrf_sweep` adapter, 4 frozen Track 2 CSI baselines, MAC-scrubbing ESP-CSI stream ingestor, 1-command `.sh`/`.ps1` installers, and multi-OS release workflow). Physical HackRF Pro, ESP32-S3/C5, and coherent UCA hardware bench qualification runs remain explicitly pending owned equipment.
