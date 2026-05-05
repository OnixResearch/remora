use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::domain::RepositoryRef;
use crate::error::{Error, Result};
use crate::review::WorkflowKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperatorBounds {
    pub max_active_openspec_changes: u32,
    pub max_task_entries_per_change: u32,
    pub max_receipts: u32,
    pub max_evidence_items_per_receipt: u32,
    pub max_artifact_refs_per_receipt: u32,
    pub max_policy_suggestions: u32,
    pub max_text_bytes: u32,
}

impl OperatorBounds {
    pub const fn conservative_default() -> Self {
        Self {
            max_active_openspec_changes: 32,
            max_task_entries_per_change: 128,
            max_receipts: 128,
            max_evidence_items_per_receipt: 16,
            max_artifact_refs_per_receipt: 16,
            max_policy_suggestions: 16,
            max_text_bytes: 4096,
        }
    }

    pub fn validate(self) -> Result<()> {
        validate_positive(
            "max_active_openspec_changes",
            self.max_active_openspec_changes,
        )?;
        validate_positive(
            "max_task_entries_per_change",
            self.max_task_entries_per_change,
        )?;
        validate_positive("max_receipts", self.max_receipts)?;
        validate_positive(
            "max_evidence_items_per_receipt",
            self.max_evidence_items_per_receipt,
        )?;
        validate_positive(
            "max_artifact_refs_per_receipt",
            self.max_artifact_refs_per_receipt,
        )?;
        validate_positive("max_policy_suggestions", self.max_policy_suggestions)?;
        validate_positive("max_text_bytes", self.max_text_bytes)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirtyState {
    Clean,
    Dirty,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenSpecChangeSummary {
    pub name: String,
    pub done_tasks: u32,
    pub todo_tasks: u32,
    pub in_progress_tasks: u32,
}

impl OpenSpecChangeSummary {
    pub fn total_tasks(&self) -> u32 {
        self.done_tasks
            .saturating_add(self.todo_tasks)
            .saturating_add(self.in_progress_tasks)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoResumePacket {
    pub repository: RepositoryRef,
    pub branch: String,
    pub head_ref: Option<String>,
    pub dirty_state: DirtyState,
    pub active_openspec_changes: Vec<OpenSpecChangeSummary>,
    pub latest_dashboard_artifacts: Vec<ArtifactRef>,
}

impl RepoResumePacket {
    pub fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        bounds.validate()?;
        validate_text("branch", &self.branch, bounds.max_text_bytes)?;
        if let Some(head_ref) = &self.head_ref {
            validate_text("head_ref", head_ref, bounds.max_text_bytes)?;
        }
        validate_count(
            "active_openspec_changes",
            self.active_openspec_changes.len(),
            bounds.max_active_openspec_changes,
        )?;
        for change in &self.active_openspec_changes {
            validate_text("openspec_change.name", &change.name, bounds.max_text_bytes)?;
            let total = change.total_tasks();
            if total > bounds.max_task_entries_per_change {
                return Err(Error::BoundExceeded {
                    field: "openspec_change.tasks",
                    actual: total,
                    max: bounds.max_task_entries_per_change,
                });
            }
        }
        validate_count(
            "latest_dashboard_artifacts",
            self.latest_dashboard_artifacts.len(),
            bounds.max_artifact_refs_per_receipt,
        )?;
        for artifact in &self.latest_dashboard_artifacts {
            artifact.validate(bounds)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetDecision {
    Continue,
    CheckpointBeforeMutation,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetState {
    pub tool_calls_used: u32,
    pub max_tool_calls: u32,
    pub context_bytes_used: u32,
    pub max_context_bytes: u32,
    pub decision: BudgetDecision,
    pub reason_code: Option<String>,
}

impl BudgetState {
    pub fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        bounds.validate()?;
        validate_positive("max_tool_calls", self.max_tool_calls)?;
        validate_positive("max_context_bytes", self.max_context_bytes)?;
        if self.tool_calls_used > self.max_tool_calls {
            return Err(Error::BoundExceeded {
                field: "tool_calls_used",
                actual: self.tool_calls_used,
                max: self.max_tool_calls,
            });
        }
        if self.context_bytes_used > self.max_context_bytes {
            return Err(Error::BoundExceeded {
                field: "context_bytes_used",
                actual: self.context_bytes_used,
                max: self.max_context_bytes,
            });
        }
        if let Some(reason_code) = &self.reason_code {
            validate_text("budget.reason_code", reason_code, bounds.max_text_bytes)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactKind {
    OperatorStint,
    RepoResume,
    VerificationReceipts,
    DelegationReceipts,
    PostRunReview,
    Dashboard,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactRef {
    pub kind: ArtifactKind,
    pub path: String,
}

impl ArtifactRef {
    pub fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        validate_text("artifact.path", &self.path, bounds.max_text_bytes)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReceiptStatus {
    Pending,
    Success,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SideEffectKind {
    Verification,
    ArtifactWrite,
    GitCommit,
    GitPush,
    ForgePublication,
    Reasoning,
    DelegatedWork,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReceiptEvidence {
    CommandStatus {
        command_summary: String,
        exit_code: i32,
    },
    ArtifactPath {
        path: String,
    },
    CommitHash {
        hash: String,
    },
    PushedRef {
        remote: String,
        ref_name: String,
    },
    ParentVerification {
        status: ParentVerificationStatus,
    },
}

impl ReceiptEvidence {
    fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        match self {
            Self::CommandStatus {
                command_summary, ..
            } => validate_text(
                "evidence.command_summary",
                command_summary,
                bounds.max_text_bytes,
            ),
            Self::ArtifactPath { path } => {
                validate_text("evidence.artifact_path", path, bounds.max_text_bytes)
            }
            Self::CommitHash { hash } => {
                validate_text("evidence.commit_hash", hash, bounds.max_text_bytes)
            }
            Self::PushedRef { remote, ref_name } => {
                validate_text("evidence.remote", remote, bounds.max_text_bytes)?;
                validate_text("evidence.ref_name", ref_name, bounds.max_text_bytes)
            }
            Self::ParentVerification { .. } => Ok(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SideEffectReceipt {
    pub id: String,
    pub kind: SideEffectKind,
    pub status: ReceiptStatus,
    pub evidence: Vec<ReceiptEvidence>,
    pub artifacts: Vec<ArtifactRef>,
    pub reason_code: Option<String>,
}

impl SideEffectReceipt {
    pub fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        bounds.validate()?;
        validate_text("receipt.id", &self.id, bounds.max_text_bytes)?;
        if self.kind == SideEffectKind::Unsupported {
            return Err(Error::InvalidPolicy {
                field: "receipt.kind",
                reason: String::from("unsupported side-effect kind"),
            });
        }
        validate_count(
            "receipt.evidence",
            self.evidence.len(),
            bounds.max_evidence_items_per_receipt,
        )?;
        validate_count(
            "receipt.artifacts",
            self.artifacts.len(),
            bounds.max_artifact_refs_per_receipt,
        )?;
        if self.status == ReceiptStatus::Success && self.evidence.is_empty() {
            return Err(Error::InvalidPolicy {
                field: "receipt.evidence",
                reason: String::from("successful receipts require evidence"),
            });
        }
        for evidence in &self.evidence {
            evidence.validate(bounds)?;
        }
        for artifact in &self.artifacts {
            artifact.validate(bounds)?;
        }
        if let Some(reason_code) = &self.reason_code {
            validate_text("receipt.reason_code", reason_code, bounds.max_text_bytes)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParentVerificationStatus {
    Pending,
    Verified,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelegationReceipt {
    pub worker_id: String,
    pub declared_receipt: SideEffectReceipt,
    pub parent_verification: ParentVerificationStatus,
    pub parent_evidence: Vec<ReceiptEvidence>,
}

impl DelegationReceipt {
    pub fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        validate_text(
            "delegation.worker_id",
            &self.worker_id,
            bounds.max_text_bytes,
        )?;
        self.declared_receipt.validate(bounds)?;
        validate_count(
            "delegation.parent_evidence",
            self.parent_evidence.len(),
            bounds.max_evidence_items_per_receipt,
        )?;
        for evidence in &self.parent_evidence {
            evidence.validate(bounds)?;
        }
        if self.declared_receipt.status == ReceiptStatus::Success
            && self.parent_verification != ParentVerificationStatus::Verified
        {
            return Err(Error::InvalidPolicy {
                field: "delegation.parent_verification",
                reason: String::from("delegated success requires parent verification"),
            });
        }
        if self.parent_verification == ParentVerificationStatus::Verified
            && self.parent_evidence.is_empty()
        {
            return Err(Error::InvalidPolicy {
                field: "delegation.parent_evidence",
                reason: String::from("verified delegated work requires parent evidence"),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedCommitReceipt {
    pub status: ReceiptStatus,
    pub commit_hash: Option<String>,
    pub pushed_remote: Option<String>,
    pub pushed_ref: Option<String>,
    pub verification_receipts: Vec<SideEffectReceipt>,
}

impl VerifiedCommitReceipt {
    pub fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        validate_count(
            "verified_commit.verification_receipts",
            self.verification_receipts.len(),
            bounds.max_receipts,
        )?;
        if self.status == ReceiptStatus::Success && self.commit_hash.is_none() {
            return Err(Error::InvalidPolicy {
                field: "verified_commit.commit_hash",
                reason: String::from("successful commit receipts require a commit hash"),
            });
        }
        if let Some(commit_hash) = &self.commit_hash {
            validate_text(
                "verified_commit.commit_hash",
                commit_hash,
                bounds.max_text_bytes,
            )?;
        }
        if let Some(remote) = &self.pushed_remote {
            validate_text(
                "verified_commit.pushed_remote",
                remote,
                bounds.max_text_bytes,
            )?;
        }
        if let Some(ref_name) = &self.pushed_ref {
            validate_text(
                "verified_commit.pushed_ref",
                ref_name,
                bounds.max_text_bytes,
            )?;
        }
        for receipt in &self.verification_receipts {
            receipt.validate(bounds)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicySuggestion {
    pub target_scope: String,
    pub rationale: String,
    pub supporting_receipts: Vec<String>,
}

impl PolicySuggestion {
    fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        validate_text(
            "policy_suggestion.target_scope",
            &self.target_scope,
            bounds.max_text_bytes,
        )?;
        validate_text(
            "policy_suggestion.rationale",
            &self.rationale,
            bounds.max_text_bytes,
        )?;
        validate_count(
            "policy_suggestion.supporting_receipts",
            self.supporting_receipts.len(),
            bounds.max_receipts,
        )?;
        for receipt_id in &self.supporting_receipts {
            validate_text(
                "policy_suggestion.supporting_receipt",
                receipt_id,
                bounds.max_text_bytes,
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StintOutcome {
    Completed,
    Checkpointed,
    Failed,
    NoOp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostRunReviewSummary {
    pub outcome: StintOutcome,
    pub changed_summary: String,
    pub verification_summary: String,
    pub dirty_state: DirtyState,
    pub commit_status: ReceiptStatus,
    pub push_status: ReceiptStatus,
    pub next_step: String,
    pub reason_code: Option<String>,
    pub policy_suggestions: Vec<PolicySuggestion>,
}

impl PostRunReviewSummary {
    pub fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        validate_text(
            "post_run.changed_summary",
            &self.changed_summary,
            bounds.max_text_bytes,
        )?;
        validate_text(
            "post_run.verification_summary",
            &self.verification_summary,
            bounds.max_text_bytes,
        )?;
        validate_text("post_run.next_step", &self.next_step, bounds.max_text_bytes)?;
        if let Some(reason_code) = &self.reason_code {
            validate_text("post_run.reason_code", reason_code, bounds.max_text_bytes)?;
        }
        validate_count(
            "post_run.policy_suggestions",
            self.policy_suggestions.len(),
            bounds.max_policy_suggestions,
        )?;
        for suggestion in &self.policy_suggestions {
            suggestion.validate(bounds)?;
        }
        if self.outcome == StintOutcome::NoOp && self.reason_code.is_none() {
            return Err(Error::InvalidPolicy {
                field: "post_run.reason_code",
                reason: String::from("no-op runs require a reason code"),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperatorStint {
    pub id: String,
    pub objective: String,
    pub workflow: WorkflowKind,
    pub repository: RepoResumePacket,
    pub budget: BudgetState,
    pub receipts: Vec<SideEffectReceipt>,
    pub delegation_receipts: Vec<DelegationReceipt>,
    pub verified_commit: Option<VerifiedCommitReceipt>,
    pub post_run_review: Option<PostRunReviewSummary>,
}

impl OperatorStint {
    pub fn validate(&self, bounds: OperatorBounds) -> Result<()> {
        bounds.validate()?;
        validate_text("stint.id", &self.id, bounds.max_text_bytes)?;
        validate_text("stint.objective", &self.objective, bounds.max_text_bytes)?;
        self.repository.validate(bounds)?;
        self.budget.validate(bounds)?;
        validate_count("stint.receipts", self.receipts.len(), bounds.max_receipts)?;
        validate_count(
            "stint.delegation_receipts",
            self.delegation_receipts.len(),
            bounds.max_receipts,
        )?;
        for receipt in &self.receipts {
            receipt.validate(bounds)?;
        }
        for receipt in &self.delegation_receipts {
            receipt.validate(bounds)?;
        }
        if let Some(verified_commit) = &self.verified_commit {
            verified_commit.validate(bounds)?;
        }
        if let Some(post_run_review) = &self.post_run_review {
            post_run_review.validate(bounds)?;
        }
        Ok(())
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
    validate_count(field, value.len(), max_bytes)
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
    use crate::domain::{BranchName, ForgeKind};

    fn bounds() -> OperatorBounds {
        OperatorBounds::conservative_default()
    }

    fn repository() -> RepositoryRef {
        RepositoryRef {
            forge: ForgeKind::PlainGit,
            owner: String::from("example"),
            name: String::from("repo"),
            default_branch: BranchName {
                value: String::from("main"),
            },
        }
    }

    fn resume_packet() -> RepoResumePacket {
        RepoResumePacket {
            repository: repository(),
            branch: String::from("main"),
            head_ref: Some(String::from("abc123")),
            dirty_state: DirtyState::Clean,
            active_openspec_changes: vec![OpenSpecChangeSummary {
                name: String::from("add-operator-stint-operability"),
                done_tasks: 3,
                todo_tasks: 7,
                in_progress_tasks: 0,
            }],
            latest_dashboard_artifacts: Vec::new(),
        }
    }

    fn success_evidence() -> Vec<ReceiptEvidence> {
        vec![ReceiptEvidence::CommandStatus {
            command_summary: String::from("cargo test -p changebot-core"),
            exit_code: 0,
        }]
    }

    fn success_receipt() -> SideEffectReceipt {
        SideEffectReceipt {
            id: String::from("verify-core"),
            kind: SideEffectKind::Verification,
            status: ReceiptStatus::Success,
            evidence: success_evidence(),
            artifacts: Vec::new(),
            reason_code: None,
        }
    }

    #[test]
    fn operator_stint_round_trips_through_json() {
        let stint = OperatorStint {
            id: String::from("stint-1"),
            objective: String::from("implement core operator DTOs"),
            workflow: WorkflowKind::CodeReview,
            repository: resume_packet(),
            budget: BudgetState {
                tool_calls_used: 3,
                max_tool_calls: 64,
                context_bytes_used: 1024,
                max_context_bytes: 65_536,
                decision: BudgetDecision::Continue,
                reason_code: None,
            },
            receipts: vec![success_receipt()],
            delegation_receipts: Vec::new(),
            verified_commit: Some(VerifiedCommitReceipt {
                status: ReceiptStatus::Success,
                commit_hash: Some(String::from("abc123")),
                pushed_remote: None,
                pushed_ref: None,
                verification_receipts: vec![success_receipt()],
            }),
            post_run_review: Some(PostRunReviewSummary {
                outcome: StintOutcome::Completed,
                changed_summary: String::from("added core DTOs"),
                verification_summary: String::from("core tests passed"),
                dirty_state: DirtyState::Clean,
                commit_status: ReceiptStatus::Success,
                push_status: ReceiptStatus::Pending,
                next_step: String::from(
                    "add shell writers next because artifacts need persistence",
                ),
                reason_code: None,
                policy_suggestions: Vec::new(),
            }),
        };

        assert!(stint.validate(bounds()).is_ok());
        let encoded = serde_json::to_string(&stint);
        assert!(encoded.is_ok());
        let Ok(encoded) = encoded else {
            return;
        };
        let decoded = serde_json::from_str::<OperatorStint>(&encoded);
        assert!(decoded.is_ok());
        let Ok(decoded) = decoded else {
            return;
        };
        assert_eq!(decoded, stint);
    }

    #[test]
    fn oversized_receipts_fail_closed() {
        let mut stint = OperatorStint {
            id: String::from("stint-1"),
            objective: String::from("too many receipts"),
            workflow: WorkflowKind::CodeReview,
            repository: resume_packet(),
            budget: BudgetState {
                tool_calls_used: 1,
                max_tool_calls: 64,
                context_bytes_used: 1,
                max_context_bytes: 1024,
                decision: BudgetDecision::Continue,
                reason_code: None,
            },
            receipts: Vec::new(),
            delegation_receipts: Vec::new(),
            verified_commit: None,
            post_run_review: None,
        };
        stint.receipts = vec![success_receipt(), success_receipt()];
        let limited = OperatorBounds {
            max_receipts: 1,
            ..bounds()
        };

        let result = stint.validate(limited);

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "stint.receipts",
                actual: 2,
                max: 1,
            })
        ));
    }

    #[test]
    fn successful_receipt_requires_evidence() {
        let receipt = SideEffectReceipt {
            id: String::from("missing-evidence"),
            kind: SideEffectKind::Verification,
            status: ReceiptStatus::Success,
            evidence: Vec::new(),
            artifacts: Vec::new(),
            reason_code: None,
        };

        let result = receipt.validate(bounds());

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "receipt.evidence",
                ..
            })
        ));
    }

    #[test]
    fn unsupported_side_effect_kind_fails_closed() {
        let receipt = SideEffectReceipt {
            id: String::from("unsupported"),
            kind: SideEffectKind::Unsupported,
            status: ReceiptStatus::Pending,
            evidence: Vec::new(),
            artifacts: Vec::new(),
            reason_code: None,
        };

        let result = receipt.validate(bounds());

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "receipt.kind",
                ..
            })
        ));
    }

    #[test]
    fn delegated_success_requires_parent_verification() {
        let delegation = DelegationReceipt {
            worker_id: String::from("worker-1"),
            declared_receipt: SideEffectReceipt {
                kind: SideEffectKind::DelegatedWork,
                ..success_receipt()
            },
            parent_verification: ParentVerificationStatus::Pending,
            parent_evidence: Vec::new(),
        };

        let result = delegation.validate(bounds());

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "delegation.parent_verification",
                ..
            })
        ));
    }

    #[test]
    fn verified_delegation_requires_parent_evidence() {
        let delegation = DelegationReceipt {
            worker_id: String::from("worker-1"),
            declared_receipt: SideEffectReceipt {
                kind: SideEffectKind::DelegatedWork,
                ..success_receipt()
            },
            parent_verification: ParentVerificationStatus::Verified,
            parent_evidence: Vec::new(),
        };

        let result = delegation.validate(bounds());

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "delegation.parent_evidence",
                ..
            })
        ));
    }
}
