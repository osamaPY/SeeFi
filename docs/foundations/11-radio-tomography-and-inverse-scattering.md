# Radio Tomographic Imaging, Dielectric Scattering Physics, and Real-World Through-Wall Mesh Inversion

> **Epistemic Status & Scope**
> - **Status:** Foundational physics, inverse-theory, and systems-engineering monograph (**design stage & deterministic synthetic verification only**). Every analytical bound and material calculation below is derived from Maxwell's equations, standardized constitutive models (Gabriel et al., 1996; ITU-R P.2040-3), and peer-reviewed inverse-scattering / RTI literature.
> - **Synthetic vs. Hardware-Pending Boundary:** SeeFi's pure-Rust solver in [`crates/seefi-core/src/rti.rs`](../../crates/seefi-core/src/rti.rs) and 3D renderer in [`crates/seefi-core/src/scene_rti.rs`](../../crates/seefi-core/src/scene_rti.rs) are verified deterministically via `seefi rti-verify` against a **synthetic forward attenuation model** (documented in [spatial-3d-verification.md](../spatial-3d-verification.md)). **Zero physical ESP32 mesh captures, live through-wall human trials, or hardware RMSE measurements have been collected yet.** All multi-node hardware protocols and qualification benchmarks in Section 5 are **hardware-pending engineering blueprints**.
> - **Epistemic Invariant:** Radio Tomographic Imaging (RTI) reconstructs *spatially regularized RF attenuation or link-variance perturbations* across a perimeter transceiver mesh. It never produces optical silhouettes, never "X-rays" human organs, and cannot certify a room as "empty" when link deltas vanish ($\Delta \mathbf{y} \approx \mathbf{0}$).
> - **Cross-References & Sign Convention:** Complements [Monograph 01](01-rf-channel-physics-and-inverse-limits.md), [Monograph 03](03-wifi-csi-hardware-and-impairments.md), [Monograph 04](04-statistical-detection-and-evaluation.md), [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md), [Monograph 07](07-electromagnetism-scattering-and-noise-physics.md), and [Monograph 10](10-language-stack-and-minimal-dependency-architecture.md). Throughout, we use the engineering time-harmonic convention $e^{+j\omega t}$, so an outgoing wave carries phase $e^{-j k_0 R}$, complex relative permittivity is $\tilde{\varepsilon}_r(\omega) = \varepsilon_r'(\omega) - j\varepsilon_r''(\omega) = \varepsilon_r'(\omega) - j\frac{\sigma(\omega)}{\omega\varepsilon_0}$, and passive lossy media satisfy $\varepsilon_r'' \ge 0$. Physical constants: $c = 2.99792458 \times 10^8\text{ m/s}$, $\varepsilon_0 = 8.8541878 \times 10^{-12}\text{ F/m}$, $\mu_0 = 4\pi \times 10^{-7}\text{ H/m}$, $\eta_0 = \sqrt{\mu_0/\varepsilon_0} = 376.73\ \Omega$.

---

## 1. Why Wi-Fi Does Not X-Ray Through Bodies: Dielectric, Skin-Depth, and Drywall Physics

Popular depictions of "seeing through walls with Wi-Fi" routinely import a broken mental model from $70\text{ keV}$ medical X-ray computed tomography: straight rays penetrating a human torso, accumulating interior line integrals of absorption, and casting a crisp internal shadow onto a detector array. Maxwell's equations at $2.45\text{ GHz}$ ($\lambda_0 = 12.24\text{ cm}$) and $5.20\text{ GHz}$ ($\lambda_0 = 5.77\text{ cm}$) show the exact opposite physical mechanism. **Drywall is nearly transparent to microwaves; aqueous human tissue is an electrically thick, strongly reflective, exponentially absorbing dielectric barrier.**

### 1.1 Complex Permittivity, Propagation Constant, and Exact Penetration Depths

In a linear, isotropic, non-magnetic ($\mu = \mu_0$), source-free lossy medium with relative permittivity $\varepsilon_r'$ and effective conductivity $\sigma$ (which lumps ionic DC conduction and dipolar water relaxation losses into $\varepsilon_r'' = \sigma/(\omega\varepsilon_0)$), Ampère–Maxwell's law is

$$
\nabla \times \mathbf{H} = \left(\sigma + j\omega\varepsilon_0\varepsilon_r'\right)\mathbf{E} = j\omega\varepsilon_0 \tilde{\varepsilon}_r \mathbf{E}, \qquad \tilde{\varepsilon}_r = \varepsilon_r' - j\varepsilon_r'' = \varepsilon_r'\left(1 - j\tan\delta\right),
$$

where the **dielectric loss tangent** is $\tan\delta \equiv \frac{\varepsilon_r''}{\varepsilon_r'} = \frac{\sigma}{\omega\varepsilon_0\varepsilon_r'}$. A uniform plane wave propagating along $+z$ behaves as $e^{-\gamma z} = e^{-\alpha z} e^{-j\beta z}$, where the complex propagation constant $\gamma$ and complex refractive index $\tilde{n} = n - j\kappa = \sqrt{\tilde{\varepsilon}_r}$ satisfy

$$
\gamma = \alpha + j\beta = j\omega\sqrt{\mu_0\varepsilon_0\tilde{\varepsilon}_r} = j k_0 (n - j\kappa) = k_0\kappa + j k_0 n, \qquad k_0 = \frac{2\pi}{\lambda_0} = \frac{\omega}{c}.
$$

Taking the exact square root of $\tilde{\varepsilon}_r = \varepsilon_r'(1 - j\tan\delta)$ yields closed-form attenuation constant $\alpha$ ($\text{Np/m}$) and phase constant $\beta$ ($\text{rad/m}$) valid for *all* loss tangents (neither the low-loss dielectric nor the good-conductor approximation is assumed):

$$
\alpha = k_0 \sqrt{\frac{\varepsilon_r'}{2}\left(\sqrt{1 + \tan^2\delta} - 1\right)}, \qquad \beta = k_0 \sqrt{\frac{\varepsilon_r'}{2}\left(\sqrt{1 + \tan^2\delta} + 1\right)}.
$$

From $\alpha$, we define three operationally distinct attenuation metrics:

1. **Field skin depth (1/$e$ amplitude penetration depth):**
   $$
   \delta_E \equiv \frac{1}{\alpha} \qquad [\text{m}], \qquad \left|\mathbf{E}(z = \delta_E)\right| = e^{-1}\left|\mathbf{E}(0)\right| \approx 0.368\left|\mathbf{E}(0)\right|.
   $$
2. **Power penetration depth (1/$e$ intensity depth):** Because Poynting flux scales as $|\mathbf{E}|^2 \propto e^{-2\alpha z}$,
   $$
   \delta_P \equiv \frac{1}{2\alpha} = \frac{\delta_E}{2} \qquad [\text{m}], \qquad S(z = \delta_P) = e^{-1} S(0).
   $$
3. **Specific bulk attenuation rate:**
   $$
   A_{\text{dB/m}} = 20\log_{10}(e)\,\alpha \approx 8.6859\,\alpha \qquad [\text{dB/m}].
   $$

### 1.2 Worked Numerical Analysis: Human Tissue vs. Drywall at $2.45\text{ GHz}$ and $5.20\text{ GHz}$

At the center of the $2.4\text{ GHz}$ ISM band ($f = 2.45\text{ GHz}$):

$$
\lambda_0 = \frac{c}{f} = 0.12236\text{ m}\ (12.24\text{ cm}), \qquad k_0 = 51.348\text{ rad/m}, \qquad \omega\varepsilon_0 = 2\pi f \varepsilon_0 = 0.13630\text{ S/m}.
$$

For canonical aqueous human muscle / torso tissue ($\varepsilon_r' \approx 52.0$, $\sigma \approx 1.70\text{ S/m}$; Gabriel, Lau, & Gabriel 1996 4-Cole-Cole model gives $\varepsilon_r' = 52.73$, $\sigma = 1.739\text{ S/m}$ at $2.45\text{ GHz}$):

1. **Imaginary permittivity and loss tangent:**
   $$
   \varepsilon_r'' = \frac{1.70}{0.13630} = 12.473, \qquad \tan\delta = \frac{12.473}{52.0} = 0.2399.
   $$
2. **Complex refractive index and internal wavelength:**
   $$
   \tilde{n} = \sqrt{52.0 - j\,12.473} = 7.2621 - j\,0.8587, \qquad \lambda_{\text{tissue}} = \frac{\lambda_0}{n} = \frac{12.24\text{ cm}}{7.262} = 1.68\text{ cm}.
   $$
3. **Attenuation constant and skin depth:**
   $$
   \alpha = k_0 \kappa = 51.348 \times 0.8587 = 44.10\text{ Np/m}, \qquad \beta = k_0 n = 372.9\text{ rad/m},
   $$
   $$
   \delta_E = \frac{1}{44.10} = 2.27\text{ cm} \quad (\text{Gabriel } 52.73/1.739:\ \delta_E = 2.23\text{ cm}), \qquad \delta_P = 1.13\text{ cm},
   $$
   $$
   A_{\text{dB/cm}} = 0.086859 \times 44.10 = 3.83\text{ dB/cm}.
   $$

Table 1 contrasts biological tissues (Gabriel et al., 1996) against interior gypsum drywall ($\varepsilon_r' = 2.90$, $\tan\delta = 0.03$) across $2.45\text{ GHz}$ and $5.20\text{ GHz}$ ($\lambda_0 = 5.77\text{ cm}$, $k_0 = 108.98\text{ rad/m}$).

| Medium (Constitutive Model) | Freq. [GHz] | $\varepsilon_r'$ | $\sigma$ [S/m] | $\tan\delta$ | $\tilde{n} = n - j\kappa$ | $\delta_E$ [cm] | $\delta_P$ [cm] | Bulk Loss [dB/cm] | Normal $R = \lvert\Gamma_0\rvert^2$ | Normal $T = 1 - R$ |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Human muscle (canonical)** | $2.45$ | $52.0$ | $1.70$ | $0.240$ | $7.262 - j0.859$ | **$2.27$** | $1.13$ | $3.83$ | **$57.9\%$** ($-2.37\text{ dB}$) | $42.1\%$ ($-3.76\text{ dB}$) |
| **Human muscle (Gabriel 1996)** | $2.45$ | $52.73$ | $1.739$ | $0.242$ | $7.314 - j0.872$ | **$2.23$** | $1.12$ | $3.89$ | **$58.1\%$** ($-2.36\text{ dB}$) | $41.9\%$ ($-3.78\text{ dB}$) |
| **Human muscle (Gabriel 1996)** | $5.20$ | $49.28$ | $4.267$ | $0.299$ | $7.097 - j1.039$ | **$0.88$** | $0.44$ | $9.84$ | **$57.4\%$** ($-2.41\text{ dB}$) | $42.6\%$ ($-3.71\text{ dB}$) |
| **Dry human skin (Gabriel 1996)** | $2.45$ | $38.01$ | $1.464$ | $0.283$ | $6.225 - j0.863$ | **$2.26$** | $1.13$ | $3.85$ | **$53.0\%$** ($-2.76\text{ dB}$) | $47.0\%$ ($-3.28\text{ dB}$) |
| **Subcutaneous fat (Gabriel 1996)** | $2.45$ | $5.28$ | $0.105$ | $0.146$ | $2.304 - j0.167$ | $11.65$ | $5.82$ | $0.75$ | $15.8\%$ ($-8.02\text{ dB}$) | $84.2\%$ ($-0.75\text{ dB}$) |
| **Gypsum drywall ($\tan\delta = 0.03$)** | $2.45$ | $2.90$ | $0.012$ | $0.030$ | $1.703 - j0.0255$ | **$76.3$** | $38.1$ | **$0.11$** | **$6.8\%$** ($-11.69\text{ dB}$) | **$93.2\%$** ($-0.30\text{ dB}$) |
| **Gypsum drywall ($\tan\delta = 0.03$)** | $5.20$ | $2.90$ | $0.025$ | $0.030$ | $1.703 - j0.0255$ | **$35.9$** | $18.0$ | **$0.24$** | **$6.8\%$** ($-11.69\text{ dB}$) | **$93.2\%$** ($-0.30\text{ dB}$) |

*Table 1: Analytical electromagnetic propagation parameters derived from Maxwell's equations and Gabriel, Lau, & Gabriel (1996) 4-Cole-Cole tissue data plus standard interior gypsum board parameters ($\varepsilon_r' = 2.9$, $\tan\delta = 0.03$).*

### 1.3 Air–Tissue Fresnel Reflection and the $-84\text{ dB}$ Straight-Through Torso Barrier

The wave impedance of a non-magnetic medium is $\eta_t = \eta_0 / \tilde{n}$. For a wave incident from air ($\tilde{n}_0 = 1$) onto a flat air–muscle boundary at incidence angle $\theta_i$, the Fresnel electric-field reflection coefficients for perpendicular (TE, $s$-pol) and parallel (TM, $p$-pol) polarizations are (Balanis, 2012):

$$
\Gamma_{\text{TE}}(\theta_i) = \frac{\cos\theta_i - \sqrt{\tilde{\varepsilon}_r - \sin^2\theta_i}}{\cos\theta_i + \sqrt{\tilde{\varepsilon}_r - \sin^2\theta_i}}, \qquad \Gamma_{\text{TM}}(\theta_i) = \frac{\tilde{\varepsilon}_r\cos\theta_i - \sqrt{\tilde{\varepsilon}_r - \sin^2\theta_i}}{\tilde{\varepsilon}_r\cos\theta_i + \sqrt{\tilde{\varepsilon}_r - \sin^2\theta_i}}.
$$

At normal incidence ($\theta_i = 0$), both collapse to

$$
\Gamma_0 = \frac{1 - \tilde{n}}{1 + \tilde{n}} = \frac{1 - (7.2621 - j\,0.8587)}{1 + (7.2621 - j\,0.8587)} = -0.7605 + j\,0.0249 \implies |\Gamma_0| = 0.7609 \angle 178.1^\circ.
$$

Two immediate physical consequences follow:

1. **Immediate surface bounce:** The reflectance $R_0 = |\Gamma_0|^2 = 0.579$ (**$57.9\%$**) bounces immediately off the skin/muscle front interface with nearly a $\pi$-radian ($178.1^\circ$) phase inversion—behaving more than halfway like a metallic mirror! Only $T_0 = 1 - R_0 = 42.1\%$ ($-3.76\text{ dB}$) couples into the tissue. (For TM polarization, $|\Gamma_{\text{TM}}|^2$ dips to a minimum of $0.33\%$ only at the grazing **pseudo-Brewster angle** $\theta_{pB} = 82.2^\circ$, irrelevant to broadside torso illumination.)
2. **Exponential interior extinction:** Consider the total straight-through transmittance across an adult torso thickness of $d = 20\text{ cm}$ (ignoring even internal bone/organ reflections):
   - Front air–tissue entry loss: $-3.76\text{ dB}$.
   - Bulk internal absorption over $20\text{ cm}$ at $3.83\text{ dB/cm}$: $-76.6\text{ dB}$ ($e^{-2\alpha d} = e^{-17.64} = 2.18 \times 10^{-8}$).
   - Rear tissue–air exit reflection loss: $-3.76\text{ dB}$.
   - **Total straight-through transmission at $2.45\text{ GHz}$:** **$-84.1\text{ dB}$** (power transmittance $\approx 3.9 \times 10^{-9}$)!
   - **Total straight-through transmission at $5.20\text{ GHz}$ ($\delta_E = 0.88\text{ cm}$):** **$-204.2\text{ dB}$**!

**The decisive refutation of the "Wi-Fi X-ray" myth:** When a person steps directly onto the line of sight of a $2.45\text{ GHz}$ Wi-Fi link, measured RSS typically drops by **$3\text{--}12\text{ dB}$**—never by $84\text{ dB}$. Why? Because virtually **zero** detectable Wi-Fi energy passes *through* the chest cavity. Instead, the electromagnetic field that reaches the receiver behind a human body is a coherent sum of:
- **Fresnel-zone diffraction** around the head, shoulders, waist, and legs (governed by Babinet's principle, Monograph 07 Section 4.3),
- **Creeping waves** (surface-guided diffracted waves propagating around the illuminated-to-shadow boundary), and
- **Static indoor multipath** bouncing around the person off walls, ceiling, floor, and furniture.

What Radio Tomographic Imaging actually measures is **obstruction of the First Fresnel Zone and local perturbation of the diffracted/scattered wavefield**—an opaque-obstacle shadowing problem, not internal X-ray densitometry.

### 1.4 Scattering Regime: Why Bodies Are Strong-Contrast Mie / Physical-Optics Scatterers ($k_0 a \sim 8\text{--}15$)

Electromagnetic scattering regimes are governed simultaneously by the electrical size $x = k_0 a$ and the complex refractive-index contrast $|\tilde{n} - 1|$ (van de Hulst, 1957; Bohren & Huffman, 1983):

- **Rayleigh regime ($k_0 a \ll 1$, $|\tilde{n}| k_0 a \ll 1$):** Quasi-static dipole scattering ($\sigma \propto f^4$). Fails completely for human dimensions at Wi-Fi frequencies.
- **Rayleigh–Gans (First Born) regime ($|\tilde{n} - 1| \ll 1$ AND $2 k_0 a |\tilde{n} - 1| \ll 1$):** Weak-contrast optically "soft" scatterers where the internal field equals the unperturbed incident field.
- **Mie / Resonant-to-Physical-Optics transition ($k_0 a \sim 1\text{--}20$, $|\tilde{n} - 1| \gtrsim 1$):** Strong surface reflection, creeping waves, shadow-boundary diffraction, and rapid aspect-angle interference lobes.

Modeling a human torso as a lossy dielectric cylinder of effective radius $a \in [0.16, 0.29]\text{ m}$ (diameter $32\text{--}58\text{ cm}$) at $2.45\text{ GHz}$ ($k_0 = 51.35\text{ rad/m}$, $|\tilde{n} - 1| = |6.262 - j0.859| = 6.321$):

$$
k_0 a \in [8.2,\ 14.9] \quad (@\,2.45\text{ GHz}), \qquad k_0 a \in [17.4,\ 31.6] \quad (@\,5.20\text{ GHz}),
$$

$$
2 k_0 a |\tilde{n} - 1| \in [104,\ 188] \gg 1 \quad (@\,2.45\text{ GHz}).
$$

The Rayleigh–Gans phase-shift criterion is violated by **two orders of magnitude** ($> 100\times$)! Because $\delta_E \approx 2.2\text{ cm} \ll a$, internal cavity resonances inside the torso are damped out (unlike a low-loss glass or pure-water sphere), leaving a **strongly scattering, surface-dominated lossy obstacle** in the upper Mie / Physical-Optics diffraction regime ($k_0 a \sim 8\text{--}15$ at $2.45\text{ GHz}$). As established in [Monograph 07](07-electromagnetism-scattering-and-noise-physics.md), a limb ($a \approx 4\text{--}6\text{ cm}$, $k_0 a \approx 2\text{--}3$) sits directly inside the deep Mie resonance zone, producing $10\text{--}20\text{ dB}$ aspect-angle fluctuations as a person walks.

### 1.5 Drywall Transmission Physics: Exact $2 \times 2$ ABCD Transfer-Matrix Analysis

Why can a Wi-Fi perimeter mesh detect a body *behind* an interior wall if it cannot X-ray *through* a body? Contrast the numbers in Table 1: interior gypsum drywall ($\varepsilon_r' \approx 2.9$, $\tan\delta \approx 0.03$) has a skin depth of **$\delta_E = 76.3\text{ cm}$** at $2.45\text{ GHz}$—more than **$60\times$ thicker** than a standard $12.7\text{ mm}$ ($1/2\text{-in}$) gypsum sheet!

A standard North American interior partition wall is not a single slab; it is a **three-layer Fabry–Pérot dielectric resonator**: a $12.7\text{ mm}$ gypsum sheet, an $89\text{ mm}$ ($3.5\text{-in}$, nominal $2\times 4$ stud) air cavity, and a second $12.7\text{ mm}$ gypsum sheet. Treating each homogeneous layer $m$ of thickness $d_m$, complex permittivity $\tilde{\varepsilon}_{r,m}$, normal wavenumber $k_{z,m} = k_0\sqrt{\tilde{\varepsilon}_{r,m} - \sin^2\theta_i}$ ($\operatorname{Im} k_{z,m} \le 0$), propagation constant $\gamma_m = j k_{z,m}$, and polarization wave impedance $Z_m^{\text{TE}} = \eta_0 k_0 / k_{z,m}$ or $Z_m^{\text{TM}} = \eta_0 k_{z,m} / (k_0 \tilde{\varepsilon}_{r,m})$, the exact cascaded $2\times 2$ ABCD transmission matrix is (Orfanidis, 2016; Balanis, 2012):

$$
\begin{bmatrix} A & B \\ C & D \end{bmatrix} = \prod_{m=1}^{3} \begin{bmatrix} \cosh(\gamma_m d_m) & Z_m \sinh(\gamma_m d_m) \\ Z_m^{-1} \sinh(\gamma_m d_m) & \cosh(\gamma_m d_m) \end{bmatrix},
$$

giving exact complex amplitude transmission and reflection coefficients in free space ($Z_0^{\text{TE}} = \eta_0 / \cos\theta_i$, $Z_0^{\text{TM}} = \eta_0 \cos\theta_i$):

$$
t(\theta_i) = \frac{2}{A + B/Z_0 + C Z_0 + D}, \qquad r(\theta_i) = \frac{A + B/Z_0 - C Z_0 - D}{A + B/Z_0 + C Z_0 + D}, \qquad A_{\text{abs}} = 1 - |t|^2 - |r|^2.
$$

Evaluating this exact cascade for $\varepsilon_r' = 2.90$, $\tan\delta = 0.03$ reveals why drywall behaves as a **low-loss, angle-selective Fabry–Pérot interferometer** rather than an absorber (Table 2):

| Wall Construction ($\varepsilon_r' = 2.9$, $\tan\delta = 0.03$) | Freq. [GHz] | Incidence & Pol. | Transmittance $\lvert t\rvert^2$ (Insertion Loss) | Reflectance $\lvert r\rvert^2$ | Ohmic Absorption $A_{\text{abs}}$ | Physical Interpretation |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| Single $12.7\text{ mm}$ gypsum sheet | $2.45$ | $0^\circ$ (Normal) | $77.2\%$ (**$-1.12\text{ dB}$**) | $19.3\%$ | $3.5\%$ | Impedance mismatch ($6\times$ larger than absorption) |
| **Hollow stud partition ($12.7 / 89 / 12.7\text{ mm}$)** | **$2.45$** | **$0^\circ$ (Normal)** | **$48.3\%$ ($-3.16\text{ dB}$)** | **$43.9\%$** | **$7.7\%$** | **Near $3\lambda_0/4$ cavity reflection peak; matches SeeFi's `-3.2 dB`!** |
| Hollow stud partition ($12.7 / 89 / 12.7\text{ mm}$) | $2.45$ | $45^\circ$ TE | $67.2\%$ ($-1.73\text{ dB}$) | $26.8\%$ | $6.0\%$ | Shifted cavity phase partially cancels reflection |
| Hollow stud partition ($12.7 / 89 / 12.7\text{ mm}$) | $2.45$ | $45^\circ$ TM | $89.0\%$ ($-0.51\text{ dB}$) | $4.2\%$ | $6.8\%$ | Near gypsum Brewster angle ($\theta_B = 59.6^\circ$) |
| Hollow stud partition ($12.7 / 89 / 12.7\text{ mm}$) | $2.45$ | $60^\circ$ TE | $9.9\%$ ($-10.04\text{ dB}$) | $85.8\%$ | $4.3\%$ | Grazing TE impedance spike (steep oblique link loss) |
| Hollow stud partition ($12.7 / 89 / 12.7\text{ mm}$) | $5.20$ | $0^\circ$ (Normal) | $59.1\%$ ($-2.28\text{ dB}$) | $30.0\%$ | $10.9\%$ | Cavity ($1.54\lambda_0$) sits off constructive reflection peak |
| Hollow stud partition ($12.7 / 89 / 12.7\text{ mm}$) | $5.20$ | $45^\circ$ TE | $26.8\%$ ($-5.72\text{ dB}$) | $64.2\%$ | $9.0\%$ | Strong oblique cavity bounce at $5\text{ GHz}$ |
| Fire-rated $15.9 / 89 / 15.9\text{ mm}$ partition | $2.45$ | $0^\circ$ (Normal) | $38.2\%$ ($-4.18\text{ dB}$) | $54.8\%$ | $7.1\%$ | Thicker gypsum approaches quarter-wave plate ($d \approx \lambda_g/4$) |

*Table 2: Exact $2\times 2$ ABCD transfer-matrix transmission, reflection, and absorption of gypsum drywall partitions ($\varepsilon_r' = 2.9$, $\tan\delta = 0.03$), consistent with empirical NISTIR 6055 (Stone, 1997) and ITU-R P.2040-3 measurements of $-2.5\text{ to }-3.5\text{ dB}$ for interior stud drywall.*

Look at the remarkable agreement: at $2.45\text{ GHz}$ normal incidence, the standard $12.7/89/12.7\text{ mm}$ hollow drywall partition exhibits **$-3.16\text{ dB}$** insertion loss—matching empirical interior wall loss ($-2.5\text{ to }-3.5\text{ dB}$; Stone, 1997; ITU-R P.2040-3) and SeeFi's default `partition_loss_db = 3.2` in [`crates/seefi-core/src/rti.rs`](../../crates/seefi-core/src/rti.rs). Equally important: **ohmic loss is only $7.7\%$** while **$43.9\%$ of the wave reflects back into the room as coherent multipath**. That strong reflection explains why a static wall introduces both a fixed $-3.2\text{ dB}$ link-budget penalty *and* extra multipath variance on wall-crossing links (modeled via the $1.35\times$ noise inflation factor for `link.crosses_wall` in `rti.rs`), while remaining stationary enough for baseline differencing to cancel the wall itself.

```text
  WHAT PEOPLE IMAGINE ("Wi-Fi X-Ray")        WHAT MAXWELL'S EQUATIONS ACTUALLY DO @ 2.45 GHz
  ===================================        ===============================================
                                              Drywall (-3.2 dB)       Aqueous Torso (a ~ 20 cm)
                                              er=2.9, tan d=0.03      er=52, sigma=1.7 S/m, dE=2.27 cm
  Tx --------> [wall] -----> (body) --> Rx   Tx ═══╗   48% trans. ═══╗   ╭── Diffraction / Creeping ──╮
               straight ray passes through         ║   (-3.2 dB)     ║   │   waves around silhouette  │
               interior organs (FALSE!)            ║                 ╠═══╳══ 58% front reflection     ├──> Rx
                                                   ╚═> 44% wall      ║   │   (interior: -84 dB dead!) │
                                                       reflection    ║   ╰── + Wall/Floor Multipath ──╯
                                                                     ▼
                                                              (Interior attenuated 3.83 dB/cm;
                                                               ZERO detectable core X-ray flux!)
```

---

## 2. Electromagnetic Inverse Scattering Foundations & Resolution Limits

To understand both why full coherent wave-equation inversion fails on commodity Wi-Fi hardware and what information RTI *can* legitimately extract, we bridge the exact electromagnetic scattering integral equation ([Monograph 07](07-electromagnetism-scattering-and-noise-physics.md)) to diffraction tomography (Wolf, 1969; Devaney, 1982) and operator-theoretic ill-posedness ([Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md)).

### 2.1 Scalar Helmholtz Equation and the Lippmann–Schwinger Integral Equation

Neglecting vector depolarization coupling $\nabla(\mathbf{E}\cdot\nabla\ln\tilde{\varepsilon}_r)$ (appropriate for vertically co-polarized 2D horizontal-plane slices with vertical cylindrical scatterers, TM$_z$ polarization where $\mathbf{E} = \psi(x,y)\hat{\mathbf{z}}$ is *exact*!), the total scalar field $\psi(\mathbf{r})$ obeys the inhomogeneous Helmholtz equation:

$$
\left(\nabla^2 + k_0^2\right)\psi(\mathbf{r}) = -k_0^2 \chi(\mathbf{r})\,\psi(\mathbf{r}), \qquad \chi(\mathbf{r}) \equiv \tilde{\varepsilon}_r(\mathbf{r}) - 1.
$$

Decomposing $\psi(\mathbf{r}) = \psi_{\text{inc}}(\mathbf{r}) + \psi_s(\mathbf{r})$, where $(\nabla^2 + k_0^2)\psi_{\text{inc}} = 0$ in the background medium, and introducing the outgoing free-space Green's function satisfying $(\nabla^2 + k_0^2)g(\mathbf{r}, \mathbf{r}') = -\delta(\mathbf{r} - \mathbf{r}')$:

$$
g_{3\text{D}}(\mathbf{r}, \mathbf{r}') = \frac{e^{-j k_0 |\mathbf{r} - \mathbf{r}'|}}{4\pi |\mathbf{r} - \mathbf{r}'|}, \qquad g_{2\text{D}}(\mathbf{r}, \mathbf{r}') = \frac{-j}{4} H_0^{(2)}\!\left(k_0 |\mathbf{r} - \mathbf{r}'|\right),
$$

yields the exact scalar **Lippmann–Schwinger integral equation** (Chew, 1995; Colton & Kress, 2019):

$$
\psi(\mathbf{r}) = \psi_{\text{inc}}(\mathbf{r}) + k_0^2 \int_{\Omega} g(\mathbf{r}, \mathbf{r}')\,\chi(\mathbf{r}')\,\psi(\mathbf{r}')\,d\mathbf{r}'.
$$

*(Sign verification under $e^{+j\omega t}$: as $r \to 0$, $H_0^{(2)}(k_0 r) \sim -\frac{2j}{\pi}\ln r$, so $\nabla^2\!\left(\frac{-j}{4}H_0^{(2)}(k_0 r)\right) \sim \frac{-j}{4}\cdot\frac{-2j}{\pi}\cdot 2\pi\delta^{(2)}(\mathbf{r}) = -\delta^{(2)}(\mathbf{r})$; as $r \to \infty$, $H_0^{(2)}(k_0 r) \sim \sqrt{\frac{2}{\pi k_0 r}}e^{-j(k_0 r - \pi/4)}$ is strictly outgoing.)*

Because the unknown total field $\psi(\mathbf{r}')$ multiplies the unknown contrast $\chi(\mathbf{r}')$ inside the integral, the forward map $\mathcal{F}: \chi \mapsto \psi_s$ is **bilinear in $(\chi, \psi)$ and nonlinear in $\chi$**: in operator notation $\psi_s = \mathcal{G}\mathcal{V}(\mathcal{I} - \mathcal{G}\mathcal{V})^{-1}\psi_{\text{inc}}$, where $\mathcal{V}\psi = k_0^2 \chi \psi$.

### 2.2 First Born Approximation vs. First Rytov Approximation

Linearized diffraction tomography replaces the nonlinear Lippmann–Schwinger map with one of two classical perturbation expansions (Slaney, Kak, & Larsen, 1984; Devaney, 2012):

1. **First-Order Born Approximation (Field-Additive Linearization):** Replace $\psi(\mathbf{r}') \approx \psi_{\text{inc}}(\mathbf{r}')$ inside the integral:
   $$
   \psi_s^{\text{Born}}(\mathbf{r}) = k_0^2 \int_{\Omega} g(\mathbf{r}, \mathbf{r}')\,\chi(\mathbf{r}')\,\psi_{\text{inc}}(\mathbf{r}')\,d\mathbf{r}'.
   $$
   Born requires the total scattered phase accumulated across the entire scatterer diameter $D$ to remain small:
   $$
   \frac{|\Delta n|\,D}{\lambda_0} \lesssim 0.35 \quad \Longleftrightarrow \quad k_0 |\Delta n|\,D \lesssim 2.2\text{ rad}.
   $$

2. **First-Order Rytov Approximation (Complex-Phase / Log-Amplitude Linearization):** Factor the total field multiplicatively as $\psi(\mathbf{r}) = \psi_{\text{inc}}(\mathbf{r})\,e^{\phi_s(\mathbf{r})} = e^{\phi_0(\mathbf{r}) + \phi_s(\mathbf{r})}$, where $\phi_s = \ln(\psi/\psi_{\text{inc}}) = \ln|\psi/\psi_{\text{inc}}| + j\Delta\theta$ encodes **log-amplitude attenuation** in $\operatorname{Re}(\phi_s)$ and **phase delay** in $\operatorname{Im}(\phi_s)$. Substituting into the Helmholtz equation yields the exact nonlinear **Riccati equation** for $\phi_s$:
   $$
   \nabla^2 \phi_s + 2\nabla\phi_0 \cdot \nabla\phi_s + (\nabla\phi_s)^2 = -k_0^2 \chi(\mathbf{r}).
   $$
   Dropping the quadratic gradient term $(\nabla\phi_s)^2$ linearizes the Riccati equation. Using the identity $\nabla^2(\psi_{\text{inc}}\phi_s) + k_0^2(\psi_{\text{inc}}\phi_s) = \psi_{\text{inc}}\left(\nabla^2\phi_s + 2\nabla\phi_0\cdot\nabla\phi_s\right) = -k_0^2 \chi \psi_{\text{inc}}$, Green's theorem immediately gives the **exact Rytov solution**:
   $$
   \phi_s^{\text{Rytov}}(\mathbf{r}) = \frac{1}{\psi_{\text{inc}}(\mathbf{r})} \left[ k_0^2 \int_{\Omega} g(\mathbf{r}, \mathbf{r}')\,\chi(\mathbf{r}')\,\psi_{\text{inc}}(\mathbf{r}')\,d\mathbf{r}' \right] = \frac{\psi_s^{\text{Born}}(\mathbf{r})}{\psi_{\text{inc}}(\mathbf{r})}.
   $$
   Rytov's validity criterion drops the dependence on *total* diameter $D$ and requires only that the **phase gradient per wavelength** stay small: $|\nabla\phi_s|^2 \ll k_0^2|\chi|$, roughly $|\Delta n| \ll 1$ across smooth boundaries (Slaney et al., 1984).

**Crucial bridge to Radio Tomographic Imaging:**
- For human tissue in air ($|\Delta n| = 6.32$, $D = 0.35\text{ m}$), **both Born ($|\Delta n|D/\lambda_0 \approx 18$) and Rytov ($|\Delta n| \approx 6.3$) fail catastrophically** as exact quantitative dielectric-permittivity inverters (confirming [Monograph 07](07-electromagnetism-scattering-and-noise-physics.md) Section 1.3).
- Yet examine the structure of the **Rytov real part** $\Delta y_{\text{dB}} = -20\log_{10}|\psi/\psi_{\text{inc}}| = -8.686\,\operatorname{Re}(\phi_s)$: for a point source at $\mathbf{r}_a$ and receiver at $\mathbf{r}_b$, substituting $\psi_{\text{inc}}(\mathbf{r}') = g(\mathbf{r}', \mathbf{r}_a)$ yields
  $$
  \Delta y_{\text{dB}}(\mathbf{r}_a, \mathbf{r}_b) \approx -8.686\,k_0^2\,\operatorname{Re}\!\left[ \int_{\Omega} \frac{g(\mathbf{r}_b, \mathbf{r}')\,g(\mathbf{r}', \mathbf{r}_a)}{g(\mathbf{r}_b, \mathbf{r}_a)}\,\chi(\mathbf{r}')\,d\mathbf{r}' \right].
  $$
  Look at the oscillatory phase factor of the sensitivity kernel $\mathcal{K}(\mathbf{r}') = \frac{g(\mathbf{r}_b,\mathbf{r}') g(\mathbf{r}',\mathbf{r}_a)}{g(\mathbf{r}_b,\mathbf{r}_a)}$:
  $$
  \arg\mathcal{K}(\mathbf{r}') \propto -k_0 \left(|\mathbf{r}_b - \mathbf{r}'| + |\mathbf{r}' - \mathbf{r}_a| - |\mathbf{r}_b - \mathbf{r}_a|\right) = -k_0\,e_{\ell}(\mathbf{r}').
  $$
  Where the excess path $e_\ell(\mathbf{r}') < \lambda_0 / 2$—precisely the **First Fresnel Zone ellipsoid**—the kernel phase stays coherent without sign reversals! Outside the First Fresnel Zone, rapid oscillation of $e^{-j k_0 e_\ell(\mathbf{r}')}$ causes adjacent zones to cancel when integrated over smooth scatterers. **Thus, Wilson–Patwari's elliptical First-Fresnel-Zone RTI weight model (Section 3.1) is the exact incoherent, spatially smoothed phenomenological shadow of the Rytov sensitivity kernel** (Patwari & Agrawal, 2008; Wilson & Patwari, 2010), sacrificing quantitative permittivity $\tilde{\varepsilon}_r(\mathbf{r})$ to recover an empirical **effective attenuation density $x(\mathbf{r})$ ($\text{dB/m}$)** that remains informative even when Born/Rytov break down!

### 2.3 Wolf (1969) and Devaney (1982) Fourier Diffraction Theorem

Under weak scattering (First Born or Rytov), how much spatial-frequency information about an object $\chi(x, y)$ can a coherent wavefield carry? The answer is given by the landmark **Fourier Diffraction Theorem** (Wolf, 1969; Devaney, 1982).

Consider a 2D slice illuminated by a unit plane wave propagating along $+\hat{\mathbf{y}}$: $\psi_{\text{inc}}(x, y) = e^{-j k_0 y}$. Measure the scattered field along a straight receiver line $y = l_0$ lying strictly beyond the object support ($l_0 > \max_{\Omega} y'$). Expand the 2D outgoing Green's function via the **Weyl angular-spectrum identity** (matching our $e^{+j\omega t}$ convention):

$$
g_{2\text{D}}(x - x', y - y') = \frac{1}{2\pi} \int_{-\infty}^{\infty} \frac{-j}{2\gamma(\kappa_x)}\, e^{-j\gamma(\kappa_x)|y - y'|}\, e^{+j\kappa_x(x - x')}\,d\kappa_x,
$$

where the longitudinal wavenumber is

$$
\gamma(\kappa_x) = \begin{cases} \sqrt{k_0^2 - \kappa_x^2}, & |\kappa_x| \le k_0 \quad (\text{propagating plane waves}), \\ -j\sqrt{\kappa_x^2 - k_0^2}, & |\kappa_x| > k_0 \quad (\text{evanescent waves decaying as } e^{-\sqrt{\kappa_x^2 - k_0^2}|y-y'|}). \end{cases}
$$

Substituting the Weyl identity into the First Born integral at $y = l_0 > y'$ (so $|l_0 - y'| = l_0 - y'$) and exchanging integration order gives

$$
\psi_s^{\text{Born}}(x, l_0) = \frac{1}{2\pi} \int_{-\infty}^{\infty} \left[ \frac{-j k_0^2}{2\gamma(\kappa_x)}\, e^{-j\gamma(\kappa_x) l_0} \iint_{\Omega} \chi(x', y')\, e^{-j\kappa_x x' - j(k_0 - \gamma(\kappa_x)) y'}\,dx'\,dy' \right] e^{+j\kappa_x x}\,d\kappa_x.
$$

Taking the 1D spatial Fourier transform along the receiver line $\hat{\psi}_s(\kappa_x; l_0) \equiv \int_{-\infty}^{\infty} \psi_s^{\text{Born}}(x, l_0)\, e^{-j\kappa_x x}\,dx$ and recognizing the 2D spatial Fourier transform of the object contrast $\hat{\chi}(K_x, K_y) \equiv \iint \chi(x', y')\, e^{-j(K_x x' + K_y y')}\,dx'\,dy'$, we obtain the **Fourier Diffraction Theorem**:

$$
\hat{\psi}_s(\kappa_x; l_0) = \frac{-j k_0^2}{2\gamma(\kappa_x)}\, e^{-j\gamma(\kappa_x) l_0}\, \hat{\chi}\!\left(\kappa_x,\ k_0 - \gamma(\kappa_x)\right) \qquad (|\kappa_x| \le k_0).
$$

*(Under the Rytov approximation, the identical identity holds with $\hat{\psi}_s(\kappa_x; l_0)$ replaced by the 1D transform of $e^{-j k_0 l_0}\phi_s^{\text{Rytov}}(x, l_0)$.)*

**Geometric meaning (the Ewald Semicircle):** The locus of sampled spatial frequencies $(K_x, K_y) = (\kappa_x,\, k_0 - \sqrt{k_0^2 - \kappa_x^2})$ satisfies

$$
K_x^2 + (K_y - k_0)^2 = k_0^2, \qquad 0 \le K_y \le k_0.
$$

Instead of sampling a straight diameter through the origin of $K$-space as in straight-ray X-ray CT (the **Radon / Fourier Slice Theorem**), a diffracting microwave field samples a **semicircular Ewald arc** of radius $k_0$ centered at $\mathbf{k}_i = (0, k_0)$ passing through the origin! On a backscattering receiver line $y = -l_0 < \min_{\Omega} y'$, $|y - y'| = y' + l_0$ flips the sign of $\gamma$, mapping reflection data onto the upper complementary arc $K_y = k_0 + \sqrt{k_0^2 - \kappa_x^2}$ ($k_0 \le K_y \le 2k_0$). Notice the exact **short-wavelength X-ray limit**: as $k_0 \to \infty$ at fixed transverse spatial frequency $\kappa_x$,

$$
K_y = k_0 - \sqrt{k_0^2 - \kappa_x^2} \approx \frac{\kappa_x^2}{2k_0} \xrightarrow{k_0 \to \infty} 0,
$$

flattening the Ewald semicircle cleanly onto the straight Radon slice $K_y = 0$.

### 2.4 Ewald-Disk Coverage, Evanescent Singular-Value Collapse, and Hard Resolution Bounds

Rotating the illumination angle $\hat{\mathbf{s}}_0$ over the full $360^\circ$ perimeter sweeps the Ewald arcs over a bounded disk in 2D spatial-frequency space $\mathbf{K} = (K_x, K_y)$ (and an Ewald ball in 3D):

```text
                                 K_y (spatial frequency)
                                         ^
                              +2 k_0 ....|....   Outer boundary: Full 360° Reflection + Trans.
                             /           |     \   ||K|| <= 2 k_0  -->  Delta_r >= lambda / 4
                            /     .--''''|''''--.\
                           /    .'  sqrt(2) k_0  '.\   Inner dashed circle: Transmission-Only
                          |    /    (trans. disk)  \|    ||K|| <= sqrt(2) k_0  --> 0.354 lambda
                          |   |      .-'''-.        |
           -2 k_0 --------+---+-----/   .   \-------+---+--------> K_x
                          |   |    (  (0,k0) )      |   |   Single view forward Ewald arc
                          |    \    '---o---'      /|   |   passes through origin (0,0)
                           \    '.     (0,0)     .' /
                            \     '--....|....--'  /   EXTERIOR (||K|| > 2 k_0):
                             \           |        /      EVANESCENT NULLSPACE
                              -2 k_0 ....|....   /       Decays as exp(-sqrt(kx^2 - k0^2) * l_0)
```

Three fundamental mathematical barriers lock down spatial resolution at Wi-Fi wavelengths:

1. **Propagating Bandwidth Cutoff (Abbe / Ewald Limit):** Any spatial structure finer than $K_{\max}$ generates strictly **evanescent waves** ($|\kappa_x| > k_0$) whose amplitude decays exponentially with receiver stand-off distance $l_0$:
   $$
   \left|e^{-j\gamma(\kappa_x) l_0}\right| = \exp\!\left(-l_0 \sqrt{\kappa_x^2 - k_0^2}\right).
   $$
   Even just $l_0 = 2.0\text{ m}$ ($16.3\,\lambda_0$ at $2.45\text{ GHz}$) away from a scatterer, a modest $2\times$ sub-wavelength feature ($\kappa_x = 2 k_0$) is attenuated by $\exp(-2.0 \times \sqrt{3} \times 51.35) = e^{-177.9} \approx 5.5 \times 10^{-78}$ (**$-1545\text{ dB}$**), vanishing hundreds of orders of magnitude below the Johnson–Nyquist thermal floor ([Monograph 07](07-electromagnetism-scattering-and-noise-physics.md) Section 5)! This exponential tail is the exact wave-equation origin of the **exponential singular value decay** $\sigma_n(\mathcal{G}) \sim e^{-\gamma n}$ of the compact Green's operator proven in [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md) Section 4.1.
2. **Coherent Diffraction Bounds vs. Incoherent RTI Reality:** By Nyquist–Rayleigh bandwidth $\Delta r_{\min} = \pi / K_{\max}$ (Table 3), *even an idealized phase-coherent continuous array* cannot beat $\lambda_0/4 \approx 3.1\text{ cm}$ at $2.45\text{ GHz}$ (or $0.354\,\lambda_0 \approx 4.3\text{ cm}$ in transmission-only geometry).
3. **Loss of Phase and Finite Link Sampling in Commodity Mesh RTI:** Commodity ESP32 nodes do **not** share a phase-locked local oscillator across the room perimeter ([Monograph 03](03-wifi-csi-hardware-and-impairments.md)), so inter-node measurements discard absolute carrier phase and retain only **scalar received power / amplitude** across $M = N(N-1)/2$ discrete links. Discarding phase collapses the coherent wavefield inversion onto incoherent Fresnel-zone shadowing tomography, where resolution is governed no longer by $\lambda_0/4$, but by the **First-Fresnel-Zone diameter** $2 r_{F1} = \sqrt{\lambda_0 d}$ ($\approx 0.78\text{ m}$ at midpoint of a $5\text{ m}$ link at $2.45\text{ GHz}$) and the **perimeter node spacing** $\Delta s = \text{Perimeter}/N$!

| Sensing Regime | Coherent Phase? | $K$-Space Support | Theoretical Resolution Limit | Value @ $2.45\text{ GHz}$ | Value @ $5.20\text{ GHz}$ | Commodity ESP32 Achievable? |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| Full $360^\circ$ Coherent Diffraction Tomography | Yes | $\lVert\mathbf{K}\rVert \le 2 k_0$ | $\lambda_0 / 4$ | $3.06\text{ cm}$ | $1.44\text{ cm}$ | No (no distributed LO coherence) |
| Transmission-Only Coherent Tomography | Yes | $\lVert\mathbf{K}\rVert \le \sqrt{2} k_0$ | $\lambda_0 / (2\sqrt{2})$ | $4.33\text{ cm}$ | $2.04\text{ cm}$ | No |
| One-Sided Coherent Aperture (Rayleigh) | Yes | $\lvert K_x\rvert \le k_0$ | $\lambda_0 / 2$ | $6.12\text{ cm}$ | $2.88\text{ cm}$ | No |
| **Incoherent Multi-Node Mesh RTI ($N=12$, $6\times 5\text{ m}$)** | **No (RSSI / CSI amp)** | **Fresnel-smoothed projections** | **$\sim 0.35\text{--}0.60\text{ m}$ (centroid RMSE $0.15\text{--}0.40\text{ m}$)** | **$\sim 0.35\text{--}0.60\text{ m}$** | **$\sim 0.25\text{--}0.45\text{ m}$** | **Yes (Wilson–Patwari RTI / VRTI / cdRTI)** |

*Table 3: Fundamental resolution hierarchy from exact coherent wave-equation Ewald bounds to incoherent perimeter-mesh RTI.*

---

## 3. Wilson–Patwari Radio Tomographic Imaging (RTI) & Gaussian-Process Dual Inversion

Given that commodity wireless nodes measure scalar link power perturbations across $M = \binom{N}{2} = N(N-1)/2$ undirected links connecting $N$ perimeter transceivers, Wilson & Patwari (2010) formulated **Radio Tomographic Imaging (RTI)** as a regularized linear Bayesian inverse problem on a discretized 2D spatial grid of $P = n_x n_y$ voxels. Below we derive the exact mathematical machinery implemented verbatim in SeeFi's pure-Rust solver [`crates/seefi-core/src/rti.rs`](../../crates/seefi-core/src/rti.rs).

### 3.1 Forward Attenuation Model and Elliptical First-Fresnel-Zone Weights

Let $P_\ell(t)$ (in $\text{dBm}$) denote the received power on link $\ell = (a_\ell, b_\ell)$ at time $t$, and let $P_{\ell,\text{base}}$ denote its quiet static baseline (including path loss, antenna gains, and static wall attenuation such as the $-3.16\text{ dB}$ drywall partition). Define the **shadowing loss perturbation** (positive when a scatterer attenuates the link):

$$
\Delta y_\ell(t) \equiv P_{\ell,\text{base}} - P_\ell(t) \qquad [\text{dB}], \qquad \ell = 1, \dots, M.
$$

Under the linearized RTI forward model, $\Delta\mathbf{y} \in \mathbb{R}^M$ is a weighted spatial integral of the unknown specific attenuation perturbation field $\mathbf{x} \in \mathbb{R}^P$ (in $\text{dB/m}$) plus additive measurement and multipath-modeling noise $\mathbf{n} \in \mathbb{R}^M$:

$$
\Delta\mathbf{y} = \mathbf{W}\mathbf{x} + \mathbf{n}, \qquad \mathbf{W} \in \mathbb{R}^{M \times P}, \qquad \mathbf{n} \sim \mathcal{N}\!\left(\mathbf{0},\, \sigma_n^2 \mathbf{I}_M\right).
$$

For link $\ell$ of Euclidean length $d_\ell = \|\mathbf{p}_{b_\ell} - \mathbf{p}_{a_\ell}\|_2$ and voxel $j$ at center $\mathbf{r}_j = (x_j, y_j)$, define the **bistatic excess path length**:

$$
e_{\ell, j} \equiv \|\mathbf{r}_j - \mathbf{p}_{a_\ell}\|_2 + \|\mathbf{r}_j - \mathbf{p}_{b_\ell}\|_2 - d_\ell \ge 0.
$$

The level set $e_{\ell, j} = \lambda_{\text{ex}}$ defines an ellipse with foci at $\mathbf{p}_{a_\ell}$ and $\mathbf{p}_{b_\ell}$, semi-major axis $a_{\text{ex}} = \frac{1}{2}(d_\ell + \lambda_{\text{ex}})$, and **semi-minor axis (maximum half-width at midpoint)**:

$$
b_{\text{ex}} = \frac{1}{2}\sqrt{\lambda_{\text{ex}}^2 + 2 d_\ell \lambda_{\text{ex}}}.
$$

Compare the original Wilson & Patwari (2010) uniform-ellipse weight against SeeFi's linearly tapered, path-length-normalized weight in [`crates/seefi-core/src/rti.rs`](../../crates/seefi-core/src/rti.rs) (`RtiSolver::build`):

1. **Wilson–Patwari (2010) uniform ellipse:** $w_{\ell,j}^{\text{WP}} = \frac{1}{\sqrt{d_\ell}}\,\mathbf{1}\!\left[e_{\ell,j} < \lambda_{\text{ex}}\right]$.
2. **SeeFi tapered path-normalized kernel (`rti.rs`):**
   $$
   w_{\ell, j}^{\text{raw}} = \frac{1}{\sqrt{d_\ell}}\left(1 - 0.45\,\frac{e_{\ell, j}}{\lambda_{\text{ex}}}\right)\mathbf{1}\!\left[e_{\ell, j} < \lambda_{\text{ex}}\right], \qquad W_{\ell, j} = \frac{d_\ell}{\sum_{k=1}^{P} w_{\ell, k}^{\text{raw}}}\, w_{\ell, j}^{\text{raw}}.
   $$

Three engineering details in `rti.rs` merit explicit physics verification:

- **Physical unit consistency:** Normalizing each row so $\sum_{j=1}^P W_{\ell, j} = d_\ell$ (in meters) guarantees that a uniform unit attenuation density $x_j \equiv 1\text{ dB/m}$ across the room yields $\Delta y_\ell = d_\ell\text{ dB}$, ensuring $\mathbf{x}$ carries calibrated physical units of **$\text{dB/m}$** independent of grid resolution $(n_x, n_y)$.
- **Center-weighting taper ($1 - 0.45\,e_{\ell,j}/\lambda_{\text{ex}}$):** Approximates the physical drop-off of First-Fresnel diffraction sensitivity from the LOS axis ($e=0$, weight $1.0$) toward the ellipse perimeter ($e = \lambda_{\text{ex}}$, weight $0.55$), reducing blocky edge ringing in the reconstructed field compared to a hard top-hat boxcar.
- **Worked Fresnel width in SeeFi's default $6.0 \times 5.0\text{ m}$ room (`nx = 36`, `ny = 30`, $\Delta x = \Delta y = 0.167\text{ m}$, $\lambda_{\text{ex}} = 0.14\text{ m}$):**
  - Exact physical First Fresnel zone at $2.45\text{ GHz}$ corresponds to $e_{\ell,j} = \lambda_0 / 2 = 0.0612\text{ m}$, giving midpoint radius $r_{F1} = \frac{1}{2}\sqrt{\lambda_0 d_\ell} = 0.391\text{ m}$ on a $d_\ell = 5.0\text{ m}$ link (see also [`crates/seefi-core/src/fresnel.rs`](../../crates/seefi-core/src/fresnel.rs)).
  - Setting $\lambda_{\text{ex}} = 0.14\text{ m} \approx 1.14\,\lambda_0$ expands the ellipse semi-minor axis to $b_{\text{ex}} = 0.596\text{ m}$ ($1.52\,r_{F1}$, roughly Fresnel zone $n \approx 2.3$). This deliberate broadening accommodates indoor multipath spread around the LOS axis and ensures every link ellipse spans at least $5\text{--}7$ voxels across its width without grid aliasing.

### 3.2 Spatial Covariance Prior $\mathbf{C}$: Exponential / Matérn-$\frac{1}{2}$ Random Field

Because $M = 66 \ll P = 1080$, the system $\Delta\mathbf{y} = \mathbf{W}\mathbf{x}$ is **grossly underdetermined** (rank at most $66$, leaving at least $1014$ unobservable nullspace dimensions!). Following Patwari & Agrawal (2008) and Wilson & Patwari (2010), we place a zero-mean isotropic Gaussian Process prior over the spatial field $\mathbf{x} \sim \mathcal{N}(\mathbf{0}, \mathbf{C})$ with **exponential covariance kernel**:

$$
C_{i, j} = \sigma_x^2\,\tilde{C}_{i, j} = \sigma_x^2 \exp\!\left(-\frac{\|\mathbf{r}_i - \mathbf{r}_j\|_2}{\delta_c}\right),
$$

where $\sigma_x^2$ is the prior voxel variance ($(\text{dB/m})^2$) and $\delta_c$ is the spatial correlation length (`corr_len_m = 0.85 m` in `RtiSolver::build_default`, reflecting torso-scale spatial coherence plus Fresnel smearing).

**Mathematical precision note (Matérn-$\frac{1}{2}$ vs. 1D Markov):** In 1D, the exponential kernel is the exact covariance of a first-order Markov (Ornstein–Uhlenbeck) process. In 2D ($\mathbf{r} \in \mathbb{R}^2$), $k(r) = \sigma_x^2 e^{-r/\delta_c}$ is the **Matérn covariance with smoothness parameter $\nu = \frac{1}{2}$** (Rasmussen & Williams, 2006). Its exact 2D isotropic power spectral density (via the 2D Hankel/Fourier transform) is strictly positive everywhere:

$$
S(\mathbf{K}) = \iint_{\mathbb{R}^2} \sigma_x^2 e^{-\|\mathbf{r}\|/\delta_c}\, e^{-j\mathbf{K}\cdot\mathbf{r}}\,d^2\mathbf{r} = \frac{2\pi \sigma_x^2 \delta_c^2}{\left(1 + \delta_c^2 \|\mathbf{K}\|_2^2\right)^{3/2}} > 0 \qquad \forall\,\mathbf{K} \in \mathbb{R}^2.
$$

By **Bochner's Theorem**, strict positivity of $S(\mathbf{K})$ guarantees that $\mathbf{C}$ is **strictly symmetric positive definite ($\mathbf{C} \succ 0$)** for any set of distinct voxel centers in $\mathbb{R}^2$, and acts in spatial-frequency space as a smooth isotropic low-pass penalty scaling as $\|\mathbf{K}\|_2^3$ at high wavenumbers—suppressing checkerboard pixel noise without over-smoothing real scatterer peaks.

*(Implementation audit of `rti.rs`: when forming $\mathbf{B} = \tilde{\mathbf{C}}\mathbf{W}^T$, `rti.rs` truncates kernel evaluations at $\|\mathbf{r}_j - \mathbf{r}_k\|_2 \ge 4.5\,\delta_c = 3.825\text{ m}$, where $e^{-4.5} = 0.0111$. A hard radial cutoff can in theory introduce tiny negative spectral ripples on the order of $10^{-2}$ in $\tilde{\mathbf{C}}$, which is why the diagonal Tikhonov loading $+\alpha\mathbf{I}_M$ with $\alpha = 0.22$ and the strict positive-definiteness guard `sum <= 1e-12` inside `cholesky_lower` are essential—guaranteeing $\mathbf{A} \succ 0$ numerically.)*

### 3.3 Full Derivation of the Tikhonov–MAP Objective and Exact Representer Theorem Dual Form

Under the Gaussian likelihood $\Delta\mathbf{y} \mid \mathbf{x} \sim \mathcal{N}(\mathbf{W}\mathbf{x}, \sigma_n^2 \mathbf{I}_M)$ and Gaussian prior $\mathbf{x} \sim \mathcal{N}(\mathbf{0}, \mathbf{C})$, Bayes' rule gives the negative log-posterior (equivalently, the generalized Tikhonov functional):

$$
J(\mathbf{x}) = \frac{1}{2\sigma_n^2}\|\Delta\mathbf{y} - \mathbf{W}\mathbf{x}\|_2^2 + \frac{1}{2}\mathbf{x}^T \mathbf{C}^{-1}\mathbf{x}.
$$

Because $J(\mathbf{x})$ is strictly convex ($\nabla^2 J = \sigma_n^{-2}\mathbf{W}^T\mathbf{W} + \mathbf{C}^{-1} \succ 0$), the unique global MAP (and minimum mean-square error, MMSE) estimator satisfies $\nabla_{\mathbf{x}} J(\hat{\mathbf{x}}) = \mathbf{0}$:

$$
\left(\mathbf{W}^T\mathbf{W} + \sigma_n^2 \mathbf{C}^{-1}\right)\hat{\mathbf{x}} = \mathbf{W}^T\Delta\mathbf{y} \quad \Longrightarrow \quad \hat{\mathbf{x}}_{\text{primal}} = \left(\mathbf{W}^T\mathbf{W} + \sigma_n^2 \mathbf{C}^{-1}\right)^{-1}\mathbf{W}^T\Delta\mathbf{y}.
$$

Directly solving this **primal** system is wasteful and numerically treacherous: it requires explicitly forming and inverting the dense $P \times P$ matrix $\mathbf{C}$ (for $P = 1080$, $1080^2 \approx 1.17 \times 10^6$ entries, and $\frac{1}{3}P^3 \approx 4.20 \times 10^8$ flops for Cholesky).

**Theorem 3.1 (Exact Push-Through / Representer Dual Form).** *For any $\mathbf{W} \in \mathbb{R}^{M \times P}$, $\mathbf{C} = \sigma_x^2 \tilde{\mathbf{C}} \succ 0$, and $\alpha \equiv \sigma_n^2 / \sigma_x^2 > 0$, the primal MAP estimator equals the exact $M \times M$ dual estimator:*

$$
\hat{\mathbf{x}} = \tilde{\mathbf{C}}\mathbf{W}^T\left(\mathbf{W}\tilde{\mathbf{C}}\mathbf{W}^T + \alpha\mathbf{I}_M\right)^{-1}\Delta\mathbf{y} \equiv \mathbf{\Pi}\,\Delta\mathbf{y}.
$$

**Proof.** Multiply out the operator identity directly:

$$
\left(\mathbf{W}^T\mathbf{W} + \alpha \tilde{\mathbf{C}}^{-1}\right)\tilde{\mathbf{C}}\mathbf{W}^T = \mathbf{W}^T\mathbf{W}\tilde{\mathbf{C}}\mathbf{W}^T + \alpha\mathbf{W}^T = \mathbf{W}^T\left(\mathbf{W}\tilde{\mathbf{C}}\mathbf{W}^T + \alpha\mathbf{I}_M\right).
$$

Both $\mathbf{W}^T\mathbf{W} + \alpha\tilde{\mathbf{C}}^{-1} \succ 0$ and $\mathbf{A} \equiv \mathbf{W}\tilde{\mathbf{C}}\mathbf{W}^T + \alpha\mathbf{I}_M \succ 0$ are strictly symmetric positive definite and therefore invertible. Left-multiplying by $(\mathbf{W}^T\mathbf{W} + \alpha\tilde{\mathbf{C}}^{-1})^{-1}$ and right-multiplying by $\mathbf{A}^{-1}$ yields

$$
\left(\mathbf{W}^T\mathbf{W} + \alpha\tilde{\mathbf{C}}^{-1}\right)^{-1}\mathbf{W}^T = \tilde{\mathbf{C}}\mathbf{W}^T\left(\mathbf{W}\tilde{\mathbf{C}}\mathbf{W}^T + \alpha\mathbf{I}_M\right)^{-1} = \mathbf{\Pi}. \qquad \square
$$

From the **Representer Theorem** perspective of reproducing kernel Hilbert spaces (RKHS), this states that the optimal attenuation field $\hat{\mathbf{x}} = \tilde{\mathbf{C}}\mathbf{W}^T \boldsymbol{\beta}$ (with dual coefficients $\boldsymbol{\beta} = \mathbf{A}^{-1}\Delta\mathbf{y} \in \mathbb{R}^M$) lies strictly in the **$M$-dimensional subspace spanned by the covariance-smoothed link ellipses** $\{\tilde{\mathbf{C}}\mathbf{w}_\ell\}_{\ell=1}^M$!

**Direct computational impact in `crates/seefi-core/src/rti.rs` ($P = 1080$, $M = 66$):**

| Operation | Primal $P \times P$ Formulation | Dual $M \times M$ Formulation (`rti.rs`) | Speedup / Memory Win |
| :--- | :---: | :---: | :---: |
| Materialize dense $\mathbf{C}$ | $P^2 = 1.17 \times 10^6$ `f64` ($9.33\text{ MB}$) | **Never materialized!** $\mathbf{B} = \tilde{\mathbf{C}}\mathbf{W}^T$ computed directly over sparse nonzero link pixels ($P \times M = 71,280$ `f64`, $570\text{ KB}$) | **$16.4\times$ less RAM** |
| Cholesky factorization | $\frac{1}{3} P^3 = 4.20 \times 10^8$ flops | $\frac{1}{3} M^3 = 9.58 \times 10^4$ flops (`cholesky_lower` on `66 × 66`) | **$4,380\times$ fewer flops** |
| Precompute $\mathbf{\Pi} = \mathbf{B}\mathbf{A}^{-1}$ | Requires full $P \times P$ inverse | $P$ forward/backward solves against `66 × 66` $\mathbf{L}$ ($2 P M^2 = 9.4 \times 10^6$ flops, $< 5\text{ ms}$ once at startup) | Sub-5 ms pure-Rust init |
| Real-time frame update $\hat{\mathbf{x}} = \mathbf{\Pi}\Delta\mathbf{y}$ | Same $P \times M$ matvec | Single $1080 \times 66$ dense dot-product loop ($71,280$ FMAs, **$\sim 25\text{--}80\,\mu\text{s}$** on 1 CPU core) | **$> 10,000\text{ Hz}$ solver throughput** |

### 3.4 Exact Pixel-Wise Posterior Variance $\operatorname{Var}(x_j \mid \Delta\mathbf{y})$

Because $(\mathbf{x}, \Delta\mathbf{y})$ are jointly Gaussian, the exact posterior distribution is $\mathbf{x} \mid \Delta\mathbf{y} \sim \mathcal{N}(\hat{\mathbf{x}}, \mathbf{\Sigma}_{\text{post}})$. Applying the **Matrix Inversion Lemma (Woodbury identity)** to the posterior precision matrix $\mathbf{\Sigma}_{\text{post}}^{-1} = \mathbf{C}^{-1} + \sigma_n^{-2}\mathbf{W}^T\mathbf{W}$ yields

$$
\mathbf{\Sigma}_{\text{post}} = \left(\mathbf{C}^{-1} + \frac{1}{\sigma_n^2}\mathbf{W}^T\mathbf{W}\right)^{-1} = \mathbf{C} - \mathbf{C}\mathbf{W}^T\left(\mathbf{W}\mathbf{C}\mathbf{W}^T + \sigma_n^2\mathbf{I}_M\right)^{-1}\mathbf{W}\mathbf{C}.
$$

Factoring out the prior variance $\sigma_x^2$ (with $\mathbf{B} = \tilde{\mathbf{C}}\mathbf{W}^T$ and $\mathbf{A} = \mathbf{W}\mathbf{B} + \alpha\mathbf{I}_M$), the exact **normalized posterior variance** of pixel $j$ is simply its diagonal entry:

$$
\frac{\operatorname{Var}(x_j \mid \Delta\mathbf{y})}{\sigma_x^2} = \tilde{C}_{j, j} - \mathbf{b}_j^T \mathbf{A}^{-1} \mathbf{b}_j = 1 - \mathbf{b}_j^T \boldsymbol{\pi}_j,
$$

where $\mathbf{b}_j^T \in \mathbb{R}^{1 \times M}$ is row $j$ of $\mathbf{B}$ and $\boldsymbol{\pi}_j = \mathbf{A}^{-1}\mathbf{b}_j$ is row $j$ of the linear reconstruction matrix $\mathbf{\Pi}$! Remarkably, `rti.rs` computes this exact Bayesian uncertainty **for free** in a single inner product `explained_var += cw_t[j * m + li] * sol[li]` inside the precomputation loop (`rti.rs`, lines 313–319):

- **Densely crossed room center:** Many independent link ellipses intersect pixel $j$, so $\mathbf{b}_j^T\mathbf{A}^{-1}\mathbf{b}_j \to 1$ (bounded below by $\alpha$), shrinking $\sigma_{\text{post}}(j)$ toward its lower floor and tightening the honest $90\%$ spatial uncertainty ring `unc_r = (0.28 + 0.42 * std_here).clamp(0.28, 0.85)`.
- **Unlinked corners / behind sparse perimeter gaps:** Few or zero links traverse pixel $j$, so $\mathbf{b}_j \approx \mathbf{0} \implies \operatorname{Var}(x_j \mid \Delta\mathbf{y}) \to \sigma_x^2$ (`posterior_std -> 1.0`). The solver honestly widens the uncertainty ring where geometric link coverage degrades, rather than faking uniform pinpoint accuracy across the entire room!

*Note on Gaussian-process posterior variance:* Observe that $\mathbf{\Sigma}_{\text{post}}$ depends only on the **mesh geometry $\mathbf{W}$, prior $\mathbf{C}$, and noise ratio $\alpha$**, not on the realized measurement vector $\Delta\mathbf{y}$. When a link drops out in real hardware, $\mathbf{W}$ changes dynamically to $\mathbf{W}_{\mathcal{O}}$—which must trigger an update of $\mathbf{\Sigma}_{\text{post}}$ (Section 5.4).

### 3.5 Model Resolution Matrix $\mathbf{R} = \mathbf{\Pi}\mathbf{W}$, Point Spread Functions, and Effective Degrees of Freedom

Substituting the true forward measurement $\Delta\mathbf{y} = \mathbf{W}\mathbf{x}_{\text{true}} + \mathbf{n}$ into $\hat{\mathbf{x}} = \mathbf{\Pi}\Delta\mathbf{y}$ exposes the exact bias–variance anatomy of RTI (Menke, 2018; Backus & Gilbert, 1968):

$$
\hat{\mathbf{x}} = \underbrace{\mathbf{\Pi}\mathbf{W}}_{\mathbf{R}}\,\mathbf{x}_{\text{true}} + \underbrace{\mathbf{\Pi}\mathbf{n}}_{\text{propagated noise}}, \qquad \mathbf{R} \equiv \mathbf{\Pi}\mathbf{W} = \tilde{\mathbf{C}}\mathbf{W}^T\left(\mathbf{W}\tilde{\mathbf{C}}\mathbf{W}^T + \alpha\mathbf{I}_M\right)^{-1}\mathbf{W} \in \mathbb{R}^{P \times P}.
$$

$\mathbf{R}$ is the **Model Resolution Matrix**:

- **Perfect recovery requires $\mathbf{R} = \mathbf{I}_P$**, which is algebraically impossible whenever $M < P$ because $\operatorname{rank}(\mathbf{R}) \le \operatorname{rank}(\mathbf{W}) \le M$.
- **Column $k$ of $\mathbf{R}$** ($\mathbf{r}_{\cdot, k} = \mathbf{R}\mathbf{e}_k$) is the exact **spatial Point Spread Function (PSF)** produced by a unit point scatterer at pixel $k$—revealing both the blurring FWHM ($\sim 0.4\text{--}0.7\text{ m}$) and star-shaped **tomographic streak sidelobes** aligned along the intersecting link angles!
- **Row $j$ of $\mathbf{R}$** ($\mathbf{r}_{j, \cdot}^T$) is the **Backus–Gilbert averaging kernel** telling us which true room locations leak into pixel $j$'s reconstructed amplitude.
- **Effective Degrees of Freedom ($\text{df}_{\text{eff}}$):** Using cyclic invariance of the trace ($\operatorname{tr}(\mathbf{X}\mathbf{Y}) = \operatorname{tr}(\mathbf{Y}\mathbf{X})$) and letting $\{\lambda_i\}_{i=1}^M$ be the eigenvalues of the $M \times M$ symmetric positive semi-definite link Gram matrix $\mathbf{G} \equiv \mathbf{W}\tilde{\mathbf{C}}\mathbf{W}^T$:

$$
\text{df}_{\text{eff}} \equiv \operatorname{tr}(\mathbf{R}) = \operatorname{tr}\!\left(\mathbf{G}(\mathbf{G} + \alpha\mathbf{I}_M)^{-1}\right) = \sum_{i=1}^{M} \frac{\lambda_i}{\lambda_i + \alpha} < M.
$$

Look at the stark epistemic clarity of that single equation:
- On SeeFi's $36 \times 30 = 1080$-pixel grid with $N = 12$ nodes ($M = 66$ links), **at most $66$ orthogonal spatial modes exist in the entire room**, and once Tikhonov damping $\alpha = 0.22$ attenuates weakly observed high-frequency link-difference modes ($\lambda_i \ll \alpha$), the effective number of independent resolvable spatial degrees of freedom $\text{df}_{\text{eff}}$ is strictly smaller than $66$—roughly **20 to 40 independent spatial cells** across a $30\text{ m}^2$ room (consistent with $\sim 0.8\text{--}1.5\text{ m}^2$ per independent resolution patch, i.e., $\sim 0.9\text{--}1.2\text{ m}$ two-target separation, matching `rti.rs`'s $0.95\text{ m}$ non-maximum suppression radius!).
- **Why `seefi rti-verify` gets `0.110 m` centroid error without violating the resolution limit:** A *centroid localization error* for an isolated, high-SNR blob can easily be $3\text{--}5\times$ smaller than the Rayleigh/Fresnel **two-target resolution** FWHM (exactly analogous to sub-pixel star centroiding in astrometry!). Furthermore, `seefi rti-verify` evaluates the solver on **synthetic** link deltas generated from the matched forward operator $\mathbf{W}$ plus Gaussian noise (`0.18 dB` unobstructed, `0.24 dB` wall-crossing)—testing algebraic correctness and noise stability, **never** physical multipath non-idealities. Real indoor rooms exhibit multipath fading that breaks the positive-only shadowing assumption—the subject of Section 4.

---

## 4. Shadowing RTI vs. VRTI vs. Channel-Diverse / Subcarrier RTI & Nonlinear Extensions

In an anechoic chamber, blocking the line of sight strictly decreases received power ($\Delta y_\ell > 0$). Inside a real furnished room with drywall, floors, ceilings, and appliances, **blocking the line of sight can make the received Wi-Fi signal get STRONGER**. Failing to model this multipath interference physics is the single most common reason laboratory RTI implementations work in simulation and fail on real radios.

### 4.1 Exact Phasor Physics of Negative Shadowing (Constructive Fading)

Model the narrowband complex baseband voltage on a single static Wi-Fi link $\ell$ at carrier frequency $f_c$ as the vector sum of the direct Line-of-Sight (LOS) phasor $V_{\text{LOS}}$ and the aggregate static Non-Line-of-Sight (NLOS) multipath phasor $V_{\text{MP}}$ (Wilson & Patwari, 2012; Kaltiokallio, Bocca, & Patwari, 2012):

$$
V_0 = V_{\text{LOS}} + V_{\text{MP}} = A_L e^{j\phi_L} + A_M e^{j\phi_M}, \qquad |V_0|^2 = A_L^2 + A_M^2 + 2 A_L A_M \cos(\Delta\phi),
$$

where $\Delta\phi \equiv \phi_M - \phi_L$ is the relative multipath phase determined by the static room geometry and carrier wavelength.

Now suppose a human torso crosses the LOS First Fresnel Zone, attenuating the direct path amplitude by shadowing fraction $\eta \in (0, 1]$ while leaving the off-axis wall/ceiling multipath $V_{\text{MP}}$ approximately intact:

$$
V(t) = (1 - \eta) V_{\text{LOS}} + V_{\text{MP}}, \qquad |V(t)|^2 = (1 - \eta)^2 A_L^2 + A_M^2 + 2(1 - \eta) A_L A_M \cos(\Delta\phi).
$$

Differentiating $|V(t)|^2$ with respect to shadowing fraction $\eta$ at $\eta = 0$ reveals the **exact sign-reversal condition**:

$$
\left.\frac{\partial |V|^2}{\partial \eta}\right|_{\eta=0} = -2 A_L \left(A_L + A_M \cos\Delta\phi\right).
$$

- **Anti-Fade Regime ($\cos\Delta\phi > -A_L / A_M$, especially $\Delta\phi \approx 0$):** $\partial |V|^2 / \partial\eta < 0$. Blocking the LOS decreases received power monotonically ($\Delta y_\ell = P_{\text{base}} - P(t) > 0$, normal positive shadowing).
- **Deep-Fade Regime ($\cos\Delta\phi < -A_L / A_M$, i.e., $A_M \approx A_L$ and $\Delta\phi \approx \pi$):** $\partial |V|^2 / \partial\eta > 0$! Because $V_{\text{LOS}}$ and $V_{\text{MP}}$ were destructively cancelling each other in the empty room, **attenuating $V_{\text{LOS}}$ removes the cancelling vector and boosts total received power ($\Delta y_\ell < 0$, negative shadowing!)**.

**Worked Numerical Demonstration ($A_L = 1.00$, $A_M = 0.85$, $60\%$ LOS attenuation $\eta = 0.60 \implies A_L' = 0.40$):**

1. **Constructive ("Anti-Fade") Link ($\Delta\phi = 15^\circ$):**
   - Quiet baseline power: $|V_0|^2 = 1.00^2 + 0.85^2 + 2(1.00)(0.85)\cos 15^\circ = 3.365$ ($+5.27\text{ dB}$ above LOS alone).
   - Shadowed power: $|V(t)|^2 = 0.40^2 + 0.85^2 + 2(0.40)(0.85)\cos 15^\circ = 1.539$ ($+1.87\text{ dB}$).
   - Measured shadowing delta: **$\Delta y_\ell = +3.40\text{ dB}$** (clean positive shadowing!).
2. **Destructive ("Deep-Fade") Link ($\Delta\phi = 175^\circ$):**
   - Quiet baseline power: $|V_0|^2 = 1.00^2 + 0.85^2 + 2(1.00)(0.85)\cos 175^\circ = 0.0290$ (**$-15.38\text{ dB}$ deep fade**).
   - Shadowed power: $|V(t)|^2 = 0.40^2 + 0.85^2 + 2(0.40)(0.85)\cos 175^\circ = 0.2051$ ($-6.88\text{ dB}$).
   - Measured shadowing delta: **$\Delta y_\ell = -8.50\text{ dB}$** (received power **JUMPS UP by $+8.50\text{ dB}$** when the person blocks the link!).

```text
   ANTI-FADE LINK (Delta_phi = 15 deg)          DEEP-FADE LINK (Delta_phi = 175 deg)
   -----------------------------------          ------------------------------------
   Empty room:  V_LOS ──────> + V_MP ─────>     Empty room:  V_LOS ──────────>
                |V_0| = 1.83 (+5.27 dB)                      <──────── V_MP
                                                             |V_0| = 0.17 (-15.38 dB!)

   Blocked 60%: V_LOS' ──> + V_MP ─────>        Blocked 60%: V_LOS' ───>
                |V(t)| = 1.24 (+1.87 dB)                     <──────── V_MP
                                                             |V(t)| = 0.45 (-6.88 dB!)
   Result:      delta_y = +3.40 dB (DROP)       Result:      delta_y = -8.50 dB (SPIKE UP!)
```

**Why this matters directly for SeeFi's `rti.rs`:** If a single-channel link sitting in a deep fade injects $\Delta y_\ell = -8.5\text{ dB}$ into $\hat{\mathbf{x}} = \mathbf{\Pi}\Delta\mathbf{y}$, it pulls the reconstructed attenuation field sharply *negative* right where the target stands—cancelling positive votes from neighboring anti-fade links and causing `sum.max(0.0)` (`rti.rs`, line 420) to clip the true target below the detection threshold!

Wilson & Patwari (2012) and Kaltiokallio et al. (2012) formalized this diagnostic via **Fade Level** $F_\ell$:

$$
F_\ell \equiv \bar{P}_{\ell,\text{base}} - P_{\text{model}}(d_\ell) \qquad [\text{dB}],
$$

where $P_{\text{model}}(d_\ell)$ is the fitted distance path-loss trend across the mesh. Links with **high fade level ($F_\ell > 0$, anti-fade)** exhibit reliable, monotonic positive shadowing concentrated inside a *narrow* Fresnel ellipse; links with **deep negative fade level ($F_\ell < -5\text{ dB}$, deep-fade)** exhibit large erratic/negative RSS swings sensitive to scatterers *far outside* the First Fresnel Zone (because perturbing any multipath bounce shifts the delicate cancellation!).

### 4.2 Variance-Based Radio Tomographic Imaging (VRTI)

To enable through-wall tracking even in severe NLOS multipath environments where LOS shadowing disappears completely and no empty-room calibration exists, Wilson & Patwari (2011) replaced mean shadowing $\Delta y_\ell$ with the **short-window temporal variance** of link RSS:

$$
s_\ell^2(t) = \frac{1}{W_t - 1} \sum_{k=0}^{W_t - 1} \left(P_\ell[t - k] - \bar{P}_\ell(t)\right)^2 \qquad [\text{dB}^2],
$$

where $W_t$ is a sliding temporal window (typically $0.5\text{--}1.5\text{ s}$).

**Why VRTI is immune to constructive/destructive sign flips:** Differentiating log-magnitude power $P_{\text{dB}}(t) = 20\log_{10}|V(t)|$ with respect to any time-varying dynamic scattered phasor $\delta V(t)$ yields

$$
\delta P_{\text{dB}}(t) \approx 8.686\,\operatorname{Re}\!\left[\frac{\delta V(t)}{V_0}\right] \implies \operatorname{Var}\!\left(P_{\text{dB}}(t)\right) \approx \frac{75.44}{|V_0|^2}\,\operatorname{Var}\!\left(\operatorname{Re}\!\left[e^{-j\phi_0}\delta V(t)\right]\right) \ge 0.
$$

Observe two remarkable properties:
1. **Strict non-negativity:** Squaring destroys the sign ambiguity of constructive vs. destructive fading—whether motion drives RSS up or down, $s_\ell^2(t) > 0$!
2. **Deep-fade amplification ($1/|V_0|^2$):** Links sitting in deep destructive fades ($|V_0| \ll A_L$), which *poison* Shadowing RTI, become **hyper-sensitive motion amplifiers** in VRTI!

We then solve the identical dual GP inverse problem with measurement vector $\mathbf{s}^2(t) - \mathbf{s}_{\text{noise}}^2$ (subtracting static thermal variance floor) and a wider elliptical weight kernel $\mathbf{W}_{\text{VRTI}}$ ($\lambda_{\text{ex, VRTI}} \approx 2\text{--}3\,\lambda_{\text{ex, SRTI}}$ to capture off-LOS multipath perturbation).

**Fundamental trade-offs of VRTI:**
- *Strengths:* **Zero empty-room calibration required**; thrives through thick walls and cluttered NLOS spaces where Shadowing RTI collapses.
- *Limitations:*
  1. **Total blindness to stationary targets:** The instant a person stops moving, $\delta V(t) = 0 \implies s_\ell^2(t) \to \sigma_n^2$, erasing the target completely (the multi-node analog of the stillness-vs.-emptiness non-identifiability theorem in [Monograph 04](04-statistical-detection-and-evaluation.md)).
  2. **Non-Gaussian $\chi^2_{W_t - 1}$ measurement noise:** Sample variances are positively skewed with variance proportional to $(s_\ell^2)^2 / (W_t - 1)$, slightly inflating false-hotspot tails unless variance-stabilized via $\sqrt{s_\ell^2}$ or $\log(s_\ell^2)$ transforms.
  3. **Coarser resolution:** Because deep-fade links react to scatterers outside the First Fresnel Zone, VRTI PSFs are typically $1.3\text{--}1.8\times$ wider than anti-fade Shadowing RTI.

### 4.3 Channel-Diverse RTI (cdRTI) and Subcarrier-Diverse CSI-RTI

Can we preserve **stationary-target visibility** (Shadowing RTI) *without* succumbing to deep-fade negative shadowing? Yes—by exploiting **frequency diversity** across bandwidths wider than the indoor coherence bandwidth $B_c \approx \frac{1}{5\tau_{\text{rms}}}$ (typically $B_c \approx 4\text{--}10\text{ MHz}$ for indoor $\tau_{\text{rms}} \approx 20\text{--}50\text{ ns}$; [Monograph 01](01-rf-channel-physics-and-inverse-limits.md)).

Because the relative multipath phase rotates linearly with carrier frequency as $\Delta\phi(f) = \Delta\phi_0 - 2\pi f \Delta\tau$, a link that sits in a catastrophic deep fade ($\Delta\phi \approx \pi$) on Wi-Fi Channel 1 ($2412\text{ MHz}$) will almost certainly sit in a clean anti-fade ($\Delta\phi \approx 0$) on Channel 6 ($2437\text{ MHz}$) or Channel 11 ($2462\text{ MHz}$, where $\Delta f = 50\text{ MHz} \implies \Delta\phi$ rotates by $2\pi \times 50\text{ MHz} \times 30\text{ ns} = 3\pi\text{ rad}$!).

Two distinct diversity architectures exist:

1. **Multi-Channel Fade-Level-Weighted RTI (cdRTI; Kaltiokallio et al., 2012):**
   Each link $\ell$ is measured across $C$ channels (e.g., $C = 3$ non-overlapping $2.4\text{ GHz}$ channels or $C = 4\text{--}8$ uncongested $5\text{ GHz}$ UNII channels). During baseline calibration, each link-channel pair $(\ell, c)$ is scored by its Fade Level $F_{\ell, c}$. At runtime, either:
   - **Top-$K$ Anti-Fade Combining:** Combine only the $K$ highest-$F_{\ell, c}$ channels per link (dropping deep-fade channels cleanly before inversion), yielding a combined positive-shadowing delta $\Delta \tilde{y}_\ell = \sum_{c \in \mathcal{A}_\ell} u_{\ell, c}\Delta y_{\ell, c}$ ($\sum u_{\ell,c} = 1$), or
   - **Heteroscedastic Generalized Least Squares (GLS):** Stack all $M C$ link-channel measurements with an explicit diagonal noise-variance matrix $\mathbf{R}_n = \operatorname{diag}(\sigma_{n,\ell,c}^2)$ whose entries inflate exponentially for deep-fade channels ($\sigma_{n,\ell,c}^2 \propto \exp(-\gamma_F F_{\ell, c})$), replacing $\alpha\mathbf{I}_M$ in the dual solver with $\sigma_x^{-2}\mathbf{R}_n$:
     $$
     \hat{\mathbf{x}}_{\text{GLS}} = \tilde{\mathbf{C}}\mathbf{W}_{\text{stack}}^T \left(\mathbf{W}_{\text{stack}}\tilde{\mathbf{C}}\mathbf{W}_{\text{stack}}^T + \sigma_x^{-2}\mathbf{R}_n\right)^{-1}\Delta\mathbf{y}_{\text{stack}}.
     $$
     Empirical studies (Kaltiokallio et al., 2012) show cdRTI cuts through-wall localization RMSE by **$2\text{--}3\times$** over single-channel RSSI RTI while retaining stationary-target sensitivity!

2. **Single-Channel OFDM Subcarrier-Diverse CSI-RTI (ESP32-S3 / ESP32-C5 Advantage):**
   A single $20\text{ MHz}$ Wi-Fi packet already spans $2\text{--}5\times$ the indoor coherence bandwidth across $K_{\text{sc}} = 52$ (HT20 on ESP32-S3) to $K_{\text{sc}} = 242$ (HE20 on ESP32-C5) active OFDM subcarriers! Computing the **per-subcarrier fade level** $F_{\ell, k} = 20\log_{10}|H_{\ell, k}^{\text{cal}}| - \operatorname{median}_k(20\log_{10}|H_{\ell, k}^{\text{cal}}|)$ lets a mesh select anti-fade subcarriers *inside a single packet without ever paying PLL channel-hopping latency*!

   > **Critical Hardware Pitfall — ESP32 AGC De-Embedding ([Monograph 03](03-wifi-csi-hardware-and-impairments.md)):** Raw ESP32 CSI magnitudes $|H_{\ell, k}|$ are scaled by the chip's discrete Automatic Gain Control (`agc_gain`) and FFT scaling (`fft_gain`). If you simply take raw $|H_{\ell, k}|$ without removing AGC gain, a real $-6\text{ dB}$ human shadow triggers a $+6\text{ dB}$ LNA gain bump that *erases the shadowing delta*! On ESP32-S3/C5, absolute per-subcarrier received power (in $\text{dBm}$ up to a fixed per-node calibration constant) must be reconstructed by anchoring the normalized CSI power spectrum to the packet's calibrated total RSSI (or de-embedding explicit `agc_gain` + `fft_gain`):

$$
\hat{P}_{\ell, k}(t) = \text{RSSI}_\ell(t) + 10\log_{10}\!\left(\frac{|H_{\ell, k}(t)|^2}{\frac{1}{K_{\text{sc}}}\sum_{m=1}^{K_{\text{sc}}} |H_{\ell, m}(t)|^2}\right) \qquad [\text{dBm}].
$$

   This single formula simultaneously removes common-mode `fft_gain` jitter, restores true absolute shadowing attenuation via calibrated RSSI, and preserves full $20\text{ MHz}$ frequency-selective fade diversity across every subcarrier!

### 4.4 Nonlinear, Sparse, and Subspace Extensions (and Their Epistemic Traps)

When the room contains only $1\text{--}3$ localized scatterers, quadratic $\ell_2$ Tikhonov regularization ($\frac{1}{2}\mathbf{x}^T\mathbf{C}^{-1}\mathbf{x}$) inevitably smears energy along link ellipses (blurring peaks and producing low-amplitude background ripples). Three advanced solvers address this—each with crisp mathematical guarantees and failure modes:

1. **Non-Negative $\ell_1$-Sparse RTI via FISTA (Beck & Teboulle, 2009):**
   $$
   \hat{\mathbf{x}}_{\ell_1} = \arg\min_{\mathbf{x} \ge \mathbf{0}} \left\{ \frac{1}{2}\|\Delta\mathbf{y} - \mathbf{W}\mathbf{x}\|_2^2 + \lambda_1 \|\mathbf{x}\|_1 \right\}.
   $$
   With Lipschitz constant $L = \|\mathbf{W}\|_2^2 = \lambda_{\max}(\mathbf{W}\mathbf{W}^T)$ and Nesterov momentum $t_{k+1} = \frac{1 + \sqrt{1 + 4 t_k^2}}{2}$, $\mathbf{z}^{(k)} = \mathbf{x}^{(k)} + \frac{t_k - 1}{t_{k+1}}(\mathbf{x}^{(k)} - \mathbf{x}^{(k-1)})$, each pure-Rust iteration takes only two sparse matrix-vector products:
   $$
   \mathbf{x}^{(k+1)} = \max\!\left(\mathbf{0},\ \mathbf{z}^{(k)} - \frac{1}{L}\mathbf{W}^T\left(\mathbf{W}\mathbf{z}^{(k)} - \Delta\mathbf{y}\right) - \frac{\lambda_1}{L}\mathbf{1}\right).
   $$
   **Epistemic warning (linking to [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md) Section 3):** Compressed-sensing recovery guarantees require the sensing matrix $\mathbf{W}$ to satisfy the Restricted Isometry Property (RIP) or low mutual coherence $\mu(\mathbf{W}) = \max_{i \neq j} \frac{|\langle \mathbf{w}_i, \mathbf{w}_j\rangle|}{\|\mathbf{w}_i\|_2 \|\mathbf{w}_j\|_2}$. Because adjacent $16.7\text{ cm}$ pixels share nearly identical link ellipses ($b_{\text{ex}} \approx 60\text{ cm}$), **RTI columns are extremely coherent ($\mu(\mathbf{W}) \approx 0.85\text{--}0.98$)!** Under high coherence, aggressive $\ell_1$ minimization can snap diffuse multipath clutter into a razor-sharp **pinpoint hallucination** with zero visual uncertainty—violating SeeFi's honest-instrument ethos unless paired with explicit GP uncertainty bands!

2. **Total Variation (TV) RTI (Chambolle & Pock, 2011):**
   Replaces $\|\mathbf{x}\|_1$ with the isotropic discrete gradient norm $\lambda_{\text{TV}}\sum_j \sqrt{(\nabla_x x)_j^2 + (\nabla_y x)_j^2}$, favoring piecewise-constant compact blobs with sharp boundaries over spiky point masses. Solved cleanly in pure Rust via primal-dual Chambolle–Pock iterations ($\sim 50\text{--}100$ steps, $\sim 2\text{ ms}$ on $36\times 30$), though it can exhibit "staircasing" artifacts and loses closed-form posterior variance.

3. **Subspace Variance-Based RTI (SubVRTI; Zhao & Patwari, 2011; 2015):**
   Real rooms are never truly static: HVAC vents vibrate, curtains sway, and external pedestrian traffic leaks through exterior windows, exciting a **low-rank intrinsic clutter subspace** in the link vector $\Delta\mathbf{y}(t) \in \mathbb{R}^M$. Collecting an empty-room calibration matrix $\mathbf{Y}_0 \in \mathbb{R}^{M \times T_0}$ and computing the $M \times M$ empirical link covariance $\mathbf{\Sigma}_0 = \frac{1}{T_0 - 1}\mathbf{Y}_0 \mathbf{Y}_0^T = \mathbf{U}\mathbf{\Lambda}\mathbf{U}^T$ (trivially diagonalized in pure Rust via Jacobi rotation for $M \le 120$), we partition $\mathbf{U} = [\mathbf{U}_K\ \mathbf{U}_\perp]$ where $\mathbf{U}_K \in \mathbb{R}^{M \times K}$ spans the top-$K$ background nuisance eigenmodes (selected via the **Marchenko–Pastur bulk edge** from [Monograph 06](06-mathematics-time-frequency-and-inverse-theory.md) Section 5!). Projecting live link measurements onto the orthogonal subspace

   $$
   \Delta\mathbf{y}_\perp(t) = \mathbf{P}_\perp \Delta\mathbf{y}(t), \qquad \mathbf{P}_\perp \equiv \mathbf{I}_M - \mathbf{U}_K \mathbf{U}_K^T,
   $$

   and forming the subspace-projected inverse operator $\mathbf{\Pi}_\perp = \tilde{\mathbf{C}}\mathbf{W}^T\mathbf{P}_\perp\left(\mathbf{P}_\perp\mathbf{W}\tilde{\mathbf{C}}\mathbf{W}^T\mathbf{P}_\perp + \alpha\mathbf{I}_M\right)^{-1}\mathbf{P}_\perp$ suppresses stationary environmental drift and swaying-foliage/HVAC false alarms dramatically while preserving moving interior scatterers whose spatial signatures lie outside $\operatorname{span}(\mathbf{U}_K)$.

| RTI Family | Measurement Statistic | Empty-Room Calibration? | Detects Stationary Target? | Handles Deep-Fade Multipath? | Exact Closed-Form Uncertainty? | Best Operational Role in SeeFi |
| :--- | :--- | :---: | :---: | :---: | :---: | :--- |
| **Shadowing RTI** (`rti.rs` v0.2) | $\Delta y_\ell = P_{\text{base}} - P(t)$ | Yes (sensitive to drift) | Yes (unless present at cal.) | Poor (negative shadowing) | **Yes** ($\operatorname{Var}(x_j \mid \Delta\mathbf{y})$) | Fast baseline, synthetic solver verification |
| **VRTI** (Wilson & Patwari 2011) | Sliding variance $s_\ell^2(t)$ | **No** (noise floor only) | **No** (motion only) | **Excellent** (amplifies fades) | Approx. (skewed $\chi^2$) | Zero-cal through-wall motion detector & motion gate |
| **cdRTI / Subcarrier CSI-RTI** | Anti-fade multi-ch / OFDM $\hat{P}_{\ell, k}$ | Yes (with gated EMA) | Yes | **Excellent** (rejects fades) | **Yes** (GLS dual GP) | **Primary recommended live ESP32-C5/S3 mode** |
| **SubVRTI** (Zhao & Patwari 2011/2015) | $\mathbf{P}_\perp \Delta\mathbf{y}$ or $\mathbf{P}_\perp \mathbf{s}^2$ | Short quiet soak ($\mathbf{\Sigma}_0$) | Mode-dependent | Very good (kills room drift) | Yes (in $\mathbf{P}_\perp$ subspace) | Cluttered rooms with HVAC / outdoor spillover |
| **$\ell_1$-FISTA / TV RTI** | Non-negative sparse $\Delta\mathbf{y}$ | Same as underlying input | Same as input | Inherits input behavior | No (point estimate only) | Secondary research mode (never without GP bounds) |

*Table 4: Comparative engineering matrix across RTI inverse-problem families.*

---

## 5. Real Hardware Multi-Node ESP32 Mesh Protocol, Calibration & Validation Blueprint

> **Hardware-Pending Notice:** Nothing in this section has been measured on physical radios yet. It serves as the rigorous engineering specification to transition SeeFi's verified pure-Rust solver [`crates/seefi-core/src/rti.rs`](../../crates/seefi-core/src/rti.rs) from deterministic synthetic verification (`seefi rti-verify`) to real consented-lab ESP32-S3 / ESP32-C5 mesh hardware—strictly maintaining SeeFi's **100% pure-Rust** host toolchain (zero Python).

### 5.1 Perimeter Mesh Hardware Topology & Pure-Rust Host Collection

To match the physical geometry modeled in `RtiRoomGeometry::default()` ($6.0 \times 5.0\text{ m}$ interior space, perimeter ring at torso height $z = 1.15\text{ m}$):

- **Node Silicon Choice ([Monograph 03](03-wifi-csi-hardware-and-impairments.md)):**
  - *Baseline tier:* $N = 8\text{--}12$ **ESP32-S3** boards ($2.4\text{ GHz}$ HT20, 52/64 subcarriers, official `esp-csi` SDK, USD 6–10/node). Vulnerable to $2.4\text{ GHz}$ neighbor Wi-Fi/BLE interference.
  - *Recommended tier:* $N = 8\text{--}16$ **ESP32-C5** boards (dual-band $2.4 + 5\text{ GHz}$, HE20 up to 242 tones, explicit `agc_gain` + `fft_gain` telemetry, USD 8–15/node). Operating on a clean $5\text{ GHz}$ UNII-1/UNII-3 channel escapes $2.4\text{ GHz}$ ISM burst interference while delivering $2.1\times$ smaller Fresnel cross-sectional area ($1.46\times$ narrower radius: $r_{F1} = 0.268\text{ m}$ vs. $0.391\text{ m}$ at $d = 5\text{ m}$) and rich intra-packet subcarrier diversity!
- **Antenna & Mechanical Discipline ([Monograph 07](07-electromagnetism-scattering-and-noise-physics.md) Section 3.2):** Every node uses an identical externally mounted vertical $\lambda/2$ dipole locked to a rigid wall-standoff bracket (minimum $10\text{ cm}$ off drywall to avoid wall-detuning the feedpoint impedance, identical height $z = 1.15 \pm 0.01\text{ m}$, locked vertical polarization). Never mix PCB meander antennas with random board orientations!
- **Out-of-Band Collection Backhaul:** Avoid flooding the measurement Wi-Fi channel with TCP telemetry. Either:
  1. Attach one dedicated **passive sniffer ESP32 node** (wired via USB-UART at $2\text{ Mbps}$ to the Rust `seefi` host) that overhears every node's TDMA piggybacked link-RSSI/CSI summary packet, **or**
  2. Connect nodes via a powered USB-UART hub / PoE-Ethernet switch directly to the Rust host collector (`seefi-core` + `seefi-cli`, zero external crates via `std::io` / `std::net::UdpSocket`).

### 5.2 Deterministic TDMA Round-Robin Packet Schedule & Latency Math

Standard Wi-Fi CSMA/CA contention introduces stochastic backoff jitter ($1\text{--}50\text{ ms}$) and hidden-node collisions, scrambling link timestamps. Following Wilson & Patwari's classic **`Spin` token-passing protocol** adapted to **ESP-NOW / raw 802.11 broadcast frames** (zero AP association overhead, fixed PHY rate `MCS0` $6.5\text{ Mbps}$ HT20 or `6 Mbps` 802.11a/g OFDM so every node extracts *both* RSSI and full OFDM CSI L-LTF/HT-LTF/HE-LTF tones from a single packet):

```mermaid
sequenceDiagram
    participant N0 as "Node 0 (Coordinator)"
    participant N1 as "Node 1"
    participant N2 as "Node 2"
    participant NK as "Node N-1"
    participant Host as "Passive Sniffer -> Rust Host"

    Note over N0,Host: Frame k, Channel c (T_slot = 2.5 ms per node)
    N0->>N1: Broadcast Frame (seq=k, id=0, prev_rssi[0..N-1])
    N0->>N2: (All N-1 peers measure RSSI + CSI simultaneously)
    N0->>NK: (Overheard by Sniffer in same 120 us airtime!)
    N0->>Host: Capture TX_0 piggybacked matrix row
    N1->>N0: Slot 1 (+2.5 ms): Broadcast (seq=k, id=1, rssi_row_1)
    N1->>N2: Peers update link (1 -> j)
    N1->>Host: Capture TX_1 row (all M directed links stream out)
    Note over N2,NK: Slots 2 .. N-1 trigger on previous ID + local watchdog timeout
    NK->>N0: Slot N-1: Broadcast (seq=k, id=N-1, rssi_row_{N-1})
    NK->>Host: Frame k complete -> Rust Cholesky/MatVec RTI solve (< 0.1 ms)
```

**Slot Synchronization & Watchdog Recovery:**
- Node $i$ listens continuously in promiscuous/ESP-NOW RX mode. Upon receiving Node $(i-1)$'s broadcast for frame $k$, Node $i$ waits one deterministic guard delay $T_{\text{guard}} = 1.5\text{ ms}$ (allowing all peers to finish ISR CSI extraction) and transmits its own fixed-length $96$-byte broadcast frame (airtime $\approx 150\,\mu\text{s}$ at $6.5\text{ Mbps}$ MCS0, plus MAC/RTOS jitter $\implies$ total effective slot $T_{\text{slot}} = 2.5\text{ ms}$).
- If Node $(i-1)$ fails to transmit (packet loss or dead node), Node $i$'s local hardware timer fires at timeout $(i - i_{\text{last}}) T_{\text{slot}} + T_{\text{margin}}$ ($T_{\text{margin}} = 1.0\text{ ms}$), automatically skipping the dead node without stalling the ring!
- **Piggybacked Matrix & Reciprocity Audit:** Each Node $i$'s $96$-byte payload carries its most recent signed $1\text{-dB}$ or $0.25\text{-dB}$ RSSI (plus compact anti-fade subcarrier summary and `agc_gain`) heard from all $N$ peers. In a single $N$-slot cycle, the host receives **both directions** $(i \to j)$ and $(j \to i)$ for all $M = N(N-1)/2$ links. By Lorentz electromagnetic reciprocity, $h_{i \to j} = h_{j \to i}$ in static linear media; therefore:
  1. Averaging $\Delta y_{\{i,j\}} = \frac{1}{2}(\Delta y_{i\to j} + \Delta y_{j\to i})$ cuts independent receiver thermal/quantization noise variance by **$2\times$ ($-3\text{ dB}$)**.
  2. Monitoring the **reciprocity gap** $\delta_{\text{rec}}(i, j) \equiv |\Delta y_{i \to j} - \Delta y_{j \to i}|$ catches single-node PA thermal droop, loose SMA connectors, or asymmetric AGC hysteresis steps in real time!

**Exact Mesh Refresh Rate vs. Walking Spatial Nyquist Bound:**

For a person or mechanical fixture moving at speed $v_{\max} \approx 1.5\text{ m/s}$ across a spatial resolution cell $\Delta r \approx 0.40\text{ m}$, avoiding spatial-motion aliasing requires at least two full mesh sweeps per resolution cell:

$$
f_{\text{mesh, min}} \ge \frac{2 v_{\max}}{\Delta r} = \frac{2 \times 1.5}{0.40} = 7.5\text{ Hz} \qquad (\text{target } 15\text{--}30\text{ Hz for responsive VRTI windows}).
$$

With $T_{\text{slot}} = 2.5\text{ ms}$ and multi-channel PLL synthesizer hop/settle overhead $T_{\text{hop}} = 4.0\text{ ms}$ (zero when $C = 1$), total cycle period is $T_{\text{frame}} = C\,(N T_{\text{slot}} + T_{\text{hop}})$ (Table 5):

| Mesh Size $N$ | Undirected Links $M = \binom{N}{2}$ | $C = 1$ Channel (Fixed / Subcarrier CSI-RTI) | $C = 3$ Channels (2.4 GHz Ch 1/6/11 Hop) | $C = 4$ Channels (5 GHz Multi-Ch Hop) | Nyquist Verdict ($v_{\max} = 1.5\text{ m/s}$) |
| :---: | :---: | :---: | :---: | :---: | :--- |
| **$N = 8$** | $28$ | $T = 20.0\text{ ms}$ (**$50.0\text{ Hz}$**) | $T = 72.0\text{ ms}$ ($13.9\text{ Hz}$) | $T = 96.0\text{ ms}$ ($10.4\text{ Hz}$) | All pass; lower spatial rank ($\text{df}_{\text{eff}} < 28$) |
| **$N = 12$ (SeeFi default)** | **$66$** | **$T = 30.0\text{ ms}$ ($33.3\text{ Hz}$)** | $T = 102.0\text{ ms}$ ($9.8\text{ Hz}$) | $T = 136.0\text{ ms}$ ($7.35\text{ Hz}$) | $C=1$ CSI-RTI excels; $C=4$ hits Nyquist floor |
| **$N = 16$** | $120$ | $T = 40.0\text{ ms}$ (**$25.0\text{ Hz}$**) | $T = 132.0\text{ ms}$ ($7.58\text{ Hz}$) | $T = 176.0\text{ ms}$ ($5.68\text{ Hz}$) | **$C=4$ aliases walking!** Must use $C=1$ CSI-RTI or shorter slots |

*Table 5: Exact TDMA mesh cycle duration and refresh rates at $T_{\text{slot}} = 2.5\text{ ms}$, $T_{\text{hop}} = 4.0\text{ ms}$.*

**Architectural takeaway:** Table 5 proves a decisive hardware advantage of **single-channel $20\text{ MHz}$ OFDM subcarrier-diverse CSI-RTI on ESP32-C5 ($5\text{ GHz}$)** over legacy RSSI channel hopping: for $N = 12$ nodes, fixed-channel subcarrier CSI-RTI achieves **$33.3\text{ Hz}$** ($4.5\times$ faster than $4$-channel hopping!) while capturing full $20\text{ MHz}$ frequency diversity *simultaneously inside every packet* with zero PLL hop deadtime!

### 5.3 Online Quiet-Baseline Drift Adaptation: Trimmed Median & Motion-Gated Huber-EMA

Over hours of operation, ESP32 PA output power drifts thermally by $\sim 0.02\text{--}0.05\text{ dB}/^\circ\text{C}$, humidity slightly alters drywall $\tilde{\varepsilon}_r$, and a door may be left propped at a new angle. If $P_{\ell,\text{base}}$ is frozen forever at $t = 0$, slow baseline walk eventually triggers persistent phantom hotspots. Conversely, if a naive continuous exponential moving average (EMA) updates $P_{\ell,\text{base}}$ unconditionally, **a person who sits still for 5 minutes is silently absorbed into the background—and when they stand up and leave, they leave behind a negative "ghost"!**

SeeFi's hardware baseline tracker must therefore employ a **two-stage robust, motion-gated estimator**:

1. **Cold-Start Trimmed Median + MAD Scale (First $T_{\text{cal}} = 10\text{--}30\text{ s}$):**
   Initialize each link's baseline using the **sample median** (breakdown point $50\%$, immune to co-channel interference spikes) and robust noise scale via Median Absolute Deviation:
   $$
   \bar{P}_{\ell}[0] = \operatorname{median}_{t \in [0, T_{\text{cal}}]} P_\ell[t], \qquad \hat{\sigma}_\ell = 1.4826\,\operatorname{median}_{t \in [0, T_{\text{cal}}]} \left|P_\ell[t] - \bar{P}_\ell[0]\right|.
   $$
   Reject calibration if the global VRTI motion statistic exceeds the quiet ceiling (emitting `unavailable` rather than poisoning the baseline with a walking person!).

2. **Motion-Gated, Huber-Clipped Slow EMA Online Drift Tracking:**
   Let $G_{\text{quiet}}(t) \in \{0, 1\}$ be a strict global quiet gate that equals $1$ *only* when (a) the mesh-wide VRTI variance statistic has remained below the noise threshold for at least $T_{\text{hold}} = 15\text{ s}$ AND (b) no active Shadowing-RTI hotspot exceeds the alert threshold (`0.72` in `rti.rs`). When $G_{\text{quiet}}(t) = 1$, update the baseline with Huber-clipped innovation $\psi_c(r) = \operatorname{clamp}(r, -c\hat{\sigma}_\ell, +c\hat{\sigma}_\ell)$ ($c = 2.5$) and ultra-slow decay $\beta_{\text{EMA}} = 1 - \exp(-\Delta t / \tau_{\text{EMA}})$ ($\tau_{\text{EMA}} \approx 900\text{ s}$ = 15 minutes):
   $$
   \bar{P}_\ell[t] = \bar{P}_\ell[t-1] + G_{\text{quiet}}(t)\,\beta_{\text{EMA}}\,\psi_{2.5\hat{\sigma}_\ell}\!\left(P_\ell[t] - \bar{P}_\ell[t-1]\right).
   $$
   - Slow thermal drift ($0.1\text{ dB/hr}$) stays inside $|r| < 2.5\hat{\sigma}_\ell$ and is tracked cleanly.
   - An active person (moving or sitting while holding an alert hotspot) forces $G_{\text{quiet}}(t) = 0$, **freezing the baseline** so they cannot be absorbed!
   - *Irreducible epistemic limit ([Monograph 04](04-statistical-detection-and-evaluation.md)):* A completely motionless occupant already seated before cold-start calibration remains indistinguishable from static furniture—hence SeeFi always labels quiet frames as `no RF perturbation detected`, **never** "room empty."

### 5.4 Link Dropout Masking & Epistemic Orthogonality: Never Treat Dead Links as $\Delta y = 0$

In any real wireless mesh, packets drop due to co-channel interference, node reboot, or—most dangerously—**heavy shadowing by the very target we are trying to image!** Substituting $\Delta y_\ell = 0$ (or silently carrying forward stale values indefinitely) for a missing link is a **mathematically destructive epistemic violation**.

**Proof of Target Erasure under Zero-Substitution:** Suppose link $\ell^*$ passes directly through a real scatterer at pixel $k^*$ (true $\Delta y_{\ell^*}^{\text{true}} = +12\text{ dB}$, pushing received signal into packet loss—classic **Missing Not At Random (MNAR)** dropout!). If naive software replaces the missing measurement with $\Delta y_{\ell^*}^{\text{fake}} = 0$, the error injected into the reconstructed field at pixel $k^*$ is

$$
\hat{x}_{k^*}^{\text{fake}} - \hat{x}_{k^*}^{\text{full}} = -\Pi_{k^*, \ell^*}\,\Delta y_{\ell^*}^{\text{true}} < 0.
$$

Because $\Pi_{k^*, \ell^*} > 0$ is largest precisely on the pixels inside link $\ell^*$'s First Fresnel Zone, **setting a dead link to $\Delta y_{\ell^*} = 0$ asserts with full Bayesian confidence ($1/\sigma_n^2$) that the link is completely unobstructed**, punching a deep artificial hole right through the true target and shrinking the reported uncertainty ring when the instrument is actually *blind*!

**Exact Epistemic Solution — Dynamic Masked Dual GP Inversion:**

Represent every link measurement at frame $t$ using Rust's compile-time sum type `Option<f32>` (never a sentinel `0.0`!). Let $\mathcal{O}(t) \subseteq \{1, \dots, M\}$ be the active subset of links with fresh valid packets ($M_{\text{obs}} = |\mathcal{O}(t)|$), and let $\mathbf{W}_{\mathcal{O}} \in \mathbb{R}^{M_{\text{obs}} \times P}$, $\mathbf{B}_{\mathcal{O}} \in \mathbb{R}^{P \times M_{\text{obs}}}$, and $\mathbf{A}_{\mathcal{O}\mathcal{O}} \in \mathbb{R}^{M_{\text{obs}} \times M_{\text{obs}}}$ be the exact row/column slices of the precomputed matrices $\mathbf{W}$, $\mathbf{B} = \tilde{\mathbf{C}}\mathbf{W}^T$, and $\mathbf{A} = \mathbf{W}\mathbf{B} + \alpha\mathbf{I}_M$:

$$
\hat{\mathbf{x}}_{\mathcal{O}} = \mathbf{B}_{\mathcal{O}}\,\mathbf{A}_{\mathcal{O}\mathcal{O}}^{-1}\,\Delta\mathbf{y}_{\mathcal{O}}, \qquad \frac{\operatorname{Var}(x_j \mid \Delta\mathbf{y}_{\mathcal{O}})}{\sigma_x^2} = 1 - \mathbf{b}_{j, \mathcal{O}}^T\,\mathbf{A}_{\mathcal{O}\mathcal{O}}^{-1}\,\mathbf{b}_{j, \mathcal{O}}.
$$

Look at the algebraic beauty of working in the dual form:
1. **No rebuilding of $\mathbf{W}$ or $\mathbf{B}$:** $\mathbf{A}_{\mathcal{O}\mathcal{O}}$ is simply the principal submatrix of the precomputed $M \times M$ Gram matrix $\mathbf{A}$ restricted to active indices $\mathcal{O}$!
2. **Microsecond exact solve:**
   - When $1 \le k \ll M$ links drop, the exact inverse $\mathbf{A}_{\mathcal{O}\mathcal{O}}^{-1}$ follows in $O(k M^2)$ via **block Schur-complement downdate** from $\mathbf{A}^{-1}$: partitioning $\mathbf{A}^{-1} = \begin{bmatrix} \mathbf{Q}_{\mathcal{O}\mathcal{O}} & \mathbf{Q}_{\mathcal{O}\mathcal{D}} \\ \mathbf{Q}_{\mathcal{D}\mathcal{O}} & \mathbf{Q}_{\mathcal{D}\mathcal{D}} \end{bmatrix}$ over active ($\mathcal{O}$) and dropped ($\mathcal{D}$) links gives
     $$
     \mathbf{A}_{\mathcal{O}\mathcal{O}}^{-1} = \mathbf{Q}_{\mathcal{O}\mathcal{O}} - \mathbf{Q}_{\mathcal{O}\mathcal{D}}\,\mathbf{Q}_{\mathcal{D}\mathcal{D}}^{-1}\,\mathbf{Q}_{\mathcal{D}\mathcal{O}}.
     $$
   - Even simpler and numerically bulletproof in pure Rust for $M \le 120$: directly slice and Cholesky-factor the tiny $M_{\text{obs}} \times M_{\text{obs}}$ principal submatrix $\mathbf{A}_{\mathcal{O}\mathcal{O}}$ (`< 40 us` for $M_{\text{obs}} = 60$!), then solve $\mathbf{A}_{\mathcal{O}\mathcal{O}}\boldsymbol{\beta}_{\mathcal{O}} = \Delta\mathbf{y}_{\mathcal{O}}$ in **one single forward/backward solve** and form $\hat{\mathbf{x}}_{\mathcal{O}} = \mathbf{B}_{\mathcal{O}}\boldsymbol{\beta}_{\mathcal{O}}$! You don't even need to recompute the full $P \times M_{\text{obs}}$ projection matrix $\mathbf{\Pi}_{\mathcal{O}}$ on transient dropout frames—computing $\mathbf{x}_{\mathcal{O}}$ directly via $\boldsymbol{\beta}_{\mathcal{O}}$ costs only $O(M_{\text{obs}}^3/3 + P M_{\text{obs}})$!
3. **Automatic Posterior Uncertainty Inflation:** By Cauchy's interlacing / Schur monotonicity, dropping link $\ell$ strictly increases $\operatorname{Var}(x_j \mid \Delta\mathbf{y}_{\mathcal{O}}) \ge \operatorname{Var}(x_j \mid \Delta\mathbf{y})$ specifically along the dropped link's Fresnel ellipse. If a whole wall of ESP32 nodes loses power, `posterior_std` automatically rises toward `1.0` in the blinded zone—signaling honest epistemic blindness visually!
4. **Hard Abstention Gate (`unavailable`):** Mirroring SeeFi's abstention contract ([Monograph 04](04-statistical-detection-and-evaluation.md)), if active link coverage drops below $M_{\text{obs}} / M < 0.70$, or if any perimeter wall loses $> 50\%$ of its nodes, the frame transitions to explicit `unavailable` / degraded-coverage hatching rather than presenting a silently crippled heatmap.

### 5.5 Hardware-Pending Experimental Validation Protocol

To verify physical reality without self-deception, any future ESP32 mesh hardware build must pass a **four-stage, pre-registered experimental protocol** inside an owned, consented lab space (strictly zero testing through shared or neighbor walls, zero passive third-party capture, and whole-session/multi-day splits per [Monograph 04](04-statistical-detection-and-evaluation.md)):

| Validation Stage | Physical Setup & Stimulus | Primary Quantitative Metrics | Pass / Falsification Gate (Hardware-Pending) |
| :--- | :--- | :--- | :--- |
| **Stage 1: Null-Room Soak & Link Audit** | Unattended static room, $12\text{ h}$ across day/night thermal cycle ($N=12$ nodes, fixed $5\text{ GHz}$ HE20 or $2.4\text{ GHz}$ cdRTI) | Packet delivery ratio (PDR), median reciprocity gap $\delta_{\text{rec}}$, baseline drift ($\text{dB/h}$), False-Alarm Rate (FAR) with exact **Garwood Poisson 95% upper CI** ([Monograph 04](04-statistical-detection-and-evaluation.md)) | $\text{PDR} \ge 98\%$; median $\delta_{\text{rec}} \le 1.0\text{ dB}$; zero unexplained hotspots ($\text{FAR}_{95\%\text{ UCL}} \le 0.31/\text{h}$ over $12\text{ h}$) |
| **Stage 2: Mechanical Cylinder Sweep (Open Room)** | Non-conductive belt rail carrying a **vertical metallic or saline-filled cylinder** ($a = 10\text{ cm}$, $L = 1.0\text{ m}$; azimuth-invariant standard from [Monograph 07](07-electromagnetism-scattering-and-noise-physics.md)) on documented grid tracks with optical encoder ground truth | Spatial centroid RMSE (m), 90th-percentile error (m), **empirical coverage of $90\%$ uncertainty rings** (calibration test), wall-edge bias | Open-room RMSE $\le 0.35\text{ m}$; empirical $90\%$ ring coverage within $[82\%, 96\%]$; report motor-on/carriage-removed negative control separately |
| **Stage 3: Owned Through-Wall Partition Benchmark** | Repeat exact Stage 2 cylinder sweep behind an owned interior $12.7/89/12.7\text{ mm}$ gypsum drywall partition; run Shadowing RTI, VRTI, and Subcarrier cdRTI head-to-head on identical recorded raw frames | Through-wall RMSE (m), negative-shadowing link fraction ($\%$), missed-detection rate, cdRTI vs. single-ch RSSI error reduction | Quantify exact degradation behind drywall (expect cdRTI/VRTI RMSE $\le 0.45\text{--}0.55\text{ m}$ vs. single-ch RSSI degradation); publish failures openly |
| **Stage 4: Confounder & Epistemic Abstention Audit** | (a) Unplug $2\text{--}4$ nodes mid-sweep; (b) inject $20\text{ Mbps}$ co-channel Wi-Fi traffic burst; (c) prop interior door open $45^\circ$; (d) halt cylinder stationary for $10\text{ min}$ | (a) Masked-solver RMSE & uncertainty inflation vs. zero-fill erasure; (b) abstention latency; (c) false-hotspot count; (d) stillness behavior | (a) Masked solver avoids target erasure & triggers `unavailable` when $M_{\text{obs}}/M < 0.70$; (d) VRTI drops to zero while UI never claims "room empty" |

*Table 6: Hardware-pending four-stage falsification and qualification protocol for multi-node ESP32 RTI.*

### 5.6 Pure-Rust Engineering Roadmap for `crates/seefi-core/src/rti.rs`

Every theoretical extension developed in Sections 3–5 maps cleanly onto SeeFi's zero-dependency `#![forbid(unsafe_code)]` Rust architecture ([Monograph 10](10-language-stack-and-minimal-dependency-architecture.md)) without adding a single external crate or Python script:

| Target Capability | Mathematical Primitive | Concrete Pure-Rust Addition in `seefi-core` |
| :--- | :--- | :--- |
| **Masked Link Dropout Solver** | Principal submatrix $\mathbf{A}_{\mathcal{O}\mathcal{O}}$ Cholesky + $\boldsymbol{\beta}_{\mathcal{O}}$ direct solve + live $\operatorname{Var}(x_j \mid \Delta\mathbf{y}_{\mathcal{O}})$ | Store `a_mat: Vec<f64>` and `cw_t: Vec<f64>` in `RtiSolver`; add `reconstruct_masked(&self, source, deltas: &[Option<f32>])` with `RtiCoverageStatus::{Full, Degraded, Unavailable}` |
| **Resolution & Conditioning Audit** | $\mathbf{R} = \mathbf{\Pi}\mathbf{W}$, $\text{df}_{\text{eff}} = \operatorname{tr}(\mathbf{R})$, PSF FWHM | Add `RtiSolver::resolution_metrics(&self) -> RtiResolutionMetrics` (computes $\text{df}_{\text{eff}}$, $\kappa(\mathbf{A})$, and worst-case corner `posterior_std` for CLI `seefi rti-verify`) |
| **Multi-Channel / Subcarrier cdRTI** | Per-subcarrier AGC-anchored power $\hat{P}_{\ell, k}$ + Fade-Level GLS $\mathbf{R}_n$ | Add `RtiSolver::build_heteroscedastic(..., link_noise_var: &[f32])` replacing scalar `reg_alpha` on diagonal of `a_mat` with `link_noise_var[i]` |
| **VRTI & Motion-Gated Baseline** | Sliding variance $s_\ell^2(t)$, trimmed median/MAD, Huber-EMA gated by VRTI | New module `crates/seefi-core/src/rti_stream.rs` maintaining per-link ring buffers, reciprocity check `|delta_ab - delta_ba|`, and `RtiMode::{Shadowing, Variance, HybridCdRti}` |
| **SubVRTI Clutter Projection** | Empty-room $\mathbf{\Sigma}_0 = \mathbf{U}\mathbf{\Lambda}\mathbf{U}^T$ via existing pure-Rust Jacobi eigensolver | Reuse the symmetric Jacobi eigensolver pattern already in [`crates/seefi-core/src/localize.rs`](../../crates/seefi-core/src/localize.rs) to compute $\mathbf{P}_\perp = \mathbf{I}_M - \mathbf{U}_K\mathbf{U}_K^T$ |
| **Hardware Wire Ingestion** | Framed binary/NDJSON ESP32 TDMA sniffer frames over USB-UART / UDP | Add pure-Rust parser + `SourceKind::Replay` / `SourceKind::Live` records in `seefi-core` matching the provenance contract of `hackrf_sweep` and `live_csi` |

---

## 6. References

- **Backus, G., & Gilbert, F.** (1968). *The Resolving Power of Gross Earth Data*. Geophysical Journal International, 16(2), 169–205.
- **Balanis, C. A.** (2012). *Advanced Engineering Electromagnetics* (2nd ed.). Wiley.
- **Beck, A., & Teboulle, M.** (2009). *A Fast Iterative Shrinkage-Thresholding Algorithm for Linear Inverse Problems*. SIAM Journal on Imaging Sciences, 2(1), 183–202. DOI: `10.1137/080716542`.
- **Bohren, C. F., & Huffman, D. R.** (1983). *Absorption and Scattering of Light by Small Particles*. Wiley-Interscience.
- **Born, M., & Wolf, E.** (1999). *Principles of Optics* (7th ed.). Cambridge University Press.
- **Chambolle, A., & Pock, T.** (2011). *A First-Order Primal-Dual Algorithm for Convex Problems with Applications to Imaging*. Journal of Mathematical Imaging and Vision, 40(1), 120–145. DOI: `10.1007/s10851-010-0251-1`.
- **Chew, W. C.** (1995). *Waves and Fields in Inhomogeneous Media*. IEEE Press.
- **Colton, D., & Kress, R.** (2019). *Inverse Acoustic and Electromagnetic Scattering Theory* (4th ed.). Springer.
- **Devaney, A. J.** (1982). *A Filtered Backpropagation Algorithm for Diffraction Tomography*. Ultrasonic Imaging, 4(4), 336–350. DOI: `10.1177/016173468200400404`.
- **Devaney, A. J.** (2012). *Mathematical Foundations of Imaging, Tomography and Wavefield Inversion*. Cambridge University Press.
- **Gabriel, S., Lau, R. W., & Gabriel, C.** (1996). *The Dielectric Properties of Biological Tissues: III. Parametric Models for the Dielectric Spectrum of Tissues*. Physics in Medicine and Biology, 41(11), 2271–2293. DOI: `10.1088/0031-9155/41/11/003`.
- **ITU-R Recommendation P.2040-3** (2023). *Effects of Building Materials and Structures on Radiowave Propagation Above About 100 MHz*. International Telecommunication Union.
- **Kaltiokallio, O., Bocca, M., & Patwari, N.** (2012). *Enhancing the Accuracy of Radio Tomographic Imaging Using Channel Diversity*. Proc. IEEE MASS 2012, 254–262. DOI: `10.1109/MASS.2012.6502524`.
- **Menke, W.** (2018). *Geophysical Data Analysis: Discrete Inverse Theory* (4th ed.). Academic Press.
- **Orfanidis, S. J.** (2016). *Electromagnetic Waves and Antennas*. Rutgers University.
- **Patwari, N., & Agrawal, P.** (2008). *Effects of Correlated Shadowing: Connectivity, Localization, and RF Tomography*. Proc. ACM/IEEE IPSN 2008, 82–93. DOI: `10.1109/IPSN.2008.28`.
- **Rasmussen, C. E., & Williams, C. K. I.** (2006). *Gaussian Processes for Machine Learning*. MIT Press.
- **Slaney, M., Kak, A. C., & Larsen, L. E.** (1984). *Limitations of Imaging with First-Order Diffraction Tomography*. IEEE Transactions on Microwave Theory and Techniques, 32(8), 860–874. DOI: `10.1109/TMTT.1984.1132783`.
- **Stone, W. C.** (1997). *Electromagnetic Signal Attenuation in Construction Materials*. NIST Construction Automation Program Report No. 3, NISTIR 6055. National Institute of Standards and Technology.
- **van de Hulst, H. C.** (1957). *Light Scattering by Small Particles*. Wiley (reprinted Dover, 1981).
- **Wilson, J., & Patwari, N.** (2010). *Radio Tomographic Imaging with Wireless Networks*. IEEE Transactions on Mobile Computing, 9(5), 621–632. DOI: `10.1109/TMC.2009.174`.
- **Wilson, J., & Patwari, N.** (2011). *See-Through Walls: Motion Tracking Using Variance-Based Radio Tomography Networks*. IEEE Transactions on Mobile Computing, 10(5), 612–621. DOI: `10.1109/TMC.2010.175`.
- **Wilson, J., & Patwari, N.** (2012). *A Fade-Level Skew-Laplace Signal Strength Model for Device-Free Localization with Wireless Networks*. IEEE Transactions on Mobile Computing, 11(6), 947–958. DOI: `10.1109/TMC.2011.102`.
- **Wolf, E.** (1969). *Three-Dimensional Structure Determination of Semi-Transparent Objects from Holographic Data*. Optics Communications, 1(4), 153–156. DOI: `10.1016/0030-4018(69)90052-2`.
- **Zhao, Y., & Patwari, N.** (2011). *Noise Reduction for Variance-Based Device-Free Localization and Tracking*. Proc. IEEE SECON 2011, 179–187. DOI: `10.1109/SAHCN.2011.5984889`.
- **Zhao, Y., & Patwari, N.** (2015). *Robust Estimators for Variance-Based Device-Free Localization and Tracking*. IEEE Transactions on Mobile Computing, 14(10), 2116–2129. DOI: `10.1109/TMC.2014.2385704`.
