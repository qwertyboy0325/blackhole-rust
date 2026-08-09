# Repository operating rules

## Current gate

Gate 0, 1A, 1B0–1B2, Gate 2A0–2A2, Gate 2B0, Gate 2B1, Gate 2B2, Gate 2C0,
Gate 2C1, and Gate 2D0 are complete on `main` (Gate 2D0 merged via PR #20 @
`b832e47`).
R1/E0 is complete.
E1 physics-aware adaptive quadtree sampling is merged (PR #15).
E1 execution-performance restructuring: authoritative evaluate PASS after
owner closure `5202437486` on PR #16; pending owner merge review.

E1 is experimental:
- preserve the CPU f64 oracle;
- prevent oracle-data leakage into scheduling;
- report ray/error curves and failures;
- do not require permanent schema governance for prototype internals.
- research recommendation remains `PAUSE_RESEARCH_WEDGE` until owner authorizes estimator iteration.

**Gate 2C0** physical thin-disk emission: authoritative evaluate **PASS** on
`gate-2c0-physical-emission` @ `7542144` after closures `5225301622` +
`5225371466` (merged via PR #18 @ `57659c62`).

**Gate 2C1** physical colorimetry: authoritative evaluate **PASS** @ `9175600`
after owner closures `5225581548` (C1–C4) + `5225636038` (C2b); merged to
`main` via PR #19 @ `c964c74`.

**Gate 2D0** cinematic presentation: authoritative evaluate **PASS** @
`beb4efd` after D0-C1 independent sRGB OETF oracle closure
(`presentation_frame_digest` `f8e10323…` unchanged); merged to `main` via
PR #20 @ `b832e47`.

**Gate 2D1** production scene appearance: authoritative evaluate **PASS** @
`345c560` (eval content `c146210d…`) after D1-V1 visual-semantic closure;
merged to `main` via PR #21 @ `2d97988`. Identity `presentation_frame_digest`
`f8e10323…` exact; scene beauty `68b55544…` unchanged.

**Gate 2D3A** camera composition: authoritative evaluate **PASS** @
`1687f15` (eval content `d4429043…`) after owner hero selection **`c024`**
and D3A-C1/C2 evaluator closures. Baseline path keeps 2C1/2D0/2D1 pins;
hero digests are camera-derived production outputs (D3A-A2). Merged to
`main` via PR #22 @ `0220a40`.

**Gate 2D2** optical effects: authoritative evaluate **PASS** @
`5c38868` (eval content `c7177508…`, fresh-checkout proven after D2-C3) after
D2-C1 Horizon spill presentation closure, D2-C2 fresh OFF inheritance,
D2-C3 Phase-A-artifact non-authority, and owner selection **`o05`**
(highlight-focused, reconfirmed) with Phase B freeze of
`gargantua-optical-v1`. OFF paths keep 2C1/2D0/2D1/2D3A hero pins exact;
optical ON digests are presentation-only
(`PRESENTATION_OPTICAL_EFFECTS_NOT_SCIENTIFIC_AUTHORITY`). Pending owner
PR review — **do not merge** without owner authorization. Do not begin
Gate 2D2B diffraction, 2D3B, E2 ray differentials, E3 ray bundles, GPU,
wgpu, egui or GUI work.

When a gate or research package produces new reviewable image artifacts,
regenerate `docs/media/blackhole-rust-evolution.gif` and keep it embedded in
`README.md` on the delivery commits.

## Authority and scope

- Modify only this repository.
- Do not push, publish, release, rewrite Git history, or merge protected branches.
- Do not claim exact reproduction of *Interstellar* or DNGR production assets.
- Prefer primary papers, official specifications, textbooks, and original
  repositories. Add every material source and its access/license note to
  `docs/research-sources.md`.
- Keep physical assumptions, numerical choices, and artistic choices visibly
  distinct.
- Never weaken checks or tolerances merely to obtain a passing result.

## Architecture invariants

- `relativity-core` (when created) must not depend on egui, wgpu, an image
  encoder, or a platform windowing crate.
- Coordinates, metrics, integrators, emitters, cameras, and artifact writers are
  separate abstractions. Render frontends depend inward; the physics core never
  depends outward.
- The CPU `f64` implementation is the reference. A GPU result is acceptable only
  inside a measured error envelope against that oracle.
- Every ray has exactly one typed termination result. Numerical failures are
  data, never silently painted as the horizon or sky.
- Diagnostic artifacts are deterministic for a pinned toolchain, preset, and
  backend. Reports include toolchain, target, feature flags, preset digest, and
  artifact digests.
- Scientific channels are written before any optional presentation transform.

## Required workflow for future gates

1. State the gate and acceptance criteria.
2. Add or update an ADR before changing a settled architecture boundary.
3. Implement the smallest reviewable slice.
4. Run format, lint, unit, integration, property, limiting-case, convergence,
   differential, and artifact checks appropriate to the slice.
5. Inspect the worst rays and pixels, not only aggregate scores.
6. Preserve failing artifacts and diagnostics long enough for review.
7. Stop at the gate boundary for owner review.

## Definition of evidence

Compilation and visual plausibility are necessary but insufficient. A result
requires reproducible configuration, numerical diagnostics, tests, reviewable
artifacts, attributable equations, explicit assumptions, and known limitations.
