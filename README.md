# Gargantua Relativistic Renderer

An offline-first Rust project for scientifically defensible images of light in a
Kerr spacetime. The visual target is inspired by the phenomena shown around
Gargantua in *Interstellar*, not an exact reconstruction of Double Negative's
proprietary assets, renderer, grading, camera, or undocumented production
parameters.

## Status: Gate 2D2 authoritative PASS (pending owner PR review)

Gate 0–2D1 and 2D3A are complete on `main` (2D3A merge `0220a40`, PR #22).
Gate 2D2 optical effects evaluated **PASS** @ `5c38868` (eval content
`c7177508…`, fresh-checkout proven) after D2-C1/C2/C3 closure and owner
reconfirm of **`o05`** (highlight-focused). OFF paths keep 2C1/2D0/2D1/2D3A
hero digests exact; optical ON beauty is presentation-only (`0e8f98d0…`).
**Do not merge** without owner authorization. Diffraction (2D2B), 2D3B, E2/E3,
GPU, and GUI remain deferred.

![Gate evolution (diagnostic + presentation)](docs/media/blackhole-rust-evolution.gif)

Scientific channels remain authoritative; Gate 2D0–2D2 add display-referred
beauty PNGs. Regenerate with `python3 scripts/build_evolution_gif.py` after new
gate artifacts land; keep this GIF linked from the README on subsequent commits.

See [physical disk emission V1](docs/physical-disk-emission-v1.md),
[physical colorimetry V1](docs/physical-colorimetry-v1.md),
[presentation pipeline V1](docs/presentation-pipeline-v1.md),
[scene appearance V1](docs/scene-appearance-v1.md),
[camera composition V1](docs/camera-composition-v1.md), and
[optical effects V1](docs/optical-effects-v1.md).
Gate 2D0 report: [gate-2d0-final-report](docs/work-log/gate-2d0-final-report.md).
Gate 2D1 report: [gate-2d1-final-report](docs/work-log/gate-2d1-final-report.md).
Gate 2D3A report: [gate-2d3a-final-report](docs/work-log/gate-2d3a-final-report.md).
Gate 2D2 report: [gate-2d2-final-report](docs/work-log/gate-2d2-final-report.md).

## What this is / is not

- Kerr geodesic ray tracing with typed terminations;
- physical thin-disk emission and CIE colorimetry (2C0/2C1);
- presentation-only SDR beauty (2D0);
- production scene appearance: disk structure + celestial environment (2D1);
- camera/composition layer with baseline + hero presets (2D3A);
- presentation optical bloom / veiling glare (2D2);
- not film/DNGR reconstruction;
- not GPU / interactive GUI (deferred).

## Layout

```text
crates/relativity-core      # Kerr geometry, coordinates, observers
crates/relativity-integrate # DOP853 geodesic integration
crates/relativity-trace     # camera grid, outcomes, celestial map
crates/relativity-render    # emission / color / presentation / appearance / optics
crates/relativity-oracle    # oracle corpus helpers
xtask                       # CLI, evaluators, PNG encoder
presets/                    # physical + presentation + appearance + optical presets
docs/                       # ADRs, assumptions, gate reports
```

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

Physical, presentation, scene-appearance, and optical outputs are separate products.
E1 remains `PAUSE_RESEARCH_WEDGE`.
