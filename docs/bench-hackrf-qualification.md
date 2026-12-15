# Linux HackRF Pro Receive-Only Bench Qualification Runbook (Issue `#2`)

> **Epistemic Status:** Software adapter & subprocess fault-handling verified across Linux, Windows, and macOS in CI (`seefi verify-live-adapter`). **No physical HackRF Pro hardware bench capture has been executed yet.** Do not treat this runbook as a completed qualification receipt until an operator runs the physical checks below on owned equipment and records the signed output receipt.

---

## 1. Architectural Safety & Privacy Invariants

The Wave 4 live adapter ([crates/seefi-core/src/live_hackrf.rs](../crates/seefi-core/src/live_hackrf.rs)) enforces Issue `#2`'s hard boundaries by construction:

- **Receive-only process boundary:** Invokes stock vendor `hackrf_sweep` via `std::process::Command` with validated frequency (`0..=7100 MHz`), bin width (`2_445..=5_000_000 Hz`), and RX gain flags (`-a`, `-l`, `-g`) only. Zero TX flags, zero firmware flashing, zero `libusb`/`libhackrf` C-FFI in Rust.
- **No raw I/Q or packet payload retention:** Only aggregate frequency-bin dBFS rows enter `seefi-core`; live memory buffers are ephemeral by default and write paired aggregate receipts (`.seefi-meta.json` + `.seefi-bin`) **only** when `--record-out <DIR>` is passed explicitly.
- **Honest gaps and uncalibrated units:** Every live sweep carries `SourceKind::Live` and `PowerUnit::UncalibratedDbfsRel` (`dBFS (uncal)`). Backpressure overflows, pipe stalls, and USB disconnects emit explicit `AcquisitionGap` bands (`BACKPRESSURE DROP`, `STREAM STALL`, `DEVICE DISCONNECT`).
- **RAII child cleanup:** Dropping `LiveSweepSession` immediately kills and reaps `hackrf_sweep`, preventing orphaned background processes.

---

## 2. Linux Bench Qualification Checklist (Owned Equipment)

Qualify on a named Linux host with official `hackrf-tools` installed (verified firmware/host API match for HackRF Pro *Praline*):

1. **Enable hardware TX-disable** (when supported on HackRF Pro) before attaching any coax or antenna.
2. **Verify vendor CLI independently:**
   ```sh
   hackrf_info
   hackrf_sweep -f 2400:2480 -w 500000 -l 16 -g 20 -N 2
   ```
3. **Known-frequency attenuated CW verification (bench coax + pad, before any antenna):**
   ```sh
   seefi live-hackrf --low-mhz 2400 --high-mhz 2480 --bin-hz 250000 \
     --lna 16 --vga 20 --max-sweeps 40 --record-out ./bench-cw-receipt
   seefi summarize ./bench-cw-receipt/hackrf_live_bench.seefi-meta.json
   seefi render ./bench-cw-receipt/hackrf_live_bench.seefi-meta.json \
     --out ./bench-cw-receipt/bench-cw.png
   ```
   - Confirm peak bin frequency matches the known CW source within $\pm 1$ bin width.
   - Confirm units display `dBFS (uncal)` (never `dBm` without a recorded calibration certificate).
4. **Intentional USB disconnect recovery check:**
   - Start a `seefi live-hackrf --max-sweeps 200 --record-out ./bench-disconnect` run and unplug the HackRF mid-session.
   - Confirm `seefi summarize` reports an explicit `DEVICE DISCONNECT` gap band and exits cleanly with zero orphaned `hackrf_sweep` process (`pgrep hackrf_sweep` returns empty).
5. **Document Probability of Intercept (POI) caveat:** Per [Foundations #02](foundations/02-sdr-spectral-estimation-and-hackrf.md), a stepped wideband sweep is *not* a simultaneous snapshot—short ($50\text{--}500\,\mu\text{s}$) bursts will frequently be missed between dwell windows.
