# Gate 2D2 final report — optical effects (Phase B)

## Result

**Authoritative evaluate PASS** on clean worktree after D2-C1/C2/C3 closure and
owner reconfirmation of **`o05` (highlight-focused)**.
Merge still requires owner authorization (not authorized here).

| Field | Value |
| --- | --- |
| Authoritative evaluated tip | `5c38868b9278a2ccf7c1994a63226fea27565d00` |
| Evaluation content digest | `c717750852a6c83ac51740f4534d93623a7fd6ed8169a0cfa06d168f8d146cb5` |
| Fresh-checkout proof | `rm -rf artifacts/gate-2d2-optical-effects` then evaluate → PASS |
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
| Amendments | D2-A1…A9; D2-C1; D2-C2; D2-C3 |

## Closures

| ID | Status | Note |
| --- | --- | --- |
| D2-C1 | CLOSED | Horizon may receive PSF spill; spill survives final presentation |
| D2-C2 | CLOSED | Fresh OFF inheritance vs 2C1/2D0/2D1/2D3A (not Phase-A-only) |
| D2-C3 | CLOSED | Phase-A artifacts diagnostic only; absence cannot veto Phase B PASS |
| Optical selection | RECONFIRMED | `o05` after corrected contact sheet |

## Authority boundary

**Authoritative (must PASS on fresh checkout):**

- exact optical search-spec digest + expanded universe contains `o05`
- frozen `gargantua-optical-v1` params match `o05`
- fresh 2C1 / 2D0 identity / 2D1 baseline / 2D3A hero OFF renders
- fresh optical ON spec / linear / presentation pins

**Diagnostic only (presence optional):**

- `phase-a-report.json` and historical Phase-A contact notes

## Frozen inheritance (OFF paths; freshly reproduced)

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
| `presentation_frame_digest` | `0e8f98d0b1358d894aa71c7dfe9f2b0974dff6984ae6c5eb0d7f48f459d7f539` |

Canonical beauty: Gate 2D3A hero `c024` + optical ON `o05` @ gate 128², gate λ=120.

### D2-C1 presentation note

Pre-tone metrics unchanged by Horizon spill presentation fix. Spec and optical
linear digests remeasured unchanged (`e41d5c39…` / `110e11af…`). Presentation
pin is `0e8f98d0…` (replaces prior `8645c3af…`).

## High-res semantic review (diagnostic only; not gate authority)

```text
HIGHRES_SEMANTIC_REVIEW_PASS
ROI_A = EXPECTED_DISK_OCCLUSION_GEOMETRY
ROI_B = EXPECTED_LENSING_WITH_UNRESOLVED_HIGH_FREQUENCY_SAMPLING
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
| peakY / affected / energy | 5.423 / 61.6% / 0.998 |
| horizon_halo / shadow_lift | 0.029 / 0.032 |

## Artifacts

- `artifacts/gate-2d2-optical-effects/hero-optical-eval/` — canonical ON beauty (fresh)
- `artifacts/gate-2d2-optical-effects/evaluate-report.json`
- Phase-A contact sheets are optional historical evidence only
