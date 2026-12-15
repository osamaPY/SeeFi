//! Source provenance, gain configuration, and mathematically honest power reduction modes.

use crate::spectrum::BinSample;

/// Explicit data source provenance; never conflated across synthetic, replay, and live sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SourceKind {
    /// Deterministically generated offline test fixture; never evidence of a physical sensor.
    Synthetic,
    /// Previously captured aggregate-only local recording replayed offline.
    Replay,
    /// Ephemeral live receive-only stream from a qualified local instrument.
    Live,
}

impl SourceKind {
    /// Mandatory plain-word badge for CLI receipts and UI status strips.
    #[must_use]
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Synthetic => "SYNTHETIC",
            Self::Replay => "REPLAY",
            Self::Live => "LIVE",
        }
    }

    /// Return `true` only when the source represents physical sensor measurements.
    #[must_use]
    pub const fn is_sensor_evidence(self) -> bool {
        match self {
            Self::Synthetic => false,
            Self::Replay | Self::Live => true,
        }
    }
}

/// Hardware gain staging snapshot used to expose gain-step discontinuities honestly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GainConfig {
    /// Whether the front-end RF amplifier stage is enabled.
    pub rf_amp_enabled: bool,
    /// Intermediate-frequency LNA gain in dB.
    pub lna_db: u8,
    /// Baseband VGA gain in dB.
    pub vga_db: u8,
}

/// Approved frequency-bin decimation / aggregation mode when bins exceed display pixels.
///
/// Notice that dB-domain arithmetic averaging is intentionally omitted to prevent the
/// `-2.507 dB` Rayleigh log-averaging bias on complex Gaussian noise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DetectorMode {
    /// Positive-peak hold (`max`), preserving narrowband CW peaks and hops at coarse zoom.
    PositivePeak,
    /// True linear-power RMS mean (`10 * log10(mean(10^(x/10)))`), preserving noise-floor power.
    LinearRms,
}

impl DetectorMode {
    /// Compact label for status strips and receipts.
    #[must_use]
    pub const fn as_label(self) -> &'static str {
        match self {
            Self::PositivePeak => "PEAK",
            Self::LinearRms => "LINEAR-RMS",
        }
    }

    /// Reduce a slice of `BinSample` values into a single display sample without inventing data.
    ///
    /// - If every input bin is `BinSample::Missing`, returns `BinSample::Missing`.
    /// - If any valid bin is `BinSample::Clipped`, preserves the clipped state on the output.
    /// - Never averages in the logarithmic dB domain.
    #[must_use]
    pub fn reduce(self, samples: &[BinSample]) -> BinSample {
        let mut any_clipped = false;
        let mut count: u64 = 0;

        match self {
            Self::PositivePeak => {
                let mut best = f32::NEG_INFINITY;
                for &sample in samples {
                    match sample {
                        BinSample::Missing => {}
                        BinSample::Value(v) => {
                            count += 1;
                            if v > best {
                                best = v;
                            }
                        }
                        BinSample::Clipped(v) => {
                            any_clipped = true;
                            count += 1;
                            if v > best {
                                best = v;
                            }
                        }
                    }
                }
                if count == 0 || !best.is_finite() {
                    BinSample::Missing
                } else if any_clipped {
                    BinSample::Clipped(best)
                } else {
                    BinSample::Value(best)
                }
            }
            Self::LinearRms => {
                // Shift by max_db before exponentiating to avoid f64 underflow/overflow.
                let mut max_db = f64::NEG_INFINITY;
                for &sample in samples {
                    if let Some(v) = sample.as_finite_db() {
                        count += 1;
                        let vf = f64::from(v);
                        if vf > max_db {
                            max_db = vf;
                        }
                        if sample.is_clipped() {
                            any_clipped = true;
                        }
                    }
                }
                if count == 0 || !max_db.is_finite() {
                    return BinSample::Missing;
                }
                let mut shifted_sum = 0.0_f64;
                for &sample in samples {
                    if let Some(v) = sample.as_finite_db() {
                        let delta = f64::from(v) - max_db;
                        shifted_sum += 10.0_f64.powf(delta / 10.0);
                    }
                }
                let mean_shifted = shifted_sum / (count as f64);
                let combined_db = (max_db + 10.0 * mean_shifted.log10()) as f32;
                if !combined_db.is_finite() {
                    BinSample::Missing
                } else if any_clipped {
                    BinSample::Clipped(combined_db)
                } else {
                    BinSample::Value(combined_db)
                }
            }
        }
    }
}
