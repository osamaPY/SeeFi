//! Wi-Fi motion detector based on how long channel changes last.
//!
//! When something moves, each reading of the channel resembles the one 50 ms before it, less so
//! the one 100 ms before it. Receiver noise resembles neither. Slow changes, such as warming
//! electronics, resemble both equally. So the detector scores
//!
//! ```text
//! covariance at 50 ms  -  covariance at 100 ms
//! ```
//!
//! summed over all subcarriers and measured on 4 s windows. Noise and slow drift cancel, whatever
//! their level, and motion remains.
//!
//! Two thresholds come from about a minute of quiet, in robust standard deviations above the median
//! score. An alarm starts above 20 and lasts while the score stays above 8. Weak disturbances in an
//! empty room rarely reach the first, and a person who walks out of the strongest zone still holds
//! the second. The median and the median absolute deviation ignore short disturbances during
//! calibration, which would push a threshold based on the largest score out of reach.
//!
//! The score weights slow movement less: at the same size, a change that repeats every 1.3 s scores
//! about a quarter of one that repeats every half second.
//!
//! "No change" never means the room is empty: a person sitting still may not show.

use crate::csi::{AbstainReason, MotionVerdict};
use crate::csi_detectors::{WindowVerdict, median_f64};
use crate::csi_frame::CsiFrame;
use crate::error::CoreError;

/// Identifier of the detector with two thresholds, used in verdicts and receipts.
pub const DETECTOR_ID: &str = "b6-lag-two-level";
/// Identifier of the first version, which starts and holds an alarm at the same threshold.
pub const SINGLE_LEVEL_ID: &str = "b5-lag-covariance";

/// Readings are averaged into steps of this length.
const STEP_MS: u64 = 50;
/// Steps in one window (4 s).
const WINDOW: usize = 80;
/// Steps between windows (0.5 s).
const HOP: usize = 10;
/// Steps that must hold at least one reading. Below this the window is unavailable.
const MIN_FILLED: usize = 48;
/// Robust standard deviations above the quiet median that keep an alarm going.
const HOLD_SIGMAS: f64 = 8.0;
/// Robust standard deviations above the quiet median that start an alarm.
const TRIGGER_SIGMAS: f64 = 20.0;
/// Quiet windows needed to calibrate: 20 s beyond the first window.
const MIN_QUIET_WINDOWS: usize = 40;

/// A motion detector calibrated on a quiet link.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionDetector {
    hold: f64,
    trigger: f64,
}

impl MotionDetector {
    /// Calibrate on recordings made while nothing moved near the link.
    pub fn calibrate(quiet: &[&[CsiFrame]]) -> Result<Self, CoreError> {
        let scores: Vec<f64> = quiet
            .iter()
            .flat_map(|frames| windows(frames))
            .filter_map(|(_, _, score)| score)
            .collect();
        if scores.len() < MIN_QUIET_WINDOWS {
            return Err(CoreError::Format(format!(
                "motion calibration needs about 30 s of quiet at 20 or more frames per second, \
                 but only {} usable windows were found",
                scores.len()
            )));
        }
        let median = median_f64(&scores);
        let spread: Vec<f64> = scores.iter().map(|s| (s - median).abs()).collect();
        // Identical readings have no spread. The floor keeps rounding errors from alarming.
        let sigma = (1.4826 * median_f64(&spread)).max(1e-9);
        Ok(Self {
            hold: median + HOLD_SIGMAS * sigma,
            trigger: median + TRIGGER_SIGMAS * sigma,
        })
    }

    /// The first version of this detector: an alarm starts and ends at the lower threshold.
    #[must_use]
    pub const fn single_level(self) -> Self {
        Self {
            hold: self.hold,
            trigger: self.hold,
        }
    }

    /// Judge one continuous recording, one verdict every half second.
    #[must_use]
    pub fn score(self, frames: &[CsiFrame]) -> Vec<WindowVerdict> {
        let baseline_id = if self.trigger == self.hold {
            SINGLE_LEVEL_ID
        } else {
            DETECTOR_ID
        };
        let mut alarm = false;
        windows(frames)
            .into_iter()
            .map(|(start, end, score)| {
                let limit = if alarm { self.hold } else { self.trigger };
                // An unavailable window ends the alarm: nothing shows that motion continued.
                alarm = score.is_some_and(|s| s > limit);
                WindowVerdict {
                    window_start_ms: start,
                    window_end_ms: end,
                    verdict: match score {
                        None => MotionVerdict::Abstain(AbstainReason::InsufficientPacketRate),
                        Some(score) if alarm => {
                            MotionVerdict::ChangeDetected { score, baseline_id }
                        }
                        Some(score) => MotionVerdict::NoChangeDetected { score, baseline_id },
                    },
                }
            })
            .collect()
    }
}

/// Start, end and score of each window. A window with too few readings has no score.
fn windows(frames: &[CsiFrame]) -> Vec<(u64, u64, Option<f64>)> {
    let ms = |f: &CsiFrame| f.timestamp.monotonic.as_ns() / 1_000_000;
    let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
        return Vec::new();
    };
    let (t0, carriers) = (ms(first), first.subcarriers().len());
    let steps = (ms(last).saturating_sub(t0) / STEP_MS) as usize + 1;

    let mut out = Vec::new();
    // Steps of the current window, oldest first. `None` where no reading arrived.
    let mut buf: std::collections::VecDeque<Option<Vec<f64>>> =
        std::collections::VecDeque::with_capacity(WINDOW);
    let mut frames = frames.iter().peekable();
    for step in 0..steps {
        let end_ms = t0 + (step as u64 + 1) * STEP_MS;
        let mut sum = vec![0.0f64; carriers];
        let mut n = 0u32;
        while let Some(f) = frames.next_if(|f| ms(f) < end_ms) {
            // Dividing by the frame's own strength removes receiver gain changes.
            let amps = f.normalized_amplitudes();
            // A frame without any signal is not a reading.
            if amps.len() == carriers && amps.iter().any(|a| *a > 0.0) {
                sum.iter_mut().zip(&amps).for_each(|(s, a)| *s += a);
                n += 1;
            }
        }
        if buf.len() == WINDOW {
            buf.pop_front();
        }
        buf.push_back((n > 0).then(|| {
            sum.iter_mut().for_each(|s| *s /= f64::from(n));
            sum
        }));
        if buf.len() == WINDOW && (step + 1 - WINDOW).is_multiple_of(HOP) {
            let score = lag_score(buf.make_contiguous(), carriers);
            out.push((end_ms - WINDOW as u64 * STEP_MS, end_ms, score));
        }
    }
    out
}

fn lag_score(steps: &[Option<Vec<f64>>], carriers: usize) -> Option<f64> {
    let filled = steps.iter().flatten().count();
    if filled < MIN_FILLED {
        return None;
    }
    let mut mean = vec![0.0f64; carriers];
    for row in steps.iter().flatten() {
        mean.iter_mut().zip(row).for_each(|(m, v)| *m += v);
    }
    mean.iter_mut().for_each(|m| *m /= filled as f64);

    let covariance = |lag: usize| {
        let mut total = 0.0f64;
        let mut pairs = 0u32;
        for (a, b) in steps.iter().zip(&steps[lag..]) {
            if let (Some(a), Some(b)) = (a, b) {
                pairs += 1;
                for ((x, y), m) in a.iter().zip(b).zip(&mean) {
                    total += (x - m) * (y - m);
                }
            }
        }
        (pairs > 0).then(|| total / f64::from(pairs))
    };
    Some(covariance(1)? - covariance(2)?)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::units::{MonotonicNs, TimestampPair, TimestampProvenance};

    #[derive(Clone, Copy)]
    struct Link {
        rate_hz: u64,
        noise: f64,
        /// Amplitude and frequency of a wandering reflection.
        motion: (f64, f64),
        /// Slow change over the whole recording.
        drift: f64,
        seed: u32,
    }

    const QUIET: Link = Link {
        rate_hz: 20,
        noise: 0.05,
        motion: (0.0, 0.0),
        drift: 0.0,
        seed: 1,
    };

    fn record(link: Link, seconds: u64) -> Vec<CsiFrame> {
        let mut seed = link.seed;
        let mut noise = || {
            // Sum of uniforms: close enough to normal, and repeatable.
            (0..12)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    f64::from(seed >> 8) / 16_777_216.0
                })
                .sum::<f64>()
                - 6.0
        };
        let count = seconds * link.rate_hz;
        (0..count)
            .map(|i| {
                let t = i as f64 / link.rate_hz as f64;
                // Gain steps must not matter.
                let gain = if (i / 37) % 2 == 0 { 1.0 } else { 1.6 };
                let carriers = (0..52)
                    .map(|k| {
                        let k = f64::from(k);
                        let (amp, hz) = link.motion;
                        let path = (std::f64::consts::TAU * hz * t + k * 0.12).sin();
                        let slow = link.drift * t / seconds as f64 * (k * 0.2).cos();
                        let a = 1.0 + 0.3 * (k * 0.3).sin() + amp * path + slow;
                        ((gain * (a + link.noise * noise())) as f32, 0.0)
                    })
                    .collect();
                CsiFrame::try_new(
                    TimestampPair {
                        monotonic: MonotonicNs::from_ms(i * 1000 / link.rate_hz),
                        wall_utc: None,
                        provenance: TimestampProvenance::SyntheticDeterministic,
                    },
                    carriers,
                    None,
                    None,
                    1,
                    20,
                    None,
                )
                .unwrap()
            })
            .collect()
    }

    fn alarm_share(d: MotionDetector, frames: &[CsiFrame]) -> f64 {
        let v = d.score(frames);
        let alarms = v
            .iter()
            .filter(|w| matches!(w.verdict, MotionVerdict::ChangeDetected { .. }))
            .count();
        alarms as f64 / v.len() as f64
    }

    #[test]
    fn motion_alarms_while_noise_drift_and_gain_steps_do_not() {
        for rate_hz in [20, 100] {
            let quiet = Link { rate_hz, ..QUIET };
            let d = MotionDetector::calibrate(&[&record(quiet, 60)]).unwrap();
            for (size, hz) in [(0.16, 0.8), (0.08, 2.0), (0.08, 4.0)] {
                let walk = Link {
                    motion: (size, hz),
                    seed: 2,
                    ..quiet
                };
                assert!(
                    alarm_share(d, &record(walk, 60)) > 0.95,
                    "{rate_hz} Hz, {hz} Hz"
                );
            }
            let again = Link { seed: 3, ..quiet };
            assert!(alarm_share(d, &record(again, 600)) < 0.01, "{rate_hz} Hz");
            let drift = Link {
                drift: 0.3,
                ..again
            };
            assert!(alarm_share(d, &record(drift, 60)) == 0.0, "{rate_hz} Hz");
        }
    }

    #[test]
    fn a_disturbance_during_calibration_does_not_blind_the_detector() {
        let mut quiet = record(QUIET, 60);
        let burst = record(
            Link {
                motion: (0.3, 2.0),
                seed: 4,
                ..QUIET
            },
            60,
        );
        quiet[400..600].clone_from_slice(&burst[400..600]);
        let d = MotionDetector::calibrate(&[&quiet]).unwrap();
        let walk = record(
            Link {
                motion: (0.08, 2.0),
                seed: 5,
                ..QUIET
            },
            60,
        );
        assert!(alarm_share(d, &walk) > 0.95);
    }

    #[test]
    fn missing_readings_make_a_window_unavailable_and_short_calibration_is_refused() {
        let quiet = record(QUIET, 60);
        assert!(MotionDetector::calibrate(&[&quiet[..400]]).is_err());
        assert!(MotionDetector::calibrate(&[&[]]).is_err());
        let d = MotionDetector::calibrate(&[&quiet]).unwrap();
        // One reading in three leaves too little to judge.
        let sparse: Vec<CsiFrame> = quiet.iter().step_by(3).cloned().collect();
        let v = d.score(&sparse);
        assert!(!v.is_empty() && v.iter().all(|w| w.verdict.is_unavailable()));
        assert!(d.score(&quiet[..10]).is_empty());
    }

    #[test]
    fn weak_motion_holds_an_alarm_but_does_not_start_one() {
        let d = MotionDetector::calibrate(&[&record(QUIET, 60)]).unwrap();
        let weak = Link {
            motion: (0.05, 2.0),
            seed: 6,
            ..QUIET
        };
        let mut frames = record(weak, 60);
        // The weak movement alone lies between the two thresholds.
        assert_eq!(alarm_share(d, &frames), 0.0);
        assert!(alarm_share(d.single_level(), &frames) > 0.8);
        let strong = record(
            Link {
                motion: (0.1, 2.0),
                seed: 7,
                ..QUIET
            },
            60,
        );
        frames[200..400].clone_from_slice(&strong[200..400]);
        let v = d.score(&frames);
        let alarm = |w: &WindowVerdict| matches!(w.verdict, MotionVerdict::ChangeDetected { .. });
        let first = v.iter().position(alarm).unwrap();
        assert!(
            (10_000..14_000).contains(&v[first].window_end_ms),
            "{first}"
        );
        // Strong movement ended at 20 s, and windows that begin later still alarm.
        assert!(
            v[first..]
                .iter()
                .any(|w| w.window_start_ms > 21_000 && alarm(w))
        );
    }
}
