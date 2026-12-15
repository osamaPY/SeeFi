# SeeFi / RoomWave — Foundational Research Library

> **Epistemic Status:** Design-stage theoretical, mathematical, physical, historical, and architectural reference monographs (December 2026). All equations, hardware specifications, standards references, and open-source architectural audits are derived from first principles and verified published literature/documentation. **No SeeFi SDR capture, hardware qualification, CSI sensing result, or implemented viewer is claimed.**

This library expands [the research plan](../research.md), [the Wi-Fi sensing primer](../how-wifi-sensing-works.md), [the visual direction](../visual-direction.md), and [3D spatial & EM verification](../spatial-3d-verification.md) to doctoral-level depth across fourteen complementary disciplines. Every monograph maps its theoretical bounds directly back to SeeFi's strictly separated experimental tracks:

- **Track 1 — Spectrum Replay & Visual Instrument (Issues `#2` & `#3`):** Receive-only synthetic and aggregate-only spectrum replay, honest gaps/units, and optional HackRF Pro (`hackrf_sweep`) ingestion.
- **Track 2 — Consented Lab Wi-Fi CSI Motion Experiment (Issue `#1`):** Controlled mechanical-fixture motion detection on an owned lab link with frozen transparent baselines, whole-session/multi-day holdouts, explicit abstention (`unavailable`), and strict privacy/spillover boundaries.

---

## Reading Map

### I. Physics & Pure / Applied Mathematics

| # | Monograph | Core Scope | Primary Relevance |
|---|---|---|---|
| **01** | [RF Channel Physics, Material Electromagnetics & Inverse-Problem Limits](01-rf-channel-physics-and-inverse-limits.md) | Non-WSSUS indoor multipath, Fresnel zone sensitivity & $\lambda/2$ blind spots, ITU-R P.2040-3 / NISTIR 6055 wall loss & drywall spillover, Hadamard ill-posedness, Rayleigh/diffraction bounds, CRLB multipath coupling, and power-only phase loss. | Issues `#1`, `#2` |
| **06** | [Mathematical Foundations: Time-Frequency Analysis, Super-Resolution, Inverse Theory & Random Matrices](06-mathematics-time-frequency-and-inverse-theory.md) | Heisenberg–Gabor & Balian–Low theorems, Wigner–Ville phantom cross-terms, MUSIC/ESPRIT coherent-multipath rank collapse, compressed-sensing RIP & $\ell_1$ hallucination, compact-operator SVD/evanescent decay ($e^{-\kappa z}$), Marchenko–Pastur, BBP phase transition, and Tracy–Widom CFAR. | Issues `#1`, `#2` |
| **07** | [Electromagnetism, Scattering Physics & Fundamental Noise Limits](07-electromagnetism-scattering-and-noise-physics.md) | Lippmann–Schwinger integral equation, Born/Rytov failure in Foldy–Lax indoor cavities, Mie-regime RCS & calibrated mechanical fixture design (vertical cylinder vs. trihedral vs. flat plate), Jones/Sinclair polarization, bistatic $1/(R_T^2 R_R^2)$ Dynamic-to-Static cliff, Johnson–Nyquist thermal floor, Friis noise cascade, and Leeson reciprocal mixing. | Issues `#1`, `#2` |

### II. RF Hardware, Signal Processing & Wi-Fi PHY

| # | Monograph | Core Scope | Primary Relevance |
|---|---|---|---|
| **02** | [SDR Spectral Estimation, Stepped-Sweep Physics & the HackRF Pro Interface](02-sdr-spectral-estimation-and-hackrf.md) | Complex baseband PSD scaling, Harris windows (ENBW/scalloping/leakage), max-hold noise inflation vs. mean burst loss, stepped-sweep Probability of Intercept (POI), verified HackRF Pro (*Praline*) architecture, `hackrf_sweep.c` parser traps & unit honesty (`dBFS_rel` vs. `dBm`), and canonical deterministic synthetic fixtures. | Issues `#2`, `#3` |
| **03** | [Wi-Fi PHY, Commodity CSI Hardware & RF/Baseband Impairments](03-wifi-csi-hardware-and-impairments.md) | 802.11a/n/ac/ax OFDM grids, LS vs. LMMSE estimation, Doppler Nyquist packet rates, full COTS impairment model (AGC/PDD/SFO/CFO/PLL/TxBF), sanitization trade-offs (amplitude normalization, linear phase, FarSense CSI ratio), COTS silicon matrix (ESP32/S3/C5/C6, Nexmon, AX200/AX210 FeitCSI/PicoScenes), and IEEE 802.11bf-2025 vs. OS driver reality. | Issue `#1` |

### III. Statistical Detection, Experimental Rigor & Privacy

| # | Monograph | Core Scope | Primary Relevance |
|---|---|---|---|
| **04** | [Statistical Detection, Experimental Evaluation & Privacy Boundaries](04-statistical-detection-and-evaluation.md) | Composite three-way hypothesis testing ($\mathcal{H}_0 / \mathcal{H}_1 / \mathcal{H}_\varnothing$), proof of empty-vs.-still non-identifiability, Chow's reject option, 4 frozen non-ML baselines (whitened variance, Marchenko–Pastur eigenvalue ratio, WiDetect ACF, Page CUSUM / GLRT / OS-CFAR), temporal-leakage & cross-domain collapse audits (DensePose, MM-Fi), Garwood Poisson / Clopper–Pearson CIs, spillover gates, and passive-RF privacy invariants. | Issue `#1` |

### IV. Art in Technology, Perceptual Science & Software Architecture

| # | Monograph | Core Scope | Primary Relevance |
|---|---|---|---|
| **05** | [Perceptual Visualization Science & Native Rust Instrument Architecture](05-perceptual-visualization-and-rust-instrument.md) | Numerically verified Oklab arc-length `seefi-radio-light` ramp & CIE-$Y$-matched `seefi-mono` twin, Machado 100%-CVD monotonicity verification, $60\text{ dB}$ weak-signal JND derivation, orthogonal gap/clip semantics, M4 + peak-pool downsampling, time-faithful rasterization, HiDPI/$800\times600$ budgets, and Rust CPU vs. GPU rendering tradeoffs. | Issue `#3` |
| **08** | [Art in Technology and the Aesthetics of Honest Scientific Instruments](08-art-in-technology-and-instrument-design.md) | History of visualizing invisible fields (Chladni, Bell Labs *Visible Speech*, Tektronix/HP internal graticules, Bell Burnell/Craft/EHT, *Immaterials: Light Painting WiFi*), Bertin/Tufte/Victor/Rams/Braun/Nagra lineages, epistemic critique of Fantasy UI, aesthetics of silence/gaps, and a 10-point Issue `#3` critique rubric. | Issue `#3` |
| **09** | [Open-Source SDR, Spectrum Waterfall & Wi-Fi CSI Landscape](09-open-source-landscape-and-patterns.md) | Architectural teardown of 17 open-source repos (`inspectrum`, `SDR++`, `gqrx`, `QSpectrumAnalyzer`/`soapy_power`, `OpenWebRX`/`NovaSDR`, `FutureSDR`/`RustFFT`, `esp-csi`, `francescopace/espectre`, `RuView`, `nexmon_csi`, `FeitCSI`, `PicoScenes`, `CSIKit`) yielding 7 proven patterns to adopt and 7 anti-patterns to reject. | Issues `#1`, `#2`, `#3` |
| **10** | [Language Stack & Minimal-Dependency Architecture](10-language-stack-and-minimal-dependency-architecture.md) | Head-to-head engineering evaluation of Rust (Edition 2024) vs. C11/C23, Zig, C++20/23, and Rust+Python hybrids; compile-time epistemic-honesty newtypes/sum types; 0-dep `seefi-core` + `seefi-cli` blueprint; minimal native UI crate ceilings (`winit` + `softbuffer` vs. `wgpu` vs. `egui`); zero-FFI subprocess hardware isolation; and CI supply-chain gates. | All Issues |

### V. 3D Spatial RF Imaging, Coherent Arrays, Holography & Pure-CPU Rendering

| # | Monograph | Core Scope | Primary Relevance |
|---|---|---|---|
| **11** | [Radio Tomographic Imaging (RTI) & Electromagnetic Inverse Scattering](11-radio-tomography-and-inverse-scattering.md) | Human tissue skin-depth & air–tissue reflection ($-84\text{ dB}$ straight-through barrier), exact 3-layer gypsum drywall $2\times2$ ABCD loss ($-3.16\text{ dB}$), Lippmann–Schwinger/Born/Rytov & Wolf–Devaney Fourier Diffraction Theorem, Wilson–Patwari Gaussian-Process dual Cholesky inversion (`4,380×` speedup) & exact posterior covariance, VRTI vs. cdRTI & negative-shadowing phasors, masked MNAR dropout inversion, and $N=8\text{--}16$ ESP32 TDMA mesh protocol. | Mode 3 (`rti.rs`) |
| **12** | [Array Signal Processing, Super-Resolution AoA (MUSIC / ESPRIT / SpotFi) & 802.11mc/az FTM](12-array-signal-processing-music-esprit-and-ftm.md) | ULA vs. UCA manifolds & Theorem 1.1 ($M=4$ vs. odd $M=5$ KrakenSDR rank-1 ambiguity bound), Capon/MUSIC/Root-MUSIC/ESPRIT/SpotFi/Chronos, Theorem 2.1 exact algebraic proof of $2M\times 2M$ real-symmetric Hermitian lifting, FBSS coherent multipath decorrelation, 802.11mc/az FTM clock-drift & ToA CRLB, Theorem 4.1 ceiling-only VDOP explosion & $95\%$ Fisher confidence ellipsoids, and walk-around RSS CRLB bounds. | Mode 4 (`localize.rs`) |
| **13** | [RF Holography, Synthetic Aperture Radar (SAR) & Passive Bistatic Wi-Fi Radar](13-rf-holography-sar-and-passive-bistatic-radar.md) | Holl–Reinhard two-antenna cross-correlation Wi-Fi holography, exact Rayleigh–Sommerfeld / Kirchhoff–Fresnel / Angular Spectrum / Matched-Filter Backprojection mathematics, `2.437` & `5.800 GHz` Rayleigh diffraction/depth-of-focus/Nyquist/drywall refraction tables, Passive Wi-Fi Radar (CAF, ECA/CLEAN DSI suppression, micro-Doppler), honest 6-modality physics-vs.-neural taxonomy, and pure-Rust Mode 6 spec. | Mode 6 (`holography.rs`) |
| **14** | [Zero-Dependency Safe-Rust Software 3D & Scientific Rendering Architecture](14-zero-dep-software-3d-and-scientific-rendering.md) | Bit-exact CPU determinism vs. GPU divergence, Roofline memory-bandwidth budgets (`0.52 GB/s` @ 60 Hz), Pineda incremental affine stepping, linear-vs.-perspective `1/z` Reverse-Z depth proof, Westover additive volumetric Gaussian splatting + `OnceLock` LUTs & circle-span clipping, procedural SDF DIN typography (`<= 1` `.sqrt()`/px), Nyquist anti-aliasing of `2.437 GHz` wavefields, and RFC 2083 adaptive PNG compression. | `render.rs`, `render3d.rs`, `font.rs` |
