use changebot_core::{
    HermesRequest, ManifestObservation, RepositoryRef, Result, ReviewFinding,
    RiskAssessmentResponse, RiskLevel, UpdateCandidate,
};

use crate::shell::{
    BranchWriteResult, CheckRunResult, CheckRunner, GitClient, HermesClient, HermesResponse,
    HumanEscalationSink, PackageDiscoveryClient,
};

pub struct NoopGitClient;
pub struct NoopPackageDiscoveryClient;
pub struct NoopCheckRunner;
pub struct NoopHermesClient;
pub struct NoopEscalationSink;

impl GitClient for NoopGitClient {
    fn write_update_branch(
        &self,
        _repository: &RepositoryRef,
        branch_name: &str,
        _updates: &[UpdateCandidate],
    ) -> Result<BranchWriteResult> {
        Ok(BranchWriteResult {
            branch_name: branch_name.to_owned(),
            commit_id: "noop-commit".to_owned(),
            changed_files: Vec::new(),
        })
    }
}

impl PackageDiscoveryClient for NoopPackageDiscoveryClient {
    fn discover_manifests(&self, _repository: &RepositoryRef) -> Result<Vec<ManifestObservation>> {
        Ok(Vec::new())
    }
}

impl CheckRunner for NoopCheckRunner {
    fn run_checks(
        &self,
        _repository: &RepositoryRef,
        _branch_name: &str,
    ) -> Result<Vec<CheckRunResult>> {
        Ok(Vec::new())
    }
}

impl HermesClient for NoopHermesClient {
    fn ask(&self, request: &HermesRequest) -> Result<HermesResponse> {
        Ok(HermesResponse {
            raw_response: request.prompt.clone(),
            validated_summary: "noop hermes response".to_owned(),
            typed_response: changebot_core::HermesResponse::RiskAssessment(
                RiskAssessmentResponse {
                    risk: RiskLevel::Low,
                    summary: "noop hermes response".to_owned(),
                    requires_human: false,
                    evidence: vec!["noop".to_owned()],
                },
            ),
        })
    }
}

impl HumanEscalationSink for NoopEscalationSink {
    fn escalate(
        &self,
        _repository: &RepositoryRef,
        _reason: &str,
        _updates: &[UpdateCandidate],
    ) -> Result<()> {
        Ok(())
    }

    fn escalate_review(
        &self,
        _repository: &RepositoryRef,
        _reason: &str,
        _findings: &[ReviewFinding],
    ) -> Result<()> {
        Ok(())
    }
}
