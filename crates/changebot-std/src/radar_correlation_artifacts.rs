use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use changebot_core::{
    Error, ExternalAnalysisArtifact, ExternalAnalysisBounds, ExternalAnalysisObservation,
    ExtractionCandidate, RadarCorrelationBounds, RadarCorrelationCount, RadarCorrelationDashboard,
    RadarCorrelationFinding, RadarCorrelationPolicy, RadarCorrelationReport, Result,
    TigerstyleFinding, build_radar_correlation_dashboard, build_radar_correlation_report,
};
use serde::{Deserialize, Serialize};

use crate::ExternalAnalysisArtifactsReport;

pub const EXTRACTION_CANDIDATES_ARTIFACT_SCHEMA: &str = "changebot.extraction-candidates.v1";
pub const TIGERSTYLE_FINDINGS_ARTIFACT_SCHEMA: &str = "changebot.tigerstyle-findings.v1";
const DEFAULT_MAX_ARTIFACT_BYTES: u32 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadarCorrelationArtifactsConfig {
    pub extraction_candidates_path: PathBuf,
    pub tigerstyle_findings: Vec<TigerstyleFindingsArtifactSource>,
    pub external_analysis: Vec<ExternalAnalysisArtifactSource>,
    pub external_analysis_bounds: ExternalAnalysisBounds,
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
            external_analysis: Vec::new(),
            external_analysis_bounds: ExternalAnalysisBounds::conservative_default(),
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalAnalysisArtifactSource {
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationArtifactsInput {
    pub extraction_candidates_path: String,
    pub tigerstyle_findings_paths: Vec<RadarCorrelationTigerstyleSource>,
    pub external_analysis_paths: Vec<String>,
    pub candidate_count: u32,
    pub finding_count: u32,
    pub external_observation_count: u32,
    pub external_correlation_count: u32,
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
    pub external_correlations: Vec<ExternalAnalysisCorrelation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAnalysisCorrelation {
    pub candidate_id: String,
    pub observation_id: String,
    pub tool_kind: String,
    pub repository_id: String,
    pub file_path: String,
    pub region_start_line: u32,
    pub region_end_line: u32,
    pub observation_start_line: u32,
    pub observation_end_line: u32,
    pub selected_text_digest: String,
    pub source_artifact_ids: Vec<String>,
    pub match_reasons: Vec<ExternalAnalysisCorrelationReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExternalAnalysisCorrelationReason {
    SpanOverlap,
    SelectedTextDigest,
    SourceArtifactId,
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
    let candidates = extraction.candidates;
    let external_artifacts = read_external_analysis_sources(config)?;
    let external_correlations = correlate_external_analysis(&candidates, &external_artifacts)?;
    let external_observation_count = count_external_observations(&external_artifacts)?;
    let report =
        build_radar_correlation_report(candidates, findings, config.policy, config.bounds)?;
    let mut dashboard =
        build_radar_correlation_dashboard(&report, config.max_dashboard_candidate_ids);
    enrich_dashboard_with_external_summary(
        &mut dashboard,
        external_observation_count,
        &external_correlations,
        config,
    )?;
    let input = RadarCorrelationArtifactsInput {
        extraction_candidates_path: path_string(&config.extraction_candidates_path),
        tigerstyle_findings_paths: source_paths(&config.tigerstyle_findings),
        external_analysis_paths: external_source_paths(&config.external_analysis),
        candidate_count: report.summary.candidate_count,
        finding_count: report.summary.finding_count,
        external_observation_count,
        external_correlation_count: bounded_len(external_correlations.len()),
        policy: config.policy,
        bounds: config.bounds,
        diagnostics,
    };
    Ok(RadarCorrelationArtifactsReport {
        input,
        report,
        dashboard,
        external_correlations,
    })
}

fn enrich_dashboard_with_external_summary(
    dashboard: &mut RadarCorrelationDashboard,
    external_observation_count: u32,
    external_correlations: &[ExternalAnalysisCorrelation],
    config: &RadarCorrelationArtifactsConfig,
) -> Result<()> {
    dashboard.external_observation_count = external_observation_count;
    dashboard.external_correlation_count = bounded_len(external_correlations.len());
    dashboard.external_correlated_candidate_count =
        bounded_len(unique_external_candidate_ids(external_correlations).len());
    dashboard.external_top_candidate_ids =
        external_top_candidate_ids(external_correlations, config.max_dashboard_candidate_ids);
    dashboard.external_counts_by_tool_kind =
        external_counts_from(external_correlations, config.bounds, |correlation| {
            correlation.tool_kind.as_str()
        })?;
    dashboard.external_counts_by_match_reason =
        external_reason_counts(external_correlations, config.bounds)?;
    Ok(())
}

fn unique_external_candidate_ids(
    external_correlations: &[ExternalAnalysisCorrelation],
) -> BTreeSet<String> {
    external_correlations
        .iter()
        .map(|correlation| correlation.candidate_id.clone())
        .collect()
}

fn external_top_candidate_ids(
    external_correlations: &[ExternalAnalysisCorrelation],
    max_top_candidate_ids: u32,
) -> Vec<String> {
    let mut ids = Vec::new();
    for correlation in external_correlations {
        if ids.len() >= max_top_candidate_ids as usize {
            break;
        }
        push_unique(&mut ids, &correlation.candidate_id);
    }
    ids
}

fn external_reason_counts(
    external_correlations: &[ExternalAnalysisCorrelation],
    bounds: RadarCorrelationBounds,
) -> Result<Vec<RadarCorrelationCount>> {
    let mut counts = BTreeMap::new();
    for correlation in external_correlations {
        for reason in &correlation.match_reasons {
            let entry = counts.entry(format!("{reason:?}")).or_insert(0u32);
            *entry = entry.saturating_add(1);
        }
    }
    counts_to_vec(
        counts,
        bounds,
        "radar_correlation.external_match_reason_counts",
    )
}

fn external_counts_from(
    external_correlations: &[ExternalAnalysisCorrelation],
    bounds: RadarCorrelationBounds,
    key: impl Fn(&ExternalAnalysisCorrelation) -> &str,
) -> Result<Vec<RadarCorrelationCount>> {
    let mut counts = BTreeMap::new();
    for correlation in external_correlations {
        let entry = counts.entry(String::from(key(correlation))).or_insert(0u32);
        *entry = entry.saturating_add(1);
    }
    counts_to_vec(
        counts,
        bounds,
        "radar_correlation.external_tool_kind_counts",
    )
}

fn counts_to_vec(
    counts: BTreeMap<String, u32>,
    bounds: RadarCorrelationBounds,
    field: &'static str,
) -> Result<Vec<RadarCorrelationCount>> {
    if counts.len() > bounds.max_aggregates as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_len(counts.len()),
            max: bounds.max_aggregates,
        });
    }
    Ok(counts
        .into_iter()
        .map(|(key, count)| RadarCorrelationCount { key, count })
        .collect())
}

fn validate_config(config: &RadarCorrelationArtifactsConfig) -> Result<()> {
    config.bounds.validate()?;
    config.external_analysis_bounds.validate()?;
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

fn read_external_analysis_sources(
    config: &RadarCorrelationArtifactsConfig,
) -> Result<Vec<ExternalAnalysisArtifact>> {
    let mut artifacts = Vec::new();
    for source in &config.external_analysis {
        read_external_analysis_source(source, config, &mut artifacts)?;
    }
    Ok(artifacts)
}

fn read_external_analysis_source(
    source: &ExternalAnalysisArtifactSource,
    config: &RadarCorrelationArtifactsConfig,
    artifacts: &mut Vec<ExternalAnalysisArtifact>,
) -> Result<()> {
    match read_and_validate_external_analysis_artifact(&source.path, config) {
        Ok(artifact) => {
            artifacts.push(artifact);
            Ok(())
        }
        Err(direct_error) => {
            let loaded_before = artifacts.len();
            let report: ExternalAnalysisArtifactsReport = read_json_artifact(
                &source.path,
                config.max_artifact_bytes,
                "radar_correlation.artifacts.external_analysis_report",
            )?;
            validate_external_analysis_import_report(&report, config)?;
            for artifact_path in &report.input.artifact_paths {
                let resolved_path = resolve_report_artifact_path(&source.path, artifact_path)?;
                let artifact = read_and_validate_external_analysis_artifact(&resolved_path, config)
                    .map_err(|error| match error {
                        Error::InvalidPolicy { field, reason } => Error::InvalidPolicy {
                            field,
                            reason: format!(
                                "external-analysis import report referenced invalid artifact `{}`: {reason}",
                                resolved_path.display()
                            ),
                        },
                        other => other,
                    })?;
                artifacts.push(artifact);
            }
            if artifacts.len() == loaded_before {
                return Err(direct_error);
            }
            Ok(())
        }
    }
}

fn read_and_validate_external_analysis_artifact(
    path: &Path,
    config: &RadarCorrelationArtifactsConfig,
) -> Result<ExternalAnalysisArtifact> {
    let artifact: ExternalAnalysisArtifact = read_json_artifact(
        path,
        config.max_artifact_bytes,
        "radar_correlation.artifacts.external_analysis",
    )?;
    artifact.validate(config.external_analysis_bounds)?;
    Ok(artifact)
}

fn validate_external_analysis_import_report(
    report: &ExternalAnalysisArtifactsReport,
    config: &RadarCorrelationArtifactsConfig,
) -> Result<()> {
    if report.command != "external-analysis" {
        return Err(invalid_artifact(
            "radar_correlation.artifacts.external_analysis_report_command",
            "expected external-analysis import report",
        ));
    }
    report.input.bounds.validate()?;
    if report.input.artifact_count != bounded_len(report.input.artifact_paths.len()) {
        return Err(invalid_artifact(
            "radar_correlation.artifacts.external_analysis_report_artifact_count",
            "declared artifact count does not match report artifact paths",
        ));
    }
    if report.input.artifact_paths.is_empty() {
        return Err(invalid_artifact(
            "radar_correlation.artifacts.external_analysis_report_artifact_paths",
            "external-analysis import report lists no artifact paths",
        ));
    }
    if report.input.artifact_paths.len() > config.external_analysis_bounds.max_artifacts as usize {
        return Err(Error::BoundExceeded {
            field: "radar_correlation.artifacts.external_analysis_report_artifact_paths",
            actual: bounded_len(report.input.artifact_paths.len()),
            max: config.external_analysis_bounds.max_artifacts,
        });
    }
    if report.accepted_count != bounded_len(report.accepted_artifacts.len()) {
        return Err(invalid_artifact(
            "radar_correlation.artifacts.external_analysis_report_accepted_count",
            "declared accepted count does not match report accepted artifacts",
        ));
    }
    Ok(())
}

fn resolve_report_artifact_path(report_path: &Path, artifact_path: &str) -> Result<PathBuf> {
    if artifact_path.trim() != artifact_path || artifact_path.is_empty() {
        return Err(invalid_artifact(
            "radar_correlation.artifacts.external_analysis_report_artifact_path",
            "referenced artifact path must be non-empty without surrounding whitespace",
        ));
    }
    let path = PathBuf::from(artifact_path);
    if path.is_absolute() {
        return Ok(path);
    }
    let Some(parent) = report_path.parent() else {
        return Ok(path);
    };
    Ok(parent.join(path))
}

fn correlate_external_analysis(
    candidates: &[ExtractionCandidate],
    artifacts: &[ExternalAnalysisArtifact],
) -> Result<Vec<ExternalAnalysisCorrelation>> {
    let mut correlations = Vec::new();
    for artifact in artifacts {
        for observation in &artifact.observations {
            collect_external_observation_correlations(
                candidates,
                artifact,
                observation,
                &mut correlations,
            )?;
        }
    }
    Ok(correlations)
}

fn collect_external_observation_correlations(
    candidates: &[ExtractionCandidate],
    artifact: &ExternalAnalysisArtifact,
    observation: &ExternalAnalysisObservation,
    correlations: &mut Vec<ExternalAnalysisCorrelation>,
) -> Result<()> {
    let Some(span) = &observation.span else {
        return Ok(());
    };
    for candidate in candidates {
        for region in &candidate.regions {
            let match_reasons = external_match_reasons(region, span, observation, artifact);
            if match_reasons.is_empty() {
                continue;
            }
            correlations.push(ExternalAnalysisCorrelation {
                candidate_id: candidate.cluster_id.clone(),
                observation_id: observation.observation_id.clone(),
                tool_kind: format!("{:?}", artifact.provenance.tool_kind),
                repository_id: span.repository_id.clone(),
                file_path: span.file_path.clone(),
                region_start_line: region.start_line,
                region_end_line: region.end_line,
                observation_start_line: span.start_line,
                observation_end_line: span.end_line,
                selected_text_digest: span.selected_text_digest.clone(),
                source_artifact_ids: external_source_artifact_ids(observation, artifact),
                match_reasons,
            });
        }
    }
    Ok(())
}

fn external_match_reasons(
    region: &changebot_core::ExtractionRegion,
    span: &changebot_core::ExternalAnalysisSpan,
    observation: &ExternalAnalysisObservation,
    artifact: &ExternalAnalysisArtifact,
) -> Vec<ExternalAnalysisCorrelationReason> {
    let mut reasons = Vec::new();
    if region.repository_id != span.repository_id || region.file_path != span.file_path {
        return reasons;
    }
    if span.start_line <= region.end_line && span.end_line >= region.start_line {
        reasons.push(ExternalAnalysisCorrelationReason::SpanOverlap);
    }
    if !span.selected_text_digest.is_empty()
        && span.selected_text_digest == region.selected_text_digest
    {
        reasons.push(ExternalAnalysisCorrelationReason::SelectedTextDigest);
    }
    if has_shared_source_artifact_id(observation, artifact) {
        reasons.push(ExternalAnalysisCorrelationReason::SourceArtifactId);
    }
    reasons
}

fn has_shared_source_artifact_id(
    observation: &ExternalAnalysisObservation,
    artifact: &ExternalAnalysisArtifact,
) -> bool {
    observation.evidence_refs.iter().any(|evidence| {
        artifact
            .source_artifacts
            .iter()
            .any(|source| source.artifact_id == evidence.artifact_id)
    })
}

fn external_source_artifact_ids(
    observation: &ExternalAnalysisObservation,
    artifact: &ExternalAnalysisArtifact,
) -> Vec<String> {
    let mut ids = Vec::new();
    for evidence in &observation.evidence_refs {
        push_unique(&mut ids, &evidence.artifact_id);
    }
    for source in &artifact.source_artifacts {
        push_unique(&mut ids, &source.artifact_id);
    }
    ids
}

fn push_unique(values: &mut Vec<String>, value: &str) {
    if !values.iter().any(|existing| existing == value) {
        values.push(String::from(value));
    }
}

fn count_external_observations(artifacts: &[ExternalAnalysisArtifact]) -> Result<u32> {
    let mut count = 0u32;
    for artifact in artifacts {
        count = count
            .checked_add(bounded_len(artifact.observations.len()))
            .ok_or(Error::BoundExceeded {
                field: "radar_correlation.artifacts.external_observations",
                actual: u32::MAX,
                max: count,
            })?;
    }
    Ok(count)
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

fn external_source_paths(sources: &[ExternalAnalysisArtifactSource]) -> Vec<String> {
    sources
        .iter()
        .map(|source| path_string(&source.path))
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
    fn external_analysis_artifacts_correlate_by_span_digest_and_source_id()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("external_analysis_artifacts_correlate_by_span_digest_and_source_id")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        let external_path = root.join("external-analysis.json");
        write_file(&extraction_path, &extraction_json(None))?;
        write_file(&tiger_path, &tiger_json(None))?;
        write_file(&external_path, &external_analysis_json("sha256:abc123"))?;
        let mut config = config(&extraction_path, &tiger_path);
        config.external_analysis = vec![ExternalAnalysisArtifactSource {
            path: external_path,
        }];

        let report = build_radar_correlation_from_artifacts(&config)?;

        assert_external_correlation_report(&report)?;
        Ok(())
    }

    #[test]
    fn external_analysis_import_report_input_resolves_referenced_artifacts()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root =
            test_root("external_analysis_import_report_input_resolves_referenced_artifacts")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        let external_path = root.join("external-analysis.json");
        let import_report_path = root.join("external-analysis-report.json");
        write_file(&extraction_path, &extraction_json(None))?;
        write_file(&tiger_path, &tiger_json(None))?;
        write_file(&external_path, &external_analysis_json("sha256:abc123"))?;
        let import_report = crate::import_external_analysis_artifacts(
            &crate::ExternalAnalysisArtifactsConfig::new(vec![external_path]),
        )?;
        write_file(
            &import_report_path,
            &serde_json::to_string_pretty(&import_report)?,
        )?;
        let mut config = config(&extraction_path, &tiger_path);
        config.external_analysis = vec![ExternalAnalysisArtifactSource {
            path: import_report_path,
        }];

        let report = build_radar_correlation_from_artifacts(&config)?;

        assert_external_correlation_report(&report)?;
        Ok(())
    }

    #[test]
    fn external_analysis_import_report_missing_reference_fails_closed()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = test_root("external_analysis_import_report_missing_reference_fails_closed")?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        let external_path = root.join("external-analysis.json");
        let import_report_path = root.join("external-analysis-report.json");
        write_file(&extraction_path, &extraction_json(None))?;
        write_file(&tiger_path, &tiger_json(None))?;
        write_file(&external_path, &external_analysis_json("sha256:abc123"))?;
        let mut import_report = crate::import_external_analysis_artifacts(
            &crate::ExternalAnalysisArtifactsConfig::new(vec![external_path]),
        )?;
        import_report.input.artifact_paths = vec![path_string(&root.join("missing.json"))];
        write_file(
            &import_report_path,
            &serde_json::to_string_pretty(&import_report)?,
        )?;
        let mut config = config(&extraction_path, &tiger_path);
        config.external_analysis = vec![ExternalAnalysisArtifactSource {
            path: import_report_path,
        }];

        let result = build_radar_correlation_from_artifacts(&config);

        assert!(matches!(result, Err(Error::InvalidPolicy { .. })));
        Ok(())
    }

    fn assert_external_correlation_report(
        report: &RadarCorrelationArtifactsReport,
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        assert_eq!(report.input.external_observation_count, 1);
        assert_eq!(report.input.external_correlation_count, 1);
        assert_eq!(report.dashboard.external_observation_count, 1);
        assert_eq!(report.dashboard.external_correlation_count, 1);
        assert_eq!(report.dashboard.external_correlated_candidate_count, 1);
        assert_eq!(
            report.dashboard.external_top_candidate_ids,
            vec![String::from("cluster-a")]
        );
        assert!(
            report
                .dashboard
                .external_counts_by_tool_kind
                .iter()
                .any(|entry| { entry.key == "VericoderMvp" && entry.count == 1 })
        );
        assert!(
            report
                .dashboard
                .external_counts_by_match_reason
                .iter()
                .any(|entry| { entry.key == "SpanOverlap" && entry.count == 1 })
        );
        assert!(
            report
                .dashboard
                .external_counts_by_match_reason
                .iter()
                .any(|entry| { entry.key == "SelectedTextDigest" && entry.count == 1 })
        );
        assert!(
            report
                .dashboard
                .external_counts_by_match_reason
                .iter()
                .any(|entry| { entry.key == "SourceArtifactId" && entry.count == 1 })
        );
        let Some(correlation) = report.external_correlations.first() else {
            return Err("missing external correlation".into());
        };
        assert_eq!(correlation.candidate_id, "cluster-a");
        assert_eq!(correlation.observation_id, "obs-1");
        assert!(
            correlation
                .source_artifact_ids
                .iter()
                .any(|id| id == "vericoder-trajectory")
        );
        assert!(
            correlation
                .match_reasons
                .contains(&ExternalAnalysisCorrelationReason::SpanOverlap)
        );
        assert!(
            correlation
                .match_reasons
                .contains(&ExternalAnalysisCorrelationReason::SelectedTextDigest)
        );
        assert!(
            correlation
                .match_reasons
                .contains(&ExternalAnalysisCorrelationReason::SourceArtifactId)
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
        assert_eq!(report.dashboard.external_observation_count, 0);
        assert_eq!(report.dashboard.external_correlation_count, 0);
        assert_eq!(report.dashboard.external_correlated_candidate_count, 0);
        assert!(report.dashboard.external_top_candidate_ids.is_empty());
        assert!(report.dashboard.external_counts_by_tool_kind.is_empty());
        assert!(report.dashboard.external_counts_by_match_reason.is_empty());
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
        assert_eq!(report.dashboard.external_observation_count, 0);
        assert_eq!(report.dashboard.external_correlation_count, 0);
        assert_eq!(report.dashboard.external_correlated_candidate_count, 0);
        assert!(report.dashboard.external_top_candidate_ids.is_empty());
        assert!(report.dashboard.external_counts_by_tool_kind.is_empty());
        assert!(report.dashboard.external_counts_by_match_reason.is_empty());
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

    fn external_analysis_json(digest: &str) -> String {
        format!(
            r#"{{
  "schema_version":"changebot.external-analysis.v1",
  "artifact_id":"external-artifact-1",
  "provenance":{{
    "tool_kind":"VericoderMvp",
    "tool_version":"0.1.0",
    "invocation_id":"external-run-1",
    "backend_id":"fixture",
    "profile_id":"proof",
    "capabilities":["ReadOnlyAnalysis","ProofChecking"]
  }},
  "source_artifacts":[{{"artifact_id":"vericoder-trajectory","path":"artifacts/trajectory.json","digest":"sha256:source","schema_version":"vericoder.trajectory.v1"}}],
  "observations":[{{
    "observation_id":"obs-1",
    "kind":"ProofTrajectory",
    "span":{{"repository_id":"repo-a","file_path":"src/lib.rs","start_line":12,"end_line":12,"selected_text_digest":"{digest}"}},
    "evidence_refs":[{{"artifact_id":"vericoder-trajectory","path":"artifacts/trajectory.json","digest":"sha256:source","schema_version":"vericoder.trajectory.v1"}}],
    "confidence_ppm":900000,
    "reason_code":"proof_trajectory",
    "summary":"external proof evidence at same span",
    "bounded_snippet":null
  }}],
  "diagnostics":[],
  "no_mutation":{{"status":"Verified","evidence_refs":[{{"artifact_id":"vericoder-trajectory","path":"artifacts/trajectory.json","digest":"sha256:source","schema_version":"vericoder.trajectory.v1"}}],"reason_code":null}}
}}"#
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
