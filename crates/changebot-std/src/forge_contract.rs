use std::sync::Mutex;

use changebot_core::{
    ChangeRequestDraft, Error, ForgeCapabilities, PublicationMode, RepositoryRef, Result,
    ReviewCommentDraft, ReviewPatchDraft, ReviewSummaryDraft, UpdateCandidate,
};

use crate::shell::{
    ChangeRequestResult, ForgeClient, PatchSeriesResult, ReviewCommentPublicationChannel,
    ReviewCommentResult, ReviewSubmissionResult,
};

#[derive(Debug)]
pub struct InMemoryForgeClient {
    capabilities: ForgeCapabilities,
    state: Mutex<InMemoryForgeState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedChangeRequest {
    pub id: String,
    pub title: String,
    pub body: String,
    pub branch_name: String,
    pub mode: PublicationMode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedReviewComment {
    pub id: String,
    pub change_request_id: String,
    pub file_path: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedReviewSubmission {
    pub id: String,
    pub change_request_id: String,
    pub finding_count: u32,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct InMemoryForgeSnapshot {
    pub change_requests: Vec<RecordedChangeRequest>,
    pub review_comments: Vec<RecordedReviewComment>,
    pub review_submissions: Vec<RecordedReviewSubmission>,
    pub patch_artifacts: Vec<String>,
}

#[derive(Debug, Default)]
struct InMemoryForgeState {
    next_id: u32,
    snapshot: InMemoryForgeSnapshot,
}

impl InMemoryForgeClient {
    pub fn new(capabilities: ForgeCapabilities) -> Self {
        Self {
            capabilities,
            state: Mutex::new(InMemoryForgeState {
                next_id: 1,
                snapshot: InMemoryForgeSnapshot::default(),
            }),
        }
    }

    pub fn snapshot(&self) -> Result<InMemoryForgeSnapshot> {
        let state = self.state.lock().map_err(|error| Error::InvalidPolicy {
            field: "forge_contract_state",
            reason: error.to_string(),
        })?;
        Ok(state.snapshot.clone())
    }
}

impl ForgeClient for InMemoryForgeClient {
    fn capabilities(&self, _repository: &RepositoryRef) -> Result<ForgeCapabilities> {
        Ok(self.capabilities)
    }

    fn open_change_request(
        &self,
        _repository: &RepositoryRef,
        draft: &ChangeRequestDraft,
    ) -> Result<ChangeRequestResult> {
        validate_change_request_capability(self.capabilities, draft.mode)?;
        validate_text("change_request.title", &draft.title)?;
        validate_text("change_request.body", &draft.body)?;
        validate_text("change_request.branch_name", &draft.branch_name)?;

        let mut state = self.state.lock().map_err(|error| Error::InvalidPolicy {
            field: "forge_contract_state",
            reason: error.to_string(),
        })?;
        let id = next_id(&mut state, "change-request");
        state.snapshot.change_requests.push(RecordedChangeRequest {
            id: id.clone(),
            title: draft.title.clone(),
            body: draft.body.clone(),
            branch_name: draft.branch_name.clone(),
            mode: draft.mode,
        });

        Ok(ChangeRequestResult {
            id: id.clone(),
            url: neutral_url(&id),
            is_draft: draft.mode == PublicationMode::DraftChangeRequest,
        })
    }

    fn publish_patch_series(
        &self,
        _repository: &RepositoryRef,
        branch_name: &str,
        updates: &[UpdateCandidate],
    ) -> Result<PatchSeriesResult> {
        if !self.capabilities.patch_series {
            return Err(Error::CapabilityMismatch {
                capability: "patch_series",
            });
        }
        validate_text("patch_series.branch_name", branch_name)?;
        if updates.is_empty() {
            return Err(Error::InvalidPolicy {
                field: "patch_series.updates",
                reason: "at least one update is required".to_owned(),
            });
        }

        let mut state = self.state.lock().map_err(|error| Error::InvalidPolicy {
            field: "forge_contract_state",
            reason: error.to_string(),
        })?;
        let id = next_id(&mut state, "patch-series");
        let artifact_path = format!("forge-neutral/{id}.patch");
        state.snapshot.patch_artifacts.push(artifact_path.clone());
        Ok(PatchSeriesResult { artifact_path })
    }

    fn post_review_comment(
        &self,
        _repository: &RepositoryRef,
        comment: &ReviewCommentDraft,
    ) -> Result<ReviewCommentResult> {
        if !self.capabilities.inline_review_comments {
            return Err(Error::CapabilityMismatch {
                capability: "inline_review_comments",
            });
        }
        validate_text(
            "review_comment.change_request_id",
            &comment.change_request_id,
        )?;
        validate_text("review_comment.file_path", &comment.file_path)?;
        validate_text("review_comment.body", &comment.body)?;

        let mut state = self.state.lock().map_err(|error| Error::InvalidPolicy {
            field: "forge_contract_state",
            reason: error.to_string(),
        })?;
        let id = next_id(&mut state, "review-comment");
        state.snapshot.review_comments.push(RecordedReviewComment {
            id: id.clone(),
            change_request_id: comment.change_request_id.clone(),
            file_path: comment.file_path.clone(),
            body: comment.body.clone(),
        });
        let channel = if comment.inline_anchor.is_some() {
            ReviewCommentPublicationChannel::Inline
        } else {
            ReviewCommentPublicationChannel::IssueThread
        };
        Ok(ReviewCommentResult {
            id: id.clone(),
            url: neutral_url(&id),
            channel,
        })
    }

    fn submit_review(
        &self,
        _repository: &RepositoryRef,
        summary: &ReviewSummaryDraft,
    ) -> Result<ReviewSubmissionResult> {
        if !self.capabilities.review_submission {
            return Err(Error::CapabilityMismatch {
                capability: "review_submission",
            });
        }
        validate_text(
            "review_summary.change_request_id",
            &summary.change_request_id,
        )?;
        validate_text("review_summary.body", &summary.body)?;

        let mut state = self.state.lock().map_err(|error| Error::InvalidPolicy {
            field: "forge_contract_state",
            reason: error.to_string(),
        })?;
        let id = next_id(&mut state, "review-submission");
        state
            .snapshot
            .review_submissions
            .push(RecordedReviewSubmission {
                id: id.clone(),
                change_request_id: summary.change_request_id.clone(),
                finding_count: summary.finding_count,
            });
        Ok(ReviewSubmissionResult {
            id: id.clone(),
            url: neutral_url(&id),
            finding_count: summary.finding_count,
        })
    }

    fn publish_review_patch(
        &self,
        _repository: &RepositoryRef,
        patch: &ReviewPatchDraft,
    ) -> Result<PatchSeriesResult> {
        if !self.capabilities.patch_series {
            return Err(Error::CapabilityMismatch {
                capability: "patch_series",
            });
        }
        validate_text("review_patch.change_request_id", &patch.change_request_id)?;
        validate_text("review_patch.file_path", &patch.file_path)?;
        validate_text("review_patch.patch", &patch.patch)?;

        let mut state = self.state.lock().map_err(|error| Error::InvalidPolicy {
            field: "forge_contract_state",
            reason: error.to_string(),
        })?;
        let id = next_id(&mut state, "review-patch");
        let artifact_path = format!("forge-neutral/{id}.patch");
        state.snapshot.patch_artifacts.push(artifact_path.clone());
        Ok(PatchSeriesResult { artifact_path })
    }
}

fn validate_change_request_capability(
    capabilities: ForgeCapabilities,
    mode: PublicationMode,
) -> Result<()> {
    match mode {
        PublicationMode::DraftChangeRequest => {
            if !capabilities.draft_change_requests {
                return Err(Error::CapabilityMismatch {
                    capability: "draft_change_requests",
                });
            }
        }
        PublicationMode::PatchSeries => {
            if !capabilities.patch_series {
                return Err(Error::CapabilityMismatch {
                    capability: "patch_series",
                });
            }
        }
        PublicationMode::ReadyChangeRequest => {}
    }

    Ok(())
}

fn validate_text(field: &'static str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: "value must not be empty".to_owned(),
        });
    }

    Ok(())
}

fn next_id(state: &mut InMemoryForgeState, prefix: &str) -> String {
    let current_id = state.next_id;
    state.next_id = state.next_id.saturating_add(1);
    format!("{prefix}-{current_id}")
}

fn neutral_url(id: &str) -> String {
    format!("forge://change-automation/{id}")
}

#[cfg(test)]
mod tests {
    use changebot_core::{
        BranchName, Effect, ForgeKind, LineRange, PublicationMode, ReviewSeverity,
    };

    use super::*;
    use crate::shell::{ShellObservation, interpret_effects};
    use crate::test_support::{
        NoopCheckRunner, NoopEscalationSink, NoopGitClient, NoopPackageDiscoveryClient,
        NoopReasoningClient,
    };

    #[test]
    fn neutral_change_request_contract_records_draft_without_github_terms()
    -> std::result::Result<(), String> {
        let repository = repository();
        let forge = InMemoryForgeClient::new(ForgeCapabilities::full_review_forge());
        let draft = ChangeRequestDraft {
            title: "Update serde".to_owned(),
            body: "Applies a bounded dependency update.".to_owned(),
            branch_name: "changebot/serde".to_owned(),
            mode: PublicationMode::DraftChangeRequest,
        };

        let result = forge
            .open_change_request(&repository, &draft)
            .map_err(|error| error.to_string())?;
        let snapshot = forge.snapshot().map_err(|error| error.to_string())?;

        assert!(result.is_draft);
        assert!(result.url.starts_with("forge://change-automation/"));
        assert_eq!(snapshot.change_requests.len(), 1);
        let Some(recorded) = snapshot.change_requests.first() else {
            return Err("missing recorded change request".to_owned());
        };
        assert_eq!(recorded.title, "Update serde");
        assert_eq!(recorded.branch_name, "changebot/serde");
        assert!(!recorded.id.contains("github"));
        assert!(!recorded.id.contains("pull"));

        Ok(())
    }

    #[test]
    fn neutral_review_contract_interprets_comment_and_submission_effects()
    -> std::result::Result<(), String> {
        let repository = repository();
        let forge = InMemoryForgeClient::new(ForgeCapabilities::full_review_forge());
        let clients = crate::shell::ShellClients {
            git: &NoopGitClient,
            forge: &forge,
            packages: &NoopPackageDiscoveryClient,
            checks: &NoopCheckRunner,
            reasoning: &NoopReasoningClient,
            escalation: &NoopEscalationSink,
        };
        let effects = vec![
            Effect::PostReviewComment {
                comment: ReviewCommentDraft {
                    change_request_id: "cr-1".to_owned(),
                    file_path: "src/lib.rs".to_owned(),
                    line_range: Some(LineRange { start: 7, end: 9 }),
                    inline_anchor: None,
                    body: "Bound this loop before publication.".to_owned(),
                    severity: ReviewSeverity::Warning,
                },
            },
            Effect::SubmitReview {
                summary: ReviewSummaryDraft {
                    change_request_id: "cr-1".to_owned(),
                    body: "One bounded review finding.".to_owned(),
                    finding_count: 1,
                },
            },
        ];

        let observations = interpret_effects(&repository, &effects, &clients)
            .map_err(|error| error.to_string())?;
        let snapshot = forge.snapshot().map_err(|error| error.to_string())?;

        assert_eq!(observations.len(), 2);
        assert!(matches!(
            observations.first(),
            Some(ShellObservation::ReviewCommentPosted(_))
        ));
        assert!(matches!(
            observations.get(1),
            Some(ShellObservation::ReviewSubmitted(_))
        ));
        assert_eq!(snapshot.review_comments.len(), 1);
        assert_eq!(snapshot.review_submissions.len(), 1);
        let Some(comment) = snapshot.review_comments.first() else {
            return Err("missing recorded review comment".to_owned());
        };
        assert_eq!(comment.change_request_id, "cr-1");
        assert_eq!(comment.file_path, "src/lib.rs");

        Ok(())
    }

    #[test]
    fn neutral_contract_rejects_unsupported_inline_review_comments()
    -> std::result::Result<(), String> {
        let repository = repository();
        let forge = InMemoryForgeClient::new(ForgeCapabilities::plain_git());
        let comment = ReviewCommentDraft {
            change_request_id: "cr-1".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line_range: None,
            inline_anchor: None,
            body: "Comment body".to_owned(),
            severity: ReviewSeverity::Info,
        };

        let result = forge.post_review_comment(&repository, &comment);

        assert!(matches!(
            result,
            Err(Error::CapabilityMismatch {
                capability: "inline_review_comments"
            })
        ));

        Ok(())
    }

    fn repository() -> RepositoryRef {
        RepositoryRef {
            forge: ForgeKind::Other,
            owner: "team".to_owned(),
            name: "service".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        }
    }
}
