# Cyclostationary Spectrum Sensing, Random-Matrix Blind Detection, RF Transmitter Fingerprinting, and Passive Bistatic Radar Architecture

> **Epistemic Status & Scope**
> - **Status:** Foundational statistical signal-processing, random-matrix theory, physical-layer hardware security, and passive-radar architecture monograph (**design stage & analytical specification**, December 2026). **Zero** live HackRF Pro cyclostationary captures, commodity Wi-Fi RF fingerprinting trials, or dual-channel coherent Passive Wi-Fi Radar (PWR) hardware measurements are reported here.
> - **Quantitative Provenance:** Every table entry, threshold, SNR wall, cyclic autocorrelation coefficient, and computational FLOP budget in this monograph is an **exact closed-form analytical evaluation** (using $c = 299\,792\,458\text{ m/s}$, IEEE Std 802.11-2020 OFDM timing, and published Painlevé II Tracy–Widom / chi-squared / Saleh constitutive parameters) or an **explicitly cited peer-reviewed empirical benchmark**.
> - **Sign & Notation Convention:** Consistent with [01-rf-channel-physics-and-inverse-limits.md](01-rf-channel-physics-and-inverse-limits.md), [06-mathematics-time-frequency-and-inverse-theory.md](06-mathematics-time-frequency-and-inverse-theory.md), [12-array-signal-processing-music-esprit-and-ftm.md](12-array-signal-processing-music-esprit-and-ftm.md), and [13-rf-holography-sar-and-passive-bistatic-radar.md](13-rf-holography-sar-and-passive-bistatic-radar.md), we use the RF engineering time-harmonic convention $e^{+j\omega t}$ ($j = \sqrt{-1}$), circular complex Gaussian noise $\mathcal{CN}(0, \sigma_w^2)$ with independent real/imaginary parts $\mathcal{N}(0, \sigma_w^2/2)$, and distinguish **Cyclic Autocorrelation** $R_x^\alpha(\tau)$ cleanly from the **Radar Cross-Ambiguity Function** $\chi(\tau, f_D)$ to prevent symbol collision across Sections 3 and 5.
> - **Strict Privacy-by-Design Exclusion:** Section 4 derives the exact physics of RF Transmitter Fingerprinting (RFF) and demonstrates why Layer-2 MAC randomization does not erase Layer-0 hardware signatures in controlled conditions—and why environmental drift breaks lab classifiers in the wild. In strict compliance with [04-statistical-detection-and-evaluation.md](04-statistical-detection-and-evaluation.md) (§5) and [repo_check.rs](../../crates/seefi-cli/src/repo_check.rs), SeeFi **architecturally prohibits** device-instance fingerprinting, MAC deanonymization, covert person tracking, and vital-sign extraction. Cyclostationary sensing in SeeFi is restricted exclusively to **PHY protocol-class detection** (e.g., 802.11 OFDM cyclic-prefix periodicity vs. stationary noise), and Wave 18 Mode 7 targets **calibrated non-human mechanical fixtures** inside consented lab spaces.

---

## 0. Purpose, Continuity, and Architectural Bridge Across SeeFi

Across SeeFi's existing pure-Rust, zero-external-dependency (`#![forbid(unsafe_code)]`) instrument stack ([lib.rs](../../crates/seefi-core/src/lib.rs), [10-language-stack-and-minimal-dependency-architecture.md](10-language-stack-and-minimal-dependency-architecture.md)), three distinct measurement regimes collide with a single deep statistical reality: **real low-cost RF receivers never know their exact thermal noise variance $\sigma_w^2$**.

1. **Track 1 — Stepped-Sweep SDR Spectrum Replay ([hackrf_sweep.rs](../../crates/seefi-core/src/hackrf_sweep.rs), [units.rs](../../crates/seefi-core/src/units.rs)):** Uncalibrated HackRF Pro sweeps live in `UncalibratedDbfsRel`, where LNA/VGA gain-step tolerances, temperature drift, 8-bit quantization noise floor shifts, and ambient ISM noise fluctuations impose $\pm 1\text{--}2\text{ dB}$ of noise-power uncertainty—triggering the **Tandra–Sahai SNR Wall** (Section 1) that prevents scalar radiometric energy detection from ever reliably sensing weak signals below $\sim -3\text{ to }0\text{ dB}$ SNR regardless of averaging time.
2. **Track 2 — Frozen Non-ML Wi-Fi CSI Motion Detection ([csi_detectors.rs](../../crates/seefi-core/src/csi_detectors.rs)):** Baseline B2 (`b2-rmt-eigen`) already computes the scale-invariant leading-eigenvalue ratio $\lambda_1 / \bar{\lambda}$ across $p = 12$ NBVI-selected subcarriers over $n = 64$ frames using a zero-dependency pure-Rust cyclic Jacobi eigensolver. Section 2 derives the exact **Random Matrix Theory (RMT)** Marchenko–Pastur, Tracy–Widom $F_1 / F_2$, Zeng–Liang MME, and Roy's Largest Root GLRT theory proving *why* eigenvalue ratios smash the scalar SNR wall—and precisely where colored noise imposes a secondary anisotropy wall.
3. **Sub-Thermal Protocol Sensing & Hardware Privacy Boundaries:** Section 3 proves how **Cyclostationary Feature Detection (CFD)** exploits IEEE 802.11 OFDM cyclic-prefix periodicity ($T_u = 3.2\,\mu\text{s}$, $T_{\text{sym}} = 4.0\,\mu\text{s}$, cycle frequencies $\alpha_k = 250k\text{ kHz}$) to penetrate **$-12\text{ to }-18\text{ dB}$ below the thermal noise floor** even under arbitrary unknown *colored* stationary noise. Section 4 then establishes the electromagnetic physics of **RF Transmitter Fingerprinting (RFF)**—proving both its privacy threat against MAC randomization and its real-world thermal/multipath fragility—to anchor SeeFi's compile-time and repository-level privacy exclusions.
4. **Wave 18 Mode 7 — Passive Bistatic Wi-Fi Radar (`crates/seefi-core/src/radar.rs` & `crates/seefi-core/src/scene_radar.rs`):** Extending the passive-radar theory introduced in [13-rf-holography-sar-and-passive-bistatic-radar.md](13-rf-holography-sar-and-passive-bistatic-radar.md) (§4) into a complete zero-dependency pure-Rust engineering specification, Section 5 delivers the exact lifted Hermitian Cholesky `ECA` clutter canceller, Batch-FFT `CAF` engine, iterative Högbom/Kulpa `CLEAN` weak-target unmasker, Chen–Boulic–Thalmann mechanical Micro-Doppler `STFT` pipeline, 3D+HUD visual specification, and **6 mandatory automated verification gates (`seefi radar-verify`)**.

---

## 1. Fundamental Limits of Radiometric Energy Detection and the SNR Wall

### 1.1 Exact Urkowitz (1967) Chi-Squared ROC Analysis

Consider a complex circular baseband observation vector $\mathbf{y} = [y[0], y[1], \dots, y[N-1]]^T \in \mathbb{C}^N$ sampled at complex rate $f_s = B$ over dwell duration $T = N / B$ (time–bandwidth product $N = BT$ complex degrees of freedom, equivalent to $2BT$ real Nyquist degrees of freedom). Classical radiometric spectrum sensing tests the binary hypothesis pair (Urkowitz, 1967; Kay, 1998):

$$
\begin{aligned}
\mathcal{H}_0 &: \quad y[n] = w[n], & n = 0, \dots, N-1, \\
\mathcal{H}_1 &: \quad y[n] = s[n] + w[n], & n = 0, \dots, N-1,
\end{aligned}
$$

where $w[n] \stackrel{\text{i.i.d.}}{\sim} \mathcal{CN}(0, \sigma_w^2)$ is circularly symmetric complex white Gaussian noise ($\operatorname{Re}\{w[n]\}, \operatorname{Im}\{w[n]\} \stackrel{\text{i.i.d.}}{\sim} \mathcal{N}(0, \sigma_w^2/2)$). When the receiver possesses zero structural prior on the waveform $s[n]$ beyond average signal power $P_s = \frac{1}{N}\sum_{n=0}^{N-1} \mathbb{E}[|s[n]|^2]$, the locally most powerful invariant detector is the **sample-average radiometric energy statistic**:

$$
T_{\text{ED}}(\mathbf{y}) \equiv \frac{1}{N} \sum_{n=0}^{N-1} |y[n]|^2 \underset{\mathcal{H}_0}{\overset{\mathcal{H}_1}{\gtrless}} \eta.
$$

Define the linear pre-detection signal-to-noise ratio $\gamma \equiv P_s / \sigma_w^2$. The exact finite-$N$ distribution of $T_{\text{ED}}$ admits closed forms under both canonical signal models:

1. **Null Hypothesis $\mathcal{H}_0$ (Pure Thermal Noise):** Because $2|w[n]|^2 / \sigma_w^2 = (w_I[n]/(\sigma_w/\sqrt{2}))^2 + (w_Q[n]/(\sigma_w/\sqrt{2}))^2 \sim \chi_2^2$, summing $N$ independent terms gives an exact central chi-squared law with $2N$ degrees of freedom:
   $$
   \frac{2N}{\sigma_w^2}\, T_{\text{ED}} \;\Big|\; \mathcal{H}_0 \;\sim\; \chi^2_{2N}.
   $$
   The exact false-alarm probability $P_{\text{FA}}(\eta) = \mathbb{P}(T_{\text{ED}} > \eta \mid \mathcal{H}_0)$ is given by the regularized upper incomplete Gamma function (Digham, Alouini, & Simon, 2007):
   $$
   P_{\text{FA}}(\eta) = \frac{\Gamma\!\left(N,\; \frac{N\eta}{\sigma_w^2}\right)}{\Gamma(N)} = e^{-N\eta/\sigma_w^2}\sum_{k=0}^{N-1} \frac{1}{k!}\left(\frac{N\eta}{\sigma_w^2}\right)^k.
   $$
   Its exact first two moments are:
   $$
   \mathbb{E}[T_{\text{ED}} \mid \mathcal{H}_0] = \sigma_w^2, \qquad \operatorname{Var}(T_{\text{ED}} \mid \mathcal{H}_0) = \frac{\sigma_w^4}{N}.
   $$
   *(Sign-and-factor rigor check: for real-valued sampling with $N_{\text{real}} = 2BT$ samples, $\operatorname{Var}(T_{\text{ED}} \mid \mathcal{H}_0) = 2\sigma_w^4 / N_{\text{real}} = \sigma_w^4 / (BT)$. For complex circular I/Q sampling with $N = BT$ complex samples, $|w[n]|^2$ is exponential with mean $\sigma_w^2$ and variance $\sigma_w^4$, yielding the identical $\sigma_w^4 / N = \sigma_w^4 / (BT)$ without an erroneous factor of $2$.)*

2. **Alternative Hypothesis $\mathcal{H}_1$ — Model A (Deterministic Unknown Waveform, Urkowitz 1967):** Conditioning on a fixed unknown sequence $\{s[n]\}$ with empirical energy $\sum_{n=0}^{N-1}|s[n]|^2 = N P_s$, the normalized energy follows an exact **non-central chi-squared distribution** with $2N$ degrees of freedom and non-centrality parameter $\lambda_{\text{nc}} = 2 N \gamma$:
   $$
   \frac{2N}{\sigma_w^2}\, T_{\text{ED}} \;\Big|\; \mathcal{H}_1^{\text{det}} \;\sim\; \chi^2_{2N}(2 N \gamma),
   $$
   whose exact detection probability is given by the $N$-th order generalized Marcum $Q$-function:
   $$
   P_D^{\text{det}}(\eta) = Q_N\!\left(\sqrt{2 N \gamma},\; \sqrt{\frac{2 N \eta}{\sigma_w^2}}\right), \qquad \mathbb{E}[T_{\text{ED}} \mid \mathcal{H}_1^{\text{det}}] = \sigma_w^2(1 + \gamma), \qquad \operatorname{Var}(T_{\text{ED}} \mid \mathcal{H}_1^{\text{det}}) = \frac{\sigma_w^4}{N}(1 + 2\gamma).
   $$

3. **Alternative Hypothesis $\mathcal{H}_1$ — Model B (Circular Complex Gaussian / High-PAPR OFDM Waveform):** Modeling an unknown multi-carrier IEEE 802.11 OFDM payload with many independent subcarriers as $s[n] \stackrel{\text{i.i.d.}}{\sim} \mathcal{CN}(0, P_s)$ gives $y[n] \sim \mathcal{CN}(0, \sigma_w^2(1+\gamma))$ and a scaled **central** chi-squared law:
   $$
   \frac{2N}{\sigma_w^2(1+\gamma)}\, T_{\text{ED}} \;\Big|\; \mathcal{H}_1^{\text{Gauss}} \;\sim\; \chi^2_{2N}, \qquad P_D^{\text{Gauss}}(\eta) = \frac{\Gamma\!\left(N,\; \frac{N\eta}{\sigma_w^2(1+\gamma)}\right)}{\Gamma(N)},
   $$
   with identical mean $\sigma_w^2(1+\gamma)$ and slightly larger variance $\operatorname{Var}(T_{\text{ED}} \mid \mathcal{H}_1^{\text{Gauss}}) = \frac{\sigma_w^4}{N}(1 + \gamma)^2$ (reflecting signal self-noise; in the weak-signal regime $\gamma \ll 1$, $(1+\gamma)^2 = 1 + 2\gamma + \gamma^2 \approx 1 + 2\gamma$, so Models A and B converge identically).

#### Ideal-Noise Sample Complexity ($O(\gamma^{-2})$ Radiometer Scaling)

For large $N$ ($N \gtrsim 50$), the Central Limit Theorem gives $P_{\text{FA}}(\eta) \approx Q\!\left(\frac{\eta - \sigma_w^2}{\sigma_w^2 / \sqrt{N}}\right)$ and $P_D^{\text{Gauss}}(\eta) \approx Q\!\left(\frac{\eta - \sigma_w^2(1+\gamma)}{\sigma_w^2(1+\gamma)/\sqrt{N}}\right)$, where $Q(z) = \frac{1}{\sqrt{2\pi}}\int_z^\infty e^{-t^2/2}\,dt$. Eliminating $\eta$ for target operating point $(P_{\text{FA}} = \alpha,\; P_D = 1 - \beta)$ with $0 < \alpha < 1 - \beta < 1$ yields the **exact ideal-calibration sample complexity**:

$$
N_{\text{ideal}}^{\text{Gauss}}(\gamma) = \left[\frac{Q^{-1}(\alpha) - (1 + \gamma)\,Q^{-1}(1 - \beta)}{\gamma}\right]^2, \qquad N_{\text{ideal}}^{\text{det}}(\gamma) = \left[\frac{Q^{-1}(\alpha) - \sqrt{1 + 2\gamma}\,Q^{-1}(1 - \beta)}{\gamma}\right]^2.
$$

Notice that when $\sigma_w^2$ is known to infinite precision, $N_{\text{ideal}}(\gamma) = \Theta(\gamma^{-2})$ remains **finite for every $\gamma > 0$**. Even at $\gamma = -20\text{ dB}$ ($10^{-2}$), a perfectly calibrated radiometer with $\alpha = 10^{-2}$ and $1-\beta = 0.90$ ($Q^{-1}(0.01) = 2.32635$, $Q^{-1}(0.90) = -1.28155$) would require only $N_{\text{ideal}} \approx 1.31 \times 10^5$ complex samples ($6.55\text{ ms}$ at $20\text{ Msps}$). **In real hardware, this promise collapses catastrophically.**

---

### 1.2 Tandra–Sahai's SNR Wall Theorem (Complete Formal Proof)

In every physical RF front end, the true noise variance $\sigma_w^2$ is never known exactly; it lies within an unknown bounded uncertainty set parameterized symmetrically around a nominal estimate $\sigma_0^2$ by an uncertainty factor $\rho = 10^{x_{\text{dB}}/10} \ge 1$ (corresponding to $\pm x_{\text{dB}}$ calibration uncertainty, i.e., a peak-to-peak noise-floor uncertainty span $U_{\text{dB}} = 2 x_{\text{dB}}$; Sonnenschein & Fishman, 1992; Tandra & Sahai, 2008):

$$
\sigma_w^2 \in \mathcal{U}(\sigma_0^2, \rho) \equiv \left[\,\frac{\sigma_0^2}{\rho},\;\; \rho\,\sigma_0^2\,\right], \qquad \rho = 10^{x_{\text{dB}}/10} \ge 1.
$$

Define the nominal pre-detection SNR relative to the nominal noise floor $\gamma_0 \equiv P_s / \sigma_0^2$. A robust energy detector must satisfy the target ROC pair $(\alpha, 1 - \beta)$ **uniformly** across all admissible noise realizations in $\mathcal{U}(\sigma_0^2, \rho)$:

$$
\sup_{\sigma_w^2 \in [\rho^{-1}\sigma_0^2,\, \rho\sigma_0^2]} P_{\text{FA}}(\eta; \sigma_w^2) \le \alpha, \qquad \inf_{\sigma_w^2 \in [\rho^{-1}\sigma_0^2,\, \rho\sigma_0^2]} P_D(\eta; \sigma_w^2, P_s) \ge 1 - \beta.
$$

**Theorem 1.1 (Tandra–Sahai SNR Wall Theorem for Radiometric Energy Detection; Tandra & Sahai, *IEEE JSTSP* 2008).**
*Consider the energy detector $T_{\text{ED}}(\mathbf{y}) = \frac{1}{N}\sum_{n=0}^{N-1}|y[n]|^2$ under circular complex Gaussian noise with unknown variance $\sigma_w^2 \in [\rho^{-1}\sigma_0^2,\, \rho\sigma_0^2]$ ($\rho > 1$) and nominal signal-to-noise ratio $\gamma_0 = P_s / \sigma_0^2$. Then:*
1. *For any $\gamma_0 > \gamma_{\text{wall},0} \equiv \rho - \rho^{-1} = \frac{\rho^2 - 1}{\rho}$, the robust sample complexity (under circular Gaussian signaling) scales as:*
   $$
   N_{\text{robust}}(\gamma_0, \rho) = \left[\frac{\rho\,Q^{-1}(\alpha) - (\rho^{-1} + \gamma_0)\,Q^{-1}(1 - \beta)}{\gamma_0 - (\rho - \rho^{-1})}\right]^2,
   $$
   *which diverges to $+\infty$ quadratically as $\gamma_0 \downarrow \gamma_{\text{wall},0}$. (For deterministic unknown signaling, the numerator term $(\rho^{-1}+\gamma_0)$ is replaced by $\sqrt{\rho^{-2} + 2\rho^{-1}\gamma_0}$ with the identical pole at $\gamma_{\text{wall},0}$.)*
2. *(Exact Non-Asymptotic Impossibility Below the Wall) For every $\gamma_0 \le \gamma_{\text{wall},0} = \rho - \rho^{-1}$ and **every** finite or infinite sample size $N \in \mathbb{N} \cup \{\infty\}$, **no decision threshold $\eta \in \mathbb{R}$** can achieve $P_D > P_{\text{FA}}$ uniformly over $\mathcal{U}(\sigma_0^2, \rho)$; in particular, no target $(\alpha, 1 - \beta)$ with $0 < \alpha < 1 - \beta < 1$ is achievable even with infinite integration time $T \to \infty$.*

**Proof.**
*Part 1 (Asymptotic Pole Derivation):* Since $P_{\text{FA}}(\eta; \sigma_w^2)$ is strictly increasing in $\sigma_w^2$ (shifting the $\mathcal{H}_0$ energy distribution strictly upward in first-order stochastic dominance), the worst-case false-alarm probability occurs at the upper endpoint $\sigma_w^2 = \rho \sigma_0^2$. Under the Gaussian CLT approximation for large $N$:

$$
\sup_{\sigma_w^2 \in \mathcal{U}} P_{\text{FA}}(\eta; \sigma_w^2) = Q\!\left(\frac{\eta - \rho\sigma_0^2}{\rho\sigma_0^2 / \sqrt{N}}\right) \le \alpha \iff \eta \ge \rho\sigma_0^2\left(1 + \frac{Q^{-1}(\alpha)}{\sqrt{N}}\right).
$$

Conversely, under $\mathcal{H}_1$, $T_{\text{ED}}$ has mean $\sigma_w^2 + P_s$, which is strictly increasing in $\sigma_w^2$; thus the worst-case miss probability occurs at the lower endpoint $\sigma_w^2 = \rho^{-1}\sigma_0^2$, where the total observed power is $(\rho^{-1} + \gamma_0)\sigma_0^2$ and standard deviation is $(\rho^{-1} + \gamma_0)\sigma_0^2 / \sqrt{N}$ (or $\sigma_0^2\sqrt{\rho^{-2} + 2\rho^{-1}\gamma_0}/\sqrt{N}$ for deterministic signals). Enforcing $P_D \ge 1 - \beta$ yields the upper bound on $\eta$:

$$
\inf_{\sigma_w^2 \in \mathcal{U}} P_D(\eta; \sigma_w^2, P_s) = Q\!\left(\frac{\eta - (\rho^{-1} + \gamma_0)\sigma_0^2}{(\rho^{-1} + \gamma_0)\sigma_0^2 / \sqrt{N}}\right) \ge 1 - \beta \iff \eta \le (\rho^{-1} + \gamma_0)\sigma_0^2\left(1 + \frac{Q^{-1}(1 - \beta)}{\sqrt{N}}\right).
$$

A feasible threshold $\eta$ exists if and only if the lower bound does not exceed the upper bound. Dividing through by $\sigma_0^2 > 0$ gives:

$$
\rho + \frac{\rho\,Q^{-1}(\alpha)}{\sqrt{N}} \le \rho^{-1} + \gamma_0 + \frac{(\rho^{-1} + \gamma_0)\,Q^{-1}(1 - \beta)}{\sqrt{N}}.
$$

Rearranging terms isolates $\sqrt{N}$ on the right-hand side:

$$
\frac{\rho\,Q^{-1}(\alpha) - (\rho^{-1} + \gamma_0)\,Q^{-1}(1 - \beta)}{\sqrt{N}} \le \gamma_0 - \left(\rho - \rho^{-1}\right).
$$

Because $0 < \alpha < 1 - \beta < 1$ implies $Q^{-1}(\alpha) > Q^{-1}(1-\beta)$ (and for all practical operating points $\alpha < 0.5 < 1-\beta$, $Q^{-1}(\alpha) > 0$ and $-Q^{-1}(1-\beta) > 0$), the numerator is strictly positive. Therefore, the inequality has a finite solution $N < \infty$ **only if** the right-hand denominator is strictly positive, i.e., $\gamma_0 > \rho - \rho^{-1} = \gamma_{\text{wall},0}$, yielding the exact expression for $N_{\text{robust}}(\gamma_0, \rho)$ upon squaring.

*Part 2 (Exact Finite-$N$ Non-Asymptotic Impossibility):* Suppose $\gamma_0 \le \rho - \rho^{-1}$, so that $\rho^{-1}\sigma_0^2 + P_s \le \rho\sigma_0^2$. Pick the specific admissible pair of noise variances $\sigma_{w,0}^2 = \rho\sigma_0^2 \in \mathcal{U}$ under $\mathcal{H}_0$ and $\sigma_{w,1}^2 = \rho^{-1}\sigma_0^2 \in \mathcal{U}$ under $\mathcal{H}_1$. Under the circular Gaussian signal model:

$$
T_{\text{ED}} \mid (\mathcal{H}_0, \sigma_{w,0}^2) \;\sim\; \frac{\rho\sigma_0^2}{2N}\,\chi^2_{2N}, \qquad T_{\text{ED}} \mid (\mathcal{H}_1, \sigma_{w,1}^2) \;\sim\; \frac{(\rho^{-1} + \gamma_0)\sigma_0^2}{2N}\,\chi^2_{2N}.
$$

Because $\rho^{-1} + \gamma_0 \le \rho$ and $\chi^2_{2N}$ is supported on $(0, \infty)$, for **every** finite $N \ge 1$ and **every** threshold $\eta \in \mathbb{R}$, the $\mathcal{H}_0$ random variable stochastically dominates the $\mathcal{H}_1$ random variable:

$$
\inf_{\sigma_w^2 \in \mathcal{U}} P_D(\eta; \sigma_w^2, P_s) \;\le\; \mathbb{P}\!\left(\frac{\rho^{-1} + \gamma_0}{2N}\chi^2_{2N} > \frac{\eta}{\sigma_0^2}\right) \;\le\; \mathbb{P}\!\left(\frac{\rho}{2N}\chi^2_{2N} > \frac{\eta}{\sigma_0^2}\right) \;\le\; \sup_{\sigma_w^2 \in \mathcal{U}} P_{\text{FA}}(\eta; \sigma_w^2).
$$

(Under deterministic signaling, $\mathbb{E}[T_{\text{ED}}|\mathcal{H}_1, \sigma_{w,1}^2] = (\rho^{-1}+\gamma_0)\sigma_0^2 \le \rho\sigma_0^2 = \mathbb{E}[T_{\text{ED}}|\mathcal{H}_0, \sigma_{w,0}^2]$, so by the Strong Law of Large Numbers $T_{\text{ED}} \xrightarrow{\text{a.s.}} \rho\sigma_0^2$ under $(\mathcal{H}_0, \sigma_{w,0}^2)$ and $T_{\text{ED}} \xrightarrow{\text{a.s.}} (\rho^{-1}+\gamma_0)\sigma_0^2 \le \rho\sigma_0^2$ under $(\mathcal{H}_1, \sigma_{w,1}^2)$—making the $\mathcal{H}_1$ point mass lie strictly at or below the $\mathcal{H}_0$ point mass as $N \to \infty$!) Hence no detector based solely on $T_{\text{ED}}$ can ever separate $\mathcal{H}_1$ from $\mathcal{H}_0$ once $\gamma_0 \le \rho - \rho^{-1}$. $\blacksquare$

> **Convention Disambiguation (Nominal vs. Worst-Case Actual SNR):** If one defines SNR against the *worst-case minimum* noise variance $\gamma_{\text{act}} \equiv P_s / (\rho^{-1}\sigma_0^2) = \rho\gamma_0$, the identical inequality $\rho^{-1}\sigma_0^2 + P_s \le \rho\sigma_0^2$ reads $\gamma_{\text{act}} \le \rho^2 - 1$. Likewise, for a one-sided uncertainty interval $\sigma_w^2 \in [\sigma_0^2, U\sigma_0^2]$ with total span $U = 10^{U_{\text{dB}}/10}$, the wall sits at $U - 1$ (e.g., $U_{\text{dB}} = 0.5\text{ dB} \implies -9.14\text{ dB}$; $U_{\text{dB}} = 1.0\text{ dB} \implies -5.87\text{ dB}$). Table 1.1 reports both the canonical symmetric Tandra–Sahai wall $\gamma_{\text{wall},0} = \rho - \rho^{-1}$ and the actual-SNR wall $\gamma_{\text{wall,act}} = \rho^2 - 1$ explicitly.

---

### 1.3 Quantitative SNR Wall & Sample-Complexity Explosion

**Table 1.1: Exact Tandra–Sahai SNR Walls and Robust Sample Complexity ($P_{\text{FA}} = 0.01,\; P_D = 0.90$, Circular Gaussian Signal, $Q^{-1}(0.01)=2.32635,\; Q^{-1}(0.90)=-1.28155$)** *(Exact analytical evaluations of Theorem 1.1)*

| Noise Uncertainty $\pm x_{\text{dB}}$ (Span $2x_{\text{dB}}$) | Factor $\rho = 10^{x/10}$ | Nominal Wall $\gamma_{\text{wall},0} = \rho - \rho^{-1}$ | Actual Wall $\rho^2 - 1$ | $N_{\text{robust}}$ at $\gamma_0 = 0\text{ dB}$ | $N_{\text{robust}}$ at $\gamma_0 = -3\text{ dB}$ | $N_{\text{robust}}$ at $\gamma_0 = -6\text{ dB}$ | $N_{\text{robust}}$ at $\gamma_0 = -10\text{ dB}$ |
|---|---:|---:|---:|---:|---:|---:|---:|
| **$\pm 0.00\text{ dB}$ (Ideal)** | $1.00000$ | $-\infty\text{ dB}$ ($0.0000$) | $-\infty\text{ dB}$ | $24$ | $72$ | $245$ | $1\,396$ |
| **$\pm 0.10\text{ dB}$ ($0.20\text{ dB}$)** | $1.02329$ | **$-13.37\text{ dB}$** ($0.0461$) | $-13.27\text{ dB}$ | $27$ | $89$ | $372$ | $4\,862$ |
| **$\pm 0.25\text{ dB}$ ($0.50\text{ dB}$)** | $1.05925$ | **$-9.39\text{ dB}$** ($0.1152$) | $-9.14\text{ dB}$ | $32$ | $126$ | $864$ | **$\infty$ (Wall)** |
| **$\pm 0.50\text{ dB}$ ($1.00\text{ dB}$)** | $1.12202$ | **$-6.37\text{ dB}$** ($0.2308$) | $-5.87\text{ dB}$ | $43$ | $265$ | **$39\,806$** | **$\infty$ (Wall)** |
| **$\pm 1.00\text{ dB}$ ($2.00\text{ dB}$)** | $1.25893$ | **$-3.33\text{ dB}$** ($0.4646$) | $-2.33\text{ dB}$ | $96$ | **$15\,730$** | **$\infty$ (Wall)** | **$\infty$ (Wall)** |
| **$\pm 1.50\text{ dB}$ ($3.00\text{ dB}$)** | $1.41254$ | **$-1.52\text{ dB}$** ($0.7046$) | $-0.02\text{ dB}$ | $344$ | **$\infty$ (Wall)** | **$\infty$ (Wall)** | **$\infty$ (Wall)** |
| **$\pm 2.00\text{ dB}$ ($4.00\text{ dB}$)** | $1.58489$ | **$-0.20\text{ dB}$** ($0.9539$) | $+1.80\text{ dB}$ | **$15\,730$** | **$\infty$ (Wall)** | **$\infty$ (Wall)** | **$\infty$ (Wall)** |
| **$\pm 3.00\text{ dB}$ ($6.00\text{ dB}$)** | $1.99526$ | **$+1.74\text{ dB}$** ($1.4941$) | $+4.74\text{ dB}$ | **$\infty$ (Wall)** | **$\infty$ (Wall)** | **$\infty$ (Wall)** | **$\infty$ (Wall)** |

Look at the brutal cliff in Table 1.1:
- Even **$\pm 0.50\text{ dB}$** of calibration uncertainty (better than most benchtop spectrum analyzers without a fresh NIST-traceable noise-diode calibration!) raises the required sample count at $-6\text{ dB}$ SNR by **$162\times$** (from $245$ to $39\,806$) and renders $-10\text{ dB}$ signals **mathematically undetectable at any integration time**.
- At **$\pm 1.00\text{ dB}$** uncertainty, the energy detector hits an absolute brick wall at **$-3.33\text{ dB}$** nominal SNR ($-2.33\text{ dB}$ actual SNR).
- At **$\pm 2.00\text{ dB}$** uncertainty, a signal must nearly equal the entire thermal noise floor ($-0.20\text{ dB}$) just to survive the wall—requiring $15\,730$ samples ($655\times$ ideal!) even at $0\text{ dB}$ SNR.

---

### 1.4 Direct Connection to SeeFi's Uncalibrated HackRF Pro & ESP32 Telemetry

Theorem 1.1 provides the formal mathematical justification for SeeFi's compile-time radiometric unit discipline in [units.rs](../../crates/seefi-core/src/units.rs) (`UncalibratedDbfsRel` vs. `CalibratedDbm`) and explains why naive energy thresholding on raw SDR or CSI telemetry inevitably breaks:

1. **HackRF Pro Thermal & Gain-Stage Drift ([02-sdr-spectral-estimation-and-hackrf.md](02-sdr-spectral-estimation-and-hackrf.md), [07-electromagnetism-scattering-and-noise-physics.md](07-electromagnetism-scattering-and-noise-physics.md)):** Without an integrated switched ENR noise diode, the HackRF Pro RF chain (LNA switch, RFFC5072 mixer, MAX2837/MAX2839 baseband VGA, 8-bit ADC) exhibits $\pm 0.5\text{--}1.5\text{ dB}$ thermal noise-figure drift across board warm-up, $\pm 0.5\text{--}1.0\text{ dB}$ per-step tolerance across discrete `GainConfig` settings, and $\pm 1\text{--}2\text{ dB}$ passband ripple across $20\text{ MHz}$ stepped sweeps in [hackrf_sweep.rs](../../crates/seefi-core/src/hackrf_sweep.rs).
2. **8-Bit Quantization Noise Modulation:** When an out-of-band $2.4\text{ GHz}$ Wi-Fi or microwave-oven blocker hits the wide RF front end, AGC back-off or ADC compression shifts the effective quantization noise floor across adjacent bins by $1\text{--}3\text{ dB}$.
3. **ESP32-S3 / C5 / C6 Discrete AGC Jumps ([03-wifi-csi-hardware-and-impairments.md](03-wifi-csi-hardware-and-impairments.md)):** Commodity Wi-Fi NICs adjust RF/baseband AGC in discrete $1\text{--}3\text{ dB}$ steps packet-to-packet. As Table 1.1 proves, an uncompensated $\pm 3.0\text{ dB}$ gain uncertainty erects an SNR wall at **$+1.74\text{ dB}$**, guaranteeing that raw scalar CSI power detectors false-alarm on benign AGC steps—which is precisely why [csi_detectors.rs](../../crates/seefi-core/src/csi_detectors.rs) applies L2 amplitude normalization (`normalized_amplitudes()`) and includes `NegativeControlAgcJump` as a mandatory regression gate!
4. **Ambient Non-Thermal ISM Floor Drift:** In real residential/office $2.4\text{ GHz}$ environments, aggregated distant BLE, Zigbee, and switching-supply emissions raise and lower the effective background floor by $1\text{--}5\text{ dB}$ over seconds to minutes.

**Architectural Verdict for SeeFi:** Scalar radiometric power (`T_ED`) is strictly a **high-SNR diagnostic observable** ($\text{SNR} \gtrsim +2\text{ to }+5\text{ dB}$ on uncalibrated hardware). Breaking below the Tandra–Sahai SNR wall without expensive laboratory calibration requires **leaving scalar power behind** and testing **multi-dimensional correlation invariants**: spatial/spectral/temporal covariance eigenvalues (Section 2) and second-order cyclostationary periodicity (Section 3).

---

## 2. Eigenvalue and Random Matrix Theory (RMT) Blind Detectors

Whereas an energy detector tests only the *trace* $\frac{1}{M}\operatorname{tr}(\hat{\mathbf{R}}_y)$ of the observation covariance, **eigenvalue-based blind detectors** exploit the fact that white receiver noise distributes its variance *isotropically* across all $M$ eigenmodes, whereas any spatially, spectrally, or temporally correlated signal concentrates energy into a low-rank signal subspace—allowing the noise variance $\sigma_w^2$ to be estimated *simultaneously from the noise subspace itself* and cancelled identically.

### 2.1 Observation Covariance Matrix Construction

Stack $M$ correlated observation channels across $N$ temporal snapshots into the $M \times N$ data matrix $\mathbf{Y} = [\mathbf{y}_0, \mathbf{y}_1, \dots, \mathbf{y}_{N-1}]$:

- **Multi-Antenna / Oversampled Time-Delay SDR Sensing (Zeng & Liang, 2009):** With $K_{\text{rx}}$ coherent antennas and temporal smoothing factor $L$ ($M = K_{\text{rx}} L$), $\mathbf{y}_n = [\tilde{\mathbf{y}}[n]^T, \tilde{\mathbf{y}}[n-1]^T, \dots, \tilde{\mathbf{y}}[n-L+1]^T]^T \in \mathbb{C}^M$. Even for a **single-antenna SDR** ($K_{\text{rx}} = 1$), oversampling or band-limited pulse shaping creates temporal correlation across $L$ consecutive samples so $\mathbf{R}_s$ has rank $< L$ while white thermal noise remains $\sigma_w^2 \mathbf{I}_L$.
- **Multi-Subcarrier Wi-Fi CSI Motion Sensing (SeeFi Track 2 `b2-rmt-eigen` in [csi_detectors.rs](../../crates/seefi-core/src/csi_detectors.rs)):** Across $p = 12$ NBVI-selected subcarriers and a sliding window of $n = 64$ frames, form the mean-centered real amplitude matrix $\tilde{\mathbf{X}} \in \mathbb{R}^{p \times n}$ with sample covariance:
  $$
  \hat{\mathbf{S}} = \frac{1}{n - 1}\,\tilde{\mathbf{X}}\tilde{\mathbf{X}}^T \in \mathbb{R}^{p \times p} \quad (\text{Dyson index } \beta = 1), \qquad \text{or} \qquad \hat{\mathbf{R}}_y = \frac{1}{N}\,\mathbf{Y}\mathbf{Y}^H \in \mathbb{C}^{M \times M} \quad (\text{Dyson index } \beta = 2).
  $$

Denote the ordered real eigenvalues by $\lambda_1 \ge \lambda_2 \ge \dots \ge \lambda_M \ge 0$, the aspect ratio by $c \equiv M / N_{\text{eff}} \in (0, 1]$ (where $N_{\text{eff}} = N$ for zero-mean complex matrices and $N_{\text{eff}} = n - 1$ for sample-mean-centered real matrices), and the average eigenvalue by $\bar{\lambda} \equiv \frac{1}{M}\operatorname{tr}(\hat{\mathbf{R}}_y) = \frac{1}{M}\sum_{i=1}^M \lambda_i$.

---

### 2.2 Marchenko–Pastur Bulk Support and Tracy–Widom $F_2 / F_1$ Edge Thresholds

Under the pure white-noise null hypothesis $\mathcal{H}_0$ ($\mathbf{y}_n \stackrel{\text{i.i.d.}}{\sim} \mathcal{CN}(\mathbf{0}, \sigma_w^2 \mathbf{I}_M)$ for $\beta=2$, or $\mathcal{N}(\mathbf{0}, \sigma_w^2 \mathbf{I}_M)$ for $\beta=1$), as $M, N_{\text{eff}} \to \infty$ with $M / N_{\text{eff}} \to c \in (0, 1]$, the empirical spectral distribution of $\hat{\mathbf{R}}_y$ converges almost surely to the **Marchenko–Pastur law** (Marchenko & Pastur, 1967):

$$
f_{\text{MP}}(\lambda) = \frac{\sqrt{(\lambda_+ - \lambda)(\lambda - \lambda_-)}}{2\pi c\,\sigma_w^2\,\lambda}\,\mathbf{1}_{[\lambda_-,\, \lambda_+]}(\lambda), \qquad \lambda_- = \sigma_w^2\bigl(1 - \sqrt{c}\bigr)^2, \qquad \lambda_+ = \sigma_w^2\bigl(1 + \sqrt{c}\bigr)^2.
$$

Almost surely, $\lambda_1(\hat{\mathbf{R}}_y) \to \lambda_+$ and $\lambda_M(\hat{\mathbf{R}}_y) \to \lambda_-$. However, setting a CFAR threshold at finite $(M, N_{\text{eff}})$ requires the exact **edge fluctuation law** around $\lambda_+$ (Tracy & Widom, 1994, 1996; Johnstone, 2001; El Karoui, 2006).

**Proposition 2.1 (Tracy–Widom $F_\beta$ Largest-Eigenvalue Scaling for Complex $\beta = 2$ and Real $\beta = 1$ Wishart Ensembles).**
*Under $\mathcal{H}_0$ with white Gaussian observations, as $M, N_{\text{eff}} \to \infty$ with $M / N_{\text{eff}} \to c \in (0, \infty)$:*

$$
\frac{N_{\text{eff}}\,\lambda_1(\hat{\mathbf{R}}_y) / \sigma_w^2 - \mu_{M, N_{\text{eff}}}}{\sigma_{M, N_{\text{eff}}}} \;\xrightarrow{\;d\;}\; W_\beta \sim F_\beta, \qquad \beta \in \{1, 2\},
$$

*with centering and scaling parameters:*

$$
\mu_{M, N_{\text{eff}}} = \left(\sqrt{N_{\text{eff}}} + \sqrt{M}\right)^2, \qquad \sigma_{M, N_{\text{eff}}} = \left(\sqrt{N_{\text{eff}}} + \sqrt{M}\right)\left(\frac{1}{\sqrt{N_{\text{eff}}}} + \frac{1}{\sqrt{M}}\right)^{1/3},
$$

*where $F_2(s) = \exp\!\left(-\int_s^\infty (x - s)\,q(x)^2\,dx\right)$ and $F_1(s) = \sqrt{F_2(s)}\,\exp\!\left(-\frac{1}{2}\int_s^\infty q(x)\,dx\right)$ are determined by the Hastings–McLeod solution $q(x)$ to the Painlevé II differential equation $q''(x) = x q(x) + 2 q(x)^3$ with $q(x) \sim \operatorname{Ai}(x)$ as $x \to +\infty$ (Tracy & Widom, 1994, 1996; Bornemann, 2010). Replacing $(M, N_{\text{eff}})$ with $(M - \frac{1}{2}, N_{\text{eff}} - \frac{1}{2})$ achieves $O(\min(M, N_{\text{eff}})^{-2/3})$ finite-sample Kolmogorov accuracy (El Karoui, 2006).*

Verified Painlevé II right-tail quantiles $F_\beta^{-1}(1 - \alpha)$ (Bornemann, 2010):

| Target False-Alarm Rate $\alpha = P_{\text{FA}}$ | $10^{-1}$ ($90\%$) | $10^{-2}$ ($99\%$) | $10^{-3}$ ($99.9\%$) | $10^{-4}$ ($99.99\%$) | $10^{-5}$ ($99.999\%$) |
|---|---:|---:|---:|---:|---:|
| **Real Orthogonal $F_1^{-1}(1-\alpha)$ ($\beta = 1$)** | $+0.4501$ | $+2.0234$ | **$+3.2724$** | $+4.3646$ | $+5.3574$ |
| **Complex Unitary $F_2^{-1}(1-\alpha)$ ($\beta = 2$)** | $-0.5969$ | $+0.4776$ | **$+1.4106$** | $+2.2266$ | $+2.9675$ |

Notice the dramatic tail separation: at $P_{\text{FA}} = 10^{-3}$, the real amplitude-only quantile ($+3.2724$) sits **$1.86$ standard-scaling units higher** than the complex phase-coherent quantile ($+1.4106$). Substituting $F_2$ quantiles into a real-valued detector (such as SeeFi's amplitude-only `b2-rmt-eigen`) would inflate false alarms by more than an order of magnitude!

---

### 2.3 Zeng–Liang MME and Roy's Largest Root GLRT

To eliminate the unknown nuisance scale $\sigma_w^2$ completely, two canonical scale-invariant eigenvalue test statistics dominate modern blind spectrum sensing:

#### 1. Zeng–Liang Maximum-to-Minimum Eigenvalue (MME; Zeng & Liang, *IEEE TCOM* 2009)

$$
T_{\text{MME}} \equiv \frac{\lambda_1(\hat{\mathbf{R}}_y)}{\lambda_M(\hat{\mathbf{R}}_y)} \underset{\mathcal{H}_0}{\overset{\mathcal{H}_1}{\gtrless}} \gamma_{\text{MME}}(\alpha).
$$

Approximating the lower edge $\lambda_M$ by its Marchenko–Pastur deterministic limit $\sigma_w^2(\sqrt{N_{\text{eff}}} - \sqrt{M})^2 / N_{\text{eff}}$ while modeling the upper edge $\lambda_1$ by Proposition 2.1 yields the closed-form Zeng–Liang CFAR threshold (Zeng & Liang, 2009):

$$
\gamma_{\text{MME}}(\alpha) = \frac{\left(\sqrt{N_{\text{eff}}} + \sqrt{M}\right)^2}{\left(\sqrt{N_{\text{eff}}} - \sqrt{M}\right)^2}\left[1 + \frac{\left(\sqrt{N_{\text{eff}}} + \sqrt{M}\right)^{-2/3}}{\left(N_{\text{eff}}\,M\right)^{1/6}}\,F_\beta^{-1}(1 - \alpha)\right].
$$

*(Caveat for large $c = M / N_{\text{eff}}$: Because $\lambda_M$ itself fluctuates at order $O(N_{\text{eff}}^{-2/3})$ around $\lambda_-$, MME becomes noisy and slightly anti-conservative as $c \to 1$ where $\lambda_- \to 0$. At modest $c \le 0.25$, MME performs well, yet Roy's Largest Root strictly dominates it in variance stability.)*

#### 2. Roy's Largest Root / Normalized Largest Eigenvalue GLRT (Bianchi et al., *IEEE TIT* 2011; Nadler, 2011)

Consider the spiked rank-1 alternative $\mathcal{H}_1: \boldsymbol{\Sigma} = \sigma_w^2 \mathbf{I}_M + P_s \mathbf{h}\mathbf{h}^H$ (with unknown unit vector $\mathbf{h} \in \mathbb{C}^M$, unknown $P_s > 0$, and unknown $\sigma_w^2 > 0$) against the isotropic null $\mathcal{H}_0: \boldsymbol{\Sigma} = \sigma_w^2 \mathbf{I}_M$. Maximizing the complex Gaussian log-likelihood $\ell(\boldsymbol{\Sigma}) = -N\bigl[\ln\det(\boldsymbol{\Sigma}) + \operatorname{tr}(\boldsymbol{\Sigma}^{-1}\hat{\mathbf{R}}_y)\bigr]$ over $(\sigma_w^2, P_s, \mathbf{h})$ yields:
- Under $\mathcal{H}_0$: $\hat{\sigma}_0^2 = \frac{1}{M}\operatorname{tr}(\hat{\mathbf{R}}_y) = \bar{\lambda}$, so $\ell_0 = -NM\ln\bar{\lambda} - NM$.
- Under $\mathcal{H}_1$: $\hat{\mathbf{h}} = \mathbf{v}_1$ (leading eigenvector of $\hat{\mathbf{R}}_y$), $\hat{\sigma}_1^2 = \frac{1}{M-1}\sum_{i=2}^M \lambda_i = \frac{M\bar{\lambda} - \lambda_1}{M-1}$, and $\hat{\sigma}_1^2 + \hat{P}_s = \lambda_1$, yielding the exact Generalized Likelihood Ratio:

$$
\frac{2}{N}\ln\Lambda_{\text{GLRT}} = -2\ln\!\left(\frac{\lambda_1}{\bar{\lambda}}\right) - 2(M - 1)\ln\!\left(\frac{M - \lambda_1/\bar{\lambda}}{M - 1}\right),
$$

which is a **strictly monotone increasing function** of **Roy's Largest Root (RLR) statistic** on $\lambda_1/\bar{\lambda} \in (1, M)$:

$$
T_{\text{RLR}} \equiv \frac{\lambda_1(\hat{\mathbf{R}}_y)}{\frac{1}{M}\operatorname{tr}(\hat{\mathbf{R}}_y)} = \frac{\lambda_1(\hat{\mathbf{R}}_y)}{\bar{\lambda}} \underset{\mathcal{H}_0}{\overset{\mathcal{H}_1}{\gtrless}} \gamma_{\text{RLR}}(\alpha).
$$

Because $\bar{\lambda} = \sigma_w^2 + O_p((M N_{\text{eff}})^{-1/2})$ converges strictly *faster* than the $O(N_{\text{eff}}^{-2/3})$ Tracy–Widom fluctuations of $\lambda_1$, Slutsky's theorem guarantees the exact asymptotic CFAR threshold (Bianchi, Debbah, Maïda, & Najim, 2011; Nadler, 2011):

$$
\gamma_{\text{RLR}}(\alpha) = \frac{\mu_{M, N_{\text{eff}}} + \sigma_{M, N_{\text{eff}}}\, F_\beta^{-1}(1 - \alpha)}{N_{\text{eff}}} = \left(1 + \sqrt{c}\right)^2 + \frac{\left(\sqrt{N_{\text{eff}}} + \sqrt{M}\right)\left(N_{\text{eff}}^{-1/2} + M^{-1/2}\right)^{1/3}}{N_{\text{eff}}}\, F_\beta^{-1}(1 - \alpha).
$$

Crucially, **$T_{\text{RLR}} = \lambda_1 / \bar{\lambda}$ is the exact statistic implemented in SeeFi's Track 2 Baseline B2 (`b2-rmt-eigen`, `score_rmt_eigen_ratio`)** in [csi_detectors.rs](../../crates/seefi-core/src/csi_detectors.rs)!

---

### 2.4 Theorem 2.1: Exact Proof that MME & RLR-GLRT Break the Radiometric SNR Wall

**Theorem 2.1 (Scalar Noise-Uncertainty Immunity & Asymptotic Consistency of MME and RLR-GLRT).**
*Suppose the receiver noise is spatially/spectrally white $\mathbf{w}_n \stackrel{\text{i.i.d.}}{\sim} \mathcal{CN}(\mathbf{0}, \sigma_w^2 \mathbf{I}_M)$ with **completely unknown** variance $\sigma_w^2 \in (0, \infty)$ (arbitrarily large uncertainty $\rho \to \infty$), and under $\mathcal{H}_1$ a rank-$1$ correlated signal contributes population covariance $\boldsymbol{\Sigma}_1 = \sigma_w^2 \mathbf{I}_M + P_s \mathbf{h}\mathbf{h}^H$ with $\|\mathbf{h}\|_2^2 = M$ (per-channel SNR $\gamma = P_s / \sigma_w^2 > 0$, total array/subspace SNR $\theta = M \gamma$). Then:*
1. *(Exact Constant False-Alarm Rate under Arbitrary Noise Uncertainty) Under $\mathcal{H}_0$, the distributions of both $T_{\text{MME}}$ and $T_{\text{RLR}}$ are **identically invariant** to $\sigma_w^2 \in (0, \infty)$:*
   $$
   \mathbb{P}\!\left(T_{\text{MME}} > \eta \mid \mathcal{H}_0, \sigma_w^2\right) \equiv \mathbb{P}\!\left(T_{\text{MME}} > \eta \mid \mathcal{H}_0, 1\right), \qquad \mathbb{P}\!\left(T_{\text{RLR}} > \eta \mid \mathcal{H}_0, \sigma_w^2\right) \equiv \mathbb{P}\!\left(T_{\text{RLR}} > \eta \mid \mathcal{H}_0, 1\right).
   $$
2. *(Zero Scalar SNR Wall via BBP Phase Transition) For **any** arbitrarily small $\gamma > 0$ and any target $(\alpha, 1-\beta)$, both $T_{\text{MME}}$ and $T_{\text{RLR}}$ achieve $P_{\text{FA}} \le \alpha$ and $P_D \to 1$ as soon as $N$ crosses the Baik–Ben Arous–Péché (BBP) phase-transition threshold:*
   $$
   N > N_{\text{BBP}}(\gamma, M) \equiv \frac{1}{M\,\gamma^2} \quad \Longleftrightarrow \quad \theta = M\gamma > \sqrt{\frac{M}{N}} = \sqrt{c}.
   $$
   *Consequently, the scalar radiometric SNR wall vanishes identically: $\gamma_{\text{wall}}^{\text{MME}} = \gamma_{\text{wall}}^{\text{RLR}} = 0$ ($-\infty\text{ dB}$).*
3. *(Honest Failure Mode — The Colored-Noise Anisotropy Wall) If the null noise covariance is instead unknown and **anisotropic (colored)** with unknown condition number $\kappa(\boldsymbol{\Sigma}_w) = \lambda_{\max}(\boldsymbol{\Sigma}_w)/\lambda_{\min}(\boldsymbol{\Sigma}_w) = 1 + \delta_{\text{color}} > 1$, then MME and RLR-GLRT encounter a secondary **anisotropy SNR wall** $\gamma_{\text{wall}}^{\text{color}} = \Theta(\delta_{\text{color}} / M)$ below which uncalibrated noise coloration cannot be separated from a rank-$1$ signal spike.*

**Proof.**
*Part 1:* Under $\mathcal{H}_0$, write $\mathbf{Y} = \sigma_w \mathbf{Z}$ where the entries of $\mathbf{Z} \in \mathbb{C}^{M \times N}$ are i.i.d. $\mathcal{CN}(0, 1)$, independent of $\sigma_w$. Then $\hat{\mathbf{R}}_y = \sigma_w^2 \mathbf{W}_0$ with $\mathbf{W}_0 = \frac{1}{N}\mathbf{Z}\mathbf{Z}^H$. By homogeneity of eigenvalues, $\lambda_k(\sigma_w^2 \mathbf{W}_0) = \sigma_w^2 \lambda_k(\mathbf{W}_0)$ for every $k \in \{1, \dots, M\}$. Therefore,

$$
T_{\text{MME}}(\hat{\mathbf{R}}_y) = \frac{\sigma_w^2 \lambda_1(\mathbf{W}_0)}{\sigma_w^2 \lambda_M(\mathbf{W}_0)} = \frac{\lambda_1(\mathbf{W}_0)}{\lambda_M(\mathbf{W}_0)}, \qquad T_{\text{RLR}}(\hat{\mathbf{R}}_y) = \frac{\sigma_w^2 \lambda_1(\mathbf{W}_0)}{\frac{1}{M}\sum_{k=1}^M \sigma_w^2 \lambda_k(\mathbf{W}_0)} = \frac{\lambda_1(\mathbf{W}_0)}{\frac{1}{M}\operatorname{tr}(\mathbf{W}_0)}.
$$

The nuisance parameter $\sigma_w^2$ cancels algebraically before any probability law is evaluated, proving exact CFAR across the entire positive half-line $\sigma_w^2 \in (0, \infty)$.

*Part 2:* Fix any $\gamma > 0$ and dimension $M \ge 2$, and let $N$ grow such that $c = M / N < (M\gamma)^2 = \theta^2$. By the Baik–Ben Arous–Péché (2005) spiked-covariance phase transition theorem, whenever $\theta > \sqrt{c}$, the leading eigenvalue separates strictly above the Marchenko–Pastur bulk edge $\lambda_+/\sigma_w^2 = (1 + \sqrt{c})^2$:

$$
\frac{\lambda_1(\hat{\mathbf{R}}_y)}{\sigma_w^2} \;\xrightarrow{\;\text{a.s.}\;}\; \lambda_1^{\text{BBP}}(\theta, c) \equiv (1 + \theta)\left(1 + \frac{c}{\theta}\right) = (1 + \sqrt{c})^2 + \frac{(\theta - \sqrt{c})^2}{\theta} > (1 + \sqrt{c})^2,
$$

while the bulk lower edge remains pinned at $\lambda_M / \sigma_w^2 \xrightarrow{\text{a.s.}} (1 - \sqrt{c})^2$ and the trace mean converges to $\bar{\lambda} / \sigma_w^2 \xrightarrow{\text{a.s.}} 1 + \theta/M = 1 + \gamma$. Evaluate the limiting ratio gap for $T_{\text{RLR}}$ (at fixed $M$ as $N \to \infty$, $c \to 0$):
- Under $\mathcal{H}_0$: $T_{\text{RLR}} \to 1$ and $\gamma_{\text{RLR}}(\alpha) = 1 + 2\sqrt{c} + O(c + N^{-2/3} c^{-1/6}) \to 1$.
- Under $\mathcal{H}_1$: $T_{\text{RLR}} \to \frac{1 + M\gamma}{1 + \gamma} = 1 + \frac{(M - 1)\gamma}{1 + \gamma} > 1$ for every $M \ge 2$ and $\gamma > 0$!
Similarly for $T_{\text{MME}}$: under $\mathcal{H}_0$, $T_{\text{MME}} \to 1$, whereas under $\mathcal{H}_1$, $T_{\text{MME}} \to 1 + M\gamma > 1$. Because the $\mathcal{H}_1$ limit sits strictly above $1$ while the $\mathcal{H}_0$ threshold converges to $1$ at rate $O(\sqrt{M/N})$, choosing $N$ sufficiently large past $N_{\text{BBP}} = 1/(M\gamma^2)$ drives $P_D \to 1$ at fixed $P_{\text{FA}} = \alpha$ for *any* $\gamma > 0$.

*Part 3 (Colored-Noise Wall):* Under colored null noise $\boldsymbol{\Sigma}_w$ with $\lambda_{\max}(\boldsymbol{\Sigma}_w) = (1 + \delta_{\text{color}})\sigma_{\min}^2$ and unknown principal eigenvector, even as $N \to \infty$, $T_{\text{MME}} \to 1 + \delta_{\text{color}}$ under $\mathcal{H}_0$. Thus any robust threshold must satisfy $\gamma_{\text{MME}} \ge 1 + \delta_{\text{color}}$; any rank-$1$ signal with $M\gamma \le \delta_{\text{color}}$ produces $T_{\text{MME}} \le 1 + \delta_{\text{color}}$ when its steering vector aligns with $\lambda_{\min}(\boldsymbol{\Sigma}_w)$, re-creating a colored-noise wall at $\gamma_{\text{wall}}^{\text{color}} = \delta_{\text{color}}/M$. $\blacksquare$

---

### 2.5 Quantitative RMT Operating Table & Direct Audit of SeeFi's `b2-rmt-eigen`

**Table 2.1: Exact Marchenko–Pastur Edges, Tracy–Widom $F_1 / F_2$ Thresholds ($P_{\text{FA}} = 10^{-3}$), and BBP Detectability Floors** *(Exact analytical evaluations; $F_1^{-1}(0.999)=3.2724$, $F_2^{-1}(0.999)=1.4106$)*

| Sensing Configuration | $(M, N)$ & Field | Aspect $c = M / N_{\text{eff}}$ | MP Bulk $[\lambda_-, \lambda_+]/\sigma_w^2$ | RLR-GLRT Threshold $\gamma_{\text{RLR}}(10^{-3})$ | MME Threshold $\gamma_{\text{MME}}(10^{-3})$ | BBP Spike Floor $\theta_c = \sqrt{c}$ | Per-Channel BBP SNR $\theta_c / M$ |
|---|---|---:|---|---:|---:|---:|---:|
| **4-Element UCA Coherent SDR** | $(4, 64)$, $\mathbb{C}$ ($\beta=2$) | $0.0625$ | $[0.5625,\; 1.5625]$ | $1.7509$ | $3.1128$ | $0.2500$ | **$-12.04\text{ dB}$** |
| **Single-SDR 8-Tap Smoothed** | $(8, 128)$, $\mathbb{C}$ ($\beta=2$) | $0.0625$ | $[0.5625,\; 1.5625]$ | $1.6812$ | $2.9888$ | $0.2500$ | **$-15.05\text{ dB}$** |
| **SeeFi `b2-rmt-eigen` (Current)** | **$(12, 64)$, $\mathbb{R}$ ($\beta=1$)** | **$0.1905$** | **$[0.3176,\; 2.0633]$** | **$2.5050$** | $7.8871$ | **$0.4364$** | **$-14.39\text{ dB}$** |
| **Complex Phase-Coherent CSI** | $(12, 64)$, $\mathbb{C}$ ($\beta=2$) | $0.1875$ | $[0.3215,\; 2.0535]$ | $2.2418$ | $6.9735$ | $0.4330$ | **$-14.43\text{ dB}$** |
| **16-Tap Wideband SDR** | $(16, 256)$, $\mathbb{C}$ ($\beta=2$) | $0.0625$ | $[0.5625,\; 1.5625]$ | $1.6373$ | $2.9107$ | $0.2500$ | **$-18.06\text{ dB}$** |
| **32-Tap Deep Integration** | $(32, 1024)$, $\mathbb{C}$ ($\beta=2$) | $0.0312$ | $[0.6777,\; 1.3848]$ | $1.4155$ | $2.0888$ | $0.1768$ | **$-22.58\text{ dB}$** |

#### Direct Codebase Audit of `b2-rmt-eigen` in [csi_detectors.rs](../../crates/seefi-core/src/csi_detectors.rs)

Inspecting lines 222–225 and 478–570 of [csi_detectors.rs](../../crates/seefi-core/src/csi_detectors.rs) against Table 2.1 reveals four concrete mathematical insights:
1. **Exact Match to Roy's Largest Root GLRT:** `score_rmt_eigen_ratio` computes the sample covariance `cov` across `p = 12` NBVI-selected subcarriers over `n = 64` L2-normalized amplitude frames (`inv_n = 1.0 / ((n - 1) as f64)`), diagonalizes `cov` via `jacobi_symmetric_eigenvalues` ($\le 24$ cyclic sweeps, convergence $10^{-12}$, $\sim 1.7 \times 10^4$ flops $\approx 10\,\mu\text{s}$), and returns `max_eig / mean_eig`—identically $T_{\text{RLR}}$!
2. **Exact Agreement Between Analytical RMT Edge and Empirical Freeze Floor:** For $(p=12, n=64, \beta=1)$, Table 2.1 yields a white-noise Marchenko–Pastur bulk edge $\lambda_+ / \sigma_w^2 = 2.0633$ and an analytical $P_{\text{FA}} = 10^{-3}$ Tracy–Widom $F_1$ threshold of $\gamma_{\text{RLR}} = 2.5050$. In `calibrate_and_freeze` (line 224), SeeFi freezes `(mu_q + 5.5 * sd_q).max(max_q * 1.40).max(2.2)`—the hardcoded floor `2.2` sits cleanly above $\lambda_+ = 2.0633$, while the Day-1 quiet empirical term `(mu_q + 5.5 * sd_q)` automatically absorbs the **colored-noise anisotropy** of real indoor Wi-Fi subcarriers (Theorem 2.1 Part 3)!
3. **Why RLR Beats MME on `b2-rmt-eigen`:** At $c = 0.1905$, Table 2.1 shows that MME's threshold inflates to $7.8871$ because $\lambda_- = 0.3176$ is close to zero and strongly sensitive to any collinear subcarrier pair (which pushes $\lambda_{12} \to 0$ and explodes $\lambda_1/\lambda_{12}$ on quiet frames!). Choosing `T_RLR` over `T_MME` in `csi_detectors.rs` avoids near-zero denominator blow-ups completely.
4. **Why `NegativeControlAgcJump` Passes With Zero False Alarms:** Multiplicative AGC steps cancel *twice*—first by `normalized_amplitudes()`, and second by Theorem 2.1 Part 1's exact scale invariance of $T_{\text{RLR}}$!

---

## 3. Cyclostationary Feature Detection (CFD) — Sensing Down to $-18\text{ dB}$ Below Thermal Noise

Random-matrix detectors defeat **scalar** noise uncertainty, yet Theorem 2.1 Part 3 proved they still stall when stationary background noise is **colored** ($\boldsymbol{\Sigma}_w \neq \sigma_w^2 \mathbf{I}_M$, e.g., RF filter roll-off or uncalibrated adjacent-channel bleed). **Cyclostationary Feature Detection (CFD)** (Gardner, 1987, 1991; Dandawaté & Giannakis, 1994) shatters even the colored-noise wall by exploiting a symmetry that **no wide-sense stationary (WSS) noise process—white or colored, Gaussian or non-Gaussian—ever possesses**: periodic time-variation in second-order correlation.

### 3.1 Spectral Correlation Function (SCF) and Spectral Coherence (Gardner, 1991)

A zero-mean complex baseband signal $x(t)$ is **wide-sense cyclostationary (WSCS)** (or *polycyclostationary* with discrete cycle set $\mathcal{A}$) if its time-varying autocorrelation $R_x(t, \tau) \equiv \mathbb{E}\!\left[x\!\left(t + \frac{\tau}{2}\right) x^*\!\left(t - \frac{\tau}{2}\right)\right]$ is an almost-periodic function of $t$ admitting the generalized Fourier series expansion:

$$
R_x(t, \tau) = \sum_{\alpha \in \mathcal{A}} R_x^\alpha(\tau)\,e^{+j 2\pi \alpha t},
$$

where the **Cyclic Autocorrelation Function** at **cycle frequency** $\alpha \in \mathbb{R}$ and lag $\tau \in \mathbb{R}$ is the infinite-time (or ergodic ensemble) projection (Gardner, 1991):

$$
R_x^\alpha(\tau) \equiv \lim_{T \to \infty} \frac{1}{T} \int_{-T/2}^{T/2} x\!\left(t + \frac{\tau}{2}\right) x^*\!\left(t - \frac{\tau}{2}\right) e^{-j 2\pi \alpha t}\, dt.
$$

*(Note: For real/non-circular modulations such as BPSK or I/Q-imbalanced waveforms, one also defines the **conjugate cyclic autocorrelation** $R_{xx^*}^\alpha(\tau) \equiv \lim_{T\to\infty}\frac{1}{T}\int_{-T/2}^{T/2} x(t+\tau/2) x(t-\tau/2) e^{-j2\pi\alpha t}\,dt$, which vanishes identically for ideal circular QAM/OFDM but lights up under transmitter I/Q imbalance—bridging directly to Section 4.1!)*

Taking the Fourier transform of $R_x^\alpha(\tau)$ with respect to lag $\tau$ yields the **Spectral Correlation Function (SCF)**—also called the **Cyclic Spectral Density**—governed by **Gardner's Cyclic Wiener–Khinchin Theorem** (Gardner, 1987, 1991):

$$
S_x^\alpha(f) \equiv \int_{-\infty}^{\infty} R_x^\alpha(\tau)\,e^{-j 2\pi f \tau}\, d\tau = \lim_{\Delta t \to \infty} \lim_{T \to \infty} \frac{1}{\Delta t\, T} \int_{-\Delta t/2}^{\Delta t/2} X_T\!\left(t, f + \frac{\alpha}{2}\right) X_T^*\!\left(t, f - \frac{\alpha}{2}\right) dt,
$$

where $X_T(t, \nu) \equiv \int_{t - T/2}^{t + T/2} x(u)\,e^{-j 2\pi \nu u}\,du$ is the complex baseband sliding short-time Fourier spectrum. At $\alpha = 0$, $S_x^0(f) = S_x(f)$ reduces identically to the ordinary stationary Power Spectral Density (PSD). For $\alpha \neq 0$, $S_x^\alpha(f)$ measures the complex temporal cross-correlation between spectral bands separated by $\alpha$.

#### Exact Immunity to Arbitrary Colored Stationary Noise

For *any* wide-sense stationary noise process $w(t)$ with arbitrary unknown, time-invariant PSD $S_w(f)$ (even arbitrarily colored by HackRF anti-aliasing filters, coax reflections, or wideband interference):

$$
R_w(t, \tau) = R_w(\tau) \text{ (independent of } t\text{)} \;\Longrightarrow\; R_w^\alpha(\tau) \equiv 0 \quad \text{and} \quad S_w^\alpha(f) \equiv 0 \qquad \forall\,\alpha \neq 0!
$$

Therefore, for an additive observation $y(t) = s(t) + w(t)$ with signal and stationary noise independent:

$$
S_y^\alpha(f) = \begin{cases} S_s^0(f) + S_w^0(f), & \alpha = 0, \\ S_s^\alpha(f), & \alpha \neq 0. \end{cases}
$$

Normalizing the SCF by the geometric mean of the two ordinary PSDs defines the **Spectral Coherence Function** (complex correlation coefficient in $[0, 1]$):

$$
\rho_y^\alpha(f) \equiv \frac{S_y^\alpha(f)}{\sqrt{S_y^0\!\left(f + \frac{\alpha}{2}\right)\, S_y^0\!\left(f - \frac{\alpha}{2}\right)}}, \qquad 0 \le \bigl|\rho_y^\alpha(f)\bigr| \le 1.
$$

Under flat in-band SNR $\gamma = S_s^0(f)/S_w^0(f)$ across $f \pm \alpha/2$, the observed spectral coherence scales cleanly with SNR while remaining **100% immune to unknown scalar receiver gain**:

$$
\bigl|\rho_y^\alpha(f)\bigr| = \frac{\gamma}{1 + \gamma}\,\bigl|\rho_s^\alpha(f)\bigr|.
$$

---

### 3.2 Exact IEEE 802.11 OFDM Cyclic-Prefix Autocorrelation (Theorem 3.1)

Modern Wi-Fi waveforms (IEEE Std 802.11a/g/n/ac/ax) deliberately prepend a **Cyclic Prefix (CP)** of length $T_{\text{CP}}$ copied verbatim from the tail of every $T_u$-duration IFFT symbol block to diagonalize multipath convolution. For canonical 20 MHz IEEE 802.11a/n/ac (Normal Guard Interval; [03-wifi-csi-hardware-and-impairments.md](03-wifi-csi-hardware-and-impairments.md)):
- Subcarrier spacing: $\Delta f = 312.5\text{ kHz}$ ($64$-point FFT at $f_s = 20\text{ Msps}$).
- Useful IFFT symbol duration: **$T_u = 1/\Delta f = 3.2\,\mu\text{s}$** ($N_u = 64$ samples).
- Cyclic prefix duration: **$T_{\text{CP}} = T_u / 4 = 0.8\,\mu\text{s}$** ($N_{\text{CP}} = 16$ samples).
- Total OFDM symbol duration: **$T_{\text{sym}} = T_u + T_{\text{CP}} = 4.0\,\mu\text{s}$** ($N_{\text{sym}} = 80$ samples).
- **Exact OFDM symbol-rate cycle frequencies:**
  $$
  \alpha_k = \frac{k}{T_{\text{sym}}} = \frac{k}{4.0\,\mu\text{s}} = \mathbf{250\,k\text{ kHz}}, \qquad k \in \mathbb{Z}.
  $$

**Theorem 3.1 (Exact Closed-Form Cyclic Autocorrelation of Cyclic-Prefix OFDM; Bölcskei, 2001; Sutton, Nolan, & Doyle, 2008).**
*Model a baseband CP-OFDM signal with $N_{\text{act}}$ active subcarriers $\mathcal{K}_{\text{act}}$ carrying independent zero-mean symbols $\mathbb{E}[c_{m,n} c_{m',n'}^*] = \sigma_c^2 \delta_{m,m'}\delta_{n,n'}$ (total average power $P_s = N_{\text{act}} \sigma_c^2$) and rectangular symbol pulse $g(t) = \mathbf{1}_{[0, T_{\text{sym}})}(t)$:*

$$
x(t) = \sum_{m=-\infty}^{\infty} \sum_{n \in \mathcal{K}_{\text{act}}} c_{m,n}\, e^{+j 2\pi n \Delta f (t - m T_{\text{sym}} - T_{\text{CP}})}\, g(t - m T_{\text{sym}}).
$$

*Then $x(t)$ is wide-sense cyclostationary with fundamental period $T_{\text{sym}}$ (cycle frequencies $\alpha_k = k / T_{\text{sym}}$), and at the exact useful-symbol lag $\tau = \pm T_u$ its cyclic autocorrelation magnitude equals:*

$$
\bigl|R_x^{\alpha_k}(\pm T_u)\bigr| = P_s \, \kappa_k, \qquad \kappa_k \equiv \frac{T_{\text{CP}}}{T_{\text{sym}}}\,\left|\operatorname{sinc}\!\left(k\,\frac{T_{\text{CP}}}{T_{\text{sym}}}\right)\right|, \qquad \operatorname{sinc}(u) \equiv \frac{\sin(\pi u)}{\pi u},
$$

*and the total non-DC cyclic autocorrelation energy summed across all $k \neq 0$ satisfies the exact Parseval identity:*

$$
\sum_{k \in \mathbb{Z} \setminus \{0\}} \bigl|R_x^{\alpha_k}(T_u)\bigr|^2 = P_s^2\,\frac{T_{\text{CP}}}{T_{\text{sym}}}\left(1 - \frac{T_{\text{CP}}}{T_{\text{sym}}}\right).
$$

**Proof.**
Shift the time-varying correlation $R_x^{(+)}(t, \tau) \equiv \mathbb{E}[x(t + \tau)\, x^*(t)]$ (related to the symmetric convention $R_x(t, \tau)$ by an exact phase factor $e^{+j\pi\alpha\tau}$ that leaves $|R_x^\alpha(\tau)|$ invariant). Using symbol independence $\mathbb{E}[c_{m,n} c_{m',n'}^*] = \sigma_c^2\delta_{m,m'}\delta_{n,n'}$:

$$
R_x^{(+)}(t, \tau) = \sigma_c^2 \sum_{n \in \mathcal{K}_{\text{act}}} e^{+j 2\pi n \Delta f \tau} \sum_{m=-\infty}^{\infty} g(t + \tau - m T_{\text{sym}})\, g(t - m T_{\text{sym}}).
$$

Now evaluate at $\tau = +T_u$. Because $\Delta f\, T_u = 1$ identically, every subcarrier exponential collapses constructively to unity: $e^{+j 2\pi n \Delta f T_u} = e^{+j 2\pi n} = 1$, so $\sigma_c^2 \sum_{n \in \mathcal{K}_{\text{act}}} 1 = N_{\text{act}}\sigma_c^2 = P_s$! Meanwhile, the product of shifted rectangular windows $g(t + T_u - m T_{\text{sym}})\, g(t - m T_{\text{sym}})$ equals $1$ if and only if $0 \le t - m T_{\text{sym}} < T_{\text{sym}} - T_u = T_{\text{CP}}$, and $0$ elsewhere—a periodic rectangular pulse train of duty cycle $r = T_{\text{CP}} / T_{\text{sym}}$ and period $T_{\text{sym}}$:

$$
R_x^{(+)}(t, T_u) = P_s \sum_{m=-\infty}^{\infty} \mathbf{1}_{[m T_{\text{sym}},\; m T_{\text{sym}} + T_{\text{CP}})}(t).
$$

Computing the $k$-th Fourier series coefficient at $\alpha_k = k / T_{\text{sym}}$ over one period $[0, T_{\text{sym}})$ gives:

$$
R_x^{(+),\alpha_k}(T_u) = \frac{P_s}{T_{\text{sym}}}\int_{0}^{T_{\text{CP}}} e^{-j 2\pi (k / T_{\text{sym}}) t}\, dt = P_s\,\frac{T_{\text{CP}}}{T_{\text{sym}}}\,e^{-j\pi k T_{\text{CP}}/T_{\text{sym}}}\,\frac{\sin(\pi k T_{\text{CP}}/T_{\text{sym}})}{\pi k T_{\text{CP}}/T_{\text{sym}}}.
$$

Taking magnitudes yields $|R_x^{\alpha_k}(T_u)| = P_s\, r\, |\operatorname{sinc}(kr)|$ (and symmetrically for $\tau = -T_u$). Finally, by Parseval's theorem on the periodic pulse train $p(t) = \mathbf{1}_{[0, T_{\text{CP}})}(t)$:

$$
\sum_{k=-\infty}^{\infty} \bigl|R_x^{\alpha_k}(T_u)\bigr|^2 = \frac{P_s^2}{T_{\text{sym}}}\int_0^{T_{\text{sym}}} p(t)^2\, dt = P_s^2\,r,
$$

and subtracting the stationary $k = 0$ term $|R_x^0(T_u)|^2 = P_s^2 r^2$ leaves $\sum_{k \neq 0}|R_x^{\alpha_k}(T_u)|^2 = P_s^2\, r(1 - r)$. $\blacksquare$

**Table 3.1: Exact IEEE 802.11 OFDM Cyclic-Prefix Autocorrelation Harmonics Across PHY Modes** *(Exact analytical evaluations of Theorem 3.1)*

| IEEE 802.11 PHY Mode | $T_u$ ($\mu\text{s}$) | $T_{\text{CP}}$ ($\mu\text{s}$) | $T_{\text{sym}}$ ($\mu\text{s}$) | Fundamental $\alpha_1 = 1/T_{\text{sym}}$ | DC $\kappa_0$ ($\alpha=0$) | 1st $\kappa_1$ ($\pm\alpha_1$) | 2nd $\kappa_2$ ($\pm 2\alpha_1$) | 3rd $\kappa_3$ ($\pm 3\alpha_1$) | Non-DC Energy $\sum_{k\neq 0}\kappa_k^2$ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **802.11a/n/ac Normal GI** | $3.2$ | $0.8$ | $4.0$ | **$250.00\text{ kHz}$** | $0.2000$ | **$0.18710$** | $0.15137$ | $0.10091$ | **$0.16000$** |
| **802.11n/ac Short GI** | $3.2$ | $0.4$ | $3.6$ | **$277.78\text{ kHz}$** | $0.1111$ | **$0.10887$** | $0.10230$ | $0.09189$ | $0.09877$ |
| **802.11ax HE (0.8 $\mu$s GI)** | $12.8$ | $0.8$ | $13.6$ | **$73.53\text{ kHz}$** | $0.0588$ | **$0.05849$** | $0.05749$ | $0.05586$ | $0.05536$ |
| **802.11ax HE (1.6 $\mu$s GI)** | $12.8$ | $1.6$ | $14.4$ | **$69.44\text{ kHz}$** | $0.1111$ | **$0.10887$** | $0.10230$ | $0.09189$ | $0.09877$ |
| **802.11ax HE (3.2 $\mu$s GI)** | $12.8$ | $3.2$ | $16.0$ | **$62.50\text{ kHz}$** | $0.2000$ | **$0.18710$** | $0.15137$ | $0.10091$ | **$0.16000$** |

Notice two immediate PHY-fingerprinting consequences of Table 3.1:
- **Exact Spectral Null Verification:** For 802.11a/n/ac Normal GI ($r = 0.20$), $\kappa_4 = 0.04677$ and $\kappa_5 = 0.20|\operatorname{sinc}(1)| = \mathbf{0.00000}$—an exact zero at $\alpha_5 = 1/T_{\text{CP}} = 1.25\text{ MHz}$.
- **Protocol-Class Discrimination Without Demodulation:** Because 802.11a/n/ac ($T_u = 3.2\,\mu\text{s}, \alpha_1 = 250\text{ kHz}$) and 802.11ax HE ($T_u = 12.8\,\mu\text{s}, \alpha_1 \in \{62.50, 69.44, 73.53\}\text{ kHz}$) occupy completely disjoint points in the $(\tau, \alpha)$ plane—and LTE/5G NR occupy $T_u = 66.67\,\mu\text{s}$ ($\alpha_1 = 14.0\text{ kHz}$)—CFD classifies **wireless protocol standards** at deeply negative SNR without decoding a single payload bit or reading a single MAC address!

---

### 3.3 Dandawaté–Giannakis (1994) Asymptotic Chi-Squared GLRT and Sub-Thermal Detection Floor

Given $N$ complex baseband samples $y[0], \dots, y[N-1]$ at rate $f_s = 20\text{ Msps}$ ($N_u = f_s T_u = 64$), the finite-sample cyclic autocorrelation estimator at lag $N_u$ and cycle frequency $\alpha$ is:

$$
\hat{R}_y^\alpha(N_u) = \frac{1}{N} \sum_{n=N_u}^{N-1} y[n]\,y^*[n - N_u]\,e^{-j 2\pi (\alpha / f_s) n}.
$$

Stack the real and imaginary parts of $\hat{R}_y^{\alpha}(N_u)$ across $K$ distinct target cycles $\{\alpha^{(1)}, \dots, \alpha^{(K)}\}$ into $\hat{\mathbf{r}}_y \in \mathbb{R}^{2K}$. **Dandawaté and Giannakis (*IEEE TSP*, 1994)** proved that under $\mathcal{H}_0$ (any stationary mixing noise, even colored and non-Gaussian with unknown variance), $\hat{\mathbf{r}}_y$ is asymptotically multivariate normal:

$$
\sqrt{N}\,\hat{\mathbf{r}}_y \;\xrightarrow{\;d\;}\; \mathcal{N}(\mathbf{0}, \boldsymbol{\Sigma}_0),
$$

where the $2K \times 2K$ asymptotic covariance matrix $\boldsymbol{\Sigma}_0$ is estimated directly from the observed data via a frequency-smoothed cyclic periodogram of the lag-product sequence $z[n] = y[n]y^*[n - N_u]$ around $\alpha$ (completely bypassing any prior knowledge of $\sigma_w^2$ or $S_w(f)$!). Forming the quadratic **Dandawaté–Giannakis Generalized Likelihood Ratio Test (DG-GLRT)** yields an exact parameter-free chi-squared CFAR null law:

$$
\mathcal{T}_{\text{DG}} \equiv N\,\hat{\mathbf{r}}_y^T\,\hat{\boldsymbol{\Sigma}}_0^{-1}\,\hat{\mathbf{r}}_y \;\xrightarrow{\;d\;}\; \begin{cases} \chi^2_{2K}, & \text{under } \mathcal{H}_0, \\ \chi^2_{2K}(\lambda_{\text{DG}}), & \text{under } \mathcal{H}_1. \end{cases}
$$

#### Exact Sub-Thermal SNR Detection Floor Derivation

Evaluate $\mathcal{T}_{\text{DG}}$ analytically in white noise of variance $\sigma_w^2$ at lag $N_u = 64 > 0$. Because $w[n]$ and $w[n - N_u]$ are independent for $N_u > 0$:
1. $\mathbb{E}[\hat{R}_w^{\alpha}(N_u)] = 0$, and $\operatorname{Var}(\hat{R}_w^\alpha(N_u)) = \frac{\sigma_w^4}{N}$ (real and imaginary parts each have variance $\frac{\sigma_w^4}{2N}$).
2. For distinct cycles $\alpha_a \neq \alpha_b$ (including the conjugate pair $+\alpha_1$ and $-\alpha_1$ at fixed lag $+N_u$, since $2\alpha_1 / f_s = 0.025 \notin \mathbb{Z}$), $\mathbb{E}[\hat{R}_w^{\alpha_a}(N_u)\,(\hat{R}_w^{\alpha_b}(N_u))^*] = O(N^{-2}) \to 0$: the $K$ complex estimators are asymptotically **mutually independent**!
3. Under $\mathcal{H}_1$ at low SNR ($\gamma \ll 1$) with active transmit duty cycle $\eta_{\text{tx}} \in (0, 1]$ (where $\gamma = P_{\text{burst}}/\sigma_w^2$ is the in-burst SNR), the mean cyclic feature scales as $\eta_{\text{tx}}\kappa_k \gamma \sigma_w^2$, giving the exact non-centrality parameter:

$$
\lambda_{\text{DG}} = 2 N \, \eta_{\text{tx}}^2 \, \gamma^2 \sum_{m=1}^{K} \kappa_{(m)}^2 \quad \Longrightarrow \quad \gamma_{\min}(T_{\text{obs}}, \eta_{\text{tx}}) = \frac{1}{\eta_{\text{tx}}}\sqrt{\frac{\lambda_{\text{req}}(2K; \alpha, 1-\beta)}{2\,f_s T_{\text{obs}}\,\sum_{m=1}^{K}\kappa_{(m)}^2}}.
$$

**Table 3.2: Exact IEEE 802.11a/n/ac CP-OFDM Cyclostationary Minimum Detectable SNR ($f_s = 20\text{ Msps}$, $P_{\text{FA}} = 10^{-3}$, $P_D = 0.90$, Arbitrary Unknown Noise Variance)** *(Exact non-central $\chi^2_{2K}$ inversions)*

| Cycle Bank ($K$ Complex Cycles, $2K$ DOF) | $\sum \kappa_m^2$ | $\chi^2_{2K}$ Thresh $\eta(10^{-3})$ | Req. $\lambda_{\text{req}}(0.90)$ | $T_{\text{obs}} = 1\text{ ms}$ ($100\%$ / $10\%$ duty) | $T_{\text{obs}} = 10\text{ ms}$ ($100\%$ / $10\%$ duty) | $T_{\text{obs}} = 20\text{ ms}$ ($100\%$ / $10\%$ duty) | $T_{\text{obs}} = 50\text{ ms}$ ($100\%$ / $10\%$ duty) | $T_{\text{obs}} = 100\text{ ms}$ ($100\%$ / $10\%$ duty) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **$K = 1$** ($\alpha = +250\text{ kHz}$, $2$ DOF) | $0.03501$ | $13.816$ | $23.817$ | $-8.85$ / $+1.15\text{ dB}$ | **$-13.85$** / $-3.85\text{ dB}$ | **$-15.35$** / $-5.35\text{ dB}$ | **$-17.34$** / $-7.34\text{ dB}$ | **$-18.85$** / $-8.85\text{ dB}$ |
| **$K = 2$** ($\alpha = \pm 250\text{ kHz}$, $4$ DOF) | $0.07001$ | $18.467$ | $27.683$ | $-10.03$ / $-0.03\text{ dB}$ | **$-15.03$** / $-5.03\text{ dB}$ | **$-16.53$** / $-6.53\text{ dB}$ | **$-18.52$** / $-8.52\text{ dB}$ | **$-20.03$** / $-10.03\text{ dB}$ |
| **$K = 6$** ($\pm 250, \pm 500, \pm 750\text{ kHz}$, $12$ DOF) | $0.13620$ | $32.909$ | $37.009$ | $-10.84$ / $-0.84\text{ dB}$ | **$-15.84$** / $-5.84\text{ dB}$ | **$-17.34$** / $-7.34\text{ dB}$ | **$-19.33$** / $-9.33\text{ dB}$ | **$-20.84$** / $-10.84\text{ dB}$ |

Table 3.2 proves the headline result quantitatively: over a modest $10\text{--}100\text{ ms}$ dwell at $f_s = 20\text{ Msps}$, IEEE 802.11 CP cyclostationary detection reliably detects Wi-Fi transmissions at **$-13.8\text{ to }-20.8\text{ dB}$ SNR** (continuous bursts) and **$-3.8\text{ to }-10.8\text{ dB}$** even under blind $10\%$ intermittent duty-cycle averaging—**$10\text{ to }17\text{ dB}$ deeper than the Tandra–Sahai radiometric wall at $\pm 1\text{ dB}$ noise uncertainty**! Notice also the critical **duty-cycle asymmetry**: blind continuous averaging over silent air incurs a $1/\eta_{\text{tx}}$ ($+10\text{ dB}$ at $10\%$ duty) penalty in in-burst SNR, whereas burst-gated or sliding-window integration over active frames reduces that penalty to $1/\sqrt{\eta_{\text{tx}}}$ ($+5\text{ dB}$).

---

### 3.4 The FFT Accumulation Method (FAM; Roberts, Brown, & Loomis, 1991)

When the cycle frequency $\alpha$ and spectral support $f$ are not known *a priori* (blind wideband reconnaissance across the entire bifrequency plane $(f, \alpha)$), direct evaluation of $S_x^\alpha(f)$ costs $O(N^2)$ operations. The **FFT Accumulation Method (FAM)** (Roberts, Brown, & Loomis, *IEEE SPM* 1991) computes the complete 2D bifrequency plane using strictly radix-2 FFTs—making it a native fit for SeeFi's zero-dependency Cooley–Tukey FFT engine ([holography.rs](../../crates/seefi-core/src/holography.rs)):

1. **Stage 1 — Sliding Channelizer ($N'$-Point First FFT):** Partition $N$ samples into $P = \lfloor N / L \rfloor$ overlapping frames of length $N'$ with hop $L \le N'/4$ (preventing cycle-frequency aliasing across the channelizer passband). Apply a smooth data taper $a[m]$ (Hann/Hamming) and compute $P$ complex $N'$-point FFTs, then downconvert each sub-channel $k \in \{0, \dots, N'-1\}$ to baseband:
   $$
   X_T(rL, f_k) = \left(\sum_{m=0}^{N'-1} a[m]\, y[rL + m]\, e^{-j 2\pi k m / N'}\right) e^{-j 2\pi k r L / N'}, \qquad f_k = \frac{k}{N'} f_s.
   $$
2. **Stage 2 — Conjugate Channel Cross-Products:** For each frequency bin pair $(k, \ell)$ with center frequency $f_{k,\ell} = \frac{k + \ell}{2 N'} f_s$ and coarse cycle offset $\alpha_{k,\ell}^{(0)} = \frac{k - \ell}{N'} f_s$, form the $P$-sample slow-time cross-product $z_{k,\ell}[r] = X_T(rL, f_k)\, X_T^*(rL, f_\ell)$.
3. **Stage 3 — Slow-Time Accumulation ($P$-Point Second FFT):** Transform $z_{k,\ell}[r]$ across slow time $r = 0, \dots, P-1$ with a $P$-point radix-2 FFT to resolve fine cycle frequencies $\alpha_{k,\ell,q} = \alpha_{k,\ell}^{(0)} + \frac{q}{P L} f_s$:
   $$
   \hat{S}_y^{\alpha_{k,\ell,q}}(f_{k,\ell}) = \frac{1}{P} \sum_{r=0}^{P-1} z_{k,\ell}[r]\, g_{\text{sm}}[r]\, e^{-j 2\pi q r / P}.
   $$

- **Resolution & Smoothing Invariant:** Spectral resolution is $\Delta f = f_s / N'$, cycle resolution is $\Delta \alpha = f_s / (P L) \approx 1 / T_{\text{obs}}$, and the estimator variance scales inversely with the **spectral smoothing factor** $M_{\text{sm}} \equiv \Delta f / \Delta\alpha = P L / N'$. Reliable low-SNR SCF estimation demands $M_{\text{sm}} \ge 64\text{--}256$ (e.g., $N' = 64$, $L = 16$, $P = 2048 \implies N = 32\,768$, $\Delta f = 312.5\text{ kHz}$, $\Delta\alpha = 610\text{ Hz}$, $M_{\text{sm}} = 512$).
- **Complexity Trade-Off:** Full 2D FAM costs $O\!\left(P N' \log_2 N' + (N')^2 P \log_2 P\right)$ flops—orders of magnitude faster than $O(N^2)$, though still offline/diagnostic at $20\text{ Msps}$. By contrast, **targeted IEEE 802.11 CP-CAF** at fixed lag $N_u = 64$ and known $\alpha_k = 250k\text{ kHz}$ costs strictly **$O(N)$** ($1$ complex multiply-accumulate per sample per cycle), running easily in real time on a single pure-Rust CPU core!

```mermaid
flowchart LR
    A["Uncalibrated Baseband y[n] (Noise Uncertainty +/- 1-2 dB)"] --> B{"Detector Architecture"}
    B -->|"Scalar Power T_ED"| C["Hits Tandra-Sahai SNR Wall (-3.3 to +1.7 dB)"]
    B -->|"RMT Eigenvalues (T_RLR / T_MME)"| D["Breaks Scalar Wall via Scale Invariance (BBP Floor)"]
    D --> E["Stalls Only Under Unknown Colored Noise Anisotropy"]
    B -->|"Cyclostationary CP-CAF / FAM (alpha != 0)"| F["Nullifies Arbitrary Colored Stationary Noise"]
    F --> G["Detects 802.11 OFDM Down to -12 to -18 dB SNR"]
    G --> H["Bounded by SFO Smearing & Local Clock Spurs"]
```

### 3.5 Honest Physical Failure Modes of Cyclostationary Sensing

True to SeeFi's engineering discipline, four real-world impairments bound cyclostationary performance in the field:

1. **Sampling Frequency Offset (SFO) Cycle-Frequency Smearing:** Because the receiver ADC clock deviates from the transmitter symbol clock by $\epsilon_{\text{SFO}} = (f_{s,\text{RX}} - f_{s,\text{TX}})/f_s$ (typically $\pm 10\text{--}25\text{ ppm}$ on uncalibrated crystal oscillators), the observed cycle frequency shifts by $\delta\alpha_k = \epsilon_{\text{SFO}}\,\alpha_k$. Coherent integration loses $> 3.9\text{ dB}$ once $|\delta\alpha_k|\,T_{\text{obs}} \ge 0.5$, imposing a hard **maximum coherent dwell ceiling**:
   $$
   T_{\text{coh,max}}(k) = \frac{1}{2\,|\epsilon_{\text{SFO}}|\,\alpha_k} = \begin{cases} 100.0\text{ ms} & \text{at } \alpha_1 = 250\text{ kHz},\; |\epsilon_{\text{SFO}}| = 20\text{ ppm}, \\ 33.3\text{ ms} & \text{at } \alpha_3 = 750\text{ kHz},\; |\epsilon_{\text{SFO}}| = 20\text{ ppm}. \end{cases}
   $$
   Integrating past $T_{\text{coh,max}}$ without a fine $\alpha$-search grid smears the cyclic peak across adjacent $\Delta\alpha$ bins! (Note that **Carrier** Frequency Offset $\Delta f_{\text{CFO}}$ cancels out identically in $x(t+\tau)x^*(t) \propto e^{+j2\pi\Delta f_{\text{CFO}}\tau}$, contributing only a constant phase rotation $\phi_{\text{CFO}} = 2\pi\Delta f_{\text{CFO}} T_u$ that leaves $|R_x^\alpha(T_u)|$ untouched—a major advantage of CP-CAF over coherent matched filtering!)
2. **Cyclostationary Hardware Spurs (False-Alarm Trap):** Switching DC–DC buck regulators ($250\text{--}1000\text{ kHz}$ PWM!), USB 3.0 clocks, and HackRF's Si5351C fractional-N clock synthesizer are themselves *periodic* and thus **cyclostationary**! Any internal receiver spur near $250k\text{ kHz}$ will trigger a false alarm unless verified against a $50\,\Omega$-terminated noise-floor calibration run.
3. **Short Guard Interval & Severe Multipath Delay Spread:** Switching from 802.11n Normal GI ($0.8\,\mu\text{s}$) to Short GI ($0.4\,\mu\text{s}$) reduces $\kappa_1$ from $0.18710$ to $0.10887$ ($-4.70\text{ dB}$ in feature power, $-2.35\text{ dB}$ in SNR sensitivity), and outdoor/industrial channels with RMS delay spread $\tau_{\text{rms}} \gtrsim T_{\text{CP}}$ corrupt the copied prefix boundary.
4. **Stepped-Sweep Incompatibility:** Because `hackrf_sweep` outputs power-only FFT magnitude bins ([02-sdr-spectral-estimation-and-hackrf.md](02-sdr-spectral-estimation-and-hackrf.md)), cyclostationary sensing **cannot** run on `hackrf_sweep` CSV rows; it physically requires contiguous complex I/Q baseband frames over $\ge 1\text{--}20\text{ ms}$ on a single tuned channel.

---

## 4. RF Transmitter Fingerprinting (RFF) Physics, Wild-Environment Collapse, and Privacy Boundaries

### 4.1 Analog Hardware Impairment Physics: Why Identical Silicon Dies Emit Distinct Waveforms

Even when two wireless devices share the same IEEE 802.11 chipset, firmware, and transmit power setting, microscopic lithographic tolerances in semiconductor doping, bond-wire inductances, quartz-crystal cut angles, and passive matching components imprint deterministic, device-specific analog distortions onto every transmitted baseband waveform $x[n]$ (Danev, Zanetti, & Capkun, 2012). An exact end-to-end physical baseband impairment chain combines five distinct mechanisms:

#### 1. Nonlinear Power Amplifier (PA): Saleh (1981) and Memory Polynomial / Volterra Models

High-PAPR OFDM packets ($\text{PAPR} \approx 8\text{--}12\text{ dB}$) routinely push low-cost CMOS/GaAs Wi-Fi power amplifiers into nonlinear gain compression (AM–AM) and amplitude-dependent phase rotation (AM–PM). In **Saleh's canonical two-parameter memoryless model** (Saleh, 1981), an input envelope $r(t) = |x(t)|$ maps to output amplitude $A(r)$ and phase shift $\Phi(r)$:

$$
y_{\text{Saleh}}(t) = A\bigl(r(t)\bigr)\,\exp\!\Bigl(j\bigl[\arg x(t) + \Phi\bigl(r(t)\bigr)\bigr]\Bigr), \qquad A(r) = \frac{\alpha_a\,r}{1 + \beta_a r^2}, \qquad \Phi(r) = \frac{\alpha_\phi\,r^2}{1 + \beta_\phi r^2}.
$$

Using Saleh's classic parameters ($\alpha_a = 2.1587, \beta_a = 1.1517, \alpha_\phi = 4.0033, \beta_\phi = 9.1040$, saturation radius $r_{\text{sat}} = \beta_a^{-1/2} = 0.9318$):
- At $0\text{ dB}$ Input Back-Off (IBO, peak saturation): **$6.02\text{ dB}$ gain compression** and **$22.37^\circ$ AM–PM twist**.
- At $3\text{ dB}$ IBO: **$3.53\text{ dB}$ compression** and **$20.12^\circ$ phase twist**.
- At $6\text{ dB}$ IBO: **$1.95\text{ dB}$ compression** and **$16.76^\circ$ phase twist**.
- At $10\text{ dB}$ IBO (linear back-off): compression drops to **$0.83\text{ dB}$** and phase twist to $11.12^\circ$.

Wideband $20\text{--}160\text{ MHz}$ PAs also exhibit thermal and bias-network **memory effects**, captured by the **odd-order bandpass Memory Polynomial / Volterra expansion** (Morgan et al., 2006; Polak, Dolatshahi, & Goeckel, 2011):

$$
y_{\text{PA}}[n] = \sum_{p=0}^{P-1} \sum_{q=0}^{Q} a_{2p+1, q}\, x[n - q]\,\bigl|x[n - q]\bigr|^{2p}.
$$

Device-to-device variations in the complex Volterra kernels $\{a_{3,q}, a_{5,q}\}$ (directly linked to third-order intercept point $\text{IIP}_3/\text{OIP}_3$) warp outer QAM constellation points and imprint unique spectral-regrowth shoulders in the adjacent channel.

#### 2. Quadrature I/Q Modulator Imbalance and Carrier Feedthrough

Real direct-conversion mixers suffer amplitude gain imbalance $\epsilon_{\text{iq}} = (g_I - g_Q)/(g_I + g_Q)$ (typically $0.5\text{--}5\%$, or $0.04\text{--}0.4\text{ dB}$), quadrature phase skew $\theta_{\text{iq}}$ (typically $0.5^\circ\text{--}3.0^\circ$), and LO DC leakage $c_{\text{DC}}$ (Brik et al., 2008):

$$
x_{\text{IQ}}(t) = \mu\, x(t) + \nu\, x^*(t) + c_{\text{DC}}, \qquad \mu = \cos\!\frac{\theta_{\text{iq}}}{2} + j\epsilon_{\text{iq}}\sin\!\frac{\theta_{\text{iq}}}{2}, \qquad \nu = \epsilon_{\text{iq}}\cos\!\frac{\theta_{\text{iq}}}{2} - j\sin\!\frac{\theta_{\text{iq}}}{2}.
$$

The conjugate leakage $\nu\,x^*(t)$ mirrors subcarrier $+k$ onto subcarrier $-k$ with **Image Rejection Ratio (IRR)**:

$$
\text{IRR}_{\text{dB}} = 10\log_{10}\frac{|\mu|^2}{|\nu|^2} \approx -10\log_{10}\!\left(\epsilon_{\text{iq}}^2 + \frac{\theta_{\text{iq}}^2}{4}\right).
$$

For a typical commodity Wi-Fi IC with $\epsilon_{\text{iq}} = 0.02$ ($0.17\text{ dB}$) and $\theta_{\text{iq}} = 1.5^\circ$ ($0.0262\text{ rad}$), $\text{IRR} = \mathbf{32.43\text{ dB}}$. Mathematically connecting back to Section 3: whereas an ideal circular OFDM signal has zero conjugate cyclic correlation ($R_{xx^*}^\alpha(\tau) \equiv 0$), the image term $\nu\,x^*(t)$ creates a measurable conjugate spectral correlation proportional to $\mu\nu^*$!

#### 3. Carrier Frequency Offset (CFO), Oscillator Drift, and Phase Noise

IEEE 802.11 permits crystal tolerances up to $\pm 20\text{ ppm}$ ($\pm 48.7\text{ kHz}$ at $2.437\text{ GHz}$; $\pm 116.0\text{ kHz}$ at $5.800\text{ GHz}$), imparting a linear phase ramp $e^{+j 2\pi \Delta f_{\text{CFO}} t}$ plus device-specific PLL loop-filter phase noise $e^{+j\phi_{\text{PN}}(t)}$ ([07-electromagnetism-scattering-and-noise-physics.md](07-electromagnetism-scattering-and-noise-physics.md)).

#### 4. DAC Nonlinearities (INL/DNL) and Fractional-N Synthesizer Spurs

Differential and integral nonlinearities (DNL/INL) in the baseband DACs, reconstruction filter passband ripple, and fractional-N PLL reference spurs inject persistent sub-carrier phase/amplitude errors and deterministic spur lines ($-45\text{ to }-65\text{ dBc}$).

#### 5. Turn-On / Turn-Off RF Transient Envelopes

During the first $0.5\text{--}4.0\,\mu\text{s}$ of PA bias turn-on (preceding the L-STF preamble), bond-wire inductance, supply decoupling capacitance, and VCO pulling create a deterministic amplitude/phase ring-up trajectory (Danev, Zanetti, & Capkun, 2012). Capturing it cleanly demands high SNR ($> 20\text{ dB}$) and wide oversampling ($f_s \ge 40\text{--}100\text{ Msps}$).

---

### 4.2 Why MAC-Address Randomization Does NOT Stop Hardware RFF in Principle

Modern mobile operating systems (iOS, Android, Windows, Linux) randomize Layer-2 IEEE 802.11 source MAC addresses (`addr2`) during active probe requests and per-SSID associations to prevent passive Wi-Fi tracking. **However, MAC randomization operates strictly in digital software/MAC silicon (Layer 2); it leaves the physical analog RF front end (Layer 0) completely unaltered.**

Consequently, every probe request emitted by the same handset—regardless of its newly randomized 48-bit MAC header—still passes through the exact same quartz crystal, I/Q mixer, DAC, and nonlinear power amplifier. In controlled high-SNR laboratory captures, modulation-domain fingerprinters such as PARADIS (Brik et al., *MobiCom* 2008: frequency error, SYNC correlation, I/Q origin offset, magnitude/phase errors) and preamble residual classifiers (Vo-Huu, Vo-Huu, & Noubir, *WiSec* 2016; Vanhoef et al., *ASIACCS* 2016) demonstrated $> 95\text{--}99\%$ device identification across identical hardware models, proving that **Layer-2 MAC anonymization alone is cryptographically insufficient against a wideband physical-layer adversary with raw I/Q capture access**.

---

### 4.3 Why Lab RFF Classifiers Collapse in the Wild (Quantitative Drift Analysis)

Equally important—and routinely obscured by single-session deep-learning RFF papers—is **why real-world unconstrained RF fingerprinting breaks dramatically outside the training bench** (Al-Shawabka et al., *IEEE INFOCOM* 2020; Danev, Zanetti, & Capkun, 2012):

**Table 4.1: Hardware Fingerprint Feature Magnitudes vs. Uncontrolled Environmental & Channel Confounders** *(Exact analytical calculations and cited peer-reviewed ranges)*

| Physical Impairment / Feature | Typical Device-Specific Signature Magnitude | Dominant Real-World Confounder | Confounder Magnitude in the Wild | Signal-to-Confounder Verdict |
|---|---|---|---|---|
| **Carrier Frequency Offset (CFO)** | Intra-session clustering $\sim 50\text{--}300\text{ Hz}$ (over $\pm 20\text{ ppm}$ population) | AT-cut quartz thermal drift ($0.5\text{--}2.0\text{ ppm}/^\circ\text{C}$) & warm-up $\Delta T = 10^\circ\text{C}$ | **$12\text{--}49\text{ kHz}$** ($2.437\text{ GHz}$) / **$29\text{--}116\text{ kHz}$** ($5.800\text{ GHz}$) | **Swamped $100\times$** over minutes of device heating or RX LO drift |
| **Preamble / Subcarrier Residual** | Hardware passband ripple & DAC error: **$0.1\text{--}0.5\text{ dB}$**, $0.5^\circ\text{--}2^\circ$ | Indoor multipath frequency-selective fading $H_{\text{ch}}(f)$ across $20\text{ MHz}$ | **$10\text{--}25\text{ dB}$** amplitude notches, $30^\circ\text{--}180^\circ$ phase swings | **Channel is $20\text{--}40\text{ dB}$ louder!** Un-equalized CNNs memorize room position, not silicon |
| **Saleh / Volterra PA Nonlinearity** | 3rd-order IM $a_3|x|^2$: $-25\text{ to }-35\text{ dBc}$ near saturation ($0\text{--}3\text{ dB}$ IBO) | Transmit Power Control (TPC) $-10\text{ dB}$ step & MCS rate adaptation | Relative $a_3$ power drops **$-20\text{ dB}$** (PA backs into linear regime) | **Fingerprint vanishes** when AP/STA lowers TX power or switches MCS |
| **I/Q Imbalance ($\epsilon_{\text{iq}}, \theta_{\text{iq}}$)** | Image leakage $\text{IRR} \approx 28\text{--}38\text{ dB}$ ($\epsilon = 0.02, \theta = 1.5^\circ \Rightarrow 32.43\text{ dB}$) | Receiver's own I/Q imbalance $\nu_{\text{RX}}$ & channel conjugate coupling | RX $\text{IRR}_{\text{RX}} \approx 25\text{--}35\text{ dB}$ adds directly to $\nu_{\text{TX}}$ | **Cross-receiver collapse** when changing capture SDR or tuning frequency |
| **Turn-On Transient ($0.5\text{--}4\,\mu\text{s}$)** | Fine envelope/phase overshoot during PA ramp-up | Low SNR ($< 15\text{ dB}$), multipath smearing, antenna polarization shift | Noise variance swamps microsecond ramp slope; multipath blurs rise time | **Short-range LOS only**; degrades rapidly behind walls or past $\sim 5\text{--}10\text{ m}$ |

Al-Shawabka et al. (*IEEE INFOCOM* 2020) quantified this exact channel-dominance failure empirically on a large-scale DARPA RFMLS corpus ($10\,000$ Wi-Fi and ADS-B transmitters): deep neural RFF classifiers achieving **$> 98\%$ accuracy** when trained and evaluated on the *same day and antenna placement* collapsed to **$10\text{--}30\%$ accuracy** across different days or modest spatial shifts because the wireless channel $H_{\text{ch}}(f)$ outweighed the hardware residual $H_{\text{hw}}(f)$ by orders of magnitude—mirroring the exact Foldy–Lax room-memorization collapse proved for CSI neural models in [04-statistical-detection-and-evaluation.md](04-statistical-detection-and-evaluation.md) (§3) and [13-rf-holography-sar-and-passive-bistatic-radar.md](13-rf-holography-sar-and-passive-bistatic-radar.md) (§5)!

---

### 4.4 SeeFi's Strict Privacy-by-Design Architectural Exclusion Against RFF & Re-Identification

Synthesizing Sections 4.2 and 4.3 leads to a decisive ethical and engineering boundary: **RFF is simultaneously too dangerous to privacy (because raw I/Q captures *can* link randomized MAC addresses of nearby unconsented devices at close range) and too brittle in uncontrolled environments to justify collecting raw packet waveforms.**

Accordingly, SeeFi enforces **four non-negotiable privacy-by-design invariants** spanning policy, code, and CI enforcement ([04-statistical-detection-and-evaluation.md](04-statistical-detection-and-evaluation.md) §5, [repo_check.rs](../../crates/seefi-cli/src/repo_check.rs)):

1. **Zero Raw RF / Packet Capture Retention in Repository & Default Pipelines:** `FORBIDDEN_CAPTURE_EXTS` in [repo_check.rs](../../crates/seefi-cli/src/repo_check.rs) (lines 10–22) enforces a hard CI gate blocking `.iq`, `.cfile`, `.cf32`, `.cs8`, `.cu8`, `.cs16`, `.sc16`, `.pcap`, `.pcapng`, `.cap`, and `.sigmf-data` files from ever entering version control.
2. **Irreversible Layer-0 Feature Erasure in Track 1 & Track 2 Telemetry:**
   - Track 1 (`SweepRow` in [spectrum.rs](../../crates/seefi-core/src/spectrum.rs)) stores strictly **power-only band-aggregated FFT bins**, destroying packet preambles, turn-on transients, CFO, I/Q phase skew, and PA constellation distortions irreversibly before storage.
   - Track 2 (`CsiFrame` in [csi_frame.rs](../../crates/seefi-core/src/csi_frame.rs) and [csi_detectors.rs](../../crates/seefi-core/src/csi_detectors.rs)) operates strictly on **owned, consented lab links**, strips raw device-tracking identifiers, applies L2 amplitude normalization, and emits exclusively tri-state room-change verdicts (`ChangeDetected`, `NoChangeDetected`, `Abstain`).
3. **Protocol-Class Sensing Only — Strict Prohibition on Device/Person Re-Identification:** Any cyclostationary feature detector implemented in SeeFi is restricted strictly to **PHY-standard occupancy classification** (e.g., testing 802.11a/n/ac $\alpha_1 = 250\text{ kHz}$ vs. 802.11ax $\alpha_1 = 62.5\text{--}73.5\text{ kHz}$ vs. stationary noise). Building, shipping, or enabling individual transmitter fingerprinting, MAC deanonymization, cross-session device tracking, or human biometric/vital-sign classification is **explicitly prohibited** across `seefi-core`, `seefi-cli`, and `seefi-ui`.
4. **Non-Human Mechanical Fixtures for Wave 18 Mode 7:** Passive Bistatic Radar and Micro-Doppler STFT pipelines (Section 5) are specified and verified strictly against **calibrated non-human mechanical targets** (rotating twin-blade aluminum reflector, linear reciprocating carriage + mechanical pendulum arm) inside consented lab spaces.

---

## 5. Pure-Rust Zero-Dependency Implementation Spec for Wave 18 Mode 7 (`radar.rs` & `scene_radar.rs`)

Building directly on the passive bistatic physics introduced in [13-rf-holography-sar-and-passive-bistatic-radar.md](13-rf-holography-sar-and-passive-bistatic-radar.md) (§4), this section delivers the complete, self-contained, pure-Rust (`0` external crates, `#![forbid(unsafe_code)]`, deterministic IEEE 754 `f32`/`f64`) architectural specification for **Wave 18 Mode 7** (`Key 7` / `--mode radar` in `seefi-ui`, `seefi radar-verify`, and `seefi render-3d radar`), implemented in `crates/seefi-core/src/radar.rs` and `crates/seefi-core/src/scene_radar.rs`.

### 5.1 End-to-End Wave 18 Mode 7 Signal-Processing Pipeline

```mermaid
flowchart LR
    A["Coherent Dual-RX Streams: s_ref[n] & s_surv[n]"] --> B["Stage 1: ECA Zero-Doppler Clutter Cancellation (2K x 2K Lifted Hermitian Cholesky)"]
    B -->|"Residual s_ECA[n] (DSI Suppressed >= 60 dB)"| C["Stage 2: Batch-FFT Cross-Ambiguity Function (Fast-Time Range FFT + Slow-Time Hann Doppler FFT)"]
    C -->|"Range-Doppler Map chi[l, p]"| D["Stage 3: Iterative Hogbom / Kulpa CLEAN + CA-CFAR (Sub-Bin Parabolic Doppler Refinement)"]
    D -->|"Unmasked Weak Targets & Clean Residual"| E["Stage 4: Target Range-Bin Extraction & Hann STFT Micro-Doppler Spectrogram (75-87.5% Overlap)"]
    E --> F["scene_radar.rs (Key 7): 3D Bistatic Ellipsoids + Range-Doppler Map + Micro-Doppler HUD"]
    A -.->|"Optional Sub-Thermal Check (Gate 6)"| G["802.11 OFDM CP-CAF Detector (alpha = 250 kHz, lag = 3.2 us)"]
```

*(Hardware Honesty Invariant inherited from Monograph 13: live Passive Wi-Fi Radar physically requires a **shared-LO, phase-coherent dual-channel receiver** such as USRP B210, BladeRF 2.0, or KrakenSDR; a single-channel HackRF Pro cannot sample $s_{\text{ref}}[n]$ and $s_{\text{surv}}[n]$ simultaneously. In Mode 7, all synthetic fixtures carry `SourceKind::Synthetic` permanently badged on-screen and in CLI receipts.)*

---

### 5.2 Stage 1 — Exact ECA Zero-Doppler Clutter Cancellation via Lifted Hermitian Cholesky

As established in [13-rf-holography-sar-and-passive-bistatic-radar.md](13-rf-holography-sar-and-passive-bistatic-radar.md) (§4.1–4.3), direct-signal leakage (DSI) and zero-Doppler static wall echoes tower **$20\text{--}70\text{ dB}$** above weak moving target echoes in $s_{\text{surv}}[n]$. The **Extensive Cancellation Algorithm (ECA)** (Colone et al., 2009) constructs the $N \times K$ delayed-reference clutter subspace matrix $\mathbf{X} \in \mathbb{C}^{N \times K}$ spanning excess delays $k \in \{0, 1, \dots, K-1\}$ (with optional $D_c$ narrow Doppler columns if slow room drift is present, total basis width $K \le 32$):

$$
[\mathbf{X}]_{n, k} = \begin{cases} s_{\text{ref}}[n - k], & n \ge k, \\ 0, & n < k. \end{cases}
$$

With dimensionless Tikhonov diagonal loading $\epsilon = \delta_{\text{reg}} \cdot \frac{1}{K}\operatorname{tr}(\mathbf{X}^H \mathbf{X})$ (default $\delta_{\text{reg}} = 10^{-8}$ in `f64`), the exact ridge-regularized least-squares clutter weight vector $\hat{\boldsymbol{\alpha}} \in \mathbb{C}^K$ solves the $K \times K$ Hermitian positive-definite normal system:

$$
\mathbf{A}\,\hat{\boldsymbol{\alpha}} = \mathbf{b}, \qquad \mathbf{A} \equiv \mathbf{X}^H \mathbf{X} + \epsilon\,\mathbf{I}_K = \mathbf{A}_R + j\mathbf{A}_I \succ 0, \qquad \mathbf{b} \equiv \mathbf{X}^H \mathbf{s}_{\text{surv}} = \mathbf{b}_R + j\mathbf{b}_I,
$$

yielding the clutter-cancelled surveillance stream $\mathbf{s}_{\text{ECA}} = \mathbf{s}_{\text{surv}} - \mathbf{X}\hat{\boldsymbol{\alpha}}$.

#### Exact Pure-Rust Hermitian Cholesky Lift (Theorem 5.1)

To avoid implementing complex-number Cholesky pivoting while reusing the exact, battle-tested real symmetric positive-definite (SPD) Cholesky factorization already proven in [rti.rs](../../crates/seefi-core/src/rti.rs) and the exact Hermitian real-lifting algebra proven in Theorem 2.1 of [12-array-signal-processing-music-esprit-and-ftm.md](12-array-signal-processing-music-esprit-and-ftm.md) ([localize.rs](../../crates/seefi-core/src/localize.rs)), we lift $\mathbf{A}\hat{\boldsymbol{\alpha}} = \mathbf{b}$ into $\mathbb{R}^{2K \times 2K}$:

**Theorem 5.1 (Exact $2K \times 2K$ Real-Symmetric SPD Cholesky Equivalence for Complex ECA).**
*Let $\mathbf{A} = \mathbf{A}_R + j\mathbf{A}_I \in \mathbb{C}^{K \times K}$ be Hermitian positive-definite ($\mathbf{A} = \mathbf{A}^H \succ 0$, so $\mathbf{A}_R^T = \mathbf{A}_R$ and $\mathbf{A}_I^T = -\mathbf{A}_I$) with smallest eigenvalue $\lambda_{\min}(\mathbf{A}) \ge \epsilon > 0$. Define the real block system:*

$$
\tilde{\mathbf{A}} \equiv \begin{bmatrix} \mathbf{A}_R & -\mathbf{A}_I \\ \mathbf{A}_I & \mathbf{A}_R \end{bmatrix} \in \mathbb{R}^{2K \times 2K}, \qquad \tilde{\boldsymbol{\alpha}} \equiv \begin{bmatrix} \operatorname{Re}\hat{\boldsymbol{\alpha}} \\ \operatorname{Im}\hat{\boldsymbol{\alpha}} \end{bmatrix} \in \mathbb{R}^{2K}, \qquad \tilde{\mathbf{b}} \equiv \begin{bmatrix} \mathbf{b}_R \\ \mathbf{b}_I \end{bmatrix} \in \mathbb{R}^{2K}.
$$

*Then:*
1. *$\tilde{\mathbf{A}}$ is **strictly real symmetric positive-definite** ($\tilde{\mathbf{A}}^T = \tilde{\mathbf{A}} \succ 0$) with identical spectrum (each eigenvalue of $\mathbf{A}$ appearing with multiplicity $2$) and identical Euclidean condition number $\kappa_2(\tilde{\mathbf{A}}) = \kappa_2(\mathbf{A})$.*
2. *$\tilde{\mathbf{A}} = \mathbf{L}\mathbf{L}^T$ admits a unique real lower-triangular Cholesky factor $\mathbf{L} \in \mathbb{R}^{2K \times 2K}$ computable in $\frac{1}{3}(2K)^3 = \frac{8}{3}K^3$ flops, and $\tilde{\mathbf{A}}\tilde{\boldsymbol{\alpha}} = \tilde{\mathbf{b}}$ holds if and only if $\mathbf{A}\hat{\boldsymbol{\alpha}} = \mathbf{b}$.*
3. *In exact arithmetic as $\epsilon \to 0^+$, the ECA residual $\mathbf{s}_{\text{ECA}} = \mathbf{s}_{\text{surv}} - \mathbf{X}\hat{\boldsymbol{\alpha}}$ satisfies exact clutter orthogonality $\mathbf{X}^H \mathbf{s}_{\text{ECA}} = \mathbf{0}$, suppressing arbitrary stationary zero-Doppler DSI + static multipath down to machine-precision floating-point floor ($> 100\text{ dB}$ in `f64`).*

**Proof.**
Symmetry follows directly from $\mathbf{A}_R^T = \mathbf{A}_R$ and $(-\mathbf{A}_I)^T = \mathbf{A}_I$:

$$
\tilde{\mathbf{A}}^T = \begin{bmatrix} \mathbf{A}_R^T & \mathbf{A}_I^T \\ -\mathbf{A}_I^T & \mathbf{A}_R^T \end{bmatrix} = \begin{bmatrix} \mathbf{A}_R & -\mathbf{A}_I \\ \mathbf{A}_I & \mathbf{A}_R \end{bmatrix} = \tilde{\mathbf{A}}.
$$

For any nonzero $\tilde{\mathbf{z}} = [\mathbf{u}^T, \mathbf{v}^T]^T \in \mathbb{R}^{2K}$ associated with $\mathbf{z} = \mathbf{u} + j\mathbf{v} \in \mathbb{C}^K$:

$$
\tilde{\mathbf{z}}^T \tilde{\mathbf{A}} \tilde{\mathbf{z}} = \mathbf{u}^T \mathbf{A}_R \mathbf{u} + \mathbf{v}^T \mathbf{A}_R \mathbf{v} - \mathbf{u}^T \mathbf{A}_I \mathbf{v} + \mathbf{v}^T \mathbf{A}_I \mathbf{u} = \operatorname{Re}\!\left(\mathbf{z}^H \mathbf{A} \mathbf{z}\right) = \mathbf{z}^H \mathbf{A} \mathbf{z} \ge \lambda_{\min}(\mathbf{A})\,\|\tilde{\mathbf{z}}\|_2^2 > 0,
$$

because $\mathbf{z}^H \mathbf{A} \mathbf{z}$ is strictly real for Hermitian $\mathbf{A}$. Thus $\tilde{\mathbf{A}} \succ 0$, guaranteeing a unique real Cholesky factorization $\tilde{\mathbf{A}} = \mathbf{L}\mathbf{L}^T$ without pivoting. Expanding the block product $\tilde{\mathbf{A}}\tilde{\boldsymbol{\alpha}} = \tilde{\mathbf{b}}$ yields $\mathbf{A}_R\hat{\boldsymbol{\alpha}}_R - \mathbf{A}_I\hat{\boldsymbol{\alpha}}_I = \mathbf{b}_R$ and $\mathbf{A}_I\hat{\boldsymbol{\alpha}}_R + \mathbf{A}_R\hat{\boldsymbol{\alpha}}_I = \mathbf{b}_I$, identically the real and imaginary parts of $(\mathbf{A}_R + j\mathbf{A}_I)(\hat{\boldsymbol{\alpha}}_R + j\hat{\boldsymbol{\alpha}}_I) = \mathbf{b}_R + j\mathbf{b}_I$. Finally, $\mathbf{X}^H \mathbf{s}_{\text{ECA}} = \mathbf{X}^H \mathbf{s}_{\text{surv}} - (\mathbf{X}^H\mathbf{X})\hat{\boldsymbol{\alpha}} = \epsilon\hat{\boldsymbol{\alpha}} \to \mathbf{0}$ as $\epsilon \to 0^+$. $\blacksquare$

- **Computational Budget & Batch ECA (`ECA-B`) Notch Trade-Off:** For $K = 16$ taps ($2K = 32$), the lifted Cholesky factorization takes only $\frac{8}{3}(16)^3 = 10\,923$ flops ($\approx 4\,\mu\text{s}$ in `f64` pure Rust!). Forming $\mathbf{A} = \mathbf{X}^H \mathbf{X}$ via shifted inner products exploits Toeplitz/Hermitian symmetry, requiring only $K$ lag correlations of length $N$. When running **Batch ECA (`ECA-B`)** over sub-batches of duration $T_B$, the zero-Doppler cancellation notch widens to $\Delta f_{\text{notch}} \approx \pm \frac{1}{2 T_B}$; thus $T_B$ MUST satisfy $T_B \ge 2 / f_{D,\min}$ (e.g., $T_B \ge 0.25\text{ s}$ to avoid cancelling targets slower than $8\text{ Hz}$). Full-CPI ECA ($T_B = T_{\text{int}}$) creates the narrowest notch $\pm 1/(2 T_{\text{int}})$, preserving slow moving calibration fixtures cleanly.

---

### 5.3 Stage 2 — Batch-FFT Cross-Ambiguity Function (`CAF`) Engine

Following Colone et al. (2012) and [13-rf-holography-sar-and-passive-bistatic-radar.md](13-rf-holography-sar-and-passive-bistatic-radar.md) (§4.2), `compute_batch_caf` evaluates the discrete Cross-Ambiguity Function over $N = N_b \cdot N_{\text{blk}}$ complex samples partitioned into $N_b$ consecutive slow-time batches of length $N_{\text{blk}}$ (batch duration $T_{\text{blk}} = N_{\text{blk}} / f_s$, effective pulse-repetition rate $f_{\text{PRF}} = 1 / T_{\text{blk}}$):

1. **Zero-Padded Linear Fast-Time Correlation (Per Batch $b = 0, \dots, N_b - 1$):** Choose power-of-two $N_{\text{rfft}} \ge N_{\text{blk}} + L_{\max}$ (zero-padding guarantees **exact linear** lag correlation free of circular wrap-around contamination!). Zero-pad $\mathbf{s}_{\text{ECA}}^{(b)}$ and $\mathbf{s}_{\text{ref}}^{(b)}$ to length $N_{\text{rfft}}$, run `fft1d_inplace` (reused from [holography.rs](../../crates/seefi-core/src/holography.rs)), form $\tilde{C}^{(b)}[m] = \tilde{S}_{\text{ECA}}^{(b)}[m]\,(\tilde{S}_{\text{ref}}^{(b)}[m])^*$, and inverse-FFT to retain range bins $\ell \in \{0, \dots, L_{\max} - 1\}$:
   $$
   r_b[\ell] = \frac{1}{N_{\text{rfft}}} \sum_{m=0}^{N_{\text{rfft}}-1} \tilde{S}_{\text{ECA}}^{(b)}[m]\,\bigl(\tilde{S}_{\text{ref}}^{(b)}[m]\bigr)^*\, e^{+j 2\pi m \ell / N_{\text{rfft}}}.
   $$
2. **Hann-Windowed Slow-Time Doppler FFT (Per Range Bin $\ell = 0, \dots, L_{\max} - 1$):** Multiply $r_b[\ell]$ by the slow-time Hann taper $w_{\text{dop}}[b] = \frac{1}{2}\bigl(1 - \cos\frac{2\pi b}{N_b - 1}\bigr)$ (suppressing Doppler sidelobes from $-13.3\text{ dB}$ to $-31.5\text{ dB}$ at exact coherent processing loss $L_{\text{Hann}} = 10\log_{10}(3/2) = 1.7609\text{ dB}$), zero-pad to $N_{\text{dfft}} \ge N_b$, and run `fft1d_inplace` followed by FFT-shift onto centered Doppler frequencies $f_D[p] \in [-f_{\text{PRF}}/2, +f_{\text{PRF}}/2)$:
   $$
   \chi[\ell, p] = \sum_{b=0}^{N_b - 1} w_{\text{dop}}[b]\, r_b[\ell]\, e^{-j 2\pi b p / N_{\text{dfft}}}.
   $$
3. **Intra-Batch Doppler Coherence Guard:** Neglecting intra-batch phase rotation incurs coherent sinc roll-off $-20\log_{10}|\operatorname{sinc}(f_D T_{\text{blk}})|$. At $f_s = 20\text{ Msps}$ with $N_{\text{blk}} = 16\,384$ ($T_{\text{blk}} = 0.8192\text{ ms}$, $f_{\text{PRF}} = 1\,220.7\text{ Hz}$), the roll-off is merely **$0.010\text{ dB}$ at $32\text{ Hz}$** and **$0.139\text{ dB}$ at $120\text{ Hz}$**!
4. **Interactive Dual-Scale Operation in Mode 7:**
   - **Offline Full-Rate Replay (`f_s = 20 Msps`):** $N_{\text{blk}} = 16\,384$, $N_{\text{rfft}} = 32\,768$, $N_b = 512$ ($T_{\text{int}} = 0.419\text{ s}$, $\Delta f_D = 2.38\text{ Hz}$), exact linear range bin $\Delta R_b = c/f_s = 14.99\text{ m}$ (or $3.75\text{ m}$ at $80\text{ Msps}$).
   - **Real-Time 60 fps Synthetic Verification & 3D Interactive Mode (`radar.rs` default):** Exact **bandwidth-scaled coherent baseband** with $N_b = 128$ slow-time batches at $f_{\text{PRF}} = 256\text{ Hz}$ ($T_{\text{int}} = 0.50\text{ s}$, $\Delta f_D = 2.0\text{ Hz}$, unambiguous Doppler $[-128, +128)\text{ Hz}$), $N_{\text{blk}} = 128$ complex chips per batch ($N = 16\,384$ complex samples total, $N_{\text{rfft}} = 256$, $L_{\max} = 64$ range cells scaled to explicit physical bandwidth $B \in \{20, 80, 160\}\text{ MHz}$). Total compute cost: $128 \times 3 \times 256\log_2(256) + 64 \times 256\log_2(256) \approx 0.92\text{ M}$ real-equivalent flops (**$< 1.5\text{ ms}$ single-threaded safe Rust!**).

---

### 5.4 Stage 3 — Iterative Högbom / Kulpa `CLEAN` Weak-Target Unmasking

After `ECA` removes zero-Doppler clutter, a single bright moving target (e.g., strong fixture at $0\text{ dB}$ relative amplitude) casts non-zero range–Doppler CAF sidelobes ($-13\text{ to }-20\text{ dB}$ from finite bandwidth and random OFDM autocorrelation pedestal $1/\sqrt{N}$) that completely bury a weaker secondary target at $-22\text{ dB}$. Iterative time-domain `CLEAN` (Högbom, 1974; Kulpa, 2008) peels off dominant scatterers sequentially:

1. **Initialize:** Set $\mathbf{s}^{(0)} \leftarrow \mathbf{s}_{\text{ECA}}$, empty clean detection list $\mathcal{D} \leftarrow \emptyset$.
2. **Iterate ($q = 0, 1, \dots, Q_{\max} - 1$):**
   - Compute residual CAF $\chi^{(q)}[\ell, p]$ via `compute_batch_caf(&s_q, s_ref)`.
   - Locate global peak $(\hat{\ell}_q, \hat{p}_q) = \arg\max_{\ell, p} |\chi^{(q)}[\ell, p]|^2$.
   - Estimate local Cell-Averaging CFAR (CA-CFAR) background mean power $\hat{\mu}_{\text{bg}}$ excluding a $(2 G_r + 1) \times (2 G_d + 1)$ guard window around $(\hat{\ell}_q, \hat{p}_q)$ (default $G_r = 2, G_d = 3$). For exponential speckle power $|\chi|^2 / \hat{\mu}_{\text{bg}} \sim \operatorname{Exp}(1)$, set threshold $\tau_{\text{CFAR}} = -\ln(P_{\text{FA,cell}})$ (e.g., $P_{\text{FA,cell}} = 10^{-5} \implies \tau_{\text{CFAR}} = 11.513$, i.e., $+10.61\text{ dB}$, or conservative $+13.5\text{ dB}$ matching `HOLOGRAM_CFAR_DB` in [holography.rs](../../crates/seefi-core/src/holography.rs)). If $|\chi^{(q)}[\hat{\ell}_q, \hat{p}_q]|^2 / \hat{\mu}_{\text{bg}} < \tau_{\text{CFAR}}$, **terminate** cleanly!
   - **Sub-Bin Parabolic Doppler Interpolation (Mandatory for Clean Subtraction):** Because an off-grid Doppler mismatch of $0.5\,\Delta f_D$ leaves a $-3.9\text{ dB}$ split-dipole residual, fit a 3-point log-magnitude parabola across $y_{-1} = \ln|\chi^{(q)}[\hat{\ell}_q, \hat{p}_q - 1]|$, $y_0 = \ln|\chi^{(q)}[\hat{\ell}_q, \hat{p}_q]|$, $y_{+1} = \ln|\chi^{(q)}[\hat{\ell}_q, \hat{p}_q + 1]|$:
     $$
     \delta_p = \frac{1}{2}\,\frac{y_{-1} - y_{+1}}{y_{-1} - 2 y_0 + y_{+1}} \in \left[-\tfrac{1}{2}, +\tfrac{1}{2}\right], \qquad \hat{f}_{D,q} = \left(\hat{p}_q - \frac{N_{\text{dfft}}}{2} + \delta_p\right)\frac{f_{\text{PRF}}}{N_{\text{dfft}}}.
     $$
   - **Exact Time-Domain Complex Projection & Damped Subtraction:** Form the unit-delayed, Doppler-modulated reference atom $d_q[n] = s_{\text{ref}}[n - \hat{\ell}_q]\, e^{+j 2\pi \hat{f}_{D,q} n / f_s}$, compute its exact least-squares complex projection $\hat{\alpha}_q$, and subtract with loop gain $\gamma_{\text{clean}} \in (0, 1]$ (default $\gamma_{\text{clean}} = 0.85$):
     $$
     \hat{\alpha}_q = \frac{\sum_{n=\hat{\ell}_q}^{N-1} s^{(q)}[n]\, d_q^*[n]}{\sum_{n=\hat{\ell}_q}^{N-1} |d_q[n]|^2}, \qquad s^{(q+1)}[n] = s^{(q)}[n] - \gamma_{\text{clean}}\,\hat{\alpha}_q\, d_q[n].
     $$
   - Append (or merge if within $1$ range bin and $1$ Doppler bin of an existing detection) $(\hat{\ell}_q, \hat{f}_{D,q}, \gamma_{\text{clean}}\hat{\alpha}_q)$ into $\mathcal{D}$.

**Proposition 5.1 (Strict Energy-Monotonic Convergence of Time-Domain Damped CLEAN).**
*For any loop gain $\gamma_{\text{clean}} \in (0, 2)$ and exact projection $\hat{\alpha}_q = \langle \mathbf{s}^{(q)}, \mathbf{d}_q \rangle / \|\mathbf{d}_q\|_2^2$, each non-trivial `CLEAN` step strictly decreases residual surveillance energy by the exact identity:*

$$
\left\|\mathbf{s}^{(q+1)}\right\|_2^2 = \left\|\mathbf{s}^{(q)}\right\|_2^2 - \gamma_{\text{clean}}\left(2 - \gamma_{\text{clean}}\right)\,\frac{\left|\langle \mathbf{s}^{(q)}, \mathbf{d}_q \rangle\right|^2}{\|\mathbf{d}_q\|_2^2} \;<\; \left\|\mathbf{s}^{(q)}\right\|_2^2.
$$

**Proof.** Expand $\|\mathbf{s}^{(q)} - \gamma_{\text{clean}}\hat{\alpha}_q \mathbf{d}_q\|_2^2 = \|\mathbf{s}^{(q)}\|_2^2 - 2\gamma_{\text{clean}}\operatorname{Re}(\hat{\alpha}_q^*\langle \mathbf{s}^{(q)}, \mathbf{d}_q \rangle) + \gamma_{\text{clean}}^2|\hat{\alpha}_q|^2\|\mathbf{d}_q\|_2^2$. Substituting $\hat{\alpha}_q = \langle \mathbf{s}^{(q)}, \mathbf{d}_q \rangle / \|\mathbf{d}_q\|_2^2$ gives $\operatorname{Re}(\hat{\alpha}_q^*\langle \mathbf{s}^{(q)}, \mathbf{d}_q \rangle) = |\hat{\alpha}_q|^2\|\mathbf{d}_q\|_2^2 = |\langle \mathbf{s}^{(q)}, \mathbf{d}_q \rangle|^2 / \|\mathbf{d}_q\|_2^2$, yielding $\|\mathbf{s}^{(q)}\|_2^2 - (2\gamma_{\text{clean}} - \gamma_{\text{clean}}^2)\,|\langle \mathbf{s}^{(q)}, \mathbf{d}_q \rangle|^2 / \|\mathbf{d}_q\|_2^2$. Since $\gamma_{\text{clean}}(2 - \gamma_{\text{clean}}) > 0$ on $(0, 2)$ and peaks at $\gamma_{\text{clean}} = 1$, residual energy is strictly monotonically decreasing and bounded below by $0$. Choosing $\gamma_{\text{clean}} = 0.85$ retains $97.75\%$ of the single-step maximum reduction while preventing cross-talk overshoots when two scatterers partially overlap in range–Doppler! $\blacksquare$

---

### 5.5 Stage 4 — Chen–Boulic–Thalmann Mechanical & Articulated Micro-Doppler STFT Spectrogram

Once `CLEAN` identifies an active target range cell $\hat{\ell}_q$, extracting the slow-time complex range-compressed sequence $u_q[b] = r_b[\hat{\ell}_q]$ (after ECA) captures its exact bistatic phase history across all moving sub-scatterers $i = 1, \dots, N_{\text{sc}}$ (Chen et al., *IEEE TAES* 2006; Boulic, Magnenat-Thalmann, & Thalmann, 1990):

$$
u_q[b] = \sum_{i=1}^{N_{\text{sc}}} \sqrt{\sigma_i}\,\exp\!\left(-j\frac{2\pi}{\lambda}\Bigl(\|\mathbf{r}_i(t_b) - \mathbf{p}_{\text{TX}}\|_2 + \|\mathbf{r}_i(t_b) - \mathbf{p}_{\text{RX}}\|_2\Bigr)\right) + \eta_q[b],
$$

with exact instantaneous bistatic Doppler frequency per sub-scatterer:

$$
f_{D,i}(t) = -\frac{2}{\lambda}\bigl(\mathbf{v}_i(t)\cdot\hat{\mathbf{b}}_i(t)\bigr)\cos\!\left(\frac{\beta_i(t)}{2}\right),
$$

matching the exact bistatic phase-gradient norm $\cos(\beta_i / 2) = \|\hat{\mathbf{u}}_1 + \hat{\mathbf{u}}_2\|_2 / 2$ already verified in [fresnel.rs](../../crates/seefi-core/src/fresnel.rs) and [13-rf-holography-sar-and-passive-bistatic-radar.md](13-rf-holography-sar-and-passive-bistatic-radar.md) (§4.4).

#### Privacy-Compliant Mechanical Calibration Kinematics (`RadarFixtureKind`)

In strict adherence to Section 4.4, `radar.rs` ships **non-human mechanical calibration fixtures** that reproduce every classical Chen–Boulic–Thalmann multi-component time–frequency signature analytically without modeling or identifying human subjects:

1. **Rotating Twin-Blade Aluminum Calibration Rotor (`TwinBladeRotor`):** Two rigid reflector blades of tip radius $L_b = 0.25\text{ m}$ (each discretized into $N_{\text{seg}} = 8$ Huygens segments along $[-L_b, +L_b]$) spinning at $f_{\text{rot}} = 2.0\text{ Hz}$ ($\Omega = 4\pi\text{ rad/s}$, tip speed $v_{\text{tip}} = \Omega L_b = \pi\text{ m/s} = 3.1416\text{ m/s}$). Exact backscatter ($\beta = 0$) tip micro-Doppler envelopes:
   - At $2.437\text{ GHz}$ ($\lambda_1 = 12.3017\text{ cm}$): **$f_{D,\max} = \pm 51.08\text{ Hz}$**, blade-flash cadence **$2 f_{\text{rot}} = 4.0\text{ Hz}$** ($T_{\text{flash}} = 0.250\text{ s}$).
   - At $5.800\text{ GHz}$ ($\lambda_2 = 5.1688\text{ cm}$): **$f_{D,\max} = \pm 121.56\text{ Hz}$**, blade-flash cadence **$4.0\text{ Hz}$** (requires $f_{\text{PRF}} \ge 256\text{ Hz}$ for unaliased capture!).
2. **Articulated Linear Carriage + Pendulum Arm (`CarriagePendulum`):** A motorized lab carriage translating along $x(t) = x_0 + v_0 t$ ($v_0 = 1.0\text{ m/s}$, main reflector RCS $\sigma_0 = 1.0$) carrying a counter-swinging rigid mechanical pendulum rod of length $L_p = 0.35\text{ m}$ oscillating at $f_{\text{osc}} = 1.5\text{ Hz}$ ($\theta(t) = \theta_{\max}\sin(2\pi f_{\text{osc}} t)$, $\theta_{\max} = 35^\circ$, tip velocity excursion $\pm 2.01\text{ m/s}$)—generating the exact **central bulk-velocity spine plus braided sinusoidal sidebands** characteristic of articulated Boulic–Thalmann kinematics!

#### Oversampled Hann STFT Micro-Doppler Spectrogram (`compute_micro_doppler_stft`)

To honor the Heisenberg–Gabor uncertainty principle and escape Balian–Low leakage ([06-mathematics-time-frequency-and-inverse-theory.md](06-mathematics-time-frequency-and-inverse-theory.md) §1), `compute_micro_doppler_stft` applies an **$8\times$ oversampled** Hann-windowed STFT ($N_w = 64$ frames = $0.25\text{ s}$ at $f_{\text{PRF}} = 256\text{ Hz}$, $\Delta f_{\text{STFT}} = 4.0\text{ Hz}$; hop $H_w = 8$ frames = $31.25\text{ ms}$, $87.5\%$ overlap; zero-padded FFT size $N_{\text{stft}} = 128$):

$$
\mathcal{S}[t_m, p] = 10\log_{10}\!\left(\left|\sum_{k=0}^{N_w - 1} w_{\text{Hann}}[k]\, u_q[m H_w + k]\, e^{-j 2\pi k p / N_{\text{stft}}}\right|^2 + \epsilon_{\text{floor}}\right) \qquad [\text{dB rel. peak}].
$$

---

### 5.6 Pure-Rust Zero-Dependency Module Blueprint (`radar.rs` & `scene_radar.rs`)

```rust
// Architectural blueprint for `crates/seefi-core/src/radar.rs`
// Strictly zero external crates, `#![forbid(unsafe_code)]`, deterministic IEEE 754 `f32`/`f64`.
// Reuses `Complex32` & radix-2 `fft1d_inplace` from `crate::holography`,
// real SPD Cholesky factorization pattern from `crate::rti`,
// and `Vec3` / `SourceKind` / `RtiRoomGeometry` from `crate::render3d`, `crate::provenance`, `crate::rti`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadarFixtureKind {
    /// Two-point rigid moving calibration targets (strong + weak) testing CLEAN unmasking.
    DualTargetContrast,
    /// Rotating twin-blade aluminum reflector testing micro-Doppler tip bandwidth & flash cadence.
    TwinBladeRotor,
    /// Linear reciprocating lab carriage + mechanical pendulum arm (articulated sidebands).
    CarriagePendulum,
    /// Null scene (DSI + static multipath + thermal noise only) verifying zero false alarms.
    NullSceneH0,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassiveRadarConfig {
    /// Carrier frequency in Hz (canonical: `2_437_000_000.0` or `5_800_000_000.0`).
    pub carrier_hz: f64,
    /// Effective complex baseband sample rate in Hz (sets range bin c / f_s).
    pub sample_rate_hz: f64,
    /// Number of slow-time CAF batches (power of 2, e.g., `128`).
    pub num_batches: usize,
    /// Complex samples per slow-time batch (power of 2, e.g., `128` interactive / `16_384` full-rate).
    pub batch_len: usize,
    /// Number of retained bistatic excess-range bins (e.g., `64`).
    pub num_range_bins: usize,
    /// Number of zero-Doppler ECA clutter taps `K` (`1 <= K <= 32`, default `16`).
    pub eca_taps: usize,
    /// Dimensionless Tikhonov loading for lifted 2K x 2K Hermitian Cholesky (default `1e-8`).
    pub eca_diag_loading: f64,
    /// CLEAN loop damping gain in `(0.0, 1.0]` (default `0.85`).
    pub clean_gain: f64,
    /// Maximum CLEAN iterations (default `8`).
    pub clean_max_iters: usize,
    /// CA-CFAR detection threshold above local residual mean power in dB (default `13.5` dB).
    pub cfar_threshold_db: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EcaResult {
    /// Clutter-cancelled complex surveillance stream `s_ECA`.
    pub cleaned_surv: Vec<Complex32>,
    /// Measured zero-Doppler DSI + static clutter power suppression in dB.
    pub suppression_db: f32,
    /// Normalized clutter-subspace orthogonality residual `||X^H s_ECA||_inf / ||X^H s_surv||_inf`.
    pub orthogonality_residual: f64,
    /// Condition-number proxy (max/min diagonal of Cholesky factor `L`).
    pub cholesky_diag_ratio: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CleanDetection {
    /// Detected excess-range bin index.
    pub range_bin: usize,
    /// Bistatic excess range `R_b = range_bin * c / f_s` (meters).
    pub bistatic_excess_range_m: f32,
    /// Parabolically refined Doppler frequency (Hz).
    pub doppler_hz: f32,
    /// Equivalent monostatic radial velocity `v = lambda * f_D / 2` (m/s).
    pub radial_velocity_mps: f32,
    /// Peak SNR above local CA-CFAR residual background (dB).
    pub snr_db: f32,
    /// Iteration index (`0`-based) at which CLEAN unmasked this target.
    pub clean_iter: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CafRangeDopplerMap {
    /// Number of range bins (rows) and Doppler bins (columns, centered at 0 Hz).
    pub num_range_bins: usize,
    pub num_doppler_bins: usize,
    /// Power grid in `dB rel. peak`, row-major `[r * num_doppler_bins + d]`.
    pub power_db: Vec<f32>,
    /// Range bin spacing (meters) and Doppler bin spacing (Hz).
    pub range_step_m: f32,
    pub doppler_step_hz: f32,
    /// Unambiguous Doppler span `[-prf/2, +prf/2)` in Hz.
    pub prf_hz: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MicroDopplerSpectrogram {
    /// Number of STFT time columns and centered Doppler frequency rows.
    pub num_time_frames: usize,
    pub num_doppler_bins: usize,
    /// Relative spectrogram power in `dB rel. peak`.
    pub power_db: Vec<f32>,
    /// Time step per STFT hop (seconds) and Doppler spacing (Hz).
    pub hop_sec: f32,
    pub doppler_step_hz: f32,
    /// Measured peak envelope Doppler magnitude (Hz).
    pub measured_peak_doppler_hz: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PassiveRadarFrame {
    /// Explicit provenance (`SourceKind::Synthetic` for all Mode 7 simulations).
    pub source: SourceKind,
    pub config: PassiveRadarConfig,
    pub fixture: RadarFixtureKind,
    pub eca: EcaResult,
    pub caf_pre_eca: CafRangeDopplerMap,
    pub caf_post_eca: CafRangeDopplerMap,
    pub caf_post_clean: CafRangeDopplerMap,
    pub detections: Vec<CleanDetection>,
    pub clean_residual_energy: Vec<f64>,
    pub micro_doppler: MicroDopplerSpectrogram,
}
```

Core public entry points in `crates/seefi-core/src/radar.rs`:
- `pub fn eca_clutter_cancel(surv: &[Complex32], reference: &[Complex32], taps: usize, diag_loading: f64) -> Result<EcaResult, CoreError>`
- `pub fn compute_batch_caf(surv: &[Complex32], reference: &[Complex32], cfg: &PassiveRadarConfig) -> Result<CafRangeDopplerMap, CoreError>`
- `pub fn run_clean_unmasking(surv_eca: &[Complex32], reference: &[Complex32], cfg: &PassiveRadarConfig) -> Result<(CafRangeDopplerMap, Vec<CleanDetection>, Vec<f64>), CoreError>`
- `pub fn compute_micro_doppler_stft(slow_time: &[Complex32], prf_hz: f64, win_len: usize, hop: usize, fft_len: usize) -> Result<MicroDopplerSpectrogram, CoreError>`
- `pub fn detect_ofdm_cp_cyclostationary(samples: &[Complex32], lag_samples: usize, cycle_freq_norm: f64) -> (f64, f64)` *(returns `(chi2_stat, estimated_coherence)` at target $\alpha = k / T_{\text{sym}}$ for Gate 6)*
- `pub fn run_canonical_passive_radar(fixture: RadarFixtureKind, time_sec: f32) -> Result<PassiveRadarFrame, CoreError>`
- `pub fn verify_passive_radar_gates() -> Result<RadarVerificationReport, CoreError>`

---

### 5.7 Six Mandatory Automated Verification Gates (`seefi radar-verify`)

Mirroring `seefi rti-verify`, `seefi localize-verify`, and `seefi holography-verify` ([spatial-3d-verification.md](../spatial-3d-verification.md)), Wave 18 Mode 7 must pass **six deterministic mathematical verification gates** in `cargo test` and CI before any golden Mode 7 still is committed:

**Table 5.1: Mandatory Automated Verification Gates for Wave 18 Mode 7 (`seefi radar-verify`)**

| Gate | Physical & Mathematical Phenomenon Verified | Deterministic Test Fixture | Quantitative Pass Criterion |
|---|---|---|---|
| **Gate 1 — Lifted Hermitian Cholesky ECA Suppression** | Exact $2K \times 2K$ real-SPD Cholesky zero-Doppler DSI + multipath orthogonal projection (Theorem 5.1) | $+50\text{ dB}$ zero-Doppler DSI + $4$ static wall taps ($K = 16$) over weak moving target ($\text{DSR} = -45\text{ dB}$, $f_D = +24\text{ Hz}$) | Zero-Doppler DSI suppressed by **$\ge 60.0\text{ dB}$**; normalized orthogonality residual $\|\mathbf{X}^H\mathbf{s}_{\text{ECA}}\|_\infty / \|\mathbf{X}^H\mathbf{s}_{\text{surv}}\|_\infty < 10^{-6}$; moving-target peak SNR rises $\ge 35\text{ dB}$ with $< 1.0\text{ dB}$ target self-cancellation |
| **Gate 2 — Batch-FFT CAF Accuracy & Coherent Gain** | Linear range–Doppler matched filtering, Hann windowing ($L_{\text{Hann}} = 1.76\text{ dB}$), and low-SNR integration | Single moving target at exact lag $\ell = 12$ and Doppler $f_D = +32.0\text{ Hz}$ in $\mathcal{CN}(0, \sigma_w^2)$ at pre-integration $\text{SNR} = -15.0\text{ dB}$ | Peak locates at exact lag bin (**$\Delta\ell = 0$**) and within **$\le 0.5\,\Delta f_D$** Doppler; output peak SNR matches theoretical $10\log_{10}(N_{\text{int}}) - 1.76\text{ dB}$ within **$\pm 1.5\text{ dB}$** |
| **Gate 3 — Iterative CLEAN Weak-Target Unmasking** | Högbom/Kulpa sidelobe peeling, sub-bin parabolic Doppler refinement, and Proposition 5.1 energy monotonicity | Two moving targets with **$22.0\text{ dB}$ contrast**: Target 1 ($0\text{ dB}$, $\ell_1 = 8, f_{D,1} = +20.4\text{ Hz}$) masking Target 2 ($-22\text{ dB}$, $\ell_2 = 18, f_{D,2} = -36.0\text{ Hz}$) | Pre-CLEAN CAF misses Target 2 below sidelobes; after `CLEAN` ($\gamma_{\text{clean}} = 0.85$), Target 1 residual drops **$\ge 25\text{ dB}$**, Target 2 is detected at **$\ge 12\text{ dB}$** above local residual CFAR floor, and residual energy satisfies **$E_{q+1} < E_q$ strictly** on every iteration |
| **Gate 4 — Chen–Boulic–Thalmann Mechanical Micro-Doppler** | Instantaneous bistatic micro-Doppler bandwidth & blade-flash cadence via $8\times$-oversampled Hann STFT | `TwinBladeRotor` ($L_b = 0.25\text{ m}, f_{\text{rot}} = 2.0\text{ Hz}$) at $5.800\text{ GHz}$ ($\beta = 0$, $f_{\text{PRF}} = 256\text{ Hz}$) | STFT peak Doppler envelope matches theoretical **$121.56\text{ Hz}$** within **$\pm 1.5\,\Delta f_{\text{STFT}}$** ($6.0\text{ Hz}$), and envelope autocorrelation peaks at flash period **$T_{\text{flash}} = 0.250\text{ s} \pm 1$ hop** ($31.25\text{ ms}$) |
| **Gate 5 — Null-Scene ($\mathcal{H}_0$) Non-Hallucination** | Exponential speckle CA-CFAR calibration under pure DSI + static clutter + white thermal noise | `NullSceneH0` (zero moving targets) evaluated across **$20$ independent deterministic PRNG seeds** | Empirical cell false-alarm rate **$P_{\text{FA}} < 10^{-3}$** (`<= 1` stray CFAR trigger across all $20$ frames), and `CLEAN` terminates at iteration $0$ with **zero** persistent phantom detections |
| **Gate 6 — 802.11 OFDM CP-CAF vs. Tandra–Sahai Wall** | Sub-thermal cyclostationary detection at $\alpha_1 = 250\text{ kHz}$, $\tau = 3.2\,\mu\text{s}$ under uncalibrated noise drift (Theorems 1.1 & 3.1) | Synthetic 20 MHz 802.11a/n OFDM ($T_u = 3.2\,\mu\text{s}, T_{\text{CP}} = 0.8\,\mu\text{s}$) at **$\text{SNR} = -12.0\text{ dB}$** over $T_{\text{obs}} = 20\text{ ms}$ with $+1.0\text{ dB}$ noise-floor drift | Scalar energy detector fails (below $-3.33\text{ dB}$ wall); CP-CAF $\chi^2_2$ statistic at $\alpha_1 = 250\text{ kHz}$ exceeds $P_{\text{FA}} = 10^{-3}$ threshold ($\eta = 13.82$) by **$\ge 5\times$** ($\ge +7.0\text{ dB}$ above threshold, $\ge +15\text{ dB}$ above null mean; analytical $\mathbb{E}[\mathcal{T}_{\text{DG}}] = 113.5$), while pure stationary noise stays strictly below $\eta$ |

---

### 5.8 Interactive 3D & Scientific HUD Visualization Spec (`scene_radar.rs`, Key `7`)

Rendered strictly through SeeFi's zero-dependency CPU software 3D rasterizer ([render3d.rs](../../crates/seefi-core/src/render3d.rs), [render.rs](../../crates/seefi-core/src/render.rs), [05-perceptual-visualization-and-rust-instrument.md](05-perceptual-visualization-and-rust-instrument.md), [14-zero-dep-software-3d-and-scientific-rendering.md](14-zero-dep-software-3d-and-scientific-rendering.md)), matching the architectural clarity of [scene_holography.rs](../../crates/seefi-core/src/scene_holography.rs):

1. **3D Architectural Bistatic Stage (`Canvas3D` + `OrbitCamera`):**
   - Renders `RtiRoomGeometry` ($6.0 \times 5.0 \times 2.8\text{ m}$) with interior translucent drywall partition (`partition_y_m`), amber illuminating `TX AP` beacon, cyan directional `REF` antenna, and emerald `SURV` antenna.
   - For each `CLEAN`-unmasked detection, draws the **exact bistatic iso-range prolate ellipsoid contour** ($\|\mathbf{r} - \mathbf{p}_{\text{TX}}\|_2 + \|\mathbf{r} - \mathbf{p}_{\text{RX}}\|_2 = R_{\text{dir}} + R_b$) intersected with the room floor plane, plus the mechanical fixture marker (`TWIN-BLADE ROTOR` or `CARRIAGE + PENDULUM`) and its instantaneous velocity vector.
2. **Synchronized Dual Scientific Insets (Right Dock, Perceptual Oklab `RadioLight` / CIE-$Y$-Matched `Mono`):**
   - **Top-Right Inset — Range–Doppler CAF Map:** Displays `caf_post_clean` (user-toggleable between `PRE-ECA`, `POST-ECA`, and `POST-CLEAN` via key `C` so operators can visually witness $+60\text{ dB}$ DSI suppression and weak-target unmasking live!) with honest axis ticks (`Excess Range [m]` vs. `Doppler [Hz]`), dynamic range bar (`dB rel. peak`), and crisp CFAR detection reticles.
   - **Bottom-Right Inset — Micro-Doppler STFT Spectrogram:** Displays `micro_doppler` (`Time [s]` vs. `Doppler [Hz]`, `dB rel. peak`) showing the sinusoidal twin-blade tip envelope or braided carriage-pendulum sidebands in real time.
3. **Honest Telemetry & Privacy Banner:** Top-left / bottom status strips permanently display `MODE 7: PASSIVE BISTATIC RADAR`, `SOURCE: SYNTHETIC`, `ECA SUPP`, `CAF GAIN`, `CLEAN ITERS`, `PRF / V_MAX`, and `FIXTURE: NON-HUMAN LAB CALIBRATION ONLY`.

---

## 6. Open Physics and Hardware Qualification Questions

Before transitioning any algorithm in this monograph from deterministic synthetic verification (`seefi radar-verify` and Track 2 `csi_eval`) to physical over-the-air lab captures, four empirical engineering questions must be qualified on owned hardware:

1. **HackRF Pro Fractional-N Spur Audit for Sub-Thermal Cyclostationary Sensing:** Measuring the exact `50 Ohm`-terminated cyclostationary background floor $|R_w^\alpha(3.2\,\mu\text{s})|$ across $\alpha \in [50, 1000]\text{ kHz}$ on a real HackRF Pro (*Praline*) at $20\text{ Msps}$ to verify that no Si5351C clock spur or USB switching harmonic lands within $\pm 5\text{ kHz}$ of $250k\text{ kHz}$ or $62.5\text{--}73.5\text{ kHz}$.
2. **Finite-Sample Whitened Fisher ($F$-Matrix) Calibration vs. Colored CSI Subcarriers:** Quantifying how many Day-1 quiet frames ($n_0$) are required on real ESP32-S3 / AX210 links before empirical whitening + Ledoit–Wolf shrinkage allows analytical Tracy–Widom $F_1 / F_2$ thresholds (Table 2.1) to predict real held-out false alarms per hour without manual floor overrides.
3. **Dual-Channel Shared-LO Dynamic-Range Ceiling Under Real Burst Wi-Fi Traffic:** Measuring achievable `ECA` DSI suppression on affordable 12-bit dual-RX SDRs (e.g., BladeRF 2.0 micro xA4 or USRP B210) under live 802.11n/ac OFDM beacons + UDP streams, where transmitter PA nonlinearity and receiver I/Q mismatch (Section 4.1) can leave nonlinear DSI residuals that linear `ECA` cannot cancel.
4. **SFO-Tolerant Cyclostationary Integration Across Commodity Crystals:** Evaluating whether a lightweight $5$-point fine-$\alpha$ search grid ($\alpha_1 \pm \{0, 2.5, 5.0\}\text{ Hz}$) in `radar.rs` eliminates $\pm 20\text{ ppm}$ SFO smearing across $100\text{ ms}$ dwells while preserving $< 10^{-3}$ false-alarm control under Bonferroni / Šidák correction.

---

## 7. References

### Energy Detection, Radiometry & the SNR Wall
- **Digham, F. F., Alouini, M.-S., & Simon, M. K. (2007).** On the energy detection of unknown signals over fading channels. *IEEE Transactions on Communications*, 55(1), 21–24.
- **Kay, S. M. (1998).** *Fundamentals of Statistical Signal Processing, Volume II: Detection Theory.* Prentice Hall.
- **Sonnenschein, A., & Fishman, P. M. (1992).** Radiometric detection of spread-spectrum signals in noise of uncertain power. *IEEE Transactions on Aerospace and Electronic Systems*, 28(3), 654–660.
- **Tandra, R., & Sahai, A. (2008).** SNR walls for signal detection. *IEEE Journal of Selected Topics in Signal Processing*, 2(1), 4–17.
- **Urkowitz, H. (1967).** Energy detection of unknown deterministic signals. *Proceedings of the IEEE*, 55(4), 523–531.

### Random Matrix Theory & Eigenvalue-Based Blind Spectrum Sensing
- **Baik, J., Ben Arous, G., & Péché, S. (2005).** Phase transition of the largest eigenvalue for nonnull complex sample covariance matrices. *Annals of Probability*, 33(5), 1643–1697.
- **Bianchi, P., Debbah, M., Maïda, M., & Najim, J. (2011).** Performance of statistical tests for single-source detection using random matrix theory. *IEEE Transactions on Information Theory*, 57(4), 2400–2419.
- **Bornemann, F. (2010).** On the numerical evaluation of distributions in random matrix theory: A review. *Markov Processes and Related Fields*, 16(4), 803–866.
- **El Karoui, N. (2006).** A rate of convergence result for the largest eigenvalue of complex white Wishart matrices. *Annals of Probability*, 34(6), 2077–2117.
- **Johnstone, I. M. (2001).** On the distribution of the largest eigenvalue in principal components analysis. *Annals of Statistics*, 29(2), 295–327.
- **Marchenko, V. A., & Pastur, L. A. (1967).** Distribution of eigenvalues for some sets of random matrices. *Mathematics of the USSR-Sbornik*, 1(4), 457–483.
- **Nadler, B. (2011).** On the distribution of the ratio of the largest eigenvalue to the trace of a Wishart matrix. *Journal of Multivariate Analysis*, 102(2), 363–371.
- **Tracy, C. A., & Widom, H. (1994).** Level-spacing distributions and the Airy kernel. *Communications in Mathematical Physics*, 159(1), 151–174.
- **Tracy, C. A., & Widom, H. (1996).** On orthogonal and symplectic matrix ensembles. *Communications in Mathematical Physics*, 177(3), 727–754.
- **Zeng, Y., & Liang, Y.-C. (2009).** Eigenvalue-based spectrum sensing algorithms for cognitive radio. *IEEE Transactions on Communications*, 57(6), 1784–1793.

### Cyclostationary Feature Detection & IEEE 802.11 OFDM Theory
- **Bölcskei, H. (2001).** Blind estimation of symbol timing and carrier frequency offset in wireless OFDM systems. *IEEE Transactions on Communications*, 49(6), 988–998.
- **Dandawaté, A. V., & Giannakis, G. B. (1994).** Statistical tests for presence of cyclostationarity. *IEEE Transactions on Signal Processing*, 42(9), 2355–2369.
- **Gardner, W. A. (1987).** *Statistical Spectral Analysis: A Nonprobabilistic Theory.* Prentice Hall.
- **Gardner, W. A. (1991).** Exploitation of spectral redundancy in cyclostationary signals. *IEEE Signal Processing Magazine*, 8(2), 14–36.
- **IEEE Std 802.11-2020 (2021).** *IEEE Standard for Information Technology—Telecommunications and Information Exchange between Systems—Local and Metropolitan Area Networks—Specific Requirements—Part 11: Wireless LAN Medium Access Control (MAC) and Physical Layer (PHY) Specifications.* IEEE.
- **Roberts, R. S., Brown, W. A., & Loomis, H. H. (1991).** Computationally efficient algorithms for cyclic spectral analysis. *IEEE Signal Processing Magazine*, 8(2), 38–49.
- **Sutton, P. D., Nolan, K. E., & Doyle, L. E. (2008).** Cyclostationary signatures in practical cognitive radio applications. *IEEE Journal on Selected Areas in Communications*, 26(1), 13–24.

### RF Transmitter Fingerprinting, Hardware Nonlinearities & Privacy Limits
- **Al-Shawabka, A., Restuccia, F., D'Oro, S., Jian, T., Costa Rendon, B., Soltani, N., Shang, J., Chowdhury, K., & Melodia, T. (2020).** Exposing the fingerprint: Dissecting the impact of the wireless channel on radio fingerprinting. *Proceedings of IEEE INFOCOM 2020*, 646–655.
- **Brik, V., Banerjee, S., Gruteser, M., & Oh, S. (2008).** Wireless device identification with radiometric signatures. *Proceedings of the 14th ACM International Conference on Mobile Computing and Networking (MobiCom)*, 116–127.
- **Danev, B., Zanetti, D., & Capkun, S. (2012).** On physical-layer identification of wireless devices. *ACM Computing Surveys (CSUR)*, 45(1), Article 6, 1–29.
- **Morgan, D. R., Ma, Z., Kim, J., Zierdt, M. G., & Pastalan, J. (2006).** A generalized memory polynomial model for digital predistortion of RF power amplifiers. *IEEE Transactions on Signal Processing*, 54(10), 3852–3860.
- **Polak, A. C., Dolatshahi, S., & Goeckel, D. L. (2011).** Identifying wireless users via transmitter imperfections. *IEEE Journal on Selected Areas in Communications*, 29(7), 1469–1479.
- **Saleh, A. A. M. (1981).** Frequency-independent and frequency-dependent nonlinear models of TWT amplifiers. *IEEE Transactions on Communications*, 29(11), 1715–1720.
- **Vanhoef, M., Matte, C., Cunche, M., Cardoso, L. S., & Piessens, F. (2016).** Why MAC address randomization is not enough: An analysis of Wi-Fi network discovery mechanisms. *Proceedings of the 11th ACM Asia Conference on Computer and Communications Security (ASIACCS)*, 413–424.
- **Vo-Huu, T. D., Vo-Huu, T. D., & Noubir, G. (2016).** Fingerprinting Wi-Fi devices using software defined radios. *Proceedings of the 9th ACM Conference on Security & Privacy in Wireless and Mobile Networks (WiSec)*, 3–14.

### Passive Bistatic Wi-Fi Radar, Clutter Cancellation, CLEAN & Micro-Doppler
- **Boulic, R., Magnenat-Thalmann, N., & Thalmann, D. (1990).** A global human walking model with real-time kinematic personification. *The Visual Computer*, 6(6), 344–358.
- **Chen, V. C., Li, F., Ho, S.-S., & Wechsler, H. (2006).** Micro-Doppler effect in radar: Phenomenon, model, and simulation study. *IEEE Transactions on Aerospace and Electronic Systems*, 42(1), 2–21.
- **Colone, F., O'Hagan, D. W., Lombardo, P., & Baker, C. J. (2009).** A multistage processing algorithm for disturbance removal and target detection in passive bistatic radar. *IEEE Transactions on Aerospace and Electronic Systems*, 45(2), 698–722.
- **Colone, F., Falcone, P., Bongioanni, C., & Lombardo, P. (2012).** WiFi-based passive bistatic radar: Data processing schemes and experimental results. *IEEE Transactions on Aerospace and Electronic Systems*, 48(2), 1061–1079.
- **Högbom, J. A. (1974).** Aperture synthesis with a non-regular distribution of interferometer baselines. *Astronomy and Astrophysics Supplement Series*, 15, 417–426.
- **Kulpa, K. S. (2008).** The CLEAN type algorithms for radar signal processing. *Proceedings of the Microwaves, Radar and Remote Sensing Symposium (MRRS)*, 152–157.
