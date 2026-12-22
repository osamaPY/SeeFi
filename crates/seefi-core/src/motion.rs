//! Wi-Fi motion detector that needs no calibration.
//!
//! When something moves, each reading of the channel resembles the one 50 ms before it. Receiver
//! noise does not. Very slow changes, such as warming electronics, resemble all recent readings
//! equally. So the detector measures which share of the channel's variation is motion:
//!
//! ```text
//! covariance at 50 ms  -  mean covariance at 100, 150, ... 800 ms
//! ---------------------------------------------------------------
//!                           variance
//! ```
//!
//! summed over all subcarriers and measured on 4 s windows. The share is near 0 for noise or drift
//! alone, whatever the signal level, and typically 0.3 to 0.8 while someone walks. An alarm starts
//! above [`TRIGGER`] and lasts while the share stays above [`HOLD`].
//!
//! Ripples faster than about 3.5 per second look like noise at these lags. All recordings used so
//! far are from 2.4 GHz. Channels at 5 GHz change about twice as fast for the same movement.
//!
//! Anything that moves counts: a fan, a curtain, or someone in the next room. "No change" never
//! means the room is empty, because a person sitting still may not show. Two earlier versions
//! failed tests on recordings they had not seen, and this one has not been tested that way yet
//! (docs/field-evidence.md).

use std::collections::VecDeque;

use crate::csi::{AbstainReason, MotionVerdict};
use crate::csi_detectors::WindowVerdict;
use crate::csi_frame::CsiFrame;

/// Identifier used in verdicts and receipts.
pub const DETECTOR_ID: &str = "b7-motion-share";
/// Share of the variation that starts an alarm.
pub const TRIGGER: f64 = 0.35;
/// Share of the variation that keeps an alarm going.
pub const HOLD: f64 = 0.2;

/// Readings are averaged into steps of this length.
const STEP_MS: u64 = 50;
/// Steps in one window (4 s).
const WINDOW: usize = 80;
/// Steps between windows (0.5 s).
const HOP: u64 = 10;
/// Steps that must hold at least one reading. Below this the window is unavailable.
const MIN_FILLED: usize = 48;
/// Longest lag compared, in steps (0.8 s).
const MAX_LAG: usize = 16;

/// Judge one continuous recording, one verdict every half second.
#[must_use]
pub fn detect_motion(frames: &[CsiFrame]) -> Vec<WindowVerdict> {
    let mut monitor = MotionMonitor::default();
    let mut out: Vec<WindowVerdict> = frames.iter().flat_map(|f| monitor.push(f)).collect();
    out.extend(monitor.finish());
    out
}

/// Judges a stream of frames as they arrive.
#[derive(Debug, Clone, Default)]
pub struct MotionMonitor {
    windows: Windows,
    alarm: bool,
}

impl MotionMonitor {
    /// Add one frame. Returns the verdicts of windows that ended before it.
    pub fn push(&mut self, frame: &CsiFrame) -> Vec<WindowVerdict> {
        let ended = self.windows.push(frame);
        ended.into_iter().map(|w| self.judge(w)).collect()
    }

    /// End the stream. Returns the verdict of the last window if it is complete.
    pub fn finish(&mut self) -> Option<WindowVerdict> {
        self.windows.close_step().map(|w| self.judge(w))
    }

    fn judge(&mut self, w: Window) -> WindowVerdict {
        let limit = if self.alarm { HOLD } else { TRIGGER };
        // An unavailable window ends the alarm: nothing shows that motion continued.
        self.alarm = w.score.is_some_and(|s| s > limit);
        let baseline_id = DETECTOR_ID;
        WindowVerdict {
            window_start_ms: w.end_ms - WINDOW as u64 * STEP_MS,
            window_end_ms: w.end_ms,
            verdict: match w.score {
                None => MotionVerdict::Abstain(AbstainReason::InsufficientPacketRate),
                Some(score) if self.alarm => MotionVerdict::ChangeDetected { score, baseline_id },
                Some(score) => MotionVerdict::NoChangeDetected { score, baseline_id },
            },
        }
    }
}

/// Motion share of one window. `None` if it holds too few readings.
#[derive(Debug, Clone, Copy)]
struct Window {
    end_ms: u64,
    score: Option<f64>,
}

/// Turns frames into scored windows.
#[derive(Debug, Clone, Default)]
struct Windows {
    /// Time of the first frame.
    start_ms: u64,
    /// Steps completed.
    closed: u64,
    /// Sum and count of the readings in the current step.
    sum: Vec<f64>,
    readings: u32,
    /// The last [`WINDOW`] steps, oldest first. `None` where no reading arrived.
    steps: VecDeque<Option<Vec<f64>>>,
}

impl Windows {
    fn push(&mut self, frame: &CsiFrame) -> Vec<Window> {
        let ms = frame.timestamp.monotonic.as_ns() / 1_000_000;
        if self.sum.is_empty() {
            self.start_ms = ms;
            self.sum = vec![0.0; frame.subcarriers().len()];
        }
        let mut out = Vec::new();
        while ms >= self.start_ms + (self.closed + 1) * STEP_MS {
            out.extend(self.close_step());
        }
        // Dividing by the frame's own strength removes receiver gain changes.
        let amps = frame.normalized_amplitudes();
        // A frame without any signal, or of another kind, is not a reading.
        if amps.len() == self.sum.len() && amps.iter().any(|a| *a > 0.0) {
            self.sum.iter_mut().zip(&amps).for_each(|(s, a)| *s += a);
            self.readings += 1;
        }
        out
    }

    fn close_step(&mut self) -> Option<Window> {
        if self.sum.is_empty() {
            return None;
        }
        let readings = f64::from(std::mem::take(&mut self.readings));
        let empty = vec![0.0; self.sum.len()];
        let sum = std::mem::replace(&mut self.sum, empty);
        if self.steps.len() == WINDOW {
            self.steps.pop_front();
        }
        self.steps
            .push_back((readings > 0.0).then(|| sum.iter().map(|s| s / readings).collect()));
        self.closed += 1;
        let full = self.steps.len() == WINDOW;
        (full && (self.closed - WINDOW as u64).is_multiple_of(HOP)).then(|| Window {
            end_ms: self.start_ms + self.closed * STEP_MS,
            score: lag_score(self.steps.make_contiguous()),
        })
    }
}

fn lag_score(steps: &[Option<Vec<f64>>]) -> Option<f64> {
    let filled = steps.iter().flatten().count();
    if filled < MIN_FILLED {
        return None;
    }
    let mut mean = vec![0.0f64; steps.iter().flatten().next()?.len()];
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
    let slower = (2..=MAX_LAG).map(covariance).sum::<Option<f64>>()? / (MAX_LAG - 1) as f64;
    // Identical readings have no variation, and rounding errors are not motion.
    let variation = covariance(0)?;
    Some(if variation > 1e-12 {
        (covariance(1)? - slower) / variation
    } else {
        0.0
    })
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

    fn changed(w: &WindowVerdict) -> bool {
        matches!(w.verdict, MotionVerdict::ChangeDetected { .. })
    }

    fn alarm_share(frames: &[CsiFrame]) -> f64 {
        let v = detect_motion(frames);
        v.iter().filter(|w| changed(w)).count() as f64 / v.len() as f64
    }

    #[test]
    fn motion_alarms_while_noise_drift_and_gain_steps_do_not() {
        for rate_hz in [20, 100] {
            for noise in [0.005, 0.05, 0.2] {
                let quiet = Link {
                    rate_hz,
                    noise,
                    ..QUIET
                };
                // Averaging five readings per step at 100 Hz lowers the noise of a step.
                let size = 2.5 * noise;
                for hz in [0.5, 1.0, 2.0, 3.0] {
                    let walk = Link {
                        motion: (size, hz),
                        seed: 2,
                        ..quiet
                    };
                    let share = alarm_share(&record(walk, 60));
                    assert!(
                        share > 0.95,
                        "{rate_hz} Hz, noise {noise}, {hz} Hz: {share}"
                    );
                }
                let share = alarm_share(&record(quiet, 600));
                assert!(share < 0.01, "{rate_hz} Hz, noise {noise}: {share}");
                let drift = Link {
                    drift: 6.0 * noise,
                    ..quiet
                };
                assert_eq!(
                    alarm_share(&record(drift, 60)),
                    0.0,
                    "{rate_hz} Hz, noise {noise}"
                );
            }
        }
    }

    #[test]
    fn a_frozen_link_is_not_motion_and_missing_readings_are_unavailable() {
        let quiet = record(QUIET, 60);
        let still: Vec<CsiFrame> = record(
            Link {
                noise: 0.0,
                ..QUIET
            },
            60,
        );
        assert_eq!(alarm_share(&still), 0.0);
        // One reading in three leaves too little to judge.
        let sparse: Vec<CsiFrame> = quiet.iter().step_by(3).cloned().collect();
        let v = detect_motion(&sparse);
        assert!(!v.is_empty() && v.iter().all(|w| w.verdict.is_unavailable()));
        assert!(detect_motion(&quiet[..10]).is_empty());
        assert!(detect_motion(&[]).is_empty());
    }

    #[test]
    fn weak_motion_holds_an_alarm_but_does_not_start_one() {
        let weak = Link {
            motion: (0.04, 1.0),
            seed: 6,
            ..QUIET
        };
        let mut frames = record(weak, 60);
        // The weak movement alone stays between the two levels.
        let between = detect_motion(&frames).iter().all(|w| match w.verdict {
            MotionVerdict::NoChangeDetected { score, .. } => (HOLD..TRIGGER).contains(&score),
            _ => false,
        });
        assert!(between, "{:?}", detect_motion(&frames));
        let strong = record(
            Link {
                motion: (0.2, 1.0),
                seed: 7,
                ..QUIET
            },
            60,
        );
        frames[200..400].clone_from_slice(&strong[200..400]);
        let v = detect_motion(&frames);
        let first = v.iter().position(changed).unwrap();
        assert!(
            (10_000..14_000).contains(&v[first].window_end_ms),
            "{first}"
        );
        // Strong movement ended at 20 s, and windows that begin later still alarm.
        assert!(
            v[first..]
                .iter()
                .any(|w| w.window_start_ms > 21_000 && changed(w))
        );
    }

    #[test]
    fn fast_ripples_are_a_known_blind_spot() {
        let fast = Link {
            motion: (0.2, 5.0),
            ..QUIET
        };
        assert_eq!(alarm_share(&record(fast, 60)), 0.0);
    }

    #[test]
    fn a_gap_ends_an_alarm_and_the_stream_recovers() {
        let mut frames = record(
            Link {
                motion: (0.2, 1.0),
                ..QUIET
            },
            60,
        );
        frames.drain(400..600);
        let v = detect_motion(&frames);
        assert!(v.iter().any(|w| w.verdict.is_unavailable()));
        assert!(changed(&v[0]) && changed(v.last().unwrap()));
    }
}
