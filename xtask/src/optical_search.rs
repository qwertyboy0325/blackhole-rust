//! Gate 2D2 optical candidate search spec (Phase A).

use relativity_render::{OpticalEffectsSpec, OPTICAL_COMPOSITE_MODEL_ID, OPTICAL_EFFECTS_MODEL_ID};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpticalSearchSpecFile {
    pub schema_version: u32,
    pub search_spec_id: String,
    pub max_candidates: usize,
    pub guidance_label: String,
    pub candidates: Vec<OpticalCandidateFile>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpticalCandidateFile {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    pub enabled: bool,
    pub threshold_stops_above_middle_gray: f64,
    pub knee_width_stops: f64,
    pub redistribution_strength: f64,
    pub w_core: f64,
    pub w_bloom: f64,
    pub w_veil: f64,
    pub sigma_core_fraction: f64,
    pub sigma_bloom_fraction: f64,
    pub sigma_veil_fraction: f64,
}

#[derive(Debug, Clone)]
pub struct OpticalCandidate {
    pub id: String,
    pub label: String,
    pub spec: OpticalEffectsSpec,
}

pub fn load_optical_search_spec(
    path: &Path,
) -> Result<OpticalSearchSpecFile, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let spec: OpticalSearchSpecFile = toml::from_str(&text)?;
    if spec.schema_version != 1 {
        return Err("unsupported optical search schema_version".into());
    }
    if spec.search_spec_id != "optical-search-spec-v1" {
        return Err("unexpected optical search_spec_id".into());
    }
    if spec.guidance_label != "SEARCH_GUIDANCE_NOT_GATE_TRUTH" {
        return Err("optical guidance_label must be SEARCH_GUIDANCE_NOT_GATE_TRUTH".into());
    }
    if spec.candidates.is_empty() || spec.candidates.len() > spec.max_candidates {
        return Err("optical candidate count out of bounds".into());
    }
    Ok(spec)
}

pub fn expand_optical_candidates(
    file: &OpticalSearchSpecFile,
) -> Result<Vec<OpticalCandidate>, Box<dyn std::error::Error>> {
    let mut out = Vec::with_capacity(file.candidates.len());
    for c in &file.candidates {
        let spec = OpticalEffectsSpec {
            schema_version: 1,
            model_id: OPTICAL_EFFECTS_MODEL_ID.into(),
            optical_preset_id: c.id.clone(),
            enabled: c.enabled,
            composite_model_id: OPTICAL_COMPOSITE_MODEL_ID.into(),
            threshold_stops_above_middle_gray: c.threshold_stops_above_middle_gray,
            knee_width_stops: c.knee_width_stops,
            redistribution_strength: c.redistribution_strength,
            w_core: c.w_core,
            w_bloom: c.w_bloom,
            w_veil: c.w_veil,
            sigma_core_fraction: c.sigma_core_fraction,
            sigma_bloom_fraction: c.sigma_bloom_fraction,
            sigma_veil_fraction: c.sigma_veil_fraction,
        };
        spec.validate_v1()
            .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
        out.push(OpticalCandidate {
            id: c.id.clone(),
            label: c.label.clone().unwrap_or_else(|| c.id.clone()),
            spec,
        });
    }
    Ok(out)
}

pub fn optical_search_spec_digest(file: &OpticalSearchSpecFile) -> String {
    let mut h = Sha256::new();
    h.update(b"gate-2d2-optical-search-spec-v1|");
    h.update(file.schema_version.to_le_bytes());
    h.update(file.search_spec_id.as_bytes());
    h.update(file.max_candidates.to_le_bytes());
    h.update(file.guidance_label.as_bytes());
    for c in &file.candidates {
        h.update(c.id.as_bytes());
        h.update([u8::from(c.enabled)]);
        h.update(c.threshold_stops_above_middle_gray.to_bits().to_le_bytes());
        h.update(c.knee_width_stops.to_bits().to_le_bytes());
        h.update(c.redistribution_strength.to_bits().to_le_bytes());
        h.update(c.w_core.to_bits().to_le_bytes());
        h.update(c.w_bloom.to_bits().to_le_bytes());
        h.update(c.w_veil.to_bits().to_le_bytes());
        h.update(c.sigma_core_fraction.to_bits().to_le_bytes());
        h.update(c.sigma_bloom_fraction.to_bits().to_le_bytes());
        h.update(c.sigma_veil_fraction.to_bits().to_le_bytes());
    }
    hex::encode(h.finalize())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct OpticalPresetFile {
    pub schema_version: u32,
    pub model_id: String,
    pub optical_preset_id: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub description: Option<String>,
    pub enabled: bool,
    pub composite_model_id: String,
    pub threshold_stops_above_middle_gray: f64,
    pub knee_width_stops: f64,
    pub redistribution_strength: f64,
    pub w_core: f64,
    pub w_bloom: f64,
    pub w_veil: f64,
    pub sigma_core_fraction: f64,
    pub sigma_bloom_fraction: f64,
    pub sigma_veil_fraction: f64,
}

pub fn load_optical_preset_toml(
    path: &Path,
) -> Result<OpticalEffectsSpec, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let f: OpticalPresetFile = toml::from_str(&text)?;
    let spec = OpticalEffectsSpec {
        schema_version: f.schema_version,
        model_id: f.model_id,
        optical_preset_id: f.optical_preset_id,
        enabled: f.enabled,
        composite_model_id: f.composite_model_id,
        threshold_stops_above_middle_gray: f.threshold_stops_above_middle_gray,
        knee_width_stops: f.knee_width_stops,
        redistribution_strength: f.redistribution_strength,
        w_core: f.w_core,
        w_bloom: f.w_bloom,
        w_veil: f.w_veil,
        sigma_core_fraction: f.sigma_core_fraction,
        sigma_bloom_fraction: f.sigma_bloom_fraction,
        sigma_veil_fraction: f.sigma_veil_fraction,
    };
    spec.validate_v1()
        .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
    Ok(spec)
}

pub fn write_optical_preset_toml(
    path: &Path,
    spec: &OpticalEffectsSpec,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let text = format!(
        r#"# Gate 2D2 optical candidate — presentation only.
schema_version = {}
model_id = "{}"
optical_preset_id = "{}"
description = {:?}
enabled = {}
composite_model_id = "{}"
threshold_stops_above_middle_gray = {}
knee_width_stops = {}
redistribution_strength = {}
w_core = {}
w_bloom = {}
w_veil = {}
sigma_core_fraction = {}
sigma_bloom_fraction = {}
sigma_veil_fraction = {}
"#,
        spec.schema_version,
        spec.model_id,
        spec.optical_preset_id,
        label,
        spec.enabled,
        spec.composite_model_id,
        spec.threshold_stops_above_middle_gray,
        spec.knee_width_stops,
        spec.redistribution_strength,
        spec.w_core,
        spec.w_bloom,
        spec.w_veil,
        spec.sigma_core_fraction,
        spec.sigma_bloom_fraction,
        spec.sigma_veil_fraction,
    );
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, text)?;
    Ok(())
}
