# Mathematical Foundations: Time-Frequency Analysis, Super-Resolution, Inverse Theory, and Random Matrices

> **Epistemic Status & Scope**
>
> - **Document class:** Pure and applied mathematical monograph supporting the SeeFi / Roomwave design ([README](../../README.md), [research notes](../research.md), [how Wi-Fi sensing works](../how-wifi-sensing-works.md), [visual direction](../visual-direction.md)).
> - **Claims made:** Established theorems, asymptotic laws, and algebraic breakdown conditions from harmonic analysis, array processing, compressed sensing, operator theory, and random matrix theory. Every theorem is stated with its exact hypotheses.
> - **Claims NOT made:** No SeeFi SDR capture, CSI measurement, hardware qualification, motion-detection result, or benchmark is reported here. Mathematical bounds establish *what cannot be recovered* and *where estimators fail*; passing a mathematical bound never substitutes for held-out empirical verification on real radios.

---

## 0. Conventions and Notation

Throughout this monograph, we adopt conventions consistent with RF baseband signal processing and with the multipath channel model $H(f) = \sum_k a_k e^{-j2\pi f\tau_k}$ in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md):

- **Imaginary unit:** $j = \sqrt{-1}$. Complex conjugation is $z^*$; Hermitian (conjugate) transpose is $\mathbf{A}^H$; Euclidean and Frobenius norms are $\|\cdot\|_2$ and $\|\cdot\|_F$.
- **Unitary angular-frequency Fourier transform:** For $x \in L^1(\mathbb{R}) \cap L^2(\mathbb{R})$, extended unitarily to $L^2(\mathbb{R})$,
  $$\hat{x}(\omega) = (\mathcal{F} x)(\omega) = \frac{1}{\sqrt{2\pi}} \int_{-\infty}^{\infty} x(t)\, e^{-j\omega t}\,dt, \qquad x(t) = \frac{1}{\sqrt{2\pi}} \int_{-\infty}^{\infty} \hat{x}(\omega)\, e^{j\omega t}\,d\omega,$$
  so Plancherel's identity holds without scaling factors: $\|\hat{x}\|_{L^2} = \|x\|_{L^2}$, and $\mathcal{F}[x'](\omega) = j\omega \hat{x}(\omega)$. Cyclic frequency is $f = \omega / (2\pi)$.
- **Inner product:** Linear in the first argument, conjugate-linear in the second: $\langle x, y \rangle = \int x(t) y^*(t)\,dt$ and $\langle \mathbf{u}, \mathbf{v} \rangle = \mathbf{v}^H \mathbf{u}$.
- **Complex circular Gaussian noise:** $\mathbf{n} \sim \mathcal{CN}(\mathbf{0}, \mathbf{R})$ denotes zero-mean proper complex Gaussian vectors with $\mathbb{E}[\mathbf{n}\mathbf{n}^H] = \mathbf{R}$ and $\mathbb{E}[\mathbf{n}\mathbf{n}^T] = \mathbf{0}$.

---

## 1. Harmonic Analysis and Fundamental Time-Frequency Tradeoffs

Every radio spectrum waterfall attempts to localize signal energy simultaneously in time $t$ and frequency $\omega$. Two theorems of harmonic analysis—the Heisenberg–Gabor uncertainty principle and the Balian–Low theorem—govern what any representation can achieve, and the structure of bilinear time-frequency distributions explains why superficially "sharper" waterfalls can fabricate phantom transmitters.

### 1.1 The Heisenberg–Gabor Uncertainty Principle

Let $x \in L^2(\mathbb{R})$ be a nonzero finite-energy baseband signal normalized to unit energy $\|x\|_{L^2} = 1$. Define its temporal and spectral centers of mass and variances by

$$\bar{t} = \int_{-\infty}^{\infty} t\,|x(t)|^2\,dt, \qquad \sigma_t^2 = \int_{-\infty}^{\infty} (t - \bar{t})^2 |x(t)|^2\,dt,$$

$$\bar{\omega} = \int_{-\infty}^{\infty} \omega\,|\hat{x}(\omega)|^2\,d\omega, \qquad \sigma_\omega^2 = \int_{-\infty}^{\infty} (\omega - \bar{\omega})^2 |\hat{x}(\omega)|^2\,d\omega.$$

**Theorem 1.1 (Heisenberg–Weyl–Gabor Uncertainty Principle; Gabor 1946; Gröchenig 2001).**
*For every unit-energy signal $x \in L^2(\mathbb{R})$,*

$$\sigma_t \,\sigma_\omega \ge \frac{1}{2} \qquad \left(\text{equivalently, } \sigma_t \,\sigma_f \ge \frac{1}{4\pi}\right).$$

*Equality holds **if and only if** $x$ is a shifted, modulated (zero-chirp) Gaussian Gabor atom:*

$$x(t) = \left(\frac{2\alpha}{\pi}\right)^{1/4} e^{-\alpha (t - \bar{t})^2 + j\bar{\omega}(t - \bar{t}) + j\phi_0}, \qquad \alpha > 0,\ \bar{t}, \bar{\omega}, \phi_0 \in \mathbb{R}.$$

**Proof sketch.** If $\sigma_t = \infty$ or $\sigma_\omega = \infty$, the bound holds trivially. Otherwise $t x \in L^2(\mathbb{R})$ and $\omega \hat{x} \in L^2(\mathbb{R})$ (so $x \in H^1(\mathbb{R})$, the first-order Sobolev space). By time-frequency shift covariance of $\sigma_t$ and $\sigma_\omega$, assume without loss of generality that $\bar{t} = 0$ and $\bar{\omega} = 0$. Since $x \in H^1(\mathbb{R})$ and $tx \in L^2(\mathbb{R})$, the product $t|x(t)|^2$ is absolutely continuous with integrable derivative, hence approaches finite limits as $t \to \pm\infty$; because $|x|^2 \in L^1(\mathbb{R})$, those limits must vanish. Integrating $\int |x(t)|^2\,dt = 1$ by parts gives

$$1 = \Bigl[t|x(t)|^2\Bigr]_{-\infty}^{\infty} - \int_{-\infty}^{\infty} t\,\frac{d}{dt}\bigl(x(t) x^*(t)\bigr)\,dt = -2\operatorname{Re} \int_{-\infty}^{\infty} t x^*(t) x'(t)\,dt = -2\operatorname{Re}\langle x', t x \rangle.$$

Applying the real-part inequality, Cauchy–Schwarz, and Plancherel's identity ($\|x'\|_{L^2} = \|\omega \hat{x}\|_{L^2} = \sigma_\omega$) yields

$$1 = \bigl|-2\operatorname{Re}\langle x', t x \rangle\bigr| \le 2\,\bigl|\langle x', t x \rangle\bigr| \le 2\,\|t x\|_{L^2}\,\|x'\|_{L^2} = 2\,\sigma_t\,\sigma_\omega.$$

Equality requires both inequalities to be tight: Cauchy–Schwarz equality demands $x'(t) = -c\, t x(t)$ almost everywhere for some $c \in \mathbb{C}$, while $-2\operatorname{Re}\langle x', tx \rangle = 2|\langle x', tx \rangle|$ demands $c$ to be strictly positive real ($c = 2\alpha > 0$). Solving the ODE yields $x(t) = C e^{-\alpha t^2}$; restoring the shifts $(\bar{t}, \bar{\omega})$ and unit norm yields the unique family of Gabor atoms. $\square$

**Remark (Gaussian chirps and the Robertson–Schrödinger refinement).** A linear-FM **Gaussian chirp** $x(t) \propto \exp\bigl(-(\alpha + j\beta)(t-\bar{t})^2 + j\bar{\omega}(t-\bar{t})\bigr)$ with nonzero chirp rate $\beta \neq 0$ yields $c = 2(\alpha + j\beta)$, which satisfies Cauchy–Schwarz equality but fails $\operatorname{Im}(c) = 0$. Consequently, its axis-aligned uncertainty product is strictly larger:

$$\sigma_t\,\sigma_\omega = \frac{1}{2}\sqrt{1 + \left(\frac{\beta}{\alpha}\right)^2} > \frac{1}{2}.$$

The chirp instead saturates the tighter, rotation-invariant **Robertson–Schrödinger uncertainty relation**,

$$\sigma_t^2 \sigma_\omega^2 - \operatorname{Cov}(t, \omega)^2 \ge \frac{1}{4}, \qquad \operatorname{Cov}(t, \omega) := \operatorname{Re}\left\langle -j x' - \bar{\omega} x,\ (t - \bar{t}) x \right\rangle,$$

whose minimizers are the full family of Gaussian chirps (including $\beta = 0$ Gabor atoms). Geometrically, a chirp tilts its minimal-area phase-space ellipse relative to the $(t, \omega)$ axes, inflating its rectangular bounding box—explaining why axis-aligned STFT windows blur swept RF radar chirps unless matched to the sweep slope.

### 1.2 The Balian–Low Theorem and Why RF Waterfalls Must Oversample

Gabor (1946) originally proposed expanding any signal on a discrete time-frequency lattice with time step $a > 0$ and cyclic-frequency step $b > 0$:

$$\mathcal{G}(g, a, b) := \left\{ g_{m,n}(t) = e^{j 2\pi m b t}\, g(t - n a) \right\}_{m,n \in \mathbb{Z}}.$$

The lattice cell area $ab$ (the inverse redundancy factor) exhibits a sharp trichotomy (Daubechies 1992; Gröchenig 2001):

1. **$ab > 1$ (undersampled):** $\mathcal{G}(g, a, b)$ can *never* be complete in $L^2(\mathbb{R})$ regardless of the window $g$—there always exist nonzero signals invisible to the lattice.
2. **$ab = 1$ (critical sampling / Nyquist–Gabor density):** Orthonormal and Riesz bases exist, *but* are obstructed by a strong uncertainty theorem.
3. **$ab < 1$ (oversampled redundant frame):** Smooth, exponentially localized windows (Gaussians, Hann, Blackman–Harris, Kaiser) generate stable **Gabor frames** with bounded dual reconstruction.

**Theorem 1.2 (Balian–Low Theorem; Balian 1981; Low 1985; Benedetto, Heil, & Walnut 1994).**
*If a Gabor system $\mathcal{G}(g, a, b)$ at critical density $ab = 1$ is a Riesz basis (in particular, an orthonormal basis) for $L^2(\mathbb{R})$, then*

$$\left(\int_{-\infty}^{\infty} t^2 |g(t)|^2\,dt\right)\left(\int_{-\infty}^{\infty} \omega^2 |\hat{g}(\omega)|^2\,d\omega\right) = +\infty.$$

In plain terms, **no non-redundant time-frequency basis can have both finite time variance and finite frequency variance.** The canonical non-overlapping rectangular FFT window $g = \mathbf{1}_{[0,a]}$ with $b = 1/a$ forms an orthonormal Gabor basis ($ab = 1$) with finite $\sigma_t$, so the Balian–Low theorem forces $\sigma_\omega = \infty$: its Fourier transform decays only as $O(|\omega|^{-1})$ (the $-13.3\text{ dB}$ first sidelobe of the Dirichlet/sinc kernel), causing severe spectral leakage across adjacent RF channels. Conversely, an ideal brick-wall bandlimited window has finite $\sigma_\omega$ and infinite $\sigma_t$.

**Direct consequence for RF spectrum processing:** To suppress spectral leakage with a smooth window (Hann, Blackman–Harris, Nuttall, Dolph–Chebyshev) while maintaining temporal fidelity and uniform energy sensitivity across frame boundaries, an SDR waterfall or Welch estimator **must operate as an oversampled Gabor frame ($ab < 1$)**—typically 50%–75% hop overlap ($ab = \frac{1}{2}$ or $\frac{1}{4}$). Non-overlapping smooth windows leave "picket-fence" blind troughs at window edges where short Wi-Fi preambles or BLE packets can disappear.

### 1.3 Linear vs. Bilinear Time-Frequency Representations

#### Short-Time Fourier Transform (STFT) and Spectrogram

For a unit-norm window $g \in L^2(\mathbb{R})$, the continuous STFT is linear in $x$:

$$V_g x(t, \omega) = \int_{-\infty}^{\infty} x(\tau)\, g^*(\tau - t)\, e^{-j\omega \tau}\,d\tau,$$

and the **spectrogram** is its squared magnitude $S_g x(t, \omega) := |V_g x(t, \omega)|^2$. Its resolution cell has fixed dimensions $(\sigma_t(g), \sigma_\omega(g))$ everywhere in the $(t, \omega)$ plane, constrained by $\sigma_t(g)\sigma_\omega(g) \ge \frac{1}{2}$. Crucially, $S_g x \ge 0$ everywhere, and for two signals $x_1, x_2$ whose time-frequency supports are separated by more than the window's support ($\Delta t \gg \sigma_t(g)$ or $\Delta\omega \gg \sigma_\omega(g)$), $V_g x_1$ and $V_g x_2$ do not overlap, so

$$S_g(x_1 + x_2)(t, \omega) = |V_g x_1 + V_g x_2|^2 \approx S_g x_1(t, \omega) + S_g x_2(t, \omega).$$

The spectrogram **cannot fabricate energy in an empty channel or quiet time gap between disjoint emitters.**

#### Continuous Wavelet Transform (CWT) and Scalogram

Given an admissible mother wavelet $\psi \in L^2(\mathbb{R})$ satisfying $0 < C_\psi = \int_0^\infty |\hat{\psi}(\omega)|^2 \omega^{-1}\,d\omega < \infty$ (Daubechies 1992; Mallat 2008), the CWT at scale $a > 0$ and shift $b \in \mathbb{R}$ is

$$W_\psi x(a, b) = \frac{1}{\sqrt{a}} \int_{-\infty}^{\infty} x(t)\, \psi^*\!\left(\frac{t - b}{a}\right)\,dt,$$

with **scalogram** $|W_\psi x(a, b)|^2$. Rescaling $\psi$ by $a$ produces **constant-$Q$ tiling** ($\Delta\omega / \omega = \text{const}$ while preserving cell area $\Delta t \cdot \Delta\omega = \text{const}$): fine frequency resolution and coarse time resolution at low frequencies (large $a$), and sharp time localization with coarse frequency resolution at high frequencies (small $a$).

- **Where CWT fits:** Analyzing baseband **CSI Doppler time series** (0.1 Hz–100 Hz), where slow body/fixture motion, respiration-band artifacts, and abrupt mechanical impacts coexist across orders of magnitude in frequency.
- **Where CWT does NOT fit:** Wideband RF passband spectrum waterfalls (e.g., 2400–2500 MHz on a HackRF Pro). RF channels occupy fixed uniform bandwidths (e.g., 1 MHz BLE, 20 MHz 802.11), so physical Resolution Bandwidth (RBW) must remain uniform across the band—making STFT/Welch, not CWT, the physically faithful representation.

#### Reassignment and Synchrosqueezing Transforms (SST)

To sharpen blurry spectrograms/scalograms without introducing quadratic cross-terms, **time-frequency reassignment** (Auger & Flandrin 1995) relocates each pixel's energy $(t, \omega)$ to its local phase-stationary centroid $(\hat{t}_x, \hat{\omega}_x)$ computed from the STFT phase derivatives $\hat{\omega}_x = \partial_t \arg V_g x$ and $\hat{t}_x = -\partial_\omega \arg V_g x$. Reassignment collapses clean chirps onto razor-thin ridges, but discards phase and is **not invertible**.

The **Synchrosqueezed Wavelet Transform (SST)** (Daubechies, Lu, & Wu 2011) modifies reassignment by squeezing energy *only along the frequency axis*, preserving temporal alignment and exact linear reconstruction. At every $(a, b)$ where $|W_\psi x(a, b)| > \gamma_{\text{thr}}$, one defines the candidate instantaneous frequency

$$\omega_x(a, b) = \frac{-j}{W_\psi x(a, b)}\,\frac{\partial}{\partial b} W_\psi x(a, b)$$

and accumulates the complex wavelet coefficients onto frequency bins:

$$T_x(\omega, b) = \int_{\{a \,:\, |W_\psi x(a, b)| > \gamma_{\text{thr}}\}} W_\psi x(a, b)\,\delta\!\bigl(\omega - \omega_x(a, b)\bigr)\,a^{-3/2}\,da.$$

**Rigorous scope and failure mode:** Daubechies, Lu, & Wu (2011) proved that SST accurately separates superpositions of slowly varying, well-separated **Intrinsic Mode Type (IMT)** signals $x(t) = \sum_k A_k(t) e^{j\phi_k(t)}$ under high SNR. However, because $\omega_x(a, b)$ divides by $W_\psi x(a, b)$ and differentiates noisy phase, SST exhibits severe fragility under conditions routine in RF sensing:

1. **Low-SNR phase explosion:** Near zeros of $W_\psi x(a, b)$ in thermal noise, $\omega_x(a, b)$ takes wildly unstable values; depending on the hard threshold $\gamma_{\text{thr}}$, background noise either collapses into sharp, filamentary "ridge worms" that mimic weak drifting carriers or shatters true weak signals.
2. **Broadband / non-IMT violation:** An 802.11 OFDM frame contains dozens of densely packed, abruptly keyed modulated subcarriers—not a handful of slowly varying narrowband FM tones. Applying SST to wideband RF waterfalls violates the IMT hypothesis and misrepresents broadband noise-like modulations as discrete wandering sinusoids.

#### Wigner–Ville Distribution (WVD), Cohen's Class, and Ghost Cross-Terms

The **Wigner–Ville Distribution** (Wigner 1932; Ville 1948) is the prototypical bilinear time-frequency representation:

$$W_x(t, \omega) := \int_{-\infty}^{\infty} x\!\left(t + \frac{\tau}{2}\right) x^*\!\left(t - \frac{\tau}{2}\right) e^{-j\omega \tau}\,d\tau.$$

The WVD is real-valued, satisfies exact time and frequency energy marginals ($\frac{1}{2\pi}\int W_x\,d\omega = |x(t)|^2$ and $\int W_x\,dt = 2\pi|\hat{x}(\omega)|^2$), and achieves *ideal* Dirac localization on a single constant-amplitude linear chirp $x(t) = e^{j(\omega_0 t + \frac{1}{2}\beta t^2)}$:

$$x\!\left(t + \frac{\tau}{2}\right)x^*\!\left(t - \frac{\tau}{2}\right) = e^{j(\omega_0 + \beta t)\tau} \implies W_x(t, \omega) = 2\pi\,\delta\!\bigl(\omega - (\omega_0 + \beta t)\bigr).$$

This apparent evasion of the Heisenberg box carries a fatal algebraic price: **bilinearity.** For a two-component RF signal $x(t) = x_1(t) + x_2(t)$,

$$W_{x_1 + x_2}(t, \omega) = W_{x_1}(t, \omega) + W_{x_2}(t, \omega) + 2\operatorname{Re}\bigl\{W_{x_1, x_2}(t, \omega)\bigr\},$$

where $W_{x_1, x_2}(t, \omega) = \int x_1(t + \tau/2)\, x_2^*(t - \tau/2)\, e^{-j\omega\tau}\,d\tau$ is the **cross-Wigner term**.

**Exact Derivation of the Phantom Emitter Cross-Term.** Consider two identical unit-energy narrowband RF bursts centered at $(t_1, \omega_1)$ and $(t_2, \omega_2)$ with Gaussian envelope $g(t) = (\alpha/\pi)^{1/4} e^{-\frac{\alpha}{2} t^2}$ ($\alpha > 0$):

$$x_k(t) = g(t - t_k)\, e^{j\omega_k(t - t_k)}, \qquad k \in \{1, 2\}.$$

Define the geometric midpoint and separations:

$$\bar{t} = \frac{t_1 + t_2}{2}, \qquad \bar{\omega} = \frac{\omega_1 + \omega_2}{2}, \qquad \Delta t = t_1 - t_2, \qquad \Delta\omega = \omega_1 - \omega_2.$$

Each auto-term is strictly positive and centered at its true emitter:

$$W_{x_k}(t, \omega) = 2 \exp\!\left(-\alpha(t - t_k)^2 - \frac{(\omega - \omega_k)^2}{\alpha}\right), \qquad k \in \{1, 2\}.$$

For the cross-term, expanding the product of envelopes around $(\bar{t}, \Delta t)$ yields

$$g\!\left(t + \frac{\tau}{2} - t_1\right) g\!\left(t - \frac{\tau}{2} - t_2\right) = \sqrt{\frac{\alpha}{\pi}} \exp\!\left(-\alpha(t - \bar{t})^2 - \frac{\alpha}{4}(\tau - \Delta t)^2\right),$$

while the phase exponent simplifies under the substitution $u = \tau - \Delta t$ to

$$\omega_1\!\left(t + \frac{\tau}{2} - t_1\right) - \omega_2\!\left(t - \frac{\tau}{2} - t_2\right) - \omega\tau = \Delta\omega\,(t - \bar{t}) - \Delta t\,(\omega - \bar{\omega}) + (\bar{\omega} - \omega) u.$$

Evaluating the Gaussian integral $\int_{-\infty}^\infty e^{-\frac{\alpha}{4}u^2 + j(\bar{\omega} - \omega)u}\,du = \sqrt{4\pi/\alpha}\,e^{-(\omega - \bar{\omega})^2/\alpha}$ and taking $2\operatorname{Re}\{\cdot\}$ produces the exact interference term:

$$2\operatorname{Re}\bigl\{W_{x_1, x_2}(t, \omega)\bigr\} = 4 \exp\!\left(-\alpha(t - \bar{t})^2 - \frac{(\omega - \bar{\omega})^2}{\alpha}\right) \cos\!\Bigl(\Delta\omega\,(t - \bar{t}) - \Delta t\,(\omega - \bar{\omega})\Bigr).$$

Look closely at four devastating consequences of this exact formula for an RF waterfall:

1. **Phantom location in empty spectrum:** The ghost sits at the exact midpoint $(\bar{t}, \bar{\omega})$. Two real Wi-Fi transmitters on channels 1 (2412 MHz) and 11 (2462 MHz) fabricate a blazing phantom emitter right on **empty channel 6 (2437 MHz)**; two pulses separated in time fabricate a phantom burst inside a **radio-silent gap**.
2. **Double peak energy:** The interference envelope peaks at **$4$—literally twice the peak amplitude ($2$) of either real transmitter.**
3. **Non-decaying with separation:** Increasing $\Delta\omega$ or $\Delta t$ never attenuates the ghost's amplitude; it merely makes the ghost oscillate more rapidly between $+4$ and $-4$. By Hudson's theorem (Hudson 1974), $W_x \ge 0$ everywhere if and only if $x$ is a single Gaussian chirp/atom, so negative energy lobes are inescapable for any multi-component RF scene.
4. **Combinatorial explosion:** $K$ real emitters generate $\binom{K}{2} = \frac{K(K-1)}{2}$ cross-term ghosts. Ten emitters in the 2.4 GHz ISM band produce **45 phantom signals**.

**Cohen's Class and the Smoothing Tradeoff.** Every time- and frequency-shift-covariant bilinear distribution belongs to **Cohen's class** (Cohen 1989, 1995), parameterized by a 2D ambiguity-domain smoothing kernel $\Phi(\theta, \tau)$:

$$C_x(t, \omega; \Phi) = \frac{1}{2\pi} \iiint x\!\left(u + \frac{\tau}{2}\right) x^*\!\left(u - \frac{\tau}{2}\right) \Phi(\theta, \tau)\, e^{-j(\theta t + \omega\tau - \theta u)}\,du\,d\tau\,d\theta.$$

Choosing $\Phi \equiv 1$ recovers WVD. Reduced-interference kernels such as **Choi–Williams** $\Phi(\theta, \tau) = e^{-\theta^2 \tau^2 / \sigma}$ (Choi & Williams 1989) damp ghosts whose $\Delta t$ and $\Delta\omega$ are *both* large, yet still permit negative regions and still fail to eliminate ghosts between simultaneous signals ($\Delta t = 0$, e.g., two concurrent narrowband carriers!) or co-channel sequential bursts ($\Delta\omega = 0$). Remarkably, the **spectrogram itself lies in Cohen's class** as the 2D convolution $S_g x(t, \omega) = (W_x *_{t,\omega} W_g)(t, \omega)$: convolving with $W_g$ integrates out the rapidly oscillating cross-terms *and* restores global non-negativity, at the exact price of blurring auto-terms by the window's Heisenberg uncertainty cell.

### 1.4 Comparison of Time-Frequency Representations for SeeFi

| Representation | Origin / Positivity | Resolution Geometry | Multi-Component Ghosts? | Noise Stability | SeeFi Role |
|---|---|---|---|---|---|
| **STFT / Spectrogram** (oversampled Gabor frame, $ab < 1$) | Linear; strictly $\ge 0$ | Uniform $(\sigma_t, \sigma_\omega)$ box everywhere | **None** for disjoint emitters | High (linear averaging; Welch variance reduction) | **Default for Issue #2 RF waterfall** |
| **CWT / Scalogram** | Linear; strictly $\ge 0$ | Constant-$Q$ ($\Delta\omega/\omega = \text{const}$) | **None** for disjoint components | High | Candidate diagnostic for multi-scale **CSI Doppler** traces; not wideband RF waterfall |
| **Synchrosqueezing (SST)** | Linear + nonlinear phase reassignment; invertible | Sharp ridges on sparse IMT tones | Minimal on well-separated tones | **Fragile** at low SNR / broadband OFDM (phase-derivative blowup) | Gated offline diagnostic on narrowband Doppler only |
| **Wigner–Ville (WVD)** | Bilinear; takes negative values | Ideal on single linear chirp | **Severe:** $\binom{K}{2}$ midpoint ghosts at $2\times$ peak amplitude | Poor (noise-noise & signal-noise cross-terms) | **Rejected** for RF waterfalls |
| **Choi–Williams / Cohen RID** | Bilinear; can be negative | Partially smoothed | Reduced off-axis, **persists** for $\Delta t = 0$ or $\Delta\omega = 0$ | Moderate-poor | **Rejected** for default waterfalls |

---

## 2. Subspace Super-Resolution and Algebraic Breakdown

Linear Fourier methods face the classical Rayleigh resolution limit: separating two complex exponentials across an aperture of length $M$ (whether $M$ time samples, $M$ OFDM subcarriers, or $M$ uniform array elements) requires phase separation $\Delta\omega \gtrsim 2\pi / M$. Parametric subspace algorithms—**MUSIC** (Schmidt 1986) and **ESPRIT** (Roy & Kailath 1989)—break the Rayleigh barrier *in theory* by exploiting the low-rank algebraic geometry of a finite sum of complex sinusoids. In indoor RF environments, however, their exact algebraic preconditions routinely break down, often silently.

### 2.1 The Vandermonde Signal Model and Subspace Geometry

Consider $N$ snapshots $\mathbf{y}(1), \dots, \mathbf{y}(N) \in \mathbb{C}^M$ obeying the $K$-component narrowband line-spectral model:

$$\mathbf{y}(t) = \mathbf{A}(\boldsymbol{\omega})\,\mathbf{s}(t) + \mathbf{n}(t), \qquad t = 1, \dots, N,$$

where $\mathbf{A}(\boldsymbol{\omega}) = [\mathbf{a}(\omega_1), \dots, \mathbf{a}(\omega_K)] \in \mathbb{C}^{M \times K}$ is the **Vandermonde steering matrix** with columns

$$\mathbf{a}(\omega) = \begin{bmatrix} 1 & e^{j\omega} & e^{j2\omega} & \cdots & e^{j(M-1)\omega} \end{bmatrix}^T \in \mathbb{C}^M.$$

This single algebraic model governs three physically distinct RF inverse problems via exact isomorphism:
1. **Temporal line spectrum:** $\omega_k = 2\pi f_k / f_s$ across $M$ uniform I/Q time samples.
2. **Spatial Angle-of-Arrival (AoA):** $\omega_k = \frac{2\pi d}{\lambda}\sin\theta_k$ across an $M$-element uniform linear array (ULA) with spacing $d \le \lambda/2$.
3. **Subcarrier Time-of-Flight (ToF / multipath delay):** $\omega_k = -2\pi \Delta f\,\tau_k$ across $M$ uniform OFDM Wi-Fi subcarriers spaced by $\Delta f$ (directly matching $H(f_m) = \sum_k a_k e^{-j2\pi f_m \tau_k}$ in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md)).

Assuming zero-mean sources $\mathbf{s}(t)$ with source covariance $\mathbf{P} = \mathbb{E}[\mathbf{s}(t)\mathbf{s}(t)^H] \in \mathbb{C}^{K \times K}$ uncorrelated with spatially white noise $\mathbf{n}(t) \sim \mathcal{CN}(\mathbf{0}, \sigma^2 \mathbf{I}_M)$, the population data covariance is

$$\mathbf{R} = \mathbb{E}\bigl[\mathbf{y}(t)\mathbf{y}(t)^H\bigr] = \mathbf{A}(\boldsymbol{\omega})\,\mathbf{P}\,\mathbf{A}(\boldsymbol{\omega})^H + \sigma^2 \mathbf{I}_M.$$

#### The Four Necessary Algebraic Assumptions

Subspace super-resolution requires **all four** of the following conditions to hold simultaneously:
1. **Model order:** $K < M$, with $K$ known (or accurately estimated).
2. **Distinct parameters:** $\omega_1, \dots, \omega_K$ are distinct modulo $2\pi$, so the Vandermonde determinant guarantees $\operatorname{rank}(\mathbf{A}) = K$.
3. **Non-coherent sources:** $\operatorname{rank}(\mathbf{P}) = K$ (no emitter/path is a deterministic scalar multiple of another).
4. **Isotropic white noise:** $\mathbb{E}[\mathbf{n}(t)\mathbf{n}(t)^H] = \sigma^2 \mathbf{I}_M$ (up to a known whitening matrix).

Under (1)–(4), $\mathbf{A}\mathbf{P}\mathbf{A}^H$ is positive semidefinite of exact rank $K$, so the eigendecomposition of $\mathbf{R}$ splits into a $K$-dimensional **signal subspace** $\mathbf{U}_s \in \mathbb{C}^{M \times K}$ and an $(M-K)$-dimensional **noise subspace** $\mathbf{U}_n \in \mathbb{C}^{M \times (M-K)}$:

$$\mathbf{R} = \mathbf{U}_s \boldsymbol{\Lambda}_s \mathbf{U}_s^H + \sigma^2 \mathbf{U}_n \mathbf{U}_n^H, \qquad \lambda_1 \ge \dots \ge \lambda_K > \lambda_{K+1} = \dots = \lambda_M = \sigma^2.$$

Because $\operatorname{span}(\mathbf{U}_s) = \operatorname{span}(\mathbf{A}(\boldsymbol{\omega}))$ and $\mathbf{U}_n \perp \mathbf{U}_s$, every true steering vector is strictly orthogonal to the noise subspace: $\mathbf{U}_n^H \mathbf{a}(\omega_k) = \mathbf{0}$ for $k = 1, \dots, K$.

#### MUSIC Pseudospectrum (Schmidt 1986)

Given the finite-sample covariance $\hat{\mathbf{R}} = \frac{1}{N}\sum_{t=1}^N \mathbf{y}(t)\mathbf{y}(t)^H$ and estimated noise eigenvectors $\hat{\mathbf{U}}_n$, the **MUSIC pseudospectrum** evaluates inverse distance to the signal subspace:

$$P_{\text{MUSIC}}(\omega) = \frac{1}{\mathbf{a}(\omega)^H \hat{\mathbf{U}}_n \hat{\mathbf{U}}_n^H \mathbf{a}(\omega)}.$$

At true parameters $\omega = \omega_k$, the denominator approaches zero, creating sharp needle-like peaks well below the Rayleigh width $2\pi/M$.

> **Units Warning:** $P_{\text{MUSIC}}(\omega)$ is a **pseudospectrum**, *not* a power spectral density (PSD). Its peak height measures how nearly orthogonal $\mathbf{a}(\omega)$ is to $\hat{\mathbf{U}}_n$, *not* received power—a weak source can yield a taller needle than a strong source. Rendering $P_{\text{MUSIC}}(\omega)$ with dB/power labels violates SeeFi's truthful-units invariant ([visual-direction.md](../visual-direction.md)).

#### ESPRIT Rotational Invariance (Roy & Kailath 1989)

ESPRIT eliminates the spectral peak search by exploiting the shift invariance of the Vandermonde structure. Define the selection matrices $\mathbf{J}_1 = [\mathbf{I}_{M-1},\, \mathbf{0}]$ and $\mathbf{J}_2 = [\mathbf{0},\, \mathbf{I}_{M-1}]$. Then $\mathbf{A}_2 := \mathbf{J}_2 \mathbf{A} = (\mathbf{J}_1 \mathbf{A})\,\boldsymbol{\Phi} = \mathbf{A}_1 \boldsymbol{\Phi}$, where $\boldsymbol{\Phi} = \operatorname{diag}(e^{j\omega_1}, \dots, e^{j\omega_K})$. Since $\operatorname{span}(\mathbf{U}_s) = \operatorname{span}(\mathbf{A})$, there exists an invertible $K \times K$ change-of-basis matrix $\mathbf{T}$ with $\mathbf{U}_s = \mathbf{A}\mathbf{T}$, whence

$$\mathbf{J}_2 \mathbf{U}_s = \mathbf{A}_2 \mathbf{T} = \mathbf{A}_1 \boldsymbol{\Phi} \mathbf{T} = (\mathbf{J}_1 \mathbf{U}_s)\,\underbrace{\mathbf{T}^{-1}\boldsymbol{\Phi}\mathbf{T}}_{\boldsymbol{\Psi}}.$$

Thus $\boldsymbol{\Psi}$ is **similar** to $\boldsymbol{\Phi}$: its eigenvalues $\{\mu_k\}_{k=1}^K$ equal $\{e^{j\omega_k}\}_{k=1}^K$, yielding closed-form parameter estimates $\hat{\omega}_k = \arg(\hat{\mu}_k)$ via Least Squares or Total Least Squares on $(\mathbf{J}_1 \hat{\mathbf{U}}_s, \mathbf{J}_2 \hat{\mathbf{U}}_s)$.

### 2.2 Exact Breakdown Conditions in Indoor RF Environments

In an indoor room—precisely SeeFi's domain—assumptions (1), (3), and (4) fail systematically.

#### Breakdown 1: Rank Deficiency Under Coherent Multipath

Suppose a single Wi-Fi transmitter emits a known preamble $s_0(t)$, which reaches the receiver via $K$ distinct reflections (direct line-of-sight plus $K-1$ wall/furniture bounces) with complex attenuations $\alpha_k$ and delays $\tau_k$. In narrowband AoA estimation (or single-frame CSI), every path carries a scaled, phase-shifted copy of the **exact same waveform**: $s_k(t) = \alpha_k s_0(t)$, so $\mathbf{s}(t) = \boldsymbol{\alpha}\, s_0(t)$. Therefore, the source covariance matrix collapses to **rank 1** regardless of $K$:

$$\mathbf{P} = \mathbb{E}\bigl[|s_0(t)|^2\bigr]\,\boldsymbol{\alpha}\boldsymbol{\alpha}^H \implies \operatorname{rank}(\mathbf{A}\mathbf{P}\mathbf{A}^H) = 1 < K.$$

The signal subspace shrinks to the single composite line $\operatorname{span}(\mathbf{A}\boldsymbol{\alpha})$, and $\mathbf{U}_n$ acquires dimension $M - 1$. Crucially, for any individual path $\mathbf{a}(\omega_k)$, $\mathbf{a}(\omega_k) \notin \operatorname{span}(\mathbf{A}\boldsymbol{\alpha})$ when $K \ge 2$, so $\mathbf{U}_n^H \mathbf{a}(\omega_k) \neq \mathbf{0}$: **the true peaks vanish or merge into spurious mid-angle blobs, and both MUSIC and ESPRIT fail completely.**

**Spatial Smoothing and its Aperture Tax.** **Forward Spatial Smoothing** (Shan, Wax, & Kailath 1985) repairs rank deficiency by partitioning the $M$-element Vandermonde vector into $L$ overlapping subarrays of reduced length $M_{\text{sub}} = M - L + 1$, forming their covariance average $\bar{\mathbf{R}}_f = \frac{1}{L}\sum_{\ell=1}^L \mathbf{R}_\ell$. Each shift $\ell$ multiplies the $k$-th path by $e^{j(\ell-1)\omega_k}$, turning the rank-1 coherent source vector into a Vandermonde-weighted sum of rank $\min(L, K)$. **Forward-Backward Spatial Smoothing (FBSS)** (Pillai & Kwon 1989) additionally averages with the conjugate-reversed covariance $\bar{\mathbf{R}}_{fb} = \frac{1}{2}(\bar{\mathbf{R}}_f + \mathbf{J}\bar{\mathbf{R}}_f^*\mathbf{J})$, where $\mathbf{J}$ is the exchange (anti-diagonal) matrix.

Restoring full rank $K$ while retaining at least one noise eigenvector ($M_{\text{sub}} \ge K + 1$) imposes strict aperture costs:
- **Forward smoothing:** requires $L \ge K$ and $M_{\text{sub}} \ge K + 1 \implies M \ge 2K$ (**halving** the maximum number of resolvable paths and halving effective aperture!).
- **Forward-Backward smoothing (FBSS):** requires $2L \ge K$ and $M_{\text{sub}} \ge K + 1 \implies M \ge \lceil 3K/2 \rceil$ (still discarding at least one-third of the array/bandwidth aperture!).

For a commodity 3-antenna Wi-Fi card ($M = 3$), FBSS yields $M_{\text{sub}} = 2$, which **algebraically cannot resolve even $K = 2$ coherent multipath angles** without borrowing bandwidth via joint AoA–ToF smoothing across OFDM subcarriers (at the cost of coupling frequency-dependent hardware phase distortions into angle estimates).

#### Breakdown 2: SNR Threshold Cliff (Subspace Swap)

In finite samples $N$, empirical eigenvalues fluctuate around their population values. As SNR drops—or two paths approach within a fraction of the Rayleigh width $2\pi/M$, making the smallest signal eigenvalue $\lambda_K$ of $\mathbf{A}\mathbf{P}\mathbf{A}^H$ plunge rapidly toward zero—a random noise perturbation eventually pushes a noise eigenvalue above $\lambda_K$. At that point, $\hat{\mathbf{U}}_s$ and $\hat{\mathbf{U}}_n$ **exchange a basis vector**—a **subspace swap** (Thomas, Scharf, & Tufts 1995).

Because $P_{\text{MUSIC}}(\omega)$ inverts a near-zero quadratic form, a subspace swap is **not** a graceful degradation: estimation MSE jumps discontinuously by orders of magnitude off the Cramér–Rao Lower Bound (CRLB), spawning razor-sharp false peaks at arbitrary frequencies or angles while erasing a real component.

#### Breakdown 3: Model-Order Misestimation (AIC / MDL Failure Under Colored Noise)

Both MUSIC and ESPRIT require knowing the source count $K$. The standard information-theoretic estimators **AIC** and **MDL** (Wax & Kailath 1985) evaluate the log-likelihood ratio comparing the geometric mean to the arithmetic mean of the $M - k$ trailing sample eigenvalues $\hat{\lambda}_{k+1} \ge \dots \ge \hat{\lambda}_M$:

$$\text{MDL}(k) = -N(M - k)\ln\!\left(\frac{\prod_{i=k+1}^M \hat{\lambda}_i^{1/(M-k)}}{\frac{1}{M-k}\sum_{i=k+1}^M \hat{\lambda}_i}\right) + \frac{1}{2} k(2M - k)\ln N,$$

with $\hat{K} = \arg\min_{0 \le k < M} \text{MDL}(k)$ (and penalty $k(2M - k)$ for AIC). The likelihood term is zero if and only if $\hat{\lambda}_{k+1} = \dots = \hat{\lambda}_M$—relying rigidly on **isotropic white noise $\mathbf{R}_n = \sigma^2 \mathbf{I}_M$**.

In real SDR and Wi-Fi hardware, anti-aliasing filter passband ripple, IQ imbalance, ADC spurs, adjacent-channel interference, and unresolved diffuse room scattering produce **colored noise** $\mathbf{R}_n \neq \sigma^2 \mathbf{I}_M$ whose eigenvalues are unequal. Because the geometric-to-arithmetic ratio diverges from $1$ whenever noise eigenvalues vary, both AIC and MDL systematically interpret the colored noise floor as additional discrete emitters, driving $\hat{K} \to M - 1$ as $N$ grows—turning hardware filter shape into hallucinated radio sources.

---

## 3. Compressed Sensing, Sparsity Priors, and Mathematical Hallucination

When an RF scene is hypothesized to consist of only $s \ll n$ active emitters, delays, or scatterers, **compressed sensing** (Candès, Romberg, & Tao 2006; Donoho 2006) replaces linear Fourier inversion with sparsity-promoting convex optimization. While mathematically celebrated when its hypotheses hold, sparsity optimization harbors a profound **epistemic trap** for spectrum visualization and indoor sensing: it converts noise and dense diffuse multipath into visually crisp, plausible-looking hallucinations.

### 3.1 Discrete $\ell_1$-Minimization, RIP, and Mutual Coherence

Consider the underdetermined linear measurement system $\mathbf{y} = \mathbf{\Phi}\mathbf{x} + \mathbf{e}$, where $\mathbf{\Phi} \in \mathbb{C}^{m \times n}$ ($m \ll n$) is a sensing dictionary (e.g., partial Fourier rows or steering atoms on a discrete grid), $\mathbf{x} \in \mathbb{C}^n$ is $s$-sparse ($\|\mathbf{x}\|_0 := |\{i : x_i \neq 0\}| \le s$), and $\|\mathbf{e}\|_2 \le \epsilon$. Because exact $\ell_0$-minimization is NP-hard, one solves the convex relaxations **Basis Pursuit Denoising (BPDN)** (Chen, Donoho, & Saunders 1998, 2001) or **LASSO** (Tibshirani 1996):

$$\hat{\mathbf{x}}_{\text{BPDN}} = \arg\min_{\mathbf{x} \in \mathbb{C}^n} \|\mathbf{x}\|_1 \quad \text{s.t.} \quad \|\mathbf{\Phi}\mathbf{x} - \mathbf{y}\|_2 \le \epsilon, \qquad \hat{\mathbf{x}}_{\text{LASSO}} = \arg\min_{\mathbf{x} \in \mathbb{C}^n} \frac{1}{2}\|\mathbf{\Phi}\mathbf{x} - \mathbf{y}\|_2^2 + \lambda \|\mathbf{x}\|_1.$$

Exact and stable recovery is certified by two geometric invariants of $\mathbf{\Phi}$:

1. **Restricted Isometry Property (RIP; Candès, Romberg, & Tao 2006; Candès 2008).** $\mathbf{\Phi}$ satisfies RIP of order $k$ with constant $\delta_k \in (0, 1)$ if
   $$(1 - \delta_k)\|\mathbf{x}\|_2^2 \le \|\mathbf{\Phi}\mathbf{x}\|_2^2 \le (1 + \delta_k)\|\mathbf{x}\|_2^2 \qquad \forall\,\mathbf{x} \text{ with } \|\mathbf{x}\|_0 \le k.$$
   Candès (2008) showed that $\delta_{2s} < \sqrt{2} - 1$ guarantees stable BPDN recovery $\|\hat{\mathbf{x}} - \mathbf{x}\|_2 \le C_0 s^{-1/2}\|\mathbf{x} - \mathbf{x}_s\|_1 + C_1 \epsilon$; Cai & Zhang (2014) established the **sharp** bound $\delta_{2s} < 1/\sqrt{2}$ (which cannot be relaxed in general). Random sub-Gaussian or randomly subsampled Fourier matrices satisfy RIP with high probability once $m \gtrsim s \operatorname{polylog}(n)$.
2. **Mutual Coherence (Donoho & Elad 2003).** For unit-norm columns $\boldsymbol{\phi}_i$ of $\mathbf{\Phi}$,
   $$\mu(\mathbf{\Phi}) := \max_{i \neq j}\, \bigl|\langle \boldsymbol{\phi}_i, \boldsymbol{\phi}_j \rangle\bigr|.$$
   Exact noiseless recovery via Basis Pursuit is guaranteed whenever $s < \frac{1}{2}\bigl(1 + 1/\mu(\mathbf{\Phi})\bigr)$.

### 3.2 Basis Mismatch and Off-Grid Atomic Norm Super-Resolution

In real RF measurements, carrier frequencies $\omega_k$, angles $\theta_k$, and multipath delays $\tau_k$ lie on a **continuum**, not on the finite grid of an $n$-point DFT dictionary.

**Theorem / Phenomenon (Basis Mismatch; Chi, Scharf, Pezeshki, & Calderbank 2011).**
*If a single physical sinusoid at frequency $\omega^\star$ falls midway between two discrete DFT grid bins, its exact expansion in the $n$-point DFT basis exhibits slow Dirichlet-kernel decay $|x_k| = O(|k - k^\star|^{-1})$ across all $n$ bins. Consequently, the true physical signal is **not sparse** in the discrete dictionary, causing the best $s$-term approximation error $\|\mathbf{x} - \mathbf{x}_s\|_1$ to remain large and degrading $\ell_1$ recovery severely even in the noiseless limit.*

A tempting fix—refining the dictionary grid by $10\times$ oversampling—triggers an immediate algebraic backfire: neighboring steering columns $\mathbf{a}(\omega_i)$ and $\mathbf{a}(\omega_{i+1})$ become nearly collinear, driving **$\mu(\mathbf{\Phi}) \to 1$** and destroying both mutual coherence ($1 + 1/\mu \to 2$) and RIP ($\delta_2 \to 1$).

**Continuous Off-Grid Super-Resolution via Atomic Norm Minimization (Tang, Bhaskar, Shah, & Recht 2013; Candès & Fernandez-Granda 2014).** To eliminate grid mismatch entirely, one replaces the finite dictionary with the continuous manifold of steering atoms $\mathcal{A} = \{ \mathbf{a}(\omega) e^{j\phi} : \omega \in [0, 2\pi),\,\phi \in [0, 2\pi) \}$ and defines the **atomic norm** (the gauge function of $\operatorname{conv}(\mathcal{A})$, equivalent to the total variation norm of a continuous complex Radon measure on the torus $\mathbb{T}$):

$$\|\mathbf{x}\|_{\mathcal{A}} := \inf \left\{ \sum_k c_k \;:\; \mathbf{x} = \sum_k c_k e^{j\phi_k} \mathbf{a}(\omega_k),\ c_k \ge 0 \right\}.$$

By the Carathéodory–Toeplitz characterization of positive semidefinite Toeplitz matrices, $\|\mathbf{x}\|_{\mathcal{A}}$ admits an exact **Semidefinite Program (SDP)** reformulation:

$$\|\mathbf{x}\|_{\mathcal{A}} = \min_{\mathbf{u} \in \mathbb{C}^M,\, t \in \mathbb{R}} \left\{ \frac{1}{2M}\operatorname{tr}\!\bigl(\operatorname{Toep}(\mathbf{u})\bigr) + \frac{1}{2} t \;:\; \begin{pmatrix} \operatorname{Toep}(\mathbf{u}) & \mathbf{x} \\ \mathbf{x}^H & t \end{pmatrix} \succeq \mathbf{0} \right\}.$$

**The Hidden Aperture Barrier.** Even off-grid atomic norm super-resolution does *not* abolish physics. Exact support recovery in both Candès & Fernandez-Granda (2014) and Tang et al. (2013) requires a **minimum frequency separation** between any two active components:

$$\Delta_{\min} := \min_{k \neq \ell} |\omega_k - \omega_\ell|_{\mathbb{T}} \ge \frac{C_{\text{sep}} \cdot 2\pi}{M},$$

with $C_{\text{sep}} = 4$ in Tang et al. (2013) (and sharpened to $C_{\text{sep}} \approx 2$ in subsequent refinements)—still **of the same order as the classical Rayleigh resolution $2\pi / M$**! When indoor multipath reflections arrive separated by fractions of a nanosecond within a 20 MHz Wi-Fi channel ($1/B = 50\text{ ns}$, corresponding to $15\text{ m}$ of path-length difference!), the separation condition is routinely violated by an order of magnitude.

### 3.3 The Epistemic Lesson: Why Sparsity Priors Hallucinate Clean Spikes

Suppose we feed **pure white thermal noise** $\mathbf{y} = \mathbf{e}$ (zero real transmitters) or **dense diffuse indoor multipath** (hundreds of weak scatterers from drywall, joists, and furniture, which is physically *non-sparse*) into LASSO, BPDN, or an atomic-norm denoiser. What comes out?

By convex geometry (specifically, the extreme-point structure of the $\ell_1$ cross-polytope and the Carathéodory theorem for Toeplitz SDPs), **optimal solutions of $\ell_1$- and atomic-norm programs are structurally forced to be sparse**—having at most $m$ (and typically far fewer, controlled by $\lambda$) nonzero spikes, with every other coordinate clamped to **exact zero**.

The visual and epistemic pathology is severe:
1. **Zero-background illusion:** Whereas a linear spectrogram displays thermal noise honestly as a granular floor whose variance visually communicates SNR, a sparsity solver paints a dead-flat zero background punctured by a few razor-thin vertical needles.
2. **Fabricated certainty from diffuse fields:** When a room contains a dense continuum of unresolved wall reflections, an atomic-norm or $\ell_1$ delay/angle solver replaces the unresolvable continuum with 3–5 sharp "phantom discrete scatterers" whose locations shift wildly from packet to packet.
3. **Instability of learned sparse/neural priors (Antun et al. 2020):** Deep neural networks trained to invert underdetermined measurements exhibit the exact same structural pathology in nonlinear form: Antun, Renna, Poon, Adcock, & Hansen (2020) proved and demonstrated that tiny, imperceptible measurement perturbations cause learned reconstruction networks to **hallucinate visually realistic, sharp artifacts** (or erase genuine small structures) whenever the true object lies outside the training manifold or near the operator's nullspace.

This explains mathematically why [how-wifi-sensing-works.md](../how-wifi-sensing-works.md) insists that *"a convincing pose drawing can be generated by learned priors even when the measurement is ambiguous"*: a razor-sharp output from a sparse or learned solver is **evidence of the prior's geometry, not evidence of measurement fidelity.**

---

## 4. Operator Theory of Ill-Posed Inverse Problems

Why can a medical CT scanner reconstruct sub-millimeter anatomy from X-rays while a single Wi-Fi router cannot recover crisp room geometry or human silhouettes—no matter how large a neural network is trained on top of it? The answer lies in the **spectral decay rate of compact forward operators.**

### 4.1 Hadamard Ill-Posedness, Compact Operators, and the Picard Condition

Jacques Hadamard (1902) defined a mathematical inverse problem—recovering $x \in \mathcal{X}$ from data $y = K x \in \mathcal{Y}$—to be **well-posed** if (1) a solution exists for every admissible $y$, (2) the solution is unique, and (3) the solution depends **continuously** on $y$. Failure of any criterion renders the problem **ill-posed**.

Physical wave-propagation, scattering, and aperture-imaging forward models are integral operators of the form $(K x)(\mathbf{r}) = \int_\Omega G(\mathbf{r}, \mathbf{r}') x(\mathbf{r}')\,d\mathbf{r}'$ with smooth or weakly singular Green's kernels. Between infinite-dimensional Hilbert spaces $\mathcal{X}$ and $\mathcal{Y}$, such operators are **compact** (Engl, Hanke, & Neubauer 1996). Every compact operator $K : \mathcal{X} \to \mathcal{Y}$ with infinite-dimensional range admits a **Singular Value Decomposition (SVD)** $\{(\sigma_i, v_i, u_i)\}_{i=1}^\infty$ where $\{v_i\} \subset \mathcal{X}$ and $\{u_i\} \subset \mathcal{Y}$ are orthonormal systems, $\sigma_1 \ge \sigma_2 \ge \dots > 0$, and **necessarily $\lim_{i \to \infty} \sigma_i = 0$**:

$$K x = \sum_{i=1}^{\infty} \sigma_i \,\langle x, v_i \rangle_{\mathcal{X}}\, u_i.$$

Formally inverting $K$ gives the Moore–Penrose generalized inverse:

$$K^\dagger y = \sum_{i=1}^{\infty} \frac{\langle y, u_i \rangle_{\mathcal{Y}}}{\sigma_i}\, v_i.$$

**Theorem 4.1 (Picard Condition; Engl, Hanke, & Neubauer 1996; Discrete Picard Condition: Hansen 1990).**
*A noiseless datum $y \in \overline{\mathcal{R}(K)}$ admits a minimum-norm solution $x = K^\dagger y \in \mathcal{X}$ if and only if the **Picard condition** holds:*

$$\sum_{i=1}^{\infty} \frac{|\langle y, u_i \rangle_{\mathcal{Y}}|^2}{\sigma_i^2} < \infty.$$

*Equivalently, the Fourier–SVD data coefficients $|\langle y, u_i \rangle|$ must decay strictly faster than the singular values $\sigma_i$.*

Now introduce realistic additive measurement noise: $y^\delta = K x_{\text{true}} + e$, where $\|e\|_{\mathcal{Y}} \le \delta$ and white thermal noise spreads flatly across modes ($\mathbb{E}[|\langle e, u_i \rangle|^2] \approx \delta_0^2 = \text{const}$). Naive inversion yields

$$K^\dagger y^\delta = x_{\text{true}} + \sum_{i=1}^{\infty} \frac{\langle e, u_i \rangle_{\mathcal{Y}}}{\sigma_i}\, v_i.$$

Because $\sigma_i \to 0$ while $|\langle e, u_i \rangle|$ levels off at the noise floor $\delta_0$ (violating Hansen's **Discrete Picard Condition**, Hansen 1990, 2010), every mode with $\sigma_i \ll \delta_0$ amplifies thermal noise by the unbounded factor **$1/\sigma_i$**, completely obliterating $x_{\text{true}}$.

### 4.2 Polynomial vs. Exponential Decay: Why Wi-Fi Cannot Be an X-Ray Camera

The severity of an ill-posed inverse problem is governed entirely by **how fast $\sigma_i \to 0$** (Hansen 1998, 2010):

1. **Mildly ill-posed (polynomial decay $\sigma_i \asymp i^{-\alpha}$, $\alpha > 0$):**
   The canonical example is the full-angle 2D **Radon transform** of X-ray CT tomography. Natterer (1986, 2001) proved that its singular values decay algebraically as $\sigma_k \asymp (k + 1)^{-1/2}$ (smoothing of Sobolev order $1/2$). Reducing measurement noise $\delta$ by a factor of $2$ unlocks a polynomial increase in resolvable spatial modes (and reconstruction error scales as a power law $\delta^p$).
2. **Severely ill-posed (exponential decay $\sigma_i \asymp e^{-\beta i}$, $\beta > 0$):**
   Two fundamental wave-physics mechanisms force **exponential singular-value collapse** in indoor RF imaging:

   - **Mechanism A — Evanescent Wave Decay in Helmholtz Diffraction (Colton & Kress 2019).** In homogeneous 3D free space, a monochromatic electromagnetic field component at wavenumber $k = 2\pi / \lambda$ propagating from an object plane $z = 0$ to a receiver plane $z > 0$ satisfies the Helmholtz equation $(\nabla^2 + k^2) E = 0$. Taking the 2D transverse spatial Fourier transform (the Weyl angular-spectrum decomposition) gives exact propagation across distance $z$:
     $$\hat{E}(k_x, k_y; z) = \hat{E}(k_x, k_y; 0)\, e^{j k_z z}, \qquad k_z = \begin{cases} \sqrt{k^2 - k_\perp^2} & \text{if } k_\perp \le k \quad (\text{propagating}), \\[4pt] j\sqrt{k_\perp^2 - k^2} & \text{if } k_\perp > k \quad (\text{evanescent}), \end{cases}$$
     where $k_\perp = \sqrt{k_x^2 + k_y^2}$. Every sub-wavelength spatial detail of period $\Lambda = 2\pi / k_\perp < \lambda$ lies in the evanescent band $k_\perp > k$ and is attenuated **exponentially** with range $z$:
     $$\bigl|\hat{E}(k_x, k_y; z)\bigr| = \bigl|\hat{E}(k_x, k_y; 0)\bigr|\, e^{-\kappa z}, \qquad \kappa = \sqrt{k_\perp^2 - k^2}.$$

     **Quantitative Check for 2.45 GHz Wi-Fi ($\lambda \approx 12.24\text{ cm}$):**
     - Resolving a $\Lambda = \lambda/2 \approx 6.1\text{ cm}$ feature ($k_\perp = 2k$, $\kappa = \sqrt{3}\,k$) across a $z = 3\text{ m}$ room ($z/\lambda \approx 24.5$) suffers attenuation
       $$e^{-\kappa z} = \exp\!\bigl(-2\pi\sqrt{3}\cdot 24.5\bigr) \approx e^{-266.7} \approx 10^{-116} \quad (-2316\text{ dB}).$$
     - Even resolving a coarse $\Lambda = 0.8\lambda \approx 9.8\text{ cm}$ feature ($k_\perp = 1.25 k$, $\kappa = 0.75 k$) at just $z = 1\text{ m}$ ($z/\lambda \approx 8.17$) suffers
       $$e^{-\kappa z} = \exp\!\bigl(-0.75 \cdot 2\pi \cdot 8.17\bigr) \approx e^{-38.5} \approx 1.9 \times 10^{-17} \quad (-334\text{ dB}).$$

   - **Mechanism B — Finite-Aperture / Bandlimited Degrees-of-Freedom Cliff (Slepian & Pollak 1961; Bucci & Franceschetti 1989).** Even within the propagating band $k_\perp \le k$, a physical receiver of finite aperture diameter $D$ at range $z$ only subtends angles up to $\sin\theta_{\max} \approx D / (2z)$, capturing only transverse spatial frequencies $|k_\perp| \le k \sin\theta_{\max}$ (the classical Abbe–Rayleigh diffraction limit $\Delta x \approx \lambda z / D$). As Slepian & Pollak (1961) proved for 1D time- and band-limiting (via Prolate Spheroidal Wave Functions) and Bucci & Franceschetti (1989) generalized to 3D scattered electromagnetic fields, the singular values of the finite-aperture radiation operator form a sharp step function: they stay $O(1)$ up to the **Shannon / electromagnetic degrees-of-freedom number $N_{\text{DoF}}$** (proportional to aperture size $\times$ angular/bandwidth extent in wavelengths), and then **plunge super-exponentially to zero**.

**Logarithmic Stability Barrier & Information-Theoretic Impossibility for Neural Networks.** When $\sigma_i \asymp e^{-\beta i}$, doubling the number of recovered modes beyond $N_{\text{DoF}}$ requires SNR to grow **exponentially**, and worst-case reconstruction error decays only **logarithmically** in noise level: $\| \hat{x} - x_{\text{true}} \| = O\bigl(|\log \delta|^{-\eta}\bigr)$ (Colton & Kress 2019). By the **Data Processing Inequality**, any post-processing map $f_\theta(y^\delta)$—including an arbitrarily deep transformer or diffusion network—satisfies $I(x_{\text{sub-}\lambda}; f_\theta(y^\delta)) \le I(x_{\text{sub-}\lambda}; y^\delta) \approx 0$ for modes attenuated by $300\text{ dB}$ below the thermal noise floor $k_B T B$. **No architecture, training scale, or loss function can recover physical sub-wavelength geometry from bits that were physically extinguished before reaching the antenna.** Any crisp sub-wavelength silhouette rendered from a small Wi-Fi receiver is mathematically guaranteed to be synthesized from the network's training prior, not measured from the room.

### 4.3 Tikhonov Regularization, Morozov's Principle, and the Bayesian Posterior

To prevent $1/\sigma_i$ noise explosion, **Tikhonov regularization** (Tikhonov 1963) replaces naive inversion with a penalized least-squares variational problem:

$$x_\alpha^\delta = \arg\min_{x \in \mathcal{X}} \left\{ \|K x - y^\delta\|_{\mathcal{Y}}^2 + \alpha \|L x\|_{\mathcal{X}}^2 \right\}, \qquad \alpha > 0.$$

In standard form ($L = I$), the regularized solution admits an explicit spectral-filter expansion in the SVD of $K$:

$$x_\alpha^\delta = (K^* K + \alpha I)^{-1} K^* y^\delta = \sum_{i=1}^{\infty} \underbrace{\frac{\sigma_i^2}{\sigma_i^2 + \alpha}}_{\phi_\alpha(\sigma_i)}\, \frac{\langle y^\delta, u_i \rangle_{\mathcal{Y}}}{\sigma_i}\, v_i.$$

The filter factor $\phi_\alpha(\sigma_i) \in (0, 1)$ behaves transparently across scales:
- **Well-observed modes ($\sigma_i \gg \sqrt{\alpha}$):** $\phi_\alpha(\sigma_i) \approx 1$; the reconstruction trusts the sensor data.
- **Unobserved / nullspace modes ($\sigma_i \ll \sqrt{\alpha}$):** $\phi_\alpha(\sigma_i) \approx \sigma_i^2 / \alpha \to 0$; noise blowup is suppressed by shrinking unmeasured modes toward zero.

**Morozov's Discrepancy Principle (Morozov 1966).** Given a verified noise bound $\|y^\delta - K x_{\text{true}}\|_{\mathcal{Y}} \le \delta$, choose $\alpha > 0$ so that the data residual matches—and never undershoots—the noise floor:

$$\|K x_\alpha^\delta - y^\delta\|_{\mathcal{Y}} = \tau \delta, \qquad \tau > 1 \text{ (fixed safety constant)}.$$

Fitting a noisy RF observation tighter than $\delta$ is mathematically guaranteed to invert measurement noise.

**Bayesian Posterior Interpretation (Stuart 2010).** Under an additive Gaussian noise model $y^\delta \mid x \sim \mathcal{N}(K x, \sigma_e^2 I)$ and a Gaussian prior $x \sim \mathcal{N}(x_0, \mathcal{C}_0)$, the Maximum A Posteriori (MAP) estimator *is* generalized Tikhonov regularization with $\alpha L^* L = \sigma_e^2 \mathcal{C}_0^{-1}$, and the full posterior covariance is

$$\mathcal{C}_{\text{post}} = \left(\frac{1}{\sigma_e^2} K^* K + \mathcal{C}_0^{-1}\right)^{-1}.$$

Projecting onto any singular mode $v_i$ exposes the exact epistemic split between measurement and prior:
- Where $\sigma_i^2 / \sigma_e^2 \gg \lambda_i(\mathcal{C}_0^{-1})$, the posterior concentrates sharply around the measurement.
- Where $\sigma_i^2 / \sigma_e^2 \ll \lambda_i(\mathcal{C}_0^{-1})$ (e.g., all evanescent or out-of-aperture RF modes), **$\mathcal{C}_{\text{post}}$ equals the prior covariance $\mathcal{C}_0$**—the data contributed zero information!

Every regularized or machine-learned reconstruction therefore mixes **sensor evidence** and **prior injection** across different singular directions. Presenting a single point estimate without posterior uncertainty—or without abstaining on unidentifiable modes—hides where the radio stopped measuring and the prior took over.

---

## 5. Random Matrix Theory for High-Dimensional Spectrum and CSI Matrices

SeeFi's second core experiment ([CSI motion issue #1](../how-wifi-sensing-works.md)) asks a rigorously testable question: given a sliding time window of $n$ complex Wi-Fi CSI frames across $p$ subcarriers (or $p$ subcarrier–antenna channels), can a simple change statistic reliably distinguish physical fixture motion from a static baseline—with bounded false alarms per hour, miss rate, latency, and explicit abstention?

A subtle mathematical trap awaits anyone applying classical multivariate statistics to CSI matrices. On a 20 MHz 802.11n/ac link ($p = 56$ data subcarriers, or $p = 168$ across 3 antennas) sampled at 100 Hz over a 0.5–1.0 s sliding window ($n = 50\text{–}100$), the **dimension-to-sample aspect ratio $\gamma = p/n$ is $O(1)$** (commonly $\gamma \in [0.5, 3]$). In this high-dimensional regime, the sample covariance matrix $\hat{\mathbf{S}} = \frac{1}{n}\mathbf{Y}\mathbf{Y}^H$ is **not** a consistent estimator of the population covariance $\boldsymbol{\Sigma}$—its eigenvalues spread dramatically even for pure isotropic noise. **Random Matrix Theory (RMT)** (Marchenko & Pastur 1967; Couillet & Debbah 2011) characterizes this exact distortion, uncovers a fundamental signal-visibility phase transition, and yields principled Constant False-Alarm Rate (CFAR) thresholds.

### 5.1 The Marchenko–Pastur Law

Let $\mathbf{Y} = [\mathbf{y}_1, \dots, \mathbf{y}_n] \in \mathbb{C}^{p \times n}$ have i.i.d. complex circular Gaussian columns $\mathbf{y}_t \sim \mathcal{CN}(\mathbf{0}, \sigma^2 \mathbf{I}_p)$ (the pure isotropic noise null hypothesis $\mathcal{H}_0$), and form the sample covariance matrix

$$\hat{\mathbf{S}} = \frac{1}{n} \mathbf{Y}\mathbf{Y}^H \in \mathbb{C}^{p \times p}.$$

*(Note: when subtracting the empirical sample mean $\bar{\mathbf{y}} = \frac{1}{n}\sum_t \mathbf{y}_t$ to remove static baseline multipath, replace $n$ by the effective degrees of freedom $n_{\text{eff}} = n - 1$.)*

**Theorem 5.1 (Marchenko–Pastur Law; Marchenko & Pastur 1967).**
*As $p, n \to \infty$ with $p/n \to \gamma \in (0, \infty)$, the empirical eigenvalue distribution $\mu_{\hat{\mathbf{S}}} = \frac{1}{p}\sum_{i=1}^p \delta_{\lambda_i(\hat{\mathbf{S}})}$ converges almost surely (weakly) to the deterministic Marchenko–Pastur distribution:*

$$d\mu_{\text{MP},\gamma}(x) = \left(1 - \frac{1}{\gamma}\right)_+ \delta_0(dx) + \frac{\sqrt{(\lambda_+ - x)(x - \lambda_-)}}{2\pi\,\sigma^2\,\gamma\, x}\,\mathbf{1}_{[\lambda_-, \lambda_+]}(x)\,dx,$$

*where $(u)_+ = \max(u, 0)$ and the support edges of the noise bulk are*

$$\lambda_- = \sigma^2\bigl(1 - \sqrt{\gamma}\bigr)^2, \qquad \lambda_+ = \sigma^2\bigl(1 + \sqrt{\gamma}\bigr)^2.$$

**Concrete Numerical Sanity Check for CSI.** Suppose $p = 56$ subcarriers are observed for $n = 56$ packets ($\gamma = 1$) under **pure zero-motion white noise** with true variance $\sigma^2$ along every direction. Classical intuition expects all sample eigenvalues near $\sigma^2$. Instead, Marchenko–Pastur spreads the eigenvalues across $[0,\, 4\sigma^2]$: the leading sample eigenvalue sits near **$\lambda_1 \approx 4\sigma^2$ (+6.0 dB above the true noise variance!)**. A naive PCA motion detector that flags $\lambda_1 / \sigma^2 > 2$ as "coherent motion" will trigger continuously on a completely dead room.

### 5.2 The Baik–Ben Arous–Péché (BBP) Phase Transition

Now introduce a real physical motion perturbation into the room—say, a moving mechanical fixture inducing a rank-1 coherent channel perturbation along a unit subcarrier signature $\mathbf{u} \in \mathbb{C}^p$ ($\|\mathbf{u}\|_2 = 1$) with excess signal-to-noise power ratio $\theta > 0$. This yields the **spiked population covariance model**:

$$\boldsymbol{\Sigma} = \sigma^2\bigl(\mathbf{I}_p + \theta\,\mathbf{u}\mathbf{u}^H\bigr).$$

When does this real physical motion actually separate from the Marchenko–Pastur noise bulk?

**Theorem 5.2 (BBP Phase Transition & Eigenvector Alignment; Baik, Ben Arous, & Péché 2005; Paul 2007; Benaych-Georges & Nadakuditi 2011).**
*Let $\hat{\mathbf{S}} = \frac{1}{n}\mathbf{Y}\mathbf{Y}^H$ with i.i.d. columns $\mathbf{y}_t \sim \mathcal{CN}(\mathbf{0}, \boldsymbol{\Sigma})$ and $p/n \to \gamma \in (0, \infty)$. There exists a sharp critical SNR threshold **$\theta_c = \sqrt{\gamma}$** governing both the largest sample eigenvalue $\lambda_1(\hat{\mathbf{S}})$ and its leading sample eigenvector $\hat{\mathbf{u}}_1$:*

1. **Largest eigenvalue limit:**
   $$\lambda_1(\hat{\mathbf{S}}) \xrightarrow{\text{a.s.}} \begin{cases} \sigma^2\bigl(1 + \sqrt{\gamma}\bigr)^2 = \lambda_+ & \text{if } \theta \le \sqrt{\gamma} \quad (\text{subcritical}), \\[8pt] \sigma^2(1 + \theta)\!\left(1 + \dfrac{\gamma}{\theta}\right) > \lambda_+ & \text{if } \theta > \sqrt{\gamma} \quad (\text{supercritical}). \end{cases}$$

2. **Leading eigenvector alignment:**
   $$\bigl|\langle \hat{\mathbf{u}}_1, \mathbf{u} \rangle\bigr|^2 \xrightarrow{\text{a.s.}} \begin{cases} 0 & \text{if } \theta \le \sqrt{\gamma}, \\[8pt] \dfrac{1 - \gamma / \theta^2}{1 + \gamma / \theta} & \text{if } \theta > \sqrt{\gamma}. \end{cases}$$

3. **Asymptotic fluctuations:**
   - For $\theta < \sqrt{\gamma}$, $\lambda_1(\hat{\mathbf{S}})$ sticks to the noise edge $\lambda_+$ and fluctuates on the **$O(n^{-2/3})$** scale according to the **exact same Tracy–Widom $F_2$ law as pure noise** ($\theta = 0$).
   - For $\theta > \sqrt{\gamma}$, $\lambda_1(\hat{\mathbf{S}})$ separates strictly above $\lambda_+$ and fluctuates on the **$O(n^{-1/2})$** scale as a Gaussian.

**Two Fundamental Engineering Consequences for SeeFi Issue #1:**

1. **Mathematical proof that "no change detected" $\neq$ "quiet or empty room."** Whenever real physical motion produces an excess covariance spike in the subcritical band $0 < \theta \le \sqrt{p/n}$, the leading sample eigenvalue remains glued to the pure-noise bulk edge $\lambda_+$ with identical Tracy–Widom fluctuations, and the leading sample eigenvector becomes asymptotically orthogonal to the true motion vector $\mathbf{u}$. **No spectrally invariant detector can distinguish that real motion from pure noise.** This provides a rigorous statistical theorem backing SeeFi's refusal ([README](../../README.md), [research.md](../research.md)) to equate *no change detected* with *empty* or *still*.
2. **Exact latency-vs-detectability frontier.** Shortening the sliding window $n$ lowers detection latency (an explicit Issue #1 metric), *but* increases $\gamma = p/n$ and raises the BBP invisibility floor $\theta_c = \sqrt{p/n}$! Conversely, lengthening $n$ lowers $\theta_c$, *until* the window exceeds the coherence duration of the moving fixture or slow environmental drift violates stationarity. For example, with $p = 56$ subcarriers:
   - At $n = 28$ packets ($\gamma = 2$), a motion mode must exceed $\theta_c = \sqrt{2} \approx +1.5\text{ dB}$ total array SNR just to breach the noise edge;
   - At $n = 224$ packets ($\gamma = 0.25$), the visibility horizon drops to $\theta_c = 0.5$ ($-3.0\text{ dB}$), at $8\times$ the integration latency.

### 5.3 Tracy–Widom Edge Fluctuations and Principled CFAR Thresholding

Under $\mathcal{H}_0$, the finite-sample fluctuations of $\lambda_1(\hat{\mathbf{S}})$ around $\lambda_+$ are governed by the **Tracy–Widom distribution** (Tracy & Widom 1994, 1996; Johansson 2000; Johnstone 2001):

- **Complex I/Q CSI matrices** ($\mathbf{Y} \in \mathbb{C}^{p \times n}$, Dyson index $\beta = 2$): governed by **$F_2$** (Gaussian/Laguerre Unitary Ensemble).
- **Real amplitude-only CSI matrices** ($|\mathbf{H}| \in \mathbb{R}^{p \times n}$, Dyson index $\beta = 1$, common on chipsets with uncalibrated phase): governed by **$F_1$** (Laguerre Orthogonal Ensemble, with wider tails!).

**Theorem 5.3 (Tracy–Widom Edge Scaling; Johansson 2000; El Karoui 2006).**
*Under $\mathcal{H}_0$ ($\mathbf{y}_t \stackrel{\text{i.i.d.}}{\sim} \mathcal{CN}(\mathbf{0}, \sigma^2 \mathbf{I}_p)$), as $p, n \to \infty$ with $p/n \to \gamma \in (0, \infty)$,*

$$\frac{n\,\lambda_1(\hat{\mathbf{S}}) / \sigma^2 - \mu_{p,n}}{s_{p,n}} \xrightarrow{d} W_2 \sim F_2,$$

*with leading-order centering and scaling parameters*

$$\mu_{p,n} = \left(\sqrt{n} + \sqrt{p}\right)^2, \qquad s_{p,n} = \left(\sqrt{n} + \sqrt{p}\right)\left(\frac{1}{\sqrt{n}} + \frac{1}{\sqrt{p}}\right)^{1/3}.$$

*Moreover, El Karoui (2006) proved an explicit finite-sample Kolmogorov error rate of $O\bigl(\min(p, n)^{-2/3}\bigr)$ using half-integer shifted effective dimensions, demonstrating rapid accuracy even for moderate $p, n \sim 30\text{–}100$.*

#### Eliminating Unknown Noise Variance $\sigma^2$: The Scale-Invariant GLRT

In real SDR and Wi-Fi receivers, the noise power $\sigma^2$ is **unknown and time-varying** due to Automatic Gain Control (AGC) steps, thermal drift, and ambient interference. Using the **Normalized Largest Eigenvalue / Generalized Likelihood Ratio Test (GLRT)** statistic (Zeng & Liang 2009; Bianchi, Debbah, Maïda, & Najim 2011) cancels $\sigma^2$ identically:

$$T_{\text{GLRT}} := \frac{\lambda_1(\hat{\mathbf{S}})}{\frac{1}{p}\operatorname{tr}(\hat{\mathbf{S}})}.$$

Because the sample-mean eigenvalue $\frac{1}{p}\operatorname{tr}(\hat{\mathbf{S}}) = \sigma^2 + O_p\bigl((np)^{-1/2}\bigr) = \sigma^2 + O_p(n^{-1})$ converges strictly faster than the $O(n^{-2/3})$ Tracy–Widom fluctuations of the numerator, Slutsky's theorem guarantees that under $\mathcal{H}_0$ (Bianchi, Debbah, Maïda, & Najim 2011):

$$\frac{n\,T_{\text{GLRT}} - \mu_{p,n}}{s_{p,n}} \xrightarrow{d} W_2 \sim F_2.$$

Given a per-window target false-alarm probability $\alpha_{\text{FA}}$ (derived directly from Issue #1's allowed **false alarms per hour** budget), the analytical CFAR threshold is

$$\tau(\alpha_{\text{FA}}) = \frac{\mu_{p,n} + s_{p,n}\, F_2^{-1}(1 - \alpha_{\text{FA}})}{n}.$$

Because the complex unitary ensemble ($F_2$, $\beta = 2$) is shifted left of the real orthogonal ensemble ($F_1$, $\beta = 1$) and has a strictly lighter right tail, matching the threshold table to the signal representation is critical:

| Ensemble / CSI Field | Dyson Index $\beta$ | Mean | Std. Dev. | $95\%$ Quantile $F_\beta^{-1}(0.95)$ | $99\%$ Quantile $F_\beta^{-1}(0.99)$ |
|---|---|---|---|---|---|
| **Real amplitude-only CSI** ($F_1$) | $\beta = 1$ | $-1.2065$ | $1.2680$ | $+0.9793$ | $+2.0233$ |
| **Complex phase-coherent CSI** ($F_2$) | $\beta = 2$ | $-1.7711$ | $0.9018$ | $-0.2325$ | $+0.4776$ |

Applying complex $F_2$ quantiles to a real amplitude-only CSI matrix $|\mathbf{H}|$ dramatically underestimates the null tail and inflates false alarms well above $\alpha_{\text{FA}}$. In practice, `seefi-core` should compute or embed verified Painlevé II quadrature quantiles rather than Gaussian approximations. For complementary low-rank singular-value denoising under unknown noise scale, Gavish & Donoho (2014) likewise provide the exact asymptotically optimal hard singular-value threshold $\tau_{\text{GD}} = \omega(\gamma)\cdot s_{\text{med}}$ scaled by the median singular value of $\mathbf{Y}$ (reducing to $\frac{4}{\sqrt{3}}\sqrt{n}\,\sigma$ for square matrices $\gamma = 1$ with known $\sigma$).

#### Critical Practical Caveat: Colored Null Covariances in Real Wi-Fi CSI

**Never apply white-noise MP/TW thresholds blindly to raw indoor CSI.** Static indoor Wi-Fi subcarriers are strongly correlated across frequency (frequency-selective channel coherence, receiver front-end filters) and across time (carrier/sampling frequency offset drift, AGC jitter). Consequently, the static-room null covariance is colored ($\boldsymbol{\Sigma}_0 \neq \sigma^2 \mathbf{I}_p$), which pushes the null largest eigenvalue well above $\lambda_+$.

To use RMT honestly in SeeFi Issue #1, one must combine **either or both** of:
1. **Baseline whitening** $\tilde{\mathbf{y}}_t = \hat{\boldsymbol{\Sigma}}_0^{-1/2}(\mathbf{y}_t - \hat{\boldsymbol{\mu}}_0)$ estimated from a dedicated, chronologically separate quiet-room calibration session—recognizing that finite calibration size $n_0$ replaces the Wishart ensemble with a **high-dimensional Fisher ($F$-matrix / Jacobi) ensemble** (Johnstone 2008) whose edge shifts further right when $n_0 / p$ is modest; and
2. **Empirical threshold qualification** on complete held-out negative-control sessions (empty room, stationary object, running fan, changed traffic, packet loss), measuring empirical false alarms per hour directly as mandated by [research.md](../research.md) and [how-wifi-sensing-works.md](../how-wifi-sensing-works.md).

---

## 6. Direct Mathematical Invariants for SeeFi

Translating Sections 1–5 into concrete engineering rules for `seefi-core` (the shared Rust core powering both CLI replay and future desktop UI):

### 6.1 Algorithmic Governance Matrix

| Mathematical Primitive | Status in `seefi-core` | Mathematical Justification |
|---|---|---|
| **Oversampled Windowed STFT / Welch PSD** ($ab < 1$, smooth window e.g. Hann / Blackman–Harris) | **Approved Default (Issue #2)** | Escapes Balian–Low leakage ($ab < 1$); strictly $\ge 0$; zero midpoint ghosts between disjoint emitters; truthful relative power scaling. |
| **Explicit Acquisition-Gap Preservation** (render blank time bands, never interpolate/extrapolate across drops) | **Mandatory Invariant** | Missing-data extrapolation is severely ill-posed (Slepian–Pollak exponential singular-value collapse); any filled pixels invent unmeasured samples. |
| **Scale-Invariant GLRT / Leading-Eigenvalue Change Detector + Empirical Holdout Calibration** | **Approved Candidate Baseline (Issue #1)** | Cancels AGC noise-level drift ($\sigma^2$); directly connects window length $n$ to the BBP blind-spot threshold $\theta_c = \sqrt{p/n}$ and Tracy–Widom CFAR scaling (subject to whitening / held-out negative controls). |
| **CWT / Scalogram** | **Gated Diagnostic (CSI Doppler only)** | Constant-$Q$ tiling matches multi-scale Doppler motion (0.1–100 Hz), but distorts uniform-RBW RF spectrum bands. |
| **Synchrosqueezing (SST) / Reassignment** | **Gated Offline Diagnostic Only** | Phase-derivative division explodes at low SNR and misrepresents broadband OFDM modulation as narrowband tones. |
| **MUSIC / ESPRIT (+ FBSS)** | **Gated Offline Diagnostic Only** | Pseudospectrum is not power; coherent indoor multipath drops $\operatorname{rank}(\mathbf{P})$ to $1$; FBSS sacrifices $\frac{1}{3}$–$\frac{1}{2}$ of aperture; colored noise breaks AIC/MDL; subspace swaps create catastrophic outlier cliffs. |
| **Wigner–Ville (WVD) & Cohen's Class RID** | **Rejected for RF Waterfalls** | Guaranteed $\binom{K}{2}$ oscillatory ghost cross-terms at midpoints with $2\times$ peak amplitude; fabricates phantom emitters in quiet channels. |
| **$\ell_1$ / LASSO / Atomic Norm / Learned Neural Super-Resolution** | **Rejected for Live Default Spectrum or Unqualified Spatial Maps** | Structurally forces crisp sparse spikes from pure noise or dense diffuse multipath; cannot overcome evanescent ($e^{-\kappa z}$) or finite-aperture ($N_{\text{DoF}}$) information destruction. |

### 6.2 Core Mathematical Invariants for Implementation

1. **No Phantom Cross-Terms Invariant (Issue #2):** Default waterfall frames in `seefi-core` must arise from linear, nonnegative time-frequency energy operators (oversampled windowed STFT / Welch periodograms). Any nonlinear or bilinear transform introduced later for offline diagnostics must carry an explicit non-default badge and never share the dB power color bar.
2. **Truthful Operator-Units Invariant (Issue #2):** Only calibrated linear power estimates may carry physical power units (`dBm/Hz`, `dBm`); uncalibrated receiver levels must be labeled `dBFS` / relative level; subspace pseudospectra (`P_MUSIC`) and statistical test scores (`T_GLRT`) must never be plotted on a power scale.
3. **No Sub-Noise-Floor Extrapolation Invariant (Issues #1 & #2):** Consistent with Morozov's discrepancy principle and the Slepian–Pollak / Helmholtz decay limits, `seefi-core` must never inpaint missing time intervals, extrapolate frequency bins beyond captured bandwidth, or render sub-wavelength spatial outlines from a single uncalibrated receiver.
4. **BBP Abstention & Asymmetry Invariant (Issue #1):** Every CSI motion pipeline must expose its effective aspect ratio $\gamma = p / n_{\text{eff}}$, whitening/calibration provenance, and a three-valued output contract (`change detected` / `no change detected` / `unavailable`). Because physical motion with $\theta \le \sqrt{\gamma}$ is asymptotically indistinguishable from noise, `no change detected` must never be relabeled `empty` or `stationary`.
5. **Complex vs. Real Ensemble Invariant (Issue #1):** Any analytical RMT threshold in `seefi-core` must explicitly match the data field—Tracy–Widom $F_2$ for complex phase-coherent CSI, $F_1$ for real amplitude-only CSI—and treat analytical RMT thresholds as *initial parameterizations* to be verified against empirical false-alarm-per-hour rates on held-out negative-control sessions.

---

## 7. Open Mathematical Questions for SeeFi

1. **Finite-Sample Whitened Fisher ($F$-Matrix) Calibration under Correlated Indoor CSI (Issue #1):**
   When static-room CSI covariance $\boldsymbol{\Sigma}_0$ is estimated from $n_0$ finite calibration frames rather than known exactly, the whitened sample covariance $\hat{\boldsymbol{\Sigma}}_0^{-1/2}\hat{\mathbf{S}}\hat{\boldsymbol{\Sigma}}_0^{-1/2}$ follows a high-dimensional **Fisher ($F$-matrix / Jacobi) ensemble** (Johnstone 2008), whose upper spectral edge shifts outward significantly unless $n_0 \gg p$, and residual temporal correlation (AR(1) phase/clock drift) further inflates the edge. *What minimum calibration-to-dimension ratio $n_0 / p$, shrinkage estimator (e.g., Ledoit & Wolf 2004), and temporal decimation are required on real owned-hardware CSI captures before RMT edge predictions agree with empirical false-alarm-per-hour curves?*

2. **Non-Simultaneous Swept-Spectrum Time-Frequency Sampling Bounds (Issue #2 — HackRF Pro):**
   A stepped wideband sweep (e.g., HackRF Pro hopping 20 MHz segments across 2.4–2.5 GHz) does not sample a simultaneous Gabor frame; it implements a **sheared, non-uniform time-frequency sampling operator** where distinct frequencies are observed at staggered timestamps. *How should `seefi-core` mathematically bound the miss probability and temporal aliasing of short RF bursts (e.g., 100 $\mu$s–2 ms 802.11 frames or 625 $\mu$s BLE hops) as a function of sweep dwell time and revisit period, and encode non-simultaneity directly in the replay metadata?*

3. **Multi-Scale Sequential Detection vs. the BBP Latency–Visibility Tradeoff (Issue #1):**
   A single sliding window $n$ locks in a rigid tradeoff between detection delay and the BBP invisibility floor $\theta_c = \sqrt{p/n}$, while overly long windows wash out transient fixture motions and incur non-stationary environmental drift. *Can a dyadic multi-scale bank of GLRT covariance windows (e.g., $n \in \{32, 64, 128, 256\}$) with principled sequential false-alarm control (Bonferroni / Page-CUSUM across scales) strictly dominate any fixed-window baseline on held-out controlled lab sessions without inflating abstention or false-alarm rates?*

---

## References

### Harmonic Analysis & Time-Frequency Theory
- Auger, F., & Flandrin, P. (1995). Improving the readability of time-frequency and time-scale representations by the reassignment method. *IEEE Transactions on Signal Processing*, 43(5), 1068–1089.
- Balian, R. (1981). Un principe d'incertitude fort en théorie du signal ou en mécanique quantique. *Comptes Rendus de l'Académie des Sciences, Série II*, 292(20), 1357–1362.
- Benedetto, J. J., Heil, C., & Walnut, D. F. (1994). Differentiation and the Balian–Low theorem. *Journal of Fourier Analysis and Applications*, 1(4), 355–402.
- Choi, H.-I., & Williams, W. J. (1989). Improved time-frequency representation of multicomponent signals using exponential kernels. *IEEE Transactions on Acoustics, Speech, and Signal Processing*, 37(6), 862–871.
- Cohen, L. (1989). Time-frequency distributions—A review. *Proceedings of the IEEE*, 77(7), 941–981.
- Cohen, L. (1995). *Time-Frequency Analysis*. Prentice Hall.
- Daubechies, I. (1992). *Ten Lectures on Wavelets*. SIAM.
- Daubechies, I., Lu, J., & Wu, H.-T. (2011). Synchrosqueezed wavelet transforms: An empirical mode decomposition-like tool. *Applied and Computational Harmonic Analysis*, 30(2), 243–261.
- Gabor, D. (1946). Theory of communication (Part 1: The analysis of information). *Journal of the Institution of Electrical Engineers — Part III: Radio and Communication Engineering*, 93(26), 429–441.
- Gröchenig, K. (2001). *Foundations of Time-Frequency Analysis*. Birkhäuser.
- Hudson, R. L. (1974). When is the Wigner quasi-probability density non-negative? *Reports on Mathematical Physics*, 6(2), 249–252.
- Low, F. (1985). Complete sets of wave packets. In C. DeTar et al. (Eds.), *A Passion for Physics — Essays in Honor of Geoffrey Chew* (pp. 17–22). World Scientific.
- Mallat, S. (2008). *A Wavelet Tour of Signal Processing: The Sparse Way* (3rd ed.). Academic Press.
- Ville, J. (1948). Théorie et applications de la notion de signal analytique. *Câbles et Transmission*, 2(A1), 61–74.
- Wigner, E. P. (1932). On the quantum correction for thermodynamic equilibrium. *Physical Review*, 40(5), 749–759.

### Subspace Super-Resolution & Array Processing
- Pillai, S. U., & Kwon, B. H. (1989). Forward/backward spatial smoothing techniques for coherent signal identification. *IEEE Transactions on Acoustics, Speech, and Signal Processing*, 37(1), 8–15.
- Roy, R., & Kailath, T. (1989). ESPRIT—Estimation of signal parameters via rotational invariance techniques. *IEEE Transactions on Acoustics, Speech, and Signal Processing*, 37(7), 984–995.
- Schmidt, R. O. (1986). Multiple emitter location and signal parameter estimation. *IEEE Transactions on Antennas and Propagation*, 34(3), 276–280.
- Shan, T.-J., Wax, M., & Kailath, T. (1985). On spatial smoothing for direction-of-arrival estimation of coherent signals. *IEEE Transactions on Acoustics, Speech, and Signal Processing*, 33(4), 806–811.
- Thomas, J. K., Scharf, L. L., & Tufts, D. W. (1995). The probability of a subspace swap in the SVD. *IEEE Transactions on Signal Processing*, 43(3), 730–736.
- Wax, M., & Kailath, T. (1985). Detection of signals by information theoretic criteria. *IEEE Transactions on Acoustics, Speech, and Signal Processing*, 33(2), 387–392.

### Compressed Sensing & Off-Grid Super-Resolution
- Antun, V., Renna, F., Poon, C., Adcock, B., & Hansen, A. C. (2020). On instabilities of deep learning in image reconstruction and the potential costs of AI. *Proceedings of the National Academy of Sciences (PNAS)*, 117(48), 30088–30095.
- Cai, T. T., & Zhang, A. R. (2014). Sparse representation of a polytope and recovery of sparse signals and low-rank matrices. *IEEE Transactions on Information Theory*, 60(1), 122–132.
- Candès, E. J. (2008). The restricted isometry property and its implications for compressed sensing. *Comptes Rendus Mathematique*, 346(9–10), 589–592.
- Candès, E. J., & Fernandez-Granda, C. (2014). Towards a mathematical theory of super-resolution. *Communications on Pure and Applied Mathematics*, 67(6), 906–956.
- Candès, E. J., Romberg, J. K., & Tao, T. (2006). Robust uncertainty principles: Exact signal reconstruction from highly incomplete frequency information. *IEEE Transactions on Information Theory*, 52(2), 489–509.
- Chen, S. S., Donoho, D. L., & Saunders, M. A. (2001). Atomic decomposition by basis pursuit. *SIAM Review*, 43(1), 129–159. (Originally published in *SIAM Journal on Scientific Computing*, 20(1), 33–61, 1998.)
- Chi, Y., Scharf, L. L., Pezeshki, A., & Calderbank, A. R. (2011). Sensitivity to basis mismatch in compressed sensing. *IEEE Transactions on Signal Processing*, 59(5), 2182–2195.
- Donoho, D. L. (2006). Compressed sensing. *IEEE Transactions on Information Theory*, 52(4), 1289–1306.
- Donoho, D. L., & Elad, M. (2003). Optimally sparse representation in general (nonorthogonal) dictionaries via $\ell_1$ minimization. *Proceedings of the National Academy of Sciences (PNAS)*, 100(5), 2197–2202.
- Tang, G., Bhaskar, B. N., Shah, P., & Recht, B. (2013). Compressed sensing off the grid. *IEEE Transactions on Information Theory*, 59(11), 7465–7490.
- Tibshirani, R. (1996). Regression shrinkage and selection via the lasso. *Journal of the Royal Statistical Society: Series B (Methodological)*, 58(1), 267–288.

### Operator Theory & Ill-Posed Inverse Problems
- Bucci, O. M., & Franceschetti, G. (1989). On the degrees of freedom of scattered fields. *IEEE Transactions on Antennas and Propagation*, 37(7), 918–926.
- Colton, D., & Kress, R. (2019). *Inverse Acoustic and Electromagnetic Scattering Theory* (4th ed.). Springer.
- Engl, H. W., Hanke, M., & Neubauer, A. (1996). *Regularization of Inverse Problems*. Kluwer Academic Publishers.
- Hadamard, J. (1902). Sur les problèmes aux dérivées partielles et leur signification physique. *Princeton University Bulletin*, 13, 49–52.
- Hansen, P. C. (1990). The discrete Picard condition for discrete ill-posed problems. *BIT Numerical Mathematics*, 30(4), 658–672.
- Hansen, P. C. (1998). *Rank-Deficient and Discrete Ill-Posed Problems: Numerical Aspects of Linear Inversion*. SIAM.
- Hansen, P. C. (2010). *Discrete Inverse Problems: Insight and Algorithms*. SIAM.
- Morozov, V. A. (1966). On the solution of functional equations by the method of regularization. *Doklady Akademii Nauk SSSR*, 167(3), 510–512. (English trans. *Soviet Mathematics Doklady*, 7, 414–417.)
- Natterer, F. (2001). *The Mathematics of Computerized Tomography*. SIAM. (Originally published 1986.)
- Slepian, D., & Pollak, H. O. (1961). Prolate spheroidal wave functions, Fourier analysis and uncertainty—I. *The Bell System Technical Journal*, 40(1), 43–63.
- Stuart, A. M. (2010). Inverse problems: A Bayesian perspective. *Acta Numerica*, 19, 451–559.
- Tikhonov, A. N. (1963). Solution of incorrectly formulated problems and the regularization method. *Soviet Mathematics Doklady*, 4, 1035–1038.

### Random Matrix Theory & High-Dimensional Detection
- Baik, J., Ben Arous, G., & Péché, S. (2005). Phase transition of the largest eigenvalue for nonnull complex sample covariance matrices. *The Annals of Probability*, 33(5), 1643–1697.
- Benaych-Georges, F., & Nadakuditi, R. R. (2011). The eigenvalues and eigenvectors of finite, low rank perturbations of large random matrices. *Advances in Mathematics*, 227(1), 494–521.
- Bianchi, P., Debbah, M., Maïda, M., & Najim, J. (2011). Performance of statistical tests for single-source detection using random matrix theory. *IEEE Transactions on Information Theory*, 57(4), 2400–2419.
- Couillet, R., & Debbah, M. (2011). *Random Matrix Methods for Wireless Communications*. Cambridge University Press.
- El Karoui, N. (2006). A rate of convergence result for the largest eigenvalue of complex white Wishart matrices. *The Annals of Probability*, 34(6), 2077–2117.
- Gavish, M., & Donoho, D. L. (2014). The optimal hard threshold for singular values is $4/\sqrt{3}$. *IEEE Transactions on Information Theory*, 60(8), 5040–5053.
- Johansson, K. (2000). Shape fluctuations and random matrices. *Communications in Mathematical Physics*, 209(2), 437–476.
- Johnstone, I. M. (2001). On the distribution of the largest eigenvalue in principal components analysis. *The Annals of Statistics*, 29(2), 295–327.
- Johnstone, I. M. (2008). Multivariate analysis and Jacobi ensembles: Largest eigenvalue, Tracy–Widom limits and rates of convergence. *The Annals of Statistics*, 36(6), 2638–2716.
- Ledoit, O., & Wolf, M. (2004). A well-conditioned estimator for large-dimensional covariance matrices. *Journal of Multivariate Analysis*, 88(2), 365–411.
- Marchenko, V. A., & Pastur, L. A. (1967). Distribution of eigenvalues for some sets of random matrices. *Mathematics of the USSR-Sbornik*, 1(4), 457–483. (Translated from *Matematicheskii Sbornik*, 72(114):4, 507–536.)
- Paul, D. (2007). Asymptotics of sample eigenstructure for a large dimensional spiked covariance model. *Statistica Sinica*, 17(4), 1617–1642.
- Tracy, C. A., & Widom, H. (1994). Level-spacing distributions and the Airy kernel. *Communications in Mathematical Physics*, 159(1), 151–174.
- Tracy, C. A., & Widom, H. (1996). On orthogonal and symplectic matrix ensembles. *Communications in Mathematical Physics*, 177(3), 727–754.
- Zeng, Y., & Liang, Y.-C. (2009). Eigenvalue-based spectrum sensing algorithms for cognitive radio. *IEEE Transactions on Communications*, 57(6), 1784–1793.
