extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::extraction::ExtractionCandidate;
use crate::tigerstyle_quality::{TigerstyleGroup, TigerstyleSeverity};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationBounds {
    pub max_candidates: u32,
    pub max_findings: u32,
    pub max_overlaps: u32,
    pub max_overlaps_per_candidate: u32,
    pub max_aggregates: u32,
    pub max_path_bytes: u32,
    pub max_text_bytes: u32,
    pub max_quality_score: u32,
}

impl RadarCorrelationBounds {
    pub const fn conservative_default() -> Self {
        Self {
            max_candidates: 128,
            max_findings: 512,
            max_overlaps: 512,
            max_overlaps_per_candidate: 32,
            max_aggregates: 64,
            max_path_bytes: 256,
            max_text_bytes: 256,
            max_quality_score: 5_000,
        }
    }

    pub fn validate(self) -> Result<()> {
        validate_positive("radar_correlation.max_candidates", self.max_candidates)?;
        validate_positive("radar_correlation.max_findings", self.max_findings)?;
        validate_positive("radar_correlation.max_overlaps", self.max_overlaps)?;
        validate_positive(
            "radar_correlation.max_overlaps_per_candidate",
            self.max_overlaps_per_candidate,
        )?;
        validate_positive("radar_correlation.max_aggregates", self.max_aggregates)?;
        validate_positive("radar_correlation.max_path_bytes", self.max_path_bytes)?;
        validate_positive("radar_correlation.max_text_bytes", self.max_text_bytes)?;
        validate_positive(
            "radar_correlation.max_quality_score",
            self.max_quality_score,
        )?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationPolicy {
    pub severity_error_weight: u32,
    pub severity_warning_weight: u32,
    pub repeated_lint_weight: u32,
    pub repeated_group_weight: u32,
    pub cross_repository_weight: u32,
    pub high_priority_threshold: u32,
}

impl RadarCorrelationPolicy {
    pub const fn conservative_default() -> Self {
        Self {
            severity_error_weight: 900,
            severity_warning_weight: 300,
            repeated_lint_weight: 200,
            repeated_group_weight: 120,
            cross_repository_weight: 250,
            high_priority_threshold: 2_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RadarCorrelationDiagnosticReason {
    NoCandidateRegion,
    NoFindingLocation,
    RepositoryMismatch,
    PathMismatch,
    SpanMismatch,
    TooManyOverlaps,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationFinding {
    pub finding_id: String,
    pub repository_id: String,
    pub file_path: String,
    pub line: u32,
    pub lint: String,
    pub group: TigerstyleGroup,
    pub severity: TigerstyleSeverity,
    pub rank_score: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationOverlap {
    pub candidate_id: String,
    pub finding_id: String,
    pub repository_id: String,
    pub file_path: String,
    pub region_start_line: u32,
    pub region_end_line: u32,
    pub finding_line: u32,
    pub lint: String,
    pub group: TigerstyleGroup,
    pub severity: TigerstyleSeverity,
    pub score: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationScoreComponents {
    pub extraction_score: u32,
    pub quality_score: u32,
    pub repeated_lint_score: u32,
    pub repeated_group_score: u32,
    pub cross_repository_score: u32,
    pub final_score: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelatedCandidate {
    pub candidate: ExtractionCandidate,
    pub overlaps: Vec<RadarCorrelationOverlap>,
    pub score_components: RadarCorrelationScoreComponents,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationDiagnostic {
    pub reason: RadarCorrelationDiagnosticReason,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationSummary {
    pub candidate_count: u32,
    pub finding_count: u32,
    pub overlap_count: u32,
    pub correlated_candidate_count: u32,
    pub high_priority_candidate_count: u32,
    pub unmatched_finding_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationReport {
    pub correlated_candidates: Vec<RadarCorrelatedCandidate>,
    pub overlaps: Vec<RadarCorrelationOverlap>,
    pub diagnostics: Vec<RadarCorrelationDiagnostic>,
    pub counts_by_lint: Vec<RadarCorrelationCount>,
    pub counts_by_group: Vec<RadarCorrelationCount>,
    pub counts_by_severity: Vec<RadarCorrelationCount>,
    pub summary: RadarCorrelationSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationDashboard {
    pub candidate_count: u32,
    pub finding_count: u32,
    pub overlap_count: u32,
    pub correlated_candidate_count: u32,
    pub high_priority_candidate_count: u32,
    pub unmatched_finding_count: u32,
    pub top_candidate_ids: Vec<String>,
    pub diagnostic_counts: Vec<RadarCorrelationDiagnostic>,
    pub external_observation_count: u32,
    pub external_correlation_count: u32,
    pub external_correlated_candidate_count: u32,
    pub external_top_candidate_ids: Vec<String>,
    pub external_counts_by_tool_kind: Vec<RadarCorrelationCount>,
    pub external_counts_by_match_reason: Vec<RadarCorrelationCount>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationCount {
    pub key: String,
    pub count: u32,
}

pub fn build_radar_correlation_report(
    candidates: Vec<ExtractionCandidate>,
    findings: Vec<RadarCorrelationFinding>,
    policy: RadarCorrelationPolicy,
    bounds: RadarCorrelationBounds,
) -> Result<RadarCorrelationReport> {
    bounds.validate()?;
    validate_policy(policy)?;
    validate_count(
        "radar_correlation.candidates",
        candidates.len(),
        bounds.max_candidates,
    )?;
    validate_count(
        "radar_correlation.findings",
        findings.len(),
        bounds.max_findings,
    )?;
    validate_unique_candidate_ids(&candidates)?;
    validate_unique_finding_ids(&findings)?;
    validate_inputs(&candidates, &findings, bounds)?;

    let mut diagnostics = Vec::new();
    let overlaps = compute_overlaps(&candidates, &findings, policy, bounds, &mut diagnostics)?;
    let correlated_candidates =
        build_correlated_candidates(&candidates, &overlaps, policy, bounds)?;
    let unmatched_finding_count = unmatched_findings(&findings, &overlaps);
    let high_priority_candidate_count = correlated_candidates
        .iter()
        .filter(|candidate| {
            candidate.score_components.final_score >= policy.high_priority_threshold
        })
        .count();

    Ok(RadarCorrelationReport {
        counts_by_lint: counts_from(&overlaps, bounds, |overlap| overlap.lint.as_str())?,
        counts_by_group: counts_from(&overlaps, bounds, |overlap| group_key(overlap.group))?,
        counts_by_severity: counts_from(&overlaps, bounds, |overlap| {
            severity_key(overlap.severity)
        })?,
        summary: RadarCorrelationSummary {
            candidate_count: bounded_u32(candidates.len()),
            finding_count: bounded_u32(findings.len()),
            overlap_count: bounded_u32(overlaps.len()),
            correlated_candidate_count: bounded_u32(correlated_candidates.len()),
            high_priority_candidate_count: bounded_u32(high_priority_candidate_count),
            unmatched_finding_count,
        },
        correlated_candidates,
        overlaps,
        diagnostics,
    })
}

pub fn build_radar_correlation_dashboard(
    report: &RadarCorrelationReport,
    max_top_candidate_ids: u32,
) -> RadarCorrelationDashboard {
    let mut top_candidate_ids = Vec::new();
    for candidate in &report.correlated_candidates {
        if top_candidate_ids.len() >= max_top_candidate_ids as usize {
            break;
        }
        top_candidate_ids.push(candidate.candidate.cluster_id.clone());
    }
    RadarCorrelationDashboard {
        candidate_count: report.summary.candidate_count,
        finding_count: report.summary.finding_count,
        overlap_count: report.summary.overlap_count,
        correlated_candidate_count: report.summary.correlated_candidate_count,
        high_priority_candidate_count: report.summary.high_priority_candidate_count,
        unmatched_finding_count: report.summary.unmatched_finding_count,
        top_candidate_ids,
        diagnostic_counts: report.diagnostics.clone(),
        external_observation_count: 0,
        external_correlation_count: 0,
        external_correlated_candidate_count: 0,
        external_top_candidate_ids: Vec::new(),
        external_counts_by_tool_kind: Vec::new(),
        external_counts_by_match_reason: Vec::new(),
    }
}

fn validate_policy(policy: RadarCorrelationPolicy) -> Result<()> {
    if policy.high_priority_threshold == 0 {
        return Err(Error::InvalidBound {
            field: "radar_correlation.policy.high_priority_threshold",
        });
    }
    Ok(())
}

fn validate_inputs(
    candidates: &[ExtractionCandidate],
    findings: &[RadarCorrelationFinding],
    bounds: RadarCorrelationBounds,
) -> Result<()> {
    for candidate in candidates {
        validate_text(
            "radar_correlation.candidate.cluster_id",
            &candidate.cluster_id,
            bounds.max_text_bytes,
        )?;
        if candidate.regions.is_empty() {
            return Err(Error::InvalidPolicy {
                field: "radar_correlation.candidate.regions",
                reason: String::from("candidate must include at least one region"),
            });
        }
    }
    for finding in findings {
        validate_finding(finding, bounds)?;
    }
    Ok(())
}

fn validate_finding(
    finding: &RadarCorrelationFinding,
    bounds: RadarCorrelationBounds,
) -> Result<()> {
    validate_text(
        "radar_correlation.finding.finding_id",
        &finding.finding_id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "radar_correlation.finding.repository_id",
        &finding.repository_id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "radar_correlation.finding.file_path",
        &finding.file_path,
        bounds.max_path_bytes,
    )?;
    validate_text(
        "radar_correlation.finding.lint",
        &finding.lint,
        bounds.max_text_bytes,
    )?;
    validate_location(finding)?;
    validate_supported_enums(finding)
}

fn validate_location(finding: &RadarCorrelationFinding) -> Result<()> {
    if finding.line == 0 {
        return Err(Error::InvalidPolicy {
            field: "radar_correlation.finding.line",
            reason: String::from("line numbers are one-based"),
        });
    }
    Ok(())
}

fn validate_supported_enums(finding: &RadarCorrelationFinding) -> Result<()> {
    if finding.group == TigerstyleGroup::Unknown || finding.severity == TigerstyleSeverity::Unknown
    {
        return Err(Error::InvalidPolicy {
            field: "radar_correlation.finding.enum",
            reason: String::from("unknown group or severity is not supported"),
        });
    }
    Ok(())
}

fn compute_overlaps(
    candidates: &[ExtractionCandidate],
    findings: &[RadarCorrelationFinding],
    policy: RadarCorrelationPolicy,
    bounds: RadarCorrelationBounds,
    diagnostics: &mut Vec<RadarCorrelationDiagnostic>,
) -> Result<Vec<RadarCorrelationOverlap>> {
    let mut overlaps = Vec::new();
    for candidate in candidates {
        let before = overlaps.len();
        collect_candidate_overlaps(candidate, findings, policy, bounds, &mut overlaps)?;
        if overlaps.len() == before {
            push_diagnostic(diagnostics, RadarCorrelationDiagnosticReason::SpanMismatch);
        }
    }
    validate_count(
        "radar_correlation.overlaps",
        overlaps.len(),
        bounds.max_overlaps,
    )?;
    sort_overlaps(&mut overlaps);
    Ok(overlaps)
}

fn collect_candidate_overlaps(
    candidate: &ExtractionCandidate,
    findings: &[RadarCorrelationFinding],
    policy: RadarCorrelationPolicy,
    bounds: RadarCorrelationBounds,
    overlaps: &mut Vec<RadarCorrelationOverlap>,
) -> Result<()> {
    let mut candidate_overlap_count = 0usize;
    for region in &candidate.regions {
        for finding in findings {
            if !overlaps_region(region, finding) {
                continue;
            }
            candidate_overlap_count = candidate_overlap_count.saturating_add(1);
            if candidate_overlap_count > bounds.max_overlaps_per_candidate as usize {
                return Err(Error::BoundExceeded {
                    field: "radar_correlation.overlaps_per_candidate",
                    actual: bounded_u32(candidate_overlap_count),
                    max: bounds.max_overlaps_per_candidate,
                });
            }
            overlaps.push(overlap_for(candidate, region, finding, policy));
        }
    }
    Ok(())
}

fn overlaps_region(
    region: &crate::extraction::ExtractionRegion,
    finding: &RadarCorrelationFinding,
) -> bool {
    region.repository_id == finding.repository_id
        && region.file_path == finding.file_path
        && finding.line >= region.start_line
        && finding.line <= region.end_line
}

fn overlap_for(
    candidate: &ExtractionCandidate,
    region: &crate::extraction::ExtractionRegion,
    finding: &RadarCorrelationFinding,
    policy: RadarCorrelationPolicy,
) -> RadarCorrelationOverlap {
    RadarCorrelationOverlap {
        candidate_id: candidate.cluster_id.clone(),
        finding_id: finding.finding_id.clone(),
        repository_id: finding.repository_id.clone(),
        file_path: finding.file_path.clone(),
        region_start_line: region.start_line,
        region_end_line: region.end_line,
        finding_line: finding.line,
        lint: finding.lint.clone(),
        group: finding.group,
        severity: finding.severity,
        score: quality_score(finding, policy),
    }
}

fn build_correlated_candidates(
    candidates: &[ExtractionCandidate],
    overlaps: &[RadarCorrelationOverlap],
    policy: RadarCorrelationPolicy,
    bounds: RadarCorrelationBounds,
) -> Result<Vec<RadarCorrelatedCandidate>> {
    let mut correlated = Vec::new();
    for candidate in candidates {
        let candidate_overlaps = overlaps_for_candidate(&candidate.cluster_id, overlaps);
        if candidate_overlaps.is_empty() {
            continue;
        }
        let score_components = score_components(candidate, &candidate_overlaps, policy, bounds);
        correlated.push(RadarCorrelatedCandidate {
            candidate: candidate.clone(),
            overlaps: candidate_overlaps,
            score_components,
        });
    }
    sort_correlated_candidates(&mut correlated);
    Ok(correlated)
}

fn overlaps_for_candidate(
    candidate_id: &str,
    overlaps: &[RadarCorrelationOverlap],
) -> Vec<RadarCorrelationOverlap> {
    overlaps
        .iter()
        .filter(|overlap| overlap.candidate_id == candidate_id)
        .cloned()
        .collect()
}

fn score_components(
    candidate: &ExtractionCandidate,
    overlaps: &[RadarCorrelationOverlap],
    policy: RadarCorrelationPolicy,
    bounds: RadarCorrelationBounds,
) -> RadarCorrelationScoreComponents {
    let quality = capped_quality_score(overlaps, bounds);
    let lint = repeated_key_score(overlaps, policy.repeated_lint_weight, |overlap| {
        overlap.lint.as_str()
    });
    let group = repeated_key_score(overlaps, policy.repeated_group_weight, |overlap| {
        group_key(overlap.group)
    });
    let cross_repository = cross_repository_score(overlaps, policy.cross_repository_weight);
    let final_score = candidate
        .rank_score
        .saturating_add(quality)
        .saturating_add(lint)
        .saturating_add(group)
        .saturating_add(cross_repository);
    RadarCorrelationScoreComponents {
        extraction_score: candidate.rank_score,
        quality_score: quality,
        repeated_lint_score: lint,
        repeated_group_score: group,
        cross_repository_score: cross_repository,
        final_score,
    }
}

fn capped_quality_score(
    overlaps: &[RadarCorrelationOverlap],
    bounds: RadarCorrelationBounds,
) -> u32 {
    let score = overlaps
        .iter()
        .fold(0u32, |sum, overlap| sum.saturating_add(overlap.score));
    core::cmp::min(score, bounds.max_quality_score)
}

fn repeated_key_score(
    overlaps: &[RadarCorrelationOverlap],
    weight: u32,
    key_for: fn(&RadarCorrelationOverlap) -> &str,
) -> u32 {
    let mut counts = BTreeMap::<String, u32>::new();
    for overlap in overlaps {
        let key = String::from(key_for(overlap));
        let count = counts.get(&key).copied().unwrap_or(0).saturating_add(1);
        counts.insert(key, count);
    }
    counts
        .values()
        .filter(|count| **count > 1)
        .fold(0u32, |sum, count| {
            sum.saturating_add(count.saturating_sub(1).saturating_mul(weight))
        })
}

fn cross_repository_score(overlaps: &[RadarCorrelationOverlap], weight: u32) -> u32 {
    let mut repositories = BTreeSet::new();
    for overlap in overlaps {
        repositories.insert(overlap.repository_id.clone());
    }
    if repositories.len() > 1 {
        return bounded_u32(repositories.len())
            .saturating_sub(1)
            .saturating_mul(weight);
    }
    0
}

fn quality_score(finding: &RadarCorrelationFinding, policy: RadarCorrelationPolicy) -> u32 {
    match finding.severity {
        TigerstyleSeverity::Error => policy.severity_error_weight,
        TigerstyleSeverity::Warning => policy.severity_warning_weight,
        TigerstyleSeverity::Unknown => 0,
    }
    .saturating_add(finding.rank_score / 10)
}

fn unmatched_findings(
    findings: &[RadarCorrelationFinding],
    overlaps: &[RadarCorrelationOverlap],
) -> u32 {
    let mut matched = BTreeSet::new();
    for overlap in overlaps {
        matched.insert(overlap.finding_id.clone());
    }
    let unmatched = findings
        .iter()
        .filter(|finding| !matched.contains(&finding.finding_id))
        .count();
    bounded_u32(unmatched)
}

fn counts_from(
    overlaps: &[RadarCorrelationOverlap],
    bounds: RadarCorrelationBounds,
    key_for: fn(&RadarCorrelationOverlap) -> &str,
) -> Result<Vec<RadarCorrelationCount>> {
    let mut counts = BTreeMap::<String, u32>::new();
    for overlap in overlaps {
        let key = String::from(key_for(overlap));
        let next = counts.get(&key).copied().unwrap_or(0).saturating_add(1);
        counts.insert(key, next);
    }
    validate_count(
        "radar_correlation.aggregates",
        counts.len(),
        bounds.max_aggregates,
    )?;
    Ok(sorted_counts(counts))
}

fn sorted_counts(counts: BTreeMap<String, u32>) -> Vec<RadarCorrelationCount> {
    let mut entries = Vec::new();
    for (key, count) in counts {
        entries.push(RadarCorrelationCount { key, count });
    }
    entries.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.key.cmp(&right.key))
    });
    entries
}

fn validate_unique_candidate_ids(candidates: &[ExtractionCandidate]) -> Result<()> {
    let mut ids = BTreeSet::new();
    for candidate in candidates {
        if !ids.insert(candidate.cluster_id.clone()) {
            return Err(Error::InvalidPolicy {
                field: "radar_correlation.candidate.cluster_id",
                reason: String::from("candidate ids must be unique"),
            });
        }
    }
    Ok(())
}

fn validate_unique_finding_ids(findings: &[RadarCorrelationFinding]) -> Result<()> {
    let mut ids = BTreeSet::new();
    for finding in findings {
        if !ids.insert(finding.finding_id.clone()) {
            return Err(Error::InvalidPolicy {
                field: "radar_correlation.finding.finding_id",
                reason: String::from("finding ids must be unique"),
            });
        }
    }
    Ok(())
}

fn sort_overlaps(overlaps: &mut [RadarCorrelationOverlap]) {
    overlaps.sort_by(|left, right| {
        left.candidate_id
            .cmp(&right.candidate_id)
            .then_with(|| left.repository_id.cmp(&right.repository_id))
            .then_with(|| left.file_path.cmp(&right.file_path))
            .then_with(|| left.finding_line.cmp(&right.finding_line))
            .then_with(|| left.finding_id.cmp(&right.finding_id))
    });
}

fn sort_correlated_candidates(candidates: &mut [RadarCorrelatedCandidate]) {
    candidates.sort_by(|left, right| {
        right
            .score_components
            .final_score
            .cmp(&left.score_components.final_score)
            .then_with(|| left.candidate.cluster_id.cmp(&right.candidate.cluster_id))
    });
}

fn push_diagnostic(
    diagnostics: &mut Vec<RadarCorrelationDiagnostic>,
    reason: RadarCorrelationDiagnosticReason,
) {
    if let Some(existing) = diagnostics.iter_mut().find(|entry| entry.reason == reason) {
        existing.count = existing.count.saturating_add(1);
        return;
    }
    diagnostics.push(RadarCorrelationDiagnostic { reason, count: 1 });
}

fn group_key(group: TigerstyleGroup) -> &'static str {
    match group {
        TigerstyleGroup::Safety => "safety",
        TigerstyleGroup::Naming => "naming",
        TigerstyleGroup::Structure => "structure",
        TigerstyleGroup::Purity => "purity",
        TigerstyleGroup::Concurrency => "concurrency",
        TigerstyleGroup::Performance => "performance",
        TigerstyleGroup::Unknown => "unknown",
    }
}

fn severity_key(severity: TigerstyleSeverity) -> &'static str {
    match severity {
        TigerstyleSeverity::Warning => "warning",
        TigerstyleSeverity::Error => "error",
        TigerstyleSeverity::Unknown => "unknown",
    }
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value == 0 {
        return Err(Error::InvalidBound { field });
    }
    Ok(())
}

fn validate_count(field: &'static str, actual_len: usize, max: u32) -> Result<()> {
    if actual_len > max as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_u32(actual_len),
            max,
        });
    }
    Ok(())
}

fn validate_text(field: &'static str, value: &str, max_bytes: u32) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("must be non-empty without surrounding whitespace"),
        });
    }
    if value.starts_with('/') || value.contains("../") || value == ".." {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("must be bounded relative text"),
        });
    }
    if value.len() > max_bytes as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_u32(value.len()),
            max: max_bytes,
        });
    }
    Ok(())
}

fn bounded_u32(value: usize) -> u32 {
    if value > u32::MAX as usize {
        return u32::MAX;
    }
    value as u32
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec;

    use super::*;
    use crate::extraction::{ExtractionClassification, ExtractionRegion};

    #[test]
    fn correlated_findings_raise_extraction_priority() {
        let report = build_radar_correlation_report(
            vec![
                candidate_with_path("low", 300, "src/other.rs"),
                candidate("high", 100),
            ],
            vec![
                finding("f1", "repo-a", "src/lib.rs", 12, "no_unwrap"),
                finding("f2", "repo-b", "src/lib.rs", 14, "no_unwrap"),
                warning("f3", "repo-b", "src/lib.rs", 15, "function_length"),
            ],
            RadarCorrelationPolicy::conservative_default(),
            RadarCorrelationBounds::conservative_default(),
        );
        assert!(report.is_ok());
        let Ok(report) = report else {
            return;
        };

        assert_eq!(report.summary.overlap_count, 3);
        assert_eq!(report.summary.correlated_candidate_count, 1);
        assert_eq!(report.summary.unmatched_finding_count, 0);
        let first = report.correlated_candidates.first();
        assert!(first.is_some());
        if let Some(first) = first {
            assert_eq!(first.candidate.cluster_id, "high");
            assert!(first.score_components.quality_score > 0);
            assert!(first.score_components.repeated_lint_score > 0);
            assert!(first.score_components.cross_repository_score > 0);
        }
        assert!(
            report
                .counts_by_lint
                .iter()
                .any(|entry| entry.key == "no_unwrap" && entry.count == 2)
        );
    }

    #[test]
    fn empty_overlap_remains_actionable() {
        let report = build_radar_correlation_report(
            vec![candidate("candidate", 200)],
            vec![finding("f1", "repo-a", "src/other.rs", 12, "no_unwrap")],
            RadarCorrelationPolicy::conservative_default(),
            RadarCorrelationBounds::conservative_default(),
        );
        assert!(report.is_ok());
        let Ok(report) = report else {
            return;
        };

        assert_eq!(report.summary.overlap_count, 0);
        assert_eq!(report.summary.correlated_candidate_count, 0);
        assert_eq!(report.summary.unmatched_finding_count, 1);
        assert!(report.diagnostics.iter().any(|entry| {
            entry.reason == RadarCorrelationDiagnosticReason::SpanMismatch && entry.count == 1
        }));
    }

    #[test]
    fn duplicate_candidate_ids_fail_closed() {
        let result = build_radar_correlation_report(
            vec![candidate("same", 100), candidate("same", 200)],
            vec![finding("f1", "repo-a", "src/lib.rs", 12, "no_unwrap")],
            RadarCorrelationPolicy::conservative_default(),
            RadarCorrelationBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "radar_correlation.candidate.cluster_id",
                ..
            })
        ));
    }

    #[test]
    fn oversized_finding_path_fails_closed() {
        let bounds = RadarCorrelationBounds {
            max_path_bytes: 8,
            ..RadarCorrelationBounds::conservative_default()
        };
        let result = build_radar_correlation_report(
            vec![candidate("candidate", 100)],
            vec![finding("f1", "repo-a", "src/too-long.rs", 12, "no_unwrap")],
            RadarCorrelationPolicy::conservative_default(),
            bounds,
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "radar_correlation.finding.file_path",
                ..
            })
        ));
    }

    #[test]
    fn overlap_bound_is_enforced() {
        let bounds = RadarCorrelationBounds {
            max_overlaps_per_candidate: 1,
            ..RadarCorrelationBounds::conservative_default()
        };
        let result = build_radar_correlation_report(
            vec![candidate("candidate", 100)],
            vec![
                finding("f1", "repo-a", "src/lib.rs", 12, "no_unwrap"),
                finding("f2", "repo-a", "src/lib.rs", 13, "no_panic"),
            ],
            RadarCorrelationPolicy::conservative_default(),
            bounds,
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "radar_correlation.overlaps_per_candidate",
                actual: 2,
                max: 1,
            })
        ));
    }

    #[test]
    fn dashboard_lists_bounded_top_candidate_ids() {
        let report = build_radar_correlation_report(
            vec![candidate("candidate", 100)],
            vec![finding("f1", "repo-a", "src/lib.rs", 12, "no_unwrap")],
            RadarCorrelationPolicy::conservative_default(),
            RadarCorrelationBounds::conservative_default(),
        );
        assert!(report.is_ok());
        let Ok(report) = report else {
            return;
        };

        let dashboard = build_radar_correlation_dashboard(&report, 1);
        assert_eq!(dashboard.top_candidate_ids.len(), 1);
        let first = dashboard.top_candidate_ids.first();
        assert!(first.is_some());
        if let Some(first) = first {
            assert_eq!(first, "candidate");
        }
    }

    fn candidate(cluster_id: &str, rank_score: u32) -> ExtractionCandidate {
        ExtractionCandidate {
            cluster_id: String::from(cluster_id),
            regions: vec![region("repo-a"), region("repo-b")],
            duplicated_lines: 20,
            duplicated_tokens: 200,
            similarity_ppm: 950_000,
            classification: ExtractionClassification::SharedLibraryCandidate,
            exclusion_reason: None,
            rank_score,
        }
    }

    fn candidate_with_path(
        cluster_id: &str,
        rank_score: u32,
        file_path: &str,
    ) -> ExtractionCandidate {
        ExtractionCandidate {
            cluster_id: String::from(cluster_id),
            regions: vec![
                region_with_path("repo-a", file_path),
                region_with_path("repo-b", file_path),
            ],
            duplicated_lines: 20,
            duplicated_tokens: 200,
            similarity_ppm: 950_000,
            classification: ExtractionClassification::SharedLibraryCandidate,
            exclusion_reason: None,
            rank_score,
        }
    }

    fn region(repository_id: &str) -> ExtractionRegion {
        region_with_path(repository_id, "src/lib.rs")
    }

    fn region_with_path(repository_id: &str, file_path: &str) -> ExtractionRegion {
        ExtractionRegion {
            repository_id: String::from(repository_id),
            file_path: String::from(file_path),
            language: String::from("rust"),
            start_line: 10,
            end_line: 20,
            line_count: 11,
            token_count: 100,
            selected_text_digest: String::from("sha256:abc123"),
        }
    }

    fn finding(
        finding_id: &str,
        repository_id: &str,
        file_path: &str,
        line: u32,
        lint: &str,
    ) -> RadarCorrelationFinding {
        RadarCorrelationFinding {
            finding_id: String::from(finding_id),
            repository_id: String::from(repository_id),
            file_path: String::from(file_path),
            line,
            lint: String::from(lint),
            group: TigerstyleGroup::Safety,
            severity: TigerstyleSeverity::Error,
            rank_score: 1_300,
        }
    }

    fn warning(
        finding_id: &str,
        repository_id: &str,
        file_path: &str,
        line: u32,
        lint: &str,
    ) -> RadarCorrelationFinding {
        RadarCorrelationFinding {
            group: TigerstyleGroup::Structure,
            severity: TigerstyleSeverity::Warning,
            rank_score: 700,
            ..finding(finding_id, repository_id, file_path, line, lint)
        }
    }
}
