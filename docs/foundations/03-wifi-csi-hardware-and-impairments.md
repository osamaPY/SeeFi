# Wi-Fi PHY, Commodity CSI Hardware, and RF/Baseband Impairments

> [!NOTE]
> **Epistemic Status & Scope**
> This document is a foundational Wi-Fi physical-layer (PHY) and Channel State Information (CSI) systems monograph prepared for the SeeFi / Roomwave research backlog (December 2026). It synthesizes IEEE 802.11 specifications, peer-reviewed wireless sensing literature, and vendor SDK/driver documentation.
>
> **No physical CSI lab qualification or sensing accuracy claim is made by this monograph.** Consistent with [research.md](../research.md), [bench-csi-qualification.md](../bench-csi-qualification.md), and [legal-and-responsible-use.md](../legal-and-responsible-use.md), any physical CSI experiments under Issue #1 are strictly bounded to a consented, owned local lab link with labelled controlled sessions (beginning with mechanical non-person fixtures), explicit abstention (`unavailable`), and no person identification, pose/vital-sign collection, through-shared-wall testing, background capture, or third-party payload decoding.

---

## 1. OFDM Physical Layer and Channel State Information Estimation

As introduced in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md), a wireless propagation environment behaves as a linear time-varying (LTV) multipath filter. In continuous time, a channel consisting of $L$ specular and diffuse propagation paths has baseband impulse response and corresponding frequency response

$$
h(t, \tau) = \sum_{\ell=1}^{L} a_\ell(t)\, e^{-j 2\pi f_c \tau_\ell(t)}\, \delta\!\left(\tau - \tau_\ell(t)\right),
\qquad
H(t, f) = \sum_{\ell=1}^{L} a_\ell(t)\, e^{-j 2\pi (f_c + f)\tau_\ell(t)},
$$

where $f_c$ is the carrier frequency, $f \in [-B/2, +B/2]$ is the baseband frequency offset across channel bandwidth $B$, and $a_\ell(t)$, $\tau_\ell(t)$ are the complex attenuation and propagation delay of path $\ell$ at time $t$. A commodity Wi-Fi receiver never observes the individual paths $(a_\ell, \tau_\ell)$ directly; instead, its Orthogonal Frequency-Division Multiplexing (OFDM) demodulator samples $H(t, f)$ at a discrete set of orthogonal subcarrier frequencies $f_k = k \Delta f$ whenever a valid physical-layer preamble arrives.

### 1.1 OFDM Subcarrier Grid Evolution Across IEEE 802.11 Generations

To prevent inter-symbol interference (ISI) in indoor multipath channels while maximizing spectral efficiency, IEEE 802.11a/g/n/ac/ax partitions channel bandwidth $B$ into $N_{\text{FFT}}$ orthogonal tones separated by $\Delta f = 1/T_u$, where $T_u$ is the useful (IFFT/FFT) OFDM symbol duration, prepended with a cyclic prefix (Guard Interval, GI). A major architectural shift occurred in **IEEE 802.11ax (Wi-Fi 6 / HE)**, which narrowed subcarrier spacing by $4\times$—from $312.5\text{ kHz}$ to $78.125\text{ kHz}$—quadrupling both the FFT size and the useful symbol duration ($T_u = 12.8\,\mu\text{s}$) to support OFDMA Resource Units (RUs) and longer outdoor/indoor delay spreads.

| PHY Standard & Mode | Channel BW ($B$) | Spacing ($\Delta f$) | Useful Symbol ($T_u$) | FFT Size ($N_{\text{FFT}}$) | Active Tones ($N_{\text{sc}}$) | Data + Pilot Tones | DC & Guard Nulls | Active Index Span | Delay Res. ($\approx 1/B$) |
|---|---|---|---|---|---|---|---|---|---|
| **802.11a/g (Non-HT)** | 20 MHz | 312.5 kHz | $3.2\,\mu\text{s}$ | 64 | **52** | 48 + 4 | 1 DC + 11 guard | $-26\ldots -1,\; +1\ldots +26$ | $50.0\text{ ns}$ ($15.0\text{ m}$) |
| **802.11n (HT20)** | 20 MHz | 312.5 kHz | $3.2\,\mu\text{s}$ | 64 | **56** | 52 + 4 | 1 DC + 7 guard | $-28\ldots -1,\; +1\ldots +28$ | $50.0\text{ ns}$ ($15.0\text{ m}$) |
| **802.11n (HT40)** | 40 MHz | 312.5 kHz | $3.2\,\mu\text{s}$ | 128 | **114** | 108 + 6 | 3 DC + 11 guard | $-58\ldots -2,\; +2\ldots +58$ | $25.0\text{ ns}$ ($7.5\text{ m}$) |
| **802.11ac (VHT20)** | 20 MHz | 312.5 kHz | $3.2\,\mu\text{s}$ | 64 | **56** | 52 + 4 | 1 DC + 7 guard | $-28\ldots -1,\; +1\ldots +28$ | $50.0\text{ ns}$ ($15.0\text{ m}$) |
| **802.11ac (VHT40)** | 40 MHz | 312.5 kHz | $3.2\,\mu\text{s}$ | 128 | **114** | 108 + 6 | 3 DC + 11 guard | $-58\ldots -2,\; +2\ldots +58$ | $25.0\text{ ns}$ ($7.5\text{ m}$) |
| **802.11ac (VHT80)** | 80 MHz | 312.5 kHz | $3.2\,\mu\text{s}$ | 256 | **242** | 234 + 8 | 3 DC + 11 guard | $-122\ldots -2,\; +2\ldots +122$ | $12.5\text{ ns}$ ($3.75\text{ m}$) |
| **802.11ac (VHT160)** | 160 MHz | 312.5 kHz | $3.2\,\mu\text{s}$ | 512 | **484** | 468 + 16 | $2\times(3\text{ DC}+11\text{ g})$ | Dual 80 MHz segments | $6.25\text{ ns}$ ($1.88\text{ m}$) |
| **802.11ax (HE20, 242-RU)** | 20 MHz | 78.125 kHz | $12.8\,\mu\text{s}$ | 256 | **242** | 234 + 8 | 3 DC + 11 guard | $-122\ldots -2,\; +2\ldots +122$ | $50.0\text{ ns}$ ($15.0\text{ m}$) |
| **802.11ax (HE40, 484-RU)** | 40 MHz | 78.125 kHz | $12.8\,\mu\text{s}$ | 512 | **484** | 468 + 16 | 5 DC + 23 guard | $-244\ldots -3,\; +3\ldots +244$ | $25.0\text{ ns}$ ($7.5\text{ m}$) |
| **802.11ax (HE80, 996-RU)** | 80 MHz | 78.125 kHz | $12.8\,\mu\text{s}$ | 1024 | **996** | 980 + 16 | 5 DC + 23 guard | $-500\ldots -3,\; +3\ldots +500$ | $12.5\text{ ns}$ ($3.75\text{ m}$) |
| **802.11ax (HE160, 2×996-RU)** | 160 MHz | 78.125 kHz | $12.8\,\mu\text{s}$ | 2048 | **1992** | 1960 + 32 | Dual 80 MHz nulls | Dual 80 MHz segments | $6.25\text{ ns}$ ($1.88\text{ m}$) |

Three PHY-grid subtleties directly affect CSI parsing and physical interpretation:

1. **Tone Density vs. Delay Resolution:** Increasing tones at a *fixed* bandwidth (e.g., moving from HT20's 56 tones at $\Delta f = 312.5\text{ kHz}$ to HE20's 242 tones at $\Delta f = 78.125\text{ kHz}$) does **not** improve multipath delay resolution $\Delta \tau \approx 1/B = 50\text{ ns}$ ($15\text{ m}$ bistatic path difference). Instead, denser subcarrier spacing increases the *maximum unambiguous delay* $\tau_{\max} = 1/\Delta f$ from $3.2\,\mu\text{s}$ to $12.8\,\mu\text{s}$ and provides $4\times$ more frequency-domain samples for noise averaging over the same $20\text{ MHz}$ band.
2. **Active Tones vs. Reported Buffer Span:** Driver and SDK CSI buffers frequently export contiguous FFT index slices rather than stripped active-only vectors. For example, HE20 contains $242$ active tones, but the index span $[-122, +122]$ includes the $3$ null DC bins ($-1, 0, +1$), giving $245$ slots—which is why HE20 extractors variously report `242`, `245`, or raw `256` FFT bins depending on firmware stripping. Failing to mask null DC and guard subcarriers injects pure receiver noise and DC-leakage artifacts into downstream statistics.
3. **HE-LTF Compression Modes ($1\times$, $2\times$, $4\times$):** IEEE 802.11ax defines three High-Efficiency Long Training Field densities: $1\times$ HE-LTF ($3.2\,\mu\text{s}$, populating every 4th tone), $2\times$ HE-LTF ($6.4\,\mu\text{s}$, every 2nd tone), and $4\times$ HE-LTF ($12.8\,\mu\text{s}$, every tone). Unless the transmitter is constrained to $4\times$ HE-LTF (the default for full-resolution sounding), a receiver estimating CSI from $1\times$ or $2\times$ HE-LTF frames observes decimated or internally interpolated tones.

### 1.2 Preamble-Based Channel Estimation: LS vs. LMMSE

Every IEEE 802.11 OFDM Physical Layer Protocol Data Unit (PPDU) begins with deterministic training preambles containing known BPSK/QPSK reference symbols $X_k \in \{-1, +1\}$ across subcarriers:

- **L-LTF** (Legacy Long Training Field): always transmitted at $20\text{ MHz}$ ($52$ tones, duplicated across subbands in wider channels) for backward compatibility.
- **HT-LTF** (802.11n), **VHT-LTF** (802.11ac), and **HE-LTF** (802.11ax): multi-symbol training fields modulated by an orthogonal mapping matrix $\mathbf{P}$ across $N_{\text{STS}}$ space-time streams (and optional STBC-HT-LTF when Space-Time Block Coding is active) so an $N_{\text{rx}}$-antenna receiver can separate the full $N_{\text{rx}} \times N_{\text{STS}}$ channel matrix $\mathbf{H}_k$.

For a single stream on subcarrier $k$ after cyclic-prefix removal and FFT, the received frequency-domain symbol is

$$
Y_k = H_k X_k + W_k, \qquad W_k \sim \mathcal{CN}(0, \sigma_w^2).
$$

Two canonical estimators govern how receivers recover $\hat{H}_k$:

1. **Least Squares (LS) Estimation:**

   $$
   \hat{H}_{\text{LS}, k} = \frac{Y_k}{X_k} = H_k + \frac{W_k}{X_k}.
   $$

   LS requires no prior knowledge of the channel covariance or noise variance, is strictly unbiased ($\mathbb{E}[\hat{H}_{\text{LS},k}] = H_k$), and preserves fine frequency-selective fading and sharp multipath notches. Its weakness is noise amplification whenever $\lvert H_k \rvert$ enters a deep fade ($\text{SNR}_k \ll 1$).
2. **Linear Minimum Mean-Square Error (LMMSE) / Frequency-Domain Smoothing:**

   $$
   \hat{\mathbf{H}}_{\text{LMMSE}} = \mathbf{R}_{HH} \left(\mathbf{R}_{HH} + \sigma_w^2 (\mathbf{X}^H \mathbf{X})^{-1}\right)^{-1} \hat{\mathbf{H}}_{\text{LS}},
   $$

   where $\mathbf{R}_{HH} = \mathbb{E}[\mathbf{H}\mathbf{H}^H]$ is the frequency-domain channel correlation matrix (equivalently, low-pass filtering in the delay/CIR domain beyond the cyclic prefix).

> [!IMPORTANT]
> **Demodulation vs. Sensing Bias:** Commercial Wi-Fi baseband ASICs are engineered to minimize Bit Error Rate (BER), not to serve as calibrated laboratory vector network analyzers. Many COTS receivers apply proprietary time-domain delay windowing, pilot-aided smoothing, or subcarrier grouping (such as the Intel 5300's 30-tone grouping) *before* exposing CSI to the host driver. Two chipsets observing the exact same RF field can therefore report measurably different frequency-domain smoothness and edge-tone roll-off.

### 1.3 Why RSSI Is Fundamentally Not CSI

Received Signal Strength Indicator (RSSI) is a single scalar per packet (or per receive chain) derived from baseband power integration or the receiver's AGC state over the preamble. Treating RSSI as a low-resolution proxy for CSI is physically unsound for four reasons:

1. **Wideband Multipath Collapse:** RSSI approximates a frequency-averaged power metric,

   $$
   \text{RSSI} \propto 10 \log_{10}\!\left(\frac{1}{N_{\text{sc}}} \sum_{k} \lvert H_k \rvert^2 + \sigma_I^2\right).
   $$

   Because indoor multipath fading is strongly frequency-selective (coherence bandwidth $B_c \sim 1/(5\sigma_\tau) \approx 2\text{--}10\text{ MHz} < B$), a small physical perturbation frequently pushes some subcarriers up in amplitude while pushing others down. In the wideband sum, opposite-sign changes partially cancel, desensitizing RSSI to subtle geometric changes that stand out clearly in the vector $\mathbf{H}_k$.
2. **Total Phase Erasure:** RSSI discards all phase information $\angle H_k$. Moving a scatterer by $\lambda/4$ ($\approx 1.4\text{ cm}$ at $5.2\text{ GHz}$) shifts a reflected component by $\pi$ radians, flipping constructive into destructive interference. Near an amplitude extremum, $\partial \lvert H \rvert / \partial d \approx 0$ while $\partial \angle H / \partial d$ is maximal; an amplitude-only scalar is locally blind there, and cannot distinguish motion toward vs. away from the link (Doppler sign).
3. **Uncalibrated, Coarse Quantization:** The IEEE 802.11 specification explicitly leaves the `RSSI` integer range and its mapping to absolute dBm vendor-specific (`RSSI_Max` is implementation-defined). Commodity NICs typically quantize RSSI to $1\text{ dB}$ integers (with $\pm 2\text{--}5\text{ dB}$ unit-to-unit offset), obliterating fine sub-decibel multipath ripples.
4. **Co-Channel Interference Entanglement:** Wideband energy detectors aggregate out-of-network co-channel interference $\sigma_I^2$ (adjacent BSS transmissions, Bluetooth, microwave ovens in 2.4 GHz) together with the desired preamble, whereas subcarrier-level LTF correlation rejects uncorrelated interferers across the training sequence.

### 1.4 Packet-Driven Asynchronous Sampling and Doppler Aliasing

A dedicated continuous-wave radar illuminates a scene at a quartz-locked Pulse Repetition Interval (PRI). Commodity Wi-Fi CSI does not: CSI is extracted *only when a valid frame passes preamble synchronization and MAC reception* at irregular, asynchronous timestamps $\{t_m\}_{m=1}^{M}$. On an uncontrolled network, $\{t_m\}$ is dictated by bursty application traffic, CSMA/CA random backoff, Clear Channel Assessment (CCA) deferrals from neighboring radios, A-MPDU frame aggregation (where dozens of MPDUs share a single PHY preamble and therefore yield **only one** CSI estimate), power-save sleep windows, and CRC-failed dropped frames.

This asynchronous sampling directly governs whether physical motion is temporally resolvable or irreparably aliased. Consider a scatterer moving with speed $v$, altering the total bistatic path length $d(t) = d_{\text{Tx}\to\text{obj}}(t) + d_{\text{obj}\to\text{Rx}}(t)$. The scattered component's carrier phase evolves as $\phi(t) = -2\pi d(t)/\lambda$, inducing an instantaneous Doppler frequency shift

$$
f_D(t) = -\frac{1}{\lambda} \frac{d}{dt}\, d(t) = -\frac{2 v \cos(\beta/2) \cos\alpha}{\lambda},
$$

where $\lambda = c / f_c$ is the carrier wavelength, $\beta$ is the bistatic angle (Tx–Target–Rx), and $\alpha$ is the angle between the target's velocity vector and the bistatic bisector. Two bounds govern sensing design:

- **One-way (radial / line-of-sight equivalent) rate:** $\lvert f_{D,\text{1-way}} \rvert \le v / \lambda$.
- **Bistatic reflection maximum (monostatic limit $\beta \to 0$, $\alpha = 0$):** $\lvert f_{D,\max} \rvert \le 2v / \lambda$.

Because Doppler can be positive or negative ($\pm f_{D,\max}$), complex-valued CSI requires a uniform sampling rate $f_p \ge 2 f_{D,\max}$ (complex two-sided bandwidth $2 f_{D,\max}$) to avoid aliasing—and **amplitude-only / squared-power CSI** $\lvert H(t) \rvert^2$ introduces intermodulation beat terms between oppositely moving reflectors (e.g., opposing fan blades or reciprocating limbs) at frequencies up to $2 f_{D,\max} = 4v/\lambda$, doubling the real-signal Nyquist requirement to $f_p \ge 4 f_{D,\max}$ when opposing scatterers are present.

| Band / Carrier ($f_c$) | Wavelength ($\lambda$) | Target Speed ($v$) | One-Way Bound ($v/\lambda$) | Max Bistatic Doppler ($2v/\lambda$) | Complex Nyquist ($2 f_{D,\max}$) | Real Squared-Power Cross-Term Nyquist ($4 f_{D,\max}$) |
|---|---|---|---|---|---|---|
| **2.437 GHz** (Ch 6) | $12.31\text{ cm}$ | $1.5\text{ m/s}$ (walk / slow fixture) | $12.2\text{ Hz}$ | $24.4\text{ Hz}$ | $\ge 49\text{ Hz}$ | $\ge 98\text{ Hz}$ |
| **2.437 GHz** (Ch 6) | $12.31\text{ cm}$ | $3.0\text{ m/s}$ (fast vane / limb swing) | $24.4\text{ Hz}$ | $48.7\text{ Hz}$ | $\ge 98\text{ Hz}$ | $\ge 195\text{ Hz}$ |
| **5.200 GHz** (Ch 40) | $5.77\text{ cm}$ | $1.5\text{ m/s}$ (walk / slow fixture) | $26.0\text{ Hz}$ | $52.0\text{ Hz}$ | $\ge 104\text{ Hz}$ | $\ge 208\text{ Hz}$ |
| **5.200 GHz** (Ch 40) | $5.77\text{ cm}$ | $3.0\text{ m/s}$ (fast vane / limb swing) | $52.0\text{ Hz}$ | $104.0\text{ Hz}$ | $\ge 208\text{ Hz}$ | $\ge 416\text{ Hz}$ |
| **6.500 GHz** (6 GHz) | $4.62\text{ cm}$ | $1.5\text{ m/s}$ (walk / slow fixture) | $32.5\text{ Hz}$ | $65.0\text{ Hz}$ | $\ge 130\text{ Hz}$ | $\ge 260\text{ Hz}$ |
| **6.500 GHz** (6 GHz) | $4.62\text{ cm}$ | $3.0\text{ m/s}$ (fast vane / limb swing) | $65.0\text{ Hz}$ | $130.0\text{ Hz}$ | $\ge 260\text{ Hz}$ | $\ge 520\text{ Hz}$ |

**Engineering consequence:** Standard Wi-Fi beacons arrive at $\approx 9.77\text{ Hz}$ ($102.4\text{ ms}$ TU interval)—more than an order of magnitude too slow to resolve normal indoor motion at $5\text{ GHz}$ without severe aliasing. Even at $100\text{ Hz}$ mean rate, CSMA/CA contention jitter creates irregular inter-packet gaps $\Delta t_m = t_m - t_{m-1}$ that inject broadband jitter noise into uniform FFTs and violate Nyquist locally during drops. For a $5\text{ GHz}$ controlled lab experiment testing a mechanical fixture with peak speeds up to $1.5\text{--}3.0\text{ m/s}$ (especially with amplitude-only single-antenna receivers), a **steady deterministic sounding rate of $\ge 200\text{ Hz}$** (with explicit drop detection and non-uniform spectral analysis or bounded-gap abstention) is the practical physical floor.

---

## 2. Complete Mathematical Model of COTS CSI Hardware Impairments

Because the transmitter and receiver in a commodity Wi-Fi link operate on independent unsynchronized quartz crystal oscillators, uncalibrated RF front-ends, and autonomous gain-control loops, the CSI matrix $\hat{H}_{i,k}(t_m)$ exported by receive antenna chain $i$ on subcarrier $k$ (at baseband offset $f_k = k \Delta f$) for packet $m$ arriving at time $t_m$ is heavily corrupted by multiplicative amplitude, linear/non-linear frequency-domain phase, and per-packet common phase distortions [Xie et al. 2015, 2019; Zhuo et al. 2017; Ma et al. 2019]:

$$
\hat{H}_{i,k}(t_m) = g_{\text{AGC},i}(t_m) \cdot B_{i,k} \cdot H_{i,k}(t_m) \cdot \exp\!\left(-j\left[2\pi f_k \left(\delta_{\text{PDD}}(t_m) + \delta_{\text{SFO}}(t_m)\right) + 2\pi \Delta f_{\text{CFO}} t_m + \phi_{\text{PLL}}(t_m) + \beta_i\right]\right) + n_{i,k}(t_m).
$$

When the receiver shares a unified AGC across chains ($g_{\text{AGC},i}(t_m) = g_{\text{AGC}}(t_m)$) and baseband filter distortion $B_{i,k}$ is absorbed into static hardware calibration, this simplifies to the canonical COTS CSI impairment model:

$$
\hat{H}_{i,k}(t_m) = g_{\text{AGC}}(t_m) \cdot H_{i,k}(t_m) \cdot \exp\!\left(-j\left[2\pi f_k \left(\delta_{\text{PDD}}(t_m) + \delta_{\text{SFO}}(t_m)\right) + 2\pi \Delta f_{\text{CFO}} t_m + \phi_{\text{PLL}}(t_m) + \beta_i\right]\right) + n_{i,k}(t_m).
$$

Each nuisance term has a distinct physical origin, mathematical signature, and failure mode in Wi-Fi sensing:

### 2.1 Automatic Gain Control (AGC) and Digital FFT Scaling ($g_{\text{AGC}}(t_m)$)

- **Physical origin:** Prior to analog-to-digital conversion (ADC), the receiver's Low-Noise Amplifier (LNA) and Variable Gain Amplifier (VGA) rapidly step analog gain during the Legacy Short Training Field (L-STF) so the incoming waveform fills the ADC's dynamic range without clipping. Many Wi-Fi SoCs (notably Espressif's ESP32 family) also apply a per-packet digital FFT scaling factor (`fft_gain`) alongside analog `agc_gain`.
- **Magnitude & behavior:** Analog gain changes in **discrete quantized steps** (typically $1\text{--}3\text{ dB}$, occasionally $>6\text{ dB}$ across LNA mode transitions). Even in a completely empty, motionless room, thermal noise fluctuations, distant co-channel interference, or a minor multipath ripple near an AGC hysteresis threshold can cause $g_{\text{AGC}}(t_m)$ to jump back and forth between two discrete states from one packet to the next.
- **Sensing failure mode:** An uncompensated $3\text{ dB}$ AGC step multiplies $\lvert \hat{H}_{i,k} \rvert$ across *all* subcarriers by $\sqrt{2}$ instantaneously. Any naive amplitude-variance or frame-difference motion detector mistakes this hardware gain toggle for a massive physical "motion spike." On ESP32 and Intel/Atheros COTS receivers, uncompensated AGC switching is one of the single largest causes of false alarms during static-room tests.

### 2.2 Packet Detection Delay (PDD) / Symbol Timing Offset (STO) ($\delta_{\text{PDD}}(t_m)$)

- **Physical origin:** Receivers detect packet arrival via autocorrelation of the L-STF, locating the start of the L-LTF FFT window with finite sample-clock granularity (plus noise-induced jitter). Because the cyclic prefix absorbs small timing shifts without causing ISI, the baseband intentionally biases the FFT window slightly early into the cyclic prefix.
- **Magnitude & behavior:** PDD jitters randomly from packet to packet by $\pm 1\text{ to } \pm 4$ ADC samples. At $B = 20\text{ MHz}$ ($T_s = 50\text{ ns}$), a single-sample shift of $50\text{ ns}$ rotates subcarrier phase by

  $$
  \Delta \phi_{\text{PDD}} = -2\pi f_k \delta_{\text{PDD}} = -2\pi (k \cdot 312.5\text{ kHz})(50\text{ ns}) \approx -0.0982\, k\text{ rad},
  $$

  producing more than $5.5\text{ rad}$ (nearly a full $2\pi$ wrap!) of random linear phase slope across the $56$ active subcarriers of an HT20 packet.
- **Sensing failure mode:** PDD introduces an unknown, packet-varying linear phase slope in frequency $f_k$ that is mathematically collinear with physical propagation delay (Time-of-Flight, $\tau_0$). Consequently, raw unwrapped CSI phase cannot measure absolute range/ToF, and raw single-subcarrier phase jumps erratically between consecutive packets.

### 2.3 Sampling Frequency Offset (SFO) ($\delta_{\text{SFO}}(t_m)$)

- **Physical origin:** The transmitter DAC and receiver ADC run on separate crystal oscillators. IEEE 802.11 permits up to $\pm 20\text{ ppm}$ oscillator tolerance on each device, yielding a relative clock mismatch $\epsilon_{\text{clk}} = (f_{s,\text{rx}} - f_{s,\text{tx}})/f_{s,\text{tx}}$ of up to $\pm 40\text{ ppm}$.
- **Magnitude & behavior:** Over a continuous burst or tightly spaced sounding sequence, timing drifts cumulatively at $\delta_{\text{SFO}}(t_m) \approx \epsilon_{\text{clk}}(t_m - t_0)$ (modulo periodic one-sample clock-slip resets when the timing tracking loop wraps by $\pm T_s$). At $40\text{ ppm}$, the sampling instant drifts by $40\,\mu\text{s}$ per second—slipping one full $20\text{ MHz}$ sample ($50\text{ ns}$) every $1.25\text{ ms}$.
- **Sensing failure mode:** SFO adds a *slowly drifting* linear phase slope across subcarriers plus sawtooth discontinuities at sample-slip resets, mimicking coherent range drift or periodic motion if uncorrected.

### 2.4 Carrier Frequency Offset (CFO) ($\Delta f_{\text{CFO}}$) and PLL Initial Phase Offset ($\phi_{\text{PLL}}(t_m)$)

- **Physical origin:** The same $\pm 40\text{ ppm}$ crystal tolerance translates at $f_c = 5.2\text{ GHz}$ into up to $\pm 208\text{ kHz}$ of carrier frequency mismatch between Tx and Rx local oscillators (LOs). Baseband coarse and fine CFO estimators (using L-STF and L-LTF) remove almost all of this within a single frame, leaving a small residual CFO $\Delta f_{\text{CFO,res}}$ (tens to hundreds of Hz) plus an arbitrary per-packet Phase-Locked Loop (PLL) initial phase offset $\phi_{\text{PLL}}(t_m)$ accumulated during inter-frame intervals and receiver LO/baseband resets.
- **Magnitude & behavior:** Common across all subcarriers $k$ within packet $m$, but practically uniform on $[-\pi, \pi)$ from packet $m$ to packet $m+1$ (or randomized modulo $\pi$ / arbitrary phase resets depending on chipset, as empirically characterized by Xie et al. [2015, 2019] and Zhuo et al. [2017]).
- **Sensing failure mode:** Destroys *raw inter-packet temporal phase coherence* on any single-antenna receiver. Because Doppler shift is encoded in the packet-to-packet temporal derivative $\partial \angle H / \partial t$, per-packet $\phi_{\text{PLL}}(t_m)$ completely buries raw single-antenna Doppler phase unless a coherent phase reference exists.

### 2.5 Inter-Chain RF Phase Offset ($\beta_i$) and Non-Linear Baseband Filter Distortion ($B_{i,k}$)

- **Physical origin:**
  1. On a multi-antenna MIMO receiver, each RF receive chain $i \in \{1, \dots, N_{\text{rx}}\}$ traverses distinct PCB traces, RF switches, LNAs, mixers, and fractional-N PLL divider paths, creating a per-chain phase offset $\beta_i$. Crucially, while $\beta_i - \beta_j$ is typically *constant within a single booted channel session*, it can jump by fixed multiples (e.g., $\pm \pi$ or arbitrary offsets) upon reboot, power-save wake, or channel switching, and drifts slowly with board temperature.
  2. Analog anti-aliasing low-pass filters, I/Q mixer imbalance, and digital baseband FIR filters introduce a deterministic, **non-linear** amplitude roll-off and phase curvature $B_{i,k}$—most pronounced on outer/edge subcarriers near $\pm B/2$ [Zhuo et al. 2017].
- **Sensing failure mode:** Uncalibrated $\beta_i$ biases Angle-of-Arrival (AoA) estimates (a $\pi/2$ error on a $\lambda/2$-spaced array shifts estimated bearing by $30^\circ$). Uncalibrated non-linear $B_{i,k}$ remains *after* linear phase sanitization and distorts Channel Impulse Response (CIR) sidelobes and super-resolution delay estimators (MUSIC/ESPRIT).

### 2.6 Transmitter-Side Confounders (Rate Control, TxBF, Bandwidth, Power, CSD)

A frequently overlooked impairment lives entirely at the **transmitter**, outside the receiver's hardware model:

- **Explicit Transmit Beamforming (TxBF / 802.11ac/ax):** Modern APs periodically sound clients and multiply transmitted spatial streams by a frequency-dependent precoding matrix $\mathbf{Q}_k(t)$. The receiver's CSI estimator observes the *effective* channel $\mathbf{H}_{\text{eff},k}(t) = \mathbf{H}_k(t)\mathbf{Q}_k(t)$. Whenever the AP updates its steering matrix $\mathbf{Q}_k$, $\hat{\mathbf{H}}_k$ jumps abruptly across all subcarriers even in a completely static room.
- **Dynamic Bandwidth Signaling, Rate Adaptation (MCS), STBC, and CSD:** Commodity APs dynamically switch between 20/40/80 MHz per frame (changing the subcarrier grid), adapt MCS and spatial stream count $N_{\text{STS}}$, toggle STBC, alter Cyclic Shift Diversity (CSD—e.g., $-200\text{ ns}$ shifts across Tx chains, which ESP-IDF explicitly flags in subcarrier 0 of HT-LTF/STBC-HT-LTF), or invoke Transmit Power Control (TPC).
- **Sensing failure mode:** If a sensing prototype listens passively to an uncontrolled household router, MAC/PHY link-adaptation events produce abrupt amplitude and phase discontinuities indistinguishable from physical motion in the room.

### Summary of COTS CSI Impairments

| Impairment | Symbol | Freq. Dependence ($f_k$) | Time Dependence ($t_m$) | Typical Magnitude | Primary Sensing Failure Mode |
|---|---|---|---|---|---|
| **AGC / FFT gain steps** | $g_{\text{AGC}}(t_m)$ | Constant across $k$ | Random discrete jumps | $1\text{--}6+\text{ dB}$ steps | False "motion spikes" in static room |
| **Packet Detection Delay** | $\delta_{\text{PDD}}(t_m)$ | Linear phase slope in $f_k$ | Random per packet | $\pm 1\text{--}4$ samples ($\pm 50\text{--}200\text{ ns}$) | Destroys absolute ToF; scrambles raw phase |
| **Sampling Freq. Offset** | $\delta_{\text{SFO}}(t_m)$ | Linear phase slope in $f_k$ | Linear drift + slip resets | Up to $\pm 40\text{ ppm}$ clock skew | Fake slow range drift & periodic sawtooth jumps |
| **CFO & PLL phase offset** | $\Delta f_{\text{CFO}}, \phi_{\text{PLL}}(t_m)$ | Constant across $k$ | Random $[-\pi, \pi)$ per packet | Up to $\pm 208\text{ kHz}$ raw / random phase | Destroys raw single-antenna temporal Doppler |
| **Inter-chain RF offset** | $\beta_i$ | Constant across $k$ | Static per session (jumps on retune) | Arbitrary on $[-\pi, \pi)$ | Systematic AoA bias unless calibrated |
| **Baseband filter / I-Q** | $B_{i,k}$ | Non-linear roll-off (edges) | Static / slow thermal drift | Several dB & tens of deg at edges | Residual CIR sidelobes after linear sanitization |
| **Tx adaptation (TxBF/TPC)** | $\mathbf{Q}_k(t), P_{\text{tx}}(t)$ | Matrix / scalar across $k$ | Asynchronous MAC events | Abrupt step changes | Severe false alarms on uncontrolled AP traffic |

---

## 3. Sanitization and Calibration Techniques — and What Each Destroys

Every CSI sanitization method is a **lossy mathematical projection** that achieves invariance to a subset of hardware impairments only by discarding specific physical degrees of freedom. Treating "sanitized CSI" as equivalent to the true physical channel $H_{i,k}(t)$ leads directly to false claims of localization or range precision.

### 3.1 Amplitude-Only Normalization and Explicit Gain Compensation

**Method A — Subcarrier Vector Normalization ($L_2$ or Mean Normalization):**

$$
\tilde{A}_{i,k}(t_m) = \frac{\lvert \hat{H}_{i,k}(t_m) \rvert}{\sqrt{\frac{1}{N_{\text{sc}}} \sum_{q=1}^{N_{\text{sc}}} \lvert \hat{H}_{i,q}(t_m) \rvert^2}}.
$$

- **What it removes:** Completely cancels any subcarrier-common multiplicative gain $g_{\text{AGC}}(t_m)$ (and uniform Tx power steps), plus all phase impairments ($\delta_{\text{PDD}}, \delta_{\text{SFO}}, \Delta f_{\text{CFO}}, \phi_{\text{PLL}}, \beta_i$). Works on **any** single-antenna receiver, even when hardware hides its AGC register.
- **What it preserves:** Relative frequency-selective fading shape across subcarriers—the normalized spectral fingerprint perturbed by multipath interference changes.
- **What it destroys:**
  1. **All phase information** (no Doppler sign, no ToF, no AoA, and local blind spots wherever a moving scatterer sits near an amplitude peak or trough).
  2. **Uniform wideband attenuation:** If an obstacle attenuates all subcarriers equally by $3\text{ dB}$ without changing relative multipath phases, $\tilde{A}_{i,k}$ is mathematically unchanged!

**Method B — Hardware Gain-Register Compensation (e.g., ESP-IDF `esp_csi_gain_ctrl`, Intel 5300 `agc`):**
When the receiver exposes per-packet gain metadata (such as `agc_gain` and `fft_gain` on ESP32/S3/C5/C6, or `agc` and `rssi` on Intel 5300), software rescales $\lvert \hat{H}_k \rvert$ inversely against a baseline gain reference—or locks the receiver gain (`esp_csi_gain_ctrl_set_rx_force_gain`).

- **Tradeoff:** Preserves wideband path-loss changes that $L_2$ normalization erases, *but* coarse gain quantization and analog step non-linearity still leave residual micro-steps, and forcing static gain risks ADC saturation (clipping) or packet drops during deep fades. In practice, robust single-antenna motion baselines log hardware gain registers *explicitly* while still evaluating $L_2$-normalized subcarrier profiles to verify that flagged changes are not AGC artifacts.

### 3.2 Linear Phase Sanitization Across Subcarriers (Sen et al. 2012 / SpotFi 2015)

For a single antenna $i$ and packet $m$, unwrap the measured phase $\psi_k = \text{unwrap}(\angle \hat{H}_{i,k}(t_m))$ across ordered active subcarrier indices $k \in \mathcal{K}$, then fit and subtract the linear trend across frequency [Sen et al. 2012; Kotaru et al. 2015]:

$$
\hat{a}(t_m) = \frac{\psi_{k_{\max}} - \psi_{k_{\min}}}{k_{\max} - k_{\min}} \;\;\text{(endpoint fit, or OLS slope over } \mathcal{K}\text{)},
\qquad
\hat{b}(t_m) = \frac{1}{\lvert \mathcal{K} \rvert} \sum_{k \in \mathcal{K}} \psi_k,
$$

$$
\tilde{\phi}_k(t_m) = \psi_k - \hat{a}(t_m)\, k - \hat{b}(t_m).
$$

*(Note: When the active subcarrier set $\mathcal{K}$ is symmetric around DC, the OLS intercept equals the mean $\hat{b}$; OLS regression is strictly preferred over two-point endpoint fitting because edge subcarriers suffer the worst noise and filter distortion $B_{i,k}$.)*

- **What it removes:** Eliminates both the linear frequency slope $2\pi \Delta f (\delta_{\text{PDD}}(t_m) + \delta_{\text{SFO}}(t_m))$ and the common per-packet phase offset $2\pi \Delta f_{\text{CFO}} t_m + \phi_{\text{PLL}}(t_m) + \beta_i$ using **only a single antenna**.
- **What it preserves:** *Non-linear* phase curvature across frequency caused by multi-path interference (relative delay differences between paths), plus any static non-linear baseband filter distortion $\angle B_{i,k}$.
- **What it destroys:**
  1. **Absolute Time-of-Flight (ToF):** Subtracting $\hat{a}(t_m) k$ removes the mean physical propagation delay $\bar{\tau}$ along with $\delta_{\text{PDD}}$—they are algebraically inseparable on an unsynchronized single link.
  2. **Mean temporal Doppler phase:** Subtracting $\hat{b}(t_m)$ per packet removes any common phase rotation across subcarriers over time, preventing direct single-antenna coherent Doppler recovery.
  3. **Unwrapping fragility:** At low SNR or across a deep spectral null (where phase jumps abruptly by $\approx \pi$), $2\pi$ unwrapping errors inject bogus slope jumps into $\hat{a}(t_m)$ and corrupt every subcarrier in $\tilde{\phi}_k(t_m)$.

### 3.3 Inter-Antenna Conjugate Multiplication and CSI Ratio (Widar3.0 / FarSense 2019)

On a **co-clocked multi-antenna receiver** ($N_{\text{rx}} \ge 2$ chains driven by a single shared local oscillator, ADC sample clock, and packet detector), every common timing and LO impairment is identical on antenna 1 and antenna 2 for the same packet $m$.

1. **CSI Ratio (FarSense — Zeng et al., IMWUT 2019):**

   $$
   R_k(t_m) = \frac{\hat{H}_{1,k}(t_m)}{\hat{H}_{2,k}(t_m)} = \frac{g_{\text{AGC},1}(t_m)}{g_{\text{AGC},2}(t_m)} \cdot \frac{B_{1,k}}{B_{2,k}} \cdot \frac{H_{1,k}(t_m)}{H_{2,k}(t_m)} \cdot e^{-j(\beta_1 - \beta_2)} + \tilde{n}_k(t_m).
   $$

   When both chains share a unified AGC ($g_{\text{AGC},1} = g_{\text{AGC},2}$), **five nuisance terms cancel simultaneously**: $\Delta f_{\text{CFO}}$, $\phi_{\text{PLL}}(t_m)$, $\delta_{\text{PDD}}(t_m)$, $\delta_{\text{SFO}}(t_m)$, and $g_{\text{AGC}}(t_m)$! Because $\beta_1 - \beta_2$ and $B_{1,k}/B_{2,k}$ are quasi-static within a session, $R_k(t_m)$ recovers **temporally phase-coherent complex CSI** across packets. As proven in FarSense [Zeng et al. 2019], decomposing each antenna's channel into a static path sum $H_{s,i}$ plus a single dynamic moving reflection $a_i e^{-j 2\pi d_i(t)/\lambda}$ yields a Möbius transformation in the complex plane whose phase rotates smoothly at the true **signed Doppler frequency**, dramatically improving SNR and eliminating amplitude-extremum blind spots.
   - **Caveats & what it destroys:** (a) Division amplifies noise catastrophically if the denominator antenna enters a deep fade ($\lvert H_{2,k} \rvert \to 0$); (b) if the NIC runs *independent* per-chain AGC loops, the amplitude ratio retains $g_{\text{AGC},1}/g_{\text{AGC},2}$ step jumps even though phase cancels; (c) strictly common-mode channel changes identical at both antennas cancel out (mitigated by $\sim \lambda/2$ antenna spacing); and (d) absolute ToF and absolute amplitude are lost.

2. **Conjugate Multiplication (Widar3.0 — Zheng et al., MobiSys 2019):**

   $$
   C_k(t_m) = \hat{H}_{1,k}(t_m)\, \hat{H}_{2,k}^*(t_m) = g_{\text{AGC},1}(t_m) g_{\text{AGC},2}(t_m)\, B_{1,k} B_{2,k}^*\, H_{1,k}(t_m) H_{2,k}^*(t_m)\, e^{-j(\beta_1 - \beta_2)} + \tilde{n}'_k(t_m).
   $$

   Cancels the exact same four phase nuisances ($\Delta f_{\text{CFO}}, \phi_{\text{PLL}}, \delta_{\text{PDD}}, \delta_{\text{SFO}}$) *without* denominator division blowup. However, it **does not cancel AGC** (instead squaring it to $g_{\text{AGC}}^2$) and creates cross-product intermodulation terms between static and dynamic paths (often mitigated by subtracting per-antenna DC/static offsets or adding a virtual constant offset to the reference antenna before multiplying).

> [!WARNING]
> **Why Single-Antenna Chips (All Current ESP32 Family SoCs) Cannot Compute Inter-Antenna CSI Ratio**
> The ESP32, ESP32-S2, ESP32-S3, ESP32-C3, ESP32-C5, and ESP32-C6 are all **1T1R (single-antenna SISO)** radios. A single ESP32 chip has only one RF receive chain, so single-chip $\hat{H}_1 / \hat{H}_2$ is physically impossible.
>
> Crucially, placing **two ordinary independent ESP32 boards side by side does not enable CSI ratio either**: each board runs an independent crystal oscillator, PLL, and L-STF packet detector, so $\Delta f_{\text{CFO}}$, $\phi_{\text{PLL}}$, $\delta_{\text{PDD}}$, and $\delta_{\text{SFO}}$ do *not* cancel between boards.
>
> Practical alternatives when constrained to single-antenna chips:
> 1. **Amplitude-only + AGC compensation / $L_2$ normalization** (robust for coarse motion/change detection, as in ESP-CSI radar and ESPectre, though blind to phase-only motion at amplitude extrema).
> 2. **Intra-antenna subcarrier ratio** $\hat{H}_{k_1}(t_m)/\hat{H}_{k_2}(t_m)$ (cancels CFO, PLL, and AGC, but leaves residual $(k_1 - k_2)\Delta f(\delta_{\text{PDD}} + \delta_{\text{SFO}})$ timing jitter, which must be suppressed by choosing closely spaced tones—at the cost of lower multipath diversity).
> 3. **Hardware common-clock multi-node synchronization** (feeding an external shared reference clock/crystal to multiple ESP32 chips—e.g., Espressif's experimental `esp-crab` or synchronized multi-ESP array architectures—which requires custom PCB/RF clock-distribution hardware).
> 4. **Native co-clocked MIMO hardware** (e.g., a 2×2 Intel AX200/AX210 NIC under Linux with FeitCSI or PicoScenes).

### 3.4 Transmitter Link-Control Calibration

No post-hoc signal processing cleanly separates an unknown router TxBF update from a real room change. On an **owned, consented lab link**, transmitter-side confounders should be eliminated *at the source*: lock channel and bandwidth (e.g., 20 MHz), pin MCS to a single non-adaptive rate (e.g., MCS0), disable TxBF and STBC/spatial-stream switching, fix transmit power, and inject deterministic sounding frames (e.g., ESP-NOW or raw injected frames) at a controlled constant rate.

### Summary of Sanitization Tradeoffs

| Technique | Nuisances Cancelled | Physical Information Preserved | Physical Information Destroyed | Minimum Hardware |
|---|---|---|---|---|
| **Amplitude $L_2$ Normalization** | Common $g_{\text{AGC}}$, all phase nuisances, flat TPC | Relative frequency-selective fading profile | All phase (Doppler sign, ToF, AoA), uniform wideband path loss | 1T1R SISO (e.g., ESP32) |
| **Hardware Gain Compensation** | Quantized $g_{\text{AGC}}, g_{\text{FFT}}$ (approx.) | Absolute + relative amplitude profile | All phase; residual step errors or clipping if gain locked | 1T1R with gain regs (ESP32-C5/S3) |
| **Linear Phase Sanitization** | $\delta_{\text{PDD}}, \delta_{\text{SFO}}, \Delta f_{\text{CFO}}, \phi_{\text{PLL}}, \beta_i$ | Non-linear frequency-domain multipath phase curvature | Absolute ToF, mean temporal Doppler phase; fragile to unwrap errors | 1T1R SISO |
| **Inter-Antenna CSI Ratio** | $\Delta f_{\text{CFO}}, \phi_{\text{PLL}}, \delta_{\text{PDD}}, \delta_{\text{SFO}}$, shared $g_{\text{AGC}}$ | Coherent temporal phase, signed Doppler, high-SNR complex trajectory | Absolute ToF/amplitude, identical common-mode shifts; denominator null noise | Co-clocked $\ge 2$-RX MIMO (AX200/210, 5300, ath9k) |
| **Conjugate Multiplication** | $\Delta f_{\text{CFO}}, \phi_{\text{PLL}}, \delta_{\text{PDD}}, \delta_{\text{SFO}}$ | Coherent temporal phase, signed Doppler (no division blowup) | Absolute ToF; retains $g_{\text{AGC}}^2$ scaling & cross-product beats | Co-clocked $\ge 2$-RX MIMO |
| **Fixed-Link Sounding (Tx)** | TxBF updates, MCS/BW/STBC switching, bursty rate drops | Clean, stationary baseline for controlled A/B tests | Not applicable to passive third-party AP observation (desired for SeeFi) | Owned Tx + Rx lab link |

---

## 4. Comparative Hardware and Ecosystem Survey (2025–2026 Reality Check)

Selecting CSI hardware in 2025–2026 requires distinguishing between legacy platforms that dominate the 2011–2020 literature and hardware that is actually purchasable, maintainable, and reproducible today.

| Platform / Silicon | Bands & PHY | Bandwidths & Exposed Subcarriers | MIMO RX Chains (Co-clocked?) | AGC / Gain Transparency | Host OS & Driver Fragility | Cost & Availability (2025–2026) | Licensing & Practical Caveats |
|---|---|---|---|---|---|---|---|
| **Espressif ESP32 / S2 / S3 / C3** (`esp-csi`, ESPectre) | 2.4 GHz; 802.11b/g/n | 20/40 MHz; LLTF (52/64), HT20 (56/64), HT40 (114/128), plus STBC-HT-LTF; 8-bit signed `[I, R]` | **1T1R SISO** (No single-chip CSI ratio) | High (`agc_gain`, `fft_gain` + `esp_csi_gain_ctrl` in modern ESP-IDF) | **Host-OS agnostic** (streams over USB-UART/UDP to Linux/macOS/Win; zero kernel patches) | **USD 5–15**; abundant new stock | Official vendor SDK (Apache-2.0); `first_word_invalid` quirk on older ESP32; congested 2.4 GHz band only |
| **Espressif ESP32-C6** (`esp-csi`) | 2.4 GHz; 802.11b/g/n/**ax** (Wi-Fi 6) | 20 MHz in 802.11ax (242 active / 245-span HE-LTF); 20/40 MHz in 802.11n; `wifi_csi_acquire_config_t` | **1T1R SISO** (No single-chip CSI ratio) | High (`agc_gain`, `fft_gain`, `esp_csi_gain_ctrl`) | **Host-OS agnostic** (USB-UART/UDP; zero kernel patches) | **USD 6–15**; abundant new stock | Official vendor SDK; HE-LTF SU/MU flags can have ESP-IDF branch-specific buffer quirks; 2.4 GHz only |
| **Espressif ESP32-C5** (`esp-csi`) | **2.4 & 5 GHz**; 802.11a/b/g/n/ac/**ax** | 20 MHz in 802.11ac/ax (242 active / 245-span HE-LTF); 20/40 MHz in 802.11n; `acquire_csi_force_lltf` | **1T1R SISO** (No single-chip CSI ratio) | High (`agc_gain`, `fft_gain`, `esp_csi_gain_ctrl`) | **Host-OS agnostic** (USB-UART/UDP; zero kernel patches) | **USD 8–20**; shipping new stock (2025–2026) | First dual-band (5 GHz) official ESP-CSI chip; bypasses 2.4 GHz ISM crowding; still 1T1R SISO |
| **Broadcom BCM43455c0** (RPi 3B+/4B/5) & **BCM4366c0** (ASUS RT-AC86U) via **Nexmon CSI** | 2.4 & 5 GHz; 802.11a/g/n/ac | 20/40/80 MHz; raw 64 / 128 / 256 FFT bins (52–56 / 114 / 242 active tones) | **1×1** on RPi (BCM43455c0); up to **4×4 co-clocked** on RT-AC86U (BCM4366c0) | Low / opaque (Broadcom firmware AGC not cleanly exposed) | **Linux / RPi OS / Asuswrt only**; fragile binary firmware patching (`7_45_189` etc.), breaks on kernel updates | RPi: **USD 35–80**; RT-AC86U: used/discontinued | Open-source patch framework (GPL/MIT-like) patching proprietary Broadcom blobs; no 802.11ax |
| **Intel Wi-Fi Link 5300** (Linux 802.11n CSI Tool) | 2.4 & 5 GHz; 802.11a/g/n | 20/40 MHz; **30 grouped subcarriers** (out of 56 / 114); 8-bit signed I/Q | **3×3 co-clocked MIMO** (True CSI ratio + AoA) | Medium (`agc`, `rssi_a/b/c`, `noise` in `bfee` struct) | **Linux only**; legacy patched `iwlwifi` + modified closed firmware (historically Ubuntu 14.04/old kernels; modern kernels via PicoScenes) | **USD 10–25** used Mini-PCIe only (EOL hardware) | Historic gold-standard benchmark (Halperin 2011), but obsolete Mini-PCIe form factor & 30-tone grouping |
| **Qualcomm Atheros AR9380 / AR9580 / QCA9558** (`ath9k` CSI Tool) | 2.4 & 5 GHz; 802.11a/g/n | 20/40 MHz; **all 56 (20 MHz) / 114 (40 MHz)** subcarriers; 10-bit resolution | **3×3 co-clocked MIMO** (True CSI ratio + AoA) | Medium (RSSI/gain per chain exposed in `ath9k` RX descriptor) | **Linux / OpenWrt only**; open-source `ath9k` driver patch (no closed firmware mod), aging kernel tree | **USD 20–50** used PCIe/Mini-PCIe or old routers (EOL) | Full ungrouped 802.11n tones without closed firmware hacks (Xie 2015), but EOL 802.11n-only silicon |
| **Intel AX200 / AX210** via **FeitCSI** | 2.4 & 5 GHz (AX200); **+ 6 GHz** (AX210); 802.11a/g/n/ac/ax | 20/40/80/160 MHz; full tone matrices (52/56, 114, 242, 484, 996, up to **1992** active / 2048-FFT) | **2×2 co-clocked MIMO** (True CSI ratio) | Medium (per-antenna RSSI/metadata; internal AGC still active) | **Linux only**; out-of-tree `feitcsi-iwlwifi` DKMS driver; kernel-version sensitive | **USD 15–30** M.2 card; widely available new | **Open-source** (GPL ecosystem, Hutar et al. 2023); supports 802.11ax packet injection & 160 MHz CSI |
| **Intel AX200 / AX210** (+ QCA9300 / IWL5300 / USRP) via **PicoScenes** | 2.4 / 5 / **6 GHz** (AX210); 802.11a/g/n/ac/ax/(be via SDR) | 20/40/80/160 MHz (up to 1992 active tones on AX210; up to 320 MHz on SDR baseband) | **2×2** (AX200/210) or **3×3** (QCA9300/5300) co-clocked | Medium–High (detailed RX metadata; full control on SDR) | **Linux only** (Ubuntu LTS focus); custom kernel/driver stack + middleware | NICs **USD 15–30**; USRP **USD 1,500–10,000+** | Free for academic/COTS NIC use; **commercial Pro license** for advanced SDR features (Jiang et al. 2022) |
| **SDR-Based 802.11 Receivers** (USRP B210/X310 + `openwifi` / GNU Radio) | Wideband tunable (e.g., 70 MHz–6 GHz) | Arbitrary OFDM BW (hardware-limited; e.g., 20–160 MHz); full floating-point FFT bins | 2×2+ **true phase-coherent** (with external 10 MHz / PPS clock) | **Total manual control** (AGC can be completely disabled) | Linux (FPGA/SDR host stack, high engineering overhead) | **USD 1,500–10,000+** (USRP + FPGA boards) | Ground-truth physics validation; overkill for SeeFi's first COTS lab link. *(See HackRF Pro note below.)* |

### Key Ecosystem Notes for 2025–2026

- **ESPectre as an Open-Source Signal-Processing Reference:** Created by Francesco Pace ([`francescopace/espectre`](https://github.com/francescopace/espectre), with a standalone Arduino Feather ESP32-S3 port at [`adafruit/espectre`](https://github.com/adafruit/espectre)), ESPectre demonstrates an important architectural lesson for SeeFi: it performs local ESP32 CSI motion detection using transparent statistical and signal-processing metrics (subcarrier turbulence and moving-variance statistics) rather than opaque deep-learning models. However, like any 1T1R ESP32 pipeline, it remains constrained by single-antenna amplitude sensitivity, 2.4 GHz interference on ESP32-S3, and the need for disciplined negative controls (fans, traffic changes, stillness vs. emptiness).
- **Why HackRF Pro (SeeFi Issue #2) Is Not a COTS CSI NIC:** As noted in [research.md](../research.md), HackRF Pro is a single-channel, half-duplex SDR targeted at SeeFi's receive-only spectrum waterfall experiment (Issue #2). While a 20 MHz raw I/Q recording from an SDR *could* theoretically be passed through a custom software 802.11 L-LTF demodulator offline, HackRF is an 8-bit/12-bit-class single-chain receive-only front-end with no native 802.11 MAC/PHY association, no multi-antenna coherence, and high software-demodulator complexity. Keeping Issue #2 (spectrum waterfall) and Issue #1 (dedicated CSI hardware) cleanly separated avoids conflating two fundamentally different measurement instruments.
- **The 2026 Practical Fork in the Road:** For new lab experiments today, two hardware families stand cleanly above legacy EOL silicon:
  1. **Espressif ESP32-C5 / ESP32-S3** for lowest-friction, host-OS-independent, vendor-supported 1T1R CSI with explicit `agc_gain`/`fft_gain` telemetry (accepting the 1T1R single-antenna limitation), and
  2. **Intel AX200 / AX210 with FeitCSI (or PicoScenes)** on Linux when true **2×2 co-clocked MIMO CSI Ratio**, 5/6 GHz operation, and up to 160 MHz bandwidth are required (accepting out-of-tree Linux kernel driver maintenance).

---

## 5. IEEE 802.11bf-2025 (WLAN Sensing): Standard vs. Practical Reality

### 5.1 Standardization Status and Spectral Scope

**IEEE Std 802.11bf-2025** (*IEEE Standard for Information Technology—Telecommunications and Information Exchange Between Systems—Local and Metropolitan Area Networks—Specific Requirements—Part 11: Wireless LAN Medium Access Control (MAC) and Physical Layer (PHY) Specifications—Amendment 4: Enhancements for Wireless LAN Sensing*), developed by Task Group TGbf, received IEEE-SA Standards Board approval on **May 28, 2025** and was officially published on **September 26, 2025** [IEEE 802.11bf-2025; Ropitault et al. 2024; Chen et al. 2023].

The amendment defines standardized MAC and PHY sensing procedures across two license-exempt spectral regimes:

1. **Sub-7 GHz WLAN Sensing ($1\text{ GHz}\text{--}7.125\text{ GHz}$):** Operates in 2.4, 5, and 6 GHz bands by extending 802.11ax/be OFDM Null Data Packet (NDP) sounding and beamforming feedback mechanisms for multipath CSI extraction.
2. **DMG / EDMG Sensing (above $45\text{ GHz}$, primarily $60\text{ GHz}$ mmWave):** Extends 802.11ad/ay Directional Multi-Gigabit (DMG) phased-array beamforming for radar-like wideband sensing.

### 5.2 Architectural Roles and Topologies

IEEE 802.11bf cleanly decouples **session control roles** from **RF measurement roles**:

- **Sensing Initiator:** The STA (AP or non-AP client) that initiates, configures, and manages a sensing session and typically consumes the resulting measurements.
- **Sensing Responder:** One or more STAs participating in a sensing session at the Initiator's request.
- **Sensing Transmitter:** A participating STA that transmits sensing PPDUs (e.g., NDPs or DMG sensing bursts) during a measurement instance.
- **Sensing Receiver:** A participating STA that receives sensing PPDUs and estimates the channel (CSI or CIR).

Because an Initiator or Responder may act as Sensing Transmitter, Sensing Receiver, or both, 802.11bf natively encompasses **bistatic** (separate Tx and Rx), **multistatic** (multiple transmitters/receivers coordinated in one session), and **monostatic** (co-located Tx and Rx, primarily relevant in 60 GHz DMG with full-duplex/isolated arrays) topologies. It also defines **Sensing by Proxy (SBP)**, allowing a resource-constrained non-AP STA (*SBP Initiator*) to request that an AP (*SBP Responder*) orchestrate a sensing session with other STAs on its behalf and relay the sensing results back.

### 5.3 Sub-7 GHz Sensing Procedures: TB vs. Non-TB

A sub-7 GHz WLAN sensing lifecycle proceeds through **Sensing Session Setup** (capability discovery and association) $\rightarrow$ **Sensing Measurement Setup** (negotiating bandwidth, roles, feedback format, reporting type, and cadence) $\rightarrow$ repeated **Sensing Measurement Instances** $\rightarrow$ **Teardown**. Two measurement procedures are defined:

#### 1. Trigger-Based (TB) Sensing (AP-Initiated, Multi-STA)
The AP acts as Sensing Initiator and orchestrates one or more Responder STAs through up to four sequential phases per measurement instance:

```text
Phase:            (1) Polling         (2) DL Sounding (I2R)       (3) UL Sounding (R2I)        (4) Reporting
AP (Initiator):   [Polling TF] ──┐    [NDPA] + [DL NDP] ──┐       [Sounding TF] ──┐            [Report TF] ──┐
                                 ▼                        ▼                       ▼                          ▼
Responder STAs:   ◀── [CTS-to-Self]   (estimate DL CSI)           [UL TB NDP] ────┘            [OFDMA CSI Reports]
```

1. **Polling Phase:** The AP sends a *Sensing Polling Trigger Frame* to verify which participating STAs are awake and available; ready STAs reply (e.g., via CTS-to-Self), preventing wasted sounding airtime.
2. **NDPA Sounding Phase (Downlink / Initiator-to-Responder, I2R):** The AP transmits a *Sensing NDPA* followed by a *Sensing NDP* (preamble training fields with no data payload). Designated Sensing Receiver STAs estimate downlink CSI from the NDP LTFs.
3. **TF Sounding Phase (Uplink / Responder-to-Initiator, R2I):** The AP transmits a *Sensing Sounding Trigger Frame* instructing designated Sensing Transmitter STAs to transmit synchronized uplink TB NDPs, enabling the AP to measure uplink CSI directly.
4. **Reporting Phase:** Sensing Receiver STAs return measurements to the AP (multiplexed via OFDMA Resource Units to curb overhead) using one of three standardized reporting policies:
   - **Immediate Reporting:** Feedback returned immediately in the same measurement instance (lowest latency).
   - **Delayed Reporting:** Multiple measurement instances buffered and reported in a batch (lower MAC overhead).
   - **Threshold-Based Reporting:** Feedback suppressed unless the responder's local CSI variation exceeds a negotiated threshold (substantial airtime savings in static scenes).

#### 2. Non-Trigger-Based (Non-TB) Sensing (Client-Initiated, Point-to-Point)
A non-AP STA acts as Sensing Initiator (typically interacting directly with an AP Responder) using direct NDPA/NDP frame exchanges without AP-centric trigger orchestration.

#### Standardized CSI Feedback Format
Whereas legacy 802.11ac/ax explicit beamforming feedback reports a *compressed unitary steering matrix* $\mathbf{V}_k$ (quantized Givens rotation angles that strip away absolute path amplitudes and singular values needed for sensing), IEEE 802.11bf specifies dedicated **CSI matrix reporting** parameterized by $N_{\text{tx}}$, $N_{\text{rx}}$, **subcarrier grouping/decimation factor $N_g$** (reporting every $N_g$-th tone to trade spectral resolution against airtime), quantization bitwidth $N_b$, and per-stream SNR metadata.

### 5.4 Above-45 GHz (60 GHz DMG / EDMG) Sensing

At $60\text{ GHz}$ ($\lambda \approx 5\text{ mm}$, channel bandwidth $B = 2.16\text{ GHz}$ or bonded wider channels), multipath delay resolution sharpens to $\Delta \tau \approx 0.46\text{ ns}$ ($\approx 14\text{ cm}$ path length, $7\text{ cm}$ monostatic range resolution) and phased-array antennas form narrow pencil beams. Rather than sub-7 GHz OFDM subcarrier CSI, DMG sensing employs directional **DMG Sensing Bursts**, sector sweeps, and Golay complementary training sequences to estimate wideband time-domain **Channel Impulse Responses (CIR)**, range-Doppler maps, and beam azimuth/AoA—functioning far closer to a short-range mmWave radar than sub-7 GHz multipath Wi-Fi sensing.

### 5.5 The 2025–2026 Reality Gap: Published Standard vs. Shipping Drivers

> [!WARNING]
> **A published IEEE standard is not a shipping OS API.** As emphasized in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md), a Wi-Fi logo or 802.11bf publication date does not mean consumer hardware or kernels expose sensing primitives to user software.

As of 2025–2026, the gap between the IEEE 802.11bf-2025 specification and real-world software accessibility remains wide:

1. **Linux Kernel (`cfg80211` / `mac80211` / `nl80211`):** Upstream Linux wireless subsystems do **not** provide a standardized `nl80211` user-space API or `mac80211` state machine for 802.11bf session setup, sounding control, or CSI report streaming. Historical proposals to expose generic CSI configuration via `nl80211` vendor hooks met upstream resistance; vendor-specific telemetry (such as Qualcomm `ath11k` Channel Frequency Response capture) remains isolated in out-of-tree patches relying on `debugfs` and `relayfs`.
2. **macOS, Windows, iOS, and Android:** Mainstream desktop and mobile OS network stacks expose Wi-Fi strictly as a data-transport interface (plus coarse RSSI/BSSID scan metadata); none provide a public, cross-vendor 802.11bf CSI streaming API to local applications.
3. **Consumer APs and Silicon:** Commercial Wi-Fi sensing products deployed in routers and smart-home devices operate through closed, vendor-proprietary firmware hooks and cloud/AP-side pipelines rather than open, user-inspectable 802.11bf CSI feeds. Most public 802.11bf protocol evaluations still run in `ns-3` simulation modules or FPGA/SDR testbeds (`openwifi`, USRP) rather than stock retail laptops.

**Practical takeaway:** IEEE 802.11bf-2025 is valuable to SeeFi as an **architectural template** (demonstrating clean separation of capability setup, deterministic NDP sounding, and explicit reporting/threshold policies), *not* as a driver interface SeeFi can rely on for Issue #1.

---

## 6. Direct Implications for SeeFi (Issue #1: Consented Lab Motion Test)

Translating the physical-layer constraints above directly onto SeeFi's [Issue #1 design goals](../how-wifi-sensing-works.md) yields five non-negotiable engineering requirements for any falsifiable lab experiment:

### 6.1 Concrete Hardware and Link-Control Requirements

1. **Dedicated, Fixed-Parameter Owned Lab Link (Never Passive Home Router Traffic):**
   - Use an owned transmitter–receiver pair exclusively within the consented lab space, filtering ingestion strictly to the lab transmitter's MAC/session header (no third-party frame capture or payload decoding).
   - Pin **channel**, **bandwidth** (e.g., fixed 20 MHz HT20 or HE20—no dynamic 20/40/80 switching), **MCS** (e.g., fixed MCS0), and **transmit power**, with **TxBF and STBC disabled**. Any change in received `sig_mode`, `cwb`, or `mcs` metadata must be surfaced as a link-configuration fault rather than passed silently to a motion detector.
2. **Deterministic Sounding Rate Floor and Explicit Abstention (`unavailable`):**
   - Drive the lab transmitter at a steady sounding cadence exceeding the physical Nyquist bound for the fixture's maximum speed: target **$f_p \ge 100\text{ Hz}$ at $2.4\text{ GHz}$** or **$f_p \ge 200\text{ Hz}$ at $5\text{ GHz}$** (including margin for CSMA/CA jitter and amplitude-only squared-power cross-terms).
   - Monitor actual inter-packet interval $\Delta t_m = t_m - t_{m-1}$, packet-drop fraction, and timestamp monotonicity on every window. Whenever effective packet rate falls below the configured floor or an acquisition gap exceeds $\Delta t_{\max}$, **emit `unavailable`** with a visible time gap (matching [visual-direction.md](../visual-direction.md))—never interpolate across missing frames to claim "no change detected."
3. **AGC Transparency and Auditability:**
   - Record raw hardware gain telemetry (`agc_gain`, `fft_gain` on ESP32-C5/C6/S3; per-chain RSSI/`agc` on Intel NICs) alongside every CSI frame.
   - Use $L_2$-normalized subcarrier amplitudes as the initial frozen baseline statistic (canceling common AGC steps automatically), while simultaneously displaying gain-step events in experiment receipts so any residual AGC-correlated false alarm during static-room controls is immediately auditable.
4. **Hardware-Agnostic Core Schema (`CsiFrame`) Before Hardware Purchase:**
   - Mirror Issue #2's synthetic-first architecture: define a versioned, hardware-neutral `CsiFrame` replay record inside the Rust core carrying monotonic host/device timestamps, source provenance (`synthetic` / `replay` / `live`), PHY mode, channel/BW, active subcarrier index map (explicitly excluding DC/guard nulls), complex array `H[n_rx][n_tx][n_sc]`, per-packet `rssi` / `noise_floor` / `agc_gain` / `fft_gain`, and validity flags (`first_word_invalid`, `mcs_changed`, `gap_preceded`).
   - This lets the exact same baseline change detector and evaluation harness run on synthetic fixtures (including injected AGC jumps, PDD/SFO phase ramps, and packet-drop gaps) and later accept either a 1T1R ESP32-C5 UART adapter or a 2×2 Intel AX210 FeitCSI Linux adapter without rewriting the core.
5. **Confounder-Mapped Negative Control Suite:**
   Every hardware qualification run for Issue #1 should report false alarms per hour, miss rate, detection latency, and abstention (`unavailable`) rate across **whole held-out sessions and separate days**, explicitly testing:
   - *Long-dwell static empty room* (catches AGC hysteresis toggling, SFO slips, thermal drift, and co-channel interference).
   - *Stationary mechanical fixture* (verifies that stillness is labeled `no change detected`, never "empty").
   - *Controlled packet-rate drop / Tx pause* (verifies deterministic transition to `unavailable` without a spurious change alert).
   - *Deliberate Tx power / MCS step in a static room* (verifies confounder flagging rather than false motion).
   - *Non-target nuisance controls* (desk fan, out-of-zone activity) vs. *labelled mechanical fixture motion* at fixed speed and geometry.

### 6.2 Single-Antenna (ESP32-C5/S3) vs. Dual-Antenna (Intel AX210) Tradeoff Summary

| Decision Dimension | Option A: Paired ESP32-C5 (or ESP32-S3) Nodes | Option B: Intel AX210 + Linux FeitCSI (+ Owned Tx) |
|---|---|---|
| **Primary Advantage** | Official vendor CSI SDK, explicit `agc_gain`/`fft_gain`, host-OS agnostic (USB-UART), USD 15–40 total, 5 GHz + HE20 (242 tones) on ESP32-C5 | Co-clocked **2×2 MIMO** enabling true **CSI Ratio** (cancels CFO/PLL/PDD/SFO/AGC), 5 & 6 GHz, up to 160 MHz (1992 tones) |
| **Primary Limitation** | Strictly **1T1R SISO**—no single-chip CSI ratio; blind spots at amplitude extrema; 8-bit signed I/Q quantization | **Linux-only** out-of-tree `iwlwifi` DKMS driver maintenance; requires a Linux radio host and separate controlled Tx |
| **Best Fit for SeeFi Issue #1** | Fastest, lowest-maintenance path to falsify/qualify a **simple amplitude-change baseline** (`change / no change / unavailable`) with zero kernel fragility | Necessary if amplitude-only 1T1R exhibits unacceptable blind spots or false-alarm rates and SeeFi decides to test **phase-coherent Doppler / CSI Ratio** |

### 6.3 High-Leverage Open Hardware & Protocol Questions

Before purchasing hardware or freezing the Issue #1 adapter boundary, three concrete design decisions warrant alignment:

1. **First Lab Hardware Tier (Amplitude-Only 1T1R vs. Phase-Coherent 2×2 MIMO):** Should Issue #1 begin with two **ESP32-C5** (5 GHz + 2.4 GHz, official `esp-csi` SDK, USB-UART, zero Linux kernel patching, amplitude + AGC telemetry only), or jump straight to an **Intel AX210 + FeitCSI** on a dedicated Linux host to enable true co-clocked **CSI Ratio** phase coherence from day one?
2. **Owned Dedicated Transmitter vs. Existing Lab AP:** Do we commit strictly to a **dedicated owned Tx node** (e.g., second ESP32-C5 sending fixed-MCS, fixed-power ESP-NOW/UDP frames at $\ge 200\text{ Hz}$ on an isolated 5 GHz channel, eliminating all AP TxBF/rate-control confounders), or is there any requirement to test against a configurable owned Linux/OpenWrt AP?
3. **Synthetic Impairment Fixture & Schema Freeze First:** Mirroring Issue #2's synthetic-first workflow, should we first implement a hardware-neutral `CsiFrame` replay format and synthetic CSI generator (explicitly modeling AGC jumps, PDD/SFO phase distortion, and CSMA/CA packet-drop gaps) to validate our abstention and baseline change-detection logic *before* ordering any CSI radios?

---

## 7. References

- **IEEE Std 802.11bf-2025:** *IEEE Standard for Information Technology—Telecommunications and Information Exchange Between Systems—Local and Metropolitan Area Networks—Specific Requirements—Part 11: Wireless LAN Medium Access Control (MAC) and Physical Layer (PHY) Specifications—Amendment 4: Enhancements for Wireless LAN Sensing*, approved May 28, 2025, published September 26, 2025. [IEEE SA Standard 802.11bf-2025](https://standards.ieee.org/ieee/802.11bf/11574/).
- **Ropitault, T., Blandino, S., Sahoo, A., and Golmie, N.** (2024). *IEEE 802.11bf: Enabling the Widespread Adoption of Wi-Fi Sensing*. IEEE Communications Standards Magazine, vol. 8, no. 1. DOI: [`10.1109/MCOMSTD.0001.2300032`](https://doi.org/10.1109/MCOMSTD.0001.2300032) · [NIST Publication Page](https://www.nist.gov/publications/ieee-80211bf-enabling-widespread-adoption-wi-fi-sensing).
- **Chen, C., Song, H., Li, Q.-H., Meneghello, F., Restuccia, F., and Cordeiro, C.** (2023). *Wi-Fi Sensing Based on IEEE 802.11bf*. IEEE Communications Magazine, vol. 61, no. 1, pp. 121–127. DOI: [`10.1109/MCOM.007.2200347`](https://doi.org/10.1109/MCOM.007.2200347).
- **Ma, Y., Zhou, G., and Wang, S.** (2019). *WiFi Sensing with Channel State Information: A Survey*. ACM Computing Surveys (CSUR), vol. 52, no. 3. DOI: [`10.1145/3310194`](https://doi.org/10.1145/3310194).
- **Hernandez, S. M., and Bulut, E.** (2022). *WiFi Sensing on the Edge: Signal Processing Techniques and Challenges for Real-World Systems*. IEEE Communications Surveys & Tutorials. DOI: [`10.1109/COMST.2022.3209144`](https://doi.org/10.1109/COMST.2022.3209144).
- **Halperin, D., Hu, W., Sheth, A. N., and Wetherall, D.** (2011). *Tool Release: Gathering 802.11n Traces with Channel State Information*. ACM SIGCOMM Computer Communication Review, vol. 41, no. 1. DOI: [`10.1145/1925861.1925870`](https://doi.org/10.1145/1925861.1925870).
- **Sen, S., Radunović, B., Roy Choudhury, R., and Minka, T.** (2012). *You Are Facing the Mona Lisa: Spot Localization Using PHY Layer Information*. Proc. ACM MobiSys 2012. DOI: [`10.1145/2307636.2307654`](https://doi.org/10.1145/2307636.2307654).
- **Kotaru, M., Joshi, K., Bharadia, D., and Katti, S.** (2015). *SpotFi: Decimeter Level Localization Using WiFi*. Proc. ACM SIGCOMM 2015. DOI: [`10.1145/2785956.2787487`](https://doi.org/10.1145/2785956.2787487).
- **Xie, Y., Li, Z., and Li, M.** (2015 / 2019). *Precise Power Delay Profiling with Commodity WiFi*. Proc. ACM MobiCom 2015, DOI: [`10.1145/2789168.2790124`](https://doi.org/10.1145/2789168.2790124); expanded journal version in IEEE Transactions on Mobile Computing, 2019, DOI: [`10.1109/TMC.2018.2860991`](https://doi.org/10.1109/TMC.2018.2860991).
- **Zhuo, Y., Zhu, H., Liu, Q., and Chang, S.** (2017 / 2018). *Perceiving Accurate CSI Phases with Commodity WiFi Devices*. Proc. IEEE INFOCOM 2017, DOI: [`10.1109/INFOCOM.2017.8056964`](https://doi.org/10.1109/INFOCOM.2017.8056964); expanded journal version *$\pi$-Splicer: Perceiving Accurate CSI Phases with Commodity WiFi Devices*, IEEE Transactions on Mobile Computing, DOI: [`10.1109/TMC.2018.2793222`](https://doi.org/10.1109/TMC.2018.2793222).
- **Zeng, Y., Wu, D., Xiong, J., Yi, E., Gao, R., and Zhang, D.** (2019). *FarSense: Pushing the Range Limit of WiFi-based Respiration Sensing with CSI Ratio of Two Antennas*. Proc. ACM IMWUT (UbiComp), vol. 3, no. 3. DOI: [`10.1145/3351279`](https://doi.org/10.1145/3351279).
- **Zheng, Y., Zhang, Y., Qian, K., Zhang, G., Liu, Y., Wu, C., and Yang, Z.** (2019). *Zero-Effort Cross-Domain Gesture Recognition with Wi-Fi* (Widar3.0). Proc. ACM MobiSys 2019. DOI: [`10.1145/3307334.3326081`](https://doi.org/10.1145/3307334.3326081).
- **Gringoli, F., Schulz, M., Link, J., and Hollick, M.** (2019). *Free Your CSI: A Channel State Information Extraction Platform For Modern Wi-Fi Chipsets* (Nexmon CSI). Proc. ACM WiNTECH 2019. DOI: [`10.1145/3349623.3355477`](https://doi.org/10.1145/3349623.3355477).
- **Jiang, Z., Luan, T. H., Ren, X., Lv, D., Hao, H., Wang, J., Zhao, K., Xi, W., Xu, Y., and Li, R.** (2022). *Eliminating the Barriers: Demystifying Wi-Fi Baseband Design and Introducing the PicoScenes Wi-Fi Sensing Platform*. IEEE Internet of Things Journal. DOI: [`10.1109/JIOT.2021.3104666`](https://doi.org/10.1109/JIOT.2021.3104666).
- **Hutar, M., Brida, P., and Machaj, J.** (2023). *FeitCSI, the 802.11 CSI tool*. [https://feitcsi.kuskosoft.com](https://feitcsi.kuskosoft.com).
- **Espressif Systems.** *ESP-CSI Repository & ESP-IDF Wi-Fi Channel State Information Programming Guide* (including `esp_csi_gain_ctrl`, ESP32/S2/S3/C3/C5/C6 datasheets). [https://github.com/espressif/esp-csi](https://github.com/espressif/esp-csi).
- **Pace, F.** *ESPectre: Wi-Fi Motion Sensing on ESP32*. [https://github.com/francescopace/espectre](https://github.com/francescopace/espectre) (Adafruit Feather ESP32-S3 port: [https://github.com/adafruit/espectre](https://github.com/adafruit/espectre)).
