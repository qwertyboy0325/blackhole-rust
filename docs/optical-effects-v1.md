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
| Optical ON | new `optical_effects_spec_digest` + `optical_linear_frame_digest` + presentation frame |

Label: `PRESENTATION_OPTICAL_EFFECTS_NOT_SCIENTIFIC_AUTHORITY`.

Frozen search: `presets/optical/optical-search-spec-v1.toml` →
`optical_search_spec_digest`:

```text
4761fa14d4009c76fe07fb96b04310c84fff53389cb46e6545080836fad5793e
```

```bash
cargo run --release -p xtask -- optical-search-phase-a --threads N
cargo run --release -p xtask -- evaluate --scope gate-2d2-optical-effects
```
