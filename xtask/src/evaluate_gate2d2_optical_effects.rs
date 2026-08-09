//! Gate 2D2 optical-effects evaluator — Phase A stop, D2-C1/C2 reconfirm, or Phase B PASS.

use crate::build_meta::{require_release_execution, BuildExecutionMetadata};
use crate::diagnostic_scene::DiagnosticNumericalBudget;
use crate::optical_search::{
    expand_optical_candidates, load_optical_preset_toml, load_optical_search_spec,
    optical_search_spec_digest,
};
use crate::render_scene_appearance::render;
use crate::render_tier::DiagnosticRenderTier;
use crate::trace_outcome_map::CliExecution;
use relativity_render::optical_effects_spec_digest;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::Command;

const REF_COLOR_2C1: &str = "16663188fad338c0fc8197dddd8268bd705f817b165a35853b16b211c7635793";
const REF_PAYLOAD_2C1: &str = "d317c517661a64f8ffdacead3dd222370056abc8eed81706d660bc4ebda81cf5";
const REF_PRESENTATION_SPEC: &str =
    "e6639e75d67156852f8f064e7ef9f4f2b82ab8018b707399c851522780a6dd49";
const REF_SCENE_2D1: &str = "68b555442c277c8eb95c1562568c24746fb2489c174730350671d5567cf43cd0";
const REF_IDENTITY_2D0: &str = "f8e103239a331796bd474ff121627eecd0781f31c840f46d9f2d3a85c8d1e87b";
const REF_HERO_OFF: &str = "fae0afdd2b16a1ff8c086303edbf633e675595f6e81620dde483e690e7266544";
const REF_OPTICAL_SEARCH: &str = "4761fa14d4009c76fe07fb96b04310c84fff53389cb46e6545080836fad5793e";
const OWNER_SELECTED_CANDIDATE: &str = "o05";
const FROZEN_OPTICAL_PRESET: &str = "presets/optical/gargantua-optical-v1.toml";
const RECONFIRM_MARKER: &str = "artifacts/gate-2d2-optical-effects/OWNER_OPTICAL_RECONFIRMATION.md";

/// Phase B pins — frozen at D2-C1 corrected production implementation (gate 128² hero+optical).
/// Spec + pre-tone linear unchanged vs prior freeze; presentation digests Horizon spill beauty.
const REF_OPTICAL_EFFECTS_SPEC: &str =
    "e41d5c394d0056dc6738b75d42b3d0e1e19656eda5e82e542efaf01a8423972e";
const REF_OPTICAL_LINEAR: &str = "110e11afa4104df4ac25b6b0d000b407277745ed91aad13270095e931b916958";
const REF_OPTICAL_PRESENTATION: &str =
    "0e8f98d0b1358d894aa71c7dfe9f2b0974dff6984ae6c5eb0d7f48f459d7f539";

#[derive(Serialize, Clone)]
struct Check {
    name: String,
    status: String,
    detail: String,
}

#[derive(Serialize)]
struct Gate2d2Eval {
    gate: String,
    phase: String,
    result: String,
    authoritative: bool,
    commit: String,
    dirty: bool,
    dirty_detail: String,
    owner_optical_selection: String,
    owner_optical_selection_pending: bool,
    optical_frozen: bool,
    authority_label: String,
    scientific_inheritance: String,
    presentation_inheritance: String,
    optical_pipeline: String,
    build: BuildExecutionMetadata,
    checks: Vec<Check>,
    content_digest_excluding_digest_field: String,
}

pub fn evaluate() -> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let build = BuildExecutionMetadata::current();
    require_release_execution(&build)?;
    let commit = git_stdout(&root, &["rev-parse", "HEAD"])?;
    let (dirty, dirty_detail) = porcelain_dirty(&root)?;

    let mut checks = Vec::new();
    push(
        &mut checks,
        "worktree_clean",
        !dirty,
        if dirty {
            format!("dirty: {dirty_detail}")
        } else {
            "clean".into()
        },
    );
    push(
        &mut checks,
        "self_release",
        build.is_optimized_release_execution(),
        format!("{:?}", build.cargo_profile),
    );
    let fmt = Command::new("cargo")
        .current_dir(&root)
        .args(["fmt", "--all", "--", "--check"])
        .status()?;
    push(&mut checks, "fmt", fmt.success(), format!("exit={fmt}"));

    let search =
        load_optical_search_spec(&root.join("presets/optical/optical-search-spec-v1.toml"))?;
    let candidates = expand_optical_candidates(&search)?;
    let spec_digest = optical_search_spec_digest(&search);
    push(
        &mut checks,
        "a9_candidate_count_bounded",
        candidates.len() >= 6 && candidates.len() <= search.max_candidates,
        format!("n={} max={}", candidates.len(), search.max_candidates),
    );
    push(
        &mut checks,
        "a6_guidance_label",
        search.guidance_label == "SEARCH_GUIDANCE_NOT_GATE_TRUTH",
        search.guidance_label.clone(),
    );
    push(
        &mut checks,
        "optical_search_spec_digest_exact",
        spec_digest == REF_OPTICAL_SEARCH,
        format!("got={spec_digest} want={REF_OPTICAL_SEARCH}"),
    );
    push(
        &mut checks,
        "a4_no_diffraction_in_v1_candidates",
        candidates
            .iter()
            .all(|c| c.spec.composite_model_id == relativity_render::OPTICAL_COMPOSITE_MODEL_ID),
        "redistributive-highlight-psf-v1 only".into(),
    );
    // D2-C2: fresh Gate 2D0 identity path (same oracle as Gate 2D1 A5), not a weak pin-length check.
    let identity = render(
        "presets/gargantua-physical-v1.toml",
        "presets/appearance/gargantua-scene-identity-v1.toml",
        "presets/presentation/gargantua-cinematic-v1.toml",
        Some(DiagnosticRenderTier::Gate),
        None,
        None,
        "artifacts/gate-2d2-optical-effects/identity-eval",
        true,
        CliExecution::Parallel,
        Some(8),
        false,
        false,
        None,
        true,
        DiagnosticNumericalBudget::Gate,
    )?;
    push(
        &mut checks,
        "d2c2_identity_scene_flag",
        identity.report.identity_scene,
        format!("{}", identity.report.identity_scene),
    );
    push(
        &mut checks,
        "d2c2_2d0_identity_presentation_frame",
        identity.report.presentation_frame_digest == REF_IDENTITY_2D0,
        identity.report.presentation_frame_digest.clone(),
    );
    push(
        &mut checks,
        "d2c2_identity_physical_color",
        identity.report.source_physical_color_digest == REF_COLOR_2C1,
        identity.report.source_physical_color_digest.clone(),
    );
    push(
        &mut checks,
        "d2c2_identity_payload",
        identity.report.source_payload_sha256 == REF_PAYLOAD_2C1,
        identity.report.source_payload_sha256.clone(),
    );

    // Baseline OFF (2D1 scene + 2C1 color/payload + 2D0 presentation spec).
    let baseline = render(
        "presets/gargantua-physical-v1.toml",
        "presets/appearance/gargantua-scene-v1.toml",
        "presets/presentation/gargantua-cinematic-v1.toml",
        Some(DiagnosticRenderTier::Gate),
        None,
        None,
        "artifacts/gate-2d2-optical-effects/baseline-eval",
        true,
        CliExecution::Parallel,
        Some(8),
        false,
        false,
        Some("presets/camera/gargantua-baseline-v1.toml"),
        true,
        DiagnosticNumericalBudget::Gate,
    )?;
    push(
        &mut checks,
        "baseline_off_render_ok",
        true,
        "fresh baseline render".into(),
    );
    push(
        &mut checks,
        "a1_baseline_off_presentation_frame",
        baseline.report.presentation_frame_digest == REF_SCENE_2D1,
        baseline.report.presentation_frame_digest.clone(),
    );
    push(
        &mut checks,
        "a2_baseline_physical_color",
        baseline.report.source_physical_color_digest == REF_COLOR_2C1,
        baseline.report.source_physical_color_digest.clone(),
    );
    push(
        &mut checks,
        "a2_baseline_payload",
        baseline.report.source_payload_sha256 == REF_PAYLOAD_2C1,
        baseline.report.source_payload_sha256.clone(),
    );
    push(
        &mut checks,
        "inherit_presentation_spec",
        baseline.report.presentation_spec_digest == REF_PRESENTATION_SPEC,
        baseline.report.presentation_spec_digest.clone(),
    );

    // D2-C2: hero OFF must be freshly rendered at this commit (Phase-A artifacts are historical only).
    let hero_off = render(
        "presets/gargantua-physical-v1.toml",
        "presets/appearance/gargantua-scene-v1.toml",
        "presets/presentation/gargantua-cinematic-v1.toml",
        Some(DiagnosticRenderTier::Gate),
        None,
        None,
        "artifacts/gate-2d2-optical-effects/hero-off-eval",
        true,
        CliExecution::Parallel,
        Some(8),
        false,
        false,
        Some("presets/camera/gargantua-hero-v1.toml"),
        true,
        DiagnosticNumericalBudget::Gate,
    )?;
    push(
        &mut checks,
        "d2c2_hero_off_fresh_exact",
        hero_off.report.presentation_frame_digest == REF_HERO_OFF,
        hero_off.report.presentation_frame_digest.clone(),
    );
    // Keep live hero-off tree in sync for Phase-A tooling; evaluator authority is hero-off-eval.
    let _ = std::fs::create_dir_all(root.join("artifacts/gate-2d2-optical-effects/hero-off"));
    for name in [
        "appearance-report.json",
        "beauty-scene-srgb16.png",
        "scene-appearance-meta.json",
    ] {
        let src = root
            .join("artifacts/gate-2d2-optical-effects/hero-off-eval")
            .join(name);
        let dst = root
            .join("artifacts/gate-2d2-optical-effects/hero-off")
            .join(name);
        if src.is_file() {
            let _ = std::fs::copy(&src, &dst);
        }
    }

    // D2-C3: Phase-A artifacts are historical/search evidence only.
    // Presence is diagnostic; absence must not veto authoritative Phase B PASS.
    let phase_a = root.join("artifacts/gate-2d2-optical-effects/phase-a-report.json");
    let phase_present = phase_a.is_file();
    if phase_present {
        push_diagnostic(
            &mut checks,
            "phase_a_artifacts_present",
            true,
            "phase-a-report present (historical/search evidence; not gate authority)".into(),
        );
        let pa: serde_json::Value = serde_json::from_slice(&std::fs::read(&phase_a)?)?;
        push_diagnostic(
            &mut checks,
            "phase_a_search_digest_match",
            pa["optical_search_spec_digest"].as_str() == Some(spec_digest.as_str()),
            format!("{}", pa["optical_search_spec_digest"]),
        );
        push_diagnostic(
            &mut checks,
            "phase_a_historical_hero_off_note",
            pa["hero_off_presentation_frame_digest"].as_str() == Some(REF_HERO_OFF),
            format!(
                "historical={} authority=d2c2_hero_off_fresh_exact",
                pa["hero_off_presentation_frame_digest"]
                    .as_str()
                    .unwrap_or("")
            ),
        );
    } else {
        push_diagnostic(
            &mut checks,
            "phase_a_artifacts_present",
            false,
            "absent — diagnostic only; fresh OFF/ON renders remain authoritative".into(),
        );
    }
    push(
        &mut checks,
        "d2c3_phase_a_not_required_for_phase_b",
        true,
        "Phase-A artifacts do not veto Phase B PASS".into(),
    );

    let optical_path = root.join(FROZEN_OPTICAL_PRESET);
    let optical_frozen = optical_path.is_file();
    let reconfirm_pending = owner_optical_reconfirmation_pending(&root);

    if !optical_frozen {
        push(
            &mut checks,
            "a9_optical_not_frozen_before_owner_selection",
            true,
            "optical absent (expected Phase A)".into(),
        );
        if phase_present {
            let pa: serde_json::Value = serde_json::from_slice(&std::fs::read(&phase_a)?)?;
            push_diagnostic(
                &mut checks,
                "phase_a_status_stop",
                pa["status"].as_str() == Some("STOP_FOR_OWNER_OPTICAL_SELECTION")
                    || pa["status"].as_str() == Some("STOP_FOR_OWNER_OPTICAL_RECONFIRMATION"),
                pa["status"].as_str().unwrap_or("").into(),
            );
        }
    } else {
        push(
            &mut checks,
            "a9_optical_frozen_after_owner_selection",
            true,
            "optical preset present".into(),
        );
        let frozen = load_optical_preset_toml(&optical_path)?;
        let frozen_digest = optical_effects_spec_digest(&frozen)?;
        let o05 = candidates
            .iter()
            .find(|c| c.id == OWNER_SELECTED_CANDIDATE)
            .ok_or("owner candidate o05 missing from search universe")?;
        let params_ok = frozen.enabled
            && frozen.threshold_stops_above_middle_gray
                == o05.spec.threshold_stops_above_middle_gray
            && frozen.knee_width_stops == o05.spec.knee_width_stops
            && frozen.redistribution_strength == o05.spec.redistribution_strength
            && frozen.w_core == o05.spec.w_core
            && frozen.w_bloom == o05.spec.w_bloom
            && frozen.w_veil == o05.spec.w_veil
            && frozen.sigma_core_fraction == o05.spec.sigma_core_fraction
            && frozen.sigma_bloom_fraction == o05.spec.sigma_bloom_fraction
            && frozen.sigma_veil_fraction == o05.spec.sigma_veil_fraction
            && frozen.composite_model_id == o05.spec.composite_model_id;
        push(
            &mut checks,
            "frozen_optical_params_match_o05",
            params_ok,
            format!(
                "preset_id={} historical_owner_pick={}",
                frozen.optical_preset_id, OWNER_SELECTED_CANDIDATE
            ),
        );
        push(
            &mut checks,
            "frozen_optical_preset_id",
            frozen.optical_preset_id == "gargantua-optical-v1",
            frozen.optical_preset_id.clone(),
        );
        push(
            &mut checks,
            "optical_effects_spec_digest",
            is_real_hex_pin(REF_OPTICAL_EFFECTS_SPEC) && frozen_digest == REF_OPTICAL_EFFECTS_SPEC,
            format!("got={frozen_digest} want={REF_OPTICAL_EFFECTS_SPEC}"),
        );

        if reconfirm_pending {
            push(
                &mut checks,
                "d2c1_owner_optical_reconfirmation_pending",
                true,
                "D2-C1 corrected contact awaits owner reconfirm; ON pins not authoritative".into(),
            );
            let hero_off_ok = check_pass(&checks, "d2c2_hero_off_fresh_exact");
            push(
                &mut checks,
                "off_bypass_hero_reference_exact",
                hero_off_ok,
                REF_HERO_OFF.into(),
            );
        } else {
            // Canonical hero + optical ON at gate 128² (authority; not highres).
            let on_status = Command::new("cargo")
                .current_dir(&root)
                .args([
                    "run",
                    "--release",
                    "-p",
                    "xtask",
                    "--",
                    "optical-preview",
                    "--optical",
                    FROZEN_OPTICAL_PRESET,
                    "--width",
                    "128",
                    "--height",
                    "128",
                    "--output-dir",
                    "artifacts/gate-2d2-optical-effects/hero-optical-eval",
                    "--threads",
                    "8",
                    "--camera",
                    "presets/camera/gargantua-hero-v1.toml",
                    "--numerical-budget",
                    "gate",
                ])
                .status()?;
            push(
                &mut checks,
                "hero_optical_on_render_ok",
                on_status.success(),
                format!("exit={on_status}"),
            );
            let on_report_path = root.join(
                "artifacts/gate-2d2-optical-effects/hero-optical-eval/optical-preview-report.json",
            );
            let on_report: serde_json::Value = if on_report_path.is_file() {
                serde_json::from_slice(&std::fs::read(&on_report_path)?)?
            } else {
                serde_json::json!({})
            };
            let lin = on_report["optical_linear_frame_digest"]
                .as_str()
                .unwrap_or("");
            let frame = on_report["presentation_frame_digest"]
                .as_str()
                .unwrap_or("");
            let auth = on_report["authority_label"].as_str().unwrap_or("");
            let budget = on_report["numerical_budget"].as_str().unwrap_or("");
            push(
                &mut checks,
                "optical_authority_label",
                auth == relativity_render::AUTHORITY_LABEL,
                auth.into(),
            );
            push(
                &mut checks,
                "optical_eval_uses_gate_budget",
                budget == "gate-1b2-diagnostic-v1",
                budget.into(),
            );
            push(
                &mut checks,
                "optical_linear_frame_digest",
                is_real_hex_pin(REF_OPTICAL_LINEAR) && lin == REF_OPTICAL_LINEAR,
                format!("got={lin} want={REF_OPTICAL_LINEAR}"),
            );
            push(
                &mut checks,
                "optical_presentation_frame_digest",
                is_real_hex_pin(REF_OPTICAL_PRESENTATION) && frame == REF_OPTICAL_PRESENTATION,
                format!("got={frame} want={REF_OPTICAL_PRESENTATION}"),
            );
            push(
                &mut checks,
                "optical_on_finite_metrics",
                on_report["metrics"]["peak_linear_y_after"]
                    .as_f64()
                    .is_some_and(|v| v.is_finite() && v >= 0.0)
                    && on_report["metrics"]["artistic_energy_gain"]
                        .as_f64()
                        .is_some_and(|v| v.is_finite()),
                "peak/energy finite".into(),
            );
            let hero_off_ok = check_pass(&checks, "d2c2_hero_off_fresh_exact");
            push(
                &mut checks,
                "off_bypass_hero_reference_exact",
                hero_off_ok,
                REF_HERO_OFF.into(),
            );
        }
    }

    let sci_ok = check_pass(&checks, "a2_baseline_physical_color")
        && check_pass(&checks, "a2_baseline_payload")
        && check_pass(&checks, "d2c2_identity_physical_color")
        && check_pass(&checks, "d2c2_identity_payload");
    let pres_ok = check_pass(&checks, "a1_baseline_off_presentation_frame")
        && check_pass(&checks, "inherit_presentation_spec")
        && check_pass(&checks, "d2c2_2d0_identity_presentation_frame")
        && check_pass(&checks, "d2c2_hero_off_fresh_exact");

    let (phase, result, authoritative, pending, opt_pipeline) =
        if optical_frozen && reconfirm_pending {
            let core_ok = sci_ok
                && pres_ok
                && check_pass(&checks, "frozen_optical_params_match_o05")
                && check_pass(&checks, "a4_no_diffraction_in_v1_candidates")
                && check_pass(&checks, "optical_search_spec_digest_exact");
            // Tolerate dirty worktree during D2-C1/C2 implementation stop; ON pins are deferred.
            let blocking_fail = checks.iter().any(|c| {
                c.status == "FAIL"
                    && c.name != "worktree_clean"
                    && c.name != "optical_effects_spec_digest"
                    && !is_phase_a_diagnostic(&c.name)
            });
            if core_ok && !blocking_fail {
                (
                    "PHASE_B",
                    "STOP_FOR_OWNER_OPTICAL_RECONFIRMATION",
                    false,
                    true,
                    "OPTICAL_PIPELINE_AWAITING_RECONFIRMATION",
                )
            } else {
                ("PHASE_B", "FAIL", false, true, "OPTICAL_PIPELINE_FAIL")
            }
        } else if optical_frozen {
            let opt_ok = check_pass(&checks, "frozen_optical_params_match_o05")
                && check_pass(&checks, "optical_effects_spec_digest")
                && check_pass(&checks, "optical_linear_frame_digest")
                && check_pass(&checks, "optical_presentation_frame_digest")
                && check_pass(&checks, "optical_authority_label")
                && check_pass(&checks, "hero_optical_on_render_ok")
                && check_pass(&checks, "optical_eval_uses_gate_budget")
                && check_pass(&checks, "optical_search_spec_digest_exact")
                && check_pass(&checks, "a4_no_diffraction_in_v1_candidates")
                && check_pass(&checks, "d2c3_phase_a_not_required_for_phase_b");
            // D2-C3: Phase-A historical diagnostics never veto Phase B.
            let all_pass = checks
                .iter()
                .filter(|c| !is_phase_a_diagnostic(&c.name))
                .all(|c| c.status == "PASS");
            if all_pass && sci_ok && pres_ok && opt_ok {
                ("PHASE_B", "PASS", true, false, "OPTICAL_PIPELINE_PASS")
            } else {
                ("PHASE_B", "FAIL", false, false, "OPTICAL_PIPELINE_FAIL")
            }
        } else {
            let opt_ok = check_pass(&checks, "a9_optical_not_frozen_before_owner_selection")
                && check_pass(&checks, "a4_no_diffraction_in_v1_candidates");
            let all_pass = checks
                .iter()
                .filter(|c| !is_phase_a_diagnostic(&c.name))
                .all(|c| c.status == "PASS");
            let phase_a_complete = phase_present
                && checks
                    .iter()
                    .filter(|c| c.name.starts_with("phase_a_"))
                    .all(|c| c.status == "DIAGNOSTIC_PASS" || c.status == "PASS")
                && check_pass(&checks, "d2c2_hero_off_fresh_exact")
                && check_pass(&checks, "a9_optical_not_frozen_before_owner_selection");
            if all_pass && phase_a_complete && opt_ok {
                (
                    "PHASE_A",
                    "PHASE_A_COMPLETE_AWAITING_OWNER_OPTICAL_SELECTION",
                    false,
                    true,
                    "OPTICAL_PIPELINE_PHASE_A_PASS",
                )
            } else if all_pass && !phase_present {
                (
                    "PHASE_A",
                    "PHASE_A_INFRA_PASS_RUN_OPTICAL_SEARCH",
                    false,
                    true,
                    "OPTICAL_PIPELINE_PHASE_A_PASS",
                )
            } else {
                ("PHASE_A", "FAIL", false, true, "OPTICAL_PIPELINE_FAIL")
            }
        };

    let mut report = Gate2d2Eval {
        gate: "gate-2d2-optical-effects".into(),
        phase: phase.into(),
        result: result.into(),
        authoritative,
        commit: commit.trim().into(),
        dirty,
        dirty_detail,
        owner_optical_selection: if optical_frozen {
            if reconfirm_pending {
                format!("{OWNER_SELECTED_CANDIDATE}_HISTORICAL_AWAITING_RECONFIRM")
            } else {
                OWNER_SELECTED_CANDIDATE.into()
            }
        } else {
            "PENDING".into()
        },
        owner_optical_selection_pending: pending,
        optical_frozen,
        authority_label: relativity_render::AUTHORITY_LABEL.into(),
        scientific_inheritance: if sci_ok {
            "SCIENTIFIC_INHERITANCE_PASS"
        } else {
            "SCIENTIFIC_INHERITANCE_FAIL"
        }
        .into(),
        presentation_inheritance: if pres_ok {
            "PRESENTATION_INHERITANCE_PASS"
        } else {
            "PRESENTATION_INHERITANCE_FAIL"
        }
        .into(),
        optical_pipeline: opt_pipeline.into(),
        build,
        checks,
        content_digest_excluding_digest_field: String::new(),
    };
    let mut hasher = Sha256::new();
    let mut tmp = report.clone_for_digest();
    tmp.content_digest_excluding_digest_field.clear();
    hasher.update(serde_json::to_vec(&tmp)?);
    report.content_digest_excluding_digest_field = hex::encode(hasher.finalize());

    std::fs::create_dir_all(root.join("artifacts/gate-2d2-optical-effects"))?;
    std::fs::write(
        root.join("artifacts/gate-2d2-optical-effects/evaluate-report.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    println!("{}", serde_json::to_string_pretty(&report)?);

    if report.result == "FAIL" {
        return Err("gate-2d2-optical-effects FAIL".into());
    }
    if report.result == "PHASE_A_COMPLETE_AWAITING_OWNER_OPTICAL_SELECTION" {
        return Err("STOP_FOR_OWNER_OPTICAL_SELECTION".into());
    }
    if report.result == "STOP_FOR_OWNER_OPTICAL_RECONFIRMATION" {
        ensure_reconfirmation_marker(&root)?;
        return Err("STOP_FOR_OWNER_OPTICAL_RECONFIRMATION".into());
    }
    Ok(())
}

impl Gate2d2Eval {
    fn clone_for_digest(&self) -> Self {
        Self {
            gate: self.gate.clone(),
            phase: self.phase.clone(),
            result: self.result.clone(),
            authoritative: self.authoritative,
            commit: self.commit.clone(),
            dirty: self.dirty,
            dirty_detail: self.dirty_detail.clone(),
            owner_optical_selection: self.owner_optical_selection.clone(),
            owner_optical_selection_pending: self.owner_optical_selection_pending,
            optical_frozen: self.optical_frozen,
            authority_label: self.authority_label.clone(),
            scientific_inheritance: self.scientific_inheritance.clone(),
            presentation_inheritance: self.presentation_inheritance.clone(),
            optical_pipeline: self.optical_pipeline.clone(),
            build: self.build.clone(),
            checks: self.checks.clone(),
            content_digest_excluding_digest_field: String::new(),
        }
    }
}

fn is_real_hex_pin(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit()) && !s.starts_with("PLACEHOLDER")
}

fn owner_optical_reconfirmation_pending(root: &Path) -> bool {
    let path = root.join(RECONFIRM_MARKER);
    if !path.is_file() {
        // No active reconfirmation request (CI / clean trees after owner closure).
        return false;
    }
    let Ok(text) = std::fs::read_to_string(&path) else {
        return false;
    };
    let upper = text.to_ascii_uppercase();
    if upper.contains("STATUS: RECONFIRMED") || upper.contains("STATUS=RECONFIRMED") {
        return false;
    }
    upper.contains("STATUS: PENDING") || upper.contains("STATUS=PENDING")
}

fn ensure_reconfirmation_marker(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let path = root.join(RECONFIRM_MARKER);
    if path.is_file() {
        return Ok(());
    }
    std::fs::write(
        &path,
        r#"# OWNER_OPTICAL_RECONFIRMATION (D2-C1)

Status: PENDING

D2-C1 corrected Horizon spill presentation semantics require owner
reconfirmation of the optical candidate after the refreshed o00–o07
contact sheet.

Historical owner pick: `o05` (highlight-focused) — provisional only.

To clear this gate after visual reconfirm, set:

```text
Status: RECONFIRMED
candidate_id: <oNN>
```

Do not update authoritative ON pins until reconfirmation.
"#,
    )?;
    Ok(())
}

fn is_phase_a_diagnostic(name: &str) -> bool {
    name.starts_with("phase_a_")
}

fn check_pass(checks: &[Check], name: &str) -> bool {
    checks
        .iter()
        .find(|c| c.name == name)
        .is_some_and(|c| c.status == "PASS")
}

fn push(checks: &mut Vec<Check>, name: &str, ok: bool, detail: String) {
    checks.push(Check {
        name: name.into(),
        status: if ok { "PASS" } else { "FAIL" }.into(),
        detail,
    });
}

/// Historical Phase-A evidence: never a FAIL that can veto Phase B authority.
fn push_diagnostic(checks: &mut Vec<Check>, name: &str, ok: bool, detail: String) {
    checks.push(Check {
        name: name.into(),
        status: if ok {
            "DIAGNOSTIC_PASS".into()
        } else {
            "DIAGNOSTIC_ABSENT_OR_MISMATCH".into()
        },
        detail,
    });
}

fn porcelain_dirty(root: &Path) -> Result<(bool, String), Box<dyn std::error::Error>> {
    let out = Command::new("git")
        .current_dir(root)
        .args(["status", "--porcelain"])
        .output()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let tracked = text
        .lines()
        .filter(|l| {
            let path = l.get(3..).unwrap_or("");
            !path.starts_with("artifacts/")
        })
        .collect::<Vec<_>>();
    Ok((!tracked.is_empty(), tracked.join("; ")))
}

fn git_stdout(root: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let out = Command::new("git").current_dir(root).args(args).output()?;
    if !out.status.success() {
        return Err("git command failed".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn workspace_root() -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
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
