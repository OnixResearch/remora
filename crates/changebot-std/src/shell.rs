use changebot_core::{
    ChangeRequestDraft, Effect, ForgeCapabilities, HermesRequest,
    HermesResponse as TypedHermesResponse, ManifestObservation, RepositoryRef, Result,
    ReviewCommentDraft, ReviewFinding, ReviewPatchDraft, ReviewSummaryDraft, UpdateCandidate,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchWriteResult {
    pub branch_name: String,
    pub commit_id: String,
    pub changed_files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRunResult {
    pub command: String,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ChangeRequestResult {
    pub id: String,
    pub url: String,
    pub is_draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchSeriesResult {
    pub artifact_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewCommentPublicationChannel {
    Inline,
    IssueThread,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReviewCommentResult {
    pub id: String,
    pub url: String,
    pub channel: ReviewCommentPublicationChannel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewSubmissionResult {
    pub id: String,
    pub url: String,
    pub finding_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasoningResponse {
    pub raw_response: String,
    pub validated_summary: String,
    pub typed_response: TypedHermesResponse,
}

pub trait GitClient {
    fn write_update_branch(
        &self,
        repository: &RepositoryRef,
        branch_name: &str,
        updates: &[UpdateCandidate],
    ) -> Result<BranchWriteResult>;
}

pub trait ForgeClient {
    fn capabilities(&self, repository: &RepositoryRef) -> Result<ForgeCapabilities>;

    fn open_change_request(
        &self,
        repository: &RepositoryRef,
        draft: &ChangeRequestDraft,
    ) -> Result<ChangeRequestResult>;

    fn publish_patch_series(
        &self,
        repository: &RepositoryRef,
        branch_name: &str,
        updates: &[UpdateCandidate],
    ) -> Result<PatchSeriesResult>;

    fn post_review_comment(
        &self,
        repository: &RepositoryRef,
        comment: &ReviewCommentDraft,
    ) -> Result<ReviewCommentResult>;

    fn submit_review(
        &self,
        repository: &RepositoryRef,
        summary: &ReviewSummaryDraft,
    ) -> Result<ReviewSubmissionResult>;

    fn publish_review_patch(
        &self,
        repository: &RepositoryRef,
        patch: &ReviewPatchDraft,
    ) -> Result<PatchSeriesResult>;
}

pub trait PackageDiscoveryClient {
    fn discover_manifests(&self, repository: &RepositoryRef) -> Result<Vec<ManifestObservation>>;
}

pub trait CheckRunner {
    fn run_checks(
        &self,
        repository: &RepositoryRef,
        branch_name: &str,
    ) -> Result<Vec<CheckRunResult>>;
}

pub trait ReasoningClient {
    fn ask(&self, request: &HermesRequest) -> Result<ReasoningResponse>;
}

pub trait HumanEscalationSink {
    fn escalate(
        &self,
        repository: &RepositoryRef,
        reason: &str,
        updates: &[UpdateCandidate],
    ) -> Result<()>;

    fn escalate_review(
        &self,
        repository: &RepositoryRef,
        reason: &str,
        findings: &[ReviewFinding],
    ) -> Result<()>;
}

pub struct ShellClients<'a> {
    pub git: &'a dyn GitClient,
    pub forge: &'a dyn ForgeClient,
    pub packages: &'a dyn PackageDiscoveryClient,
    pub checks: &'a dyn CheckRunner,
    pub reasoning: &'a dyn ReasoningClient,
    pub escalation: &'a dyn HumanEscalationSink,
}

pub fn interpret_effects(
    repository: &RepositoryRef,
    effects: &[Effect],
    clients: &ShellClients<'_>,
) -> Result<Vec<ShellObservation>> {
    let mut observations = Vec::with_capacity(effects.len());
    for effect in effects {
        let observation = interpret_effect(repository, effect, clients)?;
        observations.push(observation);
    }
    Ok(observations)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellObservation {
    BranchWritten(BranchWriteResult),
    ChecksRun(Vec<CheckRunResult>),
    ChangeRequestOpened(ChangeRequestResult),
    PatchSeriesProduced(PatchSeriesResult),
    ReviewCommentPosted(ReviewCommentResult),
    ReviewSubmitted(ReviewSubmissionResult),
    ReasoningAnswered(ReasoningResponse),
    HumanEscalated,
    ReviewEscalated,
}

fn interpret_effect(
    repository: &RepositoryRef,
    effect: &Effect,
    clients: &ShellClients<'_>,
) -> Result<ShellObservation> {
    match effect {
        Effect::WriteUpdateBranch {
            branch_name,
            updates,
        } => {
            let result = clients
                .git
                .write_update_branch(repository, branch_name, updates)?;
            Ok(ShellObservation::BranchWritten(result))
        }
        Effect::RunChecks {
            branch_name,
            checks: _,
        } => {
            let result = clients.checks.run_checks(repository, branch_name)?;
            Ok(ShellObservation::ChecksRun(result))
        }
        Effect::OpenChangeRequest { draft } => {
            let result = clients.forge.open_change_request(repository, draft)?;
            Ok(ShellObservation::ChangeRequestOpened(result))
        }
        Effect::ProducePatchSeries {
            branch_name,
            updates,
        } => {
            let result = clients
                .forge
                .publish_patch_series(repository, branch_name, updates)?;
            Ok(ShellObservation::PatchSeriesProduced(result))
        }
        Effect::AskHermes { request } => {
            let result = clients.reasoning.ask(request)?;
            Ok(ShellObservation::ReasoningAnswered(result))
        }
        Effect::EscalateForHumanReview { reason, updates } => {
            clients.escalation.escalate(repository, reason, updates)?;
            Ok(ShellObservation::HumanEscalated)
        }
        Effect::PostReviewComment { comment } => {
            let result = clients.forge.post_review_comment(repository, comment)?;
            Ok(ShellObservation::ReviewCommentPosted(result))
        }
        Effect::SubmitReview { summary } => {
            let result = clients.forge.submit_review(repository, summary)?;
            Ok(ShellObservation::ReviewSubmitted(result))
        }
        Effect::ProduceReviewPatch { patch } => {
            let result = clients.forge.publish_review_patch(repository, patch)?;
            Ok(ShellObservation::PatchSeriesProduced(result))
        }
        Effect::EscalateReview { reason, findings } => {
            clients
                .escalation
                .escalate_review(repository, reason, findings)?;
            Ok(ShellObservation::ReviewEscalated)
        }
    }
}
