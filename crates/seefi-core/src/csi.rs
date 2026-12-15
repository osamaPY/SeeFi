//! Compile-time tri-state motion verdict contract for Track 2 (Issue #1).
//!
//! `MotionVerdict` intentionally provides only three exhaustive states:
//! `ChangeDetected`, `NoChangeDetected`, and `Abstain`. There is no "room empty"
//! variant because stillness is observationally non-identifiable from emptiness
//! under single-link passive CSI.
//!
//! Callers must handle abstention explicitly:
//!
//! ```compile_fail
//! use seefi_core::csi::MotionVerdict;
//!
//! fn is_moving(v: MotionVerdict) -> bool {
//!     match v {
//!         MotionVerdict::ChangeDetected { .. } => true,
//!         MotionVerdict::NoChangeDetected { .. } => false,
//!     }
//! }
//! ```

/// Structured physical or operational cause for refusing to emit a motion verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AbstainReason {
    /// Sounding packet rate fell below the Doppler Nyquist minimum for the test protocol.
    InsufficientPacketRate,
    /// Link timed out or receiver stopped delivering CSI frames.
    LinkOutage,
    /// Uncompensated AGC/FFT gain instability invalidated amplitude statistics.
    GainInstability,
    /// Quiet-baseline distribution shifted (e.g., furniture or antenna moved >= lambda/2).
    BaselineDriftUnqualified,
    /// Adjacent-zone spillover could not be bounded during room qualification.
    SpilloverUnqualified,
}

impl AbstainReason {
    /// Plain-word explanation suitable for CLI receipts and the future synchronized status strip.
    #[must_use]
    pub const fn as_label(self) -> &'static str {
        match self {
            Self::InsufficientPacketRate => "insufficient packet rate",
            Self::LinkOutage => "link outage",
            Self::GainInstability => "gain instability",
            Self::BaselineDriftUnqualified => "baseline drift (recalibration required)",
            Self::SpilloverUnqualified => "unbounded adjacent-zone spillover",
        }
    }
}

/// Exhaustive tri-state verdict emitted by a qualified Track 2 CSI baseline detector.
///
/// `NoChangeDetected` means only that the frozen statistic did not cross threshold;
/// it never establishes that a room is empty.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MotionVerdict {
    /// Frozen baseline detector crossed its calibrated threshold on a qualified link.
    ChangeDetected {
        /// Transparent detector statistic value.
        score: f64,
        /// Identifier of the frozen baseline algorithm.
        baseline_id: &'static str,
    },
    /// Frozen baseline detector remained below threshold; does NOT establish emptiness.
    NoChangeDetected {
        /// Transparent detector statistic value.
        score: f64,
        /// Identifier of the frozen baseline algorithm.
        baseline_id: &'static str,
    },
    /// Link or session failed a qualification invariant; detector refuses to guess.
    Abstain(AbstainReason),
}

impl MotionVerdict {
    /// Canonical user-facing status wording aligned with `docs/how-wifi-sensing-works.md`.
    #[must_use]
    pub const fn display_label(self) -> &'static str {
        match self {
            Self::ChangeDetected { .. } => "change detected",
            Self::NoChangeDetected { .. } => "no change detected",
            Self::Abstain(_) => "unavailable",
        }
    }

    /// Return `true` only when the detector abstained due to an unqualified condition.
    #[must_use]
    pub const fn is_unavailable(self) -> bool {
        matches!(self, Self::Abstain(_))
    }
}
