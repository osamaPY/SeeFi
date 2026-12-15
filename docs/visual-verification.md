# Visual Verification & Gate G1 Stills

> **Epistemic Status:** All images and summaries below are generated deterministically from **`seefi_canonical_v1` (`SYNTHETIC`)** by `seefi-core` + `seefi-cli` (`0` external crates, pure Rust). **These are synthetic acceptance fixtures, never evidence of a live radio sensor.**

Reproduce every still and verify bit-exact SHA-256 parity locally:

```sh
cargo run --locked --release --bin seefi -- verify --out-dir ./gate-g1-out
```

---

## 1. Signature Hero View (`1200 × 760`, `seefi-radio-light`)

![SeeFi canonical synthetic hero view](assets/hero.png)

- **Provenance & Units:** `SYNTHETIC | REPLAY | DBFS (UNCAL) | DET:PEAK | LOCK -98..-38 | GAPS:1 | RADIO-LIGHT`
- **Visible Features (`seefi_canonical_v1`):**
  1. Steady narrowband CW carrier at `2415.0 MHz` (`-48.0 dBFS (uncal)`), highlighted by the shared pixel-locked amber cursor and tabular readout pill.
  2. Deterministic frequency hop from `2437.0 MHz` → `2462.0 MHz` at exact timestamp `t = 7.500 s`.
  3. Adjacent pulsed bursts at `2448.0 MHz` (`-58.0 dBFS (uncal)`).
  4. Persistent weak track at `2426.0 MHz` (`+5.0 dB` above the `-92.0 dBFS (uncal)` noise floor, exceeding JND at the default `60 dB` span).
  5. Explicit blackout gap `[10.000 s, 11.200 s)` rendered in matte graphite with a `45°` hatch, amber left-gutter marker, and inline label (`GAP 1.20 S FIXTURE GAP (NO SAMPLES)`) — never filled as zeros or noise.

---

## 2. Paused Inspection at Hop & Gap (`1200 × 760`, `FROZEN` @ `t = 12.00 s`)

![SeeFi paused at hop and gap](assets/paused-hop-gap.png)

Cursor locked on the post-hop carrier (`2462.000 MHz`, `-51.17 dBFS (uncal)` at `t = 12.00 s`), allowing side-by-side comparison of the `2437 → 2462 MHz` transition and the explicit `1.20 s` gap band.

---

## 3. Compact Viewport (`800 × 600`) & High-Contrast Monochrome Parity

### Compact `800 × 600` (`seefi-radio-light`, cursor on `+5 dB` weak track)

![SeeFi compact 800x600 view](assets/compact-800x600.png)

### High-Contrast Monochrome (`800 × 600`, CIE-$Y$-matched `seefi-mono`)

![SeeFi high-contrast monochrome view](assets/high-contrast-mono.png)

Every feature — steady carrier, frequency hop, adjacent bursts, `+5 dB` weak track, and achromatic hatched gap band — remains legible with zero hue dependence (verified strictly monotonic across all 256 LUT entries under 100%-severity Machado 2009 protanopia, deuteranopia, and tritanopia projections).

---

## 4. Matched Non-Visual Textual Summary (`seefi summarize`)

Generated from the exact same `SpectrumTimeline` data model that feeds the rasterizer:

```text
SEEFI SPECTRUM SUMMARY
================================================================
SOURCE        SYNTHETIC     SENSOR_EVIDENCE  no (synthetic fixture)
UNITS         dBFS (uncal)
BAND          2.400000 GHz .. 2.480000 GHz  (BIN 312.500 kHz)
WINDOW        0.000 s .. 15.900 s  (SWEEPS 148, GAPS 1)
LEVELS        FLOOR  -92.08  IQR  2.23  MAX  -47.96 dBFS (uncal)
QUALITY       CLIPPED 0  MISSING 0  GAIN_STEPS 0  QUARANTINED 0
----------------------------------------------------------------
ACQUISITION GAPS (explicitly unmeasured, never filled as quiet)
   10.000 s ..  11.200 s  ( 1.200 s)  FIXTURE GAP
----------------------------------------------------------------
DETECTED SPECTRAL TRACKS / PEAKS
       FREQUENCY      MEDIAN         MAX   OCCUPANCY
    2.415000 GHz      -48.00      -47.96      100.0%
    2.461875 GHz      -88.38      -51.10       50.0%
    2.436875 GHz      -51.19      -51.11       51.4%
    2.448125 GHz      -92.03      -57.99       10.1%
    2.425937 GHz      -87.12      -84.25       91.9%
----------------------------------------------------------------
DETECTED FREQUENCY HOPS
  t =   7.500 s : 2.436875 GHz -> 2.461875 GHz  (post-hop -51.16 dBFS (uncal))
================================================================
```

Vector 1D trace export: [assets/trace.svg](assets/trace.svg).

---

## 5. Verified Deterministic Digests (Wave 2 / Gate G1)

| Artifact | Dimensions / Format | SHA-256 Prefix |
|---|---|---|
| `seefi_canonical_v1.seefi-bin` | Paired binary replay (`197 KB`) | `5893d156538f` |
| [assets/hero.png](assets/hero.png) | `1200 × 760` PNG (`~201 KB`) | `9f396d8bbb6f1dd0` |
| [assets/paused-hop-gap.png](assets/paused-hop-gap.png) | `1200 × 760` PNG (`~175 KB`) | `1a930ecdebd0c898` |
| [assets/compact-800x600.png](assets/compact-800x600.png) | `800 × 600` PNG (`~128 KB`) | `3e7f1a0e0cc157c4` |
| [assets/high-contrast-mono.png](assets/high-contrast-mono.png) | `800 × 600` PNG (`~161 KB`) | `ffcdf5dc64e4dc6e` |
| [assets/zoomed-hop-help.png](assets/zoomed-hop-help.png) | `1200 × 760` PNG (`~113 KB`) | Wave 3 zoomed hop + `?` help overlay |
| [assets/trace.svg](assets/trace.svg) | Vector SVG (`3.5 KB`) | `3bf42a741ba6` |

---

## 6. Wave 3 Desktop Viewer (`seefi-ui`, Issue `#3`) — Gate G2 Benchmark & Zoom View

![SeeFi zoomed frequency hop with optional keyboard help overlay](assets/zoomed-hop-help.png)

`seefi-ui` binds `seefi-core`'s exact CPU rasterizer to a minimal native OS window using **`winit 0.30` + `softbuffer 0.4`** (only 2 direct crates, `#![forbid(unsafe_code)]`, `seefi-core` and `seefi-cli` remain strictly at `0` external crates).

### Measured Sustained-Replay Redraw Latency (`seefi-ui --bench`, Release, Windows x64 Host)

| Profile | Resolution | TTFMF | `p50` | `p95` | `p99` | `max` | 60 Hz (`16.6 ms`) Budget |
|---|---:|---:|---:|---:|---:|---:|:---:|
| `compact-800x600` | `800 × 600` | `1.43 ms` | `1.13 ms` | `1.32 ms` | **`1.36 ms`** | `1.50 ms` | Pass (12× margin) |
| `mono-800x600` | `800 × 600` | `1.33 ms` | `1.10 ms` | `1.25 ms` | **`1.28 ms`** | `1.29 ms` | Pass (13× margin) |
| `hero-1200x760` | `1200 × 760` | `2.10 ms` | `1.89 ms` | `2.07 ms` | **`2.09 ms`** | `2.54 ms` | Pass (7.9× margin) |
| `fhd-1920x1080` | `1920 × 1080` | `3.48 ms` | `3.83 ms` | `4.22 ms` | **`4.32 ms`** | `4.38 ms` | Pass (3.8× margin) |

- **Bit-exact headless/desktop parity:** `seefi-ui`'s frozen `1200 × 760` frame matches [assets/paused-hop-gap.png](assets/paused-hop-gap.png) (`sha256=1a930ecdebd0c898`) identically.
- **GPU escalation verdict:** Not triggered—pure CPU `softbuffer` clears both 60 Hz (`16.6 ms`) and 120 Hz (`8.3 ms`) budgets at Full HD with zero GPU shader or driver complexity.
- **Linux host qualification note:** CI executes `seefi-ui --bench` on `ubuntu-latest`, `macos-latest`, and `windows-latest` on every commit; visual-window ergonomic testing on a physical Linux Wayland/X11 monitor remains part of local bench sign-off.
