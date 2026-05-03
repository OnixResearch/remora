use changebot_core::{ChangeRequestDraft, RepositoryRef, Result};
use serde::{Deserialize, Serialize};

use crate::commands::{
    CommandExecutionPhase, CommandExecutionReport, CommandExecutionRunStatus,
    CommandExecutionStatus, PreparedChangeRequestDraft,
};
use crate::shell::{ChangeRequestResult, ForgeClient};

const MAX_PUBLICATIONS_PER_REPORT: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedPublicationReport {
    pub status: PreparedPublicationStatus,
    pub published: Vec<PublishedChangeRequest>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreparedPublicationStatus {
    Published,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishedChangeRequest {
    pub effect_index: u32,
    pub commit_id: String,
    pub branch_name: String,
    pub pushed_ref: Option<String>,
    pub changed_file_count: u32,
    pub changed_files: Vec<String>,
    pub diff_stat_bytes: u32,
    pub result: ChangeRequestResult,
}

pub fn publish_prepared_change_requests(
    repository: &RepositoryRef,
    execution_report: &CommandExecutionReport,
    forge: &dyn ForgeClient,
) -> Result<PreparedPublicationReport> {
    validate_execution_report_evidence(execution_report)?;
    validate_publication_count(execution_report.change_request_drafts.len())?;

    let mut published = Vec::with_capacity(execution_report.change_request_drafts.len());
    for draft in &execution_report.change_request_drafts {
        validate_prepared_draft_evidence(execution_report, draft)?;
        let neutral_draft = prepared_draft_to_neutral(draft)?;
        let result = forge.open_change_request(repository, &neutral_draft)?;
        published.push(PublishedChangeRequest {
            effect_index: draft.effect_index,
            commit_id: draft.commit_id.clone().ok_or_else(|| {
                changebot_core::Error::InvalidPolicy {
                    field: "publication.commit_id",
                    reason: "prepared draft is missing commit evidence".to_owned(),
                }
            })?,
            branch_name: draft.branch_name.clone(),
            pushed_ref: draft.pushed_ref.clone(),
            changed_file_count: draft.changed_file_count,
            changed_files: draft.changed_files.clone(),
            diff_stat_bytes: draft.diff_stat_bytes,
            result,
        });
    }

    Ok(PreparedPublicationReport {
        status: PreparedPublicationStatus::Published,
        published,
    })
}

fn validate_execution_report_evidence(report: &CommandExecutionReport) -> Result<()> {
    if report.status != CommandExecutionRunStatus::Succeeded {
        return invalid_publication_evidence("execution report did not succeed");
    }
    if report
        .preflight
        .checks
        .iter()
        .any(|check| check.status != crate::commands::PreflightCheckStatus::Pass)
    {
        return invalid_publication_evidence("preflight checks did not all pass");
    }
    let Some(summary) = &report.workspace_summary else {
        return invalid_publication_evidence("missing bounded workspace mutation summary");
    };
    if summary.changed_file_count == 0 || summary.changed_files.is_empty() {
        return invalid_publication_evidence("missing changed-file evidence");
    }
    if summary.diff_stat_bytes == 0 || summary.diff_stat.is_empty() {
        return invalid_publication_evidence("missing diff-stat evidence");
    }
    let Some(commit) = &report.prepared_commit else {
        return invalid_publication_evidence("missing prepared commit evidence");
    };
    validate_text("publication.prepared_commit.commit_id", &commit.commit_id)?;
    validate_text(
        "publication.prepared_commit.branch_name",
        &commit.branch_name,
    )?;
    if commit.committed_file_count == 0 {
        return invalid_publication_evidence("prepared commit has no changed-file evidence");
    }
    if !has_successful_check_evidence(report) {
        return invalid_publication_evidence("missing successful required check evidence");
    }
    if report.change_request_drafts.is_empty() {
        return invalid_publication_evidence("missing prepared ChangeRequest draft evidence");
    }
    Ok(())
}

fn validate_prepared_draft_evidence(
    report: &CommandExecutionReport,
    draft: &PreparedChangeRequestDraft,
) -> Result<()> {
    validate_text("publication.draft.title", &draft.title)?;
    validate_text("publication.draft.body", &draft.body)?;
    validate_text("publication.draft.branch_name", &draft.branch_name)?;
    if draft.changed_file_count == 0 || draft.changed_files.is_empty() {
        return invalid_publication_evidence("prepared draft is missing changed-file evidence");
    }
    if draft.diff_stat_bytes == 0 || draft.diff_stat.is_empty() {
        return invalid_publication_evidence("prepared draft is missing diff-stat evidence");
    }
    let Some(commit_id) = &draft.commit_id else {
        return invalid_publication_evidence("prepared draft is missing commit id");
    };
    validate_text("publication.draft.commit_id", commit_id)?;
    let Some(prepared_branch) = &draft.prepared_branch_name else {
        return invalid_publication_evidence("prepared draft is missing prepared branch evidence");
    };
    if prepared_branch != &draft.branch_name {
        return invalid_publication_evidence("prepared branch does not match draft branch");
    }
    if report
        .prepared_commit
        .as_ref()
        .is_some_and(|commit| commit.commit_id != *commit_id)
    {
        return invalid_publication_evidence("draft commit id does not match prepared commit");
    }
    if let Some(pushed_ref) = &draft.pushed_ref {
        validate_text("publication.draft.pushed_ref", pushed_ref)?;
        if pushed_ref != &format!("refs/heads/{}", draft.branch_name) {
            return invalid_publication_evidence(
                "prepared draft pushed ref does not match draft branch",
            );
        }
        let Some(commit) = report.prepared_commit.as_ref() else {
            return invalid_publication_evidence("missing prepared commit evidence");
        };
        let Some(commit_push) = commit.pushed_ref.as_ref() else {
            return invalid_publication_evidence(
                "prepared draft has pushed ref without commit push evidence",
            );
        };
        if commit_push.ref_name != *pushed_ref || commit_push.commit_id != *commit_id {
            return invalid_publication_evidence(
                "prepared draft pushed ref does not match commit push evidence",
            );
        }
    }
    Ok(())
}

fn has_successful_check_evidence(report: &CommandExecutionReport) -> bool {
    let mut saw_check = false;
    for result in &report.results {
        if result.phase != CommandExecutionPhase::Effect {
            continue;
        }
        if !result.result.description_is_check() {
            continue;
        }
        saw_check = true;
        if result.result.status != CommandExecutionStatus::Succeeded {
            return false;
        }
    }
    saw_check
}

trait CheckDescription {
    fn description_is_check(&self) -> bool;
}

impl CheckDescription for crate::commands::CommandExecutionResult {
    fn description_is_check(&self) -> bool {
        self.command.description.starts_with("run checks on `")
    }
}

fn prepared_draft_to_neutral(draft: &PreparedChangeRequestDraft) -> Result<ChangeRequestDraft> {
    validate_text("publication.draft.title", &draft.title)?;
    validate_text("publication.draft.body", &draft.body)?;
    validate_text("publication.draft.branch_name", &draft.branch_name)?;
    Ok(ChangeRequestDraft {
        title: draft.title.clone(),
        body: draft.body.clone(),
        branch_name: draft.branch_name.clone(),
        mode: draft.mode,
    })
}

fn validate_publication_count(count: usize) -> Result<()> {
    if count > MAX_PUBLICATIONS_PER_REPORT {
        return Err(changebot_core::Error::BoundExceeded {
            field: "publication.change_request_drafts",
            actual: u32::try_from(count).unwrap_or(u32::MAX),
            max: u32::try_from(MAX_PUBLICATIONS_PER_REPORT).unwrap_or(u32::MAX),
        });
    }
    Ok(())
}

fn validate_text(field: &'static str, value: &str) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return Err(changebot_core::Error::InvalidPolicy {
            field,
            reason: "must be non-empty without surrounding whitespace".to_owned(),
        });
    }
    Ok(())
}

fn invalid_publication_evidence<T>(reason: &str) -> Result<T> {
    Err(changebot_core::Error::InvalidPolicy {
        field: "publication.evidence",
        reason: reason.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use changebot_core::{BranchName, ForgeCapabilities, ForgeKind, PublicationMode};

    use super::*;
    use crate::commands::{
        CommandExecutionResult, CommandExecutionRunStatus, ExecutableCommand,
        PhasedCommandExecutionResult, PreflightCheckStatus, PreflightStatus, PreparedGitCommit,
        WorkspaceMutationSummary, WorkspacePreflightCheck, WorkspacePreflightReport,
    };
    use crate::shell::{PatchSeriesResult, ReviewCommentResult, ReviewSubmissionResult};

    struct RecordingForge {
        calls: RefCell<Vec<ChangeRequestDraft>>,
    }

    impl RecordingForge {
        const fn new() -> Self {
            Self {
                calls: RefCell::new(Vec::new()),
            }
        }
    }

    impl ForgeClient for RecordingForge {
        fn capabilities(&self, _repository: &RepositoryRef) -> Result<ForgeCapabilities> {
            Ok(ForgeCapabilities::full_review_forge())
        }

        fn open_change_request(
            &self,
            _repository: &RepositoryRef,
            draft: &ChangeRequestDraft,
        ) -> Result<ChangeRequestResult> {
            self.calls.borrow_mut().push(draft.clone());
            Ok(ChangeRequestResult {
                id: "42".to_owned(),
                url: "https://forge.example/acme/project/pulls/42".to_owned(),
                is_draft: draft.mode == PublicationMode::DraftChangeRequest,
            })
        }

        fn publish_patch_series(
            &self,
            _repository: &RepositoryRef,
            _branch_name: &str,
            _updates: &[changebot_core::UpdateCandidate],
        ) -> Result<PatchSeriesResult> {
            unreachable!("not used by publication tests")
        }

        fn post_review_comment(
            &self,
            _repository: &RepositoryRef,
            _comment: &changebot_core::ReviewCommentDraft,
        ) -> Result<ReviewCommentResult> {
            unreachable!("not used by publication tests")
        }

        fn submit_review(
            &self,
            _repository: &RepositoryRef,
            _summary: &changebot_core::ReviewSummaryDraft,
        ) -> Result<ReviewSubmissionResult> {
            unreachable!("not used by publication tests")
        }

        fn publish_review_patch(
            &self,
            _repository: &RepositoryRef,
            _patch: &changebot_core::ReviewPatchDraft,
        ) -> Result<PatchSeriesResult> {
            unreachable!("not used by publication tests")
        }
    }

    fn repository() -> RepositoryRef {
        RepositoryRef {
            forge: ForgeKind::Forgejo,
            owner: "acme".to_owned(),
            name: "project".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        }
    }

    fn command(description: &str) -> ExecutableCommand {
        ExecutableCommand {
            program: "sh".to_owned(),
            args: vec!["-c".to_owned(), "true".to_owned()],
            working_directory: "/tmp/changebot-test".to_owned(),
            description: description.to_owned(),
            mutates_workspace: false,
        }
    }

    fn successful_report() -> CommandExecutionReport {
        CommandExecutionReport {
            status: CommandExecutionRunStatus::Succeeded,
            preflight: WorkspacePreflightReport {
                status: PreflightStatus::Ready,
                root: "/tmp/changebot-test".to_owned(),
                command_count: 3,
                mutating_command_count: 1,
                checks: vec![WorkspacePreflightCheck {
                    name: "git_available".to_owned(),
                    status: PreflightCheckStatus::Pass,
                    detail: "git found".to_owned(),
                }],
            },
            results: vec![PhasedCommandExecutionResult {
                phase: CommandExecutionPhase::Effect,
                effect_index: Some(1),
                result: CommandExecutionResult {
                    command: command("run checks on `changebot/update`"),
                    status: CommandExecutionStatus::Succeeded,
                    exit_code: Some(0),
                    stdout_bytes: 0,
                    stderr_bytes: 0,
                    stdout: String::new(),
                    stderr: String::new(),
                },
            }],
            workspace_summary: Some(WorkspaceMutationSummary {
                root: "/tmp/changebot-test".to_owned(),
                changed_file_count: 1,
                changed_files: vec!["Cargo.lock".to_owned()],
                diff_stat: "Cargo.lock | 2 +-".to_owned(),
                diff_stat_bytes: 18,
            }),
            prepared_commit: Some(PreparedGitCommit {
                branch_name: "changebot/update".to_owned(),
                commit_id: "abc123".to_owned(),
                subject: "Update serde".to_owned(),
                committed_file_count: 1,
                pushed_ref: None,
            }),
            change_request_drafts: vec![PreparedChangeRequestDraft {
                effect_index: 2,
                title: "Update serde".to_owned(),
                body: "Prepared by guarded execution.".to_owned(),
                branch_name: "changebot/update".to_owned(),
                mode: PublicationMode::DraftChangeRequest,
                changed_file_count: 1,
                changed_files: vec!["Cargo.lock".to_owned()],
                diff_stat: "Cargo.lock | 2 +-".to_owned(),
                diff_stat_bytes: 18,
                commit_id: Some("abc123".to_owned()),
                prepared_branch_name: Some("changebot/update".to_owned()),
                pushed_ref: None,
            }],
        }
    }

    #[test]
    fn publishes_prepared_draft_after_evidence() -> core::result::Result<(), String> {
        let forge = RecordingForge::new();
        let report = publish_prepared_change_requests(&repository(), &successful_report(), &forge)
            .map_err(|error| error.to_string())?;

        assert_eq!(report.status, PreparedPublicationStatus::Published);
        assert_eq!(report.published.len(), 1);
        let published = report
            .published
            .first()
            .ok_or_else(|| "expected published change request".to_owned())?;
        assert_eq!(published.commit_id, "abc123");
        assert_eq!(forge.calls.borrow().len(), 1);
        let calls = forge.calls.borrow();
        let call = calls
            .first()
            .ok_or_else(|| "expected forge call".to_owned())?;
        assert_eq!(call.branch_name, "changebot/update");
        Ok(())
    }

    #[test]
    fn missing_commit_evidence_blocks_without_forge_call() -> core::result::Result<(), String> {
        let mut report = successful_report();
        report.prepared_commit = None;
        let draft = report
            .change_request_drafts
            .first_mut()
            .ok_or_else(|| "expected prepared draft".to_owned())?;
        draft.commit_id = None;
        let forge = RecordingForge::new();

        let error = publish_prepared_change_requests(&repository(), &report, &forge)
            .err()
            .ok_or_else(|| "expected blocked publication".to_owned())?;

        assert_eq!(forge.calls.borrow().len(), 0);
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication.evidence",
                reason: "missing prepared commit evidence".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn missing_check_evidence_blocks_without_forge_call() -> core::result::Result<(), String> {
        let mut report = successful_report();
        report.results.clear();
        let forge = RecordingForge::new();

        let error = publish_prepared_change_requests(&repository(), &report, &forge)
            .err()
            .ok_or_else(|| "expected blocked publication".to_owned())?;

        assert_eq!(forge.calls.borrow().len(), 0);
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication.evidence",
                reason: "missing successful required check evidence".to_owned(),
            }
        );
        Ok(())
    }
}
