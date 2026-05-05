use std::fs;
use std::path::{Path, PathBuf};

use changebot_core::{
    Error, ExternalAnalysisArtifact, ExternalAnalysisArtifactRef, ExternalAnalysisBounds,
    ExternalAnalysisToolKind, Result,
};
use serde::{Deserialize, Serialize};

const DEFAULT_MAX_ARTIFACT_BYTES: u32 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalAnalysisArtifactsConfig {
    pub artifact_paths: Vec<PathBuf>,
    pub bounds: ExternalAnalysisBounds,
    pub max_artifact_bytes: u32,
}

impl ExternalAnalysisArtifactsConfig {
    pub fn new(artifact_paths: Vec<PathBuf>) -> Self {
        Self {
            artifact_paths,
            bounds: ExternalAnalysisBounds::conservative_default(),
            max_artifact_bytes: DEFAULT_MAX_ARTIFACT_BYTES,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisArtifactsInput {
    pub artifact_paths: Vec<String>,
    pub artifact_count: u32,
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
}

pub fn import_external_analysis_artifacts(
    config: &ExternalAnalysisArtifactsConfig,
) -> Result<ExternalAnalysisArtifactsReport> {
    validate_config(config)?;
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
