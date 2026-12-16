//! End-to-end integration tests exercising the compiled `seefi` binary across all subcommands.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::env;
use std::fs;
use std::process::Command;

fn seefi_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_seefi"))
}

#[test]
fn cli_help_version_status_doctor_and_self_check() {
    for flag in ["--help", "--version", "status", "doctor", "self-check"] {
        let out = seefi_cmd().arg(flag).output().unwrap();
        assert!(
            out.status.success(),
            "`seefi {flag}` failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn cli_unknown_command_returns_exit_code_2() {
    let out = seefi_cmd().arg("nonexistent-subcommand").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn cli_end_to_end_fixture_summarize_preview_render_and_import() {
    let tmp = env::temp_dir().join(format!("seefi-int-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    // 1. generate-fixture canonical
    let gen_out = seefi_cmd()
        .args(["generate-fixture", "canonical", "--out-dir"])
        .arg(&tmp)
        .output()
        .unwrap();
    assert!(gen_out.status.success());
    let meta = tmp.join("seefi_canonical_v1.seefi-meta.json");
    assert!(meta.is_file());

    // 2. summarize
    let sum = seefi_cmd().arg("summarize").arg(&meta).output().unwrap();
    assert!(sum.status.success());
    let sum_text = String::from_utf8_lossy(&sum.stdout);
    assert!(sum_text.contains("SYNTHETIC"));
    assert!(sum_text.contains("dBFS (uncal)"));
    assert!(sum_text.contains("FIXTURE GAP"));

    // 3. preview
    let prev = seefi_cmd().arg("preview").arg(&meta).output().unwrap();
    assert!(prev.status.success());
    assert!(String::from_utf8_lossy(&prev.stdout).contains("GAP"));

    // 4. render PNG + SVG
    let png_out = tmp.join("test-render.png");
    let svg_out = tmp.join("test-render.svg");
    let ren_png = seefi_cmd()
        .arg("render")
        .arg(&meta)
        .args(["--out"])
        .arg(&png_out)
        .args([
            "--width",
            "800",
            "--height",
            "600",
            "--freeze-ms",
            "12000",
            "--mono",
        ])
        .output()
        .unwrap();
    assert!(ren_png.status.success());
    let png_bytes = fs::read(&png_out).unwrap();
    assert_eq!(&png_bytes[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

    let ren_svg = seefi_cmd()
        .arg("render")
        .arg(&meta)
        .args(["--out"])
        .arg(&svg_out)
        .output()
        .unwrap();
    assert!(ren_svg.status.success());
    assert!(fs::read_to_string(&svg_out).unwrap().starts_with("<svg "));

    // 5. import-hackrf CSV
    let csv_in = tmp.join("sample_hackrf.csv");
    fs::write(
        &csv_in,
        "2026-12-15, 10:00:00.000000, 2400000000, 2405000000, 1000000.00, 20, -85.0, -84.0, -40.0, -82.0, -81.0\n",
    )
    .unwrap();
    let imp = seefi_cmd()
        .arg("import-hackrf")
        .arg(&csv_in)
        .arg("--out-dir")
        .arg(&tmp)
        .args(["--stem", "hrf"])
        .output()
        .unwrap();
    assert!(imp.status.success());
    assert!(tmp.join("hrf.seefi-meta.json").is_file());

    // 6. All built-in verification gates (Track 1, Live SDR, Track 2 CSI, 3D RTI, FTM/MUSIC/TDOA, Holography, Passive Radar, Tracker & Live Streams)
    for gate in [
        "verify",
        "verify-live-adapter",
        "csi-verify",
        "verify-csi-stream",
        "rti-verify",
        "localize-verify",
        "holo-verify",
        "radar-verify",
        "track-verify",
        "verify-rti-stream",
        "verify-wifi-scan",
    ] {
        let out = seefi_cmd().arg(gate).output().unwrap();
        assert!(
            out.status.success(),
            "`seefi {gate}` failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    // 7. 3D headless render CLI subcommands (all 6 3D modes)
    for mode in [
        "terrain",
        "rti",
        "emitters",
        "fresnel",
        "holography",
        "radar",
    ] {
        let out_3d = tmp.join(format!("test-{mode}.png"));
        let res = seefi_cmd()
            .args(["render-3d", mode, "--out"])
            .arg(&out_3d)
            .args(["--width", "640", "--height", "400"])
            .output()
            .unwrap();
        assert!(
            res.status.success(),
            "`seefi render-3d {mode}` failed: {}",
            String::from_utf8_lossy(&res.stderr)
        );
        let bytes = fs::read(&out_3d).unwrap();
        assert_eq!(&bytes[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }

    // 8. Walk-around RSSI CSV localizer with Gudmundson correlated-shadowing floorplan PNG
    let walk_csv = tmp.join("walk.csv");
    fs::write(
        &walk_csv,
        "x_m,y_m,rssi_dbm\n-2.0,-1.6,-55.0\n0.0,-1.7,-51.0\n2.1,-1.4,-52.0\n-1.8,0.2,-50.0\n0.2,0.4,-45.5\n2.2,0.6,-46.0\n",
    )
    .unwrap();
    let walk_png = tmp.join("walk.png");
    let walk_res = seefi_cmd()
        .arg("walkaround-localize")
        .arg(&walk_csv)
        .arg("--out")
        .arg(&walk_png)
        .output()
        .unwrap();
    assert!(
        walk_res.status.success(),
        "`seefi walkaround-localize` failed: {}",
        String::from_utf8_lossy(&walk_res.stderr)
    );
    let walk_bytes = fs::read(&walk_png).unwrap();
    assert_eq!(&walk_bytes[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

    let _ = fs::remove_dir_all(&tmp);
}
