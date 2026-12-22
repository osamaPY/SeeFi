# Field evidence: SeeFi on real radio measurements

Every other result in this repository comes from signals SeeFi generated for itself. This page is different. It runs SeeFi's solver and motion detectors on measurements of real people in real rooms that other researchers recorded and published.

**These results do not qualify any hardware or room.** The recordings are replays made with other people's equipment, and each dataset is small.

| Question | Answer |
|---|---|
| Can the RTI solver find a real person from radio loss alone? | Yes. With 20 readings averaged, single people were placed within 0.10–0.35 m. With two or three people the error rose to about 0.5–0.7 m. |
| Does the uncertainty ring hold the true position? | With 20 readings averaged: for one person, yes; for several people, not dependably. Overall it held 58–81%. The ring is no longer called a 90% ring. |
| Do the motion detectors catch real motion? | Not reliably. The best one alarmed in 5 of 9 motion blocks. On synthetic data all four catch every radial motion. |

## 1. Finding people with radio tomography

**Data.** [UWB RTI Experimental Dataset](https://doi.org/10.5281/zenodo.22887255) by Hyo-Jun Park and Byung-Jun Jang (2026, CC BY 4.0), published with [their paper](https://www.mdpi.com/1424-8220/26/24/7957). Four transmitters and four receivers face each other across a 3 m square, giving 16 links. There is one empty-room calibration (100 frames) and six scenes of one to three people standing at surveyed positions (200 frames each).

**Method.** SeeFi's default path width, smoothness and regularization were used on 10 cm pixels. They were not tuned on this data. Hotspots are taken strongest first, at most one per person, and paired with the true positions so that the total distance is smallest.

| Signal | Readings averaged | People located | RMSE | Inside ring | Empty-room images with a false hotspot |
|---|---:|---:|---:|---:|---:|
| Total power (RSS) | 1 | 75.2% | 0.87 m | 72% | 0 of 100 |
| Total power (RSS) | 20 | 100% | 0.58 m | 58% | 0 of 5 |
| First path only | 1 | 85.7% | 0.86 m | 76% | 0 of 100 |
| First path only | 20 | 100% | 0.45 m | 81% | 0 of 5 |

**What this changed in SeeFi**

- **False hotspots.** With the old fixed threshold, 89 of 100 single-reading images of the *empty* room showed a hotspot. SeeFi now measures each link's noise during calibration and sets the threshold from it. The count fell to 0 of 100.
  This has a real cost, because weak detections are now rejected too:

  | Signal | Readings averaged | Located: old → new | RMSE: old → new |
  |---|---:|---:|---:|
  | Total power | 1 | 100% → 75.2% | 0.61 → 0.87 m |
  | Total power | 20 | 100% → 100% | 0.48 → 0.58 m |
  | First path | 1 | 99.9% → 85.7% | 0.54 → 0.86 m |
  | First path | 20 | 100% → 100% | 0.43 → 0.45 m |

  The old solver drew hotspots almost all the time, so part of its high score comes from guesses that happened to land near someone. SeeFi accepts the loss because a hotspot in an empty room is the worse error.
- **Averaging.** Live RTI used only the newest report from each link. It now averages the last second.
- **The ring.** A ring derived from noise alone covered 93% of simulated targets but only 5–18% of real people, because real error comes mostly from the simple radio model and not from noise. SeeFi therefore keeps its older, wider ring and adds the noise to it. That ring still misses when several people are present.

**Limits.** There are only six arrangements of people, so 200 frames of one scene are not 200 independent tests. The radios are ultra-wideband, not Wi-Fi. SeeFi was told how many people to look for when scoring, and it drew about one extra hotspot per image in most averaged scenes.

## 2. Detecting motion with Wi-Fi CSI

**Data.** [ESP32-S3 presence recordings](https://github.com/AndrewDemsDS/esp32-wifi-csi-presence) by AndrewDemsDS (2026, MIT). One person, three rooms, labelled blocks of about a minute each: empty, still and moving, plus three empty-room takes with someone walking in the corridor.

**Method.** In each room the detectors were calibrated on the empty blocks of the first half of the sessions, frozen, and scored on the rest. Block edges were trimmed as the authors recommend.

**With SeeFi's own rules, the answer is "unavailable" for every window.** The recordings run at 20 frames per second and SeeFi requires 100, because slower sampling can alias brisk motion. The table shows what happens when that guard is lowered to 10 per second for this experiment.

| Detector | Moving person: blocks with an alarm | Moving: time in alarm | Empty room | Corridor traffic | Still person |
|---|---:|---:|---:|---:|---:|
| `b1-espectre-mvs` | 5 of 9 | 23.5% | 1 of 9 | 0 of 3 | 1 of 9 |
| `b2-rmt-eigen` | 0 of 9 | 0.0% | 0 of 9 | 2 of 3 | 1 of 9 |
| `b3-widetect-acf` | 4 of 9 | 5.6% | 0 of 9 | 2 of 3 | 1 of 9 |
| `b4-cusum-glrt` | 3 of 9 | 30.3% | 1 of 9 | 2 of 3 | 1 of 9 |

**What this means.** Thresholds that look perfect on synthetic data are too high for real rooms, and three of the four detectors react to someone in the corridor. The detectors have **not** been retuned on this data. Any improvement must be tested on recordings that were not used to design it.

A quiet result never means that a room is empty: in 8 of 9 blocks each detector raised no alarm while a person sat still.

**Limits.** Nine blocks per class, one person, and a frame rate below what the detectors were designed for. The recordings hold amplitudes rounded down to whole numbers.

## 3. A new motion detector: plan for a sealed test

The results above led to a fifth detector, `b5-lag-covariance` ([source](../crates/seefi-core/src/motion.rs)). **This section was written and published before the test data was opened.** Results will be added below it, whatever they are.

**Detector, now frozen.** Divide each frame by its own strength, average into 50 ms steps, and look at 4 s windows every 0.5 s. The score is the covariance between readings 50 ms apart minus the covariance between readings 100 ms apart, summed over all subcarriers. The threshold is the median quiet score plus 8 robust standard deviations (1.4826 × the median absolute deviation). A window with readings in fewer than 60% of its steps is unavailable.

**Design data.** It was designed on the recordings of section 2, so its score there is not a test. With the same split it alarmed in 9 of 9 moving blocks and 2 of 9 empty ones. It was in alarm for 67.8% of all moving time, and unavailable for another 30.7% because some recordings lose too many frames.

**Test data.** [3DO](https://doi.org/10.5281/zenodo.10925351) by Strohmayer and Kampel (2024): one person walking, sitting or lying behind a wall, and an empty room, on three days at about 100 frames per second. Only its description and its authors' loading code were read when this plan was written.

**Scoring rule**

1. Truth comes from the recording's name: `b` empty, `w` walking, `s` sitting, `l` lying.
2. Primary analysis: calibrate every detector on `b1` of a day, then score all other recordings of that day.
3. Secondary analysis: calibrate on `b1` of day one only, then score the same recordings on all three days.
4. The measure is the share of windows in alarm. Unavailable windows count as not in alarm and are also listed.
5. The four older detectors are scored with their own 100 Hz guard and with it lowered to 10 Hz.
6. **Goal: in the primary analysis, `b5-lag-covariance` is in alarm for at least 80% of walking time and at most 5% of empty time.**
7. After opening the data, only errors in reading the file format may be fixed. The detector and this rule stay as they are.

## Reproduce

The datasets are not copied into this repository. Fetch the exact versions used here, then run:

```sh
git clone https://github.com/hyojun01/UWB-RTI-Experimental-Dataset
git -C UWB-RTI-Experimental-Dataset checkout 2f06d14559bba98efd839a905786aaf1083ad246
seefi field-rti UWB-RTI-Experimental-Dataset --metric rss --average 20
seefi field-rti UWB-RTI-Experimental-Dataset --metric first-path --average 20

git clone https://github.com/AndrewDemsDS/esp32-wifi-csi-presence
git -C esp32-wifi-csi-presence checkout 6e861818bdbf032a8ac4552259d6173aadca2989
seefi field-csi esp32-wifi-csi-presence
```

`field-rti` also prints the results of the old fixed threshold for comparison.

See also: [CSI offline verification](csi-offline-verification.md) · [Hardware guide](hardware-mesh-guide.md) · [Roadmap](roadmap.md)
