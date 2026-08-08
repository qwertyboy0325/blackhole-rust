//! Gate 2D2 Phase A evaluator — OFF exact + optical search evidence; awaits owner pick.

use crate::build_meta::{require_release_execution, BuildExecutionMetadata};
use crate::optical_search::{
    expand_optical_candidates, load_optical_search_spec, optical_search_spec_digest,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::Command;

const REF_COLOR_2C1: &str = "16663188fad338c0fc8197dddd8268bd705f817b165a35853b16b211c7635793";
const REF_PAYLOAD_2C1: &str = "d317c517661a64f8ffdacead3dd222370056abc8eed81706d660bc4ebda81cf5";
const REF_PRESENTATION_SPEC: &str =
    "e6639e75d67156852f8f064e7ef9f4f2b82ab8018b707399c851522780a6dd49";
const REF_SCENE_2D1: &str = "68b555442c277c8eb95c1562568c24746fb2489c174730350671d5567cf43cd0";
const REF_HERO_OFF: &str = "fae0afdd2b16a1ff8c086303edbf633e675595f6e81620dde483e690e7266544";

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
    owner_optical_selection_pending: bool,
    optical_frozen: bool,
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
        "optical_search_spec_digest_stable",
        spec_digest.len() == 64,
        spec_digest.clone(),
    );
    push(
        &mut checks,
        "a4_no_diffraction_in_v1_candidates",
        candidates
            .iter()
            .all(|c| c.spec.composite_model_id == relativity_render::OPTICAL_COMPOSITE_MODEL_ID),
        "redistributive-highlight-psf-v1 only".into(),
    );

    // Baseline OFF
    let st = Command::new("cargo")
        .current_dir(&root)
        .args([
            "run",
            "--release",
            "-p",
            "xtask",
            "--",
            "render-scene-appearance",
            "--preset",
            "presets/gargantua-physical-v1.toml",
            "--appearance",
            "presets/appearance/gargantua-scene-v1.toml",
            "--presentation",
            "presets/presentation/gargantua-cinematic-v1.toml",
            "--camera",
            "presets/camera/gargantua-baseline-v1.toml",
            "--tier",
            "gate",
            "--output-dir",
            "artifacts/gate-2d2-optical-effects/baseline-eval",
            "--execution",
            "parallel",
            "--threads",
            "8",
            "--require-release",
            "--no-env-reference",
        ])
        .status()?;
    push(
        &mut checks,
        "baseline_off_render_ok",
        st.success(),
        format!("exit={st}"),
    );
    let baserep: serde_json::Value = serde_json::from_slice(&std::fs::read(
        root.join("artifacts/gate-2d2-optical-effects/baseline-eval/appearance-report.json"),
    )?)?;
    push(
        &mut checks,
        "a1_baseline_off_presentation_frame",
        baserep["presentation_frame_digest"].as_str() == Some(REF_SCENE_2D1),
        baserep["presentation_frame_digest"]
            .as_str()
            .unwrap_or("")
            .into(),
    );
    push(
        &mut checks,
        "a2_baseline_physical_color",
        baserep["source_physical_color_digest"].as_str() == Some(REF_COLOR_2C1),
        baserep["source_physical_color_digest"]
            .as_str()
            .unwrap_or("")
            .into(),
    );
    push(
        &mut checks,
        "a2_baseline_payload",
        baserep["source_payload_sha256"].as_str() == Some(REF_PAYLOAD_2C1),
        baserep["source_payload_sha256"]
            .as_str()
            .unwrap_or("")
            .into(),
    );
    push(
        &mut checks,
        "inherit_presentation_spec",
        baserep["presentation_spec_digest"].as_str() == Some(REF_PRESENTATION_SPEC),
        baserep["presentation_spec_digest"]
            .as_str()
            .unwrap_or("")
            .into(),
    );

    let hero_path = root.join("artifacts/gate-2d2-optical-effects/hero-off/appearance-report.json");
    let phase_a = root.join("artifacts/gate-2d2-optical-effects/phase-a-report.json");
    let phase_present = phase_a.is_file() && hero_path.is_file();
    push(
        &mut checks,
        "phase_a_artifacts_present",
        phase_present,
        if phase_present {
            "phase-a-report + hero-off present".into()
        } else {
            "run: cargo run --release -p xtask -- optical-search-phase-a".into()
        },
    );
    if phase_present {
        let pa: serde_json::Value = serde_json::from_slice(&std::fs::read(&phase_a)?)?;
        let hero: serde_json::Value = serde_json::from_slice(&std::fs::read(&hero_path)?)?;
        push(
            &mut checks,
            "hero_off_exact",
            hero["presentation_frame_digest"].as_str() == Some(REF_HERO_OFF)
                && pa["hero_off_exact"].as_bool() == Some(true),
            hero["presentation_frame_digest"]
                .as_str()
                .unwrap_or("")
                .into(),
        );
        push(
            &mut checks,
            "phase_a_status_stop",
            pa["status"].as_str() == Some("STOP_FOR_OWNER_OPTICAL_SELECTION"),
            pa["status"].as_str().unwrap_or("").into(),
        );
        push(
            &mut checks,
            "phase_a_search_digest_match",
            pa["optical_search_spec_digest"].as_str() == Some(spec_digest.as_str()),
            format!("{}", pa["optical_search_spec_digest"]),
        );
    }

    let optical_frozen = root
        .join("presets/optical/gargantua-optical-v1.toml")
        .is_file();
    push(
        &mut checks,
        "a9_optical_not_frozen_before_owner_selection",
        !optical_frozen,
        if optical_frozen {
            "optical preset present — Phase B only after owner selection".into()
        } else {
            "optical absent (expected Phase A)".into()
        },
    );

    let all_pass = checks.iter().all(|c| c.status == "PASS");
    let phase_a_complete = phase_present
        && checks
            .iter()
            .filter(|c| c.name.starts_with("phase_a_") || c.name == "hero_off_exact")
            .all(|c| c.status == "PASS");
    let result = if all_pass && phase_a_complete {
        "PHASE_A_COMPLETE_AWAITING_OWNER_OPTICAL_SELECTION"
    } else if all_pass && !phase_present {
        "PHASE_A_INFRA_PASS_RUN_OPTICAL_SEARCH"
    } else {
        "FAIL"
    };

    let sci_ok = check_pass(&checks, "a2_baseline_physical_color")
        && check_pass(&checks, "a2_baseline_payload");
    let pres_ok = check_pass(&checks, "a1_baseline_off_presentation_frame")
        && check_pass(&checks, "inherit_presentation_spec");
    let opt_ok = check_pass(&checks, "a9_optical_not_frozen_before_owner_selection")
        && check_pass(&checks, "a4_no_diffraction_in_v1_candidates");

    let mut report = Gate2d2Eval {
        gate: "gate-2d2-optical-effects".into(),
        phase: "PHASE_A".into(),
        result: result.into(),
        authoritative: false,
        commit: commit.trim().into(),
        dirty,
        dirty_detail,
        owner_optical_selection_pending: true,
        optical_frozen: false,
        scientific_inheritance: if sci_ok {
            "SCIENTIFIC_INHERITANCE_PASS_OFF_PATH"
        } else {
            "SCIENTIFIC_INHERITANCE_FAIL"
        }
        .into(),
        presentation_inheritance: if pres_ok {
            "PRESENTATION_INHERITANCE_PASS_OFF_PATH"
        } else {
            "PRESENTATION_INHERITANCE_FAIL"
        }
        .into(),
        optical_pipeline: if opt_ok {
            "OPTICAL_PIPELINE_PHASE_A_PASS"
        } else {
            "OPTICAL_PIPELINE_FAIL"
        }
        .into(),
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
            owner_optical_selection_pending: self.owner_optical_selection_pending,
            optical_frozen: self.optical_frozen,
            scientific_inheritance: self.scientific_inheritance.clone(),
            presentation_inheritance: self.presentation_inheritance.clone(),
            optical_pipeline: self.optical_pipeline.clone(),
            build: self.build.clone(),
            checks: self.checks.clone(),
            content_digest_excluding_digest_field: String::new(),
        }
    }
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
