//! Test of the CSI motion detectors on recordings published by others.
//!
//! **ESP32-S3 presence recordings** of AndrewDemsDS (2026, MIT license,
//! <https://github.com/AndrewDemsDS/esp32-wifi-csi-presence>): three rooms, one person, labelled
//! blocks of an empty room, a still person and a moving person, plus empty-room takes with
//! someone walking in the corridor outside. Frames arrive at 20 Hz. The `b5-lag-covariance`
//! detector was designed on these recordings, so its results here are not a test of it.
//!
//! **3DO** by Strohmayer and Kampel (2024, <https://doi.org/10.5281/zenodo.10925351>): one person
//! walking, sitting or lying behind a wall, and an empty room, on three days at about 100 Hz.
//! The scoring rule was fixed and published before SeeFi's authors opened this dataset.
//!
//! **Wallhack1.8k** by the same authors (2023, <https://doi.org/10.5281/zenodo.15147388>): one
//! person walking, in sight and behind a wall, with two antenna types. Same file format as 3DO.
//! Its scoring rule was also published first.
//!
//! Results describe these datasets and qualify nothing.

use std::fmt::Write as _;

use crate::csi::MotionVerdict;
use crate::csi_detectors::{
    BaselineKind, FrozenBaseline, WindowVerdict, calibrate_and_freeze, score_session,
};
use crate::csi_frame::{CsiFrame, CsiSession, CsiSessionLabel};
use crate::error::CoreError;
use crate::motion::{self, MotionDetector};
use crate::provenance::SourceKind;
use crate::units::{MonotonicNs, TimestampPair, TimestampProvenance};

/// The dataset's authors drop this much after and before each label change.
const TRIM_MS: (u64, u64) = (8_000, 3_000);

/// Ground truth of one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Truth {
    /// Nobody in the room.
    Empty,
    /// One person sitting or standing still.
    Still,
    /// One person walking.
    Moving,
    /// Nobody in the room, someone walking in the corridor.
    Corridor,
    /// One person sitting (3DO).
    Sitting,
    /// One person lying (3DO).
    Lying,
}

impl Truth {
    const ALL: [Self; 6] = [
        Self::Empty,
        Self::Corridor,
        Self::Still,
        Self::Sitting,
        Self::Lying,
        Self::Moving,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Still => "still person",
            Self::Moving => "moving person",
            Self::Corridor => "corridor traffic",
            Self::Sitting => "sitting person",
            Self::Lying => "lying person",
        }
    }
}

/// A run of frames with one label.
#[derive(Debug, Clone)]
pub struct Block {
    /// What was really happening.
    pub truth: Truth,
    session: CsiSession,
}

/// Parse `t_ms,rssi,label,a0,...,a63` rows into labelled blocks, with the block edges trimmed.
pub fn parse_blocks(name: &str, text: &str, corridor: bool) -> Result<Vec<Block>, CoreError> {
    let mut runs: Vec<(u32, Vec<(u64, CsiFrame)>)> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.starts_with("t_ms") {
            continue;
        }
        let cols = line
            .split(',')
            .map(|v| v.trim().parse::<i64>().ok())
            .collect::<Option<Vec<_>>>()
            .filter(|c| c.len() == 67 && c[0] >= 0 && (0..=2).contains(&c[2]))
            .ok_or_else(|| CoreError::Format(format!("{name}: expected 67 integer columns")))?;
        let t_ms = cols[0] as u64;
        // Only magnitudes were published; the detectors use nothing else.
        let frame = frame_at(
            MonotonicNs::from_ms(t_ms),
            cols[3..].iter().map(|&a| (a as f32, 0.0)).collect(),
        )?;
        let label = cols[2] as u32;
        match runs.last_mut().filter(|(l, _)| *l == label) {
            Some((_, frames)) => frames.push((t_ms, frame)),
            None => runs.push((label, vec![(t_ms, frame)])),
        }
    }
    let mut blocks = Vec::new();
    for (i, (label, frames)) in runs.into_iter().enumerate() {
        let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
            continue;
        };
        let (from, to) = (first.0 + TRIM_MS.0, last.0.saturating_sub(TRIM_MS.1));
        let truth = match label {
            0 if corridor => Truth::Corridor,
            0 => Truth::Empty,
            1 => Truth::Still,
            _ => Truth::Moving,
        };
        let frames: Vec<CsiFrame> = frames
            .into_iter()
            .filter(|(t, _)| (from..=to).contains(t))
            .map(|(_, f)| f)
            .collect();
        if !frames.is_empty() {
            blocks.push(Block {
                truth,
                session: session(format!("{name}#{i}"), truth, frames),
            });
        }
    }
    Ok(blocks)
}

fn frame_at(monotonic: MonotonicNs, carriers: Vec<(f32, f32)>) -> Result<CsiFrame, CoreError> {
    let timestamp = TimestampPair {
        monotonic,
        wall_utc: None,
        provenance: TimestampProvenance::DeviceClock,
    };
    CsiFrame::try_new(timestamp, carriers, None, None, 0, 20, None)
}

/// Cut a recording in two at half its duration.
#[must_use]
pub fn split_in_half(block: Block) -> [Block; 2] {
    let ns = |f: &CsiFrame| f.timestamp.monotonic.as_ns();
    let frames = block.session.frames;
    let middle = frames.first().zip(frames.last()).map_or(0, |(a, b)| {
        let half = ns(a) + (ns(b) - ns(a)) / 2;
        frames.partition_point(|f| ns(f) < half)
    });
    let (first, second) = frames.split_at(middle);
    [first, second].map(|f| Block {
        truth: block.truth,
        session: session(block.session.session_id.clone(), block.truth, f.to_vec()),
    })
}

fn session(session_id: String, truth: Truth, frames: Vec<CsiFrame>) -> CsiSession {
    CsiSession {
        session_id,
        day_index: 0,
        source: SourceKind::Replay,
        label: if truth == Truth::Moving {
            CsiSessionLabel::FixtureMotionRadial
        } else {
            CsiSessionLabel::QuietEmpty
        },
        motion_onset_ms: None,
        frames,
    }
}

/// Truth of a recording from its name: `b` empty, `w` or `ww` walking, `s` sitting, `l` lying.
fn truth_of_3do(name: &str) -> Option<Truth> {
    match name.as_bytes().first()? {
        b'b' => Some(Truth::Empty),
        b'w' => Some(Truth::Moving),
        b's' => Some(Truth::Sitting),
        b'l' => Some(Truth::Lying),
        _ => None,
    }
}

/// Parse one 3DO `csiposreg.csv` or one Wallhack1.8k recording.
///
/// Uses the `data` column, `[I,R,I,R,...]` per subcarrier, and keeps the 52 subcarriers of the
/// legacy training field that the dataset's authors use. Time comes from `local_timestamp` in
/// microseconds, a 32-bit counter that wraps and is written as a signed number. Without that column, frames are 10 ms apart.
///
/// A few frames were garbled on the way to the log. They are skipped, and their number is
/// returned. More than 1% is an error.
pub fn parse_3do(name: &str, text: &str) -> Result<(Block, usize), CoreError> {
    let bad = |what: &str| CoreError::Format(format!("{name}: {what}"));
    let truth = truth_of_3do(name).ok_or_else(|| bad("unknown kind of recording"))?;
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let header = split_csv(lines.next().ok_or_else(|| bad("empty file"))?);
    let column = |wanted: &str| header.iter().position(|h| h.trim() == wanted);
    let data = column("data").ok_or_else(|| bad("no data column"))?;
    let clock = column("local_timestamp");

    let rows: Vec<Vec<&str>> = lines.map(split_csv).collect();
    let row = |i: usize, what: &str| bad(&format!("row {}: {what}", i + 1));
    let clocks = rows
        .iter()
        .enumerate()
        .map(|(i, cols)| match clock {
            Some(c) => cols
                .get(c)
                .and_then(|v| clock_us(v))
                .ok_or_else(|| row(i, "bad local_timestamp")),
            None => Ok((i as u32).wrapping_mul(10_000)),
        })
        .collect::<Result<Vec<u32>, _>>()?;

    let mut frames = Vec::new();
    let (mut elapsed_us, mut previous) = (0u64, clocks.first().copied().unwrap_or(0));
    let mut damaged = 0usize;
    for (i, (cols, &now)) in rows.iter().zip(&clocks).enumerate() {
        // A clock that jumps for one row and then carries on as before was garbled.
        let far = |t: u32| t.wrapping_sub(previous) > MAX_CLOCK_STEP_US;
        if far(now) && clocks.get(i + 1).is_some_and(|&next| !far(next)) {
            damaged += 1;
            continue;
        }
        elapsed_us += u64::from(now.wrapping_sub(previous));
        previous = now;
        let list = cols.get(data).ok_or_else(|| row(i, "no data"))?;
        let samples: Result<Vec<f32>, _> = list
            .trim_matches(['[', ']'])
            .split(',')
            .map(|v| v.trim().parse::<i8>().map(f32::from))
            .collect();
        let Ok(samples) = samples else {
            damaged += 1;
            continue;
        };
        let carriers = (6..32)
            .chain(33..59)
            .map(|k| Some((*samples.get(2 * k)?, *samples.get(2 * k - 1)?)))
            .collect::<Option<_>>()
            .ok_or_else(|| row(i, "too few subcarriers"))?;
        frames.push(frame_at(MonotonicNs::new(elapsed_us * 1_000), carriers)?);
    }
    if frames.is_empty() || damaged * 100 > frames.len() {
        return Err(bad(&format!(
            "{} usable and {damaged} damaged frames",
            frames.len()
        )));
    }
    let block = Block {
        truth,
        session: session(name.to_owned(), truth, frames),
    };
    Ok((block, damaged))
}

/// Longest plausible step between two frames.
const MAX_CLOCK_STEP_US: u32 = 1_000_000;

/// The 32-bit counter is written as a signed number, so half of its range is negative.
fn clock_us(text: &str) -> Option<u32> {
    let v: i64 = text.trim().parse().ok()?;
    let signed = || i32::try_from(v).ok().map(i32::cast_unsigned);
    u32::try_from(v).ok().or_else(signed)
}

/// Split one CSV line. Commas inside double quotes do not separate columns.
fn split_csv(line: &str) -> Vec<&str> {
    let mut quoted = false;
    line.trim()
        .split(|c| {
            quoted ^= c == '"';
            c == ',' && !quoted
        })
        .map(|v| v.trim_matches('"'))
        .collect()
}

/// The detectors under test: the four of [`BaselineKind::ALL`], then the motion detector with one
/// threshold and with two.
pub const DETECTORS: usize = 6;

/// All detectors, calibrated on the same quiet recordings.
#[derive(Debug, Clone)]
pub struct DetectorSet {
    baselines: Vec<FrozenBaseline>,
    motion: MotionDetector,
}

impl DetectorSet {
    /// Calibrate on the empty blocks among `calibration`.
    pub fn calibrate(calibration: &[Block]) -> Result<Self, CoreError> {
        let quiet: Vec<&CsiSession> = calibration
            .iter()
            .filter(|b| b.truth == Truth::Empty)
            .map(|b| &b.session)
            .collect();
        let frames: Vec<&[CsiFrame]> = quiet.iter().map(|s| s.frames.as_slice()).collect();
        Ok(Self {
            baselines: BaselineKind::ALL
                .into_iter()
                .map(|kind| calibrate_and_freeze(kind, &quiet))
                .collect::<Result<_, _>>()?,
            motion: MotionDetector::calibrate(&frames)?,
        })
    }

    /// Replace the packet-rate floor (Hz) and gap limit (ms) of the first four detectors.
    /// The motion detector keeps its own rule.
    #[must_use]
    pub fn with_guard(mut self, rate_hz: f64, gap_ms: f64) -> Self {
        for b in &mut self.baselines {
            b.min_packet_rate_hz = rate_hz;
            b.max_gap_ms = gap_ms;
        }
        self
    }

    /// Score one block. Returns one tally per detector.
    #[must_use]
    pub fn score(&self, block: &Block) -> [Tally; DETECTORS] {
        let mut out = [Tally::default(); DETECTORS];
        for (tally, frozen) in out.iter_mut().zip(&self.baselines) {
            *tally = Tally::of(&score_session(frozen, &block.session));
        }
        let frames = &block.session.frames;
        out[DETECTORS - 2] = Tally::of(&self.motion.single_level().score(frames));
        out[DETECTORS - 1] = Tally::of(&self.motion.score(frames));
        out
    }
}

/// How one detector behaved during one kind of block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tally {
    /// Blocks scored.
    pub blocks: usize,
    /// Blocks with at least one alarm.
    pub alarmed_blocks: usize,
    /// Windows scored.
    pub windows: usize,
    /// Windows in alarm.
    pub alarms: usize,
    /// Windows where the detector abstained.
    pub unavailable: usize,
}

impl Tally {
    fn of(verdicts: &[WindowVerdict]) -> Self {
        let alarms = verdicts
            .iter()
            .filter(|v| matches!(v.verdict, MotionVerdict::ChangeDetected { .. }))
            .count();
        Self {
            blocks: 1,
            alarmed_blocks: usize::from(alarms > 0),
            windows: verdicts.len(),
            alarms,
            unavailable: verdicts
                .iter()
                .filter(|v| v.verdict.is_unavailable())
                .count(),
        }
    }

    fn add(&mut self, other: Self) {
        self.blocks += other.blocks;
        self.alarmed_blocks += other.alarmed_blocks;
        self.windows += other.windows;
        self.alarms += other.alarms;
        self.unavailable += other.unavailable;
    }

    /// Percentage of all windows in alarm. Unavailable windows count as not in alarm.
    #[must_use]
    pub fn alarm_percent(&self) -> f64 {
        100.0 * self.alarms as f64 / self.windows.max(1) as f64
    }
}

/// Results per detector and kind of block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tallies([[Tally; Truth::ALL.len()]; DETECTORS]);

impl Tallies {
    /// Add the scores of one block.
    pub fn add(&mut self, truth: Truth, scores: [Tally; DETECTORS]) {
        for (rows, score) in self.0.iter_mut().zip(scores) {
            for (_, tally) in Truth::ALL.iter().zip(rows).filter(|(t, _)| **t == truth) {
                tally.add(score);
            }
        }
    }

    /// Format as a text table.
    #[must_use]
    pub fn format(&self) -> String {
        let mut s = String::from(
            "  DETECTOR           TRUTH             BLOCKS WITH ALARM   TIME IN ALARM   UNAVAILABLE\n",
        );
        let ids = BaselineKind::ALL.iter().map(|k| k.id());
        for (id, rows) in ids
            .chain([motion::SINGLE_LEVEL_ID, motion::DETECTOR_ID])
            .zip(&self.0)
        {
            for (truth, t) in Truth::ALL.iter().zip(rows).filter(|(_, t)| t.blocks > 0) {
                let _ = writeln!(
                    s,
                    "  {id:<17}  {:<16}  {:>8}/{:<8}  {:>12.1}%  {:>11.1}%",
                    truth.name(),
                    t.alarmed_blocks,
                    t.blocks,
                    t.alarm_percent(),
                    100.0 * t.unavailable as f64 / t.windows.max(1) as f64
                );
            }
        }
        s
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// One minute per label at 20 Hz. Motion ripples the amplitudes; stillness only dithers.
    fn recording(labels: &[u32]) -> String {
        let mut s = String::from("t_ms,rssi,label,a0\n# board message\n");
        for (b, label) in labels.iter().enumerate() {
            for i in 0..1_200usize {
                let _ = write!(s, "{},-60,{label}", (b * 1_200 + i) * 50);
                for k in 0..64usize {
                    let ripple = if *label == 2 {
                        12.0 * (i as f64 * 0.7 + k as f64 * 0.3).sin()
                    } else {
                        ((i * 7 + k * 3) % 5 == 0) as u8 as f64
                    };
                    let _ = write!(s, ",{}", (25.0 + ripple).round() as i64);
                }
                s.push('\n');
            }
        }
        s
    }

    #[test]
    fn blocks_are_split_and_trimmed_and_bad_rows_are_refused() {
        let blocks = parse_blocks("s", &recording(&[0, 2]), false).unwrap();
        assert_eq!(
            blocks.iter().map(|b| b.truth).collect::<Vec<_>>(),
            [Truth::Empty, Truth::Moving]
        );
        // 59.95 s of frames minus 8 s and 3 s.
        assert_eq!(blocks[0].session.frames.len(), 980);
        let corridor = parse_blocks("e", &recording(&[0]), true).unwrap();
        assert_eq!(corridor[0].truth, Truth::Corridor);
        assert!(parse_blocks("x", "1,-60,0,5\n", false).is_err());
    }

    #[test]
    fn low_rate_recordings_stay_unavailable_unless_the_guard_is_lowered() {
        let cal = parse_blocks("cal", &recording(&[0]), false).unwrap();
        let test = parse_blocks("test", &recording(&[0, 2]), false).unwrap();
        let own = DetectorSet::calibrate(&cal).unwrap();
        let tally = |set: &DetectorSet| {
            let mut t = Tallies::default();
            test.iter().for_each(|b| t.add(b.truth, set.score(b)));
            t
        };
        let (empty, moving) = (0, Truth::ALL.len() - 1);
        let guarded = tally(&own);
        assert!(
            guarded.0[0]
                .iter()
                .all(|t| t.unavailable == t.windows && t.alarms == 0)
        );
        let lowered = tally(&own.with_guard(10.0, 500.0));
        assert_eq!(lowered.0[0][empty].alarmed_blocks, 0);
        let b1 = lowered.0[0][moving];
        assert_eq!((b1.alarmed_blocks, b1.blocks), (1, 1));
        // The motion detector accepts 20 Hz under its own rule.
        for motion in [4, 5] {
            assert_eq!(guarded.0[motion], lowered.0[motion]);
            assert_eq!(guarded.0[motion][empty].alarms, 0);
            assert!(guarded.0[motion][moving].alarm_percent() > 99.0);
        }
        assert!(lowered.format().contains("moving person"));
    }

    #[test]
    fn three_do_rows_give_amplitudes_and_a_clock_that_survives_wrapping() {
        let data = |v: i32| {
            let list: Vec<String> = (0..128).map(|i| (i % 7 + v).to_string()).collect();
            format!("\"[{}]\"", list.join(", "))
        };
        let near_wrap = u32::MAX - 4_999;
        let text = format!(
            "type,local_timestamp,data,class\nCSI,{near_wrap},{},1\nCSI,5000,{},1\n",
            data(0),
            data(1)
        );
        let (block, damaged) = parse_3do("w1", &text).unwrap();
        assert_eq!(damaged, 0);
        assert_eq!(block.truth, Truth::Moving);
        let frames = &block.session.frames;
        assert_eq!(frames[0].subcarriers().len(), 52);
        // Subcarrier 6: real part at index 12, imaginary part at index 11.
        assert_eq!(frames[0].subcarriers()[0], (5.0, 4.0));
        assert_eq!(frames[1].timestamp.monotonic.as_ns(), 10_000_000);
        let [a, b] = split_in_half(block.clone());
        assert_eq!((a.session.frames.len(), b.session.frames.len()), (1, 1));
        let signed = text.replace(&near_wrap.to_string(), "-5000");
        assert_eq!(parse_3do("w1", &signed).unwrap().0.session, block.session);
        let no_clock = text.replace("local_timestamp", "other");
        let (block, _) = parse_3do("b1", &no_clock).unwrap();
        assert_eq!(block.truth, Truth::Empty);
        assert_eq!(
            block.session.frames[1].timestamp.monotonic.as_ns(),
            10_000_000
        );
        // One garbled clock value in the middle.
        let long: String = (0..200)
            .map(|i| {
                format!(
                    "{},{}\n",
                    if i == 90 { 7 } else { 5_000_000 + i * 10_000 },
                    data(0)
                )
            })
            .collect();
        let (block, damaged) = parse_3do("s1", &format!("local_timestamp,data\n{long}")).unwrap();
        assert_eq!((damaged, block.session.frames.len()), (1, 199));
        let last = block.session.frames.last().unwrap();
        assert_eq!(last.timestamp.monotonic.as_ns(), 1_990_000_000);
        let many = |extra: &str| {
            let good = format!("\"[{}]\"\n", vec!["1"; 128].join(","));
            format!("data\n{}{extra}", good.repeat(200))
        };
        let garbled = "\"[1,1629]\"\n";
        assert_eq!(parse_3do("s1", &many(garbled)).unwrap().1, 1);
        assert!(parse_3do("s1", &many(&garbled.repeat(3))).is_err());
        assert!(parse_3do("x1", &text).is_err());
        assert!(parse_3do("w1", "data\n\"[1,2]\"\n").is_err());
        assert!(parse_3do("w1", "class\n1\n").is_err());
    }
}
