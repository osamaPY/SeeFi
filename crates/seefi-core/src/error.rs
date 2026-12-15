//! Core error types for `seefi-core`.

use core::fmt;

/// Error returned when constructing or validating an epistemic domain value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// A floating-point measurement was `NaN` or infinite.
    NonFiniteValue(&'static str),
    /// A frequency range had `low >= high` or a zero bin width.
    InvalidFrequencyRange {
        /// Inclusive lower frequency bound in Hz.
        low_hz: u64,
        /// Exclusive upper frequency bound in Hz.
        high_hz: u64,
    },
    /// A bin width was zero or exceeded the requested frequency span.
    InvalidBinWidthHz(u64),
    /// A calibration identifier was empty or whitespace-only.
    EmptyCalibrationId,
    /// Attempted to construct a calibrated dBm measurement without an active calibration.
    CalibrationRequired,
    /// Calibration does not cover the requested frequency.
    CalibrationOutOfBand {
        /// Frequency tested in Hz.
        freq_hz: u64,
        /// Calibrated lower bound in Hz.
        cal_low_hz: u64,
        /// Calibrated upper bound in Hz.
        cal_high_hz: u64,
    },
    /// An acquisition gap had `end <= start`.
    InvalidGapInterval {
        /// Start monotonic timestamp in nanoseconds.
        start_ns: u64,
        /// End monotonic timestamp in nanoseconds.
        end_ns: u64,
    },
    /// A sweep row contained zero frequency bins.
    EmptySweepBins,
    /// A sweep row claimed calibrated dBm units without matching calibration metadata.
    UnitCalibrationMismatch,
    /// Underlying filesystem or stream I/O error.
    Io(String),
    /// Malformed replay container, CSV line, or metadata receipt.
    Format(String),
    /// SHA-256 digest of `.seefi-bin` did not match `.seefi-meta.json`.
    IntegrityMismatch {
        /// Expected hex digest recorded in `.seefi-meta.json`.
        expected: String,
        /// Actual hex digest computed from `.seefi-bin`.
        actual: String,
    },
    /// Invalid render configuration or viewport geometry.
    Render(String),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteValue(field) => write!(f, "non-finite floating-point value in {field}"),
            Self::InvalidFrequencyRange { low_hz, high_hz } => {
                write!(
                    f,
                    "invalid frequency range: low ({low_hz} Hz) >= high ({high_hz} Hz)"
                )
            }
            Self::InvalidBinWidthHz(w) => write!(f, "invalid frequency bin width: {w} Hz"),
            Self::EmptyCalibrationId => write!(f, "calibration identifier must not be empty"),
            Self::CalibrationRequired => {
                write!(
                    f,
                    "calibrated dBm value requires CalibrationState::Calibrated"
                )
            }
            Self::CalibrationOutOfBand {
                freq_hz,
                cal_low_hz,
                cal_high_hz,
            } => write!(
                f,
                "frequency {freq_hz} Hz lies outside calibrated band [{cal_low_hz}, {cal_high_hz}) Hz"
            ),
            Self::InvalidGapInterval { start_ns, end_ns } => {
                write!(
                    f,
                    "invalid gap interval: end ({end_ns} ns) <= start ({start_ns} ns)"
                )
            }
            Self::EmptySweepBins => write!(f, "sweep row must contain at least one bin"),
            Self::UnitCalibrationMismatch => {
                write!(
                    f,
                    "calibrated power unit requires matching calibration state"
                )
            }
            Self::Io(msg) => write!(f, "I/O error: {msg}"),
            Self::Format(msg) => write!(f, "format error: {msg}"),
            Self::IntegrityMismatch { expected, actual } => write!(
                f,
                "replay SHA-256 integrity mismatch: expected {expected}, got {actual}"
            ),
            Self::Render(msg) => write!(f, "render error: {msg}"),
        }
    }
}

impl std::error::Error for CoreError {}
