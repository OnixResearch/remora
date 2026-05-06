use std::fs;
use std::path::{Path, PathBuf};

use changebot_core::{
    Error, ExternalAnalysisArtifact, ExternalAnalysisArtifactRef, ExternalAnalysisBounds,
    ExternalAnalysisCapability, ExternalAnalysisToolKind, Result,
};
use serde::{Deserialize, Serialize};

const DEFAULT_MAX_ARTIFACT_BYTES: u32 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalAnalysisArtifactsConfig {
    pub artifact_paths: Vec<PathBuf>,
    pub adapters: Vec<ExternalAnalysisAdapterDescriptor>,
    pub bounds: ExternalAnalysisBounds,
    pub max_artifact_bytes: u32,
}

impl ExternalAnalysisArtifactsConfig {
    pub fn new(artifact_paths: Vec<PathBuf>) -> Self {
        Self {
            artifact_paths,
            adapters: Vec::new(),
            bounds: ExternalAnalysisBounds::conservative_default(),
            max_artifact_bytes: DEFAULT_MAX_ARTIFACT_BYTES,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisAdapterDescriptor {
    pub adapter_id: String,
    pub tool_kind: ExternalAnalysisToolKind,
    pub artifact_kinds: Vec<String>,
    pub capabilities: Vec<ExternalAnalysisCapability>,
    #[serde(default)]
    pub advisory_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisAdapterSummary {
    pub adapter_id: String,
    pub tool_kind: ExternalAnalysisToolKind,
    pub artifact_kind_count: u32,
    pub capability_count: u32,
    pub advisory_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisCount {
    pub key: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisRejectionDiagnostic {
    pub adapter_id: String,
    pub reason_code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisArtifactsInput {
    pub artifact_paths: Vec<String>,
    pub artifact_count: u32,
    pub adapter_registry_count: u32,
    pub bounds: ExternalAnalysisBounds,
    pub max_artifact_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisArtifactSummary {
    pub artifact_path: String,
    pub artifact_id: String,
    pub tool_kind: ExternalAnalysisToolKind,
    pub observation_count: u32,
    pub diagnostic_count: u32,
    pub source_artifact_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisArtifactsReport {
    pub command: String,
    pub input: ExternalAnalysisArtifactsInput,
    pub accepted_count: u32,
    pub rejected_count: u32,
    pub truncated_count: u32,
    pub unsupported_count: u32,
    pub observation_count: u32,
    pub diagnostic_count: u32,
    pub source_artifact_refs: Vec<ExternalAnalysisArtifactRef>,
    pub accepted_artifacts: Vec<ExternalAnalysisArtifactSummary>,
    pub adapter_registry_count: u32,
    pub adapter_summaries: Vec<ExternalAnalysisAdapterSummary>,
    pub adapter_tool_kind_counts: Vec<ExternalAnalysisCount>,
    pub advisory_labels: Vec<ExternalAnalysisCount>,
    pub rejection_diagnostic_count: u32,
    pub rejection_diagnostics: Vec<ExternalAnalysisRejectionDiagnostic>,
}

pub fn import_external_analysis_artifacts(
    config: &ExternalAnalysisArtifactsConfig,
) -> Result<ExternalAnalysisArtifactsReport> {
    validate_config(config)?;
    let adapter_summaries = summarize_adapters(&config.adapters);
    let adapter_tool_kind_counts = adapter_tool_kind_counts(&config.adapters);
    let advisory_labels = advisory_label_counts(&adapter_summaries);
    let mut accepted_artifacts = Vec::new();
    let mut source_artifact_refs = Vec::new();
    let mut observation_count = 0u32;
    let mut diagnostic_count = 0u32;

    for path in &config.artifact_paths {
        let artifact = read_external_analysis_artifact(path, config.max_artifact_bytes)?;
        artifact.validate(config.bounds)?;
        observation_count = checked_count_add(
            "external_analysis.artifacts.observation_count",
            observation_count,
            artifact.observations.len(),
        )?;
        diagnostic_count = checked_count_add(
            "external_analysis.artifacts.diagnostic_count",
            diagnostic_count,
            artifact.diagnostics.len(),
        )?;
        let source_artifact_count = bounded_len(artifact.source_artifacts.len());
        source_artifact_refs.extend(artifact.source_artifacts.clone());
        accepted_artifacts.push(summary(path, &artifact, source_artifact_count));
    }

    Ok(ExternalAnalysisArtifactsReport {
        command: "external-analysis".to_owned(),
        input: ExternalAnalysisArtifactsInput {
            artifact_paths: config
                .artifact_paths
                .iter()
                .map(|path| path_string(path))
                .collect(),
            artifact_count: bounded_len(config.artifact_paths.len()),
            adapter_registry_count: bounded_len(config.adapters.len()),
            bounds: config.bounds,
            max_artifact_bytes: config.max_artifact_bytes,
        },
        accepted_count: bounded_len(accepted_artifacts.len()),
        rejected_count: 0,
        truncated_count: 0,
        unsupported_count: 0,
        observation_count,
        diagnostic_count,
        source_artifact_refs,
        accepted_artifacts,
        adapter_registry_count: bounded_len(config.adapters.len()),
        adapter_summaries,
        adapter_tool_kind_counts,
        advisory_labels,
        rejection_diagnostic_count: 0,
        rejection_diagnostics: Vec::new(),
    })
}

fn validate_config(config: &ExternalAnalysisArtifactsConfig) -> Result<()> {
    config.bounds.validate()?;
    if config.artifact_paths.is_empty() {
        return invalid_artifact(
            "external_analysis.artifacts.artifact_paths",
            "at least one artifact path is required",
        );
    }
    if config.artifact_paths.len() > config.bounds.max_artifacts as usize {
        return Err(Error::BoundExceeded {
            field: "external_analysis.artifacts.artifact_paths",
            actual: bounded_len(config.artifact_paths.len()),
            max: config.bounds.max_artifacts,
        });
    }
    if config.max_artifact_bytes == 0 {
        return Err(Error::InvalidBound {
            field: "external_analysis.artifacts.max_artifact_bytes",
        });
    }
    validate_adapter_registry(config)?;
    Ok(())
}

fn validate_adapter_registry(config: &ExternalAnalysisArtifactsConfig) -> Result<()> {
    if config.adapters.len() > config.bounds.max_artifacts as usize {
        return Err(Error::BoundExceeded {
            field: "external_analysis.adapters",
            actual: bounded_len(config.adapters.len()),
            max: config.bounds.max_artifacts,
        });
    }
    let mut adapter_ids = std::collections::BTreeSet::new();
    for adapter in &config.adapters {
        validate_adapter_descriptor(adapter, config.bounds)?;
        if !adapter_ids.insert(adapter.adapter_id.clone()) {
            return invalid_artifact(
                "external_analysis.adapters.adapter_id",
                "adapter ids must be unique",
            );
        }
    }
    Ok(())
}

fn validate_adapter_descriptor(
    adapter: &ExternalAnalysisAdapterDescriptor,
    bounds: ExternalAnalysisBounds,
) -> Result<()> {
    validate_non_empty_text(
        "external_analysis.adapters.adapter_id",
        &adapter.adapter_id,
        bounds.max_text_bytes,
    )?;
    if matches!(adapter.tool_kind, ExternalAnalysisToolKind::Unsupported) {
        return invalid_artifact(
            "external_analysis.adapters.tool_kind",
            "unsupported adapter tool kind",
        );
    }
    validate_string_vec(
        "external_analysis.adapters.artifact_kinds",
        &adapter.artifact_kinds,
        bounds.max_capabilities,
        bounds.max_text_bytes,
    )?;
    if adapter.capabilities.is_empty() {
        return invalid_artifact(
            "external_analysis.adapters.capabilities",
            "at least one adapter capability is required",
        );
    }
    if adapter.capabilities.len() > bounds.max_capabilities as usize {
        return Err(Error::BoundExceeded {
            field: "external_analysis.adapters.capabilities",
            actual: bounded_len(adapter.capabilities.len()),
            max: bounds.max_capabilities,
        });
    }
    for capability in &adapter.capabilities {
        if matches!(
            capability,
            ExternalAnalysisCapability::SourceMutation
                | ExternalAnalysisCapability::ForgePublication
                | ExternalAnalysisCapability::GateAuthority
                | ExternalAnalysisCapability::Unsupported
        ) {
            return invalid_artifact(
                "external_analysis.adapters.capabilities",
                "adapter capabilities must remain advisory/read-only",
            );
        }
    }
    if let Some(label) = &adapter.advisory_label {
        validate_non_empty_text(
            "external_analysis.adapters.advisory_label",
            label,
            bounds.max_text_bytes,
        )?;
    }
    Ok(())
}

fn summarize_adapters(
    adapters: &[ExternalAnalysisAdapterDescriptor],
) -> Vec<ExternalAnalysisAdapterSummary> {
    let mut summaries = Vec::with_capacity(adapters.len());
    for adapter in adapters {
        summaries.push(ExternalAnalysisAdapterSummary {
            adapter_id: adapter.adapter_id.clone(),
            tool_kind: adapter.tool_kind,
            artifact_kind_count: bounded_len(adapter.artifact_kinds.len()),
            capability_count: bounded_len(adapter.capabilities.len()),
            advisory_label: adapter
                .advisory_label
                .clone()
                .unwrap_or_else(|| "advisory-report-only".to_owned()),
        });
    }
    summaries
}

fn adapter_tool_kind_counts(
    adapters: &[ExternalAnalysisAdapterDescriptor],
) -> Vec<ExternalAnalysisCount> {
    let mut counts = std::collections::BTreeMap::new();
    for adapter in adapters {
        *counts
            .entry(format!("{:?}", adapter.tool_kind))
            .or_insert(0u32) += 1;
    }
    counts
        .into_iter()
        .map(|(key, count)| ExternalAnalysisCount { key, count })
        .collect()
}

fn advisory_label_counts(
    summaries: &[ExternalAnalysisAdapterSummary],
) -> Vec<ExternalAnalysisCount> {
    let mut counts = std::collections::BTreeMap::new();
    for summary in summaries {
        *counts.entry(summary.advisory_label.clone()).or_insert(0u32) += 1;
    }
    counts
        .into_iter()
        .map(|(key, count)| ExternalAnalysisCount { key, count })
        .collect()
}

fn validate_string_vec(
    field: &'static str,
    values: &[String],
    max: u32,
    max_bytes: u32,
) -> Result<()> {
    if values.is_empty() {
        return invalid_artifact(field, "at least one value is required");
    }
    if values.len() > max as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_len(values.len()),
            max,
        });
    }
    let mut seen = std::collections::BTreeSet::new();
    for value in values {
        validate_non_empty_text(field, value, max_bytes)?;
        if !seen.insert(value.clone()) {
            return invalid_artifact(field, "values must be unique");
        }
    }
    Ok(())
}

fn validate_non_empty_text(field: &'static str, value: &str, max_bytes: u32) -> Result<()> {
    if value.trim().is_empty() {
        return invalid_artifact(field, "value must not be empty");
    }
    if value.len() > max_bytes as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_len(value.len()),
            max: max_bytes,
        });
    }
    Ok(())
}

fn read_external_analysis_artifact(
    path: &Path,
    max_bytes: u32,
) -> Result<ExternalAnalysisArtifact> {
    let metadata = fs::metadata(path).map_err(|error| Error::InvalidPolicy {
        field: "external_analysis.artifacts.input_file",
        reason: format!("artifact unavailable: {error}"),
    })?;
    if !metadata.is_file() {
        return invalid_artifact(
            "external_analysis.artifacts.input_file",
            "artifact path is not a file",
        );
    }
    if metadata.len() > u64::from(max_bytes) {
        return Err(Error::BoundExceeded {
            field: "external_analysis.artifacts.input_file_bytes",
            actual: u32::MAX,
            max: max_bytes,
        });
    }
    let json = fs::read_to_string(path).map_err(|error| Error::InvalidPolicy {
        field: "external_analysis.artifacts.input_file",
        reason: format!("unable to read artifact: {error}"),
    })?;
    if json.trim().is_empty() {
        return invalid_artifact(
            "external_analysis.artifacts.input_json",
            "artifact is empty",
        );
    }
    serde_json::from_str(&json).map_err(|error| Error::InvalidPolicy {
        field: "external_analysis.artifacts.input_json",
        reason: format!("malformed artifact JSON: {error}"),
    })
}

fn summary(
    path: &Path,
    artifact: &ExternalAnalysisArtifact,
    source_artifact_count: u32,
) -> ExternalAnalysisArtifactSummary {
    ExternalAnalysisArtifactSummary {
        artifact_path: path_string(path),
        artifact_id: artifact.artifact_id.clone(),
        tool_kind: artifact.provenance.tool_kind,
        observation_count: bounded_len(artifact.observations.len()),
        diagnostic_count: bounded_len(artifact.diagnostics.len()),
        source_artifact_count,
    }
}

fn checked_count_add(field: &'static str, current: u32, additional_len: usize) -> Result<u32> {
    current
        .checked_add(bounded_len(additional_len))
        .ok_or(Error::BoundExceeded {
            field,
            actual: u32::MAX,
            max: current,
        })
}

fn bounded_len(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn path_string(path: &Path) -> String {
    path.display().to_string()
}

fn invalid_artifact<T>(field: &'static str, reason: impl Into<String>) -> Result<T> {
    Err(Error::InvalidPolicy {
        field,
        reason: reason.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use changebot_core::{
        EXTERNAL_ANALYSIS_SCHEMA_V1, ExternalAnalysisArtifactRef, ExternalAnalysisCapability,
        ExternalAnalysisDiagnostic, ExternalAnalysisDiagnosticSeverity,
        ExternalAnalysisNoMutationEvidence, ExternalAnalysisNoMutationStatus,
        ExternalAnalysisObservation, ExternalAnalysisObservationKind, ExternalAnalysisSpan,
        ExternalAnalysisToolProvenance,
    };

    #[test]
    fn imports_valid_external_analysis_artifact() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-std-external-analysis-valid");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let artifact_path = root.join("external-analysis.json");
        let artifact_json =
            serde_json::to_string_pretty(&artifact()).map_err(|error| Error::InvalidPolicy {
                field: "test_json",
                reason: error.to_string(),
            })?;
        fs::write(&artifact_path, artifact_json).map_err(|error| Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;

        let report =
            import_external_analysis_artifacts(&ExternalAnalysisArtifactsConfig::new(vec![
                artifact_path,
            ]))?;

        assert_eq!(report.accepted_count, 1);
        assert_eq!(report.rejected_count, 0);
        assert_eq!(report.truncated_count, 0);
        assert_eq!(report.unsupported_count, 0);
        assert_eq!(report.observation_count, 1);
        assert_eq!(report.diagnostic_count, 1);
        assert_eq!(report.source_artifact_refs.len(), 1);
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn rejects_invalid_external_analysis_artifact() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-std-external-analysis-invalid");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let artifact_path = root.join("external-analysis.json");
        let mut artifact = artifact();
        artifact.schema_version = "changebot.external-analysis.v9".to_owned();
        let artifact_json =
            serde_json::to_string_pretty(&artifact).map_err(|error| Error::InvalidPolicy {
                field: "test_json",
                reason: error.to_string(),
            })?;
        fs::write(&artifact_path, artifact_json).map_err(|error| Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;

        let result =
            import_external_analysis_artifacts(&ExternalAnalysisArtifactsConfig::new(vec![
                artifact_path,
            ]));

        let _ = fs::remove_dir_all(&root);
        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "external_analysis.schema_version",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn reports_adapter_registry_summaries_for_multiple_tools() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-std-external-analysis-adapters");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let artifact_path = root.join("external-analysis.json");
        let artifact_json =
            serde_json::to_string_pretty(&artifact()).map_err(|error| Error::InvalidPolicy {
                field: "test_json",
                reason: error.to_string(),
            })?;
        fs::write(&artifact_path, artifact_json).map_err(|error| Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let mut config = ExternalAnalysisArtifactsConfig::new(vec![artifact_path]);
        config.adapters = vec![vericoder_adapter(), tigerstyle_adapter()];

        let report = import_external_analysis_artifacts(&config)?;

        assert_eq!(report.adapter_registry_count, 2);
        assert_eq!(report.adapter_summaries.len(), 2);
        assert_eq!(report.adapter_tool_kind_counts.len(), 2);
        assert_eq!(report.advisory_labels.len(), 1);
        let advisory = report.advisory_labels.first().ok_or(Error::InvalidPolicy {
            field: "test_advisory_labels",
            reason: "missing advisory label count".to_owned(),
        })?;
        assert_eq!(advisory.key, "advisory-report-only");
        assert_eq!(advisory.count, 2);
        assert!(report.rejection_diagnostics.is_empty());
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn rejects_authority_bearing_adapter_capability() {
        let mut config = ExternalAnalysisArtifactsConfig::new(vec![PathBuf::from("artifact.json")]);
        let mut adapter = vericoder_adapter();
        adapter
            .capabilities
            .push(ExternalAnalysisCapability::ForgePublication);
        config.adapters = vec![adapter];

        let result = import_external_analysis_artifacts(&config);

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "external_analysis.adapters.capabilities",
                ..
            })
        ));
    }

    fn vericoder_adapter() -> ExternalAnalysisAdapterDescriptor {
        ExternalAnalysisAdapterDescriptor {
            adapter_id: "vericoder-trajectory".to_owned(),
            tool_kind: ExternalAnalysisToolKind::VericoderMvp,
            artifact_kinds: vec!["vericoder.trajectory-record.v1".to_owned()],
            capabilities: vec![
                ExternalAnalysisCapability::ReadOnlyAnalysis,
                ExternalAnalysisCapability::ProofChecking,
            ],
            advisory_label: Some("advisory-report-only".to_owned()),
        }
    }

    fn tigerstyle_adapter() -> ExternalAnalysisAdapterDescriptor {
        ExternalAnalysisAdapterDescriptor {
            adapter_id: "tigerstyle-quality".to_owned(),
            tool_kind: ExternalAnalysisToolKind::Tigerstyle,
            artifact_kinds: vec!["tigerstyle.findings.v1".to_owned()],
            capabilities: vec![
                ExternalAnalysisCapability::ReadOnlyAnalysis,
                ExternalAnalysisCapability::QualityLinting,
            ],
            advisory_label: Some("advisory-report-only".to_owned()),
        }
    }

    fn artifact() -> ExternalAnalysisArtifact {
        let source = source_ref();
        ExternalAnalysisArtifact {
            schema_version: EXTERNAL_ANALYSIS_SCHEMA_V1.to_owned(),
            artifact_id: "external-analysis-1".to_owned(),
            provenance: ExternalAnalysisToolProvenance {
                tool_kind: ExternalAnalysisToolKind::VericoderMvp,
                tool_version: Some("0.1.0".to_owned()),
                invocation_id: "invocation-1".to_owned(),
                backend_id: "vericoder-mvp".to_owned(),
                profile_id: "proof-trajectory-import".to_owned(),
                capabilities: vec![
                    ExternalAnalysisCapability::ReadOnlyAnalysis,
                    ExternalAnalysisCapability::ProofChecking,
                ],
            },
            source_artifacts: vec![source.clone()],
            observations: vec![ExternalAnalysisObservation {
                observation_id: "obs-1".to_owned(),
                kind: ExternalAnalysisObservationKind::ProofTrajectory,
                span: Some(ExternalAnalysisSpan {
                    repository_id: "local/repository".to_owned(),
                    file_path: "src/lib.rs".to_owned(),
                    start_line: 3,
                    end_line: 5,
                    selected_text_digest: "sha256:0123456789abcdef".to_owned(),
                }),
                evidence_refs: vec![source.clone()],
                confidence_ppm: 900_000,
                reason_code: "proof-accepted".to_owned(),
                summary: "Vericoder-style proof trajectory accepted for bounded span".to_owned(),
                bounded_snippet: None,
            }],
            diagnostics: vec![ExternalAnalysisDiagnostic {
                severity: ExternalAnalysisDiagnosticSeverity::Info,
                reason_code: "imported".to_owned(),
                message: "artifact imported".to_owned(),
                evidence_ref: Some(source.clone()),
            }],
            no_mutation: ExternalAnalysisNoMutationEvidence {
                status: ExternalAnalysisNoMutationStatus::Verified,
                evidence_refs: vec![source],
                reason_code: None,
            },
        }
    }

    fn source_ref() -> ExternalAnalysisArtifactRef {
        ExternalAnalysisArtifactRef {
            artifact_id: "vericoder-trajectory".to_owned(),
            path: Some("artifacts/vericoder-trajectory.json".to_owned()),
            digest: "sha256:0123456789abcdef".to_owned(),
            schema_version: "vericoder.trajectory.v1".to_owned(),
        }
    }
}
