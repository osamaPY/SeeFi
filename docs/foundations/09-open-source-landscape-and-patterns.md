# Open-Source SDR, Spectrum Waterfall & Wi-Fi CSI Landscape: Architectural Teardown and Pattern Catalog

> **Epistemic Status & Scope**
> - **Document type:** Comparative open-source systems architecture survey and engineering teardown (research/design phase — **zero** live SeeFi SDR captures, CSI runs, or benchmarks have been executed).
> - **Verification basis:** Public GitHub repositories, official documentation, crates.io listings, issue trackers, and documented community code audits verified via web search as of December 2026. Where internal implementation details could not be directly inspected line-by-line, confirmed public behavior is explicitly separated from architectural inference.
> - **Provenance corrections surfaced during verification:**
>   1. **ESPectre:** [`docs/research.md`](../research.md) links [`adafruit/espectre`](https://github.com/adafruit/espectre), which is Adafruit's board-specific Arduino port for the Feather ESP32-S3 Reverse TFT. The canonical upstream project containing the reference C++/Python algorithms, `.npz` test fixtures, and ESPHome/Home Assistant SDK is Francesco Pace's [`francescopace/espectre`](https://github.com/francescopace/espectre).
>   2. **SoapyPower:** The repository slug uses an underscore: [`xmikos/soapy_power`](https://github.com/xmikos/soapy_power) (not `soapypower`).
>   3. **PicoScenes:** Hosted under the [`wifisensing`](https://github.com/wifisensing) GitHub organization (e.g., `PicoScenes-PDK`, `PicoScenes-Python-Toolbox`, `PicoScenes-Issue-Tracker`) with official documentation at [ps.zpj.io](https://ps.zpj.io), rather than a monolithic personal repository.
>   4. **PhantomSDR-Plus → NovaSDR:** [`phasor-labs/PhantomSDR-Plus`](https://github.com/phasor-labs/PhantomSDR-Plus) (C++ backend) has evolved into [`phasor-labs/NovaSDR`](https://github.com/phasor-labs/NovaSDR), which migrates core server DSP orchestration to Rust.
> - **Relationship to SeeFi / RoomWave:** Extracts proven patterns to adopt and documented failure modes to reject for SeeFi's Rust-core CLI replay, optional receive-only HackRF Pro spectrum viewer, and separate consented-lab Wi-Fi CSI motion experiments ([`README.md`](../../README.md), [`docs/research.md`](../research.md), [`docs/how-wifi-sensing-works.md`](../how-wifi-sensing-works.md), [`docs/visual-direction.md`](../visual-direction.md)).

---

## 1. Master Comparison Matrix

### Group A — Open-Source SDR, Spectrum Replay & Waterfall Instruments

| Repository | Domain | Language | Primary Dependencies | Hardware Coupling | Replay / Offline Support | Waterfall / Visualization Approach | Epistemic / Uncertainty Handling | Maintenance Reality |
|---|---|---|---|---|---|---|---|---|
| **[`miek/inspectrum`](https://github.com/miek/inspectrum)** | Offline IQ spectrogram & signal analysis | C++ | Qt 5/6, FFTW3, liquid-dsp (optional) | **Zero** (file-only) | **First-class** (`mmap` >100 GB files, raw IQ, SigMF `.sigmf-meta`/`.sigmf-data`) | Tile-cached 2D spectrogram (`SpectrogramPlot`, `TileCacheKey`), custom `QPainter`, derived `TracePlot`, precision cursors | Preserves exact sample offsets, SigMF metadata, and raw IQ; no live gap semantics | Active/steady (v0.4.0 added Qt 6 + SigMF); mature, narrow scope |
| **[`AlexandreRouma/SDRPlusPlus`](https://github.com/AlexandreRouma/SDRPlusPlus)** | Cross-platform live SDR receiver | C++ | Dear ImGui, OpenGL/GLFW, FFTW3/VOLK, RtAudio, modular source SDKs | Modular dynamic plugins (HackRF, RTL-SDR, Airspy, SoapySDR, network) | Limited (baseband IQ file source plugin; no tile-cached timeline scrubbing) | Rolling OpenGL 2D texture (`waterfall.cpp`), pre-computed color LUTs, peak-preserving bin downsampling | Shows dBFS relative to selected range; no formal time-gap bands or source-provenance badges | Active master/nightly builds; sparse tagged releases; heavy C++ multi-module build |
| **[`xmikos/qspectrumanalyzer`](https://github.com/xmikos/qspectrumanalyzer)** + **[`xmikos/soapy_power`](https://github.com/xmikos/soapy_power)** | Wideband swept spectrum analyzer GUI + CLI | Python | PyQt5/PyQtGraph, NumPy; spawns `hackrf_sweep`, `soapy_power`, `rtl_power` | **Process-isolated** via CLI subprocess stdout pipes | Minimal (limited export/baseline persistence, designed live-first) | PyQtGraph 2D trace + scrolling waterfall image item; synchronous Python parse loop | **Weak:** fixed-bin expectations break on dropped bins; silent gaps; uncalibrated dB labels | **Effectively unmaintained / abandoned** upstream; frequent distro breakages with newer PyQtGraph/SoapySDR |
| **[`gqrx-sdr/gqrx`](https://github.com/gqrx-sdr/gqrx)** | Desktop SDR receiver | C++ | GNU Radio, gr-osmosdr, Qt, Volk | Tight via GNU Radio / `gr-osmosdr` C++ blocks | File source via `gr-osmosdr` (linear playback, not random-access inspection) | Custom Qt `CPlotter` widget (`plotter.cpp`), scrolling `QPixmap`/raster canvas, dBFS sliders, palettes (Jet/Turbo/Fire) | Displays relative dBFS (honest vs. fake dBm), but default palettes and live scroll mask dropped buffers | Maintained steadily by community maintainers; heavy GNU Radio dependency tree |
| **[`jketterl/openwebrx`](https://github.com/jketterl/openwebrx)** | Multi-user browser WebSDR | Python + C/C++ + JS | `csdr`/`pycsdr`, SoapySDR/CLI connectors, WebSockets, HTML5 Canvas/WebGL | Server-side adapters (SoapySDR + CLI pipes) | None (live station monitor) | Server FFT -> WebSocket frames -> client histogram auto-range, dB clamping, color ramp on Canvas/WebGL | Auto-range explicitly shifts contrast dynamically; not designed for calibrated A/B measurement | Active community maintenance (plus forks like OpenWebRX+) |
| **[`phasor-labs/PhantomSDR-Plus`](https://github.com/phasor-labs/PhantomSDR-Plus)** → **[`phasor-labs/NovaSDR`](https://github.com/phasor-labs/NovaSDR)** | High-bandwidth multi-user WebSDR | C++ → **Rust** + Svelte/TS | FFTW3f / cuFFT / clFFT / MKL, `zstd`, FLAC, WebSockets, Svelte+Vite | **Decoupled `stdin` pipe** (`rtl_sdr`, `hackrf_transfer`, `rx888_stream`) + SoapySDR in NovaSDR | Pipeable from files via `stdin` (streaming only) | Multi-level decimated waterfall over `zstd`-compressed WebSockets -> browser canvas | Optimized for low-latency visual browsing across many users; minimal measurement uncertainty UI | Very active (`NovaSDR` is the active Rust successor to legacy C++ `PhantomSDR-Plus`) |
| **[`f4exb/sdrangel`](https://github.com/f4exb/sdrangel)** | Full-featured SDR TX/RX workbench | C++ | Qt, OpenGL, dozens of codec/modem/SDR plugins | In-process plugin libraries (TX + RX) | File sink/source plugins | Multi-channel Qt/OpenGL spectrum & waterfall widgets driven by threaded message queues | Rich engineering readouts, but massive UI/TX surface violates receive-only simplicity | Very active; huge binary and dependency footprint |
| **[`FutureSDR/FutureSDR`](https://github.com/FutureSDR/FutureSDR)** + **[`FutureSDR/seify`](https://github.com/FutureSDR/seify)** | Async Rust SDR flowgraph runtime + HAL | Rust | Tokio/async runtimes, optional WGPU/Vulkan, SoapySDR (`seify`), WASM | `seify` wraps SoapySDR (stable) or experimental native Rust drivers | File source/sink blocks inside async flowgraphs | Web/REST remote UIs or community TUIs (e.g., `sdrrat`); no standard desktop instrument UI | Research-grade runtime primitives; provenance left entirely to application authors | Active, fast-moving; maintainers historically advised git/workspace pinning due to API churn |
| **[`ejmahler/RustFFT`](https://github.com/ejmahler/RustFFT)** / **[`phip1611/spectrum-analyzer`](https://github.com/phip1611/spectrum-analyzer)** | Pure-Rust FFT & spectral windowing crates | Rust | Minimal (`num-complex`, `strength_reduce`); `spectrum-analyzer` supports `no_std`+`alloc` | **Zero** (pure math libraries) | Deterministic, pure-function DSP | None (library layer) | Exact deterministic numerical transforms | **Production-ready** (`RustFFT` has tens of millions of downloads, AVX/SSE/NEON/WASM SIMD; `spectrum-analyzer` v2.x active) |
| **[`newAM/hackrfone`](https://github.com/newAM/hackrfone)**, **[`rs-hackrf`](https://crates.io/crates/rs-hackrf)**, **[`kevinmehall/rust-soapysdr`](https://github.com/kevinmehall/rust-soapysdr)** | Rust SDR device driver / FFI crates | Rust | `nusb` (pure Rust for `hackrfone`/`rs-hackrf`); `libsoapysdr` C FFI (`soapysdr`) | Direct USB (`nusb`) or system C dynamic library (`libsoapysdr`) | None (device I/O layer) | None | Raw I/Q or device streams; no built-in HackRF Pro (`Praline`) guarantee in HackRF One USB re-impls | `rust-soapysdr` and `rs-hackrf` active; `hackrfone` experimental/Linux-leaning; older `libhackrf` crate stale (~2021) |

### Group B — Open-Source Wi-Fi CSI & Sensing Frameworks

| Repository | Domain | Language | Primary Dependencies | Hardware Coupling | Replay / Offline Support | Waterfall / Viz Approach | Epistemic / Uncertainty Handling | Maintenance Reality |
|---|---|---|---|---|---|---|---|---|
| **[`espressif/esp-csi`](https://github.com/espressif/esp-csi)** | Official ESP32 Wi-Fi CSI firmware & examples | C (ESP-IDF) + Python tools | ESP-IDF v4/v5, `esp_csi_gain_ctrl` component, PySerial/PyQt tools | Official Espressif SDK across ESP32, S2, S3, C3, C5, C6, C61 (closed-source Wi-Fi PHY blob) | CSV serial logs (`CSI_DATA,...`) replayable by custom scripts | Basic Python PyQt real-time subcarrier amplitude/phase plots | Exposes raw `rssi`, `noise_floor`, `agc_gain`/`fft_gain`, `local_timestamp`, `first_word` validity flag; drops frames silently on slow UART | Officially maintained by Espressif; API diverges sharply between legacy chips (S3) and Wi-Fi 6 chips (C5/C6) |
| **[`francescopace/espectre`](https://github.com/francescopace/espectre)** (and port **[`adafruit/espectre`](https://github.com/adafruit/espectre)**) | Zero-ML ESP32 CSI motion sensing | C++ (ESP-IDF/ESPHome/Arduino) + Python | ESP-IDF / ESPHome / Home Assistant MQTT/API; `cnpy`/NumPy for host tests | ESP32 family (S3, C3, C5, C6, ESP32); Adafruit port targets Feather ESP32-S3 TFT | **Strong:** real `.npz` CSI fixtures in `data/` replayed in C++ & Python CI suites | Home Assistant entities, movement score (0–100), TFT sparkline on Adafruit port | Transparent DSP (`gain_lock`, NBVI, Hampel, Butterworth, MVS); binary `IDLE`/`MOTION` still lacks explicit "stationary-unknown" abstention | Actively developed (`francescopace/espectre`); clear algorithmic docs (`ALGORITHMS.md`) |
| **[`ruvnet/RuView`](https://github.com/ruvnet/RuView)** | Claimed Wi-Fi "DensePose" / spatial & vitals platform | Rust + TypeScript/JS | Multi-crate Rust workspace (`wifi-densepose-*`), HTTP/WebSocket, Three.js / Tauri | ESP32-S3 UDP/TCP mesh firmware + host RSSI fallback + built-in mock/sim mode | Explicit simulation & deterministic replay modes in CLI/server | Browser 3D Three.js 17-keypoint skeletons, heatmaps, "Tactical / Neon Glow" presets | **Severe red flag:** community audits found synthetic/hardcoded pose logic (`derive_single_person_pose`), conflating mock/RSSI/CSI in dramatic 3D skeletons | Controversial; high churn, reported star inflation and closed/hidden bug reports; **do not adopt ML/viz claims** |
| **[`seemoo-lab/nexmon_csi`](https://github.com/seemoo-lab/nexmon_csi)** | Broadcom Wi-Fi CSI firmware patcher | C / ARM assembly + shell | Patched `brcmfmac` Linux kernel driver, proprietary Broadcom firmware binary, `tcpdump` | **Extreme:** specific Broadcom chips (BCM43455c0 etc. on RPi 3B+/4/Zero 2 W) + pinned kernel versions | **Good:** dumps UDP port `5500` packets to standard `.pcap` files | External MATLAB/Python scripts (none built-in) | Exposes raw complex CSI + RSSI + frame control; firmware patch bugs can corrupt headers silently | Academic/intermittent; community branches chase newer RPi OS kernels (4.19 → 5.15 → 6.x) |
| **[`wifisensing`](https://github.com/wifisensing)** (**PicoScenes**, [ps.zpj.io](https://ps.zpj.io)) | Multi-NIC + SDR Wi-Fi ISAC research platform | C++ (core) + MATLAB/Python parsers | Out-of-tree `picoscenes-driver-modules`, Boost/C++ runtime, closed-source core binaries | Intel AX200/AX210/5300, QCA9300, NI USRP (SDR requires commercial Pro license) | **Strong:** self-describing `.csi` binary container with `muClock` timestamps | Plugin-based + MATLAB/Python toolboxes | High-coherence timestamping, carrier-frequency-offset & sampling-offset metadata | Maintained academically by Zhiping Jiang's team; **dual-licensed / partly closed-source** |
| **[`KuskoSoft/FeitCSI`](https://github.com/KuskoSoft/FeitCSI)** + `FeitCSI-iwlwifi` | Open-source Intel AX200/AX210 CSI & FTM extractor | C (kernel module) + C++ (CLI) | Customized `iwlwifi`/mac80211 backport via DKMS (`.deb`), netlink sockets | **High:** Intel AX200/AX210 NICs + Linux kernel headers (Ubuntu/Debian DKMS) | Structured binary stream (`CSI data \| CSI data` with per-frame header) | CLI + external Python/MATLAB parsers (supported in `CSIKit`) | Clean per-frame metadata (`ftm_clock`, `num_rx`, `num_tx`, `num_subcarriers`, timestamp) | Active open-source niche project; suffers ongoing Linux kernel API breakage (e.g., 6.8 → 6.11+) |
| **[`Gi-z/CSIKit`](https://github.com/Gi-z/CSIKit)** | Cross-chipset CSI parsing & preprocessing library | Python | NumPy, SciPy | **Zero** (offline parser unifying 6+ vendor formats) | **First-class:** parses Intel 5300, Atheros, Nexmon, ESP32, FeitCSI, PicoScenes | Matplotlib/NumPy heatmaps & batch plots | Canonical `CSIData` stores parse error logs and backend provenance alongside `CSIFrame`s | Maintained intermittently (v2.5+ added FeitCSI via community PRs); Python-only batch orientation |

---

## 2. Deep-Dive Group A: SDR & Spectrum Waterfall Patterns

### 2.1 Subprocess Pipe Wrapping (`QSpectrumAnalyzer` / `hackrf_sweep`) vs. Native Bindings (`SDR++` / `gqrx`)

A foundational architectural fork in open-source SDR software is how the host application talks to radio hardware:

1. **In-Process Native Library / Plugin Bindings (`SDR++`, `gqrx`, `SDRangel`):** The application links directly against `libhackrf`, `librtlsdr`, `libsoapysdr`, or GNU Radio's `gr-osmosdr` inside its own address space, pulling raw I/Q samples over `libusb` callbacks into lock-free ring buffers (`dsp::stream<T>` in `SDR++`) and running its own FFT/DSP pipeline.
2. **Process-Isolated CLI Subprocess Pipes (`QSpectrumAnalyzer`, `PhantomSDR-Plus`):** The UI/server spawns an official, standalone vendor executable (`hackrf_sweep`, `soapy_power`, `rtl_power`, `hackrf_transfer`) as a child process and consumes structured sweeps or raw samples from `stdout` / `stdin`.

#### What Works Well in Subprocess Wrapping
- **Zero C-ABI Crash Coupling & Clean Receive-Only Boundary:** A `libusb` stall, USB hot-unplug segfault, or driver firmware mismatch kills only the child process—never the viewer or CLI core. Moreover, spawning `hackrf_sweep` structurally enforces a **receive-only** posture without importing any TX-capable `libhackrf` symbols into SeeFi's Rust binary.
- **Automatic Compatibility with HackRF Pro (`Praline`) Firmware Evolution:** Verification of [`greatscottgadgets/hackrf`](https://github.com/greatscottgadgets/hackrf) reveals a critical operational constraint for SeeFi's stated first radio target (**HackRF Pro**, codename *Praline*): Great Scott Gadgets enforces **strict version matching** between flash-resident firmware and host tools (`libhackrf` / `hackrf_sweep`), throwing error `-1005` (`feature not supported by installed firmware`) on mismatches. Furthermore, DFU RAM-booted HackRF Pro states cannot stream sweeps because the FPGA bitstream exceeds RAM bootstrap limits. Wrapping the user's matched, vendor-installed `hackrf_sweep` binary inherits upstream Praline radio/FPGA API compatibility automatically instead of forcing SeeFi to reverse-engineer and maintain a custom USB protocol driver.
- **Zero-Hardware Core Portability:** As `PhantomSDR-Plus` demonstrated with its `stdin` pipe design, treating hardware ingestion as an external producer means the core engine cannot tell the difference between a live subprocess pipe, a saved local recording, and a synthetic generator—except via an explicit provenance tag!

#### Exact `hackrf_sweep` Wire Contract & Documented Failure Modes in `QSpectrumAnalyzer`
When invoked in CSV mode, `hackrf_sweep` emits lines structured as:

```text
date, time, hz_low, hz_high, hz_bin_width, num_samples, dB_1, dB_2, ..., dB_n
```

Internally (`hackrf_sweep.c`), the radio steps across the requested span at 20 MSPS, applies baseband filtering, and uses an **interleaved dual-sub-band scheme** to discard DC spikes and filter roll-off edges—emitting **two separate CSV rows per tuning step** (typically two cleaner 5 MHz inner chunks). Crucially, inspecting the issue trackers of [`greatscottgadgets/hackrf`](https://github.com/greatscottgadgets/hackrf) and [`xmikos/qspectrumanalyzer`](https://github.com/xmikos/qspectrumanalyzer) exposes four recurring failure modes that SeeFi must engineer around from day one:

| Failure Mode | Verified Upstream Mechanism | Why `QSpectrumAnalyzer` Broke | SeeFi Engineering Mitigation |
|---|---|---|---|
| **Mid-sweep timestamp drift** | `hackrf` Issue #1098: `date, time` is stamped dynamically upon USB transfer arrival, so timestamps advance *within* a single logical sweep pass. | Tools grouping rows strictly by matching timestamp strings split or misalign sweeps. | Group logical sweeps by monotonic `hz_low` wrap-around (`hz_low_next <= hz_low_prev`), while preserving per-segment `[t_start, t_end]` acquisition intervals so stepped-sweep non-simultaneity remains truthful. |
| **Dropped sub-bands / variable bin counts** | `hackrf` Issue #362: under host CPU load, USB overruns drop packets mid-sweep, yielding missing sub-bands or fewer bins than `num_samples`. | `QSpectrumAnalyzer` pre-allocated fixed-width NumPy arrays on sweep #1 and crashed or discarded entire sweeps when bin counts changed. | Index into a sparse/explicitly binned frequency grid where every unreceived bin is typed as `BinValue::Missing` (rendered as a blank gap, never zero-filled or interpolated). |
| **Python stdout parsing bottleneck & UI hangs** | High-speed `hackrf_sweep` output (up to ~8 GHz/s sweep rate) saturates Python string splitting on the GUI/reader loop. | Blocking reads froze the Qt main loop, leaving `hackrf_sweep` orphaned as a runaway background process. | Parse in a dedicated Rust I/O worker thread with bounded ring-channel backpressure, explicit `dropped_rows` counters, and RAII process-group cleanup (`kill_on_drop`). |
| **Interleaved boundary & scaling artifacts** | `hackrf` Issues #1428 / #1335: misinterpreting interleaved `hz_low`–`hz_high` boundaries or non-power-of-two bin widths produces white stripe artifacts in companion scripts (`plotsweep.py`). | Naive sequential row concatenation assumes contiguous non-interleaved frequency ordering. | Validate `hz_low < hz_high`, compute bin centers strictly from `(hz_low, hz_bin_width, idx)`, reject malformed/non-monotonic rows with counted parse diagnostics, and test with synthetic non-monotonic fixtures (explicitly required by [`docs/research.md`](../research.md)). |

> **Note on Binary Mode:** `hackrf_sweep` also supports a binary output flag (`-B`) that eliminates ASCII float-formatting overhead; however, CSV mode is human-inspectable, self-describing with timestamps, and already used across third-party tools. A SeeFi adapter can support CSV first (bounded local replay + low-rate live bench tests) while keeping the wire parser isolated behind a trait if binary framing is ever needed.

---

### 2.2 Offline-First Inspection & Tile/Viewport Caching (`miek/inspectrum`)

While live receivers like `SDR++` and `gqrx` dominate casual RF browsing, **`miek/inspectrum`** is universally regarded as the open-source gold standard for rigorous RF signal inspection—precisely because it made the radical architectural decision to be **offline-first** (it does not support live streaming at all).

Key architectural primitives verified in `miek/inspectrum`:
1. **Normalized `InputSource` + `mmap` Random Access:** `InputSource` abstracts file formats (raw `.cf32`, `.cs16`, `.cu8`, and **SigMF** `.sigmf-meta`/`.sigmf-data` pairs) into a uniform internal stream of `std::complex<float>`, backed by OS-level memory mapping (`mmap`) so captures exceeding 100 GB can be scrubbed instantaneously without loading into RAM.
2. **Keyed Tile Cache (`SpectrogramPlot` + `TileCacheKey`):** Rather than recomputing the whole screen on every pan/zoom event, `inspectrum` partitions the time-frequency plane into discrete cached tiles keyed by `(sample_offset, fft_size, zoom_level, ...)` via `TileCacheKey`. Background worker threads run FFTW on missing visible tiles only and notify the Qt UI thread asynchronously when tiles are ready to blit via custom `QPainter` routines.
3. **Derived Plots & Synchronized Precision Cursors:** Secondary `TracePlot` views (amplitude, phase, frequency, raw IQ) share the exact sample-index coordinate axis with `SpectrogramPlot`. Moving a measurement cursor gives exact differential time/frequency/symbol-rate readouts rather than approximate pixel guesses.

**Why this matters profoundly for SeeFi:**
Live-first architectures (`SDR++`, `gqrx`) bake scrolling state into the GPU texture and discard historical samples once they scroll off-screen—making pause/scrub comparison, deterministic regression testing, and headless CLI parity painful afterthoughts. By contrast, an **offline-first immutable ring/log model** (like `inspectrum`'s indexed sample store, scaled down for SeeFi's bounded aggregate sweep records rather than 100 GB raw IQ) ensures:
- Freezing a frame (`Space`) and inspecting a hop or gap is a pure viewport query over immutable indexed records—never a race against a scrolling framebuffer.
- Identical synthetic and replay fixtures feed both the headless CLI textual receipt generator and the desktop renderer, enabling exact before/after visual verification at fixed scale and window size (as specified in [`docs/visual-direction.md`](../visual-direction.md)).

---

### 2.3 Waterfall Rendering Data Structures & Perceptual Honesty (`SDR++`, `gqrx`, `OpenWebRX`, `NovaSDR`)

Inspecting `SDR++` (`core/src/gui/widgets/waterfall.cpp`), `gqrx` (`plotter.cpp` / `CPlotter`), `OpenWebRX`, and `PhantomSDR-Plus`/`NovaSDR` reveals four distinct engineering mechanics that govern waterfall legibility and tail latency:

```mermaid
flowchart LR
    A["Sweep or FFT Row (bins, timestamp, quality)"] --> B["Peak-Preserving Resampler (max-pool / min-max)"]
    B --> C["Gap & Scale Mapper (missing sentinel; clamped bounds)"]
    C --> D["256-Entry Sequential LUT (navy-teal-amber / grayscale)"]
    D --> E["Ring-Indexed Row Store / Circular 2D Texture"]
```

1. **Row Storage & GPU Upload Strategy:**
   - *Legacy CPU shift (`gqrx` historical `QPixmap` pattern):* Shifting an entire 2D bitmap downward on CPU every frame wastes memory bandwidth and causes tail-latency spikes on HiDPI displays.
   - *Circular 2D Texture / Ring Buffer (`SDR++` OpenGL + Dear ImGui):* Maintain a fixed-height 2D texture (or tile strip) with a monotonic write-row index `head`. Each new sweep row requires only an $O(W)$ single-row texture upload (`glTexSubImage2D` / equivalent) and an $O(1)$ shader UV-offset shift (or two-quad split draw) so zero pixels are ever memmoved! On viewport resize or min/max scale change, re-rasterize visible rows from the **retained float dB history ring**, never by re-quantizing already-colored RGB pixels.
   - *Multi-level pyramid decimation (`PhantomSDR-Plus`/`NovaSDR`):* Pre-computing power-of-two frequency/time mip levels keeps wide-span zoom instantaneous and avoids aliasing.
2. **Peak-Preserving Horizontal Downsampling (Critical Invariant):**
   - When a sweep contains 4,096 frequency bins and the viewport is 800 pixels wide (`docs/visual-direction.md` explicitly mandates legibility at 800×600), naive nearest-neighbor or mean averaging **erases narrowband signals** (a 1-bin narrowband carrier averaged with 4 noise bins drops by ~7 dB and disappears!).
   - Both `SDR++` (`waterfall.cpp`) and `gqrx` (`CPlotter`) use **peak-detect / `max`-pooling** across each pixel column's mapped bin interval for the waterfall and spectrum trace—ensuring narrowband spikes remain visible regardless of zoom level. Showing *both* max and mean/min envelope on the upper frequency trace further exposes whether a pixel column was resampled (directly fulfilling `visual-direction.md`'s *"Show what was resampled or clipped"* rule).
3. **Scaling, Auto-Range, and Unit Honesty:**
   - `OpenWebRX` uses rolling histogram auto-ranging to keep noise floors centered during band changes, while `SDR++` and `gqrx` expose manual min/max sliders in **dBFS** (decibels relative to full scale).
   - **Pitfall:** Unbounded automatic scaling hides real power shifts (e.g., an attenuator or gain change looks identical to steady power!), and several legacy SDR tools label raw uncalibrated receiver output as "dBm". SeeFi must keep scale bounds explicit, lockable for A/B comparison, and labeled as uncalibrated relative dB / dBFS-like power unless a calibration table is attached.
4. **Colormap Honesty vs. Rainbow Defaults:**
   - `gqrx` and `OpenWebRX` ship classic rainbow/Jet/Turbo colormaps that create false perceptual luminance bands (bright yellow/cyan stripes at arbitrary mid-range values) and break completely in monochrome/colorblind viewing.
   - Pre-computed 256-entry 1D RGBA LUTs make swapping palettes zero-cost—allowing SeeFi to enforce a perceptually monotonic luminance ramp (near-black navy → teal → warm ivory/amber) plus a high-contrast grayscale LUT where peaks and labeled gap bands remain strictly separable without hue.
5. **The Universal Live-SDR Blind Spot — Time-Axis Gap Compression:**
   - Almost every live SDR waterfall (`SDR++`, `gqrx`, `OpenWebRX`, `QSpectrumAnalyzer`) treats the vertical Y-axis as **row index** ("append next arrival at top") rather than **physical wall/monotonic time**. If USB stalls for 4 seconds or `hackrf_sweep` drops 20 sweeps, the waterfall stitches Row $t$ directly against Row $t+4\text{s}$—visually fabricating continuity!
   - SeeFi must break with this SDR convention: map Y coordinates against timestamps (or insert explicit, visually distinct **blank/hatched gap bands** with duration annotations whenever $\Delta t > k \cdot \Delta t_{\text{nominal}}$), so a missing acquisition window is never mistaken for a quiet noise floor.

---

### 2.4 Current State of the Rust SDR & DSP Ecosystem

An empirical audit of Rust crates on [crates.io](https://crates.io) and GitHub shows a sharp divide between **rock-solid numerical DSP crates** and **young/volatile hardware-driver crates**:

| Layer | Representative Crates | Verified Maturity & Technical Assessment | Recommendation for SeeFi |
|---|---|---|---|
| **Core FFT / Spectral Math** | [`rustfft`](https://crates.io/crates/rustfft) ([`ejmahler/RustFFT`](https://github.com/ejmahler/RustFFT)), [`spectrum-analyzer`](https://crates.io/crates/spectrum-analyzer) ([`phip1611/spectrum-analyzer`](https://github.com/phip1611/spectrum-analyzer)) | **Production-ready.** `RustFFT` is pure Rust, zero C deps, tens of millions of downloads, automatic runtime SIMD dispatch (AVX/FMA/SSE4.1, AArch64 NEON, WASM SIMD). `spectrum-analyzer` v2.x is `no_std`+`alloc` with clean windowing (Hann, Hamming, Flat Top). | **Adopt if/when IQ FFT is needed.** Note: SeeFi's Phase 1–2 swept-power replay consumes already-binned power arrays from synthetic fixtures or `hackrf_sweep`, requiring **zero** FFT crate initially! |
| **Async SDR Flowgraph Runtime** | [`FutureSDR`](https://github.com/FutureSDR/FutureSDR) | **Active research-grade runtime.** Impressive heterogeneous scheduler (CPU, WGPU/Vulkan, Zynq FPGA, WASM) with IEEE 802.11/LoRa examples; underwent major internal refactoring; maintainers historically advised git workspace consumption over locked crates.io versions due to rapid evolution. | **Reject for SeeFi core.** Pulls massive async/flowgraph/WGPU machinery to solve multi-accelerator streaming demodulation—far heavier than SeeFi's dependency-light replay & waterfall core. |
| **Hardware Abstraction Layer** | [`seify`](https://github.com/FutureSDR/seify), [`soapysdr`](https://crates.io/crates/soapysdr) ([`kevinmehall/rust-soapysdr`](https://github.com/kevinmehall/rust-soapysdr)) | `rust-soapysdr` is actively maintained (Rust 1.85 / Edition 2024 ready) and wraps C `libsoapysdr`. `seify` relies on SoapySDR for broad stability while marking native Rust drivers (like `seify-rtlsdr`) **experimental**. | **Defer / Reject for Phase 1–2.** Reintroduces system C library + dynamically loaded SoapySDR hardware module packaging complexity across OSes, directly contravening `docs/research.md`'s preference for vendor CLI output over USB bindings. |
| **Direct HackRF USB Crates** | [`hackrfone`](https://crates.io/crates/hackrfone) ([`newAM/hackrfone`](https://github.com/newAM/hackrfone)), [`rs-hackrf`](https://crates.io/crates/rs-hackrf), legacy [`libhackrf`](https://crates.io/crates/libhackrf) | `hackrfone` and `rs-hackrf` eliminate `libusb`/C deps via pure-Rust `nusb`—clean engineering for **HackRF One**. Older C wrapper `libhackrf` (`connorslade/libhackrf-rs`) has been static since ~2021. | **Reject for HackRF Pro live ingest.** Pure-Rust USB re-implementations target HackRF One's legacy USB control commands and risk incompatibility with HackRF Pro (*Praline*)'s FPGA/radio API extensions and strict firmware-version contracts. |

---

## 3. Deep-Dive Group B: Wi-Fi CSI & Motion Sensing Patterns

### 3.1 Zero-ML Transparent Signal Processing in `ESPectre` (`francescopace/espectre`)

[`francescopace/espectre`](https://github.com/francescopace/espectre) (and Adafruit's Feather ESP32-S3 Reverse TFT port at [`adafruit/espectre`](https://github.com/adafruit/espectre)) is the single highest-leverage open-source reference for **SeeFi Issue #1**, because it proves how far a **100% deterministic, zero-ML, inspectable DSP pipeline** can go on a ~$10 commodity ESP32 before any neural network is ever touched.

#### Verified 5-Stage `ESPectre` Signal Pipeline (per `micro-espectre/ALGORITHMS.md` & C++ SDK)

```mermaid
flowchart LR
    A["1. Boot Gain Lock (~300 pkts / 3s) or CV fallback"] --> B["2. NBVI Calibration (K~12 quiet subcarriers)"]
    B --> C["3. Spatial Turbulence (std or CV across K)"]
    C --> D["4. Conditioning (Hampel MAD + Butterworth/SG)"]
    D --> E["5. Lazy Moving Variance (W~75-100 vs P95)"]
```

1. **Hardware Stabilization (`gain_lock`):** Unconstrained ESP32 Automatic Gain Control (AGC) and FFT scaling cause CSI amplitudes to jump $\pm 20\text{–}30\%$ even in an empty room. `ESPectre` runs an initial ~300-packet (~3 s) calibration window to measure median AGC/FFT gain and freezes hardware gain (`auto`, `enabled`, or `disabled` modes; `auto` skips locking if signal strength near the AP risks saturation).
2. **Automated Subcarrier Selection — NBVI (Normalized Baseline Variability Index):** Rather than hardcoding subcarrier indices (which fail across channels, routers, and multipath nulls), `ESPectre` scores guard-band-excluded candidate subcarrier subsets during baseline calibration using the mean Coefficient of Variation:
   $$\text{NBVI} = \frac{1}{K} \sum_{k=1}^{K} \frac{\sigma_k}{\mu_k}$$
   Recent versions evaluate multiple selection strategies per calibration window (*Entropy Spaced*, *MAD Clustered*, *Classic Spaced*, *Classic Clustered*) to pick $K \approx 12$ subcarriers (out of HT20's 52–64 subcarriers) that are temporally quiet at baseline yet physically responsive to multipath perturbation.
3. **Spatial Turbulence Extraction:** For each incoming packet $n$, amplitudes $|H_k[n]| = \sqrt{I_k^2 + Q_k^2}$ across the selected subcarriers are collapsed into a scalar *spatial turbulence* time series $t[n]$:
   - **Gain-locked mode:** raw standard deviation across selected subcarriers, $t[n] = \sigma_k(|H_k[n]|)$.
   - **Unlocked-AGC fallback:** Coefficient of Variation normalization, $t[n] = \sigma_k(|H_k[n]|) / \mu_k(|H_k[n]|)$, which cancels multiplicative global gain steps across all subcarriers!
4. **Deterministic Outlier Rejection & Smoothing:**
   - **Hampel Filter:** Sliding-window Median Absolute Deviation (MAD) detector replaces single-packet impulse spikes (corrupted frames, burst interference) without smearing genuine motion step edges.
   - **Low-Pass Smoothing:** 1st-order Butterworth low-pass (and Savitzky-Golay smoothing in documented filter configurations) suppresses high-frequency thermal/quantization jitter above physical motion bands.
5. **Moving Variance Segmentation (MVS) & Lazy Evaluation:** Computes sliding variance $\text{Var}(t[n-W+1 \dots n])$ over $W \approx 75\text{–}100$ packets and compares it against an adaptive baseline threshold ($\text{P95}_{\text{baseline}} \times \text{multiplier}$). Notably, v2.2.0 introduced **lazy variance evaluation** (computing variance only at telemetry publish ticks rather than per packet), slashing embedded CPU overhead by ~99%.
6. **Offline `.npz` Replay Verification:** Crucially, `francescopace/espectre` commits real recorded CSI datasets in `data/` (`static_presence_*_64sc_*.npz`, `motion_*_64sc_*.npz` spanning ESP32, C3, C5, C6, and S3) and replays them deterministically in both host C++ (`cnpy`) and Python test suites to guard recall and false-positive regressions!

#### Where SeeFi Must Go Beyond `ESPectre`
While `ESPectre`'s DSP pipeline is an ideal starting point for Issue #1's frozen baseline, SeeFi's scientific bar exposes three gaps in smart-home motion detectors:
- **`IDLE` ≠ "Empty":** `ESPectre` emits binary `IDLE` / `MOTION` states. Per [`docs/how-wifi-sensing-works.md`](../how-wifi-sensing-works.md), a stationary person or fixture yields `IDLE`, so SeeFi must label states strictly as **`change detected` / `no change detected` / `unavailable`**—never `empty` or `occupied`.
- **Silent Boot-Calibration Poisoning:** Auto-calibrating NBVI and P95 thresholds during the first 3 seconds assumes the room is static at boot. If a fan is running, traffic stalls, or someone walks past during calibration, the threshold is silently poisoned. SeeFi must log calibration quality metrics and enter `unavailable` / `unqualified` if baseline stability or packet cadence fails pre-checks.
- **Negative Controls & Cross-Day Generalization:** Smart-home detectors rarely measure false alarms per hour across held-out days under active confounders (oscillating fans, changing router traffic rates, dropped packets, moved chairs). SeeFi must wrap an `ESPectre`-like MVS detector inside strict whole-session/day holdout evaluation.

---

### 3.2 `espressif/esp-csi` Serial Capture, Chip Divergence & Official AGC Gain Lock

Inspecting [`espressif/esp-csi`](https://github.com/espressif/esp-csi) and Espressif's official component **`esp_csi_gain_ctrl`** surfaces concrete firmware realities that directly constrain CSI capture design:

1. **The `CSI_DATA` Serial Wire Format & UART Bottleneck:**
   Standard `esp-csi` examples emit 25–26-column ASCII CSV lines over UART:
   ```text
   CSI_DATA,type,id,mac,rssi,rate,sig_mode,mcs,bandwidth,smoothing,not_sounding,
   aggregation,stbc,fec_coding,sgi,noise_floor,ampdu_cnt,channel,secondary_channel,
   local_timestamp,ant,sig_len,rx_state,len,first_word,data
   ```
   where `data` is an ASCII integer list `"[q0,i0,q1,i1,...]"` of raw signed-byte subcarrier IQ pairs (note: byte order—Imaginary/Real vs. Real/Imaginary—and null-subcarrier padding vary by chip/IDF release and must be verified per target). At 115,200 baud, ASCII formatting immediately saturates UART and silently drops packets (`id` gaps!). Official tools require **`≥ 921,600` baud**, and 100 Hz+ or Wi-Fi 6 HE20 captures require **1.5–2.0 Mbps** (or USB-Serial-JTAG / binary UDP framing).
2. **Sharp ESP-IDF 5.x API Divergence Across Chip Generations:**
   - **Legacy 2.4 GHz chips (ESP32, S2, S3, C3):** Use `wifi_csi_config_t` with `lltf_en`, `htltf_en`, `stbc_htltf2_en`, `ltf_merge_en`, `channel_filter_en`, `manu_scale`, `shift`. Well-tested and extensively documented on **ESP32-S3**.
   - **Wi-Fi 6 / Dual-Band RISC-V chips (ESP32-C6 [2.4 GHz HE20], ESP32-C5 [2.4 + 5 GHz HE20]):** Switch to `wifi_csi_acquire_config_t` (`acquire_csi_legacy`, `acquire_csi_ht20`, `acquire_csi_ht40`, `acquire_csi_su`, `acquire_csi_mu`, `acquire_csi_dcm`, `val_scale_cfg` [0–3], `dump_ack_en`). Trying to compile legacy structs fails (`has no member named...`), and some legacy per-packet PHY metadata fields default to zero in newer IDF releases.
3. **Official `esp_csi_gain_ctrl` Component (Hardware Lock vs. Software Compensation):**
   Espressif now ships an official gain-stabilization component across ESP32/S2/S3/C3/C5/C6/C61 exposing:
   - `esp_csi_gain_ctrl_get_rx_gain(rx_ctrl, &agc_gain, &fft_gain)` — extracts per-frame AGC and FFT gain indices from `wifi_pkt_rx_ctrl_t`.
   - `esp_csi_gain_ctrl_record_rx_gain(...)` & `get_rx_gain_baseline(...)` — computes a median baseline over the initial 50–100 packets.
   - `esp_csi_gain_ctrl_set_rx_force_gain(agc, fft)` — **hard hardware gain lock** (`CONFIG_FORCE_GAIN`); Espressif explicitly warns this can cause **packet loss** if actual RSSI shifts substantially (passing `0, 0` restores AGC).
   - `esp_csi_gain_ctrl_get_gain_compensation(&comp, agc, fft)` — computes a per-packet software scaling multiplier without locking hardware gain.

**Key architectural lesson for SeeFi:** Never strip `agc_gain`, `fft_gain`, `rssi`, `noise_floor`, `channel`, `local_timestamp`, `rx_id`, or `first_word` during ingest! Recording per-packet gain metadata and `gain_lock_mode` inside SeeFi's canonical CSI frame IR lets offline analysis distinguish a genuine multipath perturbation from an AGC step or UART packet drop.

---

### 3.3 `ruvnet/RuView` Architectural Audit: Clean Boundaries vs. Epistemic Red Flags

[`docs/research.md`](../research.md) explicitly cites [`ruvnet/RuView`](https://github.com/ruvnet/RuView) as a reference for *"replay, adapter boundaries, and explicitly labelling simulation versus measured results"*, while warning that *"a rendered skeleton is not proof of live sensing."* A rigorous teardown of `RuView` and its public reception on GitHub Issues, Hacker News, and Reddit validates that caution completely—turning `RuView` into an instructive dual case study of **one modular software pattern worth abstracting** alongside **four systemic anti-patterns SeeFi must refuse to repeat**.

#### Verified Structural Ideas Worth Noting (Architecture Only)
- **Multi-Crate Rust Separation:** `RuView` organizes its Rust codebase into cleanly scoped workspace crates (`wifi-densepose-core` for domain types/traits, `wifi-densepose-signal` for DSP transforms, `wifi-densepose-hardware` for ESP32 ingest, separated from server/UI layers). Keeping pure types and DSP decoupled from transport and rendering is genuinely sound Rust engineering.
- **Uniform Source-Adapter Abstraction (`Hardware` / `Fallback` / `Simulation-Replay`):** Separating ingestion behind an adapter boundary so the pipeline can run end-to-end with zero physical hardware via deterministic mock/replay fixtures enables reproducible local testing.

#### Documented Red Flags & Anti-Patterns SeeFi Must Explicitly Reject
1. **Procedural / Mocked Pose Generation Masquerading as Live RF Inference:** Independent developer code audits posted on GitHub, Hacker News, and warning forks (specifically inspecting server routines such as `derive_single_person_pose` and runtime pipelines) documented that headline "WiFi DensePose" 17-keypoint COCO skeleton outputs relied on hardcoded/procedural/mocked generation logic rather than a verified, reproducible ML model mapping raw commodity ESP32 CSI to 3D human joints.
2. **Epistemic Conflation Behind Sci-Fi Visualization:** Packaging vastly different input modalities—ESP32 CSI, coarse host NIC RSSI fallback, optional camera depth (MiDaS), and synthetic simulation—into the same Three.js 3D skeleton viewer with "Tactical" and "Neon Glow" presets actively deceives the observer. A skeleton rig implies centimeter spatial precision that a single link or RSSI scalar physically cannot capture.
3. **Academic Citation Laundering ("Science-Washing"):** Marketing copy invoking Carnegie Mellon's *DensePose From WiFi* (2023) to claim "ordinary Wi-Fi turns into camera-free pose and vital-sign intelligence" obscures the gap between controlled multi-antenna paired-camera lab supervision and uncalibrated home hardware.
4. **Reproducibility & Governance Failures:** Community reports across Hacker News and Reddit highlighted broken deployments/missing containers, anomalous GitHub star inflation, and closure or hiding of critical reproducibility issues. For SeeFi, a tool's credibility rests on **falsifiable offline fixtures, visible abstention/error states, and zero theatrical visualization**.

---

### 3.4 Cross-Chipset Linux / NIC CSI Tools & The Kernel-Driver Maintenance Tax

Linux PC / SBC CSI extraction tools represent a completely different hardware strategy from microcontrollers like ESP32—offering wider bandwidths (40/80/160 MHz, 5/6 GHz, multi-antenna MIMO) at a steep systems-maintenance price:

| Tool | Extraction Mechanism | Captured Format & Strengths | Documented Maintenance Pain |
|---|---|---|---|
| **[`seemoo-lab/nexmon_csi`](https://github.com/seemoo-lab/nexmon_csi)** | **Proprietary firmware binary patching** (injects C/ARM patches into Broadcom Wi-Fi SoC firmware) + patched `brcmfmac` kernel driver. | Encapsulates CSI inside UDP packets to port **`5500`**, captured with standard `tcpdump` into `.pcap` files. Low cost on Raspberry Pi 3B+/4/Zero 2 W. | **Severe kernel & chip lock-in:** every Linux kernel jump (4.19 → 5.4 → 5.10 → 5.15 → 6.x) breaks patched `brcmfmac` builds; restricted to narrow Broadcom chipsets; fragile firmware binary offsets. |
| **[`KuskoSoft/FeitCSI`](https://github.com/KuskoSoft/FeitCSI)** + `FeitCSI-iwlwifi` | **Out-of-tree Linux kernel driver fork** (`iwlwifi`/mac80211 backport built via **DKMS** `.deb`) + user-space CLI over **netlink sockets**. | Modern Intel AX200/AX210 (2.4/5/6 GHz, 20–160 MHz, MIMO + Fine Timing Measurement). Clean binary blocks (`csi_size`, `ftm_clock`, `timestamp`, `num_rx`, `num_tx`, `num_subcarriers` + `[sc, rx, tx]` complex matrix). Fully open-source. | **Ongoing kernel API churn:** while DKMS automates rebuilds on Ubuntu 24.04 (Kernel 6.8), upstream `mac80211`/`iwlwifi` changes across kernel jumps (e.g., 6.8 → 6.11+) routinely break out-of-tree compilation until backports catch up. Requires root & custom kernel modules on the host machine. |
| **[`wifisensing`](https://github.com/wifisensing) (PicoScenes)** | Custom kernel modules (`picoscenes-driver-modules`) + C++ ISAC middleware + closed-source core components. | Gold-standard research coherence across Intel AX200/AX210/5300, QCA9300, and NI USRPs; rich self-describing `.csi` container with `muClock` timing & phase/CFO metadata. | **Closed-source & dual-licensed:** free tier for COTS NICs, commercial Pro license for SDRs; kernel module dependency still pins Linux host environments. |
| **[`Gi-z/CSIKit`](https://github.com/Gi-z/CSIKit)** | **Zero driver code.** Pure Python offline format translator (`Reader` -> `CSIData` + `CSIFrame`). | Unifies **6+ heterogeneous backends** (Intel 5300, Atheros, Nexmon, ESP32, FeitCSI, PicoScenes) into one `csi_matrix` + metadata + parse-error-log representation. | Python batch-oriented (not low-latency Rust streaming), intermittent maintenance—but its **architectural decoupling is the exact right pattern**. |

**Verdict on NIC Kernel Patching vs. External ESP32 Microcontroller for SeeFi Issue #1:**
Patching the host workstation's Linux Wi-Fi kernel driver (`FeitCSI-iwlwifi`, `nexmon_csi`, `PicoScenes`) inflicts a perpetual kernel-upgrade maintenance tax, requires root privileges, breaks Wi-Fi networking on the host, and blocks portability. Conversely, an **external ESP32-S3 or ESP32-C5/C6 node pair** (talking over USB serial or local isolated UDP) keeps the host OS stock and unpatched—while adopting a `CSIKit`-style canonical frame IR ensures that if a Linux bench ever captures a `FeitCSI` binary file or `Nexmon` `.pcap` offline, SeeFi can ingest it through a pure offline reader adapter without ever touching kernel space!

---

## 4. Synthesized Architectural Pattern Catalog for SeeFi

### 4.1 Seven Proven Patterns to Adopt

1. **Canonical Vendor-Agnostic Frame IR with Mandatory Provenance (`CSIKit` + `inspectrum` + hardened `RuView` boundaries)**
   - Define two strictly separate Rust core data models—**`SpectrumFrame` (Issue #2)** and **`CsiFrame` (Issue #1)**—so spectrum energy and channel-state estimates can never be type-confused.
   - Every record carries an explicit `SourceProvenance` enum (`Synthetic`, `Replay { fixture_id, sha256 }`, `Live { adapter, device_id }`), unit descriptor (`RelativeDbfsLike`, `CalibratedDbm { ref_id }`), monotonic & wall timestamps, and explicit quality/gap metadata.
2. **Process-Isolated Vendor Subprocess Ingest (`QSpectrumAnalyzer` + `PhantomSDR-Plus` stdin/stdout isolation, fixed in Rust)**
   - Never link `libusb`, `libhackrf`, or kernel CSI modules into the SeeFi core. Spawn official receive-only vendor binaries (`hackrf_sweep`) or read isolated serial/UDP streams in a dedicated worker thread with bounded channels, non-blocking line/frame parsing, explicit drop counters, and RAII child-process termination.
3. **Offline-First Deterministic Replay Fixtures as the Single Source of Truth (`inspectrum` SigMF + `ESPectre` `.npz` CI suites)**
   - Commit small, versioned, checksummed synthetic and aggregate-only bench replay fixtures (JSONL or compact versioned binary + JSON sidecar metadata, modeled conceptually on SigMF's data/meta split).
   - Every parser, gap detector, baseline motion statistic, CLI summary, and desktop waterfall screenshot test runs offline against these identical fixtures with zero radio hardware attached.
4. **Zero-ML Transparent Signal-Change Baseline with Explicit Abstention (`ESPectre` MVS/NBVI/Hampel, upgraded for lab rigor)**
   - Freeze a purely deterministic Issue #1 baseline before considering any ML: per-frame gain-lock/CV amplitude normalization → guard-excluded subcarrier selection (NBVI-style) → Hampel MAD outlier filter → Butterworth low-pass → Moving Variance Segmentation (MVS).
   - Add an explicit **Quality Gate** producing `Unavailable` / `Abstain` whenever packet rate drops, gain jumps without lock, or baseline calibration fails stability bounds—and enforce whole-session/whole-day holdout splits.
5. **Decoupled Float History Ring + Peak-Preserving Rendering (`SDR++` LUT/max-pool + `inspectrum` viewport model + honest gap bands)**
   - Retain raw floating-point sweep rows in a bounded in-memory ring (indexed by timestamp, not just arrival count). Render via a circular GPU 2D row texture (or lightweight native canvas/texture blit) mapped through a 256-entry perceptually monotonic LUT (`navy → teal → ivory/amber` + high-contrast grayscale).
   - Apply **peak-preserving (`max`-pooling)** horizontal bin reduction when `bins > pixels`, annotate clipping/resampling, and render missing acquisition windows as **true blank/labeled time gaps**.
6. **First-Class Acquisition-Quality, Clock & Gain Telemetry (`esp_csi_gain_ctrl` + `hackrf_sweep` #1098/#362 lessons)**
   - Treat hardware anomalies as primary data, not log noise: track `sweep_segment_span_ms`, `missing_bin_count`, `non_monotonic_timestamp_count`, `agc_gain`, `fft_gain`, `gain_locked`, and `device_disconnected` directly in stream events so both the CLI receipt and desktop status strip expose every defect visibly.
7. **Single-Source Dependency-Light Rust Core Driving Both CLI Receipts and Desktop UI (`NovaSDR` Rust core ethos without web bloat)**
   - Structure the workspace cleanly (e.g., `seefi-core` [zero GUI/OS-radio deps], `seefi-cli` [replay, textual summary, aggregate receipts], and later `seefi-ui` [thin viewport renderer over `seefi-core`]). A nonvisual textual summary and the hero waterfall screen must always be derived from the exact same `seefi-core` snapshot.

---

### 4.2 Seven Recurring Open-Source Anti-Patterns to Reject

1. **In-Process `libusb` / Patched Kernel-Driver Coupling**
   - *Observed in:* `nexmon_csi` (`brcmfmac` lock-in), `FeitCSI-iwlwifi` (kernel 6.8→6.11 DKMS breakage), `libhackrf` C-ABI lockstep.
   - *Why reject:* Turns a portable local lab tool into a root-privileged, kernel-pinned maintenance trap and couples GUI stability to USB driver faults.
2. **Silent Time-Axis Gap Compression**
   - *Observed in:* `QSpectrumAnalyzer`, `gqrx`, `SDR++`, `OpenWebRX`, naive `esp-csi` UART loggers.
   - *Why reject:* Appending each received sweep/packet onto the next pixel row erases dropped seconds and makes receiver outages look like quiet spectrum or stationary rooms.
3. **Perceptually Broken Rainbow Colormaps & Uncalibrated "dBm" Claims**
   - *Observed in:* Default Jet/rainbow palettes in `gqrx`/`OpenWebRX`; uncalibrated sweep outputs casually labeled "dBm".
   - *Why reject:* False luminance edges invent visual features, break monochrome accessibility, and misrepresent uncalibrated receiver ADC counts as physical field strength.
4. **Fixed-Size Sweep Allocation & Blocking Stdout Parsing on the UI Thread**
   - *Observed in:* `QSpectrumAnalyzer` + `hackrf_sweep` (Issue #362 crashes on dropped bins; UI freezes leaving orphaned `hackrf_sweep` processes).
   - *Why reject:* Real USB pipes drop chunks and shift timestamps mid-sweep (`hackrf` #1098); parsers must tolerate partial rows, variable lengths, and non-monotonic inputs gracefully.
5. **Frame-Level Random Train/Test Splits & Unaudited Boot-Time Calibration**
   - *Observed in:* Academic Wi-Fi pose/CSI repos (warned against in [`docs/how-wifi-sensing-works.md`](../how-wifi-sensing-works.md) for CMU DensePose); unguarded 3-second boot calibration in smart-home motion sketches.
   - *Why reject:* Adjacent frames leak room/link fingerprint, inflating offline accuracy while failing across days or moved furniture; unguarded boot calibration silently bakes transient interference into thresholds.
6. **Speculative Silhouette, Map, or Skeleton Rendering from Ambiguous RF Features**
   - *Observed in:* `ruvnet/RuView`'s 17-keypoint Three.js / "Neon Glow" / "Tactical" rigs (audited as relying on procedural/mocked pose logic) and marketing hype conflating RSSI/CSI with cameras.
   - *Why reject:* Violates SeeFi's core ethical and scientific premise—never draw geometry, occupancy, identity, or human outlines that the physical sensor did not measure.
7. **Heavyweight Framework & Transitive Dependency Bloat**
   - *Observed in:* `SDRangel` / GNU Radio multi-GB C++ stacks, `FutureSDR` heterogeneous flowgraph runtimes, Electron/Tauri + Three.js full-stack web dashboards (`RuView`).
   - *Why reject:* Violates [`docs/visual-direction.md`](../visual-direction.md)'s mandate for a lean, single-core Rust build with predictable redraw tail latency and zero unnecessary runtime layers.

---

## 5. Direct Implications for SeeFi (Issues #1–#3)

> *Note on issue scope:* Issues #1 and #2 are explicitly referenced in [`docs/how-wifi-sensing-works.md`](../how-wifi-sensing-works.md). Issue #3's private GitHub issue text is outside the local repository; its mapping below aligns directly with [`docs/visual-direction.md`](../visual-direction.md) (*First Instrument Screen / Desktop Waterfall Viewer*).

### Issue #1 — Wi-Fi CSI Motion Sensing on a Consented Lab Link
- **Hardware starting point:** Prefer a dedicated external **ESP32-S3** (mature 2.4 GHz `esp-csi` + `ESPectre` baseline) or **ESP32-C5** (if 5 GHz dual-band evaluation is desired later, accounting for ESP-IDF 5.x `wifi_csi_acquire_config_t` differences) over host Linux kernel-patched NICs (`FeitCSI`/`Nexmon`). Run serial at **≥ 921,600 baud** (or binary UDP framing on an isolated link) and log `rx_id` continuity to detect UART drops.
- **Gain-control hygiene:** Capture per-packet `agc_gain`, `fft_gain`, `rssi`, `noise_floor`, and `gain_lock_mode` using Espressif's official `esp_csi_gain_ctrl` metadata—testing *both* hardware gain-lock (watching for packet loss) and software gain compensation / CV normalization.
- **Frozen baseline implementation:** Port the transparent `ESPectre` DSP chain (guard-excluded NBVI-style subcarrier selection → spatial turbulence → Hampel MAD filter → 1st-order Butterworth low-pass → Moving Variance Segmentation) into `seefi-core` in pure Rust, adding an explicit **`Unavailable` / `Abstain`** gate when packet cadence or baseline quality degrades.
- **Evaluation & documentation hygiene:** Mirror `ESPectre`'s offline `.npz`/binary replay CI pattern using whole-session/day holdouts with mechanical-fixture motion and negative controls (fan, traffic shift, dropped packets, stationary object). In a future docs edit, update [`docs/research.md`](../research.md) to cite upstream [`francescopace/espectre`](https://github.com/francescopace/espectre) alongside Adafruit's Feather port [`adafruit/espectre`](https://github.com/adafruit/espectre).

### Issue #2 — HackRF Spectrum Replay & Optional Receive-Only Live Ingest
- **Adapter architecture:** Implement `seefi-core`'s sweep ingest strictly against a canonical sparse-binned `SweepFrame` IR fed by: (1) an in-memory **Synthetic** fixture generator (steady narrowband carrier, known frequency hop, nearby bursts, weak signal near floor, and deliberate missing-time gap), (2) a bounded local **Replay** reader, and (3) later, an optional Linux-first **Live** subprocess wrapper around official vendor `hackrf_sweep`.
- **Harden against verified `hackrf_sweep` quirks:** Handle interleaved 5 MHz sub-bands, mid-sweep timestamp drift (`hackrf` #1098), partial/dropped rows (`hackrf` #362), and non-monotonic inputs as first-class unit-tested invariants. Verify `hackrf_sweep` exit codes (e.g., `-1005` firmware mismatch on HackRF Pro *Praline*) and surface device disconnect explicitly in CLI output and UI status strip.
- **Avoid Rust USB driver crates for now:** Do not add `hackrfone`, `rs-hackrf`, `soapysdr`, or `FutureSDR` to `Cargo.toml`; revisit only if vendor `hackrf_sweep` proves insufficient after Issue #2 bench qualification.

### Issue #3 — Visual Direction & First Desktop Waterfall Screen ([`docs/visual-direction.md`](../visual-direction.md))
- **Hybrid `inspectrum` + `SDR++` rendering core:** Combine `inspectrum`'s offline-first immutable indexed viewport (instant `Space` pause/scrub, synchronized trace + waterfall frequency cursor, exact time/frequency/level readout) with `SDR++`'s O(1)-scroll circular row texture and 256-entry pre-computed LUTs (sequential `navy → teal → ivory/amber` plus high-contrast monochrome).
- **Truthful resampling & gap rendering:** Enforce peak-preserving (`max`-pool) frequency decimation so narrowband signals stay razor-sharp at 800×600, display resampling/clipping indicators on the aligned upper trace, lock auto-scale bounds visibly for A/B comparison, and render dropped acquisition windows as unmistakable blank/labeled time bands.
- **Single-source acceptance artifacts:** Generate the required nonvisual textual summary, labeled trace, hero still, and paused hop/gap still from the exact same `seefi-core` fixture state and measure first meaningful frame and redraw tail latency on the named Linux host.

---

## 6. High-Leverage Open Questions Surfaced by the Teardown

1. **Canonical On-Disk Replay Schema (JSONL vs. SigMF-Style Binary + JSON Sidecar):**
   Should SeeFi's Phase 1 aggregate-only sweep and CSI replay fixtures use line-delimited **JSONL** (maximally human-auditable, trivial diffing in git, zero extra binary parser crates) or a **SigMF-inspired paired format** (compact versioned binary `.seefi-bin` + `.seefi-meta.json` sidecar) to keep multi-minute 100 Hz CSI / wideband sweep recordings small and `mmap`-friendly like `inspectrum`?
2. **ESP32-S3 (2.4 GHz Mature) vs. ESP32-C5 (Dual-Band 2.4/5 GHz Newer IDF) & Gain-Lock Policy for Issue #1:**
   Since Espressif's `esp_csi_gain_ctrl` warns that hardware gain-lock (`CONFIG_FORCE_GAIN`) can induce packet loss under large RSSI shifts—whereas `ESPectre` shows CV normalization ($\sigma/\mu$) works even when AGC is unlocked—should Issue #1 standardize on **ESP32-S3 with software gain compensation + logged raw `agc_gain`/`fft_gain`** first (minimizing packet drops and ESP-IDF 5.x C5/C6 API quirks), and treat hardware gain-lock as a controlled A/B experiment variable?
3. **Desktop Rendering Primitive Selection for Issue #3 (`wgpu`/pixels vs. `egui` vs. minimal native framebuffer):**
   Both `SDR++` (Dear ImGui + OpenGL) and `inspectrum` (custom `QPainter` tiles) prove that custom lightweight pixel/texture rendering dramatically outperforms generic charting libraries (like PyQtGraph in `QSpectrumAnalyzer`) for waterfalls. For SeeFi's *"simplest native rendering approach that fits one dependency-light Rust core"* ([`docs/visual-direction.md`](../visual-direction.md)), what is the acceptable dependency-count ceiling for the optional desktop crate (e.g., `minifb`/`softbuffer` CPU tile-blit vs. `winit` + `wgpu` circular texture vs. `eframe`/`egui`) before committing to a GUI backend?
