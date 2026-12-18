use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use remora_core::{
    BranchName, BudgetDecision, ChangeRequestDraft, CheckCommand, CodeReviewInput, CodeReviewPlan,
    DelegationReceipt, DirtyState, DisposableForgeLaneConfig, DisposableForgeLaneEvidence,
    DisposableForgeLaneMode, DisposableForgeLaneReadinessReport, DisposableForgeLaneStatus, Effect,
    ExternalAnalysisArtifact, ExternalAnalysisBounds,
    ExtractionCandidate, ExtractionExclusionReason, ExtractionRadarBounds, ExtractionRadarReport,
    ForgeCapabilities, ForgeKind, ForgeProviderDescriptor, HermesRequest, OperatorBounds, OperatorStint,
    AnalyzerCatalogArtifact, AnalyzerDescriptor, AnalyzerFinding, AnalyzerSignalKind,
    ChangeRequestRef, FinishingTouchKind, FinishingTouchProposal, FinishingTouchProposalArtifact,
    IssueWorkflowAction, IssueWorkflowActionKind, IssueWorkflowReport, KnowledgeBasePolicyArtifact,
    KnowledgeRule, KnowledgeSource, ParentVerificationStatus, PlanningInput, PostRunReviewSummary,
    ProductSurfaceDescriptor, ProductSurfaceKind, PublicationMode, REVIEW_PRODUCT_SCHEMA_V1,
    ReviewProductBounds, ReviewWalkthroughArtifact, ReviewerLifecycleEntry, ReviewerLifecycleReport,
    ReviewerLifecycleState, RadarCorrelationBounds, RadarCorrelationOverlap, RadarCorrelationPolicy,
    RadarCorrelationReport, ReceiptStatus, RepositoryRef, Result, ReviewCommentDraft,
    ReviewInlineSide, ReviewPatchDraft, ReviewPolicy, ReviewSeverity, ReviewSummaryDraft, RiskLevel,
    RunBounds,
    SideEffectKind, SideEffectReceipt, StintOutcome, TigerstyleAlertStatus, TigerstyleFinding,
    TigerstyleQualityReport, TigerstyleRadarBounds, TigerstyleRolloutProfile,
    TigerstyleThresholdPolicy, UpdateCandidate, UpdateKind, UpdatePolicy, VerifiedCommitReceipt,
    VersionText, plan_code_review_run, plan_update_run,
};
use remora_std::aspen::{
    AspenAdapterConfig, AspenForgeClient, AspenPatchCreateRequest,
    CommandAspenPatchPublisher, CommandAspenPatchPublisherConfig, RecordingAspenPatchPublisher,
};
use remora_std::github::{
    GithubAdapterConfig, GithubForgeClient, GithubTokenSource,
    UreqHttpTransport as GithubUreqHttpTransport,
};
use remora_std::gitlab::{
    GitlabAdapterConfig, GitlabForgeClient, GitlabTokenSource,
    UreqHttpTransport as GitlabUreqHttpTransport,
};
use remora_std::{
    CargoDiscoveryLimits, CargoManifestDiscovery, ChangeRequestResult, CommandExecutionPlan,
    CommandExecutionReport, CommandRunnerLimits, ExecutablePlanLimits, NixFlakeDiscovery,
    NixFlakeDiscoveryLimits,
    ExternalAnalysisAdapterDescriptor, ExternalAnalysisArtifactSource,
    ExternalAnalysisArtifactsConfig, ExternalAnalysisArtifactsReport, ExternalAnalysisCount,
    ForgeClient, ForgejoAdapterConfig, ForgejoForgeClient, ForgejoTokenSource, GitPushRequest,
    GitWorktreeIsolationRequest, InMemoryForgeClient, PatchSeriesResult, PreparedPublicationReport,
    RadarCorrelationArtifactsConfig, ReasoningCliClient, ReasoningCliConfig, ReasoningCliProfile,
    ReasoningAttemptEvidence, ReasoningCommandRunner, ReasoningEnvVar, ReviewCommentPublicationChannel,
    ReviewCommentResult, ReviewSubmissionResult, StdReasoningCommandRunner,
    TigerstyleFindingsArtifactSource, TigerstyleScannerConfig,
    UreqHttpTransport, build_command_execution_plan, build_isolated_git_worktree_execution_plan,
    build_isolated_git_worktree_execution_plan_with_push, build_radar_correlation_from_artifacts,
    execute_command_execution_plan, import_external_analysis_artifacts,
    publish_prepared_change_requests, read_extraction_scanner_report,
    read_tigerstyle_fixture_report, run_tigerstyle_scanner,
};
use serde::{Deserialize, Serialize};

const MAX_CLI_ARGS: usize = 32;
const MAX_INPUT_FILE_BYTES: u64 = 512 * 1024;
const MAX_OUTPUT_FILE_BYTES: usize = 512 * 1024;
const MAX_REVIEW_SCHEDULE_FAIL_ON_SELECTORS: usize = 8;
const DOGFOOD_EXPECTED_REASONING_PROVIDER: &str = "openai-codex";
const DOGFOOD_EXPECTED_REASONING_MODEL: &str = "openai-codex/gpt-5.3-codex";
const DOGFOOD_EXPECTED_REASONING_FALLBACK: &str = "qwen36-local";
const REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE: &str = "review-schedule-pre-run-failure.json";
const REVIEW_SCHEDULE_LAST_STATUS_FILE: &str = "review-schedule-last-status.json";
const OPERATOR_STINT_FILE: &str = "operator-stint.json";
const REPO_RESUME_FILE: &str = "repo-resume.json";
const VERIFICATION_RECEIPTS_FILE: &str = "verification-receipts.json";
const DELEGATION_RECEIPTS_FILE: &str = "delegation-receipts.json";
const POST_RUN_REVIEW_FILE: &str = "post-run-review.json";
const MAX_PIPELINE_RESUME_DEPENDENCY_ENTRIES: usize = 4096;
const REVIEW_PRODUCT_TEMPLATE_PATH: &str = "config/remora/review-product-template.ncl";
const REVIEW_PRODUCT_TEMPLATE_SCHEMA_VERSION: &str = "remora.review-product-template.v1";
const REVIEW_PRODUCT_TEMPLATE_ID: &str = "remora-default-review-product-template";
const REVIEW_PRODUCT_TEMPLATE_ARTIFACT_COUNT: u32 = 8;
const PIPELINE_TEMPLATE_PATH: &str = "config/remora/pipeline-default.ncl";
const PIPELINE_TEMPLATE_SCHEMA_VERSION: &str = "remora.nickel-pipeline.v1";
const PIPELINE_TEMPLATE_ID: &str = "remora-default-pipeline-template";
const PIPELINE_TEMPLATE_STAGE_COUNT: u32 = 4;
const DASHBOARD_CONTRACTS_PATH: &str = "config/remora/dashboard-contracts.ncl";
const DASHBOARD_CONTRACTS_SCHEMA_VERSION: &str = "remora.dashboard-contracts.v1";
const DASHBOARD_CONTRACTS_ID: &str = "remora-default-dashboard-contracts";
const DASHBOARD_CONTRACTS_COUNT: u32 = 9;
const CONTRACT_AUTHORITY_OWNER_NICKEL: &str = "nickel";
const CONTRACT_AUTHORITY_MODE_NICKEL_ONLY: &str = "nickel-only";
const CONTRACT_AUTHORITY_JSON_SCHEMA: &str = "json-schema";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliReport {
    pub command: String,
    pub status: String,
    pub details: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ScanReport {
    command: String,
    root: String,
    manifest_count: u32,
    manifests: Vec<remora_core::ManifestObservation>,
    update_candidate_count: u32,
    update_candidates: Vec<UpdateCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PlanInputFile {
    repository: RepositoryRef,
    candidates: Vec<UpdateCandidate>,
    policy: Option<UpdatePolicy>,
    forge_capabilities: Option<ForgeCapabilities>,
    observed_at_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ApplyReport {
    command: String,
    mode: String,
    effect_count: u32,
    effects: Vec<Effect>,
    execution_plan: CommandExecutionPlan,
    execution_report: Option<CommandExecutionReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PublishReport {
    command: String,
    mode: String,
    provider: ProviderKind,
    repository: RepositoryRef,
    publication: PreparedPublicationReport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DisposableForgeDogfoodReport {
    command: String,
    mode: String,
    status: String,
    state_dir: String,
    provider_readiness_path: String,
    final_status_path: String,
    publication_result_path: Option<String>,
    publication_block_path: Option<String>,
    readiness: DisposableForgeLaneReadinessReport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AspenPatchDryRunInput {
    repository: RepositoryRef,
    draft: ChangeRequestDraft,
    config: AspenAdapterConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AspenPatchDryRunReport {
    command: String,
    mode: String,
    status: String,
    request_path: String,
    result_path: String,
    request: AspenPatchCreateRequest,
    result: ChangeRequestResult,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DisposableForgeReceipt {
    command: String,
    status: String,
    detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DisposableForgeFinalStatus {
    command: String,
    mode: String,
    status: String,
    block_reasons: Vec<String>,
    receipts: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReasoningAskReport {
    command: String,
    mode: String,
    purpose: remora_core::HermesPurpose,
    status: String,
    raw_response: Option<String>,
    validated_summary: Option<String>,
    typed_response: Option<remora_core::HermesResponse>,
    attempts: Vec<ReasoningAttemptEvidence>,
    accepted_attempt_index: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReasoningRequestArtifact {
    effect_index: u32,
    request: HermesRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReasoningRequestsArtifact {
    command: String,
    request_count: u32,
    requests: Vec<ReasoningRequestArtifact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReasoningStageReport {
    command: String,
    mode: String,
    request_count: u32,
    reports: Vec<ReasoningAskReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewProductArtifactPaths {
    product_surfaces_path: String,
    knowledge_base_path: String,
    walkthrough_path: String,
    reviewer_lifecycle_path: String,
    finishing_touches_path: String,
    analyzer_catalog_path: String,
    issue_workflow_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewProductReport {
    command: String,
    status: String,
    schema_version: String,
    input_source: String,
    state_dir: String,
    artifact_count: u32,
    surface_count: u32,
    paths: ReviewProductArtifactPaths,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewProductTemplateReport {
    command: String,
    status: String,
    schema_version: String,
    template_id: String,
    template_path: String,
    artifact_count: u32,
    manifest_field: String,
    nickel_export_command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewProductSummaryReport {
    command: String,
    status: String,
    schema_version: String,
    state_dir: String,
    review_product_report_path: String,
    input_source: String,
    artifact_count: u32,
    surface_count: u32,
    declared_artifact_count: u32,
    present_artifact_count: u32,
    missing_artifact_count: u32,
    missing_artifact_paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OrchestrationReport {
    command: String,
    mode: String,
    state_dir: String,
    scan_report_path: Option<String>,
    plan_path: String,
    hermes_requests_path: Option<String>,
    hermes_report_path: Option<String>,
    apply_report_path: String,
    publish_report_path: Option<String>,
    stage_count: u32,
    stages: Vec<OrchestrationStageReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewOrchestrationReport {
    command: String,
    input_source: String,
    state_dir: String,
    review_input_path: String,
    inline_anchor_coverage_path: String,
    review_report_path: String,
    review_dashboard_path: String,
    review_product_report_path: String,
    review_product_template_path: Option<String>,
    hermes_requests_path: String,
    hermes_report_path: Option<String>,
    publish_report_path: Option<String>,
    stage_count: u32,
    stages: Vec<OrchestrationStageReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExtractionRadarConfigFile {
    scanner_output_path: String,
    bounds: Option<ExtractionRadarBounds>,
    #[serde(default)]
    reasoning_bounds: Option<RunBounds>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExtractionRadarInputArtifact {
    command: String,
    scanner_output_path: String,
    backend: String,
    bounds: ExtractionRadarBounds,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExtractionCandidatesArtifact {
    schema_version: String,
    command: String,
    candidate_count: u32,
    excluded_count: u32,
    candidates: Vec<ExtractionCandidate>,
    excluded_candidates: Vec<ExtractionCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExtractionRadarDashboard {
    command: String,
    backend: String,
    candidate_count: u32,
    high_confidence_extraction_count: u32,
    repo_spread: u32,
    excluded_cluster_counts: Vec<ExtractionExclusionCount>,
    source_artifact_paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExtractionExclusionCount {
    reason: ExtractionExclusionReason,
    count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExtractionRadarOrchestrationReport {
    command: String,
    mode: String,
    state_dir: String,
    input_artifact_path: String,
    candidates_artifact_path: String,
    report_artifact_path: String,
    dashboard_artifact_path: String,
    reasoning_requests_path: Option<String>,
    reasoning_report_path: Option<String>,
    stage_count: u32,
    stages: Vec<OrchestrationStageReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TigerstyleRadarConfigFile {
    repository_root: String,
    #[serde(default)]
    fixture_path: Option<String>,
    #[serde(default)]
    command_args: Option<Vec<String>>,
    #[serde(default)]
    tool_version: Option<String>,
    #[serde(default)]
    policy: Option<TigerstyleThresholdPolicy>,
    #[serde(default)]
    bounds: Option<TigerstyleRadarBounds>,
    #[serde(default)]
    reasoning_bounds: Option<RunBounds>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TigerstyleRadarInputArtifact {
    command: String,
    repository_root: String,
    fixture_path: Option<String>,
    backend: String,
    command_args: Vec<String>,
    tool_version: Option<String>,
    policy: TigerstyleThresholdPolicy,
    bounds: TigerstyleRadarBounds,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TigerstyleFindingsArtifact {
    schema_version: String,
    command: String,
    finding_count: u32,
    findings: Vec<TigerstyleFinding>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TigerstyleRadarDashboard {
    command: String,
    backend: String,
    alert_status: TigerstyleAlertStatus,
    finding_count: u32,
    error_count: u32,
    warning_count: u32,
    file_count: u32,
    crate_count: u32,
    truncated: bool,
    source_artifact_paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TigerstyleRadarOrchestrationReport {
    command: String,
    mode: String,
    state_dir: String,
    input_artifact_path: String,
    findings_artifact_path: String,
    report_artifact_path: String,
    dashboard_artifact_path: String,
    reasoning_requests_path: Option<String>,
    reasoning_report_path: Option<String>,
    stage_count: u32,
    stages: Vec<OrchestrationStageReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TigerstyleRadarSampleReport {
    command: String,
    mode: String,
    output_path: Option<String>,
    sample: TigerstyleRadarConfigFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RadarCorrelateConfigFile {
    extraction_candidates_path: String,
    tigerstyle_findings: Vec<RadarCorrelateTigerstyleSourceConfig>,
    #[serde(default)]
    external_analysis: Vec<RadarCorrelateExternalAnalysisSourceConfig>,
    #[serde(default)]
    external_analysis_bounds: Option<ExternalAnalysisBounds>,
    #[serde(default)]
    policy: Option<RadarCorrelationPolicy>,
    #[serde(default)]
    bounds: Option<RadarCorrelationBounds>,
    #[serde(default)]
    reasoning_bounds: Option<RunBounds>,
    #[serde(default)]
    max_artifact_bytes: Option<u32>,
    #[serde(default)]
    max_dashboard_candidate_ids: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RadarCorrelateTigerstyleSourceConfig {
    repository_id: String,
    path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RadarCorrelateExternalAnalysisSourceConfig {
    path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RadarCorrelateSampleReport {
    command: String,
    mode: String,
    output_path: Option<String>,
    sample: RadarCorrelateConfigFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RadarCorrelationOverlapsArtifact {
    command: String,
    overlap_count: u32,
    overlaps: Vec<RadarCorrelationOverlap>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RadarCorrelationOrchestrationReport {
    command: String,
    mode: String,
    state_dir: String,
    input_artifact_path: String,
    overlaps_artifact_path: String,
    report_artifact_path: String,
    dashboard_artifact_path: String,
    reasoning_requests_path: Option<String>,
    reasoning_report_path: Option<String>,
    stage_count: u32,
    stages: Vec<OrchestrationStageReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExternalAnalysisConfigFile {
    artifact_paths: Vec<String>,
    #[serde(default)]
    adapters: Vec<ExternalAnalysisAdapterDescriptor>,
    #[serde(default)]
    bounds: Option<ExternalAnalysisBounds>,
    #[serde(default)]
    max_artifact_bytes: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExternalAnalysisInputArtifact {
    command: String,
    artifact_paths: Vec<String>,
    adapter_registry_count: u32,
    adapters: Vec<ExternalAnalysisAdapterDescriptor>,
    bounds: ExternalAnalysisBounds,
    max_artifact_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExternalAnalysisOrchestrationReport {
    command: String,
    mode: String,
    state_dir: String,
    input_artifact_path: String,
    report_artifact_path: String,
    accepted_count: u32,
    rejected_count: u32,
    truncated_count: u32,
    unsupported_count: u32,
    observation_count: u32,
    diagnostic_count: u32,
    source_artifact_count: u32,
    adapter_registry_count: u32,
    adapter_tool_kind_counts: Vec<ExternalAnalysisCount>,
    advisory_labels: Vec<ExternalAnalysisCount>,
    rejection_diagnostic_count: u32,
    stage_count: u32,
    stages: Vec<OrchestrationStageReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct VericoderTrajectoryWrapperReport {
    command: String,
    mode: String,
    status: String,
    trajectory_path: String,
    output_path: String,
    artifact_id: String,
    observation_count: u32,
    source_artifact_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct VericoderTrajectoryRecord {
    schema_version: String,
    id: String,
    #[serde(default)]
    status: Option<String>,
    original_candidate: VericoderOriginalCandidate,
    oracle_outcome: VericoderOracleOutcome,
    #[serde(default)]
    final_contract: Option<VericoderFinalContract>,
    #[serde(default)]
    index: Option<VericoderTrajectoryIndex>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct VericoderOriginalCandidate {
    id: String,
    source: VericoderSourceRef,
    span: VericoderSpan,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct VericoderSourceRef {
    path: String,
    sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
struct VericoderSpan {
    line_start: u32,
    line_end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct VericoderOracleOutcome {
    kind: String,
    exit_status: i32,
    sha256: String,
    #[serde(default)]
    transcript: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct VericoderFinalContract {
    #[serde(default)]
    family: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct VericoderTrajectoryIndex {
    #[serde(default)]
    local_record_path: Option<String>,
    #[serde(default)]
    proof_family: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ConfigLintReport {
    command: String,
    mode: String,
    input_path: String,
    kind: String,
    status: String,
    diagnostic_count: u32,
    diagnostics: Vec<ConfigLintDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ConfigLintDiagnostic {
    code: String,
    severity: String,
    field: String,
    artifact_role: Option<String>,
    path: Option<String>,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ContractAuthority {
    owner: String,
    mode: String,
    #[serde(default)]
    policy: String,
    #[serde(default)]
    prohibited_parallel_formats: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PipelineContractsReport {
    command: String,
    status: String,
    schema_version: String,
    template_id: String,
    template_path: String,
    manifest_field: String,
    nickel_export_command: String,
    stage_count: u32,
    contract_authority: ContractAuthority,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DashboardContractEntry {
    role: String,
    artifact_path: String,
    schema_version: String,
    producer_command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DashboardContractsReport {
    command: String,
    status: String,
    schema_version: String,
    contract_set_id: String,
    manifest_path: String,
    manifest_field: String,
    nickel_export_command: String,
    dashboard_contract_count: u32,
    contract_authority: ContractAuthority,
    dashboard_contracts: Vec<DashboardContractEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PipelineLintReport {
    command: String,
    mode: String,
    manifest_path: String,
    status: String,
    stage_count: u32,
    diagnostic_count: u32,
    stages: Vec<ConfigLintReport>,
    diagnostics: Vec<ConfigLintDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PipelineRunReport {
    command: String,
    mode: String,
    manifest_path: String,
    status: String,
    lint_report: Option<PipelineLintReport>,
    stage_count: u32,
    skipped_stage_count: u32,
    diagnostic_count: u32,
    stages: Vec<PipelineRunStageReport>,
    diagnostics: Vec<ConfigLintDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PipelineRunStageReport {
    kind: String,
    config_path: String,
    state_dir: String,
    status: String,
    report_path: Option<String>,
    diagnostic_count: u32,
    diagnostics: Vec<ConfigLintDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PipelineRunSummary {
    command: String,
    mode: String,
    input_path: String,
    source_command: String,
    source_status: String,
    manifest_path: String,
    stage_count: u32,
    skipped_stage_count: u32,
    failed_stage_count: u32,
    diagnostic_count: u32,
    stages: Vec<PipelineRunStageSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PipelineRunStageSummary {
    kind: String,
    status: String,
    config_path: String,
    report_path: Option<String>,
    diagnostic_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifLog {
    #[serde(rename = "$schema")]
    schema: String,
    version: String,
    runs: Vec<SarifRun>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRun {
    tool: SarifTool,
    results: Vec<SarifResult>,
    properties: SarifRunProperties,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifTool {
    driver: SarifDriver,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifDriver {
    name: String,
    information_uri: String,
    rules: Vec<SarifRule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRule {
    id: String,
    name: String,
    short_description: SarifMessage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifResult {
    rule_id: String,
    level: String,
    message: SarifMessage,
    locations: Vec<SarifLocation>,
    properties: SarifResultProperties,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifMessage {
    text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifLocation {
    physical_location: SarifPhysicalLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifPhysicalLocation {
    artifact_location: SarifArtifactLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifArtifactLocation {
    uri: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifResultProperties {
    field: String,
    severity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    artifact_role: Option<String>,
    source_command: String,
    source_status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRunProperties {
    command: String,
    input_path: String,
    source_status: String,
    diagnostic_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct PipelineLintManifest {
    schema_version: String,
    contract_authority: ContractAuthority,
    config_exports: Vec<PipelineLintManifestExport>,
    lint_order: Vec<String>,
    #[serde(default)]
    state_dir: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct PipelineLintManifestExport {
    kind: String,
    field: String,
    path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConfigLintKind {
    ExtractionRadar,
    TigerstyleRadar,
    ExternalAnalysis,
    RadarCorrelate,
    ReviewSchedule,
    ForgeProvider,
}

impl ConfigLintKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::ExtractionRadar => "extraction-radar",
            Self::TigerstyleRadar => "tigerstyle-radar",
            Self::ExternalAnalysis => "external-analysis",
            Self::RadarCorrelate => "radar-correlate",
            Self::ReviewSchedule => "review-schedule",
            Self::ForgeProvider => "forge-provider",
        }
    }

    fn nickel_field(self) -> &'static str {
        match self {
            Self::ExtractionRadar => "configs.extraction_radar",
            Self::TigerstyleRadar => "configs.tigerstyle_radar",
            Self::ExternalAnalysis => "configs.external_analysis",
            Self::RadarCorrelate => "configs.radar_correlate",
            Self::ReviewSchedule => "configs.review_schedule",
            Self::ForgeProvider => "configs.forge_provider",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RadarDemoReport {
    command: String,
    mode: String,
    output_dir: String,
    external_source: String,
    fixture_paths: Vec<String>,
    config_paths: Vec<String>,
    state_dirs: Vec<String>,
    run_commands: Vec<String>,
    run_reports: Vec<RadarDemoRunReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RadarDemoRunReport {
    command: String,
    state_dir: String,
    report_path: String,
}

struct RadarDemoPipelinePaths<'a> {
    extraction_config_path: &'a Path,
    tigerstyle_config_path: &'a Path,
    external_config_path: &'a Path,
    radar_config_path: &'a Path,
    state_dir: &'a Path,
    vericoder_trajectory_path: &'a Path,
    external_artifact_path: &'a Path,
    vericoder_wrap_report_path: &'a Path,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RadarDemoExternalSource {
    Normalized,
    VericoderWrapper,
}

impl RadarDemoExternalSource {
    fn from_options(options: &ParsedOptions<'_>) -> Result<Self> {
        match options
            .string_value("--external-source")
            .unwrap_or("normalized")
        {
            "normalized" => Ok(Self::Normalized),
            "vericoder-wrapper" => Ok(Self::VericoderWrapper),
            value => invalid_policy(
                "radar_demo.external_source",
                format!("unsupported external source `{value}`"),
            ),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Normalized => "normalized",
            Self::VericoderWrapper => "vericoder-wrapper",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewDashboardReport {
    command: String,
    repository: RepositoryRef,
    change_request_id: String,
    review_report_path: String,
    inline_anchor_coverage_path: String,
    publish_report_path: Option<String>,
    finding_count: u32,
    effect_count: u32,
    escalation_note_count: u32,
    escalation_reason_code_counts: Vec<ReviewEscalationReasonCodeCount>,
    total_anchor_count: u32,
    left_anchor_count: u32,
    right_anchor_count: u32,
    files_with_anchors: u32,
    posted_comment_count: u32,
    routing_reason_code_counts: Vec<ReviewCommentRoutingReasonCodeCount>,
    reasoning_attempt_count: u32,
    reasoning_fallback_attempt_count: u32,
    reasoning_accepted_attempt_index: Option<u32>,
    reasoning_accepted_fallback: bool,
    reasoning_attempts: Vec<ReasoningAttemptEvidence>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReasoningProfileCount {
    profile: String,
    count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewFetchReport {
    command: String,
    status: String,
    review_input_path: String,
    inline_anchor_coverage_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct InlineAnchorCoverageReport {
    command: String,
    provider: ForgeKind,
    repository: RepositoryRef,
    change_request_id: String,
    file_count: u32,
    files_with_anchors: u32,
    total_anchor_count: u32,
    left_anchor_count: u32,
    right_anchor_count: u32,
    files: Vec<InlineAnchorFileCoverage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct InlineAnchorFileCoverage {
    path: String,
    total_anchor_count: u32,
    left_anchor_count: u32,
    right_anchor_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleReport {
    command: String,
    mode: String,
    state_dir: String,
    lock_path: String,
    run_count: u32,
    planned_count: u32,
    failed_count: u32,
    skipped_count: u32,
    failure_code_counts: Vec<ReviewScheduleFailureCodeCount>,
    rollup_report_path: String,
    index_report_path: String,
    removed_run_dirs: Vec<String>,
    runs: Vec<ReviewScheduleRunReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleRollupReport {
    command: String,
    mode: String,
    state_dir: String,
    schedule_report_path: String,
    run_count: u32,
    planned_count: u32,
    ok_count: u32,
    failed_count: u32,
    skipped_count: u32,
    failure_code_counts: Vec<ReviewScheduleFailureCodeCount>,
    dashboard_count: u32,
    finding_count: u32,
    effect_count: u32,
    escalation_note_count: u32,
    escalation_reason_code_counts: Vec<ReviewEscalationReasonCodeCount>,
    total_anchor_count: u32,
    left_anchor_count: u32,
    right_anchor_count: u32,
    files_with_anchors: u32,
    posted_comment_count: u32,
    routing_reason_code_counts: Vec<ReviewCommentRoutingReasonCodeCount>,
    reasoning_attempt_count: u32,
    #[serde(default)]
    reasoning_primary_attempt_count: u32,
    reasoning_fallback_attempt_count: u32,
    #[serde(default)]
    reasoning_accepted_primary_count: u32,
    reasoning_accepted_fallback_count: u32,
    reasoning_primary_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_fallback_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_accepted_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_failed_attempt_profile_counts: Vec<ReasoningProfileCount>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleIndexReport {
    command: String,
    state_dir: String,
    latest_schedule_report_path: String,
    latest_rollup_report_path: String,
    retained_rollups: Vec<ReviewScheduleIndexEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleIndexEntry {
    schedule_report_path: String,
    rollup_report_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleSummaryReport {
    command: String,
    state_dir: String,
    latest_schedule_report_path: String,
    latest_rollup_report_path: String,
    retained_rollup_count: u32,
    mode: String,
    run_count: u32,
    planned_count: u32,
    ok_count: u32,
    failed_count: u32,
    skipped_count: u32,
    failure_code_counts: Vec<ReviewScheduleFailureCodeCount>,
    dashboard_count: u32,
    finding_count: u32,
    effect_count: u32,
    escalation_note_count: u32,
    escalation_reason_code_counts: Vec<ReviewEscalationReasonCodeCount>,
    total_anchor_count: u32,
    left_anchor_count: u32,
    right_anchor_count: u32,
    files_with_anchors: u32,
    posted_comment_count: u32,
    routing_reason_code_counts: Vec<ReviewCommentRoutingReasonCodeCount>,
    reasoning_attempt_count: u32,
    #[serde(default)]
    reasoning_primary_attempt_count: u32,
    reasoning_fallback_attempt_count: u32,
    #[serde(default)]
    reasoning_accepted_primary_count: u32,
    reasoning_accepted_fallback_count: u32,
    reasoning_primary_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_fallback_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_accepted_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_failed_attempt_profile_counts: Vec<ReasoningProfileCount>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleStatusReport {
    command: String,
    state_dir: String,
    health: String,
    alerting: bool,
    fail_on_selector_count: u32,
    latest_schedule_report_path: String,
    latest_rollup_report_path: String,
    mode: String,
    run_count: u32,
    planned_count: u32,
    ok_count: u32,
    failed_count: u32,
    skipped_count: u32,
    pre_run_failure_count: u32,
    failure_code_counts: Vec<ReviewScheduleFailureCodeCount>,
    dashboard_count: u32,
    finding_count: u32,
    posted_comment_count: u32,
    total_anchor_count: u32,
    reasoning_attempt_count: u32,
    #[serde(default)]
    reasoning_primary_attempt_count: u32,
    reasoning_fallback_attempt_count: u32,
    #[serde(default)]
    reasoning_accepted_primary_count: u32,
    reasoning_accepted_fallback_count: u32,
    reasoning_primary_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_fallback_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_accepted_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_failed_attempt_profile_counts: Vec<ReasoningProfileCount>,
    operator_status: OperatorStatusSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleLastStatusReport {
    command: String,
    state_dir: String,
    health: String,
    alerting: bool,
    mode: String,
    fail_on_selector_count: u32,
    matched_selector_count: u32,
    fail_on_selectors: Vec<String>,
    matched_selectors: Vec<String>,
    run_count: u32,
    failed_count: u32,
    pre_run_failure_count: u32,
    failure_code_counts: Vec<ReviewScheduleFailureCodeCount>,
    reasoning_attempt_count: u32,
    #[serde(default)]
    reasoning_primary_attempt_count: u32,
    reasoning_fallback_attempt_count: u32,
    #[serde(default)]
    reasoning_accepted_primary_count: u32,
    reasoning_accepted_fallback_count: u32,
    reasoning_primary_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_fallback_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_accepted_profile_counts: Vec<ReasoningProfileCount>,
    reasoning_failed_attempt_profile_counts: Vec<ReasoningProfileCount>,
    latest_schedule_report_path: String,
    latest_rollup_report_path: String,
    operator_status: OperatorStatusSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewSchedulePreRunFailureReport {
    command: String,
    status: String,
    health: String,
    state_dir: String,
    failure_code: ReviewScheduleFailureCode,
    error: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OperatorStintArtifactsReport {
    command: String,
    mode: String,
    state_dir: String,
    operator_stint_path: String,
    repo_resume_path: String,
    verification_receipts_path: String,
    delegation_receipts_path: String,
    post_run_review_path: String,
    receipt_count: u32,
    delegation_receipt_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct VerificationReceiptsArtifact {
    schema_version: String,
    receipts: Vec<SideEffectReceipt>,
    verified_commit: Option<VerifiedCommitReceipt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DelegationReceiptsArtifact {
    schema_version: String,
    delegation_receipts: Vec<DelegationReceipt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OperatorStatusSummary {
    active_openspec_queue: Vec<String>,
    dirty_state: String,
    verification_status: String,
    commit_status: String,
    push_status: String,
    missing_receipts: bool,
    unverified_delegated_work: bool,
    dirty_after_mutation: bool,
    budget_exceeded_mutation_attempt: bool,
    next_step: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ReviewScheduleFailureCode {
    ConfigError,
    LockContention,
    ProviderFailure,
    ChildReviewFailure,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReviewScheduleFailOnSelector {
    Failed,
    PreRunFailure,
    MissingReceipts,
    UnverifiedDelegatedWork,
    DirtyAfterMutation,
    BudgetExceededMutationAttempt,
    FailureCode(ReviewScheduleFailureCode),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleFailureCodeCount {
    failure_code: ReviewScheduleFailureCode,
    count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewScheduleRunReport {
    provider: ProviderKind,
    repository: RepositoryRef,
    change_request_id: String,
    reasoning_cli: String,
    reasoning_primary_profile: Option<String>,
    reasoning_model: Option<String>,
    reasoning_provider: Option<String>,
    reasoning_fallbacks: Vec<String>,
    reasoning_report_path: Option<String>,
    reasoning_attempts: Vec<ReasoningAttemptEvidence>,
    #[serde(default)]
    reasoning_attempt_count: u32,
    #[serde(default)]
    reasoning_primary_attempt_count: u32,
    #[serde(default)]
    reasoning_fallback_attempt_count: u32,
    reasoning_accepted_attempt_index: Option<u32>,
    #[serde(default)]
    reasoning_accepted_primary: bool,
    #[serde(default)]
    reasoning_accepted_fallback: bool,
    state_dir: String,
    status: String,
    failure_code: Option<ReviewScheduleFailureCode>,
    review_report_path: Option<String>,
    review_dashboard_path: Option<String>,
    error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OrchestrationStageReport {
    name: String,
    status: String,
    artifact_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PublishStageMode {
    DryRun,
    Execute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReasoningStageMode {
    DryRun,
    Execute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReviewMode {
    DryRun,
    ReasoningDryRun,
    ReasoningExecute,
    PublishDryRun,
    PublishExecute,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewPublicationReport {
    mode: String,
    posted_comment_count: u32,
    submitted_review_count: u32,
    patch_artifact_count: u32,
    skipped_effect_count: u32,
    comment_urls: Vec<String>,
    routing_reason_code_counts: Vec<ReviewCommentRoutingReasonCodeCount>,
    comment_details: Vec<ReviewPublishedCommentDetail>,
    review_urls: Vec<String>,
    patch_artifacts: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ReviewCommentRoutingReasonCode {
    InlinePosted,
    MissingInlineAnchor,
    RangeUnsupported,
    ProviderInlineUnavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewCommentRoutingReasonCodeCount {
    routing_reason_code: ReviewCommentRoutingReasonCode,
    count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewPublishedCommentDetail {
    id: String,
    url: String,
    channel: ReviewCommentPublicationChannel,
    routing_reason_code: ReviewCommentRoutingReasonCode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewRunReport {
    command: String,
    mode: String,
    repository: RepositoryRef,
    change_request_id: String,
    finding_count: u32,
    effect_count: u32,
    escalation_note_count: u32,
    escalation_reason_code_counts: Vec<ReviewEscalationReasonCodeCount>,
    escalation_notes: Vec<ReviewEscalationNote>,
    plan: CodeReviewPlan,
    hermes_requests: ReasoningRequestsArtifact,
    hermes_report: Option<ReasoningStageReport>,
    publication_report: Option<ReviewPublicationReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewEscalationReasonCodeCount {
    reason_code: ReviewEscalationReasonCode,
    count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewEscalationNote {
    reason: String,
    reason_code: ReviewEscalationReasonCode,
    finding_count: u32,
    findings: Vec<ReviewEscalationFindingSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ReviewEscalationReasonCode {
    UnanchoredInlineComment,
    LowConfidenceFinding,
    CiRepairLimitReached,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewEscalationFindingSummary {
    category: String,
    file_path: Option<String>,
    line_start: Option<u32>,
    line_end: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OperatorConfig {
    #[serde(default)]
    contract_authority: Option<ContractAuthority>,
    bounds: RunBounds,
    update_policy: UpdatePolicy,
    forge_capabilities: ForgeCapabilities,
    publication: ProviderPublicationPolicy,
    #[serde(default = "default_reasoning_policy")]
    reasoning: ReasoningOperatorPolicy,
    #[serde(default)]
    reasoning_profiles: BTreeMap<String, ReasoningOperatorPolicy>,
    review: ReviewOperatorPolicy,
    grouping: GroupingPolicy,
    #[serde(default)]
    schedule: ReviewSchedulePolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ProviderPublicationPolicy {
    enabled: bool,
    provider: Option<ProviderKind>,
    forgejo: Option<ForgejoPublicationConfig>,
    github: Option<ForgejoPublicationConfig>,
    gitlab: Option<ForgejoPublicationConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum ProviderKind {
    Forgejo,
    Gitea,
    GitHub,
    GitLab,
    PlainGit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ForgejoPublicationConfig {
    api_base_url: String,
    owner: String,
    repository: String,
    base_branch: String,
    head_branch: String,
    token_env: String,
    max_response_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReasoningOperatorPolicy {
    #[serde(default)]
    profile: Option<String>,
    cli: String,
    binary: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    provider: Option<String>,
    #[serde(default)]
    toolsets: Option<String>,
    #[serde(default)]
    timeout_secs: Option<u64>,
    #[serde(default)]
    max_stdout_bytes: Option<u32>,
    #[serde(default)]
    max_stderr_bytes: Option<u32>,
    #[serde(default)]
    env_vars: Vec<ReasoningEnvVarPolicy>,
    #[serde(default)]
    isolated_home: bool,
    #[serde(default)]
    fallbacks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReasoningEnvVarPolicy {
    name: String,
    value: String,
}

fn default_reasoning_policy() -> ReasoningOperatorPolicy {
    let (cli, binary) = default_reasoning_cli_and_binary();
    ReasoningOperatorPolicy {
        profile: None,
        cli: cli.to_owned(),
        binary: binary.to_owned(),
        model: None,
        provider: None,
        toolsets: None,
        timeout_secs: None,
        max_stdout_bytes: None,
        max_stderr_bytes: None,
        env_vars: Vec::new(),
        isolated_home: false,
        fallbacks: Vec::new(),
    }
}

fn default_reasoning_cli_and_binary() -> (&'static str, &'static str) {
    if cfg!(feature = "clankers") {
        return ("clankers", "clankers");
    }
    ("reasoning-disabled", "reasoning-disabled")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ReviewOperatorPolicy {
    tone: String,
    min_confidence_to_comment: u8,
    escalate_on_low_confidence: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct GroupingPolicy {
    separate_security_updates: bool,
    max_updates_per_change_request: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
struct ReviewSchedulePolicy {
    enabled: bool,
    max_runs_per_invocation: u32,
    retention_run_count: u32,
    #[serde(default)]
    summary_fail_on: Vec<String>,
    repositories: Vec<ScheduledReviewRepository>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ScheduledReviewRepository {
    provider: ProviderKind,
    forgejo: Option<ForgejoPublicationConfig>,
    github: Option<ForgejoPublicationConfig>,
    gitlab: Option<ForgejoPublicationConfig>,
    #[serde(default)]
    reasoning: Option<ReasoningOperatorPolicy>,
    #[serde(default)]
    reasoning_profile: Option<String>,
    #[serde(default)]
    summary_fail_on: Vec<String>,
    #[serde(default)]
    discover_open_change_requests: bool,
    #[serde(default)]
    discovery_base_branch: Option<String>,
    #[serde(default)]
    discovery_limit: u32,
    change_requests: Vec<String>,
}

pub fn run_cli(args: &[String]) -> Result<String> {
    validate_arg_count(args)?;
    let Some(command) = args.first().map(String::as_str) else {
        return Ok(help_text());
    };

    match command {
        "help" | "--help" | "-h" => Ok(help_text()),
        "--version" | "-V" | "version" => Ok(version_text()),
        "scan" => run_scan(rest_args(args)?),
        "plan" => run_plan(rest_args(args)?),
        "plan-from-scan" => run_plan_from_scan(rest_args(args)?),
        "apply" => run_apply(rest_args(args)?),
        "publish" => run_publish(rest_args(args)?),
        "aspen-patch-dry-run" => run_aspen_patch_dry_run(rest_args(args)?),
        "aspen-patch-execute" => run_aspen_patch_execute(rest_args(args)?),
        "disposable-forge-dogfood" => run_disposable_forge_dogfood(rest_args(args)?),
        "orchestrate" => run_orchestrate(rest_args(args)?),
        "review-fetch" => run_review_fetch(rest_args(args)?),
        "review-orchestrate" => run_review_orchestrate(rest_args(args)?),
        "extraction-radar" => run_extraction_radar(rest_args(args)?),
        "tigerstyle-radar" => run_tigerstyle_radar(rest_args(args)?),
        "radar-correlate" => run_radar_correlate(rest_args(args)?),
        "external-analysis" => run_external_analysis(rest_args(args)?),
        "radar-demo" => run_radar_demo(rest_args(args)?),
        "pipeline" => run_pipeline(rest_args(args)?),
        "dashboard" => run_dashboard(rest_args(args)?),
        "review-schedule" => run_review_schedule(rest_args(args)?),
        "review-product-sample" => run_review_product_sample(rest_args(args)?),
        "review-product" => run_review_product(rest_args(args)?),
        "review-product-template" => run_review_product_template(rest_args(args)?),
        "review-product-report" => run_review_product_report(rest_args(args)?),
        "operator-stint" => run_operator_stint(rest_args(args)?),
        "review" => run_review(rest_args(args)?),
        "reasoning" | "hermes" => run_reasoning(rest_args(args)?),
        "config" => run_config(rest_args(args)?),
        "report" => run_report(rest_args(args)?),
        unknown => invalid_policy("command", format!("unsupported command `{unknown}`")),
    }
}

fn run_scan(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let root = options
        .path_value("--root")?
        .unwrap_or_else(|| PathBuf::from("."));
    let cargo_limits = CargoDiscoveryLimits {
        max_depth: options.u32_value("--max-depth")?.unwrap_or(12),
        max_manifests: options.u32_value("--max-manifests")?.unwrap_or(256),
    };
    let max_update_candidates = options.u32_value("--max-update-candidates")?.unwrap_or(64);
    let nix_limits = NixFlakeDiscoveryLimits {
        max_depth: cargo_limits.max_depth,
        max_manifests: cargo_limits.max_manifests,
    };
    let cargo_discovery = CargoManifestDiscovery::new(root.clone(), cargo_limits)?;
    let nix_discovery = NixFlakeDiscovery::new(root.clone(), nix_limits)?;
    let mut manifests = cargo_discovery.discover()?;
    manifests.extend(nix_discovery.discover()?);
    manifests.sort_by(|left, right| left.manifest_path.cmp(&right.manifest_path));
    let manifest_count = bounded_u32(manifests.len())?;
    let update_candidates = if options.has_flag("--cargo-update-candidates") {
        discover_cargo_update_candidates(&root, &manifests, max_update_candidates)?
    } else {
        Vec::new()
    };
    let update_candidate_count = bounded_u32(update_candidates.len())?;
    let report = ScanReport {
        command: "scan".to_owned(),
        root: root.display().to_string(),
        manifest_count,
        manifests,
        update_candidate_count,
        update_candidates,
    };
    to_json(&report)
}

fn discover_cargo_update_candidates(
    root: &Path,
    manifests: &[remora_core::ManifestObservation],
    max_update_candidates: u32,
) -> Result<Vec<UpdateCandidate>> {
    if max_update_candidates == 0 {
        return Err(remora_core::Error::InvalidBound {
            field: "max_update_candidates",
        });
    }
    let dependency_names = cargo_dependency_names(manifests, max_update_candidates)?;
    let locked_versions = cargo_locked_versions(root, manifests)?;
    let mut latest_versions = BTreeMap::new();
    for dependency_name in dependency_names {
        let latest_version = cargo_info_latest_version(root, &dependency_name)?;
        latest_versions.insert(dependency_name, latest_version);
    }
    cargo_update_candidates_from_latest_versions(
        manifests,
        &latest_versions,
        &locked_versions,
        max_update_candidates,
    )
}

fn cargo_dependency_names(
    manifests: &[remora_core::ManifestObservation],
    max_update_candidates: u32,
) -> Result<Vec<String>> {
    let mut names = BTreeSet::new();
    for manifest in manifests
        .iter()
        .filter(|manifest| manifest.ecosystem == remora_core::Ecosystem::Cargo)
    {
        for dependency in &manifest.dependencies {
            names.insert(dependency.name.value.clone());
            if bounded_u32(names.len())? > max_update_candidates {
                return Err(remora_core::Error::BoundExceeded {
                    field: "cargo_update_candidate_dependency_count",
                    actual: bounded_u32(names.len())?,
                    max: max_update_candidates,
                });
            }
        }
    }
    Ok(names.into_iter().collect())
}

fn cargo_update_candidates_from_latest_versions(
    manifests: &[remora_core::ManifestObservation],
    latest_versions: &BTreeMap<String, String>,
    locked_versions: &BTreeMap<String, String>,
    max_update_candidates: u32,
) -> Result<Vec<UpdateCandidate>> {
    let mut candidates = Vec::new();
    for manifest in manifests
        .iter()
        .filter(|manifest| manifest.ecosystem == remora_core::Ecosystem::Cargo)
    {
        for dependency in &manifest.dependencies {
            let Some(target_version) = latest_versions.get(&dependency.name.value) else {
                continue;
            };
            let current_version = locked_versions
                .get(&dependency.name.value)
                .map_or(&dependency.current_version.value, |version| version);
            let Some(update_kind) = classify_version_update(current_version, target_version) else {
                continue;
            };
            if matches!(update_kind, UpdateKind::Unknown) {
                continue;
            }
            candidates.push(UpdateCandidate {
                dependency: dependency.name.clone(),
                ecosystem: remora_core::Ecosystem::Cargo,
                manifest_path: manifest.manifest_path.clone(),
                current_version: VersionText {
                    value: current_version.clone(),
                },
                target_version: VersionText {
                    value: target_version.clone(),
                },
                update_kind,
                risk: cargo_update_risk(update_kind),
            });
            if bounded_u32(candidates.len())? > max_update_candidates {
                return Err(remora_core::Error::BoundExceeded {
                    field: "cargo_update_candidate_count",
                    actual: bounded_u32(candidates.len())?,
                    max: max_update_candidates,
                });
            }
        }
    }
    candidates.sort_by(|left, right| {
        left.dependency
            .value
            .cmp(&right.dependency.value)
            .then(left.manifest_path.cmp(&right.manifest_path))
    });
    Ok(candidates)
}

fn cargo_locked_versions(
    root: &Path,
    manifests: &[remora_core::ManifestObservation],
) -> Result<BTreeMap<String, String>> {
    let mut lockfiles = BTreeSet::new();
    for manifest in manifests
        .iter()
        .filter(|manifest| manifest.ecosystem == remora_core::Ecosystem::Cargo)
    {
        if let Some(lockfile_path) = &manifest.lockfile_path {
            lockfiles.insert(lockfile_path.clone());
        }
    }
    let fallback = root.join("Cargo.lock");
    if lockfiles.is_empty() && fallback.exists() {
        lockfiles.insert("Cargo.lock".to_owned());
    }
    let mut versions = BTreeMap::new();
    for lockfile in lockfiles {
        let lock_path = root.join(&lockfile);
        let Ok(contents) = fs::read_to_string(&lock_path) else {
            continue;
        };
        for (name, version) in parse_cargo_lock_versions(&contents) {
            versions.entry(name).or_insert(version);
        }
    }
    Ok(versions)
}

fn parse_cargo_lock_versions(contents: &str) -> BTreeMap<String, String> {
    let mut versions = BTreeMap::new();
    let mut current_name: Option<String> = None;
    for line in contents.lines() {
        let line = line.trim();
        if line == "[[package]]" {
            current_name = None;
            continue;
        }
        if let Some(name) = parse_toml_string_field(line, "name") {
            current_name = Some(name);
            continue;
        }
        if let Some(version) = parse_toml_string_field(line, "version")
            && let Some(name) = current_name.take()
        {
            versions.entry(name).or_insert(version);
        }
    }
    versions
}

fn parse_toml_string_field(line: &str, field: &str) -> Option<String> {
    let value = line.strip_prefix(field)?.trim_start();
    let value = value.strip_prefix('=')?.trim_start();
    let value = value.strip_prefix('"')?;
    let (value, _) = value.split_once('"')?;
    Some(value.to_owned())
}

fn cargo_info_latest_version(root: &Path, dependency_name: &str) -> Result<String> {
    let output = Command::new("cargo")
        .arg("info")
        .arg(dependency_name)
        .arg("--quiet")
        .current_dir(root)
        .output()
        .map_err(|error| remora_core::Error::InvalidPolicy {
            field: "cargo.info.spawn",
            reason: error.to_string(),
        })?;
    if !output.status.success() {
        return Err(remora_core::Error::InvalidPolicy {
            field: "cargo.info",
            reason: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    parse_cargo_info_latest_version(&String::from_utf8_lossy(&output.stdout))
}

fn parse_cargo_info_latest_version(output: &str) -> Result<String> {
    for line in output.lines() {
        let Some(version) = line.trim().strip_prefix("version:") else {
            continue;
        };
        let version = version.trim();
        if let Some(latest) = version
            .split("(latest ")
            .nth(1)
            .and_then(|value| value.strip_suffix(')'))
        {
            let latest = latest.trim();
            if !latest.is_empty() {
                return Ok(latest.to_owned());
            }
        }
        if !version.is_empty() {
            return Ok(version
                .split_whitespace()
                .next()
                .unwrap_or(version)
                .to_owned());
        }
    }
    Err(remora_core::Error::InvalidPolicy {
        field: "cargo.info.version",
        reason: "cargo info output did not include a version line".to_owned(),
    })
}

fn classify_version_update(current: &str, target: &str) -> Option<UpdateKind> {
    let current = parse_version_triplet(current)?;
    let target = parse_version_triplet(target)?;
    if target <= current {
        return None;
    }
    if target.0 > current.0 || (current.0 == 0 && target.1 > current.1) {
        Some(UpdateKind::Major)
    } else if target.1 > current.1 {
        Some(UpdateKind::Minor)
    } else if target.2 > current.2 {
        Some(UpdateKind::Patch)
    } else {
        Some(UpdateKind::Unknown)
    }
}

fn cargo_update_risk(update_kind: UpdateKind) -> RiskLevel {
    match update_kind {
        UpdateKind::Patch => RiskLevel::Low,
        UpdateKind::Minor => RiskLevel::Medium,
        UpdateKind::Major => RiskLevel::High,
        UpdateKind::Security | UpdateKind::Unknown => RiskLevel::Unknown,
    }
}

fn parse_version_triplet(value: &str) -> Option<(u64, u64, u64)> {
    let trimmed = value.trim_start_matches(['^', '~', '=', '>', '<', ' ']);
    let version = trimmed
        .split(|character: char| !(character.is_ascii_digit() || character == '.'))
        .find(|part| !part.is_empty())?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

fn run_plan(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let config = read_optional_operator_config(&options)?;
    let plan = plan_from_input_file(&input_path, config.as_ref())?;
    to_json(&plan)
}

fn plan_from_input_file(
    input_path: &Path,
    config: Option<&OperatorConfig>,
) -> Result<remora_core::UpdatePlan> {
    let input: PlanInputFile = read_json_file(input_path)?;
    plan_from_input(input, config)
}

fn plan_from_input(
    input: PlanInputFile,
    config: Option<&OperatorConfig>,
) -> Result<remora_core::UpdatePlan> {
    let bounds = config.map_or_else(RunBounds::conservative_default, |value| value.bounds);
    let policy = input.policy.unwrap_or_else(|| {
        config
            .map(|value| value.update_policy.clone())
            .unwrap_or_else(default_update_policy)
    });
    let forge_capabilities = input.forge_capabilities.unwrap_or_else(|| {
        config
            .map(|value| value.forge_capabilities)
            .unwrap_or_else(default_forge_capabilities)
    });
    plan_update_run(PlanningInput {
        repository: input.repository,
        candidates: input.candidates,
        policy,
        bounds,
        forge_capabilities,
        observed_at_unix_ms: input.observed_at_unix_ms,
    })
}

fn run_plan_from_scan(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let scan_path = require_path(&options, "--scan")?;
    let config = read_optional_operator_config(&options)?;
    let max_selected_candidates = options.u32_value("--max-selected-candidates")?.unwrap_or(1);
    let scan: ScanReport = read_json_file(&scan_path)?;
    let selected_candidates = select_ranked_update_candidates(
        &scan.update_candidates,
        max_selected_candidates,
    )?;
    let repository = repository_from_plan_scan_options(&options)?;
    let policy = if options.has_flag("--skip-major-risk-review") {
        let mut policy = config
            .as_ref()
            .map(|value| value.update_policy.clone())
            .unwrap_or_else(default_update_policy);
        policy.require_hermes_for_major = false;
        Some(policy)
    } else {
        None
    };
    let plan = plan_from_input(
        PlanInputFile {
            repository,
            candidates: selected_candidates,
            policy,
            forge_capabilities: None,
            observed_at_unix_ms: observed_at_unix_ms(&options)?,
        },
        config.as_ref(),
    )?;
    to_json(&plan)
}

fn select_ranked_update_candidates(
    candidates: &[UpdateCandidate],
    max_selected_candidates: u32,
) -> Result<Vec<UpdateCandidate>> {
    if max_selected_candidates == 0 {
        return Err(remora_core::Error::InvalidBound {
            field: "max_selected_candidates",
        });
    }
    let mut ranked = candidates.to_vec();
    ranked.sort_by(candidate_order);
    let mut selected = Vec::new();
    let mut seen = BTreeSet::new();
    for candidate in ranked {
        let key = candidate_selection_key(&candidate);
        if !seen.insert(key) {
            continue;
        }
        selected.push(candidate);
        if bounded_u32(selected.len())? == max_selected_candidates {
            break;
        }
    }
    if selected.is_empty() {
        return invalid_policy(
            "scan.update_candidates",
            "scan report did not include any selectable update candidates",
        );
    }
    Ok(selected)
}

fn candidate_order(left: &UpdateCandidate, right: &UpdateCandidate) -> std::cmp::Ordering {
    update_kind_rank(left.update_kind)
        .cmp(&update_kind_rank(right.update_kind))
        .then(risk_level_rank(left.risk).cmp(&risk_level_rank(right.risk)))
        .then(left.dependency.value.cmp(&right.dependency.value))
        .then(left.target_version.value.cmp(&right.target_version.value))
        .then(left.manifest_path.cmp(&right.manifest_path))
}

fn update_kind_rank(update_kind: UpdateKind) -> u8 {
    match update_kind {
        UpdateKind::Patch => 0,
        UpdateKind::Minor => 1,
        UpdateKind::Major => 2,
        UpdateKind::Security => 3,
        UpdateKind::Unknown => 4,
    }
}

fn risk_level_rank(risk: RiskLevel) -> u8 {
    match risk {
        RiskLevel::Low => 0,
        RiskLevel::Medium => 1,
        RiskLevel::High => 2,
        RiskLevel::Unknown => 3,
    }
}

fn candidate_selection_key(candidate: &UpdateCandidate) -> (String, &'static str, String) {
    (
        candidate.dependency.value.clone(),
        ecosystem_key(candidate.ecosystem),
        candidate.target_version.value.clone(),
    )
}

fn ecosystem_key(ecosystem: remora_core::Ecosystem) -> &'static str {
    match ecosystem {
        remora_core::Ecosystem::Cargo => "Cargo",
        remora_core::Ecosystem::Nix => "Nix",
        remora_core::Ecosystem::Npm => "Npm",
        remora_core::Ecosystem::Python => "Python",
        remora_core::Ecosystem::Go => "Go",
        remora_core::Ecosystem::Unknown => "Unknown",
    }
}

fn repository_from_plan_scan_options(options: &ParsedOptions<'_>) -> Result<RepositoryRef> {
    let mut repository = default_repository();
    if let Some(forge) = options.string_value("--repository-forge") {
        repository.forge = parse_forge_kind(forge)?;
    }
    if let Some(owner) = options.string_value("--repository-owner") {
        validate_non_empty_cli("--repository-owner", owner)?;
        repository.owner = owner.to_owned();
    }
    if let Some(name) = options.string_value("--repository-name") {
        validate_non_empty_cli("--repository-name", name)?;
        repository.name = name.to_owned();
    }
    if let Some(default_branch) = options.string_value("--default-branch") {
        validate_non_empty_cli("--default-branch", default_branch)?;
        repository.default_branch = BranchName {
            value: default_branch.to_owned(),
        };
    }
    Ok(repository)
}

fn run_apply(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    validate_apply_mode(is_dry_run, should_execute, &options)?;
    let input_path = require_path(&options, "--plan")?;
    let root = options
        .path_value("--root")?
        .unwrap_or_else(|| PathBuf::from("."));
    let plan: remora_core::UpdatePlan = read_json_file(&input_path)?;
    let effect_count = bounded_u32(plan.effects.len())?;
    let execution_plan = build_apply_execution_plan(&root, &plan.effects, &options)?;
    let execution_report = if should_execute {
        Some(execute_command_execution_plan(
            &execution_plan,
            CommandRunnerLimits::conservative_default(),
        )?)
    } else {
        None
    };
    let report = ApplyReport {
        command: "apply".to_owned(),
        mode: if should_execute { "execute" } else { "dry-run" }.to_owned(),
        effect_count,
        effects: plan.effects,
        execution_plan,
        execution_report,
    };
    to_json(&report)
}

fn validate_apply_mode(
    is_dry_run: bool,
    should_execute: bool,
    options: &ParsedOptions<'_>,
) -> Result<()> {
    if is_dry_run == should_execute {
        return invalid_policy(
            "apply_mode",
            "apply requires exactly one of --dry-run or --execute",
        );
    }
    if should_execute && options.string_value("--isolated-worktree").is_none() {
        return invalid_policy(
            "--isolated-worktree",
            "--execute requires an explicit isolated worktree path",
        );
    }
    if options.string_value("--push-remote").is_some()
        && (!should_execute || options.string_value("--isolated-worktree").is_none())
    {
        return invalid_policy(
            "--push-remote",
            "--push-remote requires apply --execute with --isolated-worktree",
        );
    }
    Ok(())
}

fn build_apply_execution_plan(
    root: &Path,
    effects: &[Effect],
    options: &ParsedOptions<'_>,
) -> Result<CommandExecutionPlan> {
    let limits = ExecutablePlanLimits::conservative_default();
    let Some(worktree_root) = options.path_value("--isolated-worktree")? else {
        return build_command_execution_plan(root, effects, limits);
    };
    let base_ref = options
        .string_value("--base-ref")
        .map_or_else(|| "HEAD".to_owned(), str::to_owned);
    let isolation = GitWorktreeIsolationRequest {
        worktree_root,
        base_ref,
        cleanup_on_completion: !options.has_flag("--keep-worktree"),
    };
    if let Some(remote) = options.string_value("--push-remote") {
        return build_isolated_git_worktree_execution_plan_with_push(
            root,
            effects,
            limits,
            isolation,
            GitPushRequest {
                remote: remote.to_owned(),
            },
        );
    }
    build_isolated_git_worktree_execution_plan(root, effects, limits, isolation)
}

fn run_publish(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    validate_publish_mode(is_dry_run, should_execute)?;
    let input_path = require_path(&options, "--execution-report")?;
    let config_path = require_path(&options, "--config")?;
    let apply_report: ApplyReport = read_json_file(&input_path)?;
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    let report = publish_from_apply_report(&apply_report, &config, is_dry_run)?;
    to_json(&report)
}

fn publish_from_apply_report(
    apply_report: &ApplyReport,
    config: &OperatorConfig,
    is_dry_run: bool,
) -> Result<PublishReport> {
    let execution_report = apply_report.execution_report.as_ref().ok_or_else(|| {
        remora_core::Error::InvalidPolicy {
            field: "publish.execution_report",
            reason: "publish requires an apply --execute report with execution_report evidence"
                .to_owned(),
        }
    })?;
    let provider = require_enabled_publication(&config.publication)?;
    if provider == ProviderKind::PlainGit {
        return missing_forge_capability("publication.change_request");
    }
    let provider_config = require_provider_config(&config.publication, provider)?;
    let repository = repository_from_publication(provider, provider_config);
    validate_provider_publication_readiness(provider, provider_config, execution_report)?;
    let publication = if is_dry_run {
        let forge = DryRunForge {
            capabilities: config.forge_capabilities,
        };
        publish_prepared_change_requests(&repository, execution_report, &forge)?
    } else {
        match provider {
            ProviderKind::Forgejo | ProviderKind::Gitea => {
                let adapter_config =
                    forgejo_adapter_config(provider_config, config.forge_capabilities);
                let transport = UreqHttpTransport::new(
                    std::time::Duration::from_secs(30),
                    provider_config.max_response_bytes,
                );
                let forge = ForgejoForgeClient::new(adapter_config, transport);
                publish_prepared_change_requests(&repository, execution_report, &forge)?
            }
            ProviderKind::GitHub => {
                let adapter_config =
                    github_adapter_config(provider_config, config.forge_capabilities);
                let transport = GithubUreqHttpTransport::new(
                    std::time::Duration::from_secs(30),
                    provider_config.max_response_bytes,
                );
                let forge = GithubForgeClient::new(adapter_config, transport);
                publish_prepared_change_requests(&repository, execution_report, &forge)?
            }
            ProviderKind::GitLab => {
                let adapter_config =
                    gitlab_adapter_config(provider_config, config.forge_capabilities);
                let transport = GitlabUreqHttpTransport::new(
                    std::time::Duration::from_secs(30),
                    provider_config.max_response_bytes,
                );
                let forge = GitlabForgeClient::new(adapter_config, transport);
                publish_prepared_change_requests(&repository, execution_report, &forge)?
            }
            ProviderKind::PlainGit => missing_forge_capability("publication.change_request")?,
        }
    };
    Ok(PublishReport {
        command: "publish".to_owned(),
        mode: if is_dry_run { "dry-run" } else { "execute" }.to_owned(),
        provider,
        repository,
        publication,
    })
}

fn validate_publish_mode(is_dry_run: bool, should_execute: bool) -> Result<()> {
    if is_dry_run == should_execute {
        return invalid_policy(
            "publish_mode",
            "publish requires exactly one of --dry-run or --execute",
        );
    }
    Ok(())
}

fn run_aspen_patch_dry_run(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let output_dir = options
        .path_value("--output-dir")?
        .unwrap_or_else(|| PathBuf::from("aspen-patch-dry-run"));
    let input: AspenPatchDryRunInput = read_json_file(&input_path)?;
    let publisher = RecordingAspenPatchPublisher::default();
    let client = AspenForgeClient::new(input.config, publisher);
    let result = client.open_change_request(&input.repository, &input.draft)?;
    let requests = client.publisher.requests()?;
    let request = requests
        .first()
        .cloned()
        .ok_or_else(|| remora_core::Error::InvalidPolicy {
            field: "aspen_patch.request",
            reason: "dry-run publisher did not record a Patch request".to_owned(),
        })?;

    write_aspen_patch_report("aspen-patch-dry-run", "dry-run", "ready", &output_dir, request, result)
}

fn run_aspen_patch_execute(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let publisher_command = options.string_value("--publisher-command").ok_or_else(|| {
        remora_core::Error::InvalidPolicy {
            field: "--publisher-command",
            reason: "Aspen Patch execute requires an explicit publisher command".to_owned(),
        }
    })?;
    let output_dir = options
        .path_value("--output-dir")?
        .unwrap_or_else(|| PathBuf::from("aspen-patch-execute"));
    let input: AspenPatchDryRunInput = read_json_file(&input_path)?;

    let recorder = RecordingAspenPatchPublisher::default();
    let dry_run_client = AspenForgeClient::new(input.config.clone(), recorder);
    let _ = dry_run_client.open_change_request(&input.repository, &input.draft)?;
    let request = dry_run_client
        .publisher
        .requests()?
        .first()
        .cloned()
        .ok_or_else(|| remora_core::Error::InvalidPolicy {
            field: "aspen_patch.request",
            reason: "validation publisher did not record a Patch request".to_owned(),
        })?;

    let mut publisher_config = CommandAspenPatchPublisherConfig::new(publisher_command.to_owned());
    if let Some(timeout_secs) = options.u64_value("--timeout-secs")? {
        publisher_config.timeout_secs = timeout_secs;
    }
    if let Some(max_stdout_bytes) = options.u32_value("--max-stdout-bytes")? {
        publisher_config.max_stdout_bytes = max_stdout_bytes;
    }
    if let Some(max_stderr_bytes) = options.u32_value("--max-stderr-bytes")? {
        publisher_config.max_stderr_bytes = max_stderr_bytes;
    }
    let publisher = CommandAspenPatchPublisher::new(publisher_config);
    let client = AspenForgeClient::new(input.config, publisher);
    let result = client.open_change_request(&input.repository, &input.draft)?;

    write_aspen_patch_report("aspen-patch-execute", "execute", "published", &output_dir, request, result)
}

fn write_aspen_patch_report(
    command: &str,
    mode: &str,
    status: &str,
    output_dir: &Path,
    request: AspenPatchCreateRequest,
    result: ChangeRequestResult,
) -> Result<String> {
    fs::create_dir_all(output_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "aspen_patch.output_dir",
        reason: error.to_string(),
    })?;
    let request_path = output_dir.join("aspen-patch-request.json");
    let result_path = output_dir.join("aspen-patch-result.json");
    write_json_file(&request_path, &request)?;
    write_json_file(&result_path, &result)?;

    to_json(&AspenPatchDryRunReport {
        command: command.to_owned(),
        mode: mode.to_owned(),
        status: status.to_owned(),
        request_path: request_path.display().to_string(),
        result_path: result_path.display().to_string(),
        request,
        result,
    })
}

fn run_disposable_forge_dogfood(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    validate_publish_mode(is_dry_run, should_execute)?;
    let lane_config_path = require_path(&options, "--lane-config")?;
    let operator_config_path = require_path(&options, "--config")?;
    let execution_report_path = require_path(&options, "--execution-report")?;
    let state_dir = require_path(&options, "--state-dir")?;
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "--state-dir",
        reason: error.to_string(),
    })?;

    let mut lane_config: DisposableForgeLaneConfig = read_json_file(&lane_config_path)?;
    lane_config.mode = if should_execute {
        DisposableForgeLaneMode::Execute
    } else {
        DisposableForgeLaneMode::DryRun
    };
    let operator_config: OperatorConfig = read_json_file(&operator_config_path)?;
    validate_operator_config(&operator_config)?;
    let apply_report: ApplyReport = read_json_file(&execution_report_path)?;
    let execution_report = apply_report.execution_report.as_ref().ok_or_else(|| {
        remora_core::Error::InvalidPolicy {
            field: "disposable_forge.execution_report",
            reason: "disposable forge dogfood requires apply execution_report evidence".to_owned(),
        }
    })?;

    validate_disposable_lane_matches_publication(&lane_config, &operator_config)?;
    let publication_ready = validate_provider_publication_readiness(
        operator_config.publication.provider.ok_or(remora_core::Error::InvalidPolicy {
            field: "publication.provider",
            reason: "enabled publication requires a provider".to_owned(),
        })?,
        require_provider_config(&operator_config.publication, operator_config.publication.provider.ok_or(remora_core::Error::InvalidPolicy {
            field: "publication.provider",
            reason: "enabled publication requires a provider".to_owned(),
        })?)?,
        execution_report,
    )
    .is_ok();
    let evidence = DisposableForgeLaneEvidence {
        clean_worktree: execution_report.preflight.status == remora_std::PreflightStatus::Ready,
        pushed_ref: execution_report
            .prepared_commit
            .as_ref()
            .and_then(|commit| commit.pushed_ref.as_ref())
            .is_some(),
        bounded_checks: execution_report
            .results
            .iter()
            .all(|result| result.result.status == remora_std::CommandExecutionStatus::Succeeded),
        publication_ready,
        provider_mutation_allowed: should_execute && options.has_flag("--allow-provider-mutation"),
    };
    let readiness = remora_core::validate_disposable_forge_lane_readiness(&lane_config, &evidence)?;

    let input_config_path = state_dir.join("input-config.json");
    let git_preparation_path = state_dir.join("git-preparation.json");
    let pushed_ref_path = state_dir.join("pushed-ref.json");
    let checks_path = state_dir.join("checks.json");
    let provider_readiness_path = state_dir.join("provider-readiness.json");
    let final_status_path = state_dir.join("final-status.json");
    let publication_result_path = state_dir.join("publication-result.json");
    let publication_block_path = state_dir.join("publication-block.json");

    write_json_file(&input_config_path, &lane_config)?;
    write_json_file(
        &git_preparation_path,
        &DisposableForgeReceipt {
            command: "disposable-forge-dogfood".to_owned(),
            status: if evidence.clean_worktree { "ready" } else { "blocked" }.to_owned(),
            detail: "clean worktree preflight evidence".to_owned(),
        },
    )?;
    write_json_file(
        &pushed_ref_path,
        &DisposableForgeReceipt {
            command: "disposable-forge-dogfood".to_owned(),
            status: if evidence.pushed_ref { "ready" } else { "blocked" }.to_owned(),
            detail: "prepared commit pushed-ref evidence".to_owned(),
        },
    )?;
    write_json_file(
        &checks_path,
        &DisposableForgeReceipt {
            command: "disposable-forge-dogfood".to_owned(),
            status: if evidence.bounded_checks { "ready" } else { "blocked" }.to_owned(),
            detail: "bounded command/check result evidence".to_owned(),
        },
    )?;
    write_json_file(&provider_readiness_path, &readiness)?;

    let mut receipts = BTreeMap::new();
    receipts.insert("input_config".to_owned(), input_config_path.display().to_string());
    receipts.insert("git_preparation".to_owned(), git_preparation_path.display().to_string());
    receipts.insert("pushed_ref".to_owned(), pushed_ref_path.display().to_string());
    receipts.insert("checks".to_owned(), checks_path.display().to_string());
    receipts.insert(
        "provider_readiness".to_owned(),
        provider_readiness_path.display().to_string(),
    );

    let mut publication_result = None;
    let mut publication_block = None;
    if readiness.status == DisposableForgeLaneStatus::Ready {
        let publish_report = publish_from_apply_report(&apply_report, &operator_config, is_dry_run)?;
        write_json_file(&publication_result_path, &publish_report)?;
        receipts.insert(
            "publication_result".to_owned(),
            publication_result_path.display().to_string(),
        );
        publication_result = Some(publication_result_path.display().to_string());
    } else {
        write_json_file(
            &publication_block_path,
            &DisposableForgeReceipt {
                command: "disposable-forge-dogfood".to_owned(),
                status: "blocked".to_owned(),
                detail: readiness.block_reasons.join(","),
            },
        )?;
        receipts.insert(
            "publication_block".to_owned(),
            publication_block_path.display().to_string(),
        );
        publication_block = Some(publication_block_path.display().to_string());
    }

    let status = if readiness.status == DisposableForgeLaneStatus::Ready {
        "ready"
    } else {
        "blocked"
    };
    write_json_file(
        &final_status_path,
        &DisposableForgeFinalStatus {
            command: "disposable-forge-dogfood".to_owned(),
            mode: if is_dry_run { "dry-run" } else { "execute" }.to_owned(),
            status: status.to_owned(),
            block_reasons: readiness.block_reasons.clone(),
            receipts,
        },
    )?;

    to_json(&DisposableForgeDogfoodReport {
        command: "disposable-forge-dogfood".to_owned(),
        mode: if is_dry_run { "dry-run" } else { "execute" }.to_owned(),
        status: status.to_owned(),
        state_dir: state_dir.display().to_string(),
        provider_readiness_path: provider_readiness_path.display().to_string(),
        final_status_path: final_status_path.display().to_string(),
        publication_result_path: publication_result,
        publication_block_path: publication_block,
        readiness,
    })
}

fn validate_disposable_lane_matches_publication(
    lane_config: &DisposableForgeLaneConfig,
    operator_config: &OperatorConfig,
) -> Result<()> {
    let provider = require_enabled_publication(&operator_config.publication)?;
    let provider_config = require_provider_config(&operator_config.publication, provider)?;
    if forge_kind_for_provider(provider) != lane_config.provider
        || provider_config.api_base_url != lane_config.api_base_url
        || provider_config.owner != lane_config.owner
        || provider_config.repository != lane_config.repository
        || provider_config.base_branch != lane_config.base_branch
        || provider_config.head_branch != lane_config.head_branch
    {
        return invalid_policy(
            "disposable_forge.publication",
            "lane config must match enabled provider publication config exactly",
        );
    }
    Ok(())
}

fn run_review_product_sample(args: &[String]) -> Result<String> {
    if !args.is_empty() {
        return invalid_policy("argument", "review-product-sample accepts no arguments");
    }
    let surfaces = review_product_surfaces()?;
    to_json(&surfaces)
}

fn run_review_product(args: &[String]) -> Result<String> {
    let Some(subcommand) = args.first().map(String::as_str) else {
        return invalid_policy("argument", "review-product requires a subcommand");
    };
    match subcommand {
        "summarize" => run_review_product_summarize(rest_args(args)?),
        unknown => invalid_policy(
            "argument",
            format!("unsupported review-product subcommand `{unknown}`"),
        ),
    }
}

fn run_dashboard(args: &[String]) -> Result<String> {
    let Some(subcommand) = args.first().map(String::as_str) else {
        return invalid_policy("argument", "missing dashboard subcommand");
    };
    match subcommand {
        "contracts" => run_dashboard_contracts(rest_args(args)?),
        unknown => invalid_policy("argument", format!("unsupported dashboard subcommand `{unknown}`")),
    }
}

fn run_dashboard_contracts(args: &[String]) -> Result<String> {
    if !args.is_empty() {
        return invalid_policy("argument", "dashboard contracts accepts no arguments");
    }
    let report = DashboardContractsReport {
        command: "dashboard contracts".to_owned(),
        status: "available".to_owned(),
        schema_version: DASHBOARD_CONTRACTS_SCHEMA_VERSION.to_owned(),
        contract_set_id: DASHBOARD_CONTRACTS_ID.to_owned(),
        manifest_path: DASHBOARD_CONTRACTS_PATH.to_owned(),
        manifest_field: "manifest".to_owned(),
        nickel_export_command: format!("nickel export {DASHBOARD_CONTRACTS_PATH} --field manifest"),
        dashboard_contract_count: DASHBOARD_CONTRACTS_COUNT,
        contract_authority: nickel_only_contract_authority(
            "external dashboard-facing artifact contracts are declared in this Nickel manifest; Rust may emit and validate runtime receipts but must not introduce parallel JSON Schema contract exports",
        ),
        dashboard_contracts: dashboard_contract_entries(),
    };
    to_json(&report)
}

fn dashboard_contract_entries() -> Vec<DashboardContractEntry> {
    [
        ("extraction_radar_dashboard", "extraction-dashboard.json", "remora.extraction-dashboard.v1", "extraction-radar"),
        ("tigerstyle_radar_dashboard", "tigerstyle-dashboard.json", "remora.tigerstyle-dashboard.v1", "tigerstyle-radar"),
        ("radar_correlation_dashboard", "radar-correlation-dashboard.json", "remora.radar-correlation-dashboard.v1", "radar-correlate"),
        ("review_dashboard", "review-dashboard.json", "remora.review-dashboard.v1", "review-orchestrate"),
        ("review_schedule_rollup", "review-schedule-rollup.json", "remora.review-schedule-rollup.v1", "review-schedule"),
        ("review_schedule_index", "review-schedule-index.json", "remora.review-schedule-index.v1", "review-schedule"),
        ("review_schedule_summary", "review-schedule summarize", "remora.review-schedule-summary.v1", "review-schedule summarize"),
        ("review_schedule_status", "review-schedule status", "remora.review-schedule-status.v1", "review-schedule status"),
        ("review_schedule_last_status", REVIEW_SCHEDULE_LAST_STATUS_FILE, "remora.review-schedule-last-status.v1", "review-schedule status"),
    ]
    .into_iter()
    .map(|(role, artifact_path, schema_version, producer_command)| DashboardContractEntry {
        role: role.to_owned(),
        artifact_path: artifact_path.to_owned(),
        schema_version: schema_version.to_owned(),
        producer_command: producer_command.to_owned(),
    })
    .collect()
}

fn run_review_product_template(args: &[String]) -> Result<String> {
    if !args.is_empty() {
        return invalid_policy("argument", "review-product-template accepts no arguments");
    }
    let report = ReviewProductTemplateReport {
        command: "review-product-template".to_owned(),
        status: "available".to_owned(),
        schema_version: REVIEW_PRODUCT_TEMPLATE_SCHEMA_VERSION.to_owned(),
        template_id: REVIEW_PRODUCT_TEMPLATE_ID.to_owned(),
        template_path: REVIEW_PRODUCT_TEMPLATE_PATH.to_owned(),
        artifact_count: REVIEW_PRODUCT_TEMPLATE_ARTIFACT_COUNT,
        manifest_field: "manifest".to_owned(),
        nickel_export_command: format!("nickel export {REVIEW_PRODUCT_TEMPLATE_PATH} --field manifest"),
    };
    to_json(&report)
}

fn run_review_product_report(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let state_dir = require_path(&options, "--state-dir")?;
    let review_state_dir = options.path_value("--review-state-dir")?;
    let report = write_review_product_report(&state_dir, review_state_dir.as_deref())?;
    to_json(&report)
}

fn run_review_product_summarize(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let state_dir = require_path(&options, "--state-dir")?;
    let summary = summarize_review_product_state(&state_dir)?;
    to_json(&summary)
}

fn summarize_review_product_state(state_dir: &Path) -> Result<ReviewProductSummaryReport> {
    let review_product_report_path = state_dir.join("review-product-report.json");
    let report: ReviewProductReport = read_json_file(&review_product_report_path)?;
    let declared_artifact_paths = review_product_artifact_paths(&report.paths);
    let mut missing_artifact_paths = Vec::new();
    let mut present_artifact_count = 0u32;
    for artifact_path in &declared_artifact_paths {
        if Path::new(artifact_path).exists() {
            present_artifact_count = present_artifact_count.saturating_add(1);
        } else {
            missing_artifact_paths.push(artifact_path.clone());
        }
    }
    let missing_artifact_count = bounded_u32(missing_artifact_paths.len())?;
    let declared_artifact_count = bounded_u32(declared_artifact_paths.len())?;
    let status = if missing_artifact_count == 0 {
        "pass"
    } else {
        "missing-artifacts"
    };
    Ok(ReviewProductSummaryReport {
        command: "review-product summarize".to_owned(),
        status: status.to_owned(),
        schema_version: "remora.review-product-summary.v1".to_owned(),
        state_dir: state_dir.display().to_string(),
        review_product_report_path: review_product_report_path.display().to_string(),
        input_source: report.input_source,
        artifact_count: report.artifact_count,
        surface_count: report.surface_count,
        declared_artifact_count,
        present_artifact_count,
        missing_artifact_count,
        missing_artifact_paths,
    })
}

fn review_product_artifact_paths(paths: &ReviewProductArtifactPaths) -> Vec<String> {
    vec![
        paths.product_surfaces_path.clone(),
        paths.knowledge_base_path.clone(),
        paths.walkthrough_path.clone(),
        paths.reviewer_lifecycle_path.clone(),
        paths.finishing_touches_path.clone(),
        paths.analyzer_catalog_path.clone(),
        paths.issue_workflow_path.clone(),
    ]
}

fn write_review_product_report(
    state_dir: &Path,
    review_state_dir: Option<&Path>,
) -> Result<ReviewProductReport> {
    fs::create_dir_all(state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "review_product_report.state_dir",
        reason: error.to_string(),
    })?;

    let bounds = ReviewProductBounds::conservative_default();
    let surfaces = review_product_surfaces()?;
    let input_source = if review_state_dir.is_some() {
        "review-state"
    } else {
        "sample"
    };
    let bundle = if let Some(path) = review_state_dir {
        review_product_bundle_from_review_state(path, bounds)?
    } else {
        sample_review_product_bundle(bounds)?
    };
    let ReviewProductBundle {
        knowledge_base,
        walkthrough,
        reviewer_lifecycle,
        finishing_touches,
        analyzer_catalog,
        issue_workflow,
    } = bundle;

    let paths = ReviewProductArtifactPaths {
        product_surfaces_path: state_dir.join("product-surfaces.json").display().to_string(),
        knowledge_base_path: state_dir.join("knowledge-base.json").display().to_string(),
        walkthrough_path: state_dir.join("walkthrough.json").display().to_string(),
        reviewer_lifecycle_path: state_dir.join("reviewer-lifecycle.json").display().to_string(),
        finishing_touches_path: state_dir.join("finishing-touches.json").display().to_string(),
        analyzer_catalog_path: state_dir.join("analyzer-catalog.json").display().to_string(),
        issue_workflow_path: state_dir.join("issue-workflow.json").display().to_string(),
    };
    write_json_file(Path::new(&paths.product_surfaces_path), &surfaces)?;
    write_json_file(Path::new(&paths.knowledge_base_path), &knowledge_base)?;
    write_json_file(Path::new(&paths.walkthrough_path), &walkthrough)?;
    write_json_file(Path::new(&paths.reviewer_lifecycle_path), &reviewer_lifecycle)?;
    write_json_file(Path::new(&paths.finishing_touches_path), &finishing_touches)?;
    write_json_file(Path::new(&paths.analyzer_catalog_path), &analyzer_catalog)?;
    write_json_file(Path::new(&paths.issue_workflow_path), &issue_workflow)?;

    let report = ReviewProductReport {
        command: "review-product-report".to_owned(),
        status: "written".to_owned(),
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        input_source: input_source.to_owned(),
        state_dir: state_dir.display().to_string(),
        artifact_count: 7,
        surface_count: bounded_u32(surfaces.len())?,
        paths,
    };
    let report_path = state_dir.join("review-product-report.json");
    write_json_file(&report_path, &report)?;
    Ok(report)
}

fn review_product_surfaces() -> Result<Vec<ProductSurfaceDescriptor>> {
    let surfaces = vec![
        ProductSurfaceDescriptor {
            schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
            surface: ProductSurfaceKind::Cli,
            entrypoint: "remora review-product-report --state-dir <dir> [--review-state-dir <dir>]".to_owned(),
            core_artifacts: vec![
                "knowledge-base".to_owned(),
                "walkthrough".to_owned(),
                "reviewer-lifecycle".to_owned(),
                "finishing-touch".to_owned(),
                "analyzer-catalog".to_owned(),
                "issue-workflow".to_owned(),
            ],
            forge_neutral: true,
        },
        ProductSurfaceDescriptor {
            schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
            surface: ProductSurfaceKind::ServiceWebhook,
            entrypoint: "review interaction webhook shell".to_owned(),
            core_artifacts: vec!["interaction".to_owned(), "walkthrough".to_owned()],
            forge_neutral: true,
        },
    ];
    for surface in &surfaces {
        surface.validate(ReviewProductBounds::conservative_default())?;
    }
    Ok(surfaces)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReviewProductBundle {
    knowledge_base: KnowledgeBasePolicyArtifact,
    walkthrough: ReviewWalkthroughArtifact,
    reviewer_lifecycle: ReviewerLifecycleReport,
    finishing_touches: FinishingTouchProposalArtifact,
    analyzer_catalog: AnalyzerCatalogArtifact,
    issue_workflow: IssueWorkflowReport,
}

fn review_product_bundle_from_review_state(
    review_state_dir: &Path,
    bounds: ReviewProductBounds,
) -> Result<ReviewProductBundle> {
    let review_report_path = review_state_dir.join("review-report.json");
    let review_dashboard_path = review_state_dir.join("review-dashboard.json");
    let inline_anchor_coverage_path = review_state_dir.join("inline-anchor-coverage.json");
    let review_report: ReviewRunReport = read_json_file(&review_report_path)?;
    let review_dashboard: ReviewDashboardReport = read_json_file(&review_dashboard_path)?;
    let change_request = review_report.plan.change_request.clone();
    let knowledge_base = KnowledgeBasePolicyArtifact {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        sources: vec![
            KnowledgeSource {
                id: "review-report".to_owned(),
                path: review_report_path.display().to_string(),
                digest: format!(
                    "finding-count:{}:effect-count:{}",
                    review_report.finding_count, review_report.effect_count
                ),
            },
            KnowledgeSource {
                id: "review-dashboard".to_owned(),
                path: review_dashboard_path.display().to_string(),
                digest: format!(
                    "anchors:{}:posted-comments:{}",
                    review_dashboard.total_anchor_count, review_dashboard.posted_comment_count
                ),
            },
            KnowledgeSource {
                id: "inline-anchor-coverage".to_owned(),
                path: inline_anchor_coverage_path.display().to_string(),
                digest: format!("files-with-anchors:{}", review_dashboard.files_with_anchors),
            },
        ],
        rules: vec![KnowledgeRule {
            id: "review-state-artifacts".to_owned(),
            summary: "Review product artifacts are derived from bounded review-orchestrate JSON outputs."
                .to_owned(),
            evidence_source_ids: vec![
                "review-report".to_owned(),
                "review-dashboard".to_owned(),
                "inline-anchor-coverage".to_owned(),
            ],
        }],
        bounded_learning: true,
    };
    knowledge_base.validate(bounds)?;
    let walkthrough = ReviewWalkthroughArtifact::from_findings(
        change_request.clone(),
        &review_report.plan.findings,
        bounds,
    )?;
    let reviewer_lifecycle = ReviewerLifecycleReport {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        change_request: change_request.clone(),
        reviewers: vec![ReviewerLifecycleEntry {
            reviewer: "operator".to_owned(),
            state: if review_report.finding_count == 0 {
                ReviewerLifecycleState::Approved
            } else {
                ReviewerLifecycleState::WaitingForChanges
            },
            evidence: format!(
                "review-dashboard reported {} finding(s), {} escalation note(s), and {} posted comment(s)",
                review_dashboard.finding_count,
                review_dashboard.escalation_note_count,
                review_dashboard.posted_comment_count
            ),
        }],
        required_reviewers_satisfied: review_report.finding_count == 0,
    };
    reviewer_lifecycle.validate(bounds)?;
    let finishing_touches = finishing_touches_from_review_report(&review_report, change_request.clone(), bounds)?;
    let analyzer_catalog = analyzer_catalog_from_review_report(&review_report, bounds)?;
    let issue_workflow = issue_workflow_from_review_report(&review_report, change_request, bounds)?;
    Ok(ReviewProductBundle {
        knowledge_base,
        walkthrough,
        reviewer_lifecycle,
        finishing_touches,
        analyzer_catalog,
        issue_workflow,
    })
}

fn sample_review_product_bundle(bounds: ReviewProductBounds) -> Result<ReviewProductBundle> {
    let change_request = sample_review_product_change_request();
    let knowledge_base = sample_knowledge_base_artifact(bounds)?;
    let walkthrough = ReviewWalkthroughArtifact {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        change_request: change_request.clone(),
        summary: "Operator walkthrough for the current Remora dogfood slice.".to_owned(),
        sections: vec![
            remora_core::WalkthroughSection {
                title: "What changed".to_owned(),
                body: "Review product artifacts are emitted as durable JSON for operator inspection."
                    .to_owned(),
            },
            remora_core::WalkthroughSection {
                title: "Why it matters".to_owned(),
                body: "The sample surface is now dogfoodable by cron, tests, and humans."
                    .to_owned(),
            },
        ],
        finding_ids: vec!["finding-review-product-artifact".to_owned()],
    };
    walkthrough.validate(bounds)?;
    let reviewer_lifecycle = ReviewerLifecycleReport {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        change_request: change_request.clone(),
        reviewers: vec![ReviewerLifecycleEntry {
            reviewer: "operator".to_owned(),
            state: ReviewerLifecycleState::Requested,
            evidence: "sample report requires human review before any mutation".to_owned(),
        }],
        required_reviewers_satisfied: false,
    };
    reviewer_lifecycle.validate(bounds)?;
    let finishing_touches = FinishingTouchProposalArtifact {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        change_request: change_request.clone(),
        proposals: vec![FinishingTouchProposal {
            id: "finish-review-product-docs".to_owned(),
            kind: FinishingTouchKind::Documentation,
            rationale: "Document the generated artifact paths before promoting to a live surface."
                .to_owned(),
            patch_path: "docs/review-product.md".to_owned(),
        }],
        apply_requires_operator_confirmation: true,
    };
    finishing_touches.validate(bounds)?;
    let analyzer_catalog = AnalyzerCatalogArtifact {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        analyzers: vec![AnalyzerDescriptor {
            id: "remora-dogfood-review-gaps".to_owned(),
            signal_kind: AnalyzerSignalKind::Quality,
            command_profile: "nix build .#checks.x86_64-linux.dogfood-review-gaps --no-link -L"
                .to_owned(),
            read_only: true,
        }],
        normalized_findings: vec![AnalyzerFinding {
            analyzer_id: "remora-dogfood-review-gaps".to_owned(),
            severity: ReviewSeverity::Info,
            summary: "Use the dogfood gate as read-only review-product evidence.".to_owned(),
            evidence: "report-only analyzer catalog entry".to_owned(),
        }],
    };
    analyzer_catalog.validate(bounds)?;
    let issue_workflow = IssueWorkflowReport {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        change_request,
        actions: vec![IssueWorkflowAction {
            kind: IssueWorkflowActionKind::Plan,
            title: "Promote review product artifacts to an operator dashboard".to_owned(),
            body: "Track the follow-up from static JSON artifacts to a richer UI or chat surface."
                .to_owned(),
            labels: vec!["remora".to_owned(), "review-product".to_owned()],
        }],
        dry_run: true,
    };
    issue_workflow.validate(bounds)?;
    Ok(ReviewProductBundle {
        knowledge_base,
        walkthrough,
        reviewer_lifecycle,
        finishing_touches,
        analyzer_catalog,
        issue_workflow,
    })
}

fn finishing_touches_from_review_report(
    review_report: &ReviewRunReport,
    change_request: ChangeRequestRef,
    bounds: ReviewProductBounds,
) -> Result<FinishingTouchProposalArtifact> {
    let proposals = review_report
        .plan
        .findings
        .iter()
        .enumerate()
        .filter_map(|(index, finding)| {
            finding.suggested_remediation.as_ref().map(|remediation| FinishingTouchProposal {
                id: format!("review-finding-{index}-remediation"),
                kind: FinishingTouchKind::Simplification,
                rationale: remediation.clone(),
                patch_path: finding
                    .file_path
                    .clone()
                    .unwrap_or_else(|| "review-report.json".to_owned()),
            })
        })
        .take(bounds.max_items as usize)
        .collect();
    let artifact = FinishingTouchProposalArtifact {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        change_request,
        proposals,
        apply_requires_operator_confirmation: true,
    };
    artifact.validate(bounds)?;
    Ok(artifact)
}

fn analyzer_catalog_from_review_report(
    review_report: &ReviewRunReport,
    bounds: ReviewProductBounds,
) -> Result<AnalyzerCatalogArtifact> {
    let artifact = AnalyzerCatalogArtifact {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        analyzers: vec![AnalyzerDescriptor {
            id: "remora-review-orchestrate".to_owned(),
            signal_kind: AnalyzerSignalKind::Quality,
            command_profile: "remora review-orchestrate".to_owned(),
            read_only: true,
        }],
        normalized_findings: review_report
            .plan
            .findings
            .iter()
            .take(bounds.max_items as usize)
            .map(|finding| AnalyzerFinding {
                analyzer_id: "remora-review-orchestrate".to_owned(),
                severity: finding.severity,
                summary: finding.message.clone(),
                evidence: finding
                    .file_path
                    .clone()
                    .unwrap_or_else(|| finding.category.clone()),
            })
            .collect(),
    };
    artifact.validate(bounds)?;
    Ok(artifact)
}

fn issue_workflow_from_review_report(
    review_report: &ReviewRunReport,
    change_request: ChangeRequestRef,
    bounds: ReviewProductBounds,
) -> Result<IssueWorkflowReport> {
    let actions = if review_report.finding_count == 0 {
        Vec::new()
    } else {
        vec![IssueWorkflowAction {
            kind: IssueWorkflowActionKind::Plan,
            title: format!(
                "Review follow-up for {} finding(s)",
                review_report.finding_count
            ),
            body: format!(
                "Derived from review-report.json for change request {} with {} effect(s).",
                review_report.change_request_id, review_report.effect_count
            ),
            labels: vec!["remora".to_owned(), "review-follow-up".to_owned()],
        }]
    };
    let artifact = IssueWorkflowReport {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        change_request,
        actions,
        dry_run: true,
    };
    artifact.validate(bounds)?;
    Ok(artifact)
}

fn sample_review_product_change_request() -> ChangeRequestRef {
    ChangeRequestRef {
        id: "review-product-dogfood".to_owned(),
        title: "Dogfood review product artifacts".to_owned(),
        source_branch: "remora/review-product".to_owned(),
        target_branch: "main".to_owned(),
    }
}

fn sample_knowledge_base_artifact(
    bounds: ReviewProductBounds,
) -> Result<KnowledgeBasePolicyArtifact> {
    let artifact = KnowledgeBasePolicyArtifact {
        schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
        sources: vec![KnowledgeSource {
            id: "remora-workflow".to_owned(),
            path: "docs/operator-policy.md".to_owned(),
            digest: "sha256:review-product-sample".to_owned(),
        }],
        rules: vec![KnowledgeRule {
            id: "bounded-artifacts".to_owned(),
            summary: "Prefer bounded JSON artifacts before adding mutable product surfaces."
                .to_owned(),
            evidence_source_ids: vec!["remora-workflow".to_owned()],
        }],
        bounded_learning: true,
    };
    artifact.validate(bounds)?;
    Ok(artifact)
}

fn run_review_fetch(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let config_path = require_path(&options, "--config")?;
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    let change_request_id =
        options
            .string_value("--change-request")
            .ok_or(remora_core::Error::InvalidPolicy {
                field: "review_fetch.change_request",
                reason: "review-fetch requires --change-request <id>".to_owned(),
            })?;
    validate_non_empty_cli("review_fetch.change_request", change_request_id)?;
    let input = fetch_review_input_from_provider(
        &config,
        change_request_id,
        observed_at_unix_ms(&options)?,
    )?;
    if let Some(output_path) = options.path_value("--output")? {
        let coverage_path = output_path.with_file_name("inline-anchor-coverage.json");
        write_json_file(&output_path, &input)?;
        write_json_file(
            &coverage_path,
            &inline_anchor_coverage_report("review-fetch", &input)?,
        )?;
        to_json(&ReviewFetchReport {
            command: "review-fetch".to_owned(),
            status: "written".to_owned(),
            review_input_path: output_path.display().to_string(),
            inline_anchor_coverage_path: coverage_path.display().to_string(),
        })
    } else {
        to_json(&input)
    }
}

fn inline_anchor_coverage_report(
    command: &str,
    input: &CodeReviewInput,
) -> Result<InlineAnchorCoverageReport> {
    let mut files = Vec::with_capacity(input.diff.files.len());
    let mut files_with_anchors = 0_u32;
    let mut total_anchor_count = 0_u32;
    let mut left_anchor_count = 0_u32;
    let mut right_anchor_count = 0_u32;

    for file in &input.diff.files {
        let mut file_left_count = 0_u32;
        let mut file_right_count = 0_u32;
        for anchor in &file.inline_anchors {
            match anchor.side {
                ReviewInlineSide::Left => file_left_count = file_left_count.saturating_add(1),
                ReviewInlineSide::Right => file_right_count = file_right_count.saturating_add(1),
            }
        }
        let file_total_count = bounded_u32(file.inline_anchors.len())?;
        if file_total_count > 0 {
            files_with_anchors = files_with_anchors.saturating_add(1);
        }
        total_anchor_count = total_anchor_count.saturating_add(file_total_count);
        left_anchor_count = left_anchor_count.saturating_add(file_left_count);
        right_anchor_count = right_anchor_count.saturating_add(file_right_count);
        files.push(InlineAnchorFileCoverage {
            path: file.path.clone(),
            total_anchor_count: file_total_count,
            left_anchor_count: file_left_count,
            right_anchor_count: file_right_count,
        });
    }

    Ok(InlineAnchorCoverageReport {
        command: command.to_owned(),
        provider: input.repository.forge,
        repository: input.repository.clone(),
        change_request_id: input.change_request.id.clone(),
        file_count: bounded_u32(input.diff.files.len())?,
        files_with_anchors,
        total_anchor_count,
        left_anchor_count,
        right_anchor_count,
        files,
    })
}

fn review_escalation_reason_code(reason: &str) -> ReviewEscalationReasonCode {
    match reason {
        "requested inline review comment could not be anchored" => {
            ReviewEscalationReasonCode::UnanchoredInlineComment
        }
        "review finding below confidence threshold" => {
            ReviewEscalationReasonCode::LowConfidenceFinding
        }
        "CI repair attempt limit reached" => ReviewEscalationReasonCode::CiRepairLimitReached,
        _ => ReviewEscalationReasonCode::Unknown,
    }
}

fn review_escalation_notes(effects: &[Effect]) -> Result<Vec<ReviewEscalationNote>> {
    let mut notes = Vec::with_capacity(effects.len());
    for effect in effects {
        if let Effect::EscalateReview { reason, findings } = effect {
            let mut summaries = Vec::with_capacity(findings.len());
            for finding in findings {
                summaries.push(ReviewEscalationFindingSummary {
                    category: finding.category.clone(),
                    file_path: finding.file_path.clone(),
                    line_start: finding.line_range.map(|range| range.start),
                    line_end: finding.line_range.map(|range| range.end),
                });
            }
            notes.push(ReviewEscalationNote {
                reason: reason.clone(),
                reason_code: review_escalation_reason_code(reason),
                finding_count: bounded_u32(findings.len())?,
                findings: summaries,
            });
        }
    }
    Ok(notes)
}

fn review_escalation_reason_code_counts(
    notes: &[ReviewEscalationNote],
) -> Vec<ReviewEscalationReasonCodeCount> {
    let mut unanchored_inline_comment_count = 0_u32;
    let mut low_confidence_finding_count = 0_u32;
    let mut ci_repair_limit_reached_count = 0_u32;
    let mut unknown_count = 0_u32;
    for note in notes {
        match note.reason_code {
            ReviewEscalationReasonCode::UnanchoredInlineComment => {
                unanchored_inline_comment_count = unanchored_inline_comment_count.saturating_add(1);
            }
            ReviewEscalationReasonCode::LowConfidenceFinding => {
                low_confidence_finding_count = low_confidence_finding_count.saturating_add(1);
            }
            ReviewEscalationReasonCode::CiRepairLimitReached => {
                ci_repair_limit_reached_count = ci_repair_limit_reached_count.saturating_add(1);
            }
            ReviewEscalationReasonCode::Unknown => {
                unknown_count = unknown_count.saturating_add(1);
            }
        }
    }
    let mut counts = Vec::with_capacity(4);
    if unanchored_inline_comment_count > 0 {
        counts.push(ReviewEscalationReasonCodeCount {
            reason_code: ReviewEscalationReasonCode::UnanchoredInlineComment,
            count: unanchored_inline_comment_count,
        });
    }
    if low_confidence_finding_count > 0 {
        counts.push(ReviewEscalationReasonCodeCount {
            reason_code: ReviewEscalationReasonCode::LowConfidenceFinding,
            count: low_confidence_finding_count,
        });
    }
    if ci_repair_limit_reached_count > 0 {
        counts.push(ReviewEscalationReasonCodeCount {
            reason_code: ReviewEscalationReasonCode::CiRepairLimitReached,
            count: ci_repair_limit_reached_count,
        });
    }
    if unknown_count > 0 {
        counts.push(ReviewEscalationReasonCodeCount {
            reason_code: ReviewEscalationReasonCode::Unknown,
            count: unknown_count,
        });
    }
    debug_assert!(counts.len() <= 4);
    debug_assert!(notes.len() <= usize::try_from(u32::MAX).unwrap_or(usize::MAX));
    counts
}

fn review_policy_from_config(config: &OperatorConfig) -> ReviewPolicy {
    ReviewPolicy {
        publish_inline_comments: config.forge_capabilities.inline_review_comments,
        allow_summary_fallback: true,
        request_hermes_for_complex_diff: true,
        min_comment_confidence: config.review.min_confidence_to_comment,
        max_repair_attempts: config.bounds.max_retry_attempts,
    }
}

fn observed_at_unix_ms(options: &ParsedOptions<'_>) -> Result<u64> {
    if let Some(value) = options.u64_value("--observed-at-unix-ms")? {
        return Ok(value);
    }
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| remora_core::Error::InvalidPolicy {
            field: "review_fetch.observed_at_unix_ms",
            reason: error.to_string(),
        })?;
    Ok(u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
}

fn run_review_orchestrate(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let state_dir = require_path(&options, "--state-dir")?;
    let config_path = require_path(&options, "--config")?;
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "--state-dir",
        reason: error.to_string(),
    })?;

    let input_path = options.path_value("--input")?;
    let change_request_id = options.string_value("--change-request");
    let input_source = match (input_path.as_ref(), change_request_id) {
        (Some(_), None) => "input-file",
        (None, Some(_)) => "provider-fetch",
        (Some(_), Some(_)) => {
            return invalid_policy(
                "review_orchestrate.input_source",
                "review-orchestrate requires exactly one of --input or --change-request",
            );
        }
        (None, None) => {
            return invalid_policy(
                "review_orchestrate.input_source",
                "review-orchestrate requires exactly one of --input or --change-request",
            );
        }
    };
    let publish_mode = parse_review_publish_stage_mode(&options)?;
    let hermes_mode = parse_reasoning_stage_mode(&options)?;
    let input = if let Some(path) = input_path {
        read_json_file(&path)?
    } else {
        let id = change_request_id.ok_or(remora_core::Error::InvalidPolicy {
            field: "review_orchestrate.change_request",
            reason: "missing change-request id".to_owned(),
        })?;
        fetch_review_input_from_provider(&config, id, observed_at_unix_ms(&options)?)?
    };
    if input.bounds != config.bounds {
        return invalid_policy(
            "review_orchestrate.config.bounds",
            "review input bounds must match operator config bounds",
        );
    }

    let forge_capabilities = input.forge_capabilities;
    let mut stages = Vec::with_capacity(7);
    let review_input_path = state_dir.join("review-input.json");
    let inline_anchor_coverage_path = state_dir.join("inline-anchor-coverage.json");
    let inline_anchor_coverage = inline_anchor_coverage_report("review-orchestrate", &input)?;
    write_json_file(&review_input_path, &input)?;
    write_json_file(&inline_anchor_coverage_path, &inline_anchor_coverage)?;
    stages.push(orchestration_stage("review-input", &review_input_path));
    stages.push(orchestration_stage(
        "inline-anchor-coverage",
        &inline_anchor_coverage_path,
    ));

    let plan = plan_code_review_run(input)?;
    let hermes_requests = extract_reasoning_requests("review-orchestrate", &plan.effects)?;
    let hermes_requests_path = state_dir.join("review-hermes-requests.json");
    write_json_file(&hermes_requests_path, &hermes_requests)?;
    stages.push(orchestration_stage(
        "review-hermes-requests",
        &hermes_requests_path,
    ));

    let hermes_report = if let Some(mode) = hermes_mode {
        let hermes_config =
            reasoning_cli_config_from_options(&options, config.bounds, Some(&config.reasoning))?;
        let client = ReasoningCliClient::new(hermes_config);
        let report = run_reasoning_stage(&client, &hermes_requests, mode)?;
        let path = state_dir.join("review-hermes-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("review-hermes", &path));
        fail_closed_on_reasoning_stage_failure(&report)?;
        Some((path.display().to_string(), report))
    } else {
        None
    };

    let publication_report = if let Some(mode) = publish_mode {
        let report = match mode {
            PublishStageMode::DryRun => {
                publish_review_effects_dry_run(&plan.repository, forge_capabilities, &plan.effects)?
            }
            PublishStageMode::Execute => {
                publish_review_effects_execute(&plan.repository, Some(&config), &plan.effects)?
            }
        };
        let path = state_dir.join("review-publish-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("review-publish", &path));
        Some((path.display().to_string(), report))
    } else {
        None
    };

    let escalation_notes = review_escalation_notes(&plan.effects)?;
    let escalation_reason_code_counts = review_escalation_reason_code_counts(&escalation_notes);
    let report = ReviewRunReport {
        command: "review".to_owned(),
        mode: "orchestrate".to_owned(),
        repository: plan.repository.clone(),
        change_request_id: plan.change_request.id.clone(),
        finding_count: bounded_u32(plan.findings.len())?,
        effect_count: bounded_u32(plan.effects.len())?,
        escalation_note_count: bounded_u32(escalation_notes.len())?,
        escalation_reason_code_counts,
        escalation_notes,
        plan,
        hermes_requests,
        hermes_report: hermes_report.as_ref().map(|(_path, report)| report.clone()),
        publication_report: publication_report
            .as_ref()
            .map(|(_path, report)| report.clone()),
    };
    let review_report_path = state_dir.join("review-report.json");
    write_json_file(&review_report_path, &report)?;
    stages.push(orchestration_stage("review", &review_report_path));

    let publish_report_path = publication_report
        .as_ref()
        .map(|(path, _report)| path.as_str());
    let review_dashboard_path = state_dir.join("review-dashboard.json");
    let review_dashboard = review_dashboard_report(
        &review_report_path,
        &inline_anchor_coverage_path,
        publish_report_path,
        &report,
        &inline_anchor_coverage,
    );
    write_json_file(&review_dashboard_path, &review_dashboard)?;
    stages.push(orchestration_stage(
        "review-dashboard",
        &review_dashboard_path,
    ));

    write_review_product_report(&state_dir, Some(&state_dir))?;
    let review_product_report_path = state_dir.join("review-product-report.json");
    stages.push(orchestration_stage(
        "review-product-report",
        &review_product_report_path,
    ));

    let orchestration_report = ReviewOrchestrationReport {
        command: "review-orchestrate".to_owned(),
        input_source: input_source.to_owned(),
        state_dir: state_dir.display().to_string(),
        review_input_path: review_input_path.display().to_string(),
        inline_anchor_coverage_path: inline_anchor_coverage_path.display().to_string(),
        review_report_path: review_report_path.display().to_string(),
        review_dashboard_path: review_dashboard_path.display().to_string(),
        review_product_report_path: review_product_report_path.display().to_string(),
        review_product_template_path: Some(REVIEW_PRODUCT_TEMPLATE_PATH.to_owned()),
        hermes_requests_path: hermes_requests_path.display().to_string(),
        hermes_report_path: hermes_report.map(|(path, _report)| path),
        publish_report_path: publication_report.map(|(path, _report)| path),
        stage_count: bounded_u32(stages.len())?,
        stages,
    };
    let orchestration_report_path = state_dir.join("review-orchestration-report.json");
    write_json_file(&orchestration_report_path, &orchestration_report)?;
    to_json(&orchestration_report)
}

fn run_extraction_radar(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let config_path = require_path(&options, "--config")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let config: ExtractionRadarConfigFile = read_json_file(&config_path)?;
    let bounds = config
        .bounds
        .unwrap_or_else(ExtractionRadarBounds::conservative_default);
    bounds.validate()?;
    validate_non_empty_cli(
        "extraction_radar.scanner_output_path",
        &config.scanner_output_path,
    )?;
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "extraction_radar.state_dir",
        reason: error.to_string(),
    })?;

    let reasoning_mode = parse_reasoning_stage_mode(&options)?;
    let reasoning_bounds = config
        .reasoning_bounds
        .unwrap_or_else(RunBounds::conservative_default);
    reasoning_bounds.validate()?;
    let scanner_output_path = PathBuf::from(&config.scanner_output_path);
    let scanner_report = read_extraction_scanner_report(&scanner_output_path, bounds)?;
    let mut stages = Vec::with_capacity(6);
    let input_path = state_dir.join("extraction-radar-input.json");
    let candidates_path = state_dir.join("extraction-candidates.json");
    let report_path = state_dir.join("extraction-report.json");
    let dashboard_path = state_dir.join("extraction-dashboard.json");
    let reasoning_requests_path = state_dir.join("extraction-reasoning-requests.json");
    let reasoning_report_path = state_dir.join("extraction-reasoning-report.json");

    let input = ExtractionRadarInputArtifact {
        command: "extraction-radar".to_owned(),
        scanner_output_path: config.scanner_output_path,
        backend: scanner_report.backend.clone(),
        bounds,
    };
    let candidates = extraction_candidates_artifact(&scanner_report.report)?;
    let dashboard = extraction_dashboard_report(
        &scanner_report.backend,
        &scanner_report.report,
        &input_path,
        &candidates_path,
        &report_path,
    )?;

    write_json_file(&input_path, &input)?;
    stages.push(orchestration_stage("extraction-radar-input", &input_path));
    write_json_file(&candidates_path, &candidates)?;
    stages.push(orchestration_stage(
        "extraction-candidates",
        &candidates_path,
    ));
    write_json_file(&report_path, &scanner_report.report)?;
    stages.push(orchestration_stage("extraction-report", &report_path));
    write_json_file(&dashboard_path, &dashboard)?;
    stages.push(orchestration_stage("extraction-dashboard", &dashboard_path));

    let reasoning_requests = extraction_reasoning_requests(
        "extraction-radar",
        &scanner_report.report,
        reasoning_bounds,
    )?;
    write_json_file(&reasoning_requests_path, &reasoning_requests)?;
    stages.push(orchestration_stage(
        "extraction-reasoning-requests",
        &reasoning_requests_path,
    ));

    let reasoning_report_path_text = if let Some(mode) = reasoning_mode {
        let hermes_config = reasoning_cli_config_from_options(&options, reasoning_bounds, None)?;
        let client = ReasoningCliClient::new(hermes_config);
        let report = run_reasoning_stage(&client, &reasoning_requests, mode)?;
        write_json_file(&reasoning_report_path, &report)?;
        stages.push(orchestration_stage(
            "extraction-reasoning",
            &reasoning_report_path,
        ));
        fail_closed_on_reasoning_stage_failure(&report)?;
        Some(reasoning_report_path.display().to_string())
    } else {
        None
    };

    let report = ExtractionRadarOrchestrationReport {
        command: "extraction-radar".to_owned(),
        mode: extraction_radar_mode(reasoning_mode).to_owned(),
        state_dir: state_dir.display().to_string(),
        input_artifact_path: input_path.display().to_string(),
        candidates_artifact_path: candidates_path.display().to_string(),
        report_artifact_path: report_path.display().to_string(),
        dashboard_artifact_path: dashboard_path.display().to_string(),
        reasoning_requests_path: Some(reasoning_requests_path.display().to_string()),
        reasoning_report_path: reasoning_report_path_text,
        stage_count: bounded_u32(stages.len())?,
        stages,
    };
    to_json(&report)
}

fn extraction_radar_mode(reasoning_mode: Option<ReasoningStageMode>) -> &'static str {
    match reasoning_mode {
        Some(ReasoningStageMode::DryRun) => "reasoning-dry-run",
        Some(ReasoningStageMode::Execute) => "reasoning-execute",
        None => "report-only",
    }
}

fn extraction_reasoning_requests(
    command: &str,
    report: &ExtractionRadarReport,
    bounds: RunBounds,
) -> Result<ReasoningRequestsArtifact> {
    let mut requests = Vec::new();
    let max_requests = bounds.max_update_batch_size as usize;
    for (index, candidate) in report.candidates.iter().take(max_requests).enumerate() {
        requests.push(ReasoningRequestArtifact {
            effect_index: bounded_u32(index)?,
            request: extraction_reasoning_request(candidate, bounds)?,
        });
    }
    Ok(ReasoningRequestsArtifact {
        command: command.to_owned(),
        request_count: bounded_u32(requests.len())?,
        requests,
    })
}

fn extraction_reasoning_request(
    candidate: &ExtractionCandidate,
    bounds: RunBounds,
) -> Result<HermesRequest> {
    let context =
        serde_json::to_string(candidate).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "extraction_radar.reasoning_context",
            reason: error.to_string(),
        })?;
    Ok(HermesRequest {
        purpose: remora_core::HermesPurpose::ClassifyExtractionCandidate,
        prompt: extraction_reasoning_prompt(candidate),
        context,
        response_schema: extraction_reasoning_response_schema(),
        max_context_bytes: bounds.max_release_note_context_bytes,
        max_attempts: bounds.max_retry_attempts,
    })
}

fn extraction_reasoning_prompt(candidate: &ExtractionCandidate) -> String {
    format!(
        "Classify extraction candidate `{}`. Decide whether the matched code should become a shared library abstraction, remain separate, document a pattern, or require human review. Use only the bounded JSON context and return the required typed JSON response.",
        candidate.cluster_id
    )
}

fn extraction_reasoning_response_schema() -> String {
    "HermesResponse::ExtractionClassification({cluster_id,classification,confidence_ppm,summary,evidence,requires_human})".to_owned()
}

fn extraction_candidates_artifact(
    report: &ExtractionRadarReport,
) -> Result<ExtractionCandidatesArtifact> {
    Ok(ExtractionCandidatesArtifact {
        schema_version: "remora.extraction-candidates.v1".to_owned(),
        command: "extraction-radar".to_owned(),
        candidate_count: bounded_u32(report.candidates.len())?,
        excluded_count: bounded_u32(report.excluded_candidates.len())?,
        candidates: report.candidates.clone(),
        excluded_candidates: report.excluded_candidates.clone(),
    })
}

fn extraction_dashboard_report(
    backend: &str,
    report: &ExtractionRadarReport,
    input_path: &Path,
    candidates_path: &Path,
    report_path: &Path,
) -> Result<ExtractionRadarDashboard> {
    Ok(ExtractionRadarDashboard {
        command: "extraction-radar".to_owned(),
        backend: backend.to_owned(),
        candidate_count: report.summary.candidate_count,
        high_confidence_extraction_count: report.summary.high_confidence_count,
        repo_spread: report.summary.repository_count,
        excluded_cluster_counts: extraction_exclusion_counts(report)?,
        source_artifact_paths: vec![
            input_path.display().to_string(),
            candidates_path.display().to_string(),
            report_path.display().to_string(),
        ],
    })
}

fn extraction_exclusion_counts(
    report: &ExtractionRadarReport,
) -> Result<Vec<ExtractionExclusionCount>> {
    let mut counts = Vec::new();
    for candidate in &report.excluded_candidates {
        if let Some(reason) = candidate.exclusion_reason {
            add_extraction_exclusion_count(&mut counts, reason)?;
        }
    }
    Ok(counts)
}

fn add_extraction_exclusion_count(
    counts: &mut Vec<ExtractionExclusionCount>,
    reason: ExtractionExclusionReason,
) -> Result<()> {
    if let Some(count) = counts.iter_mut().find(|count| count.reason == reason) {
        count.count = checked_add_u32(count.count, 1)?;
    } else {
        counts.push(ExtractionExclusionCount { reason, count: 1 });
    }
    Ok(())
}

fn run_tigerstyle_radar(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "sample") {
        let sample_args = args.get(1..).ok_or(remora_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing tigerstyle-radar sample arguments".to_owned(),
        })?;
        return run_tigerstyle_radar_sample(sample_args);
    }

    let options = parse_options(args)?;
    let config_path = require_path(&options, "--config")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let config: TigerstyleRadarConfigFile = read_json_file(&config_path)?;
    let bounds = config
        .bounds
        .unwrap_or_else(TigerstyleRadarBounds::conservative_default);
    bounds.validate()?;
    let reasoning_mode = parse_reasoning_stage_mode(&options)?;
    let reasoning_bounds = config
        .reasoning_bounds
        .unwrap_or_else(RunBounds::conservative_default);
    reasoning_bounds.validate()?;
    validate_non_empty_cli("tigerstyle_radar.repository_root", &config.repository_root)?;
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "tigerstyle_radar.state_dir",
        reason: error.to_string(),
    })?;

    let policy = config
        .policy
        .clone()
        .unwrap_or_else(TigerstyleThresholdPolicy::smoke);
    let repository_root = PathBuf::from(&config.repository_root);
    let mut scanner_config = TigerstyleScannerConfig::default_for_repository(repository_root);
    scanner_config.policy = policy.clone();
    scanner_config.bounds = bounds;
    scanner_config.tool_version = config.tool_version.clone();
    if let Some(command_args) = config.command_args.clone() {
        scanner_config.command_args = command_args;
    }
    let scanner_report = if let Some(fixture_path) = &config.fixture_path {
        read_tigerstyle_fixture_report(&PathBuf::from(fixture_path), policy.clone(), bounds)?
    } else {
        run_tigerstyle_scanner(&scanner_config)?
    };

    let mut stages = Vec::with_capacity(6);
    let input_path = state_dir.join("tigerstyle-radar-input.json");
    let findings_path = state_dir.join("tigerstyle-findings.json");
    let report_path = state_dir.join("tigerstyle-report.json");
    let dashboard_path = state_dir.join("tigerstyle-dashboard.json");
    let reasoning_requests_path = state_dir.join("tigerstyle-reasoning-requests.json");
    let reasoning_report_path = state_dir.join("tigerstyle-reasoning-report.json");

    let input = TigerstyleRadarInputArtifact {
        command: "tigerstyle-radar".to_owned(),
        repository_root: config.repository_root,
        fixture_path: config.fixture_path,
        backend: scanner_report.backend.clone(),
        command_args: scanner_config.command_args,
        tool_version: scanner_config.tool_version,
        policy,
        bounds,
    };
    let findings = tigerstyle_findings_artifact(&scanner_report.report)?;
    let dashboard = tigerstyle_dashboard_report(
        &scanner_report.backend,
        &scanner_report.report,
        &input_path,
        &findings_path,
        &report_path,
    );

    write_json_file(&input_path, &input)?;
    stages.push(orchestration_stage("tigerstyle-radar-input", &input_path));
    write_json_file(&findings_path, &findings)?;
    stages.push(orchestration_stage("tigerstyle-findings", &findings_path));
    write_json_file(&report_path, &scanner_report.report)?;
    stages.push(orchestration_stage("tigerstyle-report", &report_path));
    write_json_file(&dashboard_path, &dashboard)?;
    stages.push(orchestration_stage("tigerstyle-dashboard", &dashboard_path));

    let reasoning_requests = tigerstyle_reasoning_requests(
        "tigerstyle-radar",
        &scanner_report.report,
        reasoning_bounds,
    )?;
    write_json_file(&reasoning_requests_path, &reasoning_requests)?;
    stages.push(orchestration_stage(
        "tigerstyle-reasoning-requests",
        &reasoning_requests_path,
    ));

    let reasoning_report_path_text = if let Some(mode) = reasoning_mode {
        let hermes_config = reasoning_cli_config_from_options(&options, reasoning_bounds, None)?;
        let client = ReasoningCliClient::new(hermes_config);
        let report = run_reasoning_stage(&client, &reasoning_requests, mode)?;
        write_json_file(&reasoning_report_path, &report)?;
        stages.push(orchestration_stage(
            "tigerstyle-reasoning",
            &reasoning_report_path,
        ));
        fail_closed_on_reasoning_stage_failure(&report)?;
        Some(reasoning_report_path.display().to_string())
    } else {
        None
    };

    let report = TigerstyleRadarOrchestrationReport {
        command: "tigerstyle-radar".to_owned(),
        mode: tigerstyle_radar_mode(reasoning_mode).to_owned(),
        state_dir: state_dir.display().to_string(),
        input_artifact_path: input_path.display().to_string(),
        findings_artifact_path: findings_path.display().to_string(),
        report_artifact_path: report_path.display().to_string(),
        dashboard_artifact_path: dashboard_path.display().to_string(),
        reasoning_requests_path: Some(reasoning_requests_path.display().to_string()),
        reasoning_report_path: reasoning_report_path_text,
        stage_count: bounded_u32(stages.len())?,
        stages,
    };
    to_json(&report)
}

fn run_tigerstyle_radar_sample(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let config = tigerstyle_radar_sample_from_options(&options)?;
    validate_tigerstyle_radar_sample(&config)?;
    if let Some(output_path) = options.path_value("--output")? {
        write_json_file(&output_path, &config)?;
        let report = TigerstyleRadarSampleReport {
            command: "tigerstyle-radar sample".to_owned(),
            mode: "write".to_owned(),
            output_path: Some(output_path.display().to_string()),
            sample: config,
        };
        to_json(&report)
    } else {
        to_json(&config)
    }
}

fn tigerstyle_radar_sample_from_options(
    options: &ParsedOptions<'_>,
) -> Result<TigerstyleRadarConfigFile> {
    let repository_root = require_path(options, "--repository-root")?
        .display()
        .to_string();
    validate_non_empty_cli("tigerstyle_radar.repository_root", &repository_root)?;
    let fixture_path = options
        .path_value("--fixture-path")?
        .map(|path| path.display().to_string());
    if let Some(path) = &fixture_path {
        validate_non_empty_cli("tigerstyle_radar.fixture_path", path)?;
    }
    let tool_version = options.string_value("--tool-version").map(str::to_owned);
    if let Some(version) = &tool_version {
        validate_non_empty_cli("tigerstyle_radar.tool_version", version)?;
    }
    let profile = tigerstyle_profile_from_sample_option(
        options.string_value("--profile").unwrap_or("BoundaryFirst"),
    )?;
    let policy = TigerstyleThresholdPolicy {
        profile,
        max_error_findings: options.u32_value("--max-error-findings")?.unwrap_or(1),
        max_warning_findings: options.u32_value("--max-warning-findings")?.unwrap_or(3),
        fail_on_tool_failure: options.has_flag("--fail-on-tool-failure"),
    };
    Ok(TigerstyleRadarConfigFile {
        repository_root,
        fixture_path,
        tool_version,
        command_args: Some(vec![
            "cargo".to_owned(),
            "tigerstyle".to_owned(),
            "check".to_owned(),
            "--output-format".to_owned(),
            "json".to_owned(),
        ]),
        policy: Some(policy),
        bounds: Some(TigerstyleRadarBounds::conservative_default()),
        reasoning_bounds: Some(RunBounds::conservative_default()),
    })
}

fn validate_tigerstyle_radar_sample(config: &TigerstyleRadarConfigFile) -> Result<()> {
    validate_non_empty_cli("tigerstyle_radar.repository_root", &config.repository_root)?;
    if let Some(fixture_path) = &config.fixture_path {
        validate_non_empty_cli("tigerstyle_radar.fixture_path", fixture_path)?;
    }
    if let Some(tool_version) = &config.tool_version {
        validate_non_empty_cli("tigerstyle_radar.tool_version", tool_version)?;
    }
    config
        .bounds
        .unwrap_or_else(TigerstyleRadarBounds::conservative_default)
        .validate()?;
    config
        .reasoning_bounds
        .unwrap_or_else(RunBounds::conservative_default)
        .validate()?;
    Ok(())
}

fn tigerstyle_profile_from_sample_option(value: &str) -> Result<TigerstyleRolloutProfile> {
    match value {
        "Smoke" | "smoke" => Ok(TigerstyleRolloutProfile::Smoke),
        "BoundaryFirst" | "boundary-first" | "boundary_first" => {
            Ok(TigerstyleRolloutProfile::BoundaryFirst)
        }
        "InventoryOnly" | "inventory-only" | "inventory_only" => {
            Ok(TigerstyleRolloutProfile::InventoryOnly)
        }
        "HardGate" | "hard-gate" | "hard_gate" => Ok(TigerstyleRolloutProfile::HardGate),
        _ => invalid_policy(
            "--profile",
            format!("unsupported Tiger Style profile `{value}`"),
        ),
    }
}

fn tigerstyle_radar_mode(reasoning_mode: Option<ReasoningStageMode>) -> &'static str {
    match reasoning_mode {
        Some(ReasoningStageMode::DryRun) => "reasoning-dry-run",
        Some(ReasoningStageMode::Execute) => "reasoning-execute",
        None => "report-only",
    }
}

fn tigerstyle_reasoning_requests(
    command: &str,
    report: &TigerstyleQualityReport,
    bounds: RunBounds,
) -> Result<ReasoningRequestsArtifact> {
    let mut requests = Vec::new();
    let max_requests = bounds.max_update_batch_size as usize;
    for (index, finding) in report.findings.iter().take(max_requests).enumerate() {
        requests.push(ReasoningRequestArtifact {
            effect_index: bounded_u32(index)?,
            request: tigerstyle_reasoning_request(finding, bounds)?,
        });
    }
    Ok(ReasoningRequestsArtifact {
        command: command.to_owned(),
        request_count: bounded_u32(requests.len())?,
        requests,
    })
}

fn tigerstyle_reasoning_request(
    finding: &TigerstyleFinding,
    bounds: RunBounds,
) -> Result<HermesRequest> {
    let context =
        serde_json::to_string(finding).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "tigerstyle_radar.reasoning_context",
            reason: error.to_string(),
        })?;
    Ok(HermesRequest {
        purpose: remora_core::HermesPurpose::ClassifyTigerstyleFinding,
        prompt: tigerstyle_reasoning_prompt(finding),
        context,
        response_schema: tigerstyle_reasoning_response_schema(),
        max_context_bytes: bounds.max_release_note_context_bytes,
        max_attempts: bounds.max_retry_attempts,
    })
}

fn tigerstyle_reasoning_prompt(finding: &TigerstyleFinding) -> String {
    format!(
        "Classify Tiger Style finding `{}` in `{}`. Decide whether it should be fixed now, queued as refactor work, documented as an exception, or escalated for human review. Use only the bounded JSON context and return the required typed JSON response.",
        finding.lint, finding.file_path
    )
}

fn tigerstyle_reasoning_response_schema() -> String {
    "HermesResponse::TigerstyleFindingClassification({finding_id,classification,confidence_ppm,summary,evidence,requires_human})".to_owned()
}

fn tigerstyle_findings_artifact(
    report: &TigerstyleQualityReport,
) -> Result<TigerstyleFindingsArtifact> {
    Ok(TigerstyleFindingsArtifact {
        schema_version: "remora.tigerstyle-findings.v1".to_owned(),
        command: "tigerstyle-radar".to_owned(),
        finding_count: bounded_u32(report.findings.len())?,
        findings: report.findings.clone(),
    })
}

fn tigerstyle_dashboard_report(
    backend: &str,
    report: &TigerstyleQualityReport,
    input_path: &Path,
    findings_path: &Path,
    report_path: &Path,
) -> TigerstyleRadarDashboard {
    TigerstyleRadarDashboard {
        command: "tigerstyle-radar".to_owned(),
        backend: backend.to_owned(),
        alert_status: report.summary.alert_status,
        finding_count: report.summary.finding_count,
        error_count: report.summary.severity_counts.errors,
        warning_count: report.summary.severity_counts.warnings,
        file_count: report.summary.file_count,
        crate_count: report.summary.crate_count,
        truncated: report.summary.truncated,
        source_artifact_paths: vec![
            input_path.display().to_string(),
            findings_path.display().to_string(),
            report_path.display().to_string(),
        ],
    }
}

fn run_radar_correlate(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "sample") {
        let sample_args = args.get(1..).ok_or(remora_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing radar-correlate sample arguments".to_owned(),
        })?;
        return run_radar_correlate_sample(sample_args);
    }

    let options = parse_options(args)?;
    let config_path = require_path(&options, "--config")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let config: RadarCorrelateConfigFile = read_json_file(&config_path)?;
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "radar_correlation.state_dir",
        reason: error.to_string(),
    })?;

    let reasoning_mode = parse_reasoning_stage_mode(&options)?;
    let reasoning_bounds = config
        .reasoning_bounds
        .unwrap_or_else(RunBounds::conservative_default);
    reasoning_bounds.validate()?;
    let artifacts_config = radar_correlation_artifacts_config(config)?;
    let artifacts = build_radar_correlation_from_artifacts(&artifacts_config)?;
    let input_path = state_dir.join("radar-correlation-input.json");
    let overlaps_path = state_dir.join("radar-correlation-overlaps.json");
    let report_path = state_dir.join("radar-correlation-report.json");
    let dashboard_path = state_dir.join("radar-correlation-dashboard.json");
    let reasoning_requests_path = state_dir.join("radar-correlation-reasoning-requests.json");
    let reasoning_report_path = state_dir.join("radar-correlation-reasoning-report.json");
    let overlaps = radar_correlation_overlaps_artifact(&artifacts.report)?;
    let mut stages = Vec::with_capacity(6);

    write_json_file(&input_path, &artifacts.input)?;
    stages.push(orchestration_stage("radar-correlation-input", &input_path));
    write_json_file(&overlaps_path, &overlaps)?;
    stages.push(orchestration_stage(
        "radar-correlation-overlaps",
        &overlaps_path,
    ));
    write_json_file(&report_path, &artifacts)?;
    stages.push(orchestration_stage(
        "radar-correlation-report",
        &report_path,
    ));
    write_json_file(&dashboard_path, &artifacts.dashboard)?;
    stages.push(orchestration_stage(
        "radar-correlation-dashboard",
        &dashboard_path,
    ));

    let reasoning_requests = radar_correlation_reasoning_requests(
        "radar-correlate",
        &artifacts.report,
        reasoning_bounds,
    )?;
    write_json_file(&reasoning_requests_path, &reasoning_requests)?;
    stages.push(orchestration_stage(
        "radar-correlation-reasoning-requests",
        &reasoning_requests_path,
    ));
    let reasoning_report_path_text = if let Some(mode) = reasoning_mode {
        let hermes_config = reasoning_cli_config_from_options(&options, reasoning_bounds, None)?;
        let client = ReasoningCliClient::new(hermes_config);
        let report = run_reasoning_stage(&client, &reasoning_requests, mode)?;
        write_json_file(&reasoning_report_path, &report)?;
        stages.push(orchestration_stage(
            "radar-correlation-reasoning",
            &reasoning_report_path,
        ));
        fail_closed_on_reasoning_stage_failure(&report)?;
        Some(reasoning_report_path.display().to_string())
    } else {
        None
    };

    let report = RadarCorrelationOrchestrationReport {
        command: "radar-correlate".to_owned(),
        mode: radar_correlation_mode(reasoning_mode).to_owned(),
        state_dir: state_dir.display().to_string(),
        input_artifact_path: input_path.display().to_string(),
        overlaps_artifact_path: overlaps_path.display().to_string(),
        report_artifact_path: report_path.display().to_string(),
        dashboard_artifact_path: dashboard_path.display().to_string(),
        reasoning_requests_path: Some(reasoning_requests_path.display().to_string()),
        reasoning_report_path: reasoning_report_path_text,
        stage_count: bounded_u32(stages.len())?,
        stages,
    };
    to_json(&report)
}

fn run_radar_correlate_sample(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let config = radar_correlate_sample_from_options(&options)?;
    let artifacts_config = radar_correlation_artifacts_config(config.clone())?;
    artifacts_config.bounds.validate()?;
    artifacts_config.external_analysis_bounds.validate()?;
    if let Some(output_path) = options.path_value("--output")? {
        write_json_file(&output_path, &config)?;
        let report = RadarCorrelateSampleReport {
            command: "radar-correlate sample".to_owned(),
            mode: "write".to_owned(),
            output_path: Some(output_path.display().to_string()),
            sample: config,
        };
        to_json(&report)
    } else {
        to_json(&config)
    }
}

fn radar_correlate_sample_from_options(
    options: &ParsedOptions<'_>,
) -> Result<RadarCorrelateConfigFile> {
    let extraction_candidates_path = require_path(options, "--extraction-candidates")?
        .display()
        .to_string();
    let tigerstyle_repository_id = options
        .string_value("--tigerstyle-repository-id")
        .unwrap_or("repo-a");
    validate_non_empty_cli(
        "radar_correlation.tigerstyle.repository_id",
        tigerstyle_repository_id,
    )?;
    let tigerstyle_path = require_path(options, "--tigerstyle-findings")?
        .display()
        .to_string();
    let external_analysis = if let Some(path) = options.path_value("--external-analysis")? {
        vec![RadarCorrelateExternalAnalysisSourceConfig {
            path: path.display().to_string(),
        }]
    } else {
        Vec::new()
    };
    Ok(RadarCorrelateConfigFile {
        extraction_candidates_path,
        tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
            repository_id: tigerstyle_repository_id.to_owned(),
            path: tigerstyle_path,
        }],
        external_analysis,
        external_analysis_bounds: Some(ExternalAnalysisBounds::conservative_default()),
        policy: Some(RadarCorrelationPolicy::conservative_default()),
        bounds: Some(RadarCorrelationBounds::conservative_default()),
        reasoning_bounds: Some(RunBounds::conservative_default()),
        max_artifact_bytes: options
            .u32_value("--max-artifact-bytes")?
            .or(Some(1024 * 1024)),
        max_dashboard_candidate_ids: options
            .u32_value("--max-dashboard-candidate-ids")?
            .or(Some(8)),
    })
}

fn run_pipeline(args: &[String]) -> Result<String> {
    match args.first().map(String::as_str) {
        Some("help" | "--help" | "-h") | None => Ok(pipeline_help_text()),
        Some("sample") => run_radar_demo(rest_args(args)?),
        Some("contracts") => run_pipeline_contracts(rest_args(args)?),
        Some("lint") => run_pipeline_lint(rest_args(args)?),
        Some("run") => run_pipeline_run(rest_args(args)?),
        Some("summarize") => run_pipeline_summarize(rest_args(args)?),
        Some("sarif") => run_pipeline_sarif(rest_args(args)?),
        Some(unknown) => invalid_policy(
            "pipeline.command",
            format!("unsupported pipeline command `{unknown}`"),
        ),
    }
}

fn run_pipeline_contracts(args: &[String]) -> Result<String> {
    if !args.is_empty() {
        return invalid_policy("pipeline.contracts.argument", "pipeline contracts accepts no arguments");
    }
    let report = PipelineContractsReport {
        command: "pipeline contracts".to_owned(),
        status: "available".to_owned(),
        schema_version: PIPELINE_TEMPLATE_SCHEMA_VERSION.to_owned(),
        template_id: PIPELINE_TEMPLATE_ID.to_owned(),
        template_path: PIPELINE_TEMPLATE_PATH.to_owned(),
        manifest_field: "manifest".to_owned(),
        nickel_export_command: format!("nickel export {PIPELINE_TEMPLATE_PATH} --field manifest"),
        stage_count: PIPELINE_TEMPLATE_STAGE_COUNT,
        contract_authority: nickel_only_contract_authority(
            "external pipeline/dashboard-facing contracts are declared in this Nickel manifest; Rust may emit and validate runtime receipts but must not introduce parallel JSON Schema contract exports",
        ),
    };
    to_json(&report)
}

fn nickel_only_contract_authority(policy: &str) -> ContractAuthority {
    ContractAuthority {
        owner: CONTRACT_AUTHORITY_OWNER_NICKEL.to_owned(),
        mode: CONTRACT_AUTHORITY_MODE_NICKEL_ONLY.to_owned(),
        policy: policy.to_owned(),
        prohibited_parallel_formats: vec![CONTRACT_AUTHORITY_JSON_SCHEMA.to_owned()],
    }
}

fn validate_nickel_only_contract_authority(field: &'static str, authority: &ContractAuthority) -> Result<()> {
    if authority.owner != CONTRACT_AUTHORITY_OWNER_NICKEL {
        return invalid_policy(field, "contract authority owner must be nickel");
    }
    if authority.mode != CONTRACT_AUTHORITY_MODE_NICKEL_ONLY {
        return invalid_policy(field, "contract authority mode must be nickel-only");
    }
    if !authority.prohibited_parallel_formats.iter().any(|value| value == CONTRACT_AUTHORITY_JSON_SCHEMA) {
        return invalid_policy(field, "contract authority must prohibit parallel JSON Schema exports");
    }
    Ok(())
}

fn run_pipeline_summarize(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let output_path = options.path_value("--output")?;
    let format = pipeline_summary_format(options.string_value("--format").unwrap_or("text"))?;
    let report: PipelineRunReport = read_json_file(&input_path)?;
    let summary = pipeline_run_summary(&input_path, &report)?;
    let rendered = match format {
        "json" => to_json(&summary)?,
        "text" => pipeline_run_summary_text(&summary),
        _ => unreachable!("validated pipeline summary format"),
    };
    if let Some(path) = &output_path {
        match format {
            "json" => write_json_file(path, &summary)?,
            "text" => write_bounded_text_file(path, "pipeline_summary_output", &rendered)?,
            _ => unreachable!("validated pipeline summary format"),
        }
    }
    if summary.source_status != "ok" {
        return invalid_policy("pipeline_summarize.status", rendered);
    }
    Ok(rendered)
}

fn pipeline_summary_format(value: &str) -> Result<&'static str> {
    match value {
        "json" => Ok("json"),
        "text" => Ok("text"),
        _ => invalid_policy(
            "pipeline_summarize.format",
            format!("unsupported summary format `{value}`"),
        ),
    }
}

fn pipeline_run_summary(
    input_path: &Path,
    report: &PipelineRunReport,
) -> Result<PipelineRunSummary> {
    let stages = report
        .stages
        .iter()
        .map(|stage| PipelineRunStageSummary {
            kind: stage.kind.clone(),
            status: stage.status.clone(),
            config_path: stage.config_path.clone(),
            report_path: stage.report_path.clone(),
            diagnostic_count: stage.diagnostic_count,
        })
        .collect::<Vec<_>>();
    let failed_stage_count = bounded_u32(
        stages
            .iter()
            .filter(|stage| stage.status != "ok" && stage.status != "skipped")
            .count(),
    )?;
    Ok(PipelineRunSummary {
        command: "pipeline summarize".to_owned(),
        mode: "read-only".to_owned(),
        input_path: input_path.display().to_string(),
        source_command: report.command.clone(),
        source_status: report.status.clone(),
        manifest_path: report.manifest_path.clone(),
        stage_count: report.stage_count,
        skipped_stage_count: report.skipped_stage_count,
        failed_stage_count,
        diagnostic_count: report.diagnostic_count,
        stages,
    })
}

fn pipeline_run_summary_text(summary: &PipelineRunSummary) -> String {
    let mut text = String::new();
    text.push_str(&format!(
        "pipeline run: status={} stages={} skipped={} failed={} diagnostics={}\n",
        summary.source_status,
        summary.stage_count,
        summary.skipped_stage_count,
        summary.failed_stage_count,
        summary.diagnostic_count
    ));
    text.push_str(&format!("manifest: {}\n", summary.manifest_path));
    for stage in &summary.stages {
        let report_path = stage.report_path.as_deref().unwrap_or("-");
        text.push_str(&format!(
            "stage {}: status={} diagnostics={} report={} config={}\n",
            stage.kind, stage.status, stage.diagnostic_count, report_path, stage.config_path
        ));
    }
    text
}

fn run_pipeline_sarif(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let output_path = options.path_value("--output")?;
    let log = pipeline_sarif_log_from_input(&input_path)?;
    if let Some(path) = &output_path {
        write_json_file(path, &log)?;
    }
    to_json(&log)
}

fn pipeline_sarif_log_from_input(input_path: &Path) -> Result<SarifLog> {
    let raw: serde_json::Value = read_json_file(input_path)?;
    let command = raw
        .get("command")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| remora_core::Error::InvalidPolicy {
            field: "pipeline_sarif.command",
            reason: "input report is missing command discriminator".to_owned(),
        })?;
    match command {
        "config lint" => {
            let report: ConfigLintReport = serde_json::from_value(raw).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "pipeline_sarif.input",
                    reason: error.to_string(),
                }
            })?;
            Ok(pipeline_sarif_log(
                input_path,
                &report.command,
                &report.status,
                report.diagnostics,
            )?)
        }
        "pipeline lint" => {
            let report: PipelineLintReport = serde_json::from_value(raw).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "pipeline_sarif.input",
                    reason: error.to_string(),
                }
            })?;
            let diagnostics = pipeline_lint_sarif_diagnostics(&report);
            Ok(pipeline_sarif_log(
                input_path,
                &report.command,
                &report.status,
                diagnostics,
            )?)
        }
        "pipeline run" => {
            let report: PipelineRunReport = serde_json::from_value(raw).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "pipeline_sarif.input",
                    reason: error.to_string(),
                }
            })?;
            let diagnostics = pipeline_run_sarif_diagnostics(&report);
            Ok(pipeline_sarif_log(
                input_path,
                &report.command,
                &report.status,
                diagnostics,
            )?)
        }
        other => invalid_policy(
            "pipeline_sarif.command",
            format!("unsupported diagnostic report command `{other}`"),
        ),
    }
}

fn pipeline_lint_sarif_diagnostics(report: &PipelineLintReport) -> Vec<ConfigLintDiagnostic> {
    if !report.diagnostics.is_empty() {
        return report.diagnostics.clone();
    }
    report
        .stages
        .iter()
        .flat_map(|stage| stage.diagnostics.iter().cloned())
        .collect()
}

fn pipeline_run_sarif_diagnostics(report: &PipelineRunReport) -> Vec<ConfigLintDiagnostic> {
    if !report.diagnostics.is_empty() {
        return report.diagnostics.clone();
    }
    report
        .stages
        .iter()
        .flat_map(|stage| stage.diagnostics.iter().cloned())
        .collect()
}

fn pipeline_sarif_log(
    input_path: &Path,
    source_command: &str,
    source_status: &str,
    diagnostics: Vec<ConfigLintDiagnostic>,
) -> Result<SarifLog> {
    let mut rules_by_code = BTreeMap::new();
    let mut results = Vec::new();
    for diagnostic in diagnostics {
        let rule_id = if diagnostic.code.is_empty() {
            "remora.diagnostic".to_owned()
        } else {
            diagnostic.code.clone()
        };
        rules_by_code
            .entry(rule_id.clone())
            .or_insert_with(|| SarifRule {
                id: rule_id.clone(),
                name: rule_id.clone(),
                short_description: SarifMessage {
                    text: format!("Remora diagnostic {rule_id}"),
                },
            });
        let uri = diagnostic
            .path
            .clone()
            .unwrap_or_else(|| input_path.display().to_string());
        results.push(SarifResult {
            rule_id,
            level: sarif_level(&diagnostic.severity).to_owned(),
            message: SarifMessage {
                text: diagnostic.message.clone(),
            },
            locations: vec![SarifLocation {
                physical_location: SarifPhysicalLocation {
                    artifact_location: SarifArtifactLocation { uri },
                },
            }],
            properties: SarifResultProperties {
                field: diagnostic.field,
                severity: diagnostic.severity,
                artifact_role: diagnostic.artifact_role,
                source_command: source_command.to_owned(),
                source_status: source_status.to_owned(),
            },
        });
    }
    let diagnostic_count = bounded_u32(results.len())?;
    Ok(SarifLog {
        schema: "https://json.schemastore.org/sarif-2.1.0.json".to_owned(),
        version: "2.1.0".to_owned(),
        runs: vec![SarifRun {
            tool: SarifTool {
                driver: SarifDriver {
                    name: "remora".to_owned(),
                    information_uri: "https://github.com/NousResearch/remora".to_owned(),
                    rules: rules_by_code.into_values().collect(),
                },
            },
            results,
            properties: SarifRunProperties {
                command: "pipeline sarif".to_owned(),
                input_path: input_path.display().to_string(),
                source_status: source_status.to_owned(),
                diagnostic_count,
            },
        }],
    })
}

fn sarif_level(severity: &str) -> &'static str {
    match severity {
        "error" => "error",
        "warning" => "warning",
        "info" | "note" => "note",
        _ => "warning",
    }
}

fn run_pipeline_lint(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let manifest_path = require_path(&options, "--manifest")?;
    let output_path = options.path_value("--output")?;

    match pipeline_lint_report_from_manifest(&manifest_path) {
        Ok(report) => {
            if let Some(path) = &output_path {
                write_json_file(path, &report)?;
            }
            to_json(&report)
        }
        Err(boxed) => {
            let (error, report) = *boxed;
            if let (Some(path), Some(report)) = (&output_path, &report) {
                write_json_file(path, report)?;
            }
            Err(error)
        }
    }
}

fn run_pipeline_run(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let manifest_path = require_path(&options, "--manifest")?;
    let output_path = options.path_value("--output")?;
    let junit_output_path = options.path_value("--junit-output")?;
    let resume = options.has_flag("--resume");

    match pipeline_run_report_from_manifest(&manifest_path, resume) {
        Ok(report) => {
            if let Some(path) = &output_path {
                write_json_file(path, &report)?;
            }
            if let Some(path) = &junit_output_path {
                write_pipeline_run_junit_file(path, &report)?;
            }
            to_json(&report)
        }
        Err(boxed) => {
            let (error, report) = *boxed;
            if let (Some(path), Some(report)) = (&output_path, &report) {
                write_json_file(path, report)?;
            }
            if let (Some(path), Some(report)) = (&junit_output_path, &report) {
                write_pipeline_run_junit_file(path, report)?;
            }
            Err(error)
        }
    }
}

fn pipeline_run_report_from_manifest(
    manifest_path: &Path,
    resume: bool,
) -> std::result::Result<PipelineRunReport, Box<(remora_core::Error, Option<PipelineRunReport>)>>
{
    let manifest: PipelineLintManifest =
        read_json_file(manifest_path).map_err(|error| Box::new((error, None)))?;
    let ordered_exports = validate_pipeline_lint_manifest(&manifest).map_err(|error| {
        let diagnostic = config_lint_diagnostic_from_error(&error);
        let report =
            pipeline_run_report(manifest_path, "error", None, Vec::new(), vec![diagnostic]);
        Box::new((error, Some(report)))
    })?;
    if manifest.state_dir.is_empty() {
        let error = remora_core::Error::InvalidPolicy {
            field: "pipeline_run.state_dir",
            reason: "pipeline manifest state_dir must not be empty".to_owned(),
        };
        let diagnostic = config_lint_diagnostic_from_error(&error);
        let report =
            pipeline_run_report(manifest_path, "error", None, Vec::new(), vec![diagnostic]);
        return Err(Box::new((error, Some(report))));
    }

    let state_root = PathBuf::from(&manifest.state_dir);
    let mut lint_stages = Vec::new();
    let mut run_stages = Vec::new();
    for (kind, config_path) in ordered_exports {
        let state_dir = pipeline_run_stage_state_dir(&state_root, kind);
        match config_lint_report_for_file(kind, None, &config_path) {
            Ok(lint_stage) => lint_stages.push(lint_stage),
            Err(boxed) => {
                let (error, lint_stage) = *boxed;
                lint_stages.push(lint_stage);
                let diagnostics = lint_stages
                    .iter()
                    .flat_map(|stage| stage.diagnostics.iter().cloned())
                    .collect();
                let lint_report =
                    pipeline_lint_report(manifest_path, "error", lint_stages, diagnostics);
                run_stages.push(pipeline_run_stage_report(
                    kind,
                    &config_path,
                    &state_dir,
                    "lint-error",
                    None,
                    lint_report.diagnostics.clone(),
                ));
                let report = pipeline_run_report(
                    manifest_path,
                    "error",
                    Some(lint_report),
                    run_stages,
                    vec![config_lint_diagnostic_from_error(&error)],
                );
                return Err(Box::new((error, Some(report))));
            }
        }
        let expected_report_path = pipeline_run_stage_report_path(&state_dir, kind);
        if resume
            && resume_stage_report_is_valid(kind, &config_path, &state_dir, &expected_report_path)
        {
            run_stages.push(pipeline_run_stage_report(
                kind,
                &config_path,
                &state_dir,
                "skipped",
                Some(expected_report_path),
                Vec::new(),
            ));
            continue;
        }
        match run_pipeline_stage(kind, &config_path, &state_dir) {
            Ok(report_path) => run_stages.push(pipeline_run_stage_report(
                kind,
                &config_path,
                &state_dir,
                "ok",
                Some(report_path),
                Vec::new(),
            )),
            Err(error) => {
                let diagnostic = config_lint_diagnostic_from_error(&error);
                run_stages.push(pipeline_run_stage_report(
                    kind,
                    &config_path,
                    &state_dir,
                    "error",
                    None,
                    vec![diagnostic.clone()],
                ));
                let lint_report =
                    pipeline_lint_report(manifest_path, "ok", lint_stages, Vec::new());
                let report = pipeline_run_report(
                    manifest_path,
                    "error",
                    Some(lint_report),
                    run_stages,
                    vec![diagnostic],
                );
                return Err(Box::new((error, Some(report))));
            }
        }
    }

    let lint_report = pipeline_lint_report(manifest_path, "ok", lint_stages, Vec::new());
    Ok(pipeline_run_report(
        manifest_path,
        "ok",
        Some(lint_report),
        run_stages,
        Vec::new(),
    ))
}

fn pipeline_run_report(
    manifest_path: &Path,
    status: &str,
    lint_report: Option<PipelineLintReport>,
    stages: Vec<PipelineRunStageReport>,
    diagnostics: Vec<ConfigLintDiagnostic>,
) -> PipelineRunReport {
    PipelineRunReport {
        command: "pipeline run".to_owned(),
        mode: "manifest-dry-run".to_owned(),
        manifest_path: manifest_path.display().to_string(),
        status: status.to_owned(),
        lint_report,
        stage_count: bounded_u32(stages.len()).unwrap_or(u32::MAX),
        skipped_stage_count: bounded_u32(
            stages
                .iter()
                .filter(|stage| stage.status == "skipped")
                .count(),
        )
        .unwrap_or(u32::MAX),
        diagnostic_count: bounded_u32(diagnostics.len()).unwrap_or(u32::MAX),
        stages,
        diagnostics,
    }
}
