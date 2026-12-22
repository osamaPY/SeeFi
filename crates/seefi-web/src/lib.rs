//! SeeFi in a browser.
//!
//! [`Viewer`] holds one recording and draws it with the same code as the desktop app. The
//! functions in [`exports`] make it available to the page in `page.html`. Nothing here can reach
//! the network or the disk: the page hands over the bytes of files the user picked.

use seefi_core::case_file::Case;
use seefi_core::error::CoreError;
use seefi_core::fixture::generate_canonical_v1;
use seefi_core::hackrf_sweep::{HackRfSweepImportConfig, import_hackrf_sweep_csv};
use seefi_core::palette::PaletteKind;
use seefi_core::render::{
    FrameBuffer, RenderConfig, ScaleBounds, plot_x_bounds, render_instrument, waterfall_y_bounds,
};
use seefi_core::render3d::OrbitCamera;
use seefi_core::replay::decode_paired_replay;
use seefi_core::rtl_power::import_rtl_power_csv;
use seefi_core::scene_terrain::{Terrain3DConfig, render_terrain_3d_with};
use seefi_core::sigmf::{SigmfConfig, import_sigmf};
use seefi_core::spectrum::{SpectrumTimeline, TimelineEntry};
use seefi_core::summary::WindowSummary;
use seefi_core::units::{FrequencyRange, Hz};

/// Narrowest frequency span that can be shown, in bins.
const MIN_BINS: u64 = 16;

/// A file picked by the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedFile {
    /// File name without a path.
    pub name: String,
    /// Contents.
    pub bytes: Vec<u8>,
}

/// One open recording and how it is shown.
pub struct Viewer {
    timeline: SpectrumTimeline,
    summary: WindowSummary,
    full: FrequencyRange,
    view: (u64, u64),
    bin_hz: u64,
    span_ms: (u64, u64),
    at_ms: u64,
    cursor_hz: Option<u64>,
    camera: OrbitCamera,
    /// Level scale, the same for every moment, so that colors do not change during playback.
    scale: ScaleBounds,
}

/// Which picture to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// Trace and waterfall.
    Waterfall,
    /// 3D landscape.
    Landscape,
}

impl Viewer {
    /// The built-in synthetic recording.
    pub fn example() -> Result<Self, CoreError> {
        let mut viewer = Self::new(generate_canonical_v1()?.1)?;
        viewer.scale = ScaleBounds::default();
        Ok(viewer)
    }

    /// The recording of "Who killed movie night?" and the case itself.
    pub fn case() -> Result<(Self, Case), CoreError> {
        let (case, timeline) = Case::open()?;
        let mut viewer = Self::new(timeline)?;
        viewer.scale = ScaleBounds::default();
        Ok((viewer, case))
    }

    /// Frequency and moment at a point of the waterfall, if the point is inside it.
    #[must_use]
    pub fn spot(&self, (x, y): (f64, f64), width: u32, height: u32) -> Option<(u64, u64)> {
        let share = |v: f64, (start, length): (i32, i32)| {
            let s = (v - f64::from(start)) / f64::from(length);
            (0.0..1.0).contains(&s).then_some(s)
        };
        let across = share(x, plot_x_bounds(width))?;
        let down = share(y, waterfall_y_bounds(height))?;
        let hz = self.view.0 + (across * (self.view.1 - self.view.0) as f64) as u64;
        // The newest moment is at the top.
        let shown = self.at_ms.saturating_sub(self.span_ms.0);
        Some((hz, self.at_ms - (down * shown as f64) as u64))
    }

    /// Open the files the user picked. Formats are recognized by name, then by content.
    pub fn open(files: &[PickedFile]) -> Result<Self, CoreError> {
        let ending = |e: &str| {
            let mut found = files.iter().filter(|f| f.name.to_lowercase().ends_with(e));
            found.next()
        };
        let need = |e: &str, pair: &str| {
            ending(e).ok_or_else(|| {
                CoreError::Format(format!("pick the {pair} file together with the {e} file"))
            })
        };
        let text = |f: &PickedFile| {
            String::from_utf8(f.bytes.clone())
                .map_err(|_| CoreError::Format(format!("{} is not a text file", f.name)))
        };
        if ending(".seefi-meta.json").is_some() || ending(".seefi-bin").is_some() {
            let meta = need(".seefi-meta.json", ".seefi-bin")?;
            let data = need(".seefi-bin", ".seefi-meta.json")?;
            return Self::new(decode_paired_replay(&text(meta)?, &data.bytes)?.1);
        }
        if ending(".sigmf-meta").is_some() || ending(".sigmf-data").is_some() {
            let meta = need(".sigmf-meta", ".sigmf-data")?;
            let data = need(".sigmf-data", ".sigmf-meta")?;
            let len = data.bytes.len() as u64;
            let config = SigmfConfig::default();
            return Self::new(import_sigmf(&text(meta)?, data.bytes.as_slice(), len, config)?.0);
        }
        let [file] = files else {
            return Err(CoreError::Format(
                "pick one recording at a time (two files for SeeFi and SigMF recordings)"
                    .to_owned(),
            ));
        };
        let csv = text(file)?;
        // Both tools write date, time, low, high, step, count, levels. hackrf_sweep always steps
        // in blocks of whole megahertz with a microsecond clock; rtl_power has whole seconds.
        let micros = csv.lines().find(|l| !l.trim().is_empty()).is_some_and(|l| {
            let time = l.split(',').nth(1).unwrap_or_default();
            time.contains('.')
        });
        let timeline = if micros {
            import_hackrf_sweep_csv(&csv, HackRfSweepImportConfig::default())?.0
        } else {
            import_rtl_power_csv(&csv)
                .map_err(|e| {
                    CoreError::Format(format!(
                        "{} does not look like a hackrf_sweep or rtl_power scan ({e})",
                        file.name
                    ))
                })?
                .0
        };
        Self::new(timeline)
    }

    fn new(timeline: SpectrumTimeline) -> Result<Self, CoreError> {
        let mut first = None;
        let (mut start, mut end) = (u64::MAX, 0);
        for entry in timeline.entries() {
            let (a, b) = match entry {
                TimelineEntry::Sweep(row) => {
                    first.get_or_insert((row.range(), row.bin_width().as_hz()));
                    let t = row.timestamp().monotonic.as_ns();
                    (t, t)
                }
                TimelineEntry::Gap(gap) => (gap.start().as_ns(), gap.end().as_ns()),
            };
            start = start.min(a / 1_000_000);
            end = end.max(b / 1_000_000);
        }
        let (full, bin_hz) =
            first.ok_or_else(|| CoreError::Format("the recording has no sweeps".to_owned()))?;
        let end = end.max(start + 100);
        let sweeps: Vec<_> = timeline
            .entries()
            .iter()
            .filter_map(|e| match e {
                TimelineEntry::Sweep(row) => Some(row),
                TimelineEntry::Gap(_) => None,
            })
            .collect();
        let scale = ScaleBounds {
            locked: true,
            ..ScaleBounds::default().fitted_to(&sweeps)
        };
        Ok(Self {
            summary: WindowSummary::from_timeline(&timeline),
            timeline,
            full,
            view: (full.low().as_hz(), full.high().as_hz()),
            bin_hz: bin_hz.max(1),
            span_ms: (start, end),
            at_ms: end,
            cursor_hz: None,
            camera: Terrain3DConfig::default().camera,
            scale,
        })
    }

    /// First and last moment of the recording, in milliseconds.
    #[must_use]
    pub const fn span_ms(&self) -> (u64, u64) {
        self.span_ms
    }

    /// Show the recording up to this moment.
    pub fn seek(&mut self, ms: u64) {
        self.at_ms = ms.clamp(self.span_ms.0 + 100, self.span_ms.1);
    }

    /// Zoom by `factor` (below 1 zooms in) around a point given as a share of the visible span.
    pub fn zoom(&mut self, factor: f64, around: f64) {
        let (full_lo, full_hi) = (self.full.low().as_hz(), self.full.high().as_hz());
        let full = full_hi - full_lo;
        let (lo, hi) = self.view;
        let span = (hi - lo) as f64;
        let around = around.clamp(0.0, 1.0);
        let smallest = (self.bin_hz * MIN_BINS).min(full) as f64;
        let new = (span * factor).clamp(smallest, full as f64);
        let start = lo as f64 + around * (span - new);
        self.place(start, new);
    }

    /// Move by a share of the visible span.
    pub fn pan(&mut self, share: f64) {
        let span = (self.view.1 - self.view.0) as f64;
        self.place(self.view.0 as f64 + share * span, span);
    }

    fn place(&mut self, start: f64, span: f64) {
        let (lo, hi) = (self.full.low().as_hz(), self.full.high().as_hz());
        let span = (span.round() as u64).clamp(1, hi - lo);
        let start = (start.max(lo as f64).round() as u64).min(hi - span);
        self.view = (start, start + span);
    }

    /// Put the cursor at a pixel column of an image `width` pixels wide, or remove it.
    pub fn cursor(&mut self, x: Option<f64>, width: u32) {
        let (left, plot) = plot_x_bounds(width);
        self.cursor_hz = x
            .map(|x| (x - f64::from(left)) / f64::from(plot))
            .filter(|s| (0.0..1.0).contains(s))
            .map(|s| self.view.0 + (s * (self.view.1 - self.view.0) as f64) as u64);
    }

    /// Show the whole recording from the usual angle.
    pub fn reset(&mut self) {
        self.zoom(1e9, 0.5);
        self.camera = Terrain3DConfig::default().camera;
    }

    /// Turn the landscape, in degrees, and change its distance by a factor.
    pub fn orbit(&mut self, yaw: f32, pitch: f32, distance: f32) {
        let c = &mut self.camera;
        c.yaw_deg = (c.yaw_deg + yaw) % 360.0;
        c.pitch_deg = (c.pitch_deg + pitch).clamp(8.0, 82.0);
        c.distance = (c.distance * distance).clamp(4.0, 30.0);
    }

    /// Draw the current view.
    pub fn draw(
        &self,
        view: View,
        width: u32,
        height: u32,
        mono: bool,
    ) -> Result<FrameBuffer, CoreError> {
        let palette = if mono {
            PaletteKind::Mono
        } else {
            PaletteKind::RadioLight
        };
        let part = (self.at_ms < self.span_ms.1).then_some(self.at_ms);
        match view {
            View::Waterfall => {
                let zoomed =
                    FrequencyRange::try_new(Hz::from_hz(self.view.0), Hz::from_hz(self.view.1))?;
                let config = RenderConfig {
                    width,
                    height,
                    palette,
                    scale: self.scale,
                    playhead_ms: part,
                    cursor_freq_hz: self.cursor_hz,
                    freq_view: (zoomed != self.full).then_some(zoomed),
                    ..RenderConfig::default()
                };
                render_instrument(&self.timeline, config)
            }
            View::Landscape => {
                // Step back on tall screens, or the sides of the scene are cut off.
                let mut camera = self.camera;
                camera.distance *= (1.7 * height as f32 / width as f32).clamp(1.0, 2.2);
                let config = Terrain3DConfig {
                    width,
                    height,
                    palette,
                    scale: self.scale,
                    camera,
                    freeze_at_ms: part,
                    ..Terrain3DConfig::default()
                };
                render_terrain_3d_with(&self.timeline, &self.summary, config)
            }
        }
    }

    /// The whole recording described in text.
    #[must_use]
    pub fn describe(&self) -> String {
        self.summary.format_tabular()
    }
}

/// Functions the page calls. State lives in one thread-local, because a page has one thread.
#[allow(unsafe_code)]
pub mod exports {
    use super::{PickedFile, View, Viewer};
    use seefi_core::case_file::Case;
    use seefi_core::error::CoreError;
    use seefi_core::fixture::generate_canonical_v1;
    use seefi_core::render::{RenderConfig, render_instrument};
    use seefi_core::sha256::sha256_hex;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Page {
        input: Vec<u8>,
        files: Vec<PickedFile>,
        viewer: Option<Viewer>,
        case: Option<Case>,
        /// Last text result: a description, a digest or an error.
        text: String,
        rgba: Vec<u8>,
    }

    thread_local! {
        static PAGE: RefCell<Page> = RefCell::default();
    }

    /// Run `f`, keep its text, and return 1 for success or 0 for an error.
    fn run(f: impl FnOnce(&mut Page) -> Result<String, CoreError>) -> u32 {
        PAGE.with_borrow_mut(|p| {
            let result = f(p);
            let ok = u32::from(result.is_ok());
            p.text = result.unwrap_or_else(|e| e.to_string());
            ok
        })
    }

    fn viewer(p: &mut Page) -> Result<&mut Viewer, CoreError> {
        p.viewer
            .as_mut()
            .ok_or_else(|| CoreError::Format("no recording is open".to_owned()))
    }

    fn change(f: impl FnOnce(&mut Viewer)) {
        PAGE.with_borrow_mut(|p| p.viewer.as_mut().map(f));
    }

    /// Make room for `len` bytes and return where to write them.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_input(len: usize) -> *mut u8 {
        PAGE.with_borrow_mut(|p| {
            p.input = vec![0; len];
            p.input.as_mut_ptr()
        })
    }

    /// Take the input as one picked file: `name_len` bytes of name, then its contents.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_add_file(name_len: usize) -> u32 {
        run(|p| {
            let mut name = std::mem::take(&mut p.input);
            if name_len > name.len() {
                return Err(CoreError::Format("file name is incomplete".to_owned()));
            }
            let bytes = name.split_off(name_len);
            let name = String::from_utf8_lossy(&name).into_owned();
            p.files.push(PickedFile { name, bytes });
            Ok(String::new())
        })
    }

    /// Open the files added since the last call. On an error the open recording stays open.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_open() -> u32 {
        run(|p| {
            let files = std::mem::take(&mut p.files);
            let viewer = Viewer::open(&files)?;
            let text = viewer.describe();
            p.viewer = Some(viewer);
            Ok(text)
        })
    }

    /// Open the built-in synthetic recording.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_example() -> u32 {
        run(|p| {
            let viewer = Viewer::example()?;
            let text = viewer.describe();
            p.viewer = Some(viewer);
            Ok(text)
        })
    }

    /// The buttons of a scene on the first line, then what the narrator says.
    fn told(case: &Case) -> String {
        let scene = case.scene();
        format!("{}\n{}", scene.buttons.join("|"), scene.text)
    }

    /// Run one move in the case. Returns 2 with the next scene as text, 1 with a remark, or 0.
    fn play(f: impl FnOnce(&mut Case, &mut Viewer) -> Option<&'static str>) -> u32 {
        PAGE.with_borrow_mut(|p| {
            let (Some(case), Some(viewer)) = (&mut p.case, &mut p.viewer) else {
                return 0;
            };
            let remark = f(case, viewer);
            p.text = remark.map_or_else(|| told(case), str::to_owned);
            2 - u32::from(remark.is_some())
        })
    }

    /// Open "Who killed movie night?". The text is its first scene.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_case_start() -> u32 {
        run(|p| {
            let (viewer, case) = Viewer::case()?;
            let text = told(&case);
            p.viewer = Some(viewer);
            p.case = Some(case);
            Ok(text)
        })
    }

    /// Tap the image, which is `width` by `height` pixels. Returns as [`play`] does. A tap outside
    /// the waterfall does nothing.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_case_tap(x: f64, y: f64, width: u32, height: u32) -> u32 {
        let spot = PAGE.with_borrow(|p| p.viewer.as_ref()?.spot((x, y), width, height));
        let Some((hz, ms)) = spot else {
            return 0;
        };
        play(|case, viewer| {
            viewer.cursor_hz = None;
            case.tap(case.who(hz, ms))
        })
    }

    /// Press a button of the current scene.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_case_press(button: u32) -> u32 {
        play(|case, viewer| {
            viewer.cursor_hz = None;
            case.press(button as usize)
        })
    }

    /// Point out the answer with the cursor and go on.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_case_give_up() -> u32 {
        play(|case, viewer| {
            viewer.cursor_hz = case.give_up();
            None
        })
    }

    /// How far the recording may play in this scene, in milliseconds.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_case_until_ms() -> f64 {
        PAGE.with_borrow(|p| p.case.as_ref().map_or(0.0, |c| c.scene().until_ms as f64))
    }

    /// Text description of the open recording.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_describe() -> u32 {
        run(|p| Ok(viewer(p)?.describe()))
    }

    /// Draw into the image buffer as RGBA.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_draw(landscape: u32, width: u32, height: u32, mono: u32) -> u32 {
        run(|p| {
            let view = if landscape == 0 {
                View::Waterfall
            } else {
                View::Landscape
            };
            let fb = viewer(p)?.draw(view, width, height, mono != 0)?;
            p.rgba.clear();
            p.rgba.extend(
                fb.rgb
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .flat_map(|c| [c[0], c[1], c[2], 255]),
            );
            Ok(String::new())
        })
    }

    /// Digest of the reference image that every platform must reproduce, for the parity test.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_reference_digest() -> u32 {
        run(|_| {
            let (spec, timeline) = generate_canonical_v1()?;
            let config = RenderConfig {
                freeze_at_ms: Some(12_000),
                cursor_freq_hz: Some(spec.hop_to_hz),
                ..RenderConfig::default()
            };
            let png = render_instrument(&timeline, config)?.to_png_bytes();
            Ok(sha256_hex(&png))
        })
    }

    /// Where the image is.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_image() -> *const u8 {
        PAGE.with_borrow(|p| p.rgba.as_ptr())
    }

    /// Where the last text result is.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_text() -> *const u8 {
        PAGE.with_borrow(|p| p.text.as_ptr())
    }

    /// Length of the last text result in bytes.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_text_len() -> usize {
        PAGE.with_borrow(|p| p.text.len())
    }

    /// Start of the recording in milliseconds.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_start_ms() -> f64 {
        PAGE.with_borrow(|p| p.viewer.as_ref().map_or(0.0, |v| v.span_ms().0 as f64))
    }

    /// End of the recording in milliseconds.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_end_ms() -> f64 {
        PAGE.with_borrow(|p| p.viewer.as_ref().map_or(0.0, |v| v.span_ms().1 as f64))
    }

    /// See [`Viewer::seek`].
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_seek(ms: f64) {
        change(|v| v.seek(ms.max(0.0) as u64));
    }

    /// See [`Viewer::zoom`].
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_zoom(factor: f64, around: f64) {
        if factor.is_finite() && around.is_finite() {
            change(|v| v.zoom(factor, around));
        }
    }

    /// See [`Viewer::pan`].
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_pan(share: f64) {
        if share.is_finite() {
            change(|v| v.pan(share));
        }
    }

    /// See [`Viewer::cursor`]. A negative `x` removes the cursor.
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_cursor(x: f64, width: u32) {
        change(|v| v.cursor((x >= 0.0).then_some(x), width));
    }

    /// See [`Viewer::reset`].
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_reset() {
        change(Viewer::reset);
    }

    /// See [`Viewer::orbit`].
    #[unsafe(no_mangle)]
    pub extern "C" fn seefi_orbit(yaw: f32, pitch: f32, distance: f32) {
        if yaw.is_finite() && pitch.is_finite() && distance.is_finite() {
            change(|v| v.orbit(yaw, pitch, distance));
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn file(name: &str, bytes: &[u8]) -> PickedFile {
        PickedFile {
            name: name.to_owned(),
            bytes: bytes.to_vec(),
        }
    }

    #[test]
    fn both_sweep_tools_are_told_apart() {
        let hackrf = "2026-01-01, 12:00:00.000000, 2400000000, 2405000000, 1000000.00, 20, -70, -71, -72, -73, -74\n\
                      2026-01-01, 12:00:00.100000, 2400000000, 2405000000, 1000000.00, 20, -70, -71, -72, -73, -74\n";
        let rtl = "2026-01-01, 12:00:00, 100000000, 100500000, 100000.00, 20, -30, -31, -32, -33, -34\n\
                   2026-01-01, 12:00:10, 100000000, 100500000, 100000.00, 20, -30, -31, -32, -33, -34\n";
        let low = |csv: &str| {
            let v = Viewer::open(&[file("scan.csv", csv.as_bytes())]).unwrap();
            v.full.low().as_hz()
        };
        let strong = Viewer::open(&[file("scan.csv", rtl.as_bytes())]).unwrap();
        assert!(strong.scale.max_db > -30.0 && strong.scale.locked);
        // Importers move the edges by up to one bin.
        assert!((2_400..=2_401).contains(&(low(hackrf) / 1_000_000)));
        assert!((99..=100).contains(&(low(rtl) / 1_000_000)));
    }

    #[test]
    fn missing_partners_and_unknown_files_are_explained() {
        let error = |files: &[PickedFile]| Viewer::open(files).err().unwrap().to_string();
        assert!(error(&[file("a.sigmf-meta", b"{}")]).contains(".sigmf-data"));
        assert!(error(&[file("a.seefi-bin", b"")]).contains(".seefi-meta.json"));
        assert!(error(&[file("photo.jpg", &[0xFF, 0xD8, 0xFF])]).contains("not a text file"));
        assert!(error(&[]).contains("one recording"));
        assert!(error(&[file("notes.txt", b"hello")]).contains("does not look like"));
    }

    /// Plays the case through the picture: finds a pixel for each suspect and taps it.
    #[test]
    fn the_case_can_be_solved_by_tapping() {
        use seefi_core::case_file::Need;
        let (mut v, mut case) = Viewer::case().unwrap();
        let (width, height) = (520, 700);
        let mut taps = 0;
        for _ in 0..13 {
            let scene = case.scene();
            v.seek(scene.until_ms);
            match scene.need {
                Need::Button(b) => assert_eq!(case.press(b), None),
                Need::Tap(who) => {
                    let hits = (0..height)
                        .step_by(4)
                        .flat_map(|y| (0..width).step_by(4).map(move |x| (x, y)))
                        .filter(|&(x, y)| {
                            v.spot((f64::from(x), f64::from(y)), width, height)
                                .is_some_and(|(hz, ms)| case.who(hz, ms) == who)
                        })
                        .count();
                    // Big enough to hit with a finger.
                    assert!(hits >= 100, "{who:?} has {hits} spots");
                    assert_eq!(case.tap(who), None);
                    taps += 1;
                }
            }
        }
        assert_eq!(taps, 5);
        assert_eq!(v.spot((5.0, 300.0), width, height), None);
        assert_eq!(v.spot((300.0, 20.0), width, height), None);
    }

    #[test]
    fn zoom_pan_and_seek_stay_inside_the_recording() {
        let mut v = Viewer::example().unwrap();
        let full = v.view;
        v.zoom(0.5, 0.25);
        assert_eq!(v.view.1 - v.view.0, (full.1 - full.0) / 2);
        v.pan(-10.0);
        assert_eq!(v.view.0, full.0);
        v.pan(10.0);
        assert_eq!(v.view.1, full.1);
        v.zoom(0.0, 0.5);
        assert_eq!(v.view.1 - v.view.0, 16 * 78_125);
        assert!(v.draw(View::Waterfall, 360, 640, false).is_ok());
        v.orbit(50.0, 5.0, 2.0);
        let usual = Viewer::example().unwrap().camera.yaw_deg;
        assert_ne!(v.camera.yaw_deg, usual);
        v.reset();
        assert_eq!(v.view, full);
        assert_eq!(v.camera.yaw_deg, usual);
        v.seek(u64::MAX);
        assert_eq!(v.at_ms, v.span_ms.1);
        v.seek(0);
        assert!(v.draw(View::Landscape, 360, 640, true).is_ok());
    }
}
