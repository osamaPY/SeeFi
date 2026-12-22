//! Distance between two of your own devices from Bluetooth Channel Sounding tones.
//!
//! Both devices send a tone on each channel and measure its phase. The product of the two
//! measurements removes the unknown phase of their clocks and leaves the round trip, so the phase
//! turns by `4 pi d / c` for each hertz of channel spacing. Indoors the direct path is mixed with
//! reflections, which always arrive later. The estimate is therefore the *first* path that stands
//! out in a MUSIC spectrum, not the strongest one.

use crate::error::CoreError;
use std::f64::consts::PI;

const LIGHT_M_PER_S: f64 = 299_792_458.0;
/// Bluetooth channel spacing in hertz.
const SPACING_HZ: f64 = 1.0e6;
/// Channels defined for Channel Sounding tones.
const CHANNELS: usize = 80;
/// Fewer usable channels than this give no estimate.
const MIN_CHANNELS: usize = 40;
/// Neighbouring channels in one MUSIC snapshot. Odd, so that it has a middle.
const WINDOW: usize = 35;
/// Paths the MUSIC spectrum allows for.
const PATHS: usize = 12;
/// A path counts when its peak reaches this share of the highest one, on a log scale.
const FIRST_PATH_SHARE: f64 = 0.3;
const STEP_M: f64 = 0.1;
const MAX_M: f64 = 80.0;
/// One standard deviation without reflections, in meters.
const SIGMA_FLOOR_M: f64 = 0.2;
/// Share of the delay spread that is added to the standard deviation.
const SIGMA_PER_SPREAD: f64 = 0.4;

/// The tones exchanged on one channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToneExchange {
    /// Channel index, `0..80`. Channel `n` sits at `2402 + n` MHz.
    pub channel: u8,
    /// Phase and strength measured by the initiator, as I and Q.
    pub initiator: [f64; 2],
    /// Phase and strength measured by the reflector, as I and Q.
    pub reflector: [f64; 2],
    /// Whether both devices reported a good or fair tone.
    pub usable: bool,
}

/// One distance estimate with its uncertainty.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangeEstimate {
    /// Distance along the first path, in meters.
    pub distance_m: f64,
    /// One standard deviation in meters. It grows with the spread of the reflections.
    pub sigma_m: f64,
    /// Distance along the strongest path, in meters. Often a reflection.
    pub strongest_m: f64,
    /// Channels that contributed.
    pub channels: usize,
}

/// Read one measurement: steps separated by commas, each
/// `initiator_quality;reflector_quality;channel;antenna;initiator_I;initiator_Q;reflector_I;reflector_Q`.
pub fn parse_measurement(line: &str) -> Result<Vec<ToneExchange>, CoreError> {
    line.trim()
        .split(',')
        .filter(|s| !s.trim().is_empty())
        .map(|step| {
            let bad = || CoreError::Format(format!("unreadable tone '{step}'"));
            let v = step
                .split(';')
                .map(|x| x.trim().parse::<f64>().ok().filter(|v| v.is_finite()))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(bad)?;
            let &[qi, qr, channel, _antenna, ii, iq, ri, rq] = v.as_slice() else {
                return Err(bad());
            };
            if channel.fract() != 0.0 || !(0.0..CHANNELS as f64).contains(&channel) {
                return Err(bad());
            }
            Ok(ToneExchange {
                channel: channel as u8,
                initiator: [ii, iq],
                reflector: [ri, rq],
                // Tone quality: 0 good, 1 fair, 2 poor, 3 not measured.
                usable: qi <= 1.0 && qr <= 1.0,
            })
        })
        .collect()
}

/// Estimate the distance from one measurement. `offset_m` is the fixed extra distance the two
/// devices add; measure it once at a known short distance in the open.
///
/// Returns `None` when too few channels are usable. That is a missing answer, not a distance.
#[must_use]
pub fn estimate_range(tones: &[ToneExchange], offset_m: f64) -> Option<RangeEstimate> {
    let mut sum = [[0.0_f64; 2]; CHANNELS];
    let mut count = [0_u32; CHANNELS];
    for t in tones.iter().filter(|t| t.usable) {
        let k = usize::from(t.channel);
        let slot = sum.get_mut(k)?;
        let p = mul(t.initiator, t.reflector);
        slot[0] += p[0];
        slot[1] += p[1];
        count[k] += 1;
    }
    let used: Vec<(usize, [f64; 2])> = (0..CHANNELS)
        .filter(|&k| count[k] > 0 && (sum[k][0] != 0.0 || sum[k][1] != 0.0))
        .map(|k| {
            let n = f64::from(count[k]);
            (k, [sum[k][0] / n, sum[k][1] / n])
        })
        .collect();
    if used.len() < MIN_CHANNELS {
        return None;
    }

    let first = first_path(&used)?;
    let (strongest, spread) = delay_profile(&used);
    Some(RangeEstimate {
        distance_m: first - offset_m,
        sigma_m: SIGMA_FLOOR_M.hypot(SIGMA_PER_SPREAD * spread),
        strongest_m: strongest - offset_m,
        channels: used.len(),
    })
}

fn mul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn turn(angle: f64) -> [f64; 2] {
    [angle.cos(), angle.sin()]
}

/// Phase turn between neighbouring channels for a path of this length.
fn phase_step(distance_m: f64) -> f64 {
    4.0 * PI * SPACING_HZ * distance_m / LIGHT_M_PER_S
}

/// Every channel from the first used to the last. Bluetooth leaves out a few channels, which are
/// filled by a straight line after taking out the average phase turn.
fn without_holes(used: &[(usize, [f64; 2])]) -> Vec<[f64; 2]> {
    let mut lean = [0.0, 0.0];
    for pair in used.windows(2) {
        if pair[1].0 == pair[0].0 + 1 {
            let (a, b) = (pair[0].1, pair[1].1);
            let p = mul(b, [a[0], -a[1]]);
            lean = [lean[0] + p[0], lean[1] + p[1]];
        }
    }
    let lean = lean[1].atan2(lean[0]);
    let flat = |(k, v): (usize, [f64; 2])| mul(v, turn(-lean * k as f64));
    let mut out = Vec::with_capacity(CHANNELS);
    for pair in used.windows(2) {
        let (from, to) = (flat(pair[0]), flat(pair[1]));
        let gap = pair[1].0 - pair[0].0;
        for i in 0..gap {
            let share = i as f64 / gap as f64;
            let v = [
                from[0] + share * (to[0] - from[0]),
                from[1] + share * (to[1] - from[1]),
            ];
            out.push(mul(v, turn(lean * (pair[0].0 + i) as f64)));
        }
    }
    out.extend(used.last().map(|&(_, v)| v));
    out
}

/// Length of the first path that stands out in the MUSIC spectrum.
fn first_path(used: &[(usize, [f64; 2])]) -> Option<f64> {
    let h = without_holes(used);
    if h.len() < WINDOW + PATHS {
        return None;
    }
    let half = WINDOW / 2;
    // Each window is folded about its middle, which turns the forward-backward averaged
    // covariance into a real symmetric matrix of the same size.
    let mut cov = vec![0.0; WINDOW * WINDOW];
    for y in h.windows(WINDOW) {
        let mut z = [[0.0_f64; 2]; WINDOW];
        z[half] = [y[half][0], y[half][1]];
        for c in 0..half {
            let (a, b) = (y[c], y[WINDOW - 1 - c]);
            let r = std::f64::consts::FRAC_1_SQRT_2;
            z[c] = [r * (a[0] + b[0]), r * (a[1] + b[1])];
            z[half + 1 + c] = [r * (a[1] - b[1]), -r * (a[0] - b[0])];
        }
        for i in 0..WINDOW {
            for j in 0..WINDOW {
                cov[i * WINDOW + j] += z[i][0] * z[j][0] + z[i][1] * z[j][1];
            }
        }
    }
    let noise = noise_space(cov, WINDOW, PATHS);

    let steps = (MAX_M / STEP_M) as usize;
    let mut level: Vec<f64> = (0..steps)
        .map(|s| {
            let turn = phase_step(s as f64 * STEP_M);
            let mut a = [0.0; WINDOW];
            a[half] = 1.0;
            for c in 0..half {
                let angle = (half - c) as f64 * turn;
                a[c] = std::f64::consts::SQRT_2 * angle.cos();
                a[half + 1 + c] = std::f64::consts::SQRT_2 * angle.sin();
            }
            let leak: f64 = noise
                .iter()
                .map(|v| v.iter().zip(&a).map(|(x, y)| x * y).sum::<f64>().powi(2))
                .sum();
            -leak.max(1e-300).log10()
        })
        .collect();
    let mut sorted = level.clone();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted[steps / 2];
    let top = sorted[steps - 1] - middle;
    level.iter_mut().for_each(|v| *v = (*v - middle).max(0.0));
    (1..steps - 1)
        .find(|&i| {
            level[i] >= level[i - 1] && level[i] > level[i + 1] && level[i] > FIRST_PATH_SHARE * top
        })
        .map(|i| i as f64 * STEP_M)
}

/// Eigenvectors of a symmetric matrix without the `signals` strongest, by cyclic Jacobi rotations.
fn noise_space(mut a: Vec<f64>, n: usize, signals: usize) -> Vec<Vec<f64>> {
    let mut v = vec![0.0; n * n];
    for i in 0..n {
        v[i * n + i] = 1.0;
    }
    let total: f64 = a.iter().map(|x| x * x).sum();
    for _ in 0..30 {
        let mut off = 0.0;
        for p in 0..n {
            for q in p + 1..n {
                let apq = a[p * n + q];
                off += apq * apq;
                if apq == 0.0 {
                    continue;
                }
                let theta = (a[q * n + q] - a[p * n + p]) / (2.0 * apq);
                let t = theta.signum() / (theta.abs() + theta.hypot(1.0));
                let c = 1.0 / t.hypot(1.0);
                let s = t * c;
                for k in 0..n {
                    let (x, y) = (a[k * n + p], a[k * n + q]);
                    a[k * n + p] = c * x - s * y;
                    a[k * n + q] = s * x + c * y;
                }
                for k in 0..n {
                    let (x, y) = (a[p * n + k], a[q * n + k]);
                    a[p * n + k] = c * x - s * y;
                    a[q * n + k] = s * x + c * y;
                    // Rows of `v` are the eigenvectors.
                    let (x, y) = (v[p * n + k], v[q * n + k]);
                    v[p * n + k] = c * x - s * y;
                    v[q * n + k] = s * x + c * y;
                }
            }
        }
        if off <= 1e-26 * total {
            break;
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| a[j * n + j].total_cmp(&a[i * n + i]));
    order
        .into_iter()
        .skip(signals)
        .map(|i| v[i * n..(i + 1) * n].to_vec())
        .collect()
}

/// Strongest path and the spread (RMS) of all paths above a tenth of its power, in meters.
fn delay_profile(used: &[(usize, [f64; 2])]) -> (f64, f64) {
    let power: Vec<f64> = (0..(MAX_M / STEP_M) as usize)
        .map(|s| {
            let step = phase_step(s as f64 * STEP_M);
            let sum = used.iter().fold([0.0, 0.0], |acc, &(k, v)| {
                let p = mul(v, turn(step * k as f64));
                [acc[0] + p[0], acc[1] + p[1]]
            });
            sum[0] * sum[0] + sum[1] * sum[1]
        })
        .collect();
    let (best, top) = power
        .iter()
        .enumerate()
        .fold((0, 0.0), |m, (i, &p)| if p > m.1 { (i, p) } else { m });
    let kept = || {
        power
            .iter()
            .enumerate()
            .filter(|(_, p)| **p > 0.1 * top)
            .map(|(i, p)| (i as f64 * STEP_M, *p))
    };
    let total: f64 = kept().map(|(_, p)| p).sum();
    let mean = kept().map(|(d, p)| d * p).sum::<f64>() / total.max(f64::MIN_POSITIVE);
    let var = kept().map(|(d, p)| p * (d - mean).powi(2)).sum::<f64>();
    (
        best as f64 * STEP_M,
        (var / total.max(f64::MIN_POSITIVE)).sqrt(),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Tones over the 72 channels Bluetooth uses, for paths given as (length, strength).
    fn tones(paths: &[(f64, f64)]) -> Vec<ToneExchange> {
        (2..77)
            .filter(|k| !(23..26).contains(k))
            .map(|k| {
                let one_way = paths.iter().fold([0.0, 0.0], |acc, &(d, a)| {
                    let p = turn(-phase_step(d) / 2.0 * f64::from(k) - 0.7 * d);
                    [acc[0] + a * p[0], acc[1] + a * p[1]]
                });
                // Each side adds its own clock phase, with opposite sign at the other.
                let clock = 0.9 * f64::from(k).powi(2);
                ToneExchange {
                    channel: k,
                    initiator: mul(one_way, turn(clock)),
                    reflector: mul(one_way, turn(-clock)),
                    usable: true,
                }
            })
            .collect()
    }

    #[test]
    fn a_single_path_gives_its_length() {
        for d in [0.6, 3.0, 17.4, 42.0] {
            let r = estimate_range(&tones(&[(d, 1.0)]), 0.0).unwrap();
            assert!((r.distance_m - d).abs() <= 0.11, "{d}: {r:?}");
            assert!((r.strongest_m - d).abs() <= 0.11);
            assert!(r.sigma_m < 0.6);
            assert_eq!(r.channels, 72);
        }
        let r = estimate_range(&tones(&[(3.0, 1.0)]), 0.7).unwrap();
        assert!((r.distance_m - 2.3).abs() <= 0.11);
    }

    #[test]
    fn a_stronger_reflection_does_not_win_but_widens_the_uncertainty() {
        let clean = estimate_range(&tones(&[(5.0, 1.0)]), 0.0).unwrap();
        let mixed = estimate_range(&tones(&[(5.0, 0.7), (11.0, 1.0)]), 0.0).unwrap();
        assert!((mixed.distance_m - 5.0).abs() < 0.4, "{mixed:?}");
        assert!(mixed.strongest_m > 7.0, "{mixed:?}");
        assert!(mixed.sigma_m > 2.0 * clean.sigma_m);
    }

    #[test]
    fn too_few_good_tones_give_no_distance() {
        let mut t = tones(&[(5.0, 1.0)]);
        t.iter_mut()
            .skip(MIN_CHANNELS - 1)
            .for_each(|t| t.usable = false);
        assert_eq!(estimate_range(&t, 0.0), None);
        assert_eq!(estimate_range(&[], 0.0), None);
    }

    #[test]
    fn measurements_are_read_and_damage_is_reported() {
        let t = parse_measurement("0;1;30;0;-127;128;199;16,0;2;67;0;-150;-110;-92;178,").unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].channel, t[0].usable, t[1].usable), (30, true, false));
        assert_eq!(t[1].reflector, [-92.0, 178.0]);
        for bad in [
            "0;0;30;0;1;2;3",
            "0;0;80;0;1;2;3;4",
            "0;0;x;0;1;2;3;4",
            "0;0;3;0;1;2;3;nan",
        ] {
            assert!(parse_measurement(bad).is_err(), "{bad}");
        }
    }
}
