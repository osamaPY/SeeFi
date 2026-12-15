//! Physics-grounded multi-day synthetic Wi-Fi CSI suite for Track 2 (Issue #1) validation.
//!
//! Models an owned 20 MHz 5.18 GHz link (52 active OFDM subcarriers, 312.5 kHz spacing,
//! 200 Hz deterministic sounding cadence) with realistic COTS impairments:
//! - Static room multipath phasor `H_s(f_k)` across 5 specular indoor paths,
//! - Dynamic moving-target reflection `H_d(t, f_k)` governed by bistatic path length `d(t)`,
//! - Random per-packet PLL/CFO phase offset and linear PDD/SFO phase slope across subcarriers,
//! - Multiplicative discrete AGC steps (+3 dB),
//! - Separate Day 1 (calibration/freeze) and Day 2 (blind whole-session holdout) regimes.

use core::f64::consts::TAU;

use crate::csi_frame::{CsiFrame, CsiSession, CsiSessionLabel};
use crate::error::CoreError;
use crate::provenance::SourceKind;
use crate::units::{MonotonicNs, TimestampPair, TimestampProvenance};

const NUM_SUBCARRIERS: usize = 52;
const CENTER_FREQ_HZ: f64 = 5_180_000_000.0;
const SUBCARRIER_SPACING_HZ: f64 = 312_500.0;
const SPEED_OF_LIGHT: f64 = 299_792_458.0;

#[derive(Debug, Clone)]
struct CsiRng {
    state: u64,
    inc: u64,
}

impl CsiRng {
    fn new(seed: u64, stream: u64) -> Self {
        let mut r = Self {
            state: 0,
            inc: (stream << 1) | 1,
        };
        let _ = r.next_u32();
        r.state = r.state.wrapping_add(seed);
        let _ = r.next_u32();
        r
    }

    fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(self.inc);
        let xs = (((old >> 18) ^ old) >> 27) as u32;
        xs.rotate_right((old >> 59) as u32)
    }

    fn next_f64(&mut self) -> f64 {
        ((f64::from(self.next_u32()) + 0.5) / 4_294_967_296.0).clamp(1e-12, 1.0)
    }

    fn next_normal_pair(&mut self) -> (f64, f64) {
        let u1 = self.next_f64();
        let u2 = self.next_f64();
        let rad = (-2.0 * u1.ln()).sqrt();
        let th = TAU * u2;
        (rad * th.cos(), rad * th.sin())
    }
}

/// Complete Day 1 (calibration) + Day 2 (blind holdout) synthetic CSI benchmark bank.
#[derive(Debug, Clone)]
pub struct SyntheticCsiBank {
    /// Day-1 sessions used strictly to select subcarriers and freeze detector thresholds.
    pub day1_calibration: Vec<CsiSession>,
    /// Day-2 blind sessions evaluated with zero retuning.
    pub day2_holdout: Vec<CsiSession>,
}

/// Generate the canonical deterministic multi-day synthetic CSI evaluation suite.
pub fn generate_synthetic_csi_bank() -> Result<SyntheticCsiBank, CoreError> {
    let day1 = vec![
        synthesize_session("day1-quiet-empty", 1, CsiSessionLabel::QuietEmpty, 800, 101)?,
        synthesize_session(
            "day1-quiet-static",
            1,
            CsiSessionLabel::QuietStaticObject,
            600,
            102,
        )?,
        synthesize_session(
            "day1-fixture-radial",
            1,
            CsiSessionLabel::FixtureMotionRadial,
            800,
            103,
        )?,
    ];

    let day2 = vec![
        synthesize_session(
            "day2-quiet-empty",
            2,
            CsiSessionLabel::QuietEmpty,
            1000,
            201,
        )?,
        synthesize_session(
            "day2-quiet-static",
            2,
            CsiSessionLabel::QuietStaticObject,
            1000,
            202,
        )?,
        synthesize_session(
            "day2-fixture-radial-a",
            2,
            CsiSessionLabel::FixtureMotionRadial,
            800,
            203,
        )?,
        synthesize_session(
            "day2-fixture-radial-b",
            2,
            CsiSessionLabel::FixtureMotionRadial,
            800,
            204,
        )?,
        synthesize_session(
            "day2-fixture-blindspot",
            2,
            CsiSessionLabel::FixtureMotionTangentialBlindSpot,
            800,
            205,
        )?,
        synthesize_session(
            "day2-neg-agc-jump",
            2,
            CsiSessionLabel::NegativeControlAgcJump,
            800,
            206,
        )?,
        synthesize_session(
            "day2-neg-fan",
            2,
            CsiSessionLabel::NegativeControlFan,
            800,
            207,
        )?,
        synthesize_session(
            "day2-neg-packet-drop",
            2,
            CsiSessionLabel::NegativeControlPacketDrop,
            400,
            208,
        )?,
        synthesize_session(
            "day2-neg-layout-shift",
            2,
            CsiSessionLabel::NegativeControlLayoutShift,
            800,
            209,
        )?,
        synthesize_session(
            "day2-neg-spillover",
            2,
            CsiSessionLabel::NegativeControlOutOfZoneSpillover,
            800,
            210,
        )?,
    ];

    Ok(SyntheticCsiBank {
        day1_calibration: day1,
        day2_holdout: day2,
    })
}

fn synthesize_session(
    id: &str,
    day_index: u32,
    label: CsiSessionLabel,
    num_frames: usize,
    seed: u64,
) -> Result<CsiSession, CoreError> {
    let mut rng = CsiRng::new(0xC510_2026_0000_0000 ^ seed, seed * 17 + 3);
    let cadence_ms: u64 = if label == CsiSessionLabel::NegativeControlPacketDrop {
        25 // 40 Hz (< 100 Hz Nyquist minimum -> triggers Abstain(InsufficientPacketRate))
    } else {
        5 // 200 Hz steady deterministic sounding
    };
    let motion_onset_frame: usize = 200;
    let motion_onset_ms = if label.is_target_motion() {
        Some((motion_onset_frame as u64) * cadence_ms)
    } else {
        None
    };

    // Static multipath geometry (5 indoor reflections matching IEEE 802.11 TGn Model B/C
    // RMS delay spread ~18 ns): direct LOS + wall, ceiling, furniture, and far-wall bounces.
    // Day 2 adds benign tiny diurnal thermal drift (+0.4 mm path drift) inside the qualified
    // envelope, whereas `NegativeControlLayoutShift` displaces reflectors by >= lambda/2 (5.5 cm).
    let diurnal_shift_m = if day_index >= 2 { 0.0004 } else { 0.0 };
    let mut static_paths: [(f64, f64); 5] = [
        (4.000 / SPEED_OF_LIGHT, 1.00), // Direct LOS (4.0 m)
        ((6.820 + diurnal_shift_m) / SPEED_OF_LIGHT, 0.48), // Side wall reflection
        ((9.450 + diurnal_shift_m) / SPEED_OF_LIGHT, 0.34), // Floor/ceiling bounce
        ((13.210 - diurnal_shift_m) / SPEED_OF_LIGHT, 0.24), // Desk/cabinet scatter
        ((17.500 + diurnal_shift_m) / SPEED_OF_LIGHT, 0.16), // Far wall bounce
    ];

    if label == CsiSessionLabel::QuietStaticObject {
        // Stationary object adds a tiny constant static perturbation indistinguishable from
        // normal inter-session baseline (must NOT trigger false alarms; stillness != empty).
        static_paths[3].1 = 0.25;
    } else if label == CsiSessionLabel::NegativeControlLayoutShift {
        // Chair/antenna displaced by >= lambda/2 (~5.5 cm) -> strong static multipath distortion.
        static_paths[1].0 = 6.875 / SPEED_OF_LIGHT;
        static_paths[1].1 = 0.78;
        static_paths[2].0 = 9.515 / SPEED_OF_LIGHT;
        static_paths[2].1 = 0.56;
    }

    let mut frames = Vec::with_capacity(num_frames);
    let noise_sigma = 0.018_f64;

    for n in 0..num_frames {
        let t_ms = (n as u64) * cadence_ms;
        let t_s = (t_ms as f64) / 1000.0;

        // COTS hardware impairments: random PLL/CFO common phase + PDD linear phase slope per frame.
        let cfo_phase = (rng.next_f64() - 0.5) * TAU;
        let pdd_sec = (rng.next_f64() - 0.5) * 80e-9; // +/- 40 ns packet detection jitter

        // Multiplicative AGC gain step (+3 dB = 1.414x amplitude) mid-session on NegativeControlAgcJump.
        let (agc_linear, agc_db) =
            if label == CsiSessionLabel::NegativeControlAgcJump && (n / 120) % 2 == 1 {
                (core::f64::consts::SQRT_2, 21i8)
            } else {
                (1.0, 18i8)
            };

        let mut subcarriers = Vec::with_capacity(NUM_SUBCARRIERS);
        for k in 0..NUM_SUBCARRIERS {
            let k_signed = (k as f64) - ((NUM_SUBCARRIERS as f64) / 2.0);
            let f_k = CENTER_FREQ_HZ + k_signed * SUBCARRIER_SPACING_HZ;

            // Static channel sum H_s(f_k)
            let mut h_re = 0.0_f64;
            let mut h_im = 0.0_f64;
            for &(tau_p, amp_p) in &static_paths {
                let ph = -TAU * f_k * tau_p;
                h_re += amp_p * ph.cos();
                h_im += amp_p * ph.sin();
            }

            // Dynamic component H_d(t, f_k) per experimental regime.
            let active = n >= motion_onset_frame;
            match label {
                CsiSessionLabel::FixtureMotionRadial if active => {
                    // Vertical conducting cylinder moving off-axis at v = 0.28 m/s across Fresnel zones
                    // (bistatic excess ~2.25 m past LOS -> genuine frequency-selective dispersion across
                    // 20 MHz subcarriers, ~9.7 Hz Doppler at 5.18 GHz, DSR ~ -14 dB).
                    let dt_motion =
                        t_s - ((motion_onset_frame as f64) * (cadence_ms as f64) / 1000.0);
                    let path_m = 6.25 + 0.56 * dt_motion;
                    let amp_d = 0.22;
                    let ph = -TAU * f_k * (path_m / SPEED_OF_LIGHT);
                    h_re += amp_d * ph.cos();
                    h_im += amp_d * ph.sin();
                }
                CsiSessionLabel::FixtureMotionTangentialBlindSpot if active => {
                    // Tangential glide nearly parallel to Fresnel ellipsoid: tiny path-length drift
                    // (~0.012 m/s) + weak amplitude near quadrature extremum -> physically hard target.
                    let dt_motion =
                        t_s - ((motion_onset_frame as f64) * (cadence_ms as f64) / 1000.0);
                    let path_m = 6.25 + 0.012 * dt_motion;
                    let amp_d = 0.020;
                    let ph = -TAU * f_k * (path_m / SPEED_OF_LIGHT);
                    h_re += amp_d * ph.cos();
                    h_im += amp_d * ph.sin();
                }
                CsiSessionLabel::NegativeControlFan => {
                    // Small distant desk fan blade perturbation: weak fast 35 Hz micro-Doppler.
                    let path_m = 6.20 + 0.002 * (TAU * 35.0 * t_s).sin();
                    let amp_d = 0.012;
                    let ph = -TAU * f_k * (path_m / SPEED_OF_LIGHT);
                    h_re += amp_d * ph.cos();
                    h_im += amp_d * ph.sin();
                }
                CsiSessionLabel::NegativeControlOutOfZoneSpillover if active => {
                    // Adjacent-room motion attenuated by wall + extra bistatic range cliff (DSR ~ -34 dB).
                    let dt_motion =
                        t_s - ((motion_onset_frame as f64) * (cadence_ms as f64) / 1000.0);
                    let path_m = 9.40 + 0.45 * dt_motion;
                    let amp_d = 0.020;
                    let ph = -TAU * f_k * (path_m / SPEED_OF_LIGHT);
                    h_re += amp_d * ph.cos();
                    h_im += amp_d * ph.sin();
                }
                _ => {}
            }

            // Apply COTS phase impairments (CFO + PDD slope) & AGC amplitude multiplier + thermal noise.
            let imp_phase = cfo_phase - TAU * (k_signed * SUBCARRIER_SPACING_HZ) * pdd_sec;
            let (cp, sp) = (imp_phase.cos(), imp_phase.sin());
            let rot_re = h_re * cp - h_im * sp;
            let rot_im = h_re * sp + h_im * cp;
            let (nr, ni) = rng.next_normal_pair();
            let final_re = (agc_linear * rot_re + noise_sigma * nr) as f32;
            let final_im = (agc_linear * rot_im + noise_sigma * ni) as f32;
            subcarriers.push((final_re, final_im));
        }

        frames.push(CsiFrame::try_new(
            TimestampPair {
                monotonic: MonotonicNs::from_ms(t_ms),
                wall_utc: None,
                provenance: TimestampProvenance::SyntheticDeterministic,
            },
            subcarriers,
            Some(agc_db),
            Some(0),
            36,
            20,
            Some(0),
        )?);
    }

    Ok(CsiSession {
        session_id: id.to_owned(),
        day_index,
        source: SourceKind::Synthetic,
        label,
        motion_onset_ms,
        frames,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::generate_synthetic_csi_bank;

    #[test]
    fn synthetic_csi_bank_is_deterministic_and_strictly_day_separated() {
        let bank_a = generate_synthetic_csi_bank().unwrap();
        let bank_b = generate_synthetic_csi_bank().unwrap();
        assert_eq!(bank_a.day1_calibration, bank_b.day1_calibration);
        assert_eq!(bank_a.day2_holdout, bank_b.day2_holdout);
        assert!(bank_a.day1_calibration.iter().all(|s| s.day_index == 1));
        assert!(bank_a.day2_holdout.iter().all(|s| s.day_index == 2));
    }
}
