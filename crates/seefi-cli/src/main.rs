//! `seefi`: zero-dependency local-first CLI for SeeFi / RoomWave.

#![forbid(unsafe_code)]

mod repo_check;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use seefi_core::CORE_SCHEMA_VERSION;
use seefi_core::csi::{AbstainReason, MotionVerdict};
use seefi_core::provenance::{DetectorMode, SourceKind};
use seefi_core::spectrum::{
    AcquisitionGap, AppendOutcome, BinSample, GapReason, SpectrumTimeline, SweepRow,
};
use seefi_core::units::{
    CalibrationState, FrequencyRange, Hz, MonotonicNs, TimestampPair, TimestampProvenance,
};

fn print_help() {
    println!(
        "seefi {} (RoomWave Phase 0 — zero-dependency Rust core)",
        env!("CARGO_PKG_VERSION")
    );
    println!();
    println!("USAGE:");
    println!("  seefi <COMMAND>");
    println!();
    println!("COMMANDS:");
    println!("  status      Print current build provenance and qualification status");
    println!("  self-check  Run built-in epistemic invariant checks (units, gaps, provenance)");
    println!(
        "  repo-check  Verify doc links, math fences, capture guard, CI safety, and 0 external crates"
    );
    println!("  --help      Show this help message");
    println!("  --version   Show version and schema information");
}

fn print_status() {
    println!("SeeFi / RoomWave CLI");
    println!("  version:            {}", env!("CARGO_PKG_VERSION"));
    println!("  schema:             {CORE_SCHEMA_VERSION}");
    println!("  external_crates:    0 (seefi-core + seefi-cli)");
    println!("  sdr_capture:        not implemented (Phase 0 scaffold only)");
    println!("  hardware_qualified: false");
    println!("  csi_sensing:        not implemented (Track 2 deferred per roadmap ADR-4)");
}

fn run_self_check() -> Result<(), String> {
    let range = FrequencyRange::try_new(Hz::from_mhz(2_400), Hz::from_mhz(2_420))
        .map_err(|e| format!("range validation failed: {e}"))?;
    let cal = CalibrationState::Uncalibrated;
    let mut timeline = SpectrumTimeline::new(SourceKind::Synthetic, cal.clone());

    let bins = vec![
        BinSample::try_value(-85.0).map_err(|e| e.to_string())?,
        BinSample::try_value(-40.0).map_err(|e| e.to_string())?,
        BinSample::Missing,
        BinSample::try_value(-84.5).map_err(|e| e.to_string())?,
    ];
    let row = SweepRow::try_new(
        TimestampPair {
            monotonic: MonotonicNs::from_ms(100),
            wall_utc: None,
            provenance: TimestampProvenance::SyntheticDeterministic,
        },
        range,
        Hz::from_mhz(5),
        &cal,
        None,
        bins.clone(),
    )
    .map_err(|e| format!("sweep construction failed: {e}"))?;

    if timeline
        .push_sweep(row)
        .map_err(|e| format!("timeline append failed: {e}"))?
        != AppendOutcome::Appended
    {
        return Err("expected initial sweep to append cleanly".to_owned());
    }

    let gap = AcquisitionGap::try_new(
        MonotonicNs::from_ms(100),
        MonotonicNs::from_ms(250),
        GapReason::IntentionalFixture,
    )
    .map_err(|e| format!("gap construction failed: {e}"))?;
    timeline.push_gap(gap);

    let peak = DetectorMode::PositivePeak.reduce(&bins);
    if peak != BinSample::Value(-40.0) {
        return Err("positive-peak reduction invariant failed".to_owned());
    }

    let verdict = MotionVerdict::Abstain(AbstainReason::InsufficientPacketRate);
    if !verdict.is_unavailable() {
        return Err("tri-state abstention invariant failed".to_owned());
    }

    println!(
        "PASS: epistemic invariants verified (source={}, unit={}, entries={}, gap={}ms, verdict={})",
        timeline.source().badge(),
        timeline.calibration().power_unit().display_label(),
        timeline.entries().len(),
        gap.duration_ns() / 1_000_000,
        verdict.display_label(),
    );
    Ok(())
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        None | Some("--help" | "-h" | "help") => {
            print_help();
            ExitCode::SUCCESS
        }
        Some("--version" | "-V" | "version") => {
            println!(
                "seefi {} (schema {})",
                env!("CARGO_PKG_VERSION"),
                CORE_SCHEMA_VERSION
            );
            ExitCode::SUCCESS
        }
        Some("status") => {
            print_status();
            ExitCode::SUCCESS
        }
        Some("self-check") => match run_self_check() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("FAIL: {err}");
                ExitCode::FAILURE
            }
        },
        Some("repo-check") => {
            let root = args
                .next()
                .map(PathBuf::from)
                .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            match repo_check::run_repo_check(&root) {
                Ok(msg) => {
                    println!("{msg}");
                    ExitCode::SUCCESS
                }
                Err(errs) => {
                    eprintln!("FAIL: repo-check found {} issue(s):", errs.len());
                    for err in errs {
                        eprintln!("  - {err}");
                    }
                    ExitCode::FAILURE
                }
            }
        }
        Some(other) => {
            eprintln!("error: unknown command '{other}' (run `seefi --help`)");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::run_self_check;

    #[test]
    fn cli_self_check_succeeds() {
        assert!(run_self_check().is_ok());
    }
}
