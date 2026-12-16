# Multi-Sensor RF Fusion, Nonlinear Kalman Tracking, Posterior Cramér–Rao Bounds, and Multipath-Assisted RF-SLAM

> **Epistemic Status & Scope**
>
> - **Document class:** Doctoral-level statistical estimation, optimal filtering, multi-target tracking, and multipath-assisted RF-SLAM monograph for SeeFi / RoomWave ([README](../../README.md), [Foundations Index](README.md), [3D Spatial Verification](../spatial-3d-verification.md), [Research Plan](../research.md)).
> - **Claims made:** First-principles derivations, exact algebraic proofs, Van Loan discretization integrals, analytical multi-modal Jacobians, Joseph-form covariance stability proofs, Posterior Cramér–Rao Lower Bounds (PCRLB), Method-of-Images Virtual Anchor RF-SLAM identifiability bounds, numerically verified synthetic benchmarks, and a zero-dependency pure-Rust architectural blueprint for `crates/seefi-core/src/tracker.rs` and `seefi track-verify`.
> - **Claims NOT made:** No live multi-sensor RF tracking capture, physical human-crossing RTI trial, real-world 802.11mc/az + KrakenSDR fusion benchmark, or empirical UWB/Wi-Fi RF-SLAM wall-mapping experiment is reported here. All quantitative tracking benchmarks and PCRLB evaluations are **analytical bounds or deterministic synthetic forward-model verifications** (`SourceKind::Synthetic`). Physical multi-modal hardware qualification remains a gated experimental milestone.
> - **Epistemic & Privacy Invariant:** Temporal Bayesian filtering exploits kinematic continuity to suppress snapshot noise and estimate velocity, **never** to fabricate observability that Maxwell's equations do not provide. A Kalman filter cannot eliminate static spatially-correlated log-normal shadowing, cannot preserve persistent human biometric identity across an unresolved behind-wall Fresnel blob merge, cannot certify a room as "empty" when passive RTI/Doppler detections cease, and cannot separate overlapping $20\text{ MHz}$ indoor wall reflections into Virtual Anchors without wideband delay resolution or coherent AoA–ToF super-resolution.

---

## 0. Conventions, Notation, and Codebase Anchors

Monographs [11](11-radio-tomography-and-inverse-scattering.md), [12](12-array-signal-processing-music-esprit-and-ftm.md), and [13](13-rf-holography-sar-and-passive-bistatic-radar.md) derived the single-frame snapshot inverse physics of SeeFi's individual RF sensing modalities: **Mode 3** through-wall Radio Tomographic Imaging ([`rti.rs`](../../crates/seefi-core/src/rti.rs)), **Mode 4** active 802.11mc/az FTM multilateration + coherent UCA MUSIC AoA ([`localize.rs`](../../crates/seefi-core/src/localize.rs)), **Mode 5** exact 3D Fresnel-zone and Method-of-Images specular reflection geometry ([`fresnel.rs`](../../crates/seefi-core/src/fresnel.rs)), **Mode 6** coherent Wi-Fi holography / SAR ([`holography.rs`](../../crates/seefi-core/src/holography.rs)), planned **Mode 7** passive bistatic Wi-Fi radar (range–Doppler CAF/ECA; [Monograph 13](13-rf-holography-sar-and-passive-bistatic-radar.md), §4), and zero-extra-hardware **Walk-Around RSSI** multilateration ([`wifi_scan.rs`](../../crates/seefi-core/src/wifi_scan.rs)).

Evaluating each RF frame in isolation discards two powerful physical constraints: **(i) Newtonian kinematic inertia** (a physical object or handheld transceiver cannot teleport discontinuously between frames), and **(ii) geometric persistence of static specular reflectors** (room walls remain stationary while a moving receiver traverses the multipath wavefield). This monograph establishes the exact stochastic state-space, multi-target association, information-theoretic, and RF-SLAM foundations uniting all SeeFi spatial modalities inside a single zero-dependency, `#![forbid(unsafe_code)]` Rust architecture ([Monograph 10](10-language-stack-and-minimal-dependency-architecture.md)).

| Symbol | Definition | Codebase Anchor |
|---|---|---|
| $t_k,\ \Delta t_k = t_k - t_{k-1}$ | Strictly monotonic frame timestamp (`MonotonicNs`) and asynchronous inter-arrival interval $[\text{s}]$ | `MonotonicNs` in [`units.rs`](../../crates/seefi-core/src/units.rs) |
| $\mathbf{x}_k \in \mathbb{R}^{n_x}$ | Target kinematic state vector ($4\text{D}$ planar CV, $6\text{D}$ 3D CV, or $6\text{D}/9\text{D}$ Singer) | Planned `State4D` / `State6D` in `tracker.rs` |
| $\mathbf{F}(\Delta t),\ \mathbf{Q}(\Delta t)$ | Exact discrete state-transition matrix and symmetric positive-(semi)definite process covariance | Closed-form CWNA / Singer integrals (§1.2–§1.4) |
| $q\ [\text{m}^2/\text{s}^3],\ \alpha = \tau_m^{-1},\ \sigma_m$ | Continuous white-noise acceleration PSD; Singer maneuver rate $[\text{s}^{-1}]$ & RMS accel $[\text{m}/\text{s}^2]$ | Table 1.1 kinematic regimes |
| $\mathbf{z}_k \in \mathbb{R}^{n_z},\ h(\mathbf{x}_k),\ \mathbf{H}_k$ | Sensor observation vector, nonlinear forward map, and analytical Jacobian $\partial h / \partial \mathbf{x}$ | `rti.rs`, `localize.rs`, `fresnel.rs`, `wifi_scan.rs` |
| $\mathbf{P}_{k\|k-1},\ \mathbf{P}_{k\|k},\ \mathbf{S}_k,\ \mathbf{K}_k$ | Predicted covariance, updated covariance, innovation covariance, and Kalman gain | Joseph-form `f64` kernel (§2.2, §6.2) |
| $\boldsymbol{\nu}_k,\ d_M^2 = \boldsymbol{\nu}_k^T \mathbf{S}_k^{-1} \boldsymbol{\nu}_k$ | Innovation (circularly wrapped on $S^1$ for AoA) and squared Mahalanobis gating distance | $\chi^2_{n_z}(P_G)$ gates (§3.1) |
| $\mathbf{J}_k,\ \mathbf{P}_k^{\text{PCRLB}} = \mathbf{J}_k^{-1}$ | Posterior Fisher Information Matrix (FIM) and Tichavský Posterior Cramér–Rao Lower Bound | Exact DARE recursion (§4.1–§4.4) |
| $\mathbf{a}_{\text{VA}}^{(w)},\ \hat{\mathbf{n}}_w,\ c_w$ | Method-of-Images Virtual Anchor mirror coordinates and planar wall $(\hat{\mathbf{n}}_w^T \mathbf{p} = c_w)$ | `SpecularReflection` / `tx_img` in [`fresnel.rs`](../../crates/seefi-core/src/fresnel.rs) |
| Room frame | $6.0 \times 5.0 \times 2.8\text{ m}$ ($x \in [-3,3]$, $y \in [-2.5,2.5]$, $z \in [0,2.8]$); drywall partition at $y = +0.15\text{ m}$ | `RtiRoomGeometry::default()` in [`rti.rs`](../../crates/seefi-core/src/rti.rs) |

Throughout, matrices are bold uppercase ($\mathbf{P}, \mathbf{H}$), column vectors are bold lowercase ($\mathbf{x}, \mathbf{z}$), $\mathbf{A} \succ \mathbf{0}$ ($\mathbf{A} \succeq \mathbf{0}$) denotes strict symmetric positive-definiteness (semidefiniteness) in the Loewner order, $c = 2.99792458 \times 10^8\text{ m/s}$, and $\operatorname{wrap}_{(-\pi,\pi]}(\phi) \equiv ((\phi + \pi) \bmod 2\pi) - \pi$ wraps angular innovations onto the principal circle $S^1$.

---

## 1. Unified State-Space Formulation for Indoor RF Target Tracking

A single-sensor RF stream in SeeFi arrives at irregular, modality-dependent rates: an ESP32 RTI perimeter mesh cycles at $10\text{--}20\text{ Hz}$ with occasional dropped TDMA packets ([Monograph 11](11-radio-tomography-and-inverse-scattering.md)), an 802.11mc FTM burst scheduler fires at $2\text{--}10\text{ Hz}$ ([Monograph 12](12-array-signal-processing-music-esprit-and-ftm.md)), a passive bistatic Wi-Fi CAF bank integrates over $0.1\text{--}0.25\text{ s}$ coherent dwells ([Monograph 13](13-rf-holography-sar-and-passive-bistatic-radar.md)), and an OS Wi-Fi walk-around survey logs sparse stops every $0.5\text{--}3.0\text{ s}$ ([`wifi_scan.rs`](../../crates/seefi-core/src/wifi_scan.rs)). Therefore, target kinematics **must be formulated in continuous time** via linear stochastic differential equations (SDEs) and discretized **exactly** for arbitrary asynchronous $\Delta t_k = t_k - t_{k-1} > 0$ derived exclusively from [`MonotonicNs`](../../crates/seefi-core/src/units.rs).

### 1.1 Continuous-Time Kinematic SDEs: Constant-Velocity (CWNA) and Singer Acceleration

Along each Cartesian coordinate axis $u \in \{x, y, z\}$ (coupled across axes only through the observation operator or an optional anisotropic covariance prior), indoor motion of a mechanical rail fixture, walking scatterer, or handheld wireless emitter obeys a linear Itô SDE:

$$
d\mathbf{x}_u(t) = \mathbf{A}_u\,\mathbf{x}_u(t)\,dt + \mathbf{G}_u\,dW_u(t),
$$

where $W_u(t)$ is a standard Brownian motion with formal white-noise derivative $\dot{W}_u(t) = w_u(t)$ satisfying $\mathbb{E}[w_u(t)w_u(\tau)] = S_{w,u}\,\delta(t - \tau)$. Stacking $d \in \{2, 3\}$ independent axes gives block-diagonal system matrices $\mathbf{A} = \mathbf{I}_d \otimes \mathbf{A}_u$ (or grouped as $[\mathbf{p}^T, \mathbf{v}^T]^T$ via permutation). Two canonical kinematic models span virtually all indoor RF tracking regimes (Bar-Shalom, Li, & Kirubarajan, 2001):

1. **Continuous White-Noise Acceleration (CWNA / Nearly Constant-Velocity Model):**
   Models velocity as a Brownian motion driven by white-noise acceleration of power spectral density $q\ [\text{m}^2/\text{s}^3]$:
   $$
   \mathbf{x}_u(t) = \begin{bmatrix} p_u(t) \\ v_u(t) \end{bmatrix}, \qquad
   \mathbf{A}_{\text{CV}} = \begin{bmatrix} 0 & 1 \\ 0 & 0 \end{bmatrix}, \qquad
   \mathbf{G}_{\text{CV}} = \begin{bmatrix} 0 \\ 1 \end{bmatrix}, \qquad
   S_w = q \quad [\text{m}^2/\text{s}^3].
   $$
   Stacking 2D planar tracking yields the **$4\text{D}$ state** $\mathbf{x} = [x, y, v_x, v_y]^T \in \mathbb{R}^4$ (ideal for planar Mode 3 RTI and 2D walk-around RSSI); stacking 3D coordinates yields the **$6\text{D}$ state** $\mathbf{x} = [x, y, z, v_x, v_y, v_z]^T \in \mathbb{R}^6$ (required for Mode 4 3D FTM + MUSIC and Mode 7 3D passive bistatic radar, optionally setting $q_z \ll q_{xy}$ because human/handheld vertical acceleration is tightly bounded inside a $2.8\text{ m}$ ceiling room!).

2. **Singer Correlated-Acceleration Model (Singer, 1970):**
   Human indoor motion does *not* execute white-noise acceleration impulses uncorrelated across milliseconds; instead, a turning pedestrian or braking mechanical rail maintains a smooth acceleration burst over a finite **maneuver correlation time constant** $\tau_m = 1/\alpha \in [0.5, 5.0]\text{ s}$ with stationary RMS acceleration $\sigma_m\ [\text{m}/\text{s}^2]$. Singer (1970) modeled acceleration $a_u(t)$ as a first-order Gauss–Markov (Ornstein–Uhlenbeck) process with exponential autocorrelation $R_{aa}(\tau) = \sigma_m^2 e^{-\alpha |\tau|}$:
   $$
   \dot{a}_u(t) = -\alpha\,a_u(t) + \tilde{w}_u(t), \qquad \mathbb{E}[\tilde{w}_u(t)\tilde{w}_u(\tau)] = 2\alpha \sigma_m^2\,\delta(t - \tau).
   $$
   In state-space form ($\mathbf{x}_u = [p_u, v_u, a_u]^T \in \mathbb{R}^3$, yielding $6\text{D}$ planar or $9\text{D}$ 3D state):
   $$
   \mathbf{A}_{\text{S}} = \begin{bmatrix} 0 & 1 & 0 \\ 0 & 0 & 1 \\ 0 & 0 & -\alpha \end{bmatrix}, \qquad
   \mathbf{G}_{\text{S}} = \begin{bmatrix} 0 \\ 0 \\ 1 \end{bmatrix}, \qquad
   S_{\tilde{w}} = 2\alpha\sigma_m^2 \quad [\text{m}^2/\text{s}^5].
   $$
   Notice why the factor $2\alpha\sigma_m^2$ is physically exact: solving the scalar Lyapunov equation $0 = -2\alpha \operatorname{Var}(a_\infty) + S_{\tilde{w}}$ yields stationary variance $\operatorname{Var}(a_\infty) = \sigma_m^2$ identically, independent of $\alpha$.

### 1.2 Exact Discretization via the Van Loan Block Matrix Exponential

Given any linear time-invariant SDE $d\mathbf{x}(t) = \mathbf{A}\mathbf{x}(t)\,dt + \mathbf{G}\,d\mathbf{w}(t)$ with noise PSD matrix $\mathbf{S}_w \succeq \mathbf{0}$ and step $\Delta t > 0$, the exact discrete-time evolution is

$$
\mathbf{x}(t + \Delta t) = \mathbf{F}(\Delta t)\,\mathbf{x}(t) + \mathbf{w}_k, \qquad \mathbf{w}_k \sim \mathcal{N}\!\bigl(\mathbf{0},\,\mathbf{Q}(\Delta t)\bigr),
$$

with exact transition matrix and convolution covariance integral

$$
\mathbf{F}(\Delta t) = e^{\mathbf{A}\Delta t}, \qquad \mathbf{Q}(\Delta t) = \int_0^{\Delta t} e^{\mathbf{A}(\Delta t - \tau)}\,\mathbf{G}\mathbf{S}_w\mathbf{G}^T\,e^{\mathbf{A}^T(\Delta t - \tau)}\,d\tau = \int_0^{\Delta t} e^{\mathbf{A}s}\,\mathbf{Q}_c\,e^{\mathbf{A}^T s}\,ds,
$$

where $\mathbf{Q}_c \equiv \mathbf{G}\mathbf{S}_w\mathbf{G}^T$. For general coupled systems (including Singer, coupled coordinated-turn linearizations, or oscillator clock-drift states $[b_{\text{clk}}, \dot{b}_{\text{clk}}]^T$ in RF-SLAM), Van Loan (1978) proved that both $\mathbf{F}(\Delta t)$ and $\mathbf{Q}(\Delta t)$ are recovered simultaneously from a **single** $2n_x \times 2n_x$ matrix exponential.

**Theorem 1.1 (Van Loan Block-Exponential Discretization, 1978).**
*Let $\mathbf{A} \in \mathbb{R}^{n \times n}$ and $\mathbf{Q}_c = \mathbf{Q}_c^T \succeq \mathbf{0} \in \mathbb{R}^{n \times n}$, and define the $2n \times 2n$ upper block-triangular matrix*

$$
\mathbf{M} \equiv \begin{bmatrix} -\mathbf{A} & \mathbf{Q}_c \\ \mathbf{0} & \mathbf{A}^T \end{bmatrix}, \qquad
e^{\mathbf{M}\Delta t} \equiv \begin{bmatrix} \mathbf{B}_{11}(\Delta t) & \mathbf{B}_{12}(\Delta t) \\ \mathbf{0} & \mathbf{B}_{22}(\Delta t) \end{bmatrix}.
$$

*Then for every $\Delta t \ge 0$:*

$$
\mathbf{F}(\Delta t) = \mathbf{B}_{22}(\Delta t)^T, \qquad \mathbf{Q}(\Delta t) = \mathbf{B}_{22}(\Delta t)^T\,\mathbf{B}_{12}(\Delta t) = \mathbf{F}(\Delta t)\,\mathbf{B}_{12}(\Delta t).
$$

**Proof.** Differentiate $\mathbf{\Phi}(t) = e^{\mathbf{M}t}$ with respect to $t$: $\dot{\mathbf{\Phi}}(t) = \mathbf{M}\mathbf{\Phi}(t)$ with $\mathbf{\Phi}(0) = \mathbf{I}_{2n}$. Expanding by blocks yields three coupled ODEs:
1. $\dot{\mathbf{B}}_{11}(t) = -\mathbf{A}\mathbf{B}_{11}(t),\ \mathbf{B}_{11}(0) = \mathbf{I}_n \implies \mathbf{B}_{11}(t) = e^{-\mathbf{A}t}$.
2. $\dot{\mathbf{B}}_{22}(t) = \mathbf{A}^T\mathbf{B}_{22}(t),\ \mathbf{B}_{22}(0) = \mathbf{I}_n \implies \mathbf{B}_{22}(t) = e^{\mathbf{A}^T t} = \bigl(e^{\mathbf{A}t}\bigr)^T = \mathbf{F}(t)^T$.
3. $\dot{\mathbf{B}}_{12}(t) = -\mathbf{A}\mathbf{B}_{12}(t) + \mathbf{Q}_c\mathbf{B}_{22}(t)$ with $\mathbf{B}_{12}(0) = \mathbf{0}$.

Premultiplying (3) by the integrating factor $e^{\mathbf{A}t}$ gives $\frac{d}{dt}\bigl(e^{\mathbf{A}t}\mathbf{B}_{12}(t)\bigr) = e^{\mathbf{A}t}\mathbf{Q}_c e^{\mathbf{A}^T t}$. Integrating from $s = 0$ to $s = \Delta t$ yields:

$$
e^{\mathbf{A}\Delta t}\mathbf{B}_{12}(\Delta t) = \int_0^{\Delta t} e^{\mathbf{A}s}\mathbf{Q}_c e^{\mathbf{A}^T s}\,ds = \mathbf{Q}(\Delta t).
$$

Substituting $e^{\mathbf{A}\Delta t} = \mathbf{B}_{22}(\Delta t)^T$ completes the proof. $\qquad \square$

### 1.3 Closed-Form CWNA vs. DWNA Process Covariance & Conditioning Contrast

For the 1D Constant-Velocity block $\mathbf{A}_{\text{CV}} = \begin{bmatrix} 0 & 1 \\ 0 & 0 \end{bmatrix}$ ($\mathbf{A}_{\text{CV}}^2 = \mathbf{0}$ nilpotent!), the series terminates at order 1: $e^{\mathbf{A}_{\text{CV}} s} = \begin{bmatrix} 1 & s \\ 0 & 1 \end{bmatrix}$, giving the exact closed-form CWNA matrices:

$$
\mathbf{F}_{\text{CV}}(\Delta t) = \begin{bmatrix} 1 & \Delta t \\ 0 & 1 \end{bmatrix}, \qquad
\mathbf{Q}_{\text{CWNA}}(\Delta t) = q \int_0^{\Delta t} \begin{bmatrix} s^2 & s \\ s & 1 \end{bmatrix} ds = q \begin{bmatrix} \frac{\Delta t^3}{3} & \frac{\Delta t^2}{2} \\ \frac{\Delta t^2}{2} & \Delta t \end{bmatrix}.
$$

In applied tracking tutorials, CWNA is frequently replaced by **Discrete White-Noise Acceleration (DWNA)**, which assumes acceleration is piecewise *constant* over each interval $\Delta t$ with variance $\sigma_a^2$: $\mathbf{w}_k^{\text{DWNA}} = \mathbf{\Gamma} a_k$ where $\mathbf{\Gamma} = [\frac{1}{2}\Delta t^2,\ \Delta t]^T$, giving

$$
\mathbf{Q}_{\text{DWNA}}(\Delta t) = \sigma_a^2 \mathbf{\Gamma}\mathbf{\Gamma}^T = \sigma_a^2 \begin{bmatrix} \frac{\Delta t^4}{4} & \frac{\Delta t^3}{2} \\ \frac{\Delta t^3}{2} & \Delta t^2 \end{bmatrix}.
$$

**Proposition 1.1 (Strict SPD Rank Contrast Between CWNA and DWNA).**
*For every $\Delta t > 0$ and $q > 0$, $\mathbf{Q}_{\text{CWNA}}(\Delta t)$ is strictly symmetric positive-definite ($\operatorname{rank} = 2$) with exact determinant $\det \mathbf{Q}_{\text{CWNA}} = \frac{1}{12}q^2 \Delta t^4 > 0$, whereas $\mathbf{Q}_{\text{DWNA}}(\Delta t)$ is strictly singular ($\operatorname{rank} = 1$, $\det \mathbf{Q}_{\text{DWNA}} = 0$) with null eigenvector $[1,\ -\Delta t/2]^T$.*

**Proof.** Direct evaluation gives $\det \mathbf{Q}_{\text{CWNA}} = q^2\bigl(\frac{\Delta t^3}{3}\Delta t - \frac{\Delta t^4}{4}\bigr) = \frac{1}{12}q^2\Delta t^4 > 0$ and $\operatorname{tr}\mathbf{Q}_{\text{CWNA}} = q(\Delta t + \frac{1}{3}\Delta t^3) > 0$, so both eigenvalues are strictly positive. Conversely, $\mathbf{Q}_{\text{DWNA}} = \sigma_a^2 \mathbf{\Gamma}\mathbf{\Gamma}^T$ is an outer product of a single vector, so $\operatorname{rank}(\mathbf{Q}_{\text{DWNA}}) = 1$ and $\mathbf{Q}_{\text{DWNA}}[1,\ -\frac{\Delta t}{2}]^T = \mathbf{0}$. $\qquad \square$

**Engineering consequence for SeeFi:** First, $\mathbf{Q}_{\text{CWNA}}$ is strictly invertible—mandatory for both information-form Kalman filtering and the exact Tichavský PCRLB recursion (§4.1), where $\mathbf{Q}^{-1}$ appears explicitly! Second, matching velocity-variance growth per step sets $q \approx \sigma_a^2 \Delta t$ for fixed rate, whereas CWNA's physical PSD $q\ [\text{m}^2/\text{s}^3]$ remains **rate-invariant** under asynchronous irregular timestamps (`MonotonicNs` intervals varying from $20\text{ ms}$ to $500\text{ ms}$ across fused sensors). SeeFi's `tracker.rs` therefore mandates **exact CWNA** (and optional Singer) discretization—never rate-dependent rank-1 DWNA.

### 1.4 Exact Closed-Form Singer Matrices & Small-$\alpha\Delta t$ Numerical Conditioning

For the 1D Singer block $\mathbf{A}_{\text{S}}$, let $\beta \equiv \alpha \Delta t > 0$. Computing $e^{\mathbf{A}_{\text{S}}\Delta t}$ via eigenvalue decomposition ($\lambda \in \{0, 0, -\alpha\}$) yields the exact transition matrix:

$$
\mathbf{F}_{\text{S}}(\Delta t; \alpha) = \begin{bmatrix} 1 & \Delta t & \dfrac{\beta - 1 + e^{-\beta}}{\alpha^2} \\[8pt] 0 & 1 & \dfrac{1 - e^{-\beta}}{\alpha} \\[8pt] 0 & 0 & e^{-\beta} \end{bmatrix}.
$$

Evaluating the Van Loan integral $\mathbf{Q}_{\text{S}}(\Delta t; \alpha, \sigma_m^2) = 2\alpha\sigma_m^2 \int_0^{\Delta t} \mathbf{f}_3(s)\mathbf{f}_3(s)^T\,ds$ where $\mathbf{f}_3(s)$ is the third column of $e^{\mathbf{A}_{\text{S}} s}$ produces the classic exact symmetric Singer covariance (Singer, 1970; Bar-Shalom et al., 2001):

$$
\mathbf{Q}_{\text{S}}(\Delta t; \alpha, \sigma_m^2) = 2\alpha\sigma_m^2 \begin{bmatrix} q_{11} & q_{12} & q_{13} \\ q_{12} & q_{22} & q_{23} \\ q_{13} & q_{23} & q_{33} \end{bmatrix},
$$

with exact closed-form entries (in terms of $\beta = \alpha \Delta t$):

$$
\begin{aligned}
q_{11} &= \frac{1}{2\alpha^5}\!\left(1 - e^{-2\beta} + 2\beta + \frac{2}{3}\beta^3 - 2\beta^2 - 4\beta e^{-\beta}\right), \\
q_{12} &= \frac{1}{2\alpha^4}\!\left(e^{-2\beta} + 1 - 2e^{-\beta} + 2\beta e^{-\beta} - 2\beta + \beta^2\right), \\
q_{13} &= \frac{1}{2\alpha^3}\!\left(1 - e^{-2\beta} - 2\beta e^{-\beta}\right), \\
q_{22} &= \frac{1}{2\alpha^3}\!\left(4e^{-\beta} - 3 - e^{-2\beta} + 2\beta\right), \\
q_{23} &= \frac{1}{2\alpha^2}\!\left(e^{-2\beta} + 1 - 2e^{-\beta}\right) = \frac{(1 - e^{-\beta})^2}{2\alpha^2}, \\
q_{33} &= \frac{1}{2\alpha}\!\left(1 - e^{-2\beta}\right).
\end{aligned}
$$

**Catastrophic Floating-Point Cancellation Warning (`f64`):** Look closely at $q_{11}$ when $\beta = \alpha\Delta t = 10^{-3}$ (e.g., a slow rail fixture $\tau_m = 5\text{ s}$ sampled at $200\text{ Hz}$, $\Delta t = 5\text{ ms}$). The leading terms inside the parentheses cancel identically through order $\beta^4$! In IEEE 754 `f64` ($\epsilon_{\text{mach}} \approx 2.22 \times 10^{-16}$), subtracting $O(1)$ exponentials leaves an $O(\beta^5) \sim 10^{-15}$ remainder—losing **all 15 significant digits** and even producing **negative diagonal variance $q_{11} < 0$**, crashing Cholesky!

**Theorem 1.2 (Small-$\beta$ Taylor Stabilization & CWNA Asymptotic Limit of the Singer Model).**
*1. As $\beta = \alpha\Delta t \to 0^+$ (fixed $\sigma_m, \alpha$ or fixed $\Delta t, \alpha \to 0^+$), the Singer covariance entries admit the strictly positive convergent Maclaurin expansions:*

$$
\begin{aligned}
2\alpha\sigma_m^2\,q_{11} &= 2\alpha\sigma_m^2\,\Delta t^5\left(\frac{1}{20} - \frac{\beta}{36} + \frac{11\beta^2}{1008} - \frac{\beta^3}{288} + \cdots\right), \\
2\alpha\sigma_m^2\,q_{12} &= 2\alpha\sigma_m^2\,\Delta t^4\left(\frac{1}{8} - \frac{\beta}{12} + \frac{7\beta^2}{192} - \frac{\beta^3}{80} + \cdots\right), \\
2\alpha\sigma_m^2\,q_{13} &= 2\alpha\sigma_m^2\,\Delta t^3\left(\frac{1}{6} - \frac{\beta}{4} + \frac{7\beta^2}{40} - \frac{\beta^3}{12} + \cdots\right), \\
2\alpha\sigma_m^2\,q_{22} &= 2\alpha\sigma_m^2\,\Delta t^3\left(\frac{1}{3} - \frac{\beta}{4} + \frac{7\beta^2}{60} - \frac{\beta^3}{24} + \cdots\right), \\
2\alpha\sigma_m^2\,q_{23} &= 2\alpha\sigma_m^2\,\Delta t^2\left(\frac{1}{2} - \frac{\beta}{2} + \frac{7\beta^2}{24} - \frac{\beta^3}{8} + \cdots\right), \\
2\alpha\sigma_m^2\,q_{33} &= 2\alpha\sigma_m^2\,\Delta t\left(1 - \beta + \frac{2\beta^2}{3} - \frac{\beta^3}{3} + \cdots\right).
\end{aligned}
$$

*2. Conversely, in the short-memory limit $\alpha \to \infty$ with finite white-noise acceleration PSD $q_{\text{eff}} \equiv \lim_{\alpha\to\infty} \frac{2\sigma_m^2}{\alpha}$ held constant, the position–velocity $2 \times 2$ upper-left submatrix of $\mathbf{Q}_{\text{S}}(\Delta t; \alpha, \sigma_m^2)$ converges identically to $\mathbf{Q}_{\text{CWNA}}(\Delta t)$:*

$$
\lim_{\substack{\alpha \to \infty \\ 2\sigma_m^2/\alpha = q_{\text{eff}}}} 2\alpha\sigma_m^2 \begin{bmatrix} q_{11} & q_{12} \\ q_{12} & q_{22} \end{bmatrix} = q_{\text{eff}} \begin{bmatrix} \frac{\Delta t^3}{3} & \frac{\Delta t^2}{2} \\ \frac{\Delta t^2}{2} & \Delta t \end{bmatrix} = \mathbf{Q}_{\text{CWNA}}(\Delta t).
$$

**Proof.** For (1), expand $e^{-\beta} = \sum_{n=0}^\infty \frac{(-\beta)^n}{n!}$ and $e^{-2\beta} = \sum_{n=0}^\infty \frac{(-2\beta)^n}{n!}$ in the integrand $\mathbf{f}_3(s) = [\frac{s^2}{2}(1 - \frac{\alpha s}{3} + \cdots),\ s(1 - \frac{\alpha s}{2} + \cdots),\ 1 - \alpha s + \cdots]^T$ before integrating term-by-term over $[0, \Delta t]$: e.g., $\int_0^{\Delta t} (\frac{s^2}{2})^2 ds = \frac{\Delta t^5}{20}$, $\int_0^{\Delta t} \frac{s^2}{2}\cdot s\,ds = \frac{\Delta t^4}{8}$, and $\int_0^{\Delta t} s^2 ds = \frac{\Delta t^3}{3}$, confirming exact cancellation of orders $\beta^0 \dots \beta^4$ in $q_{11}$. For (2), divide each bracketed polynomial by its leading power of $\alpha$ as $\beta = \alpha\Delta t \to \infty$ ($e^{-\beta}, e^{-2\beta} \to 0$):
- $2\alpha\sigma_m^2 q_{11} = \frac{\sigma_m^2}{\alpha^4}\bigl(\frac{2}{3}\alpha^3\Delta t^3 + O(\alpha^2\Delta t^2)\bigr) = \frac{2\sigma_m^2}{\alpha}\frac{\Delta t^3}{3} + O(\alpha^{-1}) \to q_{\text{eff}}\frac{\Delta t^3}{3}$,
- $2\alpha\sigma_m^2 q_{12} = \frac{\sigma_m^2}{\alpha^3}\bigl(\alpha^2\Delta t^2 + O(\alpha\Delta t)\bigr) = \frac{2\sigma_m^2}{\alpha}\frac{\Delta t^2}{2} + O(\alpha^{-1}) \to q_{\text{eff}}\frac{\Delta t^2}{2}$,
- $2\alpha\sigma_m^2 q_{22} = \frac{\sigma_m^2}{\alpha^2}\bigl(2\alpha\Delta t + O(1)\bigr) = \frac{2\sigma_m^2}{\alpha}\Delta t + O(\alpha^{-1}) \to q_{\text{eff}}\Delta t$. $\qquad \square$

In `crates/seefi-core/src/tracker.rs`, switching from the exact exponential formulas to the 5th-order Taylor series of Theorem 1.2 whenever $\beta = \alpha\Delta t < 0.05$ guarantees relative accuracy $< 10^{-11}$ and strict SPD preservation across the entire IEEE 754 `f64` domain $\Delta t \in [10^{-6}, 10^2]\text{ s}$.

### 1.5 Quantitative Indoor Regimes & Epistemic Velocity-Observability Coupling

Table 1.1 tabulates exact double-precision process-noise standard deviations ($\sqrt{Q_{pp}}, \sqrt{Q_{vv}}, \sqrt{Q_{aa}}$) for four canonical indoor RF tracking regimes relevant to SeeFi's experimental tracks (from Track 2's calibrated linear rail fixture up to brisk maneuvering behind a wall).

| Indoor Kinematic Regime | $\tau_m$ [s] | $\sigma_m$ [$\text{m/s}^2$] | CWNA $q$ [$\text{m}^2/\text{s}^3$] | Step $\Delta t$ [s] | CWNA $\sqrt{Q_{pp}}$ [mm] | CWNA $\sqrt{Q_{vv}}$ [m/s] | Singer $\sqrt{Q_{pp}}$ [mm] | Singer $\sqrt{Q_{vv}}$ [m/s] | Singer $\sqrt{Q_{aa}}$ [$\text{m/s}^2$] |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **Calibrated Rail Fixture** (Issue `#1`) | `5.00` | `0.12` | `0.005` | `0.05` | `0.46` | `0.0158` | `0.01` | `0.0005` | `0.0169` |
| **Calibrated Rail Fixture** (Issue `#1`) | `5.00` | `0.12` | `0.005` | `0.10` | `1.29` | `0.0224` | `0.05` | `0.0014` | `0.0238` |
| **Slow Indoor Walking** ($0.5\text{--}1.0\text{ m/s}$) | `2.00` | `0.35` | `0.050` | `0.10` | `4.08` | `0.0707` | `0.24` | `0.0063` | `0.1080` |
| **Slow Indoor Walking** ($0.5\text{--}1.0\text{ m/s}$) | `2.00` | `0.35` | `0.050` | `0.25` | `16.14` | `0.1118` | `2.36` | `0.0241` | `0.1646` |
| **Brisk Walking & Turns** ($1.2\text{--}1.8\text{ m/s}$) | `1.00` | `0.80` | `0.500` | `0.10` | `12.91` | `0.2236` | `0.78` | `0.0199` | `0.3406` |
| **Brisk Walking & Turns** ($1.2\text{--}1.8\text{ m/s}$) | `1.00` | `0.80` | `0.500` | `0.25` | `51.03` | `0.3536` | `7.39` | `0.0745` | `0.5018` |
| **Brisk Walking & Turns** ($1.2\text{--}1.8\text{ m/s}$) | `1.00` | `0.80` | `0.500` | `0.50` | `144.34` | `0.5000` | `39.13` | `0.1931` | `0.6360` |
| **Abrupt Stop / Handheld Swing** | `0.50` | `1.50` | `2.000` | `0.10` | `25.82` | `0.4472` | `2.01` | `0.0509` | `0.8613` |
| **Abrupt Stop / Handheld Swing** | `0.50` | `1.50` | `2.000` | `0.25` | `102.06` | `0.7071` | `18.34` | `0.1810` | `1.1926` |

*Table 1.1: Exact double-precision discrete process-noise standard deviations for CWNA and Singer models across four indoor RF tracking regimes. Notice that over short intervals ($\Delta t = 0.10\text{ s}$), Singer position diffusion scales as $O(\Delta t^{5/2})$ rather than CWNA's $O(\Delta t^{3/2})$ because smooth acceleration enters through two integrations—yielding crisper lag-free turns once acceleration is estimated, at the cost of $50\%$ higher state dimensionality.*

**Interacting Multiple Model (IMM) Switching & SeeFi's Epistemic Boundary:** Indoor targets frequently alternate between nearly stationary periods (a laptop resting on a desk, a person pausing behind a wall) and abrupt turns. An **Interacting Multiple Model (IMM)** filter (Blom & Bar-Shalom, 1988) runs $r = 2$ matched parallel filters—e.g., Mode 1 quiescent/low-$q$ ($q_1 = 0.005\text{ m}^2/\text{s}^3$) and Mode 2 maneuvering ($q_2 = 1.0\text{ m}^2/\text{s}^3$)—coupled by a $2\times 2$ Markov transition matrix $\boldsymbol{\Pi}$ and likelihood-weighted Gaussian moment matching. Crucially, however, kinematics must respect **physical modality observability** ([Monograph 04](04-statistical-detection-and-evaluation.md)):
- For **active RF emitters** (Mode 4 FTM/MUSIC, Walk-Around RSSI), a stationary target ($\mathbf{v} = \mathbf{0}$) continues radiating beacons; the low-$q$ mode locks tightly onto its coordinates.
- For **passive motion-differential sensors** (Mode 7 passive bistatic Doppler, Variance-RTI, or Track 2 CSI change detection), a target that stops moving yields **zero Doppler shift** ($f_D = 0$) and falls back into static background clutter! When detections vanish on a passive track, the track enters `Coasting` and then `Deleted` (`unavailable`)—never asserting that the room is empty, strictly honoring SeeFi's empty-vs.-still non-identifiability theorem ([Monograph 04](04-statistical-detection-and-evaluation.md)).

---

## 2. Nonlinear Multi-Modal Observation Fusion & Robust Non-Gaussian Filtering

Fusing heterogeneous RF sensors in a single unified tracker requires expressing every SeeFi modality in a common 3D room coordinate frame (`RtiRoomGeometry`: $x \in [-3, 3]\text{ m}$, $y \in [-2.5, 2.5]\text{ m}$, $z \in [0, 2.8]\text{ m}$) with **exact analytical Jacobians**, **circular manifold wrapping** for bearings, **numerically SPD covariance updates**, and **robust heavy-tailed M-estimation** against indoor NLOS multipath spikes.

### 2.1 Asynchronous Multi-Modal Observation Models & Exact Analytical Jacobians

Let the 3D Constant-Velocity state be $\mathbf{x} = [\mathbf{p}^T, \mathbf{v}^T]^T = [x, y, z, v_x, v_y, v_z]^T \in \mathbb{R}^6$ (with planar 4D specialization dropping $z, v_z$). Because sensor observations arrive asynchronously on monotonic timestamps $t_k$, sequential Bayesian updating propagates $(\hat{\mathbf{x}}, \mathbf{P})$ across exact $\Delta t_k = t_k - t_{k-1}$ and assimilates whichever modality packet arrived at $t_k$—avoiding artificial time-binning lag.

#### Modality A — Mode 3 Through-Wall RTI Hotspots ([`rti.rs`](../../crates/seefi-core/src/rti.rs))
Each `RtiHotspot` extracts a 2D spatial attenuation peak $\mathbf{z}_{\text{RTI}} = [x_{\text{hs}}, y_{\text{hs}}]^T \in \mathbb{R}^2$ from the Tikhonov-MAP Gaussian-process field $\hat{\mathbf{x}}_{\text{img}} = \mathbf{\Pi}\Delta\mathbf{y}$:

$$
h_{\text{RTI}}(\mathbf{x}) = \begin{bmatrix} x \\ y \end{bmatrix}, \qquad
\mathbf{H}_{\text{RTI}} = \begin{bmatrix} 1 & 0 & 0 & 0 & 0 & 0 \\ 0 & 1 & 0 & 0 & 0 & 0 \end{bmatrix} \in \mathbb{R}^{2 \times 6}.
$$

Its measurement covariance $\mathbf{R}_{\text{RTI}} = \sigma_{\text{RTI}}^2 \mathbf{I}_2$ is anchored directly to `RtiHotspot::uncertainty_radius_m` ($r_{90}$, the $90\%$ circular radius where $\chi^2_2(0.90) = 4.6052$): $\sigma_{\text{RTI}} = r_{90} / \sqrt{4.6052} \approx 0.4660\,r_{90}$, naturally incorporating the $1.35\times$ behind-wall link variance inflation (`link.crosses_wall`) and any masked dropped-link posterior inflation ([Monograph 11](11-radio-tomography-and-inverse-scattering.md)).

#### Modality B — Mode 4 802.11mc/az FTM Ranges + Coherent UCA MUSIC AoA ([`localize.rs`](../../crates/seefi-core/src/localize.rs))
For known 3D anchor $\mathbf{a}_i = [a_{ix}, a_{iy}, a_{iz}]^T$ (`LocalizationAnchor::pos`), let $\mathbf{d}_i = \mathbf{p} - \mathbf{a}_i$ and $r_i = \|\mathbf{d}_i\|_2 = \sqrt{d_{ix}^2 + d_{iy}^2 + d_{iz}^2}$ with unit line-of-sight vector $\hat{\mathbf{u}}_i = \mathbf{d}_i / r_i$:

1. **802.11mc/az FTM Two-Way Range ($z_{\text{FTM},i} \in \mathbb{R}_+$):**
   $$
   h_{\text{FTM},i}(\mathbf{x}) = \|\mathbf{p} - \mathbf{a}_i\|_2 = r_i, \qquad
   \mathbf{H}_{\text{FTM},i}(\mathbf{x}) = \begin{bmatrix} \dfrac{x - a_{ix}}{r_i} & \dfrac{y - a_{iy}}{r_i} & \dfrac{z - a_{iz}}{r_i} & 0 & 0 & 0 \end{bmatrix} = \begin{bmatrix} \hat{\mathbf{u}}_i^T & \mathbf{0}_{1\times 3} \end{bmatrix}.
   $$
   In indoor NLOS conditions (e.g., crossing the `partition_y_m = 0.15 m` drywall or a blocked doorway), actual FTM measurements follow $z_{\text{FTM},i} = r_i + v_i + b_{\text{NLOS},i}$ where $v_i \sim \mathcal{N}(0, \sigma_{r,i}^2)$ and $b_{\text{NLOS},i} \ge 0$ is a strictly positive excess-path bias (Qi, Kobayashi, & Suda, 2006)—motivating the asymmetric Huber / Student-$t$ update derived in §2.5!

2. **Coherent UCA MUSIC Azimuth Bearing ($z_{\theta,j} \in S^1$, `MusicSpectrum::peak_bearings_deg`):**
   Let horizontal displacement be $\Delta x_j = x - a_{jx}$, $\Delta y_j = y - a_{jy}$, and horizontal range squared be $\rho_j^2 = \Delta x_j^2 + \Delta y_j^2$ (clamped at $\rho_j \ge 0.15\text{ m}$ to prevent singular division when passing directly over the array):
   $$
   h_{\theta,j}(\mathbf{x}) = \operatorname{atan2}(y - a_{jy},\ x - a_{jx}), \qquad
   \mathbf{H}_{\theta,j}(\mathbf{x}) = \begin{bmatrix} -\dfrac{y - a_{jy}}{\rho_j^2} & \dfrac{x - a_{jx}}{\rho_j^2} & 0 & 0 & 0 & 0 \end{bmatrix}.
   $$
   **Critical $S^1$ Manifold Wrapping Rule:** Subtraction on $\mathbb{R}$ fails discontinuously across the $\pm\pi$ branch cut (e.g., $z_\theta = +179^\circ$, $\hat{z}_\theta = -179^\circ$ yields $+358^\circ$ instead of $-2^\circ$, violently corrupting the filter!). Every bearing innovation **must** be wrapped onto $(-\pi, \pi]$:
   $$
   \nu_{\theta,j} = \operatorname{wrap}_{(-\pi,\pi]}\!\bigl(z_{\theta,j} - h_{\theta,j}(\hat{\mathbf{x}})\bigr).
   $$
   If a 2D planar URA additionally measures elevation $\phi_j = \operatorname{atan2}(z - a_{jz}, \rho_j)$, its exact Jacobian is $\mathbf{H}_{\phi,j} = \bigl[-\frac{\Delta x_j \Delta z_j}{r_j^2 \rho_j},\ -\frac{\Delta y_j \Delta z_j}{r_j^2 \rho_j},\ \frac{\rho_j}{r_j^2},\ 0,\ 0,\ 0\bigr]$.

#### Modality C — Mode 7 Passive Bistatic Wi-Fi Radar Range & Doppler ([Monograph 13](13-rf-holography-sar-and-passive-bistatic-radar.md), §4; [`fresnel.rs`](../../crates/seefi-core/src/fresnel.rs))
Consider an ambient Wi-Fi transmitter at $\mathbf{p}_T$ and a coherent dual-channel passive receiver at $\mathbf{p}_R$ with baseline $L = \|\mathbf{p}_R - \mathbf{p}_T\|_2$ and carrier wavelength $\lambda = c/f_c$. Let $\mathbf{d}_T = \mathbf{p} - \mathbf{p}_T$ ($d_T = \|\mathbf{d}_T\|_2$, $\hat{\mathbf{u}}_T = \mathbf{d}_T / d_T$) and $\mathbf{d}_R = \mathbf{p} - \mathbf{p}_R$ ($d_R = \|\mathbf{d}_R\|_2$, $\hat{\mathbf{u}}_R = \mathbf{d}_R / d_R$). The Cross-Ambiguity Function (CAF) peak yields **two coupled observables**—excess bistatic range $r_b$ and instantaneous bistatic Doppler shift $f_D$:

$$
h_{\text{BR}}(\mathbf{x}) = d_T + d_R - L, \qquad
h_{f_D}(\mathbf{x}) = -\frac{1}{\lambda}\frac{d}{dt}(d_T + d_R) = -\frac{1}{\lambda}\bigl(\hat{\mathbf{u}}_T + \hat{\mathbf{u}}_R\bigr)^T \mathbf{v}.
$$

Notice the profound difference from Modes 3 and 4: **bistatic Doppler directly observes target velocity $\mathbf{v}$**, and its exact Jacobian has **non-zero position–velocity cross-coupling** arising from the curvature of the constant-range Fresnel ellipsoids! Differentiating $\hat{\mathbf{u}}_T = \mathbf{d}_T / d_T$ with respect to $\mathbf{p}$ yields the orthogonal projection operator $\frac{\partial \hat{\mathbf{u}}_T}{\partial \mathbf{p}} = \frac{1}{d_T}(\mathbf{I}_3 - \hat{\mathbf{u}}_T\hat{\mathbf{u}}_T^T)$, giving the **exact $2 \times 6$ Passive Bistatic Radar Jacobian**:

$$
\mathbf{H}_{\text{PBR}}(\mathbf{x}) = \begin{bmatrix}
(\hat{\mathbf{u}}_T + \hat{\mathbf{u}}_R)^T & \mathbf{0}_{1 \times 3} \\[8pt]
-\dfrac{1}{\lambda}\,\mathbf{v}^T\!\left(\dfrac{\mathbf{I}_3 - \hat{\mathbf{u}}_T\hat{\mathbf{u}}_T^T}{d_T} + \dfrac{\mathbf{I}_3 - \hat{\mathbf{u}}_R\hat{\mathbf{u}}_R^T}{d_R}\right) & -\dfrac{1}{\lambda}(\hat{\mathbf{u}}_T + \hat{\mathbf{u}}_R)^T
\end{bmatrix}.
$$

**Direct Algebraic Continuity with [`fresnel.rs`](../../crates/seefi-core/src/fresnel.rs):** Look at the spatial gradient vector $\mathbf{g}_b \equiv \hat{\mathbf{u}}_T + \hat{\mathbf{u}}_R$ appearing in *both* the bistatic range row and the Doppler velocity block! Its norm satisfies $\|\mathbf{g}_b\|_2 = 2\cos(\beta/2)$, where $\beta = \angle(\mathbf{p}_T, \mathbf{p}, \mathbf{p}_R)$ is the bistatic angle—matching `grad_norm = (v1.scale(1.0/d1) + v2.scale(1.0/d2)).len() * 0.5` in [`fresnel.rs`](../../crates/seefi-core/src/fresnel.rs#L193) verbatim! Strictly on the TX–RX baseline ($\beta = \pi$, $\hat{\mathbf{u}}_T = -\hat{\mathbf{u}}_R$), $\mathbf{g}_b = \mathbf{0}$ identically: **both** the range Jacobian and the velocity-Doppler Jacobian vanish simultaneously (a geometric observability blind zone where only the second-order curvature term $\partial f_D/\partial \mathbf{p}$ survives weakly!). Conversely, off-axis ($\cos(\beta/2) \ge 0.5$), a single $2.437\text{ GHz}$ passive radar link with $\sigma_{f_D} = 1.0\text{ Hz}$ measures the bisector velocity component to $\sigma_{v,\text{bis}} = \frac{\lambda \sigma_{f_D}}{2\cos(\beta/2)} \approx 6.2\text{--}12.3\text{ cm/s}$ directly—an order of magnitude sharper than single-step position differencing!

#### Modality D — Walk-Around Log-Distance RSSI ([`wifi_scan.rs`](../../crates/seefi-core/src/wifi_scan.rs))
For a user-logged mobile receiver stop at known coordinate $\mathbf{s}_k = [s_{kx}, s_{ky}]^T$ measuring an emitter at $\mathbf{p} = [x, y]^T$ with unknown 1-meter reference power $P_0$ (augmented into state $\tilde{\mathbf{x}} = [x, y, v_x, v_y, P_0]^T$ with $q_{P_0} \approx 0$ for fixed-power APs) and path-loss exponent $n$:

$$
h_{\text{RSS}}(\tilde{\mathbf{x}}; \mathbf{s}_k) = P_0 - 10\,n\,\log_{10}\!\bigl(\max(d_{\min},\, d_k)\bigr), \qquad d_k = \|\mathbf{p} - \mathbf{s}_k\|_2,\quad \gamma_{\text{PL}} \equiv \frac{10\,n}{\ln 10},
$$

$$
\mathbf{H}_{\text{RSS}}(\tilde{\mathbf{x}}; \mathbf{s}_k) = \begin{bmatrix} -\dfrac{\gamma_{\text{PL}}(x - s_{kx})}{d_k^2} & -\dfrac{\gamma_{\text{PL}}(y - s_{ky})}{d_k^2} & 0 & 0 & 1 \end{bmatrix},
$$

matching line 649 of [`wifi_scan.rs`](../../crates/seefi-core/src/wifi_scan.rs#L649) identically. **Critical Spatial-Correlation Guard:** Because indoor log-normal shadowing exhibits spatial correlation distance $d_{\text{corr}} \approx 1.0\text{--}2.0\text{ m}$ (Gudmundson, 1991; [Monograph 12](12-array-signal-processing-music-esprit-and-ftm.md), §5.3), feeding $10\text{ Hz}$ beacon RSSI updates from a slowly walking laptop into an i.i.d. Kalman filter violates white measurement noise and produces catastrophically overconfident ellipses (quantified exactly in Table 4.4!). Sequential RSSI fusion must therefore either **(i) spatially downsample updates** to step spacing $\Delta s \ge 0.75\,d_{\text{corr}}$ ($\sim 1.0\text{ m}$) or **(ii) augment a spatially-correlated Ornstein–Uhlenbeck shadowing state** $b_{\text{sh},k} = e^{-\Delta s_k / d_{\text{corr}}} b_{\text{sh},k-1} + \eta_k$ with $\operatorname{Var}(\eta_k) = \sigma_{\text{sh}}^2(1 - e^{-2\Delta s_k/d_{\text{corr}}})$!

| Modality & SeeFi Module | Observable $\mathbf{z}_k$ | State Coupling | Exact Analytical Jacobian Row(s) $\mathbf{H}_k$ | Native Rate & Nominal $\sigma$ | Primary Non-Gaussian / Geometric Hazard |
|---|---|---|---|---|---|
| **Mode 3: RTI Hotspots** ([`rti.rs`](../../crates/seefi-core/src/rti.rs)) | $[x_{\text{hs}}, y_{\text{hs}}]^T$ | Linear in $(x, y)$ | $\begin{bmatrix} \mathbf{I}_2 & \mathbf{0} \end{bmatrix}$ | $10\text{--}20\text{ Hz}$; $\sigma_{2\text{D}} \approx 0.25\text{--}0.40\text{ m}$ | Behind-wall PSF widening; two-target blob coalescence; static baseline fade |
| **Mode 4a: 802.11mc/az FTM** ([`localize.rs`](../../crates/seefi-core/src/localize.rs)) | $r_i = \|\mathbf{p} - \mathbf{a}_i\|_2$ | Nonlinear in $\mathbf{p}$ | $\begin{bmatrix} \hat{\mathbf{u}}_i^T & \mathbf{0}_{1\times 3} \end{bmatrix}$ | $2\text{--}10\text{ Hz}$; $\sigma_r \approx 0.20\text{--}1.0\text{ m}$ | Strictly positive asymmetric NLOS wall/diffraction spikes; ceiling-only VDOP |
| **Mode 4b: UCA MUSIC AoA** ([`localize.rs`](../../crates/seefi-core/src/localize.rs)) | $\theta_j = \operatorname{atan2}(\Delta y_j, \Delta x_j)$ | Nonlinear in $(x, y)$ on $S^1$ | $\begin{bmatrix} -\Delta y_j/\rho_j^2 & \Delta x_j/\rho_j^2 & 0 & \mathbf{0} \end{bmatrix}$ | $5\text{--}20\text{ Hz}$; $\sigma_\theta \approx 1.5^\circ\text{--}5^\circ$ | $\pm\pi$ wrap discontinuity; coherent multipath rank collapse; $M=4$ ambiguity |
| **Mode 7: Passive Bistatic Radar** ([Monograph 13](13-rf-holography-sar-and-passive-bistatic-radar.md)) | $[r_b,\ f_D]^T$ | Coupled $(\mathbf{p}, \mathbf{v})$ | $\begin{bmatrix} (\hat{\mathbf{u}}_T+\hat{\mathbf{u}}_R)^T & \mathbf{0} \\ \partial f_D/\partial \mathbf{p} & -\frac{1}{\lambda}(\hat{\mathbf{u}}_T+\hat{\mathbf{u}}_R)^T \end{bmatrix}$ | $4\text{--}10\text{ Hz}$; $\sigma_{r_b} \sim 2\text{--}5\text{ m}$, $\sigma_{f_D} \approx 0.5\text{--}2\text{ Hz}$ | Zero sensitivity on TX–RX baseline ($\beta=\pi$); DSI clutter leakage; limb micro-Doppler |
| **Walk-Around RSSI** ([`wifi_scan.rs`](../../crates/seefi-core/src/wifi_scan.rs)) | $P_k\ [\text{dBm}]$ | Nonlinear in $(x, y, P_0)$ | $\begin{bmatrix} -\frac{\gamma_{\text{PL}}\Delta x}{d^2} & -\frac{\gamma_{\text{PL}}\Delta y}{d^2} & 0 & 0 & 1 \end{bmatrix}$ | $0.3\text{--}2\text{ Hz}$; $\sigma_{\text{sh}} \approx 3\text{--}5\text{ dB}$ | Gudmundson spatial correlation ($d_{\text{corr}} \approx 1.5\text{ m}$); body blockage ($6\text{--}12\text{ dB}$) |

*Table 2.1: Unified analytical observation models and Jacobians across all SeeFi RF spatial modalities.*

```mermaid
flowchart LR
    S1["Mode 3 RTI Hotspots (rti.rs)"] --> Q["Asynchronous Timestamp Queue (MonotonicNs)"]
    S2["Mode 4 FTM Ranges + MUSIC AoA (localize.rs)"] --> Q
    S3["Mode 7 Passive Radar Range-Doppler (CAF/ECA)"] --> Q
    S4["Walk-Around RSSI Stops (wifi_scan.rs)"] --> Q
    Q --> P["Exact CWNA / Singer Prediction F(dt), Q(dt)"]
    P --> G["Mahalanobis Innovation Gate (chi2, S1 Wrap)"]
    G --> A["Multi-Target Association (GNN Hungarian / JPDA)"]
    A --> R["Robust IRLS Weighting (Huber / Student-t)"]
    R --> U["Joseph-Form SPD Covariance Update (f64)"]
    U --> M["Track Lifecycle Manager (M/N, Coast, Swap Risk)"]
    M --> V["Honest 3D Trajectory + 95% Ellipsoids (render3d.rs)"]
```

### 2.2 Extended Kalman Filter (EKF) & Exact Joseph-Form SPD Stability

Given posterior $(\hat{\mathbf{x}}_{k-1|k-1}, \mathbf{P}_{k-1|k-1})$ and asynchronous step $\Delta t_k = t_k - t_{k-1} > 0$, linear kinematic prediction is exact:

$$
\hat{\mathbf{x}}_{k|k-1} = \mathbf{F}(\Delta t_k)\,\hat{\mathbf{x}}_{k-1|k-1}, \qquad
\mathbf{P}_{k|k-1} = \mathbf{F}(\Delta t_k)\,\mathbf{P}_{k-1|k-1}\,\mathbf{F}(\Delta t_k)^T + \mathbf{Q}(\Delta t_k).
$$

Linearizing $h(\mathbf{x})$ about $\hat{\mathbf{x}}_{k|k-1}$ with analytical Jacobian $\mathbf{H}_k = \left.\frac{\partial h}{\partial \mathbf{x}}\right|_{\hat{\mathbf{x}}_{k|k-1}}$ yields the innovation $\boldsymbol{\nu}_k = \mathbf{z}_k \ominus h(\hat{\mathbf{x}}_{k|k-1})$ (using circular wrapping on angular rows), innovation covariance $\mathbf{S}_k$, and optimal Kalman gain $\mathbf{K}_k$:

$$
\mathbf{S}_k = \mathbf{H}_k \mathbf{P}_{k|k-1} \mathbf{H}_k^T + \mathbf{R}_k, \qquad
\mathbf{K}_k = \mathbf{P}_{k|k-1}\mathbf{H}_k^T \mathbf{S}_k^{-1}, \qquad
\hat{\mathbf{x}}_{k|k} = \hat{\mathbf{x}}_{k|k-1} + \mathbf{K}_k \boldsymbol{\nu}_k.
$$

In textbook treatments, the covariance update is written as the short form $\mathbf{P}_{k|k}^{\text{short}} = (\mathbf{I} - \mathbf{K}_k \mathbf{H}_k)\mathbf{P}_{k|k-1}$. In finite-precision IEEE 754 arithmetic—especially when fusing mixed-scale measurements (e.g., high-precision $1.5^\circ$ MUSIC bearing with $\sigma_\theta^2 = 6.85 \times 10^{-4}\text{ rad}^2$ alongside coarse $2\text{ m}$ range or high initial prior variance $P_0 = 10^2\text{ m}^2$)—subtracting two nearly equal large matrices destroys symmetry and produces **negative eigenvalues**, causing subsequent Cholesky factorizations or Mahalanobis gates to fail catastrophically (Bierman, 1977).

**Proposition 2.1 (Joseph-Form Covariance Exactness, SPD Preservation, and Quadratic Gain Sensitivity; Bucy & Joseph, 1968).**
*Let $\mathbf{P}_{k|k-1} \succ \mathbf{0}$ and $\mathbf{R}_k \succ \mathbf{0}$, and let $\mathbf{K} \in \mathbb{R}^{n_x \times n_z}$ be **any** gain matrix (optimal, suboptimal, robust-reweighted, or finite-precision perturbed $\mathbf{K} = \mathbf{K}_k^* + \delta\mathbf{K}$). The true posterior error covariance of the linear estimator $\hat{\mathbf{x}}_{k|k} = \hat{\mathbf{x}}_{k|k-1} + \mathbf{K}(\mathbf{z}_k - \mathbf{H}_k\hat{\mathbf{x}}_{k|k-1})$ is given **identically** by the Joseph stabilized form:*

$$
\mathbf{P}_{k|k}^{\text{Joseph}}(\mathbf{K}) = (\mathbf{I} - \mathbf{K}\mathbf{H}_k)\,\mathbf{P}_{k|k-1}\,(\mathbf{I} - \mathbf{K}\mathbf{H}_k)^T + \mathbf{K}\mathbf{R}_k\mathbf{K}^T.
$$

*Moreover: (i) $\mathbf{P}_{k|k}^{\text{Joseph}}(\mathbf{K})$ is strictly symmetric positive-definite ($\succ \mathbf{0}$) for every $\mathbf{K}$; and (ii) errors in $\mathbf{K}$ perturb $\mathbf{P}_{k|k}^{\text{Joseph}}$ only to **second order**:*

$$
\mathbf{P}_{k|k}^{\text{Joseph}}(\mathbf{K}_k^* + \delta\mathbf{K}) = \mathbf{P}_{k|k}^{\text{opt}} + \delta\mathbf{K}\,\mathbf{S}_k\,\delta\mathbf{K}^T \succeq \mathbf{P}_{k|k}^{\text{opt}}.
$$

**Proof.** Writing the estimation error $\mathbf{e}_{k|k} \equiv \mathbf{x}_k - \hat{\mathbf{x}}_{k|k} = (\mathbf{I} - \mathbf{K}\mathbf{H}_k)\mathbf{e}_{k|k-1} - \mathbf{K}\mathbf{v}_k$ with uncorrelated $\mathbf{e}_{k|k-1}$ and $\mathbf{v}_k$, taking $\mathbb{E}[\mathbf{e}_{k|k}\mathbf{e}_{k|k}^T]$ immediately yields $(\mathbf{I} - \mathbf{K}\mathbf{H}_k)\mathbf{P}_{k|k-1}(\mathbf{I} - \mathbf{K}\mathbf{H}_k)^T + \mathbf{K}\mathbf{R}_k\mathbf{K}^T$.
- *(i) Strict SPD:* For any nonzero $\mathbf{u} \in \mathbb{R}^{n_x}$, $\mathbf{u}^T \mathbf{P}_{k|k}^{\text{Joseph}} \mathbf{u} = \|(\mathbf{I} - \mathbf{K}\mathbf{H}_k)^T\mathbf{u}\|_{\mathbf{P}_{k|k-1}}^2 + \|\mathbf{K}^T\mathbf{u}\|_{\mathbf{R}_k}^2 \ge 0$. Equality to $0$ requires both $\mathbf{K}^T\mathbf{u} = \mathbf{0}$ and $(\mathbf{I} - \mathbf{H}_k^T\mathbf{K}^T)\mathbf{u} = \mathbf{u} = \mathbf{0}$, contradiction! Hence $\mathbf{P}_{k|k}^{\text{Joseph}} \succ \mathbf{0}$ unconditionally (a sum of two symmetric positive-semidefinite Gram products with zero subtraction!).
- *(ii) Quadratic perturbation:* Expanding $\mathbf{K} = \mathbf{K}_k^* + \delta\mathbf{K}$ and using the optimality orthogonality identity $\mathbf{K}_k^* \mathbf{S}_k = \mathbf{P}_{k|k-1}\mathbf{H}_k^T$:
  $$
  \mathbf{P}_{k|k}^{\text{Joseph}}(\mathbf{K}_k^* + \delta\mathbf{K}) = \mathbf{P}_{k|k}^{\text{Joseph}}(\mathbf{K}_k^*) + \delta\mathbf{K}\bigl(\mathbf{K}_k^*\mathbf{S}_k - \mathbf{P}_{k|k-1}\mathbf{H}_k^T\bigr)^T + \bigl(\mathbf{K}_k^*\mathbf{S}_k - \mathbf{P}_{k|k-1}\mathbf{H}_k^T\bigr)\delta\mathbf{K}^T + \delta\mathbf{K}\mathbf{S}_k\delta\mathbf{K}^T = \mathbf{P}_{k|k}^{\text{opt}} + \delta\mathbf{K}\mathbf{S}_k\delta\mathbf{K}^T.
  $$
  Both linear terms vanish identically, proving first-order immunity to floating-point gain rounding and guaranteeing conservative (never overconfident!) covariance even under approximate gains! $\qquad \square$

### 2.3 Unscented Kalman Filter (Julier–Uhlmann Sigma Points) & Nonlinear Curvature

When an RF target passes close to a single anchor or bearing array ($\sigma_p / d \gtrsim 0.25$) or when angular uncertainty is broad ($\sigma_\theta \gtrsim 15^\circ$), first-order Jacobian linearization breaks down because curved range circles and polar wedges exhibit strong second-order curvature ("banana-shaped" posteriors). The **Unscented Transform (UT)** and **Scaled Unscented Kalman Filter (UKF)** (Julier & Uhlmann, 1997, 2004; Wan & van der Merwe, 2000) replace analytical linearization with deterministic propagation of $2n_x + 1$ weighted **sigma points**.

Given $(\hat{\mathbf{x}}_{k|k-1}, \mathbf{P}_{k|k-1})$ with lower-triangular Cholesky factor $\mathbf{L}\mathbf{L}^T = \mathbf{P}_{k|k-1}$ ($\mathbf{l}_i$ denoting column $i$ of $\mathbf{L}$), choose scaling parameters $\alpha \in (0, 1]$, $\kappa \ge 0$, $\beta \ge 0$ (canonical Gaussian choice $\beta = 2$), and composite scaling $\lambda_{\text{UT}} = \alpha^2(n_x + \kappa) - n_x$:

$$
\boldsymbol{\chi}_0 = \hat{\mathbf{x}}_{k|k-1}, \qquad
\boldsymbol{\chi}_i = \hat{\mathbf{x}}_{k|k-1} + \sqrt{n_x + \lambda_{\text{UT}}}\,\mathbf{l}_i, \qquad
\boldsymbol{\chi}_{i+n_x} = \hat{\mathbf{x}}_{k|k-1} - \sqrt{n_x + \lambda_{\text{UT}}}\,\mathbf{l}_i \qquad (i = 1, \dots, n_x),
$$

with mean and covariance weights

$$
W_0^{(m)} = \frac{\lambda_{\text{UT}}}{n_x + \lambda_{\text{UT}}}, \qquad
W_0^{(c)} = \frac{\lambda_{\text{UT}}}{n_x + \lambda_{\text{UT}}} + (1 - \alpha^2 + \beta), \qquad
W_i^{(m)} = W_i^{(c)} = \frac{1}{2(n_x + \lambda_{\text{UT}})} \quad (i = 1, \dots, 2n_x).
$$

Propagating each sigma point through the exact nonlinear RF sensor map $\boldsymbol{\zeta}_i = h(\boldsymbol{\chi}_i)$ produces predicted observation mean $\hat{\mathbf{z}}_{k|k-1}$, innovation covariance $\mathbf{S}_k$, and state–measurement cross-covariance $\mathbf{P}_{xz}$:

$$
\hat{\mathbf{z}}_{k|k-1} = \sum_{i=0}^{2n_x} W_i^{(m)} \boldsymbol{\zeta}_i \quad \bigl(\text{for } S^1 \text{ AoA: } \hat{\theta} = \operatorname{atan2}\!\Bigl(\sum_i W_i^{(m)}\sin\theta_i,\ \sum_i W_i^{(m)}\cos\theta_i\Bigr)\bigr),
$$

$$
\mathbf{S}_k = \mathbf{R}_k + \sum_{i=0}^{2n_x} W_i^{(c)}\,(\boldsymbol{\zeta}_i \ominus \hat{\mathbf{z}}_{k|k-1})(\boldsymbol{\zeta}_i \ominus \hat{\mathbf{z}}_{k|k-1})^T, \qquad
\mathbf{P}_{xz} = \sum_{i=0}^{2n_x} W_i^{(c)}\,(\boldsymbol{\chi}_i - \hat{\mathbf{x}}_{k|k-1})(\boldsymbol{\zeta}_i \ominus \hat{\mathbf{z}}_{k|k-1})^T,
$$

followed by $\mathbf{K}_k = \mathbf{P}_{xz}\mathbf{S}_k^{-1}$, $\hat{\mathbf{x}}_{k|k} = \hat{\mathbf{x}}_{k|k-1} + \mathbf{K}_k(\mathbf{z}_k \ominus \hat{\mathbf{z}}_{k|k-1})$, and $\mathbf{P}_{k|k} = \mathbf{P}_{k|k-1} - \mathbf{K}_k \mathbf{S}_k \mathbf{K}_k^T$. (Note: when $\alpha < 1$, $W_0^{(c)}$ can be negative, risking non-SPD $\mathbf{S}_k$; using the **Square-Root UKF** via QR + rank-1 Cholesky downdate, or setting $\alpha = 1, \kappa = 3 - n_x$ for $n_x \le 3$, preserves strict SPD!)

**Theorem 2.1 (Moment-Matching Accuracy of the Unscented Transform; Julier & Uhlmann, 2004).**
*For any smooth nonlinearity $h: \mathbb{R}^{n_x} \to \mathbb{R}^{n_z}$ and any symmetric prior distribution with mean $\bar{\mathbf{x}}$ and covariance $\mathbf{P}$ (odd central moments zero), the Unscented Transform matches the true transformed mean $\mathbb{E}[h(\mathbf{x})]$ exactly through **3rd order** in the Taylor series (and **2nd order** for arbitrary non-symmetric priors), and matches the true covariance $\operatorname{Cov}[h(\mathbf{x})]$ through **2nd order** (capturing exact Hessian curvature errors missed by EKF's 1st-order truncation; and matching Gaussian 4th-order kurtosis terms along the principal axes when $\beta = 2$ or $n_x + \kappa = 3$).*

**Proof Sketch.** Let $\boldsymbol{\delta}_i = \boldsymbol{\chi}_i - \bar{\mathbf{x}}$ and expand $h(\bar{\mathbf{x}} + \boldsymbol{\delta}) = h(\bar{\mathbf{x}}) + D_{\boldsymbol{\delta}} h + \frac{1}{2}D_{\boldsymbol{\delta}}^2 h + \frac{1}{6}D_{\boldsymbol{\delta}}^3 h + \cdots$. Because the sigma points come in antipodal pairs $\pm\sqrt{n_x+\lambda_{\text{UT}}}\,\mathbf{l}_i$ with equal weights $W_i^{(m)} = W_{i+n_x}^{(m)}$, every odd-order term vanishes identically ($\sum W_i^{(m)} \boldsymbol{\delta}_i = \mathbf{0}$, $\sum W_i^{(m)} D_{\boldsymbol{\delta}_i}^3 h = \mathbf{0}$). For the 2nd-order term, $\sum_{i=0}^{2n_x} W_i^{(m)} \boldsymbol{\delta}_i \boldsymbol{\delta}_i^T = 2 \cdot \frac{n_x + \lambda_{\text{UT}}}{2(n_x + \lambda_{\text{UT}})} \sum_{j=1}^{n_x} \mathbf{l}_j \mathbf{l}_j^T = \mathbf{L}\mathbf{L}^T = \mathbf{P}$, matching $\frac{1}{2}\operatorname{tr}(\mathbf{P}\,\nabla^2 h)$ identically—whereas EKF omits $\frac{1}{2}\operatorname{tr}(\mathbf{P}\nabla^2 h)$ completely! Similarly, forming $\sum W_i^{(c)} (h(\boldsymbol{\chi}_i) - \hat{\mathbf{z}})(h(\boldsymbol{\chi}_i) - \hat{\mathbf{z}})^T$ matches the exact 2nd-order $\mathbf{H}\mathbf{P}\mathbf{H}^T$ term plus the $\frac{1}{4}\operatorname{Var}(D_{\boldsymbol{\delta}}^2 h)$ banana-curvature correction at $O(\mathbf{P}^2)$ controlled by $W_0^{(c)} = W_0^{(m)} + (1 - \alpha^2 + \beta)$. $\qquad \square$

**Worked Polar-to-Cartesian Banana Calculation (When UKF Decisively Beats EKF):** Consider converting a noisy close-range polar RF fix ($r_0 = 1.00\text{ m}$, $\sigma_r = 0.05\text{ m}$, coarse array bearing $\sigma_\theta = 25^\circ = 0.4363\text{ rad}$ centered at $\theta_0 = 0$) into Cartesian $(x, y) = (r\cos\theta, r\sin\theta)$:
- **Exact analytical moments:** $\mathbb{E}[x] = r_0 e^{-\sigma_\theta^2/2} = \mathbf{0.90920\text{ m}}$, $\sigma_x = \mathbf{0.13089\text{ m}}$, $\sigma_y = \mathbf{0.39841\text{ m}}$.
- **First-order EKF:** $\hat{x} = \mathbf{1.00000\text{ m}}$ (**$+9.08\text{ cm}$ radial bias!**), $\hat{\sigma}_x = \mathbf{0.05000\text{ m}}$ (**$-61.8\%$ catastrophic radial overconfidence**—blind to the inward arc curvature!), $\hat{\sigma}_y = 0.43633\text{ m}$ ($+9.5\%$).
- **UKF ($\alpha = 1, \beta = 0, \kappa = 1$, matching Gaussian 4th moment $n + \kappa = 3$):** $\hat{x} = \mathbf{0.90925\text{ m}}$ (**$0.06\text{ mm}$ bias—$1{,}500\times$ more accurate than EKF!**), $\hat{\sigma}_x = \mathbf{0.13773\text{ m}}$ ($+5.2\%$), $\hat{\sigma}_y = \mathbf{0.39597\text{ m}}$ ($-0.6\%$).
- **Scaled UKF ($\alpha = 0.01, \beta = 2, \kappa = 0$):** $\hat{x} = 0.90481\text{ m}$ ($-4.4\text{ mm}$ bias), $\hat{\sigma}_x = 0.14361\text{ m}$ ($+9.7\%$).

### 2.4 Sequential Importance Resampling (SIR) Particle Filter

Both EKF and UKF approximate the posterior $p(\mathbf{x}_k | \mathbf{z}_{1:k})$ as a **single unimodal Gaussian**. When an RF posterior is genuinely **multimodal**—for example, a single 2-anchor FTM fix with mirror ambiguity across the baseline, an ambiguous 4-element UCA rank-1 twin bearing ([Monograph 12](12-array-signal-processing-music-esprit-and-ftm.md), Theorem 1.1), or non-convex floorplan wall constraints—a **Sequential Importance Resampling (SIR) Particle Filter** (Gordon, Salmond, & Smith, 1993; Arulampalam et al., 2002) approximates the full non-Gaussian posterior by $N_p$ weighted Monte Carlo samples $\{(\mathbf{x}_k^{(i)}, w_k^{(i)})\}_{i=1}^{N_p}$:

$$
\hat{p}(\mathbf{x}_k \mid \mathbf{z}_{1:k}) = \sum_{i=1}^{N_p} w_k^{(i)}\,\delta\!\bigl(\mathbf{x}_k - \mathbf{x}_k^{(i)}\bigr), \qquad \sum_{i=1}^{N_p} w_k^{(i)} = 1.
$$

At each step $k$:
1. **Importance Propagation:** Draw $\mathbf{x}_k^{(i)} \sim q(\mathbf{x}_k \mid \mathbf{x}_{k-1}^{(i)}, \mathbf{z}_k)$. In the bootstrap SIR filter, $q = p(\mathbf{x}_k \mid \mathbf{x}_{k-1}^{(i)}) = \mathcal{N}(\mathbf{F}\mathbf{x}_{k-1}^{(i)}, \mathbf{Q})$.
2. **Exact Non-Gaussian Likelihood Weighting:** Update in log-domain (preventing underflow via log-sum-exp normalization):
   $$
   \log \tilde{w}_k^{(i)} = \log w_{k-1}^{(i)} + \log p(\mathbf{z}_k \mid \mathbf{x}_k^{(i)}) + \log\frac{p(\mathbf{x}_k^{(i)} \mid \mathbf{x}_{k-1}^{(i)})}{q(\mathbf{x}_k^{(i)} \mid \mathbf{x}_{k-1}^{(i)}, \mathbf{z}_k)}.
   $$
   Crucially, $p(\mathbf{z}_k \mid \mathbf{x}_k^{(i)})$ can be an exact asymmetric **LOS/NLOS mixture** $(1 - p_{\text{NLOS}})\mathcal{N}(r_i, \sigma_r^2) + p_{\text{NLOS}}\operatorname{Exp}(\mu_b)$ or an arbitrary multimodal MUSIC/RTI likelihood surface!
3. **Effective Sample Size & Systematic Resampling:** Compute $N_{\text{eff}} = \bigl(\sum_{i=1}^{N_p} (w_k^{(i)})^2\bigr)^{-1} \in [1, N_p]$. Whenever $N_{\text{eff}} < \eta_{\text{res}} N_p$ (typically $\eta_{\text{res}} = 0.5$), run **$O(N_p)$ minimum-variance systematic resampling**: draw one uniform $u_0 \sim \mathcal{U}[0, 1/N_p)$, evaluate the cumulative weight CDF at $u_j = u_0 + j/N_p$ ($j = 0, \dots, N_p - 1$), reset $w_k^{(i)} = 1/N_p$, and apply mild **Gordon–Salmond–Smith roughening jitter** to prevent sample impoverishment (collapse onto a single duplicated particle).

**Honest Curse-of-Dimensionality Caveat:** In $4\text{D}$–$6\text{D}$ continuous tracking with tight multi-anchor likelihoods (e.g., 4 FTM ranges + 1 UCA bearing), the bootstrap prior $p(\mathbf{x}_k|\mathbf{x}_{k-1})$ is far broader than the narrow 5-channel likelihood peak. Without $N_p \ge 2{,}000$ particles plus roughening—or **Rao–Blackwellization (RBPF)**, which integrates out the linear-Gaussian velocity or Virtual Anchor states analytically inside each particle (Doucet et al., 2000; Gentner et al., 2016)—a naive $N_p = 500$ SIR filter suffers severe particle depletion, as demonstrated quantitatively in Table 2.2 below!

### 2.5 Heavy-Tailed Indoor Multipath & NLOS Robust Filtering (Huber & Student-$t$ M-Estimation)

Indoor RF measurements are **not Gaussian**. When a wall, refrigerator, or human body temporarily blocks the direct FTM path, the first arriving peak is a diffracted or wall-reflected path imparting a strictly positive NLOS range spike $b_{\text{NLOS}} \sim \operatorname{Exp}(\mu_b)$ ($\mu_b \approx 1.5\text{--}3.0\text{ m}$); similarly, coherent specular wall bounces pull a UCA MUSIC peak $15^\circ\text{--}40^\circ$ off bearing for several frames. As Table 2.2 proves, **both Standard EKF and Standard UKF collapse catastrophically under $15\%$ NLOS outliers** because their quadratic $\ell_2$ log-likelihood gives unbounded linear influence $\psi(e) = e$ to arbitrarily large residuals!

Two mathematically rigorous, zero-dependency robust filters solve this cleanly inside SeeFi's `tracker.rs`:

#### Robust Filter 1: Iteratively Reweighted Least-Squares (IRLS) Huber-EKF (Huber, 1964; Gandhi & Mili, 2010)
Cast the EKF update at step $k$ as the joint maximum a posteriori (MAP) regression over predicted prior and measurement residuals, whitened by $\mathbf{R}_k^{-1/2}$:

$$
\hat{\mathbf{x}}_{k|k} = \arg\min_{\mathbf{x}} \left[\frac{1}{2}(\mathbf{x} - \hat{\mathbf{x}}_{k|k-1})^T \mathbf{P}_{k|k-1}^{-1} (\mathbf{x} - \hat{\mathbf{x}}_{k|k-1}) + \sum_{m=1}^{n_z} \rho_{\text{H}}\!\bigl(e_m(\mathbf{x})\bigr)\right], \qquad e_m(\mathbf{x}) \equiv \frac{\bigl[\mathbf{z}_k \ominus h(\mathbf{x})\bigr]_m}{\sigma_m}.
$$

Using the convex **Huber loss** $\rho_{\text{H}}(e)$ (quadratic for $|e| \le \delta$, linear beyond $\delta$) with **asymmetric NLOS thresholds** $(\delta_+, \delta_-)$ (matching [Monograph 12](12-array-signal-processing-music-esprit-and-ftm.md), §4.4: tight $\delta_+ = 1.345$ against strictly positive NLOS range excess, looser $\delta_- = 2.50$ for negative range fluctuations; symmetric $\delta = 1.345$ for bearings/RTI to preserve **$95\%$ asymptotic efficiency** under pure Gaussian noise!):

$$
\rho_{\text{H}}(e; \delta) = \begin{cases} \frac{1}{2}e^2, & |e| \le \delta, \\ \delta|e| - \frac{1}{2}\delta^2, & |e| > \delta, \end{cases} \qquad
\psi_{\text{H}}(e) = \rho_{\text{H}}'(e) = \operatorname{clip}(e, -\delta, +\delta), \qquad
w_{\text{H}}(e) \equiv \frac{\psi_{\text{H}}(e)}{e} = \begin{cases} 1, & |e| \le \delta, \\ \delta / |e|, & |e| > \delta. \end{cases}
$$

Setting $\nabla_{\mathbf{x}} = \mathbf{0}$ yields a **2–3 iteration IRLS-EKF** where each scalar measurement variance $R_{mm}$ is inflated to $\tilde{R}_{mm}^{(j)} = R_{mm} / w_{\text{H}}(e_m^{(j)})$ and linearized about the current iterate $\hat{\mathbf{x}}^{(j)}$ via the iterated EKF innovation $\boldsymbol{\nu}_{\text{eff}}^{(j)} = (\mathbf{z}_k \ominus h(\hat{\mathbf{x}}^{(j)})) + \mathbf{H}_k^{(j)}(\hat{\mathbf{x}}^{(j)} - \hat{\mathbf{x}}_{k|k-1})$, finishing with a single Joseph-form covariance update using $\tilde{\mathbf{R}}_k$.

#### Robust Filter 2: Variational / Scale-Mixture Student-$t$ Kalman Filter (Roth, Özkan, & Gustafsson, 2013; Huang et al., 2017)
While Huber bounds the influence of an outlier to $|\psi_{\text{H}}(e)| \le \delta$, a giant $+8\text{ m}$ NLOS spike still pulls the estimate with full weight $\delta$! Modeling each independent measurement channel $m$ as a **heavy-tailed Student-$t$ distribution** with $\nu > 2$ degrees of freedom (typically $\nu = 3\text{--}4$) via its exact **Gamma–Gaussian scale-mixture hierarchy**:

$$
v_{k,m} \mid \lambda_{k,m} \sim \mathcal{N}\!\left(0,\; \frac{R_{mm}}{\lambda_{k,m}}\right), \qquad \lambda_{k,m} \sim \operatorname{Gamma}\!\left(\frac{\nu}{2},\; \frac{\nu}{2}\right),
$$

produces an exact closed-form Variational Bayes / EM coordinate-ascent update at iteration $j$:

$$
\hat{\lambda}_{k,m}^{(j)} = \mathbb{E}[\lambda_{k,m} \mid \mathbf{z}_k, \hat{\mathbf{x}}^{(j)}] = \frac{\nu + 1}{\nu + \bigl(e_m^{(j)}\bigr)^2}, \qquad
\tilde{R}_{mm}^{(j)} = \frac{R_{mm}}{\hat{\lambda}_{k,m}^{(j)}} = R_{mm}\,\frac{\nu + \bigl(e_m^{(j)}\bigr)^2}{\nu + 1}.
$$

(For a correlated $n_z$-dimensional block with joint Student-$t$ noise, $\hat{\lambda}_k = \frac{\nu + n_z}{\nu + \mathbf{r}_k^T \mathbf{R}_k^{-1} \mathbf{r}_k}$.)

**Proposition 2.2 (Redescending Influence Dominance of Student-$t$ over Huber under Giant Multipath Spikes).**
*The effective M-estimator influence function of the scalar Student-$t$ filter with $\nu$ degrees of freedom is $\psi_t(e) = \frac{(\nu + 1)e}{\nu + e^2}$, which is strictly **redescending**: $\lim_{|e| \to \infty} \psi_t(e) = 0$ with variance inflation $\tilde{R}_{mm} = \Theta(e^2) R_{mm}$ (quadratic rejection), whereas Huber's variance inflation grows only linearly ($\tilde{R}_{mm} = \Theta(|e|) R_{mm}$) with non-vanishing asymptotic pull $\lim_{|e| \to \infty} |\psi_{\text{H}}(e)| = \delta > 0$.*

**Proof.** Differentiating the negative log-likelihood $\rho_t(e) = \frac{\nu + 1}{2}\ln(1 + e^2/\nu)$ yields $\psi_t(e) = \rho_t'(e) = \frac{(\nu + 1)e}{\nu + e^2}$, which peaks at $|e| = \sqrt{\nu}$ and decays as $(\nu+1)/|e| \to 0$ as $|e| \to \infty$. Thus an isolated gross NLOS multipath spike ($|e| = 15\sigma$, e.g. $+3.0\text{ m}$ when $\sigma_r = 0.20\text{ m}$) receives weight $\hat{\lambda} = 4/228 = 0.0175$ (variance inflated $57\times$, virtually zero pull!) compared to Huber's $w_{\text{H}} = 1.345/15 = 0.0897$ ($11\times$ inflation). $\qquad \square$

### 2.6 Quantitative Multi-Filter Benchmark (200-Trial Deterministic Monte Carlo)

To verify these theoretical predictions directly inside SeeFi's canonical `6.0 × 5.0 m` room (`default_anchors`: 4 FTM corner anchors at $\sigma_r = 0.20\text{ m}$ + 1 UCA MUSIC array at $\sigma_\theta = 2.0^\circ$, $f_s = 10\text{ Hz}$, smooth Lissajous target trajectory, $200$ independent trials $\times$ $65$ steady-state frames $= 13{,}000$ evaluated steps), Table 2.2 contrasts all six filtering architectures under both clean Gaussian noise and realistic heavy-tailed indoor NLOS multipath ($15\%$ per-channel probability of $\operatorname{Exp}(2.5\text{ m})$ positive FTM range spikes and $15\%$ probability of $\pm 25^\circ$ AoA spikes).

| Filter Architecture | Order of Nonlinearity | Heavy-Tail Influence $\psi(e)$ | Clean Gaussian 2D RMSE (Max Err) | **15% NLOS Multipath 2D RMSE (Max Err)** | NLOS Error Reduction vs. EKF | Approx. FLOPs / Step (4D, 5 obs) | Relative Pure-Rust CPU Latency |
|---|---|---|---:|---:|---:|---:|---:|
| **Standard EKF (Joseph)** | 1st order | Unbounded ($\propto e$) | `0.0998 m` (`0.321 m`) | **`0.7555 m`** (`4.459 m`) | `1.00×` (diverges!) | `~1.8 kFLOP` | `1.0×` (`~0.8 µs`) |
| **Standard UKF (Scaled)** | 2nd / 3rd order | Unbounded ($\propto e$) | `0.0998 m` (`0.321 m`) | **`0.7552 m`** (`4.459 m`) | `1.00×` (diverges!) | `~6.4 kFLOP` | `3.5×` (`~2.8 µs`) |
| **Huber-Sym IRLS-EKF** ($\delta = 1.345$, 3 iters) | 1st (iterated) | Bounded ($\pm 1.345$) | `0.0984 m` (`0.320 m`) | **`0.1311 m`** (`0.529 m`) | **`5.76×`** | `~5.2 kFLOP` | `2.8×` (`~2.2 µs`) |
| **Huber-NLOS IRLS-EKF** ($\delta_+ = 1.345, \delta_- = 2.5$) | 1st (iterated) | Asymmetric bounded | `0.0984 m` (`0.318 m`) | **`0.1284 m`** (`0.522 m`) | **`5.88×`** | `~5.2 kFLOP` | `2.8×` (`~2.2 µs`) |
| **Student-$t$ VB-EKF** ($\nu = 3.0$, 3 iters) | 1st (iterated) | **Redescending ($\to 0$)** | `0.0984 m` (`0.312 m`) | **`0.1111 m`** (`0.366 m`) | **`6.80×`** | `~5.2 kFLOP` | `2.8×` (`~2.2 µs`) |
| **Bootstrap SIR-PF** ($N_p = 500$, $t$-like, no jitter) | Exact multimodal | Redescending | `0.1735 m` (`0.593 m`) | `0.9645 m` (`9.493 m`) | Sample impoverishment! | `~180 kFLOP` | `~95×` (`~75 µs`) |
| **Regularized Mixture SIR-PF** ($N_p = 2{,}000$ + jitter) | Exact multimodal | Exact LOS/NLOS mix | `0.1610 m` (`0.500 m`) | **`0.2796 m`** (`3.193 m`) | `2.70×` | `~750 kFLOP` | `~390×` (`~310 µs`) |

*Table 2.2: Exact deterministic 200-trial Monte Carlo benchmark in SeeFi's canonical 6 × 5 m room (4 FTM anchors + 1 UCA MUSIC array, 10 Hz). Two decisive engineering conclusions follow: (1) upgrading from EKF to UKF fixes **curvature nonlinearity** (as in the Polar Banana example), NOT **heavy-tailed NLOS multipath**; (2) the 3-iteration **Student-$t$ VB-EKF** ($\nu = 3$) and **Asymmetric Huber-NLOS EKF** crush $15\%$ NLOS error by **$5.9\times\text{--}6.8\times$** while remaining **$100\times$ faster** and $2.5\times$ sharper than a 2,000-particle SIR filter!*

---

## 3. Multi-Target Data Association, Track Management & Crossing Ambiguity

Single-target filtering assumes every sensor observation belongs unambiguously to the sole target in the room. Real indoor RF environments violate this immediately: two people walk in adjacent rooms behind a drywall partition in Mode 3 RTI; multiple laptops, phones, and IoT sensors emit asynchronously in Mode 4 FTM/MUSIC; and multipath ghost peaks or thermal speckle spikes produce spurious false alarms (clutter density $\lambda_c$ false measurements per unit spatial volume per frame). Multi-target tracking therefore decouples into four rigorous stages: **gating**, **assignment/association**, **track lifecycle management**, and **honest swap-ambiguity reporting**.

### 3.1 Mahalanobis Innovation Gating & Validation Ellipsoid Volumes

For track $t$ with predicted measurement $\hat{\mathbf{z}}_{k|k-1}^t$ and innovation covariance $\mathbf{S}_k^t = \mathbf{H}_k^t \mathbf{P}_{k|k-1}^t (\mathbf{H}_k^t)^T + \mathbf{R}_k$ and candidate observation $\mathbf{z}_k^j \in \mathbb{R}^{n_z}$, define the innovation $\boldsymbol{\nu}_{tj} = \mathbf{z}_k^j \ominus \hat{\mathbf{z}}_{k|k-1}^t$ and the **squared Mahalanobis distance**:

$$
d_M^2(t, j) \equiv \boldsymbol{\nu}_{tj}^T (\mathbf{S}_k^t)^{-1} \boldsymbol{\nu}_{tj}.
$$

Under the correct-association Gaussian hypothesis $\mathcal{H}_{tj}$, $\boldsymbol{\nu}_{tj} \sim \mathcal{N}(\mathbf{0}, \mathbf{S}_k^t)$, so $d_M^2(t, j) \sim \chi^2_{n_z}$. Candidate observation $j$ passes the **validation gate** of track $t$ if and only if $d_M^2(t, j) \le \gamma_G$, where $\gamma_G = F_{\chi^2_{n_z}}^{-1}(P_G)$ achieves target in-gate retention probability $P_G$. The exact $n_z$-dimensional hyper-ellipsoidal gate volume is

$$
V_G(t) = c_{n_z}\,\gamma_G^{n_z / 2}\,\sqrt{\det \mathbf{S}_k^t}, \qquad
c_{n_z} = \frac{\pi^{n_z / 2}}{\Gamma(n_z / 2 + 1)} \in \left\{2,\; \pi,\; \frac{4\pi}{3},\; \frac{\pi^2}{2}\right\} \quad (n_z = 1, 2, 3, 4).
$$

| Measurement Dim. $n_z$ | SeeFi Modality Example | Unit Ball $c_{n_z}$ | $\gamma_G$ ($P_G = 0.90$) | $\gamma_G$ ($P_G = 0.95$) | $\gamma_G$ ($P_G = 0.99$) | $\gamma_G$ ($P_G = 0.999$) |
|---:|---|---:|---:|---:|---:|---:|
| **$1$** | Single FTM range, UCA AoA, or RSSI stop | `2.0000` | `2.7055` | `3.8415` | `6.6349` | `10.8276` |
| **$2$** | Mode 3 RTI 2D hotspot $(x, y)$ or Mode 7 $(r_b, f_D)$ | `3.1416` ($\pi$) | `4.6052` | `5.9915` | **`9.2103`** | `13.8155` |
| **$3$** | Mode 4 3D FTM fix $(x, y, z)$ | `4.1888` ($4\pi/3$) | `6.2514` | `7.8147` | **`11.3449`** | `16.2662` |
| **$4$** | Joint 3D position + MUSIC azimuth $(x, y, z, \theta)$ | `4.9348` ($\pi^2/2$) | `7.7794` | `9.4877` | **`13.2767`** | `18.4668` |

*Table 3.1: Exact $\chi^2_{n_z}$ Mahalanobis gating thresholds $\gamma_G$ and hyper-ellipsoid volume coefficients $c_{n_z}$. SeeFi's default tracker gate uses $P_G = 0.99$ ($\gamma_G = 9.2103$ in 2D, $11.3449$ in 3D), rejecting gross clutter before assignment while allowing Huber/Student-$t$ weighting to absorb moderate $2\sigma\text{--}3\sigma$ NLOS multipath tails inside the gate.*

### 3.2 Global Nearest Neighbor (GNN) & Exact $O(N^3)$ Hungarian / Jonker–Volgenant Assignment

Suppose $N_T$ active tracks compete for $N_M$ validated measurements at time $t_k$. Under Poisson spatial clutter of density $\lambda_c$ and target detection probability $P_D$, maximizing the joint assignment likelihood $\prod_{(t,j) \in \mathcal{A}} \frac{P_D\,\mathcal{N}(\boldsymbol{\nu}_{tj}; \mathbf{0}, \mathbf{S}_k^t)}{\lambda_c} \prod_{t \notin \mathcal{A}} (1 - P_D)$ is algebraically equivalent to **minimizing the linear sum assignment cost** (Bar-Shalom & Li, 1995; Blackman, 2004):

$$
\min_{\mathbf{X} \in \{0,1\}^{N_T \times (N_M + N_T)}} \sum_{t=1}^{N_T} \sum_{j=1}^{N_M + N_T} c_{tj}\,X_{tj}, \qquad
\sum_{j} X_{tj} = 1\ \forall t, \quad \sum_{t} X_{tj} \le 1\ \forall j \le N_M,
$$

where the exact negative log-likelihood ratio cost for gated pair $(t, j)$ ($d_M^2(t, j) \le \gamma_G$) is

$$
c_{tj} = \frac{1}{2} d_M^2(t, j) + \frac{1}{2}\ln\det(2\pi \mathbf{S}_k^t) - \ln\!\left(\frac{P_D}{\lambda_c(1 - P_D)}\right),
$$

ungated pairs ($d_M^2 > \gamma_G$) receive forbidden cost $+\infty$ (implemented as a large finite sentinel $C_{\max}$), and each track $t$ has a dedicated **missed-detection dummy column** $j = N_M + t$ with exact cost $c_{t, N_M+t} = 0$ (so a track prefers a miss over an unlikely clutter point whenever $c_{tj} > 0$, i.e., whenever $\frac{1}{2}d_M^2 + \frac{1}{2}\ln\det(2\pi\mathbf{S}_k^t) > \ln\frac{P_D}{\lambda_c(1-P_D)}$!).

**Why Greedy Nearest Neighbor Fails (Exact $2 \times 2$ Counterexample):** Consider two tracks $T_1, T_2$ and two measurements $Z_1, Z_2$ with Mahalanobis costs $c_{11} = 1.0$, $c_{12} = 1.4$, $c_{21} = 1.2$, $c_{22} = 8.5$ (all inside $\gamma_G = 9.21$). Greedy Nearest Neighbor grabs the globally smallest entry $(T_1 \to Z_1,\ \text{cost } 1.0)$, trapping $T_2$ with $(T_2 \to Z_2,\ \text{cost } 8.5)$ for total cost **`9.5`**. Global Nearest Neighbor (GNN) selects $(T_1 \to Z_2,\ T_2 \to Z_1)$ for total cost **`2.6`**—a $e^{(9.5-2.6)} \approx \mathbf{992\times}$ higher joint likelihood!

**Exact Pure-Rust Solver ($O(N^3)$ Kuhn–Munkres / Jonker–Volgenant Shortest Augmenting Path):** On a padded square $N \times N$ cost matrix ($N = \max(N_T, N_M)$, or $N_T + N_M$ with dummy miss columns), the primal–dual **Jonker–Volgenant / Kuhn–Munkres algorithm** (Kuhn, 1955; Jonker & Volgenant, 1987) maintains dual potentials $(u_i, v_j)$ satisfying $u_i + v_j \le c_{ij}$ and iteratively augments row-by-row via $O(N^2)$ Dijkstra shortest-path labeling on reduced costs $c_{ij} - u_i - v_j \ge 0$, guaranteeing the **exact global optimum** in $O(N^3)$ worst-case time and $O(N)$ auxiliary arrays. For indoor RF rooms ($N \le 32$ tracks/hotspots), $N^3 \le 32{,}768$ operations finishes in **`< 4 µs`** in zero-dependency safe Rust—making greedy NN completely obsolete!

### 3.3 Joint Probabilistic Data Association (JPDA) & Spread-of-Innovations Uncertainty

Even optimal GNN makes a **hard binary decision** (`0` or `1`) at every frame: when two targets pass closely and a single ambiguous measurement sits halfway between them, GNN assigns it with $100\%$ certainty to one track and drops the other, shrinking the winning track's covariance as if zero ambiguity existed. **Joint Probabilistic Data Association (JPDA)** (Fortmann, Bar-Shalom, & Scheffe, 1983) resolves this via soft Bayesian marginalization over all **feasible joint association events** $\Theta$ within each connected cluster of overlapping validation gates!

A joint event $\Theta$ assigns each target $t \in \{1, \dots, N_c\}$ to at most one measurement $j_t \in \{0, 1, \dots, m_c\}$ ($j_t = 0$ denoting missed detection) such that no measurement $j \ge 1$ is assigned to more than one target. Under non-parametric diffuse clutter (or parametric Poisson clutter $\lambda_c$), the exact posterior probability of joint event $\Theta$ is

$$
P(\Theta \mid \mathbf{Z}^k) = \frac{1}{C_{\text{norm}}}\;\lambda_c^{\phi(\Theta)} \prod_{t:\, \delta_t(\Theta) = 1} P_D\,\mathcal{N}\!\bigl(\boldsymbol{\nu}_{t, j_t(\Theta)};\ \mathbf{0},\ \mathbf{S}_k^t\bigr) \prod_{t:\, \delta_t(\Theta) = 0} (1 - P_D),
$$

where $\phi(\Theta) = m_c - \sum_t \delta_t(\Theta)$ counts the number of false alarms in event $\Theta$. Summing over all feasible joint events yields the exact **marginal association probabilities** $\beta_{tj} = \sum_{\Theta:\, j_t(\Theta) = j} P(\Theta \mid \mathbf{Z}^k)$ ($\sum_{j=0}^{m_c} \beta_{tj} = 1$, with $\beta_{t0}$ being target $t$'s marginal miss probability). Target $t$'s exact minimum-MMSE Gaussian-moment-matched posterior update is then:

$$
\bar{\boldsymbol{\nu}}_t = \sum_{j=1}^{m_c} \beta_{tj}\,\boldsymbol{\nu}_{tj}, \qquad
\hat{\mathbf{x}}_{k|k}^t = \hat{\mathbf{x}}_{k|k-1}^t + \mathbf{K}_k^t\,\bar{\boldsymbol{\nu}}_t,
$$

$$
\mathbf{P}_{k|k}^t = \beta_{t0}\,\mathbf{P}_{k|k-1}^t + (1 - \beta_{t0})\,\mathbf{P}_{k|k}^{t,\text{Joseph}} + \underbrace{\mathbf{K}_k^t \left(\sum_{j=1}^{m_c} \beta_{tj}\,\boldsymbol{\nu}_{tj}\boldsymbol{\nu}_{tj}^T - \bar{\boldsymbol{\nu}}_t \bar{\boldsymbol{\nu}}_t^T\right) (\mathbf{K}_k^t)^T}_{\text{Spread-of-Innovations PSD Covariance Inflation } \tilde{\mathbf{P}}_k^t \succeq \mathbf{0}}.
$$

Look at the physical beauty of the three terms in $\mathbf{P}_{k|k}^t$:
1. $\beta_{t0}\mathbf{P}_{k|k-1}^t$ preserves prior uncertainty proportional to the probability the target was missed;
2. $(1 - \beta_{t0})\mathbf{P}_{k|k}^{t,\text{Joseph}}$ credits measurement precision proportional to detection probability;
3. $\tilde{\mathbf{P}}_k^t \succeq \mathbf{0}$ (strictly positive-semidefinite by Jensen's inequality!) **automatically inflates the rendered 95% confidence ellipsoid** whenever two conflicting measurements compete inside the gate—directly honoring SeeFi's scientific visualization contract!

**Honest Limitation — JPDA Track Coalescence (Fitzgerald, 1985):** Because JPDA takes a *convex average* of competing measurements, two closely spaced parallel targets sharing overlapping gates experience a mutual attractive bias that pulls both state estimates toward their midpoint (**track coalescence**), which persists until they separate by $> 3\sigma$. Exact enumeration of joint hypotheses also scales combinatorially ($O(N_c!)$) in dense clusters, so practical pure-Rust JPDA partitions tracks into connected gate-overlap components and runs exact JPDA for cluster size $N_c \le 6$ while falling back to Murty $k$-best GNN or exact Hungarian GNN for larger clusters.

### 3.4 Track Initiation, Confirmation ($M/N$ Logic & SPRT Score), Coasting, and Deletion

Every unassociated measurement spawns a **`Tentative`** candidate track (initialized with position $\mathbf{z}_0$, zero velocity, and broad velocity prior $\sigma_{v,0} = 1.5\text{ m/s}$, or two-point velocity differencing on its second hit!). Promoting a tentative track to **`Confirmed`** (visible to downstream users/renderers) and deleting dead tracks follows two complementary mathematical criteria (Blackman, 2004):

1. **$M$-of-$N$ Logic:** Confirm a tentative track if it accumulates at least $M$ gated detections within $N$ consecutive frames after birth. Assuming independent per-frame true detection probability $P_D$ and per-gate clutter hit probability $P_{\text{FA},G} = 1 - e^{-\lambda_c V_G}$, the exact binomial confirmation probabilities are
   $$
   P_{\text{TC}}(M, N) = \sum_{k=M}^{N} \binom{N}{k} P_D^k (1 - P_D)^{N-k}, \qquad
   P_{\text{FC}}(M, N) = \sum_{k=M}^{N} \binom{N}{k} P_{\text{FA},G}^k (1 - P_{\text{FA},G})^{N-k}.
   $$
2. **Wald Sequential Probability Ratio Test (SPRT) Track Score:** Maintain a continuous log-likelihood ratio $L_k^t$ updated at every frame:
   $$
   L_k^t = L_{k-1}^t + \begin{cases} \ln\!\left(\dfrac{P_D}{\lambda_c}\right) - \dfrac{1}{2}\ln\det(2\pi\mathbf{S}_k^t) - \dfrac{1}{2}d_M^2(t, j), & \text{associated with } j, \\[8pt] \ln(1 - P_D), & \text{missed detection,} \end{cases}
   $$
   confirming when $L_k^t \ge \ln\frac{1 - \beta_{\text{miss}}}{\alpha_{\text{FA}}}$ and deleting when $L_k^t - \max_{\tau \le k} L_\tau^t \le \ln\frac{\beta_{\text{miss}}}{1 - \alpha_{\text{FA}}}$ (a Page CUSUM death test mirroring [Monograph 04](04-statistical-detection-and-evaluation.md)!), supplemented by a hard coasting ceiling ($K_{\text{del}}$ consecutive misses or $T_{\text{coast,max}}$ seconds without a detection).

| $M / N$ Rule | $P_{\text{TC}}$ ($P_D = 0.70$) | $P_{\text{TC}}$ ($P_D = 0.85$) | $P_{\text{TC}}$ ($P_D = 0.95$) | $P_{\text{FC}}$ ($P_{\text{FA},G} = 0.01$) | $P_{\text{FC}}$ ($P_{\text{FA},G} = 0.05$) | $P_{\text{FC}}$ ($P_{\text{FA},G} = 0.10$) | Operational Sweet Spot |
|---|---:|---:|---:|---:|---:|---:|---|
| **`2 / 3`** | `0.7840` | `0.9392` | `0.9928` | `2.98e-4` | `7.25e-3` | `2.80e-2` | Fast onset, leaky in heavy multipath clutter |
| **`3 / 4`** | `0.6517` | `0.8905` | `0.9860` | `3.97e-6` | `4.81e-4` | `3.70e-3` | Low false tracks, drops weak through-wall hits |
| **`3 / 5`** *(SeeFi default)* | **`0.8369`** | **`0.9734`** | **`0.9988`** | **`9.85e-6`** | **`1.16e-3`** | **`8.56e-3`** | **Optimal balance: 97.3% confirmation @ 0.85 $P_D$, $< 10^{-5}$ FA @ 1% clutter** |
| **`4 / 5`** | `0.5282` | `0.8352` | `0.9774` | `4.96e-8` | `3.00e-5` | `4.60e-4` | High-clutter environments with strong $P_D \ge 0.90$ |
| **`4 / 6`** | `0.7443` | `0.9527` | `0.9978` | `1.48e-7` | `8.64e-5` | `1.27e-3` | High-security low-clutter confirmation (600 ms @ 10 Hz) |

*Table 3.2: Exact binomial true-track confirmation ($P_{\text{TC}}$) and false-track confirmation ($P_{\text{FC}}$) probabilities for canonical $M/N$ rules. At SeeFi's default `3/5` (`300–500 ms` confirmation latency at `10 Hz`), a real behind-wall target with $P_D = 0.85$ confirms with $97.34\%$ probability while $1\%$ gate clutter produces less than $1$ false track per $100{,}000$ tentative births!*

```mermaid
stateDiagram-v2
    [*] --> Tentative: "Unassociated Measurement"
    Tentative --> Confirmed: "M-of-N Hits (3/5) or SPRT >= T_high"
    Tentative --> Deleted: "N Frames Elapsed Without M Hits"
    Confirmed --> Confirmed: "Gated Hit (GNN / JPDA Update)"
    Confirmed --> Coasting: "Missed Detection (Predict Only)"
    Coasting --> Confirmed: "Re-Acquired Inside Expanded Gate"
    Coasting --> Deleted: "Misses >= K_del or Coast > T_max"
    Deleted --> [*]
```

### 3.5 Honest Physical Failure Mode: Behind-Wall Track Swap & Fresnel Blob Coalescence

Consider two unlabelled people walking behind SeeFi's interior drywall partition ($y > 0.15\text{ m}$) tracked solely by **Mode 3 RTI** (`RtiSolver::build_default`, $N = 12$ nodes, $M = 66$ links, First-Fresnel-Zone width $b_1 \approx 0.35\text{--}0.45\text{ m}$). As the two scatterers cross paths at relative angle $\psi$ and relative speed $v_{\text{rel}} = \|\mathbf{v}_1 - \mathbf{v}_2\|_2$:

**Proposition 3.1 (Behind-Wall Crossing Track-Swap Ambiguity Criterion).**
*Let two passive scatterers with RTI spatial PSF half-width $b_{\text{PSF}} \approx \max(b_1, \delta_c/2)$ approach within minimum separation $d_{\min} < 2 b_{\text{PSF}}$. Because the Tikhonov-MAP tomographic field $\hat{\mathbf{x}}_{\text{img}}$ is a linear superposition of two smooth Gaussian-like shadowing blobs of width $2 b_{\text{PSF}}$, the two local maxima **merge irreversibly into a single unimodal peak** for the overlap duration*

$$
T_{\text{merge}} \approx \frac{2\sqrt{4 b_{\text{PSF}}^2 - d_{\min}^2}}{v_{\text{rel}}} \qquad (d_{\min} < 2 b_{\text{PSF}}).
$$

*During $T_{\text{merge}}$, the sensor reports only **one** merged centroid measurement instead of two. Consequently:*
1. *If both tracks maintain constant velocity across the crossing ($\Delta \mathbf{v} = \mathbf{v}_1 - \mathbf{v}_2$ large), predicted separation upon exit is $\|\hat{\mathbf{p}}_1(t_{\text{exit}}) - \hat{\mathbf{p}}_2(t_{\text{exit}})\|_2 \approx v_{\text{rel}} T_{\text{merge}} \approx 4 b_{\text{PSF}}$, and the Kalman velocity state carries identity cleanly across the crossing provided the coasting position uncertainty obeys $\sqrt{2\sigma_{p,\text{coast}}^2(T_{\text{merge}})} \ll 2 b_{\text{PSF}}$, i.e., $q\,T_{\text{merge}}^3 / 3 \ll b_{\text{PSF}}^2$.*
2. *Conversely, if the two targets **pause, turn symmetrically, or exchange directions** inside the unresolved Fresnel merge zone ($v_{\text{rel}} T_{\text{merge}} \lesssim 2\sqrt{q T_{\text{merge}}^3/3 + \sigma_z^2}$), **no Bayesian filter (GNN, JPDA, or MHT) can distinguish a "pass-through" from a "bounce-off"**: the posterior probability of a permanent **track ID swap** approaches **$50\%$**!*

**Worked Numbers for SeeFi's Canonical Room:** With $b_{\text{PSF}} \approx 0.45\text{ m}$ behind the drywall partition (`rti.rs`, correlation length $\delta_c = 0.85\text{ m}$), two people crossing head-on at $1.0\text{ m/s}$ each ($v_{\text{rel}} = 2.0\text{ m/s}$, $d_{\min} = 0$) remain merged into one RTI blob for $T_{\text{merge}} \approx 0.90\text{ s}$ (9 frames at `10 Hz`). For straight walking ($q = 0.05\text{ m}^2/\text{s}^3$), coasting diffusion is only $\sqrt{q T_{\text{merge}}^3/3} = 0.11\text{ m} \ll 0.45\text{ m}$, so Constant-Velocity kinematic momentum resolves the crossing cleanly! If instead they slow down and turn sharply ($v_{\text{rel}} = 0.6\text{ m/s}$, $q = 1.0\text{ m}^2/\text{s}^3$), $T_{\text{merge}} \approx 3.0\text{ s}$ and coasting uncertainty explodes to $\sqrt{q T_{\text{merge}}^3/3} = \mathbf{3.00\text{ m}} \gg 0.45\text{ m}$—identity is **physically unrecoverable** from passive RTI alone!

**How Multi-Modal Fusion Helps—and What Remains Impossible:** Adding **Mode 7 Passive Bistatic Doppler** splits two crossing targets along the orthogonal **Doppler velocity axis** ($f_{D,1} \neq f_{D,2}$) even at the exact instant their spatial positions coincide! Similarly, **Mode 4 active emitters** carry distinct RF channels/ephemeral hashed IDs (`AP-XXXX`). For purely passive unlabeled bodies, however, SeeFi's `tracker.rs` must compute and display an explicit **`track_swap_risk` $\in [0, 1]$** metric derived from the Bhattacharyya / Mahalanobis overlap between every confirmed pair's predicted $3\sigma$ gates—communicating identity ambiguity honestly rather than silently flipping colored track labels behind a wall!

---

## 4. Posterior Cramér–Rao Lower Bound (PCRLB) & Temporal Filtering Gain

Single-frame snapshot localization bounds—such as the $3 \times 3$ FTM Fisher covariance in [`localize.rs`](../../crates/seefi-core/src/localize.rs) and the $2 \times 2$ walk-around RSSI Cramér–Rao ellipse in [`wifi_scan.rs`](../../crates/seefi-core/src/wifi_scan.rs) ([Monograph 12](12-array-signal-processing-music-esprit-and-ftm.md), §4–§5)—measure only the information present in one frozen instant. When a physical target moves continuously under stochastic dynamics $\mathbf{x}_{k+1} = f_k(\mathbf{x}_k) + \mathbf{w}_k$, the fundamental lower bound on mean-squared tracking error for *any* causal Bayesian estimator $\hat{\mathbf{x}}_k(\mathbf{z}_{1:k})$ is governed by the **Posterior Cramér–Rao Lower Bound (PCRLB)**, established in exact recursive form by Tichavský, Muravchik, and Nehorai (1998).

### 4.1 Exact Riccati Information Recursion & Covariance-Form Equivalence

Let $\mathbf{X}_k = [\mathbf{x}_0^T, \dots, \mathbf{x}_k^T]^T$ and $\mathbf{Z}_k = [\mathbf{z}_1^T, \dots, \mathbf{z}_k^T]^T$ have joint density $p(\mathbf{X}_k, \mathbf{Z}_k)$ satisfying standard Van Trees regularity conditions. Defining the marginal posterior Fisher Information Matrix $\mathbf{J}_k \in \mathbb{R}^{n_x \times n_x}$ as the inverse of the lower-right $n_x \times n_x$ block of the full trajectory information matrix $\mathbf{I}(\mathbf{X}_k)^{-1}$, the Bayesian Cramér–Rao inequality guarantees

$$
\mathbb{E}_{\mathbf{X}_k, \mathbf{Z}_k}\!\Bigl[\bigl(\hat{\mathbf{x}}_k(\mathbf{Z}_k) - \mathbf{x}_k\bigr)\bigl(\hat{\mathbf{x}}_k(\mathbf{Z}_k) - \mathbf{x}_k\bigr)^T\Bigr] \succeq \mathbf{J}_k^{-1} \equiv \mathbf{P}_k^{\text{PCRLB}}.
$$

**Theorem 4.1 (Tichavský–Muravchik–Nehorai Exact PCRLB Recursion & DARE Equivalence; Tichavský et al., 1998).**
*For the discrete Markov state-space system $\mathbf{x}_{k+1} = f_k(\mathbf{x}_k) + \mathbf{w}_k$ ($\mathbf{w}_k \sim \mathcal{N}(\mathbf{0}, \mathbf{Q}_k)$ with $\mathbf{Q}_k \succ \mathbf{0}$) observed through $\mathbf{z}_{k+1} = h_{k+1}(\mathbf{x}_{k+1}) + \mathbf{v}_{k+1}$ ($\mathbf{v}_{k+1} \sim \mathcal{N}(\mathbf{0}, \mathbf{R}_{k+1})$ independent across steps), the sequence of posterior information matrices $\{\mathbf{J}_k\}_{k \ge 0}$ obeys the exact recursion:*

$$
\mathbf{J}_{k+1} = \mathbf{D}_k^{22} - \mathbf{D}_k^{21}\bigl(\mathbf{J}_k + \mathbf{D}_k^{11}\bigr)^{-1}\mathbf{D}_k^{12},
$$

*where the score-Hessian blocks are*

$$
\mathbf{D}_k^{11} = \mathbb{E}\!\left[\mathbf{F}_k^T \mathbf{Q}_k^{-1} \mathbf{F}_k\right], \qquad
\mathbf{D}_k^{12} = -\mathbb{E}\!\left[\mathbf{F}_k^T\right]\mathbf{Q}_k^{-1} = \bigl(\mathbf{D}_k^{21}\bigr)^T, \qquad
\mathbf{D}_k^{22} = \mathbf{Q}_k^{-1} + \mathbf{J}_{Z,k+1},
$$

*with $\mathbf{F}_k = \frac{\partial f_k}{\partial \mathbf{x}_k}$ and expected single-frame measurement Fisher information*

$$
\mathbf{J}_{Z,k+1} = \mathbb{E}_{\mathbf{x}_{k+1}}\!\Bigl[\mathbf{H}_{k+1}(\mathbf{x}_{k+1})^T\,\mathbf{R}_{k+1}^{-1}\,\mathbf{H}_{k+1}(\mathbf{x}_{k+1})\Bigr].
$$

*Furthermore, when target kinematics are linear ($\mathbf{F}_k$ deterministic, as in SeeFi's exact CWNA and Singer models), applying the Woodbury Matrix Inversion Lemma collapses the recursion identically to the **information-form Riccati equation**:*

$$
\mathbf{J}_{k+1} = \bigl(\mathbf{Q}_k + \mathbf{F}_k \mathbf{J}_k^{-1} \mathbf{F}_k^T\bigr)^{-1} + \mathbf{J}_{Z,k+1}.
$$

**Proof.** Expand the joint trajectory log-density $\ln p(\mathbf{X}_{k+1}, \mathbf{Z}_{k+1}) = \ln p(\mathbf{X}_k, \mathbf{Z}_k) + \ln p(\mathbf{x}_{k+1} | \mathbf{x}_k) + \ln p(\mathbf{z}_{k+1} | \mathbf{x}_{k+1})$. Partitioning the full $(k+2)n_x \times (k+2)n_x$ Fisher matrix into blocks $(\mathbf{X}_{k-1}, \mathbf{x}_k, \mathbf{x}_{k+1})$ and taking two consecutive Schur complements eliminates $\mathbf{X}_{k-1}$ into $\mathbf{J}_k$ first and $\mathbf{x}_k$ second, yielding $\mathbf{J}_{k+1} = \mathbf{D}_k^{22} - \mathbf{D}_k^{21}(\mathbf{J}_k + \mathbf{D}_k^{11})^{-1}\mathbf{D}_k^{12}$. For additive Gaussian process noise, $-\nabla_{\mathbf{x}_k, \mathbf{x}_k}^2 \ln p(\mathbf{x}_{k+1}|\mathbf{x}_k) = \mathbf{F}_k^T\mathbf{Q}_k^{-1}\mathbf{F}_k$ (plus a zero-mean residual Hessian term whose expectation vanishes identically!), $-\nabla_{\mathbf{x}_k, \mathbf{x}_{k+1}}^2 \ln p = -\mathbf{F}_k^T\mathbf{Q}_k^{-1}$, and $-\nabla_{\mathbf{x}_{k+1},\mathbf{x}_{k+1}}^2 \ln p = \mathbf{Q}_k^{-1}$.

When $\mathbf{F}_k$ is deterministic, substituting $\mathbf{D}_k^{11}, \mathbf{D}_k^{12}, \mathbf{D}_k^{22}$ gives

$$
\mathbf{J}_{k+1} - \mathbf{J}_{Z,k+1} = \mathbf{Q}_k^{-1} - \mathbf{Q}_k^{-1}\mathbf{F}_k\bigl(\mathbf{J}_k + \mathbf{F}_k^T \mathbf{Q}_k^{-1} \mathbf{F}_k\bigr)^{-1}\mathbf{F}_k^T\mathbf{Q}_k^{-1}.
$$

Recall the Woodbury identity $(\mathbf{A} + \mathbf{U}\mathbf{C}\mathbf{V})^{-1} = \mathbf{A}^{-1} - \mathbf{A}^{-1}\mathbf{U}(\mathbf{C}^{-1} + \mathbf{V}\mathbf{A}^{-1}\mathbf{U})^{-1}\mathbf{V}\mathbf{A}^{-1}$ with $\mathbf{A} = \mathbf{Q}_k$, $\mathbf{U} = \mathbf{F}_k$, $\mathbf{V} = \mathbf{F}_k^T$, and $\mathbf{C} = \mathbf{J}_k^{-1}$. The right-hand side matches $(\mathbf{Q}_k + \mathbf{F}_k\mathbf{J}_k^{-1}\mathbf{F}_k^T)^{-1}$ term for term! Notice also why Proposition 1.1 mattered: CWNA guarantees $\mathbf{Q}_k \succ \mathbf{0}$, so $\mathbf{Q}_k^{-1}$ exists rigorously, and the Woodbury form remains well-defined even if $\mathbf{Q}_k$ is semidefinite as long as $\mathbf{Q}_k + \mathbf{F}_k\mathbf{J}_k^{-1}\mathbf{F}_k^T \succ \mathbf{0}$. $\qquad \square$

In the stationary regime ($\mathbf{F}_k \equiv \mathbf{F}, \mathbf{Q}_k \equiv \mathbf{Q}, \mathbf{J}_{Z,k} \equiv \mathbf{J}_Z$), the limiting covariance $\mathbf{P}_\infty = \mathbf{J}_\infty^{-1}$ satisfies the **Discrete-Time Algebraic Riccati Equation (DARE)**—meaning that for linear-Gaussian sensors (Mode 3 RTI), the Kalman filter *attains* the PCRLB with equality, while for nonlinear sensors (Mode 4 FTM/MUSIC, Mode 7 Doppler), comparing empirical EKF/UKF Monte Carlo RMSE against $\sqrt{\operatorname{tr}(\mathbf{P}_\infty)}$ provides an exact absolute efficiency benchmark!

### 4.2 Closed-Form Dimensionless Tracking Index $\Lambda$ & The $\Lambda^{-1/4}$ Temporal Gain Law

How much does temporal Kalman tracking actually beat a single-frame RF snapshot? A remarkable exact scaling law governs every Constant-Velocity position tracker (Kalata, 1984; Bar-Shalom et al., 2001).

**Proposition 4.1 (Continuous-Time Steady-State PCRLB & Exact $\Lambda^{-1/4}$ Filtering Gain Law).**
*Consider a 1D CWNA kinematic process ($dp = v\,dt$, $dv = \sqrt{q}\,dW$) observed at uniform interval $\Delta t$ with per-frame position standard deviation $\sigma_z$. Define the dimensionless **CWNA tracking (maneuverability) index**:*

$$
\Lambda \equiv \frac{\sqrt{q\,\Delta t^3}}{\sigma_z}.
$$

*In the smooth-tracking regime ($\Lambda \ll 1$, where effective measurement noise spectral density is $r_c = \sigma_z^2 \Delta t$), the continuous-time Kalman–Bucy Algebraic Riccati Equation admits the exact closed-form steady-state position and velocity PCRLB standard deviations:*

$$
\sigma_{p,\infty}^{\text{cont}} = 2^{1/4}\,q^{1/8}\,(\sigma_z^2 \Delta t)^{3/8} = 2^{1/4}\,\sigma_z\,\Lambda^{1/4}, \qquad
\sigma_{v,\infty}^{\text{cont}} = 2^{1/4}\,q^{3/8}\,(\sigma_z^2 \Delta t)^{1/8},
$$

*implying an asymptotic **temporal filtering accuracy gain** over single-frame snapshots of*

$$
G_{\text{KF}} \equiv \frac{\sigma_z}{\sigma_{p,\infty}} \approx 2^{-1/4}\,\Lambda^{-1/4} \approx 0.8409\,\Lambda^{-1/4} \qquad (\Lambda \ll 1).
$$

**Proof.** The continuous-time CARE $\mathbf{A}\mathbf{P} + \mathbf{P}\mathbf{A}^T + \mathbf{Q}_c - \mathbf{P}\mathbf{H}^T r_c^{-1} \mathbf{H}\mathbf{P} = \mathbf{0}$ with $\mathbf{A} = \begin{bmatrix}0 & 1 \\ 0 & 0\end{bmatrix}$, $\mathbf{Q}_c = \begin{bmatrix}0 & 0 \\ 0 & q\end{bmatrix}$, $\mathbf{H} = [1, 0]$, and $\mathbf{P} = \begin{bmatrix}p_{11} & p_{12} \\ p_{12} & p_{22}\end{bmatrix}$ yields three scalar equations:
1. $(1,1)$ entry: $2 p_{12} - p_{11}^2 / r_c = 0 \implies p_{12} = p_{11}^2 / (2 r_c)$.
2. $(2,2)$ entry: $q - p_{12}^2 / r_c = 0 \implies p_{12} = \sqrt{q r_c}$ (selecting the unique SPD root $p_{12} > 0$).
3. $(1,2)$ entry: $p_{22} - p_{11} p_{12} / r_c = 0 \implies p_{22} = p_{11}\sqrt{q/r_c}$.

Equating (1) and (2) gives $p_{11}^2 = 2 q^{1/2} r_c^{3/2} \implies \sigma_{p,\infty}^{\text{cont}} = \sqrt{p_{11}} = 2^{1/4} q^{1/8} r_c^{3/8} = 2^{1/4} \sigma_z \Lambda^{1/4}$. Substituting into (3) gives $p_{22} = 2^{1/2} q^{3/4} r_c^{1/4} \implies \sigma_{v,\infty}^{\text{cont}} = 2^{1/4} q^{3/8} r_c^{1/8}$. $\qquad \square$

**Physical Meaning of the Fractional Exponents:** Why does doubling the RF frame rate ($f_s \to 2 f_s$, halving $\Delta t$) improve moving-target position RMSE by **$2^{3/8} = 1.297\times$** instead of static averaging's $\sqrt{2} = 1.414\times$? Because a moving target only remains predictable across a finite correlation horizon $T_{\text{eff}} \propto (\sigma_z^2 \Delta t / q)^{1/4}$: you cannot average infinitely many frames without lagging behind turns! Table 4.1 compares the exact discrete-time DARE post-update ratio $\sigma_{p,\infty}/\sigma_z$ against the continuous asymptote $2^{1/4}\Lambda^{1/4}$ across two decades of $\Lambda$:

| Tracking Index $\Lambda = \sqrt{q\Delta t^3}/\sigma_z$ | Exact Discrete DARE $\sigma_{p,\infty} / \sigma_z$ | Continuous CARE $2^{1/4}\Lambda^{1/4}$ | Exact Temporal Gain $G_{\text{KF}} = \sigma_z / \sigma_{p,\infty}$ | Dimensionless Velocity $\sigma_{v,\infty}\Delta t / \sigma_z$ | Physical Regime |
|---:|---:|---:|---:|---:|---|
| `0.01` | `0.3631` | `0.3761` | **`2.75×`** | `0.0370` | Smooth rail / high-rate `20 Hz` walking |
| `0.02` | `0.4258` | `0.4472` | **`2.35×`** | `0.0617` | Normal `10–20 Hz` RTI / FTM walking |
| `0.05` | `0.5207` | `0.5623` | **`1.92×`** | `0.1209` | Moderate indoor walking (`10 Hz`) |
| `0.10` | `0.6005` | `0.6687` | **`1.67×`** | `0.2002` | Brisk turning at `10 Hz` |
| `0.20` | `0.6846` | `0.7953` | **`1.46×`** | `0.3296` | Fast turns or slow `5 Hz` polling |
| `0.50` | `0.7950` | `1.0000` | **`1.26×`** | `0.6293` | Heavy maneuvering; snapshot dominates |
| `1.00` | `0.8699` | `1.1892` | **`1.15×`** | `1.0170` | Extreme acceleration / sparse updates |
| `2.00` | `0.9296` | `1.4142` | **`1.08×`** | `1.6398` | Virtually memoryless (approaches snapshot) |

*Table 4.1: Exact discrete-time 1D CWNA DARE steady-state PCRLB vs. continuous-time asymptote $2^{1/4}\Lambda^{1/4}$. Note why the discrete post-update ratio $\sigma_{p,\infty}/\sigma_z$ is always strictly below $1.0$ (and slightly below the continuous time-averaged CARE bound): immediately after assimilating measurement $z_k$, the discrete posterior sits at the trough of the inter-sample prediction–update sawtooth!*

### 4.3 Intermittent Detections & Clutter Degradation ($P_D < 1$)

In real RF deployments—ESP32 TDMA packet drops in Mode 3 RTI, skipped 802.11mc FTM bursts, or passive clutter fading—detections succeed with probability $P_D < 1$ amid spatial clutter density $\lambda_c$. Under intermittent observations (Sinopoli et al., 2004; Hernandez, Farina, & Ristic, 2006), the expected measurement information scales by a scalar **Information Reduction Factor (IRF)** $q_I(P_D, \lambda_c, \mathbf{S}) \in [0, P_D]$:

**Theorem 4.2 (PCRLB under Missed Detections & Clutter).**
*In the presence of detection probability $P_D \in (0, 1]$ and Poisson clutter $\lambda_c \ge 0$, the enumeration-averaged information recursion is upper-bounded in the Loewner order (yielding an optimistic lower bound on covariance) by replacing $\mathbf{J}_{Z,k+1}$ in Theorem 4.1 with $q_I\,\mathbf{J}_{Z,k+1}$, where $q_I = P_D$ in clutter-free missed-detection channels ($\lambda_c = 0$) and $q_I < P_D$ decreases monotonically with clutter density $\lambda_c \sqrt{\det(2\pi\mathbf{S})}$. Because the CWNA transition matrix $\mathbf{F}_{\text{CV}}$ has all eigenvalues on the unit circle ($\rho(\mathbf{F}_{\text{CV}}) = 1$), the expected Riccati covariance remains bounded for every $P_D > 0$ (critical arrival threshold $P_{D,\text{crit}} = 1 - \rho(\mathbf{F})^{-2} = 0$; Sinopoli et al., 2004), scaling asymptotically as $\sigma_{p,\infty}(P_D) \propto P_D^{-3/8}\sigma_{p,\infty}(1)$.*

*Worked check:* Dropping $30\%$ of RTI frames ($P_D = 0.70$, zero clutter) inflates steady-state position PCRLB by only $0.70^{-3/8} = \mathbf{1.143\times}$ ($+14.3\%$)—explaining why temporal Kalman filtering absorbs occasional wireless packet loss gracefully!

### 4.4 Exact Quantitative PCRLB Tables for SeeFi Modalities

Evaluating Theorem 4.1 numerically in IEEE 754 `f64` directly on SeeFi's exact canonical room geometries (`RtiRoomGeometry::default()` in [`rti.rs`](../../crates/seefi-core/src/rti.rs) and the 5 vertically-staggered `default_anchors` in [`localize.rs`](../../crates/seefi-core/src/localize.rs), with the codebase's exact $1.30\times$ through-wall FTM noise inflation) yields Tables 4.2–4.4.

#### Table 4.2: Single-Frame Snapshot CRLB vs. Steady-State Temporal PCRLB Across SeeFi Modalities

| Modality & Exact SeeFi Configuration | Frame Rate $f_s$ | Process $q$ [$\text{m}^2/\text{s}^3$] | Snapshot Position CRLB (XY / Z) | **Steady-State Pos. PCRLB (XY / Z)** | **Filtering Gain $G_{\text{KF}}$** | Steady-State Velocity PCRLB |
|---|---:|---:|---:|---:|---:|---:|
| **Mode 3 RTI (LOS, 2D)** $\sigma_{2\text{D}} = 0.25\text{ m}$ | `10 Hz` | `0.005` (rail) | `0.2500 m` | **`0.0959 m`** | **`2.61×`** | `0.1099 m/s` |
| **Mode 3 RTI (LOS, 2D)** $\sigma_{2\text{D}} = 0.25\text{ m}$ | `10 Hz` | `0.050` (walk) | `0.2500 m` | **`0.1241 m`** | **`2.01×`** | `0.2568 m/s` |
| **Mode 3 RTI (LOS, 2D)** $\sigma_{2\text{D}} = 0.25\text{ m}$ | `10 Hz` | `0.500` (turn) | `0.2500 m` | **`0.1572 m`** | **`1.59×`** | `0.5932 m/s` |
| **Mode 3 RTI (LOS, 2D)** $\sigma_{2\text{D}} = 0.25\text{ m}$ | `20 Hz` | `0.050` (walk) | `0.2500 m` | **`0.0984 m`** | **`2.54×`** | `0.2388 m/s` |
| **Mode 3 RTI (Behind Wall, 2D)** $\sigma_{2\text{D}} = 0.40\text{ m}$ | `10 Hz` | `0.050` (walk) | `0.4000 m` | **`0.1791 m`** | **`2.23×`** | `0.2909 m/s` |
| **Mode 3 RTI (Behind Wall, 2D)** $\sigma_{2\text{D}} = 0.40\text{ m}$ | `10 Hz` | `0.500` (turn) | `0.4000 m` | **`0.2291 m`** | **`1.75×`** | `0.6755 m/s` |
| **Mode 3 RTI (Behind Wall, 2D)** $\sigma_{2\text{D}} = 0.40\text{ m}$ | `20 Hz` | `0.050` (walk) | `0.4000 m` | **`0.1411 m`** | **`2.83×`** | `0.2698 m/s` |
| **Mode 4 FTM-Only (3D Front)** $\sigma_r = 0.20\text{ m}$ | `5 Hz` | `0.050` (walk) | `0.4982 m` (`0.220 / 0.447`) | **`0.2654 m`** (`0.137 / 0.227`) | **`1.88×`** | `0.3607 m/s` |
| **Mode 4 FTM-Only (3D Front)** $\sigma_r = 0.20\text{ m}$ | `10 Hz` | `0.050` (walk) | `0.4982 m` (`0.220 / 0.447`) | **`0.2117 m`** (`0.111 / 0.180`) | **`2.35×`** | `0.3375 m/s` |
| **Mode 4 FTM + MUSIC ($3.0^\circ$, Front)** | `10 Hz` | `0.050` (walk) | `0.4848 m` (`0.188 / 0.447`) | **`0.2053 m`** (`0.098 / 0.180`) | **`2.36×`** | `0.3308 m/s` |
| **Mode 4 FTM + MUSIC ($1.5^\circ$, Front)** | `10 Hz` | `0.050` (walk) | `0.4743 m` (`0.160 / 0.447`) | **`0.1995 m`** (`0.086 / 0.180`) | **`2.38×`** | `0.3221 m/s` |
| **Mode 4 FTM + MUSIC ($1.5^\circ$, Front)** | `10 Hz` | `0.500` (turn) | `0.4743 m` (`0.160 / 0.447`) | **`0.2560 m`** (`0.107 / 0.232`) | **`1.85×`** | `0.7452 m/s` |
| **Mode 4 FTM-Only (3D Behind Wall)** $\sigma_r = 0.26\text{ m}$ | `10 Hz` | `0.050` (walk) | `0.6549 m` (`0.242 / 0.609`) | **`0.2563 m`** (`0.117 / 0.228`) | **`2.56×`** | `0.3521 m/s` |
| **Mode 4 FTM + MUSIC ($1.5^\circ$, Behind Wall)** | `10 Hz` | `0.050` (walk) | `0.5378 m` (`0.183 / 0.506`) | **`0.2199 m`** (`0.095 / 0.198`) | **`2.45×`** | `0.3320 m/s` |
| **Fusion: Mode 4 + Mode 3 RTI (Front)** | `10 Hz` | `0.500` (turn) | `0.4640 m` | **`0.2465 m`** | `1.88×` | `0.7269 m/s` |
| **Fusion: Mode 4 + Mode 3 + 2× Mode 7 Doppler** ($\sigma_{f_D} = 1\text{ Hz}$) | `10 Hz` | `0.500` (turn) | `0.4640 m` (pos only) | **`0.2006 m`** | **`2.31×`** | **`0.5144 m/s`** (`-31%`!) |

*Table 4.2: Exact double-precision DARE PCRLB evaluation on SeeFi's canonical geometries: Front Room target at `(1.25, -0.85, 0.92) m` (`2.4 GHz LAPTOP` nominal) and Behind-Wall target at `(-1.30, 1.55, 1.85) m` (`5 GHz AP` nominal) using all 5 anchors of `localize::default_anchors`. Notice the multi-modal synergy in the bottom row: fusing two orthogonal $2.437\text{ GHz}$ Passive Bistatic Doppler links ($\sigma_{f_D} = 1.0\text{ Hz}$) directly constrains velocity during brisk turns ($q = 0.50$), slashing 3D velocity RMSE by **$31\%$** (`0.745 → 0.514 m/s`) and simultaneously tightening 3D position PCRLB from `0.256 m` down to **`0.201 m`**!*

#### Table 4.3: Transient PCRLB Convergence & The Two-Frame Velocity Initialization Plateau

Starting from an uninformative diffuse prior ($\mathbf{J}_0 = 10^{-8}\mathbf{I}$, no prior knowledge of where or how fast a newly detected target is moving), how many frames does a tracker need before temporal smoothing actually kicks in? Table 4.3 tracks the exact frame-by-frame PCRLB at $f_s = 10\text{ Hz}$ ($q = 0.05\text{ m}^2/\text{s}^3$):

| Frame $k$ (Elapsed Time) | Mode 3 RTI Pos. 2D [m] | Mode 3 RTI Vel. 2D [m/s] | Mode 4 FTM+MUSIC Pos. 3D [m] (XY / Z) | Mode 4 FTM+MUSIC Vel. 3D [m/s] | Physical Phase |
|---|---:|---:|---:|---:|---|
| **`k = 1`** (`0.1 s`) | `0.2500` | $\infty$ (unobserved) | `0.4743` (`0.160 / 0.447`) | $\infty$ (unobserved) | Single-frame snapshot (velocity rank-deficient) |
| **`k = 2`** (`0.2 s`) | **`0.2500`** | **`3.5360`** ($\approx \frac{\sqrt{2}\sigma}{\Delta t}$) | **`0.4743`** (`0.160 / 0.447`) | **`6.7081`** ($\approx \frac{\sqrt{2}\sigma}{\Delta t}$) | **Two-point velocity lock** (position still at snapshot!) |
| **`k = 3`** (`0.3 s`) | `0.2282` | `1.7697` | `0.4330` (`0.146 / 0.408`) | `3.3554` | First frame with true temporal filtering gain |
| **`k = 4`** (`0.4 s`) | `0.2092` | `1.1226` | `0.3969` (`0.134 / 0.374`) | `2.1248` | Velocity variance dropping as $k^{-3}$ |
| **`k = 5`** (`0.5 s`) | `0.1937` | `0.7993` | `0.3675` (`0.124 / 0.346`) | `1.5068` | `3/5` track confirmation point |
| **`k = 10`** (`1.0 s`) | `0.1487` | `0.3279` | `0.2801` (`0.096 / 0.263`) | `0.5653` | Rapid convergence (`~83%` of gain achieved) |
| **`k = 15`** (`1.5 s`) | `0.1305` | `0.2634` | `0.2387` (`0.088 / 0.222`) | `0.3838` | Within `5–20%` of steady state |
| **`k = 20`** (`2.0 s`) | `0.1250` | `0.2574` | `0.2171` (`0.086 / 0.199`) | `0.3372` | Effectively settled (`< 1%` RTI, `< 9%` FTM) |
| **`k = 30`** (`3.0 s`) | `0.1241` | `0.2570` | `0.2014` (`0.086 / 0.182`) | `0.3227` | Steady-state DARE asymptote |
| **`k = ∞`** (DARE) | **`0.1241`** | **`0.2568`** | **`0.1995`** (`0.086 / 0.180`) | **`0.3221`** | Exact asymptotic PCRLB |

*Table 4.3: Exact transient PCRLB trajectory showing the universal **two-frame initialization plateau**: with position-only measurements and zero velocity prior, Frame 2 initializes $\hat{\mathbf{v}}_2 = (\mathbf{z}_2 - \mathbf{z}_1)/\Delta t$ (exact variance $2\sigma^2/\Delta t^2$, giving $\sqrt{2}\times 0.25/0.1 = 3.5355\text{ m/s}$ for RTI!) without improving position at all; real temporal smoothing begins only at Frame 3 and settles within $1.5\text{--}2.5\text{ s}$ at $10\text{ Hz}$.*

#### Table 4.4: Walk-Around RSSI Temporal Trap — Naive i.i.d. Kalman PCRLB vs. Exact Gudmundson Shadowing Floor

Consider a static Wi-Fi AP at $(0, 0)$ surveyed by a walking laptop around a $1.5\text{--}2.5\text{ m}$ alternating-radius loop inside SeeFi's room ($n = 2.5$, slow shadowing $\sigma_{\text{sh}} = 4.0\text{ dB}$, fast fading $\sigma_{\text{fast}} = 1.0\text{ dB}$, unknown reference power $P_0$ jointly estimated via Schur complement as in [`wifi_scan.rs`](../../crates/seefi-core/src/wifi_scan.rs)). Table 4.4 contrasts a **naive i.i.d. Kalman/EKF** (which assumes each beacon sample has independent noise $\sigma_{\text{tot}}^2 = 17\text{ dB}^2$) against the **exact Gudmundson spatially-correlated CRLB** ($[\mathbf{C}_{\text{sh}}]_{ij} = \sigma_{\text{sh}}^2 e^{-\|\mathbf{s}_i - \mathbf{s}_j\|/d_{\text{corr}}} + \sigma_{\text{fast}}^2 \delta_{ij}$, $d_{\text{corr}} = 1.5\text{ m}$):

| Survey Stops $K$ Around Room Loop | Naive i.i.d. Kalman 2D RMSE | Naive i.i.d. 95% Radius $R_{95}$ | **Honest Gudmundson ($d_{\text{corr}} = 1.5\text{ m}$) 2D RMSE** | **Honest Correlated $R_{95}$** | **Naive Filter Overconfidence Factor** |
|---:|---:|---:|---:|---:|---:|
| **`K = 8`** | `0.4885 m` | `0.845 m` | **`0.5143 m`** | **`0.890 m`** | `1.05×` (nearly uncorrelated at $1.6\text{ m}$ spacing) |
| **`K = 16`** | `0.3454 m` | `0.598 m` | **`0.4551 m`** | **`0.788 m`** | `1.32×` |
| **`K = 32`** | `0.2442 m` | `0.423 m` | **`0.4333 m`** | **`0.750 m`** | `1.77×` |
| **`K = 64`** | `0.1727 m` | `0.299 m` | **`0.4259 m`** | **`0.737 m`** | **`2.47×`** |
| **`K = 128`** | `0.1221 m` | `0.211 m` | **`0.4231 m`** | **`0.732 m`** | **`3.47×`** (hard physical saturation!) |

*Table 4.4: Exact proof that high-rate temporal Kalman filtering **cannot beat spatially correlated static shadowing**! Increasing loop sampling $16\times$ from $K = 8$ to $K = 128$ causes a naive i.i.d. filter to hallucinate a $4\times$ narrower $21\text{ cm}$ confidence radius while the true physical uncertainty saturates permanently at **`0.73 m` ($R_{95}$)** (even before body-blockage bias!).*

---

## 5. Multipath-Assisted RF-SLAM: Virtual Anchors, Method of Images & Identifiability Limits

Throughout Monographs [01](01-rf-channel-physics-and-inverse-limits.md), [11](11-radio-tomography-and-inverse-scattering.md), and [12](12-array-signal-processing-music-esprit-and-ftm.md), indoor wall reflections were treated strictly as destructive multipath interference to be suppressed. A foundational breakthrough in modern statistical RF localization—**Multipath-Assisted Positioning and Channel-SLAM** (Meissner et al., 2014; Leitinger et al., 2015, 2019; Gentner et al., 2016; Witrisal et al., 2016)—flips this paradigm completely: **every coherent specular reflection off a flat room wall, floor, or ceiling behaves geometrically like a synchronized Virtual Anchor (VA) located at the exact Method-of-Images mirror reflection of the physical transmitter!**

Even better: **SeeFi already implements the exact 3D Method-of-Images forward reflection kernel in [`crates/seefi-core/src/fresnel.rs`](../../crates/seefi-core/src/fresnel.rs)!** Below, we establish the exact algebraic equivalence between `fresnel.rs` and Multipath-Assisted RF-SLAM, derive closed-form wall-plane recovery and joint EFIM bounds, and expose the sharp bandwidth and geometric identifiability limits separating wideband UWB / 320 MHz Wi-Fi 7 from narrowband 20 MHz Wi-Fi.

### 5.1 Virtual Anchors & Exact Householder Reflection Bridge to `fresnel.rs`

Consider a planar architectural reflector $\mathcal{W}_w = \{\mathbf{p} \in \mathbb{R}^3 : \hat{\mathbf{n}}_w^T \mathbf{p} = c_w\}$ with unit normal $\hat{\mathbf{n}}_w$ ($\|\hat{\mathbf{n}}_w\|_2 = 1$) and signed origin offset $c_w \in \mathbb{R}$, and a stationary physical transmitter at $\mathbf{p}_{\text{TX}} \in \mathbb{R}^3$. Reflecting $\mathbf{p}_{\text{TX}}$ across plane $\mathcal{W}_w$ via the orthogonal **Householder reflection matrix** $\mathbf{M}_w \equiv \mathbf{I}_3 - 2\hat{\mathbf{n}}_w \hat{\mathbf{n}}_w^T$ ($\mathbf{M}_w^T = \mathbf{M}_w$, $\mathbf{M}_w^2 = \mathbf{I}_3$, $\det \mathbf{M}_w = -1$) produces the exact **Virtual Anchor (VA)** coordinate:

$$
\mathbf{a}_{\text{VA}}^{(w)} = \mathbf{M}_w\,\mathbf{p}_{\text{TX}} + 2 c_w\,\hat{\mathbf{n}}_w = \mathbf{p}_{\text{TX}} + 2\bigl(c_w - \hat{\mathbf{n}}_w^T \mathbf{p}_{\text{TX}}\bigr)\,\hat{\mathbf{n}}_w.
$$

Verify this general formula line-by-line against [`crates/seefi-core/src/fresnel.rs`](../../crates/seefi-core/src/fresnel.rs#L114-L158) for `FresnelLinkModel::canonical_2437mhz()` ($\mathbf{p}_{\text{TX}} = [-2.30, -0.75, 1.18]^T$ inside `6.0 × 5.0 × 2.8 m`):
- **Floor ($z = 0$, $\hat{\mathbf{n}} = [0, 0, 1]^T, c_w = 0$):** $\mathbf{a}_{\text{VA}}^{(\text{floor})} = [x_T, y_T, -z_T]^T = [-2.30, -0.75, -1.18]^T$ — identical to `tx_img = Vec3::new(tx.x, tx.y, -tx.z)` ([`fresnel.rs#L115`](../../crates/seefi-core/src/fresnel.rs#L115))!
- **Back Wall ($y = +2.5\text{ m}$, $\hat{\mathbf{n}} = [0, 1, 0]^T, c_w = 2.5$):** $\mathbf{a}_{\text{VA}}^{(\text{back})} = [x_T, 2(2.5) - y_T, z_T]^T = [-2.30, +5.75, +1.18]^T$ — identical to `tx_img = Vec3::new(tx.x, 2.0 * wall_y - tx.y, tx.z)` ([`fresnel.rs#L131`](../../crates/seefi-core/src/fresnel.rs#L131))!
- **Ceiling ($z = 2.8\text{ m}$, $\hat{\mathbf{n}} = [0, 0, 1]^T, c_w = 2.8$):** $\mathbf{a}_{\text{VA}}^{(\text{ceil})} = [x_T, y_T, 2(2.8) - z_T]^T = [-2.30, -0.75, +4.42]^T$ — identical to `tx_img = Vec3::new(tx.x, tx.y, 2.0 * ceil_z - tx.z)` ([`fresnel.rs#L147`](../../crates/seefi-core/src/fresnel.rs#L147))!

**Proposition 5.1 (Specular Path-Length, Bounce-Point, and AoA Equivalence).**
*Suppose a mobile receiver at $\mathbf{r}(t)$ lies in the same half-space of $\mathcal{W}_w$ as $\mathbf{p}_{\text{TX}}$, i.e., $(\hat{\mathbf{n}}_w^T \mathbf{p}_{\text{TX}} - c_w)(\hat{\mathbf{n}}_w^T \mathbf{r}(t) - c_w) > 0$, and the segment $\overline{\mathbf{a}_{\text{VA}}^{(w)}\,\mathbf{r}(t)}$ intersects the finite wall polygon $\mathcal{W}_w$ at an unobstructed interior bounce point $\mathbf{b}_w(t) = \mathbf{a}_{\text{VA}}^{(w)} + t_w(\mathbf{r}(t) - \mathbf{a}_{\text{VA}}^{(w)})$ where $t_w = \frac{c_w - \hat{\mathbf{n}}_w^T \mathbf{a}_{\text{VA}}^{(w)}}{\hat{\mathbf{n}}_w^T(\mathbf{r}(t) - \mathbf{a}_{\text{VA}}^{(w)})} \in (0, 1)$. Then the specular single-bounce electromagnetic ray obeys:*
1. *Exact total path length and propagation delay:*
   $$
   d_w(t) \equiv \|\mathbf{b}_w(t) - \mathbf{p}_{\text{TX}}\|_2 + \|\mathbf{r}(t) - \mathbf{b}_w(t)\|_2 = \|\mathbf{r}(t) - \mathbf{a}_{\text{VA}}^{(w)}\|_2, \qquad \tau_w(t) = \frac{d_w(t)}{c};
   $$
2. *Exact Angle-of-Arrival:* The arrival wavevector at $\mathbf{r}(t)$ points along $\hat{\mathbf{u}}_w(t) = \frac{\mathbf{r}(t) - \mathbf{b}_w(t)}{\|\mathbf{r}(t) - \mathbf{b}_w(t)\|_2} = \frac{\mathbf{r}(t) - \mathbf{a}_{\text{VA}}^{(w)}}{\|\mathbf{r}(t) - \mathbf{a}_{\text{VA}}^{(w)}\|_2}$—identical to a physical beacon located directly at $\mathbf{a}_{\text{VA}}^{(w)}$;
3. *Exact Clock Synchronization:* Because the reflected wave originates from the **same physical oscillator** as the direct LOS wave, every Virtual Anchor $\mathbf{a}_{\text{VA}}^{(w)}$ shares the **exact same clock bias $b_{\text{clk}}(t)$** as $\mathbf{p}_{\text{TX}}$ with zero inter-anchor clock drift!

**Proof.** Because $\mathbf{M}_w$ is an orthogonal isometry fixing every point $\mathbf{b} \in \mathcal{W}_w$ pointwise ($\mathbf{M}_w\mathbf{b} + 2c_w\hat{\mathbf{n}}_w = \mathbf{b}$), $\|\mathbf{b}_w - \mathbf{p}_{\text{TX}}\|_2 = \|\mathbf{b}_w - \mathbf{a}_{\text{VA}}^{(w)}\|_2$. Because $\mathbf{b}_w$ lies strictly on the straight segment joining $\mathbf{a}_{\text{VA}}^{(w)}$ and $\mathbf{r}(t)$, the triangle inequality becomes exact equality: $\|\mathbf{b}_w - \mathbf{a}_{\text{VA}}^{(w)}\|_2 + \|\mathbf{r}(t) - \mathbf{b}_w\|_2 = \|\mathbf{r}(t) - \mathbf{a}_{\text{VA}}^{(w)}\|_2$, and $\mathbf{r}(t) - \mathbf{b}_w = (1 - t_w)(\mathbf{r}(t) - \mathbf{a}_{\text{VA}}^{(w)})$ with $1 - t_w > 0$, proving collinear AoA. Since both LOS and specular paths depart the same TX antenna port at the same instant, their arrival times at RX carry the identical TX–RX oscillator offset $b_{\text{clk}}(t)$. $\qquad \square$

### 5.2 Exact Closed-Form Wall Plane Recovery & Uncertainty Propagation

The inverse half of Multipath-Assisted RF-SLAM—**simultaneous room mapping**—recovers the physical architectural wall geometry directly from the estimated Virtual Anchor coordinates $\hat{\mathbf{a}}_{\text{VA}}^{(w)}$!

**Proposition 5.2 (Perpendicular-Bisector Inverse Wall Theorem).**
*Given known physical transmitter position $\mathbf{p}_{\text{TX}}$ and an estimated first-order Virtual Anchor $\hat{\mathbf{a}}_{\text{VA}}^{(w)} \neq \mathbf{p}_{\text{TX}}$ with posterior covariance $\mathbf{\Sigma}_{\text{VA}}^{(w)} \in \mathbb{R}^{3 \times 3}$, the unique planar reflector $\mathcal{W}_w = \{\mathbf{p} : \hat{\mathbf{n}}_w^T \mathbf{p} = c_w\}$ is recovered in closed form as the perpendicular bisector of segment $\overline{\mathbf{p}_{\text{TX}}\,\hat{\mathbf{a}}_{\text{VA}}^{(w)}}$:*

$$
\Delta\mathbf{a}_w \equiv \hat{\mathbf{a}}_{\text{VA}}^{(w)} - \mathbf{p}_{\text{TX}}, \qquad
\hat{\mathbf{n}}_w = \frac{\Delta\mathbf{a}_w}{\|\Delta\mathbf{a}_w\|_2}, \qquad
\hat{c}_w = \frac{1}{2}\hat{\mathbf{n}}_w^T\bigl(\hat{\mathbf{a}}_{\text{VA}}^{(w)} + \mathbf{p}_{\text{TX}}\bigr).
$$

*To first order, VA localization uncertainty $\mathbf{\Sigma}_{\text{VA}}^{(w)}$ propagates into exact wall-normal angular uncertainty $\sigma_\psi$ (rad) and wall-offset standard deviation $\sigma_{c_w}$ (m):*

$$
\frac{\partial \hat{\mathbf{n}}_w}{\partial \mathbf{a}_{\text{VA}}^{(w)}} = \frac{\mathbf{I}_3 - \hat{\mathbf{n}}_w\hat{\mathbf{n}}_w^T}{\|\Delta\mathbf{a}_w\|_2}, \qquad
\frac{\partial \hat{c}_w}{\partial \mathbf{a}_{\text{VA}}^{(w)}} = \frac{1}{2}\hat{\mathbf{n}}_w^T + \frac{1}{2}\bigl(\hat{\mathbf{a}}_{\text{VA}}^{(w)} + \mathbf{p}_{\text{TX}}\bigr)^T\frac{\mathbf{I}_3 - \hat{\mathbf{n}}_w\hat{\mathbf{n}}_w^T}{\|\Delta\mathbf{a}_w\|_2}.
$$

*In particular, along the wall normal direction (fixing normal orientation), wall-position error is **strictly half** the Virtual Anchor's normal error: $\sigma_{c_w,\perp} = \frac{1}{2}\sqrt{\hat{\mathbf{n}}_w^T \mathbf{\Sigma}_{\text{VA}}^{(w)} \hat{\mathbf{n}}_w}$!*

**Proof.** From $\mathbf{a}_{\text{VA}}^{(w)} - \mathbf{p}_{\text{TX}} = 2(c_w - \hat{\mathbf{n}}_w^T\mathbf{p}_{\text{TX}})\hat{\mathbf{n}}_w$, the displacement vector is strictly parallel to $\hat{\mathbf{n}}_w$, and the midpoint $\mathbf{m}_w = \frac{1}{2}(\mathbf{a}_{\text{VA}}^{(w)} + \mathbf{p}_{\text{TX}})$ satisfies $\hat{\mathbf{n}}_w^T\mathbf{m}_w = \hat{\mathbf{n}}_w^T\mathbf{p}_{\text{TX}} + (c_w - \hat{\mathbf{n}}_w^T\mathbf{p}_{\text{TX}}) = c_w$. Differentiating $\hat{\mathbf{n}}_w$ and $\hat{c}_w = \hat{\mathbf{n}}_w^T\mathbf{m}_w$ directly yields both Jacobians; for pure normal perturbation $\delta\mathbf{a} = \epsilon\hat{\mathbf{n}}_w$, $(\mathbf{I}_3 - \hat{\mathbf{n}}_w\hat{\mathbf{n}}_w^T)\delta\mathbf{a} = \mathbf{0}$, leaving $\delta\hat{c}_w = \frac{1}{2}\epsilon$. $\qquad \square$

### 5.3 Joint RF-SLAM State-Space, Factor Graph, & Equivalent Fisher Information Matrix

Consider a single moving receiver executing a trajectory $\{\mathbf{r}_k\}_{k=0}^{K-1}$ (supported by inertial/pedestrian odometry increments $\Delta\mathbf{r}_k = \mathbf{r}_{k+1} - \mathbf{r}_k + \boldsymbol{\eta}_k$, $\boldsymbol{\eta}_k \sim \mathcal{N}(\mathbf{0}, \sigma_{\text{odo}}^2\mathbf{I})$) while measuring multipath delays (and optionally AoAs) from **one** known physical AP at $\mathbf{p}_{\text{TX}}$ plus $L$ unknown static Virtual Anchors $\{\mathbf{a}_{\text{VA}}^{(1)}, \dots, \mathbf{a}_{\text{VA}}^{(L)}\}$.

Stacking the joint SLAM state vector at step $k$:

$$
\mathbf{s}_k = \Bigl[\mathbf{x}_k^T,\; b_{\text{clk},k},\; \bigl(\mathbf{a}_{\text{VA}}^{(1)}\bigr)^T,\; \dots,\; \bigl(\mathbf{a}_{\text{VA}}^{(L)}\bigr)^T\Bigr]^T \in \mathbb{R}^{n_x + 1 + 3L},
$$

the $l$-th specular multipath delay observation ($l = 0$ denoting direct LOS $\mathbf{a}^{(0)} \equiv \mathbf{p}_{\text{TX}}$, and $l = 1 \dots L$ denoting wall Virtual Anchors) obeys

$$
z_{k,l} = c\,\tau_{k,l} = \|\mathbf{r}_k - \mathbf{a}^{(l)}\|_2 + c\,b_{\text{clk},k} + v_{k,l}, \qquad v_{k,l} \sim \mathcal{N}\!\bigl(0, \sigma_{r,l}^2\bigr),
$$

with sparse analytical SLAM Jacobian row ($\hat{\mathbf{u}}_{k,l} \equiv (\mathbf{r}_k - \mathbf{a}^{(l)})/\|\mathbf{r}_k - \mathbf{a}^{(l)}\|_2$):

$$
\mathbf{H}_{k,l}^{\text{SLAM}} = \begin{bmatrix} \underbrace{\hat{\mathbf{u}}_{k,l}^T}_{\partial / \partial \mathbf{r}_k} & \mathbf{0} & \underbrace{1}_{\partial / \partial (c b_{\text{clk}})} & \cdots & \underbrace{-\hat{\mathbf{u}}_{k,l}^T}_{\partial / \partial \mathbf{a}_{\text{VA}}^{(l)}} & \cdots \end{bmatrix}.
$$

Notice the two fundamental implementations in the RF-SLAM literature:
1. **Joint EKF-SLAM / Batch Factor-Graph Gauss–Newton:** Maintains the full joint covariance $\mathbf{\Sigma}_{\text{SLAM}}$ capturing pose–VA cross-correlations (critical for loop closure when revisiting a wall!). Complexity is $O((3L)^2)$ per frame—trivial for indoor rooms where $L \le 6$ primary walls ($3L + 6 \le 24$ states!).
2. **Rao–Blackwellized Channel-SLAM (Gentner et al., 2016; Leitinger et al., 2019):** When initial VA locations are completely unknown (nonlinear bearing-free birth along a hyperboloid/sphere!) and multipath data association across walls is ambiguous, a **Rao–Blackwellized Particle Filter (RBPF)** represents the receiver trajectory by $N_p$ particles while running $L$ conditionally independent small EKFs (one per Virtual Anchor) inside each particle, coupled with a Belief Propagation (SPAWN / BP-SLAM) data-association layer for VA birth/death!

```mermaid
flowchart TD
    TX["Physical AP at p_TX (Known Origin)"] -.->|"Householder Reflection M_w"| VA1["Virtual Anchor a_VA1 (Back Wall y=+2.5m)"]
    TX -.->|"Householder Reflection M_w"| VA2["Virtual Anchor a_VA2 (East Wall x=+3.0m)"]
    TX ==>|"Direct LOS Delay tau_0"| RX1["Receiver Pose r_k"]
    TX ==>|"Direct LOS Delay tau_0"| RX2["Receiver Pose r_k+1"]
    VA1 ==>|"Specular Reflection Delay tau_1"| RX1
    VA1 ==>|"Specular Reflection Delay tau_1"| RX2
    VA2 ==>|"Specular Reflection Delay tau_2"| RX1
    VA2 ==>|"Specular Reflection Delay tau_2"| RX2
    RX1 ---|"IMU / Odometry Factor dr_k"| RX2
    VA1 -->|"Perpendicular Bisector (Prop. 5.2)"| MAP["Reconstructed Room Floorplan (n_w, c_w) + Cov"]
    VA2 -->|"Perpendicular Bisector (Prop. 5.2)"| MAP
```

### 5.4 Exact Identifiability, Gauge Freedoms, and Bandwidth Separation Limits

Can a single Wi-Fi router *really* map your room walls and localize your laptop simultaneously? **Theorem 5.1** states the exact mathematical conditions under which RF-SLAM is identifiable—and where it fails!

**Theorem 5.1 (RF-SLAM Identifiability, Gauge Freedoms, and Delay-Resolution Bounds).**
*Consider a moving receiver observed over $K$ poses with $L$ unknown static Virtual Anchors (in $d \in \{2, 3\}$ dimensions) anchored to one known physical transmitter $\mathbf{p}_{\text{TX}}$:*

1. *(Euclidean Gauge Freedom):* *With delay-only measurements and no compass/AoA or odometry heading, rotating the entire system $(\{\mathbf{r}_k\}, \{\mathbf{a}_{\text{VA}}^{(l)}\})$ rigidly about $\mathbf{p}_{\text{TX}}$ by any orthogonal matrix $\mathbf{R} \in O(d)$ (rotations and reflections!) leaves every distance $\|\mathbf{r}_k - \mathbf{a}^{(l)}\|_2$ strictly invariant. Fixing this $\frac{d(d-1)}{2}$-dimensional rotational gauge requires either (a) heading-referenced odometry / IMU compass, (b) a second known physical AP, or (c) coherent AoA relative to a known array orientation.*
2. *(Unsynchronized Clock Coupling & Minimum VA Count):* *Under unknown per-pose clock bias $b_{\text{clk},k}$ (one-way passive reception without two-way FTM/RTT), each pose introduces $1$ clock unknown; differencing $\tau_{k,l} - \tau_{k,0}$ yields $L$ clock-free TDoA hyperbolas per pose. Even with fixed gauge, localizing $\mathbf{r}_k \in \mathbb{R}^d$ from static VAs at a single instant requires $L \ge d$ non-degenerate VAs (i.e., $L \ge 2$ walls in 2D, $L \ge 3$ surfaces in 3D), and **simultaneously** solving for $K$ unknown poses + $K$ clocks + $L$ unknown VAs from delay-only measurements without odometry requires $K(L + 1) \ge K(d + 1) + d L \iff K(L - d) \ge d L$, strictly impossible unless $L \ge d + 1$ ($L \ge 3$ walls in 2D, $L \ge 4$ walls in 3D)! With odometry coupling $\mathbf{r}_{k+1} - \mathbf{r}_k$, full joint identifiability is achieved whenever the receiver trajectory spans at least $d$ linearly independent directions (non-collinear path).*
3. *(Rayleigh Bandwidth Separation Limit):* *To resolve a Virtual Anchor specular path of excess length $\Delta d_w = \|\mathbf{r} - \mathbf{a}_{\text{VA}}^{(w)}\|_2 - \|\mathbf{r} - \mathbf{p}_{\text{TX}}\|_2$ from the direct LOS peak (and from adjacent wall VAs separated by $\delta d_{ww'} = |d_w - d_{w'}|$) without coherent phase overlap, the RF signal's effective delay-domain Rayleigh resolution $\Delta R_{\text{Ray}} = c / B$ must satisfy*
   $$
   \Delta d_w \gtrsim \frac{c}{B} \qquad \text{and} \qquad |d_w - d_{w'}| \gtrsim \frac{c}{B}.
   $$

**Proof Sketch.** (1) Follows immediately from $\|\mathbf{R}(\mathbf{r}_k - \mathbf{p}_{\text{TX}}) - \mathbf{R}(\mathbf{a}_{\text{VA}}^{(l)} - \mathbf{p}_{\text{TX}})\|_2 = \|\mathbf{r}_k - \mathbf{a}_{\text{VA}}^{(l)}\|_2$ for all $\mathbf{R} \in O(d)$. (2) Counts algebraic degrees of freedom in the Schur-complemented Equivalent Fisher Information Matrix (Leitinger et al., 2015): eliminating the clock nuisance $b_{\text{clk},k}$ projects the $(L+1)$-dimensional range Fisher block at pose $k$ onto the $L$-dimensional orthogonal complement of $\mathbf{1}_{L+1}$, capping rank at $\min(d, L)$ per pose; summing across $K$ poses gives $\operatorname{rank}(\mathbf{F}_{\text{joint}}) \le K L$, which can only equal $d(K + L)$ if $K(L - d) \ge d L$. (3) Follows from the matched-filter autocorrelation mainlobe width $\Delta\tau = 1/B$ ([Monograph 03](03-wifi-csi-hardware-and-impairments.md), §2; [Monograph 13](13-rf-holography-sar-and-passive-bistatic-radar.md), §4.2): whenever two MPCs lie within $\Delta\tau < 1/B$, their complex baseband impulses interfere coherently inside a single delay bin, collapsing single-antenna delay-only estimators unless multi-antenna super-resolution (SpotFi/SAGE/RiMAX) splits them along the orthogonal AoA dimension. $\qquad \square$

### 5.5 Worked RF-SLAM Analysis on SeeFi's Canonical Room (`fresnel.rs`)

Evaluating Proposition 5.1 and Theorem 5.1 verbatim on `FresnelLinkModel::canonical_2437mhz()` ($\mathbf{p}_{\text{TX}} = (-2.30, -0.75, 1.18)\text{ m}$, $\mathbf{r} = (2.30, 0.85, 1.18)\text{ m}$, LOS $d_0 = 4.8703\text{ m}$, $\tau_0 = 16.246\text{ ns}$ inside `6.0 × 5.0 × 2.8 m`) reveals **exact physical numbers**—including two dramatic real-world geometric traps!

| Room Surface ($\mathcal{W}_w$) | Exact Virtual Anchor $\mathbf{a}_{\text{VA}}^{(w)}$ [m] | Bounce Point $\mathbf{b}_w$ [m] | Excess Path $\Delta d_w$ [m] | Excess Delay $\Delta\tau_w$ [ns] | Incidence $\theta_i$ & $|\Gamma_{\text{TE}}|$ | `20 MHz` Wi-Fi ($\Delta R = 15\text{ m}$) | `80 MHz` 802.11ac ($\Delta R = 3.75\text{ m}$) | `160 MHz` 802.11ax ($\Delta R = 1.88\text{ m}$) | `320 MHz` 802.11be ($\Delta R = 0.94\text{ m}$) | `500 MHz` UWB ($\Delta R = 0.60\text{ m}$) |
|---|---|---|---:|---:|---:|:---:|:---:|:---:|:---:|:---:|
| **Floor ($z = 0$, concrete)** | `(-2.30, -0.75, -1.18)` | `(0.00, 0.05, 0.00)` | `0.542` | `1.81` | `64.1°`, `0.657` | Merged | Merged | Merged | Merged | **Marginal** |
| **Ceiling ($z = 2.8$, gypsum)** | `(-2.30, -0.75, +4.42)` | `(0.00, 0.05, 2.80)` | `0.979` | `3.27` | `56.4°`, `0.457` | Merged | Merged | Merged | **Resolved** | **Resolved** |
| **West Wall ($x = -3.0$)** | `(-3.70, -0.75, +1.18)` | `(-3.00, -0.56, 1.18)` | **`1.339`** | **`4.47`** | `14.9°`, `0.271` | Merged | Merged | Merged | **Resolved (tied!)** | **Resolved (tied!)** |
| **East Wall ($x = +3.0$)** | `(+8.30, -0.75, +1.18)` | `(+3.00, +0.66, 1.18)` | **`1.339`** | **`4.47`** | `14.9°`, `0.271` | Merged | Merged | Merged | **Resolved (tied!)** | **Resolved (tied!)** |
| **Back Wall ($y = +2.5$)** | `(-2.30, +5.75, +1.18)` | `(+0.75, +2.50, 1.18)` | `1.851` | `6.17` | `43.2°`, `0.363` | Merged | Merged | Marginal | **Resolved** | **Resolved** |
| **Front Wall ($y = -2.5$)** | `(-2.30, -4.25, +1.18)` | `(-0.72, -2.50, 1.18)` | `1.998` | `6.66` | `42.0°`, `0.357` | Merged | Merged | **Resolved** | **Resolved** | **Resolved** |
| **Partition ($y = +0.15$)** | `(-2.30, +1.05, +1.18)` | *(Opposite sides!)* | *N/A* | *N/A* | Transmits (`-3.16 dB`) | *No specular bounce (TX & RX opposite sides!)* | — | — | — | — |

*Table 5.1: Exact Method-of-Images Virtual Anchor geometry and Rayleigh delay resolvability across wireless standards inside SeeFi's canonical `fresnel.rs` room (`tx = (-2.30, -0.75, 1.18)`, `rx = (2.30, 0.85, 1.18)`, concrete floor $\varepsilon_r' = 5.24$, gypsum walls $\varepsilon_r' = 2.90$).*

Look closely at **three profound physical revelations** embedded directly in Table 5.1:
1. **Why 20 MHz Wi-Fi Cannot Perform Delay-Only RF-SLAM:** Every single 1st-order wall reflection in a typical $6 \times 5\text{ m}$ bedroom sits within $\Delta d_w \in [0.54, 2.00]\text{ m}$ ($\Delta\tau_w \in [1.8, 6.7]\text{ ns}$) of the direct LOS path—**$7.5\times\text{ to }28\times$ tighter** than $20\text{ MHz}$ Wi-Fi's $15.0\text{ m}$ ($50\text{ ns}$) Rayleigh delay bin! Delay-only RF-SLAM requires **$\ge 320\text{ MHz}$ (Wi-Fi 7 / 802.11be) or $500\text{ MHz}$ UWB (IEEE 802.15.4z)**; narrowband Wi-Fi can only resolve VAs if combined with a multi-antenna array performing **joint 2D AoA–ToF super-resolution** (SpotFi / RiMAX; [Monograph 12](12-array-signal-processing-music-esprit-and-ftm.md)).
2. **Exact Symmetric Wall Delay Degeneracy (`West = East = 4.47 ns`):** Because `tx.x = -2.30` and `rx.x = +2.30` sit symmetrically $0.70\text{ m}$ inside the West ($x = -3.0$) and East ($x = +3.0$) walls, both walls produce the **exact identical excess delay `4.47 ns` (`1.339 m`)** at this pose! As soon as the receiver moves off the $x$-symmetry locus, the two delay tracks cross like an "X" on the Channel Impulse Response (CIR) waterfall—creating a classic **MPC path-crossing data-association swap** analogous to behind-wall multi-target crossing (§3.5)!
3. **Half-Space Visibility Switching at the Interior Partition (`y = +0.15 m`):** Because `tx` ($y = -0.75$) and `rx` ($y = +0.85$) lie on opposite sides of the interior drywall partition, its Virtual Anchor `(-2.30, 1.05, 1.18)` is **invisible** (the wave transmits through with $-3.16\text{ dB}$ loss rather than reflecting!). The instant the mobile receiver walks through the doorway into the front room ($y < 0.15$), the partition VA abruptly switches **ON**!

Finally, Table 5.2 computes the **exact joint 2D RF-SLAM Equivalent Fisher Information Matrix (EFIM)** over a 12-pose elliptical walk around SeeFi's canonical room ($\sigma_{\text{odo}} = 0.08\text{ m}$ between consecutive poses, initial pose prior $0.05\text{ m}$, **single** known physical AP at `(-2.30, -0.75)` + 4 unknown perimeter walls Back/Front/West/East):

| Range Std $\sigma_r$ (Typical RF Band) | Clock Model | LOS-Only + Odo Avg. Pose PEB | **RF-SLAM (1 AP + 4 VAs) Avg. Pose PEB** | PEB Gain from Wall Reflections | VA 2D RMSE `(Back, Front, West, East)` [m] | **Recovered Wall Offset $1\sigma$ `(B, F, W, E)` [cm]** |
|---|---|---:|---:|---:|---|---:|
| **`0.05 m`** (500 MHz UWB) | Synchronized (RTT) | `0.1274 m` | **`0.0640 m`** | **`1.99×`** | `(0.132, 0.100, 0.084, 0.209)` | **`(3.0, 2.8, 1.4, 1.4) cm`** |
| **`0.05 m`** (500 MHz UWB) | **Unknown Clock $b_k$** | `0.2585 m` *(pure odo!)* | **`0.1008 m`** | **`2.56×`** | `(0.253, 0.112, 0.090, 0.662)` | **`(7.7, 3.2, 1.4, 7.3) cm`** |
| **`0.15 m`** (320 MHz 802.11be) | Synchronized (FTM) | `0.1605 m` | **`0.1209 m`** | `1.33×` | `(0.296, 0.246, 0.233, 0.477)` | **`(7.8, 7.1, 3.8, 3.9) cm`** |
| **`0.15 m`** (320 MHz 802.11be) | **Unknown Clock $b_k$** | `0.2585 m` *(pure odo!)* | **`0.1570 m`** | **`1.65×`** | `(0.420, 0.264, 0.239, 0.922)` | **`(12.7, 7.5, 4.0, 11.7) cm`** |
| **`0.30 m`** (160 MHz 802.11ax) | Synchronized (FTM) | `0.1937 m` | **`0.1684 m`** | `1.15×` | `(0.521, 0.437, 0.432, 0.854)` | **`(13.3, 12.4, 7.3, 7.5) cm`** |
| **`0.30 m`** (160 MHz 802.11ax) | **Unknown Clock $b_k$** | `0.2585 m` *(pure odo!)* | **`0.2046 m`** | `1.26×` | `(0.664, 0.485, 0.458, 1.321)` | **`(18.7, 13.5, 7.9, 17.0) cm`** |

*Table 5.2: Exact 32D (synchronized) and 44D (unknown-clock) Joint RF-SLAM EFIM on a 12-pose walk inside SeeFi's canonical room with **one** physical AP. Notice two striking facts: (1) With an unsynchronized single AP, LOS range alone provides zero information beyond odometry (`0.2585 m`), yet exploiting 4 wall reflections drops pose error **$2.56\times$** to `10.1 cm` while mapping all 4 unknown room walls to **`1.4–7.7 cm`**! (2) Even at `0.05 m` UWB range accuracy, the distant East Wall VA (`10.6 m` from the AP) suffers larger tangential VA error (`0.662 m`) than normal wall-offset error (`7.3 cm`) because tangential perturbations tilt the wall slightly while Proposition 5.2's $1/2$ factor keeps the normal offset sharply constrained!*

### 5.6 Honest Physical Failure Modes of Indoor RF-SLAM

Real buildings deviate significantly from empty specular shoeboxes. Any honest RF-SLAM implementation in SeeFi must account for five dominant physical failure modes (Witrisal et al., 2016; Leitinger et al., 2019):

1. **Diffuse Multipath Component (DMC) Clutter:** Rough brick, bookshelves, plumbing, metal studs, and furniture scatter energy incoherently across a continuous delay tail, raising the effective noise floor on specular MPC peaks and reducing SNR by $5\text{--}15\text{ dB}$ compared to thermal white noise.
2. **Second-Order Double-Bounce Ghost Virtual Anchors:** A ray bouncing off Wall $1$ *and then* Wall $2$ generates a valid second-order Virtual Anchor $\mathbf{a}_{\text{VA}}^{(1,2)} = \mathbf{M}_2 \mathbf{a}_{\text{VA}}^{(1)} + 2 c_2 \hat{\mathbf{n}}_2$ located diagonally behind the room corner. Feeding a 2nd-order VA blindly into Proposition 5.2's single-bounce perpendicular bisector **hallucinates a non-existent diagonal wall cutting straight through the room!** Valid RF-SLAM must test bounce-order consistency against already-mapped first-order planes ($\mathbf{a}_{\text{VA}}^{(1,2)}$ matches the double-reflection of $\mathbf{a}_{\text{VA}}^{(1)}$ across $\mathcal{W}_2$).
3. **Finite Wall Visibility Occlusion (Doors, Windows, Pillars):** Opening a doorway or passing behind a partition interrupts specular visibility abruptly (as seen for `y = +0.15 m` in Table 5.1), requiring explicit per-VA visibility states and $M/N$ track persistence rather than assuming every VA stays visible across the whole room.
4. **Non-Structural Scatterers (Appliances & Whiteboards):** A large steel refrigerator or metal-backed whiteboard produces a stronger specular reflection ($|\Gamma| \approx 1.0$) than a gypsum drywall wall ($|\Gamma| \approx 0.35$)—RF-SLAM maps *electromagnetic specular reflectors*, not architectural blueprints!
5. **Narrowband $20\text{ MHz}$ Wi-Fi Collapse:** Without $\ge 160\text{--}320\text{ MHz}$ bandwidth or coherent multi-antenna AoA–ToF super-resolution, delay-only RF-SLAM is physically impossible inside residential rooms (Table 5.1) and must fail closed with an explicit `UnresolvedMultipathWarning` rather than fabricating walls from overlapped interference ripples!


---

## 6. Pure-Rust Zero-Dependency Implementation Spec (`crates/seefi-core/src/tracker.rs`) & `seefi track-verify`

This section specifies the complete zero-external-dependency, `#![forbid(unsafe_code)]`, bit-deterministic pure-Rust design for `crates/seefi-core/src/tracker.rs` and its CLI acceptance suite `seefi track-verify`, conforming strictly to [Monograph 10](10-language-stack-and-minimal-dependency-architecture.md) (ADR-2: `0` external crates in `seefi-core` and `seefi-cli`) and every compile-time epistemic invariant in [`lib.rs`](../../crates/seefi-core/src/lib.rs), [`provenance.rs`](../../crates/seefi-core/src/provenance.rs), and [`units.rs`](../../crates/seefi-core/src/units.rs).

### 6.1 Compile-Time Epistemic, Numerical, and Privacy Invariants

1. **Strict Provenance & Monotonic Timing:** Every `TrackerObservation` and `TrackerFrame` carries `SourceKind` (`Synthetic`, `Replay`, `Live`) and `MonotonicNs`. Out-of-order observations (`ts_ns < last_update_ns`) are quarantined and counted (`non_monotonic_quarantined: u64`), never causing negative $\Delta t$ covariance corruption!
2. **Double-Precision Internal Math with SPD Guarantees:** All Kalman state vectors, covariance matrices, Cholesky decompositions, Joseph updates, Mahalanobis gates, and Hungarian assignment costs run in IEEE 754 `f64`. Exporting coordinates to [`render3d.rs`](../../crates/seefi-core/src/render3d.rs) casts to `Vec3` (`f32`) only at the final display boundary. Every update enforces exact symmetry $P_{ij} \leftarrow \frac{1}{2}(P_{ij} + P_{ji})$ and validates strict positive-definiteness via Cholesky; any non-finite input (`NaN`/`Inf`) returns `CoreError::NonFiniteValue` cleanly without panicking.
3. **Unclamped Uncertainty & Explicit Swap-Risk Telemetry:** Every `TrackSnapshot` exposes raw unclamped 2D/3D 95% confidence ellipsoid axes ($\chi^2_2(0.95) = 5.9915$, $\chi^2_3(0.95) = 7.8147$), current `TrackStatus` (`Tentative`, `Confirmed`, `Coasting`, `Deleted`), contributing `ModalityMask`, outlier down-weighting fraction, and `track_swap_risk: f32` computed from the maximum pairwise $3\sigma$ gate overlap against all other confirmed tracks!
4. **Ephemeral Anonymous Track IDs & Passive Stillness Honesty:** Tracks receive monotonic session-local `TrackId(u64)` integers—never raw MAC addresses or persistent cross-session biometric labels. Passive tracks (RTI / Passive Radar) that stop producing detections coast until `max_coast_s` and transition to `Deleted` without emitting an "empty room" claim.

### 6.2 Core Zero-Heap Rust Data Structures & Kernels (`crates/seefi-core/src/tracker.rs`)

Because indoor tracking dimensions are small and fixed ($n_x \in \{4, 6\}$, optional $n_x = 9$ for 3D Singer), all per-track matrix algebra uses stack-allocated const-generic fixed arrays `Mat<const R: usize, const C: usize>`—requiring **zero heap allocations per predict/update step** and achieving predictable cache-resident latency:

```rust
// Architectural blueprint for `crates/seefi-core/src/tracker.rs`
// Zero external crates, `#![forbid(unsafe_code)]`, deterministic IEEE 754 `f64` math.

use crate::error::CoreError;
use crate::provenance::SourceKind;
use crate::render3d::Vec3;
use crate::units::MonotonicNs;

/// Stack-allocated fixed-size `f64` matrix for zero-heap Kalman kernels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat<const R: usize, const C: usize>(pub [[f64; C]; R]);

/// Ephemeral session-scoped track identifier (never a raw MAC or biometric ID).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TrackId(pub u64);

/// Explicit track lifecycle state matching the M/N + coasting state machine (Section 3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackStatus {
    Tentative,
    Confirmed,
    Coasting,
    Deleted,
}

/// Kinematic process model parameterized in continuous time for arbitrary `dt`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MotionModel {
    /// 4D/6D Continuous White-Noise Acceleration (`q_xy`, `q_z` in m^2/s^3).
    ConstantVelocityCwna { q_xy: f64, q_z: f64 },
    /// Correlated Ornstein-Uhlenbeck acceleration (Singer 1970; Taylor-safe for alpha*dt < 0.05).
    SingerAcceleration { alpha_hz: f64, sigma_m_mps2: f64 },
}

/// Robust M-estimation weighting against heavy-tailed indoor NLOS multipath spikes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RobustLoss {
    /// Classical L2 Gaussian update (optimal under pure Gaussian noise, fragile to NLOS).
    Gaussian,
    /// Symmetric Huber IRLS (`delta = 1.345` for 95% Gaussian asymptotic efficiency).
    HuberSymmetric { delta: f64, max_iters: usize },
    /// Asymmetric NLOS Huber (`delta_pos = 1.345`, `delta_neg = 2.50` for positive FTM bias).
    HuberAsymmetricNlos { delta_pos: f64, delta_neg: f64, max_iters: usize },
    /// Variational scale-mixture Student-t (`dof_nu = 3.0`, redescending influence function).
    StudentTVb { dof_nu: f64, max_iters: usize },
}

/// Heterogeneous RF spatial observation ingested asynchronously on `MonotonicNs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RfObservationKind {
    /// Mode 3 RTI 2D hotspot (`x_m, y_m`) with sigma derived from `uncertainty_radius_m`.
    RtiHotspot2D { x_m: f64, y_m: f64, sigma_m: f64, behind_wall: bool },
    /// Mode 4 802.11mc/az FTM 3D range from known anchor position.
    FtmRange3D { anchor: [f64; 3], range_m: f64, sigma_m: f64 },
    /// Mode 4 Coherent UCA MUSIC azimuth bearing in radians (`atan2(dy, dx)`).
    MusicAzimuth { array_pos: [f64; 3], bearing_rad: f64, sigma_rad: f64 },
    /// Mode 7 Passive Bistatic Wi-Fi Radar excess range & Doppler shift (couples p and v!).
    PassiveBistatic {
        tx_pos: [f64; 3],
        rx_pos: [f64; 3],
        wavelength_m: f64,
        bistatic_range_m: f64,
        doppler_hz: f64,
        sigma_range_m: f64,
        sigma_doppler_hz: f64,
    },
    /// Walk-Around RSSI scalar reading (requires spatial decimation >= 0.75 * d_corr).
    WalkaroundRssi { stop_xy: [f64; 2], rssi_dbm: f64, path_loss_n: f64, sigma_db: f64 },
}

/// One timestamped multi-modal observation frame passed into `MultiTargetTracker::step`.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationBatch {
    pub source: SourceKind,
    pub timestamp: MonotonicNs,
    pub detections: Vec<RfObservationKind>,
}

/// Single 6D Constant-Velocity target track (`[x, y, z, vx, vy, vz]`).
#[derive(Debug, Clone)]
pub struct Track6D {
    pub id: TrackId,
    pub status: TrackStatus,
    pub x: [f64; 6],
    pub p: Mat<6, 6>,
    pub last_ts: MonotonicNs,
    pub age_frames: u32,
    pub hits_in_window: u8,
    pub consecutive_misses: u8,
    pub sprt_score: f64,
    pub last_mahalanobis_sq: f64,
    pub swap_risk: f32,
}
```

#### Five Essential Pure-Rust Mathematical Kernels in `tracker.rs`

1. **Stack Cholesky & SPD Inversion (`cholesky_spd<const N: usize>`, `invert_spd<const N: usize>`):**
   Factors any small $N \times N$ SPD innovation or covariance matrix $\mathbf{A} = \mathbf{L}\mathbf{L}^T$ in $N^3/3$ FLOPs (`< 80` FLOPs for $N = 6$), returning `Err(CoreError::Render(...))` immediately if any pivot $s \le 10^{-15}$ (preventing silent `NaN` propagation). Computes $\mathbf{S}^{-1}\boldsymbol{\nu}$ and $\mathbf{S}^{-1}\mathbf{H}\mathbf{P}$ directly via forward/backward triangular solves without explicit matrix inversion wherever possible.
2. **Exact Joseph-Form Covariance Update (`joseph_update<const N: usize, const M: usize>`):**
   Computes $\mathbf{A} = \mathbf{I}_N - \mathbf{K}\mathbf{H}$, then $\mathbf{P}_{k|k} = \mathbf{A}\mathbf{P}_{k|k-1}\mathbf{A}^T + \mathbf{K}\tilde{\mathbf{R}}\mathbf{K}^T$, followed by exact symmetrization $P_{ij} = P_{ji} = \frac{1}{2}(P_{ij} + P_{ji})$. By Proposition 2.1, every intermediate term is a positive-semidefinite Gram product, maintaining strict SPD stability even across $10^5$ mixed-scale updates!
3. **Angular Wrapping & Exact Observation Jacobians (`wrap_pi`, `predict_and_jacobian`):**
   Implements `wrap_pi(a) = (a + PI).rem_euclid(TAU) - PI` for all `MusicAzimuth` innovations, clamps horizontal denominator $\rho^2 \ge 0.0225\text{ m}^2$ ($\rho \ge 0.15\text{ m}$), and computes the exact coupled $2 \times 6$ `PassiveBistatic` Jacobian including the Fresnel ellipsoid curvature derivative $\partial f_D / \partial \mathbf{p}$ (§2.1).
4. **Exact $O(N^3)$ Kuhn–Munkres / Jonker–Volgenant Linear Assignment (`solve_hungarian_assignment`):**
   Given a rectangular $N_T \times (N_M + N_T)$ negative log-likelihood cost matrix (padded with zero-cost per-track miss columns and finite sentinel $C_{\max} = 10^9$ outside Mahalanobis gate $\gamma_G$), runs shortest-augmenting-path primal–dual optimization in ~90 lines of safe pure Rust using four `Vec<f64>`/`Vec<usize>` arrays (`u`, `v`, `p_col`, `way`)—guaranteed to return the exact global minimum assignment with zero external crates!
5. **Virtual Anchor RF-SLAM Auxiliary Solver (`RfSlamWallEstimator`):**
   Accepts a sequence of `(odometry_delta, los_range, specular_mpc_ranges, signal_bandwidth_hz)` tuples, checks Theorem 5.1's Rayleigh resolution guard ($\Delta d_{\min} \ge c / B$, flagging `UnresolvedMultipathWarning` cleanly for narrowband `20 MHz` Wi-Fi!), runs joint EKF-SLAM over `[rx_x, rx_y, (clk_bias), va_1..va_L]`, and extracts wall normal/offset pairs $(\hat{\mathbf{n}}_w, \hat{c}_w)$ plus $1\sigma$ uncertainty bands via Proposition 5.2's exact perpendicular-bisector formula.

### 6.3 Computational Complexity & Real-Time CPU Budget

Table 6.1 documents exact FLOP counts and expected single-threaded `--release` pure-Rust execution latency on a modern x86_64/ARM64 CPU, verifying that full multi-target, multi-modal robust tracking consumes **less than $0.1\%$ of a $60\text{ Hz}$ (`16.67 ms`) interactive desktop frame budget** alongside [`render3d.rs`](../../crates/seefi-core/src/render3d.rs) ([Monograph 14](14-zero-dep-software-3d-and-scientific-rendering.md)).

| Tracking Workload Component | Asymptotic Complexity | Concrete Operations (Typical SeeFi Frame) | Est. Pure-Rust `--release` Latency | Heap Allocations / Step |
|---|---|---|---:|---:|
| 6D CWNA / Singer Predict ($\mathbf{F}\mathbf{P}\mathbf{F}^T + \mathbf{Q}$) | $O(n_x^3)$ | `~450 FLOP` per track (`8 tracks` $= 3.6\text{ kFLOP}$) | `< 1.5 µs` | `0` (stack `Mat<6,6>`) |
| Mahalanobis Gating ($8 \text{ tracks} \times 12 \text{ obs}$, 2D/3D) | $O(N_T N_M n_z^3)$ | `~96 gates × ~120 FLOP` $= 11.5\text{ kFLOP}$ | `< 4.0 µs` | `0` |
| Exact Hungarian GNN Assignment ($N = 20$ padded) | $O(N^3)$ | `~8,000` scalar ops | `< 3.5 µs` | `0` (reused workspace) |
| Exact Cluster JPDA ($N_c \le 6$ crossing cluster) | $O(N_c!)$ bounded | `<= 720` feasible joint events | `< 18 µs` | `0` (bounded scratch) |
| Student-$t$ / Huber IRLS-EKF + Joseph Update (`3 iters`) | $O(I_{\text{irls}} n_x^2 n_z)$ | `~5.2 kFLOP` per track (`8 tracks` $= 41.6\text{ kFLOP}$) | `< 18 µs` | `0` (stack `Mat<6,6>`) |
| Joint EKF RF-SLAM ($L = 4$ wall VAs, $n_s = 12$ states) | $O(n_s^3)$ | `~14 kFLOP` per pose update | `< 6.0 µs` | `0` |
| **Total Full Multi-Modal Tracking Pipeline (`8 tracks`)** | — | **`~70–85 kFLOP / frame`** | **`< 45 µs` (`0.27%` of 60 Hz frame!)** | **`0` in hot loop** |

*Table 6.1: Exact computational budget of `crates/seefi-core/src/tracker.rs` in zero-dependency pure Rust (`--release`).*

### 6.4 Five Mandatory Automated Verification Gates (`seefi track-verify`)

Mirroring `seefi rti-verify`, `seefi localize-verify`, and `seefi holo-verify` ([spatial-3d-verification.md](../spatial-3d-verification.md)), `crates/seefi-core/src/tracker.rs` and the CLI subcommand `seefi track-verify` shall enforce **five deterministic automated verification gates** in `cargo test` and CI:

| Gate | Mathematical / Physical Property Verified | Deterministic Test Fixture & Quantitative Pass Criterion |
|---|---|---|
| **Gate 1 — Kinematic Exactness & Joseph SPD Stress** | Exact CWNA & small-$\beta$ Singer discretization (Theorems 1.1–1.2) + Joseph-form SPD preservation (Proposition 2.1) | (a) Analytical $\mathbf{Q}_{\text{S}}(\Delta t)$ matches high-order midpoint quadrature within $< 10^{-11}$ across $\alpha\Delta t \in [10^{-5}, 10]$; (b) `10,000`-step mixed-scale FTM ($\sigma = 10^{-4}\text{ m}$) + MUSIC ($\sigma = 0.5^\circ$) stress loop maintains $\|\mathbf{P} - \mathbf{P}^T\|_\infty < 10^{-14}$ and passes Cholesky at every single step (`0` SPD failures). |
| **Gate 2 — PCRLB Asymptotic Efficiency & NEES Consistency** | Exact Tichavský PCRLB optimality (Theorem 4.1) and zero covariance overconfidence | `200`-trial Monte Carlo on Mode 3 RTI (`10 Hz`, $\sigma_{2\text{D}} = 0.25\text{ m}$, $q = 0.05$) and Mode 4 FTM+MUSIC: steady-state empirical RMSE lies within $[0.95, 1.15] \times \text{PCRLB}$ (`0.1241 m` RTI; `0.1995 m` FTM+MUSIC) AND average Normalized Estimation Error Squared (NEES) lies strictly inside the two-sided $95\%$ $\chi^2$ acceptance interval! |
| **Gate 3 — Heavy-Tailed NLOS Multipath Rejection** | Huber-NLOS & Student-$t$ VB-EKF robustness vs. standard EKF divergence (Proposition 2.2, Table 2.2) | Inject `15%` asymmetric $\operatorname{Exp}(2.5\text{ m})$ FTM spikes + `15%` $\pm 25^\circ$ MUSIC glitches across canonical 5-anchor room: assert standard EKF degrades (`> 0.60 m` RMSE) while Student-$t$ VB-EKF and Huber-NLOS EKF maintain **`< 0.16 m` 2D RMSE** (`>= 4×` improvement) and flag outlier weights honestly. |
| **Gate 4 — Multi-Target GNN Association, $M/N$ Clutter & Crossing Swap Telemetry** | Exact $O(N^3)$ Hungarian optimality, `3/5` clutter suppression (Table 3.2), & behind-wall swap honesty (Proposition 3.1) | (a) Hungarian solver matches brute-force permutation optimum to `< 1e-12` on 100 random $6 \times 6$ cost matrices (including the $2 \times 2$ greedy-failure counterexample); (b) `500` frames of pure Poisson clutter ($\lambda_c = 0.02\text{ m}^{-2}$) produce **`0` false confirmed tracks** under `3/5` logic; (c) 2 crossing behind-wall tracks raise `swap_risk > 0.50` throughout Fresnel overlap and recover clean trajectories on exit. |
| **Gate 5 — Method-of-Images RF-SLAM Wall Recovery & Bandwidth Guard** | Virtual Anchor equivalence (Prop. 5.1), perpendicular-bisector wall mapping (Prop. 5.2), & Rayleigh bandwidth limit (Thm. 5.1) | Synthetic 12-pose walk inside `RtiRoomGeometry::default()` driven directly by `FresnelLinkModel` Method-of-Images geometry ($\sigma_r = 0.05\text{ m}$, single physical AP + 4 walls): (a) joint EKF-SLAM recovers all 4 unknown room wall offsets within **`< 0.08 m`** and beats LOS-only PEB by `>= 1.5×`; (b) configuring narrowband `20 MHz` Wi-Fi triggers `UnresolvedMultipathWarning` deterministically without hallucinating walls. |

*Table 6.2: Mandatory five-gate verification contract for `crates/seefi-core/src/tracker.rs` and `seefi track-verify`.*

### 6.5 Interactive 3D Trajectory & Uncertainty Overlay (`render3d.rs`)

Because `tracker.rs` produces clean `TrackSnapshot` records in the shared `RtiRoomGeometry` coordinate frame, its visual output overlays natively across **Modes 3, 4, and 5** inside [`render3d.rs`](../../crates/seefi-core/src/render3d.rs) ([Monograph 14](14-zero-dep-software-3d-and-scientific-rendering.md)) with zero extra rendering dependencies:
- **Faded Kinematic Breadcrumb Trail:** Last `4.0 s` of confirmed track positions drawn as depth-tested 3D polylines using the perceptually uniform `seefi-radio-light` / `seefi-mono` ramps ([Monograph 05](05-perceptual-visualization-and-rust-instrument.md)), smoothly fading older timestamps to convey velocity history without clutter.
- **Velocity Vector & Unclamped 95% Ellipsoid Wireframe:** Renders the instantaneous velocity arrow $\hat{\mathbf{v}}_k$ alongside the exact 95% posterior confidence ellipsoid (computed via `jacobi_sym` on the $3 \times 3$ position subblock of $\mathbf{P}_{k|k}$), automatically swelling visually during coasting frames or JPDA spread-of-innovations ambiguity!
- **Explicit Swap-Risk & Outlier Badges:** Whenever `swap_risk > 0.50`, overlapping track rails switch to dashed neutral strokes badged `ID AMBIGUOUS (CROSSING)`; whenever Huber/Student-$t$ downweights an NLOS range spike, the offending anchor ray renders dashed amber (`NLOS DOWNWEIGHTED`) so operators can *see* multipath rejection happening in real time!


---

## 7. Open Physics & Experimental Qualification Questions

Advancing `crates/seefi-core/src/tracker.rs` from deterministic synthetic verification (`seefi track-verify`) to physical multi-sensor bench captures requires answering four open experimental questions:

1. **Empirical NLOS Tail Calibration Across Real Residential Partitions:** Measuring actual FTM excess-delay histograms ($b_{\text{NLOS}}$) and KrakenSDR UCA bearing-error kurtosis across hollow drywall, brick, and metal-stud walls to validate whether Student-$t$ $\nu = 3.0$ or asymmetric Huber $(\delta_+ = 1.345, \delta_- = 2.50)$ achieves tighter empirical NEES calibration on real hardware.
2. **Inter-Modality Clock Alignment Without GPS:** Measuring host-arrival jitter and USB/UART buffering latency when fusing ESP32 RTI mesh serial streams ([`rti_ingest.rs`](../../crates/seefi-core/src/rti_ingest.rs)), Linux `iw` 802.11mc FTM timestamps, and KrakenSDR covariance frames onto a single [`MonotonicNs`](../../crates/seefi-core/src/units.rs) timeline, and evaluating out-of-sequence measurement (OOSM) retrodiction vs. quarantine.
3. **Behind-Wall Crossing Calibration with Non-Human Mechanical Fixtures:** Validating Proposition 3.1's `swap_risk` metric empirically using two independent motorized conducting-cylinder carriages ([Monograph 07](07-electromagnetism-scattering-and-noise-physics.md)) traversing crossing rails behind an interior drywall partition under Mode 3 RTI and Mode 7 passive bistatic Doppler.
4. **Wideband Wi-Fi 7 (`320 MHz`) vs. IEEE 802.15.4z UWB Virtual Anchor Visibility:** Quantifying how many first-order room walls remain consistently specular in furnished residential rooms (amid DMC clutter and 2nd-order corner bounces) across `160 MHz`, `320 MHz`, and `500 MHz` UWB captures.

---

## 8. References

### State-Space Tracking, Discretization & Numerical Filtering
1. **Bar-Shalom, Y., & Li, X. R. (1995).** *Multitarget-Multisensor Tracking: Principles and Techniques.* YBS Publishing.
2. **Bar-Shalom, Y., Li, X. R., & Kirubarajan, T. (2001).** *Estimation with Applications to Tracking and Navigation: Theory, Algorithms and Software.* Wiley.
3. **Bar-Shalom, Y., Willett, P. K., & Tian, X. (2011).** *Tracking and Data Fusion: A Handbook of Algorithms.* YBS Publishing.
4. **Bierman, G. J. (1977).** *Factorization Methods for Discrete Sequential Estimation.* Academic Press.
5. **Blom, H. A. P., & Bar-Shalom, Y. (1988).** The interacting multiple model algorithm for systems with Markovian switching coefficients. *IEEE Transactions on Automatic Control*, 33(8), 780–783.
6. **Bucy, R. S., & Joseph, P. D. (1968).** *Filtering for Stochastic Processes with Applications to Guidance.* Interscience Publishers.
7. **Kalman, R. E. (1960).** A new approach to linear filtering and prediction problems. *Transactions of the ASME—Journal of Basic Engineering*, 82(1), 35–45.
8. **Singer, R. A. (1970).** Estimating optimal tracking filter performance for manned maneuvering targets. *IEEE Transactions on Aerospace and Electronic Systems*, AES-6(4), 473–483.
9. **Van Loan, C. F. (1978).** Computing integrals involving the matrix exponential. *IEEE Transactions on Automatic Control*, 23(3), 395–404.

### Nonlinear Filtering, Particle Filters & Robust Heavy-Tailed Estimation
10. **Arulampalam, M. S., Maskell, S., Gordon, N., & Clapp, T. (2002).** A tutorial on particle filters for online nonlinear/non-Gaussian Bayesian tracking. *IEEE Transactions on Signal Processing*, 50(2), 174–188.
11. **Doucet, A., de Freitas, N., Murphy, K., & Russell, S. (2000).** Rao-Blackwellised particle filtering for dynamic Bayesian networks. *Proceedings of the 16th Conference on Uncertainty in Artificial Intelligence (UAI)*, 176–183.
12. **Gandhi, M. A., & Mili, L. (2010).** Robust Kalman filter based on a generalized maximum-likelihood-type estimator. *IEEE Transactions on Signal Processing*, 58(5), 2509–2520.
13. **Gordon, N. J., Salmond, D. J., & Smith, A. F. M. (1993).** Novel approach to nonlinear/non-Gaussian Bayesian state estimation. *IEE Proceedings F (Radar and Signal Processing)*, 140(2), 107–113.
14. **Huang, Y., Zhang, Y., Li, N., Wu, Z., & Chambers, J. A. (2017).** A novel robust Student's $t$-based Kalman filter. *IEEE Transactions on Aerospace and Electronic Systems*, 53(3), 1545–1554.
15. **Huber, P. J. (1964).** Robust estimation of a location parameter. *Annals of Mathematical Statistics*, 35(1), 73–101.
16. **Julier, S. J., & Uhlmann, J. K. (1997).** New extension of the Kalman filter to nonlinear systems. *Proceedings of SPIE*, 3068, 182–193.
17. **Julier, S. J., & Uhlmann, J. K. (2004).** Unscented filtering and nonlinear estimation. *Proceedings of the IEEE*, 92(3), 401–422.
18. **Roth, M., Özkan, E., & Gustafsson, F. (2013).** A Student's $t$ filter for heavy tailed process and measurement noise. *Proceedings of IEEE ICASSP*, 5770–5774.
19. **Wan, E. A., & van der Merwe, R. (2000).** The unscented Kalman filter for nonlinear estimation. *Proceedings of IEEE AS-SPCC*, 153–158.

### Multi-Target Data Association, Gating & Posterior Cramér–Rao Bounds
20. **Blackman, S. S. (2004).** Multiple hypothesis tracking for multiple target tracking. *IEEE Aerospace and Electronic Systems Magazine*, 19(1), 5–18.
21. **Fitzgerald, R. J. (1985).** Track biases and coalescence with probabilistic data association. *IEEE Transactions on Aerospace and Electronic Systems*, AES-21(6), 822–825.
22. **Fortmann, T. E., Bar-Shalom, Y., & Scheffe, M. (1983).** Sonar tracking of multiple targets using joint probabilistic data association. *IEEE Journal of Oceanic Engineering*, 8(3), 173–184.
23. **Hernandez, M. L., Farina, A., & Ristic, B. (2006).** PCRLB for tracking in cluttered environments: Measurement sequence conditioning approach. *IEEE Transactions on Aerospace and Electronic Systems*, 42(2), 680–704.
24. **Jonker, R., & Volgenant, A. (1987).** A shortest augmenting path algorithm for dense and sparse linear assignment problems. *Computing*, 38(4), 325–340.
25. **Kalata, P. R. (1984).** The tracking index: A generalized parameter for $\alpha\text{--}\beta$ and $\alpha\text{--}\beta\text{--}\gamma$ target trackers. *IEEE Transactions on Aerospace and Electronic Systems*, AES-20(2), 174–182.
26. **Kuhn, H. W. (1955).** The Hungarian method for the assignment problem. *Naval Research Logistics Quarterly*, 2(1–2), 83–97.
27. **Sinopoli, B., Schenato, L., Franceschetti, M., Poolla, K., Jordan, M. I., & Sastry, S. S. (2004).** Kalman filtering with intermittent observations. *IEEE Transactions on Automatic Control*, 49(9), 1453–1464.
28. **Tichavský, P., Muravchik, C. H., & Nehorai, A. (1998).** Posterior Cramér–Rao bounds for discrete-time nonlinear filtering. *IEEE Transactions on Signal Processing*, 46(5), 1386–1396.

### Multipath-Assisted RF-SLAM & Indoor Propagation Models
29. **Gentner, C., Jost, T., Wang, W., Zhang, S., Dammann, A., & Fiebig, U.-C. (2016)** — Multipath-assisted positioning using simultaneous localization and mapping (Channel-SLAM), *IEEE Trans. Wireless Commun.*, 15(9).
30. **Gudmundson, M. (1991)** — Spatial autocorrelation model for indoor/cellular shadow fading, *Electronics Letters*, 27(23).
31. **Leitinger, E., Meissner, P., Rüdisser, C., Dumphart, G., & Witrisal, K. (2015)** — Evaluation of position-related information (EFIM) in multipath components for indoor positioning, *IEEE J. Sel. Areas Commun.*, 33(11).
32. **Leitinger, E., Meyer, F., Hlawatsch, F., Witrisal, K., Tufvesson, F., & Win, M. Z. (2019)** — Belief-propagation algorithm for multipath-based simultaneous localization and mapping (BP-SLAM), *IEEE Trans. Wireless Commun.*, 18(12).
33. **Meissner, P., Leitinger, E., & Witrisal, K. (2014)** — UWB for robust indoor tracking: Weighting of multipath components for efficient estimation, *IEEE Wireless Commun. Lett.*, 3(5).
34. **Qi, Y., Kobayashi, H., & Suda, H. (2006)** — Fundamental limits and analysis of wireless geolocation in non-line-of-sight environments, *IEEE Trans. Wireless Commun.*, 5(3).
35. **Witrisal, K., Meissner, P., Leitinger, E., Shen, Y., Gustafson, C., Tufvesson, F., Haneda, K., Dardari, D., Molisch, A. F., Conti, A., & Win, M. Z. (2016)** — High-accuracy localization for assisted living using multipath-assisted UWB positioning, *IEEE Signal Process. Mag.*, 33(2).
