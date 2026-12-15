# Array Signal Processing, Subspace Super-Resolution (MUSIC / ESPRIT), and Fine Timing Measurement (FTM) 3D Localization

> **Epistemic Status & Scope**
>
> - **Document class:** Doctoral-level statistical signal processing, array geometry, and RF localization monograph supporting SeeFi / RoomWave ([README](../../README.md), [Foundations Index](README.md), [3D Spatial Verification](../spatial-3d-verification.md), [research notes](../research.md)).
> - **Claims made:** First-principles derivations, exact algebraic proofs, Cramér–Rao lower bounds, geometric dilution theorems, and worked numerical evaluations tied directly to SeeFi's zero-dependency pure-Rust implementation in [`crates/seefi-core/src/localize.rs`](../../crates/seefi-core/src/localize.rs) and [`crates/seefi-core/src/scene_localize.rs`](../../crates/seefi-core/src/scene_localize.rs).
> - **Claims NOT made:** No live 802.11mc/az FTM capture, physical KrakenSDR coherent-array recording, SpotFi commodity-NIC benchmark, or walk-around empirical AP survey is reported here. All numerical localization outputs referenced from `seefi localize-verify` (`0.156 m` worst-case 3D position error, `0.68°` worst-case MUSIC bearing error) are **deterministic synthetic forward-model verifications** (`SourceKind::Synthetic`); physical hardware qualification remains a separate gated milestone.

---

## 0. Conventions, Notation, and Codebase Anchors

This monograph extends the harmonic-analysis and subspace-breakdown treatment of [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md) and the indoor channel physics of [Monograph 01](01-rf-channel-physics-and-inverse-limits.md) and [Monograph 03](03-wifi-csi-hardware-and-impairments.md) into a self-contained mathematical treatise on **active RF emitter localization**—determining the bearing $(\theta, \phi)$ and 3D position $\mathbf{p} = [x, y, z]^T \in \mathbb{R}^3$ of transmitting wireless devices (Wi-Fi access points, laptops, BLE beacons) via coherent antenna arrays and time-of-flight ranging.

| Symbol | Definition | Codebase Anchor (`localize.rs` / `rti.rs`) |
|---|---|---|
| $j = \sqrt{-1}$ | Imaginary unit; $z^*$ complex conjugate, $\mathbf{A}^H$ Hermitian transpose | Complex tuple `(re, im)` in `compute_uca_music_spectrum` |
| $c = 2.99792458 \times 10^8\text{ m/s}$ | Speed of light in vacuum; wavelength $\lambda = c/f_c$, wavenumber $k = 2\pi/\lambda$ | $f_c \in \{2402, 2437, 5180\}\text{ MHz}$ in `canonical_emitters` |
| $M,\ D,\ K$ | Array elements, active emitters/paths, temporal snapshots | `M = 4`, `n_src = 2`, `K_SNAPS = 48` |
| $\theta \in [0, 2\pi),\ \phi \in [-\frac{\pi}{2}, \frac{\pi}{2}]$ | Azimuth ($\theta = 0$ along $+x$, $\frac{\pi}{2}$ along $+y$) and elevation above horizontal plane | `atan2(dy, dx)` in `run_canonical_localization` |
| $\mathbf{a}(\theta, \phi) \in \mathbb{C}^M$ | Array steering (manifold) vector | `steering(theta)` in `compute_uca_music_spectrum` |
| $\hat{\mathbf{R}} \in \mathbb{C}^{M \times M}$ | Sample spatial covariance $\frac{1}{K}\sum_{k=1}^K \mathbf{x}_k \mathbf{x}_k^H$ | `(r_re, r_im)` lifted to `lifted: [[f64; 8]; 8]` |
| $\mathbf{p} \in \mathbb{R}^3,\ \mathbf{a}_i \in \mathbb{R}^3$ | Unknown emitter position and known 3D anchor coordinates ($i = 1, \dots, N_a$) | `LocalizationAnchor::pos`, `solve_ftm_3d` |
| $\mathbf{F},\ \mathbf{\Sigma} = \mathbf{F}^{-1}$ | $3 \times 3$ Fisher Information Matrix and Cramér–Rao covariance | `fisher`, `cov = invert_3x3(fisher)` |
| Room frame | $6.0 \times 5.0 \times 2.8\text{ m}$ ($x \in [-3,3]$, $y \in [-2.5,2.5]$, $z \in [0,2.8]$); drywall at $y = 0.15\text{ m}$ | `RtiRoomGeometry::default()` in [`rti.rs`](../../crates/seefi-core/src/rti.rs) |

**Phase-sign convention:** For a narrowband plane wave arriving from unit direction $\hat{\mathbf{u}}(\theta, \phi) = [\cos\phi\cos\theta,\ \cos\phi\sin\theta,\ \sin\phi]^T$ toward sensor $m$ at position $\mathbf{r}_m \in \mathbb{R}^3$ relative to the array phase center, the wavefront reaches sensor $m$ *earlier* than the origin by $\tau_m = -\frac{1}{c}\hat{\mathbf{u}}^T \mathbf{r}_m$, imparting baseband phase advance $+j k\,\hat{\mathbf{u}}(\theta, \phi)^T \mathbf{r}_m$. This matches `compute_uca_music_spectrum` in [`localize.rs`](../../crates/seefi-core/src/localize.rs#L344-L352) verbatim, where `phase = TAU * UCA_R_OVER_LAMBDA * (theta - phi_m).cos()` gives $[\mathbf{a}(\theta)]_m = \exp\bigl(+j \frac{2\pi R}{\lambda} \cos(\theta - \phi_m)\bigr)$. (In subcarrier ToF models where a propagation delay $\tau > 0$ *retards* phase across increasing frequency $f_n$, the negative sign $e^{-j 2\pi f_n \tau}$ is used consistently with [Monograph 03](03-wifi-csi-hardware-and-impairments.md) and [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md).)

---

## 1. Array Manifold Geometry — ULA, UCA, and 2D Planar Arrays

An antenna array samples the electromagnetic field simultaneously at $M$ spatial coordinates $\{\mathbf{r}_0, \dots, \mathbf{r}_{M-1}\} \subset \mathbb{R}^3$. The geometry of $\{\mathbf{r}_m\}$ defines the **array manifold** $\mathcal{M} = \{ \mathbf{a}(\theta, \phi) \in \mathbb{C}^M \}$—a curved two-dimensional submanifold of $\mathbb{C}^M$ whose differential geometry dictates angular resolution, sidelobe level, global ambiguities, and the Cramér–Rao bound (Van Trees 2002; Krim & Viberg 1996).

### 1.1 General 3D Narrowband Manifold and the Spatial–Temporal Bandwidth Criterion

Consider a far-field emitter ($r \gg 2 D_{\text{ap}}^2 / \lambda$, the Fraunhofer distance for aperture diameter $D_{\text{ap}}$) radiating a complex baseband envelope $s(t)$ modulated on carrier $f_c$. At element $m$, the received complex baseband voltage is

$$x_m(t) = g_m(\theta, \phi)\, s\!\left(t + \frac{\hat{\mathbf{u}}(\theta, \phi)^T \mathbf{r}_m}{c}\right) e^{+j \frac{2\pi}{\lambda}\,\hat{\mathbf{u}}(\theta, \phi)^T \mathbf{r}_m} + n_m(t),$$

where $g_m(\theta, \phi)$ is the complex embedded element pattern. The **narrowband array approximation** replaces $s(t + \tau_m) \approx s(t)$, yielding the separable steering-vector model $\mathbf{x}(t) = \mathbf{a}(\theta, \phi) s(t) + \mathbf{n}(t)$ with

$$\bigl[\mathbf{a}(\theta, \phi)\bigr]_m = g_m(\theta, \phi)\,\exp\!\left(j\frac{2\pi}{\lambda}\,\hat{\mathbf{u}}(\theta, \phi)^T \mathbf{r}_m\right), \qquad m = 0, \dots, M - 1.$$

This factorization holds only when the signal bandwidth $B$ satisfies the **narrowband aperture condition**

$$B \cdot \frac{D_{\text{ap}}}{c} \ll 1 \quad \Longleftrightarrow \quad \frac{B}{f_c} \ll \frac{\lambda}{D_{\text{ap}}}.$$

**Worked numerical check (Wi-Fi UCA):** For SeeFi's UCA at $R = 0.42\lambda$ ($D_{\text{ap}} = 2R = 0.84\lambda$), the maximum transit time across the aperture is $D_{\text{ap}}/c = 0.84 / f_c$:
- At $2.437\text{ GHz}$ ($20\text{ MHz}$ channel): $B \cdot D_{\text{ap}}/c = 20\text{ MHz} \times 0.345\text{ ns} = 0.0069 \ll 1$ (strictly narrowband; fractional envelope shift $< 0.7\%$).
- At $5.180\text{ GHz}$ ($160\text{ MHz}$ HE160 channel): $B \cdot D_{\text{ap}}/c = 160\text{ MHz} \times 0.162\text{ ns} = 0.0259$ (still narrowband per single channel, though coherent processing across $160\text{ MHz}$ benefits from **per-subcarrier narrowband decomposition** across the OFDM FFT bins, where each $312.5\text{ kHz}$ or $78.125\text{ kHz}$ subcarrier obeys $B_{\text{sc}} D_{\text{ap}}/c < 10^{-4}$!).

### 1.2 Uniform Linear Array (ULA): Grating Lobes and Front–Back Ambiguity

Place $M$ isotropic elements along the $x$-axis at $\mathbf{r}_m = [m d,\, 0,\, 0]^T$ ($m = 0, \dots, M-1$). Measuring angle $\vartheta_{\text{bs}} \in [-\frac{\pi}{2}, \frac{\pi}{2}]$ from broadside ($+y$ axis, so $\sin\vartheta_{\text{bs}} = \cos\phi\cos\theta$), the steering vector takes the exact **Vandermonde** form

$$\mathbf{a}_{\text{ULA}}(\vartheta_{\text{bs}}) = \begin{bmatrix} 1 & e^{j\psi} & e^{j 2\psi} & \cdots & e^{j(M-1)\psi} \end{bmatrix}^T, \qquad \psi := \frac{2\pi d}{\lambda}\sin\vartheta_{\text{bs}}.$$

Steering a uniform-weight beamformer to $\vartheta_0$ ($\psi_0 = \frac{2\pi d}{\lambda}\sin\vartheta_0$) yields the normalized **array factor** (Dirichlet kernel):

$$\operatorname{AF}(\vartheta_{\text{bs}}; \vartheta_0) = \frac{1}{M}\mathbf{a}_{\text{ULA}}(\vartheta_0)^H \mathbf{a}_{\text{ULA}}(\vartheta_{\text{bs}}) = e^{j\frac{M-1}{2}(\psi - \psi_0)}\,\frac{\sin\!\left(\frac{M}{2}(\psi - \psi_0)\right)}{M \sin\!\left(\frac{1}{2}(\psi - \psi_0)\right)}.$$

Three fundamental geometric laws follow directly from $\operatorname{AF}$:

1. **Spatial Aliasing and the Grating-Lobe Condition ($d \le \lambda/2$):** Secondary unit-magnitude maxima (**grating lobes**) occur whenever $\psi - \psi_0 = 2\pi n$ for $n \in \mathbb{Z} \setminus \{0\}$, i.e.

   $$\sin\vartheta_{\text{grating}} = \sin\vartheta_0 + n\frac{\lambda}{d}, \qquad n = \pm 1, \pm 2, \dots$$

   Because physical arrivals satisfy $|\sin\vartheta| \le 1$, eliminating grating lobes across the entire steering horizon $\vartheta_0 \in [-\frac{\pi}{2}, \frac{\pi}{2}]$ requires $|\sin\vartheta - \sin\vartheta_0| < \lambda/d$ for all pairs, whose supremum is $2$. Hence the **spatial Nyquist criterion**:

   $$d \le \frac{\lambda}{2}.$$

   If $d = 0.75\lambda$ and an emitter sits at $\vartheta_0 = +45^\circ$ ($\sin\vartheta_0 = 0.707$), a full-strength phantom grating lobe appears at $\sin\vartheta_{\text{grating}} = 0.707 - \frac{1}{0.75} = -0.626 \implies \vartheta_{\text{grating}} = -38.8^\circ$, indistinguishable from the true emitter even at infinite SNR!

2. **Rayleigh Beamwidth and Endfire Collapse:** The half-power ($-3\text{ dB}$) beamwidth near broadside is $\Delta\vartheta_{3\text{dB}} \approx 0.886\,\frac{\lambda}{M d \cos\vartheta_0}$ (radians), widening as $\sec\vartheta_0$ away from broadside until collapsing at endfire ($\vartheta_0 = \pm 90^\circ$) to the much broader $\Delta\vartheta_{3\text{dB},\text{endfire}} \approx 2\sqrt{0.886\,\frac{\lambda}{M d}}$. For a 4-element $\lambda/2$ ULA ($M d = 2\lambda$), broadside beamwidth is $25.4^\circ$, widening to $50.8^\circ$ at $60^\circ$ and $76.4^\circ$ at endfire.

3. **Irreducible Front–Back Ambiguity (Cone of Confusion):** Because $\mathbf{r}_m = m d\,\hat{\mathbf{e}}_x$ depends solely on the single projection $\hat{\mathbf{u}}\cdot \hat{\mathbf{e}}_x = \cos\phi\cos\theta$, *every* 3D arrival direction lying on the circular cone $\cos\phi\cos\theta = c_0$ generates the **exact same steering vector**. Even restricted to the horizontal plane ($\phi = 0$), $\cos(-\theta) = \cos(\theta)$ (equivalently $\sin(\pi - \vartheta_{\text{bs}}) = \sin\vartheta_{\text{bs}}$), so an omnidirectional ULA **cannot distinguish a transmitter in front of the array ($\theta$) from its mirror image behind the array ($-\theta$)**—leaving a permanent $180^\circ$ half-space ambiguity that ruins omnidirectional indoor room localization unless directional backing reflectors restrict the field of view to a single hemisphere.

### 1.3 Uniform Circular Array (UCA): $360^\circ$ Coverage and the Even-$M$ vs. Odd-$M$ Ambiguity Theorem

Place $M$ isotropic elements uniformly on a horizontal circle of radius $R$ centered at the origin:

$$\mathbf{r}_m = R\begin{bmatrix} \cos\phi_m \\ \sin\phi_m \\ 0 \end{bmatrix}, \qquad \phi_m = \frac{2\pi m}{M}, \qquad m = 0, \dots, M - 1.$$

The chord spacing between adjacent elements is $d_{\text{chord}} = 2R\sin(\pi/M)$. Defining the dimensionless electrical radius $\zeta := k R \cos\phi = \frac{2\pi R}{\lambda}\cos\phi$ (reducing to $\zeta = \frac{2\pi R}{\lambda}$ in the horizontal plane $\phi = 0$), the UCA steering vector is

$$\bigl[\mathbf{a}_{\text{UCA}}(\theta, \phi)\bigr]_m = \exp\!\Bigl(j\,\zeta \cos(\theta - \phi_m)\Bigr), \qquad m = 0, \dots, M - 1.$$

Unlike a ULA, the UCA spans **both** horizontal axes $(\hat{\mathbf{e}}_x, \hat{\mathbf{e}}_y)$ simultaneously for every $M \ge 3$, destroying the front–back mirror symmetry and yielding **azimuth-isotropic Fisher information** in the horizontal plane. Differentiating $\mathbf{a}_{\text{UCA}}(\theta, 0)$ with respect to $\theta$:

$$\frac{\partial [\mathbf{a}_{\text{UCA}}]_m}{\partial \theta} = -j\zeta \sin(\theta - \phi_m)\,[\mathbf{a}_{\text{UCA}}]_m \implies \left\|\frac{\partial \mathbf{a}_{\text{UCA}}}{\partial \theta}\right\|_2^2 = \zeta^2 \sum_{m=0}^{M-1} \sin^2(\theta - \phi_m) = \frac{M}{2}\zeta^2 \qquad (\forall\, M \ge 3),$$

with $\mathbf{a}_{\text{UCA}}^H \frac{\partial \mathbf{a}_{\text{UCA}}}{\partial \theta} = -j\zeta\sum_{m=0}^{M-1}\sin(\theta - \phi_m) = 0$ identically! Thus the single-source horizontal angular CRLB is **strictly independent of azimuth $\theta \in [0, 360^\circ)$**—there are no endfire blind zones!

However, a deep manifold-ambiguity subtlety—frequently overlooked in applied RF literature (Gavish & Weiss 1996; Van Trees 2002)—governs the choice of $R/\lambda$ and the parity of $M$:

**Theorem 1.1 (Exact Rank-1 Projective Ambiguity of the 4-Element Square UCA).**
*For $M = 4$ ($\phi_m \in \{0, \frac{\pi}{2}, \pi, \frac{3\pi}{2}\}$), two distinct horizontal bearings $\theta_1 \neq \theta_2 \in [0, 2\pi)$ yield collinear steering vectors $\mathbf{a}_{\text{UCA}}(\theta_2) = e^{j\alpha}\mathbf{a}_{\text{UCA}}(\theta_1)$ (an unresolvable rank-1 MUSIC/ML ambiguity where $|\mathbf{a}(\theta_1)^H \mathbf{a}(\theta_2)|/4 = 1$) **if and only if** $R/\lambda \ge \frac{1}{2\sqrt{2}} \approx 0.35355$ ($d_{\text{chord}} \ge \lambda/2$).*

**Proof.** For $M = 4$, the steering vector has the centrosymmetric structure

$$\mathbf{a}(\theta) = \begin{bmatrix} e^{j\zeta\cos\theta} & e^{j\zeta\sin\theta} & e^{-j\zeta\cos\theta} & e^{-j\zeta\sin\theta} \end{bmatrix}^T, \qquad \zeta = \frac{2\pi R}{\lambda}.$$

Since $a_0(\theta) a_2(\theta) = 1$, collinearity $\mathbf{a}(\theta_2) = e^{j\alpha}\mathbf{a}(\theta_1)$ forces $1 = a_0(\theta_2) a_2(\theta_2) = e^{j 2\alpha} a_0(\theta_1) a_2(\theta_1) = e^{j 2\alpha}$, so the phase factor must satisfy $e^{j\alpha} \in \{+1, -1\}$.
- **Case $e^{j\alpha} = +1$:** Requires $\zeta(\cos\theta_1 - \cos\theta_2) = 2\pi p$ and $\zeta(\sin\theta_1 - \sin\theta_2) = 2\pi q$ for $(p, q) \in \mathbb{Z}^2 \setminus \{(0,0)\}$. The Euclidean chord between two points on the unit circle has length $\sqrt{(\cos\theta_1 - \cos\theta_2)^2 + (\sin\theta_1 - \sin\theta_2)^2} \le 2$, so a nonzero integer pair exists iff $\frac{2\pi}{\zeta} \le 2 \iff R/\lambda \ge 0.50$. (At $R = 0.50\lambda$, $\theta_1 = 0^\circ$ and $\theta_2 = 180^\circ$ both yield $[-1, 1, -1, 1]^T$!)
- **Case $e^{j\alpha} = -1$:** Requires $\zeta(\cos\theta_1 - \cos\theta_2) = (2p + 1)\pi$ and $\zeta(\sin\theta_1 - \sin\theta_2) = (2q + 1)\pi$ for $p, q \in \mathbb{Z}$. The shortest nonzero half-integer vector is $(\pm \pi, \pm \pi)$ of norm $\sqrt{2}\,\pi$, which fits inside the unit-circle diameter $2$ iff

  $$\frac{\sqrt{2}\,\pi}{\zeta} \le 2 \quad \Longleftrightarrow \quad \zeta \ge \frac{\pi}{\sqrt{2}} \quad \Longleftrightarrow \quad \frac{R}{\lambda} \ge \frac{1}{2\sqrt{2}} \approx 0.35355 \quad \Longleftrightarrow \quad d_{\text{chord}} \ge \frac{\lambda}{2}. \qquad \square$$

**Critical audit of SeeFi's `compute_uca_music_spectrum` ($M = 4, R = 0.42\lambda$):** Evaluating Theorem 1.1 at SeeFi's current constant `UCA_R_OVER_LAMBDA = 0.42` ([`localize.rs`](../../crates/seefi-core/src/localize.rs#L340-L342)) gives $\frac{\pi}{\zeta} = \frac{1}{2 \times 0.42} = 1.19048$, whose diagonal chord length is $1.19048\sqrt{2} = 1.6836 < 2$. Consequently, there exist **four exact rank-1 ambiguous bearing pairs** on the unit circle (e.g., $\theta_1 = 12.33^\circ \leftrightarrow \theta_2 = 257.67^\circ$, where $\cos 12.33^\circ - \cos 257.67^\circ = 0.9769 - (-0.2135) = 1.1904$ and $\sin 12.33^\circ - \sin 257.67^\circ = 0.2135 - (-0.9769) = 1.1904$, yielding $\mathbf{a}(257.67^\circ) = -\mathbf{a}(12.33^\circ)$ identically!). SeeFi's canonical test passes cleanly because the two strongest emitters lie at $71.81^\circ$ and $22.73^\circ$—away from the four isolated twin angles—and a 2-source noise subspace breaks the coincidence further.

By contrast, an **odd-element UCA ($M = 5$)**—the exact geometry of the 5-channel **KrakenSDR**—destroys centrosymmetry ($\phi_m + \pi \notin \{\phi_0, \dots, \phi_4\}$), eliminating the $e^{j\alpha} = -1$ twin mechanism completely! Exact exhaustive manifold correlation verification across $[0, 360^\circ)$ (outside the $|\Delta\theta| < 45^\circ$ mainlobe) confirms this dramatic parity contrast:

| Elements $M$ | Radius $R/\lambda$ | Chord $d_{\text{chord}}/\lambda$ | Physical $R$ @ $2.437\text{ GHz}$ | Physical $R$ @ $5.180\text{ GHz}$ | $\max_{\lvert\Delta\theta\rvert \ge 45^\circ} \frac{\lvert\mathbf{a}(\theta_1)^H \mathbf{a}(\theta_2)\rvert}{M}$ | Ambiguity Status |
|---:|---:|---:|---:|---:|---:|---|
| 4 (even) | `0.3000` | `0.4243` | `3.69 cm` | `1.74 cm` | `0.8889` (`45° ↔ 225°`) | Unambiguous (high backlobe `-1.0 dB`) |
| 4 (even) | `0.3536` | `0.5000` | `4.35 cm` | `2.05 cm` | **`1.0000`** (`45° ↔ 225°`) | **Exact rank-1 ambiguity threshold** |
| **4 (SeeFi)** | **`0.4200`** | **`0.5940`** | **`5.17 cm`** | **`2.43 cm`** | **`1.0000`** (`12.3° ↔ 257.7°`) | **4 isolated rank-1 twin pairs** |
| 5 (odd) | `0.3500` | `0.4114` | `4.31 cm` | `2.03 cm` | `0.4996` (`36° ↔ 216°`) | Unambiguous (`-6.03 dB` max sidelobe) |
| **5 (KrakenSDR)** | **`0.4200`** | **`0.4937`** | **`5.17 cm`** | **`2.43 cm`** | **`0.5984`** (`0° ↔ 180°`) | **Unambiguous 360° (`-4.46 dB` sidelobe)** |
| 5 (odd) | `0.5000` | `0.5878` | `6.15 cm` | `2.89 cm` | `0.7720` (`0° ↔ 180°`) | Unambiguous (`-2.25 dB` sidelobe) |

**Architectural takeaway for SeeFi:** Upgrading the live coherent UCA mode from $M = 4$ to **$M = 5$ at $R = 0.42\lambda$** ($d_{\text{chord}} = 0.4937\lambda \approx \lambda/2$, matching KrakenSDR hardware) simultaneously increases degrees of freedom ($D_{\max} = 4$ vs. $3$), lowers peak manifold sidelobes from `0 dB` (exact ambiguity!) to `-4.46 dB`, and only lifts the pure-Rust Jacobi eigensolver from $8 \times 8$ to $10 \times 10$. If a 4-element UCA must be used physically, its electrical radius should be capped at $R \le 0.33\lambda$ (or directional/cardioid elements employed to break symmetry).

### 1.4 UCA Phase-Mode Excitation (Mathews & Zoltowski 1994)

Unlike a ULA, the element-space UCA steering vector $\mathbf{a}_{\text{UCA}}(\theta, \phi)$ is **not** Vandermonde—so polynomial Root-MUSIC, shift-invariant ESPRIT, and Forward–Backward Spatial Smoothing (FBSS) cannot be applied directly in element space. Mathews & Zoltowski (1994) resolved this limitation by transforming the UCA into **phase-mode beamspace**, where the array behaves like a virtual ULA with exact Vandermonde structure.

Start from the continuous circular aperture excited by the $m$-th spatial harmonic $e^{j m \gamma}$ ($\gamma \in [0, 2\pi)$). By the **Jacobi–Anger identity**, a plane wave arriving from $(\theta, \phi)$ excites phase mode $m \in \mathbb{Z}$ with exact far-field pattern

$$f_m(\theta, \phi) = \frac{1}{2\pi}\int_0^{2\pi} e^{j m \gamma}\, e^{j \zeta \cos(\theta - \gamma)}\,d\gamma = j^m J_m(\zeta)\, e^{j m \theta}, \qquad \zeta = k R \cos\phi,$$

where $J_m(\cdot)$ is the $m$-th order Bessel function of the first kind. Sampling this continuous circle at $M$ discrete elements $\phi_n = 2\pi n / M$ with normalized DFT weights $\mathbf{w}_m^H = \frac{1}{M}\bigl[1,\ e^{j m \frac{2\pi}{M}},\ \dots,\ e^{j m \frac{2\pi(M-1)}{M}}\bigr]$ yields the discrete phase-mode pattern

$$f_m^{(d)}(\theta, \phi) = \mathbf{w}_m^H \mathbf{a}_{\text{UCA}}(\theta, \phi) = j^m J_m(\zeta)\, e^{j m \theta} + \underbrace{\sum_{q=1}^{\infty} \Bigl( j^{g_q^+} J_{g_q^+}(\zeta) e^{-j g_q^+ \theta} + j^{g_q^-} J_{g_q^-}(\zeta) e^{+j g_q^- \theta} \Bigr)}_{\text{spatial mode-aliasing residual } \varepsilon_m(\theta, \phi)},$$

where $g_q^+ = qM - m$ and $g_q^- = qM + m$. Because $|J_\nu(\zeta)|$ decays super-exponentially once $|\nu| > \zeta$ (specifically $J_\nu(\zeta) \sim \frac{1}{\sqrt{2\pi \nu}}(e\zeta / 2\nu)^\nu$), choosing the maximum excited phase-mode order $H \le \lfloor \zeta \rfloor$ with $M > 2H$ renders the aliasing residual $\varepsilon_m$ negligible!

Stacking the $2H + 1$ phase-mode beamformers into the unitary DFT beamspace matrix $\mathbf{F}_e^H \in \mathbb{C}^{(2H+1) \times M}$ and pre-multiplying by the diagonal Bessel/phase equalizer $\mathbf{C}_v = \operatorname{diag}\!\bigl(j^{-m} J_m(\zeta)^{-1}\bigr)_{m=-H}^{H}$ (or keeping symmetric conjugate-centrosymmetric weights $\mathbf{W}_r^H = \mathbf{F}_r^H \mathbf{C}_v \mathbf{F}_e^H$ to form **real beamspace** as in UCA-RB-MUSIC and UCA-ESPRIT; Mathews & Zoltowski 1994) produces a **virtual Vandermonde steering vector**:

$$\mathbf{a}_v(\theta) = \mathbf{C}_v \mathbf{F}_e^H \mathbf{a}_{\text{UCA}}(\theta, 0) \approx \begin{bmatrix} e^{-j H\theta} & \cdots & e^{-j\theta} & 1 & e^{+j\theta} & \cdots & e^{+j H\theta} \end{bmatrix}^T \in \mathbb{C}^{2H+1}.$$

**The Bessel Null Trap ($J_m(kR) = 0$):** Because $\mathbf{C}_v$ divides by $J_m(kR)$ (or equivalently because phase mode $m$ carries amplitude $|J_m(kR)|$), any electrical radius near a root of $J_m$ **destroys SNR in mode $m$** and amplifies sensor noise arbitrarily! Evaluating exact Bessel mode gains around SeeFi's operating radius:

| $R/\lambda$ | $kR$ (rad) | $J_0(kR)$ | $J_1(kR)$ | $J_2(kR)$ | $J_3(kR)$ | $J_4(kR)$ | Phase-Mode Health ($H = 2$) |
|---:|---:|---:|---:|---:|---:|---:|---|
| `0.3000` | `1.8850` | `+0.2906` | `+0.5815` | `+0.3264` | `+0.1112` | `+0.0274` | Healthy ($m \in \{-2..2\}$ well-conditioned) |
| `0.3536` | `2.2217` | `+0.0983` | `+0.5528` | `+0.3993` | `+0.1661` | `+0.0493` | Mode $0$ weakening ($-20\text{ dB}$) |
| **`0.3827`** | **`2.4048`** | **`0.0000`** | `+0.5192` | `+0.4317` | `+0.1990` | `+0.0647` | **Singular! $J_0(kR) = 0$ destroys mode $m=0$** |
| **`0.4200`** | **`2.6389`** | **`-0.1149`** | **`+0.4598`** | **`+0.4634`** | `+0.2426` | `+0.0882` | **Avoids $J_0$ root; strong $m=\pm 1, \pm 2$** |
| `0.5000` | `3.1416` | `-0.3042` | `+0.2846` | `+0.4854` | `+0.3335` | `+0.1514` | Strong $m = 0, \pm 2$; higher aliasing for small $M$ |

Notice the physical beauty of $R = 0.42\lambda$ with $M = 5$: it steers cleanly past the first Bessel zero $R = 0.3827\lambda$, supports $2H + 1 = 5$ phase modes ($H = 2$, $m \in \{-2, -1, 0, +1, +2\}$) with $d_{\text{chord}} = 0.494\lambda$, though note that for $M = 5$ the $q = 1$ aliasing terms $J_{5-2} = J_3 = 0.2426$ and $J_{5-1} = J_4 = 0.0882$ are non-negligible—so $M = 5$ should use **exact element-space MUSIC** for uncorrelated sources and **regularized phase-mode weighting** (or $M \ge 7$ elements) when high-precision UCA-ESPRIT / beamspace FBSS is desired!

### 1.5 2D Planar Arrays (URA & L-Shaped)

To resolve **both** azimuth $\theta$ and elevation $\phi$ unambiguously without mirror ghosts across a hemisphere (e.g., ceiling-mounted 2D MIMO panels), elements are arranged on a 2D planar lattice $\mathbf{r}_{m_x, m_y} = [m_x d_x,\ m_y d_y,\ 0]^T$ ($0 \le m_x < M_x$, $0 \le m_y < M_y$). Transforming to **direction cosines**

$$u := \cos\phi\cos\theta, \qquad v := \cos\phi\sin\theta, \qquad u^2 + v^2 = \cos^2\phi \le 1,$$

the $M_x M_y$-element Uniform Rectangular Array (URA) steering vector factors identically as a **Kronecker product** of two 1D ULA manifolds:

$$\mathbf{a}_{\text{URA}}(u, v) = \mathbf{a}_y(v) \otimes \mathbf{a}_x(u), \qquad [\mathbf{a}_x(u)]_{m_x} = e^{j \frac{2\pi d_x}{\lambda} m_x u}, \qquad [\mathbf{a}_y(v)]_{m_y} = e^{j \frac{2\pi d_y}{\lambda} m_y v}.$$

- **Visible region:** Physical waves lie inside the unit disk $u^2 + v^2 \le 1$; grating lobes are excluded across the full hemisphere iff $d_x \le \lambda/2$ and $d_y \le \lambda/2$.
- **Hemisphere mirror:** A flat planar array still exhibits reflection symmetry across its own plane ($\phi \leftrightarrow -\phi$, since $u, v$ depend on $\cos\phi = \cos(-\phi)$), which is harmless on a ceiling-mounted panel backed by a ground plane (all emitters satisfy $\phi < 0$).
- **Hardware scaling cost:** An $M_x \times M_y$ URA requires $M_x M_y$ coherent RF chains (e.g., $4 \times 4 = 16$ channels), whereas an **L-shaped array** ($M_x + M_y - 1$ elements) achieves the same 2D aperture with linear channel count at the price of pairing ambiguity between $\hat{u}_d$ and $\hat{v}_d$ across multiple emitters.

### 1.6 Mutual Coupling Calibration Matrices

In real RF arrays with $d \approx 0.4\lambda$–$0.5\lambda$, current induced on antenna element $m$ radiates secondary fields that induce open-circuit voltages on neighboring elements $n \neq m$. Modeling the $M$-port antenna network by its mutual impedance matrix $\mathbf{Z}_A \in \mathbb{C}^{M \times M}$ terminated in identical receiver load impedances $Z_L$ (typically $50\ \Omega$; Gupta & Ksienski 1983; Friedlander & Weiss 1991), the actually measured terminal voltage vector $\mathbf{x}_{\text{meas}}(t)$ is related to the ideal isolated-element manifold $\mathbf{a}(\theta, \phi)$ by a **linear mutual-coupling matrix** $\mathbf{C} \in \mathbb{C}^{M \times M}$:

$$\mathbf{x}_{\text{meas}}(t) = \mathbf{C}\,\mathbf{A}(\boldsymbol{\theta}, \boldsymbol{\phi})\,\mathbf{s}(t) + \mathbf{n}(t), \qquad \mathbf{C} = Z_L\,(Z_L \mathbf{I}_M + \mathbf{Z}_A)^{-1} \approx \mathbf{I}_M - \frac{1}{Z_L + Z_{A,00}} \mathbf{Z}_{A,\text{off}}.$$

Crucially, array symmetry sharply reduces the number of unknown complex coupling coefficients:
- **ULA:** $\mathbf{C}$ is **symmetric banded Toeplitz** ($C_{mn} = c_{|m-n|}$, with $c_0 = 1$ and $c_p \approx 0$ for $p > P_c$, typically $P_c = 2$–$3$ complex scalars).
- **UCA:** Rotational invariance forces $\mathbf{C}$ to be **symmetric circulant** ($C_{mn} = c_{\min(|m-n|,\, M - |m-n|)}$)! For a 5-element KrakenSDR UCA, the entire $5 \times 5$ mutual-coupling matrix is governed by only **two** complex numbers $(c_1, c_2)$:

$$\mathbf{C}_{\text{UCA-5}} = \begin{bmatrix} 1 & c_1 & c_2 & c_2 & c_1 \\ c_1 & 1 & c_1 & c_2 & c_2 \\ c_2 & c_1 & 1 & c_1 & c_2 \\ c_2 & c_2 & c_1 & 1 & c_1 \\ c_1 & c_2 & c_2 & c_1 & 1 \end{bmatrix}.$$

Because every circulant matrix is **diagonalized by the DFT matrix $\mathbf{F}_e$**, mutual coupling on a UCA acts as a pure *scalar gain/phase multiplier* on each Mathews–Zoltowski phase mode! Conversely, if $\mathbf{C}$ is ignored in element-space MUSIC ($\mathbf{a}(\theta)$ used instead of $\mathbf{C}\mathbf{a}(\theta)$), typical half-wavelength dipole coupling ($|c_1| \approx 0.15$–$0.30$, i.e. $-16$ to $-10\text{ dB}$ port-to-port isolation $S_{21}$) bends the array manifold off the true signal subspace, causing **$3^\circ$–$15^\circ$ systematic AoA bias** and collapsing weak secondary peaks into the noise floor. Measuring $\mathbf{S}$-parameters on a VNA (yielding $\mathbf{Z}_A = Z_0(\mathbf{I} + \mathbf{S})(\mathbf{I} - \mathbf{S})^{-1}$) or running Friedlander–Weiss (1991) alternating blind self-calibration with known calibration beacons restores full super-resolution accuracy.

---

## 2. Subspace Direction Finding & Super-Resolution AoA

Given $K$ baseband snapshots $\mathbf{X} = [\mathbf{x}_1, \dots, \mathbf{x}_K] \in \mathbb{C}^{M \times K}$ obeying $\mathbf{x}_k = \mathbf{A}(\boldsymbol{\theta})\mathbf{s}_k + \mathbf{n}_k$ with spatially white noise $\mathbf{n}_k \sim \mathcal{CN}(\mathbf{0}, \sigma^2 \mathbf{I}_M)$ and $D < M$ emitters, the sufficient statistic for Gaussian stationary sources is the Hermitian **sample covariance matrix**:

$$\hat{\mathbf{R}} = \frac{1}{K}\mathbf{X}\mathbf{X}^H = \frac{1}{K}\sum_{k=1}^{K} \mathbf{x}_k \mathbf{x}_k^H \in \mathbb{C}^{M \times M}, \qquad K\hat{\mathbf{R}} \sim \mathcal{CW}_M(K, \mathbf{R}),$$

where $\mathcal{CW}_M$ denotes the complex Wishart distribution with population covariance $\mathbf{R} = \mathbf{A}\mathbf{P}\mathbf{A}^H + \sigma^2 \mathbf{I}_M$ and $\mathbf{P} = \mathbb{E}[\mathbf{s}_k \mathbf{s}_k^H] \in \mathbb{C}^{D \times D}$.

### 2.1 Bartlett vs. Capon MVDR vs. Schmidt (1986) MUSIC

Three classical spatial spectral estimators represent an ascending hierarchy of parametric structure and resolution:

1. **Bartlett (Delay-and-Sum / Conventional Beamformer):** Maximizes output power $\mathbf{w}^H \hat{\mathbf{R}} \mathbf{w}$ subject to $\|\mathbf{w}\|_2 = 1$, yielding matched-filter weights $\mathbf{w}_{\text{B}}(\theta) = \mathbf{a}(\theta)/\|\mathbf{a}(\theta)\|_2$ and spatial power spectrum

   $$P_{\text{Bartlett}}(\theta) = \frac{\mathbf{a}(\theta)^H \hat{\mathbf{R}}\,\mathbf{a}(\theta)}{\mathbf{a}(\theta)^H \mathbf{a}(\theta)}.$$

   Bartlett is statistically robust to model mismatch, coherent multipath, and colored noise—and outputs **honest physical spatial power**—but is rigidly bottlenecked by the **Rayleigh resolution limit** ($\Delta\theta \gtrsim \lambda / D_{\text{ap}}$, roughly $30^\circ$–$60^\circ$ for a 4- or 5-element compact array).

2. **Capon Minimum Variance Distortionless Response (MVDR; Capon 1969):** Minimizes total output interference-plus-noise power $\mathbf{w}^H \hat{\mathbf{R}} \mathbf{w}$ subject to unity gain toward the look direction $\mathbf{w}^H \mathbf{a}(\theta) = 1$. By Lagrange multipliers, $\mathbf{w}_{\text{MVDR}}(\theta) = \frac{\hat{\mathbf{R}}^{-1}\mathbf{a}(\theta)}{\mathbf{a}(\theta)^H \hat{\mathbf{R}}^{-1}\mathbf{a}(\theta)}$, giving

   $$P_{\text{MVDR}}(\theta) = \frac{1}{\mathbf{a}(\theta)^H \hat{\mathbf{R}}^{-1} \mathbf{a}(\theta)}.$$

   Capon adaptively steers deep nulls toward interfering emitters, sharpening resolution by $\sim 2\times$–$3\times$ over Bartlett without needing to know $D$, **provided** $K \ge M$ (so $\hat{\mathbf{R}}$ is invertible; practical rule $K \ge 2M$ for $< 3\text{ dB}$ Reed–Mallett–Brennan SNR loss, or diagonal loading $\hat{\mathbf{R}} + \delta \mathbf{I}$). However, Capon suffers severe **signal self-cancellation** under coherent multipath or steering-vector mismatch!

3. **Schmidt (1986) MUSIC (Multiple Signal Classification):** Exploits the exact orthogonal decomposition $\mathbf{R} = \mathbf{E}_S \boldsymbol{\Lambda}_S \mathbf{E}_S^H + \mathbf{E}_N \boldsymbol{\Lambda}_N \mathbf{E}_N^H$, where $\mathbf{E}_S \in \mathbb{C}^{M \times D}$ spans $\operatorname{col}(\mathbf{A})$ and $\mathbf{E}_N \in \mathbb{C}^{M \times (M-D)}$ spans the noise subspace corresponding to the $M - D$ smallest eigenvalues $\lambda_{D+1} = \dots = \lambda_M = \sigma^2$. Because $\mathbf{E}_N^H \mathbf{a}(\theta_d) = \mathbf{0}$ for every true emitter $d \in \{1, \dots, D\}$ (provided $\operatorname{rank}(\mathbf{P}) = D$), the **MUSIC pseudospectrum** is

   $$P_{\text{MUSIC}}(\theta) = \frac{\mathbf{a}(\theta)^H \mathbf{a}(\theta)}{\mathbf{a}(\theta)^H \hat{\mathbf{E}}_N \hat{\mathbf{E}}_N^H \mathbf{a}(\theta)} = \frac{\|\mathbf{a}(\theta)\|_2^2}{\|\hat{\mathbf{E}}_N^H \mathbf{a}(\theta)\|_2^2}.$$

   For unit-magnitude steering elements ($|a_m(\theta)| = 1$), $\|\mathbf{a}(\theta)\|_2^2 = M$ is constant and drops out up to a constant offset (as in [`localize.rs`](../../crates/seefi-core/src/localize.rs#L448), which computes `1.0 / proj_sq.max(1e-9)`). Writing $\hat{\mathbf{R}}^{-1} = \hat{\mathbf{E}}_S \hat{\boldsymbol{\Lambda}}_S^{-1} \hat{\mathbf{E}}_S^H + \hat{\mathbf{E}}_N \hat{\boldsymbol{\Lambda}}_N^{-1} \hat{\mathbf{E}}_N^H$ reveals that **Capon MVDR is a weighted blend of signal and noise subspaces**, whereas **MUSIC sets signal-subspace weights identically to zero**—achieving asymptotic super-resolution well below the Rayleigh limit as $K \cdot \text{SNR} \to \infty$ (Stoica & Nehorai 1989).

| Estimator | Needs Source Count $D$? | Output Quantity | Resolution Limit | Coherent Multipath Behavior | Failure Mode |
|---|---|---|---|---|---|
| **Bartlett** | No | Physical spatial power | Rayleigh ($\sim \lambda / D_{\text{ap}}$) | Graceful (merges/biases peaks) | Cannot separate closely spaced emitters |
| **Capon MVDR** | No | Adaptive power density | Sub-Rayleigh ($\sim \frac{1}{2}$–$\frac{1}{3}$ Rayleigh) | Signal self-cancellation | Singular if $K < M$; fragile to steering mismatch |
| **MUSIC** | **Yes** ($D < M$) | **Pseudospectrum** (not PSD!) | Super-resolution (asymptotic CRLB for 1 source) | **Total rank collapse** without FBSS | Subspace swap cliff; model-order over/under-fit |
| **Root-MUSIC** | **Yes** ($D < M$) | Exact angles $\hat{\theta}_d$ | Lower threshold SNR than spectral MUSIC | Total rank collapse without FBSS | Requires Vandermonde (ULA or phase-mode UCA) |
| **ESPRIT** | **Yes** ($D < M$) | Exact angles $\hat{\theta}_d$ | Closed-form; no peak-search grid quantization | Total rank collapse without FBSS | Requires shift-invariant doublet / phase-mode UCA |

> **Units Honesty Invariant:** As emphasized in [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md) and [visual-direction.md](../visual-direction.md), $10\log_{10} P_{\text{MUSIC}}(\theta)$ measures inverse subspace-projection distance, **never** physical power in `dBm` or `dBFS`. SeeFi's `MusicSpectrum::spectrum_db` normalizes the pseudospectrum onto a `[0, 24] dB` relative peak scale strictly for angular bearing contrast, separate from emitter power `tx_dbm`.

### 2.2 Root-MUSIC and ESPRIT (Roy & Kailath 1989)

Spectral MUSIC evaluates $P_{\text{MUSIC}}(\theta)$ on a discrete angular grid (e.g., `360` bins at `1°` spacing in `localize.rs`, incurring uniform grid quantization RMSE $1^\circ / \sqrt{12} = 0.289^\circ$ unless refined by parabolic interpolation or Newton search). Two algebraic descendants eliminate grid search altogether whenever the steering manifold is Vandermonde (either natively on a ULA or virtually in Mathews–Zoltowski UCA phase-mode beamspace):

#### Root-MUSIC (Barabell 1983)

Setting $z = e^{j\psi}$ with $\mathbf{a}(z) = [1, z, \dots, z^{M-1}]^T$, the MUSIC null-spectrum denominator $\mathbf{a}(z^{-1})^T \hat{\mathbf{E}}_N \hat{\mathbf{E}}_N^H \mathbf{a}(z)$ defines a conjugate-reciprocal Laurent polynomial of degree $2(M - 1)$:

$$Q(z) := \sum_{p=-(M-1)}^{M-1} c_p\, z^p = 0, \qquad c_p = \sum_{m - n = p} \bigl[\hat{\mathbf{E}}_N \hat{\mathbf{E}}_N^H\bigr]_{m,n}.$$

Because $Q(z) = 0 \iff Q(1/z^*) = 0$, the $2(M-1)$ roots come in conjugate-reciprocal pairs $(z_r, 1/z_r^*)$. The $D$ true emitters correspond to the $D$ roots **strictly inside the unit circle ($|z_r| < 1$) closest to $|z| = 1$**, yielding closed-form bearings $\hat{\psi}_d = \arg(z_d)$. Remarkably, Root-MUSIC enjoys a **lower SNR resolution threshold** than spectral MUSIC: even when radial root drift blurs two closely spaced spectral peaks into a single merged ridge on the unit circle, the two distinct angular root phases $\arg(z_1), \arg(z_2)$ often remain cleanly separated!

#### LS-ESPRIT, TLS-ESPRIT, and UCA-ESPRIT (Roy & Kailath 1989; Mathews & Zoltowski 1994)

Consider two identical, translationally displaced subarrays of size $M_{\text{sub}}$ with selection matrices $\mathbf{J}_1, \mathbf{J}_2 \in \mathbb{R}^{M_{\text{sub}} \times M}$ (for a ULA, $\mathbf{J}_1 = [\mathbf{I}_{M-1},\,\mathbf{0}]$ and $\mathbf{J}_2 = [\mathbf{0},\,\mathbf{I}_{M-1}]$) separated by baseline vector $\boldsymbol{\Delta}$. Their steering matrices satisfy the **rotational invariance**

$$\mathbf{J}_2 \mathbf{A} = \mathbf{J}_1 \mathbf{A}\,\boldsymbol{\Phi}, \qquad \boldsymbol{\Phi} = \operatorname{diag}\!\left(e^{j\psi_1}, \dots, e^{j\psi_D}\right).$$

Since $\operatorname{col}(\mathbf{E}_S) = \operatorname{col}(\mathbf{A})$, there exists an invertible $D \times D$ matrix $\mathbf{T}$ such that $\mathbf{E}_S = \mathbf{A}\mathbf{T}$, whence $\mathbf{E}_2 := \mathbf{J}_2 \mathbf{E}_S = \mathbf{E}_1 \boldsymbol{\Psi}$ with $\mathbf{E}_1 := \mathbf{J}_1 \mathbf{E}_S$ and $\boldsymbol{\Psi} := \mathbf{T}^{-1}\boldsymbol{\Phi}\mathbf{T}$. Because $\boldsymbol{\Psi}$ is similar to $\boldsymbol{\Phi}$, its eigenvalues $\{\mu_d\}_{d=1}^D$ equal $\{e^{j\psi_d}\}_{d=1}^D$!

In finite snapshots, $\hat{\mathbf{E}}_1$ and $\hat{\mathbf{E}}_2$ are **both** perturbed by noise:
- **LS-ESPRIT** solves $\hat{\boldsymbol{\Psi}}_{\text{LS}} = (\hat{\mathbf{E}}_1^H \hat{\mathbf{E}}_1)^{-1} \hat{\mathbf{E}}_1^H \hat{\mathbf{E}}_2$ (asymmetric errors-in-variables attenuation bias at low SNR).
- **TLS-ESPRIT (Total Least Squares)** forms the $2D \times 2D$ Gram matrix $[\hat{\mathbf{E}}_1,\ \hat{\mathbf{E}}_2]^H [\hat{\mathbf{E}}_1,\ \hat{\mathbf{E}}_2] = \mathbf{V}\boldsymbol{\Sigma}\mathbf{V}^H$, partitions the trailing $D$ right singular vectors $\mathbf{V}_{2D \times D} = \begin{bmatrix} \mathbf{V}_{12} \\ \mathbf{V}_{22} \end{bmatrix}$, and extracts $\hat{\boldsymbol{\Psi}}_{\text{TLS}} = -\mathbf{V}_{12}\mathbf{V}_{22}^{-1}$.
- **UCA-ESPRIT** (Mathews & Zoltowski 1994) applies the exact Bessel recurrence relation $J_{m-1}(\zeta) + J_{m+1}(\zeta) = \frac{2m}{\zeta} J_m(\zeta)$ inside real phase-mode beamspace, yielding a **closed-form 2D azimuth-and-elevation** estimator whose complex eigenvalues $\mu_d = \cos\phi_d\,e^{j\theta_d}$ return *both* azimuth $\hat{\theta}_d = \arg(\mu_d)$ and elevation $\hat{\phi}_d = \arccos(|\mu_d|)$ automatically paired without any 2D search!

### 2.3 Model-Order Selection for Unknown Source Count $D$: AIC, MDL, and Colored-Noise Reality

Both MUSIC and ESPRIT collapse if $D$ is misestimated: underestimating ($\hat{D} < D$) leaks true signal eigenvectors into $\hat{\mathbf{E}}_N$ and erases emitters, while overestimating ($\hat{D} > D$) shrinks $\hat{\mathbf{E}}_N$ and inflates variance (or spawns spurious roots in Root-MUSIC/ESPRIT).

Given ordered sample eigenvalues $\hat{\lambda}_1 \ge \hat{\lambda}_2 \ge \dots \ge \hat{\lambda}_M > 0$ of $\hat{\mathbf{R}}$ from $K$ snapshots, Wax & Kailath (1985) derived the Gaussian profile log-likelihood ratio testing whether the trailing $M - d$ eigenvalues are equal (sphericity of the isotropic white noise floor $\sigma^2 \mathbf{I}_M$):

$$\mathcal{L}(d) := -K(M - d)\ln\!\left(\frac{\left(\prod_{i=d+1}^M \hat{\lambda}_i\right)^{1/(M-d)}}{\frac{1}{M-d}\sum_{i=d+1}^M \hat{\lambda}_i}\right) \ge 0,$$

with equality $\mathcal{L}(d) = 0$ iff $\hat{\lambda}_{d+1} = \dots = \hat{\lambda}_M$ (by AM–GM). Counting the $d(2M - d)$ real free parameters of a rank-$d$ Hermitian signal covariance plus one noise variance yields the **Akaike Information Criterion (AIC)** and **Minimum Description Length (MDL)**:

$$\operatorname{AIC}(d) = 2\,\mathcal{L}(d) + 2\,d(2M - d), \qquad \operatorname{MDL}(d) = \mathcal{L}(d) + \frac{1}{2}\,d(2M - d)\ln K,$$

$$\hat{D}_{\text{MDL}} = \arg\min_{d \in \{0, 1, \dots, M-1\}} \operatorname{MDL}(d).$$

- **Consistency contrast:** As $K \to \infty$ under exact isotropic white noise, $\hat{D}_{\text{MDL}} \to D$ **almost surely** (strongly consistent), whereas $\hat{D}_{\text{AIC}}$ retains a nonzero asymptotic probability of overestimating $D$ because its penalty $2d(2M-d)$ fails to grow with $K$. Conversely, at low $K \cdot \text{SNR}$, MDL is conservative and can under-detect weak emitters near the BBP random-matrix threshold ([Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md)).
- **Colored-noise breakdown (mandatory engineering guard):** As proved in [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md), any receiver channel-gain imbalance, uncalibrated mutual coupling, adjacent-channel leakage, or diffuse indoor clutter makes $\mathbf{R}_n \neq \sigma^2 \mathbf{I}_M$, driving $\hat{D}_{\text{MDL}} \to M - 1$ as $K$ increases. Before invoking MDL on live SDR hardware, SeeFi **must pre-whiten** $\hat{\mathbf{R}}_{\text{white}} = \hat{\mathbf{R}}_n^{-1/2}\hat{\mathbf{R}}\hat{\mathbf{R}}_n^{-1/2}$ using a quiescent/calibration noise covariance $\hat{\mathbf{R}}_n$, and abstain (`unavailable`) whenever the trailing eigenvalue spread fails a Tracy–Widom / Marchenko–Pastur sphericity check ([Monograph 04](04-statistical-detection-and-evaluation.md)).

### 2.4 Exact Algebraic Proof of the $2M \times 2M$ Real-Symmetric Hermitian Lift (SeeFi's Zero-Dep Jacobi Solver)

SeeFi enforces a strict **`0` external crates, `#![forbid(unsafe_code)]`** invariant in `seefi-core` ([Monograph 10](10-language-stack-and-minimal-dependency-architecture.md)), deliberately avoiding C/Fortran LAPACK (`zheev`) and heavy linear-algebra dependency trees. To diagonalize the complex $4 \times 4$ Hermitian sample covariance $\hat{\mathbf{R}} = \mathbf{A} + j\mathbf{B} \in \mathbb{C}^{M \times M}$ (where $\mathbf{A} = \operatorname{Re}\hat{\mathbf{R}}$ and $\mathbf{B} = \operatorname{Im}\hat{\mathbf{R}}$), [`compute_uca_music_spectrum`](../../crates/seefi-core/src/localize.rs#L411-L454) constructs the **$2M \times 2M$ real block matrix**

$$\widetilde{\mathbf{R}} := \begin{bmatrix} \mathbf{A} & -\mathbf{B} \\ \mathbf{B} & \mathbf{A} \end{bmatrix} \in \mathbb{R}^{2M \times 2M}$$

and applies a pure-Rust real symmetric Jacobi eigensolver (`jacobi_sym_8x8`). We now prove rigorously that this lift is **algebraically exact**—including the subtle non-obvious fact that evaluating the quadratic projection over *any* real orthonormal eigenbasis returned by Jacobi (without explicitly pairing complex-conjugate vectors) reproduces the complex MUSIC denominator identically!

**Theorem 2.1 (Exact Spectral and Subspace Equivalence of the Real-Symmetric Hermitian Lift).**
*Let $\mathbf{R} = \mathbf{A} + j\mathbf{B} \in \mathbb{C}^{M \times M}$ be Hermitian ($\mathbf{R}^H = \mathbf{R}$) with eigenvalues $\lambda_1 \ge \lambda_2 \ge \dots \ge \lambda_M \in \mathbb{R}$ and orthonormal complex eigenvectors $\mathbf{u}_k = \mathbf{p}_k + j\mathbf{q}_k \in \mathbb{C}^M$ ($\mathbf{p}_k, \mathbf{q}_k \in \mathbb{R}^M$). Define the real isomorphism $\iota: \mathbb{C}^M \to \mathbb{R}^{2M}$ by $\iota(\mathbf{p} + j\mathbf{q}) := \begin{bmatrix} \mathbf{p} \\ \mathbf{q} \end{bmatrix}$ and the symplectic $90^\circ$ rotation $\mathbf{J}_{2M} := \begin{bmatrix} \mathbf{0} & -\mathbf{I}_M \\ \mathbf{I}_M & \mathbf{0} \end{bmatrix}$. Then:*

1. ***Symmetry:*** $\widetilde{\mathbf{R}}$ is real symmetric ($\widetilde{\mathbf{R}}^T = \widetilde{\mathbf{R}}$).
2. ***Exact doubled spectrum:*** Every eigenvalue $\lambda_k$ of $\mathbf{R}$ appears in $\widetilde{\mathbf{R}}$ with **double multiplicity**, with paired orthonormal real eigenvectors

   $$\tilde{\mathbf{u}}_k^{(1)} := \iota(\mathbf{u}_k) = \begin{bmatrix} \mathbf{p}_k \\ \mathbf{q}_k \end{bmatrix}, \qquad \tilde{\mathbf{u}}_k^{(2)} := \iota(j\mathbf{u}_k) = \mathbf{J}_{2M}\tilde{\mathbf{u}}_k^{(1)} = \begin{bmatrix} -\mathbf{q}_k \\ \mathbf{p}_k \end{bmatrix}.$$

3. ***Basis-invariant MUSIC projection identity:*** Whenever there is a strict spectral gap $\lambda_D > \lambda_{D+1}$, let $\widetilde{\mathbf{E}}_N \in \mathbb{R}^{2M \times 2(M-D)}$ contain **any** orthonormal basis of the lowest $2(M - D)$ real eigenvectors of $\widetilde{\mathbf{R}}$ (regardless of arbitrary orthogonal mixing inside degenerate eigenspaces by Jacobi rotations!). Then for every complex steering vector $\mathbf{a} \in \mathbb{C}^M$ with real lift $\tilde{\mathbf{a}} = \iota(\mathbf{a}) \in \mathbb{R}^{2M}$,

   $$\bigl\|\widetilde{\mathbf{E}}_N^T \tilde{\mathbf{a}}\bigr\|_2^2 \equiv \bigl\|\mathbf{E}_N^H \mathbf{a}\bigr\|_2^2.$$

**Proof.**
*(1) Symmetry:* Hermiticity $\mathbf{R}^H = (\mathbf{A} + j\mathbf{B})^H = \mathbf{A}^T - j\mathbf{B}^T = \mathbf{A} + j\mathbf{B}$ implies $\mathbf{A}^T = \mathbf{A}$ (symmetric) and $\mathbf{B}^T = -\mathbf{B}$ (skew-symmetric). Taking the block transpose:

$$\widetilde{\mathbf{R}}^T = \begin{bmatrix} \mathbf{A}^T & \mathbf{B}^T \\ -\mathbf{B}^T & \mathbf{A}^T \end{bmatrix} = \begin{bmatrix} \mathbf{A} & -\mathbf{B} \\ \mathbf{B} & \mathbf{A} \end{bmatrix} = \widetilde{\mathbf{R}}.$$

*(2) Exact doubled spectrum and orthonormality:* Expanding $\mathbf{R}\mathbf{u}_k = \lambda_k \mathbf{u}_k$ into real and imaginary parts gives $\mathbf{A}\mathbf{p}_k - \mathbf{B}\mathbf{q}_k = \lambda_k \mathbf{p}_k$ and $\mathbf{B}\mathbf{p}_k + \mathbf{A}\mathbf{q}_k = \lambda_k \mathbf{q}_k$, which is precisely $\widetilde{\mathbf{R}}\,\tilde{\mathbf{u}}_k^{(1)} = \lambda_k \tilde{\mathbf{u}}_k^{(1)}$. Moreover, $\widetilde{\mathbf{R}}$ commutes with $\mathbf{J}_{2M}$:

$$\widetilde{\mathbf{R}}\mathbf{J}_{2M} = \begin{bmatrix} -\mathbf{B} & -\mathbf{A} \\ \mathbf{A} & -\mathbf{B} \end{bmatrix} = \mathbf{J}_{2M}\widetilde{\mathbf{R}},$$

so $\widetilde{\mathbf{R}}\,\tilde{\mathbf{u}}_k^{(2)} = \widetilde{\mathbf{R}}\mathbf{J}_{2M}\tilde{\mathbf{u}}_k^{(1)} = \mathbf{J}_{2M}(\lambda_k \tilde{\mathbf{u}}_k^{(1)}) = \lambda_k \tilde{\mathbf{u}}_k^{(2)}$. To verify orthonormality across all $2M$ vectors, note that for any $\mathbf{u}_k, \mathbf{u}_\ell \in \mathbb{C}^M$:

$$\bigl(\tilde{\mathbf{u}}_k^{(1)}\bigr)^T \tilde{\mathbf{u}}_\ell^{(1)} = \mathbf{p}_k^T \mathbf{p}_\ell + \mathbf{q}_k^T \mathbf{q}_\ell = \operatorname{Re}(\mathbf{u}_k^H \mathbf{u}_\ell) = \delta_{k\ell},$$

$$\bigl(\tilde{\mathbf{u}}_k^{(2)}\bigr)^T \tilde{\mathbf{u}}_\ell^{(1)} = -\mathbf{q}_k^T \mathbf{p}_\ell + \mathbf{p}_k^T \mathbf{q}_\ell = \operatorname{Im}(\mathbf{u}_k^H \mathbf{u}_\ell) = 0,$$

and since $\mathbf{J}_{2M}^T \mathbf{J}_{2M} = \mathbf{I}_{2M}$, $(\tilde{\mathbf{u}}_k^{(2)})^T \tilde{\mathbf{u}}_\ell^{(2)} = (\tilde{\mathbf{u}}_k^{(1)})^T \tilde{\mathbf{u}}_\ell^{(1)} = \delta_{k\ell}$. Thus $\{\tilde{\mathbf{u}}_k^{(1)}, \tilde{\mathbf{u}}_k^{(2)}\}_{k=1}^M$ forms a complete orthonormal eigenbasis of $\mathbb{R}^{2M}$ with eigenvalues $\{\lambda_1, \lambda_1, \dots, \lambda_M, \lambda_M\}$.

*(3) Basis-invariant MUSIC projection identity:* Let $\mathbf{a} = \mathbf{a}_r + j\mathbf{a}_i \in \mathbb{C}^M$ and $\tilde{\mathbf{a}} = \iota(\mathbf{a}) = [\mathbf{a}_r^T,\ \mathbf{a}_i^T]^T$. For any single complex eigenvector $\mathbf{u}_k = \mathbf{p}_k + j\mathbf{q}_k$, the two real inner products extract exact real and imaginary parts of $\mathbf{u}_k^H \mathbf{a}$:

$$\bigl(\tilde{\mathbf{u}}_k^{(1)}\bigr)^T \tilde{\mathbf{a}} = \mathbf{p}_k^T \mathbf{a}_r + \mathbf{q}_k^T \mathbf{a}_i = \operatorname{Re}(\mathbf{u}_k^H \mathbf{a}), \qquad \bigl(\tilde{\mathbf{u}}_k^{(2)}\bigr)^T \tilde{\mathbf{a}} = -\mathbf{q}_k^T \mathbf{a}_r + \mathbf{p}_k^T \mathbf{a}_i = \operatorname{Im}(\mathbf{u}_k^H \mathbf{a}).$$

Squaring and summing immediately recovers the squared complex modulus:

$$\Bigl[\bigl(\tilde{\mathbf{u}}_k^{(1)}\bigr)^T \tilde{\mathbf{a}}\Bigr]^2 + \Bigl[\bigl(\tilde{\mathbf{u}}_k^{(2)}\bigr)^T \tilde{\mathbf{a}}\Bigr]^2 = \bigl[\operatorname{Re}(\mathbf{u}_k^H \mathbf{a})\bigr]^2 + \bigl[\operatorname{Im}(\mathbf{u}_k^H \mathbf{a})\bigr]^2 = |\mathbf{u}_k^H \mathbf{a}|^2.$$

Now let $\widetilde{\mathbf{U}}_N := [\tilde{\mathbf{u}}_{D+1}^{(1)}, \tilde{\mathbf{u}}_{D+1}^{(2)}, \dots, \tilde{\mathbf{u}}_M^{(1)}, \tilde{\mathbf{u}}_M^{(2)}] \in \mathbb{R}^{2M \times 2(M-D)}$. Because $\lambda_D > \lambda_{D+1}$, the real subspace $\mathcal{V}_N := \operatorname{span}(\widetilde{\mathbf{U}}_N)$ is uniquely determined as the invariant eigenspace of the smallest $2(M - D)$ eigenvalues of $\widetilde{\mathbf{R}}$. Any real symmetric eigensolver (including classical Jacobi in `jacobi_sym_8x8`) outputs an orthonormal basis $\widetilde{\mathbf{E}}_N = \widetilde{\mathbf{U}}_N \mathbf{Q}$ for some orthogonal rotation $\mathbf{Q} \in O(2(M-D))$. Since $\mathbf{Q}\mathbf{Q}^T = \mathbf{I}_{2(M-D)}$, the orthogonal projector is strictly basis-invariant:

$$\bigl\|\widetilde{\mathbf{E}}_N^T \tilde{\mathbf{a}}\bigr\|_2^2 = \tilde{\mathbf{a}}^T \widetilde{\mathbf{U}}_N \mathbf{Q} \mathbf{Q}^T \widetilde{\mathbf{U}}_N^T \tilde{\mathbf{a}} = \sum_{k=D+1}^{M} \left( \Bigl[\bigl(\tilde{\mathbf{u}}_k^{(1)}\bigr)^T \tilde{\mathbf{a}}\Bigr]^2 + \Bigl[\bigl(\tilde{\mathbf{u}}_k^{(2)}\bigr)^T \tilde{\mathbf{a}}\Bigr]^2 \right) = \sum_{k=D+1}^{M} |\mathbf{u}_k^H \mathbf{a}|^2 = \bigl\|\mathbf{E}_N^H \mathbf{a}\bigr\|_2^2. \qquad \square$$

**Numerical complexity and implementation verification in `localize.rs`:** Classical Jacobi diagonalization (`jacobi_sym_8x8`, lines 574–630) achieves quadratic asymptotic convergence (Golub & Van Loan 2013, §8.5), requiring at most $5$–$7$ cyclic sweeps ($\lesssim 80$ Givens rotations for $8 \times 8$, $\lesssim 120$ for $10 \times 10$) to drive the maximum off-diagonal element below $10^{-11}$, executing in **$< 15\ \mu\text{s}$** in pure Rust (`f64`) with zero heap allocations! Notice also the subtle engineering guard revealed by Theorem 2.1: if $\hat{\lambda}_D \approx \hat{\lambda}_{D+1}$ (total SNR collapse or subspace swap), splitting the $2M$ sorted real eigenvalues at index `2 * (M - n_src)` could bisect a doubled eigenvalue pair; verifying `evals[order[noise_dim]] - evals[order[noise_dim - 1]] > eps` provides a zero-cost runtime certificate against degenerate boundary splitting!

### 2.5 Why Forward–Backward Spatial Smoothing (FBSS) Is Mandatory for Coherent Indoor Multipath

In free space with independent transmitters (as synthesized in `compute_uca_music_spectrum` lines 383–390, where each source draws an independent complex Gaussian symbol per snapshot), $\mathbf{P} = \mathbb{E}[\mathbf{s}\mathbf{s}^H]$ is diagonal of full rank $D$. **In an indoor room, this assumption fails catastrophically.** A single Wi-Fi transmitter emits one waveform $s_0(t)$, which bounces off walls, ceiling, and floor to arrive at the receiver from $D$ distinct angles $\theta_1, \dots, \theta_D$ as delayed, attenuated copies $s_d(t) = \alpha_d s_0(t - \tau_d)$. Under the narrowband condition ($B \cdot \max|\tau_d - \tau_1| \ll 1$, e.g., $20\text{ MHz}$ indoor multipath with $\Delta\tau \lesssim 15\text{ ns}$), every reflection is **100% coherent** with the direct path: $s_d(t) = \gamma_d s_0(t)$ with $\gamma_d = \alpha_d e^{-j 2\pi f_c \tau_d}$, collapsing the source covariance to **rank 1**:

$$\mathbf{s}_k = \boldsymbol{\gamma}\, s_0(k) \implies \mathbf{P} = \sigma_s^2\,\boldsymbol{\gamma}\boldsymbol{\gamma}^H \implies \operatorname{rank}(\mathbf{A}\mathbf{P}\mathbf{A}^H) = 1 < D.$$

As established in [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md), the signal subspace collapses to the single line $\operatorname{span}(\mathbf{A}\boldsymbol{\gamma})$, no individual steering vector $\mathbf{a}(\theta_d)$ lies in that 1D line when $D \ge 2$, and **element-space MUSIC/ESPRIT fail completely**—either erasing the direct-path peak or merging direct and reflected rays into a single hallucinated angle between them!

#### Forward–Backward Spatial Smoothing (FBSS) Rank Restoration Theorem

For an $M$-element Vandermonde array (ULA or phase-mode UCA), partition the array into $L$ overlapping subarrays of size $M_{\text{sub}} = M - L + 1$, where subarray $\ell \in \{1, \dots, L\}$ spans elements $\{\ell, \dots, \ell + M_{\text{sub}} - 1\}$ with steering matrix $\mathbf{A}_\ell = \mathbf{A}_1 \mathbf{D}^{\ell - 1}$ and $\mathbf{D} = \operatorname{diag}(e^{j\psi_1}, \dots, e^{j\psi_D})$.
- **Forward spatial smoothing** (Shan, Wax, & Kailath 1985) averages the $L$ subarray covariances:

  $$\bar{\mathbf{R}}_f := \frac{1}{L}\sum_{\ell=1}^{L} \mathbf{R}_\ell = \mathbf{A}_1 \underbrace{\left(\frac{1}{L}\sum_{\ell=1}^{L} \mathbf{D}^{\ell-1}\mathbf{P}(\mathbf{D}^H)^{\ell-1}\right)}_{\bar{\mathbf{P}}_f} \mathbf{A}_1^H + \sigma^2 \mathbf{I}_{M_{\text{sub}}}.$$

  For a rank-1 coherent source $\mathbf{P} = \sigma_s^2 \boldsymbol{\gamma}\boldsymbol{\gamma}^H$, let $\mathbf{G} := \operatorname{diag}(\boldsymbol{\gamma})$ and let $\mathbf{V}_L \in \mathbb{C}^{D \times L}$ be the Vandermonde matrix with $(d, \ell)$ entry $e^{j(\ell - 1)\psi_d}$. Then $\bar{\mathbf{P}}_f = \frac{\sigma_s^2}{L}\mathbf{G}\mathbf{V}_L \mathbf{V}_L^H \mathbf{G}^H$, whose rank is $\min(L, D)$ whenever $\psi_1, \dots, \psi_D$ are distinct modulo $2\pi$ and $\gamma_d \neq 0$!
- **Forward–Backward Spatial Smoothing (FBSS)** (Pillai & Kwon 1989) exploits the centro-Hermitian reversal symmetry $\mathbf{J}\mathbf{a}_1^*(\psi) = e^{-j(M_{\text{sub}}-1)\psi}\mathbf{a}_1(\psi)$ (where $\mathbf{J}$ is the anti-diagonal exchange matrix with ones on the counter-diagonal) to double the decorrelation subspaces at zero extra antenna cost:

  $$\bar{\mathbf{R}}_{fb} := \frac{1}{2}\bigl(\bar{\mathbf{R}}_f + \mathbf{J}\,\bar{\mathbf{R}}_f^*\,\mathbf{J}\bigr) = \mathbf{A}_1 \bar{\mathbf{P}}_{fb} \mathbf{A}_1^H + \sigma^2 \mathbf{I}_{M_{\text{sub}}}.$$

  Algebraically, $\bar{\mathbf{P}}_{fb} = \frac{\sigma_s^2}{2L}[\mathbf{G}\mathbf{V}_L,\ \mathbf{G}^*\mathbf{D}^{-(M_{\text{sub}}-1)}\mathbf{V}_L^*][\mathbf{G}\mathbf{V}_L,\ \mathbf{G}^*\mathbf{D}^{-(M_{\text{sub}}-1)}\mathbf{V}_L^*]^H$, restoring full rank $D$ as soon as $2L \ge D$ (for almost all relative path phases $\arg(\gamma_d)$) while retaining a noise subspace $M_{\text{sub}} \ge D + 1$:

$$\text{Forward smoothing: } M \ge 2D \qquad \text{vs.} \qquad \text{FBSS: } M \ge \left\lceil \frac{3D}{2} \right\rceil.$$

**Crucial UCA consequence:** Because a raw UCA is **not** shift-invariant in element space, FBSS *cannot* be applied directly to the $M \times M$ UCA element covariance $\hat{\mathbf{R}}$! To decorrelate coherent indoor multipath on a KrakenSDR or 4–8 element UCA, one must **first** map $\hat{\mathbf{R}}$ into Mathews–Zoltowski phase-mode beamspace $\hat{\mathbf{R}}_v = \mathbf{C}_v \mathbf{F}_e^H \hat{\mathbf{R}} \mathbf{F}_e \mathbf{C}_v^H \in \mathbb{C}^{(2H+1)\times(2H+1)}$ (Section 1.4), where the steering vector is virtual Vandermonde, and **then** apply FBSS across overlapping phase-mode sub-blocks—or, for wideband OFDM Wi-Fi signals, apply **joint spatial–frequency smoothing** across OFDM subcarriers as in SpotFi (Section 3.1), which decorrelates coherent paths *without* sacrificing spatial aperture!

### 2.6 Stochastic vs. Deterministic Cramér–Rao Bounds: ULA vs. UCA at SeeFi's Operating Point

For a single emitter with power $P$ in white Gaussian noise $\sigma^2 \mathbf{I}_M$ ($\text{SNR} = P/\sigma^2$) over $K$ independent snapshots, Stoica & Nehorai (1989, 1990) derived the exact **deterministic (conditional)** and **stochastic (unconditional)** Cramér–Rao lower bounds on bearing variance:

$$\operatorname{CRLB}_{\text{det}}(\theta) = \frac{1}{2 K\,\text{SNR}\,\mathbf{d}^H \mathbf{P}_{\mathbf{a}}^\perp \mathbf{d}}, \qquad \operatorname{CRLB}_{\text{sto}}(\theta) = \operatorname{CRLB}_{\text{det}}(\theta)\left(1 + \frac{1}{M\,\text{SNR}}\right),$$

where $\mathbf{d} := \frac{\partial \mathbf{a}(\theta)}{\partial \theta}$ and $\mathbf{P}_{\mathbf{a}}^\perp := \mathbf{I}_M - \frac{\mathbf{a}\mathbf{a}^H}{\|\mathbf{a}\|_2^2}$. Using the exact analytical projections from Sections 1.2–1.3:
- **UCA ($M \ge 3$, radius $R$, horizontal plane):** $\mathbf{d}^H \mathbf{P}_{\mathbf{a}}^\perp \mathbf{d} = \frac{M}{2}\left(\frac{2\pi R}{\lambda}\right)^2$ (strictly independent of $\theta$!):

  $$\sigma_{\theta,\text{UCA}} \ge \frac{\lambda}{2\pi R\sqrt{K M\,\text{SNR}}}\sqrt{1 + \frac{1}{M\,\text{SNR}}}.$$

- **ULA ($M$ elements, spacing $d$, broadside angle $\vartheta_{\text{bs}}$):** $\mathbf{d}^H \mathbf{P}_{\mathbf{a}}^\perp \mathbf{d} = \left(\frac{2\pi d}{\lambda}\cos\vartheta_{\text{bs}}\right)^2 \frac{M(M^2 - 1)}{12}$:

  $$\sigma_{\vartheta,\text{ULA}} \ge \frac{\lambda}{2\pi d \cos\vartheta_{\text{bs}}}\sqrt{\frac{6}{K M(M^2 - 1)\,\text{SNR}}\left(1 + \frac{1}{M\,\text{SNR}}\right)}.$$

**Worked numerical evaluation at SeeFi's exact `localize.rs` parameters ($\text{SNR} = 18\text{ dB} = 63.10$, $K = 48$ snapshots):**

| Array Geometry | Aperture | Angle | $\sqrt{\text{CRLB}_{\text{det}}}$ | $\sqrt{\text{CRLB}_{\text{sto}}}$ | $360^\circ$ Unambiguous? |
|---|---|---|---:|---:|---|
| ULA, $M=4, d = 0.50\lambda$ | $1.50\lambda$ linear | $0^\circ$ (broadside) | `0.105°` | `0.105°` | No (front–back mirror) |
| ULA, $M=4, d = 0.50\lambda$ | $1.50\lambda$ linear | $45^\circ$ | `0.148°` | `0.148°` | No |
| ULA, $M=4, d = 0.50\lambda$ | $1.50\lambda$ linear | $60^\circ$ | `0.210°` | `0.210°` | No |
| ULA, $M=4, d = 0.50\lambda$ | $1.50\lambda$ linear | $75^\circ$ | `0.405°` | `0.406°` | No (diverges at $90^\circ$) |
| **UCA, $M=4, R = 0.42\lambda$ (SeeFi)** | **$0.84\lambda$ diameter** | **Any $\theta \in [0, 360^\circ)$** | **`0.197°`** | **`0.198°`** | **Except 4 twin pairs (Thm. 1.1)** |
| **UCA, $M=5, R = 0.42\lambda$ (KrakenSDR)** | **$0.84\lambda$ diameter** | **Any $\theta \in [0, 360^\circ)$** | **`0.176°`** | **`0.177°`** | **Yes (isotropic $360^\circ$)** |
| UCA, $M=8, R = 0.42\lambda$ | $0.84\lambda$ diameter | Any $\theta \in [0, 360^\circ)$ | `0.139°` | `0.140°` | Yes (isotropic $360^\circ$) |

This explains the verification result in [spatial-3d-verification.md](../spatial-3d-verification.md): with two simultaneous emitters plus the `1°` angular grid quantization floor ($0.289^\circ$ RMS) in `compute_uca_music_spectrum`, SeeFi's measured synthetic worst-case error of `0.68°` sits precisely within $\sim 2\sigma$ of the theoretical 2-source stochastic CRLB plus grid quantization!

---

## 3. Joint 2D AoA–ToF Super-Resolution: SpotFi & Chronos

Commodity Wi-Fi network interface cards (e.g., Intel 5300, AX200/AX210, ESP32-S3/C5—see [Monograph 03](03-wifi-csi-hardware-and-impairments.md)) rarely carry 5–8 phase-coherent antennas; most provide only **$M = 1$ to $3$ antennas**. As proved in Section 2.5, a 3-antenna ULA running pure spatial MUSIC cannot resolve even $D = 2$ coherent indoor multipath rays ($M_{\text{sub}} = 2$ leaves $0$ noise dimensions for $D = 2$). Two landmark systems—**SpotFi** and **Chronos**—broke this antenna barrier by harvesting **frequency diversity across OFDM subcarriers and bands** as virtual spatial aperture.

### 3.1 SpotFi (Kotaru, Joshi, Bharadia, & Katti, SIGCOMM 2015): The $30 \times 32$ Virtual Smoothed CSI Manifold

Consider a commodity 3-antenna ULA ($M = 3$, spacing $d \approx \lambda/2$) receiving a Wi-Fi OFDM packet across $N_{\text{sc}} = 30$ uniformly spaced CSI subcarriers with spacing $\Delta f$ (for the classic Intel 5300 30-subcarrier grouping: $\Delta f = 2 \times 312.5\text{ kHz} = 625\text{ kHz}$ in 20 MHz mode, spanning $18.125\text{ MHz}$ with unambiguous delay $\tau_{\max} = 1/\Delta f = 1.60\ \mu\text{s} \leftrightarrow 480\text{ m}$; or $\Delta f = 1.25\text{ MHz}$ in 40 MHz mode, spanning $36.25\text{ MHz}$ with $\tau_{\max} = 800\text{ ns} \leftrightarrow 240\text{ m}$).

Each propagation path $\ell \in \{1, \dots, L\}$ with complex attenuation $\gamma_\ell$, AoA $\theta_\ell$, and ToF $\tau_\ell$ introduces **two orthogonal phase progressions**:

$$\Phi(\theta_\ell) := \exp\!\left(-j\frac{2\pi d}{\lambda}\sin\theta_\ell\right) \quad \text{(antenna step)}, \qquad \Omega(\tau_\ell) := \exp\!\bigl(-j 2\pi \Delta f\,\tau_\ell\bigr) \quad \text{(subcarrier step)}.$$

Thus the $3 \times 30$ complex CSI matrix $\mathbf{H}$ has $(m, n)$ entry ($m \in \{1, 2, 3\}$, $n \in \{1, \dots, 30\}$)

$$H_{m, n} = \sum_{\ell=1}^{L} \gamma_\ell\,\Phi(\theta_\ell)^{m - 1}\,\Omega(\tau_\ell)^{n - 1} + W_{m, n}.$$

Because a single packet is a single snapshot ($K = 1$) of $L$ **100% coherent** reflections, forming $\operatorname{vec}(\mathbf{H})\operatorname{vec}(\mathbf{H})^H$ yields a rank-1 covariance matrix. SpotFi performs **2D spatial–frequency smoothing** by sliding a $M_{\text{sub}} \times N_{\text{sub}} = 2 \times 15$ sub-array across both dimensions:
- $L_a = M - M_{\text{sub}} + 1 = 3 - 2 + 1 = 2$ antenna shifts (rows $\{1, 2\}$ and $\{2, 3\}$),
- $L_f = N_{\text{sc}} - N_{\text{sub}} + 1 = 30 - 15 + 1 = 16$ subcarrier shifts (columns $\{1..15\}, \{2..16\}, \dots, \{16..30\}$).

Vectorizing each $2 \times 15$ sub-block into a length-$30$ column and concatenating all $L_a \times L_f = 32$ shifted sub-blocks creates the **$30 \times 32$ block-Hankel smoothed CSI matrix**:

$$\mathbf{X}_{\text{sm}} = \begin{bmatrix} \mathbf{h}_{1, 1:15} & \mathbf{h}_{1, 2:16} & \cdots & \mathbf{h}_{1, 16:30} & \mathbf{h}_{2, 1:15} & \cdots & \mathbf{h}_{2, 16:30} \\ \mathbf{h}_{2, 1:15} & \mathbf{h}_{2, 2:16} & \cdots & \mathbf{h}_{2, 16:30} & \mathbf{h}_{3, 1:15} & \cdots & \mathbf{h}_{3, 16:30} \end{bmatrix} \in \mathbb{C}^{30 \times 32},$$

where $\mathbf{h}_{m, a:b} \in \mathbb{C}^{15}$ denotes the column vector of CSI entries on antenna $m$, subcarriers $a$ through $b$. Algebraically, $\mathbf{X}_{\text{sm}}$ factors cleanly as

$$\mathbf{X}_{\text{sm}} = \mathbf{A}_{\text{sm}}(\boldsymbol{\theta}, \boldsymbol{\tau})\,\mathbf{\Gamma}_{\text{sm}} + \mathbf{W}_{\text{sm}},$$

whose virtual $30$-element **joint AoA–ToF steering vector** is the Kronecker product

$$\mathbf{a}_{\text{sm}}(\theta, \tau) = \begin{bmatrix} 1 \\ \Phi(\theta) \end{bmatrix} \otimes \begin{bmatrix} 1 & \Omega(\tau) & \Omega(\tau)^2 & \cdots & \Omega(\tau)^{14} \end{bmatrix}^T \in \mathbb{C}^{30},$$

and whose $\ell$-th row of the $L \times 32$ virtual source matrix $\mathbf{\Gamma}_{\text{sm}}$ is $\gamma_\ell\,\bigl([1,\ \Phi(\theta_\ell)] \otimes [1,\ \Omega(\tau_\ell),\ \dots,\ \Omega(\tau_\ell)^{15}]\bigr)$.

**Theorem 3.1 (SpotFi Coherent-Path Capacity).**
*Whenever the $L$ indoor multipath components have distinct $(\theta_\ell, \tau_\ell)$ coordinates (modulo ambiguity periods), $\operatorname{rank}(\mathbf{\Gamma}_{\text{sm}}) = L$ and $\operatorname{rank}(\mathbf{A}_{\text{sm}}) = L$ for up to $L \le 29$ coherent paths—turning a 3-antenna NIC that could resolve $0$ coherent indoor paths into a virtual 30-sensor joint 2D AoA–ToF super-resolution array!*

Forming the $30 \times 30$ smoothed covariance $\hat{\mathbf{R}}_{\text{sm}} = \frac{1}{32}\mathbf{X}_{\text{sm}}\mathbf{X}_{\text{sm}}^H$ (optionally enhanced with 2D forward–backward smoothing $\frac{1}{2}(\hat{\mathbf{R}}_{\text{sm}} + \mathbf{J}_{30}\hat{\mathbf{R}}_{\text{sm}}^*\mathbf{J}_{30})$) and extracting its noise subspace $\hat{\mathbf{E}}_N$ yields the **2D SpotFi MUSIC pseudospectrum**:

$$P_{\text{SpotFi}}(\theta, \tau) = \frac{1}{\bigl\|\hat{\mathbf{E}}_N^H\,\mathbf{a}_{\text{sm}}(\theta, \tau)\bigr\|_2^2}.$$

### 3.2 Commodity CSI Hardware Traps & Separating Direct LOS from Wall Reflections

Applying $P_{\text{SpotFi}}(\theta, \tau)$ directly to raw NIC CSI fails unless two severe COTS radio impairments (detailed in [Monograph 03](03-wifi-csi-hardware-and-impairments.md)) are neutralized:

1. **Packet Detection Delay (PDD) and Sampling Frequency Offset (SFO):** Commodity Wi-Fi receivers lack sub-nanosecond synchronization to the transmitter; each packet arrives with an unknown integer/fractional sample timing offset $\delta_\tau^{(p)}$ ($50$–$500\text{ ns}$), multiplying *all* antennas by the identical linear phase ramp $e^{-j 2\pi (n-1)\Delta f\,\delta_\tau^{(p)}}$. SpotFi removes the shared slope via joint unwrapped-phase linear regression across all $M$ antennas and $N_{\text{sc}}$ subcarriers:

   $$\hat{\tau}_{\text{off}}^{(p)} = \arg\min_{\rho} \sum_{m=1}^{M}\sum_{n=1}^{N_{\text{sc}}} \Bigl(\operatorname{unwrap}\bigl(\angle H_{m,n}^{(p)}\bigr) + 2\pi (n - 1)\Delta f\,\rho + \beta_m\Bigr)^2,$$

   then multiplies $H_{m,n}^{(p)}$ by $e^{+j 2\pi (n-1)\Delta f\,\hat{\tau}_{\text{off}}^{(p)}}$. **Epistemic consequence:** This sanitization destroys absolute ToF—every $\hat{\tau}_\ell$ recovered by SpotFi is strictly a **relative excess delay** $\tau_\ell - \bar{\tau}$. A single AP running SpotFi therefore recovers **AoA** (bearing), *not* metric range!
2. **Direct-Path vs. Wall-Reflection Selection:** Even though ToF is relative, the physical direct line-of-sight (LOS) path is *always* the shortest path ($\tau_{\text{LOS}} < \tau_{\text{wall}}$) and exhibits tighter angular/delay stability across consecutive packets than specular/diffuse bounces. SpotFi clusters $(\hat{\theta}, \hat{\tau})$ peaks across $P \approx 5$–$20$ packets and scores each cluster $c$ by a weighted Gaussian-likelihood objective combining small intra-cluster AoA/ToF variance $(\sigma_{\theta,c}^2, \sigma_{\tau,c}^2)$, large cluster cardinality $N_c$, and **earliest mean relative ToF** $\bar{\tau}_c$:

   $$\mathcal{L}_{\text{direct}}(c) = w_N N_c - w_\theta \sigma_{\theta,c}^2 - w_\tau \sigma_{\tau,c}^2 - w_{\text{ToF}} \bar{\tau}_c.$$

3. **Uncalibrated Inter-Chain RF Phase Offsets:** Each receive chain $m$ on a COTS card adds a hardware phase offset $\Delta\phi_m^{\text{RF}}$ (PCB trace lengths, LNA/mixer paths, and—on cards without a shared LO—random per-boot PLL phase). Unless calibrated via cabled splitter or known-bearing reference, $\Delta\phi_m^{\text{RF}}$ shifts $\hat{\theta}$ systematically; moreover, with $M_{\text{sub}} = 2$ antennas and only $18.125\text{ MHz}$ bandwidth ($c/B = 16.5\text{ m}$ Rayleigh delay resolution), SpotFi's angular precision degrades rapidly whenever a strong wall reflection arrives within $\Delta\tau \lesssim 10\text{ ns}$ ($3\text{ m}$ excess path) of the direct path, and a 3-antenna ULA still inherits the $180^\circ$ front–back mirror ambiguity of Section 1.2!

### 3.3 Multi-Band Synthetic-Bandwidth ToF: Chronos (Vasisht, Kumar, & Katabi, NSDI 2016)

Whereas SpotFi borrows $20$–$40\text{ MHz}$ of contiguous bandwidth on a 3-antenna AP to purify AoA, **Chronos** asks the dual question: *how can a single transceiver (even with $M = 1$ antenna) achieve sub-nanosecond absolute ToF without ultra-wideband hardware?*

By frequency-hopping rapidly across $N_f \approx 35$ non-contiguous standard Wi-Fi channels spanning both the $2.4\text{ GHz}$ band ($2.412$–$2.472\text{ GHz}$) and the $5\text{ GHz}$ UNII bands ($5.180$–$5.825\text{ GHz}$), Chronos synthesizes a discontinuous multi-band aperture exceeding $\Delta F_{\text{eff}} \sim 600\text{ MHz}$–$3.4\text{ GHz}$ (Rayleigh delay resolution $\sim 0.3$–$1.5\text{ ns} \leftrightarrow 10$–$50\text{ cm}$!).

**The PLL Re-Lock Phase Obstruction and Exact Two-Way Reciprocity Cancellation:** Whenever a Wi-Fi radio hops to a new center frequency $f_k$, its PLL re-locks with an unknown random local-oscillator phase $\phi_A(f_k)$ at Alice and $\phi_B(f_k)$ at Bob, plus arbitrary baseband packet-detection offsets. Measuring one-way CSI $h_{AB}(f_k)$ across channels gives incoherent random phases that cannot be Fourier-transformed. Chronos defeats this via **rapid two-way reciprocity** (Alice transmits on $f_k$ to Bob; Bob immediately replies on the *same* $f_k$ within channel coherence time $T_c \gg \Delta t_{\text{reply}}$):

$$h_{AB}(f_k) = e^{j(\phi_A(f_k) - \phi_B(f_k))} \sum_{\ell=1}^{L} \alpha_\ell\, e^{-j 2\pi f_k \tau_\ell}, \qquad h_{BA}(f_k) = e^{j(\phi_B(f_k) - \phi_A(f_k))} \sum_{\ell=1}^{L} \alpha_\ell\, e^{-j 2\pi f_k \tau_\ell}.$$

Multiplying the forward and reverse complex channel measurements cancels the unknown LO phase difference **identically**:

$$z(f_k) := h_{AB}(f_k) \cdot h_{BA}(f_k) = \left(\sum_{\ell=1}^{L} \alpha_\ell\, e^{-j 2\pi f_k \tau_\ell}\right)^2 = \sum_{\ell=1}^{L} \alpha_\ell^2\, e^{-j 4\pi f_k \tau_\ell} + \sum_{\ell \neq m} \alpha_\ell \alpha_m\, e^{-j 2\pi f_k (\tau_\ell + \tau_m)}.$$

Notice two critical algebraic features of $z(f_k)$:
1. **Exact phase-delay doubling and cross-term generation:** The direct-path term carries exact two-way phase $e^{-j 4\pi f_k \tau_1}$ (equivalent to round-trip delay $2\tau_1$), while multipath introduces quadratic cross-terms at delays $\tau_\ell + \tau_m > 2\tau_1$—all strictly **later** than the shortest direct-path component $2\tau_1$! Alternatively, taking a complex square root yields $\pm \sum_\ell \alpha_\ell e^{-j 2\pi f_k \tau_\ell}$ with an unknown per-channel $\pi$ sign ambiguity resolved across consecutive channels.
2. **Non-uniform sparse Fourier inversion:** Because the hop frequencies $\{f_1, \dots, f_{N_f}\}$ are irregularly spaced across unlicensed bands (with a huge $2.7\text{ GHz}$ gap between $2.472$ and $5.180\text{ GHz}$), an ordinary IDFT exhibits severe grating sidelobes. Chronos recovers the sparse delay profile $\mathbf{p}(\tau)$ via $\ell_1$-regularized non-uniform sparse recovery (LASSO / OMP; see the basis-mismatch and coherence caveats in [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md), Section 3!), leveraging the **incommensurate channel spacings** ($5\text{ MHz}$ in 2.4 GHz vs. $20\text{ MHz}$ in 5 GHz, an instance of Chinese Remainder Theorem de-aliasing) to suppress aliasing lobes across the $0$–$100\text{ m}$ indoor range!

**Practical limitation for SeeFi:** Chronos requires **active cooperative firmware on both endpoints** capable of synchronized multi-band channel hopping every $\sim 2\text{ ms}$ (a full 35-channel sweep takes $\sim 70$–$100\text{ ms}$, violating channel stationarity if the device moves rapidly, and disrupting normal Wi-Fi traffic). For standards-compliant, non-cooperative or AP-infrastructure ranging, **IEEE 802.11mc / 802.11az FTM** is the far cleaner engineering primitive.

---

## 4. IEEE 802.11mc / 802.11az Fine Timing Measurement (FTM / RTT) & 3D Multilateration

Whereas passive one-way Time-of-Arrival (ToA) requires nanosecond-synchronized clocks across every receiver and transmitter, **two-way Round-Trip Time (RTT)** ranging—standardized in **IEEE 802.11-2016** (commonly known as **802.11mc FTM**) and upgraded in **IEEE 802.11az-2022** (*Next Generation Positioning*, NGP)—cancels static clock offsets algebraically using a four-timestamp frame handshake.

### 4.1 Timestamp Exchange ($t_1, t_2, t_3, t_4$), Clock-Offset Cancellation, and Drift Budgets

In an FTM dialog between an **Initiating STA (ISTA)** and a **Responding STA (RSTA, e.g., AP or anchor)**:
1. The RSTA transmits an FTM action frame and records its exact departure timestamp $t_1$ on its own clock.
2. The ISTA receives the FTM frame after one-way propagation delay $\tau = r / c$ and records arrival timestamp $t_2$ on the ISTA clock.
3. After an internal MAC/PHY turnaround interval $\Delta_{\text{turn}}$, the ISTA transmits an ACK frame and records departure timestamp $t_3$ on the ISTA clock.
4. The RSTA receives the ACK after propagation delay $\tau$ and records arrival timestamp $t_4$ on the RSTA clock, then reports $(t_1, t_4)$ to the ISTA in the subsequent FTM frame.

Model the two unsynchronized crystal clocks relative to true physical time $T$ with static offsets $(b_R, b_I)$ and fractional crystal frequency errors (clock skews) $(\delta_R, \delta_I)$ (IEEE 802.11 requires $|\delta| \le 20\text{ ppm} = 2 \times 10^{-5}$):

$$t_R(T) = (1 + \delta_R)\,T + b_R, \qquad t_I(T) = (1 + \delta_I)\,T + b_I.$$

Writing the true physical event times as $T_1$, $T_2 = T_1 + \tau$, $T_3 = T_2 + \Delta_{\text{turn}}$, and $T_4 = T_3 + \tau = T_1 + \Delta_{\text{turn}} + 2\tau$, the two local differences cancel **both static offsets $b_R$ and $b_I$ identically**:

$$t_4 - t_1 = (1 + \delta_R)(2\tau + \Delta_{\text{turn}}), \qquad t_3 - t_2 = (1 + \delta_I)\,\Delta_{\text{turn}}.$$

Forming the standard FTM round-trip time estimator $\hat{\tau}_{\text{FTM}} := \frac{1}{2}\bigl[(t_4 - t_1) - (t_3 - t_2)\bigr]$ yields:

$$\hat{\tau}_{\text{FTM}} = (1 + \delta_R)\,\tau + \underbrace{\frac{1}{2}(\delta_R - \delta_I)\,\Delta_{\text{turn}}}_{\text{clock-drift error } \epsilon_{\text{drift}}} + \eta_{\text{ToA}}.$$

**Worked numerical calculation — why turnaround time and CFO compensation are critical:**
- **Static offset cancellation:** Even if $b_R - b_I = 10^9\text{ s}$ (clocks off by decades!), the error contribution is **exactly zero**.
- **Propagation scaling error $\delta_R \tau$:** At $r = 10\text{ m}$ ($\tau = 33.36\text{ ns}$) with worst-case $|\delta_R| = 20\text{ ppm}$, $|\delta_R \tau| = 0.67\text{ fs} \leftrightarrow 0.2\text{ mm}$ (completely negligible!).
- **Uncompensated turnaround drift $\epsilon_{\text{drift}}$:** Suppose the relative crystal skew is $\delta_R - \delta_I = 40\text{ ppm}$ (worst-case opposite $\pm 20\text{ ppm}$ crystals):
  - If turnaround $\Delta_{\text{turn}} = 10\text{ ms}$ (software/OS MAC delay): $\epsilon_{\text{drift}} = \frac{1}{2}(4 \times 10^{-5})(10^{-2}\text{ s}) = 200\text{ ns} \implies c\,\epsilon_{\text{drift}} = \mathbf{60.0\text{ m}}$ catastrophic bias!
  - At hardware SIFS turnaround $\Delta_{\text{turn}} = 16\ \mu\text{s}$ (5 GHz ACK): $\epsilon_{\text{drift}} = \frac{1}{2}(4 \times 10^{-5})(16 \times 10^{-6}\text{ s}) = 0.32\text{ ns} \implies c\,\epsilon_{\text{drift}} = \mathbf{9.6\text{ cm}}$!
  - Measuring the **Carrier Frequency Offset (CFO)** from the L-LTF / HE-LTF preamble estimates $\widehat{\delta_R - \delta_I} = \widehat{\text{CFO}}/f_c$ to within $< 0.2\text{ ppm}$, cutting residual drift at $16\ \mu\text{s}$ turnaround to **$0.5\text{ mm}$**!

**IEEE 802.11mc (2016) vs. IEEE 802.11az-2022 (NGP) Physical-Layer Evolution:**
- **802.11mc:** Timestamp resolution `100 ps` ($3\text{ cm}$ quantization, though some older NICs report `10 ns` units), typical $20/40/80\text{ MHz}$ single-stream LTF ranging, practical indoor accuracy `1–2 m` ($80\text{ MHz}$) to `3–5 m` ($20\text{ MHz}$) due to multipath and per-chipset calibration offset (Ibrahim et al., MobiCom 2018).
- **802.11az-2022:** Upgrades timestamp resolution to **`10 ps` ($3\text{ mm}$)**, supports **$160\text{ MHz}$ and $320\text{ MHz}$** wide-channel HE/EHT ranging NDP frames, leverages **MIMO multi-stream LTF repetitions** (coherent SNR and spatial multipath averaging across $N_{\text{STS}} \times N_{\text{RX}}$ streams), introduces **Secure LTF** (cryptographically pseudo-random LTF sequences preventing distance-spoofing / early-detect-late-commit relay attacks), and supports **Passive / Trigger-Based (TB) ranging** scaling to hundreds of stations simultaneously.

### 4.2 Bandwidth-Limited Time-of-Arrival Cramér–Rao Lower Bound

Consider estimating propagation delay $\tau$ from a known baseband waveform $s(t)$ of energy $E_s = \int |s(t)|^2 dt$ observed in complex AWGN of two-sided spectral density $N_0$ ($r(t) = \alpha s(t - \tau) + w(t)$, with matched-filter SNR $\gamma := \frac{|\alpha|^2 E_s}{N_0}$). Differentiating the log-likelihood with respect to $\tau$ yields Fisher information (Kay 1993; Van Trees 2002; Shen & Win 2010):

$$I(\tau) = \frac{2|\alpha|^2}{N_0}\int_{-\infty}^{\infty} \bigl|\dot{s}(t)\bigr|^2\,dt = \frac{2|\alpha|^2}{N_0}\int_{-\infty}^{\infty} (2\pi f)^2 |S(f)|^2\,df = 8\pi^2 \beta_{\text{rms}}^2\,\gamma,$$

where **Parseval's theorem** introduces the **root-mean-square (Gabor / effective) bandwidth** $\beta_{\text{rms}}$:

$$\beta_{\text{rms}} := \sqrt{\frac{\int_{-\infty}^{\infty} f^2 |S(f)|^2\,df}{\int_{-\infty}^{\infty} |S(f)|^2\,df}}.$$

Inverting $I(\tau)$ gives the fundamental **bandwidth-limited ToA and range Cramér–Rao Lower Bound** (for known carrier phase or unknown nuisance carrier phase with symmetric baseband spectrum $\int f |S(f)|^2 df = 0$, where the $(\tau, \phi_0)$ Fisher matrix is diagonal!):

$$\sigma_\tau \ge \frac{1}{2\pi\,\beta_{\text{rms}}\,\sqrt{2\,\text{SNR}}}, \qquad \sigma_r = c\,\sigma_\tau \ge \frac{c}{2\pi\,\beta_{\text{rms}}\,\sqrt{2\,\text{SNR}}}.$$

For a flat rectangular spectrum $|S(f)|^2 = \text{const}$ on $[-B/2, +B/2]$, $\beta_{\text{rms}} = \sqrt{\frac{1}{B}\int_{-B/2}^{B/2} f^2 df} = \frac{B}{\sqrt{12}} \approx 0.2887\,B$. For real 802.11 OFDM packets with guard bands and nulled DC subcarriers, $\beta_{\text{rms}}$ is computed directly over the discrete active subcarrier frequencies $\{f_k\}_{k=1}^{N_{\text{sc}}}$: $\beta_{\text{rms}} = \sqrt{\frac{1}{N_{\text{sc}}}\sum_{k=1}^{N_{\text{sc}}} f_k^2}$.

**Verified numerical ToA / range CRLB table (single-path AWGN, single measurement):**

| Channel Bandwidth $B$ | Flat-PSD $\beta_{\text{rms}} = B/\sqrt{12}$ | Exact 802.11 OFDM $\beta_{\text{rms}}$ | Rayleigh $c/B$ | $\sigma_r$ @ `10 dB` (flat) | $\sigma_r$ @ `20 dB` (flat / OFDM) | $\sigma_r$ @ `30 dB` (flat) |
|---:|---:|---:|---:|---:|---:|---:|
| `20 MHz` (11n/ac, 56 sc) | `5.77 MHz` | `5.19 MHz` | `14.99 m` | `1.848 m` | `0.584 m` / `0.650 m` | `0.185 m` |
| `40 MHz` (11n/ac, 114 sc) | `11.55 MHz` | `10.69 MHz` | `7.49 m` | `0.924 m` | `0.292 m` / `0.316 m` | `0.092 m` |
| `80 MHz` (11ac, 242 sc) | `23.09 MHz` | `22.24 MHz` | `3.75 m` | `0.462 m` | `0.146 m` / `0.152 m` | `0.046 m` |
| `160 MHz` (11ax, 1992 sc) | `46.19 MHz` | `45.67 MHz` | `1.87 m` | `0.231 m` | `0.073 m` / `0.074 m` | `0.023 m` |
| `320 MHz` (11be / EHT) | `92.38 MHz` | `~91.3 MHz` | `0.94 m` | `0.115 m` | `0.037 m` / `~0.037 m` | `0.012 m` |

*Look at the `80 MHz` row at `SNR = 20 dB`:* $\sigma_r = \mathbf{0.146\text{ m}}$ (`0.152 m` exact 802.11ac 242-subcarrier OFDM)—which directly grounds SeeFi's canonical synthetic FTM range noise parameter `range_noise_m = 0.14` in [`localize.rs`](../../crates/seefi-core/src/localize.rs#L639) (`0.182 m` on wall-crossing links)!

**Multipath Path-Overlap CRLB Penalty (Qi, Kobayashi, & Suda 2006; Shen & Win 2010):** The single-path bound above is optimistic whenever an indoor reflection arrives within one inverse bandwidth ($\Delta\tau = \tau_2 - \tau_1 < 1/B$, i.e., excess path $< 3.75\text{ m}$ at $80\text{ MHz}$ or $< 15\text{ m}$ at $20\text{ MHz}$!). Forming the joint Fisher matrix for $(\tau_1, \alpha_1, \tau_2, \alpha_2)$ and taking the **Schur complement** multiplies the direct-path variance by a **path-overlap inflation factor** $\chi_{\text{PO}} \ge 1$:

$$\operatorname{Var}(\hat{\tau}_1) \ge \frac{\chi_{\text{PO}}(\Delta\tau)}{8\pi^2 \beta_{\text{rms}}^2\,\text{SNR}_1}, \qquad \chi_{\text{PO}}(\Delta\tau) = \frac{1}{1 - \rho_{\text{eff}}(\Delta\tau)^2} \xrightarrow{\Delta\tau \to 0} \infty.$$

In a `20 MHz` channel ($c/B = 15\text{ m}$), nearly every indoor wall reflection overlaps the first-path correlation peak, inflating practical indoor range error from the `0.65 m` AWGN CRLB to `2–4 m` unless wider bandwidth ($80$–$160\text{ MHz}$) or super-resolution leading-edge estimation is employed!

### 4.3 NLOS Positive Range Bias & Robust Multilateration (Gauss–Newton / LM vs. Huber IRLS)

When a drywall partition, concrete pillar, or human torso attenuates or blocks the direct line-of-sight ray between anchor $i$ and emitter $\mathbf{p}$, two physical biases arise:
1. **Dielectric group delay through a slab** of thickness $d_w$ and relative permittivity $\varepsilon_r$: $\Delta r_{\text{diel}} = d_w(\sqrt{\varepsilon_r} - 1) > 0$ (e.g., for $12\text{ cm}$ drywall with $\varepsilon_r \approx 2.9$, $\Delta r \approx 8.4\text{ cm}$; for $20\text{ cm}$ concrete with $\varepsilon_r \approx 5.3$, $\Delta r \approx 26\text{ cm}$; see [Monograph 01](01-rf-channel-physics-and-inverse-limits.md)).
2. **Specular bypass / NLOS excess path:** If the direct ray falls below the leading-edge detection threshold, the receiver locks onto a wall-bounced ray whose geometric path is strictly longer than $\|\mathbf{p} - \mathbf{a}_i\|_2$.

Therefore, indoor FTM range measurements obey the **asymmetric NLOS observation model**:

$$\tilde{r}_i = d_i(\mathbf{p}) + b_i + \varepsilon_i, \qquad d_i(\mathbf{p}) := \|\mathbf{p} - \mathbf{a}_i\|_2, \qquad b_i \ge 0,\qquad \varepsilon_i \sim \mathcal{N}(0, \sigma_i^2),$$

where $b_i = 0$ on LOS links and $b_i > 0$ (typically modeled as exponential or heavy-tailed positive outliers, $0.5$–$5\text{ m}$) on blocked NLOS links.

#### Weighted Gauss–Newton / Levenberg–Marquardt (`solve_ftm_3d` in `localize.rs`)

Under zero-bias Gaussian noise ($b_i = 0$), the Maximum Likelihood Estimator minimizes the weighted nonlinear least-squares objective

$$J_{\text{WLS}}(\mathbf{p}) = \frac{1}{2}\sum_{i=1}^{N_a} w_i \bigl(\tilde{r}_i - d_i(\mathbf{p})\bigr)^2, \qquad w_i = \frac{1}{\sigma_i^2}.$$

Linearizing $d_i(\mathbf{p} + \Delta\mathbf{p}) \approx d_i(\mathbf{p}) + \mathbf{j}_i^T \Delta\mathbf{p}$ using the exact analytical Jacobian row (unit line-of-sight direction vector from anchor $i$ to $\mathbf{p}$):

$$\mathbf{j}_i(\mathbf{p}) := \nabla_{\mathbf{p}} d_i(\mathbf{p}) = \frac{\mathbf{p} - \mathbf{a}_i}{\|\mathbf{p} - \mathbf{a}_i\|_2} \in \mathbb{R}^3, \qquad \mathbf{J}(\mathbf{p}) = \begin{bmatrix} \mathbf{j}_1^T \\ \vdots \\ \mathbf{j}_{N_a}^T \end{bmatrix} \in \mathbb{R}^{N_a \times 3},$$

the **Levenberg–Marquardt damped Gauss–Newton** normal equations are

$$\bigl(\mathbf{J}^T \mathbf{W} \mathbf{J} + \lambda_{\text{LM}}\mathbf{I}_3\bigr)\,\Delta\mathbf{p} = \mathbf{J}^T \mathbf{W}\,\mathbf{r}, \qquad r_i := \tilde{r}_i - d_i(\mathbf{p}), \qquad \mathbf{W} = \operatorname{diag}(w_1, \dots, w_{N_a}).$$

This is implemented verbatim in [`solve_ftm_3d`](../../crates/seefi-core/src/localize.rs#L249-L304) (`lambda_LM = 1e-4`, up to `24` iterations, stopping at $\|\Delta\mathbf{p}\|_2 < 10^{-5}\text{ m}$, clamped to room bounds).

#### Why WLS Breaks Under NLOS Outliers — and Huber / Asymmetric IRLS

Because the quadratic influence function $\psi_{\text{WLS}}(u) = u$ is unbounded, a **single** NLOS anchor with $+2.5\text{ m}$ positive bias drags the WLS estimate more than a meter off the true emitter—even when four other anchors have clean `0.14 m` LOS ranges! Replacing the squared loss $\frac{1}{2}u^2$ on standardized residuals $u_i = (\tilde{r}_i - d_i(\mathbf{p})) / \sigma_i$ with the **Huber M-estimator loss** (Huber 1964) or an **asymmetric NLOS Huber loss** (tighter threshold $\delta_+ < \delta_-$ for *positive* excess-range residuals, since multipath bias is physically one-sided $b_i \ge 0$!):

$$\rho_{\text{asym}}(u) = \begin{cases} \frac{1}{2}u^2, & -\delta_- \le u \le \delta_+, \\ \delta_+ u - \frac{1}{2}\delta_+^2, & u > \delta_+, \\ -\delta_- u - \frac{1}{2}\delta_-^2, & u < -\delta_- \end{cases} \qquad (\text{e.g., } \delta_+ = 1.345,\ \delta_- = 2.5)$$

yields a convex-in-residuals Iteratively Reweighted Least Squares (**IRLS**) update that slots into `solve_ftm_3d` in **5 lines of pure Rust** by replacing static weight $w_i = 1/\sigma_i^2$ at each iteration with

$$w_i^{(t)} = \frac{1}{\sigma_i^2}\cdot \begin{cases} 1, & -\delta_- \le u_i^{(t)} \le \delta_+, \\ \delta_+ / u_i^{(t)}, & u_i^{(t)} > \delta_+, \\ \delta_- / |u_i^{(t)}|, & u_i^{(t)} < -\delta_-. \end{cases}$$

For gross NLOS outliers ($u_i \gg \delta_+$, e.g., $b_i = +3\text{ m}$ when $\sigma_i = 0.14\text{ m} \implies u_i = 21.4$), a redescending weight (Tukey biweight or Cauchy $w_i = \sigma_i^{-2}(1 + (u_i/c)^2)^{-1}$ once $N_a \ge 5$) completely rejects the blocked anchor's leverage! Note carefully: when $N_a = 4$ (the bare minimum for 3D position), outlier rejection has zero redundancy unless an anchor elevation prior or UCA bearing constraint is fused jointly into the normal equations.

### 4.4 Exact $3 \times 3$ Fisher Information, 3D GDOP, and Why Flat Ceiling-Only Anchors Explode Vertical Uncertainty

Evaluating the Fisher Information Matrix of the unbiased Gaussian ranging likelihood at $\mathbf{p}$ gives

$$\mathbf{F}(\mathbf{p}) = \mathbb{E}\!\left[\bigl(\nabla_{\mathbf{p}}\ln p(\tilde{\mathbf{r}} \mid \mathbf{p})\bigr)\bigl(\nabla_{\mathbf{p}}\ln p(\tilde{\mathbf{r}} \mid \mathbf{p})\bigr)^T\right] = \mathbf{J}(\mathbf{p})^T \mathbf{W}\,\mathbf{J}(\mathbf{p}) = \sum_{i=1}^{N_a} \frac{1}{\sigma_i^2}\,\mathbf{j}_i \mathbf{j}_i^T \in \mathbb{R}^{3 \times 3}.$$

Its inverse $\mathbf{\Sigma}(\mathbf{p}) = \mathbf{F}(\mathbf{p})^{-1}$ is both the exact 3D Cramér–Rao covariance bound and the asymptotic covariance of `solve_ftm_3d`. For homoscedastic noise $\sigma_i \equiv \sigma$, factoring out $\sigma^2$ isolates the pure dimensionless **geometry matrix** $\mathbf{Q} := (\mathbf{J}^T \mathbf{J})^{-1}$, defining the classical **Dilution of Precision (DOP)** metrics:

$$\operatorname{HDOP} = \sqrt{Q_{xx} + Q_{yy}}, \qquad \operatorname{VDOP} = \sqrt{Q_{zz}}, \qquad \operatorname{PDOP} = \sqrt{\operatorname{tr}(\mathbf{Q})} = \sqrt{\operatorname{HDOP}^2 + \operatorname{VDOP}^2}.$$

(When a 4th unknown common clock offset $b$ is co-estimated via $\mathbf{J}_{\text{aug}} = [\mathbf{J},\ \mathbf{1}_{N_a}]$, $\operatorname{GDOP} = \sqrt{\operatorname{tr}((\mathbf{J}_{\text{aug}}^T \mathbf{J}_{\text{aug}})^{-1})} = \sqrt{\operatorname{PDOP}^2 + \operatorname{TDOP}^2}$.)

#### Exact 3D 95% Confidence Ellipsoids ($\chi^2_3(0.95) = 7.8147279$)

Under the local Gaussian approximation $\hat{\mathbf{p}} - \mathbf{p} \sim \mathcal{N}(\mathbf{0}, \mathbf{\Sigma})$, the squared Mahalanobis distance $(\hat{\mathbf{p}} - \mathbf{p})^T \mathbf{\Sigma}^{-1} (\hat{\mathbf{p}} - \mathbf{p}) \sim \chi^2_3$ (chi-squared with $3$ degrees of freedom). Solving $\mathbb{P}(\chi^2_3 \le \kappa_{0.95}) = 0.95$ gives the exact quantile

$$\kappa_{0.95} = \chi^2_3(0.95) = 7.8147279, \qquad \sqrt{\kappa_{0.95}} = 2.79548.$$

(Note why 3D uncertainty looks nearly $43\%$ larger per axis than 1D $1.96\sigma$ error bars: capturing $95\%$ of probability mass *simultaneously* in all three dimensions requires inflating the principal semi-axes to $2.795\sigma$!) Diagonalizing $\mathbf{\Sigma} = \mathbf{V}\operatorname{diag}(\lambda_1, \lambda_2, \lambda_3)\mathbf{V}^T$ (computed via `jacobi_sym_3x3` in [`localize.rs`](../../crates/seefi-core/src/localize.rs#L310-L323)) yields the exact 3D 95% confidence ellipsoid with orthonormal principal axes $\mathbf{v}_k$ and semi-axis lengths

$$r_k = \sqrt{\chi^2_3(0.95)\,\lambda_k(\mathbf{\Sigma})} = 2.79548\,\sqrt{\lambda_k(\mathbf{\Sigma})}, \qquad k \in \{1, 2, 3\}.$$

#### Theorem 4.1 (Three-Part Proof of Vertical Failure Under Flat Ceiling-Only Anchors)

Suppose $N_a = 4$ FTM anchors are mounted in a flat horizontal ceiling rectangle at $(\pm h_x, \pm h_y, z_c)$ ($h_x, h_y > 0$, uniform height $z_i \equiv z_c$). Let $R_h := \sqrt{h_x^2 + h_y^2}$ be the corner horizontal radius, and consider an emitter at $(0, 0, z)$ with vertical clearance $\Delta z := z_c - z$ and slant range $d = \sqrt{R_h^2 + \Delta z^2}$ (depression angle $\psi = \arctan(|\Delta z|/R_h)$). Then **three independent mathematical pathologies** afflict vertical $z$-estimation:

1. **Near-Coplanar $\operatorname{VDOP}$ Singularity ($\text{VDOP} \propto 1 / |\Delta z| \to \infty$):** By symmetry of the four corners, all off-diagonal entries of $\mathbf{H} = \mathbf{J}^T \mathbf{J}$ vanish identically:

   $$\mathbf{H} = \frac{4}{R_h^2 + \Delta z^2}\operatorname{diag}\!\bigl(h_x^2,\ h_y^2,\ \Delta z^2\bigr) \implies \operatorname{VDOP} = \sqrt{(\mathbf{H}^{-1})_{zz}} = \frac{\sqrt{R_h^2 + \Delta z^2}}{2\,|\Delta z|} = \frac{1}{2\sin\psi}.$$

   Whereas horizontal precision stays tight ($\operatorname{HDOP} = \frac{\sqrt{R_h^2 + \Delta z^2}}{2}\sqrt{h_x^{-2} + h_y^{-2}} \approx 1.02$ as $\Delta z \to 0$), **vertical uncertainty explodes hyperbolically as $z \to z_c$** (wall-mounted APs, upper-shelf hardware, or wide halls where $R_h \gg |\Delta z|$)!
2. **Global Mirror-Image Ghost Symmetry ($z \leftrightarrow 2 z_c - z$):** For *every* emitter position $\mathbf{p} = (x, y, z)^T$ anywhere in $\mathbb{R}^3$, its ceiling reflection $\mathbf{p}_{\text{mirror}} = (x, y, 2 z_c - z)^T$ satisfies

   $$\|\mathbf{p}_{\text{mirror}} - \mathbf{a}_i\|_2 = \sqrt{(x - a_{ix})^2 + (y - a_{iy})^2 + (z_c - z)^2} = \|\mathbf{p} - \mathbf{a}_i\|_2 \qquad \forall\, i = 1, \dots, N_a.$$

   The exact likelihood is strictly bimodal across $z = z_c$; any emitter within $0.35\text{ m}$ of $z_c = 2.45\text{ m}$ has an equally valid mirror ghost *still inside* the $2.80\text{ m}$ room!
3. **Exact Rank Deficiency Under Any Unknown Common Range Bias $b$ (TDOA / Uncalibrated Initiator Offset / Uniform NLOS Offset):** Augmenting the state to $(\mathbf{p}, b) \in \mathbb{R}^4$ appends column $\mathbf{1}_4 = [1, 1, 1, 1]^T$ to $\mathbf{J}$. At $(0, 0, z)$ (and approximately everywhere beneath a flat ceiling), the third column of $\mathbf{J}$ is $\mathbf{J}_{:,3} = \left[-\frac{\Delta z}{d}, -\frac{\Delta z}{d}, -\frac{\Delta z}{d}, -\frac{\Delta z}{d}\right]^T = -\frac{\Delta z}{d}\,\mathbf{1}_4$—**strictly collinear with the bias column!** Consequently, $\operatorname{rank}(\mathbf{J}_{\text{aug}}) = 3 < 4$, $\det(\mathbf{J}_{\text{aug}}^T \mathbf{J}_{\text{aug}}) = 0$, and **$\operatorname{VDOP} = \infty$ even at room center $z = 1.20\text{ m}$!** $\square$

**How SeeFi defeats all three pathologies (`default_anchors` in [`localize.rs`](../../crates/seefi-core/src/localize.rs#L96-L126)):** SeeFi intentionally **staggers** the four corner anchors vertically in a tetrahedral checkerboard—`FTM-1` and `FTM-3` high at $z = 2.45\text{ m}$, `FTM-2` and `FTM-4` low at $z = 1.15\text{ m}$ ($\Delta z_{\text{stagger}} = 1.30\text{ m}$), plus `UCA-4` at $z = 1.45\text{ m}$! Alternating anchor heights breaks mirror symmetry globally, eliminates collinearity with $\mathbf{1}_{N_a}$, and keeps $\operatorname{VDOP}$ bounded across the **entire** vertical volume of the `6.0 × 5.0 × 2.8 m` room.

**Verified numerical comparison ($\sigma = 0.14\text{ m}$, $\chi^2_3(0.95) = 7.8147279$, exact `localize.rs` coordinates):**

| Test Point $(x, y, z)\text{ m}$ | Anchor Layout | $\operatorname{HDOP}$ | $\operatorname{VDOP}$ | $\operatorname{PDOP}$ | Cond. $\kappa(\mathbf{\Sigma}^{1/2})$ | 95% Ellipsoid Semi-Axes $(r_1, r_2, r_3)$ |
|---|---|---:|---:|---:|---:|---|
| Room Center `(0.00, 0.00, 1.20)` | **SeeFi 5-anchor staggered** | `0.947` | `2.204` | `2.399` | `3.82` | `(0.226, 0.293, 0.863) m` |
| Room Center `(0.00, 0.00, 1.20)` | 4-corner staggered `2.45 / 1.15` | `1.046` | `2.227` | `2.460` | `3.36` | `(0.260, 0.317, 0.871) m` |
| Room Center `(0.00, 0.00, 1.20)` | 4-corner ceiling-only `z = 2.45` | `1.074` | `1.576`* | `1.907`* | `2.30`* | `(0.268, 0.324, 0.617) m`* |
| `5 GHz AP` `(-1.30, 1.55, 1.85)` | **SeeFi 5-anchor staggered** | `0.983` | `2.576` | `2.757` | `4.09` | `(0.249, 0.253, 1.019) m` |
| `5 GHz AP` `(-1.30, 1.55, 1.85)` | 4-corner ceiling-only `z = 2.45` | `1.070` | `2.628` | `2.837` | `4.11` | `(0.251, 0.329, 1.031) m` |
| Near Ceiling `(0.00, 0.00, 2.25)` | **SeeFi 5-anchor staggered** | `0.976` | **`2.198`** | **`2.405`** | **`3.89`** | **`(0.222, 0.302, 0.863) m`** |
| Near Ceiling `(0.00, 0.00, 2.25)` | 4-corner ceiling-only `z = 2.45` | `1.020` | **`9.354`** | **`9.409`** | **`14.40`** | **`(0.254, 0.308, 3.661) m`** |
| Coplanar Limit `(0.00, 0.00, 2.40)` | **SeeFi 5-anchor staggered** | `0.985` | **`1.963`** | **`2.196`** | **`3.47`** | **`(0.222, 0.305, 0.772) m`** |
| Coplanar Limit `(0.00, 0.00, 2.40)` | 4-corner ceiling-only `z = 2.45` | `1.018` | **`37.365`** | **`37.379`** | **`57.60`** | **`(0.254, 0.307, 14.623) m`** |

*\*Caution on the `z = 1.20 m` ceiling-only row:* In a compact $6 \times 5\text{ m}$ room with **perfectly zero unknown range bias**, desk height sits $1.25\text{ m}$ below the ceiling ($\psi = 18.5^\circ$), giving a deceptively benign local $\operatorname{VDOP} = 1.576$—yet it still suffers the exact mirror ghost at $z = 3.70\text{ m}$, collapses to $\operatorname{VDOP} = \infty$ under any unknown common FTM bias $b$, and explodes to a **`3.66 m`–`14.62 m` vertical uncertainty cigar** (taller than the room itself!) for any upper-wall emitter near $z = 2.25$–$2.40\text{ m}$, while SeeFi's staggered geometry stays rock-solid at `0.77–0.86 m`!

---

## 5. Coherent SDR Hardware & Single-Laptop Walk-Around Synthetic Multilateration

Translating Sections 1–4 from verified synthetic physics into physical instrumentation spans two opposite ends of the hardware cost spectrum: (1) a dedicated **4–5 channel phase-coherent SDR array** (such as KrakenSDR) delivering genuine degree-level MUSIC AoA, and (2) **zero-extra-hardware single-laptop walk-around Wi-Fi scanning**, whose severe statistical and physical limits must be stated with complete epistemic honesty.

### 5.1 Phase-Coherent 4–5 Channel SDR Calibration (KrakenSDR Architecture)

True array processing requires that every receiver channel $m \in \{0, \dots, M-1\}$ share both **frequency coherence** (zero differential CFO across channels) and **known relative phase/sample alignment** (zero uncalibrated phase drift or sample slip).

#### Why a Shared Clock Alone Is NOT Phase Coherence

The 5-channel **KrakenSDR** (evolution of KerberosSDR) drives five RTL2832U + R820T2 receiver front-ends from a **single shared $28.8\text{ MHz}$ TCXO reference clock**. While sharing the clock guarantees identical sample rates and eliminates continuous phase rotation (differential CFO $= 0$), each R820T2 tuner contains its own independent **fractional-N PLL synthesizer**. Consequently:
1. **Random per-retune PLL phase lock:** Every time the center frequency $f_c$ changes (or after power-on), each tuner locks with an arbitrary static phase offset $\psi_m^{\text{PLL}} \in [0, 2\pi)$!
2. **Asynchronous USB bulk-transfer start:** Each RTL2832U ADC stream starts over USB at an independent integer sample offset $\Delta n_m \in \mathbb{Z}$ (and can occasionally slip by $\pm 1$–$N$ samples under USB hub congestion).
3. **Thermal & cable phase drift:** Temperature gradients across the five R820T2 dies and coax feedlines cause slow differential phase drift ($\sim 0.5^\circ$–$2^\circ / {}^\circ\text{C}$).

#### Correlated Noise-Source Calibration Algorithm

KrakenSDR solves all three hardware imperfections using an onboard **broadband correlated noise diode** routed through an equal-length 5-way RF splitter and SPDT RF switches directly ahead of the five LNAs. During a calibration burst ($T_{\text{cal}} \approx 50$–$200\text{ ms}$), the antennas are disconnected and all $M$ channels digitize the exact same broadband noise $w_{\text{cal}}(t)$:

$$x_m^{\text{cal}}[n] = g_m\, w_{\text{cal}}[n - \Delta n_m] + \nu_m[n], \qquad m = 0, \dots, M - 1,$$

where $g_m = |g_m| e^{j\phi_m^{\text{cal}}} \in \mathbb{C}$ absorbs both LNA gain mismatch and PLL + splitter phase offset, and $\nu_m[n]$ is independent per-channel thermal noise. Calibration proceeds in two exact steps (taking $< 5\text{ ms}$ in pure Rust):

1. **Integer sample-slip alignment:** Compute the circular FFT cross-correlation $R_{m,0}[\ell] = \operatorname{IFFT}\bigl(\operatorname{FFT}(x_m^{\text{cal}})\,\operatorname{FFT}(x_0^{\text{cal}})^*\bigr)$ against reference channel $0$, locate $\widehat{\Delta n}_m = \arg\max_\ell |R_{m,0}[\ell]|$, and shift channel $m$'s ring buffer by $-\widehat{\Delta n}_m$ samples.
2. **Complex gain/phase equalization:** On the sample-aligned calibration burst of $K_{\text{cal}}$ samples, estimate the exact MMSE complex transfer ratio relative to channel $0$:

   $$\hat{g}_m = \frac{\sum_{n=0}^{K_{\text{cal}}-1} x_m^{\text{cal}}[n + \widehat{\Delta n}_m]\,\bigl(x_0^{\text{cal}}[n]\bigr)^*}{\sum_{n=0}^{K_{\text{cal}}-1} \bigl|x_0^{\text{cal}}[n]\bigr|^2}, \qquad \tilde{x}_m[n] = \frac{1}{\hat{g}_m}\, x_m[n + \widehat{\Delta n}_m].$$

   The residual calibration phase variance is $\sigma_{\phi,\text{cal}}^2 \approx \frac{1}{2 K_{\text{cal}} \cdot \text{SNR}_{\text{cal}}}$; for $K_{\text{cal}} = 2^{16}$ samples at $\text{SNR}_{\text{cal}} = 10\text{ dB}$, $\sigma_{\phi,\text{cal}} \approx 0.05^\circ$ (far below the $\sim 1^\circ$–$2^\circ$ switch/splitter asymmetry floor!).

**Residual Phase-Error Impact on UCA MUSIC:** A static uncalibrated phase perturbation $\delta\boldsymbol{\phi}$ ($\sigma_\phi$ RMS per element) tilts the effective steering vector as $\tilde{\mathbf{a}} \approx \mathbf{a} + j\,\operatorname{diag}(\mathbf{a})\delta\boldsymbol{\phi}$, inducing an irreducible high-SNR bearing bias floor scaling as

$$\sigma_{\theta,\text{cal}} \approx \frac{\sigma_\phi}{\sqrt{M/2}\,(2\pi R / \lambda)}.$$

At $M = 5, R = 0.42\lambda$ ($2\pi R/\lambda = 2.639$, $\sqrt{M/2} = 1.581$), a $5^\circ$ uncalibrated channel phase drift induces $\sigma_{\theta,\text{cal}} \approx 1.2^\circ$ RMS bearing bias (and up to $2.5^\circ$–$4^\circ$ peak bias in two-source scenarios where noise-subspace orthogonality degrades), while a $20^\circ$ drift completely destroys close-source MUSIC resolution. Re-calibrating automatically on every retune and periodically every $5$–$15\text{ min}$ (or whenever temperature changes by $> 2^\circ\text{C}$) keeps residual phase error under $1^\circ$–$2^\circ$.

**Pure-Rust Integration Boundary (Zero Python / Zero FFI in `seefi-core`):** Consistent with [Monograph 10](10-language-stack-and-minimal-dependency-architecture.md), SeeFi rejects embedding Python DAQ stacks inside the core engine. Live KrakenSDR ingestion belongs in a dedicated subprocess adapter (emitting binary calibrated covariance frames or phase-aligned IQ streams with explicit calibration-age and USB-slip provenance metadata over stdin/pipe/UDP) consumed by `seefi-core`'s zero-dependency Rust solvers—marking any frame with stale calibration or detected sample slip as `unavailable` rather than silently plotting corrupted bearings.

### 5.2 Zero-Extra-Hardware Walk-Around Wi-Fi AP Localization: Log-Distance Fisher Bounds

Can a user with **only a single ordinary laptop** (no KrakenSDR, no FTM anchor infrastructure) localize a stationary Wi-Fi access point by walking around a room while recording beacon RSSI at known waypoints $\{\mathbf{a}_1, \dots, \mathbf{a}_K\} \subset \mathbb{R}^2$? Mathematically, this constructs a **synthetic aperture of incoherent power measurements**—a non-phase-coherent multilateration problem governed by the **log-distance log-normal shadowing model** (Patwari et al. 2005):

$$P_i = P_0 - 10 n \log_{10}\!\left(\frac{d_i(\mathbf{p})}{d_0}\right) + \eta_i, \qquad d_i(\mathbf{p}) = \|\mathbf{p} - \mathbf{a}_i\|_2, \qquad \eta_i \sim \mathcal{N}(0, \sigma_{\text{sh}}^2),$$

where $P_0$ is the received power (dBm) at reference distance $d_0 = 1\text{ m}$, $n \in [2.0, 4.0]$ is the indoor path-loss exponent, and $\sigma_{\text{sh}} \in [3, 6]\text{ dB}$ is the log-normal shadowing standard deviation.

#### Exact $2 \times 2$ and $4 \times 4$ Nuisance-Parameter Fisher Information Matrices

Differentiating $\mu_i(\mathbf{p}) = P_0 - \frac{10 n}{\ln 10}\ln d_i(\mathbf{p})$ with respect to $\mathbf{p} = [x, y]^T$ gives

$$\nabla_{\mathbf{p}}\mu_i(\mathbf{p}) = -\frac{10 n}{\ln 10}\,\frac{\mathbf{p} - \mathbf{a}_i}{d_i(\mathbf{p})^2} = -\frac{\gamma_{\text{PL}}}{d_i(\mathbf{p})}\,\mathbf{u}_i, \qquad \gamma_{\text{PL}} := \frac{10 n}{\ln 10}, \qquad \mathbf{u}_i := \frac{\mathbf{p} - \mathbf{a}_i}{d_i(\mathbf{p})}.$$

Assuming **idealized i.i.d.** shadowing $\boldsymbol{\eta} \sim \mathcal{N}(\mathbf{0}, \sigma_{\text{sh}}^2 \mathbf{I}_K)$ and known $(P_0, n)$, the exact $2 \times 2$ Fisher Information Matrix is (Patwari et al. 2005):

$$\mathbf{F}_{\text{RSS}}(\mathbf{p}) = \left(\frac{10 n}{\sigma_{\text{sh}} \ln 10}\right)^2 \sum_{i=1}^{K} \frac{(\mathbf{p} - \mathbf{a}_i)(\mathbf{p} - \mathbf{a}_i)^T}{\|\mathbf{p} - \mathbf{a}_i\|_2^4} = \left(\frac{10 n}{\sigma_{\text{sh}} \ln 10}\right)^2 \sum_{i=1}^{K} \frac{1}{d_i^2}\,\mathbf{u}_i \mathbf{u}_i^T.$$

**Fundamental scaling law (contrast with FTM!):** Notice the $1 / d_i^2$ factor inside $\mathbf{F}_{\text{RSS}}$! For $K$ waypoints uniformly distributed on a circle of radius $d$ around the AP ($\sum \mathbf{u}_i \mathbf{u}_i^T = \frac{K}{2}\mathbf{I}_2$), the per-axis CRLB is

$$\sigma_x = \sigma_y \ge \frac{\sigma_{\text{sh}} \ln 10}{10 n}\,\frac{d}{\sqrt{K / 2}} = 0.23026\,\frac{\sigma_{\text{sh}}}{n}\,\frac{d}{\sqrt{K / 2}},$$

with 2D $95\%$ confidence radius $R_{95} = \sqrt{\chi^2_2(0.95)}\,\sigma_x = \sqrt{5.9915}\,\sigma_x = 2.4477\,\sigma_x$ and 2D Circular Error Probable $\operatorname{CEP}_{50} = 1.1774\,\sigma_x$. **Unlike FTM (whose range precision is invariant to distance at fixed SNR), RSS localization error grows linearly with distance $d$** because $1\text{ dB}$ represents a fixed *fractional* range error $\frac{\Delta d}{d} = \frac{\ln 10}{10 n} \approx 7.7\%$–$9.2\%$!

**Exact verified i.i.d. CRLB table (optimistic lower bound before shadowing correlation & nuisance parameters):**

| Distance $d$ | Path-Loss $n$ | Shadowing $\sigma_{\text{sh}}$ | Independent Samples $K$ | $\sigma_x = \sigma_y$ | 2D $\operatorname{CEP}_{50}$ | 2D $95\%$ Radius $R_{95}$ |
|---:|---:|---:|---:|---:|---:|---:|
| `2.0 m` | `2.5` | `3.0 dB` | `16` | `0.195 m` | `0.230 m` | `0.478 m` |
| `2.0 m` | `2.5` | `5.0 dB` | `16` | `0.326 m` | `0.383 m` | `0.797 m` |
| `4.0 m` | `2.5` | `3.0 dB` | `16` | `0.391 m` | `0.460 m` | `0.956 m` |
| `4.0 m` | `2.5` | `5.0 dB` | `16` | `0.651 m` | `0.767 m` | `1.594 m` |
| `4.0 m` | `3.5` | `5.0 dB` | `16` | `0.465 m` | `0.548 m` | `1.139 m` |
| `8.0 m` | `2.5` | `5.0 dB` | `16` | `1.303 m` | `1.534 m` | `3.188 m` |
| `8.0 m` | `2.5` | `5.0 dB` | `64` | `0.651 m` | `0.767 m` | `1.594 m` |

**Nuisance-Parameter Schur Complement — Why Walking Only a Perimeter Fails:** In practice, neither the AP's EIRP reference $P_0$ nor the room's path-loss exponent $n$ is known beforehand; the solver must jointly estimate $\boldsymbol{\theta} = [x, y, P_0, n]^T \in \mathbb{R}^4$ with Jacobian rows

$$\mathbf{J}_i^{(4)} = \begin{bmatrix} -\frac{\gamma_{\text{PL}}(x - a_{ix})}{d_i^2} & -\frac{\gamma_{\text{PL}}(y - a_{iy})}{d_i^2} & 1 & -10\log_{10} d_i \end{bmatrix}.$$

Partitioning the $4 \times 4$ Fisher matrix into position ($\mathbf{A}_{pp}$) and nuisance ($\mathbf{D}_{\nu\nu}$) blocks yields the effective position Fisher matrix via Schur complement $\mathbf{F}_{\text{eff}} = \mathbf{A}_{pp} - \mathbf{B}_{p\nu}\mathbf{D}_{\nu\nu}^{-1}\mathbf{B}_{p\nu}^T$. Notice the immediate geometric trap: if the operator walks along a symmetric circle of constant radius $d_i \equiv d$ around the AP, the fourth column $-10\log_{10} d_i$ is **constant and strictly collinear with column 3 (`1`)**, making $\mathbf{D}_{\nu\nu}$ **rank-deficient**! To decouple $(P_0, n)$ from $(x, y)$, a walk-around survey **must span both azimuth ($360^\circ$ angular encirclement) and radial depth** (moving both close to and far from the AP).

### 5.3 Honest Epistemic & Physical Failure Modes of Walk-Around RSS Localization

The i.i.d. table above is a **strictly optimistic floor** that dramatically understates real-world single-laptop walk-around uncertainty unless four dominant physical error sources are modeled explicitly:

1. **Spatial Correlation of Log-Normal Shadowing (Gudmundson 1991):** Indoor shadowing is caused by static furniture, studs, and room geometry—not white noise! Two RSSI readings taken $10\text{ cm}$ apart experience nearly identical shadowing, obeying the exponential spatial autocovariance

   $$\bigl[\mathbf{C}_{\text{sh}}\bigr]_{i,k} = \sigma_{\text{sh}}^2\,\exp\!\left(-\frac{\|\mathbf{a}_i - \mathbf{a}_k\|_2}{d_{\text{corr}}}\right) + \sigma_{\text{fast}}^2\,\delta_{ik}, \qquad d_{\text{corr}} \approx 1.0\text{–}2.0\text{ m indoor}.$$

   The true generalized Fisher covariance is therefore $\mathbf{\Sigma}_{\text{corr}} = (\mathbf{J}^T \mathbf{C}_{\text{sh}}^{-1} \mathbf{J})^{-1}$, **NOT** $\sigma_{\text{sh}}^2(\mathbf{J}^T\mathbf{J})^{-1}$! In a `6 × 5 m` room ($30\text{ m}^2$) with $d_{\text{corr}} = 1.5\text{ m}$, there are at most $K_{\text{eff}} \approx 10$–$15$ statistically independent shadowing cells regardless of whether the laptop logs $K = 20$ or $K = 10{,}000$ beacons! Plugging $K = 10{,}000$ into an i.i.d. Fisher formula fabricates fake `3 cm` error ellipses when the true correlated 95% uncertainty remains **`1.0–2.5 m`**!
2. **Operator Body Blockage Bias (`6–12 dB`):** At $2.4$–$5\text{ GHz}$, the water-rich human torso attenuates Wi-Fi signals by $6$–$12\text{ dB}$ ([Monograph 01](01-rf-channel-physics-and-inverse-limits.md)). Carrying a laptop in front of the chest turns the receiver into a directional cardioid pointed *away* from the operator's body—creating a systematic directional bias that drags the estimated AP position $1$–$3\text{ m}$ toward whichever wall the operator faced while walking!
3. **Anisotropic Wall Loss & Non-Stationary AP Power / Beamforming:** Crossing a single interior drywall partition (`-3.2 dB`) or concrete wall (`-10 dB`) breaks the isotropic radial log-distance model, while modern 802.11ax/be APs apply transmit beamforming (TxBF) and dynamic power control across frames.
4. **Waypoint Pose / Odometry Drift:** Without external motion capture or surveyed floor markers, human pacing or smartphone/laptop IMU dead-reckoning injects anchor coordinate error $\sigma_{\text{pose}} \approx 0.3$–$1.0\text{ m}$, inflating variance via errors-in-variables.

**Epistemic verdict for SeeFi:** Single-laptop walk-around RSS multilateration is an honest, zero-hardware **room-level coarse AP finder (`1.5–4.0 m` 95% uncertainty)** when paired with Gudmundson correlated-shadowing covariance and explicit bias disclaimers—**never** a decimeter substitute for 802.11mc/az FTM or coherent KrakenSDR UCA MUSIC.

---

## 6. Codebase Audit & Concrete Pure-Rust Engineering Roadmap for SeeFi

Comparing the theoretical foundations derived in Sections 1–5 directly against SeeFi's current pure-Rust localization module ([`crates/seefi-core/src/localize.rs`](../../crates/seefi-core/src/localize.rs)) yields a sharp audit of what is already mathematically sound and five targeted, zero-dependency pure-Rust upgrades required before ingesting live RF hardware:

| Component in `localize.rs` | Current Mathematical Status | Live-Hardware Readiness Gap & Pure-Rust Upgrade Path |
|---|---|---|
| `jacobi_sym_8x8` + $8\times 8$ real-symmetric Hermitian lift (lines 411–448, 574–630) | **Exact** (proved in Theorem 2.1); zero-dep `f64`, `#![forbid(unsafe_code)]`, $< 15\ \mu\text{s}$ | Generalize to const-generic `jacobi_sym<const N: usize>` so $M = 5$ KrakenSDR (`10 × 10` lift) and SpotFi (`60 × 60` lift) share one verified kernel; assert spectral-gap guard `evals[noise_dim] - evals[noise_dim - 1] > eps`. |
| `compute_uca_music_spectrum` (`M = 4, R = 0.42\lambda`, lines 334–492) | Exact on uncorrelated synthetic sources; `0.68°` worst-case error matches $0.198^\circ$ CRLB + $1^\circ$ grid | **(1) Parity ambiguity (Thm. 1.1):** Switch default hardware profile to **$M = 5, R = 0.42\lambda$** (KrakenSDR, zero ambiguity, `-4.46 dB` sidelobes) or cap $M = 4$ at $R \le 0.33\lambda$. **(2) Coherent multipath:** Add Mathews–Zoltowski phase-mode transform + FBSS (or multi-subcarrier SpotFi smoothing) and pre-whitened MDL source-count estimation with `unavailable` abstention. **(3) Sub-degree peaks:** Add 3-point quadratic interpolation around each circular peak to remove the $0.289^\circ$ grid floor. |
| `solve_ftm_3d` (lines 249–330) | **Exact** damped Gauss–Newton / LM + analytical Jacobian + exact `chi2_3(0.95) = 7.8147` 3D Fisher ellipsoids | **(1) NLOS robustness:** Wrap the existing 3×3 normal-equation loop in asymmetric NLOS Huber IRLS ($\delta_+ = 1.345, \delta_- = 2.5$) with outlier count reporting. **(2) Honest GDOP rendering:** Line 315 clamps displayed radii to `[0.14, 1.45] m`; return raw unclamped `ellipsoid_radii_raw_m` alongside display radii and raise an explicit `GDOP_HIGH` / `CLIPPED` visual warning whenever VDOP exceeds `4.0` or any semi-axis exceeds `1.45 m`! |
| `default_anchors` (lines 96–126) | **Optimal vertical stagger** (`2.45 m / 1.15 m` corners + `1.45 m` UCA), keeping `VDOP = 1.96–2.58` everywhere | Add a pre-deployment geometry validator (`validate_anchor_gdop`) that warns operators immediately if imported room anchors are coplanar (e.g., all ceiling-mounted), computing exact worst-case room `VDOP` before a single measurement is collected. |
| Live hardware ingestion (pending bench qualification) | Synthetic-only (`SourceKind::Synthetic`) | Keep `seefi-core` at `0` crates; add subprocess pipe adapters in `seefi-cli` / `seefi-ui` for (a) Linux `iw` / ESP32-S3/C5 802.11mc FTM JSON/binary frames and (b) KrakenSDR noise-calibrated covariance snapshots carrying explicit calibration-age and USB-slip quality flags, plus an optional honest walk-around RSS mode with mandatory Gudmundson correlated-shadowing ellipses. |

---

## 7. References

1. **Barabell, A. J. (1983).** *Improving the resolution performance of eigenstructure-based direction-finding algorithms.* Proc. IEEE ICASSP, pp. 336–339.
2. **Capon, J. (1969).** *High-resolution frequency-wavenumber spectrum analysis.* Proc. IEEE, 57(8), 1408–1418.
3. **Friedlander, B., & Weiss, A. J. (1991).** *Direction finding in the presence of mutual coupling.* IEEE Trans. Antennas Propag., 39(3), 273–284.
4. **Gavish, M., & Weiss, A. J. (1996).** *Array geometry for ambiguity resolution in direction finding.* IEEE Trans. Antennas Propag., 44(6), 889–895.
5. **Golub, G. H., & Van Loan, C. F. (2013).** *Matrix Computations* (4th ed.). Johns Hopkins University Press.
6. **Gudmundson, M. (1991).** *Correlation model for shadow fading in mobile radio systems.* Electronics Letters, 27(23), 2145–2146.
7. **Gupta, I. J., & Ksienski, A. A. (1983).** *Effect of mutual coupling on the performance of adaptive arrays.* IEEE Trans. Antennas Propag., 31(5), 785–791.
8. **Huber, P. J. (1964).** *Robust estimation of a location parameter.* Annals of Mathematical Statistics, 35(1), 73–101.
9. **Ibrahim, M., Liu, H., Jawahar, M., Nguyen, V., Gruteser, M., Howard, R., Yu, B., & Bai, F. (2018).** *Verification: Accuracy evaluation of WiFi fine time measurements on an open platform.* Proc. ACM MobiCom 2018, pp. 417–427.
10. **IEEE Std 802.11-2016** (incorporating IEEE 802.11mc Fine Timing Measurement) & **IEEE Std 802.11az-2022** (*Amendment 4: Enhancements for Positioning*).
11. **Kay, S. M. (1993).** *Fundamentals of Statistical Signal Processing: Estimation Theory.* Prentice Hall.
12. **Kotaru, M., Joshi, K., Bharadia, D., & Katti, S. (2015).** *SpotFi: Decimeter level localization using WiFi.* Proc. ACM SIGCOMM 2015, pp. 269–282.
13. **Krim, H., & Viberg, M. (1996).** *Two decades of array signal processing research: The parametric approach.* IEEE Signal Processing Magazine, 13(4), 67–94.
14. **Mathews, C. P., & Zoltowski, M. D. (1994).** *Eigenstructure techniques for 2-D angle estimation with uniform circular arrays.* IEEE Trans. Signal Process., 42(9), 2395–2407.
15. **Patwari, N., Ash, J. N., Kyperountas, S., Hero, A. O., Moses, R. L., & Correal, N. S. (2005).** *Locating the nodes: Cooperative localization in wireless sensor networks.* IEEE Signal Processing Magazine, 22(4), 54–69.
16. **Pillai, S. U., & Kwon, B. H. (1989).** *Forward/backward spatial smoothing techniques for coherent signal identification.* IEEE Trans. Acoust., Speech, Signal Process., 37(1), 8–15.
17. **Qi, Y., Kobayashi, H., & Suda, H. (2006).** *Analysis of wireless geolocation in a non-line-of-sight environment.* IEEE Trans. Wireless Commun., 5(3), 672–681.
18. **Roy, R., & Kailath, T. (1989).** *ESPRIT—Estimation of signal parameters via rotational invariance techniques.* IEEE Trans. Acoust., Speech, Signal Process., 37(7), 984–995.
19. **Schmidt, R. O. (1986).** *Multiple emitter location and signal parameter estimation.* IEEE Trans. Antennas Propag., 34(3), 276–280.
20. **Shan, T.-J., Wax, M., & Kailath, T. (1985).** *On spatial smoothing for direction-of-arrival estimation of coherent signals.* IEEE Trans. Acoust., Speech, Signal Process., 33(4), 806–811.
21. **Shen, Y., & Win, M. Z. (2010).** *Fundamental limits of wideband localization—Part I: A general framework.* IEEE Trans. Information Theory, 56(10), 4956–4980.
22. **Stoica, P., & Nehorai, A. (1989).** *MUSIC, maximum likelihood, and Cramér–Rao bound.* IEEE Trans. Acoust., Speech, Signal Process., 37(5), 720–741.
23. **Stoica, P., & Nehorai, A. (1990).** *Performance study of conditional and unconditional direction-of-arrival estimation.* IEEE Trans. Acoust., Speech, Signal Process., 38(10), 1783–1795.
24. **Van Trees, H. L. (2002).** *Optimum Array Processing: Part IV of Detection, Estimation, and Modulation Theory.* Wiley-Interscience.
25. **Vasisht, D., Kumar, S., & Katabi, D. (2016).** *Decimeter-level localization with a single WiFi access point.* Proc. USENIX NSDI 2016, pp. 165–178.
26. **Wax, M., & Kailath, T. (1985).** *Detection of signals by information theoretic criteria.* IEEE Trans. Acoust., Speech, Signal Process., 33(2), 387–392.
27. **Xiong, J., & Jamieson, K. (2013).** *ArrayTrack: A fine-grained indoor location system.* Proc. USENIX NSDI 2013, pp. 71–84.
