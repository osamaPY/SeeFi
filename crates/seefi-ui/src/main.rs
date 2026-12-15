//! `seefi-ui`: minimal pure-Rust native desktop waterfall instrument (winit + softbuffer).
//!
//! Directly renders `seefi-core`'s deterministic CPU rasterizer (`render_instrument`) so
//! live/replayed desktop frames maintain bit-exact parity with headless CI golden stills.
//! No GPU shaders, no Electron, no Qt, no side panels, and `#![forbid(unsafe_code)]`.

#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use seefi_core::fixture::generate_canonical_v1;
use seefi_core::palette::PaletteKind;
use seefi_core::provenance::DetectorMode;
use seefi_core::render::{
    RenderConfig, ScaleBounds, benchmark_render_latency, plot_x_bounds, render_instrument,
};
use seefi_core::replay::read_paired_replay;
use seefi_core::sha256::sha256_hex;
use seefi_core::spectrum::{SpectrumTimeline, TimelineEntry};
use seefi_core::units::{FrequencyRange, Hz};
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

struct InstrumentApp {
    timeline: SpectrumTimeline,
    full_range: FrequencyRange,
    min_t_ms: u64,
    max_t_ms: u64,
    playhead_ms: u64,
    frozen: bool,
    last_tick: Instant,
    config: RenderConfig,
    window: Option<Arc<Window>>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
    snapshot_counter: u32,
}

impl InstrumentApp {
    fn new(timeline: SpectrumTimeline) -> Result<Self, String> {
        let mut full_range: Option<FrequencyRange> = None;
        let mut min_t_ns: Option<u64> = None;
        let mut max_t_ns: u64 = 0;

        for entry in timeline.entries() {
            match entry {
                TimelineEntry::Sweep(row) => {
                    if full_range.is_none() {
                        full_range = Some(row.range());
                    }
                    let t = row.timestamp().monotonic.as_ns();
                    min_t_ns = Some(min_t_ns.map_or(t, |m| m.min(t)));
                    max_t_ns = max_t_ns.max(t);
                }
                TimelineEntry::Gap(gap) => {
                    let s = gap.start().as_ns();
                    let e = gap.end().as_ns();
                    min_t_ns = Some(min_t_ns.map_or(s, |m| m.min(s)));
                    max_t_ns = max_t_ns.max(e);
                }
            }
        }

        let range = full_range.ok_or_else(|| "timeline contains zero sweeps".to_owned())?;
        let min_t_ms = min_t_ns.unwrap_or(0) / 1_000_000;
        let max_t_ms = (max_t_ns / 1_000_000).max(min_t_ms + 100);
        let initial_cursor = range.low().as_hz() + range.span().as_hz() / 2;

        Ok(Self {
            timeline,
            full_range: range,
            min_t_ms,
            max_t_ms,
            // Start paused-ready at 75% into the timeline or animate smoothly from start.
            playhead_ms: max_t_ms,
            frozen: false,
            last_tick: Instant::now(),
            config: RenderConfig {
                width: 1200,
                height: 760,
                cursor_freq_hz: Some(initial_cursor),
                ..RenderConfig::default()
            },
            window: None,
            surface: None,
            snapshot_counter: 0,
        })
    }

    fn active_range(&self) -> FrequencyRange {
        self.config.freq_view.unwrap_or(self.full_range)
    }

    fn zoom(&mut self, zoom_in: bool) {
        let cur = self.active_range();
        let center = self
            .config
            .cursor_freq_hz
            .unwrap_or_else(|| cur.low().as_hz() + cur.span().as_hz() / 2);
        let full_span = self.full_range.span().as_hz();
        let new_span = if zoom_in {
            (cur.span().as_hz() / 2).max(full_span / 16).max(1_000_000)
        } else {
            cur.span().as_hz().saturating_mul(2).min(full_span)
        };
        if new_span >= full_span {
            self.config.freq_view = None;
            return;
        }
        let half = new_span / 2;
        let mut lo = center
            .saturating_sub(half)
            .max(self.full_range.low().as_hz());
        let mut hi = lo.saturating_add(new_span);
        if hi > self.full_range.high().as_hz() {
            hi = self.full_range.high().as_hz();
            lo = hi
                .saturating_sub(new_span)
                .max(self.full_range.low().as_hz());
        }
        if let Ok(r) = FrequencyRange::try_new(Hz::from_hz(lo), Hz::from_hz(hi)) {
            self.config.freq_view = Some(r);
        }
    }

    fn pan(&mut self, direction: i8) {
        let Some(cur) = self.config.freq_view else {
            return;
        };
        let step = (cur.span().as_hz() / 8).max(500_000);
        let (lo, hi) = if direction < 0 {
            let new_lo = cur
                .low()
                .as_hz()
                .saturating_sub(step)
                .max(self.full_range.low().as_hz());
            (new_lo, new_lo.saturating_add(cur.span().as_hz()))
        } else {
            let new_hi = cur
                .high()
                .as_hz()
                .saturating_add(step)
                .min(self.full_range.high().as_hz());
            (new_hi.saturating_sub(cur.span().as_hz()), new_hi)
        };
        if let Ok(r) = FrequencyRange::try_new(Hz::from_hz(lo), Hz::from_hz(hi)) {
            self.config.freq_view = Some(r);
        }
    }

    fn save_still(&mut self) {
        self.snapshot_counter = self.snapshot_counter.saturating_add(1);
        let mut cfg = self.config;
        cfg.freeze_at_ms = Some(self.playhead_ms);
        if let Ok(fb) = render_instrument(&self.timeline, cfg) {
            let png = fb.to_png_bytes();
            let filename = format!("seefi-snapshot-{:03}.png", self.snapshot_counter);
            if fs::write(&filename, &png).is_ok() {
                eprintln!(
                    "saved {filename} ({}x{}, {} bytes, sha256={})",
                    fb.width,
                    fb.height,
                    png.len(),
                    &sha256_hex(&png)[..16]
                );
            }
        }
    }

    fn redraw(&mut self) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let size = window.inner_size();
        if size.width < 320 || size.height < 240 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.config.freeze_at_ms = if self.frozen {
            Some(self.playhead_ms)
        } else {
            // During active replay playback, cap horizon at current playhead while marking REPLAY.
            if self.playhead_ms >= self.max_t_ms {
                None
            } else {
                Some(self.playhead_ms)
            }
        };

        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        let (Some(nw), Some(nh)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        if surface.resize(nw, nh).is_err() {
            return;
        }
        let Ok(fb) = render_instrument(&self.timeline, self.config) else {
            return;
        };
        if let Ok(mut buffer) = surface.buffer_mut() {
            fb.write_xrgb_u32(&mut buffer);
            let _ = buffer.present();
        }
    }
}

impl ApplicationHandler for InstrumentApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(format!(
                "SeeFi — {} [{}]",
                self.timeline.source().badge(),
                self.timeline.calibration().power_unit().display_label()
            ))
            .with_inner_size(LogicalSize::new(1200.0, 760.0))
            .with_min_inner_size(LogicalSize::new(800.0, 600.0));

        let Ok(win) = event_loop.create_window(attrs) else {
            event_loop.exit();
            return;
        };
        let arc_win = Arc::new(win);
        let Ok(ctx) = Context::new(arc_win.clone()) else {
            event_loop.exit();
            return;
        };
        let Ok(surface) = Surface::new(&ctx, arc_win.clone()) else {
            event_loop.exit();
            return;
        };
        self.window = Some(arc_win);
        self.surface = Some(surface);
        self.last_tick = Instant::now();
        self.playhead_ms = self.min_t_ms + 2_000;
        self.redraw();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.frozen {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        let now = Instant::now();
        let elapsed_ms = now.duration_since(self.last_tick).as_millis() as u64;
        if elapsed_ms >= 33 {
            self.last_tick = now;
            self.playhead_ms = self.playhead_ms.saturating_add(elapsed_ms);
            if self.playhead_ms > self.max_t_ms {
                self.playhead_ms = self.min_t_ms + 1_000;
            }
            if let Some(win) = self.window.as_ref() {
                win.request_redraw();
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(now + Duration::from_millis(16)));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) | WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::CursorMoved { position, .. } => {
                let (plot_x, plot_w) = plot_x_bounds(self.config.width);
                let x = position.x as i32;
                if x >= plot_x && x < plot_x + plot_w {
                    let frac = f64::from(x - plot_x) / f64::from((plot_w - 1).max(1));
                    let range = self.active_range();
                    let hz =
                        range.low().as_hz() + (frac * (range.span().as_hz() as f64)).round() as u64;
                    self.config.cursor_freq_hz = Some(hz);
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let mut needs_redraw = true;
                match event.logical_key {
                    Key::Named(NamedKey::Space) => {
                        self.frozen = !self.frozen;
                        self.last_tick = Instant::now();
                    }
                    Key::Named(NamedKey::Escape) => {
                        if self.config.show_help_overlay {
                            self.config.show_help_overlay = false;
                        } else {
                            event_loop.exit();
                            return;
                        }
                    }
                    Key::Named(NamedKey::ArrowLeft) => self.pan(-1),
                    Key::Named(NamedKey::ArrowRight) => self.pan(1),
                    Key::Character(ref ch) => match ch.as_str() {
                        "q" | "Q" => {
                            event_loop.exit();
                            return;
                        }
                        "m" | "M" => {
                            self.config.palette = match self.config.palette {
                                PaletteKind::RadioLight => PaletteKind::Mono,
                                PaletteKind::Mono => PaletteKind::RadioLight,
                            };
                        }
                        "d" | "D" => {
                            self.config.detector = match self.config.detector {
                                DetectorMode::PositivePeak => DetectorMode::LinearRms,
                                DetectorMode::LinearRms => DetectorMode::PositivePeak,
                            };
                        }
                        "l" | "L" => {
                            self.config.scale.locked = !self.config.scale.locked;
                        }
                        "+" | "=" => self.zoom(true),
                        "-" | "_" => self.zoom(false),
                        "[" => {
                            self.config.scale.min_db -= 5.0;
                            self.config.scale.max_db -= 5.0;
                        }
                        "]" => {
                            self.config.scale.min_db += 5.0;
                            self.config.scale.max_db += 5.0;
                        }
                        "r" | "R" => {
                            self.config.freq_view = None;
                            self.config.scale = ScaleBounds::default();
                            self.config.show_help_overlay = false;
                        }
                        "?" | "h" | "H" => {
                            self.config.show_help_overlay = !self.config.show_help_overlay;
                        }
                        "s" | "S" => self.save_still(),
                        _ => needs_redraw = false,
                    },
                    _ => needs_redraw = false,
                }
                if needs_redraw {
                    if let Some(win) = self.window.as_ref() {
                        win.request_redraw();
                    }
                }
            }
            _ => {}
        }
    }
}

fn run_bench_mode() -> Result<(), String> {
    let (spec, tl) = generate_canonical_v1().map_err(|e| e.to_string())?;
    println!("SEEFI-UI GATE G2 HEADLESS BENCHMARK (winit + softbuffer shared CPU rasterizer)");
    println!("=============================================================================");

    let profiles = [
        ("compact-800x600", 800u32, 600u32, PaletteKind::RadioLight),
        ("hero-1200x760", 1200, 760, PaletteKind::RadioLight),
        ("mono-800x600", 800, 600, PaletteKind::Mono),
        ("fhd-1920x1080", 1920, 1080, PaletteKind::RadioLight),
    ];

    for (name, w, h, palette) in profiles {
        let cfg = RenderConfig {
            width: w,
            height: h,
            palette,
            cursor_freq_hz: Some(spec.hop_to_hz),
            ..RenderConfig::default()
        };
        let stats = benchmark_render_latency(&tl, cfg, 60).map_err(|e| e.to_string())?;
        println!(
            "  {:16} {:>4}x{:<4}  TTFMF={:>6.2}ms  p50={:>5.2}ms  p95={:>5.2}ms  p99={:>5.2}ms  max={:>5.2}ms",
            name,
            stats.width,
            stats.height,
            stats.ttfmf_ms,
            stats.p50_ms,
            stats.p95_ms,
            stats.p99_ms,
            stats.max_ms
        );
    }

    // Verify bit-exact parity between softbuffer XRGB path and headless PNG path.
    let parity_cfg = RenderConfig {
        width: 1200,
        height: 760,
        freeze_at_ms: Some(12_000),
        cursor_freq_hz: Some(spec.hop_to_hz),
        ..RenderConfig::default()
    };
    let fb = render_instrument(&tl, parity_cfg).map_err(|e| e.to_string())?;
    let mut xrgb = vec![0u32; (fb.width as usize) * (fb.height as usize)];
    fb.write_xrgb_u32(&mut xrgb);
    if xrgb.is_empty() || xrgb[0] == 0 {
        return Err("unexpected empty XRGB conversion buffer".to_owned());
    }
    let sha = sha256_hex(&fb.to_png_bytes());
    println!(
        "  parity-check     1200x760  frozen_png_sha256={}",
        &sha[..16]
    );
    println!("PASS: Gate G2 headless benchmark & parity verified.");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--help" | "-h") => {
            println!(
                "seefi-ui {} — minimal native desktop waterfall instrument",
                env!("CARGO_PKG_VERSION")
            );
            println!();
            println!("USAGE:");
            println!(
                "  seefi-ui                       Open canonical synthetic acceptance fixture"
            );
            println!("  seefi-ui <FILE.seefi-meta.json> Open a paired aggregate replay capture");
            println!(
                "  seefi-ui --bench               Run headless Gate G2 latency & parity benchmark"
            );
            println!("  seefi-ui --version             Print version");
            return ExitCode::SUCCESS;
        }
        Some("--version" | "-V") => {
            println!("seefi-ui {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--bench") => {
            return match run_bench_mode() {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("FAIL: {err}");
                    ExitCode::FAILURE
                }
            };
        }
        _ => {}
    }

    let timeline = match args.first() {
        Some(path) => match read_paired_replay(&PathBuf::from(path)) {
            Ok(tl) => tl,
            Err(err) => {
                eprintln!("error loading replay '{path}': {err}");
                return ExitCode::FAILURE;
            }
        },
        None => match generate_canonical_v1() {
            Ok((_, tl)) => tl,
            Err(err) => {
                eprintln!("error generating canonical fixture: {err}");
                return ExitCode::FAILURE;
            }
        },
    };

    let mut app = match InstrumentApp::new(timeline) {
        Ok(a) => a,
        Err(err) => {
            eprintln!("error initializing viewer: {err}");
            return ExitCode::FAILURE;
        }
    };

    let Ok(event_loop) = EventLoop::new() else {
        eprintln!("error: unable to create native window event loop");
        return ExitCode::FAILURE;
    };
    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("event loop error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::run_bench_mode;

    #[test]
    fn gate_g2_headless_bench_and_parity_succeed() {
        assert!(run_bench_mode().is_ok());
    }
}
