# Optical effects V1 (Gate 2D2)

Presentation-only bloom / veiling glare over frozen Gate 2D3A hero framing.
Binding owner amendments **D2-A1…A9**. Diffraction deferred to **2D2B**.

## Pipeline

```text
SceneAppearanceFrame          # middle-gray-relative (pre-EV)
        ↓ expose once (D2-A1)
ExposedSceneLinearFrame
        ├─ Optical OFF ─────────────────────────┐
        └─ highlight soft-knee (D2-A2)           │
             ↓ redistributive PSF (D2-A4/A5/A6)  │
        OpticalExposedLinearFrame                │
        └────────────────────────────────────────┘
                     ↓
          2D0 gamut → Khronos PBR Neutral → sRGB OETF → RGB16
```

PSF implementation: separable Gaussian mixture (`G2D = G1D⊗G1D`), zero exterior,
no edge renormalization. Dense outer-product equivalence covered by unit tests.

## Soft-knee (D2-A2) — frozen

```text
T = 0.18 × 2^threshold_stops_above_middle_gray
s = log2(max(Y, 1e-30) / T)
half = knee_width_stops / 2
t = clamp((s + half) / (2·half), 0, 1)   # knee_width>0
w = t²(3 − 2t)                           # Hermite smoothstep
```

Luminance-only threshold; continuous soft-knee; no per-channel hard cut.

## PSF mixture (D2-A3/A4)

```text
K = w_core·G(σ_core) + w_bloom·G(σ_bloom) + w_veil·G(σ_veil)
Σw = 1, each G normalized, σ = fraction × min(width,height)
```

Edge: outside frame = 0; **no** edge renormalization (D2-A6).

Composite: **redistributive highlight model** (D2-A5) — not unlimited additive gain.

## Authority

| Path | Digests |
| --- | --- |
| Optical OFF | 2D0 identity / 2D1 baseline / 2D3A hero exact |
| Optical ON | frozen `gargantua-optical-v1` spec + linear + presentation |

Label: `PRESENTATION_OPTICAL_EFFECTS_NOT_SCIENTIFIC_AUTHORITY`.

### Frozen production look (Phase B)

| Field | Value |
| --- | --- |
| Owner selection | `o05` highlight-focused (reconfirmed after D2-C1) |
| Preset | `presets/optical/gargantua-optical-v1.toml` |
| Search digest | `4761fa14d4009c76fe07fb96b04310c84fff53389cb46e6545080836fad5793e` |
| `optical_effects_spec_digest` | `e41d5c394d0056dc6738b75d42b3d0e1e19656eda5e82e542efaf01a8423972e` |
| `optical_linear_frame_digest` | `110e11afa4104df4ac25b6b0d000b407277745ed91aad13270095e931b916958` |
| `presentation_frame_digest` | `0e8f98d0b1358d894aa71c7dfe9f2b0974dff6984ae6c5eb0d7f48f459d7f539` |

D2-C1: Horizon pixels may receive PSF spill and that spill survives final beauty
(`count_as_lit=false`); Horizon never sources. Spec + pre-tone linear digests
remeasured unchanged; presentation pin replaced `8645c3af…` → `0e8f98d0…`.

D2-C3: Phase-A artifact trees are diagnostic only. Authoritative evaluate must
PASS on a fresh checkout without `phase-a-report.json`.

High-res diagnostic profile `gate-1b2-diagnostic-highres-v1` (λ=400) is explicit-only
via `--numerical-budget highres` and is **not** gate authority.

```bash
cargo run --release -p xtask -- optical-search-phase-a --threads N
cargo run --release -p xtask -- evaluate --scope gate-2d2-optical-effects
cargo run --release -p xtask -- optical-preview \
  --optical presets/optical/gargantua-optical-v1.toml \
  --width 128 --height 128 \
  --output-dir artifacts/gate-2d2-optical-effects/hero-optical-eval \
  --camera presets/camera/gargantua-hero-v1.toml \
  --numerical-budget gate --threads 8
```
