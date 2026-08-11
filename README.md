# Gargantua Relativistic Renderer

An offline Rust renderer for inspectable images of light in a Kerr spacetime.
The visual target is inspired by the phenomena around Gargantua in
*Interstellar*, not an exact reconstruction of Double Negative's proprietary
assets, renderer, grading, camera, or undocumented production parameters.

![Gate evolution: diagnostic and presentation artifacts](docs/media/blackhole-rust-evolution.gif)

## Engineering highlights

- Adaptive CPU `f64` DOP853 geodesic integration with event localization and
  typed ray outcomes.
- Deterministic CPU oracle, numerical diagnostics, and reproducible artifact
  evaluation rather than a plausible image alone.
- Physical thin-disk emission and CIE colorimetry kept separate from
  display-referred presentation.
- Bloom and veiling-glare effects are presentation-only; they do not replace
  scientific channels or their authority.

## Status and scope

This is a research renderer. The public `main` branch includes merged Gate 2D2
optical-effects work and preserves its reports, pinned artifact digests, linked
media, and research history.
It is not an *Interstellar* / DNGR reconstruction, a realtime GPU renderer, or
an interactive GUI. GPU and GUI work remain deferred.

## Validation and reproducibility

The project keeps physical, presentation, scene-appearance, and optical outputs
as distinct products. Scientific channels remain authoritative; display-referred
beauty PNGs do not overwrite them.

Start with the [physics assumptions](docs/physics-assumptions.md),
[architecture](docs/architecture.md), and [validation plan](docs/validation-plan.md).
Detailed implementation and validation records are available for
[physical disk emission](docs/physical-disk-emission-v1.md),
[physical colorimetry](docs/physical-colorimetry-v1.md),
[presentation](docs/presentation-pipeline-v1.md),
[scene appearance](docs/scene-appearance-v1.md),
[camera composition](docs/camera-composition-v1.md), and
[optical effects](docs/optical-effects-v1.md).

## Engineering structure

```text
crates/relativity-core      # Kerr geometry, coordinates, observers
crates/relativity-integrate # DOP853 geodesic integration
crates/relativity-trace     # camera grid, outcomes, celestial map
crates/relativity-render    # emission, color, presentation, appearance, optics
crates/relativity-oracle    # oracle corpus helpers
xtask                       # CLI, evaluators, PNG encoder
presets/                    # physical and presentation presets
docs/                       # ADRs, assumptions, and gate reports
```

## Gate and research record

Gate 0–2D1 and 2D3A are complete on `main`. Gate 2D2 optical effects was merged
through PR #23 at `b1927bf`; its record reports an evaluator **PASS** at
`5c38868` after the documented D2-C1/C2/C3 closures. The optical-on beauty path
is presentation-only, while the optical-off scientific and prior hero paths
remain separately pinned.

The detailed reports retain the gate terminology, artifact digests, and owner
review history:

- [Gate 2D0 final report](docs/work-log/gate-2d0-final-report.md)
- [Gate 2D1 final report](docs/work-log/gate-2d1-final-report.md)
- [Gate 2D3A final report](docs/work-log/gate-2d3a-final-report.md)
- [Gate 2D2 final report](docs/work-log/gate-2d2-final-report.md)

Diffraction (2D2B), 2D3B, E2/E3, GPU, and GUI remain deferred. E1 remains
`PAUSE_RESEARCH_WEDGE`.

## Quick commands

```bash
cargo run --release -p xtask -- evaluate --scope gate-2d2-optical-effects
cargo run --release -p xtask -- optical-preview \
  --optical presets/optical/gargantua-optical-v1.toml \
  --width 128 --height 128 \
  --output-dir artifacts/gate-2d2-optical-effects/hero-optical-eval \
  --camera presets/camera/gargantua-hero-v1.toml \
  --numerical-budget gate --threads 8
```

When a reviewable image artifact changes, regenerate the evolution GIF with
`python3 scripts/build_evolution_gif.py` and retain it in this README.
