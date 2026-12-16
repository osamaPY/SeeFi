# Electromagnetism, Scattering Physics, and Fundamental Noise Limits for Indoor RF Sensing

> **Epistemic Status & Scope**
> - **Status:** Foundational physics reference monograph (theory synthesis; see [`docs/bench-hackrf-qualification.md`](../bench-hackrf-qualification.md) and [`docs/bench-csi-qualification.md`](../bench-csi-qualification.md) for current hardware qualification status).
> - **Scope:** Microscopic electromagnetic wave theory, scattering integral equations, canonical and resonant radar cross sections ($\sigma_{\text{RCS}}$), vector polarization and depolarization, bistatic radar energetics, and receiver thermodynamics, cascaded noise figure, and oscillator phase noise at Wi-Fi frequencies ($2.4\text{--}6\text{ GHz}$).
> - **Project Alignment:** Complements macro multipath channel modeling, Fresnel-zone geometry, ITU-R wall attenuation, and Cramér–Rao bounds (`01-rf-channel-physics-and-inverse-limits.md`), and directly informs SeeFi's two strictly separated hardware tracks: [Issue #2 (receive-only HackRF Pro spectrum replay/display)](https://github.com/pueo-labs/SeeFi/issues/2) and [Issue #1 (controlled non-person mechanical fixture CSI motion testing)](https://github.com/pueo-labs/SeeFi/issues/1). See also [research.md](../research.md), [how-wifi-sensing-works.md](../how-wifi-sensing-works.md), and [visual-direction.md](../visual-direction.md).
> - **Sign Convention:** Engineering time-harmonic convention $e^{+j\omega t}$ is used throughout, so an outgoing spherical wave carries phase $e^{-j k_0 R}$, complex relative permittivity is $\tilde{\varepsilon}_r = \varepsilon_r' - j\varepsilon_r'' = \varepsilon_r' - j\frac{\sigma}{\omega\varepsilon_0}$, and causal passive losses correspond to $\varepsilon_r'' \ge 0$.

---

## 1. From Maxwell's Equations to Scattering Integral Equations: Why Indoor Rooms Break Linear Inversion

In [how-wifi-sensing-works.md](../how-wifi-sensing-works.md), an idealized indoor radio link is introduced via the discrete-path frequency response $H(f) = \sum_k a_k e^{-j2\pi f \tau_k}$. That representation is an asymptotic high-frequency *ray* abstraction of a deeper boundary-value problem governed by Maxwell's equations. Understanding where linear, single-bounce intuition collapses requires deriving the exact volume integral equation of electromagnetic scattering.

### 1.1 Inhomogeneous Vector Helmholtz Equation and the Lippmann–Schwinger Integral Equation

Consider a non-magnetic ($\mu = \mu_0$), isotropic, linear, time-invariant inhomogeneous room characterized by a spatially varying complex relative permittivity $\tilde{\varepsilon}_r(\mathbf{r})$ embedded in free space ($\varepsilon_0, \mu_0$). In the frequency domain ($e^{+j\omega t}$), Maxwell's curl equations with impressed transmitting current density $\mathbf{J}_{\text{imp}}(\mathbf{r})$ are (Balanis, 2012; Chew, 1995):

$$\nabla \times \mathbf{E}(\mathbf{r}) = -j\omega\mu_0 \mathbf{H}(\mathbf{r})$$

$$\nabla \times \mathbf{H}(\mathbf{r}) = j\omega\varepsilon_0 \tilde{\varepsilon}_r(\mathbf{r}) \mathbf{E}(\mathbf{r}) + \mathbf{J}_{\text{imp}}(\mathbf{r})$$

Eliminating $\mathbf{H}(\mathbf{r})$ yields the inhomogeneous vector Helmholtz equation for the total electric field $\mathbf{E}(\mathbf{r})$:

$$\nabla \times \nabla \times \mathbf{E}(\mathbf{r}) - k_0^2 \mathbf{E}(\mathbf{r}) = -j\omega\mu_0 \mathbf{J}_{\text{imp}}(\mathbf{r}) + k_0^2 \chi(\mathbf{r}) \mathbf{E}(\mathbf{r})$$

where $k_0 = \omega\sqrt{\mu_0\varepsilon_0} = \frac{2\pi}{\lambda}$ is the free-space wavenumber and the **dielectric contrast function** is

$$\chi(\mathbf{r}) \equiv \tilde{\varepsilon}_r(\mathbf{r}) - 1 = \left(\varepsilon_r'(\mathbf{r}) - 1\right) - j\frac{\sigma(\mathbf{r})}{\omega\varepsilon_0}$$

Notice that the right-hand side treats material objects as an **induced volumetric polarization-and-conduction current** $\mathbf{J}_{\text{ind}}(\mathbf{r}) = j\omega\varepsilon_0 \chi(\mathbf{r})\mathbf{E}(\mathbf{r})$ radiating in free space. Introducing the free-space **electric dyadic Green's function** $\bar{\bar{\mathbf{G}}}(\mathbf{r}, \mathbf{r}')$ satisfying

$$\nabla \times \nabla \times \bar{\bar{\mathbf{G}}}(\mathbf{r}, \mathbf{r}') - k_0^2 \bar{\bar{\mathbf{G}}}(\mathbf{r}, \mathbf{r}') = \bar{\bar{\mathbf{I}}}\,\delta(\mathbf{r} - \mathbf{r}')$$

with explicit closed form (for $\mathbf{r} \neq \mathbf{r}'$)

$$\bar{\bar{\mathbf{G}}}(\mathbf{r}, \mathbf{r}') = \left(\bar{\bar{\mathbf{I}}} + \frac{1}{k_0^2}\nabla\nabla\right) g(\mathbf{r}, \mathbf{r}'), \qquad g(\mathbf{r}, \mathbf{r}') = \frac{e^{-j k_0 |\mathbf{r} - \mathbf{r}'|}}{4\pi |\mathbf{r} - \mathbf{r}'|}$$

we convert the differential boundary-value problem into the exact **Lippmann–Schwinger volume integral equation** (Chew, 1995):

$$\mathbf{E}(\mathbf{r}) = \mathbf{E}_{\text{inc}}(\mathbf{r}) + k_0^2 \int_{V} \bar{\bar{\mathbf{G}}}(\mathbf{r}, \mathbf{r}') \, \chi(\mathbf{r}') \, \mathbf{E}(\mathbf{r}') \, d^3\mathbf{r}'$$

Here $\mathbf{E}_{\text{inc}}(\mathbf{r}) = -j\omega\mu_0 \int \bar{\bar{\mathbf{G}}}(\mathbf{r}, \mathbf{r}') \cdot \mathbf{J}_{\text{imp}}(\mathbf{r}')\,d^3\mathbf{r}'$ is the unobstructed incident field in an empty free-space universe, and $V$ is the support of all scatterers (walls, floor, furniture, fixtures, bodies). *(Technical note: when $\mathbf{r} \in V$, the $1/|\mathbf{r}-\mathbf{r}'|^3$ singularity of $\nabla\nabla g$ requires a principal-value exclusion volume plus the shape-dependent source dyadic $\bar{\bar{\mathbf{L}}}$, i.e., $\int_V \to \text{P.V.}\int_V - \frac{1}{k_0^2}\bar{\bar{\mathbf{L}}}\cdot\chi(\mathbf{r})\mathbf{E}(\mathbf{r})$; see Yaghjian, 1980 and Chew, 1995.)*

The mathematical difficulty of RF "imaging" is visible in a single glance at that integral: **the unknown total field $\mathbf{E}(\mathbf{r}')$ sits inside the integral multiplied by the unknown scene contrast $\chi(\mathbf{r}')$**. Writing the integral equation in compact operator notation,

$$\mathbf{E} = \mathbf{E}_{\text{inc}} + \mathcal{G}\mathcal{V}\mathbf{E} \implies \mathbf{E} = (\mathcal{I} - \mathcal{G}\mathcal{V})^{-1}\mathbf{E}_{\text{inc}}$$

where $\mathcal{V}$ denotes pointwise multiplication by $k_0^2 \chi(\mathbf{r})$ and $\mathcal{G}$ is the Green's integral operator, the scattered field measured at a receiver outside $V$ is

$$\mathbf{E}_s = \mathbf{E} - \mathbf{E}_{\text{inc}} = \mathcal{G}\mathcal{V}(\mathcal{I} - \mathcal{G}\mathcal{V})^{-1}\mathbf{E}_{\text{inc}}$$

Because $\chi$ enters inside the inverse operator $(\mathcal{I} - \mathcal{G}\mathcal{V})^{-1}$, the forward mapping $\chi \mapsto \mathbf{E}_s$ is **inherently nonlinear** in the physical scene $\chi(\mathbf{r})$.

### 1.2 Born Approximation, Rytov Approximation, and Foldy–Lax Multiple Scattering

Linearizing the inverse problem requires truncating or re-parameterizing $(\mathcal{I} - \mathcal{G}\mathcal{V})^{-1}$:

1. **First-Order Born Approximation (Weak Single Scattering):** Assumes the internal field barely differs from the incident field, $\mathbf{E}(\mathbf{r}') \approx \mathbf{E}_{\text{inc}}(\mathbf{r}')$, which corresponds to keeping only the $n=1$ term of the Neumann (Born) series:
   $$\mathbf{E}_s^{\text{Born}}(\mathbf{r}) = k_0^2 \int_V \bar{\bar{\mathbf{G}}}(\mathbf{r}, \mathbf{r}')\,\chi(\mathbf{r}')\,\mathbf{E}_{\text{inc}}(\mathbf{r}')\,d^3\mathbf{r}'$$
   Under Born, the scattered field is strictly linear in $\chi(\mathbf{r}')$: two objects $A$ and $B$ simply add, $\mathbf{E}_s(A \cup B) = \mathbf{E}_s(A) + \mathbf{E}_s(B)$. **Validity limits:** The Born series converges only when the scattered field inside the object is small compared to $\mathbf{E}_{\text{inc}}$, requiring both small contrast and small accumulated phase shift across the scatterer of characteristic thickness $D = 2a$:
   $$|\Delta\varepsilon_r|\,k_0 a \ll 1 \qquad \text{and (Slaney, Kak \& Larsen, 1984):} \qquad |\Delta n|\,D \lesssim 0.35\,\lambda \iff k_0|\Delta n|\,D \lesssim 2.2\text{ rad}$$
   where $\Delta n = \sqrt{\tilde{\varepsilon}_r} - 1$ is the complex refractive-index contrast.

2. **First-Order Rytov Approximation (Smooth Phase Perturbation):** Expresses the scalarized field as $E(\mathbf{r}) = E_{\text{inc}}(\mathbf{r}) e^{\psi_s(\mathbf{r})}$ and linearizes the Riccati equation for the complex phase perturbation $\psi_s$ rather than the field amplitude. As demonstrated quantitatively by Slaney, Kak, and Larsen (1984), Rytov lifts the restriction on total object diameter $D$, *provided* that the refractive-index contrast remains weak ($|\Delta n| \ll 1$, typically $|\Delta n| \lesssim 0.02\text{--}0.03$) and slowly varying per wavelength ($|\nabla\psi_s|^2 \ll k_0^2|\Delta\varepsilon_r|$). That condition holds for ultrasound in soft tissue or optical tomography in index-matched fluids—and **fails catastrophically** at air–wall, air–metal, and air–water interfaces where $|\Delta n| \ge 0.4$ to $10^4$.

3. **Foldy–Lax Multiple Scattering (Exact Discrete-Scatterer Coupling):** For a room containing $N$ distinct macroscopic scatterers (walls, desks, appliances, mechanical fixtures), Foldy (1945) and Lax (1951) formulated the exact self-consistent coupling through each object's individual transition operator $\mathcal{T}_m$. The field **exciting** scatterer $m$ is not $\mathbf{E}_{\text{inc}}$, but the sum of $\mathbf{E}_{\text{inc}}$ plus all waves scattered from every other object $n \neq m$:
   $$\mathbf{E}_{\text{exc}}^{(m)}(\mathbf{r}) = \mathbf{E}_{\text{inc}}(\mathbf{r}) + \sum_{\substack{n=1 \\ n \neq m}}^{N} \mathbf{E}_s^{(n)}(\mathbf{r}), \qquad \mathbf{E}_s^{(m)} = \mathcal{T}_m \mathbf{E}_{\text{exc}}^{(m)}$$
   The total scattered field at the receiver is $\mathbf{E}_s = \sum_{m=1}^{N} \mathcal{T}_m \mathbf{E}_{\text{exc}}^{(m)}$, which expands into an infinite hierarchy of double, triple, and $k$-bounce reverberations between *every pair and subset* of room objects.

### 1.3 Quantitative Breakdown of Born and Rytov in Real Indoor Rooms

Table 1 evaluates the Born and Rytov validity criteria across standard indoor building materials (ITU-R P.2040) and biological tissues (Gabriel, Lau, & Gabriel, 1996) at $2.45\text{ GHz}$ ($\lambda = 12.24\text{ cm}$, $k_0 = 51.35\text{ rad/m}$) and $5.20\text{ GHz}$ ($\lambda = 5.77\text{ cm}$, $k_0 = 108.98\text{ rad/m}$).

| Indoor Object / Material | Characteristic Thickness $D$ ($a = D/2$) | $\varepsilon_r'$ (2.45 / 5.20 GHz) | $\sigma$ [S/m] (2.45 / 5.20 GHz) | $\lvert\Delta n\rvert D / \lambda$ (2.45 / 5.20 GHz) *(Born limit $< 0.35$)* | $\lvert\Delta\varepsilon_r\rvert k_0 a$ (2.45 / 5.20 GHz) *(Perturb. limit $\ll 1$)* | Regime Verdict |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| Single gypsum plasterboard sheet | $1.3\text{ cm}$ | $2.73$ / $2.73$ | $0.033$ / $0.045$ | $0.07$ / $0.15$ | $0.6$ / $1.2$ | Marginal at 2.45 GHz; fails at 5.2 GHz (and fails for full hollow stud wall) |
| Solid wood door | $4.0\text{ cm}$ | $1.99$ / $1.99$ | $0.021$ / $0.032$ | $0.14$ / $0.29$ | $1.0$ / $2.2$ | Weak-to-moderate nonlinear boundary |
| Clay brick wall | $10\text{ cm}$ | $3.91$ / $3.91$ | $0.011$ / $0.021$ | **$0.80$ / $1.70$** | **$7.5$ / $15.9$** | **Strong Born & Rytov failure** ($2\text{--}5\times$ over limit) |
| Reinforced/poured concrete wall | $20\text{ cm}$ | $5.24$ / $5.24$ | $0.088$ / $0.165$ | **$2.13$ / $4.50$** | **$22.0$ / $46.6$** | **Severe Born & Rytov failure** ($6\text{--}13\times$ over limit) |
| Aqueous tissue: dry skin / limb | $10\text{ cm}$ | $38.0$ / $33.9$ | $1.46$ / $3.40$ | **$4.33$ / $8.68$** | **$98.9$ / $190$** | **Catastrophic failure** ($\lvert\Delta n\rvert \approx 5.3$) |
| Aqueous tissue: muscle / torso | $20\text{ cm}$ | $52.7$ / $48.2$ | $1.74$ / $3.95$ | **$10.4$ / $21.1$** | **$274$ / $536$** | **Catastrophic failure** ($30\text{--}60\times$ over Born limit) |
| Aluminum plate / metal desk | $0.2\text{ cm}$ | $\sigma \approx 3.5\times 10^7\text{ S/m}$ | $3.5\times 10^7$ | $\lvert\Delta n\rvert \sim 10^4$ | $> 10^7$ | **Impenetrable PEC boundary** (skin depth $\delta_s \approx 1.2\text{--}1.7\,\mu\text{m}$) |

*Sources: Building material parameters from ITU-R Recommendation P.2040-3/4; human tissue complex permittivity from Gabriel, Lau, & Gabriel (1996) 4-Cole-Cole parametric model.*

### 1.4 Physical Consequence: Non-Local Coupling in a Multiple-Scattering Cavity

Because almost every real object in a room violates the Born and Rytov conditions by one to seven orders of magnitude, an indoor room is not a transparent volume of independent weak scatterers—it is a **lossy, strongly nonlinear, over-moded electromagnetic cavity** governed by Foldy–Lax coupling:

- **Failure of linear superposition:** Moving a metal chair or opening a laptop lid does not merely add a local term $\Delta \mathbf{E}_s^{(\text{chair})}$. It modifies the self-consistent exciting field $\mathbf{E}_{\text{exc}}^{(m)}$ illuminating the nearby wall, ceiling light fixture, and lab target via the cross-terms $\mathcal{T}_{\text{wall}}\mathcal{G}\mathcal{T}_{\text{chair}}\mathbf{E}_{\text{inc}}$ and higher bounces.
- **Non-local perturbation:** Even a stationary object outside the direct line of sight changes the standing-wave interference nodes across the entire room. This is the rigorous electromagnetic reason why empirical Wi-Fi sensing models collapse when tested in a rearranged room or held-out layout (as noted in [how-wifi-sensing-works.md](../how-wifi-sensing-works.md) regarding DensePose-from-WiFi) and why SeeFi Issue #1 explicitly treats *"moving a chair"* as a validity boundary that must be surfaced as a limit rather than hidden.
- **Why single-link CSI cannot invert the scene:** Inverting $\mathbf{E}_s = \mathcal{G}\mathcal{V}(\mathcal{I} - \mathcal{G}\mathcal{V})^{-1}\mathbf{E}_{\text{inc}}$ for $\chi(\mathbf{r})$ is nonlinear, non-unique (radiating vs. non-radiating induced currents), and severely ill-posed even with dense full-aperture coherent arrays (Chew, 1995). With a single static Wi-Fi link, the measurement collapses a 3D nonlinear boundary-value problem into a tiny vector of complex numbers.

---

## 2. Scattering Regimes and Radar Cross Section ($\sigma_{\text{RCS}}$) at Wi-Fi Wavelengths

### 2.1 Definition of Radar Cross Section and Electrical Size Parameter

The **bistatic radar cross section** $\sigma_b(\hat{\mathbf{k}}_i, \hat{\mathbf{p}}_i; \hat{\mathbf{k}}_s, \hat{\mathbf{p}}_s)$ of a target is the effective isotropic intercept area that, if it re-radiated all intercepted power uniformly into $4\pi$ steradians, would produce the same far-field scattered power density at the receiver as the actual target (Knott, Shaeffer, & Tuley, 2004; Skolnik, 2008):

$$\sigma_b = \lim_{R \to \infty} 4\pi R^2 \frac{|\mathbf{E}_s(\hat{\mathbf{k}}_s) \cdot \hat{\mathbf{p}}_r|^2}{|\mathbf{E}_i(\hat{\mathbf{k}}_i)|^2} \qquad [\text{m}^2, \text{ or } \text{dBsm} = 10\log_{10}(\sigma_b / 1\text{ m}^2)]$$

When transmitter and receiver are collocated ($\hat{\mathbf{k}}_s = -\hat{\mathbf{k}}_i$), $\sigma_b$ reduces to the **monostatic RCS** $\sigma$. Strictly speaking, this far-field definition requires the target–antenna range $R$ to exceed the **Fraunhofer far-field distance**:

$$R \ge R_{\text{ff}} = \frac{2 D^2}{\lambda}$$

where $D$ is the target's largest illuminated dimension (for a $30\text{ cm}$ fixture at $5.20\text{ GHz}$, $R_{\text{ff}} = 3.12\text{ m}$—meaning typical indoor bench ranges of $1\text{--}3\text{ m}$ frequently sit in the Fresnel near-field transition, where phase curvature across the target modifies sidelobes and nulls!).

The physics of how an object scatters depends on its **dimensionless electrical size parameter**:

$$x = k_0 a = \frac{2\pi a}{\lambda}$$

where $a$ is a characteristic radius or half-dimension. Table 2 maps common indoor objects and bench fixtures across the three Wi-Fi bands: $2.45\text{ GHz}$ ($\lambda = 12.24\text{ cm}$; band edge $2.40\text{ GHz}$ has $\lambda = 12.49\text{ cm}$), $5.20\text{ GHz}$ ($\lambda = 5.77\text{ cm}$), and $6.00\text{ GHz}$ ($\lambda = 5.00\text{ cm}$).

| Physical Object / Fixture Feature | Radius / Half-Width $a$ | $x = k_0 a$ at 2.45 GHz | $x = k_0 a$ at 5.20 GHz | $x = k_0 a$ at 6.00 GHz | Dominant Scattering Regime |
| :--- | :---: | :---: | :---: | :---: | :--- |
| Cable / thin dipole rod | $0.5\text{ cm}$ | $0.26$ | $0.54$ | $0.63$ | Rayleigh $\to$ lower Mie |
| Wrist / coffee mug / bracket | $4.0\text{ cm}$ | $2.05$ | $4.36$ | $5.03$ | **Deep Mie / resonance** |
| Calibration sphere / human head | $10\text{ cm}$ | $5.13$ | $10.90$ | $12.58$ | **Upper Mie / creeping-wave transition** |
| Small lab plate / reflector ($30\text{ cm}$ wide) | $15\text{ cm}$ | $7.70$ | $16.35$ | $18.86$ | **Mie–Optical transition / PO diffraction** |
| Torso half-width / chair back | $20\text{ cm}$ | $10.27$ | $21.80$ | $25.15$ | **PO + resonant limbs/edges** |
| Door panel ($1\text{ m}$ wide) | $50\text{ cm}$ | $25.67$ | $54.49$ | $62.88$ | Optical / Physical Optics (narrow specular lobes) |

### 2.2 The Three Scattering Regimes and Exact Mie Creeping-Wave Oscillations

1. **Rayleigh Regime ($x = k_0 a \ll 1$):** The incident field is nearly uniform in phase across the object. The target responds as an induced electric and/or magnetic dipole, and its RCS scales steeply with the fourth power of frequency ($\sigma \propto \lambda^{-4} \propto f^4$). For a perfectly electrically conducting (PEC) sphere of radius $a$ (Balanis, 2012; Knott et al., 2004):
   $$\frac{\sigma_{\text{PEC, Rayleigh}}}{\pi a^2} = 9(k_0 a)^4 \qquad (k_0 a \ll 1)$$
   At Wi-Fi wavelengths, only tiny fasteners, wires, and sub-centimeter debris lie strictly in the Rayleigh regime.

2. **Mie / Resonance Regime ($0.5 \lesssim k_0 a \lesssim 10$):** The object's circumference is comparable to one to several wavelengths. Surface currents cannot be approximated locally; instead, the **front-surface specular reflection** interferes coherently with **creeping waves**—circumferential surface-guided waves launched at the shadow boundary that travel around the dark backside of the object and re-radiate toward the receiver. For a PEC sphere, the exact Mie multipole series (Mie, 1908; Balanis, 2012) is:
   $$\frac{\sigma}{\pi a^2} = \frac{1}{(k_0 a)^2} \left| \sum_{n=1}^{\infty} (-1)^n (2n+1)\left(a_n - b_n\right) \right|^2, \qquad a_n = \frac{\psi_n(k_0 a)}{\xi_n(k_0 a)}, \quad b_n = \frac{\psi_n'(k_0 a)}{\xi_n'(k_0 a)}$$
   where $\psi_n(x) = x j_n(x)$ and $\xi_n(x) = x h_n^{(2)}(x)$ are the Riccati–Bessel and outgoing Riccati–Hankel functions. Evaluating this exact series reveals dramatic non-monotonic oscillations even for the most symmetric body possible:
   - **First Mie resonance peak ($k_0 a = 1.03$):** $\frac{\sigma}{\pi a^2} = 3.655$ (**$+5.63\text{ dB}$** above the geometric optics cross section $\pi a^2$).
   - **First Mie destructive null ($k_0 a = 1.74$):** $\frac{\sigma}{\pi a^2} = 0.285$ (**$-5.45\text{ dB}$** below $\pi a^2$).
   - **Peak-to-null swing:** **$11.08\text{ dB}$** across a mere $1.69\times$ change in radius or frequency—smaller than the $2.12\times$ ratio between $2.45\text{ GHz}$ and $5.20\text{ GHz}$!

3. **Optical / Physical Optics Regime ($k_0 a \gg 1$):** Creeping waves attenuate exponentially around large smooth radii of curvature, so the PEC sphere's RCS damps smoothly toward its projected geometric area $\sigma \to \pi a^2$. However, **flat facets, edges, and compound shapes** do *not* settle to a flat isotropic value: their Physical Optics (PO) return concentrates into razor-sharp specular flashes surrounded by deep sinc-squared diffraction nulls.

### 2.3 Why Indoor Objects and Humans Exhibit $10\text{--}20+\text{ dB}$ Aspect Fluctuations

Look back at Table 2: everyday indoor objects (mugs, chair legs, metal brackets, laptops, dielectric blocks, limbs, torsos) sit **squarely in the Mie resonance and early Physical Optics diffraction regime** at $2.4\text{--}6\text{ GHz}$. Two compounding effects produce violent aspect sensitivity:

- **Composite interference (glint / scintillation):** A complex object such as a chair or a human body consists of multiple scattering centers (torso, head, limbs, edges) separated by several wavelengths ($d \sim 20\text{--}60\text{ cm} \approx 3\text{--}10\lambda$ at $5.2\text{ GHz}$). Rotating the object by only $\Delta\theta \sim \frac{\lambda}{2d} \approx 3^\circ\text{--}10^\circ$ reverses the relative phase of two scattering centers by $\pi$ radians, flipping constructive reinforcement into a deep $15\text{--}25\text{ dB}$ null.
- **Published human RCS baseline:** Electromagnetic modeling and chamber measurements (Dogaru, Nguyen, & Le, 2007; Knott et al., 2004) place the average monostatic human body RCS at $2.4\text{--}5\text{ GHz}$ roughly around **$-5\text{ to }0\text{ dBsm}$ ($0.3\text{--}1.0\text{ m}^2$)** broadside, spanning $-10\text{ to }+2\text{ dBsm}$ depending on aspect angle and posture, with limbs acting as resonant lossy dielectric cylinders ($k_0 a \approx 2\text{--}5$).
- **Flat-facet beamwidth trap:** Under Physical Optics, a flat metallic plate of width $L$ and area $A = L^2$ has monostatic RCS (Knott et al., 2004; Balanis, 2012):
  $$\sigma_{\text{plate}}(\theta) = \frac{4\pi A^2}{\lambda^2} \left[\frac{\sin(k_0 L \sin\theta)}{k_0 L \sin\theta}\right]^2 \cos^2\theta$$
  Because the wave makes a *two-way* trip across the plate ($2 k_0 \cdot \frac{L}{2}\sin\theta = k_0 L \sin\theta$), its monostatic $3\text{ dB}$ beamwidth is half that of a one-way antenna of the same width:
  $$\Delta\theta_{3\text{dB}} \approx 0.443\,\frac{\lambda}{L}\text{ rad}, \qquad \theta_{\text{1st null}} = \arcsin\!\left(\frac{\lambda}{2L}\right)$$
  For a modest $30 \times 30\text{ cm}$ flat aluminum plate at $5.20\text{ GHz}$, the specular peak is $+14.9\text{ dBsm}$ ($30.6\text{ m}^2$), **but its $3\text{ dB}$ beamwidth is just $4.9^\circ$ and its first deep null ($>20\text{ dB}$ drop) sits at $5.5^\circ$ off normal!** A swinging flat plate on a pendulum therefore turns its RCS on and off like a strobe light, confounding motion velocity with tilt jitter.

### 2.4 Designing a Calibrated Mechanical Lab Fixture for SeeFi Issue #1

SeeFi [Issue #1](https://github.com/pueo-labs/SeeFi/issues/1) explicitly requires a **controlled, non-person mechanical fixture** to evaluate whether a simple CSI change statistic reliably distinguishes labelled fixture motion from stationary/negative controls across days. Choosing the right canonical target geometry is critical—and requires distinguishing **monostatic** from **bistatic** Wi-Fi links!

Table 3 compares canonical PEC target geometries using verified Physical Optics formulas (Knott et al., 2004; Skolnik, 2008; Balanis, 2012), evaluated at $2.45\text{ GHz}$ and $5.20\text{ GHz}$.

| Canonical Target Geometry | Peak Monostatic RCS Formula | Representative Lab Dimension | Peak Monostatic RCS @ 2.45 GHz | Peak Monostatic RCS @ 5.20 GHz | Angular Tolerance & Bistatic Suitability ($\beta > 0^\circ$) |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Triangular trihedral corner reflector** (3 right isosceles triangles, inner leg $a$) | $\sigma = \dfrac{4\pi a^4}{3\lambda^2}$ | $a = 20\text{ cm}$<br>$a = 30\text{ cm}$ | $0.45\text{ m}^2$ ($-3.5\text{ dBsm}$)<br>$2.27\text{ m}^2$ ($+3.6\text{ dBsm}$) | $2.02\text{ m}^2$ ($+3.1\text{ dBsm}$)<br>$10.2\text{ m}^2$ ($+10.1\text{ dBsm}$) | **Broad monostatic cone ($\sim 40^\circ\text{--}50^\circ$)**, *but* retroreflective: reflects back to Tx ($\hat{\mathbf{k}}_s = -\hat{\mathbf{k}}_i$). **Excellent only for quasi-monostatic links** ($\beta$ small); drops steeply in wide-angle bistatic geometry! |
| **Square trihedral corner reflector** (3 squares, inner side $a$) | $\sigma = \dfrac{12\pi a^4}{\lambda^2}$ | $a = 20\text{ cm}$ | $4.03\text{ m}^2$ ($+6.1\text{ dBsm}$) | $18.1\text{ m}^2$ ($+12.6\text{ dBsm}$) | $+9.5\text{ dB}$ stronger than triangular trihedral of same $a$, narrower monostatic cone ($\sim 23^\circ$); **same retroreflective bistatic limitation**. |
| **Square flat metallic plate** (side $L$, area $A = L^2$) | $\sigma = \dfrac{4\pi A^2}{\lambda^2}$ | $L = 20\text{ cm}$<br>$L = 30\text{ cm}$ | $1.34\text{ m}^2$ ($+1.3\text{ dBsm}$)<br>$6.80\text{ m}^2$ ($+8.3\text{ dBsm}$) | $6.05\text{ m}^2$ ($+7.8\text{ dBsm}$)<br>$30.6\text{ m}^2$ ($+14.9\text{ dBsm}$) | **Poor repeatability as a moving target:** $3\text{ dB}$ beamwidth is only $7.3^\circ$ ($L=20\text{ cm}$) or $4.9^\circ$ ($L=30\text{ cm}$) at 5.2 GHz. Tiny wobble causes $>15\text{ dB}$ RCS dropouts. |
| **Vertical circular conducting cylinder** (radius $a$, height $L$, broadside) | $\sigma = \dfrac{2\pi a L^2}{\lambda}$ | $a = 5\text{ cm}, L = 40\text{ cm}$<br>$a = 7.5\text{ cm}, L = 50\text{ cm}$ | $0.41\text{ m}^2$ ($-3.9\text{ dBsm}$)<br>$0.96\text{ m}^2$ ($-0.2\text{ dBsm}$) | $0.87\text{ m}^2$ ($-0.6\text{ dBsm}$)<br>$2.04\text{ m}^2$ ($+3.1\text{ dBsm}$) | **Top choice for general bistatic indoor links:** $360^\circ$ omnidirectional in azimuth! By Kell's bistatic equivalence (1965), horizontal bistatic RCS scales smoothly as $\sigma_b(\beta) \approx \sigma_0 \cos(\beta/2)$ without sharp azimuth nulls. Only requires keeping the axis vertical (elevation $3\text{ dB}$ BW $\approx 3^\circ\text{--}8^\circ$). |
| **Conducting sphere** (radius $r$, optical limit $k_0 r \gg 1$) | $\sigma = \pi r^2$ | $r = 10\text{ cm}$<br>$r = 15\text{ cm}$ | $0.031\text{ m}^2$ ($-15.0\text{ dBsm}$)<br>$0.071\text{ m}^2$ ($-11.5\text{ dBsm}$) | $0.031\text{ m}^2$ ($-15.0\text{ dBsm}$)<br>$0.071\text{ m}^2$ ($-11.5\text{ dBsm}$) | **Fully isotropic in azimuth & elevation** and nearly constant across bistatic angle $\beta$ (until Babinet forward scatter). Tradeoff: low RCS ($\sim 15\text{ dB}$ below a human torso), making it an ideal **low-SNR stress-test target**. |

**Key Fixture-Design Takeaways for SeeFi Issue #1:**
1. **Match the target to the Tx–Rx geometry:** A **triangular trihedral corner reflector** ($a = 20\text{--}30\text{ cm}$) is the classic radar calibration standard *when Tx and Rx are closely spaced* (quasi-monostatic, $\beta \lesssim 15^\circ$). On a typical separated indoor Wi-Fi link ($R_0 = 3\text{--}5\text{ m}$, $\beta \in [40^\circ, 150^\circ]$), a trihedral retroreflects back toward the transmitter rather than the receiver! For separated Tx–Rx links, a **vertical metallic cylinder** (e.g., an aluminum or foil-wrapped rigid tube of radius $a = 5\text{--}7.5\text{ cm}$, height $L = 40\text{--}50\text{ cm}$, yielding human-comparable RCS of $-4\text{ to }+3\text{ dBsm}$) mounted upright on a low-permittivity linear rail (wood/PVC/belt-driven stage with stepper motor shielded or positioned out of the primary scattering zone) delivers rock-solid, aspect-invariant azimuth scattering across the full travel path.
2. **Avoid swinging flat plates and uncharacterized water jugs as primary calibration targets:** Flat plates turn sub-degree yaw errors into $>15\text{ dB}$ RCS spikes; uncalibrated aqueous dielectric bottles exhibit strong internal Mie cavity resonances ($\varepsilon_r' \approx 75\text{--}78$ for pure water at $2.45\text{ GHz}$) that shift rapidly with frequency and temperature. Keep a **water-filled cylindrical phantom** only as an optional *secondary* dielectric comparison once the metallic cylinder baseline is characterized.
3. **Control the actuator's own electromagnetic signature:** A bare stepper motor, metal leadscrew, or unshielded PWM motor driver creates both time-varying metallic scatter *and* conducted/radiated RF switching noise. Drive the fixture carriage via a non-conductive belt or nylon cord with the motor housed behind RF absorber or outside the primary test zone, and log **motor-running / carriage-disconnected** as an explicit negative control!

---

## 3. Vector Polarization and Depolarization Physics

Electromagnetic waves in free space are transverse **vector** fields ($\hat{\mathbf{k}} \cdot \mathbf{E} = 0$), not scalar pressures. Treating a Wi-Fi channel as a scalar complex gain $H(f)$ silently projects a 2D vector scattering process onto the single polarization vector of the receive antenna.

### 3.1 Jones Vectors, Stokes Parameters, and the $2 \times 2$ Sinclair Scattering Matrix

In a transverse orthonormal basis $(\hat{\mathbf{h}}, \hat{\mathbf{v}})$ perpendicular to the propagation direction $\hat{\mathbf{k}}$ (with $\hat{\mathbf{h}} \times \hat{\mathbf{v}} = \hat{\mathbf{k}}$), a fully polarized monochromatic plane wave is represented by its **Jones vector**:

$$\mathbf{E} = \begin{bmatrix} E_H \\ E_V \end{bmatrix} = \begin{bmatrix} |E_H| e^{j\phi_H} \\ |E_V| e^{j\phi_V} \end{bmatrix}$$

When scattering through random indoor clutter or summing statistically fluctuating multipath components, the wave becomes **partially polarized**, which cannot be described by a single deterministic Jones vector. Instead, time- or ensemble-averaged polarization state is captured by the four real **Stokes parameters** (Balanis, 2012; Cloude, 2009):

$$\mathbf{g} = \begin{bmatrix} S_0 \\ S_1 \\ S_2 \\ S_3 \end{bmatrix} = \begin{bmatrix} \langle |E_H|^2 + |E_V|^2 \rangle \\ \langle |E_H|^2 - |E_V|^2 \rangle \\ 2\,\text{Re}\langle E_H E_V^* \rangle \\ 2\,\text{Im}\langle E_H E_V^* \rangle \end{bmatrix}$$

Here $S_0$ is total wave intensity, $S_1$ measures horizontal vs. vertical preference, $S_2$ measures $+45^\circ$ vs. $-45^\circ$ slant preference, and $S_3$ measures right-hand vs. left-hand circular handedness. The **degree of polarization** is

$$p = \frac{\sqrt{S_1^2 + S_2^2 + S_3^2}}{S_0} \in [0, 1]$$

with $p = 1$ for a pure monochromatic state and $p = 0$ for completely unpolarized (randomly depolarized) energy.

Any deterministic linear scatterer transforms the incident Jones vector $\mathbf{E}^i$ into the far-field scattered Jones vector $\mathbf{E}^s$ through the **$2 \times 2$ complex Sinclair scattering matrix** $\mathbf{S}$ (Sinclair, 1950; Knott et al., 2004):

$$\begin{bmatrix} E_H^s \\ E_V^s \end{bmatrix} = \frac{e^{-j k_0 R}}{R} \begin{bmatrix} S_{HH} & S_{HV} \\ S_{VH} & S_{VV} \end{bmatrix} \begin{bmatrix} E_H^i \\ E_V^i \end{bmatrix}$$

where each element relates directly to polarization-specific RCS via $\sigma_{pq} = 4\pi |S_{pq}|^2$ ($p, q \in \{H, V\}$):
- **Diagonal terms ($S_{HH}, S_{VV}$):** Co-polarized scattering (incident and scattered polarizations parallel).
- **Off-diagonal terms ($S_{HV}, S_{VH}$):** Cross-polarized (depolarizing) scattering. By Lorentz reciprocity in a linear, isotropic, passive medium, **$S_{HV} = S_{VH}$ in monostatic backscatter** (in the Backscatter Alignment convention), but in **general bistatic Wi-Fi geometry**, $S_{HV} \neq S_{VH}$ unless the scene exhibits symmetry with respect to the scattering plane.

Canonical examples make the matrix concrete:
- **Flat plate / sphere / trihedral (odd bounces):** $\mathbf{S} \propto \begin{bmatrix} 1 & 0 \\ 0 & 1 \end{bmatrix}$ (in FSA/BSA conventions with appropriate sign; preserves linear polarization, flips circular handedness).
- **Dihedral corner (even bounce, wall–floor junction) rotated by angle $\alpha$ about the line of sight:** $\mathbf{S} \propto \begin{bmatrix} \cos 2\alpha & \sin 2\alpha \\ \sin 2\alpha & -\cos 2\alpha \end{bmatrix}$—at $\alpha = 45^\circ$, a purely vertically polarized incident wave is **100% converted into horizontal polarization** ($S_{VV} = 0, |S_{HV}| = 1$)!

### 3.2 Indoor Multipath Depolarization and Dipole Rotation Fading

A single linearly polarized receive antenna with unit complex polarization vector $\hat{\mathbf{p}}_r$ extracts only the scalar projection $V_{\text{oc}} \propto \hat{\mathbf{p}}_r \cdot \mathbf{E}_{\text{tot}}$. The resulting **Polarization Loss Factor (PLF)** is (Balanis, 2016):

$$\text{PLF} = |\hat{\mathbf{p}}_r \cdot \hat{\mathbf{p}}_{\text{wave}}|^2 \qquad \xrightarrow{\text{two linear dipoles tilted by }\psi} \qquad \text{PLF} = \cos^2\psi$$

In an indoor room, even when Tx and Rx antennas start vertically aligned ($\psi = 0^\circ$), multipath strongly depolarizes the channel via three physical mechanisms:
1. **Oblique Fresnel reflection:** At any oblique reflection plane not aligned with $\hat{\mathbf{h}}$ or $\hat{\mathbf{v}}$, the Fresnel reflection coefficients for parallel ($R_\parallel$) and perpendicular ($R_\perp$) components differ in both magnitude and phase (most starkly near Brewster's angle, where $R_\parallel \to 0$ for a dielectric wall while $R_\perp$ remains large), rotating the polarization ellipse.
2. **Edge diffraction and thin conductive structures:** Window frames, table legs, rebar, door hinges, and tilted laptop screens act as parasitic wire/slot scatterers that re-radiate preferentially along their own structural axis, strongly populating $S_{HV}$ and $S_{VH}$.
3. **Multiple reflections:** Sequential oblique bounces randomize the polarization vector across the Poincaré sphere.

Empirical indoor channel measurements quantify this via **Cross-Polarization Discrimination** ($\text{XPD} = 10\log_{10}(P_{\text{co-pol}} / P_{\text{cross-pol}})$). While unobstructed free-space links maintain $\text{XPD} \gtrsim 20\text{--}30\text{ dB}$, cluttered indoor Wi-Fi environments typically exhibit **$\text{XPD} \approx 3\text{--}15\text{ dB}$** (commonly $5\text{--}11\text{ dB}$ in NLoS clutter), with stronger depolarization at $5\text{ GHz}$ than at $2.4\text{ GHz}$ because identical surface roughness and structural detail are twice as large electrically.

**Operational consequences for SeeFi:**
- **Antenna orientation is a first-order confounder:** Tilting a linearly polarized rubber-duck dipole on a HackRF Pro or Wi-Fi test node by $60^\circ$ drops direct-path power by $-6\text{ dB}$ ($\cos^2 60^\circ = 0.25$); tilting near $90^\circ$ can drop the direct path by $15\text{--}25\text{ dB}$ while *boosting* cross-polarized multipath reflections—creating massive amplitude and CSI changes with **zero target motion in the room**.
- **Polarization fading vs. target motion:** Because different multipath rays arrive with different polarization states, rotating the receive antenna changes the relative weights of the paths in $H(f) = \sum_k (\hat{\mathbf{p}}_r \cdot \mathbf{E}_k) e^{-j2\pi f \tau_k}$, shifting frequency-selective deep fades across subcarriers.
- **Bench requirement:** Both Issue #1 and Issue #2 lab setups must mechanically **lock and record antenna polarization and orientation** (e.g., vertical dipole on a fixed tripod/clamp, never handheld or dangling on a flexible SMA pigtail).

---

## 4. Bistatic Radar Energetics and the $1/(R_T^2 R_R^2)$ Cliff

Passive Wi-Fi sensing is physically a **bistatic radar** (Willis, 2005; Cherniakov, 2007): the transmitter (Tx) and receiver (Rx) are separated by a baseline distance $R_0$, while a target at distances $R_T$ from Tx and $R_R$ from Rx subtends the **bistatic angle** $\beta = \angle(\text{Tx}, \text{Target}, \text{Rx})$.

```text
                       Target (RCS = sigma_b)
                             /  \
                         RT / β  \ RR
                           /      \
             Tx ----------+--------+---------- Rx
                         Baseline R0
```

### 4.1 Derivation of the Bistatic Radar Equation

Assume a transmitter radiating power $P_t$ through an antenna of gain $G_t(\hat{\mathbf{k}}_i)$ toward the target, and a receiver with gain $G_r(\hat{\mathbf{k}}_s)$ toward the target and total system/propagation loss factor $L \ge 1$:

1. **Incident power flux density at the target:**
   $$S_i = \frac{P_t G_t}{4\pi R_T^2} \qquad [\text{W/m}^2]$$
2. **Power effectively intercepted and re-radiated isotropically toward Rx:** By definition of bistatic RCS $\sigma_b$, the scattered flux density arriving at the receiver is
   $$S_r = \frac{S_i \sigma_b}{4\pi R_R^2} = \frac{P_t G_t \sigma_b}{(4\pi)^2 R_T^2 R_R^2}$$
3. **Power captured by the receive antenna effective aperture** $A_e = \frac{\lambda^2 G_r}{4\pi}$ (including loss factor $L$):
   $$P_r^{\text{scat}} = \frac{S_r A_e}{L} = \frac{P_t G_t G_r \lambda^2 \sigma_b}{(4\pi)^3 R_T^2 R_R^2 L}$$

This is the fundamental **bistatic radar equation** (Willis, 2005). Contrast it against the **Friis transmission equation** for the direct Line-of-Sight (LOS) path of length $R_0$ (with antenna gains $G_t^{\text{LOS}}, G_r^{\text{LOS}}$ and loss $L_0$):

$$P_r^{\text{LOS}} = \frac{P_t G_t^{\text{LOS}} G_r^{\text{LOS}} \lambda^2}{(4\pi R_0)^2 L_0}$$

### 4.2 Dynamic-to-Static Ratio (DSR) and the Dynamic-Range Bottleneck

Dividing the scattered dynamic power by the direct-path static power yields the **Signal-to-Direct-Path Ratio**, or **Dynamic-to-Static Ratio (DSR)**:

$$\text{DSR} \equiv \frac{P_r^{\text{scat}}}{P_r^{\text{LOS}}} = \left(\frac{G_t^{\text{scat}} G_r^{\text{scat}}}{G_t^{\text{LOS}} G_r^{\text{LOS}}} \cdot \frac{L_0}{L}\right) \frac{\sigma_b R_0^2}{4\pi R_T^2 R_R^2}$$

Two remarkable physical properties jump out immediately:
1. **The $\lambda^2$ factors cancel identically!** For fixed omnidirectional gains, frequency enters the DSR *only* through the frequency dependence of $\sigma_b(f)$ (flat $\lambda^0$ for an optical sphere, $\lambda^{-1}$ for a vertical cylinder, $\lambda^{-2}$ for specular plates or forward scatter, $\lambda^{-4}$ for Rayleigh scatterers).
2. **The $1/(R_T^2 R_R^2)$ cliff:** Whereas the direct path decays as $1/R_0^2$ ($-6\text{ dB}$ per doubling of distance), an off-axis scattered reflection decays as $1/(R_T^2 R_R^2)$—**$-12\text{ dB}$ per doubling of target range** (a fourth-power law when $R_T \approx R_R$)!

Table 4 evaluates the exact link budget and DSR for an indoor Wi-Fi link with baseline $R_0 = 4.0\text{ m}$, $P_t = +15\text{ dBm}$ ($31.6\text{ mW}$), omnidirectional dipole gains $G_t = G_r = +2\text{ dBi}$ ($L = L_0 = 1$), at $2.45\text{ GHz}$ ($P_r^{\text{LOS}} = -33.3\text{ dBm}$) and $5.20\text{ GHz}$ ($P_r^{\text{LOS}} = -39.8\text{ dBm}$).

| Target Geometry & Location (Baseline $R_0 = 4.0\text{ m}$) | $R_T, R_R$ | Bistatic $\sigma_b$ | DSR ($P_r^{\text{scat}} / P_r^{\text{LOS}}$) | $P_r^{\text{scat}}$ @ 2.45 GHz | $P_r^{\text{scat}}$ @ 5.20 GHz |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Forward-scatter crossing** ($20\times 20\text{ cm}$ opaque target, $\beta = 180^\circ$) | $2.0\text{ m}, 2.0\text{ m}$ | $1.34\text{ m}^2$ (2.45 GHz)<br>$6.05\text{ m}^2$ (5.20 GHz) | **$-9.7\text{ dB}$** (2.45 GHz)<br>**$-3.2\text{ dB}$** (5.20 GHz)\* | $-43.0\text{ dBm}$ | $-43.0\text{ dBm}$ |
| **Midpoint off-axis $1.5\text{ m}$** ($0.40\text{ m}^2$ / $-4\text{ dBsm}$ vertical cylinder) | $2.5\text{ m}, 2.5\text{ m}$ | $0.40\text{ m}^2$ | **$-18.9\text{ dB}$** | $-52.1\text{ dBm}$ | $-58.7\text{ dBm}$ |
| **Midpoint off-axis $1.5\text{ m}$** ($20\text{ cm}$ dia. PEC sphere, $-15\text{ dBsm}$) | $2.5\text{ m}, 2.5\text{ m}$ | $0.031\text{ m}^2$ | **$-29.9\text{ dB}$** | $-63.2\text{ dBm}$ | $-69.7\text{ dBm}$ |
| **Off-axis $3.5\text{ m}$** ($0.40\text{ m}^2$ fixture) | $4.0\text{ m}, 4.0\text{ m}$ | $0.40\text{ m}^2$ | **$-27.0\text{ dB}$** | $-60.3\text{ dBm}$ | $-66.8\text{ dBm}$ |
| **Room corner** ($0.40\text{ m}^2$ fixture) | $5.0\text{ m}, 5.0\text{ m}$ | $0.40\text{ m}^2$ | **$-30.9\text{ dB}$** | $-64.2\text{ dBm}$ | $-70.7\text{ dBm}$ |
| **Room corner** ($20\text{ cm}$ dia. PEC sphere, $-15\text{ dBsm}$) | $5.0\text{ m}, 5.0\text{ m}$ | $0.031\text{ m}^2$ | **$-41.9\text{ dB}$** | $-75.2\text{ dBm}$ | $-81.8\text{ dBm}$ |
| **Far scatterer** (small $-20\text{ dBsm}$ limb/object) | $6.0\text{ m}, 6.0\text{ m}$ | $0.010\text{ m}^2$ | **$-50.1\text{ dB}$** | $-83.4\text{ dBm}$ | $-89.9\text{ dBm}$ |

*\*At $5.20\text{ GHz}$, exact Fresnel diffraction for an equal-area circular disk gives $\text{DSR} = -3.35\text{ dB}$ vs. $-3.18\text{ dB}$ from far-field Babinet—agreement within $0.17\text{ dB}$.*

**Why this table exposes the central hardware bottleneck of passive Wi-Fi sensing:**
Notice that in the room corners, $P_r^{\text{scat}}$ is still $-64\text{ to }-82\text{ dBm}$—seemingly well above a narrowband thermal noise floor! Yet the receiver is **simultaneously illuminated by the direct LOS signal at $-33\text{ to }-40\text{ dBm}$** (plus strong static wall reflections), which sets the front-end Automatic Gain Control (AGC) ceiling so the ADC does not clip.
- **SDR ADC quantization limit:** An ideal $N$-bit uniform ADC sampling a full-scale sine wave achieves a Signal-to-Quantization-Noise Ratio of
  $$\text{SQNR}_{\text{ideal}} = 6.02\,N + 1.76\text{ dB}$$
  For an **8-bit SDR** (such as **HackRF Pro** in its standard 8-bit I/Q mode up to $20\text{ Msps}$), ideal full-scale SQNR is **$49.9\text{ dB}$**—and once practical Effective Number of Bits ($\text{ENOB} \approx 7\text{--}7.5$) and $10\text{--}12\text{ dB}$ Peak-to-Average Power Ratio (PAPR) backoff for OFDM Wi-Fi frames are subtracted, the usable instantaneous dynamic range before FFT processing gain shrinks to roughly **$32\text{--}38\text{ dB}$**! (HackRF Pro's extended-precision 16-bit mode at reduced sample rates raises ENOB to $\sim 9\text{--}11\text{ bits}$, extending ideal SQNR to $56\text{--}68\text{ dB}$, at the cost of narrower instantaneous bandwidth; Great Scott Gadgets, 2026.)
- **COTS Wi-Fi NIC AGC quantization:** Commodity Wi-Fi chips (e.g., ESP32 / Intel / Nexmon) clamp their LNA/VGA gain to the dominant direct path in discrete $1\text{--}3\text{ dB}$ AGC steps and typically export CSI with 8- to 12-bit fixed-point I/Q precision per subcarrier. Consequently, off-axis target reflections sitting at **$-30\text{ to }-50\text{ dB}$ DSR** are pushed straight into quantization noise, and a single discrete AGC step ($\pm 1\text{--}2\text{ dB}$) on the static path swamps a $-30\text{ dB}$ dynamic reflection by $10\text{--}20\text{ dB}$ unless AGC gain state is explicitly tracked or locked!

### 4.3 Forward-Scatter Enhancement (Babinet's Principle) and Its Exact Link to Fresnel Zones

Table 4 reveals a striking asymmetry: the *same* small $20\times 20\text{ cm}$ target produces a massive **$-3.2\text{ dB}$ DSR** when crossing the Tx–Rx baseline ($\beta = 180^\circ$) at $5.20\text{ GHz}$, yet drops by $20\text{--}40\text{ dB}$ once moved off-axis.

The physical cause is **forward-scatter enhancement**, governed by **Babinet's principle** (Glaser, 1985; Willis, 2005; Cherniakov, 2007). In the exact forward-scatter direction ($\beta \to 180^\circ$), an opaque obstacle of silhouette area $A$ (projected perpendicular to the Tx–Rx baseline) must generate a scattered wave that cancels the incident wave behind it to form a shadow. By Babinet's principle, that shadow-forming scattered wave equals the far-field diffraction pattern of an identical aperture of area $A$ in an opaque screen, yielding a peak forward-scatter RCS of:

$$\sigma_{\text{FS}} = \frac{4\pi A^2}{\lambda^2} \qquad (\beta = 180^\circ)$$

Remarkably, $\sigma_{\text{FS}}$ depends **only on the silhouette area $A$ and wavelength $\lambda$**—not on whether the obstacle is aluminum, brick, radar-absorbing foam, or aqueous tissue (hence stealth shaping and RAM fail in forward-scatter radar).

Substituting $\sigma_{\text{FS}}$ into our DSR expression at the baseline ($R_0 = R_T + R_R$) produces an exact algebraic bridge to the **first Fresnel zone radius** $r_{F1} = \sqrt{\lambda \frac{R_T R_R}{R_T + R_R}}$:

$$\text{DSR}_{\text{FS, far-field}} = \frac{\left(\frac{4\pi A^2}{\lambda^2}\right)(R_T + R_R)^2}{4\pi R_T^2 R_R^2} = \left(\frac{A}{\lambda \frac{R_T R_R}{R_T + R_R}}\right)^2 = \left(\frac{A}{r_{F1}^2}\right)^2$$

When the silhouette stays smaller than the first Fresnel zone ($A \ll \pi r_{F1}^2$, the Fraunhofer regime), Babinet's far-field formula is exact. As $A$ approaches $\pi r_{F1}^2$ (for example, a $30\times 30\text{ cm}$ plate at $5.20\text{ GHz}$ with $R_T = R_R = 2\text{ m}$, where $r_{F1} = 24.0\text{ cm}$), Fresnel phase curvature across the silhouette takes over; for a centered circular disk of area $A$, exact scalar Huygens–Fresnel diffraction gives $\text{DSR}_{\text{FS, exact}} = 4\sin^2\!\left(\frac{A}{2r_{F1}^2}\right)$, which matches $(A/r_{F1}^2)^2$ for small $A$ and peaks at $4$ ($+6.0\text{ dB}$, when blocking the entire first Fresnel zone flips the total field phase by $\pi$, yielding vector change $|\Delta E| = 2|E_0|$).

**Experimental trap for SeeFi:** Because forward scatter is so much stronger than off-axis bistatic scatter, a fixture or person **crossing the Tx–Rx line of sight** produces an easy, huge perturbation—giving a wildly optimistic false impression of sensing range. Any honest evaluation of Issue #1 must explicitly separate **baseline-crossing (forward-scatter) trials** from **off-axis trials** at documented $(R_0, R_T, R_R, \beta)$ coordinates!

---

## 5. Thermodynamics, Fundamental Noise Floors, and Oscillator Phase Noise

Even when direct-path interference is absent (as in receive-only spectrum monitoring for Issue #2), receiver sensitivity is bounded by statistical mechanics, RF front-end thermodynamics, and local-oscillator (LO) spectral purity.

### 5.1 Johnson–Nyquist Thermal Noise and Minimum Discernible Signal (MDS)

Random thermal agitation of charge carriers in any dissipative conductor at physical temperature $T$ generates available noise power spectral density governed by Planck's blackbody law (Nyquist, 1928; Johnson, 1928):

$$S_P(f) = \frac{hf}{\exp\!\left(\frac{hf}{k_B T}\right) - 1} \qquad [\text{W/Hz}]$$

where $h = 6.62607015 \times 10^{-34}\text{ J}\cdot\text{s}$ and $k_B = 1.380649 \times 10^{-23}\text{ J/K}$. At Wi-Fi frequencies and standard IEEE reference temperature $T_0 = 290\text{ K}$:

$$\frac{hf}{k_B T_0} = 8.61 \times 10^{-4} \ll 1 \qquad (\text{at } f = 5.20\text{ GHz})$$

Thus the classical equipartition limit holds to better than $0.05\%$:

$$N_0 = k_B T_0 = 4.0039 \times 10^{-21}\text{ W/Hz} = -173.98\text{ dBm/Hz} \approx -174\text{ dBm/Hz}$$

For a receiver of total noise figure $\text{NF}$ (in dB), equivalent noise resolution bandwidth $\text{RBW}$ (in Hz), and required post-processing detection threshold $\text{SNR}_{\min}$ (in dB), the **Minimum Discernible Signal (MDS)** referenced to the antenna input port is (Pozar, 2011):

$$\text{MDS}\text{ [dBm]} = -174 + 10\log_{10}(\text{RBW}) + \text{NF} + \text{SNR}_{\min}$$

Table 5 illustrates thermal noise floors and MDS across typical SeeFi measurement bandwidths assuming a representative wideband SDR noise figure of $\text{NF} = 8\text{ dB}$ and $\text{SNR}_{\min} = 10\text{ dB}$ (illustrative reference values, not measured HackRF Pro specs):

| Effective Resolution Bandwidth (RBW) | Context | Thermal Noise Floor ($-174 + 10\log_{10}\text{RBW} + \text{NF}$) | Illustrative MDS ($\text{SNR}_{\min} = 10\text{ dB}$) |
| :--- | :--- | :---: | :---: |
| $1\text{ kHz}$ | Narrowband FFT spectrum bin (Issue #2) | $-136.0\text{ dBm}$ | $-126.0\text{ dBm}$ |
| $10\text{ kHz}$ | Fast wideband sweep bin | $-126.0\text{ dBm}$ | $-116.0\text{ dBm}$ |
| $312.5\text{ kHz}$ | Single IEEE 802.11a/g/n/ac OFDM subcarrier | $-111.0\text{ dBm}$ | $-101.0\text{ dBm}$ |
| $20\text{ MHz}$ | Full 20 MHz Wi-Fi channel | $-93.0\text{ dBm}$ | $-83.0\text{ dBm}$ |

### 5.2 Friis Cascaded Noise Figure and Antenna Impedance Mismatch

Every component in a receiver chain degrades SNR according to its **noise factor** $F = \text{SNR}_{\text{in}} / \text{SNR}_{\text{out}} \ge 1$ ($\text{NF} = 10\log_{10} F$). For a cascade of $M$ stages with noise factors $F_1, F_2, \dots, F_M$ and available power gains $G_1, G_2, \dots, G_M$, **Friis's formula** (Friis, 1944; Pozar, 2011) proves that the first stage dominates:

$$F_{\text{tot}} = F_1 + \frac{F_2 - 1}{G_1} + \frac{F_3 - 1}{G_1 G_2} + \dots + \frac{F_M - 1}{\prod_{i=1}^{M-1} G_i}$$

Crucially, any **passive lossy element** (coax cable, adapter, bandpass filter, RF switch) at physical temperature $T_0$ with insertion loss $L > 1$ ($G = 1/L$) has noise factor identically equal to its loss: $F_{\text{passive}} = L$. Placed *before* the first amplifier, every $1\text{ dB}$ of cable loss adds a full $1\text{ dB}$ directly to the system noise figure—and **no amount of downstream gain or DSP can ever restore SNR lost ahead of the first LNA**. Consider a receiver with $\text{NF}_{\text{Rx}} = 10\text{ dB}$ ($F = 10$), a $3.0\text{ dB}$ coax run ($L = 10^{0.3} = 1.995, G = 0.5012$), and an optional external LNA ($G_{\text{LNA}} = 20\text{ dB} = 100$, $\text{NF}_{\text{LNA}} = 1.5\text{ dB} \implies F = 1.413$):

- **Coax $\to$ Receiver (no LNA):** $F_{\text{tot}} = 1.995 + \frac{10 - 1}{0.5012} = 19.95 \implies \mathbf{\text{NF}_{\text{tot}} = 13.00\text{ dB}}$.
- **Coax $\to$ LNA $\to$ Receiver (LNA at SDR end):** $F_{\text{tot}} = 1.995 + \frac{1.413 - 1}{0.5012} + \frac{10 - 1}{0.5012 \times 100} = 2.998 \implies \mathbf{\text{NF}_{\text{tot}} = 4.77\text{ dB}}$.
- **LNA $\to$ Coax $\to$ Receiver (LNA right at the antenna):** $F_{\text{tot}} = 1.413 + \frac{1.995 - 1}{100} + \frac{10 - 1}{100 \times 0.5012} = 1.602 \implies \mathbf{\text{NF}_{\text{tot}} = 2.05\text{ dB}}$.

**Caveat on external LNAs indoors:** Adding $20\text{ dB}$ of front-end gain lowers the thermal floor by $11\text{ dB}$, *but* also boosts strong nearby Wi-Fi/cellular transmitters by $20\text{ dB}$, reducing the receiver's 1-dB compression point ($P_{1\text{dB}}$) and third-order intercept ($\text{IIP}_3$) by $20\text{ dB}$ and risking ADC clipping or intermodulation distortion. In an already interference-rich indoor room, an LNA without a band-selective filter often *worsens* real dynamic range!

**Antenna impedance mismatch ($S_{11}$ / VSWR):** If an antenna with complex impedance $Z_A$ connects to a $Z_0 = 50\,\Omega$ line, the voltage reflection coefficient is $\Gamma = S_{11} = \frac{Z_A - Z_0}{Z_A + Z_0}$ and the Voltage Standing Wave Ratio is $\text{VSWR} = \frac{1 + |\Gamma|}{1 - |\Gamma|}$. The fraction of incident signal power reflected away produces a **Mismatch Loss**:

$$\text{ML}\text{ [dB]} = -10\log_{10}\!\left(1 - |\Gamma|^2\right)$$

- $\text{VSWR} = 1.5$ ($\text{Return Loss } 14.0\text{ dB}$) $\implies \text{ML} = 0.18\text{ dB}$ (negligible).
- $\text{VSWR} = 2.0$ ($\text{Return Loss } 9.5\text{ dB}$) $\implies \text{ML} = 0.51\text{ dB}$.
- $\text{VSWR} = 3.0$ ($\text{Return Loss } 6.0\text{ dB}$, common when using a $2.4\text{ GHz}$ whip at $5.2\text{ GHz}$ or near metal surfaces) $\implies \text{ML} = 1.25\text{ dB}$.
- $\text{VSWR} = 5.0$ ($\text{Return Loss } 3.5\text{ dB}$) $\implies \text{ML} = 2.55\text{ dB}$—plus reactive mistuning pulls the LNA source impedance away from its optimal noise-match reflection coefficient $\Gamma_{\text{opt}}$, degrading noise figure even further than $\text{ML}$ alone (Pozar, 2011).

### 5.3 Oscillator Phase Noise (Leeson's Equation) and Reciprocal Mixing

An ideal Local Oscillator (LO) outputs a spectral impulse $\delta(f - f_{\text{LO}})$. A real hardware synthesizer outputs random phase jitter $\phi(t)$ that spreads carrier energy into continuous **phase-noise sidebands** quantified as Single-Sideband (SSB) phase noise $\mathcal{L}(\Delta f)$ in $\text{dBc/Hz}$ (power in a $1\text{ Hz}$ bandwidth at offset $\Delta f$ relative to carrier power).

For a free-running feedback oscillator of carrier frequency $f_0$, loaded resonator quality factor $Q_L$, amplifier noise factor $F$, available signal power $P_{\text{sav}}$, and active-device $1/f$ flicker corner frequency $f_c$, **Leeson's equation** (Leeson, 1966; Pozar, 2011) predicts the three classic asymptotic spectral regions:

$$\mathcal{L}(\Delta f) = 10\log_{10}\!\left\{\frac{F k_B T_0}{2 P_{\text{sav}}} \left[1 + \left(\frac{f_0}{2 Q_L \Delta f}\right)^2\right] \left(1 + \frac{f_c}{|\Delta f|}\right)\right\} \qquad [\text{dBc/Hz}]$$

- **Close-in flicker FM ($\Delta f < f_c$ and $\Delta f < f_0 / (2 Q_L)$):** slopes at **$-30\text{ dB/decade}$ ($1/\Delta f^3$)**.
- **White FM ($f_c < \Delta f < f_0 / (2 Q_L)$):** slopes at **$-20\text{ dB/decade}$ ($1/\Delta f^2$)**; higher $Q_L$ directly lowers this region by $20\log_{10} Q_L$.
- **Far-out thermal phase floor ($\Delta f \gg f_0 / (2 Q_L)$):** flattens to white PM at $\frac{F k_B T_0}{2 P_{\text{sav}}}$ (**$0\text{ dB/decade}$**).

*(In PLL-synthesized SDRs such as the HackRF Pro—which locks its RF synthesizer to an onboard TCXO—the feedback loop suppresses close-in VCO phase noise inside the PLL loop bandwidth to the scaled TCXO reference + charge-pump noise floor, while outside the loop bandwidth the VCO's free-running Leeson skirt re-emerges.)*

**Reciprocal Mixing — How Strong Neighbors Fake a Rising Noise Floor:**
In a heterodyne or zero-IF SDR mixer, the RF input spectrum is convolved with the LO spectrum. When a strong nearby transmitter (an adjacent-channel Wi-Fi AP, Bluetooth burst, or cellular handset) of power $P_{\text{interferer}}$ (dBm) arrives at frequency offset $\Delta f$ from the desired weak signal, it mixes with the receiver's own LO phase-noise skirt $\mathcal{L}(\Delta f)$ and pours broadband noise directly on top of the desired frequency bin (Pozar, 2011):

$$N_{\text{RM}}\text{ [dBm/Hz]} = P_{\text{interferer}}\text{ [dBm]} + \mathcal{L}(\Delta f)\text{ [dBc/Hz]}$$

The total effective noise floor is the linear power sum $N_{\text{tot}} = 10\log_{10}\!\left(10^{N_{\text{th}}/10} + 10^{N_{\text{RM}}/10}\right)$.

*Worked indoor example:* Suppose a receiver has an intrinsic thermal noise floor of $N_{\text{th}} = -174 + 8 = -166\text{ dBm/Hz}$, and an adjacent-channel Wi-Fi router sits $1\text{ m}$ away delivering $P_{\text{interferer}} = -20\text{ dBm}$ at offset $\Delta f = 100\text{ kHz}$ where the SDR's LO phase noise is $\mathcal{L}(100\text{ kHz}) = -95\text{ dBc/Hz}$:

$$N_{\text{RM}} = -20 + (-95) = -115\text{ dBm/Hz}$$

That reciprocal-mixing noise floor is **$+51\text{ dB}$ above the thermal floor**, wiping out any weak signal within $50\text{ dB}$ of thermal noise! Even a much milder $-45\text{ dBm}$ interferer at $1\text{ MHz}$ offset with $\mathcal{L}(1\text{ MHz}) = -115\text{ dBc/Hz}$ gives $N_{\text{RM}} = -160\text{ dBm/Hz}$, raising the effective noise floor by **$+7.0\text{ dB}$**. On a SeeFi waterfall, reciprocal mixing manifests as a sudden horizontal "curtain" of elevated noise across many adjacent bins every time a strong nearby burst transmits—**an instrumental artifact of the receiver's LO, not wideband radio energy actually present in those bins**.

### 5.4 Coherent Integration vs. Incoherent (Video) Averaging

Signal processing cannot rewrite thermodynamics, and the distinction between **coherent** and **incoherent** averaging is routinely misunderstood in SDR waterfalls and Wi-Fi sensing pipelines (Skolnik, 2008):

| Property | Coherent Integration (Complex I/Q Vector Sum) | Incoherent / Video Averaging (Power / Magnitude-Squared Sum) |
| :--- | :--- | :--- |
| **Estimator** | $Z_{\text{coh}} = \frac{1}{N}\sum_{n=1}^{N} x[n]\,e^{-j\hat{\phi}_n}$ | $\bar{P}_{\text{inc}} = \frac{1}{N}\sum_{n=1}^{N} \lvert x[n]\rvert^2$ |
| **Mean Signal vs. Mean Noise** | Signal amplitude $\propto 1$, noise power $\propto 1/N$ $\implies$ **true SNR increases by $+10\log_{10} N\text{ dB}$** | Mean noise power stays **unchanged** ($\mathbb{E}[\bar{P}] = P_s + P_n$); **zero shift in mean noise floor!** |
| **Noise Variance Reduction** | Noise variance drops by $1/N$ | Noise-floor *standard deviation* shrinks by $1/\sqrt{N}$ $\implies$ effective weak-signal detectability improves by **$\approx +5\log_{10} N\text{ dB}$** (at low SNR, square-law loss) |
| **Numbers ($N = 10 / 100 / 1000$)** | $+10.0\text{ dB}$ / $+20.0\text{ dB}$ / $+30.0\text{ dB}$ | $+5.0\text{ dB}$ / $+10.0\text{ dB}$ / $+15.0\text{ dB}$ (detectability only; requires knowing baseline $P_n$ to $< 1/\sqrt{N}$) |
| **Hard Physical Prerequisite** | **Strict phase coherence across all $N$ samples:** requires (a) LO phase drift $\sigma_\phi \ll 1\text{ rad}$ over $T_{\text{int}}$, (b) synchronized carrier/clock reference (common LO or tracked pilot), and (c) target motion coherence $T_{\text{int}} \ll \frac{\lambda}{4v}$ so Doppler does not smear the phase! | Works on non-coherent power spectra, swept HackRF Pro bins, and unlocked free-running links—**at half the dB scaling rate** and vulnerable to any slow gain/temperature drift of $P_n$. |

**Why this matters directly for SeeFi:**
- On a stepped **HackRF Pro** spectrum sweep (Issue #2), successive sweeps across the same frequency bin are **phase-incoherent** (the synthesizer re-locks with arbitrary phase on every hop). Averaging $N$ waterfall rows is strictly **incoherent averaging**—it smooths the visual variance of the noise floor by $1/\sqrt{N}$, *never* pulling a buried signal coherently out of noise at $+10\log_{10} N$, and it cannot recover lost phase!
- On a COTS Wi-Fi CSI link (Issue #1), transmitter and receiver run on independent free-running crystal oscillators (typical $\pm 10\text{--}20\text{ ppm}$ CFO/SFO), which introduce random packet-to-packet carrier phase offsets. Coherent integration across Wi-Fi frames is **physically impossible** without an explicit phase reference (such as a shared cable/LO, a second phase-locked receive antenna taking CSI ratio $H_1/H_2$, or known phase calibration)—otherwise frame averaging collapses into incoherent magnitude averaging.

---

## 6. Direct Physical Implications for SeeFi

Every equation in Sections 1–5 maps onto concrete engineering guardrails for SeeFi's two experiments:

1. **Bench Calibration & Honest Units (Issue #2 — HackRF Pro Spectrum):**
   - A HackRF Pro outputs quantized I/Q counts scaled by unknown antenna gain $G_r(f)$, impedance mismatch $\text{ML}(f)$, coax loss $L_{\text{coax}}(f)$, and programmable LNA/VGA gain stages. Until calibrated against a traceable CW signal generator of known power at each frequency and gain setting, waterfall levels **must be displayed in relative `dBFS` (or uncalibrated relative dB), never absolute `dBm` or field strength (`V/m`)**—reinforcing the honesty requirement in [visual-direction.md](../visual-direction.md).
   - Display **ADC clipping/saturation indicators** and **gain-change markers** explicitly. Because an 8-bit SDR has only $\sim 32\text{--}38\text{ dB}$ of practical instantaneous dynamic range for bursty OFDM signals (before FFT processing gain), a single nearby transmitter can trigger both ADC clipping (broadband harmonic/intermod spurs) and reciprocal-mixing noise-floor lifts that look deceptively like broadband RF activity.
   - Where narrowband observation allows low sample rates, evaluate HackRF Pro's **extended-precision mode (9–11 ENOB)** for bench dynamic-range testing rather than blindly running at maximum 20 Msps 8-bit bandwidth.

2. **Mechanical Lab Fixture Design & Geometry Discipline (Issue #1 — Controlled CSI Motion):**
   - **Use a vertical conducting cylinder** (e.g., $a = 5\text{--}7.5\text{ cm}$ radius, $L = 40\text{--}50\text{ cm}$ tall aluminum/foil-wrapped tube on a low-dielectric linear rail) as the primary repeatable bistatic target: azimuthally omnidirectional, human-scale RCS ($-4\text{ to }+3\text{ dBsm}$), immune to flat-plate tilt dropouts and trihedral retroreflection mismatch. Reserve a **triangular trihedral** ($a = 20\text{--}30\text{ cm}$) for quasi-monostatic setups ($\beta \lesssim 15^\circ$), and a **conducting sphere** ($r = 10\text{ cm}$, $-15\text{ dBsm}$) for controlled low-DSR stress tests.
   - **Report $(R_0, R_T, R_R, \beta)$ for every trial** and keep **forward-scatter baseline-crossing runs** ($\beta \approx 180^\circ$) strictly segregated from **off-axis runs** ($\text{DSR} \approx -20\text{ to }-45\text{ dB}$) so forward-scatter ease never masks the $1/(R_T^2 R_R^2)$ sensitivity cliff.
   - **Lock polarization, AGC, and room state:** Mechanically clamp both Tx and Rx antennas at fixed vertical polarization; record or disable AGC gain stepping on CSI radios where hardware permits (or log RSSI/AGC gain indices alongside CSI so $+2\text{ dB}$ gain jumps are never misclassified as fixture motion); and treat any moved metallic furniture as a Foldy–Lax cavity reset requiring explicit negative-control re-verification.

3. **No Inverse-Imaging Illusions:**
   - Because indoor walls, furniture, and bodies violate Born/Rytov linearity by factors of $10\text{--}10^7$, and a single Wi-Fi link projects a strongly coupled vector cavity into a scalar-polarized, dynamic-range-limited measurement, SeeFi's discipline of outputting only **spectrum waterfalls** (Issue #2) and **bounded link-change / no-change / unavailable states** (Issue #1)—never room maps, outlines, or "empty room" guarantees—is not merely cautious UX; it is the only stance consistent with Maxwell's equations.

---

## 7. Open Physics & Bench Questions for the Team

Before building the Issue #1 mechanical testbed or qualifying the Issue #2 HackRF Pro bench capture, three physical design decisions should be settled:

1. **Primary Issue #1 link geometry (bistatic vs. quasi-monostatic):** Will the controlled CSI lab link place Tx and Rx across the room ($R_0 \approx 3\text{--}5\text{ m}$, wide bistatic angle $\beta$) or side-by-side looking into the test zone (quasi-monostatic)? *This choice directly dictates whether the primary calibrated mechanical fixture should be a **vertical conducting cylinder** (best for separated bistatic links) or a **triangular trihedral corner reflector** (best for quasi-monostatic links).*
2. **AGC locking / gain-index telemetry on the CSI chipset:** For whichever Wi-Fi chipset is chosen for Issue #1 (e.g., ESP32-S3 / ESP-CSI or a Linux NIC), can we lock manual RX gain or read the exact per-frame AGC gain register alongside CSI? *Without AGC visibility, discrete $1\text{--}3\text{ dB}$ front-end gain steps on a strong LOS link will routinely exceed off-axis scattered perturbations sitting at $-25\text{ to }-40\text{ dB}$ DSR.*
3. **Bench calibration reference for Issue #2:** Do we want a simple known-frequency, known-amplitude CW bench reference (e.g., a low-cost RF signal generator or calibrated comb/LO source fed via a documented coax + attenuator pad into HackRF Pro) to verify frequency accuracy, reciprocal-mixing skirts, and relative linearity across gain settings before ever connecting an antenna?

---

## References

- Balanis, C. A. (2012). *Advanced Engineering Electromagnetics* (2nd ed.). John Wiley & Sons.
- Balanis, C. A. (2016). *Antenna Theory: Analysis and Design* (4th ed.). John Wiley & Sons.
- Cherniakov, M. (Ed.). (2007). *Bistatic Radar: Principles and Practice*. John Wiley & Sons.
- Chew, W. C. (1995). *Waves and Fields in Inhomogeneous Media* (IEEE Press Series on Electromagnetic Waves; reprint of 1990 ed.). IEEE Press.
- Cloude, S. R. (2009). *Polarisation: Applications in Remote Sensing*. Oxford University Press.
- Dogaru, T., Nguyen, L., & Le, C. (2007). *Computer Models of the Human Body Signature for Sensing Through the Wall Radar Applications* (Technical Report ARL-TR-4290). U.S. Army Research Laboratory.
- Foldy, L. L. (1945). The multiple scattering of waves. I. General theory of isotropic scattering by randomly distributed scatterers. *Physical Review*, 67(3–4), 107–119.
- Friis, H. T. (1944). Noise figures of radio receivers. *Proceedings of the IRE*, 32(7), 419–422.
- Gabriel, C., Gabriel, S., & Corthout, E. (1996). The dielectric properties of biological tissues: I. Literature survey. *Physics in Medicine and Biology*, 41(11), 2231–2249; Gabriel, S., Lau, R. W., & Gabriel, C. (1996). Part II: Measurements in the frequency range 10 Hz to 20 GHz, *ibid.*, 2251–2269; Part III: Parametric models for the dielectric spectrum of tissues, *ibid.*, 2271–2293.
- Glaser, J. I. (1985). Bistatic RCS of complex objects near forward scatter. *IEEE Transactions on Aerospace and Electronic Systems*, AES-21(1), 70–78.
- Great Scott Gadgets. (2026). *HackRF Pro Hardware Documentation*. https://hackrf.readthedocs.io/en/latest/hackrf_pro.html
- ITU-R. (2023/2025). *Recommendation ITU-R P.2040: Effects of building materials and structures on radiowave propagation above about 100 MHz*. International Telecommunication Union.
- Johnson, J. B. (1928). Thermal agitation of electricity in conductors. *Physical Review*, 32(1), 97–109.
- Kell, R. E. (1965). On the derivation of bistatic RCS from monostatic measurements. *Proceedings of the IEEE*, 53(8), 983–988.
- Knott, E. F., Shaeffer, J. F., & Tuley, M. T. (2004). *Radar Cross Section* (2nd ed.). SciTech Publishing.
- Lax, M. (1951). Multiple scattering of waves. *Reviews of Modern Physics*, 23(4), 287–310.
- Leeson, D. B. (1966). A simple model of feedback oscillator noise spectrum. *Proceedings of the IEEE*, 54(2), 329–330.
- Mie, G. (1908). Beiträge zur Optik trüber Medien, speziell kolloidaler Metallösungen. *Annalen der Physik*, 330(3), 377–445.
- Nyquist, H. (1928). Thermal agitation of electric charge in conductors. *Physical Review*, 32(1), 110–113.
- Pozar, D. M. (2011). *Microwave Engineering* (4th ed.). John Wiley & Sons.
- Sinclair, G. (1950). The transmission and reception of elliptically polarized waves. *Proceedings of the IRE*, 38(2), 148–151.
- Skolnik, M. I. (Ed.). (2008). *Radar Handbook* (3rd ed.). McGraw-Hill.
- Slaney, M., Kak, A. C., & Larsen, L. E. (1984). Limitations of imaging with first-order diffraction tomography. *IEEE Transactions on Microwave Theory and Techniques*, MTT-32(8), 860–874.
- Willis, N. J. (2005). *Bistatic Radar* (2nd ed.). SciTech Publishing.
- Yaghjian, A. D. (1980). Electric dyadic Green's functions in the source region. *Proceedings of the IEEE*, 68(2), 248–263.
