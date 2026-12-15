//! Zero-dependency CPU instrument rasterizer, RFC 1951 fixed-Huffman PNG encoder, SVG exporter,
//! and terminal preview renderer.
//!
//! Renders the exact signature SeeFi screen specified in `docs/visual-direction.md`,
//! `docs/foundations/05`, and `docs/foundations/08`:
//! - Top compact status strip (`SYNTHETIC`/`REPLAY`/`LIVE`, live/frozen state, units, detector, scale, gaps),
//! - Pixel-aligned 1D M4 `[min, max]` frequency trace directly above,
//! - Edge-to-edge time-faithful waterfall (newest at top, oldest falling away, explicit matte
//!   45-degree hatched labeled gap bands — never zero-filled or row-stitched),
//! - Narrow value-tied vertical colorbar legend on the right margin,
//! - Shared vertical hairline crosshair cursor + compact tabular readout pill.
//!
//! Because this rasterizer lives in zero-dep `seefi-core`, Wave 3's `seefi-ui` (`winit` +
//! `softbuffer`) can blit the exact same pixel buffer for bit-exact headless/live parity.

use std::fmt::Write as _;
use std::time::Instant;

use crate::error::CoreError;
use crate::palette::{PaletteKind, PaletteLut, Rgb8, tokens};
use crate::provenance::DetectorMode;
use crate::spectrum::{BinSample, SpectrumTimeline, SweepRow, TimelineEntry};
use crate::summary::WindowSummary;
use crate::units::{FrequencyRange, Hz};

/// Display dynamic-range bounds in the timeline's declared power unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleBounds {
    /// Bottom of the sequential luminance ramp (`v = 0.0`).
    pub min_db: f32,
    /// Top of the sequential luminance ramp (`v = 1.0`).
    pub max_db: f32,
    /// Whether the bounds are locked for A/B inspection.
    pub locked: bool,
}

impl Default for ScaleBounds {
    fn default() -> Self {
        // Default 60 dB dynamic-range span per `docs/foundations/05` §1.4 weak-signal JND proof:
        // noise floor near -92 dB sits ~6 dB above -98 dB (v ~ 0.10), preserving +3..+5 dB weak tracks.
        Self {
            min_db: -98.0,
            max_db: -38.0,
            locked: true,
        }
    }
}

/// Complete rendering configuration for one deterministic instrument snapshot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderConfig {
    /// Output width in physical pixels (minimum `320`).
    pub width: u32,
    /// Output height in physical pixels (minimum `240`).
    pub height: u32,
    /// Active colormap (`RadioLight` or luminance-matched `Mono`).
    pub palette: PaletteKind,
    /// Active horizontal bin-to-pixel detector (`PositivePeak` or `LinearRms`).
    pub detector: DetectorMode,
    /// Visible dB scale range.
    pub scale: ScaleBounds,
    /// Optional freeze timestamp in ms (pins the displayed window and marks `FROZEN`).
    pub freeze_at_ms: Option<u64>,
    /// Optional crosshair cursor frequency in Hz.
    pub cursor_freq_hz: Option<u64>,
    /// Optional zoomed frequency sub-range `[low, high)`. When `None`, renders full sweep span.
    pub freq_view: Option<FrequencyRange>,
    /// When `true`, renders the compact keyboard-controls help overlay (hidden by default).
    pub show_help_overlay: bool,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            width: 1200,
            height: 760,
            palette: PaletteKind::RadioLight,
            detector: DetectorMode::PositivePeak,
            scale: ScaleBounds::default(),
            freeze_at_ms: None,
            cursor_freq_hz: None,
            freq_view: None,
            show_help_overlay: false,
        }
    }
}

/// Measured redraw latency distribution for Gate G2 performance qualification.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderLatencyStats {
    /// Viewport width in pixels.
    pub width: u32,
    /// Viewport height in pixels.
    pub height: u32,
    /// Number of sustained frames measured.
    pub frames: usize,
    /// Time to First Meaningful Frame (cold first render) in milliseconds.
    pub ttfmf_ms: f64,
    /// Median (`p50`) redraw latency in milliseconds.
    pub p50_ms: f64,
    /// 95th-percentile (`p95`) redraw latency in milliseconds.
    pub p95_ms: f64,
    /// 99th-percentile (`p99`) redraw latency in milliseconds.
    pub p99_ms: f64,
    /// 99.9th-percentile (`p99.9`) redraw latency in milliseconds.
    pub p999_ms: f64,
    /// Worst-case (`max`) redraw latency in milliseconds.
    pub max_ms: f64,
}

/// Rendered RGB24 framebuffer with explicit layout geometry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameBuffer {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Tightly packed row-major RGB bytes (`width * height * 3`).
    pub rgb: Vec<u8>,
}

impl FrameBuffer {
    fn new(width: u32, height: u32, fill: Rgb8) -> Self {
        let w = width as usize;
        let h = height as usize;
        let mut row = Vec::with_capacity(w * 3);
        for _ in 0..w {
            row.push(fill.r);
            row.push(fill.g);
            row.push(fill.b);
        }
        let mut rgb = vec![0u8; w.saturating_mul(h).saturating_mul(3)];
        for chunk in rgb.chunks_exact_mut(w * 3) {
            chunk.copy_from_slice(&row);
        }
        Self { width, height, rgb }
    }

    fn set_px(&mut self, x: i32, y: i32, c: Rgb8) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 3;
        if idx + 2 < self.rgb.len() {
            self.rgb[idx] = c.r;
            self.rgb[idx + 1] = c.g;
            self.rgb[idx + 2] = c.b;
        }
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb8) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width as i32);
        let y1 = (y + h).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                self.set_px(px, py, c);
            }
        }
    }

    fn hline(&mut self, x0: i32, x1: i32, y: i32, c: Rgb8) {
        let a = x0.min(x1);
        let b = x0.max(x1);
        for x in a..=b {
            self.set_px(x, y, c);
        }
    }

    fn vline(&mut self, x: i32, y0: i32, y1: i32, c: Rgb8) {
        let a = y0.min(y1);
        let b = y0.max(y1);
        for y in a..=b {
            self.set_px(x, y, c);
        }
    }

    fn draw_text(&mut self, x: i32, y: i32, text: &str, color: Rgb8) {
        let mut cx = x;
        for ch in text.chars() {
            let glyph = glyph_5x7(ch);
            for (row, &bits) in glyph.iter().enumerate() {
                for col in 0..5 {
                    if (bits & (1 << (4 - col))) != 0 {
                        self.set_px(cx + col, y + (row as i32), color);
                    }
                }
            }
            cx += 6;
        }
    }

    /// Encode this framebuffer into a standards-compliant compressed PNG (pure Rust, 0 external crates).
    #[must_use]
    pub fn to_png_bytes(&self) -> Vec<u8> {
        encode_png_rgb24(self.width, self.height, &self.rgb)
    }

    /// Convert tightly packed RGB24 pixels into `0x00RRGGBB` `u32` words for `softbuffer` blitting.
    pub fn write_xrgb_u32(&self, dst: &mut [u32]) {
        let count = dst.len().min(self.rgb.len() / 3);
        for (i, slot) in dst.iter_mut().take(count).enumerate() {
            let base = i * 3;
            let r = u32::from(self.rgb[base]);
            let g = u32::from(self.rgb[base + 1]);
            let b = u32::from(self.rgb[base + 2]);
            *slot = (r << 16) | (g << 8) | b;
        }
    }
}

/// Horizontal plot area geometry `(plot_x, plot_w)` for exact mouse-to-frequency mapping.
#[must_use]
pub fn plot_x_bounds(width: u32) -> (i32, i32) {
    let w = width as i32;
    let pad_left = 56;
    let pad_right = 24;
    let plot_w = (w - pad_left - pad_right).max(64);
    (pad_left, plot_w)
}

/// Measure TTFMF and sustained redraw latency percentiles (`p50`, `p95`, `p99`, `p99.9`, `max`).
pub fn benchmark_render_latency(
    timeline: &SpectrumTimeline,
    config: RenderConfig,
    frames: usize,
) -> Result<RenderLatencyStats, CoreError> {
    let frames = frames.max(1);
    let t0 = Instant::now();
    let _first = render_instrument(timeline, config)?;
    let ttfmf_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mut samples_ms = Vec::with_capacity(frames);
    let mut xrgb = vec![0u32; (config.width as usize).saturating_mul(config.height as usize)];

    for i in 0..frames {
        let mut frame_cfg = config;
        // Simulate sustained replay horizon advancement across the timeline.
        if frame_cfg.freeze_at_ms.is_none() {
            let t_ms = 2_000 + ((i as u64 * 100) % 14_000);
            frame_cfg.freeze_at_ms = Some(t_ms);
        }
        let start = Instant::now();
        let fb = render_instrument(timeline, frame_cfg)?;
        fb.write_xrgb_u32(&mut xrgb);
        samples_ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    samples_ms.sort_by(f64::total_cmp);
    let pct = |p: f64| -> f64 {
        let idx = (((samples_ms.len() - 1) as f64) * p).round() as usize;
        samples_ms
            .get(idx.min(samples_ms.len() - 1))
            .copied()
            .unwrap_or(0.0)
    };

    Ok(RenderLatencyStats {
        width: config.width,
        height: config.height,
        frames,
        ttfmf_ms,
        p50_ms: pct(0.50),
        p95_ms: pct(0.95),
        p99_ms: pct(0.99),
        p999_ms: pct(0.999),
        max_ms: samples_ms.last().copied().unwrap_or(0.0),
    })
}

/// Render the signature SeeFi instrument screen from a `SpectrumTimeline`.
pub fn render_instrument(
    timeline: &SpectrumTimeline,
    config: RenderConfig,
) -> Result<FrameBuffer, CoreError> {
    if config.width < 320 || config.height < 240 {
        return Err(CoreError::Render(
            "viewport must be at least 320x240 pixels".to_owned(),
        ));
    }
    if !config.scale.min_db.is_finite()
        || !config.scale.max_db.is_finite()
        || config.scale.max_db <= config.scale.min_db
    {
        return Err(CoreError::Render("invalid scale bounds".to_owned()));
    }

    let lut = PaletteLut::build(config.palette);
    let mut fb = FrameBuffer::new(config.width, config.height, tokens::CHASSIS);
    let w = config.width as i32;
    let h = config.height as i32;

    // Layout geometry: edge-to-edge plot + narrow 10px right colorbar legend, zero sidebars.
    let status_h = 28;
    let legend_w = 10;
    let (plot_x, plot_w) = plot_x_bounds(config.width);
    let legend_x = plot_x + plot_w + 6;
    let trace_y = status_h + 6;
    let trace_h = ((h as f32) * 0.18).round().clamp(84.0, 148.0) as i32;
    let divider_y = trace_y + trace_h + 4;
    let wf_y = divider_y + 4;
    let footer_h = 24;
    let wf_h = (h - wf_y - footer_h).max(64);

    // Filter sweeps/gaps up to freeze horizon if frozen.
    let mut sweeps: Vec<&SweepRow> = Vec::new();
    let mut gaps = Vec::new();
    let mut min_t_ns: Option<u64> = None;
    let mut max_t_ns: u64 = 0;

    for entry in timeline.entries() {
        match entry {
            TimelineEntry::Sweep(row) => {
                let t_ns = row.timestamp().monotonic.as_ns();
                if let Some(f_ms) = config.freeze_at_ms {
                    if t_ns > f_ms.saturating_mul(1_000_000) {
                        continue;
                    }
                }
                min_t_ns = Some(min_t_ns.map_or(t_ns, |m| m.min(t_ns)));
                max_t_ns = max_t_ns.max(t_ns);
                sweeps.push(row);
            }
            TimelineEntry::Gap(gap) => {
                if let Some(f_ms) = config.freeze_at_ms {
                    let f_ns = f_ms.saturating_mul(1_000_000);
                    if gap.start().as_ns() >= f_ns {
                        continue;
                    }
                }
                min_t_ns =
                    Some(min_t_ns.map_or(gap.start().as_ns(), |m| m.min(gap.start().as_ns())));
                max_t_ns = max_t_ns.max(gap.end().as_ns());
                gaps.push(*gap);
            }
        }
    }

    let t_start_ns = min_t_ns.unwrap_or(0);
    let t_end_ns = config
        .freeze_at_ms
        .map_or(max_t_ns, |ms| max_t_ns.max(ms.saturating_mul(1_000_000)))
        .max(t_start_ns + 1_000_000);
    let t_span_ns = (t_end_ns - t_start_ns).max(1);

    // Palette-matched surface colors (strictly achromatic in Mono mode).
    let (floor_color, underfill_color, gap_bg, gap_hatch, grid_color, accent, env_color) =
        match config.palette {
            PaletteKind::RadioLight => (
                tokens::PLOT_FLOOR,
                Rgb8::new(0x0A, 0x19, 0x28),
                tokens::GAP_BG,
                tokens::GAP_HATCH,
                tokens::PLOT_GRID,
                tokens::AMBER_ACCENT,
                tokens::TRACE_ENVELOPE,
            ),
            PaletteKind::Mono => (
                Rgb8::new(0x0A, 0x0A, 0x0A),
                Rgb8::new(0x18, 0x18, 0x18),
                Rgb8::new(0x25, 0x25, 0x25),
                Rgb8::new(0x3D, 0x3D, 0x3D),
                Rgb8::new(0x26, 0x26, 0x26),
                tokens::TEXT_PRIMARY,
                tokens::TRACE_ENVELOPE_MONO,
            ),
        };

    // Resolve active zoomed frequency window (or full sweep range).
    let active_range = sweeps.first().map(|first| {
        let full = first.range();
        match config.freq_view {
            Some(view) => {
                let lo = view.low().as_hz().max(full.low().as_hz());
                let hi = view.high().as_hz().min(full.high().as_hz());
                if lo < hi {
                    FrequencyRange::try_new(Hz::from_hz(lo), Hz::from_hz(hi)).unwrap_or(full)
                } else {
                    full
                }
            }
            None => full,
        }
    });

    let bin_window = |row: &SweepRow| -> (usize, usize) {
        let total = row.bins().len();
        let Some(view) = active_range else {
            return (0, total);
        };
        let full = row.range();
        let span = full.span().as_hz().max(1);
        let lo_off = view.low().as_hz().saturating_sub(full.low().as_hz());
        let hi_off = view.high().as_hz().saturating_sub(full.low().as_hz());
        let b0 = ((u128::from(lo_off) * (total as u128)) / u128::from(span)) as usize;
        let b1 = ((u128::from(hi_off) * (total as u128)) / u128::from(span)) as usize;
        let start = b0.min(total.saturating_sub(1));
        let end = b1.max(start + 1).min(total);
        (start, end)
    };

    // Draw top status strip.
    fb.fill_rect(0, 0, w, status_h, tokens::BAR_BG);
    fb.hline(0, w - 1, status_h - 1, tokens::HAIRLINE);

    let mode_word = if config.freeze_at_ms.is_some() {
        "FROZEN"
    } else {
        "REPLAY"
    };
    let bins_per_px = sweeps.first().map_or(1.0, |r| {
        let (s, e) = bin_window(r);
        ((e - s) as f32) / (plot_w as f32)
    });
    let scale_tag = if config.scale.locked { "LOCK" } else { "AUTO" };
    let status_text = format!(
        "{} | {} | {} | DET:{} ({:.2} b/px) | {} {:.0}..{:.0} | GAPS:{} | {}",
        timeline.source().badge(),
        mode_word,
        timeline.calibration().power_unit().display_label(),
        config.detector.as_label(),
        bins_per_px,
        scale_tag,
        config.scale.min_db,
        config.scale.max_db,
        gaps.len(),
        config.palette.as_label(),
    );
    fb.draw_text(10, 10, &status_text, tokens::TEXT_PRIMARY);

    // Draw 1D trace cavity and reference dB gridlines.
    fb.fill_rect(plot_x, trace_y, plot_w, trace_h, floor_color);
    for step in 0..=4 {
        let frac = (step as f32) / 4.0;
        let gy = trace_y + ((1.0 - frac) * ((trace_h - 1) as f32)).round() as i32;
        fb.hline(plot_x, plot_x + plot_w - 1, gy, grid_color);
        let db_val = config.scale.min_db + frac * (config.scale.max_db - config.scale.min_db);
        let lbl = format!("{db_val:>5.0}");
        fb.draw_text(
            8,
            (gy - 3).clamp(trace_y, trace_y + trace_h - 8),
            &lbl,
            tokens::TEXT_MUTED,
        );
    }

    // Draw active 1D frequency trace (latest sweep at horizon) with subtle optical underfill,
    // M4 [min, max] spread bar, and crisp contour.
    let trace_bottom = trace_y + trace_h - 1;
    if let Some(latest) = sweeps.last() {
        let (ws, we) = bin_window(latest);
        let visible_bins = &latest.bins()[ws..we];
        let mut prev_y: Option<i32> = None;
        for px in 0..plot_w {
            let (b0, b1) = pixel_bin_range(px as usize, plot_w as usize, visible_bins.len());
            let slice = &visible_bins[b0..b1];
            let mut min_v = f32::INFINITY;
            let mut max_v = f32::NEG_INFINITY;
            let mut clipped = false;
            for &s in slice {
                if let Some(v) = s.as_finite_db() {
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                    if s.is_clipped() {
                        clipped = true;
                    }
                }
            }
            if max_v.is_finite() && min_v.is_finite() {
                let y_max = db_to_y(max_v, config.scale, trace_y, trace_h);
                let y_min = db_to_y(min_v, config.scale, trace_y, trace_h);
                if y_min < trace_bottom {
                    fb.vline(plot_x + px, y_min, trace_bottom, underfill_color);
                }
                if y_min > y_max {
                    fb.vline(plot_x + px, y_max, y_min, env_color);
                }
                let v_norm = normalize_db(max_v, config.scale);
                let contour_c = if clipped {
                    tokens::CLIPPED_PEAK
                } else {
                    lut.sample((v_norm + 0.16).min(1.0))
                };
                if let Some(py) = prev_y {
                    fb.vline(plot_x + px, py, y_max, contour_c);
                } else {
                    fb.set_px(plot_x + px, y_max, contour_c);
                }
                if clipped {
                    fb.fill_rect(plot_x + px, trace_y, 1, 3, tokens::CLIPPED_PEAK);
                }
                prev_y = Some(y_max);
            } else {
                prev_y = None;
            }
        }
    }

    // Divider hairline between 1D trace and 2D waterfall.
    fb.hline(plot_x, plot_x + plot_w - 1, divider_y, tokens::HAIRLINE);

    // Draw 2D time-faithful waterfall with packed RGB byte-row caching + `copy_from_slice`
    // so repeated vertical rows blit at memcpy speed without per-pixel bounds checks.
    let cadence_ns = estimate_cadence_ns(&sweeps).max(1_000_000);
    let max_row_hold_ns = cadence_ns.saturating_mul(2);
    let plot_w_us = plot_w as usize;
    let row_byte_len = plot_w_us * 3;
    let mut cached_sweep_ptr: usize = 0;
    let mut cached_row_bytes = vec![0u8; row_byte_len];
    let mut gap_row_bytes = vec![0u8; row_byte_len];

    for py in 0..wf_h {
        let frac_from_top = (py as f64) / ((wf_h - 1).max(1) as f64);
        let row_t_ns = t_end_ns.saturating_sub((frac_from_top * (t_span_ns as f64)).round() as u64);
        let row_base = ((wf_y + py) as usize * (fb.width as usize) + (plot_x as usize)) * 3;
        let dst_slice = &mut fb.rgb[row_base..row_base + row_byte_len];

        let active_gap = gaps
            .iter()
            .find(|g| row_t_ns >= g.start().as_ns() && row_t_ns < g.end().as_ns());
        if active_gap.is_some() {
            for px in 0..plot_w_us {
                let c = if ((px as i32 + py) % 8) == 0 {
                    gap_hatch
                } else {
                    gap_bg
                };
                let o = px * 3;
                gap_row_bytes[o] = c.r;
                gap_row_bytes[o + 1] = c.g;
                gap_row_bytes[o + 2] = c.b;
            }
            dst_slice.copy_from_slice(&gap_row_bytes);
            continue;
        }

        if let Some(sweep) = find_nearest_sweep(&sweeps, row_t_ns, max_row_hold_ns) {
            let ptr_id = (sweep as *const SweepRow) as usize;
            if ptr_id != cached_sweep_ptr {
                let (ws, we) = bin_window(sweep);
                let visible_bins = &sweep.bins()[ws..we];
                for px in 0..plot_w_us {
                    let (b0, b1) = pixel_bin_range(px, plot_w_us, visible_bins.len());
                    let reduced = config.detector.reduce(&visible_bins[b0..b1]);
                    let c = match reduced {
                        BinSample::Missing => tokens::MISSING_BIN,
                        BinSample::Clipped(_) => tokens::CLIPPED_PEAK,
                        BinSample::Value(db) => lut.sample(normalize_db(db, config.scale)),
                    };
                    let o = px * 3;
                    cached_row_bytes[o] = c.r;
                    cached_row_bytes[o + 1] = c.g;
                    cached_row_bytes[o + 2] = c.b;
                }
                cached_sweep_ptr = ptr_id;
            }
            dst_slice.copy_from_slice(&cached_row_bytes);
        } else {
            for px in 0..plot_w_us {
                let c = if ((px as i32 + py) % 8) == 0 {
                    gap_hatch
                } else {
                    gap_bg
                };
                let o = px * 3;
                gap_row_bytes[o] = c.r;
                gap_row_bytes[o + 1] = c.g;
                gap_row_bytes[o + 2] = c.b;
            }
            dst_slice.copy_from_slice(&gap_row_bytes);
        }
    }

    // Value-tied vertical colorbar legend aligned to the 1D trace height (so dB ticks on left
    // match the exact top-to-bottom luminance gradient!) plus a hairline border.
    for dy in 0..trace_h {
        let v = 1.0 - (dy as f32) / ((trace_h - 1).max(1) as f32);
        let c = lut.sample(v);
        fb.hline(legend_x, legend_x + legend_w - 1, trace_y + dy, c);
    }
    fb.hline(
        legend_x - 1,
        legend_x + legend_w,
        trace_y - 1,
        tokens::HAIRLINE,
    );
    fb.hline(
        legend_x - 1,
        legend_x + legend_w,
        trace_y + trace_h,
        tokens::HAIRLINE,
    );
    fb.vline(
        legend_x - 1,
        trace_y - 1,
        trace_y + trace_h,
        tokens::HAIRLINE,
    );
    fb.vline(
        legend_x + legend_w,
        trace_y - 1,
        trace_y + trace_h,
        tokens::HAIRLINE,
    );

    // Inline left-aligned labels on explicit gap bands when tall enough (>= 12 px).
    for gap in &gaps {
        let y_top = time_to_wf_y(
            gap.end().as_ns().min(t_end_ns),
            t_start_ns,
            t_end_ns,
            wf_y,
            wf_h,
        );
        let y_bot = time_to_wf_y(
            gap.start().as_ns().max(t_start_ns),
            t_start_ns,
            t_end_ns,
            wf_y,
            wf_h,
        );
        let band_h = y_bot - y_top;
        fb.fill_rect(plot_x - 6, y_top, 4, band_h.max(2), accent);
        if band_h >= 12 {
            let dur_s = (gap.duration_ns() as f64) / 1_000_000_000.0;
            let label = format!(
                "GAP  {dur_s:.2} s  {}  (NO SAMPLES)",
                gap.reason().as_label()
            );
            let label_y = y_top + (band_h - 7) / 2;
            fb.draw_text(plot_x + 10, label_y, &label, tokens::TEXT_PRIMARY);
        }
    }

    // Left time-axis ticks along waterfall.
    for step in 0..=4 {
        let frac = (step as f64) / 4.0;
        let ty = wf_y + (frac * ((wf_h - 1) as f64)).round() as i32;
        let t_s = (t_end_ns.saturating_sub((frac * (t_span_ns as f64)).round() as u64) as f64)
            / 1_000_000_000.0;
        let lbl = format!("{t_s:>5.1}s");
        fb.draw_text(
            6,
            (ty - 3).clamp(wf_y, wf_y + wf_h - 8),
            &lbl,
            tokens::TEXT_MUTED,
        );
    }

    // Footer frequency axis ticks (tracks active zoomed range).
    let footer_y = wf_y + wf_h;
    fb.fill_rect(0, footer_y, w, footer_h, tokens::BAR_BG);
    fb.hline(0, w - 1, footer_y, tokens::HAIRLINE);
    if let (Some(first), Some(view)) = (sweeps.first(), active_range) {
        let lo = view.low().as_hz();
        let span = view.span().as_hz();
        let full_lo = first.range().low().as_hz();
        for step in 0..=4 {
            let frac = (step as f64) / 4.0;
            let fx = plot_x + (frac * ((plot_w - 1) as f64)).round() as i32;
            fb.vline(fx, footer_y, footer_y + 4, tokens::TEXT_MUTED);
            let mhz = ((lo as f64) + frac * (span as f64)) / 1_000_000.0;
            let lbl = format!("{mhz:.1} MHz");
            let lx = (fx - (lbl.len() as i32 * 3)).clamp(plot_x, w - (lbl.len() as i32 * 6) - 4);
            fb.draw_text(lx, footer_y + 8, &lbl, tokens::TEXT_MUTED);
        }

        // Shared pixel-locked hairline crosshair cursor + compact tabular readout pill.
        if let Some(cur_hz) = config.cursor_freq_hz {
            if view.contains(Hz::from_hz(cur_hz)) {
                let frac = ((cur_hz - lo) as f64) / (span.max(1) as f64);
                let cx = plot_x + (frac * ((plot_w - 1) as f64)).round() as i32;
                fb.vline(cx, trace_y, wf_y + wf_h - 1, accent);

                let bin_idx = (((cur_hz.saturating_sub(full_lo)) as f64)
                    / (first.bin_width().as_hz().max(1) as f64))
                    .round() as usize;
                let level_str = sweeps
                    .last()
                    .and_then(|s| s.bins().get(bin_idx))
                    .and_then(|b| b.as_finite_db())
                    .map_or_else(|| "MISSING".to_owned(), |v| format!("{v:.2}"));
                let readout = format!(
                    "CUR {:.3} MHz | t={:.2}s | {} {}",
                    (cur_hz as f64) / 1_000_000.0,
                    (t_end_ns as f64) / 1_000_000_000.0,
                    level_str,
                    timeline.calibration().power_unit().display_label(),
                );
                let pill_w = (readout.len() as i32) * 6 + 12;
                let pill_x = if cx + 8 + pill_w < plot_x + plot_w {
                    cx + 8
                } else {
                    (cx - pill_w - 8).max(plot_x + 4)
                };
                let pill_y = trace_y + 6;
                fb.fill_rect(pill_x, pill_y, pill_w, 17, tokens::BAR_BG);
                fb.hline(pill_x, pill_x + pill_w - 1, pill_y, accent);
                fb.hline(pill_x, pill_x + pill_w - 1, pill_y + 16, tokens::HAIRLINE);
                fb.draw_text(pill_x + 6, pill_y + 5, &readout, tokens::TEXT_PRIMARY);
            }
        }
    }

    // Optional keyboard help overlay (hidden by default; triggered by '?' or 'H').
    if config.show_help_overlay {
        let lines = [
            "SEEFI KEYBOARD CONTROLS (? OR H TO CLOSE)",
            "-----------------------------------------",
            "SPACE        FREEZE / RESUME REPLAY",
            "M            TOGGLE RADIO-LIGHT / MONO",
            "D            TOGGLE DETECTOR PEAK / RMS",
            "L            TOGGLE SCALE LOCK",
            "+ / -        ZOOM FREQUENCY SPAN IN / OUT",
            "LEFT / RIGHT PAN ZOOMED BAND",
            "[ / ]        SHIFT DISPLAY FLOOR +/- 5 DB",
            "S            SAVE BIT-EXACT PNG STILL",
            "R            RESET VIEW & SCALE",
            "Q / ESC      QUIT",
        ];
        let box_w = 276;
        let box_h = (lines.len() as i32) * 14 + 20;
        let bx = (w - box_w) / 2;
        let by = wf_y + ((wf_h - box_h) / 2).max(8);
        fb.fill_rect(bx, by, box_w, box_h, tokens::BAR_BG);
        fb.hline(bx, bx + box_w - 1, by, accent);
        fb.hline(bx, bx + box_w - 1, by + box_h - 1, tokens::HAIRLINE);
        fb.vline(bx, by, by + box_h - 1, tokens::HAIRLINE);
        fb.vline(bx + box_w - 1, by, by + box_h - 1, tokens::HAIRLINE);
        for (idx, line) in lines.iter().enumerate() {
            let color = if idx == 0 {
                accent
            } else {
                tokens::TEXT_PRIMARY
            };
            fb.draw_text(bx + 12, by + 10 + (idx as i32) * 14, line, color);
        }
    }

    Ok(fb)
}

/// Export a clean vector SVG of the 1D frequency trace, peak markers, and metadata header.
pub fn render_trace_svg(
    timeline: &SpectrumTimeline,
    config: RenderConfig,
) -> Result<String, CoreError> {
    let summary = WindowSummary::from_timeline(timeline);
    let w = config.width.max(480);
    let h = 260u32;
    let pad_l = 64.0_f64;
    let pad_r = 20.0_f64;
    let pad_t = 40.0_f64;
    let pad_b = 34.0_f64;
    let pw = f64::from(w) - pad_l - pad_r;
    let ph = f64::from(h) - pad_t - pad_b;

    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">"
    );
    let _ = writeln!(
        svg,
        "  <rect width=\"100%\" height=\"100%\" fill=\"{}\"/>",
        tokens::CHASSIS.to_hex()
    );
    let _ = writeln!(
        svg,
        "  <rect x=\"{pad_l}\" y=\"{pad_t}\" width=\"{pw}\" height=\"{ph}\" fill=\"{}\" stroke=\"{}\"/>",
        tokens::PLOT_FLOOR.to_hex(),
        tokens::HAIRLINE.to_hex()
    );
    let header = format!(
        "{} | {} | SWEEPS:{} | GAPS:{} | SCALE:{:.0}..{:.0}",
        summary.source.badge(),
        summary.unit.display_label(),
        summary.sweep_count,
        summary.gaps.len(),
        config.scale.min_db,
        config.scale.max_db,
    );
    let _ = writeln!(
        svg,
        "  <text x=\"{pad_l}\" y=\"24\" fill=\"{}\" font-family=\"monospace\" font-size=\"12\">{header}</text>",
        tokens::TEXT_PRIMARY.to_hex()
    );

    if let Some(TimelineEntry::Sweep(last)) = timeline
        .entries()
        .iter()
        .rev()
        .find(|e| matches!(e, TimelineEntry::Sweep(_)))
    {
        let mut pts = String::new();
        let n = last.bins().len().max(1);
        for (i, &sample) in last.bins().iter().enumerate() {
            if let Some(db) = sample.as_finite_db() {
                let x = pad_l + (i as f64 / (n.saturating_sub(1).max(1) as f64)) * pw;
                let v = f64::from(normalize_db(db, config.scale));
                let y = pad_t + (1.0 - v) * ph;
                let _ = write!(pts, "{x:.1},{y:.1} ");
            }
        }
        let stroke = match config.palette {
            PaletteKind::RadioLight => tokens::AMBER_ACCENT.to_hex(),
            PaletteKind::Mono => tokens::TEXT_PRIMARY.to_hex(),
        };
        let _ = writeln!(
            svg,
            "  <polyline fill=\"none\" stroke=\"{stroke}\" stroke-width=\"1.5\" points=\"{pts}\"/>"
        );
    }

    let _ = writeln!(svg, "</svg>");
    Ok(svg)
}

/// Produce a compact pure-ASCII terminal preview of a waterfall (explicitly marking gaps with `/`).
#[must_use]
pub fn render_ascii_preview(
    timeline: &SpectrumTimeline,
    cols: usize,
    rows: usize,
    scale: ScaleBounds,
) -> String {
    const SHADES: &[u8; 8] = b" .:-=+*#";
    let cols = cols.clamp(24, 120);
    let rows = rows.clamp(6, 48);
    let mut sweeps = Vec::new();
    let mut gaps = Vec::new();
    let mut t_min: Option<u64> = None;
    let mut t_max: u64 = 0;

    for e in timeline.entries() {
        match e {
            TimelineEntry::Sweep(r) => {
                let t = r.timestamp().monotonic.as_ns();
                t_min = Some(t_min.map_or(t, |m| m.min(t)));
                t_max = t_max.max(t);
                sweeps.push(r);
            }
            TimelineEntry::Gap(g) => {
                t_min = Some(t_min.map_or(g.start().as_ns(), |m| m.min(g.start().as_ns())));
                t_max = t_max.max(g.end().as_ns());
                gaps.push(*g);
            }
        }
    }

    let t0 = t_min.unwrap_or(0);
    let t1 = t_max.max(t0 + 1_000_000);
    let span = (t1 - t0).max(1);
    let cadence = estimate_cadence_ns(&sweeps).max(1_000_000);

    let mut out = String::new();
    let _ = writeln!(
        out,
        "[{}] {} | ASCII WATERFALL (newest top, '///' = explicit gap)",
        timeline.source().badge(),
        timeline.calibration().power_unit().display_label()
    );
    for r in 0..rows {
        let frac = (r as f64) / ((rows - 1).max(1) as f64);
        let row_t = t1.saturating_sub((frac * (span as f64)).round() as u64);
        let t_s = (row_t as f64) / 1_000_000_000.0;
        let _ = write!(out, "{t_s:>5.1}s |");
        if gaps
            .iter()
            .any(|g| row_t >= g.start().as_ns() && row_t < g.end().as_ns())
        {
            for _ in 0..cols {
                out.push('/');
            }
            let _ = writeln!(out, "| GAP");
            continue;
        }
        if let Some(s) = find_nearest_sweep(&sweeps, row_t, cadence.saturating_mul(2)) {
            for c in 0..cols {
                let (b0, b1) = pixel_bin_range(c, cols, s.bins().len());
                match DetectorMode::PositivePeak.reduce(&s.bins()[b0..b1]) {
                    BinSample::Missing => out.push('?'),
                    BinSample::Clipped(_) => out.push('!'),
                    BinSample::Value(db) => {
                        let v = normalize_db(db, scale);
                        let idx = ((v * 7.0).round() as usize).min(7);
                        out.push(SHADES[idx] as char);
                    }
                }
            }
            let _ = writeln!(out, "|");
        } else {
            for _ in 0..cols {
                out.push('/');
            }
            let _ = writeln!(out, "| GAP");
        }
    }
    out
}

fn normalize_db(db: f32, scale: ScaleBounds) -> f32 {
    if !db.is_finite() {
        return 0.0;
    }
    ((db - scale.min_db) / (scale.max_db - scale.min_db)).clamp(0.0, 1.0)
}

fn db_to_y(db: f32, scale: ScaleBounds, trace_y: i32, trace_h: i32) -> i32 {
    let v = normalize_db(db, scale);
    trace_y + ((1.0 - v) * ((trace_h - 1) as f32)).round() as i32
}

fn time_to_wf_y(t_ns: u64, t_start_ns: u64, t_end_ns: u64, wf_y: i32, wf_h: i32) -> i32 {
    let span = (t_end_ns.saturating_sub(t_start_ns)).max(1);
    let clamped = t_ns.clamp(t_start_ns, t_end_ns);
    let frac = ((t_end_ns - clamped) as f64) / (span as f64);
    wf_y + (frac * ((wf_h - 1) as f64)).round() as i32
}

fn pixel_bin_range(px: usize, width: usize, num_bins: usize) -> (usize, usize) {
    if num_bins == 0 || width == 0 {
        return (0, 0);
    }
    let b0 = (px * num_bins) / width;
    let b1 = (((px + 1) * num_bins) / width).max(b0 + 1).min(num_bins);
    (b0.min(num_bins - 1), b1)
}

fn estimate_cadence_ns(sweeps: &[&SweepRow]) -> u64 {
    if sweeps.len() < 2 {
        return 100_000_000;
    }
    let mut diffs = Vec::with_capacity(sweeps.len() - 1);
    for w in sweeps.windows(2) {
        let dt = w[1]
            .timestamp()
            .monotonic
            .as_ns()
            .saturating_sub(w[0].timestamp().monotonic.as_ns());
        if dt > 0 {
            diffs.push(dt);
        }
    }
    if diffs.is_empty() {
        return 100_000_000;
    }
    diffs.sort_unstable();
    diffs[diffs.len() / 2]
}

fn find_nearest_sweep<'a>(
    sweeps: &[&'a SweepRow],
    target_ns: u64,
    max_delta_ns: u64,
) -> Option<&'a SweepRow> {
    if sweeps.is_empty() {
        return None;
    }
    let idx = sweeps.partition_point(|r| r.timestamp().monotonic.as_ns() < target_ns);
    let mut best: Option<(&'a SweepRow, u64)> = None;
    for cand_idx in [idx.saturating_sub(1), idx] {
        if let Some(&row) = sweeps.get(cand_idx) {
            let d = row.timestamp().monotonic.as_ns().abs_diff(target_ns);
            if d <= max_delta_ns && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((row, d));
            }
        }
    }
    best.map(|(r, _)| r)
}

/// Zero-dependency RFC 2083 PNG encoder using Sub scanline filtering + RFC 1951 fixed-Huffman LZ77.
fn encode_png_rgb24(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let row_bytes = (width as usize) * 3;
    let mut filtered = Vec::with_capacity((row_bytes + 1) * (height as usize));
    for y in 0..(height as usize) {
        filtered.push(1u8); // Filter type 1 (Sub: byte - left_pixel_same_channel)
        let row_start = y * row_bytes;
        for i in 0..row_bytes {
            let cur = rgb.get(row_start + i).copied().unwrap_or(0);
            let left = if i >= 3 {
                rgb.get(row_start + i - 3).copied().unwrap_or(0)
            } else {
                0
            };
            filtered.push(cur.wrapping_sub(left));
        }
    }

    let zlib = encode_zlib_fixed_huffman(&filtered);

    let mut out = Vec::with_capacity(64 + zlib.len());
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]); // PNG signature

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // 8-bit depth
    ihdr[9] = 2; // Color type 2 (Truecolor RGB)
    ihdr[10] = 0; // Compression 0 (DEFLATE)
    ihdr[11] = 0; // Filter 0
    ihdr[12] = 0; // Non-interlaced
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &zlib);
    write_png_chunk(&mut out, b"IEND", &[]);
    out
}

/// Bitstream writer (LSB-first per RFC 1951 §3.1.1).
struct BitWriter {
    bytes: Vec<u8>,
    bit_buf: u32,
    bit_len: u8,
}

impl BitWriter {
    fn new(cap: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(cap),
            bit_buf: 0,
            bit_len: 0,
        }
    }

    /// Write `count` LSB-first bits (used for headers & extra length/distance bits).
    fn write_bits_lsb(&mut self, val: u32, count: u8) {
        self.bit_buf |= val << self.bit_len;
        self.bit_len += count;
        while self.bit_len >= 8 {
            self.bytes.push((self.bit_buf & 0xff) as u8);
            self.bit_buf >>= 8;
            self.bit_len -= 8;
        }
    }

    /// Write `count` MSB-first Huffman code bits (bit-reversed into LSB-first stream per RFC 1951).
    fn write_huffman_msb(&mut self, code: u32, count: u8) {
        let mut rev = 0u32;
        for i in 0..count {
            if (code & (1 << (count - 1 - i))) != 0 {
                rev |= 1 << i;
            }
        }
        self.write_bits_lsb(rev, count);
    }

    fn write_fixed_litlen(&mut self, sym: u16) {
        match sym {
            0..=143 => self.write_huffman_msb(u32::from(sym) + 0x30, 8),
            144..=255 => self.write_huffman_msb(u32::from(sym - 144) + 0x190, 9),
            256..=279 => self.write_huffman_msb(u32::from(sym - 256), 7),
            280..=287 => self.write_huffman_msb(u32::from(sym - 280) + 0xc0, 8),
            _ => {}
        }
    }

    fn flush_to_byte(mut self) -> Vec<u8> {
        if self.bit_len > 0 {
            self.bytes.push((self.bit_buf & 0xff) as u8);
        }
        self.bytes
    }
}

/// Pure-Rust RFC 1950 + RFC 1951 fixed-Huffman LZ77 compressor (deterministic, zero deps).
fn encode_zlib_fixed_huffman(raw: &[u8]) -> Vec<u8> {
    const HASH_BITS: usize = 15;
    const HASH_SIZE: usize = 1 << HASH_BITS;
    const MAX_DIST: usize = 32_768;
    const MAX_MATCH: usize = 258;

    const LEN_BASES: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASES: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u8; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];

    let mut bw = BitWriter::new(raw.len() / 4 + 64);
    // Zlib header (CMF=0x78, FLG=0x01)
    bw.bytes.push(0x78);
    bw.bytes.push(0x01);

    // Final block (BFINAL=1), Fixed Huffman (BTYPE=01 -> LSB bits 1,0 -> value 0b01 = 1 in 2 bits)
    bw.write_bits_lsb(1, 1);
    bw.write_bits_lsb(1, 2);

    let mut head = vec![u32::MAX; HASH_SIZE];
    let hash3 = |buf: &[u8], pos: usize| -> usize {
        let a = usize::from(buf[pos]);
        let b = usize::from(buf[pos + 1]);
        let c = usize::from(buf[pos + 2]);
        ((a << 10) ^ (b << 5) ^ c) & (HASH_SIZE - 1)
    };

    let n = raw.len();
    let mut i = 0usize;
    while i < n {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;

        if i + 3 <= n {
            let h = hash3(raw, i);
            let prev = head[h];
            head[h] = i as u32;
            if prev != u32::MAX {
                let p = prev as usize;
                let dist = i - p;
                if dist > 0 && dist <= MAX_DIST {
                    let limit = MAX_MATCH.min(n - i);
                    let mut mlen = 0usize;
                    while mlen < limit && raw[p + mlen] == raw[i + mlen] {
                        mlen += 1;
                    }
                    if mlen >= 3 {
                        best_len = mlen;
                        best_dist = dist;
                    }
                }
            }
        }

        if best_len >= 3 {
            // Encode length symbol (257..=285)
            let len_u16 = best_len as u16;
            let mut lidx = 28usize;
            for k in 0..28 {
                if len_u16 < LEN_BASES[k + 1] {
                    lidx = k;
                    break;
                }
            }
            bw.write_fixed_litlen(257 + lidx as u16);
            if LEN_EXTRA[lidx] > 0 {
                bw.write_bits_lsb(u32::from(len_u16 - LEN_BASES[lidx]), LEN_EXTRA[lidx]);
            }

            // Encode distance symbol (5-bit fixed MSB-first code 0..=29)
            let dist_u16 = best_dist as u16;
            let mut didx = 29usize;
            for k in 0..29 {
                if dist_u16 < DIST_BASES[k + 1] {
                    didx = k;
                    break;
                }
            }
            bw.write_huffman_msb(didx as u32, 5);
            if DIST_EXTRA[didx] > 0 {
                bw.write_bits_lsb(u32::from(dist_u16 - DIST_BASES[didx]), DIST_EXTRA[didx]);
            }

            // Update hash slots along matched bytes for better compression on repetitive bands
            let step_end = (i + best_len).min(n.saturating_sub(2));
            for pos in (i + 1)..step_end {
                head[hash3(raw, pos)] = pos as u32;
            }
            i += best_len;
        } else {
            bw.write_fixed_litlen(u16::from(raw[i]));
            i += 1;
        }
    }

    // End-of-block symbol 256
    bw.write_fixed_litlen(256);
    let mut out = bw.flush_to_byte();
    let adler = adler32(raw);
    out.extend_from_slice(&adler.to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &b in data {
        s1 = (s1 + u32::from(b)) % MOD;
        s2 = (s2 + s1) % MOD;
    }
    (s2 << 16) | s1
}

fn write_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc: u32 = 0xffff_ffff;
    for &b in chunk_type.iter().chain(data.iter()) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

/// Crisp embedded 5x7 tabular pixel bitmap font (uppercase + digits + instrument punctuation).
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
        '3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x0E, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x1C],
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x06],
        ':' => [0x00, 0x06, 0x06, 0x00, 0x06, 0x06, 0x00],
        '/' => [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        '|' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        '=' => [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
        '%' => [0x19, 0x1A, 0x02, 0x04, 0x08, 0x0B, 0x13],
        '?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
        '[' => [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
        ']' => [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
        '&' => [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x08],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
        _ => [0x00; 7],
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{RenderConfig, render_ascii_preview, render_instrument, render_trace_svg};
    use crate::fixture::generate_canonical_v1;
    use crate::palette::PaletteKind;
    use crate::sha256::sha256_hex;

    #[test]
    fn headless_png_and_svg_renders_are_valid_compressed_and_deterministic() {
        let (spec, tl) = generate_canonical_v1().unwrap();
        let cfg = RenderConfig {
            width: 800,
            height: 600,
            palette: PaletteKind::RadioLight,
            freeze_at_ms: Some(12_000),
            cursor_freq_hz: Some(spec.hop_to_hz),
            ..RenderConfig::default()
        };

        let fb1 = render_instrument(&tl, cfg).unwrap();
        let fb2 = render_instrument(&tl, cfg).unwrap();
        let png1 = fb1.to_png_bytes();
        let png2 = fb2.to_png_bytes();

        // Valid PNG signature, meaningful LZ77 compression (< 400 KB vs 1.44 MB raw), bit-exact determinism.
        assert_eq!(&png1[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert!(
            png1.len() < 400_000,
            "expected compressed PNG, got {} bytes",
            png1.len()
        );
        assert_eq!(sha256_hex(&png1), sha256_hex(&png2));

        // Monochrome mode produces distinct valid compressed PNG.
        let mono_cfg = RenderConfig {
            palette: PaletteKind::Mono,
            ..cfg
        };
        let mono_png = render_instrument(&tl, mono_cfg).unwrap().to_png_bytes();
        assert_eq!(&mono_png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_ne!(sha256_hex(&png1), sha256_hex(&mono_png));

        // SVG & ASCII preview checks.
        let svg = render_trace_svg(&tl, cfg).unwrap();
        assert!(svg.starts_with("<svg ") && svg.contains("SYNTHETIC"));
        let ascii = render_ascii_preview(&tl, 48, 16, cfg.scale);
        assert!(ascii.contains("GAP"));
    }
}
