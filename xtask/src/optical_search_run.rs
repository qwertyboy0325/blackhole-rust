//! Gate 2D2 Phase A: deterministic optical candidate ladder → owner selection.

use crate::diagnostic_scene::DiagnosticNumericalBudget;
use crate::optical_search::{
    expand_optical_candidates, load_optical_search_spec, optical_search_spec_digest,
    write_optical_preset_toml,
};
use crate::render_presentation::{load_presentation_spec, write_beauty_png};
use crate::render_scene_appearance::render;
use crate::render_tier::DiagnosticRenderTier;
use crate::trace_outcome_map::CliExecution;
use relativity_render::{
    apply_optical_effects, expose_scene_appearance_frame, highlight_source_frame,
    optical_effects_spec_digest, present_exposed_linear_rgb, present_optical_exposed_frame,
    ExposedLinearPixel, AUTHORITY_LABEL,
};
use serde::Serialize;
use std::path::PathBuf;

const PHYSICAL: &str = "presets/gargantua-physical-v1.toml";
const APPEARANCE: &str = "presets/appearance/gargantua-scene-v1.toml";
const PRESENTATION: &str = "presets/presentation/gargantua-cinematic-v1.toml";
const HERO_CAMERA: &str = "presets/camera/gargantua-hero-v1.toml";
const SEARCH_SPEC: &str = "presets/optical/optical-search-spec-v1.toml";
const REF_HERO_OFF: &str = "fae0afdd2b16a1ff8c086303edbf633e675595f6e81620dde483e690e7266544";

#[derive(Serialize)]
struct PhaseAReport {
    gate: &'static str,
    phase: &'static str,
    status: &'static str,
    stop_reason: &'static str,
    optical_search_spec_digest: String,
    candidate_count: usize,
    hero_off_presentation_frame_digest: String,
    hero_off_exact: bool,
    candidate_ids: Vec<String>,
    note: &'static str,
}

fn workspace_root() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut dir = std::env::current_dir()?;
    loop {
        if dir.join("Cargo.toml").is_file() && dir.join("xtask").is_dir() {
            return Ok(dir);
        }
        dir = dir
            .parent()
            .ok_or("workspace root not found")?
            .to_path_buf();
    }
}

pub fn run_phase_a(threads: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let out_root = root.join("artifacts/gate-2d2-optical-effects");
    std::fs::create_dir_all(&out_root)?;

    let search = load_optical_search_spec(&root.join(SEARCH_SPEC))?;
    let candidates = expand_optical_candidates(&search)?;
    let spec_digest = optical_search_spec_digest(&search);
    std::fs::write(
        out_root.join("optical_search_spec_digest.txt"),
        format!("{spec_digest}\n"),
    )?;

    // One hero trace+appearance (optics OFF path via present_scene_appearance_frame).
    let hero_off_dir = out_root.join("hero-off");
    let rendered = render(
        PHYSICAL,
        APPEARANCE,
        PRESENTATION,
        Some(DiagnosticRenderTier::Gate),
        None,
        None,
        hero_off_dir.to_str().ok_or("path")?,
        true,
        CliExecution::Parallel,
        threads.or(Some(8)),
        false,
        false,
        Some(HERO_CAMERA),
        true,
        DiagnosticNumericalBudget::Gate,
    )?;

    let hero_off_exact = rendered.report.presentation_frame_digest == REF_HERO_OFF;
    if !hero_off_exact {
        return Err(format!(
            "hero OFF presentation_frame_digest drifted: got {} want {REF_HERO_OFF}",
            rendered.report.presentation_frame_digest
        )
        .into());
    }

    let presentation = load_presentation_spec(&root.join(PRESENTATION))?;
    let exposure = presentation.exposure()?;
    let exposed = expose_scene_appearance_frame(&rendered.scene_frame, &exposure)
        .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
    let presentation_source = rendered.scene_frame.scene_appearance_digest.clone();

    let contact_dir = out_root.join("contact");
    std::fs::create_dir_all(&contact_dir)?;
    let mut candidate_ids = Vec::new();
    let mut results = Vec::new();

    for (rank, cand) in candidates.iter().enumerate() {
        candidate_ids.push(cand.id.clone());
        let dir = out_root.join("candidates").join(&cand.id);
        std::fs::create_dir_all(&dir)?;
        write_optical_preset_toml(&dir.join("optical-preset.toml"), &cand.spec, &cand.label)?;

        let optical = apply_optical_effects(&exposed, &cand.spec)
            .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
        let presented =
            present_optical_exposed_frame(&optical, &presentation, &presentation_source)
                .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
        write_beauty_png(&dir.join("beauty-scene-srgb16.png"), &presented)?;

        // Highlight-source diagnostic (encode highlight as exposed linear).
        let hs = highlight_source_frame(&exposed, &cand.spec)
            .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
        let mut hs_pix = Vec::with_capacity(hs.len());
        for rgb in &hs {
            if rgb.r == 0.0 && rgb.g == 0.0 && rgb.b == 0.0 {
                hs_pix.push(ExposedLinearPixel::Black);
            } else {
                hs_pix.push(ExposedLinearPixel::ExposedLinear {
                    rgb: *rgb,
                    count_as_lit: true,
                });
            }
        }
        let hs_pres = present_exposed_linear_rgb(
            optical.width,
            optical.height,
            &hs_pix,
            presentation.gamut_operator()?,
            presentation.tone_operator()?,
            "highlight-source-diagnostic",
            &presented.presentation_spec_digest,
        )
        .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
        write_beauty_png(&dir.join("highlight-source-srgb16.png"), &hs_pres)?;

        // Halo-only: bloom contribution approximated as optical - (exposed - removed) is complex;
        // write metrics + optical composite linear digest instead.
        let opt_digest = optical_effects_spec_digest(&cand.spec)?;
        let summary = serde_json::json!({
            "rank": rank,
            "candidate_id": cand.id,
            "label": cand.label,
            "enabled": cand.spec.enabled,
            "optical_effects_spec_digest": opt_digest,
            "optical_linear_frame_digest": optical.optical_linear_frame_digest,
            "presentation_frame_digest": presented.presentation_frame_digest,
            "authority_label": AUTHORITY_LABEL,
            "metrics": optical.metrics,
        });
        std::fs::write(
            dir.join("candidate-report.json"),
            serde_json::to_string_pretty(&summary)?,
        )?;
        std::fs::write(
            contact_dir.join(format!("{:02}-{}.json", rank, cand.id)),
            serde_json::to_string_pretty(&summary)?,
        )?;
        results.push(summary);
    }

    let optical_frozen = root
        .join("presets/optical/gargantua-optical-v1.toml")
        .is_file();
    let (status, stop_reason, note) = if optical_frozen {
        (
            "STOP_FOR_OWNER_OPTICAL_RECONFIRMATION",
            "D2-C1 horizon-spill presentation fix requires owner reconfirm of optical candidate",
            "Search universe unchanged. Historical owner pick o05 remains provisional until reconfirm. Diffraction deferred to 2D2B.",
        )
    } else {
        (
            "STOP_FOR_OWNER_OPTICAL_SELECTION",
            "D2-A9 owner must select optical candidate ID before freeze",
            "Optical ON digests are PRESENTATION_OPTICAL_EFFECTS_NOT_SCIENTIFIC_AUTHORITY. Hero OFF remains fae0afdd… exact. Diffraction deferred to 2D2B.",
        )
    };

    let phase = PhaseAReport {
        gate: "gate-2d2-optical-effects",
        phase: "PHASE_A",
        status,
        stop_reason,
        optical_search_spec_digest: spec_digest.clone(),
        candidate_count: candidates.len(),
        hero_off_presentation_frame_digest: rendered.report.presentation_frame_digest.clone(),
        hero_off_exact,
        candidate_ids: candidate_ids.clone(),
        note,
    };
    std::fs::write(
        out_root.join("phase-a-report.json"),
        serde_json::to_string_pretty(&phase)?,
    )?;
    std::fs::write(
        out_root.join("candidate-results.json"),
        serde_json::to_string_pretty(&results)?,
    )?;
    if optical_frozen {
        std::fs::write(
            out_root.join("OWNER_OPTICAL_RECONFIRMATION.md"),
            format!(
                r#"# STOP_FOR_OWNER_OPTICAL_RECONFIRMATION (D2-C1)

Status: PENDING

Corrected o00–o07 contact sheet after Horizon spill presentation fix.
Search digest unchanged. Historical owner pick remains `o05` provisional.

## Candidates

{}

Reply with one `candidate_id` after visual reconfirm. Do not treat prior Phase B ON pins as current authority until then.
"#,
                candidate_ids
                    .iter()
                    .enumerate()
                    .map(|(i, id)| {
                        let label = candidates
                            .iter()
                            .find(|c| &c.id == id)
                            .map(|c| c.label.as_str())
                            .unwrap_or("");
                        format!("{}. `{id}` — {label}", i + 1)
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        )?;
    } else {
        std::fs::write(
            out_root.join("OWNER_OPTICAL_SELECTION.md"),
            format!(
                r#"# STOP_FOR_OWNER_OPTICAL_SELECTION (D2-A9)

Phase A complete. Hero OFF path is bit-exact (`fae0afdd…`).

## Candidates (hand-designed; not a cinematic score)

{}

## How to select

Reply with one `candidate_id` (e.g. `o03`). Phase B will freeze
`presets/optical/gargantua-optical-v1.toml` and run clean authoritative evaluate.

Diffraction / starburst remain deferred to 2D2B.
"#,
                candidate_ids
                    .iter()
                    .enumerate()
                    .map(|(i, id)| {
                        let label = candidates
                            .iter()
                            .find(|c| &c.id == id)
                            .map(|c| c.label.as_str())
                            .unwrap_or("");
                        format!("{}. `{id}` — {label}", i + 1)
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        )?;
    }

    println!("{}", serde_json::to_string_pretty(&phase)?);
    Err(status.into())
}

/// Parse explicit numerical budget for optical-preview (never inferred from resolution).
pub fn parse_preview_numerical_budget(
    label: &str,
) -> Result<DiagnosticNumericalBudget, Box<dyn std::error::Error>> {
    match label {
        "gate" | "gate-1b2-diagnostic-v1" => Ok(DiagnosticNumericalBudget::Gate),
        "highres" | "gate-1b2-diagnostic-highres-v1" => Ok(DiagnosticNumericalBudget::HighRes),
        other => Err(format!("unknown --numerical-budget {other:?}; expected gate|highres").into()),
    }
}

/// One-shot optical beauty at custom resolution (owner preview; not authoritative).
pub fn run_preview(
    optical_preset: &str,
    width: u32,
    height: u32,
    output_dir: &str,
    threads: Option<usize>,
    camera: Option<&str>,
    numerical_budget: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::optical_search::load_optical_preset_toml;

    let root = workspace_root()?;
    let out = if std::path::Path::new(output_dir).is_absolute() {
        PathBuf::from(output_dir)
    } else {
        root.join(output_dir)
    };
    std::fs::create_dir_all(&out)?;

    let camera_path = camera.unwrap_or(HERO_CAMERA);
    let optical = load_optical_preset_toml(&root.join(optical_preset))?;
    let budget = parse_preview_numerical_budget(numerical_budget)?;

    let rendered = render(
        PHYSICAL,
        APPEARANCE,
        PRESENTATION,
        None,
        Some(width),
        Some(height),
        out.to_str().ok_or("path")?,
        true,
        CliExecution::Parallel,
        threads.or(Some(8)),
        false,
        false,
        Some(camera_path),
        true,
        budget,
    )?;

    let presentation = load_presentation_spec(&root.join(PRESENTATION))?;
    let exposure = presentation.exposure()?;
    let exposed = expose_scene_appearance_frame(&rendered.scene_frame, &exposure)
        .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
    let optical_frame = apply_optical_effects(&exposed, &optical)
        .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
    let presented = present_optical_exposed_frame(
        &optical_frame,
        &presentation,
        &rendered.scene_frame.scene_appearance_digest,
    )
    .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
    write_beauty_png(&out.join("beauty-scene-srgb16.png"), &presented)?;

    let report = serde_json::json!({
        "optical_preset": optical_preset,
        "optical_preset_id": optical.optical_preset_id,
        "width": width,
        "height": height,
        "camera": camera_path,
        "numerical_budget": match budget {
            DiagnosticNumericalBudget::Gate => "gate-1b2-diagnostic-v1",
            DiagnosticNumericalBudget::HighRes => "gate-1b2-diagnostic-highres-v1",
        },
        "numerical_budget_explicit": numerical_budget,
        "optical_effects_spec_digest": optical_effects_spec_digest(&optical)?,
        "optical_linear_frame_digest": optical_frame.optical_linear_frame_digest,
        "presentation_frame_digest": presented.presentation_frame_digest,
        "metrics": optical_frame.metrics,
        "authority_label": AUTHORITY_LABEL,
        "note": "owner preview; not scientific authority. highres (λ=400) requires explicit --numerical-budget highres.",
    });
    std::fs::write(
        out.join("optical-preview-report.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[cfg(test)]
mod preview_budget_tests {
    use super::*;

    #[test]
    fn preview_budget_defaults_and_aliases() {
        assert_eq!(
            parse_preview_numerical_budget("gate").unwrap(),
            DiagnosticNumericalBudget::Gate
        );
        assert_eq!(
            parse_preview_numerical_budget("highres").unwrap(),
            DiagnosticNumericalBudget::HighRes
        );
        assert!(parse_preview_numerical_budget("auto").is_err());
        assert!(parse_preview_numerical_budget("1024").is_err());
    }
}
