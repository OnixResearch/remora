use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::domain::RiskLevel;
use crate::effect::{ChangeRequestDraft, HermesPurpose, ReviewPatchDraft};
use crate::error::{Error, Result};
use crate::extraction::ExtractionClassification;
use crate::planning::RunBounds;
use crate::radar_correlation::RadarCorrelationDiagnosticReason;
use crate::review::{HermesReviewResponse, ReviewFinding};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskAssessmentResponse {
    pub risk: RiskLevel,
    pub summary: String,
    pub requires_human: bool,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseNoteSynthesisResponse {
    pub summary: String,
    pub notable_changes: Vec<String>,
    pub breaking_changes: Vec<String>,
    pub source_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckRepairResponse {
    pub summary: String,
    pub likely_cause: String,
    pub suggested_patch: Option<ReviewPatchDraft>,
    pub requires_human: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuggestedPatchResponse {
    pub patches: Vec<ReviewPatchDraft>,
    pub rationale: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRequestDescriptionResponse {
    pub draft: ChangeRequestDraft,
    pub risk_summary: String,
    pub verification_plan: Vec<String>,
    pub escalation_notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionClassificationResponse {
    pub cluster_id: String,
    pub classification: ExtractionClassification,
    pub confidence_ppm: u32,
    pub summary: String,
    pub evidence: Vec<String>,
    pub requires_human: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TigerstyleFindingClassification {
    FixNow,
    QueueRefactor,
    DocumentException,
    HumanReview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TigerstyleFindingClassificationResponse {
    pub finding_id: String,
    pub classification: TigerstyleFindingClassification,
    pub confidence_ppm: u32,
    pub summary: String,
    pub evidence: Vec<String>,
    pub requires_human: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RadarCorrelationAdvisoryClassification {
    ExtractNow,
    QueueRefactor,
    KeepSeparate,
    HumanReview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCorrelationClassificationResponse {
    pub candidate_id: String,
    pub classification: RadarCorrelationAdvisoryClassification,
    pub confidence_ppm: u32,
    pub priority_reason: String,
    pub evidence: Vec<String>,
    pub diagnostic_reasons: Vec<RadarCorrelationDiagnosticReason>,
    pub requires_human: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HermesResponse {
    RiskAssessment(RiskAssessmentResponse),
    ReleaseNoteSynthesis(ReleaseNoteSynthesisResponse),
    DiffReview(HermesReviewResponse),
    CheckRepair(CheckRepairResponse),
    SuggestedPatch(SuggestedPatchResponse),
    ChangeRequestDescription(ChangeRequestDescriptionResponse),
    ExtractionClassification(ExtractionClassificationResponse),
    TigerstyleFindingClassification(TigerstyleFindingClassificationResponse),
    RadarCorrelationClassification(RadarCorrelationClassificationResponse),
}

pub fn validate_hermes_response(
    purpose: HermesPurpose,
    response: &HermesResponse,
    bounds: RunBounds,
) -> Result<()> {
    bounds.validate()?;
    match (purpose, response) {
        (HermesPurpose::AssessUpdateRisk, HermesResponse::RiskAssessment(response)) => {
            validate_risk_assessment_response(response, bounds)
        }
        (HermesPurpose::SynthesizeReleaseNotes, HermesResponse::ReleaseNoteSynthesis(response)) => {
            validate_release_note_synthesis_response(response, bounds)
        }
        (HermesPurpose::ReviewDiff, HermesResponse::DiffReview(response)) => {
            crate::review::validate_hermes_review_response(response, bounds)
        }
        (HermesPurpose::ExplainCheckFailure, HermesResponse::CheckRepair(response))
        | (HermesPurpose::RepairFailingChecks, HermesResponse::CheckRepair(response)) => {
            validate_check_repair_response(response, bounds)
        }
        (HermesPurpose::SuggestPatch, HermesResponse::SuggestedPatch(response)) => {
            validate_suggested_patch_response(response, bounds)
        }
        (
            HermesPurpose::DraftChangeRequestDescription,
            HermesResponse::ChangeRequestDescription(response),
        ) => validate_change_request_description_response(response, bounds),
        (
            HermesPurpose::ClassifyExtractionCandidate,
            HermesResponse::ExtractionClassification(response),
        ) => validate_extraction_classification_response(response, bounds),
        (
            HermesPurpose::ClassifyTigerstyleFinding,
            HermesResponse::TigerstyleFindingClassification(response),
        ) => validate_tigerstyle_finding_classification_response(response, bounds),
        (
            HermesPurpose::ClassifyRadarCorrelationCandidate,
            HermesResponse::RadarCorrelationClassification(response),
        ) => validate_radar_correlation_classification_response(response, bounds),
        _ => Err(Error::InvalidPolicy {
            field: "hermes_response.purpose",
            reason: String::from("response variant does not match Hermes request purpose"),
        }),
    }
}

pub fn validate_risk_assessment_response(
    response: &RiskAssessmentResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_non_empty("hermes_response.risk.summary", &response.summary)?;
    validate_text_bytes(
        "hermes_response.risk.summary_bytes",
        &response.summary,
        bounds.max_release_note_context_bytes,
    )?;
    validate_string_count(
        "hermes_response.risk.evidence",
        &response.evidence,
        bounds.max_update_batch_size,
    )?;
    validate_strings_non_empty("hermes_response.risk.evidence", &response.evidence)?;
    Ok(())
}

pub fn validate_release_note_synthesis_response(
    response: &ReleaseNoteSynthesisResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_non_empty("hermes_response.release_notes.summary", &response.summary)?;
    validate_text_bytes(
        "hermes_response.release_notes.summary_bytes",
        &response.summary,
        bounds.max_release_note_context_bytes,
    )?;
    validate_string_count(
        "hermes_response.release_notes.notable_changes",
        &response.notable_changes,
        bounds.max_update_batch_size,
    )?;
    validate_string_count(
        "hermes_response.release_notes.breaking_changes",
        &response.breaking_changes,
        bounds.max_update_batch_size,
    )?;
    validate_limit(
        "hermes_response.release_notes.source_count",
        response.source_count,
        bounds.max_update_batch_size,
    )?;
    validate_strings_non_empty(
        "hermes_response.release_notes.notable_changes",
        &response.notable_changes,
    )?;
    validate_strings_non_empty(
        "hermes_response.release_notes.breaking_changes",
        &response.breaking_changes,
    )?;
    Ok(())
}

pub fn validate_check_repair_response(
    response: &CheckRepairResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_non_empty("hermes_response.check_repair.summary", &response.summary)?;
    validate_non_empty(
        "hermes_response.check_repair.likely_cause",
        &response.likely_cause,
    )?;
    validate_text_bytes(
        "hermes_response.check_repair.summary_bytes",
        &response.summary,
        bounds.max_ci_log_context_bytes,
    )?;
    if let Some(patch) = &response.suggested_patch {
        validate_review_patch(patch, bounds)?;
    }
    Ok(())
}

pub fn validate_suggested_patch_response(
    response: &SuggestedPatchResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_non_empty(
        "hermes_response.suggested_patch.rationale",
        &response.rationale,
    )?;
    validate_count(
        "hermes_response.suggested_patch.patches",
        response.patches.len(),
        bounds.max_review_comments,
    )?;
    for patch in &response.patches {
        validate_review_patch(patch, bounds)?;
    }
    Ok(())
}

pub fn validate_change_request_description_response(
    response: &ChangeRequestDescriptionResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_non_empty(
        "hermes_response.change_request.title",
        &response.draft.title,
    )?;
    validate_non_empty("hermes_response.change_request.body", &response.draft.body)?;
    validate_non_empty(
        "hermes_response.change_request.branch_name",
        &response.draft.branch_name,
    )?;
    validate_non_empty(
        "hermes_response.change_request.risk_summary",
        &response.risk_summary,
    )?;
    validate_text_bytes(
        "hermes_response.change_request.body_bytes",
        &response.draft.body,
        bounds.max_release_note_context_bytes,
    )?;
    validate_string_count(
        "hermes_response.change_request.verification_plan",
        &response.verification_plan,
        bounds.max_update_batch_size,
    )?;
    validate_string_count(
        "hermes_response.change_request.escalation_notes",
        &response.escalation_notes,
        bounds.max_update_batch_size,
    )?;
    validate_strings_non_empty(
        "hermes_response.change_request.verification_plan",
        &response.verification_plan,
    )?;
    validate_strings_non_empty(
        "hermes_response.change_request.escalation_notes",
        &response.escalation_notes,
    )?;
    Ok(())
}

pub fn validate_extraction_classification_response(
    response: &ExtractionClassificationResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_non_empty(
        "hermes_response.extraction.cluster_id",
        &response.cluster_id,
    )?;
    validate_non_empty("hermes_response.extraction.summary", &response.summary)?;
    validate_text_bytes(
        "hermes_response.extraction.summary_bytes",
        &response.summary,
        bounds.max_release_note_context_bytes,
    )?;
    validate_limit(
        "hermes_response.extraction.confidence_ppm",
        response.confidence_ppm,
        1_000_000,
    )?;
    validate_string_count(
        "hermes_response.extraction.evidence",
        &response.evidence,
        bounds.max_update_batch_size,
    )?;
    validate_strings_non_empty("hermes_response.extraction.evidence", &response.evidence)?;
    Ok(())
}

pub fn validate_tigerstyle_finding_classification_response(
    response: &TigerstyleFindingClassificationResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_non_empty(
        "hermes_response.tigerstyle.finding_id",
        &response.finding_id,
    )?;
    validate_non_empty("hermes_response.tigerstyle.summary", &response.summary)?;
    validate_text_bytes(
        "hermes_response.tigerstyle.summary_bytes",
        &response.summary,
        bounds.max_release_note_context_bytes,
    )?;
    validate_limit(
        "hermes_response.tigerstyle.confidence_ppm",
        response.confidence_ppm,
        1_000_000,
    )?;
    validate_string_count(
        "hermes_response.tigerstyle.evidence",
        &response.evidence,
        bounds.max_update_batch_size,
    )?;
    validate_strings_non_empty("hermes_response.tigerstyle.evidence", &response.evidence)?;
    Ok(())
}

pub fn validate_radar_correlation_classification_response(
    response: &RadarCorrelationClassificationResponse,
    bounds: RunBounds,
) -> Result<()> {
    validate_non_empty(
        "hermes_response.radar_correlation.candidate_id",
        &response.candidate_id,
    )?;
    validate_non_empty(
        "hermes_response.radar_correlation.priority_reason",
        &response.priority_reason,
    )?;
    validate_text_bytes(
        "hermes_response.radar_correlation.priority_reason_bytes",
        &response.priority_reason,
        bounds.max_release_note_context_bytes,
    )?;
    validate_limit(
        "hermes_response.radar_correlation.confidence_ppm",
        response.confidence_ppm,
        1_000_000,
    )?;
    validate_string_count(
        "hermes_response.radar_correlation.evidence",
        &response.evidence,
        bounds.max_update_batch_size,
    )?;
    validate_strings_non_empty(
        "hermes_response.radar_correlation.evidence",
        &response.evidence,
    )?;
    validate_count(
        "hermes_response.radar_correlation.diagnostic_reasons",
        response.diagnostic_reasons.len(),
        bounds.max_update_batch_size,
    )?;
    Ok(())
}

pub fn validated_hermes_findings(
    response: &HermesReviewResponse,
    bounds: RunBounds,
) -> Result<Vec<ReviewFinding>> {
    crate::review::validate_hermes_review_response(response, bounds)?;
    Ok(response.findings.clone())
}

fn validate_review_patch(patch: &ReviewPatchDraft, bounds: RunBounds) -> Result<()> {
    validate_non_empty(
        "hermes_response.patch.change_request_id",
        &patch.change_request_id,
    )?;
    validate_non_empty("hermes_response.patch.file_path", &patch.file_path)?;
    validate_non_empty("hermes_response.patch.patch", &patch.patch)?;
    validate_text_bytes(
        "hermes_response.patch.patch_bytes",
        &patch.patch,
        bounds.max_generated_diff_bytes,
    )
}

fn validate_strings_non_empty(field: &'static str, values: &[String]) -> Result<()> {
    for value in values {
        validate_non_empty(field, value)?;
    }
    Ok(())
}

fn validate_string_count(field: &'static str, values: &[String], max: u32) -> Result<()> {
    validate_count(field, values.len(), max)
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

fn validate_text_bytes(field: &'static str, value: &str, max: u32) -> Result<()> {
    validate_limit(field, bounded_u32(value.len()), max)
}

fn validate_limit(field: &'static str, actual: u32, max: u32) -> Result<()> {
    if actual > max {
        return Err(Error::BoundExceeded { field, actual, max });
    }
    Ok(())
}

fn validate_non_empty(field: &'static str, value: &str) -> Result<()> {
    if value.is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("field must not be empty"),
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
    use crate::effect::ChangeRequestDraft;
    use crate::review::{HermesReviewResponse, ReviewFindingSource, ReviewSeverity};
    use crate::{LineRange, PublicationMode};

    #[test]
    fn validates_risk_assessment_for_matching_purpose() {
        let response = HermesResponse::RiskAssessment(RiskAssessmentResponse {
            risk: RiskLevel::High,
            summary: String::from("major runtime migration risk"),
            requires_human: true,
            evidence: vec![String::from("major version change")],
        });

        let result = validate_hermes_response(
            HermesPurpose::AssessUpdateRisk,
            &response,
            RunBounds::conservative_default(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn rejects_mismatched_response_purpose() {
        let response = HermesResponse::ReleaseNoteSynthesis(ReleaseNoteSynthesisResponse {
            summary: String::from("release notes"),
            notable_changes: vec![String::from("faster parser")],
            breaking_changes: vec![],
            source_count: 1,
        });

        let result = validate_hermes_response(
            HermesPurpose::AssessUpdateRisk,
            &response,
            RunBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "hermes_response.purpose",
                ..
            })
        ));
    }

    #[test]
    fn rejects_oversized_release_note_summary() {
        let response = ReleaseNoteSynthesisResponse {
            summary: String::from("abcdef"),
            notable_changes: vec![String::from("change")],
            breaking_changes: vec![],
            source_count: 1,
        };

        let result = validate_release_note_synthesis_response(
            &response,
            RunBounds {
                max_release_note_context_bytes: 5,
                ..RunBounds::conservative_default()
            },
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "hermes_response.release_notes.summary_bytes",
                actual: 6,
                max: 5,
            })
        ));
    }

    #[test]
    fn rejects_empty_check_repair_cause() {
        let response = CheckRepairResponse {
            summary: String::from("test failed"),
            likely_cause: String::new(),
            suggested_patch: None,
            requires_human: false,
        };

        let result = validate_check_repair_response(&response, RunBounds::conservative_default());

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "hermes_response.check_repair.likely_cause",
                ..
            })
        ));
    }

    #[test]
    fn validates_extraction_classification_for_matching_purpose() {
        let response = HermesResponse::ExtractionClassification(ExtractionClassificationResponse {
            cluster_id: String::from("shared-helper"),
            classification: ExtractionClassification::SharedLibraryCandidate,
            confidence_ppm: 900_000,
            summary: String::from("candidate crosses repository boundaries cleanly"),
            evidence: vec![String::from("two repositories share the same helper")],
            requires_human: false,
        });

        let result = validate_hermes_response(
            HermesPurpose::ClassifyExtractionCandidate,
            &response,
            RunBounds::conservative_default(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn rejects_extraction_classification_confidence_over_limit() {
        let response = ExtractionClassificationResponse {
            cluster_id: String::from("shared-helper"),
            classification: ExtractionClassification::HumanReview,
            confidence_ppm: 1_000_001,
            summary: String::from("needs review"),
            evidence: vec![String::from("semantic similarity is ambiguous")],
            requires_human: true,
        };

        let result = validate_extraction_classification_response(
            &response,
            RunBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "hermes_response.extraction.confidence_ppm",
                actual: 1_000_001,
                max: 1_000_000,
            })
        ));
    }

    #[test]
    fn validates_tigerstyle_classification_for_matching_purpose() {
        let response = HermesResponse::TigerstyleFindingClassification(
            TigerstyleFindingClassificationResponse {
                finding_id: String::from("src/lib.rs:7:tigerstyle-function-length"),
                classification: TigerstyleFindingClassification::FixNow,
                confidence_ppm: 875_000,
                summary: String::from("shorten the oversized function first"),
                evidence: vec![String::from("error severity and machine applicable")],
                requires_human: false,
            },
        );

        let result = validate_hermes_response(
            HermesPurpose::ClassifyTigerstyleFinding,
            &response,
            RunBounds::conservative_default(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn rejects_tigerstyle_classification_oversized_summary() {
        let response = TigerstyleFindingClassificationResponse {
            finding_id: String::from("src/lib.rs:7:tigerstyle-function-length"),
            classification: TigerstyleFindingClassification::HumanReview,
            confidence_ppm: 500_000,
            summary: String::from("abcdef"),
            evidence: vec![String::from("needs review")],
            requires_human: true,
        };

        let result = validate_tigerstyle_finding_classification_response(
            &response,
            RunBounds {
                max_release_note_context_bytes: 5,
                ..RunBounds::conservative_default()
            },
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "hermes_response.tigerstyle.summary_bytes",
                actual: 6,
                max: 5,
            })
        ));
    }

    #[test]
    fn validates_radar_correlation_classification_for_matching_purpose() {
        let response = HermesResponse::RadarCorrelationClassification(
            RadarCorrelationClassificationResponse {
                candidate_id: String::from("cluster-a"),
                classification: RadarCorrelationAdvisoryClassification::ExtractNow,
                confidence_ppm: 910_000,
                priority_reason: String::from("shared unsafe helper has repeated findings"),
                evidence: vec![String::from("candidate overlaps no_unwrap errors")],
                diagnostic_reasons: vec![RadarCorrelationDiagnosticReason::SpanMismatch],
                requires_human: false,
            },
        );

        let result = validate_hermes_response(
            HermesPurpose::ClassifyRadarCorrelationCandidate,
            &response,
            RunBounds::conservative_default(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn rejects_radar_correlation_classification_oversized_reason() {
        let response = RadarCorrelationClassificationResponse {
            candidate_id: String::from("cluster-a"),
            classification: RadarCorrelationAdvisoryClassification::HumanReview,
            confidence_ppm: 500_000,
            priority_reason: String::from("abcdef"),
            evidence: vec![String::from("needs review")],
            diagnostic_reasons: vec![],
            requires_human: true,
        };

        let result = validate_radar_correlation_classification_response(
            &response,
            RunBounds {
                max_release_note_context_bytes: 5,
                ..RunBounds::conservative_default()
            },
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "hermes_response.radar_correlation.priority_reason_bytes",
                actual: 6,
                max: 5,
            })
        ));
    }

    #[test]
    fn validates_diff_review_before_exposing_findings() {
        let response = HermesReviewResponse {
            findings: vec![ReviewFinding {
                source: ReviewFindingSource::HermesAssisted,
                severity: ReviewSeverity::Blocking,
                category: String::from("correctness"),
                message: String::from("bounds check can reject valid line range"),
                file_path: Some(String::from("src/lib.rs")),
                line_range: Some(LineRange { start: 7, end: 8 }),
                confidence: 95,
                suggested_remediation: None,
            }],
            summary: Some(String::from("one blocking finding")),
            suggested_patches: vec![],
        };

        let findings = validated_hermes_findings(&response, RunBounds::conservative_default());

        assert!(findings.is_ok());
        let Ok(findings) = findings else {
            return;
        };
        assert_eq!(findings.len(), 1);
        assert!(
            findings
                .iter()
                .all(|finding| finding.source == ReviewFindingSource::HermesAssisted)
        );
    }

    #[test]
    fn rejects_oversized_suggested_patch() {
        let response = SuggestedPatchResponse {
            patches: vec![ReviewPatchDraft {
                change_request_id: String::from("cr-1"),
                file_path: String::from("src/lib.rs"),
                patch: String::from("abcdef"),
            }],
            rationale: String::from("small fix"),
        };

        let result = validate_suggested_patch_response(
            &response,
            RunBounds {
                max_generated_diff_bytes: 5,
                ..RunBounds::conservative_default()
            },
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "hermes_response.patch.patch_bytes",
                actual: 6,
                max: 5,
            })
        ));
    }

    #[test]
    fn validates_change_request_description() {
        let response = ChangeRequestDescriptionResponse {
            draft: ChangeRequestDraft {
                title: String::from("Update serde"),
                body: String::from("Summary and verification."),
                branch_name: String::from("changebot/update-1"),
                mode: PublicationMode::DraftChangeRequest,
            },
            risk_summary: String::from("low risk"),
            verification_plan: vec![String::from("cargo test -p changebot-core")],
            escalation_notes: vec![String::from("none")],
        };

        let result = validate_change_request_description_response(
            &response,
            RunBounds::conservative_default(),
        );

        assert!(result.is_ok());
    }
}
