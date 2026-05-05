use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::domain::{CheckCommand, PublicationMode, UpdateCandidate};
use crate::review::{LineRange, ReviewFinding, ReviewSeverity};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewInlineSide {
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewInlineAnchor {
    pub commit_id: String,
    pub file_path: String,
    pub line: u32,
    pub side: ReviewInlineSide,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_line: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_side: Option<ReviewInlineSide>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HermesPurpose {
    AssessUpdateRisk,
    SynthesizeReleaseNotes,
    RepairFailingChecks,
    DraftChangeRequestDescription,
    ReviewDiff,
    ExplainCheckFailure,
    SuggestPatch,
    ClassifyExtractionCandidate,
    ClassifyTigerstyleFinding,
    ClassifyRadarCorrelationCandidate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HermesRequest {
    pub purpose: HermesPurpose,
    pub prompt: String,
    pub context: String,
    pub response_schema: String,
    pub max_context_bytes: u32,
    pub max_attempts: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRequestDraft {
    pub title: String,
    pub body: String,
    pub branch_name: String,
    pub mode: PublicationMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewCommentDraft {
    pub change_request_id: String,
    pub file_path: String,
    pub line_range: Option<LineRange>,
    #[serde(default)]
    pub inline_anchor: Option<ReviewInlineAnchor>,
    pub body: String,
    pub severity: ReviewSeverity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewSummaryDraft {
    pub change_request_id: String,
    pub body: String,
    pub finding_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewPatchDraft {
    pub change_request_id: String,
    pub file_path: String,
    pub patch: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    WriteUpdateBranch {
        branch_name: String,
        updates: Vec<UpdateCandidate>,
    },
    RunChecks {
        branch_name: String,
        checks: Vec<CheckCommand>,
    },
    OpenChangeRequest {
        draft: ChangeRequestDraft,
    },
    ProducePatchSeries {
        branch_name: String,
        updates: Vec<UpdateCandidate>,
    },
    AskHermes {
        request: HermesRequest,
    },
    EscalateForHumanReview {
        reason: String,
        updates: Vec<UpdateCandidate>,
    },
    PostReviewComment {
        comment: ReviewCommentDraft,
    },
    SubmitReview {
        summary: ReviewSummaryDraft,
    },
    ProduceReviewPatch {
        patch: ReviewPatchDraft,
    },
    EscalateReview {
        reason: String,
        findings: Vec<ReviewFinding>,
    },
}
