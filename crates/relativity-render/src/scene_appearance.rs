//! Gate 2D1 scene appearance composition (DISPLAY + ARTISTIC layers).
//!
//! S2: middle-gray-relative scene-linear Rec.709/D65 (pre-EV).
//! D2-A1: residual EV is applied once via `expose_scene_appearance_frame`, then
//! Gate 2D0 post-exposure presentation / optional Gate 2D2 optics.

use crate::celestial_environment::{
    sample_environment_linear, CelestialEnvironment, EnvironmentSpec,
};
use crate::colorimetry::{physical_color_digest, PhysicalColorFrame, PhysicalColorPixel};
use crate::disk_appearance::{AppearanceDiskColorFrame, AppearanceDiskColorPixel};
use crate::error::AppearanceError;
use crate::presentation::{
    PresentationFrame, PresentationSpec, REC709_LUMA_WB, REC709_LUMA_WG, REC709_LUMA_WR,
};
use crate::tone_map::LinearRgb;
use relativity_trace::{
    hex_sha, CelestialCoordinateFrame, CelestialCoordinatePixel, OutcomeClass, TraceBundle,
    TraceGrid,
};
use serde::Serialize;
use sha2::{Digest, Sha256};

pub const SCENE_APPEARANCE_MODEL_ID: &str = "scene-appearance-v1";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SceneAppearancePixel {
    pub rgb: LinearRgb,
    pub outcome_class: OutcomeClass,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneAppearanceFrame {
    pub grid: TraceGrid,
    pub pixels: Vec<SceneAppearancePixel>,
    pub model_id: String,
    pub source_physical_color_digest: String,
    pub disk_appearance_digest: String,
    pub environment_spec_digest: String,
    pub scene_appearance_digest: String,
    pub affine_limit_count: u64,
    pub failed_count: u64,
    pub disk_hit_count: u64,
    pub escaped_count: u64,
    pub horizon_count: u64,
    /// Diagnostic: relative change in integrated Rec.709 luma vs identity disk (A3).
    pub integrated_luma_appearance: f64,
    pub integrated_luma_base_disk: f64,
}

pub fn scene_linear_from_absolute(
    abs: LinearRgb,
    middle_gray_luminance_cd_m2: f64,
) -> Result<LinearRgb, AppearanceError> {
    if !(middle_gray_luminance_cd_m2.is_finite() && middle_gray_luminance_cd_m2 > 0.0) {
        return Err(AppearanceError::InvalidSpec(
            "middle_gray_luminance_cd_m2 must be finite > 0".into(),
        ));
    }
    let scale = 0.18 / middle_gray_luminance_cd_m2;
    LinearRgb::new(abs.r * scale, abs.g * scale, abs.b * scale)
        .map_err(|e| AppearanceError::Presentation(e.to_string()))
}

fn luma(rgb: LinearRgb) -> f64 {
    REC709_LUMA_WR * rgb.r + REC709_LUMA_WG * rgb.g + REC709_LUMA_WB * rgb.b
}

fn outcome_from_bundle(bundle: &TraceBundle, col: u32, row: u32) -> OutcomeClass {
    bundle.outcome_at(col, row).class()
}

/// Compose one TraceBundle into a scene-linear appearance frame (pre-tone).
pub fn build_scene_appearance_frame(
    bundle: &TraceBundle,
    physical_color: &PhysicalColorFrame,
    appearance_disk_color: &AppearanceDiskColorFrame,
    celestial: &CelestialCoordinateFrame,
    environment: &CelestialEnvironment,
    environment_spec_digest: &str,
    presentation: &PresentationSpec,
) -> Result<SceneAppearanceFrame, AppearanceError> {
    let grid = physical_color.grid;
    if appearance_disk_color.grid != grid || celestial.grid() != grid || bundle.grid != grid {
        return Err(AppearanceError::GridMismatch);
    }
    let n = grid.pixel_count();
    if physical_color.pixels.len() != n
        || appearance_disk_color.pixels.len() != n
        || celestial.pixels().len() != n
        || bundle.outcomes.len() != n
    {
        return Err(AppearanceError::FrameLengthMismatch);
    }

    let source_physical_color_digest = physical_color_digest(physical_color)
        .map_err(|e| AppearanceError::Colorimetry(e.to_string()))?;
    let disk_appearance_digest = appearance_disk_color.disk_appearance_spec_digest.clone();

    let mut pixels = Vec::with_capacity(n);
    let mut affine_limit_count = 0u64;
    let mut failed_count = 0u64;
    let mut disk_hit_count = 0u64;
    let mut escaped_count = 0u64;
    let mut horizon_count = 0u64;
    let mut integrated_luma_appearance = 0.0;
    let mut integrated_luma_base_disk = 0.0;

    let l_ref = presentation.middle_gray_luminance_cd_m2;
    // D2-A1: SceneAppearanceFrame is middle-gray-relative only; residual EV applied
    // once in expose_scene_appearance_frame (not here).
    let _ = presentation.exposure_ev;

    for row in 0..grid.height {
        for col in 0..grid.width {
            let idx = relativity_trace::pixel_index(grid, col, row);
            let oc = outcome_from_bundle(bundle, col, row);

            // Parity across frames.
            let phys = &physical_color.pixels[idx];
            let app = &appearance_disk_color.pixels[idx];
            let cel = &celestial.pixels()[idx];
            match oc {
                OutcomeClass::DiskHit => match (phys, app, cel) {
                    (
                        PhysicalColorPixel::DiskHit(_) | PhysicalColorPixel::Absent { .. },
                        AppearanceDiskColorPixel::DiskHit(_)
                        | AppearanceDiskColorPixel::Absent { .. },
                        CelestialCoordinatePixel::NotEscaped {
                            outcome_class: OutcomeClass::DiskHit,
                        },
                    ) => {}
                    _ => {
                        return Err(AppearanceError::SceneOutcomeParity {
                            col,
                            row,
                            detail: "DiskHit mismatch phys/app/cel".into(),
                        });
                    }
                },
                OutcomeClass::Escaped => match (phys, app, cel) {
                    (
                        PhysicalColorPixel::Absent {
                            outcome_class: OutcomeClass::Escaped,
                        },
                        AppearanceDiskColorPixel::Absent {
                            outcome_class: OutcomeClass::Escaped,
                        },
                        CelestialCoordinatePixel::Escaped(_),
                    ) => {}
                    _ => {
                        return Err(AppearanceError::SceneOutcomeParity {
                            col,
                            row,
                            detail: "Escaped mismatch".into(),
                        });
                    }
                },
                OutcomeClass::HorizonEvent | OutcomeClass::HorizonApproach => {
                    match (phys, app, cel) {
                        (
                            PhysicalColorPixel::Absent { outcome_class },
                            AppearanceDiskColorPixel::Absent { outcome_class: aoc },
                            CelestialCoordinatePixel::NotEscaped { outcome_class: coc },
                        ) if *outcome_class == oc && *aoc == oc && *coc == oc => {}
                        _ => {
                            return Err(AppearanceError::SceneOutcomeParity {
                                col,
                                row,
                                detail: format!("Horizon mismatch {oc:?}"),
                            });
                        }
                    }
                }
                OutcomeClass::AffineLimit => {
                    affine_limit_count += 1;
                }
                OutcomeClass::Failed => {
                    failed_count += 1;
                }
            }

            let rgb = match oc {
                OutcomeClass::DiskHit => {
                    disk_hit_count += 1;
                    match app {
                        AppearanceDiskColorPixel::DiskHit(s) => {
                            let abs = LinearRgb::new(s.rgb.r, s.rgb.g, s.rgb.b)
                                .map_err(|e| AppearanceError::Presentation(e.to_string()))?;
                            let ev0 = scene_linear_from_absolute(abs, l_ref)?;
                            integrated_luma_appearance += luma(ev0);
                            if let PhysicalColorPixel::DiskHit(base) = phys {
                                let base_abs = LinearRgb::new(base.rgb.r, base.rgb.g, base.rgb.b)
                                    .map_err(|e| {
                                    AppearanceError::Presentation(e.to_string())
                                })?;
                                let base_ev0 = scene_linear_from_absolute(base_abs, l_ref)?;
                                integrated_luma_base_disk += luma(base_ev0);
                            }
                            ev0
                        }
                        AppearanceDiskColorPixel::Absent { .. } => LinearRgb {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                        },
                    }
                }
                OutcomeClass::Escaped => {
                    escaped_count += 1;
                    match cel {
                        CelestialCoordinatePixel::Escaped(sample) => {
                            sample_environment_linear(environment, sample)?
                        }
                        _ => {
                            return Err(AppearanceError::SceneOutcomeParity {
                                col,
                                row,
                                detail: "Escaped without celestial sample".into(),
                            });
                        }
                    }
                }
                OutcomeClass::HorizonEvent | OutcomeClass::HorizonApproach => {
                    horizon_count += 1;
                    LinearRgb {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                    }
                }
                OutcomeClass::AffineLimit | OutcomeClass::Failed => LinearRgb {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                },
            };

            pixels.push(SceneAppearancePixel {
                rgb,
                outcome_class: oc,
            });
        }
    }

    if affine_limit_count > 0 || failed_count > 0 {
        return Err(AppearanceError::SceneNumericalFailure {
            affine_limit: affine_limit_count,
            failed: failed_count,
        });
    }

    let mut h = Sha256::new();
    h.update(b"scene-appearance-digest-v1");
    h.update(b"APPEARANCE_REPRODUCIBILITY_DIGEST");
    h.update(source_physical_color_digest.as_bytes());
    h.update(disk_appearance_digest.as_bytes());
    h.update(environment_spec_digest.as_bytes());
    h.update(grid.width.to_le_bytes());
    h.update(grid.height.to_le_bytes());
    for p in &pixels {
        h.update(p.rgb.r.to_bits().to_le_bytes());
        h.update(p.rgb.g.to_bits().to_le_bytes());
        h.update(p.rgb.b.to_bits().to_le_bytes());
        h.update([crate::colorimetry::outcome_class_code(p.outcome_class)]);
    }
    let scene_appearance_digest = hex_sha(&h.finalize());

    Ok(SceneAppearanceFrame {
        grid,
        pixels,
        model_id: SCENE_APPEARANCE_MODEL_ID.into(),
        source_physical_color_digest,
        disk_appearance_digest,
        environment_spec_digest: environment_spec_digest.into(),
        scene_appearance_digest,
        affine_limit_count,
        failed_count,
        disk_hit_count,
        escaped_count,
        horizon_count,
        integrated_luma_appearance,
        integrated_luma_base_disk,
    })
}

/// Present a middle-gray-relative scene frame: expose once (D2-A1) → 2D0 tail.
///
/// Optical effects are not applied here (OFF / bypass path). Use
/// `apply_optical_effects` + `present_optical_exposed_frame` for Gate 2D2 ON.
///
/// `presentation_source_digest` is hashed into `presentation_frame_digest`.
/// Identity scene must pass Gate 2C1 `physical_color_digest` for A5.
pub fn present_scene_appearance_frame(
    scene: &SceneAppearanceFrame,
    presentation: &PresentationSpec,
    presentation_source_digest: &str,
) -> Result<PresentationFrame, AppearanceError> {
    use crate::optical_effects::{
        apply_optical_effects, expose_scene_appearance_frame, present_optical_exposed_frame,
        OpticalEffectsSpec, OPTICAL_COMPOSITE_MODEL_ID, OPTICAL_EFFECTS_MODEL_ID,
    };

    presentation
        .validate()
        .map_err(|e| AppearanceError::Presentation(e.to_string()))?;
    let exposure = presentation
        .exposure()
        .map_err(|e| AppearanceError::Presentation(e.to_string()))?;
    let exposed = expose_scene_appearance_frame(scene, &exposure)
        .map_err(|e| AppearanceError::Optical(e.to_string()))?;
    // Bypass optical (enabled=false) — bit-exact prior digests for EV=0.
    let bypass = OpticalEffectsSpec {
        schema_version: 1,
        model_id: OPTICAL_EFFECTS_MODEL_ID.into(),
        optical_preset_id: "bypass-off".into(),
        enabled: false,
        composite_model_id: OPTICAL_COMPOSITE_MODEL_ID.into(),
        threshold_stops_above_middle_gray: 0.0,
        knee_width_stops: 0.0,
        redistribution_strength: 0.0,
        w_core: 1.0,
        w_bloom: 0.0,
        w_veil: 0.0,
        sigma_core_fraction: 0.01,
        sigma_bloom_fraction: 0.02,
        sigma_veil_fraction: 0.03,
    };
    let optical = apply_optical_effects(&exposed, &bypass)
        .map_err(|e| AppearanceError::Optical(e.to_string()))?;
    present_optical_exposed_frame(&optical, presentation, presentation_source_digest)
        .map_err(|e| AppearanceError::Optical(e.to_string()))
}

/// A5 identity helpers: force disk identity + black environment.
pub fn is_identity_scene_config(disk_identity: bool, env: &EnvironmentSpec) -> bool {
    disk_identity && env.identity_black
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_gray_scale() {
        let abs = LinearRgb::new(2.41e9, 2.41e9, 2.41e9).unwrap();
        let ev0 = scene_linear_from_absolute(abs, 2.41e9).unwrap();
        assert!((ev0.r - 0.18).abs() < 1e-12);
    }
}
