//! A mystery that teaches how to read a waterfall.
//!
//! "Who killed movie night?" plays on a synthetic recording of a home's 2.4 GHz band. The
//! player taps suspects in the picture. The jokes may exaggerate character, never physics: what
//! each device does on the air is true (docs/voice.md lists the sources).

use crate::error::CoreError;
use crate::fixture::{Pcg32, db_to_lin, lin_to_db};
use crate::provenance::SourceKind;
use crate::spectrum::{AcquisitionGap, BinSample, GapReason, SpectrumTimeline, SweepRow};
use crate::units::{
    CalibrationState, FrequencyRange, Hz, MonotonicNs, TimestampPair, TimestampProvenance,
};

const LOW_MHZ: f64 = 2_400.0;
const HIGH_MHZ: f64 = 2_488.0;
const BINS: usize = 704;
/// One sweep every half second.
const ROW_MS: u64 = 500;
const END_MS: u64 = 160_000;
/// The tape stops here until the first three suspects are questioned.
const BEFORE_MS: u64 = 84_000;
/// The oven starts, and the radio stops listening.
const OVEN_MS: u64 = 92_000;
const GAP_MS: (u64, u64) = (130_000, 144_000);
const NOISE_DB: f64 = -92.0;
/// Wi-Fi channel 11.
const ROUTER_MHZ: (f64, f64) = (2_452.5, 2_471.5);
/// Zigbee channel 26.
const BULB_MHZ: f64 = 2_480.0;

/// Something that can be tapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suspect {
    /// The Wi-Fi network that carries the movie.
    Router,
    /// A Bluetooth speaker, hopping.
    Speaker,
    /// A Zigbee light bulb.
    Bulb,
    /// The microwave oven.
    Oven,
    /// The time the radio did not listen.
    Gap,
    /// Nobody.
    Noise,
}

/// What moves the story on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// Tapping this suspect.
    Tap(Suspect),
    /// Pressing the button with this index.
    Button(usize),
}

/// One moment of the story.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scene {
    /// What the narrator says. Paragraphs are separated by line breaks.
    pub text: &'static str,
    /// Labels of the buttons, if any.
    pub buttons: &'static [&'static str],
    /// What moves the story on.
    pub need: Need,
    /// How far the recording has played, in milliseconds.
    pub until_ms: u64,
}

const fn talk(text: &'static str, button: &'static [&'static str], until_ms: u64) -> Scene {
    Scene {
        text,
        buttons: button,
        need: Need::Button(0),
        until_ms,
    }
}

const fn ask(text: &'static str, who: Suspect, until_ms: u64) -> Scene {
    Scene {
        text,
        buttons: &[],
        need: Need::Tap(who),
        until_ms,
    }
}

/// Each scene follows from the last by "but" or "therefore", never by "and then".
const SCENES: [Scene; 13] = [
    talk(
        "8:47 PM. The dragon was about to say something important. Then the movie froze.\n\
         Everyone looked at the router. Everyone always looks at the router.",
        &["Take the case"],
        BEFORE_MS,
    ),
    ask(
        "This is the 2.4 GHz band, the most crowded room in the house. Left to right is \
         frequency. New things arrive at the top. Brighter is louder.\n\
         Start with the usual suspect. Tap the wide block that carries the movie.",
        Suspect::Router,
        BEFORE_MS,
    ),
    talk(
        "The router. Twenty megahertz wide. Carries every movie in this house. Has never once \
         been thanked.\n\
         But it was working fine right up to 8:47. Therefore something got in its way.",
        &["Who else was there?"],
        BEFORE_MS,
    ),
    ask(
        "Something keeps twitching all over the left side. Tap one of the little dashes.",
        Suspect::Speaker,
        BEFORE_MS,
    ),
    talk(
        "The Bluetooth speaker. It changes channel up to 1,600 times a second. That isn't guilt. \
         That's just how it was raised.\n\
         But look where it never goes: near the router. It noticed the Wi-Fi and stays out of \
         its lane. Therefore it's not our killer. It's the most polite thing in this house.",
        &["Next suspect"],
        BEFORE_MS,
    ),
    ask(
        "But somebody on the far right keeps clearing their throat, every ten seconds. Tap them.",
        Suspect::Bulb,
        BEFORE_MS,
    ),
    talk(
        "The smart bulb. It is reporting to the house that it is off.\n\
         Nobody asked. It's a bulb. We can see that it's off.\n\
         But it's far too quiet, and too far from the movie. Therefore it was someone who isn't \
         here yet.",
        &["Roll the tape to 8:47"],
        BEFORE_MS,
    ),
    ask(
        "There. Something enormous walked in and sat down on the movie. Tap it.",
        Suspect::Oven,
        GAP_MS.0 - ROW_MS,
    ),
    talk(
        "The microwave. A metal box that heats soup with radio, on nearly the same frequency as \
         your Wi-Fi. The door keeps almost all of it inside.\n\
         Almost. And next to a router, almost is a lot.\n\
         But a microwave doesn't start itself.",
        &["So who started it?"],
        GAP_MS.0 - ROW_MS,
    ),
    Scene {
        text: "Somebody wanted popcorn. For the movie. Who was it?",
        buttons: &["The cat", "Me"],
        need: Need::Button(1),
        until_ms: GAP_MS.0 - ROW_MS,
    },
    ask(
        "For the record, radio can't show who pressed the button, and SeeFi will never say it \
         can. You are holding the bowl, though.\n\
         One loose end. Near the top there's a striped band. Tap it.",
        Suspect::Gap,
        END_MS,
    ),
    talk(
        "For 14 seconds the radio wasn't listening. Before that, the microwave was running. \
         After it, it wasn't. When did it stop?\n\
         Somewhere in there. That's the whole answer. SeeFi draws a hole where it has a hole. \
         Don't trust a tool that fills it in.",
        &["Close the case"],
        END_MS,
    ),
    talk(
        "Case closed. The microwave did it. You helped.\n\
         The fix is real: put the TV on 5 GHz Wi-Fi. The microwave can't follow it there.\n\
         This case was staged with synthetic signals. Your house is probably worse.",
        &["Play it again"],
        END_MS,
    ),
];

/// The case and how far the player is.
#[derive(Debug, Clone)]
pub struct Case {
    scene: usize,
    misses: usize,
    /// Moments and frequencies at which the speaker was heard, in milliseconds and megahertz.
    hops: Vec<(u64, f64)>,
}

/// Loudness of the oven at `mhz`, in dB above the noise. It peaks near 2,457 MHz.
fn oven_db(mhz: f64) -> f64 {
    let side = if mhz < 2_457.0 { 15.0 } else { 9.0 };
    50.0 - 14.0 * ((mhz - 2_457.0) / side).powi(2)
}

/// Whether the movie is being sent at `ms`. Video arrives in bites, with pauses between them.
fn sending(ms: u64, chance: f64) -> bool {
    if (OVEN_MS..GAP_MS.0).contains(&ms) {
        chance < 0.22
    } else {
        ms % 9_000 < 5_000 || chance < 0.12
    }
}

impl Case {
    /// Start the case, with its recording.
    pub fn open() -> Result<(Self, SpectrumTimeline), CoreError> {
        let mhz = |v: f64| Hz::from_hz((v * 1e6) as u64);
        let range = FrequencyRange::try_new(mhz(LOW_MHZ), mhz(HIGH_MHZ))?;
        let step = (HIGH_MHZ - LOW_MHZ) / BINS as f64;
        let calibration = CalibrationState::Uncalibrated;
        let mut timeline = SpectrumTimeline::new(SourceKind::Synthetic, calibration.clone());
        let mut dice = Pcg32::new(0x0CA5_E001, 47);
        let mut hops = Vec::new();
        for ms in (0..=END_MS).step_by(ROW_MS as usize) {
            if ms == GAP_MS.0 {
                timeline.push_gap(AcquisitionGap::try_new(
                    MonotonicNs::from_ms(GAP_MS.0),
                    MonotonicNs::from_ms(GAP_MS.1),
                    GapReason::IntentionalFixture,
                )?);
            }
            if (GAP_MS.0..GAP_MS.1).contains(&ms) {
                continue;
            }
            // Hops that this sweep happened to catch. The speaker avoids channels in use.
            let mut heard = [0.0; 3];
            for hop in &mut heard {
                *hop = 2_402.0 + (dice.next_f64_open0() * 46.0).floor();
                hops.push((ms, *hop));
            }
            let movie = sending(ms, dice.next_f64_open0());
            let bulb = ms % 10_000 == 3_000;
            let oven = (OVEN_MS..GAP_MS.0).contains(&ms);
            // An oven sends during half of each 16.7 ms mains cycle. A sweep takes about 40 ms,
            // so it catches the oven on and off as it moves up the band.
            let phase = dice.next_f64_open0();
            let wobble = 4.0 * (dice.next_f64_open0() - 0.5);
            let mut bins = Vec::with_capacity(BINS);
            for b in 0..BINS {
                let f = LOW_MHZ + (b as f64 + 0.5) * step;
                let mut signal = 0.0;
                let edge = (f - ROUTER_MHZ.0).min(ROUTER_MHZ.1 - f);
                if movie && edge > -1.0 {
                    // Data makes every subcarrier flicker. The edges of the block are soft.
                    let flicker = 10.0 * dice.next_f64_open0().log10();
                    let rolloff = 14.0 * (0.6 - edge).max(0.0);
                    signal += db_to_lin(NOISE_DB + 35.0 + flicker.max(-9.0) - rolloff);
                }
                for hop in heard {
                    signal += db_to_lin(NOISE_DB + 27.0 - 40.0 * (f - hop).powi(2));
                }
                if bulb {
                    signal += db_to_lin(NOISE_DB + 32.0 - 16.0 * (f - BULB_MHZ).powi(2));
                }
                let sweep = b as f64 / BINS as f64 * 40.0 / 16.7 + phase;
                if oven && sweep.fract() < 0.5 {
                    signal += db_to_lin(NOISE_DB + oven_db(f + wobble));
                }
                let power = dice.sample_averaged_bin_power(db_to_lin(NOISE_DB), signal, 10);
                bins.push(BinSample::try_value(lin_to_db(power))?);
            }
            let row = SweepRow::try_new(
                TimestampPair {
                    monotonic: MonotonicNs::from_ms(ms),
                    wall_utc: None,
                    provenance: TimestampProvenance::SyntheticDeterministic,
                },
                range,
                Hz::from_hz((step * 1e6) as u64),
                &calibration,
                None,
                bins,
            )?;
            timeline.push_sweep(row)?;
        }
        let case = Self {
            scene: 0,
            misses: 0,
            hops,
        };
        Ok((case, timeline))
    }

    /// The current scene.
    #[must_use]
    pub fn scene(&self) -> &'static Scene {
        &SCENES[self.scene.min(SCENES.len() - 1)]
    }

    /// Who is at this frequency and moment, with some room for fingers.
    #[must_use]
    pub fn who(&self, hz: u64, ms: u64) -> Suspect {
        let mhz = hz as f64 / 1e6;
        if (GAP_MS.0..GAP_MS.1).contains(&ms) {
            Suspect::Gap
        } else if (OVEN_MS..GAP_MS.0).contains(&ms) && (2_430.0..2_474.0).contains(&mhz) {
            Suspect::Oven
        } else if (ROUTER_MHZ.0 - 1.0..ROUTER_MHZ.1 + 1.0).contains(&mhz) {
            Suspect::Router
        } else if (mhz - BULB_MHZ).abs() < 3.5 {
            Suspect::Bulb
        } else if self
            .hops
            .iter()
            .any(|(t, f)| t.abs_diff(ms) <= 1_500 && (f - mhz).abs() <= 2.5)
        {
            Suspect::Speaker
        } else {
            Suspect::Noise
        }
    }

    /// The player tapped `who`. Returns what the narrator says when that was not the answer.
    pub fn tap(&mut self, who: Suspect) -> Option<&'static str> {
        let Need::Tap(wanted) = self.scene().need else {
            return None;
        };
        if who == wanted {
            self.advance();
            return None;
        }
        self.misses += 1;
        Some(match who {
            Suspect::Router => "That's the router. Leave it alone. It's had a night.",
            Suspect::Speaker => "That's the speaker, twitching.",
            Suspect::Bulb => "That's the bulb. Still off. Still telling everyone.",
            Suspect::Oven => "That's the microwave. It isn't sorry.",
            Suspect::Gap => "That's a gap. The radio wasn't listening. We'll get to it.",
            Suspect::Noise => match self.misses % 3 {
                1 => "That's nothing. Really. This is what nothing looks like.",
                2 => "Still nothing. You have an eye for it.",
                _ => "Noise. It's everywhere and it has no opinions.",
            },
        })
    }

    /// The player pressed a button. Returns what the narrator says when that was not the answer.
    pub fn press(&mut self, button: usize) -> Option<&'static str> {
        match self.scene().need {
            Need::Button(right) if right == button => {
                self.advance();
                None
            }
            Need::Button(_) => Some(
                "The cat can't reach the buttons. The cat would also like a lawyer. Try again.",
            ),
            Need::Tap(_) => None,
        }
    }

    /// Point out the answer, for players who cannot see or tap it. Returns its frequency.
    pub fn give_up(&mut self) -> Option<u64> {
        let Need::Tap(wanted) = self.scene().need else {
            return None;
        };
        self.advance();
        let mhz = match wanted {
            Suspect::Router => 2_462.0,
            Suspect::Speaker => self.hops.first().map_or(2_420.0, |h| h.1),
            Suspect::Bulb => BULB_MHZ,
            Suspect::Oven => 2_457.0,
            Suspect::Gap | Suspect::Noise => return None,
        };
        Some((mhz * 1e6) as u64)
    }

    fn advance(&mut self) {
        self.misses = 0;
        self.scene = (self.scene + 1) % SCENES.len();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::spectrum::TimelineEntry;

    #[test]
    fn the_case_can_be_solved_and_starts_over() {
        let (mut case, _) = Case::open().unwrap();
        let start = case.scene().text;
        let mut last = 0;
        for _ in 0..SCENES.len() {
            let scene = case.scene();
            assert!(scene.until_ms >= last, "the tape only runs forward");
            last = scene.until_ms;
            match scene.need {
                Need::Tap(who) => {
                    let wrong = if who == Suspect::Bulb {
                        Suspect::Router
                    } else {
                        Suspect::Bulb
                    };
                    assert!(case.tap(wrong).is_some());
                    assert_eq!(case.scene().text, scene.text);
                    assert_eq!(case.press(0), None);
                    assert_eq!(case.tap(who), None);
                }
                Need::Button(right) => {
                    assert!(case.press(right + 1).is_some() && right < scene.buttons.len());
                    assert_eq!(case.tap(Suspect::Oven), None);
                    assert_eq!(case.press(right), None);
                }
            }
        }
        assert_eq!(case.scene().text, start);
        assert_eq!(case.give_up(), None);
        case.press(0);
        assert_eq!(case.give_up(), Some(2_462_000_000));
    }

    /// Everyone must be on the air where the story says they are, and be visible by then.
    #[test]
    fn every_suspect_is_in_the_picture() {
        let (case, timeline) = Case::open().unwrap();
        let level = |mhz: f64, ms: std::ops::Range<u64>| {
            let bin = ((mhz - LOW_MHZ) / (HIGH_MHZ - LOW_MHZ) * BINS as f64) as usize;
            let mut best = f32::MIN;
            for e in timeline.entries() {
                if let TimelineEntry::Sweep(row) = e
                    && ms.contains(&(row.timestamp().monotonic.as_ns() / 1_000_000))
                {
                    best = best.max(row.bins()[bin].as_finite_db().unwrap());
                }
            }
            best
        };
        assert!(level(2_462.0, 0..BEFORE_MS) > -62.0);
        assert!(level(2_480.0, 0..BEFORE_MS) > -72.0);
        assert!(level(2_485.0, 0..END_MS) < -84.0, "a quiet corner");
        assert!(level(2_440.0, 0..BEFORE_MS) < -60.0);
        assert!(level(2_457.0, OVEN_MS..GAP_MS.0) > -48.0);
        assert!(level(2_457.0, GAP_MS.1..END_MS) < -52.0, "the oven stopped");
        assert!(case.hops.iter().all(|h| h.1 < ROUTER_MHZ.0 - 2.0));

        let hz = |mhz: f64| (mhz * 1e6) as u64;
        assert_eq!(case.who(hz(2_462.0), 10_000), Suspect::Router);
        assert_eq!(case.who(hz(2_462.0), 100_000), Suspect::Oven);
        assert_eq!(case.who(hz(2_480.0), 100_000), Suspect::Bulb);
        assert_eq!(case.who(hz(2_410.0), 135_000), Suspect::Gap);
        assert_eq!(case.who(hz(2_486.0), 10_000), Suspect::Noise);
        let (ms, mhz) = case.hops[10];
        assert_eq!(case.who(hz(mhz), ms), Suspect::Speaker);
    }
}
