# SDR Spectral Estimation, Stepped-Sweep Physics, and the HackRF Pro Interface

> [!NOTE]
> **Epistemic status & scope:** Foundational DSP and SDR engineering reference for SeeFi (repository slug: RoomWave). All mathematical derivations rest on standard statistical signal processing theory; all HackRF Pro and `hackrf_sweep` details reflect publicly documented Great Scott Gadgets hardware documentation and open-source host tool code. **No live HackRF Pro capture, bench characterization, RF calibration, or sensing qualification has been performed or is claimed here.** This monograph governs receive-only spectrum replay and display ([research notes](../research.md), [visual direction](../visual-direction.md)) and does not claim Wi-Fi CSI extraction, motion inference, payload decoding, or transmit capability.

---

## 1. Digital Baseband I/Q Signal Model & Power Spectral Density Estimation

A spectrum waterfall is a statistical estimate computed from finite, noisy, windowed blocks of digital samples—never a direct photograph of the electromagnetic field. Establishing the exact signal model from RF passband to display bin prevents subtle engineering errors: mislabeled units, hidden log-averaging bias, vanished transient bursts, and noise floors inflated by naive aggregation.

### 1.1 Real Passband RF, Analytic Signal, and Complex Baseband

Consider a real-valued passband RF signal $s_{\text{RF}}(t)$ whose spectral support lies inside $[f_c - B/2,\, f_c + B/2]$ with carrier frequency $f_c > B/2$. Its **analytic signal** is constructed via the Hilbert transform $\mathcal{H}\{\cdot\}$:

$$s_a(t) = s_{\text{RF}}(t) + j\,\mathcal{H}\{s_{\text{RF}}(t)\}, \qquad S_a(f) = 2\,U(f)\,S_{\text{RF}}(f)$$

where $U(f)$ is the unit step function. Shifting $s_a(t)$ down by $f_c$ yields the **complex baseband envelope** $x_{\text{BB}}(t) = I(t) + j\,Q(t)$:

$$x_{\text{BB}}(t) = s_a(t)\,e^{-j2\pi f_c t} \iff s_{\text{RF}}(t) = \operatorname{Re}\!\left\{x_{\text{BB}}(t)\,e^{j2\pi f_c t}\right\} = I(t)\cos(2\pi f_c t) - Q(t)\sin(2\pi f_c t)$$

In a quadrature (I/Q) SDR receiver, analog mixing with $\cos(2\pi f_c t)$ and $-\sin(2\pi f_c t)$ followed by matched baseband low-pass anti-aliasing filters extracts $I(t)$ and $Q(t)$ directly, which dual ADCs sample at complex sample rate $f_s = 1/T_s$:

$$x[n] = I[n] + j\,Q[n], \qquad n = 0, 1, \dots, N-1$$

Because $x[n] \in \mathbb{C}$ is not conjugate-symmetric in frequency, negative and positive baseband frequencies are distinguishable. Consequently, a complex sample rate $f_s$ represents an unambiguous Nyquist bandwidth of **$f_s$ Hz** spanning $f_{\text{BB}} \in [-f_s/2,\, +f_s/2)$—corresponding to RF frequencies $[f_c - f_s/2,\, f_c + f_s/2)$—rather than the $f_s/2$ limit of a real-valued sampler.

### 1.2 DFT, Parseval's Theorem, and Power Spectrum vs. PSD Normalization

Given an $N$-point block weighted by a real-valued analysis window $w[n]$, the windowed Discrete Fourier Transform (DFT) is:

$$X_w[k] = \sum_{n=0}^{N-1} w[n]\,x[n]\,e^{-j2\pi k n / N}, \qquad k = 0, 1, \dots, N-1$$

with nominal frequency-bin spacing $\Delta f = f_s / N$ and discrete bin frequencies $f_k = f_c + \tilde{k}\,\Delta f$, where $\tilde{k} = k$ for $0 \le k < N/2$ and $\tilde{k} = k - N$ for $N/2 \le k < N$ in standard unshifted FFTW ordering.

For the unwindowed sequence ($w[n] = 1$), **Parseval's theorem** relates time-domain energy to frequency-domain bin energy:

$$\sum_{n=0}^{N-1} |x[n]|^2 = \frac{1}{N} \sum_{k=0}^{N-1} |X[k]|^2 \implies P_{\text{avg}} = \frac{1}{N}\sum_{n=0}^{N-1} |x[n]|^2 = \frac{1}{N^2}\sum_{k=0}^{N-1} |X[k]|^2$$

When a non-rectangular window $w[n]$ is applied, two distinct scaling conventions govern practical spectral estimation (Heinzel, Rüdiger, & Schilling, 2002). Define the linear and quadratic window sums:

$$S_1 = \sum_{n=0}^{N-1} w[n], \qquad S_2 = \sum_{n=0}^{N-1} w[n]^2$$

1. **Power Spectrum (PS) scaling** (units of power per bin, e.g., $\text{V}_{\text{rms}}^2$ or linear full-scale squared):
   $$\widehat{\text{PS}}[k] = \frac{|X_w[k]|^2}{S_1^2}$$
   For a bin-centered complex sinusoid $x[n] = A\,e^{j2\pi k_0 n/N}$, $|X_w[k_0]| = A S_1$, so $\widehat{\text{PS}}[k_0] = A^2$ exactly—independent of $N$ and window shape. Under broadband white noise with one-sided/two-sided complex PSD $S_{xx}(f) = N_0$ (variance $\sigma^2 = N_0 f_s$ per complex sample), however, $\mathbb{E}[\widehat{\text{PS}}[k]] = N_0 \cdot \text{ENBW}$, so the displayed noise floor drops by $3.01\text{ dB}$ each time $N$ doubles.

2. **Power Spectral Density (PSD) scaling** (units of power per Hz, e.g., $\text{V}^2/\text{Hz}$ or $\text{dBFS}/\text{Hz}$):
   $$\widehat{S}_{xx}[k] = \frac{|X_w[k]|^2}{f_s\,S_2}$$
   Because $\mathbb{E}[|X_w[k]|^2] = \sigma^2 S_2 = N_0 f_s S_2$, we have $\mathbb{E}[\widehat{S}_{xx}[k]] = N_0$—an unbiased estimate of broadband noise density independent of $N$ and window shape. Conversely, a coherent narrowband tone reads $\widehat{S}_{xx}[k_0] = A^2 / \text{ENBW}$, rising by $+3.01\text{ dB}$ each time $N$ doubles.

The two scales differ identically by the **Equivalent Noise Bandwidth (ENBW)** of the window:

$$\frac{\widehat{\text{PS}}[k]}{\widehat{S}_{xx}[k]} = f_s\,\frac{S_2}{S_1^2} = \underbrace{\left(N\,\frac{S_2}{S_1^2}\right)}_{\text{NENBW [bins]}} \cdot \underbrace{\left(\frac{f_s}{N}\right)}_{\Delta f\text{ [Hz]}} = \text{ENBW}\;[\text{Hz}]$$

> [!IMPORTANT]
> **Display consequence for SeeFi:** A spectrum viewer must never conflate PS (power per bin) with PSD (power per Hz). Changing FFT bin width $\Delta f$ shifts a broadband noise floor relative to a narrowband CW carrier by $10\log_{10}(\Delta f_2 / \Delta f_1)\text{ dB}$. Every waterfall readout and export must explicitly record both the scaling convention and the effective bin width / RBW.

### 1.3 Periodogram Variance: Why a Single FFT Is Statistically Inconsistent

Let $x[n] \stackrel{\text{i.i.d.}}{\sim} \mathcal{CN}(0, \sigma^2)$ be circularly symmetric complex additive white Gaussian noise (AWGN) with $\operatorname{Re}(x[n]), \operatorname{Im}(x[n]) \stackrel{\text{i.i.d.}}{\sim} \mathcal{N}(0, \sigma^2/2)$ and true flat PSD $S_{xx}(f) = N_0 = \sigma^2 / f_s$. Because the windowed DFT is a linear transformation of circular Gaussian variables, every frequency bin satisfies:

$$X_w[k] \sim \mathcal{CN}\!\left(0,\; \sigma^2 S_2\right)$$

The real and imaginary parts of $X_w[k]$ are independent $\mathcal{N}(0, \sigma^2 S_2 / 2)$ random variables, so their normalized sum of squares follows a chi-squared distribution with 2 degrees of freedom ($\chi^2_2$), which is identically an Exponential distribution:

$$\frac{2\,\widehat{S}_{xx}[k]}{N_0} \sim \chi^2_2 \implies \widehat{S}_{xx}[k] \sim \operatorname{Exp}\!\left(\text{rate} = \frac{1}{N_0}\right)$$

The first two moments of the single-frame modified periodogram are therefore:

$$\mathbb{E}\!\left[\widehat{S}_{xx}[k]\right] = N_0, \qquad \operatorname{Var}\!\left(\widehat{S}_{xx}[k]\right) = N_0^2 = S_{xx}^2(f_k)$$

More generally, for any stationary Gaussian process with smooth PSD $S_{xx}(f)$ (subject to local bias from window convolution), asymptotically $\operatorname{Var}(\widehat{S}_{xx}(f)) \approx S_{xx}^2(f)$ for all interior frequencies. The **relative standard deviation is 100% regardless of $N$**: increasing FFT length $N \to \infty$ refines frequency spacing $\Delta f = f_s / N$ but **does not reduce estimator variance**. The raw periodogram is an **asymptotically inconsistent** estimator of continuous PSD.

When displayed on a logarithmic (dB) scale, $Y[k] = 10\log_{10}(\widehat{S}_{xx}[k]) = 10\log_{10} N_0 + \frac{10}{\ln 10}\ln Z$ with $Z \sim \operatorname{Exp}(1)$, $\ln Z$ follows a standard minimum-Gumbel distribution with mean $-\gamma$ ($\gamma \approx 0.57721566$, the Euler–Mascheroni constant) and variance $\pi^2 / 6$:

$$\mathbb{E}\!\left[10\log_{10}\widehat{S}_{xx}[k]\right] = 10\log_{10} N_0 - \frac{10\gamma}{\ln 10} \approx 10\log_{10} N_0 - 2.507\text{ dB}$$

$$\operatorname{Std}\!\left(10\log_{10}\widehat{S}_{xx}[k]\right) = \frac{10}{\ln 10}\,\frac{\pi}{\sqrt{6}} \approx 5.570\text{ dB}$$

This produces two immediate pitfalls in SDR UIs:

1. **Single-sweep visual speckle:** Unaveraged noise bins span a $5\text{th}\text{--}95\text{th}$ percentile range of $10\log_{10}(-\ln 0.05 / -\ln 0.95) \approx 17.7\text{ dB}$ ($[-12.9\text{ dB},\, +4.77\text{ dB}]$ around $N_0$), easily masking a weak $+4\text{ dB}$ narrowband emitter in any single row.
2. **Log-averaging bias ($-2.51\text{ dB}$):** Averaging periodograms **in dB** (video averaging) rather than **in linear power** converges to $10\log_{10} N_0 - 2.507\text{ dB}$ for Gaussian noise while remaining unbiased ($0\text{ dB}$) for a high-SNR steady CW tone—artificially depressing the measured noise floor and inflating apparent tone-to-noise ratio by $2.51\text{ dB}$. Honest power aggregation must average in linear power before converting to dB, or explicitly label log-domain smoothing.

### 1.4 Windowing Theory (Harris 1978)

Truncating an infinite signal to $N$ samples multiplies it by a window $w[n]$ and circularly convolves its true spectrum with the window's Dirichlet-like kernel $W(f) = \sum_{n=0}^{N-1} w[n]\,e^{-j2\pi f n/f_s}$. Any frequency component not landing on an integer multiple of $\Delta f$ leaks energy across all bins via $W(f)$'s sidelobes (**spectral leakage**). Following Harris (1978) and Heinzel et al. (2002), a window is characterized by six figures of merit:

- **Coherent Gain ($G_c$):** Amplitude scaling of a bin-centered tone relative to a rectangular window:
  $$G_c = \frac{1}{N}\sum_{n=0}^{N-1} w[n] = \frac{S_1}{N}, \qquad G_{c,\text{dB}} = 20\log_{10} G_c$$
- **Normalized Equivalent Noise Bandwidth (NENBW) & Processing Gain / Loss:** Ratio of noise bandwidth to bin width $\Delta f$, and the resulting SNR penalty relative to a rectangular window:
  $$\text{NENBW} = N\,\frac{S_2}{S_1^2}\;[\text{bins}], \qquad \text{PL}_{\text{win}} = 10\log_{10}(\text{NENBW})\;[\text{dB}]$$
  The total FFT **Processing Gain** for a bin-centered tone in white noise over single-sample SNR is $\text{PG}_{\text{FFT}} = 10\log_{10}(N / \text{NENBW}) = 10\log_{10} N - \text{PL}_{\text{win}}$ (Harris defines normalized window processing gain as $\text{PG}_{\text{win}} = 1/\text{NENBW} \le 1$, whose inverse in dB is $\text{PL}_{\text{win}}$).
- **3 dB Main-Lobe Width ($\text{BW}_{3\text{dB}}$ / RBW):** Full width between $-3\text{ dB}$ points of $|W(f)|^2$, setting the true **Resolution Bandwidth** $\text{RBW}_{3\text{dB}} = \text{BW}_{3\text{dB}} \cdot \Delta f$ for separating two closely spaced equal-amplitude tones.
- **Scalloping Loss (SL):** Worst-case amplitude attenuation for a tone falling midway between two adjacent DFT bins ($f_0 = (k_0 + \tfrac{1}{2})\Delta f$):
  $$\text{SL}_{\text{dB}} = 20\log_{10}\!\left(\frac{|W(\Delta f / 2)|}{W(0)}\right) \le 0$$
- **Worst-Case Processing Loss (WCPL):** Sum of window processing loss and scalloping loss magnitude: $\text{WCPL} = \text{PL}_{\text{win}} + |\text{SL}_{\text{dB}}|$.
- **Highest Sidelobe Level (HSL) & Asymptotic Fall-Off:** Peak magnitude of the first sidelobe relative to $W(0)$ (sets dynamic range for detecting a weak tone next to a strong interferer) and decay rate in dB/octave far from the main lobe.

| Window | Definition $w[n]$ ($n=0\dots N-1$, $\theta_n = \frac{2\pi n}{N}$) | Coherent Gain $G_c$ (dB) | NENBW (bins) | Window Proc. Loss (dB) | 3 dB BW / RBW (bins) | Scalloping Loss (dB) | WCPL (dB) | Highest Sidelobe (dB) | Fall-off (dB/oct) | Role in Spectrum Waterfall Inspection |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| **Rectangular** | $1$ | $1.000$ ($0.00$) | $1.00$ | $0.00$ | $0.89$ | $-3.92$ | $3.92$ | $-13.3$ | $-6$ | Theoretical baseline; severe leakage hides weak tones near strong carriers |
| **Hann** *(used in `hackrf_sweep`)* | $0.5 - 0.5\cos\theta_n$ | $0.500$ ($-6.02$) | $1.50$ | $1.76$ | $1.44$ | $-1.42$ | $3.18$ | $-31.5$ | $-18$ | Strong general-purpose default; steep $-18\text{ dB/oct}$ roll-off, modest RBW broadening |
| **Hamming** | $0.54 - 0.46\cos\theta_n$ | $0.540$ ($-5.35$) | $1.36$ | $1.34$ | $1.30$ | $-1.75^*$ | $3.09$ | $-42.7$ | $-6$ | Better adjacent-bin suppression than Hann, but slow $-6\text{ dB/oct}$ distant floor due to $0.08$ edge step |
| **4-Term Blackman–Harris** (min. 4-term) | $0.35875 - 0.48829\cos\theta_n + 0.14128\cos 2\theta_n - 0.01168\cos 3\theta_n$ | $0.359$ ($-8.90$) | $2.00$ | $3.02$ | $1.90$ | $-0.83$ | $3.85$ | $-92.0$ | $-6$ | High-dynamic-range inspection (weak signal beside strong blocker); exceeds 8-bit ADC SFDR |
| **Kaiser ($\alpha = 3.0,\; \beta = 3\pi \approx 9.42$)** | $\dfrac{I_0\!\left(\beta\sqrt{1 - (2n/N - 1)^2}\right)}{I_0(\beta)}$ | $0.402$ ($-7.92$) | $1.80$ | $2.55$ | $1.71$ | $-1.02$ | $3.57$ | $-69.6$ | $-6$ | Continuously tunable sidelobe/RBW tradeoff via $\beta$ (approximates Slepian optimal concentration) |

*\*Asymptotic exact value for $a_0 = 0.54, a_1 = 0.46$ (Heinzel et al., 2002); Harris (1978, Table 1) lists $1.78\text{ dB}$ for finite $N=50$ symmetric form. For bench amplitude calibration of isolated CW tones (not wideband waterfalls), flat-top windows such as Heinzel's `HFT90D` ($\text{NENBW} = 3.88\text{ bins}$, $\text{HSL} = -90.2\text{ dB}$, scalloping loss $< 0.01\text{ dB}$) eliminate bin-offset amplitude error at the cost of wide RBW.*

### 1.5 Welch Averaging (WOSA) vs. Max-Hold, Min-Hold, and Percentiles

To achieve statistical consistency without waiting indefinitely for a single giant FFT, **Welch's Overlapped Segmented Averaging (WOSA)** (Welch, 1967) partitions an $L$-sample record into $K$ segments of length $N$ shifted by hop $D = (1 - \rho)N$ (typically $\rho = 0.50$ for Hann, matching the window's half-amplitude overlap so time-domain energy is weighted uniformly), and averages the $K$ modified periodograms in **linear power**:

$$\widehat{S}_{\text{Welch}}[k] = \frac{1}{K}\sum_{m=0}^{K-1} \widehat{S}^{(m)}_{xx}[k]$$

For $K$ non-overlapping ($\rho = 0$) segments under complex AWGN, $\widehat{S}_{\text{Welch}}[k]$ follows a scaled $\chi^2_{2K}$ (Gamma) law with mean $N_0$ and variance $N_0^2 / K$, reducing standard deviation by $\sqrt{K}$. With 50% overlap and a Hann window, adjacent segments have correlation $c_1 = \left(\frac{\sum w[n]w[n+N/2]}{\sum w[n]^2}\right)^2 = \left(\frac{1}{6}\right)^2 \approx 0.0278$ (since $\frac{1}{N}\sum w[n]w[n+N/2] = \frac{1}{16}$ and $\frac{1}{N}\sum w[n]^2 = \frac{3}{8}$, ratio $1/6$), so overlapping nearly doubles $K$ for the same total dwell time at minimal correlation penalty—reducing variance by roughly $1.9\times$ relative to non-overlapping Hann segments.

*(Note: **Thomson's Multitaper method** (Thomson, 1982) achieves an alternative optimal bias–variance tradeoff on a single short dwell of length $N$ by projecting the same $N$ samples onto $K_{\text{tap}} \approx 2NW - 1$ orthogonal Discrete Prolate Spheroidal Sequences [Slepian tapers] of time–bandwidth product $NW$, yielding $K_{\text{tap}}$ nearly uncorrelated eigenspectra without subdividing $N$. Multitaper is valuable for offline high-resolution analysis of fixed-tune captures, though `hackrf_sweep` performs only a single Hann-windowed FFT per step.)*

#### The Fundamental Temporal-Aggregation Dilemma in Waterfalls

When incoming sweeps arrive faster than display rows (or when computing summary traces above a waterfall), every temporal aggregation rule trades off **noise-floor truthfulness** against **transient burst visibility**:

1. **Linear Mean Averaging destroys short bursts:** Suppose a transient burst of true excess bin power $P_b$ above noise floor $N_0$ is present during fraction $\eta = \tau_b / T_{\text{avg}} \ll 1$ of an averaging window (for example, one $200\,\mu\text{s}$ packet inside a $100\text{ ms}$ integration interval, $\eta = 2\times 10^{-3}$). The linear mean reports:
   $$\mathbb{E}[\bar{S}] = N_0 + \eta\,P_b$$
   The burst's apparent excess power is attenuated by $10\log_{10}(\eta) = -27.0\text{ dB}$. Even a burst $+20\text{ dB}$ above the noise floor is reduced to $-7\text{ dB}$ below $N_0$ ($+0.8\text{ dB}$ total bump) and disappears into the noise.

2. **Max-Hold preserves bursts but logarithmically inflates the noise floor:** Let $Z_1, \dots, Z_K \stackrel{\text{i.i.d.}}{\sim} \operatorname{Exp}(1)$ represent normalized bin powers $\widehat{S}_m[k] / N_0$ across $K$ independent sweeps of pure complex Gaussian noise, and define the max-hold statistic $M_K = \max_{1 \le m \le K} Z_m$. Its exact CDF is:
   $$F_{M_K}(z) = \mathbb{P}(M_K \le z) = \left(1 - e^{-z}\right)^K, \qquad z \ge 0$$
   By the memorylessness of exponential order statistics, $M_K \stackrel{d}{=} \sum_{m=1}^{K} E_m / m$ with $E_m \stackrel{\text{i.i.d.}}{\sim} \operatorname{Exp}(1)$, giving exact closed-form mean, variance, and median:
   $$\mathbb{E}[M_K] = H_K = \sum_{m=1}^{K}\frac{1}{m} \approx \ln K + \gamma + \frac{1}{2K}, \qquad \operatorname{Var}(M_K) = \sum_{m=1}^{K}\frac{1}{m^2} \xrightarrow{K\to\infty} \frac{\pi^2}{6}$$
   $$z_{0.5}(K) = -\ln\!\left(1 - 2^{-1/K}\right) \approx \ln K + 0.3665$$

3. **Min-Hold depresses the noise floor by $-10\log_{10} K\text{ dB}$:** For $m_K = \min_{1 \le m \le K} Z_m \sim \operatorname{Exp}(\text{rate}=K)$, $\mathbb{E}[m_K] = 1/K$. Min-hold strips away transient bursts and exaggerates persistent CW tones, but systematically understates true noise power.

4. **Order-Statistic / Percentile Aggregation is $K$-invariant:** For $Z \sim \operatorname{Exp}(1)$, the population $q$-th quantile is $z_q = -\ln(1 - q)$ ($q = 0.50 \implies -1.59\text{ dB}$; $q = 0.90 \implies +3.62\text{ dB}$; $q = 0.95 \implies +4.77\text{ dB}$), which **converges to a fixed constant independent of $K$** rather than drifting upward with $\ln K$.

| Frames Aggregated $K$ | Linear Mean $\mathbb{E}[\bar{Z}_K]$ (dB re $N_0$) | Linear Mean $\text{RSD}$ | Max-Hold Mean $10\log_{10} H_K$ (dB re $N_0$) | Max-Hold Median $10\log_{10} z_{0.5}$ (dB re $N_0$) | Max-Hold Shift vs. Log-Mean Noise ($-2.51\text{ dB}$) | Min-Hold Mean $-10\log_{10} K$ (dB re $N_0$) |
|---:|---:|---:|---:|---:|---:|---:|
| $1$ | $0.00$ | $100\%$ | $0.00$ | $-1.59$ | $+2.51\text{ dB}$ | $0.00$ |
| $5$ | $0.00$ | $44.7\%$ | $+3.59$ | $+3.11$ | $+6.09\text{ dB}$ | $-6.99$ |
| $10$ | $0.00$ | $31.6\%$ | $+4.67$ | $+4.32$ | $+7.17\text{ dB}$ | $-10.00$ |
| $100$ | $0.00$ | $10.0\%$ | $+7.15$ | $+6.97$ | $+9.66\text{ dB}$ | $-20.00$ |
| $1000$ | $0.00$ | $3.16\%$ | $+8.74$ | $+8.62$ | $+11.25\text{ dB}$ | $-30.00$ |

> [!TIP]
> **Design implication for SeeFi's trace & waterfall downsampling:** At $K = 100$ sweeps, max-hold lifts the apparent noise floor by **$+7.15\text{ dB}$** above true $N_0$ (and $+9.66\text{ dB}$ above the single-bin log-mean), completely burying a $+5\text{ dB}$ weak persistent signal. Conversely, mean-averaging hides intermittent bursts. Whenever SeeFi compresses multiple sweeps into one pixel row or renders the top frequency trace, it should expose the aggregation mode explicitly (e.g., linear mean primary trace + optional clearly distinguished peak-hold or P95 envelope) and **never silently substitute max-hold for average power**.

---

## 2. Stepped-Sweep Wideband SDR Physics & Probability of Intercept (POI)

### 2.1 Real-Time Spectrum Analyzers (RTSA) vs. Stepped-Sweep SDRs

A **Real-Time Spectrum Analyzer (RTSA)** continuously digitizes a fixed instantaneous span $B_{\text{inst}}$ and computes overlapped FFTs at a rate fast enough that no sample is discarded between frames. With FFT duration $T_{\text{FFT}} = N_{\text{FFT}} / f_s$ and overlap fraction $\rho \in [0, 1)$ (hop interval $T_{\text{hop}} = (1 - \rho)T_{\text{FFT}}$), any burst inside $B_{\text{inst}}$ lasting at least:

$$\tau_{100\%,\text{RTSA}} = T_{\text{FFT}} + T_{\text{hop}} = (2 - \rho)\,T_{\text{FFT}}$$

is **guaranteed** (100% Probability of Intercept) to completely fill at least one FFT window at full amplitude. For example, at $T_{\text{FFT}} = 10\,\mu\text{s}$ and $\rho = 0.50$, $\tau_{100\%,\text{RTSA}} = 15\,\mu\text{s}$ across the entire $B_{\text{inst}}$.

A **stepped-sweep SDR** such as `hackrf_sweep` trades continuous observation for multi-gigahertz frequency coverage ($B_{\text{total}} \gg B_{\text{inst}}$) using a single narrow-to-moderate receiver chain ($f_s = 20\text{ Msps}$). At any instant, the radio observes only a small slice of $B_{\text{total}}$ while being **completely blind** to all other frequencies—and completely blind to *every* frequency during synthesizer retuning and settling.

### 2.2 Exact Mathematical Model of a Stepped Sweep (`hackrf_sweep`)

Consider sweeping a total frequency span $B_{\text{total}}$ using a receiver with complex sample rate $f_s$, analog baseband passband usable fraction $\eta_{\text{bw}}$, and effective newly covered bandwidth per tuning step $B_{\text{eff}} = \eta_{\text{bw}}\,f_s$.

In `hackrf_sweep`'s default `INTERLEAVED` mode (verified directly in `hackrf_sweep.c`; detailed in Section 4):
- Sample rate is fixed at $f_s = 20\text{ Msps}$ with a $15\text{ MHz}$ baseband filter.
- Each tuning step keeps **two disjoint $5\text{ MHz}$ quarters** ($[-7.5, -2.5]\text{ MHz}$ and $[+2.5, +7.5]\text{ MHz}$ around the tuned LO) and discards the central $5\text{ MHz}$ (DC offset region) and outer $2.5\text{ MHz}$ filter skirts on each side.
- Therefore $\eta_{\text{bw}} = 0.50$ and **$B_{\text{eff}} = 10\text{ MHz}$ per tuning step**. Covering every contiguous $20\text{ MHz}$ block requires exactly **2 interleaved tuning steps**.

For a span $B_{\text{total}}$ (rounded up to a multiple of $20\text{ MHz}$), the number of tuning steps per sweep is:

$$N_{\text{steps}} = \frac{B_{\text{total}}}{B_{\text{eff}}} = 2\left\lceil \frac{B_{\text{total}}}{20\text{ MHz}} \right\rceil$$

Each tuning step consumes:

$$T_{\text{step}} = T_{\text{dwell}} + T_{\text{retune}}$$

where:
- $T_{\text{dwell}} = N_{\text{blk}} / f_s$ is the hardware sampling dwell per step. In `hackrf_sweep`, each step transfers one USB sweep block of `BYTES_PER_BLOCK = 16384` bytes consisting of a 10-byte firmware header plus $8187$ complex 8-bit I/Q samples, so $T_{\text{dwell,min}} = 8187 / (20\times 10^6) \approx 409.4\,\mu\text{s}$.
- Crucially, `hackrf_sweep.c` advances the buffer pointer to the **tail** of the block (`buf += BYTES_PER_BLOCK - num_fft_bins * 2`)—allowing initial analog/PLL transients at the start of the block to settle—and executes **one** FFT of length $N_{\text{FFT}} = \text{num\_fft\_bins} \le 8180$. Thus the **effective analyzed time aperture** per tuning step is often *much shorter* than $T_{\text{dwell}}$:
  $$T_{\text{FFT}} = \frac{N_{\text{FFT}}}{f_s} \le T_{\text{dwell}}$$
  For example, at `-w 1000000` ($1\text{ MHz}$ bin width, $N_{\text{FFT}} = 20$), $T_{\text{FFT}} = 1.0\,\mu\text{s}$; at `-w 100000` ($100\text{ kHz}$ bins, $N_{\text{FFT}} = 200$), $T_{\text{FFT}} = 10.0\,\mu\text{s}$; only at the minimum bin width `-w 2445` ($N_{\text{FFT}} = 8180$) does $T_{\text{FFT}} = 409.0\,\mu\text{s} \approx T_{\text{dwell}}$.
- $T_{\text{retune}}$ is the PLL synthesizer tuning, lock settling, firmware DMA turnaround, and USB transfer overhead per step. At HackRF's documented peak sweep rate of $R_{\text{sweep}} \approx 8\text{ GHz/s}$ ($800\text{ steps/s}$ at $B_{\text{eff}} = 10\text{ MHz/step}$):
  $$T_{\text{step}} = \frac{B_{\text{eff}}}{R_{\text{sweep}}} \approx 1.25\text{ ms} \implies T_{\text{retune}} = T_{\text{step}} - T_{\text{dwell,min}} \approx 0.84\text{ ms}$$

The total sweep revisit period is:

$$T_{\text{sweep}} = N_{\text{steps}}\,(T_{\text{dwell}} + T_{\text{retune}}) = \frac{B_{\text{total}}}{B_{\text{eff}}}\,T_{\text{step}}$$

*(Note: Official published `hackrf_sweep` peak sweep rates for HackRF Pro vs. HackRF One are both governed by the same USB 2.0 20 Msps block cadence and RFFC5072/transceiver PLL retuning; exact HackRF Pro $T_{\text{retune}}$ with the MAX2831 transceiver must be measured on actual hardware during qualification rather than assumed identical.)*

### 2.3 Probability of Intercept (POI) for Transient Bursts

Consider an isolated RF burst of duration $\tau_b$ occupying a frequency bin inside one $5\text{ MHz}$ sub-band, arriving at a uniformly distributed random phase $t_0 \sim \operatorname{Uniform}(0, T_{\text{sweep}})$ relative to the periodic sweep cycle.

1. **Any-overlap POI** (probability that at least some portion of the burst overlaps the active FFT aperture $T_{\text{FFT}}$ of that sub-band):
   $$\text{POI}_{\text{overlap}}(\tau_b) = \min\!\left(1,\; \frac{T_{\text{FFT}} + \tau_b}{T_{\text{sweep}}}\right)$$
2. **Full-amplitude POI** (probability that the burst completely spans the FFT aperture with zero temporal truncation loss):
   $$\text{POI}_{\text{full}}(\tau_b) = \begin{cases} \min\!\left(1,\; \dfrac{\tau_b - T_{\text{FFT}}}{T_{\text{sweep}}}\right), & \tau_b \ge T_{\text{FFT}} \\ 0, & \tau_b < T_{\text{FFT}} \end{cases}$$

When a burst only partially overlaps a fraction $\alpha = \tau_{\text{ov}} / T_{\text{FFT}} \in (0, 1)$ of the FFT window, its measured coherent amplitude falls roughly as $\alpha$ (up to $20\log_{10}\alpha\text{ dB}$ loss, and worse if the overlap falls in the tapered edges of the Hann window where $w[n] \to 0$).

Evaluating $\text{POI}_{\text{overlap}}$ at the canonical $8\text{ GHz/s}$ sweep rate ($T_{\text{step}} = 1.25\text{ ms}$, $B_{\text{eff}} = 10\text{ MHz}$) for typical IEEE 802.11 packet durations ($\tau_b = 50\,\mu\text{s}$ control/ACK frame; $\tau_b = 500\,\mu\text{s}$ data frame):

| Sweep Scenario | Span $B_{\text{total}}$ | Steps $N_{\text{steps}}$ | Sweep Period $T_{\text{sweep}}$ | Bin Width / $T_{\text{FFT}}$ | $\text{POI}_{\text{overlap}}$ ($\tau_b = 50\,\mu\text{s}$) | $\text{POI}_{\text{overlap}}$ ($\tau_b = 500\,\mu\text{s}$) | Miss Rate ($\tau_b = 500\,\mu\text{s}$) |
|---|---:|---:|---:|---|---:|---:|---:|
| 2.4 GHz ISM | $100\text{ MHz}$ | $10$ | $12.5\text{ ms}$ | $100\text{ kHz}$ ($10\,\mu\text{s}$) | $0.48\%$ | $4.08\%$ | $95.92\%$ |
| 2.4 GHz ISM (max FFT) | $100\text{ MHz}$ | $10$ | $12.5\text{ ms}$ | $2.445\text{ kHz}$ ($409\,\mu\text{s}$) | $3.67\%^*$ | $7.27\%$ | $92.73\%$ |
| 5 GHz U-NII sweep | $800\text{ MHz}$ | $80$ | $100.0\text{ ms}$ | $100\text{ kHz}$ ($10\,\mu\text{s}$) | $0.060\%$ | $0.51\%$ | $99.49\%$ |
| 5 GHz U-NII (max FFT) | $800\text{ MHz}$ | $80$ | $100.0\text{ ms}$ | $2.445\text{ kHz}$ ($409\,\mu\text{s}$) | $0.459\%^*$ | $0.91\%$ | $99.09\%$ |
| Full wideband ($0.1\text{--}6\text{ GHz}$) | $5900\text{ MHz}$ | $590$ | $737.5\text{ ms}$ | $100\text{ kHz}$ ($10\,\mu\text{s}$) | $0.008\%$ | $0.069\%$ | $99.93\%$ |

*\*At $T_{\text{FFT}} = 409\,\mu\text{s} \gg \tau_b = 50\,\mu\text{s}$, $\text{POI}_{\text{full}} = 0$: every intercepted $50\,\mu\text{s}$ burst is severely diluted inside the $409\,\mu\text{s}$ window ($\approx -9\text{ to }-18\text{ dB}$ attenuation).*

> [!WARNING]
> **Absence of evidence is not evidence of silence.** Across a $100\text{ ms}$ sweep of the 5 GHz band, a stepped-sweep SDR misses **>99% of individual $500\,\mu\text{s}$ Wi-Fi frames**. A blank waterfall region means "the receiver did not observe energy during its sub-millisecond dwell at that frequency"—never "the channel was unoccupied."

### 2.4 Why a Waterfall Row Is a Skewed Time–Frequency Slice

Drawing a single horizontal row of a waterfall creates the visual illusion of a simultaneous wideband snapshot across $[f_{\min}, f_{\max}]$. Physically, a stepped-sweep row is a **piecewise-staircase trajectory through the time–frequency plane**: sub-band $m$ is sampled at $t_m = t_{\text{sweep,start}} + m\,T_{\text{step}}$.

In `hackrf_sweep`'s interleaved mode, this temporal skew produces a distinctive physical artifact for wideband bursts such as a $20\text{ MHz}$ IEEE 802.11 channel spanning $[2400, 2420]\text{ MHz}$:

- **Step 1 ($t_1$):** Simultaneously captures $[2400, 2405]\text{ MHz}$ and $[2410, 2415]\text{ MHz}$.
- **Step 2 ($t_2 = t_1 + T_{\text{step}} \approx t_1 + 1.25\text{ ms}$):** Simultaneously captures $[2405, 2410]\text{ MHz}$ and $[2415, 2420]\text{ MHz}$.

Because a typical $500\,\mu\text{s}$ Wi-Fi frame is **shorter than $T_{\text{step}} \approx 1.25\text{ ms}$**, a packet caught during Step 1 finishes transmitting before Step 2 begins. On the waterfall it renders as **two disconnected $5\text{ MHz}$ stripes separated by a $5\text{ MHz}$ dark gap** (a comb-toothed half-channel signature), rather than a solid $20\text{ MHz}$ OFDM plateau. Conversely, a frequency-hopping emitter (such as Bluetooth at $1600\text{ hops/s}$, $625\,\mu\text{s}$ dwell) can be caught zero, one, or multiple times within a single nominal sweep row depending on hop phase relative to the sweep trajectory.

---

## 3. Hardware RF Impairments & Calibration Honesty (HackRF Pro Deep Dive)

### 3.1 Verified Hardware Architecture: HackRF Pro (`Praline`) vs. HackRF One

Great Scott Gadgets' **HackRF Pro** (firmware/board codename: `Praline`) is a backward-compatible hardware successor to HackRF One. Because SeeFi targets HackRF Pro as its optional future receive-only hardware input ([research notes](../research.md)), we explicitly separate **verified public specifications** (from official Great Scott Gadgets documentation and the `greatscottgadgets/hackrf` repository) from **parameters not publicly specified**.

| Parameter | HackRF One (r1–r9, for contrast) | HackRF Pro (`Praline`, verified official docs) | Engineering Implication for SeeFi |
|---|---|---|---|
| **Operating frequency range** | $1\text{ MHz} \text{ to } 6\text{ GHz}$ | **$100\text{ kHz} \text{ to } 6\text{ GHz}$** (tunable **$0\text{ Hz} \text{ to } 7.1\text{ GHz}$**) | Covers 2.4 GHz, 5 GHz, and Wi-Fi 6E (6 GHz) bands within tunable envelope; performance above 6 GHz degrades gracefully |
| **Duplex mode** | Half-duplex transceiver | Half-duplex transceiver, **plus hardware option to disable transmit mode** | Hardware TX-disable aligns directly with SeeFi's strict receive-only posture |
| **Standard sample rate & width** | Up to $20\text{ Msps}$, 8-bit I / 8-bit Q | Up to **$20\text{ Msps}$, 8-bit I / 8-bit Q** (backward compatible) | Identical `hackrf_sweep` 20 Msps baseline throughput over High-Speed USB 2.0 |
| **Special sampling modes** | None (fixed 8-bit via CPLD) | **Extended-precision:** 16-bit at lower sample rates (**typical ENOB 9–11**); **Half-precision:** 4-bit up to **$40\text{ Msps}$** (internal FPGA decimation/interpolation up to 40 Msps) | Higher dynamic range possible in future fixed-tune modes; `hackrf_sweep` remains 8-bit 20 Msps unless host tools add mode support |
| **Baseband / RF Transceiver IC** | MAX2837 (r1–r8) / MAX2839 (r9), $2.3\text{--}2.7\text{ GHz}$ | **MAX2831** ($2.3\text{--}2.6\text{ GHz}$ transceiver, `max2831.c` in firmware) | Different internal IF/LNA gain-stage stepping than MAX2837 (see Section 3.4); requires board-aware gain metadata |
| **Wideband Mixer / Synthesizer** | RFFC5072 | **RFFC5072** (heterodyne up/downconversion outside native transceiver band) | Shared heterodyne architecture across sub-2.3 GHz and >2.6 GHz bands |
| **ADC / DAC** | MAX5864 (dual 8-bit) | Listed in `hardware_components.html` under **MAX5864** family; third-party technical coverage cites **MAX5865** (40 Msps pin-compatible 8-bit sibling) — *exact production silicon revision should be confirmed on target hardware* | Native 8-bit converter quantization floor ($\approx 49.9\text{ dB}$ ideal SQNR before FFT/decimation gain) |
| **Programmable Logic & MCU** | Xilinx CoolRunner-II CPLD + NXP LPC4320/4330, 8 Mbit flash (`W25Q80BV`) | **Lattice iCE40 UltraPlus FPGA** + **LPC4330FBD144**, 32 Mbit flash (`W25Q32`), expanded RAM | Enables digital decimation/interpolation, DC-spike elimination, and extended precision |
| **Clock / Timing** | Uncompensated crystal (optional external TCXO add-on), Si5351C | **Built-in TCXO** (Si5351 clock distribution), SMA clock in/out + hardware trigger in/out | Eliminates severe frequency drift during long captures; exact ppm spec varies by doc (third-party cites 0.5 ppm; verify on bench) |
| **DC Offset Spike** | Prominent center DC spike in zero-IF mode | **DC spike eliminated** via FPGA/digital/IF architectural redesign | Removes center carrier blind spot in fixed-tune RX; `hackrf_sweep` still retains interleaved skipping for backward compatibility |
| **RF Shielding, Port Protection & Power** | Optional/unshielded on early revs; micro-USB; 3.3 V / 50 mA bias tee | **Pre-installed RF shielding**, flatter frequency response, enhanced RF port/ESD protection, **USB Type-C (USB 2.0 HS)**, software 3.3 V / 50 mA bias tee | Improved receiver resilience and lower self-interference |
| **Not Publicly Confirmed (Verify on Bench)** | — | **Absolute broadband Noise Figure (NF) curves across $0.1\text{--}7.1\text{ GHz}$, exact IIP3/IIP2 tables, exact gain-flatness ripple per frequency band, and `hackrf_sweep` retune latency on MAX2831** | Must **never** be hardcoded as calibration constants in SeeFi without empirical measurement |

### 3.2 ADC Resolution, Quantization SNR, and Precision Modes

An ideal dual $N$-bit uniform ADC digitizing a full-scale complex sinusoid $x(t) = A\,e^{j\omega t}$ spanning $[-A, +A]$ on both I and Q (quantization step $\Delta = 2A / 2^N$, independent quantization noise variance $\Delta^2 / 12$ on each channel, total complex noise variance $\Delta^2 / 6$) achieves an ideal **Signal-to-Quantization-Noise Ratio (SQNR)**:

$$\text{SQNR}_{\text{ideal}} = 10\log_{10}\!\left(\frac{A^2}{\Delta^2 / 6}\right) = 10\log_{10}\!\left(\frac{3}{2}\,2^{2N}\right) \approx 6.02\,N + 1.76\text{ dB}$$

Accounting for converter imperfections via Effective Number of Bits ($\text{ENOB}$), oversampling ratio $\text{OSR} = f_s / B_{\text{sig}}$, and coherent FFT processing gain across $N_{\text{FFT}}$ samples with window $\text{NENBW}$, the achievable tone-to-quantization-noise floor is:

$$\text{SNR}_{\text{OSR}} = 6.02\,\text{ENOB} + 1.76 + 10\log_{10}(\text{OSR})\text{ dB}$$

$$\text{SNR}_{\text{bin}} = 6.02\,\text{ENOB} + 1.76 + 10\log_{10}\!\left(\frac{N_{\text{FFT}}}{\text{NENBW}}\right)\text{ dB}$$

Evaluating across HackRF Pro's three documented precision regimes:
- **Standard 8-bit mode (20 Msps):** Ideal wideband $\text{SQNR} = 49.92\text{ dB}$ ($\text{ENOB} \lesssim 7.5\text{--}8$). With an $N_{\text{FFT}} = 200$ Hann FFT ($\text{NENBW} = 1.5$), narrowband bin processing gain adds $+21.25\text{ dB}$, pushing the digital quantization noise floor to $\approx -71\text{ dBFS}$ per bin.
- **Extended-precision 16-bit mode (lower USB sample rates):** Internal sampling at up to $40\text{ Msps}$ followed by FPGA decimation by factor $D$ yields $+3.01\text{ dB}$ ($+0.5\text{ bit}$) per doubling of $D$—explaining the documented **typical ENOB of 9–11 bits** ($\approx 56\text{--}68\text{ dB}$ wideband dynamic range, ultimately limited by analog thermal noise and converter linearity).
- **Half-precision 4-bit mode (up to 40 Msps):** Ideal wideband $\text{SQNR}$ collapses to **$25.84\text{ dB}$**, severely compressing simultaneous weak/strong signal visibility and generating strong quantization harmonics unless sufficient broadband frontend noise dithers the LSBs.

### 3.3 Receiver Front-End Non-Idealities: NF, IIP3/SFDR, DC Offset, and I/Q Imbalance

1. **Thermal Noise Floor & Noise Figure ($\text{NF}$):** At standard reference temperature $T_0 = 290\text{ K}$, thermal noise spectral density is $k_B T_0 \approx -173.98\text{ dBm/Hz}$. An ideal receiver with noise figure $\text{NF}\;[\text{dB}]$ exhibits an input-referred noise power per FFT bin of:
   $$P_N\;[\text{dBm}] = -174.0 + 10\log_{10}(\text{ENBW}\;[\text{Hz}]) + \text{NF}\;[\text{dB}]$$
   Great Scott Gadgets notes that HackRF Pro's RF front end and LO/IF tuning plan were optimized via noise-source characterization (e.g., HP 346B) for a lower, flatter noise figure than HackRF One—especially at higher frequencies—but exact per-frequency NF values are uncalibrated per unit and vary with temperature and gain setting.

2. **Third-Order Intermodulation ($\text{IIP3}$) & Spurious-Free Dynamic Range ($\text{SFDR}$):** Two strong out-of-band or adjacent-channel tones of equal input power $P_{\text{in}}\;[\text{dBm}]$ at $f_1, f_2$ mix inside nonlinear LNAs/mixers to create **third-order intermodulation (IM3) phantom spurs** at $2f_1 - f_2$ and $2f_2 - f_1$ with input-referred power:
   $$P_{\text{IM3,in}} = 3 P_{\text{in}} - 2\,\text{IIP3}$$
   Setting $P_{\text{IM3,in}} = P_N$ gives the receiver's **Spurious-Free Dynamic Range**:
   $$\text{SFDR} = \frac{2}{3}\left(\text{IIP3} - P_N\right)$$
   Because $P_{\text{IM3,in}}$ grows at **3 dB per 1 dB** of input power, a $+10\text{ dB}$ excess front-end gain push increases phantom intermodulation spurs by $+30\text{ dB}$ relative to thermal noise.

3. **DC Offset & Local Oscillator (LO) Leakage:** In zero-IF (direct-conversion) receivers like HackRF One, LO self-mixing through finite LO-to-RF mixer isolation and baseband amplifier offsets inject a strong static tone at $f_{\text{BB}} = 0\text{ Hz}$ (the center "DC spike"). HackRF Pro eliminates this artifact via its FPGA/IF architecture; however, residual LO leakage at harmonics or sub-harmonics and external EMI coupling remain possible in uncalibrated setups.

4. **I/Q Gain and Phase Imbalance (Mirror Image Ghosts at $-f_{\text{BB}}$):** If the analog quadrature downconverter exhibits fractional gain mismatch $\epsilon$ and phase departure $\phi$ radians from exact $90^\circ$ orthogonality, the received baseband sequence takes the conjugate-coupled form:
   $$x_{\text{rx}}(t) = K_1\,x(t) + K_2\,x^*(t), \qquad K_1 = \frac{1 + (1+\epsilon)e^{-j\phi}}{2}, \qquad K_2 = \frac{1 - (1+\epsilon)e^{j\phi}}{2}$$
   Because taking the complex conjugate flips the frequency axis ($\mathcal{F}\{x^*(t)\}(f) = X^*(-f)$), every real signal at baseband offset $+f_{\text{BB}}$ leaks a **phantom mirror image** at $-f_{\text{BB}}$ attenuated by the **Image Rejection Ratio (IRR)**:
   $$\text{IRR} = \frac{|K_1|^2}{|K_2|^2} = \frac{1 + (1+\epsilon)^2 + 2(1+\epsilon)\cos\phi}{1 + (1+\epsilon)^2 - 2(1+\epsilon)\cos\phi} \approx \frac{4}{\epsilon^2 + \phi^2} \qquad (|\epsilon|, |\phi| \ll 1)$$
   Even modest analog mismatch ($\epsilon = 0.05$ [$0.42\text{ dB}$], $\phi = 3^\circ = 0.052\text{ rad}$) limits $\text{IRR} \approx 28.8\text{ dB}$; a $1\% / 1^\circ$ mismatch still limits $\text{IRR} \approx 40.0\text{ dB}$. In `hackrf_sweep`, where both $[-7.5, -2.5]\text{ MHz}$ and $[+2.5, +7.5]\text{ MHz}$ are retained from the same retune, a strong $+50\text{ dB}$-SNR transmitter at $+5\text{ MHz}$ baseband offset will project a visible $+10\text{--}20\text{ dB}$ **ghost emitter** directly into the kept $-5\text{ MHz}$ sub-band!

### 3.4 Gain Staging & ADC Overload / Clipping Failure Modes

HackRF exposes three cascaded analog receive gain stages:
1. **RF Amplifier (`amp`, `-a`):** Switchable front-end LNA, bypassed ($0\text{ dB}$) or enabled ($\approx +11\text{ dB}$ nominal, frequency-dependent).
2. **IF / Transceiver LNA (`lna`, `-l`):** On HackRF One (MAX2837/2839), programmable $0\text{--}40\text{ dB}$ in $8\text{ dB}$ steps. Note that on **HackRF Pro**, the **MAX2831** transceiver datasheet natively implements a $33\text{ dB}$ RF/LNA gain range in coarse states ($0 / 16 / 33\text{ dB}$, i.e., $-16\text{ dB}$ and $-33\text{ dB}$ steps from high gain); host tools preserve the legacy `-l` interface while firmware maps requested values to hardware register states.
3. **Baseband VGA (`vga`, `-g`):** Programmable $0\text{--}62\text{ dB}$ in $2\text{ dB}$ binary-weighted steps (both MAX2837 and MAX2831).

By the cascaded **Friis noise factor** and **cascaded IIP3** relations for stages $1, 2, 3$:

$$F_{\text{sys}} = F_1 + \frac{F_2 - 1}{G_1} + \frac{F_3 - 1}{G_1 G_2}, \qquad \frac{1}{\text{IIP3}_{\text{sys}}} = \frac{1}{\text{IIP3}_1} + \frac{G_1}{\text{IIP3}_2} + \frac{G_1 G_2}{\text{IIP3}_3}$$

Gain staging is a direct trade between sensitivity and linearity:
- Turning on the RF amp ($G_1 \approx 11\text{ dB}$) improves noise figure in quiet bands, **but** divides system IIP3 by up to $G_1$ and drives strong nearby transmitters (such as an adjacent Wi-Fi AP or LTE tower) into analog compression or ADC clipping.
- **ADC Clipping / Saturation:** When instantaneous $I[n]$ or $Q[n]$ exceeds the signed 8-bit rail $[-128, +127]$, hard saturation adds a high-energy impulsive clipping error $e[n] = \operatorname{clip}(x[n]) - x[n]$. Its Fourier spectrum consists of **broadband noise-floor elevation** across the entire $20\text{ MHz}$ instantaneous span plus **aliased odd-order harmonics** ($3f_{\text{BB}}, 5f_{\text{BB}}, \dots$ folded across $\pm 10\text{ MHz}$). In a waterfall, ADC saturation mimics sudden broadband jamming or phantom carriers. Therefore, SeeFi must surface overload/clipping indicators whenever available and treat mid-session gain changes as explicit calibration discontinuities rather than continuous RF power trends.

### 3.5 Unit Honesty & the End-to-End Radiometric Calibration Chain

Relating a digital FFT bin level $P_{\text{dBFS}}(f)$ back to physical RF power at the receiver SMA port $P_{\text{port}}(f)\;[\text{dBm}]$, isotropic-equivalent incident power $P_{\text{iso}}(f)\;[\text{dBm}]$, and electric field strength $E(f)\;[\text{dB}\mu\text{V/m}]$ requires the complete frequency- and state-dependent calibration chain:

$$P_{\text{port}}(f)\;[\text{dBm}] = P_{\text{dBFS}}(f) - G_{\text{sys}}\!\left(f, T, g_{\text{amp}}, g_{\text{LNA}}, g_{\text{VGA}}\right) - C_{\text{win/FFT}}$$

$$P_{\text{iso}}(f)\;[\text{dBm}] = P_{\text{port}}(f) + L_{\text{cable}}(f) - G_{\text{ant}}(f, \theta, \phi)$$

$$E(f)\;[\text{dB}\mu\text{V/m}] = P_{\text{port}}(f)\;[\text{dBm}] + 107.0 + L_{\text{cable}}(f) + \text{AF}(f, \theta, \phi)$$

where $G_{\text{sys}}(f, T, \mathbf{g})$ is the combined analog-gain and ADC-scale transfer function ($\text{dBFS} - \text{dBm}$), $C_{\text{win/FFT}}$ is the exact window/FFT normalization offset ($-6.02\text{ dB}$ for uncompensated Hann on a CW tone in `hackrf_sweep`), $L_{\text{cable}}(f) \ge 0$ is coaxial/connector attenuation, $G_{\text{ant}}(f, \theta, \phi)$ is directional antenna gain in dBi (which depends on unknown arrival direction $(\theta, \phi)$ and polarization), $107.0\text{ dB} = 20\log_{10}(\sqrt{50 \times 10^{-3}} / 10^{-6})$ converts $\text{dBm}$ to $\text{dB}\mu\text{V}$ in $50\,\Omega$, and $\text{AF}(f) = 20\log_{10}(f_{\text{MHz}}) - G_{\text{ant}}[\text{dBi}] - 29.77\text{ dB/m}$ is the antenna factor.

> [!CAUTION]
> **Hard Epistemic Rule for SeeFi:** Because $G_{\text{sys}}(f, T, \mathbf{g})$ varies by $> 10\text{--}20\text{ dB}$ across $0.1\text{--}6\text{ GHz}$ and across baseband filter ripple—and $L_{\text{cable}}, G_{\text{ant}}(\theta, \phi)$ are unknown in uncalibrated setups—raw `hackrf_sweep` output **MUST NEVER** be labeled `dBm`, `dBm/Hz`, or `dBμV/m`. It must be labeled **`dB (uncalibrated, relative to digital full scale)`** or **`dBFS (windowed, uncalibrated)`** unless an explicit, versioned, frequency-dependent bench calibration table is loaded and displayed in the status strip.

---

## 4. Exact Vendor Interface (`hackrf_sweep`) & Adapter Boundary Architecture

Consistent with SeeFi's design plan ([research notes](../research.md): *"prefer the existing vendor output as an optional input over a USB binding or new firmware"*), this section documents the exact verified behavior of Great Scott Gadgets' `hackrf_sweep` utility (`hackrf_sweep.c`).

### 4.1 Verified `hackrf_sweep` DSP Pipeline & Output Schemas

Inside `hackrf_sweep.c`, each 16,384-byte USB sweep block (`BYTES_PER_BLOCK = 16384`, transferred in batches of `BLOCKS_PER_TRANSFER = 16`) starts with a 10-byte firmware header (`0x7F 0x7F` magic bytes plus an 8-byte little-endian `uint64_t` frequency in Hz) followed by 8-bit signed I/Q samples. For each block:

1. **Tail extraction & Hann windowing:** The pointer skips to the last $N_{\text{FFT}}$ complex samples (`buf += BYTES_PER_BLOCK - num_fft_bins * 2`), scales each signed 8-bit sample by $1/128$, and multiplies by a symmetric Hann window:
   $$w[n] = 0.5\left(1 - \cos\!\left(\frac{2\pi n}{N_{\text{FFT}} - 1}\right)\right), \qquad x_w[n] = \frac{I[n] + j\,Q[n]}{128}\,w[n]$$
2. **FFT & `logPower`:** Single-precision FFTW (`fftwf_execute`) computes $X_w[k]$, and `logPower(fftwOut[k], 1.0f / num_fft_bins)` emits:
   $$P_{\text{sweep}}[k] = 10\log_{10}\!\left(\left|\frac{X_w[k]}{N_{\text{FFT}}}\right|^2\right)$$
   *(Notice that `hackrf_sweep` divides by $N_{\text{FFT}}$ rather than $S_1 \approx 0.5 N_{\text{FFT}}$ or $\sqrt{f_s S_2}$. Thus a $0\text{ dBFS}$ bin-centered CW tone reads $-6.02$, and broadband noise scales as $-10\log_{10}(N_{\text{FFT}}) - 4.26\text{ dB}$ relative to full-scale noise power!)*
3. **Bin-width constraints (`-w`):** Valid range is **$2{,}445\text{ Hz} \le \Delta f \le 5{,}000{,}000\text{ Hz}$** (the lower bound corresponds to $N_{\text{FFT,max}} = 8{,}180$ fitting within a 16 KiB block; the upper bound corresponds to $f_s / 4 = 5\text{ MHz}$ for interleaved mode; `num_fft_bins` is rounded to a multiple of 4—specifically an odd multiple of 4 so the two extracted $N_{\text{FFT}}/4$ quarters align symmetrically).

#### Default CSV Schema

Each hardware tune step emits **two CSV rows** (one per kept $5\text{ MHz}$ sub-band):

```text
date, time, hz_low, hz_high, hz_bin_width, num_samples, dB_0, dB_1, ..., dB_{M-1}
```

| Column | Example | Verified Semantics & Gotchas |
|---|---|---|
| `date` | `2026-12-15` | Host local/UTC date (`YYYY-MM-DD`) stamped from `usb_transfer_time` on host USB callback receipt |
| `time` | `17:04:12.384910` | Host timestamp with microsecond precision (`HH:MM:SS.ffffff`); **identical** across both rows emitted from the same tune step, and **shared** across up to 16 blocks inside a single USB bulk transfer callback! |
| `hz_low` | `2400000000` | Lower frequency edge (Hz, `uint64_t`) of this $5\text{ MHz}$ sub-band |
| `hz_high` | `2405000000` | Upper frequency edge (Hz, `uint64_t`), equal to `hz_low + 5_000_000` |
| `hz_bin_width` | `100000.00` | Actual FFT bin spacing $\Delta f = f_s / N_{\text{FFT}}$ (Hz, float `%.2f`); may differ slightly from requested `-w` due to FFT size rounding |
| `num_samples` | `200` | **Parser trap:** Prints `num_fft_bins` ($N_{\text{FFT}}$, the full 20 MHz FFT length), **NOT** the number of dB values on this line! The number of dB values on this row is strictly **`num_fft_bins / 4`** ($M = 50$ in this example). |
| `dB_0 ... dB_{M-1}` | `-68.42, ...` | $M = N_{\text{FFT}}/4$ floating-point values (`%.2f`), uncalibrated Hann-windowed dBFS-like power |

#### Binary Output Mode (`-B`)

Passing `-B` (mutually exclusive with `-I` inverse-FFT mode) writes compact binary sub-band records without text formatting overhead. Each tune step writes **two** back-to-back binary records, each containing:
1. `record_length` (`uint32_t`): byte length of the following payload, equal to `2 * sizeof(uint64_t) + (num_fft_bins / 4) * sizeof(float)`.
2. `band_edge_low`, `band_edge_high` (two `uint64_t` values in Hz).
3. `pwr` array: `num_fft_bins / 4` IEEE-754 single-precision `float` values.

> [!NOTE]
> **Critical limitation of `-B` binary mode:** Unlike the CSV format, `hackrf_sweep`'s binary records **omit wall-clock timestamps completely**. If `-B` is ever used for live streaming, the ingest adapter must attach monotonic arrival timestamps externally (and cannot reconstruct exact inter-transfer timing from a saved `-B` file alone). For SeeFi's initial offline replay and CSV ingest, CSV or SeeFi's own aggregate-only binary/JSONL receipt format is strictly superior.

### 4.2 Operational Quirks & Parser Hazards

A production ingest parser for `hackrf_sweep` must handle five verified quirks cleanly:

1. **Interleaved Non-Monotonic Frequency Order:** With `OFFSET = 7_500_000` Hz, tuning to $f_{\text{tune}} = f_0 + 7.5\text{ MHz}$ extracts FFT bins `[1 + 5*N/8 .. 1 + 7*N/8)` for $[f_0, f_0 + 5\text{ MHz}]$ and `[1 + N/8 .. 1 + 3*N/8)` for $[f_0 + 10\text{ MHz}, f_0 + 15\text{ MHz}]$. The next step advances $f_0 \to f_0 + 5\text{ MHz}$ ($f_{\text{tune}} = f_0 + 12.5\text{ MHz}$), emitting $[f_0 + 5, f_0 + 10]$ and $[f_0 + 15, f_0 + 20]$. Thus a single $20\text{ MHz}$ sweep block emits lines in **non-monotonic frequency order**:
   $$[2400, 2405] \xrightarrow{\text{same } t_1} [2410, 2415] \xrightarrow{\text{next tune } t_2} [2405, 2410] \xrightarrow{\text{same } t_2} [2415, 2420]$$
   A naive parser that starts a new waterfall row whenever `hz_low < prev_hz_low` will **fracture every $20\text{ MHz}$ block into two corrupted half-rows!** Correct sweep-frame assembly must group sub-bands by sweep cycle (detecting wraparound back to the configured `freq_min`, or completing the expected set of $5\text{ MHz}$ sub-bands across $[f_{\min}, f_{\max}]$).
2. **Coarse Transfer-Batched Timestamps & Wall-Clock Jumps:** `hackrf_sweep` stamps all blocks within one USB transfer (`BLOCKS_PER_TRANSFER = 16`) with the same host `gettimeofday()` wall clock. Wall clocks can also step backward under NTP adjustments, creating non-monotonic timestamps even in healthy runs. SeeFi must never assume strictly increasing wall-clock timestamps per CSV line.
3. **Silent Band Truncation & Buffer Drops:** USB bus contention, host CPU stalls, or incomplete `0x7F 0x7F` block sync cause missing $5\text{ MHz}$ sub-bands within a sweep or multi-second stalls. Unreceived sub-bands must be marked `Missing` / `NaN`—never filled from the previous sweep (which would fabricate a phantom persistent carrier) and never zero-filled.
4. **In-Band Diagnostics on `stderr`:** `hackrf_sweep` writes startup parameters, sweep-rate telemetry, and USB error messages to `stderr` while streaming CSV to `stdout`. The adapter must separate `stdout` (data) from `stderr` (structured health/error diagnostics).
5. **Unverified Hardware Gain/State Changes:** `hackrf_sweep` takes fixed CLI flags (`-f`, `-w`, `-l`, `-g`, `-a`, `-N`, `-1`) at process start and does not emit gain values inside CSV rows. Gain metadata must therefore be captured from the exact launch invocation (or sidecar receipt) and never guessed from bin levels.

### 4.3 Receive-Only Ingest Adapter Boundary

SeeFi enforces strict separation between its dependency-light Rust core (`seefi-core`) and any optional live SDR interface.

```mermaid
flowchart LR
    subgraph Sources ["Input Sources (Explicit Provenance)"]
        SYN["Synthetic Generator (Deterministic PRNG)"]
        REP["Local Replay File (Aggregate Receipt / CSV)"]
        LIVE["Optional Live Adapter (Subprocess Pipe: hackrf_sweep)"]
    end

    subgraph Boundary ["Ingest & Validation Boundary"]
        PARSE["Parser & Sweep Assembler (Handles Interleaved 5 MHz Sub-Bands)"]
        GUARD["Clock, Gap & Sanity Guard (Monotonic Time, Clip/Drop Flags)"]
    end

    subgraph Core ["seefi-core (Zero USB / Zero TX Surface)"]
        MODEL["Immutable SweepFrame + AcquisitionGap Stream"]
        AGG["Honest Aggregator (Linear Mean / P50 / P95 / Peak-Hold)"]
        EXP["Aggregate Experiment Receipt (SHA-256, Zero Raw I/Q)"]
    end

    subgraph Outputs ["Consumers"]
        CLI["CLI Summary & Verification"]
        UI["Waterfall + Trace Viewer (Future Issue #3)"]
    end

    SYN --> MODEL
    REP --> PARSE
    LIVE -->|"stdout CSV / stderr health"| PARSE
    PARSE --> GUARD --> MODEL
    MODEL --> AGG
    MODEL --> EXP
    AGG --> CLI
    AGG --> UI
```

**Why Process-Isolated Subprocess Pipe over Direct `libhackrf` FFI (for Phase 1 / Issue #2):**

| Criterion | Subprocess Pipe (`hackrf_sweep`) | Direct `libhackrf` C-FFI |
|---|---|---|
| **Receive-only safety guarantee** | Structurally cannot call `hackrf_start_tx()`—`hackrf_sweep` contains no transmit mode at all | Full `libhackrf` ABI exposes TX functions; requires audit/wrapper discipline |
| **Crash & USB fault isolation** | USB disconnect, libusb hang, or SIGSEGV terminates child process cleanly; parent emits `AcquisitionGap(DeviceDisconnect)` | USB/FFI bug can crash or deadlock the entire viewer process |
| **Build & portability** | Zero C toolchain or `libusb`/`libfftw3` build dependency for offline Rust core & CLI replay | Complicates cross-platform builds on hosts without HackRF drivers |
| **Tradeoff / future escape hatch** | Cannot access HackRF Pro 16-bit extended-precision fixed-tune mode or raw ADC clip counters | Worth evaluating *only* in a later qualified phase if extended-precision fixed-tune DSP is needed |

**Failure Handling Contract at the Adapter Boundary:**
- **USB disconnect / child exit:** Emit an immediate `AcquisitionGap { reason: DeviceDisconnected, ... }` and transition UI/CLI status to `Unavailable`; never silently freeze on the last sweep as if live.
- **Read timeout / stall ($> \max(3 T_{\text{sweep}}, 1.5\text{ s})$):** Emit `AcquisitionGap { reason: StreamStalled, ... }` while the gap remains open.
- **Incomplete sweep (missing $5\text{ MHz}$ sub-bands):** Emit the partial `SweepFrame` with explicit `missing_bin_mask` (or `Option<f32>` / `NaN` sentinel) and `QualityFlags::PARTIAL_SWEEP`, never backfilling stale bins.
- **Zero raw I/Q persistence:** The adapter operates exclusively on aggregate spectral power bins; no raw waveform buffer is written to disk.

---

## 5. Formal Data Model & Deterministic Synthetic Fixture Mathematics

### 5.1 Aggregate-Only Domain Schema

To guarantee that synthetic fixtures, offline replays, and optional live captures flow through identical verification and rendering code—with zero raw I/Q retention—`seefi-core` models a spectrum session as an ordered stream of typed events:

```rust
pub enum SourceKind {
    Synthetic, // Deterministic mathematical generator; never evidence of RF
    Replay,    // Local bounded aggregate recording
    Live,      // Active receive-only hardware adapter
}

pub enum PowerUnit {
    UncalibratedDbfsRel,   // e.g., hackrf_sweep windowed dBFS-like values
    CalibratedDbmPerBin,   // Requires verified CalibrationProfile + ENBW
    CalibratedPsdDbmPerHz, // Requires verified CalibrationProfile + ENBW
}

pub enum CalibrationState {
    Uncalibrated,
    SyntheticReference,
    BenchCalibrated { profile_sha256: [u8; 32], valid_temp_c: (f32, f32) },
}

pub struct TimestampPair {
    pub mono_ns: u64,              // Strictly monotonic session timeline (primary axis)
    pub wall_utc_ns: Option<i64>,  // Optional wall-clock reference; may jump/be absent
    pub clock_uncertain: bool,     // True if NTP jump, uncalibrated clock, or missing wall time
}

pub struct GainConfig {
    pub rf_amp_enabled: Option<bool>,
    pub if_lna_db: Option<u8>,
    pub bb_vga_db: Option<u8>,
}

bitflags! {
    pub struct QualityFlags: u32 {
        const PARTIAL_SWEEP       = 0b0000_0001; // One or more sub-bands dropped
        const ADC_CLIPPED         = 0b0000_0010; // Hardware/synthetic overload detected
        const GAIN_STEP_BOUNDARY  = 0b0000_0100; // Gain changed relative to prior frame
        const NON_MONOTONIC_INPUT = 0b0000_1000; // Out-of-order timestamp observed on ingest
        const RESAMPLED_BINS      = 0b0001_0000; // Frequency grid re-binned for display
    }
}

pub enum SpectrumEvent {
    SweepFrame {
        seq_id: u64,
        ts: TimestampPair,
        sweep_duration_us: u32,    // Reflects time skew across [freq_start_hz, freq_stop_hz]
        freq_start_hz: u64,
        bin_width_hz: f64,
        rbw_3db_hz: f64,           // Explicit window-corrected 3 dB RBW (e.g., 1.44 * bin_width)
        enbw_hz: f64,              // Explicit window ENBW (e.g., 1.50 * bin_width for Hann)
        num_averages: u32,         // K independent periodograms averaged (K = 1 for raw hackrf_sweep)
        unit: PowerUnit,
        gain: GainConfig,
        flags: QualityFlags,
        bins_db: Vec<Option<f32>>, // None = unobserved sub-band; NEVER 0.0 or interpolated
    },
    AcquisitionGap {
        start_ts: TimestampPair,
        end_ts: TimestampPair,
        reason: GapReason,         // PlannedSyntheticGap | DeviceDisconnected | StreamStalled | UserPaused
    },
}
```

**Immutable Experiment Receipt:** Any saved replay or CLI verification run emits a compact JSON/CBOR receipt containing:
- `schema_version`, `source_kind`, `calibration_state`, `generator_seed` (if `Synthetic`),
- host OS / tool version / CLI parameters (if `Live`/`Replay`),
- summary statistics (frame count, gap count & total blackout duration, observed peak frequency/level, quality flag counts),
- `content_sha256`: SHA-256 digest over the canonical serialized aggregate event stream—guaranteeing reproducible before/after visual and numerical regression checks without ever storing raw I/Q waveforms.

### 5.2 Mathematical Specification of SeeFi's Canonical Synthetic Fixture

To satisfy the acceptance criteria in [docs/visual-direction.md](../visual-direction.md) and Issues #2/#3 (*"a steady narrowband signal, a known hop, nearby bursts, a weak visible signal, and a deliberate gap"* plus *"verify a known peak and non-monotonic input; expose device disconnect or dropped data"*), SeeFi defines a **two-tier deterministic synthetic specification**:

1. **Tier A — Baseband I/Q DSP Self-Test Fixture (ephemeral, unit-test only, never persisted):** Generates exact $N$-sample complex baseband sequences $x[n] = I[n] + jQ[n]$ (complex AWGN + bin-centered CW tone + half-bin offset CW tone $f = (k_0 + 0.5)\Delta f$) and runs the actual Hann-windowed FFT estimator to assert Parseval conservation, $-6.02\text{ dB}$ coherent gain, $1.50\Delta f$ NENBW, $-1.42\text{ dB}$ scalloping loss, and $+2.51\text{ dB}$ log-vs-linear noise offset to machine tolerance.
2. **Tier B — Canonical Aggregate Sweep Fixture (`seefi_canonical_v1`, CLI replay & UI acceptance):** Directly synthesizes exact statistical realizations of $K$-averaged Hann-windowed periodogram power bins in `UncalibratedDbfsRel` using a fixed, cross-platform deterministic PRNG (e.g., `ChaCha8Rng` with seed `0x5345_4546_495F_3031` [`"SEEFI_01"`]).

#### Grid & Base Parameters (`seefi_canonical_v1`)

- **Nominal frequency span:** $f \in [2400.0,\, 2500.0]\text{ MHz}$ ($B_{\text{total}} = 100\text{ MHz}$, explicitly badged `SYNTHETIC — NOT LIVE RF`), uniform bin width $\Delta f = 250\text{ kHz}$ ($M = 400$ bins; bin centers $f_k = 2400.125 + 0.25\,k\text{ MHz}$, cleanly divisible into twenty $5\text{ MHz}$ sub-bands of 20 bins each to mimic `hackrf_sweep` geometry).
- **Window model:** Hann ($\text{NENBW} = 1.50 \implies \text{ENBW} = 375\text{ kHz}$; $\text{RBW}_{3\text{dB}} = 1.44\,\Delta f = 360\text{ kHz}$), spectral power kernel $G_{\text{Hann}}(\delta) = \left|\frac{W_{\text{Hann}}(\delta)}{W_{\text{Hann}}(0)}\right|^2$ where $\delta = (f_k - f_0)/\Delta f$:
  $$\frac{W_{\text{Hann}}(\delta)}{W_{\text{Hann}}(0)} = \frac{\operatorname{sinc}(\delta)}{1 - \delta^2} \quad (\text{removable limit } \tfrac{1}{2} \text{ at } \delta = \pm 1), \qquad \operatorname{sinc}(\delta) = \frac{\sin(\pi\delta)}{\pi\delta}$$
- **Time axis:** Duration $T = 60.0\text{ s}$, nominal cadence $\Delta t = 100\text{ ms}$ ($600$ nominal frame slots, $r = 0, \dots, 599$, $t_r = 0.1\,r\text{ s}$), `sweep_duration_us = 12_500`.
- **Averaging parameter:** Default $K = 4$ linear power averages per frame ($\text{RSD} = 50\%$, exact dB std $\frac{10}{\ln 10}\sqrt{\psi_1(4)} \approx 2.31\text{ dB}$); alternate stress profile `K = 1` reproduces raw single-periodogram speckle ($\text{RSD} = 100\%$, dB std $= 5.57\text{ dB}$).

#### Exact Signal & Noise Floor Model

For each frame $r$ (outside the blackout gap) and bin $k$, let the deterministic **noise power per bin** be $P_n = 10^{-9.0}$ ($\mu_{\text{noise}} = -90.0\text{ dBFS}_{\text{rel}}$) and the total **deterministic signal power** in bin $k$ at time $t_r$ be $P_{\text{sig}}[r, k] = P_{\text{cw}} + P_{\text{hop}} + P_{\text{burst}} + P_{\text{weak}}$.

The exact statistical distribution of a $K$-averaged linear periodogram bin containing deterministic signal power $P_{\text{sig}}$ plus complex Gaussian noise power $P_n$ is a scaled **noncentral chi-squared distribution with $2K$ degrees of freedom** and noncentrality parameter $\lambda = 2K\,P_{\text{sig}} / P_n$:

$$\widehat{P}[r, k] = \frac{P_n}{2K}\sum_{m=1}^{K}\left[\left(u_{m,1} + \sqrt{\frac{2 P_{\text{sig}}[r, k]}{P_n}}\right)^2 + u_{m,2}^2\right], \qquad u_{m,1}, u_{m,2} \stackrel{\text{i.i.d.}}{\sim} \mathcal{N}(0, 1)$$

and reported bin level $L_{\text{dB}}[r, k] = 10\log_{10}\widehat{P}[r, k]$. Notice two exact properties:
- Where $P_{\text{sig}} = 0$, $\widehat{P}[r, k] \sim \operatorname{Gamma}(K, P_n / K)$ with exact mean $P_n$ and exact variance $P_n^2 / K$ (reducing to $\operatorname{Exp}(1/P_n)$ at $K=1$).
- Where $P_{\text{sig}} \gg P_n$, $\mathbb{E}[\widehat{P}] = P_{\text{sig}} + P_n$ with realistically damped variance $\operatorname{Var}(\widehat{P}) = \frac{P_n^2 + 2 P_n P_{\text{sig}}}{K}$.

#### Canonical Fixture Components

| # | Feature | Exact Frequency & Temporal Specification | Linear Excess Power / SNR re $\mu_{\text{noise}} = -90.0\text{ dBFS}_{\text{rel}}$ | Acceptance Test Purpose |
|---|---|---|---|---|
| **1** | **Complex AWGN Floor** | All $k \in [0, 399]$, all active $t_r$ | $P_n = 10^{-9.0}$ ($-90.0\text{ dBFS}_{\text{rel}}$, $K = 4$ or $1$) | Verifies noise-floor uniformity, variance law, and zero $-2.51\text{ dB}$ log-averaging bias |
| **2** | **Steady Narrowband CW Tone** | $f_{\text{cw}} = 2412.125\text{ MHz}$ (bin center $k=48$; optional $+125\text{ kHz}$ half-bin variant in DSP tests), active all $t_r$ | $+28.0\text{ dB}$ ($-62.0\text{ dBFS}_{\text{rel}}$), shaped by $G_{\text{Hann}}(\delta)$ | Verifies frequency readout accuracy, RBW main-lobe width, sidelobe decay, and aligned cursor lock |
| **3** | **Deterministic Frequency Hop** | $f_1 = 2437.125\text{ MHz}$ ($k=148$) for $t_r < 20.0\text{ s}$; steps discontinuously to $f_2 = 2462.125\text{ MHz}$ ($k=248$) for $t_r \ge 20.0\text{ s}$ | $+24.0\text{ dB}$ ($-66.0\text{ dBFS}_{\text{rel}}$), shaped by $G_{\text{Hann}}(\delta)$ | Signature "old trail / new thread" visual test for Space-to-freeze A/B frequency comparison |
| **4** | **Adjacent Pulsed / Bursty Interference** | Band-limited raised-cosine plateau centered at $f_{\text{burst}} = 2442.125\text{ MHz}$ ($5.0\text{ MHz}$ above $f_1$), $B_{\text{burst}} = 4.0\text{ MHz}$ ($16$ bins); deterministic bursts at $t \in [6.0, 6.5], [14.0, 14.3], [24.0, 24.6], [44.0, 44.4], [52.0, 52.5]\text{ s}$ | $+22.0\text{ dB}$ peak PSD ($-68.0\text{ dBFS}_{\text{rel}}$), Hann-convolved edges | Tests sidelobe separation from $f_1$, temporal crispness (no smeared trails), and mean-vs-peak visibility |
| **5** | **Low-SNR Weak Persistent Signal** | Center $f_{\text{weak}} = 2478.125\text{ MHz}$, bandwidth $0.5\text{ MHz}$ ($2$ bins, Gaussian envelope), active all $t_r$ | **$+4.5\text{ dB}$** above $P_n$ ($\mathbb{E}[\widehat{P}] \approx -84.2\text{ dBFS}_{\text{rel}}$ total; $+4.5\text{ dB}$ excess SNR) | Tests perceptual legibility in navy–teal–amber and grayscale ramps; proves max-hold noise inflation ($+7.15\text{ dB}$ at $K=100$) would bury it while 2D waterfall visual integration across rows makes it cleanly detectable |
| **6** | **Explicit Acquisition Blackout Gap** | **$[t_{\text{gap,start}}, t_{\text{gap,end}}] = [34.0\text{ s}, 39.0\text{ s}]$** ($50$ omitted frame slots) | Emitted as `AcquisitionGap { reason: PlannedSyntheticGap }`; **zero `SweepFrame` records emitted inside interval** | Verifies explicit blank labeled band (never zeros, never noise-floor fill, never interpolated across gap) |

#### Optional Fault-Injection Profile (`seefi_faults_v1`, Automated Robustness Suite)

Extends `seefi_canonical_v1` with three controlled anomalies to test defensive ingest without requiring hardware:
1. **Non-monotonic timestamps:** Frame $r = 120$ injects a $-2.0\text{ s}$ backward jump on `wall_utc_ns` (simulating NTP slew/step while `mono_ns` stays valid $\implies$ sets `clock_uncertain = true`), and a separate malformed input test file injects an out-of-order `mono_ns` record (verifying `QualityFlags::NON_MONOTONIC_INPUT` flagging / deterministic rejection).
2. **Clipped frame burst:** Frames $r \in [280, 285]$ set `QualityFlags::ADC_CLIPPED`, elevate the broadband noise floor across $[2400, 2420]\text{ MHz}$ by $+12.0\text{ dB}$, and inject folded odd-harmonic phantom spurs—verifying that clipping warnings surface visibly in CLI and UI status strips.
3. **Mid-session gain step:** At $t = 48.0\text{ s}$ ($r = 480$), metadata changes `if_lna_db: 16 -> 32`, shifting all subsequent reported `dBFS_rel` values by $+16.0\text{ dB}$ and setting `QualityFlags::GAIN_STEP_BOUNDARY` on frame $480$—verifying that the viewer marks the gain discontinuity explicitly instead of presenting it as a sudden room-wide RF surge.

---

## 6. Direct Engineering Implications for SeeFi (Issues #2 & #3)

| Engineering Insight | Issue #2 (Rust Core, Fixture, CLI Replay, Optional Adapter) | Issue #3 (Waterfall & Trace Desktop UI) |
|---|---|---|
| **Raw `hackrf_sweep` is uncalibrated windowed `dBFS_rel`** | Store `PowerUnit::UncalibratedDbfsRel` and `CalibrationState::Uncalibrated`; forbid defaulting labels to `dBm`. | Display unit explicitly in legend & cursor readout (`dBFS (rel, uncal)`); show explicit auto-scale bounds with lock toggle. |
| **Interleaved non-monotonic emission (`2400–2405 → 2410–2415 → 2405–2410 → 2415–2420`)** | Build a stateful sweep assembler keyed on sub-band grid completion, not naive `hz_low < prev_hz_low` splitting; parse `num_fft_bins / 4` columns, not `num_samples`. | Annotate `sweep_duration_us` so users understand rows are skewed sweeps; never blur across missing sub-bands. |
| **Log-averaging bias ($-2.51\text{ dB}$) & Max-Hold inflation ($+7.15\text{ dB}$ at $K=100$)** | Perform all multi-frame aggregation in linear power (`10^(dB/10)`) before log conversion; compute optional P50 / P95 / Peak-Hold as separate named tracks. | Keep primary trace on honest linear-power mean (or raw single frame when 1:1); render peak-hold only as an explicitly labeled secondary overlay so $+4.5\text{ dB}$ weak signals stay visible. |
| **Stepped-sweep low POI ($<1\%$–$4\%$ for Wi-Fi frames)** | Emit sweep cadence and effective `rbw_3db_hz` in CLI textual summaries; never output "channel empty" or classify bursts as Wi-Fi/devices. | Label absence of hits neutrally ("no observed energy in dwell"); render explicit `AcquisitionGap` bands with time labels, distinguishable in monochrome. |
| **Subprocess pipe boundary & fault flags** | Isolate optional `hackrf_sweep` behind a zero-TX subprocess adapter; emit `AcquisitionGap` on disconnect/stall and `QualityFlags` on partial sweeps, gain steps, or non-monotonic timestamps. | Surface `Synthetic` / `Replay` / `Live` / `Unavailable` text badge and quality flags in the compact status strip without cluttering the plot. |
| **Deterministic two-tier synthetic fixture** | Ship `seefi_canonical_v1` + `seefi_faults_v1` in `seefi-core` with SHA-256 receipts and zero-hardware CI verification of known peak, hop, gap, and non-monotonic input. | Use identical `seefi_canonical_v1` capture for hero/paused-at-hop-and-gap stills, monochrome checks, and first-frame/redraw tail-latency benchmarks. |

### Key Open Design Questions for the SeeFi Roadmap

1. **Multi-Row Waterfall Downsampling Policy (Time & Frequency Compression):** When a replay or live stream produces more sweeps per second than vertical pixels (or more FFT bins than horizontal pixels at $800\times 600$), should the default pixel reducer be **linear-power mean** (truthful noise floor and weak-signal SNR, but dims single-row bursts), **split-channel / dual-cue encoding** (mean luminance with a distinct peak/anomaly marker), or **user-selectable reducer (`Mean | P95 | Max-Hold`)** with the active mode pinned in the status strip?
2. **Aggregate Replay Persistence Format & `hackrf_sweep` Compatibility:** Should SeeFi's canonical local replay format be a **self-describing container** (e.g., JSONL/CBOR header with `CalibrationState`, `GainConfig`, `SourceKind`, and `AcquisitionGap` events plus compact binary/float bin payloads) with a one-way importer for raw `hackrf_sweep` CSV files, or should raw `hackrf_sweep` CSV plus a sidecar `.receipt.json` be a first-class replay artifact?
3. **Future HackRF Pro Extended-Precision (16-bit) & Clipping Telemetry Path:** `hackrf_sweep` is permanently locked to 8-bit 20 Msps stepped sweeping and does not report ADC saturation counts or expose HackRF Pro's 16-bit FPGA-decimated mode (ENOB 9–11). Should Issues #2/#3 freeze strictly on the receive-only `hackrf_sweep` subprocess boundary and defer any fixed-tune 16-bit / clip-counter adapter to a post-qualification milestone—or should `seefi-core`'s schema reserve explicit `adc_bits` and `clip_fraction` fields now so no schema migration is needed later?

---

## References

- **Welch, P. D. (1967).** "The use of fast Fourier transform for the estimation of power spectra: A method based on time averaging over short, modified periodograms." *IEEE Transactions on Audio and Electroacoustics*, 15(2), 70–73.
- **Harris, F. J. (1978).** "On the use of windows for harmonic analysis with the discrete Fourier transform." *Proceedings of the IEEE*, 66(1), 51–83.
- **Thomson, D. J. (1982).** "Spectrum estimation and harmonic analysis." *Proceedings of the IEEE*, 70(9), 1055–1096.
- **Heinzel, G., Rüdiger, A., & Schilling, R. (2002).** *Spectrum and spectral density estimation by the Discrete Fourier transform (DFT), including a comprehensive list of window functions and some new flat-top windows.* Max-Planck-Institut für Gravitationsphysik (Albert-Einstein-Institut), Hannover.
- **Great Scott Gadgets — HackRF Pro Documentation.** [hackrf.readthedocs.io/en/latest/hackrf_pro.html](https://hackrf.readthedocs.io/en/latest/hackrf_pro.html) and [Hardware Components](https://hackrf.readthedocs.io/en/latest/hardware_components.html).
- **Great Scott Gadgets — Official Host Tools (`hackrf_sweep`) & Source.** [hackrf.readthedocs.io/en/latest/hackrf_tools.html](https://hackrf.readthedocs.io/en/latest/hackrf_tools.html) and [github.com/greatscottgadgets/hackrf](https://github.com/greatscottgadgets/hackrf) (`host/hackrf-tools/src/hackrf_sweep.c`, `firmware/common/max2831.c`).
- **Analog Devices / Maxim Integrated.** *MAX2831/MAX2832 2.4GHz to 2.5GHz 802.11g/b RF Transceivers* datasheet (RX LNA/VGA gain structure) and *MAX5864* dual 8-bit ADC/DAC datasheet.
- **SeeFi Repository Documents.** [Research and test plan](../research.md), [How Wi-Fi sensing works](../how-wifi-sensing-works.md), and [Visual direction](../visual-direction.md).
