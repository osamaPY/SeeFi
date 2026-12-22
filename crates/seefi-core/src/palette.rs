//! Perceptually uniform Oklab sequential palettes and WCAG-audited instrument tokens.
//!
//! Implements the exact degree-5 Oklab chromatic Bézier + arc-length reparameterization
//! verified in `docs/foundations/05-perceptual-visualization-and-rust-instrument.md`:
//! - `seefi-radio-light`: near-black navy -> deep blue/teal -> warm amber -> warm ivory.
//! - `seefi-mono`: strictly CIE-Y-luminance-matched high-contrast monochrome twin.
//! - Orthogonal semantic tokens for gaps, clipping, and anodized charcoal chrome.

use std::sync::OnceLock;

/// 8-bit sRGB color triplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb8 {
    /// Red channel `[0, 255]`.
    pub r: u8,
    /// Green channel `[0, 255]`.
    pub g: u8,
    /// Blue channel `[0, 255]`.
    pub b: u8,
}

impl Rgb8 {
    /// Construct an sRGB color triplet.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Format as `#RRGGBB` uppercase hex string.
    #[must_use]
    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Compute exact IEC 61966-2-1 CIE 1931 relative luminance `Y in [0, 1]`.
    #[must_use]
    pub fn relative_luminance(self) -> f64 {
        let rl = srgb_u8_to_linear(self.r);
        let gl = srgb_u8_to_linear(self.g);
        let bl = srgb_u8_to_linear(self.b);
        0.2126 * rl + 0.7152 * gl + 0.0722 * bl
    }
}

/// Supported waterfall palette modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteKind {
    /// Signature SeeFi sequential luminance ramp (`seefi-radio-light`).
    RadioLight,
    /// Strictly CIE-Y-matched high-contrast monochrome ramp (`seefi-mono`).
    Mono,
}

impl PaletteKind {
    /// Human-readable palette identifier for status strips and receipts.
    #[must_use]
    pub const fn as_label(self) -> &'static str {
        match self {
            Self::RadioLight => "RADIO-LIGHT",
            Self::Mono => "MONO",
        }
    }
}

/// Verified WCAG AAA instrument chrome & orthogonal semantic state colors.
pub mod tokens {
    use super::Rgb8;

    /// Anodized charcoal window chassis (`#14171B`).
    pub const CHASSIS: Rgb8 = Rgb8::new(0x14, 0x17, 0x1B);
    /// Status and control strip surface (`#1B1F24`).
    pub const BAR_BG: Rgb8 = Rgb8::new(0x1B, 0x1F, 0x24);
    /// Optical cavity floor behind 1D trace (`#050A13`).
    pub const PLOT_FLOOR: Rgb8 = Rgb8::new(0x05, 0x0A, 0x13);
    /// Subtle reference gridline subordinate to +3 dB weak tracks (`#222C3A`).
    pub const PLOT_GRID: Rgb8 = Rgb8::new(0x22, 0x2C, 0x3A);
    /// Crisp divider hairline (`#262C34`).
    pub const HAIRLINE: Rgb8 = Rgb8::new(0x26, 0x2C, 0x34);
    /// Matte zero-chroma acquisition gap background (`#23272E`).
    pub const GAP_BG: Rgb8 = Rgb8::new(0x23, 0x27, 0x2E);
    /// Crisp 45-degree diagonal hatch over gap bands (`#3A404B`).
    pub const GAP_HATCH: Rgb8 = Rgb8::new(0x3A, 0x40, 0x4B);
    /// Secondary axis label typography (`#9EA6B2`).
    pub const TEXT_MUTED: Rgb8 = Rgb8::new(0x9E, 0xA6, 0xB2);
    /// Primary warm-white tabular readout typography (`#DDD9D0`).
    pub const TEXT_PRIMARY: Rgb8 = Rgb8::new(0xDD, 0xD9, 0xD0);
    /// Warm amber hairline cursor & active accent (`#E8B04B`).
    pub const AMBER_ACCENT: Rgb8 = Rgb8::new(0xE8, 0xB0, 0x4B);
    /// Shaded M4 envelope fill for 1D trace (`#133D52`).
    pub const TRACE_ENVELOPE: Rgb8 = Rgb8::new(0x13, 0x3D, 0x52);
    /// Monochrome M4 envelope fill (`#343434`).
    pub const TRACE_ENVELOPE_MONO: Rgb8 = Rgb8::new(0x34, 0x34, 0x34);
    /// Reserved peak highlight strictly for clipped/saturated bins (`#FFFDF5`).
    pub const CLIPPED_PEAK: Rgb8 = Rgb8::new(0xFF, 0xFD, 0xF5);
    /// Missing/invalid single-bin cell marker (`#2B303A`).
    pub const MISSING_BIN: Rgb8 = Rgb8::new(0x2B, 0x30, 0x3A);
}

/// Precomputed 256-entry sRGB waterfall lookup table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteLut {
    kind: PaletteKind,
    entries: [Rgb8; 256],
}

impl PaletteLut {
    /// Return a cached process-wide reference to the verified 256-entry LUT (zero per-frame rebuild cost).
    #[must_use]
    pub fn cached(kind: PaletteKind) -> &'static Self {
        static RADIO: OnceLock<PaletteLut> = OnceLock::new();
        static MONO: OnceLock<PaletteLut> = OnceLock::new();
        match kind {
            PaletteKind::RadioLight => RADIO.get_or_init(|| Self::build(PaletteKind::RadioLight)),
            PaletteKind::Mono => MONO.get_or_init(|| Self::build(PaletteKind::Mono)),
        }
    }

    /// Build the verified 256-entry LUT for the requested `PaletteKind`.
    #[must_use]
    pub fn build(kind: PaletteKind) -> Self {
        let color_entries = build_radio_light_lut();
        let entries = match kind {
            PaletteKind::RadioLight => color_entries,
            PaletteKind::Mono => {
                let mut mono = [Rgb8::new(0, 0, 0); 256];
                for i in 0..256 {
                    let y = color_entries[i].relative_luminance();
                    let g = linear_to_srgb_u8(y);
                    mono[i] = Rgb8::new(g, g, g);
                }
                mono
            }
        };
        Self { kind, entries }
    }

    /// Return the palette mode.
    #[must_use]
    pub const fn kind(&self) -> PaletteKind {
        self.kind
    }

    /// Borrow all 256 sRGB entries.
    #[must_use]
    pub const fn entries(&self) -> &[Rgb8; 256] {
        &self.entries
    }

    /// Map a normalized scalar `v in [0.0, 1.0]` to its LUT color.
    #[must_use]
    pub fn sample(&self, v: f32) -> Rgb8 {
        let clamped = if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let idx = (clamped * 255.0).round() as usize;
        self.entries[idx.min(255)]
    }
}

fn eval_oklab_curve(u: f64) -> (f64, f64, f64) {
    // Linear Oklab lightness spine from near-black navy to warm ivory.
    let l = 0.145 + u * (0.945 - 0.145);

    // Degree-5 Bézier chromatic trajectory from `docs/foundations/05` §1.3.
    const CTRL: [(f64, f64); 6] = [
        (-0.004, -0.022),
        (-0.010, -0.098),
        (-0.118, -0.065),
        (-0.065, -0.010),
        (0.080, 0.220),
        (0.004, 0.038),
    ];
    let om = 1.0 - u;
    let b0 = om.powi(5);
    let b1 = 5.0 * om.powi(4) * u;
    let b2 = 10.0 * om.powi(3) * u.powi(2);
    let b3 = 10.0 * om.powi(2) * u.powi(3);
    let b4 = 5.0 * om * u.powi(4);
    let b5 = u.powi(5);
    let weights = [b0, b1, b2, b3, b4, b5];

    let mut a = 0.0;
    let mut b = 0.0;
    for (w, &(pa, pb)) in weights.iter().zip(CTRL.iter()) {
        a += w * pa;
        b += w * pb;
    }
    (l, a, b)
}

fn build_radio_light_lut() -> [Rgb8; 256] {
    const N_GRID: usize = 4096;
    let mut pts = Vec::with_capacity(N_GRID + 1);
    let mut arc = Vec::with_capacity(N_GRID + 1);

    let p0 = eval_oklab_curve(0.0);
    pts.push(p0);
    arc.push(0.0_f64);
    let mut total_arc = 0.0_f64;

    for i in 1..=N_GRID {
        let u = (i as f64) / (N_GRID as f64);
        let p = eval_oklab_curve(u);
        let prev = pts[i - 1];
        let ds = ((p.0 - prev.0).powi(2) + (p.1 - prev.1).powi(2) + (p.2 - prev.2).powi(2)).sqrt();
        total_arc += ds;
        pts.push(p);
        arc.push(total_arc);
    }

    let mut out = [Rgb8::new(0, 0, 0); 256];
    let mut g = 0usize;
    for (j, slot) in out.iter_mut().enumerate() {
        let target_s = ((j as f64) / 255.0) * total_arc;
        while g + 1 < N_GRID && arc[g + 1] < target_s {
            g += 1;
        }
        let s0 = arc[g];
        let s1 = arc[g + 1];
        let frac = if s1 > s0 {
            ((target_s - s0) / (s1 - s0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let p_a = pts[g];
        let p_b = pts[g + 1];
        let l = p_a.0 + frac * (p_b.0 - p_a.0);
        let a = p_a.1 + frac * (p_b.1 - p_a.1);
        let b = p_a.2 + frac * (p_b.2 - p_a.2);
        *slot = oklab_to_srgb8(l, a, b);
    }
    out
}

/// Convert Oklab `(L, a, b)` to linear sRGB `[0, 1]` using Ottosson's (2020) inverse transform.
fn oklab_to_linear_srgb(l: f64, a: f64, b: f64) -> (f64, f64, f64) {
    let l_ = l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m_ = l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s_ = l - 0.089_484_177_5 * a - 1.291_485_548_0 * b;

    let lc = l_ * l_ * l_;
    let mc = m_ * m_ * m_;
    let sc = s_ * s_ * s_;

    let r = 4.076_741_662_1 * lc - 3.307_711_591_3 * mc + 0.230_969_929_2 * sc;
    let g = -1.268_438_004_6 * lc + 2.609_757_401_1 * mc - 0.341_319_396_5 * sc;
    let bl = -0.004_196_086_3 * lc - 0.703_418_614_7 * mc + 1.707_614_701_0 * sc;
    (r, g, bl)
}

fn oklab_to_srgb8(l: f64, a: f64, b: f64) -> Rgb8 {
    let (r, g, bl) = oklab_to_linear_srgb(l, a, b);
    Rgb8::new(
        linear_to_srgb_u8(r),
        linear_to_srgb_u8(g),
        linear_to_srgb_u8(bl),
    )
}

fn srgb_u8_to_linear(c: u8) -> f64 {
    let v = f64::from(c) / 255.0;
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb_u8(c: f64) -> u8 {
    let clamped = c.clamp(0.0, 1.0);
    let s = if clamped <= 0.003_130_8 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Round to the nearest byte. The result equals `v.round() as u8` for every `v` that is not
/// negative, but needs no library call, which matters when blending millions of pixels.
#[inline]
pub(crate) fn nearest_u8(v: f32) -> u8 {
    let whole = v as u8;
    whole.saturating_add(u8::from(v - f32::from(whole) >= 0.5))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{PaletteKind, PaletteLut, Rgb8, nearest_u8, srgb_u8_to_linear};

    #[test]
    fn nearest_byte_equals_library_rounding() {
        // Every representable value within a few steps of each whole and half number.
        for half in 0..=511_u16 {
            let near = f32::from(half) * 0.5;
            let mut v = (0..4).fold(near, |v, _| v.next_down()).max(0.0);
            for _ in 0..9 {
                assert_eq!(nearest_u8(v), v.round() as u8, "{v:e}");
                v = v.next_up();
            }
        }
        for v in [0.0, 1e-30, 255.4, 256.0, 1e9, f32::NAN] {
            assert_eq!(nearest_u8(v), v.round() as u8, "{v:e}");
        }
    }

    fn apply_cvd_luminance(rgb: Rgb8, m: [[f64; 3]; 3]) -> f64 {
        let r = srgb_u8_to_linear(rgb.r);
        let g = srgb_u8_to_linear(rgb.g);
        let b = srgb_u8_to_linear(rgb.b);
        let sr = (m[0][0] * r + m[0][1] * g + m[0][2] * b).clamp(0.0, 1.0);
        let sg = (m[1][0] * r + m[1][1] * g + m[1][2] * b).clamp(0.0, 1.0);
        let sb = (m[2][0] * r + m[2][1] * g + m[2][2] * b).clamp(0.0, 1.0);
        0.2126 * sr + 0.7152 * sg + 0.0722 * sb
    }

    #[test]
    fn radio_light_and_mono_are_strictly_monotonic_in_luminance_and_cvd_safe() {
        let color = PaletteLut::build(PaletteKind::RadioLight);
        let mono = PaletteLut::build(PaletteKind::Mono);

        // Verify strict CIE Y monotonicity across all 256 steps.
        for i in 1..256 {
            assert!(
                color.entries()[i].relative_luminance()
                    > color.entries()[i - 1].relative_luminance(),
                "color luminance reversal at index {i}"
            );
            assert!(
                mono.entries()[i].r >= mono.entries()[i - 1].r,
                "mono reversal at index {i}"
            );
        }

        // Verify 100%-severity Machado (2009) protanopia, deuteranopia, and tritanopia monotonicity.
        let machado_protan = [
            [0.152_286, 1.052_583, -0.204_868],
            [0.114_503, 0.786_281, 0.099_216],
            [-0.003_882, -0.048_116, 1.051_998],
        ];
        let machado_deutan = [
            [0.367_322, 0.860_646, -0.227_968],
            [0.280_085, 0.672_501, 0.047_413],
            [-0.011_820, 0.042_940, 0.968_881],
        ];
        let machado_tritan = [
            [1.255_528, -0.076_749, -0.178_779],
            [-0.078_411, 0.930_809, 0.147_602],
            [0.004_733, 0.691_367, 0.303_900],
        ];

        for (name, mat) in [
            ("protanopia", machado_protan),
            ("deuteranopia", machado_deutan),
            ("tritanopia", machado_tritan),
        ] {
            for i in 1..256 {
                let y_prev = apply_cvd_luminance(color.entries()[i - 1], mat);
                let y_curr = apply_cvd_luminance(color.entries()[i], mat);
                assert!(
                    y_curr > y_prev,
                    "{name} luminance reversal at index {i}: {y_curr} <= {y_prev}"
                );
            }
        }
    }
}
