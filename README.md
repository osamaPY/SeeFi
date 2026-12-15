# SeeFi

**Look, ma, no camera.** A local-first, pure-Rust lab for making radio signals visible and testing what Wi-Fi can actually sense (`pueo-labs/SeeFi`, formerly `roomwave`).

![SeeFi canonical synthetic spectrum waterfall and aligned 1D trace](docs/assets/hero.png)

> *Deterministic offline **`SYNTHETIC`** acceptance fixture (`seefi_canonical_v1`: `1,024` bins @ `78.125 kHz` × `320` slots @ `50 ms`) rendered directly by zero-dependency `seefi-core` (anti-aliased SDF geometric typography, `seefi-radio-light` Oklab luminance ramp, derived `MAX-HOLD` whisper contour, calibrated right-margin colorbar with noise-floor caret, steady & hopping narrowband carriers, wideband OFDM-like bursts, `+5 dB` weak track, and an explicit matte hatched gap band). Synthetic fixtures are never evidence of a physical sensor. See [Visual verification, zoomed/paused stills & benchmarks](docs/visual-verification.md).*

## Two strictly separated tracks

- **Spectrum (Issues `#2` & `#3`):** see signal energy over time with recorded/synthetic input first, optional receive-only HackRF Pro later. Honest units (`dBFS (uncal)` unless calibrated), explicit acquisition gaps, zero raw I/Q retention.
- **Motion (Issue `#1`):** separately test Wi-Fi channel measurements (CSI) on a consented owned lab link using transparent non-ML baselines and a calibrated mechanical fixture. Report uncertainty and abstention, never an X-ray view or a claim that a quiet room is empty.

## Quick install (1 command)

**macOS & Linux:**
```sh
curl -fsSL https://raw.githubusercontent.com/pueo-labs/SeeFi/main/scripts/install.sh | sh
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/pueo-labs/SeeFi/main/scripts/install.ps1 | iex
```

Then run the offline Gate G1 verification suite, check local readiness, or launch the minimal desktop waterfall viewer (zero hardware required; add `--live-hackrf` if `hackrf_sweep` is installed):
```sh
seefi doctor
seefi verify
seefi-ui
```

## Documentation

- [Engineering roadmap & wave schedule](docs/roadmap.md) — locked ADRs, 0-external-crate core/CLI policy, and gated waves.
- [Visual verification, Gate G1 stills & desktop benchmarks](docs/visual-verification.md) — `1440×860` studio-metrology hero, paused hop/burst/gap, zoomed help overlay, `800×600`, high-contrast monochrome, matched textual summary, and `seefi-ui` `p99` redraw latency (`9.21 ms` @ `1440×860`, `11.17 ms` @ `1920×1080` on pure CPU).
- [HackRF Pro Linux bench qualification runbook](docs/bench-hackrf-qualification.md) — receive-only process-isolated `hackrf_sweep` adapter & bench checklist (software adapter verified in 3-OS CI; physical hardware run pending owned equipment).
- [Track 2 offline CSI verification & Gate G4 baselines](docs/csi-offline-verification.md) — 4 frozen zero-dep non-ML baselines (`b1-espectre-mvs`, `b2-rmt-eigen`, `b3-widetect-acf`, `b4-cusum-glrt`), cross-day Garwood/Clopper–Pearson evaluation, spillover gate, and abstention verification on synthetic physics fixtures.
- [Consented lab ESP32-S3 / ESP32-C5 CSI bench runbook](docs/bench-csi-qualification.md) — MAC-scrubbing USB-UART streaming ingestor, calibrated vertical-cylinder fixture, multi-day holdout & spillover gate protocol (physical hardware bench run pending owned equipment).
- [Research and test plan](docs/research.md) · [How Wi-Fi sensing works](docs/how-wifi-sensing-works.md) · [Visual direction](docs/visual-direction.md).
- [PhD-level foundational library](docs/foundations/README.md) — 10 monographs covering RF propagation, SDR spectral estimation, Wi-Fi CSI/802.11bf, detection theory & privacy, perceptual color science, harmonic/inverse math, EM scattering, art in technology, open-source teardown, and minimal-dependency Rust architecture.

Pure-Rust, minimal-dependency architecture: `0` external crates in `seefi-core` + `seefi-cli`, and only `winit` + `softbuffer` in `seefi-ui` (`#![forbid(unsafe_code)]`). Zero Python anywhere in the repo or CI (enforced automatically by `seefi repo-check`). No account, telemetry, background capture, sharing, Electron, or dependency on a research project.

**Status:** Waves 0–7 are implemented and CI-verified across Linux, macOS, and Windows (`seefi-core` studio-metrology SDF rasterizer & zero-dep CLI with `seefi doctor`, `seefi-ui` desktop viewer with mouse-wheel zoom, frozen time-scrubbing & `--live-hackrf`, receive-only `hackrf_sweep` adapter, 4 frozen Track 2 CSI baselines + statistical evaluator, MAC-scrubbing ESP-CSI stream ingestor, end-to-end CLI integration tests, 1-command `.sh`/`.ps1` installers, and multi-OS release workflow). Physical HackRF Pro and ESP32-S3/C5 hardware bench qualification runs remain explicitly pending owned hardware.
