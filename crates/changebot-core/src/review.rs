use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::domain::{ForgeCapabilities, RepositoryRef};
use crate::effect::{
    Effect, HermesPurpose, HermesRequest, ReviewCommentDraft, ReviewInlineAnchor, ReviewPatchDraft,
    ReviewSummaryDraft,
};
use crate::error::{Error, Result};
use crate::planning::RunBounds;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkflowKind {
    DependencyUpdate,
    CodeReview,
    CiFailureTriage,
    SecurityPatch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRequestRef {
    pub id: String,
    pub title: String,
    pub source_branch: String,
    pub target_branch: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffObservation {
    pub files: Vec<DiffFileObservation>,
    pub total_hunks: u32,
    pub total_added_lines: u32,
    pub total_deleted_lines: u32,
    pub total_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffFileObservation {
    pub path: String,
    pub hunks: u32,
    pub added_lines: u32,
    pub deleted_lines: u32,
    pub bytes: u32,
    #[serde(default)]
    pub inline_anchors: Vec<ReviewInlineAnchor>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewSeverity {
    #[serde(alias = "info")]
    Info,
    #[serde(alias = "suggestion")]
    Suggestion,
    #[serde(alias = "warning")]
    Warning,
    #[serde(alias = "blocking")]
    Blocking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewFindingSource {
    Deterministic,
    HermesAssisted,
    HumanEscalation,
}

const fn default_review_finding_source() -> ReviewFindingSource {
    ReviewFindingSource::HermesAssisted
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineRange {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewFinding {
    #[serde(default = "default_review_finding_source")]
    pub source: ReviewFindingSource,
    pub severity: ReviewSeverity,
    #[serde(default = "default_review_finding_category")]
    pub category: String,
    pub message: String,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub line_range: Option<LineRange>,
    #[serde(default = "default_review_finding_confidence")]
    pub confidence: u8,
    #[serde(default)]
    pub suggested_remediation: Option<String>,
}

fn default_review_finding_category() -> String {
    String::from("reasoning")
}

const fn default_review_finding_confidence() -> u8 {
    100
}

impl ReviewFinding {
    pub fn validate(&self) -> Result<()> {
        if self.confidence > 100 {
            return Err(Error::InvalidPolicy {
                field: "finding.confidence",
                reason: String::from("confidence must be between 0 and 100"),
            });
        }

        if let Some(range) = self.line_range {
            if range.start == 0 {
                return Err(Error::InvalidPolicy {
                    field: "finding.line_range.start",
                    reason: String::from("line ranges are one-based"),
                });
            }
            if range.end < range.start {
                return Err(Error::InvalidPolicy {
                    field: "finding.line_range.end",
                    reason: String::from("end must be greater than or equal to start"),
                });
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewPolicy {
    pub publish_inline_comments: bool,
    pub allow_summary_fallback: bool,
    pub request_hermes_for_complex_diff: bool,
    pub min_comment_confidence: u8,
    pub max_repair_attempts: u32,
}

impl ReviewPolicy {
    pub fn validate_against_capabilities(&self, capabilities: ForgeCapabilities) -> Result<()> {
        if self.min_comment_confidence > 100 {
            return Err(Error::InvalidPolicy {
                field: "min_comment_confidence",
                reason: String::from("confidence threshold must be between 0 and 100"),
            });
        }
        if self.max_repair_attempts == 0 {
            return Err(Error::InvalidBound {
                field: "max_repair_attempts",
            });
        }
        if self.publish_inline_comments && !capabilities.inline_review_comments {
            if !self.allow_summary_fallback {
                return Err(Error::CapabilityMismatch {
                    capability: "inline_review_comments",
                });
            }
            if !capabilities.review_submission {
                return Err(Error::CapabilityMismatch {
                    capability: "review_submission",
                });
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeReviewInput {
    pub repository: RepositoryRef,
    pub change_request: ChangeRequestRef,
    pub diff: DiffObservation,
    pub deterministic_findings: Vec<ReviewFinding>,
    #[serde(default)]
    pub ci_failures: Vec<CheckFailureObservation>,
    pub policy: ReviewPolicy,
    pub bounds: RunBounds,
    pub forge_capabilities: ForgeCapabilities,
    pub observed_at_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeReviewPlan {
    pub repository: RepositoryRef,
    pub change_request: ChangeRequestRef,
    pub workflow: WorkflowKind,
    pub findings: Vec<ReviewFinding>,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HermesReviewResponse {
    #[serde(default)]
    pub findings: Vec<ReviewFinding>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub suggested_patches: Vec<ReviewPatchDraft>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckFailureObservation {
    pub check_name: String,
    pub exit_code: i32,
    pub log_excerpt: String,
    pub log_bytes: u32,
    pub repair_attempts: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiFailureTriageInput {
    pub repository: RepositoryRef,
    pub change_request: ChangeRequestRef,
    pub failures: Vec<CheckFailureObservation>,
    pub policy: ReviewPolicy,
    pub bounds: RunBounds,
    pub observed_at_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiFailureTriagePlan {
    pub repository: RepositoryRef,
    pub change_request: ChangeRequestRef,
    pub workflow: WorkflowKind,
    pub effects: Vec<Effect>,
}

pub fn plan_code_review_run(input: CodeReviewInput) -> Result<CodeReviewPlan> {
    input.bounds.validate()?;
    input
        .policy
        .validate_against_capabilities(input.forge_capabilities)?;
    validate_diff_bounds(&input.diff, input.bounds)?;
    validate_finding_count(
        input.deterministic_findings.len(),
        input.bounds.max_review_comments,
    )?;

    let mut findings = Vec::new();
    let mut effects = Vec::new();
    let mut published_comments = 0u32;

    if input.policy.request_hermes_for_complex_diff && is_complex_diff(&input.diff) {
        effects.push(Effect::AskHermes {
            request: review_request(&input.change_request, &input.diff, input.bounds),
        });
    }

    validate_count(
        "ci_failures",
        input.ci_failures.len(),
        input.bounds.max_review_comments,
    )?;
    for failure in &input.ci_failures {
        validate_check_failure(failure, input.bounds)?;
        if failure.repair_attempts >= input.policy.max_repair_attempts {
            effects.push(Effect::EscalateReview {
                reason: String::from("CI repair attempt limit reached"),
                findings: alloc::vec![ci_failure_finding(failure)],
            });
        } else {
            effects.push(Effect::AskHermes {
                request: ci_failure_request(&input.change_request, failure, input.bounds),
            });
        }
    }

    for finding in input.deterministic_findings {
        finding.validate()?;
        if finding.confidence < input.policy.min_comment_confidence {
            effects.push(Effect::EscalateReview {
                reason: String::from("review finding below confidence threshold"),
                findings: alloc::vec![finding.clone()],
            });
            findings.push(finding);
            continue;
        }

        if input.policy.publish_inline_comments && finding.file_path.is_some() {
            let inline_anchor = matching_inline_anchor(&input.diff, &finding);
            if inline_anchor.is_none() && !input.policy.allow_summary_fallback {
                return Err(Error::InvalidPolicy {
                    field: "review_comment.inline_anchor",
                    reason: String::from(
                        "inline comments require observed diff anchor metadata or summary fallback",
                    ),
                });
            }
            if inline_anchor.is_none() {
                effects.push(Effect::EscalateReview {
                    reason: String::from("requested inline review comment could not be anchored"),
                    findings: alloc::vec![finding.clone()],
                });
                findings.push(finding);
                continue;
            }
            published_comments = published_comments.saturating_add(1);
            if published_comments > input.bounds.max_review_comments {
                return Err(Error::BoundExceeded {
                    field: "review_comments",
                    actual: published_comments,
                    max: input.bounds.max_review_comments,
                });
            }
            effects.push(Effect::PostReviewComment {
                comment: comment_from_finding(&input.change_request, &finding, inline_anchor),
            });
        }
        findings.push(finding);
    }

    if input.policy.allow_summary_fallback && !findings.is_empty() {
        effects.push(Effect::SubmitReview {
            summary: ReviewSummaryDraft {
                change_request_id: input.change_request.id.clone(),
                body: review_summary(&findings),
                finding_count: bounded_u32(findings.len()),
            },
        });
    }

    Ok(CodeReviewPlan {
        repository: input.repository,
        change_request: input.change_request,
        workflow: WorkflowKind::CodeReview,
        findings,
        effects,
    })
}

pub fn validate_hermes_review_response(
    response: &HermesReviewResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_finding_count(response.findings.len(), bounds.max_review_comments)?;
    validate_count(
        "review_suggested_patches",
        response.suggested_patches.len(),
        bounds.max_review_comments,
    )?;

    for finding in &response.findings {
        finding.validate()?;
        if finding.source != ReviewFindingSource::HermesAssisted {
            return Err(Error::InvalidPolicy {
                field: "hermes_response.finding.source",
                reason: String::from(
                    "Hermes review responses must mark findings as Hermes-assisted",
                ),
            });
        }
        if finding.message.is_empty() {
            return Err(Error::InvalidPolicy {
                field: "hermes_response.finding.message",
                reason: String::from("finding message must not be empty"),
            });
        }
    }

    for patch in &response.suggested_patches {
        validate_patch(patch, bounds)?;
    }

    Ok(())
}

pub fn plan_ci_failure_triage_run(input: CiFailureTriageInput) -> Result<CiFailureTriagePlan> {
    input.bounds.validate()?;
    input
        .policy
        .validate_against_capabilities(ForgeCapabilities {
            inline_review_comments: false,
            review_submission: true,
            ..ForgeCapabilities::full_review_forge()
        })?;
    validate_count(
        "ci_failures",
        input.failures.len(),
        input.bounds.max_review_comments,
    )?;

    let mut effects = Vec::new();
    for failure in &input.failures {
        validate_check_failure(failure, input.bounds)?;
        if failure.repair_attempts >= input.policy.max_repair_attempts {
            effects.push(Effect::EscalateReview {
                reason: String::from("CI repair attempt limit reached"),
                findings: alloc::vec![ci_failure_finding(failure)],
            });
            continue;
        }
        effects.push(Effect::AskHermes {
            request: ci_failure_request(&input.change_request, failure, input.bounds),
        });
    }

    Ok(CiFailureTriagePlan {
        repository: input.repository,
        change_request: input.change_request,
        workflow: WorkflowKind::CiFailureTriage,
        effects,
    })
}

fn validate_patch(patch: &ReviewPatchDraft, bounds: RunBounds) -> Result<()> {
    if patch.file_path.is_empty() {
        return Err(Error::InvalidPolicy {
            field: "hermes_response.patch.file_path",
            reason: String::from("patch file path must not be empty"),
        });
    }
    if patch.patch.is_empty() {
        return Err(Error::InvalidPolicy {
            field: "hermes_response.patch.patch",
            reason: String::from("patch body must not be empty"),
        });
    }
    validate_limit(
        "hermes_response.patch_bytes",
        bounded_u32(patch.patch.len()),
        bounds.max_generated_diff_bytes,
    )
}

fn validate_check_failure(failure: &CheckFailureObservation, bounds: RunBounds) -> Result<()> {
    if failure.check_name.is_empty() {
        return Err(Error::InvalidPolicy {
            field: "ci_failure.check_name",
            reason: String::from("check name must not be empty"),
        });
    }
    validate_limit(
        "ci_log_context_bytes",
        failure.log_bytes,
        bounds.max_ci_log_context_bytes,
    )
}

fn ci_failure_request(
    change_request: &ChangeRequestRef,
    failure: &CheckFailureObservation,
    bounds: RunBounds,
) -> HermesRequest {
    HermesRequest {
        purpose: HermesPurpose::ExplainCheckFailure,
        prompt: String::from("Explain this failing check and suggest a bounded repair."),
        context: ci_failure_context(change_request, failure),
        response_schema: String::from(
            "{\"summary\":\"string\",\"likely_cause\":\"string\",\"suggested_patch\":\"string|null\"}",
        ),
        max_context_bytes: bounds.max_ci_log_context_bytes,
        max_attempts: bounds.max_repair_attempts,
    }
}

fn ci_failure_context(
    change_request: &ChangeRequestRef,
    failure: &CheckFailureObservation,
) -> String {
    let mut context = String::from("change_request:");
    context.push(' ');
    context.push_str(&change_request.id);
    context.push_str(" check:");
    context.push(' ');
    context.push_str(&failure.check_name);
    context.push_str(" exit=");
    context.push_str(&failure.exit_code.to_string());
    context.push(' ');
    context.push_str(&failure.log_excerpt);
    context
}

fn ci_failure_finding(failure: &CheckFailureObservation) -> ReviewFinding {
    ReviewFinding {
        source: ReviewFindingSource::HumanEscalation,
        severity: ReviewSeverity::Blocking,
        category: String::from("ci-failure"),
        message: failure.check_name.clone(),
        file_path: None,
        line_range: None,
        confidence: 100,
        suggested_remediation: Some(String::from(
            "Human review required after repair attempts were exhausted.",
        )),
    }
}

fn validate_diff_bounds(diff: &DiffObservation, bounds: RunBounds) -> Result<()> {
    validate_count("review_files", diff.files.len(), bounds.max_review_files)?;
    validate_limit("review_hunks", diff.total_hunks, bounds.max_review_hunks)?;
    validate_limit(
        "review_lines",
        diff.total_added_lines
            .saturating_add(diff.total_deleted_lines),
        bounds.max_review_lines,
    )?;
    validate_limit(
        "review_bytes",
        diff.total_bytes,
        bounds.max_generated_diff_bytes,
    )?;

    for file in &diff.files {
        validate_text("review_file.path", &file.path)?;
        validate_limit("review_file_hunks", file.hunks, bounds.max_review_hunks)?;
        validate_limit(
            "review_file_bytes",
            file.bytes,
            bounds.max_generated_diff_bytes,
        )?;
        validate_count(
            "review_file_inline_anchors",
            file.inline_anchors.len(),
            bounds.max_review_comments,
        )?;
        for anchor in &file.inline_anchors {
            validate_inline_anchor(anchor, &file.path)?;
        }
    }

    Ok(())
}

fn validate_finding_count(actual_len: usize, max: u32) -> Result<()> {
    validate_count("review_findings", actual_len, max)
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

fn validate_limit(field: &'static str, actual: u32, max: u32) -> Result<()> {
    if actual > max {
        return Err(Error::BoundExceeded { field, actual, max });
    }
    Ok(())
}

fn is_complex_diff(diff: &DiffObservation) -> bool {
    diff.total_hunks > 1 || diff.files.len() > 1
}

fn review_request(
    change_request: &ChangeRequestRef,
    diff: &DiffObservation,
    bounds: RunBounds,
) -> HermesRequest {
    HermesRequest {
        purpose: HermesPurpose::ReviewDiff,
        prompt: String::from("Review this change request diff and return the required schema."),
        context: review_context(change_request, diff),
        response_schema: String::from(
            "{\"findings\":[{\"severity\":\"info|suggestion|warning|blocking\",\"file_path\":\"string|null\",\"line_start\":1,\"line_end\":1,\"confidence\":100,\"message\":\"string\"}]}",
        ),
        max_context_bytes: bounds.max_generated_diff_bytes,
        max_attempts: bounds.max_repair_attempts,
    }
}

fn review_context(change_request: &ChangeRequestRef, diff: &DiffObservation) -> String {
    let mut context = String::from("change_request:");
    context.push(' ');
    context.push_str(&change_request.id);
    context.push(' ');
    context.push_str(&change_request.title);
    context.push_str(" files=");
    context.push_str(&diff.files.len().to_string());
    context.push_str(" hunks=");
    context.push_str(&diff.total_hunks.to_string());
    context
}

fn comment_from_finding(
    change_request: &ChangeRequestRef,
    finding: &ReviewFinding,
    inline_anchor: Option<ReviewInlineAnchor>,
) -> ReviewCommentDraft {
    ReviewCommentDraft {
        change_request_id: change_request.id.clone(),
        file_path: finding.file_path.clone().unwrap_or_default(),
        line_range: finding.line_range,
        inline_anchor,
        body: finding.message.clone(),
        severity: finding.severity,
    }
}

fn matching_inline_anchor(
    diff: &DiffObservation,
    finding: &ReviewFinding,
) -> Option<ReviewInlineAnchor> {
    let file_path = finding.file_path.as_ref()?;
    let line_range = finding.line_range?;
    for file in &diff.files {
        if &file.path != file_path {
            continue;
        }
        for anchor in &file.inline_anchors {
            if anchor.line != line_range.end || anchor.file_path != *file_path {
                continue;
            }
            if line_range.start == line_range.end {
                return Some(anchor.clone());
            }
            let start_anchor = matching_range_start_anchor(file, anchor, line_range.start)?;
            let mut ranged_anchor = anchor.clone();
            ranged_anchor.start_line = Some(start_anchor.line);
            ranged_anchor.start_side = Some(start_anchor.side);
            return Some(ranged_anchor);
        }
    }
    None
}

fn matching_range_start_anchor<'a>(
    file: &'a DiffFileObservation,
    end_anchor: &ReviewInlineAnchor,
    start_line: u32,
) -> Option<&'a ReviewInlineAnchor> {
    for anchor in &file.inline_anchors {
        if anchor.commit_id != end_anchor.commit_id {
            continue;
        }
        if anchor.file_path != end_anchor.file_path {
            continue;
        }
        if anchor.side != end_anchor.side {
            continue;
        }
        if anchor.line == start_line {
            return Some(anchor);
        }
    }
    None
}

fn validate_inline_anchor(anchor: &ReviewInlineAnchor, file_path: &str) -> Result<()> {
    validate_text("review_inline_anchor.commit_id", &anchor.commit_id)?;
    validate_text("review_inline_anchor.file_path", &anchor.file_path)?;
    if anchor.file_path != file_path {
        return Err(Error::InvalidPolicy {
            field: "review_inline_anchor.file_path",
            reason: String::from("inline anchor path must match the containing diff file"),
        });
    }
    if anchor.line == 0 {
        return Err(Error::InvalidPolicy {
            field: "review_inline_anchor.line",
            reason: String::from("inline anchor lines are one-based"),
        });
    }
    match (anchor.start_line, anchor.start_side) {
        (Some(start_line), Some(_)) => {
            if start_line == 0 {
                return Err(Error::InvalidPolicy {
                    field: "review_inline_anchor.start_line",
                    reason: String::from("inline range start lines are one-based"),
                });
            }
            if start_line > anchor.line {
                return Err(Error::InvalidPolicy {
                    field: "review_inline_anchor.start_line",
                    reason: String::from("inline range start line must not exceed terminal line"),
                });
            }
        }
        (None, None) => {}
        _ => {
            return Err(Error::InvalidPolicy {
                field: "review_inline_anchor.start_side",
                reason: String::from("inline range start line and side must be provided together"),
            });
        }
    }
    Ok(())
}

fn validate_text(field: &'static str, value: &str) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("must be non-empty without surrounding whitespace"),
        });
    }
    Ok(())
}

fn review_summary(findings: &[ReviewFinding]) -> String {
    let mut summary = String::from("changebot review summary:");
    for finding in findings {
        summary.push(' ');
        summary.push_str(&finding.category);
        summary.push(';');
    }
    summary
}

fn bounded_u32(value: usize) -> u32 {
    if value > u32::MAX as usize {
        return u32::MAX;
    }
    value as u32
}
