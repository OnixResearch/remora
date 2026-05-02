use depbot_core::{
    ChangeRequestDraft, Effect, ForgeCapabilities, HermesRequest, ManifestObservation,
    RepositoryRef, Result, UpdateCandidate,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRequestResult {
    pub id: String,
    pub url: String,
    pub is_draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchSeriesResult {
    pub artifact_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HermesResponse {
    pub raw_response: String,
    pub validated_summary: String,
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

pub trait HermesClient {
    fn ask(&self, request: &HermesRequest) -> Result<HermesResponse>;
}

pub trait HumanEscalationSink {
    fn escalate(
        &self,
        repository: &RepositoryRef,
        reason: &str,
        updates: &[UpdateCandidate],
    ) -> Result<()>;
}

pub struct ShellClients<'a> {
    pub git: &'a dyn GitClient,
    pub forge: &'a dyn ForgeClient,
    pub packages: &'a dyn PackageDiscoveryClient,
    pub checks: &'a dyn CheckRunner,
    pub hermes: &'a dyn HermesClient,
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
    HermesAnswered(HermesResponse),
    HumanEscalated,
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
            let result = clients.hermes.ask(request)?;
            Ok(ShellObservation::HermesAnswered(result))
        }
        Effect::EscalateForHumanReview { reason, updates } => {
            clients.escalation.escalate(repository, reason, updates)?;
            Ok(ShellObservation::HumanEscalated)
        }
    }
}
