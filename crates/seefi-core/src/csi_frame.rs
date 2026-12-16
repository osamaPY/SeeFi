//! Hardware-neutral Wi-Fi CSI frame IR and privacy-safe `ESP-CSI` CSV boundary parser.
//!
//! Enforces Issue #1 privacy-by-construction invariants:
//! - Zero MAC addresses, SSIDs, BSSIDs, or packet payloads exist in `CsiFrame`.
//! - Explicit hardware gain telemetry (`agc_gain_db`, `fft_gain_db`) and link-control
//!   metadata (`channel`, `bandwidth_mhz`, `mcs`) are preserved for auditability.
//! - Finite-float validation rejects `NaN` / `±Inf` at the boundary.

use crate::error::CoreError;
use crate::provenance::SourceKind;
use crate::units::{MonotonicNs, TimestampPair, TimestampProvenance};

/// One validated OFDM Channel State Information (CSI) frame across active subcarriers.
///
/// Contains strictly physical-layer complex channel estimates and link-control metadata;
/// any source/destination MAC addresses are discarded before constructing `CsiFrame`.
#[derive(Debug, Clone, PartialEq)]
pub struct CsiFrame {
    /// Monotonic & optional wall-clock timestamp.
    pub timestamp: TimestampPair,
    /// Complex baseband channel estimate `(re, im)` per active subcarrier.
    subcarriers: Vec<(f32, f32)>,
    /// Reported front-end AGC gain index / dB (e.g., ESP32 `agc_gain`), if exposed.
    pub agc_gain_db: Option<i8>,
    /// Reported baseband FFT scaling gain (e.g., ESP32 `fft_gain`), if exposed.
    pub fft_gain_db: Option<i8>,
    /// Nominal Wi-Fi channel number.
    pub channel: u16,
    /// Channel bandwidth in MHz (`20`, `40`, `80`, or `160`).
    pub bandwidth_mhz: u16,
    /// Fixed modulation and coding scheme index, if reported.
    pub mcs: Option<u8>,
}

impl CsiFrame {
    /// Construct a validated `CsiFrame`, rejecting empty or non-finite subcarrier vectors.
    pub fn try_new(
        timestamp: TimestampPair,
        subcarriers: Vec<(f32, f32)>,
        agc_gain_db: Option<i8>,
        fft_gain_db: Option<i8>,
        channel: u16,
        bandwidth_mhz: u16,
        mcs: Option<u8>,
    ) -> Result<Self, CoreError> {
        if subcarriers.is_empty() {
            return Err(CoreError::EmptySweepBins);
        }
        for &(re, im) in &subcarriers {
            if !re.is_finite() || !im.is_finite() {
                return Err(CoreError::NonFiniteValue("CsiFrame::subcarriers"));
            }
        }
        Ok(Self {
            timestamp,
            subcarriers,
            agc_gain_db,
            fft_gain_db,
            channel,
            bandwidth_mhz,
            mcs,
        })
    }

    /// Borrow complex subcarrier estimates `(re, im)`.
    #[must_use]
    pub fn subcarriers(&self) -> &[(f32, f32)] {
        &self.subcarriers
    }

    /// Compute raw subcarrier amplitude magnitudes `|H_k| = sqrt(re^2 + im^2)`.
    #[must_use]
    pub fn amplitudes(&self) -> Vec<f64> {
        self.subcarriers
            .iter()
            .map(|&(re, im)| f64::from(re).hypot(f64::from(im)))
            .collect()
    }

    /// Compute AGC-invariant L2-normalized amplitude vector `|H_k| / ||H||_2`.
    ///
    /// Cancels any multiplicative broadband AGC step `g_n` while discarding absolute path loss.
    #[must_use]
    pub fn normalized_amplitudes(&self) -> Vec<f64> {
        let amps = self.amplitudes();
        let norm_sq: f64 = amps.iter().map(|a| a * a).sum();
        let norm = norm_sq.sqrt();
        if norm <= 1e-12 || !norm.is_finite() {
            return vec![0.0; amps.len()];
        }
        amps.into_iter().map(|a| a / norm).collect()
    }
}

/// Experimental ground-truth category for controlled lab & synthetic CSI sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CsiSessionLabel {
    /// Authorized quiet empty room (`H0`).
    QuietEmpty,
    /// Authorized room with a stationary object/fixture (`H0` — must never be labeled "empty").
    QuietStaticObject,
    /// Mechanical cylinder fixture moving radially across Fresnel zones (`H1`).
    FixtureMotionRadial,
    /// Mechanical cylinder moving tangentially near a Fresnel amplitude extremum (`H1` blind-spot stress).
    FixtureMotionTangentialBlindSpot,
    /// Negative control: rotating desk/ceiling fan periodic Doppler (`H0`).
    NegativeControlFan,
    /// Negative control: discrete 2-3 dB front-end AGC gain jumps on a static room (`H0`).
    NegativeControlAgcJump,
    /// Qualification fault: packet cadence drops below Doppler Nyquist minimum (`H_abstain`).
    NegativeControlPacketDrop,
    /// Qualification fault: furniture/antenna shifted >= lambda/2 since Day-1 baseline (`H_abstain`).
    NegativeControlLayoutShift,
    /// Boundary test: controlled motion outside the authorized sensing zone (`H0` spillover gate).
    NegativeControlOutOfZoneSpillover,
}

impl CsiSessionLabel {
    /// Human-readable label for evaluation tables and receipts.
    #[must_use]
    pub const fn as_label(self) -> &'static str {
        match self {
            Self::QuietEmpty => "quiet-empty (H0)",
            Self::QuietStaticObject => "quiet-static-object (H0)",
            Self::FixtureMotionRadial => "fixture-radial (H1)",
            Self::FixtureMotionTangentialBlindSpot => "fixture-blindspot (H1)",
            Self::NegativeControlFan => "neg-fan (H0)",
            Self::NegativeControlAgcJump => "neg-agc-jump (H0)",
            Self::NegativeControlPacketDrop => "neg-packet-drop (Abstain)",
            Self::NegativeControlLayoutShift => "neg-layout-shift (Abstain)",
            Self::NegativeControlOutOfZoneSpillover => "neg-spillover (H0-gate)",
        }
    }

    /// True if this session represents target in-zone mechanical fixture motion (`H1`).
    #[must_use]
    pub const fn is_target_motion(self) -> bool {
        matches!(
            self,
            Self::FixtureMotionRadial | Self::FixtureMotionTangentialBlindSpot
        )
    }

    /// True if a qualified detector should abstain (`unavailable`) on this session.
    #[must_use]
    pub const fn expects_abstention(self) -> bool {
        matches!(
            self,
            Self::NegativeControlPacketDrop | Self::NegativeControlLayoutShift
        )
    }
}

/// Complete labeled CSI recording session grouped by day for whole-session/cross-day splits.
#[derive(Debug, Clone, PartialEq)]
pub struct CsiSession {
    /// Unique session identifier (never split across train and test).
    pub session_id: String,
    /// Day index (`1` = calibration/freeze day, `2+` = blind holdout evaluation days).
    pub day_index: u32,
    /// Explicit provenance (`Synthetic`, `Replay`, or `Live`).
    pub source: SourceKind,
    /// Ground-truth experimental regime.
    pub label: CsiSessionLabel,
    /// Ground-truth motion onset monotonic timestamp in ms (only set for `H1` sessions).
    pub motion_onset_ms: Option<u64>,
    /// Ordered CSI frames belonging to this session.
    pub frames: Vec<CsiFrame>,
}

/// Statistics from parsing Espressif `ESP-CSI` (`CSI_DATA,...`) CSV streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EspCsiParseStats {
    /// Valid `CSI_DATA` frames parsed.
    pub frames_parsed: usize,
    /// Non-CSI log lines or malformed rows skipped cleanly.
    pub lines_skipped: usize,
    /// Number of MAC address tokens scrubbed at the parser boundary.
    pub macs_scrubbed: usize,
}

/// Parse a single Espressif `ESP-CSI` line while preserving cross-line `first_ts_us` origin.
pub fn parse_esp_csi_line(
    raw: &str,
    source: SourceKind,
    default_channel: u16,
    first_ts_us: &mut Option<u64>,
    fallback_frame_idx: usize,
    stats: &mut EspCsiParseStats,
) -> Option<CsiFrame> {
    let line = raw.trim();
    if !line.starts_with("CSI_DATA,") {
        if !line.is_empty() {
            stats.lines_skipped += 1;
        }
        return None;
    }
    let Some((prefix, bracket_rest)) = line.split_once('[') else {
        stats.lines_skipped += 1;
        return None;
    };
    let Some((iq_body, _)) = bracket_rest.split_once(']') else {
        stats.lines_skipped += 1;
        return None;
    };

    let cols: Vec<&str> = prefix.split(',').map(str::trim).collect();
    // Scrub MAC field (column 2 in standard Espressif ESP-CSI format) without storing it.
    if cols.get(2).is_some_and(|c| c.contains(':')) {
        stats.macs_scrubbed += 1;
    }

    // Extract optional timestamp (microseconds) if present; fallback to 5 ms nominal spacing.
    // Standard ESP-CSI places local_timestamp around col 19 or col 12 depending on IDF version.
    let parsed_ts_us = cols
        .iter()
        .skip(3)
        .rev()
        .find_map(|c| c.parse::<u64>().ok().filter(|&v| v > 10_000));
    let mono_ns = match parsed_ts_us {
        Some(us) => {
            let origin = *first_ts_us.get_or_insert(us);
            us.saturating_sub(origin).saturating_mul(1_000)
        }
        None => (fallback_frame_idx as u64).saturating_mul(5_000_000),
    };

    // Optional ESP32-S3/C5/C6 `agc_gain` & `fft_gain` fields if present.
    let agc_gain = cols.get(15).and_then(|c| c.parse::<i8>().ok());
    let fft_gain = cols.get(16).and_then(|c| c.parse::<i8>().ok());
    let channel = cols
        .get(12)
        .and_then(|c| c.parse::<u16>().ok())
        .filter(|&ch| (1..=233).contains(&ch))
        .unwrap_or(default_channel);

    let nums: Vec<f32> = iq_body
        .split(|c: char| c == ',' || c.is_ascii_whitespace())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f32>().ok().filter(|v| v.is_finite()))
        .collect();
    if nums.len() < 8 || nums.len() % 2 != 0 {
        stats.lines_skipped += 1;
        return None;
    }

    // Espressif ESP-CSI stores pairs as (imaginary, real) per subcarrier.
    let mut subcarriers = Vec::with_capacity(nums.len() / 2);
    for pair in nums.chunks_exact(2) {
        subcarriers.push((pair[1], pair[0]));
    }

    let provenance = match source {
        SourceKind::Synthetic => TimestampProvenance::SyntheticDeterministic,
        SourceKind::Replay | SourceKind::Live => TimestampProvenance::DeviceClock,
    };

    match CsiFrame::try_new(
        TimestampPair {
            monotonic: MonotonicNs::new(mono_ns),
            wall_utc: None,
            provenance,
        },
        subcarriers,
        agc_gain,
        fft_gain,
        channel,
        20,
        None,
    ) {
        Ok(frame) => {
            stats.frames_parsed += 1;
            Some(frame)
        }
        Err(_) => {
            stats.lines_skipped += 1;
            None
        }
    }
}

/// Parse Espressif `ESP-CSI` serial CSV lines (`CSI_DATA,seq,mac,rssi,...,[i0 q0 i1 q1 ...]`)
/// into privacy-safe `CsiFrame`s, stripping MAC addresses at the boundary.
///
/// Supports both classic ESP32 (`esp-csi`) and ESP32-S3/C5/C6 CSV layouts where the final
/// bracketed field holds alternating signed integers `[imag, real, ...]` (or `[real, imag, ...]`).
pub fn parse_esp_csi_csv(
    csv_text: &str,
    source: SourceKind,
    default_channel: u16,
) -> (Vec<CsiFrame>, EspCsiParseStats) {
    let mut frames = Vec::new();
    let mut stats = EspCsiParseStats::default();
    let mut first_ts_us: Option<u64> = None;

    for raw in csv_text.lines() {
        if let Some(frame) = parse_esp_csi_line(
            raw,
            source,
            default_channel,
            &mut first_ts_us,
            frames.len(),
            &mut stats,
        ) {
            frames.push(frame);
        }
    }

    (frames, stats)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{CsiFrame, parse_esp_csi_csv};
    use crate::provenance::SourceKind;
    use crate::units::{MonotonicNs, TimestampPair, TimestampProvenance};

    #[test]
    fn normalized_amplitudes_are_invariant_to_multiplicative_agc_steps() {
        let ts = TimestampPair {
            monotonic: MonotonicNs::new(0),
            wall_utc: None,
            provenance: TimestampProvenance::SyntheticDeterministic,
        };
        let base = CsiFrame::try_new(
            ts,
            vec![(3.0, 4.0), (6.0, 8.0), (0.0, 5.0), (5.0, 0.0)],
            Some(10),
            Some(0),
            36,
            20,
            Some(0),
        )
        .unwrap();
        // Multiply entire frame by 2.0 (+6 dB AGC step)
        let agc_stepped = CsiFrame::try_new(
            ts,
            vec![(6.0, 8.0), (12.0, 16.0), (0.0, 10.0), (10.0, 0.0)],
            Some(16),
            Some(0),
            36,
            20,
            Some(0),
        )
        .unwrap();

        let n1 = base.normalized_amplitudes();
        let n2 = agc_stepped.normalized_amplitudes();
        for (a, b) in n1.iter().zip(n2.iter()) {
            assert!((a - b).abs() < 1e-9);
        }
    }

    #[test]
    fn esp_csi_csv_parser_scrubs_macs_and_parses_iq_pairs() {
        let sample = "\
I (1234) wifi: ready
CSI_DATA,1,AA:BB:CC:DD:EE:FF,-45,11,0,0,0,0,0,0,0,36,0,0,18,4,1000000,128,[1,2,3,4,5,6,7,8]
CSI_DATA,2,AA:BB:CC:DD:EE:FF,-45,11,0,0,0,0,0,0,0,36,0,0,18,4,1005000,128,[2,3,4,5,6,7,8,9]
";
        let (frames, stats) = parse_esp_csi_csv(sample, SourceKind::Replay, 36);
        assert_eq!(stats.frames_parsed, 2);
        assert_eq!(stats.macs_scrubbed, 2);
        assert_eq!(stats.lines_skipped, 1);
        assert_eq!(frames[0].subcarriers().len(), 4);
        assert_eq!(frames[0].subcarriers()[0], (2.0, 1.0)); // (re, im)
        assert_eq!(frames[1].timestamp.monotonic.as_ns(), 5_000_000);
        assert_eq!(frames[0].agc_gain_db, Some(18));
        assert_eq!(frames[0].fft_gain_db, Some(4));
    }
}
