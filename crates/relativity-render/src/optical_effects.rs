//! Gate 2D2 presentation optical effects (bloom / veiling glare).
//!
//! Binding amendments D2-A1…A9. Diffraction / starburst are out of V1 (→ 2D2B).
//! Authority label: `PRESENTATION_OPTICAL_EFFECTS_NOT_SCIENTIFIC_AUTHORITY`.

use crate::error::OpticalEffectsError;
use crate::presentation::{
    ExposedLinearPixel, ExposureSpec, PresentationFrame, PresentationSpec, REC709_LUMA_WB,
    REC709_LUMA_WG, REC709_LUMA_WR,
};
use crate::scene_appearance::SceneAppearanceFrame;
use crate::tone_map::LinearRgb;
use relativity_trace::{hex_sha, OutcomeClass};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const OPTICAL_EFFECTS_MODEL_ID: &str = "optical-effects-model-v1";
pub const OPTICAL_COMPOSITE_MODEL_ID: &str = "redistributive-highlight-psf-v1";
pub const AUTHORITY_LABEL: &str = "PRESENTATION_OPTICAL_EFFECTS_NOT_SCIENTIFIC_AUTHORITY";

/// After middle-gray mapping, exposed middle-gray linear luminance is exactly 0.18.
pub const EXPOSED_MIDDLE_GRAY: f64 = 0.18;
const Y_FLOOR: f64 = 1e-30;

/// Explicit post-exposure linear boundary (D2-A1).
#[derive(Debug, Clone)]
pub struct ExposedSceneLinearFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<ExposedSceneLinearPixel>,
    pub source_scene_appearance_digest: String,
    pub exposure_ev: f64,
    pub middle_gray_luminance_cd_m2: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct ExposedSceneLinearPixel {
    pub rgb: LinearRgb,
    pub outcome_class: OutcomeClass,
}

/// Optical output still in exposed linear domain (pre-gamut).
#[derive(Debug, Clone)]
pub struct OpticalExposedLinearFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<ExposedSceneLinearPixel>,
    pub optical_effects_spec_digest: String,
    pub optical_linear_frame_digest: String,
    pub metrics: OpticalEffectsMetrics,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpticalEffectsMetrics {
    pub highlight_source_pixel_fraction: f64,
    pub highlight_integrated_luminance: f64,
    pub psf_in_frame_retained_fraction: f64,
    pub halo_integrated_luminance: f64,
    pub peak_linear_y_before: f64,
    pub peak_linear_y_after: f64,
    pub affected_pixel_fraction: f64,
    pub horizon_halo_fraction: f64,
    pub shadow_luma_lift: f64,
    pub artistic_energy_gain: f64,
    pub composite_model_id: String,
}

/// Frozen Gate 2D2 V1 optical preset (smooth PSF mixture only).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpticalEffectsSpec {
    pub schema_version: u32,
    pub model_id: String,
    pub optical_preset_id: String,
    /// When false, optical stage is identity (bypass).
    pub enabled: bool,
    pub composite_model_id: String,
    /// D2-A2: threshold in stops above exposed middle-gray (0.18).
    pub threshold_stops_above_middle_gray: f64,
    pub knee_width_stops: f64,
    /// D2-A5: fraction of highlight energy redistributed through PSF ∈ [0, 1].
    pub redistribution_strength: f64,
    pub w_core: f64,
    pub w_bloom: f64,
    pub w_veil: f64,
    /// D2-A3: σ as fraction of min(width, height).
    pub sigma_core_fraction: f64,
    pub sigma_bloom_fraction: f64,
    pub sigma_veil_fraction: f64,
}

impl OpticalEffectsSpec {
    pub fn validate_v1(&self) -> Result<(), OpticalEffectsError> {
        if self.schema_version != 1 || self.model_id != OPTICAL_EFFECTS_MODEL_ID {
            return Err(OpticalEffectsError::InvalidSpec(
                "unsupported optical schema/model".into(),
            ));
        }
        if self.composite_model_id != OPTICAL_COMPOSITE_MODEL_ID {
            return Err(OpticalEffectsError::InvalidSpec(format!(
                "unsupported composite_model_id {}",
                self.composite_model_id
            )));
        }
        if !self.enabled {
            return Ok(());
        }
        for (name, v) in [
            (
                "threshold_stops_above_middle_gray",
                self.threshold_stops_above_middle_gray,
            ),
            ("knee_width_stops", self.knee_width_stops),
            ("redistribution_strength", self.redistribution_strength),
            ("w_core", self.w_core),
            ("w_bloom", self.w_bloom),
            ("w_veil", self.w_veil),
            ("sigma_core_fraction", self.sigma_core_fraction),
            ("sigma_bloom_fraction", self.sigma_bloom_fraction),
            ("sigma_veil_fraction", self.sigma_veil_fraction),
        ] {
            if !v.is_finite() {
                return Err(OpticalEffectsError::InvalidSpec(format!(
                    "{name} must be finite"
                )));
            }
        }
        if !(self.knee_width_stops >= 0.0) {
            return Err(OpticalEffectsError::InvalidSpec(
                "knee_width_stops must be >= 0".into(),
            ));
        }
        if !(self.redistribution_strength >= 0.0 && self.redistribution_strength <= 1.0) {
            return Err(OpticalEffectsError::InvalidSpec(
                "redistribution_strength must be in [0, 1]".into(),
            ));
        }
        let wsum = self.w_core + self.w_bloom + self.w_veil;
        if (wsum - 1.0).abs() > 1e-12 {
            return Err(OpticalEffectsError::InvalidSpec(format!(
                "w_core+w_bloom+w_veil must sum to 1 (got {wsum})"
            )));
        }
        for (name, v) in [
            ("w_core", self.w_core),
            ("w_bloom", self.w_bloom),
            ("w_veil", self.w_veil),
            ("sigma_core_fraction", self.sigma_core_fraction),
            ("sigma_bloom_fraction", self.sigma_bloom_fraction),
            ("sigma_veil_fraction", self.sigma_veil_fraction),
        ] {
            if !(v >= 0.0) {
                return Err(OpticalEffectsError::InvalidSpec(format!(
                    "{name} must be >= 0"
                )));
            }
        }
        if !(self.sigma_core_fraction > 0.0
            && self.sigma_bloom_fraction > self.sigma_core_fraction
            && self.sigma_veil_fraction > self.sigma_bloom_fraction)
        {
            return Err(OpticalEffectsError::InvalidSpec(
                "require 0 < sigma_core < sigma_bloom < sigma_veil (fractions)".into(),
            ));
        }
        Ok(())
    }
}

pub fn optical_effects_spec_digest(
    spec: &OpticalEffectsSpec,
) -> Result<String, OpticalEffectsError> {
    spec.validate_v1()?;
    let mut h = Sha256::new();
    h.update(b"gate-2d2-optical-effects-spec-v1|");
    h.update(spec.schema_version.to_le_bytes());
    h.update(spec.model_id.as_bytes());
    h.update(b"|");
    h.update(spec.optical_preset_id.as_bytes());
    h.update(b"|");
    h.update([u8::from(spec.enabled)]);
    h.update(spec.composite_model_id.as_bytes());
    h.update(
        spec.threshold_stops_above_middle_gray
            .to_bits()
            .to_le_bytes(),
    );
    h.update(spec.knee_width_stops.to_bits().to_le_bytes());
    h.update(spec.redistribution_strength.to_bits().to_le_bytes());
    h.update(spec.w_core.to_bits().to_le_bytes());
    h.update(spec.w_bloom.to_bits().to_le_bytes());
    h.update(spec.w_veil.to_bits().to_le_bytes());
    h.update(spec.sigma_core_fraction.to_bits().to_le_bytes());
    h.update(spec.sigma_bloom_fraction.to_bits().to_le_bytes());
    h.update(spec.sigma_veil_fraction.to_bits().to_le_bytes());
    Ok(hex_sha(&h.finalize()))
}

/// D2-A2 soft-knee highlight weight — frozen numeric contract.
///
/// ```text
/// T = EXPOSED_MIDDLE_GRAY × 2^threshold_stops
/// s = log2(max(Y, Y_FLOOR) / T)
/// half = knee_width_stops / 2
/// if half == 0: w = 1 if Y >= T else 0
/// else:
///   t = clamp((s + half) / (2·half), 0, 1)
///   w = t²(3 − 2t)   // Hermite smoothstep
/// ```
pub fn soft_knee_highlight_weight(y: f64, threshold_stops: f64, knee_width_stops: f64) -> f64 {
    let t_luma = EXPOSED_MIDDLE_GRAY * (2.0_f64).powf(threshold_stops);
    if !(y.is_finite() && t_luma.is_finite() && t_luma > 0.0 && knee_width_stops.is_finite()) {
        return 0.0;
    }
    if knee_width_stops == 0.0 {
        return if y >= t_luma { 1.0 } else { 0.0 };
    }
    let half = 0.5 * knee_width_stops;
    let s = (y.max(Y_FLOOR) / t_luma).log2();
    let t = ((s + half) / (2.0 * half)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// D2-A1: apply residual EV once. SceneAppearanceFrame is middle-gray-relative
/// (already includes 0.18/L_ref); this multiplies by 2^EV only.
pub fn expose_scene_appearance_frame(
    scene: &SceneAppearanceFrame,
    exposure: &ExposureSpec,
) -> Result<ExposedSceneLinearFrame, OpticalEffectsError> {
    if !exposure.exposure_ev.is_finite() {
        return Err(OpticalEffectsError::InvalidSpec(
            "exposure_ev must be finite".into(),
        ));
    }
    let scale = (2.0_f64).powf(exposure.exposure_ev);
    if !scale.is_finite() {
        return Err(OpticalEffectsError::InvalidSpec(
            "non-finite exposure scale".into(),
        ));
    }
    let mut pixels = Vec::with_capacity(scene.pixels.len());
    for p in &scene.pixels {
        if !(p.rgb.r.is_finite() && p.rgb.g.is_finite() && p.rgb.b.is_finite()) {
            return Err(OpticalEffectsError::NonFinite(
                "non-finite scene appearance RGB".into(),
            ));
        }
        pixels.push(ExposedSceneLinearPixel {
            rgb: LinearRgb {
                r: p.rgb.r * scale,
                g: p.rgb.g * scale,
                b: p.rgb.b * scale,
            },
            outcome_class: p.outcome_class,
        });
    }
    Ok(ExposedSceneLinearFrame {
        width: scene.grid.width,
        height: scene.grid.height,
        pixels,
        source_scene_appearance_digest: scene.scene_appearance_digest.clone(),
        exposure_ev: exposure.exposure_ev,
        middle_gray_luminance_cd_m2: exposure.middle_gray_luminance_cd_m2,
    })
}

fn nonnegative_working(rgb: LinearRgb) -> Result<LinearRgb, OpticalEffectsError> {
    if !(rgb.r.is_finite() && rgb.g.is_finite() && rgb.b.is_finite()) {
        return Err(OpticalEffectsError::NonFinite(
            "non-finite exposed RGB".into(),
        ));
    }
    Ok(LinearRgb {
        r: rgb.r.max(0.0),
        g: rgb.g.max(0.0),
        b: rgb.b.max(0.0),
    })
}

fn luma_nn(rgb: LinearRgb) -> f64 {
    REC709_LUMA_WR * rgb.r + REC709_LUMA_WG * rgb.g + REC709_LUMA_WB * rgb.b
}

struct Kernel {
    radius: i32,
    /// Packed (di, dj, weight) with sum(weights) == 1.
    taps: Vec<(i32, i32, f64)>,
}

fn gaussian_kernel(sigma_px: f64) -> Result<Kernel, OpticalEffectsError> {
    if !(sigma_px.is_finite() && sigma_px > 0.0) {
        return Err(OpticalEffectsError::InvalidSpec(
            "sigma_px must be finite > 0".into(),
        ));
    }
    let radius = (3.0 * sigma_px).ceil().max(1.0) as i32;
    let mut taps = Vec::new();
    let mut sum = 0.0;
    for dj in -radius..=radius {
        for di in -radius..=radius {
            let r2 = f64::from(di * di + dj * dj);
            let w = (-r2 / (2.0 * sigma_px * sigma_px)).exp();
            if w > 0.0 {
                taps.push((di, dj, w));
                sum += w;
            }
        }
    }
    if !(sum > 0.0) {
        return Err(OpticalEffectsError::Convolution(
            "gaussian kernel sum is zero".into(),
        ));
    }
    for t in &mut taps {
        t.2 /= sum;
    }
    Ok(Kernel { radius, taps })
}

fn mix_kernels(specs: &[(f64, f64)], // (weight, sigma_px)
) -> Result<Kernel, OpticalEffectsError> {
    let mut max_r = 0i32;
    let mut parts = Vec::new();
    for &(w, sigma) in specs {
        if w == 0.0 {
            continue;
        }
        let k = gaussian_kernel(sigma)?;
        max_r = max_r.max(k.radius);
        parts.push((w, k));
    }
    if parts.is_empty() {
        return Err(OpticalEffectsError::InvalidSpec(
            "all PSF mixture weights are zero".into(),
        ));
    }
    // Accumulate on a dense grid then renormalize (should already be ~1).
    let side = (2 * max_r + 1) as usize;
    let mut acc = vec![0.0_f64; side * side];
    for (w, k) in &parts {
        for &(di, dj, tw) in &k.taps {
            let x = (di + max_r) as usize;
            let y = (dj + max_r) as usize;
            acc[y * side + x] += w * tw;
        }
    }
    let sum: f64 = acc.iter().sum();
    if !(sum > 0.0) {
        return Err(OpticalEffectsError::Convolution(
            "mixed kernel sum is zero".into(),
        ));
    }
    let mut taps = Vec::new();
    for dj in -max_r..=max_r {
        for di in -max_r..=max_r {
            let x = (di + max_r) as usize;
            let y = (dj + max_r) as usize;
            let w = acc[y * side + x] / sum;
            if w > 0.0 {
                taps.push((di, dj, w));
            }
        }
    }
    Ok(Kernel {
        radius: max_r,
        taps,
    })
}

fn convolve_rgb(
    width: u32,
    height: u32,
    src: &[LinearRgb],
    kernel: &Kernel,
) -> Result<(Vec<LinearRgb>, f64), OpticalEffectsError> {
    let n = src.len();
    if n != width as usize * height as usize {
        return Err(OpticalEffectsError::FrameLengthMismatch);
    }
    let mut out = vec![
        LinearRgb {
            r: 0.0,
            g: 0.0,
            b: 0.0
        };
        n
    ];
    let mut mass_in = 0.0;
    let mut mass_out = 0.0;
    for row in 0..height as i32 {
        for col in 0..width as i32 {
            let idx = (row as u32 * width + col as u32) as usize;
            let s = src[idx];
            let y = luma_nn(s);
            mass_in += y;
            let mut r = 0.0;
            let mut g = 0.0;
            let mut b = 0.0;
            for &(di, dj, w) in &kernel.taps {
                let cc = col + di;
                let rr = row + dj;
                if cc < 0 || rr < 0 || cc >= width as i32 || rr >= height as i32 {
                    // D2-A6: outside = 0; no edge renormalization.
                    continue;
                }
                let j = (rr as u32 * width + cc as u32) as usize;
                let p = src[j];
                r += w * p.r;
                g += w * p.g;
                b += w * p.b;
            }
            out[idx] = LinearRgb { r, g, b };
            mass_out += luma_nn(out[idx]);
        }
    }
    let retained = if mass_in > 0.0 {
        mass_out / mass_in
    } else {
        1.0
    };
    Ok((out, retained))
}

/// Apply redistributive highlight PSF optics (or bypass if disabled).
pub fn apply_optical_effects(
    exposed: &ExposedSceneLinearFrame,
    spec: &OpticalEffectsSpec,
) -> Result<OpticalExposedLinearFrame, OpticalEffectsError> {
    spec.validate_v1()?;
    let digest = optical_effects_spec_digest(spec)?;
    let n = exposed.pixels.len();
    if n != exposed.width as usize * exposed.height as usize {
        return Err(OpticalEffectsError::FrameLengthMismatch);
    }

    if !spec.enabled {
        let metrics = OpticalEffectsMetrics {
            highlight_source_pixel_fraction: 0.0,
            highlight_integrated_luminance: 0.0,
            psf_in_frame_retained_fraction: 1.0,
            halo_integrated_luminance: 0.0,
            peak_linear_y_before: exposed
                .pixels
                .iter()
                .map(|p| luma_nn(nonnegative_working(p.rgb).unwrap_or(p.rgb)))
                .fold(0.0, f64::max),
            peak_linear_y_after: exposed
                .pixels
                .iter()
                .map(|p| luma_nn(nonnegative_working(p.rgb).unwrap_or(p.rgb)))
                .fold(0.0, f64::max),
            affected_pixel_fraction: 0.0,
            horizon_halo_fraction: 0.0,
            shadow_luma_lift: 0.0,
            artistic_energy_gain: 1.0,
            composite_model_id: OPTICAL_COMPOSITE_MODEL_ID.into(),
        };
        let optical_linear_frame_digest =
            digest_optical_linear(exposed.width, exposed.height, &exposed.pixels, &digest);
        return Ok(OpticalExposedLinearFrame {
            width: exposed.width,
            height: exposed.height,
            pixels: exposed.pixels.clone(),
            optical_effects_spec_digest: digest,
            optical_linear_frame_digest,
            metrics,
        });
    }

    let min_dim = f64::from(exposed.width.min(exposed.height));
    let kernel = mix_kernels(&[
        (spec.w_core, spec.sigma_core_fraction * min_dim),
        (spec.w_bloom, spec.sigma_bloom_fraction * min_dim),
        (spec.w_veil, spec.sigma_veil_fraction * min_dim),
    ])?;

    let mut highlight = vec![
        LinearRgb {
            r: 0.0,
            g: 0.0,
            b: 0.0
        };
        n
    ];
    let mut highlight_px = 0u64;
    let mut highlight_y = 0.0_f64;
    let mut peak_before = 0.0_f64;
    let mut energy_before = 0.0_f64;

    for (i, p) in exposed.pixels.iter().enumerate() {
        let nn = nonnegative_working(p.rgb)?;
        let y = luma_nn(nn);
        peak_before = peak_before.max(y);
        energy_before += y;
        // D2-A8: horizon/shadow are not optical sources.
        let source_ok = !matches!(
            p.outcome_class,
            OutcomeClass::HorizonEvent | OutcomeClass::HorizonApproach
        );
        let w = if source_ok {
            soft_knee_highlight_weight(
                y,
                spec.threshold_stops_above_middle_gray,
                spec.knee_width_stops,
            )
        } else {
            0.0
        };
        if w > 0.0 {
            highlight_px += 1;
            highlight[i] = LinearRgb {
                r: nn.r * w,
                g: nn.g * w,
                b: nn.b * w,
            };
            highlight_y += luma_nn(highlight[i]);
        }
    }

    let strength = spec.redistribution_strength;
    let mut bloom_src = vec![
        LinearRgb {
            r: 0.0,
            g: 0.0,
            b: 0.0
        };
        n
    ];
    for i in 0..n {
        bloom_src[i] = LinearRgb {
            r: highlight[i].r * strength,
            g: highlight[i].g * strength,
            b: highlight[i].b * strength,
        };
    }

    let (bloom, retained) = convolve_rgb(exposed.width, exposed.height, &bloom_src, &kernel)?;

    let mut out_pixels = Vec::with_capacity(n);
    let mut peak_after = 0.0_f64;
    let mut energy_after = 0.0_f64;
    let mut affected = 0u64;
    let mut halo_y = 0.0;
    let mut horizon_halo_y = 0.0;
    let mut horizon_count = 0u64;
    let mut shadow_luma_before = 0.0;
    let mut shadow_luma_after = 0.0;

    for i in 0..n {
        let p = &exposed.pixels[i];
        let removed = LinearRgb {
            r: highlight[i].r * strength,
            g: highlight[i].g * strength,
            b: highlight[i].b * strength,
        };
        let base = LinearRgb {
            r: p.rgb.r - removed.r,
            g: p.rgb.g - removed.g,
            b: p.rgb.b - removed.b,
        };
        let out = LinearRgb {
            r: base.r + bloom[i].r,
            g: base.g + bloom[i].g,
            b: base.b + bloom[i].b,
        };
        if !(out.r.is_finite() && out.g.is_finite() && out.b.is_finite()) {
            return Err(OpticalEffectsError::NonFinite(
                "non-finite optical composite".into(),
            ));
        }
        let y_out = luma_nn(nonnegative_working(out)?);
        peak_after = peak_after.max(y_out);
        energy_after += y_out;
        let dy = (out.r - p.rgb.r)
            .abs()
            .max((out.g - p.rgb.g).abs())
            .max((out.b - p.rgb.b).abs());
        if dy > 1e-15 {
            affected += 1;
        }
        let bloom_y = luma_nn(bloom[i]);
        halo_y += bloom_y;
        match p.outcome_class {
            OutcomeClass::HorizonEvent | OutcomeClass::HorizonApproach => {
                horizon_count += 1;
                horizon_halo_y += bloom_y;
                shadow_luma_before += luma_nn(nonnegative_working(p.rgb)?);
                shadow_luma_after += y_out;
            }
            _ => {}
        }
        out_pixels.push(ExposedSceneLinearPixel {
            rgb: out,
            outcome_class: p.outcome_class,
        });
    }

    let metrics = OpticalEffectsMetrics {
        highlight_source_pixel_fraction: highlight_px as f64 / n as f64,
        highlight_integrated_luminance: highlight_y,
        psf_in_frame_retained_fraction: retained,
        halo_integrated_luminance: halo_y,
        peak_linear_y_before: peak_before,
        peak_linear_y_after: peak_after,
        affected_pixel_fraction: affected as f64 / n as f64,
        horizon_halo_fraction: if horizon_count > 0 {
            horizon_halo_y / halo_y.max(Y_FLOOR)
        } else {
            0.0
        },
        shadow_luma_lift: if horizon_count > 0 {
            (shadow_luma_after - shadow_luma_before) / horizon_count as f64
        } else {
            0.0
        },
        // Redistributive: ideally ~retained for highlight portion; measure total.
        artistic_energy_gain: if energy_before > 0.0 {
            energy_after / energy_before
        } else {
            1.0
        },
        composite_model_id: OPTICAL_COMPOSITE_MODEL_ID.into(),
    };

    let optical_linear_frame_digest =
        digest_optical_linear(exposed.width, exposed.height, &out_pixels, &digest);

    Ok(OpticalExposedLinearFrame {
        width: exposed.width,
        height: exposed.height,
        pixels: out_pixels,
        optical_effects_spec_digest: digest,
        optical_linear_frame_digest,
        metrics,
    })
}

fn digest_optical_linear(
    width: u32,
    height: u32,
    pixels: &[ExposedSceneLinearPixel],
    spec_digest: &str,
) -> String {
    let mut h = Sha256::new();
    h.update(b"gate-2d2-optical-linear-frame-v1|");
    h.update(spec_digest.as_bytes());
    h.update(width.to_le_bytes());
    h.update(height.to_le_bytes());
    for p in pixels {
        h.update(p.rgb.r.to_bits().to_le_bytes());
        h.update(p.rgb.g.to_bits().to_le_bytes());
        h.update(p.rgb.b.to_bits().to_le_bytes());
        h.update([crate::colorimetry::outcome_class_code(p.outcome_class)]);
    }
    hex_sha(&h.finalize())
}

pub fn optical_to_exposed_linear_pixels(
    frame: &OpticalExposedLinearFrame,
) -> Vec<ExposedLinearPixel> {
    frame
        .pixels
        .iter()
        .map(|p| match p.outcome_class {
            OutcomeClass::HorizonEvent
            | OutcomeClass::HorizonApproach
            | OutcomeClass::AffineLimit
            | OutcomeClass::Failed => ExposedLinearPixel::Black,
            OutcomeClass::DiskHit => {
                if p.rgb.r == 0.0 && p.rgb.g == 0.0 && p.rgb.b == 0.0 {
                    ExposedLinearPixel::Black
                } else {
                    ExposedLinearPixel::ExposedLinear {
                        rgb: p.rgb,
                        count_as_lit: true,
                    }
                }
            }
            OutcomeClass::Escaped => {
                if p.rgb.r == 0.0 && p.rgb.g == 0.0 && p.rgb.b == 0.0 {
                    ExposedLinearPixel::Black
                } else {
                    ExposedLinearPixel::ExposedLinear {
                        rgb: p.rgb,
                        count_as_lit: false,
                    }
                }
            }
        })
        .collect()
}

/// Present an exposed (optionally optical) frame through frozen 2D0 gamut/TM/OETF.
pub fn present_optical_exposed_frame(
    optical: &OpticalExposedLinearFrame,
    presentation: &PresentationSpec,
    presentation_source_digest: &str,
) -> Result<PresentationFrame, OpticalEffectsError> {
    use crate::presentation::{present_exposed_linear_rgb, presentation_spec_digest};
    presentation
        .validate()
        .map_err(|e| OpticalEffectsError::InvalidSpec(e.to_string()))?;
    let spec_digest = presentation_spec_digest(presentation)
        .map_err(|e| OpticalEffectsError::InvalidSpec(e.to_string()))?;
    let gamut = presentation
        .gamut_operator()
        .map_err(|e| OpticalEffectsError::InvalidSpec(e.to_string()))?;
    let tone = presentation
        .tone_operator()
        .map_err(|e| OpticalEffectsError::InvalidSpec(e.to_string()))?;
    let exposed = optical_to_exposed_linear_pixels(optical);
    present_exposed_linear_rgb(
        optical.width,
        optical.height,
        &exposed,
        gamut,
        tone,
        presentation_source_digest,
        &spec_digest,
    )
    .map_err(|e| OpticalEffectsError::InvalidSpec(e.to_string()))
}

/// Extract highlight-source RGB for diagnostics (nonnegative × weight; horizon forced 0).
pub fn highlight_source_frame(
    exposed: &ExposedSceneLinearFrame,
    spec: &OpticalEffectsSpec,
) -> Result<Vec<LinearRgb>, OpticalEffectsError> {
    spec.validate_v1()?;
    let mut out = Vec::with_capacity(exposed.pixels.len());
    for p in &exposed.pixels {
        let nn = nonnegative_working(p.rgb)?;
        let y = luma_nn(nn);
        let source_ok = !matches!(
            p.outcome_class,
            OutcomeClass::HorizonEvent | OutcomeClass::HorizonApproach
        );
        let w = if source_ok && spec.enabled {
            soft_knee_highlight_weight(
                y,
                spec.threshold_stops_above_middle_gray,
                spec.knee_width_stops,
            )
        } else {
            0.0
        };
        out.push(LinearRgb {
            r: nn.r * w,
            g: nn.g * w,
            b: nn.b * w,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_knee_hard_limit_and_midpoint() {
        let thr = 1.0; // T = 0.18 * 2 = 0.36
        assert_eq!(soft_knee_highlight_weight(0.0, thr, 0.0), 0.0);
        assert_eq!(soft_knee_highlight_weight(0.36, thr, 0.0), 1.0);
        assert_eq!(soft_knee_highlight_weight(0.359, thr, 0.0), 0.0);
        // Mid of knee: s=0 → t=0.5 → w=0.5
        let t_luma = EXPOSED_MIDDLE_GRAY * 2.0_f64.powf(thr);
        let w = soft_knee_highlight_weight(t_luma, thr, 1.0);
        assert!((w - 0.5).abs() < 1e-12);
    }

    #[test]
    fn soft_knee_vector_table() {
        // Frozen numeric vectors for D2-A2 contract.
        let thr = 0.0; // T = 0.18
        let knee = 2.0;
        let samples = [
            (0.045, 0.0), // 2 stops below → s=-2 → edge of knee → 0
            (0.18, 0.5),  // at T → s=0 → 0.5
            (0.72, 1.0),  // 2 stops above → s=+2 → 1
        ];
        for (y, expect) in samples {
            let w = soft_knee_highlight_weight(y, thr, knee);
            assert!((w - expect).abs() < 1e-12, "y={y} got {w} expect {expect}");
        }
    }

    #[test]
    fn mixture_weights_must_sum_to_one() {
        let mut s = OpticalEffectsSpec {
            schema_version: 1,
            model_id: OPTICAL_EFFECTS_MODEL_ID.into(),
            optical_preset_id: "t".into(),
            enabled: true,
            composite_model_id: OPTICAL_COMPOSITE_MODEL_ID.into(),
            threshold_stops_above_middle_gray: 1.0,
            knee_width_stops: 0.5,
            redistribution_strength: 0.4,
            w_core: 0.2,
            w_bloom: 0.5,
            w_veil: 0.2,
            sigma_core_fraction: 0.01,
            sigma_bloom_fraction: 0.04,
            sigma_veil_fraction: 0.12,
        };
        assert!(s.validate_v1().is_err());
        s.w_veil = 0.3;
        assert!(s.validate_v1().is_ok());
    }

    #[test]
    fn gaussian_kernel_normalized() {
        let k = gaussian_kernel(2.0).unwrap();
        let sum: f64 = k.taps.iter().map(|t| t.2).sum();
        assert!((sum - 1.0).abs() < 1e-12);
    }
}
