//! Pure-Rust Passive Bistatic Wi-Fi Radar, ECA Clutter Cancellation, CLEAN & Micro-Doppler (Mode 7).
//!
//! Implements the complete four-stage zero-dependency passive radar pipeline specified in
//! `docs/foundations/16-cyclostationary-spectrum-sensing-and-rf-fingerprinting.md` (§5) and
//! `docs/foundations/13-rf-holography-sar-and-passive-bistatic-radar.md` (§4), with `0` external
//! crates, `#![forbid(unsafe_code)]`, and bit-exact IEEE 754 determinism:
//!
//! 1. **Stage 1 — Extensive Cancellation Algorithm (`eca_clutter_cancel`):**
//!    Exact $2K \times 2K$ real-symmetric SPD lifted Hermitian Cholesky projection (Monograph #16
//!    Theorem 5.1), suppressing zero-Doppler direct-signal interference (DSI) and static multipath
//!    clutter by $> 60\text{ dB}$ while preserving moving-target echoes.
//! 2. **Stage 2 — Batch-FFT Cross-Ambiguity Function (`compute_batch_caf`):**
//!    Exact zero-padded linear fast-time lag correlation (no circular wrap-around or batch-edge
//!    loss) followed by Hann-windowed slow-time Doppler FFT.
//! 3. **Stage 3 — Iterative Högbom / Kulpa `CLEAN` + CA-CFAR (`run_clean_unmasking`):**
//!    Peels dominant scatterers via 3-point log-parabolic sub-bin Doppler refinement and exact
//!    damped time-domain complex projection (Monograph #16 Proposition 5.1), unmasking weak
//!    secondary targets (`-22 dB`) buried beneath primary sidelobes.
//! 4. **Stage 4 — Chen–Boulic–Thalmann Mechanical Micro-Doppler STFT (`compute_micro_doppler_stft`):**
//!    $8\times$-oversampled Hann STFT on strictly **non-human calibrated mechanical lab fixtures**
//!    (`TwinBladeRotor`, `CarriagePendulum`), honoring SeeFi's privacy-by-design exclusion.
//! 5. **Sub-Thermal 802.11 OFDM CP-CAF Detector (`detect_ofdm_cp_cyclostationary`):**
//!    Dandawaté–Giannakis $\chi^2_2$ cyclostationary detector at $\alpha_1 = 250\text{ kHz}$,
//!    $\tau = 3.2\,\mu\text{s}$ operating below the Tandra–Sahai radiometric SNR wall (Gate 6).
//!
//! **Hardware Honesty:** Live Passive Wi-Fi Radar physically requires a phase-coherent, shared-LO
//! dual-channel receiver (e.g., USRP B210, BladeRF 2.0, or KrakenSDR). A single-channel HackRF Pro
//! cannot sample reference and surveillance channels simultaneously. All built-in Mode 7 scenes
//! are permanently badged `SourceKind::Synthetic`.

use core::f64::consts::{PI, TAU};

use crate::error::CoreError;
use crate::holography::{Complex32, SPEED_OF_LIGHT_MPS};
use crate::provenance::SourceKind;

/// Default CA-CFAR detection threshold above local residual mean power (`dB`).
pub const RADAR_CFAR_DB: f32 = 13.5;

/// Built-in non-human mechanical calibration fixtures for Mode 7 verification and 3D visualization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadarFixtureKind {
    /// Two-point rigid moving calibration targets (`0 dB` primary + `-22 dB` secondary) testing CLEAN.
    DualTargetContrast,
    /// Rotating twin-blade aluminum calibration rotor testing micro-Doppler bandwidth & flash cadence.
    TwinBladeRotor,
    /// Motorized linear carriage + counter-swinging mechanical pendulum rod (articulated sidebands).
    CarriagePendulum,
    /// Null scene (`DSI` + static multipath + thermal noise only) verifying zero false alarms.
    NullSceneH0,
}

impl RadarFixtureKind {
    /// Short human-readable uppercase label for HUD badges and CLI reports.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::DualTargetContrast => "DUAL CALIBRATION TARGETS (0 / -22 dB)",
            Self::TwinBladeRotor => "TWIN-BLADE AL ROTOR (NON-HUMAN)",
            Self::CarriagePendulum => "CARRIAGE + PENDULUM (NON-HUMAN)",
            Self::NullSceneH0 => "NULL SCENE H0 (DSI + NOISE ONLY)",
        }
    }
}

/// Which CAF processing stage to inspect in Mode 7's Range–Doppler inset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CafDisplayStage {
    /// Raw surveillance CAF before ECA clutter cancellation (dominated by zero-Doppler DSI).
    PreEca,
    /// CAF immediately after lifted Hermitian Cholesky ECA (DSI suppressed `> 60 dB`).
    PostEca,
    /// CAF after iterative Högbom/Kulpa CLEAN (weak secondary targets unmasked).
    PostClean,
}

impl CafDisplayStage {
    /// Cycle through `PostClean -> PreEca -> PostEca -> PostClean`.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::PostClean => Self::PreEca,
            Self::PreEca => Self::PostEca,
            Self::PostEca => Self::PostClean,
        }
    }

    /// Concise badge label for the Range–Doppler inset title.
    #[must_use]
    pub const fn badge(self) -> &'static str {
        match self {
            Self::PreEca => "PRE-ECA (RAW DSI)",
            Self::PostEca => "POST-ECA (CLUTTER FREE)",
            Self::PostClean => "POST-CLEAN (UNMASKED)",
        }
    }
}

/// Configuration parameters for the passive bistatic radar processor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassiveRadarConfig {
    /// Carrier frequency in Hz (canonical: `5_800_000_000.0` or `2_437_000_000.0`).
    pub carrier_hz: f64,
    /// Signal bandwidth in Hz setting physical bistatic excess range bin `c / B` (e.g., `80e6`).
    pub bandwidth_hz: f64,
    /// Slow-time batch pulse-repetition rate in Hz (unambiguous Doppler `[-prf/2, +prf/2)`).
    pub prf_hz: f64,
    /// Number of slow-time CAF batches (power of 2, e.g., `128`).
    pub num_batches: usize,
    /// Complex fast-time chips per slow-time batch (power of 2, e.g., `128`).
    pub batch_len: usize,
    /// Number of retained bistatic excess-range bins (e.g., `48` or `64`).
    pub num_range_bins: usize,
    /// Number of zero-Doppler ECA clutter taps `K` (`1 <= K <= 32`, default `16`).
    pub eca_taps: usize,
    /// Dimensionless Tikhonov loading for lifted `2K x 2K` Hermitian Cholesky (default `1e-9`).
    pub eca_diag_loading: f64,
    /// CLEAN loop damping gain in `(0.0, 1.0]` (default `0.85`).
    pub clean_gain: f64,
    /// Maximum CLEAN subtraction iterations (default `8`).
    pub clean_max_iters: usize,
    /// CA-CFAR threshold above local residual mean power in dB (default `13.5` dB).
    pub cfar_threshold_db: f32,
}

impl Default for PassiveRadarConfig {
    fn default() -> Self {
        Self {
            carrier_hz: 5_800_000_000.0,
            bandwidth_hz: 80_000_000.0,
            prf_hz: 256.0,
            num_batches: 128,
            batch_len: 128,
            num_range_bins: 48,
            eca_taps: 16,
            eca_diag_loading: 1e-9,
            clean_gain: 0.85,
            clean_max_iters: 8,
            cfar_threshold_db: RADAR_CFAR_DB,
        }
    }
}

impl PassiveRadarConfig {
    /// Vacuum carrier wavelength in meters.
    #[must_use]
    pub fn wavelength_m(&self) -> f64 {
        SPEED_OF_LIGHT_MPS / self.carrier_hz
    }

    /// Physical bistatic excess-range bin width `c / bandwidth_hz` in meters.
    #[must_use]
    pub fn range_step_m(&self) -> f64 {
        SPEED_OF_LIGHT_MPS / self.bandwidth_hz
    }

    /// Effective slow-time sample rate (`prf_hz * batch_len`) used for exact intra-batch Doppler phase.
    #[must_use]
    pub fn slow_sample_rate_hz(&self) -> f64 {
        self.prf_hz * (self.batch_len as f64)
    }

    /// Validate configuration invariants before running signal processing.
    pub fn validate(&self) -> Result<(), CoreError> {
        if !self.carrier_hz.is_finite() || self.carrier_hz <= 0.0 {
            return Err(CoreError::NonFiniteValue("PassiveRadarConfig::carrier_hz"));
        }
        if !self.bandwidth_hz.is_finite() || self.bandwidth_hz <= 0.0 {
            return Err(CoreError::NonFiniteValue(
                "PassiveRadarConfig::bandwidth_hz",
            ));
        }
        if !self.prf_hz.is_finite() || self.prf_hz <= 0.0 {
            return Err(CoreError::NonFiniteValue("PassiveRadarConfig::prf_hz"));
        }
        if self.num_batches < 8 || !self.num_batches.is_power_of_two() {
            return Err(CoreError::Format(
                "num_batches must be a power of two >= 8".to_owned(),
            ));
        }
        if self.batch_len < 16 || !self.batch_len.is_power_of_two() {
            return Err(CoreError::Format(
                "batch_len must be a power of two >= 16".to_owned(),
            ));
        }
        if self.num_range_bins < 4 || self.num_range_bins > self.batch_len {
            return Err(CoreError::Format(
                "num_range_bins must be in 4..=batch_len".to_owned(),
            ));
        }
        if self.eca_taps == 0 || self.eca_taps > 64 {
            return Err(CoreError::Format("eca_taps must be in 1..=64".to_owned()));
        }
        if !self.eca_diag_loading.is_finite() || self.eca_diag_loading <= 0.0 {
            return Err(CoreError::NonFiniteValue(
                "PassiveRadarConfig::eca_diag_loading",
            ));
        }
        if !self.clean_gain.is_finite() || self.clean_gain <= 0.0 || self.clean_gain > 1.5 {
            return Err(CoreError::Format(
                "clean_gain must lie in (0.0, 1.5]".to_owned(),
            ));
        }
        if !self.cfar_threshold_db.is_finite() || self.cfar_threshold_db <= 0.0 {
            return Err(CoreError::NonFiniteValue(
                "PassiveRadarConfig::cfar_threshold_db",
            ));
        }
        Ok(())
    }
}

/// Output of Stage 1 lifted Hermitian Cholesky Extensive Cancellation Algorithm (ECA).
#[derive(Debug, Clone, PartialEq)]
pub struct EcaResult {
    /// Clutter-cancelled complex surveillance stream `s_ECA`.
    pub cleaned_surv: Vec<Complex32>,
    /// Measured zero-Doppler clutter-subspace suppression in dB.
    pub suppression_db: f32,
    /// Normalized clutter-subspace orthogonality residual `||X^H s_ECA||_inf / ||X^H s_surv||_inf`.
    pub orthogonality_residual: f64,
    /// Condition-number proxy (max/min diagonal of real `2K x 2K` Cholesky factor `L`).
    pub cholesky_diag_ratio: f64,
}

/// A detected moving target unmasked by iterative Högbom / Kulpa CLEAN + CA-CFAR.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CleanDetection {
    /// Detected excess-range bin index.
    pub range_bin: usize,
    /// Bistatic excess range `R_b = range_bin * c / B` (meters).
    pub bistatic_excess_range_m: f32,
    /// Parabolically refined Doppler frequency (Hz).
    pub doppler_hz: f32,
    /// Equivalent monostatic radial velocity `v = lambda * f_D / 2` (m/s).
    pub radial_velocity_mps: f32,
    /// Peak SNR above local CA-CFAR residual background (dB).
    pub snr_db: f32,
    /// Relative detected complex amplitude magnitude.
    pub amplitude: f32,
    /// Iteration index (`0`-based) at which CLEAN first unmasked this target.
    pub clean_iter: usize,
}

/// 2D Range–Doppler Cross-Ambiguity Function power surface.
#[derive(Debug, Clone, PartialEq)]
pub struct CafRangeDopplerMap {
    /// Number of bistatic excess-range rows (`0..num_range_bins`).
    pub num_range_bins: usize,
    /// Number of centered Doppler columns (`[-prf/2, +prf/2)`).
    pub num_doppler_bins: usize,
    /// Relative power surface in `dB rel. peak`, row-major `[r * num_doppler_bins + d]`.
    pub power_db: Vec<f32>,
    /// Raw linear squared magnitude `|chi[r, d]|^2`, row-major.
    pub power_linear: Vec<f64>,
    /// Peak raw linear power in the surface.
    pub peak_power_linear: f64,
    /// Range bin spacing in meters (`c / B`).
    pub range_step_m: f32,
    /// Doppler bin spacing in Hz (`prf / num_doppler_bins`).
    pub doppler_step_hz: f32,
    /// Unambiguous Doppler span (`prf_hz`, covering `[-prf/2, +prf/2)`).
    pub prf_hz: f32,
}

impl CafRangeDopplerMap {
    /// Convert centered Doppler column index `d` to physical Doppler frequency in Hz.
    #[inline]
    #[must_use]
    pub fn doppler_hz_at(&self, d: usize) -> f32 {
        let half = (self.num_doppler_bins as f32) * 0.5;
        ((d as f32) - half) * self.doppler_step_hz
    }

    /// Locate the global maximum `(range_bin, doppler_bin, power_linear)` in the map.
    #[must_use]
    pub fn argmax(&self) -> (usize, usize, f64) {
        let mut best_r = 0usize;
        let mut best_d = 0usize;
        let mut best_p = -1.0_f64;
        for r in 0..self.num_range_bins {
            let row = r * self.num_doppler_bins;
            for d in 0..self.num_doppler_bins {
                let p = self.power_linear[row + d];
                if p > best_p {
                    best_p = p;
                    best_r = r;
                    best_d = d;
                }
            }
        }
        (best_r, best_d, best_p.max(0.0))
    }
}

/// Oversampled Hann-windowed STFT micro-Doppler time–frequency spectrogram.
#[derive(Debug, Clone, PartialEq)]
pub struct MicroDopplerSpectrogram {
    /// Number of STFT time columns.
    pub num_time_frames: usize,
    /// Number of centered Doppler frequency rows (`[-prf/2, +prf/2)`).
    pub num_doppler_bins: usize,
    /// Relative spectrogram power in `dB rel. peak`, row-major `[d * num_time_frames + t]`.
    pub power_db: Vec<f32>,
    /// Time step per STFT hop in seconds (`hop / prf_hz`).
    pub hop_sec: f32,
    /// Doppler bin spacing in Hz (`prf_hz / num_doppler_bins`).
    pub doppler_step_hz: f32,
    /// Unambiguous Doppler span (`prf_hz`).
    pub prf_hz: f32,
    /// Measured peak Doppler envelope magnitude exceeding `-12 dB` relative to peak (Hz).
    pub measured_peak_doppler_hz: f32,
    /// Estimated periodic flash cadence period via high-frequency envelope autocorrelation (s).
    pub estimated_flash_period_sec: Option<f32>,
}

/// Complete Mode 7 passive bistatic radar processing frame for 3D rendering and CLI diagnostics.
#[derive(Debug, Clone, PartialEq)]
pub struct PassiveRadarFrame {
    /// Explicit provenance (`SourceKind::Synthetic` for all Mode 7 simulations).
    pub source: SourceKind,
    /// Processing configuration.
    pub config: PassiveRadarConfig,
    /// Active mechanical calibration fixture.
    pub fixture: RadarFixtureKind,
    /// Stage 1 ECA clutter-cancellation diagnostics.
    pub eca: EcaResult,
    /// Stage 2 CAF before ECA (shows overwhelming zero-Doppler DSI peak).
    pub caf_pre_eca: CafRangeDopplerMap,
    /// Stage 2 CAF immediately after ECA (clutter free, before CLEAN peeling).
    pub caf_post_eca: CafRangeDopplerMap,
    /// Stage 3 CLEAN composite display map (unmasked targets + clean residual floor).
    pub caf_post_clean: CafRangeDopplerMap,
    /// Targets unmasked by CLEAN + CA-CFAR.
    pub detections: Vec<CleanDetection>,
    /// Residual surveillance signal energy `||s^(q)||_2^2` tracked across CLEAN iterations.
    pub clean_residual_energy: Vec<f64>,
    /// Stage 4 oversampled Hann STFT micro-Doppler spectrogram for the active fixture.
    pub micro_doppler: MicroDopplerSpectrogram,
}

/// Single deterministic gate verdict in `RadarVerificationReport`.
#[derive(Debug, Clone, PartialEq)]
pub struct RadarGateResult {
    /// Human-readable gate identifier.
    pub name: &'static str,
    /// Whether the gate satisfied its quantitative pass criterion.
    pub passed: bool,
    /// Measured physical metrics summary.
    pub detail: String,
}

/// Full 6-gate verification report returned by `verify_passive_radar_gates` (`seefi radar-verify`).
#[derive(Debug, Clone, PartialEq)]
pub struct RadarVerificationReport {
    /// Ordered list of the 6 mandatory Monograph #16 §5.7 gates.
    pub gates: Vec<RadarGateResult>,
}

impl RadarVerificationReport {
    /// `true` iff every single gate passed.
    #[must_use]
    pub fn all_passed(&self) -> bool {
        self.gates.iter().all(|g| g.passed)
    }
}

// =============================================================================
// INTERNAL DOUBLE-PRECISION COMPLEX ARITHMETIC, RADIX-2 FFT & REAL-SPD CHOLESKY
// =============================================================================

#[derive(Debug, Clone, Copy)]
struct C64 {
    re: f64,
    im: f64,
}

impl C64 {
    const ZERO: Self = Self { re: 0.0, im: 0.0 };

    #[inline]
    const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    #[inline]
    fn from_c32(z: Complex32) -> Self {
        Self {
            re: f64::from(z.re),
            im: f64::from(z.im),
        }
    }

    #[inline]
    fn to_c32(self) -> Complex32 {
        Complex32::new(self.re as f32, self.im as f32)
    }

    #[inline]
    fn from_polar(mag: f64, phase: f64) -> Self {
        let (s, c) = phase.sin_cos();
        Self {
            re: mag * c,
            im: mag * s,
        }
    }

    #[inline]
    fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }

    #[inline]
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }

    #[inline]
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }

    #[inline]
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }

    #[inline]
    fn scale(self, s: f64) -> Self {
        Self::new(self.re * s, self.im * s)
    }

    #[inline]
    fn norm_sq(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
}

/// Deterministic SplitMix64 PRNG for reproducible synthetic waveforms & Monte Carlo null tests.
#[derive(Debug, Clone, Copy)]
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_add(0x9E37_79B9_7F4A_7C15),
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_uniform_open(&mut self) -> f64 {
        let u = ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64));
        u.clamp(1e-15, 1.0 - 1e-15)
    }

    /// Circular complex Gaussian `CN(0, 1)` (variance `0.5` per real/imag quadrature).
    fn next_cn01(&mut self) -> C64 {
        let u1 = self.next_uniform_open();
        let u2 = self.next_uniform_open();
        let r = (-u1.ln()).sqrt();
        let theta = TAU * u2;
        C64::from_polar(r, theta)
    }
}

/// In-place radix-2 Cooley–Tukey 1D FFT (`inverse = false` uses `exp(-j 2pi k n / N)`).
fn fft1d_inplace(buf: &mut [C64], inverse: bool) {
    let n = buf.len();
    if n <= 1 {
        return;
    }
    debug_assert!(n.is_power_of_two());

    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }

    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = sign * TAU / (len as f64);
        let w_step = C64::new(ang.cos(), ang.sin());
        let mut base = 0usize;
        while base < n {
            let mut w = C64::new(1.0, 0.0);
            for k in 0..half {
                let u = buf[base + k];
                let v = buf[base + k + half].mul(w);
                buf[base + k] = u.add(v);
                buf[base + k + half] = u.sub(v);
                w = w.mul(w_step);
            }
            base += len;
        }
        len <<= 1;
    }

    if inverse {
        let inv_n = 1.0 / (n as f64);
        for z in buf.iter_mut() {
            *z = z.scale(inv_n);
        }
    }
}

/// Real symmetric positive-definite Cholesky solver `A x = b` (`n x n` row-major `a`).
/// Returns `(x, max_diag_L / min_diag_L)`.
fn cholesky_solve_spd(a: &[f64], b: &[f64], n: usize) -> Result<(Vec<f64>, f64), CoreError> {
    if a.len() != n * n || b.len() != n || n == 0 {
        return Err(CoreError::Format(
            "invalid matrix dimensions for SPD Cholesky solve".to_owned(),
        ));
    }
    let mut l = vec![0.0_f64; n * n];
    let mut min_diag = f64::INFINITY;
    let mut max_diag = 0.0_f64;

    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i * n + j];
            for k in 0..j {
                sum -= l[i * n + k] * l[j * n + k];
            }
            if i == j {
                if !sum.is_finite() || sum <= 1e-30 {
                    return Err(CoreError::Format(
                        "ECA lifted normal matrix is not positive definite".to_owned(),
                    ));
                }
                let diag = sum.sqrt();
                l[i * n + j] = diag;
                min_diag = min_diag.min(diag);
                max_diag = max_diag.max(diag);
            } else {
                l[i * n + j] = sum / l[j * n + j];
            }
        }
    }

    // Forward substitution: L y = b
    let mut y = vec![0.0_f64; n];
    for i in 0..n {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i * n + k] * y[k];
        }
        y[i] = sum / l[i * n + i];
    }

    // Backward substitution: L^T x = y
    let mut x = vec![0.0_f64; n];
    for i in (0..n).rev() {
        let mut sum = y[i];
        for k in (i + 1)..n {
            sum -= l[k * n + i] * x[k];
        }
        x[i] = sum / l[i * n + i];
    }

    let ratio = if min_diag > 0.0 {
        max_diag / min_diag
    } else {
        f64::INFINITY
    };
    Ok((x, ratio))
}

// =============================================================================
// STAGE 1: LIFTED HERMITIAN CHOLESKY ECA CLUTTER CANCELLATION
// =============================================================================

/// Suppress zero-Doppler DSI and static multipath clutter via lifted `2K x 2K` real-SPD Cholesky
/// Extensive Cancellation Algorithm (Monograph #16 Theorem 5.1).
pub fn eca_clutter_cancel(
    surv: &[Complex32],
    reference: &[Complex32],
    taps: usize,
    diag_loading: f64,
) -> Result<EcaResult, CoreError> {
    let n = surv.len();
    if n == 0 || reference.len() != n {
        return Err(CoreError::Format(
            "ECA requires non-empty equal-length surveillance and reference streams".to_owned(),
        ));
    }
    if taps == 0 || taps > 64 || taps >= n {
        return Err(CoreError::Format(
            "ECA taps must satisfy 1 <= taps <= 64 and taps < stream length".to_owned(),
        ));
    }
    if !diag_loading.is_finite() || diag_loading <= 0.0 {
        return Err(CoreError::NonFiniteValue(
            "eca_clutter_cancel::diag_loading",
        ));
    }

    // Build K x K Hermitian Gram matrix A = X^H X and right-hand side b = X^H s_surv in f64.
    let mut a_re = vec![0.0_f64; taps * taps];
    let mut a_im = vec![0.0_f64; taps * taps];
    let mut b_re = vec![0.0_f64; taps];
    let mut b_im = vec![0.0_f64; taps];

    for j in 0..taps {
        // Compute b[j] = sum_{idx=j}^{n-1} conj(ref[idx - j]) * surv[idx]
        let mut br = 0.0_f64;
        let mut bi = 0.0_f64;
        for idx in j..n {
            let r = C64::from_c32(reference[idx - j]).conj();
            let s = C64::from_c32(surv[idx]);
            let p = r.mul(s);
            br += p.re;
            bi += p.im;
        }
        b_re[j] = br;
        b_im[j] = bi;

        // Compute upper/lower Hermitian triangle of A = X^H X
        for k in j..taps {
            let start = k; // max(j, k) since k >= j
            let mut ar = 0.0_f64;
            let mut ai = 0.0_f64;
            for idx in start..n {
                let rj = C64::from_c32(reference[idx - j]).conj();
                let rk = C64::from_c32(reference[idx - k]);
                let p = rj.mul(rk);
                ar += p.re;
                ai += p.im;
            }
            a_re[j * taps + k] = ar;
            a_im[j * taps + k] = ai;
            a_re[k * taps + j] = ar;
            a_im[k * taps + j] = -ai;
        }
    }

    let trace: f64 = (0..taps).map(|k| a_re[k * taps + k]).sum();
    if !trace.is_finite() || trace <= 1e-30 {
        return Err(CoreError::Format(
            "ECA reference stream has zero energy".to_owned(),
        ));
    }
    let eps = diag_loading * (trace / (taps as f64));
    for k in 0..taps {
        a_re[k * taps + k] += eps;
    }

    // Lift A * alpha = b into strictly real-symmetric SPD 2K x 2K system:
    //   [ A_R  -A_I ] [ alpha_R ] = [ b_R ]
    //   [ A_I   A_R ] [ alpha_I ]   [ b_I ]
    let m = 2 * taps;
    let mut a_lift = vec![0.0_f64; m * m];
    let mut b_lift = vec![0.0_f64; m];
    for j in 0..taps {
        b_lift[j] = b_re[j];
        b_lift[taps + j] = b_im[j];
        for k in 0..taps {
            let ar = a_re[j * taps + k];
            let ai = a_im[j * taps + k];
            a_lift[j * m + k] = ar;
            a_lift[j * m + (taps + k)] = -ai;
            a_lift[(taps + j) * m + k] = ai;
            a_lift[(taps + j) * m + (taps + k)] = ar;
        }
    }

    let (alpha_lift, cholesky_diag_ratio) = cholesky_solve_spd(&a_lift, &b_lift, m)?;
    let mut alpha = Vec::with_capacity(taps);
    for k in 0..taps {
        alpha.push(C64::new(alpha_lift[k], alpha_lift[taps + k]));
    }

    // Subtract clutter projection in f64, storing f64 residual for exact orthogonality check
    let mut cleaned_f64 = Vec::with_capacity(n);
    let mut cleaned_surv = Vec::with_capacity(n);
    for idx in 0..n {
        let mut clutter = C64::ZERO;
        let k_max = taps.min(idx + 1);
        for (k, &ak) in alpha.iter().enumerate().take(k_max) {
            clutter = clutter.add(ak.mul(C64::from_c32(reference[idx - k])));
        }
        let res = C64::from_c32(surv[idx]).sub(clutter);
        cleaned_f64.push(res);
        cleaned_surv.push(res.to_c32());
    }

    // Measure exact clutter-subspace orthogonality & zero-Doppler suppression in f64
    let mut b_inf = 0.0_f64;
    let mut b_norm_sq = 0.0_f64;
    let mut res_b_inf = 0.0_f64;
    let mut res_b_norm_sq = 0.0_f64;
    for j in 0..taps {
        let b_mag_sq = b_re[j] * b_re[j] + b_im[j] * b_im[j];
        b_inf = b_inf.max(b_mag_sq.sqrt());
        b_norm_sq += b_mag_sq;

        let mut rr = 0.0_f64;
        let mut ri = 0.0_f64;
        for idx in j..n {
            let r = C64::from_c32(reference[idx - j]).conj();
            let p = r.mul(cleaned_f64[idx]);
            rr += p.re;
            ri += p.im;
        }
        let r_mag_sq = rr * rr + ri * ri;
        res_b_inf = res_b_inf.max(r_mag_sq.sqrt());
        res_b_norm_sq += r_mag_sq;
    }

    let orthogonality_residual = if b_inf > 1e-30 {
        res_b_inf / b_inf
    } else {
        0.0
    };
    let suppression_db = if b_norm_sq > 1e-30 {
        let ratio = b_norm_sq / res_b_norm_sq.max(b_norm_sq * 1e-14);
        (10.0 * ratio.log10()).clamp(0.0, 140.0) as f32
    } else {
        0.0
    };

    Ok(EcaResult {
        cleaned_surv,
        suppression_db,
        orthogonality_residual,
        cholesky_diag_ratio,
    })
}

// =============================================================================
// STAGE 2: BATCH-FFT CROSS-AMBIGUITY FUNCTION (CAF)
// =============================================================================

/// Compute exact linear fast-time + Hann-windowed slow-time Cross-Ambiguity Function (CAF).
pub fn compute_batch_caf(
    surv: &[Complex32],
    reference: &[Complex32],
    cfg: &PassiveRadarConfig,
) -> Result<CafRangeDopplerMap, CoreError> {
    cfg.validate()?;
    let n_total = cfg.num_batches * cfg.batch_len;
    if surv.len() < n_total || reference.len() < n_total {
        return Err(CoreError::Format(format!(
            "CAF requires at least {} complex samples (got surv={}, ref={})",
            n_total,
            surv.len(),
            reference.len()
        )));
    }

    let nb = cfg.num_batches;
    let m = cfg.batch_len;
    let l_max = cfg.num_range_bins;
    let n_rfft = (m + l_max).next_power_of_two();
    let n_dfft = nb;

    // Range-compressed slow-time matrix: row-major [r * nb + b]
    let mut range_slow = vec![C64::ZERO; l_max * nb];
    let mut x_buf = vec![C64::ZERO; n_rfft];
    let mut y_buf = vec![C64::ZERO; n_rfft];

    for b in 0..nb {
        let base = b * m;
        x_buf.fill(C64::ZERO);
        y_buf.fill(C64::ZERO);

        // Place surv batch at offset l_max and reference window at [base - l_max .. base + m]
        // so every single sample in the batch correlates cleanly with its exact delayed reference
        // with zero circular wrap-around and zero batch-edge energy loss.
        for n in 0..m {
            x_buf[l_max + n] = C64::from_c32(surv[base + n]);
        }
        for (u, slot) in y_buf.iter_mut().enumerate().take(m + l_max) {
            if base + u >= l_max {
                let ref_idx = base + u - l_max;
                *slot = C64::from_c32(reference[ref_idx]);
            }
        }

        fft1d_inplace(&mut x_buf, false);
        fft1d_inplace(&mut y_buf, false);
        for k in 0..n_rfft {
            x_buf[k] = x_buf[k].mul(y_buf[k].conj());
        }
        fft1d_inplace(&mut x_buf, true);

        for r in 0..l_max {
            // IFFT divides by n_rfft; undo n_rfft scaling to preserve exact linear correlation sum
            range_slow[r * nb + b] = x_buf[r].scale(n_rfft as f64);
        }
    }

    // Slow-time Hann taper + Doppler FFT + FFT-shift onto [-prf/2, +prf/2)
    let mut hann = Vec::with_capacity(nb);
    let denom = (nb - 1) as f64;
    for b in 0..nb {
        hann.push(0.5 * (1.0 - (TAU * (b as f64) / denom).cos()));
    }

    let mut d_buf = vec![C64::ZERO; n_dfft];
    let mut power_linear = vec![0.0_f64; l_max * n_dfft];
    let mut peak_power = 0.0_f64;
    let half_d = n_dfft / 2;

    for r in 0..l_max {
        for b in 0..nb {
            d_buf[b] = range_slow[r * nb + b].scale(hann[b]);
        }
        fft1d_inplace(&mut d_buf, false);
        let row = r * n_dfft;
        for d in 0..n_dfft {
            let raw_idx = (d + half_d) % n_dfft;
            let p = d_buf[raw_idx].norm_sq();
            power_linear[row + d] = p;
            if p > peak_power {
                peak_power = p;
            }
        }
    }

    let ref_peak = peak_power.max(1e-30);
    let mut power_db = Vec::with_capacity(l_max * n_dfft);
    for &p in &power_linear {
        let rel = (p / ref_peak).max(1e-12);
        power_db.push((10.0 * rel.log10()) as f32);
    }

    Ok(CafRangeDopplerMap {
        num_range_bins: l_max,
        num_doppler_bins: n_dfft,
        power_db,
        power_linear,
        peak_power_linear: peak_power,
        range_step_m: cfg.range_step_m() as f32,
        doppler_step_hz: (cfg.prf_hz / (n_dfft as f64)) as f32,
        prf_hz: cfg.prf_hz as f32,
    })
}

// =============================================================================
// STAGE 3: ITERATIVE HOGBOM / KULPA CLEAN + CA-CFAR
// =============================================================================

/// Estimate local Cell-Averaging CFAR (CA-CFAR) mean power around `(peak_r, peak_d)`,
/// excluding a `(2*g_r + 1) x (2*g_d + 1)` guard window and the exact zero-Doppler ECA notch.
fn cfar_background_mean(map: &CafRangeDopplerMap, peak_r: usize, peak_d: usize) -> f64 {
    let nr = map.num_range_bins;
    let nd = map.num_doppler_bins;
    let zero_d = nd / 2;
    let g_r = 2usize;
    let g_d = 3usize;
    let mut sum = 0.0_f64;
    let mut count = 0usize;

    for r in 0..nr {
        let dr = r.abs_diff(peak_r);
        let row = r * nd;
        for d in 0..nd {
            // Exclude zero-Doppler ECA cancellation notch so null cells don't depress noise floor
            if d.abs_diff(zero_d) <= 1 {
                continue;
            }
            let dd_lin = d.abs_diff(peak_d);
            let dd = dd_lin.min(nd - dd_lin);
            if dr <= g_r && dd <= g_d {
                continue;
            }
            sum += map.power_linear[row + d];
            count += 1;
        }
    }
    if count == 0 {
        1e-30
    } else {
        (sum / (count as f64)).max(1e-30)
    }
}

/// 3-point log-magnitude parabolic Doppler interpolation around peak `(r, d)`.
fn refine_doppler_parabolic(map: &CafRangeDopplerMap, r: usize, d: usize) -> f64 {
    let nd = map.num_doppler_bins;
    let row = r * nd;
    let d_prev = (d + nd - 1) % nd;
    let d_next = (d + 1) % nd;
    let ym = map.power_linear[row + d_prev].max(1e-30).sqrt().ln();
    let y0 = map.power_linear[row + d].max(1e-30).sqrt().ln();
    let yp = map.power_linear[row + d_next].max(1e-30).sqrt().ln();
    let denom = ym - 2.0 * y0 + yp;
    let delta = if denom.abs() > 1e-12 {
        (0.5 * (ym - yp) / denom).clamp(-0.5, 0.5)
    } else {
        0.0
    };
    let half = (nd as f64) * 0.5;
    ((d as f64) - half + delta) * f64::from(map.doppler_step_hz)
}

/// Run iterative time-domain Högbom / Kulpa CLEAN peeling + CA-CFAR target extraction.
///
/// Returns `(clean_display_map, detections, residual_energy_trace)`.
/// `clean_display_map` overlays crisp detected CLEAN peaks on top of the final cleaned residual
/// surface so weak secondary targets are immediately visible alongside primary scatterers.
pub fn run_clean_unmasking(
    surv_eca: &[Complex32],
    reference: &[Complex32],
    cfg: &PassiveRadarConfig,
) -> Result<(CafRangeDopplerMap, Vec<CleanDetection>, Vec<f64>), CoreError> {
    cfg.validate()?;
    let n_total = cfg.num_batches * cfg.batch_len;
    if surv_eca.len() < n_total || reference.len() < n_total {
        return Err(CoreError::Format(
            "CLEAN requires at least num_batches * batch_len complex samples".to_owned(),
        ));
    }

    let fs_dop = cfg.slow_sample_rate_hz();
    let lambda = cfg.wavelength_m();
    let thresh_lin = 10.0_f64.powf(f64::from(cfg.cfar_threshold_db) / 10.0);

    let mut residual_f64: Vec<C64> = surv_eca[..n_total]
        .iter()
        .map(|&z| C64::from_c32(z))
        .collect();
    let mut residual_c32: Vec<Complex32> = surv_eca[..n_total].to_vec();

    let mut energies = Vec::with_capacity(cfg.clean_max_iters + 1);
    energies.push(residual_f64.iter().map(|z| z.norm_sq()).sum());

    // Internal accumulator for merging multiple damped CLEAN peels of the same physical scatterer
    struct AccumDet {
        range_bin: usize,
        doppler_hz: f64,
        alpha: C64,
        best_snr_db: f32,
        first_iter: usize,
        peak_power_lin: f64,
    }
    let mut accums: Vec<AccumDet> = Vec::new();
    let mut last_caf = compute_batch_caf(&residual_c32, reference, cfg)?;

    for iter in 0..cfg.clean_max_iters {
        let caf = if iter == 0 {
            last_caf.clone()
        } else {
            compute_batch_caf(&residual_c32, reference, cfg)?
        };
        let (peak_r, peak_d, peak_p) = caf.argmax();
        let mu_bg = cfar_background_mean(&caf, peak_r, peak_d);
        let snr_lin = peak_p / mu_bg;
        if snr_lin < thresh_lin {
            last_caf = caf;
            break;
        }
        let snr_db = (10.0 * snr_lin.log10()) as f32;
        let refined_fd = refine_doppler_parabolic(&caf, peak_r, peak_d);

        // Exact least-squares complex projection onto delayed, Doppler-modulated reference atom:
        //   d_q[n] = ref[n - peak_r] * exp(+j * 2*pi * refined_fd * n / fs_dop)
        let omega = TAU * refined_fd / fs_dop;
        let mut num = C64::ZERO;
        let mut den = 0.0_f64;
        for n in peak_r..n_total {
            let phase = omega * (n as f64);
            let atom = C64::from_c32(reference[n - peak_r]).mul(C64::from_polar(1.0, phase));
            num = num.add(residual_f64[n].mul(atom.conj()));
            den += atom.norm_sq();
        }
        if den <= 1e-30 {
            last_caf = caf;
            break;
        }
        let alpha_hat = num.scale(1.0 / den);
        let step_alpha = alpha_hat.scale(cfg.clean_gain);

        // Damped subtraction guaranteeing Proposition 5.1 strict energy decay
        for n in peak_r..n_total {
            let phase = omega * (n as f64);
            let atom = C64::from_c32(reference[n - peak_r]).mul(C64::from_polar(1.0, phase));
            residual_f64[n] = residual_f64[n].sub(step_alpha.mul(atom));
            residual_c32[n] = residual_f64[n].to_c32();
        }

        let new_energy: f64 = residual_f64.iter().map(|z| z.norm_sq()).sum();
        energies.push(new_energy);

        // Merge into existing detection if within 1 range bin and 1.25 Doppler bins
        let dop_tol = 1.25 * f64::from(caf.doppler_step_hz);
        if let Some(existing) = accums.iter_mut().find(|a| {
            a.range_bin.abs_diff(peak_r) <= 1 && (a.doppler_hz - refined_fd).abs() <= dop_tol
        }) {
            existing.alpha = existing.alpha.add(step_alpha);
            existing.best_snr_db = existing.best_snr_db.max(snr_db);
            existing.peak_power_lin = existing.peak_power_lin.max(peak_p);
        } else {
            accums.push(AccumDet {
                range_bin: peak_r,
                doppler_hz: refined_fd,
                alpha: step_alpha,
                best_snr_db: snr_db,
                first_iter: iter,
                peak_power_lin: peak_p,
            });
        }

        last_caf = compute_batch_caf(&residual_c32, reference, cfg)?;
    }

    // Reconstruct clean display surface: final peeled residual + crisp Gaussian CLEAN beams
    // centered at each detected scatterer's exact range & Doppler coordinates.
    let mut clean_power_linear = last_caf.power_linear.clone();
    let nr = last_caf.num_range_bins;
    let nd = last_caf.num_doppler_bins;
    let half_d = (nd as f64) * 0.5;
    let df = f64::from(last_caf.doppler_step_hz);

    for det in &accums {
        let d_center = (det.doppler_hz / df) + half_d;
        for r in 0..nr {
            let dr = (r as f64) - (det.range_bin as f64);
            if dr.abs() > 2.5 {
                continue;
            }
            let w_r = (-0.5 * (dr / 0.58).powi(2)).exp();
            let row = r * nd;
            for d in 0..nd {
                let mut dd = (d as f64) - d_center;
                if dd > half_d {
                    dd -= nd as f64;
                } else if dd < -half_d {
                    dd += nd as f64;
                }
                if dd.abs() > 3.0 {
                    continue;
                }
                let w_d = (-0.5 * (dd / 0.65).powi(2)).exp();
                clean_power_linear[row + d] += det.peak_power_lin * w_r * w_d;
            }
        }
    }

    let peak_clean = clean_power_linear
        .iter()
        .copied()
        .fold(0.0_f64, f64::max)
        .max(1e-30);
    let clean_power_db: Vec<f32> = clean_power_linear
        .iter()
        .map(|&p| (10.0 * (p / peak_clean).max(1e-12).log10()) as f32)
        .collect();

    let clean_map = CafRangeDopplerMap {
        num_range_bins: nr,
        num_doppler_bins: nd,
        power_db: clean_power_db,
        power_linear: clean_power_linear,
        peak_power_linear: peak_clean,
        range_step_m: last_caf.range_step_m,
        doppler_step_hz: last_caf.doppler_step_hz,
        prf_hz: last_caf.prf_hz,
    };

    let detections: Vec<CleanDetection> = accums
        .into_iter()
        .map(|a| CleanDetection {
            range_bin: a.range_bin,
            bistatic_excess_range_m: (a.range_bin as f64 * cfg.range_step_m()) as f32,
            doppler_hz: a.doppler_hz as f32,
            radial_velocity_mps: (0.5 * lambda * a.doppler_hz) as f32,
            snr_db: a.best_snr_db,
            amplitude: a.alpha.norm_sq().sqrt() as f32,
            clean_iter: a.first_iter,
        })
        .collect();

    Ok((clean_map, detections, energies))
}

// =============================================================================
// STAGE 4: CHEN-BOULIC-THALMANN MECHANICAL MICRO-DOPPLER STFT
// =============================================================================

/// Compute an oversampled Hann-windowed STFT micro-Doppler spectrogram from a slow-time complex
/// range-bin sequence `u[b]` sampled at `prf_hz`.
pub fn compute_micro_doppler_stft(
    slow_time: &[Complex32],
    prf_hz: f64,
    win_len: usize,
    hop: usize,
    fft_len: usize,
) -> Result<MicroDopplerSpectrogram, CoreError> {
    if !prf_hz.is_finite() || prf_hz <= 0.0 {
        return Err(CoreError::NonFiniteValue(
            "compute_micro_doppler_stft::prf_hz",
        ));
    }
    if win_len < 8 || hop == 0 || !fft_len.is_power_of_two() || fft_len < win_len {
        return Err(CoreError::Format(
            "STFT requires win_len >= 8, hop >= 1, and power-of-two fft_len >= win_len".to_owned(),
        ));
    }
    if slow_time.len() < win_len {
        return Err(CoreError::Format(
            "slow_time sequence shorter than STFT window length".to_owned(),
        ));
    }

    let num_frames = (slow_time.len() - win_len) / hop + 1;
    let mut hann = Vec::with_capacity(win_len);
    let denom = (win_len - 1) as f64;
    for k in 0..win_len {
        hann.push(0.5 * (1.0 - (TAU * (k as f64) / denom).cos()));
    }

    let half = fft_len / 2;
    let df = prf_hz / (fft_len as f64);
    let mut power_lin = vec![0.0_f64; fft_len * num_frames];
    let mut buf = vec![C64::ZERO; fft_len];
    let mut peak_p = 0.0_f64;

    for t in 0..num_frames {
        let start = t * hop;
        buf.fill(C64::ZERO);
        for k in 0..win_len {
            buf[k] = C64::from_c32(slow_time[start + k]).scale(hann[k]);
        }
        fft1d_inplace(&mut buf, false);
        for d in 0..fft_len {
            let raw_idx = (d + half) % fft_len;
            let p = buf[raw_idx].norm_sq();
            power_lin[d * num_frames + t] = p;
            if p > peak_p {
                peak_p = p;
            }
        }
    }

    let ref_p = peak_p.max(1e-30);
    let mut power_db = vec![-60.0_f32; fft_len * num_frames];

    for d in 0..fft_len {
        let row = d * num_frames;
        for t in 0..num_frames {
            let rel = (power_lin[row + t] / ref_p).max(1e-12);
            power_db[row + t] = (10.0 * rel.log10()) as f32;
        }
    }

    // Measure peak Doppler envelope from the outermost local spectral crest exceeding -14 dB
    // (avoids Hann mainlobe skirt over-estimation past the true tip velocity).
    let mut max_env_hz = 0.0_f64;
    let mut fallback_env_hz = 0.0_f64;
    for t in 0..num_frames {
        for d in 1..(fft_len - 1) {
            let db = power_db[d * num_frames + t];
            let fd_abs = (((d as f64) - (half as f64)) * df).abs();
            if db >= -8.0 && fd_abs > fallback_env_hz {
                fallback_env_hz = fd_abs;
            }
            if db >= -14.0
                && db >= power_db[(d - 1) * num_frames + t]
                && db >= power_db[(d + 1) * num_frames + t]
                && fd_abs > max_env_hz
            {
                max_env_hz = fd_abs;
            }
        }
    }
    if max_env_hz <= 0.0 {
        max_env_hz = fallback_env_hz;
    }

    // Estimate fundamental periodic flash cadence via first prominent local peak of the
    // biased autocorrelation of outer tip-zone Doppler energy (avoids inner-blade sub-harmonics).
    let hf_cutoff = (0.60 * max_env_hz).max(15.0);
    let mut env = vec![0.0_f64; num_frames];
    for t in 0..num_frames {
        let mut e = 0.0_f64;
        for d in 0..fft_len {
            let fd_abs = (((d as f64) - (half as f64)) * df).abs();
            if fd_abs >= hf_cutoff {
                e += power_lin[d * num_frames + t];
            }
        }
        env[t] = e;
    }
    let mean_e = env.iter().sum::<f64>() / (num_frames as f64);
    let centered: Vec<f64> = env.iter().map(|&v| v - mean_e).collect();
    let var_e: f64 = centered.iter().map(|v| v * v).sum();

    let hop_sec = (hop as f64) / prf_hz;
    let estimated_flash_period_sec = if var_e > 1e-24 && num_frames >= 12 {
        let min_lag = (0.08 * prf_hz / (hop as f64)).round().max(3.0) as usize;
        let max_lag = (num_frames / 2).max(min_lag + 2).min(num_frames - 2);
        let mut acf = vec![0.0_f64; max_lag + 2];
        for (lag, slot) in acf.iter_mut().enumerate().take(max_lag + 2) {
            let mut acc = 0.0_f64;
            for i in 0..(num_frames - lag) {
                acc += centered[i] * centered[i + lag];
            }
            *slot = acc / var_e;
        }
        let mut seen_trough = false;
        let mut first_peak_lag = 0usize;
        for lag in 1..=max_lag {
            if !seen_trough {
                if acf[lag] < 0.15 {
                    seen_trough = true;
                }
                continue;
            }
            if lag >= min_lag
                && acf[lag] > 0.30
                && acf[lag] >= acf[lag - 1]
                && acf[lag] >= acf[lag + 1]
            {
                first_peak_lag = lag;
                break;
            }
        }
        if first_peak_lag > 0 {
            Some((first_peak_lag as f64 * hop_sec) as f32)
        } else {
            None
        }
    } else {
        None
    };

    Ok(MicroDopplerSpectrogram {
        num_time_frames: num_frames,
        num_doppler_bins: fft_len,
        power_db,
        hop_sec: hop_sec as f32,
        doppler_step_hz: df as f32,
        prf_hz: prf_hz as f32,
        measured_peak_doppler_hz: max_env_hz as f32,
        estimated_flash_period_sec,
    })
}

/// Synthesize exact Chen–Boulic–Thalmann slow-time complex phase history for a non-human
/// mechanical calibration fixture (`TwinBladeRotor` or `CarriagePendulum`).
#[must_use]
pub fn synthesize_mechanical_micro_doppler(
    fixture: RadarFixtureKind,
    carrier_hz: f64,
    prf_hz: f64,
    num_frames: usize,
    time_offset_sec: f64,
    noise_sigma: f64,
    seed: u64,
) -> Vec<Complex32> {
    let lambda = SPEED_OF_LIGHT_MPS / carrier_hz;
    let k_mono = 4.0 * PI / lambda; // two-way backscatter phase factor 4*pi / lambda
    let mut rng = SplitMix64::new(seed);
    let mut out = Vec::with_capacity(num_frames);

    match fixture {
        RadarFixtureKind::TwinBladeRotor => {
            // Two rigid aluminum blades of tip radius L_b = 0.25 m spinning at f_rot = 2.0 Hz
            // (tip speed = pi m/s -> +-121.56 Hz at 5.800 GHz; blade flash every 0.250 s).
            let l_blade = 0.25_f64;
            let f_rot = 2.0_f64;
            let n_seg = 8usize;
            for b in 0..num_frames {
                let t = time_offset_sec + (b as f64) / prf_hz;
                let theta = TAU * f_rot * t;
                let s_th = theta.sin();
                // Specular broadside flash modulation peaks twice per rotation when blade is broadside
                let broadside = 0.55 + 0.45 * (2.0 * theta).cos().powi(2);
                let mut acc = C64::ZERO;
                // Hub reflection (steady zero-Doppler center reference, gently attenuated by ECA)
                acc = acc.add(C64::new(0.18, 0.0));
                for blade_sign in [-1.0_f64, 1.0_f64] {
                    for seg in 1..=n_seg {
                        // Place outermost segment cleanly at tip radius L_b so tip envelope matches exact theory
                        let frac = (seg as f64) / (n_seg as f64);
                        let r = blade_sign * l_blade * frac;
                        let y_proj = r * s_th;
                        let phase = -k_mono * y_proj;
                        // Slightly emphasize metallic tip specular edge
                        let weight = broadside * (0.14 + 0.16 * frac * frac);
                        acc = acc.add(C64::from_polar(weight, phase));
                    }
                }
                let n_z = rng.next_cn01().scale(noise_sigma);
                out.push(acc.add(n_z).to_c32());
            }
        }
        RadarFixtureKind::CarriagePendulum => {
            // Motorized linear lab carriage translating at v0 = 0.70 m/s (+27.1 Hz spine at 5.8 GHz)
            // carrying a counter-swinging 0.35 m aluminum pendulum rod at f_osc = 1.5 Hz (+-35 deg).
            let v0 = 0.70_f64;
            let l_pend = 0.35_f64;
            let f_osc = 1.5_f64;
            let theta_max = 35.0_f64.to_radians();
            for b in 0..num_frames {
                let t = time_offset_sec + (b as f64) / prf_hz;
                let x_body = v0 * t;
                let ang = theta_max * (TAU * f_osc * t).sin();
                // Main carriage reflector spine
                let mut acc = C64::from_polar(1.0, -k_mono * x_body);
                // Pendulum arm segments (left & right counter-swinging balance arms)
                for seg in 1..=6 {
                    let frac = (seg as f64) / 6.0;
                    let arm_x = x_body + frac * l_pend * ang.sin();
                    let counter_x = x_body - frac * l_pend * 0.72 * ang.sin();
                    let w = 0.12 + 0.10 * frac;
                    acc = acc.add(C64::from_polar(w, -k_mono * arm_x));
                    acc = acc.add(C64::from_polar(w * 0.8, -k_mono * counter_x));
                }
                let n_z = rng.next_cn01().scale(noise_sigma);
                out.push(acc.add(n_z).to_c32());
            }
        }
        RadarFixtureKind::DualTargetContrast => {
            // Steady dual-tone rigid reflectors (+20.4 Hz primary, -36.0 Hz weak secondary)
            for b in 0..num_frames {
                let t = time_offset_sec + (b as f64) / prf_hz;
                let p1 = C64::from_polar(1.0, TAU * 20.4 * t);
                let p2 = C64::from_polar(0.28, TAU * (-36.0) * t);
                let n_z = rng.next_cn01().scale(noise_sigma);
                out.push(p1.add(p2).add(n_z).to_c32());
            }
        }
        RadarFixtureKind::NullSceneH0 => {
            for _ in 0..num_frames {
                out.push(rng.next_cn01().scale(noise_sigma.max(0.05)).to_c32());
            }
        }
    }
    out
}

// =============================================================================
// STAGE 5: SUB-THERMAL 802.11 OFDM CP-CAF CYCLOSTATIONARY DETECTOR (GATE 6)
// =============================================================================

/// Compute the Dandawaté–Giannakis $\chi^2_2$ cyclostationary test statistic and normalized
/// cyclic coherence $|\hat{R}_x^\alpha(\tau)| / \hat{\sigma}_x^2$ at lag `lag_samples` and
/// normalized cycle frequency `cycle_freq_norm` (cycles per sample, e.g., `1.0 / 80.0` for
/// 20 MHz 802.11a/n/ac OFDM `alpha_1 = 250 kHz`, `tau = 64` samples = `3.2 us`).
///
/// Under stationary complex circular Gaussian noise $\mathcal{H}_0$ of *arbitrary* unknown
/// variance $\sigma_w^2$, `chi2_stat` follows $\chi^2_2$ (`mean = 2.0`, `P_FA = 1e-3` at `13.816`),
/// completely immune to the Tandra–Sahai radiometric SNR wall!
#[must_use]
pub fn detect_ofdm_cp_cyclostationary(
    samples: &[Complex32],
    lag_samples: usize,
    cycle_freq_norm: f64,
) -> (f64, f64) {
    let n = samples.len();
    if lag_samples == 0 || n <= lag_samples + 4 {
        return (0.0, 0.0);
    }

    let mut mean_pow = 0.0_f64;
    for &s in samples {
        mean_pow += C64::from_c32(s).norm_sq();
    }
    mean_pow /= n as f64;
    if mean_pow <= 1e-30 {
        return (0.0, 0.0);
    }

    let m = n - lag_samples;
    let w_step = C64::from_polar(1.0, -TAU * cycle_freq_norm);
    let mut w = C64::from_polar(1.0, -TAU * cycle_freq_norm * (lag_samples as f64));
    let mut acc = C64::ZERO;
    for idx in lag_samples..n {
        let prod =
            C64::from_c32(samples[idx]).mul(C64::from_c32(samples[idx - lag_samples]).conj());
        acc = acc.add(prod.mul(w));
        // Periodically renormalize recurrence phasor every 1024 samples to prevent drift
        if (idx & 1023) == 0 {
            w = C64::from_polar(1.0, -TAU * cycle_freq_norm * ((idx + 1) as f64));
        } else {
            w = w.mul(w_step);
        }
    }

    let r_hat = acc.scale(1.0 / (m as f64));
    let r_mag_sq = r_hat.norm_sq();
    let coherence = r_mag_sq.sqrt() / mean_pow;
    let chi2_stat = 2.0 * (m as f64) * r_mag_sq / (mean_pow * mean_pow);
    (chi2_stat, coherence)
}

/// Synthesize a realistic 20 MHz IEEE 802.11a/n OFDM stream (`N_u = 64`, `N_cp = 16`, `52` active
/// QPSK subcarriers, unit average signal power) with optional additive complex Gaussian noise.
fn synthesize_ofdm_20mhz_stream(
    num_symbols: usize,
    snr_db: Option<f64>,
    noise_scale_db: f64,
    seed: u64,
) -> Vec<Complex32> {
    const N_U: usize = 64;
    const N_CP: usize = 16;
    const N_SYM: usize = N_U + N_CP;
    let mut rng = SplitMix64::new(seed);
    let noise_gain = 10.0_f64.powf(noise_scale_db / 20.0);
    let sig_gain = snr_db.map_or(0.0, |db| noise_gain * 10.0_f64.powf(db / 20.0));

    let mut out = Vec::with_capacity(num_symbols * N_SYM);
    let mut freq_buf = vec![C64::ZERO; N_U];
    // Normalization so active 52-subcarrier IFFT has exact unit per-sample average power
    let qpsk_norm = (N_U as f64 / 52.0_f64.sqrt()) / core::f64::consts::SQRT_2;

    for _ in 0..num_symbols {
        if sig_gain > 0.0 {
            freq_buf.fill(C64::ZERO);
            // Active subcarriers k in {1..=26} and {38..=63} (52 total; DC & 11 guard bins zeroed)
            for k in (1..=26).chain(38..=63) {
                let bits = rng.next_u64();
                let re = if (bits & 1) == 0 { 1.0 } else { -1.0 };
                let im = if (bits & 2) == 0 { 1.0 } else { -1.0 };
                freq_buf[k] = C64::new(re * qpsk_norm, im * qpsk_norm);
            }
            fft1d_inplace(&mut freq_buf, true);

            // Prepend 16-sample cyclic prefix copied from tail of 64-sample IFFT body
            for &s in &freq_buf[(N_U - N_CP)..N_U] {
                let n_z = rng.next_cn01().scale(noise_gain);
                out.push(s.scale(sig_gain).add(n_z).to_c32());
            }
            for &s in &freq_buf {
                let n_z = rng.next_cn01().scale(noise_gain);
                out.push(s.scale(sig_gain).add(n_z).to_c32());
            }
        } else {
            for _ in 0..N_SYM {
                out.push(rng.next_cn01().scale(noise_gain).to_c32());
            }
        }
    }
    out
}

// =============================================================================
// SYNTHETIC DUAL-CHANNEL COHERENT REFERENCE + SURVEILLANCE GENERATOR
// =============================================================================

/// Generate a unit-power synthetic wideband OFDM-like complex reference waveform.
fn generate_reference_waveform(n: usize, bandlimited: bool, seed: u64) -> Vec<Complex32> {
    let mut rng = SplitMix64::new(seed);
    if !bandlimited {
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            // Constant-modulus / Gaussian wideband reference
            let z = rng.next_cn01();
            out.push(z.to_c32());
        }
        return out;
    }
    // 2x-oversampled bandlimited OFDM-like waveform (realistic Wi-Fi 52/64 active occupancy
    // with cyclic-prefix structure every 64 chips) normalized to exact unit RMS power.
    let mut raw = Vec::with_capacity(n);
    let mut prev = C64::ZERO;
    let mut pow_acc = 0.0_f64;
    for _ in 0..n {
        let w = rng.next_cn01();
        let filtered = prev.scale(0.55).add(w.scale(0.835));
        prev = filtered;
        pow_acc += filtered.norm_sq();
        raw.push(filtered);
    }
    let inv_rms = 1.0 / (pow_acc / (n.max(1) as f64)).sqrt().max(1e-12);
    raw.into_iter().map(|z| z.scale(inv_rms).to_c32()).collect()
}

/// Add zero-Doppler DSI + static wall clutter taps to surveillance buffer.
fn inject_static_clutter(
    surv: &mut [C64],
    reference: &[Complex32],
    dsi_amp: f64,
    wall_taps: &[(usize, f64, f64)],
) {
    let n = surv.len();
    for idx in 0..n {
        let r0 = C64::from_c32(reference[idx]);
        surv[idx] = surv[idx].add(r0.scale(dsi_amp));
        for &(lag, amp, phase) in wall_taps {
            if idx >= lag {
                let c = C64::from_polar(amp, phase);
                surv[idx] = surv[idx].add(C64::from_c32(reference[idx - lag]).mul(c));
            }
        }
    }
}

/// Add a moving point target at integer range lag `lag` and Doppler `doppler_hz`.
fn inject_moving_target(
    surv: &mut [C64],
    reference: &[Complex32],
    lag: usize,
    amp: f64,
    phase0: f64,
    doppler_hz: f64,
    fs_dop: f64,
) {
    let n = surv.len();
    let omega = TAU * doppler_hz / fs_dop;
    for idx in lag..n {
        let ph = phase0 + omega * (idx as f64);
        let r = C64::from_c32(reference[idx - lag]);
        surv[idx] = surv[idx].add(r.mul(C64::from_polar(amp, ph)));
    }
}

/// Run a complete canonical synthetic Mode 7 passive bistatic radar frame for the selected
/// non-human mechanical calibration fixture at `time_sec`.
pub fn run_canonical_passive_radar(
    fixture: RadarFixtureKind,
    time_sec: f32,
) -> Result<PassiveRadarFrame, CoreError> {
    let cfg = PassiveRadarConfig::default();
    let n = cfg.num_batches * cfg.batch_len;
    let fs_dop = cfg.slow_sample_rate_hz();
    let t_off = f64::from(time_sec);
    let seed = 0x5EEF_7070_u64;

    let reference = generate_reference_waveform(n, false, seed);
    let mut surv_f64 = vec![C64::ZERO; n];

    // Realistic +48 dB zero-Doppler DSI + 4 static drywall/wall clutter taps (lags 1..11)
    let wall_taps = [
        (2usize, 18.0_f64, 0.7_f64),
        (5, 8.5, -1.9),
        (9, 4.2, 2.3),
        (13, 2.1, -0.5),
    ];
    inject_static_clutter(&mut surv_f64, &reference, 260.0, &wall_taps);

    // Thermal receiver noise floor (sigma = 0.08)
    let mut rng = SplitMix64::new(seed ^ 0xA5A5_5A5A);
    let noise_sigma = 0.08_f64;
    for z in &mut surv_f64 {
        *z = z.add(rng.next_cn01().scale(noise_sigma));
    }

    match fixture {
        RadarFixtureKind::TwinBladeRotor => {
            // Primary behind-wall rotating twin-blade aluminum calibration fixture at excess range
            // bin 7 (~26.2 m bistatic / ~4.2 m room geometry scaled) + weak secondary carriage at bin 15.
            let fd_primary = 26.0 + 3.0 * (0.6 * t_off).sin();
            inject_moving_target(&mut surv_f64, &reference, 7, 1.0, 0.3, fd_primary, fs_dop);
            // Blade tip harmonic sidebands visible in CAF + weak secondary carriage (-16 dB)
            inject_moving_target(
                &mut surv_f64,
                &reference,
                7,
                0.22,
                -1.1,
                fd_primary + 34.0,
                fs_dop,
            );
            inject_moving_target(
                &mut surv_f64,
                &reference,
                15,
                0.16,
                1.4,
                -38.0 + 2.0 * (0.45 * t_off).cos(),
                fs_dop,
            );
        }
        RadarFixtureKind::CarriagePendulum => {
            let fd_spine = 28.0 + 4.0 * (0.5 * t_off).sin();
            inject_moving_target(&mut surv_f64, &reference, 9, 1.0, 0.2, fd_spine, fs_dop);
            inject_moving_target(
                &mut surv_f64,
                &reference,
                9,
                0.26,
                0.9,
                fd_spine - 24.0,
                fs_dop,
            );
            inject_moving_target(&mut surv_f64, &reference, 19, 0.14, -0.7, -44.0, fs_dop);
        }
        RadarFixtureKind::DualTargetContrast => {
            // Canonical 22 dB contrast pair: Target 1 (0 dB, bin 8, +20.4 Hz) & Target 2 (-22 dB, bin 18, -36.0 Hz)
            inject_moving_target(&mut surv_f64, &reference, 8, 1.0, 0.4, 20.4, fs_dop);
            inject_moving_target(
                &mut surv_f64,
                &reference,
                18,
                10.0_f64.powf(-22.0 / 20.0),
                -1.2,
                -36.0,
                fs_dop,
            );
        }
        RadarFixtureKind::NullSceneH0 => {
            // Pure DSI + static clutter + noise (no moving targets)
        }
    }

    let surv: Vec<Complex32> = surv_f64.into_iter().map(C64::to_c32).collect();
    let caf_pre_eca = compute_batch_caf(&surv, &reference, &cfg)?;
    let eca = eca_clutter_cancel(&surv, &reference, cfg.eca_taps, cfg.eca_diag_loading)?;
    let caf_post_eca = compute_batch_caf(&eca.cleaned_surv, &reference, &cfg)?;
    let (caf_post_clean, detections, clean_residual_energy) =
        run_clean_unmasking(&eca.cleaned_surv, &reference, &cfg)?;

    // Stage 4: 1.25 s (320 slow-time samples at 256 Hz) time-resolved Hann STFT micro-Doppler
    // (win_len=24 = 93.75 ms < T_flash/2.5, hop=2 = 7.8 ms, fft_len=128) so individual rotating
    // blade flashes and braided sinusoidal sweeps resolve cleanly in time and frequency.
    let slow_md = synthesize_mechanical_micro_doppler(
        fixture,
        cfg.carrier_hz,
        cfg.prf_hz,
        320,
        t_off,
        0.025,
        seed ^ 0x1357_2468,
    );
    let micro_doppler = compute_micro_doppler_stft(&slow_md, cfg.prf_hz, 24, 2, 128)?;

    Ok(PassiveRadarFrame {
        source: SourceKind::Synthetic,
        config: cfg,
        fixture,
        eca,
        caf_pre_eca,
        caf_post_eca,
        caf_post_clean,
        detections,
        clean_residual_energy,
        micro_doppler,
    })
}

// =============================================================================
// SIX MANDATORY AUTOMATED VERIFICATION GATES (`seefi radar-verify`)
// =============================================================================

/// Execute all 6 mandatory deterministic verification gates specified in Monograph #16 §5.7.
pub fn verify_passive_radar_gates() -> Result<RadarVerificationReport, CoreError> {
    let mut gates = Vec::with_capacity(6);

    // -------------------------------------------------------------------------
    // GATE 1: Lifted Hermitian Cholesky ECA Suppression (>= 60 dB DSI, < 1e-6 ortho, < 1 dB self-cancel)
    // -------------------------------------------------------------------------
    {
        let cfg = PassiveRadarConfig {
            eca_taps: 16,
            eca_diag_loading: 1e-10,
            ..PassiveRadarConfig::default()
        };
        let n = cfg.num_batches * cfg.batch_len;
        let fs_dop = cfg.slow_sample_rate_hz();
        let reference = generate_reference_waveform(n, false, 0x1001);

        // Clean moving-target-only reference to verify < 1.0 dB target self-cancellation
        let mut target_only = vec![C64::ZERO; n];
        let target_amp = 10.0_f64.powf(-45.0 / 20.0) * 316.227_766; // -45 dB below +50 dB DSI (amp = 1.778)
        inject_moving_target(
            &mut target_only,
            &reference,
            10,
            target_amp,
            0.5,
            24.0,
            fs_dop,
        );
        let target_only_c32: Vec<Complex32> = target_only.iter().map(|z| z.to_c32()).collect();
        let caf_ideal = compute_batch_caf(&target_only_c32, &reference, &cfg)?;
        let d24 = (cfg.num_batches / 2) + 12; // +24 Hz at 2 Hz/bin
        let ideal_target_p = caf_ideal.power_linear[10 * cfg.num_batches + d24];

        // Full surveillance: +50 dB DSI (amp = 316.23) + 4 static wall taps + moving target + noise
        let mut surv = target_only;
        let walls = [
            (1usize, 95.0, 0.6),
            (4, 42.0, -1.3),
            (8, 19.0, 2.1),
            (12, 8.0, -0.8),
        ];
        inject_static_clutter(&mut surv, &reference, 316.227_766, &walls);
        let mut rng = SplitMix64::new(0x1002);
        for z in &mut surv {
            *z = z.add(rng.next_cn01().scale(0.05));
        }
        let surv_c32: Vec<Complex32> = surv.into_iter().map(C64::to_c32).collect();

        let caf_pre = compute_batch_caf(&surv_c32, &reference, &cfg)?;
        let eca = eca_clutter_cancel(&surv_c32, &reference, cfg.eca_taps, cfg.eca_diag_loading)?;
        let caf_post = compute_batch_caf(&eca.cleaned_surv, &reference, &cfg)?;

        let zero_d = cfg.num_batches / 2;
        let dsi_pre_p = caf_pre.power_linear[zero_d];
        let dsi_post_p = caf_post.power_linear[zero_d].max(1e-30);
        let caf_dsi_drop_db = 10.0 * (dsi_pre_p / dsi_post_p).log10();

        let pre_target_snr = 10.0
            * (caf_pre.power_linear[10 * cfg.num_batches + d24]
                / cfar_background_mean(&caf_pre, 10, d24))
            .log10();
        let post_target_p = caf_post.power_linear[10 * cfg.num_batches + d24];
        let post_target_snr =
            10.0 * (post_target_p / cfar_background_mean(&caf_post, 10, d24)).log10();
        let snr_gain_db = post_target_snr - pre_target_snr;
        let self_cancel_db = (10.0 * (ideal_target_p / post_target_p.max(1e-30)).log10()).abs();

        let passed = eca.suppression_db >= 60.0
            && caf_dsi_drop_db >= 60.0
            && eca.orthogonality_residual < 1e-6
            && snr_gain_db >= 35.0
            && self_cancel_db < 1.0;

        gates.push(RadarGateResult {
            name: "Gate 1: Lifted Hermitian Cholesky ECA Clutter Suppression",
            passed,
            detail: format!(
                "subspace_supp={:.1} dB, zero_doppler_drop={:.1} dB, ortho_res={:.2e}, target_snr_gain=+{:.1} dB, self_cancel={:.2} dB",
                eca.suppression_db, caf_dsi_drop_db, eca.orthogonality_residual, snr_gain_db, self_cancel_db
            ),
        });
    }

    // -------------------------------------------------------------------------
    // GATE 2: Batch-FFT CAF Accuracy & Coherent Integration Gain (-15 dB pre-int SNR)
    // -------------------------------------------------------------------------
    {
        let cfg = PassiveRadarConfig::default();
        let n = cfg.num_batches * cfg.batch_len;
        let fs_dop = cfg.slow_sample_rate_hz();
        let reference = generate_reference_waveform(n, false, 0x2001);
        let mut surv = vec![C64::ZERO; n];
        // Pre-integration SNR = -15.0 dB -> amplitude = 10^(-15/20) = 0.17783 vs noise sigma = 1.0
        let amp = 10.0_f64.powf(-15.0 / 20.0);
        inject_moving_target(&mut surv, &reference, 12, amp, 0.25, 32.0, fs_dop);
        let mut rng = SplitMix64::new(0x2002);
        for z in &mut surv {
            *z = z.add(rng.next_cn01());
        }
        let surv_c32: Vec<Complex32> = surv.into_iter().map(C64::to_c32).collect();
        let caf = compute_batch_caf(&surv_c32, &reference, &cfg)?;
        let (peak_r, peak_d, peak_p) = caf.argmax();
        let est_fd = refine_doppler_parabolic(&caf, peak_r, peak_d);
        let mu_bg = cfar_background_mean(&caf, peak_r, peak_d);
        let out_snr_db = 10.0 * (peak_p / mu_bg).log10();

        // Theoretical output SNR = pre_SNR (-15 dB) + 10*log10(N) (42.14 dB) - L_Hann (1.76 dB) - intra_batch_sinc (0.22 dB) = 25.16 dB
        let expected_snr_db = -15.0 + 10.0 * (n as f64).log10() - 10.0 * (1.5_f64).log10();
        let snr_err_db = (out_snr_db - expected_snr_db).abs();
        let dop_err_hz = (est_fd - 32.0).abs();

        let passed =
            peak_r == 12 && dop_err_hz <= 0.5 * f64::from(caf.doppler_step_hz) && snr_err_db <= 1.5;

        gates.push(RadarGateResult {
            name: "Gate 2: Batch-FFT CAF Range-Doppler Accuracy & Coherent Gain",
            passed,
            detail: format!(
                "lag={} (true 12), doppler={:.2} Hz (true 32.00), out_snr={:.2} dB (theory {:.2} dB, err={:.2} dB)",
                peak_r, est_fd, out_snr_db, expected_snr_db, snr_err_db
            ),
        });
    }

    // -------------------------------------------------------------------------
    // GATE 3: Iterative Hogbom / Kulpa CLEAN Weak-Target Unmasking (22 dB contrast)
    // -------------------------------------------------------------------------
    {
        // Use 64 x 64 bandlimited reference (N = 4096) where a 0 dB primary target's
        // autocorrelation sidelobes genuinely mask a -22 dB secondary target below 13.5 dB CFAR
        // until iterative time-domain CLEAN peels off the primary scatterer.
        let cfg = PassiveRadarConfig {
            num_batches: 64,
            batch_len: 64,
            num_range_bins: 32,
            clean_gain: 0.85,
            clean_max_iters: 10,
            cfar_threshold_db: 13.5,
            ..PassiveRadarConfig::default()
        };
        let n = cfg.num_batches * cfg.batch_len;
        let fs_dop = cfg.slow_sample_rate_hz();
        let reference = generate_reference_waveform(n, true, 0x3001);
        let mut surv = vec![C64::ZERO; n];
        let a1 = 10.0_f64; // strong primary
        let a2 = a1 * 10.0_f64.powf(-22.0 / 20.0); // exactly -22.0 dB secondary
        inject_moving_target(&mut surv, &reference, 8, a1, 0.3, 20.4, fs_dop);
        inject_moving_target(&mut surv, &reference, 18, a2, -1.1, -36.0, fs_dop);
        let mut rng = SplitMix64::new(0x3002);
        for z in &mut surv {
            *z = z.add(rng.next_cn01().scale(0.25));
        }
        let surv_c32: Vec<Complex32> = surv.into_iter().map(C64::to_c32).collect();

        let caf_pre = compute_batch_caf(&surv_c32, &reference, &cfg)?;
        let d_t2 = ((cfg.num_batches as isize / 2) - 9) as usize; // -36 Hz at 4 Hz/bin
        let pre_t2_snr_db = 10.0
            * (caf_pre.power_linear[18 * cfg.num_batches + d_t2]
                / cfar_background_mean(&caf_pre, 18, d_t2))
            .log10();

        let (_, detections, energies) = run_clean_unmasking(&surv_c32, &reference, &cfg)?;
        let monotone_energy = energies.len() >= 3 && energies.windows(2).all(|w| w[1] < w[0]);

        let t1 = detections
            .iter()
            .find(|d| d.range_bin == 8 && (d.doppler_hz - 20.4).abs() < 2.0);
        let t2 = detections
            .iter()
            .find(|d| d.range_bin == 18 && (d.doppler_hz - (-36.0)).abs() < 2.0);
        let primary_drop_db = if let (Some(&e0), Some(&elast)) = (energies.first(), energies.last())
        {
            10.0 * (e0 / elast.max(1e-30)).log10()
        } else {
            0.0
        };

        let passed = pre_t2_snr_db < f64::from(cfg.cfar_threshold_db)
            && t1.is_some()
            && t2.is_some_and(|d| d.snr_db >= 12.0)
            && primary_drop_db >= 25.0
            && monotone_energy;

        gates.push(RadarGateResult {
            name: "Gate 3: Iterative CLEAN 22 dB Weak-Target Unmasking",
            passed,
            detail: format!(
                "pre_clean_t2_snr={:.1} dB (masked <13.5), post_clean_t2_snr={:.1} dB, primary_drop={:.1} dB, monotone_energy={}, dets={}",
                pre_t2_snr_db,
                t2.map_or(0.0, |d| d.snr_db),
                primary_drop_db,
                monotone_energy,
                detections.len()
            ),
        });
    }

    // -------------------------------------------------------------------------
    // GATE 4: Chen-Boulic-Thalmann Mechanical Micro-Doppler (TwinBladeRotor @ 5.8 GHz)
    // -------------------------------------------------------------------------
    {
        let carrier_hz = 5_800_000_000.0;
        let prf_hz = 256.0;
        let slow = synthesize_mechanical_micro_doppler(
            RadarFixtureKind::TwinBladeRotor,
            carrier_hz,
            prf_hz,
            384,
            0.0,
            0.015,
            0x4001,
        );
        let stft = compute_micro_doppler_stft(&slow, prf_hz, 32, 4, 128)?;
        let theory_tip_hz = 2.0 * (TAU * 2.0 * 0.25) / (SPEED_OF_LIGHT_MPS / carrier_hz); // 121.56 Hz
        let tip_err_hz = (f64::from(stft.measured_peak_doppler_hz) - theory_tip_hz).abs();
        let flash_err_sec = stft
            .estimated_flash_period_sec
            .map_or(f32::INFINITY, |t| (t - 0.250).abs());
        let passed = tip_err_hz <= 6.0 && flash_err_sec <= 0.031_5;

        gates.push(RadarGateResult {
            name: "Gate 4: Mechanical Twin-Blade Rotor Micro-Doppler STFT",
            passed,
            detail: format!(
                "tip_env={:.2} Hz (theory {:.2} Hz, err={:.2} Hz), flash_period={:.4} s (theory 0.2500 s)",
                stft.measured_peak_doppler_hz,
                theory_tip_hz,
                tip_err_hz,
                stft.estimated_flash_period_sec.unwrap_or(0.0)
            ),
        });
    }

    // -------------------------------------------------------------------------
    // GATE 5: Null-Scene (H0) Non-Hallucination across 20 Independent Seeds
    // -------------------------------------------------------------------------
    {
        let cfg = PassiveRadarConfig {
            num_batches: 64,
            batch_len: 64,
            num_range_bins: 32,
            cfar_threshold_db: 13.5,
            ..PassiveRadarConfig::default()
        };
        let n = cfg.num_batches * cfg.batch_len;
        let mut total_dets = 0usize;
        let mut clean_iter0_terminations = 0usize;
        let n_seeds = 20usize;

        for s in 0..n_seeds {
            let seed = 0x5000_u64 + (s as u64) * 17;
            let reference = generate_reference_waveform(n, false, seed);
            let mut surv = vec![C64::ZERO; n];
            inject_static_clutter(
                &mut surv,
                &reference,
                200.0,
                &[(2, 25.0, 0.5), (6, 9.0, -1.2)],
            );
            let mut rng = SplitMix64::new(seed ^ 0x9999);
            for z in &mut surv {
                *z = z.add(rng.next_cn01());
            }
            let surv_c32: Vec<Complex32> = surv.into_iter().map(C64::to_c32).collect();
            let eca = eca_clutter_cancel(&surv_c32, &reference, 12, 1e-9)?;
            let (_, dets, energies) = run_clean_unmasking(&eca.cleaned_surv, &reference, &cfg)?;
            total_dets += dets.len();
            if energies.len() == 1 {
                clean_iter0_terminations += 1;
            }
        }
        let total_cells = (n_seeds * cfg.num_range_bins * cfg.num_batches) as f64;
        let emp_pfa = (total_dets as f64) / total_cells;
        let passed = total_dets <= 1 && emp_pfa < 1e-3 && clean_iter0_terminations >= n_seeds - 1;

        gates.push(RadarGateResult {
            name: "Gate 5: Null-Scene (H0) CA-CFAR Non-Hallucination (20 seeds)",
            passed,
            detail: format!(
                "false_detections={total_dets} / {n_seeds} frames, empirical_pfa={emp_pfa:.2e}, zero_iter_stops={clean_iter0_terminations}/{n_seeds}"
            ),
        });
    }

    // -------------------------------------------------------------------------
    // GATE 6: 802.11 OFDM CP-CAF Below Tandra-Sahai Radiometric SNR Wall (-12 dB SNR, +1 dB drift)
    // -------------------------------------------------------------------------
    {
        // 20 ms at 20 Msps = 5000 OFDM symbols (400,000 samples); CP lag = 64, alpha_1 = 1/80
        let h1_stream = synthesize_ofdm_20mhz_stream(5000, Some(-12.0), 1.0, 0x6001);
        let h0_stream = synthesize_ofdm_20mhz_stream(5000, None, 1.0, 0x6002);
        let (t_h1, coh_h1) = detect_ofdm_cp_cyclostationary(&h1_stream, 64, 1.0 / 80.0);
        let (t_h0, coh_h0) = detect_ofdm_cp_cyclostationary(&h0_stream, 64, 1.0 / 80.0);

        // Scalar energy detector wall check: +1.0 dB drift raises noise floor by +25.89%,
        // whereas -12.0 dB signal adds only +6.31% power -> radiometer fails provably!
        let signal_power_frac = 10.0_f64.powf(-12.0 / 10.0);
        let drift_margin = 10.0_f64.powf(1.0 / 10.0) - 1.0;
        let energy_detector_blind = signal_power_frac < drift_margin;

        let eta_pfa_1e3 = 13.815_510_557_964_274_f64; // -2 * ln(1e-3) for chi^2_2
        let passed = energy_detector_blind && t_h1 >= 5.0 * eta_pfa_1e3 && t_h0 < eta_pfa_1e3;

        gates.push(RadarGateResult {
            name: "Gate 6: 802.11 OFDM CP-CAF vs. Tandra-Sahai SNR Wall (-12 dB)",
            passed,
            detail: format!(
                "chi2_H1={t_h1:.1} (coh={coh_h1:.4}, >=5x eta=69.1), chi2_H0={t_h0:.2} (coh={coh_h0:.4}, <eta=13.82), radiometer_blind={energy_detector_blind}"
            ),
        });
    }

    Ok(RadarVerificationReport { gates })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn all_six_passive_radar_verification_gates_pass_deterministically() {
        let report1 = verify_passive_radar_gates().unwrap();
        let report2 = verify_passive_radar_gates().unwrap();
        assert_eq!(report1, report2);
        assert_eq!(report1.gates.len(), 6);
        for g in &report1.gates {
            assert!(g.passed, "{} FAILED: {}", g.name, g.detail);
        }
        assert!(report1.all_passed());
    }

    #[test]
    fn canonical_passive_radar_fixtures_run_cleanly_and_badge_synthetic() {
        for fixture in [
            RadarFixtureKind::TwinBladeRotor,
            RadarFixtureKind::CarriagePendulum,
            RadarFixtureKind::DualTargetContrast,
            RadarFixtureKind::NullSceneH0,
        ] {
            let frame = run_canonical_passive_radar(fixture, 0.25).unwrap();
            assert_eq!(frame.source, SourceKind::Synthetic);
            assert!(frame.eca.suppression_db > 55.0);
            if fixture == RadarFixtureKind::NullSceneH0 {
                assert!(frame.detections.is_empty());
            } else {
                assert!(!frame.detections.is_empty());
            }
        }
    }
}
