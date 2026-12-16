//! Zero-dependency streaming `ESP-CSI` line ingestion & privacy-safe aggregate receipt export.
//!
//! Reads `CSI_DATA,...` lines from any `BufRead` source (e.g., Linux USB-UART `/dev/ttyUSB0`,
//! piped serial utility, or stdin) while scrubbing MAC addresses at the very first boundary
//! and emitting SHA-256-digested aggregate-only JSON bench receipts.

use std::io::BufRead;

use crate::CORE_SCHEMA_VERSION;
use crate::csi_frame::{CsiFrame, EspCsiParseStats, parse_esp_csi_line};
use crate::provenance::SourceKind;
use crate::sha256::sha256_hex;

/// Aggregate-only telemetry summary of a bounded foreground `ESP-CSI` stream session.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveCsiStreamSummary {
    /// Total valid CSI frames ingested.
    pub frames_ingested: usize,
    /// Non-CSI or malformed lines skipped cleanly.
    pub lines_skipped: usize,
    /// MAC address tokens scrubbed at the parser boundary (never stored).
    pub macs_scrubbed: usize,
    /// Number of active subcarriers per frame (from first valid frame).
    pub subcarriers_per_frame: usize,
    /// Effective measured packet rate in Hz across the session span.
    pub effective_rate_hz: f64,
    /// Observed minimum and maximum `agc_gain_db` values, if exposed by firmware.
    pub agc_gain_range: Option<(i8, i8)>,
    /// Observed minimum and maximum `fft_gain_db` values, if exposed by firmware.
    pub fft_gain_range: Option<(i8, i8)>,
    /// SHA-256 hex digest over deterministic frame timestamps & L2-normalized amplitude summaries.
    pub aggregate_sha256: String,
}

/// Ingest up to `max_frames` `ESP-CSI` lines from a buffered reader, scrubbing MACs at the boundary.
pub fn ingest_esp_csi_stream<R: BufRead>(
    mut reader: R,
    source: SourceKind,
    default_channel: u16,
    max_frames: usize,
) -> (Vec<CsiFrame>, LiveCsiStreamSummary) {
    let mut frames = Vec::new();
    let mut total_stats = EspCsiParseStats::default();
    let mut line = String::new();
    let mut first_ts_us: Option<u64> = None;

    while frames.len() < max_frames {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                if let Some(frame) = parse_esp_csi_line(
                    &line,
                    source,
                    default_channel,
                    &mut first_ts_us,
                    frames.len(),
                    &mut total_stats,
                ) {
                    frames.push(frame);
                }
            }
        }
    }

    let summary = summarize_ingested_frames(&frames, total_stats);
    (frames, summary)
}

fn summarize_ingested_frames(frames: &[CsiFrame], stats: EspCsiParseStats) -> LiveCsiStreamSummary {
    let subcarriers_per_frame = frames.first().map_or(0, |f| f.subcarriers().len());
    let effective_rate_hz = match (frames.first(), frames.last()) {
        (Some(a), Some(b)) if frames.len() >= 2 => {
            let dt_ns = b
                .timestamp
                .monotonic
                .as_ns()
                .saturating_sub(a.timestamp.monotonic.as_ns());
            if dt_ns > 0 {
                ((frames.len() - 1) as f64) / ((dt_ns as f64) / 1_000_000_000.0)
            } else {
                0.0
            }
        }
        _ => 0.0,
    };

    let mut agc_min: Option<i8> = None;
    let mut agc_max: Option<i8> = None;
    let mut fft_min: Option<i8> = None;
    let mut fft_max: Option<i8> = None;
    let mut digest_bytes = Vec::with_capacity(frames.len() * 16);

    for f in frames {
        digest_bytes.extend_from_slice(&f.timestamp.monotonic.as_ns().to_le_bytes());
        let norm_sum: f64 = f.normalized_amplitudes().into_iter().sum();
        digest_bytes.extend_from_slice(&(norm_sum as f32).to_le_bytes());
        if let Some(a) = f.agc_gain_db {
            agc_min = Some(agc_min.map_or(a, |m| m.min(a)));
            agc_max = Some(agc_max.map_or(a, |m| m.max(a)));
        }
        if let Some(g) = f.fft_gain_db {
            fft_min = Some(fft_min.map_or(g, |m| m.min(g)));
            fft_max = Some(fft_max.map_or(g, |m| m.max(g)));
        }
    }

    LiveCsiStreamSummary {
        frames_ingested: frames.len(),
        lines_skipped: stats.lines_skipped,
        macs_scrubbed: stats.macs_scrubbed,
        subcarriers_per_frame,
        effective_rate_hz,
        agc_gain_range: agc_min.zip(agc_max),
        fft_gain_range: fft_min.zip(fft_max),
        aggregate_sha256: sha256_hex(&digest_bytes),
    }
}

/// Format a privacy-safe, aggregate-only JSON bench receipt (zero MACs, zero payloads).
#[must_use]
pub fn format_csi_bench_receipt_json(
    session_id: &str,
    source: SourceKind,
    summary: &LiveCsiStreamSummary,
) -> String {
    let agc_str = match summary.agc_gain_range {
        Some((lo, hi)) => format!("[{lo}, {hi}]"),
        None => "null".to_owned(),
    };
    let fft_str = match summary.fft_gain_range {
        Some((lo, hi)) => format!("[{lo}, {hi}]"),
        None => "null".to_owned(),
    };
    let escaped_session: String = session_id
        .chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            '\n' => vec!['\\', 'n'],
            '\r' => vec!['\\', 'r'],
            '\t' => vec!['\\', 't'],
            c if (c as u32) < 0x20 => vec![' '],
            c => vec![c],
        })
        .collect();
    format!(
        "{{\n\
  \"schema_version\": \"{CORE_SCHEMA_VERSION}\",\n\
  \"format\": \"seefi-csi-bench-receipt-v1\",\n\
  \"raw_payload_retained\": false,\n\
  \"mac_addresses_retained\": false,\n\
  \"session_id\": \"{escaped_session}\",\n\
  \"source\": \"{}\",\n\
  \"frames_ingested\": {},\n\
  \"lines_skipped\": {},\n\
  \"macs_scrubbed_at_boundary\": {},\n\
  \"subcarriers_per_frame\": {},\n\
  \"effective_rate_hz\": {:.2},\n\
  \"agc_gain_db_range\": {agc_str},\n\
  \"fft_gain_db_range\": {fft_str},\n\
  \"aggregate_sha256\": \"{}\"\n\
}}\n",
        source.badge(),
        summary.frames_ingested,
        summary.lines_skipped,
        summary.macs_scrubbed,
        summary.subcarriers_per_frame,
        summary.effective_rate_hz,
        summary.aggregate_sha256,
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::io::Cursor;

    use super::{format_csi_bench_receipt_json, ingest_esp_csi_stream};
    use crate::provenance::SourceKind;

    #[test]
    fn streaming_esp_csi_ingestor_scrubs_macs_and_produces_aggregate_receipt() {
        let stream = "\
I (100) esp-csi: boot\n\
CSI_DATA,1,DE:AD:BE:EF:00:01,-42,11,0,0,0,0,0,0,0,36,0,0,18,2,1000000,128,[1,2,3,4,5,6,7,8]\n\
CSI_DATA,2,DE:AD:BE:EF:00:01,-42,11,0,0,0,0,0,0,0,36,0,0,19,2,1005000,128,[2,3,4,5,6,7,8,9]\n\
CSI_DATA,3,DE:AD:BE:EF:00:01,-42,11,0,0,0,0,0,0,0,36,0,0,18,3,1010000,128,[1,3,3,5,5,7,7,9]\n";

        let (frames, summary) =
            ingest_esp_csi_stream(Cursor::new(stream.as_bytes()), SourceKind::Live, 36, 100);
        assert_eq!(frames.len(), 3);
        assert_eq!(summary.macs_scrubbed, 3);
        assert_eq!(summary.lines_skipped, 1);
        assert_eq!(summary.agc_gain_range, Some((18, 19)));
        assert_eq!(summary.fft_gain_range, Some((2, 3)));

        let json = format_csi_bench_receipt_json("esp32-mock-01", SourceKind::Live, &summary);
        assert!(json.contains("\"mac_addresses_retained\": false"));
        assert!(!json.contains("DE:AD:BE:EF"));
    }

    #[test]
    fn streaming_esp_csi_preserves_hardware_timestamps_and_escapes_session_id() {
        // 25 ms spacing = 40.0 Hz (must not be rewritten to synthetic 5 ms / 200 Hz).
        let stream = "\
CSI_DATA,1,AA:BB:CC:DD:EE:FF,-40,11,0,0,0,0,0,0,0,36,0,0,18,2,2000000,128,[1,2,3,4,5,6,7,8]\n\
CSI_DATA,2,AA:BB:CC:DD:EE:FF,-40,11,0,0,0,0,0,0,0,36,0,0,18,2,2025000,128,[1,2,3,4,5,6,7,8]\n\
CSI_DATA,3,AA:BB:CC:DD:EE:FF,-40,11,0,0,0,0,0,0,0,36,0,0,18,2,2050000,128,[1,2,3,4,5,6,7,8]\n";
        let (frames, summary) =
            ingest_esp_csi_stream(Cursor::new(stream.as_bytes()), SourceKind::Live, 36, 100);
        assert_eq!(frames.len(), 3);
        assert_eq!(frames[0].timestamp.monotonic.as_ns(), 0);
        assert_eq!(frames[1].timestamp.monotonic.as_ns(), 25_000_000);
        assert_eq!(frames[2].timestamp.monotonic.as_ns(), 50_000_000);
        assert!(
            (summary.effective_rate_hz - 40.0).abs() < 0.1,
            "expected ~40 Hz, got {}",
            summary.effective_rate_hz
        );

        let json = format_csi_bench_receipt_json("bench\"a\\b\nc", SourceKind::Live, &summary);
        assert!(json.contains("\"session_id\": \"bench\\\"a\\\\b\\nc\""));
    }
}
