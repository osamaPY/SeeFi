# SeeFi

**Look, ma, no camera.** A private, local-first lab for making radio signals visible and testing what Wi-Fi can actually sense. SeeFi is a working title; Roomwave is the current private repository slug.

- **Spectrum:** see signal energy over time with recorded/synthetic input first, optional receive-only HackRF Pro later.
- **Motion:** separately test Wi-Fi channel measurements on a consented lab link. Report uncertainty, not an X-ray view or a claim that a quiet room is empty.

Start with a small Rust core and CLI replay. Add desktop only when the waterfall makes the data easier to understand. No account, telemetry, background capture, sharing, or dependency on a research project. [Research and test plan](docs/research.md) · [Visual direction](docs/visual-direction.md) · [Foundational library](docs/foundations/README.md) · [Roadmap](docs/roadmap.md).

Status: Phase 0 zero-dependency Rust core scaffolded (`seefi-core` + `seefi-cli`). No SDR capture, hardware qualification, sensing result, or desktop app release yet.
