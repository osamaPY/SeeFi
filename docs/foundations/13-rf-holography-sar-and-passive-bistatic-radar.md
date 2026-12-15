# RF Holography, Synthetic Aperture Radar (SAR), and Passive Bistatic Wi-Fi Radar

> **Epistemic Status & Scope**
> - **Status:** Foundational physics, wave-propagation, and signal-processing design monograph (December 2026). **Zero** SeeFi holographic hardware captures, live passive-radar detections, or empirical through-wall reconstructions are reported here.
> - **Quantitative Provenance:** Every numeric result in this document is explicitly labeled as either an **exact closed-form analytical derivation** (evaluated with $c = 299\,792\,458\text{ m/s}$ and ITU-R P.2040-3 constitutive models) or an **empirical / architectural specification from cited peer-reviewed literature**.
> - **Sign Convention:** Consistent with [01-rf-channel-physics-and-inverse-limits.md](01-rf-channel-physics-and-inverse-limits.md), [06-mathematics-time-frequency-and-inverse-theory.md](06-mathematics-time-frequency-and-inverse-theory.md), [07-electromagnetism-scattering-and-noise-physics.md](07-electromagnetism-scattering-and-noise-physics.md), and [fresnel.rs](../../crates/seefi-core/src/fresnel.rs), this monograph adopts the RF engineering time-harmonic convention $e^{+j\omega t}$ ($j = \sqrt{-1}$), under which an outgoing spherical wave carries spatial phase $e^{-j k_0 R}$ and its matched-filter backpropagation kernel carries $+j k_0 R$. (Optics and physics texts such as Holl & Reinhard [2017] and Goodman [2005] adopt $e^{-i\omega t}$ with $i = -j$; every physical observable is invariant under $j \leftrightarrow -i$.)
> - **Privacy & Non-Claim Boundary:** Micro-Doppler vital-sign physics (Section 4.4) is derived strictly to quantify the physical sensitivity floor and to justify SeeFi's explicit policy prohibiting person identification, vital-sign extraction, or covert monitoring ([04-statistical-detection-and-evaluation.md](04-statistical-detection-and-evaluation.md)). Mode 6 targets calibrated, stationary, non-human geometric test fixtures (e.g., metallic crosses or calibration spheres) inside consented lab spaces.

---

## 0. Purpose, Coordinate System, and Continuity with SeeFi Modes 1–5

SeeFi's existing pure-Rust visualization and inverse-solver suite ([spatial-3d-verification.md](../spatial-3d-verification.md)) spans five complementary physical observables:

1. **Mode 1 (`spectrum` / 2D) & Mode 2 (`terrain` / 3D):** Receive-only aggregate power spectral density over $(\text{frequency}, \text{time}, \text{power})$ — zero invented room geometry ([02-sdr-spectral-estimation-and-hackrf.md](02-sdr-spectral-estimation-and-hackrf.md)).
2. **Mode 3 (`rti` / 3D):** Multi-node Radio Tomographic Imaging reconstructing scalar RF shadowing attenuation perturbations from an $N$-node perimeter transceiver ring ([rti.rs](../../crates/seefi-core/src/rti.rs)).
3. **Mode 4 (`emitters` / 3D):** Active-emitter localization via 802.11mc FTM/RTT 3D weighted Gauss–Newton multilateration and 4-element UCA complex Hermitian MUSIC Angle-of-Arrival ([localize.rs](../../crates/seefi-core/src/localize.rs)).
4. **Mode 5 (`fresnel` / 3D):** Exact 3D prolate-spheroid Fresnel zones, Method-of-Images specular wall/floor/ceiling bounces, and bistatic phase-gradient sensitivity $\|\nabla_{\mathbf{r}}(d_1 + d_2)\|/2$ ([fresnel.rs](../../crates/seefi-core/src/fresnel.rs)).

This monograph provides the electromagnetic, Fourier-optics, and radar-signal-processing theory for **coherent synthetic-aperture imaging and passive bistatic sensing**—directly specifying **SeeFi Mode 6** (`crates/seefi-core/src/holography.rs` and `crates/seefi-core/src/scene_holography.rs`) while drawing a sharp, Maxwell-derived boundary between true physical RF imaging and camera-supervised neural translation.

### World Coordinate & Electromagnetic Notation

Following [render3d.rs](../../crates/seefi-core/src/render3d.rs), [rti.rs](../../crates/seefi-core/src/rti.rs), and [fresnel.rs](../../crates/seefi-core/src/fresnel.rs):

- Free-space speed of light: $c = 299\,792\,458\text{ m/s}$ (`SPEED_OF_LIGHT_MPS`).
- Canonical Wi-Fi carrier frequencies analyzed throughout:
  - **$2.4\text{ GHz}$ band (Wi-Fi Channel 6):** $f_1 = 2.437\text{ GHz}$, $\lambda_1 = c / f_1 = 12.3017\text{ cm}$, $k_{0,1} = 2\pi / \lambda_1 = 51.076\text{ rad/m}$.
  - **$5.8\text{ GHz}$ band (5 GHz ISM / U-NII-3):** $f_2 = 5.800\text{ GHz}$, $\lambda_2 = c / f_2 = 5.1688\text{ cm}$, $k_{0,2} = 2\pi / \lambda_2 = 121.559\text{ rad/m}$.
- Sensor sample positions on a scan aperture $\Sigma$ (planar or arbitrary 3D trajectory) are denoted $\mathbf{p}_k = (x_k, y_k, z_k) \in \mathbb{R}^3$; candidate image voxels are denoted $\mathbf{r} = (x, y, z) \in V$; the stationary reference antenna sits at $\mathbf{p}_{\text{ref}}$; and the illuminating Wi-Fi transmitter (router/AP) sits at $\mathbf{p}_{\text{TX}}$. For planar derivations in Sections 2–3, local aperture coordinates set the scan plane at $z = 0$ with the target region at $z = z_0 = R > 0$, related to SeeFi's room-frame `Vec3` coordinates (where walls lie parallel to $Y = \text{const}$ or $X = \text{const}$) by an exact rigid orthonormal frame rotation.

---

## 1. Microwave and Wi-Fi Holography (Holl & Reinhard, *Phys. Rev. Lett.* 2017)

### 1.1 The Free-Running Oscillator Paradox

Classical microwave holography (Sheen, McMakin, & Hall, 2001) uses a vector network analyzer (VNA) or custom coherent transceiver where transmitter and receiver share a phase-locked local oscillator (LO), allowing direct measurement of the complex scattering parameter $S_{21}(\mathbf{p}_k) = |S_{21}(\mathbf{p}_k)|\,e^{j\Phi(\mathbf{p}_k)}$ across a synthetic aperture.

By contrast, an unmodified commercial Wi-Fi router is an **uncalibrated, free-running, burst-modulated communications transmitter**. As formalized in [01-rf-channel-physics-and-inverse-limits.md](01-rf-channel-physics-and-inverse-limits.md) (§2.2) and [03-wifi-csi-hardware-and-impairments.md](03-wifi-csi-hardware-and-impairments.md), the complex baseband electric field captured by a single scanning antenna at position $\mathbf{p}_k$ and time $t$ is corrupted by four unknown stochastic processes:

$$
E_{\text{scan}}(\mathbf{p}_k, t) = u(t - \tau_k) \, \exp\!\Bigl(j\bigl[\phi_{\text{TX}}(t) - \phi_{\text{RX}}(t) + \Delta\omega_{\text{CFO}}\,t\bigr]\Bigr) \, \psi_{\text{scan}}(\mathbf{p}_k) + n_{\text{scan}}(t)
$$

where:
1. $u(t)$ is the unknown, time-varying complex baseband OFDM/QPSK/QAM packet waveform (random data payload symbols, beacons, and intermittent MAC bursts);
2. $\phi_{\text{TX}}(t)$ is the free-running router PLL phase noise and random per-packet phase reset;
3. $\phi_{\text{RX}}(t)$ and $\Delta\omega_{\text{CFO}} = 2\pi(f_{\text{TX}} - f_{\text{RX}})$ are the receiver's independent LO phase and carrier frequency offset (typically $\pm 10\text{--}40\text{ ppm}$, i.e., $\pm 24\text{--}230\text{ kHz}$ at $2.4\text{--}5.8\text{ GHz}$);
4. $\psi_{\text{scan}}(\mathbf{p}_k) \in \mathbb{C}$ is the true, time-invariant spatial complex field (amplitude and propagation phase) at scan location $\mathbf{p}_k$ that we wish to recover; and
5. $n_{\text{scan}}(t) \sim \mathcal{CN}(0, \sigma_n^2)$ is complex circular thermal receiver noise.

Over a mechanical scan taking tens of seconds to several minutes, $\Delta\omega_{\text{CFO}} t$ winds through $10^6\text{--}10^8$ radians and $u(t)$ changes phase on every $4\,\mu\text{s}$ OFDM symbol. Recording $|E_{\text{scan}}(\mathbf{p}_k)|^2$ alone destroys all phase information ([01-rf-channel-physics-and-inverse-limits.md](01-rf-channel-physics-and-inverse-limits.md), §5.4), while recording raw complex $E_{\text{scan}}(\mathbf{p}_k, t)$ yields uniformly distributed random phase on $[-\pi, \pi)$ from point to point—destroying synthetic-aperture coherence entirely.

### 1.2 Exact Two-Antenna Cross-Correlation Hologram Derivation

Holl and Reinhard (*Phys. Rev. Lett.* **118**, 183901, 2017) demonstrated that a **single stationary reference antenna** placed at fixed position $\mathbf{p}_{\text{ref}}$ and sampled simultaneously with the scanning antenna through a **shared-LO dual-channel receiver** recovers a fully coherent complex phase hologram from an unmodified, free-running Wi-Fi router.

Let the stationary reference antenna sample the same incident router transmission at the same instant $t$:

$$
E_{\text{ref}}(t) = u(t - \tau_{\text{ref}}) \, \exp\!\Bigl(j\bigl[\phi_{\text{TX}}(t) - \phi_{\text{RX}}(t) + \Delta\omega_{\text{CFO}}\,t\bigr]\Bigr) \, \psi_{\text{ref}} + n_{\text{ref}}(t)
$$

Notice the critical hardware precondition: **both receiver channels MUST share a common local oscillator** (so $\phi_{\text{RX}}(t)$ and $\Delta\omega_{\text{CFO}}$ are identical in both branches up to a static, calibratable inter-channel phase offset $\phi_{\text{cal}}$) and synchronized ADC clocks (zero relative sampling frequency drift).

Forming the time-averaged two-antenna cross-correlation at scan point $\mathbf{p}_k$ over dwell interval $T_d$ (containing $N_s = f_s T_d$ complex baseband samples) yields the **cross-correlation hologram**:

$$
H(\mathbf{p}_k) \equiv \left\langle E_{\text{scan}}(\mathbf{p}_k, t) \, E_{\text{ref}}^*(t) \right\rangle_{T_d} = \frac{1}{T_d}\int_{t_k}^{t_k + T_d} E_{\text{scan}}(\mathbf{p}_k, t) \, E_{\text{ref}}^*(t) \, dt
$$

Expanding the product explicitly demonstrates how **all three coherence-destroying nuisance terms cancel simultaneously**:

$$
\begin{aligned}
E_{\text{scan}}(\mathbf{p}_k, t) \, E_{\text{ref}}^*(t) &= u(t - \tau_k) u^*(t - \tau_{\text{ref}}) \, \underbrace{e^{j(\phi_{\text{TX}} - \phi_{\text{RX}} + \Delta\omega_{\text{CFO}} t)} \, e^{-j(\phi_{\text{TX}} - \phi_{\text{RX}} + \Delta\omega_{\text{CFO}} t)}}_{=\,1 \text{ identically!}} \, \psi_{\text{scan}}(\mathbf{p}_k)\,\psi_{\text{ref}}^* \\
&\quad + n_{\text{scan}}(t)\,E_{\text{ref,sig}}^*(t) + E_{\text{scan,sig}}(\mathbf{p}_k, t)\,n_{\text{ref}}^*(t) + n_{\text{scan}}(t)\,n_{\text{ref}}^*(t)
\end{aligned}
$$

Taking the dwell-time average $\langle \cdot \rangle_{T_d}$ gives:

$$
H(\mathbf{p}_k) = \psi_{\text{ref}}^* \, R_u(\tau_k - \tau_{\text{ref}}) \, \psi_{\text{scan}}(\mathbf{p}_k) + \eta_k
$$

where $R_u(\Delta\tau) = \langle u(t - \tau_k) u^*(t - \tau_{\text{ref}}) \rangle_{T_d}$ is the baseband signal autocorrelation function and $\eta_k$ is the residual cross-noise term. Three profound physical consequences follow immediately:

1. **Exact Free-Running LO and CFO Cancellation:** Because the exponential phase factor multiplies its exact complex conjugate, arbitrary router PLL phase noise, per-packet phase jumps, and $\pm 100\text{ kHz}$ TX–RX CFO vanish identically—provided only that the differential propagation delay $\Delta\tau_k = \tau_k - \tau_{\text{ref}}$ is much shorter than the transmitter LO coherence time $\tau_{\text{coh,LO}}$ (easily satisfied indoors: $\Delta\tau_k \lesssim 30\text{ ns}$ vs. Wi-Fi crystal coherence times of $10\text{--}100\,\mu\text{s}$).
2. **Exact Unknown-Modulation Cancellation (Temporal Coherence Condition):** Even though $u(t)$ carries completely unknown encrypted Wi-Fi QAM payloads, its autocorrelation $R_u(\Delta\tau)$ is **real-valued and positive near $\Delta\tau = 0$** whenever the baseband power spectral density $S_u(f)$ is symmetric around $f_c$ and the differential path length $|\Delta d_k| = c|\tau_k - \tau_{\text{ref}}|$ is well inside the waveform's **coherence length**:
   $$
   L_{\text{coh}} = \frac{c}{B}
   $$
   For a $20\text{ MHz}$ Wi-Fi channel, $L_{\text{coh}} = 14.99\text{ m}$ ($L_{\text{coh}} = 7.49\text{ m}$ at $40\text{ MHz}$, $3.75\text{ m}$ at $80\text{ MHz}$). Across a $1.5\text{ m} \times 1.5\text{ m}$ indoor scan plane, $|\Delta d_k| \lesssim 2\text{ m} \ll 15\text{ m}$, so $R_u(\Delta\tau_k) \approx \langle |u|^2 \rangle = P_u > 0$ is real and nearly constant! Furthermore, because the complex scalar $\psi_{\text{ref}}^*$ is *fixed* across all scan positions $\mathbf{p}_k$, it introduces only a harmless global complex scale factor that drops out of reconstructed intensity $|\hat{U}(\mathbf{r})|^2$.
3. **Coherent Thermal-Noise Suppression & Zero-Mean Noise Cross-Correlation:** Because $n_{\text{scan}}(t)$ and $n_{\text{ref}}(t)$ originate in physically separate receiver front ends, they are statistically independent ($\mathbb{E}[n_{\text{scan}} n_{\text{ref}}^*] = 0$). Averaging over $N_s = B T_d$ independent time-bandwidth samples suppresses noise variance by $1/N_s$:
   $$
   \operatorname{Var}(\eta_k) = \frac{P_{\text{sig,ref}}\sigma_{n,\text{scan}}^2 + P_{\text{sig,scan}}\sigma_{n,\text{ref}}^2 + \sigma_{n,\text{scan}}^2 \sigma_{n,\text{ref}}^2}{N_s}
   $$
   At $B = 20\text{ MHz}$ and a $10\text{ ms}$ packet dwell, $N_s = 2 \times 10^5$ ($+53\text{ dB}$ noise-variance reduction), allowing high-SNR phase recovery even from weak scattered fields provided the reference antenna has high SNR ($P_{\text{sig,ref}} \gg \sigma_{n,\text{ref}}^2$).

#### Multi-Subcarrier OFDM CSI Extension (Per-Subcarrier Holography)

When using a phase-coherent MIMO Wi-Fi receiver rather than a raw RF correlator, forming the cross-correlation **per OFDM subcarrier** $f_m$ (identical in algebraic mechanism to the FarSense CSI conjugate-multiplication / ratio method in [03-wifi-csi-hardware-and-impairments.md](03-wifi-csi-hardware-and-impairments.md)):

$$
H(\mathbf{p}_k, f_m) = \left\langle \frac{\hat{H}_{\text{scan}}(\mathbf{p}_k, f_m) \, \hat{H}_{\text{ref}}^*(f_m)}{\bigl|\hat{H}_{\text{ref}}(f_m)\bigr|^2 + \epsilon} \right\rangle_{\text{packets}}
$$

simultaneously cancels **CFO, PLL phase, STO ($\tau_{\text{STO}}$), SFO ($\epsilon_{\text{SFO}}$), and common AGC steps** (provided both chains share one AGC or report per-chain gain), while normalizing out the reference channel's frequency-selective fading and preserving the exact multi-frequency dispersion across all $N_f$ subcarriers!

### 1.3 Quadrature Twin-Image Immunity, Direct-Path Subtraction, and Experimental Caveats

#### Why Complex RF Cross-Correlation Eliminates the Optical Twin Image

In classical optical holography (Gabor, 1948; Leith & Upatnieks, 1962), photographic film or a CMOS sensor measures only **real intensity**:

$$
I_{\text{opt}}(\mathbf{p}_k) = \bigl|\psi_{\text{scan}}(\mathbf{p}_k) + \psi_{\text{ref}}(\mathbf{p}_k)\bigr|^2 = |\psi_{\text{scan}}|^2 + |\psi_{\text{ref}}|^2 + \psi_{\text{scan}}\psi_{\text{ref}}^* + \psi_{\text{scan}}^*\psi_{\text{ref}}
$$

Backpropagating $I_{\text{opt}}$ reconstructs **four overlapping terms**: two zero-order DC halos ($|\psi_{\text{scan}}|^2 + |\psi_{\text{ref}}|^2$), the true virtual/real object image ($\psi_{\text{scan}}\psi_{\text{ref}}^*$), and an out-of-focus **conjugate twin image** ($\psi_{\text{scan}}^*\psi_{\text{ref}}$) located symmetrically at $-z_0$. Separating them in optics requires an off-axis reference tilt angle that consumes spatial bandwidth.

By contrast, an RF quadrature receiver records **both in-phase ($I$) and quadrature ($Q$) components** directly, so $H(\mathbf{p}_k) = \langle E_{\text{scan}} E_{\text{ref}}^* \rangle$ isolates the **single complex cross-term** $\psi_{\text{scan}}(\mathbf{p}_k)\psi_{\text{ref}}^*$ cleanly—yielding **zero DC glare and zero conjugate twin image** even for an on-axis geometry!

#### Direct-Path Clutter, Cable-Flex Phase Errors, and the Static-Scene Constraint

Despite this mathematical elegance, Holl & Reinhard's (2017) technique faces four strict physical constraints that are routinely omitted in popular media summaries:

1. **Direct Illumination Dominance (Bistatic Clutter):** The field at the scan plane is the coherent sum of the unobstructed (or wall-attenuated) direct illumination from the router $\psi_{\text{dir}}(\mathbf{p}_k)$ plus the much weaker scattered field from the target $\psi_{\text{scat}}(\mathbf{p}_k)$:
   $$
   \psi_{\text{scan}}(\mathbf{p}_k) = \psi_{\text{dir}}(\mathbf{p}_k) + \psi_{\text{scat}}(\mathbf{p}_k)
   $$
   Backpropagating raw $H(\mathbf{p}_k)$ reconstructs a blazing-bright image of the **router antenna itself** (as Holl & Reinhard demonstrated by imaging a router through a wall), swamping fainter passive targets. Recovering a passive reflective or transmissive object (such as Holl & Reinhard's aluminum cross behind a wall) requires either **background subtraction** $H_{\text{scat}}(\mathbf{p}_k) = H_{\text{with-target}}(\mathbf{p}_k) - H_{\text{empty-room}}(\mathbf{p}_k)$ (requiring absolute phase stability between two full scans) or **spatial/k-space filtering** of the known router wavefront.
2. **Coaxial Cable-Flex Phase Corruption:** As the scanning antenna traverses a $1.5\text{ m} \times 1.5\text{ m}$ plane, its flexible coaxial feed cable bends and stretches. In standard solid-PTFE coaxial cable (velocity factor $v_p \approx 0.695\,c$), an uncompensated electrical length change of just $\delta L = 1.0\text{ cm}$ shifts carrier phase by:
   $$
   \Delta\phi_{\text{coax}} = \frac{2\pi\,\delta L}{v_p\,\lambda} = \begin{cases} 0.73\text{ rad } (42.1^\circ) & \text{at } 2.437\text{ GHz} \\ 1.75\text{ rad } (100.2^\circ) & \text{at } 5.800\text{ GHz} \end{cases}
   $$
   At $5.8\text{ GHz}$, a mere $1\text{ cm}$ electrical cable-flex perturbation ruins constructive focusing unless phase-stable microwave test cables (e.g., expanded-PTFE armored coax) or an active fiber-optic/LO-calibrated probe head are used.
3. **Strict Scene Stationarity During Synthetic Scanning:** Because a mechanical scan samples $676$ to $3\,600$ spatial points sequentially over tens of seconds to several minutes, **both the target and the surrounding room multipath cavity must remain electromagnetically frozen** throughout the entire scan. A walking human moves meters during a scan, smearing completely across the hologram—which is why Holl & Reinhard's (2017) published images depicted **static, high-contrast metallic/dielectric test objects** (an aluminum cross) and static router sources, *not* real-time video of moving occupants!
4. **Reference-Channel Multipath Sensitivity:** Although $\psi_{\text{ref}}^*$ is nominally constant, if anything moves near the stationary reference antenna during the scan, $\psi_{\text{ref}}(t)$ drifts in amplitude and phase, injecting correlated phase errors across all subsequent scan rows.

---

## 2. Holographic Reconstruction Mathematics

Given a calibrated complex hologram $H(\mathbf{p}_k)$ sampled across an aperture $\Sigma$ (with background subtracted or source emission isolated), reconstructing the 3D scattered or radiated field distribution $\hat{U}(\mathbf{r})$ is an **inverse boundary-value problem** for the homogeneous scalar Helmholtz equation $(\nabla^2 + k_0^2)\psi(\mathbf{r}) = 0$ in the source-free half-space between the object and the scan plane.

### 2.1 Rayleigh–Sommerfeld and Kirchhoff–Fresnel Diffraction Integrals

Consider a planar scan aperture $\Sigma \subset \{z = 0\}$ recording the complex field $H(x', y', 0)$ radiated or scattered by objects in the half-space $z > 0$. Because waves traveled *from* the object ($z = z_0 > 0$) *to* the scan plane ($z = 0$) carrying outgoing spherical phase $e^{-j k_0 R} / R$, reconstructing the field back at the object plane $z = z_0$ requires **time reversal** (phase conjugation of the free-space Green's function, replacing $e^{-j k_0 R}$ with the converging kernel $e^{+j k_0 R}$).

Applying Green's second identity to the source-free slab $0 < z < z_0$ with the time-reversed Dirichlet half-space Green's function $G_{\text{RS1}}(\mathbf{r}, \mathbf{r}') = \frac{e^{+j k_0 R}}{4\pi R} - \frac{e^{+j k_0 \tilde{R}}}{4\pi \tilde{R}}$ (where $\tilde{R}$ is the mirror distance across $z = 0$) yields the exact **First Rayleigh–Sommerfeld (RS-I) backpropagation integral** (Goodman, 2005; Born & Wolf, 1999):

$$
\hat{U}_{\text{RS1}}(x, y, z_0) = -\frac{1}{2\pi} \iint_{\Sigma} H(x', y', 0) \, \frac{\partial}{\partial z_0}\!\left(\frac{e^{+j k_0 R}}{R}\right) dx'\,dy'
$$

Evaluating the normal derivative explicitly with $R = \sqrt{(x - x')^2 + (y - y')^2 + z_0^2}$ and direction cosine $\cos\theta = z_0 / R$:

$$
\hat{U}_{\text{RS1}}(x, y, z_0) = \frac{1}{2\pi} \iint_{\Sigma} H(x', y', 0) \left(\frac{1}{R} - j k_0\right) \frac{z_0}{R} \, \frac{e^{+j k_0 R}}{R} \, dx'\,dy'
$$

*(Exact sign verification under $e^{+j\omega t}$: substituting a uniform normal-incidence plane wave $H(x', y', 0) \equiv 1$ and $R\,dR = \rho\,d\rho$ gives $z_0 \int_{z_0}^{\infty} (R^{-2} - j k_0 R^{-1}) e^{+j k_0 R}\,dR = z_0\bigl[-e^{+j k_0 R}/R\bigr]_{z_0}^{\infty} = +e^{+j k_0 z_0}$, matching $G_{\text{ASM}}(0, 0; z_0)$ identically and reproducing $+H(x, y, 0)$ as $z_0 \to 0^+$. For $k_0 R \gg 1$—at $R = 2.0\text{ m}$, $k_0 R = 102.2$ at $2.437\text{ GHz}$ and $243.1$ at $5.800\text{ GHz}$—the $1/R$ reactive term is $< 1\%$ of the $-j k_0$ radiative term, yielding the classic prefactor $-\frac{j}{\lambda}\frac{z_0}{R}\frac{e^{+j k_0 R}}{R}$.)*

#### Kirchhoff–Fresnel Integral vs. Rayleigh–Sommerfeld

In the classical **Kirchhoff–Fresnel diffraction integral**, one assumes both the field and its normal derivative vanish outside $\Sigma$, which replaces the RS-I obliquity factor $\cos\theta = z_0/R$ with the Kirchhoff obliquity factor $\frac{1 + \cos\theta}{2}$ (for normal incidence illumination):

$$
\hat{U}_{\text{KF}}(x, y, z_0) = -\frac{j}{\lambda} \iint_{\Sigma} H(x', y', 0) \, \frac{1 + \cos\theta}{2} \, \frac{e^{+j k_0 R}}{R} \, dx'\,dy'
$$

Within our canonical $1.5\text{ m} \times 1.5\text{ m}$ aperture at $z_0 = 2.0\text{ m}$, an on-axis target sees $\theta \le 20.56^\circ$ ($\cos\theta \ge 0.936$, so $(1+\cos\theta)/2 \ge 0.968$): the two obliquity factors differ by at most $3.3\%$ at the aperture edge, though RS-I is mathematically self-consistent (it reproduces the exact boundary data $H(x', y', 0)$ as $z_0 \to 0^+$ without Kirchhoff's boundary contradiction) and corresponds *identically* to the Angular Spectrum Method below.

#### Quantitative Breakdown of the Paraxial Fresnel Approximation Indoors

Traditional optical texts expand the spherical distance $R$ in a binomial series around $z_0$:

$$
R = z_0 \sqrt{1 + \frac{\rho^2}{z_0^2}} = z_0 + \frac{\rho^2}{2 z_0} - \frac{\rho^4}{8 z_0^3} + \cdots, \qquad \rho = \sqrt{(x - x')^2 + (y - y')^2}
$$

Retaining only the quadratic term produces the **Fresnel paraxial diffraction integral** (evaluated by a single 2D FFT after multiplying by a quadratic chirp). **However, indoor Wi-Fi holography violates the Fresnel paraxial phase condition $k_0 \frac{\rho^4}{8 z_0^3} \ll \frac{\pi}{2}$ severely:**

**Table 2.1: Exact vs. Paraxial Fresnel Phase Error on a $1.5\text{ m} \times 1.5\text{ m}$ Aperture at $z_0 = 2.0\text{ m}$** *(Exact analytical calculations)*

| Target-to-Probe Geometry | Transverse Offset $\rho$ | Exact Path Error $\delta R = R_{\text{parax}} - R_{\text{exact}}$ | Phase Error @ $2.437\text{ GHz}$ | Phase Error @ $5.800\text{ GHz}$ | Paraxial Verdict |
|---|---:|---:|---:|---:|---|
| On-axis target to aperture side edge | $0.750\text{ m}$ | $0.462\text{ cm}$ | $0.236\text{ rad}$ ($13.5^\circ$) | $0.562\text{ rad}$ ($32.2^\circ$) | Mild coma/spherical aberration |
| On-axis target to aperture corner | $1.061\text{ m}$ | $1.740\text{ cm}$ | $0.889\text{ rad}$ ($50.9^\circ$) | **$2.116\text{ rad}$ ($121.2^\circ$)** | **Fails at $5.8\text{ GHz}$ ($> \pi/2$)** |
| Off-axis target $(0.5, 0.5)\text{ m}$ to far corner | $1.768\text{ m}$ | $11.198\text{ cm}$ | **$5.720\text{ rad}$ ($327.7^\circ$)** | **$13.612\text{ rad}$ ($779.9^\circ$)** | **Catastrophic defocus ($> 2\lambda$ error)** |

**Design consequence for SeeFi Mode 6:** Paraxial Fresnel and Fraunhofer far-field reconstructions are **physically invalid** for room-scale RF holography. Exact non-paraxial spherical-wave propagation—either the **Angular Spectrum Method** (for planar grids) or **Exact Matched-Filter Time-Domain Backprojection** (for arbitrary 3D trajectories)—is mandatory.

---

### 2.2 Angular Spectrum Plane-Wave Propagation (ASM)

The **Angular Spectrum Method (ASM)** solves the homogeneous Helmholtz equation $(\nabla^2 + k_0^2)\psi = 0$ *exactly*—with zero paraxial approximation—by decomposing the 2D scan-plane field into a superposition of monochromatic plane waves (Weyl, 1919; Goodman, 2005).

#### Step 1: Forward 2D Spatial Fourier Transform into $(k_x, k_y)$ Space

Compute the 2D spatial Fourier spectrum of the measured hologram $H(x, y, 0)$ on the scan plane $z = 0$:

$$
\tilde{H}(k_x, k_y; 0) = \mathcal{F}_{2\text{D}}\!\bigl\{H(x, y, 0)\bigr\} = \iint_{-\infty}^{\infty} H(x, y, 0) \, e^{-j(k_x x + k_y y)} \, dx\,dy
$$

Each Fourier component $(k_x, k_y)$ represents a plane wave with transverse wavevector $\mathbf{k}_\perp = (k_x, k_y)$ propagating at polar angle $\theta = \arcsin(\|\mathbf{k}_\perp\|_2 / k_0)$ relative to the aperture normal.

#### Step 2: Exact Helmholtz Dispersion & Evanescent-Wave Filtering

Substituting the inverse 2D Fourier representation $\hat{U}(x, y, z) = \frac{1}{(2\pi)^2} \iint \tilde{U}(k_x, k_y; z)\, e^{+j(k_x x + k_y y)}\, dk_x\,dk_y$ into the Helmholtz equation $(\frac{\partial^2}{\partial x^2} + \frac{\partial^2}{\partial y^2} + \frac{\partial^2}{\partial z^2} + k_0^2)\hat{U} = 0$ yields an uncoupled ODE for each spatial frequency:

$$
\frac{d^2 \tilde{U}(k_x, k_y; z)}{dz^2} + k_z^2 \, \tilde{U}(k_x, k_y; z) = 0, \qquad k_z(k_x, k_y) \equiv \sqrt{k_0^2 - k_x^2 - k_y^2}
$$

The dispersion relation splits the $(k_x, k_y)$ plane into two fundamentally distinct physical regimes separated by the **radiation circle** $\|\mathbf{k}_\perp\|_2 = k_0$:

1. **Propagating (Homogeneous) Waves ($k_x^2 + k_y^2 \le k_0^2$):** Here $k_z \in [0, k_0]$ is purely real. A wave traveling from the object ($z = z_0$) toward the scan plane ($z = 0$) accumulated phase $e^{-j k_z z_0}$; therefore, exact **backpropagation** from $z = 0$ back to $z = z_0$ multiplies each propagating mode by the unitary phase factor $\exp(+j k_z z_0)$.
2. **Evanescent (Inhomogeneous) Waves ($k_x^2 + k_y^2 > k_0^2$):** Here $k_z = -j \kappa$ is purely imaginary with real decay constant $\kappa = \sqrt{k_x^2 + k_y^2 - k_0^2} > 0$. In forward propagation across distance $z_0$, evanescent sub-wavelength detail decays exponentially as $e^{-\kappa z_0}$—the exact physical origin of the compact-operator exponential singular-value collapse derived in [06-mathematics-time-frequency-and-inverse-theory.md](06-mathematics-time-frequency-and-inverse-theory.md) (§4.2). At $z_0 = 2.0\text{ m}$ and $f = 5.800\text{ GHz}$ ($k_0 = 121.6\text{ rad/m}$), a spatial frequency just $10\%$ past the radiation circle ($k_\perp = 1.1\,k_0$, $\kappa = 55.7\text{ m}^{-1}$) is attenuated in forward propagation by $e^{-111.4} \approx 10^{-48.4}$ ($-968\text{ dB}$ in power!). Attempting to invert an evanescent mode during backpropagation would multiply receiver thermal noise by $+968\text{ dB}$, instantly overflowing IEEE 754 floating-point arithmetic.

Consequently, the exact **regularized ASM backpropagation transfer function** truncates (or Wiener-damps) all evanescent spatial frequencies outside the radiation circle:

$$
G_{\text{ASM}}(k_x, k_y; z_0) = \begin{cases}
\exp\!\Bigl(+j z_0 \sqrt{k_0^2 - k_x^2 - k_y^2}\Bigr), & k_x^2 + k_y^2 \le k_0^2 \\[6pt]
0, & k_x^2 + k_y^2 > k_0^2
\end{cases}
$$

*(For near-field probes within $z_0 \lesssim \lambda/2$, one may replace the hard cutoff with the Tikhonov–Wiener regularized inverse $\frac{e^{-\kappa z_0}}{e^{-2\kappa z_0} + \gamma_{\text{reg}}}$; at room standoff $z_0 = 2.0\text{ m} \gg \lambda$, $e^{-2\kappa z_0}$ is identically zero in `f32`/`f64`, so hard truncation at $k_\perp \le k_0$ is exact.)*

#### Step 3: Inverse 2D Spatial Fourier Transform

Applying the inverse 2D FFT recovers the complex reconstructed wavefield across the entire plane $z = z_0$ simultaneously:

$$
\hat{U}_{\text{ASM}}(x, y, z_0) = \mathcal{F}_{2\text{D}}^{-1}\!\Bigl\{\tilde{H}(k_x, k_y; 0) \, G_{\text{ASM}}(k_x, k_y; z_0)\Bigr\}
$$

and the reconstructed RF reflectivity intensity image is $I_{\text{ASM}}(x, y, z_0) = |\hat{U}_{\text{ASM}}(x, y, z_0)|^2$. By Weyl's identity, $\hat{U}_{\text{ASM}}$ is mathematically **identical** to the exact First Rayleigh–Sommerfeld convolution integral $\hat{U}_{\text{RS1}}$ (excluding evanescent modes) without any small-angle approximation!

#### Discrete 2D FFT Implementation Guards (Zero-Padding & Band-Limited ASM)

Implementing ASM on a finite $N_x \times N_y$ grid with pitch $(\Delta x, \Delta y)$ requires two numerical safeguards to prevent discrete FFT artifacts:

1. **Zero-Padding Against Circular Wrap-Around:** The discrete 2D FFT computes *circular* convolution. Wavefronts spreading from the aperture edges over distance $z_0$ wrap around to the opposite side of the image unless the hologram is zero-padded to at least $N_{\text{pad}} \ge 2 N_x$ (in practice, rounding up to the next power of two, e.g., $26 \to 64$ or $64 \to 128$, and $60 \to 128$ or $256$).
2. **Band-Limited ASM Phase-Rate Criterion (Matsushima & Shimobaba, 2009):** On a padded grid of width $L_{\text{pad}} = N_{\text{pad}}\Delta x$ with wavenumber bin spacing $\Delta k_x = 2\pi / L_{\text{pad}}$, the phase of $G_{\text{ASM}}$ is $\Phi(k_x, k_y) = z_0\sqrt{k_0^2 - k_x^2 - k_y^2}$. Its discrete derivative between adjacent $k_x$ bins must satisfy the Nyquist criterion $\left|\frac{\partial \Phi}{\partial k_x}\right| \Delta k_x \le \pi$, which enforces the exact **band-limited cutoff**:
   $$
   |k_x| \le k_{x,\lim} = \frac{k_0}{\sqrt{\bigl(2 z_0 / L_{\text{pad}}\bigr)^2 + 1}}, \qquad |k_y| \le k_{y,\lim} = \frac{k_0}{\sqrt{\bigl(2 z_0 / L_{\text{pad}}\bigr)^2 + 1}}
   $$
   For $L_{\text{pad}} = 3.0\text{ m}$ ($2\times$ zero-padded $1.5\text{ m}$ aperture) and $z_0 = 2.0\text{ m}$, $k_{x,\lim} = 0.60\,k_0$ (covering angles up to $\arcsin(0.60) = 36.9^\circ$, comfortably exceeding the aperture's $\theta_{\max} = 20.6^\circ$!). Zeroing $G_{\text{ASM}}$ outside the Matsushima–Shimobaba ellipse eliminates high-angle phase aliasing completely.

#### Wideband Multi-Frequency Extension: Range-Migration ($\omega\text{-}k$ / Stolt) Algorithm

When coherent data are captured across multiple OFDM subcarriers or an FMCW sweep $k_m = 2\pi f_m / c$, stacking ASM planes coherently over frequency yields the 3D multi-frequency reconstruction:

$$
\hat{U}_{3\text{D}}(x, y, z) = \sum_{m=1}^{N_f} \mathcal{F}_{2\text{D}}^{-1}\!\Bigl\{\tilde{H}(k_x, k_y; f_m) \, G_{\text{ASM}}(k_x, k_y; z, f_m)\Bigr\}
$$

For monostatic two-way wideband SAR (where $k_z = \sqrt{4 k_m^2 - k_x^2 - k_y^2}$), re-interpolating the 3D $(k_x, k_y, \omega)$ dataset onto a uniform $(k_x, k_y, k_z)$ grid (**Stolt interpolation**, Sheen et al. 2001; Soumekh 1999) turns the entire 3D volumetric reconstruction into a single 3D inverse FFT!

---

### 2.3 Exact Matched-Filter Time-Domain Backprojection (TDBP) for Arbitrary Trajectories

ASM requires samples on a **regular 2D Cartesian plane**. In real laboratories and field experiments—curved room walls, cylindrical/spherical robotic arms, or tracked handheld wands—scan positions $\{\mathbf{p}_k\}_{k=1}^{M} \subset \mathbb{R}^3$ are **non-planar and irregularly spaced**.

Under the single-scattering linearized forward model $s(\mathbf{p}_k) = \int_V \frac{\sigma(\mathbf{r})}{4\pi \|\mathbf{p}_k - \mathbf{r}\|_2} e^{-j k_0 \|\mathbf{p}_k - \mathbf{r}\|_2}\, d^3\mathbf{r}$ (for a fixed illuminator whose incident field is absorbed into the effective scatterer complex amplitude $\sigma(\mathbf{r}) = \chi(\mathbf{r})\psi_{\text{inc}}(\mathbf{r})$), the exact Hilbert-space **adjoint / matched-filter reconstruction operator** (Soumekh, 1999; Jakowatz et al., 1996) is **Time-Domain Backprojection (TDBP)**:

$$
I(\mathbf{r}) = \left|\sum_{k=1}^{M} w_k \, s(\mathbf{p}_k) \, \exp\!\bigl(+j k_0 \|\mathbf{r} - \mathbf{p}_k\|_2\bigr)\right|^2
$$

Here $s(\mathbf{p}_k) = H_{\text{scat}}(\mathbf{p}_k)$ is the calibrated complex cross-correlation hologram sample at 3D probe coordinate $\mathbf{p}_k$, and $w_k \ge 0$ is a real quadrature/apodization weight.

#### Bistatic Illuminator-Compensated, Monostatic SAR, and Wideband Forms

1. **Known-TX Bistatic Backprojection:** If the router sits close to the target volume (near-field curved illumination), the incident phase $e^{-j k_0 \|\mathbf{r} - \mathbf{p}_{\text{TX}}\|_2}$ varies across the scene. Including the TX-to-voxel phase term aligns bistatic wavefronts identically to the constant-path-length Fresnel ellipsoids of [fresnel.rs](../../crates/seefi-core/src/fresnel.rs):
   $$
   I_{\text{bistatic}}(\mathbf{r}) = \left|\sum_{k=1}^{M} w_k \, s(\mathbf{p}_k) \, \exp\!\Bigl(+j k_0 \bigl(\|\mathbf{r} - \mathbf{p}_{\text{TX}}\|_2 + \|\mathbf{r} - \mathbf{p}_k\|_2\bigr)\Bigr)\right|^2
   $$
2. **Monostatic Two-Way SAR Backprojection:** When TX and RX move together ($\mathbf{p}_{\text{TX},k} = \mathbf{p}_k$), the round-trip phase doubles to $+j 2 k_0 \|\mathbf{r} - \mathbf{p}_k\|_2$, halving the effective wavelength ($\lambda_{\text{eff}} = \lambda/2$) and doubling spatial resolution (at the cost of halving the required Nyquist sample pitch to $\lambda/4$).
3. **Multi-Frequency Wideband Backprojection:** Summing coherently over $N_f$ calibrated subcarriers $f_m$ ($k_m = 2\pi f_m / c$) simultaneously performs **cross-range aperture focusing** and **range compression** without any planar-grid restriction:
   $$
   I_{\text{WB}}(\mathbf{r}) = \left|\sum_{m=1}^{N_f} \sum_{k=1}^{M} w_{k,m} \, s(\mathbf{p}_k, f_m) \, \exp\!\Bigl(+j k_m \bigl(\|\mathbf{r} - \mathbf{p}_{\text{TX}}\|_2 + \|\mathbf{r} - \mathbf{p}_k\|_2\bigr)\Bigr)\right|^2
   $$

#### Optimal Quadrature & Apodization Weights $w_k$ for Handheld / Non-Uniform Scans

On an irregular handheld trajectory, a human operator inevitably pauses near turns and accelerates across straight sweeps. Setting naive uniform weights $w_k = 1$ severely over-weights slow regions, warping the synthetic aperture pattern and elevating sidelobes by $6\text{--}12\text{ dB}$. Principled weights factorize into three physical terms:

$$
w_k = \Delta A_k \cdot a_{\text{win}}(\mathbf{p}_k) \cdot \|\mathbf{r} - \mathbf{p}_k\|_2^{\gamma}
$$

- **Density compensation ($\Delta A_k$):** The local Voronoi surface area (for 2D non-uniform scan clouds) or local arc-length step $\frac{1}{2}(\|\mathbf{p}_{k+1} - \mathbf{p}_k\|_2 + \|\mathbf{p}_k - \mathbf{p}_{k-1}\|_2)$ (for 1D/serpentine trajectories), converting the discrete sum into a consistent Riemann approximation of the continuous surface integral.
- **Spatial apodization window ($a_{\text{win}}$):** Uniform rectangular weighting gives the narrowest mainlobe ($\Delta x_{3\text{dB}} = 0.886\,\lambda R/D$) but high first sidelobes at **$-13.26\text{ dB}$**, which can masquerade as secondary phantom scatterers. A 2D separable **Hann window** suppresses first sidelobes to **$-31.47\text{ dB}$** at the cost of a $1.63\times$ mainlobe broadening ($\Delta x_{3\text{dB}} = 1.44\,\lambda R/D$), directly paralleling the Harris-window leakage vs. ENBW trade-off in [02-sdr-spectral-estimation-and-hackrf.md](02-sdr-spectral-estimation-and-hackrf.md).
- **Geometric spreading exponent ($\gamma \in \{0, 1\}$):** $\gamma = 0$ is the SNR-maximizing matched filter under uniform receiver noise; $\gamma = 1$ (or $\|\mathbf{r} - \mathbf{p}_k\|_2 \cos\theta_k$ matching RS-I) compensates $1/R$ spreading for radiometrically unbiased reflectivity across wide ranges.

#### Ruze Phase-Coherence Tolerance: Why Unassisted Handheld Scanning Fails at 5.8 GHz

Every sample $\mathbf{p}_k$ in TDBP must be known to a small fraction of a wavelength. Modeling independent 3D position-tracking errors along the line of sight as zero-mean Gaussian with standard deviation $\sigma_p$, the induced RMS phase error is $\sigma_\phi = k_0 \sigma_p$ (one-way holography) or $\sigma_\phi = 2 k_0 \sigma_p$ (two-way monostatic SAR). By **Ruze's antenna tolerance theorem** (Ruze, 1966), random phase errors attenuate coherent peak image intensity by the Strehl ratio and redistribute lost mainlobe energy into a raised sidelobe speckle floor:

$$
\frac{\mathbb{E}\!\left[I_{\text{peak}}\right]}{I_0} = \exp\!\left(-\sigma_\phi^2\right)
$$

**Table 2.2: Exact Ruze Position-Tracking Accuracy Bounds** *(Analytical evaluation of $\exp(-\sigma_\phi^2)$)*

| Coherent Peak Loss Budget | Max RMS Phase Error $\sigma_\phi$ | One-Way $\sigma_p$ @ $2.437\text{ GHz}$ | One-Way $\sigma_p$ @ $5.800\text{ GHz}$ | Two-Way SAR $\sigma_p$ @ $2.437\text{ GHz}$ | Two-Way SAR $\sigma_p$ @ $5.800\text{ GHz}$ |
|---|---:|---:|---:|---:|---:|
| **$-1.0\text{ dB}$ (high fidelity)** | $0.480\text{ rad}$ ($\lambda/13.1$) | **$9.39\text{ mm}$** | **$3.95\text{ mm}$** | **$4.70\text{ mm}$** | **$1.97\text{ mm}$** |
| **$-3.0\text{ dB}$ (marginal focus)** | $0.831\text{ rad}$ ($\lambda/7.56$) | $16.27\text{ mm}$ | $6.84\text{ mm}$ | $8.13\text{ mm}$ | $3.42\text{ mm}$ |
| **$-10.0\text{ dB}$ (focus collapse)** | $1.517\text{ rad}$ ($\lambda/4.14$) | $29.71\text{ mm}$ | $12.48\text{ mm}$ | $14.85\text{ mm}$ | $6.24\text{ mm}$ |

Table 2.2 yields an immediate engineering reality check: **millimeter-grade position tracking is non-negotiable**. Smartphone MEMS IMUs drift by centimeters within a few seconds, collapsing $5.8\text{ GHz}$ coherent focus completely. Real handheld or robotic RF holography therefore requires either a rigid CNC/linear-stage gantry, sub-millimeter optical tracking (fiducial markers / motion capture / laser interferometer), or data-driven **Phase Gradient Autofocus (PGA)** (Jakowatz et al., 1996) when bright isolated point scatterers exist in the scene.

#### ASM vs. Exact Backprojection Algorithmic Trade-Off

| Property | Band-Limited Angular Spectrum Method (ASM) | Exact Matched-Filter Backprojection (TDBP) |
|---|---|---|
| **Allowed Aperture Geometry** | Strictly planar, uniform Cartesian grid | **Arbitrary 3D** (curved walls, cylindrical, robotic arm, tracked handheld) |
| **Non-Paraxial Accuracy** | Exact (matches First Rayleigh–Sommerfeld) | Exact (zero geometric approximation) |
| **Computational Complexity (1 slice $N_x \times N_y$)** | $O(N_{\text{pad}}^2 \log N_{\text{pad}})$ — **$2.39\text{ Mflops}$** at $128 \times 128$ | $O(M \, N_x N_y)$ — **$2.77\text{ M}$ pairs** ($2.4\text{ GHz}$) to **$14.75\text{ M}$ pairs** ($5.8\text{ GHz}$) onto $64 \times 64$ |
| **Planar Wall-Slab Compensation** | Trivial ($k$-space multiplication by $e^{+j k_{z,\text{wall}} d}$) | Requires Snell ray-refraction solver per $(\mathbf{p}_k, \mathbf{r})$ pair (or fast LUT) |
| **Arbitrary Near-Field TX Illumination** | Requires pre-demodulation or planar incident wave | Native via $+j k_0(\|\mathbf{r}-\mathbf{p}_{\text{TX}}\|_2 + \|\mathbf{r}-\mathbf{p}_k\|_2)$ |
| **Role in SeeFi Mode 6** | Fast real-time planar interactive $z$-sweeps ($< 2\text{ ms}$ CPU) | Canonical reference solver & non-planar / handheld trajectory engine |

---

## 3. Fundamental Aperture, Diffraction, Sampling, and Wall-Propagation Bounds

To ground SeeFi Mode 6 in exact, unyielding electromagnetic limits, we evaluate every fundamental diffraction, sampling, near-field, and wall-refraction bound on a concrete canonical lab geometry:

- **Synthetic scan plane:** Square aperture $D_x = D_y = D = 1.50\text{ m}$ (diagonal $D_{\text{diag}} = 1.50\sqrt{2} = 2.121\text{ m}$).
- **Target standoff range:** $R = z_0 = 2.00\text{ m}$ from the scan plane.
- **Geometric angular subtense (on-axis target):**
  $$
  \theta_{\max} = \arctan\!\left(\frac{D}{2R}\right) = \arctan(0.375) = 20.556^\circ, \qquad \text{NA} = \sin\theta_{\max} = \frac{D/2}{\sqrt{R^2 + (D/2)^2}} = 0.3511
  $$
- **Operating frequencies:** $f_1 = 2.437\text{ GHz}$ ($\lambda_1 = 12.3017\text{ cm}$) and $f_2 = 5.800\text{ GHz}$ ($\lambda_2 = 5.1688\text{ cm}$).

### 3.1 Cross-Range (Lateral) Diffraction Resolution

For a uniformly weighted square aperture of side $D$ focusing a point scatterer at range $R$ under **one-way holography** (fixed router illuminating the scene, scanning receive probe), the transverse 2D Point Spread Function (PSF) in the paraxial regime is separable:

$$
\text{PSF}_{\text{sq}}(x, y; R) \propto \operatorname{sinc}^2\!\left(\frac{D\,x}{\lambda R}\right) \operatorname{sinc}^2\!\left(\frac{D\,y}{\lambda R}\right), \qquad \operatorname{sinc}(u) \equiv \frac{\sin(\pi u)}{\pi u}
$$

Three standard lateral resolution metrics follow immediately:
1. **Square-aperture Rayleigh first-null resolution:** Setting $D x / (\lambda R) = 1$ gives:
   $$
   \Delta x_{\text{Rayleigh}} = \frac{\lambda R}{D}
   $$
   (For a circular aperture of diameter $D$, the Airy disk first zero replaces $1.00$ with $1.22$: $\Delta x_{\text{Airy}} = 1.22\,\lambda R/D$; the $-3\text{ dB}$ FWHM of a square aperture is $0.886\,\lambda R/D$.)
2. **Exact non-paraxial Abbe limit:** Because the aperture captures transverse wavenumbers up to $|k_x| \le k_0 \sin\theta_{\max} = k_0\,\text{NA}$, the wide-angle Fourier-bandwidth resolution is:
   $$
   \Delta x_{\text{Abbe}} = \frac{\pi}{k_0\,\text{NA}} = \frac{\lambda}{2\,\text{NA}} = \frac{\lambda \sqrt{R^2 + (D/2)^2}}{D}
   $$
   Note that $\Delta x_{\text{Abbe}}$ is $6.8\%$ coarser than the paraxial formula $\lambda R / D$ at $D/R = 0.75$ because $\sin\theta_{\max} = 0.3511 < \tan\theta_{\max} = 0.3750$.
3. **Monostatic two-way SAR factor-of-2 gain:** When TX and RX scan *together*, round-trip phase doubles ($k_{\text{eff}} = 2 k_0$), halving cross-range resolution to $\Delta x_{\text{SAR}} = \frac{\lambda R}{2D}$!

### 3.2 Axial (Depth-of-Focus / Range) Resolution in Single-Frequency Holography

A decisive physical distinction separates **single-frequency (CW / narrowband) holography** from **wideband radar**: in single-frequency holography, depth resolution comes *exclusively* from wavefront curvature across the aperture, not from time-of-flight delay!

Evaluating the on-axis Fresnel focusing integral at defocused plane $R + \delta z$ over a circular aperture of diameter $D$ (radius $a = D/2$) via substitution $u = \rho^2$ yields the exact **axial intensity PSF**:

$$
I_{\text{axial}}(\delta z) \propto \left|\int_{0}^{a} \exp\!\left(-j \frac{k_0 \rho^2}{2}\!\left[\frac{1}{R} - \frac{1}{R+\delta z}\right]\right) 2\pi\rho\,d\rho\right|^2 \approx (\pi a^2)^2 \, \operatorname{sinc}^2\!\left(\frac{D^2\,\delta z}{8\lambda R^2}\right)
$$

From this exact expression, every axial depth metric is determined unambiguously:

1. **Rayleigh Quarter-Wave Depth of Focus ($\text{OPD}_{\text{edge}} = \lambda/4$, $\Delta\phi_{\text{edge}} = \pi/2$):** Setting the edge-to-center quadratic path error $\frac{D^2 \delta z}{8 R^2} = \frac{\lambda}{4}$ gives the canonical **Rayleigh depth-of-focus scale**:
   $$
   \Delta z_{\text{Rayleigh}} = 2\lambda \left(\frac{R}{D}\right)^2
   $$
   At $\pm \Delta z_{\text{Rayleigh}}$, on-axis intensity drops to $\operatorname{sinc}^2(1/4) = 8/\pi^2 = 0.811$ ($-0.91\text{ dB}$); for two-way monostatic SAR (where phase doubles), $2\lambda(R/D)^2$ corresponds to a $-3.9\text{ dB}$ two-sided axial resolution.
2. **Full $-3\text{ dB}$ Axial Resolution and First Axial Null (One-Way CW Holography):** The $-3\text{ dB}$ half-power point of $\operatorname{sinc}^2(\xi)$ sits at $\xi = \pm 0.443$, giving a full two-sided $-3\text{ dB}$ axial lobe width of $\Delta z_{3\text{dB}} = 7.09\,\lambda(R/D)^2$ and first axial zero at $\delta z_{\text{null}} = 8\,\lambda(R/D)^2$ (exact non-paraxial $k_z$-bandwidth first zero: $\frac{2\pi}{\Delta k_z} = \frac{\lambda}{1 - \cos\theta_{\max}}$, since $1 - \cos\theta_{\max} = 0.0637 \approx D^2/(8R^2)$).

**Physical takeaway:** Even using the tight Rayleigh depth-of-focus metric $\Delta z_{\text{Rayleigh}} = 2\lambda(R/D)^2$, single-frequency holographic voxels are strongly elongated along the line of sight by the aspect ratio $\frac{\Delta z}{\Delta x} = 2\frac{R}{D} = 2.67\times$ (and $10.7\times$ comparing full $-3\text{ dB}$ axial vs. lateral widths!). At $5.800\text{ GHz}$, however, $\Delta z_{\text{Rayleigh}} = 18.4\text{ cm}$ ($-3\text{ dB}$ width $65.2\text{ cm}$) is still dramatically sharper in depth than a single $20\text{ MHz}$ ($\Delta R = 7.50\text{ m}$) or $80\text{ MHz}$ ($\Delta R = 1.87\text{ m}$) Wi-Fi link—demonstrating that at close room ranges ($R \sim D$), **large spatial aperture outperforms Wi-Fi bandwidth for depth localization**, while still trailing true $1.8\text{ GHz}$ UWB FMCW radar ($\Delta R = 8.4\text{ cm}$)!

### 3.3 Nyquist Spatial Sampling Pitch and Grating-Lobe Aliasing

Sampling the continuous hologram $H(x, y, 0)$ on a discrete grid of spacing $\Delta p$ replicates its spatial spectrum $\tilde{H}(k_x, k_y)$ periodically at integer multiples of $2\pi / \Delta p$. By Poisson summation, a real scatterer at angle $\theta_0$ generates spurious **grating-lobe ghost images** at angles $\theta_g$ satisfying:

$$
\sin\theta_g - \sin\theta_0 = m\,\frac{\lambda}{\Delta p} \quad (\text{one-way holography}), \qquad \sin\theta_g - \sin\theta_0 = m\,\frac{\lambda}{2\Delta p} \quad (\text{two-way monostatic SAR}), \qquad m \in \mathbb{Z}\setminus\{0\}
$$

To forbid all grating lobes across the entire visible hemisphere ($\theta_0, \theta_g \in (-\pi/2, +\pi/2)$, so $|\sin\theta_g - \sin\theta_0| < 2$), the **unconditional Nyquist spatial sampling bound** is:

$$
\Delta p \le \frac{\lambda}{2} \quad (\text{one-way holography}), \qquad \Delta p \le \frac{\lambda}{4} \quad (\text{two-way monostatic SAR})
$$

If the scene were guaranteed to contain *zero* scatterers outside a narrow field-of-view cone $|\theta| \le \theta_{\text{FOV}}$ (e.g., $\theta_{\text{FOV}} = 20.6^\circ$), the relaxed bound $\Delta p \le \frac{\lambda}{2\sin\theta_{\text{FOV}}}$ would permit sparser grids ($17.5\text{ cm}$ at $2.437\text{ GHz}$). **Indoors, that relaxation is a trap:** walls, floors, metal furniture, and the router itself radiate strongly at grazing angles $|\theta| \to 80^\circ\text{--}90^\circ$. Undersampling past $\lambda/2$ folds wide-angle wall multipath straight onto the boresight target image as bright ghost artifacts!

### 3.4 Near-Field Fresnel vs. Far-Field Fraunhofer Crossover

Three canonical radial regions surround an aperture of maximum extent $D$ (Balanis, 2012):

1. **Reactive near field:** $R < R_{\text{Fresnel}} = 0.62\sqrt{D^3 / \lambda}$.
2. **Radiating near field (Fresnel zone):** $0.62\sqrt{D^3/\lambda} \le R < R_{\text{ff}}$.
3. **Far field (Fraunhofer region):** $R \ge R_{\text{ff}} = \frac{2 D^2}{\lambda}$ (the range beyond which edge-to-center spherical wavefront sagitta drops below $\lambda/16$, i.e., $\pi/8\text{ rad}$).

For $D = 1.50\text{ m}$ at $R = 2.00\text{ m}$:
- At $2.437\text{ GHz}$, $R_{\text{ff}} = 36.58\text{ m}$ (and $73.16\text{ m}$ using diagonal $D_{\text{diag}}$), so $R / R_{\text{ff}} = 0.055$.
- At $5.800\text{ GHz}$, $R_{\text{ff}} = 87.06\text{ m}$ ($174.12\text{ m}$ diagonal), so $R / R_{\text{ff}} = 0.023$.
- The actual spherical wavefront sagitta at the aperture edge is $\Delta R_{\text{edge}} = \sqrt{R^2 + (D/2)^2} - R = 13.60\text{ cm}$—equal to **$1.11\,\lambda$ ($6.95\text{ rad}$)** at $2.437\text{ GHz}$ and **$2.63\,\lambda$ ($16.53\text{ rad}$)** at $5.800\text{ GHz}$!

Indoor RF holography operates **deep inside the near field** ($R \ll R_{\text{ff}}$, even inside $0.62\sqrt{D^3/\lambda}$!), confirming why far-field plane-wave beamforming fails completely and why curved spherical-wave focusing is essential.

### 3.5 Master Worked Comparison Table (`2.437 GHz` vs. `5.800 GHz`)

**Table 3.1: Exact Physical Aperture, Diffraction, Sampling, and Near-Field Metrics for a $1.50\text{ m} \times 1.50\text{ m}$ Scan Plane at $R = 2.00\text{ m}$** *(Exact closed-form calculations; $c = 299\,792\,458\text{ m/s}$, $\theta_{\max} = 20.56^\circ$, $\text{NA} = 0.3511$)*

| Physical Quantity | Formula | $f_1 = 2.437\text{ GHz}$ (Wi-Fi Ch. 6) | $f_2 = 5.800\text{ GHz}$ (5 GHz ISM) | Scaling with $f$ |
|---|---|---:|---:|---|
| **Wavelength $\lambda$** | $c / f$ | **$12.30\text{ cm}$** ($0.1230\text{ m}$) | **$5.17\text{ cm}$** ($0.0517\text{ m}$) | $\propto f^{-1}$ |
| **Free-space wavenumber $k_0$** | $2\pi / \lambda$ | $51.08\text{ rad/m}$ | $121.56\text{ rad/m}$ | $\propto f$ |
| **Rayleigh cross-range res. (1-way sq.)** | $\Delta x = \lambda R / D$ | **$16.40\text{ cm}$** | **$6.89\text{ cm}$** | $\propto f^{-1}$ |
| **$-3\text{ dB}$ cross-range FWHM (1-way)** | $0.886\,\lambda R / D$ | $14.53\text{ cm}$ | $6.11\text{ cm}$ | $\propto f^{-1}$ |
| **Circular-aperture Airy res. (1-way)** | $1.22\,\lambda R / D$ | $20.01\text{ cm}$ | $8.41\text{ cm}$ | $\propto f^{-1}$ |
| **Wide-angle Abbe cross-range res. (1-way)** | $\lambda / (2\,\text{NA})$ | $17.52\text{ cm}$ | $7.36\text{ cm}$ | $\propto f^{-1}$ |
| **Monostatic SAR cross-range res. (2-way)** | $\lambda R / (2D)$ | **$8.20\text{ cm}$** | **$3.45\text{ cm}$** | $\propto f^{-1}$ |
| **Rayleigh depth of focus ($\lambda/4$ OPD)** | $\Delta z = 2\lambda (R/D)^2$ | **$43.74\text{ cm}$** | **$18.38\text{ cm}$** | $\propto f^{-1}$ |
| **Non-paraxial $\lambda/4$ depth of focus** | $\lambda / [4(1 - \cos\theta_{\max})]$ | $48.30\text{ cm}$ | $20.30\text{ cm}$ | $\propto f^{-1}$ |
| **Full $-3\text{ dB}$ axial lobe (1-way CW)** | $7.09\,\lambda (R/D)^2$ | $155.1\text{ cm}$ | $65.2\text{ cm}$ | $\propto f^{-1}$ |
| **First axial null (1-way CW)** | $8\,\lambda (R/D)^2$ | $175.0\text{ cm}$ | $73.5\text{ cm}$ | $\propto f^{-1}$ |
| **Nyquist sampling pitch (1-way full hem.)** | $\Delta p \le \lambda / 2$ | **$6.15\text{ cm}$** | **$2.58\text{ cm}$** | $\propto f^{-1}$ |
| **Min. grid samples on $1.5\text{ m} \times 1.5\text{ m}$ (1-way)** | $(\lceil D/\Delta p\rceil + 1)^2$ | **$26 \times 26 = 676$** | **$60 \times 60 = 3\,600$** | $\propto f^2$ |
| **Nyquist pitch & grid (2-way SAR)** | $\Delta p \le \lambda / 4$ | $3.08\text{ cm}$ ($50^2 = 2\,500$) | $1.29\text{ cm}$ ($118^2 = 13\,924$) | $\propto f^2$ |
| **Radiating near-field boundary $R_{\text{Fresnel}}$** | $0.62\sqrt{D^3 / \lambda}$ | $3.25\text{ m}$ | $5.01\text{ m}$ | $\propto f^{1/2}$ |
| **Fraunhofer far-field boundary $R_{\text{ff}}$** | $2 D^2 / \lambda$ (side / diag.) | **$36.58\text{ m}$** / $73.16\text{ m}$ | **$87.06\text{ m}$** / $174.12\text{ m}$ | $\propto f$ |
| **Range-to-Fraunhofer ratio $R / R_{\text{ff}}$** | $R / (2 D^2 / \lambda)$ | $0.0547$ (deep near field) | $0.0230$ (deep near field) | $\propto f^{-1}$ |
| **Aperture-edge spherical sagitta** | $\sqrt{R^2 + (D/2)^2} - R$ | $13.60\text{ cm}$ ($1.11\,\lambda$) | $13.60\text{ cm}$ ($2.63\,\lambda$) | const / $\propto f$ |
| **Ruze $-1\text{ dB}$ 1-way tracking tol. $\sigma_p$** | $0.480 / k_0$ | $9.39\text{ mm}$ | $3.95\text{ mm}$ | $\propto f^{-1}$ |
| **2D physical DOF over $2\text{ m} \times 2\text{ m}$ scene** | $(D L_{\text{scene}} / (\lambda R))^2$ | **$\approx 149$ pixels** | **$\approx 842$ pixels** | $\propto f^2$ |

Observe the punishing quadratic **frequency-complexity trade-off**: upgrading from $2.437\text{ GHz}$ to $5.800\text{ GHz}$ sharpens both cross-range and axial resolution by $2.38\times$ ($6.89\text{ cm}$ lateral resolution!), yet multiplies the required Nyquist scan-point count by **$5.3\times$** ($676 \to 3\,600$ points) and tightens mechanical position-tracking tolerance by **$2.38\times$** (down to $3.95\text{ mm}$ RMS)!

---

### 3.6 Drywall and Structural Wall Refraction, Attenuation, and Wavefront Aberration

When an interior wall of thickness $d$ and complex relative permittivity $\tilde{\varepsilon}_r = \varepsilon_r' - j\varepsilon_r''$ (refractive index $n \approx \sqrt{\varepsilon_r'}$) sits parallel to the scan plane between the target ($z = z_0$) and the aperture ($z = 0$), every plane-wave component $\mathbf{k}_\perp$ undergoes both **Snell refraction** and **Fabry–Pérot multiple internal reflection** ([01-rf-channel-physics-and-inverse-limits.md](01-rf-channel-physics-and-inverse-limits.md), §4.2).

#### Exact Angular-Spectrum Derivation: Why CW Holography and Wideband Radar Shift in *Opposite* Directions!

For a plane-wave component with transverse wavenumber $k_\perp = k_0 \sin\theta$, the total propagation phase accumulated through an air gap $z_0 - d$ plus a dielectric slab of thickness $d$ is:

$$
\Phi_{\text{tot}}(k_\perp) = -(z_0 - d)\sqrt{k_0^2 - k_\perp^2} - d\sqrt{n^2 k_0^2 - k_\perp^2}
$$

Expanding both radicals in powers of $k_\perp / k_0 = \sin\theta$ reveals a subtle, counter-intuitive optical phenomenon:

$$
\Phi_{\text{tot}}(k_\perp) = -\underbrace{k_0 \bigl[z_0 + (n - 1)\,d\bigr]}_{\text{group-delay term}} + \frac{k_\perp^2}{2 k_0}\,\underbrace{\left[z_0 - d\!\left(1 - \frac{1}{n}\right)\right]}_{\text{wavefront-curvature focal plane}} + \frac{k_\perp^4}{8 k_0^3}\left[z_0 - d\!\left(1 - \frac{1}{n^3}\right)\right] + O\!\left(\frac{k_\perp^6}{k_0^5}\right)
$$

Compare the first two terms carefully:

1. **Wideband Time-of-Flight / Range-Compressed Shift (Away from Aperture):** Because the wave travels slower inside the wall ($v_g \approx c / n < c$), wideband range compression sees an **increased** apparent target range:
   $$
   \Delta z_{\text{delay}} = +(n - 1)\,d > 0
   $$
2. **Single-Frequency CW Holographic Focus Shift (Toward Aperture — The "Coin-in-a-Pool" Effect):** Snell's law bends rays *away* from the surface normal as they exit the denser wall into air, increasing wavefront divergence across the scan plane. Consequently, an uncompensated free-space CW backprojector focuses the target **closer** to the scan plane by:
   $$
   \Delta z_{\text{focus}} = -d\!\left(1 - \frac{1}{n}\right) < 0
   $$
3. **Uncompensated Quadratic Edge Phase Error & Spherical Aberration:** If the free-space reconstructor evaluates at the *true* range $z_0$ without refocusing to $z_0 + \Delta z_{\text{focus}}$, the aperture edge ($\theta_{\max} = 20.56^\circ$) experiences a differential phase error $\Delta\Phi_{\text{edge}} = -k_0 d\bigl[\sqrt{n^2 - \sin^2\theta_{\max}} - \cos\theta_{\max} - (n - 1)\bigr] \approx -\frac{1}{2}k_0 d(1 - 1/n)\sin^2\theta_{\max}$. Even after refocusing to $z_{\text{focus}}$, a quartic spherical aberration $\delta\Phi_{\text{sph}} = -\frac{d(n^2 - 1)}{8 n^3}\,k_0 \sin^4\theta$ remains.

**Table 3.2: Exact ITU-R P.2040-3 Wall Attenuation, Phase Shift, and Holographic Aberration ($\theta_{\max} = 20.56^\circ$)** *(Analytical slab evaluations using ITU-R P.2040-3 Table 3: plasterboard $\varepsilon_r' = 2.73, \sigma = 0.0085\,f_{\text{GHz}}^{0.9395}$; dry concrete $\varepsilon_r' = 5.24, \sigma = 0.0462\,f_{\text{GHz}}^{0.7822}$)*

| Wall Model (Normal Incidence & $\theta_{\max} = 20.56^\circ$) | Freq. | One-Way Slab Loss (Bulk + FP Refl.) | Group-Delay Pull $+\Delta z_{\text{delay}}$ | CW Curvature Push $-\Delta z_{\text{focus}}$ | Normal Phase Shift $\Delta\phi_0$ | Uncomp. Edge Aberr. $|\Delta\Phi_{\text{edge}}|$ | Focusing Impact (Free-Space Solver) |
|---|---:|---:|---:|---:|---:|---:|---|
| **Single $12.7\text{ mm}$ gypsum board** ($n = 1.652$) | $2.437\text{ GHz}$ | $1.08\text{ dB}$ | $+0.83\text{ cm}$ | $-0.50\text{ cm}$ | $0.42\text{ rad}$ | $0.017\text{ rad}$ ($1.0^\circ$) | Negligible defocus; minor phase offset |
| **Single $12.7\text{ mm}$ gypsum board** ($n = 1.652$) | $5.800\text{ GHz}$ | $0.91\text{ dB}$ | $+0.83\text{ cm}$ | $-0.50\text{ cm}$ | $1.01\text{ rad}$ | $0.040\text{ rad}$ ($2.3^\circ$) | Negligible defocus (Fabry–Pérot dip) |
| **Double $25.4\text{ mm}$ gypsum** (2 sheets; hollow stud wall $\approx 2\text{--}3.5\text{ dB}$ w/ cavity) | $2.437\text{ GHz}$ | $1.26\text{ dB}$ (slab) / $\sim 2\text{--}3.2\text{ dB}$ (real) | $+1.66\text{ cm}$ | $-1.00\text{ cm}$ | $0.85\text{ rad}$ | $0.034\text{ rad}$ ($1.9^\circ$) | Homogeneous gypsum nearly transparent; **studs dominate distortion** |
| **Double $25.4\text{ mm}$ gypsum** | $5.800\text{ GHz}$ | $2.03\text{ dB}$ (slab) / $\sim 3\text{--}4\text{ dB}$ (real) | $+1.66\text{ cm}$ | $-1.00\text{ cm}$ | $2.01\text{ rad}$ | $0.080\text{ rad}$ ($4.6^\circ$) | Small curvature shift; **stud/cavity diffraction dominates** |
| **Plain $200\text{ mm}$ concrete** ($n = 2.289$, dry ITU-R) | $2.437\text{ GHz}$ | $15.85\text{ dB}$ ($29\text{ dB}$ NIST wet) | $+25.78\text{ cm}$ | $-11.26\text{ cm}$ | $13.17\text{ rad}$ | $0.374\text{ rad}$ ($21.4^\circ$) | Clear depth bias + severe SNR loss ($32\text{--}58\text{ dB}$ 2-way) |
| **Plain $200\text{ mm}$ concrete** ($n = 2.289$, dry ITU-R) | $5.800\text{ GHz}$ | $27.91\text{ dB}$ ($48+\text{ dB}$ NIST wet) | $+25.78\text{ cm}$ | $-11.26\text{ cm}$ | $31.34\text{ rad}$ | **$0.889\text{ rad}$ ($51.0^\circ$)** | **Severe defocus + wall-loss blackout** ($56\text{--}96+\text{ dB}$ 2-way) |

#### Exact $k$-Space Wall Compensation and the Real-World Stud-Grating Trap

For a **homogeneous** planar wall of known thickness $d$ and permittivity $\tilde{\varepsilon}_{r,\text{wall}}$ located between $z = z_1$ and $z = z_1 + d$ (with target at $z_0 = z_1 + d + z_2$), ASM compensates Snell refraction **exactly** at zero extra asymptotic cost by replacing the free-space propagator with the three-layer $k$-space transfer function (Ahmad, Amin, & Kassam, 2005; Amin, 2011):

$$
G_{\text{ASM,wall}}(k_x, k_y; z_0) = \exp\!\bigl(+j k_{z,0} z_1\bigr) \cdot \exp\!\bigl(+j \operatorname{Re}\{k_{z,\text{wall}}\}\, d\bigr) \cdot \exp\!\bigl(+j k_{z,0} z_2\bigr), \qquad k_{z,\text{wall}} = \sqrt{\tilde{\varepsilon}_{r,\text{wall}} k_0^2 - k_x^2 - k_y^2}
$$

*(Only the phase $\operatorname{Re}\{k_{z,\text{wall}}\} d$ is inverted—never the conductive attenuation $e^{+\operatorname{Im}\{-k_{z,\text{wall}}\} d}$—so noise is not amplified.)*

Notice, however, the critical warning in Table 3.2: **real interior drywall is not a homogeneous dielectric sheet**. Standard North American framed partitions place vertical wood ($38 \times 89\text{ mm}$) or **galvanized steel C-studs** every $40.6\text{ cm}$ ($16\text{ in}$ on center), flanked by an $89\text{ mm}$ air cavity, electrical Romex/conduit, and drywall screws. At $2.437\text{ GHz}$ ($40.6\text{ cm} = 3.30\,\lambda$) and $5.800\text{ GHz}$ ($40.6\text{ cm} = 7.86\,\lambda$), periodic metallic studs act as a **diffraction grating and spatially inhomogeneous phase screen** spanning the $1.5\text{ m}$ aperture (3–4 studs across the scan plane!), splitting transmitted wavefronts into discrete diffraction orders ($\sin\theta_m = m\lambda / 0.406\text{ m}$) that create uncorrectable spatial ghosting unless the exact wall internal structure is modeled or measured beforehand.

---

## 4. Passive Bistatic Wi-Fi Radar (PWR) and Micro-Doppler Physics

While Wi-Fi holography (Sections 1–3) exploits **spatial aperture scanning** of a *stationary* scene, **Passive Bistatic Wi-Fi Radar (PWR)** exploits **coherent time–delay–Doppler integration** of ambient Wi-Fi transmissions (illuminators of opportunity) to detect and track *moving* scatterers using stationary antennas (Colone et al., 2012; Falcone et al., 2012; Chetty, Smith, & Woodbridge, 2012).

### 4.1 Passive Bistatic Architecture and the DSI Dynamic-Range Cliff

A canonical PWR receiver consists of **two phase-coherent, shared-LO receive channels** (e.g., dual-channel coherent SDR such as USRP B210/X310, BladeRF 2.0, or KrakenSDR—*note explicitly that a single-channel HackRF Pro cannot perform simultaneous dual-channel coherent PWR without an external phase-locked second receiver*):

- **Reference channel $s_{\text{ref}}(t)$:** Captures the clean direct-path waveform from the ambient Wi-Fi AP (often using a directional antenna aimed at the AP, or via full 802.11 PHY demodulation and clean baseband re-modulation to strip noise and multipath from the reference).
- **Surveillance channel $s_{\text{surv}}(t)$:** Points toward the monitored area and receives the superposition of direct-signal leakage (Direct-Signal Interference, **DSI**), zero-Doppler static room clutter (walls, furniture), weak Doppler-shifted target echoes, and thermal noise:
  $$
  s_{\text{surv}}(t) = \underbrace{a_0\, s_{\text{ref}}(t - \tau_0)}_{\text{DSI}} + \underbrace{\sum_{c=1}^{N_c} a_c\, s_{\text{ref}}(t - \tau_c)}_{\text{static wall clutter}} + \underbrace{\sum_{q=1}^{N_t} \alpha_q\, s_{\text{ref}}(t - \tau_q)\, e^{+j 2\pi f_{D,q} t}}_{\text{moving target echoes}} + n_{\text{surv}}(t)
  $$

From the exact bistatic radar equation and Dynamic-to-Static Ratio (DSR) derived in [07-electromagnetism-scattering-and-noise-physics.md](07-electromagnetism-scattering-and-noise-physics.md) (§4.1–4.2), for isotropic gains the target-to-DSI power ratio is:

$$
\text{DSR} = \frac{P_r^{\text{scat}}}{P_r^{\text{DSI}}} = \frac{\sigma_b \, R_{\text{dir}}^2}{4\pi \, R_T^2 R_R^2} \cdot \frac{1}{L_{\text{wall,extra}}}
$$

**Table 4.1: Exact PWR Direct-Signal-to-Echo Ratio for a $\sigma_b = 0.5\text{ m}^2$ ($-3\text{ dBsm}$) Target** *(Analytical evaluation of bistatic DSR)*

| Geometry Scenario | Direct Path $R_{\text{dir}}$ | Target Ranges $R_T, R_R$ | Extra Through-Wall Loss | DSR ($P_{\text{echo}}/P_{\text{DSI}}$) | Required DSI Cancellation |
|---|---:|---:|---:|---:|---|
| In-room bistatic (open LOS) | $4.0\text{ m}$ | $3.0\text{ m}, 3.0\text{ m}$ | $0\text{ dB}$ | **$-21.0\text{ dB}$** | Moderate ($\ge 35\text{ dB}$) |
| Through interior drywall (near AP) | $1.0\text{ m}$ | $4.0\text{ m}, 4.0\text{ m}$ | $4.0\text{ dB}$ (2-way) | **$-42.1\text{ dB}$** | Strong ($\ge 55\text{ dB}$) |
| Near-AP quasi-monostatic | $0.5\text{ m}$ | $5.0\text{ m}, 5.0\text{ m}$ | $0\text{ dB}$ | **$-48.0\text{ dB}$** | Heavy ($\ge 60\text{ dB}$) |
| Corridor / outdoor standoff | $1.0\text{ m}$ | $15.0\text{ m}, 15.0\text{ m}$ | $0\text{ dB}$ | **$-61.0\text{ dB}$** | Severe ($\ge 75\text{ dB}$; exceeds 8-bit ADC!) |
| Through masonry wall ($12\text{ dB}$ 1-way) | $0.5\text{ m}$ | $5.0\text{ m}, 5.0\text{ m}$ | $24.0\text{ dB}$ (2-way) | **$-72.0\text{ dB}$** | Extreme ($\ge 85\text{ dB}$; needs directional null + 12–14-bit ADC) |

As proved in [07-electromagnetism-scattering-and-noise-physics.md](07-electromagnetism-scattering-and-noise-physics.md) (§4.2), an 8-bit SDR has only $\sim 32\text{--}38\text{ dB}$ instantaneous OFDM dynamic range before processing gain; thus through-wall or standoff PWR demands both **physical spatial isolation** (directional antennas / wall shielding between AP and surveillance RX) and **digital adaptive clutter cancellation** (Section 4.3).

### 4.2 The Cross-Ambiguity Function (CAF) and Wi-Fi Ambiguity Pathologies

The optimal coherent matched filter in delay–Doppler space over a Coherent Processing Interval (CPI) of duration $T_{\text{int}}$ is the **Cross-Ambiguity Function (CAF)** (Woodward, 1953; Colone et al., 2012):

$$
\chi(\tau, f_D) = \int_{0}^{T_{\text{int}}} s_{\text{surv}}(t) \, s_{\text{ref}}^*(t - \tau) \, e^{-j 2\pi f_D t} \, dt
$$

In discrete time at complex sample rate $f_s$ ($N = f_s T_{\text{int}}$ samples, e.g., $N = 10^7$ at $f_s = 20\text{ Msps}, T_{\text{int}} = 0.5\text{ s}$), direct evaluation is prohibitive; instead, **batch-FFT CAF evaluation** partitions the CPI into $N_b$ short blocks of length $N_s$ (with $T_{\text{block}} = N_s / f_s \ll 1 / f_{D,\max}$), computes fast-time range correlation via radix-2 FFT on each block, and takes a slow-time Doppler FFT across the $N_b$ blocks:

$$
\chi[\ell, p] = \sum_{b=0}^{N_b - 1} \left(\frac{1}{N_{\text{fft}}} \sum_{m=0}^{N_{\text{fft}}-1} \tilde{S}_{\text{surv}}^{(b)}[m]\,\bigl(\tilde{S}_{\text{ref}}^{(b)}[m]\bigr)^* e^{+j \frac{2\pi m \ell}{N_{\text{fft}}}}\right) w_{\text{dop}}[b] \, e^{-j \frac{2\pi b p}{N_b}}
$$

#### Fundamental CAF Resolution and Processing Gain

- **Bistatic excess-range resolution:** $\Delta R_b = c / B$ (`14.99 m` at $20\text{ MHz}$, `7.49 m` at $40\text{ MHz}$, `3.75 m` at $80\text{ MHz}$, `1.87 m` at $160\text{ MHz}$)—meaning a $20\text{ MHz}$ indoor Wi-Fi PWR collapses an entire room into **one single delay bin** and separates targets almost entirely by **Doppler** (and spatial AoA if multiple antennas exist).
- **Doppler resolution:** $\Delta f_D = 1 / T_{\text{int}}$ (e.g., $T_{\text{int}} = 0.5\text{ s} \implies \Delta f_D = 2.0\text{ Hz}$, corresponding to monostatic velocity resolution $\Delta v = \lambda \Delta f_D / 2 = 12.3\text{ cm/s}$ at $2.437\text{ GHz}$ and $5.17\text{ cm/s}$ at $5.800\text{ GHz}$).
- **Coherent integration gain:** For Wi-Fi duty cycle $\eta_{\text{tx}} \in (0, 1]$ (fraction of time the AP is actively transmitting frames):
  $$
  G_{\text{coh}} = 10\log_{10}\!\left(\eta_{\text{tx}} \, B \, T_{\text{int}}\right)
  $$
  Over $T_{\text{int}} = 0.5\text{ s}$ at $B = 20\text{ MHz}$, $G_{\text{coh}} = 50.0\text{ dB}$ at $1\%$ duty cycle, $60.0\text{ dB}$ at $10\%$ duty cycle, and $70.0\text{ dB}$ at $100\%$ saturated traffic ($+6.0\text{ dB}$ higher at $80\text{ MHz}$).

#### Three Wi-Fi-Specific CAF Pathologies (Colone et al., 2012)

Unlike randomized radar noise waveforms, IEEE 802.11 OFDM frames contain rigid deterministic structures that inject severe **ambiguity sidelobes and ghost targets**:

1. **OFDM Cyclic Prefix & Symbol-Periodicity Range Ghosts:** Repeating the last $T_{\text{CP}} = 0.8\,\mu\text{s}$ of each $3.2\,\mu\text{s}$ IFFT block ($T_{\text{sym}} = 4.0\,\mu\text{s}$ in 802.11a/n/ac; $12.8\,\mu\text{s}$ core in 802.11ax) produces deterministic autocorrelation peaks at $\tau = 3.2\,\mu\text{s}$ ($959\text{ m}$ bistatic) and every multiple of $4.0\,\mu\text{s}$ ($1\,199\text{ m}$), plus sharp sidelobes from the 4–8 fixed **pilot subcarriers** (repeating across time) and the identical L-STF/L-LTF preamble tones. **Mitigation:** Mismatched filtering (replacing $s_{\text{ref}}$ with a pilot-excised, CP-blanked, or spectrally whitened reference $s_{\text{ref}}^{\text{mis}}$) reduces sidelobe plateaus by $15\text{--}25\text{ dB}$ at $< 1\text{ dB}$ SNR loss (Colone et al., 2012).
2. **Beacon-Only Doppler Aliasing Trap:** An idle Wi-Fi AP emits management beacons every $100\text{ TU} = 102.4\text{ ms}$, corresponding to an effective pulse repetition frequency of $\text{PRF}_{\text{beacon}} = 9.766\text{ Hz}$ and a **Nyquist unambiguous Doppler ceiling of only $\pm 4.883\text{ Hz}$**! That corresponds to an unambiguous monostatic radial speed of merely **$0.300\text{ m/s}$ at $2.437\text{ GHz}$** and **$0.126\text{ m/s}$ at $5.800\text{ GHz}$**—meaning a normal person walking at $1.2\text{ m/s}$ ($f_D = 19.5\text{ Hz}$ at $2.437\text{ GHz}$, $46.4\text{ Hz}$ at $5.800\text{ GHz}$) aliases $4\times$ to $10\times$ across the Doppler spectrum! Unaliased indoor micro-Doppler physically requires sustained frame rates $\ge 150\text{--}250\text{ Hz}$ (active streaming traffic or controlled lab packet injection).
3. **Intermittent Burst-Window Doppler Sidelobes:** Non-uniform random inter-packet arrival intervals multiply the true Doppler spectrum by an irregular temporal sampling mask, raising Doppler sidelobes across all velocity bins unless frames are processed with coherent batch-matched or Lomb–Scargle/sparse-spectral normalization.

### 4.3 Direct-Signal Interference (DSI) Suppression: ECA and CLEAN

Because the CAF sidelobes of an uncancelled DSI signal ($-20\text{ to }-40\text{ dB}$ down from the main peak) still tower $10\text{--}40\text{ dB}$ above weak moving echoes, **pre-CAF clutter cancellation is mandatory**.

#### Extensive Cancellation Algorithm (ECA, ECA-B, ECA-S; Colone et al., 2009)

ECA models the DSI plus zero-Doppler (and optionally near-zero-Doppler) static multipath clutter as a linear combination of $K$ delayed (and Doppler-shifted) replicas of the reference signal collected into the $N \times K$ clutter basis matrix $\mathbf{X}$:

$$
\mathbf{X} = \bigl[\,\mathbf{s}_{\text{ref}}^{(0)},\; \mathbf{s}_{\text{ref}}^{(1)},\; \dots,\; \mathbf{s}_{\text{ref}}^{(K-1)}\,\bigr] \in \mathbb{C}^{N \times K}, \qquad \bigl[\mathbf{s}_{\text{ref}}^{(k)}\bigr]_n = s_{\text{ref}}[n - k]
$$

For indoor rooms with static multipath extending to excess delay $\tau_{\max} \approx 300\text{ ns}$ ($90\text{ m}$ bistatic excess path), the required tap count is remarkably compact: $K = \lceil f_s \tau_{\max} \rceil = 6\text{--}8$ taps at $20\text{ Msps}$ (or $24\text{--}32$ taps at $80\text{ Msps}$). Solving the exact least-squares problem $\min_{\boldsymbol{\alpha}} \|\mathbf{s}_{\text{surv}} - \mathbf{X}\boldsymbol{\alpha}\|_2^2$ projects $\mathbf{s}_{\text{surv}}$ onto the orthogonal complement of the clutter subspace:

$$
\hat{\boldsymbol{\alpha}} = \left(\mathbf{X}^H \mathbf{X} + \epsilon \mathbf{I}_K\right)^{-1} \mathbf{X}^H \mathbf{s}_{\text{surv}}, \qquad \mathbf{s}_{\text{ECA}} = \mathbf{s}_{\text{surv}} - \mathbf{X}\hat{\boldsymbol{\alpha}} = \left(\mathbf{I}_N - \mathbf{X}(\mathbf{X}^H \mathbf{X} + \epsilon\mathbf{I}_K)^{-1}\mathbf{X}^H\right)\mathbf{s}_{\text{surv}}
$$

- **Batch ECA (ECA-B) & Sliding ECA (ECA-S):** Computing $\hat{\boldsymbol{\alpha}}$ independently over shorter sub-batches of duration $T_B \ll T_{\text{int}}$ (e.g., $T_B = 50\text{ ms}$) adapts to slow thermal gain/phase drift and widens the zero-Doppler clutter notch to $\Delta f_{\text{notch}} \approx 1 / T_B$. **Critical trade-off:** Widening the notch to $20\text{ Hz}$ ($T_B = 50\text{ ms}$) rejects vibrating fans or slow room drift, but simultaneously **cancels slow targets ($v < 0.5\text{ m/s}$) and all sub-Hz motion**! ECA-S overlaps consecutive estimation windows to preserve smooth phase continuity across batches.
- **Exact Pure-Rust Computational Fit:** Because $\mathbf{R}_{XX} = \mathbf{X}^H \mathbf{X} + \epsilon\mathbf{I}_K$ is a tiny $K \times K$ ($6 \le K \le 32$) Hermitian positive-definite matrix (and near-Toeplitz!), it solves in microseconds using the exact zero-dependency Hermitian/Cholesky algebra already verified in [rti.rs](../../crates/seefi-core/src/rti.rs) and [localize.rs](../../crates/seefi-core/src/localize.rs).

#### Iterative CLEAN Subtraction (Högbom, 1974; Kulpa, 2008)

Even after ECA removes zero-Doppler clutter, a single bright moving target (e.g., a scatterer at $R = 1.5\text{ m}$) casts range–Doppler CAF sidelobes that mask fainter distant targets. **CLEAN** iterates directly in the surveillance time domain (or CAF domain):

1. Locate the dominant peak $(\hat{\tau}_q, \hat{f}_{D,q}) = \arg\max_{\tau, f_D} |\chi^{(q)}(\tau, f_D)|$ above the CFAR threshold.
2. Estimate its complex amplitude $\hat{\alpha}_q = \chi^{(q)}(\hat{\tau}_q, \hat{f}_{D,q}) / \|\mathbf{s}_{\text{ref}}\|_2^2$.
3. Subtract a damped replica $\mathbf{s}_{\text{surv}}^{(q+1)}[n] = \mathbf{s}_{\text{surv}}^{(q)}[n] - \gamma_{\text{clean}} \hat{\alpha}_q \, s_{\text{ref}}[n - \hat{\ell}_q] e^{+j 2\pi \hat{f}_{D,q} n / f_s}$ (typically loop gain $\gamma_{\text{clean}} \in [0.5, 1.0]$), recompute the residual CAF, and repeat until the residual falls below the noise floor.

---

### 4.4 Micro-Doppler Time–Frequency Physics (Chen et al., *IEEE TAES* 2006)

When a macroscopic target undergoes internal vibration, rotation, or articulated limb motion superimposed on bulk translation, each sub-scatterer $m$ traces a distinct time-varying bistatic path length $d_m(t) = \|\mathbf{r}_m(t) - \mathbf{p}_{\text{TX}}\|_2 + \|\mathbf{r}_m(t) - \mathbf{p}_{\text{RX}}\|_2$. Differentiating the received phase $\Phi_m(t) = -\frac{2\pi}{\lambda} d_m(t)$ gives the exact **instantaneous bistatic micro-Doppler frequency** (matching [01-rf-channel-physics-and-inverse-limits.md](01-rf-channel-physics-and-inverse-limits.md), §2.5, and [fresnel.rs](../../crates/seefi-core/src/fresnel.rs)):

$$
f_{D,m}(t) = -\frac{1}{\lambda}\frac{d d_m(t)}{dt} = -\frac{2}{\lambda}\bigl(\mathbf{v}_m(t)\cdot\hat{\mathbf{b}}_m\bigr)\cos\!\left(\frac{\beta_m}{2}\right)
$$

where $\beta_m = \angle(\mathbf{p}_{\text{TX}}, \mathbf{r}_m, \mathbf{p}_{\text{RX}})$ is the bistatic angle and $\hat{\mathbf{b}}_m$ is the unit bisector normal to the local Fresnel ellipsoid. Notice the exact continuity with [fresnel.rs](../../crates/seefi-core/src/fresnel.rs): `grad_norm = ||u1 + u2|| / 2` equals $\cos(\beta_m / 2)$ identically, vanishing strictly on the TX–RX baseline ($\beta_m = \pi$).

#### Case A: Sinusoidal Micro-Motion (Chest Respiration Physics & Strict Privacy Exclusion)

Consider a periodic surface vibration with radial amplitude $A_r$ and frequency $f_r$ (e.g., quiet chest respiration: $f_r \in [0.20, 0.40]\text{ Hz}$, i.e., $12\text{--}24\text{ breaths/min}$, with chest wall excursion $A_r \in [2, 5]\text{ mm}$). The bistatic path oscillates as $\Delta d(t) = 2 A_r \cos(\beta/2)\sin(2\pi f_r t)$, creating pure sinusoidal phase modulation:

$$
s_{\text{vib}}(t) = A_0 \, \exp\!\bigl(-j \beta_{\text{mod}} \sin(2\pi f_r t)\bigr), \qquad \beta_{\text{mod}} \equiv \frac{4\pi A_r}{\lambda}\cos\!\left(\frac{\beta}{2}\right)
$$

Expanding via the **Jacobi–Anger identity** reveals an infinite discrete comb of harmonic sidebands at $\pm n f_r$ weighted by Bessel functions of the first kind $J_n(\beta_{\text{mod}})$:

$$
s_{\text{vib}}(t) = A_0 \sum_{n=-\infty}^{\infty} (-1)^n J_n(\beta_{\text{mod}}) \, e^{+j 2\pi n f_r t}
$$

**Table 4.2: Exact Jacobi–Anger Micro-Doppler Bessel Sidebands for Millimeter-Scale Periodic Motion ($\beta = 0$, Backscatter Limit)** *(Analytical power-series evaluation of $J_n(\beta_{\text{mod}})$)*

| Carrier Frequency | Peak Displacement $A_r$ | Mod. Index $\beta_{\text{mod}} = 4\pi A_r / \lambda$ | Carrier $J_0(\beta_{\text{mod}})$ | 1st Harmonic $J_1(\beta_{\text{mod}})$ | 2nd Harmonic $J_2(\beta_{\text{mod}})$ | $J_1 / J_0$ (dB) | $J_2 / J_1$ (dB) | Spectral Regime |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| **$2.437\text{ GHz}$** | $3.0\text{ mm}$ | $0.306\text{ rad}$ | $0.9767$ | $0.1514$ | $0.0116$ | $-16.2\text{ dB}$ | $-22.3\text{ dB}$ | Narrowband FM (linear fundamental) |
| **$2.437\text{ GHz}$** | $5.0\text{ mm}$ | $0.511\text{ rad}$ | $0.9358$ | $0.2471$ | $0.0319$ | $-11.6\text{ dB}$ | $-17.8\text{ dB}$ | Weak 2nd harmonic emerging |
| **$5.800\text{ GHz}$** | $3.0\text{ mm}$ | $0.729\text{ rad}$ | $0.8714$ | $0.3410$ | $0.0636$ | $-8.1\text{ dB}$ | $-14.6\text{ dB}$ | Moderate FM sidebands |
| **$5.800\text{ GHz}$** | $5.0\text{ mm}$ | **$1.216\text{ rad}$** | $0.6633$ | $0.5022$ | $0.1630$ | **$-2.4\text{ dB}$** | **$-9.8\text{ dB}$** | **Nonlinear Bessel harmonics ($2 f_r, 3 f_r$ strong!)** |

Look closely at the bottom row: at $5.800\text{ GHz}$, a mere $5\text{ mm}$ oscillation already drives $\beta_{\text{mod}} = 1.22\text{ rad}$, pushing the first sideband within $2.4\text{ dB}$ of the carrier and creating a strong second harmonic ($-9.8\text{ dB}$ below the fundamental) that naive peak-frequency estimators frequently misclassify as doubled breathing rate! Moreover, detecting $f_r \in [0.2, 0.4]\text{ Hz}$ requires a coherent observation window $T_{\text{int}} \gtrsim 10\text{--}20\text{ s}$ ($\Delta f_D \le 0.05\text{--}0.10\text{ Hz}$) and stationary target posture (any bulk limb sway swamps $J_1$ immediately).

> **Strict SeeFi Privacy & Scope Boundary:** Table 4.2 is derived exclusively to demonstrate *why* centimeter-wavelength RF links possess physical sub-millimeter phase sensitivity and to reinforce why SeeFi's experimental protocols **explicitly prohibit vital-sign sensing, physiological inference, and non-consensual human monitoring** ([04-statistical-detection-and-evaluation.md](04-statistical-detection-and-evaluation.md)). Controlled lab tests of micro-Doppler physics in SeeFi must use **calibrated non-human mechanical fixtures** (e.g., a stepper-driven linear carriage or rotating aluminum reflector blade with analytically known $v(t)$).

#### Case B: Articulated Walking Gait — Torso Spine and Pendulum Limb Sidebands

Under the Chen–Boulic–Thalmann articulated scattering model (Chen, 2019), a walking scatterer is a coherent superposition of a high-RCS torso ($v_{\text{torso}}(t) \approx v_0 + \delta v \cos(4\pi f_{\text{step}} t)$) plus counter-oscillating lower-RCS limbs (arms, thighs, lower legs, feet) swinging forward at peak velocities $v_{\text{limb}} \approx 2.2\text{--}2.8\,v_0$ and dropping to $0\text{ m/s}$ during stance phase:

- **Representative monostatic Doppler scales ($v_0 = 1.2\text{ m/s}$, $v_{\text{limb,peak}} = 3.0\text{ m/s}$, gait step cadence $f_{\text{step}} \approx 1.8\text{ Hz}$):**
  - At **$2.437\text{ GHz}$:** Torso center spine $f_{D,\text{torso}} = \frac{2 v_0}{\lambda_1} = \mathbf{19.51\text{ Hz}}$, surrounded by braided limb-swing flashes reaching **$f_{D,\text{limb}} = 48.77\text{ Hz}$** (bandwidth $\sim 50\text{ Hz}$).
  - At **$5.800\text{ GHz}$:** Torso center spine $f_{D,\text{torso}} = \frac{2 v_0}{\lambda_2} = \mathbf{46.43\text{ Hz}}$, surrounded by limb flashes reaching **$f_{D,\text{limb}} = 116.08\text{ Hz}$** (bandwidth $\sim 120\text{ Hz}$).
- **STFT Time–Frequency Trade-Off:** By the Heisenberg–Gabor uncertainty principle ([06-mathematics-time-frequency-and-inverse-theory.md](06-mathematics-time-frequency-and-inverse-theory.md), §1.1), resolving the $1.8\text{ Hz}$ gait-cycle temporal modulation ($T_{\text{step}} \approx 0.56\text{ s}$) while keeping torso and limb bands crisp requires a Hann STFT window of $T_w \approx 0.15\text{--}0.25\text{ s}$ ($\Delta f \approx 6\text{--}10\text{ Hz}$), overlapped by $\ge 75\%$ to satisfy the Balian–Low oversampling condition.

---

## 5. The Honest RF Imaging Taxonomy: Maxwell Physics vs. Camera-Supervised Neural Translation

Public discourse routinely lumps every paper containing "Wi-Fi" and "through-wall" into a single bucket—blurring the chasm between **aperture-and-bandwidth-backed Maxwell inversion** and **rank-starved neural memorization**. Table 5.1 classifies six major RF sensing paradigms strictly by their physical aperture, coherent bandwidth, effective spatial degrees of freedom, and honest failure modes.

### 5.1 Rigorous Six-Modality PhD Comparison Matrix

**Table 5.1: Honest Physical Comparison of Indoor RF Sensing & Imaging Modalities** *(All resolution metrics evaluated at canonical range $R = 2.0\text{ m}$; published system specs attributed to cited works)*

| Sensing Modality & Canonical Reference | Forward Physics & Primary Observable | Coherent Bandwidth $B$ & Range Res. $\Delta R$ | Physical / Synthetic Aperture $D$ & Cross-Range Res. $\Delta x$ (@ $R=2\text{ m}$) | Effective Physical Spatial Rank ($N_{\text{DOF}}$) | Cross-Room & Layout Generalization | Primary Failure & Hallucination Modes | Honest Maxwell-Supported Output |
|---|---|---|---|---|---|---|---|
| **1. Single-Link Wi-Fi CSI**<br>*(ESP32 / AX210; SeeFi Issue #1)* | Narrowband complex CFR $\hat{H}(t, f_m)$ on 1–3 Rx antennas; Fresnel phase & amplitude fading | $20\text{--}80\text{ MHz}$<br>$\Delta R = 7.50\text{--}1.87\text{ m}$ (entire room = 1 bin) | $D \le 0.1\text{ m}$ (1–3 antennas)<br>**None** ($\Delta x > 2\text{ m}$) | $O(1\text{--}20)$ correlated channel modes | **Poor** for spatial tasks; **Good** for calibrated motion change *with frozen per-session baselines* | **Empty-vs.-still non-identifiability**; drywall spillover; Foldy–Lax collapse if one chair moves; AGC/CFO drift | **Tri-state change verdict** (`change`, `no change`, `unavailable`) + coarse Doppler energy |
| **2. Multi-Node Radio Tomographic Imaging (RTI)**<br>*(Wilson & Patwari, IEEE TMC 2010; SeeFi Mode 3)* | Link-wise RSS/fade perturbation $\Delta\mathbf{y} = \mathbf{W}\mathbf{x} + \mathbf{n}$ over $M = N(N-1)/2$ perimeter links | Narrowband (power-only, phase discarded)<br>Spatial grid set by link density | Perimeter ring $D_{\text{ring}} \approx 5\text{--}6\text{ m}$ ($N=12$ nodes)<br>$\Delta x \approx 0.3\text{--}0.8\text{ m}$ (Fresnel width $b_1$) | $O(M_{\text{indep}}) \approx 20\text{--}66$ link constraints | **High** (geometry-driven Tikhonov-MAP; recalibrates via static room baseline) | Multi-target shadowing ambiguity; multipath fade-level bias; **blind to stationary objects present during baseline** | **2D/3D RF attenuation perturbation blob** (`dB/m`) + posterior variance uncertainty rings |
| **3. 802.11mc FTM + Coherent MUSIC AoA**<br>*(SeeFi Mode 4 `localize.rs`)* | Active two-way ToF ranging ($4+$ anchors) + phase-coherent UCA/ULA subspace bearing | $20\text{--}160\text{ MHz}$ FTM ToF ($\sigma_r \approx 0.3\text{--}1.5\text{ m}$); narrowband phase AoA | UCA $D \sim 0.1\text{--}0.2\text{ m}$ ($4\text{--}8$ elements)<br>Bearing $\sim 1^\circ\text{--}10^\circ$ (high SNR, $K < N_{\text{ant}}$) | Exact $3\text{D}$ coords of $K_{\text{em}} < N_{\text{ant}}$ **active** emitters | **High** (purely geometric; needs known anchor coordinates) | **Active emitters only** (blind to passive bodies/walls!); coherent-multipath MUSIC rank collapse; vertical GDOP | **3D emitter coordinates** + exact $95\%$ Fisher confidence ellipsoids & polar AoA rose |
| **4. Wi-Fi Holography / Synthetic Aperture Radar (SAR)**<br>*(Holl & Reinhard, PRL 2017; SeeFi Mode 6)* | Coherent two-antenna cross-correlation $H(\mathbf{p}_k) = \langle E_{\text{scan}} E_{\text{ref}}^* \rangle$ + Helmholtz backpropagation | CW / $20\text{--}80\text{ MHz}$<br>Depth via wavefront curvature: $\Delta z_{\text{Ray}} = 43.7\text{ cm}$ ($2.4\text{ GHz}$) / $18.4\text{ cm}$ ($5.8\text{ GHz}$) | Synthetic $1.5 \times 1.5\text{ m}$ plane<br>$\Delta x = \mathbf{16.4\text{ cm}}$ ($2.4\text{ GHz}$) / **$\mathbf{6.9\text{ cm}}$** ($5.8\text{ GHz}$) (half for 2-way SAR) | **$N_{\text{DOF}} \approx 149$** ($2.4\text{ GHz}$) to **$842$** ($5.8\text{ GHz}$) physical pixels | **High** (Maxwell wave inversion; zero neural room training!) | **Requires static scene** during slow scan; millimeter tracking tolerance ($\sigma_p < 4\text{ mm}$ @ $5.8\text{ GHz}$); metal-stud diffraction; coax-flex phase drift | **Coherent RF reflectivity map** $|\hat{U}(\mathbf{r})|^2$ of static high-contrast shapes & emitters |
| **5. UWB FMCW Phased-Array Radar**<br>*(MIT RF-Pose, Zhao et al., CVPR 2018; Adib et al., NSDI 2015)* | Active custom UWB FMCW sweep ($5.46\text{--}7.24\text{ GHz}$) on synchronized 2D T-shaped phased array + neural skeleton decoder | **$B = 1.78\text{ GHz}$**<br>$\Delta R = c/(2B) = \mathbf{8.4\text{ cm}}$ ($\sim 10\text{ cm}$ windowed) | Hardware T-array $D \approx 0.8\text{--}1.0\text{ m}$ ($16\text{--}20$ elements)<br>$\Delta x \approx 10\text{--}15\text{ cm}$ (2-way) | **$O(10^3\text{--}10^4)$** real-time 3D range-azimuth-elevation voxels | **High** for coarse 3D RF blobs across unseen rooms; moderate degradation for occluded limb angles | **Requires custom non-Wi-Fi UWB hardware**; specular body reflection misses off-normal limbs (neural decoder infills missing joints); opaque to reinforced concrete | Real-time coarse **3D RF reflection heatmaps** + prior-regularized 2D/3D skeletal estimates |
| **6. Camera-Supervised Neural Translation from Commodity CSI**<br>*(CMU DensePose-from-WiFi, Geng et al., arXiv 2023)* | Commodity $3\times 3$ Wi-Fi CSI fed to deep ConvNet/ResNet/Mask-R-CNN trained against synchronized RGB camera DensePose labels | $20\text{--}40\text{ MHz}$ (30 subcarriers)<br>$\Delta R = 7.50\text{--}3.75\text{ m}$ | $D \approx 0.1\text{--}0.2\text{ m}$ (3 router antennas)<br>**Zero physical cross-range resolution** | **$O(3\text{--}20)$** physical degrees of freedom vs. **$O(10^4)$** UV mesh outputs | **Collapses catastrophically** in unseen rooms, moved furniture, or new TX/RX placements | **Prior-dominated hallucination:** memorizes room-specific Foldy–Lax multipath fingerprints; invents photorealistic human UV surfaces even from noise or shifted clutter | **Room-memorized statistical classifier**, *not* electromagnetic imaging |

### 5.2 Information-Theoretic Diagnosis: Physical Rank vs. Neural Hallucination

The Landau–Pollak / Shannon space-bandwidth theorem explains Table 5.1 in a single inequality. An electromagnetic wavefield observed across a spatial aperture of area $A_{\text{ap}} = D_x D_y$ viewing a scene of area $A_{\text{scene}} = L_x L_y$ at range $R$ over coherent bandwidth $B$ conveys at most:

$$
N_{\text{DOF}}^{\text{phys}} \lesssim \underbrace{\frac{A_{\text{ap}}\,A_{\text{scene}}}{(\lambda R)^2}}_{\text{spatial aperture DOF}} \times \underbrace{\max\!\left(1,\; \frac{2 B \, \Delta z_{\text{scene}}}{c}\right)}_{\text{bandwidth range DOF}}
$$

independent physical degrees of freedom (Colton & Kress, 2013; [06-mathematics-time-frequency-and-inverse-theory.md](06-mathematics-time-frequency-and-inverse-theory.md)).

```mermaid
flowchart LR
    A["RF Sensor Hardware: Aperture D, Bandwidth B"] --> B{"Physical Rank N_DOF"}
    B -->|"Large D or Wide B: Holography, UWB FMCW, RTI Mesh"| C["Well-Constrained Maxwell / Tikhonov Inversion"]
    C --> D["Generalizes Across Rooms with Honest Uncertainty"]
    B -->|"Tiny D and Narrow B: Single-Link 3x3 Wi-Fi CSI"| E{"Output Complexity"}
    E -->|"Low-DOF Honest Output: Tri-State Motion / Doppler"| F["Valid Calibrated Physics: SeeFi Issue #1"]
    E -->|"High-DOF Camera Labels: DensePose 3D Human Mesh"| G["Severely Underdetermined: Room Memorization & Hallucination"]
```

Compare the two famous "Wi-Fi pose" systems through this exact Maxwell lens:

1. **MIT RF-Pose (Zhao et al., 2018)** is frequently misdescribed as "commodity Wi-Fi imaging." In reality, it used **custom wideband FMCW radar hardware** sweeping **$1.78\text{ GHz}$** ($5.46\text{--}7.24\text{ GHz}$, $89\times$ wider than a $20\text{ MHz}$ Wi-Fi channel!) across a **dual-axis synchronized phased array** ($\sim 1\text{ m}$ physical aperture). That hardware physically resolved $\sim 10\text{ cm}$ range bins and real horizontal/vertical RF reflection heatmaps *before* any neural network touched the data—which is why RF-Pose generalized to unseen test rooms. Even so, because human skin reflects microwaves specularly (missing limbs angled away from the array), its neural network still acted as a learned kinematic prior filling in missing skeletal segments.
2. **CMU DensePose-from-WiFi (Geng et al., 2023)** removed both the UWB bandwidth and the meter-scale phased array, feeding narrowband $3 \times 3$ commodity Wi-Fi CSI ($N_{\text{DOF}}^{\text{phys}} \sim 3\text{--}20$) into a deep convolutional encoder-decoder supervised by RGB camera DensePose masks. Because $N_{\text{DOF}}^{\text{phys}} \ll N_{\text{DOF}}^{\text{output}}$ by three orders of magnitude, the nullspace $\ker(\mathcal{A})$ is overwhelmingly high-dimensional: the network cannot invert Maxwell's equations and instead learns a **room-specific lookup table** mapping standing-wave cavity perturbations in a *fixed* training layout back to plausible human poses seen during training. Moving furniture, changing link placement, or entering an unseen room breaks the learned room Green's function completely—and critically, because the decoder outputs dense body-part probability maps by construction, it **hallucinates crisp, anatomically convincing human silhouettes** even when physical evidence is absent or ambiguous ([04-statistical-detection-and-evaluation.md](04-statistical-detection-and-evaluation.md)).

**SeeFi's Core Architectural Principle:** Every visualization in SeeFi—from Mode 1 (`spectrum`) through Mode 6 (`holography`)—must match the **visual degrees of freedom on screen** to the **physical rank of the sensor**, rendering explicit diffraction bounds, Fisher/posterior uncertainty, and honest provenance rather than cosmetic camera-trained overlays.

---

## 6. Architectural Specification for SeeFi Mode 6 (`holography.rs` & `scene_holography.rs`)

This section specifies the exact pure-Rust, zero-external-dependency, `#![forbid(unsafe_code)]` implementation architecture for **SeeFi Mode 6** (`Key 6` / `--mode holography` in `seefi-ui`, plus headless `seefi holography-verify` and `seefi render-3d holography`), conforming strictly to [10-language-stack-and-minimal-dependency-architecture.md](10-language-stack-and-minimal-dependency-architecture.md) (ADR-2: `0` external crates in `seefi-core` and `seefi-cli`).

### 6.1 Epistemic and Type-Level Invariants

Mode 6 inherits all compile-time invariants of [lib.rs](../../crates/seefi-core/src/lib.rs), [provenance.rs](../../crates/seefi-core/src/provenance.rs), and [units.rs](../../crates/seefi-core/src/units.rs):

1. **Mandatory Provenance:** Every `HologramReconstruction` embeds `source: SourceKind` (`Synthetic`, `Replay`, or `Live`). Synthetic lab fixtures (e.g., canonical metallic cross behind drywall) are permanently badged `SYNTHETIC` on-screen and in CLI outputs.
2. **Explicit Diffraction & Sampling Diagnostics:** Every reconstruction computes and exposes exact physical bounds—never hidden from the operator:
   - `wavelength_m`: $\lambda = c / f$ (`SPEED_OF_LIGHT_MPS / freq_hz`).
   - `rayleigh_dx_m`: $\lambda R / D$ (and `abbe_dx_m = lambda / (2.0 * na)`).
   - `rayleigh_dof_dz_m`: $2\lambda (R/D)^2$.
   - `nyquist_pitch_m`: $\lambda / 2$ (one-way) or $\lambda / 4$ (two-way SAR), plus `sampling_ratio = actual_dp / nyquist_pitch_m` and explicit `grating_lobe_warning: bool` whenever `sampling_ratio > 1.0`.
   - `fraunhofer_distance_m`: $2 D^2 / \lambda$ and `fraunhofer_ratio = target_range_m / fraunhofer_distance_m`.
   - `estimated_strehl`: $\exp(-\sigma_\phi^2)$ when position-tracking uncertainty $\sigma_p$ is specified.
3. **Honest Physical Units:** Reconstructed intensity is displayed strictly in **relative reflectivity (`dB rel. peak`)** or normalized coherent field magnitude, never fabricated absolute RCS (`dBsm`) without a calibrated corner-reflector/sphere reference (`CalibrationState`).
4. **Hardware Honesty for Future Live Mode:** Documentation and CLI help explicitly state that live Wi-Fi holography or PWR requires a **phase-coherent dual-channel (shared-LO) SDR or coherent MIMO NIC** plus millimeter-tracked scan coordinates—a single-channel HackRF Pro cannot capture simultaneous dual-antenna coherent phase holograms.

### 6.2 Core Pure-Rust Module Blueprint (`crates/seefi-core/src/holography.rs`)

```rust
// Architectural specification for `crates/seefi-core/src/holography.rs`
// Zero external crates, `#![forbid(unsafe_code)]`, deterministic IEEE 754 `f32`/`f64`.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex32 {
    pub re: f32,
    pub im: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApertureMode {
    /// Fixed Wi-Fi illuminator + scanning RX probe with stationary REF antenna (Holl & Reinhard 2017).
    OneWayHolography,
    /// Co-located moving TX/RX synthetic aperture radar (2-way phase 2*k0*R).
    TwoWayMonostaticSar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApertureWindow {
    Rectangular,
    Hann2D,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DielectricSlabModel {
    /// Slab front-face normal distance from scan plane (meters).
    pub front_z_m: f32,
    /// Effective dielectric thickness (meters), e.g., 0.0254 m for double 12.7 mm gypsum.
    pub thickness_m: f32,
    /// Real relative permittivity (e.g., 2.73 plasterboard, 5.24 concrete; ITU-R P.2040-3).
    pub eps_r_real: f32,
    /// Bulk conductivity sigma (S/m) for forward attenuation simulation.
    pub conductivity_s_per_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HologramSample {
    /// 3D scan probe position in world coordinates (meters).
    pub pos: Vec3,
    /// Quadrature / Voronoi area + apodization weight `w_k`.
    pub weight: f32,
    /// Complex cross-correlation hologram value `H(p_k) = <E_scan(p_k) E_ref^*>`.
    pub value: Complex32,
}
```

#### Required Pure-Rust Primitives (Zero External Crates)

1. **In-Place Radix-2 Cooley–Tukey 1D & 2D FFT (`fft1d_inplace`, `fft2d_inplace`):** ~80 lines of safe pure Rust (`bit-reverse permutation + iterative butterfly stages`), supporting $64 \times 64$, $128 \times 128$, and $256 \times 256$ complex grids with unit-verified Parseval energy conservation ($\sum |x|^2 = \frac{1}{N^2}\sum |X|^2$ within $10^{-5}$).
2. **Deterministic Forward Wave-Physics Simulator (`simulate_cross_correlation_hologram`):**
   - Places canonical non-human metallic calibration targets (e.g., a $0.75\text{ m}$ aluminum cross modeled as dense coherent Huygens point scatterers, or a calibrated two-point Rayleigh resolution pair) at $z_0 = 2.0\text{ m}$ inside `RtiRoomGeometry`.
   - Synthesizes **simultaneous `E_scan(p_k, t)` and `E_ref(t)` time series** driven by a deterministic PRNG free-running LO phase $\phi_{\text{TX}}(t) \sim \mathcal{U}[-\pi, \pi)$ and random complex QPSK/OFDM symbols $u[n]$, plus optional ITU-R P.2040-3 drywall slab refraction/loss and independent receiver thermal noise $n_{\text{scan}}, n_{\text{ref}}$.
   - Evaluates the exact time-averaged two-antenna cross-correlation $H(\mathbf{p}_k) = \frac{1}{N_s}\sum_{n=0}^{N_s-1} E_{\text{scan}}(\mathbf{p}_k, n)\,E_{\text{ref}}^*(n)$ and background-subtracts the empty-room direct router illumination $H_{\text{bg}}(\mathbf{p}_k)$.
3. **Solver A — Band-Limited Angular Spectrum Method (`reconstruct_asm_2d`):**
   - Applies optional 2D Hann apodization and $2\times$ zero-padding to power-of-two size $N_{\text{pad}} \ge 2\max(N_x, N_y)$ (`128 × 128` for both $2.437\text{ GHz}$ [$26 \times 26$] and $5.800\text{ GHz}$ [$60 \times 60$]).
   - Runs forward 2D FFT (`fft2d_inplace`), multiplies by $G_{\text{ASM}}(k_x, k_y; z_0)$ with strict radiation-circle truncation ($k_x^2 + k_y^2 \le k_0^2$), Matsushima–Shimobaba band-limiting ($|k_x| \le k_{x,\lim}, |k_y| \le k_{y,\lim}$), and optional 3-layer dielectric-slab phase compensation ($\exp(+j\operatorname{Re}\{k_{z,\text{wall}}\} d)$), then runs inverse 2D FFT.
   - **CPU budget:** $2.39\text{ Mflops}$ at $128 \times 128$ ($\approx 0.8\text{--}2.0\text{ ms}$ single-threaded pure-CPU Rust, enabling smooth $60\text{ fps}$ interactive depth-plane $z$-focusing!).
4. **Solver B — Exact 3D Matched-Filter Time-Domain Backprojection (`reconstruct_backprojection`):**
   - Accepts arbitrary 3D `&[HologramSample]` (planar, curved, or handheld trajectories) and evaluates $I(\mathbf{r}) = |\sum_k w_k s(\mathbf{p}_k) \exp(+j \alpha k_0 \|\mathbf{r} - \mathbf{p}_k\|_2)|^2$ (with $\alpha = 1$ for one-way holography, $\alpha = 2$ for monostatic SAR, plus optional bistatic TX-phase term $+j k_0 \|\mathbf{r} - \mathbf{p}_{\text{TX}}\|_2$) across any target 2D slice or 3D $z$-stack.
   - **CPU budget:** At $2.437\text{ GHz}$ ($M = 676$ Nyquist points onto $64 \times 64$ reconstruction grid = $2.77\text{ M}$ complex multiply-adds), executes in $\sim 12\text{--}25\text{ ms}$ in `--release` pure Rust (well inside interactive workstation budgets; cached when stationary while orbiting the 3D camera!).
5. **Optional Passive Bistatic CAF / ECA Primitives (Future Dual-RX Hardware Track):**
   - `eca_clutter_cancel`: Forms the $K \times K$ ($K \le 32$) Hermitian covariance $\mathbf{R}_{XX} = \mathbf{X}^H \mathbf{X} + \epsilon\mathbf{I}_K$, lifts it into a $2K \times 2K$ real-symmetric SPD system (reusing the exact lifting pattern verified in [localize.rs](../../crates/seefi-core/src/localize.rs) and pure-Rust Cholesky factorization from [rti.rs](../../crates/seefi-core/src/rti.rs)), and returns $\mathbf{s}_{\text{ECA}}$.
   - `compute_batch_caf`: Batch radix-2 range-correlation FFT followed by Hann-windowed slow-time Doppler FFT.

### 6.3 Mandatory Automated Verification Gates (`seefi holography-verify`)

Mirroring `seefi rti-verify` and `seefi localize-verify` ([spatial-3d-verification.md](../spatial-3d-verification.md)), Mode 6 shall pass **six deterministic mathematical verification gates** in `cargo test` and CI before any golden still is committed:

| Gate | Physical Phenomenon Verified | Quantitative Pass Criterion |
|---|---|---|
| **Gate 1 — Free-Running LO & OFDM Cancellation** | Two-antenna cross-correlation vs. unreferenced single-antenna capture under random per-sample LO phase & QPSK modulation | Cross-correlation hologram matches ideal coherent field within $< 10^{-3}\text{ rad}$ phase RMSE (noise-free); single-antenna phase coherence $< 0.1$ |
| **Gate 2 — Rayleigh Diffraction Resolution Limit** | Two equal point scatterers at $R = 2.0\text{ m}$ separated by (a) $1.25\,\Delta x_{\text{Rayleigh}}$ and (b) $0.50\,\Delta x_{\text{Rayleigh}}$ | (a) Two distinct local maxima with $\ge 3\text{ dB}$ saddle dip between peaks; (b) merges into single unresolved peak (proving honest diffraction physics) |
| **Gate 3 — ASM vs. Backprojection Equivalence** | Planar $1.5\text{ m} \times 1.5\text{ m}$ scan of canonical metallic cross at $2.437\text{ GHz}$ and $5.800\text{ GHz}$ | ASM and TDBP peak coordinates agree within $< \Delta x / 4$ and cross-range FWHM agrees within $< 10\%$ |
| **Gate 4 — Nyquist Grating-Lobe Aliasing Guard** | Undersampled scan grid at $\Delta p = 1.2\,\lambda$ vs. Nyquist grid $\Delta p = 0.48\,\lambda$ | `grating_lobe_warning == true` for $\Delta p > \lambda/2$ and alias ghost appears within $2^\circ$ of predicted $\arcsin(\lambda/\Delta p)$ |
| **Gate 5 — Null-Scene ($H_0$) Non-Hallucination** | Pure independent complex Gaussian receiver noise (`n_scan`, `n_ref`) with zero target scatterers | Peak-to-mean speckle ratio remains below Rayleigh-speckle CFAR threshold; `0` false target callouts |
| **Gate 6 — Dielectric Slab Snell Curvature Shift** | Point scatterer behind $200\text{ mm}$ concrete slab ($n = 2.289$) at $5.800\text{ GHz}$ | Free-space ASM peak focal plane shifts closer by $-11.3 \pm 1.5\text{ cm}$ (matching $-d(1-1/n)$); slab-compensated ASM restores exact depth $z_0 = 2.00\text{ m}$ and improves peak Strehl ratio |

### 6.4 Interactive 3D Visualization Specification (`scene_holography.rs`, Key `6`)

Rendered strictly through `render3d.rs`'s zero-dependency CPU software rasterizer (`OrbitCamera`, `seefi-radio-light` and CIE-$Y$-matched `seefi-mono` Oklab LUTs; [05-perceptual-visualization-and-rust-instrument.md](05-perceptual-visualization-and-rust-instrument.md)):

- **3D Architectural Stage:** Reuses `RtiRoomGeometry` ($6.0 \times 5.0 \times 2.8\text{ m}$ room) with translucent interior drywall partition (`partition_y_m`), glowing amber `TX ROUTER` beacon, cyan stationary `REF ANTENNA` beacon, and the translucent **`1.5 m × 1.5 m` Synthetic Scan Plane** rendered with the raw complex hologram interference fringes (phase/amplitude modulation).
- **Reconstructed Wavefield Slice:** Depth-tested volumetric reflectivity plane (or multi-slice $z$-stack) positioned at the interactive focus distance $z_0$ (user-adjustable via `[` / `]` keys to sweep focus in real time via sub-2 ms ASM!), showing the crisp reconstructed metallic calibration cross or dual-sphere PSF behind the drywall alongside an explicit **Rayleigh diffraction resolution reticle** ($\Delta x \times \Delta z$).
- **Top-Right Orthographic Inset & Honest Telemetry Strip:** Displays the top-down $X\text{--}Z$ axial focusing cut (visually exposing the elongated $\Delta z \gg \Delta x$ depth-of-focus cigar!) plus live readouts of `SOURCE: SYNTHETIC`, $f_c$, $\lambda$, $D$, $R$, `NA`, $\Delta x$, $\Delta z$, $\Delta p / (\lambda/2)$, and `GRATING LOBE: CLEAR / WARN`.

---

## 7. Open Physics and Experimental Engineering Questions

Before advancing SeeFi Mode 6 from verified synthetic/replay physics (`seefi holography-verify`) to physical bench captures, four real hardware and electromagnetic hurdles must be qualified empirically:

1. **Coherent Dual-Channel SDR Selection & Phase-Drift Floor:** Evaluating actual inter-channel phase drift (over $60\text{--}300\text{ s}$ scan durations) on affordable shared-LO SDR hardware (e.g., BladeRF 2.0 micro xA4, USRP B210, or 5-channel KrakenSDR) under real 802.11n/ac burst traffic, including AGC locking behavior so sudden gain steps do not corrupt $\langle E_{\text{scan}} E_{\text{ref}}^* \rangle$.
2. **Coaxial Phase Stability vs. Wireless Calibration:** Quantifying phase repeatability of affordable flexible coax vs. semi-rigid / armored expanded-PTFE test leads during a $1.5\text{ m} \times 1.5\text{ m}$ 2D gantry scan at $5.800\text{ GHz}$ (where $\sigma_p = 3.95\text{ mm}$ is the $-1\text{ dB}$ Ruze ceiling).
3. **Multi-Frequency OFDM Bandwidth Fusion:** Determining whether coherent subcarrier summing across an $80\text{ MHz}$ or $160\text{ MHz}$ Wi-Fi 6 channel meaningfully suppresses indoor multi-bounce room ghosts relative to single-frequency CW holography when wall reflections sit at excess delays $\Delta\tau \in [10, 40]\text{ ns}$.
4. **Wall-Stud Diffraction Calibration:** Measuring how strongly real interior gypsum partitions with $40.6\text{ cm}$ wood vs. galvanized-steel studs distort the $5.800\text{ GHz}$ point spread function compared to the homogeneous ITU-R P.2040-3 slab model in Table 3.2.

---

## 8. References

### Microwave Holography, Fourier Optics & Synthetic Aperture Radar
- **Ahmad, F., Amin, M. G., & Kassam, S. A. (2005).** Synthetic aperture beamformer for imaging through a dielectric wall. *IEEE Transactions on Aerospace and Electronic Systems*, 41(1), 271–283.
- **Amin, M. G. (Ed.). (2011).** *Through-the-Wall Radar Imaging.* CRC Press.
- **Balanis, C. A. (2012).** *Advanced Engineering Electromagnetics* (2nd ed.). Wiley.
- **Born, M., & Wolf, E. (1999).** *Principles of Optics: Electromagnetic Theory of Propagation, Interference and Diffraction of Light* (7th ed.). Cambridge University Press.
- **Colton, D., & Kress, R. (2013).** *Inverse Acoustic and Electromagnetic Scattering Theory* (3rd ed.). Springer.
- **Curlander, J. C., & McDonough, R. N. (1991).** *Synthetic Aperture Radar: Systems and Signal Processing.* Wiley.
- **Gabor, D. (1948).** A new microscopic principle. *Nature*, 161(4098), 777–778.
- **Goodman, J. W. (2005).** *Introduction to Fourier Optics* (3rd ed.). Roberts & Company.
- **Holl, P. M., & Reinhard, F. (2017).** Holography of Wi-Fi radiation. *Physical Review Letters*, 118(18), 183901.
- **Jakowatz, C. V., Wahl, D. E., Eichel, P. H., Ghiglia, D. C., & Thompson, P. A. (1996).** *Spotlight-Mode Synthetic Aperture Radar: A Signal Processing Approach.* Springer.
- **Leith, E. N., & Upatnieks, J. (1962).** Reconstructed wavefronts and communication theory. *Journal of the Optical Society of America*, 52(10), 1123–1130.
- **Matsushima, K., & Shimobaba, T. (2009).** Band-limited angular spectrum method for numerical simulation of free-space propagation in far and near fields. *Optics Express*, 17(22), 19662–19673.
- **Ruze, J. (1966).** Antenna tolerance theory — A review. *Proceedings of the IEEE*, 54(4), 633–640.
- **Sheen, D. M., McMakin, D. L., & Hall, T. E. (2001).** Three-dimensional millimeter-wave imaging for concealed weapon detection. *IEEE Transactions on Microwave Theory and Techniques*, 49(9), 1581–1592.
- **Soumekh, M. (1999).** *Synthetic Aperture Radar Signal Processing with MATLAB Algorithms.* Wiley.
- **Weyl, H. (1919).** Ausbreitung elektromagnetischer Wellen über einem ebenen Leiter. *Annalen der Physik*, 365(21), 481–500.

### Passive Bistatic Wi-Fi Radar, Clutter Cancellation & Micro-Doppler
- **Chen, V. C., Li, F., Ho, S.-S., & Wechsler, H. (2006).** Micro-Doppler effect in radar: Phenomenon, model, and simulation study. *IEEE Transactions on Aerospace and Electronic Systems*, 42(1), 2–21.
- **Chen, V. C. (2019).** *The Micro-Doppler Effect in Radar* (2nd ed.). Artech House.
- **Chetty, K., Smith, G. E., & Woodbridge, K. (2012).** Through-the-wall sensing of personnel using passive bistatic WiFi radar at standoff distances. *IEEE Transactions on Geoscience and Remote Sensing*, 50(4), 1218–1226.
- **Colone, F., O'Hagan, D. W., Lombardo, P., & Baker, C. J. (2009).** A multistage processing algorithm for disturbance removal and target detection in passive bistatic radar. *IEEE Transactions on Aerospace and Electronic Systems*, 45(2), 698–722.
- **Colone, F., Falcone, P., Bongioanni, C., & Lombardo, P. (2012).** WiFi-based passive bistatic radar: Data processing schemes and experimental results. *IEEE Transactions on Aerospace and Electronic Systems*, 48(2), 1061–1079.
- **Falcone, P., Colone, F., Macera, A., & Lombardo, P. (2012).** Two-dimensional location of moving targets within local areas using WiFi-based multistatic passive radar. *IET Radar, Sonar & Navigation*, 6(4), 213–223.
- **Högbom, J. A. (1974).** Aperture synthesis with a non-regular distribution of interferometer baselines. *Astronomy and Astrophysics Supplement Series*, 15, 417–426.
- **Kulpa, K. S. (2008).** The CLEAN type algorithms for radar signal processing. *Proc. Microwaves, Radar and Remote Sensing Symposium (MRRS)*, 152–157.
- **Woodward, P. M. (1953).** *Probability and Information Theory, with Applications to Radar.* Pergamon Press.

### Building Material Electromagnetics & RF Sensing Taxonomy Benchmarks
- **Adib, F., Kabelac, Z., & Katabi, D. (2015).** Multi-person localization via RF body reflections. *Proceedings of the 12th USENIX Symposium on Networked Systems Design and Implementation (NSDI)*.
- **Geng, J., Huang, D., & De la Torre, F. (2023).** DensePose from WiFi. *arXiv preprint arXiv:2301.00250*.
- **ITU-R Recommendation P.2040-3 (2023).** *Effects of building materials and structures on radiowave propagation above about 100 MHz.* International Telecommunication Union.
- **Stone, W. C. (1997).** *Electromagnetic Signal Attenuation in Construction Materials.* National Institute of Standards and Technology, NISTIR 6055.
- **Wilson, J., & Patwari, N. (2010).** Radio tomographic imaging with wireless networks. *IEEE Transactions on Mobile Computing*, 9(5), 621–632.
- **Zhao, M., Li, T., Alsheikh, M. A., Tian, Y., Zhao, H., Torralba, A., & Katabi, D. (2018).** Through-wall human pose estimation using radio signals (RF-Pose). *Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR)*, 7356–7365.
