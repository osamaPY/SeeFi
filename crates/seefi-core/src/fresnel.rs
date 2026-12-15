//! Exact 3D Electromagnetic Fresnel-Zone, Method-of-Images Multipath & Bistatic CSI Sensitivity Model.
//!
//! Computes physically exact wave propagation geometry for a Wi-Fi TX–RX link inside a 3D room:
//! - Prolate spheroid Fresnel-zone ellipsoids `n = 1, 2, 3` (`delta_d = n * lambda / 2`)
//! - Exact Method-of-Images specular reflection bounce points & excess propagation delays (ns)
//!   off the floor, back wall, and ceiling
//! - Coherent bistatic standing-wave Fresnel phase fringes & spatial Doppler sensitivity
//!   `||grad (d_1 + d_2)||` demonstrating why tangential/on-baseline motion produces a blind zone.

use core::f32::consts::TAU;

use crate::render3d::Vec3;
use crate::rti::RtiRoomGeometry;

/// Speed of light in vacuum (`m/s`).
pub const SPEED_OF_LIGHT_MPS: f32 = 299_792_458.0;

/// Exact 3D Fresnel-zone prolate spheroid parameters for integer order `n`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FresnelEllipsoid {
    /// Fresnel zone index (`1, 2, 3, ...`).
    pub order: u32,
    /// Ellipsoid midpoint in world coordinates.
    pub center: Vec3,
    /// Orthonormal basis `(major_axis, perp_1, perp_2)`.
    pub basis: [Vec3; 3],
    /// Semi-major axis along TX–RX baseline (`d/2 + n*lambda/4`) in meters.
    pub semi_major_m: f32,
    /// Midpoint Fresnel radius `b_n = 0.5 * sqrt(n*lambda*d + (n*lambda/2)^2)` in meters.
    pub semi_minor_m: f32,
}

/// Exact Method-of-Images single-bounce specular reflection path off an architectural surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpecularReflection {
    /// Human-readable surface identifier (e.g., `"BACK WALL"`, `"FLOOR"`, `"CEILING"`).
    pub surface: &'static str,
    /// Exact 3D specular bounce point on the reflector plane.
    pub bounce_point: Vec3,
    /// Total reflected path length `||bounce - tx|| + ||rx - bounce||` in meters.
    pub path_length_m: f32,
    /// Excess path length relative to direct LOS (`> 0`) in meters.
    pub excess_path_m: f32,
    /// Excess arrival delay relative to LOS in nanoseconds.
    pub excess_delay_ns: f32,
    /// Equivalent Fresnel-zone order crossed (`2 * excess_path / lambda`).
    pub fresnel_order: f32,
}

/// Complete physical configuration and derived EM geometry of a 3D TX–RX Fresnel link.
#[derive(Debug, Clone, PartialEq)]
pub struct FresnelLinkModel {
    /// Room bounding geometry.
    pub room: RtiRoomGeometry,
    /// Carrier frequency in Hz (e.g., `2_437_000_000 Hz` for Wi-Fi Channel 6).
    pub freq_hz: f32,
    /// Free-space wavelength `lambda = c / f` in meters.
    pub wavelength_m: f32,
    /// Transmitter antenna 3D coordinates (meters).
    pub tx: Vec3,
    /// Receiver antenna 3D coordinates (meters).
    pub rx: Vec3,
    /// Direct LOS distance `||rx - tx||` in meters.
    pub los_distance_m: f32,
    /// Nested 3D Fresnel ellipsoids (`n = 1, 2, 3`).
    pub zones: Vec<FresnelEllipsoid>,
    /// Exact Method-of-Images specular wall/floor/ceiling reflections.
    pub reflections: Vec<SpecularReflection>,
}

impl FresnelLinkModel {
    /// Build the canonical 2.437 GHz (Wi-Fi Ch. 6) indoor 3D Fresnel & multipath link model.
    #[must_use]
    pub fn canonical_2437mhz() -> Self {
        let room = RtiRoomGeometry::default();
        let tx = Vec3::new(-2.30, -0.75, 1.18);
        let rx = Vec3::new(2.30, 0.85, 1.18);
        Self::new(room, 2_437_000_000.0, tx, rx)
    }

    /// Construct an exact 3D Fresnel & Method-of-Images link model for `(room, freq_hz, tx, rx)`.
    #[must_use]
    pub fn new(room: RtiRoomGeometry, freq_hz: f32, tx: Vec3, rx: Vec3) -> Self {
        let wavelength_m = SPEED_OF_LIGHT_MPS / freq_hz.max(1e6);
        let baseline = rx - tx;
        let los_distance_m = baseline.len().max(0.1);
        let center = tx.lerp(rx, 0.5);
        let major = baseline.normalize();
        let up_ref = if major.z.abs() < 0.9 {
            Vec3::new(0.0, 0.0, 1.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let perp1 = major.cross(up_ref).normalize();
        let perp2 = major.cross(perp1).normalize();

        let mut zones = Vec::with_capacity(3);
        for n in 1u32..=3 {
            let nf = n as f32;
            let semi_major_m = 0.5 * los_distance_m + 0.25 * nf * wavelength_m;
            let semi_minor_m = 0.5
                * (nf * wavelength_m * los_distance_m + (0.5 * nf * wavelength_m).powi(2)).sqrt();
            zones.push(FresnelEllipsoid {
                order: n,
                center,
                basis: [major, perp1, perp2],
                semi_major_m,
                semi_minor_m,
            });
        }

        let mut reflections = Vec::with_capacity(3);
        // 1. Floor specular reflection (Z = 0 plane)
        if tx.z > 0.05 && rx.z > 0.05 {
            let tx_img = Vec3::new(tx.x, tx.y, -tx.z);
            let t = -tx_img.z / (rx.z - tx_img.z);
            let bounce = tx_img.lerp(rx, t);
            reflections.push(make_reflection(
                "FLOOR BOUNCE",
                tx,
                rx,
                bounce,
                los_distance_m,
                wavelength_m,
            ));
        }

        // 2. Back wall specular reflection (Y = +room.depth_m / 2)
        let wall_y = room.depth_m * 0.5;
        if tx.y < wall_y - 0.05 && rx.y < wall_y - 0.05 {
            let tx_img = Vec3::new(tx.x, 2.0 * wall_y - tx.y, tx.z);
            let t = (wall_y - tx_img.y) / (rx.y - tx_img.y);
            let bounce = tx_img.lerp(rx, t);
            reflections.push(make_reflection(
                "BACK WALL BOUNCE",
                tx,
                rx,
                bounce,
                los_distance_m,
                wavelength_m,
            ));
        }

        // 3. Ceiling specular reflection (Z = room.height_m)
        let ceil_z = room.height_m;
        if tx.z < ceil_z - 0.05 && rx.z < ceil_z - 0.05 {
            let tx_img = Vec3::new(tx.x, tx.y, 2.0 * ceil_z - tx.z);
            let t = (ceil_z - tx_img.z) / (rx.z - tx_img.z);
            let bounce = tx_img.lerp(rx, t);
            reflections.push(make_reflection(
                "CEILING BOUNCE",
                tx,
                rx,
                bounce,
                los_distance_m,
                wavelength_m,
            ));
        }

        Self {
            room,
            freq_hz,
            wavelength_m,
            tx,
            rx,
            los_distance_m,
            zones,
            reflections,
        }
    }

    /// Evaluate the coherent bistatic EM interference intensity & spatial CSI phase sensitivity
    /// at a 3D point `p` (phase animated smoothly by `phase_rad`).
    ///
    /// Returns `(interference_intensity in [0, 1], phase_sensitivity in [0, 1])`.
    #[must_use]
    pub fn evaluate_field(&self, p: Vec3, phase_rad: f32) -> (f32, f32) {
        let v1 = p - self.tx;
        let v2 = p - self.rx;
        let d1 = v1.len().max(0.22);
        let d2 = v2.len().max(0.22);
        let excess = (d1 + d2 - self.los_distance_m).max(0.0);

        // Coherent constructive/destructive Fresnel interference fringe
        let k_excess = (TAU * excess / self.wavelength_m) - phase_rad;
        let fringe = 0.5 * (1.0 + k_excess.cos());

        // Bistatic scattered power falloff 1 / (d1 * d2) normalized smoothly for visualization
        let geom_gain = (1.6 / (d1 * d2)).min(1.0);
        let intensity = (fringe * (0.28 + 0.72 * geom_gain)).clamp(0.0, 1.0);

        // Exact spatial phase-gradient norm ||u1 + u2|| / 2 in [0, 1] (0 strictly on TX-RX baseline!)
        let grad_norm = (v1.scale(1.0 / d1) + v2.scale(1.0 / d2)).len() * 0.5;
        (intensity, grad_norm.clamp(0.0, 1.0))
    }
}

fn make_reflection(
    surface: &'static str,
    tx: Vec3,
    rx: Vec3,
    bounce_point: Vec3,
    los_d: f32,
    lambda: f32,
) -> SpecularReflection {
    let path_length_m = (bounce_point - tx).len() + (rx - bounce_point).len();
    let excess_path_m = (path_length_m - los_d).max(0.0);
    let excess_delay_ns = (excess_path_m / SPEED_OF_LIGHT_MPS) * 1e9;
    let fresnel_order = (2.0 * excess_path_m) / lambda.max(1e-4);
    SpecularReflection {
        surface,
        bounce_point,
        path_length_m,
        excess_path_m,
        excess_delay_ns,
        fresnel_order,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::FresnelLinkModel;
    use crate::render3d::Vec3;

    #[test]
    fn fresnel_zones_and_method_of_images_obey_exact_em_laws() {
        let model = FresnelLinkModel::canonical_2437mhz();
        // Wavelength at 2.437 GHz is ~0.1230 m
        assert!((model.wavelength_m - 0.123_02).abs() < 1e-3);
        assert_eq!(model.zones.len(), 3);

        // Midpoint of 1st Fresnel zone satisfies b_1 ~= 0.5 * sqrt(lambda * d)
        let z1 = model.zones[0];
        let expected_b1 = 0.5 * (model.wavelength_m * model.los_distance_m).sqrt();
        assert!((z1.semi_minor_m - expected_b1).abs() < 0.01);
        assert!(model.zones[1].semi_minor_m > z1.semi_minor_m);

        // Method-of-Images reflections must have positive excess delay and satisfy law of reflection
        assert_eq!(model.reflections.len(), 3);
        for r in &model.reflections {
            assert!(r.excess_path_m > 0.05 && r.excess_delay_ns > 0.2);
            assert!(r.fresnel_order > 1.0);
        }

        // Phase sensitivity on the direct TX-RX midpoint must be 0.0 (Fresnel baseline blind zone)
        let midpoint = model.tx.lerp(model.rx, 0.5);
        let (_, sens_mid) = model.evaluate_field(midpoint, 0.0);
        assert!(
            sens_mid < 1e-3,
            "expected near-zero radial phase sensitivity on baseline, got {sens_mid}"
        );
        // Off-axis point at 1.5 m perpendicular must have strong sensitivity (> 0.5)
        let off_axis = midpoint + Vec3::new(0.0, 1.5, 0.0);
        let (_, sens_off) = model.evaluate_field(off_axis, 0.0);
        assert!(sens_off > 0.5);
    }
}
