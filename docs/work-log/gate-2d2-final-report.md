# Gate 2D2 final report — optical effects (Phase B)

## Result

**Authoritative evaluate PASS** on clean worktree after owner selection
**`o05` (highlight-focused)** reconfirmed post separable-PSF refresh.
Merge still requires owner authorization (not authorized here).

| Field | Value |
| --- | --- |
| Authoritative evaluated tip | `42d45d9ec6a562e46dbb46d0b2ba30341a9dfc66` |
| Evaluation content digest | `3aa1b6ff65b92038b72337b2c6a7cdff91bbf7d8612f0f5fd5bdf48da434abcd` |
| `result` | `PASS` |
| `authoritative` | `true` |
| `dirty` | `false` |
| Scope | `gate-2d2-optical-effects` |
| Phase | `PHASE_B` |
| Owner selection | `o05` / highlight-focused (RECONFIRMED) |
| Optical preset | `presets/optical/gargantua-optical-v1.toml` |
| Search spec digest (exact) | `4761fa14d4009c76fe07fb96b04310c84fff53389cb46e6545080836fad5793e` |
| Scientific inheritance | `SCIENTIFIC_INHERITANCE_PASS` |
| Presentation inheritance | `PRESENTATION_INHERITANCE_PASS` |
| Optical pipeline | `OPTICAL_PIPELINE_PASS` |
| Authority label | `PRESENTATION_OPTICAL_EFFECTS_NOT_SCIENTIFIC_AUTHORITY` |
| Amendments | D2-A1…A9 |

## Frozen inheritance (OFF paths)

| Authority | Digest |
| --- | --- |
| 2C1 `physical_color_digest` | `16663188fad338c0fc8197dddd8268bd705f817b165a35853b16b211c7635793` |
| 2C1 `payload_sha256` | `d317c517661a64f8ffdacead3dd222370056abc8eed81706d660bc4ebda81cf5` |
| 2D0 `presentation_spec_digest` | `e6639e75d67156852f8f064e7ef9f4f2b82ab8018b707399c851522780a6dd49` |
| 2D0 identity frame | `f8e103239a331796bd474ff121627eecd0781f31c840f46d9f2d3a85c8d1e87b` |
| 2D1 baseline scene frame | `68b555442c277c8eb95c1562568c24746fb2489c174730350671d5567cf43cd0` |
| 2D3A hero OFF presentation | `fae0afdd2b16a1ff8c086303edbf633e675595f6e81620dde483e690e7266544` |

## Optical ON digests (presentation authority; not scientific)

| Field | Digest |
| --- | --- |
| `optical_effects_spec_digest` | `e41d5c394d0056dc6738b75d42b3d0e1e19656eda5e82e542efaf01a8423972e` |
| `optical_linear_frame_digest` | `110e11afa4104df4ac25b6b0d000b407277745ed91aad13270095e931b916958` |
| `presentation_frame_digest` | `8645c3af8de5d0cda35d80cf969e7622d83d382ee98e23071146afe67ff06d22` |

Canonical beauty: Gate 2D3A hero `c024` + optical ON `o05` @ gate 128², gate λ=120.

### Separable PSF / linear digest note

PRESENTATION/PNG output remained bit-identical across the dense→separable
Phase A refresh (`8645c3af…` unchanged vs Phase A o05 contact).

The pre-tone optical linear frame digest changed due to numerical evaluation
order / production preset id (`gargantua-optical-v1`) and is re-frozen at the
authoritative Phase-B separable implementation (`110e11af…`). Historical
candidate-id linear digests are evidence only.

## High-res semantic review (diagnostic only; not gate authority)

```text
HIGHRES_SEMANTIC_REVIEW_PASS
ROI_A = EXPECTED_DISK_OCCLUSION_GEOMETRY
ROI_B = EXPECTED_LENSING_WITH_UNRESOLVED_HIGH_FREQUENCY_SAMPLING
```

Highres profile: `gate-1b2-diagnostic-highres-v1`, λ_max=400, explicit
`--numerical-budget highres` only. AffineLimit=0 / Failed=0 at 1024² and 2048².

```text
E2_TRIGGER_NOTE:
critical-region high-frequency sampling remains unresolved
```

E2 / diffraction / 2D2B / 2D3B / GPU / GUI: **not authorized**.

## Parameters (o05 → gargantua-optical-v1)

| Param | Value |
| --- | --- |
| threshold_stops_above_middle_gray | 2.25 |
| knee_width_stops | 0.6 |
| redistribution_strength | 0.55 |
| w_core / w_bloom / w_veil | 0.25 / 0.55 / 0.20 |
| σ fractions (core/bloom/veil) | 0.005 / 0.025 / 0.08 |

## Artifacts

- `artifacts/gate-2d2-optical-effects/hero-optical-eval/` — canonical ON beauty
- `artifacts/gate-2d2-optical-effects/evaluate-report.json`
- `artifacts/gate-2d2-optical-effects/highres-semantic-review/` — diagnostic
- Optional showcase: `highres-semantic-review/hero-o05-2048/` (not authority)
