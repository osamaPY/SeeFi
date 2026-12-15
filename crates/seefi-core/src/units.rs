//! Physical, temporal, and radiometric unit newtypes enforcing compile-time honesty.
//!
//! Uncalibrated swept SDR outputs (`UncalibratedDbfsRel`) and calibrated radiometric
//! levels (`CalibratedDbm`) are distinct types and cannot be silently coerced:
//!
//! ```compile_fail
//! use seefi_core::units::{CalibratedDbm, UncalibratedDbfsRel};
//!
//! fn display_absolute_dbm(level: CalibratedDbm) -> f32 {
//!     level.value()
//! }
//!
//! let uncal = UncalibratedDbfsRel::try_new(-42.5).unwrap();
//! let _ = display_absolute_dbm(uncal);
//! ```
//!
//! Likewise, monotonic clocks (`MonotonicNs`) and wall clocks (`WallTimeUtcNs`)
//! cannot be mixed:
//!
//! ```compile_fail
//! use seefi_core::units::{MonotonicNs, WallTimeUtcNs};
//!
//! fn need_monotonic(t: MonotonicNs) -> u64 {
//!     t.as_ns()
//! }
//!
//! let wall = WallTimeUtcNs::new(1_700_000_000_000_000_000);
//! let _ = need_monotonic(wall);
//! ```

use core::fmt;

use crate::error::CoreError;

/// Frequency in integer Hertz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hz(u64);

impl Hz {
    /// Construct a frequency from integer Hertz.
    #[must_use]
    pub const fn from_hz(hz: u64) -> Self {
        Self(hz)
    }

    /// Construct a frequency from integer Kilohertz (saturating on overflow).
    #[must_use]
    pub const fn from_khz(khz: u64) -> Self {
        Self(khz.saturating_mul(1_000))
    }

    /// Construct a frequency from integer Megahertz (saturating on overflow).
    #[must_use]
    pub const fn from_mhz(mhz: u64) -> Self {
        Self(mhz.saturating_mul(1_000_000))
    }

    /// Return the raw integer Hertz value.
    #[must_use]
    pub const fn as_hz(self) -> u64 {
        self.0
    }

    /// Return the frequency in Megahertz as `f64` for display formatting.
    #[must_use]
    pub fn as_mhz_f64(self) -> f64 {
        (self.0 as f64) / 1_000_000.0
    }

    /// Checked addition of two frequencies.
    #[must_use]
    pub const fn checked_add(self, rhs: Self) -> Option<Self> {
        match self.0.checked_add(rhs.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// Checked subtraction of two frequencies.
    #[must_use]
    pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
        match self.0.checked_sub(rhs.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}

impl fmt::Display for Hz {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 >= 1_000_000_000 {
            write!(f, "{:.6} GHz", (self.0 as f64) / 1_000_000_000.0)
        } else if self.0 >= 1_000_000 {
            write!(f, "{:.3} MHz", self.as_mhz_f64())
        } else if self.0 >= 1_000 {
            write!(f, "{:.3} kHz", (self.0 as f64) / 1_000.0)
        } else {
            write!(f, "{} Hz", self.0)
        }
    }
}

/// Validated half-open frequency interval `[low, high)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FrequencyRange {
    low: Hz,
    high: Hz,
}

impl FrequencyRange {
    /// Construct a validated frequency range requiring `low < high`.
    pub fn try_new(low: Hz, high: Hz) -> Result<Self, CoreError> {
        if low.as_hz() >= high.as_hz() {
            return Err(CoreError::InvalidFrequencyRange {
                low_hz: low.as_hz(),
                high_hz: high.as_hz(),
            });
        }
        Ok(Self { low, high })
    }

    /// Inclusive lower frequency bound.
    #[must_use]
    pub const fn low(self) -> Hz {
        self.low
    }

    /// Exclusive upper frequency bound.
    #[must_use]
    pub const fn high(self) -> Hz {
        self.high
    }

    /// Total span in Hz (`high - low`).
    #[must_use]
    pub const fn span(self) -> Hz {
        Hz::from_hz(self.high.as_hz() - self.low.as_hz())
    }

    /// Check whether a frequency lies in `[low, high)`.
    #[must_use]
    pub const fn contains(self, freq: Hz) -> bool {
        freq.as_hz() >= self.low.as_hz() && freq.as_hz() < self.high.as_hz()
    }
}

/// Monotonic timestamp in nanoseconds from session start or monotonic OS clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonotonicNs(u64);

impl MonotonicNs {
    /// Construct a monotonic timestamp in nanoseconds.
    #[must_use]
    pub const fn new(ns: u64) -> Self {
        Self(ns)
    }

    /// Construct a monotonic timestamp from integer milliseconds.
    #[must_use]
    pub const fn from_ms(ms: u64) -> Self {
        Self(ms.saturating_mul(1_000_000))
    }

    /// Return nanoseconds as `u64`.
    #[must_use]
    pub const fn as_ns(self) -> u64 {
        self.0
    }

    /// Return elapsed duration in nanoseconds if `self >= earlier`.
    #[must_use]
    pub const fn checked_duration_since(self, earlier: Self) -> Option<u64> {
        self.0.checked_sub(earlier.0)
    }
}

/// Wall-clock UTC timestamp in nanoseconds since the Unix epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WallTimeUtcNs(i64);

impl WallTimeUtcNs {
    /// Construct a wall-clock UTC timestamp in nanoseconds since 1970-01-01T00:00:00Z.
    #[must_use]
    pub const fn new(ns: i64) -> Self {
        Self(ns)
    }

    /// Return raw nanoseconds since the Unix epoch.
    #[must_use]
    pub const fn as_ns(self) -> i64 {
        self.0
    }
}

/// Origin and trust level of a frame's timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimestampProvenance {
    /// Deterministic timestamp synthesized by an offline fixture generator.
    SyntheticDeterministic,
    /// Timestamp emitted by the radio hardware or vendor capture utility.
    DeviceClock,
    /// Timestamp assigned by the host when bytes arrived over a pipe or serial link.
    HostArrival,
}

impl TimestampProvenance {
    /// Plain-word label suitable for receipts and compact status strips.
    #[must_use]
    pub const fn as_label(self) -> &'static str {
        match self {
            Self::SyntheticDeterministic => "synthetic-clock",
            Self::DeviceClock => "device-clock",
            Self::HostArrival => "host-arrival",
        }
    }
}

/// Dual-clock timestamp preserving monotonic ordering alongside optional UTC wall time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimestampPair {
    /// Monotonic time used for all gap, cadence, and ordering calculations.
    pub monotonic: MonotonicNs,
    /// Optional wall-clock UTC time (may be absent, e.g. `hackrf_sweep -B` binary output).
    pub wall_utc: Option<WallTimeUtcNs>,
    /// Declared provenance of the timestamp.
    pub provenance: TimestampProvenance,
}

/// Uncalibrated relative digital full-scale power level (e.g., `hackrf_sweep` windowed dBFS).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct UncalibratedDbfsRel(f32);

impl UncalibratedDbfsRel {
    /// Construct an uncalibrated dBFS-relative level, rejecting `NaN` and `±Inf`.
    pub fn try_new(value: f32) -> Result<Self, CoreError> {
        if !value.is_finite() {
            return Err(CoreError::NonFiniteValue("UncalibratedDbfsRel"));
        }
        Ok(Self(value))
    }

    /// Return the underlying finite `f32` value.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.0
    }
}

impl fmt::Display for UncalibratedDbfsRel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2} dBFS (uncal)", self.0)
    }
}

/// Validated non-empty identifier referencing an external calibration certificate or bench profile.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CalibrationId(String);

impl CalibrationId {
    /// Construct a calibration identifier, rejecting empty or whitespace-only strings.
    pub fn try_new(id: impl Into<String>) -> Result<Self, CoreError> {
        let s = id.into();
        if s.trim().is_empty() {
            return Err(CoreError::EmptyCalibrationId);
        }
        Ok(Self(s))
    }

    /// Borrow the calibration identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Explicit radiometric calibration state attached to a session or receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalibrationState {
    /// Receiver chain has not been end-to-end radiometrically calibrated.
    Uncalibrated,
    /// Receiver chain has a documented calibration valid over `valid_band`.
    Calibrated {
        /// Identifier linking to the bench calibration record.
        id: CalibrationId,
        /// Frequency range over which the calibration applies.
        valid_band: FrequencyRange,
    },
}

impl CalibrationState {
    /// Return whether a frequency is covered by an active calibration.
    #[must_use]
    pub fn covers(&self, freq: Hz) -> bool {
        match self {
            Self::Uncalibrated => false,
            Self::Calibrated { valid_band, .. } => valid_band.contains(freq),
        }
    }

    /// Return the matching `PowerUnit` implied by this calibration state.
    #[must_use]
    pub const fn power_unit(&self) -> PowerUnit {
        match self {
            Self::Uncalibrated => PowerUnit::UncalibratedDbfsRel,
            Self::Calibrated { .. } => PowerUnit::CalibratedDbm,
        }
    }
}

/// Radiometric power unit attached to sweep rows and display scales.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PowerUnit {
    /// Uncalibrated relative digital full-scale power (`dBFS (uncal)`).
    UncalibratedDbfsRel,
    /// Calibrated absolute power at the antenna reference plane (`dBm`).
    CalibratedDbm,
}

impl PowerUnit {
    /// Compact truthful unit label for axes, readouts, and CLI summaries.
    #[must_use]
    pub const fn display_label(self) -> &'static str {
        match self {
            Self::UncalibratedDbfsRel => "dBFS (uncal)",
            Self::CalibratedDbm => "dBm",
        }
    }
}

/// Absolute power in dBm, constructible only with proof of `CalibrationState::Calibrated`.
#[derive(Debug, Clone, PartialEq)]
pub struct CalibratedDbm {
    value: f32,
    calibration_id: CalibrationId,
}

impl CalibratedDbm {
    /// Construct a calibrated dBm level after verifying finite value and in-band calibration.
    pub fn try_new(
        value: f32,
        freq: Hz,
        calibration: &CalibrationState,
    ) -> Result<Self, CoreError> {
        if !value.is_finite() {
            return Err(CoreError::NonFiniteValue("CalibratedDbm"));
        }
        match calibration {
            CalibrationState::Uncalibrated => Err(CoreError::CalibrationRequired),
            CalibrationState::Calibrated { id, valid_band } => {
                if !valid_band.contains(freq) {
                    return Err(CoreError::CalibrationOutOfBand {
                        freq_hz: freq.as_hz(),
                        cal_low_hz: valid_band.low().as_hz(),
                        cal_high_hz: valid_band.high().as_hz(),
                    });
                }
                Ok(Self {
                    value,
                    calibration_id: id.clone(),
                })
            }
        }
    }

    /// Return the finite dBm value.
    #[must_use]
    pub const fn value(&self) -> f32 {
        self.value
    }

    /// Return the calibration record ID backing this dBm claim.
    #[must_use]
    pub fn calibration_id(&self) -> &CalibrationId {
        &self.calibration_id
    }
}

impl fmt::Display for CalibratedDbm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:.2} dBm [{}]",
            self.value,
            self.calibration_id.as_str()
        )
    }
}
