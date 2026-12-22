//! Deterministic offline synthetic spectrum fixtures for Track 1 acceptance testing.
//!
//! Synthesizes statistically realistic averaged-periodogram bins (Gamma / noncentral
//! chi-squared power statistics) using a deterministic PCG64 PRNG so every run across
//! Linux, Windows, and macOS produces bit-identical fixtures.

use core::f64::consts::TAU;

use crate::error::CoreError;
use crate::provenance::{GainConfig, SourceKind};
use crate::spectrum::{
    AcquisitionGap, AppendOutcome, BinSample, GapReason, SpectrumTimeline, SweepRow,
};
use crate::units::{
    CalibrationState, FrequencyRange, Hz, MonotonicNs, TimestampPair, TimestampProvenance,
};

/// Deterministic PCG32 (XSH-RR) generator with fixed seed/stream for cross-platform bit parity.
#[derive(Debug, Clone)]
pub(crate) struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    pub(crate) fn new(seed: u64, stream: u64) -> Self {
        let mut rng = Self {
            state: 0,
            inc: (stream << 1) | 1,
        };
        let _ = rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        let _ = rng.next_u32();
        rng
    }

    fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// Uniform float in `(0, 1]` avoiding `0.0` so `ln()` is always finite.
    pub(crate) fn next_f64_open0(&mut self) -> f64 {
        let v = (f64::from(self.next_u32()) + 0.5) / 4_294_967_296.0;
        v.clamp(1e-12, 1.0)
    }

    /// Standard normal pair `(z0, z1) ~ N(0, 1)` via Box–Muller transform.
    fn next_normal_pair(&mut self) -> (f64, f64) {
        let u1 = self.next_f64_open0();
        let u2 = self.next_f64_open0();
        let r = (-2.0 * u1.ln()).sqrt();
        let theta = TAU * u2;
        (r * theta.cos(), r * theta.sin())
    }

    /// Sample exact `K`-averaged complex-Gaussian power with deterministic amplitude `amp`.
    ///
    /// For `K` independent complex Gaussian FFT frames `Z_k = amp + CN(0, sigma^2)`:
    /// `P_avg = (1/K) * sum_{k=1..K} |Z_k|^2`, which follows a scaled noncentral
    /// chi-squared distribution with `2K` degrees of freedom (and reduces to Gamma(`K`, `sigma^2/K`)
    /// when `amp = 0`).
    pub(crate) fn sample_averaged_bin_power(
        &mut self,
        noise_power_lin: f64,
        signal_power_lin: f64,
        k: usize,
    ) -> f64 {
        let sigma_component = (noise_power_lin * 0.5).sqrt();
        let amp = signal_power_lin.max(0.0).sqrt();
        let mut accum = 0.0_f64;
        for _ in 0..k {
            let (n_re, n_im) = self.next_normal_pair();
            let re = amp + sigma_component * n_re;
            let im = sigma_component * n_im;
            accum += re * re + im * im;
        }
        (accum / (k.max(1) as f64)).max(1e-20)
    }
}

/// Ground-truth specification of `seefi_canonical_v1` for automated acceptance verification.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanonicalFixtureSpec {
    /// Frequency band start in Hz (`2400 MHz`).
    pub low_hz: u64,
    /// Frequency band end in Hz (`2480 MHz`).
    pub high_hz: u64,
    /// Number of frequency bins per sweep (`1024`, width `78.125 kHz`).
    pub num_bins: usize,
    /// Bin width in Hz (`78_125 Hz`).
    pub bin_width_hz: u64,
    /// Nominal sweep cadence in milliseconds (`50 ms`).
    pub cadence_ms: u64,
    /// Nominal noise floor in `dBFS (uncal)` (`-92.0`).
    pub noise_floor_db: f32,
    /// Steady narrowband CW carrier center frequency in Hz (`2415 MHz`).
    pub steady_carrier_hz: u64,
    /// Hopping carrier pre-hop frequency in Hz (`2437 MHz`).
    pub hop_from_hz: u64,
    /// Hopping carrier post-hop frequency in Hz (`2462 MHz`).
    pub hop_to_hz: u64,
    /// Exact monotonic timestamp of the frequency hop in milliseconds (`7500 ms`).
    pub hop_time_ms: u64,
    /// Weak persistent signal center frequency in Hz (`2426 MHz`).
    pub weak_signal_hz: u64,
    /// Weak persistent signal SNR above noise floor in dB (`+5.0 dB`).
    pub weak_signal_snr_db: f32,
    /// Adjacent pulsed burst center frequency in Hz (`2448 MHz`).
    pub burst_center_hz: u64,
    /// Intentional blackout gap start in milliseconds (`10000 ms`).
    pub gap_start_ms: u64,
    /// Intentional blackout gap end in milliseconds (`11200 ms`).
    pub gap_end_ms: u64,
}

/// Canonical offline acceptance fixture metadata constants (`seefi_canonical_v1`).
pub const CANONICAL_V1_SPEC: CanonicalFixtureSpec = CanonicalFixtureSpec {
    low_hz: 2_400_000_000,
    high_hz: 2_480_000_000,
    num_bins: 1_024,
    bin_width_hz: 78_125,
    cadence_ms: 50,
    noise_floor_db: -92.0,
    steady_carrier_hz: 2_415_000_000,
    hop_from_hz: 2_437_000_000,
    hop_to_hz: 2_462_000_000,
    hop_time_ms: 7_500,
    weak_signal_hz: 2_426_000_000,
    weak_signal_snr_db: 5.0,
    burst_center_hz: 2_448_000_000,
    gap_start_ms: 10_000,
    gap_end_ms: 11_200,
};

pub(crate) fn db_to_lin(db: f64) -> f64 {
    10.0_f64.powf(db / 10.0)
}

pub(crate) fn lin_to_db(lin: f64) -> f32 {
    (10.0 * lin.max(1e-20).log10()) as f32
}

/// Realistic Hann-windowed narrowband carrier profile with authentic first sidelobes & skirt.
fn narrowband_profile(delta_bins: f64) -> f64 {
    let d = delta_bins.abs();
    if d < 0.01 {
        return 1.0;
    }
    // Mainlobe (~105 kHz RBW at 78.125 kHz bins)
    let main = if d < 6.0 {
        (-0.5 * (d / 1.35).powi(2)).exp()
    } else {
        0.0
    };
    // Hann first sidelobe (-31.5 dB near +/-4.6 bins) + subtle oscillator phase-noise Lorentzian skirt
    let sidelobe = if (2.8..=7.2).contains(&d) {
        let s = ((d - 4.6) / 1.1).powi(2);
        0.000_72 * (-0.5 * s).exp()
    } else {
        0.0
    };
    let skirt = if d < 18.0 {
        0.000_18 / (1.0 + (d / 2.2).powi(2))
    } else {
        0.0
    };
    (main + sidelobe + skirt).min(1.0)
}

/// Delicate sub-bin narrowband filament for weak beacon signal.
fn weak_beacon_profile(delta_bins: f64) -> f64 {
    let d = delta_bins.abs();
    if d < 5.0 {
        (-0.5 * (d / 1.15).powi(2)).exp()
    } else {
        0.0
    }
}

/// Flat-top raised-cosine OFDM-like wideband burst mask with subtle subcarrier ripple & ACPR skirts.
fn wideband_ofdm_profile(delta_bins: f64, slot_phase: f64) -> f64 {
    let d = delta_bins.abs();
    if d <= 28.0 {
        // Gentle +/-0.9 dB multi-subcarrier texture + tiny DC null notch
        let ripple = 1.0 + 0.14 * (delta_bins * 0.48 + slot_phase).cos();
        let dc_notch = if d < 1.5 { 0.86 } else { 1.0 };
        (ripple * dc_notch).clamp(0.65, 1.18)
    } else if d <= 40.0 {
        let frac = (d - 28.0) / 12.0;
        0.5 * (1.0 + (core::f64::consts::PI * frac).cos())
    } else if d <= 54.0 {
        // Subtle -26 dB adjacent-channel shoulder regrowth
        let frac = (d - 40.0) / 14.0;
        0.0028 * (1.0 - frac).powi(2)
    } else {
        0.0
    }
}

/// Generate `seefi_canonical_v1`: high-resolution 1024-bin x 320-sweep deterministic RF fixture.
///
/// Features steady CW carrier (2415 MHz), weak +5 dB persistent beacon (2426 MHz),
/// frequency-hopping carrier (2437 -> 2462 MHz at t = 7.50 s), wideband OFDM-like
/// pulsed bursts (2448 MHz), periodic telemetry pulses (2471 MHz), distant faint
/// channel-1 background bursts (2407 MHz), and an explicit blackout gap [10.00, 11.20 s).
pub fn generate_canonical_v1() -> Result<(CanonicalFixtureSpec, SpectrumTimeline), CoreError> {
    let spec = CANONICAL_V1_SPEC;
    let range = FrequencyRange::try_new(Hz::from_hz(spec.low_hz), Hz::from_hz(spec.high_hz))?;
    let bin_width = Hz::from_hz(spec.bin_width_hz);
    let cal = CalibrationState::Uncalibrated;
    let mut timeline = SpectrumTimeline::new(SourceKind::Synthetic, cal.clone());
    let mut rng = Pcg32::new(0x5EEF_1001_2026_1215, 0x0001_0001);

    let gain = GainConfig {
        rf_amp_enabled: false,
        lna_db: 16,
        vga_db: 20,
    };

    let noise_lin = db_to_lin(f64::from(spec.noise_floor_db));
    let steady_lin = db_to_lin(-46.0);
    let hop_lin = db_to_lin(-48.0);
    // Weak track sits +5.0 dB above noise floor -> total power = noise * 10^(5/10), so excess signal = (10^(5/10) - 1) * noise.
    let weak_excess_lin = noise_lin * (db_to_lin(f64::from(spec.weak_signal_snr_db)) - 1.0);
    let burst_lin = db_to_lin(-56.0);
    let pulse_lin = db_to_lin(-63.5);
    let faint_ch1_lin = noise_lin * (db_to_lin(4.2) - 1.0);

    let bin_of =
        |hz: u64| -> f64 { ((hz.saturating_sub(spec.low_hz)) as f64) / (spec.bin_width_hz as f64) };
    let steady_bin = bin_of(spec.steady_carrier_hz);
    let hop_from_bin = bin_of(spec.hop_from_hz);
    let hop_to_bin = bin_of(spec.hop_to_hz);
    let weak_bin = bin_of(spec.weak_signal_hz);
    let burst_bin = bin_of(spec.burst_center_hz);
    let pulse_bin = bin_of(2_471_000_000);
    let ch1_bin = bin_of(2_407_000_000);

    // Total 320 slots (0..16000 ms @ 50 ms cadence), with deliberate gap [10_000 ms, 11_200 ms).
    let mut gap_inserted = false;
    for slot in 0u64..320 {
        let t_ms = slot * spec.cadence_ms;
        if t_ms >= spec.gap_start_ms && t_ms < spec.gap_end_ms {
            if !gap_inserted {
                let gap = AcquisitionGap::try_new(
                    MonotonicNs::from_ms(spec.gap_start_ms),
                    MonotonicNs::from_ms(spec.gap_end_ms),
                    GapReason::IntentionalFixture,
                )?;
                timeline.push_gap(gap);
                gap_inserted = true;
            }
            continue;
        }

        let active_hop_bin = if t_ms < spec.hop_time_ms {
            hop_from_bin
        } else {
            hop_to_bin
        };

        // Subtle realistic slow fading modulation on active carriers (+/-0.4 dB).
        let t_s = (t_ms as f64) * 0.001;
        let steady_fade = db_to_lin(0.35 * (t_s * 0.85).sin());
        let hop_fade = db_to_lin(0.45 * (t_s * 1.15 + 0.7).cos());

        let burst_active = matches!(
            t_ms,
            1_800..=2_350
                | 5_050..=5_550
                | 8_350..=8_800
                | 11_450..=12_000
                | 13_750..=14_250
        );
        let pulse_active = (t_ms % 2_400) >= 600 && (t_ms % 2_400) <= 800;
        let faint_ch1_active = matches!(t_ms, 3_400..=4_250 | 12_300..=13_050);

        let slot_phase = (slot as f64) * 0.73;

        let mut bins = Vec::with_capacity(spec.num_bins);
        for b in 0..spec.num_bins {
            let bf = b as f64;
            let mut sig_lin = 0.0_f64;

            sig_lin += steady_lin * steady_fade * narrowband_profile(bf - steady_bin);
            sig_lin += hop_lin * hop_fade * narrowband_profile(bf - active_hop_bin);
            sig_lin += weak_excess_lin * weak_beacon_profile(bf - weak_bin);

            if burst_active {
                let d_burst = bf - burst_bin;
                if d_burst.abs() <= 54.0 {
                    sig_lin += burst_lin * wideband_ofdm_profile(d_burst, slot_phase);
                }
            }

            if pulse_active {
                let d_pulse = (bf - pulse_bin).abs();
                if d_pulse <= 10.0 {
                    let env = (-0.5 * (d_pulse / 3.2).powi(2)).exp();
                    sig_lin += pulse_lin * env;
                }
            }

            if faint_ch1_active {
                let d_ch1 = (bf - ch1_bin).abs();
                if d_ch1 <= 46.0 {
                    let env = if d_ch1 <= 34.0 {
                        1.0
                    } else {
                        0.5 * (1.0 + (core::f64::consts::PI * (d_ch1 - 34.0) / 12.0).cos())
                    };
                    sig_lin += faint_ch1_lin * env;
                }
            }

            // K = 10 averaged periodogram frames -> crisp ~1.35 dB noise texture matching SDR sweeps.
            let p_avg = rng.sample_averaged_bin_power(noise_lin, sig_lin, 10);
            bins.push(BinSample::try_value(lin_to_db(p_avg))?);
        }

        let row = SweepRow::try_new(
            TimestampPair {
                monotonic: MonotonicNs::from_ms(t_ms),
                wall_utc: None,
                provenance: TimestampProvenance::SyntheticDeterministic,
            },
            range,
            bin_width,
            &cal,
            Some(gain),
            bins,
        )?;
        let _ = timeline.push_sweep(row)?;
    }

    Ok((spec, timeline))
}

/// Fault counts injected into `seefi_faults_v1` for automated edge-case verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultFixtureSummary {
    /// Expected number of quarantined non-monotonic sweeps.
    pub expected_quarantined: u64,
    /// Expected total clipped bins across accepted sweeps.
    pub expected_clipped_bins: u32,
    /// Expected total missing bins across accepted sweeps.
    pub expected_missing_bins: u32,
    /// Expected number of gain-change transitions flagged.
    pub expected_gain_changes: u32,
    /// Expected number of explicit gap intervals.
    pub expected_gaps: u32,
}

/// Generate `seefi_faults_v1`: exercises non-monotonic quarantine, clipping, missing bins, gain steps, and disconnect gaps.
pub fn generate_faults_v1() -> Result<(FaultFixtureSummary, SpectrumTimeline), CoreError> {
    let range = FrequencyRange::try_new(Hz::from_mhz(2_400), Hz::from_mhz(2_440))?;
    let bin_width = Hz::from_khz(625);
    let num_bins = 64usize;
    let cal = CalibrationState::Uncalibrated;
    let mut timeline = SpectrumTimeline::new(SourceKind::Synthetic, cal.clone());
    let mut rng = Pcg32::new(0xFA01_7001_2026_1215, 0x0002_0002);
    let noise_lin = db_to_lin(-90.0);

    let gain_low = GainConfig {
        rf_amp_enabled: false,
        lna_db: 16,
        vga_db: 16,
    };
    let gain_high = GainConfig {
        rf_amp_enabled: false,
        lna_db: 32,
        vga_db: 24,
    };

    let make_bins =
        |rng: &mut Pcg32, clipped: bool, missing: bool| -> Result<Vec<BinSample>, CoreError> {
            let mut bins = Vec::with_capacity(num_bins);
            for i in 0..num_bins {
                if missing && (20..24).contains(&i) {
                    bins.push(BinSample::Missing);
                } else if clipped && (10..12).contains(&i) {
                    bins.push(BinSample::try_clipped(-0.5)?);
                } else {
                    let p = rng.sample_averaged_bin_power(noise_lin, 0.0, 8);
                    bins.push(BinSample::try_value(lin_to_db(p))?);
                }
            }
            Ok(bins)
        };

    // Slots 0..5 normal
    for slot in 0u64..5 {
        let bins = make_bins(&mut rng, false, false)?;
        let row = SweepRow::try_new(
            TimestampPair {
                monotonic: MonotonicNs::from_ms(slot * 100),
                wall_utc: None,
                provenance: TimestampProvenance::SyntheticDeterministic,
            },
            range,
            bin_width,
            &cal,
            Some(gain_low),
            bins,
        )?;
        let _ = timeline.push_sweep(row)?;
    }

    // Inject non-monotonic arrival (250 ms < 400 ms) -> quarantined
    let bad_row = SweepRow::try_new(
        TimestampPair {
            monotonic: MonotonicNs::from_ms(250),
            wall_utc: None,
            provenance: TimestampProvenance::SyntheticDeterministic,
        },
        range,
        bin_width,
        &cal,
        Some(gain_low),
        make_bins(&mut rng, false, false)?,
    )?;
    let outcome = timeline.push_sweep(bad_row)?;
    debug_assert_eq!(outcome, AppendOutcome::QuarantinedNonMonotonic);

    // Slot 5 (500 ms): clipped (2 bins) + missing (4 bins)
    let row5 = SweepRow::try_new(
        TimestampPair {
            monotonic: MonotonicNs::from_ms(500),
            wall_utc: None,
            provenance: TimestampProvenance::SyntheticDeterministic,
        },
        range,
        bin_width,
        &cal,
        Some(gain_low),
        make_bins(&mut rng, true, true)?,
    )?;
    let _ = timeline.push_sweep(row5)?;

    // Explicit disconnect gap [500 ms, 1200 ms)
    timeline.push_gap(AcquisitionGap::try_new(
        MonotonicNs::from_ms(500),
        MonotonicNs::from_ms(1_200),
        GapReason::DeviceDisconnect,
    )?);

    // Slot 6 (1300 ms): gain changed to gain_high
    let row6 = SweepRow::try_new(
        TimestampPair {
            monotonic: MonotonicNs::from_ms(1_300),
            wall_utc: None,
            provenance: TimestampProvenance::SyntheticDeterministic,
        },
        range,
        bin_width,
        &cal,
        Some(gain_high),
        make_bins(&mut rng, false, false)?,
    )?;
    let _ = timeline.push_sweep(row6)?;

    let summary = FaultFixtureSummary {
        expected_quarantined: 1,
        expected_clipped_bins: 2,
        expected_missing_bins: 4,
        expected_gain_changes: 1,
        expected_gaps: 1,
    };
    Ok((summary, timeline))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{generate_canonical_v1, generate_faults_v1};
    use crate::spectrum::TimelineEntry;

    #[test]
    fn canonical_fixture_is_deterministic_and_has_expected_gap() {
        let (spec_a, tl_a) = generate_canonical_v1().unwrap();
        let (spec_b, tl_b) = generate_canonical_v1().unwrap();
        assert_eq!(spec_a, spec_b);
        assert_eq!(tl_a, tl_b);

        let gap_count = tl_a
            .entries()
            .iter()
            .filter(|e| matches!(e, TimelineEntry::Gap(_)))
            .count();
        assert_eq!(gap_count, 1);
    }

    #[test]
    fn fault_fixture_surfaces_all_injected_anomalies() {
        let (expected, tl) = generate_faults_v1().unwrap();
        assert_eq!(
            tl.quarantined_non_monotonic_count(),
            expected.expected_quarantined
        );

        let mut clipped = 0u32;
        let mut missing = 0u32;
        let mut gain_changes = 0u32;
        let mut gaps = 0u32;
        for entry in tl.entries() {
            match entry {
                TimelineEntry::Sweep(row) => {
                    clipped += row.quality().clipped_bins;
                    missing += row.quality().missing_bins;
                    if row.quality().gain_changed {
                        gain_changes += 1;
                    }
                }
                TimelineEntry::Gap(_) => gaps += 1,
            }
        }
        assert_eq!(clipped, expected.expected_clipped_bins);
        assert_eq!(missing, expected.expected_missing_bins);
        assert_eq!(gain_changes, expected.expected_gain_changes);
        assert_eq!(gaps, expected.expected_gaps);
    }
}
