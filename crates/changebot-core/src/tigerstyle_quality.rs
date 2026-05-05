extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleRadarBounds {
    pub max_findings: u32,
    pub max_aggregates: u32,
    pub max_path_bytes: u32,
    pub max_text_bytes: u32,
    pub max_command_args: u32,
    pub max_stdout_bytes: u32,
    pub max_stderr_bytes: u32,
}

impl TigerstyleRadarBounds {
    pub const fn conservative_default() -> Self {
        Self {
            max_findings: 256,
            max_aggregates: 64,
            max_path_bytes: 256,
            max_text_bytes: 256,
            max_command_args: 32,
            max_stdout_bytes: 65_536,
            max_stderr_bytes: 16_384,
        }
    }

    pub fn validate(self) -> Result<()> {
        validate_positive("tigerstyle.max_findings", self.max_findings)?;
        validate_positive("tigerstyle.max_aggregates", self.max_aggregates)?;
        validate_positive("tigerstyle.max_path_bytes", self.max_path_bytes)?;
        validate_positive("tigerstyle.max_text_bytes", self.max_text_bytes)?;
        validate_positive("tigerstyle.max_command_args", self.max_command_args)?;
        validate_positive("tigerstyle.max_stdout_bytes", self.max_stdout_bytes)?;
        validate_positive("tigerstyle.max_stderr_bytes", self.max_stderr_bytes)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TigerstyleSeverity {
    Warning,
    Error,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TigerstyleGroup {
    Safety,
    Naming,
    Structure,
    Purity,
    Concurrency,
    Performance,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TigerstyleFixability {
    NotFixable,
    MachineApplicable,
    MaybeIncorrect,
    HasPlaceholders,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TigerstyleRunStatus {
    Clean,
    Findings,
    ToolFailed,
    BackendUnavailable,
    OutputTruncated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TigerstyleRolloutProfile {
    Smoke,
    BoundaryFirst,
    InventoryOnly,
    HardGate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TigerstyleAlertStatus {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleThresholdPolicy {
    pub profile: TigerstyleRolloutProfile,
    pub max_error_findings: u32,
    pub max_warning_findings: u32,
    pub fail_on_tool_failure: bool,
}

impl TigerstyleThresholdPolicy {
    pub const fn smoke() -> Self {
        Self {
            profile: TigerstyleRolloutProfile::Smoke,
            max_error_findings: 0,
            max_warning_findings: 32,
            fail_on_tool_failure: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleRunnerMetadata {
    pub status: TigerstyleRunStatus,
    pub command_args: Vec<String>,
    pub tool_version: Option<String>,
    pub stdout_bytes: u32,
    pub stderr_bytes: u32,
    pub parsed_findings: u32,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleFinding {
    pub finding_id: String,
    pub lint: String,
    pub group: TigerstyleGroup,
    pub severity: TigerstyleSeverity,
    pub file_path: String,
    pub line: u32,
    pub column: u32,
    pub message: String,
    pub suggestion: Option<String>,
    pub fixability: TigerstyleFixability,
    pub principle: String,
    pub crate_name: String,
    pub rank_score: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleCount {
    pub key: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleSeverityCounts {
    pub warnings: u32,
    pub errors: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleFixabilityCounts {
    pub not_fixable: u32,
    pub machine_applicable: u32,
    pub maybe_incorrect: u32,
    pub has_placeholders: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleQualitySummary {
    pub finding_count: u32,
    pub file_count: u32,
    pub crate_count: u32,
    pub severity_counts: TigerstyleSeverityCounts,
    pub fixability_counts: TigerstyleFixabilityCounts,
    pub alert_status: TigerstyleAlertStatus,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleQualityReport {
    pub runner: TigerstyleRunnerMetadata,
    pub policy: TigerstyleThresholdPolicy,
    pub findings: Vec<TigerstyleFinding>,
    pub summary: TigerstyleQualitySummary,
    pub counts_by_lint: Vec<TigerstyleCount>,
    pub counts_by_group: Vec<TigerstyleCount>,
    pub counts_by_severity: Vec<TigerstyleCount>,
    pub counts_by_crate: Vec<TigerstyleCount>,
    pub counts_by_file: Vec<TigerstyleCount>,
    pub counts_by_fixability: Vec<TigerstyleCount>,
}

pub fn build_tigerstyle_quality_report(
    mut findings: Vec<TigerstyleFinding>,
    runner: TigerstyleRunnerMetadata,
    policy: TigerstyleThresholdPolicy,
    bounds: TigerstyleRadarBounds,
) -> Result<TigerstyleQualityReport> {
    bounds.validate()?;
    validate_runner(&runner, bounds)?;
    validate_policy(&policy)?;
    validate_count("tigerstyle.findings", findings.len(), bounds.max_findings)?;
    validate_unique_finding_ids(&findings)?;

    let mut files = BTreeSet::new();
    let mut crates = BTreeSet::new();
    for finding in &mut findings {
        validate_finding(finding, bounds)?;
        finding.rank_score = rank_score(finding);
        files.insert(finding.file_path.clone());
        crates.insert(finding.crate_name.clone());
    }
    sort_findings(&mut findings);

    let severity_counts = severity_counts(&findings);
    let fixability_counts = fixability_counts(&findings);
    let truncated = runner.truncated || findings.len() > bounds.max_findings as usize;
    let alert_status = alert_status(&runner, &policy, &severity_counts, truncated);

    Ok(TigerstyleQualityReport {
        counts_by_lint: counts_by_lint(&findings, bounds)?,
        counts_by_group: counts_by_group(&findings, bounds)?,
        counts_by_severity: counts_by_severity(&findings, bounds)?,
        counts_by_crate: counts_by_crate(&findings, bounds)?,
        counts_by_file: counts_by_file(&findings, bounds)?,
        counts_by_fixability: counts_by_fixability(&findings, bounds)?,
        summary: TigerstyleQualitySummary {
            finding_count: bounded_u32(findings.len()),
            file_count: bounded_u32(files.len()),
            crate_count: bounded_u32(crates.len()),
            severity_counts,
            fixability_counts,
            alert_status,
            truncated,
        },
        runner,
        policy,
        findings,
    })
}

fn validate_runner(runner: &TigerstyleRunnerMetadata, bounds: TigerstyleRadarBounds) -> Result<()> {
    validate_count(
        "tigerstyle.runner.command_args",
        runner.command_args.len(),
        bounds.max_command_args,
    )?;
    for arg in &runner.command_args {
        validate_text("tigerstyle.runner.command_arg", arg, bounds.max_text_bytes)?;
    }
    if let Some(tool_version) = &runner.tool_version {
        validate_text(
            "tigerstyle.runner.tool_version",
            tool_version,
            bounds.max_text_bytes,
        )?;
    }
    if runner.stdout_bytes > bounds.max_stdout_bytes {
        return Err(Error::BoundExceeded {
            field: "tigerstyle.runner.stdout_bytes",
            actual: runner.stdout_bytes,
            max: bounds.max_stdout_bytes,
        });
    }
    if runner.stderr_bytes > bounds.max_stderr_bytes {
        return Err(Error::BoundExceeded {
            field: "tigerstyle.runner.stderr_bytes",
            actual: runner.stderr_bytes,
            max: bounds.max_stderr_bytes,
        });
    }
    Ok(())
}

fn validate_policy(policy: &TigerstyleThresholdPolicy) -> Result<()> {
    if policy.max_error_findings > policy.max_warning_findings {
        return Err(Error::InvalidPolicy {
            field: "tigerstyle.policy.thresholds",
            reason: String::from("error threshold must not exceed warning threshold"),
        });
    }
    Ok(())
}

fn validate_finding(finding: &TigerstyleFinding, bounds: TigerstyleRadarBounds) -> Result<()> {
    validate_supported_enums(finding)?;
    validate_text(
        "tigerstyle.finding.finding_id",
        &finding.finding_id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "tigerstyle.finding.lint",
        &finding.lint,
        bounds.max_text_bytes,
    )?;
    validate_path("tigerstyle.finding.file_path", &finding.file_path, bounds)?;
    validate_text(
        "tigerstyle.finding.message",
        &finding.message,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "tigerstyle.finding.principle",
        &finding.principle,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "tigerstyle.finding.crate_name",
        &finding.crate_name,
        bounds.max_text_bytes,
    )?;
    if let Some(suggestion) = &finding.suggestion {
        validate_text(
            "tigerstyle.finding.suggestion",
            suggestion,
            bounds.max_text_bytes,
        )?;
    }
    validate_location(finding)?;
    Ok(())
}

fn validate_supported_enums(finding: &TigerstyleFinding) -> Result<()> {
    if finding.severity == TigerstyleSeverity::Unknown {
        return Err(Error::InvalidPolicy {
            field: "tigerstyle.finding.severity",
            reason: String::from("unknown severity is not supported"),
        });
    }
    if finding.group == TigerstyleGroup::Unknown {
        return Err(Error::InvalidPolicy {
            field: "tigerstyle.finding.group",
            reason: String::from("unknown group is not supported"),
        });
    }
    if finding.fixability == TigerstyleFixability::Unknown {
        return Err(Error::InvalidPolicy {
            field: "tigerstyle.finding.fixability",
            reason: String::from("unknown fixability is not supported"),
        });
    }
    Ok(())
}

fn validate_location(finding: &TigerstyleFinding) -> Result<()> {
    if finding.line == 0 {
        return Err(Error::InvalidPolicy {
            field: "tigerstyle.finding.line",
            reason: String::from("line numbers are one-based"),
        });
    }
    if finding.column == 0 {
        return Err(Error::InvalidPolicy {
            field: "tigerstyle.finding.column",
            reason: String::from("columns are one-based"),
        });
    }
    Ok(())
}

fn validate_path(field: &'static str, path: &str, bounds: TigerstyleRadarBounds) -> Result<()> {
    validate_text(field, path, bounds.max_path_bytes)?;
    if path.starts_with('/') || path.contains("../") || path == ".." || path.contains("\\..\\") {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("path must be workspace-relative"),
        });
    }
    Ok(())
}

fn validate_unique_finding_ids(findings: &[TigerstyleFinding]) -> Result<()> {
    let mut ids = BTreeSet::new();
    for finding in findings {
        if !ids.insert(finding.finding_id.clone()) {
            return Err(Error::InvalidPolicy {
                field: "tigerstyle.finding.finding_id",
                reason: String::from("finding ids must be unique"),
            });
        }
    }
    Ok(())
}

fn alert_status(
    runner: &TigerstyleRunnerMetadata,
    policy: &TigerstyleThresholdPolicy,
    severity_counts: &TigerstyleSeverityCounts,
    truncated: bool,
) -> TigerstyleAlertStatus {
    if policy.fail_on_tool_failure && is_tool_failure(runner.status) {
        return TigerstyleAlertStatus::Fail;
    }
    if severity_counts.errors > policy.max_error_findings {
        return TigerstyleAlertStatus::Fail;
    }
    if severity_counts.warnings > policy.max_warning_findings {
        return TigerstyleAlertStatus::Warn;
    }
    if truncated {
        return TigerstyleAlertStatus::Warn;
    }
    TigerstyleAlertStatus::Pass
}

fn is_tool_failure(status: TigerstyleRunStatus) -> bool {
    matches!(
        status,
        TigerstyleRunStatus::ToolFailed
            | TigerstyleRunStatus::BackendUnavailable
            | TigerstyleRunStatus::OutputTruncated
    )
}

fn rank_score(finding: &TigerstyleFinding) -> u32 {
    severity_score(finding.severity)
        .saturating_add(group_score(finding.group))
        .saturating_add(fixability_score(finding.fixability))
}

fn severity_score(severity: TigerstyleSeverity) -> u32 {
    match severity {
        TigerstyleSeverity::Error => 1_000,
        TigerstyleSeverity::Warning => 500,
        TigerstyleSeverity::Unknown => 0,
    }
}

fn group_score(group: TigerstyleGroup) -> u32 {
    match group {
        TigerstyleGroup::Safety | TigerstyleGroup::Purity | TigerstyleGroup::Concurrency => 300,
        TigerstyleGroup::Structure | TigerstyleGroup::Performance => 200,
        TigerstyleGroup::Naming => 100,
        TigerstyleGroup::Unknown => 0,
    }
}

fn fixability_score(fixability: TigerstyleFixability) -> u32 {
    match fixability {
        TigerstyleFixability::MachineApplicable => 50,
        TigerstyleFixability::MaybeIncorrect | TigerstyleFixability::HasPlaceholders => 25,
        TigerstyleFixability::NotFixable | TigerstyleFixability::Unknown => 0,
    }
}

fn sort_findings(findings: &mut [TigerstyleFinding]) {
    findings.sort_by(|left, right| {
        right
            .rank_score
            .cmp(&left.rank_score)
            .then_with(|| left.file_path.cmp(&right.file_path))
            .then_with(|| left.line.cmp(&right.line))
            .then_with(|| left.finding_id.cmp(&right.finding_id))
    });
}

fn severity_counts(findings: &[TigerstyleFinding]) -> TigerstyleSeverityCounts {
    let mut counts = TigerstyleSeverityCounts {
        warnings: 0,
        errors: 0,
    };
    for finding in findings {
        match finding.severity {
            TigerstyleSeverity::Warning => counts.warnings = counts.warnings.saturating_add(1),
            TigerstyleSeverity::Error => counts.errors = counts.errors.saturating_add(1),
            TigerstyleSeverity::Unknown => {}
        }
    }
    counts
}

fn fixability_counts(findings: &[TigerstyleFinding]) -> TigerstyleFixabilityCounts {
    let mut counts = TigerstyleFixabilityCounts {
        not_fixable: 0,
        machine_applicable: 0,
        maybe_incorrect: 0,
        has_placeholders: 0,
    };
    for finding in findings {
        match finding.fixability {
            TigerstyleFixability::NotFixable => {
                counts.not_fixable = counts.not_fixable.saturating_add(1)
            }
            TigerstyleFixability::MachineApplicable => {
                counts.machine_applicable = counts.machine_applicable.saturating_add(1);
            }
            TigerstyleFixability::MaybeIncorrect => {
                counts.maybe_incorrect = counts.maybe_incorrect.saturating_add(1);
            }
            TigerstyleFixability::HasPlaceholders => {
                counts.has_placeholders = counts.has_placeholders.saturating_add(1);
            }
            TigerstyleFixability::Unknown => {}
        }
    }
    counts
}

fn counts_by_lint(
    findings: &[TigerstyleFinding],
    bounds: TigerstyleRadarBounds,
) -> Result<Vec<TigerstyleCount>> {
    counts_from(findings, bounds, |finding| finding.lint.as_str())
}

fn counts_by_group(
    findings: &[TigerstyleFinding],
    bounds: TigerstyleRadarBounds,
) -> Result<Vec<TigerstyleCount>> {
    counts_from(findings, bounds, |finding| group_key(finding.group))
}

fn counts_by_severity(
    findings: &[TigerstyleFinding],
    bounds: TigerstyleRadarBounds,
) -> Result<Vec<TigerstyleCount>> {
    counts_from(findings, bounds, |finding| severity_key(finding.severity))
}

fn counts_by_crate(
    findings: &[TigerstyleFinding],
    bounds: TigerstyleRadarBounds,
) -> Result<Vec<TigerstyleCount>> {
    counts_from(findings, bounds, |finding| finding.crate_name.as_str())
}

fn counts_by_file(
    findings: &[TigerstyleFinding],
    bounds: TigerstyleRadarBounds,
) -> Result<Vec<TigerstyleCount>> {
    counts_from(findings, bounds, |finding| finding.file_path.as_str())
}

fn counts_by_fixability(
    findings: &[TigerstyleFinding],
    bounds: TigerstyleRadarBounds,
) -> Result<Vec<TigerstyleCount>> {
    counts_from(findings, bounds, |finding| {
        fixability_key(finding.fixability)
    })
}

fn counts_from(
    findings: &[TigerstyleFinding],
    bounds: TigerstyleRadarBounds,
    key_for: fn(&TigerstyleFinding) -> &str,
) -> Result<Vec<TigerstyleCount>> {
    let mut counts = BTreeMap::<String, u32>::new();
    for finding in findings {
        let key = String::from(key_for(finding));
        let next = counts.get(&key).copied().unwrap_or(0).saturating_add(1);
        counts.insert(key, next);
    }
    validate_count("tigerstyle.aggregates", counts.len(), bounds.max_aggregates)?;
    let mut entries = Vec::new();
    for (key, count) in counts {
        entries.push(TigerstyleCount { key, count });
    }
    entries.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.key.cmp(&right.key))
    });
    Ok(entries)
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

fn fixability_key(fixability: TigerstyleFixability) -> &'static str {
    match fixability {
        TigerstyleFixability::NotFixable => "not-fixable",
        TigerstyleFixability::MachineApplicable => "machine-applicable",
        TigerstyleFixability::MaybeIncorrect => "maybe-incorrect",
        TigerstyleFixability::HasPlaceholders => "has-placeholders",
        TigerstyleFixability::Unknown => "unknown",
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

    #[test]
    fn aggregates_findings_by_policy_dimensions() {
        let report = build_tigerstyle_quality_report(
            vec![
                finding("f1", "no_unwrap", TigerstyleSeverity::Error, "src/lib.rs"),
                finding(
                    "f2",
                    "function_length",
                    TigerstyleSeverity::Warning,
                    "src/lib.rs",
                ),
                finding(
                    "f3",
                    "function_length",
                    TigerstyleSeverity::Warning,
                    "src/engine.rs",
                ),
            ],
            runner(TigerstyleRunStatus::Findings, 3),
            TigerstyleThresholdPolicy::smoke(),
            TigerstyleRadarBounds::conservative_default(),
        );
        assert!(report.is_ok());
        let Ok(report) = report else {
            return;
        };

        assert_eq!(report.summary.finding_count, 3);
        assert_eq!(report.summary.file_count, 2);
        assert_eq!(report.summary.crate_count, 1);
        assert_eq!(report.summary.severity_counts.errors, 1);
        assert_eq!(report.summary.severity_counts.warnings, 2);
        assert_eq!(report.summary.alert_status, TigerstyleAlertStatus::Fail);
        assert!(!report.findings.is_empty());
        if let Some(first) = report.findings.first() {
            assert_eq!(first.finding_id, "f1");
            assert!(first.rank_score > 0);
        }
        assert!(
            report
                .counts_by_lint
                .iter()
                .any(|entry| entry.key == "function_length" && entry.count == 2)
        );
        assert!(
            report
                .counts_by_file
                .iter()
                .any(|entry| entry.key == "src/lib.rs" && entry.count == 2)
        );
        assert_eq!(report.summary.fixability_counts.not_fixable, 3);
    }

    #[test]
    fn warning_threshold_produces_warn_without_implicit_failure() {
        let policy = TigerstyleThresholdPolicy {
            profile: TigerstyleRolloutProfile::InventoryOnly,
            max_error_findings: 0,
            max_warning_findings: 0,
            fail_on_tool_failure: false,
        };
        let report = build_tigerstyle_quality_report(
            vec![finding(
                "f1",
                "function_length",
                TigerstyleSeverity::Warning,
                "src/lib.rs",
            )],
            runner(TigerstyleRunStatus::Findings, 1),
            policy,
            TigerstyleRadarBounds::conservative_default(),
        );
        assert!(report.is_ok());
        let Ok(report) = report else {
            return;
        };

        assert_eq!(report.summary.alert_status, TigerstyleAlertStatus::Warn);
        assert_eq!(report.summary.severity_counts.errors, 0);
    }

    #[test]
    fn unknown_severity_fails_closed() {
        let invalid = TigerstyleFinding {
            severity: TigerstyleSeverity::Unknown,
            ..finding("f1", "no_unwrap", TigerstyleSeverity::Error, "src/lib.rs")
        };
        let result = build_tigerstyle_quality_report(
            vec![invalid],
            runner(TigerstyleRunStatus::Findings, 1),
            TigerstyleThresholdPolicy::smoke(),
            TigerstyleRadarBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "tigerstyle.finding.severity",
                ..
            })
        ));
    }

    #[test]
    fn absolute_paths_fail_closed() {
        let invalid = TigerstyleFinding {
            file_path: String::from("/tmp/repo/src/lib.rs"),
            ..finding("f1", "no_unwrap", TigerstyleSeverity::Error, "src/lib.rs")
        };
        let result = build_tigerstyle_quality_report(
            vec![invalid],
            runner(TigerstyleRunStatus::Findings, 1),
            TigerstyleThresholdPolicy::smoke(),
            TigerstyleRadarBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "tigerstyle.finding.file_path",
                ..
            })
        ));
    }

    #[test]
    fn finding_count_bound_is_enforced() {
        let bounds = TigerstyleRadarBounds {
            max_findings: 1,
            ..TigerstyleRadarBounds::conservative_default()
        };
        let result = build_tigerstyle_quality_report(
            vec![
                finding("f1", "no_unwrap", TigerstyleSeverity::Error, "src/lib.rs"),
                finding("f2", "no_panic", TigerstyleSeverity::Error, "src/main.rs"),
            ],
            runner(TigerstyleRunStatus::Findings, 2),
            TigerstyleThresholdPolicy::smoke(),
            bounds,
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "tigerstyle.findings",
                actual: 2,
                max: 1,
            })
        ));
    }

    #[test]
    fn aggregate_count_bound_is_enforced() {
        let bounds = TigerstyleRadarBounds {
            max_aggregates: 1,
            ..TigerstyleRadarBounds::conservative_default()
        };
        let result = build_tigerstyle_quality_report(
            vec![
                finding("f1", "no_unwrap", TigerstyleSeverity::Error, "src/lib.rs"),
                finding("f2", "no_panic", TigerstyleSeverity::Error, "src/main.rs"),
            ],
            runner(TigerstyleRunStatus::Findings, 2),
            TigerstyleThresholdPolicy::smoke(),
            bounds,
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "tigerstyle.aggregates",
                actual: 2,
                max: 1,
            })
        ));
    }

    #[test]
    fn oversized_finding_text_fails_closed() {
        let bounds = TigerstyleRadarBounds {
            max_text_bytes: 16,
            ..TigerstyleRadarBounds::conservative_default()
        };
        let result = build_tigerstyle_quality_report(
            vec![TigerstyleFinding {
                message: String::from("this message is too long"),
                ..finding("f1", "n", TigerstyleSeverity::Error, "src/lib.rs")
            }],
            TigerstyleRunnerMetadata {
                tool_version: None,
                ..runner(TigerstyleRunStatus::Findings, 1)
            },
            TigerstyleThresholdPolicy::smoke(),
            bounds,
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "tigerstyle.finding.message",
                ..
            })
        ));
    }

    #[test]
    fn truncation_marker_warns_without_raw_output() {
        let report = build_tigerstyle_quality_report(
            Vec::new(),
            TigerstyleRunnerMetadata {
                status: TigerstyleRunStatus::OutputTruncated,
                truncated: true,
                ..runner(TigerstyleRunStatus::Findings, 0)
            },
            TigerstyleThresholdPolicy::smoke(),
            TigerstyleRadarBounds::conservative_default(),
        );
        assert!(report.is_ok());
        let Ok(report) = report else {
            return;
        };

        assert!(report.summary.truncated);
        assert_eq!(report.summary.alert_status, TigerstyleAlertStatus::Warn);
        assert_eq!(report.runner.stdout_bytes, 128);
        assert!(report.findings.is_empty());
    }

    #[test]
    fn runner_bounds_are_enforced() {
        let bounds = TigerstyleRadarBounds {
            max_stdout_bytes: 10,
            ..TigerstyleRadarBounds::conservative_default()
        };
        let result = build_tigerstyle_quality_report(
            vec![finding(
                "f1",
                "no_unwrap",
                TigerstyleSeverity::Error,
                "src/lib.rs",
            )],
            TigerstyleRunnerMetadata {
                stdout_bytes: 11,
                ..runner(TigerstyleRunStatus::Findings, 1)
            },
            TigerstyleThresholdPolicy::smoke(),
            bounds,
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "tigerstyle.runner.stdout_bytes",
                actual: 11,
                max: 10,
            })
        ));
    }

    fn finding(
        finding_id: &str,
        lint: &str,
        severity: TigerstyleSeverity,
        file_path: &str,
    ) -> TigerstyleFinding {
        TigerstyleFinding {
            finding_id: String::from(finding_id),
            lint: String::from(lint),
            group: TigerstyleGroup::Safety,
            severity,
            file_path: String::from(file_path),
            line: 10,
            column: 5,
            message: String::from("Tiger Style finding"),
            suggestion: None,
            fixability: TigerstyleFixability::NotFixable,
            principle: String::from("Safety"),
            crate_name: String::from("changebot-core"),
            rank_score: 0,
        }
    }

    fn runner(status: TigerstyleRunStatus, parsed_findings: u32) -> TigerstyleRunnerMetadata {
        TigerstyleRunnerMetadata {
            status,
            command_args: vec![
                String::from("cargo"),
                String::from("tigerstyle"),
                String::from("check"),
            ],
            tool_version: Some(String::from("cargo-tigerstyle 0.1.0")),
            stdout_bytes: 128,
            stderr_bytes: 64,
            parsed_findings,
            truncated: false,
        }
    }
}
