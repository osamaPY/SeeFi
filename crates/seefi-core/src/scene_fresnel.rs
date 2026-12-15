//! Mode 4: 3D Fresnel-Zone & Multipath Electromagnetic Wavefield Visualizer.
//!
//! Renders exact 3D EM wave propagation physics for a Wi-Fi TX–RX link inside a 3D room:
//! - Confocal standing-wave Fresnel phase-interference fringes projected across the room floor
//! - Sculpted nested 3D 1st (`n = 1`, warm amber-ivory) and 2nd (`n = 2`, cyan-teal) Fresnel ellipsoids
//! - Exact Method-of-Images specular reflection bounce paths off back wall, floor, and ceiling
//!   with propagating phase-wave pulses and exact excess arrival delays in nanoseconds.

use core::f32::consts::{PI, TAU};

use crate::error::CoreError;
use crate::fresnel::{FresnelEllipsoid, FresnelLinkModel};
use crate::palette::{PaletteKind, PaletteLut, Rgb8, tokens};
use crate::provenance::SourceKind;
use crate::render::FrameBuffer;
use crate::render3d::{Canvas3D, OrbitCamera, Vec3};

/// Configuration for rendering the 3D Fresnel-Zone & Multipath EM Wavefield view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fresnel3DConfig {
    /// Viewport width in physical pixels (minimum `320`).
    pub width: u32,
    /// Viewport height in physical pixels (minimum `240`).
    pub height: u32,
    /// Active colormap (`RadioLight` or CIE-Y-matched `Mono`).
    pub palette: PaletteKind,
    /// Interactive orbit camera pose.
    pub camera: OrbitCamera,
    /// Animation timestamp in seconds (propagates phase fringes & wave-crest pulses).
    pub time_sec: f32,
}

impl Default for Fresnel3DConfig {
    fn default() -> Self {
        Self {
            width: 1440,
            height: 860,
            palette: PaletteKind::RadioLight,
            camera: OrbitCamera {
                target: Vec3::new(0.0, 0.12, 1.02),
                distance: 10.5,
                yaw_deg: -28.0,
                pitch_deg: 26.0,
                fov_y_deg: 37.0,
            },
            time_sec: 0.0,
        }
    }
}

/// Render the canonical 2.437 GHz 3D Fresnel-Zone & Multipath EM Wavefield scene.
pub fn render_canonical_fresnel_3d(config: Fresnel3DConfig) -> Result<FrameBuffer, CoreError> {
    let model = FresnelLinkModel::canonical_2437mhz();
    render_fresnel_3d(&model, config)
}

/// Render a given `FresnelLinkModel` into a studio-lit 3D EM wavefield scene.
pub fn render_fresnel_3d(
    model: &FresnelLinkModel,
    config: Fresnel3DConfig,
) -> Result<FrameBuffer, CoreError> {
    if config.width < 320 || config.height < 240 {
        return Err(CoreError::Render(
            "3D Fresnel viewport must be at least 320x240 pixels".to_owned(),
        ));
    }

    let lut = PaletteLut::cached(config.palette);
    let room = model.room;
    let mut canvas = Canvas3D::new(config.width, config.height, config.palette, config.camera);

    let (accent, tx_col, rx_col, zone2_col, bounce_col) = match config.palette {
        PaletteKind::RadioLight => (
            tokens::AMBER_ACCENT,
            Rgb8::new(0xFF, 0xD1, 0x7A),
            Rgb8::new(0x5A, 0xD2, 0xE6),
            Rgb8::new(0x46, 0xA8, 0xC4),
            Rgb8::new(0x78, 0xD6, 0xC8),
        ),
        PaletteKind::Mono => (
            tokens::TEXT_PRIMARY,
            Rgb8::new(0xF0, 0xF0, 0xF0),
            Rgb8::new(0xC8, 0xC8, 0xC8),
            Rgb8::new(0x8A, 0x8A, 0x8A),
            Rgb8::new(0xB8, 0xB8, 0xB8),
        ),
    };

    // -------------------------------------------------------------------------
    // 1. ARCHITECTURAL ROOM SHELL + FLOOR COHERENT FRESNEL WAVEFIELD FRINGES
    // -------------------------------------------------------------------------
    canvas.draw_room_shell(room.width_m, room.depth_m, room.height_m, config.palette);

    // Smooth Gouraud pre-projected Fresnel standing-wave floorplane (`88 x 74` grid)
    let nx = 88usize;
    let ny = 74usize;
    let hx = room.width_m * 0.5;
    let hy = room.depth_m * 0.5;
    let dx = room.width_m / (nx as f32);
    let dy = room.depth_m / (ny as f32);
    let phase = config.time_sec * 3.0;
    let slice_z = model.tx.z;
    let vx = nx + 1;
    let vy = ny + 1;

    let mut floor_proj = vec![None; vx * vy];
    let mut floor_col = vec![Rgb8::new(0, 0, 0); vx * vy];
    let mut floor_val = vec![0.0_f32; vx * vy];

    for iy in 0..vy {
        let y = -hy + (iy as f32) * dy;
        let row_off = iy * vx;
        for ix in 0..vx {
            let x = -hx + (ix as f32) * dx;
            let (i_a, s_a) = model.evaluate_field(Vec3::new(x - dx * 0.25, y, slice_z), phase);
            let (i_b, s_b) = model.evaluate_field(Vec3::new(x + dx * 0.25, y, slice_z), phase);
            let val =
                (0.5 * (i_a * (0.35 + 0.65 * s_a) + i_b * (0.35 + 0.65 * s_b))).clamp(0.0, 1.0);
            floor_val[row_off + ix] = val;
            floor_col[row_off + ix] = lut.sample(val * 0.88);
            floor_proj[row_off + ix] = canvas.project(Vec3::new(x, y, 0.014));
        }
    }

    for iy in 0..ny {
        let b0 = iy * vx;
        let b1 = (iy + 1) * vx;
        for ix in 0..nx {
            let v_avg = 0.25
                * (floor_val[b0 + ix]
                    + floor_val[b0 + ix + 1]
                    + floor_val[b1 + ix + 1]
                    + floor_val[b1 + ix]);
            if v_avg < 0.13 {
                continue;
            }
            let (Some(s0), Some(s1), Some(s2), Some(s3)) = (
                floor_proj[b0 + ix],
                floor_proj[b0 + ix + 1],
                floor_proj[b1 + ix + 1],
                floor_proj[b1 + ix],
            ) else {
                continue;
            };
            canvas.draw_quad_alpha_gouraud(
                s0,
                floor_col[b0 + ix],
                s1,
                floor_col[b0 + ix + 1],
                s2,
                floor_col[b1 + ix + 1],
                s3,
                floor_col[b1 + ix],
                (v_avg * 0.58).min(0.64),
            );
        }
    }

    // -------------------------------------------------------------------------
    // 2. DIRECT LOS AXIS + ANIMATED PROPAGATING WAVE-CREST PULSES
    // -------------------------------------------------------------------------
    canvas.draw_line_3d_thick(model.tx, model.rx, tokens::CLIPPED_PEAK, 0.86, 0.025);
    for pulse_idx in 0..5 {
        let frac = ((pulse_idx as f32) * 0.20 + (config.time_sec * 0.35)).fract();
        let pos = model.tx.lerp(model.rx, frac);
        canvas.draw_volumetric_splat(pos, 0.24, accent, 0.32);
    }

    // -------------------------------------------------------------------------
    // 3. SCULPTED 3D NESTED FRESNEL ELLIPSOIDS (n = 1 AMBER, n = 2 CYAN)
    // -------------------------------------------------------------------------
    if let Some(z1) = model.zones.first() {
        draw_fresnel_shell(&mut canvas, *z1, accent, 0.68, 12, 10, true);
    }
    if let Some(z2) = model.zones.get(1) {
        draw_fresnel_shell(&mut canvas, *z2, zone2_col, 0.34, 10, 8, false);
    }

    // -------------------------------------------------------------------------
    // 4. EXACT METHOD-OF-IMAGES 3D SPECULAR MULTIPATH BOUNCE RAYS
    // -------------------------------------------------------------------------
    for refl in &model.reflections {
        let bp = refl.bounce_point;
        canvas.draw_line_3d_thick(model.tx, bp, bounce_col, 0.68, 0.02);
        canvas.draw_line_3d_thick(bp, model.rx, bounce_col, 0.68, 0.02);
        canvas.draw_sphere_3d(bp, 0.085, bounce_col, 0.42);
        // Subtle animated reflected wave packet
        let frac = (config.time_sec * 0.28 + refl.excess_delay_ns * 0.05).fract();
        let p_wave = if frac < 0.5 {
            model.tx.lerp(bp, frac * 2.0)
        } else {
            bp.lerp(model.rx, (frac - 0.5) * 2.0)
        };
        canvas.draw_volumetric_splat(p_wave, 0.18, bounce_col, 0.30);
    }

    // -------------------------------------------------------------------------
    // 5. TX & RX ANTENNA MASTS & INCANDESCENT RADIATORS
    // -------------------------------------------------------------------------
    for (pos, col) in [(model.tx, tx_col), (model.rx, rx_col)] {
        canvas.draw_line_3d(Vec3::new(pos.x, pos.y, 0.0), pos, col, 0.65, 0.02);
        canvas.draw_sphere_3d(pos, 0.11, col, 0.55);
    }

    // -------------------------------------------------------------------------
    // 6. 3D SCIENTIFIC CALLOUTS (TX, RX, 1ST/2ND FRESNEL ZONES, MULTIPATH DELAYS)
    // -------------------------------------------------------------------------
    canvas.draw_3d_callout(
        model.tx,
        (-168.0, 22.0),
        "TX RADIATOR",
        Some(&format!(
            "{:.3} GHz · LAMBDA {:.1} cm",
            model.freq_hz / 1e9,
            model.wavelength_m * 100.0
        )),
        tx_col,
    );
    canvas.draw_3d_callout(
        model.rx,
        (24.0, 20.0),
        "RX CSI PROBE",
        Some(&format!("LOS d = {:.2} m", model.los_distance_m)),
        rx_col,
    );

    if let Some(z1) = model.zones.first() {
        let top_z1 = z1.center + z1.basis[2].scale(z1.semi_minor_m);
        canvas.draw_3d_callout(
            top_z1,
            (-238.0, -76.0),
            "1ST FRESNEL ZONE (n=1)",
            Some(&format!(
                "RADIUS {:.2} m · DELTA d = lambda/2",
                z1.semi_minor_m
            )),
            accent,
        );
    }
    if let Some(z2) = model.zones.get(1) {
        let side_z2 = z2.center - z2.basis[1].scale(z2.semi_minor_m);
        canvas.draw_3d_callout(
            side_z2,
            (36.0, 52.0),
            "2ND FRESNEL SHELL (n=2)",
            Some(&format!("RADIUS {:.2} m · PHASE REVERSAL", z2.semi_minor_m)),
            zone2_col,
        );
    }
    for refl in &model.reflections {
        if refl.surface == "BACK WALL BOUNCE" {
            canvas.draw_3d_callout(
                refl.bounce_point,
                (-230.0, -118.0),
                "SPECULAR WALL BOUNCE",
                Some(&format!(
                    "+{:.2} m · +{:.1} ns (n={:.0})",
                    refl.excess_path_m, refl.excess_delay_ns, refl.fresnel_order
                )),
                bounce_col,
            );
        } else if refl.surface == "CEILING BOUNCE" {
            canvas.draw_3d_callout(
                refl.bounce_point,
                (38.0, -40.0),
                "CEILING REFLECTION",
                Some(&format!("+{:.1} ns EXCESS DELAY", refl.excess_delay_ns)),
                bounce_col,
            );
        }
    }

    // -------------------------------------------------------------------------
    // 7. STUDIO 3D CHROME, CALIBRATED COLORBAR & AXIS GIZMO
    // -------------------------------------------------------------------------
    let r1 = model.zones.first().map_or(0.0, |z| z.semi_minor_m);
    let telemetry = format!(
        "{:.3} GHz (LAMBDA {:.1} cm)  ·  LOS {:.2} m  ·  F1 RADIUS {:.2} m  ·  {} SPECULAR PATHS",
        model.freq_hz / 1e9,
        model.wavelength_m * 100.0,
        model.los_distance_m,
        r1,
        model.reflections.len(),
    );
    let footer_left = format!(
        "ROOM {:.1}x{:.1}x{:.1} m · METHOD OF IMAGES + BISTATIC PHASE SENSITIVITY · CAM AZ {:.0} DEG · EL {:.0} DEG",
        room.width_m, room.depth_m, room.height_m, config.camera.yaw_deg, config.camera.pitch_deg
    );
    let footer_right = "EXACT EM PROPAGATION GEOMETRY · MAXWELL / FRESNEL THEORY";

    canvas.draw_axis_gizmo(("X (m)", "Y (m)", "Z (m)"), config.palette);
    canvas.draw_studio_chrome(
        SourceKind::Synthetic,
        "3D FRESNEL EM",
        &telemetry,
        &footer_left,
        footer_right,
        config.palette,
        "SENS",
        &["1.0", "0.8", "0.5", "0.3", "0.0"],
    );

    Ok(canvas.into_framebuffer())
}

/// Draw a sculpted 3D prolate spheroid Fresnel shell (longitude ribs, latitude rings, and core glow).
fn draw_fresnel_shell(
    canvas: &mut Canvas3D,
    zone: FresnelEllipsoid,
    color: Rgb8,
    alpha: f32,
    n_long: usize,
    n_lat: usize,
    with_core_glow: bool,
) {
    let [u, v, w] = zone.basis;
    let a = zone.semi_major_m;
    let b = zone.semi_minor_m;

    let pt = |theta: f32, phi: f32| -> Vec3 {
        let ct = theta.cos();
        let st = theta.sin();
        zone.center + u.scale(a * ct) + v.scale(b * st * phi.cos()) + w.scale(b * st * phi.sin())
    };

    // Latitude rings perpendicular to TX-RX baseline
    let segs_phi = 36usize;
    for il in 1..n_lat {
        let theta = PI * (il as f32) / (n_lat as f32);
        let ring_alpha = alpha * (0.55 + 0.45 * theta.sin());
        for ip in 0..segs_phi {
            let p0 = TAU * (ip as f32) / (segs_phi as f32);
            let p1 = TAU * ((ip + 1) as f32) / (segs_phi as f32);
            canvas.draw_line_3d(pt(theta, p0), pt(theta, p1), color, ring_alpha, 0.02);
        }
        if with_core_glow && il % 2 == 1 {
            let center_slice = zone.center + u.scale(a * theta.cos());
            canvas.draw_volumetric_splat(center_slice, b * theta.sin() * 1.15, color, 0.14);
        }
    }

    // Longitude meridian arcs connecting TX to RX
    let segs_theta = 32usize;
    for il in 0..n_long {
        let phi = TAU * (il as f32) / (n_long as f32);
        for it in 0..segs_theta {
            let t0 = PI * (it as f32) / (segs_theta as f32);
            let t1 = PI * ((it + 1) as f32) / (segs_theta as f32);
            canvas.draw_line_3d(pt(t0, phi), pt(t1, phi), color, alpha * 0.72, 0.02);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{Fresnel3DConfig, render_canonical_fresnel_3d};
    use crate::sha256::sha256_hex;

    #[test]
    fn canonical_fresnel_3d_render_is_valid_and_deterministic() {
        let cfg = Fresnel3DConfig {
            width: 800,
            height: 600,
            ..Fresnel3DConfig::default()
        };
        let p1 = render_canonical_fresnel_3d(cfg).unwrap().to_png_bytes();
        let p2 = render_canonical_fresnel_3d(cfg).unwrap().to_png_bytes();
        assert_eq!(&p1[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(sha256_hex(&p1), sha256_hex(&p2));
    }
}
