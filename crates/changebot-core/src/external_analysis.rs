extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

pub const EXTERNAL_ANALYSIS_SCHEMA_V1: &str = "changebot.external-analysis.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisBounds {
    pub max_artifacts: u32,
    pub max_observations: u32,
    pub max_evidence_items: u32,
    pub max_diagnostics: u32,
    pub max_capabilities: u32,
    pub max_path_bytes: u32,
    pub max_text_bytes: u32,
    pub max_digest_bytes: u32,
    pub max_snippet_bytes: u32,
}

impl ExternalAnalysisBounds {
    pub const fn conservative_default() -> Self {
        Self {
            max_artifacts: 64,
            max_observations: 512,
            max_evidence_items: 128,
            max_diagnostics: 128,
            max_capabilities: 16,
            max_path_bytes: 256,
            max_text_bytes: 512,
            max_digest_bytes: 128,
            max_snippet_bytes: 512,
        }
    }

    pub fn validate(self) -> Result<()> {
        validate_positive("external_analysis.max_artifacts", self.max_artifacts)?;
        validate_positive("external_analysis.max_observations", self.max_observations)?;
        validate_positive(
            "external_analysis.max_evidence_items",
            self.max_evidence_items,
        )?;
        validate_positive("external_analysis.max_diagnostics", self.max_diagnostics)?;
        validate_positive("external_analysis.max_capabilities", self.max_capabilities)?;
        validate_positive("external_analysis.max_path_bytes", self.max_path_bytes)?;
        validate_positive("external_analysis.max_text_bytes", self.max_text_bytes)?;
        validate_positive("external_analysis.max_digest_bytes", self.max_digest_bytes)?;
        validate_positive(
            "external_analysis.max_snippet_bytes",
            self.max_snippet_bytes,
        )?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ExternalAnalysisToolKind {
    VericoderMvp,
    Tigerstyle,
    CloneScanner,
    Jscpd,
    ExtractionRadar,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ExternalAnalysisObservationKind {
    NormalizedSpan,
    SelectedTextDigest,
    ProofTrajectory,
    OracleStatus,
    QualityFinding,
    CloneCluster,
    ExtractionCandidate,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ExternalAnalysisCapability {
    ReadOnlyAnalysis,
    ProofChecking,
    StaticAnalysis,
    CloneDetection,
    QualityLinting,
    SourceMutation,
    ForgePublication,
    GateAuthority,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ExternalAnalysisDiagnosticSeverity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ExternalAnalysisNoMutationStatus {
    Verified,
    Unavailable,
    NotRequired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisToolProvenance {
    pub tool_kind: ExternalAnalysisToolKind,
    pub tool_version: Option<String>,
    pub invocation_id: String,
    pub backend_id: String,
    pub profile_id: String,
    pub capabilities: Vec<ExternalAnalysisCapability>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisArtifactRef {
    pub artifact_id: String,
    pub path: Option<String>,
    pub digest: String,
    pub schema_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisNoMutationEvidence {
    pub status: ExternalAnalysisNoMutationStatus,
    pub evidence_refs: Vec<ExternalAnalysisArtifactRef>,
    pub reason_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisSpan {
    pub repository_id: String,
    pub file_path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub selected_text_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisObservation {
    pub observation_id: String,
    pub kind: ExternalAnalysisObservationKind,
    pub span: Option<ExternalAnalysisSpan>,
    pub evidence_refs: Vec<ExternalAnalysisArtifactRef>,
    pub confidence_ppm: u32,
    pub reason_code: String,
    pub summary: String,
    pub bounded_snippet: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisDiagnostic {
    pub severity: ExternalAnalysisDiagnosticSeverity,
    pub reason_code: String,
    pub message: String,
    pub evidence_ref: Option<ExternalAnalysisArtifactRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisArtifact {
    pub schema_version: String,
    pub artifact_id: String,
    pub provenance: ExternalAnalysisToolProvenance,
    pub source_artifacts: Vec<ExternalAnalysisArtifactRef>,
    pub observations: Vec<ExternalAnalysisObservation>,
    pub diagnostics: Vec<ExternalAnalysisDiagnostic>,
    pub no_mutation: ExternalAnalysisNoMutationEvidence,
}

impl ExternalAnalysisArtifact {
    pub fn validate(&self, bounds: ExternalAnalysisBounds) -> Result<()> {
        validate_external_analysis_artifact(self, bounds)
    }
}

pub fn validate_external_analysis_artifact(
    artifact: &ExternalAnalysisArtifact,
    bounds: ExternalAnalysisBounds,
) -> Result<()> {
    bounds.validate()?;
    if artifact.schema_version != EXTERNAL_ANALYSIS_SCHEMA_V1 {
        return Err(invalid_policy(
            "external_analysis.schema_version",
            "unsupported schema version",
        ));
    }
    validate_text(
        "external_analysis.artifact_id",
        &artifact.artifact_id,
        bounds.max_text_bytes,
    )?;
    validate_provenance(&artifact.provenance, bounds)?;
    validate_count(
        "external_analysis.source_artifacts",
        artifact.source_artifacts.len(),
        bounds.max_artifacts,
    )?;
    validate_count(
        "external_analysis.observations",
        artifact.observations.len(),
        bounds.max_observations,
    )?;
    validate_count(
        "external_analysis.diagnostics",
        artifact.diagnostics.len(),
        bounds.max_diagnostics,
    )?;

    let mut artifact_ids = BTreeSet::new();
    for source_artifact in &artifact.source_artifacts {
        validate_artifact_ref("external_analysis.source_artifact", source_artifact, bounds)?;
        if !artifact_ids.insert(source_artifact.artifact_id.clone()) {
            return Err(invalid_policy(
                "external_analysis.source_artifact.artifact_id",
                "source artifact ids must be unique",
            ));
        }
    }

    validate_no_mutation(&artifact.no_mutation, bounds)?;

    let mut observation_ids = BTreeSet::new();
    for observation in &artifact.observations {
        validate_observation(observation, bounds)?;
        if !observation_ids.insert(observation.observation_id.clone()) {
            return Err(invalid_policy(
                "external_analysis.observation_id",
                "observation ids must be unique",
            ));
        }
    }

    for diagnostic in &artifact.diagnostics {
        validate_diagnostic(diagnostic, bounds)?;
    }

    Ok(())
}

fn validate_provenance(
    provenance: &ExternalAnalysisToolProvenance,
    bounds: ExternalAnalysisBounds,
) -> Result<()> {
    if matches!(provenance.tool_kind, ExternalAnalysisToolKind::Unsupported) {
        return Err(invalid_policy(
            "external_analysis.provenance.tool_kind",
            "unsupported tool kind",
        ));
    }
    validate_text(
        "external_analysis.provenance.invocation_id",
        &provenance.invocation_id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "external_analysis.provenance.backend_id",
        &provenance.backend_id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "external_analysis.provenance.profile_id",
        &provenance.profile_id,
        bounds.max_text_bytes,
    )?;
    if let Some(version) = &provenance.tool_version {
        validate_text(
            "external_analysis.provenance.tool_version",
            version,
            bounds.max_text_bytes,
        )?;
    }
    validate_count(
        "external_analysis.provenance.capabilities",
        provenance.capabilities.len(),
        bounds.max_capabilities,
    )?;
    if provenance.capabilities.is_empty() {
        return Err(invalid_policy(
            "external_analysis.provenance.capabilities",
            "at least one capability is required",
        ));
    }
    for capability in &provenance.capabilities {
        match capability {
            ExternalAnalysisCapability::ReadOnlyAnalysis
            | ExternalAnalysisCapability::ProofChecking
            | ExternalAnalysisCapability::StaticAnalysis
            | ExternalAnalysisCapability::CloneDetection
            | ExternalAnalysisCapability::QualityLinting => {}
            ExternalAnalysisCapability::SourceMutation
            | ExternalAnalysisCapability::ForgePublication
            | ExternalAnalysisCapability::GateAuthority
            | ExternalAnalysisCapability::Unsupported => {
                return Err(invalid_policy(
                    "external_analysis.provenance.capabilities",
                    "unsupported or authority-bearing capability",
                ));
            }
        }
    }
    Ok(())
}

fn validate_no_mutation(
    evidence: &ExternalAnalysisNoMutationEvidence,
    bounds: ExternalAnalysisBounds,
) -> Result<()> {
    validate_count(
        "external_analysis.no_mutation.evidence_refs",
        evidence.evidence_refs.len(),
        bounds.max_evidence_items,
    )?;
    match evidence.status {
        ExternalAnalysisNoMutationStatus::Verified => {
            if evidence.evidence_refs.is_empty() {
                return Err(invalid_policy(
                    "external_analysis.no_mutation.evidence_refs",
                    "verified no-mutation status requires evidence refs",
                ));
            }
        }
        ExternalAnalysisNoMutationStatus::Unavailable => {
            if evidence.reason_code.is_none() {
                return Err(invalid_policy(
                    "external_analysis.no_mutation.reason_code",
                    "unavailable no-mutation status requires a reason code",
                ));
            }
        }
        ExternalAnalysisNoMutationStatus::NotRequired => {}
    }
    if let Some(reason_code) = &evidence.reason_code {
        validate_text(
            "external_analysis.no_mutation.reason_code",
            reason_code,
            bounds.max_text_bytes,
        )?;
    }
    for evidence_ref in &evidence.evidence_refs {
        validate_artifact_ref(
            "external_analysis.no_mutation.evidence_ref",
            evidence_ref,
            bounds,
        )?;
    }
    Ok(())
}

fn validate_observation(
    observation: &ExternalAnalysisObservation,
    bounds: ExternalAnalysisBounds,
) -> Result<()> {
    if matches!(
        observation.kind,
        ExternalAnalysisObservationKind::Unsupported
    ) {
        return Err(invalid_policy(
            "external_analysis.observation.kind",
            "unsupported observation kind",
        ));
    }
    validate_text(
        "external_analysis.observation.observation_id",
        &observation.observation_id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "external_analysis.observation.reason_code",
        &observation.reason_code,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "external_analysis.observation.summary",
        &observation.summary,
        bounds.max_text_bytes,
    )?;
    if observation.confidence_ppm > 1_000_000 {
        return Err(invalid_policy(
            "external_analysis.observation.confidence_ppm",
            "confidence must be at most 1_000_000 ppm",
        ));
    }
    if let Some(snippet) = &observation.bounded_snippet {
        validate_text(
            "external_analysis.observation.bounded_snippet",
            snippet,
            bounds.max_snippet_bytes,
        )?;
    }
    if let Some(span) = &observation.span {
        validate_span(span, bounds)?;
    }
    validate_count(
        "external_analysis.observation.evidence_refs",
        observation.evidence_refs.len(),
        bounds.max_evidence_items,
    )?;
    if observation.evidence_refs.is_empty() {
        return Err(invalid_policy(
            "external_analysis.observation.evidence_refs",
            "observations require at least one evidence ref",
        ));
    }
    for evidence_ref in &observation.evidence_refs {
        validate_artifact_ref(
            "external_analysis.observation.evidence_ref",
            evidence_ref,
            bounds,
        )?;
    }
    Ok(())
}

fn validate_span(span: &ExternalAnalysisSpan, bounds: ExternalAnalysisBounds) -> Result<()> {
    validate_text(
        "external_analysis.span.repository_id",
        &span.repository_id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "external_analysis.span.file_path",
        &span.file_path,
        bounds.max_path_bytes,
    )?;
    validate_text(
        "external_analysis.span.selected_text_digest",
        &span.selected_text_digest,
        bounds.max_digest_bytes,
    )?;
    if span.start_line == 0 {
        return Err(invalid_policy(
            "external_analysis.span.start_line",
            "line ranges are one-based",
        ));
    }
    if span.end_line < span.start_line {
        return Err(invalid_policy(
            "external_analysis.span.end_line",
            "end line must not precede start line",
        ));
    }
    Ok(())
}

fn validate_diagnostic(
    diagnostic: &ExternalAnalysisDiagnostic,
    bounds: ExternalAnalysisBounds,
) -> Result<()> {
    validate_text(
        "external_analysis.diagnostic.reason_code",
        &diagnostic.reason_code,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "external_analysis.diagnostic.message",
        &diagnostic.message,
        bounds.max_text_bytes,
    )?;
    if let Some(evidence_ref) = &diagnostic.evidence_ref {
        validate_artifact_ref(
            "external_analysis.diagnostic.evidence_ref",
            evidence_ref,
            bounds,
        )?;
    }
    Ok(())
}

fn validate_artifact_ref(
    field: &'static str,
    artifact_ref: &ExternalAnalysisArtifactRef,
    bounds: ExternalAnalysisBounds,
) -> Result<()> {
    validate_text(field, &artifact_ref.artifact_id, bounds.max_text_bytes)?;
    validate_text(field, &artifact_ref.digest, bounds.max_digest_bytes)?;
    validate_text(field, &artifact_ref.schema_version, bounds.max_text_bytes)?;
    if let Some(path) = &artifact_ref.path {
        validate_path(field, path, bounds.max_path_bytes)?;
    }
    Ok(())
}

fn validate_path(field: &'static str, path: &str, max_bytes: u32) -> Result<()> {
    validate_text(field, path, max_bytes)?;
    if path.starts_with('/') || path.contains("..") {
        return Err(invalid_policy(
            field,
            "paths must be workspace-relative and must not contain parent traversal",
        ));
    }
    Ok(())
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value == 0 {
        return Err(Error::InvalidBound { field });
    }
    Ok(())
}

fn validate_count(field: &'static str, actual_len: usize, max: u32) -> Result<()> {
    let actual = bounded_u32(actual_len);
    if actual > max {
        return Err(Error::BoundExceeded { field, actual, max });
    }
    Ok(())
}

fn validate_text(field: &'static str, value: &str, max_bytes: u32) -> Result<()> {
    let actual = bounded_u32(value.len());
    if actual == 0 {
        return Err(invalid_policy(field, "value must not be empty"));
    }
    if actual > max_bytes {
        return Err(Error::BoundExceeded {
            field,
            actual,
            max: max_bytes,
        });
    }
    Ok(())
}

fn invalid_policy(field: &'static str, reason: &'static str) -> Error {
    Error::InvalidPolicy {
        field,
        reason: String::from(reason),
    }
}

fn bounded_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artifact_ref(id: &str) -> ExternalAnalysisArtifactRef {
        ExternalAnalysisArtifactRef {
            artifact_id: String::from(id),
            path: Some(String::from("artifacts/tool-report.json")),
            digest: String::from("sha256:0123456789abcdef"),
            schema_version: String::from("vericoder.trajectory.v1"),
        }
    }

    fn valid_artifact() -> ExternalAnalysisArtifact {
        let source = artifact_ref("vericoder-trajectory-1");
        ExternalAnalysisArtifact {
            schema_version: String::from(EXTERNAL_ANALYSIS_SCHEMA_V1),
            artifact_id: String::from("external-analysis-1"),
            provenance: ExternalAnalysisToolProvenance {
                tool_kind: ExternalAnalysisToolKind::VericoderMvp,
                tool_version: Some(String::from("0.1.0")),
                invocation_id: String::from("run-1"),
                backend_id: String::from("vericoder-local"),
                profile_id: String::from("fixture"),
                capabilities: alloc::vec![
                    ExternalAnalysisCapability::ReadOnlyAnalysis,
                    ExternalAnalysisCapability::ProofChecking,
                ],
            },
            source_artifacts: alloc::vec![source.clone()],
            observations: alloc::vec![ExternalAnalysisObservation {
                observation_id: String::from("obs-1"),
                kind: ExternalAnalysisObservationKind::ProofTrajectory,
                span: Some(ExternalAnalysisSpan {
                    repository_id: String::from("repo-a"),
                    file_path: String::from("src/lib.rs"),
                    start_line: 3,
                    end_line: 7,
                    selected_text_digest: String::from("sha256:abcdef"),
                }),
                evidence_refs: alloc::vec![source.clone()],
                confidence_ppm: 900_000,
                reason_code: String::from("vericoder_proof_passed"),
                summary: String::from("bounded proof trajectory evidence"),
                bounded_snippet: Some(String::from("fn checked() {}")),
            }],
            diagnostics: alloc::vec![ExternalAnalysisDiagnostic {
                severity: ExternalAnalysisDiagnosticSeverity::Info,
                reason_code: String::from("fixture_imported"),
                message: String::from("fixture artifact imported"),
                evidence_ref: Some(source.clone()),
            }],
            no_mutation: ExternalAnalysisNoMutationEvidence {
                status: ExternalAnalysisNoMutationStatus::Verified,
                evidence_refs: alloc::vec![source],
                reason_code: None,
            },
        }
    }

    #[test]
    fn external_analysis_artifact_round_trips_through_json()
    -> core::result::Result<(), serde_json::Error> {
        let artifact = valid_artifact();
        assert_eq!(
            artifact.validate(ExternalAnalysisBounds::conservative_default()),
            Ok(())
        );
        let json = serde_json::to_string(&artifact)?;
        let decoded: ExternalAnalysisArtifact = serde_json::from_str(&json)?;
        assert_eq!(artifact, decoded);
        Ok(())
    }

    #[test]
    fn unsupported_schema_fails_closed() {
        let mut artifact = valid_artifact();
        artifact.schema_version = String::from("changebot.external-analysis.v2");
        assert!(matches!(
            artifact.validate(ExternalAnalysisBounds::conservative_default()),
            Err(Error::InvalidPolicy { field, .. })
                if field == "external_analysis.schema_version"
        ));
    }

    #[test]
    fn unsupported_tool_kind_fails_closed() {
        let mut artifact = valid_artifact();
        artifact.provenance.tool_kind = ExternalAnalysisToolKind::Unsupported;
        assert!(matches!(
            artifact.validate(ExternalAnalysisBounds::conservative_default()),
            Err(Error::InvalidPolicy { field, .. })
                if field == "external_analysis.provenance.tool_kind"
        ));
    }

    #[test]
    fn oversized_observations_fail_closed() {
        let mut artifact = valid_artifact();
        let cloned = artifact.observations.first().cloned();
        if let Some(observation) = cloned {
            artifact.observations.push(observation);
        }
        let mut bounds = ExternalAnalysisBounds::conservative_default();
        bounds.max_observations = 1;
        assert!(matches!(
            artifact.validate(bounds),
            Err(Error::BoundExceeded { field, actual: 2, max: 1 })
                if field == "external_analysis.observations"
        ));
    }

    #[test]
    fn missing_provenance_capability_fails_closed() {
        let mut artifact = valid_artifact();
        artifact.provenance.capabilities.clear();
        assert!(matches!(
            artifact.validate(ExternalAnalysisBounds::conservative_default()),
            Err(Error::InvalidPolicy { field, .. })
                if field == "external_analysis.provenance.capabilities"
        ));
    }

    #[test]
    fn verified_no_mutation_requires_evidence() {
        let mut artifact = valid_artifact();
        artifact.no_mutation.evidence_refs.clear();
        assert!(matches!(
            artifact.validate(ExternalAnalysisBounds::conservative_default()),
            Err(Error::InvalidPolicy { field, .. })
                if field == "external_analysis.no_mutation.evidence_refs"
        ));
    }

    #[test]
    fn unbounded_snippet_fails_closed() {
        let mut artifact = valid_artifact();
        if let Some(observation) = artifact.observations.get_mut(0) {
            observation.bounded_snippet = Some(String::from("source snippet that is too long"));
        }
        let mut bounds = ExternalAnalysisBounds::conservative_default();
        bounds.max_snippet_bytes = 8;
        assert!(matches!(
            artifact.validate(bounds),
            Err(Error::BoundExceeded { field, .. })
                if field == "external_analysis.observation.bounded_snippet"
        ));
    }

    #[test]
    fn unsupported_mutation_capability_fails_closed() {
        let mut artifact = valid_artifact();
        artifact
            .provenance
            .capabilities
            .push(ExternalAnalysisCapability::SourceMutation);
        assert!(matches!(
            artifact.validate(ExternalAnalysisBounds::conservative_default()),
            Err(Error::InvalidPolicy { field, .. })
                if field == "external_analysis.provenance.capabilities"
        ));
    }

    #[test]
    fn absolute_artifact_paths_fail_closed() {
        let mut artifact = valid_artifact();
        if let Some(source_artifact) = artifact.source_artifacts.get_mut(0) {
            source_artifact.path = Some(String::from("/tmp/tool-output.json"));
        }
        assert!(matches!(
            artifact.validate(ExternalAnalysisBounds::conservative_default()),
            Err(Error::InvalidPolicy { .. })
        ));
    }
}
