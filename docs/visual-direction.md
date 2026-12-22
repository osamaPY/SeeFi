# SeeFi visual direction

How SeeFi looks. [How SeeFi talks](voice.md) covers the words.

**A room in radio light.** The data is the spectacle. Make a tool someone would leave open while tuning a radio because it is both gorgeous and easy to read. Think charcoal anodized aluminum, warm white type, a deep blue field and narrow amber highlights. Not glowing cards over a stock radar, not a cyberpunk dashboard, and no fake 3D silhouette.

## One signature screen first

Give the spectrum waterfall most of the window. Frequency runs left to right; new samples arrive at the top and older ones fall away. Put a narrow aligned frequency trace above it so a viewer can read both the current peak and its recent history without hunting. An aligned cursor marks the same frequency in both and reveals a compact readout of frequency, timestamp and level. Provide one obvious live/freeze control and one compact status strip for source, quality, units and gaps; make keyboard capture/replay controls visible in help, not across the chart.

The opening moment: a narrow signal threads down through a quiet noise floor. When it changes frequency the trace moves and the waterfall keeps the old trail. Press Space to hold the frame and compare the two frequencies. A true blank band with labeled time shows a missing acquisition window; it does not mean the radio was quiet. Keep generated textures, idle animation, arbitrary smoothing and motion trails out of the plot when they would invent samples.

## Art and honesty

- Treat the plot as the brightest object. Use a sequential luminance ramp from near-black navy through teal to warm ivory/amber, an understated grid, tabular numbers, and short labels. Keep a high-contrast grayscale option. Peaks and unknown states must be distinguishable in monochrome and not rely on hue alone. No gimmicky scan lines over data.
- Keep scale and legend tied to values; explicit auto-scale shows its bounds and can be locked for A/B. A tuned unitless/dBFS-like level is not absolute dBm unless calibrated and documented. Pin the displayed time range when paused. Show what was resampled or clipped. A changed gain, old sample, missing timestamp, uncertain clock or lost device is visible, not smoothed away.
- Clearly label **Synthetic**, **Replay**, and **Live** using words. Never use synthetic data as evidence of a sensor. Later, only if #1 earns it, keep motion results in a separate synchronized strip with text labels and confidence/quality; do not lay simulated bodies on the spectrum or show a map without location evidence.
- Make the image sharp on high-DPI displays, legible at a compact 800 × 600 window, and fully operable paused or with reduced motion. Capture/replay does not require an audio cue. Do not obscure the plot with a side panel at narrow sizes. Keep color, scaling and toolbar consistent on tested platforms.

## Acceptance: make the quality visible

Use a single offline synthetic fixture containing a steady narrowband signal, a known hop, nearby bursts, a weak visible signal, and a deliberate gap. Deliver a short matched capture and two stills: one inviting hero view and one paused at a hop/gap with the exact readout. Add compact/high-contrast views. Ship a labelled trace and nonvisual textual summary from the same samples. A reviewer should correctly point to the hop, distinguish the weak signal from the gap, and find the freeze control without instruction. Compare before/after at identical fixture, scale and window size. Measure first meaningful frame, redraw tail latency under sustained replay, and zoom responsiveness on the named host; report tradeoffs rather than selecting prettier screenshots alone.

Start with the simplest native rendering approach that fits one dependency-light Rust core. This design brief now governs SeeFi's shipped pure-Rust 2D + 3D studio-metrology workstation (`0` external crates in `seefi-core` + `seefi-cli`; `winit` + `softbuffer` in `seefi-ui`); see [Visual Verification](visual-verification.md), [3D Spatial Verification](spatial-3d-verification.md), and Foundations [05](foundations/05-perceptual-visualization-and-rust-instrument.md), [08](foundations/08-art-in-technology-and-instrument-design.md), and [14](foundations/14-zero-dep-software-3d-and-scientific-rendering.md). Formal calibrated hardware qualification remains tracked separately in [Engineering Roadmap](roadmap.md).