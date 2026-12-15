# RF Channel Physics, Material Electromagnetics, and Inverse-Problem Limits for Indoor Wireless Sensing

> **Epistemic Status & Scope:** This monograph is a **foundational RF propagation theory and literature synthesis**, not a report of SeeFi measurements. As documented in [README.md](../../README.md) and [docs/research.md](../research.md), SeeFi (repository slug: *RoomWave*) is at the design stage only: no SDR capture, Wi-Fi CSI recording, hardware qualification, or sensing experiment has been run. Every quantitative figure in this document is explicitly labeled as either an **analytical / physical-model calculation** (derived from closed-form physics or standardized ITU-R constitutive models) or an **empirical measurement from a cited published source**. No claim here qualifies any specific room, radio chipset, or future SeeFi prototype.

---

## 1. Purpose, Epistemic Boundaries, and Alignment with SeeFi

Popular demonstrations of wireless sensing frequently compress four physically distinct measurement regimes—received power spectrum, narrowband Channel State Information (CSI), wideband active reflection radar, and coherent RF holography—into a single metaphor of "seeing through walls with Wi-Fi" ([how-wifi-sensing-works.md](../how-wifi-sensing-works.md)). Treating those regimes as interchangeable obscures the physical invariants that govern what a radio receiver actually observes and what remains fundamentally unobservable regardless of software sophistication.

This monograph establishes the electromagnetic, statistical-channel, and inverse-problem foundations behind SeeFi's architecture and test plan ([docs/research.md](../research.md), [docs/visual-direction.md](../visual-direction.md)). Specifically, it derives from first principles:

1. How indoor radio waves propagate, scatter, and evolve in time—and why standard wireless communications assumptions (WSSUS) break down in indoor sensing.
2. How Fresnel zone geometry produces both sub-wavelength motion sensitivity and fundamental spatial/phase blind spots, while rendering motionless targets indistinguishable from static room clutter without fragile baselines or excluded vital-sign sensing.
3. How building materials attenuate, reflect, refract, and trap microwave energy across the 2.4 GHz, 5 GHz, and 6 GHz bands—explaining why walls are dispersive cavities rather than transparent optical windows.
4. Why recovering a 3D indoor scene from narrowband or low-aperture RF observations is severely Hadamard ill-posed, bounded by diffraction, bandwidth, integration-time, Cramér-Rao, and phase-loss limits.
5. How these physical limits map directly onto SeeFi's three initial workstreams (Issues #1, #2, and #3) and its strict privacy boundaries: no person identification, no body-pose or vital-sign collection, no hidden monitoring, no testing through shared or neighbor walls, and no labeling of a quiet or still interval as "empty."

---

## 2. Indoor Electromagnetic Wave Propagation and Time-Varying Multipath Channels

### 2.1 From Maxwell's Equations to the Scalar Helmholtz Approximation

In a source-free, linear, isotropic, non-magnetic ($\mu = \mu_0$) indoor medium with spatially varying complex relative permittivity $\varepsilon_{rc}(\mathbf{r}, \omega) = \varepsilon_r'(\mathbf{r}, \omega) - j \varepsilon_r''(\mathbf{r}, \omega)$, time-harmonic electromagnetic fields with time dependence $e^{+j\omega t}$ satisfy the vector wave equation derived from Maxwell's curl equations:

$$
\nabla \times (\nabla \times \mathbf{E}(\mathbf{r})) - k_0^2 \varepsilon_{rc}(\mathbf{r}, \omega) \mathbf{E}(\mathbf{r}) = -j \omega \mu_0 \mathbf{J}_{\text{src}}(\mathbf{r})
$$

where $k_0 = \omega / c = 2\pi / \lambda$ is the free-space wavenumber, $c \approx 2.9979 \times 10^8\text{ m/s}$ is the speed of light in vacuum, and $\mathbf{J}_{\text{src}}(\mathbf{r})$ is the impressed transmitter current density. Using the vector identity $\nabla \times (\nabla \times \mathbf{E}) = \nabla(\nabla \cdot \mathbf{E}) - \nabla^2 \mathbf{E}$ and $\nabla \cdot (\varepsilon_{rc} \mathbf{E}) = 0$ outside source regions gives:

$$
\nabla^2 \mathbf{E}(\mathbf{r}) + k_0^2 \varepsilon_{rc}(\mathbf{r}, \omega) \mathbf{E}(\mathbf{r}) + \nabla\!\left(\mathbf{E}(\mathbf{r}) \cdot \frac{\nabla \varepsilon_{rc}(\mathbf{r}, \omega)}{\varepsilon_{rc}(\mathbf{r}, \omega)}\right) = j \omega \mu_0 \mathbf{J}_{\text{src}}(\mathbf{r})
$$

When polarization coupling at sharp material boundaries ($\nabla \varepsilon_{rc}$) is neglected or each co-polarized field component is treated independently, this reduces to the **scalar inhomogeneous Helmholtz equation**:

$$
\nabla^2 \psi(\mathbf{r}) + k_0^2 \varepsilon_{rc}(\mathbf{r}) \psi(\mathbf{r}) = -s(\mathbf{r})
$$

For indoor RF sensing at $2.4\text{--}6\text{ GHz}$ ($\lambda \approx 5\text{--}12.5\text{ cm}$), it is essential to keep track of **where the scalar ray/Helmholtz approximation fails**:

- **Polarization rotation (depolarization):** Corners, metal studs, rebar grids, and obliquely oriented surfaces couple vertical and horizontal polarizations via the $\nabla(\mathbf{E} \cdot \nabla \ln \varepsilon_{rc})$ term. A linearly polarized receive antenna therefore sees orientation-dependent fading even for fixed scatterer distance.
- **Resonance-regime scattering:** Indoor objects (furniture edges, human limbs, door frames, wall studs) have characteristic dimensions $D_{\text{obj}}$ comparable to $\lambda$ ($k_0 D_{\text{obj}} \sim 1\text{--}30$), placing indoor scattering squarely in the **Mie / resonance and physical-optics transition** rather than pure geometric-optics ray tracing or simple Rayleigh point scattering.
- **Multiple scattering:** Strong reflectors (walls, floors, metal cabinets) re-illuminate one another, making the received field nonlinear in the room's dielectric contrast (Section 5.1).

### 2.2 Complex Baseband Time-Varying Multipath Channel

Under the high-frequency ray / discrete-scatterer abstraction—useful for channel intuition while bearing the caveats above—the received passband waveform is a superposition of a direct line-of-sight (LoS) path (if unblocked) and reflected, diffracted, and transmitted multipath components. In complex baseband representation around carrier frequency $f_c$, the linear time-varying (LTV) channel impulse response is:

$$
h(t, \tau) = \sum_{k=1}^{L(t)} a_k(t) \, e^{-j\left(2\pi f_c \tau_k(t) - \phi_k\right)} \, \delta\!\left(\tau - \tau_k(t)\right)
$$

where, for the $k$-th propagation path at observation time $t$:

- $L(t)$ is the (potentially time-varying) number of active propagation paths;
- $a_k(t) \ge 0$ is the real-valued path amplitude (incorporating antenna gain patterns, $1/d$ spreading, reflection/transmission losses, and scattering cross-section);
- $\tau_k(t) = d_k(t)/c$ is the propagation delay associated with bistatic path length $d_k(t)$;
- $\phi_k$ absorbs reflection/transmission phase shifts (e.g., $\pi$ phase inversion on reflection from an optically denser dielectric or conductor) and static antenna phase offsets.

Taking the Fourier transform with respect to the delay variable $\tau$ yields the **time-varying channel frequency response (CFR)** at baseband offset frequency $f$ (so RF frequency is $f_c + f$):

$$
H(t, f) = \int_{-\infty}^{\infty} h(t, \tau) e^{-j 2\pi f \tau}\, d\tau = \sum_{k=1}^{L(t)} a_k(t) \, e^{-j\left(2\pi (f_c + f)\tau_k(t) - \phi_k\right)}
$$

Notice the dual sensitivity of the phase exponent $2\pi (f_c + f)\tau_k(t)$:

1. **Across carrier time $t$ (fixed $f$):** Because $f_c \gg |f|$ (e.g., $f_c = 5\text{ GHz}$ vs. $|f| \le 10\text{ MHz}$ for a $20\text{ MHz}$ Wi-Fi channel), a tiny path-length change $\Delta d_k$ rotates the carrier phase by $\Delta \Phi_k = -2\pi \Delta d_k / \lambda_c$. A $1.5\text{ cm}$ path-length change at $5\text{ GHz}$ rotates phase by $\pi/2$ radians ($90^\circ$).
2. **Across baseband frequency $f$ (fixed $t$):** The phase slope across frequency is $\frac{\partial \Phi_k}{\partial f} = -2\pi \tau_k(t)$, which encodes the absolute propagation delay $\tau_k$. Resolving two paths in delay requires the differential phase $2\pi B |\tau_1 - \tau_2|$ across bandwidth $B$ to be on the order of $2\pi$ radians (Section 5.2).

> **Propagation channel vs. commodity Wi-Fi CSI:** The ideal electromagnetic CFR $H(t, f)$ above is *not* what a stock Wi-Fi receiver directly hands to software. Commodity OFDM receivers estimate $\hat{H}(t, f_m)$ on discrete subcarriers $f_m$ from packet preambles (Long Training Field), corrupted by unsynchronized TX/RX local oscillators and baseband timing loops:
>
> $$
> \hat{H}(t, f_m) = g_{\text{AGC}}(t) \, e^{-j\left(2\pi f_m \tau_{\text{STO}}(t) + 2\pi f_m \epsilon_{\text{SFO}} t + \theta_{\text{CFO}}(t) + \theta_{\text{PLL}}(t)\right)} H(t, f_m) + w(t, f_m)
> $$
>
> where $g_{\text{AGC}}(t)$ is the receiver Automatic Gain Control step, $\tau_{\text{STO}}(t)$ is packet-detection Symbol Timing Offset, $\epsilon_{\text{SFO}}$ is Sampling Frequency Offset, $\theta_{\text{CFO}}(t)$ is residual Carrier Frequency Offset phase drift, and $\theta_{\text{PLL}}(t)$ is phase-locked-loop random phase offset [Ma et al., 2019]. Consequently, raw single-antenna Wi-Fi CSI phase is scrambled from packet to packet unless referenced against a second co-clocked antenna or calibrated hardware loop.

### 2.3 Bello's WSSUS Framework and the Scattering Function

In his foundational paper, Bello [1963] introduced a dual-domain statistical characterization of randomly time-varying linear channels. The **delay-Doppler spreading function** $U(\tau, \nu)$ is the Fourier transform of $h(t, \tau)$ over observation time $t$:

$$
U(\tau, \nu) = \int_{-\infty}^{\infty} h(t, \tau) e^{-j 2\pi \nu t}\, dt
$$

where $\nu$ denotes Doppler frequency shift. Bello's **Wide-Sense Stationary Uncorrelated Scattering (WSSUS)** assumption imposes two strong statistical constraints:

1. **Wide-Sense Stationarity (WSS) in time $t$:** Channel second-order statistics depend only on time lag $\Delta t = t_2 - t_1$ (equivalently, components with different Doppler shifts $\nu_1 \neq \nu_2$ are uncorrelated).
2. **Uncorrelated Scattering (US) in delay $\tau$:** Scatterers at distinct delays $\tau_1 \neq \tau_2$ have uncorrelated complex gains (equivalently, channel statistics in frequency depend only on frequency separation $\Delta f = f_2 - f_1$).

Under WSSUS, the autocorrelation of $h(t, \tau)$ collapses to:

$$
R_h(t_1, t_2; \tau_1, \tau_2) = \mathbb{E}\!\left[h(t_1, \tau_1) h^*(t_2, \tau_2)\right] = P_h(\Delta t; \tau_1) \, \delta(\tau_1 - \tau_2)
$$

and the time-frequency correlation function $R_H(\Delta t, \Delta f) = \mathbb{E}\!\left[H(t, f) H^*(t + \Delta t, f + \Delta f)\right]$ forms a 2D Fourier transform pair with the **scattering function** $S(\tau, \nu)$:

$$
S(\tau, \nu) = \iint_{-\infty}^{\infty} R_H(\Delta t, \Delta f) \, e^{j 2\pi \Delta f \tau} e^{-j 2\pi \Delta t \nu} \, d\Delta f \, d\Delta t
$$

Integrating $S(\tau, \nu)$ over $\nu$ yields the **Power Delay Profile (PDP)** $P(\tau) = \int S(\tau, \nu)\,d\nu$, and integrating over $\tau$ yields the **Doppler Power Spectrum** $P_D(\nu) = \int S(\tau, \nu)\,d\tau$.

### 2.4 Why Indoor RF Sensing Violates WSSUS

While WSSUS is a productive abstraction for aggregate cellular link-budget design, **indoor RF sensing violates both WSS and US systematically** [Matz, 2005]:

1. **Non-stationarity (violation of WSS):** In indoor sensing, the physical phenomenon of interest is explicitly a *localized, non-stationary perturbation*—a fixture moving along a finite track, a door opening, or a body traversing a room. As the scatterer moves, its path delay $\tau_k(t)$, Doppler shift $\nu_k(t)$, and shadowing/diffraction amplitude $a_k(t)$ drift continuously, and paths appear or vanish as lines of sight are blocked or unblocked. Thus $R_h(t_1, t_2; \tau_1, \tau_2)$ depends on absolute time $t$, not merely lag $\Delta t$; the channel requires a time-localized generalization such as Matz's local scattering function [Matz, 2005].
2. **Correlated specular and clustered scattering (violation of US):** Indoor waves do not scatter from a dense continuum of independent microscopic scatterers. As demonstrated empirically by Saleh and Valenzuela [1987], indoor multipath arrives in **clusters** tied to room geometry (walls, floor, ceiling, large furniture). Moreover, moving a single physical object simultaneously modulates its single-bounce specular path *and* multiple higher-order bounce paths (e.g., TX–object–wall–RX and TX–wall–object–RX) at different delays $\tau_k \neq \tau_m$. Because those distinct delays are driven by the same physical displacement, their complex amplitudes and phases are deterministically correlated, violating $\delta(\tau_1 - \tau_2)$.
3. **Near-field / Fresnel-region geometry (violation of planar far-field scattering):** The Fraunhofer far-field boundary for a scatterer or aperture of extent $D_{\text{obj}}$ is $R_{\text{ff}} = 2 D_{\text{obj}}^2 / \lambda$. At $5\text{ GHz}$ ($\lambda = 6.0\text{ cm}$), a $1.0\text{ m}$ reflective panel or doorway has $R_{\text{ff}} \approx 33\text{ m}$, far exceeding typical room dimensions ($2\text{--}10\text{ m}$). Indoor wavefronts are therefore strongly curved across scatterer surfaces, invalidating stationary plane-wave Doppler models and making scattered power sharply sensitive to scatterer aspect angle.

**Practical consequence for sensing algorithms:** Detectors and classifiers trained assuming stationary, identically distributed channel statistics fail when room geometry shifts slightly (a moved chair, an opened door, thermal drift) or across days. This is a physical root cause—not merely a data-engineering inconvenience—behind SeeFi's requirement to freeze baselines and evaluate across **whole held-out sessions and separate days** ([docs/research.md](../research.md)).

### 2.5 Dispersion and Mobility Scales: $\tau_{\text{rms}}$, $B_c$, $f_D$, and $T_c$

Even when WSSUS holds only locally over short quasi-stationary windows, four canonical summary scales bound what any indoor sensor can observe:

- **RMS Delay Spread ($\tau_{\text{rms}}$):** Defined from the normalized power delay profile $\tilde{P}(\tau) = P(\tau) / \int P(\tau')\,d\tau'$ as:

  $$
  \bar{\tau} = \int \tau \tilde{P}(\tau)\,d\tau, \qquad \tau_{\text{rms}} = \sqrt{\int (\tau - \bar{\tau})^2 \tilde{P}(\tau)\,d\tau}
  $$

- **Coherence Bandwidth ($B_c$):** The frequency separation over which the channel frequency correlation remains high. Standard engineering approximations (valid for exponentially decaying PDPs) give $B_{c,0.5} \approx \frac{1}{5\tau_{\text{rms}}}$ (for 50% correlation) and $B_{c,0.9} \approx \frac{1}{50\tau_{\text{rms}}}$ (for 90% correlation).

**Table 2.1: Standard Indoor RMS Delay Spreads and Derived Coherence Bandwidths** *(IEEE 802.11 TGn/TGac channel models [IEEE 802.11 TGn] paired with analytical $B_c$ approximations)*

| IEEE 802.11 Model | Typical Indoor Environment | $\tau_{\text{rms}}$ (Standard Model) | Excess Path Spread $c \tau_{\text{rms}}$ (Calc.) | $B_{c,0.5} \approx \frac{1}{5\tau_{\text{rms}}}$ (Calc.) | $B_{c,0.9} \approx \frac{1}{50\tau_{\text{rms}}}$ (Calc.) | Implication for 20 MHz vs. 80 MHz Wi-Fi |
|---|---|---:|---:|---:|---:|---|
| **Model B** | Residential / small room (NLOS) | 15 ns | 4.5 m | 13.3 MHz | 1.3 MHz | 20 MHz sees ~1.5 coherence bands; 80 MHz sees ~6 |
| **Model C** | Small / open office (NLOS) | 30 ns | 9.0 m | 6.7 MHz | 0.67 MHz | 20 MHz is clearly frequency-selective (~3 bands) |
| **Model D** | Typical office (LoS / NLOS) | 50 ns | 15.0 m | 4.0 MHz | 0.40 MHz | Subcarriers decorrelate across a 20 MHz channel |
| **Model E** | Large office / open space | 100 ns | 30.0 m | 2.0 MHz | 0.20 MHz | Severe frequency-selective fading |
| **Model F** | Large hall / factory | 150 ns | 45.0 m | 1.3 MHz | 0.13 MHz | Highly dispersive; narrowband nulls common |

The physical takeaway from Table 2.1 is immediate: in a residential bedroom ($\tau_{\text{rms}} \approx 15\text{ ns}$), a 20 MHz Wi-Fi channel reporting 30–64 OFDM subcarriers does **not** carry 30–64 independent pieces of spatial information—adjacent subcarriers are heavily correlated, leaving only $O(1\text{--}3)$ independent frequency degrees of freedom!

- **Bistatic Doppler Shift ($f_D$):** For a scatterer moving with velocity vector $\mathbf{v}(t)$ along the $k$-th bistatic path $d_k(t) = |\mathbf{r}_{\text{TX}} - \mathbf{r}_k(t)| + |\mathbf{r}_k(t) - \mathbf{r}_{\text{RX}}|$, the instantaneous Doppler shift is:

  $$
  f_{D,k}(t) = -\frac{1}{\lambda}\frac{d d_k(t)}{dt} = -\frac{2 v_n(t)}{\lambda}\cos\!\left(\frac{\beta_k}{2}\right)
  $$

  where $\beta_k$ is the bistatic angle ($\angle \text{TX–Scatterer–RX}$) and $v_n(t)$ is the velocity component normal to the constant-path-length ellipsoid (Fresnel surface) passing through the scatterer. Note the critical factor of $2$: when the scatterer moves directly along the bistatic bisector with $\beta_k \approx 0$ (backscatter/monostatic limit), $\left|f_D\right| = 2v/\lambda$, *double* the classical one-way mobile-receiver Doppler $v/\lambda$. Conversely, on the LoS baseline ($\beta_k = \pi$), $\cos(\pi/2) = 0$ and the Doppler shift vanishes!
- **Coherence Time ($T_c$):** Over a rich-scattering isotropic ensemble (Clarke/Jakes heuristic), the geometric-mean coherence time is approximated by $T_c \approx \frac{0.423}{f_{D,\max}}$.

**Table 2.2: Analytical Maximum Bistatic Doppler Shift ($f_{D,\max} = 2v/\lambda$) and Coherence Time Scales** *(Order-of-magnitude physical calculations; assumes $\beta \approx 0$ worst case)*

| Carrier Frequency $f_c$ | Wavelength $\lambda$ | Target Speed $v = 0.1\text{ m/s}$ (slow fixture) | Target Speed $v = 1.0\text{ m/s}$ (brisk fixture / walk) | Target Speed $v = 1.5\text{ m/s}$ (fast motion) | Min. Nyquist CSI Rate $f_s > 2 f_{D,\max}$ at $1.0\text{ m/s}$ |
|---:|---:|---|---|---|---:|
| **2.4 GHz** | 12.49 cm | $f_D \approx 1.6\text{ Hz}$, $T_c \approx 264\text{ ms}$ | $f_D \approx 16.0\text{ Hz}$, $T_c \approx 26\text{ ms}$ | $f_D \approx 24.0\text{ Hz}$, $T_c \approx 18\text{ ms}$ | $> 32\text{ Hz}$ |
| **5.0 GHz** | 6.00 cm | $f_D \approx 3.3\text{ Hz}$, $T_c \approx 127\text{ ms}$ | $f_D \approx 33.4\text{ Hz}$, $T_c \approx 13\text{ ms}$ | $f_D \approx 50.0\text{ Hz}$, $T_c \approx 8.5\text{ ms}$ | $> 67\text{ Hz}$ |
| **6.0 GHz** | 5.00 cm | $f_D \approx 4.0\text{ Hz}$, $T_c \approx 106\text{ ms}$ | $f_D \approx 40.0\text{ Hz}$, $T_c \approx 11\text{ ms}$ | $f_D \approx 60.0\text{ Hz}$, $T_c \approx 7.0\text{ ms}$ | $> 80\text{ Hz}$ |

*Note:* If CSI is sampled passively from irregular ambient Wi-Fi beacons ($\sim 10\text{ Hz}$), any motion faster than $\sim 0.3\text{ m/s}$ at 2.4 GHz (or $\sim 0.15\text{ m/s}$ at 5 GHz) is **temporally aliased**, folding Doppler energy across the spectrum and making spectral motion signatures dependent on packet arrival rate rather than solely on scene kinematics.

---

## 3. Fresnel Zone Geometry, Sub-Wavelength Sensitivity, and Fundamental Blind Spots

### 3.1 Ellipsoidal Fresnel Zone Geometry

Consider a transmitter at $T$ and a receiver at $R$ separated by direct LoS baseline $D = |TR|$. In three-dimensional space, the **$n$-th Fresnel zone boundary** $E_n$ ($n = 1, 2, 3, \dots$) is the prolate spheroid (ellipsoid of revolution about the $T\text{–}R$ axis) defined by all points $P$ whose excess bistatic path length equals $n$ half-wavelengths [Wang et al., 2016; Zhang et al., 2017; Wu et al., 2017]:

$$
|TP| + |PR| - |TR| = n \frac{\lambda}{2}
$$

The $n$-th Fresnel zone itself is the volumetric shell between $E_{n-1}$ and $E_n$ (with the first Fresnel zone being the interior of $E_1$). Because $|TP| + |PR| = D + n\lambda/2 = 2 a_n$, the exact semi-major axis $a_n$ and semi-minor axis $b_n$ (the maximum cross-sectional radius at the midpoint $d_1 = d_2 = D/2$) are:

$$
a_n = \frac{D}{2} + \frac{n\lambda}{4}, \qquad b_n = \sqrt{a_n^2 - \left(\frac{D}{2}\right)^2} = \sqrt{\frac{n\lambda D}{4} + \left(\frac{n\lambda}{4}\right)^2}
$$

In the paraxial limit $n\lambda \ll D$, the cross-sectional radius at axial distances $d_1$ from $T$ and $d_2 = D - d_1$ from $R$ reduces to the textbook Fresnel formula:

$$
r_n(d_1, d_2) \approx \sqrt{\frac{n \lambda d_1 d_2}{d_1 + d_2}}, \qquad r_n\!\left(\tfrac{D}{2}\right) \approx \frac{1}{2}\sqrt{n \lambda D}
$$

Notice an essential geometric property: the radial spacing between successive Fresnel shells shrinks with $n$ ($\Delta r_{n \to n+1} = b_{n+1} - b_n$), asymptotically approaching $\lambda/2$ in the far-off-axis limit ($b_n \gg D$), where the ellipsoids become nearly concentric spheres centered on the link midpoint.

**Table 3.1: Mid-Link Fresnel Zone Radii ($d_1 = d_2 = D/2$) Across Wi-Fi Bands** *(Exact analytical calculations using $c = 2.9979 \times 10^8\text{ m/s}$ and paraxial mid-link formula $\frac{1}{2}\sqrt{n\lambda D}$; exact $b_n$ differs by $<0.3\text{ cm}$ for $n \le 5, D \ge 2\text{ m}$)*

| Band / Center Frequency | $\lambda$ | $\lambda/4$ | Link $D$ | $r_1$ (Zone 1) | $r_2$ (Zone 2) | $r_5$ (Zone 5) | Spacing $\Delta r_{1\to 2}$ | Spacing $\Delta r_{4\to 5}$ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **2.4 GHz** (Ch. 6, 2.437 GHz) | 12.30 cm | 3.08 cm | 2.0 m | 24.8 cm | 35.1 cm | 55.5 cm | 10.3 cm | 5.9 cm |
| **2.4 GHz** (Ch. 6, 2.437 GHz) | 12.30 cm | 3.08 cm | 4.0 m | 35.1 cm | 49.6 cm | 78.4 cm | 14.5 cm | 8.3 cm |
| **2.4 GHz** (Ch. 6, 2.437 GHz) | 12.30 cm | 3.08 cm | 6.0 m | 43.0 cm | 60.7 cm | 96.1 cm | 17.8 cm | 10.1 cm |
| **5 GHz** (Ch. 36, 5.180 GHz) | 5.79 cm | 1.45 cm | 2.0 m | 17.0 cm | 24.1 cm | 38.0 cm | 7.0 cm | 4.0 cm |
| **5 GHz** (Ch. 36, 5.180 GHz) | 5.79 cm | 1.45 cm | 4.0 m | 24.1 cm | 34.0 cm | 53.8 cm | 10.0 cm | 5.7 cm |
| **5 GHz** (Ch. 36, 5.180 GHz) | 5.79 cm | 1.45 cm | 6.0 m | 29.5 cm | 41.7 cm | 65.9 cm | 12.2 cm | 7.0 cm |
| **6 GHz** (6.000 GHz) | 5.00 cm | 1.25 cm | 2.0 m | 15.8 cm | 22.4 cm | 35.3 cm | 6.5 cm | 3.7 cm |
| **6 GHz** (6.000 GHz) | 5.00 cm | 1.25 cm | 4.0 m | 22.4 cm | 31.6 cm | 50.0 cm | 9.3 cm | 5.3 cm |
| **6 GHz** (6.000 GHz) | 5.00 cm | 1.25 cm | 6.0 m | 27.4 cm | 38.7 cm | 61.2 cm | 11.3 cm | 6.5 cm |

*Physical note:* At 2.4 GHz ($\lambda \approx 12.5\text{ cm}$ at 2.40 GHz; $12.3\text{ cm}$ at Ch. 6) across a $4\text{ m}$ room link, just the first five Fresnel zones extend nearly $0.8\text{ m}$ off the LoS axis; higher-order zones ($n = 10\text{--}50$) fill the entire room and extend straight through lightweight drywall partitions into adjacent spaces.

### 3.2 Static-Dynamic Phasor Decomposition

To isolate how a single moving scatterer perturbs an indoor link, decompose the CFR at a fixed subcarrier $f$ into a **static phasor** $H_s(f)$ (the coherent vector sum of the direct path and all stationary walls, floors, and furniture) and a **dynamic phasor** $H_d(t, f)$ induced by the moving scatterer [Wang et al., 2016; Wu et al., 2017]:

$$
H(t, f) = H_s(f) + H_d(t, f) = |H_s| e^{j\theta_s} + |H_d(t)| e^{j\theta_d(t)}
$$

where the dynamic phase evolves with the scatterer's bistatic path length $d(t) = |TP(t)| + |P(t)R|$ as:

$$
\theta_d(t) = \theta_{\text{refl}} - \frac{2\pi}{\lambda} d(t)
$$

Let $\Delta\theta(t) = \theta_d(t) - \theta_s$ denote the instantaneous phase difference between the dynamic and static phasors. By the law of cosines in the complex I/Q plane, the received signal power (squared CSI amplitude) is:

$$
|H(t, f)|^2 = |H_s|^2 + |H_d(t)|^2 + 2 |H_s| |H_d(t)| \cos\!\left(\Delta\theta(t)\right)
$$

In typical indoor links where the static LoS + wall sum dominates the weak single-object reflection ($|H_d| \ll |H_s|$), the total amplitude and phase perturbations to first order in $|H_d|/|H_s|$ are:

$$
|H(t, f)| \approx |H_s| + |H_d(t)| \cos\!\left(\Delta\theta(t)\right), \qquad \angle H(t, f) \approx \theta_s + \frac{|H_d(t)|}{|H_s|} \sin\!\left(\Delta\theta(t)\right)
$$

Differentiating with respect to path length $d$ (using $\frac{\partial \Delta\theta}{\partial d} = -\frac{2\pi}{\lambda}$ and treating $|H_d|$ as slowly varying over sub-wavelength displacements) yields the **fundamental local sensitivity equations**:

$$
\frac{\partial |H|}{\partial d} \approx \frac{2\pi}{\lambda} |H_d| \sin\!\left(\Delta\theta\right), \qquad \frac{\partial \angle H}{\partial d} \approx -\frac{2\pi}{\lambda} \frac{|H_d|}{|H_s|} \cos\!\left(\Delta\theta\right)
$$

### 3.3 Why Extreme Sensitivity Coexists with Fresnel Dead Zones and Ambiguity

The sensitivity equations above explain a paradox that repeatedly surprises wireless-sensing newcomers: **how a Wi-Fi link with a 7.5 m range resolution can detect centimeter-scale motion, yet completely miss larger movements only centimeters away.**

1. **Sub-wavelength sensitivity:** When $\sin(\Delta\theta) \approx \pm 1$ (quadrature alignment between $H_d$ and $H_s$), a path-length shift of only $\Delta d = \lambda/2$ flips $\cos(\Delta\theta)$ from $+1$ to $-1$ (constructive to destructive interference). Because a scatterer moving normal to a Fresnel ellipsoid changes the two-way path length by $\Delta d \approx 2 \Delta r \cos(\beta/2)$, a physical displacement of only **$\Delta r \approx \lambda/4$** ($\sim 3.1\text{ cm}$ at 2.4 GHz, $\sim 1.5\text{ cm}$ at 5 GHz, $\sim 1.25\text{ cm}$ at 6 GHz) swings the received amplitude from a peak to a trough!
2. **Kinematic / trajectory blind spot (tangential motion):** The rate of path-length change is $\frac{d d(t)}{dt} = \mathbf{v} \cdot \nabla(|TP| + |PR|) = 2 v_n \cos(\beta/2)$. If a target moves **parallel (tangential)** to a Fresnel ellipsoid surface, $v_n = 0$ and $\Delta d(t) = 0$. The dynamic phasor $H_d$ does not rotate at all, producing near-zero Doppler and near-zero amplitude modulation (except weak second-order changes in scattering cross-section or path spreading).
3. **Phase-quadrature / peak-and-trough blind spot (for amplitude-only sensing):** When an object executes small displacements ($\delta d \ll \lambda$, such as subtle vibration or bounded mechanical oscillation) while sitting near a constructive or destructive Fresnel extremum where $\Delta\theta \approx m\pi$ ($m \in \mathbb{Z}$), $\sin(\Delta\theta) = 0$ and the first-order amplitude sensitivity $\partial |H| / \partial d$ **vanishes identically** [Wang et al., 2016]. Because $\cos(\Delta\theta)$ is flat at its peaks and troughs, a small motion produces only a vanishing second-order quadratic blip ($\propto (\delta d/\lambda)^2$) buried in receiver noise.
   - *Amplitude–phase complementarity:* Precisely where amplitude sensitivity vanishes ($\Delta\theta = m\pi$, $\sin\Delta\theta = 0$), **phase sensitivity** $\partial \angle H / \partial d \propto \cos\Delta\theta$ reaches its maximum—and vice versa [Zeng et al., 2019]. Methods like *FarSense* exploit this complementarity by taking the complex CSI ratio $H_1(t, f) / H_2(t, f)$ across two co-clocked receive antennas, cancelling common CFO/SFO phase noise so both amplitude and phase quadratures can be projected coherently [Zeng et al., 2019]. Single-antenna amplitude-only detectors lack this complementarity and inevitably suffer location-dependent blind zones every $\lambda/2$ in bistatic path length.
4. **Constructive/destructive wrap and directional ambiguity:** Because $|H(t, f)|$ depends on $\cos(\Delta\theta)$, an amplitude trace is even and $2\pi$-periodic in $\Delta\theta$. Crossing $k$ Fresnel boundaries produces $k/2$ full cycles of amplitude oscillation regardless of whether the target is approaching or receding, whether it sits in zone $n = 2$ or $n = 12$, or which side of the ellipsoid it occupies. Amplitude alone cannot disambiguate sign of velocity or absolute spatial location.

### 3.4 Stationarity Indistinguishability: Why "No Change" Never Means "Empty"

Suppose a scatterer—whether a metallic calibration fixture, a newly placed chair, or a motionless person—occupies position $\mathbf{r}_0$ inside the room with zero velocity ($\mathbf{v}(t) = \mathbf{0}$). Its scattered contribution $H_{\text{obj}}(f) = a_{\text{obj}} e^{-j(2\pi (f_c+f)\tau_{\text{obj}} - \phi_{\text{obj}})}$ is completely time-invariant and merges algebraically into the static background phasor:

$$
H_{\text{room+obj}}(t, f) = \underbrace{\left(H_{s,\text{empty}}(f) + H_{\text{obj}}(f)\right)}_{H_{s,\text{new}}(f)}
$$

Consequently, **every temporal change statistic**—inter-packet difference $H(t, f) - H(t-\Delta t, f)$, sliding-window variance, Doppler energy at $\nu \neq 0$, or high-pass filtered CSI amplitude—evaluates to identically zero (up to receiver noise) for *both* an empty room and a room containing arbitrary motionless objects!

There are only three physical routes to detect a stationary object with RF, and every one carries strict constraints:

1. **Empty-room baseline subtraction** ($\Delta H_{\text{cal}}(f) = H(t, f) - H_{\text{empty}}(f)$): Fails in ordinary indoor environments over hours or days because thermal expansion, humidity changes, hardware LO/AGC drift, or moving a single chair elsewhere in the room perturbs $H_s(f)$ by amounts comparable to $H_{\text{obj}}(f)$, causing uncontrollable false alarms.
2. **Wideband / large-aperture spatial imaging** (Sections 5–6): Separating a static object from static walls directly in range and angle requires GHz-scale bandwidth and multi-wavelength apertures—neither of which exists on a single commodity Wi-Fi link.
3. **Micro-Doppler vital-sign detection** (periodic chest displacement of $\sim 1\text{--}5\text{ mm}$ at $0.15\text{--}0.5\text{ Hz}$ [Wang et al., 2016]): Relies on biological motion rather than true electromagnetic detection of stillness, still exhibits Fresnel blind spots without multi-antenna phase processing, and is **explicitly prohibited by SeeFi's privacy and scope boundaries** ([docs/research.md](../research.md)).

Therefore, from pure RF physics, **stillness cannot be labeled empty**. The only physically defensible output of a temporal CSI link detector is *change detected / no change detected / unavailable* ([how-wifi-sensing-works.md](../how-wifi-sensing-works.md)).

---

## 4. Wall Penetration, Material Electromagnetics, and Through-Wall Limits

### 4.1 Complex Permittivity, Conductivity, and Skin Depth

When an electromagnetic wave enters a homogeneous building material of real relative permittivity $\varepsilon_r'(f)$ and effective conductivity $\sigma(f)$ (in S/m), dielectric relaxation and ohmic conduction combine into the **complex relative permittivity** [ITU-R P.2040-3, 2023]:

$$
\varepsilon_{rc}(f) = \varepsilon_r'(f) - j \varepsilon_r''(f), \qquad \varepsilon_r''(f) = \frac{\sigma(f)}{2\pi f \varepsilon_0} \approx \frac{17.98 \, \sigma(f)}{f_{\text{GHz}}}
$$

where $\varepsilon_0 \approx 8.8542 \times 10^{-12}\text{ F/m}$, $f_{\text{GHz}}$ is frequency in GHz, and the material's **loss tangent** is $\tan\delta_{\text{loss}} = \varepsilon_r'' / \varepsilon_r'$. A plane wave propagating along $+z$ inside the medium scales as $e^{-\gamma z} = e^{-\alpha z} e^{-j\beta z}$, where the complex propagation constant $\gamma$ is:

$$
\gamma = \alpha + j\beta = j \omega \sqrt{\mu_0 \varepsilon_0 \varepsilon_{rc}} = j \frac{2\pi f}{c} \sqrt{\varepsilon_r' - j\varepsilon_r''}
$$

Separating real and imaginary parts yields the exact attenuation constant $\alpha$ (in Np/m) and phase constant $\beta$ (in rad/m):

$$
\alpha = \frac{2\pi f}{c} \sqrt{\frac{\varepsilon_r'}{2}\left(\sqrt{1 + \tan^2\delta_{\text{loss}}} - 1\right)}, \qquad \beta = \frac{2\pi f}{c} \sqrt{\frac{\varepsilon_r'}{2}\left(\sqrt{1 + \tan^2\delta_{\text{loss}}} + 1\right)}
$$

The **penetration (skin) depth** $\delta = 1/\alpha$ is the distance over which electric field amplitude decays by $1/e$ (power by $e^{-2} \approx -8.686\text{ dB}$), giving specific bulk attenuation $A_{\text{spec}} = 8.686\,\alpha\text{ (dB/m)}$. Two limiting regimes govern indoor structures:

- **Low-loss dielectric regime ($\tan\delta_{\text{loss}} \ll 1$, e.g., dry drywall, wood, uncoated glass, dry brick):**

  $$
  \alpha \approx \frac{\sigma}{2}\sqrt{\frac{\mu_0}{\varepsilon_0 \varepsilon_r'}} \approx \frac{188.4\,\sigma}{\sqrt{\varepsilon_r'}}\text{ Np/m}, \qquad \beta \approx \frac{2\pi f}{c}\sqrt{\varepsilon_r'}
  $$

  Because $\sigma(f)$ generally increases with frequency in construction materials [ITU-R P.2040-3, 2023], bulk absorption rises monotonically from 2.4 GHz to 5 GHz and 6 GHz.

- **Good-conductor regime ($\tan\delta_{\text{loss}} \gg 1$, e.g., aluminum foil, metal studs, steel ductwork, silver Low-E coatings):**

  $$
  \delta = \frac{1}{\alpha} \approx \sqrt{\frac{2}{\omega \mu_0 \sigma}}
  $$

  For aluminum ($\sigma \approx 3.5 \times 10^7\text{ S/m}$, analytical calculation), $\delta \approx 1.74\,\mu\text{m}$ at 2.4 GHz, $1.20\,\mu\text{m}$ at 5.0 GHz, and $1.10\,\mu\text{m}$ at 6.0 GHz. A standard $15\,\mu\text{m}$ foil-backed radiant barrier is therefore $9\text{--}14$ skin depths thick—effectively opaque to direct microwave transmission (any energy that gets past it does so via diffraction around edges, seams, or apertures).

### 4.2 Fresnel Interface Coefficients and Finite-Slab Fabry-Pérot Resonances

Bulk absorption is only half the story: **impedance mismatch at air–wall interfaces reflects substantial power before the wave even traverses the slab.** For a plane wave incident from air at angle $\theta$ (measured from the wall normal) onto a planar interface with complex permittivity $\varepsilon_{rc}$, the single-interface Fresnel reflection coefficients for perpendicular (TE / $s$-polarized) and parallel (TM / $p$-polarized) polarizations are [ITU-R P.2040-3, 2023]:

$$
R_\perp' = \frac{\cos\theta - \sqrt{\varepsilon_{rc} - \sin^2\theta}}{\cos\theta + \sqrt{\varepsilon_{rc} - \sin^2\theta}}, \qquad R_\parallel' = \frac{\varepsilon_{rc}\cos\theta - \sqrt{\varepsilon_{rc} - \sin^2\theta}}{\varepsilon_{rc}\cos\theta + \sqrt{\varepsilon_{rc} - \sin^2\theta}}
$$

At normal incidence ($\theta = 0$), both reduce to $|R_0'| = \left|(1 - \sqrt{\varepsilon_{rc}})/(1 + \sqrt{\varepsilon_{rc}})\right|$: a single air–concrete interface ($\varepsilon_r' = 5.24$) reflects $\sim 15.5\%$ of incident power, and an air–glass interface ($\varepsilon_r' = 6.31$) reflects $\sim 18.5\%$, while grazing incidence ($\theta \to 90^\circ$) drives $|R'| \to 1$ for both polarizations.

For a **finite-thickness homogeneous slab** of thickness $d$ surrounded by air, multiple internal reflections between the front and back faces sum coherently—exactly analogous to an optical **Fabry-Pérot etalon**. Following ITU-R P.2040-3 (§2.2.2) [ITU-R P.2040-3, 2023], the net slab reflection $R_{\text{slab}}$ and transmission $T_{\text{slab}}$ coefficients are:

$$
R_{\text{slab}} = \frac{R'\left(1 - e^{-j2q}\right)}{1 - {R'}^2 e^{-j2q}}, \qquad T_{\text{slab}} = \frac{\left(1 - {R'}^2\right) e^{-jq}}{1 - {R'}^2 e^{-j2q}}, \qquad q = k_0 d \sqrt{\varepsilon_{rc} - \sin^2\theta}
$$

where $R'$ is evaluated for the relevant polarization ($R_\perp'$ or $R_\parallel'$). This Fabry-Pérot denominator $1 - {R'}^2 e^{-j2q}$ produces two important physical consequences at microwave frequencies (where wall thicknesses $d \sim 1\text{--}25\text{ cm}$ are directly comparable to the internal wavelength $\lambda_{\text{mat}} = \lambda / \sqrt{\varepsilon_r'}$):

1. **Non-monotonic transmission vs. frequency and thickness:** When $\operatorname{Re}(q) = m\pi$ ($d\sqrt{\varepsilon_r' - \sin^2\theta} = m\lambda/2$), internal reflections interfere destructively in reflection and constructively in transmission, creating local *transmission maxima* (lower loss); when $\operatorname{Re}(q) = (m + \frac{1}{2})\pi$, reflection peaks and transmission drops sharply. Thus a 10 cm brick slab or a 6 mm glass pane can exhibit slightly *lower* transmission loss at 6.0 GHz than at 5.0 GHz purely from slab resonance (see Table 4.1).
2. **Phase and group-delay dispersion:** Because $T_{\text{slab}}(f)$ oscillates in amplitude and nonlinearly in phase across frequency, wideband signals passing through walls experience frequency-selective distortion and broadened impulse responses.

### 4.3 Building Material Parameters and Attenuation at 2.4, 5.0, and 6.0 GHz

To preserve strict epistemic hygiene, **ITU-R P.2040-3 analytical model evaluations** (Table 4.1) are presented separately from **empirical measurements of real construction specimens** (Table 4.2). Real walls are inhomogeneous (studs, air cavities, mortar joints, rebar, paint, variable moisture content) and routinely deviate from homogeneous slab models by $5\text{--}20+\text{ dB}$.

**Table 4.1: ITU-R P.2040-3 Building Material Constitutive Parameters and Analytical Single-Slab Model Evaluations** *(Model parameters $a, b, c, d$ from ITU-R P.2040-3 Table 3 [ITU-R P.2040-3, 2023], where $\varepsilon_r' = a f_{\text{GHz}}^b$ and $\sigma = c f_{\text{GHz}}^d$; all derived $\delta$, $\lvert R_0'\rvert^2$, and normal-incidence slab losses $-20\log_{10}\lvert T_{\text{slab}}\rvert$ are analytical calculations)*

| Material (ITU-R P.2040-3) | Model Params $(a, b;\, c, d)$ | Slab $d$ | $f_c = 2.4\text{ GHz}$: $\delta$ / Slab Loss | $f_c = 5.0\text{ GHz}$: $\delta$ / Slab Loss | $f_c = 6.0\text{ GHz}$: $\delta$ / Slab Loss | Single-Interface $\lvert R_0'\rvert^2$ |
|---|---|---:|---|---|---|---:|
| **Plasterboard (Drywall)** | $2.73, 0;\; 0.0085, 0.9395$ | 12.7 mm | $\delta = 0.45\text{ m}$ / **1.1 dB** | $\delta = 0.23\text{ m}$ / **1.1 dB** | $\delta = 0.19\text{ m}$ / **0.8 dB** | 6.1% |
| **Wood (Dry)** | $1.99, 0;\; 0.0047, 1.0718$ | 38 mm | $\delta = 0.62\text{ m}$ / **0.6 dB** | $\delta = 0.28\text{ m}$ / **1.4 dB** | $\delta = 0.23\text{ m}$ / **1.6 dB** | 2.9% |
| **Brick (Homogeneous)** | $3.91, 0;\; 0.0238, 0.1600$ | 100 mm | $\delta = 0.38\text{ m}$ / **3.0 dB** | $\delta = 0.34\text{ m}$ / **4.0 dB** | $\delta = 0.33\text{ m}$ / **3.2 dB** | 10.8% |
| **Concrete (Dry, Plain)** | $5.24, 0;\; 0.0462, 0.7822$ | 200 mm | $\delta = 0.13\text{ m}$ / **14.6 dB** | $\delta = 0.075\text{ m}$ / **24.7 dB** | $\delta = 0.065\text{ m}$ / **28.3 dB** | 15.5% |
| **Glass (Uncoated)** | $6.31, 0;\; 0.0036, 1.3394$ | 6 mm | $\delta = 1.15\text{ m}$ / **1.9 dB** | $\delta = 0.43\text{ m}$ / **3.3 dB** | $\delta = 0.34\text{ m}$ / **3.1 dB** | 18.5% |
| **Metal (Idealized ITU)** | $1.0, 0;\; 10^7, 0$ | — | $\delta = 3.25\,\mu\text{m}$ / opaque | $\delta = 2.25\,\mu\text{m}$ / opaque | $\delta = 2.05\,\mu\text{m}$ / opaque | $\approx 100\%$ |

*Notice the Fabry-Pérot signature in Table 4.1:* For 100 mm brick, 12.7 mm plasterboard, and 6 mm uncoated glass, the homogeneous slab loss actually dips slightly between 5.0 GHz and 6.0 GHz even though bulk conductivity $\sigma(f)$ increases—directly demonstrating internal slab resonance.

**Table 4.2: Published Empirical One-Way Attenuation Ranges for Real Construction Materials** *(Empirical measurements from NISTIR 6055 [Stone, 1997] and ITU-R building entry / coated-glass literature [ITU-R P.2040-3, 2023; ITU-R P.2109-2, 2023]; values vary strongly with moisture, curing age, aggregate, angle of incidence, and multi-layer construction)*

| Construction Element | Typical Specimen / Assembly | Measured One-Way Loss (~2.4 GHz) | Measured One-Way Loss (~5.0 GHz) | Expected / Reported Trend (~6.0 GHz) | Primary Source & Dominant Physical Mechanism |
|---|---|---|---|---|---|
| **Drywall (Single Panel)** | Standard gypsum board | $< 1\text{ dB}$ (~0.1–0.5 dB) | ~1 dB | ~1–2 dB (model / composite wall higher with studs) | NISTIR 6055 [Stone, 1997]; low $\varepsilon_r'$, thin slab |
| **Dry Lumber / Plywood** | 38 mm dry lumber / 6 mm plywood | ~3 dB (lumber), $<1\text{ dB}$ (plywood) | ~4 dB (lumber), ~1 dB (plywood) | ~4–6 dB (dry lumber; spikes sharply if wet) | NISTIR 6055 [Stone, 1997]; moisture dominates loss |
| **Hollow Masonry Block** | Concrete masonry unit (hollow core) | ~11 dB | ~15 dB | ~15–20+ dB (cavity resonance & scatter) | NISTIR 6055 [Stone, 1997]; internal voids + high $\varepsilon_r'$ |
| **Solid Brick Wall** | Standard clay brick | ~6 dB | ~15 dB | ~15–20+ dB (varies strongly with clay/moisture) | NISTIR 6055 [Stone, 1997]; absorption + interface reflection |
| **Solid Concrete (Thin)** | 102 mm (4 in) concrete slab | ~15 dB | ~22 dB | ~24–28+ dB | NISTIR 6055 [Stone, 1997]; water-retaining matrix |
| **Solid Concrete (Thick)** | 203 mm (8 in) solid concrete | ~29 dB | ~48 dB | $> 50\text{ dB}$ | NISTIR 6055 [Stone, 1997]; severe bulk loss (note higher than dry ITU-R model due to retained moisture/aggregate) |
| **Reinforced Concrete (Rebar)** | 203 mm (8 in) concrete w/ steel rebar | ~31 dB | ~55 dB | $> 55\text{--}60\text{ dB}$ (polarization-sensitive) | NISTIR 6055 [Stone, 1997]; steel grid acts as diffractive / wire-grid polarizer when bar spacing $s \sim \lambda$ |
| **Uncoated Clear Glass** | 6 mm single pane | ~1–4 dB | ~1–5 dB | ~3–6 dB | NISTIR 6055 [Stone, 1997]; ITU-R P.2040-3 |
| **Low-E / IRR Coated Glass** | Thermally efficient metallized glazing | ~8–20 dB | ~15–25 dB | ~20–35+ dB (stack & resonance dependent) | ITU-R P.2040-3 / P.2109-2 literature; thin conductive silver/oxide layer reflects microwave energy |
| **Metal Foil / Radiant Barrier** | Continuous foil-backed insulation / sheet metal | $> 30\text{--}40+\text{ dB}$ (direct transmission blocked) | $> 30\text{--}40+\text{ dB}$ | $> 30\text{--}40+\text{ dB}$ (leakage only via seams/apertures) | Analytical skin-depth bound ($\delta \sim 1\text{--}2\,\mu\text{m}$) & ITU-R P.2109-2 thermally efficient class |

*Critical engineering comparison:* Notice why NISTIR 6055 measured ~29 dB (2.4 GHz) and ~48 dB (5 GHz) for 203 mm solid concrete [Stone, 1997], substantially exceeding the dry-concrete ITU-R P.2040-3 slab calculation (14.6 dB and 24.7 dB in Table 4.1). Real structural concrete retains chemically and physically bound moisture and variable aggregate; water exhibits high microwave permittivity ($\varepsilon_r' \approx 78$ at low GHz) and dipolar relaxation loss, making real-world wall attenuation highly uncertain unless measured in situ.

### 4.4 Two-Way Through-Wall Penalty, Refraction, and Multi-Bounce Ghosting

Even when a wall is partially transparent in one-way communication, **active through-wall reflection sensing faces three compounding barriers**:

1. **Two-way attenuation vs. zero-attenuation front-face clutter:** A reflection from a target behind a wall traverses the wall *twice* (total wall loss $2 L_{\text{wall}}$ in dB) and undergoes two-way free-space spreading ($\propto R^{-4}$ in power), whereas the direct reflection off the near face of the wall experiences **zero** through-wall attenuation and smaller range $R_{\text{wall}} < R_{\text{target}}$. For NISTIR 6055's 203 mm reinforced concrete wall ($L_{\text{wall}} \approx 31\text{ dB}$ at 2.4 GHz; $55\text{ dB}$ at 5 GHz), the two-way wall penalty alone is **$62\text{ dB}$ to $110\text{ dB}$**—meaning the desired reflection is attenuated by a factor of $10^6$ to $10^{11}$ in power! Even for a modest 10 dB masonry wall, the two-way penalty is 20 dB on top of front-face flash clutter, demanding high dynamic range and explicit static-wall nulling (as in MIT Wi-Vi [Adib & Katabi, 2013]) or wideband gating (as in MIT RF-Pose [Zhao et al., 2018]).
2. **Refractive delay and beam offset:** Traversing a dielectric slab of thickness $d$ and real permittivity $\varepsilon_r'$ at incidence angle $\theta$ adds an excess electrical path length (relative to free space) of $\Delta L_{\text{wall}} = d\left(\sqrt{\varepsilon_r' - \sin^2\theta} - \cos\theta\right)$ and shifts the ray laterally. Without knowing wall thickness and permittivity a priori, any range or angle estimate behind the wall is systematically biased.
3. **Multi-bounce ghosting:** Reflections bouncing between the target, interior walls, floor, ceiling, and the rear face of the dividing wall arrive later than the direct target echo and from false angles of arrival. In an imaging reconstruction that assumes single-bounce free-space propagation, these multi-bounce returns appear as **ghost targets** at incorrect ranges and bearings. Walls do not act as optical windows; they turn indoor spaces into lossy, refractive, multi-bounce resonant cavities.

Conversely, **lightweight interior drywall ($< 1\text{--}2\text{ dB}$ one-way loss) creates the exact opposite problem for SeeFi Issue #1:** wireless signals pass through standard interior plasterboard almost unimpeded! A single CSI link inside a drywall-bounded room therefore senses motion in adjacent hallways or rooms nearly as readily as motion inside the target room—a direct physical justification for SeeFi's strict spillover qualification rule.

---

## 5. Formal Inverse-Problem and Information-Theoretic Limits

### 5.1 Forward Scattering Operator and Hadamard Ill-Posedness

In physical imaging or spatial sensing, the unknown scene is characterized by a spatio-temporal **dielectric contrast function** $\chi(\mathbf{r}, t) = \varepsilon_{rc}(\mathbf{r}, t) - 1$ over the room volume $V$. For monochromatic illumination at wavenumber $k_0$, the exact total electric field satisfies the **Lippmann-Schwinger integral equation** (scalar form) [Colton & Kress, 2013]:

$$
\psi(\mathbf{r}) = \psi_{\text{inc}}(\mathbf{r}) + k_0^2 \int_V G_0(\mathbf{r}, \mathbf{r}') \, \chi(\mathbf{r}') \, \psi(\mathbf{r}') \, d^3\mathbf{r}'
$$

where $G_0(\mathbf{r}, \mathbf{r}') = \frac{e^{-j k_0 |\mathbf{r} - \mathbf{r}'|}}{4\pi |\mathbf{r} - \mathbf{r}'|}$ is the 3D free-space Green's function (for $e^{+j\omega t}$ convention). Let $\mathcal{F}: \chi(\mathbf{r}, t) \mapsto \mathbf{y}$ denote the forward operator mapping the room scene to the finite sensor observation vector $\mathbf{y} = \mathcal{F}(\chi) + \mathbf{n}$ (where $\mathbf{n}$ is measurement noise and hardware distortion).

Notice first that $\mathcal{F}$ is **nonlinear** in $\chi$, because the unknown total field $\psi(\mathbf{r}')$ inside the integral itself depends on $\chi$ (multiple scattering). Even when linearized under the weak-scattering **first-order Born approximation** ($\psi(\mathbf{r}') \approx \psi_{\text{inc}}(\mathbf{r}')$ inside $V$), yielding a linear operator $\mathbf{y} = \mathcal{A}\chi + \mathbf{n}$, reconstructing $\chi$ from $\mathbf{y}$ is severely **ill-posed in the sense of Hadamard** [Hadamard, 1902; Colton & Kress, 2013], violating all three criteria for a well-posed problem:

1. **Failure of Uniqueness (Severe Rank Deficiency / Non-Trivial Nullspace):** Discretizing a modest $4\text{ m} \times 4\text{ m} \times 3\text{ m}$ room at $\lambda/2$ resolution ($3\text{ cm}$ at 5 GHz) yields $O(10^6)$ complex unknowns per instant. By contrast, a commodity $3\times 3$ MIMO Wi-Fi packet over 20 MHz provides only $9 \times 30 = 270$ complex subcarrier values—and because adjacent subcarriers are correlated over the coherence bandwidth $B_c$ (Table 2.1), the **effective physical rank** (number of linearly independent measurements) is typically only $O(3\text{--}20)$! Consequently, $\ker(\mathcal{A})$ is vastly high-dimensional: infinitely many distinct rooms and object arrangements produce the exact same CSI vector $\mathbf{y}$.
2. **Failure of Existence (Model Mismatch):** Because idealized forward models omit unknown wall permittivities, furniture multiple scattering, depolarization, and commodity Wi-Fi CFO/SFO/AGC errors, real measurements $\mathbf{y}$ generally do not lie in the exact range $\operatorname{Range}(\mathcal{A})$ of any tractable physical model.
3. **Failure of Stability (Exponential Singular-Value Decay):** The Green's function kernel acts as a spatial low-pass filter: spatial frequencies $|\mathbf{k}_\perp| > k_0$ correspond to **evanescent waves** that decay exponentially over distances $>\lambda/(2\pi)$ and never reach a remote receiver. Combined with finite bandwidth $B$ and finite antenna aperture $D_{\text{eff}}$, the singular values $\sigma_1 \ge \sigma_2 \ge \dots > 0$ of $\mathcal{A}$ decay rapidly toward zero, giving an enormous condition number $\kappa(\mathcal{A}) = \sigma_{\max}/\sigma_{\min} \gg 1$. Any naive inversion amplifies noise catastrophically:

   $$
   \frac{\|\delta \hat{\chi}\|}{\|\chi\|} \le \kappa(\mathcal{A}) \frac{\|\mathbf{n}\|}{\|\mathbf{y}\|}
   $$

**Foundational theorem of inverse sensing:** Because $\mathcal{F}$ is severely ill-posed, **inversion is mathematically impossible without regularization or prior information**—whether classical (Tikhonov smoothing, sparse $L_1$ point-target priors) or data-driven (deep neural networks trained on paired camera labels). The lower the physical rank of the sensor, the more the output image or pose is dictated by the **prior** rather than by the **RF measurement**.

### 5.2 Fundamental Physical Resolution Bounds

Before invoking statistical estimation or machine learning, Fourier optics and array diffraction impose hard **Rayleigh resolution bounds** on separating two equal-strength scatterers in delay/range, angle/cross-range, and velocity/Doppler [Richards, 2014]:

#### 1. Delay and Range Resolution

A signal occupying coherent bandwidth $B$ has an autocorrelation main-lobe width $\Delta \tau = 1/B$. In **bistatic** geometry (separated TX and RX with bistatic angle $\beta$), this yields a path-length resolution $\Delta d = c/B$, or a spatial resolution normal to the Fresnel ellipsoid of $\Delta R_{\text{bi}} = \frac{c}{2B\cos(\beta/2)}$. In the **monostatic** radar limit ($\beta = 0$, co-located TX/RX), this reduces to the canonical range resolution:

$$
\Delta R = \frac{c}{2B}
$$

**Table 5.1: Fundamental Bandwidth-Limited Range and Bistatic Path-Length Resolution** *(Exact analytical calculations using $c = 2.9979 \times 10^8\text{ m/s}$)*

| Waveform / Standard | Coherent Bandwidth $B$ | Delay Resolution $\Delta \tau = 1/B$ | Monostatic Range Res. $\Delta R = c/(2B)$ | Bistatic Path-Length Res. $\Delta d = c/B$ | Physical Meaning Inside a $4\text{ m} \times 4\text{ m}$ Room |
|---|---:|---:|---:|---:|---|
| **Wi-Fi (20 MHz, e.g., 2.4 GHz)** | 20 MHz | 50.0 ns | **7.50 m** | **14.99 m** | Entire room collapses into **one** range bin |
| **Wi-Fi (40 MHz)** | 40 MHz | 25.0 ns | **3.75 m** | **7.49 m** | Cannot separate two objects in the same room |
| **Wi-Fi (80 MHz, 802.11ac/ax)** | 80 MHz | 12.5 ns | **1.87 m** | **3.75 m** | Coarse room-zone separation at best |
| **Wi-Fi (160 MHz, 802.11ax/6E)** | 160 MHz | 6.25 ns | **0.94 m** | **1.87 m** | Meter-scale separation; still coarser than human limbs |
| **Wi-Fi 7 (320 MHz, 6 GHz)** | 320 MHz | 3.13 ns | **0.47 m** | **0.94 m** | Sub-meter range bins; requires wide clean 6 GHz spectrum |
| **UWB Impulse Radar (IEEE 802.15.4a/z)** | 500 MHz | 2.00 ns | **0.30 m** | **0.60 m** | Resolves distinct torso-scale objects and walls |
| **MIT RF-Pose Custom FMCW [Zhao et al., 2018]** | 1,780 MHz (5.46–7.24 GHz) | 0.56 ns | **0.084 m (8.4 cm)** | **0.168 m** | Resolves coarse body parts (reported ~10 cm after windowing) |

#### 2. Angular and Cross-Range Resolution (Diffraction Limit)

By the diffraction limit of a coherent receiving aperture of effective length $D_{\text{eff}}$ viewed at angle $\theta$ from array broadside, the Rayleigh angular resolution (first-null beamwidth, radians) and cross-range spatial resolution at range $R$ are:

$$
\Delta \theta_{\text{Rayleigh}} \approx \frac{\lambda}{D_{\text{eff}} \cos\theta}, \qquad \Delta x_{\text{cross-range}}(R) \approx R \, \Delta \theta_{\text{Rayleigh}}
$$

For an $M$-element Uniform Linear Array (ULA) with half-wavelength element spacing $d = \lambda/2$ (preventing grating lobes), the effective aperture is $D_{\text{eff}} = M d = M\lambda/2$, yielding $\Delta \theta_{\text{Rayleigh}} \approx \frac{2}{M \cos\theta}\text{ rad}$ (and 3 dB half-power beamwidth $\Delta \theta_{\text{HPBW}} \approx 0.886 \frac{\lambda}{M d \cos\theta} = \frac{1.772}{M \cos\theta}\text{ rad}$).

**Table 5.2: Broadside Angular and Cross-Range Resolution of Half-Wavelength ULAs** *(Analytical diffraction calculations at broadside $\theta = 0$, $d = \lambda/2$, range $R = 3.0\text{ m}$)*

| Array Size $M$ | Aperture $L = (M-1)\lambda/2$ at 2.4 / 5.0 GHz | Rayleigh Beamwidth $\Delta\theta_{\text{Rayleigh}}$ | 3 dB HPBW $\Delta\theta_{\text{HPBW}}$ | Cross-Range $\Delta x$ at $R = 3\text{ m}$ (Rayleigh) | Typical Hardware Example |
|---:|---|---:|---:|---:|---|
| **$M = 1$** | $0\text{ cm}$ / $0\text{ cm}$ | **None ($360^\circ$)** | **None** | **Unbounded** | Single-antenna SDR (HackRF Pro), 1-antenna ESP32 |
| **$M = 2$** | $6.2\text{ cm}$ / $3.0\text{ cm}$ | **57.3°** | **50.8°** | **3.00 m** | 2-antenna laptop / consumer Wi-Fi NIC |
| **$M = 3$** | $12.5\text{ cm}$ / $6.0\text{ cm}$ | **38.2°** | **33.8°** | **2.00 m** | 3-antenna MIMO NIC (Intel 5300) / stock router |
| **$M = 8$** | $43.7\text{ cm}$ / $21.0\text{ cm}$ | **14.3°** | **12.7°** | **0.75 m** | Research MIMO array (comparable to RF-Pose ~15° reported) |
| **$M = 16$** | $93.7\text{ cm}$ / $45.0\text{ cm}$ | **7.2°** | **6.3°** | **0.38 m** | Large phased array / radar panel |
| **Synthetic $2\text{ m}$ Aperture** | $200\text{ cm}$ (at 2.4 GHz, $D_{\text{eff}} \approx 16\lambda$) | **3.6°** (far-field) | **3.2°** | **0.19 m** ($\sim \lambda/2$ near-field) | Mechanical RF holography scan [Holl & Reinhard, 2017] |

*Note on subspace super-resolution (MUSIC / ESPRIT):* High-resolution array algorithms can resolve point sources narrower than the Rayleigh beamwidth *only* at high SNR and only up to $M - 1$ **uncorrelated** wavefronts [Stoica & Nehorai, 1989]. Indoor multipath arrivals are coherent (correlated) copies of the same transmitted frame; decorrelating them via spatial smoothing sacrifices array aperture, leaving a 3-antenna Wi-Fi NIC able to estimate at most 1–2 dominant arrival angles unless fused with wider bandwidth.

#### 3. Doppler and Velocity Resolution

Observing a coherent time series over integration duration $T_{\text{obs}}$ yields a Fourier frequency resolution $\Delta f_D = 1/T_{\text{obs}}$, corresponding to velocity resolution:

$$
\Delta v_{\text{mono}} = \frac{\lambda}{2 T_{\text{obs}}}, \qquad \Delta v_{n,\text{bistatic}} = \frac{\lambda}{2 T_{\text{obs}} \cos(\beta/2)}
$$

At 5.0 GHz ($\lambda = 6.0\text{ cm}$), a $T_{\text{obs}} = 0.5\text{ s}$ coherent window resolves $\Delta f_D = 2.0\text{ Hz}$ ($\Delta v_{\text{mono}} = 6.0\text{ cm/s}$), whereas a short $0.1\text{ s}$ window degrades to $\Delta f_D = 10\text{ Hz}$ ($\Delta v_{\text{mono}} = 30\text{ cm/s}$). Because indoor motion is non-stationary (targets accelerate, turn, and pause), lengthening $T_{\text{obs}}$ beyond the kinematic stationarity time smears the Doppler peak across frequency bins—an inescapable time–frequency trade-off.

### 5.3 Cramér-Rao Lower Bounds (CRLB) and the Multipath Coupling Trap

Rayleigh limits govern *separating two nearby scatterers*; by contrast, the **Cramér-Rao Lower Bound (CRLB)** bounds the minimum achievable variance of any unbiased estimator of a *single* continuous parameter ($\tau$, $f_D$, or $\theta$) in additive white Gaussian noise (AWGN) [Kay, 1993; Stoica & Nehorai, 1989; Richards, 2014].

Under circularly symmetric complex baseband AWGN with integrated signal-to-noise energy ratio $\mathrm{SNR}_{\text{eff}} = E_r / N_0$ (or per-sample/per-element $\mathrm{SNR}_1$ across $K$ snapshots and $M$ sensors), with unknown carrier phase as a nuisance parameter, the canonical single-path CRLBs are:

- **Time Delay ($\tau$):**

  $$
  \operatorname{Var}(\hat{\tau}) \ge \frac{1}{8 \pi^2 \beta_{\text{rms}}^2 \, \mathrm{SNR}_{\text{eff}}}, \qquad \beta_{\text{rms}}^2 = \frac{\int (f - \bar{f})^2 |S(f)|^2\,df}{\int |S(f)|^2\,df}
  $$

  For a flat bandlimited spectrum of width $B$, $\beta_{\text{rms}}^2 = B^2/12$, giving standard deviation $\sigma_\tau \ge \frac{\sqrt{3}}{\pi B \sqrt{2\,\mathrm{SNR}_{\text{eff}}}}$.

- **Doppler Frequency ($f_D$):**

  $$
  \operatorname{Var}(\hat{f}_D) \ge \frac{1}{8 \pi^2 T_{\text{rms}}^2 \, \mathrm{SNR}_{\text{eff}}}, \qquad T_{\text{rms}}^2 = \frac{\int (t - \bar{t})^2 |s(t)|^2\,dt}{\int |s(t)|^2\,dt}
  $$

  For a rectangular observation window of duration $T_{\text{obs}}$, $T_{\text{rms}}^2 = T_{\text{obs}}^2/12$, giving $\operatorname{Var}(\hat{f}_D) \ge \frac{3}{2\pi^2 T_{\text{obs}}^2 \, \mathrm{SNR}_{\text{eff}}}$.

- **Angle of Arrival ($\theta$) on an $M$-element ULA with spacing $d$ and $K$ snapshots [Stoica & Nehorai, 1989]:**

  $$
  \operatorname{Var}(\hat{\theta}) \ge \frac{6}{K \, \mathrm{SNR}_1 \, M(M^2 - 1) \left(\frac{2\pi d}{\lambda}\cos\theta\right)^2}
  $$

**Illustrative single-path benchmark (analytical calculation at $\mathrm{SNR}_{\text{eff}} = 20\text{ dB}$, i.e., $100$ linear):** For a *single isolated path in empty free space* with a flat $B = 20\text{ MHz}$ spectrum, the delay CRLB yields $\sigma_\tau \ge 1.95\text{ ns}$ (monostatic $\sigma_R \ge 0.29\text{ m}$; bistatic path $\sigma_d \ge 0.58\text{ m}$); at $B = 80\text{ MHz}$, $\sigma_R \ge 0.073\text{ m}$; at $B = 1.78\text{ GHz}$, $\sigma_R \ge 3.3\text{ mm}$.

> **The Multipath Coupling Trap (Why Single-Path CRLBs Mislead Indoor Designers):** It is a common error to cite a $20\text{ MHz}$ single-path CRLB ($\sim 0.3\text{ m}$ at $20\text{ dB}$ SNR) as proof that narrowband Wi-Fi can localize objects accurately inside a room. In a real room, $L \gg 1$ unknown multipath components overlap inside a single Rayleigh resolution cell ($\tau_{\text{rms}} \sim 15\text{--}150\text{ ns}$ vs. $1/B = 50\text{ ns}$ at $20\text{ MHz}$). When two paths satisfy $|\tau_2 - \tau_1| \ll 1/B$ (or $|\theta_2 - \theta_1| \ll \lambda/D_{\text{eff}}$), the columns of the Jacobian become nearly collinear, the multi-parameter **Fisher Information Matrix (FIM)** $\mathbf{I}(\boldsymbol{\psi})$ becomes severely ill-conditioned, and the diagonal entries of $\mathbf{I}^{-1}(\boldsymbol{\psi})$ explode by orders of magnitude. Worse still, unmodeled diffuse clutter and hardware timing offsets introduce **systematic bias**, which no amount of SNR averaging removes.

### 5.4 Phase Loss in Power-Only Measurements ($\lvert H(f) \rvert^2$ vs. $H(f)$)

A spectrum analyzer or receive-only SDR waterfall (such as a swept HackRF Pro power spectrum) collapses complex I/Q samples into frequency-bin power spectral density (PSD), discarding phase. Consider first even an *idealized* case where the transmitter waveform is known and only $|H(f)|^2$ is measured. By the Wiener-Khinchin / autocorrelation theorem:

$$
S_H(f) = |H(f)|^2 = H(f) H^*(f) \;\xleftrightarrow{\;\mathcal{F}^{-1}\;}\; R_{hh}(\Delta\tau) = \int_{-\infty}^{\infty} h(\tau) h^*(\tau - \Delta\tau)\,d\tau
$$

Substituting the discrete multipath impulse response $h(\tau) = \sum_{k=1}^L \tilde{a}_k \delta(\tau - \tau_k)$ (with $\tilde{a}_k = a_k e^{-j(2\pi f_c \tau_k - \phi_k)}$) gives:

$$
R_{hh}(\Delta\tau) = \left(\sum_{k=1}^{L} |a_k|^2\right) \delta(\Delta\tau) + \sum_{k=1}^{L}\sum_{\substack{m=1 \\ m \neq k}}^{L} \tilde{a}_k \tilde{a}_m^* \, \delta\!\left(\Delta\tau - (\tau_k - \tau_m)\right)
$$

Power-only spectral measurements therefore suffer **three irremediable information losses**:

1. **Fundamental phase-retrieval non-uniqueness:** Multiplying $H(f)$ by *any* arbitrary frequency-dependent unit-modulus phase function $e^{j\psi(f)}$ (including arbitrary global time shifts $e^{-j2\pi f \tau_0}$, time reversals $h^*(-\tau)$, or arbitrary all-pass dispersion) leaves $|H(f)|^2$ completely invariant.
2. **Impulse-response collapse into pairwise cross-terms:** Inverse-Fourier-transforming $|H(f)|^2$ does not recover the path delays $\{\tau_k\}$; it produces the $L(L-1)$ pairwise delay differences $\{\tau_k - \tau_m\}$ mixed with unknown interference phases. At any single frequency bin, even two equal-strength paths can sum to $4|a|^2$ or cancel to $0$ without any change in the number or energy of reflectors ([how-wifi-sensing-works.md](../how-wifi-sensing-works.md)).
3. **Unknown source waveform and stepped-sweep incoherence (the real passive SDR regime):** A passive receive-only SDR does not even observe $|H(t, f)|^2$; it observes:

   $$
   P_{\text{SDR}}(t_m, f_m) = \left| X(t_m, f_m) \, H(t_m, f_m) + N(t_m, f_m) \right|^2
   $$

   where the transmitted spectrum $X(t_m, f_m)$ is **unknown, bursty, and uncoordinated** (packets turning on and off, changing modulation, power control, multiple overlapping transmitters), and a **stepped sweep** retunes across frequencies $f_m$ at *different instants* $t_m$. Because $X$ and $H$ enter multiplicatively and non-simultaneously, a passive waterfall **cannot mathematically separate** a change in the radio channel from a change in transmitter activity, duty cycle, or neighboring traffic.

---

## 6. Taxonomic Comparison of the Four Measurement Families

### 6.1 Rigorous Mathematical and Physical Comparison Matrix

The table below expands the four-family distinction in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md) into exact physical observables, dimensionality, synchronization requirements, resolution bounds, and failure modes.

| Dimension | 1. Stepped / Wideband Power Spectrum SDR | 2. Narrowband / OFDM Wi-Fi CSI | 3. Active FMCW / UWB Reflection Radar | 4. Coherent RF Holography |
|---|---|---|---|---|
| **Exemplars** | HackRF Pro receive-only sweep (`hackrf_sweep`) | ESP32 (`ESP-CSI`), Intel 5300, Nexmon, IEEE 802.11bf [Ropitault et al., 2024] | MIT Wi-Vi [Adib & Katabi, 2013]; MIT RF-Pose [Zhao et al., 2018]; UWB radar | TUM Wi-Fi Holography [Holl & Reinhard, 2017] |
| **Exact Physical Observable** | Non-coherent PSD $P(t_m, f_m) = \lvert X(t_m, f_m) H(t_m, f_m) + N \rvert^2$ (phase discarded) | Complex CFR estimate $\hat{H}_{i,j}(t_n, f_m)$ on $N_{\text{sc}}$ OFDM subcarriers across $N_{\text{TX}} \times N_{\text{RX}}$ antennas, using known frame preambles | Complex baseband beat / impulse return $y_m(t, \tau)$ from a **known** transmitted chirp or UWB pulse across an array | Complex spatial electric field $E(\mathbf{r}_p, f)$ referenced phase-coherently against a stationary probe across a 2D aperture |
| **Effective Physical Dimensionality / Rank** | **1D power per $(t_m, f_m)$ cell**; zero spatial/channel rank (source & channel conflated) | **Very low spatial rank:** $O(1\text{--}15)$ independent frequency DoFs (limited by $B/B_c$) $\times$ $1\text{--}3$ RX antennas | **Moderate–high 3D/4D rank:** tens–hundreds of range bins $\times$ multi-element H/V arrays $\times$ coherent Doppler bins | **High 2D/3D spatial rank:** hundreds–thousands of $\lambda/2$-sampled aperture points (synthetic or physical array) |
| **Synchronization & Coherence Needs** | None with TX; local sweep clock & gain calibration only (receive-only) | Packet-level sync to TX preamble; **no** TX–RX LO lock $\Rightarrow$ raw single-antenna phase corrupted by CFO/SFO/STO unless differenced across co-clocked RX antennas | **Strict TX–RX coherence** (shared LO / clock for FMCW deramping or picosecond UWB timing) | **Strict spatial phase coherence** across entire aperture (e.g., stationary reference antenna + heterodyne/homodyne mixing [Holl & Reinhard, 2017]) |
| **Range / Delay Resolution** | Not applicable (no known TX waveform; autocorrelation phase lost) | $7.50\text{ m}$ (20 MHz), $1.87\text{ m}$ (80 MHz), $0.94\text{ m}$ (160 MHz) monostatic eq. | $30\text{ cm}$ (500 MHz UWB) down to **$8.4\text{ cm}$** (1.78 GHz FMCW) | Depth from wavefront curvature / multi-frequency back-propagation across meter-scale aperture |
| **Angular / Cross-Range Resolution** | None ($M=1$, omnidirectional) | None ($M=1$) to $\sim 38^\circ\text{--}57^\circ$ ($M=2\text{--}3$ antennas) | $\sim 10^\circ\text{--}15^\circ$ (e.g., dual H/V arrays in RF-Pose [Zhao et al., 2018]) | **Centimeter-scale** ($\sim \lambda/2$ to few $\lambda$) over meter-sized scan plane (e.g., $3\text{ m} \times 2\text{ m}$ scan [Holl & Reinhard, 2017]) |
| **Wall & Clutter Vulnerability** | Conflates wall attenuation, TX power, and occupancy; uncalibrated | Strong static $H_s(f)$ masks weak changes; drywall transparency causes **adjacent-room spillover**; heavy walls drop SNR | Front-face wall flash & two-way wall loss ($2L_{\text{wall}}$); requires static-background subtraction / MIMO nulling; ghosts from multi-bounce | Multipath wall clutter requires digital dark-field filtering; mechanical scan requires **static scene** during long acquisition |
| **Physically Defensible Output** | Frequency-time energy waterfall with explicit units, sweep timing, and gaps | Link-perturbation / motion indicator (*change / no change / unavailable*) on a qualified link | Coarse 3D/4D reflection heatmaps of moving scatterers; velocity/range tracks | Wavefront / shape reconstruction of high-contrast static scatterers (e.g., aluminum foil cross) or emitters in a characterized setup |
| **Invalid Over-Claims** | "RF energy peak = person or Wi-Fi device"; "waterfall = CSI or motion proof" | "Single Wi-Fi link = camera / room map"; "still link = empty room"; "cross-room transfer without re-qualification" | "Through-wall radar works through all walls (e.g., rebar concrete / foil)"; "rendered skeleton = optical photograph" | "One stationary SDR antenna substitutes for a coherent meter-scale aperture"; "building simulation = live building field test" |

### 6.2 Reading Landmark Demonstrations Through Their Physics

Viewing seminal published results through the physical bounds of Sections 2–5 clarifies *exactly* what each achieved—and why none translates directly to an ordinary single SDR or stock router:

- **MIT Wi-Vi [Adib & Katabi, 2013]:** Operated in the 2.4 GHz band using custom USRP software-defined radios, **active MIMO interference nulling** (explicitly cancelling the strong direct path and static front-face wall reflection), and **Inverse Synthetic Aperture Radar (ISAR)** processing—relying on the *target's own motion* across time to synthesize an effective spatial aperture. It demonstrated moving-target tracking and coarse gestures through walls, not static imaging or passive receive-only sensing.
- **TUM Holography of Wi-Fi Radiation [Holl & Reinhard, 2017]:** Used an unmodified commercial Wi-Fi router only as an **illuminator**, *not* as the imaging sensor. The imaging aperture was a **meter-scale 2D mechanical scan** (roughly $3\text{ m} \times 2\text{ m}$) using a moving probe antenna mixed coherently against a **stationary reference antenna**, reconstructing a static, high-contrast **aluminum-foil cross** in experiment (while the larger multi-room building reconstruction was a numerical simulation). A single stationary receive antenna lacks the entire spatial aperture and coherent reference required by this physics.
- **IEEE 802.11bf-2025 [Ropitault et al., 2024]:** Standardizes MAC/PHY sensing procedures (initiator/responder roles, sounding feedback, sub-7 GHz and 60 GHz mmWave sensing) so compliant chipsets can expose structured CSI measurements without ad-hoc firmware hacks. However, standardization does not alter Maxwell's equations: a sub-7 GHz 802.11bf link with 20–80 MHz bandwidth and 2–3 antennas remains subject to the exact range, diffraction, Fresnel blind-spot, and wall-attenuation bounds derived above—and a published standard does not guarantee that existing consumer hardware or OS drivers expose CSI.

### 6.3 What Learned Neural Priors Are Actually Substituting When Physical Rank Is Insufficient

Two prominent neural-network sensing papers—**MIT RF-Pose** [Zhao et al., 2018] and **CMU DensePose From WiFi** [Geng et al., 2023]—produce visually compelling human stick figures and body-surface UV meshes from radio data. From inverse-problem theory (Section 5.1), comparing them side by side exposes the exact boundary between **physical measurement information** and **learned generative prior**:

1. **MIT RF-Pose [Zhao et al., 2018]: Moderate physical spatial rank + anatomical prior.**
   - *Hardware physics:* Custom active FMCW radar sweeping **5.46–7.24 GHz ($B = 1.78\text{ GHz}$)** with horizontal and vertical antenna arrays, delivering genuine physical range resolution of $\sim 8.4\text{--}10\text{ cm}$ and angular resolution of $\sim 15^\circ$. The raw RF input already forms a coarse 3D spatio-temporal reflection heatmap localizing moving torso and limb clusters.
   - *Role of the neural network:* Trained via cross-modal supervision from synchronized video keypoints (OpenPose teacher; RF-only at inference), the network maps coarse reflection blobs onto the low-dimensional manifold of human skeletal kinematics (reporting keypoint average precision of **62.4** in visible scenes and **58.1** in its through-wall evaluation [Zhao et al., 2018]). Even with 1.78 GHz of custom radar bandwidth, multi-person overlap and specular limb dropout still degrade predictions.
2. **CMU DensePose From WiFi [Geng et al., 2023]: Severely underdetermined physical rank + heavy environment-coupled prior.**
   - *Hardware physics:* Commodity **$3\times 3$ MIMO Wi-Fi at 2.4 GHz reporting 30 OFDM subcarriers** (narrowband 20 MHz channel). By Tables 5.1 and 5.2, the physical resolution bounds of this sensor are $\Delta R \approx 7.5\text{ m}$ and $\Delta \theta \approx 38^\circ$ ($\Delta x \approx 2.0\text{ m}$ at $3\text{ m}$ range). **The sensor physically cannot resolve a human head from an elbow or separate limbs spatially.**
   - *Role of the neural network:* Because the forward operator $\mathcal{F}$ is overwhelmingly rank-deficient for 2D/3D body-surface reconstruction, the deep architecture is not inverting wavefronts into body geometry; it is learning an **empirical, room-specific lookup/regression from multipath interference fingerprints** into the constrained space of DensePose UV coordinates. Every pixel of fine anatomical smoothness is supplied by the **learned human-body prior** and anchored by the **training room's static multipath signature $H_s(f)$**.
   - *Physical confirmation of prior dominance:* When evaluated under the **same-layout protocol** (shared room multipath basis), bounding-box detection AP@50 reached 87.2%; when evaluated under the **different-layout protocol** (holding out an unseen room where $H_s(f)$ and wall-bounce geometry change), performance dropped sharply [Geng et al., 2023]. Whenever the static room Green's function changes, the physical mapping $\chi \mapsto H(t, f)$ rotates into a different subspace, breaking empirical associations that depended on room-specific multipath rather than direct spatial imaging.

**Epistemic rule for SeeFi:** A photorealistic skeleton, body mesh, or room outline is evidence of the *expressiveness of the output renderer or generative prior*, never proof that the RF sensor physically measured that spatial detail.

---

## 7. Direct Implications for SeeFi (Mapping Theory to Issues #1, #2, and #3)

The physics derived in Sections 2–6 translates directly into concrete architectural invariants, falsifiable experimental predictions, and strict non-goals across SeeFi's three active GitHub issues.

### 7.1 Issue #2: Spectrum Replay and Optional Receive-Only HackRF Pro Input

> *Issue #2 scope:* Dependency-light Rust CLI and synthetic known-peak waterfall/replay fixture first; optional receive-only aggregate import from HackRF Pro later; no transmit, firmware changes, payload decode, or presence claims.

- **Why Issue #2 must remain pure spectrum:** By Section 5.4, a receive-only stepped power spectrum discards phase, mixes unknown bursty transmitter waveforms $X(t, f)$ with channel fading $H(t, f)$, and observes frequency bins non-simultaneously across sweep intervals. Treating waterfall energy as CSI, motion proof, occupancy, or device identity is physically invalid.
- **Units and calibration honesty:** Uncalibrated SDR FFT magnitudes (dBFS-like receiver levels) depend on front-end LNA/VGA gain settings, antenna factor, cable loss, and RBW (resolution bandwidth). Until end-to-end calibrated against a known RF reference source, levels must be displayed with truthful relative/instrument units—never relabeled as absolute field strength ($\text{dB}\mu\text{V/m}$) or absolute $\text{dBm}$ ([docs/visual-direction.md](../visual-direction.md)).
- **Sweep non-simultaneity and gap integrity:** Because a stepped sweep covers sub-bands sequentially, transient bursts shorter than one sweep period can be missed or split across frames, and dropped USB/capture windows create genuine missing time. Interpolating or smoothing across missing acquisition windows fabricates nonexistent RF observations; explicit gap markers are physically mandatory.

### 7.2 Issue #3: First Waterfall Instrument Screen

> *Issue #3 scope:* One replay-led reference screen (edge-to-edge waterfall, linked frequency trace, frozen inspection, compact units/status, legible gaps) verified on a deterministic synthetic fixture before expanding to other displays.

- **Visual honesty as measurement fidelity:** The constraints in [docs/visual-direction.md](../visual-direction.md)—no arbitrary temporal/spectral smoothing that invents samples, no fake radar rings or body silhouettes, explicit `Synthetic` / `Replay` / `Live` badges, pinned scales, and distinct blank bands for acquisition gaps—are not merely aesthetic choices. They enforce isomorphism between what is drawn on screen and the actual physical information content of power-only spectral data (Section 5.4).
- **Separation of displays:** Even if Issue #1 later earns a qualified motion indicator, keeping motion strictly in a separate text-labeled synchronized strip (*change detected / no change detected / unavailable*) prevents viewers from conflating spectral energy bursts with physical channel perturbations.

### 7.3 Issue #1: Testing Whether Wi-Fi CSI Adds Repeatable Motion Evidence in a Consented Lab Link

> *Issue #1 scope:* Separate CSI experiment on compatible, owned radios in a consented controlled space; transparent offline change-detector baseline against labelled mechanical fixtures; whole held-out sessions and cross-day tests; report false alarms/hour, miss rate, detection latency, and abstention/unknown rate; no vital signs, pose, identity, or shared-wall testing.

Sections 2–5 yield **six falsifiable physical predictions and protocol invariants** that should govern Issue #1's experimental design:

1. **Fresnel-calibrated fixture placement *and* deliberate blind-spot controls:**
   - *Positive motion control:* Place the mechanical fixture (e.g., a motorized reflector or swinging/translating non-person arm) off the LoS axis at a documented distance so its stroke crosses Fresnel boundaries **normally** by at least $\Delta d \ge \lambda/2$ (e.g., $\ge 3\text{--}6\text{ cm}$ normal displacement at 5 GHz or $\ge 6\text{--}12\text{ cm}$ at 2.4 GHz; Table 3.1).
   - *Physics-driven stress test:* Include a documented **tangential-motion** orientation (moving parallel to the local Fresnel tangent) and/or a **small-displacement sweep** ($\delta d < \lambda/4$) stepped across $\lambda/4$ positions to test directly whether an amplitude-only baseline exhibits the predicted Fresnel quadrature dead zones (Section 3.3). Surfacing that miss rate honestly validates the physical model rather than hiding a failure mode.
2. **Packet-rate floor derived from bistatic Doppler (Nyquist invariant):**
   - By Table 2.2, avoiding temporal Doppler aliasing requires a controlled, steady CSI packet rate $f_s > 4 v_{\max} / \lambda$ (e.g., for $v_{\max} = 1.0\text{ m/s}$, $f_s \gtrsim 40\text{ Hz}$ at 2.4 GHz and $f_s \gtrsim 80\text{--}100\text{ Hz}$ at 5 GHz).
   - *Negative control prediction:* Varying packet rate, introducing bursty background Wi-Fi traffic, or injecting dropped packets must be explicitly tested as negative controls; if a candidate detector fires on traffic-rate changes or AGC gain steps $g_{\text{AGC}}(t)$ (Section 2.2) during a quiet room, the statistic is measuring radio/MAC state rather than physical motion.
3. **Whole-session and cross-day splits mandated by WSSUS violation:**
   - Because indoor channels are non-stationary and deterministically tied to room geometry (Section 2.4), splitting adjacent frames from the same recording leaks the day's static phasor $H_s(f)$ and hardware drift state across train and test sets. Evaluating on **entire held-out sessions collected on separate days**—plus a deliberate *furniture-repositioned* negative control (e.g., moving a chair between sessions)—directly tests whether the change statistic generalizes beyond a frozen background.
4. **Drywall transparency and the spillover qualification boundary:**
   - By Table 4.2, interior drywall attenuates 2.4–6 GHz waves by only $\sim 0.5\text{--}2\text{ dB}$ one-way. Motion outside a drywall-bounded test room (hallway traffic, neighboring office) sits inside higher-order Fresnel zones ($n > 1$) and will perturb $H(t, f)$ unless geometrically distant or isolated.
   - *Falsifiable qualification check:* Run explicit **out-of-zone activity negative controls** (controlled motion outside the designated test zone/room boundary, strictly within authorized space—never testing through shared/neighbor walls). If off-zone perturbations cannot be reliably distinguished from in-zone fixture motion, the single-link setup **must be marked unqualified** for room-attributed motion, exactly as mandated in [docs/research.md](../research.md) and Issue #1.
5. **Stationarity invariant (`no change detected` $\not\Rightarrow$ `empty`):**
   - Include a mandatory **quiet-with-stationary-fixture** control session (identical fixture placed inside Fresnel zone 1–2, powered off). By Section 3.4, any valid temporal change detector must produce the same `no change detected` output as an empty-room session; any claim of "room empty" is physically falsified.
6. **Hardware-artifact controls (AGC, CFO/SFO, single-antenna vs. multi-antenna):**
   - Commodity 1-antenna chipsets (e.g., ESP32) expose amplitude plus CFO/SFO-corrupted phase, whereas 2+ co-clocked RX antennas allow complex CSI-ratio phase cancellation [Zeng et al., 2019]. Additionally, receiver AGC jumps create step discontinuities across all subcarriers simultaneously—which a naive amplitude-variance detector can mistake for motion unless normalized or gated by AGC/RSSI telemetry.

### 7.4 High-Leverage Open Physics Questions to Resolve Before Hardware or Lab Experiments

Before committing to specific CSI hardware, fixture geometry, or baseline algorithms in Issue #1, three physics-grounded design questions should be resolved explicitly:

1. **Single-antenna amplitude-only (e.g., ESP32) vs. co-clocked multi-antenna complex CSI ratio:**
   Because single-antenna amplitude detectors are mathematically guaranteed to possess $\lambda/2$-periodic Fresnel quadrature blind spots (Section 3.3) and are vulnerable to AGC gain steps (Section 2.2), does Issue #1 intentionally benchmark a 1-antenna amplitude baseline *first* to quantify blind-spot miss rates empirically, or should the initial qualified link require $\ge 2$ co-clocked receive antennas so complex CSI-ratio phase complementarity can be tested against amplitude-only baselines?
2. **Controlled active sounding rate vs. passive ambient Wi-Fi frames:**
   Table 2.2 shows that passive ambient beacon rates ($\sim 10\text{ Hz}$) temporally alias fixture speeds above $\sim 0.15\text{--}0.30\text{ m/s}$ and couple motion energy to traffic burstiness. Should Issue #1 mandate a dedicated, constant-rate local probe stream between two owned lab nodes (e.g., fixed $100\text{ Hz}$ on an owned channel, fixed TX power, fixed MCS/bandwidth) to decouple channel kinematics from MAC-layer traffic variability?
3. **Defining an operational "spillover ratio" criterion for room qualification:**
   Given that interior drywall provides $< 2\text{ dB}$ attenuation (Table 4.2), a single narrowband link has no intrinsic range gate ($7.5\text{ m}$ resolution at 20 MHz; Table 5.1) to stop sensing at a drywall partition. What quantitative separation threshold between an **in-zone fixture** and an **out-of-zone negative-control fixture** (e.g., false-alarm ceiling during controlled hallway/adjacent-zone motion, or geometric link placement / directional antenna baffling) defines whether a lab setup passes or fails SeeFi's qualification gate?

---

## 8. References

All citations below were verified against published bibliographic records and official standards repositories.

1. **Adib, F., & Katabi, D. (2013).** "See Through Walls with Wi-Fi!" *Proceedings of ACM SIGCOMM 2013*, pp. 75–86. DOI: [10.1145/2534169.2486039](https://doi.org/10.1145/2534169.2486039).
2. **Bello, P. A. (1963).** "Characterization of Randomly Time-Variant Linear Channels." *IEEE Transactions on Communications Systems*, 11(4), 360–393. DOI: [10.1109/TCOM.1963.1088793](https://doi.org/10.1109/TCOM.1963.1088793).
3. **Colton, D., & Kress, R. (2013).** *Inverse Acoustic and Electromagnetic Scattering Theory* (3rd ed.). Applied Mathematical Sciences, Vol. 93, Springer. DOI: [10.1007/978-1-4614-4942-3](https://doi.org/10.1007/978-1-4614-4942-3).
4. **Geng, J., Huang, D., & De la Torre, F. (2023).** "DensePose From WiFi." *arXiv preprint* [arXiv:2301.00250](https://arxiv.org/abs/2301.00250).
5. **Hadamard, J. (1902).** "Sur les problèmes aux dérivées partielles et leur signification physique." *Princeton University Bulletin*, 13, 49–52.
6. **Holl, P. M., & Reinhard, F. (2017).** "Holography of Wi-Fi Radiation." *Physical Review Letters*, 118(18), 183901. DOI: [10.1103/PhysRevLett.118.183901](https://doi.org/10.1103/PhysRevLett.118.183901) (preprint: [arXiv:1612.03194](https://arxiv.org/abs/1612.03194)).
7. **IEEE 802.11bf-2025.** *IEEE Standard for Information Technology—Telecommunications and Information Exchange between Systems—Local and Metropolitan Area Networks—Specific Requirements—Part 11: Wireless LAN Medium Access Control (MAC) and Physical Layer (PHY) Specifications—Amendment: Enhancements for Wireless Local Area Network (WLAN) Sensing.* Official standard page: [standards.ieee.org/ieee/802.11bf/11574/](https://standards.ieee.org/ieee/802.11bf/11574/).
8. **IEEE 802.11 TGn Channel Models.** Erceg, V., et al. (2004). *TGn Channel Models*, IEEE 802.11-03/940r4 (defining indoor Models A–F with $\tau_{\text{rms}} \in \{0, 15, 30, 50, 100, 150\}\text{ ns}$).
9. **ITU-R P.2040-3 (August 2023).** *Effects of building materials and structures on radiowave propagation above about 100 MHz.* International Telecommunication Union. [itu.int/rec/R-REC-P.2040/](https://www.itu.int/rec/R-REC-P.2040/).
10. **ITU-R P.2109-2 (2023).** *Prediction of building entry loss.* International Telecommunication Union. [itu.int/rec/R-REC-P.2109/](https://www.itu.int/rec/R-REC-P.2109/).
11. **Kay, S. M. (1993).** *Fundamentals of Statistical Signal Processing, Volume I: Estimation Theory.* Prentice Hall.
12. **Ma, Y., Zhou, G., & Wang, S. (2019).** "WiFi Sensing with Channel State Information: A Survey." *ACM Computing Surveys*, 52(3), Article 59, pp. 1–36. DOI: [10.1145/3310194](https://doi.org/10.1145/3310194).
13. **Matz, G. (2005).** "On Non-WSSUS Wireless Fading Channels." *IEEE Transactions on Wireless Communications*, 4(5), 2465–2478. DOI: [10.1109/TWC.2005.853905](https://doi.org/10.1109/TWC.2005.853905).
14. **Richards, M. A. (2014).** *Fundamentals of Radar Signal Processing* (2nd ed.). McGraw-Hill Education.
15. **Ropitault, T., da Silva, C. R. C. M., Blandino, S., Sahoo, A., Golmie, N. T., Yoon, K., Aldana, C. H., & Hu, C.-Y. (2024).** "IEEE 802.11bf WLAN Sensing Procedure: Enabling the Widespread Adoption of WiFi Sensing." *IEEE Communications Standards Magazine*, 8(1), 58–64. DOI: [10.1109/MCOMSTD.0004.2200062](https://doi.org/10.1109/MCOMSTD.0004.2200062) (NIST overview: [nist.gov](https://www.nist.gov/publications/ieee-80211bf-enabling-widespread-adoption-wi-fi-sensing)).
16. **Saleh, A. A. M., & Valenzuela, R. A. (1987).** "A Statistical Model for Indoor Multipath Propagation." *IEEE Journal on Selected Areas in Communications*, 5(2), 128–137. DOI: [10.1109/JSAC.1987.1146527](https://doi.org/10.1109/JSAC.1987.1146527).
17. **Stoica, P., & Nehorai, A. (1989).** "MUSIC, Maximum Likelihood, and Cramer-Rao Bound." *IEEE Transactions on Acoustics, Speech, and Signal Processing*, 37(5), 720–741. DOI: [10.1109/29.17564](https://doi.org/10.1109/29.17564).
18. **Stone, W. C. (1997).** *Electromagnetic Signal Attenuation in Construction Materials* (NIST Construction Automation Program, Report No. 3). NISTIR 6055, National Institute of Standards and Technology, October 1997. DOI: [10.6028/NIST.IR.6055](https://doi.org/10.6028/NIST.IR.6055).
19. **Wang, H., Zhang, D., Ma, J., Wang, Y., Wang, Y., Wu, D., Gu, T., & Xie, B. (2016).** "Human Respiration Detection with Commodity WiFi Devices: Do User Location and Body Orientation Matter?" *Proceedings of the 2016 ACM International Joint Conference on Pervasive and Ubiquitous Computing (UbiComp '16)*, pp. 25–36. DOI: [10.1145/2971648.2971744](https://doi.org/10.1145/2971648.2971744).
20. **Wu, D., Zhang, D., Xu, C., Wang, H., & Li, X. (2017).** "Device-Free WiFi Human Sensing: From Pattern-Based to Model-Based Approaches." *IEEE Communications Magazine*, 55(10), 91–97. DOI: [10.1109/MCOM.2017.1700143](https://doi.org/10.1109/MCOM.2017.1700143).
21. **Zeng, Y., Wu, D., Xiong, J., Yi, E., Gao, R., & Zhang, D. (2019).** "FarSense: Pushing the Range Limit of WiFi-based Respiration Sensing with CSI Ratio of Two Antennas." *Proceedings of the ACM on Interactive, Mobile, Wearable and Ubiquitous Technologies (IMWUT)*, 3(3), Article 121. DOI: [10.1145/3351279](https://doi.org/10.1145/3351279).
22. **Zhang, D., Wang, H., & Wu, D. (2017).** "Toward Centimeter-Scale Human Activity Sensing with Wi-Fi Signals." *Computer* (IEEE), 50(1), 48–57. DOI: [10.1109/MC.2017.7](https://doi.org/10.1109/MC.2017.7).
23. **Zhao, M., Li, T., Abu Alsheikh, M., Tian, Y., Zhao, H., Torralba, A., & Katabi, D. (2018).** "Through-Wall Human Pose Estimation Using Radio Signals." *Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR 2018)*, pp. 7356–7365. ([Paper PDF](https://rfpose.csail.mit.edu/files/rfpose_cvpr_zhao.pdf)).
