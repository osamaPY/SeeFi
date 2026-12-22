//! SigMF-inspired paired aggregate replay container (`.seefi-meta.json` + `.seefi-bin`).
//!
//! Enforces ADR-3 and SeeFi's privacy boundary:
//! - Aggregate frequency bins and explicit gaps only (zero raw I/Q fields in the schema).
//! - Human-auditable `.seefi-meta.json` receipt with mandatory SHA-256 verification of `.seefi-bin`.
//! - Strictly zero external crates (hand-rolled binary framing and minimal JSON writer/reader).

use std::fs;
use std::path::{Path, PathBuf};

use crate::CORE_SCHEMA_VERSION;
use crate::error::CoreError;
use crate::provenance::{GainConfig, SourceKind};
use crate::sha256::sha256_hex;
use crate::spectrum::{
    AcquisitionGap, BinSample, GapReason, SpectrumTimeline, SweepRow, TimelineEntry,
};
use crate::units::{
    CalibrationId, CalibrationState, FrequencyRange, Hz, MonotonicNs, TimestampPair,
    TimestampProvenance, WallTimeUtcNs,
};

const BIN_MAGIC: &[u8; 8] = b"SEEFI\x00\x01\x00";
const RECORD_SWEEP: u8 = 0x01;
const RECORD_GAP: u8 = 0x02;

/// Paths and integrity receipt returned after writing a paired replay capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedReplayPaths {
    /// Path to the human-readable `.seefi-meta.json` receipt.
    pub meta_path: PathBuf,
    /// Path to the compact versioned binary `.seefi-bin` frame stream.
    pub bin_path: PathBuf,
    /// Verified lowercase hex SHA-256 of `.seefi-bin`.
    pub data_sha256: String,
}

fn validate_replay_stem(stem: &str) -> Result<(), CoreError> {
    let ok = !stem.is_empty()
        && stem.len() <= 80
        && !stem.starts_with('.')
        && stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.');
    if !ok {
        return Err(CoreError::Format(format!(
            "invalid replay stem '{stem}': use one filename of letters, digits, '.', '_' or '-'"
        )));
    }
    Ok(())
}

/// Write a `SpectrumTimeline` as a SigMF-inspired `.seefi-meta.json` + `.seefi-bin` pair.
pub fn write_paired_replay(
    out_dir: &Path,
    stem: &str,
    timeline: &SpectrumTimeline,
) -> Result<PairedReplayPaths, CoreError> {
    validate_replay_stem(stem)?;
    fs::create_dir_all(out_dir).map_err(|e| CoreError::Io(e.to_string()))?;

    let bin_filename = format!("{stem}.seefi-bin");
    let meta_filename = format!("{stem}.seefi-meta.json");
    let bin_path = out_dir.join(&bin_filename);
    let meta_path = out_dir.join(&meta_filename);

    let bin_bytes = encode_timeline_bin(timeline);
    let data_sha256 = sha256_hex(&bin_bytes);

    let meta_json = format_meta_json(&bin_filename, &data_sha256, timeline);

    fs::write(&bin_path, &bin_bytes).map_err(|e| CoreError::Io(e.to_string()))?;
    fs::write(&meta_path, meta_json.as_bytes()).map_err(|e| CoreError::Io(e.to_string()))?;

    Ok(PairedReplayPaths {
        meta_path,
        bin_path,
        data_sha256,
    })
}

/// Read and integrity-verify a paired `.seefi-meta.json` + `.seefi-bin` replay capture.
pub fn read_paired_replay(meta_path: &Path) -> Result<SpectrumTimeline, CoreError> {
    let meta_text = fs::read_to_string(meta_path).map_err(|e| CoreError::Io(e.to_string()))?;
    let meta = parse_replay_meta(&meta_text)?;
    let parent = meta_path.parent().unwrap_or_else(|| Path::new("."));
    let bin_bytes =
        fs::read(parent.join(&meta.data_file)).map_err(|e| CoreError::Io(e.to_string()))?;
    meta.decode(&bin_bytes)
}

/// Like [`read_paired_replay`], for contents already in memory. Also returns the name of the data
/// file that the description asks for.
pub fn decode_paired_replay(
    meta_text: &str,
    bin_bytes: &[u8],
) -> Result<(String, SpectrumTimeline), CoreError> {
    let meta = parse_replay_meta(meta_text)?;
    let timeline = meta.decode(bin_bytes)?;
    Ok((meta.data_file, timeline))
}

/// Contents of a `.seefi-meta.json` file.
struct ReplayMeta {
    source: SourceKind,
    data_file: String,
    data_sha256: String,
    calibration: CalibrationState,
    quarantined: u64,
}

impl ReplayMeta {
    fn decode(&self, bin_bytes: &[u8]) -> Result<SpectrumTimeline, CoreError> {
        let actual = sha256_hex(bin_bytes);
        if actual != self.data_sha256 {
            return Err(CoreError::IntegrityMismatch {
                expected: self.data_sha256.clone(),
                actual,
            });
        }
        decode_timeline_bin(
            bin_bytes,
            self.source,
            self.calibration.clone(),
            self.quarantined,
        )
    }
}

fn parse_replay_meta(meta_text: &str) -> Result<ReplayMeta, CoreError> {
    let source_str = extract_json_string(meta_text, "source")
        .ok_or_else(|| CoreError::Format("missing 'source' in .seefi-meta.json".to_owned()))?;
    let source = match source_str.as_str() {
        "SYNTHETIC" => SourceKind::Synthetic,
        "REPLAY" => SourceKind::Replay,
        "LIVE" => SourceKind::Live,
        other => {
            return Err(CoreError::Format(format!(
                "unknown source '{other}' in .seefi-meta.json"
            )));
        }
    };

    let data_file = extract_json_string(meta_text, "data_file")
        .ok_or_else(|| CoreError::Format("missing 'data_file' in .seefi-meta.json".to_owned()))?;
    let expected_sha = extract_json_string(meta_text, "data_sha256")
        .ok_or_else(|| CoreError::Format("missing 'data_sha256' in .seefi-meta.json".to_owned()))?;

    let cal_kind = extract_json_string(meta_text, "calibration_state").ok_or_else(|| {
        CoreError::Format("missing 'calibration_state' in .seefi-meta.json".to_owned())
    })?;
    let calibration = match cal_kind.as_str() {
        "Uncalibrated" => CalibrationState::Uncalibrated,
        "Calibrated" => {
            let cal_id = extract_json_string(meta_text, "calibration_id").ok_or_else(|| {
                CoreError::Format("missing 'calibration_id' for Calibrated state".to_owned())
            })?;
            let cal_low = extract_json_u64(meta_text, "calibration_low_hz")
                .ok_or_else(|| CoreError::Format("missing 'calibration_low_hz'".to_owned()))?;
            let cal_high = extract_json_u64(meta_text, "calibration_high_hz")
                .ok_or_else(|| CoreError::Format("missing 'calibration_high_hz'".to_owned()))?;
            CalibrationState::Calibrated {
                id: CalibrationId::try_new(cal_id)?,
                valid_band: FrequencyRange::try_new(Hz::from_hz(cal_low), Hz::from_hz(cal_high))?,
            }
        }
        other => {
            return Err(CoreError::Format(format!(
                "unknown calibration_state '{other}'"
            )));
        }
    };

    let quarantined = extract_json_u64(meta_text, "quarantined_non_monotonic").unwrap_or(0);

    // Guard against path traversal: data_file must be a single relative filename in meta_path's dir.
    let mut comps = Path::new(&data_file).components();
    let is_single_normal =
        matches!(comps.next(), Some(std::path::Component::Normal(_))) && comps.next().is_none();
    if !is_single_normal {
        return Err(CoreError::Format(format!(
            "invalid data_file '{data_file}': must be a plain filename without directory traversal"
        )));
    }
    Ok(ReplayMeta {
        source,
        data_file,
        data_sha256: expected_sha,
        calibration,
        quarantined,
    })
}

/// Encode a `SpectrumTimeline` into the compact versioned `.seefi-bin` byte format.
#[must_use]
pub fn encode_timeline_bin(timeline: &SpectrumTimeline) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(BIN_MAGIC);
    buf.extend_from_slice(&(timeline.entries().len() as u32).to_le_bytes());

    for entry in timeline.entries() {
        match entry {
            TimelineEntry::Sweep(row) => {
                buf.push(RECORD_SWEEP);
                let ts = row.timestamp();
                buf.extend_from_slice(&ts.monotonic.as_ns().to_le_bytes());
                match ts.wall_utc {
                    Some(w) => {
                        buf.push(1);
                        buf.extend_from_slice(&w.as_ns().to_le_bytes());
                    }
                    None => {
                        buf.push(0);
                        buf.extend_from_slice(&0i64.to_le_bytes());
                    }
                }
                buf.push(match ts.provenance {
                    TimestampProvenance::SyntheticDeterministic => 0,
                    TimestampProvenance::DeviceClock => 1,
                    TimestampProvenance::HostArrival => 2,
                });
                buf.extend_from_slice(&row.range().low().as_hz().to_le_bytes());
                buf.extend_from_slice(&row.range().high().as_hz().to_le_bytes());
                buf.extend_from_slice(&row.bin_width().as_hz().to_le_bytes());

                match row.gain() {
                    Some(g) => {
                        buf.push(1);
                        buf.push(u8::from(g.rf_amp_enabled));
                        buf.push(g.lna_db);
                        buf.push(g.vga_db);
                    }
                    None => {
                        buf.extend_from_slice(&[0, 0, 0, 0]);
                    }
                }

                let q = row.quality();
                let mut flag_bits: u8 = 0;
                if q.gain_changed {
                    flag_bits |= 0x01;
                }
                if q.non_monotonic_quarantined {
                    flag_bits |= 0x02;
                }
                buf.push(flag_bits);

                buf.extend_from_slice(&(row.bins().len() as u32).to_le_bytes());
                for &bin in row.bins() {
                    match bin {
                        BinSample::Value(v) => {
                            buf.push(0);
                            buf.extend_from_slice(&v.to_le_bytes());
                        }
                        BinSample::Clipped(v) => {
                            buf.push(1);
                            buf.extend_from_slice(&v.to_le_bytes());
                        }
                        BinSample::Missing => {
                            buf.push(2);
                            buf.extend_from_slice(&0.0f32.to_le_bytes());
                        }
                    }
                }
            }
            TimelineEntry::Gap(gap) => {
                buf.push(RECORD_GAP);
                buf.extend_from_slice(&gap.start().as_ns().to_le_bytes());
                buf.extend_from_slice(&gap.end().as_ns().to_le_bytes());
                buf.push(match gap.reason() {
                    GapReason::IntentionalFixture => 0,
                    GapReason::DeviceDisconnect => 1,
                    GapReason::Backpressure => 2,
                    GapReason::NonMonotonicQuarantine => 3,
                    GapReason::StalledStream => 4,
                    GapReason::GainReconfiguration => 5,
                });
            }
        }
    }
    buf
}

fn decode_timeline_bin(
    bytes: &[u8],
    source: SourceKind,
    calibration: CalibrationState,
    quarantined_count: u64,
) -> Result<SpectrumTimeline, CoreError> {
    let mut cur = ByteCursor::new(bytes);
    let magic = cur.read_bytes(8)?;
    if magic != BIN_MAGIC {
        return Err(CoreError::Format(
            "invalid .seefi-bin magic header".to_owned(),
        ));
    }
    let entry_count = cur.read_u32()? as usize;
    // Smallest possible record is RECORD_GAP (18 bytes)
    if entry_count > cur.remaining() / 18 {
        return Err(CoreError::Format(format!(
            "corrupt .seefi-bin: entry_count {entry_count} exceeds remaining {} bytes",
            cur.remaining()
        )));
    }
    let mut timeline = SpectrumTimeline::new(source, calibration.clone());
    timeline.restore_quarantined_count(quarantined_count);

    for _ in 0..entry_count {
        let tag = cur.read_u8()?;
        match tag {
            RECORD_SWEEP => {
                let mono = MonotonicNs::new(cur.read_u64()?);
                let has_wall = cur.read_u8()? != 0;
                let wall_raw = cur.read_i64()?;
                let wall_utc = if has_wall {
                    Some(WallTimeUtcNs::new(wall_raw))
                } else {
                    None
                };
                let provenance = match cur.read_u8()? {
                    0 => TimestampProvenance::SyntheticDeterministic,
                    1 => TimestampProvenance::DeviceClock,
                    2 => TimestampProvenance::HostArrival,
                    other => {
                        return Err(CoreError::Format(format!(
                            "unknown timestamp provenance tag {other}"
                        )));
                    }
                };
                let low_hz = cur.read_u64()?;
                let high_hz = cur.read_u64()?;
                let bin_width_hz = cur.read_u64()?;
                let range = FrequencyRange::try_new(Hz::from_hz(low_hz), Hz::from_hz(high_hz))?;

                let has_gain = cur.read_u8()? != 0;
                let rf_amp = cur.read_u8()? != 0;
                let lna_db = cur.read_u8()?;
                let vga_db = cur.read_u8()?;
                let gain = if has_gain {
                    Some(GainConfig {
                        rf_amp_enabled: rf_amp,
                        lna_db,
                        vga_db,
                    })
                } else {
                    None
                };

                let flag_bits = cur.read_u8()?;
                let bin_count = cur.read_u32()? as usize;
                // Each encoded bin is 5 bytes (1 tag + 4 f32)
                if bin_count > cur.remaining() / 5 {
                    return Err(CoreError::Format(format!(
                        "corrupt .seefi-bin: bin_count {bin_count} exceeds remaining {} bytes",
                        cur.remaining()
                    )));
                }
                let mut bins = Vec::with_capacity(bin_count);
                for _ in 0..bin_count {
                    let btag = cur.read_u8()?;
                    let bval = cur.read_f32()?;
                    let sample = match btag {
                        0 => BinSample::try_value(bval)?,
                        1 => BinSample::try_clipped(bval)?,
                        2 => BinSample::Missing,
                        other => {
                            return Err(CoreError::Format(format!(
                                "unknown bin sample tag {other}"
                            )));
                        }
                    };
                    bins.push(sample);
                }

                let mut row = SweepRow::try_new(
                    TimestampPair {
                        monotonic: mono,
                        wall_utc,
                        provenance,
                    },
                    range,
                    Hz::from_hz(bin_width_hz),
                    &calibration,
                    gain,
                    bins,
                )?;
                if (flag_bits & 0x01) != 0 {
                    row.mark_gain_changed();
                }
                if (flag_bits & 0x02) != 0 {
                    row.mark_non_monotonic_quarantined();
                }
                let _ = timeline.push_sweep(row)?;
            }
            RECORD_GAP => {
                let start = MonotonicNs::new(cur.read_u64()?);
                let end = MonotonicNs::new(cur.read_u64()?);
                let reason = match cur.read_u8()? {
                    0 => GapReason::IntentionalFixture,
                    1 => GapReason::DeviceDisconnect,
                    2 => GapReason::Backpressure,
                    3 => GapReason::NonMonotonicQuarantine,
                    4 => GapReason::StalledStream,
                    5 => GapReason::GainReconfiguration,
                    other => {
                        return Err(CoreError::Format(format!("unknown gap reason tag {other}")));
                    }
                };
                timeline.push_gap(AcquisitionGap::try_new(start, end, reason)?);
            }
            other => {
                return Err(CoreError::Format(format!("unknown record tag {other:#x}")));
            }
        }
    }

    if !cur.is_eof() {
        return Err(CoreError::Format(
            "unexpected trailing bytes in .seefi-bin".to_owned(),
        ));
    }

    Ok(timeline)
}

fn format_meta_json(data_file: &str, data_sha256: &str, timeline: &SpectrumTimeline) -> String {
    let mut sweep_count: u64 = 0;
    let mut gap_count: u64 = 0;
    let mut total_clipped: u64 = 0;
    let mut total_missing: u64 = 0;
    let mut min_hz: Option<u64> = None;
    let mut max_hz: Option<u64> = None;
    let mut gap_entries = Vec::new();

    for entry in timeline.entries() {
        match entry {
            TimelineEntry::Sweep(row) => {
                sweep_count += 1;
                total_clipped += u64::from(row.quality().clipped_bins);
                total_missing += u64::from(row.quality().missing_bins);
                let lo = row.range().low().as_hz();
                let hi = row.range().high().as_hz();
                min_hz = Some(min_hz.map_or(lo, |m| m.min(lo)));
                max_hz = Some(max_hz.map_or(hi, |m| m.max(hi)));
            }
            TimelineEntry::Gap(gap) => {
                gap_count += 1;
                gap_entries.push(format!(
                    "    {{\"start_ns\": {}, \"end_ns\": {}, \"duration_ns\": {}, \"reason\": \"{}\"}}",
                    gap.start().as_ns(),
                    gap.end().as_ns(),
                    gap.duration_ns(),
                    json_escape(gap.reason().as_label()),
                ));
            }
        }
    }

    let (cal_state_str, cal_extra) = match timeline.calibration() {
        CalibrationState::Uncalibrated => ("Uncalibrated", String::new()),
        CalibrationState::Calibrated { id, valid_band } => (
            "Calibrated",
            format!(
                "  \"calibration_id\": \"{}\",\n  \"calibration_low_hz\": {},\n  \"calibration_high_hz\": {},\n",
                json_escape(id.as_str()),
                valid_band.low().as_hz(),
                valid_band.high().as_hz(),
            ),
        ),
    };

    let gaps_block = if gap_entries.is_empty() {
        "[]".to_owned()
    } else {
        format!("[\n{}\n  ]", gap_entries.join(",\n"))
    };

    format!(
        "{{\n\
  \"schema_version\": \"{}\",\n\
  \"format\": \"seefi-paired-aggregate-v1\",\n\
  \"raw_iq_retained\": false,\n\
  \"source\": \"{}\",\n\
  \"is_sensor_evidence\": {},\n\
  \"calibration_state\": \"{}\",\n\
{}\
  \"power_unit\": \"{}\",\n\
  \"frequency_low_hz\": {},\n\
  \"frequency_high_hz\": {},\n\
  \"sweep_count\": {},\n\
  \"gap_count\": {},\n\
  \"quarantined_non_monotonic\": {},\n\
  \"total_clipped_bins\": {},\n\
  \"total_missing_bins\": {},\n\
  \"data_file\": \"{}\",\n\
  \"data_sha256\": \"{}\",\n\
  \"gaps\": {}\n\
}}\n",
        json_escape(CORE_SCHEMA_VERSION),
        timeline.source().badge(),
        timeline.source().is_sensor_evidence(),
        cal_state_str,
        cal_extra,
        json_escape(timeline.calibration().power_unit().display_label()),
        min_hz.unwrap_or(0),
        max_hz.unwrap_or(0),
        sweep_count,
        gap_count,
        timeline.quarantined_non_monotonic_count(),
        total_clipped,
        total_missing,
        json_escape(data_file),
        data_sha256,
        gaps_block,
    )
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let pos = json.find(&needle)?;
    let rest = &json[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let mut chars = after_colon[1..].chars();
    let mut val = String::new();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(esc) = chars.next() {
                    match esc {
                        '"' => val.push('"'),
                        '\\' => val.push('\\'),
                        'n' => val.push('\n'),
                        'r' => val.push('\r'),
                        't' => val.push('\t'),
                        other => val.push(other),
                    }
                }
            }
            '"' => return Some(val),
            other => val.push(other),
        }
    }
    None
}

fn extract_json_u64(json: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\"");
    let pos = json.find(&needle)?;
    let rest = &json[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    let digits: String = after_colon
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse::<u64>().ok()
}

struct ByteCursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> ByteCursor<'a> {
    const fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    const fn is_eof(&self) -> bool {
        self.pos >= self.data.len()
    }

    const fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], CoreError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| CoreError::Format("binary cursor overflow".to_owned()))?;
        if end > self.data.len() {
            return Err(CoreError::Format("unexpected EOF in .seefi-bin".to_owned()));
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8, CoreError> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_u32(&mut self) -> Result<u32, CoreError> {
        let b = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_u64(&mut self) -> Result<u64, CoreError> {
        let b = self.read_bytes(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_i64(&mut self) -> Result<i64, CoreError> {
        let b = self.read_bytes(8)?;
        Ok(i64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_f32(&mut self) -> Result<f32, CoreError> {
        let b = self.read_bytes(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::env;
    use std::fs;

    use super::{read_paired_replay, write_paired_replay};
    use crate::error::CoreError;
    use crate::fixture::{generate_canonical_v1, generate_faults_v1};

    #[test]
    fn paired_replay_round_trips_canonical_and_detects_tampering() {
        let (_, tl) = generate_canonical_v1().unwrap();
        let dir = env::temp_dir().join("seefi-test-replay-canonical");
        let _ = fs::remove_dir_all(&dir);

        let paths = write_paired_replay(&dir, "canonical", &tl).unwrap();
        let loaded = read_paired_replay(&paths.meta_path).unwrap();
        assert_eq!(loaded, tl);

        // Corrupt 1 byte in .seefi-bin and verify SHA-256 check rejects it.
        let mut raw = fs::read(&paths.bin_path).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0xff;
        fs::write(&paths.bin_path, &raw).unwrap();
        assert!(matches!(
            read_paired_replay(&paths.meta_path),
            Err(CoreError::IntegrityMismatch { .. })
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn paired_replay_preserves_fault_flags_and_quarantine_count() {
        let (_, tl) = generate_faults_v1().unwrap();
        let dir = env::temp_dir().join("seefi-test-replay-faults");
        let _ = fs::remove_dir_all(&dir);

        let paths = write_paired_replay(&dir, "faults", &tl).unwrap();
        let loaded = read_paired_replay(&paths.meta_path).unwrap();
        assert_eq!(loaded, tl);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn paired_replay_rejects_path_traversal_and_oversized_bin_count() {
        let (_, tl) = generate_canonical_v1().unwrap();
        let dir = env::temp_dir().join("seefi-test-replay-hardening");
        let _ = fs::remove_dir_all(&dir);
        let paths = write_paired_replay(&dir, "safe", &tl).unwrap();

        // 1. Path traversal in metadata binary_file must fail cleanly.
        let meta = fs::read_to_string(&paths.meta_path).unwrap();
        let evil_meta = meta.replace("safe.seefi-bin", "../evil.seefi-bin");
        let evil_meta_path = dir.join("evil.seefi-meta.json");
        fs::write(&evil_meta_path, evil_meta).unwrap();
        assert!(matches!(
            read_paired_replay(&evil_meta_path),
            Err(CoreError::Format(_))
        ));

        // 2. A checksum-valid header claiming u32::MAX entries must reject before allocation.
        let mut fake_bin = Vec::new();
        fake_bin.extend_from_slice(b"SEEFI\x00\x01\x00");
        fake_bin.extend_from_slice(&u32::MAX.to_le_bytes());
        let bad_bin_path = dir.join("badbin.seefi-bin");
        fs::write(&bad_bin_path, &fake_bin).unwrap();
        let bad_sha = crate::sha256::sha256_hex(&fake_bin);
        let bad_meta_path = dir.join("badbin.seefi-meta.json");
        let bad_meta = format!(
            "{{\n  \"source\": \"REPLAY\",\n  \"data_file\": \"badbin.seefi-bin\",\n  \"data_sha256\": \"{bad_sha}\",\n  \"calibration_state\": \"Uncalibrated\"\n}}\n"
        );
        fs::write(&bad_meta_path, bad_meta).unwrap();
        assert!(matches!(
            read_paired_replay(&bad_meta_path),
            Err(CoreError::Format(_))
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn replay_stem_cannot_escape_the_output_directory() {
        let (_, tl) = generate_canonical_v1().unwrap();
        let dir = env::temp_dir().join("seefi-test-replay-stem");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let outside = env::temp_dir().join("seefi-stem-escape.seefi-bin");
        let _ = fs::remove_file(&outside);

        assert!(write_paired_replay(&dir, "../seefi-stem-escape", &tl).is_err());
        assert!(write_paired_replay(&dir, "foo/bar", &tl).is_err());
        assert!(write_paired_replay(&dir, "..", &tl).is_err());
        assert!(!outside.exists());

        let paths = write_paired_replay(&dir, "safe-stem_1", &tl).unwrap();
        assert_eq!(paths.bin_path.parent(), Some(dir.as_path()));
        assert!(paths.bin_path.ends_with("safe-stem_1.seefi-bin"));

        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_file(&outside);
    }
}
