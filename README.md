# SeeFi

**Look, ma, no camera.** A local-first, pure-Rust lab for making radio signals visible and testing what Wi-Fi can actually sense (`pueo-labs/SeeFi`, formerly `roomwave`).

![SeeFi canonical synthetic spectrum waterfall and aligned 1D trace](docs/assets/hero.png)

> *Deterministic offline **`SYNTHETIC`** acceptance fixture (`seefi_canonical_v1`) rendered directly by zero-dependency `seefi-core` (`seefi-radio-light` Oklab luminance ramp, steady carrier, frequency hop, adjacent bursts, `+5 dB` weak track, and an explicit matte hatched gap band). Synthetic fixtures are never evidence of a physical sensor. See [Visual verification & monochrome/compact stills](docs/visual-verification.md).*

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

Then run the offline Gate G1 verification suite (zero hardware required):
```sh
seefi verify
```

## Documentation

- [Engineering roadmap & wave schedule](docs/roadmap.md) — locked ADRs, 0-external-crate core/CLI policy, and gated waves.
- [Visual verification & Gate G1 stills](docs/visual-verification.md) — hero, paused hop/gap, `800×600`, high-contrast monochrome, and matched textual summary.
- [Research and test plan](docs/research.md) · [How Wi-Fi sensing works](docs/how-wifi-sensing-works.md) · [Visual direction](docs/visual-direction.md).
- [PhD-level foundational library](docs/foundations/README.md) — 10 monographs covering RF propagation, SDR spectral estimation, Wi-Fi CSI/802.11bf, detection theory & privacy, perceptual color science, harmonic/inverse math, EM scattering, art in technology, open-source teardown, and minimal-dependency Rust architecture.

Start with a `0`-external-crate Rust core and CLI replay. Add desktop (`winit` + `softbuffer`) in Wave 3 only now that the waterfall makes the data easier to understand. No account, telemetry, background capture, sharing, Python runtime, or dependency on a research project.

**Status:** Wave 2 (Phase 1) Track 1 offline zero-dependency Rust engine (`seefi-core` + `seefi-cli`) verified across Linux, Windows, and macOS. No desktop viewer (Wave 3), live SDR capture (Wave 4), hardware qualification, or CSI sensing result (Waves 5–6) yet.
