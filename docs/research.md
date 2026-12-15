# SeeFi research notes

[How Wi-Fi sensing works](how-wifi-sensing-works.md): what the radio measures, what lab demos showed, and what not to infer.

Design-stage only. No radio or motion sensing has been run. SeeFi is the working app title, not a cleared public name. The private repository currently uses the Roomwave slug; a Wi-Fi heatmap app already uses [Roomwave](https://apps.apple.com/au/app/roomwave/id6845715900), and [SeeFi](https://github.com/KuntaHu/SeeFi) has been used in unrelated software.

## What has been demonstrated

| Reference | What it shows | What it does not establish |
|---|---|---|
| [MIT Wi-Vi](https://dspace.mit.edu/entities/publication/082e1ad7-e008-4ba8-b573-37c6d7da7c8b), [RF-Pose](https://rfpose.csail.mit.edu/) | Specialized RF experiments detected motion and inferred poses through some walls. | Ordinary router logs, a phone, or a single SDR do not produce a camera view. These are estimates, not photons from the other room. |
| [DensePose From WiFi](https://arxiv.org/abs/2301.00250) | Research estimates body pose using Wi-Fi channel measurements and paired training data. | A lab result does not qualify unseen rooms, buildings, or different radio hardware. |
| [Espressif ESP-CSI](https://github.com/espressif/esp-csi), [ESPectre](https://github.com/adafruit/espectre) | Practical examples of compatible Wi-Fi chips exporting measurements and detecting motion. CSI means channel state information: how a known signal changed on its way to the receiver. | Product-level accuracy, room attribution, and stationary presence are separate tests. |
| [RuView](https://github.com/ruvnet/RuView) | Source reference for replay, adapter boundaries, and explicitly labelling simulation versus measured results. | A rendered skeleton is not proof of live sensing. Track the input source and model provenance behind each claim. |
| [IEEE 802.11bf-2025](https://standards.ieee.org/ieee/802.11bf/11574/) | Defines WLAN sensing support. | Does not imply that existing hardware or operating systems expose it. |

## First input: HackRF Pro

The [hardware documentation](https://hackrf.readthedocs.io/en/latest/hackrf_pro.html) describes raw I/Q reception and a half-duplex radio. The [official host tools](https://hackrf.readthedocs.io/en/stable/hackrf_tools.html) include a spectrum analyzer. Treat this as a receive-only spectrum input. A waterfall shows energy by frequency and time; it is neither CSI nor proof of motion. A sweep also does not observe every frequency simultaneously. Do not label unidentified bursts as Wi-Fi traffic, a person, or a specific device. If live ingest is later qualified, prefer the existing vendor output as an optional input over a USB binding or new firmware. No transmit path, packet content decoding, or live storage by default.

## Two experiments, not one promise

1. **Spectrum replay and display.** Show marked synthetic spectrum data first. Then accept a short local aggregate-only recording of an authorized bench test, with units, time gaps, time-axis order, source badge (synthetic/replay/live), and unknown/no-signal states. Verify a known peak and non-monotonic input; expose device disconnect or dropped data. No hardware required to run replay. Qualify Linux first; desktop and CLI use the same Rust core; macOS/Windows radio hosts are not promised by portable replay.
2. **Motion, only on a consented lab link.** Use a separate CSI input from compatible, owned radios. Start with deliberately labelled controlled sessions, including empty, still, fixture motion, and non-target changes. Freeze a simple signal-change baseline, keep complete runs/days together when splitting train and test, and report false alarms per hour, miss rate, latency and unknown rate. Compare against the simple baseline before adding a model. Scope off-session or out-of-zone activity as a privacy boundary: if it can influence results in a way we cannot bound, mark the setup unqualified. Stillness must not be labelled empty. No person identification, body-pose or vital-sign collection, hidden monitoring, remote dashboard, continuous background operation, or testing through shared/neighbor walls. A partition comparison, if ever approved, is exclusively inside the controlled lab using a non-person fixture.

Nothing is captured automatically. Visible start/stop, ephemeral live session, explicit retention for shareable aggregate experiment receipts only. No cloud, new recurring cost, or required dependency for the first CLI replay. Never treat “private repo” as permission to sense people.