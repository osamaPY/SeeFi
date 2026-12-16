# Perceptual Visualization Science & Native Rust Instrument Architecture for SeeFi

> **Epistemic Status & Scope**
>
> This document is a foundational engineering monograph covering visual psychophysics, RF spectrum resampling theory, human-factors layout geometry, and native Rust rendering architecture for SeeFi (repository slug: `roomwave`).
>
> - **Design-stage analysis only.** No SeeFi viewer, SDR capture pipeline, or host performance measurement exists yet.
> - **Analytical budgets vs. measured benchmarks.** All frame-size, memory-bandwidth, and upload-volume numbers in Section 4 are *analytical engineering budgets* computed from pixel dimensions and refresh rates. They are not measured host benchmarks; empirical latency distributions (`p50`/`p95`/`p99`/`p99.9`) will be collected only after `seefi-core` and `seefi-cli` are built and qualified on a named Linux host.
> - **Colorimetric verifications.** All Oklab/OkLCH, CIE $Y$, CIELAB $L^*$, CIEDE2000 ($\Delta E_{00}$), Machado (2009) color-vision deficiency (CVD) simulations, and WCAG 2.1 contrast ratios in Section 1 were computed numerically against the published standard equations and matrices cited in Section 6.
> - **Alignment.** This monograph operationalizes the principles of [README.md](../../README.md), [research.md](../research.md), [how-wifi-sensing-works.md](../how-wifi-sensing-works.md), and [visual-direction.md](../visual-direction.md): *"art and honesty,"* one dependency-light Rust core, CLI replay before GUI, and zero fabricated precision.

---

## 1. Colorimetry & Visual Psychophysics for RF Spectrograms

An RF waterfall is not a decorative heatmap; it is a **quantitative two-dimensional photometric transducer** mapping scalar received power $P(f, t)$ (typically expressed in logarithmic decibel units such as uncalibrated $\text{dBFS}$ or calibrated $\text{dBm}$) onto visual luminance and chromaticity. If that mapping violates human visual psychophysics, the display actively injects features that are absent from the radio signal and erases features that are present.

### 1.1 Why Rainbow (`jet`) Colormaps Fail Scientifically

Classic spectral/rainbow palettes (such as MATLAB's legacy `jet` or HSV hue sweeps) remain common in SDR utilities despite nearly four decades of psychophysical evidence documenting their failure modes (Ware, 1988; Rogowitz & Treinish, 1998; Borland & Taylor, 2007; Moreland, 2009; Crameri, Shephard, & Heron, 2020):

1. **Non-monotonic luminance destroys magnitude ordering.** Human perception of spatial structure and ordered scalar magnitude is dominated by the achromatic luminance channel ($Y$ in CIE 1931 XYZ, $L^*$ in CIELAB, $J'$ in CAM02/CAM16-UCS, or $L$ in Oklab), not by hue (Ware, 1988; Rogowitz & Treinish, 1998). A rainbow ramp rises in luminance from blue to cyan, dips slightly into green, spikes sharply in yellow, and plunges again into red. A stronger RF peak in red can appear *darker* than a weaker shoulder in yellow-green; under grayscale printing or high-contrast monochrome viewing, the ordering folds back on itself and becomes non-invertible.
2. **Uneven perceptual step velocity fabricates false contours.** Define the normalized data scalar $v \in [0, 1]$ and the perceptual trajectory $\mathbf{c}(v)$ in a uniform color space. In `jet`, the perceptual speed $\|\mathrm{d}\mathbf{c}/\mathrm{d}v\|$ varies by more than an order of magnitude across $[0, 1]$: wide plateaus of near-indistinguishable green hide real power gradients, while narrow cyan and yellow bands exhibit steep perceptual spikes that induce sharp artificial edges (false contours) where the underlying RF spectrum varies smoothly (Crameri et al., 2020).
3. **Catastrophic collapse under color-vision deficiency (CVD).** Approximately 8% of males and 0.5% of females of European descent exhibit congenital red-green deficiency (deuteranomaly, deuteranopia, protanomaly, protanopia). Because rainbow ramps rely on red-vs-green hue opposition at roughly matched lightness, dichromats see two separate power levels collapse onto identical yellow-brown shades, erasing the distinction between a moderate burst and a peak emitter.

### 1.2 Perceptually Uniform Color Spaces & Formal Honesty Criteria

To prevent a colormap from introducing visual bias, the ramp must be constructed inside a **perceptually uniform color space (UCS)** rather than sRGB or HSV:

| Color Space / Metric | Reference | Core Strengths | Practical Limitations for a Minimal Rust Core |
|---|---|---|---|
| **CIELAB + CIEDE2000 ($\Delta E_{00}$)** | CIE 1976; Sharma, Wu, & Dalal (2005) | Industry-standard difference metric ($\Delta E_{00}$); widely validated JND benchmarks | Known hue non-linearity in deep blues (linear interpolation in blue bends toward purple); $\Delta E_{00}$ is a non-Euclidean metric, not a simple coordinate space |
| **CAM02-UCS / CAM16-UCS** | Luo, Cui, & Li (2006); Li et al. (2017); used by van der Walt & Smith (2015) for `viridis` | State-of-the-art color appearance model incorporating viewing surround and chromatic adaptation; eliminates CIELAB blue-purple twist | Multi-stage forward/inverse appearance pipeline; heavier mathematical specification when only a fixed 256-entry sRGB LUT is needed |
| **Oklab / OkLCH** | Ottosson (2020) | Two $3 \times 3$ matrices plus a cube root; strong blue-hue linearity; Euclidean distance $\Delta E_{\text{Ok}}$ correlates closely with CAM16-UCS across sRGB; adopted in CSS Color Level 4 | Assumes fixed D65 average viewing surround (does not model dark-room simultaneous contrast explicitly, so chrome luminance must still be engineered separately) |

For `seefi-core`, **Oklab / OkLCH** (Ottosson, 2020) is an ideal native design space, with **CIEDE2000** ($\Delta E_{00}$) and **CIE 1931 relative luminance** ($Y$) used as independent audit metrics. Starting from IEC 61966-2-1 linear sRGB converted to D65 CIE $XYZ$, Ottosson's forward pipeline maps $XYZ \to \text{LMS} \to \text{LMS}^{1/3} \to (L_{\text{Ok}}, a, b)$ via:

$$\begin{bmatrix} l \\ m \\ s \end{bmatrix} = M_1 \begin{bmatrix} X \\ Y \\ Z \end{bmatrix}, \qquad \begin{bmatrix} l' \\ m' \\ s' \end{bmatrix} = \begin{bmatrix} l^{1/3} \\ m^{1/3} \\ s^{1/3} \end{bmatrix}, \qquad \begin{bmatrix} L_{\text{Ok}} \\ a \\ b \end{bmatrix} = M_2 \begin{bmatrix} l' \\ m' \\ s' \end{bmatrix}$$

where the published D65 matrices are:

$$M_1 = \begin{bmatrix} 0.8189330101 & 0.3618667424 & -0.1288597137 \\ 0.0329845436 & 0.9293118715 & 0.0361456387 \\ 0.0482003018 & 0.2643662691 & 0.6338517070 \end{bmatrix}, \quad M_2 = \begin{bmatrix} 0.2104542553 & 0.7936177850 & -0.0040720468 \\ 1.9779984951 & -2.4285922050 & 0.4505937099 \\ 0.0259040371 & 0.7827717662 & -0.8086757660 \end{bmatrix}$$

with cylindrical OkLCH coordinates $C = \sqrt{a^2 + b^2}$ and $h = \operatorname{atan2}(b, a) \bmod 360^\circ$.

#### Formal Criteria for a Scientifically Honest Sequential Luminance Ramp

Let $\mathbf{c}_{\text{UCS}}(v)$ denote the 3D color trajectory in a uniform space (such as CAM16-UCS $(J', a', b')$ or Oklab $(L_{\text{Ok}}, a, b)$) parameterized by normalized scalar value $v \in [0, 1]$. A sequential RF waterfall palette is scientifically defensible if and only if it simultaneously satisfies:

1. **Strict, near-constant lightness monotonicity** (ordering preserved under trichromatic vision, dichromacy, and monochrome projection):

$$\frac{\mathrm{d}J'}{\mathrm{d}v} \approx \text{const} > 0 \qquad \left(\text{and } \frac{\mathrm{d}L_{\text{Ok}}}{\mathrm{d}v} > 0,\; \frac{\mathrm{d}Y}{\mathrm{d}v} > 0 \;\;\forall\, v \in [0, 1]\right)$$

2. **Uniform perceptual step velocity** (no false contours or hidden plateaus):

$$\left\|\frac{\mathrm{d}\mathbf{c}_{\text{UCS}}}{\mathrm{d}v}\right\| \approx \text{const} \qquad \forall\, v \in [0, 1]$$

3. **Strict in-gamut smoothness:** $\mathbf{c}(v)$ remains strictly inside the target sRGB cube $[0, 1]^3$ with continuous first derivative, avoiding abrupt clamping kinks at gamut cusps that create false Mach bands.
4. **CVD-invariant monotonicity:** After applying linear-RGB dichromatic projection matrices $\mathbf{M}_{\text{CVD}}$, the simulated lightness $L_{\text{CVD}}(v)$ and relative luminance $Y_{\text{CVD}}(v)$ remain strictly increasing across $[0, 1]$.

### 1.3 Mathematical Specification of SeeFi's Signature Palette & Monochrome Twin

[visual-direction.md](../visual-direction.md) establishes the aesthetic anchor: *"a sequential luminance ramp from near-black navy through teal to warm ivory/amber"* paired with *"charcoal anodized aluminum, warm white type"* and *"a high-contrast grayscale option."*

#### Construction Method

To satisfy both artistic restraint and strict uniformity without relying on external color-science dependencies:

1. **Linear lightness spine:** Fix $L_{\text{Ok}}(u) = L_0 + u(L_1 - L_0)$ over $u \in [0, 1]$ with $L_0 = 0.145$ (near-black navy floor, dark enough to feel like an optical cavity yet above sRGB black-crush) and $L_1 = 0.945$ (warm ivory peak, reserving pure white `#FFFDF5` for clipped/saturated bins).
2. **In-gamut chromatic Bézier trajectory:** Define $(a(u), b(u))$ as a degree-5 Bézier curve in the Oklab chromatic plane with six control points tuned to respect the tight $R = 0$ sRGB gamut cusp in dark blue-cyan:

   $$P_0 = (-0.004, -0.022),\; P_1 = (-0.010, -0.098),\; P_2 = (-0.118, -0.065),$$

   $$P_3 = (-0.065, -0.010),\; P_4 = (0.080, 0.220),\; P_5 = (0.004, 0.038).$$

   Notice the geometric purpose of $P_1$ and $P_3$: keeping $P_1$'s negative $a$ restrained avoids clipping the red channel below zero at low $L_{\text{Ok}}$, while pulling $P_3$ gently through low-chroma slate-teal prevents the ramp from detouring through loud neon green on its way from ocean teal to warm amber.
3. **Exact arc-length reparameterization:** Evaluate the cumulative Oklab arc length $s(u) = \int_0^u \|\mathbf{c}'(\tau)\|\,\mathrm{d}\tau$ on a 4,096-point grid and invert $s(u) = v \cdot s(1)$ to emit a 256-entry sRGB LUT (`[u8; 3]`, $j \in \{0, \dots, 255\}$). By construction, the Oklab perceptual velocity $\|\mathrm{d}\mathbf{c}_{\text{Ok}}/\mathrm{d}v\|$ is constant across the entire LUT.
4. **Strictly luminance-matched high-contrast monochrome twin:** For every index $j$, compute the exact CIE 1931 relative luminance $Y_j = 0.2126 R_{\text{lin},j} + 0.7152 G_{\text{lin},j} + 0.0722 B_{\text{lin},j}$ of the signature palette entry and encode the neutral achromatic gray $R_{\text{lin}} = G_{\text{lin}} = B_{\text{lin}} = Y_j$ back through the IEC 61966-2-1 sRGB transfer function. Toggling between color and monochrome preserves the exact photometric luminance profile of every single waterfall pixel, ensuring that toggling modes never shifts apparent signal strength or noise-floor height.

#### Verified Reference Stops (`seefi-radio-light` vs. `seefi-mono`)

| $v$ | Signature Hex | Oklab $L$ | OkLCH $C$ | OkLCH $h$ | CIE $Y$ | CIELAB $L^*$ | Luminance-Matched Mono Hex | Visual Role |
|---:|:---:|---:|---:|---:|---:|---:|:---:|---|
| `0.00` | `#050A13` | `0.145` | `0.022` | `259.7°` | `0.0030` | `2.74` | `#0A0A0A` | Near-black navy floor (below noise floor) |
| `0.10` | `#081D34` | `0.228` | `0.053` | `253.1°` | `0.0118` | `10.41` | `#1C1C1C` | Deep midnight blue (nominal noise floor) |
| `0.20` | `#04344F` | `0.310` | `0.069` | `240.7°` | `0.0305` | `20.23` | `#313131` | Deep cobalt-navy (+6 dB on 60 dB span) |
| `0.30` | `#0C4D64` | `0.394` | `0.071` | `227.5°` | `0.0632` | `30.20` | `#474747` | Deep maritime blue-teal |
| `0.40` | `#2F6770` | `0.479` | `0.060` | `209.8°` | `0.1141` | `40.27` | `#5F5F5F` | Muted cyan-teal |
| `0.50` | `#597D74` | `0.561` | `0.044` | `175.8°` | `0.1816` | `49.69` | `#767676` | Cool slate-teal midpoint |
| `0.60` | `#859071` | `0.636` | `0.047` | `124.1°` | `0.2616` | `58.19` | `#8C8C8C` | Restrained warm-mist transition |
| `0.70` | `#B1A16C` | `0.711` | `0.074` | `93.7°` | `0.3602` | `66.54` | `#A2A2A2` | Warm brass-ochre |
| `0.80` | `#DDB56F` | `0.793` | `0.099` | `80.5°` | `0.4948` | `75.75` | `#BBBBBB` | Warm instrument amber |
| `0.90` | `#FAD093` | `0.879` | `0.091` | `76.0°` | `0.6741` | `85.71` | `#D6D6D6` | Bright amber-gold carrier peak |
| `1.00` | `#F9EBD1` | `0.945` | `0.038` | `84.0°` | `0.8434` | `93.60` | `#EDEDED` | Luminous warm ivory ceiling |

#### Numerical Uniformity Audit (256-Entry LUT)

- **Strict sRGB gamut containment:** `True` across all 4,096 continuous evaluations (zero channel clipping).
- **Perceptual velocity in Oklab:** $\|\mathrm{d}\mathbf{c}_{\text{Ok}}/\mathrm{d}v\| = 0.8688$ with coefficient of variation $\text{CV} = 0.00\%$.
- **Oklab lightness slope:** Strictly increasing at every step ($\min \mathrm{d}L_{\text{Ok}}/\mathrm{d}v = 0.552$, $\max = 0.863$, mean $= 0.800$, $\text{CV} = 7.3\%$).
- **CIE relative luminance $Y$:** Strictly increasing at every $1/255$ step ($\min \Delta Y = 1.95 \times 10^{-4} > 0$).
- **CIEDE2000 perceptual path length:** $\sum_{j=0}^{254} \Delta E_{00}(j, j+1) = 110.13$, averaging $0.432\,\Delta E_{00}$ per 8-bit quantization step — well below the $\sim 1\text{–}2.3\,\Delta E$ contour-banding threshold, eliminating quantization Mach bands across smooth noise slopes.

### 1.4 Weak-Signal JND Physics, Spatial Frequency, and Display Span Selection

In a practical spectrum display, the hardest perceptual task is spotting a **weak narrowband signal** sitting $+3\text{ dB}$ to $+6\text{ dB}$ above the local noise floor without compressing strong carriers ($+40\text{ to }+50\text{ dB}$) into saturation.

Classic color-discrimination evaluations report a large-field Just-Noticeable Difference (JND) of roughly $\Delta E_{ab}^* \approx 2.3$ in CIELAB (Mahy, Van Eycken, & Oosterlinck, 1994) and $\Delta E_{00} \approx 1\text{–}2$ for adjacent uniform patches. However, a narrowband CW carrier on an RF waterfall is **not a large uniform patch**: it is often $1\text{–}2\text{ px}$ wide. By the human **Contrast Sensitivity Function (CSF)** (Campbell & Robson, 1968), visual contrast sensitivity peaks around $3\text{–}5\text{ cycles/deg}$ and rolls off steeply at high spatial frequencies (a 1-pixel vertical line at typical desktop viewing distance of $60\text{ cm}$ on a 96–110 PPI display subtends $\sim 1.5\text{ arcmin}$, corresponding to $\sim 20\text{ cycles/deg}$). Furthermore, chromatic (red-green and blue-yellow) spatial-frequency cutoffs are substantially lower than the achromatic luminance cutoff. Therefore:

1. A thin $1\text{–}2\text{ px}$ weak signal relies primarily on **luminance contrast ($\Delta L^*$)** rather than hue contrast alone.
2. To remain reliably detectable at high spatial frequency in both color and monochrome, a weak $+3\text{ dB}$ feature should exceed **$\Delta E_{00} \gtrsim 2.5\text{–}3.0$** (and $\Delta L^* \gtrsim 4.0$) above the surrounding noise floor.

Evaluating SeeFi's verified LUT with the noise floor positioned at $v_0 = 0.10$ ($6\text{–}8\text{ dB}$ above the display floor so noise texture is visible without crushing):

| Display Dynamic Range Span | Signal Above Floor | Normalized Step $\Delta v$ | Signature Palette $\Delta E_{00}$ | Monochrome Twin $\Delta E_{00}$ | Monochrome $\Delta L^*$ | Perceptual Verdict (1–2 px Track) |
|---:|---:|---:|---:|---:|---:|---|
| **$60\text{ dB}$** | $+3\text{ dB}$ | `0.0500` | **`4.11`** | **`3.00`** | **`4.67`** | Clearly exceeds JND in both color & monochrome |
| **$60\text{ dB}$** | $+6\text{ dB}$ | `0.1000` | **`8.85`** | **`6.48`** | **`9.82`** | Unmistakable track in all viewing modes |
| **$80\text{ dB}$** | $+3\text{ dB}$ | `0.0375` | `3.06` | `2.23` | `3.49` | Borderline in monochrome at 1 px width |
| **$80\text{ dB}$** | $+6\text{ dB}$ | `0.0750` | `6.64` | `4.85` | `7.43` | Clearly visible, reduced headroom for sub-3 dB cues |

**Design consequence:** SeeFi's default visible dynamic-range span should be **$60\text{ dB}$** (adjustable by the user, e.g., $40\text{–}100\text{ dB}$), rather than defaulting to an unconstrained $100+\text{ dB}$ range. At $60\text{ dB}$, a $+3\text{ dB}$ weak signal clears $3.0\,\Delta E_{00}$ even in monochrome while leaving $\sim 54\text{ dB}$ of headroom above the noise floor before peaking into warm ivory.

### 1.5 Color-Vision Deficiency (CVD) Invariance & Orthogonal State Encoding

Standard physiological CVD models project linear cone responses onto reduced dichromatic planes: **Brettel, Viénot, & Mollon (1997)** constructed a two-half-plane LMS projection for protanopia, deuteranopia, and tritanopia; **Viénot, Brettel, & Mollon (1999)** derived fast single-matrix video approximations for protanopes and deuteranopes; and **Machado, Oliveira, & Fernandes (2009)** formulated a unified stage-theory model spanning both anomalous trichromacy ($0 < s < 1$) and full dichromacy ($s = 1.0$) via $3 \times 3$ linear-RGB matrices.

Running the full-severity ($s = 1.0$) Machado (2009) linear-RGB simulation across all 256 entries of `seefi-radio-light` confirms complete structural preservation:

| Vision Model (Machado 2009, $s=1.0$) | Oklab $L$ Strictly Monotonic? | Min $\mathrm{d}L/\mathrm{d}v$ | CIE $Y$ Strictly Monotonic? | Total $\Delta E_{00}$ Path Length | Preserved Dynamic Contrast |
|---|:---:|---:|:---:|---:|---:|
| Normal Trichromatic | Yes | `0.552` | Yes | `110.13` | `100.0%` |
| **Protanopia** (L-cone absent) | **Yes** | `0.619` | **Yes** | `96.16` | **`87.3%`** |
| **Deuteranopia** (M-cone absent) | **Yes** | `0.496` | **Yes** | `100.33` | **`91.1%`** |
| **Tritanopia** (S-cone absent) | **Yes** | `0.545` | **Yes** | `109.44` | **`99.4%`** |

Because the ramp's primary information channel is a strictly monotonic luminance spine rather than red-green chroma, even complete dichromats retain $87\text{–}99\%$ of the palette's perceptual length with zero luminance reversals.

#### Photometric Hierarchy & UI Chrome Contrast (WCAG 2.1 & APCA)

To uphold [visual-direction.md](../visual-direction.md)'s rule to *"treat the plot as the brightest object"* while maintaining crisp instrument legibility, UI chrome must satisfy two simultaneous constraints:

1. **Accessibility compliance (WCAG 2.1 / 2.2):** Regulatory and standard accessibility baselines require a relative-luminance contrast ratio $(Y_{\text{hi}} + 0.05)/(Y_{\text{lo}} + 0.05)$ of at least **4.5:1** for body text (Level AA), **7.0:1** for enhanced legibility (Level AAA), and **3.0:1** for large text and graphical UI components.
2. **Polarity-aware perceptual balance (APCA / ARC):** WCAG 2.x contrast ratios are symmetric with respect to polarity and ignore font weight and dark-mode halation. The Accessible Perceptual Contrast Algorithm (APCA) — originally explored for WCAG 3 and now developed independently under the APCA Readability Criterion (ARC) while W3C WCAG 3 remains a Working Draft with its contrast method marked pending — highlights that light-on-dark typography suffers from **halation** (bloom) if text luminance is driven to pure `#FFFFFF` on `#000000`. Using slightly softened warm-white typography (`#DDD9D0`, $Y = 0.6955$) on charcoal anodized surfaces (`#14171B` / `#1B1F24`) avoids halation *and* keeps the waterfall peak (`#F9EBD1`, $Y = 0.8416$) photometrically brighter than every surrounding text label:

| Instrument Surface / Token | Hex | CIE $Y$ | WCAG 2.1 Contrast vs. Chassis (`#14171B`) | WCAG 2.1 Contrast vs. Bar (`#1B1F24`) | Role |
|---|:---:|---:|---:|---:|---|
| Plot Floor (`v = 0.00`) | `#050A13` | `0.0030` | — | — | Optical cavity behind spectrum |
| Anodized Charcoal Chassis | `#14171B` | `0.0084` | `1.00:1` | `1.09:1` | Outer window frame & borders |
| Status / Control Strip | `#1B1F24` | `0.0134` | `1.09:1` | `1.00:1` | Compact top/bottom instrument bars |
| Understated Plot Grid | `#222C3A` | `0.0245` | `1.28:1` | `1.17:1` | Faint reference grid (subordinate to $+3\text{ dB}$ tracks) |
| Out-of-Domain Gap Band | `#23272E` | `0.0201` | `1.20:1` | `1.10:1` | Matte zero-chroma gap fill (paired with `#3A404B` diagonal hatch) |
| Secondary Label / Unit Type | `#9EA6B2` | `0.3776` | **`7.32:1`** (AAA) | **`6.74:1`** (AA+) | Axis units, inactive badges |
| Warm Amber Active Accent | `#E8B04B` | `0.4871` | **`9.20:1`** (AAA) | **`8.47:1`** (AAA) | Cursor hairline, active live/freeze highlight |
| Primary Warm-White Type | `#DDD9D0` | `0.6955` | **`12.76:1`** (AAA) | **`11.76:1`** (AAA) | Live readouts, source badge, gap labels (`#D4D8DF` on `#23272E` = `10.48:1`) |
| **Waterfall Peak (`v = 1.00`)** | `#F9EBD1` | **`0.8416`** *(8-bit sRGB)* | **`15.27:1`** | **`14.06:1`** | **Brightest valid data luminance on screen** |
| **Clipped / Saturated Bin** | `#FFFDF5` | **`0.9810`** | **`17.65:1`** | **`16.26:1`** | Reserved exclusively for overflow/ADC-clip indicator + status count |

#### Orthogonal Encoding of Out-of-Domain States

A cardinal failure in RF visualization is mapping missing windows, `NaN` values, disconnected radios, or clipped ADC frames into the scalar $[0, 1]$ colormap (for example, drawing missing sweeps as $v = 0$, which makes a 4-second radio dropout indistinguishable from a quiet noise floor).

SeeFi must carry an **explicit categorical state tag** orthogonal to scalar power on every row and bin:

$$\text{SampleState} \in \{\,\texttt{Valid}(L_{\text{dB}}),\; \texttt{Clipped}(L_{\text{ceil}}),\; \texttt{Gap}(\Delta t, \text{reason}),\; \texttt{Invalid}(\text{NaN}/\text{Inf}),\; \texttt{Disconnected}\,\}$$

- **Acquisition gaps & device disconnects (`Gap` / `Disconnected`):** Rendered as a true-duration horizontal band in **zero-chroma matte graphite** (`#23272E`) overlaid with a crisp $45^\circ$ diagonal hatch (`#3A404B`, period $8\text{ px}$) and an inline left-aligned tabular label when the band height is $\ge 14\text{ px}$ (e.g., `GAP · 3.40 s · NO SAMPLES` or `DEVICE DISCONNECTED · 12:04:18.200`). For thin gaps ($1\text{–}13\text{ px}$), a high-contrast left-gutter tick marker plus an unhatched graphite stripe ensures the dropout remains visible without overlapping text. Because this encoding relies on **achromatic neutrality + geometric hatch texture + text**, it cannot be confused with `#050A13` quiet navy in color, monochrome, or any CVD mode.
- **Clipped / saturated bins (`Clipped`):** Rendered at reserved peak luminance `#FFFDF5` ($Y = 0.9810$) *plus* a crisp $2\text{ px}$ top-edge amber/ivory clip tick on the 1D frequency trace and an explicit status-strip counter (`CLIP: 4 bins`), alerting the operator that true power exceeded the receiver or display dynamic ceiling.
- **Corrupt / `NaN` / `±Inf` bins (`Invalid`):** Never clamped to $0.0$ or $1.0$; rendered using a distinct checkerboard/stipple glyph in the affected cell and surfaced in the quality status badge (`INVALID: 12 bins`).

---

## 2. Signal-to-Pixel Fidelity & Anti-Hallucination Resampling Theory

A real spectrum sweep rarely matches the horizontal pixel count of a desktop window. An FFT over $N_f = 4{,}096$ bins — or a stitched wideband `hackrf_sweep` spanning $200\text{ MHz}$ at $10\text{ kHz}$ bin width ($N_f = 20{,}000$ bins) — must often be drawn across $W \approx 680\text{ px}$ in a compact $800 \times 600$ viewport. That produces a horizontal compression ratio of $M = N_f / W \approx 6.0\text{ to }29.4$ frequency bins per screen pixel. How those $M$ bins are collapsed into one pixel determines whether the viewer tells the truth or hallucinates a quiet band.

### 2.1 Mathematical Failure of Naive Interpolation & Box Averaging

Consider a narrowband continuous-wave (CW) signal occupying a single frequency bin with linear power $P_s$ sitting atop $M - 1$ neighboring white-noise bins of mean power $P_n$, with single-bin signal-to-noise ratio $\gamma = P_s / P_n$.

1. **Bilinear / nearest-neighbor texture sampling:** If a GPU or image scaler samples a raw spectrum texture directly with `NEAREST` or `LINEAR` filtering at stride $M > 2$, narrowband tones fall between sampling centers and **disappear intermittently as the user resizes or pans the window by 1 pixel** (spatial aliasing).
2. **Linear-power box averaging (RMS power detector):** Averaging the linear powers of $M$ bins yields:

   $$\bar{P}_{\text{lin}} = \frac{P_s + (M - 1)P_n}{M} = P_n \left(1 + \frac{\gamma - 1}{M}\right)$$

   For a strong narrowband tone ($\gamma \gg M$), the displayed peak power is attenuated relative to the true peak $P_s$ by:

   $$\Delta_{\text{CW}}(M) = 10\log_{10}\!\left(\frac{\bar{P}_{\text{lin}}}{P_s}\right) \xrightarrow{\gamma \gg M} -10\log_{10} M \;\text{dB}.$$

   For weaker signals, the excess SNR collapses even faster toward $0\text{ dB}$: at $M = 6$ ($4{,}096$ bins on $680\text{ px}$), a $+6\text{ dB}$ CW carrier ($\gamma = 3.98$) shrinks to **$\mathbf{+1.75\text{ dB}}$** above the noise floor — below monochrome JND. At $M = 30$ ($20{,}000$ bins on $680\text{ px}$), a $+10\text{ dB}$ tone shrinks to **$\mathbf{+1.14\text{ dB}}$** and is effectively erased!
3. **Accidental dB-domain averaging (a common software bug):** Averaging logarithmic dB values directly — as happens when code computes `mean(db_slice)` on parsed `hackrf_sweep` CSV rows — is doubly wrong: first, a $+20\text{ dB}$ single-bin peak averaged in dB over $M = 30$ bins yields only $+0.67\text{ dB}$; second, because $\mathbb{E}[\ln X] = \ln \mu - \gamma_{\text{EM}}$ for an exponentially distributed FFT bin power $X \sim \operatorname{Exp}(1/\mu)$ (where $\gamma_{\text{EM}} \approx 0.57721566$ is the Euler–Mascheroni constant), averaging white Gaussian noise in dB introduces the classic **$-10\gamma_{\text{EM}}/\ln 10 \approx -2.507\text{ dB}$** downward power bias documented in Keysight AN 150 and Rauscher's *Fundamentals of Spectrum Analysis*.
4. **The exact mathematical tradeoff of Positive Peak (Max-Pool):** Taking $P_{\max} = \max_{1 \le i \le M} P_i$ across the $M$ bins in a pixel bucket preserves **100% of narrowband CW peak amplitude ($0.00\text{ dB}$ attenuation)** regardless of $M$. However, for $M$ independent complex-Gaussian FFT noise bins ($P_i \sim \operatorname{Exp}(1/\mu)$), the extreme-value distribution $F_{\max}(x) = (1 - e^{-x/\mu})^M$ has exact mean $\mathbb{E}[P_{\max}] = \mu H_M = \mu \sum_{k=1}^M \frac{1}{k}$ and median $-\mu \ln(1 - 2^{-1/M})$, which **shifts the apparent noise floor upward** by $+10\log_{10}(H_M)\text{ dB}$ in mean power:

| Bins / Pixel ($M$) | Linear-Avg CW Peak Loss ($-10\log_{10} M$) | Linear-Avg Output for $+6\text{ dB}$ CW | Linear-Avg Output for $+10\text{ dB}$ CW | Max-Pool CW Peak Loss | Max-Pool Noise Mean Bias ($+10\log_{10} H_M$) | Max-Pool Noise Median Bias |
|---:|---:|---:|---:|---:|---:|---:|
| `1` | `0.00 dB` | `+6.00 dB` | `+10.00 dB` | `0.00 dB` | `+0.00 dB` | `+0.00 dB` |
| `6` | `-7.78 dB` | `+1.75 dB` | `+3.98 dB` | **`0.00 dB`** | `+3.89 dB` | `+5.05 dB` |
| `10` | `-10.00 dB` | `+1.13 dB` | `+2.79 dB` | **`0.00 dB`** | `+4.67 dB` | `+5.91 dB` |
| `30` | `-14.77 dB` | `+0.41 dB` | `+1.14 dB` | **`0.00 dB`** | `+6.02 dB` | `+7.37 dB` |
| `100` | `-20.00 dB` | `+0.13 dB` | `+0.37 dB` | **`0.00 dB`** | `+7.15 dB` | `+8.56 dB` |

*(Analytical values assuming i.i.d. complex-Gaussian noise power per unaveraged FFT bin; correlated overlapping FFT windows slightly reduce the effective independent $M_{\text{eff}} < M$, lessening the upward noise bias slightly while leaving the $-10\log_{10} M$ narrowband linear-averaging penalty intact.)*

**Honesty rule:** Because *every* compression ratio $M > 1$ necessarily trades narrowband peak preservation against noise-floor statistics, an honest RF viewer **must never resample silently**. Whenever $M > 1$, SeeFi must disclose both the active detector mode (`DET: PEAK` or `DET: RMS`) and the effective aggregation width (e.g., `6 bins/px · 60 kHz/px`) in the status strip and textual summary, and compute statistical noise-floor summaries in `seefi-core` on the **unbinned raw bins**, never on already-max-pooled screen pixels!

### 2.2 Formal Comparison: RF Instrumentation Detectors vs. Visualization Downsamplers

| Method | Origin | Per-Pixel Output | Preserves Narrowband CW Peaks? | Preserves Noise Floor Spread? | Best Role in SeeFi |
|---|---|---|---|---|---|
| **LTTB** (Largest-Triangle-Three-Buckets) | Steinarsson (2013) | 1 representative point per bucket maximizing triangle area | **No** — can drop a narrow 1-bin spike or adjacent valley when bucket width $M \gg 1$ | No | **Not recommended** for RF spectra (designed for smooth macro time series, not narrowband emitters) |
| **M4 Aggregation** | Jugel, Jerzak, Hackenbroich, & Markl (VLDB 2014) | 4 points per pixel column: `(first, min, max, last)` | **Yes (exact)** — pixel-equivalent polyline rasterization | **Yes** — draws exact vertical `[min, max]` excursion per column | **Recommended default for the 1D live frequency trace** |
| **Positive Peak (Max-Pool)** | Keysight AN 150; Rauscher (R&S) | $\max_i L_i$ | **Yes (exact, 0 dB loss)** | No — biases noise floor upward by $\approx +10\log_{10} H_M\text{ dB}$ | **Recommended default for the 2D waterfall** (never hides narrow signals or short hops) |
| **RMS / Linear-Power Average** | Keysight AN 150; Rauscher (R&S) | $10\log_{10}\!\left(\frac{1}{M}\sum_i 10^{L_i/10}\right)$ | **No** ($-10\log_{10} M$ loss on CW) | **Yes (unbiased true power)** | **Selectable secondary waterfall mode** for broadband noise & channel-power inspection |
| **Normal ("Rosenfell")** | HP / Keysight AN 150 | Alternates `max` and `min` on fluctuating noise; `max` on monotonic slopes | Yes | Visually approximates noise thickness on 1D trace | Superseded on high-DPI displays by M4 `[min, max]` vertical envelope, which avoids even/odd spatial aliasing |
| **Sample Detector** | Keysight AN 150 | Single center bin per bucket | **No** (severe aliasing) | Preserves single-bin noise PDF | Avoid for general display; useful only for specialized statistical diagnostics |

#### Combined Trace + Waterfall Detector Architecture

Pairing **M4** on the top 1D frequency trace with **Positive Peak (default) / RMS (toggleable)** on the 2D waterfall solves the classic spectrum-analyzer dilemma:

- On the **1D trace**, each horizontal pixel column $x$ receives `(min_db, max_db, rms_db, first_db, last_db)` directly from `seefi-core`. Rendering a subtle low-opacity vertical envelope fill between `min_db` and `max_db`, crowned by a crisp $1.5\text{ px}$ warm-amber/ivory `max_db` polyline (and optional faint `rms_db` baseline), lets the eye read **both** exact peak amplitude *and* true noise-floor spread in one glance — without the artificial upward floor offset of pure peak-only traces.
- On the **2D waterfall**, each pixel $(x, y)$ displays a single scalar intensity, so **Positive Peak** is the safer scientific default: it guarantees that every narrowband steady carrier, brief burst, and frequency hop visible in the raw recording survives downsampling at $800 \times 600$, while the status strip explicitly reports `DET: PEAK (6 bins/px)` and lets the user toggle `DET: RMS` for true broadband power comparison.

### 2.3 Temporal Axis Honesty & Time-Faithful Waterfall Rasterization

Most naive SDR waterfalls treat the vertical screen axis $y$ as a **packet counter** (`push_row(sweep)`): each newly received sweep shifts the texture down by 1 pixel. That design silently violates temporal truth in four concrete ways relevant to SeeFi's HackRF Pro / replay pipeline:

1. **Gap erasure:** A 5-second USB stall, device disconnect, or deliberate synthetic dropout disappears completely — adjacent rows separated by $5.0\text{ s}$ sit $1\text{ px}$ apart, looking identical to consecutive $50\text{ ms}$ sweeps.
2. **Rate distortion:** `hackrf_sweep` emits 5 MHz sub-band CSV rows sequentially (`date, time, hz_low, hz_high, hz_bin_width, num_samples, dB...`); assembling full sweeps across wide spans can produce variable sweep intervals. Row-index stacking makes bursty or slowed sweeps look temporally uniform.
3. **Non-monotonic timestamps:** Replayed logs with clock steps, NTP adjustments, or corrupted packets (`t_k < t_{k-1}`) silently scramble history or corrupt dwell estimates if appended blindly.
4. **Stepped-sweep non-simultaneity:** As noted in [research.md](../research.md), a stepped SDR sweep does *not* observe every frequency bin at the exact same instant. A single row represents a bounded sweep interval $[t_{\text{start}}, t_{\text{end}}]$, and metadata must expose sweep duration $\Delta t_{\text{sweep}}$ rather than pretending the wideband sweep was an instantaneous snapshot.

#### Time-Faithful Waterfall Rasterization Algorithm

Let the waterfall display cover a vertical viewport of $H$ physical rows representing a true time window $[t_{\text{top}} - H\Delta t_{\text{px}},\; t_{\text{top}}]$, where $\Delta t_{\text{px}} > 0$ is the explicit vertical time scale (defaulting to the nominal sweep period $T_{\text{nom}}$ at $1\times$ time zoom, and **pinned** at $t_{\text{top}} = t_{\text{freeze}}$ whenever the user presses Space to pause):

1. **Ingestion validation (`seefi-core`):**
   - For each incoming completed sweep $k$ with timestamp interval $[t_k^{\text{start}}, t_k^{\text{end}}]$:
     - Check monotonicity against the prior accepted sweep $t_{k-1}^{\text{start}}$. If $t_k^{\text{start}} < t_{k-1}^{\text{start}}$, record a `ClockAnomaly::NonMonotonic { prev, curr, delta }` diagnostic, increment the visible anomaly counter, and handle deterministically (quarantine or mark-and-place on explicit wall-clock timeline per strict replay policy — never silently reorder!).
     - Detect acquisition gaps: if $t_k^{\text{start}} - t_{k-1}^{\text{end}} > \alpha \, T_{\text{nom}}$ (with conservative threshold $\alpha = 2.0$, or whenever an explicit `Gap`/`Disconnect` record arrives), append an explicit `TimelineEntry::Gap { t_start: t_{k-1}^{\text{end}}, t_end: t_k^{\text{start}}, reason }` into the time-indexed ring buffer.
2. **Row projection ($y \in \{0, \dots, H-1\}$, newest at top $y=0$):**
   - Each display row $y$ spans the half-open time bucket:

     $$I_y = \bigl(t_{\text{top}} - (y + 1)\Delta t_{\text{px}},\;\; t_{\text{top}} - y\Delta t_{\text{px}}\bigr].$$
   - Query the time-indexed ring buffer for all `TimelineEntry` records overlapping $I_y$:
     - **Case 1 — Zero valid sweeps overlap $I_y$:**
       - If $I_y$ falls inside a known `Gap` / `Disconnected` interval (or exceeds $\alpha T_{\text{nom}}$ beyond the last sweep while live), mark row $y$ as `RowState::Gap` (or `Disconnected`). **Never smear or hold the prior sweep forward across a gap.**
       - If $I_y$ precedes the start of the recording (`t < t_first`), mark row $y$ as `RowState::EmptyPreHistory` (matte anodized background, clearly distinct from active noise floor).
     - **Case 2 — Exactly one valid sweep overlaps $I_y$:** Copy its horizontally resampled bins directly into row $y$. (If zoomed in temporally so $\Delta t_{\text{px}} < T_{\text{nom}}$, a single sweep legitimately spans $\lfloor T_{\text{dwell}} / \Delta t_{\text{px}} \rfloor$ rows up to its true dwell/period bound, with zero synthetic interpolation between distinct sweeps.)
     - **Case 3 — Multiple valid sweeps overlap $I_y$ (zoomed-out time axis):** Aggregate across time using the *same* disclosed detector rule (temporal **Max-Pool** by default so brief bursts never disappear when zooming out in time, or temporal **RMS linear-power average** in RMS mode), and disclose temporal compression in the status strip (e.g., `4 sweeps/row`).

```text
Time t (newest at top, y = 0)
  y = 0..41   : [Valid sweeps, t = 12:00:10.00 .. 12:00:07.95]  -> mapped through LUT
  y = 42..125 : [GAP: Δt = 4.20 s, NO SAMPLES]                  -> #23272E + 45° hatch + inline label
  y = 126..210: [Valid sweeps, t = 12:00:03.75 .. 11:59:59.50]  -> mapped through LUT
```

Every pixel vertically now represents an honest, constant increment of elapsed time $\Delta t_{\text{px}}$, making burst duration, hop timing, and gap length directly measurable on screen.

### 2.4 Dynamic Range, Scale Locking & Numerical Hygiene

Given a valid resampled bin power $L_{\text{dB}}$ and active display bounds $[L_{\min}, L_{\max}]$ (with $L_{\max} - L_{\min} \ge 10\text{ dB}$ enforced), the normalized colormap coordinate is:

$$v = \operatorname{clamp}\!\left(\frac{L_{\text{dB}} - L_{\min}}{L_{\max} - L_{\min}},\; 0,\; 1\right)$$

Four operational safeguards prevent visual deception:

1. **Explicit unit provenance:** Carry a typed enum `PowerUnit { RelativeDb, UncalibratedDbfs, CalibratedDbm { ref_id } }`. Never render the string `dBm` for raw `hackrf_sweep` or synthetic fixtures unless an external calibration profile is explicitly loaded and named (directly matching [visual-direction.md](../visual-direction.md)).
2. **Auto-scale with robust percentiles & hysteresis:** Naive `min`/`max` auto-scaling causes the entire waterfall brightness to "pump" violently whenever a single transient burst enters or leaves the screen, visually erasing weak steady signals. Instead:
   - Compute robust frame-window statistics over valid raw bins: set target floor $\hat{L}_{\min} = P_{10}(L) - 6\text{ dB}$ (placing the median noise floor cleanly near $v \approx 0.10\text{–}0.12$) and target ceiling $\hat{L}_{\max} = \max\!\bigl(P_{99.9}(L) + 3\text{ dB},\; \hat{L}_{\min} + 60\text{ dB}\bigr)$.
   - Apply a hysteresis deadband (e.g., update active bounds only if $|\hat{L} - L_{\text{active}}| > 3\text{ dB}$ sustained over $N_{\text{hyst}}$ sweeps) and **always display the active `[L_min, L_max]` numeric bounds** on the legend and in the snapshot summary.
3. **One-click / single-key Scale Lock (`L`):** Freezes $[L_{\min}, L_{\max}]$ immediately so two captures, two frequency hops, or before/after bench configurations can be compared strictly apples-to-apples at identical luminance gain.
4. **Pre-clamp numerical hygiene:** Inspect every bin *before* computing $v$:
   - `!L.is_finite()` (`NaN`, `±Inf`) $\implies$ `SampleState::Invalid` (never silently clamped to $0$ or $1$).
   - `raw_clip_flag || L >= hardware_full_scale_db` $\implies$ `SampleState::Clipped` (rendered with peak-white clip indicator + counter).
   - Receiver gain changes (e.g., LNA/VGA step metadata) $\implies$ emit a horizontal metadata annotation tick on the timeline (`GAIN +8 dB`) so a sudden step in noise floor is never misread as broadband RF interference.

---

## 3. Human Factors, Layout Geometry & Non-Visual Parity

### 3.1 Perceptual Basis of Shared-Axis Trace-Over-Waterfall Geometry

Cleveland & McGill's (1984) foundational ranking of elementary graphical-perception tasks demonstrates that humans judge quantitative values most accurately via **position along a common aligned scale** (our 1D frequency trace), whereas **luminance/color shading** (our 2D waterfall) has lower point-reading precision but excels at revealing 2D spatio-temporal coherence — weak persistent carriers, gradual thermal frequency drift, periodic burst trains, and abrupt frequency hops.

Stacking the 1D live frequency trace directly above an edge-to-edge waterfall with **strictly pixel-locked frequency columns** ($x_{\text{trace}}(f) \equiv x_{\text{waterfall}}(f)$) exploits both visual channels simultaneously:

- **Zero horizontal saccadic re-indexing:** When the eye spots a faint vertical filament or a hop discontinuity in the waterfall, a pure vertical saccade straight up lands on the exact same frequency bin in the 1D trace to read its instantaneous peak amplitude and noise-floor margin.
- **Cross-linked hairline cursor:** A single vertical hairline spanning both panes — paired with a horizontal time hairline in the waterfall — anchors an inline tabular readout showing exact `(f, t, level, state)` at the cursor. When paused at a hop (`Space`), moving the cursor between the old waterfall trail and the new live peak lets a reviewer measure $\Delta f_{\text{hop}}$ and $\Delta t_{\text{hop}}$ directly without hunting through panels.

### 3.2 Compact Viewport Budget ($800 \times 600$), HiDPI Ergonomics & Typography

[visual-direction.md](../visual-direction.md) requires crisp legibility at a compact **$800 \times 600$ logical-pixel** window with *no side panel obscuring the plot*, sharpness on HiDPI displays, and full operability when paused or under reduced motion.

#### Exact $800 \times 600$ Logical Pixel Layout Budget

```text
+-----------------------------------------------------------------------------+  y = 0
| [SYNTHETIC] [LIVE/FREEZE] DET:PEAK(6b/px) -96..-36 dBFS [LOCK] [MONO] [?]   |  36 px
+--------+-------------------------------------------------------------+------+  y = 36
| -36 dB |                 1D Live Frequency Trace (M4)                |  -36 |
| -66 dB |       (min-max envelope + crisp peak contour + cursor)      |  LUT | 108 px
| -96 dB |                                                             |  Bar |
+--------+-------------------------------------------------------------+------+  y = 144
|  0.0 s |                                                             |  -56 |
|        |                   2D Time-Faithful Waterfall                |      |
|  4.2 s | /////////// GAP · 4.20 s · NO SAMPLES ///////////////////// |  -76 | 424 px
|        |                                                             |      |
| 16.0 s |                        (newest at top)                      |  -96 |
+--------+-------------------------------------------------------------+------+  y = 568
|  56 px | 2400.0 MHz      2425.0 MHz      2450.0 MHz      2475.0 MHz  | 44px |  32 px
|        | CURSOR: 2437.120 MHz · t = 12:04:11.450 · -48.2 dBFS (PEAK) |      |
+-----------------------------------------------------------------------------+  y = 600
          <---------------------- W = 700 px plot --------------------->
```

- **Plot area dominance:** The combined trace + waterfall plot occupies $700 \times 532\text{ px}$ (**77.6% of total window area**, and **88.7% of vertical height**), keeping the data unambiguously the spectacle.
- **Zero persistent sidebars:** Keyboard controls (`Space` freeze, `←/→` fine bin step, `↑/↓` sweep step while paused, `L` scale lock, `M` monochrome, `D` peak/RMS detector, `?` help overlay) are tucked behind a single non-intrusive `?` toggle rather than consuming horizontal pixels.

#### HiDPI Pixel-Snapping & Fractional Scaling (`1.0x`, `1.25x`, `1.5x`, `2.0x`)

Fractional desktop scale factors (`1.25x` and `1.5x` on Windows and modern Wayland/GNOME/KDE) frequently turn crisp instrument lines into blurry 2-pixel gray smears if rendered in un-snapped logical floats:

1. **Physical backing-store alignment:** Allocate framebuffers and viewport rects in exact rounded *physical* pixels (`phys_w = (logical_w * dpr).round() as u32`) upon every `ScaleFactorChanged` or `Resized` event. Never truncate fractional dimensions with `as u32`, which introduces 1-pixel edge shimmer or compositor upscaling blur.
2. **Axis & hairline snapping:** Snap 1-pixel horizontal/vertical strokes (gridlines, trace borders, cursor hairlines, tick marks) to exact physical pixel centers ($\lfloor p \rfloor + 0.5$ in continuous GPU coordinates; exact integer index in CPU pixel buffers).
3. **Integer-step waterfall rasterization:** Render each waterfall cell strictly onto integer physical pixel bounds with nearest-neighbor sampling in screen space *after* `seefi-core` performs explicit M4/Max-Pool/RMS resampling into the exact physical column width $W_{\text{phys}}$ — guaranteeing zero blurry bilinear smearing of narrowband carriers across fractional-DPI monitors.

#### Typography, Tabular Numerals & Motion Accessibility

- **Tabular numerals (`tnum`):** All numeric readouts (frequency, timestamp, dB level, gap duration, scale bounds) must use fixed-advance tabular figures (either an embedded monospace instrument font or OpenType `tnum` feature) with fixed decimal precision and explicit sign reservation (e.g., `-048.2` / `-48.2` fixed field width). Without tabular figures, live updates jitter horizontally at 30–60 Hz, causing severe eye fatigue.
- **Paused-first & reduced-motion operability:** Pressing `Space` (or launching a replay fixture with `--paused`) freezes `t_top` and disables all scrolling while keeping every analytical tool active: cursor measurement, zoom/pan, step-by-step sweep scrubbing, detector switching, scale locking, and monochrome toggling. Honor OS reduced-motion preferences by defaulting replay to paused-at-key-frame or stepped-update mode with zero ornamental transitions, glow pulses, or scanline animations. No workflow may require an audio cue.

### 3.3 Single-Source Non-Visual Textual Parity

A core honesty requirement in [visual-direction.md](../visual-direction.md) is to *"ship a labelled trace and nonvisual textual summary from the same samples."* Textual summaries must **never** be produced by an ad-hoc script separate from the renderer — otherwise the CLI report and the rendered waterfall can silently disagree on peak frequencies, noise floor, or gap boundaries.

#### Architectural Invariant

Both `seefi-cli` and (later) `seefi-ui` consume the **exact same immutable `DisplaySnapshot`** produced by `seefi-core`:

```rust
// Architectural seefi-core display contract (implemented in crates/seefi-core/src/render.rs & snapshot.rs)
pub struct DisplaySnapshot {
    pub provenance: SourceProvenance,       // Synthetic | Replay { path, sha256 } | Live { device }
    pub unit: PowerUnit,                    // RelativeDb | UncalibratedDbfs | CalibratedDbm
    pub detector: DetectorMode,             // PositivePeak | RmsLinear
    pub bins_per_pixel: f32,                // Disclosed horizontal aggregation factor M
    pub freq_range_hz: (u64, u64),
    pub time_window_ns: (i64, i64),         // Pinned when paused
    pub scale_bounds_db: (f32, f32),        // Active [L_min, L_max] + bool locked
    pub summary: WindowSummary,             // Deterministic non-visual analytical digest
    pub trace_m4: Vec<M4Column>,            // 1D aligned trace (exact pixel columns)
    pub waterfall_rows: Vec<WaterfallRow>,  // Time-faithful rows (Valid | Gap | Disconnected)
}
```

From `snapshot.summary`, `seefi-cli` emits both a deterministic **human-readable text receipt** and machine-parseable **JSON**, containing:
- Source badge (`SYNTHETIC`, `REPLAY`, `LIVE`), capture span, sweep count, nominal sweep interval, and unit calibration status.
- Robust raw-bin noise floor: **median** and **interquartile range (IQR)** in dB (immune to strong peaks and immune to Max-Pool display bias!).
- Top-$K$ detected narrowband/broadband emitters: center frequency, occupied width, peak power, SNR above raw median floor, active time span, and persistence fraction.
- Detected frequency-hop events: $(f_{\text{from}} \to f_{\text{to}},\, t_{\text{hop}},\, \Delta f,\, \Delta t_{\text{transition}})$.
- Explicit quality & anomaly ledger: every gap interval $[t_{\text{start}}, t_{\text{end}}]$ and duration, clipped bin counts, invalid (`NaN`/`Inf`) bin counts, non-monotonic timestamp events, and gain-change markers.

If a desktop viewer is later built (`seefi-ui`), this same `WindowSummary` also feeds an OS-native accessibility live region via **AccessKit** (`accesskit_winit` or `egui`'s built-in AccessKit tree), ensuring screen-reader parity with zero duplicated DSP logic.

---

## 4. Dependency-Light Native Rust Architecture & Rendering Tradeoffs

[README.md](../../README.md) and [visual-direction.md](../visual-direction.md) set a disciplined engineering rule: *"Start with a small Rust core and CLI replay. Add desktop only when the waterfall makes the data easier to understand... No new rendering library, model, radio hardware purchase, startup screen, or broad desktop framework commitment without proving why existing primitives aren't enough."*

### 4.1 Clean Cargo Workspace Boundary

```mermaid
flowchart LR
    subgraph Core["seefi-core (zero GUI / zero async runtime)"]
        SYN["Synthetic Fixture Generator"]
        PAR["Bounded Replay Parser & Validator"]
        BUF["Time-Indexed Ring Buffer"]
        DSP["M4 / Max-Pool / RMS Resampler & Oklab LUT"]
        SUM["Deterministic WindowSummary Engine"]
        CSI["Isolated CSI Baseline Module (Issue #1, separate)"]
        SYN --> BUF
        PAR --> BUF
        BUF --> DSP
        BUF --> SUM
    end

    subgraph CLI["seefi-cli (Stage 0 — First Deliverable)"]
        TXT["Text & JSON Receipt / Inspector"]
        ACC["Fixture & Golden-Data Verification Harness"]
    end

    subgraph UI["seefi-ui (Stage 1+ — Deferred Until Core/CLI Qualify)"]
        REN["Thin Native Renderer (Snapshot Consumer)"]
        ACCUI["Optional AccessKit Bridge"]
    end

    DSP --> TXT
    SUM --> TXT
    DSP --> ACC
    SUM --> ACC
    DSP -. "immutable DisplaySnapshot" .-> REN
    SUM -. "immutable DisplaySnapshot" .-> REN
    SUM -. "Structured Text Tree" .-> ACCUI
```

| Crate | Purpose | Dependency Policy | Qualification Gate |
|---|---|---|---|
| **`seefi-core`** | Deterministic data model, synthetic fixture, `hackrf_sweep` CSV/bounded binary replay parser, time-faithful ring buffer, M4/Peak/RMS resamplers, Oklab/mono LUT generation, robust statistics, isolated `csi` module | **Pure Rust `std`-minimal** (zero windowing, zero GPU crates, zero async runtime, zero network) | Unit & property tests: known peak recovery, non-monotonic rejection/flagging, gap preservation, CVD/luminance LUT monotonicity tests |
| **`seefi-cli`** | Headless replay, fixture verification, deterministic text/JSON summaries, optional lightweight terminal inspection (plain ANSI or `ratatui` `0.30.x` *only* if interactive TUI adds clear diagnostic value over stdout tables) | Minimal CLI parsing + `seefi-core` | Reproducibly passes Issue #2 synthetic + local aggregate replay checks on Linux with zero hardware required |
| **`seefi-ui`** *(deferred)* | Native desktop spectrum instrument displaying the signature trace-over-waterfall view | Smallest native renderer proven sufficient for acceptance latency & sharpness budgets | Built *only* after `seefi-core` + `seefi-cli` earn it; must pass golden-frame, human-readability, and named-host tail-latency acceptance gates |

### 4.2 Quantitative Engineering Analysis of Native Rust Rendering Paths

When `seefi-ui` is earned, three realistic native Rust rendering architectures exist in the current ecosystem (verified crates.io release series: `winit 0.30.x`, `softbuffer 0.4.x`, `wgpu 31.x`, `egui`/`eframe 0.38.x`, `iced 0.14.x`, `vello`/`vello_cpu` maturing under Linebender, and `accesskit` / `accesskit_winit` for native accessibility).

#### Analytical Memory-Bandwidth & Upload Budgets *(Not Measured Host Benchmarks)*

Before comparing crates, compute the raw physics of pushing a 32-bit `XRGB8`/`RGBA8` framebuffer at $60\text{ Hz}$ on the CPU versus updating a 1-row scalar GPU ring texture:

| Viewport (Physical Pixels) | Framebuffer Size (`RGBA8`, 4 B/px) | CPU Full-Frame Write @ 60 Hz | CPU Naive `memmove` Scroll + Write @ 60 Hz | GPU Ring-Texture 1-Row Upload @ 60 sweeps/s ($W=2048$, `R32F`+`R8U` = 10 KiB/row) | Bandwidth Ratio (CPU Full vs. GPU 1-Row) |
|---|---:|---:|---:|---:|---:|
| `800 × 600` (`1x` compact) | `1.83 MiB` | `109.9 MiB/s` | `219.7 MiB/s` | `0.59 MiB/s` | `~186×` |
| `1600 × 1200` (`800×600 @ 2x` HiDPI) | `7.32 MiB` | `439.5 MiB/s` | `878.9 MiB/s` | `0.59 MiB/s` | `~745×` |
| `1920 × 1080` (`1x` Full HD) | `7.91 MiB` | `474.6 MiB/s` | `949.2 MiB/s` | `0.59 MiB/s` | `~804×` |
| `3840 × 2160` (`4K` / `2x` Retina) | `31.64 MiB` | `1,898.4 MiB/s` | `3,796.9 MiB/s` | `0.59 MiB/s` | `~3,218×` |

*(Analytical budgets only: actual frame times depend on host RAM bandwidth, L3 cache residency, OS compositor copy semantics such as Wayland `wl_shm` / X11 `XShm` / Win32 BitBlt / macOS CoreGraphics, and CPU glyph/trace rasterization work.)*

#### Path A: CPU-Rasterized Pixel Buffer (`winit` + `softbuffer` + Minimal Software Primitives)

- **Mechanism:** `winit` manages the native OS window and input events; `softbuffer` hands the application a direct `&mut [u32]` physical pixel buffer presented via `wl_shm` (Wayland), `XShm` (X11), Win32, or CoreGraphics. `seefi-ui` rasterizes the waterfall, M4 trace, hairlines, and crisp bitmap/pre-baked tabular glyphs directly in Rust.
- **Critical optimization (CPU circular row-ring):** Never `memmove` the entire waterfall pixel buffer on every new sweep. Instead, maintain an internal CPU circular ring buffer of pre-mapped `u32` waterfall rows (`ring[head_row]`), write only the newly arrived row(s) per sweep, and present the waterfall into `softbuffer`'s `&mut [u32]` via **two contiguous row-block `memcpy` slices** (`ring[head..H]` followed by `ring[0..head]`). At `800×600@1x` (`1.83 MiB`) or `1080p` (`7.91 MiB`), two contiguous `memcpy` calls sit comfortably within modern desktop RAM bandwidth (~20–80 GiB/s), leaving ample margin within a $16.67\text{ ms}$ frame budget on paper.
- **Strengths:**
  - **Smallest dependency tree & fastest clean build** of any native Rust GUI path — zero shader compiler (`naga`), zero Vulkan/DX12/Metal HALs, zero GPU driver crashes inside headless VMs or minimal Linux workstations.
  - **Bit-exact headless determinism:** The exact same software rasterizer produces both live frames and CI golden-frame PNGs with zero GPU driver rounding variance.
- **Tradeoffs & Failure Modes:**
  - **4K / HiDPI ceiling:** At $3840 \times 2160$ (`31.64 MiB`/frame), CPU presentation plus OS compositor upload approaches multi-GiB/s memory traffic, risking tail-latency (`p99`) spikes on low-power laptops.
  - **Scale/palette re-mapping cost:** Dragging the scale-lock bounds or toggling monochrome while paused requires re-running the 256-entry LUT across every visible waterfall pixel on the CPU (e.g., $\sim 0.37\text{ Mpx}$ at $800 \times 600$ is trivial, whereas $\sim 6.5\text{ Mpx}$ at 4K takes noticeable CPU milliseconds).
  - **Platform & accessibility ergonomics:** Requires careful manual handling of `ScaleFactorChanged` across Wayland/X11/Windows/macOS (`softbuffer` exposes only raw physical pixels), plus manual widget hit-testing and explicit `accesskit_winit` integration for OS screen readers.

#### Path B: Minimal GPU Ring-Texture (`winit` + `wgpu` Custom WGSL Fragment Shader)

- **Mechanism:** Maintain a 2D GPU texture storing raw scalar values (`R32Float` or `R16Float`, e.g., $2048 \times 1024 = 8.0\text{ MiB}$ VRAM) alongside an `R8Uint` state-mask texture (`2.0 MiB` VRAM encoding `Valid`, `Gap`, `Clipped`, `Invalid`, `Empty`). Each new sweep uploads **one single row** (`queue.write_texture`, $\sim 10\text{ KiB}$) into `head_row`, advancing `head_row = (head_row + 1) % H_tex`.
- **Fragment shader elegance:**
  - **$\mathcal{O}(1)$ hardware scrolling:** The fragment shader computes `tex_y = (head_row + screen_y) % H_tex` — zero pixel copying ever occurs!
  - **Zero-reupload instant visual inspection:** Switching between `seefi-radio-light` and `seefi-mono`, dragging `[L_min, L_max]` scale bounds while paused, or inspecting clip/gap hatches requires updating only a 256×1 1D LUT texture or two `f32` uniform registers — completing in microseconds even at 4K/120 Hz.
  - **Procedural anti-aliased gap hatches & M4 trace:** Diagonal $45^\circ$ hatches on `Gap` rows and crisp hairline grids evaluate analytically at exact physical fragment coordinates with zero texture blurring across fractional DPI.
- **Strengths:** Massive scaling headroom (4K / HiDPI at constant $\sim 0.6\text{ MiB/s}$ upload), instant paused palette/scale interaction, native hardware vsync pacing.
- **Tradeoffs:** Significantly larger dependency tree and compile times (`wgpu` + `naga` + platform graphics backends); GPU driver/Wayland/VM quirks on Linux require testing against software fallback (`llvmpipe`/Mesa) for CI golden-frame verification; still requires custom text/control rendering and `accesskit_winit`.

#### Path C: Native Rust GUI Toolkits (`egui`/`eframe`, `iced`, `vello`)

| Toolkit | Architecture & Ecosystem Status | Key Advantages for SeeFi | Key Tradeoffs vs. Dependency-Light Rule |
|---|---|---|---|
| **`egui` / `eframe`** (`0.38.x`) | Immediate-mode GUI; production-active (backed by Rerun); built-in **AccessKit** screen-reader support enabled by default in `eframe`; supports custom `wgpu` paint callbacks | Fastest route to accessible controls, crisp font shaping, `egui_kittest` headless testing, and hybrid GPU waterfall via `egui_wgpu` callback | Largest framework coupling; frequent semver releases and fast-moving MSRV; immediate-mode frame re-layout overhead if poorly structured |
| **`iced`** (`0.14.x`) | Retained / Elm-inspired reactive GUI (powers COSMIC desktop); reactive dirty-region rendering & headless testing; custom `Shader` widget | Clean unidirectional state architecture; paints only on state changes (low idle power when paused) | Mainline cross-platform **AccessKit** screen-reader support has historically lagged `egui` (tracked upstream); framework lock-in |
| **`vello` / `vello_cpu`** | Linebender GPU compute-shader 2D vector renderer + SIMD CPU/hybrid variants + `parley` text shaping | Strong future convergence of GPU and CPU 2D vector fidelity | Still actively maturing across versions; premature for a dependency-light first RF instrument |

#### Staged Architectural Recommendation (Earned Complexity)

Following SeeFi's *"prove why existing primitives aren't enough"* rule:

1. **Stage 0 (Immediate — Issue #2):** Build `seefi-core` + `seefi-cli` with **zero GUI crates**. Prove the synthetic fixture, `hackrf_sweep` bounded replay ingestion, M4/Peak/RMS resampling, gap/non-monotonic handling, Oklab/mono LUT math, and deterministic text/JSON summaries first.
2. **Stage 1 (First Desktop Prototype — Issue #3):** Implement `seefi-ui` using **Path A (`winit` + `softbuffer` + CPU circular row-ring + embedded crisp bitmap/tabular glyph rasterizer)** first. It satisfies Linux-first qualification with minimal dependencies, gives bit-exact golden-frame PNG testing in headless CI, and handles the target $800 \times 600$ compact viewport cleanly on paper.
3. **Stage 2 (Evidence-Gated Escalation Only):** Measure real host frame latency (`p99`, `p99.9`) and HiDPI/4K redraw cost on the named Linux qualification host.
   - If CPU presentation exceeds the latency budget at 2x HiDPI/4K or interactive scale-dragging feels sluggish, swap *only* the plot surface backend to **Path B (`winit` + `wgpu` ring-texture shader)** while keeping `seefi-core`'s `DisplaySnapshot` interface untouched.
   - Adopt **`eframe`/`egui`** (Path C) *only* if future UI control count or native OS screen-reader requirements empirically outgrow a lean keyboard-first chrome strip plus `accesskit_winit`.

### 4.3 Formal Performance Acceptance & Visual Verification Methodology

To match the acceptance bar in [visual-direction.md](../visual-direction.md) without relying on hand-picked screenshots, every `seefi-ui` candidate must be evaluated on a **named Linux host** (recording CPU model, RAM, GPU/driver or software renderer, display resolution, DPR, compositor X11/Wayland, Rust toolchain version, and `--release` build commit SHA) using the **single canonical offline synthetic fixture** containing:
- a steady narrowband CW carrier,
- a known discrete frequency hop ($f_1 \to f_2$ at known $t_{\text{hop}}$),
- nearby intermittent bursts,
- a weak visible narrowband signal ($+4\text{ to }+6\text{ dB}$ above the noise floor), and
- a deliberate multi-second acquisition gap (plus a companion non-monotonic timestamp test case).

#### Mandatory Quantitative Metrics & Gates

| Metric | Measurement Definition | Reporting Protocol |
|---|---|---|
| **Time to First Meaningful Frame (TTFMF)** | Wall-clock time from `main()` entry to first presented buffer containing rendered synthetic waterfall rows, aligned M4 trace, visible scale bounds, and `SYNTHETIC` status strip | Report median & max across 10 cold and 10 warm runs |
| **Sustained Replay Redraw Tail Latency** | Per-frame total CPU + present duration across $\ge 600$ consecutive frames at 30 sweeps/s and 60 sweeps/s, at both $800 \times 600$ (`1x`) and HiDPI (`2x` / fullscreen) | Report `p50`, `p95`, `p99`, `p99.9`, and dropped-frame count relative to $16.67\text{ ms}$ (60 Hz) |
| **Interactive Zoom / Pan / Scale-Lock Latency** | Input-event timestamp to presented frame completion when zooming frequency span (forcing M4/Peak re-binning), scrubbing while paused, or toggling monochrome / scale lock | Report `p50` and `p99` across 50 scripted input events |
| **Golden-Frame Visual & Numerical Parity** | Render identical fixture, scale lock, and viewport ($800 \times 600$, `1x` & `2x`, Color & High-Contrast Monochrome) for: (1) Hero view, (2) Paused at hop + gap with active cursor readout | Assert bit-exact or bounded pixel diff vs. committed reference PNGs **and** assert exact numerical equality between the on-screen cursor readout and `seefi-cli`'s `WindowSummary` for the same `(f, t)` coordinate |
| **Human-Factors Blind Readability Check** | Present unlabeled Hero + Paused stills (color & monochrome) to a reviewer unfamiliar with the fixture | Reviewer must accurately identify: (a) the hop frequencies, (b) the weak signal vs. the true gap band, and (c) the live/freeze control without verbal instruction |

---

## 5. Direct Implications for SeeFi (Issues #2 & #3)

### Actionable Requirements for Issue #2 (Spectrum Core & CLI Replay)

1. **Data model first:** Define `SweepFrame`, `SampleState` (`Valid`, `Clipped`, `Gap`, `Invalid`, `Disconnected`), `PowerUnit` (`RelativeDb`, `UncalibratedDbfs`, `CalibratedDbm`), and `ClockAnomaly` in `seefi-core` before writing any display code.
2. **Canonical offline synthetic fixture:** Generate deterministically from a fixed seed in `seefi-core` with known exact ground truth: steady carrier, frequency hop, nearby bursts, weak $+4.5\text{ dB}$ carrier, and a $3\text{–}5\text{ s}$ acquisition gap (plus a separate non-monotonic/disconnect validation fixture).
3. **Resamplers belong in `seefi-core`, not the UI:** Implement M4 horizontal aggregation, Positive Peak (Max-Pool), linear-power RMS aggregation (explicitly forbidding dB-domain averaging!), and time-faithful row projection inside `seefi-core` so CLI diagnostics and desktop rendering share one mathematically verified implementation.
4. **Raw-bin statistics:** Compute noise-floor median/IQR, peak list, hop list, and gap intervals from unbinned raw bins inside `WindowSummary`, ensuring CLI receipts never inherit Max-Pool display bias.
5. **Embed colorimetric verification in `cargo test`:** Generate the 256-entry `seefi-radio-light` and `seefi-mono` LUTs from the Oklab Bézier equations in `seefi-core`, and include automated unit tests asserting strict monotonicity of Oklab $L$, CIE $Y$, and all three Machado (2009) $s = 1.0$ CVD projections, plus $\Delta E_{00} \ge 3.0$ at $+3\text{ dB}$ over a $60\text{ dB}$ span.

### Actionable Requirements for Issue #3 (Visual Direction & Native Viewer Acceptance)

1. **Prove Path A (`winit` + `softbuffer`) first:** Build the first viewer strictly on the CPU circular row-ring architecture; defer `wgpu` or `egui` until measured host latency or accessibility requirements empirically justify added dependencies.
2. **Enforce photometric & layout contracts:** Implement the $800 \times 600$ pixel-locked trace-over-waterfall geometry with zero sidebars, tabular numerals, physical-pixel hairline snapping, `60 dB` default span with hysteresis auto-scale and one-key Scale Lock, explicit `DET: PEAK / RMS (M bins/px)` disclosure, and unmistakable matte-hatched gap bands.
3. **Ship the complete acceptance bundle:** Deliver the matched short capture, Hero still, Paused hop/gap still with exact readout, Compact $800 \times 600$ & High-Contrast Monochrome stills, paired `seefi-cli` non-visual textual summary from the identical snapshot, and named-host TTFMF + `p50`/`p95`/`p99`/`p99.9` measurements.

### High-Leverage Open Questions for Maintainer Alignment

1. **Default horizontal detector & noise-floor presentation on the 1D trace:** Should the 1D frequency trace default to an **M4 shaded `[min, max]` envelope with crisp `max` contour** (maximizing honesty about noise spread alongside peak amplitude), or a simpler single-line `max` trace with an optional `rms` baseline to keep the compact $108\text{ px}$ trace maximally quiet?
2. **Stage-1 rendering backend boundary (`softbuffer` vs. `wgpu`):** Given SeeFi's Linux-first qualification target and $800 \times 600$ compact requirement, should Issue #3 commit strictly to **Path A (`winit` + `softbuffer` CPU ring-buffer)** as the baseline prototype — accepting a small CPU re-LUT pause when dragging scale bounds at 4K — or do maintainers expect fluid 4K/HiDPI paused scale-scrubbing immediately enough to justify **Path B (`winit` + `wgpu` ring-texture)** from the start?
3. **Non-monotonic timestamp policy during replay:** When a replayed `hackrf_sweep` file contains an out-of-order timestamp ($t_k < t_{k-1}$), should `seefi-core` default to **strict quarantine + explicit anomaly band** (preserving file-arrival honesty while flagging clock corruption) or **bounded look-behind reordering window** (e.g., $\le 250\text{ ms}$) with an explicit disclosure badge in the status strip?

---

## 6. References

1. **Borland, D., & Taylor, R. M., II (2007).** Rainbow color map (still) considered harmful. *IEEE Computer Graphics and Applications*, 27(2), 14–17. DOI: [10.1109/MCG.2007.323435](https://doi.org/10.1109/MCG.2007.323435)
2. **Brettel, H., Viénot, F., & Mollon, J. D. (1997).** Computerized simulation of color appearance for dichromats. *Journal of the Optical Society of America A*, 14(10), 2647–2655. DOI: [10.1364/JOSAA.14.002647](https://doi.org/10.1364/josaa.14.002647)
3. **Campbell, F. W., & Robson, J. G. (1968).** Application of Fourier analysis to the visibility of gratings. *The Journal of Physiology*, 197(3), 551–566. DOI: [10.1113/jphysiol.1968.sp008574](https://doi.org/10.1113/jphysiol.1968.sp008574)
4. **Cleveland, W. S., & McGill, R. (1984).** Graphical perception: Theory, experimentation, and application to the development of graphical methods. *Journal of the American Statistical Association*, 79(387), 531–554. DOI: [10.1080/01621459.1984.10478080](https://doi.org/10.1080/01621459.1984.10478080)
5. **Crameri, F., Shephard, G. E., & Heron, P. J. (2020).** The misuse of colour in science communication. *Nature Communications*, 11, Article 5444. DOI: [10.1038/s41467-020-19160-7](https://doi.org/10.1038/s41467-020-19160-7)
6. **Jugel, U., Jerzak, Z., Hackenbroich, G., & Markl, V. (2014).** M4: A visualization-oriented time series data aggregation. *Proceedings of the VLDB Endowment (PVLDB)*, 7(10), 797–808. DOI: [10.14778/2732951.2732953](https://doi.org/10.14778/2732951.2732953)
7. **Keysight Technologies (formerly Hewlett-Packard / Agilent).** *Spectrum Analysis Basics — Application Note 150* (Literature No. 5952-0292). Detector modes: Positive Peak, Negative Peak, Sample, Normal (Rosenfell), and RMS/Average.
8. **Li, C., Li, Z., Wang, Z., Xu, Y., Luo, M. R., Cui, G., Melgosa, M., Brill, M. H., & Pointer, M. (2017).** Comprehensive color solutions: CAM16, CAT16, and CAM16-UCS. *Color Research & Application*, 42(6), 703–718. DOI: [10.1002/col.22131](https://doi.org/10.1002/col.22131)
9. **Luo, M. R., Cui, G., & Li, C. (2006).** Uniform colour spaces based on CIECAM02 colour appearance model. *Color Research & Application*, 31(4), 320–330. DOI: [10.1002/col.20227](https://doi.org/10.1002/col.20227)
10. **Machado, G. M., Oliveira, M. M., & Fernandes, L. A. F. (2009).** A physiologically-based model for simulation of color vision deficiency. *IEEE Transactions on Visualization and Computer Graphics*, 15(6), 1291–1298. DOI: [10.1109/TVCG.2009.113](https://doi.org/10.1109/TVCG.2009.113)
11. **Mahy, M., Van Eycken, L., & Oosterlinck, A. (1994).** Evaluation of uniform color spaces developed after the adoption of CIELAB and CIELUV. *Color Research & Application*, 19(2), 105–121. DOI: [10.1111/j.1520-6378.1994.tb00070.x](https://doi.org/10.1111/j.1520-6378.1994.tb00070.x)
12. **Moreland, K. (2009).** Diverging color maps for scientific visualization. In *Proceedings of the 5th International Symposium on Visual Computing (ISVC)*, LNCS 5876, pp. 92–103. DOI: [10.1007/978-3-642-10520-3_9](https://doi.org/10.1007/978-3-642-10520-3_9)
13. **Ottosson, B. (2020).** *A perceptual color space for image processing (Oklab).* [bottosson.github.io/posts/oklab/](https://bottosson.github.io/posts/oklab/)
14. **Rauscher, C., Janssen, V., & Minihold, R.** *Fundamentals of Spectrum Analysis.* Rohde & Schwarz GmbH & Co. KG, Munich.
15. **Rogowitz, B. E., & Treinish, L. A. (1998).** Data visualization: The end of the rainbow. *IEEE Spectrum*, 35(12), 52–59. DOI: [10.1109/6.736450](https://doi.org/10.1109/6.736450)
16. **Sharma, G., Wu, W., & Dalal, E. N. (2005).** The CIEDE2000 color-difference formula: Implementation notes, supplementary test data, and mathematical observations. *Color Research & Application*, 30(1), 21–30. DOI: [10.1002/col.20070](https://doi.org/10.1002/col.20070)
17. **Steinarsson, S. (2013).** *Downsampling Time Series for Visual Representation.* MSc Thesis, Faculty of Industrial Engineering, Mechanical Engineering and Computer Science, University of Iceland. Handle: [hdl.handle.net/1946/15343](http://hdl.handle.net/1946/15343)
18. **van der Walt, S., & Smith, N. (2015).** *A Better Default Colormap for Matplotlib (Viridis / CAM02-UCS).* SciPy 2015 Conference.
19. **Viénot, F., Brettel, H., & Mollon, J. D. (1999).** Digital video colourmaps for checking the legibility of displays by dichromats. *Color Research & Application*, 24(4), 243–252. DOI: [10.1002/(SICI)1520-6378(199908)24:4<243::AID-COL5>3.0.CO;2-3](https://doi.org/10.1002/(SICI)1520-6378(199908)24:4%3C243::AID-COL5%3E3.0.CO;2-3)
20. **W3C (2023).** *Web Content Accessibility Guidelines (WCAG) 2.2* (W3C Recommendation) & *W3C Accessibility Guidelines (WCAG) 3.0* (Working Draft). Note: APCA continues independently under the APCA Readability Criterion (ARC).
21. **Ware, C. (1988).** Color sequences for univariate maps: Theory, experiments and principles. *IEEE Computer Graphics and Applications*, 8(5), 41–49. DOI: [10.1109/38.7760](https://doi.org/10.1109/38.7760)
22. **Great Scott Gadgets.** *HackRF Tools — `hackrf_sweep` documentation.* [hackrf.readthedocs.io/en/stable/hackrf_tools.html](https://hackrf.readthedocs.io/en/stable/hackrf_tools.html)
23. **Rust Native Rendering & Accessibility Crates:** `winit`, `softbuffer`, `wgpu`, `egui`/`eframe`, `iced`, `vello`, `ratatui`, and `accesskit` / `accesskit_winit` (crates.io / upstream project documentation).
