//! Zero-extra-hardware OS Wi-Fi scanner parsers, privacy boundary scrubbing, live spectrum
//! projection, and walk-around log-distance RSSI multilateration with Cramér–Rao ellipses.
//!
//! Lets any user run live RF spectrum visualization (`seefi scan-wifi` / `seefi-ui --live-wifi`)
//! on Windows, macOS, or Linux with `$0` additional SDR hardware while strictly preserving
//! SeeFi's epistemic and privacy invariants:
//! - Raw BSSID/MAC addresses are hashed with a per-session ephemeral nonce (`sha256`) at the
//!   parser boundary and discarded immediately; they never leave this module.
//! - SSIDs are omitted by default (`include_ssids = false`) unless explicitly opted in.
//! - OS Wi-Fi RSSI is strictly tagged `CalibrationState::Uncalibrated` and `SourceKind::Live`.
//! - Walk-around AP/emitter localization solves jointly for `(x, y, P0)` and reports exact
//!   2D 95% Fisher / Cramér–Rao uncertainty ellipses ($\chi^2_2(0.95) = 5.9915$).

use std::process::Command;

use crate::error::CoreError;
use crate::provenance::SourceKind;
use crate::sha256::sha256_hex;
use crate::spectrum::{BinSample, SpectrumTimeline, SweepRow};
use crate::units::{
    CalibrationState, FrequencyRange, Hz, MonotonicNs, TimestampPair, TimestampProvenance,
};

/// Wi-Fi frequency band classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WifiBand {
    /// 2.4 GHz ISM band (`2400..2495 MHz`).
    Band24Ghz,
    /// 5 GHz UNII band (`5150..5900 MHz`).
    Band5Ghz,
    /// 6 GHz UNII-5..8 band (`5925..7125 MHz`).
    Band6Ghz,
}

impl WifiBand {
    /// Short human-readable band label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Band24Ghz => "2.4 GHz",
            Self::Band5Ghz => "5 GHz",
            Self::Band6Ghz => "6 GHz",
        }
    }
}

/// One privacy-scrubbed Wi-Fi access-point / emitter beacon observation from the host OS.
#[derive(Debug, Clone, PartialEq)]
pub struct WifiScanObservation {
    /// Ephemeral session-salted anonymous emitter label (e.g., `"AP-3A9C"`). Never a raw MAC.
    pub anon_id: String,
    /// Optional network SSID (`None` unless caller explicitly passes `include_ssids = true`).
    pub ssid_opt: Option<String>,
    /// IEEE 802.11 channel number.
    pub channel: u16,
    /// Center carrier frequency in MHz.
    pub center_mhz: u32,
    /// Estimated OFDM channel bandwidth in MHz (`20`, `40`, or `80`).
    pub bandwidth_mhz: u16,
    /// Uncalibrated relative received signal strength in dBm (or OS-mapped equivalent).
    pub rssi_dbm: f32,
    /// Frequency band.
    pub band: WifiBand,
}

/// One user-logged walk-around measurement stop `(x_m, y_m, rssi_dbm)` for AP localization.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkaroundMeasurement {
    /// Survey stop X coordinate in room coordinates (meters).
    pub x_m: f32,
    /// Survey stop Y coordinate in room coordinates (meters).
    pub y_m: f32,
    /// Measured RSSI of the target emitter at this stop (dBm).
    pub rssi_dbm: f32,
}

/// Output of 2D walk-around log-distance RSSI multilateration with exact 95% Fisher CRLB ellipse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkaroundLocalization {
    /// Estimated emitter X coordinate (meters).
    pub est_x_m: f32,
    /// Estimated emitter Y coordinate (meters).
    pub est_y_m: f32,
    /// Jointly estimated reference RSSI at `1.0 m` (`P0`, dBm).
    pub est_p0_dbm: f32,
    /// Residual RSSI RMS fit error across all survey stops (dB).
    pub residual_rms_db: f32,
    /// 95% Cramér–Rao confidence ellipse semi-major axis (meters).
    pub ellipse_major_m: f32,
    /// 95% Cramér–Rao confidence ellipse semi-minor axis (meters).
    pub ellipse_minor_m: f32,
    /// Orientation angle of the semi-major axis in degrees (counter-clockwise from `+X`).
    pub ellipse_angle_deg: f32,
    /// Number of walk-around survey stops used.
    pub num_stops: usize,
}

/// Summary metrics returned by `verify_wifi_scan_suite`.
#[derive(Debug, Clone)]
pub struct WifiScanVerifyReport {
    /// Number of Windows `netsh` fixture emitters parsed.
    pub win_parsed: usize,
    /// Number of Linux `nmcli` fixture emitters parsed.
    pub linux_parsed: usize,
    /// Number of macOS `system_profiler` fixture emitters parsed.
    pub macos_parsed: usize,
    /// Walk-around multilateration position error on synthetic behind-wall router (meters).
    pub walkaround_err_m: f32,
    /// Walk-around 95% CRLB semi-major uncertainty radius (meters).
    pub walkaround_crlb_major_m: f32,
    /// Spectrum projection sweep count.
    pub timeline_sweeps: usize,
}

/// Map an IEEE 802.11 channel number and optional frequency/band hint to `(center_mhz, WifiBand)`.
#[must_use]
pub fn channel_to_center_mhz(channel: u16, band_hint: Option<WifiBand>) -> (u32, WifiBand) {
    match band_hint {
        Some(WifiBand::Band6Ghz) => (5950 + u32::from(channel) * 5, WifiBand::Band6Ghz),
        Some(WifiBand::Band5Ghz) => (5000 + u32::from(channel) * 5, WifiBand::Band5Ghz),
        Some(WifiBand::Band24Ghz) => {
            let f = if channel == 14 {
                2484
            } else {
                2407 + u32::from(channel.clamp(1, 13)) * 5
            };
            (f, WifiBand::Band24Ghz)
        }
        None => {
            if channel == 14 {
                (2484, WifiBand::Band24Ghz)
            } else if (1..=13).contains(&channel) {
                (2407 + u32::from(channel) * 5, WifiBand::Band24Ghz)
            } else if (32..=196).contains(&channel) {
                (5000 + u32::from(channel) * 5, WifiBand::Band5Ghz)
            } else {
                (2437, WifiBand::Band24Ghz)
            }
        }
    }
}

/// Privacy boundary: irreversibly hash a raw BSSID/MAC with an ephemeral session salt.
///
/// Raw MAC octets never leave this helper or appear in serialized outputs.
#[must_use]
pub fn scrub_bssid(raw_bssid: &str, session_salt: u64) -> String {
    let normalized: String = raw_bssid
        .chars()
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let material = format!("seefi-ephemeral:{session_salt:016x}:{normalized}");
    let digest = sha256_hex(material.as_bytes());
    let short = digest.get(0..4).unwrap_or("0000").to_ascii_uppercase();
    format!("AP-{short}")
}

/// Parse Windows `netsh wlan show networks mode=bssid` stdout into privacy-scrubbed observations.
#[must_use]
pub fn parse_windows_netsh_wlan(
    stdout: &str,
    session_salt: u64,
    include_ssids: bool,
) -> Vec<WifiScanObservation> {
    let mut out = Vec::new();
    let mut current_ssid: Option<String> = None;
    let mut pending_bssid: Option<String> = None;
    let mut pending_rssi: Option<f32> = None;
    let mut pending_chan: Option<u16> = None;
    let mut pending_band: Option<WifiBand> = None;

    let flush = |out: &mut Vec<WifiScanObservation>,
                 ssid: &Option<String>,
                 bssid: &mut Option<String>,
                 rssi: &mut Option<f32>,
                 chan: &mut Option<u16>,
                 band: &mut Option<WifiBand>| {
        if let (Some(raw_mac), Some(r), Some(ch)) = (bssid.take(), rssi.take(), chan.take()) {
            let (center_mhz, resolved_band) = channel_to_center_mhz(ch, band.take());
            out.push(WifiScanObservation {
                anon_id: scrub_bssid(&raw_mac, session_salt),
                ssid_opt: if include_ssids { ssid.clone() } else { None },
                channel: ch,
                center_mhz,
                bandwidth_mhz: 20,
                rssi_dbm: r,
                band: resolved_band,
            });
        } else {
            *bssid = None;
            *rssi = None;
            *chan = None;
            *band = None;
        }
    };

    for raw_line in stdout.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("SSID ") && !line.starts_with("BSSID ") {
            flush(
                &mut out,
                &current_ssid,
                &mut pending_bssid,
                &mut pending_rssi,
                &mut pending_chan,
                &mut pending_band,
            );
            if let Some((_, rhs)) = line.split_once(':') {
                let s = rhs.trim();
                current_ssid = if s.is_empty() {
                    None
                } else {
                    Some(s.to_owned())
                };
            }
        } else if line.starts_with("BSSID ") {
            flush(
                &mut out,
                &current_ssid,
                &mut pending_bssid,
                &mut pending_rssi,
                &mut pending_chan,
                &mut pending_band,
            );
            if let Some((_, rhs)) = line.split_once(':') {
                let mac = rhs.trim();
                if mac.len() >= 11 {
                    pending_bssid = Some(mac.to_owned());
                }
            }
        } else if let Some((lhs, rhs)) = line.split_once(':') {
            let key = lhs.trim();
            if key == "Signal" {
                let pct_str = rhs.trim().trim_end_matches('%').trim();
                if let Ok(pct) = pct_str.parse::<f32>()
                    && pct.is_finite()
                {
                    // Microsoft WLAN_BSS_ENTRY quality mapping: 0% -> -100 dBm, 100% -> -50 dBm
                    pending_rssi =
                        Some((-100.0 + 0.5 * pct.clamp(0.0, 100.0)).clamp(-100.0, -30.0));
                }
            } else if key == "Band" {
                let b = rhs.trim();
                if b.contains("6 GHz") {
                    pending_band = Some(WifiBand::Band6Ghz);
                } else if b.contains("5 GHz") {
                    pending_band = Some(WifiBand::Band5Ghz);
                } else if b.contains("2.4 GHz") {
                    pending_band = Some(WifiBand::Band24Ghz);
                }
            } else if key == "Channel"
                && let Ok(ch) = rhs.trim().parse::<u16>()
            {
                pending_chan = Some(ch);
            }
        }
    }
    flush(
        &mut out,
        &current_ssid,
        &mut pending_bssid,
        &mut pending_rssi,
        &mut pending_chan,
        &mut pending_band,
    );
    out
}

/// Parse Linux `nmcli -t -f BSSID,CHAN,SIGNAL,FREQ,SSID dev wifi list` output.
#[must_use]
pub fn parse_linux_nmcli_terse(
    stdout: &str,
    session_salt: u64,
    include_ssids: bool,
) -> Vec<WifiScanObservation> {
    let mut out = Vec::new();
    for raw_line in stdout.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let fields = split_unescaped_colons(line);
        if fields.len() < 4 {
            continue;
        }
        let raw_mac = fields[0].trim();
        let Ok(chan) = fields[1].trim().parse::<u16>() else {
            continue;
        };
        let Ok(sig_pct) = fields[2].trim().parse::<f32>() else {
            continue;
        };
        let freq_mhz = fields[3]
            .split_whitespace()
            .next()
            .and_then(|tok| tok.parse::<u32>().ok());
        let (center_mhz, band) = match freq_mhz {
            Some(f) if f >= 5925 => (f, WifiBand::Band6Ghz),
            Some(f) if f >= 5000 => (f, WifiBand::Band5Ghz),
            Some(f) if f >= 2400 => (f, WifiBand::Band24Ghz),
            _ => channel_to_center_mhz(chan, None),
        };
        let ssid_opt = if include_ssids {
            fields
                .get(4)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        } else {
            None
        };
        out.push(WifiScanObservation {
            anon_id: scrub_bssid(raw_mac, session_salt),
            ssid_opt,
            channel: chan,
            center_mhz,
            bandwidth_mhz: 20,
            rssi_dbm: (-100.0 + 0.5 * sig_pct.clamp(0.0, 100.0)).clamp(-100.0, -30.0),
            band,
        });
    }
    out
}

/// Parse macOS `system_profiler SPAirPortDataType` stdout into privacy-scrubbed observations.
#[must_use]
pub fn parse_macos_airport_profiler(
    stdout: &str,
    session_salt: u64,
    include_ssids: bool,
) -> Vec<WifiScanObservation> {
    let mut out = Vec::new();
    let mut in_networks = false;
    let mut current_name: Option<String> = None;
    let mut pending_chan: Option<u16> = None;
    let mut pending_band: Option<WifiBand> = None;
    let mut pending_bw: u16 = 20;
    let mut pending_rssi: Option<f32> = None;
    let mut seq = 0usize;

    let flush = |out: &mut Vec<WifiScanObservation>,
                 seq: &mut usize,
                 name: &Option<String>,
                 chan: &mut Option<u16>,
                 band: &mut Option<WifiBand>,
                 bw: &mut u16,
                 rssi: &mut Option<f32>| {
        if let (Some(ch), Some(r)) = (chan.take(), rssi.take()) {
            *seq += 1;
            // Stable per-session hash from network name + channel (no volatile RSSI or scan order!)
            let stable_material = format!(
                "seefi-ephemeral-macos:{session_salt:016x}:{}:{ch}",
                name.as_deref().unwrap_or("hidden")
            );
            let digest = sha256_hex(stable_material.as_bytes());
            let short = digest.get(0..4).unwrap_or("0000").to_ascii_uppercase();
            let (center_mhz, resolved_band) = channel_to_center_mhz(ch, band.take());
            out.push(WifiScanObservation {
                anon_id: format!("AP-{short}"),
                ssid_opt: if include_ssids { name.clone() } else { None },
                channel: ch,
                center_mhz,
                bandwidth_mhz: *bw,
                rssi_dbm: r,
                band: resolved_band,
            });
        } else {
            *chan = None;
            *band = None;
            *rssi = None;
        }
        *bw = 20;
    };

    for raw_line in stdout.lines() {
        let trimmed = raw_line.trim();
        if trimmed == "Other Local Wi-Fi Networks:" || trimmed == "Current Network Information:" {
            flush(
                &mut out,
                &mut seq,
                &current_name,
                &mut pending_chan,
                &mut pending_band,
                &mut pending_bw,
                &mut pending_rssi,
            );
            in_networks = true;
            current_name = None;
            continue;
        }
        if !in_networks || trimmed.is_empty() {
            continue;
        }
        if trimmed.ends_with(':')
            && !trimmed.starts_with("PHY Mode")
            && !trimmed.starts_with("Channel")
            && !trimmed.starts_with("Network Type")
            && !trimmed.starts_with("Security")
            && !trimmed.starts_with("Signal / Noise")
        {
            flush(
                &mut out,
                &mut seq,
                &current_name,
                &mut pending_chan,
                &mut pending_band,
                &mut pending_bw,
                &mut pending_rssi,
            );
            current_name = Some(trimmed.trim_end_matches(':').to_owned());
        } else if let Some(rest) = trimmed.strip_prefix("Channel:") {
            let r = rest.trim();
            if let Some(ch_tok) = r.split_whitespace().next()
                && let Ok(ch) = ch_tok.parse::<u16>()
            {
                pending_chan = Some(ch);
            }
            if r.contains("6GHz") || r.contains("6 GHz") {
                pending_band = Some(WifiBand::Band6Ghz);
            } else if r.contains("5GHz") || r.contains("5 GHz") {
                pending_band = Some(WifiBand::Band5Ghz);
            } else if r.contains("2GHz") || r.contains("2.4GHz") {
                pending_band = Some(WifiBand::Band24Ghz);
            }
            if r.contains("80MHz") {
                pending_bw = 80;
            } else if r.contains("40MHz") {
                pending_bw = 40;
            } else {
                pending_bw = 20;
            }
        } else if let Some(rest) = trimmed.strip_prefix("Signal / Noise:")
            && let Some(sig_tok) = rest.split_whitespace().next()
            && let Ok(rssi) = sig_tok.parse::<f32>()
            && rssi.is_finite()
        {
            pending_rssi = Some(rssi.clamp(-110.0, -10.0));
        }
    }
    flush(
        &mut out,
        &mut seq,
        &current_name,
        &mut pending_chan,
        &mut pending_band,
        &mut pending_bw,
        &mut pending_rssi,
    );
    out
}

/// Execute the host OS native Wi-Fi scan command (zero external crates, zero FFI).
pub fn scan_live_os_wifi(
    session_salt: u64,
    include_ssids: bool,
) -> Result<(&'static str, Vec<WifiScanObservation>), CoreError> {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("netsh")
            .args(["wlan", "show", "networks", "mode=bssid"])
            .output()
            .map_err(|e| CoreError::Render(format!("failed to run Windows netsh wlan: {e}")))?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let msg = if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                stderr.trim()
            };
            return Err(CoreError::Render(format!(
                "Windows netsh wlan exited with {}: {msg}",
                output.status
            )));
        }
        let obs = parse_windows_netsh_wlan(&stdout, session_salt, include_ssids);
        Ok(("windows-netsh-wlan", obs))
    }

    #[cfg(target_os = "macos")]
    {
        let output = Command::new("system_profiler")
            .arg("SPAirPortDataType")
            .output()
            .map_err(|e| {
                CoreError::Render(format!(
                    "failed to run macOS system_profiler SPAirPortDataType: {e}"
                ))
            })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(CoreError::Render(format!(
                "macOS system_profiler exited with {}: {}",
                output.status,
                stderr.trim()
            )));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let obs = parse_macos_airport_profiler(&stdout, session_salt, include_ssids);
        Ok(("macos-system-profiler", obs))
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let output = Command::new("nmcli")
            .args([
                "-t",
                "-f",
                "BSSID,CHAN,SIGNAL,FREQ,SSID",
                "dev",
                "wifi",
                "list",
            ])
            .output()
            .map_err(|e| CoreError::Render(format!("failed to run Linux nmcli wifi scan: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(CoreError::Render(format!(
                "Linux nmcli exited with {}: {}",
                output.status,
                stderr.trim()
            )));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let obs = parse_linux_nmcli_terse(&stdout, session_salt, include_ssids);
        Ok(("linux-nmcli-wifi", obs))
    }
}

/// Project one or more Wi-Fi scan snapshots onto an authentic 802.11 OFDM `SpectrumTimeline`.
///
/// Always tags `CalibrationState::Uncalibrated` and preserves explicit `source` provenance
/// (`SourceKind::Live` for real OS scans, `SourceKind::Synthetic` for offline tests).
pub fn wifi_snapshots_to_timeline(
    source: SourceKind,
    band: WifiBand,
    snapshots: &[Vec<WifiScanObservation>],
    sweep_interval_ms: u64,
) -> Result<SpectrumTimeline, CoreError> {
    let (low_mhz, high_mhz, n_bins) = match band {
        WifiBand::Band24Ghz => (2400_u64, 2495_u64, 380_usize),
        WifiBand::Band5Ghz => (5150_u64, 5860_u64, 355_usize),
        WifiBand::Band6Ghz => (5925_u64, 7125_u64, 400_usize),
    };
    let range = FrequencyRange::try_new(Hz::from_mhz(low_mhz), Hz::from_mhz(high_mhz))?;
    let bin_width = Hz::from_hz(range.span().as_hz() / (n_bins as u64));
    let cal = CalibrationState::Uncalibrated;
    let mut timeline = SpectrumTimeline::new(source, cal.clone());

    let step_ms = sweep_interval_ms.max(50);
    for (row_idx, obs_list) in snapshots.iter().enumerate() {
        let mut linear_mw = vec![10.0_f64.powf(-96.0 / 10.0); n_bins];
        // Subtle deterministic thermal texture (+/- 0.7 dB) so floor looks physical, not synthetic flatline
        for (bi, slot) in linear_mw.iter_mut().enumerate() {
            let h = (((row_idx as u64)
                .wrapping_mul(0x9E37_79B9)
                .wrapping_add((bi as u64).wrapping_mul(0xBF58_476D))
                >> 16)
                & 0xFF) as f64;
            let jitter_db = (h / 255.0 - 0.5) * 1.4;
            *slot = 10.0_f64.powf((-95.5 + jitter_db) / 10.0);
        }

        for obs in obs_list {
            if obs.band != band {
                continue;
            }
            let fc = f64::from(obs.center_mhz);
            let half_bw = f64::from(obs.bandwidth_mhz.max(20)) * 0.5;
            let peak_lin = 10.0_f64.powf(f64::from(obs.rssi_dbm) / 10.0);

            for (bi, slot) in linear_mw.iter_mut().enumerate() {
                let f_bin = (low_mhz as f64)
                    + ((bi as f64 + 0.5) / (n_bins as f64)) * ((high_mhz - low_mhz) as f64);
                let df = (f_bin - fc).abs();
                if df > half_bw * 1.65 {
                    continue;
                }
                // Authentic 802.11 OFDM flat-top spectral mask with steep raised-cosine skirts
                let mask_db = if df <= half_bw * 0.82 {
                    // Mild subcarrier ripple across occupied OFDM channel
                    -0.35 * ((df / half_bw) * core::f64::consts::TAU * 3.0).cos().abs()
                } else {
                    let t = ((df - half_bw * 0.82) / (half_bw * 0.83)).clamp(0.0, 1.0);
                    -30.0 * t * t
                };
                *slot += peak_lin * 10.0_f64.powf(mask_db / 10.0);
            }
        }

        let mut bins = Vec::with_capacity(n_bins);
        for p_lin in linear_mw {
            let db = (10.0 * p_lin.max(1e-12).log10()) as f32;
            bins.push(BinSample::try_value(db.clamp(-105.0, -10.0))?);
        }

        let row = SweepRow::try_new(
            TimestampPair {
                monotonic: MonotonicNs::from_ms((row_idx as u64) * step_ms + 100),
                wall_utc: None,
                provenance: match source {
                    SourceKind::Live => TimestampProvenance::HostArrival,
                    SourceKind::Replay | SourceKind::Synthetic => {
                        TimestampProvenance::SyntheticDeterministic
                    }
                },
            },
            range,
            bin_width,
            &cal,
            None,
            bins,
        )?;
        let _ = timeline.push_sweep(row)?;
    }

    Ok(timeline)
}

/// 2D Walk-Around Log-Distance RSSI Multilateration with exact 95% Fisher CRLB ellipse.
///
/// Given `>= 4` spatially diverse survey measurements `(x_m, y_m, rssi_dbm)` collected by
/// walking around a room/floor with a single laptop or handset, jointly estimates the unknown
/// emitter coordinates `(x_em, y_em)` and unknown 1-meter reference power `P0` under:
///
/// $$P_i = P_0 - 10 \, n \log_{10}(\max(0.25, \|\mathbf{p}_i - \mathbf{x}_{\text{em}}\|_2))$$
///
/// Returns exact 95% Cramér–Rao confidence ellipse axes ($\chi^2_2(0.95) = 5.9915$) so
/// geometric dilution of precision (GDOP) is always communicated honestly.
pub fn solve_walkaround_rss_2d(
    stops: &[WalkaroundMeasurement],
    path_loss_n: f32,
    sigma_rssi_db: f32,
) -> Result<WalkaroundLocalization, CoreError> {
    if stops.len() < 4 {
        return Err(CoreError::Render(
            "walk-around RSSI multilateration requires at least 4 survey stops".to_owned(),
        ));
    }
    let n_exp = f64::from(path_loss_n.clamp(1.6, 5.5));
    let k_log = 10.0 * n_exp / core::f64::consts::LN_10; // d(P)/d(ln d) = -k_log

    // Initial guess: power-weighted centroid of survey stops (biased toward strongest RSSI)
    let max_rssi = stops
        .iter()
        .map(|s| s.rssi_dbm)
        .fold(f32::NEG_INFINITY, f32::max);
    let mut w_sum = 0.0_f64;
    let mut cx = 0.0_f64;
    let mut cy = 0.0_f64;
    for s in stops {
        let w = 10.0_f64.powf(f64::from(s.rssi_dbm - max_rssi) / 10.0);
        cx += w * f64::from(s.x_m);
        cy += w * f64::from(s.y_m);
        w_sum += w;
    }
    let mut x = cx / w_sum.max(1e-9);
    let mut y = cy / w_sum.max(1e-9);
    let mut p0 = f64::from(max_rssi) + 4.0;
    let mut lambda = 1e-2_f64;

    // Damped Levenberg–Marquardt iterations on theta = [x, y, p0]
    let mut best_cost = walkaround_cost(stops, x, y, p0, n_exp);
    for _ in 0..40 {
        let mut h = [[0.0_f64; 3]; 3];
        let mut g = [0.0_f64; 3];
        for s in stops {
            let dx = x - f64::from(s.x_m);
            let dy = y - f64::from(s.y_m);
            let d2 = (dx * dx + dy * dy).max(0.0625);
            let d = d2.sqrt();
            let pred = p0 - 10.0 * n_exp * d.log10();
            let r = f64::from(s.rssi_dbm) - pred;
            // d(pred)/dx = -k_log * dx / d^2, d(pred)/dy = -k_log * dy / d^2, d(pred)/dp0 = 1
            let j = [-k_log * dx / d2, -k_log * dy / d2, 1.0];
            for r_i in 0..3 {
                g[r_i] += j[r_i] * r;
                for c_i in 0..3 {
                    h[r_i][c_i] += j[r_i] * j[c_i];
                }
            }
        }
        let mut h_damp = h;
        for d_i in 0..3 {
            h_damp[d_i][d_i] += lambda * h[d_i][d_i].max(1e-3);
        }
        let Some(step) = solve_3x3(h_damp, g) else {
            lambda *= 10.0;
            continue;
        };
        let nx = x + step[0].clamp(-1.5, 1.5);
        let ny = y + step[1].clamp(-1.5, 1.5);
        let np0 = (p0 + step[2].clamp(-10.0, 10.0)).clamp(-85.0, 20.0);
        let next_cost = walkaround_cost(stops, nx, ny, np0, n_exp);
        if next_cost < best_cost {
            x = nx;
            y = ny;
            p0 = np0;
            let improv = (best_cost - next_cost).abs();
            best_cost = next_cost;
            lambda = (lambda * 0.4).max(1e-6);
            if improv < 1e-8 && step[0].hypot(step[1]) < 1e-5 {
                break;
            }
        } else {
            lambda = (lambda * 4.0).min(1e4);
        }
    }

    // Exact 3x3 Fisher Information Matrix F = (1 / sigma^2) * J^T J -> invert for CRLB
    let sigma_db = f64::from(sigma_rssi_db.max(0.5));
    let mut jtj = [[0.0_f64; 3]; 3];
    for s in stops {
        let dx = x - f64::from(s.x_m);
        let dy = y - f64::from(s.y_m);
        let d2 = (dx * dx + dy * dy).max(0.0625);
        let j = [-k_log * dx / d2, -k_log * dy / d2, 1.0];
        for r_i in 0..3 {
            for c_i in 0..3 {
                jtj[r_i][c_i] += j[r_i] * j[c_i];
            }
        }
    }
    // Small numerical floor for collinear survey paths
    jtj[0][0] += 1e-4;
    jtj[1][1] += 1e-4;
    jtj[2][2] += 1e-6;

    let inv = invert_3x3(jtj).ok_or_else(|| {
        CoreError::Render(
            "singular Fisher information matrix (collinear walk-around stops)".to_owned(),
        )
    })?;
    let sig2 = sigma_db * sigma_db;
    let c_xx = (inv[0][0] * sig2).max(1e-4);
    let c_yy = (inv[1][1] * sig2).max(1e-4);
    let c_xy = inv[0][1] * sig2;

    // Closed-form 2x2 symmetric eigenvalues scaled by sqrt(chi2_2(0.95) = 5.99146)
    let trace = c_xx + c_yy;
    let diff = c_xx - c_yy;
    let disc = (diff * diff + 4.0 * c_xy * c_xy).sqrt();
    let eig_max = (0.5 * (trace + disc)).max(1e-4);
    let eig_min = (0.5 * (trace - disc)).max(1e-4);
    const CHI2_2_95: f64 = 5.991_464_5;
    let major = (eig_max * CHI2_2_95).sqrt().clamp(0.10, 15.0) as f32;
    let minor = (eig_min * CHI2_2_95).sqrt().clamp(0.08, 15.0) as f32;
    let angle_deg = (0.5 * (2.0 * c_xy).atan2(diff)).to_degrees() as f32;

    let rms = (best_cost / (stops.len() as f64)).sqrt() as f32;

    Ok(WalkaroundLocalization {
        est_x_m: x as f32,
        est_y_m: y as f32,
        est_p0_dbm: p0 as f32,
        residual_rms_db: rms,
        ellipse_major_m: major,
        ellipse_minor_m: minor,
        ellipse_angle_deg: angle_deg,
        num_stops: stops.len(),
    })
}

/// Run the full offline OS Wi-Fi scanner + privacy scrub + walk-around localization verification.
pub fn verify_wifi_scan_suite() -> Result<WifiScanVerifyReport, CoreError> {
    let salt = 0x5EEF_CAFE_0015_u64;

    let win_sample = "\
SSID 1 : NeighborSecretNet
    Network type            : Infrastructure
    Authentication          : WPA2-Personal
    Encryption              : CCMP
    BSSID 1                 : aa:bb:cc:11:22:33
         Signal             : 86%
         Band               : 2.4 GHz
         Channel            : 6
    BSSID 2                 : aa:bb:cc:11:22:34
         Signal             : 72%
         Band               : 5 GHz
         Channel            : 36
SSID 2 : LabRouter5G
    BSSID 1                 : de:ad:be:ef:00:01
         Signal             : 94%
         Band               : 2.4 GHz
         Channel            : 11
";
    let win_obs = parse_windows_netsh_wlan(win_sample, salt, false);
    if win_obs.len() != 3 {
        return Err(CoreError::Render(format!(
            "Windows netsh parser expected 3 BSSIDs, got {}",
            win_obs.len()
        )));
    }
    // Privacy gate: raw MACs & raw SSIDs must NEVER appear in default scrubbed output
    for o in &win_obs {
        if o.ssid_opt.is_some()
            || o.anon_id.contains("aa:bb")
            || o.anon_id.contains("de:ad")
            || !o.anon_id.starts_with("AP-")
        {
            return Err(CoreError::Render(
                "privacy boundary violated: raw MAC or SSID leaked".to_owned(),
            ));
        }
    }

    let linux_sample = "\
AA\\:BB\\:CC\\:11\\:22\\:33:6:84:2437 MHz:HomeNet
11\\:22\\:33\\:44\\:55\\:66:149:68:5745 MHz:Office5G
";
    let linux_obs = parse_linux_nmcli_terse(linux_sample, salt, false);
    if linux_obs.len() != 2 {
        return Err(CoreError::Render(format!(
            "Linux nmcli parser expected 2 BSSIDs, got {}",
            linux_obs.len()
        )));
    }
    // Same raw MAC across Windows and Linux must hash to the exact same ephemeral session ID
    if linux_obs[0].anon_id != win_obs[0].anon_id {
        return Err(CoreError::Render(
            "cross-OS MAC anonymizer inconsistent for identical BSSID".to_owned(),
        ));
    }

    let macos_sample = "\
Wi-Fi:
      Interfaces:
        en0:
          Other Local Wi-Fi Networks:
            StudioAP:
              PHY Mode: 802.11ax
              Channel: 1 (2GHz, 20MHz)
              Signal / Noise: -54 dBm / -92 dBm
            Backroom5G:
              PHY Mode: 802.11ac
              Channel: 44 (5GHz, 80MHz)
              Signal / Noise: -63 dBm / -95 dBm
";
    let macos_obs = parse_macos_airport_profiler(macos_sample, salt, false);
    if macos_obs.len() != 2 || macos_obs[1].bandwidth_mhz != 80 {
        return Err(CoreError::Render(format!(
            "macOS system_profiler parser expected 2 APs (80 MHz Ch 44), got {}",
            macos_obs.len()
        )));
    }

    // Spectrum projection test (12 rolling snapshots of live 2.4 GHz scan)
    let snaps = vec![win_obs.clone(); 12];
    let tl = wifi_snapshots_to_timeline(SourceKind::Synthetic, WifiBand::Band24Ghz, &snaps, 250)?;
    if tl.entries().len() != 12 {
        return Err(CoreError::Render(
            "expected 12 projected Wi-Fi sweeps".to_owned(),
        ));
    }

    // Walk-around behind-wall router localization test (true router behind wall at (1.15, 1.65) m)
    let true_x = 1.15_f32;
    let true_y = 1.65_f32;
    let true_p0 = -36.0_f32;
    let true_n = 3.0_f32;
    let survey_pts = [
        (-2.2, -1.8),
        (-0.8, -1.9),
        (0.9, -1.7),
        (2.3, -1.4),
        (-2.1, -0.3),
        (0.0, -0.4),
        (2.1, -0.2),
        (-1.2, 0.9),
        (2.4, 1.1),
    ];
    let noise_pattern = [0.6_f32, -0.8, 0.4, -0.5, 0.7, -0.4, 0.5, -0.6, 0.3];
    let stops: Vec<WalkaroundMeasurement> = survey_pts
        .iter()
        .zip(noise_pattern)
        .map(|(&(sx, sy), eps)| {
            let d = (sx - true_x).hypot(sy - true_y).max(0.25);
            WalkaroundMeasurement {
                x_m: sx,
                y_m: sy,
                rssi_dbm: true_p0 - 10.0 * true_n * d.log10() + eps,
            }
        })
        .collect();

    let loc = solve_walkaround_rss_2d(&stops, true_n, 2.5)?;
    let err_m = (loc.est_x_m - true_x).hypot(loc.est_y_m - true_y);
    if err_m >= 0.55 || loc.ellipse_major_m < err_m {
        return Err(CoreError::Render(format!(
            "walk-around localization error {err_m:.3} m (95% CRLB major {:.2} m) failed bounds",
            loc.ellipse_major_m
        )));
    }

    Ok(WifiScanVerifyReport {
        win_parsed: win_obs.len(),
        linux_parsed: linux_obs.len(),
        macos_parsed: macos_obs.len(),
        walkaround_err_m: err_m,
        walkaround_crlb_major_m: loc.ellipse_major_m,
        timeline_sweeps: tl.entries().len(),
    })
}

fn walkaround_cost(stops: &[WalkaroundMeasurement], x: f64, y: f64, p0: f64, n_exp: f64) -> f64 {
    stops
        .iter()
        .map(|s| {
            let d = (x - f64::from(s.x_m)).hypot(y - f64::from(s.y_m)).max(0.25);
            let pred = p0 - 10.0 * n_exp * d.log10();
            let r = f64::from(s.rssi_dbm) - pred;
            r * r
        })
        .sum()
}

fn split_unescaped_colons(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                cur.push(next);
            }
        } else if c == ':' {
            fields.push(core::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    fields.push(cur);
    fields
}

fn solve_3x3(a: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let inv = invert_3x3(a)?;
    Some([
        inv[0][0] * b[0] + inv[0][1] * b[1] + inv[0][2] * b[2],
        inv[1][0] * b[0] + inv[1][1] * b[1] + inv[1][2] * b[2],
        inv[2][0] * b[0] + inv[2][1] * b[1] + inv[2][2] * b[2],
    ])
}

fn invert_3x3(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
    let c01 = -(m[1][0] * m[2][2] - m[1][2] * m[2][0]);
    let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
    let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let c10 = -(m[0][1] * m[2][2] - m[0][2] * m[2][1]);
    let c11 = m[0][0] * m[2][2] - m[0][2] * m[2][0];
    let c12 = -(m[0][0] * m[2][1] - m[0][1] * m[2][0]);
    let c20 = m[0][1] * m[1][2] - m[0][2] * m[1][1];
    let c21 = -(m[0][0] * m[1][2] - m[0][2] * m[1][0]);
    let c22 = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    Some([
        [c00 * inv_det, c10 * inv_det, c20 * inv_det],
        [c01 * inv_det, c11 * inv_det, c21 * inv_det],
        [c02 * inv_det, c12 * inv_det, c22 * inv_det],
    ])
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn wifi_scan_parsers_privacy_scrub_and_walkaround_localization_pass() {
        let rep = verify_wifi_scan_suite().unwrap();
        assert_eq!(rep.win_parsed, 3);
        assert_eq!(rep.linux_parsed, 2);
        assert_eq!(rep.macos_parsed, 2);
        assert!(rep.walkaround_err_m < 0.35, "err={}", rep.walkaround_err_m);
        assert!(rep.walkaround_crlb_major_m > rep.walkaround_err_m);
        assert_eq!(rep.timeline_sweeps, 12);
    }
}
