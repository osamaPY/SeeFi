# Statistical Detection, Experimental Evaluation, and Privacy Boundaries for Local Wi-Fi Sensing

> **Epistemic Status & Scope**
>
> - **Document status:** Foundational statistical, experimental, and privacy methodology monograph supporting [SeeFi / RoomWave Issue #1](https://github.com/pueo-labs/roomwave/issues/1) (Wi-Fi Channel State Information motion testing on a consented local lab link).
> - **No sensing results claimed:** Consistent with [README.md](../../README.md), [research.md](../research.md), [how-wifi-sensing-works.md](../how-wifi-sensing-works.md), and [visual-direction.md](../visual-direction.md), SeeFi is at design stage only. **No radio capture, hardware confirmation, motion detection run, or threshold qualification has been performed by SeeFi.** Every empirical figure quoted in this document originates strictly from cited peer-reviewed literature and describes those authors' specific setups—not SeeFi performance.
> - **Operational boundary:** This monograph formalizes the narrow, falsifiable scientific question of Issue #1: *on a qualified, owned, local radio link, can transparent non-ML statistical detectors distinguish controlled non-human fixture motion from no fixture motion while bounding false alarms, detection latency, spatial spillover, and abstention?* It explicitly excludes occupancy/emptiness claims, human identification, pose reconstruction, vital-sign extraction, through-wall sensing of unconsented spaces, and background surveillance.

---

## 1. Formal Hypothesis Formulation and Why "No Change" $\neq$ "Empty Room"

### 1.1 Discrete-Time CSI Observation Model

Let an authorized Wi-Fi transmitter–receiver pair exchange packets arriving at strictly increasing host timestamps $\{t_n\}_{n \ge 1}$ with possibly non-uniform inter-arrival intervals $\Delta t_n = t_n - t_{n-1}$. From the known training preamble of packet $n$, a CSI-capable chipset estimates the complex baseband Channel Frequency Response (CFR) across $K$ active OFDM subcarriers:

$$
\mathbf{h}_n = g_n \exp\!\left(j\phi_n \mathbf{1}_K + j\boldsymbol{\omega}_n\right) \odot \left(\mathbf{h}^{(s)}(\mathcal{E}_n) + \mathbf{h}^{(d)}_n(\theta_n) + \mathbf{h}^{(\text{ext})}_n\right) + \mathbf{w}_n \in \mathbb{C}^K,
$$

where $\odot$ denotes the Hadamard product and:

- $\mathbf{h}^{(s)}(\mathcal{E}_n) = \sum_{\ell \in \mathcal{L}_s} a_\ell e^{-j 2\pi \mathbf{f} \tau_\ell} \in \mathbb{C}^K$ is the **quasi-static multipath vector** induced by walls, furniture, stationary objects, antenna placement, and ambient dielectric properties in scene configuration $\mathcal{E}_n$ across subcarrier frequencies $\mathbf{f} = (f_1, \dots, f_K)^\top$ (consistent with the multipath model in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md));
- $\mathbf{h}^{(d)}_n(\theta_n) \in \mathbb{C}^K$ is the **dynamic scattering perturbation** produced by a target scatterer with time-varying physical state $\theta_n$ (position, orientation, velocity) inside the designated sensing zone $\mathcal{Z}$;
- $\mathbf{h}^{(\text{ext})}_n \in \mathbb{C}^K$ is **out-of-zone or non-target dynamic perturbation** (e.g., hallway passersby, oscillating fans, moving objects outside $\mathcal{Z}$);
- $g_n \in \mathbb{R}_{>0}$ is the receiver Automatic Gain Control (AGC) scalar (typically quantized to discrete gain steps), $\phi_n \in [-\pi, \pi)$ is common phase error (CPE) plus residual carrier frequency offset (CFO), and $\boldsymbol{\omega}_n = \beta_n \mathbf{k} + \boldsymbol{\psi}_0$ captures linear-in-subcarrier phase slope from packet detection delay (PDD) and sampling frequency offset (SFO) plus hardware phase offset;
- $\mathbf{w}_n \sim \mathcal{CN}(\mathbf{0}, \sigma_w^2 \mathbf{I}_K)$ models receiver thermal and ADC quantization noise.

On commodity single-antenna radios (and many multi-antenna receivers without locked local oscillators), the nuisance phase terms $(\phi_n, \boldsymbol{\omega}_n)$ fluctuate from packet to packet. Accordingly, transparent first-generation baselines operate either on scale-sanitized amplitudes $\mathbf{y}_n = \mathcal{T}(\lvert \mathbf{h}_n \rvert)$ (Section 2.2) or, when $M \ge 2$ coherent receive chains are available on the same RF clock, on complex inter-antenna CSI ratios $h_{n,k}^{(2)} / h_{n,k}^{(1)}$ that cancel $g_n$, $\phi_n$, and $\boldsymbol{\omega}_n$ identically.

### 1.2 The Composite Three-Way Decision Problem

Classical binary hypothesis testing (Neyman & Pearson, 1933; Kay, 1998) assumes that one of two well-specified statistical regimes holds and forces the detector to output either $\mathcal{H}_0$ or $\mathcal{H}_1$. In real indoor RF environments, forcing a binary verdict when packet rates collapse, AGC rails saturate, furniture moves, or hallway motion spills into the multipath field creates **silent false certainty**.

SeeFi therefore formulates Issue #1 as a **composite three-way decision problem** over observation window $\mathbf{Y}_t = \{(\mathbf{y}_n, t_n, \mathbf{m}_n) : t - T_w < t_n \le t\}$ (where $\mathbf{m}_n$ denotes non-identifying link-health metadata such as RSSI, AGC index, and MCS):

1. **Null hypothesis $\mathcal{H}_0$ (*No Target-Fixture Motion*):**
   The link satisfies all hardware, sampling, and baseline qualification constraints ($\mathbf{Y}_t \in \Omega_{\text{qual}}$), out-of-zone dynamic interference is within the qualified bound ($\lVert \mathbf{h}^{(\text{ext})}_n \rVert \le \epsilon_{\text{ext}}$), and the controlled target fixture inside $\mathcal{Z}$ is stationary ($\Delta \mathbf{h}^{(d)}_n = \mathbf{0}$). Crucially, $\mathcal{H}_0$ is a **composite union** over nuisance parameters $\boldsymbol{\eta} = (\mathcal{E}, g, \sigma_w^2)$:

   $$
   \mathcal{H}_0 \;=\; \mathcal{H}_0^{(\text{empty})} \;\cup\; \mathcal{H}_0^{(\text{still fixture})} \;\cup\; \mathcal{H}_0^{(\text{still objects / occupants})} \;\cup\; \mathcal{H}_0^{(\text{baseline RF noise})}.
   $$

2. **Alternative hypothesis $\mathcal{H}_1$ (*Target-Fixture Motion Detected*):**
   The link satisfies qualification ($\mathbf{Y}_t \in \Omega_{\text{qual}}$) and controlled mechanical fixture motion within $\mathcal{Z}$ induces a non-zero time-varying channel perturbation $\mathbf{h}^{(d)}_n(\theta_n)$ with nonzero temporal variation ($\exists\, n, n' \in \mathcal{W}_t$ such that $\mathbf{h}^{(d)}_n \neq \mathbf{h}^{(d)}_{n'}$).

3. **Abstention / Unqualified regime $\mathcal{H}_\varnothing$ (*Unavailable / Unqualified / Unknown*):**
   At least one validity precondition for testing $\mathcal{H}_0$ vs. $\mathcal{H}_1$ fails:
   - insufficient packet rate ($\hat{\lambda}_{\text{pkt}} < \lambda_{\min}$) or time gap ($\max \Delta t_n > \Delta t_{\max}$);
   - non-monotonic timestamps, link disconnect, or corrupted CSI frame headers;
   - AGC rail saturation or gain-toggle rate exceeding the sanitization bound;
   - static-baseline distribution shift from the frozen calibration session exceeding the qualification threshold (e.g., radio bumped, antenna rotated, furniture moved);
   - unbounded external spillover detected during qualification controls or continuous out-of-zone interference;
   - posterior uncertainty lying inside the optimal reject band (Section 1.4).

This three-way partition maps one-to-one onto SeeFi's UI and CLI output contract ([how-wifi-sensing-works.md](../how-wifi-sensing-works.md)):

| Formal Decision | SeeFi Output Label | Epistemic Meaning | Forbidden Interpretation |
| :--- | :--- | :--- | :--- |
| $d_1$ (reject $\mathcal{H}_0$) | `change detected` | Channel variation exceeded the frozen qualified baseline threshold | Does **not** prove a human is present, identify a person, or localize coordinates |
| $d_0$ (fail to reject $\mathcal{H}_0$) | `no change detected` | Channel variation remained consistent with qualified stationary baseline | Does **not** prove the room is empty or rule out blind-spot motion |
| $d_\varnothing$ (abstain) | `unavailable` *(with reason code)* | Link health, baseline validity, or statistical margin insufficient to emit a claim | Must **never** be interpolated, smoothed over, or coerced to `no change detected` |

### 1.3 Formal Proof of Epistemic Asymmetry: Why "No Change" $\neq$ "Empty Room"

A recurring conceptual error in consumer RF marketing is treating a quiet motion detector as proof of an empty room. Under passive single-link CSI, this inference is mathematically invalid for **three independent reasons**.

**Proposition 1 (Observational Non-Identifiability of Static Occupancy under Shift-Invariant Statistics).**
*Let $\mathcal{E}_{\text{empty}}$ denote an unoccupied room and $\mathcal{E}_{\text{occ}} = \mathcal{E}_{\text{empty}} \cup \{\mathcal{O}_{\text{static}}\}$ denote the same room containing an arbitrary stationary object or motionless human body $\mathcal{O}_{\text{static}}$. Assume stationary receiver noise $\mathbf{w}_n \stackrel{\text{i.i.d.}}{\sim} \mathcal{CN}(\mathbf{0}, \sigma_w^2 \mathbf{I}_K)$ and fixed hardware gain over window $\mathcal{W}$. Then:*

1. *For any temporal-difference or mean-centered change statistic $T(\mathbf{h}_1, \dots, \mathbf{h}_N) = \tilde{T}(\mathbf{h}_1 - \bar{\mathbf{h}}, \dots, \mathbf{h}_N - \bar{\mathbf{h}})$, the static channel vector cancels identically:*
   $$
   \mathbf{h}_n - \bar{\mathbf{h}} = \left(\mathbf{h}^{(s)}(\mathcal{E}) + \mathbf{w}_n\right) - \left(\mathbf{h}^{(s)}(\mathcal{E}) + \bar{\mathbf{w}}\right) = \mathbf{w}_n - \bar{\mathbf{w}},
   $$
   *so the sampling distributions under empty and statically occupied scenes are identical:*
   $$
   P_{T \mid \mathcal{E}_{\text{empty}}} \equiv P_{T \mid \mathcal{E}_{\text{occ}}} \implies D_{\text{KL}}\!\left(P_{T \mid \mathcal{E}_{\text{empty}}} \,\|\, P_{T \mid \mathcal{E}_{\text{occ}}}\right) = 0.
   $$
   *For amplitude-only statistics $\lvert \mathbf{h}_n \rvert$, $\mathbf{h}^{(s)}(\mathcal{E})$ enters only through the per-subcarrier Rician SNR $\nu_k = \lvert h^{(s)}_k(\mathcal{E}) \rvert / \sigma_w$; in the typical indoor high-SNR regime ($\nu_k \gg 1$), $\lvert h_{n,k} \rvert \approx \lvert h^{(s)}_k(\mathcal{E}) \rvert + \operatorname{Re}\!\left(w_{n,k} e^{-j\angle h^{(s)}_k}\right)$, whose mean-centered fluctuation has variance $\sigma_w^2/2$ independent of $\mathbf{h}^{(s)}(\mathcal{E})$.*

2. *Even if an uncentered static template $\hat{\mathbf{h}}^{(s)}_{\text{empty}}$ is recorded on Day 1, cross-day environmental nuisance drift $\boldsymbol{\delta}_{\text{env}}$ (thermal expansion, humidity-induced wall permittivity shifts, millimeter antenna cable settling, or a moved chair) acts additively on $\mathbf{h}^{(s)}$ in the exact same vector space $\mathbb{C}^K$ as $\Delta \mathbf{h}^{(s)}_{\mathcal{O}} = \mathbf{h}^{(s)}(\mathcal{E}_{\text{occ}}) - \mathbf{h}^{(s)}(\mathcal{E}_{\text{empty}})$. Because $\boldsymbol{\delta}_{\text{env}}$ is unmeasured and spans $\mathbb{C}^K$ with magnitude comparable to or larger than a distant static scatterer, the likelihood ratio between "empty room on Day 2" and "statically occupied room on Day 1" is unidentifiable without continuous empty-room re-grounding.*

3. *Geometric blind spots violate even the converse for slow motion:* Under the Fresnel-zone multipath diffraction model (Wang et al., 2016; Zhang et al., 2018), a scatterer moving tangentially along a constant-phase Fresnel ellipsoid (constant total reflection path length $d_{\text{Tx-S}} + d_{\text{S-Rx}}$) produces zero first-order path-length derivative ($\dot{\tau}_d = 0$) and thus zero Doppler shift; likewise, when $\mathbf{h}^{(d)}_n$ oscillates near a Fresnel boundary where static and dynamic phasors are collinear ($\angle \mathbf{h}^{(d)} - \angle \mathbf{h}^{(s)} \in \{0, \pi\}$), small phase perturbations yield near-zero first-order amplitude change $\partial \lvert \mathbf{h}^{(s)} + \mathbf{h}^{(d)} \rvert / \partial \theta \approx 0$.

**Corollary (Epistemic Asymmetry).** Let $B_{\text{empty}}$ be the event "room is empty" and $E_0 = \{T(\mathbf{Y}) < h\}$ be the event "no change detected." By Bayes' theorem,

$$
\frac{\mathbb{P}(B_{\text{empty}} \mid E_0)}{\mathbb{P}(\neg B_{\text{empty}} \mid E_0)} = \frac{\mathbb{P}(B_{\text{empty}})}{\mathbb{P}(\neg B_{\text{empty}})} \cdot \frac{\mathbb{P}(E_0 \mid B_{\text{empty}})}{\mathbb{P}(E_0 \mid \neg B_{\text{empty}})}.
$$

Because $\mathbb{P}(E_0 \mid \mathcal{E}_{\text{still occ}}) = \mathbb{P}(E_0 \mid \mathcal{E}_{\text{empty}}) = 1 - \alpha$ under Proposition 1, the Bayes factor separating "empty" from "statically occupied" given `no change detected` is identically **1** (zero evidential update). Therefore, `no change detected` is strictly a statement about **absence of detected temporal channel perturbation**, never a statement about room emptiness.

### 1.4 Decision-Theoretic Reject Option and Conformal Uncertainty Guards

To formalize when the detector must abstain ($d_\varnothing$) rather than guess between $d_0$ and $d_1$, we adopt **Chow's optimal error–reject framework** (Chow, 1970) and the **selective classification** risk–coverage formalism (El-Yaniv & Wiener, 2010), extended with an explicit out-of-envelope state $\mathcal{H}_\varnothing$.

Define the asymmetric loss matrix $L(d, \mathcal{H})$:

| True State $\backslash$ Action | $d_0$ (`no change`) | $d_1$ (`change`) | $d_\varnothing$ (`unavailable`) |
| :--- | :---: | :---: | :---: |
| $\mathcal{H}_0$ (No target motion, qualified) | $0$ | $c_{\text{FA}}$ | $c_{\text{rej}}$ |
| $\mathcal{H}_1$ (Target motion, qualified) | $c_{\text{MD}}$ | $0$ | $c_{\text{rej}}$ |
| $\mathcal{H}_\varnothing$ (Unqualified / link invalid) | $c_{\text{unqual}}$ | $c_{\text{unqual}}$ | $0$ |

SeeFi's epistemic discipline dictates the cost ordering:

$$
0 \;<\; c_{\text{rej}} \;<\; \min(c_{\text{FA}},\, c_{\text{MD}}) \;\ll\; c_{\text{unqual}}.
$$

Here, emitting an ungrounded verdict while link health or qualification is violated ($c_{\text{unqual}}$) is penalized far more heavily than explicit abstention ($c_{\text{rej}}$). Minimizing expected posterior risk $\mathbb{E}[L(d, \mathcal{H}) \mid \mathbf{Y}]$ yields a two-stage Bayes-optimal rule:

1. **Hard Qualification Gate:** If $\pi_\varnothing(\mathbf{Y}) = \mathbb{P}(\mathcal{H}_\varnothing \mid \mathbf{Y})$ exceeds $\frac{c_{\text{rej}}}{c_{\text{unqual}} + c_{\text{rej}}}$ (implemented deterministically via link-health and distribution-shift gates in Section 4.4), output $d_\varnothing$ immediately.
2. **Chow Reject Band (when qualified, $\pi_\varnothing = 0$):** Letting $\pi_1 = \mathbb{P}(\mathcal{H}_1 \mid \mathbf{Y}) = 1 - \pi_0$, expected risks are $R(d_0) = c_{\text{MD}} \pi_1$, $R(d_1) = c_{\text{FA}}(1 - \pi_1)$, and $R(d_\varnothing) = c_{\text{rej}}$. Thus the optimal action is:

   $$
   \delta^*(\mathbf{Y}) =
   \begin{cases}
   d_1, & \text{if } \pi_1 > 1 - \dfrac{c_{\text{rej}}}{c_{\text{FA}}}, \\[6pt]
   d_0, & \text{if } \pi_1 < \dfrac{c_{\text{rej}}}{c_{\text{MD}}}, \\[6pt]
   d_\varnothing, & \text{if } \dfrac{c_{\text{rej}}}{c_{\text{MD}}} \le \pi_1 \le 1 - \dfrac{c_{\text{rej}}}{c_{\text{FA}}}.
   \end{cases}
   $$

   The reject band is non-empty whenever $\frac{c_{\text{rej}}}{c_{\text{FA}}} + \frac{c_{\text{rej}}}{c_{\text{MD}}} < 1$, which is guaranteed by $c_{\text{rej}} < \frac{c_{\text{FA}} c_{\text{MD}}}{c_{\text{FA}} + c_{\text{MD}}}$.

**Distribution-Free Calibration via Conformal Anomaly Detection.** Because real CSI noise and indoor clutter deviate from idealized Gaussian distributions (heavy tails from impulsive interference and quantized AGC steps), parametric $p$-values often underestimate false alarms. Using **inductive conformal prediction** (Vovk, Gammerman & Shafer, 2005; 2022), suppose we hold out $m$ non-overlapping, temporally separated calibration blocks from Day-1 $\mathcal{H}_0$ recordings and compute nonconformity scores $\{s_1, \dots, s_m\}$ (e.g., a baseline detector score $T_i$). For a new test block score $s_{\text{new}}$, the conformal $p$-value is:

$$
p(s_{\text{new}}) = \frac{1 + \sum_{i=1}^{m} \mathbb{I}\{s_i \ge s_{\text{new}}\}}{m + 1}.
$$

Under exchangeability of the calibration blocks and the test block under $\mathcal{H}_0$, this guarantees finite-sample, distribution-free Type-I error control:

$$
\mathbb{P}_{\mathcal{H}_0}\!\left(p(s_{\text{new}}) \le \alpha\right) \le \alpha \qquad \forall\, \alpha \in (0, 1).
$$

**Methodological caveat on serial dependence:** Exchangeability holds across *separated blocks* (spaced well beyond the channel coherence and background correlation time) or across sessions, **not** across adjacent overlapping 100 Hz CSI frames. Applying conformal thresholds naively to frame-level correlated streams invalidates finite-sample coverage; hence SeeFi calibrates conformal quantiles on block-level maxima or pairs conformal screening with sequential stopping rules (Baseline B4 in Section 2.3) validated empirically via multi-day FAR/hr bounds (Section 4.3).

---

## 2. Transparent Non-ML Baseline Detectors and Sequential Change-Point Theory

### 2.1 Why SeeFi Must Freeze Transparent Baselines Before Considering Machine Learning

Before any learned model is considered for Issue #1, SeeFi mandates implementing, freezing, and benchmarking simple, mathematically interpretable statistical detectors ([research.md](../research.md)):

1. **Failure-mode observability:** When a variance, subspace eigenvalue, or autocorrelation detector triggers falsely, an engineer can inspect *which* subcarrier group, gain transition, or periodic harmonic caused the excursion. Black-box classifiers bury hardware artifacts inside opaque feature maps.
2. **Zero hidden scene priors:** Statistical change detectors operate strictly on temporal channel perturbation; they cannot hallucinate a plausible pose or room state from training-set class priors ([how-wifi-sensing-works.md](../how-wifi-sensing-works.md)).
3. **Analytical false-alarm budgeting:** Sequential change-point detectors expose explicit trade-off curves between Average Run Length under $\mathcal{H}_0$ ($\text{ARL}_0 \leftrightarrow 1/\text{FAR}$) and detection delay ($\text{ARL}_1$).
4. **Dependency-light Rust execution:** Every baseline below runs in deterministic, fixed-memory, real-time Rust with zero ML runtime dependencies.
5. **Scientific baseline floor:** Any future ML architecture must earn its complexity by strictly outperforming these frozen baselines on **whole held-out days and environments**—never on randomly split frames.

### 2.2 Common Input Sanitization and AGC-Invariant Normalization

Let $\mathbf{a}_n = \lvert \mathbf{h}_n \rvert \in \mathbb{R}_{\ge 0}^K$ be the raw subcarrier amplitude vector of packet $n$ after dropping null/guard/DC subcarriers.

**The AGC step trap.** Commodity Wi-Fi receivers continuously adjust their front-end gain $g_n$ in discrete steps (commonly 1–3 dB) to prevent ADC clipping when nearby Wi-Fi frames or co-channel bursts arrive. A sudden gain step scales the entire vector $\mathbf{a}_n \mapsto \gamma \mathbf{a}_n$, injecting a massive false excursion into any raw-amplitude energy detector.

Two exact multiplicative-gain-invariant normalizations eliminate scalar AGC steps:

1. **Unit-sphere ($\ell_2$) amplitude normalization:**
   $$
   \tilde{\mathbf{a}}_n = \frac{\mathbf{a}_n}{\lVert \mathbf{a}_n \rVert_2 + \epsilon}, \qquad \lVert \tilde{\mathbf{a}}_n \rVert_2 = 1.
   $$
2. **Centered log-amplitude (dB-shape) normalization:**
   $$
   \mathbf{z}_n = \log(\mathbf{a}_n + \epsilon \mathbf{1}_K) - \left(\frac{1}{K} \sum_{k=1}^{K} \log(a_{n,k} + \epsilon)\right) \mathbf{1}_K.
   $$

Under any purely multiplicative gain jump $\mathbf{a}_n \mapsto \gamma \mathbf{a}_n$ ($\gamma > 0$), both $\tilde{\mathbf{a}}_n$ and $\mathbf{z}_n$ are **strictly invariant** (up to $\epsilon \ll \min_k a_{n,k}$). Two subtle hardware residuals remain: (i) changing $g_n$ alters the post-AGC noise floor $\sigma_w / g_n$ and ADC quantization step relative to the signal, and (ii) LNA saturation compresses high-amplitude subcarriers nonlinearly. Therefore, scale normalization must always be paired with hardware metadata monitoring (flagging extreme RSSI/AGC excursions to $\mathcal{H}_\varnothing$).

**Time-window gating for irregular packet arrivals.** Wi-Fi CSI arrives asynchronously on received frames, not on an ideal uniform clock. Every sliding window is therefore defined in **wall/monotonic time** $\mathcal{W}_t = \{n : t - T_w < t_n \le t\}$ with two hard gates:
- Minimum sample count: $N_t = \lvert \mathcal{W}_t \rvert \ge N_{\min}$;
- Maximum gap bound: $\max_{n \in \mathcal{W}_t} \Delta t_n \le \Delta t_{\max}$.

If either gate fails, the window is not backfilled or interpolated; it transitions directly to $\mathcal{H}_\varnothing$ (`unavailable: insufficient_rate` or `unavailable: acquisition_gap`).

### 2.3 Four Transparent Baseline Detectors

#### Baseline B1: Normalized Subcarrier Moving-Variance Energy Detector

Across window $\mathcal{W}_t$ containing $N_t$ normalized vectors $\{\tilde{\mathbf{a}}_n\}_{n \in \mathcal{W}_t}$, compute the per-subcarrier sample mean $\bar{a}_{t,k} = \frac{1}{N_t}\sum_{n \in \mathcal{W}_t} \tilde{a}_{n,k}$ and sample variance $\hat{\sigma}^2_{t,k} = \frac{1}{N_t - 1}\sum_{n \in \mathcal{W}_t} (\tilde{a}_{n,k} - \bar{a}_{t,k})^2$ (computed numerically stably via Welford's online algorithm). Because subcarriers situated in static deep multipath fades have lower SNR and higher baseline variance $\hat{\sigma}^2_{0,k}$ than strong subcarriers, inverse-variance weighting yields a noise-whitened energy statistic:

$$
T_{\text{var}}(t) = \frac{1}{K} \sum_{k=1}^{K} \frac{\hat{\sigma}^2_{t,k}}{\hat{\sigma}^2_{0,k} + \delta_{\sigma}},
$$

where $\hat{\sigma}^2_{0,k}$ is estimated on the frozen Day-1 stationary baseline and $\delta_\sigma > 0$ prevents division blow-up on near-noiseless subcarriers. For robustness against isolated single-packet corruption (e.g., one corrupted preamble), a robust variant replaces $\hat{\sigma}_{t,k}$ with the Median Absolute Deviation $\hat{s}_{t,k} = 1.4826 \cdot \operatorname{median}_{n \in \mathcal{W}_t} \lvert \tilde{a}_{n,k} - \operatorname{median}(\tilde{a}_{\cdot,k}) \rvert$.

- **Statistical intuition:** Under idealized independent Gaussian noise across $K$ subcarriers and $N_t$ frames, $(N_t - 1) K \, T_{\text{var}}(t)$ scales approximately as $\chi^2_{K(N_t - 1)}$ with $\mathbb{E}_{\mathcal{H}_0}[T_{\text{var}}] \approx 1$. Under $\mathcal{H}_1$, dynamic multipath fluctuation adds variance across non-faded subcarriers, pushing $T_{\text{var}}(t) > 1$.
- **Strengths & failure modes:** $O(N_t K)$ cost ($O(K)$ incremental update), trivial to inspect per subcarrier. However, $T_{\text{var}}$ cannot distinguish *spatially coherent* physical motion across subcarriers from an *uncorrelated broadband noise-floor surge* (e.g., microwave oven or non-Wi-Fi ISM interference raising $\sigma_w^2$ uniformly across all $K$ subcarriers).

#### Baseline B2: Principal Component / Subspace Eigenvalue Ratio Detector

A moving physical object alters the path length of one or a few dominant reflected rays. Because indoor delay spreads $\sigma_\tau \in [20, 100]\text{ ns}$ yield channel coherence bandwidths $B_c \approx \frac{1}{5\sigma_\tau} \in [2, 10]\text{ MHz}$ spanning multiple adjacent 312.5 kHz (or 78.125 kHz in 802.11ax) OFDM subcarriers, **physical motion induces strongly correlated fluctuations across neighboring subcarriers**, concentrating signal energy into a low-rank subspace of dimension $r \ll K$. In contrast, receiver thermal noise perturbs subcarriers approximately independently across the full $K$-dimensional space.

To exploit this structural separation, construct the $K_{\text{eff}} \times N_t$ centered window matrix $\mathbf{X}_t$ (optionally band-averaging adjacent subcarriers into $K_{\text{eff}}$ groups so that the aspect ratio $c = K_{\text{eff}} / N_t \ll 1$), whiten by the regularized Day-1 baseline covariance $\mathbf{\Sigma}_0$ to remove static baseline correlation:

$$
\tilde{\mathbf{X}}_t = \left(\mathbf{\Sigma}_0 + \lambda_{\text{reg}} \mathbf{I}\right)^{-1/2} \mathbf{X}_t, \qquad \hat{\mathbf{\Sigma}}_t = \frac{1}{N_t - 1} \tilde{\mathbf{X}}_t \tilde{\mathbf{X}}_t^\top,
$$

and compute its ordered eigenvalues $\lambda_1 \ge \lambda_2 \ge \dots \ge \lambda_{K_{\text{eff}}} \ge 0$.

**Random Matrix Theory (Marchenko–Pastur & BBP Phase Transition).** Under $\mathcal{H}_0$, if $\tilde{\mathbf{X}}_t$ has i.i.d. standardized entries with variance $\sigma^2$ (allowing even an unknown residual noise-floor scale $\sigma^2 \neq 1$), the **Marchenko–Pastur theorem** (Marchenko & Pastur, 1967) proves that as $K_{\text{eff}}, N_t \to \infty$ with $K_{\text{eff}}/N_t \to c \in (0, 1)$, the empirical eigenvalue distribution concentrates strictly on the bulk interval:

$$
\left[\lambda_-,\, \lambda_+\right] = \left[\sigma^2 (1 - \sqrt{c})^2,\; \sigma^2 (1 + \sqrt{c})^2\right].
$$

Under $\mathcal{H}_1$, coherent fixture motion introduces a low-rank "spike" covariance perturbation $\sigma^2(\mathbf{I} + \sum_{i=1}^r \theta_i \mathbf{u}_i \mathbf{u}_i^\top)$. By the **Baik–Ben Arous–Péché (BBP) phase transition** (Baik, Ben Arous & Péché, 2005), the leading sample eigenvalue $\lambda_1$ detaches cleanly above the noise bulk edge $\lambda_+$ if and only if the spike SNR exceeds the critical threshold $\theta_1 > \sqrt{c}$, converging to:

$$
\lambda_1 \xrightarrow{\text{a.s.}}
\begin{cases}
\sigma^2 (1 + \sqrt{c})^2, & \theta_1 \le \sqrt{c}, \\[4pt]
\sigma^2 (1 + \theta_1)\!\left(1 + \dfrac{c}{\theta_1}\right), & \theta_1 > \sqrt{c}.
\end{cases}
$$

Following eigenvalue-based spectrum sensing theory (Zeng & Liang, 2009), we form a **scale-free eigenvalue ratio statistic**—either the **Maximum-to-Mean Eigenvalue (MME)** ratio or the **Leading-$r$-Subspace Ratio**:

$$
T_{\text{MME}}(t) = \frac{\lambda_1(\hat{\mathbf{\Sigma}}_t)}{\frac{1}{K_{\text{eff}}} \operatorname{tr}(\hat{\mathbf{\Sigma}}_t)}, \qquad T_{\text{sub}, r}(t) = \frac{\sum_{i=1}^{r} \lambda_i(\hat{\mathbf{\Sigma}}_t)}{\sum_{i=r+1}^{K_{\text{eff}}} \lambda_i(\hat{\mathbf{\Sigma}}_t)}.
$$

- **Why this matters:** Both $T_{\text{MME}}$ and $T_{\text{sub},r}$ are **strictly invariant to uniform broadband noise-floor inflation** ($\hat{\mathbf{\Sigma}}_t \mapsto \alpha \hat{\mathbf{\Sigma}}_t$), directly curing Baseline B1's vulnerability to isotropic ISM noise surges! Under $\mathcal{H}_0$, $T_{\text{MME}}(t) \approx (1 + \sqrt{c})^2$ regardless of $\sigma^2$.
- **Design rule from BBP theory:** Keeping $c = K_{\text{eff}} / N_t$ small (for example, grouping $K = 52$ subcarriers into $K_{\text{eff}} = 13$ contiguous sub-bands over $N_t = 100$ packets gives $c = 0.13$ and BBP threshold $\sqrt{c} \approx 0.36$) sharply lowers the minimum detectable motion SNR and keeps symmetric eigendecomposition trivial ($13 \times 13$ Jacobi eigensolver takes microseconds in Rust).

#### Baseline B3: Temporal Autocorrelation and Coherence-Time Drop Detectors

Physical motion differs from receiver noise not only in *inter-subcarrier* correlation (B2) but also in *temporal* correlation structure. Two complementary autocorrelation statistics illuminate opposite sides of the Doppler physics—and distinguishing them prevents a classic implementation mistake:

1. **Mean-Centered Lag-$\tau$ Temporal Autocorrelation (WiDetect Statistical EM Principle; Zhang et al., 2019).**
   Let $G_k(n) = \tilde{a}_{n,k}^2$ be the normalized CSI power on subcarrier $k$, and let $\tilde{G}_k(n) = G_k(n) - \bar{G}_{t,k}$ be its mean-centered fluctuation inside $\mathcal{W}_t$. For a short physical lag $\tau_1$ (e.g., $\tau_1 \in [10, 30]\text{ ms}$, strictly shorter than the channel coherence time $T_c \sim \lambda / (2v)$ of the moving fixture), compute the sample autocorrelation on subcarrier $k$:

   $$
   \hat{\rho}_k(t; \tau_1) = \frac{\frac{1}{\lvert \mathcal{P}(\tau_1) \rvert} \sum_{(n,m) \in \mathcal{P}(\tau_1)} \tilde{G}_k(n) \tilde{G}_k(m)}{\frac{1}{N_t} \sum_{n \in \mathcal{W}_t} \tilde{G}_k(n)^2 + \epsilon},
   $$

   where $\mathcal{P}(\tau_1)$ pairs packets separated by time lag $\approx \tau_1$, and combine across subcarriers (weighted by subcarrier variance as in Zhang et al., 2019):

   $$
   T_{\text{ACF}}(t; \tau_1) = \frac{\sum_{k=1}^{K} \hat{\sigma}^2_{G,k}(t)\, \hat{\rho}_k(t; \tau_1)}{\sum_{k=1}^{K} \hat{\sigma}^2_{G,k}(t) + \epsilon}.
   $$

   **Key sign behavior:** Under $\mathcal{H}_0$, after subtracting the static mean $\bar{G}_{t,k}$, the residual $\tilde{G}_k(n)$ is temporally white thermal noise, so **$\mathbb{E}_{\mathcal{H}_0}[T_{\text{ACF}}(t; \tau_1)] \approx 0$** (even if the noise variance doubles!). Under $\mathcal{H}_1$, physical scatterer motion produces a smooth dynamic waveform whose correlation time $T_c \propto \lambda / v$ spans multiple packets (e.g., at $5.2\text{ GHz}$, $\lambda \approx 5.77\text{ cm}$; a fixture moving at $v = 0.3\text{ m/s}$ has $T_c \sim 96\text{ ms}$, spanning $\sim 10$ packets at 100 Hz). Consequently, under $\mathcal{H}_1$, **$T_{\text{ACF}}(t; \tau_1)$ jumps sharply positive** toward $\frac{\text{SNR}_{\text{dyn}}}{1 + \text{SNR}_{\text{dyn}}} \cdot \rho_{\text{EM}}(\tau_1)$, where $\rho_{\text{EM}}(\tau)$ is the theoretical electromagnetic autocorrelation kernel (Zhang et al., 2019).

2. **Cross-Subcarrier Profile Coherence-Time Drop ($1 - \gamma(t; \Delta t)$).**
   Conversely, comparing the *full* normalized frequency-selectivity profile $\tilde{\mathbf{a}}(t)$ against an earlier profile $\tilde{\mathbf{a}}(t - \Delta t)$ at a longer lag $\Delta t \in [0.1, 0.5]\text{ s}$ via Pearson correlation across subcarriers $k = 1, \dots, K$:

   $$
   \gamma(t; \Delta t) = \frac{\left\langle \tilde{\mathbf{a}}(t) - \bar{a}_t \mathbf{1},\; \tilde{\mathbf{a}}(t - \Delta t) - \bar{a}_{t-\Delta t} \mathbf{1} \right\rangle}{\left\lVert \tilde{\mathbf{a}}(t) - \bar{a}_t \mathbf{1} \right\rVert_2 \, \left\lVert \tilde{\mathbf{a}}(t - \Delta t) - \bar{a}_{t-\Delta t} \mathbf{1} \right\rVert_2}, \qquad T_{\text{drop}}(t; \Delta t) = 1 - \gamma(t; \Delta t).
   $$

   Under $\mathcal{H}_0$, the room's static frequency-selective fingerprint persists across $\Delta t$, so $\gamma(t; \Delta t) \approx 1$ and $T_{\text{drop}} \approx 0$. Under $\mathcal{H}_1$, Doppler spread $B_d \sim 2v/\lambda$ causes the multipath phase sum across subcarriers to decorrelate over $\Delta t \gtrsim T_c$, driving $T_{\text{drop}}(t; \Delta t)$ upward.

Evaluating both $T_{\text{ACF}}(\tau_1)$ and $T_{\text{drop}}(\Delta t)$ directly links detection to physical Doppler spread while revealing whether an alarm came from smooth physical motion ($T_{\text{ACF}} \uparrow$ and $T_{\text{drop}} \uparrow$) versus impulsive noise ($T_{\text{ACF}} \approx 0$, $T_{\text{var}} \uparrow$).

#### Baseline B4: Sequential Change-Point Detection (CUSUM & Windowed GLRT) with Adaptive OS-CFAR

Frame-by-frame thresholding treats each window in isolation, forcing an unfavorable trade-off: a low threshold triggers frequent false alarms from transient noise spikes, while a high threshold misses gentle or slow fixture motion. **Sequential change-point detection** accumulates evidence coherently over time to minimize detection delay for a prescribed false-alarm rate (Page, 1954; Basseville & Nikiforov, 1993).

**1. Page's CUSUM Recursion.** Let $\{x_m\}_{m \ge 1}$ denote a sequence of non-overlapping (or weakly overlapping) mini-window summary statistics (e.g., $\log T_{\text{var}}$, $T_{\text{MME}}$, or $T_{\text{ACF}}$) with calibrated null distribution $f_0$ and minimum target post-change distribution $f_1$. Page's Cumulative Sum (CUSUM) statistic updates recursively:

$$
S_m = \max\!\left(0,\; S_{m-1} + \ell(x_m) - \kappa\right), \qquad S_0 = 0,
$$

where $\ell(x_m) = \log \frac{f_1(x_m)}{f_0(x_m)}$ is the log-likelihood ratio (or, for a standardized Gaussian mean-shift approximation $z_m = (x_m - \mu_0)/\sigma_0$ targeting minimum shift $\delta_{\min} > 0$, simply $\ell(z_m) - \kappa = z_m - \delta_{\min}/2$), and the alarm stopping time is:

$$
\tau_{\text{CUSUM}} = \inf\{m \ge 1 : S_m \ge h\}.
$$

**Minimax Optimality & ARL Trade-Off.** Under i.i.d. pre- and post-change observations, Lorden (1971) proved asymptotic minimax optimality of CUSUM and Moustakides (1986) established exact non-asymptotic minimax optimality: among all stopping rules satisfying an Average Run Length under $\mathcal{H}_0$ of $\text{ARL}_0 = \mathbb{E}_\infty[\tau] \ge \gamma$ (which governs the steady-state false-alarm rate $\text{FAR} \approx 1 / (\text{ARL}_0 \cdot \Delta t_{\text{step}})$), CUSUM minimizes the worst-case detection delay:

$$
\bar{\tau}^*(\tau) = \sup_{\nu \ge 1} \operatorname{ess\,sup}\, \mathbb{E}_\nu\!\left[(\tau - \nu + 1)^+ \mid x_1, \dots, x_{\nu - 1}\right].
$$

Asymptotically for large threshold $h$ (Basseville & Nikiforov, 1993):

$$
\text{ARL}_0 \;\sim\; C_0\, e^{\,h}, \qquad \text{ARL}_1 \;\approx\; \frac{h}{D_{\text{KL}}(f_1 \,\|\, f_0)},
$$

showing why sequential accumulation is so powerful: increasing $h$ linearly increases detection delay only linearly while suppressing the false-alarm rate **exponentially**.

**2. Bounded Windowed GLRT for Unknown Motion Magnitude.** Because a mechanical fixture can move slowly or rapidly (composite $\mathcal{H}_1$ with unknown post-change parameter $\theta_1 \in \Theta_1$), fixing a single $\delta_{\min}$ in CUSUM loses efficiency when the true shift differs markedly from $\delta_{\min}$. The **Windowed Generalized Likelihood Ratio Test (GLRT)** (Basseville & Nikiforov, 1993) maximizes jointly over the unknown change-point $k$ within a bounded lookback horizon $M_{\max}$ and the unknown post-change parameter $\theta_1$:

$$
G_m = \max_{m - M_{\max} \le k \le m - M_{\min}} \; \sup_{\theta_1 \in \Theta_1} \sum_{i = k + 1}^{m} \log \frac{f_{\theta_1}(x_i)}{f_0(x_i)}.
$$

For a Gaussian mean-shift model with standardized stream $z_i$ and unknown positive shift $\delta > 0$, the inner supremum has a closed-form solution requiring zero numerical optimization:

$$
G_m = \max_{M_{\min} \le L \le M_{\max}} \frac{1}{2L} \left(\left[\sum_{i = m - L + 1}^{m} z_i\right]_+\right)^2, \qquad [u]_+ = \max(0, u),
$$

which runs in $O(M_{\max})$ operations per step using a ring buffer of prefix sums.

**3. Adaptive OS-CFAR Thresholding and the Slow-Drift Absorption Hazard.** Indoor RF noise floors drift slowly with ambient Wi-Fi load, temperature, and receiver thermal settling. In radar detection, **Cell-Averaging CFAR (CA-CFAR)** (Finn & Johnson, 1968) maintains a constant false-alarm probability by normalizing the cell-under-test (CUT) against trailing/leading reference cells separated by **guard cells** (which prevent target energy from leaking into its own background estimate).

However, CA-CFAR suffers from **clutter-edge masking**: a single burst of interference or a recent motion event inside the reference window inflates the sample mean and suppresses subsequent detections. **Order-Statistic CFAR (OS-CFAR)** (Rohling, 1983) replaces the reference mean with the $q$-th order statistic $x_{(q)}$ of $N_{\text{ref}}$ trailing reference blocks (e.g., $q \approx \lfloor 0.75 N_{\text{ref}} \rfloor$):

$$
h_{\text{OS-CFAR}}(m) = \alpha_{\text{OS}} \cdot x_{(q)}\!\left(\mathcal{R}_m\right), \qquad \mathcal{R}_m = \{x_{m - N_{\text{guard}} - N_{\text{ref}}}, \dots, x_{m - N_{\text{guard}} - 1}\},
$$

which tolerates up to $N_{\text{ref}} - q$ contaminated reference cells without inflating the threshold.

**Critical Guard Against Slow-Drift Absorption.** Any adaptive threshold introduces a dangerous failure mode: if a fixture moves continuously (or very slowly) for longer than $N_{\text{guard}}$, its elevated energy enters $\mathcal{R}_m$, raising $h_{\text{OS-CFAR}}(m)$ until the detector silently absorbs the motion as the "new normal" and drops back to `no change detected`. SeeFi prevents slow-drift absorption via **gated and bounded adaptation**:

1. **Freeze-on-alarm:** Pause reference buffer $\mathcal{R}_m$ updates whenever $S_m > h_{\text{freeze}}$ (alarm or pre-alarm suspicion state).
2. **Envelope clamping:** Constrain adapted background scale $(\hat{\mu}_0(m), \hat{\sigma}_0(m))$ strictly inside the frozen Day-1 qualification envelope $\Omega_{\text{qual}} = [\mu_{\text{cal}} \pm \Delta_\mu] \times [\sigma_{\text{cal}} / r_\sigma,\, r_\sigma \sigma_{\text{cal}}]$. If the quiet background drifts outside $\Omega_{\text{qual}}$, **do not adapt across the boundary—transition to $\mathcal{H}_\varnothing$ (`unavailable: baseline_drift`)** and require explicit recalibration.

### 2.4 Summary Comparison of Transparent Baselines

| Detector | Core Statistic | Compute / Window | Multiplicative AGC Invariant? | Broadband White-Noise Surge Robust? | Slow-Drift Sensitivity | Primary Role in Issue #1 |
| :--- | :--- | :--- | :---: | :---: | :---: | :--- |
| **B1: Norm. Variance** | Whitened subcarrier variance $T_{\text{var}}$ | $O(N_t K)$ | Yes (via $\tilde{\mathbf{a}}_n$ / $\mathbf{z}_n$) | **No** (fires on $\sigma_w^2 \uparrow$) | Moderate (via $T_w$) | Simplest interpretable floor |
| **B2: Eigenvalue Ratio** | MME / leading-$r$ ratio $T_{\text{MME}}$ | $O(N_t K_{\text{eff}}^2 + K_{\text{eff}}^3)$ | Yes | **Yes** (scale-free RMT bulk) | Moderate | Separates coherent motion from thermal noise |
| **B3a: Lag-1 ACF** | Mean-centered power ACF $T_{\text{ACF}}(\tau_1)$ | $O(N_t K)$ | Yes | **Yes** (white noise $\to 0$) | Low (short lag $\tau_1$) | Physics-grounded Doppler continuity test |
| **B3b: Profile Drop** | Cross-subcarrier $1 - \gamma(t; \Delta t)$ | $O(K)$ | Yes | Moderate (SNR-dependent) | Sensitive if $\Delta t$ large | Direct coherence-time drop indicator |
| **B4: CUSUM / GLRT + OS-CFAR** | Sequential LLR accumulation over B1–B3 | $O(M_{\max} + N_{\text{ref}}\log N_{\text{ref}})$ | Inherited | Inherited + spike-resistant | Controlled by gated freeze + clamp | Optimal FAR vs. delay decision layer |

---

## 3. Domain Shift, Data Leakage, and Why Published ML Wi-Fi Sensing Benchmarks Mislead

A large body of academic literature reports >95%–99% classification accuracy or visually striking pose reconstructions from commodity Wi-Fi CSI (Ma, Zhou & Wang, 2019; Yang et al., 2023a). Treating those headline numbers as transferable engineering benchmarks for a local tool like SeeFi is a severe methodological error. Three distinct mechanisms explain why published ML numbers systematically overstate real-world generalization.

### 3.1 Quantitative Analysis of Temporal Leakage

Suppose CSI is recorded continuously at $f_s = 100\text{ Hz}$ ($\Delta t = 10\text{ ms}$) across a scripted session, and frames (or overlapping sliding windows) are partitioned randomly into 80% training and 20% testing (`random split`).

For any held-out test frame at discrete index $n$, the integer step distance $D = \min_{m \in \mathcal{D}_{\text{train}}} \lvert n - m \rvert \in \{1, 2, \dots\}$ to the nearest training frame on either side satisfies $\mathbb{P}(D \ge k) = (1 - p_{\text{train}})^{2(k-1)}$. Summing the tail probabilities yields the exact expected temporal separation on the 100 Hz grid:

$$
\mathbb{E}\!\left[\min_{m \in \mathcal{D}_{\text{train}}} \lvert t_n - t_m \rvert\right] = \frac{1}{f_s} \sum_{k=1}^{\infty} (1 - p_{\text{train}})^{2(k-1)} = \frac{1}{p_{\text{train}}(2 - p_{\text{train}}) f_s} \approx 10.4\text{ ms},
$$

and with probability $1 - (1 - p_{\text{train}})^2 = 96\%$, the nearest training neighbor is **literally one packet ($10\text{ ms}$) away**. Compare $10.4\text{ ms}$ against the physical channel coherence time $T_c \sim \lambda / (2v)$: for a slow indoor motion ($v = 0.2\text{--}1.0\text{ m/s}$ at 5.2 GHz, $\lambda = 5.77\text{ cm}$), $T_c \in [29, 144]\text{ ms}$—and for static segments, $T_c \to \infty$. Thus, **under a random frame split, every test frame sits inside the exact electromagnetic coherence interval of its training neighbors**. When studies additionally slice recordings with 50%–90% overlapping sliding windows before splitting, training and test examples literally share identical CSI packets.

Under such leakage, a high-capacity neural network does not need to learn motion physics; it achieves near-perfect accuracy by memorizing the quasi-static multipath fingerprint $\mathbf{h}^{(s)}(\mathcal{E})$, the subject's static body-scattering signature, and slowly varying session noise.

**Verified empirical evidence from peer-reviewed benchmarks and critiques:**

- **Data Leakage Audit (Varga, 2024, *Sensors*):** Systematically audited CNN-based Wi-Fi CSI human action recognition models that claimed ~99% accuracy under randomized chunk/sample splitting. Re-evaluating the exact same architectures under strict **subject-disjoint partitioning** exposed a severe accuracy collapse, demonstrating that the models had exploited leaked identity and session signatures rather than universal motion features.
- **MM-Fi Cross-Domain Benchmark (Yang et al., 2023b; NeurIPS 2023):** MM-Fi evaluates synchronized Wi-Fi CSI across 40 subjects and 4 environments under three explicit split regimes: **S1 (Random Split)**, **S2 (Cross-Subject)**, and **S3 (Cross-Environment)**. In MM-Fi's single-modality Wi-Fi 3D pose estimation benchmark (Table 3, mean $\pm$ std in millimeters):

  | Evaluation Split | Protocol 1 MPJPE (mm) | Protocol 1 PA-MPJPE (mm) | Protocol 3 MPJPE (mm) | Protocol 3 PA-MPJPE (mm) |
  | :--- | :---: | :---: | :---: | :---: |
  | **S1** (Random frames) | $186.9 \pm 0.1$ | $120.7 \pm 0.9$ | $197.1 \pm 0.6$ | $121.2 \pm 0.5$ |
  | **S2** (Cross-subject) | $222.3 \pm 0.8$ | $125.4 \pm 2.3$ | $231.1 \pm 0.4$ | $124.0 \pm 0.5$ |
  | **S3** (Cross-environment) | $367.8 \pm 0.9$ | $121.0 \pm 2.2$ | $369.5 \pm 0.3$ | $116.0 \pm 1.8$ |

  Look closely at the divergence between **MPJPE** and **PA-MPJPE** (Procrustes-aligned MPJPE, which removes global translation, rotation, and scale): moving from random frames (S1) to an unseen room (S3) causes absolute 3D localization error (MPJPE) to **nearly double** ($186.9 \to 367.8\text{ mm}$), while PA-MPJPE stays flat around $116\text{--}121\text{ mm}$. This quantitatively corroborates the warning in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md): when physical CSI generalization breaks in a new room, a deep decoder's learned anatomical prior can still draw a plausible-looking skeleton even though global physical grounding has collapsed.
- **DensePose From WiFi (Geng, Huang & De la Torre, 2023; Geng, 2022):** Under the **Same Layout** evaluation (Table 1), Wi-Fi bounding-box detection achieved **AP = 43.5**, **AP@50 = 87.2**, and **AP@75 = 44.6**. When evaluated under the **Different Layout** protocol (trained on 15 layouts, tested on 1 unseen layout; Table 7), the final Wi-Fi model dropped sharply to **AP = 27.3**, **AP@50 = 51.8**, and **AP@75 = 24.2**—a **35.4 percentage-point collapse in AP@50** and a **37.2% relative drop in overall AP** (with DensePose surface metric $\text{dpAP}\cdot\text{GPS}$ at 25.4 in Table 8).
- **Broader Cross-Domain & Reproducibility Literature:** Cross-site degradation motivated explicit domain-adaptation and physics-feature systems such as **CrossSense** (Zhang et al., MobiCom 2018), **Widar3.0** (Zheng et al., MobiSys 2019, extracting environment-invariant Body-coordinate Velocity Profiles), **SHARP** (Meneghello et al., IEEE TMC 2022), **SenseFi** (Yang et al., *Patterns* 2023), systematic Wi-Fi 6 CSI limitation studies (**Cominelli, Gringoli & Restuccia**, IEEE PerCom 2023), and the reproducibility survey by **Guarino et al.** (*Computer Communications*, 2026), which highlights how inconsistent preprocessing, hidden environment variables, and leaky splits undermine replicability across public CSI datasets.

### 3.2 Physics of Environmental and Layout Shift

Why does moving a single metallic office chair or nudging an antenna collapse a Wi-Fi sensing model? Because the carrier wavelength is centimeter-scale:

- At $2.44\text{ GHz}$: $\lambda \approx 12.29\text{ cm}$, so $\lambda/4 \approx 3.07\text{ cm}$ and $\lambda/2 \approx 6.14\text{ cm}$.
- At $5.20\text{ GHz}$: $\lambda \approx 5.77\text{ cm}$, so $\lambda/4 \approx 1.44\text{ cm}$ and $\lambda/2 \approx 2.88\text{ cm}$.

Displacing a reflecting surface by just $\Delta d = \lambda/4$ ($\approx 1.4\text{ cm}$ at 5.2 GHz) changes the round-trip reflection path length by $\lambda/2$, rotating that path's complex phasor by $\pi$ radians and flipping constructive interference into destructive cancellation! Consequently:

1. The static multipath vector $\mathbf{h}^{(s)}(\mathcal{E})$ moves to an unrelated point $\mathbf{h}^{(s)}(\mathcal{E}') \in \mathbb{C}^K$.
2. Because the received amplitude responds to the projection of the dynamic perturbation $\mathbf{h}^{(d)}_n$ onto the static vector $\mathbf{h}^{(s)}$ ($\Delta \lvert \mathbf{h} \rvert \approx \operatorname{Re}\!\left[\mathbf{h}^{(d)}_n e^{-j\angle \mathbf{h}^{(s)}}\right]$ for $\lvert \mathbf{h}^{(d)} \rvert \ll \lvert \mathbf{h}^{(s)} \rvert$), rotating $\angle \mathbf{h}^{(s)}$ **rotates the entire spatial Fresnel sensitivity map** (Wang et al., 2016; Zhang et al., 2018). A location that produced a strong amplitude swing yesterday can become a blind spot today, and vice versa.
3. Diurnal temperature and humidity changes alter drywall/wood dielectric constants and crystal oscillator drift; replacing or updating a NIC/driver changes subcarrier indexing, baseband filter roll-off, and AGC step calibration.

### 3.3 Confounder and Negative-Control Taxonomy

Every qualified Issue #1 bench setup must explicitly test—and report behavior under—four distinct classes of confounders (extending the negative controls enumerated in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md)):

| Confounder Class | Concrete Lab Examples | Physical / Signal Mechanism | Impact on Naive Detectors | Required Negative Control & Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **1. Periodic Mechanical** | Oscillating/rotating desk or ceiling fan, HVAC blower, vibrating compressor | Rotating blades generate narrowband periodic micro-Doppler harmonics at blade-pass frequency $f_{\text{bp}} = N_{\text{blades}} f_{\text{rot}}$ (e.g., 3 blades at 1200 RPM $\Rightarrow 60\text{ Hz}$, which aliases if $f_s < 120\text{ Hz}$) | Continuous high variance (B1), rank-1 spike (B2), elevated ACF (B3) $\Rightarrow$ persistent false alarm | Run fan-on negative control at multiple speeds; log FAR impact; do **not** claim quiet immunity—either mark fan-coupled zone `Unqualified` or test narrowband spectral-line diagnostics transparently |
| **2. Network-Layer** | Bulk Wi-Fi file transfer, co-channel congestion, packet-loss bursts, MCS / bandwidth / spatial-stream changes, AP beacon or DFS switches | Irregular $\Delta t_n$ distorts lag-$\tau$ ACF and window statistics; MCS/stream changes alter sounding preamble format or effective SNR; contention gaps mimic sudden transitions | Spurious lag-correlation drops, variance spikes at gap edges, missing detections during congestion | Inject controlled traffic bursts & synthetic packet drops; enforce strict $N_{\min}$, $\Delta t_{\max}$, and MCS/bandwidth consistency gates $\to \mathcal{H}_\varnothing$ |
| **3. Hardware / RF Front-End** | Cold-boot thermal warm-up (first 10–30 min), discrete AGC step switching triggered by adjacent Wi-Fi STAs, TX power control drift | Multiplicative scaling $g_n \to \gamma g_n$, quantization noise-floor shifts, gradual LNA gain/phase drift | Raw energy bursts on every AGC step; slow threshold erosion or baseline drift | Log warm-up curve before Day-1 freeze; apply $\ell_2$/log-centered normalization (Section 2.2); gate extreme RSSI/AGC toggle rates $\to \mathcal{H}_\varnothing$; clamp adaptive baselines |
| **4. Spatial Spillover (Out-of-Zone Multipath)** | Person walking in adjacent hallway, door opening in next room, motion outside designated test zone $\mathcal{Z}$ | Single-link CSI integrates *all* scattered rays over the 3D propagation volume without range/angle gating; a bounced or wall-attenuated ray perturbed outside $\mathcal{Z}$ modulates $\mathbf{h}_n$ | False alarms indistinguishable from weak in-zone fixture motion; **severe bystander privacy violation** | Execute mandatory out-of-zone spillover sweep (see SRR gate below); **mark room `Unqualified`** if spillover cannot be bounded below FAR budget |

**Quantitative Spatial Spillover Gate (Spillover Rejection Ratio).** To operationalize the spatial boundary rule from [research.md](../research.md) (*"if it can influence results in a way we cannot bound, mark the setup unqualified"*), Issue #1 defines an empirical **Spillover Rejection Ratio (SRR)** on the calibrated primary test statistic $T$ (with quiet baseline median $\mu_0$):

$$
\text{SRR}_{\text{dB}} = 10 \log_{10} \!\left(\frac{\operatorname{median}\!\left(T \mid \text{in-zone fixture motion, min target speed}\right) - \mu_0}{\max\!\left(\operatorname{p95}\!\left(T \mid \text{out-of-zone spillover control}\right) - \mu_0,\; \epsilon\right)}\right).
$$

Qualification requires **both**:
1. The out-of-zone spillover control produces false alarms within the frozen FAR budget under the *frozen* detector threshold $h^*$, **and**
2. $\text{SRR}_{\text{dB}} \ge \text{SRR}_{\min}$ (a pre-registered separation margin—e.g., $\ge 6\text{ dB}$—ensuring the operating threshold does not sit precariously on the knife-edge of hallway leakage).

If a test room fails either condition (for instance, TX/RX geometry couples strongly through a thin doorway or drywall partition into a public corridor), SeeFi **must refuse to qualify the link** rather than tune away the negative control.

---

## 4. Rigorous Experimental Protocol and Evaluation Metrics (Issue #1 Blueprint)

### 4.1 Controlled Non-Human Mechanical Fixture Specification

Consistent with [research.md](../research.md) and [how-wifi-sensing-works.md](../how-wifi-sensing-works.md), Phase-1 CSI motion validation MUST use a **controlled mechanical fixture**, not human subjects:

- **Privacy decoupling:** Eliminates human subject data, biometric/gait/respiration side channels, and bystander consent ambiguity during core physics validation.
- **Physical repeatability:** A human walking "at normal speed" varies in stride, torso angle, RCS, and start latency across days. A stepper-driven linear rail, rotary arm, or motorized conductive reflector (e.g., aluminum-foil-backed planar target or corner reflector of known dimensions relative to $\lambda$) provides:
  - reproducible effective Radar Cross Section (RCS);
  - programmable, logged velocity profiles $v \in \{0.05, 0.15, 0.40, 0.80\}\text{ m/s}$ spanning slow-to-brisk Doppler regimes ($f_d = 2v/\lambda \approx 1.7\text{--}27.8\text{ Hz}$ at 5.2 GHz);
  - deterministic duty cycles (e.g., 5 s active / 25 s still, randomized jittered inter-event intervals to defeat periodic overfitting);
  - **sub-millisecond ground-truth timestamping** via host-controlled actuator trigger logged on the same monotonic clock as the CSI receiver, enabling exact measurement of detection delay $d_j = t_{\text{alarm}}^{(j)} - t_{\text{start}}^{(j)}$.
- **Systematic blind-spot sweeps:** Placing the rail at multiple radial positions and orientations (specifically testing both *radial* motion crossing Fresnel zones and *tangential* motion parallel to a Fresnel boundary) forces Miss Rate reporting to expose physical geometry limits rather than cherry-picking a sweet spot.

### 4.2 Whole-Session and Multi-Day Split Discipline

To make temporal and layout leakage impossible by construction, Issue #1 enforces a strict multi-day protocol:

```mermaid
flowchart TD
    D0["Day 0: Bench Characterization (Warm-up, Packet Rate, AGC Histogram)"] --> D1["Day 1: Calibration & Negative Controls (Empty, Still Fixture, Motion Sweeps, Confounders)"]
    D1 --> FRZ["Freeze Detector Parameters, Threshold h*, and Qualification Envelope (Signed Manifest Hash)"]
    FRZ --> D2["Day 2+: Blind Replication (No Retuning) + Deliberate Shift Perturbation Test"]
    D2 --> GATE{"Link Health & Distribution-Shift Gate (Rate, Gaps, AGC, Mahalanobis / KS / MMD)"}
    GATE -- "Gate Failed" --> UNQ["Output: unavailable (with explicit reason code)"]
    GATE -- "Gate Passed" --> DET["Frozen Baselines B1-B3 -> Sequential CUSUM / OS-CFAR + Hysteresis"]
    DET --> OUT["Output: change detected / no change detected"]
    OUT --> REC["Aggregate-Only Signed Experiment Receipt (FAR/hr, FNR, Delay, Abstention + Exact CIs)"]
    UNQ --> REC
```

**Mandatory Split Rules:**
1. **Whole-session isolation:** Training/calibration and evaluation NEVER share packets, windows, or minutes from the same continuous recording session.
2. **Multi-day freeze:** All preprocessing constants ($\hat{\sigma}_{0,k}$, $\mathbf{\Sigma}_0$), threshold $h^*$, hysteresis parameters, and drift-gate bounds $\Omega_{\text{qual}}$ are frozen at the end of Day 1 into a version-controlled, SHA-256-hashed calibration manifest. Day 2+ sessions are evaluated **strictly blind with zero retuning**.
3. **Deliberate invalidation test (positive test of the abstention gate):** On Day 2+, deliberately perturb the room (e.g., move a nearby chair by 10 cm or rotate a receiver antenna by $15^\circ$) and verify that the qualification drift monitor transitions the link to `unavailable: baseline_drift` instead of silently degrading FAR/FNR.
4. **Stratified reporting:** Never pool different motion speeds, blind-spot geometries, or negative-control types into a single undifferentiated "accuracy" number.

### 4.3 Canonical Metric Suite and Exact Statistical Confidence Intervals

#### Event-Level vs. Frame-Level Scoring

Continuous motion detectors evaluated at 10–100 Hz suffer from severe distortion under frame-level metrics:
- Under realistic quiet duty cycles (e.g., 95% $\mathcal{H}_0$, 5% $\mathcal{H}_1$), an all-negative detector gets 95% frame accuracy.
- A single noisy boundary crossing that chatters across threshold $h$ for 200 ms could be arbitrarily counted as 1 false alarm or 20 false alarms depending on frame rate.

Issue #1 therefore uses **event-level scoring** governed by explicit, frozen state-machine parameters:
- **Hysteresis:** Alarm activates when sequential score crosses $h_{\text{on}}$ and clears only when score stays below $h_{\text{off}} < h_{\text{on}}$ for clear-dwell duration $T_{\text{clear}}$.
- **Minimum dwell / debounce:** Optional minimum excursion duration $T_{\text{dwell}}$ (counted inside detection latency!).
- **Refractory merge window $T_{\text{refrac}}$:** Two alarm pulses separated by $< T_{\text{refrac}}$ during $\mathcal{H}_0$ are merged into a single false-alarm event, and refractory dead-time is deducted from qualified $\mathcal{H}_0$ exposure $T_0$.
- **Hit criterion:** A ground-truth fixture actuation $[t_{\text{start}}^{(j)}, t_{\text{stop}}^{(j)}]$ is scored as a **True Positive (Hit)** if and only if the detector was in `no change detected` immediately prior to $t_{\text{start}}^{(j)}$ (preventing credit from a pre-existing stuck false alarm!) and enters `change detected` within $[t_{\text{start}}^{(j)},\, \min(t_{\text{stop}}^{(j)}, t_{\text{start}}^{(j)} + \Delta_{\max})]$.

#### Metric 1: False Alarms per Hour ($\text{FAR/hr}$) with Exact Garwood Poisson Confidence Intervals

Modeling independent false-alarm events during qualified stationary exposure $T_0$ (in hours, excluding $\mathcal{H}_\varnothing$ intervals and post-alarm refractory dead-time) as a homogeneous Poisson process with rate $\lambda_{\text{FA}}$, let $k_{\text{FA}}$ be the observed count of false-alarm events. The point estimate and **exact two-sided $(1-\alpha)$ Poisson confidence interval** (Garwood, 1936) are:

$$
\widehat{\text{FAR}} = \frac{k_{\text{FA}}}{T_0}, \qquad \text{CI}_{1-\alpha}(\lambda_{\text{FA}}) = \left[\frac{\chi^2_{2 k_{\text{FA}},\, \alpha/2}}{2 T_0},\; \frac{\chi^2_{2(k_{\text{FA}} + 1),\, 1 - \alpha/2}}{2 T_0}\right],
$$

where $\chi^2_{\nu, q}$ is the $q$-th quantile of the chi-squared distribution with $\nu$ degrees of freedom (with lower bound $0$ when $k_{\text{FA}} = 0$).

**Statistical Power Reality Check (Zero-Alarm Exposure Requirement):** When $k_{\text{FA}} = 0$ over $T_0$ hours, the exact two-sided 95% upper confidence bound is $\frac{\chi^2_{2, 0.975}}{2 T_0} = \frac{-\ln(0.025)}{T_0} \approx \frac{3.689}{T_0}$ (and the exact one-sided 95% upper bound is $\frac{-\ln(0.05)}{T_0} \approx \frac{2.996}{T_0}$, the classical *Rule of Three*):

| Qualified $\mathcal{H}_0$ Exposure $T_0$ with $k_{\text{FA}} = 0$ | Exact One-Sided 95% Upper Bound ($\text{FA/hr}$) | Exact Two-Sided 95% CI ($\text{FA/hr}$) |
| :---: | :---: | :---: |
| 10 min ($0.167\text{ hr}$) | $\le 17.97$ | $[0.00,\, 22.13]$ |
| 1 hour | $\le 3.00$ | $[0.00,\, 3.69]$ |
| 6 hours | $\le 0.50$ | $[0.00,\, 0.61]$ |
| 30 hours | $\le 0.10$ | $[0.00,\, 0.12]$ |

This table exposes why a "10-minute bench recording with zero false alarms" proves *nothing* better than $\text{FAR} \lesssim 18/\text{hr}$—far too weak for real qualification.

#### Metric 2: Stratified Miss Rate ($\text{FNR}$) with Exact Clopper–Pearson Binomial Confidence Intervals

Across $M$ independent actuation trials within a given stratum (velocity $v$, zone coordinate, orientation), let $m_{\text{miss}}$ be the number of missed trials (excluding trials invalidated by $\mathcal{H}_\varnothing$, which are tallied separately under $R_\varnothing$). The point estimate and **exact two-sided $(1-\alpha)$ Clopper–Pearson confidence interval** (Clopper & Pearson, 1934) are:

$$
\widehat{\text{FNR}} = \frac{m_{\text{miss}}}{M}, \qquad \text{CI}_{1-\alpha}(\text{FNR}) = \left[B\!\left(\frac{\alpha}{2};\, m_{\text{miss}},\, M - m_{\text{miss}} + 1\right),\; B\!\left(1 - \frac{\alpha}{2};\, m_{\text{miss}} + 1,\, M - m_{\text{miss}}\right)\right],
$$

where $B(q; a, b)$ is the $q$-th quantile of the $\operatorname{Beta}(a, b)$ distribution (lower bound $0$ if $m_{\text{miss}} = 0$; upper bound $1$ if $m_{\text{miss}} = M$). Reporting FNR **stratified by speed and Fresnel geometry** prevents strong radial trials from masking blind-spot failures.

#### Metric 3: Detection Delay ($\tau_{\text{det}}$)

For each detected actuation trial $j \in \mathcal{D}_{\text{hit}}$, measure end-to-end latency from actuator motion onset to alarm emission:

$$
d_j = t_{\text{alarm}}^{(j)} - t_{\text{start}}^{(j)} \ge 0.
$$

Because sequential detection delays are typically right-skewed (especially near the sensitivity floor), report **median (p50)**, **95th percentile (p95)**, maximum observed delay, and empirical $\widehat{\text{ARL}}_1$ (in seconds and packets), accompanied by nonparametric order-statistic or block-bootstrap confidence intervals.

#### Metric 4: Abstention / Unknown Rate ($R_\varnothing$)

Define the fraction of total scheduled wall-clock evaluation time spent in $\mathcal{H}_\varnothing$:

$$
R_\varnothing = \frac{T_\varnothing}{T_{\text{total}}},
$$

decomposed by trigger cause ($R_\varnothing^{(\text{rate})}$, $R_\varnothing^{(\text{gap})}$, $R_\varnothing^{(\text{AGC})}$, $R_\varnothing^{(\text{drift})}$, $R_\varnothing^{(\text{reject-band})}$, $R_\varnothing^{(\text{disconnect})}$), along with the fraction of actuation trials that fell inside an $\mathcal{H}_\varnothing$ window.

**Mandatory Joint Reporting Rule:** Following selective classification theory (El-Yaniv & Wiener, 2010), $\text{FAR}$, $\text{FNR}$, and $\tau_{\text{det}}$ are **strictly non-interpretable without $R_\varnothing$**. A detector that abstains whenever SNR dips can trivially manufacture near-zero FAR and FNR at the expense of unusable coverage ($1 - R_\varnothing$). Every SeeFi evaluation receipt must display the complete risk–coverage tuple $(\widehat{\text{FAR}},\, \widehat{\text{FNR}},\, \tau_{\text{p50/p95}},\, R_\varnothing)$ side by side with exact confidence bounds.

### 4.4 Automated Distribution-Shift and Qualification Self-Checks

To ensure a qualified setup cannot silently degrade when furniture moves, a radio is bumped, or interference changes across days, SeeFi runs an automated background **Qualification Drift Monitor** over quiet (non-alarm) windows, comparing current observations against the frozen Day-1 calibration bundle:

1. **Regularized Mahalanobis Distance on Static CSI Shape (Detects Layout / Antenna Shift):**
   Given the Day-1 quiet mean normalized profile $\boldsymbol{\mu}_{\text{cal}} \in \mathbb{R}^{K_{\text{eff}}}$ and regularized covariance $\mathbf{\Sigma}_{\text{cal}} + \lambda_{\text{reg}} \mathbf{I}$, compute over each quiet check block of mean $\bar{\tilde{\mathbf{a}}}_b$:

   $$
   D_M^2(b) = \left(\bar{\tilde{\mathbf{a}}}_b - \boldsymbol{\mu}_{\text{cal}}\right)^\top \left(\mathbf{\Sigma}_{\text{cal}} + \lambda_{\text{reg}} \mathbf{I}\right)^{-1} \left(\bar{\tilde{\mathbf{a}}}_b - \boldsymbol{\mu}_{\text{cal}}\right).
   $$

   Moving a reflective object by $\ge \lambda/4$ shifts $\mathbf{h}^{(s)}$ across subcarriers, driving $D_M^2(b)$ sharply above its Day-1 calibration quantile $q_{1-\alpha_{\text{drift}}}(D_M^2)$ and triggering `unavailable: baseline_drift`.

2. **Two-Sample Kolmogorov–Smirnov (KS) Test on Quiet Detector Scores (Detects Noise-Regime Shift):**
   Compare the empirical CDF $\hat{F}_{\text{curr}}(u)$ of $n_b$ recent quiet-block detector scores against the frozen Day-1 quiet CDF $F_{\text{cal}}(u)$:

   $$
   D_{\text{KS}} = \sup_{u \in \mathbb{R}} \left\lvert \hat{F}_{\text{curr}}(u) - F_{\text{cal}}(u) \right\rvert.
   $$

   Captures tail thickening, intermittent interference, or noise-floor shifts even when the mean CSI profile $\bar{\tilde{\mathbf{a}}}_b$ appears unchanged.

3. **Unbiased Kernel Maximum Mean Discrepancy ($\widehat{\text{MMD}}_u^2$; Gretton et al., 2012) (Multivariate Nonparametric Shift):**
   Over calibration sample $X = \{\mathbf{u}_1, \dots, \mathbf{u}_m\}$ and current quiet block $Y = \{\mathbf{v}_1, \dots, \mathbf{v}_n\}$ (thinned to temporally separated snapshots or block summaries) with positive-definite RBF kernel $k(\mathbf{u}, \mathbf{v}) = \exp\!\left(-\lVert \mathbf{u} - \mathbf{v} \rVert_2^2 / (2\sigma_k^2)\right)$:

   $$
   \widehat{\text{MMD}}_u^2(X, Y) = \frac{1}{m(m-1)} \sum_{i \neq j} k(\mathbf{u}_i, \mathbf{u}_j) + \frac{1}{n(n-1)} \sum_{i \neq j} k(\mathbf{v}_i, \mathbf{v}_j) - \frac{2}{mn} \sum_{i=1}^{m} \sum_{j=1}^{n} k(\mathbf{u}_i, \mathbf{v}_j),
   $$

   calibrated via block-permutation $p$-values (preserving local autocorrelation structure). Unlike mean-only checks, MMD detects higher-order covariance rotations and multimodal interference splits.

4. **Deterministic Link-Integrity Gates:**
   - Monotonic timestamp check ($t_n > t_{n-1}$);
   - Minimum packet rate $\hat{\lambda}_{\text{pkt}} \ge \lambda_{\min}$ and maximum gap $\Delta t_n \le \Delta t_{\max}$;
   - Fixed channel / bandwidth / subcarrier-count check;
   - AGC toggle-rate ceiling and ADC saturation flag.

Any persistent violation across a debounce period $T_{\text{unqual}}$ transitions the session state to `unavailable` with an explicit machine-readable reason code—never silently continuing with corrupted confidence.

---

## 5. Privacy, Safety, and Threat Modeling for Local RF Sensing

### 5.1 Formal Threat Model of Passive RF Sensing

Unlike an optical camera—whose field of view is bounded by opaque walls, whose lens has a visible orientation, and which can be covered with a physical shutter—radio waves propagate invisibly through drywall, wooden doors, floors, and unit boundaries. Peer-reviewed wireless security and privacy research has established that passive RF sensing introduces structural privacy hazards that do **not** disappear simply because a tool runs locally or lives in a private repository (Lo Cigno et al., 2022; Martins et al., 2025; Liu et al., 2025):

1. **Unintentional Bystander and Through-Wall Spillover:**
   Passive CSI links sense multipath perturbations anywhere along reflected trajectories whose SNR exceeds the receiver floor, including hallways, adjacent apartments, or shared walls. This exact physical property motivates an entire subfield of physical-layer anti-sensing defenses—including transmitter-side channel obfuscation (**PhyCloak**, Qiao et al., NSDI 2016; **AntiSense**, Cominelli, Gringoli & Lo Cigno, 2022), intelligent reflecting surfaces (**IRShield**, Staat et al., IEEE S&P 2022), decoy multipath injection (**RF-Protect**, Shenoy et al., ACM SIGCOMM 2022), and multi-user MIMO physical-layer encryption (**MIMOCrypt**, Luo et al., IEEE S&P 2024). Even an operator with benign intent can inadvertently sense unconsented neighbors unless spatial spillover is empirically measured and bounded.

2. **Inference Creep (Function Escalation from Raw Streams):**
   A benign binary motion experiment can escalate rapidly into sensitive surveillance if high-rate CSI or I/Q streams are retained. The same physical-layer signal perturbation that indicates gross motion has been shown in research settings to leak occupancy schedules, daily routines, respiration rates (Wang et al., 2016; Zhang et al., 2018), gait/activity categories, and even environmental state via unencrypted standard Wi-Fi feedback frames—as demonstrated by **LeakyBeam** (Xiao et al., NDSS 2025), which exploits plaintext IEEE 802.11 beamforming feedback matrices (BFI) broadcast by ordinary devices to infer activities without associating to the network.

3. **Raw Waveform and Link-Layer Metadata Exposure (I/Q, CSI, PCAP):**
   Persisting raw SDR I/Q captures or packet-capture logs inadvertently sweeps up third-party wireless transmissions in the shared ISM band: neighbor MAC addresses, SSIDs, device RF hardware fingerprints, timing metadata, and plaintext management/feedback frames. Storing raw RF dumps converts a controlled bench experiment into an unbounded, non-consensual RF wiretap archive.

4. **Standardization $\neq$ Consent or Privacy:**
   **IEEE 802.11bf-2025** (approved May 28, 2025; published September 26, 2025; overview in Ropitault et al., 2024) formalizes WLAN sensing session setup, measurement exchanges, and initiator/responder roles. However, standardizing sensing negotiation between two radios does **not** grant consent from physical bystanders whose bodies reflect those waves, nor does it prevent passive eavesdroppers from exploiting unencrypted preambles or feedback frames (Lo Cigno et al., 2022; Martins et al., 2025).

5. **Covert Persistence and Normalization:**
   Running an RF sensing process as a background daemon, auto-starting on boot, or exposing a remote web dashboard removes the operator's active awareness and turns an explicit bench instrument into persistent ambient monitoring.

### 5.2 Privacy-by-Construction Architectural Invariants for SeeFi

SeeFi treats privacy not as a policy disclaimer added after implementation, but as a set of **enforced architectural invariants** embedded in the Rust core, CLI, and UI (aligning directly with [README.md](../../README.md), [research.md](../research.md), and [visual-direction.md](../visual-direction.md)):

| Architectural Invariant | Concrete Engineering Enforcement | Threat Mitigated |
| :--- | :--- | :--- |
| **1. Ephemeral Bounded Memory Buffers** | Live CSI vectors and optional receive-only SDR samples reside exclusively in fixed-size, overwritten in-memory ring buffers (seconds of rolling history). **Zero raw I/Q, zero raw CSI timeseries, zero PCAPs, zero MAC addresses, and zero packet payloads** are written to disk by default. | Inference creep; third-party metadata/payload capture; retrospective re-analysis |
| **2. Adapter-Boundary Field Stripping** | The hardware CSI adapter strips all MAC headers, BSSIDs, IP/payload bytes, and non-target station frames *before* data enters the Rust core; the core's `CsiFrame` struct contains strictly `(monotonic_ts, rssi_dbm, agc_idx, channel_bw, amplitude_vec)` for the single authorized lab peer. | Accidental logging of neighbor devices or packet contents |
| **3. Aggregate-Only Signed Experiment Receipts** | Explicit user-initiated exports write only a compact, human-readable **Experiment Receipt** (JSON/TOML + SHA-256 integrity hash): code/manifest version, source badge (`Synthetic` / `Replay` / `Live`), frozen detector config, qualification & spillover gate verdicts, event-count summaries, and aggregate metrics $(\widehat{\text{FAR}}, \widehat{\text{FNR}}, \tau_{\text{p50/p95}}, R_\varnothing)$ with exact CIs. | Preserves full scientific reproducibility without creating a raw surveillance archive |
| **4. Explicit Foreground Lifecycle & Source Honesty** | Foreground execution only; zero background daemons, zero auto-start services, zero network telemetry, zero cloud sync, zero remote dashboards. Unmistakable visible capture start/stop controls and persistent textual source badges (`Synthetic`, `Replay`, `Live`, `Unavailable`). | Covert persistence; confusion of synthetic demos with live RF sensing |
| **5. Spatial Spillover Hard Gate** | A physical link cannot transition to `Qualified` without passing a recorded out-of-zone spillover negative control (Section 3.3). Testing through shared/neighbor walls is strictly forbidden; any partition comparison occurs exclusively inside an owned lab space with a non-person mechanical fixture. | Non-consensual bystander sensing through walls or hallways |
| **6. Strict Inference Ceiling** | The motion subsystem is architecturally limited to the tri-state output (`change detected` / `no change detected` / `unavailable`). No occupancy/emptiness labels, no person counts, no pose skeletons, no vital-sign estimators, and no unmeasured room heatmaps or outlines. | Epistemic overclaim; scope creep toward human profiling |

---

## 6. Direct Implications for SeeFi (Issue #1) and Roadmap Open Questions

### 6.1 Concrete Rust Core Blueprint for Issue #1

Every statistical mechanism specified in Sections 1–5 maps cleanly onto a deterministic, dependency-light Rust pipeline that shares one core between CLI replay and any future desktop visualization ([README.md](../../README.md); [visual-direction.md](../visual-direction.md)):

1. **Stage 1 — Synthetic CSI Fixture Suite (Zero Hardware Required First):**
   Mirroring the synthetic-first acceptance discipline of Issue #2 ([visual-direction.md](../visual-direction.md)), build a deterministic synthetic CSI generator producing labeled test traces containing:
   - stationary high-SNR and low-SNR baselines;
   - calibrated dynamic multipath motion pulses across multiple velocities and Fresnel blind-spot phases;
   - deliberate discrete AGC step jumps ($\pm 3\text{ dB}$);
   - uncorrelated broadband thermal noise surges;
   - periodic fan-blade micro-Doppler harmonics;
   - non-monotonic timestamps and acquisition gaps;
   - deliberate post-calibration static vector shifts ($\Delta \mathbf{h}^{(s)}$ simulating $\lambda/4$ furniture displacement).
   Verify via automated Rust unit/integration tests that B1–B4, CUSUM/OS-CFAR, and the drift gates behave exactly according to theory before touching live radios.

2. **Stage 2 — Frozen Four-Baseline Benchmark & Receipt Generator:**
   Implement B1 (`NormVar`), B2 (`SubspaceMME` on banded $K_{\text{eff}} \le 16$ subcarriers), B3 (`WiDetectAcf` + `ProfileDrop`), and B4 (`CusumOsCfar` + hysteresis) behind a single trait interface emitting `TriStateVerdict { ChangeDetected, NoChangeDetected, Unavailable(Reason) }`, plus exact Garwood Poisson CI, Clopper–Pearson Binomial CI, delay percentiles, and `ExperimentReceipt` serialization.

3. **Stage 3 — Consented Lab Bench Qualification (Day 1 Freeze $\to$ Day 2+ Blind Run):**
   Execute the controlled non-human mechanical fixture protocol (Section 4.1–4.2) on owned radios, including all four negative-control suites and the deliberate chair-move invalidation check. Publish the aggregate-only signed receipt—even (and especially) if a setup fails qualification—because surfacing physical limits honestly is a primary deliverable of SeeFi.

### 6.2 High-Leverage Open Questions for the Issue #1 Roadmap

Three tightly coupled experimental and statistical decisions should be resolved before locking the Issue #1 implementation spec:

1. **Target FAR Budget vs. Required Qualified Baseline Exposure ($T_0$):**
   By exact Garwood Poisson bounds (Section 4.3), statistically bounding $\text{FAR} \le 0.1/\text{hr}$ at 95% confidence requires at least **$T_0 \ge 30\text{ hours}$** of zero-alarm qualified $\mathcal{H}_0$ observation, whereas bounding $\text{FAR} \le 1.0/\text{hr}$ requires **$T_0 \ge 3\text{ hours}$**. What target FAR upper bound (and feasible multi-day unattended bench duration on the owned lab link, given SeeFi's foreground-only no-daemon constraint) should define Pass/Fail qualification for Issue #1?

2. **Single-Antenna Amplitude CSI vs. Multi-Antenna Coherent CSI Ratio Hardware:**
   Will Issue #1 target single-antenna commodity SoCs (e.g., ESP32-family ESP-CSI, amplitude-only with heightened Fresnel blind spots) or a multi-antenna receiver exposing phase-coherent receive chains (enabling inter-antenna CSI ratio cancellation of $g_n, \phi_n, \boldsymbol{\omega}_n$ and dramatically smaller blind zones)? This hardware choice directly determines whether amplitude-only B2 + B3 suffice to hit acceptable blind-spot miss rates or whether complex-ratio preprocessing must be included in the frozen baseline suite.

3. **Drift-Gate Tightness vs. Multi-Day Abstention Rate ($R_\varnothing$):**
   On multi-day blind runs without retuning, natural diurnal temperature/humidity fluctuations slowly shift $\bar{\tilde{\mathbf{a}}}_b$ even when no furniture moves. What empirical trade-off between **layout-shift sensitivity** (catching a chair moved by $\ge \lambda/2$ via $D_M^2$ / $\widehat{\text{MMD}}_u^2$) and **acceptable multi-day abstention rate $R_\varnothing$** should govern the `baseline_drift` gate—and should slow diurnal baseline tracking inside a strictly bounded radius $\Omega_{\text{qual}}$ be permitted during verified quiet periods, or should Day-1 baselines remain completely static?

---

## 7. References

### Statistical Detection Theory, Sequential Analysis, and Uncertainty Quantification

1. **Neyman, J., & Pearson, E. S. (1933).** On the problem of the most efficient tests of statistical hypotheses. *Philosophical Transactions of the Royal Society of London. Series A*, 231, 289–337. DOI: [10.1098/rsta.1933.0009](https://doi.org/10.1098/rsta.1933.0009)
2. **Clopper, C. J., & Pearson, E. S. (1934).** The use of confidence or fiducial limits illustrated in the case of the binomial. *Biometrika*, 26(4), 404–413. DOI: [10.1093/biomet/26.4.404](https://doi.org/10.1093/biomet/26.4.404)
3. **Garwood, F. (1936).** Fiducial limits for the Poisson distribution. *Biometrika*, 28(3–4), 437–442. DOI: [10.1093/biomet/28.3-4.437](https://doi.org/10.1093/biomet/28.3-4.437)
4. **Page, E. S. (1954).** Continuous inspection schemes. *Biometrika*, 41(1–2), 100–115. DOI: [10.1093/biomet/41.1-2.100](https://doi.org/10.1093/biomet/41.1-2.100)
5. **Marchenko, V. A., & Pastur, L. A. (1967).** Distribution of eigenvalues for some sets of random matrices. *Mathematics of the USSR-Sbornik*, 1(4), 457–483. DOI: [10.1070/SM1967v001n04ABEH001994](https://doi.org/10.1070/SM1967v001n04ABEH001994)
6. **Finn, H. M., & Johnson, R. S. (1968).** Adaptive detection mode with threshold control as a function of spatially sampled clutter-level estimates. *RCA Review*, 29(3), 414–464.
7. **Chow, C. K. (1970).** On optimum recognition error and reject tradeoff. *IEEE Transactions on Information Theory*, 16(1), 41–46. DOI: [10.1109/TIT.1970.1054406](https://doi.org/10.1109/TIT.1970.1054406)
8. **Lorden, G. (1971).** Procedures for reacting to a change in distribution. *The Annals of Mathematical Statistics*, 1971. DOI: [10.1214/aoms/1177693055](https://doi.org/10.1214/aoms/1177693055)
9. **Rohling, H. (1983).** Radar CFAR thresholding in clutter and multiple target situations. *IEEE Transactions on Aerospace and Electronic Systems*, 1983. DOI: [10.1109/TAES.1983.309350](https://doi.org/10.1109/TAES.1983.309350)
10. **Moustakides, G. V. (1986).** Optimal stopping times for detecting changes in distributions. *The Annals of Statistics*, 1986. DOI: [10.1214/aos/1176350164](https://doi.org/10.1214/aos/1176350164)
11. **Basseville, M., & Nikiforov, I. V. (1993).** *Detection of Abrupt Changes: Theory and Application*. Englewood Cliffs, NJ: Prentice Hall. ISBN: 978-0131267800.
12. **Kay, S. M. (1998).** *Fundamentals of Statistical Signal Processing, Volume II: Detection Theory*. Prentice Hall. ISBN: 978-0135041352.
13. **Baik, J., Ben Arous, G., & Péché, S. (2005).** Phase transition of the largest eigenvalue for nonnull complex sample covariance matrices. *The Annals of Probability*, 2005. DOI: [10.1214/009117905000000233](https://doi.org/10.1214/009117905000000233)
14. **Vovk, V., Gammerman, A., & Shafer, G. (2005 / 2022).** *Algorithmic Learning in a Random World* (2nd ed., 2022). Springer. DOI: [10.1007/978-3-031-06649-8](https://doi.org/10.1007/978-3-031-06649-8) (1st ed. 2005, DOI: [10.1007/b106715](https://doi.org/10.1007/b106715))
15. **Zeng, Y., & Liang, Y.-C. (2009).** Eigenvalue-based spectrum sensing algorithms for cognitive radio. *IEEE Transactions on Communications*, 57(6), 1784–1793. DOI: [10.1109/TCOMM.2009.06.070402](https://doi.org/10.1109/TCOMM.2009.06.070402)
16. **El-Yaniv, R., & Wiener, Y. (2010).** On the foundations of noise-free selective classification. *Journal of Machine Learning Research (JMLR)*, 11, 1605–1641.
17. **Gretton, A., Borgwardt, K. M., Rasch, M. J., Schölkopf, B., & Smola, A. J. (2012).** A kernel two-sample test. *Journal of Machine Learning Research (JMLR)*, 13(25), 723–773.

### Wi-Fi Sensing Physics, Cross-Domain Generalization, Leakage, and Reproducibility

18. **Wang, H., Zhang, D., Ma, J., Wang, Y., Wang, Y., Wu, D., Gu, T., & Xie, B. (2016).** Human respiration detection with commodity WiFi devices: Do user location and body orientation matter? *Proc. ACM UbiComp '16*, 25–36. DOI: [10.1145/2971648.2971744](https://doi.org/10.1145/2971648.2971744)
19. **Zhang, F., Zhang, D., Xiong, J., et al. (2018).** From Fresnel diffraction model to fine-grained human respiration sensing with commodity Wi-Fi devices. *Proc. ACM Interact. Mob. Wearable Ubiquitous Technol. (IMWUT)*, 2018. DOI: [10.1145/3191785](https://doi.org/10.1145/3191785)
20. **Zhang, J., Tang, Z., Li, M., Fang, D., Nurmi, P., & Wang, Z. (2018).** CrossSense: Towards cross-site and large-scale WiFi sensing. *Proc. ACM MobiCom '18*. DOI: [10.1145/3241539.3241570](https://doi.org/10.1145/3241539.3241570)
21. **Ma, Y., Zhou, G., & Wang, S. (2019).** WiFi sensing with channel state information: A survey. *ACM Computing Surveys (CSUR)*, 52(3), Article 46, 1–36. DOI: [10.1145/3310194](https://doi.org/10.1145/3310194)
22. **Zheng, Y., Zhang, Y., Qian, K., Zhang, G., Liu, Y., Wu, C., & Yang, Z. (2019).** Widar3.0: Zero-effort cross-domain gesture recognition with Wi-Fi. *Proc. ACM MobiSys '19*. DOI: [10.1145/3307334.3326081](https://doi.org/10.1145/3307334.3326081)
23. **Zhang, F., Wu, C., Wang, B., Lai, H.-Q., Han, Y., & Liu, K. J. R. (2019).** WiDetect: Robust motion detection with a statistical electromagnetic model. *Proc. ACM Interact. Mob. Wearable Ubiquitous Technol. (IMWUT)*, 3(3), Article 122. DOI: [10.1145/3351280](https://doi.org/10.1145/3351280)
24. **Meneghello, F., Garlisi, D., Dal Fabbro, N., Tinnirello, I., & Rossi, M. (2022).** SHARP: Environment and person independent activity recognition with commodity IEEE 802.11 access points. *IEEE Transactions on Mobile Computing*. DOI: [10.1109/TMC.2022.3185681](https://doi.org/10.1109/TMC.2022.3185681)
25. **Geng, J. (2022).** *DensePose From WiFi* (Master's thesis). Robotics Institute, Carnegie Mellon University. URL: [publications.ri.cmu.edu](https://publications.ri.cmu.edu/storage/publications/2022/08/jiaqigen_msr_thesis.pdf)
26. **Geng, J., Huang, D., & De la Torre, F. (2023).** DensePose From WiFi. *arXiv preprint* arXiv:2301.00250. URL: [arxiv.org/abs/2301.00250](https://arxiv.org/abs/2301.00250)
27. **Cominelli, M., Gringoli, F., & Restuccia, F. (2023).** Exposing the CSI: A systematic investigation of CSI-based Wi-Fi sensing capabilities and limitations. *Proc. IEEE PerCom 2023*. DOI: [10.1109/PERCOM56429.2023.10099368](https://doi.org/10.1109/PERCOM56429.2023.10099368)
28. **Yang, J., Chen, X., Zou, H., Lu, C. X., Wang, D., Sun, S., & Xie, L. (2023a).** SenseFi: A library and benchmark on deep-learning-empowered WiFi human sensing. *Patterns* (Cell Press). DOI: [10.1016/j.patter.2023.100703](https://doi.org/10.1016/j.patter.2023.100703)
29. **Yang, J., Huang, H., Zhou, Y., et al. (2023b).** MM-Fi: Multi-Modal Non-Intrusive 4D Human Dataset for Versatile Wireless Sensing. *Advances in Neural Information Processing Systems (NeurIPS 2023)*, Datasets and Benchmarks Track. URL: [papers.nips.cc](https://papers.nips.cc/paper_files/paper/2023/hash/3baf7a39d07e9f4f1e258a412df94521-Abstract-Datasets_and_Benchmarks.html)
30. **Varga, D. (2024).** Critical analysis of data leakage in WiFi CSI-based human action recognition using CNNs. *Sensors*, 24(10), 3159. DOI: [10.3390/s24103159](https://doi.org/10.3390/s24103159)
31. **Guarino, I., Carra, D., Cominelli, M., Gringoli, F., & Lo Cigno, R. (2026).** A survey on CSI-based Wi-Fi sensing datasets and models with a focus on reproducibility. *Computer Communications*, 249, 108431. DOI: [10.1016/j.comcom.2026.108431](https://doi.org/10.1016/j.comcom.2026.108431)

### RF / Wi-Fi Sensing Privacy, Security, and Standards

32. **Qiao, Y., Zhang, O., Zhou, W., Srinivasan, K., & Arora, A. (2016).** PhyCloak: Obfuscating sensing from communication signals. *Proc. USENIX NSDI '16*.
33. **Lo Cigno, R., Gringoli, F., Cominelli, M., & Ghiro, L. (2022).** Integrating CSI sensing in wireless networks: Challenges to privacy and countermeasures. *IEEE Network*, 36(4), 174–180. DOI: [10.1109/MNET.011.2100630](https://doi.org/10.1109/MNET.011.2100630)
34. **Cominelli, M., Gringoli, F., & Lo Cigno, R. (2022).** AntiSense: Standard-compliant CSI obfuscation against unauthorized Wi-Fi sensing. *Computer Communications*, 185, 92–103. DOI: [10.1016/j.comcom.2022.01.015](https://doi.org/10.1016/j.comcom.2022.01.015)
35. **Staat, P., Mulzer, S., Roth, S., Moonsamy, V., Heinrichs, M., Kronberger, R., Sezgin, A., & Paar, C. (2022).** IRShield: A countermeasure against adversarial physical-layer wireless sensing. *Proc. IEEE Symposium on Security and Privacy (S&P 2022)*. DOI: [10.1109/SP46214.2022.00097](https://doi.org/10.1109/SP46214.2022.00097)
36. **Shenoy, J., Liu, Z., Tao, B., Kabelac, Z., & Vasisht, D. (2022).** RF-Protect: Privacy against device-free human tracking. *Proc. ACM SIGCOMM '22*. DOI: [10.1145/3544216.3544256](https://doi.org/10.1145/3544216.3544256)
37. **Ropitault, T., da Silva, C. R. C. M., Blandino, S., Sahoo, A., Golmie, N., Yoon, K., Aldana, C. H., & Hu, C.-Y. (2024).** IEEE 802.11bf WLAN sensing procedure: Enabling the widespread adoption of WiFi sensing. *IEEE Communications Standards Magazine*, 8(1), 58–64. DOI: [10.1109/MCOMSTD.0004.2200062](https://doi.org/10.1109/MCOMSTD.0004.2200062)
38. **Luo, J., Cao, H., Jiang, H., Yang, Y., & Chen, Z. (2024).** MIMOCrypt: Multi-user privacy-preserving Wi-Fi sensing via MIMO encryption. *Proc. IEEE Symposium on Security and Privacy (S&P 2024)*, 2812–2830. DOI: [10.1109/SP54263.2024.00160](https://doi.org/10.1109/SP54263.2024.00160)
39. **Xiao, R., Chen, X., He, Y., Han, J., & Han, J. (2025).** Lend me your beam: Privacy implications of plaintext beamforming feedback in WiFi. *Proc. Network and Distributed System Security Symposium (NDSS 2025)*.
40. **IEEE Std 802.11bf-2025.** IEEE Standard for Information Technology—Telecommunications and Information Exchange between Systems Local and Metropolitan Area Networks—Specific Requirements Part 11: Wireless LAN Medium Access Control (MAC) and Physical Layer (PHY) Specifications Amendment 4: Enhancements for Wireless Local Area Network (WLAN) Sensing. Approved May 28, 2025; published September 26, 2025. URL: [standards.ieee.org/ieee/802.11bf/11574/](https://standards.ieee.org/ieee/802.11bf/11574/)
41. **Martins, Ó. G., Åkesson, H., Gomes, M., Osorio, D. P. M., Sen, P., & Vilela, J. P. (2025).** Delving into security and privacy of joint communication and sensing: A survey. *IEEE Open Journal of the Communications Society*, 2025. DOI: [10.1109/OJCOMS.2025.3574859](https://doi.org/10.1109/OJCOMS.2025.3574859)
42. **Liu, X., Meng, X., Duan, H., Hu, Z., & Wang, M. (2025).** A survey on secure WiFi sensing technology: Attacks and defenses. *Sensors*, 25(6), 1913. DOI: [10.3390/s25061913](https://doi.org/10.3390/s25061913)
