use std::fs;
use std::path::{Path, PathBuf};

use changebot_core::{
    Error, ExtractionCandidate, RadarCorrelationBounds, RadarCorrelationDashboard,
    RadarCorrelationFinding, RadarCorrelationPolicy, RadarCorrelationReport, Result,
    TigerstyleFinding, build_radar_correlation_dashboard, build_radar_correlation_report,
};
use serde::{Deserialize, Serialize};

pub const EXTRACTION_CANDIDATES_ARTIFACT_SCHEMA: &str = "changebot.extraction-candidates.v1";
pub const TIGERSTYLE_FINDINGS_ARTIFACT_SCHEMA: &str = "changebot.tigerstyle-findings.v1";
const DEFAULT_MAX_ARTIFACT_BYTES: u32 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadarCorrelationArtifactsConfig {
    pub extraction_candidates_path: PathBuf,
    pub tigerstyle_findings: Vec<TigerstyleFindingsArtifactSource>,
    pub policy: RadarCorrelationPolicy,
    pub bounds: RadarCorrelationBounds,
    pub max_artifact_bytes: u32,
    pub max_dashboard_candidate_ids: u32,
}

impl RadarCorrelationArtifactsConfig {
    pub fn new(
        extraction_candidates_path: PathBuf,
        tigerstyle_findings: Vec<TigerstyleFindingsArtifactSource>,
    ) -> Self {
        Self {
            extraction_candidates_path,
            tigerstyle_findings,
            policy: RadarCorrelationPolicy::conservative_default(),
            bounds: RadarCorrelationBounds::conservative_default(),
            max_artifact_bytes: DEFAULT_MAX_ARTIFACT_BYTES,
            max_dashboard_candidate_ids: 16,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TigerstyleFindingsArtifactSource {
    pub repository_id: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationArtifactsInput {
    pub extraction_candidates_path: String,
    pub tigerstyle_findings_paths: Vec<RadarCorrelationTigerstyleSource>,
    pub candidate_count: u32,
    pub finding_count: u32,
    pub policy: RadarCorrelationPolicy,
    pub bounds: RadarCorrelationBounds,
    pub diagnostics: Vec<RadarCorrelationArtifactDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationTigerstyleSource {
    pub repository_id: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationArtifactDiagnostic {
    pub artifact_path: String,
    pub reason: RadarCorrelationArtifactDiagnosticReason,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RadarCorrelationArtifactDiagnosticReason {
    MissingArtifact,
    StaleArtifact,
    EmptyTigerstyleSources,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationArtifactsReport {
    pub input: RadarCorrelationArtifactsInput,
    pub report: RadarCorrelationReport,
    pub dashboard: RadarCorrelationDashboard,
}

pub fn build_radar_correlation_from_artifacts(
    config: &RadarCorrelationArtifactsConfig,
) -> Result<RadarCorrelationArtifactsReport> {
    validate_config(config)?;
    let extraction = read_extraction_candidates_artifact(
        &config.extraction_candidates_path,
        config.max_artifact_bytes,
    )?;
    let mut diagnostics = Vec::new();
    let findings = read_tigerstyle_sources(config, &mut diagnostics)?;
    let report = build_radar_correlation_report(
        extraction.candidates,
        findings,
        config.policy,
        config.bounds,
    )?;
    let dashboard = build_radar_correlation_dashboard(&report, config.max_dashboard_candidate_ids);
    let input = RadarCorrelationArtifactsInput {
        extraction_candidates_path: path_string(&config.extraction_candidates_path),
        tigerstyle_findings_paths: source_paths(&config.tigerstyle_findings),
        candidate_count: report.summary.candidate_count,
        finding_count: report.summary.finding_count,
        policy: config.policy,
        bounds: config.bounds,
        diagnostics,
    };
    Ok(RadarCorrelationArtifactsReport {
        input,
        report,
        dashboard,
    })
}

fn validate_config(config: &RadarCorrelationArtifactsConfig) -> Result<()> {
    config.bounds.validate()?;
    if config.extraction_candidates_path.as_os_str().is_empty() {
        return Err(invalid_artifact(
            "radar_correlation.artifacts.extraction_candidates_path",
            "extraction candidates path is empty",
        ));
    }
    if config.max_artifact_bytes == 0 {
        return Err(Error::InvalidBound {
            field: "radar_correlation.artifacts.max_artifact_bytes",
        });
    }
    if config.max_dashboard_candidate_ids == 0 {
        return Err(Error::InvalidBound {
            field: "radar_correlation.artifacts.max_dashboard_candidate_ids",
        });
    }
    Ok(())
}

fn read_tigerstyle_sources(
    config: &RadarCorrelationArtifactsConfig,
    diagnostics: &mut Vec<RadarCorrelationArtifactDiagnostic>,
) -> Result<Vec<RadarCorrelationFinding>> {
    if config.tigerstyle_findings.is_empty() {
        diagnostics.push(diagnostic(
            "",
            RadarCorrelationArtifactDiagnosticReason::EmptyTigerstyleSources,
            "no Tiger Style finding artifacts configured",
        ));
        return Ok(Vec::new());
    }
    let mut findings = Vec::new();
    for source in &config.tigerstyle_findings {
        read_one_tigerstyle_source(source, config, diagnostics, &mut findings)?;
    }
    Ok(findings)
}

fn read_one_tigerstyle_source(
    source: &TigerstyleFindingsArtifactSource,
    config: &RadarCorrelationArtifactsConfig,
    diagnostics: &mut Vec<RadarCorrelationArtifactDiagnostic>,
    findings: &mut Vec<RadarCorrelationFinding>,
) -> Result<()> {
    validate_repository_id(&source.repository_id, config.bounds)?;
    if !source.path.exists() {
        diagnostics.push(diagnostic(
            &path_string(&source.path),
            RadarCorrelationArtifactDiagnosticReason::MissingArtifact,
            "Tiger Style findings artifact is missing",
        ));
        return Ok(());
    }
    let artifact = read_tigerstyle_findings_artifact(&source.path, config.max_artifact_bytes)?;
    if artifact.findings.is_empty() {
        diagnostics.push(diagnostic(
            &path_string(&source.path),
            RadarCorrelationArtifactDiagnosticReason::StaleArtifact,
            "Tiger Style findings artifact contains no findings",
        ));
    }
    for finding in artifact.findings {
        findings.push(convert_finding(&source.repository_id, finding));
    }
    Ok(())
}

fn read_extraction_candidates_artifact(
    path: &Path,
    max_bytes: u32,
) -> Result<ExtractionCandidatesArtifact> {
    let artifact: ExtractionCandidatesArtifact = read_json_artifact(
        path,
        max_bytes,
        "radar_correlation.artifacts.extraction_candidates",
    )?;
    artifact.validate()?;
    Ok(artifact)
}

fn read_tigerstyle_findings_artifact(
    path: &Path,
    max_bytes: u32,
) -> Result<TigerstyleFindingsArtifact> {
    let artifact: TigerstyleFindingsArtifact = read_json_artifact(
        path,
        max_bytes,
        "radar_correlation.artifacts.tigerstyle_findings",
    )?;
    artifact.validate()?;
    Ok(artifact)
}

fn read_json_artifact<T: for<'de> Deserialize<'de>>(
    path: &Path,
    max_bytes: u32,
    field: &'static str,
) -> Result<T> {
    let metadata = fs::metadata(path).map_err(|error| Error::InvalidPolicy {
        field,
        reason: format!("artifact unavailable: {error}"),
    })?;
    if !metadata.is_file() {
        return Err(invalid_artifact(field, "artifact path is not a file"));
    }
    if metadata.len() > u64::from(max_bytes) {
        return Err(Error::BoundExceeded {
            field,
            actual: u32::MAX,
            max: max_bytes,
        });
    }
    let json = fs::read_to_string(path).map_err(|error| Error::InvalidPolicy {
        field,
        reason: format!("unable to read artifact: {error}"),
    })?;
    if json.trim().is_empty() {
        return Err(invalid_artifact(field, "artifact is empty"));
    }
    serde_json::from_str(&json).map_err(|error| Error::InvalidPolicy {
        field,
        reason: format!("malformed artifact JSON: {error}"),
    })
}

fn convert_finding(repository_id: &str, finding: TigerstyleFinding) -> RadarCorrelationFinding {
    RadarCorrelationFinding {
        finding_id: finding.finding_id,
        repository_id: String::from(repository_id),
        file_path: finding.file_path,
        line: finding.line,
        lint: finding.lint,
        group: finding.group,
        severity: finding.severity,
        rank_score: finding.rank_score,
    }
}

#[derive(Debug, Deserialize)]
struct ExtractionCandidatesArtifact {
    #[serde(default)]
    schema_version: Option<String>,
    command: String,
    candidate_count: u32,
    #[serde(default)]
    excluded_count: u32,
    candidates: Vec<ExtractionCandidate>,
    #[serde(default)]
    excluded_candidates: Vec<ExtractionCandidate>,
}

impl ExtractionCandidatesArtifact {
    fn validate(&self) -> Result<()> {
        validate_schema(
            self.schema_version.as_deref(),
            EXTRACTION_CANDIDATES_ARTIFACT_SCHEMA,
            "radar_correlation.artifacts.extraction_schema_version",
        )?;
        if self.command != "extraction-radar" {
            return Err(invalid_artifact(
                "radar_correlation.artifacts.extraction_command",
                "expected extraction-radar candidates artifact",
            ));
        }
        validate_declared_count(
            "radar_correlation.artifacts.extraction_candidate_count",
            self.candidate_count,
            self.candidates.len(),
        )?;
        validate_declared_count(
            "radar_correlation.artifacts.extraction_excluded_count",
            self.excluded_count,
            self.excluded_candidates.len(),
        )
    }
}

#[derive(Debug, Deserialize)]
struct TigerstyleFindingsArtifact {
    #[serde(default)]
    schema_version: Option<String>,
    command: String,
    finding_count: u32,
    findings: Vec<TigerstyleFinding>,
}

impl TigerstyleFindingsArtifact {
    fn validate(&self) -> Result<()> {
        validate_schema(
            self.schema_version.as_deref(),
            TIGERSTYLE_FINDINGS_ARTIFACT_SCHEMA,
            "radar_correlation.artifacts.tigerstyle_schema_version",
        )?;
        if self.command != "tigerstyle-radar" {
            return Err(invalid_artifact(
                "radar_correlation.artifacts.tigerstyle_command",
                "expected tigerstyle-radar findings artifact",
            ));
        }
        validate_declared_count(
            "radar_correlation.artifacts.tigerstyle_finding_count",
            self.finding_count,
            self.findings.len(),
        )
    }
}

fn validate_schema(
    schema: Option<&str>,
    expected: &'static str,
    field: &'static str,
) -> Result<()> {
    if let Some(schema) = schema
        && schema != expected
    {
        return Err(invalid_artifact(
            field,
            "unsupported artifact schema version",
        ));
    }
    Ok(())
}

fn validate_declared_count(field: &'static str, declared: u32, actual: usize) -> Result<()> {
    if declared != bounded_len(actual) {
        return Err(invalid_artifact(
            field,
            "declared count does not match artifact items",
        ));
    }
    Ok(())
}

fn validate_repository_id(repository_id: &str, bounds: RadarCorrelationBounds) -> Result<()> {
    if repository_id.trim() != repository_id || repository_id.is_empty() {
        return Err(invalid_artifact(
            "radar_correlation.artifacts.repository_id",
            "repository id must be non-empty without surrounding whitespace",
        ));
    }
    if repository_id.len() > bounds.max_text_bytes as usize {
        return Err(Error::BoundExceeded {
            field: "radar_correlation.artifacts.repository_id",
            actual: bounded_len(repository_id.len()),
            max: bounds.max_text_bytes,
        });
    }
    Ok(())
}

fn source_paths(
    sources: &[TigerstyleFindingsArtifactSource],
) -> Vec<RadarCorrelationTigerstyleSource> {
    sources
        .iter()
        .map(|source| RadarCorrelationTigerstyleSource {
            repository_id: source.repository_id.clone(),
            path: path_string(&source.path),
        })
        .collect()
}

fn diagnostic(
    artifact_path: &str,
    reason: RadarCorrelationArtifactDiagnosticReason,
    detail: &str,
) -> RadarCorrelationArtifactDiagnostic {
    RadarCorrelationArtifactDiagnostic {
        artifact_path: String::from(artifact_path),
        reason,
        detail: String::from(detail),
    }
}

fn invalid_artifact(field: &'static str, reason: &str) -> Error {
    Error::InvalidPolicy {
        field,
        reason: String::from(reason),
    }
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn bounded_len(value: usize) -> u32 {
    if value > u32::MAX as usize {
        return u32::MAX;
    }
    value as u32
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use changebot_core::{
        Error, ExtractionClassification, ExtractionRegion, TigerstyleFixability, TigerstyleGroup,
        TigerstyleSeverity,
    };

    use super::*;

    #[test]
    fn valid_artifacts_build_correlated_report()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("valid_artifacts_build_correlated_report")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        write_file(
            &extraction_path,
            &extraction_json(Some(EXTRACTION_CANDIDATES_ARTIFACT_SCHEMA)),
        )?;
        write_file(
            &tiger_path,
            &tiger_json(Some(TIGERSTYLE_FINDINGS_ARTIFACT_SCHEMA)),
        )?;

        let report = build_radar_correlation_from_artifacts(&config(&extraction_path, &tiger_path));
        assert!(report.is_ok());
        let Ok(report) = report else {
            return Ok(());
        };
        assert_eq!(report.input.candidate_count, 1);
        assert_eq!(report.input.finding_count, 1);
        assert_eq!(report.report.summary.overlap_count, 1);
        assert_eq!(
            report.dashboard.top_candidate_ids,
            vec![String::from("cluster-a")]
        );
        Ok(())
    }

    #[test]
    fn no_overlap_artifacts_still_report_summary()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("no_overlap_artifacts_still_report_summary")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        write_file(&extraction_path, &extraction_json(None))?;
        write_file(&tiger_path, &tiger_json_with_path("src/other.rs"))?;

        let report = build_radar_correlation_from_artifacts(&config(&extraction_path, &tiger_path));
        assert!(report.is_ok());
        let Ok(report) = report else {
            return Ok(());
        };
        assert_eq!(report.report.summary.overlap_count, 0);
        assert_eq!(report.report.summary.unmatched_finding_count, 1);
        Ok(())
    }

    #[test]
    fn missing_tigerstyle_artifact_is_preserved_as_diagnostic()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("missing_tigerstyle_artifact_is_preserved_as_diagnostic")?;
        let extraction_path = root.join("extraction-candidates.json");
        let missing_path = root.join("missing-tigerstyle-findings.json");
        write_file(&extraction_path, &extraction_json(None))?;

        let report =
            build_radar_correlation_from_artifacts(&config(&extraction_path, &missing_path));
        assert!(report.is_ok());
        let Ok(report) = report else {
            return Ok(());
        };
        assert_eq!(report.input.finding_count, 0);
        assert!(report.input.diagnostics.iter().any(|entry| {
            entry.reason == RadarCorrelationArtifactDiagnosticReason::MissingArtifact
        }));
        Ok(())
    }

    #[test]
    fn malformed_json_fails_closed() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("malformed_json_fails_closed")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        write_file(&extraction_path, "{not-json")?;
        write_file(&tiger_path, &tiger_json(None))?;

        let result = build_radar_correlation_from_artifacts(&config(&extraction_path, &tiger_path));
        assert!(matches!(result, Err(Error::InvalidPolicy { .. })));
        Ok(())
    }

    #[test]
    fn unsupported_schema_version_fails_closed()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("unsupported_schema_version_fails_closed")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        write_file(
            &extraction_path,
            &extraction_json(Some("changebot.extraction-candidates.v9")),
        )?;
        write_file(&tiger_path, &tiger_json(None))?;

        let result = build_radar_correlation_from_artifacts(&config(&extraction_path, &tiger_path));
        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "radar_correlation.artifacts.extraction_schema_version",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn oversized_artifact_fails_closed() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("oversized_artifact_fails_closed")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        write_file(&extraction_path, &extraction_json(None))?;
        write_file(&tiger_path, &tiger_json(None))?;
        let mut config = config(&extraction_path, &tiger_path);
        config.max_artifact_bytes = 8;

        let result = build_radar_correlation_from_artifacts(&config);
        assert!(matches!(result, Err(Error::BoundExceeded { .. })));
        Ok(())
    }

    #[test]
    fn path_repository_mismatch_produces_no_overlap()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("path_repository_mismatch_produces_no_overlap")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        write_file(&extraction_path, &extraction_json(None))?;
        write_file(&tiger_path, &tiger_json(None))?;
        let mut config = config(&extraction_path, &tiger_path);
        if let Some(source) = config.tigerstyle_findings.first_mut() {
            source.repository_id = String::from("repo-b");
        }

        let report = build_radar_correlation_from_artifacts(&config);
        assert!(report.is_ok());
        let Ok(report) = report else {
            return Ok(());
        };
        assert_eq!(report.report.summary.overlap_count, 0);
        assert_eq!(report.report.summary.unmatched_finding_count, 1);
        Ok(())
    }

    #[test]
    fn adapter_does_not_read_or_mutate_source_files()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("adapter_does_not_read_or_mutate_source_files")?;
        let source_root = root.join("repo-a/src");
        fs::create_dir_all(&source_root)?;
        let source_path = source_root.join("lib.rs");
        write_file(&source_path, "const SECRET_TOKEN: &str = \"[REDACTED]\";\n")?;
        let before = fs::read_to_string(&source_path)?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        write_file(&extraction_path, &extraction_json(None))?;
        write_file(
            &tiger_path,
            &tiger_json_with_message("token leaked in scanner message"),
        )?;

        let report = build_radar_correlation_from_artifacts(&config(&extraction_path, &tiger_path));
        assert!(report.is_ok());
        let after = fs::read_to_string(&source_path)?;
        assert_eq!(before, after);
        let serialized = serde_json::to_string(&report?)?;
        assert!(!serialized.contains("token leaked"));
        Ok(())
    }

    fn config(extraction_path: &Path, tiger_path: &Path) -> RadarCorrelationArtifactsConfig {
        RadarCorrelationArtifactsConfig::new(
            extraction_path.to_path_buf(),
            vec![TigerstyleFindingsArtifactSource {
                repository_id: String::from("repo-a"),
                path: tiger_path.to_path_buf(),
            }],
        )
    }

    fn extraction_json(schema: Option<&str>) -> String {
        format!(
            "{{{}\"command\":\"extraction-radar\",\"candidate_count\":1,\"excluded_count\":0,\"candidates\":[{}],\"excluded_candidates\":[]}}",
            schema_field(schema),
            serde_json::to_string(&candidate()).unwrap_or_default()
        )
    }

    fn tiger_json(schema: Option<&str>) -> String {
        tiger_json_with_path_and_message(schema, "src/lib.rs", "no unwrap")
    }

    fn tiger_json_with_path(path: &str) -> String {
        tiger_json_with_path_and_message(None, path, "no unwrap")
    }

    fn tiger_json_with_message(message: &str) -> String {
        tiger_json_with_path_and_message(None, "src/lib.rs", message)
    }

    fn tiger_json_with_path_and_message(schema: Option<&str>, path: &str, message: &str) -> String {
        let finding = TigerstyleFinding {
            finding_id: String::from("finding-a"),
            lint: String::from("no_unwrap"),
            group: TigerstyleGroup::Safety,
            severity: TigerstyleSeverity::Error,
            file_path: String::from(path),
            line: 12,
            column: 4,
            message: String::from(message),
            suggestion: Some(String::from("use ?")),
            fixability: TigerstyleFixability::MachineApplicable,
            principle: String::from("safety"),
            crate_name: String::from("crate-a"),
            rank_score: 1_200,
        };
        format!(
            "{{{}\"command\":\"tigerstyle-radar\",\"finding_count\":1,\"findings\":[{}]}}",
            schema_field(schema),
            serde_json::to_string(&finding).unwrap_or_default()
        )
    }

    fn schema_field(schema: Option<&str>) -> String {
        schema
            .map(|schema| format!("\"schema_version\":\"{schema}\","))
            .unwrap_or_default()
    }

    fn candidate() -> ExtractionCandidate {
        ExtractionCandidate {
            cluster_id: String::from("cluster-a"),
            regions: vec![ExtractionRegion {
                repository_id: String::from("repo-a"),
                file_path: String::from("src/lib.rs"),
                language: String::from("rust"),
                start_line: 10,
                end_line: 20,
                line_count: 11,
                token_count: 100,
                selected_text_digest: String::from("sha256:abc123"),
            }],
            duplicated_lines: 20,
            duplicated_tokens: 200,
            similarity_ppm: 950_000,
            classification: ExtractionClassification::SharedLibraryCandidate,
            exclusion_reason: None,
            rank_score: 4_000,
        }
    }

    fn test_root(name: &str) -> std::io::Result<PathBuf> {
        let root = std::env::temp_dir().join(format!(
            "changebot-radar-correlation-artifacts-{name}-{}",
            std::process::id()
        ));
        if root.exists() {
            fs::remove_dir_all(&root)?;
        }
        fs::create_dir_all(&root)?;
        Ok(root)
    }

    fn write_file(path: &Path, content: &str) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, content)
    }
}
