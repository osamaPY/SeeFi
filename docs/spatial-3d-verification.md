# 3D Spatial & Electromagnetic Physics Verification (SeeFi v0.3)

> **Epistemic Status:** All five 3D visualizations below are generated deterministically by `seefi-core` (`0` external crates, pure Rust, `#![forbid(unsafe_code)]`, zero GPU shaders, exact Reverse-Z `1/z` depth buffer) from explicit physical forward models (`SYNTHETIC`) and verified inverse solvers. **Synthetic fixtures are never evidence of a physical sensor or live room measurement.** None of these modes uses camera training, neural pose hallucination, or human-silhouette overlays.

Reproduce all five headless `1440 × 860` 3D renders and run the exact mathematical verification gates locally:

```sh
seefi rti-verify
seefi localize-verify
seefi holo-verify
seefi verify-rti-stream
seefi verify-wifi-scan
seefi render-3d terrain     --out terrain-3d.png
seefi render-3d rti         --out rti-through-wall-3d.png
seefi render-3d emitters    --out emitters-3d.png
seefi render-3d fresnel     --out fresnel-wavefield-3d.png
seefi render-3d holography  --out holography-3d.png
```

Or explore all **six 2D + 3D modes** interactively with the clickable bottom dock, 360° mouse-drag orbit, real-time `[` / `]` holographic depth focusing, and live zero-hardware OS Wi-Fi scanning in `seefi-ui` (`winit` + `softbuffer`):

```sh
seefi-ui                    # Keys 1-6 or bottom dock switch 2D/3D modes
seefi-ui --mode holography  # Launch directly into 3D Wi-Fi Holography ([ / ] focuses depth)
seefi-ui --live-wifi        # Zero-hardware live OS Wi-Fi spectrum (MAC-scrubbed)
```

---

## 1. Mode 2 — 3D Topographic Spectral Landscape (`Frequency × Time × Power`)

![SeeFi 3D topographic spectral landscape](assets/terrain-3d.png)

- **Physical Requirement:** Works immediately with **zero extra hardware** (`seefi-ui --live-wifi --mode terrain`), **any single SDR receiver** (`hackrf_sweep`), imported paired replay (`.seefi-meta.json`), or offline synthetic fixture.
- **Honest Geometry:** Every vertex height is an exact positive-peak reduced bin power measurement on `(Frequency, Time, Power)` — zero spatial room coordinates are invented from a single antenna.
- **Explicit Gap Canyon:** Acquisition gaps (`[10.00, 11.20 s)`) carve an unbridged sunken matte hatched canyon with glowing amber boundary rails rather than interpolating across missing sweeps.
- **Data-Driven Callouts:** Steady carrier (`2415.0 MHz`), exact frequency hop (`7.50 s`, `2437 → 2462 MHz`), wideband OFDM mesas (`2448 MHz`), `+5 dB` weak ridge (`2426 MHz`), and gap canyon annotations are derived directly from `WindowSummary::from_timeline`.

---

## 2. Mode 3 — 3D Through-Wall Radio Tomographic Imaging (RTI)

![SeeFi 3D through-wall Radio Tomographic Imaging room heatmap](assets/rti-through-wall-3d.png)

- **Physical Requirement:** A perimeter mesh of **`N = 8–12` low-cost Wi-Fi / ESP32 transceivers** (`M = 66` criss-crossing bidirectional links for $N = 12$, `29` punching through an interior `-3.2 dB` drywall partition). See [hardware-mesh-guide.md](hardware-mesh-guide.md) and [Foundations #11](foundations/11-radio-tomography-and-inverse-scattering.md) for wiring, theory, and pure-C ESP-NOW firmware.
- **Exact Inverse Solver ([rti.rs](../crates/seefi-core/src/rti.rs), [rti_ingest.rs](../crates/seefi-core/src/rti_ingest.rs)):** Implements Wilson–Patwari (IEEE TMC 2010) Tikhonov-regularized Gaussian-process tomography via the exact Representer Theorem dual formulation and pure-Rust `66 × 66` Cholesky factorization — plus **masked submatrix factorization $A_{\mathcal{O}\mathcal{O}}$** when real links drop out (preventing MNAR target erasure and honestly inflating posterior uncertainty):

$$\hat{\mathbf{x}} = \mathbf{C}\mathbf{W}^T\bigl(\mathbf{W}\mathbf{C}\mathbf{W}^T + \alpha\mathbf{I}_M\bigr)^{-1}\Delta\mathbf{y}, \qquad \operatorname{Var}(x_j \mid \Delta\mathbf{y}) = C_{j,j} - \mathbf{c}_j^T \mathbf{W}^T \mathbf{A}^{-1} \mathbf{W} \mathbf{c}_j$$

- **Verified Accuracy (`seefi rti-verify` & `seefi verify-rti-stream`):**
  - Dual-target through-wall reconstruction (`12` nodes, `66` links, `29` wall-crossing links): **worst-case localization error `0.110 m`**, including **Through-Wall Cloud #1** behind the interior drywall partition.
  - Streaming masked live ingestor under **26% dropped links (`49 / 66` online)**: still recovers both through-wall targets at **`0.110 m`** while strictly inflating posterior uncertainty on obscured voxels.
  - Null-room (`H0` measurement noise only): **`0` false hotspots** (never hallucinates motion or claims emptiness).

---

## 3. Mode 4 — 3D RF Emitter Localization (802.11mc FTM + 4-Antenna MUSIC AoA)

![SeeFi 3D emitter localization with FTM multilateration and MUSIC AoA](assets/emitters-3d.png)

- **Physical Requirement:** Localizes **actively transmitting RF devices** (walking cell phones, APs, laptops, BLE beacons) through interior drywall using **`4` known FTM/RTT ranging anchors** plus a **phase-coherent Uniform Circular Array (UCA)** (e.g., 5-channel KrakenSDR / coherent MIMO receiver; see [Foundations #12](foundations/12-array-signal-processing-music-esprit-and-ftm.md)). For single-laptop walk-around router surveys (`$0` extra hardware), `wifi_scan::solve_walkaround_rss_2d` solves nonlinear log-distance multilateration with exact 2D 95% Fisher CRLB ellipses (`seefi verify-wifi-scan`: `0.095 m` error on a homogeneous `n = 3.0` synthetic fixture; expect `1.5–4.0 m` in real indoor rooms with correlated shadowing and body blockage).
- **Exact Solvers ([localize.rs](../crates/seefi-core/src/localize.rs)):**
  1. **3D Weighted Gauss–Newton Multilateration** with Levenberg–Marquardt damping and closed-form Fisher covariance $\mathbf{\Sigma} = (\mathbf{J}^T \mathbf{W} \mathbf{J})^{-1}$, yielding exact rotated **3D 95% confidence ellipsoids** ($\chi^2_3(0.95) = 7.8147$).
  2. **Complex Hermitian MUSIC AoA** solved by lifting the `4 × 4` Hermitian sample covariance $\mathbf{R}$ into an exact `8 × 8` real-symmetric block matrix diagonalized via pure-Rust Jacobi eigensolver:

$$P_{\text{MUSIC}}(\theta) = \frac{1}{\|\mathbf{E}_N^H \mathbf{a}(\theta)\|_2^2}$$

- **Verified Accuracy (`seefi localize-verify`):**
  - 3D multilateration across 3 active emitters (`5 GHz AP` behind drywall, `2.4 GHz Laptop/Handset`, `BLE Sensor`): **worst-case 3D position error `0.156 m`**.
  - 4-element UCA MUSIC azimuth bearings: **worst-case bearing error `0.68°`**, displayed both as 3D amber bearing rays and in the top-right polar MUSIC spatial pseudospectrum rose.

---

## 4. Mode 5 — 3D Fresnel-Zone & Multipath Electromagnetic Wavefield

![SeeFi 3D Fresnel-zone and multipath EM wavefield visualizer](assets/fresnel-wavefield-3d.png)

- **Physical Exactness ([fresnel.rs](../crates/seefi-core/src/fresnel.rs)):**
  - Exact prolate spheroid Fresnel-zone ellipsoids ($n = 1, 2, 3$) for `2.437 GHz` ($\lambda = 12.30\text{ cm}$, midpoint first-Fresnel radius $b_1 = 0.39\text{ m}$).
  - Exact **Method-of-Images** 3D specular reflection paths off the back wall (`+1.85 m`, `+6.2 ns`), ceiling (`+3.3 ns`), and floor (`+1.7 ns`).
  - Smooth pre-projected Gouraud floorplane standing-wave interference fringes weighted by exact bistatic CSI phase sensitivity $\|\nabla_{\mathbf{r}}(d_1 + d_2)\|/2$ — visually demonstrating why on-baseline tangential motion sits in a phase blind zone while off-axis radial motion produces peak Doppler shift.

---

## 5. Mode 6 — 3D Wi-Fi Holography & Synthetic Aperture Backprojection

![SeeFi 3D Wi-Fi holography and synthetic aperture backprojection](assets/holography-3d.png)

- **Physical Basis ([holography.rs](../crates/seefi-core/src/holography.rs), [13-rf-holography-sar-and-passive-bistatic-radar.md](foundations/13-rf-holography-sar-and-passive-bistatic-radar.md)):** Implements Holl & Reinhard (*Physical Review Letters*, 2017) two-antenna cross-correlation Wi-Fi holography at `5.800 GHz` ($\lambda = 5.17\text{ cm}$, `64 × 64` Nyquist-safe `1.50 × 1.50 m` aperture, $\Delta p = 2.38\text{ cm} < \lambda/2$) reconstructing a behind-wall metallic calibration cross through an ITU-R P.2040-3 interior drywall partition.
- **Dual Pure-Rust Solvers (Zero External FFT Crates):**
  1. **Band-Limited Angular Spectrum Method (ASM, Matsushima & Shimobaba 2009):** Zero-padded `128 × 128` pure-Rust radix-2 Cooley–Tukey 2D FFT with radiation-circle truncation and optional $k$-space dielectric-slab Snell phase compensation (`< 2 ms` per depth plane -> real-time `[` / `]` interactive depth focusing in `seefi-ui`!).
  2. **Exact 3D Matched-Filter Time-Domain Backprojection (TDBP):** Arbitrary-trajectory coherent matched filter supporting both one-way holography and two-way monostatic SAR.
- **All 6 Quantitative Verification Gates (`seefi holo-verify`):**
  - **Gate 1 (Free-Running LO Cancellation):** Two-antenna cross-correlation recovers ideal wavefront phase to **`0.00001 rad` RMSE**, while unreferenced single-antenna coherence collapses to `0.046`.
  - **Gate 2 (Abbe / Rayleigh Diffraction Limit):** Two scatterers at `1.25×` Abbe limit resolve with a **`3.9 dB`** saddle dip; at `0.50×` they merge into **`1`** peak (proving honest diffraction physics).
  - **Gate 3 (ASM vs. TDBP Equivalence):** **`0.0000 m`** peak agreement at both `2.437 GHz` and `5.800 GHz`; cross-range FWHM agrees within **`0.58%`**.
  - **Gate 4 (Nyquist Grating-Lobe Guard):** Undersampling at $\Delta p = 1.2\lambda$ triggers `grating_lobe_warning == true` and places the alias ghost within **`0.06°`** of exact $\arcsin(\lambda/\Delta p)$.
  - **Gate 5 (Null-Scene $H_0$ Non-Hallucination):** Pure complex Gaussian noise peaks at `7.4 dB` vs. `13.5 dB` Rayleigh-speckle CFAR (`0` false detections).
  - **Gate 6 (200 mm Concrete Snell Curvature Shift):** Exact Newton-solved Snell ray forward simulation produces `-12.0 cm` free-space apparent focal shift (theory `-11.3 cm`); $k$-space slab compensation restores focus within `2.0 cm` of `2.00 m` with `1.26×` Strehl intensity gain.

---

## 6. Pure-CPU Interactive Latency (`seefi-ui --bench`, Reverse-Z `1/z`)

Measured via `seefi-ui --bench` (`--release`, Windows x64, 100% pure single-threaded CPU `softbuffer`, zero GPU shaders):

| Mode | Still Artifact | Interactive `1280 × 760` (`p50` / `p99`) | Hardware Needed for Live Mode |
|---|---|---:|---|
| 3D Terrain | [assets/terrain-3d.png](assets/terrain-3d.png) | `42.7 ms` / `44.2 ms` (`23 FPS`) | `$0` laptop Wi-Fi (`--live-wifi`), 1 SDR (`hackrf_sweep`), or replay |
| 3D RTI Through-Wall | [assets/rti-through-wall-3d.png](assets/rti-through-wall-3d.png) | `34.2 ms` / `36.3 ms` (`29 FPS`) | 8–12 ESP32 perimeter mesh nodes (`--live-rti`) |
| 3D Emitter Localization | [assets/emitters-3d.png](assets/emitters-3d.png) | `17.3 ms` / `18.1 ms` (`58 FPS`) | 4 FTM/RTT anchors + coherent UCA (e.g., KrakenSDR) |
| 3D Fresnel EM Wavefield | [assets/fresnel-wavefield-3d.png](assets/fresnel-wavefield-3d.png) | `17.8 ms` / `18.2 ms` (`56 FPS`) | Any TX–RX Wi-Fi link geometry |
| 3D Wi-Fi Holography | [assets/holography-3d.png](assets/holography-3d.png) | **`16.2 ms` / `20.8 ms` (`62 FPS`)** | Shared-LO dual-RX SDR + mm-tracked 2D scan gantry |

See also: [Foundations #14 (Pure-CPU 3D & Reverse-Z)](foundations/14-zero-dep-software-3d-and-scientific-rendering.md) · [Visual Verification (2D)](visual-verification.md) · [Legal & Responsible Use](legal-and-responsible-use.md) · [Engineering Roadmap](roadmap.md).
